use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::violations::Report;

const LOCAL: u32 = 0x0403_4B50;
const CENTRAL: u32 = 0x0201_4B50;
const END: u32 = 0x0605_4B50;
const UTF8_NAMES: u16 = 0x0800;
const FIRST_OF_1980: u16 = 33;
const MOST_BYTES: u64 = 50_000_000;
const END_BYTES: u64 = 22;
const ENTRY_BYTES: u64 = 30 + 46;
const MOST_ATTACHED: usize = 5;
const ZIP: &str = "replay_files";

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

fn fields(name: &str, data: &[u8]) -> Vec<u8> {
    let size = (data.len() as u32).to_le_bytes();
    let mut fields = Vec::new();
    [20, UTF8_NAMES, 0, 0, FIRST_OF_1980].iter().for_each(|field: &u16| fields.extend(field.to_le_bytes()));
    fields.extend(crc32(data).to_le_bytes());
    fields.extend(size);
    fields.extend(size);
    fields.extend((name.len() as u16).to_le_bytes());
    fields.extend(0_u16.to_le_bytes());
    fields
}

fn stored_zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let (mut zip, mut central) = (Vec::new(), Vec::new());
    for (name, data) in files {
        let (offset, fields) = (zip.len() as u32, fields(name, data));
        zip.extend(LOCAL.to_le_bytes());
        zip.extend(&fields);
        zip.extend(name.as_bytes());
        zip.extend(data);
        central.extend(CENTRAL.to_le_bytes());
        central.extend(20_u16.to_le_bytes());
        central.extend(&fields);
        central.extend([0; 10]);
        central.extend(offset.to_le_bytes());
        central.extend(name.as_bytes());
    }
    let (start, count) = (zip.len() as u32, (files.len() as u16).to_le_bytes());
    zip.extend(&central);
    zip.extend(END.to_le_bytes());
    zip.extend([0; 4]);
    zip.extend(count);
    zip.extend(count);
    zip.extend((central.len() as u32).to_le_bytes());
    zip.extend(start.to_le_bytes());
    zip.extend([0; 2]);
    zip
}

fn zip_name(part: usize, parts: usize) -> String {
    if parts == 1 { format!("{ZIP}.zip") } else { format!("{ZIP}_{part}.zip") }
}

pub(super) fn zip_names(zips: usize) -> Vec<String> {
    (1..=zips).map(|part| zip_name(part, zips)).collect()
}

fn is_replay_zip(name: &str) -> bool {
    let numbered =
        |rest: &str| rest.strip_prefix('_').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    name.strip_prefix(ZIP)
        .and_then(|rest| rest.strip_suffix(".zip"))
        .is_some_and(|rest| rest.is_empty() || numbered(rest))
}

fn remove_zips(folder: &Path) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.file_name().and_then(|name| name.to_str()).is_some_and(is_replay_zip) {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn entry_bytes(name: &str, size: u64) -> u64 {
    ENTRY_BYTES + 2 * name.len() as u64 + size
}

fn parts_of(entries: &[u64]) -> Vec<usize> {
    let mut parts: Vec<(usize, u64)> = Vec::new();
    for &bytes in entries {
        match parts.last_mut() {
            Some((count, size)) if *size + bytes <= MOST_BYTES => (*count, *size) = (*count + 1, *size + bytes),
            _ => parts.push((1, END_BYTES + bytes)),
        }
    }
    parts.into_iter().map(|(count, _)| count).collect()
}

pub struct Written {
    pub folder: PathBuf,
    pub zips: usize,
}

impl Written {
    pub fn warning(&self) -> Option<String> {
        let zips = self.zips;
        (zips > MOST_ATTACHED).then(|| {
            format!("The support form takes at most {MOST_ATTACHED} attachments; this report has {zips} zip files.")
        })
    }
}

fn parts(recordings: &[(String, PathBuf)]) -> io::Result<Vec<usize>> {
    let entry = |(name, path): &(String, PathBuf)| fs::metadata(path).map(|data| entry_bytes(name, data.len()));
    Ok(parts_of(&recordings.iter().map(entry).collect::<io::Result<Vec<_>>>()?))
}

pub(super) fn zip_count(recordings: &[(String, PathBuf)]) -> io::Result<usize> {
    Ok(parts(recordings)?.len())
}

pub(super) fn write_zips(folder: &Path, recordings: &[(String, PathBuf)]) -> io::Result<usize> {
    fs::create_dir_all(folder)?;
    remove_zips(folder)?;
    let read = |(name, path): &(String, PathBuf)| fs::read(path).map(|data| (name.clone(), data));
    let parts = parts(recordings)?;
    let mut rest = recordings;
    for (index, &count) in parts.iter().enumerate() {
        let (part, after) = rest.split_at(count);
        rest = after;
        let files = part.iter().map(read).collect::<io::Result<Vec<_>>>()?;
        fs::write(folder.join(zip_name(index + 1, parts.len())), stored_zip(&files))?;
    }
    Ok(parts.len())
}

impl Report {
    pub(super) fn write_text(&self, folder: &Path) -> io::Result<()> {
        fs::create_dir_all(folder)?;
        fs::write(folder.join("report.txt"), format!("Subject: {}\n\n{}", self.subject, self.body))
    }

    pub fn write(&self, reports: &Path) -> io::Result<Written> {
        let folder = reports.join(&self.folder);
        self.write_text(&folder)?;
        let zips = write_zips(&folder, &self.recordings)?;
        Ok(Written { folder, zips })
    }
}

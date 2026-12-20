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
const MOST_LOOSE: usize = 5;
const ZIP: &str = "replay_files";
const RECORDING: &str = ".aoe2record";
const OWN_ZIP: &str = ".aoe2record.zip";
const STORED: u16 = 0;
const DEFLATED: u16 = 8;
const CRC_TABLE: [u32; 256] = crc_table();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packing {
    Zipped,
    Loose,
}

impl Packing {
    pub(super) fn of(skip: bool, count: usize) -> Self {
        if skip && count <= MOST_LOOSE { Self::Loose } else { Self::Zipped }
    }
}

const fn crc_table() -> [u32; 256] {
    let mut table = [0_u32; 256];
    let mut index = 0;
    while index < 256 {
        let mut crc = index as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = if crc & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
            bit += 1;
        }
        table[index] = crc;
        index += 1;
    }
    table
}

fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0_u32, |crc, &byte| CRC_TABLE[((crc ^ u32::from(byte)) & 0xFF) as usize] ^ (crc >> 8))
}

struct Entry<'a> {
    name: &'a str,
    method: u16,
    crc: u32,
    size: u32,
    packed: &'a [u8],
}

impl<'a> Entry<'a> {
    fn stored(name: &'a str, data: &'a [u8]) -> Self {
        Self { name, method: STORED, crc: crc32(data), size: data.len() as u32, packed: data }
    }

    fn fields(&self) -> Vec<u8> {
        let mut fields = Vec::new();
        let first = [20, UTF8_NAMES, self.method, 0, FIRST_OF_1980];
        first.iter().for_each(|field: &u16| fields.extend(field.to_le_bytes()));
        fields.extend(self.crc.to_le_bytes());
        fields.extend((self.packed.len() as u32).to_le_bytes());
        fields.extend(self.size.to_le_bytes());
        fields.extend((self.name.len() as u16).to_le_bytes());
        fields.extend(0_u16.to_le_bytes());
        fields
    }
}

fn stored_zip(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let entries: Vec<Entry> = files.iter().map(|(name, data)| Entry::stored(name, data)).collect();
    zip_of(&entries)
}

fn deflated_zip(name: &str, data: &[u8]) -> Vec<u8> {
    let packed = miniz_oxide::deflate::compress_to_vec(data, 6);
    zip_of(&[Entry { name, method: DEFLATED, crc: crc32(data), size: data.len() as u32, packed: &packed }])
}

fn zip_of(entries: &[Entry]) -> Vec<u8> {
    let (mut zip, mut central) = (Vec::new(), Vec::new());
    for entry in entries {
        let (offset, fields, name) = (zip.len() as u32, entry.fields(), entry.name);
        zip.extend(LOCAL.to_le_bytes());
        zip.extend(&fields);
        zip.extend(name.as_bytes());
        zip.extend(entry.packed);
        central.extend(CENTRAL.to_le_bytes());
        central.extend(20_u16.to_le_bytes());
        central.extend(&fields);
        central.extend([0; 10]);
        central.extend(offset.to_le_bytes());
        central.extend(name.as_bytes());
    }
    let (start, count) = (zip.len() as u32, (entries.len() as u16).to_le_bytes());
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

fn put_before(name: &str) -> bool {
    is_replay_zip(name) || name.ends_with(RECORDING) || name.ends_with(OWN_ZIP)
}

fn remove_old(folder: &Path, recordings: &[(String, PathBuf)]) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let read_from = recordings.iter().any(|(_, source)| *source == path);
        if !read_from && path.file_name().and_then(|name| name.to_str()).is_some_and(put_before) {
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
    pub oversized: Vec<String>,
}

fn too_large(file: &String) -> String {
    let advice = "It may not be possible to submit as attachment on ageofempires.com";
    format!("Warning: replay file {file} is larger than 50mb. {advice}")
}

impl Written {
    pub fn warning(&self) -> Option<String> {
        let zips = self.zips;
        let many = (zips > MOST_ATTACHED).then(|| {
            format!("The support form takes at most {MOST_ATTACHED} attachments; this report has {zips} zip files.")
        });
        let lines: Vec<String> = many.into_iter().chain(self.oversized.iter().map(too_large)).collect();
        (!lines.is_empty()).then(|| lines.join("\n"))
    }
}

pub(super) struct Packed {
    pub zips: usize,
    pub oversized: Vec<String>,
}

fn loose(folder: &Path, recordings: &[(String, PathBuf)]) -> io::Result<Packed> {
    let mut oversized = Vec::new();
    for (name, path) in recordings {
        let data = fs::read(path)?;
        if data.len() as u64 <= MOST_BYTES {
            fs::write(folder.join(name), data)?;
            continue;
        }
        let zip = deflated_zip(name, &data);
        oversized.extend((zip.len() as u64 > MOST_BYTES).then(|| name.clone()));
        fs::write(folder.join(format!("{name}.zip")), zip)?;
    }
    Ok(Packed { zips: 0, oversized })
}

pub(super) fn pack(folder: &Path, recordings: &[(String, PathBuf)], packing: Packing) -> io::Result<Packed> {
    fs::create_dir_all(folder)?;
    remove_old(folder, recordings)?;
    match packing {
        Packing::Zipped => write_zips(folder, recordings).map(|zips| Packed { zips, oversized: Vec::new() }),
        Packing::Loose => loose(folder, recordings),
    }
}

fn parts(recordings: &[(String, PathBuf)]) -> io::Result<Vec<usize>> {
    let entry = |(name, path): &(String, PathBuf)| fs::metadata(path).map(|data| entry_bytes(name, data.len()));
    Ok(parts_of(&recordings.iter().map(entry).collect::<io::Result<Vec<_>>>()?))
}

pub(super) fn zip_count(recordings: &[(String, PathBuf)]) -> io::Result<usize> {
    Ok(parts(recordings)?.len())
}

fn write_zips(folder: &Path, recordings: &[(String, PathBuf)]) -> io::Result<usize> {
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
        let Packed { zips, oversized } = pack(&folder, &self.recordings, Packing::Zipped)?;
        Ok(Written { folder, zips, oversized })
    }
}

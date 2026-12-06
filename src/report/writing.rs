use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::violations::Report;

const LOCAL: u32 = 0x0403_4B50;
const CENTRAL: u32 = 0x0201_4B50;
const END: u32 = 0x0605_4B50;
const UTF8_NAMES: u16 = 0x0800;
const FIRST_OF_1980: u16 = 33;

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

impl Report {
    pub fn write(&self, reports: &Path) -> io::Result<PathBuf> {
        let folder = reports.join(&self.folder);
        fs::create_dir_all(&folder)?;
        fs::write(folder.join("report.txt"), &self.text)?;
        let read = |(name, path): &(String, PathBuf)| fs::read(path).map(|data| (name.clone(), data));
        let files = self.recordings.iter().map(read).collect::<io::Result<Vec<_>>>()?;
        fs::write(folder.join("replay_files.zip"), stored_zip(&files))?;
        Ok(folder)
    }
}

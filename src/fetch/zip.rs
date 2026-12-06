use std::path::Path;

use miniz_oxide::inflate::decompress_to_vec_with_limit;

const SIGNATURE: u32 = 0x0403_4B50;
const HEADER: usize = 30;
const DEFLATED: u16 = 8;
const LIMIT: usize = 256 * 1024 * 1024;

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

struct Entry<'a> {
    name: String,
    method: u16,
    data: &'a [u8],
}

fn name_at(zip: &[u8], length: usize) -> Option<String> {
    let name = String::from_utf8_lossy(zip.get(HEADER..HEADER + length)?).into_owned();
    Some(Path::new(&name).file_name()?.to_string_lossy().into_owned())
}

fn data_at(zip: &[u8], name_length: usize) -> Option<&[u8]> {
    let size = u32_at(zip, 18)? as usize;
    let start = HEADER + name_length + usize::from(u16_at(zip, 28)?);
    zip.get(start..start.checked_add(size)?)
}

fn first_entry(zip: &[u8]) -> Option<Entry<'_>> {
    if u32_at(zip, 0)? != SIGNATURE {
        return None;
    }
    let name_length = usize::from(u16_at(zip, 26)?);
    Some(Entry { name: name_at(zip, name_length)?, method: u16_at(zip, 8)?, data: data_at(zip, name_length)? })
}

pub fn unzip(zip: &[u8]) -> Result<(String, Vec<u8>), String> {
    let entry = first_entry(zip).ok_or("the download is not a zip file holding a recording")?;
    if entry.method != DEFLATED {
        return Err(format!("the download is packed with method {}, which cannot be read", entry.method));
    }
    let contents = decompress_to_vec_with_limit(entry.data, LIMIT).map_err(|error| error.to_string())?;
    Ok((entry.name, contents))
}

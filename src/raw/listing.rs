use std::path::{Path, PathBuf};

use super::kinds::kind_name;
use crate::export::player_values;
use crate::parse::{Operation, Raw, cheat_code, raw};
use crate::{Collection, ParseError, Recording};

const KIND_WIDTH: usize = 14;

pub struct RawExport {
    pub name: String,
    path: PathBuf,
}

impl RawExport {
    fn text(&self) -> Result<String, String> {
        let bytes = std::fs::read(&self.path).map_err(|error| error.to_string())?;
        raw_text(&bytes).map_err(|error| error.to_string())
    }

    pub fn save(&self, to: &Path) -> Result<(), String> {
        let saved = self.text().and_then(|text| std::fs::write(to, text).map_err(|error| error.to_string()));
        saved.map_err(|error| format!("Could not save {}: {error}", to.display()))
    }
}

impl Collection {
    pub fn raw_export(&self, index: usize) -> Option<RawExport> {
        let held = self.recordings.get(index)?;
        let stem = held.path.file_stem().map_or_else(|| held.file.clone(), |stem| stem.to_string_lossy().into_owned());
        Some(RawExport { name: format!("{stem}.txt"), path: held.path.clone() })
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect::<Vec<_>>().join(" ")
}

fn time(millis: u64) -> String {
    let seconds = millis / 1000;
    format!("{:02}:{:02}:{:02}.{:03}", seconds / 3600, seconds / 60 % 60, seconds % 60, millis % 1000)
}

fn header(recording: &Recording) -> Vec<String> {
    let mut lines = vec![String::from("Header")];
    lines.extend(recording.match_rows().iter().map(|(label, value)| format!("{label}: {value}")));
    lines.extend(player_values(recording).iter().map(|values| format!("Player: {}", values.join(" | "))));
    lines.push(String::from("The rest of the header is left out."));
    lines
}

fn action(recording: &Recording, payload: &[u8]) -> String {
    let [kind, number, ..] = payload else { return hex(payload) };
    let player = recording.players.iter().find(|player| player.number == *number);
    let player = player.map_or_else(|| format!("player {number}"), |player| player.name.clone());
    let kind = cheat_code(payload).map_or_else(|| kind_name(*kind), |code| format!("cheat code \"{code}\""));
    format!("{player}  {kind}  {}", hex(payload))
}

fn sync(millis: u32, checksum: &[u8]) -> String {
    if checksum.is_empty() { format!("+{millis} ms") } else { format!("+{millis} ms  checksum  {}", hex(checksum)) }
}

fn line(recording: &Recording, millis: &mut u64, operation: &Operation) -> String {
    let (kind, detail) = match operation {
        Operation::Action(payload) => ("action", action(recording, payload)),
        Operation::Sync(passed, checksum) => {
            *millis += u64::from(*passed);
            ("sync", sync(*passed, checksum))
        }
        Operation::ViewLock(bytes) => ("view lock", hex(bytes)),
        Operation::Chat(text) => ("chat", String::from_utf8_lossy(text).into_owned()),
        Operation::Postgame(bytes) => ("postgame block", hex(bytes)),
    };
    format!("{}  {kind:<KIND_WIDTH$}  {detail}", time(*millis))
}

pub fn raw_text(file: &[u8]) -> Result<String, ParseError> {
    let Raw { recording, start, operations } = raw(file)?;
    let mut lines = header(&recording);
    lines.extend([String::new(), String::from("Body"), format!("Start of the body: {}", hex(start))]);
    let mut millis = 0;
    lines.extend(operations.iter().map(|operation| line(&recording, &mut millis, operation)));
    Ok(lines.join("\r\n") + "\r\n")
}

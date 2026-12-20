#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use aoe2_rec_parser::gui::dialogs::options::Options;
use aoe2_rec_parser::{Held, Packing, Selected, SteamId, Step, Violation, Written, load_held, make_in_steps};
use synthetic::{Game, recording, sync};

const TOO_LARGE: usize = 50_000_001;

fn folder(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("uncompressed").join(name)
}

fn disconnects(dir: &str, prefix: &str, count: usize) -> Vec<Held> {
    fs::create_dir_all(folder(dir)).unwrap();
    let saved = |n: usize| {
        let path = folder(dir).join(format!("{prefix}{n}.aoe2record"));
        fs::write(&path, recording(&Game { ranked: 1, ..Game::default() }, &[sync(60_000)])).unwrap();
        let mut held = load_held(&path).unwrap();
        held.recording.dropped = Some(true);
        held
    };
    (0..count).map(saved).collect()
}

fn alice() -> Selected {
    Selected { name: Some(String::from("Alice")), profile_id: Some(1001) }
}

fn reports(dir: &str) -> PathBuf {
    let run = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos().to_string();
    folder(dir).join(run)
}

fn make(held: &[Held], violation: Violation, reports: &Path, seen: &mut Vec<Packing>) -> Written {
    let player = (&alice(), &SteamId::Missing);
    make_in_steps(held, player, violation, None, reports, true, &mut |_, packing| seen.push(packing)).unwrap().1
}

fn skipped(dir: &str, count: usize) -> Vec<String> {
    let made = make(&disconnects(dir, "m", count), Violation::DisconnectAbuse, &reports(dir), &mut Vec::new());
    names_in(&made.folder)
}

fn names_in(folder: &Path) -> Vec<String> {
    let entries = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned());
    let mut names: Vec<String> = entries.collect();
    names.sort();
    names
}

fn ending(names: &[String], ending: &str) -> Vec<String> {
    names.iter().filter(|name| name.ends_with(ending)).cloned().collect()
}

fn large(dir: &str, byte_at: fn(usize) -> u8) -> Written {
    let mut held = disconnects(dir, "m", 1);
    held[0].ticked = true;
    fs::write(&held[0].path, (0..TOO_LARGE).map(byte_at).collect::<Vec<u8>>()).unwrap();
    make(&held, Violation::Custom, &folder(dir).join("reports"), &mut Vec::new())
}

fn noise(index: usize) -> u8 {
    let mixed = (index as u64 ^ 0x9E37_79B9_7F4A_7C15).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    ((mixed ^ (mixed >> 29)).wrapping_mul(0x94D0_49BB_1331_11EB) >> 56) as u8
}

#[test]
fn test_536_skip_compression_when_possible_is_unticked_when_no_setting_was_saved() {
    assert!(!Options::default().skip_compression);
}

#[test]
fn test_537_the_choice_of_skip_compression_when_possible_is_kept_between_runs() {
    let ticked = Options { skip_compression: true, ..Options::default() };
    let saved: Options = serde_json::from_str(&serde_json::to_string(&ticked).unwrap()).unwrap();
    assert!(saved.skip_compression);
}

#[test]
fn test_538_a_report_of_5_matches_without_compression_holds_each_recording_as_a_file() {
    assert_eq!(ending(&skipped("files", 5), ".aoe2record").len(), 5);
}

#[test]
fn test_539_a_recording_held_as_a_file_of_its_own_keeps_its_file_name() {
    assert_eq!(ending(&skipped("named", 5), ".aoe2record")[0], "m0.aoe2record");
}

#[test]
fn test_540_a_report_of_5_matches_without_compression_holds_no_zip_file() {
    assert_eq!(ending(&skipped("no_zip", 5), ".zip"), Vec::<String>::new());
}

#[test]
fn test_541_a_report_of_more_than_5_matches_holds_zip_files_all_the_same() {
    assert_eq!(ending(&skipped("zipped", 6), ".zip"), ["replay_files.zip"]);
}

#[test]
fn test_542_a_report_with_no_zip_file_says_the_replay_files_are_attachments() {
    let made = make(&disconnects("text", "m", 5), Violation::DisconnectAbuse, &reports("text"), &mut Vec::new());
    let text = fs::read_to_string(made.folder.join("report.txt")).unwrap();
    assert!(text.contains("You can find their replay files as attachments."));
}

#[test]
fn test_543_the_progress_line_of_a_report_with_no_zip_file_names_files() {
    assert_eq!(Step::Aggregating.working_for(Packing::Loose), "Aggregating files of replays...");
}

#[test]
fn test_544_a_report_of_5_matches_without_compression_is_told_as_one_with_no_zip_file() {
    let mut seen = Vec::new();
    make(&disconnects("told", "m", 5), Violation::DisconnectAbuse, &reports("told"), &mut seen);
    assert_eq!(seen.first(), Some(&Packing::Loose));
}

#[test]
fn test_545_make_report_removes_the_recordings_of_an_earlier_report() {
    let reports = reports("earlier");
    make(&disconnects("earlier", "m", 5), Violation::DisconnectAbuse, &reports, &mut Vec::new());
    let made = make(&disconnects("earlier", "n", 5), Violation::DisconnectAbuse, &reports, &mut Vec::new());
    assert_eq!(ending(&names_in(&made.folder), ".aoe2record")[0], "n0.aoe2record");
}

#[test]
fn test_546_a_recording_larger_than_50_000_000_bytes_is_put_in_a_zip_file_of_its_own() {
    assert_eq!(ending(&names_in(&large("large", |_| 0).folder), ".zip"), ["m0.aoe2record.zip"]);
}

#[test]
fn test_547_a_recording_whose_zip_file_is_too_large_gives_a_warning() {
    let expected = concat!(
        "Warning: replay file m0.aoe2record is larger than 50mb. ",
        "It may not be possible to submit as attachment on ageofempires.com"
    );
    assert_eq!(large("warned", noise).warning().as_deref(), Some(expected));
}

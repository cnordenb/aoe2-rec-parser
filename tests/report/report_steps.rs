#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use aoe2_rec_parser::{Held, Selected, SteamId, Step, Violation, load_held, make_in_steps};
use synthetic::{Game, recording, sync};

fn folder(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("steps").join(name)
}

fn disconnect(dir: &str) -> Vec<Held> {
    let path = folder(dir).join("a.aoe2record");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, recording(&Game { ranked: 1, ..Game::default() }, &[sync(60_000)])).unwrap();
    vec![load_held(&path).unwrap()]
}

fn written_since(path: &Path, start: SystemTime) -> bool {
    path.metadata().and_then(|data| data.modified()).is_ok_and(|modified| modified >= start)
}

fn seen_in(dir: &str, file: &str) -> Vec<(Step, bool)> {
    let held = disconnect(dir);
    let alice = Selected { name: Some(String::from("Alice")), profile_id: Some(1001) };
    let (reports, mut seen) = (folder(dir).join("reports"), Vec::new());
    let made = reports.join("Alice 1001").join(file);
    let (player, start) = ((&alice, &SteamId::Missing), SystemTime::now());
    make_in_steps(&held, player, Violation::DisconnectAbuse, None, &reports, &mut |step| {
        seen.push((step, written_since(&made, start)))
    })
    .unwrap();
    seen
}

#[test]
fn test_171_the_first_line_is_finding_violating_matches() {
    assert_eq!(Step::Finding.working(), "Finding violating matches...");
}

#[test]
fn test_172_the_second_line_is_aggregating_zip_files_of_replays() {
    assert_eq!(Step::Aggregating.working(), "Aggregating zip files of replays...");
}

#[test]
fn test_173_the_third_line_is_generating_report_draft() {
    assert_eq!(Step::Generating.working(), "Generating report draft...");
}

#[test]
fn test_174_the_lines_are_in_the_order_of_their_steps() {
    assert_eq!(Step::ALL, [Step::Finding, Step::Aggregating, Step::Generating]);
}

#[test]
fn test_175_finding_violating_matches_is_done_first() {
    assert_eq!(seen_in("finding", "report.txt")[0].0, Step::Finding);
}

#[test]
fn test_176_aggregating_is_done_once_the_zip_file_is_written() {
    let seen = seen_in("aggregating", "replay_files.zip");
    assert!(seen.contains(&(Step::Aggregating, true)));
}

#[test]
fn test_177_generating_is_done_once_the_body_is_written() {
    let seen = seen_in("generating", "report.txt");
    assert!(seen.contains(&(Step::Generating, true)));
}

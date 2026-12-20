#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use aoe2_rec_parser::{Held, Selected, SteamId, Step, Violation, load_held, make_in_steps};
use synthetic::{Game, recording, sync};

fn folder(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("steps").join(name)
}

fn disconnects(dir: &str, count: usize) -> Vec<Held> {
    std::fs::create_dir_all(folder(dir)).unwrap();
    let saved = |n: usize| {
        let path = folder(dir).join(format!("m{n}.aoe2record"));
        std::fs::write(&path, recording(&Game { ranked: 1, ..Game::default() }, &[sync(60_000)])).unwrap();
        let mut held = load_held(&path).unwrap();
        held.recording.dropped = Some(true);
        held
    };
    (0..count).map(saved).collect()
}

fn alice() -> Selected {
    Selected { name: Some(String::from("Alice")), profile_id: Some(1001) }
}

fn made_from(dir: &str, count: usize) -> (PathBuf, Result<(), String>) {
    let reports = folder(dir).join(this_run());
    let made = make_in_steps(
        &disconnects(dir, count),
        (&alice(), &SteamId::Missing),
        Violation::DisconnectAbuse,
        None,
        &reports,
        false,
        &mut |_, _| {},
    );
    (reports, made.map(|_| ()))
}

fn this_run() -> String {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos().to_string()
}

fn seen_in(dir: &str, file: &str) -> Vec<(Step, bool)> {
    let (held, alice) = (disconnects(dir, 5), alice());
    let (reports, mut seen) = (folder(dir).join(this_run()), Vec::new());
    let made = reports.join("Alice 1001").join(file);
    let player = (&alice, &SteamId::Missing);
    make_in_steps(&held, player, Violation::DisconnectAbuse, None, &reports, false, &mut |step, _| {
        seen.push((step, made.exists()))
    })
    .unwrap();
    seen
}

#[test]
fn test_205_the_first_line_is_finding_violating_matches() {
    assert_eq!(Step::Finding.working(), "Finding violating matches...");
}

#[test]
fn test_206_the_second_line_is_aggregating_zip_files_of_replays() {
    assert_eq!(Step::Aggregating.working(), "Aggregating zip files of replays...");
}

#[test]
fn test_207_the_third_line_is_generating_report_draft() {
    assert_eq!(Step::Generating.working(), "Generating report draft...");
}

#[test]
fn test_208_the_lines_are_in_the_order_of_their_steps() {
    assert_eq!(Step::ALL, [Step::Finding, Step::Aggregating, Step::Generating]);
}

#[test]
fn test_209_finding_violating_matches_is_done_first() {
    assert_eq!(seen_in("finding", "report.txt")[0].0, Step::Finding);
}

#[test]
fn test_210_aggregating_is_done_once_the_zip_file_is_written() {
    let seen = seen_in("aggregating", "replay_files.zip");
    assert!(seen.contains(&(Step::Aggregating, true)));
}

#[test]
fn test_211_generating_is_done_once_the_body_is_written() {
    let seen = seen_in("generating", "report.txt");
    assert!(seen.contains(&(Step::Generating, true)));
}

#[test]
fn test_212_fewer_than_5_violating_matches_are_not_enough_data() {
    assert_eq!(made_from("not_enough", 4).1, Err(String::from("not enough data")));
}

#[test]
fn test_213_fewer_than_5_violating_matches_make_no_report() {
    assert!(!made_from("no_report", 4).0.exists());
}

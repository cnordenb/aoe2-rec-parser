#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use aoe2_rec_parser::gui::dialogs::progress::{self, Asked};
use aoe2_rec_parser::{Held, Packing, Selected, SteamId, Step, Violation, load_held, make_in_steps};
use eframe::egui::{Context, RawInput};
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
    made_of(dir, &disconnects(dir, count))
}

fn made_of(dir: &str, held: &[Held]) -> (PathBuf, Result<(), String>) {
    let reports = folder(dir).join(this_run());
    let made = make_in_steps(
        held,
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
fn test_093_the_first_line_is_finding_violating_matches() {
    assert_eq!(Step::Finding.working_for(Packing::Zipped), "Finding violating matches...");
}

#[test]
fn test_094_the_second_line_is_aggregating_zip_files_of_replays() {
    assert_eq!(Step::Aggregating.working_for(Packing::Zipped), "Aggregating zip files of replays...");
}

#[test]
fn test_095_the_third_line_is_generating_report_draft() {
    assert_eq!(Step::Generating.working_for(Packing::Zipped), "Generating report draft...");
}

#[test]
fn test_096_the_lines_are_in_the_order_of_their_steps() {
    assert_eq!(Step::ALL, [Step::Finding, Step::Aggregating, Step::Generating]);
}

#[test]
fn test_097_finding_violating_matches_is_done_first() {
    assert_eq!(seen_in("finding", "report.txt")[0].0, Step::Finding);
}

#[test]
fn test_098_aggregating_is_done_once_the_zip_file_is_written() {
    let seen = seen_in("aggregating", "replay_files.zip");
    assert!(seen.contains(&(Step::Aggregating, true)));
}

#[test]
fn test_099_generating_is_done_once_the_body_is_written() {
    let seen = seen_in("generating", "report.txt");
    assert!(seen.contains(&(Step::Generating, true)));
}

#[test]
fn test_100_fewer_than_5_violating_matches_are_not_enough_data() {
    assert_eq!(made_from("not_enough", 4).1, Err(String::from("not enough data")));
}

#[test]
fn test_310_a_zip_file_holds_the_crc_32_of_each_recording_in_it() {
    let held = disconnects("crc", 5);
    held.iter().for_each(|held| std::fs::write(&held.path, b"123456789").unwrap());
    let zip = std::fs::read(made_of("crc", &held).0.join("Alice 1001").join("replay_files.zip")).unwrap();
    assert_eq!(zip[14..18], 0xCBF4_3926_u32.to_le_bytes());
}

#[test]
fn test_311_the_progress_window_gives_the_report_when_it_is_made() {
    let (held, player) = (disconnects("progress", 5), alice());
    let (violation, ctx) = (Violation::DisconnectAbuse, Context::default());
    let asked = Asked { held, player, steam: SteamId::Missing, violation, streak: None, skip: false };
    let mut making = Some(progress::start(asked, ctx.clone()));
    let mut shown = || {
        let mut made = None;
        let mut drawn = ctx.run_ui(RawInput::default(), |ui| made = progress::show(ui.ctx(), &mut making));
        drawn.textures_delta.clear();
        std::thread::sleep(Duration::from_millis(10));
        made
    };
    assert!((0..500).find_map(|_| shown()).is_some());
}

#[path = "../synthetic/mod.rs"]
mod synthetic;

use std::path::PathBuf;

use aoe2_rec_parser::gui::reporting::chat_list::{self, Quoted};
use aoe2_rec_parser::{Held, Report, Selected, SteamId, Violation, chat_log, load_held, make_report};
use eframe::egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Vec2};
use synthetic::{Game, recording, said, sync};

const HALLOWEEN: u32 = 1_761_902_529;
const TOOLTIP: &str = "Report the ticked chat messages that the reported player sent.";

fn folder(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("chat").join(name)
}

fn saved(dir: &str, name: &str, game: &Game, operations: &[Vec<u8>]) -> Held {
    let path = folder(dir).join(format!("{name}.aoe2record"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, recording(game, operations)).unwrap();
    load_held(&path).unwrap()
}

fn at(time: u32) -> Game {
    Game { timestamp: time, ..Game::default() }
}

fn talk() -> Vec<Vec<u8>> {
    vec![sync(1000), said(2, 1, "hi"), said(1, 1, "gg"), sync(1000), said(1, 1, "noob")]
}

fn talked(dir: &str, name: &str, time: u32) -> Held {
    saved(dir, name, &at(time), &talk())
}

fn quoting(held: Held, quoted: &[usize]) -> Held {
    Held { quoted: quoted.to_vec(), ..held }
}

fn alice() -> Selected {
    Selected { name: Some(String::from("Alice")), profile_id: Some(1001) }
}

fn chat(held: &[Held]) -> Result<Report, String> {
    make_report(held, &alice(), &SteamId::Missing, Violation::ChatMessages, None)
}

fn quoted(dir: &str) -> Report {
    chat(&[quoting(talked(dir, "AgeIIDE_Replay_42", HALLOWEEN), &[1, 2])]).unwrap()
}

fn place_of(shape: &Shape, wanted: &str) -> Option<Pos2> {
    match shape {
        Shape::Text(text) if text.galley.text() == wanted => Some(text.visual_bounding_rect().center()),
        Shape::Vec(shapes) => shapes.iter().find_map(|shape| place_of(shape, wanted)),
        _ => None,
    }
}

fn ticked_by_a_click(held: Vec<Held>, wanted: &str) -> Vec<usize> {
    let (ctx, mut quoted, mut at) = (Context::default(), Quoted::default(), Pos2::ZERO);
    let press = |pos, pressed| {
        Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    };
    for step in 0..6 {
        let events = [vec![], vec![], vec![Event::PointerMoved(at), press(at, true)], vec![press(at, false)]];
        let events = events.get(step).cloned().unwrap_or_default();
        let screen_rect = Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0)));
        let input = RawInput { screen_rect, events, time: Some(step as f64 / 10.0), ..RawInput::default() };
        let mut output = ctx.run_ui(input, |ui| chat_list::show(ui, &held, &alice(), &mut quoted));
        output.textures_delta.clear();
        at = output.shapes.iter().find_map(|clipped| place_of(&clipped.shape, wanted)).unwrap_or(at);
    }
    quoted.applied(held).remove(0).quoted
}

#[test]
fn test_242_the_report_window_offers_its_four_choices() {
    let names = Violation::ALL.map(Violation::name);
    assert_eq!(names, ["Elo deflation", "Disconnect abuse", "Chat messages", "Custom"]);
}

#[test]
fn test_243_the_groups_are_in_the_order_the_matches_were_played() {
    let held = [talked("order", "late", 60), talked("order", "early", 0)];
    let files: Vec<&str> = chat_log(&held, &alice()).iter().map(|group| group.held.file.as_str()).collect();
    assert_eq!(files, ["early.aoe2record", "late.aoe2record"]);
}

#[test]
fn test_244_chat_messages_with_no_ticked_chat_message_says_so() {
    assert_eq!(chat(&[talked("none", "a", 0)]).unwrap_err(), "no chat messages ticked");
}

#[test]
fn test_245_chat_messages_lists_each_match_as_disconnect_abuse_does() {
    let expected = "Match: 42, Date: 2025-10-31, Time: 09:22:09 UTC, Replay: AgeIIDE_Replay_42.aoe2record";
    assert_eq!(quoted("listed").body.lines().nth(4), Some(expected));
}

#[test]
fn test_246_a_ticked_chat_message_is_quoted_under_the_line_of_its_match() {
    assert_eq!(quoted("quote").body.lines().nth(6), Some("00:00:02 [All] \"noob\""));
}

#[test]
fn test_247_chat_messages_has_its_tooltip() {
    assert_eq!(Violation::ChatMessages.tooltip(), TOOLTIP);
}

#[test]
fn test_248_chat_messages_has_the_subject_inappropriate_chat_messages() {
    assert_eq!(quoted("subject").subject, "Inappropriate chat messages");
}

#[test]
fn test_249_clicking_a_chat_message_of_the_selected_player_ticks_it() {
    assert_eq!(ticked_by_a_click(vec![talked("clicked", "a", 0)], "[00:00:01] Alice (All): gg"), [1]);
}

#[test]
fn test_250_chat_messages_for_a_player_who_sent_no_chat_message_says_so() {
    let silent = saved("unsaid", "a", &Game::default(), &[sync(1000), said(2, 1, "hi")]);
    assert_eq!(chat(&[silent]).unwrap_err(), "no chat messages available for selected player");
}

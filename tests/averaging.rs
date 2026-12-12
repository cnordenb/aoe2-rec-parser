mod synthetic;

use aoe2_rec_parser::{GameLength, Recording, averages, parse, pickable};
use synthetic::{Game, Slot, command, recording, resign, sync};

fn game(slots: Vec<Slot>, operations: &[Vec<u8>]) -> Recording {
    let game = Game { slots, speed: 1.0, ..Game::default() };
    parse(&recording(&game, operations)).unwrap()
}

fn duel(operations: &[Vec<u8>]) -> Recording {
    game(vec![Slot::human(1, 2, "Alice"), Slot::human(2, 3, "Bob")], operations)
}

fn alice_and_carol(operations: &[Vec<u8>]) -> Recording {
    game(vec![Slot::human(1, 2, "Alice"), Slot::human(3, 3, "Carol")], operations)
}

fn one_minute() -> Vec<u8> {
    sync(60_000)
}

#[test]
fn test_001_one_recording_has_no_averages() {
    assert!(averages(&[duel(&[one_minute()])], &[]).is_none());
}

#[test]
fn test_002_the_mean_length_is_shown() {
    let held = [duel(&[sync(60_000)]), duel(&[sync(120_000)])];
    assert_eq!(averages(&held, &[]).unwrap().mean_length, GameLength::from_millis(90_000));
}

#[test]
fn test_003_players_are_recognised_by_profile_id() {
    let mut renamed = duel(&[one_minute()]);
    renamed.players[0].name = String::from("Alice2");
    let chosen = averages(&[duel(&[one_minute()]), renamed], &[]).unwrap().chosen;
    assert_eq!(chosen.len(), 2);
}

#[test]
fn test_004_ai_players_are_left_out() {
    let with_ai = || game(vec![Slot::human(1, 2, "Alice"), Slot::computer(2, 3)], &[one_minute(), command(2)]);
    let found = averages(&[with_ai(), with_ai()], &[]).unwrap();
    assert_eq!(found.chosen.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), vec!["Alice"]);
}

#[test]
fn test_005_a_player_in_every_recording_is_chosen() {
    let found = averages(&[duel(&[one_minute()]), alice_and_carol(&[one_minute()])], &[]).unwrap();
    assert_eq!(found.chosen.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), vec!["Alice"]);
}

#[test]
fn test_006_a_chosen_players_mean_apm_is_shown() {
    let held = [duel(&[command(1), one_minute()]), duel(&[command(1), command(1), command(1), one_minute()])];
    assert_eq!(averages(&held, &[]).unwrap().chosen[0].mean_apm, Some(2.0));
}

#[test]
fn test_007_pooled_apm_is_not_shown_with_a_chosen_player() {
    let held = [duel(&[one_minute()]), duel(&[one_minute()])];
    assert_eq!(averages(&held, &[]).unwrap().pooled_apm, None);
}

#[test]
fn test_008_pooled_apm_is_shown_without_a_chosen_player() {
    let other = game(vec![Slot::human(3, 2, "Carol"), Slot::human(4, 3, "Dan")], &[command(3), one_minute()]);
    let held = [duel(&[command(1), command(2), command(2), one_minute()]), other];
    assert_eq!(averages(&held, &[]).unwrap().pooled_apm, Some(1.0));
}

#[test]
fn test_009_a_player_in_more_than_one_recording_can_be_picked() {
    let third = game(vec![Slot::human(3, 2, "Carol"), Slot::human(4, 3, "Dan")], &[one_minute()]);
    let held = [duel(&[one_minute()]), alice_and_carol(&[one_minute()]), third];
    let names: Vec<String> = pickable(&held).into_iter().map(|(_, name)| name).collect();
    assert_eq!(names, vec!["Alice", "Carol"]);
}

#[test]
fn test_010_a_picked_player_is_chosen() {
    let held = [duel(&[one_minute()]), duel(&[one_minute()]), alice_and_carol(&[one_minute()])];
    let chosen = averages(&held, &[1002]).unwrap().chosen;
    assert!(chosen.iter().any(|c| c.name == "Bob"));
}

#[test]
fn test_011_a_chosen_players_win_rate_is_shown() {
    let held = [duel(&[one_minute(), resign(2)]), duel(&[one_minute(), resign(1)])];
    assert_eq!(averages(&held, &[]).unwrap().chosen[0].win_rate, Some(0.5));
}

#[test]
fn test_012_a_win_rate_leaves_out_recordings_without_a_winner() {
    let held = [duel(&[one_minute(), resign(2)]), duel(&[one_minute()])];
    assert_eq!(averages(&held, &[]).unwrap().chosen[0].win_rate, Some(1.0));
}

#[test]
fn test_340_a_win_rate_is_followed_by_the_wins_and_the_recordings_counted() {
    let held = [duel(&[one_minute(), resign(2)]), duel(&[one_minute(), resign(1)])];
    assert_eq!(averages(&held, &[]).unwrap().chosen[0].win_rate_shown(), "50% (1/2)");
}

#[test]
fn test_341_the_recordings_counted_are_those_the_win_rate_does_not_leave_out() {
    let held = [duel(&[one_minute(), resign(2)]), duel(&[one_minute()])];
    assert_eq!(averages(&held, &[]).unwrap().chosen[0].decided, 1);
}

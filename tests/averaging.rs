mod synthetic;

use aoe2_rec_parser::{Recording, averages, parse, pickable};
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
fn test_001_pooled_apm_is_shown_without_a_chosen_player() {
    let other = game(vec![Slot::human(3, 2, "Carol"), Slot::human(4, 3, "Dan")], &[command(3), one_minute()]);
    let held = [duel(&[command(1), command(2), command(2), one_minute()]), other];
    assert_eq!(averages(&held, &[]).unwrap().pooled_apm, Some(1.0));
}

#[test]
fn test_002_a_player_in_more_than_one_recording_can_be_picked() {
    let third = game(vec![Slot::human(3, 2, "Carol"), Slot::human(4, 3, "Dan")], &[one_minute()]);
    let held = [duel(&[one_minute()]), alice_and_carol(&[one_minute()]), third];
    let names: Vec<String> = pickable(&held).into_iter().map(|(_, name)| name).collect();
    assert_eq!(names, vec!["Alice", "Carol"]);
}

#[test]
fn test_003_a_win_rate_leaves_out_recordings_without_a_winner() {
    let held = [duel(&[one_minute(), resign(2)]), duel(&[one_minute()])];
    assert_eq!(averages(&held, &[]).unwrap().chosen[0].win_rate, Some(1.0));
}

#[test]
fn test_157_a_win_rate_is_followed_by_the_wins_and_the_recordings_counted() {
    let held = [duel(&[one_minute(), resign(2)]), duel(&[one_minute(), resign(1)])];
    assert_eq!(averages(&held, &[]).unwrap().chosen[0].win_rate_shown(), "50% (1/2)");
}

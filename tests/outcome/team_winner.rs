#[path = "../synthetic/mod.rs"]
mod synthetic;

use aoe2_rec_parser::parse;
use synthetic::{Game, Slot, recording, resign, sync};

fn winner(resigners: &[u8]) -> String {
    let slots = vec![
        Slot::human(1, 2, "Alice"),
        Slot::human(2, 2, "Bob"),
        Slot::human(3, 3, "Carol"),
        Slot::human(4, 3, "Dave"),
    ];
    let mut operations = vec![sync(1000)];
    operations.extend(resigners.iter().map(|player| resign(*player)));
    let game = parse(&recording(&Game { slots, ..Game::default() }, &operations)).unwrap();
    game.match_rows().into_iter().find(|(label, _)| *label == "Winner").unwrap().1
}

#[test]
fn test_251_a_team_that_lost_a_player_to_resignation_wins_when_the_other_team_resigned_whole() {
    assert_eq!(winner(&[1, 3, 4]), "Team 1");
}

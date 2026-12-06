mod synthetic;

use aoe2_rec_parser::{Recording, parse, shown};
use synthetic::{Game, Slot, command, ratings, recording, resign, said, said_to, sync, taunt};

fn three_players() -> Game {
    let slots = vec![Slot::human(1, 2, "Alice"), Slot::computer(2, 2), Slot::human(3, 3, "Bob")];
    Game { slots, ..Game::default() }
}

fn read(game: Game, operations: &[Vec<u8>]) -> Recording {
    parse(&recording(&game, operations)).unwrap()
}

fn one_game(operations: &[Vec<u8>]) -> Recording {
    read(Game::default(), operations)
}

#[test]
fn test_37_the_players_are_grouped_by_team() {
    let game = read(three_players(), &[sync(1000)]);
    let names: Vec<Vec<&str>> = game.teams().iter().map(|t| t.iter().map(|p| p.name.as_str()).collect()).collect();
    assert_eq!(names, vec![vec!["Alice", "AI"], vec!["Bob"]]);
}

#[test]
fn test_38_a_players_colour_has_a_swatch() {
    assert_eq!(one_game(&[sync(1000)]).players[0].colour.unwrap().rgb, [0, 0, 255]);
}

#[test]
fn test_39_a_players_colour_is_named() {
    assert_eq!(one_game(&[sync(1000)]).players[1].colour.unwrap().name, "Red");
}

#[test]
fn test_40_a_players_name_is_read() {
    assert_eq!(one_game(&[sync(1000)]).players[1].name, "Bob");
}

#[test]
fn test_41_a_players_civilization_is_named() {
    let mut game = Game::default();
    game.slots[0].civilization = 39;
    assert_eq!(read(game, &[sync(1000)]).players[0].civilization, Some("Bohemians"));
}

#[test]
fn test_42_a_players_rating_is_read_from_the_postgame_block() {
    assert_eq!(one_game(&[sync(1000), ratings(&[(2, 1500)])]).players[1].rating, Some(1500));
}

#[test]
fn test_43_a_players_profile_id_is_read() {
    assert_eq!(one_game(&[sync(1000)]).players[1].profile_id, Some(1002));
}

#[test]
fn test_44_apm_is_commands_per_real_time_minute() {
    let game = read(Game { speed: 2.0, ..Game::default() }, &[command(1), command(1), command(1), sync(120_000)]);
    assert_eq!(game.apm(&game.players[0]), Some(3.0));
}

#[test]
fn test_45_the_team_that_did_not_resign_won() {
    assert_eq!(shown(one_game(&[sync(1000), resign(2)]).players[0].outcome), "Won");
}

#[test]
fn test_46_chat_that_a_player_sent_is_shown() {
    assert_eq!(one_game(&[sync(1000), said(1, 1, "gg")]).chat[0].text, "gg");
}

#[test]
fn test_47_a_chat_message_shows_when_it_was_sent() {
    assert_eq!(one_game(&[sync(61_000), said(1, 1, "gg")]).chat[0].at.to_string(), "00:01:01");
}

#[test]
fn test_48_a_chat_message_shows_its_sender() {
    assert_eq!(one_game(&[sync(1000), said(2, 1, "gg")]).chat[0].sender, "Bob");
}

#[test]
fn test_49_chat_on_channel_1_was_sent_to_all() {
    let chat = read(three_players(), &[sync(1000), said(1, 1, "hi")]).chat;
    assert_eq!(chat[0].to_string(), "[00:00:01] Alice (All): hi");
}

#[test]
fn test_50_chat_on_channel_0_in_a_team_game_was_sent_to_the_team() {
    let chat = read(three_players(), &[sync(1000), said(1, 0, "hi")]).chat;
    assert_eq!(chat[0].to_string(), "[00:00:01] Alice (Team): hi");
}

#[test]
fn test_51_chat_that_reached_one_other_player_was_sent_to_that_player() {
    let chat = read(three_players(), &[sync(1000), said_to(1, 1 << 4, "psst")]).chat;
    assert_eq!(chat[0].to_string(), "[00:00:01] Alice (To Bob): psst");
}

#[test]
fn test_52_a_taunt_is_shown_as_its_text() {
    assert_eq!(one_game(&[sync(1000), taunt(1, 14)]).chat[0].text, "Start the Game Already");
}

#[test]
fn test_53_chat_sent_before_the_game_started_is_left_out() {
    assert_eq!(one_game(&[said(1, 1, "glhf"), sync(1000)]).chat, Vec::new());
}

#[test]
fn test_54_a_notice_written_by_the_game_is_left_out() {
    assert_eq!(one_game(&[sync(1000), said(1, 0, "<player_id,1,0> advanced to the Feudal Age.")]).chat, Vec::new());
}

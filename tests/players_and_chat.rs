mod synthetic;

use aoe2_rec_parser::{Failure, Icon, Recording, Selected, SteamId, parse, player_card, shown, steam_id};
use synthetic::{Game, Slot, cheat, ratings, recording, said, sync, taunt};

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
fn test_278_every_player_colour_has_its_picture() {
    let colours = ["Blue", "Red", "Green", "Yellow", "Cyan", "Purple", "Gray", "Orange"];
    let pictures: Vec<&str> = colours.iter().filter_map(|colour| Icon::of_colour(colour)).map(Icon::file).collect();
    assert_eq!(pictures.len(), 8);
}

#[test]
fn test_027_a_players_civilization_is_named() {
    let mut game = Game::default();
    game.slots[0].civilization = 39;
    assert_eq!(read(game, &[sync(1000)]).players[0].civilization, Some("Bohemians"));
}

#[test]
fn test_028_a_players_rating_is_read_from_the_postgame_block() {
    assert_eq!(one_game(&[sync(1000), ratings(&[(2, 1500)])]).players[1].rating, Some(1500));
}

#[test]
fn test_029_chat_on_channel_1_was_sent_to_all() {
    let chat = read(three_players(), &[sync(1000), said(1, 1, "hi")]).chat;
    assert_eq!(chat[0].to_string(), "[00:00:01] Alice (All): hi");
}

#[test]
fn test_030_chat_on_channel_0_in_a_team_game_was_sent_to_the_team() {
    let chat = read(three_players(), &[sync(1000), said(1, 0, "hi")]).chat;
    assert_eq!(chat[0].to_string(), "[00:00:01] Alice (Team): hi");
}

#[test]
fn test_031_a_taunt_is_shown_as_its_text_in_brackets_after_its_number() {
    assert_eq!(one_game(&[sync(1000), taunt(1, 14)]).chat[0].text, "14 (Start the game)");
}

#[test]
fn test_032_chat_sent_before_the_game_started_is_left_out() {
    assert_eq!(one_game(&[said(1, 1, "glhf"), sync(1000)]).chat, Vec::new());
}

fn card(steam: &SteamId) -> Vec<(&'static str, String)> {
    let selected = Selected::from(&one_game(&[sync(1000)]).players[0]);
    player_card(Some(&selected), steam)
}

#[test]
fn test_033_the_selected_players_name_is_shown() {
    let player = &one_game(&[sync(1000)]).players[0];
    assert_eq!(card(&SteamId::Missing)[0], ("Name", player.name.clone()));
}

#[test]
fn test_034_the_selected_players_profile_id_is_shown() {
    assert_eq!(card(&SteamId::Missing)[1], ("Profile ID", String::from("1001")));
}

#[test]
fn test_035_a_steam_id_that_cannot_be_found_is_shown_as_n_a() {
    let steam = steam_id(1001, &mut |_| Err(Failure::NotFound));
    assert_eq!(card(&steam)[2], ("Steam ID", String::from("N/A")));
}

#[test]
fn test_036_winner_is_shown_after_ranked() {
    let rows = one_game(&[sync(1000)]).match_rows();
    let ranked = rows.iter().position(|(label, _)| *label == "Ranked").unwrap();
    assert_eq!(rows[ranked + 1].0, "Winner");
}

const I_R_WINNER: u8 = 114;
const BLACK_DEATH: u8 = 105;

fn outcome_with(cheats: u8, number: u8, player: usize) -> String {
    let game = Game { cheats, ..Game::default() };
    shown(read(game, &[sync(1000), cheat(1, number)]).players[player].outcome)
}

fn outcome_after(number: u8, player: usize) -> String {
    outcome_with(1, number, player)
}

#[test]
fn test_210_a_player_who_typed_black_death_won() {
    assert_eq!(outcome_after(BLACK_DEATH, 0), "Won");
}

#[test]
fn test_211_the_opponent_of_a_player_who_typed_black_death_lost() {
    assert_eq!(outcome_after(BLACK_DEATH, 1), "Lost");
}

#[test]
fn test_212_a_cheat_code_decides_no_outcome_in_a_match_without_cheats() {
    assert_eq!(outcome_with(0, I_R_WINNER, 0), "N/A");
}

#[test]
fn test_308_the_selected_players_steam_id_is_shown_when_it_is_found() {
    let steam = steam_id(1001, &mut |_| Ok(br#"{"steamId":"76561198016676609"}"#.to_vec()));
    assert_eq!(card(&steam)[2], ("Steam ID", String::from("76561198016676609")));
}

mod synthetic;

use aoe2_rec_parser::{Failure, Icon, Recording, Selected, SteamId, parse, player_card, shown, steam_id};
use synthetic::{Game, Slot, cheat, command, ratings, recording, resign, said, said_to, sync, taunt};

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
fn test_050_the_players_are_grouped_by_team() {
    let game = read(three_players(), &[sync(1000)]);
    let names: Vec<Vec<&str>> = game.teams().iter().map(|t| t.iter().map(|p| p.name.as_str()).collect()).collect();
    assert_eq!(names, vec![vec!["Alice", "AI"], vec!["Bob"]]);
}

#[test]
fn test_051_a_players_colour_has_a_swatch() {
    assert_eq!(one_game(&[sync(1000)]).players[0].colour.unwrap().rgb, [0x3E, 0x58, 0xF6]);
}

#[test]
fn test_052_a_players_colour_is_named() {
    assert_eq!(one_game(&[sync(1000)]).players[1].colour.unwrap().name, "Red");
}

#[test]
fn test_581_every_player_colour_has_its_picture() {
    let colours = ["Blue", "Red", "Green", "Yellow", "Cyan", "Purple", "Gray", "Orange"];
    let pictures: Vec<&str> = colours.iter().filter_map(|colour| Icon::of_colour(colour)).map(Icon::file).collect();
    assert_eq!(pictures.len(), 8);
}

#[test]
fn test_580_the_fifth_colour_is_named_cyan() {
    let slots = vec![Slot::human(5, 2, "Alice"), Slot::human(2, 3, "Bob")];
    let game = read(Game { slots, ..Game::default() }, &[sync(1000)]);
    let alice = game.players.iter().find(|player| player.name == "Alice").unwrap();
    assert_eq!(alice.colour.unwrap().name, "Cyan");
}

#[test]
fn test_053_a_players_name_is_read() {
    assert_eq!(one_game(&[sync(1000)]).players[1].name, "Bob");
}

#[test]
fn test_054_a_players_civilization_is_named() {
    let mut game = Game::default();
    game.slots[0].civilization = 39;
    assert_eq!(read(game, &[sync(1000)]).players[0].civilization, Some("Bohemians"));
}

#[test]
fn test_055_a_players_rating_is_read_from_the_postgame_block() {
    assert_eq!(one_game(&[sync(1000), ratings(&[(2, 1500)])]).players[1].rating, Some(1500));
}

#[test]
fn test_056_a_players_profile_id_is_read() {
    assert_eq!(one_game(&[sync(1000)]).players[1].profile_id, Some(1002));
}

#[test]
fn test_057_apm_is_commands_per_real_time_minute() {
    let game = read(Game { speed: 2.0, ..Game::default() }, &[command(1), command(1), command(1), sync(120_000)]);
    assert_eq!(game.apm(&game.players[0]), Some(3.0));
}

#[test]
fn test_058_the_team_that_did_not_resign_won() {
    assert_eq!(shown(one_game(&[sync(1000), resign(2)]).players[0].outcome), "Won");
}

#[test]
fn test_059_chat_that_a_player_sent_is_shown() {
    assert_eq!(one_game(&[sync(1000), said(1, 1, "gg")]).chat[0].text, "gg");
}

#[test]
fn test_060_a_chat_message_shows_when_it_was_sent() {
    assert_eq!(one_game(&[sync(61_000), said(1, 1, "gg")]).chat[0].at.to_string(), "00:01:01");
}

#[test]
fn test_061_a_chat_message_shows_its_sender() {
    assert_eq!(one_game(&[sync(1000), said(2, 1, "gg")]).chat[0].sender, "Bob");
}

#[test]
fn test_062_chat_on_channel_1_was_sent_to_all() {
    let chat = read(three_players(), &[sync(1000), said(1, 1, "hi")]).chat;
    assert_eq!(chat[0].to_string(), "[00:00:01] Alice (All): hi");
}

#[test]
fn test_063_chat_on_channel_0_in_a_team_game_was_sent_to_the_team() {
    let chat = read(three_players(), &[sync(1000), said(1, 0, "hi")]).chat;
    assert_eq!(chat[0].to_string(), "[00:00:01] Alice (Team): hi");
}

#[test]
fn test_064_chat_that_reached_one_other_player_was_sent_to_that_player() {
    let chat = read(three_players(), &[sync(1000), said_to(1, 1 << 4, "psst")]).chat;
    assert_eq!(chat[0].to_string(), "[00:00:01] Alice (To Bob): psst");
}

#[test]
fn test_065_a_taunt_is_shown_as_its_text_in_brackets_after_its_number() {
    assert_eq!(one_game(&[sync(1000), taunt(1, 14)]).chat[0].text, "14 (Start the game)");
}

#[test]
fn test_066_chat_sent_before_the_game_started_is_left_out() {
    assert_eq!(one_game(&[said(1, 1, "glhf"), sync(1000)]).chat, Vec::new());
}

#[test]
fn test_067_a_notice_written_by_the_game_is_left_out() {
    assert_eq!(one_game(&[sync(1000), said(1, 0, "<player_id,1,0> advanced to the Feudal Age.")]).chat, Vec::new());
}

fn card(steam: &SteamId) -> Vec<(&'static str, String)> {
    let selected = Selected::from(&one_game(&[sync(1000)]).players[0]);
    player_card(Some(&selected), steam)
}

#[test]
fn test_068_the_selected_players_name_is_shown() {
    let player = &one_game(&[sync(1000)]).players[0];
    assert_eq!(card(&SteamId::Missing)[0], ("Name", player.name.clone()));
}

#[test]
fn test_069_the_selected_players_profile_id_is_shown() {
    assert_eq!(card(&SteamId::Missing)[1], ("Profile ID", String::from("1001")));
}

#[test]
fn test_070_the_selected_players_steam_id_is_shown() {
    let steam = steam_id(1001, &mut |_| Ok(br#"{"profileId":1001,"steamId":"76561198016676609"}"#.to_vec()));
    assert_eq!(card(&steam)[2], ("Steam ID", String::from("76561198016676609")));
}

#[test]
fn test_071_a_steam_id_that_cannot_be_found_is_shown_as_n_a() {
    let steam = steam_id(1001, &mut |_| Err(Failure::NotFound));
    assert_eq!(card(&steam)[2], ("Steam ID", String::from("N/A")));
}

#[test]
fn test_072_the_player_card_with_no_selected_player_says_so() {
    assert_eq!(player_card(None, &SteamId::Missing)[0].1, "No player selected");
}

fn winner(recording: &Recording) -> String {
    let rows = recording.match_rows();
    rows.into_iter().find(|(label, _)| *label == "Winner").map(|(_, value)| value).unwrap_or_default()
}

fn two_teams_of_two() -> Game {
    let slots =
        vec![Slot::human(1, 2, "Alice"), Slot::human(2, 2, "Ann"), Slot::human(3, 3, "Bob"), Slot::human(4, 3, "Ben")];
    Game { slots, ..Game::default() }
}

#[test]
fn test_073_winner_is_shown_after_ranked() {
    let rows = one_game(&[sync(1000)]).match_rows();
    let ranked = rows.iter().position(|(label, _)| *label == "Ranked").unwrap();
    assert_eq!(rows[ranked + 1].0, "Winner");
}

#[test]
fn test_074_a_winning_team_of_one_is_shown_by_the_players_name() {
    assert_eq!(winner(&one_game(&[sync(1000), resign(2)])), "Alice");
}

#[test]
fn test_075_a_winning_team_of_more_than_one_is_shown_by_its_number() {
    assert_eq!(winner(&read(two_teams_of_two(), &[sync(1000), resign(3)])), "Team 1");
}

#[test]
fn test_076_no_recorded_winner_is_shown_as_n_a() {
    assert_eq!(winner(&one_game(&[sync(1000)])), "N/A");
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
fn test_435_a_player_who_typed_i_r_winner_won() {
    assert_eq!(outcome_after(I_R_WINNER, 0), "Won");
}

#[test]
fn test_436_the_opponent_of_a_player_who_typed_i_r_winner_lost() {
    assert_eq!(outcome_after(I_R_WINNER, 1), "Lost");
}

#[test]
fn test_437_a_player_who_typed_black_death_won() {
    assert_eq!(outcome_after(BLACK_DEATH, 0), "Won");
}

#[test]
fn test_438_the_opponent_of_a_player_who_typed_black_death_lost() {
    assert_eq!(outcome_after(BLACK_DEATH, 1), "Lost");
}

#[test]
fn test_439_a_cheat_code_decides_no_outcome_in_a_match_without_cheats() {
    assert_eq!(outcome_with(0, I_R_WINNER, 0), "N/A");
}

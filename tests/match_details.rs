mod synthetic;

use aoe2_rec_parser::{Recording, parse, shown};
use synthetic::{Game, Slot, recording, sync};

fn read(game: Game) -> Recording {
    parse(&recording(&game, &[sync(1000)])).unwrap()
}

fn unranked_setting(game: Game, label: &str) -> String {
    let rows = read(game).settings_shown();
    rows.into_iter().find(|(name, _)| *name == label).map(|(_, value)| value).unwrap_or_default()
}

#[test]
fn test_030_the_map_is_named() {
    assert_eq!(read(Game { map: 29, ..Game::default() }).settings.map, Some("Arena"));
}

#[test]
fn test_031_the_game_type_is_shown_by_its_short_name() {
    assert_eq!(read(Game { game_type: 13, ..Game::default() }).settings.game_type, Some("EW"));
}

#[test]
fn test_032_the_team_format_counts_ai_players() {
    let slots = vec![Slot::human(1, 2, "Alice"), Slot::computer(2, 2), Slot::human(3, 3, "Bob")];
    assert_eq!(read(Game { slots, ..Game::default() }).team_format(), "2v1");
}

#[test]
fn test_033_players_without_a_team_each_make_a_team_of_their_own() {
    let slots = vec![Slot::human(1, 1, "Alice"), Slot::human(2, 1, "Bob")];
    assert_eq!(read(Game { slots, ..Game::default() }).team_format(), "1v1");
}

#[test]
fn test_034_a_ranked_game_is_shown_as_ranked() {
    assert!(read(Game { ranked: 1, ..Game::default() }).settings.ranked);
}

#[test]
fn test_035_the_victory_condition_is_shown() {
    assert_eq!(unranked_setting(Game { victory: 1, ..Game::default() }, "Victory condition"), "Conquest");
}

#[test]
fn test_036_the_starting_age_is_shown() {
    assert_eq!(unranked_setting(Game { starting_age: 4, ..Game::default() }, "Starting age"), "Castle");
}

#[test]
fn test_037_the_starting_resources_are_shown() {
    assert_eq!(unranked_setting(Game { resources: 3, ..Game::default() }, "Starting resources"), "High");
}

#[test]
fn test_038_the_population_limit_is_shown() {
    assert_eq!(unranked_setting(Game { population: 150, ..Game::default() }, "Population limit"), "150");
}

#[test]
fn test_039_the_game_speed_is_shown_as_a_number() {
    assert_eq!(unranked_setting(Game { speed: 1.69, ..Game::default() }, "Game speed"), "1.7x");
}

#[test]
fn test_040_the_map_size_is_shown() {
    assert_eq!(unranked_setting(Game { map_dimension: 144, ..Game::default() }, "Map size"), "Small");
}

#[test]
fn test_041_the_reveal_map_setting_is_shown() {
    assert_eq!(unranked_setting(Game { reveal_map: 1, ..Game::default() }, "Reveal map"), "Explored");
}

#[test]
fn test_042_the_ai_difficulty_is_shown() {
    assert_eq!(unranked_setting(Game { difficulty: 1, ..Game::default() }, "AI difficulty"), "Hard");
}

#[test]
fn test_043_locked_teams_are_shown() {
    assert_eq!(unranked_setting(Game { lock_teams: 0, ..Game::default() }, "Teams locked"), "No");
}

#[test]
fn test_044_locked_speed_is_shown() {
    assert_eq!(unranked_setting(Game { lock_speed: 1, ..Game::default() }, "Speed locked"), "Yes");
}

#[test]
fn test_045_the_treaty_length_is_shown() {
    assert_eq!(unranked_setting(Game { treaty: 20, ..Game::default() }, "Treaty length"), "20 min");
}

#[test]
fn test_046_allowed_cheats_are_shown() {
    assert_eq!(unranked_setting(Game { cheats: 1, ..Game::default() }, "Cheats"), "Yes");
}

#[test]
fn test_047_the_full_tech_tree_is_shown() {
    assert_eq!(unranked_setting(Game { full_tech_tree: 1, ..Game::default() }, "Full tech tree"), "Yes");
}

#[test]
fn test_048_a_ranked_game_shows_no_settings() {
    assert_eq!(read(Game { ranked: 1, ..Game::default() }).settings_shown(), Vec::new());
}

#[test]
fn test_049_a_value_that_cannot_be_determined_is_shown_as_na() {
    assert_eq!(shown(read(Game { map: 999_999, ..Game::default() }).settings.map), "N/A");
}

fn alone(count: i32) -> Vec<Slot> {
    (1..=count).map(|number| Slot::human(number, 1, "Player")).collect()
}

#[test]
fn test_298_more_than_two_teams_of_one_player_are_free_for_all() {
    assert_eq!(read(Game { slots: alone(3), ..Game::default() }).team_format(), "Free for all");
}

#[test]
fn test_299_a_game_with_teams_not_locked_is_open_diplomacy() {
    assert_eq!(read(Game { lock_teams: 0, ..Game::default() }).team_format(), "Open diplomacy");
}

#[test]
fn test_300_open_diplomacy_holds_before_free_for_all() {
    assert_eq!(read(Game { lock_teams: 0, slots: alone(3), ..Game::default() }).team_format(), "Open diplomacy");
}

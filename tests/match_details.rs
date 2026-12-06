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
fn test_17_the_map_is_named() {
    assert_eq!(read(Game { map: 29, ..Game::default() }).settings.map, Some("Arena"));
}

#[test]
fn test_18_the_game_type_is_shown_by_its_short_name() {
    assert_eq!(read(Game { game_type: 13, ..Game::default() }).settings.game_type, Some("EW"));
}

#[test]
fn test_19_the_team_format_counts_ai_players() {
    let slots = vec![Slot::human(1, 2, "Alice"), Slot::computer(2, 2), Slot::human(3, 3, "Bob")];
    assert_eq!(read(Game { slots, ..Game::default() }).team_format(), "2v1");
}

#[test]
fn test_20_players_without_a_team_each_make_a_team_of_their_own() {
    let slots = vec![Slot::human(1, 1, "Alice"), Slot::human(2, 1, "Bob"), Slot::human(3, 1, "Carol")];
    assert_eq!(read(Game { slots, ..Game::default() }).team_format(), "1v1v1");
}

#[test]
fn test_21_a_ranked_game_is_shown_as_ranked() {
    assert!(read(Game { ranked: 1, ..Game::default() }).settings.ranked);
}

#[test]
fn test_22_the_victory_condition_is_shown() {
    assert_eq!(unranked_setting(Game { victory: 1, ..Game::default() }, "Victory condition"), "Conquest");
}

#[test]
fn test_23_the_starting_age_is_shown() {
    assert_eq!(unranked_setting(Game { starting_age: 4, ..Game::default() }, "Starting age"), "Castle");
}

#[test]
fn test_24_the_starting_resources_are_shown() {
    assert_eq!(unranked_setting(Game { resources: 3, ..Game::default() }, "Starting resources"), "High");
}

#[test]
fn test_25_the_population_limit_is_shown() {
    assert_eq!(unranked_setting(Game { population: 150, ..Game::default() }, "Population limit"), "150");
}

#[test]
fn test_26_the_game_speed_is_shown_as_a_number() {
    assert_eq!(unranked_setting(Game { speed: 1.69, ..Game::default() }, "Game speed"), "1.7x");
}

#[test]
fn test_27_the_map_size_is_shown() {
    assert_eq!(unranked_setting(Game { map_dimension: 144, ..Game::default() }, "Map size"), "Small");
}

#[test]
fn test_28_the_reveal_map_setting_is_shown() {
    assert_eq!(unranked_setting(Game { reveal_map: 1, ..Game::default() }, "Reveal map"), "Explored");
}

#[test]
fn test_29_the_ai_difficulty_is_shown() {
    assert_eq!(unranked_setting(Game { difficulty: 1, ..Game::default() }, "AI difficulty"), "Hard");
}

#[test]
fn test_30_locked_teams_are_shown() {
    assert_eq!(unranked_setting(Game { lock_teams: 0, ..Game::default() }, "Teams locked"), "No");
}

#[test]
fn test_31_locked_speed_is_shown() {
    assert_eq!(unranked_setting(Game { lock_speed: 1, ..Game::default() }, "Speed locked"), "Yes");
}

#[test]
fn test_32_the_treaty_length_is_shown() {
    assert_eq!(unranked_setting(Game { treaty: 20, ..Game::default() }, "Treaty length"), "20 min");
}

#[test]
fn test_33_allowed_cheats_are_shown() {
    assert_eq!(unranked_setting(Game { cheats: 1, ..Game::default() }, "Cheats"), "Yes");
}

#[test]
fn test_34_the_full_tech_tree_is_shown() {
    assert_eq!(unranked_setting(Game { full_tech_tree: 1, ..Game::default() }, "Full tech tree"), "Yes");
}

#[test]
fn test_35_a_ranked_game_shows_no_settings() {
    assert_eq!(read(Game { ranked: 1, ..Game::default() }).settings_shown(), Vec::new());
}

#[test]
fn test_36_a_value_that_cannot_be_determined_is_shown_as_na() {
    assert_eq!(shown(read(Game { map: 999_999, ..Game::default() }).settings.map), "N/A");
}

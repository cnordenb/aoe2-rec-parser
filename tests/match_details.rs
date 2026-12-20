mod synthetic;

use aoe2_rec_parser::{Recording, parse};
use synthetic::{Game, Slot, recording, sync};

fn read(game: Game) -> Recording {
    parse(&recording(&game, &[sync(1000)])).unwrap()
}

fn unranked_setting(game: Game, label: &str) -> String {
    let rows = read(game).settings_shown();
    rows.into_iter().find(|(name, _)| *name == label).map(|(_, value)| value).unwrap_or_default()
}

#[test]
fn test_014_the_victory_condition_is_shown() {
    assert_eq!(unranked_setting(Game { victory: 1, ..Game::default() }, "Victory condition"), "Conquest");
}

#[test]
fn test_015_the_starting_age_is_shown() {
    assert_eq!(unranked_setting(Game { starting_age: 4, ..Game::default() }, "Starting age"), "Castle");
}

#[test]
fn test_016_the_starting_resources_are_shown() {
    assert_eq!(unranked_setting(Game { resources: 3, ..Game::default() }, "Starting resources"), "High");
}

#[test]
fn test_017_the_population_limit_is_shown() {
    assert_eq!(unranked_setting(Game { population: 150, ..Game::default() }, "Population limit"), "150");
}

#[test]
fn test_018_the_game_speed_is_shown_as_a_number() {
    assert_eq!(unranked_setting(Game { speed: 1.69, ..Game::default() }, "Game speed"), "1.7x");
}

#[test]
fn test_019_the_map_size_is_shown() {
    assert_eq!(unranked_setting(Game { map_dimension: 144, ..Game::default() }, "Map size"), "Small");
}

#[test]
fn test_020_the_reveal_map_setting_is_shown() {
    assert_eq!(unranked_setting(Game { reveal_map: 1, ..Game::default() }, "Reveal map"), "Explored");
}

#[test]
fn test_021_the_ai_difficulty_is_shown() {
    assert_eq!(unranked_setting(Game { difficulty: 1, ..Game::default() }, "AI difficulty"), "Hard");
}

#[test]
fn test_022_locked_teams_are_shown() {
    assert_eq!(unranked_setting(Game { lock_teams: 0, ..Game::default() }, "Teams locked"), "No");
}

#[test]
fn test_023_locked_speed_is_shown() {
    assert_eq!(unranked_setting(Game { lock_speed: 1, ..Game::default() }, "Speed locked"), "Yes");
}

#[test]
fn test_024_the_treaty_length_is_shown() {
    assert_eq!(unranked_setting(Game { treaty: 20, ..Game::default() }, "Treaty length"), "20 min");
}

#[test]
fn test_025_allowed_cheats_are_shown() {
    assert_eq!(unranked_setting(Game { cheats: 1, ..Game::default() }, "Cheats"), "Yes");
}

#[test]
fn test_026_the_full_tech_tree_is_shown() {
    assert_eq!(unranked_setting(Game { full_tech_tree: 1, ..Game::default() }, "Full tech tree"), "Yes");
}

fn alone(count: i32) -> Vec<Slot> {
    (1..=count).map(|number| Slot::human(number, 1, "Player")).collect()
}

#[test]
fn test_141_more_than_two_teams_of_one_player_are_free_for_all() {
    assert_eq!(read(Game { slots: alone(3), ..Game::default() }).team_format(), "Free for all");
}

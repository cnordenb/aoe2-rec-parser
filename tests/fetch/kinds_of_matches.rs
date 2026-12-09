#[path = "server.rs"]
mod server;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use aoe2_rec_parser::{Batch, FetchCount, FetchError, FetchKind, fetch};
use server::{PROFILE, Server, downloads, listed};

fn fetched_any(server: &mut Server, folder: &str) -> Result<Batch, FetchError> {
    let any = (FetchCount::default(), FetchKind::Any);
    fetch(PROFILE, any, &downloads(folder), &mut |request| server.ask(request), &mut |_| {})
}

#[test]
fn test_225_ranked_1v1_is_chosen_when_no_choice_has_been_saved() {
    assert_eq!(FetchKind::default(), FetchKind::Ranked1v1);
}

#[test]
fn test_226_the_kind_of_matches_is_read_back_as_it_was_saved() {
    let saved = serde_json::to_string(&FetchKind::Any).unwrap();
    assert_eq!(serde_json::from_str::<FetchKind>(&saved).unwrap(), FetchKind::Any);
}

#[test]
fn test_227_any_asks_for_the_matches_of_every_leaderboard() {
    let mut server = Server::with(vec![listed(1, "rm_1v1")]);
    fetched_any(&mut server, "any_asked").unwrap();
    let expected = "https://data.aoe2companion.com/api/matches?profile_ids=8908806&page=1&per_page=50";
    assert_eq!(server.asked[0].url, expected);
}

#[test]
fn test_228_any_fetches_matches_of_every_leaderboard() {
    let mut server = Server::with(vec![listed(1, "ew_1v1"), listed(2, "rm_1v1"), listed(3, "unranked")]);
    assert_eq!(fetched_any(&mut server, "any_kept").unwrap().loaded.len(), 3);
}

#[test]
fn test_229_any_with_an_empty_match_list_says_the_profile_id_has_no_matches() {
    let error = fetched_any(&mut Server::with(Vec::new()), "any_empty").unwrap_err();
    assert_eq!(error.to_string(), "Profile ID 8908806 has no matches.");
}

#[test]
fn test_230_a_player_listed_with_profile_id_minus_1_does_not_stop_the_fetch() {
    let mut game = listed(1, "unranked");
    game["teams"][0]["players"][0]["profileId"] = serde_json::json!(-1);
    assert_eq!(fetched_any(&mut Server::with(vec![game]), "minus_one").unwrap().loaded.len(), 1);
}

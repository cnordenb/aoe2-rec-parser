#[path = "server.rs"]
mod server;
#[path = "../synthetic/mod.rs"]
mod synthetic;

use aoe2_rec_parser::FetchKind;

#[test]
fn test_107_ranked_1v1_is_chosen_when_no_choice_has_been_saved() {
    assert_eq!(FetchKind::default(), FetchKind::Ranked1v1);
}

#[test]
fn test_108_the_kind_of_matches_is_read_back_as_it_was_saved() {
    let saved = serde_json::to_string(&FetchKind::Any).unwrap();
    assert_eq!(serde_json::from_str::<FetchKind>(&saved).unwrap(), FetchKind::Any);
}

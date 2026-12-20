#[path = "../synthetic/mod.rs"]
mod synthetic;


use aoe2_rec_parser::gui::dialogs::options::Options;
use aoe2_rec_parser::Column;

#[test]
fn test_252_match_id_is_hidden_when_no_setting_was_saved() {
    assert!(Options::default().hidden.contains(&Column::MatchId));
}

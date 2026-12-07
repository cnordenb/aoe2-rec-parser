use aoe2_rec_parser::{DONATE, SOURCE, SUPPORT, THANKS, USAGE_RULES, about};

#[test]
fn test_017_support_shows_its_text() {
    let expected = concat!(
        "If you have any questions or feedback regarding AoE2 Rec Parser, you can reach out at ",
        "nordenbrink.fi/contact. You can also DM hjoerleif on Discord."
    );
    assert_eq!(SUPPORT.text(), expected);
}

#[test]
fn test_018_support_links_nordenbrink_fi_contact() {
    assert_eq!((SUPPORT.link, SUPPORT.url), ("nordenbrink.fi/contact", "https://nordenbrink.fi/contact"));
}

#[test]
fn test_019_donate_opens_ko_fi() {
    assert_eq!(DONATE, "https://ko-fi.com/hjoerleif");
}

#[test]
fn test_020_about_starts_with_the_name_and_version() {
    assert_eq!(about()[0], "AoE2 Rec Parser, version 26.12.0");
}

#[test]
fn test_021_about_names_its_creator() {
    assert_eq!(about()[1], "Created by Carl Nordenbrink, alias \"Hjörleif\".");
}

#[test]
fn test_022_about_shows_the_game_content_usage_rules_third() {
    let expected = concat!(
        "Age of Empires II © Microsoft Corporation. AoE2 Rec Parser was created under Microsoft's \"Game Content ",
        "Usage Rules\" using assets from Age of Empires II: Definitive Edition, and it is not endorsed by or ",
        "affiliated with Microsoft."
    );
    assert_eq!(about()[2], expected);
}

#[test]
fn test_023_game_content_usage_rules_links_xbox_com() {
    let expected = ("Game Content Usage Rules", "https://www.xbox.com/en-US/developers/rules");
    assert_eq!((USAGE_RULES.link, USAGE_RULES.url), expected);
}

#[test]
fn test_024_about_shows_the_programs_version() {
    assert!(about()[0].ends_with(&format!("version {}", env!("CARGO_PKG_VERSION"))));
}

#[test]
fn test_025_about_says_it_is_free_and_open_source_software() {
    let expected = "AoE2 Rec Parser is free and open source software: https://github.com/cnordenb/aoe2-rec-parser";
    assert_eq!(about()[3], expected);
}

#[test]
fn test_026_the_source_links_its_repository() {
    let repository = "https://github.com/cnordenb/aoe2-rec-parser";
    assert_eq!((SOURCE.link, SOURCE.url), (repository, repository));
}

#[test]
fn test_027_about_ends_with_its_thanks() {
    let expected = "Special thanks to happyleavesaoc for aoc-mgz and to Dennis Keil for the aoe2companion API.";
    assert_eq!(about()[4], expected);
}

#[test]
fn test_028_aoc_mgz_links_its_repository() {
    assert_eq!((THANKS[0].link, THANKS[0].url), ("aoc-mgz", "https://github.com/happyleavesaoc/aoc-mgz"));
}

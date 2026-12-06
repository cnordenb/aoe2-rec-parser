use std::path::Path;

use aoe2_rec_parser::load;

fn shown(name: &str) -> String {
    let sample = load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("temp").join(name)).unwrap();
    format!("{} {}", sample.played_at, sample.length)
}

#[test]
#[ignore = "needs temp/sample.aoe2record, a real recording kept out of Git"]
fn test_064_the_first_sample_gives_its_date_played_and_length() {
    assert_eq!(shown("sample.aoe2record"), "2026-10-17 17:09:15 UTC 00:27:36");
}

#[test]
#[ignore = "needs temp/sample2.aoe2record, a real recording kept out of Git"]
fn test_065_the_second_sample_gives_its_date_played_and_length() {
    assert_eq!(shown("sample2.aoe2record"), "2026-11-29 00:07:51 UTC 01:04:59");
}

#[test]
#[ignore = "needs temp/sample3.aoe2record, a real recording kept out of Git"]
fn test_066_the_third_sample_gives_its_date_played_and_length() {
    assert_eq!(shown("sample3.aoe2record"), "2026-11-20 17:40:04 UTC 01:09:26");
}

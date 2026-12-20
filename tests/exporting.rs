mod synthetic;

use aoe2_rec_parser::{Held, parse, recordings_csv};
use synthetic::{Game, recording, sync};

fn held(file: &str) -> Held {
    Held {
        file: String::from(file),
        path: std::path::PathBuf::from(file),
        recording: parse(&recording(&Game::default(), &[sync(1000)])).unwrap(),
        ticked: false,
        quoted: Vec::new(),
    }
}

#[test]
fn test_004_exported_values_are_separated_by_commas() {
    let first = recordings_csv(&[held("a,b")]).lines().nth(1).map(str::to_owned).unwrap();
    assert_eq!(first, "\"a,b\",N/A,1970-01-01 00:00:00 UTC,185872,Arabia,00:00:01,1v1,RM,Unranked,N/A,No");
}

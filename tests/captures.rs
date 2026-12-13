use std::fs;

use go_game_engine::{Captures, GameRecord, captures};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CapturesCase {
    name: String,
    game_record: GameRecord,
    captures: Captures,
}

#[test]
fn captures_are_counted_as_the_cases_say() {
    let path = format!("{}/test-cases/captures.json", env!("CARGO_MANIFEST_DIR"));
    let cases: Vec<CapturesCase> =
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    assert_ne!(cases.len(), 0, "no cases found");
    for case in cases {
        let captures = captures(&case.game_record).unwrap();
        assert_eq!(captures, case.captures, "{}", case.name);
    }
}

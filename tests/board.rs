use std::fs;

use go_game_engine::{GameRecord, Stone, stones_on_board};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BoardCase {
    name: String,
    game_record: GameRecord,
    stones: Vec<Stone>,
}

#[test]
fn boards_hold_the_stones_the_cases_say() {
    let path = format!("{}/test-cases/boards.json", env!("CARGO_MANIFEST_DIR"));
    let cases: Vec<BoardCase> = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    assert_ne!(cases.len(), 0, "no cases found");
    for case in cases {
        let stones = stones_on_board(&case.game_record).unwrap();
        assert_eq!(stones, case.stones, "{}", case.name);
    }
}

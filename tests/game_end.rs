use std::fs;

use go_game_engine::{GameEnd, GameRecord, game_end};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GameEndCase {
    name: String,
    game_record: GameRecord,
    game_end: Option<GameEnd>,
}

#[test]
fn games_end_as_the_cases_say() {
    let path = format!("{}/test-cases/game-ends.json", env!("CARGO_MANIFEST_DIR"));
    let cases: Vec<GameEndCase> = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    assert_ne!(cases.len(), 0, "no cases found");
    for case in cases {
        let game_end = game_end(&case.game_record).unwrap();
        assert_eq!(game_end, case.game_end, "{}", case.name);
    }
}

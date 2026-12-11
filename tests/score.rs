use std::fs;

use go_game_engine::{GameRecord, Score, score};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScoreCase {
    name: String,
    game_record: GameRecord,
    score: Score,
}

#[test]
fn games_are_scored_as_the_cases_say() {
    let path = format!("{}/test-cases/scores.json", env!("CARGO_MANIFEST_DIR"));
    let cases: Vec<ScoreCase> = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    assert_ne!(cases.len(), 0, "no cases found");
    for case in cases {
        let score = score(&case.game_record).unwrap();
        assert_eq!(score, case.score, "{}", case.name);
    }
}

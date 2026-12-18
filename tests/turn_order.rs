use std::fs;

use go_game_engine::{Color, GameRecord, color_to_move};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ColorToMoveCase {
    name: String,
    game_record: GameRecord,
    color_to_move: Color,
}

#[test]
fn the_color_to_move_is_as_the_cases_say() {
    let path = format!(
        "{}/test-cases/colors-to-move.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let cases: Vec<ColorToMoveCase> =
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    assert_ne!(cases.len(), 0, "no cases found");
    for case in cases {
        let color = color_to_move(&case.game_record).unwrap();
        assert_eq!(color, case.color_to_move, "{}", case.name);
    }
}

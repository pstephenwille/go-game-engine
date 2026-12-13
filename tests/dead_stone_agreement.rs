use std::fs;

use go_game_engine::{
    DueMove, GameRecord, Move, Point, Stone, check_move, connected_stones, due_move,
};
use serde::Deserialize;

fn read(name: &str) -> String {
    let path = format!("{}/test-cases/{name}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DueMoveCase {
    name: String,
    game_record: GameRecord,
    due_move: Option<DueMove>,
}

#[test]
fn due_moves_are_as_the_cases_say() {
    let cases: Vec<DueMoveCase> = serde_json::from_str(&read("due-moves.json")).unwrap();
    assert_ne!(cases.len(), 0, "no cases found");
    for case in cases {
        let due_move = due_move(&case.game_record).unwrap();
        assert_eq!(due_move, case.due_move, "{}", case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MoveCheckCase {
    name: String,
    game_record: GameRecord,
    #[serde(rename = "move")]
    next_move: Move,
    problem: Option<String>,
}

#[test]
fn moves_are_judged_as_the_cases_say() {
    let cases: Vec<MoveCheckCase> = serde_json::from_str(&read("move-checks.json")).unwrap();
    assert_ne!(cases.len(), 0, "no cases found");
    for case in cases {
        let problem = check_move(&case.game_record, &case.next_move)
            .unwrap()
            .map(|problem| problem.code().to_owned());
        assert_eq!(problem, case.problem, "{}", case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ConnectedStonesCase {
    name: String,
    game_record: GameRecord,
    point: Point,
    stones: Vec<Stone>,
}

#[test]
fn connected_stones_are_as_the_cases_say() {
    let cases: Vec<ConnectedStonesCase> =
        serde_json::from_str(&read("connected-stones.json")).unwrap();
    assert_ne!(cases.len(), 0, "no cases found");
    for case in cases {
        let stones = connected_stones(&case.game_record, case.point).unwrap();
        assert_eq!(
            in_reading_order(stones),
            in_reading_order(case.stones),
            "{}",
            case.name
        );
    }
}

/// The order of connected Stones means nothing, so cases need not match it.
fn in_reading_order(mut stones: Vec<Stone>) -> Vec<Stone> {
    stones.sort_by(|first, second| {
        (first.point.row, first.point.column)
            .partial_cmp(&(second.point.row, second.point.column))
            .unwrap()
    });
    stones
}

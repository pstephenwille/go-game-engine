use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use go_game_engine::{GameRecord, Move, Point, check_move};
use serde::Deserialize;

const DOMAIN_FIXTURES: &str = "node_modules/@pstephenwille/go-game-domain/fixtures/game-record";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlacementCase {
    name: String,
    game_record: GameRecord,
    point: Point,
    problem: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CorruptCase {
    name: String,
    game_record: serde_json::Value,
    error: String,
}

fn read(relative_path: impl AsRef<Path>) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative_path);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn domain_fixtures() -> Vec<PathBuf> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join(DOMAIN_FIXTURES);
    fs::read_dir(&directory)
        .unwrap_or_else(|error| panic!("{}: {error}; run pnpm install", directory.display()))
        .map(|entry| entry.unwrap().path())
        .collect()
}

fn check_unread_record(game_record: serde_json::Value) -> Result<(), Box<dyn Error>> {
    let game_record: GameRecord = serde_json::from_value(game_record)?;
    check_move(&game_record, &Move::Pass)?;
    Ok(())
}

#[test]
fn placements_are_judged_as_the_cases_say() {
    let cases: Vec<PlacementCase> =
        serde_json::from_str(&read("test-cases/placements.json")).unwrap();
    assert_ne!(cases.len(), 0, "no cases found");
    for case in cases {
        let placement = Move::Placement { point: case.point };
        let problem = check_move(&case.game_record, &placement)
            .unwrap()
            .map(|problem| problem.code().to_owned());
        assert_eq!(problem, case.problem, "{}", case.name);
    }
}

#[test]
fn corrupt_game_records_are_errors() {
    let cases: Vec<CorruptCase> =
        serde_json::from_str(&read("test-cases/corrupt-game-records.json")).unwrap();
    assert_ne!(cases.len(), 0, "no cases found");
    for case in cases {
        let error = check_unread_record(case.game_record)
            .expect_err(&case.name)
            .to_string();
        assert!(error.contains(&case.error), "{}: {error}", case.name);
    }
}

#[test]
fn every_move_in_the_domain_fixtures_is_legal() {
    let fixtures = domain_fixtures();
    assert_ne!(fixtures.len(), 0, "no domain fixtures found");
    for fixture in fixtures {
        let game_record: GameRecord = serde_json::from_str(&read(&fixture)).unwrap();
        let mut replayed = GameRecord {
            game_id: None,
            black_player_id: None,
            white_player_id: None,
            board_size: game_record.board_size,
            started_at: None,
            moves: Vec::new(),
            winner: None,
            scores: None,
        };
        for next_move in game_record.moves {
            let problem = check_move(&replayed, &next_move).unwrap();
            assert_eq!(problem, None, "{}", fixture.display());
            replayed.moves.push(next_move);
        }
    }
}

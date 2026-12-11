use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use go_game_engine::{GameRecord, Move, Point, check_placement};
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
    let new_point = Point {
        column: 1.0,
        row: 1.0,
    };
    check_placement(&game_record, new_point)?;
    Ok(())
}

#[test]
fn placements_are_judged_as_the_cases_say() {
    let cases: Vec<PlacementCase> =
        serde_json::from_str(&read("test-cases/placements.json")).unwrap();
    assert_ne!(cases.len(), 0, "no cases found");
    for case in cases {
        let problem = check_placement(&case.game_record, case.point)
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
fn every_placement_in_the_domain_fixtures_is_legal() {
    let fixtures = domain_fixtures();
    assert_ne!(fixtures.len(), 0, "no domain fixtures found");
    for fixture in fixtures {
        let game_record: GameRecord = serde_json::from_str(&read(&fixture)).unwrap();
        let mut replayed = GameRecord {
            board_size: game_record.board_size,
            moves: Vec::new(),
        };
        for next_move in game_record.moves {
            let Move::Placement { point } = next_move else {
                continue;
            };
            let problem = check_placement(&replayed, point).unwrap();
            assert_eq!(problem, None, "{}", fixture.display());
            replayed.moves.push(next_move);
        }
    }
}

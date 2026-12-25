use serde::{Deserialize, Serialize};

use crate::stone::Color;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GameRecord {
    pub game_id: Option<String>,
    pub black_player_id: Option<String>,
    pub white_player_id: Option<String>,
    pub board_size: u8,
    pub started_at: Option<String>,
    pub moves: Vec<Move>,
    pub winner: Option<Color>,
    pub scores: Option<RecordedScores>,
}

/// The result recorded at Game End. The engine never reads it, and works out
/// the score from the Moves instead.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedScores {
    pub black: f64,
    pub white: f64,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Move {
    Placement {
        point: Point,
    },
    Pass,
    Resignation,
    DeadStoneProposal {
        candidates: Vec<Point>,
    },
    /// Only White's Acceptance of a Dead Stone Proposal may carry candidates.
    Acceptance {
        #[serde(default)]
        candidates: Vec<Point>,
    },
    Dispute,
}

/// Coordinates are floating point because JavaScript callers can pass any
/// number, and one that names no Point is an illegal Placement, not an
/// unreadable one.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Point {
    pub column: f64,
    pub row: f64,
}

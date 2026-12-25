use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GameRecord {
    pub game_id: Option<String>,
    pub black_player_id: Option<String>,
    pub white_player_id: Option<String>,
    pub board_size: u8,
    pub moves: Vec<Move>,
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

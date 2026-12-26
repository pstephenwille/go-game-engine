use serde::{Deserialize, Serialize};

use crate::board::{Board, CorruptGameRecord, Replay};
use crate::game_record::{GameRecord, Point};
use crate::stone::Color;

const KOMI: f64 = 7.5;

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Score {
    pub black: ColorScore,
    pub white: ColorScore,
    pub komi: f64,
    pub winner: Color,
    pub margin: f64,
    pub dead_stones: Vec<Point>,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorScore {
    pub stones: usize,
    pub surrounded_points: Vec<Point>,
    /// Includes Komi for White.
    pub total: f64,
}

impl ColorScore {
    fn on(board: &Board, color: Color, komi: f64) -> Self {
        let stones = board.stone_count(color);
        let surrounded_points = board.points_surrounded_by(color);
        #[expect(
            clippy::cast_precision_loss,
            reason = "a Board has far too few Points to lose any"
        )]
        let area = (stones + surrounded_points.len()) as f64;
        Self {
            stones,
            surrounded_points,
            total: area + komi,
        }
    }
}

/// Scores the Board as it stands, whether or not the Game has ended. After an
/// Acceptance, the Dead Stones are already off the Board.
///
/// # Errors
///
/// Fails when the Game Record contains an illegal move.
pub fn score(game_record: &GameRecord) -> Result<Score, CorruptGameRecord> {
    let Replay {
        board, dead_stones, ..
    } = Replay::of(game_record)?;
    let black = ColorScore::on(&board, Color::Black, 0.0);
    let white = ColorScore::on(&board, Color::White, KOMI);
    let winner = if black.total > white.total {
        Color::Black
    } else {
        Color::White
    };
    Ok(Score {
        komi: KOMI,
        winner,
        margin: (black.total - white.total).abs(),
        black,
        white,
        dead_stones: dead_stones.into_iter().map(|stone| stone.point).collect(),
    })
}

/**
 * Unfinished: <https://github.com/pstephenwille/go-game-org-ai/issues/25>
 */
#[must_use]
pub fn is_close_game(margin: f64) -> bool {
    margin < 2.0
}

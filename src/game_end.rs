use serde::{Deserialize, Serialize};

use crate::game_record::Move;
use crate::stone::Color;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(tag = "reason", rename_all = "kebab-case")]
pub enum GameEnd {
    Passes,
    #[serde(rename_all = "camelCase")]
    Resignation {
        resigned_color: Color,
    },
}

impl GameEnd {
    /// White must pass last, so a Black Pass after a White Pass ends nothing.
    pub(crate) fn after(moves: &[Move]) -> Option<Self> {
        let next_color = Color::to_move_after(moves.len());
        match (moves, next_color) {
            ([.., Move::Pass, Move::Pass], Color::Black) => Some(Self::Passes),
            ([.., Move::Resignation], _) => Some(Self::Resignation {
                resigned_color: next_color.opponent(),
            }),
            _ => None,
        }
    }
}

use serde::{Deserialize, Serialize};

use crate::game_record::Point;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Color {
    Black,
    White,
}

impl Color {
    /// Black moves first and the turns alternate, so the number of Moves
    /// already made settles whose turn it is.
    #[must_use]
    pub fn to_move_after(move_count: usize) -> Self {
        if move_count.is_multiple_of(2) {
            Self::Black
        } else {
            Self::White
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Stone {
    pub color: Color,
    pub point: Point,
}

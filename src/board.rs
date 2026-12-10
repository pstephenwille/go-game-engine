use std::fmt;

use crate::game_record::{GameRecord, Move, Point};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacementProblem {
    PointOffBoard,
    PointOccupied,
}

impl PlacementProblem {
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::PointOffBoard => "point-off-board",
            Self::PointOccupied => "point-occupied",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct CorruptGameRecord {
    move_number: usize,
    problem: PlacementProblem,
}

impl fmt::Display for CorruptGameRecord {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "The Game Record is corrupt: move {} is illegal ({})",
            self.move_number,
            self.problem.code()
        )
    }
}

impl std::error::Error for CorruptGameRecord {}

struct Board {
    size: u8,
    occupied_points: Vec<Point>,
}

impl Board {
    fn replay(game_record: &GameRecord) -> Result<Self, CorruptGameRecord> {
        let mut board = Self {
            size: game_record.board_size,
            occupied_points: Vec::new(),
        };
        for (index, Move::Placement { point }) in game_record.moves.iter().enumerate() {
            if let Some(problem) = board.problem_with_placement(*point) {
                return Err(CorruptGameRecord {
                    move_number: index + 1,
                    problem,
                });
            }
            board.occupied_points.push(*point);
        }
        Ok(board)
    }

    fn problem_with_placement(&self, point: Point) -> Option<PlacementProblem> {
        if !self.contains(point) {
            return Some(PlacementProblem::PointOffBoard);
        }
        if self.occupied_points.contains(&point) {
            return Some(PlacementProblem::PointOccupied);
        }
        None
    }

    fn contains(&self, point: Point) -> bool {
        self.has_line(point.column) && self.has_line(point.row)
    }

    fn has_line(&self, coordinate: f64) -> bool {
        (1.0..=f64::from(self.size)).contains(&coordinate) && coordinate.fract() == 0.0
    }
}

/// Reports why a Placement is illegal, or `None` when it is legal.
///
/// # Errors
///
/// Fails when the Game Record itself contains an illegal move, because blaming
/// the new Placement for bad stored data would mislead the Player.
pub fn check_placement(
    game_record: &GameRecord,
    point: Point,
) -> Result<Option<PlacementProblem>, CorruptGameRecord> {
    Ok(Board::replay(game_record)?.problem_with_placement(point))
}

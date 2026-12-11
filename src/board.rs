use std::fmt;

use crate::game_end::GameEnd;
use crate::game_record::{GameRecord, Move, Point};
use crate::stone::{Color, Stone};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlacementProblem {
    PointOffBoard,
    PointOccupied,
    SelfCapture,
    SituationalSuperko,
    GameEnded,
}

impl PlacementProblem {
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::PointOffBoard => "point-off-board",
            Self::PointOccupied => "point-occupied",
            Self::SelfCapture => "self-capture",
            Self::SituationalSuperko => "situational-superko",
            Self::GameEnded => "game-ended",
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

/// What Situational Superko compares: the same Board with the other Player's
/// turn next is a different state.
#[derive(PartialEq)]
struct GameState {
    board: Board,
    next_color: Color,
}

struct Replay {
    board: Board,
    states: Vec<GameState>,
}

impl Replay {
    fn of(game_record: &GameRecord) -> Result<Self, CorruptGameRecord> {
        let mut replay = Self::start(game_record.board_size);
        for (index, next_move) in game_record.moves.iter().enumerate() {
            let has_ended = GameEnd::after(&game_record.moves[..index]).is_some();
            let outcome = if has_ended {
                Err(PlacementProblem::GameEnded)
            } else {
                replay.make(next_move, Color::to_move_after(index))
            };
            outcome.map_err(|problem| CorruptGameRecord {
                move_number: index + 1,
                problem,
            })?;
        }
        Ok(replay)
    }

    fn start(board_size: u8) -> Self {
        let board = Board {
            size: board_size,
            stones: Vec::new(),
        };
        Self {
            states: vec![GameState {
                board: board.clone(),
                next_color: Color::to_move_after(0),
            }],
            board,
        }
    }

    fn make(&mut self, next_move: &Move, color: Color) -> Result<(), PlacementProblem> {
        let Move::Placement { point } = *next_move else {
            self.give_turn_to(color.opponent());
            return Ok(());
        };
        let stone = Stone { color, point };
        if let Some(problem) = self.problem_with(stone) {
            return Err(problem);
        }
        self.place(stone);
        Ok(())
    }

    fn give_turn_to(&mut self, next_color: Color) {
        self.states.push(GameState {
            board: self.board.clone(),
            next_color,
        });
    }

    fn place(&mut self, stone: Stone) {
        let state = self.state_after(stone);
        self.board = state.board.clone();
        self.states.push(state);
    }

    fn problem_with(&self, stone: Stone) -> Option<PlacementProblem> {
        self.board
            .problem_with(stone)
            .or_else(|| self.superko_problem_with(stone))
    }

    fn superko_problem_with(&self, stone: Stone) -> Option<PlacementProblem> {
        self.states
            .contains(&self.state_after(stone))
            .then_some(PlacementProblem::SituationalSuperko)
    }

    fn state_after(&self, stone: Stone) -> GameState {
        GameState {
            board: self.board.after(stone),
            next_color: stone.color.opponent(),
        }
    }
}

#[derive(Clone)]
struct Board {
    size: u8,
    stones: Vec<Stone>,
}

/// Stones are listed oldest first, so equal Boards can list them differently.
impl PartialEq for Board {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size
            && self.stones.len() == other.stones.len()
            && self.stones.iter().all(|stone| other.stones.contains(stone))
    }
}

impl Board {
    fn problem_with(&self, stone: Stone) -> Option<PlacementProblem> {
        if !self.contains(stone.point) {
            return Some(PlacementProblem::PointOffBoard);
        }
        if self.stone_at(stone.point).is_some() {
            return Some(PlacementProblem::PointOccupied);
        }
        if self.is_self_capture(stone) {
            return Some(PlacementProblem::SelfCapture);
        }
        None
    }

    fn is_self_capture(&self, stone: Stone) -> bool {
        let board_after = self.after(stone);
        !board_after.has_liberty(&board_after.group_of(stone))
    }

    fn after(&self, stone: Stone) -> Self {
        let mut board = self.clone();
        board.place(stone);
        board
    }

    fn place(&mut self, stone: Stone) {
        self.stones.push(stone);
        for neighbor in self.neighbors_of(stone.point) {
            if neighbor.color != stone.color {
                self.remove_if_captured(neighbor);
            }
        }
    }

    fn remove_if_captured(&mut self, stone: Stone) {
        let group = self.group_of(stone);
        if !self.has_liberty(&group) {
            self.stones.retain(|stone| !group.contains(stone));
        }
    }

    /// Finds the Stones connected to this one, itself included.
    fn group_of(&self, stone: Stone) -> Vec<Stone> {
        let mut group = vec![stone];
        let mut next = 0;
        while let Some(member) = group.get(next).copied() {
            for neighbor in self.neighbors_of(member.point) {
                if neighbor.color == stone.color && !group.contains(&neighbor) {
                    group.push(neighbor);
                }
            }
            next += 1;
        }
        group
    }

    fn has_liberty(&self, group: &[Stone]) -> bool {
        group
            .iter()
            .flat_map(|stone| self.points_beside(stone.point))
            .any(|point| self.stone_at(point).is_none())
    }

    fn neighbors_of(&self, point: Point) -> Vec<Stone> {
        self.points_beside(point)
            .filter_map(|beside| self.stone_at(beside))
            .collect()
    }

    fn points_beside(&self, Point { column, row }: Point) -> impl Iterator<Item = Point> {
        [
            (column - 1.0, row),
            (column + 1.0, row),
            (column, row - 1.0),
            (column, row + 1.0),
        ]
        .into_iter()
        .map(|(column, row)| Point { column, row })
        .filter(|point| self.contains(*point))
    }

    fn stone_at(&self, point: Point) -> Option<Stone> {
        self.stones
            .iter()
            .copied()
            .find(|stone| stone.point == point)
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
    let stone = Stone {
        color: Color::to_move_after(game_record.moves.len()),
        point,
    };
    if game_end(game_record)?.is_some() {
        return Ok(Some(PlacementProblem::GameEnded));
    }
    Ok(Replay::of(game_record)?.problem_with(stone))
}

/// Reports how the Game ended, or `None` while it goes on.
///
/// # Errors
///
/// Fails when the Game Record contains an illegal move.
pub fn game_end(game_record: &GameRecord) -> Result<Option<GameEnd>, CorruptGameRecord> {
    Replay::of(game_record)?;
    Ok(GameEnd::after(&game_record.moves))
}

/// Lists the Stones on the Board after the Game Record's Moves, oldest first.
///
/// # Errors
///
/// Fails when the Game Record contains an illegal move.
pub fn stones_on_board(game_record: &GameRecord) -> Result<Vec<Stone>, CorruptGameRecord> {
    Ok(Replay::of(game_record)?.board.stones)
}

use serde::{Deserialize, Serialize};
use std::fmt;

use crate::game_end::GameEnd;
use crate::game_record::{GameRecord, Move, Point};
use crate::stage::{DueMove, Stage};
use crate::stone::{Color, Stone};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveProblem {
    PointOffBoard,
    PointOccupied,
    SelfCapture,
    SituationalSuperko,
    GameEnded,
    DeadStoneProposalDue,
    AnswerDue,
    NoDeadStoneProposalDue,
    NoCandidatesToAnswer,
    CandidatesNotAllowed,
    PointEmpty,
    OwnStone,
}

impl MoveProblem {
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::PointOffBoard => "point-off-board",
            Self::PointOccupied => "point-occupied",
            Self::SelfCapture => "self-capture",
            Self::SituationalSuperko => "situational-superko",
            Self::GameEnded => "game-ended",
            Self::DeadStoneProposalDue => "dead-stone-proposal-due",
            Self::AnswerDue => "answer-due",
            Self::NoDeadStoneProposalDue => "no-dead-stone-proposal-due",
            Self::NoCandidatesToAnswer => "no-candidates-to-answer",
            Self::CandidatesNotAllowed => "candidates-not-allowed",
            Self::PointEmpty => "point-empty",
            Self::OwnStone => "own-stone",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct CorruptGameRecord {
    move_number: usize,
    problem: MoveProblem,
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

/// How many of the other Player's Stones each Color has captured. Dead Stones
/// are removed by agreement, not captured, so they are not counted.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
pub struct Captures {
    pub black: usize,
    pub white: usize,
}

pub(crate) struct Replay {
    pub(crate) board: Board,
    pub(crate) dead_stones: Vec<Stone>,
    captures: Captures,
    states: Vec<GameState>,
    stage: Stage,
    next_color: Color,
}

impl Replay {
    pub(crate) fn of(game_record: &GameRecord) -> Result<Self, CorruptGameRecord> {
        let mut replay = Self::start(game_record.board_size);
        for (index, next_move) in game_record.moves.iter().enumerate() {
            if let Some(problem) = replay.problem_with(next_move) {
                return Err(CorruptGameRecord {
                    move_number: index + 1,
                    problem,
                });
            }
            replay.make(next_move);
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
                next_color: Color::Black,
            }],
            board,
            dead_stones: Vec::new(),
            captures: Captures::default(),
            stage: Stage::START,
            next_color: Color::Black,
        }
    }

    /// Makes a Move already found legal.
    fn make(&mut self, next_move: &Move) {
        let color = self.next_color;
        self.next_color = color_after(next_move, color);
        if let Move::Placement { point } = next_move {
            self.place(Stone {
                color,
                point: *point,
            });
        } else {
            self.give_turn_to(self.next_color);
        }
        self.remove_dead_stones(self.stage.dead_stones_accepted_by(next_move));
        self.stage = self.stage.after(next_move, color);
    }

    fn remove_dead_stones(&mut self, candidates: Vec<Point>) {
        for candidate in candidates {
            for stone in self.board.connected_stones(candidate) {
                if !self.dead_stones.contains(&stone) {
                    self.dead_stones.push(stone);
                }
            }
        }
        self.board
            .stones
            .retain(|stone| !self.dead_stones.contains(stone));
    }

    fn problem_with(&self, next_move: &Move) -> Option<MoveProblem> {
        let color = self.next_color;
        match (&self.stage, next_move) {
            (Stage::Ended(_), _) => Some(MoveProblem::GameEnded),
            (_, Move::Resignation)
            | (Stage::WhitesAnswerDue { .. } | Stage::BlacksAnswerDue { .. }, Move::Dispute) => {
                None
            }
            (Stage::ProposalDue, Move::DeadStoneProposal { candidates })
            | (Stage::WhitesAnswerDue { .. }, Move::Acceptance { candidates }) => {
                self.board.problem_with_candidates(candidates, color)
            }
            (Stage::BlacksAnswerDue { .. }, Move::Acceptance { candidates }) => {
                (!candidates.is_empty()).then_some(MoveProblem::CandidatesNotAllowed)
            }
            (Stage::WhitesAnswerDue { .. } | Stage::BlacksAnswerDue { .. }, _) => {
                Some(MoveProblem::AnswerDue)
            }
            (Stage::ProposalDue, Move::Placement { .. } | Move::Pass) => {
                Some(MoveProblem::DeadStoneProposalDue)
            }
            (_, Move::Acceptance { .. } | Move::Dispute) => Some(MoveProblem::NoCandidatesToAnswer),
            (_, Move::DeadStoneProposal { .. }) => Some(MoveProblem::NoDeadStoneProposalDue),
            (_, Move::Placement { point }) => self.placement_problem_with(Stone {
                color,
                point: *point,
            }),
            (_, Move::Pass) => None,
        }
    }

    fn give_turn_to(&mut self, next_color: Color) {
        self.states.push(GameState {
            board: self.board.clone(),
            next_color,
        });
    }

    fn place(&mut self, stone: Stone) {
        let opponent = stone.color.opponent();
        let opponent_stones_before = self.board.stone_count(opponent);
        let state = self.state_after(stone);
        self.board = state.board.clone();
        self.states.push(state);
        let captured = opponent_stones_before - self.board.stone_count(opponent);
        match stone.color {
            Color::Black => self.captures.black += captured,
            Color::White => self.captures.white += captured,
        }
    }

    fn placement_problem_with(&self, stone: Stone) -> Option<MoveProblem> {
        self.board
            .problem_with(stone)
            .or_else(|| self.superko_problem_with(stone))
    }

    fn superko_problem_with(&self, stone: Stone) -> Option<MoveProblem> {
        self.states
            .contains(&self.state_after(stone))
            .then_some(MoveProblem::SituationalSuperko)
    }

    fn state_after(&self, stone: Stone) -> GameState {
        GameState {
            board: self.board.after(stone),
            next_color: stone.color.opponent(),
        }
    }
}

/// Every Dispute gives Black the next Turn, since White always passes last.
fn color_after(next_move: &Move, color: Color) -> Color {
    match next_move {
        Move::Dispute => Color::Black,
        _ => color.opponent(),
    }
}

#[derive(Clone)]
pub(crate) struct Board {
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
    fn problem_with(&self, stone: Stone) -> Option<MoveProblem> {
        if !self.contains(stone.point) {
            return Some(MoveProblem::PointOffBoard);
        }
        if self.stone_at(stone.point).is_some() {
            return Some(MoveProblem::PointOccupied);
        }
        if self.is_self_capture(stone) {
            return Some(MoveProblem::SelfCapture);
        }
        None
    }

    fn problem_with_candidates(
        &self,
        candidates: &[Point],
        proposer: Color,
    ) -> Option<MoveProblem> {
        candidates
            .iter()
            .find_map(|candidate| self.problem_with_candidate(*candidate, proposer))
    }

    fn problem_with_candidate(&self, candidate: Point, proposer: Color) -> Option<MoveProblem> {
        if !self.contains(candidate) {
            return Some(MoveProblem::PointOffBoard);
        }
        match self.color_at(candidate) {
            None => Some(MoveProblem::PointEmpty),
            Some(color) if color == proposer => Some(MoveProblem::OwnStone),
            Some(_) => None,
        }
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
        self.connected_points(stone.point)
            .into_iter()
            .filter_map(|point| self.stone_at(point))
            .collect()
    }

    fn connected_stones(&self, point: Point) -> Vec<Stone> {
        self.stone_at(point)
            .map(|stone| self.group_of(stone))
            .unwrap_or_default()
    }

    /// Finds the connected Points that hold the same Color as this one, or
    /// that are empty like it, itself included.
    fn connected_points(&self, point: Point) -> Vec<Point> {
        let color = self.color_at(point);
        let mut connected = vec![point];
        let mut next = 0;
        while let Some(member) = connected.get(next).copied() {
            for beside in self.points_beside(member) {
                if self.color_at(beside) == color && !connected.contains(&beside) {
                    connected.push(beside);
                }
            }
            next += 1;
        }
        connected
    }

    pub(crate) fn stone_count(&self, color: Color) -> usize {
        self.stones
            .iter()
            .filter(|stone| stone.color == color)
            .count()
    }

    pub(crate) fn points_surrounded_by(&self, color: Color) -> Vec<Point> {
        self.points()
            .filter(|point| self.color_at(*point).is_none())
            .filter(|point| self.is_surrounded_by(color, *point))
            .collect()
    }

    fn is_surrounded_by(&self, color: Color, empty_point: Point) -> bool {
        let bordering_colors: Vec<Color> = self
            .connected_points(empty_point)
            .into_iter()
            .flat_map(|point| self.neighbors_of(point))
            .map(|stone| stone.color)
            .collect();
        bordering_colors.contains(&color) && !bordering_colors.contains(&color.opponent())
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

    fn points(&self) -> impl Iterator<Item = Point> {
        (1..=self.size).flat_map(|row| {
            (1..=self.size).map(move |column| Point {
                column: column.into(),
                row: row.into(),
            })
        })
    }

    fn color_at(&self, point: Point) -> Option<Color> {
        self.stone_at(point).map(|stone| stone.color)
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

/// Reports why a Move by the Player whose turn it is would be illegal, or
/// `None` when it is legal.
///
/// # Errors
///
/// Fails when the Game Record itself contains an illegal move, because blaming
/// the new Move for bad stored data would mislead the Player.
pub fn check_move(
    game_record: &GameRecord,
    next_move: &Move,
) -> Result<Option<MoveProblem>, CorruptGameRecord> {
    Ok(Replay::of(game_record)?.problem_with(next_move))
}

/// Reports how the Game ended, or `None` while it goes on.
///
/// # Errors
///
/// Fails when the Game Record contains an illegal move.
pub fn game_end(game_record: &GameRecord) -> Result<Option<GameEnd>, CorruptGameRecord> {
    Ok(Replay::of(game_record)?.stage.game_end())
}

/// Reports whether a Dead Stone Proposal or its answer is due, or `None`
/// when any Move may be made or the Game has ended.
///
/// # Errors
///
/// Fails when the Game Record contains an illegal move.
pub fn due_move(game_record: &GameRecord) -> Result<Option<DueMove>, CorruptGameRecord> {
    Ok(Replay::of(game_record)?.stage.due_move())
}

/// Lists the Stones on the Board after the Game Record's Moves, oldest first.
///
/// # Errors
///
/// Fails when the Game Record contains an illegal move.
pub fn stones_on_board(game_record: &GameRecord) -> Result<Vec<Stone>, CorruptGameRecord> {
    Ok(board_after(game_record)?.stones)
}

/// Lists the Stone on a Point and every Stone connected to it, or nothing
/// when the Point is empty.
///
/// # Errors
///
/// Fails when the Game Record contains an illegal move.
pub fn connected_stones(
    game_record: &GameRecord,
    point: Point,
) -> Result<Vec<Stone>, CorruptGameRecord> {
    Ok(Replay::of(game_record)?.board.connected_stones(point))
}

/// Counts the Stones each Color has captured so far.
///
/// # Errors
///
/// Fails when the Game Record contains an illegal move.
pub fn captures(game_record: &GameRecord) -> Result<Captures, CorruptGameRecord> {
    Ok(Replay::of(game_record)?.captures)
}

fn board_after(game_record: &GameRecord) -> Result<Board, CorruptGameRecord> {
    Ok(Replay::of(game_record)?.board)
}

/// Reports whose Turn it is. Turns alternate, except that every Dispute
/// gives Black the next Turn, as AGA Rule 10 resumes play with the opponent
/// of the last Player to pass.
///
/// # Errors
///
/// Fails when the Game Record contains an illegal move.
pub fn color_to_move(game_record: &GameRecord) -> Result<Color, CorruptGameRecord> {
    Ok(Replay::of(game_record)?.next_color)
}

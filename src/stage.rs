use serde::{Deserialize, Serialize};

use crate::game_end::GameEnd;
use crate::game_record::{Move, Point};
use crate::stone::Color;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DueMove {
    DeadStoneProposal,
    Answer,
}

/// Where a Game stands between Moves. AGA Rules 9 and 10 allow one Dead
/// Stone agreement, so after a Dispute two Passes end the Game instead.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Stage {
    Playing {
        previous_move_was_pass: bool,
        disputed: bool,
    },
    ProposalDue,
    WhitesAnswerDue {
        proposal: Vec<Point>,
    },
    BlacksAnswerDue {
        accepted_proposal: Vec<Point>,
        whites_candidates: Vec<Point>,
    },
    Ended(GameEnd),
}

impl Stage {
    pub(crate) const START: Self = Self::Playing {
        previous_move_was_pass: false,
        disputed: false,
    };

    /// White must pass last, so a Black Pass after a White Pass changes
    /// nothing.
    pub(crate) fn after(&self, next_move: &Move, color: Color) -> Self {
        match (self, next_move) {
            (_, Move::Resignation) => Self::Ended(GameEnd::Resignation {
                resigned_color: color,
            }),
            (
                Self::Playing {
                    previous_move_was_pass: true,
                    disputed,
                },
                Move::Pass,
            ) if color == Color::White => {
                if *disputed {
                    Self::Ended(GameEnd::Passes)
                } else {
                    Self::ProposalDue
                }
            }
            (Self::Playing { disputed, .. }, next_move) => Self::Playing {
                previous_move_was_pass: matches!(next_move, Move::Pass),
                disputed: *disputed,
            },
            (Self::ProposalDue, Move::DeadStoneProposal { candidates }) => Self::WhitesAnswerDue {
                proposal: candidates.clone(),
            },
            (Self::WhitesAnswerDue { proposal }, Move::Acceptance { candidates })
                if !candidates.is_empty() =>
            {
                Self::BlacksAnswerDue {
                    accepted_proposal: proposal.clone(),
                    whites_candidates: candidates.clone(),
                }
            }
            (
                Self::WhitesAnswerDue { .. } | Self::BlacksAnswerDue { .. },
                Move::Acceptance { .. },
            ) => Self::Ended(GameEnd::Acceptance),
            (Self::WhitesAnswerDue { .. } | Self::BlacksAnswerDue { .. }, Move::Dispute) => {
                Self::Playing {
                    previous_move_was_pass: false,
                    disputed: true,
                }
            }
            (stage, _) => stage.clone(),
        }
    }

    /// The candidates that become Dead Stones if this Move ends the Game.
    pub(crate) fn dead_stones_accepted_by(&self, next_move: &Move) -> Vec<Point> {
        match (self, next_move) {
            (Self::WhitesAnswerDue { proposal }, Move::Acceptance { candidates })
                if candidates.is_empty() =>
            {
                proposal.clone()
            }
            (
                Self::BlacksAnswerDue {
                    accepted_proposal,
                    whites_candidates,
                },
                Move::Acceptance { .. },
            ) => [accepted_proposal.as_slice(), whites_candidates.as_slice()].concat(),
            _ => Vec::new(),
        }
    }

    pub(crate) fn due_move(&self) -> Option<DueMove> {
        match self {
            Self::ProposalDue => Some(DueMove::DeadStoneProposal),
            Self::WhitesAnswerDue { .. } | Self::BlacksAnswerDue { .. } => Some(DueMove::Answer),
            Self::Playing { .. } | Self::Ended(_) => None,
        }
    }

    pub(crate) fn game_end(&self) -> Option<GameEnd> {
        match self {
            Self::Ended(game_end) => Some(*game_end),
            _ => None,
        }
    }
}

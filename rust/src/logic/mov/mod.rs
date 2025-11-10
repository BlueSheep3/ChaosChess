use super::{
	board::Board,
	piece::{Piece, PieceKind},
	pos::Pos,
	rule::RuleSet,
};
use std::fmt::{self, Debug, Display};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Move {
	pub from: Pos,
	pub to: Pos,
}

impl Move {
	pub fn new(from: Pos, to: Pos) -> Self {
		Self { from, to }
	}
}

impl Display for Move {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(f, "{}{}", self.from, self.to)
	}
}

impl Debug for Move {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		<Self as Display>::fmt(self, f)
	}
}

pub fn try_move(board: Board, rules: &RuleSet, mov: Move) -> Option<Board> {
	todo!()
}

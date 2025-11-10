use super::{
	BOARD_LEN,
	piece::{Piece, PieceKind},
	pos::Pos,
};
use std::ops::{Index, IndexMut};

#[derive(Debug, Clone)]
pub struct Board {
	spaces: [[Option<Piece>; BOARD_LEN]; BOARD_LEN],
	en_passant: Vec<Pos>,
	// required to make castling through a pos that is in check illegal
	castle_en_passant: Vec<Pos>,
}

impl Board {
	pub const fn new_empty() -> Self {
		Self {
			spaces: [[None; _]; _],
			en_passant: Vec::new(),
			castle_en_passant: Vec::new(),
		}
	}

	pub const fn new_standard() -> Self {
		use PieceKind::{Bishop as B, King as K, Knight as N, Pawn as P, Queen as Q, Rook as R};

		const fn w(k: PieceKind) -> Option<Piece> {
			Some(Piece::white(k))
		}
		const fn b(k: PieceKind) -> Option<Piece> {
			Some(Piece::black(k))
		}

		Self {
			spaces: [
				[w(R), w(N), w(B), w(Q), w(K), w(B), w(N), w(R)],
				[w(P); _],
				[None; _],
				[None; _],
				[None; _],
				[None; _],
				[b(P); _],
				[b(R), b(N), b(B), b(Q), b(K), b(B), b(N), b(R)],
			],
			en_passant: Vec::new(),
			castle_en_passant: Vec::new(),
		}
	}
}

impl Index<Pos> for Board {
	type Output = Option<Piece>;

	fn index(&self, pos: Pos) -> &Self::Output {
		let space = self
			.spaces
			.get(pos.y() as usize)
			.and_then(|row| row.get(pos.x() as usize));
		// SAFETY: Pos is guaranteed to be in bounds
		unsafe { space.unwrap_unchecked() }
	}
}

impl IndexMut<Pos> for Board {
	fn index_mut(&mut self, pos: Pos) -> &mut Self::Output {
		let space = self
			.spaces
			.get_mut(pos.y() as usize)
			.and_then(|row| row.get_mut(pos.x() as usize));
		// SAFETY: Pos is guaranteed to be in bounds
		unsafe { space.unwrap_unchecked() }
	}
}

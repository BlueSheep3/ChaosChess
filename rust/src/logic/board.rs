use super::{
	BOARD_LEN, Move,
	piece::{Piece, PieceColor, PieceKind},
	pos::Pos,
};

#[derive(Debug, Clone)]
pub struct Board {
	pub pieces: Pieces,

	en_passant: Vec<(usize, Pos)>,
	// required to make castling through a pos that is in check illegal
	castle_en_passant: Vec<Pos>,
}

impl Board {
	pub fn new_empty() -> Self {
		Self {
			pieces: Pieces::default(),
			en_passant: Vec::new(),
			castle_en_passant: Vec::new(),
		}
	}

	pub fn new_standard() -> Self {
		use PieceKind::{Bishop as B, King as K, Knight as N, Pawn as P, Queen as Q, Rook as R};

		let piece_kinds = [R, N, B, Q, K, B, N, R];
		let mut pieces = Pieces::default();

		for x in 0..8 {
			let kind = piece_kinds[x as usize];
			let _ = pieces.add_piece(Pos::new(x, 0).unwrap(), Piece::white(kind));
			let _ = pieces.add_piece(Pos::new(x, 1).unwrap(), Piece::white(P));
			let _ = pieces.add_piece(Pos::new(x, 6).unwrap(), Piece::black(P));
			let _ = pieces.add_piece(Pos::new(x, 7).unwrap(), Piece::black(kind));
		}

		Self {
			pieces,
			en_passant: Vec::new(),
			castle_en_passant: Vec::new(),
		}
	}
}

pub use pieces_internals::{PieceInst, PieceInstMut, Pieces};
mod pieces_internals {
	use super::{BOARD_LEN, Move, Piece, Pos};
	use std::collections::HashMap;

	#[derive(Debug, Clone, Default)]
	pub struct Pieces {
		id_lookup: HashMap<usize, (Pos, Piece)>,
		pos_to_id: [[Option<usize>; BOARD_LEN]; BOARD_LEN],
		next_piece_id: usize,
	}

	#[derive(Debug, Clone, Copy)]
	pub struct PieceInst<'a> {
		pos_piece: &'a (Pos, Piece),
		id: usize,
	}

	#[derive(Debug)]
	pub struct PieceInstMut<'a> {
		id_lookup: &'a mut HashMap<usize, (Pos, Piece)>,
		pos_to_id: &'a mut [[Option<usize>; BOARD_LEN]; BOARD_LEN],
		this_id: usize,
	}

	impl Pieces {
		#[must_use]
		pub fn add_piece<'a>(&'a mut self, pos: Pos, piece: Piece) -> Option<PieceInstMut<'a>> {
			let id = &mut self.pos_to_id[pos.y() as usize][pos.x() as usize]?;
			*id = self.next_piece_id;
			self.next_piece_id += 1;

			self.id_lookup.insert(*id, (pos, piece));
			Some(PieceInstMut {
				id_lookup: &mut self.id_lookup,
				pos_to_id: &mut self.pos_to_id,
				this_id: *id,
			})
		}

		pub fn get<'a>(&'a self, pos: Pos) -> Option<PieceInst<'a>> {
			let id = self.pos_to_id[pos.y() as usize][pos.x() as usize]?;
			let pos_piece = self.id_lookup.get(&id).unwrap();
			Some(PieceInst { pos_piece, id })
		}

		pub fn get_mut<'a>(&'a mut self, pos: Pos) -> Option<PieceInstMut<'a>> {
			let id = self.pos_to_id[pos.y() as usize][pos.x() as usize]?;
			Some(PieceInstMut {
				id_lookup: &mut self.id_lookup,
				pos_to_id: &mut self.pos_to_id,
				this_id: id,
			})
		}

		pub fn by_id<'a>(&'a self, id: usize) -> Option<PieceInst<'a>> {
			let pos_piece = self.id_lookup.get(&id)?;
			Some(PieceInst { pos_piece, id })
		}

		pub fn by_id_mut<'a>(&'a mut self, id: usize) -> Option<PieceInstMut<'a>> {
			if !self.id_lookup.contains_key(&id) {
				return None;
			}
			Some(PieceInstMut {
				id_lookup: &mut self.id_lookup,
				pos_to_id: &mut self.pos_to_id,
				this_id: id,
			})
		}

		// will always replace to, even when there is an empty space at from
		pub fn move_replace(&mut self, mov: Move) {
			if let Some(replacing) = self.get_mut(mov.to) {
				replacing.remove();
			}
			if let Some(mut moving) = self.get_mut(mov.from) {
				assert!(moving.relocate(mov.to));
			}
		}

		pub fn swap(&mut self, a: Pos, b: Pos) {
			let piece = self.get_mut(a).map(|x| {
				let p = x.pos_piece().1;
				x.remove();
				p
			});

			if let Some(mut y) = self.get_mut(b) {
				assert!(y.relocate(a));
			}

			if let Some(piece) = piece {
				self.add_piece(b, piece).unwrap();
			}
		}
	}

	impl PieceInst<'_> {
		pub const fn pos(self) -> Pos {
			self.pos_piece.0
		}

		pub const fn piece(self) -> Piece {
			self.pos_piece.1
		}

		pub const fn id(self) -> usize {
			self.id
		}
	}

	impl<'a> PieceInstMut<'a> {
		pub fn pos_piece(&self) -> &(Pos, Piece) {
			self.id_lookup.get(&self.this_id).unwrap()
		}

		pub fn pos(&self) -> &Pos {
			&self.pos_piece().0
		}

		pub fn piece(&self) -> &Piece {
			&self.pos_piece().1
		}

		pub fn piece_mut(&mut self) -> &mut Piece {
			&mut self.id_lookup.get_mut(&self.this_id).unwrap().1
		}

		pub const fn id(&self) -> usize {
			self.this_id
		}

		#[must_use]
		pub fn relocate(&mut self, pos: Pos) -> bool {
			let [to_x, to_y] = [pos.x() as usize, pos.y() as usize];
			if self.pos_to_id[to_y][to_x].is_some() {
				return false;
			}
			let from_pos = self.pos();
			let [from_x, from_y] = [from_pos.x() as usize, from_pos.y() as usize];

			self.pos_to_id[from_y][from_x] = None;
			self.pos_to_id[to_y][to_x] = Some(self.this_id);

			self.id_lookup.get_mut(&self.this_id).unwrap().0 = pos;
			true
		}

		pub fn remove(self) {
			let pos = *self.pos();
			self.pos_to_id[pos.y() as usize][pos.x() as usize] = None;
			self.id_lookup.remove(&self.this_id);
		}

		pub fn into_shared<'b>(self) -> PieceInst<'b>
		where
			'a: 'b,
		{
			let pos_piece = self.id_lookup.get(&self.this_id).unwrap();
			PieceInst {
				pos_piece,
				id: self.this_id,
			}
		}
	}
}

fn foo() {
	let mut pieces = Pieces::default();

	let _ = pieces.add_piece(Pos::new_const::<0, 0>(), Piece::white(PieceKind::Rook));
	let _ = pieces.add_piece(Pos::new_const::<1, 0>(), Piece::black(PieceKind::Bishop));

	let mov = Move::new(Pos::new_const::<0, 0>(), Pos::new_const::<1, 0>());

	let Some(rook) = pieces.get(mov.from) else {
		return;
	};
	assert!(rook.piece().kind == PieceKind::Rook);

	if let Some(bishop) = pieces.get_mut(mov.to) {
		assert!(bishop.piece().color == PieceColor::Black);
		bishop.remove();
	};

	let mut rook = pieces.get_mut(mov.from).unwrap();
	let _ = rook.relocate(mov.to);
}

use super::{
	BOARD_LEN, Move,
	piece::{Piece, PieceKind},
	pos::Pos,
};
use std::mem;
use thiserror::Error;

#[derive(Debug, Clone)]
pub struct Board {
	pub pieces: Pieces,

	// linked positions that can be used right now
	active_links: Vec<LinkedPos>,
	// linked positions that will replace the active ones, once this turn ends
	future_links: Vec<LinkedPos>,
}

#[derive(Debug, Clone, Copy)]
pub struct LinkedPos {
	pub pos: Pos,
	pub id: usize,
	pub is_en_passant: bool,
}

impl Board {
	pub fn from_pieces(pieces: Pieces) -> Self {
		Self {
			pieces,
			active_links: Vec::new(),
			future_links: Vec::new(),
		}
	}

	pub fn new_empty() -> Self {
		Self::from_pieces(Pieces::default())
	}

	#[rustfmt::skip]
	pub fn new_standard() -> Self {
		use PieceKind::{Bishop as B, King as K, Knight as N, Pawn as P, Queen as Q, Rook as R};

		let piece_kinds = [R, N, B, Q, K, B, N, R];
		let mut pieces = Pieces::default();

		for x in 0..BOARD_LEN as u8 {
			let kind = piece_kinds[x as usize];
			pieces.add_piece(Pos::from_u8(x, 0).unwrap(), Piece::white(kind)).unwrap();
			pieces.add_piece(Pos::from_u8(x, 1).unwrap(), Piece::white(P)).unwrap();
			pieces.add_piece(Pos::from_u8(x, 6).unwrap(), Piece::black(P)).unwrap();
			pieces.add_piece(Pos::from_u8(x, 7).unwrap(), Piece::black(kind)).unwrap();
		}

		Self::from_pieces(pieces)
	}

	pub fn active_links(&self) -> &Vec<LinkedPos> {
		&self.active_links
	}
	pub fn future_links(&self) -> &Vec<LinkedPos> {
		&self.future_links
	}

	pub fn get_active_links_at(&self, pos: Pos) -> impl Iterator<Item = LinkedPos> {
		self.active_links
			.iter()
			.copied()
			.filter(move |ep| ep.pos == pos)
	}

	pub fn push_future_link(&mut self, pos: Pos, id: usize, is_en_passant: bool) {
		self.future_links.push(LinkedPos {
			pos,
			id,
			is_en_passant,
		});
	}

	pub fn move_future_links_to_active(&mut self) {
		self.active_links = mem::take(&mut self.future_links);
	}
}

#[allow(unused_imports)]
pub use pieces_internals::{PieceInst, PieceInstMut, Pieces};
mod pieces_internals {
	use super::{BOARD_LEN, Move, Piece, Pos};

	#[derive(Debug, Clone, Default)]
	pub struct Pieces {
		// Make sure to NEVER clean up any existing None values,
		// because you are not allowed to assign an id to a new piece
		// that was previously used by another piece.
		// For example: a link might still reference a dead piece.
		// Also, the length of this is used to assign new ids.
		id_lookup: Vec<Option<(Pos, Piece)>>,

		pos_to_id: Box<[[Option<usize>; BOARD_LEN]; BOARD_LEN]>,
	}

	#[derive(Debug, Clone, Copy)]
	pub struct PieceInst<'a> {
		pos_piece: &'a (Pos, Piece),
		id: usize,
	}

	#[derive(Debug)]
	pub struct PieceInstMut<'a> {
		id_lookup: &'a mut Vec<Option<(Pos, Piece)>>,
		pos_to_id: &'a mut [[Option<usize>; BOARD_LEN]; BOARD_LEN],
		id: usize,
	}

	#[allow(dead_code)]
	impl Pieces {
		#[must_use]
		pub fn add_piece(&mut self, pos: Pos, piece: Piece) -> Option<PieceInstMut<'_>> {
			let id = &mut self.pos_to_id[pos.y() as usize][pos.x() as usize];
			if id.is_some() {
				return None;
			}
			let id = *id.insert(self.id_lookup.len());
			self.id_lookup.push(Some((pos, piece)));
			Some(PieceInstMut {
				id_lookup: &mut self.id_lookup,
				pos_to_id: &mut self.pos_to_id,
				id,
			})
		}

		pub fn get(&self, pos: Pos) -> Option<PieceInst<'_>> {
			let id = self.pos_to_id[pos.y() as usize][pos.x() as usize]?;
			let pos_piece = self.id_lookup[id].as_ref().unwrap();
			Some(PieceInst { pos_piece, id })
		}

		pub fn get_mut(&mut self, pos: Pos) -> Option<PieceInstMut<'_>> {
			let id = self.pos_to_id[pos.y() as usize][pos.x() as usize]?;
			Some(PieceInstMut {
				id_lookup: &mut self.id_lookup,
				pos_to_id: &mut self.pos_to_id,
				id,
			})
		}

		pub fn by_id(&self, id: usize) -> Option<PieceInst<'_>> {
			let pos_piece = self.id_lookup.get(id)?.as_ref()?;
			Some(PieceInst { pos_piece, id })
		}

		pub fn by_id_mut(&mut self, id: usize) -> Option<PieceInstMut<'_>> {
			_ = self.id_lookup.get(id)?.as_ref()?;
			Some(PieceInstMut {
				id_lookup: &mut self.id_lookup,
				pos_to_id: &mut self.pos_to_id,
				id,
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
			let id_a = self.pos_to_id[a.y() as usize][a.x() as usize];
			let id_b = self.pos_to_id[b.y() as usize][b.x() as usize];
			if let Some(id_a) = id_a {
				self.id_lookup[id_a].as_mut().unwrap().0 = b;
			}
			if let Some(id_b) = id_b {
				self.id_lookup[id_b].as_mut().unwrap().0 = a;
			}
			self.pos_to_id[a.y() as usize][a.x() as usize] = id_b;
			self.pos_to_id[b.y() as usize][b.x() as usize] = id_a;
		}

		pub fn clone_id_to(&mut self, id: usize, to: Pos) -> Option<PieceInstMut<'_>> {
			if self.get(to).is_some() {
				return None;
			}
			let piece = self.by_id(id)?.piece();
			self.add_piece(to, piece)
		}

		/// # Order
		///
		/// The order that these elements are returned in is unspecified and may not be portable
		/// (meaning it may change across different versions).
		/// If the order of these is in any way visible you must sort this first.
		pub fn unordered_inst_iter(&self) -> impl Iterator<Item = PieceInst<'_>> {
			self.id_lookup
				.iter()
				.enumerate()
				.filter_map(|(id, p)| p.as_ref().map(|p| (id, p)))
				.map(|(id, pos_piece)| PieceInst { pos_piece, id })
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

	#[allow(dead_code)]
	impl<'a> PieceInstMut<'a> {
		pub fn pos_piece(&self) -> &(Pos, Piece) {
			self.id_lookup[self.id].as_ref().unwrap()
		}

		pub fn pos(&self) -> &Pos {
			&self.pos_piece().0
		}

		pub fn piece(&self) -> &Piece {
			&self.pos_piece().1
		}

		pub fn piece_mut(&mut self) -> &mut Piece {
			&mut self.id_lookup[self.id].as_mut().unwrap().1
		}

		pub const fn id(&self) -> usize {
			self.id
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
			self.pos_to_id[to_y][to_x] = Some(self.id);

			self.id_lookup[self.id].as_mut().unwrap().0 = pos;
			true
		}

		pub fn remove(self) {
			let pos = *self.pos();
			self.pos_to_id[pos.y() as usize][pos.x() as usize] = None;
			self.id_lookup[self.id] = None;
		}

		pub fn into_shared(self) -> PieceInst<'a> {
			let pos_piece = self.id_lookup[self.id].as_ref().unwrap();
			PieceInst {
				pos_piece,
				id: self.id,
			}
		}
	}
}

impl Pieces {
	pub fn to_fen(&self) -> String {
		let mut output = String::new();
		for y in (0..BOARD_LEN as u8).rev() {
			let mut empty_counter: u32 = 0;
			for x in 0..BOARD_LEN as u8 {
				match self.get(Pos::from_u8(x, y).unwrap()) {
					Some(p) => {
						if empty_counter != 0 {
							output += &empty_counter.to_string();
							empty_counter = 0;
						}
						if !p.piece().visible {
							output.push('?');
						}
						if p.piece().has_moved {
							output.push('!');
						}
						output.push(p.piece().to_fen_char());
					}
					None => empty_counter += 1,
				}
			}
			if empty_counter != 0 {
				output += &empty_counter.to_string();
			}
			output.push('/');
		}
		output.pop();
		output
	}

	#[allow(dead_code)]
	pub fn from_fen(fen: &str) -> Result<Self, FenParseError> {
		let mut pieces = Self::default();
		let ranks = fen.trim().split('/');
		for (y, rank) in ranks.enumerate() {
			let mut next_has_moved = false;
			let mut next_is_invisible = false;
			let mut x: usize = 0;
			for c in rank.chars() {
				if c == '!' {
					if next_has_moved {
						return Err(FenParseError::MisplacedModifier);
					}
					next_has_moved = true;
				} else if c == '?' {
					if next_is_invisible {
						return Err(FenParseError::MisplacedModifier);
					}
					next_is_invisible = true;
				} else if let Some(n) = c.to_digit(10) {
					if next_has_moved || next_is_invisible {
						return Err(FenParseError::MisplacedModifier);
					}
					// TODO make this work when this number is multiple digits long
					x = x.saturating_add(n as usize);
				} else {
					let Some(piece) = Piece::from_fen_char(c, next_has_moved, !next_is_invisible)
					else {
						return Err(FenParseError::UknownChar(c));
					};
					let Some(pos) = Pos::from_usize(x, BOARD_LEN - y - 1) else {
						return Err(FenParseError::OutOfBoundsPiecePlacement(x, y));
					};
					pieces.add_piece(pos, piece).unwrap();
					x = x.saturating_add(1);
					next_has_moved = false;
					next_is_invisible = false;
				}
			}
			if next_has_moved || next_is_invisible {
				return Err(FenParseError::MisplacedModifier);
			}
		}
		Ok(pieces)
	}
}

#[allow(dead_code)]
#[derive(Debug, Error)]
pub enum FenParseError {
	#[error("tried to place a piece out of bounds: x = {}, y = {}", .0, .1)]
	OutOfBoundsPiecePlacement(usize, usize),

	#[error("misplaced modifier character")]
	MisplacedModifier,

	#[error("don't know what the character '{}' means", .0)]
	UknownChar(char),
}

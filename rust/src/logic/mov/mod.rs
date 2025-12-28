use crate::logic::BOARD_LEN;

use super::{
	PlayerColor, Rule, WinState,
	board::{Board, PieceInst},
	piece::{Piece, PieceColor, PieceKind, PieceValue},
	pos::Pos,
	rule::RuleSet,
};
use godot::{
	meta::{ByValue, FromGodot, GodotConvert, ToArg, ToGodot},
	prelude::{ConvertError, Vector2i, Vector4i},
};
use std::{
	fmt::{self, Debug, Display},
	str::FromStr,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Move {
	pub from: Pos,
	pub to: Pos,
}

impl Move {
	pub fn new(from: Pos, to: Pos) -> Self {
		Self { from, to }
	}

	pub fn delta(self) -> Vector2i {
		Vector2i::new(
			self.to.x() as i32 - self.from.x() as i32,
			self.to.y() as i32 - self.from.y() as i32,
		)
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

impl FromStr for Move {
	// TODO better error type
	type Err = ();

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		if s.len() != 4 || !s.is_ascii() {
			return Err(());
		}
		let (f, t) = s.split_at(2);
		Ok(Self::new(f.parse()?, t.parse()?))
	}
}

impl GodotConvert for Move {
	type Via = Vector4i;
}
impl ToGodot for Move {
	type Pass = ByValue;
	fn to_godot(&self) -> ToArg<'_, Self::Via, Self::Pass> {
		let from = self.from.to_godot();
		let to = self.to.to_godot();
		Vector4i::new(from.x, from.y, to.x, to.y)
	}
}
impl FromGodot for Move {
	fn try_from_godot(via: Self::Via) -> Result<Self, ConvertError> {
		let from = Pos::try_from_godot(Vector2i::new(via.x, via.y))?;
		let to = Pos::try_from_godot(Vector2i::new(via.z, via.w))?;
		Ok(Self::new(from, to))
	}
}

pub fn try_move(
	board: Board,
	mov: Move,
	this_player: PlayerColor,
	rules: &RuleSet,
) -> Option<(WinState, Board)> {
	// TODO check legality of move

	try_valid_move(board, mov, this_player, rules)
}

pub fn try_valid_move(
	mut board: Board,
	mov: Move,
	this_player: PlayerColor,
	rules: &RuleSet,
) -> Option<(WinState, Board)> {
	// ######################
	// # POSSIBILITY CHECKS #
	// ######################

	let from_inst = board.pieces.get(mov.from)?;
	let from_piece = from_inst.piece();
	let from_id = from_inst.id();

	match (this_player, from_piece.color) {
		(PlayerColor::White, PieceColor::White) | (PlayerColor::Black, PieceColor::Black) => (),
		_ => return None,
	}

	if !is_possible_move(from_piece, mov, rules) {
		return None;
	}

	// ###################
	// # VALIDITY CHECKS #
	// ###################

	if is_move_between_blocked(&board, mov, from_piece, rules) {
		return None;
	}

	let is_takable = match board.pieces.get(mov.to) {
		None => board.get_active_existing_links_at(mov.to).any(|(p, ep)| {
			(!ep || from_piece.kind == PieceKind::Pawn)
				&& is_piece_takable(from_piece, p.piece(), rules)
		}),
		Some(p) => is_piece_takable(from_piece, p.piece(), rules),
	};

	// FIXME If pawns are immortal and black moves a pawn by 2 and then a white pawn
	// tries to en passant it, the current implementation will still allow this move,
	// and will simply not kill the black pawn.
	// What should happen is that the move is counted as invalid, because a pawn can only
	// do a taking move if it is actually taking something.
	// This means, to decide whether this is a take, you have to see if the kill_piece
	// function fails or not.

	let this_move_is_a_take = if is_takable && is_possible_take(from_piece, mov, rules) {
		if rules.is_enabled(Rule::KingCantTake) && from_piece.kind == PieceKind::King {
			return None;
		}
		true
	} else if is_possible_walk(from_piece, mov, rules) && board.pieces.get(mov.to).is_none() {
		false
	} else {
		return None;
	};

	// check if a castle is valid
	let castle_rook_id = if is_castle_move(from_piece, mov.delta()) {
		Some(get_castle_rook(&board, mov, from_piece.color)?)
	} else {
		None
	};

	// ###################
	// # KILLING PROCESS #
	// ###################

	let mut win_state = WinState::new(false, false);

	// kill immediate piece
	if let Some(to_piece) = board.pieces.get(mov.to) {
		debug_assert!(this_move_is_a_take);
		let id = to_piece.id();
		let (new_board, new_win_state) = kill_piece(board, from_id, id, rules)?;
		board = new_board;
		win_state = win_state.or(new_win_state);
	}

	if this_move_is_a_take {
		// kill pieces at linked positions
		for link in board.get_active_links_at(mov.to).collect::<Vec<_>>() {
			if board.pieces.by_id(link.id).is_none() {
				continue;
			}
			// This uses from_piece, which describes what the piece looked like at the
			// start of the move. However it might have changed during this process, due
			// to the kill_piece calls. The piece might have dissapeared during that time
			// as well though, which would stop all future en passant attempts, which i
			// think is a weirder and more common side effect, which this avoids.
			if link.is_en_passant && from_piece.kind != PieceKind::Pawn {
				continue;
			}
			if let Some((new_board, new_win_state)) =
				kill_piece(board.clone(), from_id, link.id, rules)
			{
				board = new_board;
				win_state = win_state.or(new_win_state);
			}
		}
	}

	// ####################################
	// # RELOCATING (AND LINKING) PROCESS #
	// ####################################

	// the kill_piece above might have killed this piece as well
	if board.pieces.get(mov.from).is_some() {
		// the NOTES specify that, during a castle, the king should move first
		// and then the rook. As a consequence, this means that the king may trigger
		// a kill or other side effects and only after all of that is finished should
		// the rook move. The implementation below is only correct because these events
		// CURRENTLY dont have any side effects.

		// do the castle movement
		// even when this is a castle move, the rook might have been
		// killed earlier during this move. in that case, just only move the king.
		if let Some(rook_id) = castle_rook_id
			&& let Some(rook) = board.pieces.by_id(rook_id)
		{
			// when moving exactly 2 spaces, they run into each other,
			// so you have to use swap instead of relocate
			if mov.to == rook.pos() {
				board.pieces.swap(mov.from, mov.to);
			} else {
				assert!(
					board.pieces.get_mut(mov.from).unwrap().relocate(mov.to),
					"mov.to should be empty during a castle"
				);
				let dir = mov.delta().sign();
				let rook_pos = mov.to.strict_add([-dir.x, -dir.y]);
				// this may fail if the rook tries to move to the same
				// position where it already was, in that case we just do nothing
				_ = board.pieces.by_id_mut(rook_id).unwrap().relocate(rook_pos);
			}
		} else {
			// this performs regular relocation
			// this is also used during a castle if the rook no longer exists
			assert!(
				board.pieces.get_mut(mov.from).unwrap().relocate(mov.to),
				"kill should guarantee that mov.to is empty"
			);
		}

		// using mov.to to access the piece is a bit weird,
		// maybe you should get its id before relocating it and that use that here
		let from_inst = board.pieces.get(mov.to).unwrap();
		let piece = from_inst.piece();
		let id = from_inst.id();
		let delta = mov.delta();

		// place en passant links on pawn double move
		if is_pawn_double_move(piece, delta) {
			let en_passant_pos = mov.to.strict_add([0, -pawn_forward(piece)]);
			board.push_future_link(en_passant_pos, id, true);
		}

		// place linked positions when castling
		if castle_rook_id.is_some() {
			let dir = delta.sign();
			let mut pos = mov.from;
			while pos != mov.to {
				board.push_future_link(pos, id, false);
				pos = pos.strict_add([dir.x, dir.y]);
			}
		}
	}

	Some((win_state, board))
}

pub fn find_all_promotable_pieces<'a>(
	board: &'a Board,
	rules: &RuleSet,
) -> impl Iterator<Item = PieceInst<'a>> {
	board.pieces.unordered_inst_iter().filter(|p| {
		let piece = p.piece();
		if piece.kind != PieceKind::Pawn {
			return false;
		}
		let min_black_rank = if rules.is_enabled(Rule::EarlyPromote) {
			2
		} else {
			0
		};
		match piece.color {
			PieceColor::White => p.pos().y() >= (BOARD_LEN - 1) as u8 - min_black_rank,
			PieceColor::Black => p.pos().y() <= min_black_rank,
		}
	})
}

fn is_piece_blocked(mover: Piece, blocker: Piece, _rules: &RuleSet) -> bool {
	mover.color == blocker.color
}

fn is_piece_takable(attacker: Piece, victim: Piece, _rules: &RuleSet) -> bool {
	attacker.color != victim.color
}

// invariant: killing a piece at a pos X will guarantee that the space at X will be empty.
// assumes that piece_id is an id of a piece that exists on this board.
fn kill_piece(
	mut board: Board,
	attacker_id: usize,
	victim_id: usize,
	rules: &RuleSet,
) -> Option<(Board, WinState)> {
	let victim = board
		.pieces
		.by_id(victim_id)
		.expect("piece_id should be the id of a piece on this board");

	if rules.is_enabled(Rule::ImmortalPawns) && victim.piece().kind == PieceKind::Pawn {
		return None;
	}

	if let Some(attacker) = board.pieces.by_id(attacker_id) {
		let [a, v] = [attacker.piece(), victim.piece()];
		if rules.is_enabled(Rule::NoTakeSameValue) && a.get_value(rules) == v.get_value(rules) {
			return None;
		}
	}

	let victim = board
		.pieces
		.by_id_mut(victim_id)
		.expect("piece_id should be the id of a piece on this board");

	let has_taken_king = victim.piece().get_value(rules) == PieceValue::Infinity;
	let win_state = match (has_taken_king, victim.piece().color) {
		(false, _) => WinState::new(false, false),
		(true, PieceColor::White) => WinState::new(true, false),
		(true, PieceColor::Black) => WinState::new(false, true),
	};

	victim.remove();

	Some((board, win_state))
}

// assumes the move is possible
fn is_move_between_blocked(board: &Board, mov: Move, piece: Piece, rules: &RuleSet) -> bool {
	get_maybe_between_blocked_positions(piece, mov, rules)
		.into_iter()
		.any(|pos| board.pieces.get(pos).is_some())
}

// assumes that `piece` is at `mov.from`
fn is_possible_move(piece: Piece, mov: Move, rules: &RuleSet) -> bool {
	let delta = mov.delta();
	match piece.kind {
		PieceKind::Pawn => {
			let forward = pawn_forward(piece);
			// regular move
			(delta.y == forward && (-1..=1).contains(&delta.x))
			// double move
			|| (!piece.has_moved && delta.y == 2 * forward && delta.x == 0)
		}
		PieceKind::Knight => {
			(delta.x.abs() == 2 && delta.y.abs() == 1) || (delta.x.abs() == 1 && delta.y.abs() == 2)
		}
		PieceKind::Bishop => {
			if rules.is_enabled(Rule::SwapRookBishopMoves) {
				(delta.x == 0) ^ (delta.y == 0)
			} else {
				delta.x.abs() == delta.y.abs() && delta != Vector2i::ZERO
			}
		}
		PieceKind::Rook => {
			if rules.is_enabled(Rule::SwapRookBishopMoves) {
				delta.x.abs() == delta.y.abs() && delta != Vector2i::ZERO
			} else {
				(delta.x == 0) ^ (delta.y == 0)
			}
		}
		PieceKind::Queen => {
			// rook
			((delta.x == 0) ^ (delta.y == 0))
			// bishop
			|| (delta.x.abs() == delta.y.abs() && delta != Vector2i::ZERO)
		}
		PieceKind::King => {
			// regular move
			((-1..=1).contains(&delta.x) && (-1..=1).contains(&delta.y) && delta != Vector2i::ZERO)
			// castle
			|| (!piece.has_moved && delta.y == 0 && delta.x.abs() == 2)
		}
	}
}

fn is_possible_take(piece: Piece, mov: Move, rules: &RuleSet) -> bool {
	match piece.kind {
		PieceKind::Pawn => {
			let forward = pawn_forward(piece);
			let delta = mov.delta();
			delta.y == forward && delta.x.abs() == 1
		}
		_ => is_possible_move(piece, mov, rules),
	}
}

fn is_possible_walk(piece: Piece, mov: Move, rules: &RuleSet) -> bool {
	match piece.kind {
		PieceKind::Pawn => {
			let forward = pawn_forward(piece);
			let delta = mov.delta();
			delta.x == 0 && (delta.y == forward || (!piece.has_moved && delta.y == 2 * forward))
		}
		_ => is_possible_move(piece, mov, rules),
	}
}

fn pawn_forward(pawn: Piece) -> i32 {
	match pawn.color {
		PieceColor::White => 1,
		PieceColor::Black => -1,
	}
}

// assumes that mov is a cardinal move starting at a king
fn get_castle_rook(board: &Board, mov: Move, king_color: PieceColor) -> Option<usize> {
	// this would cause an infinite loop, which would be annoying to debug
	debug_assert!(mov.delta() != Vector2i::ZERO);

	let dir = get_cardinal_dir(mov.delta()).unwrap();
	let mut pos = mov.from;
	loop {
		pos = pos.add([dir.x, dir.y])?;
		if let Some(piece) = board.pieces.get(pos) {
			let p = piece.piece();
			if p.color != king_color || p.kind != PieceKind::Rook || p.has_moved {
				return None;
			}
			return Some(piece.id());
		}
	}
}

// assumes that mov is possible
fn get_maybe_between_blocked_positions(_piece: Piece, mov: Move, _rules: &RuleSet) -> Vec<Pos> {
	// piece will be used in the future, together with rules
	// for some special rules around when a piece may be blocked

	let Some(dir) = get_cardinal_dir(mov.delta()) else {
		return Vec::new();
	};

	let mut pos = mov.from;
	let mut positions = Vec::new();
	loop {
		pos = pos.strict_add([dir.x, dir.y]);
		if pos == mov.to {
			break;
		}
		positions.push(pos);
	}
	positions
}

fn get_cardinal_dir(delta: Vector2i) -> Option<Vector2i> {
	(delta.x.abs() == delta.y.abs() || ((delta.x == 0) ^ (delta.y == 0))).then(|| delta.sign())
}

fn is_pawn_double_move(piece: Piece, delta: Vector2i) -> bool {
	piece.kind == PieceKind::Pawn && delta.x == 0 && delta.y == 2 * pawn_forward(piece)
}

fn is_castle_move(piece: Piece, delta: Vector2i) -> bool {
	piece.kind == PieceKind::King && delta.x.abs() == 2 && delta.y == 0
}

use super::{
	BOARD_LEN, PlayerColor, Rule, WinState,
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
	check_legality: bool,
) -> Option<(WinState, Board)> {
	if check_legality {
		// TODO check legality of move
	}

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

	if mov.from == mov.to {
		return None;
	}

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

	if rules.has(Rule::NoMoveWithPieceInFront) {
		let forward = forward(from_piece.color);
		if let Some(infront) = mov.from.add([0, forward])
			&& board.pieces.get(infront).is_some()
		{
			return None;
		}
	}

	// check if a castle is valid
	let castle_rook_id = if is_castle_move(from_piece, mov.delta(), rules) {
		Some(get_castle_rook(&board, mov, from_piece.color, rules)?)
	} else {
		None
	};

	// castles cannot be in between blocked
	if castle_rook_id.is_none() && is_move_between_blocked(&board, mov, from_piece, rules) {
		return None;
	}

	// #####################################
	// # TAKING CHECKS AND KILLING PROCESS #
	// #####################################

	let win_state;
	// let this_move_is_a_take;
	if is_possible_take(from_piece, mov, rules)
		&& move_can_be_take(&board, mov, from_piece, rules)
		&& let Some((w, b)) =
			try_perform_kills_of_take(board.clone(), mov, from_id, from_piece, rules)
	{
		win_state = w;
		board = b;
		// this_move_is_a_take = true;
	} else if is_possible_walk(from_piece, mov, rules)
		&& board
			.pieces
			.get(mov.to)
			.is_none_or(|p| Some(p.id()) == castle_rook_id)
	{
		win_state = WinState::new(false, false);
		// this_move_is_a_take = false;
	} else {
		return None;
	};

	// ####################################
	// # RELOCATING (AND LINKING) PROCESS #
	// ####################################

	// the kill_piece above might have killed this piece as well
	if board.pieces.get(mov.from).is_some() {
		// let do_relocate =

		// the NOTES specify that, during a castle, the rook should move first
		// and then the king. As a consequence, this means that the rook may trigger
		// a kill or other side effects and only after all of that is finished should
		// the king move. The implementation below is only correct because these events
		// CURRENTLY dont have any side effects.

		// do the castle movement
		// even when this is a castle move, the rook might have been
		// killed earlier during this move. in that case, just only move the king.
		if let Some(rook_id) = castle_rook_id
			&& let Some(mut rook) = board.pieces.by_id_mut(rook_id)
		{
			let dir = mov.delta().sign();
			let rook_pos = mov.to.strict_add([-dir.x, -dir.y]);
			// this may fail if the rook tries to move to the same
			// position where it already was, in that case we just do nothing
			_ = rook.relocate(rook_pos);
			rook.piece_mut().has_moved = true;

			let mut piece = board.pieces.get_mut(mov.from).unwrap();
			assert!(
				piece.relocate(mov.to),
				"mov.to should be empty during a castle"
			);
			piece.piece_mut().has_moved = true;
		} else {
			// this performs regular relocation
			// this is also used during a castle if the rook no longer exists
			let mut piece = board.pieces.get_mut(mov.from).unwrap();
			assert!(
				piece.relocate(mov.to),
				"kill should guarantee that mov.to is empty"
			);
			piece.piece_mut().has_moved = true;
		}

		// using mov.to to access the piece is a bit weird,
		// maybe you should get its id before relocating it and that use that here
		let from_inst = board.pieces.get(mov.to).unwrap();
		let piece = from_inst.piece();
		let id = from_inst.id();
		let delta = mov.delta();

		// place en passant links on pawn double move
		if is_pawn_double_move(piece, delta, rules) {
			let en_passant_pos = mov.to.strict_add([0, -forward(piece.color)]);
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

		if rules.has(Rule::EnPassantableStraights)
			&& let Some(dir) = get_straight_dir(delta)
		{
			let mut pos = mov.from;
			loop {
				pos = pos.strict_add([dir.x, dir.y]);
				if pos == mov.to {
					break;
				}
				board.push_future_link(pos, id, false);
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
		let min_black_rank = if rules.has(Rule::EarlyPromote) { 2 } else { 0 };
		match piece.color {
			PieceColor::White => p.pos().y() >= (BOARD_LEN - 1) as u8 - min_black_rank,
			PieceColor::Black => p.pos().y() <= min_black_rank,
		}
	})
}

fn move_can_be_take(board: &Board, mov: Move, from_piece: Piece, rules: &RuleSet) -> bool {
	match board.pieces.get(mov.to) {
		None => board.get_active_existing_links_at(mov.to).any(|(p, ep)| {
			(!ep || from_piece.kind == PieceKind::Pawn)
				&& is_piece_takable(from_piece, p.piece(), rules)
		}),
		Some(p) => is_piece_takable(from_piece, p.piece(), rules),
	}
}

fn try_perform_kills_of_take(
	mut board: Board,
	mov: Move,
	from_id: usize,
	from_piece: Piece,
	rules: &RuleSet,
) -> Option<(WinState, Board)> {
	let mut win_state = WinState::new(false, false);
	// in order for this to be a take, you must kill at least one piece here
	let mut is_valid_take = false;

	// The current approach to making a taking move is to first kill all pieces
	// at the pos you are moving to and then relocate the piece there.
	// However, this has the unintuitive consequence that you do not relocate to
	// mov.to immediatly after killing the piece at mov.to.
	// This creates a problem for Rule::TakingSwaps, because this either means that
	// this function must handle the swapping (which is very bad) or means that
	// the final relocation code has to deal with both mov.to being non empty
	// and/or mov.from being empty but still swapping the pieces despite that.
	// While the latter is possible to implement (but annoying), this behaviour
	// is still unintuitive, because the rule states that the piece should swap
	// immediatly when taking, which is observable if the linked takes have side-effects.
	// On the other hand, it might be unintuitive that direct takes kill before having
	// relocated the piece, while linked take kill after the relocation (if this new
	// system were to be implemented).

	// if rules.has(Rule::TakingSwaps) {
	// 	// doing a swap via this rule still counts as a take,
	// 	// even though you didnt actually kill any piece
	// 	is_valid_take = true;
	// 	// the swapping will be hanled by the relocation at the end of try_valid_move
	// } else
	if let Some(to_piece) = board.pieces.get(mov.to) {
		// kill immediate piece
		let id = to_piece.id();
		let (new_board, new_win_state) = kill_piece(board, from_id, id, rules)?;
		board = new_board;
		win_state = win_state.or(new_win_state);
		is_valid_take = true;
	}

	// kill pieces at linked positions
	for link in board.get_active_links_at(mov.to).collect::<Vec<_>>() {
		let Some(linked_piece) = board.pieces.by_id(link.id) else {
			continue;
		};
		// This uses from_piece, which describes what the piece looked like at the
		// start of the move. However it might have changed during this process, due
		// to the kill_piece calls. The piece might have dissapeared during that time
		// as well though, which would stop all future en passant attempts, which i
		// think is a weirder and more common side effect, which this avoids.
		if !is_piece_takable(from_piece, linked_piece.piece(), rules) {
			continue;
		}
		if link.is_en_passant && from_piece.kind != PieceKind::Pawn {
			continue;
		}

		if let Some((new_board, new_win_state)) = kill_piece(board.clone(), from_id, link.id, rules)
		{
			board = new_board;
			win_state = win_state.or(new_win_state);
			is_valid_take = true;
		}
	}
	is_valid_take.then_some((win_state, board))
}

fn is_piece_takable(attacker: Piece, victim: Piece, _rules: &RuleSet) -> bool {
	attacker.color != victim.color
}

// invariant: killing a piece at a pos X will guarantee that the space at X will be empty.
// assumes that victim_id is an id of a piece that exists on this board.
// attacker_id may not exist
#[must_use]
fn kill_piece(
	mut board: Board,
	attacker_id: usize,
	victim_id: usize,
	rules: &RuleSet,
) -> Option<(Board, WinState)> {
	let victim = board
		.pieces
		.by_id(victim_id)
		.expect("victim_id should be the id of a piece on this board");

	if rules.has(Rule::ImmortalPawns) && victim.piece().kind == PieceKind::Pawn {
		return None;
	}

	let mut attacker_should_die = false;
	if let Some(attacker) = board.pieces.by_id(attacker_id) {
		let [a, v] = [attacker.piece(), victim.piece()];
		if rules.has(Rule::NoTakeSameValue) && a.get_value(rules) == v.get_value(rules) {
			return None;
		}
		if rules.has(Rule::LethalTakeHigherValue) && a.get_value(rules) < v.get_value(rules) {
			attacker_should_die = true;
		}
	}

	let has_taken_king = victim.piece().get_value(rules) == PieceValue::Infinity;
	let mut win_state = match (has_taken_king, victim.piece().color) {
		(false, _) => WinState::new(false, false),
		(true, PieceColor::White) => WinState::new(true, false),
		(true, PieceColor::Black) => WinState::new(false, true),
	};

	board
		.pieces
		.by_id_mut(victim_id)
		.expect("victim_id should be the id of a piece on this board")
		.remove();

	if attacker_should_die && board.pieces.by_id(attacker_id).is_some() {
		// using usize::MAX so that the attacker doesnt have an attacker
		let result = kill_piece(board.clone(), usize::MAX, attacker_id, rules);
		// the kill may fail (ex. if the piece is immortal), but this is fine.
		// there are no spaces we need to be empty, so we can just continue if this happens.
		if let Some((new_board, new_win_state)) = result {
			board = new_board;
			win_state = win_state.or(new_win_state);
		}
	}

	Some((board, win_state))
}

// assumes the move is possible
fn is_move_between_blocked(board: &Board, mov: Move, piece: Piece, rules: &RuleSet) -> bool {
	get_maybe_between_blocked_positions(piece, mov, rules)
		.into_iter()
		.any(|pos| board.pieces.get(pos).is_some())
}

// TODO these is_possible_* functions are very messy, clean them up
// and make them propely organized.

// assumes that `piece` is at `mov.from`
fn is_possible_move(piece: Piece, mov: Move, rules: &RuleSet) -> bool {
	let delta = mov.delta();
	let forward = forward(piece.color);

	if rules.has(Rule::NoMoveBack) && delta.y * forward < 0 {
		return false;
	}

	match piece.kind {
		PieceKind::Pawn => {
			(rules.has(Rule::BackwardsPawns) || delta.y.signum() == forward)
				&& (
					// regular move
					(delta.y.abs() == 1 && (-1..=1).contains(&delta.x))
					// double move
					|| (!piece.has_moved && delta.y.abs() == 2 && delta.x == 0)
				)
		}
		PieceKind::Knight => {
			if rules.has(Rule::TeleportingKnight) {
				return true;
			}
			(delta.x.abs() == 2 && delta.y.abs() == 1) || (delta.x.abs() == 1 && delta.y.abs() == 2)
		}
		PieceKind::Bishop => {
			if rules.has(Rule::SwapRBMoves) {
				(delta.x == 0) ^ (delta.y == 0)
			} else {
				(delta.x.abs() == delta.y.abs() && delta != Vector2i::ZERO)
					|| (rules.has(Rule::BishopOneCardinal) && (delta.x.abs() == 1 && delta.y == 0)
						|| (delta.x == 0 && delta.y.abs() == 1))
			}
		}
		PieceKind::Rook => {
			if rules.has(Rule::SwapRBMoves) {
				(delta.x.abs() == delta.y.abs() && delta != Vector2i::ZERO)
					|| (rules.has(Rule::BishopOneCardinal) && (delta.x.abs() == 1 && delta.y == 0)
						|| (delta.x == 0 && delta.y.abs() == 1))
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
			|| ((!piece.has_moved || rules.has(Rule::KingCastleWithAnything))
				&& delta.y == 0 && delta.x.abs() == 2)
		}
	}
}

fn is_possible_take(piece: Piece, mov: Move, rules: &RuleSet) -> bool {
	let delta = mov.delta();
	let forward = forward(piece.color);

	if rules.has(Rule::NoMoveBack) && delta.y * forward < 0 {
		return false;
	}

	match piece.kind {
		PieceKind::Pawn => {
			(rules.has(Rule::BackwardsPawns) || delta.y.signum() == forward)
				&& (delta.y.abs() == 1 && delta.x.abs() == 1)
		}
		PieceKind::Knight => {
			if rules.has(Rule::TeleportingKnight) {
				return false;
			}
			is_possible_move(piece, mov, rules)
		}
		PieceKind::King => {
			if rules.has(Rule::KingCantTake) {
				return false;
			}
			// regular move
			(-1..=1).contains(&delta.x) && (-1..=1).contains(&delta.y) && delta != Vector2i::ZERO
			// cannot take with castle
		}
		_ => is_possible_move(piece, mov, rules),
	}
}

fn is_possible_walk(piece: Piece, mov: Move, rules: &RuleSet) -> bool {
	let delta = mov.delta();
	let forward = forward(piece.color);

	if rules.has(Rule::NoMoveBack) && delta.y * forward < 0 {
		return false;
	}

	match piece.kind {
		PieceKind::Pawn => {
			(rules.has(Rule::BackwardsPawns) || delta.y.signum() == forward)
				&& delta.x == 0
				&& (delta.y.abs() == 1 || (!piece.has_moved && delta.y.abs() == 2))
		}
		PieceKind::Knight => {
			if rules.has(Rule::TeleportingKnight) {
				return true;
			}
			is_possible_move(piece, mov, rules)
		}
		_ => is_possible_move(piece, mov, rules),
	}
}

fn forward(color: PieceColor) -> i32 {
	match color {
		PieceColor::White => 1,
		PieceColor::Black => -1,
	}
}

// assumes that mov is a straight move starting at a king
fn get_castle_rook(
	board: &Board,
	mov: Move,
	king_color: PieceColor,
	rules: &RuleSet,
) -> Option<usize> {
	// this would cause an infinite loop, which would be annoying to debug
	debug_assert!(mov.delta() != Vector2i::ZERO);

	let dir = get_straight_dir(mov.delta()).unwrap();
	let mut pos = mov.from;
	loop {
		pos = pos.add([dir.x, dir.y])?;
		if let Some(piece) = board.pieces.get(pos) {
			return can_castle_with_piece(king_color, piece.piece(), rules).then_some(piece.id());
		}
	}
}

fn can_castle_with_piece(king_color: PieceColor, piece: Piece, rules: &RuleSet) -> bool {
	rules.has(Rule::KingCastleWithAnything)
		|| (piece.color == king_color && piece.kind == PieceKind::Rook && !piece.has_moved)
}

// assumes that mov is possible
fn get_maybe_between_blocked_positions(_piece: Piece, mov: Move, _rules: &RuleSet) -> Vec<Pos> {
	// piece will be used in the future, together with rules
	// for some special rules around when a piece may be blocked

	let Some(dir) = get_straight_dir(mov.delta()) else {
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

fn get_straight_dir(delta: Vector2i) -> Option<Vector2i> {
	(delta.x.abs() == delta.y.abs() || ((delta.x == 0) ^ (delta.y == 0))).then(|| delta.sign())
}

fn is_pawn_double_move(piece: Piece, delta: Vector2i, rules: &RuleSet) -> bool {
	piece.kind == PieceKind::Pawn
		&& (rules.has(Rule::BackwardsPawns) || delta.y.signum() == forward(piece.color))
		&& delta.x == 0
		&& delta.y.abs() == 2
}

fn is_castle_move(piece: Piece, delta: Vector2i, _rules: &RuleSet) -> bool {
	piece.kind == PieceKind::King && delta.x.abs() == 2 && delta.y == 0
}

use super::{
	forward,
	possible::{self, MoveProp, TakingType},
};
use crate::logic::{
	PlayerColor, Rule, WinState,
	board::{Board, PieceInst},
	mov::Move,
	piece::{Piece, PieceColor, PieceKind, PieceValue},
	pos::Pos,
	rule::RuleSet,
};
use godot::{global::godot_warn, prelude::Vector2i};

pub fn try_valid_move(
	board: Board,
	mov: Move,
	this_player: PlayerColor,
	rules: &RuleSet,
) -> Option<(WinState, Board)> {
	// ######################
	// # POSSIBILITY CHECKS #
	// ######################

	if mov.from == mov.to {
		godot_warn!("tried to perform a mov with mov.from == mov.to\nmov = {mov}");
		return None;
	}

	let from_piece = board.pieces.get(mov.from)?.piece();

	match (this_player, from_piece.color) {
		(PlayerColor::White, PieceColor::White) | (PlayerColor::Black, PieceColor::Black) => (),
		_ => return None,
	}

	let props = possible::get_move_properties(from_piece, mov, rules);
	// when props is empty, this move is not possible.
	// the code below must return None when props is empty.

	// #################
	// # PERFORM MOVES #
	// #################

	for prop in props {
		let x = match prop {
			MoveProp::Castle => try_valid_castle_move(board.clone(), mov, rules),
			MoveProp::Regular {
				taking_type,
				is_jumping,
			} => try_valid_regular_move(board.clone(), mov, taking_type, is_jumping, rules),
		};
		// found a valid move -> use that one and finish this action
		if x.is_some() {
			return x;
		}
	}

	None
}

/// # Assumptions
///
/// - there is a piece at `mov.from`
pub fn try_valid_regular_move(
	mut board: Board,
	mov: Move,
	taking_type: TakingType,
	is_jumping: bool,
	rules: &RuleSet,
) -> Option<(WinState, Board)> {
	let from_inst = board.pieces.get(mov.from).unwrap();
	let from_piece = from_inst.piece();
	let from_id = from_inst.id();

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

	if !is_jumping && is_move_between_blocked(&board, mov, from_piece, rules) {
		return None;
	}

	// #####################################
	// # TAKING CHECKS AND KILLING PROCESS #
	// #####################################

	let win_state;
	match taking_type {
		TakingType::Take { can_en_passant } => {
			if move_can_be_take(&board, mov, from_piece, can_en_passant, rules)
				&& let Some((w, b)) = try_perform_kills_of_take(
					board.clone(),
					mov,
					from_id,
					from_piece,
					can_en_passant,
					rules,
				) {
				win_state = w;
				board = b;
			} else {
				return None;
			}
		}
		TakingType::Walk => {
			if board.pieces.get(mov.to).is_none() {
				win_state = WinState::new(false, false);
			} else {
				return None;
			}
		}
	}

	// ####################################
	// # RELOCATING (AND LINKING) PROCESS #
	// ####################################

	// the kill_piece above might have killed this piece as well
	if let Some(mut from_inst) = board.pieces.get_mut(mov.from) {
		// this performs regular relocation
		assert!(
			from_inst.relocate(mov.to),
			"kill should guarantee that mov.to is empty"
		);
		from_inst.piece_mut().has_moved = true;

		// using mov.to to access the piece is a bit weird,
		// maybe you should get its id before relocating it and that use that here
		let piece = *from_inst.piece();
		let id = from_inst.id();
		let delta = mov.delta();

		// place en passant link on pawn double move or straights if the rule is enabled
		if (possible::is_pawn_double_move(piece, delta, rules)
			|| rules.has(Rule::EnPassantableStraights))
			&& let Some(dir) = super::get_straight_dir(delta)
		{
			let mut pos = mov.from;
			loop {
				pos = pos.strict_add([dir.x, dir.y]);
				if pos == mov.to {
					break;
				}
				board.push_future_link(pos, id, true);
			}
		}
	}

	Some((win_state, board))
}

pub fn try_valid_castle_move(
	mut board: Board,
	mov: Move,
	rules: &RuleSet,
) -> Option<(WinState, Board)> {
	debug_assert!(super::get_straight_dir(mov.delta()).is_some());

	let from_inst = board.pieces.get(mov.from).unwrap();
	let from_piece = from_inst.piece();
	let from_id = from_inst.id();
	let dir = mov.delta().sign();

	let mut win_state = WinState::new(false, false);

	// #############
	// # ROOK MOVE #
	// #############

	let rook = get_castle_rook(&board, mov, from_piece.color, rules)?;
	let rook_from_pos = rook.pos();
	let rook_to_pos = mov.to.strict_add([-dir.x, -dir.y]);

	if rook_from_pos != rook_to_pos {
		let rook_mov = Move::new(rook_from_pos, rook_to_pos);
		let (w, b) = try_valid_regular_move(board, rook_mov, TakingType::Walk, true, rules)?;
		board = b;
		win_state = win_state.or(w);
	}

	// #########################
	// # KING MOVE AND LINKING #
	// #########################

	// ensure that the king is still here
	if board
		.pieces
		.by_id(from_id)
		.is_none_or(|king| king.pos() != mov.from)
	{
		return None;
	}

	// move the king
	let (w, b) = try_valid_regular_move(board, mov, TakingType::Walk, true, rules)?;
	board = b;
	win_state = win_state.or(w);

	// place links
	let mut pos = mov.from;
	while pos != mov.to {
		board.push_future_link(pos, from_id, false);
		pos = pos.strict_add([dir.x, dir.y]);
	}

	Some((win_state, board))
}

fn move_can_be_take(
	board: &Board,
	mov: Move,
	from_piece: Piece,
	can_en_passant: bool,
	rules: &RuleSet,
) -> bool {
	match board.pieces.get(mov.to) {
		None => board.get_active_existing_links_at(mov.to).any(|(p, ep)| {
			(!ep || can_en_passant) && is_piece_takable(from_piece, p.piece(), rules)
		}),
		Some(p) => is_piece_takable(from_piece, p.piece(), rules),
	}
}

fn try_perform_kills_of_take(
	mut board: Board,
	mov: Move,
	from_id: usize,
	from_piece: Piece,
	can_en_passant: bool,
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
		if link.is_en_passant && !can_en_passant {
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

/// # Assumptions
///
/// - a piece with id `victim_id` exists
///
/// (note that a piece with id `attacker_id` may not exist)
///
/// # Invariants
///
/// if the piece with id `victim_id` has the [`Pos`] `X`, and this function was successfull,
/// then the space at `X` will be empty in the returned [`Board`].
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

/// # Assumptions
///
/// - `piece` is at `mov.from`
fn is_move_between_blocked(board: &Board, mov: Move, piece: Piece, rules: &RuleSet) -> bool {
	get_maybe_between_blocked_positions(piece, mov, rules)
		.into_iter()
		.any(|pos| board.pieces.get(pos).is_some())
}

/// # Assumptions
///
/// - `piece` is at `mov.from`
fn get_maybe_between_blocked_positions(_piece: Piece, mov: Move, _rules: &RuleSet) -> Vec<Pos> {
	let Some(dir) = super::get_straight_dir(mov.delta()) else {
		todo!("between blocked positions not specified for the move: {mov}");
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

/// # Assumptions
///
/// - `mov` is straight
/// - the piece at `mov.from` has the color `king_color`
/// - `mov.from != mov.to`
fn get_castle_rook<'a>(
	board: &'a Board,
	mov: Move,
	king_color: PieceColor,
	rules: &RuleSet,
) -> Option<PieceInst<'a>> {
	// this would cause an infinite loop, which would be annoying to debug
	debug_assert!(mov.delta() != Vector2i::ZERO);

	let dir = super::get_straight_dir(mov.delta()).unwrap();
	let mut pos = mov.from;
	loop {
		pos = pos.add([dir.x, dir.y])?;
		if let Some(piece) = board.pieces.get(pos) {
			return can_castle_with_piece(king_color, piece.piece(), rules).then_some(piece);
		}
	}
}

fn can_castle_with_piece(king_color: PieceColor, piece: Piece, rules: &RuleSet) -> bool {
	rules.has(Rule::KingCastleWithAnything)
		|| (piece.color == king_color && piece.kind == PieceKind::Rook && !piece.has_moved)
}

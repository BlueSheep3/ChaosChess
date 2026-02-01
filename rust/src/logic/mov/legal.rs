use crate::logic::{self, ActionKind, ActionResponse, GameState, Move, PlayerColor, Pos};
use std::borrow::Cow::{self, Borrowed, Owned};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MateState {
	None,
	Checkmate,
	Stalemate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MinMaxProps {
	Normal,
	MaySkipMove,
	MustSkipMove,
}

pub fn is_in_check(gamestate: Cow<GameState>, player: PlayerColor) -> bool {
	minmax(gamestate, player, MinMaxProps::MustSkipMove, 2)
}

pub fn was_illegal(gamestate: Cow<GameState>, player: PlayerColor) -> bool {
	minmax(gamestate, player, MinMaxProps::Normal, 2)
}

pub fn calculate_mate_state(gamestate: Cow<GameState>, player: PlayerColor) -> MateState {
	// this currently uses a lazy approach where we do 2 separate minmax passes,
	// but since these have a lot in common, there is definitely a way to combine them into 1

	// When checking for a stalemate we have more options than when checking for a checkmate,
	// because the current player can choose to do nothing during a move action.
	// Therefore, if we are in stalemate we are guaranteed to also be in checkmate.
	// So to make stalemates possible they must take priority over checkmates.

	// FIXME this priority must be incorrect, but i can't see why the above reasoning is wrong

	if minmax(Borrowed(&gamestate), player, MinMaxProps::MaySkipMove, 2) {
		MateState::Stalemate
	} else if minmax(gamestate, player, MinMaxProps::Normal, 2) {
		MateState::Checkmate
	} else {
		MateState::None
	}
}

/// Goes through all possible actions over the next `remaining_turns` turns
/// and returns whether `player` loses with optimal play.
///
/// `props` describes some variants on what `player` is allowed to do during all of these actions.
/// It is used to differentiate between checkmate, stalemate, and check.
fn minmax(
	mut gamestate: Cow<GameState>,
	player: PlayerColor,
	props: MinMaxProps,
	mut remaining_turns: usize,
) -> bool {
	if remaining_turns == 0 {
		// since there are 0 turns left, there are no ways left to lose
		return false;
	}

	// This function may be called for example immediately after doing a move,
	// to check whether it is legal. Here, the actions list may be empty afterwards,
	// so we need to go to the next turn, but still decrement remaining_turns,
	// because we don't want to also check the next turn of player.
	if gamestate.actions.is_empty() {
		let mut g = gamestate.into_owned();
		let response = g.maybe_goto_next_turn(); // guaranteed to go to the next turn
		debug_assert!(matches!(response, ActionResponse::NewTurn));
		remaining_turns -= 1;
		gamestate = Owned(g);
	}

	let action = gamestate.current_action();
	let is_this_player = action.player == player;
	match &action.kind {
		ActionKind::Move {
			added_on_turn_start: _,
		} => {
			// this represents what kind of things you are allowed to do in this action
			let (normal, skip) = match props {
				MinMaxProps::Normal => (true, false),
				MinMaxProps::MaySkipMove => (true, true),
				MinMaxProps::MustSkipMove => (false, true),
			};

			let normal = if normal {
				// PERF this currently uses a VERY slow approach of just iterating over all moves
				let all_moves = Pos::all_unordered()
					.flat_map(|from| Pos::all_unordered().map(move |to| Move::new(from, to)));

				let iter = all_moves.filter_map(|mov| {
					let (gamestate, response, win) =
						logic::try_move(Borrowed(&*gamestate), mov, false)?;

					match player {
						PlayerColor::White if win.white_loses => {
							return Some(true);
						}
						PlayerColor::Black if win.black_loses => {
							return Some(true);
						}
						_ => (),
					}

					finish_and_recurse(gamestate, player, props, remaining_turns, response)
				});
				Some(iter)
			} else {
				None
			};

			let skip = if skip {
				Some(minmax(Borrowed(&gamestate), player, props, remaining_turns))
			} else {
				None
			};

			let iter = skip.into_iter().chain(normal.into_iter().flatten());
			optimize(iter, is_this_player)
		}

		ActionKind::Promote {
			id_to_promote: _,
			pos_to_promote: _,
			options,
		} => {
			let iter = options.iter().filter_map(|option| {
				let gamestate = gamestate.clone().into_owned();
				let (gamestate, response) = logic::try_promote(gamestate, *option, false)?;
				finish_and_recurse(gamestate, player, props, remaining_turns, response)
			});
			optimize(iter, is_this_player)
		}

		ActionKind::Reroll { is_end_of_turn: _ } => {
			let rules_count = gamestate.rules.count();
			let iter = (0..rules_count).filter_map(|rule_index| {
				let gamestate = gamestate.clone().into_owned();
				let (gamestate, response) = logic::try_reroll_rule(gamestate, rule_index, false)?;
				finish_and_recurse(gamestate, player, props, remaining_turns, response)
			});
			optimize(iter, is_this_player)
		}
	}
}

fn optimize(mut iter: impl Iterator<Item = bool>, is_this_player: bool) -> bool {
	match is_this_player {
		true => iter.all(|x| x),
		false => iter.any(|x| x),
	}
}

fn finish_and_recurse(
	gamestate: GameState,
	player: PlayerColor,
	props: MinMaxProps,
	mut remaining_turns: usize,
	response: ActionResponse,
) -> Option<bool> {
	if matches!(response, ActionResponse::NewTurn) {
		remaining_turns -= 1;
	}

	Some(minmax(Owned(gamestate), player, props, remaining_turns))
}

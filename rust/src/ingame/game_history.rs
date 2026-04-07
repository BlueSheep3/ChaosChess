// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

use crate::logic::{self, PlayerColor};
use godot::{
	classes::{Control, HBoxContainer, IScrollContainer, Label, PanelContainer, ScrollContainer},
	prelude::*,
};
use std::fmt::{self, Display};

#[derive(GodotClass)]
#[class(init, base = ScrollContainer)]
pub struct GameHistory {
	#[export]
	content_list: OnEditor<Gd<Control>>,

	current_turn: Option<Gd<HistoryTurn>>,

	should_scroll_to_bottom: bool,

	base: Base<ScrollContainer>,
}

#[godot_api]
impl IScrollContainer for GameHistory {
	fn process(&mut self, _delta: f64) {
		if self.should_scroll_to_bottom {
			self.base_mut().set_v_scroll(i32::MAX);
			self.should_scroll_to_bottom = false;
		}
	}
}

impl GameHistory {
	pub fn finish_turn(&mut self, new_turn: usize) {
		let history_turn = HistoryTurn::spawn(new_turn);
		self.content_list.add_child(&history_turn);
		self.current_turn = Some(history_turn);

		if let Some(c) = &mut self.current_turn {
			c.bind_mut().first_future_action = 1;
		}

		// scrolling to the bottom has to be done with a bit of delay,
		// because it takes some time for the new actions to be added.
		// for some reason, deferring this doesn't help either.
		self.should_scroll_to_bottom = true;
	}

	pub fn update_remaining_future_actions(&mut self, actions: &[logic::Action]) {
		match &mut self.current_turn {
			None => panic!(
				"tried to update remaining future actions, but current_turn has not been set yet"
			),
			Some(c) => c.bind_mut().update_remaining_future_actions(actions),
		}
	}

	pub fn perform_action(&mut self, action: PastAction) {
		match &mut self.current_turn {
			None => panic!("tried to perform an action, but current_turn has not been set yet"),
			Some(c) => c.bind_mut().perform_action(action),
		}

		// the height of the scroll view doesn't change,
		// so you can scroll to the bottom with no delay
		self.base_mut().set_v_scroll(i32::MAX);
	}
}

#[derive(GodotClass)]
#[class(init, base = HBoxContainer)]
struct HistoryTurn {
	#[export]
	turn_number_label: OnEditor<Gd<Label>>,

	// the child at index 0 is an extra label, so this must start at 1
	#[init(val = 1)]
	first_future_action: usize,

	base: Base<HBoxContainer>,
}

impl HistoryTurn {
	pub fn spawn(turn_number: usize) -> Gd<Self> {
		let mut node = crate::spawn::<Self>("uid://cmhf11meagqo7");
		node.bind_mut()
			.turn_number_label
			.set_text(&format!("{turn_number}:"));
		node
	}

	pub fn update_remaining_future_actions(&mut self, actions: &[logic::Action]) {
		let first_future_action = self.first_future_action;
		for (index, mut child) in self.base().get_children().iter_shared().enumerate() {
			if index >= first_future_action {
				child.queue_free();
			}
		}

		for (index, action) in actions.iter().enumerate() {
			let point = HistoryPoint::from_future(action.clone());
			let history = HistoryAction::spawn(point, index == 0);
			self.base_mut().add_child(&history);
		}
	}

	pub fn perform_action(&mut self, action: PastAction) {
		fn get_child(node: &HistoryTurn, index: usize) -> Option<Gd<Node>> {
			if index as i32 >= node.base().get_child_count() {
				None
			} else {
				Some(node.base().get_child(index as i32).unwrap())
			}
		}

		let Some(a) = get_child(self, self.first_future_action) else {
			panic!("tried to perform an action, but all actions have already been performed");
		};
		let mut a = a.cast::<HistoryAction>();
		let mut a = a.bind_mut();
		a.update_label_past(action);
		a.update_active(false);

		self.first_future_action += 1;
		if let Some(a) = get_child(self, self.first_future_action) {
			a.cast::<HistoryAction>().bind_mut().update_active(true);
		}
	}
}

#[derive(GodotClass)]
#[class(init, base = PanelContainer)]
struct HistoryAction {
	#[export]
	label: OnEditor<Gd<Label>>,

	// dummy default
	#[init(val = PlayerColor::White)]
	player: PlayerColor,

	base: Base<PanelContainer>,
}

impl HistoryAction {
	pub fn spawn(point: HistoryPoint, is_active: bool) -> Gd<Self> {
		let mut node = crate::spawn::<Self>("uid://c1gbd7xojtsxa");
		let mut bind = node.bind_mut();
		bind.player = point.player;
		bind.update_active(is_active);
		bind.label.set_text(&point.info.to_string());
		bind.label.set_self_modulate(match point.player {
			PlayerColor::White => Color::from_rgba8(0x01, 0x01, 0x01, 0xff),
			PlayerColor::Black => Color::from_rgba8(0xf9, 0xf9, 0xf9, 0xff),
		});
		drop(bind);
		node
	}

	fn update_label_past(&mut self, action: PastAction) {
		self.label.set_text(&ActionInfo::Past(action).to_string());
	}

	fn update_active(&mut self, is_active: bool) {
		let player = self.player;
		self.base_mut()
			.set_theme(&super::get_player_panel_theme(player, is_active));
	}
}

pub struct HistoryPoint {
	pub player: PlayerColor,
	pub info: ActionInfo,
}

impl HistoryPoint {
	pub fn from_future(action: logic::Action) -> Self {
		Self {
			player: action.player,
			info: ActionInfo::Future(action.kind),
		}
	}
}

pub enum ActionInfo {
	Past(PastAction),
	Future(logic::ActionKind),
}

pub enum PastAction {
	Move(logic::Move, logic::PieceKind),
	Promote {
		pos: logic::Pos,
		choice: logic::PieceKind,
	},
	Reroll {
		from: logic::Rule,
		to: logic::Rule,
	},
}

impl Display for ActionInfo {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::Past(PastAction::Move(mov, kind)) => {
				write!(f, "{}{mov}", kind.to_uppercase_fen_char())
			}
			Self::Past(PastAction::Promote { pos, choice }) => {
				write!(f, "{pos}={}", choice.to_uppercase_fen_char())
			}
			Self::Past(PastAction::Reroll { from, to }) => {
				write!(f, "{}→{}", from.id(), to.id())
			}
			Self::Future(logic::ActionKind::Move { .. }) => write!(f, "move"),
			Self::Future(logic::ActionKind::Promote { .. }) => write!(f, "promote"),
			Self::Future(logic::ActionKind::Reroll { .. }) => write!(f, "reroll"),
		}
	}
}

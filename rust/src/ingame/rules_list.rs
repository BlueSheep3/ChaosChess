use crate::logic;
use godot::{
	classes::{Button, Label, VBoxContainer},
	prelude::*,
};

#[derive(GodotClass)]
#[class(init, base = VBoxContainer)]
pub struct RulesList {
	#[init(node = "RerollInfoLabel")]
	reroll_text: OnReady<Gd<Label>>,

	can_reroll: bool,

	base: Base<VBoxContainer>,
}

#[godot_api]
impl RulesList {
	#[signal]
	pub fn reroll_rule(index: u32);
}

impl RulesList {
	pub fn redraw_rules(&mut self, rules: logic::RuleSet) {
		// the first node is the reroll_text node
		for mut child in self.base().get_children().iter_shared().skip(1) {
			child.queue_free();
		}

		for (i, rule) in rules.as_vec().iter().enumerate() {
			let mut button = Button::new_alloc();
			button.set_text(rule.get_name());
			button.set_disabled(!self.can_reroll);
			button
				.signals()
				.pressed()
				.connect_other(self, move |s| s.on_click_rule(i));
			self.base_mut().add_child(&button);
		}
	}

	pub fn update_rule(&mut self, index: usize, rule: logic::Rule) {
		let Some(child) = self.base().get_child((1 + index) as i32) else {
			panic!(
				"index {index} was not in bounds of RulesList. (len = {})",
				self.base().get_child_count()
			);
		};
		let mut button = child.cast::<Button>();
		button.set_text(rule.get_name());
	}

	pub fn set_can_reroll(&mut self, can_reroll: bool) {
		self.can_reroll = can_reroll;
		self.reroll_text.set_text(match can_reroll {
			true => "Click a Rule to reroll it!",
			false => "",
		});
		for child in self.base().get_children().iter_shared().skip(1) {
			let mut button = child.cast::<Button>();
			button.set_disabled(!can_reroll);
		}
	}

	fn on_click_rule(&mut self, index: usize) {
		if !self.can_reroll {
			godot_warn!("trying to reroll rule while you cannot reroll anything");
			return;
		}
		self.signals().reroll_rule().emit(index as u32);
		// self.set_can_reroll(false);
	}
}

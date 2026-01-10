use crate::{connect_signal, logic};
use godot::{
	classes::{
		Button, Control, IPanelContainer, Label, PanelContainer, Texture2D, TextureRect,
		VBoxContainer,
	},
	prelude::*,
};

#[derive(GodotClass)]
#[class(init, base = VBoxContainer)]
pub struct RulesList {
	#[init(node = "RerollInfoLabel")]
	reroll_text: OnReady<Gd<Label>>,
	#[export]
	rule_buttons_parent: OnEditor<Gd<Control>>,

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
		for mut child in self.rule_buttons_parent.get_children().iter_shared() {
			child.queue_free();
		}

		for (i, rule) in rules.vec.iter().enumerate() {
			let mut button = RuleButton::spawn(*rule);
			button.bind_mut().set_disabled(!self.can_reroll);
			connect_signal!(button, pressed, self, move |s| s.on_click_rule(i));
			self.rule_buttons_parent.add_child(&button);
		}
	}

	pub fn update_rule(&mut self, index: usize, rule: logic::Rule) {
		let Some(child) = self.rule_buttons_parent.get_child(index as i32) else {
			panic!(
				"index {index} was not in bounds of RulesList. (len = {})",
				self.base().get_child_count()
			);
		};
		let mut button = child.cast::<RuleButton>();
		button.bind_mut().update_rule(rule);
	}

	pub fn set_can_reroll(&mut self, can_reroll: bool) {
		self.can_reroll = can_reroll;
		self.reroll_text.set_text(match can_reroll {
			true => "Click a Rule to reroll it!",
			false => "",
		});
		for child in self.rule_buttons_parent.get_children().iter_shared() {
			let mut button = child.cast::<RuleButton>();
			button.bind_mut().set_disabled(!can_reroll);
		}
	}

	fn on_click_rule(&mut self, index: usize) {
		if !self.can_reroll {
			godot_warn!("trying to reroll rule while you cannot reroll anything");
			return;
		}
		self.signals().reroll_rule().emit(index as u32);
	}
}

#[derive(GodotClass)]
#[class(init, base = PanelContainer)]
pub struct RuleButton {
	#[export]
	name: OnEditor<Gd<Label>>,
	#[export]
	desc: OnEditor<Gd<Label>>,
	#[export]
	icon: OnEditor<Gd<TextureRect>>,
	#[export]
	id_label: OnEditor<Gd<Label>>,
	#[export]
	button: OnEditor<Gd<Button>>,

	base: Base<PanelContainer>,
}

impl RuleButton {
	fn spawn(rule: logic::Rule) -> Gd<Self> {
		let mut node = crate::spawn::<Self>("uid://cw0jbm40mgsf4");
		node.bind_mut().update_rule(rule);
		node
	}
}

#[godot_api]
impl IPanelContainer for RuleButton {
	fn ready(&mut self) {
		connect_signal!(self.button, pressed, self, |s| s.signals().pressed().emit());
	}
}

#[godot_api]
impl RuleButton {
	#[signal]
	fn pressed();
}

impl RuleButton {
	fn update_rule(&mut self, rule: logic::Rule) {
		self.name.set_text(rule.get_name());
		self.desc.set_text(rule.get_desc());
		if rule.get_icon() != "" {
			self.icon.set_texture(&load::<Texture2D>(rule.get_icon()));
		}
		self.id_label.set_text(&format!(" {}", rule.get_id()));
	}

	fn set_disabled(&mut self, disabled: bool) {
		self.button.set_disabled(disabled);
	}
}

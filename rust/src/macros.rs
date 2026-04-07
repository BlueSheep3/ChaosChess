// Copyright (C) 2026, Arne Daude
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of 'Chaos Chess': https://github.com/BlueSheep3/ChaosChess

#[macro_export]
macro_rules! connect_signal {
	($node:expr, $signal:ident, $obj:expr, $func:expr) => {
		$node.signals().$signal().connect_other($obj, $func);
	};
	($node:expr, $signal:ident, $func:expr) => {
		$node.signals().$signal().connect($func);
	};
}

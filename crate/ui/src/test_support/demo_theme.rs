use super::demo_leaf::{ICON, NAME, SECRET, STATE_IDLE, STATE_OK, STATE_READY};
use crate::{Hue, Mark, Meaning, StyleKey, Theme, Weight, theme};

pub(crate) const APP_ONLY: StyleKey = StyleKey::new("demo.app_only");

pub(crate) const DEMO_BASE: Theme = theme![
	(
		ICON,
		Hue::True(232, 78, 49),
		Weight::Bold,
		Meaning::Brand("demo"),
		Mark {
			nerd: Some("\u{f417}"),
			word: None,
		}
	),
	(NAME, Hue::Magenta, Weight::Bold, Meaning::Name),
	(SECRET, Hue::Default, Weight::Italic, Meaning::SettingValue),
	(
		STATE_IDLE,
		Hue::Default,
		Weight::Dim,
		Meaning::Queued,
		Mark {
			nerd: None,
			word: Some("IDLE"),
		}
	),
	(
		STATE_OK,
		Hue::Green,
		Weight::Bold,
		Meaning::Passed,
		Mark {
			nerd: Some("\u{f058}"),
			word: Some("OK"),
		}
	),
	(
		STATE_READY,
		Hue::Cyan,
		Weight::Bold,
		Meaning::InProgress,
		Mark {
			nerd: Some("\u{f144}"),
			word: Some("READY"),
		}
	),
];

pub(crate) const DEMO_APP: Theme = theme![
	DEMO_BASE,
	(APP_ONLY, Hue::Yellow, Weight::Regular, Meaning::Warning),
	(NAME, Hue::Blue, Weight::Regular, Meaning::Info),
];

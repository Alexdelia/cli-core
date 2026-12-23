use ui::resource::outcome;
use ui::{Hue, Mark, Meaning, Theme, Weight, theme};

pub(crate) static MARKED_THEME: Theme = theme![
	ui::THEME,
	(
		outcome::OK,
		Hue::Green,
		Weight::Bold,
		Meaning::Passed,
		Mark::new("\u{f058}", "<OK> & done")
	),
];

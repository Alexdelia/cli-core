use crate::{Hue, Meaning, ShownColor};

#[test]
fn every_meaning_has_its_color() {
	let table = [
		(Meaning::AgeDay, ShownColor::Hue(Hue::True(90, 140, 230))),
		(Meaning::AgeHour, ShownColor::Hue(Hue::True(50, 180, 170))),
		(Meaning::AgeMinute, ShownColor::Hue(Hue::True(70, 190, 130))),
		(
			Meaning::AgeSecond,
			ShownColor::Hue(Hue::True(110, 200, 100)),
		),
		#[cfg(feature = "report")]
		(Meaning::Cached, ShownColor::Hue(Hue::True(0, 160, 120))),
		(Meaning::Caret, ShownColor::Reverse),
		(Meaning::Command, ShownColor::Dim),
		(Meaning::DurationMillisecond, ShownColor::Hue(Hue::Cyan)),
		(Meaning::DurationMinute, ShownColor::Hue(Hue::Yellow)),
		(Meaning::DurationSecond, ShownColor::Hue(Hue::Blue)),
		(Meaning::Failed, ShownColor::Hue(Hue::Red)),
		(Meaning::Hint, ShownColor::Hue(Hue::Cyan)),
		(Meaning::HintedCommand, ShownColor::Default),
		(Meaning::InProgress, ShownColor::Hue(Hue::Cyan)),
		(Meaning::Info, ShownColor::Hue(Hue::Blue)),
		(Meaning::Name, ShownColor::Hue(Hue::Magenta)),
		(Meaning::Neutral, ShownColor::Default),
		(Meaning::Passed, ShownColor::Hue(Hue::Green)),
		(Meaning::Path, ShownColor::Hue(Hue::Cyan)),
		(Meaning::Port, ShownColor::Hue(Hue::Blue)),
		(Meaning::Queued, ShownColor::Dim),
		(Meaning::SecondaryDetail, ShownColor::Dim),
		(Meaning::Selection, ShownColor::Hue(Hue::Cyan)),
		(Meaning::SettingValue, ShownColor::Default),
		(Meaning::Skipped, ShownColor::Hue(Hue::Blue)),
		(Meaning::Warning, ShownColor::Hue(Hue::Yellow)),
	];
	for (meaning, expected) in table {
		assert_eq!(meaning.color(), Some(expected), "{meaning:?}");
	}
}

#[test]
fn every_view_meaning_has_its_color() {
	let table = [
		(
			Meaning::PhaseSpec,
			ShownColor::Hue(Hue::True(199, 146, 234)),
		),
		(Meaning::PhasePlan, ShownColor::Hue(Hue::True(255, 180, 84))),
		(
			Meaning::PhaseBuild,
			ShownColor::Hue(Hue::True(130, 170, 255)),
		),
		(
			Meaning::PhaseReview,
			ShownColor::Hue(Hue::True(255, 143, 171)),
		),
		(Meaning::PhaseLand, ShownColor::Hue(Hue::True(78, 201, 176))),
		(
			Meaning::PhaseBlocked,
			ShownColor::Hue(Hue::True(255, 107, 107)),
		),
		(Meaning::Done, ShownColor::Hue(Hue::Green)),
		(Meaning::Goal, ShownColor::Hue(Hue::Green)),
	];
	for (meaning, expected) in table {
		assert_eq!(meaning.color(), Some(expected), "{meaning:?}");
	}
}

#[test]
fn brand_color_is_the_theme_choice() {
	assert_eq!(Meaning::Brand("demo").color(), None);
}

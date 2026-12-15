use crate::hue::Hue;
use crate::shown_color::ShownColor;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meaning {
	AgeDay,
	AgeHour,
	AgeMinute,
	AgeSecond,
	Brand(&'static str),
	#[cfg(feature = "report")]
	Cached,
	Caret,
	Command,
	DurationMillisecond,
	DurationMinute,
	DurationSecond,
	Failed,
	Hint,
	HintedCommand,
	InProgress,
	Info,
	Name,
	Neutral,
	Passed,
	Path,
	Port,
	Queued,
	SecondaryDetail,
	Selection,
	SettingValue,
	Skipped,
	Warning,
}

impl Meaning {
	#[must_use]
	pub const fn color(self) -> Option<ShownColor> {
		let shown = match self {
			Self::Brand(_) => return None,
			#[cfg(feature = "report")]
			Self::Cached => ShownColor::Hue(Hue::True(0, 160, 120)),
			Self::Passed => ShownColor::Hue(Hue::Green),
			Self::Failed => ShownColor::Hue(Hue::Red),
			Self::Warning | Self::DurationMinute => ShownColor::Hue(Hue::Yellow),
			Self::Info | Self::Skipped | Self::Port | Self::DurationSecond => {
				ShownColor::Hue(Hue::Blue)
			}
			Self::SecondaryDetail | Self::Queued | Self::Command => ShownColor::Dim,
			Self::Name => ShownColor::Hue(Hue::Magenta),
			Self::Path
			| Self::DurationMillisecond
			| Self::InProgress
			| Self::Selection
			| Self::Hint => ShownColor::Hue(Hue::Cyan),
			Self::Neutral | Self::SettingValue | Self::HintedCommand => ShownColor::Default,
			Self::Caret => ShownColor::Reverse,
			Self::AgeDay => ShownColor::Hue(Hue::True(90, 140, 230)),
			Self::AgeHour => ShownColor::Hue(Hue::True(50, 180, 170)),
			Self::AgeMinute => ShownColor::Hue(Hue::True(70, 190, 130)),
			Self::AgeSecond => ShownColor::Hue(Hue::True(110, 200, 100)),
		};
		Some(shown)
	}
}

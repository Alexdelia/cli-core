use super::feature_entry::FEATURE;
use crate::resource::{
	command, count, debug, duration, hinted_command, io_error, keyword, label, level, outcome,
	path, pick, prompt, ready, scope, separator, tally, version, word,
};
use crate::{Hue, Mark, Meaning, Theme, Weight, theme};

pub const THEME: Theme = theme![
	FEATURE,
	(
		outcome::OK,
		Hue::Green,
		Weight::Bold,
		Meaning::Passed,
		Mark::new("\u{f058}", "OK")
	),
	#[cfg(feature = "report")]
	(
		outcome::CACHE,
		Hue::True(0, 160, 120),
		Weight::Bold,
		Meaning::Cached,
		Mark::new("\u{f1c0}", "CACHE")
	),
	(
		outcome::KO,
		Hue::Red,
		Weight::Bold,
		Meaning::Failed,
		Mark::new("\u{f057}", "KO")
	),
	(
		outcome::SKIP,
		Hue::Blue,
		Weight::Dim,
		Meaning::Skipped,
		Mark::new("\u{f056}", "SKIP")
	),
	(
		outcome::INFO,
		Hue::Blue,
		Weight::Bold,
		Meaning::Info,
		Mark::new("\u{f05a}", "INFO")
	),
	(
		outcome::RUN,
		Hue::Cyan,
		Weight::Bold,
		Meaning::InProgress,
		Mark::new("\u{f144}", "RUN")
	),
	(
		outcome::WAIT,
		Hue::Default,
		Weight::Dim,
		Meaning::Queued,
		Mark::new("\u{f10c}", "WAIT")
	),
	(
		keyword::ERROR,
		Hue::Red,
		Weight::Bold,
		Meaning::Failed,
		Mark::prefix("\u{f057}")
	),
	(
		keyword::WARNING,
		Hue::Yellow,
		Weight::Bold,
		Meaning::Warning,
		Mark::prefix("\u{f071}")
	),
	(keyword::HELP, Hue::Cyan, Weight::Bold, Meaning::Hint),
	(keyword::INFO, Hue::Blue, Weight::Bold, Meaning::Info),
	(
		keyword::DEBUG,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(
		pick::POINTER,
		Hue::Cyan,
		Weight::Bold,
		Meaning::Selection,
		Mark::new("\u{f054}", ">")
	),
	(prompt::CARET, Hue::Default, Weight::Reverse, Meaning::Caret),
	(label::NAME, Hue::Magenta, Weight::Bold, Meaning::Name),
	(scope::LABEL, Hue::Magenta, Weight::Bold, Meaning::Name),
	(path::FILE, Hue::Cyan, Weight::Regular, Meaning::Path),
	(path::LOG, Hue::Cyan, Weight::Regular, Meaning::Path),
	(ready::ROLE, Hue::Magenta, Weight::Regular, Meaning::Name),
	(ready::PORT, Hue::Blue, Weight::Dim, Meaning::Port),
	(count::DONE, Hue::Default, Weight::Regular, Meaning::Neutral),
	(
		count::TOTAL,
		Hue::Default,
		Weight::Regular,
		Meaning::Neutral
	),
	(tally::PASSED, Hue::Green, Weight::Regular, Meaning::Passed),
	(tally::FAILED, Hue::Red, Weight::Regular, Meaning::Failed),
	(
		tally::TOTAL,
		Hue::Default,
		Weight::Regular,
		Meaning::Neutral
	),
	(
		tally::ZERO,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(
		separator::SYMBOL,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(
		separator::ELLIPSIS,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail,
		Mark::new("\u{2026}", "...")
	),
	(
		command::ARGV,
		Hue::Default,
		Weight::BoldDim,
		Meaning::Command
	),
	(
		hinted_command::ARGV,
		Hue::Default,
		Weight::Bold,
		Meaning::HintedCommand
	),
	(io_error::MESSAGE, Hue::Red, Weight::Italic, Meaning::Failed),
	(
		version::TEXT,
		Hue::Default,
		Weight::Regular,
		Meaning::Neutral
	),
	(
		word::PHRASE,
		Hue::Default,
		Weight::Regular,
		Meaning::Neutral
	),
	(
		level::QUIET,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(level::WARN, Hue::Yellow, Weight::Regular, Meaning::Warning),
	(level::ERROR, Hue::Red, Weight::Regular, Meaning::Failed),
	(
		debug::TARGET,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	(
		debug::MESSAGE,
		Hue::Default,
		Weight::Regular,
		Meaning::Neutral
	),
	(
		duration::MINUTE,
		Hue::Yellow,
		Weight::Bold,
		Meaning::DurationMinute
	),
	(
		duration::MINUTE_UNIT,
		Hue::Yellow,
		Weight::Dim,
		Meaning::DurationMinute
	),
	(
		duration::SECOND,
		Hue::Blue,
		Weight::Bold,
		Meaning::DurationSecond
	),
	(
		duration::SECOND_UNIT,
		Hue::Blue,
		Weight::Dim,
		Meaning::DurationSecond
	),
	(
		duration::MILLISECOND,
		Hue::Cyan,
		Weight::Bold,
		Meaning::DurationMillisecond
	),
	(
		duration::MILLISECOND_UNIT,
		Hue::Cyan,
		Weight::Dim,
		Meaning::DurationMillisecond
	),
];

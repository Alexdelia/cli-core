#[cfg(any(feature = "docker", feature = "git"))]
use crate::Mark;
#[cfg(feature = "age")]
use crate::resource::age;
#[cfg(feature = "cache")]
use crate::resource::cache_key;
#[cfg(feature = "config")]
use crate::resource::config;
#[cfg(feature = "env")]
use crate::resource::env;
#[cfg(feature = "notification")]
use crate::resource::notified;
#[cfg(feature = "secret")]
use crate::resource::secret;
#[cfg(feature = "size")]
use crate::resource::size;
#[cfg(feature = "docker")]
use crate::resource::tool::docker;
#[cfg(feature = "git")]
use crate::resource::tool::git;
#[cfg(feature = "value")]
use crate::resource::value;
#[cfg(any(
	feature = "age",
	feature = "cache",
	feature = "config",
	feature = "docker",
	feature = "env",
	feature = "git",
	feature = "notification",
	feature = "secret",
	feature = "size",
	feature = "value",
))]
use crate::{Hue, Meaning, Weight};
use crate::{Theme, theme};

pub(crate) const FEATURE: Theme = theme![
	#[cfg(feature = "docker")]
	(
		docker::MARK,
		Hue::True(29, 99, 237),
		Weight::Bold,
		Meaning::Brand("docker"),
		Mark::new("\u{f308}", "docker")
	),
	#[cfg(feature = "docker")]
	(
		docker::NAME,
		Hue::True(29, 99, 237),
		Weight::Bold,
		Meaning::Brand("docker")
	),
	#[cfg(feature = "git")]
	(
		git::BRANCH,
		Hue::True(232, 78, 49),
		Weight::Bold,
		Meaning::Brand("git")
	),
	#[cfg(feature = "git")]
	(
		git::COMMIT,
		Hue::True(232, 78, 49),
		Weight::Bold,
		Meaning::Brand("git"),
		Mark::prefix("\u{f417}")
	),
	#[cfg(feature = "env")]
	(env::NAME, Hue::Magenta, Weight::Regular, Meaning::Name),
	#[cfg(feature = "env")]
	(
		env::VALUE,
		Hue::Default,
		Weight::Italic,
		Meaning::SettingValue
	),
	#[cfg(feature = "config")]
	(config::KEY, Hue::Magenta, Weight::Bold, Meaning::Name),
	#[cfg(feature = "config")]
	(
		config::SOURCE,
		Hue::Default,
		Weight::Italic,
		Meaning::SettingValue
	),
	#[cfg(feature = "secret")]
	(
		secret::VALUE,
		Hue::Default,
		Weight::Italic,
		Meaning::SettingValue
	),
	#[cfg(feature = "value")]
	(
		value::TEXT,
		Hue::Default,
		Weight::Italic,
		Meaning::SettingValue
	),
	#[cfg(feature = "cache")]
	(
		cache_key::SHORT,
		Hue::Magenta,
		Weight::Regular,
		Meaning::Name
	),
	#[cfg(feature = "size")]
	(
		size::UNIT,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
	#[cfg(feature = "notification")]
	(notified::SCOPE, Hue::Magenta, Weight::Bold, Meaning::Name),
	#[cfg(feature = "age")]
	(
		age::DAY,
		Hue::True(90, 140, 230),
		Weight::Bold,
		Meaning::AgeDay
	),
	#[cfg(feature = "age")]
	(
		age::DAY_UNIT,
		Hue::True(90, 140, 230),
		Weight::Dim,
		Meaning::AgeDay
	),
	#[cfg(feature = "age")]
	(
		age::HOUR,
		Hue::True(50, 180, 170),
		Weight::Bold,
		Meaning::AgeHour
	),
	#[cfg(feature = "age")]
	(
		age::HOUR_UNIT,
		Hue::True(50, 180, 170),
		Weight::Dim,
		Meaning::AgeHour
	),
	#[cfg(feature = "age")]
	(
		age::MINUTE,
		Hue::True(70, 190, 130),
		Weight::Bold,
		Meaning::AgeMinute
	),
	#[cfg(feature = "age")]
	(
		age::MINUTE_UNIT,
		Hue::True(70, 190, 130),
		Weight::Dim,
		Meaning::AgeMinute
	),
	#[cfg(feature = "age")]
	(
		age::SECOND,
		Hue::True(110, 200, 100),
		Weight::Bold,
		Meaning::AgeSecond
	),
	#[cfg(feature = "age")]
	(
		age::SECOND_UNIT,
		Hue::True(110, 200, 100),
		Weight::Dim,
		Meaning::AgeSecond
	),
	#[cfg(feature = "age")]
	(
		age::AGO,
		Hue::Default,
		Weight::Dim,
		Meaning::SecondaryDetail
	),
];

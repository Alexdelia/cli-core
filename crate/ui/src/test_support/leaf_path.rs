use crate::resource;
use crate::{Leaf as _, Level};

pub const LEAF_PATH_LIST: &[&str] = &[
	resource::Address::PATH,
	#[cfg(feature = "age")]
	resource::AgeSecond::PATH,
	#[cfg(feature = "cache")]
	resource::CacheKey::PATH,
	resource::ChildTail::PATH,
	resource::Command::PATH,
	#[cfg(feature = "config")]
	resource::ConfigKey::PATH,
	#[cfg(feature = "config")]
	resource::ConfigSource::PATH,
	resource::Count::PATH,
	resource::DebugMessage::PATH,
	resource::DebugTarget::PATH,
	resource::Diagnostic::PATH,
	#[cfg(feature = "docker")]
	resource::tool::DockerContainer::PATH,
	#[cfg(feature = "docker")]
	resource::tool::DockerDaemon::PATH,
	#[cfg(feature = "docker")]
	resource::tool::DockerImage::PATH,
	resource::DurationMs::PATH,
	resource::ElapsedSecond::PATH,
	#[cfg(feature = "env")]
	resource::Env::PATH,
	#[cfg(feature = "env")]
	resource::EnvName::PATH,
	#[cfg(feature = "env")]
	resource::EnvUnset::PATH,
	#[cfg(feature = "git")]
	resource::tool::GitBranch::PATH,
	#[cfg(feature = "git")]
	resource::tool::GitCommit::PATH,
	#[cfg(feature = "git")]
	resource::tool::GitDate::PATH,
	#[cfg(feature = "git")]
	resource::tool::GitSubject::PATH,
	resource::HintedCommand::PATH,
	resource::IoError::PATH,
	resource::Keyword::PATH,
	resource::Label::PATH,
	Level::PATH,
	#[cfg(feature = "notification")]
	resource::Notified::PATH,
	#[cfg(feature = "secret")]
	resource::OneTimeCode::PATH,
	resource::Outcome::PATH,
	resource::PathFile::PATH,
	resource::PathLog::PATH,
	resource::PickPointer::PATH,
	resource::PickRun::PATH,
	resource::Prompt::PATH,
	resource::Ready::PATH,
	resource::ScopeLabel::PATH,
	#[cfg(feature = "secret")]
	resource::Secret::PATH,
	resource::Separator::PATH,
	#[cfg(feature = "size")]
	resource::Size::PATH,
	resource::Tally::PATH,
	#[cfg(feature = "value")]
	resource::Value::PATH,
	resource::Version::PATH,
	resource::Word::PATH,
];

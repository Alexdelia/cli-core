use std::ffi::OsString;

use tokio::process::Command;

pub(crate) const VALUE: &str = "demo-value";

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum EnvFate {
	Inherited,
	Removed,
	Set(OsString),
}

pub(crate) fn env_fate(command: &Command, name: &str) -> EnvFate {
	command
		.as_std()
		.get_envs()
		.find(|entry| entry.0 == name)
		.map_or(EnvFate::Inherited, |(_, value)| {
			value.map_or(EnvFate::Removed, |set| EnvFate::Set(set.to_owned()))
		})
}

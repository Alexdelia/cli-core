use std::io;
use std::path::Path;
use std::time::Duration;

use crate::event::{RunScope, TaskOutcome};
#[cfg(feature = "notification")]
use crate::resource::Outcome;
#[cfg(feature = "config")]
use crate::resource::config;
#[cfg(feature = "docker")]
use crate::resource::tool::docker;
#[cfg(feature = "git")]
use crate::resource::tool::git;
use crate::resource::{
	self, debug, keyword, outcome, path, pick, prompt, scope, separator, tally, word,
};
use crate::run_dir::RunSummary;
use crate::{Fragment, Level, label};

const CORE_SAMPLE_LIST: &[(&str, Sample)] = &[
	#[cfg(feature = "report")]
	("outcome.cache", outcome::cache),
	("outcome.ok", outcome::ok),
	("outcome.ko", outcome::ko),
	("outcome.skip", outcome::skip),
	("outcome.info", outcome::info),
	("outcome.run", outcome::run),
	("outcome.wait", outcome::wait),
	("keyword.error", keyword::error),
	("keyword.warning", keyword::warning),
	("keyword.help", keyword::help),
	("keyword.info", keyword::info),
	("keyword.debug", keyword::debug),
	("tally.passed", || tally::passed(4)),
	("tally.failed", || tally::failed(1)),
	("tally.total", || tally::total(5)),
	("tally.zero", || tally::total(0)),
	("separator.bar", separator::bar),
	("separator.dollar", separator::dollar),
	("separator.equals", separator::equals),
	("separator.slash", separator::slash),
	("separator.ellipsis", separator::ellipsis),
	("separator.arrow", separator::arrow),
	("duration", || resource::duration(Duration::from_secs(62))),
	("duration.millisecond", || {
		resource::duration(Duration::from_millis(1250))
	}),
	("elapsed", || resource::elapsed(Duration::from_millis(7900))),
	("label", || resource::label(label!("test-preflight"))),
	("scope.label", || scope::label("demo-1234")),
	("path.file", || {
		path::file(Path::new("/var/run/docker.sock"))
	}),
	("path.log", || {
		path::log(Path::new("/tmp/demo-1000/log/latest/build.log"))
	}),
	("count", || resource::count(3, 5)),
	("command", || {
		resource::command(&["cargo", "nextest", "run"])
	}),
	("hinted_command", || {
		resource::hinted_command(&["demo", "check", "all"])
	}),
	("io_error", || {
		resource::io_error(&io::Error::from(io::ErrorKind::PermissionDenied))
	}),
	("pick.pointer", pick::pointer),
	("pick.run", || pick::run(&pick_run_summary())),
	("prompt.confirm_key", prompt::confirm_key),
	("prompt.caret", || prompt::caret('q')),
	("prompt.caret_bar", prompt::caret_bar),
	("ready", || {
		resource::ready(
			label!("multi-simu"),
			&[(label!("simulator"), 30002), (label!("smtp"), 30003)],
		)
	}),
	("address", || resource::address("http://127.0.0.1:41000/")),
	("child_tail", || {
		resource::child_tail(&[
			"Error response from daemon:".to_owned(),
			"No such image".to_owned(),
		])
	}),
	("version", || resource::version("1.98.0")),
	("word", word::more),
	("level", || debug::level(Level::Warn)),
	("level.quiet", || debug::level(Level::Info)),
	("level.error", || debug::level(Level::Error)),
	("debug.target", || debug::target("proc::session::run_task")),
	("debug.message", || debug::message("cache hit 5ca1ab1e0123")),
	("diagnostic", || {
		resource::diagnostic(Some("front/lib/a.py"), Some(12), "unused import")
	}),
];

const FEATURE_SAMPLE_LIST: &[(&str, Sample)] = &[
	#[cfg(feature = "age")]
	("age", || resource::age(Duration::from_secs(16_507))),
	#[cfg(feature = "age")]
	("age.day", || resource::age(Duration::from_hours(51))),
	#[cfg(feature = "age")]
	("age.second", || resource::age(Duration::from_secs(40))),
	#[cfg(feature = "size")]
	("size", || resource::size(1_610_612_736)),
	#[cfg(feature = "cache")]
	("cache_key", || resource::cache_key("5ca1ab1e0123")),
	#[cfg(feature = "env")]
	("env", || resource::env("DOCKER_HOST", "tcp://h:2375")),
	#[cfg(feature = "env")]
	("env.name", || resource::env_name("DEMO_HOME")),
	#[cfg(feature = "env")]
	("env.unset", || resource::env_unset("DEMO_HOME")),
	#[cfg(feature = "config")]
	("config.key", || config::key("clean.run_age")),
	#[cfg(feature = "config")]
	("config.source", || config::source("7 days")),
	#[cfg(feature = "docker")]
	("docker.daemon", docker::daemon),
	#[cfg(feature = "docker")]
	("docker.image", || {
		docker::image("demo-dump:0123456789abcdef")
	}),
	#[cfg(feature = "docker")]
	("docker.container", || docker::container("demo-schema")),
	#[cfg(feature = "git")]
	("git.branch", || git::branch("demo-123")),
	#[cfg(feature = "git")]
	("git.commit", || git::commit("a1b2c3d")),
	#[cfg(feature = "git")]
	("git.subject", || git::subject("fix the api env")),
	#[cfg(feature = "git")]
	("git.date", || git::date("2026-11-17T10:00:00+01:00")),
	#[cfg(feature = "secret")]
	("secret", || resource::secret("pw-fake")),
	#[cfg(feature = "value")]
	("value", || resource::value("someone@example.com")),
	#[cfg(feature = "secret")]
	("one_time_code", || resource::one_time_code("005924")),
	#[cfg(feature = "notification")]
	("notified", || {
		resource::notified(Outcome::Ok, Some("demo-1234"), "check all")
	}),
];

type Sample = fn() -> Fragment;

#[must_use]
pub fn core_sample_list() -> Vec<(&'static str, Fragment)> {
	built(CORE_SAMPLE_LIST)
}

#[must_use]
pub fn feature_sample_list() -> Vec<(&'static str, Fragment)> {
	built(FEATURE_SAMPLE_LIST)
}

#[must_use]
pub fn sample_list() -> Vec<(&'static str, Fragment)> {
	[core_sample_list(), feature_sample_list()].concat()
}

fn built(maker_list: &[(&'static str, Sample)]) -> Vec<(&'static str, Fragment)> {
	maker_list
		.iter()
		.map(|&(name, sample)| (name, sample()))
		.collect()
}

fn pick_run_summary() -> RunSummary {
	RunSummary {
		duration_ms: Some(1250),
		name: "2026-10-26T11:31:28+01:00_doctor_4242".to_owned(),
		outcome: Some(TaskOutcome::Passed),
		process: label!("doctor"),
		scope: Some(RunScope {
			label: "demo-123".to_owned(),
			path: "/home/demo/dev/demo-123".to_owned(),
		}),
	}
}

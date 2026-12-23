use std::env::{current_dir, var_os};
use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

use log_filter::LogFilter;
use rustix::process::getuid;
use ui::run_dir::log_root;
use ui::{ColorEnv, UiEnv};

use crate::AppId;
use crate::agent::runs_under_agent;
use crate::tmpdir::lasting_tmpdir;

const LOG_SUFFIX: &str = "LOG";
const GLYPH_SUFFIX: &str = "GLYPHS";
const CLICOLOR_OFF: &str = "0";

#[derive(Debug)]
pub struct Environment {
	pub app: AppId,
	pub config_home: Option<PathBuf>,
	pub cwd: io::Result<PathBuf>,
	pub home: Option<PathBuf>,
	pub log_filter: LogFilter,
	pub path: OsString,
	pub tmpdir: Option<PathBuf>,
	pub ui: UiEnv,
	pub uid: u32,
}

impl Environment {
	pub(crate) fn from_lookup(
		app: AppId,
		lookup: &dyn Fn(&str) -> Option<OsString>,
		uid: u32,
		cwd: io::Result<PathBuf>,
	) -> Self {
		let text = |name: &str| lookup(name).map(|value| value.to_string_lossy().into_owned());
		let path = |name| {
			lookup(name)
				.filter(|value| !value.is_empty())
				.map(PathBuf::from)
		};
		let log_variable = app.variable(LOG_SUFFIX);
		let log_value = text(&log_variable);
		Self {
			app,
			config_home: path("XDG_CONFIG_HOME"),
			cwd,
			home: path("HOME"),
			log_filter: LogFilter::parse(&log_variable, log_value.as_deref()),
			path: lookup("PATH").unwrap_or_default(),
			tmpdir: lasting_tmpdir(lookup),
			ui: UiEnv {
				glyph: text(&app.variable(GLYPH_SUFFIX)),
				term: text("TERM"),
				claude_code: runs_under_agent(lookup),
				color: ColorEnv {
					no_color: lookup("NO_COLOR").is_some_and(|value| !value.is_empty()),
					clicolor_off: lookup("CLICOLOR").is_some_and(|value| value == CLICOLOR_OFF),
					clicolor_force: lookup("CLICOLOR_FORCE")
						.is_some_and(|value| !value.is_empty() && value != CLICOLOR_OFF),
				},
			},
			uid,
		}
	}

	#[must_use]
	pub fn from_process(app: AppId) -> Self {
		Self::from_lookup(app, &|name| var_os(name), getuid().as_raw(), current_dir())
	}

	#[must_use]
	pub fn log_root(&self) -> PathBuf {
		log_root(self.app.name, self.tmpdir.as_deref(), self.uid)
	}
}

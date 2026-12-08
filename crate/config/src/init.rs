use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::Path;

use app::{AppId, Context, Exit, fail_with_help};
use ui::{OutputOption, mode};

use crate::{ConfigEnv, ConfigView, InitError, file_path};

pub(crate) fn init(view: &dyn ConfigView, option: OutputOption, context: Context<'_>) -> Exit {
	let env = context.env;
	let stdio = context.stdio;
	match write_template(view, env.app, &ConfigEnv::from(env)) {
		Ok(()) => Exit::Ok,
		Err(error) => {
			let mode = mode(&option, stdio.terminal(), &env.ui, context.theme);
			fail_with_help(stdio, mode, &error.notice(), Exit::from(&error))
		}
	}
}

fn write_template(view: &dyn ConfigView, app: AppId, env: &ConfigEnv) -> Result<(), InitError> {
	let file = file_path(app, env).ok_or(InitError::NoLocation)?;
	create_parent(&file)?;
	OpenOptions::new()
		.write(true)
		.create_new(true)
		.open(&file)
		.and_then(|mut handle| handle.write_all(view.template().as_bytes()))
		.map_err(|error| InitError::opening(file, &error))
}

fn create_parent(file: &Path) -> Result<(), InitError> {
	file.parent().map_or(Ok(()), |dir| {
		fs::create_dir_all(dir).map_err(|error| InitError::Create {
			dir: dir.to_path_buf(),
			kind: error.kind(),
		})
	})
}

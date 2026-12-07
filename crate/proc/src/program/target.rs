use std::ffi::{OsStr, OsString};

use super::builder::Program;

pub(crate) fn argument_list(program: &Program) -> &[OsString] {
	program.argv().get(1..).unwrap_or_default()
}

pub(crate) fn executable(program: &Program) -> &OsStr {
	program.argv().first().map_or_default(OsString::as_os_str)
}

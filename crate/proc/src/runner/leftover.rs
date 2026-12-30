use std::ffi::OsString;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leftover {
	pub name: OsString,
	pub pid: u32,
}

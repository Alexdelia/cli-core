use std::io;

use super::report_notice::report_notice;
use super::{Mode, Stdio};
use crate::event::Notice;
use crate::layout;

pub fn report_warning(stdio: &mut Stdio, mode: Mode, notice: &Notice) -> io::Result<()> {
	report_notice(stdio, mode, notice, layout::warn)
}

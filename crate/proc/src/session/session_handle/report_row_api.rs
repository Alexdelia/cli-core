use std::path::Path;

use ui::{Fragment, Label, Notice, ReportRowId};

use super::super::report_row_handle::ReportRowHandle;
use super::Session;
use crate::error::ProcError;

impl Session<'_> {
	pub fn report_error<N>(&self, row: ReportRowId, notice: N)
	where
		N: Into<Notice>,
	{
		self.journal()
			.error(self.clock().now(), Some(row.0), notice);
	}

	pub fn report_info(&self, row: ReportRowId, fragment_list: Vec<Fragment>) {
		self.journal()
			.info(self.clock().now(), Some(row.0), fragment_list);
	}

	pub fn report_log_pointer(&self, row: ReportRowId, path: &Path) {
		self.journal()
			.report_log_pointer(self.clock().now(), row, path.to_path_buf());
	}

	pub fn report_row(&self, label: Label) -> Result<ReportRowHandle<'_>, ProcError> {
		if !self.report_mode {
			return Err(ProcError::ReportModeRequired);
		}
		let id = self.journal().report_row()?;
		Ok(ReportRowHandle::new(
			self.clock(),
			id,
			self.journal(),
			label,
		))
	}

	pub fn report_warn<N>(&self, row: ReportRowId, notice: N)
	where
		N: Into<Notice>,
	{
		self.journal().warn(self.clock().now(), Some(row.0), notice);
	}
}

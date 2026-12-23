use std::mem;

use super::detail_window::{DetailSelection, DetailWindow};
use super::diagnostic_budget::DiagnosticBudget;
use super::row::RowState;
use crate::event::Notice;
use crate::report::{DiagnosticWindow, ReportConfig, WindowedList};

#[derive(Clone, Debug)]
pub(crate) struct RowFinding {
	pub detail: DetailSelection,
	pub failing: WindowedList<Notice>,
	pub untouched: Vec<Notice>,
}

impl RowFinding {
	fn count_hidden_together(&mut self) {
		let hidden_block_count = mem::take(&mut self.detail.hidden_block_count);
		self.failing.hidden = self.failing.hidden.saturating_add(hidden_block_count);
	}

	pub(crate) fn select(
		config: ReportConfig,
		budget: &mut DiagnosticBudget,
		row: &RowState,
	) -> Self {
		let used_up = budget.is_used_up();
		let diagnostic = DiagnosticWindow::new(budget.narrowed(config))
			.select(row.failing().to_vec(), row.untouched().to_vec());
		budget.spend(diagnostic.failing.shown.len());
		let detail = DetailWindow::new(budget.narrowed(config)).select(row.detail_list());
		budget.spend(detail.block_list.len());
		let mut finding = Self {
			detail,
			failing: diagnostic.failing,
			untouched: diagnostic.untouched,
		};
		if used_up {
			finding.count_hidden_together();
		}
		finding
	}
}

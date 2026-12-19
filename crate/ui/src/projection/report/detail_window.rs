use crate::fragment::Fragment;
use crate::report::{ReportConfig, ReportDetailBlock};

const HEADER_LINE_COUNT: usize = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DetailBlockSelection {
	pub block_header: Fragment,
	pub block_location: Option<String>,
	pub hidden_line_count: usize,
	pub shown_line_list: Vec<Vec<Fragment>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DetailSelection {
	pub block_list: Vec<DetailBlockSelection>,
	pub hidden_block_count: usize,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct DetailWindow {
	config: ReportConfig,
}

impl DetailWindow {
	pub(crate) const fn new(config: ReportConfig) -> Self {
		Self { config }
	}

	pub(crate) fn select(&self, block_list: &[ReportDetailBlock]) -> DetailSelection {
		let block_total = block_list.len();
		let shown_block_list: Vec<&ReportDetailBlock> = self.config.detail_block_cap().map_or_else(
			|| block_list.iter().collect(),
			|limit| block_list.iter().take(limit).collect(),
		);
		let hidden_block_count = block_total.saturating_sub(shown_block_list.len());
		let selected_block_list = shown_block_list
			.into_iter()
			.map(|block| self.select_block(block))
			.collect();
		DetailSelection {
			block_list: selected_block_list,
			hidden_block_count,
		}
	}

	fn select_block(&self, block: &ReportDetailBlock) -> DetailBlockSelection {
		let line_total = block.content_line_list.len();
		let shown_line_list: Vec<Vec<Fragment>> = self.config.detail_line_cap().map_or_else(
			|| block.content_line_list.clone(),
			|limit| {
				block
					.content_line_list
					.iter()
					.take(limit.saturating_sub(framing_line_count(block)))
					.cloned()
					.collect()
			},
		);
		DetailBlockSelection {
			block_header: block.header.clone(),
			block_location: block.location.clone(),
			hidden_line_count: line_total.saturating_sub(shown_line_list.len()),
			shown_line_list,
		}
	}
}

fn framing_line_count(block: &ReportDetailBlock) -> usize {
	HEADER_LINE_COUNT.saturating_add(usize::from(block.location.is_some()))
}

use super::detail_window::DetailWindow;
use crate::label;
use crate::report::{ReportConfig, ReportDetailBlock};
use crate::resource;

fn block(index: usize, line_count: usize) -> ReportDetailBlock {
	let line_list = vec![vec![resource::label(label!("failed"))]; line_count];
	ReportDetailBlock::new(
		resource::label(label!("patient")),
		Some(format!("backend/test.rs:{index}:1")),
		line_list,
	)
}

#[test]
fn default_caps_header_location_and_body_at_20_lines_and_blocks_at_32() {
	let block_list: Vec<ReportDetailBlock> = (0..40).map(|index| block(index, 25)).collect();
	let selection = DetailWindow::new(ReportConfig::default()).select(&block_list);
	assert_eq!(selection.block_list.len(), 32);
	assert_eq!(selection.hidden_block_count, 8);
	assert!(selection.block_list.iter().all(|selected| {
		selected.shown_line_list.len() == 18 && selected.hidden_line_count == 7
	}));
}

#[test]
fn all_lifts_both_caps() {
	let block_list: Vec<ReportDetailBlock> = (0..40).map(|index| block(index, 25)).collect();
	let config = ReportConfig {
		all: true,
		..ReportConfig::default()
	};
	let selection = DetailWindow::new(config).select(&block_list);
	assert_eq!(selection.block_list.len(), 40);
	assert_eq!(selection.hidden_block_count, 0);
	assert!(selection.block_list.iter().all(|selected| {
		selected.shown_line_list.len() == 25 && selected.hidden_line_count == 0
	}));
}

#[test]
fn custom_limits_are_independent() {
	let block_list: Vec<ReportDetailBlock> = (0..5).map(|index| block(index, 10)).collect();
	let config = ReportConfig {
		all: false,
		detail_block_limit: 2,
		detail_line_limit: 3,
		diagnostic_limit: 32,
		verbose: false,
	};
	let selection = DetailWindow::new(config).select(&block_list);
	assert_eq!(selection.block_list.len(), 2);
	assert_eq!(selection.hidden_block_count, 3);
	assert_eq!(selection.block_list[0].shown_line_list.len(), 1);
	assert_eq!(selection.block_list[0].hidden_line_count, 9);
}

#[test]
fn a_block_without_location_keeps_one_more_body_line() {
	let mut without_location = block(0, 25);
	without_location.location = None;
	let selection = DetailWindow::new(ReportConfig::default()).select(&[without_location]);
	assert_eq!(selection.block_list[0].shown_line_list.len(), 19);
	assert_eq!(selection.block_list[0].hidden_line_count, 6);
}

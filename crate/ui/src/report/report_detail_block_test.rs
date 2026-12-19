use super::ReportDetailBlock;
use crate::{label, resource};

#[test]
fn detail_block_keeps_header_location_and_content_fragments() {
	let block = ReportDetailBlock::new(
		resource::label(label!("patient::create_test")),
		Some("backend/test.rs:42:5".to_owned()),
		vec![vec![
			resource::label(label!("assertion")),
			resource::label(label!("failed")),
		]],
	);
	assert_eq!(block.location.as_deref(), Some("backend/test.rs:42:5"));
	assert_eq!(block.content_line_list.len(), 1);
	assert_eq!(block.content_line_list[0].len(), 2);
	let encoded = serde_json::to_string(&block).unwrap();
	let decoded: ReportDetailBlock = serde_json::from_str(&encoded).unwrap();
	assert_eq!(decoded, block);
}

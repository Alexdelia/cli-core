use super::PortRange;

#[test]
fn range_bounds_overlap_and_counter() {
	let range = PortRange::new(30000, 30002);
	assert_eq!(range.len(), 3);
	assert!(!range.is_empty());
	assert!(range.contains(30000));
	assert!(range.contains(30002));
	assert!(!range.contains(29999));
	assert!(!range.contains(30003));
	let lower = PortRange::new(20000, 25000);
	let upper = PortRange::new(25001, 40000);
	assert!(!lower.overlaps(&upper));
	assert!(!upper.overlaps(&lower));
	assert!(lower.overlaps(&PortRange::new(24000, 26000)));
	assert_eq!(range.to_string(), "30000-30002");
}

#[test]
fn invalid_range_reports_empty_and_zero_length() {
	let range = PortRange::new(30002, 30000);
	assert!(range.is_empty());
	assert_eq!(range.len(), 0);
	assert!(!range.contains(30001));
}

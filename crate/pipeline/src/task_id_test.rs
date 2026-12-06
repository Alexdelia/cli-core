use crate::TaskId;

#[test]
fn task_id_displays_its_name() {
	assert_eq!(TaskId::new("lint").to_string(), "lint");
}

#[test]
fn task_id_orders_by_name() {
	assert!(TaskId::new("a") < TaskId::new("b"));
}

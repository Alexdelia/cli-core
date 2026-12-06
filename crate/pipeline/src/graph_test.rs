use crate::test_support::spec;
use crate::{Graph, GraphError, TaskId};

#[test]
fn cycle_is_refused() {
	let error = Graph::new(vec![spec("b", &["a"]), spec("a", &["b"]), spec("c", &[])]).unwrap_err();
	assert_eq!(
		error,
		GraphError::Cycle(vec![TaskId::new("a"), TaskId::new("b")])
	);
}

#[test]
fn self_need_is_a_cycle() {
	let error = Graph::new(vec![spec("a", &["a"])]).unwrap_err();
	assert_eq!(error, GraphError::Cycle(vec![TaskId::new("a")]));
}

#[test]
fn unknown_need_is_refused() {
	let error = Graph::new(vec![spec("a", &[]), spec("b", &["a", "ghost"])]).unwrap_err();
	assert_eq!(
		error,
		GraphError::UnknownNeed {
			task: TaskId::new("b"),
			need: TaskId::new("ghost"),
		}
	);
}

#[test]
fn duplicate_is_refused() {
	let error = Graph::new(vec![spec("a", &[]), spec("a", &[])]).unwrap_err();
	assert_eq!(error, GraphError::Duplicate(TaskId::new("a")));
}

#[test]
fn spec_list_puts_each_need_before_its_task() {
	let graph = Graph::new(vec![spec("c", &["b"]), spec("b", &["a"]), spec("a", &[])]).unwrap();
	let order: Vec<String> = graph
		.spec_list()
		.iter()
		.map(|spec| spec.id.to_string())
		.collect();
	assert_eq!(order, ["a", "b", "c"]);
}

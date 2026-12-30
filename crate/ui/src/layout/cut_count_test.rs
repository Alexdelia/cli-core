use super::{LineShape, cut_count};
use crate::label;
use crate::test_support::shown::{markup_line, plain_line};

#[test]
fn cut_count_of_a_log_line_is_the_label_an_equals_and_each_number() {
	let line = cut_count(&label!("build"), 500, 600, LineShape::Log);
	assert_eq!(plain_line(&line), "build = 500/600");
	assert_eq!(
		markup_line(&line),
		"{label}build{/} {separator}={/} {count}500{/}{separator}/{/}{tally}600{/}"
	);
}

#[test]
fn cut_count_on_a_terminal_stands_where_the_pointer_counts() {
	let line = cut_count(&label!("build"), 500, 600, LineShape::Terminal);
	assert_eq!(plain_line(&line), "\t500/600");
}

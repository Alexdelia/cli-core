use crate::core_theme::THEME;
use crate::event::Record;
use crate::layout::LineShape;
use crate::projection::{Append, Sink};
use crate::serializer::{Plain, Serializer};
use crate::test_support::solo::Solo;

pub(crate) fn log_append(
	serializer: Box<dyn Serializer>,
	split_stderr: bool,
	target: Sink,
) -> Append {
	Append::new(serializer, split_stderr, target, LineShape::Log)
}

pub(crate) fn append(split_stderr: bool, target: Sink) -> Solo<Append> {
	Solo::new(log_append(
		Box::new(Plain::new(&THEME)),
		split_stderr,
		target,
	))
}

pub(crate) fn run(append: &mut Solo<Append>, record_list: &[Record]) -> Vec<(Sink, String)> {
	record_list
		.iter()
		.flat_map(|record| append.apply(record).0)
		.collect()
}

pub(crate) fn text_list(frame: &[(Sink, String)]) -> Vec<&str> {
	frame
		.iter()
		.map(|pair| pair.1.trim_end_matches('\n'))
		.collect()
}

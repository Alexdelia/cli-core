use app::{Context, Exit};

pub(crate) fn hello(context: &mut Context<'_>) -> Exit {
	context
		.stdio
		.machine()
		.out("hello\n")
		.map_or(Exit::IoError, |()| Exit::Ok)
}

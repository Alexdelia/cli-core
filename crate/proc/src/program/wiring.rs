#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wiring {
	Attached,
	Passthrough,
	Pipe,
	Pty,
	StderrPty,
}

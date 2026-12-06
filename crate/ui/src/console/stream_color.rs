#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StreamColor {
	pub stderr: bool,
	pub stdout: bool,
}

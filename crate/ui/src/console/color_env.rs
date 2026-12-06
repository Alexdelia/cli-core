#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ColorEnv {
	pub clicolor_force: bool,
	pub clicolor_off: bool,
	pub no_color: bool,
}

use super::AskError;
use crate::console::Mode;
use crate::fragment::Fragment;

pub trait Prompter: Send {
	fn confirm(
		&mut self,
		question: &[Fragment],
		mode: Mode,
		interrupted: &dyn Fn() -> bool,
	) -> Result<bool, AskError>;

	fn pick(
		&mut self,
		item_list: &[Fragment],
		mode: Mode,
		interrupted: &dyn Fn() -> bool,
	) -> Result<Option<usize>, AskError>;
}

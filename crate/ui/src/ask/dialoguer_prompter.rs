use std::io;
use std::sync::Arc;

use console::Term;
use dialoguer::{Confirm, FuzzySelect};

use super::abandoned_termios::AbandonedTermios;
use super::drawn_frame::DrawnFrame;
use super::frame_writer::FrameWriter;
use super::prompt_device::PromptDevice;
use super::prompt_theme::PromptTheme;
use super::prompt_thread::answered_on_thread;
use super::saved_termios::SavedTermios;
use super::terminal_guard::TerminalGuard;
use super::{AskError, Prompter};
use crate::console::Mode;
use crate::fragment::Fragment;
use crate::terminal_escape::AUTOWRAP_OFF;

const PICK_ROW_LIMIT: usize = 10;

pub(crate) struct DialoguerPrompter<D: PromptDevice> {
	abandoned: AbandonedTermios<D::Input>,
	device: D,
}

impl<D: PromptDevice> DialoguerPrompter<D> {
	fn guarded<T, A>(&mut self, interrupted: &dyn Fn() -> bool, ask: A) -> Result<T, AskError>
	where
		T: Send + 'static,
		A: FnOnce(Term) -> io::Result<T> + Send + 'static,
	{
		SavedTermios::save(self.device.input())
			.map_err(AskError::Io)
			.map_or_else(Err, |saved| {
				let answer = answered_under_guard(&self.device, &saved, interrupted, ask);
				self.abandoned.keep_if_interrupted(saved, &answer);
				answer
			})
	}

	pub(crate) const fn new(device: D) -> Self {
		Self {
			abandoned: AbandonedTermios::new(),
			device,
		}
	}
}

impl<D: PromptDevice> Prompter for DialoguerPrompter<D> {
	fn confirm(
		&mut self,
		question: &[Fragment],
		mode: Mode,
		interrupted: &dyn Fn() -> bool,
	) -> Result<bool, AskError> {
		let owned_question = question.to_vec();
		self.guarded(interrupted, move |term| {
			confirmed(&term, owned_question, mode)
		})
	}

	fn pick(
		&mut self,
		item_list: &[Fragment],
		mode: Mode,
		interrupted: &dyn Fn() -> bool,
	) -> Result<Option<usize>, AskError> {
		let offered = (!item_list.is_empty()).then(|| item_list.to_vec());
		offered.map_or(Ok(None), |offered_list| {
			self.guarded(interrupted, move |term| picked(&term, &offered_list, mode))
		})
	}
}

fn answered_under_guard<D, T, A>(
	device: &D,
	saved: &SavedTermios<D::Input>,
	interrupted: &dyn Fn() -> bool,
	ask: A,
) -> Result<T, AskError>
where
	D: PromptDevice,
	T: Send + 'static,
	A: FnOnce(Term) -> io::Result<T> + Send + 'static,
{
	let frame = Arc::new(DrawnFrame::default());
	let _guard = TerminalGuard::new(saved, Arc::clone(&frame), device.output());
	let input = device.input();
	let output = FrameWriter::new(device.output(), frame);
	answered_on_thread(
		move || ask(Term::read_write_pair(input, output)),
		interrupted,
	)
}

fn confirmed(term: &Term, question: Vec<Fragment>, mode: Mode) -> io::Result<bool> {
	let (_row_count, column_count) = term.size();
	let theme = PromptTheme::confirming(mode, question, Some(usize::from(column_count)));
	term.write_str(AUTOWRAP_OFF)?;
	Confirm::with_theme(&theme)
		.default(false)
		.report(false)
		.interact_on_opt(term)
		.map(Option::unwrap_or_default)
		.map_err(io::Error::from)
}

fn picked(term: &Term, item_list: &[Fragment], mode: Mode) -> io::Result<Option<usize>> {
	let (_row_count, column_count) = term.size();
	let theme = PromptTheme::picking(mode, item_list, usize::from(column_count));
	term.write_str(AUTOWRAP_OFF)?;
	FuzzySelect::with_theme(&theme)
		.items(theme.key_list())
		.default(0)
		.max_length(PICK_ROW_LIMIT)
		.report(false)
		.clear(true)
		.interact_on_opt(term)
		.map_err(io::Error::from)
}

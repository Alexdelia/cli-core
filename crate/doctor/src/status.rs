use ui::Prose;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
	Known(Prose),
	Missing { help: Prose, prose: Prose },
	Ok,
	Skipped(Prose),
	Warned { help: Prose, prose: Prose },
}

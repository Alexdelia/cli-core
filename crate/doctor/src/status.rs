use ui::Prose;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
	Missing { help: Prose, prose: Prose },
	Ok,
	Skipped(Prose),
	Warned { help: Prose, prose: Prose },
}

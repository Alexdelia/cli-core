use std::process;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Holder {
	owner: String,
	pid: u32,
}

impl Holder {
	#[must_use]
	pub fn current<Owner>(owner: Owner) -> Self
	where
		Owner: Into<String>,
	{
		Self::new(process::id(), owner)
	}

	pub(crate) fn decode(text: &str) -> Option<Self> {
		let (pid_line, owner_line) = text.split_once('\n')?;
		let pid = pid_line.strip_prefix("pid=")?.parse().ok()?;
		let owner = owner_line.strip_suffix('\n')?;
		Some(Self {
			owner: owner.to_owned(),
			pid,
		})
	}

	pub(crate) fn encode(&self) -> String {
		format!("pid={pid}\n{owner}\n", pid = self.pid, owner = self.owner)
	}

	#[must_use]
	pub fn new<Owner>(pid: u32, owner: Owner) -> Self
	where
		Owner: Into<String>,
	{
		Self {
			owner: owner.into(),
			pid,
		}
	}

	#[must_use]
	pub fn owner(&self) -> &str {
		&self.owner
	}

	#[must_use]
	pub const fn pid(&self) -> u32 {
		self.pid
	}
}

use ui::Label;
use ui::run_dir::LATEST;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunChoice {
	Process(Label),
	Run(String),
}

impl RunChoice {
	pub fn parse(value: &str) -> Result<Self, String> {
		if value.starts_with(|head: char| head.is_ascii_digit()) || value == LATEST {
			Ok(Self::Run(value.to_owned()))
		} else {
			Label::parse(value)
				.map(Self::Process)
				.map_err(|_label_error| format!("'{value}' is neither a run nor a tool name"))
		}
	}
}

use crate::styled_line::StyledLine;

pub trait Serializer: Send {
	fn line(&self, line: &StyledLine) -> String;
}

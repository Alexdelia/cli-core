use anstyle_parse::Params;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Token {
	Backspace,
	CarriageReturn,
	EraseLine,
	EraseToLineEnd,
	Sgr(Box<Params>),
	Text(String),
}

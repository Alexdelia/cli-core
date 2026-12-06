use crate::style_key::StyleKey;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Joint {
	Colon,
	Pad(StyleKey),
	Space,
	Tab,
}

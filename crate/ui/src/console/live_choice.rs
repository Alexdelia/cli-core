use clap::ValueEnum;
use clap::builder::PossibleValue;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveChoice {
	Always,
	Auto,
	Never,
}

impl ValueEnum for LiveChoice {
	fn to_possible_value(&self) -> Option<PossibleValue> {
		let value = match *self {
			Self::Always => PossibleValue::new("always").help("live view even into a pipe"),
			Self::Auto => PossibleValue::new("auto").help("live view on a sized terminal"),
			Self::Never => PossibleValue::new("never").help("never draw the live view"),
		};
		Some(value)
	}

	fn value_variants<'variant>() -> &'variant [Self] {
		&[Self::Auto, Self::Always, Self::Never]
	}
}

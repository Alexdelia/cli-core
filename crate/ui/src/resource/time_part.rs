use super::duration::{
	GAP, MILLISECOND, MILLISECOND_UNIT, MINUTE, MINUTE_UNIT, SECOND, SECOND_UNIT,
};
use crate::span::Span;
use crate::style_key::StyleKey;

const SECOND_PER_MINUTE: u64 = 60;

#[derive(Clone, Copy)]
pub(crate) enum TimeUnit {
	Millisecond,
	Minute,
	Second,
}

impl TimeUnit {
	const fn amount_style(self) -> StyleKey {
		match self {
			Self::Millisecond => MILLISECOND,
			Self::Minute => MINUTE,
			Self::Second => SECOND,
		}
	}

	const fn suffix(self) -> &'static str {
		match self {
			Self::Millisecond => "ms",
			Self::Minute => "m",
			Self::Second => "s",
		}
	}

	const fn unit_style(self) -> StyleKey {
		match self {
			Self::Millisecond => MILLISECOND_UNIT,
			Self::Minute => MINUTE_UNIT,
			Self::Second => SECOND_UNIT,
		}
	}
}

pub(crate) fn whole_second(second: u64) -> Vec<Span> {
	match second {
		SECOND_PER_MINUTE.. => [
			part(
				TimeUnit::Minute,
				second.div_euclid(SECOND_PER_MINUTE).to_string(),
			),
			vec![gap()],
			part(
				TimeUnit::Second,
				format!("{:02}", second.rem_euclid(SECOND_PER_MINUTE)),
			),
		]
		.concat(),
		_ => part(TimeUnit::Second, second.to_string()),
	}
}

pub(crate) fn part(unit: TimeUnit, amount: String) -> Vec<Span> {
	vec![
		Span::text(unit.amount_style(), amount),
		Span::text(unit.unit_style(), unit.suffix()),
	]
}

pub(crate) fn gap() -> Span {
	Span::text(GAP, " ")
}

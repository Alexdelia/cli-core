use serde::{Deserialize, Serialize};

use super::age::{
	AGO, DAY, DAY_UNIT, GAP, HOUR, HOUR_UNIT, MINUTE, MINUTE_UNIT, SECOND, SECOND_UNIT,
};
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

const AGO_TEXT: &str = "ago";
const HOUR_PER_DAY: u64 = 24;
const MINUTE_PER_HOUR: u64 = 60;
const SECOND_PER_DAY: u64 = 24 * SECOND_PER_HOUR;
const SECOND_PER_HOUR: u64 = 60 * SECOND_PER_MINUTE;
const SECOND_PER_MINUTE: u64 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct AgeSecond(pub u64);

#[derive(Clone, Copy)]
enum AgeUnit {
	Day,
	Hour,
	Minute,
	Second,
}

impl AgeUnit {
	const fn style(self) -> (StyleKey, StyleKey, &'static str) {
		match self {
			Self::Day => (DAY, DAY_UNIT, "d"),
			Self::Hour => (HOUR, HOUR_UNIT, "h"),
			Self::Minute => (MINUTE, MINUTE_UNIT, "m"),
			Self::Second => (SECOND, SECOND_UNIT, "s"),
		}
	}
}

impl Leaf for AgeSecond {
	const PATH: &'static str = "age";

	fn span_list(&self) -> Vec<Span> {
		let second = self.0;
		let amount_list = match second {
			SECOND_PER_DAY.. => [
				part(AgeUnit::Day, second.div_euclid(SECOND_PER_DAY).to_string()),
				vec![Span::text(GAP, " ")],
				part(
					AgeUnit::Hour,
					format!(
						"{:02}",
						second.div_euclid(SECOND_PER_HOUR).rem_euclid(HOUR_PER_DAY)
					),
				),
			]
			.concat(),
			SECOND_PER_HOUR.. => [
				part(
					AgeUnit::Hour,
					second.div_euclid(SECOND_PER_HOUR).to_string(),
				),
				vec![Span::text(GAP, " ")],
				part(
					AgeUnit::Minute,
					format!(
						"{:02}",
						second
							.div_euclid(SECOND_PER_MINUTE)
							.rem_euclid(MINUTE_PER_HOUR)
					),
				),
			]
			.concat(),
			SECOND_PER_MINUTE.. => part(
				AgeUnit::Minute,
				second.div_euclid(SECOND_PER_MINUTE).to_string(),
			),
			_ => part(AgeUnit::Second, second.to_string()),
		};
		[
			amount_list,
			vec![Span::text(GAP, " "), Span::text(AGO, AGO_TEXT)],
		]
		.concat()
	}
}

fn part(unit: AgeUnit, amount: String) -> Vec<Span> {
	let (amount_style, unit_style, suffix) = unit.style();
	vec![
		Span::text(amount_style, amount),
		Span::text(unit_style, suffix),
	]
}

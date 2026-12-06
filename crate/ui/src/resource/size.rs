use serde::{Deserialize, Serialize};

use super::count::DONE;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

const DECIMAL_BELOW_IN_TENTH: u128 = 10 * TENTH_PER_UNIT;
const STEP: u128 = 1024;
const TENTH_PER_UNIT: u128 = 10;
const UNIT_LIST: [&str; 4] = ["KiB", "MiB", "GiB", "TiB"];

pub const UNIT: StyleKey = StyleKey::new("size.unit");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Size(pub u64);

impl Leaf for Size {
	const PATH: &'static str = "size";

	fn span_list(&self) -> Vec<Span> {
		let (amount, unit) = amount_and_unit(self.0);
		vec![Span::text(DONE, amount), Span::text(UNIT, unit)]
	}
}

#[must_use]
pub fn size(byte_total: u64) -> Fragment {
	Fragment::from(Size(byte_total))
}

fn amount_and_unit(byte_total: u64) -> (String, &'static str) {
	let byte_count = u128::from(byte_total);
	if byte_count < STEP {
		return (byte_total.to_string(), "B");
	}
	let mut divisor = STEP;
	let mut unit_list = UNIT_LIST.as_slice();
	while let Some((_, bigger_list)) = unit_list.split_first()
		&& !bigger_list.is_empty()
		&& rounded(byte_count, divisor) >= STEP
	{
		divisor = divisor.saturating_mul(STEP);
		unit_list = bigger_list;
	}
	let tenth = rounded(byte_count.saturating_mul(TENTH_PER_UNIT), divisor);
	let amount = if tenth < DECIMAL_BELOW_IN_TENTH {
		format!(
			"{}.{}",
			tenth.div_euclid(TENTH_PER_UNIT),
			tenth.rem_euclid(TENTH_PER_UNIT)
		)
	} else {
		rounded(byte_count, divisor).to_string()
	};
	(amount, unit_list.first().copied().unwrap_or_default())
}

const fn rounded(dividend: u128, divisor: u128) -> u128 {
	dividend
		.saturating_add(divisor.div_euclid(2))
		.div_euclid(divisor)
}

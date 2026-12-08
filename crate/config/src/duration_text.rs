use std::time::Duration;

const UNIT_LIST: [(char, u64); 4] = [('d', 86_400), ('h', 3_600), ('m', 60), ('s', 1)];
const SECOND_UNIT: (char, u64) = ('s', 1);

#[must_use]
pub fn parse_duration(text: &str) -> Option<Duration> {
	let (unit_index, unit) = text.char_indices().last()?;
	let (digit_text, _) = text.split_at(unit_index);
	let second_per_unit = UNIT_LIST
		.iter()
		.find(|&&(name, _)| name == unit)
		.map(|&(_, second)| second)?;
	if digit_text.is_empty() || !digit_text.bytes().all(|byte| byte.is_ascii_digit()) {
		return None;
	}
	digit_text
		.parse::<u64>()
		.ok()?
		.checked_mul(second_per_unit)
		.map(Duration::from_secs)
}

#[must_use]
pub fn format_duration(duration: Duration) -> String {
	let second = duration.as_secs();
	let (unit, second_per_unit) = UNIT_LIST
		.iter()
		.find(|&&(_, second_per_unit)| second != 0 && second.is_multiple_of(second_per_unit))
		.copied()
		.unwrap_or(SECOND_UNIT);
	let count = second.checked_div(second_per_unit).unwrap_or(second);
	format!("{count}{unit}")
}

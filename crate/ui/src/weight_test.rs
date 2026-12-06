use ::console::Style;

use crate::Weight;

#[test]
fn weight_applies_its_console_attribute() {
	let table = [
		(Weight::Bold, Style::new().bold()),
		(Weight::BoldDim, Style::new().bold().dim()),
		(Weight::Dim, Style::new().dim()),
		(Weight::Italic, Style::new().italic()),
		(Weight::Regular, Style::new()),
		(Weight::Reverse, Style::new().reverse()),
	];
	for (weight, expected) in table {
		assert_eq!(weight.on(Style::new()), expected, "{weight:?}");
	}
}

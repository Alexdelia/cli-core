use serde_json::json;

use crate::GlyphMode;
use crate::resource::size;
use crate::test_support::shown::{ansi, markup, plain};

const KIB: u64 = 1024;
const MIB: u64 = KIB * KIB;
const GIB: u64 = MIB * KIB;
const TIB: u64 = GIB * KIB;

#[test]
fn size_format_table() {
	let table = [
		(0, "0B"),
		(512, "512B"),
		(1023, "1023B"),
		(KIB, "1.0KiB"),
		(1536, "1.5KiB"),
		(KIB * 1023 + 1000, "1.0MiB"),
		((GIB * 3).div_euclid(2), "1.5GiB"),
		(10 * GIB, "10GiB"),
		((GIB * 996).div_euclid(100), "10GiB"),
		((GIB * 994).div_euclid(100), "9.9GiB"),
		(46 * GIB, "46GiB"),
		(3 * TIB, "3.0TiB"),
		(2048 * TIB, "2048TiB"),
		(u64::MAX, "16777216TiB"),
	];
	for (byte_total, expected) in table {
		assert_eq!(plain(size(byte_total)), expected, "{byte_total}");
	}
}

#[test]
fn size_amount_is_neutral_and_unit_is_dim() {
	assert_eq!(ansi(GlyphMode::Ascii, size(1536)), "1.5\x1b[2mKiB\x1b[0m");
	assert_eq!(markup(size(512)), "{size}512B{/}");
}

#[test]
fn size_wire_form_is_the_byte_count() {
	assert_eq!(size(1536).value(), &json!(1536_u64));
}

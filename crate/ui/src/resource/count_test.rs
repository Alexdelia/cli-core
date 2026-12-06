use serde_json::json;

use crate::Leaf as _;
use crate::resource::{Count, count, number};
use crate::test_support::shown::{markup, plain};

#[test]
fn number_is_a_count_without_total() {
	assert_eq!(plain(number(42)), "42");
	assert_eq!(markup(number(42)), "{count}42{/}");
	assert_eq!(plain(count(1, 2)), "1/2");
}

#[test]
fn number_keeps_the_wire_form_of_a_count() {
	assert_eq!(number(3).path(), Count::PATH);
	assert_eq!(number(3).value(), &json!({"done": 3_u64}));
	assert_eq!(count(3, 5).value(), &json!({"done": 3_u64, "total": 5_u64}));
}

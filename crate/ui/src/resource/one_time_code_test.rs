use super::one_time_code::one_time_code;
use crate::test_support::shown::{markup, plain};

#[test]
fn one_time_code_keeps_its_leading_zero() {
	assert_eq!(plain(one_time_code("005924")), "005924");
	assert_eq!(markup(one_time_code("005924")), "{one_time_code}005924{/}");
}

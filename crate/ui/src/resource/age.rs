use std::time::Duration;

use super::age_second::AgeSecond;
use crate::fragment::Fragment;
use crate::style_key::StyleKey;

pub const AGO: StyleKey = StyleKey::new("age.ago");
pub const DAY: StyleKey = StyleKey::new("age.day");
pub const DAY_UNIT: StyleKey = StyleKey::new("age.day_unit");
pub const GAP: StyleKey = StyleKey::new("age.gap");
pub const HOUR: StyleKey = StyleKey::new("age.hour");
pub const HOUR_UNIT: StyleKey = StyleKey::new("age.hour_unit");
pub const MINUTE: StyleKey = StyleKey::new("age.minute");
pub const MINUTE_UNIT: StyleKey = StyleKey::new("age.minute_unit");
pub const SECOND: StyleKey = StyleKey::new("age.second");
pub const SECOND_UNIT: StyleKey = StyleKey::new("age.second_unit");

#[must_use]
pub fn age(age: Duration) -> Fragment {
	Fragment::from(AgeSecond(age.as_secs()))
}

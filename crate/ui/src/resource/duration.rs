use std::time::Duration;

use super::duration_ms::DurationMs;
use crate::fragment::Fragment;
use crate::style_key::StyleKey;

pub const GAP: StyleKey = StyleKey::new("duration.gap");
pub const MILLISECOND: StyleKey = StyleKey::new("duration.millisecond");
pub const MILLISECOND_UNIT: StyleKey = StyleKey::new("duration.millisecond_unit");
pub const MINUTE: StyleKey = StyleKey::new("duration.minute");
pub const MINUTE_UNIT: StyleKey = StyleKey::new("duration.minute_unit");
pub const SECOND: StyleKey = StyleKey::new("duration.second");
pub const SECOND_UNIT: StyleKey = StyleKey::new("duration.second_unit");

#[must_use]
pub fn duration(elapsed: Duration) -> Fragment {
	Fragment::from(DurationMs(
		u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX),
	))
}

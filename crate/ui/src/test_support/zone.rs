use jiff::ZonedDateTime;
use jiff::civil::date;
use jiff::tz::{self, TimeZone};

pub(crate) fn zoned_at(day: i8, second: i8) -> ZonedDateTime {
	date(2026, 10, day)
		.at(15, 30, second, 0)
		.to_zoned_datetime(TimeZone::fixed(tz::offset(2)))
		.unwrap()
}

pub(crate) fn zoned(second: i8) -> ZonedDateTime {
	zoned_at(23, second)
}

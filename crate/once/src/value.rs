use std::io;

use crate::place::{Place, retry_missing, sealed};

pub(crate) fn put_value(place: &Place, byte_list: &[u8]) -> io::Result<()> {
	let content = sealed(byte_list);
	retry_missing(|| place.replace(&content))
}

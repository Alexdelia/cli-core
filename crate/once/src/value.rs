use std::io;

use crate::place::{Place, retry_missing};

pub(crate) fn put_value(place: &Place, byte_list: &[u8]) -> io::Result<()> {
	retry_missing(|| place.replace_sealed(byte_list))
}

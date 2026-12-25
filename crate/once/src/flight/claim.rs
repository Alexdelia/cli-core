use std::io;

pub(super) const CLAIM_COUNT: usize = 64;

pub(super) fn claimed<Lock>(
	mut try_exclusive: impl FnMut() -> io::Result<Option<Lock>>,
	is_held: impl Fn() -> io::Result<bool>,
) -> io::Result<Option<Lock>> {
	for _ in 0..CLAIM_COUNT {
		let taken = try_exclusive()?;
		if taken.is_some() || is_held()? {
			return Ok(taken);
		}
	}
	Ok(None)
}

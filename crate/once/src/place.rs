mod absence;
mod age;
#[cfg(test)]
mod age_test;
mod area;
mod atomic_file;
mod bounded_read;
#[cfg(test)]
mod large_file_test;
mod location;
#[cfg(test)]
mod location_test;
mod missing_retry;
#[cfg(test)]
mod missing_retry_test;
mod regular_file;
#[cfg(test)]
mod regular_file_test;
mod seal;
#[cfg(test)]
mod seal_test;

pub(crate) use absence::absent_as_none;
pub(crate) use age::{age_cutoff, is_old, refresh_if_old, touch};
pub(crate) use area::Area;
pub(crate) use atomic_file::{TEMPORARY_PREFIX, replace};
pub(crate) use bounded_read::{READ_LIMIT, read_bounded};
pub(crate) use location::Place;
pub(crate) use missing_retry::retry_missing;
pub(crate) use regular_file::open_regular;
pub(crate) use seal::CONTENT_LIMIT;
#[cfg(test)]
pub(crate) use seal::sealed;

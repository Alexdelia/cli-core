mod absence;
mod age;
#[cfg(test)]
mod age_test;
mod area;
mod atomic_file;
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
pub(crate) use age::{age_cutoff, refresh_if_old, touch};
pub(crate) use area::Area;
pub(crate) use atomic_file::{TEMPORARY_PREFIX, replace};
pub(crate) use location::Place;
pub(crate) use missing_retry::retry_missing;
pub(crate) use regular_file::open_regular;
pub(crate) use seal::sealed;

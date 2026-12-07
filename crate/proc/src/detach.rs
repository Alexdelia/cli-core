mod executable_lookup;
#[cfg(test)]
mod executable_lookup_test;
mod launched;
#[cfg(test)]
mod launched_test;
mod start;
#[cfg(test)]
mod start_test;

pub(crate) use executable_lookup::{launcher, require_target};
pub use launched::Launched;
pub use start::detach;

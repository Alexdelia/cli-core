mod clock;
mod manual;
#[cfg(test)]
mod manual_test;
mod system;
#[cfg(test)]
mod system_test;

pub use clock::{Clock, Sleep};
pub use manual::ManualClock;
pub use system::SystemClock;

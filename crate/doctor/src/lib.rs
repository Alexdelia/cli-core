mod doctor_command;
#[cfg(test)]
mod doctor_command_test;
mod executable;
#[cfg(test)]
mod executable_test;
mod on_path;
#[cfg(test)]
mod on_path_test;
mod probe;
mod render;
#[cfg(test)]
mod render_test;
mod status;
#[cfg(test)]
mod test_support;

pub use doctor_command::doctor_command;
pub use executable::Executable;
pub use on_path::{executable_on_path_list, found_on_path, is_on_path};
pub use probe::Probe;
pub use render::{conclude, first_failure, render};
pub use status::Status;

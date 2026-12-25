mod builder;
#[cfg(test)]
mod builder_env_test;
#[cfg(test)]
mod builder_quiet_test;
#[cfg(test)]
mod builder_stdin_test;
#[cfg(test)]
mod builder_test;
#[cfg(test)]
mod builder_wiring_test;
mod child_env;
mod env_base;
mod env_setting;
#[cfg(test)]
mod env_setting_test;
mod interaction;
mod interrupt_scope;
mod recorded_invocation;
mod screen;
mod stderr_capture;
mod stdin_content;
#[cfg(test)]
mod stdin_content_test;
mod stream_plan;
mod target;
#[cfg(test)]
mod target_test;
mod task_command;
mod uninherited_env;
#[cfg(test)]
mod uninherited_env_test;
mod wiring;

pub use builder::Program;
pub use env_setting::EnvSetting;
pub(crate) use interrupt_scope::InterruptScope;
pub(crate) use target::{argument_list, executable};
pub use uninherited_env::UninheritedEnv;
pub(crate) use uninherited_env::uninherited_name_list;
pub(crate) use wiring::Wiring;

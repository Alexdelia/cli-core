mod bash;
#[cfg(test)]
mod bash_test;
mod run_candidate;
#[cfg(test)]
mod run_candidate_test;
mod shell_command;
#[cfg(test)]
mod shell_command_test;
mod shell_kind;

pub use bash::render_bash;
pub use run_candidate::{run_candidate, run_or_process_candidate};
pub use shell_command::{ShellCommand, shell_command};
pub use shell_kind::ShellKind;

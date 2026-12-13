mod bare_run;
#[cfg(test)]
mod bare_run_test;
mod bare_stdout;
#[cfg(test)]
mod bare_stdout_test;
mod command;
#[cfg(test)]
mod command_test;
mod exec_target;
#[cfg(test)]
mod exec_target_test;
mod label_from_program;
#[cfg(test)]
mod label_from_program_test;
mod passed_output;
#[cfg(test)]
mod passed_output_test;
mod refusal;
#[cfg(test)]
mod refusal_test;
#[cfg(test)]
mod test_support;

pub use bare_run::{BareEnd, bare_end, bare_run};
pub use bare_stdout::bare_stdout;
pub use command::exec;
pub use exec_target::ExecTarget;
pub use passed_output::passed_output;
pub use refusal::{failed_run, spawn_refused};

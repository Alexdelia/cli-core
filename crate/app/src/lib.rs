mod agent;
#[cfg(test)]
mod agent_test;
mod app_id;
#[cfg(test)]
mod app_id_test;
mod augment;
#[cfg(test)]
mod augment_test;
mod command;
#[cfg(test)]
mod command_test;
mod context;
#[cfg(test)]
mod context_test;
mod environment;
#[cfg(test)]
mod environment_test;
mod exit;
#[cfg(test)]
mod exit_test;
mod fail;
#[cfg(test)]
mod fail_test;
mod fail_without_cwd;
#[cfg(test)]
mod fail_without_cwd_test;
mod leading_output_flag;
#[cfg(test)]
mod leading_output_flag_test;
mod main_entry;
#[cfg(test)]
mod main_entry_test;
mod opened_run;
mod output_arg;
#[cfg(test)]
mod output_arg_test;
mod parse_error;
#[cfg(test)]
mod parse_error_test;
mod refusal;
#[cfg(test)]
mod refusal_test;
#[cfg(test)]
mod report_closed_pipe_test;
#[cfg(test)]
mod report_quiet_test;
#[cfg(feature = "report")]
mod report_session_run;
#[cfg(test)]
mod report_session_run_test;
mod run;
#[cfg(test)]
mod run_bare_test;
mod run_setting;
#[cfg(test)]
mod run_setting_test;
#[cfg(test)]
mod run_test;
mod session_launcher;
#[cfg(test)]
mod session_launcher_test;
mod session_run;
#[cfg(test)]
mod session_run_exit_test;
#[cfg(test)]
mod session_run_log_test;
#[cfg(test)]
mod session_run_setting_test;
#[cfg(any(test, feature = "test-util"))]
pub mod test_support;
mod tmpdir;
#[cfg(test)]
mod tmpdir_test;

pub use app_id::AppId;
pub use augment::{Augment, unaugmented};
pub use command::command;
pub use context::Context;
pub use environment::Environment;
pub use exit::Exit;
pub use fail::{fail, fail_with_help};
pub use fail_without_cwd::fail_without_cwd;
pub use main_entry::main;
pub use opened_run::OpenedRun;
pub use output_arg::OutputArg;
pub use refusal::Refusal;
#[cfg(feature = "report")]
pub use report_session_run::{opened_report_session_run, report_session_run};
pub use run::run;
pub use run_setting::{DefaultRunSetting, RunSetting, RunSettingSource};
pub use session_launcher::{session_launcher, session_launcher_after};
pub use session_run::{not_listening, not_started, opened_session_run, session_run};

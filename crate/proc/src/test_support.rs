#[cfg(test)]
pub(crate) mod argv_program;
#[cfg(test)]
pub(crate) mod awaited_screen;
#[cfg(test)]
pub(crate) mod block_on;
#[cfg(test)]
pub(crate) mod cancel_script;
#[cfg(test)]
pub(crate) mod cancelled;
pub(crate) mod child_chunk;
pub(crate) mod child_record;
#[cfg(test)]
pub(crate) mod closed;
pub mod debug_record;
#[cfg(test)]
pub(crate) mod env_fate;
#[cfg(test)]
pub(crate) mod event_file;
#[cfg(test)]
pub(crate) mod event_kind;
#[cfg(test)]
pub(crate) mod fake_process_table;
#[cfg(test)]
pub(crate) mod flag;
#[cfg(test)]
pub(crate) mod gate;
#[cfg(test)]
pub(crate) mod gate_opening_interrupt;
#[cfg(test)]
pub(crate) mod gate_opening_stream;
#[cfg(test)]
pub(crate) mod gate_waiting_interrupt;
#[cfg(test)]
pub(crate) mod gate_waiting_stream;
pub mod interrupt_only_source;
#[cfg(test)]
mod interrupt_only_source_test;
#[cfg(test)]
pub(crate) mod journal_feed;
#[cfg(test)]
pub(crate) mod keyboard_session;
#[cfg(test)]
pub(crate) mod leader_log;
#[cfg(test)]
pub(crate) mod live_session;
pub mod live_terminal;
#[cfg(test)]
mod live_terminal_test;
#[cfg(test)]
pub(crate) mod marking;
#[cfg(test)]
pub(crate) mod millisecond;
#[cfg(test)]
pub(crate) mod pager_override;
#[cfg(test)]
pub(crate) mod panicking_writer;
#[cfg(test)]
pub(crate) mod passthrough_front;
#[cfg(test)]
pub(crate) mod paused_input;
#[cfg(test)]
pub(crate) mod paused_report;
#[cfg(test)]
pub(crate) mod paused_run;
#[cfg(test)]
pub(crate) mod paused_session;
#[cfg(test)]
pub(crate) mod plain_prose;
#[cfg(test)]
pub(crate) mod poll_once;
pub mod pty_refusing_runner;
#[cfg(test)]
mod pty_refusing_runner_test;
#[cfg(test)]
pub(crate) mod raw_keyboard;
pub mod refused_interrupt;
#[cfg(test)]
mod refused_interrupt_test;
#[cfg(test)]
pub(crate) mod refused_window_change;
#[cfg(test)]
mod refused_window_change_test;
#[cfg(test)]
pub(crate) mod release_script;
#[cfg(test)]
pub(crate) mod replay_record;
#[cfg(test)]
pub(crate) mod reserved;
#[cfg(test)]
pub(crate) mod run_input;
#[cfg(test)]
pub(crate) mod run_task_script;
pub(crate) mod running_child;
pub(crate) mod scripted_behavior;
pub mod scripted_child;
#[cfg(test)]
mod scripted_child_test;
pub(crate) mod scripted_group;
pub mod scripted_interrupt;
#[cfg(test)]
mod scripted_interrupt_test;
pub mod scripted_runner;
#[cfg(test)]
mod scripted_runner_test;
pub(crate) mod scripted_stream;
#[cfg(test)]
pub(crate) mod scripted_window_stream;
#[cfg(test)]
pub(crate) mod second;
#[cfg(test)]
pub(crate) mod session_script;
pub(crate) mod steady_window;
#[cfg(test)]
pub(crate) mod summary_outcome;
#[cfg(test)]
pub(crate) mod task_record;
pub mod terminal_program;
#[cfg(test)]
mod terminal_program_test;
#[cfg(test)]
pub(crate) mod test_guard;
#[cfg(test)]
pub(crate) mod trace_recorder;
#[cfg(test)]
pub(crate) mod until;
pub mod user_terminal;
#[cfg(test)]
mod user_terminal_test;
#[cfg(test)]
pub(crate) mod window_changing_source;
#[cfg(test)]
mod window_changing_source_test;

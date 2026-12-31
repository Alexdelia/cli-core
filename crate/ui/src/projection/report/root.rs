mod append;
#[cfg(test)]
mod append_detail_test;
#[cfg(test)]
mod append_shape_test;
#[cfg(test)]
mod append_test;
mod attachment;
mod block;
#[cfg(test)]
mod block_test;
mod detail;
mod detail_block;
mod detail_window;
#[cfg(test)]
mod detail_window_test;
mod diagnostic_budget;
#[cfg(test)]
mod diagnostic_budget_test;
mod dispatch;
#[cfg(test)]
mod dispatch_test;
mod heartbeat;
#[cfg(test)]
mod heartbeat_test;
mod live;
#[cfg(test)]
mod live_test;
mod live_window;
#[cfg(test)]
mod live_window_test;
mod notice;
mod notice_line;
mod progress;
mod progress_line;
mod row;
mod row_change;
mod row_finding;
mod silent;
#[cfg(test)]
mod silent_test;
mod state;
#[cfg(test)]
mod state_test;
#[cfg(test)]
mod summary_label_test;
mod trace;
mod tty;
#[cfg(test)]
mod tty_clear_test;
#[cfg(test)]
mod tty_progress_test;
#[cfg(test)]
mod tty_refresh_test;
#[cfg(test)]
mod tty_shown_test;
#[cfg(test)]
mod tty_test;
#[cfg(test)]
mod unknown_row_test;

#[cfg(test)]
pub(crate) use append::ReportAppend;
pub(crate) use dispatch::{replay_dispatch, report_dispatch, report_projection, report_run_log};
#[cfg(test)]
pub(crate) use tty::ReportTty;

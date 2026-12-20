mod append;
#[cfg(test)]
mod append_detail_test;
#[cfg(test)]
mod append_test;
mod block;
#[cfg(test)]
mod block_test;
mod detail;
mod detail_block;
mod detail_window;
#[cfg(test)]
mod detail_window_test;
mod dispatch;
mod live;
#[cfg(test)]
mod live_test;
mod notice;
mod progress;
mod progress_line;
mod row;
mod state;
#[cfg(test)]
mod state_test;
mod tty;
#[cfg(test)]
mod tty_progress_test;
#[cfg(test)]
mod tty_test;

#[cfg(test)]
pub(crate) use append::ReportAppend;
pub(crate) use dispatch::{report_dispatch, report_projection, report_run_log};
#[cfg(test)]
pub(crate) use tty::ReportTty;

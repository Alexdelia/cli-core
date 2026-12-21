mod fit_line;
#[cfg(test)]
mod fit_line_test;
mod live_region;
#[cfg(test)]
mod live_region_test;
mod terminal_view;
#[cfg(test)]
mod terminal_view_byte_stream_test;
#[cfg(test)]
mod terminal_view_fit_test;
#[cfg(test)]
mod terminal_view_live_region_test;
#[cfg(test)]
mod terminal_view_tick_test;
mod truncate;
#[cfg(test)]
mod truncate_test;
mod window;
#[cfg(test)]
mod window_test;

pub(crate) use fit_line::fit_line;
pub use terminal_view::Tty;

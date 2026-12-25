mod ask;
mod backward_read;
#[cfg(test)]
mod backward_read_test;
mod cell_width;
mod console;
mod core_theme;
mod event;
mod event_log;
mod fragment;
mod fragment_flag;
#[cfg(test)]
mod fragment_test;
mod glyph;
#[cfg(test)]
mod glyph_test;
mod hue;
#[cfg(test)]
mod hue_test;
mod joint;
pub mod layout;
mod leaf;
mod level;
mod live_board;
#[cfg(test)]
mod live_board_test;
#[doc(hidden)]
pub mod macro_support;
#[cfg(test)]
mod macro_support_test;
mod mark;
#[cfg(test)]
mod mark_test;
mod meaning;
#[cfg(test)]
mod meaning_test;
mod piece;
mod projection;
mod prose;
mod prose_part;
#[cfg(test)]
mod prose_test;
mod render;
mod render_run_list;
#[cfg(test)]
mod render_run_list_test;
#[cfg(test)]
mod render_test;
#[cfg(feature = "report")]
mod report;
pub mod resource;
pub mod run_dir;
mod run_file_name;
mod serializer;
mod sgr;
mod shown_color;
#[cfg(test)]
mod shown_color_test;
mod shown_group;
mod shown_look;
mod shown_span;
mod shown_text;
#[cfg(test)]
mod shown_text_test;
mod span;
mod style_key;
#[cfg(test)]
mod style_key_test;
mod styled_line;
#[cfg(test)]
mod styled_line_test;
mod terminal_escape;
#[cfg(test)]
mod terminal_escape_test;
#[cfg(any(test, feature = "test-util"))]
pub mod test_support;
mod theme;
mod theme_entry;
#[cfg(test)]
mod theme_entry_test;
#[cfg(test)]
mod theme_test;
mod throttle;
#[cfg(test)]
mod throttle_test;
mod tone;
mod transform;
#[cfg(test)]
mod tty_screen_partial_test;
#[cfg(test)]
mod tty_screen_redraw_test;
#[cfg(test)]
mod tty_screen_window_test;
mod visible_char;
mod weight;
#[cfg(test)]
mod weight_test;

pub use ask::{AskError, Prompter, pick};
pub use console::{
	ColorEnv, LiveChoice, MachineOutput, Mode, OutputOption, Stdio, StreamColor, Terminal, UiEnv,
	color_enabled, mode, report_error, report_info, report_warning,
};
pub use core_theme::THEME;
#[cfg(feature = "report")]
pub use event::ReportRowId;
pub use event::{
	ChildExit, ChildLine, DecodeError, EnvOverride, Event, FollowEnd, Invocation, Notice, ReadyEnd,
	Record, RunHeader, RunScope, SCHEMA, SUPPORTED_SCHEMA_LIST, Stream, TaskId, TaskOutcome,
	TerminalSize, TransformId, decode, encode,
};
pub use event_log::{
	EventFile, EventFileError, EventLog, EventTail, LogError, RenderError, ResizeListener,
	RunHeaderInput, TaskEnd, TaskStart, follow_list_until_ready, follow_quietly_until_ready,
	follow_replay, follow_report, follow_task, follow_until_ready, record_appended, recorded_size,
	render_report, render_run,
};
#[cfg(feature = "report")]
pub use event_log::{follow_report_with, render_report_with, render_run_with};
pub use fragment::Fragment;
pub use fragment_flag::FragmentFlag;
pub use glyph::GlyphMode;
pub use hue::Hue;
pub use joint::Joint;
pub use leaf::Leaf;
pub use level::Level;
pub use live_board::LiveBoard;
pub use mark::Mark;
pub use meaning::Meaning;
pub use piece::Piece;
pub use projection::{
	Append, Frame, Projection, Projector, Report, RunState, Sink, TaskGroup, TaskLog, TaskState,
	Tty,
};
pub use prose::Prose;
pub use render_run_list::render_run_list;
#[cfg(feature = "report")]
pub use report::{
	DEFAULT_DETAIL_BLOCK_LIMIT, DEFAULT_DETAIL_LINE_LIMIT, DEFAULT_DIAGNOSTIC_LIMIT,
	DiagnosticSelection, DiagnosticWindow, ReportConfig, ReportDetailBlock, ReportDiagnostic,
	ReportDocument, ReportEntry, ReportHeartbeat, ReportOutcome, ReportProgress, ReportProgressRow,
	ReportRate, ReportShown, ReportStream, ReportTally, WindowedList,
};
pub use resource::{Label, LabelError};
pub use run_file_name::EVENT_FILE_NAME;
pub use serializer::{Ansi, Markup, Plain, Serializer};
pub use shown_color::ShownColor;
pub use shown_text::ShownText;
pub use span::Span;
pub use style_key::StyleKey;
pub use styled_line::StyledLine;
pub use theme::Theme;
pub use theme_entry::ThemeEntry;
pub use tone::Tone;
pub use weight::Weight;

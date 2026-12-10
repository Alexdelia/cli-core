pub const REPLAY_ABOUT: &str = "show a past run again";
pub const REPORT_ABOUT: &str = "show the final state of a run, waiting for one still in progress";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
	Replay,
	Report,
}

use super::event_file::write_event_file;
use crate::console::{Mode, StreamColor};
use crate::event::{Event, encode};
use crate::event_log::render_run;
use crate::fragment::Fragment;
use crate::test_support::captured::captured;
use crate::test_support::demo_leaf::{DemoLeaf, DemoState};
use crate::test_support::preset_mode::{MARKUP, PLAIN};
use crate::test_support::script;

const COLORED: Mode = Mode {
	color: StreamColor {
		stderr: true,
		stdout: true,
	},
	..PLAIN
};

#[test]
fn replay_with_unknown_style_key_renders_plain() {
	let tmp = tempfile::tempdir().unwrap();
	let app_info = script::at(
		None,
		Event::Info(vec![
			Fragment::of(&DemoLeaf::new("api")),
			Fragment::of(&DemoState::Ok),
		]),
	);
	write_event_file(
		tmp.path(),
		&[encode(&script::run_started(None)), encode(&app_info)],
	);
	let shown = [PLAIN, MARKUP, COLORED].map(|mode| {
		let mut replay = captured(None);
		render_run(tmp.path(), &mut replay.stdio, mode, false, &|| false).unwrap();
		replay.out.text().unwrap()
	});
	assert_eq!(
		shown,
		[
			"info: api ok\n",
			"{keyword}info{/}: {demo}api{/} {demo_state}ok{/}\n",
			"\x1b[34m\x1b[1minfo\x1b[0m: api ok\n",
		]
	);
}

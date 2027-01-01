use std::fs;

use crate::scratch::{Scratch, text};

const LIVE_RUN: &str = r#"
demo=$1
scratch=$2
events=$3
gate="$scratch/gate"
writer_pid=
report_pid=
cleanup() {
	touch "$gate"
	if [ -n "$report_pid" ]; then
		kill -KILL "$report_pid" 2>/dev/null
	fi
	if [ -n "$writer_pid" ]; then
		wait "$writer_pid"
	fi
}
trap cleanup EXIT
wait_for() {
	for _ in $(seq 300); do
		"$@" && return 0
		sleep 0.01
	done
	return 1
}
catches_sigint() {
	caught=$(awk '/^SigCgt:/ { print $2 }' "/proc/$1/status" 2>/dev/null)
	[ -n "$caught" ] && (( 0x$caught & 2 ))
}
"$demo" exec -- bash -c "echo first; while [ ! -e '$gate' ] && ((SECONDS < 30)); do sleep 0.01; done; echo second" >/dev/null 2>&1 &
writer_pid=$!
wait_for grep -qs '"line":"first"' "$events" || exit 90
"$demo" report exec >"$scratch/followed.out" 2>"$scratch/followed.err" &
report_pid=$!
wait_for catches_sigint "$report_pid" || exit 91
"#;

const FOLLOWED_TO_THE_END: &str = r#"
kill -0 "$report_pid" || exit 92
touch "$gate"
wait "$writer_pid"
echo "writer=$?"
writer_pid=
wait "$report_pid"
echo "report=$?"
report_pid=
"$demo" report exec >"$scratch/finished.out" 2>&1
"#;

const INTERRUPTED: &str = r#"
kill -INT "$report_pid"
wait "$report_pid"
echo "report=$?"
report_pid=
"#;

fn scenario(scratch: &Scratch, step: &str) -> String {
	let assert = scratch
		.bash(&format!("{LIVE_RUN}{step}"))
		.arg(scratch.path())
		.arg(scratch.latest_event_file())
		.assert()
		.success();
	text(&assert.get_output().stdout)
}

fn scratch_file(scratch: &Scratch, name: &str) -> String {
	fs::read_to_string(scratch.path().join(name)).unwrap()
}

#[test]
fn report_of_a_live_run_waits_for_its_end() {
	let scratch = Scratch::new();
	assert_eq!(
		scenario(&scratch, FOLLOWED_TO_THE_END),
		"writer=0\nreport=0\n"
	);
	let followed = scratch_file(&scratch, "followed.out");
	assert_eq!(followed, scratch_file(&scratch, "finished.out"));
	let ok_line_count = followed
		.lines()
		.filter(|line| line.starts_with("OK bash -c "))
		.count();
	assert_eq!(ok_line_count, 1, "{followed}");
	assert_eq!(scratch_file(&scratch, "followed.err"), "");
}

#[test]
fn interrupted_report_exits_130_quietly() {
	let scratch = Scratch::new();
	assert_eq!(scenario(&scratch, INTERRUPTED), "report=130\n");
	assert_eq!(scratch_file(&scratch, "followed.out"), "");
	assert_eq!(scratch_file(&scratch, "followed.err"), "");
}

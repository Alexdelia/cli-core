use crate::event_check::is_summary;
use crate::scratch::{Scratch, text};

const SIGINT_SCENARIO: &str = r#"
demo=$1
events=$2
child_pid=
demo_pid=
cleanup() {
	if [ -n "$child_pid" ]; then
		kill -KILL -- "-$child_pid" 2>/dev/null
	fi
	if [ -n "$demo_pid" ]; then
		kill -KILL "$demo_pid" 2>/dev/null
	fi
}
trap cleanup EXIT
wait_for() {
	for _ in $(seq 100); do
		grep -qs -- "$1" "$events" && return 0
		sleep 0.01
	done
	return 1
}
"$demo" exec -- bash -c "trap '' INT; echo ready; sleep 100" >/dev/null 2>&1 &
demo_pid=$!
wait_for '"line":"ready"' || exit 90
child_pid=$(grep -o 'pid=[0-9]*' "$events" | head -n 1 | cut -d= -f2)
[ -n "$child_pid" ] || exit 92
kill -INT "$demo_pid"
wait_for 'signal sent' || exit 91
kill -INT "$demo_pid"
wait "$demo_pid"
echo "exit=$?"
demo_pid=
for _ in $(seq 100); do
	if ! kill -0 -- "-$child_pid" 2>/dev/null; then
		echo gone
		exit 0
	fi
	sleep 0.01
done
"#;

#[test]
fn exec_sigint_to_demo_exits_130_and_stops_child() {
	let scratch = Scratch::new();
	let assert = scratch
		.bash(SIGINT_SCENARIO)
		.arg(scratch.latest_event_file())
		.assert()
		.success();
	assert_eq!(text(&assert.get_output().stdout), "exit=130\ngone\n");
	assert!(scratch.event_list().last().is_some_and(is_summary));
}

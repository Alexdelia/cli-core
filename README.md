# cli-core

shared CLI foundation

## Session launcher

a child program runs in its own session, so that a stop reaches all of its processes

- an app that registers its launcher starts the child through its own executable: no `setsid` needed
- the launcher runs first in `main`, before any thread, output or argument parser:

```rust
const LAUNCHER: OwnLauncher = OwnLauncher::new(&["launch-child"]);

fn main() -> ExitCode {
	let argument_list: Vec<OsString> = args_os().collect();
	session_launcher(APP, &THEME, LAUNCHER, &argument_list).map_or_else(app, ExitCode::from)
}
```

- the words name a hidden command: no command of the app may start with them
- `session_launcher_after` runs a step in the child, after the new session and before the program
- a forced stop first holds every process of the child still, then kills them all, so that none acts on the death of another. An app that is itself killed by SIGKILL within these milliseconds leaves them held: `kill -CONT` or `kill -KILL` ends that
- an app that registers nothing needs the `setsid` of util-linux on its `PATH`. Without it (or with another `setsid`, as the one of BusyBox):
  - a child on a terminal and a detached child are refused with a message
  - every other child runs in a process group: a stop reaches that group only, and the run warns once that processes may be left behind

## Run log

- a run whose log cannot be created or written (full disk, read-only folder) goes on without it, warns once and keeps its own exit code
- `Session::log_failed` tells the same for a file the app writes into `Session::run_dir`
- a failed task that lost its log names no file, and still tells how much of its output is shown: `build = 500/600`
- `notify` records its notification only in a log that has its end: a lost log is not warned about twice
- a run that lost its log cannot be replayed. When the folder could not be created, `Session::has_log` is false and `Session::run_dir` names a folder that never exists: do not show it, write or lock below it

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
- `session_launcher_after` takes a `LaunchStep`: it runs in the child, after the new session and before the program. A step that fails ends the child with its text
- `Program::tell_launcher` gives that step words of this 1 start (a folder, a number, any bytes). They stand between the words of the launcher and the program, are not part of the run log, and reach nobody when the app registered no launcher
- a program that cannot be started is told to the step first (`command_not_started`), then to the user
- a forced stop first holds every process of the child still, then kills them all, so that none acts on the death of another. An app that is itself killed by SIGKILL within these milliseconds leaves them held: `kill -CONT` or `kill -KILL` ends that
- an app that registers nothing needs the `setsid` of util-linux on its `PATH`. Without it (or with another `setsid`, as the one of BusyBox):
  - a child on a terminal and a detached child are refused with a message
  - every other child runs in a process group: a stop reaches that group only, and the run warns once that processes may be left behind

## End of a run

`Session::run_bounded` takes a `RunBound`, built with `..RunBound::default()`:

- `grace`: time between the first stop and SIGKILL, 5 s when absent. In a run that was stopped, over its limit or (with `ends_leftover` or a quiet capture) cancelled, the processes outside the group of the command get SIGTERM with it and the same time. Those of `session_list` get it when the command has ended
- `ends_leftover`: what the command left running when it ended by itself is ended too: it has 100 ms to end by itself, as a `tee` that reads the last lines does. Then each group of its processes gets SIGTERM once, also one in another session, and SIGKILL when `grace` is over. What such a process starts while it tidies up has the rest of `grace`. The run ends as soon as all are gone. `BoundedRun::leftover_list` names each process that was still there after the 100 ms, with its id. A run that was stopped, cancelled or over its time before the command ended names none, its processes are ended all the same. Without `ends_leftover` a left process goes on, as it always did
- `session_list`: ids of further sessions that belong to the command, asked when the command has ended, more than once. A daemon that left the session and lost its parents is only found through it
- an app that is a subreaper (`PR_SET_CHILD_SUBREAPER`) or process 1 inherits the orphans of its commands. With `ends_leftover`, those of a command that ended are reaped by their id, in its session and in those of `session_list`. Any other orphan stays a zombie after its end until the app reaps it or ends: one that goes on because `ends_leftover` is off, or one in a session that nobody named. No other child is waited for
- all stops of a moment share 1 reading of `/proc`: an answer is never older than its question

## Report

- the last line counts what never got a verdict behind the rest, only above 0: `KO 9|1/10 CACHE 3 SKIP 11 WAIT 2 5s 340ms rustfmt`. A row ended with `ReportOutcome::Waiting` counts there, and a run with one has not passed
- `ReportConfig::clear_screen`: the first permanent line is written on an emptied screen, the text before stays until then. Only on a live terminal

## Commands of the core

- every command has a feature of its own, all are in `default`
- `run-view` is the crate `replay` and the command `report`, `replay` adds the command of that name: an app that leaves `replay` out names `run-view`

## Store

- `Store::ledger_state` tells if a ledger changed since: every new key changes it. `None` when it is absent or older than a day (loading it makes it young again). To keep the state of what a `Ledger` knows, ask for the state first, then `Ledger::refresh`
- `Ledger::refresh` reads the keys other runs added since, and tells if there was a new one. A replaced or shortened file is read whole
- `Store::change_record` reads, changes and replaces the newest entry of a record under 1 lock. The change may be called again, and must not ask the store for the same record
- `StoreSize::byte_count` counts blocks on the disk, not lengths

## Doctor and notification

- `Status::Known` is `OK` with a fact behind the name: `OK git 2.47.3 3ms`
- a missing `notify-send` is no warning, it stands in the debug lines of the run log. `can_notify` tells if it is there
- no notification below an agent. Known by their variables: Claude Code, Cursor, opencode, `AI_AGENT`, Codex ([`CODEX_THREAD_ID`](https://github.com/openai/codex/blob/main/codex-rs/protocol/src/shell_environment.rs), [`CODEX_CI`](https://github.com/openai/codex/blob/main/codex-rs/core/src/unified_exec/process_manager.rs)), Gemini CLI ([`GEMINI_CLI`](https://github.com/google-gemini/gemini-cli/blob/main/docs/tools/shell.md))

## Run log

- a run whose log cannot be created or written (full disk, read-only folder) goes on without it, warns once and keeps its own exit code
- `Session::log_failed` tells the same for a file the app writes into `Session::run_dir`
- a failed task that lost its log names no file, and still tells how much of its output is shown: `build = 500/600`
- `notify` records its notification only in a log that has its end: a lost log is not warned about twice
- a run that lost its log cannot be replayed. When the folder could not be created, `Session::has_log` is false and `Session::run_dir` names a folder that never exists: do not show it, write or lock below it

@~/p/doc/guide/cli/README.md

cli-core: shared Rust workspace of CLI foundation crates, each crate a `crate/<concept>` folder.

## Push gate

- command: `nix develop -c check`; the `pre-push` hook runs it on the pushed commit
- `check --fix` repairs format, `check --plan` tells why something runs, `check report --all` shows every finding
- gate paths: every tracked file except `*.md`

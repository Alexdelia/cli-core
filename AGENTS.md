@~/p/doc/guide/cli/README.md

cli-core: shared Rust workspace of CLI foundation crates, each crate a `crate/<concept>` folder.

## Push gate

- command: `nix develop -c prek run --hook-stage pre-push`, then `nix build .#checks.x86_64-linux.facade-feature`
- gate paths: every tracked file except `*.md`

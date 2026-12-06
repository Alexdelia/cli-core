{ pkgs }:
let
  inherit (pkgs) lib;
  wrap =
    {
      subcommand,
      package,
      flag,
      config,
    }:
    pkgs.writeShellApplication {
      name = "cargo-${subcommand}";
      runtimeEnv = {
        DX_WRAPPED_TOOL = lib.getExe' package "cargo-${subcommand}";
        DX_WRAPPED_SUBCOMMAND = subcommand;
        DX_WRAPPED_FLAG = flag;
        DX_WRAPPED_CONFIG = config;
      };
      text = builtins.readFile ./wrapper.bash;
    };
in
[
  (wrap {
    subcommand = "deny";
    package = pkgs.cargo-deny;
    flag = "--config";
    config = "rust/deny.toml";
  })
  (wrap {
    subcommand = "nextest";
    package = pkgs.cargo-nextest;
    flag = "--config-file";
    config = "rust/nextest.toml";
  })
]

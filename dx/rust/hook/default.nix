{
  pkgs,
  machete ? false,
}:
let
  inherit (pkgs) lib;
  coverageThreshold = import ../coverage-threshold.nix;
  command = import ../command.nix { inherit pkgs; };
  prePush = entry: {
    enable = true;
    inherit entry;
    pass_filenames = false;
    always_run = true;
    stages = [ "pre-push" ];
  };
in
{
  clippy-default-target = prePush command.clippyDefaultTarget;
  clippy-every-target = prePush command.clippyEveryTarget;
  llvm-cov = prePush "env NEXTEST_PROFILE=coverage cargo llvm-cov nextest --locked ${coverageThreshold} --show-missing-lines";
  cargo-deny = prePush "cargo deny check";
  cargo-outdated = prePush "cargo outdated --workspace --root-deps-only --exit-code 1";
}
// lib.optionalAttrs machete {
  cargo-machete = prePush (lib.getExe pkgs.cargo-machete);
}

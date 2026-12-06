{
  pkgs,
  craneLib,
  src,
  buildArgument ? { },
}:
let
  inherit (pkgs) lib;
  command = import ./command.nix { inherit pkgs; };
  clippySubset = lib.getExe (import ./clippy-subset { inherit pkgs; });
  workspaceLint = lib.getExe (import ./workspace-lint { inherit pkgs; });
  baseBuild = {
    inherit src;
    strictDeps = true;
    CARGO_PROFILE = "dev";
  }
  // buildArgument;
  cargoArtifacts = craneLib.buildDepsOnly baseBuild;
in
{
  clippy = craneLib.mkCargoDerivation (
    baseBuild
    // {
      inherit cargoArtifacts;
      pnameSuffix = "-clippy";
      doInstallCargoArtifacts = false;
      buildPhaseCargoCommand = ''
        ${command.clippyDefaultTarget}
        ${command.clippyEveryTarget}
      '';
    }
  );
  clippy-subset = pkgs.runCommand "clippy-subset" { } ''
    ${clippySubset} ${src}
    touch $out
  '';
  coverage = craneLib.cargoLlvmCov (
    baseBuild
    // {
      inherit cargoArtifacts;
      CARGO_PROFILE = "";
      NEXTEST_PROFILE = "coverage";
      cargoLlvmCovCommand = "nextest";
      cargoLlvmCovExtraArgs = "--config-file ${./nextest.toml} --lcov --output-path $out";
      postBuild = "cargo llvm-cov report ${import ./coverage-threshold.nix} --show-missing-lines";
      nativeBuildInputs = (buildArgument.nativeBuildInputs or [ ]) ++ [ pkgs.cargo-nextest ];
    }
  );
  deny = craneLib.cargoDeny (
    baseBuild
    // {
      cargoDenyChecks = "bans licenses sources";
      cargoDenyExtraArgs = "--config ${./deny.toml}";
    }
  );
  workspace-lint = pkgs.runCommand "workspace-lint" { inherit src; } ''
    ${workspaceLint} "$src"
    touch $out
  '';
}

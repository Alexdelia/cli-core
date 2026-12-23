{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

    git-hooks = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    crane.url = "github:ipetkov/crane";

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      nixpkgs,
      git-hooks,
      treefmt-nix,
      crane,
      rust-overlay,
      ...
    }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      rustBin = rust-overlay.lib.mkRustBin { } pkgs;
      toolchain = rustBin.fromRustupToolchainFile ./dx/rust/rust-toolchain.toml;
      craneLib = (crane.mkLib pkgs).overrideToolchain (_: toolchain);
      isSnapshot = path: _type: builtins.match ".*/crate/.*\\.snap" path != null;
      isBashSnippet = path: _type: builtins.match ".*/crate/.*\\.bash" path != null;
      testProgramList = [
        pkgs.bash
        pkgs.bash-completion
        pkgs.complete-alias
        pkgs.coreutils
        pkgs.gawk
        pkgs.gnugrep
        pkgs.procps
        pkgs.util-linux
      ];
      testProgramEnv = {
        DEMO_BASH_COMPLETION = "${pkgs.bash-completion}/share/bash-completion/bash_completion";
        DEMO_COMPLETE_ALIAS = "${pkgs.complete-alias}/bin/complete_alias";
      };
      checkArgument = testProgramEnv // {
        nativeBuildInputs = testProgramList;
      };
      checkSource = pkgs.lib.cleanSourceWith {
        src = ./.;
        filter =
          path: type:
          (craneLib.filterCargoSources path type) || (isSnapshot path type) || (isBashSnippet path type);
        name = "source";
      };
      rustCheck = import ./dx/rust/check.nix {
        inherit pkgs craneLib;
        buildArgument = checkArgument;
        src = checkSource;
      };
      facadeBuild = {
        src = checkSource;
        strictDeps = true;
        CARGO_PROFILE = "dev";
      }
      // checkArgument;
      facadeFeatureCheck = craneLib.mkCargoDerivation (
        facadeBuild
        // {
          cargoArtifacts = craneLib.buildDepsOnly facadeBuild;
          pnameSuffix = "-facade-feature";
          doInstallCargoArtifacts = false;
          buildPhaseCargoCommand = ''
            for feature in exec config doctor shell replay lockfile notification once pipeline; do
              cargo clippy --locked -p cli-core --lib --no-default-features --features "$feature" -- --deny warnings
            done
          '';
        }
      );
      format = treefmt-nix.lib.evalModule pkgs {
        imports = [ ./dx/format/treefmt.nix ];
        programs.rustfmt.package = toolchain;
      };
      formatCheck = format.config.build.check;
      treefmt = format.config.build.wrapper;
      hook = import ./dx/hook {
        inherit git-hooks pkgs treefmt;
        src = ./.;
        extraHook = import ./dx/rust/hook { inherit pkgs; };
      };
      devShell = import ./dx/nix/shell.nix {
        inherit pkgs hook;
        env = testProgramEnv;
        packageList = [
          toolchain
          pkgs.cargo-llvm-cov
          pkgs.cargo-outdated
        ]
        ++ testProgramList
        ++ import ./dx/rust/wrapper { inherit pkgs; };
      };
    in
    {
      formatter.${system} = treefmt;

      devShells.${system}.default = devShell;

      checks.${system} = {
        pre-commit = hook;
        inherit (rustCheck)
          clippy
          clippy-subset
          coverage
          deny
          workspace-lint
          ;
        facade-feature = facadeFeatureCheck;
        treefmt = formatCheck ./.;
      };
    };
}

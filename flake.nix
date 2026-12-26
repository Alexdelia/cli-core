{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

    crane.url = "github:ipetkov/crane";

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    check = {
      url = "github:Alexdelia/check/v0.1.0";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        crane.follows = "crane";
        rust-overlay.follows = "rust-overlay";
      };
    };
  };

  outputs =
    {
      nixpkgs,
      crane,
      rust-overlay,
      check,
      ...
    }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      rustBin = rust-overlay.lib.mkRustBin { } pkgs;
      toolchain = rustBin.fromRustupToolchainFile ./dx/rust/rust-toolchain.toml;
      craneLib = (crane.mkLib pkgs).overrideToolchain (_: toolchain);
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
      devShell = pkgs.mkShell {
        env = {
          DEMO_BASH_COMPLETION = "${pkgs.bash-completion}/share/bash-completion/bash_completion";
          DEMO_COMPLETE_ALIAS = "${pkgs.complete-alias}/bin/complete_alias";
        };
        packages = [
          toolchain
          check.packages.${system}.default
          (import ./dx/rust/clippy-subset { inherit pkgs; })
          (import ./dx/rust/workspace-lint { inherit pkgs; })
        ]
        ++ testProgramList
        ++ check.lib.package {
          inherit pkgs;
          file = ./check.toml;
        };
        shellHook = "check hook install";
      };
    in
    {
      formatter.${system} = pkgs.nixfmt-tree;

      devShells.${system}.default = devShell;

      checks.${system}.default = check.lib.check {
        shell = devShell;
        src = ./.;
        vendor = craneLib.vendorCargoDeps { src = ./.; };
      };
    };
}

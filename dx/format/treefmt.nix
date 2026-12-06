{ lib, pkgs, ... }:
{
  projectRootFile = "flake.nix";

  programs = {
    nixfmt.enable = true;

    ruff-format.enable = true;

    rustfmt.enable = true;

    shfmt = {
      enable = true;
      indent_size = 0;
    };

    yamlfmt.enable = true;

    yamllint.enable = true;
  };

  settings = {
    excludes = [ "*.md" ];

    formatter = {
      yamlfmt.options = [ "-conf=${./yamlfmt.yaml}" ];

      yamllint = {
        options = [
          "--strict"
          "--config-file=${./yamllint.yaml}"
        ];
        priority = 1;
      };

      biome = {
        command = lib.getExe pkgs.biome;
        options = [
          "format"
          "--write"
          "--no-errors-on-unmatched"
        ];
        includes = [
          "*.ts"
          "*.tsx"
          "*.json"
          "*.jsonc"
        ];
      };

      tombi = {
        command = lib.getExe pkgs.tombi;
        options = [
          "format"
          "--offline"
        ];
        includes = [ "*.toml" ];
      };

      tombi-lint = {
        command = lib.getExe pkgs.tombi;
        options = [
          "lint"
          "--offline"
        ];
        includes = [ "*.toml" ];
        priority = 1;
      };
    };
  };
}

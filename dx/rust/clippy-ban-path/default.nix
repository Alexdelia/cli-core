{ pkgs }:
pkgs.writeShellApplication {
  name = "clippy-ban-path";
  runtimeInputs = [
    pkgs.gawk
    pkgs.uutils-coreutils-noprefix
  ];
  text = builtins.readFile ./clippy-ban-path.bash;
}

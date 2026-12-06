{ pkgs }:
pkgs.writeShellApplication {
  name = "clippy-subset";
  runtimeInputs = [
    pkgs.diffutils
    pkgs.yq-go
  ];
  text = builtins.readFile ./clippy-subset.bash;
}

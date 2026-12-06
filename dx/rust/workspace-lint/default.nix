{ pkgs }:
pkgs.writeShellApplication {
  name = "workspace-lint";
  runtimeInputs = [
    pkgs.findutils
    pkgs.yq-go
  ];
  text = builtins.readFile ./workspace-lint.bash;
}

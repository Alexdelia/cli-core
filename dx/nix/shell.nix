{
  pkgs,
  hook,
  packageList ? [ ],
  env ? { },
  shellHook ? "",
}:
pkgs.mkShell {
  inherit env;
  packages = packageList ++ hook.enabledPackages;
  shellHook = ''
    ${hook.shellHook}
    export DX_DIR="$(${pkgs.lib.getExe pkgs.git} rev-parse --show-toplevel)/dx"
    export YAMLLINT_CONFIG_FILE="$DX_DIR/format/yamllint.yaml"
    ${shellHook}
  '';
}

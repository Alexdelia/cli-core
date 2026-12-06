{ pkgs }:
let
  clippyBanPath = pkgs.lib.getExe (import ./clippy-ban-path { inherit pkgs; });
  clippy = "${clippyBanPath} cargo clippy --locked";
in
{
  clippyDefaultTarget = "${clippy} -- --deny warnings";
  clippyEveryTarget = "${clippy} --all-targets -- --deny warnings";
}

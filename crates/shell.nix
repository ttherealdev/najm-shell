# NOTE: on NixOS: nix-shell crates/shell.nix --run "cargo build --release --manifest-path crates/Cargo.toml"
{ pkgs ? import <nixpkgs> { } }:
pkgs.mkShell {
  nativeBuildInputs = [ pkgs.pkg-config ];
  buildInputs = with pkgs; [ wayland libxkbcommon libGL libpulseaudio linux-pam ];
  # NOTE: opened only when a video is the wallpaper; elsewhere it is found by its name
  NAJM_LIBMPV = "${pkgs.lib.getLib pkgs.mpv-unwrapped}/lib/libmpv.so.2";
}

{
  description = "Rust";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = {flake-utils, nixpkgs, ... }:
    flake-utils.lib.eachDefaultSystem (system: let
      pkgs = nixpkgs.legacyPackages.${system};
    in {
      devShells.default = pkgs.mkShell {
        buildInputs = with pkgs; [
          rustc
          clippy
          cargo
          rust-analyzer
          rustfmt
        ];

        env = {
          CARGO_HOME = "$PWD/.nix-shell/cargo";
          RUSTUP_HOME = "$PWD/.nix-shell/rustup";
        };      

        shellHook = ''
          mkdir -p .nix-shell/{cargo,rustup}
          echo "Development shell initialized"
        '';
      };
    });
}

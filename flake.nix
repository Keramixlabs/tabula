{
  description = "tabula — chromeless Wayland note taker (dev shell: links against xkbcommon/wayland)";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in {
      devShells = forAllSystems (system:
        let pkgs = nixpkgs.legacyPackages.${system}; in {
          default = pkgs.mkShell {
            # Rune links against these; NixOS has no global library path,
            # so build and test via `nix develop -c <command>`.
            packages = with pkgs; [
              libxkbcommon
              wayland
            ];
          };
        });
    };
}

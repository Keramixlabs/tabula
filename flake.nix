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
            # winit dlopens libwayland-client at runtime, and wgpu needs the
            # Vulkan/EGL loader frontends; this host is NixOS+NVIDIA, so the
            # actual drivers live in /run/opengl-driver (system, not nixpkgs).
            shellHook = ''
              export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath [ pkgs.libxkbcommon pkgs.wayland pkgs.libglvnd pkgs.vulkan-loader ]}:/run/opengl-driver/lib:$LD_LIBRARY_PATH"
              export XDG_DATA_DIRS="/run/opengl-driver/share:$XDG_DATA_DIRS"
            '';
          };
        });
    };
}

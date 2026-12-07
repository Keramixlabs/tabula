{
  description = "tabula — chromeless Wayland note taker built on GPUI";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in {
      packages = forAllSystems (system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          runtimeLibs = pkgs.lib.makeLibraryPath [
            pkgs.libxkbcommon
            pkgs.wayland
            pkgs.fontconfig
            pkgs.libglvnd
            pkgs.vulkan-loader
          ];
        in {
          default = pkgs.rustPlatform.buildRustPackage {
            pname = "tabula";
            version = "0.1.0";
            src = ./.;
            cargoLock.lockFile = ./Cargo.lock;
            cargoBuildFlags = [ "-p" "tabula" ];
            doCheck = false;
            RUST_FONTCONFIG_DLOPEN = "1";

            nativeBuildInputs = [ pkgs.makeWrapper ];
            buildInputs = with pkgs; [ libxkbcommon wayland fontconfig ];

            postInstall = ''
              wrapProgram $out/bin/tabula \
                --prefix LD_LIBRARY_PATH : "${runtimeLibs}:/run/opengl-driver/lib"
              install -Dm644 /dev/stdin $out/share/applications/tabula.desktop <<'EOF'
[Desktop Entry]
Name=Tabula
Comment=Chromeless, keyboard-first Wayland note taker
Exec=tabula %f
Terminal=false
Type=Application
Categories=Utility;TextEditor;
StartupWMClass=tabula
EOF
            '';
          };
        });

      devShells = forAllSystems (system:
        let pkgs = nixpkgs.legacyPackages.${system}; in {
          default = pkgs.mkShell {
            # GPUI links against libxkbcommon/wayland; fontconfig is dlopened by zed-font-kit.
            packages = with pkgs; [
              libxkbcommon
              wayland
              fontconfig
              wtype
              wlrctl
              grim
              wl-clipboard
              ydotool
            ];
            # GPUI's Wayland backend and blade/Vulkan loader need runtime libraries;
            # NixOS+NVIDIA drivers live in /run/opengl-driver.
            shellHook = ''
              export PATH="$PWD/.scratch/tools/bin:$PWD/.scratch/tools/node_modules/.bin:$PATH"
              export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath [ pkgs.libxkbcommon pkgs.wayland pkgs.fontconfig pkgs.libglvnd pkgs.vulkan-loader ]}:/run/opengl-driver/lib:$LD_LIBRARY_PATH"
              export XDG_DATA_DIRS="/run/opengl-driver/share:$XDG_DATA_DIRS"
              # gpui's fontconfig backend (zed-font-kit → yeslogic-fontconfig-sys)
              # builds as pure dlopen, like Zed's own build: no pkg-config,
              # no headers needed at build time.
              export RUST_FONTCONFIG_DLOPEN=1
            '';
          };
        });
    };
}

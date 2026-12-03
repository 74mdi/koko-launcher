{
  description = "Koko Launcher, a fast minimal Minecraft launcher inspired by Prism Launcher";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAll = f: nixpkgs.lib.genAttrs systems (s: f nixpkgs.legacyPackages.${s});
    in {
      packages = forAll (pkgs: {
        default = pkgs.rustPlatform.buildRustPackage {
          pname = "koko-launcher";
          version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;
          src = self;
          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [ "-p" "koko-client" "-p" "koko-cli" ];
          doCheck = false;
          nativeBuildInputs = [ pkgs.pkg-config pkgs.makeWrapper ];
          buildInputs = [ pkgs.libxkbcommon ];
          # The window loads Wayland, X11 and Vulkan libraries at run time.
          postFixup = ''
            wrapProgram $out/bin/koko-launcher --prefix LD_LIBRARY_PATH : ${pkgs.lib.makeLibraryPath [
              pkgs.wayland pkgs.libxkbcommon pkgs.xorg.libX11 pkgs.xorg.libXcursor
              pkgs.xorg.libXi pkgs.xorg.libXrandr pkgs.vulkan-loader pkgs.libGL
            ]}
          '';
          meta = {
            description = "Fast, minimal Minecraft launcher";
            homepage = "https://7amdi.is-a.dev/koko-launcher/";
            license = pkgs.lib.licenses.mit;
            mainProgram = "koko-launcher";
          };
        };
      });
    };
}

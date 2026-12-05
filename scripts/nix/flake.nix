{
  description = "Screenshaver — a shader-based screensaver for Linux";

  inputs = {
    # The exact nixpkgs revision is recorded in flake.lock.
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = { self, nixpkgs }:
    let
      supportedSystems = [
        "x86_64-linux"
        "aarch64-linux"
      ];

      forAllSystems = nixpkgs.lib.genAttrs supportedSystems;

      mkScreenshaver = pkgs:
        pkgs.callPackage ./default.nix { pam = pkgs.linux-pam; };
    in
    {
      packages = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          screenshaver = mkScreenshaver pkgs;
        in
        {
          inherit screenshaver;
          default = screenshaver;
        }
      );

      apps = forAllSystems (
        system:
        let
          package = self.packages.${system}.screenshaver;
          app = {
            type = "app";
            program = "${package}/bin/screenshaver";
          };
        in
        {
          screenshaver = app;
          default = app;
        }
      );

      devShells = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          default = pkgs.mkShell {
            inputsFrom = [ self.packages.${system}.screenshaver ];

            packages = with pkgs; [
              cargo
              rustc
              rustfmt
              clippy
              pkg-config
              cmake

              # Required by clang-sys/bindgen when building the KDE renderer
              # secondary crate.
              llvmPackages.llvm
              llvmPackages.libclang

              # Required by pam-sys when building the KDE renderer
              # secondary crate. Provides PAM headers and libraries.
              linux-pam

              # Required when building the KDE renderer secondary crate.
              libpulseaudio

              # Required when building the kde-host CMake project.
              qt6.qtbase
              qt6.qtdeclarative
            ];

            LLVM_CONFIG_PATH = "${pkgs.llvmPackages.llvm}/bin/llvm-config";
            LIBCLANG_PATH = "${pkgs.llvmPackages.libclang.lib}/lib";

            BINDGEN_EXTRA_CLANG_ARGS = ''
              -I${pkgs.lib.getDev pkgs.linux-pam}/include
              -I${pkgs.lib.getDev pkgs.glibc}/include
            '';

            shellHook = ''
              echo "Screenshaver development environment"
              echo "  cargo build"
              echo "  cargo test"
              echo "  cargo clippy"
              echo "  cargo fmt"
            '';
          };
        }
      );

      # `nix flake check` builds the same package exposed by `nix build`.
      checks = forAllSystems (system: {
        package = self.packages.${system}.screenshaver;
      });

      # Makes the package available as pkgs.screenshaver to flakes that import
      # this overlay.
      overlays.default = final: _prev: {
        screenshaver = mkScreenshaver final;
      };

      formatter = forAllSystems (
        system: nixpkgs.legacyPackages.${system}.nixfmt-rfc-style
      );
    };
}

{
  description = "super-unzip development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        manifest = (pkgs.lib.importTOML ./Cargo.toml).package;
        release = builtins.fromJSON (builtins.readFile ./release.json);
        asset = release.assets.${system} or null;

        source = pkgs.rustPlatform.buildRustPackage {
          pname = manifest.name;
          version = manifest.version;
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          nativeBuildInputs = [ pkgs.pkg-config ];
          buildInputs = [ pkgs.zstd ];
          postInstall = ''
            ln -s $out/bin/super-unzip $out/bin/sunzip
          '';
        };

        prebuilt = pkgs.stdenv.mkDerivation {
          pname = manifest.name;
          version = release.version;
          src = pkgs.fetchurl {
            url = "https://github.com/Hashibutogarasu/super-unzip/releases/download/v${release.version}/super-unzip-v${release.version}-${asset.target}.tar.gz";
            hash = asset.hash;
          };
          nativeBuildInputs = pkgs.lib.optionals pkgs.stdenv.isLinux [ pkgs.autoPatchelfHook ];
          buildInputs = pkgs.lib.optionals pkgs.stdenv.isLinux [ pkgs.stdenv.cc.cc.lib ];
          installPhase = ''
            install -Dm755 super-unzip -t $out/bin
            ln -s super-unzip $out/bin/sunzip
          '';
          meta.mainProgram = "super-unzip";
        };
      in
      {
        packages = {
          inherit source;
          default = if asset == null then source else prebuilt;
        };

        apps.default = flake-utils.lib.mkApp { drv = self.packages.${system}.default; };

        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            rustc
            clippy
            rustfmt
            rust-analyzer
          ];

          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [ pkgs.stdenv.cc.cc.lib ];
        };
      }
    );
}

{
  description = "bme68x-rs — safe Python bindings for the Bosch BME680/BME688 Rust driver";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
    treefmt-nix.url = "github:numtide/treefmt-nix";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      flake-utils,
      treefmt-nix,
      ...
    }:
    let
      # Build the package for an arbitrary Python interpreter, e.g.
      # `bme68x-rs.lib.mkPackage pkgs.python312`.
      mkPackage =
        python:
        python.pkgs.callPackage ./nix/build.nix {
          inherit python;
        };

      # "pp: [ ... ]" form for injecting into an existing Python package set.
      pythonPackages = pp: [
        (pp.callPackage ./nix/build.nix {
          python = pp.python;
        })
      ];
    in
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs { inherit system overlays; };
        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [
            "rust-src"
            "rust-analyzer"
            "clippy"
            "rustfmt"
          ];
        };
        rustBuildToolchain = pkgs.rust-bin.stable.latest.default;
        python = pkgs.python314;
        bme68x-rs = python.pkgs.callPackage ./nix/build.nix { inherit python; };
        wheels = pkgs.callPackage ./nix/wheels.nix {
          inherit python;
          rustToolchain = rustBuildToolchain;
        };

        treefmtconfig = treefmt-nix.lib.evalModule pkgs {
          projectRootFile = "flake.nix";
          programs = {
            nixfmt.enable = true;
            rustfmt = {
              enable = true;
              edition = "2024";
            };
            taplo.enable = true;
            mdformat = {
              enable = true;
              plugins = ps: [
                ps.mdformat-gfm
              ];
              settings = {
                wrap = 88;
                end-of-line = "lf";
              };
            };
            ruff-format.enable = true;
            ruff-check.enable = true;
            shfmt.enable = true;
            shellcheck.enable = true;
            yamlfmt.enable = true;
          };
          settings = {
            formatter.shellcheck.excludes = [ ".envrc" ];
            formatter.ruff-check.excludes = [ "*.pyi" ];
            global.excludes = [
              ".direnv/**"
              ".git/**"
              "dist/**"
              "result/**"
              "target/**"
            ];
          };
        };
      in
      {
        packages = {
          inherit bme68x-rs wheels;
          default = bme68x-rs;
        };

        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            rustToolchain
            python
            maturin
            basedpyright
            nil
            nixd
            treefmtconfig.config.build.wrapper
          ];

          env.PYO3_PYTHON = "${python.interpreter}";

          shellHook = ''
            echo "bme68x-rs dev shell"
            echo "  cargo check / cargo clippy"
            echo "  maturin develop --release  (installs into the active venv)"
            echo "  nix build"
          '';
        };

        checks = {
          inherit bme68x-rs wheels;

          rust = pkgs.callPackage ./nix/rust-checks.nix { inherit python; };

          formatting = treefmtconfig.config.build.check self;

          types = pkgs.stdenvNoCC.mkDerivation {
            pname = "bme68x-rs-types";
            version = "0.1.0";
            src = pkgs.lib.fileset.toSource {
              root = ./.;
              fileset = pkgs.lib.fileset.unions [
                ./bme68x_rs.pyi
                ./examples
              ];
            };
            nativeBuildInputs = with pkgs; [
              basedpyright
              python
            ];
            buildPhase = ''
              export PYTHONPATH=${bme68x-rs}/${python.sitePackages}
              basedpyright --pythonversion 3.10 --level error examples bme68x_rs.pyi
              basedpyright --pythonversion 3.10 --verifytypes bme68x_rs
            '';
            installPhase = "mkdir -p $out";
          };
        };

        formatter = treefmtconfig.config.build.wrapper;
      }
    )
    // {
      lib = {
        inherit mkPackage pythonPackages;
      };
    };
}

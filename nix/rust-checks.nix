{
  lib,
  stdenvNoCC,
  cargo,
  rustc,
  rustfmt,
  clippy,
  python,
  rustPlatform,
}:
stdenvNoCC.mkDerivation {
  pname = "bme68x-rs-rust-checks";
  version = "0.1.0";

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../src
    ];
  };

  cargoDeps = rustPlatform.importCargoLock {
    lockFile = ../Cargo.lock;
  };

  nativeBuildInputs = [
    cargo
    rustc
    rustfmt
    clippy
    rustPlatform.cargoSetupHook
    python
  ];

  env.PYO3_PYTHON = "${python.interpreter}";

  buildPhase = ''
    runHook preBuild

    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo test

    runHook postBuild
  '';

  installPhase = "mkdir -p $out";

  meta = with lib; {
    description = "Formatting, lint, and test checks for bme68x-rs";
    license = licenses.gpl3Plus;
    platforms = platforms.linux;
  };
}

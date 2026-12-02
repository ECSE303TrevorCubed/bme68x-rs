{
  lib,
  stdenvNoCC,
  maturin,
  cargo-zigbuild,
  zig,
  python,
  rustToolchain,
  rustPlatform,
}:
stdenvNoCC.mkDerivation {
  pname = "bme68x-rs-wheels";
  version = "0.1.0";

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../pyproject.toml
      ../bme68x_rs.pyi
      ../README.md
      ../LICENSE
      ../src
    ];
  };

  cargoDeps = rustPlatform.importCargoLock {
    lockFile = ../Cargo.lock;
  };

  nativeBuildInputs = [
    rustToolchain
    maturin
    cargo-zigbuild
    zig
    python
    rustPlatform.cargoSetupHook
  ];

  env.PYO3_PYTHON = "${python.interpreter}";

  buildPhase = ''
    runHook preBuild

    export HOME="$TMPDIR/home"
    export XDG_CACHE_HOME="$TMPDIR/cache"
    export ZIG_GLOBAL_CACHE_DIR="$TMPDIR/zig-global-cache"
    export ZIG_LOCAL_CACHE_DIR="$TMPDIR/zig-local-cache"
    mkdir -p "$HOME" "$XDG_CACHE_HOME" "$ZIG_GLOBAL_CACHE_DIR" "$ZIG_LOCAL_CACHE_DIR"

    # Python's Nix setup hook exports the host platform, which would force
    # maturin to emit a plain `linux_*` tag instead of a manylinux tag.
    unset _PYTHON_HOST_PLATFORM

    maturin build \
      --release --locked --zig \
      --compatibility manylinux_2_28 \
      --out dist

    runHook postBuild
  '';

  installPhase = ''
    mkdir -p "$out"
    cp dist/*.whl "$out/"
  '';

  # The wheels must not be patched by the Nix fixup phase; zig links them
  # against a manylinux-compatible glibc and they contain no Nix RPATHs.
  dontFixup = true;

  meta = with lib; {
    description = "Portable manylinux wheels for bme68x-rs";
    license = licenses.gpl3Plus;
    platforms = platforms.linux;
  };
}

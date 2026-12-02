{
  lib,
  python,
  rustPlatform,
}:
python.pkgs.buildPythonPackage {
  pname = "bme68x-rs";
  version = "0.1.0";
  pyproject = true;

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

  build-system = [
    rustPlatform.cargoSetupHook
    rustPlatform.maturinBuildHook
  ];

  env.PYO3_PYTHON = "${python.interpreter}";

  pythonImportsCheck = [ "bme68x_rs" ];

  meta = with lib; {
    description = "Python bindings for the Bosch BME680/BME688 Rust driver";
    license = licenses.gpl3Plus;
    platforms = platforms.linux;
  };
}

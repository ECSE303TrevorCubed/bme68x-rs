# bme68x-rs

Safe Python bindings for the Bosch BME680/BME688, built on the pure-Rust
[`bme68x`](https://crates.io/crates/bme68x) driver and
[`linux-embedded-hal`](https://crates.io/crates/linux-embedded-hal).

## Requirements

- Linux with `/dev/i2c-*` and permissions to access it
- Python >= 3.10
- Rust >= 1.85 (only when building from source)

## Quick start

```bash
nix develop
python -m venv .venv
source .venv/bin/activate
maturin develop --release
```

Or build a wheel:

```bash
nix build
# or
maturin build --release
```

## Development checks

```bash
nix fmt          # format the whole tree with treefmt
nix flake check  # verify formatting, package build, Rust, and Python types
```

`nix fmt`/`nix flake check` run treefmt with nixfmt, rustfmt, taplo, mdformat, ruff,
shfmt, shellcheck, and yamlfmt. The check also runs:

- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`
- basedpyright on the example and `bme68x_rs.pyi`
- `basedpyright --verifytypes bme68x_rs` (100% type completeness)

## Usage

```python
import bme68x_rs

sensor = bme68x_rs.BME68X(bme68x_rs.BME68X_I2C_ADDR_HIGH)

# 10-step parallel heater profile; durs are milliseconds.
temps = [320, 100, 180, 240, 300, 360, 320, 260, 200, 140]
durs = [150] * 10
shared_ms = 99

sensor.set_heatr_conf(
    bme68x_rs.BME68X_ENABLE,
    temps,
    durs,
    bme68x_rs.BME68X_PARALLEL_MODE,
    shared_ms,
)

sweep = sensor.read_sweep(timeout_ms=15_000)
for field in sweep:
    print(field["gas_index"], field["gas_resistance"], "kOhm")
```

`read_sweep()` always returns exactly one entry per heater step. If a step is missing,
has invalid gas data, or (by default) reports an unstable heater, it raises
`IncompleteSweepError` with the missing/invalid masks and driver counters. Pass
`require_heater_stable=False` if your high-temperature steps regularly clear the
heater-stability flag.

### Units

The returned dicts match the units of the original C binding:

| Key                   | Unit                                             |
| --------------------- | ------------------------------------------------ |
| `temperature`         | °C                                               |
| `pressure`            | hPa                                              |
| `humidity`            | %RH                                              |
| `gas_resistance`      | kΩ                                               |
| `gas_resistance_ohms` | Ω                                                |
| `gas_index`           | heater step index                                |
| `status`              | combined `NEW_DATA`/`GAS_VALID`/`HEAT_STAB` bits |

`raw_temperature`, `raw_humidity`, and `raw_pressure` are legacy aliases for the
compensated ambient values (the old `iter_sweeps` helper read these keys, but the C
binding never populated them).

## API

See [`bme68x_rs.pyi`](bme68x_rs.pyi) for the full typed surface. Method signatures
intentionally mirror the old Python call sites where practical:

## Parallel-mode notes

`bme68x` (like Bosch's C API) treats parallel-mode per-step durations as raw `GAS_WAIT`
repetition bytes, not milliseconds. `set_heatr_conf()` applies
`bme68x::compensation::encode_gas_wait()` to each `durs` entry, so normal millisecond
durations work. `shared_duration_ms` defaults to `140 - measurement_duration_ms`,
matching the C binding's heuristic.

## Publishing

Portable manylinux wheels are built by the `wheels` Nix attribute:

```bash
nix build .#wheels
ls result/*.whl
```

This builds the wheel for the current system (`cp310-abi3`, manylinux 2.28) using native
`maturin --zig`.

The installed package from `nix build` is intended for local/Nix use only: its extension
has a `RUNPATH` into the Nix store (glibc/gcc). Use `nix build .#wheels` (or the release
artifacts) for distribution.

## Installing

### From git (builds from source)

```bash
uv add "bme68x-rs @ git+https://github.com/ECSE303TrevorCubed/bme68x-rs.git@v0.1.0"
```

This requires Rust >= 1.85 on the target. `uv` installs `maturin` in an isolated build
environment and builds the wheel natively.

### From a GitHub Release asset

```bash
uv add "bme68x-rs @ https://github.com/ECSE303TrevorCubed/bme68x-rs/releases/download/v1.0.0/bme68x_rs-1.0.0-cp310-abi3-manylinux_2_28_aarch64.whl"
```

Use the matching `x86_64` or `aarch64` wheel filename. This does not require Rust on the
target.

## Using from another flake

The flake exposes two system-independent helpers:

```nix
# Build for one interpreter, e.g. pkgs.python312
inputs.bme68x-rs.lib.mkPackage pkgs.python312

# "pp: [ ... ]" form for an existing Python package set
inputs.bme68x-rs.lib.pythonPackages pythonSet
```

## License

GPL-3.0-or-later. The underlying `bme68x` crate is BSD-3-Clause and is used through its
public Rust API.

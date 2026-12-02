"""Minimal live example for the bme68x_rs bindings.

Run after `maturin develop --release` on a machine with a BME688 on I2C.
"""

from __future__ import annotations

import bme68x_rs

TEMPERATURES_C = [320, 100, 180, 240, 300, 360, 320, 260, 200, 140]
DURATIONS_MS = [150] * len(TEMPERATURES_C)


def main() -> None:
    sensor = bme68x_rs.BME68X(bme68x_rs.BME68X_I2C_ADDR_HIGH)
    print(sensor)

    sensor.set_heatr_conf(
        bme68x_rs.BME68X_ENABLE,
        TEMPERATURES_C,
        DURATIONS_MS,
        bme68x_rs.BME68X_PARALLEL_MODE,
        shared_duration_ms=99,
    )

    for sweep_number in range(1, 6):
        fields = sensor.read_sweep(timeout_ms=15_000)
        gases = [field["gas_resistance"] for field in fields]
        print(f"sweep {sweep_number}: {gases}")


if __name__ == "__main__":
    main()

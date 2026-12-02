"""Type stubs for the native ``bme68x_rs`` extension module."""

from typing import Final, Literal, TypedDict

BME68X_I2C_ADDR_LOW: Final[int]
BME68X_I2C_ADDR_HIGH: Final[int]
BME68X_CHIP_ID: Final[int]

__version__: Final[str]

BME68X_DISABLE: Final[int]
BME68X_ENABLE: Final[int]

BME68X_SLEEP_MODE: Final[int]
BME68X_FORCED_MODE: Final[int]
BME68X_PARALLEL_MODE: Final[int]
BME68X_SEQUENTIAL_MODE: Final[int]

BME68X_OS_NONE: Final[int]
BME68X_OS_1X: Final[int]
BME68X_OS_2X: Final[int]
BME68X_OS_4X: Final[int]
BME68X_OS_8X: Final[int]
BME68X_OS_16X: Final[int]

BME68X_FILTER_OFF: Final[int]
BME68X_FILTER_SIZE_1: Final[int]
BME68X_FILTER_SIZE_3: Final[int]
BME68X_FILTER_SIZE_7: Final[int]
BME68X_FILTER_SIZE_15: Final[int]
BME68X_FILTER_SIZE_31: Final[int]
BME68X_FILTER_SIZE_63: Final[int]
BME68X_FILTER_SIZE_127: Final[int]

BME68X_ODR_0_59_MS: Final[int]
BME68X_ODR_62_5_MS: Final[int]
BME68X_ODR_125_MS: Final[int]
BME68X_ODR_250_MS: Final[int]
BME68X_ODR_500_MS: Final[int]
BME68X_ODR_1000_MS: Final[int]
BME68X_ODR_10_MS: Final[int]
BME68X_ODR_20_MS: Final[int]
BME68X_ODR_NONE: Final[int]

class Measurement(TypedDict):
    """One compensated BME68x measurement field.

    Units are chosen to match the original Bosch C binding: gas resistance in
    kΩ, pressure in hPa, humidity in %RH, and temperature in °C. The
    ``raw_temperature``/``raw_humidity``/``raw_pressure`` keys are legacy
    aliases for the compensated ambient values, not raw ADC counts.
    """

    sample_nr: int
    timestamp: int
    temperature: float
    pressure: float
    humidity: float
    gas_resistance: float
    gas_resistance_ohms: int
    gas_index: int
    measurement_index: int
    status: int
    gas_valid: bool
    heater_stable: bool
    raw_temperature: float
    raw_humidity: float
    raw_pressure: float

class BME68XError(RuntimeError):
    """Base exception raised by the BME68x bindings."""

class IncompleteSweepError(BME68XError):
    """A logical sweep did not finish with valid gas data for every step."""

class BME68X:
    """A BME680/BME688 sensor connected over Linux I2C."""

    def __init__(
        self,
        i2c_addr: int = 0x77,
        use_bsec: int = 0,
        i2c_bus: str = "/dev/i2c-1",
    ) -> None:
        """Open an I2C bus and initialize the sensor.

        ``use_bsec`` is accepted for source compatibility with the Bosch C
        binding and must be ``0``; BSEC is not part of this driver.
        """

    def set_conf(
        self,
        os_hum: int | None = None,
        os_pres: int | None = None,
        os_temp: int | None = None,
        filter: int | None = None,
        odr: int | None = None,
    ) -> int:
        """Apply oversampling, IIR filter, and standby settings.

        With no arguments this applies the Bosch-recommended BME688 profile
        (16x humidity, 2x temperature, 1x pressure, filter off, no standby).
        """

    def set_temp_offset(self, temp_offset: int) -> int:
        """Set the temperature offset subtracted from the 25 °C ambient default."""

    def set_ambient_temperature(self, temperature_celsius: int) -> None:
        """Set the ambient temperature used for heater-resistance calculation."""

    def set_heatr_conf(
        self,
        enable: int,
        temps: list[int],
        durs: list[int],
        mode: int = BME68X_PARALLEL_MODE,
        shared_duration_ms: int | None = None,
    ) -> int:
        """Configure a 1–10 step gas-heater profile and start measuring.

        ``durs`` are per-step durations in milliseconds. In parallel mode,
        ``shared_duration_ms`` defaults to the Bosch C binding's
        ``140 - measurement_duration_ms`` heuristic.
        """

    def read_sweep(
        self,
        timeout_ms: int = 15_000,
        require_heater_stable: bool = True,
    ) -> list[Measurement]:
        """Read one complete sweep, or raise ``IncompleteSweepError``.

        The result contains exactly one entry per configured heater step.
        """

    def read_fields(self) -> list[Measurement]:
        """Read the up-to-three fields currently available from the sensor."""

    def get_data(self, timeout_ms: int = 15_000) -> list[Measurement]:
        """Compatibility alias for ``read_sweep()``."""

    @property
    def chip_id(self) -> int:
        """Chip identifier read during initialization (0x61 for BME68x)."""

    @property
    def variant(self) -> Literal["low", "high"]:
        """Gas-resistance variant detected from the chip."""

    @property
    def operation_mode(self) -> int:
        """Configured operating mode (0 = sleep, 1 = forced, 2 = parallel, 3 = sequential)."""

    @property
    def steps(self) -> list[int]:
        """Heater temperatures from the most recent ``set_heatr_conf()`` call."""

    def __repr__(self) -> str: ...

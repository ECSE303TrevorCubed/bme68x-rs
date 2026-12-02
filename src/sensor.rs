//! The `BME68X` Python class.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bme68x::blocking::Bme68x;
use bme68x::interface::{I2cAddress, I2cInterface};
use bme68x::{
    Configuration, Filter, HeaterConfiguration, Measurement, OperationMode, Oversampling,
    ProfileCollector, ProfileFinishReason, StandbyTime, Variant, compensation,
};
use linux_embedded_hal::{Delay, I2cdev};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};

use crate::error::{BME68XError, IncompleteSweepError, map_bme_error};

type Sensor = Bme68x<I2cInterface<I2cdev>, Delay>;

/// Poll cadence for profile modes. The sensor only exposes three FIFO slots,
/// so poll often enough to avoid overwritten fields without saturating a
/// 100 kHz I2C bus (each profile read is ~81 bytes).
const PROFILE_POLL_INTERVAL: Duration = Duration::from_millis(25);

/// The compensated ambient temperature is 25 °C minus the configured offset.
const DEFAULT_AMBIENT_CELSIUS: i16 = 25;

/// A BME680/BME688 sensor connected over Linux I2C.
#[pyclass(name = "BME68X", module = "bme68x_rs", unsendable)]
pub struct BME68X {
    sensor: Sensor,
    configuration: Configuration,
    mode: OperationMode,
    steps: Vec<u16>,
    poll_interval_us: u32,
    sweep_count: u64,
}

#[pymethods]
impl BME68X {
    /// Open `/dev/i2c-N` and initialize the sensor.
    ///
    /// `use_bsec` is accepted for source compatibility with the Bosch C
    /// binding; BSEC is not compiled into this driver and must be `0`.
    #[new]
    #[pyo3(signature = (i2c_addr=0x77, use_bsec=0, i2c_bus="/dev/i2c-1"))]
    fn new(i2c_addr: u8, use_bsec: u8, i2c_bus: &str) -> PyResult<Self> {
        if use_bsec != 0 {
            return Err(BME68XError::new_err(
                "BSEC is not available in bme68x-rs; pass use_bsec=0",
            ));
        }

        let i2c = I2cdev::new(i2c_bus).map_err(|error| {
            BME68XError::new_err(format!("failed to open I2C bus {i2c_bus}: {error}"))
        })?;
        let address = I2cAddress::try_from(i2c_addr).map_err(|error| {
            BME68XError::new_err(format!(
                "invalid BME68x I2C address 0x{i2c_addr:02x}: {error}"
            ))
        })?;

        let mut sensor = Sensor::new(I2cInterface::new(i2c, address), Delay)
            .map_err(|error| map_bme_error(&error))?;
        let configuration = sensor
            .configuration()
            .map_err(|error| map_bme_error(&error))?;

        Ok(Self {
            sensor,
            configuration,
            mode: OperationMode::Sleep,
            steps: Vec::new(),
            poll_interval_us: PROFILE_POLL_INTERVAL.as_micros() as u32,
            sweep_count: 0,
        })
    }

    /// Apply the environmental oversampling/filter/standby configuration.
    ///
    /// With no arguments this applies the Bosch-recommended BME688 profile
    /// (16x humidity, 2x temperature, 1x pressure, filter off, no standby).
    /// Returns `0` like the Bosch C binding.
    #[pyo3(signature = (os_hum=None, os_pres=None, os_temp=None, filter=None, odr=None))]
    fn set_conf(
        &mut self,
        os_hum: Option<u8>,
        os_pres: Option<u8>,
        os_temp: Option<u8>,
        filter: Option<u8>,
        odr: Option<u8>,
    ) -> PyResult<i32> {
        let all_none = os_hum.is_none()
            && os_pres.is_none()
            && os_temp.is_none()
            && filter.is_none()
            && odr.is_none();

        let next = if all_none {
            default_configuration()
        } else {
            Configuration {
                humidity_oversampling: match os_hum {
                    Some(value) => oversampling(value)?,
                    None => self.configuration.humidity_oversampling,
                },
                pressure_oversampling: match os_pres {
                    Some(value) => oversampling(value)?,
                    None => self.configuration.pressure_oversampling,
                },
                temperature_oversampling: match os_temp {
                    Some(value) => oversampling(value)?,
                    None => self.configuration.temperature_oversampling,
                },
                filter: match filter {
                    Some(value) => Filter::from_register(value).ok_or_else(|| {
                        BME68XError::new_err(format!("invalid IIR filter value {value}"))
                    })?,
                    None => self.configuration.filter,
                },
                standby_time: match odr {
                    Some(value) => StandbyTime::from_register(value).ok_or_else(|| {
                        BME68XError::new_err(format!("invalid standby/ODR value {value}"))
                    })?,
                    None => self.configuration.standby_time,
                },
            }
        };

        self.sensor
            .set_configuration(&next)
            .map_err(|error| map_bme_error(&error))?;
        self.configuration = next;
        Ok(0)
    }

    /// Set the temperature offset subtracted from the 25 °C ambient default.
    ///
    /// This affects heater-resistance calculation only. Returns `0` like the
    /// Bosch C binding.
    fn set_temp_offset(&mut self, temp_offset: i8) -> i32 {
        let ambient = DEFAULT_AMBIENT_CELSIUS
            .saturating_sub(i16::from(temp_offset))
            .clamp(-128, 127) as i8;
        self.sensor.set_ambient_temperature(ambient);
        0
    }

    /// Set the ambient temperature used for heater-resistance calculation.
    fn set_ambient_temperature(&mut self, temperature_celsius: i8) {
        self.sensor.set_ambient_temperature(temperature_celsius);
    }

    /// Configure the gas heater and put the sensor into the requested mode.
    ///
    /// * `enable` — `1` enables gas measurement, `0` disables it.
    /// * `temps` — 1–10 target heater temperatures in °C.
    /// * `durs` — per-step durations in milliseconds (1–10 entries).
    /// * `mode` — `1` forced, `2` parallel, `3` sequential.
    /// * `shared_duration_ms` — parallel-mode shared wait in milliseconds.
    ///   When omitted it reproduces the Bosch C binding's
    ///   `140 - measurement_duration/1000` heuristic.
    ///
    /// Returns `0` like the Bosch C binding.
    #[pyo3(signature = (enable, temps, durs, mode=2, shared_duration_ms=None))]
    fn set_heatr_conf(
        &mut self,
        enable: u8,
        temps: Vec<u16>,
        durs: Vec<u16>,
        mode: u8,
        shared_duration_ms: Option<u16>,
    ) -> PyResult<i32> {
        let mode = OperationMode::from_register(mode)
            .ok_or_else(|| BME68XError::new_err(format!("invalid operating mode {mode}")))?;
        if mode == OperationMode::Sleep {
            return Err(BME68XError::new_err(
                "sleep mode cannot be used for gas measurement",
            ));
        }
        if temps.is_empty() || temps.len() > 10 {
            return Err(BME68XError::new_err(format!(
                "heater profile must contain 1-10 temperatures, got {}",
                temps.len()
            )));
        }
        if durs.len() != temps.len() {
            return Err(BME68XError::new_err(format!(
                "temperatures and durations must have the same length ({} != {})",
                temps.len(),
                durs.len()
            )));
        }

        let enabled = enable != 0;
        let mut poll_interval = PROFILE_POLL_INTERVAL;
        let mut configured_steps = temps.clone();

        match mode {
            OperationMode::Forced => {
                if temps.len() != 1 {
                    return Err(BME68XError::new_err(
                        "forced mode requires exactly one heater step",
                    ));
                }
                let heater = HeaterConfiguration::Forced {
                    enabled,
                    temperature_celsius: temps[0],
                    duration_ms: durs[0],
                };
                self.sensor
                    .set_heater_configuration(&heater)
                    .map_err(|error| map_bme_error(&error))?;
                poll_interval = Duration::from_millis(0);
            }
            OperationMode::Sequential => {
                let heater = HeaterConfiguration::Sequential {
                    enabled,
                    temperatures_celsius: &temps,
                    durations_ms: &durs,
                };
                self.sensor
                    .set_heater_configuration(&heater)
                    .map_err(|error| map_bme_error(&error))?;
            }
            OperationMode::Parallel => {
                let repetitions: Vec<u8> = durs
                    .iter()
                    .map(|duration| compensation::encode_gas_wait(*duration))
                    .collect();
                let shared = shared_duration_ms
                    .unwrap_or_else(|| default_shared_duration_ms(&self.configuration));
                if shared == 0 {
                    return Err(BME68XError::new_err(
                        "parallel mode requires a non-zero shared heater duration",
                    ));
                }
                let heater = HeaterConfiguration::Parallel {
                    enabled,
                    temperatures_celsius: &temps,
                    repetition_multipliers: &repetitions,
                    shared_duration_ms: shared,
                };
                self.sensor
                    .set_heater_configuration(&heater)
                    .map_err(|error| map_bme_error(&error))?;
            }
            OperationMode::Sleep => unreachable!(),
        }

        self.sensor
            .set_operation_mode(mode)
            .map_err(|error| map_bme_error(&error))?;

        if mode == OperationMode::Forced {
            configured_steps.truncate(1);
        }
        self.mode = mode;
        self.steps = configured_steps;
        self.poll_interval_us = poll_interval.as_micros() as u32;
        Ok(0)
    }

    /// Read one complete logical sweep.
    ///
    /// The returned list always contains exactly one entry per heater step.
    /// If any step is missing, lacks valid gas data, or (optionally) reports an
    /// unstable heater before `timeout_ms`, `IncompleteSweepError` is raised
    /// instead of returning a partial sweep.
    #[pyo3(signature = (timeout_ms=15_000, require_heater_stable=true))]
    fn read_sweep<'py>(
        &mut self,
        py: Python<'py>,
        timeout_ms: u64,
        require_heater_stable: bool,
    ) -> PyResult<Bound<'py, PyList>> {
        if self.steps.is_empty() {
            return Err(BME68XError::new_err(
                "no heater profile configured; call set_heatr_conf() first",
            ));
        }

        let output = PyList::empty(py);
        let sample_nr = self.sweep_count;

        if self.mode == OperationMode::Forced {
            let deadline = Instant::now() + Duration::from_millis(timeout_ms);
            loop {
                let fields = self
                    .sensor
                    .measurements(OperationMode::Forced)
                    .map_err(|error| map_bme_error(&error))?;
                if let Some(measurement) = fields.as_slice().first() {
                    let valid = measurement.status.gas_valid()
                        && (!require_heater_stable || measurement.status.heater_stable());
                    if valid {
                        output.append(measurement_to_dict(
                            py,
                            measurement,
                            measurement.gas_index,
                            sample_nr,
                        )?)?;
                        break;
                    }
                }

                if Instant::now() >= deadline {
                    return Err(IncompleteSweepError::new_err(format!(
                        "forced-mode measurement did not produce valid data within {timeout_ms} ms \
                         (gas_valid or heater_stable was not set)"
                    )));
                }
                std::thread::sleep(PROFILE_POLL_INTERVAL);
            }
        } else {
            let expected_steps = u8::try_from(self.steps.len())
                .map_err(|_| BME68XError::new_err("heater profile must not exceed 10 steps"))?;
            let mut collector = ProfileCollector::new(self.mode, expected_steps)
                .map_err(|error| BME68XError::new_err(format!("{error:?}")))?;

            let start = Instant::now();
            let deadline = Duration::from_millis(timeout_ms);
            let poll_interval = Duration::from_micros(u64::from(self.poll_interval_us.max(1_000)));
            while start.elapsed() < deadline {
                let fields = self
                    .sensor
                    .measurements(self.mode)
                    .map_err(|error| map_bme_error(&error))?;
                collector.ingest_batch(&fields, start.elapsed().as_micros() as u32);

                if sweep_is_complete(&collector, require_heater_stable) {
                    break;
                }
                std::thread::sleep(poll_interval);
            }

            let complete = sweep_is_complete(&collector, require_heater_stable);
            collector.finish(if complete {
                ProfileFinishReason::Complete
            } else {
                ProfileFinishReason::Timeout
            });

            if !complete {
                return Err(incomplete_sweep_error(&collector, require_heater_stable));
            }

            for index in 0..self.steps.len() {
                let gas_index = u8::try_from(index)
                    .map_err(|_| BME68XError::new_err("heater step index out of range"))?;
                let step = collector.step(gas_index).ok_or_else(|| {
                    BME68XError::new_err(format!(
                        "heater step {gas_index} disappeared from collector"
                    ))
                })?;
                output.append(measurement_to_dict(
                    py,
                    &step.measurement,
                    gas_index,
                    sample_nr,
                )?)?;
            }
        }

        self.sweep_count += 1;
        Ok(output)
    }

    /// Read the up-to-three fields currently available from the sensor.
    ///
    /// This is a diagnostic API; callers that want one logical sweep should use
    /// `read_sweep()`.
    fn read_fields<'py>(&mut self, py: Python<'py>) -> PyResult<Bound<'py, PyList>> {
        if self.mode == OperationMode::Sleep {
            return Err(BME68XError::new_err(
                "sensor is not measuring; call set_heatr_conf() first",
            ));
        }
        let fields = self
            .sensor
            .measurements(self.mode)
            .map_err(|error| map_bme_error(&error))?;
        let output = PyList::empty(py);
        for measurement in fields.as_slice() {
            output.append(measurement_to_dict(
                py,
                measurement,
                measurement.gas_index,
                self.sweep_count,
            )?)?;
        }
        Ok(output)
    }

    /// Compatibility alias for `read_sweep()`.
    ///
    /// The original C binding returned individual fields from `get_data()`;
    /// this binding always returns a complete sweep or raises.
    #[pyo3(signature = (timeout_ms=15_000))]
    fn get_data<'py>(&mut self, py: Python<'py>, timeout_ms: u64) -> PyResult<Bound<'py, PyList>> {
        self.read_sweep(py, timeout_ms, true)
    }

    /// Chip identifier read during initialization (0x61 for BME68x).
    #[getter]
    fn chip_id(&self) -> u8 {
        self.sensor.chip_id()
    }

    /// Gas-resistance variant detected from the chip (`"low"` or `"high"`).
    #[getter]
    fn variant(&self) -> &'static str {
        match self.sensor.variant() {
            Variant::GasLow => "low",
            Variant::GasHigh => "high",
        }
    }

    /// Configured operating mode (0 = sleep, 1 = forced, 2 = parallel, 3 = sequential).
    #[getter]
    fn operation_mode(&self) -> u8 {
        self.mode.register_value()
    }

    /// Heater temperatures from the most recent `set_heatr_conf()` call.
    #[getter]
    fn steps(&self) -> Vec<u16> {
        self.steps.clone()
    }

    fn __repr__(&self) -> String {
        format!(
            "BME68X(chip_id=0x{:02x}, variant='{}', mode={:?}, steps={})",
            self.sensor.chip_id(),
            match self.sensor.variant() {
                Variant::GasLow => "low",
                Variant::GasHigh => "high",
            },
            self.mode,
            self.steps.len()
        )
    }
}

fn default_configuration() -> Configuration {
    Configuration {
        humidity_oversampling: Oversampling::X16,
        temperature_oversampling: Oversampling::X2,
        pressure_oversampling: Oversampling::X1,
        filter: Filter::Off,
        standby_time: StandbyTime::None,
    }
}

fn oversampling(value: u8) -> PyResult<Oversampling> {
    Oversampling::from_register(value)
        .ok_or_else(|| BME68XError::new_err(format!("invalid oversampling value {value}")))
}

fn default_shared_duration_ms(configuration: &Configuration) -> u16 {
    let measurement_ms =
        compensation::measurement_duration_us(OperationMode::Parallel, configuration) / 1000;
    u16::try_from(140_u32.saturating_sub(measurement_ms))
        .unwrap_or(1)
        .max(1)
}

fn sweep_is_complete(collector: &ProfileCollector, require_heater_stable: bool) -> bool {
    collector.all_steps_gas_valid()
        && (!require_heater_stable || collector.all_steps_heater_stable())
}

fn incomplete_sweep_error(collector: &ProfileCollector, require_heater_stable: bool) -> PyErr {
    let missing = collector.missing_mask();
    let gas_invalid = collector.gas_invalid_mask();
    let heater_unstable = collector.observed_mask() & !collector.heater_stable_mask();
    let counters = collector.counters();

    let stability_note = if require_heater_stable {
        " (heater stability was required)"
    } else {
        ""
    };

    IncompleteSweepError::new_err(format!(
        "incomplete sweep{stability_note}: missing=0x{missing:03x}, gas_invalid=0x{gas_invalid:03x}, \
         heater_unstable=0x{heater_unstable:03x}, duplicates={}, overwritten={}, \
         out_of_order={}, rollovers={}, invalid_indexes={}",
        counters.duplicates,
        counters.overwritten_fields,
        counters.out_of_order_fields,
        counters.profile_rollovers,
        counters.invalid_gas_indexes,
    ))
}

fn measurement_to_dict<'py>(
    py: Python<'py>,
    measurement: &Measurement,
    gas_index: u8,
    sample_nr: u64,
) -> PyResult<Bound<'py, PyDict>> {
    let temperature_c = f64::from(measurement.values.temperature) / 100.0;
    let pressure_hpa = f64::from(measurement.values.pressure) / 100.0;
    let humidity_percent = f64::from(measurement.values.humidity) / 1000.0;
    let gas_kohm = f64::from(measurement.values.gas_resistance) / 1000.0;

    let dict = PyDict::new(py);
    dict.set_item("sample_nr", sample_nr)?;
    dict.set_item("timestamp", timestamp_ms())?;
    dict.set_item("temperature", temperature_c)?;
    dict.set_item("pressure", pressure_hpa)?;
    dict.set_item("humidity", humidity_percent)?;
    dict.set_item("gas_resistance", gas_kohm)?;
    dict.set_item("gas_resistance_ohms", measurement.values.gas_resistance)?;
    dict.set_item("gas_index", gas_index)?;
    dict.set_item("measurement_index", measurement.measurement_index)?;
    dict.set_item("status", measurement.status.bits())?;
    dict.set_item("gas_valid", measurement.status.gas_valid())?;
    dict.set_item("heater_stable", measurement.status.heater_stable())?;

    // Legacy aliases used by the original `iter_sweeps` helper. These are the
    // compensated ambient values, not raw ADC counts.
    dict.set_item("raw_temperature", temperature_c)?;
    dict.set_item("raw_humidity", humidity_percent)?;
    dict.set_item("raw_pressure", pressure_hpa)?;
    Ok(dict)
}

fn timestamp_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| u64::try_from(duration.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0)
}

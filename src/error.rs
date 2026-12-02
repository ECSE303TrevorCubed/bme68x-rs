//! Python exception types and error translation.

use bme68x::Error;
use pyo3::PyErr;
use pyo3::create_exception;
use pyo3::exceptions::PyRuntimeError;

create_exception!(
    bme68x_rs,
    BME68XError,
    PyRuntimeError,
    "Base error raised by the BME68x Python bindings."
);

create_exception!(
    bme68x_rs,
    IncompleteSweepError,
    BME68XError,
    "A heater-profile sweep did not complete with valid gas data for every step."
);

/// Convert a driver error into a Python-visible `BME68XError`.
pub(crate) fn map_bme_error<E>(error: &Error<E>) -> PyErr
where
    E: std::fmt::Debug,
{
    let message = match error {
        Error::Bus(bus) => format!("I2C bus error: {bus:?}"),
        Error::UnexpectedChipId { found } => {
            format!("unexpected chip id 0x{found:02x}, expected 0x61")
        }
        Error::InvalidRegisterValue { register, value } => {
            format!("invalid register value 0x{value:02x} at register 0x{register:02x}")
        }
        Error::InvalidConfiguration(config) => format!("invalid configuration: {config:?}"),
        Error::SelfTestFailed(reason) => format!("self-test failed: {reason:?}"),
        Error::Timeout => "sensor operation timed out".to_owned(),
    };
    BME68XError::new_err(message)
}

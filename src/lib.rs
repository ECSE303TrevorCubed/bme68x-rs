//! Python bindings for the `bme68x` Rust driver.
//!
//! The native module is imported as `bme68x_rs`. See `bme68x_rs.pyi` for the
//! complete Python type surface.

use pyo3::prelude::*;

mod error;
mod sensor;

use error::{BME68XError, IncompleteSweepError};
use sensor::BME68X;

// The numeric constants intentionally match `bme68xConstants.py` from the
// Bosch C binding so existing Python call sites can migrate unchanged.
const BME68X_I2C_ADDR_LOW: u8 = 0x76;
const BME68X_I2C_ADDR_HIGH: u8 = 0x77;
const BME68X_CHIP_ID: u8 = 0x61;

const BME68X_DISABLE: u8 = 0x00;
const BME68X_ENABLE: u8 = 0x01;

const BME68X_SLEEP_MODE: u8 = 0;
const BME68X_FORCED_MODE: u8 = 1;
const BME68X_PARALLEL_MODE: u8 = 2;
const BME68X_SEQUENTIAL_MODE: u8 = 3;

const BME68X_OS_NONE: u8 = 0;
const BME68X_OS_1X: u8 = 1;
const BME68X_OS_2X: u8 = 2;
const BME68X_OS_4X: u8 = 3;
const BME68X_OS_8X: u8 = 4;
const BME68X_OS_16X: u8 = 5;

const BME68X_FILTER_OFF: u8 = 0;
const BME68X_FILTER_SIZE_1: u8 = 1;
const BME68X_FILTER_SIZE_3: u8 = 2;
const BME68X_FILTER_SIZE_7: u8 = 3;
const BME68X_FILTER_SIZE_15: u8 = 4;
const BME68X_FILTER_SIZE_31: u8 = 5;
const BME68X_FILTER_SIZE_63: u8 = 6;
const BME68X_FILTER_SIZE_127: u8 = 7;

const BME68X_ODR_0_59_MS: u8 = 0;
const BME68X_ODR_62_5_MS: u8 = 1;
const BME68X_ODR_125_MS: u8 = 2;
const BME68X_ODR_250_MS: u8 = 3;
const BME68X_ODR_500_MS: u8 = 4;
const BME68X_ODR_1000_MS: u8 = 5;
const BME68X_ODR_10_MS: u8 = 6;
const BME68X_ODR_20_MS: u8 = 7;
const BME68X_ODR_NONE: u8 = 8;

/// Native Python module.
#[pymodule]
fn bme68x_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<BME68X>()?;

    let py = m.py();
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add("BME68XError", py.get_type::<BME68XError>())?;
    m.add(
        "IncompleteSweepError",
        py.get_type::<IncompleteSweepError>(),
    )?;

    m.add("BME68X_I2C_ADDR_LOW", BME68X_I2C_ADDR_LOW)?;
    m.add("BME68X_I2C_ADDR_HIGH", BME68X_I2C_ADDR_HIGH)?;
    m.add("BME68X_CHIP_ID", BME68X_CHIP_ID)?;

    m.add("BME68X_DISABLE", BME68X_DISABLE)?;
    m.add("BME68X_ENABLE", BME68X_ENABLE)?;

    m.add("BME68X_SLEEP_MODE", BME68X_SLEEP_MODE)?;
    m.add("BME68X_FORCED_MODE", BME68X_FORCED_MODE)?;
    m.add("BME68X_PARALLEL_MODE", BME68X_PARALLEL_MODE)?;
    m.add("BME68X_SEQUENTIAL_MODE", BME68X_SEQUENTIAL_MODE)?;

    m.add("BME68X_OS_NONE", BME68X_OS_NONE)?;
    m.add("BME68X_OS_1X", BME68X_OS_1X)?;
    m.add("BME68X_OS_2X", BME68X_OS_2X)?;
    m.add("BME68X_OS_4X", BME68X_OS_4X)?;
    m.add("BME68X_OS_8X", BME68X_OS_8X)?;
    m.add("BME68X_OS_16X", BME68X_OS_16X)?;

    m.add("BME68X_FILTER_OFF", BME68X_FILTER_OFF)?;
    m.add("BME68X_FILTER_SIZE_1", BME68X_FILTER_SIZE_1)?;
    m.add("BME68X_FILTER_SIZE_3", BME68X_FILTER_SIZE_3)?;
    m.add("BME68X_FILTER_SIZE_7", BME68X_FILTER_SIZE_7)?;
    m.add("BME68X_FILTER_SIZE_15", BME68X_FILTER_SIZE_15)?;
    m.add("BME68X_FILTER_SIZE_31", BME68X_FILTER_SIZE_31)?;
    m.add("BME68X_FILTER_SIZE_63", BME68X_FILTER_SIZE_63)?;
    m.add("BME68X_FILTER_SIZE_127", BME68X_FILTER_SIZE_127)?;

    m.add("BME68X_ODR_0_59_MS", BME68X_ODR_0_59_MS)?;
    m.add("BME68X_ODR_62_5_MS", BME68X_ODR_62_5_MS)?;
    m.add("BME68X_ODR_125_MS", BME68X_ODR_125_MS)?;
    m.add("BME68X_ODR_250_MS", BME68X_ODR_250_MS)?;
    m.add("BME68X_ODR_500_MS", BME68X_ODR_500_MS)?;
    m.add("BME68X_ODR_1000_MS", BME68X_ODR_1000_MS)?;
    m.add("BME68X_ODR_10_MS", BME68X_ODR_10_MS)?;
    m.add("BME68X_ODR_20_MS", BME68X_ODR_20_MS)?;
    m.add("BME68X_ODR_NONE", BME68X_ODR_NONE)?;

    Ok(())
}

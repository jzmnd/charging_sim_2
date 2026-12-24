use pyo3::PyResult;

use crate::error::value_err;

pub fn positive(name: &str, value: f64) -> PyResult<()> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(value_err(format!(
            "{name} must be a positive finite number, got {value}"
        )))
    }
}

pub fn soc(name: &str, value: f64) -> PyResult<()> {
    if (0.0..=1.0).contains(&value) {
        Ok(())
    } else {
        Err(value_err(format!(
            "{name} must be between 0 and 1, got {value}"
        )))
    }
}

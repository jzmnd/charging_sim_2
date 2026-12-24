use pyo3::PyErr;
use pyo3::exceptions::{PyOSError, PyRuntimeError, PyValueError};
use std::fmt::Display;

/// Invalid user input (bad parameters, unknown IDs, malformed profile data).
pub fn value_err(e: impl Display) -> PyErr {
    PyValueError::new_err(e.to_string())
}

/// A failure while running a simulation.
pub fn runtime_err(e: impl Display) -> PyErr {
    PyRuntimeError::new_err(e.to_string())
}

/// A failure reading or writing a file.
pub fn io_err(e: impl Display) -> PyErr {
    PyOSError::new_err(e.to_string())
}

use charging_sim_2::distributions::ArrivalSampler as CoreArrivalSampler;
use pyo3::prelude::*;

use crate::error::value_err;
use crate::rng::make_rng;

#[pyclass(frozen, module = "charging_sim_2")]
pub struct ArrivalSampler {
    inner: CoreArrivalSampler,
}

#[pymethods]
impl ArrivalSampler {
    /// `tod_weights` has 24 hour-of-day weights and `dow_weights` has 7
    /// day-of-week weights (the first simulated day is `dow_weights[0]`).
    #[new]
    fn new(
        tod_weights: [f64; 24],
        dow_weights: [f64; 7],
        avg_sessions_per_day: f64,
    ) -> PyResult<Self> {
        let inner = CoreArrivalSampler::new(tod_weights, dow_weights, avg_sessions_per_day)
            .map_err(value_err)?;
        Ok(Self { inner })
    }

    /// Sorted arrival times in seconds over `num_days` days.
    #[pyo3(signature = (num_days, *, seed=None))]
    fn sample(&self, py: Python<'_>, num_days: u64, seed: Option<u64>) -> Vec<u64> {
        py.detach(|| self.inner.sample(num_days, &mut make_rng(seed)))
    }
}

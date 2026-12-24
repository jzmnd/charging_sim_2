use charging_sim_2::simulation::{
    DiscreteEventSimulation as CoreDiscrete, TimeStepSimulation as CoreTimeStep,
};
use pyo3::exceptions::PyUserWarning;
use pyo3::prelude::*;
use std::path::PathBuf;

use crate::charge_profile::ChargeProfileList;
use crate::error::{io_err, runtime_err, value_err};
use crate::evse::Site;
use crate::session::Session;
use crate::vehicle::VehicleList;

macro_rules! simulation_class {
    ($py_name:ident, $core:ty, $enforces_site_cap:literal, $doc:literal) => {
        #[doc = $doc]
        #[pyclass(module = "charging_sim_2")]
        pub struct $py_name {
            inner: $core,
            has_run: bool,
        }

        #[pymethods]
        impl $py_name {
            /// The inputs are copied, so they can be reused across simulations.
            #[new]
            fn new(
                py: Python<'_>,
                site: &Site,
                vehicles: &VehicleList,
                charge_profiles: &ChargeProfileList,
            ) -> PyResult<Self> {
                for id in &vehicles.charge_profile_ids {
                    charge_profiles
                        .inner
                        .get_charge_profile(id)
                        .map_err(value_err)?;
                }
                if !$enforces_site_cap && site.inner.site_max_power_kw.is_some() {
                    PyErr::warn(
                        py,
                        &py.get_type::<PyUserWarning>(),
                        c"site_max_power_kw is ignored by this simulation; use TimeStepSimulation to enforce it",
                        1,
                    )?;
                }
                Ok(Self {
                    inner: <$core>::new(
                        site.inner.clone(),
                        vehicles.inner.clone(),
                        charge_profiles.inner.clone(),
                    ),
                    has_run: false,
                })
            }

            /// Run the simulation to completion (releases the GIL).
            /// A simulation can only be run once; create a new one to rerun.
            fn run(&mut self, py: Python<'_>) -> PyResult<()> {
                if std::mem::replace(&mut self.has_run, true) {
                    return Err(runtime_err("Simulation has already been run"));
                }
                py.detach(|| self.inner.run()).map_err(runtime_err)
            }

            /// All sessions recorded so far.
            fn get_sessions(&self) -> Vec<Session> {
                self.inner
                    .get_sessions()
                    .iter()
                    .map(Session::from)
                    .collect()
            }

            fn save_sessions_csv(&self, py: Python<'_>, path: PathBuf) -> PyResult<()> {
                py.detach(|| self.inner.save_sessions_csv(path))
                    .map_err(io_err)
            }
        }
    };
}

simulation_class!(
    DiscreteEventSimulation,
    CoreDiscrete,
    false,
    "Event-driven simulation. Fast, but ignores `site_max_power_kw`."
);
simulation_class!(
    TimeStepSimulation,
    CoreTimeStep,
    true,
    "One-second time-step simulation. Enforces `site_max_power_kw`."
);

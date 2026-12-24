use pyo3::prelude::*;

mod arrivals;
mod charge_profile;
mod connector;
mod error;
mod evse;
mod rng;
mod session;
mod simulation;
mod validate;
mod vehicle;

#[pymodule]
fn _core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<charge_profile::ChargeProfile>()?;
    m.add_class::<charge_profile::ChargeProfileList>()?;
    m.add_class::<vehicle::Vehicle>()?;
    m.add_class::<vehicle::VehicleList>()?;
    m.add_class::<vehicle::VehicleSampler>()?;
    m.add_class::<arrivals::ArrivalSampler>()?;
    m.add_class::<evse::Charger>()?;
    m.add_class::<evse::Site>()?;
    m.add_class::<session::Session>()?;
    m.add_class::<simulation::DiscreteEventSimulation>()?;
    m.add_class::<simulation::TimeStepSimulation>()?;
    Ok(())
}

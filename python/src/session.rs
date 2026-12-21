use charging_sim_2::session::Session as CoreSession;
use pyo3::prelude::*;
use uuid::Uuid;

use crate::connector::connector_name;

/// One vehicle's outcome: charged, reneged (left the queue) or balked.
/// Charging fields are `None` for reneged and balked sessions.
#[pyclass(frozen, get_all, module = "charging_sim_2")]
pub struct Session {
    vehicle: String,
    vehicle_id: Uuid,
    charge_profile: String,
    charge_profile_id: Uuid,
    charger: Option<String>,
    charger_id: Option<Uuid>,
    connector: Option<&'static str>,
    arrival_time: u64,
    plugin_time: Option<u64>,
    unplug_time: Option<u64>,
    wait_duration_s: u64,
    reneged: bool,
    balked: bool,
    charge_duration_s: Option<f64>,
    idle_duration_s: Option<f64>,
    peak_power_kw: Option<f64>,
    energy_kwh: Option<f64>,
    start_soc: f64,
    end_soc: Option<f64>,
}

impl From<&CoreSession> for Session {
    fn from(s: &CoreSession) -> Self {
        Self {
            vehicle: s.vehicle.clone(),
            vehicle_id: s.vehicle_id,
            charge_profile: s.charge_profile.clone(),
            charge_profile_id: s.charge_profile_id,
            charger: s.charger.clone(),
            charger_id: s.charger_id,
            connector: s.connector.map(connector_name),
            arrival_time: s.arrival_time,
            plugin_time: s.plugin_time,
            unplug_time: s.unplug_time,
            wait_duration_s: s.wait_duration_s,
            reneged: s.reneged,
            balked: s.balked,
            charge_duration_s: s.charge_duration_s,
            idle_duration_s: s.idle_duration_s,
            peak_power_kw: s.peak_power_kw,
            energy_kwh: s.energy_kwh,
            start_soc: s.start_soc,
            end_soc: s.end_soc,
        }
    }
}

#[pymethods]
impl Session {
    fn __repr__(&self) -> String {
        let status = if self.reneged {
            "reneged"
        } else if self.balked {
            "balked"
        } else {
            "charged"
        };
        format!(
            "Session(vehicle={:?}, status={status}, arrival_time={}, charger={}, energy_kwh={})",
            self.vehicle,
            self.arrival_time,
            self.charger.as_deref().unwrap_or("None"),
            self.energy_kwh
                .map_or("None".to_string(), |e| format!("{e:.2}")),
        )
    }
}

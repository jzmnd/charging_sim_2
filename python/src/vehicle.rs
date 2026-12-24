use charging_sim_2::containers::VehicleList as CoreVehicleList;
use charging_sim_2::ev::Vehicle as CoreVehicle;
use charging_sim_2::ev::vehicle::VehicleBuilder;
use pyo3::prelude::*;
use std::collections::HashSet;
use uuid::Uuid;

use crate::connector::{connector_name, parse_connectors};
use crate::error::value_err;
use crate::rng::make_rng;
use crate::validate;

/// Vehicle parameters shared by `Vehicle` and `VehicleSampler`.
/// Anything left as `None` is sampled by the core library at build time.
#[derive(Clone, Default)]
struct VehicleParams {
    soc_start: Option<f64>,
    soc_target: Option<f64>,
    avg_start_soc: Option<f64>,
    avg_target_soc: Option<f64>,
    soc_kappa_start: Option<f64>,
    soc_kappa_target: Option<f64>,
    charge_profile_id: Option<Uuid>,
    charge_profile_ids: Option<Vec<Uuid>>,
    charge_profile_weights: Option<Vec<f64>>,
    idle_duration_s: Option<f64>,
    avg_idle_duration_s: Option<f64>,
    idle_duration_shape: Option<f64>,
    max_wait_s: Option<u64>,
    max_queue_length: Option<usize>,
    connectors: Vec<String>,
}

impl VehicleParams {
    fn validate(&self) -> PyResult<()> {
        if let Some(v) = self.soc_start {
            validate::soc("soc_start", v)?;
        }
        if let Some(v) = self.soc_target {
            validate::soc("soc_target", v)?;
        }
        if let (Some(start), Some(target)) = (self.soc_start, self.soc_target)
            && start >= target
        {
            return Err(value_err(format!(
                "soc_start ({start}) must be less than soc_target ({target})"
            )));
        }
        if let Some(weights) = &self.charge_profile_weights {
            let num_ids = self.charge_profile_ids.as_ref().map(Vec::len);
            if num_ids != Some(weights.len()) {
                return Err(value_err(
                    "charge_profile_weights needs one weight for each of charge_profile_ids",
                ));
            }
            let valid = weights.iter().all(|w| w.is_finite() && *w >= 0.0)
                && weights.iter().sum::<f64>() > 0.0;
            if !valid {
                return Err(value_err(
                    "charge_profile_weights must be finite, non-negative and not all zero",
                ));
            }
        }
        Ok(())
    }

    fn configure(&self, builder: &mut VehicleBuilder<'_>) -> PyResult<()> {
        if let Some(v) = self.soc_start {
            builder.soc_start(v);
        }
        if let Some(v) = self.soc_target {
            builder.soc_target(v);
        }
        if let Some(v) = self.avg_start_soc {
            builder.avg_start_soc(v);
        }
        if let Some(v) = self.avg_target_soc {
            builder.avg_target_soc(v);
        }
        if let Some(v) = self.soc_kappa_start {
            builder.soc_kappa_start(v);
        }
        if let Some(v) = self.soc_kappa_target {
            builder.soc_kappa_target(v);
        }
        if let Some(v) = self.charge_profile_id {
            builder.charge_profile_id(v);
        }
        if let Some(v) = &self.charge_profile_ids {
            builder.charge_profile_ids(v);
        }
        if let Some(v) = &self.charge_profile_weights {
            builder.charge_profile_weights(v);
        }
        if let Some(v) = self.idle_duration_s {
            builder.idle_duration_s(v);
        }
        if let Some(v) = self.avg_idle_duration_s {
            builder.avg_idle_duration_s(v);
        }
        if let Some(v) = self.idle_duration_shape {
            builder.idle_duration_shape(v);
        }
        if let Some(v) = self.max_wait_s {
            builder.max_wait_s(v);
        }
        if let Some(v) = self.max_queue_length {
            builder.max_queue_length(v);
        }
        for connector in parse_connectors(&self.connectors)? {
            builder.add_connector(connector);
        }
        Ok(())
    }
}

#[pyclass(frozen, module = "charging_sim_2")]
#[derive(Clone)]
pub struct Vehicle {
    pub(crate) inner: CoreVehicle,
}

#[pymethods]
impl Vehicle {
    /// Create a vehicle. Unset SOCs, idle duration and charge profile are
    /// sampled; `charge_profile_id` or `charge_profile_ids` is required.
    #[new]
    #[pyo3(signature = (
        name, *, charge_profile_id=None, charge_profile_ids=None, charge_profile_weights=None,
        soc_start=None, soc_target=None, avg_start_soc=None, avg_target_soc=None,
        soc_kappa_start=None, soc_kappa_target=None, arrival_time=0,
        idle_duration_s=None, avg_idle_duration_s=None, idle_duration_shape=None,
        max_wait_s=None, max_queue_length=None, connectors=Vec::new(), seed=None,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        name: &str,
        charge_profile_id: Option<Uuid>,
        charge_profile_ids: Option<Vec<Uuid>>,
        charge_profile_weights: Option<Vec<f64>>,
        soc_start: Option<f64>,
        soc_target: Option<f64>,
        avg_start_soc: Option<f64>,
        avg_target_soc: Option<f64>,
        soc_kappa_start: Option<f64>,
        soc_kappa_target: Option<f64>,
        arrival_time: u64,
        idle_duration_s: Option<f64>,
        avg_idle_duration_s: Option<f64>,
        idle_duration_shape: Option<f64>,
        max_wait_s: Option<u64>,
        max_queue_length: Option<usize>,
        connectors: Vec<String>,
        seed: Option<u64>,
    ) -> PyResult<Self> {
        let params = VehicleParams {
            soc_start,
            soc_target,
            avg_start_soc,
            avg_target_soc,
            soc_kappa_start,
            soc_kappa_target,
            charge_profile_id,
            charge_profile_ids,
            charge_profile_weights,
            idle_duration_s,
            avg_idle_duration_s,
            idle_duration_shape,
            max_wait_s,
            max_queue_length,
            connectors,
        };
        params.validate()?;
        let mut rng = make_rng(seed);
        let mut builder = CoreVehicle::builder();
        params.configure(&mut builder)?;
        let inner = builder
            .arrival_time(arrival_time)
            .rng(&mut rng)
            .build(name)
            .map_err(value_err)?;
        Ok(Self { inner })
    }

    #[getter]
    fn id(&self) -> Uuid {
        self.inner.id
    }

    #[getter]
    fn name(&self) -> &str {
        &self.inner.name
    }

    #[getter]
    fn soc_start(&self) -> f64 {
        self.inner.soc_start
    }

    #[getter]
    fn soc_target(&self) -> f64 {
        self.inner.soc_target
    }

    #[getter]
    fn charge_profile_id(&self) -> Uuid {
        self.inner.charge_profile_id
    }

    #[getter]
    fn arrival_time(&self) -> u64 {
        self.inner.arrival_time
    }

    #[getter]
    fn idle_duration_s(&self) -> f64 {
        self.inner.idle_duration_s
    }

    #[getter]
    fn max_wait_s(&self) -> u64 {
        self.inner.max_wait_s
    }

    #[getter]
    fn max_queue_length(&self) -> usize {
        self.inner.max_queue_length
    }

    #[getter]
    fn connectors(&self) -> Vec<&'static str> {
        self.inner
            .connectors
            .iter()
            .map(|c| connector_name(*c))
            .collect()
    }

    fn __repr__(&self) -> String {
        format!(
            "Vehicle(name={:?}, soc_start={:.3}, soc_target={:.3}, arrival_time={})",
            self.inner.name, self.inner.soc_start, self.inner.soc_target, self.inner.arrival_time
        )
    }
}

#[pyclass(frozen, module = "charging_sim_2")]
#[derive(Clone)]
pub struct VehicleList {
    pub(crate) inner: CoreVehicleList,
    pub(crate) charge_profile_ids: HashSet<Uuid>,
}

impl VehicleList {
    fn from_core(vehicles: Vec<CoreVehicle>) -> Self {
        let charge_profile_ids = vehicles.iter().map(|v| v.charge_profile_id).collect();
        Self {
            inner: CoreVehicleList::new(vehicles),
            charge_profile_ids,
        }
    }
}

#[pymethods]
impl VehicleList {
    #[new]
    fn new(vehicles: Vec<PyRef<'_, Vehicle>>) -> PyResult<Self> {
        let mut seen = HashSet::new();
        if let Some(dup) = vehicles.iter().find(|v| !seen.insert(v.inner.id)) {
            return Err(value_err(format!(
                "Vehicle `{}` appears more than once in the list; create a separate Vehicle for each",
                dup.inner.name
            )));
        }
        let vehicles = vehicles.iter().map(|v| v.inner.clone()).collect();
        Ok(Self::from_core(vehicles))
    }

    fn __len__(&self) -> usize {
        self.inner.num_vehicles()
    }
}

/// Generates many vehicles from one set of (partly random) vehicle parameters.
#[pyclass(frozen, module = "charging_sim_2")]
pub struct VehicleSampler {
    params: VehicleParams,
}

#[pymethods]
impl VehicleSampler {
    #[new]
    #[pyo3(signature = (
        *, charge_profile_id=None, charge_profile_ids=None, charge_profile_weights=None,
        soc_start=None, soc_target=None, avg_start_soc=None, avg_target_soc=None,
        soc_kappa_start=None, soc_kappa_target=None,
        idle_duration_s=None, avg_idle_duration_s=None, idle_duration_shape=None,
        max_wait_s=None, max_queue_length=None, connectors=Vec::new(),
    ))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        charge_profile_id: Option<Uuid>,
        charge_profile_ids: Option<Vec<Uuid>>,
        charge_profile_weights: Option<Vec<f64>>,
        soc_start: Option<f64>,
        soc_target: Option<f64>,
        avg_start_soc: Option<f64>,
        avg_target_soc: Option<f64>,
        soc_kappa_start: Option<f64>,
        soc_kappa_target: Option<f64>,
        idle_duration_s: Option<f64>,
        avg_idle_duration_s: Option<f64>,
        idle_duration_shape: Option<f64>,
        max_wait_s: Option<u64>,
        max_queue_length: Option<usize>,
        connectors: Vec<String>,
    ) -> PyResult<Self> {
        let params = VehicleParams {
            soc_start,
            soc_target,
            avg_start_soc,
            avg_target_soc,
            soc_kappa_start,
            soc_kappa_target,
            charge_profile_id,
            charge_profile_ids,
            charge_profile_weights,
            idle_duration_s,
            avg_idle_duration_s,
            idle_duration_shape,
            max_wait_s,
            max_queue_length,
            connectors,
        };
        params.validate()?;
        Ok(Self { params })
    }

    /// Build one vehicle per arrival time, named `{name_prefix}{index:05}`.
    #[pyo3(signature = (arrival_times, *, name_prefix="v", seed=None))]
    fn sample(
        &self,
        py: Python<'_>,
        arrival_times: Vec<u64>,
        name_prefix: &str,
        seed: Option<u64>,
    ) -> PyResult<VehicleList> {
        let params = &self.params;
        let vehicles = py.detach(|| -> PyResult<Vec<CoreVehicle>> {
            let mut rng = make_rng(seed);
            let mut builder = CoreVehicle::builder();
            params.configure(&mut builder)?;
            builder.rng(&mut rng);
            arrival_times
                .iter()
                .enumerate()
                .map(|(i, &time)| {
                    builder
                        .arrival_time(time)
                        .build(&format!("{name_prefix}{i:05}"))
                        .map_err(value_err)
                })
                .collect()
        })?;
        Ok(VehicleList::from_core(vehicles))
    }
}

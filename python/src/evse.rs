use charging_sim_2::evse::{Charger as CoreCharger, Site as CoreSite};
use charging_sim_2::geo::Coords;
use pyo3::prelude::*;
use std::collections::HashSet;
use uuid::Uuid;

use crate::connector::{connector_name, parse_connectors};
use crate::error::value_err;
use crate::validate;

#[pyclass(frozen, module = "charging_sim_2")]
#[derive(Clone)]
pub struct Charger {
    inner: CoreCharger,
}

#[pymethods]
impl Charger {
    #[new]
    #[pyo3(signature = (name, *, max_power_kw=None, max_current_a=None, voltage=None, connectors=Vec::new()))]
    fn new(
        name: &str,
        max_power_kw: Option<f64>,
        max_current_a: Option<f64>,
        voltage: Option<f64>,
        connectors: Vec<String>,
    ) -> PyResult<Self> {
        for (field, value) in [
            ("max_power_kw", max_power_kw),
            ("max_current_a", max_current_a),
            ("voltage", voltage),
        ] {
            if let Some(v) = value {
                validate::positive(field, v)?;
            }
        }
        let mut builder = CoreCharger::builder();
        if let Some(v) = max_power_kw {
            builder.max_power_kw(v);
        }
        if let Some(v) = max_current_a {
            builder.max_current_a(v);
        }
        if let Some(v) = voltage {
            builder.voltage(v);
        }
        for connector in parse_connectors(&connectors)? {
            builder.add_connector(connector);
        }
        Ok(Self {
            inner: builder.build(name),
        })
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
    fn max_power_kw(&self) -> f64 {
        self.inner.max_power_kw
    }

    #[getter]
    fn max_current_a(&self) -> f64 {
        self.inner.max_current_a
    }

    #[getter]
    fn voltage(&self) -> f64 {
        self.inner.voltage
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
            "Charger(name={:?}, max_power_kw={})",
            self.inner.name, self.inner.max_power_kw
        )
    }
}

#[pyclass(frozen, module = "charging_sim_2")]
#[derive(Clone)]
pub struct Site {
    pub(crate) inner: CoreSite,
}

#[pymethods]
impl Site {
    #[new]
    #[pyo3(signature = (name, chargers, latitude, longitude, *, site_max_power_kw=None))]
    fn new(
        name: &str,
        chargers: Vec<PyRef<'_, Charger>>,
        latitude: f64,
        longitude: f64,
        site_max_power_kw: Option<f64>,
    ) -> PyResult<Self> {
        let coordinates = Coords::try_new(latitude, longitude).map_err(value_err)?;
        let chargers: Vec<CoreCharger> = chargers.iter().map(|c| c.inner.clone()).collect();
        let mut seen = HashSet::new();
        if let Some(dup) = chargers.iter().find(|c| !seen.insert(c.id)) {
            return Err(value_err(format!(
                "Charger `{}` appears more than once in the site; create a separate Charger for each",
                dup.name
            )));
        }
        let mut inner = CoreSite::new(name, chargers, coordinates);
        if let Some(v) = site_max_power_kw {
            validate::positive("site_max_power_kw", v)?;
            inner.site_max_power_kw(v);
        }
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
    fn site_max_power_kw(&self) -> Option<f64> {
        self.inner.site_max_power_kw
    }

    fn __len__(&self) -> usize {
        self.inner.num_chargers()
    }
}

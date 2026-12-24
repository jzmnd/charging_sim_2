use charging_sim_2::containers::ChargeProfileList as CoreChargeProfileList;
use charging_sim_2::ev::ChargeProfile as CoreChargeProfile;
use charging_sim_2::ev::charge_profile::ChargeProfileRecord;
use pyo3::prelude::*;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use uuid::Uuid;

use crate::error::{io_err, value_err};
use crate::validate;

#[pyclass(frozen, module = "charging_sim_2")]
#[derive(Clone)]
pub struct ChargeProfile {
    pub(crate) inner: CoreChargeProfile,
}

#[pymethods]
impl ChargeProfile {
    /// Create a charge profile from `(soc, power_kw)` pairs.
    #[new]
    fn new(name: &str, data: Vec<(f64, f64)>, battery_capacity_kwh: f64) -> PyResult<Self> {
        Self::from_pairs(name, data, battery_capacity_kwh)
    }

    /// Load a charge profile from a CSV file with `soc` and `power` columns.
    #[staticmethod]
    fn from_file(name: &str, path: PathBuf, battery_capacity_kwh: f64) -> PyResult<Self> {
        Self::from_pairs(name, read_soc_power_csv(&path)?, battery_capacity_kwh)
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
    fn battery_capacity_kwh(&self) -> f64 {
        self.inner.battery_capacity_kwh
    }

    fn __repr__(&self) -> String {
        format!(
            "ChargeProfile(name={:?}, battery_capacity_kwh={})",
            self.inner.name, self.inner.battery_capacity_kwh
        )
    }
}

impl ChargeProfile {
    fn from_pairs(name: &str, data: Vec<(f64, f64)>, battery_capacity_kwh: f64) -> PyResult<Self> {
        if data.is_empty() {
            return Err(value_err("Charge profile data should not be empty"));
        }
        validate::positive("battery_capacity_kwh", battery_capacity_kwh)?;
        for &(soc, power) in &data {
            validate::soc("Charge profile soc", soc)?;
            validate::positive("Charge profile power", power)?;
        }
        let records = data
            .into_iter()
            .map(|(soc, power)| ChargeProfileRecord { soc, power })
            .collect();
        Ok(Self {
            inner: CoreChargeProfile::new(name, records, battery_capacity_kwh),
        })
    }
}

/// Read `(soc, power)` rows from a CSV with `soc` and `power` columns.
/// I/O failures are `OSError`; malformed content is `ValueError`.
fn read_soc_power_csv(path: &Path) -> PyResult<Vec<(f64, f64)>> {
    let csv_err = |e: csv::Error| {
        if e.is_io_error() {
            io_err(e)
        } else {
            value_err(e)
        }
    };
    let mut reader = csv::Reader::from_path(path).map_err(csv_err)?;
    let headers = reader.headers().map_err(csv_err)?.clone();
    let column = |name: &str| {
        headers
            .iter()
            .position(|h| h.trim() == name)
            .ok_or_else(|| value_err(format!("Missing `{name}` column in {}", path.display())))
    };
    let (soc_idx, power_idx) = (column("soc")?, column("power")?);

    let parse = |record: &csv::StringRecord, idx: usize| -> PyResult<f64> {
        record
            .get(idx)
            .and_then(|v| v.trim().parse().ok())
            .ok_or_else(|| value_err(format!("Invalid number in {}: {record:?}", path.display())))
    };
    reader
        .records()
        .map(|record| {
            let record = record.map_err(csv_err)?;
            Ok((parse(&record, soc_idx)?, parse(&record, power_idx)?))
        })
        .collect()
}

#[pyclass(frozen, module = "charging_sim_2")]
#[derive(Clone)]
pub struct ChargeProfileList {
    pub(crate) inner: CoreChargeProfileList,
}

#[pymethods]
impl ChargeProfileList {
    #[new]
    fn new(profiles: Vec<PyRef<'_, ChargeProfile>>) -> PyResult<Self> {
        let mut seen = HashSet::new();
        if let Some(dup) = profiles.iter().find(|p| !seen.insert(p.inner.id)) {
            return Err(value_err(format!(
                "Charge profile `{}` appears more than once in the list",
                dup.inner.name
            )));
        }
        let profiles = profiles.iter().map(|p| p.inner.clone()).collect();
        Ok(Self {
            inner: CoreChargeProfileList::new(profiles),
        })
    }

    fn get_id_by_name(&self, name: &str) -> PyResult<Uuid> {
        self.inner.get_id_by_name(name).map_err(value_err)
    }

    fn all_ids(&self) -> Vec<Uuid> {
        self.inner.all_ids()
    }

    fn __len__(&self) -> usize {
        self.inner.all_ids().len()
    }
}

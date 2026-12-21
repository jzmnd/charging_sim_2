use charging_sim_2::evse::ConnectorType;
use pyo3::PyResult;

use crate::error::value_err;

pub fn parse_connector(name: &str) -> PyResult<ConnectorType> {
    match name {
        "CCS1" => Ok(ConnectorType::Ccs1),
        "CCS2" => Ok(ConnectorType::Ccs2),
        "CHAdeMO" => Ok(ConnectorType::Chademo),
        "GB-T" => Ok(ConnectorType::Gbt),
        "NACS" => Ok(ConnectorType::Nacs),
        other => Err(value_err(format!(
            "Unknown connector type `{other}`; expected one of CCS1, CCS2, CHAdeMO, GB-T, NACS"
        ))),
    }
}

pub fn connector_name(connector: ConnectorType) -> &'static str {
    match connector {
        ConnectorType::Ccs1 => "CCS1",
        ConnectorType::Ccs2 => "CCS2",
        ConnectorType::Chademo => "CHAdeMO",
        ConnectorType::Gbt => "GB-T",
        ConnectorType::Nacs => "NACS",
    }
}

pub fn parse_connectors(names: &[String]) -> PyResult<Vec<ConnectorType>> {
    names.iter().map(|n| parse_connector(n)).collect()
}

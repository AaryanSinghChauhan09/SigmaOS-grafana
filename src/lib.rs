#![forbid(unsafe_code)]
//! SigmaOS Grafana integration: dashboard and datasource provisioning.

use thiserror::Error;
use serde::{Deserialize, Serialize};

#[derive(Debug, Error)]
pub enum GrafanaError {
    #[error("dashboard not found: {0}")]
    DashboardNotFound(String),
    #[error("datasource error: {0}")]
    DatasourceError(String),
    #[error("invalid config: {0}")]
    InvalidConfig(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DatasourceType {
    Prometheus,
    Loki,
    Postgres,
    InfluxDB,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Datasource {
    pub name: String,
    pub ds_type: DatasourceType,
    pub url: String,
    pub is_default: bool,
}

impl Datasource {
    pub fn new(name: &str, ds_type: DatasourceType, url: &str) -> Result<Self, GrafanaError> {
        if url.is_empty() { return Err(GrafanaError::InvalidConfig("url cannot be empty".into())); }
        Ok(Self { name: name.to_string(), ds_type, url: url.to_string(), is_default: false })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dashboard {
    pub uid: String,
    pub title: String,
    pub panels: Vec<String>,
    pub folder: String,
}

impl Dashboard {
    pub fn new(uid: &str, title: &str, folder: &str) -> Self {
        Self { uid: uid.to_string(), title: title.to_string(), panels: Vec::new(), folder: folder.to_string() }
    }
    pub fn add_panel(&mut self, panel: &str) { self.panels.push(panel.to_string()); }
}

pub struct GrafanaManager {
    datasources: Vec<Datasource>,
    dashboards: Vec<Dashboard>,
}

impl GrafanaManager {
    pub fn new() -> Self { Self { datasources: Vec::new(), dashboards: Vec::new() } }
    pub fn add_datasource(&mut self, ds: Datasource) { self.datasources.push(ds); }
    pub fn add_dashboard(&mut self, d: Dashboard) { self.dashboards.push(d); }
    pub fn get_dashboard(&self, uid: &str) -> Result<&Dashboard, GrafanaError> {
        self.dashboards.iter().find(|d| d.uid == uid)
            .ok_or_else(|| GrafanaError::DashboardNotFound(uid.to_string()))
    }
    pub fn list_datasources(&self) -> &[Datasource] { &self.datasources }
    pub fn list_dashboards(&self) -> &[Dashboard] { &self.dashboards }
}

impl Default for GrafanaManager { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_datasource_aaa() {
        // Arrange
        let mut mgr = GrafanaManager::new();
        let ds = Datasource::new("prometheus", DatasourceType::Prometheus, "http://localhost:9090").unwrap();
        // Act
        mgr.add_datasource(ds);
        // Assert
        assert_eq!(mgr.list_datasources().len(), 1);
        assert_eq!(mgr.list_datasources()[0].name, "prometheus");
    }
    #[test]
    fn test_dashboard_panel_aaa() {
        // Arrange
        let mut d = Dashboard::new("cpu-dash", "CPU Overview", "Infrastructure");
        // Act
        d.add_panel("CPU Usage %");
        d.add_panel("Load Average");
        // Assert
        assert_eq!(d.panels.len(), 2);
    }
    #[test]
    fn test_dashboard_not_found_aaa() {
        // Arrange
        let mgr = GrafanaManager::new();
        // Act
        let result = mgr.get_dashboard("missing-uid");
        // Assert
        assert!(matches!(result, Err(GrafanaError::DashboardNotFound(_))));
    }
    #[test]
    fn test_invalid_datasource_url_aaa() {
        // Arrange / Act
        let result = Datasource::new("bad", DatasourceType::Loki, "");
        // Assert
        assert!(matches!(result, Err(GrafanaError::InvalidConfig(_))));
    }
}

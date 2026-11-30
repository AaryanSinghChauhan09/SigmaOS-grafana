#![forbid(unsafe_code)]
//! SigmaOS Grafana integration: dashboard and datasource provisioning.

use serde::{Deserialize, Serialize};
use thiserror::Error;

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
        if url.is_empty() {
            return Err(GrafanaError::InvalidConfig("url cannot be empty".into()));
        }
        Ok(Self {
            name: name.to_string(),
            ds_type,
            url: url.to_string(),
            is_default: false,
        })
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
        Self {
            uid: uid.to_string(),
            title: title.to_string(),
            panels: Vec::new(),
            folder: folder.to_string(),
        }
    }
    pub fn add_panel(&mut self, panel: &str) {
        self.panels.push(panel.to_string());
    }
}

pub struct GrafanaManager {
    datasources: Vec<Datasource>,
    dashboards: Vec<Dashboard>,
}

impl GrafanaManager {
    pub fn new() -> Self {
        Self {
            datasources: Vec::new(),
            dashboards: Vec::new(),
        }
    }
    pub fn add_datasource(&mut self, ds: Datasource) {
        self.datasources.push(ds);
    }
    pub fn add_dashboard(&mut self, d: Dashboard) {
        self.dashboards.push(d);
    }
    pub fn get_dashboard(&self, uid: &str) -> Result<&Dashboard, GrafanaError> {
        self.dashboards
            .iter()
            .find(|d| d.uid == uid)
            .ok_or_else(|| GrafanaError::DashboardNotFound(uid.to_string()))
    }
    pub fn list_datasources(&self) -> &[Datasource] {
        &self.datasources
    }
    pub fn list_dashboards(&self) -> &[Dashboard] {
        &self.dashboards
    }
}

impl Default for GrafanaManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_datasource_aaa() {
        // Arrange
        let mut mgr = GrafanaManager::new();
        let ds = Datasource::new(
            "prometheus",
            DatasourceType::Prometheus,
            "http://localhost:9090",
        )
        .unwrap();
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

    #[test]
    fn test_add_dashboard_and_get_aaa() {
        // Arrange
        let mut mgr = GrafanaManager::new();
        let mut d = Dashboard::new("dash-1", "Overview", "General");
        d.add_panel("Requests/sec");
        // Act
        mgr.add_dashboard(d);
        let got = mgr.get_dashboard("dash-1").unwrap();
        // Assert
        assert_eq!(got.title, "Overview");
        assert_eq!(got.panels.len(), 1);
        assert_eq!(got.folder, "General");
    }

    #[test]
    fn test_list_dashboards_aaa() {
        // Arrange
        let mut mgr = GrafanaManager::new();
        mgr.add_dashboard(Dashboard::new("d1", "One", "F"));
        mgr.add_dashboard(Dashboard::new("d2", "Two", "F"));
        // Act / Assert
        assert_eq!(mgr.list_dashboards().len(), 2);
    }

    #[test]
    fn test_all_datasource_types_accepted_aaa() {
        // Arrange / Act / Assert
        for t in [
            DatasourceType::Prometheus,
            DatasourceType::Loki,
            DatasourceType::Postgres,
            DatasourceType::InfluxDB,
        ] {
            let ds = Datasource::new("ds", t, "http://x").unwrap();
            assert!(!ds.is_default);
        }
    }

    #[test]
    fn test_dashboard_fields_defaults_aaa() {
        // Arrange / Act
        let d = Dashboard::new("uid", "Title", "Folder");
        // Assert
        assert!(d.panels.is_empty());
        assert_eq!(d.uid, "uid");
        assert_eq!(d.folder, "Folder");
    }

    #[test]
    fn test_datasource_fields_preserved_aaa() {
        // Arrange / Act
        let ds =
            Datasource::new("prom", DatasourceType::Prometheus, "http://localhost:9090").unwrap();
        // Assert
        assert_eq!(ds.name, "prom");
        assert_eq!(ds.url, "http://localhost:9090");
        assert_eq!(ds.ds_type, DatasourceType::Prometheus);
    }
}

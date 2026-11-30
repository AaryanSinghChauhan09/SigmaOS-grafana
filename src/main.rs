//! sigmaos-grafana — SigmaOS dashboard/datasource registry CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_grafana::{Dashboard, Datasource, DatasourceType, GrafanaManager}`.
//! State persists as JSON under `$XDG_STATE_HOME/sigmaos/grafana.json`.

use serde::{Deserialize, Serialize};
use sigmaos_grafana::{Dashboard, Datasource, DatasourceType, GrafanaManager};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

#[derive(Serialize, Deserialize, Default)]
struct State {
    datasources: Vec<Datasource>,
    dashboards: Vec<Dashboard>,
}

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/grafana.json")
}

fn load() -> State {
    fs::read_to_string(state_path())
        .ok()
        .and_then(|t| serde_json::from_str::<State>(&t).ok())
        .unwrap_or_default()
}

fn save(s: &State) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn manager(s: &State) -> GrafanaManager {
    let mut m = GrafanaManager::new();
    for d in &s.datasources {
        m.add_datasource(d.clone());
    }
    for d in &s.dashboards {
        m.add_dashboard(d.clone());
    }
    m
}

fn parse_type(s: &str) -> Result<DatasourceType, String> {
    match s.to_lowercase().as_str() {
        "prometheus" => Ok(DatasourceType::Prometheus),
        "loki" => Ok(DatasourceType::Loki),
        "postgres" | "postgresql" => Ok(DatasourceType::Postgres),
        "influxdb" | "influx" => Ok(DatasourceType::InfluxDB),
        other => Err(format!("unknown datasource type '{other}'")),
    }
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-grafana <command> [args]");
    eprintln!("commands:");
    eprintln!("  datasource add <name> <type> <url>");
    eprintln!("  datasources");
    eprintln!("  dashboard add <uid> <title> <folder>");
    eprintln!("  panel add <uid> <panel-name>");
    eprintln!("  dashboard get <uid>");
    eprintln!("  dashboards");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut state = load();
    let result: Result<(), String> = (|| {
        match (args[0].as_str(), args.get(1).map(String::as_str)) {
            ("datasource", Some("add")) => {
                if args.len() != 5 {
                    return Err("usage: sigmaos-grafana datasource add <name> <type> <url>".into());
                }
                let ds = Datasource::new(&args[2], parse_type(&args[3])?, &args[4])
                    .map_err(|e| e.to_string())?;
                state.datasources.retain(|d| d.name != ds.name);
                state.datasources.push(ds);
                save(&state)?;
                println!("datasource '{}' added", args[2]);
            }
            ("datasources", _) => {
                for d in manager(&state).list_datasources() {
                    println!(
                        "{} [{}] {}{}",
                        d.name,
                        format!("{:?}", d.ds_type).to_lowercase(),
                        d.url,
                        if d.is_default { " [default]" } else { "" }
                    );
                }
            }
            ("dashboard", Some("add")) => {
                if args.len() != 5 {
                    return Err(
                        "usage: sigmaos-grafana dashboard add <uid> <title> <folder>".into(),
                    );
                }
                state.dashboards.retain(|d| d.uid != args[2]);
                state
                    .dashboards
                    .push(Dashboard::new(&args[2], &args[3], &args[4]));
                save(&state)?;
                println!("dashboard '{}' added", args[2]);
            }
            ("panel", Some("add")) => {
                if args.len() != 4 {
                    return Err("usage: sigmaos-grafana panel add <uid> <panel-name>".into());
                }
                let d = state
                    .dashboards
                    .iter_mut()
                    .find(|d| d.uid == args[2])
                    .ok_or_else(|| format!("dashboard '{}' not found", args[2]))?;
                d.add_panel(&args[3]);
                save(&state)?;
                println!("panel '{}' added to '{}'", args[3], args[2]);
            }
            ("dashboard", Some("get")) => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-grafana dashboard get <uid>".into());
                }
                let m = manager(&state);
                let d = m.get_dashboard(&args[2]).map_err(|e| e.to_string())?;
                println!("uid: {}", d.uid);
                println!("title: {}", d.title);
                println!("folder: {}", d.folder);
                println!("panels: {}", d.panels.len());
                for p in &d.panels {
                    println!("  - {p}");
                }
            }
            ("dashboards", _) => {
                for d in manager(&state).list_dashboards() {
                    println!(
                        "{} [{}] {} ({} panels)",
                        d.uid,
                        d.folder,
                        d.title,
                        d.panels.len()
                    );
                }
            }
            (other, _) => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-grafana: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}

#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigmaos-grafana", about = "SigmaOS Grafana manager")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List }
fn main() { let _cli = Cli::parse(); println!("SigmaOS Grafana: no dashboards configured."); }

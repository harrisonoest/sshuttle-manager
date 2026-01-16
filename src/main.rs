//! SSHuttle Manager - CLI and TUI for managing sshuttle VPN connections.

mod config;
mod process;
mod tui;

use clap::{Parser, Subcommand};
use colored::Colorize;

#[derive(Parser)]
#[command(name = "sshuttle-manager", about = "Manage sshuttle VPN connections")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new tunnel configuration
    Add {
        name: String,
        host: String,
        #[arg(required = true)]
        subnets: Vec<String>,
        #[arg(long)]
        user: Option<String>,
        #[arg(long)]
        port: Option<u16>,
    },
    /// List saved configurations
    #[command(alias = "ls")]
    List,
    /// Delete a configuration
    #[command(alias = "rm")]
    Delete { name: String },
    /// Start a tunnel
    Start { name: String },
    /// Stop a tunnel
    Stop { name: String },
    /// Stop all active tunnels
    StopAll,
    /// List active tunnels
    #[command(alias = "status")]
    Active,
    /// Manage tunnel groups
    Group {
        #[command(subcommand)]
        cmd: GroupCommands,
    },
}

#[derive(Subcommand)]
enum GroupCommands {
    /// Create a group
    Add {
        name: String,
        #[arg(required = true)]
        tunnels: Vec<String>,
    },
    /// Start a group
    Start { name: String },
    /// Stop a group
    Stop { name: String },
    /// List groups
    List,
}

fn success(msg: &str) {
    println!("{} {}", "✓".green(), msg);
}

fn error(msg: &str) {
    eprintln!("{} {}", "✗".red(), msg);
}

fn info(msg: &str) {
    println!("{}", msg.cyan());
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let mut cfg = config::load()?;

    match cli.command {
        None => {
            tui::run(cfg)?;
        }
        Some(Commands::Add {
            name,
            host,
            subnets,
            user,
            port,
        }) => {
            cfg.tunnels.insert(
                name.clone(),
                config::TunnelConfig {
                    host,
                    subnets,
                    user,
                    port,
                    extra_args: None,
                },
            );
            config::save(&cfg)?;
            success(&format!("Configuration '{}' saved", name));
        }
        Some(Commands::List) => {
            if cfg.tunnels.is_empty() {
                info("No configurations saved");
            } else {
                println!("\n{}", "Saved Configurations:".bold());
                println!("{}", "-".repeat(60));
                for (name, t) in &cfg.tunnels {
                    let user = t.user.as_deref().unwrap_or("current");
                    let port = t.port.unwrap_or(22);
                    let status = if process::is_tunnel_active(name, &cfg) {
                        "[ACTIVE]".green().to_string()
                    } else {
                        "[stopped]".dimmed().to_string()
                    };
                    println!("\n{} {}", name.cyan(), status);
                    println!("  Connection: {}@{}:{}", user, t.host, port);
                    println!("  Subnets: {}", t.subnets.join(", "));
                }
            }
        }
        Some(Commands::Delete { name }) => {
            if cfg.tunnels.remove(&name).is_some() {
                config::save(&cfg)?;
                success(&format!("Configuration '{}' deleted", name));
            } else {
                error(&format!("Configuration '{}' not found", name));
            }
        }
        Some(Commands::Start { name }) => {
            let Some(tunnel) = cfg.tunnels.get(&name) else {
                error(&format!("Configuration '{}' not found", name));
                return Ok(());
            };
            if process::is_tunnel_active(&name, &cfg) {
                error(&format!("Tunnel '{}' is already running", name));
                return Ok(());
            }
            info(&format!("Starting tunnel '{}'...", name));
            process::start_tunnel(&name, tunnel)?;
            success(&format!("Tunnel '{}' started", name));
        }
        Some(Commands::Stop { name }) => {
            if !process::is_tunnel_active(&name, &cfg) {
                error(&format!("Tunnel '{}' is not running", name));
                return Ok(());
            }
            process::stop_tunnel(&name)?;
            success(&format!("Tunnel '{}' stopped", name));
        }
        Some(Commands::StopAll) => {
            let mut stopped = 0;
            for name in cfg.tunnels.keys() {
                if process::is_tunnel_active(name, &cfg) && process::stop_tunnel(name).is_ok() {
                    stopped += 1;
                }
            }
            if stopped == 0 {
                info("No active tunnels to stop");
            } else {
                success(&format!("Stopped {} tunnel(s)", stopped));
            }
        }
        Some(Commands::Active) => {
            let active: Vec<_> = cfg
                .tunnels
                .keys()
                .filter(|n| process::is_tunnel_active(n, &cfg))
                .collect();
            if active.is_empty() {
                info("No active tunnels");
            } else {
                println!("\n{}", "Active Tunnels:".bold());
                println!("{}", "-".repeat(60));
                for name in active {
                    let t = &cfg.tunnels[name];
                    let pid = process::get_tunnel_pid(name)
                        .map(|p| p.to_string())
                        .unwrap_or_default();
                    println!("\n{} (PID: {})", name.cyan(), pid.yellow());
                    println!("  Host: {}", t.host);
                    println!("  Subnets: {}", t.subnets.join(", "));
                }
            }
        }
        Some(Commands::Group { cmd }) => match cmd {
            GroupCommands::Add { name, tunnels } => {
                let invalid: Vec<_> = tunnels
                    .iter()
                    .filter(|t| !cfg.tunnels.contains_key(*t))
                    .collect();
                if !invalid.is_empty() {
                    error(&format!(
                        "Unknown configs: {}",
                        invalid
                            .iter()
                            .map(|s| s.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ));
                    return Ok(());
                }
                cfg.groups.insert(name.clone(), tunnels.clone());
                config::save(&cfg)?;
                success(&format!(
                    "Group '{}' created with: {}",
                    name,
                    tunnels.join(", ")
                ));
            }
            GroupCommands::Start { name } => {
                let Some(tunnels) = cfg.groups.get(&name) else {
                    error(&format!("Group '{}' not found", name));
                    return Ok(());
                };
                info(&format!("Starting group '{}'...", name));
                process::start_group(&name, tunnels, &cfg)?;
                success(&format!("Group '{}' started", name));
            }
            GroupCommands::Stop { name } => {
                if !cfg.groups.contains_key(&name) {
                    error(&format!("Group '{}' not found", name));
                    return Ok(());
                }
                process::stop_group(&name)?;
                success(&format!("Group '{}' stopped", name));
            }
            GroupCommands::List => {
                if cfg.groups.is_empty() {
                    info("No groups defined");
                } else {
                    println!("\n{}", "Tunnel Groups:".bold());
                    for (name, tunnels) in &cfg.groups {
                        println!("  {}: {}", name.cyan(), tunnels.join(", "));
                    }
                }
            }
        },
    }

    Ok(())
}

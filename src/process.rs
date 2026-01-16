//! Process management for sshuttle tunnels.
//!
//! Handles starting/stopping sshuttle processes and tracking them via PID files.

use crate::config::{Config, TunnelConfig, pid_dir};
use anyhow::{Context, Result, bail};
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use std::fs;
use std::process::Command;

fn pid_file(name: &str) -> std::path::PathBuf {
    pid_dir().join(format!("{}.pid", name))
}

fn group_pid_file(name: &str) -> std::path::PathBuf {
    pid_dir().join(format!("group_{}.pid", name))
}

fn read_pid(path: &std::path::PathBuf) -> Option<i32> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| s.trim().parse().ok())
}

fn process_alive(pid: i32) -> bool {
    kill(Pid::from_raw(pid), None).is_ok()
}

/// Check if a tunnel is currently running (individually or as part of a group).
pub fn is_tunnel_active(name: &str, config: &Config) -> bool {
    // Check individual PID file
    if let Some(pid) = read_pid(&pid_file(name)) {
        if process_alive(pid) {
            return true;
        }
        let _ = fs::remove_file(pid_file(name));
    }

    // Check if part of active group
    for (group_name, tunnels) in &config.groups {
        if tunnels.contains(&name.to_string())
            && let Some(pid) = read_pid(&group_pid_file(group_name))
        {
            if process_alive(pid) {
                return true;
            }
            let _ = fs::remove_file(group_pid_file(group_name));
        }
    }

    false
}

/// Start an sshuttle tunnel in daemon mode.
pub fn start_tunnel(name: &str, tunnel: &TunnelConfig) -> Result<()> {
    fs::create_dir_all(pid_dir())?;

    let mut cmd = Command::new("sshuttle");
    cmd.args(["-D", "--no-latency-control"]);
    cmd.args(&tunnel.subnets);

    let connection = match &tunnel.user {
        Some(user) => format!("{}@{}", user, tunnel.host),
        None => tunnel.host.clone(),
    };

    if let Some(port) = tunnel.port {
        cmd.args(["--ssh-cmd", &format!("ssh -p {}", port)]);
    }

    cmd.args(["-r", &connection]);

    if let Some(extra) = &tunnel.extra_args {
        cmd.args(extra);
    }

    cmd.args(["--pidfile", &pid_file(name).to_string_lossy()]);

    let status = cmd.status().with_context(|| "Failed to run sshuttle")?;

    if !status.success() {
        bail!("sshuttle exited with status {}", status);
    }

    Ok(())
}

/// Stop a running tunnel by sending SIGTERM.
pub fn stop_tunnel(name: &str) -> Result<()> {
    let path = pid_file(name);
    let pid = read_pid(&path).with_context(|| format!("No PID file for '{}'", name))?;

    if !process_alive(pid) {
        let _ = fs::remove_file(&path);
        bail!("Tunnel '{}' is not running", name);
    }

    kill(Pid::from_raw(pid), Signal::SIGTERM)
        .with_context(|| format!("Failed to stop tunnel '{}'", name))?;

    let _ = fs::remove_file(&path);
    Ok(())
}

/// Start multiple tunnels as a single sshuttle instance.
/// All tunnels in the group must use the same host.
pub fn start_group(group_name: &str, tunnel_names: &[String], config: &Config) -> Result<()> {
    fs::create_dir_all(pid_dir())?;

    let base = config
        .tunnels
        .get(&tunnel_names[0])
        .with_context(|| format!("Config '{}' not found", tunnel_names[0]))?;

    let mut all_subnets = Vec::new();
    let mut all_extra_args = Vec::new();

    for name in tunnel_names {
        let t = config
            .tunnels
            .get(name)
            .with_context(|| format!("Config '{}' not found", name))?;

        if t.host != base.host {
            bail!("Group configs must use same host. '{}' differs.", name);
        }

        all_subnets.extend(t.subnets.clone());
        if let Some(extra) = &t.extra_args {
            all_extra_args.extend(extra.clone());
        }
    }

    let mut cmd = Command::new("sshuttle");
    cmd.args(["-D", "--no-latency-control"]);
    cmd.args(&all_subnets);

    let connection = match &base.user {
        Some(user) => format!("{}@{}", user, base.host),
        None => base.host.clone(),
    };

    if let Some(port) = base.port {
        cmd.args(["--ssh-cmd", &format!("ssh -p {}", port)]);
    }

    cmd.args(["-r", &connection]);
    cmd.args(&all_extra_args);
    cmd.args(["--pidfile", &group_pid_file(group_name).to_string_lossy()]);

    let status = cmd.status().with_context(|| "Failed to run sshuttle")?;

    if !status.success() {
        bail!("sshuttle exited with status {}", status);
    }

    Ok(())
}

/// Stop a running group.
pub fn stop_group(group_name: &str) -> Result<()> {
    let path = group_pid_file(group_name);
    let pid = read_pid(&path).with_context(|| format!("Group '{}' is not running", group_name))?;

    if !process_alive(pid) {
        let _ = fs::remove_file(&path);
        bail!("Group '{}' is not running", group_name);
    }

    kill(Pid::from_raw(pid), Signal::SIGTERM)
        .with_context(|| format!("Failed to stop group '{}'", group_name))?;

    let _ = fs::remove_file(&path);
    Ok(())
}

/// Get the PID of a running tunnel, if active.
pub fn get_tunnel_pid(name: &str) -> Option<i32> {
    read_pid(&pid_file(name)).filter(|&pid| process_alive(pid))
}

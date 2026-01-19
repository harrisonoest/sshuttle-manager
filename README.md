# SSHuttle Manager

A CLI and TUI tool for managing [sshuttle](https://github.com/sshuttle/sshuttle) VPN connections with saved configurations.

## Features

- Save tunnel configurations with friendly names
- Start/stop tunnels individually or in groups
- Full-screen TUI with keyboard navigation
- CLI for scripting and automation
- Compatible with existing Python version configs

## Installation

### From Source

```bash
# Standard build
cargo build --release

# Static binary (Linux)
cargo build --release --target x86_64-unknown-linux-musl
```

Binary will be at `target/release/sshuttle-manager` (or `target/x86_64-unknown-linux-musl/release/` for static).

## Usage

### TUI Mode

Launch without arguments for the interactive interface:

```bash
sshuttle-manager
```

**Keys:**
- `↑/k`, `↓/j` - Navigate
- `Enter` or `s` - Start selected tunnel/group
- `x` - Stop selected
- `X` - Stop all tunnels
- `Tab` - Switch between Tunnels and Groups
- `q` or `Esc` - Quit

### CLI Mode

```bash
# List configurations
sshuttle-manager list

# Add a tunnel
sshuttle-manager add <name> <host> <subnet>... [--user USER] [--port PORT]

# Start/stop
sshuttle-manager start <name>
sshuttle-manager stop <name>
sshuttle-manager stop-all

# Show active tunnels
sshuttle-manager active

# Groups
sshuttle-manager group add <name> <tunnel>...
sshuttle-manager group start <name>
sshuttle-manager group stop <name>
sshuttle-manager group list

# Delete
sshuttle-manager delete <name>
```

### Examples

```bash
# Add a work VPN
sshuttle-manager add work jumphost.company.com 10.0.0.0/8 --user jdoe

# Add multiple subnets
sshuttle-manager add dev dev.example.com 172.16.0.0/12 192.168.0.0/16

# Create a group (all tunnels must use same host)
sshuttle-manager group add work-all work-vpn work-db

# Start the group
sshuttle-manager group start work-all
```

## Configuration

Configs are stored in `~/.config/sshuttle-manager/config.json`.

PID files are stored in `~/.config/sshuttle-manager/pids/`.

## Requirements

- sshuttle installed and in PATH
- SSH access to remote hosts
- Root/sudo privileges (required by sshuttle)

## Acknowledgements

The `sshuttle` tool is the basis for this TUI app, which is found here: [sshuttle](https://github.com/sshuttle/sshuttle).

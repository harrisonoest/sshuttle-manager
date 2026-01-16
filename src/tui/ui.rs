//! TUI rendering with ratatui.

use super::app::{App, View};
use crate::process;
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, List, ListItem, Paragraph, Tabs},
};

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // tabs
            Constraint::Min(5),    // main content
            Constraint::Length(3), // help
            Constraint::Length(1), // status
        ])
        .split(f.area());

    // Tabs
    let tabs = Tabs::new(vec!["Tunnels", "Groups"])
        .select(match app.view {
            View::Tunnels => 0,
            View::Groups => 1,
        })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("SSHuttle Manager"),
        )
        .highlight_style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(tabs, chunks[0]);

    // Main content
    match app.view {
        View::Tunnels => draw_tunnels(f, app, chunks[1]),
        View::Groups => draw_groups(f, app, chunks[1]),
    }

    // Help
    let help = Paragraph::new(
        "↑/k ↓/j: Navigate | Enter/s: Start | x: Stop | X: Stop All | Tab: Switch View | q: Quit",
    )
    .style(Style::default().fg(Color::DarkGray))
    .block(Block::default().borders(Borders::ALL).title("Keys"));
    f.render_widget(help, chunks[2]);

    // Status message
    if let Some((msg, is_error)) = &app.message {
        let style = if *is_error {
            Style::default().fg(Color::Red)
        } else {
            Style::default().fg(Color::Green)
        };
        f.render_widget(Paragraph::new(msg.as_str()).style(style), chunks[3]);
    }
}

fn draw_tunnels(f: &mut Frame, app: &App, area: Rect) {
    let names: Vec<_> = app.tunnel_names();

    let items: Vec<ListItem> = names
        .iter()
        .enumerate()
        .map(|(i, &name)| {
            let tunnel = &app.config.tunnels[name];
            let active = process::is_tunnel_active(name, &app.config);
            let status = if active { "● ACTIVE" } else { "○ stopped" };
            let status_color = if active { Color::Green } else { Color::Gray };

            let user = tunnel.user.as_deref().unwrap_or("~");
            let port = tunnel.port.unwrap_or(22);
            let line = format!(
                "{:<15} {:>10}  {}@{}:{}  {}",
                name,
                status,
                user,
                tunnel.host,
                port,
                tunnel.subnets.join(", ")
            );

            let style = if i == app.selected {
                Style::default().bg(Color::DarkGray).fg(Color::White)
            } else {
                Style::default().fg(status_color)
            };

            ListItem::new(Span::styled(line, style))
        })
        .collect();

    let list = List::new(items).block(Block::default().borders(Borders::ALL).title("Tunnels"));
    f.render_widget(list, area);
}

fn draw_groups(f: &mut Frame, app: &App, area: Rect) {
    let names: Vec<_> = app.group_names();

    let items: Vec<ListItem> = names
        .iter()
        .enumerate()
        .map(|(i, &name)| {
            let tunnels = &app.config.groups[name];
            let line = format!("{}: {}", name, tunnels.join(", "));

            let style = if i == app.selected {
                Style::default().bg(Color::DarkGray).fg(Color::White)
            } else {
                Style::default().fg(Color::White)
            };

            ListItem::new(Span::styled(line, style))
        })
        .collect();

    let list = List::new(items).block(Block::default().borders(Borders::ALL).title("Groups"));
    f.render_widget(list, area);
}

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
                .border_style(Style::default().fg(Color::DarkGray))
                .title("SSHuttle Manager")
                .title_style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        )
        .style(Style::default().fg(Color::DarkGray))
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
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray))
            .title("Keys")
            .title_style(Style::default().fg(Color::Yellow)),
    );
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
            let selected = i == app.selected;

            let (status, status_color) = if active {
                ("● ACTIVE", Color::Green)
            } else {
                ("○ stopped", Color::Gray)
            };

            let user = tunnel.user.as_deref().unwrap_or("~");
            let port = tunnel.port.unwrap_or(22);

            let bg = if selected { Color::DarkGray } else { Color::Reset };
            let name_color = if selected { Color::White } else { Color::Cyan };
            let detail_color = if selected { Color::White } else { Color::DarkGray };

            let line = Line::from(vec![
                Span::styled(format!("{:<15} ", name), Style::default().fg(name_color).bg(bg)),
                Span::styled(format!("{:>10}", status), Style::default().fg(status_color).bg(bg)),
                Span::styled(
                    format!("  {}@{}:{}  {}", user, tunnel.host, port, tunnel.subnets.join(", ")),
                    Style::default().fg(detail_color).bg(bg),
                ),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray))
            .title("Tunnels")
            .title_style(Style::default().fg(Color::Yellow)),
    );
    f.render_widget(list, area);
}

fn draw_groups(f: &mut Frame, app: &App, area: Rect) {
    let names: Vec<_> = app.group_names();

    let items: Vec<ListItem> = names
        .iter()
        .enumerate()
        .map(|(i, &name)| {
            let tunnels = &app.config.groups[name];
            let selected = i == app.selected;

            let bg = if selected { Color::DarkGray } else { Color::Reset };
            let name_color = if selected { Color::White } else { Color::Magenta };
            let detail_color = if selected { Color::White } else { Color::DarkGray };

            let line = Line::from(vec![
                Span::styled(format!("{}: ", name), Style::default().fg(name_color).bg(bg)),
                Span::styled(tunnels.join(", "), Style::default().fg(detail_color).bg(bg)),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray))
            .title("Groups")
            .title_style(Style::default().fg(Color::Yellow)),
    );
    f.render_widget(list, area);
}

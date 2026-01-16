//! TUI application state and event handling.

use crate::config::Config;
use crate::process;
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use std::time::Duration;

/// Current view in the TUI.
#[derive(Default, PartialEq)]
pub enum View {
    #[default]
    Tunnels,
    Groups,
}

/// Application state.
pub struct App {
    pub config: Config,
    pub selected: usize,
    pub view: View,
    pub running: bool,
    pub message: Option<(String, bool)>, // (msg, is_error)
}

impl App {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            selected: 0,
            view: View::Tunnels,
            running: true,
            message: None,
        }
    }

    pub fn tunnel_names(&self) -> Vec<&String> {
        self.config.tunnels.keys().collect()
    }

    pub fn group_names(&self) -> Vec<&String> {
        self.config.groups.keys().collect()
    }

    pub fn current_list_len(&self) -> usize {
        match self.view {
            View::Tunnels => self.config.tunnels.len(),
            View::Groups => self.config.groups.len(),
        }
    }

    fn set_message(&mut self, msg: &str, is_error: bool) {
        self.message = Some((msg.to_string(), is_error));
    }

    fn handle_key(&mut self, code: KeyCode) {
        self.message = None;

        match code {
            KeyCode::Char('q') | KeyCode::Esc => self.running = false,
            KeyCode::Tab => {
                self.view = match self.view {
                    View::Tunnels => View::Groups,
                    View::Groups => View::Tunnels,
                };
                self.selected = 0;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.selected > 0 {
                    self.selected -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                let len = self.current_list_len();
                if len > 0 && self.selected < len - 1 {
                    self.selected += 1;
                }
            }
            KeyCode::Enter | KeyCode::Char('s') => self.start_selected(),
            KeyCode::Char('x') => self.stop_selected(),
            KeyCode::Char('X') => self.stop_all(),
            _ => {}
        }
    }

    fn start_selected(&mut self) {
        match self.view {
            View::Tunnels => {
                let names = self.tunnel_names();
                if let Some(&name) = names.get(self.selected) {
                    if process::is_tunnel_active(name, &self.config) {
                        self.set_message(&format!("'{}' already running", name), true);
                        return;
                    }
                    if let Some(tunnel) = self.config.tunnels.get(name) {
                        match process::start_tunnel(name, tunnel) {
                            Ok(_) => self.set_message(&format!("Started '{}'", name), false),
                            Err(e) => self.set_message(&format!("Failed: {}", e), true),
                        }
                    }
                }
            }
            View::Groups => {
                let names = self.group_names();
                if let Some(&name) = names.get(self.selected)
                    && let Some(tunnels) = self.config.groups.get(name).cloned()
                {
                    match process::start_group(name, &tunnels, &self.config) {
                        Ok(_) => self.set_message(&format!("Started group '{}'", name), false),
                        Err(e) => self.set_message(&format!("Failed: {}", e), true),
                    }
                }
            }
        }
    }

    fn stop_selected(&mut self) {
        match self.view {
            View::Tunnels => {
                let names = self.tunnel_names();
                if let Some(&name) = names.get(self.selected) {
                    match process::stop_tunnel(name) {
                        Ok(_) => self.set_message(&format!("Stopped '{}'", name), false),
                        Err(e) => self.set_message(&format!("{}", e), true),
                    }
                }
            }
            View::Groups => {
                let names = self.group_names();
                if let Some(&name) = names.get(self.selected) {
                    match process::stop_group(name) {
                        Ok(_) => self.set_message(&format!("Stopped group '{}'", name), false),
                        Err(e) => self.set_message(&format!("{}", e), true),
                    }
                }
            }
        }
    }

    fn stop_all(&mut self) {
        let mut stopped = 0;
        for name in self.config.tunnels.keys() {
            if process::is_tunnel_active(name, &self.config) && process::stop_tunnel(name).is_ok() {
                stopped += 1;
            }
        }
        self.set_message(&format!("Stopped {} tunnel(s)", stopped), false);
    }
}

/// Run the TUI event loop.
pub fn run(config: Config) -> Result<()> {
    use crossterm::execute;
    use crossterm::terminal::{
        EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
    };
    use ratatui::prelude::*;
    use std::io::stdout;

    enable_raw_mode()?;
    execute!(stdout(), EnterAlternateScreen)?;

    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let mut app = App::new(config);

    while app.running {
        terminal.draw(|f| super::ui::draw(f, &app))?;

        if event::poll(Duration::from_millis(250))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            app.handle_key(key.code);
        }
    }

    disable_raw_mode()?;
    execute!(stdout(), LeaveAlternateScreen)?;

    Ok(())
}

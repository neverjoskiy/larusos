//! LarusOS TUI installer.
//!
//! Установщик на `ratatui` + `crossterm`. Пошаговый мастер:
//!   1. Выбор целевого диска (`sysctl kern.disks`).
//!   2. Выбор ФС: ZFS (zroot) или UFS + EFI.
//!   3. Разметка через `gpart`.
//!   4. Распаковка образа системы на целевой диск.
//!   5. Настройки: пользователь, пароли, часовой пояс, раскладка.
//!   6. Установка загрузчика (`loader.efi` в ESP).
//!
//! Запуск: только на FreeBSD, от root. Локально не собирать.

mod app;
mod disk;
mod steps;
mod ui;

use std::io;

use anyhow::Result;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};

use app::{App, Screen};

fn main() -> Result<()> {
    env_logger::init();

    if !nix::unistd::Uid::effective().is_root() {
        eprintln!("larusos-installer: нужно запускать от root");
        std::process::exit(1);
    }

    // Терминал: raw mode + alternate screen.
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = crossterm::terminal::CrosstermBackend::new(stdout);
    let mut terminal = ratatui::Terminal::new(backend)?;

    let res = run_app(&mut terminal);

    // Восстановление терминала.
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    res
}

fn run_app<B: ratatui::backend::Backend>(terminal: &mut ratatui::Terminal<B>) -> Result<()> {
    let mut app = App::new();
    loop {
        terminal.draw(|f| ui::draw(f, &app))?;
        match app.handle_events()? {
            Some(Screen::Quit) => return Ok(()),
            other => app.advance(other),
        }
    }
}
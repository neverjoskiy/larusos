//! Отрисовка TUI (ratatui).

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Gauge, List, ListItem, Paragraph, Wrap},
    Frame,
};

use crate::app::{App, Screen};
use crate::steps::FsChoice;

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0), Constraint::Length(3)])
        .split(f.area());

    draw_header(f, chunks[0]);
    match app.screen {
        Screen::Welcome => draw_welcome(f, chunks[1], app),
        Screen::SelectDisk => draw_select_disk(f, chunks[1], app),
        Screen::SelectFs => draw_select_fs(f, chunks[1], app),
        Screen::Configure => draw_configure(f, chunks[1], app),
        Screen::Confirm => draw_confirm(f, chunks[1], app),
        Screen::Installing => draw_installing(f, chunks[1], app),
        Screen::Done => draw_done(f, chunks[1], app),
        Screen::Quit => draw_done(f, chunks[1], app),
    }
    draw_footer(f, chunks[2], app);
}

fn draw_header(f: &mut Frame, area: Rect) {
    let header = Paragraph::new(vec![
        Line::from(Span::styled(
            "LarusOS Installer",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
    ])
    .block(Block::default().borders(Borders::ALL).title(" FreeBSD 15.1 "));
    f.render_widget(header, area);
}

fn draw_footer(f: &mut Frame, area: Rect, app: &App) {
    let hint = match app.screen {
        Screen::Welcome => "Enter — начать · q — выход",
        Screen::SelectDisk => "↑/↓ — выбор · Enter — далее · Esc — назад",
        Screen::SelectFs => "←/→ — выбор ФС · Enter — далее · Esc — назад",
        Screen::Configure => "Enter — далее · Esc — назад",
        Screen::Confirm => "y — установить · n — назад",
        Screen::Installing => "Идёт установка…",
        Screen::Done | Screen::Quit => "Enter — закрыть",
    };
    let footer = Paragraph::new(Line::from(Span::styled(
        hint,
        Style::default().fg(Color::DarkGray),
    )))
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(footer, area);
}

fn draw_welcome(f: &mut Frame, area: Rect, _app: &App) {
    let text = vec![
        Line::from(""),
        Line::from(Span::styled(
            "Добро пожаловать в LarusOS",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from("Установщик подготовит диск, распакует систему и установит загрузчик."),
        Line::from(""),
        Line::from(Span::styled(
            "ВНИМАНИЕ: все данные на выбранном диске будут уничтожены.",
            Style::default().fg(Color::Red),
        )),
    ];
    let p = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" Начало "))
        .wrap(Wrap { trim: true });
    f.render_widget(p, area);
}

fn draw_select_disk(f: &mut Frame, area: Rect, app: &App) {
    let items: Vec<ListItem> = if app.disks.is_empty() {
        vec![ListItem::new("Диски не найдены")]
    } else {
        app.disks
            .iter()
            .map(|d| {
                ListItem::new(Line::from(format!(
                    "{:<10} {:>10}",
                    d.name, d.size_human
                )))
            })
            .collect()
    };
    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(" Выбор диска "))
        .highlight_style(
            Style::default()
                .bg(Color::Cyan)
                .fg(Color::Black)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");
    f.render_widget(list, area);
}

fn draw_select_fs(f: &mut Frame, area: Rect, app: &App) {
    let zfs_style = if app.fs == FsChoice::Zfs {
        Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    let ufs_style = if app.fs == FsChoice::Ufs {
        Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    let text = vec![
        Line::from(""),
        Line::from(Span::styled("◀ ZFS (zroot) ▶", zfs_style)),
        Line::from("  Root-on-ZFS, снапшоты, сжатие lz4"),
        Line::from(""),
        Line::from(Span::styled("◀ UFS ▶", ufs_style)),
        Line::from("  Классическая UFS2 + EFI"),
        Line::from(""),
        Line::from(Span::styled(
            "←/→ — переключить",
            Style::default().fg(Color::DarkGray),
        )),
    ];
    let p = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" Файловая система "))
        .wrap(Wrap { trim: true });
    f.render_widget(p, area);
}

fn draw_configure(f: &mut Frame, area: Rect, app: &App) {
    let c = &app.config;
    let text = vec![
        Line::from(format!("Диск:        {}", app.disks.get(app.selected_disk)
            .map(|d| d.name.as_str()).unwrap_or("—"))),
        Line::from(format!("ФС:          {:?}", app.fs)),
        Line::from(format!("Hostname:    {}", c.hostname)),
        Line::from(format!("Пользователь:{}", c.username)),
        Line::from(format!("Часовой пояс:{}", c.timezone)),
        Line::from(format!("Раскладка:   {}", c.keymap)),
        Line::from(""),
        Line::from(Span::styled(
            "(настройки по умолчанию; правка — в handlers)",
            Style::default().fg(Color::DarkGray),
        )),
    ];
    let p = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" Параметры "))
        .wrap(Wrap { trim: true });
    f.render_widget(p, area);
}

fn draw_confirm(f: &mut Frame, area: Rect, app: &App) {
    let c = app.build_config();
    let text = vec![
        Line::from(Span::styled(
            "Данные на диске будут УНИЧТОЖЕНЫ",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(format!("Диск:    {}", c.disk)),
        Line::from(format!("ФС:      {:?}", c.fs)),
        Line::from(format!("Хост:    {}", c.hostname)),
        Line::from(format!("Юзер:   {}", c.username)),
        Line::from(""),
        Line::from("Продолжить установку? (y/n)"),
    ];
    let p = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" Подтверждение "))
        .wrap(Wrap { trim: true });
    f.render_widget(p, area);
}

fn draw_installing(f: &mut Frame, area: Rect, app: &App) {
    let gauge = Gauge::default()
        .block(Block::default().borders(Borders::ALL).title(" Установка "))
        .gauge_style(Style::default().fg(Color::Green).bg(Color::Black))
        .percent(app.progress as u16);
    f.render_widget(gauge, area);

    // Статус поверх (в нижней части области).
    let status = Paragraph::new(app.status.as_str())
        .style(Style::default().fg(Color::White))
        .wrap(Wrap { trim: true });
    let inner = area.inner(ratatui::layout::Margin { vertical: 1, horizontal: 1 });
    f.render_widget(Clear, inner);
    f.render_widget(status, inner);
}

fn draw_done(f: &mut Frame, area: Rect, app: &App) {
    let (title, color) = if app.error.is_some() {
        ("Установка завершена с ошибкой", Color::Red)
    } else {
        ("Установка завершена", Color::Green)
    };
    let mut lines = vec![Line::from(""), Line::from(Span::styled(
        title,
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    ))];
    if let Some(e) = &app.error {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(e.clone(), Style::default().fg(Color::Red))));
    } else {
        lines.push(Line::from(""));
        lines.push(Line::from("Перезагрузите компьютер и отключите установочный носитель."));
    }
    let p = Paragraph::new(lines)
        .block(Block::default().borders(Borders::ALL).title(" Готово "))
        .wrap(Wrap { trim: true });
    f.render_widget(p, area);
}
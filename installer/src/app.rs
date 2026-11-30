//! Состояние приложения и конечный автомат экранов мастера.

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

use crate::disk::{self, Disk};
use crate::steps::{self, FsChoice, InstallConfig};

/// Экраны мастера.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Welcome,
    SelectDisk,
    SelectFs,
    Configure,
    Confirm,
    Installing,
    Done,
    Quit,
}

/// Всё состояние мастера.
pub struct App {
    pub screen: Screen,
    pub disks: Vec<Disk>,
    pub selected_disk: usize,
    pub fs: FsChoice,
    pub config: InstallConfig,
    /// Прогресс установки (0..=100) и текущее сообщение.
    pub progress: u8,
    pub status: String,
    /// Результат установки, если завершена.
    pub error: Option<String>,
    /// Флаг «нужно выйти».
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::Welcome,
            disks: Vec::new(),
            selected_disk: 0,
            fs: FsChoice::Zfs,
            config: InstallConfig::default(),
            progress: 0,
            status: String::from("Добро пожаловать в установщик LarusOS"),
            error: None,
            should_quit: false,
        }
    }

    /// Перечитать список дисков (на экране выбора диска).
    pub fn refresh_disks(&mut self) {
        self.disks = disk::list_disks().unwrap_or_default();
        if self.selected_disk >= self.disks.len() {
            self.selected_disk = 0;
        }
    }

    /// Следующий экран (или None, если остаёмся).
    pub fn advance(&mut self, next: Option<Screen>) {
        if let Some(s) = next {
            self.screen = s;
        }
    }

    /// Собрать итоговый конфиг установки.
    pub fn build_config(&self) -> InstallConfig {
        let mut c = self.config.clone();
        if let Some(d) = self.disks.get(self.selected_disk) {
            c.disk = d.name.clone();
        }
        c.fs = self.fs;
        c
    }

    /// Запустить установку (долгая операция) и обновить прогресс.
    pub fn run_install(&mut self) {
        let cfg = self.build_config();
        self.screen = Screen::Installing;
        self.progress = 0;
        self.error = None;
        // Установка выполняется синхронно; для реального TUI лучше вынести
        // в отдельный поток и слать прогресс через канал. Здесь — однопоточный
        // вариант: прогресс собираем в локальные переменные (чтобы closure не
        // захватывал &mut self и не конфликтовал с match-ветками), затем
        // применяем к self.
        let mut prog: u8 = 0;
        let mut status = String::new();
        let res = steps::install(&cfg, |p, msg| {
            prog = p;
            status = msg.to_string();
        });
        self.progress = prog;
        self.status = status;
        match res {
            Ok(()) => {
                self.progress = 100;
                self.status = String::from("Установка завершена");
                self.screen = Screen::Done;
            }
            Err(e) => {
                self.error = Some(format!("{e:#}"));
                self.status = String::from("Ошибка установки");
                self.screen = Screen::Done;
            }
        }
    }

    /// Обработать клавиатурные события. Возвращает Some(Screen) для перехода.
    pub fn handle_events(&mut self) -> Result<Option<Screen>> {
        if !event::poll(std::time::Duration::from_millis(200))? {
            return Ok(None);
        }
        let Event::Key(key) = event::read()? else {
            return Ok(None);
        };
        if key.kind != KeyEventKind::Press {
            return Ok(None);
        }

        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        // Глобальные сочетания.
        if key.code == KeyCode::Char('c') && ctrl {
            return Ok(Some(Screen::Quit));
        }
        if key.code == KeyCode::Esc {
            return Ok(Some(match self.screen {
                Screen::Welcome => Screen::Quit,
                Screen::SelectFs => Screen::SelectDisk,
                Screen::SelectDisk => Screen::Welcome,
                Screen::Configure => Screen::SelectFs,
                Screen::Confirm => Screen::Configure,
                _ => Screen::Quit,
            }));
        }

        match self.screen {
            Screen::Welcome => match key.code {
                KeyCode::Enter | KeyCode::Char(' ') => {
                    self.refresh_disks();
                    Ok(Some(Screen::SelectDisk))
                }
                KeyCode::Char('q') => Ok(Some(Screen::Quit)),
                _ => Ok(None),
            },
            Screen::SelectDisk => match key.code {
                KeyCode::Down | KeyCode::Char('j') => {
                    if !self.disks.is_empty() {
                        self.selected_disk = (self.selected_disk + 1) % self.disks.len();
                    }
                    Ok(None)
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    if !self.disks.is_empty() {
                        self.selected_disk = (self.selected_disk + self.disks.len() - 1)
                            % self.disks.len();
                    }
                    Ok(None)
                }
                KeyCode::Enter => {
                    if self.disks.is_empty() {
                        self.status = String::from("Диски не найдены");
                        return Ok(None);
                    }
                    Ok(Some(Screen::SelectFs))
                }
                _ => Ok(None),
            },
            Screen::SelectFs => match key.code {
                KeyCode::Left | KeyCode::Char('h') | KeyCode::Char('z') => {
                    self.fs = FsChoice::Zfs;
                    Ok(None)
                }
                KeyCode::Right | KeyCode::Char('l') | KeyCode::Char('u') => {
                    self.fs = FsChoice::Ufs;
                    Ok(None)
                }
                KeyCode::Enter => Ok(Some(Screen::Configure)),
                _ => Ok(None),
            },
            Screen::Configure => match key.code {
                KeyCode::Enter => Ok(Some(Screen::Confirm)),
                _ => Ok(None),
            },
            Screen::Confirm => match key.code {
                KeyCode::Char('y') | KeyCode::Enter => {
                    self.run_install();
                    Ok(None)
                }
                KeyCode::Char('n') => Ok(Some(Screen::Configure)),
                _ => Ok(None),
            },
            Screen::Installing => Ok(None),
            Screen::Done | Screen::Quit => match key.code {
                KeyCode::Enter | KeyCode::Char('q') => Ok(Some(Screen::Quit)),
                _ => Ok(None),
            },
        }
    }
}
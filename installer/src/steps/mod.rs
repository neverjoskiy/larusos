//! Шаги установки LarusOS.
//!
//! Модульная декомпозиция: выбор ФС (zfs/ufs), распаковка образа,
//! настройка пользователей, установка загрузчика.

pub mod bootloader;
pub mod extract;
pub mod ufs;
pub mod users;
pub mod util;
pub mod zfs;

use anyhow::Result;

/// Выбор файловой системы.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsChoice {
    Zfs,
    Ufs,
}

/// Конфигурация установки, собранная мастером.
#[derive(Debug, Clone)]
pub struct InstallConfig {
    pub disk: String,
    pub fs: FsChoice,
    pub hostname: String,
    pub username: String,
    pub user_password: String,
    pub root_password: String,
    pub timezone: String,
    pub keymap: String,
    /// Путь к образу системы (ISO или rootfs-архив) для распаковки.
    pub image: String,
}

impl Default for InstallConfig {
    fn default() -> Self {
        Self {
            disk: String::new(),
            fs: FsChoice::Zfs,
            hostname: String::from("larusos"),
            username: String::from("larus"),
            user_password: String::new(),
            root_password: String::new(),
            timezone: String::from("UTC"),
            keymap: String::from("us"),
            image: String::from("/run/larusos/rootfs.txz"),
        }
    }
}

/// Полная установка. `progress(p, msg)` вызывается для обновления UI.
pub fn install<F>(cfg: &InstallConfig, mut progress: F) -> Result<()>
where
    F: FnMut(u8, &str),
{
    progress(2, "Разметка диска…");
    match cfg.fs {
        FsChoice::Zfs => zfs::layout(cfg)?,
        FsChoice::Ufs => ufs::layout(cfg)?,
    }

    progress(25, "Создание файловых систем…");
    match cfg.fs {
        FsChoice::Zfs => zfs::create_datasets(cfg)?,
        FsChoice::Ufs => ufs::format(cfg)?,
    }

    progress(40, "Распаковка образа системы…");
    extract::unpack(cfg)?;

    progress(65, "Настройка пользователей…");
    users::configure(cfg)?;

    progress(80, "Установка загрузчика…");
    bootloader::install(cfg)?;

    progress(95, "Финализация…");
    extract::finalize(cfg)?;

    progress(100, "Готово");
    Ok(())
}
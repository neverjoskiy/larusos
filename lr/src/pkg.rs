//! Обёртки над системным `pkg` и реализация команды -S.

use std::path::PathBuf;
use std::process::Command;

use anyhow::{anyhow, Context, Result};

use crate::{download, register, rquery};

/// Кэш скачанных .pkg (можно переопределить через LR_CACHE_DIR).
fn cache_dir() -> PathBuf {
    if let Ok(d) = std::env::var("LR_CACHE_DIR") {
        return PathBuf::from(d);
    }
    let mut p = std::env::temp_dir();
    p.push("lr-cache");
    p
}

/// `lr -S`: разрешить зависимости, скачать параллельно, установить локально.
pub async fn sync_install(packages: &[String]) -> Result<()> {
    // 1. Разрешаем зависимости через pkg (dry-run) + rquery.
    let resolved = rquery::resolve_with_versions(packages)?;
    if resolved.is_empty() {
        // Возможно, всё уже установлено или pkg install -n не дал списка.
        // Делегируем напрямую pkg install, чтобы он сам разобрался.
        return pkg_install_direct(packages);
    }

    // 2. Параллельная загрузка.
    let cache = cache_dir();
    let files = download::fetch_many(&resolved, &cache).await?;

    // 3. Локальная установка через pkg add -U (без сети).
    let mut paths: Vec<String> = files
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect();
    // На всякий случай: если ничего не скачалось — прямой install.
    if paths.is_empty() {
        return pkg_install_direct(packages);
    }
    paths.sort();
    register::pkg_add_local(&paths)
}

/// Прямая установка через `pkg install -y` (fallback).
fn pkg_install_direct(packages: &[String]) -> Result<()> {
    let mut args = vec!["install".to_string(), "-y".to_string()];
    args.extend(packages.iter().cloned());
    run_pkg(&args)
}

/// `lr -R`: удалить пакеты.
pub fn remove(packages: &[String]) -> Result<()> {
    if packages.is_empty() {
        return Err(anyhow!("-R: не указаны пакеты"));
    }
    let mut args = vec!["delete".to_string(), "-y".to_string()];
    args.extend(packages.iter().cloned());
    run_pkg(&args)
}

/// `lr -Ss`: поиск.
pub fn search(query: &str) -> Result<()> {
    run_pkg(&["search".to_string(), query.to_string()])
}

/// `lr -Qi`: информация.
pub fn info(package: &str) -> Result<()> {
    run_pkg(&["info".to_string(), package.to_string()])
}

/// Запустить pkg с аргументами, унаследовав stdio.
fn run_pkg(args: &[String]) -> Result<()> {
    let status = Command::new("pkg")
        .args(args)
        .status()
        .with_context(|| "не удалось запустить pkg")?;
    if !status.success() {
        return Err(anyhow!("pkg завершился с кодом {status}"));
    }
    Ok(())
}
//! Регистрация локальных .pkg в базе FreeBSD через `pkg add -U`.

use std::process::Command;

use anyhow::{anyhow, Context, Result};

/// Установить локальные .pkg без обращения к сети.
pub fn pkg_add_local(paths: &[String]) -> Result<()> {
    if paths.is_empty() {
        return Err(anyhow!("нет файлов для установки"));
    }
    let mut args: Vec<String> = vec!["add".into(), "-U".into(), "-y".into()];
    args.extend(paths.iter().cloned());

    let status = Command::new("pkg")
        .args(&args)
        .status()
        .with_context(|| "не удалось запустить pkg add")?;
    if !status.success() {
        return Err(anyhow!("pkg add завершился с кодом {status}"));
    }
    Ok(())
}
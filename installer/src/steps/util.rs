//! Запуск внешних команд с удобной обработкой ошибок.

use std::process::Command;

use anyhow::{anyhow, Context, Result};

/// Запустить команду без вывода. Ошибка включает stderr.
pub fn run(prog: &str, args: &[&str]) -> Result<()> {
    let out = Command::new(prog)
        .args(args)
        .output()
        .with_context(|| format!("не удалось запустить {prog}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(anyhow!("{prog} завершилась с ошибкой: {err}"));
    }
    Ok(())
}

/// Запустить команду с inherited stdio (для интерактивных/долгих шагов).
pub fn run_inherit(prog: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(prog)
        .args(args)
        .status()
        .with_context(|| format!("не удалось запустить {prog}"))?;
    if !status.success() {
        return Err(anyhow!("{prog} завершилась с кодом {status}"));
    }
    Ok(())
}
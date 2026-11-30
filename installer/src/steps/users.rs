//! Настройка пользователей, паролей, часового пояса и раскладки
//! в установленной системе (/mnt).

use anyhow::{Context, Result};

use super::util::run;
use super::InstallConfig;

pub fn configure(cfg: &InstallConfig) -> Result<()> {
    set_hostname(cfg)?;
    set_timezone(cfg)?;
    set_keymap(cfg)?;
    set_root_password(cfg)?;
    create_user(cfg)?;
    Ok(())
}

fn set_hostname(cfg: &InstallConfig) -> Result<()> {
    let path = "/mnt/etc/rc.conf";
    append_rc(path, &format!("hostname=\"{}\"", cfg.hostname))?;
    // /etc/hosts
    let hosts = "127.0.0.1\tlocalhost\n::1\tlocalhost\n";
    let _ = std::fs::write("/mnt/etc/hosts", hosts);
    Ok(())
}

fn set_timezone(cfg: &InstallConfig) -> Result<()> {
    let tz = format!("/usr/share/zoneinfo/{}", cfg.timezone);
    if !std::path::Path::new(&tz).exists() {
        // Не фатально: попробуем UTC.
        let _ = run("cp", &["/usr/share/zoneinfo/UTC", "/mnt/etc/localtime"]);
        return Ok(());
    }
    run("cp", &[&tz, "/mnt/etc/localtime"])?;
    Ok(())
}

fn set_keymap(cfg: &InstallConfig) -> Result<()> {
    // Раскладка задаётся через rc.conf keymap / kbdmap.
    append_rc("/mnt/etc/rc.conf", &format!("keymap=\"{}\"", cfg.keymap))?;
    Ok(())
}

fn set_root_password(cfg: &InstallConfig) -> Result<()> {
    if cfg.root_password.is_empty() {
        return Ok(());
    }
    // pw через chroot: читаем пароль с stdin.
    set_password_chroot("root", &cfg.root_password)
}

fn create_user(cfg: &InstallConfig) -> Result<()> {
    if cfg.username.is_empty() {
        return Ok(());
    }
    // Создаём пользователя в установленной системе через chroot.
    // -g wheel: sudo-доступ; -G wheel,operator; shell /bin/sh.
    let status = std::process::Command::new("chroot")
        .args([
            "/mnt",
            "pw",
            "useradd",
            &cfg.username,
            "-g",
            "wheel",
            "-G",
            "wheel,operator",
            "-s",
            "/bin/sh",
            "-c",
            &cfg.username,
        ])
        .status()
        .context("создание пользователя")?;
    if !status.success() {
        // Пользователь мог уже существовать — не фатально.
        return Ok(());
    }

    if !cfg.user_password.is_empty() {
        set_password_chroot(&cfg.username, &cfg.user_password)?;
    }
    Ok(())
}

/// Задать пароль пользователю внутри /mnt через `chroot ... pw user mod -h 0`.
fn set_password_chroot(user: &str, password: &str) -> Result<()> {
    use std::io::Write;
    let mut child = std::process::Command::new("chroot")
        .args(["/mnt", "pw", "user", "mod", user, "-h", "0"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .context("запуск chroot pw")?;
    if let Some(stdin) = child.stdin.as_mut() {
        let _ = writeln!(stdin, "{password}");
    }
    let out = child.wait_with_output().context("ожидание pw")?;
    if !out.status.success() {
        return Err(anyhow::anyhow!("не удалось задать пароль для {user}"));
    }
    Ok(())
}

/// Добавить строку в rc.conf, если её там ещё нет.
fn append_rc(path: &str, line: &str) -> Result<()> {
    let existing = std::fs::read_to_string(path).unwrap_or_default();
    // Убираем прежнее присваивание того же ключа.
    let key = line.split('=').next().unwrap_or("");
    let filtered: String = existing
        .lines()
        .filter(|l| !l.starts_with(&format!("{key}=")))
        .map(|l| format!("{l}\n"))
        .collect();
    let content = format!("{filtered}{line}\n");
    std::fs::write(path, content).with_context(|| format!("запись {path}"))?;
    Ok(())
}
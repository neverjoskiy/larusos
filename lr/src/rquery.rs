//! Разрешение зависимостей через `pkg rquery`.
//!
//! `pkg rquery` читает локальную базу pkg и умеет отвечать на запросы
//! вида «какие пакеты нужны для установки X» без обращения к сети.

use std::process::Command;

use anyhow::{anyhow, Context, Result};

/// Получить полный список пакетов (включая зависимости) для установки.
///
/// Использует `pkg install -n` (dry-run) на хосте: он печатает полный
/// список «N packages to install» с именами NAME-VERSION.
pub fn resolve(packages: &[String]) -> Result<Vec<String>> {
    let mut args: Vec<String> = vec!["install".into(), "-n".into()];
    args.extend(packages.iter().cloned());

    let out = Command::new("pkg")
        .args(&args)
        .output()
        .context("pkg install -n")?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(anyhow!("pkg install -n не сработал: {err}"));
    }

    let text = String::from_utf8_lossy(&out.stdout);
    Ok(parse_pkg_names(&text))
}

/// Достать имена пакетов из вывода `pkg install -n`.
///
/// Берём только токены вида `name-1.2.3` (имя, начинающееся с буквы/цифры,
/// затем дефис и цифра — начало версии). Это отсекает заголовки, версии
/// столбцами и мусор.
fn parse_pkg_names(text: &str) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with("The following")
            || line.starts_with("New packages")
            || line.starts_with("Number of")
            || line.contains("to be installed")
            || line.is_empty()
        {
            continue;
        }
        for tok in line.split_whitespace() {
            let tok = tok.trim_matches(|c: char| {
                !c.is_ascii_alphanumeric() && c != '-' && c != '.' && c != '_'
            });
            if let Some(name) = normalize_pkgname(tok) {
                seen.insert(name);
            }
        }
    }
    seen.into_iter().collect()
}

/// Нормализовать `name-1.2.3` → `name`. Токен должен начинаться с
/// буквы/цифры и содержать `-<цифра>` (начало версии).
fn normalize_pkgname(tok: &str) -> Option<String> {
    if tok.is_empty() || !tok.as_bytes()[0].is_ascii_alphanumeric() {
        return None;
    }
    let bytes = tok.as_bytes();
    let mut split = None;
    for idx in (0..bytes.len()).rev() {
        if bytes[idx] == b'-' && idx + 1 < bytes.len() && bytes[idx + 1].is_ascii_digit() {
            split = Some(idx);
            break;
        }
    }
    match split {
        Some(idx) => {
            let name = &tok[..idx];
            if name.is_empty() || !name.as_bytes()[0].is_ascii_alphabetic() {
                // Имя пакета обычно начинается с буквы; отсекаем «15.1» и т.п.
                None
            } else {
                Some(name.to_string())
            }
        }
        None => None,
    }
}

/// Получить URL-шаблон репозитория и список конкретных версий для скачивания.
/// Возвращает пары (name-version, filename).
pub fn resolve_with_versions(packages: &[String]) -> Result<Vec<(String, String)>> {
    let all = resolve(packages)?;
    // Для скачивания нужны точные PKGNAME с версией — берём через pkg rquery.
    let mut result = Vec::new();
    for name in &all {
        if let Some(pv) = query_pkgname_version(name)? {
            result.push((name.clone(), pv));
        }
    }
    Ok(result)
}

/// `pkg rquery '%n-%v' <name>` → точный PKGNAME с версией.
fn query_pkgname_version(name: &str) -> Result<Option<String>> {
    let out = Command::new("pkg")
        .args(["rquery", "-U", "%n-%v", name])
        .output()
        .context("pkg rquery")?;
    if !out.status.success() {
        return Ok(None);
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        Ok(None)
    } else {
        Ok(Some(s))
    }
}
//! Параллельная загрузка .pkg с нескольких зеркал (8 потоков).

use std::path::Path;
use std::sync::Arc;

use anyhow::{anyhow, Context, Result};
use futures::stream::{self, StreamExt};
use indicatif::ProgressBar;

const CONCURRENCY: usize = 8;

/// Зеркала FreeBSD pkg (latest). Пробуются по очереди.
/// ВНИМАНИЕ: layout `FreeBSD:<ver>:<arch>/latest/All/` — это формат
/// pkg.freebsd.org. Сторонние зеркала могут иметь иную структуру путей;
/// поэтому список консервативный. При добавлении зеркала проверьте его layout.
pub const MIRRORS: &[&str] = &["https://pkg.freebsd.org"];

/// Скачать один .pkg в кэш-каталог. Возвращает путь к файлу.
pub async fn fetch_one(client: &reqwest::Client, name_version: &str, cache_dir: &Path) -> Result<std::path::PathBuf> {
    // Имя файла: name-version.pkg (pkg хранит PKGNAME.pkg).
    let filename = format!("{name_version}.pkg");
    let dest = cache_dir.join(&filename);
    if dest.exists() {
        return Ok(dest);
    }

    // ABI amd64, latest-репозиторий.
    let arch = "amd64";

    let mut last_err = None;
    for mirror in MIRRORS {
        // Структура: <mirror>/FreeBSD:<ver>:<arch>/latest/All/<pkgname>.pkg
        let url = format!("{mirror}/FreeBSD:15:{arch}/latest/All/{filename}");
        match download_file(client, &url, &dest).await {
            Ok(()) => return Ok(dest),
            Err(e) => last_err = Some(e),
        }
    }
    Err(last_err.unwrap_or_else(|| anyhow!("не удалось скачать {name_version}")))
}

async fn download_file(client: &reqwest::Client, url: &str, dest: &Path) -> Result<()> {
    let resp = client
        .get(url)
        .send()
        .await
        .with_context(|| format!("GET {url}"))?;
    if !resp.status().is_success() {
        return Err(anyhow!("HTTP {} для {url}", resp.status()));
    }
    let bytes = resp.bytes().await.context("чтение тела")?;
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(dest, &bytes).with_context(|| format!("запись {}", dest.display()))?;
    Ok(())
}

/// Скачать список пакетов параллельно с прогресс-баром.
pub async fn fetch_many(packages: &[(String, String)], cache_dir: &Path) -> Result<Vec<std::path::PathBuf>> {
    std::fs::create_dir_all(cache_dir)?;

    let pb = ProgressBar::new(packages.len() as u64);
    pb.set_style(crate::progress::default_style());

    let client = Arc::new(reqwest::Client::builder().build()?);
    let cache = Arc::new(cache_dir.to_path_buf());

    let results: Vec<Result<std::path::PathBuf>> = stream::iter(packages.iter().cloned())
        .map(|(name, pv)| {
            let client = Arc::clone(&client);
            let cache = Arc::clone(&cache);
            let pb = pb.clone();
            async move {
                let r = fetch_one(&client, &pv, &cache).await;
                pb.inc(1);
                pb.set_message(format!("{name}"));
                r
            }
        })
        .buffer_unordered(CONCURRENCY)
        .collect()
        .await;

    pb.finish_and_clear();

    let mut out = Vec::new();
    let mut first_err = None;
    for r in results {
        match r {
            Ok(p) => out.push(p),
            Err(e) => {
                if first_err.is_none() {
                    first_err = Some(e);
                }
            }
        }
    }
    if let Some(e) = first_err {
        return Err(e);
    }
    Ok(out)
}
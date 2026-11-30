//! Установка из GitHub Releases: `lr -G user/repo`.
//!
//! Находит последний релиз, выбирает ассет под FreeBSD amd64 (или
//! универсальный бинарник/архив), скачивает, распаковывает в /usr/local/bin
//! и регистрирует.

use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use serde::Deserialize;

const GITHUB_API: &str = "https://api.github.com";
const INSTALL_DIR: &str = "/usr/local/bin";

#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(Debug, Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

/// `lr -G user/repo`.
pub async fn install_release(repo: &str) -> Result<()> {
    let repo = normalize_repo(repo);
    let parts: Vec<&str> = repo.split('/').collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
        bail!("-G: ожидается user/repo, получено: {repo}");
    }

    let client = reqwest::Client::builder()
        .user_agent("lr/1.0 (+https://github.com/neverjoskiy/larusos)")
        .build()?;

    // 1. Последний релиз.
    let url = format!("{GITHUB_API}/repos/{repo}/releases/latest");
    let release: Release = client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("GET {url}"))?
        .json()
        .await
        .context("разбор JSON релиза")?;

    // 2. Выбор ассета под FreeBSD amd64.
    let asset = select_asset(&release.assets)
        .ok_or_else(|| anyhow!("в релизе {tag} нет ассета под FreeBSD amd64", tag = release.tag_name))?;

    eprintln!("lr: {repo} {} → {}", release.tag_name, asset.name);

    // 3. Скачивание во временный файл.
    let tmp = download_asset(&client, &asset.browser_download_url).await?;

    // 4. Установка.
    install_asset(&tmp, &asset.name)?;

    eprintln!("lr: установлено из {repo} ({})", release.tag_name);
    Ok(())
}

fn normalize_repo(repo: &str) -> String {
    let r = repo.trim().trim_matches('/');
    // Поддержка полного URL.
    if let Some(rest) = r.strip_prefix("https://github.com/") {
        rest.to_string()
    } else if let Some(rest) = r.strip_prefix("http://github.com/") {
        rest.to_string()
    } else {
        r.to_string()
    }
}

/// Выбрать ассет: приоритет — freebsd-amd64, затем freebsd, затем
/// универсальный бинарник/архив без явной ОС.
fn select_asset(assets: &[Asset]) -> Option<&Asset> {
    let score = |name: &str| -> i32 {
        let n = name.to_ascii_lowercase();
        let mut s = 0;
        if n.contains("freebsd") && (n.contains("amd64") || n.contains("x86_64") || n.contains("x64")) {
            s += 100;
        } else if n.contains("freebsd") {
            s += 50;
        }
        // Архивы/бинарники без явной win/mac/linux.
        if !n.contains("windows") && !n.contains("win32") && !n.contains("darwin")
            && !n.contains("macos") && !n.contains("linux") && !n.contains("appimage")
        {
            s += 10;
        }
        if n.ends_with(".tar.gz") || n.ends_with(".tgz") || n.ends_with(".zip") {
            s += 5;
        }
        s
    };
    assets
        .iter()
        .filter(|a| score(&a.name) > 0)
        .max_by_key(|a| score(&a.name))
}

async fn download_asset(client: &reqwest::Client, url: &str) -> Result<PathBuf> {
    let resp = client
        .get(url)
        .send()
        .await
        .with_context(|| format!("GET {url}"))?;
    if !resp.status().is_success() {
        bail!("HTTP {} при скачивании {url}", resp.status());
    }
    let bytes = resp.bytes().await.context("чтение ассета")?;
    let mut tmp = std::env::temp_dir();
    tmp.push(format!("lr-gh-{}", hash_hex(url)));
    // Определяем расширение по URL.
    if url.ends_with(".tar.gz") || url.ends_with(".tgz") {
        tmp.set_extension("tar.gz");
    } else if url.ends_with(".zip") {
        tmp.set_extension("zip");
    } else {
        tmp.set_extension("bin");
    }
    std::fs::write(&tmp, &bytes).with_context(|| format!("запись {}", tmp.display()))?;
    Ok(tmp)
}

/// Установить ассет: архив → распаковать и скопировать бинарник(и);
/// одиночный файл → в /usr/local/bin.
fn install_asset(tmp: &Path, name: &str) -> Result<()> {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        extract_tar_to_bin(tmp)
    } else if lower.ends_with(".zip") {
        extract_zip_to_bin(tmp)
    } else {
        // Одиночный бинарник.
        install_binary(tmp, binary_name_from_asset(name))
    }
}

fn binary_name_from_asset(asset: &str) -> String {
    // Убираем расширения.
    let mut n = asset.to_string();
    for ext in [".tar.gz", ".tgz", ".zip", ".exe"] {
        if let Some(stripped) = n.strip_suffix(ext) {
            n = stripped.to_string();
        }
    }
    // Убираем хвост с известными ОС/арх-токенами, затем берём первое
    // осмысленное имя. Работаем с сегментами, разделёнными '-' и '_'.
    let skip = ["freebsd", "amd64", "x86_64", "x64", "linux", "darwin", "macos", "win"];
    let segs: Vec<&str> = n
        .split(|c| c == '-' || c == '_')
        .filter(|s| !s.is_empty() && !skip.contains(&s.to_ascii_lowercase().as_str()))
        .collect();
    if segs.is_empty() {
        n
    } else {
        // Берём первый сегмент как имя (далее могут идти версия/арх).
        segs[0].to_string()
    }
}

fn extract_tar_to_bin(tmp: &Path) -> Result<()> {
    let dir = tempfile::tempdir()?;
    let status = std::process::Command::new("tar")
        .args(["-C", dir.path().to_str().unwrap_or("."), "-xf", tmp.to_str().unwrap_or("")])
        .status()
        .context("tar -xf")?;
    if !status.success() {
        bail!("не удалось распаковать архив");
    }
    install_from_dir(dir.path())
}

fn extract_zip_to_bin(tmp: &Path) -> Result<()> {
    let dir = tempfile::tempdir()?;
    let status = std::process::Command::new("unzip")
        .args(["-o", "-q", tmp.to_str().unwrap_or(""), "-d", dir.path().to_str().unwrap_or(".")])
        .status()
        .context("unzip")?;
    if !status.success() {
        bail!("не удалось распаковать zip (нужен unzip)");
    }
    install_from_dir(dir.path())
}

/// Найти исполняемые файлы в распакованном каталоге и установить их.
fn install_from_dir(dir: &Path) -> Result<()> {
    let mut found = false;
    for entry in walkdir::WalkDir::new(dir).into_iter().filter_map(Result::ok) {
        let p = entry.path();
        if p.is_file() && is_executable(p) {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("bin");
            install_binary(p, name.to_string())?;
            found = true;
        }
    }
    if !found {
        bail!("в архиве не найдено исполняемых файлов");
    }
    Ok(())
}

fn is_executable(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p)
        .map(|m| m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

fn install_binary(src: &Path, name: String) -> Result<()> {
    let dest = Path::new(INSTALL_DIR).join(&name);
    std::fs::copy(src, &dest)
        .with_context(|| format!("копирование в {}", dest.display()))?;
    make_executable(&dest)?;
    Ok(())
}

fn make_executable(p: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = std::fs::metadata(p)?.permissions();
    perms.set_mode(perms.mode() | 0o755);
    std::fs::set_permissions(p, perms)?;
    Ok(())
}

fn hash_hex(s: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(s.as_bytes());
    hex::encode(&digest[..8])
}
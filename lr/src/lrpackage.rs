//! Формат пакета `.lr`: zstd-сжатый tar с `manifest.toml` и `files/`.
//!
//! Структура архива:
//!   manifest.toml   — метаданные (name, version, deps, files)
//!   files/...       — файлы для установки (относительно /)
//!
//! Установка (`lr -U file.lr`):
//!   1. Распаковать во временный каталог.
//!   2. Проверить зависимости через системный pkg.
//!   3. Собрать временный .pkg (его layout) и зарегистрировать через pkg add.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub deps: Vec<String>,
    /// Список файлов относительно корня (опционально; если пусто — берём всё из files/).
    #[serde(default)]
    pub files: Vec<String>,
}

/// `lr -U file.lr`.
pub async fn install(lr_path: &str) -> Result<()> {
    let src = Path::new(lr_path);
    if !src.exists() {
        bail!("-U: файл не найден: {lr_path}");
    }

    // 1. Распаковка.
    let work = tempfile::tempdir().context("создание временного каталога")?;
    unpack(src, work.path())?;

    // 2. Манифест.
    let manifest_path = work.path().join("manifest.toml");
    let manifest: Manifest = toml::from_str(
        &std::fs::read_to_string(&manifest_path).context("чтение manifest.toml")?,
    )
    .context("разбор manifest.toml")?;

    eprintln!("lr: {} {} ", manifest.name, manifest.version);

    // 3. Проверка зависимостей через pkg.
    if !manifest.deps.is_empty() {
        check_deps(&manifest.deps)?;
    }

    // 4. Сборка временного .pkg и установка.
    let pkg_file = build_pkg(&manifest, work.path())?;
    crate::register::pkg_add_local(&[pkg_file.to_string_lossy().to_string()])?;

    eprintln!("lr: {} установлен", manifest.name);
    Ok(())
}

/// Распаковать .lr (zstd + tar) в dest.
fn unpack(src: &Path, dest: &Path) -> Result<()> {
    let file = std::fs::File::open(src).context("открытие .lr")?;
    let decoder = zstd::Decoder::new(file).context("zstd-декодер")?;
    let mut archive = tar::Archive::new(decoder);
    archive.unpack(dest).context("распаковка tar")?;
    Ok(())
}

/// Проверить зависимости через `pkg info` (установлены ли).
fn check_deps(deps: &[String]) -> Result<()> {
    let mut missing = Vec::new();
    for dep in deps {
        let ok = std::process::Command::new("pkg")
            .args(["info", "-e", dep])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if !ok {
            missing.push(dep.clone());
        }
    }
    if !missing.is_empty() {
        bail!("не установлены зависимости: {}", missing.join(", "));
    }
    Ok(())
}

/// Собрать временный .pkg из распакованного каталога.
///
/// FreeBSD .pkg — это xar/tar-архив с +MANIFEST и файлами. Проще всего
/// сгенерировать минимальный +MANIFEST и упаковать через `pkg create`.
fn build_pkg(manifest: &Manifest, work: &Path) -> Result<PathBuf> {
    let files_dir = work.join("files");
    if !files_dir.exists() {
        bail!("в .lr нет каталога files/");
    }

    // Список файлов: из манифеста или сканированием files/.
    let files = collect_files(manifest, &files_dir);

    // Формируем +MANIFEST (yuplist-совместимый формат pkg).
    let manifest_txt = render_pkg_manifest(manifest, &files);

    // Собираем дерево для pkg create: +MANIFEST + файлы.
    let stage = tempfile::tempdir()?;
    std::fs::write(stage.path().join("+MANIFEST"), manifest_txt)?;

    // Копируем files/* в stage (сохраняя структуру).
    copy_tree(&files_dir, stage.path())?;

    let out = std::env::temp_dir().join(format!("{}-{}.pkg", manifest.name, manifest.version));
    // pkg create -f <manifest> -o <outdir> -p <rootdir>
    let status = std::process::Command::new("pkg")
        .args([
            "create",
            "-f",
            stage.path().join("+MANIFEST").to_str().unwrap_or(""),
            "-o",
            stage.path().to_str().unwrap_or("."),
            "-p",
            stage.path().to_str().unwrap_or("."),
        ])
        .status()
        .context("pkg create")?;
    if !status.success() {
        bail!("pkg create не сработал");
    }

    // pkg create кладёт .pkg в -o каталог с именем из +MANIFEST.
    let created = stage.path().join(format!("{}-{}.pkg", manifest.name, manifest.version));
    if created.exists() {
        std::fs::rename(&created, &out)?;
        Ok(out)
    } else {
        // Fallback: ищем любой .pkg.
        for e in walkdir::WalkDir::new(stage.path()) {
            let e = e?;
            if e.path().extension().and_then(|s| s.to_str()) == Some("pkg") {
                std::fs::rename(e.path(), &out)?;
                return Ok(out);
            }
        }
        bail!("pkg create не создал .pkg");
    }
}

/// Сформировать содержимое +MANIFEST для pkg.
fn render_pkg_manifest(m: &Manifest, files: &[String]) -> String {
    let mut s = String::new();
    s.push_str(&format!("name: {}\n", m.name));
    s.push_str(&format!("version: {}\n", m.version));
    s.push_str("origin: local/larus\n");
    s.push_str("comment: ");
    s.push_str(m.description.as_deref().unwrap_or(&m.name));
    s.push('\n');
    s.push_str("arch: amd64\n");
    s.push_str("www: https://github.com/neverjoskiy/larusos\n");
    s.push_str("maintainer: root@larusos\n");
    s.push_str("prefix: /usr/local\n");
    if !m.deps.is_empty() {
        s.push_str("deps:\n");
        for d in &m.deps {
            s.push_str(&format!("  - name: {d}\n    origin: local/{d}\n    version: \"*\"\n"));
        }
    }
    // Список файлов.
    s.push_str("files:\n");
    for f in files {
        s.push_str(&format!("  - {f}\n"));
    }
    s
}

/// Собрать список файлов: из manifest.files, иначе — отсканировать files_dir.
fn collect_files(m: &Manifest, files_dir: &Path) -> Vec<String> {
    if !m.files.is_empty() {
        return m.files.clone();
    }
    let mut out = Vec::new();
    for entry in walkdir::WalkDir::new(files_dir).into_iter().filter_map(Result::ok) {
        let p = entry.path();
        if p.is_file() {
            if let Ok(rel) = p.strip_prefix(files_dir) {
                // Путь относительно / (без ведущего "./").
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    out
}

/// Рекурсивно скопировать дерево.
fn copy_tree(src: &Path, dest: &Path) -> Result<()> {
    std::fs::create_dir_all(dest)?;
    for entry in walkdir::WalkDir::new(src).into_iter().filter_map(Result::ok) {
        let path = entry.path();
        let rel = path.strip_prefix(src).context("strip_prefix")?;
        let target = dest.join(rel);
        if path.is_dir() {
            std::fs::create_dir_all(&target)?;
        } else if path.is_file() {
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(path, &target)?;
        }
    }
    Ok(())
}
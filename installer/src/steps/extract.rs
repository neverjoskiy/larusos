//! Распаковка образа системы на целевой диск и финализация.

use std::path::Path;

use anyhow::{Context, Result};

use super::util::run;
use super::InstallConfig;

/// Распаковать образ системы (rootfs.txz или ISO) в /mnt.
///
/// Образ содержит полную файловую систему LarusOS (с ядром LARUS).
/// Поддерживается .txz (tar) и .iso (монтируется через mdconfig).
pub fn unpack(cfg: &InstallConfig) -> Result<()> {
    let image = Path::new(&cfg.image);
    if !image.exists() {
        // Если образ не задан явно — попробовать найти LarusOS.iso рядом.
        return unpack_iso_fallback();
    }

    match image.extension().and_then(|e| e.to_str()) {
        Some("txz") | Some("tar") | Some("gz") | Some("xz") => unpack_txz(image),
        Some("iso") => unpack_iso(image),
        _ => unpack_iso_fallback(),
    }
}

fn unpack_txz(image: &Path) -> Result<()> {
    run(
        "tar",
        &[
            "-C",
            "/mnt",
            "--unlink",
            "-xpf",
            image.to_str().unwrap_or(""),
        ],
    )
    .with_context(|| "распаковка rootfs.txz")?;
    Ok(())
}

fn unpack_iso(iso: &Path) -> Result<()> {
    // Монтируем ISO через mdconfig, затем копируем rootfs.
    let out = std::process::Command::new("mdconfig")
        .args(["-a", "-t", "vnode", "-f", iso.to_str().unwrap_or("")])
        .output()
        .context("mdconfig")?;
    if !out.status.success() {
        return unpack_iso_fallback();
    }
    let md = String::from_utf8_lossy(&out.stdout).trim().to_string();
    // md0 → /dev/md0
    let dev = format!("/dev/{md}");

    run("mkdir", &["-p", "/mnt/iso"])?;
    run("mount", &["-t", "cd9660", &dev, "/mnt/iso"])?;

    // Копируем содержимое (cp -a сохраняет права/симлинки).
    run_inherit("cp", &["-a", "/mnt/iso/.", "/mnt/"])?;

    run("umount", &["/mnt/iso"])?;
    run("mdconfig", &["-d", "-u", &md])?;
    Ok(())
}

fn unpack_iso_fallback() -> Result<()> {
    // Не нашли образ — пробуем смонтировать /run/larusos/LarusOS.iso.
    let iso = "/run/larusos/LarusOS.iso";
    if Path::new(iso).exists() {
        return unpack_iso(Path::new(iso));
    }
    Err(anyhow::anyhow!(
        "образ системы не найден (ожидался {} или LarusOS.iso)",
        cfg_image_hint()
    ))
}

fn cfg_image_hint() -> &'static str {
    "/run/larusos/rootfs.txz"
}

fn run_inherit(prog: &str, args: &[&str]) -> Result<()> {
    super::util::run_inherit(prog, args)
}

/// Финализация: запись fstab, настройка loader.conf в установленной системе.
pub fn finalize(cfg: &InstallConfig) -> Result<()> {
    // Каталог /etc должен существовать до записи fstab.
    std::fs::create_dir_all("/mnt/etc").context("создание /mnt/etc")?;

    let fstab = match cfg.fs {
        super::FsChoice::Zfs => {
            "# LarusOS fstab (ZFS)\nproc /proc procfs rw 0 0\n".to_string()
        }
        super::FsChoice::Ufs => {
            let root = format!("{}p3", cfg.disk);
            format!("# LarusOS fstab (UFS)\n{root} / ufs rw 1 1\nproc /proc procfs rw 0 0\n")
        }
    };
    std::fs::write("/mnt/etc/fstab", fstab).context("запись /mnt/etc/fstab")?;

    Ok(())
}
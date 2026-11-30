//! Разметка диска под UFS + EFI.

use anyhow::{Context, Result};

use super::util::run;
use super::InstallConfig;

/// Шаг 1: разметка GPT.
///
/// Раскладка:
///   ada0p1  EFI (512K)
///   ada0p2  freebsd-boot (256K)
///   ada0p3  freebsd-ufs  — корень
pub fn layout(cfg: &InstallConfig) -> Result<()> {
    let disk = &cfg.disk;

    let _ = run("gpart", &["destroy", "-F", disk]);

    run("gpart", &["create", "-s", "gpt", disk])
        .with_context(|| format!("gpart create на {disk}"))?;
    run(
        "gpart",
        &["add", "-t", "efi", "-s", "512k", "-a", "4k", "-l", "efi", disk],
    )?;
    run(
        "gpart",
        &[
            "add",
            "-t",
            "freebsd-boot",
            "-s",
            "256k",
            "-a",
            "4k",
            "-l",
            "gptboot",
            disk,
        ],
    )?;
    run(
        "gpart",
        &["add", "-t", "freebsd-ufs", "-a", "4k", "-l", "root", disk],
    )?;

    run("gpart", &["bootcode", "-b", "/boot/pmbr", disk])?;
    let boot_part = format!("{disk}p2");
    run("gpart", &["bootcode", "-p", "/boot/gptboot", &boot_part])?;

    Ok(())
}

/// Шаг 2: newfs + монтирование.
pub fn format(cfg: &InstallConfig) -> Result<()> {
    let disk = &cfg.disk;
    let root_part = format!("{disk}p3");

    // UFS2 с SU+J (soft updates + journal), метка rootfs.
    run(
        "newfs",
        &["-U", "-L", "rootfs", "-J", &root_part],
    )
    .with_context(|| "newfs")?;

    run("mkdir", &["-p", "/mnt"])?;
    run("mount", &[&root_part, "/mnt"])?;

    Ok(())
}
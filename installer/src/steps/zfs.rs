//! Разметка диска под ZFS (Root-on-ZFS, пул `zroot`).

use anyhow::{Context, Result};

use super::util::run;
use super::InstallConfig;

/// Шаг 1: разметка GPT + загрузочные разделы.
///
/// Раскладка:
///   ada0p1  EFI (512K)  — ESP, тип efi
///   ada0p2  freebsd-boot (256K) — загрузчик BIOS
///   ada0p3  freebsd-zfs  — весь остаток под zroot
pub fn layout(cfg: &InstallConfig) -> Result<()> {
    let disk = &cfg.disk;

    // Очистка предыдущей разметки (best-effort, не фатально).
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
        &["add", "-t", "freebsd-zfs", "-a", "4k", "-l", "zroot", disk],
    )?;

    // Записать загрузчик в freebsd-boot (BIOS).
    run("gpart", &["bootcode", "-b", "/boot/pmbr", disk])?;
    // pN — индекс freebsd-boot раздела (p2 в нашей раскладке).
    let boot_part = format!("{disk}p2");
    run("gpart", &["bootcode", "-p", "/boot/gptboot", &boot_part])?;

    Ok(())
}

/// Шаг 2: создать пул zroot и датасеты.
pub fn create_datasets(cfg: &InstallConfig) -> Result<()> {
    let disk = &cfg.disk;
    let zfs_part = format!("{disk}p3");

    // Создаём пул. -O: базовые свойства, -R: альт-корень для установки.
    run(
        "zpool",
        &[
            "create",
            "-f",
            "-O",
            "compress=lz4",
            "-O",
            "atime=off",
            "-O",
            "mountpoint=/",
            "-R",
            "/mnt",
            "zroot",
            &zfs_part,
        ],
    )
    .with_context(|| "zpool create zroot")?;

    // Все датасеты создаём с mountpoint=legacy и монтируем вручную в /mnt.
    // Это стандартный подход bsdinstall и он предсказуем.
    // (name, mountpoint)
    let datasets = [
        ("zroot/ROOT/default", "/"),
        ("zroot/home", "/home"),
        ("zroot/var", "/var"),
        ("zroot/usr", "/usr"),
        ("zroot/usr/local", "/usr/local"),
        ("zroot/var/log", "/var/log"),
        ("zroot/var/audit", "/var/audit"),
        ("zroot/var/tmp", "/var/tmp"),
        ("zroot/tmp", "/tmp"),
    ];

    for (name, _mp) in datasets.iter() {
        run("zfs", &["create", "-o", "mountpoint=legacy", name])
            .with_context(|| format!("zfs create {name}"))?;
    }

    // Устанавливаем bootfs.
    run("zpool", &["set", "bootfs=zroot/ROOT/default", "zroot"])?;

    // Монтируем в /mnt: сначала корень, затем остальные по возрастанию пути.
    run("mkdir", &["-p", "/mnt"])?;
    run("mount", &["-t", "zfs", "zroot/ROOT/default", "/mnt"])?;
    for (name, mp) in datasets.iter().skip(1) {
        let target = format!("/mnt{mp}");
        run("mkdir", &["-p", &target])?;
        run("mount", &["-t", "zfs", name, &target])
            .with_context(|| format!("mount {name} на {target}"))?;
    }

    Ok(())
}
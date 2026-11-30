//! Установка загрузчика: loader.efi в EFI-раздел + BIOS gptboot.

use anyhow::{Context, Result};

use super::util::run;
use super::InstallConfig;

pub fn install(cfg: &InstallConfig) -> Result<()> {
    let disk = &cfg.disk;
    let efi_part = format!("{disk}p1");

    // 1. Форматируем ESP (FAT32) и монтируем.
    run("newfs_msdos", &["-F", "32", "-L", "EFISYS", &efi_part])
        .with_context(|| "newfs_msdos ESP")?;

    run("mkdir", &["-p", "/mnt/efi"])?;
    run("mount", &["-t", "msdosfs", &efi_part, "/mnt/efi"])?;

    // 2. Раскладываем loader.efi как /efi/boot/bootx64.efi (UEFI-стандарт).
    run("mkdir", &["-p", "/mnt/efi/efi/boot"])?;
    run(
        "cp",
        &["/mnt/boot/loader.efi", "/mnt/efi/efi/boot/bootx64.efi"],
    )
    .with_context(|| "копирование loader.efi")?;

    // Также дублируем в /boot/loader.efi на всякий случай.
    run("cp", &["/mnt/boot/loader.efi", "/mnt/efi/boot/loader.efi"])?;

    run("umount", &["/mnt/efi"])?;

    // 3. BIOS-загрузчик уже записан на этапе layout (gptboot/pmbr).
    //    Здесь убеждаемся, что /boot/loader на месте.
    if !std::path::Path::new("/mnt/boot/loader").exists() {
        return Err(anyhow::anyhow!("/mnt/boot/loader отсутствует"));
    }

    Ok(())
}
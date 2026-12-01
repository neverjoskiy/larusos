# Установщик LarusOS (larusos-installer)

TUI-установщик на **Rust + ratatui**. Пошаговый мастер установки системы на диск.
Файлы: `installer/src/`.

---

## 1. Возможности

- Определение дисков: `sysctl kern.disks` (fallback `geom disk list`).
- Выбор ФС: **ZFS** (zroot, Root-on-ZFS) по умолчанию или **UFS2 + EFI**.
- Разметка через `gpart` (GPT: EFI + freebsd-boot + zfs/ufs).
- Распаковка образа системы (rootfs.txz или LarusOS.iso через mdconfig).
- Настройка: hostname, пользователь (wheel), пароли root/пользователя,
  часовой пояс, раскладка.
- Установка загрузчика: `loader.efi` → ESP (`/efi/boot/bootx64.efi`).

---

## 2. Структура кода

```
installer/src/
├── main.rs          # Терминал (raw mode, alternate screen), главный цикл
├── app.rs           # Конечный автомат экранов (App, Screen, handle_events)
├── disk.rs          # Определение дисков (list_disks, disk_size_bytes)
├── ui.rs            # Отрисовка (ratatui: Block, List, Gauge, Paragraph)
└── steps/
    ├── mod.rs       # InstallConfig, FsChoice, install()
    ├── util.rs      # run()/run_inherit() — обёртки над Command
    ├── zfs.rs       # layout() + create_datasets() — zroot
    ├── ufs.rs       # layout() + format() — UFS2
    ├── extract.rs   # unpack() — распаковка txz/iso
    ├── users.rs     # configure() — hostname, tz, keymap, пароли
    └── bootloader.rs# install() — loader.efi в ESP
```

---

## 3. Экраны мастера (app.rs)

```
Welcome → SelectDisk → SelectFs → Configure → Confirm → Installing → Done
```

| Экран | Что показывает | Клавиши |
|-------|---------------|---------|
| Welcome | Приветствие, предупреждение | Enter — начать, q — выход |
| SelectDisk | Список дисков (имя + размер) | ↑/↓ — выбор, Enter — далее |
| SelectFs | ZFS / UFS | ←/→ — выбор, Enter — далее |
| Configure | Параметры (hostname, юзер, tz, раскладка) | Enter — далее |
| Confirm | Сводка + предупреждение об уничтожении | y — установить, n — назад |
| Installing | Прогресс-бар + статус | — |
| Done | Результат | Enter — закрыть |

Глобально: Ctrl-C — выход, Esc — назад.

---

## 4. Шаги установки (steps/mod.rs)

`install(cfg, progress)`:
1. `zfs::layout` или `ufs::layout` — разметка gpart.
2. `zfs::create_datasets` или `ufs::format` — ФС + монтирование.
3. `extract::unpack` — распаковка образа.
4. `users::configure` — hostname, tz, keymap, пароли.
5. `bootloader::install` — loader.efi в ESP.
6. `extract::finalize` — fstab.

`progress(p, msg)` — callback для UI (0..=100).

---

## 5. ZFS (steps/zfs.rs)

Раскладка GPT:
- `ada0p1` EFI (512K)
- `ada0p2` freebsd-boot (256K)
- `ada0p3` freebsd-zfs (остаток)

Датасеты (mountpoint=legacy):
- `zroot/ROOT/default` → `/`
- `zroot/home` → `/home`
- `zroot/var` → `/var`
- `zroot/usr` → `/usr`
- `zroot/usr/local` → `/usr/local`
- `zroot/var/log`, `zroot/var/audit`, `zroot/var/tmp`, `zroot/tmp`

Свойства: `compress=lz4`, `atime=off`, `bootfs=zroot/ROOT/default`.

---

## 6. UFS (steps/ufs.rs)

- `ada0p1` EFI, `ada0p2` freebsd-boot, `ada0p3` freebsd-ufs.
- `newfs -U -L rootfs -J` (SU+J).
- Монтирование в `/mnt`.

---

## 7. Распаковка (steps/extract.rs)

- `.txz`/`.tar` — `tar -C /mnt --unlink -xpf`.
- `.iso` — `mdconfig` + `mount -t cd9660` + `cp -a` + `umount` + `mdconfig -d`.
- Fallback: `/run/larusos/LarusOS.iso`.

---

## 8. Пользователи (steps/users.rs)

- `set_hostname` — rc.conf + /etc/hosts.
- `set_timezone` — cp /usr/share/zoneinfo.
- `set_keymap` — rc.conf keymap.
- `set_root_password` — `chroot /mnt pw user mod root -h 0` (stdin).
- `create_user` — `chroot /mnt pw useradd -g wheel -G wheel,operator`.
- `append_rc` — добавить/переопределить ключ в rc.conf.

---

## 9. Загрузчик (steps/bootloader.rs)

- `newfs_msdos -F 32` на ESP.
- `mount -t msdosfs`.
- `loader.efi` → `/efi/boot/bootx64.efi` + `/efi/boot/loader.efi`.
- BIOS gptboot уже записан на этапе layout.

---

## 10. Сборка

Только в FreeBSD VM/CI:
```sh
cd installer && cargo build --release
# → target/release/larusos-installer
```

Зависимости: `ratatui`, `crossterm`, `nix` (user), `anyhow`, `env_logger` — все чистый Rust.

---

## 11. Запуск
От root, в установочной среде (ISO):
```sh
larusos-installer
```

Образ по умолчанию: `/run/larusos/rootfs.txz` или `/run/larusos/LarusOS.iso`.

---

## 12. Ограничения
- Не тестировался на реальном железе (только компиляция в CI).
- Прогресс обновляется после установки (closure пишет в локальные переменные, не в self напрямую).
- UEFI-загрузка зависит от корректного ESP.
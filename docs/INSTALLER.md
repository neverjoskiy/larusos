# Установщик LarusOS (larusos-installer)

TUI-установщик на **Rust + ratatui**. Пошаговый мастер.

## Возможности

- Определение дисков: `sysctl kern.disks` (fallback `geom disk list`).
- Выбор ФС: **ZFS** (zroot, Root-on-ZFS) по умолчанию или **UFS2 + EFI**.
- Разметка через `gpart` (GPT: EFI + freebsd-boot + zfs/ufs).
- Распаковка образа системы (rootfs.txz или LarusOS.iso через mdconfig).
- Настройка: hostname, пользователь (wheel), пароли root/пользователя,
  часовой пояс, раскладка.
- Установка загрузчика: `loader.efi` → ESP (`/efi/boot/bootx64.efi`).

## Структура

```
installer/src/
├── main.rs          # точка входа, терминал, главный цикл
├── app.rs           # конечный автомат экранов
├── disk.rs          # определение дисков
├── ui.rs            # отрисовка (ratatui)
└── steps/
    ├── mod.rs       # InstallConfig, install()
    ├── util.rs      # запуск внешних команд
    ├── zfs.rs       # разметка + датасеты zroot
    ├── ufs.rs       # разметка + newfs UFS
    ├── extract.rs   # распаковка образа
    ├── users.rs     # пользователи/пароли/таймзона/раскладка
    └── bootloader.rs# loader.efi в ESP
```

## Сборка

Только в FreeBSD VM/CI:

```sh
cd installer && cargo build --release
# → target/release/larusos-installer
```

Зависимости: `ratatui`, `crossterm`, `nix`, `libc` — все чистый Rust/FFI,
собираются на FreeBSD без дополнительных библиотек.

## Запуск

От root, в установочной среде (ISO):

```sh
larusos-installer
```

Образ системы по умолчанию ищется в `/run/larusos/rootfs.txz` или
`/run/larusos/LarusOS.iso`. Путь можно задать через `InstallConfig.image`
(в коде) или смонтировав ISO вручную.

## Клавиши

| Экран | Клавиши |
|-------|---------|
| Начало | Enter — начать, q — выход |
| Диск | ↑/↓ — выбор, Enter — далее |
| ФС | ←/→ — ZFS/UFS, Enter — далее |
| Параметры | Enter — далее |
| Подтверждение | y — установить, n — назад |
| Готово | Enter — закрыть |

Глобально: Ctrl-C — выход, Esc — назад.
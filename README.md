# LarusOS

Кастомный десктопный дистрибутив на базе **FreeBSD 15.1 (15-CURRENT)**.

LarusOS — это «из коробки» рабочий десктоп: ядро `LARUS`, собранное под современное
железо, KDE Plasma 6 (Wayland), ZFS Root-on-ZFS, собственный TUI-установщик и
быстрый пакетный менеджер `lr` поверх системного `pkg`.

> ⚠️ Этот репозиторий содержит **только исходники и конфиги**. Ничего не собирается
> и не скачивается локально — все сборки выполняются в GitHub Actions.

## Компоненты

| Компонент | Описание | Документация |
|-----------|----------|--------------|
| Ядро `LARUS` | Кастомный конфиг ядра на базе `GENERIC` | [docs/KERNEL.md](docs/KERNEL.md) |
| `build-iso.sh` | Сборщик загрузочного гибридного ISO (BIOS+UEFI) | [docs/ISO.md](docs/ISO.md) |
| `larusos-installer` | TUI-установщик (Rust + ratatui) | [docs/INSTALLER.md](docs/INSTALLER.md) |
| `lr` | Быстрый пакетный менеджер (Rust + tokio) | [docs/LR.md](docs/LR.md) |
| Linuxulator | Слой совместимости Linux-программ | [docs/LINUX.md](docs/LINUX.md) |
| CI/CD | GitHub Actions пайплайны | [docs/CI.md](docs/CI.md) |

## Быстрый старт (в GitHub Actions)

1. Пуш в `main` → `build-kernel.yml` собирает ядро `LARUS` и публикует `kernel.txz`.
2. `build-utils.yml` собирает `lr` и `larusos-installer` под FreeBSD amd64.
3. `build-iso.yml` скачивает готовое ядро, собирает `LarusOS.iso` и публикует в релиз.

Ядро собирается **отдельным** воркфлоу, поэтому правки системы не ждут долгой
компиляции ядра.

## Лицензия

BSD 2-Clause. См. [LICENSE](LICENSE).
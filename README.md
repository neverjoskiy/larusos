<img src=".github/banner.svg" alt="LarusOS banner" width="1200" />

<div align="center">

[![License](https://img.shields.io/badge/license-BSD--2--Clause-blue.svg)](LICENSE)
[![FreeBSD](https://img.shields.io/badge/FreeBSD-15.1--CURRENT-red.svg?logo=freebsd)](https://www.freebsd.org/)
[![Kernel](https://img.shields.io/badge/kernel-LARUS-green.svg)](docs/KERNEL.md)
[![Installer](https://img.shields.io/badge/installer-Rust%20%2B%20ratatui-orange.svg)](docs/INSTALLER.md)
[![Package Manager](https://img.shields.io/badge/pkg%20manager-lr%20%28pacman--style%29-purple.svg)](docs/LR.md)
[![CI](https://github.com/neverjoskiy/larusos/actions/workflows/build-iso.yml/badge.svg)](https://github.com/neverjoskiy/larusos/actions)
[![Release](https://img.shields.io/github/v/tag/neverjoskiy/larusos?label=release)](https://github.com/neverjoskiy/larusos/releases)

**LarusOS** — кастомный десктопный дистрибутив на базе **FreeBSD 15.1 (15-CURRENT)**:
своё ядро `LARUS`, TUI-установщик, быстрый пакетный менеджер `lr` в стиле pacman,
сборщик загрузочного ISO и слой совместимости Linux.

[Документация](#-документация) · [Архитектура](#-архитектура) · [Быстрый старт](#-быстрый-старт) · [CI/CD](#-cicd)

</div>

---

## 📖 Документация

Каждый компонент описан в отдельном md-файле — нейросеть/разработчик сразу поймёт что где:

| Документ | Что внутри |
|----------|-----------|
| [docs/KERNEL.md](docs/KERNEL.md) | Ядро LARUS: конфиг, что вырезано/добавлено, сборка, брендинг |
| [docs/ISO.md](docs/ISO.md) | Сборщик ISO: модули, пайплайн, makefs, ESP, split для rsync |
| [docs/INSTALLER.md](docs/INSTALLER.md) | TUI-установщик: экраны, ZFS/UFS, gpart, загрузчик |
| [docs/LR.md](docs/LR.md) | Пакетный менеджер lr: команды, -S/-G/-U, формат .lr |
| [docs/LINUX.md](docs/LINUX.md) | Linuxulator: установка, AppImage, ограничения |
| [docs/CI.md](docs/CI.md) | GitHub Actions: 3 воркфлоу, артефакты, почему ядро отдельно |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Общая архитектура, дерево репозитория, связи компонентов |
| [docs/branding.md](docs/branding.md) | Брендинг на всех уровнях (ядро, loader, os-release) |

---

## 🏗️ Архитектура

```
larusos/
├── kernel/          # Ядро LARUS (conf/LARUS, build-kernel.sh)
├── iso/             # Сборщик ISO (build-iso.sh + lib/00..70 + configs + packages)
├── installer/       # TUI-установщик (Rust + ratatui)
├── lr/              # Пакетный менеджер (Rust + tokio + reqwest)
├── linux/           # Linuxulator (install-linux.sh + bin/lr-linux)
├── .github/workflows/  # CI: build-kernel, build-utils, build-iso
├── docs/            # Документация (этот файл + компоненты)
└── tests/           # shellcheck, actionlint, smoke-iso
```

**Связи:**
- `build-kernel` → артефакт `kernel.txz` → `build-iso` (не пересобирает ядро).
- `build-utils` → `lr` + `larusos-installer` → артефакт `larusos-utils`.
- `build-iso` → `LarusOS.iso` (minimal: base + gpu + ядро LARUS).
- Установщик ставит систему на диск, `lr` доустанавливает KDE и софт.

Подробнее: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)

---

## 🚀 Быстрый старт

### CI (рекомендуется)
Пуш в `main` → GitHub Actions собирает всё в облаке (FreeBSD VM). Ничего локально не нужно.

### Локально (только в FreeBSD VM)
```sh
# Ядро
./kernel/build-kernel.sh

# ISO (minimal)
KERNEL_TXZ_URL=<артефакт kernel.txz> ./iso/build-iso.sh

# Утилиты
cd lr && cargo build --release
cd installer && cargo build --release
```

### После установки (доустановка KDE)
```sh
lr -S plasma6-plasma sddm konsole dolphin firefox
```

---

## ⚙️ CI/CD

| Воркфлоу | Что собирает | Артефакт |
|----------|-------------|----------|
| `build-kernel` | Ядро LARUS | `kernel-txz` |
| `build-utils` | lr + larusos-installer | `larusos-utils` |
| `build-iso` | LarusOS.iso (minimal) | `LarusOS-iso` |

База: `vmactions/freebsd-vm@v1` (15.1). Ядро отдельно → ISO не ждёт компиляции ядра.

Подробнее: [docs/CI.md](docs/CI.md)

---

## 📦 Состав ISO (minimal)

- Ядро **LARUS** (брендинг `uname -a` → LARUS)
- Базовая система FreeBSD 15.1
- Видеодрайверы `drm-kmod`
- Загрузчик (BIOS El Torito)
- Сеть (DHCP), sshd, ZFS, Linuxulator

KDE Plasma 6 не влезает в диск CI (~2 ГБ) — доустанавливается через `lr`.

---

## 🛠️ Требования

- **Для CI:** ничего (GitHub Actions).
- **Для локальной сборки:** FreeBSD 15.1 VM, `makefs`, `mtools`, `xorriso` (опц.), Rust (для lr/installer).
- **Для установки:** загрузочный LarusOS.iso, целевой диск.

---

## 📄 Лицензия

BSD 2-Clause. См. [LICENSE](LICENSE).

---

<div align="center">
Сделано с ♥ для FreeBSD · <a href="https://github.com/neverjoskiy/larusos">github.com/neverjoskiy/larusos</a>
</div>
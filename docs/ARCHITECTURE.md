# Архитектура LarusOS

Общий обзор репозитория, назначение каждого каталога, связи между компонентами
и как всё собирается в CI. Читать первым — даёт карту проекта.

---

## 1. Что это

LarusOS — кастомный десктопный дистрибутив на базе **FreeBSD 15.1 (15-CURRENT)**.
Состоит из:

1. **Ядро LARUS** — custom kernel config на базе GENERIC.
2. **Сборщик ISO** (`build-iso.sh`) — собирает загрузочный образ.
3. **TUI-установщик** (`larusos-installer`) — ставит систему на диск.
4. **Пакетный менеджер** (`lr`) — быстрый wrapper над `pkg` в стиле pacman.
5. **Linuxulator** — слой совместимости Linux-программ.
6. **CI/CD** — 3 GitHub Actions воркфлоу.

**Ключевой принцип:** ничего не собирается локально на Windows/хосте разработчика.
Всё компилируется в GitHub Actions (FreeBSD VM). Репозиторий — только исходники и конфиги.

---

## 2. Дерево репозитория

```
larusos/
├── README.md  ·  LICENSE  ·  .gitignore  ·  .gitattributes  ·  Makefile
│
├── .github/
│   ├── banner.svg                    # SVG-баннер для README
│   └── workflows/
│       ├── build-kernel.yml          # Сборка ядра LARUS → kernel.txz
│       ├── build-utils.yml           # Сборка lr + installer → larusos-utils
│       └── build-iso.yml             # Сборка LarusOS.iso → LarusOS-iso
│
├── kernel/
│   ├── conf/LARUS                    # Конфиг ядра (include GENERIC + ident LARUS)
│   ├── build-kernel.sh               # Сборка из src.txz или распаковка kernel.txz
│   └── patches/README.md             # Опциональные патчи (по умолчанию пусто)
│
├── iso/
│   ├── build-iso.sh                  # Главный пайплайн (strict mode, trap)
│   ├── lib/
│   │   ├── 00-common.sh              # Логи, require_cmd, sha256, пути
│   │   ├── 10-fetch.sh               # Скачивание base/kernel/src.txz
│   │   ├── 20-rootfs.sh              # Разворот rootfs, chroot, devfs
│   │   ├── 30-packages.sh            # pkg install онлайн в chroot
│   │   ├── 40-configure.sh           # os-release, rc.conf, loader.conf, sysctl
│   │   ├── 50-kernel.sh              # Установка/сборка ядра LARUS
│   │   ├── 60-esp.sh                 # ESP-образ (make_esp_file / mformat)
│   │   └── 70-image.sh               # makefs cd9660 → ISO
│   ├── overlay/                      # Статические файлы в rootfs (брендинг)
│   ├── packages/lists/{base,desktop,gpu}.txt  # Состав ПО по группам
│   └── configs/FreeBSD.conf          # Репозиторий pkg для chroot
│
├── installer/                        # Rust + ratatui
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs                   # Терминал, главный цикл
│       ├── app.rs                    # Конечный автомат экранов
│       ├── disk.rs                   # Определение дисков (sysctl kern.disks)
│       ├── ui.rs                     # Отрисовка (ratatui widgets)
│       └── steps/
│           ├── mod.rs                # InstallConfig, install()
│           ├── util.rs               # run()/run_inherit() обёртки
│           ├── zfs.rs                # Разметка + датасеты zroot
│           ├── ufs.rs                # Разметка + newfs UFS
│           ├── extract.rs            # Распаковка образа (txz/iso)
│           ├── users.rs              # Пользователи, пароли, таймзона, раскладка
│           └── bootloader.rs         # loader.efi в ESP
│
├── lr/                               # Rust + tokio + reqwest(rustls)
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs                   # Точка входа, tokio runtime
│       ├── cli.rs                    # Ручной парсер аргументов (pacman-стиль)
│       ├── pkg.rs                    # Обёртки pkg + sync_install (-S)
│       ├── rquery.rs                 # Разрешение зависимостей (pkg install -n)
│       ├── download.rs               # Параллельная загрузка (8 потоков)
│       ├── github.rs                 # GitHub Releases (-G)
│       ├── lrpackage.rs              # Формат .lr (-U)
│       ├── progress.rs               # Прогресс-бар (indicatif)
│       └── register.rs               # pkg add -U (локальная установка)
│
├── linux/
│   ├── install-linux.sh              # Настройка Linuxulator
│   └── bin/lr-linux                  # Хелпер запуска AppImage/ELF
│
├── docs/                             # Эта документация
│   ├── ARCHITECTURE.md  ·  KERNEL.md  ·  ISO.md  ·  INSTALLER.md
│   ├── LR.md  ·  LINUX.md  ·  CI.md  ·  branding.md
│
└── tests/
    ├── shellcheck.sh                 # Статический анализ .sh
    ├── actionlint.sh                 # Статический анализ workflow
    └── smoke-iso.sh                  # Дымовой тест ISO
```

---

## 3. Связи компонентов

```
                    ┌─────────────────┐
                    │  build-kernel   │  (workflow)
                    └────────┬────────┘
                             │ артефакт kernel.txz
                             ▼
┌─────────────┐    ┌─────────────────┐    ┌──────────────┐
│ base.txz    │───▶│   build-iso     │───▶│ LarusOS.iso  │
│ (FreeBSD)   │    │  (workflow)     │    │  (артефакт)  │
└─────────────┘    └────────┬────────┘    └──────────────┘
                            │ использует ядро
                            ▼
                   ┌─────────────────┐
                   │  LarusOS.iso    │  (minimal: base+gpu+LARUS)
                   └────────┬────────┘
                            │ загрузка
                            ▼
                   ┌─────────────────┐
                   │ larusos-        │  ставит на диск
                   │ installer       │  (ZFS/UFS + loader.efi)
                   └────────┬────────┘
                            │ установленная система
                            ▼
                   ┌─────────────────┐
                   │      lr         │  доустановка KDE/софта
                   │  (pkg manager)  │  (lr -S plasma6-plasma)
                   └─────────────────┘
```

**Поток данных:**
1. `build-kernel` компилирует ядро → `kernel.txz`.
2. `build-iso` скачивает `base.txz` + берёт `kernel.txz` → rootfs → ISO.
3. Пользователь грузится с ISO → `larusos-installer` ставит на диск.
4. В установленной системе `lr` доустанавливает KDE и приложения.

---

## 4. Почему ядро отдельным воркфлоу

Компиляция ядра FreeBSD — 10-15 минут. Если собирать ядро каждый раз при правке
ISO/пакетов, каждый прогон CI будет долгим. Решение:

- `build-kernel` запускается при правках `kernel/**` → публикует `kernel.txz`.
- `build-iso` скачивает готовый `kernel.txz` (артефакт) → не пересобирает ядро.
- Правки системы (пакеты, конфиги) собираются за минуты.

---

## 5. Сборка в CI (кратко)

| Воркфлоу | Триггер | Что делает | Артефакт |
|----------|---------|-----------|----------|
| `build-kernel` | push `kernel/**` | `build-kernel.sh` → `kernel.txz` | `kernel-txz` |
| `build-utils` | push `lr/**`, `installer/**` | `cargo build --release` | `larusos-utils` |
| `build-iso` | push `iso/**` | rootfs + makefs → ISO | `LarusOS-iso` |

База: `vmactions/freebsd-vm@v1`, release `15.1`.

Подробнее: [docs/CI.md](CI.md)

---

## 6. Ключевые технические решения

- **Ядро:** `include GENERIC` + `ident LARUS` (устойчиво к изменениям GENERIC).
- **ISO:** makefs cd9660 (BIOS El Torito), ESP через mformat. Split на чанки для rsync.
- **Пакеты:** онлайн `pkg install` в chroot (офлайн `pkg -d` ненадёжен на FreeBSD 15).
- **lr:** параллельная загрузка 8 потоков, rustls (без OpenSSL), формат .lr = zstd+tar.
- **Установщик:** ratatui TUI, ZFS по умолчанию, UFS опция.
- **CI:** 3 независимых воркфлоу, ядро отдельно.
# CI/CD (GitHub Actions)

Три независимых воркфлоу. База — `vmactions/freebsd-vm@v1`, релиз **15.1**.
Файлы: `.github/workflows/`.

---

## 1. Воркфлоу

### build-kernel.yml
Собирает ядро `LARUS` из `src.txz`, пакует `/boot` в `kernel.txz`.

- **Триггер:** push в `main` по `kernel/**`, ручной запуск.
- **Шаги:** `kernel/build-kernel.sh` (FROM_PKG=0) → `tar ... boot` → `kernel.txz`.
- **Артефакт:** `kernel-txz`. Опционально релиз `latest-kernel`.

### build-utils.yml
Собирает `lr` и `larusos-installer` (`cargo build --release`).

- **Триггер:** push по `lr/**`, `installer/**`, ручной запуск.
- **Шаги:** `pkg install -y rust` → `cargo build --release` (lr + installer) → `dist/`.
- **Артефакт:** `larusos-utils` (оба бинарника). Опционально релиз `latest-utils`.

### build-iso.yml
Собирает `LarusOS.iso`, **используя готовое ядро** из артефакта `build-kernel`.

- **Триггер:** push по `iso/**`, ручной запуск.
- **Шаги:**
  1. `dawidd6/action-download-artifact` — скачать `kernel.txz` в `work/dist`.
  2. FreeBSD VM: `pkg install mtools xorriso`, `build-iso.sh` (FROM_PKG=1, PKG_GROUPS="base gpu").
  3. Split ISO на чанки 500 МБ (`split -b 500m`).
  4. Хост: `cat iso.part-* > LarusOS.iso`.
  5. Smoke-тест на хосте (размер, маркеры boot/kernel, loader.efi).
- **Артефакт:** `LarusOS-iso`. Опционально релиз `latest-iso`.
- **Fallback:** если артефакт ядра недоступен, тянет `kernel.txz` с зеркала (GENERIC).

---

## 2. Почему ядро отдельно

Компиляция ядра — 10-15 минут. Если собирать ядро каждый раз при правке ISO,
каждый прогон долгий. Решение:
- `build-kernel` запускается при правках `kernel/**` → публикует `kernel.txz`.
- `build-iso` скачивает готовый `kernel.txz` → не пересобирает.
- Правки системы собираются за минуты.

---

## 3. Локальная проверка (без сборки)

```sh
./tests/shellcheck.sh    # shellcheck по .sh
./tests/actionlint.sh    # actionlint по workflow
```

Эти проверки безопасны и не требуют FreeBSD/тулчейна.

---

## 4. Ресурсы VM

`mem: 8192`, `sync: rsync`. Для ISO дополнительно 4 ГБ на smoke-тест.
Ядро — самый долгий шаг, вынесено в отдельный воркфлоу.

---

## 5. Ключевые фиксы CI (для понимания)

- `fetch -a` вместо `-r` (в FreeBSD 15 `-r` = restart, не retry).
- `pkg install` онлайн в chroot (pkg -d ненадёжен).
- Split rootfs/ISO на чанки 500 МБ (rsync copyback рвётся >2.6 ГБ).
- makefs: `efi;boot/loader`, `cd` в rootfs, без `boot-catalogue`.
- ESP: dd 1.44 МБ (FAT12), без `status=none`.
- Smoke-тест на хосте (vmactions cleanup падает на setuid rootfs).
- `reqwest` с фичей `json` (для `Response::json`).
- `ratatui::backend::CrosstermBackend` (не `crossterm::terminal::`).
- `install()` takes `FnMut` (closure mutates captured vars).
- `PKG_CACHEDIR` — env var, не `-o` флаг.

---

## 6. Артефакты

| Артефакт | Размер | Что внутри |
|----------|--------|-----------|
| `kernel-txz` | ~50 МБ | `/boot` (ядро LARUS + модули) |
| `larusos-utils` | ~5 МБ | `lr`, `larusos-installer` |
| `LarusOS-iso` | ~600 МБ (zip) / 1.6 ГБ (ISO) | Загрузочный ISO minimal |
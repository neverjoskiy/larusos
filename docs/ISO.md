# Сборщик ISO (LarusOS.iso)

`iso/build-iso.sh` собирает загрузочный ISO-образ LarusOS.
Модульный пайплайн из 8 этапов. Работает в FreeBSD VM/CI.

---

## 1. Пайплайн

```
10-fetch → 20-rootfs → 30-packages → 40-configure → 50-kernel → 60-esp → 70-image
```

Каждый этап — модуль в `iso/lib/`, подключаемый в `build-iso.sh`.

| Модуль | Что делает |
|--------|-----------|
| `00-common.sh` | Логи, `require_cmd`, `sha256`, `ensure_dir`, пути (`DISTDIR`, `ROOTFS`, `STAGEPKG`) |
| `10-fetch.sh` | Скачивает `base.txz` (и `kernel.txz`/`src.txz`) с зеркала |
| `20-rootfs.sh` | Разворачивает rootfs, готовит chroot (devfs, resolv.conf, pkg repo) |
| `30-packages.sh` | Установка пакетов онлайн: `pkg install` в chroot |
| `40-configure.sh` | Пишет os-release, rc.conf, loader.conf, sysctl.conf, fstab |
| `50-kernel.sh` | Устанавливает готовый ядро из kernel.txz (или собирает из src.txz) |
| `60-esp.sh` | Собирает ESP-образ (make_esp_file / mformat fallback) |
| `70-image.sh` | `makefs` cd9660 → ISO (BIOS El Torito) |

---

## 2. Ключевое: ядро собирается отдельно

По умолчанию `FROM_PKG=1` — ISO берёт **готовый** `kernel.txz` из артефакта
`build-kernel`. Правки системы (пакеты, конфиги) не ждут долгой компиляции ядра.
Сборка из `src.txz` (`FROM_SRC=1`) — медленный fallback.

---

## 3. Этапы подробно

### 3.1. fetch (10-fetch.sh)
- `_fetch` качает через `fetch -a` (auto-retry; в FreeBSD 15 `-r` = restart, не retry).
- Частичный файл удаляется при ошибке.
- `fetch_kernel` сначала проверяет `DISTDIR/kernel.txz` (артефакт), потом `KERNEL_TXZ_URL`.

### 3.2. rootfs (20-rootfs.sh)
- `deploy_rootfs` — `tar -C ROOTFS -xpf base.txz`.
- `setup_chroot` — resolv.conf, `mount devfs`, копирует `FreeBSD.conf` в `/usr/local/etc/pkg/repos/`.
- `chroot_run` — `chroot ROOTFS /usr/bin/env -i PATH=... cmd`.

### 3.3. packages (30-packages.sh)
- Онлайн `pkg install` в chroot (офлайн `pkg -d` ненадёжен на FreeBSD 15 — обновляет сам pkg и не кладёт .pkg в кэш).
- `ASSUME_ALWAYS_YES=yes`, `-y`.
- Группы: `base`, `desktop`, `gpu` (см. `iso/packages/lists/`).

### 3.4. configure (40-configure.sh)
- `write_os_release` — NAME=LarusOS, ID=larusos, HOME_URL.
- `write_rc_conf` — hostname, dbus_enable, sddm_enable, linux_enable, kld_list (i915kms amdgpu), zfs_enable.
- `write_loader_conf` — loader_brand, i915kms_load, kern.vty=vt.
- `write_sysctl_conf` — kern.sched.preemption_thresh, vfs.zfs.arc_max.
- `write_fstab` — procfs, devfs, tmpfs.
- `set_root_password` — опционально (ROOT_PASSWORD).

### 3.5. kernel (50-kernel.sh)
- `FROM_PKG=1` — распаковка `kernel.txz` в rootfs.
- `FROM_PKG=0` — вызов `kernel/build-kernel.sh` с `DESTDIR=ROOTFS`.

### 3.6. esp (60-esp.sh)
- `locate_install_boot` — ищет `install-boot.sh` (в src.txz или /usr/src).
- `make_esp` — через `make_esp_file` (если найден) или `_make_esp_manual` (mformat).
- `_make_esp_manual` — `dd` 1.44 МБ (FAT12 minimum) + `mformat -F ::` + `mcopy`.

### 3.7. image (70-image.sh)
- `makefs -t cd9660` с `bootimage=efi;boot/loader` (amd64 = efi).
- `cd` в rootfs (makefs lstat bootimage CWD-относительный).
- Без `boot-catalogue` (нет в FreeBSD 15).
- Результат: `work/img/LarusOS.iso` (BIOS El Torito).

---

## 4. Очистка и split (для CI)

Перед ESP/ISO:
- Удаляются `work/src`, `*.txz`, `ROOTFS/var/cache/pkg`, man/doc/locale.
- Диагностика: `df -h`, `du -sh ROOTFS`.

В CI (build-iso.yml):
- ISO разбивается на чанки по 500 МБ (`split -b 500m`) — rsync copyback рвётся >2.6 ГБ.
- Хост собирает ISO обратно (`cat work/iso.part-* > work/LarusOS.iso`).

---

## 5. Запуск

### CI
`build-iso.yml` — скачивает `kernel.txz` (артефакт), собирает rootfs + ISO.

### Вручную (FreeBSD VM)
```sh
# Обычный путь (готовое ядро):
KERNEL_TXZ_URL=https://.../kernel.txz ./iso/build-iso.sh

# Медленный путь (сборка ядра здесь же):
FROM_SRC=1 ./iso/build-iso.sh

# Только rootfs (для отладки):
./iso/build-iso.sh rootfs-only
```

Переменные: `ARCH`, `FREEBSD_VER` (15.1-RELEASE), `MIRROR`, `WORKDIR`, `ROOTFS`, `ISO_NAME`, `FROM_PKG`, `KERNEL_TXZ_URL`, `PKG_GROUPS`, `ROOT_PASSWORD`.

---

## 6. Состав ISO

**Minimal (CI):** base + gpu + ядро LARUS. KDE не влезает в диск CI (~2 ГБ).
После установки: `lr -S plasma6-plasma sddm konsole dolphin firefox`.

---

## 7. Проверка
```sh
./tests/smoke-iso.sh work/img/LarusOS.iso    # базовая
QEMU=1 ./tests/smoke-iso.sh ...              # с загрузкой (опц.)
```

---

## 8. Ограничения
- ISO — BIOS El Torito (makefs не умеет UEFI-гибрид; для UEFI нужен xorriso-пересбор).
- ESP собирается, но `bootx64.efi` может отсутствовать (UEFI-загрузка требует доработки).
- `pkg -d` офлайн ненадёжен — используется онлайн `pkg install`.
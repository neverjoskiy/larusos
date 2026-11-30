# Сборка ISO (LarusOS.iso)

`iso/build-iso.sh` собирает загрузочный гибридный ISO (BIOS + UEFI).

## Пайплайн

```
10-fetch → 20-rootfs → 30-packages → 40-configure → 50-kernel → 60-esp → 70-image
```

Каждый этап — модуль в `iso/lib/`, подключаемый в `build-iso.sh`.

| Модуль | Что делает |
|--------|-----------|
| `10-fetch.sh` | Скачивает `base.txz` (и `kernel.txz`/`src.txz`) |
| `20-rootfs.sh` | Разворачивает rootfs, готовит chroot (devfs, resolv.conf, pkg repo) |
| `30-packages.sh` | Офлайн-установка пакетов: `pkg -d` на хосте → `pkg add -U` в chroot |
| `40-configure.sh` | Пишет os-release, rc.conf, loader.conf, sysctl.conf, fstab |
| `50-kernel.sh` | Устанавливает готовое ядро (или собирает из src.txz) |
| `60-esp.sh` | Собирает ESP-образ через `make_esp_file` |
| `70-image.sh` | `makefs` cd9660 с El Torito (BIOS) + ESP (UEFI) |

## Ключевое: ядро собирается отдельно

По умолчанию `FROM_PKG=1` — ISO берёт **готовый** `kernel.txz` из артефакта
воркфлоу `build-kernel`. Это значит, что правки системы (пакеты, конфиги) не
ждут долгой компиляции ядра. Сборка из `src.txz` (`FROM_SRC=1`) — медленный
fallback для локальной отладки.

## Запуск (в FreeBSD VM / CI)

```sh
# Обычный путь (готовое ядро из артефакта):
KERNEL_TXZ_URL=https://.../kernel.txz ./iso/build-iso.sh

# Медленный путь (сборка ядра здесь же):
FROM_SRC=1 ./iso/build-iso.sh
```

Результат: `work/img/LarusOS.iso`.

## Требования к хосту сборки

- FreeBSD 15.x (VM/CI).
- Команды: `makefs`, `tar`, `fetch`, `chroot`, `pkg` (всё в base).
- Для fallback-ESP: `mtools` (`mformat`/`mcopy`) — опционально.

## Проверка

```sh
./tests/smoke-iso.sh work/img/LarusOS.iso
QEMU=1 ./tests/smoke-iso.sh work/img/LarusOS.iso   # с загрузкой в QEMU
```

## Безопасность

Скрипт монтирует `devfs` в chroot и размонтирует его через `trap ... EXIT`.
Не запускайте его на хосте, где `work/rootfs` — важный каталог: он будет
перезаписан.
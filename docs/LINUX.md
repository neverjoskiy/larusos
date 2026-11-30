# Слой совместимости Linux (Linuxulator)

LarusOS включает Linuxulator для запуска Linux-программ.

## Установка

```sh
./linux/install-linux.sh
```

Скрипт:
- включает `linux_enable="YES"` в rc.conf;
- добавляет `linux linux64` в `kld_list`;
- устанавливает `linux_base-rl9` (Rocky Linux 9 userland);
- прописывает `/compat/linux` в `/etc/fstab` (devfs, tmpfs, fdescfs,
  linprocfs, linsysfs);
- выполняет `mount -al` и `kldload`.

## Запуск Linux-бинарников и AppImage

`linux/bin/lr-linux` — хелпер:

```sh
lr-linux ./SomeApp.AppImage          # AppImage → --appimage-extract + запуск
lr-linux /path/to/linux-elf-binary   # ELF → запуск через /compat/linux
```

### Про AppImage

FreeBSD не имеет нативного `/dev/fuse`, поэтому AppImage type-2 (который
монтирует squashfs через FUSE) обычно **не запускается напрямую**. Хелпер
извлекает AppImage (`--appimage-extract`) и запускает `AppRun` из
`squashfs-root`. AppImage type-1 (самораспаковывающийся) может работать
напрямую.

### Проверка

```sh
sysctl kern.features.linux     # → 1, если Linuxulator активен
```

## Ограничения

- Не все Linux-программы работают: syscall-покрытие неполное.
- Графические Linux-приложения требуют настроенного X/Wayland и
 `/compat/linux` с корректными devfs-правилами.
- Для FUSE-ФС нужен `fusefs-libs` + `kldload fusefs` (отдельно от AppImage).
# Слой совместимости Linux (Linuxulator)

LarusOS включает Linuxulator для запуска Linux-программ.
Файлы: `linux/install-linux.sh`, `linux/bin/lr-linux`.

---

## 1. Установка

```sh
./linux/install-linux.sh
```

Скрипт делает:
1. `linux_enable="YES"` в rc.conf (`sysrc`).
2. `kld_list += linux linux64` (если ещё нет).
3. Установка `linux_base-rl9` (Rocky Linux 9 userland) через `pkg install`.
4. Прописывает `/compat/linux` в `/etc/fstab`:
   ```
   devfs          /compat/linux/dev      devfs   rw,late         0 0
   tmpfs          /compat/linux/dev/shm  tmpfs   rw,late,size=1g,mode=1777 0 0
   fdescfs        /compat/linux/dev/fd   fdescfs rw,late,linrdlnk 0 0
   linprocfs      /compat/linux/proc     linprocfs rw,late     0 0
   linsysfs       /compat/linux/sys      linsysfs  rw,late     0 0
   ```
5. `mount -al` + `kldload linux linux64`.

Идемпотентен — можно запускать повторно.

---

## 2. Запуск Linux-бинарников и AppImage

`linux/bin/lr-linux` — хелпер:

```sh
lr-linux ./SomeApp.AppImage          # AppImage → --appimage-extract + запуск
lr-linux /path/to/linux-elf-binary   # ELF → запуск через /compat/linux
```

### AppImage
FreeBSD не имеет нативного `/dev/fuse` как в Linux, поэтому AppImage type-2
(монтирует squashfs через FUSE) обычно **не запускается напрямую**. Хелпер:
1. `--appimage-extract` → `squashfs-root/`.
2. Поиск `AppRun` или первого исполняемого ELF.
3. Запуск.

AppImage type-1 (самораспаковывающийся) может работать напрямую.

### ELF
Проверка `sysctl kern.features.linux` → запуск через `/compat/linux`.

---

## 3. Проверка

```sh
sysctl kern.features.linux     # → 1, если Linuxulator активен
```

---

## 4. Ограничения

- Не все Linux-программы работают: syscall-покрытие неполное.
- Графические Linux-приложения требуют настроенного X/Wayland и
  `/compat/linux` с корректными devfs-правилами.
- Для FUSE-ФС нужен `fusefs-libs` + `kldload fusefs` (отдельно от AppImage).
- AppImage type-2 не монтируется — только extract+run.
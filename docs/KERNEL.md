# Ядро LARUS

Кастомный конфиг ядра LarusOS на базе `GENERIC` FreeBSD 15.1 (15-CURRENT).
Файл: `kernel/conf/LARUS`. Сборка: `kernel/build-kernel.sh`.

---

## 1. Философия

Вместо копирования сотен строк `GENERIC` конфиг `LARUS` **включает** GENERIC
и точечно корректирует:

```sh
include GENERIC
ident LARUS
nooptions ...
nodevice ...
options ZFS
device crypto
```

**Плюсы:**
- Устойчивость к изменениям GENERIC между релизами.
- Минимальный размер конфига (~100 строк вместо ~600).
- Наглядность отличий от GENERIC.

---

## 2. Что меняется

### 2.1. Брендинг
`ident LARUS` задаёт `kern.ident`. Это поле, которое `uname -a` показывает как
имя ядра, и баннер загрузки (`FreeBSD LARUS ...`). Никаких иных механизмов
брендинга ядра в config(5) нет.

### 2.2. Снятие отладки (15-CURRENT)
В 15-CURRENT `GENERIC` начинается с `include "std.debug"`, который включает
`INVARIANTS`, `WITNESS`, `DDB`, `GDB`, `DEADLKRES`, `BUF_TRACKING`, `KTR` и др.
Для релиза они вредны (производительность, размер). `LARUS` снимает их через
`nooptions`. Для отладочной сборки закомментируйте соответствующие строки.

### 2.3. Устаревшие ABI
Снимаются `COMPAT_FREEBSD4..13`, остаётся `COMPAT_FREEBSD32` (32-битные бинарники).

### 2.4. Десктоп
- `options ZFS` + `device crypto` — ZFS Root-on-ZFS.
- `device sound` + `device snd_hda` — HD Audio.
- `device vt` + `vt_efifb` + `vt_vga` + `vga` — VT-консоль (UEFI/BIOS).
- `PREEMPTION` и `SCHED_ULE` уже в GENERIC — не дублируем.

### 2.5. Вырезанное легаси
Floppy/parallel (`fdc`, `ppc`, `ppbus`, `lpt`, `ppi`), старые SCSI
(`ahc`, `ahd`, `sym`, `isp`, `mpt`, `mps`, `mpr`), старые RAID
(`aac`, `aacraid`, `ciss`, `ida`, `mfi`), древние NIC (`xl`, `sis`, `ste`,
`dc`, `fxp`, `sk`), legacy syscons (`sc`).

> В GENERIC 15 уже **отсутствуют** `aic`, `ncr`, `amr`, `ed`, `sio`, `igb` и ряд
> других — `nodevice` по ним был бы no-op, поэтому их тут нет. Современные
> `igc`, `mpi3mr` остаются. `nodevice snd_*` не перечисляются явно — набор
> меняется между релизами, а `nodevice` по отсутствующему устройству фатален.

---

## 3. Файл конфига

Полный конфиг: [kernel/conf/LARUS](../kernel/conf/LARUS).

Структура:
1. `include GENERIC` + `ident LARUS`.
2. `nooptions` — снятие debug + старых COMPAT_FREEBSD.
3. `options ZFS` + `device crypto`.
4. `device sound` + `snd_hda`, `vt` + `vt_efifb` + `vga`.
5. `nodevice` — легаси-железо.

---

## 4. Сборка

### 4.1. В CI (рекомендуется)
`build-kernel.yml` скачивает `src.txz`, собирает `LARUS`, пакует `/boot` в `kernel.txz`.

### 4.2. Вручную (FreeBSD VM)
```sh
# Полная сборка из исходников в work/rootfs:
./kernel/build-kernel.sh

# Быстрая распаковка готового ядра:
FROM_PKG=1 KERNEL_TXZ_URL=https://.../kernel.txz ./kernel/build-kernel.sh
```

Переменные: `ARCH` (amd64), `FREEBSD_VER` (15.1-RELEASE), `MIRROR`, `WORKDIR`, `DESTDIR`, `JFLAG` (число потоков), `FROM_PKG` (1 — распаковать готовое).

### 4.3. Патчи
`kernel/patches/` — опциональные `.patch` файлы. `build-kernel.sh` их **не** применяет
автоматически (воспроизводимость). Чтобы применить — добавьте шаг в CI перед сборкой.

---

## 5. Проверка брендинга
После установки ядра:
```sh
sysctl kern.ident        # → LARUS
uname -a                 # → FreeBSD <host> 15.1 ... LARUS
dmesg | head             # → FreeBSD LARUS ...
```

---

## 6. Gotchas 15-CURRENT
- GENERIC начинается с `include "std.debug"` — LARUS снимает debug.
- `igb` убран (модуль), `igc` — основной Intel NIC.
- `IPSEC` → `IPSEC_SUPPORT` + `IPSEC_OFFLOAD`.
- `crypto` (не `cryptodev`) — для ZFS.
- `nodevice` по отсутствующему устройству — фатальная ошибка config(8).
# Ядро LARUS

Кастомный конфиг ядра LarusOS на базе `GENERIC` FreeBSD 15.1 (15-CURRENT).

## Философия

Вместо копирования hundreds строк `GENERIC` конфиг `LARUS` **включает** GENERIC
и точечно корректирует его:

```sh
include GENERIC
ident LARUS
nooptions ...
nodevice ...
options ZFS
device crypto
...
```

Плюсы: устойчивость к изменениям GENERIC между релизами, минимальный размер
конфига, наглядность отличий.

## Что меняется

### Брендинг
`ident LARUS` задаёт `kern.ident`. Это поле, которое `uname -a` показывает как
имя ядра, и баннер загрузки (`FreeBSD LARUS ...`). Никаких иных механизмов
брендинга ядра в config(5) нет.

### Снятие отладки (15-CURRENT)
В 15-CURRENT `GENERIC` начинается с `include "std.debug"`, который включает
`INVARIANTS`, `WITNESS`, `DDB`, `GDB`, `DEADLKRES`, `BUF_TRACKING`, `KTR` и др.
Для релиза они вредны (производительность, размер). `LARUS` снимает их через
`nooptions`. Для отладочной сборки закомментируйте соответствующие строки.

### Устаревшие ABI
Снимаются `COMPAT_FREEBSD4..13`, остаётся `COMPAT_FREEBSD32` (32-битные бинарники).

### Десктоп
- `options ZFS` + `device crypto` — ZFS Root-on-ZFS.
- `device sound` + `device snd_hda` — HD Audio.
- `device vt` + `vt_efifb` + `vt_vga` + `vga` — VT-консоль (UEFI/BIOS).
- `PREEMPTION` и `SCHED_ULE` уже в GENERIC — не дублируем.

### Вырезанное легаси
Floppy/parallel (`fdc`, `ppc`, `ppbus`, `lpt`, `ppi`), старые SCSI
(`ahc`, `ahd`, `sym`, `isp`, `mpt`, `mps`, `mpr`), старые RAID
(`aac`, `aacraid`, `ciss`, `ida`, `mfi`), древние NIC (`xl`, `sis`, `ste`,
`dc`, `fxp`, `sk`), legacy syscons (`sc`), старые звуковые (`snd_cmi` и др.).

> В GENERIC 15 уже **отсутствуют** `aic`, `ncr`, `amr`, `ed`, `sio`, `igb` и ряд
> других — `nodevice` по ним был бы no-op, поэтому их тут нет. Современные
> `igc`, `mpi3mr` остаются.

## Сборка

### В CI (рекомендуется)
`build-kernel.yml` скачивает `src.txz`, собирает `LARUS` и публикует `kernel.txz`
(артефакт/релиз). `build-iso.yml` использует готовое ядро — не пересобирает.

### Вручную (в FreeBSD VM)
```sh
# Полная сборка из исходников в work/rootfs:
./kernel/build-kernel.sh

# Быстрая распаковка готового ядра:
FROM_PKG=1 KERNEL_TXZ_URL=https://.../kernel.txz ./kernel/build-kernel.sh
```

## Проверка брендинга
После установки ядра в целевую систему:
```sh
sysctl kern.ident        # → LARUS
uname -a                 # → FreeBSD <host> 15.1 ... LARUS
dmesg | head             # → FreeBSD LARUS ...
```
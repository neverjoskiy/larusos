# Брендинг LarusOS

Как система идентифицируется как LarusOS на всех уровнях.

## Уровень ядра

`kernel/conf/LARUS` содержит `ident LARUS`. Это задаёт `kern.ident`:

```sh
sysctl kern.ident        # → LARUS
uname -a                 # → FreeBSD <host> 15.1 ... LARUS
dmesg | head             # → FreeBSD LARUS ...
```

## Уровень загрузчика

`iso/lib/40-configure.sh` пишет в `/boot/loader.conf`:

```
loader_brand="LarusOS"
beastie_brand="LarusOS"
```

## Уровень ОС

`/etc/os-release`:

```
NAME="LarusOS"
PRETTY_NAME="LarusOS 1.0"
ID=larusos
ID_LIKE=freebsd
HOME_URL="https://github.com/neverjoskiy/larusos"
```

## Уровень пользователя

- hostname по умолчанию: `larusos` (rc.conf, задаётся установщиком).
- SDDM: тема breeze (из plasma6-plasma-workspace); брендинг можно расширить
  через `iso/overlay/usr/local/share/sddm/themes/larus/`.
- fastfetch показывает `LarusOS` из os-release автоматически.

## Что НЕ брендируется

- `pkg` base-пакеты остаются FreeBSD (это нормально — LarusOS надстройка).
- Версия ядра (`uname -r`) — это версия FreeBSD (15.1), не LarusOS; брендинг
  идёт через имя ядра (`-a` поле ident), а не через номер версии.
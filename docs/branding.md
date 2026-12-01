# Брендинг LarusOS

Как система идентифицируется как LarusOS на всех уровнях — от ядра до рабочего стола.

---

## 1. Уровень ядра

`kernel/conf/LARUS` содержит `ident LARUS`. Это задаёт `kern.ident`:

```sh
sysctl kern.ident        # → LARUS
uname -a                 # → FreeBSD <host> 15.1 ... LARUS
dmesg | head             # → FreeBSD LARUS ...
```

Единственный механизм брендинга ядра в config(5) — директива `ident`.

---

## 2. Уровень загрузчика

`iso/lib/40-configure.sh` пишет в `/boot/loader.conf`:

```
loader_brand="LarusOS"
beastie_brand="LarusOS"
```

---

## 3. Уровень ОС

`/etc/os-release` (генерируется в `40-configure.sh`):

```
NAME="LarusOS"
VERSION="1.0 (FreeBSD 15.1 base)"
VERSION_ID="1.0"
ID=larusos
ID_LIKE=freebsd
PRETTY_NAME="LarusOS 1.0"
HOME_URL="https://github.com/neverjoskiy/larusos"
DOCUMENTATION_URL="https://github.com/neverjoskiy/larusos/tree/main/docs"
SUPPORT_URL="https://github.com/neverjoskiy/larusos/issues"
BUG_REPORT_URL="https://github.com/neverjoskiy/larusos/issues"
LOGO=larusos
```

---

## 4. Уровень пользователя

- **hostname** по умолчанию: `larusos` (rc.conf, задаётся установщиком).
- **SDDM**: тема breeze (из `plasma6-plasma-workspace`); брендинг можно расширить
  через `iso/overlay/usr/local/share/sddm/themes/larus/`.
- **fastfetch** показывает `LarusOS` из os-release автоматически.

---

## 5. Уровень установщика

`larusos-installer` (заголовок TUI):
```
LarusOS Installer  ·  FreeBSD 15.1
```

---

## 6. Уровень пакетного менеджера

`lr` — имя пакетного менеджера (не «pkg»), но работает поверх pkg.
Справка: `lr — быстрый пакетный менеджер LarusOS (поверх pkg)`.

---

## 7. Что НЕ брендируется

- `pkg` base-пакеты остаются FreeBSD (LarusOS — надстройка).
- Версия ядра (`uname -r`) — версия FreeBSD (15.1), не LarusOS; брендинг
  идёт через имя ядра (`-a` поле ident), а не через номер версии.
- ABI/архитектура — FreeBSD amd64.

---

## 8. Сводная таблица

| Уровень | Механизм | Значение |
|---------|----------|----------|
| Ядро | `ident LARUS` | `kern.ident=LARUS`, `uname -a` |
| Загрузчик | `loader.conf` | `loader_brand=LarusOS` |
| ОС | `/etc/os-release` | `NAME=LarusOS`, `ID=larusos` |
| Hostname | `rc.conf` | `larusos` |
| Установщик | UI | `LarusOS Installer` |
| Пакетный менеджер | `lr` | имя `lr`, описание LarusOS |
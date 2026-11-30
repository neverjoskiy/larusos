# lr — быстрый пакетный менеджер

`lr` — консольный менеджер пакетов в стиле `pacman`, работающий **поверх**
системного `pkg` и не ломающий его базу зависимостей.

## Синтаксис

```
lr -S <pkg...>      установить пакет(ы) с параллельной загрузкой
lr -G user/repo     установить из GitHub Releases (FreeBSD amd64)
lr -U file.lr       установить пакет формата .lr
lr -R <pkg...>      удалить пакет(ы)
lr -Ss <query>      поиск
lr -Qi <pkg>        информация
lr --help           справка
```

## Как работает `-S`

1. `pkg install -n` + `pkg rquery` разрешают зависимости (полный список
   NAME-VERSION).
2. `.pkg` скачиваются параллельно в **8 потоков** с нескольких зеркал
   (`pkg.freebsd.org`, `mirrors.dotsrc.org`) с прогресс-баром.
3. Скачанные файлы устанавливаются локально через `pkg add -U` — **без сети**.

Это даёт скорость pacman при сохранении целостности базы `pkg`.

## GitHub Releases (`-G`)

`lr -G user/repo` → GitHub API `/releases/latest` → выбор ассета под
FreeBSD amd64 (или универсального) → скачивание → распаковка в
`/usr/local/bin` + `chmod +x`.

## Формат `.lr` (`-U`)

`.lr` — это **zstd-сжатый tar**:

```
manifest.toml     # метаданные
files/...         # файлы (относительно /)
```

`manifest.toml`:

```toml
name = "hello"
version = "1.0.0"
description = "Hello world"
deps = ["curl"]          # проверяются через pkg info -e
files = ["usr/local/bin/hello"]
```

Установка: распаковка → проверка зависимостей через `pkg` → сборка
временного `.pkg` (`pkg create`) → регистрация через `pkg add`.

## Переменные окружения

- `LR_CACHE_DIR` — каталог кэша `.pkg` (по умолчанию `$TMPDIR/lr-cache`).
- `RUST_LOG` — уровень логирования (warn/info/debug).

## Сборка

Только в FreeBSD VM/CI:

```sh
cd lr && cargo build --release
# → target/release/lr
```

Зависимости: `reqwest` с **rustls-tls** (без OpenSSL), `zstd` (bundled libzstd,
нужен C-компилятор — есть в base через clang).
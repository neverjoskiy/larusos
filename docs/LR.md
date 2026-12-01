# lr — быстрый пакетный менеджер

`lr` — консольный менеджер пакетов в стиле `pacman`, работающий **поверх**
системного `pkg` и не ломающий его базу зависимостей.
Файлы: `lr/src/`. Rust + tokio + reqwest(rustls).

---

## 1. Синтаксис (pacman-подобный)

```
lr -S <pkg...>      установить пакет(ы) с параллельной загрузкой
lr -G user/repo     установить из GitHub Releases (FreeBSD amd64)
lr -U file.lr       установить пакет формата .lr
lr -R <pkg...>      удалить пакет(ы)
lr -Ss <query>      поиск
lr -Qi <pkg>        информация о пакете
lr --help           справка
```

Флаги могут быть слитными (`-Ss`) или раздельными.

---

## 2. Структура кода

```
lr/src/
├── main.rs          # Точка входа, tokio runtime, tracing
├── cli.rs           # Ручной парсер аргументов (split_flag, collect_rest)
├── pkg.rs           # Обёртки pkg + sync_install (-S)
├── rquery.rs        # Разрешение зависимостей (pkg install -n + rquery)
├── download.rs      # Параллельная загрузка (8 потоков, indicatif)
├── github.rs        # GitHub Releases (-G)
├── lrpackage.rs     # Формат .lr (-U)
├── progress.rs      # Прогресс-бар (indicatif)
└── register.rs      # pkg add -U (локальная установка)
```

---

## 3. Как работает `-S` (sync_install)

1. **Разрешение зависимостей** (`rquery.rs`):
   - `pkg install -n` (dry-run) → полный список NAME-VERSION.
   - `pkg rquery '%n-%v'` → точные версии.
2. **Параллельная загрузка** (`download.rs`):
   - 8 потоков (`buffer_unordered`).
   - Зеркала: `pkg.freebsd.org`.
   - URL: `<mirror>/FreeBSD:15:amd64/latest/All/<name>-<version>.pkg`.
   - Прогресс-бар (indicatif).
3. **Локальная установка** (`register.rs`):
   - `pkg add -U -y <files>` — без сети.

Не ломает базу `pkg` — работает поверх неё.

---

## 4. GitHub Releases (`-G`, github.rs)

`lr -G user/repo`:
1. `GET https://api.github.com/repos/<repo>/releases/latest`.
2. `select_asset` — выбор ассета под FreeBSD amd64 (scoring: freebsd+amd64 > freebsd > generic).
3. Скачивание во временный файл.
4. `install_asset`:
   - `.tar.gz`/`.tgz` → `tar -xf` → `install_from_dir` (исполняемые файлы → `/usr/local/bin`).
   - `.zip` → `unzip` → `install_from_dir`.
   - одиночный бинарник → `/usr/local/bin` + `chmod +x`.
5. `binary_name_from_asset` — имя из ассета (первый не-skipped сегмент).

Поддержка полного URL (`https://github.com/user/repo`).

---

## 5. Формат `.lr` (`-U`, lrpackage.rs)

`.lr` = **zstd-сжатый tar**:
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
files = ["usr/local/bin/hello"]   # опционально; если пусто — сканируется files/
```

Установка:
1. Распаковка (`zstd::Decoder` + `tar::Archive`).
2. Чтение `manifest.toml` (`toml::from_str`).
3. Проверка зависимостей (`pkg info -e` для каждой).
4. `build_pkg`:
   - `render_pkg_manifest` → `+MANIFEST` (name, version, arch: amd64, deps, files).
   - `copy_tree` — files/* в stage.
   - `pkg create -f +MANIFEST -o stage -p stage` → `.pkg`.
5. `register::pkg_add_local` — `pkg add -U`.

---

## 6. Прочие команды

- `-R` → `pkg delete -y <pkgs>`.
- `-Ss` → `pkg search <query>`.
- `-Qi` → `pkg info <pkg>`.

---

## 7. Переменные окружения

- `LR_CACHE_DIR` — каталог кэша `.pkg` (по умолчанию `$TMPDIR/lr-cache`).
- `RUST_LOG` — уровень логирования (warn/info/debug).

---

## 8. Сборка

Только в FreeBSD VM/CI:
```sh
cd lr && cargo build --release
# → target/release/lr
```

Зависимости: `reqwest` с **rustls-tls** (без OpenSSL), `zstd` (bundled libzstd,
нужен C-компилятор — есть в base через clang), `tokio`, `tar`, `walkdir`,
`sha2`, `hex`, `tempfile`, `toml`, `serde`, `indicatif`, `tracing`.

---

## 9. Ограничения
- URL зеркала хардкодит `FreeBSD:15:amd64` (major version, корректно для pkg repo).
- `select_asset` scoring — эвристика; нестандартные имена ассетов могут не выбрать.
- `pkg create` +MANIFEST — ручная сборка; сложные зависимости могут требовать доработки.
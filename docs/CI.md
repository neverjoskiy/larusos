# CI/CD (GitHub Actions)

Три независимых воркфлоу. База — `vmactions/freebsd-vm@v1`, релиз **15.1**.

## build-kernel.yml

Собирает ядро `LARUS` из `src.txz` и публикует `kernel.txz`.

- Триггер: push в `main` по `kernel/**`, ручной запуск.
- Внутри: `kernel/build-kernel.sh` (FROM_PKG=0) → пакует `/boot` в `kernel.txz`.
- Артефакт: `kernel-txz`. Опционально релиз `latest-kernel`.

## build-utils.yml

Собирает `lr` и `larusos-installer` (`cargo build --release`).

- Триггер: push по `lr/**`, `installer/**`, ручной запуск.
- Артефакт: `larusos-utils` (оба бинарника). Опционально релиз `latest-utils`.

## build-iso.yml

Собирает `LarusOS.iso`, **используя готовое ядро** из артефакта `build-kernel`
(через `dawidd6/action-download-artifact`). Ядро НЕ пересобирается.

- Триггер: push по `iso/**`, ручной запуск.
- Шаги: скачать `kernel.txz` → `iso/build-iso.sh` → smoke-тест → артефакт
  `LarusOS-iso`. Опционально релиз `latest-iso`.
- Fallback: если артефакт ядра недоступен, тянет `kernel.txz` (GENERIC) с
  зеркала — только для smoke-проверки пайплайна.

## Почему ядро отдельно

Компиляция ядра занимает десятки минут. Отделив `build-kernel`, правки
системы (пакеты, конфиги, ISO-логика) собираются за минуты, не дожидаясь
пересборки ядра. `build-iso` потребляет готовый артефакт.

## Локальная проверка (без сборки)

```sh
./tests/shellcheck.sh    # shellcheck по .sh
./tests/actionlint.sh    # actionlint по workflow
```

Эти проверки безопасны и не требуют FreeBSD/тулчейна.

## Ресурсы VM

`mem: 8192`, `sync: rsync`. Для ISO дополнительно 4 ГБ на smoke-тест.
Время сборки зависит от нагрузки раннера; ядро — самый долгий шаг, и оно
вынесено в отдельный воркфлоу.
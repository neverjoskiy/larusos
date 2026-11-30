#!/bin/sh
# Проверка GitHub Actions workflow через actionlint.
# Безопасно запускать локально: только статический анализ YAML.
set -eu

if ! command -v actionlint >/dev/null 2>&1; then
	echo "actionlint не установлен — пропуск проверки" >&2
	exit 0
fi

# actionlint сам находит .github/workflows/*.yml
if actionlint -color; then
	echo "actionlint: OK"
else
	echo "actionlint: есть замечания" >&2
	exit 1
fi
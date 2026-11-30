#!/bin/sh
# Проверка всех shell-скриптов репозитория через shellcheck.
# Безопасно запускать локально: только статический анализ, без сборки.
set -eu

fail=0

if ! command -v shellcheck >/dev/null 2>&1; then
	echo "shellcheck не установлен — пропуск проверки" >&2
	exit 0
fi

# Собираем все .sh, исключая work/ и target/.
find . -type f -name '*.sh' \
	-not -path './work/*' \
	-not -path './target/*' \
	-not -path '*/target/*' \
	-print0 | while IFS= read -r -d '' f; do
	echo "→ shellcheck $f"
	# -x: следовать source; -S warning: не падать на info-подсказках
	if ! shellcheck -x -S warning "$f"; then
		fail=1
	fi
done

if [ "$fail" -ne 0 ]; then
	echo "shellcheck: есть замечания" >&2
	exit 1
fi
echo "shellcheck: OK"
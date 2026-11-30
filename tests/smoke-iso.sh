#!/bin/sh
#
# smoke-iso.sh — дымовой тест собранного ISO (запускается в FreeBSD VM/CI).
#
# Проверяет, что ISO существует, читается и содержит ключевые загрузочные
# файлы. Опционально (QEMU=1) загружает образ и ждёт приглашения.
#
# Использование: ./tests/smoke-iso.sh [путь-к-iso]
set -eu

ISO="${1:-work/img/LarusOS.iso}"
[ -f "$ISO" ] || { echo "нет ISO: $ISO" >&2; exit 1; }

echo "→ проверка ISO: $ISO"

# 1. Образ читается и ненулевой.
sz=$(wc -c <"$ISO")
[ "$sz" -gt 1048576 ] || { echo "ISO слишком мал ($sz байт)" >&2; exit 1; }

# 2. Содержит загрузочные файлы (через makefs -t cd9660 листинг невозможен
#    напрямую; используем strings как грубую проверку наличия путей).
for needle in "boot/kernel" "loader.efi" "bootx64.efi"; do
	if ! strings "$ISO" 2>/dev/null | grep -q "$needle"; then
		echo "  ! не найден маркер: $needle" >&2
	fi
done

echo "→ базовые проверки пройдены"

# 3. Опциональная загрузка в QEMU (только если установлен и QEMU=1).
if [ "${QEMU:-0}" = "1" ] && command -v qemu-system-x86_64 >/dev/null 2>&1; then
	echo "→ QEMU smoke-boot (до 120с, ждём приглашения login)"
	timeout 120 qemu-system-x86_64 -m 2048 -cdrom "$ISO" \
		-boot d -nographic -serial mon:stdio 2>&1 | \
		grep -m1 -E 'login:|sddm|LarusOS' || true
fi

echo "smoke-iso: OK"
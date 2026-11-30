#!/bin/sh
#
# 10-fetch.sh — скачивание базовых архивов дистрибутива.
#
# Скачивает base.txz (и kernel.txz если нужен) с зеркала. src.txz качается
# только если требуется сборка ядра из исходников (FROM_SRC=1).
#
# Функции:
#   fetch_base         — скачать base.txz в DISTDIR
#   fetch_kernel       — скачать kernel.txz (готовое ядро) в DISTDIR
#   fetch_src          — скачать src.txz в DISTDIR (для сборки ядра)
#
set -eu

# _fetch <url> <outfile> — скачать с повтором. Частичный файл удаляется
# при ошибке, чтобы повторная попытка качала заново.
_fetch() {
	_url="$1"; _out="$2"
	# Считаем файл валидным, если он больше 1 МБ (base/src/kernel.txz — десятки МБ).
	if [ -f "$_out" ]; then
		_sz=$(wc -c <"$_out" 2>/dev/null || echo 0)
		if [ "$_sz" -gt 1048576 ]; then
			log "уже скачано: $_out"
			return 0
		fi
		log "удаляю неполный файл: $_out"
		rm -f "$_out"
	fi
	log "скачиваю: $_url"
	# fetch -o требует, чтобы родительский каталог существовал.
	mkdir -p "$(dirname "$_out")"
	# fetch: -o файл, -r повторы, -a auto.
	if ! fetch -r 3 -o "$_out" "$_url"; then
		rm -f "$_out"
		die "не удалось скачать $_url"
	fi
}

fetch_base() {
	ensure_dir "${DISTDIR}"
	_fetch "$(freebsd_mirror_url base.txz)" "${DISTDIR}/base.txz"
	ok "base.txz готов"
}

fetch_kernel() {
	# Если kernel.txz уже лежит в DISTDIR (артефакт build-kernel) — не качаем.
	ensure_dir "${DISTDIR}"
	if [ -f "${DISTDIR}/kernel.txz" ]; then
		log "использую готовый ${DISTDIR}/kernel.txz"
		ok "kernel.txz готов (локально)"
		return 0
	fi
	if [ -n "${KERNEL_TXZ_URL:-}" ]; then
		_fetch "${KERNEL_TXZ_URL}" "${DISTDIR}/kernel.txz"
	else
		_fetch "$(freebsd_mirror_url kernel.txz)" "${DISTDIR}/kernel.txz"
	fi
	ok "kernel.txz готов"
}

fetch_src() {
	ensure_dir "${DISTDIR}"
	_fetch "$(freebsd_mirror_url src.txz)" "${DISTDIR}/src.txz"
	ok "src.txz готов"
}
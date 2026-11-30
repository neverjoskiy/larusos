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

# _fetch <url> <outfile> — скачать с докачкой/повтором.
_fetch() {
	_url="$1"; _out="$2"
	if [ -f "$_out" ]; then
		log "уже скачано: $_out"
		return 0
	fi
	log "скачиваю: $_url"
	# fetch: -o файл, -r повторы, -a auto, --no-verify-hostname не нужен.
	fetch -r 3 -o "$_out" "$_url" || die "не удалось скачать $_url"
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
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
#
# В FreeBSD 15 `fetch -o <file>` может вести себя как «-o directory» и
# падать с «is not a directory». Поэтому качаем в текущий каталог (fetch
# без -o сохраняет под именем из URL), затем переименовываем.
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
	_outdir=$(dirname "$_out")
	_outname=$(basename "$_out")
	mkdir -p "$_outdir"
	# fetch без -o: сохраняет в текущий каталог под именем из URL.
	# -a: автоматический повтор при soft-failure (в FreeBSD 15 -r это --restart,
	#     а не retry-count, поэтому используем -a).
	if ! ( cd "$_outdir" && fetch -a "$_url" ); then
		rm -f "$_out"
		die "не удалось скачать $_url"
	fi
	# fetch сохранил под именем из URL (последний сегмент). Переименуем.
	_fetched="${_outdir}/$(basename "$_url")"
	if [ -f "$_fetched" ] && [ "$_fetched" != "$_out" ]; then
		mv -f "$_fetched" "$_out"
	fi
	[ -f "$_out" ] || die "fetch не создал $_out"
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
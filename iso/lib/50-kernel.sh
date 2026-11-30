#!/bin/sh
#
# 50-kernel.sh — установка/сборка ядра LARUS в rootfs.
#
# Два пути:
#   A) FROM_PKG=1 (по умолчанию для ISO): распаковать готовый kernel.txz
#      в ROOTFS (ядро собрано отдельным воркфлоу build-kernel).
#   B) FROM_SRC=1: вызвать kernel/build-kernel.sh с DESTDIR=ROOTFS.
#
# Функции:
#   install_kernel        — выбрать путь и установить ядро
#
set -eu

install_kernel() {
	ensure_dir "${ROOTFS}/boot"

	if [ "${FROM_PKG:-0}" = "1" ]; then
		[ -f "${DISTDIR}/kernel.txz" ] || die "нет ${DISTDIR}/kernel.txz"
		log "распаковываю готовое ядро из kernel.txz"
		tar -C "${ROOTFS}" -xpf "${DISTDIR}/kernel.txz"
		ok "ядро LARUS установлено (из пакета)"
	else
		log "сборка ядра из src.txz (медленный путь)"
		FROM_PKG=0 DESTDIR="${ROOTFS}" WORKDIR="${WORKDIR}" \
			sh "$(dirname "$0")/../kernel/build-kernel.sh"
		ok "ядро LARUS собрано и установлено"
	fi

	# Проверка наличия ядра.
	[ -f "${ROOTFS}/boot/kernel/kernel" ] || die "ядро не появилось в rootfs"
	log "ядро: ${ROOTFS}/boot/kernel/kernel ($(sha256 "${ROOTFS}/boot/kernel/kernel" | cut -c1-16)…)"
}
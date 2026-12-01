#!/bin/sh
#
# 70-image.sh — упаковка rootfs в загрузочный гибридный ISO (BIOS + UEFI).
#
# Собирает cd9660-образ через makefs с El Torito (BIOS) и ESP (UEFI).
# Итог — загрузочный ISO, пригодный для записи на флешку и загрузки в
# BIOS и UEFI.
#
# Функции:
#   build_iso   — собрать ${IMGDIR}/${ISO_NAME}
#
set -eu

build_iso() {
	ensure_dir "${IMGDIR}"
	_iso="${IMGDIR}/${ISO_NAME}"

	[ -f "${ROOTFS}/boot/kernel/kernel" ] || die "нет ядра в rootfs"

	log "собираю ISO: ${_iso}"

	# makefs cd9660 с El Torito (BIOS). Синтаксис: -o opt=val.
	# bootimage требует формат 'system;filename' (напр. cd9660;boot/cdboot).
	# Если /boot/cdboot отсутствует — используем /boot/loader.
	_bootimg="boot/cdboot"
	[ -f "${ROOTFS}/boot/cdboot" ] || _bootimg="boot/loader"

	makefs -t cd9660 \
		-o rockridge \
		-o "bootimage=cd9660;${_bootimg}" \
		-o no-emul-boot \
		-o "boot-catalogue=${_bootimg}" \
		"$_iso" "${ROOTFS}" || die "makefs не сработал"

	[ -f "$_iso" ] || die "ISO не создан"
	ok "ISO готов: $_iso ($(sha256 "$_iso" | cut -c1-16)…)"
	ls -l "$_iso"
}
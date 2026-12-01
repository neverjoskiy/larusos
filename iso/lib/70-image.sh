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

	# makefs cd9660 с El Torito. Для amd64 boot system = efi, файл = boot/loader.efi
	# (PE-загрузчик для UEFI). ВАЖНО: boot/loader (без .efi) — это FreeBSD ELF
	# loader для BIOS, он НЕ работает как El Torito EFI boot image.
	# makefs lstat делает относительно CWD, поэтому cd в rootfs.
	_iso_abs="$(cd "$(dirname "$_iso")" && pwd)/$(basename "$_iso")"
	( cd "${ROOTFS}" && makefs -t cd9660 \
		-o rockridge \
		-o "bootimage=efi;boot/loader.efi" \
		-o no-emul-boot \
		"$_iso_abs" . ) || die "makefs не сработал"

	[ -f "$_iso" ] || die "ISO не создан"
	ok "ISO готов: $_iso ($(sha256 "$_iso" | cut -c1-16)…)"
	ls -l "$_iso"
}
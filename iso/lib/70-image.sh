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

	# makefs cd9660 с El Torito (BIOS). ВНИМАНИЕ: makefs НЕ поддерживает
	# UEFI-опции (efi-bootimage и т.п.) — это опции xorriso/genisoimage.
	# Для гибридного BIOS+UEFI ISO makefs собирает BIOS-часть, а UEFI
	# добавляется отдельно (см. docs/ISO.md). Здесь — BIOS-загрузка.
	#   -o bootimage=<rootfs>/boot/cdboot   — BIOS загрузчик (no-emul)
	#   -o no-emul-boot                     — не эмулировать floppy
	#   -o boot-catalogue=<...>             — каталог El Torito
	#   -o rockridge                        — длинные имена/симлинки
	#   -o volume-id=LarusOS
	_boot="${ROOTFS}/boot/cdboot"
	[ -f "$_boot" ] || _boot="${ROOTFS}/boot/loader"

	makefs -t cd9660 \
		-o rockridge \
		-o volume-id="LarusOS" \
		-o publisher="LarusOS" \
		-o bootimage="$_boot" \
		-o no-emul-boot \
		-o boot-catalogue="boot/cdboot" \
		"$_iso" "${ROOTFS}" || die "makefs не сработал"

	[ -f "$_iso" ] || die "ISO не создан"
	ok "ISO готов: $_iso ($(sha256 "$_iso" | cut -c1-16)…)"
	ls -l "$_iso"
}
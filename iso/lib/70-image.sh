#!/bin/sh
#
# 70-image.sh — упаковка rootfs в загрузочный гибридный ISO (BIOS + UEFI).
#
# Собирает cd9660-образ через xorriso (mkisofs-совместимый режим):
#   - BIOS: El Torito с boot/cdboot (FreeBSD loader, no-emul)
#   - UEFI: ESP-образ efi/boot/bootx64.efi (loader.efi) + El Torito EFI
# Итог — гибридный ISO, загружаемый в BIOS и UEFI (включая VirtualBox).
#
# Требует: xorriso (устанавливается в CI: pkg install -y xorriso).
# Fallback: makefs (только BIOS, без UEFI).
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

	# --- UEFI ESP: efi/boot/bootx64.efi (loader.efi) ---
	# UEFI firmware ищет загрузчик по /efi/boot/bootx64.efi.
	_esp_dir="${ROOTFS}/efi/boot"
	ensure_dir "${_esp_dir}"
	if [ -f "${ROOTFS}/boot/loader.efi" ]; then
		cp "${ROOTFS}/boot/loader.efi" "${_esp_dir}/bootx64.efi"
	else
		die "нет ${ROOTFS}/boot/loader.efi — нужен для UEFI"
	fi

	# --- BIOS boot image: boot/cdboot (FreeBSD loader) ---
	# cdboot — El Torito no-emul boot image для BIOS.
	_bios_img="boot/cdboot"
	[ -f "${ROOTFS}/boot/cdboot" ] || _bios_img="boot/loader"

	_iso_abs="$(cd "$(dirname "$_iso")" && pwd)/$(basename "$_iso")"

	if command -v xorriso >/dev/null 2>&1; then
		log "собираю гибридный ISO через xorriso (BIOS + UEFI)"
		# xorriso mkisofs-режим:
		#   -b boot/cdboot          — BIOS El Torito boot image
		#   -no-emul-boot           — не эмулировать floppy
		#   -boot-load-size 4       — 4 сектора (2KB) boot image
		#   -boot-info-table        — таблица загрузки
		#   -eltorito-alt-boot      — следующий boot entry (UEFI)
		#   -e efi/boot/bootx64.efi — UEFI boot image (ESP)
		#   -no-emul-boot           — UEFI тоже no-emul
		#   -isohybrid-gpt-basdat   — GPT-гибрид для UEFI
		( cd "${ROOTFS}" && xorriso -as mkisofs \
			-R -J -r \
			-v \
			-b "${_bios_img}" \
			-no-emul-boot \
			-boot-load-size 4 \
			-boot-info-table \
			-eltorito-alt-boot \
			-e "efi/boot/bootx64.efi" \
			-no-emul-boot \
			-isohybrid-gpt-basdat \
			-o "${_iso_abs}" . ) || die "xorriso не сработал"
	else
		warn "xorriso не найден; fallback на makefs (только BIOS, без UEFI)"
		( cd "${ROOTFS}" && makefs -t cd9660 \
			-o rockridge \
			-o "bootimage=efi;boot/loader.efi" \
			-o no-emul-boot \
			"${_iso_abs}" . ) || die "makefs не сработал"
	fi

	[ -f "$_iso" ] || die "ISO не создан"
	ok "ISO готов: $_iso ($(sha256 "$_iso" | cut -c1-16)…)"
	ls -l "$_iso"
}
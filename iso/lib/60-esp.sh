#!/bin/sh
#
# 60-esp.sh — сборка EFI System Partition (ESP) образа для UEFI-загрузки.
#
# Используется штатный make_esp_file из release/tools/boot/install-boot.sh.
# Он создаёт efiboot.img (FAT), содержащий /efi/boot/bootx64.efi (loader.efi)
# и /boot/loader.efi, пригодный для El Torito / загрузки UEFI.
#
# Функции:
#   locate_install_boot   — найти install-boot.sh (в src.txz или /usr/src)
#   make_esp              — собрать ESP-образ в ESPDIR/efiboot.img
#
set -eu

locate_install_boot() {
	# Ищем в распакованных исходниках (если есть) или в системном /usr/src.
	for _c in \
		"${WORKDIR}/src/usr/src/release/tools/boot/install-boot.sh" \
		/usr/src/release/tools/boot/install-boot.sh; do
		if [ -f "$_c" ]; then
			printf '%s\n' "$_c"
			return 0
		fi
	done
	return 1
}

make_esp() {
	ensure_dir "${ESPDIR}"
	_esp="${ESPDIR}/efiboot.img"

	_ib="$(locate_install_boot || true)"
	if [ -z "$_ib" ]; then
		warn "install-boot.sh не найден; fallback на ручную сборку ESP"
		_make_esp_manual "$_esp"
		return 0
	fi

	log "собираю ESP через make_esp_file ($_ib)"
	# make_esp_file <size> <bootdir> <outfile>
	# 1200 — запас в 512-байтных секторах (~600 KiB), достаточно для loader.efi.
	# Передаём loader.efi из rootfs как /efi/boot/bootx64.efi.
	_loader="${ROOTFS}/boot/loader.efi"
	[ -f "$_loader" ] || die "нет ${ROOTFS}/boot/loader.efi (проверьте base.txz)"

	# install-boot.sh ожидает, что loader.efi лежит в <bootdir>/efi/boot/.
	_bootdir="${ESPDIR}/bootdir"
	rm -rf "$_bootdir"
	ensure_dir "${_bootdir}/efi/boot"
	cp "$_loader" "${_bootdir}/efi/boot/bootx64.efi"
	# Также положим loader.efi по пути /boot/loader.efi (некоторые UEFI ищут там).
	ensure_dir "${_bootdir}/boot"
	cp "$_loader" "${_bootdir}/boot/loader.efi"

	# shellcheck disable=SC1090
	. "$_ib"
	# shellcheck disable=SC2154
	make_esp_file 1200 "${_bootdir}" "$_esp" || die "make_esp_file не сработал"

	[ -f "$_esp" ] || die "ESP-образ не создан: $_esp"
	ok "ESP-образ готов: $_esp"
}

# Ручной fallback: mformat/mcopy (mtools), если install-boot.sh недоступен.
_make_esp_manual() {
	_esp="$1"
	require_cmd mformat mcopy
	_dd="${_esp}.dd"
	# 2880 блоков = 1.44 МБ (минимальный размер для FAT12, mformat -F ::).
	dd if=/dev/zero of="$_dd" bs=512 count=2880 2>/dev/null
	mformat -i "$_dd" -F ::
	mcopy -i "$_dd" "${ROOTFS}/boot/loader.efi" ::efi/boot/bootx64.efi 2>/dev/null || {
		ensure_dir "${ESPDIR}/stage/efi/boot"
		cp "${ROOTFS}/boot/loader.efi" "${ESPDIR}/stage/efi/boot/bootx64.efi"
		mcopy -i "$_dd" -s "${ESPDIR}/stage/efi/boot" ::efi
	}
	mv "$_dd" "$_esp"
	ok "ESP-образ готов (fallback): $_esp"
}
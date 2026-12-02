#!/bin/sh
#
# 70-image.sh — упаковка rootfs в загрузочный memstick-образ (GPT + ESP).
#
# Формат: raw-диск с GPT (protective MBR) + EFI System Partition (FAT32)
# с /efi/boot/bootx64.efi (loader.efi) + ext2fs root раздел.
# Такой образ dd-ится на флешку и грузится в VirtualBox (UEFI и BIOS),
# в отличие от El Torito ISO, который VirtualBox UEFI не поддерживает.
#
# Требует: makefs (base), gpart (base), mdconfig (base).
# Для VirtualBox: подключить как SATA/NVMe диск (не CD-ROM).
#
# Функции:
#   build_iso   — собрать ${IMGDIR}/${ISO_NAME} (raw memstick image)
#
set -eu

build_iso() {
	ensure_dir "${IMGDIR}"
	_img="${IMGDIR}/${ISO_NAME}"

	[ -f "${ROOTFS}/boot/kernel/kernel" ] || die "нет ядра в rootfs"
	[ -f "${ROOTFS}/boot/loader.efi" ] || die "нет boot/loader.efi"

	log "собираю memstick-образ (GPT+ESP): ${_img}"

	# Размер: rootfs + 512МБ запаса, округляем до ГБ.
	_rootfs_kb=$(du -sk "${ROOTFS}" | awk '{print $1}')
	_img_mb=$(( (_rootfs_kb / 1024) + 600 ))
	_img_mb=$(( (_img_mb / 256 + 1) * 256 ))  # округление до 256МБ
	_img_bytes=$(( _img_mb * 1024 * 1024 ))

	log "размер образа: ${_img_mb}МБ"

	# 1. Создаём пустой raw-образ.
	dd if=/dev/zero of="${_img}" bs=1m count="${_img_mb}" 2>/dev/null

	# 2. GPT + разделы через mdconfig.
	_md=$(mdconfig -a -t vnode -f "${_img}")
	[ -n "$_md" ] || die "mdconfig не сработал"
	_dev="/dev/${_md}"

	# Очистка + GPT.
	gpart destroy -F "${_dev}" 2>/dev/null || true
	gpart create -s gpt "${_dev}"
	# ESP: 100МБ, тип efi.
	gpart add -t efi -s 512m -l efi "${_dev}"
	# Root: остаток, тип freebsd-ufs.
	gpart add -t freebsd-ufs -l rootfs "${_dev}"
	gpart bootcode -b /boot/pmbr "${_dev}"
	gpart bootcode -p /boot/gptboot "${_dev}p1" 2>/dev/null || true

	# 3. Форматируем ESP (FAT32) и root (UFS).
	newfs_msdos -F 32 -c 1 -L EFISYS "${_dev}p1"
	newfs -U -L rootfs "${_dev}p2"

	# 4. Монтируем и копируем.
	_mnt="${WORKDIR}/mnt"
	ensure_dir "${_mnt}"
	mount "${_dev}p2" "${_mnt}"
	_esp="${WORKDIR}/espmnt"
	ensure_dir "${_esp}"
	mount -t msdosfs "${_dev}p1" "${_esp}"

	# Копируем rootfs (исключая dev, proc, tmp).
	log "копирую rootfs в образ"
	tar -C "${ROOTFS}" --exclude=dev --exclude=proc --exclude=tmp -cf - . | \
		tar -C "${_mnt}" -xf -

	# ESP: /efi/boot/bootx64.efi (loader.efi).
	ensure_dir "${_esp}/efi/boot"
	cp "${ROOTFS}/boot/loader.efi" "${_esp}/efi/boot/bootx64.efi"

	# umount + mdconfig -d.
	umount "${_esp}"
	umount "${_mnt}"
	mdconfig -d -u "${_md}"

	[ -f "${_img}" ] || die "образ не создан"
	ok "memstick-образ готов: ${_img} ($(sha256 "${_img}" | cut -c1-16)…)"
	ls -l "${_img}"
}
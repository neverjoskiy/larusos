#!/bin/sh
#
# 20-rootfs.sh — развёртывание базовой системы в изолированный chroot.
#
# Функции:
#   deploy_rootfs      — распаковать base.txz в ROOTFS
#   setup_chroot       — подготовить chroot (resolv.conf, devfs, pkg repo)
#   chroot_run <cmd>   — выполнить команду внутри chroot
#   teardown_chroot    — размонтировать devfs и т.п.
#
set -eu

deploy_rootfs() {
	ensure_dir "${ROOTFS}"
	log "распаковываю base.txz в ${ROOTFS}"
	tar -C "${ROOTFS}" -xpf "${DISTDIR}/base.txz"
	ok "rootfs развёрнут"
}

# Записать файл из overlay/ в rootfs (с бэкапом существующего).
overlay_install() {
	# $1 — путь относительно overlay/, $2 — путь относительно ROOTFS (опц.)
	_src="${OVERLAY_DIR:-iso/overlay}/$1"
	_dst="${ROOTFS}/${2:-$1}"
	[ -f "$_src" ] || die "нет overlay-файла: $_src"
	ensure_dir "$(dirname "$_dst")"
	backup_file "$_dst"
	cp "$_src" "$_dst"
}

setup_chroot() {
	ensure_dir "${ROOTFS}/dev"
	ensure_dir "${ROOTFS}/tmp"

	# resolv.conf нужен, если pkg будет качать пакеты из chroot.
	# Для офлайн-установки (pkg add локальных .pkg) он не обязателен, но
	# пусть будет — не мешает.
	if [ -f /etc/resolv.conf ]; then
		cp /etc/resolv.conf "${ROOTFS}/etc/resolv.conf"
	fi

	# Монтируем devfs внутрь chroot (нужно для pkg/скриптов).
	if ! mount -t devfs devfs "${ROOTFS}/dev" 2>/dev/null; then
		warn "не удалось смонтировать devfs в ${ROOTFS}/dev (продолжаем)"
	fi

	# Репозиторий pkg: FreeBSD.conf (из configs/).
	ensure_dir "${ROOTFS}/usr/local/etc/pkg/repos"
	if [ -f iso/configs/FreeBSD.conf ]; then
		cp iso/configs/FreeBSD.conf \
			"${ROOTFS}/usr/local/etc/pkg/repos/FreeBSD.conf"
	fi

	ok "chroot подготовлен"
}

chroot_run() {
	chroot "${ROOTFS}" /usr/bin/env -i \
		PATH=/sbin:/bin:/usr/sbin:/usr/bin:/usr/local/sbin:/usr/local/bin \
		HOME=/root \
		"$@"
}

teardown_chroot() {
	# Отмонтировать devfs, если смонтирован.
	umount "${ROOTFS}/dev" 2>/dev/null || true
	log "chroot размонтирован"
}
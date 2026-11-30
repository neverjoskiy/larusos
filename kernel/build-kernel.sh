#!/bin/sh
#
# build-kernel.sh — сборка ядра LARUS для LarusOS.
#
# Два режима:
#   1) FROM_SRC=1 (по умолчанию в CI): скачать src.txz, распаковать в /usr/src,
#      собрать LARUS и установить в DESTDIR (по умолчанию work/rootfs).
#   2) FROM_PKG=1: использовать готовый kernel.txz (содержит /boot/kernel),
#      распаковать в DESTDIR. Быстрый путь для build-iso.
#
# Безопасно запускать только внутри FreeBSD (VM/CI). Локально на Windows НЕ
# запускать — это лишь исходник.
#
# Переменные окружения:
#   ARCH           — архитектура (amd64, по умолчанию)
#   FREEBSD_VER    — версия релиза для скачивания (15.1, по умолчанию)
#   MIRROR         — базовое зеркало (https://download.freebsd.org/releases)
#   SRC_TXZ_URL    — явный URL src.txz (переопределяет MIRROR/FREEBSD_VER)
#   KERNEL_TXZ_URL — явный URL готового kernel.txz (для FROM_PKG)
#   DESTDIR        — корень для установки (work/rootfs)
#   WORKDIR        — рабочий каталог (work)
#   JFLAG          — число параллельных задач make (по умолчанию = ncpu)
#   FROM_PKG       — 1: распаковать готовый kernel.txz вместо сборки
#
set -eu

ARCH="${ARCH:-amd64}"
FREEBSD_VER="${FREEBSD_VER:-15.1-RELEASE}"
MIRROR="${MIRROR:-https://download.freebsd.org/releases}"
WORKDIR="${WORKDIR:-work}"
DESTDIR="${DESTDIR:-${WORKDIR}/rootfs}"
JFLAG="${JFLAG:-$(sysctl -n hw.ncpu 2>/dev/null || echo 4)}"
FROM_PKG="${FROM_PKG:-0}"

log() { printf '\033[1;36m[kernel]\033[0m %s\n' "$*"; }
die() { printf '\033[1;31m[kernel] FATAL:\033[0m %s\n' "$*" >&2; exit 1; }

SRC_TXZ_URL="${SRC_TXZ_URL:-${MIRROR}/${ARCH}/${FREEBSD_VER}/src.txz}"
KERNEL_TXZ_URL="${KERNEL_TXZ_URL:-}"

[ "$(uname -s)" = "FreeBSD" ] || die "build-kernel.sh запускается только на FreeBSD"

mkdir -p "${WORKDIR}" "${DESTDIR}"

# ---------------------------------------------------------------------------
# FROM_PKG: распаковка готового kernel.txz (быстрый путь для ISO-сборки).
# ---------------------------------------------------------------------------
if [ "${FROM_PKG}" = "1" ]; then
	[ -n "${KERNEL_TXZ_URL}" ] || die "FROM_PKG=1 требует KERNEL_TXZ_URL"
	archive="${WORKDIR}/kernel.txz"
	log "скачиваю готовое ядро: ${KERNEL_TXZ_URL}"
	fetch -o "${archive}" "${KERNEL_TXZ_URL}"
	log "распаковываю kernel.txz в ${DESTDIR}"
	tar -C "${DESTDIR}" -xpf "${archive}"
	log "готово (из пакета): ${DESTDIR}/boot/kernel"
	exit 0
fi

# ---------------------------------------------------------------------------
# FROM_SRC: полная сборка из исходников.
# ---------------------------------------------------------------------------
src_archive="${WORKDIR}/src.txz"
if [ ! -f "${src_archive}" ]; then
	log "скачиваю ${SRC_TXZ_URL}"
	fetch -o "${src_archive}" "${SRC_TXZ_URL}"
fi

log "распаковываю src.txz в ${WORKDIR}/src"
mkdir -p "${WORKDIR}/src"
tar -C "${WORKDIR}/src" -xpf "${src_archive}"

SRC_DIR="${WORKDIR}/src/usr/src"
[ -d "${SRC_DIR}/sys" ] || die "в ${SRC_DIR} нет sys/ — src.txz повреждён?"

# Кладём кастомный конфиг LARUS в дерево ядра.
conf_src="$(dirname "$0")/conf/LARUS"
[ -f "${conf_src}" ] || die "не найден конфиг ${conf_src}"
cp "${conf_src}" "${SRC_DIR}/sys/${ARCH}/conf/LARUS"
log "конфиг LARUS установлен в sys/${ARCH}/conf/"

log "сборка ядра LARUS (-j${JFLAG})"
make -C "${SRC_DIR}" -j"${JFLAG}" KERNCONF=LARUS buildkernel

log "установка ядра в ${DESTDIR}"
make -C "${SRC_DIR}" -j"${JFLAG}" KERNCONF=LARUS DESTDIR="$(cd "${DESTDIR}" && pwd)" installkernel

# Проверка брендинга.
if [ -x "${DESTDIR}/bin/true" ] || [ -d "${DESTDIR}/boot" ]; then
	log "ядро установлено: ${DESTDIR}/boot/kernel/kernel"
fi
log "готово."
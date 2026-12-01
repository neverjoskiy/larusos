#!/bin/sh
#
# build-iso.sh — сборщик загрузочного ISO-образа LarusOS.
#
# Модульный пайплайн:
#   10-fetch → 20-rootfs → 30-packages → 40-configure → 50-kernel
#            → 60-esp → 70-image
#
# По умолчанию ядро НЕ собирается здесь: используется готовый kernel.txz
# (FROM_PKG=1), собранный отдельным воркфлоу build-kernel. Сборка из src.txz
# (FROM_SRC=1) — медленный fallback.
#
# Запуск ТОЛЬКО внутри FreeBSD VM/CI. Локально на Windows не запускать.
#
# Переменные окружения:
#   ARCH, FREEBSD_VER, MIRROR     — база дистрибутива
#   WORKDIR, ROOTFS, ISO_NAME     — рабочие каталоги/имя образа
#   KERNEL_TXZ_URL                — URL готового kernel.txz (артефакт)
#   FROM_PKG=1                    — использовать готовое ядро (по умолчанию 1)
#   FROM_SRC=1                    — собрать ядро из src.txz (переопределяет FROM_PKG)
#   ROOT_PASSWORD                 — пароль root в образе (опционально)
#   PKG_GROUPS                    — список групп пакетов (по умолчанию base desktop gpu)
#
set -eu

# --- Пути и подключение модулей -------------------------------------------
SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
LIB_DIR="${SCRIPT_DIR}/lib"
OVERLAY_DIR="${SCRIPT_DIR}/overlay"

# Значения по умолчанию (могут быть переопределены окружением).
: "${WORKDIR:=work}"
: "${ROOTFS:=${WORKDIR}/rootfs}"
: "${ISO_NAME:=LarusOS.iso}"
: "${FROM_PKG:=1}"
: "${PKG_GROUPS:=base desktop gpu}"

# FROM_SRC переопределяет FROM_PKG.
if [ "${FROM_SRC:-0}" = "1" ]; then
	FROM_PKG=0
fi

# Экспортируем общие переменные для модулей.
export WORKDIR ROOTFS ISO_NAME OVERLAY_DIR FROM_PKG

# Подключаем модули по порядку.
# shellcheck disable=SC1090
. "${LIB_DIR}/00-common.sh"
. "${LIB_DIR}/10-fetch.sh"
. "${LIB_DIR}/20-rootfs.sh"
. "${LIB_DIR}/30-packages.sh"
. "${LIB_DIR}/40-configure.sh"
. "${LIB_DIR}/50-kernel.sh"
. "${LIB_DIR}/60-esp.sh"
. "${LIB_DIR}/70-image.sh"

# --- Безопасность: уборка при выходе --------------------------------------
cleanup() {
	teardown_chroot 2>/dev/null || true
}
trap cleanup EXIT INT TERM

# --- Проверки окружения ----------------------------------------------------
[ "$(uname -s)" = "FreeBSD" ] || die "build-iso.sh запускается только на FreeBSD"
require_cmd makefs tar fetch chroot pkg

# --- Пайплайн --------------------------------------------------------------
log "=== LarusOS ISO build ==="
log "ARCH=${ARCH} FREEBSD_VER=${FREEBSD_VER} FROM_PKG=${FROM_PKG}"

# 1. Скачать базу (и ядро/исходники при необходимости).
fetch_base
if [ "${FROM_PKG}" = "1" ]; then
	# kernel.txz: из артефакта (KERNEL_TXZ_URL) или зеркала.
	fetch_kernel
else
	fetch_src
fi

# 2. Развернуть rootfs и подготовить chroot.
deploy_rootfs
setup_chroot

# 3. Установить пакеты по группам.
pkg_bootstrap
for _g in ${PKG_GROUPS}; do
	pkg_install_group "${SCRIPT_DIR}/packages/lists/${_g}.txt"
done

# 4. Настроить системные конфиги.
configure_all

# 5. Установить/собрать ядро LARUS.
install_kernel

# 5b. Освободить место: удалить архивы, кэш pkg и ненужные файлы (man/doc/locale).
log "очищаю временные файлы (освобождение места)"
rm -rf "${WORKDIR}/src" 2>/dev/null || true
rm -f "${DISTDIR}/base.txz" "${DISTDIR}/src.txz" "${DISTDIR}/kernel.txz" 2>/dev/null || true
rm -rf "${ROOTFS}/var/cache/pkg" 2>/dev/null || true
rm -rf "${ROOTFS}/tmp/allpkg.txt" 2>/dev/null || true
# Удаляем man/doc/locale — экономит ~1 ГБ и ускоряет tar/rsync.
rm -rf "${ROOTFS}/usr/share/man" "${ROOTFS}/usr/local/share/man" 2>/dev/null || true
rm -rf "${ROOTFS}/usr/share/doc" "${ROOTFS}/usr/local/share/doc" 2>/dev/null || true
find "${ROOTFS}/usr/share/locale" -mindepth 1 -maxdepth 1 -type d 2>/dev/null \
	! -name 'en*' ! -name 'locale.alias' -exec rm -rf {} + 2>/dev/null || true
# Диагностика места.
log "свободное место:"
df -h "${ROOTFS}" 2>/dev/null || df -h 2>/dev/null || true
du -sh "${ROOTFS}" 2>/dev/null || true

# Режим rootfs-only: упаковать rootfs в rootfs.txz (сжатый) и выйти.
if [ "${1:-}" = "rootfs-only" ]; then
	log "пакую rootfs в ${WORKDIR}/rootfs.txz (сжатие zstd)"
	tar -C "${ROOTFS}" -cpf - . | zstd -T0 -3 >"${WORKDIR}/rootfs.txz"
	ok "rootfs.txz готов: ${WORKDIR}/rootfs.txz"
	exit 0
fi

# 6. Собрать ESP (UEFI).
make_esp

# 7. Собрать ISO.
build_iso

ok "=== Готово: ${IMGDIR}/${ISO_NAME} ==="
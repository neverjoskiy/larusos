#!/bin/sh
#
# 00-common.sh — общие функции и переменные для сборки ISO LarusOS.
# Подключается всеми остальными модулями через `. lib/00-common.sh`.
#
# Предполагается, что вызывающий скрипт (build-iso.sh) уже задал:
#   WORKDIR, ROOTFS, ISO_NAME, ARCH, FREEBSD_VER, MIRROR
# Здесь задаются значения по умолчанию и общие хелперы.
#
set -eu

# --- Цвета / логирование ---------------------------------------------------
if [ -t 1 ]; then
	C_RESET=$(printf '\033[0m')
	C_INFO=$(printf '\033[1;36m')
	C_OK=$(printf '\033[1;32m')
	C_WARN=$(printf '\033[1;33m')
	C_ERR=$(printf '\033[1;31m')
else
	C_RESET='' C_INFO='' C_OK='' C_WARN='' C_ERR=''
fi

log()  { printf '%s[iso]%s %s\n'  "${C_INFO}" "${C_RESET}" "$*"; }
ok()   { printf '%s[iso]%s %s\n'  "${C_OK}"   "${C_RESET}" "$*"; }
warn() { printf '%s[iso]%s %s\n'  "${C_WARN}" "${C_RESET}" "$*" >&2; }
die()  { printf '%s[iso] FATAL:%s %s\n' "${C_ERR}" "${C_RESET}" "$*" >&2; exit 1; }

# --- Значения по умолчанию -------------------------------------------------
: "${ARCH:=amd64}"
: "${FREEBSD_VER:=15.1-RELEASE}"
: "${MIRROR:=https://download.freebsd.org/releases}"
: "${WORKDIR:=work}"
: "${ROOTFS:=${WORKDIR}/rootfs}"
: "${ISO_NAME:=LarusOS.iso}"
: "${KERNEL_IDENT:=LARUS}"

# Каталоги (производные).
: "${DISTDIR:=${WORKDIR}/dist}"
: "${STAGEPKG:=${WORKDIR}/pkg}"
: "${ESPDIR:=${WORKDIR}/esp}"
: "${IMGDIR:=${WORKDIR}/img}"

# Пути внутри rootfs.
: "${ETC:=${ROOTFS}/etc}"
: "${BOOT:=${ROOTFS}/boot}"

# --- Хелперы ---------------------------------------------------------------

# require_cmd <cmd>... — удостовериться, что все команды доступны.
require_cmd() {
	for _c in "$@"; do
		command -v "$_c" >/dev/null 2>&1 || die "не найдена команда: $_c"
	done
}

# sha256 <file> — контрольная сумма (sha256sum или sha256 -q).
sha256() {
	if command -v sha256sum >/dev/null 2>&1; then
		sha256sum "$1" | awk '{print $1}'
	else
		sha256 -q "$1"
	fi
}

# ensure_dir <dir> — создать каталог.
ensure_dir() { mkdir -p "$1"; }

# backup_file <file> — сохранить .orig, если файл существует.
backup_file() {
	[ -f "$1" ] || return 0
	[ -f "$1.orig" ] || cp "$1" "$1.orig"
}

# append_unique <file> <line> — добавить строку, если её ещё нет.
append_unique() {
	_f="$1"; _line="$2"
	[ -e "$_f" ] || : >"$_f"
	grep -qxF -- "$_line" "$_f" 2>/dev/null && return 0
	printf '%s\n' "$_line" >>"$_f"
}

# freebsd_mirror_url <path> — собрать URL относительно MIRROR.
freebsd_mirror_url() {
	printf '%s/%s/%s/%s\n' "${MIRROR}" "${ARCH}" "${FREEBSD_VER}" "$1"
}
#!/bin/sh
#
# 30-packages.sh — установка бинарных пакетов через pkg.
#
# Стратегия (работает офлайн в chroot):
#   1) На ХОСТЕ докачиваем все пакеты с зависимостями в STAGEPKG:
#        pkg -d -c ROOTFS -o PKG_CACHEDIR=STAGEPKG install -y -r FreeBSD <pkgs>
#   2) В chroot устанавливаем локальные .pkg через `pkg add -U` (без сети).
#
# Функции:
#   pkg_bootstrap                 — убедиться, что pkg присутствует в rootfs
#   pkg_install_group <listfile>  — установить группу пакетов из файла-списка
#
set -eu

# Список пакетов из файла (пустые строки и # игнорируются).
_pkg_list() {
	grep -vE '^[[:space:]]*(#|$)' "$1" 2>/dev/null || true
}

pkg_bootstrap() {
	if chroot_run test -x /usr/local/sbin/pkg 2>/dev/null; then
		ok "pkg присутствует в rootfs"
		return 0
	fi
	log "pkg не найден — бутстрап"
	chroot_run pkg bootstrap -y || die "pkg bootstrap не удался"
}

# pkg_install_group <listfile>
pkg_install_group() {
	_list="$1"
	[ -f "$_list" ] || die "нет списка пакетов: $_list"
	_pkgs=$(_pkg_list "$_list")
	[ -n "$_pkgs" ] || { warn "список пуст: $_list"; return 0; }

	ensure_dir "${STAGEPKG}"

	log "докачиваю пакеты (группа $(basename "$_list")) в chroot"
	# Качаем через chroot (-c ROOTFS): там действует наш FreeBSD.conf
	# (репо "FreeBSD"). На хосте такого репо нет (там FreeBSD-base/ports),
	# поэтому -r FreeBSD на хосте падает с "repository does not exist".
	# pkg -d качает в PKG_CACHEDIR (env, не -o). non-zero при "already
	# installed" не фатален — проверяем, что .pkg реально появились.
	# shellcheck disable=SC2086
	PKG_CACHEDIR="${STAGEPKG}" pkg -d -c "${ROOTFS}" install -y \
		${_pkgs} || warn "pkg -d вернул non-zero (возможно, пакеты уже в кэше)"

	log "устанавливаю локальные .pkg в chroot (офлайн)"
	# pkg -d качает в PKG_CACHEDIR (STAGEPKG) или в дефолт /var/cache/pkg
	# внутри chroot. Ищем в обоих местах.
	find "${STAGEPKG}" "${ROOTFS}/var/cache/pkg" -maxdepth 3 -name '*.pkg' -print 2>/dev/null >"${STAGEPKG}/all.txt"
	if [ ! -s "${STAGEPKG}/all.txt" ]; then
		# Fallback: pkg -d мог не скачать (всё уже установлено). Пробуем
		# pkg add напрямую из репо (онлайн) — работает, если сеть есть.
		warn "pkg -d не скачал .pkg; пробую pkg add из репо (онлайн)"
		# shellcheck disable=SC2086
		chroot_run pkg install -y ${_pkgs} || die "pkg install не сработал"
		ok "группа $(basename "$_list") установлена (онлайн)"
		return 0
	fi

	# Копируем список в chroot и ставим пакеты без обращения к сети (-U).
	cp "${STAGEPKG}/all.txt" "${ROOTFS}/tmp/allpkg.txt"
	chroot_run sh -c '
		set -e
		n=0
		while IFS= read -r p; do
			[ -n "$p" ] || continue
			pkg add -U -y "$p" || { echo "pkg add failed: $p" >&2; exit 1; }
			n=$((n + 1))
		done < /tmp/allpkg.txt
		echo "installed $n packages"
	' || die "установка пакетов не удалась"

	ok "группа $(basename "$_list") установлена"
}
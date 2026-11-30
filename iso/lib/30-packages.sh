#!/bin/sh
#
# 30-packages.sh — установка бинарных пакетов через pkg.
#
# Стратегия: установка прямо в chroot через `pkg install` (онлайн).
# Сеть в CI-VM доступна, а офлайн-подход (pkg -d + pkg add -U) на FreeBSD 15
# ненадёжен: pkg -d обновляет сам pkg и не кладёт .pkg в кэш предсказуемо.
# Онлайн-установка проще и работает; для офлайн-сборки можно предзаполнить
# кэш вручную (см. docs/ISO.md).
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

	log "устанавливаю пакеты (группа $(basename "$_list")) в chroot"
	# pkg install внутри chroot: сеть есть, репо FreeBSD.conf валиден.
	# -y: без подтверждений. ASSUME_ALWAYS_YES на случай интерактивных пауз.
	# shellcheck disable=SC2086
	chroot_run env ASSUME_ALWAYS_YES=yes pkg install -y ${_pkgs} \
		|| die "pkg install не сработал для группы $(basename "$_list")"

	ok "группа $(basename "$_list") установлена"
}
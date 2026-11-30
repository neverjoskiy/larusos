#!/bin/sh
#
# install-linux.sh — настройка слоя совместимости Linux (Linuxulator).
#
# Делает:
#   - linux_enable="YES" в rc.conf
#   - kld_list += linux linux64
#   - установка linux_base-rl9 (Rocky Linux 9 userland)
#   - записи в /etc/fstab для /compat/linux
#   - mount -al
#
# Запуск от root на FreeBSD. Идемпотентен.
set -eu

log() { printf '\033[1;36m[linux]\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33m[linux] WARN:\033[0m %s\n' "$*" >&2; }
ok() { printf '\033[1;32m[linux]\033[0m %s\n' "$*"; }
die() { printf '\033[1;31m[linux] FATAL:\033[0m %s\n' "$*" >&2; exit 1; }

[ "$(id -u)" = "0" ] || die "нужен root"

# 1. rc.conf.
log "включаю linux_enable + kld_list"
sysrc -q linux_enable="YES" || true
# Добавляем linux linux64 в kld_list, если ещё нет.
cur_kld=$(sysrc -n kld_list 2>/dev/null || echo "")
case " $cur_kld " in
	*" linux "*) : ;;
	*) sysrc -q kld_list="${cur_kld:+$cur_kld }linux linux64" || true ;;
esac

# 2. Установка userland (если пакет доступен).
if command -v pkg >/dev/null 2>&1; then
	if ! pkg info -e linux_base-rl9 >/dev/null 2>&1; then
		log "устанавливаю linux_base-rl9"
		pkg install -y linux_base-rl9 || warn "pkg install linux_base-rl9 не удался"
	fi
else
	warn "pkg не найден — пропуск установки linux_base-rl9"
fi

# 3. fstab-записи для /compat/linux.
log "прописываю /compat/linux в /etc/fstab"
ensure_fstab_line() {
	_line="$1"
	grep -qxF -- "$_line" /etc/fstab 2>/dev/null && return 0
	printf '%s\n' "$_line" >>/etc/fstab
}

ensure_fstab_line "devfs          /compat/linux/dev      devfs   rw,late         0 0"
ensure_fstab_line "tmpfs          /compat/linux/dev/shm  tmpfs   rw,late,size=1g,mode=1777 0 0"
ensure_fstab_line "fdescfs        /compat/linux/dev/fd   fdescfs rw,late,linrdlnk 0 0"
ensure_fstab_line "linprocfs      /compat/linux/proc     linprocfs rw,late       0 0"
ensure_fstab_line "linsysfs       /compat/linux/sys      linsysfs  rw,late       0 0"

# 4. Смонтировать.
log "монтирую /compat/linux (mount -al)"
mount -al 2>/dev/null || warn "mount -al: часть ФС могла не смонтироваться"

# 5. Загрузить модули сейчас.
kldload linux linux64 2>/dev/null || warn "kldload linux (модули могут быть в ядре)"

log "Linuxulator настроен. Проверка: linux-base-rl9 в /compat/linux"
ok "готово"
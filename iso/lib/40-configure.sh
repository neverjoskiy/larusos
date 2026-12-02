#!/bin/sh
#
# 40-configure.sh — настройка системных конфигов внутри chroot.
#
# Функции:
#   write_os_release     — /etc/os-release с брендингом LarusOS
#   write_rc_conf        — /etc/rc.conf (dbus, sddm, linux, kld_list)
#   write_loader_conf    — /boot/loader.conf (UEFI, branding, tunables)
#   write_sysctl_conf    — /etc/sysctl.conf (отзывчивость десктопа)
#   write_fstab          — /etc/fstab (procfs, devfs, tmpfs)
#   set_root_password    — задать пароль root (если задан ROOT_PASSWORD)
#   configure_all        — применить все настройки
#
set -eu

# Записать heredoc-файл в rootfs (с бэкапом).
_write() {
	_dst="${ROOTFS}/$1"
	ensure_dir "$(dirname "$_dst")"
	backup_file "$_dst"
	cat >"$_dst"
}

write_os_release() {
	log "пишу /etc/os-release"
	_write etc/os-release <<EOF
NAME="LarusOS"
VERSION="1.0 (FreeBSD ${FREEBSD_VER} base)"
VERSION_ID="1.0"
ID=larusos
ID_LIKE=freebsd
PRETTY_NAME="LarusOS 1.0"
ANSI_COLOR="1;36"
HOME_URL="https://github.com/neverjoskiy/larusos"
DOCUMENTATION_URL="https://github.com/neverjoskiy/larusos/tree/main/docs"
SUPPORT_URL="https://github.com/neverjoskiy/larusos/issues"
BUG_REPORT_URL="https://github.com/neverjoskiy/larusos/issues"
LOGO=larusos
EOF
}

write_rc_conf() {
	log "пишу /etc/rc.conf"
	# Сохраняем существующие значения, добавляя/переопределяя нужные.
	_write etc/rc.conf <<EOF
# LarusOS rc.conf
hostname="larusos"

# Сеть (DHCP по умолчанию; пользователь поправит при установке).
ifconfig_DEFAULT="DHCP"
sshd_enable="YES"

# Службы десктопа.
dbus_enable="YES"
sddm_enable="YES"
sddm_lang="en_US.UTF-8"

# Linuxulator.
linux_enable="YES"

# Видеодрайверы (KMS). Пользователь/установщик уточнит под своё железо.
kld_list="i915kms amdgpu radeonkms"

# ZFS: импортировать пулы при загрузке.
zfs_enable="YES"

# Не запускать ненужное на десктопе.
sendmail_enable="NONE"
cron_enable="NO"
EOF
}

write_loader_conf() {
	log "пишу /boot/loader.conf"
	# comconsole: вывод загрузчика/ядра на serial (для QEMU-теста в CI и отладки).
	# На реальной машине vidconsole+efifb дают нормальную консоль; comconsole не мешает.
	_write boot/loader.conf <<EOF
# LarusOS loader.conf
# Брендинг загрузчика.
loader_brand="LarusOS"
beastie_brand="LarusOS"

# Загрузка KMS-драйверов на раннем этапе (если собраны как модули).
i915kms_load="YES"
amdgpu_load="YES"

# UEFI + VT + serial (для отладки/QEMU).
efi_max_resolution="1920x1080x32"
kern.vty="vt"
comconsole_speed="115200"
console="comconsole,vidconsole"

# Автозагрузка без лишних пауз.
autoboot_delay="3"
loader_logo="beastie"
EOF
}

write_sysctl_conf() {
	log "пишу /etc/sysctl.conf"
	_write etc/sysctl.conf <<EOF
# LarusOS sysctl.conf — отзывчивость десктопа.
# Планировщик ULE: снижаем порог преемпции для интерактивных задач.
kern.sched.preemption_thresh=20
kern.sched.steal_thresh=5

# Больше буферов для сетевого стека (интерактивность).
kern.ipc.shm_use_phys=1

# ZFS: агрессивнее кэш под рабочие данные.
vfs.zfs.arc_max=2147483648

# Отключаем лишние сообщения ядра в консоль.
kern.msgbuf_show_timestamp=1
EOF
}

write_fstab() {
	log "пишу /etc/fstab"
	_write etc/fstab <<EOF
# LarusOS fstab (базовый; установщик дополнит под целевой диск).
proc    /proc       procfs  rw  0 0
dev     /dev        devfs   rw  0 0
tmpfs   /tmp        tmpfs   rw,mode=1777  0 0
EOF
}

set_root_password() {
	if [ -n "${ROOT_PASSWORD:-}" ]; then
		log "задаю пароль root"
		printf '%s\n' "${ROOT_PASSWORD}" | chroot_run sh -c \
			'pw user mod root -h 0' || warn "не удалось задать пароль root"
	else
		warn "ROOT_PASSWORD не задан — пароль root не установлен"
	fi
}

configure_all() {
	write_os_release
	write_rc_conf
	write_loader_conf
	write_sysctl_conf
	write_fstab
	set_root_password
	ok "системные конфиги записаны"
}
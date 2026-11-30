# LarusOS overlay — файлы, копируемые в rootfs как есть.
#
# Большинство системных конфигов (rc.conf, loader.conf, sysctl.conf, fstab,
# os-release) генерируются динамически в iso/lib/40-configure.sh, чтобы
# учитывать переменные сборки (FREEBSD_VER, ROOT_PASSWORD и т.п.).
#
# Здесь держим статические брендинг-файлы, которые не зависят от сборки.
# Файлы из этого каталога копируются функцией overlay_install() при наличии
# вызова в пайплайне; сейчас пайплайн их не трогает (configure_all покрывает
# всё нужное), но каталог оставлен для расширения (motd, иконки, обои SDDM).
#
# Примеры того, что можно сюда положить:
#   etc/motd
#   usr/local/share/sddm/themes/larus/
#   usr/local/share/wallpapers/LarusOS/
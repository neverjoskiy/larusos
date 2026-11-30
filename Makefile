# LarusOS — top-level convenience Makefile.
#
# ВНИМАНИЕ: этот Makefile НЕ собирает ничего локально на хосте разработчика.
# Реальная сборка выполняется в GitHub Actions (см. .github/workflows/).
# Цели ниже — обёртки для запуска внутри FreeBSD VM в CI или для локальной
# проверки синтаксиса (lint), которая безопасна и не требует тулчейна.

.DEFAULT_GOAL := help

.PHONY: help lint-shell lint-actions kernel iso utils linux clean

help: ## Показать список целей
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | \
		awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-14s\033[0m %s\n", $$1, $$2}'

lint-shell: ## Проверка shell-скриптов (shellcheck)
	./tests/shellcheck.sh

lint-actions: ## Проверка GitHub Actions workflow (actionlint)
	./tests/actionlint.sh

kernel: ## Сборка ядра LARUS (только в FreeBSD VM / CI)
	./kernel/build-kernel.sh

iso: ## Сборка LarusOS.iso (только в FreeBSD VM / CI)
	./iso/build-iso.sh

utils: ## Сборка lr и larusos-installer (только в FreeBSD VM / CI)
	cd lr && cargo build --release
	cd installer && cargo build --release

linux: ## Установка слоя Linuxulator (только в FreeBSD)
	./linux/install-linux.sh

clean: ## Очистка локальных артефактов
	rm -rf work dist out target lr/target installer/target
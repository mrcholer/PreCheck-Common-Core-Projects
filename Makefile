.DEFAULT_GOAL := install

PREFIX ?= $(HOME)/.local
BINDIR ?= $(PREFIX)/bin
PYTHON ?= python3
ROOT := $(CURDIR)
LAUNCHER := $(ROOT)/prtest
TARGET := $(BINDIR)/prtest

.PHONY: all install update uninstall check test version help

all: install

check:
	@set -e; for tool in "$(PYTHON)" cc make nm ar; do \
		command -v "$$tool" >/dev/null 2>&1 || { printf 'Missing dependency: %s\n' "$$tool" >&2; exit 1; }; \
	done
	@"$(PYTHON)" -B -c 'import sys; sys.exit(0 if sys.version_info >= (3, 8) else "Python 3.8 or newer is required")'
	@test -x "$(LAUNCHER)" || { printf 'Launcher is missing or not executable: %s\n' "$(LAUNCHER)" >&2; exit 1; }
	@"$(PYTHON)" -B "$(LAUNCHER)" --version

install: check
	@mkdir -p "$(BINDIR)"
	@set -e; if [ -L "$(TARGET)" ]; then \
		if [ "$$(readlink "$(TARGET)")" != "$(LAUNCHER)" ]; then \
			printf 'Refusing to replace an unrelated link: %s\n' "$(TARGET)" >&2; exit 1; \
		fi; \
	elif [ -e "$(TARGET)" ]; then \
		printf 'Refusing to overwrite: %s\n' "$(TARGET)" >&2; exit 1; \
	else ln -s "$(LAUNCHER)" "$(TARGET)"; fi
	@printf 'Installed: %s -> %s\n' "$(TARGET)" "$(LAUNCHER)"
	@case ":$$PATH:" in *":$(BINDIR):"*) ;; *) printf 'Add %s to your PATH.\n' "$(BINDIR)";; esac

update:
	@command -v git >/dev/null 2>&1 || { printf 'Missing dependency: git\n' >&2; exit 1; }
	@git -C "$(ROOT)" pull --ff-only
	@$(MAKE) --no-print-directory -C "$(ROOT)" install

uninstall:
	@set -e; if [ -L "$(TARGET)" ] && [ "$$(readlink "$(TARGET)")" = "$(LAUNCHER)" ]; then \
		rm "$(TARGET)"; printf 'Removed: %s\n' "$(TARGET)"; \
	elif [ -e "$(TARGET)" ] || [ -L "$(TARGET)" ]; then \
		printf 'Refusing to remove an unrelated file: %s\n' "$(TARGET)" >&2; exit 1; \
	else printf 'Not installed: %s\n' "$(TARGET)"; fi

version:
	@"$(PYTHON)" -B "$(LAUNCHER)" --version

test: check
	@"$(PYTHON)" -B "$(LAUNCHER)" printf --list
	@cd "$(ROOT)" && "$(PYTHON)" -B -m unittest selftest.test_printf selftest.test_live

help:
	@printf '%s\n' 'make / make install   Install prtest locally (no sudo)' \
		'make update           Pull current branch (fast-forward only) and install' \
		'make uninstall        Remove this checkout launcher link' \
		'make check            Check dependencies and launcher' \
		'make test             Run printf harness smoke tests' \
		'make version          Show installed checkout version' \
		'make install PREFIX=/custom/path  Override installation prefix'

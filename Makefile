.DEFAULT_GOAL := all

PREFIX ?= $(HOME)/.local
BINDIR ?= $(PREFIX)/bin
PYTHON ?= python3
ROOT := $(CURDIR)
LAUNCHER := $(ROOT)/prtest
TARGET := $(BINDIR)/prtest

.PHONY: desktop desktop-install desktop-build desktop-test all install update check-updates uninstall check test version help

all: update

desktop: desktop-install
	@"$(PYTHON)" -B desktop/install.py launch

desktop-install: desktop-build
	@"$(PYTHON)" -B desktop/install.py install

desktop-build: check
	@sh desktop/cargo.sh build --release --locked --manifest-path desktop/Cargo.toml --target-dir desktop/target

desktop-test: check
	@"$(PYTHON)" -B desktop/test_setup.py
	@sh desktop/cargo.sh test --locked --manifest-path desktop/Cargo.toml -- --include-ignored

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

check-updates:
	@command -v git >/dev/null 2>&1 || { printf 'Missing dependency: git\n' >&2; exit 1; }
	@set -eu; cd "$(ROOT)"; \
		branch=$$(git symbolic-ref --quiet --short HEAD) || { printf 'Detached HEAD: switch to a branch first.\n' >&2; exit 1; }; \
		upstream=$$(git rev-parse --abbrev-ref --symbolic-full-name '@{upstream}' 2>/dev/null) || { printf 'No upstream configured for %s.\n' "$$branch" >&2; exit 1; }; \
		printf '[1/2] Checking %s against %s...\n' "$$branch" "$$upstream"; \
		git fetch --prune; \
		behind=$$(git rev-list --count "HEAD..@{upstream}"); \
		ahead=$$(git rev-list --count "@{upstream}..HEAD"); \
		printf '[2/2] Local: %s | Remote: %s\n' "$$(git rev-parse --short HEAD)" "$$(git rev-parse --short '@{upstream}')"; \
		if [ "$$behind" -gt 0 ]; then \
			printf '%s incoming commit(s):\n' "$$behind"; git log --oneline "HEAD..@{upstream}"; \
		elif [ "$$ahead" -eq 0 ]; then printf 'Already up to date.\n'; fi; \
		if [ "$$ahead" -gt 0 ]; then printf '%s local commit(s) ahead of upstream.\n' "$$ahead"; fi

update: check-updates
	@printf '\n[UPDATE] Pulling current branch (fast-forward only)...\n'
	@git -C "$(ROOT)" pull --ff-only
	@printf '\n[INSTALL] Applying the latest checkout...\n'
	@$(MAKE) --no-print-directory -C "$(ROOT)" install
	@printf '[DONE] PreCheck is ready at %s.\n' "$$(git -C "$(ROOT)" rev-parse --short HEAD)"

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
	@printf '%s\n' 'make / make update    Check Git, pull updates, install latest version (no sudo)' \
		'make install          Install current checkout without Git/network' \
		'make check-updates    Fetch and show incoming commits without changing files' \
		'make uninstall        Remove this checkout launcher link' \
		'make check            Check dependencies and launcher' \
		'make test             Run printf and Libft live harness smoke tests' \
		'make desktop          Set up Rust, install and open PreCheck' \
		'make desktop-install  Install PreCheck in the Linux app menu' \
		'make desktop-build    Build the release desktop executable' \
		'make desktop-test     Run desktop unit and integration tests' \
		'make version          Show installed checkout version' \
		'make install PREFIX=/custom/path  Override installation prefix'

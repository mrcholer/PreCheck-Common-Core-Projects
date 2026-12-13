#!/bin/sh
# Select a matching compiler and Cargo before parsing the edition 2024 manifest.
set -eu
version=1.90.0

compatible() {
    "$1" --version 2>/dev/null | awk -F '[ .]' '
        NR == 1 { ok = ($2 > 1 || ($2 == 1 && $3 >= 90)) }
        END { exit !ok }'
}

run_if_compatible() {
    if compatible "${CARGO:-cargo}" && compatible "${RUSTC:-rustc}"; then
        exec "${CARGO:-cargo}" "$@"
    fi
}

run_if_compatible "$@"
PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
export PATH
run_if_compatible "$@"

if [ -n "${CARGO:-}${RUSTC:-}" ]; then
    echo "Incompatible CARGO or RUSTC override. Selecting Rust for this build only." >&2
    unset CARGO RUSTC
    run_if_compatible "$@"
fi

# Keep a bootstrap installation private to PreCheck if the user has no rustup.
if ! command -v rustup >/dev/null 2>&1; then
    case ${XDG_DATA_HOME:-} in
        /*) base="$XDG_DATA_HOME/precheck/rust" ;;
        *) base="$HOME/.local/share/precheck/rust" ;;
    esac
    export CARGO_HOME="$base/cargo" RUSTUP_HOME="$base/rustup"
    PATH="$CARGO_HOME/bin:$PATH"
    if [ ! -x "$CARGO_HOME/bin/rustup" ]; then
        echo "Installing Rust $version for PreCheck in $base" >&2
        RUSTUP_INIT_SKIP_PATH_CHECK=yes "${PYTHON:-python3}" "$(dirname "$0")/bootstrap.py" "$version"
    fi
fi

# Use the actual toolchain directory so an old system rustc cannot shadow it.
use_toolchain() {
    bin=$(RUSTUP_AUTO_INSTALL=0 rustup which --toolchain "$1" cargo 2>/dev/null) || return 0
    shift
    PATH="${bin%/*}:$PATH"
    run_if_compatible "$@"
}

use_toolchain "$version" "$@"
use_toolchain stable "$@"
echo "Installing Rust $version with rustup for PreCheck..." >&2
rustup toolchain install "$version" --profile minimal --no-self-update
use_toolchain "$version" "$@"
echo "Rust $version was installed but cargo or rustc could not run." >&2
exit 1

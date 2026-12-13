#!/bin/sh
# Check both tools before Cargo tries to parse the edition 2024 manifest.
set -eu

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
# A distro Cargo can precede the rustup proxies. Keep explicit tool overrides.
if [ -z "${CARGO:-}" ]; then
    PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
    export PATH
    run_if_compatible "$@"
    if command -v rustup >/dev/null 2>&1; then
        for toolchain in 1.90.0 stable; do
            bin=$(rustup which --toolchain "$toolchain" cargo 2>/dev/null) || continue
            PATH="${bin%/*}:$PATH"
            run_if_compatible "$@"
        done
    fi
fi

printf '%s\n' 'PreCheck Desktop requires Cargo and rustc 1.90 or newer.' >&2
if command -v rustup >/dev/null 2>&1; then
    printf '%s\n' 'Run: rustup toolchain install 1.90.0 --profile minimal' >&2
else
    printf '%s\n' 'Install Rust with https://rustup.rs/ (no sudo required).' >&2
fi
printf '%s\n' 'Check any CARGO or RUSTC overrides, then retry make desktop.' >&2
exit 1

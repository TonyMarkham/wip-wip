set shell := ["bash", "-eu", "-o", "pipefail", "-c"]
set windows-shell := ["pwsh.exe", "-NoLogo", "-NoProfile", "-Command"]

# Rust target triple for 64-bit ARM Linux with glibc. Used by `targets` and `check-cross`.
arch_linux_arm := "aarch64-unknown-linux-gnu"
# Rust target triple for 64-bit x86 Linux with glibc. Used by `targets` and `check-cross`.
arch_linux_x86 := "x86_64-unknown-linux-gnu"
# Rust target triple for macOS on Apple silicon. Used by `targets` and `check-cross`.
arch_macos_arm := "aarch64-apple-darwin"

confidence:
    @just --justfile "{{justfile()}}" clear-screen
    @just --justfile "{{justfile()}}" separator
    @just --justfile "{{justfile()}}" fmt
    @just --justfile "{{justfile()}}" separator
    @just --justfile "{{justfile()}}" check
    @just --justfile "{{justfile()}}" separator
    @just --justfile "{{justfile()}}" clippy
    @just --justfile "{{justfile()}}" separator
    @just --justfile "{{justfile()}}" test
    @just --justfile "{{justfile()}}" separator
    @just --justfile "{{justfile()}}" build
    @just --justfile "{{justfile()}}" separator
    @just --justfile "{{justfile()}}" release
    @just --justfile "{{justfile()}}" separator

# Clears the screen, but only when output goes to a terminal, so piped, CI and LLM runs skip it.
[unix]
clear-screen:
    @if [ -t 1 ]; then clear; fi

# Clears the screen, but only when output goes to a terminal, so piped, CI and LLM runs skip it.
[windows]
clear-screen:
    @if (-not [Console]::IsOutputRedirected) { Clear-Host }

separator:
    @echo ''
    @echo '// *============================================================================================* //'
    @echo ''

fmt:
    cargo fmt

check:
    cargo check

clippy:
    cargo clippy --workspace --all-targets --no-deps -- -D warnings

test:
    cargo test --workspace

# Installs the standard library for each cross-check target. Safe to run again.
targets:
    rustup target add {{arch_linux_x86}} {{arch_linux_arm}} {{arch_macos_arm}}

# Type-checks the workspace for Linux and macOS, so their cfg-gated backends compile. Run `just targets` once first.
check-cross:
    cargo check --workspace --all-targets --target {{arch_linux_x86}}
    cargo check --workspace --all-targets --target {{arch_linux_arm}}
    cargo check --workspace --all-targets --target {{arch_macos_arm}}

build:
    cargo build

release:
    cargo build --release

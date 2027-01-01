#!/usr/bin/env bash
set -euo pipefail

main() {
  local update=0 profile=default

  while (($#)); do
    case $1 in
      -u|--update)  update=1 ;;
      -p|--profile) profile=${2:?--profile requires a value}; shift ;;
      -h|--help)    usage; return 0 ;;
      *)            fail "unknown option: $1" ;;
    esac
    shift
  done

  case $profile in
    minimal|default|complete) ;;
    *) fail "invalid profile: $profile" ;;
  esac

  case $(uname -s) in
    Linux|Darwin) ;;
    *) fail "unsupported OS: $(uname -s)" ;;
  esac

  command -v curl >/dev/null || fail 'curl is required'

  load_rust_env

  local rustup
  rustup=$(rustup_path)

  if [[ -n $rustup ]]; then
    update_rust "$rustup" "$update"
  else
    install_rust "$profile"
  fi

  load_rust_env
  info 'Done:'
  rustc --version
  cargo --version
  rustup --version
}

fail() { printf 'install-rust: %s\n' "$*" >&2; exit 1; }
info() { printf 'install-rust: %s\n' "$*"; }

usage() {
  cat <<'EOF'
Usage: install-rust.sh [OPTIONS]
  -u, --update       Update Rust toolchain without prompting
  -p, --profile P    rustup profile: minimal|default|complete
  -h, --help         Show this help
EOF
}

load_rust_env() {
  local cargo_home=${CARGO_HOME:-$HOME/.cargo}
  if [[ -f $cargo_home/env ]]; then
    # shellcheck disable=SC1091
    . "$cargo_home/env"
  fi
}

rustup_path() {
  if command -v rustup; then
    return
  fi

  local bin=${CARGO_HOME:-$HOME/.cargo}/bin/rustup
  if [[ -x $bin ]]; then
    printf '%s\n' "$bin"
  fi
}

ask_update() {
  [[ -t 0 ]] || return 1

  local answer
  read -r -p 'Rust is already installed. Update? [y/N] ' answer
  [[ $answer =~ ^[Yy]([Ee][Ss])?$ ]]
}

update_rust() {
  local rustup=$1 force=$2
  info "Rust installed: $("$rustup" --version)"

  if ((force)) || ask_update; then
    info 'Updating Rust...'
    "$rustup" update
    return
  fi

  info 'Update skipped (use --update).'
}

install_rust() {
  local profile=$1
  info "Installing Rust (profile: $profile)..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --default-toolchain stable --profile "$profile"
}

main "$@"

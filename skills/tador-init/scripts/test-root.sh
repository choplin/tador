#!/usr/bin/env bash

set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
fixture_parent="${TADOR_TEST_TMPDIR:-${TMPDIR:-/tmp}}"
fixture_dir="$(mktemp -d "$fixture_parent/tador-root.XXXXXX")"
trap 'rm -rf "$fixture_dir"' EXIT

data_home="$fixture_dir/data"
config_home="$fixture_dir/config"
XDG_DATA_HOME="$data_home" XDG_CONFIG_HOME="$config_home" \
  bash "$script_dir/setup.sh" >/dev/null

assert_root() {
  local notebook=$1
  local expected="$fixture_dir/expected"
  local actual="$fixture_dir/actual"

  printf '%s\n' "$notebook" > "$expected"
  zk -W "$notebook" root > "$actual"
  if ! cmp -s "$expected" "$actual"; then
    printf 'expected root output:\n' >&2
    cat "$expected" >&2
    printf 'actual root output:\n' >&2
    cat "$actual" >&2
    exit 1
  fi
}

default_notebook="$data_home/tador"
assert_root "$default_notebook"

custom_notebook="$fixture_dir/custom notebook with spaces"
zk --no-input init "$custom_notebook" >/dev/null
cp "$script_dir/../assets/config.toml" "$custom_notebook/.zk/config.toml"
assert_root "$custom_notebook"

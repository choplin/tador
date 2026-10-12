#!/usr/bin/env bash

set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
settings="$script_dir/settings.sh"
fixture_parent="${TADOR_TEST_TMPDIR:-${TMPDIR:-/tmp}}"
fixture_dir="$(mktemp -d "$fixture_parent/tador-settings.XXXXXX")"
trap 'rm -rf "$fixture_dir"' EXIT

export XDG_CONFIG_HOME="$fixture_dir/config"
config_dir="$XDG_CONFIG_HOME/tador"
config_file="$config_dir/config.toml"

assert_status() {
  local expected=$1
  shift
  local actual=0

  "$@" >/dev/null 2>&1 || actual=$?
  if [[ $actual -ne $expected ]]; then
    printf 'expected status %s, got %s: %s\n' "$expected" "$actual" "$*" >&2
    exit 1
  fi
}

assert_output() {
  local expected=$1
  shift
  local actual

  actual="$("$@")"
  if [[ $actual != "$expected" ]]; then
    printf 'expected <%s>, got <%s>: %s\n' "$expected" "$actual" "$*" >&2
    exit 1
  fi
}

assert_status 1 "$settings" get browse.viewer

mkdir -p "$config_dir"
printf '%s\n' \
  '[other]' \
  'viewer = "ignored"' \
  '' \
  '[browse]' \
  'viewer = "less -R" # keep colors' > "$config_file"
assert_output 'less -R' "$settings" get browse.viewer

printf '%s\n' \
  '[browse]' \
  'command = "ignored"' \
  '' \
  '[editor]' \
  'command = "code --wait" # keep the process attached' > "$config_file"
assert_output 'code --wait' "$settings" get editor.command

printf '%s\n' '[browse]' "viewer = 'viewer --literal # value'" > "$config_file"
assert_output 'viewer --literal # value' "$settings" get browse.viewer

printf '%s\n' '[browse]' 'viewer = "less\t-R"' > "$config_file"
assert_output $'less\t-R' "$settings" get browse.viewer

printf '%s\n' '[browse]' 'viewer = less' > "$config_file"
assert_status 2 "$settings" get browse.viewer

printf '%s\n' '[browse]' 'viewer = "one"' 'viewer = "two"' > "$config_file"
assert_status 2 "$settings" get browse.viewer

printf '%s\n' '[editor]' 'command = code' > "$config_file"
assert_status 2 "$settings" get editor.command

printf '%s\n' '[editor]' 'command = "one"' 'command = "two"' > "$config_file"
assert_status 2 "$settings" get editor.command

assert_status 64 "$settings" get unknown.key

#!/usr/bin/env bash
# Read tador's user-owned settings without evaluating them as shell code.

set -euo pipefail

usage() {
  printf 'usage: %s get {browse.viewer|editor.command}\n' "${0##*/}" >&2
  exit 64
}

if [[ $# -ne 2 || $1 != get ]]; then
  usage
fi

case "$2" in
  browse.viewer|editor.command) ;;
  *) usage ;;
esac

requested=$2
requested_section="${requested%%.*}"
requested_key="${requested#*.}"

config_file="${XDG_CONFIG_HOME:-$HOME/.config}/tador/config.toml"
[[ -f "$config_file" ]] || exit 1

awk -v requested="$requested" \
  -v requested_section="$requested_section" \
  -v requested_key="$requested_key" '
  function trim(value) {
    sub(/^[[:space:]]+/, "", value)
    sub(/[[:space:]]+$/, "", value)
    return value
  }

  function fail(message) {
    printf "tador: %s:%d: %s\n", FILENAME, FNR, message > "/dev/stderr"
    invalid = 1
    exit
  }

  function parse_string(raw,    quote, value, escaped, i, char, rest) {
    raw = trim(raw)
    quote = substr(raw, 1, 1)
    if (quote != "\"" && quote != "\047") {
      fail(requested " must be a quoted TOML string")
    }

    value = ""
    escaped = 0
    for (i = 2; i <= length(raw); i++) {
      char = substr(raw, i, 1)

      if (quote == "\"" && escaped) {
        if (char == "n") value = value "\n"
        else if (char == "r") value = value "\r"
        else if (char == "t") value = value "\t"
        else if (char == "\"") value = value "\""
        else if (char == "\\") value = value "\\"
        else fail(requested " contains an unsupported escape")
        escaped = 0
        continue
      }

      if (quote == "\"" && char == "\\") {
        escaped = 1
        continue
      }

      if (char == quote) {
        rest = trim(substr(raw, i + 1))
        if (rest != "" && substr(rest, 1, 1) != "#") {
          fail("unexpected content after " requested)
        }
        return value
      }

      value = value char
    }

    fail("unterminated " requested " string")
  }

  /^[[:space:]]*#/ || /^[[:space:]]*$/ { next }

  /^[[:space:]]*\[/ {
    section = $0
    sub(/[[:space:]]*#.*/, "", section)
    section = trim(section)
    in_requested_section = (section == "[" requested_section "]")
    next
  }

  in_requested_section && $0 ~ "^[[:space:]]*" requested_key "[[:space:]]*=" {
    if (found) fail(requested " is defined more than once")
    raw = $0
    sub(/^[^=]*=/, "", raw)
    value = parse_string(raw)
    found = 1
  }

  END {
    if (invalid) exit 2
    if (!found) exit 1
    print value
  }
' "$config_file"

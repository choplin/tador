#!/usr/bin/env bash
# Open one note in tador's configured editor without evaluating shell code.

set -euo pipefail

if [[ $# -ne 1 ]]; then
  printf 'usage: %s <note-path>\n' "${0##*/}" >&2
  exit 64
fi

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
settings="$script_dir/settings.sh"

if [[ -n ${TADOR_EDITOR:-} ]]; then
  editor="$TADOR_EDITOR"
else
  settings_status=0
  editor="$("$settings" get editor.command)" || settings_status=$?
  if [[ $settings_status -gt 1 ]]; then
    exit "$settings_status"
  fi
  if [[ $settings_status -eq 1 || -z $editor ]]; then
    editor="${EDITOR:-vi}"
  fi
fi

read -r -a editor_command <<< "$editor"
if [[ ${#editor_command[@]} -eq 0 ]] ||
  ! command -v "${editor_command[0]}" >/dev/null 2>&1; then
  printf 'tador editor is not executable: %s\n' "$editor" >&2
  exit 127
fi

exec "${editor_command[@]}" "$1"

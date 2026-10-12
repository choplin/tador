#!/usr/bin/env bash
# Human-only fzf picker: select a note and open it in the configured viewer.

set -euo pipefail

command -v fzf >/dev/null 2>&1 || {
  printf '%s\n' \
    'browse requires fzf but it is not installed. Install it (e.g. `brew install fzf`) and retry.' >&2
  exit 1
}

wiki="${ZK_NOTEBOOK_DIR:?browse requires ZK_NOTEBOOK_DIR}"
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
settings="$script_dir/settings.sh"
editor="$script_dir/editor.sh"

if [[ $# -eq 0 ]]; then
  caller_dir="${TADOR_BROWSE_CALLER_DIR:-${OLDPWD:-.}}"
  if common_dir="$(git -C "$caller_dir" rev-parse --path-format=absolute --git-common-dir 2>/dev/null)"; then
    scope="$(basename "$(dirname "$common_dir")")"
    [[ -d "$wiki/$scope" ]] && set -- "$scope/"
  fi
fi

if ! selected="$({
  zk scan "$@" |
    jq -r '[.path, .title, (.tags | map("#"+.) | join(" ")), "\u001b[2m" + ((.snippet // "") | gsub("\\s+"; " ")) + "\u001b[0m"] | @tsv' |
    fzf --ansi --delimiter=$'\t' --with-nth=2.. --prompt='browse> ' \
      --header='enter: view · ctrl-e: edit · esc: quit' \
      --preview="cat \"$wiki\"/{1}" \
      --bind="ctrl-e:execute(\"$editor\" \"$wiki\"/{1})+abort"
})"; then
  exit 0
fi

[[ -n "$selected" ]] || exit 0
selected_path="${selected%%$'\t'*}"
note="$wiki/$selected_path"

if [[ -n ${TADOR_VIEWER:-} ]]; then
  viewer="$TADOR_VIEWER"
else
  settings_status=0
  viewer="$("$settings" get browse.viewer)" || settings_status=$?
  if [[ $settings_status -gt 1 ]]; then
    exit "$settings_status"
  fi
  if [[ $settings_status -eq 1 || -z $viewer ]]; then
    viewer="${PAGER:-less}"
  fi
fi

read -r -a viewer_command <<< "$viewer"
if [[ ${#viewer_command[@]} -eq 0 ]] || ! command -v "${viewer_command[0]}" >/dev/null 2>&1; then
  printf 'browse viewer is not executable: %s\n' "$viewer" >&2
  exit 127
fi

exec "${viewer_command[@]}" "$note"

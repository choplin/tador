#!/usr/bin/env bash

set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
fixture_parent="${TADOR_TEST_TMPDIR:-${TMPDIR:-/tmp}}"
fixture_dir="$(mktemp -d "$fixture_parent/tador-browse.XXXXXX")"
trap 'rm -rf "$fixture_dir"' EXIT

bin="$fixture_dir/bin"
notebook="$fixture_dir/notebook with spaces"
config_dir="$fixture_dir/config/tador"
mkdir -p "$bin" "$notebook/global" "$notebook/repo" "$config_dir"
mkdir -p "$notebook/.zk"
cp "$script_dir/browse.sh" "$script_dir/editor.sh" "$script_dir/settings.sh" \
  "$notebook/.zk/"
browse="$notebook/.zk/browse.sh"

export PATH="$bin:$PATH"
export ZK_NOTEBOOK_DIR="$notebook"
export XDG_CONFIG_HOME="$fixture_dir/config"
export VIEWER_LOG="$fixture_dir/viewer.log"
export FZF_LOG="$fixture_dir/fzf.log"
export ZK_LOG="$fixture_dir/zk.log"

printf 'body\n' > "$notebook/global/note with spaces.md"

cat > "$bin/zk" <<'SCRIPT'
#!/usr/bin/env bash
printf '%s\n' "$*" >> "$ZK_LOG"
printf '%s\n' '{"path":"global/note with spaces.md","title":"Note","tags":["test"],"snippet":"body"}'
SCRIPT

cat > "$bin/fzf" <<'SCRIPT'
#!/usr/bin/env bash
printf '%s\n' "$@" > "$FZF_LOG"
[[ ${FZF_CANCEL:-0} == 1 ]] && exit 130
awk 'NR == 1 { selected = $0 } END { if (selected != "") print selected }'
SCRIPT

cat > "$bin/git" <<SCRIPT
#!/usr/bin/env bash
printf '%s\n' '$fixture_dir/repo/.git'
SCRIPT

cat > "$bin/viewer" <<'SCRIPT'
#!/usr/bin/env bash
printf '%s\n' "$@" > "$VIEWER_LOG"
SCRIPT
cp "$bin/viewer" "$bin/less"
chmod +x "$bin/zk" "$bin/fzf" "$bin/git" "$bin/viewer" "$bin/less"

assert_lines() {
  local file=$1
  shift
  local expected actual
  expected="$(printf '%s\n' "$@")"
  actual="$(cat "$file")"
  if [[ $actual != "$expected" ]]; then
    printf 'expected lines:\n%s\nactual lines:\n%s\n' "$expected" "$actual" >&2
    exit 1
  fi
}

config_file="$config_dir/config.toml"
printf '%s\n' '[browse]' "viewer = \"$bin/viewer --from-config\"" > "$config_file"

TADOR_VIEWER="$bin/viewer --from-env" PAGER="$bin/viewer --from-pager" \
  "$browse" global/
assert_lines "$VIEWER_LOG" --from-env "$notebook/global/note with spaces.md"

unset TADOR_VIEWER
PAGER="$bin/viewer --from-pager" "$browse" global/
assert_lines "$VIEWER_LOG" --from-config "$notebook/global/note with spaces.md"

rm "$config_file"
PAGER="$bin/viewer --from-pager" "$browse" global/
assert_lines "$VIEWER_LOG" --from-pager "$notebook/global/note with spaces.md"

unset PAGER
"$browse" global/
assert_lines "$VIEWER_LOG" "$notebook/global/note with spaces.md"

: > "$VIEWER_LOG"
FZF_CANCEL=1 "$browse" global/
[[ ! -s "$VIEWER_LOG" ]] || {
  printf 'viewer launched after browse cancellation\n' >&2
  exit 1
}

: > "$ZK_LOG"
"$browse"
assert_lines "$ZK_LOG" 'scan repo/'

rg -F 'enter: view · ctrl-e: edit · esc: quit' "$FZF_LOG" >/dev/null
rg -F "ctrl-e:execute(\"$notebook/.zk/editor.sh\" \"$notebook\"/{1})+abort" "$FZF_LOG" >/dev/null

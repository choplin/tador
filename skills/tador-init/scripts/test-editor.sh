#!/usr/bin/env bash

set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
fixture_parent="${TADOR_TEST_TMPDIR:-${TMPDIR:-/tmp}}"
fixture_dir="$(mktemp -d "$fixture_parent/tador-editor.XXXXXX")"
trap 'rm -rf "$fixture_dir"' EXIT

bin="$fixture_dir/bin"
config_dir="$fixture_dir/config/tador"
note="$fixture_dir/note with spaces.md"
log="$fixture_dir/editor.log"
mkdir -p "$bin" "$config_dir"
printf 'body\n' > "$note"

cat > "$bin/editor" <<'SCRIPT'
#!/usr/bin/env bash
printf '%s\n' "$@" > "$EDITOR_LOG"
SCRIPT
cp "$bin/editor" "$bin/vi"
chmod +x "$bin/editor" "$bin/vi"

export PATH="$bin:$PATH"
export XDG_CONFIG_HOME="$fixture_dir/config"
export EDITOR_LOG="$log"
config_file="$config_dir/config.toml"

assert_lines() {
  local expected actual
  expected="$(printf '%s\n' "$@")"
  actual="$(cat "$log")"
  if [[ $actual != "$expected" ]]; then
    printf 'expected lines:\n%s\nactual lines:\n%s\n' "$expected" "$actual" >&2
    exit 1
  fi
}

TADOR_EDITOR="$bin/editor --from-env" EDITOR="$bin/editor --from-editor" \
  "$script_dir/editor.sh" "$note"
assert_lines --from-env "$note"

printf '%s\n' '[editor]' "command = \"$bin/editor --from-config\"" > "$config_file"
EDITOR="$bin/editor --from-editor" "$script_dir/editor.sh" "$note"
assert_lines --from-config "$note"

printf '%s\n' '[browse]' 'viewer = "less"' > "$config_file"
EDITOR="$bin/editor --from-editor" "$script_dir/editor.sh" "$note"
assert_lines --from-editor "$note"

rm "$config_file"
unset EDITOR
"$script_dir/editor.sh" "$note"
assert_lines "$note"

printf '%s\n' '[editor]' 'command = editor' 'command = duplicate' > "$config_file"
status=0
"$script_dir/editor.sh" "$note" >/dev/null 2>&1 || status=$?
[[ $status -eq 2 ]] || {
  printf 'expected invalid config status 2, got %s\n' "$status" >&2
  exit 1
}

rg -F 'ctrl-e:execute(\"$editor\" \"$wiki\"/{1})+abort' "$script_dir/browse.sh" >/dev/null
rg -F 'ctrl-o:execute(\"$editor\"' "$script_dir/walk.sh" >/dev/null

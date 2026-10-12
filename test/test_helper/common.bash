fail_test() {
  printf 'failure: %s\n' "$1" >&2
  return 1
}

assert_success() {
  local context=${1:-command}
  if [[ $status -ne 0 ]]; then
    printf '%s\n' "$output" >&2
    fail_test "$context returned status $status"
  fi
}

assert_status() {
  local expected=$1
  local context=${2:-command}
  if [[ $status -ne $expected ]]; then
    printf '%s\n' "$output" >&2
    fail_test "$context returned status $status; expected $expected"
  fi
}

assert_output_contains() {
  local expected=$1
  local context=${2:-output}
  [[ $output == *"$expected"* ]] || {
    printf '%s\n' "$output" >&2
    fail_test "$context did not contain: $expected"
  }
}

assert_files_equal() {
  local expected=$1
  local actual=$2
  local context=$3
  if ! cmp -s "$expected" "$actual"; then
    diff -u "$expected" "$actual" >&2 || true
    fail_test "$context"
  fi
}

require_command() {
  command -v "$1" >/dev/null 2>&1 || {
    printf 'error: %s is required by the verb regression suite\n' "$1" >&2
    return 127
  }
}

snapshot_deployment() {
  local destination=$1
  local relative
  : > "$destination"
  for relative in \
    .zk/config.toml \
    .zk/templates/default.md \
    .zk/completions/tador.bash \
    .zk/completions/tador.zsh \
    .zk/browse.sh \
    .zk/editor.sh \
    .zk/settings.sh \
    .zk/walk.sh; do
    [[ -f "$NOTEBOOK/$relative" ]] || \
      fail_test "setup did not install $relative"
    cksum "$NOTEBOOK/$relative" >> "$destination"
  done
}

run_in_demo() {
  (cd "$DEMO_REPOSITORY" && "$@")
}

create_archive_probe() {
  cd "$DEMO_REPOSITORY"
  printf '%s\n' 'A temporary archived note.' | \
    zk new "$SCOPE" --title 'Archive probe'
}

run_without_fzf() {
  local command=$1
  PATH="$EMPTY_PATH" ZK_NOTEBOOK_DIR="$NOTEBOOK" \
    "$BASH_PATH" "$REPO_ROOT/skills/tador-init/scripts/$command.sh" probe
}

setup_fixture() {
  local fixture_parent

  for dependency in bash cmp cksum diff git jq rg zk; do
    require_command "$dependency"
  done

  REPO_ROOT="$(cd "$BATS_TEST_DIRNAME/.." && pwd)"
  fixture_parent="${TADOR_TEST_TMPDIR:-${TMPDIR:-/tmp}}"
  FIXTURE_ROOT="$(mktemp -d "$fixture_parent/tador-verbs.XXXXXX")"
  SCOPE=tador-demo
  DATA_HOME="$FIXTURE_ROOT/data"
  CONFIG_HOME="$FIXTURE_ROOT/config"
  NOTEBOOK="$DATA_HOME/tador"
  DEMO_REPOSITORY="$FIXTURE_ROOT/worktree/$SCOPE"
  GLOBAL_CONFIG="$CONFIG_HOME/zk/config.toml"
  DEPLOYMENT_BEFORE="$FIXTURE_ROOT/deployment.before"
  GLOBAL_CONFIG_BEFORE="$FIXTURE_ROOT/global-config.before"
  EMPTY_PATH="$FIXTURE_ROOT/empty-path"
  BASH_PATH="$(command -v bash)"

  export REPO_ROOT FIXTURE_ROOT SCOPE DATA_HOME CONFIG_HOME NOTEBOOK
  export DEMO_REPOSITORY GLOBAL_CONFIG DEPLOYMENT_BEFORE GLOBAL_CONFIG_BEFORE
  export EMPTY_PATH BASH_PATH
  export XDG_DATA_HOME="$DATA_HOME"
  export XDG_CONFIG_HOME="$CONFIG_HOME"

  mkdir -p "$(dirname "$GLOBAL_CONFIG")" "$EMPTY_PATH"
  printf '%s\n' \
    '# Existing user-owned configuration; setup must preserve this file.' \
    '[notebook]' \
    "dir = \"$NOTEBOOK\"" > "$GLOBAL_CONFIG"
  cp "$GLOBAL_CONFIG" "$GLOBAL_CONFIG_BEFORE"

  "$REPO_ROOT/scripts/setup-test-fixture.sh" "$FIXTURE_ROOT" >/dev/null
  snapshot_deployment "$DEPLOYMENT_BEFORE"

  ln -s "$(command -v basename)" "$EMPTY_PATH/basename"
  ln -s "$(command -v dirname)" "$EMPTY_PATH/dirname"
}

teardown_fixture() {
  [[ -z ${FIXTURE_ROOT:-} ]] || rm -rf "$FIXTURE_ROOT"
}

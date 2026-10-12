#!/usr/bin/env bats

bats_require_minimum_version 1.12.0
load 'test_helper/common'

setup_file() {
  unset TADOR_INCLUDE_ARCHIVED
  setup_fixture
}

teardown_file() {
  teardown_fixture
}

setup() {
  unset TADOR_INCLUDE_ARCHIVED
}

@test "setup is idempotent and preserves an existing global config" {
  run env XDG_DATA_HOME="$DATA_HOME" XDG_CONFIG_HOME="$CONFIG_HOME" \
    bash "$REPO_ROOT/skills/tador-init/scripts/setup.sh"
  assert_success 'second setup'

  snapshot_deployment "$FIXTURE_ROOT/deployment.after"
  assert_files_equal "$GLOBAL_CONFIG_BEFORE" "$GLOBAL_CONFIG" \
    'setup overwrote the existing global zk config'
  assert_files_equal "$DEPLOYMENT_BEFORE" "$FIXTURE_ROOT/deployment.after" \
    'second setup changed deployed artifacts'
}

@test "scan distinguishes missing, empty, and populated sources" {
  run run_in_demo zk scan
  assert_success 'zk scan'
  [[ ${#lines[@]} -eq 3 ]] || fail_test 'scan did not return all fixture notes'

  printf '%s\n' "$output" | jq -e '
    select(.title == "Circuit breaker")
    | .sources_present == true and .sources == []
  ' >/dev/null || fail_test 'scan did not preserve explicit sources: []'
  printf '%s\n' "$output" | jq -e '
    select(.title == "Retry policy")
    | .sources_present == true
      and .sources == ["https://example.com/retry-policy"]
  ' >/dev/null || fail_test 'scan did not expose populated sources'
  printf '%s\n' "$output" | jq -e '
    select(.title == "Timeout budget")
    | .sources_present == false and .sources == null
  ' >/dev/null || fail_test 'scan did not identify the legacy sources state'
}

@test "find presents every matching fixture note" {
  run run_in_demo zk find bounded
  assert_success 'zk find'
  assert_output_contains 'Circuit breaker' 'find output'
  assert_output_contains 'Retry policy' 'find output'
  assert_output_contains 'Timeout budget' 'find output'
}

@test "show prints the complete matching note" {
  run run_in_demo zk show 'Retry policy'
  assert_success 'zk show'
  assert_output_contains \
    'Bounded retries use [[timeout-budget]] and [[circuit-breaker]].' \
    'show output'
}

@test "links reports both outbound fixture links" {
  run run_in_demo zk links "$SCOPE/retry-policy.md"
  assert_success 'zk links'
  printf '%s\n' "$output" | jq -s -e '
    length == 2
    and all(.[]; .dir == "out")
    and ([.[].title] | sort == ["Circuit breaker", "Timeout budget"])
  ' >/dev/null || fail_test 'links returned an unexpected graph edge set'
}

@test "tags reports deterministic fixture counts" {
  run run_in_demo zk tags
  assert_success 'zk tags'
  printf '%s\n' "$output" | jq -s -e '
    any(.[]; .name == "reliability" and .count == 3)
    and any(.[]; .name == "api" and .count == 2)
    and any(.[]; .name == "latency" and .count == 1)
  ' >/dev/null || fail_test 'tags returned unexpected fixture counts'
}

@test "help exposes the human discovery commands" {
  run run_in_demo zk help
  assert_success 'zk help'
  assert_output_contains 'find <query>' 'help output'
  assert_output_contains 'browse [filters…]' 'help output'
}

@test "new seeds sources and archive requires explicit opt-in" {
  run create_archive_probe
  assert_success 'zk new'
  new_file=${output##*$'\n'}
  new_path="$SCOPE/$(basename "$new_file")"
  [[ -f "$NOTEBOOK/$new_path" ]] || fail_test 'new did not create the note'
  rg -F 'sources: []' "$NOTEBOOK/$new_path" >/dev/null || \
    fail_test 'new note omitted sources: []'

  run run_in_demo zk archive "$new_path"
  assert_success 'zk archive'

  run run_in_demo zk scan -m 'Archive probe'
  assert_success 'default archive scan'
  [[ -z $output ]] || fail_test 'default scan included an archived note'

  run run_in_demo env TADOR_INCLUDE_ARCHIVED=1 \
    zk scan -m 'Archive probe'
  assert_success 'archive opt-in scan'
  printf '%s\n' "$output" | jq -e \
    'select(.title == "Archive probe")' >/dev/null || \
    fail_test 'archive opt-in omitted the archived note'
}

@test "bundled scripts and available completions parse" {
  local script
  for script in \
    "$REPO_ROOT"/scripts/*.sh \
    "$REPO_ROOT"/skills/tador-init/scripts/*.sh; do
    run bash -n "$script"
    assert_success "bash syntax: ${script#"$REPO_ROOT/"}"
  done

  run bash -n "$REPO_ROOT/skills/tador-init/assets/tador.bash"
  assert_success 'bash completion syntax'
  if command -v zsh >/dev/null 2>&1; then
    run zsh -n "$REPO_ROOT/skills/tador-init/assets/tador.zsh"
    assert_success 'zsh completion syntax'
  fi
}

@test "zsh completion registers when sourced after compinit" {
  command -v zsh >/dev/null 2>&1 || skip 'zsh is not available'

  run zsh -f -c '
    autoload -Uz compinit
    compinit -D
    source "$1"
    [[ ${_comps[zk]} == _zk ]]
  ' zsh "$REPO_ROOT/skills/tador-init/assets/tador.zsh"
  assert_success 'zsh completion registration'
}

@test "interactive verbs explain the missing fzf dependency" {
  local command
  for command in browse walk; do
    run run_without_fzf "$command"
    assert_status 1 "$command without fzf"
    assert_output_contains 'requires fzf' "$command error"
  done
}

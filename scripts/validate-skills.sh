#!/usr/bin/env bash
set -euo pipefail

readonly expected_version="v1.6.0"

if ! command -v skill-validator >/dev/null 2>&1; then
  printf 'error: skill-validator %s is required\n' "$expected_version" >&2
  exit 127
fi

actual_version="$(skill-validator --version)"
if [[ "$actual_version" != "skill-validator version $expected_version" ]]; then
  printf 'error: expected skill-validator %s, got %s\n' \
    "$expected_version" "$actual_version" >&2
  exit 1
fi

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

operation_skill_files=(
  skills/tador-base/SKILL.md
  skills/tador-capture/SKILL.md
  skills/tador-distill/SKILL.md
  skills/tador-overview/SKILL.md
  skills/tador-retrieve/SKILL.md
)
implicit_setup_pattern='(bash|sh) .*scripts/setup\.sh|Every tador skill runs that setup first|run its Setup|Setup resolves|Setup \+ scope'
if implicit_setup_hits="$(grep -En "$implicit_setup_pattern" "${operation_skill_files[@]}")"; then
  printf '%s\n' "$implicit_setup_hits" >&2
  printf '%s\n' \
    'error: tador operation skills must not run setup implicitly' >&2
  exit 1
fi

args=(check --strict --allow-extra-frontmatter --allow-dirs agents --output compact)

# On CI, always show the report so the job log records what ran.
if [[ "${GITHUB_ACTIONS:-}" == "true" ]]; then
  exec skill-validator "${args[@]}" --emit-annotations skills/
fi

# Locally, stay silent on success and report only warnings and errors.
output="$(skill-validator "${args[@]}" skills/ 2>&1)" && exit 0
status=$?
printf '%s\n' "$output" >&2
exit "$status"

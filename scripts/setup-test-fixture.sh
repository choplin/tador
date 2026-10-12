#!/usr/bin/env bash

set -euo pipefail

if [[ $# -ne 1 ]]; then
  printf 'usage: %s <fixture-root>\n' "$0" >&2
  exit 64
fi

fixture_root=$1
repository_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
scope=tador-demo
data_home="$fixture_root/data"
config_home="$fixture_root/config"
notebook="$data_home/tador"
demo_repository="$fixture_root/worktree/$scope"

mkdir -p "$data_home" "$config_home" "$demo_repository"
if [[ ! -d "$demo_repository/.git" ]]; then
  git init --quiet "$demo_repository"
fi

XDG_DATA_HOME="$data_home" \
XDG_CONFIG_HOME="$config_home" \
  bash "$repository_root/skills/tador-init/scripts/setup.sh" >/dev/null

mkdir -p "$notebook/$scope"
cp "$repository_root/docs/media/source/fixtures/"*.md "$notebook/$scope/"

XDG_DATA_HOME="$data_home" \
XDG_CONFIG_HOME="$config_home" \
  zk reindex >/dev/null

printf '%s\n' "$notebook"

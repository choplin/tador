---
name: tador-init
description: >-
  Provision or update the Tador knowledge base — the deliberate deploy step
  for the KB's config. Owns the deployable artifacts (assets/config.toml, the
  verb aliases; assets/default.md, the note template; scripts/walk.sh) and runs
  its own `scripts/setup.sh`, which idempotently installs them into the zk
  notebook at
  `${XDG_DATA_HOME:-$HOME/.local/share}/tador`. Use for a first-time install,
  or to force-refresh the notebook config after pulling new tador skill
  versions (e.g. new/changed verbs). Triggers on "set up tador",
  "initialize the wiki", "update the tador config", "redeploy the wiki verbs",
  "tadorをセットアップ / 初期化 / 設定を更新". Should NOT trigger for reading,
  writing, or maintaining notes (use tador-capture / -retrieve / -distill /
  -overview). Those operations require a prior initialization and never run
  setup themselves.
allowed-tools: Read, Bash
user-invocable: true
---

# Tador: Initialize / Update

Deploy (or redeploy) the Tador notebook config. **This skill owns Tador's
deployable payload** — each artifact is a plain file here, and each file is the
source of truth:

| File | Deployed to | What it is |
|------|-------------|------------|
| `assets/config.toml` | `.zk/config.toml` | the verb `[alias]` block — the KB mechanics |
| `assets/default.md` | `.zk/templates/default.md` | the note template (distill footprint, `sources: []`, and tags) |
| `assets/tador.bash` | `.zk/completions/tador.bash` | opt-in bash completion augmentation |
| `assets/tador.zsh` | `.zk/completions/tador.zsh` | opt-in zsh completion augmentation |
| `scripts/browse.sh` | `.zk/browse.sh` | the human-only fzf note picker and viewer launcher |
| `scripts/editor.sh` | `.zk/editor.sh` | the shared configured editor launcher for interactive verbs |
| `scripts/settings.sh` | `.zk/settings.sh` | the reader for Tador's user-owned config |
| `scripts/walk.sh` | `.zk/walk.sh` | the human-only fzf link walker |

`scripts/setup.sh` installs them — a plain file copy, so no shell quoting rule
can corrupt an artifact in transit. **tador-base** holds the complementary
half: what the verbs *mean* and when to use them.

Tador also reads user-owned settings from
`${XDG_CONFIG_HOME:-$HOME/.config}/tador/config.toml`. This file is separate
from the generated zk notebook and global configs. Setup never creates or
overwrites it. The supported settings are documented by the feature that owns
each key; currently those are `browse.viewer` and `editor.command`.

This skill is the **only setup entry point**. Invoke it for a first install or
to force a config refresh after the skills were updated. Operation skills only
check that the Tador aliases are present; they never invoke this skill or its
setup script.

## Steps

1. **Locate this skill.** Resolve the tador-init skill directory (wherever it
   is loaded from) and set `tador_init_dir` to it; `scripts/setup.sh` sits
   beside this `SKILL.md`.

2. **Run setup (idempotent).** Execute the script:
   ```sh
   bash "$tador_init_dir/scripts/setup.sh"
   ```
   It self-locates its own `assets/`, needs no other input, overwrites the
   config / template / completion files / walk.sh (an overwrite, not a diff —
   safe to re-run any number of times), and prints the notebook path. `zk init`
   runs only if the notebook does not yet exist.
   - If it writes to `~/.local/share` and hits a sandbox denial
     (`Operation not permitted`), re-run with the sandbox disabled — the write
     target is outside the workspace by design.
   - If `zk` is not on PATH, stop and tell the user to install it
     (`brew install zk`); it is the irreplaceable dependency for this family.

3. **Confirm.** Report the notebook path from setup's output and that the verbs
   are (re)deployed. Optionally list the installed verbs (`root` / `scan` /
   `find` / `show` / `links` / `tags` / `graph` / `new` / `archive` / `reindex`
   / `walk` / `browse` / `help`) so the user sees what is now available. The
   completion files are deployed but deliberately inactive until the user
   sources the bash artifact, or initializes zsh completion with `compinit` and
   then sources the zsh artifact. Setup never edits a shell startup file.

Setup does **not** create or reindex notes — it only provisions config. After it
has completed, use the capture / retrieve / distill / overview skills for note
operations.

When changing the user-settings reader or interactive open behavior, run
`bash scripts/test-settings.sh`, `bash scripts/test-editor.sh`, and
`bash scripts/test-browse.sh` from this skill directory.

When changing setup, the verb surface, completions, or bundled scripts, run
`./scripts/test-verbs.sh` from the repository root. It exercises the public
verbs in an isolated notebook. Run the focused `bash scripts/test-root.sh`
check too when changing `root`, then run the repository validation suite.

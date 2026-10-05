# llm-wiki

llm-wiki is a local, Markdown-first knowledge base for coding agents and the
people working with them. Markdown files are the source of truth; the Rust CLI
derives its search and link catalog directly from disk on every command.

This branch contains the first working slice of the independent llm-wiki
engine. It does not invoke or require `zk`, `jq`, or `fzf`. Human output and the
full-screen browser are built with [Urushi](https://github.com/choplin/urushi),
while `--json` provides the deterministic channel intended for Agent Skills.

> The bundled Agent Skills still describe the released 0.1 zk workflow. Their
> migration to this CLI is a separate change. The new CLI does not read or
> migrate legacy zk metadata.

## Build and verify

The package uses Rust 2024 and requires Rust 1.90 or newer.
The working slice currently supports macOS and Linux; note creation depends on
Unix descriptor-relative filesystem operations.

```bash
cargo build
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
```

With Nix, enter the repository development shell first:

```bash
nix develop
```

## First note

No initialization command is required. A read against a missing notebook is an
empty result, and the first write creates the notebook and Scope directories.

```bash
llm-wiki --notebook /tmp/my-wiki create \
  --title "Stable note identity" \
  --scope global \
  --tag architecture \
  --source docs/decision.md \
  --body "Titles and paths can change without changing this note's ID."
```

When `--notebook` is omitted, the path is
`${XDG_DATA_HOME:-$HOME/.local/share}/llm-wiki`.

## Working command slice

```text
llm-wiki create --title <title> [--scope <scope>] [--body <body>]
                [--tag <tag>]... [--source <source>]...
llm-wiki search <query>
llm-wiki show <uuid-or-relative-path>
llm-wiki links <uuid>
llm-wiki doctor
llm-wiki ui [query]
```

Add `--json` to any non-interactive command for structured output:

```bash
llm-wiki --notebook /tmp/my-wiki --json search identity
```

`doctor` checks malformed frontmatter, duplicate IDs, non-ID links, and broken
ID links. It prints its report and returns a failure status when errors exist.
ID-less Markdown remains searchable and previewable, but is reported as
unmanaged and cannot be used as a graph or mutation target.

`ui` opens an Urushi full-screen browser. Type to filter, use Up/Down to select
a result, and press Escape or Ctrl-C to leave. It has no fzf fallback.

## Data model

The conceptual model is independent of the file representation:

| Concept | Meaning |
|---|---|
| Notebook | One knowledge-base root |
| Note | One independently addressable finding or decision |
| Scope | The directory path containing a Note |
| Topic | A tag shared across Scopes |
| Link | A directed reference to another Note ID |
| Source | A durable evidence locator |

Managed notes use YAML frontmatter followed by a Markdown body:

```markdown
---
id: 0199b0e7-6f73-7b42-9630-66dc94f86e39
title: Stable note identity
created: 2026-10-06
updated: 2026-10-06
tags:
- architecture
sources:
- docs/decision.md
---

Links resolve by ID: [[0199b0e7-6f73-7b42-9630-66dc94f86e39|stable identity]].
```

The CLI assigns UUIDv7 IDs. An ID does not encode the title, path, or Scope and
must survive rename, move, archive, and restore operations implemented in later
slices. The canonical link syntax is `[[<uuid>|<human label>]]`.

Scopes are ordinary nested directories. `global` is reserved for knowledge
without a narrower home. Hidden path components and `_archived` are not valid
creation Scopes, managed notes at the notebook root are invalid, and Scope
components may not cross symbolic links. Future archive operations place
retired notes under `_archived/<original scope>/`; archived notes stay
addressable by ID and available for link resolution, but are excluded from
normal search. Archive is a location, not a note lifecycle field.

## Current boundaries

This slice deliberately does not include:

- migration or compatibility for existing zk notebooks;
- update, move, archive, restore, remove, or adopt operations;
- a persistent index, service, network synchronization, or embeddings;
- an embedded editor or automatic semantic consolidation/splitting;
- migration of the bundled Agent Skills from the released 0.1 workflow.

Existing personal notebook conversion will be performed once as an ad hoc
operation and will not become a shipped product capability.

## Legacy 0.1 Agent Skills

The repository still ships the released 0.1 Agent Skills while their separate
CLI migration is pending. That workflow requires `zk` 0.15.5 and `jq`; `fzf` is
optional for its legacy `walk` and `browse` aliases.

Install the Skills for your agent with the portable installer. For example:

```bash
npx skills add choplin/llm-wiki --skill '*' -a codex -g -y
```

For Claude Code, replace `codex` with `claude-code`, or install the bundled
plugin:

```text
/plugin marketplace add choplin/llm-wiki
/plugin install llm-wiki@llm-wiki
```

Then ask the agent to “Initialize llm-wiki.” The legacy initializer installs
its zk template and aliases under the XDG data directory without creating a
note. The detailed operation contracts remain in [`skills/`](skills/).

The 0.1 and Rust formats are intentionally incompatible. Do not point both
surfaces at one notebook and expect shared search or graph behavior. Existing
personal data will be converted once with an ad hoc, non-product migration.

## License

llm-wiki is MIT licensed. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
for notices covering Urushi dependencies.

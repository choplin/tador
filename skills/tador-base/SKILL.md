---
name: tador-base
description: >-
  Shared model and mechanics reference for the Tador skill family — a
  plain-Markdown knowledge base (KB) operated through the zk CLI over Bash.
  Explains the system: the notebook location and readiness check, the note
  model (slug filenames, wikilinks, a single reserved axis — Scope, a directory
  tree of concerns — with distill as the first-class process, archive as a
  location, and note kind left to free tags), the verb surface every operation
  runs through, and the gap-log habit. The deployable artifacts themselves
  (config.toml verb aliases, note template, walk.sh) and the setup script that
  installs them live in tador-init. Every KB operation belongs to an
  operation skill — tador-capture writes, -retrieve reads, -distill reworks,
  -overview synthesizes — and each of those applies this skill first to resolve
  the notebook and the model. Use this skill when another tador skill asks
  for the shared model.
---

# Tador — Shared Model

Tador is a **plain-Markdown knowledge base an AI agent operates via the
[zk](https://github.com/zk-org/zk) CLI**. The agent is the primary reader and
writer; there is no GUI in the loop. The KB is an explicit, visible,
git-versionable asset — retention is exactly what is written to files.

**This skill is the model, not an operation.** It explains how the KB works and
documents the mechanics; every actual KB operation is an operation skill's job:
**tador-capture** is the write path, **tador-retrieve** the read path,
**tador-distill** the rework path, **tador-overview** the bird's-eye
view. Each of them applies this skill first, then adds its own judgment.

The KB is a **vessel**, judged by three properties:

- **Doesn't scatter** — every note lives in its concern's scope directory and
  links to related notes.
- **Doesn't bloat** — notes are continuously distilled (consolidated, refreshed,
  split), not hoarded; retired material is archived out of reach; no
  hand-maintained index that duplicates what zk computes live.
- **Holds everything needed** — the container stays general; nothing needed is
  excluded (even disposable notes live here, and are distilled or pruned later).

**Scope boundary — reach, not surface.** tador provides the means to *reach*
the right note on demand (query + link traversal). It does **not** decide *when*
to recall or proactively *surface* notes — that is the memory layer's job.
Tador is pulled; it never pushes.

## Notebook Location & Readiness (MUST check before any read/write)

The notebook is a single zk notebook at:

```sh
wiki="${XDG_DATA_HOME:-$HOME/.local/share}/tador"
```

**This skill holds the model; tador-init holds the payload.** The deployable
artifacts — the zk `config.toml` (the verb `[alias]` block), the note template,
and the human-only `walk.sh` — are files under **tador-init**
(`assets/`, `scripts/`), and its `scripts/setup.sh` deliberately installs them
into the notebook. Operation skills **never run that setup**: initialization and
config updates are separate user-invoked acts owned by tador-init.

Before any read or write, resolve `$wiki` and verify that the Tador verb
surface has been deployed. A bare `zk init` creates `.zk/config.toml` but has no
Tador aliases, so file existence alone is not a sufficient check:

```sh
if ! command -v zk >/dev/null 2>&1; then
  printf '%s\n' \
    'zk is required. Install it first (for example: brew install zk).' >&2
  exit 127
fi

wiki="${XDG_DATA_HOME:-$HOME/.local/share}/tador"
if [ ! -d "$wiki/.zk" ] ||
  ! zk -W "$wiki" config --list aliases --quiet | grep -qx 'scan'; then
  printf '%s\n' \
    'Tador is not initialized. Invoke the tador-init skill, then retry.' >&2
  exit 1
fi
```

If this check fails, **stop the operation** and give the printed instruction to
the user. Do not invoke tador-init or its setup script on the user's behalf.
Without this check, zk 0.15.5 fails later with the opaque
`zk: error: unexpected argument scan`; a missing notebook also emits repeated
path-not-found warnings.

The verbs it installs — `root` / `scan` / `find` / `show` / `links` / `tags` /
`graph` / `new` / `archive` / `reindex` / `walk` / `browse` / `help` — are
documented in **Verb surface** below (what each does, when to reach for it);
their implementation lives in `tador-init/assets/config.toml`.

Every operation below runs through a **verb**. Call one as
`zk -W "$wiki" <verb> [args]` — the `-W "$wiki"` targets this notebook and,
unlike a no-value global flag, does not break alias resolution. The verbs bake
in `--no-input` and (for `new`) `-p`, so those flags never appear at a call site
again.

> Setting up or updating Tador is a deliberate **tador-init** act: first
> install it once, and invoke it again when a config refresh is wanted after
> pulling new skill versions.

## Note Model

The base reserves **exactly one axis**; everything else is a free layer the
operation decides. There is **no lifecycle / maturity state**: what keeps the KB
high-signal is not a status tag but **distill — the first-class process** that
continuously reworks notes (see below), leaving its footprint in frontmatter.

> **Reserved:** **Scope** (which concern a note belongs to).
> **Free:** wikilinks, and domain/topic tags. The base holds **no `kind`
> vocabulary** — a note's "kind" (decision, PRD, concept, …) is at most a free
> topical tag a caller may add, never a reserved axis.

Tools for relating notes, strongest first: **Scope** (a structured single home) >
explicit **wikilink** (directed, specific) > **domain tag** (free, loose
many-to-many association).

### The reserved axis — Scope = the tree of concerns (a directory tree)

A note lives under the **concern** it belongs to. Concerns form a single-parent
forest, and **the directory tree *is* that forest — it is the source of truth**,
not a registry or a set of root notes.

- **permanent concern** — open-ended, stands alone. Dev: a repo. Non-dev: a life
  domain (`investment`, `kakeibo`). These are the roots of the forest.
- **bounded concern** — time-boxed, eventually closes. Dev: a project or branch.
  Its parent ∈ {a permanent concern, another bounded concern, none}, and it nests
  under that parent's directory.
- **`global`** — belongs to no concern (root-less, cross-cutting knowledge).

Dev (repo / project / branch) is just **one instantiation** of this abstraction;
the base hardcodes the *abstraction*, not repo/project/branch.

**The tree carries the structure — no stored metadata:**

- Enumerating the directories **is** the live list of active concerns. There is
  **no maintained structural meta** (no root note, no registry, no index file).
- **`status` is not stored:** a directory that exists = the concern is open; a
  directory that is gone = closed.
- **`kind` (permanent vs bounded) is not stored:** *position* says it — a root
  directory is a domain, a nested directory is an endeavour. The only thing given
  up is `kind` *enforcement* (nothing gates mis-closing a permanent concern);
  closing is a deliberate external act, so convention suffices.

Resolve the current concern and drop into it (the dev path — via git):

```sh
# repo-name is stable across worktrees (from the shared git dir, not the checkout path)
common_dir=$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null) &&
  scope=$(basename "$(dirname "$common_dir")") || scope="global"
mkdir -p "$wiki/$scope"   # `zk new <dir>` does NOT create the directory itself
```

- Repo-specific notes → `<repo-name>/`. A bounded concern under a repo (e.g. a
  branch) → `<repo-name>/<bounded>/`. Cross-cutting, concern-less → `global/`.
- **Capture is dumb:** it drops a note into *the current concern*, `mkdir -p` on
  demand, with **zero classification**. "This is actually
  a broader idea" is deferred to distill — never decided at capture time.
- Non-dev / cross-cutting work has no automatic source, so the **agent proposes** a
  concern name from the session's context and **confirms it with the user** before
  dropping the note, then `mkdir -p "$wiki/<concern>"`. This stays within "capture is
  dumb": it resolves a *locator* (which concern), never a *kind*. Auto when git makes
  it free; propose-and-confirm otherwise.

### Distill — the first-class process (not a state)

Why no lifecycle: the writer is an AI, so notes are born reasonably shaped — a
raw→clean maturity ladder (fleeting→active) does not match how the KB is used.
What keeps the KB high-signal is the *process* of reworking notes, so the base
defines **distill** as its first-class citizen: a set of purpose-specific
primitives, run when judged useful (no on-save trigger).

| Primitive | Purpose |
|-----------|---------|
| `consolidate` | Merge notes whose material claims are compatible; absorb orphans; resolve duplication. Never use it to adjudicate conflicting claims. Source notes are always deleted (history lives in git). |
| `refresh` | Revisit notes `distilled` least recently; verify material claims against their sources, then update, confirm, or archive them. |
| `split` | Break an oversized note into linked, self-contained notes. Source note is always deleted. |

*When to run which, and on what* — by tag, time cohort, orphans, staleness,
size, contradiction — is an **operating judgment made at run time, not a flow**:
the strategies are just different inputs to the same primitives. The judgment
layer lives in **tador-distill**; the semantics above are the base model.

**The note frontmatter.** Every new note carries
`created` / `updated` / `distilled` / `distill_count` / `sources` / `tags`,
seeded by the template. The first four fields are the distill footprint. Its
update contract is:

- Editing a note's content → set `updated` to today.
- A distill primitive reworking the note → also set `distilled` to today and
  increment `distill_count`.
- `created` is written once at creation, never touched again.

zk cannot filter or sort on custom frontmatter fields (`--created`/`--modified`
read filesystem timestamps, not frontmatter) — they surface in `.metadata` of
`zk list -f json`, so metadata-based selection runs through `scan` + jq.

**Sources are evidence locators, not a classification axis or a quality
score.** `sources` is a YAML string list naming artifacts that can be reopened
during refresh. Capture records only durable locators already present in its
working context; it does not search for evidence merely to fill the field.

- A committed repository file is `path/to/file@<full-commit-sha>`; the pin is
  the version against which the note was last validated.
- An uncommitted repository file may use a floating repo-relative path because
  no commit truthfully represents the content read.
- A web resource uses its complete URL. A free-form description, agent name,
  session name, or session ID is not a locator. Conversation material counts
  only through its durable complete URL or a separate addressable artifact,
  recorded using that artifact's normal URL or repository-path locator.

The source states stay distinct: a missing key means legacy provenance has not
been assessed, `sources: []` explicitly means no durable locator was available,
and an unreachable locator means the source context changed and needs
investigation. An empty list is valid and does not invalidate the note. `scan`
therefore emits both `sources_present` and `sources`; consumers must not collapse
a missing key into an empty list.

For source-backed refresh, resolve every locator and verify the note's material
claims before advancing the distill footprint. For a pinned repository path,
compare both the pinned content (fidelity) and the current content (currency),
then advance the pin to the current full commit SHA only after successful
verification. If the validated current content is uncommitted, retain a
floating path instead because no commit represents it truthfully. A source-less
reread, an unreachable locator, or an unresolved contradiction may update note
content and `updated`, but must not advance `distilled` or `distill_count`.

### Archive — retirement is a location, not a tag

A note that no longer earns reach (inaccurate, replaced, or kept back from a
closed concern) is **moved to the root `_archived/` directory, preserving its
scope path**: `<scope>/note.md` → `_archived/<scope>/note.md` — the `archive`
verb does this. The old `superseded`/`retired` states collapse into this one
mechanism; a replaced note's successor is expressed by a **wikilink** in the
archived note, not by a tag.

- **Duplication versus contradiction.** Notes are duplicates when all material
  claims can be retained without deciding which note is true; consolidate them.
  Notes conflict when their claims cannot both hold for the same subject, time,
  and conditions; refresh both against the available evidence instead. If one
  is inaccurate or replaced, add a successor wikilink to the supported note and
  archive the inaccurate or replaced note. If the evidence cannot decide, keep
  both notes live, link them to each other, and record the unresolved claims in
  their bodies — never use consolidate's deletion to force a resolution.
- Archived notes **stay in the index** — slug wikilinks pointing at them keep
  resolving (links only break when a note leaves the index; `ignore` is not
  used for archive precisely because ignore cannot be opted back in).
- Reach and aggregate verbs exclude `_archived/` **by default** via the baked
  `-x '_archived'` filter; set `TADOR_INCLUDE_ARCHIVED=1` to include it.
  Root collection is load-bearing: `-x` matches a literal path prefix only (no
  globs), so one root directory is the only shape the exclusion can cover.
- **Boundary — no external completion tracking.** tador does **not** observe
  "the project/branch finished". It holds only the locator (Scope); an external
  actor that knows a concern is done drives closure (see close-concern). This
  is "reach not surface / pulled, never push": durable vs bounded is a *Scope*
  fact (which concern), never a stored status.

### close-concern (composite: when a bounded concern ends)

When a **bounded** concern closes, its directory must not be left as a dead
label. Every note in it gets a **positive keep decision** — one of:

1. **Distill up** — rework it (via the primitives) into the **parent** concern:
   the permanent concern above it, the parent bounded concern, or `global` if
   none.
2. **Archive** — keep it reachable-on-request at `_archived/<scope path>/`.

Whatever is not positively kept **disappears with the directory** — removing
the emptied directory *is* the deletion; there is no separate prune step, and
the directory being gone *is* the closed status. This is the general form of
Zettelkasten's "tidy project notes at project end; survivors become permanent."
The **semantics** live here; the drive procedure belongs to tador-distill
(see Delegation), not to the base.

### Enumerating the live structure

The structural truth is only **the directory tree + zk's computed index**:

```sh
ls -d "$wiki"/*/          # the live scope list (enumerated concerns)
zk -W "$wiki" tags        # the live keyword index (JSONL)
```

### Filenames & links (verified zk behavior — do not deviate)

- The filename is the title's slug by default: a note titled "Raft leader
  election" becomes `raft-leader-election.md`. Passing
  `--extra slug=<english-kebab-slug>` to `new` overrides the filename while the
  title stays as given (the deployed filename template is
  `{{#if extra.slug}}{{slug extra.slug}}{{else}}{{slug title}}{{/if}}`).
- **Non-ASCII titles MUST pass an explicit English slug.** Titles may be
  Japanese, but zk transliterates CJK titles into pinyin-style slugs (`構想` →
  `gou-xiang`), which makes `[[slug]]` links unreadable. When the title is not
  plain ASCII, always create with
  `zk -W "$wiki" new "$scope" --title "<タイトル>" --extra slug="<english-kebab-slug>"`.
- **zk resolves wikilinks by filename/path, never by title.** Link with the
  **slug** (= the target's filename without `.md`, which is *not* always the
  title's kebab-case): `[[raft-leader-election]]` (same scope) or the path
  `[[global/cap-theorem]]` (cross-scope). `[[Raft leader election]]` (natural
  title) is a **broken link** — never use that form.
- **No rename safety.** Renaming a note's file changes its slug and breaks
  inbound `[[slug]]` links — this is a known zk gap (log it, see below).
  Editing only the frontmatter `title` is safe: the filename (and thus the
  slug) does not change.

## Verb surface — the one command surface

Every KB read and every mechanical write/maintenance runs through a **verb** (the
`[alias]` block deployed by tador-init). The verbs are the **single source of
truth** for these mechanics — no skill inlines a raw `zk list …` / `index` again.
Read verbs emit JSON so the agent can parse them; reads stay **pull-only** —
reaching a note, never surfacing one.

- Reach / aggregate (read-only): `scan` (the workhorse), `find` (human-readable
  presenter over `scan`), `show`, `links`, `tags`, `graph`. These exclude the
  root `_archived/` directory by default; prefix a call with
  `TADOR_INCLUDE_ARCHIVED=1` to include archived notes.
- Write / maintenance: `new` (driven by tador-capture), `archive` (driven by
  tador-distill), `reindex` (after any write / move / delete).
- Notebook inspection: `root` prints the active notebook's absolute path.
- Human-only, fzf-interactive — agents never call these: `walk`, `browse`,
  `help`.

**Read [references/verbs.md](references/verbs.md) before issuing any verb call.**
It holds the exact invocations, the JSON each read verb emits, `links` taking a
path rather than a title, and the interactive verbs' keys and caveats.

The verbs carry the *mechanics*; each operation skill adds only the *judgment*
(when/why to capture, distill, consolidate, or surface a note).

## Gap Log

This whole configuration is also a test: *is zk + conventions enough, or is
there a real gap that would justify custom tooling?* Whenever zk or these
conventions are awkward (rename churn, no merge/consolidate command, overview
gaps), append to the gap log — do not silently work around it:

```sh
printf -- '- %s — <what was awkward> — <what would have helped>\n' "$(date +%F)" \
  >> "$wiki/_gaps.md"
```

`_gaps.md` and any other plumbing note (a home/index, a scratch hub) are kept out
of reach noise by the **`_`-prefixed filename convention** — the
`ignore = ["**/_*.md"]` deployed by tador-init drops every `_*.md` (at any
depth) from the index and from reach. Name any structural or plumbing file
`_<name>.md`; no marker tag is needed.

## Delegation

Other Tador skills apply this skill first (resolve `$wiki`, verify readiness,
and resolve `$scope` when needed), then do their half:

- **tador-capture** — the write path: every new note enters the KB here.
  Drops it into the current concern and links it in.
- **tador-retrieve** — reach notes on demand via the command surface above.
- **tador-distill** — run the distill primitives (consolidate / refresh /
  split), archive retired notes, drive close-concern when a bounded concern
  ends.
- **tador-overview** — synthesize a bird's-eye view from the graph/tags, and
  keep any curated hub / front-door note (an optional consumer-layer structure,
  named `_*.md` so it stays out of reach — not a reserved axis).

The dependency check above distinguishes a missing `zk` executable from an
uninitialized notebook. zk is an essential, irreplaceable capability for this
family.

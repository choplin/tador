---
title: "Tador Note Model — Scope + Distill"
date: 2026-07-21
type: decision
status: accepted
tags:
  - tador
  - knowledge-base
  - note-model
---

# Tador Note Model — Scope + Distill

Decision record for the note model the `tador` skill family embodies. The
model itself is stated operationally across the skills (`tador-base` owns it;
`-capture` / `-retrieve` / `-distill` / `-overview` apply it). This document is
the durable **why** — the reasoning that shaped it — so the rationale does not
live only in a tracker.

This revises the first version of the model, which reserved a second axis — an
internal **Lifecycle** (`fleeting` → `active` → `superseded`/`retired` tags).
Why it was dropped is recorded below.

## The model in one line

> A Tador note is fixed by **one reserved axis — Scope — and nothing
> else**; what keeps the KB high-signal is **distill, a first-class process**
> that continuously reworks notes and leaves its footprint in frontmatter.
> **Sources** preserve the evidence needed to verify that work, but remain
> metadata rather than a second axis.
> Everything else (a note's "kind", its topics) is a **free layer** the
> operation decides, not part of the reserved model.

The test for what earns a reserved axis: **it must be both settable clearly when
a note is written, and used when a note is searched for.** Only Scope passes.
Everything else fails the test and is left free: wikilinks (a relation, not an
attribute), and domain/topic tags (loose, many-to-many). The base declares "this
axis is reserved, the rest is free" and holds **no `kind` vocabulary**.

Tools for relating notes, strongest first: **Scope** (a structured single home) >
explicit **wikilink** (directed, specific) > **domain tag** (free, loose
association).

## The reserved axis — Scope: the tree of concerns

A note lives under the **concern** it belongs to. Concerns form a single-parent
forest:

- **permanent concern** — open-ended, stands alone. Dev: a repo. Non-dev: a life
  domain (`investment`, `kakeibo`). The roots of the forest.
- **bounded concern** — time-boxed, eventually closes. Dev: a project or branch.
  Its parent ∈ {a permanent concern, another bounded concern, none}.
- **`global`** — belongs to no concern (root-less, cross-cutting).

Dev (repo / project / branch) is just **one instantiation** of this abstraction;
the model hardcodes the *abstraction*, not repo/project/branch. This is not a new
invention — the same split is already latent wherever work is tracked as a
permanent "area" axis and a bounded "project" axis. The model just names it.

### The directory tree *is* the truth

Scope is represented as a **directory tree**, and that tree is the single source
of truth — there is deliberately **no stored structural metadata**:

- Enumerating the directories **is** the live list of active concerns. No root
  note, no registry, no index file to maintain.
- **`status` is not stored:** a directory that exists = the concern is open; a
  directory that is gone = closed.
- **`kind` (permanent vs bounded) is not stored:** *position* says it — a root
  directory is a domain, a nested directory is an endeavour.

The only thing given up is `kind` **enforcement** (nothing gates mis-closing a
permanent concern). Closing is a deliberate, external act, so convention suffices
— cheaper than carrying metadata that would have to be kept honest.

"No stored structural metadata" is about *structural indexes* (registry, root
note, index file) and *concern status* — a note's own frontmatter **distill
footprint** and **source locators** (below) are not structural metadata and are
allowed.

## Distill — the first-class process (why Lifecycle was dropped)

The first version reserved a Lifecycle axis: `fleeting` raw captures, promoted
by distilling into `active`, ending as `superseded`/`retired`. In practice the
writer is an **AI**, so notes are born reasonably shaped — the raw→clean
maturity ladder, the "fleeting is the only entry point," and "distill's target
is the fleeting layer" all failed to match how the KB is actually used.

The revision: **stop managing a state; center the process.** Distill is a set of
purpose-specific primitives, run when judged useful (no on-save trigger):

| Primitive | Purpose |
|---|---|
| `consolidate` | Merge notes whose material claims are compatible; absorb orphans; resolve duplication. It never adjudicates conflicting claims. Source notes are always deleted (history lives in git). |
| `refresh` | Revisit notes `distilled` least recently; verify them against their sources, then update, confirm, or archive them. |
| `split` | Break an oversized note into linked, self-contained notes. Source note is always deleted. |

*What to select* — by tag, time cohort, orphans, staleness, size, contradiction
— is an **operating judgment, not a flow**: the strategies are just different
inputs to the same primitives.

**The distill footprint.** Every note carries
`created` / `updated` / `distilled` / `distill_count` in frontmatter. The
contract: content edit → `updated` = today; a distill primitive reworking the
note → also `distilled` = today and `distill_count`+1; `created` is written
once. Verified zk behavior (0.15.5): custom frontmatter fields surface in
`.metadata` of `zk list -f json` (types preserved) but zk cannot natively
filter/sort on them, and `--created`/`--modified` read filesystem timestamps —
so footprint-based selection runs through `zk list -f json` + jq (baked into
the `scan` verb).

## Sources — evidence locators, not a classification axis

A note needs a durable way back to the material from which its claims were
written. Without that path, `refresh` can only compare the note with the
agent's current assumptions. It cannot detect details lost during the original
capture or distinguish a changed source from a mistaken summary.

Every new note therefore carries a `sources` field. A **source locator** is an
address that can be reopened during `refresh`; it is not proof that the note is
correct. Capture records locators already present in the working context. It
does not search for additional evidence, classify source types, or assess
source quality. This preserves "capture is dumb": recording a locator loses no
known information and adds no judgment.

`sources` is a YAML list of strings:

```yaml
sources:
  - src/raft/election.go@4f8c2d6f3a9b7c1e5d0a6b8c2f4e7d9a1c3b5e6f
  - https://github.com/example/project/pull/42
  - https://example.com/specification
```

Each entry names the smallest stable artifact that can be opened directly:

- A file in the note's repository uses a repository-relative path.
- A pull request, issue, specification, or other web resource uses a complete
  URL.
- Free-form descriptions such as `the code` or `the conversation` are not
  locators. A conversation counts only when it has a durable URL or has been
  recorded in another addressable artifact.
- The list does not carry a `kind`; the locator syntax already determines how
  to open it, and adding a type would introduce capture-time classification.

As custom frontmatter, `sources` has the same zk 0.15.5 limitation as the
distill footprint: zk exposes it through `.metadata` in JSON output but cannot
filter or sort on it natively. Any source-oriented query must therefore use
`zk list -f json` plus jq or a verb built on that mechanism.

### Versioned repository sources

A committed repository source is pinned to the full commit SHA that contains
the content used by the note:

```yaml
sources:
  - path/to/file@<full-commit-sha>
```

The pinned version is the fidelity baseline, while the same path at the current
revision is the currency target. `refresh` reads both: the baseline reveals
whether the note represented its evidence faithfully, and the current revision
reveals whether the relevant facts have changed.

A path without a SHA is a floating locator. It is allowed when no commit
truthfully represents the content that was read, such as an uncommitted working
tree. For external resources, an immutable or versioned URL is preferred when
one already exists, but capture does not create snapshots merely to make a URL
immutable.

The pin represents the version against which the current note was last
validated, not an immutable record of its first capture. After a successful
`refresh`, the pin advances to the current commit. Earlier pins remain
recoverable from the note's Git history.

### Empty, absent, and unreachable sources

These three states have different meanings:

| State | Meaning |
|---|---|
| `sources` absent | Legacy note whose provenance has not been assessed. |
| `sources: []` | No durable locator was available when the note was captured or last assessed. |
| Locator unreachable at the current target | The source context changed and requires investigation. |

An empty list is valid. It records that source-based verification is not
available; it does not make a design decision, observation, or other
source-less note invalid. Keeping the empty list explicit also prevents capture
from inventing a citation to satisfy the schema.

An unreachable locator is not silently removed. A deleted or moved repository
path, or an unavailable external resource, is a currency signal. The historical
version may still support the original note, but the current source context
must be resolved before the note can be called refreshed.

### Source-backed refresh

`refresh` applies the following verification contract:

1. Resolve every locator. For a pinned repository source, read both the pinned
   version and the current version; for a floating path or URL, read the current
   target.
2. Compare the note's material claims with those sources. Determine whether
   each claim remains supported, is unaffected by source changes, is
   contradicted or stale, or cannot be verified.
3. Resolve the result. Keep a supported note, update a stale note, archive a
   note that is inaccurate or replaced, and investigate a moved, deleted, or
   otherwise unavailable source.
4. Only after the material claims are resolved, advance `distilled`,
   `distill_count`, and any repository source pins. Set `updated` only when the
   note's content changes.

A note with `sources: []` cannot complete source-backed refresh through a
reread of its own body. If `refresh` discovers durable evidence, it adds the
locator and verifies the note. If no evidence can be established, it may still
edit or reorganize the note, but it does not advance the distill footprint on
the strength of that reread alone.

For a legacy note with no `sources` key, `refresh` first assesses provenance.
It adds recoverable locators, or writes `sources: []` when no durable locator
can be recovered. The latter records the assessment but does not by itself
count as successful source verification.

This decision fixes the note-model contract only. Updating the note template,
capture behavior, scan output, and refresh procedure belongs to the follow-up
implementation.

### Contradictory notes

Duplication and contradiction have different boundaries. Two notes are
duplicates when their material claims can all be retained without deciding
which note is true; differences in wording, detail, or organization do not make
them contradictory. They are contradictory when they make claims that cannot
both hold for the same subject, time, and conditions. A difference caused by an
unstated time or scope is therefore an apparent contradiction until those
qualifiers are made explicit.

`consolidate` handles only duplication. A contradictory pair enters
source-backed `refresh`: compare both notes with their sources, make missing
qualifiers explicit, and determine which claims remain supported. If one note
is inaccurate or replaced, add a successor wikilink to the supported note and
archive the inaccurate or replaced note. A claim that was true only for an
obsolete time or version is replaced when the note presents it as current; a
note whose explicit subject is that historical time or version remains a
distinct supported note.

If qualifiers reveal that the notes describe different subjects, times, or
conditions, keep them distinct. Consolidate only when they describe the same
claim set after clarification. If the evidence cannot decide the conflict, add
reciprocal wikilinks and a brief statement of the unresolved claims and missing
evidence to both note bodies, then keep both notes live. Those body edits
advance `updated`, but not `distilled` or `distill_count`, because the refresh
did not complete. Do not consolidate or archive merely to force a resolution.

No `reconcile` primitive is added. Reconciliation does not define another
content transformation alongside merge, revisit, and split. It is the
adjudication performed by source-backed `refresh`, followed by an existing
outcome: update or confirm a note, or archive a replaced one. Naming it as a
fourth primitive would duplicate that contract without adding a distinct end
state or footprint rule.

Contradictions require a semantic selection pass. Bound the cost first by
choosing a scope, topic tag, or linked neighborhood, read the full bodies in
that cohort, and compare material claims after aligning their subject, time, and
conditions. Unlike orphan, staleness, and footprint selection, `scan` can only
form the cohort; it cannot identify the contradiction. Run this pass when a
conflict is suspected, while refreshing or closing a relevant concern, or as a
deliberate periodic review of one high-value cohort. A whole-notebook
contradiction pass is not a default maintenance step because its cost grows
with the amount of text that must be read and compared.

## Archive — retirement is a location, not a tag

The old `superseded`/`retired` states collapse into one mechanism: a note that
no longer earns reach is **moved to the root `_archived/` directory, preserving
its scope path** (`<scope>/note.md` → `_archived/<scope>/note.md`). A replaced
note's successor is expressed by a **wikilink** in the archived note — the link
carries what the tag used to.

Grounded in verified zk behavior (0.15.5):

- Moving a note (while staying indexed) does **not** break `[[slug]]` links —
  links only break when a note leaves the index. So archived notes stay
  reachable *as link targets* forever.
- `-x` (exclude) matches a **literal path prefix only** (no globs) — which is
  why archive collects under a single root `_archived/`: one prefix covers
  every scope. Per-scope archive directories would defeat the exclusion.
  `zk graph` accepts the same `-x`; `zk tag list` filters nothing, so the
  `tags` verb aggregates from `zk list` instead.
- `ignore` (config) removes files from the index entirely — not opt-in-able,
  and it would break inbound links. Rejected for archive; reach verbs bake
  `-x '_archived'` as the default and `TADOR_INCLUDE_ARCHIVED=1` opts back
  in.

**Boundary — no external completion tracking.** tador does *not* observe
"the project/branch finished." It holds only the locator (Scope); an external
actor that knows a concern is done drives closure. This is "reach, not surface
/ pulled, never push": **durable-vs-bounded is a Scope fact (which concern),
never a stored status.**

### close-concern

The composite for a bounded concern's end. Every note in the closing directory
gets a **positive keep decision** — distill up into the parent concern, or
archive to `_archived/<scope path>/`. Whatever is not positively kept goes down
with the directory: removing the emptied directory *is* the deletion, and its
absence *is* the closed status. This is the general form of Zettelkasten's
"tidy project notes at project end; survivors become permanent."

## How the old five prefixes are absorbed

The model supersedes an earlier `project-notes` convention that used five content
prefixes. None becomes a reserved `kind` tag — they map onto **Scope alone**:

| Old prefix | Now |
|---|---|
| `Concept` | A note in a **permanent** concern (a repo, or `global`). No kind tag. |
| `Decision` / `Proposal` / `Handoff` | A note in whatever concern it arose in (usually **bounded**); distilled up on close. No kind tag. |
| `PRD` | A note in its project (bounded) / repo scope. `prd` is a free tag if you want to group PRDs. |

Want to slice by "all decisions" or "all PRDs"? That is a **free domain tag**,
added by an operation when useful — never a reserved axis.

## What was deliberately left out (and why)

Each of these was considered as a reserved element and rejected:

- **a Lifecycle axis** — the first version's second reserved axis, dropped in
  this revision: an AI writer's notes are born shaped, so a maturity ladder
  managed as state never matched reality. Its jobs moved to the distill process
  (quality), the frontmatter footprint (history), and archive (retirement).
- **Expiry / a due date** — not knowable when a note is written, completion is
  external, and it is orthogonal to Scope. Expiry shows up only indirectly, as a
  bounded concern being closed (→ archive).
- **`permanent` / `project` as maturity tags** — absorbed into Scope (a durable
  concern vs a bounded concern is *which directory*, not a tag). Keeping them as
  tags would duplicate the Scope fact.
- **structure / `moc` markers** — no use case as a reserved type. A curated hub is
  an *optional* consumer-layer convenience, kept as a plain `_*.md` structure file
  (see reach exclusion below), not a note type.
- **a `kind` vocabulary** (decision / proposal / handoff / prd / concept) — fails
  the "settable + searched" test as a reserved axis; available as a free topical
  tag when a caller actually wants it.
- **domain as a Scope axis** — a free tag is enough for loose association; making
  it a scope would add a capture-time decision for zero retrieval gain.
- **an on-save distill trigger** — when to distill is an operating judgment;
  wiring it to saves would turn a process into ceremony.

## Reach exclusion: two mechanisms, different guarantees

- **`_*.md` convention (plumbing — never reachable).** The gap log, curated
  hubs, a front-door note must not pollute reach at all: the notebook config
  sets `ignore = ["**/_*.md"]`, dropping every `_*.md` at any depth from the
  index and from reach. No marker tag is needed. (A bare `_*.md` glob would
  only match the notebook root — nested hubs like `global/_consensus.md` need
  `**/_*.md`. Verified on zk 0.15.5.)
- **`_archived/` (retired notes — excluded by default, reachable on request).**
  Stays in the index (links keep resolving); excluded from reach by the verbs'
  `-x '_archived'` default; opted in with `TADOR_INCLUDE_ARCHIVED=1`.

## Self-contained without any tracker

Tador must stand on its own. The structural truth is only **the directory tree
+ zk's computed index** — no external tracker is required:

```sh
ls -d "$wiki"/*/          # the live scope list (enumerated concerns)
zk -W "$wiki" tags        # the live keyword index (JSONL)
```

## How the skills embody the model

| Skill | Role under this model |
|---|---|
| `tador-base` | Owns the model, notebook setup, the reach command surface, the gap log. |
| `tador-capture` | Drops a note into the current concern — **no classification, no maturity state** (dev scope from git; a non-dev concern is proposed by the agent and confirmed with the user). |
| `tador-retrieve` | Pull-only reach: cheap scan → expand → traverse. Archived notes excluded unless opted in. |
| `tador-distill` | Runs the primitives (consolidate / refresh / split), archives retired notes, drives close-concern. |
| `tador-overview` | Synthesizes a bird's-eye view from the graph/tags; optionally persists a curated `_*.md` hub. |

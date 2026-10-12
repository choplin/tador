---
name: tador-distill
description: >-
  Distill the Tador knowledge base — run the distill primitives (consolidate
  duplicates and orphans into keepers, refresh stale notes, split oversized
  ones), archive notes that no longer earn reach, and drive close-concern when
  a bounded concern ends — so the KB stays high-signal and does not bloat.
  Use at a wrap-up, when captures have piled up, when several notes cover the
  same thing, when notes have gone stale, or when a project/branch ends.
  Triggers on "distill the wiki", "consolidate the KB", "tidy up the wiki",
  "refresh stale notes", "resolve conflicting notes", "find contradictions",
  "close out this concern". Should NOT trigger for the initial quick capture
  (use tador-capture) or for building structure/overview notes (use
  tador-overview).
allowed-tools: Read, Write, Edit, Glob, Bash
user-invocable: true
---

# Tador: Distill

Distill is the KB's **first-class process**: notes are born reasonably shaped
(the writer is an AI), so there is no maturity ladder to climb — what keeps the
KB high-signal is continuously *reworking* it. This skill owns the judgment
half: which primitive to run, on what, and when. The model (primitives'
semantics, the frontmatter footprint contract, archive, close-concern) is
defined in **tador-base** — apply it first to resolve `$wiki` and verify that
Tador is initialized. This skill never runs setup.

## Select what to distill (an operating judgment, not a flow)

Selection strategies are **inputs to the same primitives**, chosen at run time
from what the session needs — none of them is a separate workflow. `scan`
emits the distill footprint (`updated`/`distilled`/`distill_count`) and source
state (`sources_present`/`sources`) for exactly this:

```sh
zk -W "$wiki" scan --orphan                 # unlinked → consolidate candidates
zk -W "$wiki" scan --tag <topic>            # a topic's cohort
zk -W "$wiki" scan <scope>/                 # one concern's notes
zk -W "$wiki" scan | jq -s 'sort_by(.distilled // "0000")[:10][]'   # stalest first (never-distilled sort first)
zk -W "$wiki" scan | jq -c 'select(.distilled == null)'             # never distilled
```

Other selectors — size (an oversized body → `split`) and time cohorts — are
judged from the notes themselves. Pick the notes, then apply a primitive.

Contradiction selection is a semantic pass, not a `scan` filter:

1. Bound a cohort with `scan`: use one scope, one topic tag, or a linked
   neighborhood instead of the whole notebook.
2. Read every candidate's full body with `show`.
3. Compare material claims after aligning their subject, time, and conditions.
   Differences limited to wording, detail, or organization are compatible and
   may be duplication; claims that cannot both hold under the aligned
   qualifiers are contradictory.
4. Send duplicates to `consolidate` and contradictions to `refresh` for
   evidence-backed adjudication.

`scan` only bounds this work; it cannot detect semantic contradictions. Run
the pass when a conflict is suspected, while refreshing or closing the
relevant concern, or as a deliberate periodic review of one high-value cohort.
Do not make a whole-notebook contradiction pass routine maintenance: its cost
grows with the full text that must be read and compared.

## The primitives

Every completed primitive weaves `[[slug]]` links and ends with
`zk -W "$wiki" reindex`; a reworked note that links nowhere is a smell.
Consolidate and split update `updated` and `distilled` to today and increment
`distill_count`. Refresh advances `distilled`/`distill_count` only after the
source-backed verification contract below succeeds; it updates `updated` only
when content changes. A source-less reread, unreachable locator, or unresolved
contradiction is an incomplete refresh even when it produces useful edits.

### consolidate — merge what covers the same thing

1. Before a destructive transformation, assess provenance for every legacy
   input whose `sources` key is absent. Add recoverable locators, or write
   `sources: []` when none can be recovered. This assessment alone does not
   advance its distill footprint.
2. Confirm that the notes' material claims are compatible: all claims can be
   retained without deciding which note is true. If claims conflict for the
   same subject, time, and conditions, stop and use `refresh` instead.
3. Pick (or write) the keeper; make it self-contained — one idea, or one
   decision + its *why* (alternatives rejected), readable months later.
4. Fold the other notes' content in. Merge into the keeper's YAML `sources`
   list every distinct locator supporting material claims that survive from
   the source notes; preserve each pin, floating path, or URL as written. When
   no locator survives, keep an explicit `sources: []`.
5. Repoint inbound links to the keeper (`zk -W "$wiki" links "<path>"` shows
   them), then **delete the source notes — always** (history lives in git).
6. Orphans (`scan --orphan`) are consolidate candidates too: absorb them into
   the note they belong with, or link them in if they stand alone.
7. While consolidating, fix placement: a note that is really cross-cutting
   belongs in a permanent concern (repo or `global/`) — move the file.

### refresh — revisit the stalest notes

1. Select by `distilled` oldest-first (never-distilled sorts first — see above),
   or select both sides of a known contradiction.
2. Inspect `sources_present` and `sources` from `scan`, then resolve the source
   state without collapsing it:
   - For `path@<full-commit-sha>`, open the pinned repository content as the
     fidelity baseline and the same path in the current revision or working
     tree as the currency target.
   - For a floating repo-relative path or complete URL, open the current target.
   - If a locator is unreachable, keep it and investigate the move, deletion,
     or outage. Do not claim refresh completion or advance the footprint.
   - If the key is absent on a legacy note, assess provenance first. Add
     recoverable locators, or add `sources: []` when none can be recovered; the
     latter records the assessment but is not source-backed verification.
   - If `sources: []`, do not treat rereading the note as verification. Add and
     verify a durable locator only when one is actually discoverable; otherwise
     content may be edited but the distill footprint does not advance.
3. Compare every material claim with the resolved evidence. For pinned paths,
   use the pinned content to check original fidelity and current content to
   check currency. For a contradictory pair, align subject, time, and
   conditions before deciding whether the claims actually conflict.
4. Resolve supported claims by updating, tightening, linking, or confirming the
   notes. If explicit qualifiers remove an apparent contradiction, keep the
   notes distinct when they describe different subjects, times, or conditions.
   Consolidate only when they describe the same claim set after clarification.
5. When reachable sources show that a note is inaccurate or replaced, resolve
   the refresh by adding a successor `[[slug]]` wikilink to the supported note
   and marking it for archive after step 7. A claim that was true only for an
   obsolete time or version is replaced when its note presents the claim as
   current; an explicitly historical note remains a distinct supported note.
6. If the evidence cannot decide a contradiction, keep both notes live and
   add reciprocal `[[slug]]` links plus a brief statement of the unresolved
   claims and missing evidence to both bodies. Set `updated` for those content
   edits, but do not advance `distilled` or `distill_count`: the refresh did not
   complete. Report the evidence gap; do not consolidate or archive merely to
   force a resolution.
7. Only after every material claim is resolved against reachable sources, set
   `distilled` to today and increment `distill_count`. Advance each committed
   repository locator to the current full commit SHA when it represents the
   validated content; use a floating path instead when that content is
   uncommitted. Set `updated` only if the note's body content changed; advancing
   or adding source locators alone does not change `updated`. If step 5 marked
   the note for retirement, archive it now; source-backed archive is a completed
   refresh outcome, not an incomplete refresh.

### split — break up an oversized note

1. Before deleting a legacy input whose `sources` key is absent, assess its
   provenance. Add recoverable locators, or write `sources: []` when none can
   be recovered; this assessment alone does not advance its distill footprint.
2. Cut the note into self-contained pieces, one idea each, in the same scope.
3. Give every output note an explicit YAML `sources` string list. Use
   `sources: []` when no locator supports that piece; a newly split note must
   never inherit the legacy absent state.
4. Copy each source locator to every output note whose material claims it
   supports. Preserve its pin, floating path, or URL as written; a locator may
   appear in more than one output when it supports both.
5. Link the pieces to each other (`[[slug]]`) and repoint inbound links to the
   right piece.
6. **Delete the source note — always** (history lives in git).

## Archive (retire from reach)

A note that no longer earns reach — inaccurate, replaced by a successor, or a
close-concern keeper that is only worth keeping on request — is **moved, not
tagged or deleted**:

```sh
zk -W "$wiki" archive "<scope>/<slug>.md"    # → _archived/<scope>/<slug>.md, reindexed
```

Before archiving a *replaced* note, add a `[[slug]]` wikilink to its successor
in the note body — the link, not a tag, is what records the succession.
Archived notes stay in the index (inbound slug links keep resolving) and are
excluded from reach by default; `TADOR_INCLUDE_ARCHIVED=1` opts back in.

## close-concern (when a bounded concern ends)

Drive the composite defined in tador-base. For **every** note in the closing
concern's directory, make a **positive keep decision**:

1. **Distill up** — worth keeping live: rework it (consolidate/refresh as
   fits) into the **parent** concern (the permanent concern above, the parent
   bounded concern, or `global/` if none) and move the file there.
2. **Archive** — worth keeping only on request:
   `zk -W "$wiki" archive "<scope>/<slug>.md"` (the scope path is preserved
   under `_archived/`).

Anything not positively kept goes down with the directory: once keepers are
moved out, **remove the directory** — that removal is the deletion, and the
directory being gone is the closed status. Then fix inbound `[[dir/slug]]`
links that pointed into the closed directory (distilled-up notes have a new
home) and `zk -W "$wiki" reindex`.

**Known gap:** zk has no merge/consolidate command and no rename-safe link
refactoring — repointing links is manual, agent-judged editing. Every time it
is painful, append a line to `_gaps.md` (see tador-base). That log is the
evidence for whether custom tooling is ever justified.

## Success Criteria

- [ ] Consolidated/split notes and completed source-backed refreshes are
      self-contained, linked into the graph, and carry the completed operation's
      footprint (`distilled` today, `distill_count` incremented; `updated` only
      if body content changed). An incomplete refresh advances only `updated`,
      and only when it edits body content.
- [ ] consolidate/split source notes were deleted, with inbound links repointed
      to the keeper/pieces first.
- [ ] consolidate/split preserved every locator supporting retained material
      claims and resolved legacy absence before deleting an input: locators were
      merged without duplicates into a keeper, or copied to each relevant split
      output without changing their representation; every new split output has
      an explicit list, including `sources: []` when no locator supports it.
- [ ] Retired notes were archived by moving (successor wikilink added when
      replaced), never tagged or silently deleted.
- [ ] When a bounded concern was closed, every note got a positive keep
      decision (distill-up / archive), the directory was removed, and inbound
      links were repointed.
- [ ] Selection was an in-session judgment (orphans / staleness / cohort /
      size / bounded contradiction pass), not a separate maintained workflow.
- [ ] Contradictory notes went through evidence-backed refresh; unresolved pairs
      remained live with reciprocal links and the evidence gap recorded, and an
      inaccurate/replaced note was archived only after a successor wikilink was
      added.
- [ ] Refresh preserved absent, empty, and unreachable source states; it
      advanced the footprint and repository pins only after reachable sources
      resolved every material claim, including an inaccurate/replaced note that
      was then archived as a completed refresh outcome.
- [ ] Consolidation/rename friction was logged to `_gaps.md`.

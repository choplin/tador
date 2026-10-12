# Verb surface — the one command surface

Every KB read and every mechanical write/maintenance runs through a **verb** (the
`[alias]` block deployed by tador-init). The verbs are the **single source of
truth** for these mechanics — no skill inlines a raw `zk list …` / `index` again.
Call one as `zk -W "$wiki" <verb> [args]`; read verbs emit JSON so the agent can
parse them (`find` is the human-readable presenter over `scan`). Reads stay
**pull-only** — reaching a note, never surfacing one. Reach and aggregate verbs
(`scan`/`find`/`show`/`links`/`tags`/`graph`) exclude the root `_archived/`
directory by default; prefix a call with `TADOR_INCLUDE_ARCHIVED=1` to
include archived notes.

The verb implementations live in `tador-init/assets/config.toml`.

```sh
# Inspect the selected notebook (machine-readable, one absolute path per line):
zk -W "$wiki" root

# Reach a note (read-only). `scan` is the workhorse; extra args forward to zk list:
zk -W "$wiki" scan -m "<query>"                # compact JSON {title,tags,path,snippet,updated,distilled,distill_count,sources_present,sources}
zk -W "$wiki" scan --tag <tag>                 # enter by topic tag
zk -W "$wiki" scan <scope>/ -m "<query>"       # narrow to one concern's directory
zk -W "$wiki" scan --orphan                    # unlinked notes (--tagless for no-tag)
zk -W "$wiki" show "<query>"                    # full body of the matches
zk -W "$wiki" links "<path>"                    # inbound then outbound links, JSON (arg is a PATH)
zk -W "$wiki" links "<path>" --recursive --max-distance 2   # traverse the graph
zk -W "$wiki" tags                              # the live keyword index (JSONL {name,count})
zk -W "$wiki" graph                             # whole-notebook link graph (JSON)
TADOR_INCLUDE_ARCHIVED=1 zk -W "$wiki" scan -m "<query>"   # opt in to archived notes (any verb)

# Write / maintenance — the mechanics behind the write-side operation skills
# (tador-capture drives `new`; tador-distill drives `archive`; every
# write ends with `reindex`). The prescribed flags (-i -p, >/dev/null) are baked in:
printf '%s' "<body>" | zk -W "$wiki" new "<scope>" --title "<Title>"   # create; prints path
printf '%s' "<body>" | zk -W "$wiki" new "<scope>" --title "<日本語タイトル>" --extra slug="<english-kebab-slug>"   # non-ASCII title: explicit English slug (required)
zk -W "$wiki" archive "<scope>/<slug>.md" …     # retire: move to _archived/<scope>/, reindex
zk -W "$wiki" reindex                           # after any write / move / delete

# Human-only. Interactive fzf verbs — agents never use these (they read via
# `scan`/`links`); fzf is REQUIRED (no fzf → they error out, they do not degrade):
zk -W "$wiki" walk "<query>"                    # start from a note, walk links in fzf
zk -W "$wiki" browse                            # fzf-pick a note of the current concern (git-resolved from the caller's dir)
zk -W "$wiki" browse <scope>/                   # fzf-pick over an explicit scope (args forward to scan)

# Human discovery:
zk -W "$wiki" help                              # human verb reference + complete alias-list pointer
```

- `links` takes a **path**, not a title. Resolve a title to a path with
  `zk -W "$wiki" scan -m "<title>"` and read `.path` from its JSON.
- `walk` and `browse` are the only interactive verbs and the sole verbs that
  need a dependency beyond zk (fzf).
- `walk` is a thin wrapper over the bundled
  `tador-init/scripts/walk.sh`, installed into the notebook at `.zk/walk.sh` by
  tador-init. Keys:
  enter moves to the highlighted note keeping the current direction, ctrl-d flips
  the direction — advancing along this note's outbound links (labelled "in", →in)
  vs its backlinks (labelled "out", ←out), shown in the prompt — ctrl-o opens
  the configured editor, esc quits; each list row appends the link-context
  snippet (the paragraph where the link occurs, dimmed) after the title, and
  the preview pane shows the highlighted target's body.
  Agents keep using `links` — walk is for a human browsing the KB by hand.
- `browse` is the human note picker: rows show title + `#tags` (+ dimmed
  snippet), so fzf's query narrows by title and tag alike (type `#raft` to bite
  on the tag). Enter opens the selected note in the configured viewer, ctrl-e
  opens it in the configured editor and exits the picker when the editor closes,
  the preview pane shows the body, and esc quits.
  The viewer is resolved from `TADOR_VIEWER`, then `browse.viewer` in
  `${XDG_CONFIG_HOME:-$HOME/.config}/tador/config.toml`, then `PAGER`, with
  `less` as the final default. Viewer strings may contain a whitespace-separated
  command and arguments, for example `viewer = "less -R"`. With no
  args it scopes to the **current concern**, falling back to the whole notebook
  when there is no repo or no matching scope directory; any args replace that
  default and forward to `scan`, so `browse global/` or
  `browse <scope>/ --tag raft` compose as usual. Agents keep using `scan` —
  browse is fzf-interactive.
  Both interactive verbs resolve their editor from `TADOR_EDITOR`, then
  `editor.command` in the same tador config, then `EDITOR`, with `vi` as the
  final default. Editor strings use the same whitespace-separated command and
  argument convention; the note path is appended as one final argument.
  **Caveat worth knowing when writing any alias:** zk chdir's into the notebook
  before executing an alias, so inside one `$PWD` is the notebook, not the
  caller's directory — `browse` resolves the concern by running git against
  `$OLDPWD` (which zk's own `cd` sets to the caller's dir; it is not inherited
  from the caller's shell). Verified on zk 0.15.5.
- The verbs carry the *mechanics*; each operation skill adds only the *judgment*
  (when/why to capture, distill, consolidate, or surface a note).

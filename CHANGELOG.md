# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- A Rust `tador` CLI with UUIDv7-managed Markdown notes, direct search,
  note display, ID-based link traversal, notebook diagnostics, stable JSON
  output, and an Urushi full-screen browser.
- No-init notebook creation and fresh per-command catalog scans that reflect
  direct external Markdown edits.

### Changed

- The product, CLI, crate, Agent Skills, environment variables, and XDG paths
  are now named Tador. The rename intentionally provides no compatibility or
  product migration layer for the former name.
- The next-generation command surface and human UI no longer depend on `zk`,
  `jq`, or `fzf`; existing Agent Skills remain on the 0.1 workflow until their
  separate migration slice.

## [0.1.0] - 2026-08-06

### Added

- Portable Agent Skills for initializing, capturing, retrieving, distilling,
  and summarizing a local Markdown knowledge base.
- A shared `zk` command surface for agent and human access, including search,
  graph traversal, interactive browsing, and notebook-root discovery.
- Source-aware note provenance that distinguishes legacy notes, notes without
  durable locators, and source-backed notes.
- User-owned XDG configuration for viewer and editor commands, plus optional
  bash and zsh completion files.
- Claude Code plugin and Codex metadata backed by the same portable skill
  definitions.
- Deterministic skill validation and verb regression tests for macOS and Linux.

[Unreleased]: https://github.com/choplin/tador/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/choplin/tador/releases/tag/v0.1.0

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use thiserror::Error;
use uuid::Uuid;

use crate::markdown::{self, ParsedMarkdown};
use crate::model::{Diagnostic, DiagnosticSeverity, Note, UnmanagedNote};

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("could not read notebook: {0}")]
    Io(#[from] io::Error),
}

#[derive(Debug, Clone, Default)]
pub struct Catalog {
    notes: Vec<Note>,
    unmanaged: Vec<UnmanagedNote>,
    diagnostics: Vec<Diagnostic>,
    ids: HashMap<Uuid, Vec<usize>>,
    duplicate_ids: HashSet<Uuid>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum IdLookup<'a> {
    Missing,
    Unique(&'a Note),
    Duplicate,
}

impl Catalog {
    /// Scans a notebook and derives its current in-memory catalog.
    ///
    /// # Errors
    ///
    /// Returns an error when the notebook tree cannot be enumerated. Individual
    /// unreadable or invalid notes are retained as diagnostics instead.
    pub fn load(root: &Path) -> Result<Self, CatalogError> {
        if !root.exists() {
            return Ok(Self::default());
        }
        let mut paths = Vec::new();
        collect_markdown(root, root, &mut paths)?;
        paths.sort();

        let mut catalog = Self::default();
        for absolute in paths {
            let relative = absolute
                .strip_prefix(root)
                .unwrap_or(&absolute)
                .to_path_buf();
            let content = match fs::read_to_string(&absolute) {
                Ok(content) => content,
                Err(error) => {
                    catalog.diagnostics.push(Diagnostic::error(
                        "unreadable-note",
                        format!("could not read note: {error}"),
                        Some(relative),
                        None,
                    ));
                    continue;
                }
            };
            match markdown::parse(relative.clone(), &content) {
                Ok(ParsedMarkdown::Managed(note)) => catalog.notes.push(note),
                Ok(ParsedMarkdown::Unmanaged(note)) => {
                    catalog.diagnostics.push(Diagnostic::info(
                        "unmanaged-note",
                        "Markdown file has no llm-wiki ID; it is read-only until adopted",
                        Some(relative),
                    ));
                    catalog.unmanaged.push(note);
                }
                Err(error) => catalog.diagnostics.push(Diagnostic::error(
                    "invalid-note",
                    error.to_string(),
                    Some(relative),
                    None,
                )),
            }
        }

        catalog.index_and_diagnose();
        Ok(catalog)
    }

    #[must_use]
    pub fn notes(&self) -> &[Note] {
        &self.notes
    }

    #[must_use]
    pub fn unmanaged(&self) -> &[UnmanagedNote] {
        &self.unmanaged
    }

    pub(crate) fn searchable_notes(&self) -> impl Iterator<Item = &Note> {
        self.notes
            .iter()
            .filter(|note| !note.path.starts_with("_archived"))
    }

    pub(crate) fn searchable_unmanaged(&self) -> impl Iterator<Item = &UnmanagedNote> {
        self.unmanaged
            .iter()
            .filter(|note| !note.path.starts_with("_archived"))
    }

    #[must_use]
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
    }

    #[must_use]
    pub(crate) fn lookup_id(&self, id: Uuid) -> IdLookup<'_> {
        if self.duplicate_ids.contains(&id) {
            return IdLookup::Duplicate;
        }
        self.ids.get(&id).map_or(IdLookup::Missing, |indices| {
            debug_assert_eq!(indices.len(), 1);
            IdLookup::Unique(&self.notes[indices[0]])
        })
    }

    #[must_use]
    pub fn note_by_path(&self, path: &Path) -> Option<&Note> {
        self.notes.iter().find(|note| note.path == path)
    }

    fn index_and_diagnose(&mut self) {
        let mut occurrences: HashMap<Uuid, Vec<PathBuf>> = HashMap::new();
        for note in &self.notes {
            occurrences
                .entry(note.metadata.id)
                .or_default()
                .push(note.path.clone());
        }
        self.duplicate_ids = occurrences
            .iter()
            .filter_map(|(id, paths)| (paths.len() > 1).then_some(*id))
            .collect::<HashSet<_>>();
        for id in &self.duplicate_ids {
            let paths = occurrences[id]
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ");
            self.diagnostics.push(Diagnostic::error(
                "duplicate-id",
                format!("note ID {id} appears in: {paths}"),
                None,
                Some(*id),
            ));
        }
        self.notes
            .retain(|note| !self.duplicate_ids.contains(&note.metadata.id));
        for (index, note) in self.notes.iter().enumerate() {
            self.ids.entry(note.metadata.id).or_default().push(index);
        }
        for note in &self.notes {
            for invalid in &note.invalid_links {
                self.diagnostics.push(Diagnostic::error(
                    "invalid-link",
                    format!("link target `{}` is not a UUID", invalid.target),
                    Some(note.path.clone()),
                    Some(note.metadata.id),
                ));
            }
            for link in &note.links {
                if !self.ids.contains_key(&link.id) {
                    self.diagnostics.push(Diagnostic::error(
                        "broken-link",
                        format!("link target {} does not exist", link.id),
                        Some(note.path.clone()),
                        Some(note.metadata.id),
                    ));
                }
            }
        }
        self.diagnostics.sort_by(|left, right| {
            left.path
                .cmp(&right.path)
                .then_with(|| left.code.cmp(&right.code))
                .then_with(|| left.message.cmp(&right.message))
        });
    }
}

fn collect_markdown(root: &Path, directory: &Path, paths: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            let name = entry.file_name();
            if name.to_string_lossy().starts_with('.') && path != root {
                continue;
            }
            collect_markdown(root, &path, paths)?;
        } else if file_type.is_file() && path.extension().is_some_and(|extension| extension == "md")
        {
            paths.push(path);
        }
    }
    Ok(())
}

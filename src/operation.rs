use serde::Serialize;
use thiserror::Error;
use uuid::Uuid;

use crate::catalog::CatalogError;
use crate::model::{Diagnostic, Note, SearchHit};
use crate::notebook::NotebookError;
use crate::query::SearchIndex;
use crate::query::{LinkReport, QueryError};
use crate::{Catalog, Notebook, query};

#[derive(Debug, Error)]
pub enum OperationError {
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    #[error(transparent)]
    Notebook(#[from] NotebookError),
    #[error(transparent)]
    Query(#[from] QueryError),
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DoctorReport {
    pub ok: bool,
    pub managed_notes: usize,
    pub unmanaged_notes: usize,
    pub diagnostics: Vec<Diagnostic>,
}

/// One immutable view of a freshly loaded notebook.
///
/// Interactive consumers retain this session to repeat pure reads without
/// rescanning on every keypress. A new session observes subsequent disk edits.
#[derive(Debug, Clone)]
pub struct ReadSession {
    catalog: Catalog,
    search_index: SearchIndex,
}

impl ReadSession {
    /// Loads a new read session from the notebook's current Markdown files.
    ///
    /// # Errors
    ///
    /// Returns an error when the notebook tree cannot be read.
    pub fn open(notebook: &Notebook) -> Result<Self, OperationError> {
        let catalog = Catalog::load(notebook.root())?;
        let search_index = SearchIndex::new(&catalog);
        Ok(Self {
            catalog,
            search_index,
        })
    }

    #[must_use]
    pub fn search(&self, text: &str) -> Vec<SearchHit> {
        self.search_index.search(&self.catalog, text)
    }

    /// Resolves one managed note within this catalog snapshot.
    ///
    /// # Errors
    ///
    /// Returns an error when the target is absent or its ID is invalid.
    pub fn show(&self, target: &str) -> Result<&Note, OperationError> {
        query::show(&self.catalog, target).map_err(Into::into)
    }

    /// Resolves links within this catalog snapshot.
    ///
    /// # Errors
    ///
    /// Returns an error when the requested ID is absent or invalid.
    pub fn links(&self, id: Uuid) -> Result<LinkReport, OperationError> {
        query::links(&self.catalog, id).map_err(Into::into)
    }

    #[must_use]
    pub fn doctor(&self) -> DoctorReport {
        DoctorReport {
            ok: !self.catalog.has_errors(),
            managed_notes: self.catalog.notes().len(),
            unmanaged_notes: self.catalog.unmanaged().len(),
            diagnostics: self.catalog.diagnostics().to_vec(),
        }
    }
}

/// Creates one managed note.
///
/// # Errors
///
/// Returns an error when note validation, serialization, or filesystem I/O fails.
pub fn create(
    notebook: &Notebook,
    title: &str,
    scope: &str,
    body: &str,
    tags: Vec<String>,
    sources: Vec<String>,
) -> Result<Note, OperationError> {
    notebook
        .create(title, scope, body, tags, sources)
        .map_err(Into::into)
}

/// Loads the current notebook catalog from Markdown.
///
/// # Errors
///
/// Returns an error when the notebook tree cannot be read.
pub fn catalog(notebook: &Notebook) -> Result<Catalog, OperationError> {
    Catalog::load(notebook.root()).map_err(Into::into)
}

/// Searches the current on-disk notebook contents.
///
/// # Errors
///
/// Returns an error when the notebook tree cannot be read.
pub fn search(notebook: &Notebook, text: &str) -> Result<Vec<SearchHit>, OperationError> {
    Ok(ReadSession::open(notebook)?.search(text))
}

/// Resolves and returns one managed note by ID or relative path.
///
/// # Errors
///
/// Returns an error when the notebook cannot be read, the target is absent, or
/// an ID is duplicated.
pub fn show(notebook: &Notebook, target: &str) -> Result<Note, OperationError> {
    Ok(ReadSession::open(notebook)?.show(target)?.clone())
}

/// Resolves outbound and inbound links for one managed note.
///
/// # Errors
///
/// Returns an error when the notebook cannot be read or the target ID is absent
/// or duplicated.
pub fn links(notebook: &Notebook, id: Uuid) -> Result<LinkReport, OperationError> {
    ReadSession::open(notebook)?.links(id)
}

/// Diagnoses the complete current notebook without modifying it.
///
/// # Errors
///
/// Returns an error when the notebook tree itself cannot be enumerated.
pub fn doctor(notebook: &Notebook) -> Result<DoctorReport, OperationError> {
    Ok(ReadSession::open(notebook)?.doctor())
}

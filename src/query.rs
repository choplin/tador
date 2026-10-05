use std::path::Path;

use serde::Serialize;
use thiserror::Error;
use uuid::Uuid;

use crate::Catalog;
use crate::catalog::IdLookup;
use crate::model::{Link, Note, NoteSummary, SearchHit};

#[derive(Debug, Error)]
pub enum QueryError {
    #[error("note `{0}` was not found")]
    NotFound(String),
    #[error("note ID `{0}` is duplicated; run doctor for details")]
    DuplicateId(Uuid),
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ResolvedLink {
    pub id: Uuid,
    pub label: String,
    pub title: Option<String>,
    pub path: Option<std::path::PathBuf>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LinkReport {
    pub note: NoteSummary,
    pub outbound: Vec<ResolvedLink>,
    pub backlinks: Vec<NoteSummary>,
}

#[derive(Debug, Clone)]
pub(crate) struct SearchIndex {
    managed: Vec<SearchDocument>,
    unmanaged: Vec<SearchDocument>,
}

#[derive(Debug, Clone)]
struct SearchDocument {
    title: String,
    tags: String,
    body: String,
}

impl SearchIndex {
    pub(crate) fn new(catalog: &Catalog) -> Self {
        Self {
            managed: catalog
                .searchable_notes()
                .map(SearchDocument::managed)
                .collect(),
            unmanaged: catalog
                .searchable_unmanaged()
                .map(SearchDocument::unmanaged)
                .collect(),
        }
    }

    pub(crate) fn search(&self, catalog: &Catalog, query: &str) -> Vec<SearchHit> {
        search_indexed(catalog, self, query)
    }
}

impl SearchDocument {
    fn managed(note: &Note) -> Self {
        Self::new(&note.metadata.title, &note.metadata.tags, &note.body)
    }

    fn unmanaged(note: &crate::model::UnmanagedNote) -> Self {
        Self::new(&note.title, &note.tags, &note.body)
    }

    fn new(title: &str, tags: &[String], body: &str) -> Self {
        Self {
            title: title.to_lowercase(),
            tags: tags.join(" ").to_lowercase(),
            body: body.to_lowercase(),
        }
    }
}

#[must_use]
pub fn search(catalog: &Catalog, query: &str) -> Vec<SearchHit> {
    SearchIndex::new(catalog).search(catalog, query)
}

fn search_indexed(catalog: &Catalog, index: &SearchIndex, query: &str) -> Vec<SearchHit> {
    let terms = query
        .split_whitespace()
        .map(str::to_lowercase)
        .collect::<Vec<_>>();
    let mut hits = Vec::new();
    for (note, document) in catalog.searchable_notes().zip(&index.managed) {
        if terms.iter().all(|term| document.matches(term)) {
            let score = score(&terms, &document.title, &document.tags, &document.body);
            hits.push(SearchHit {
                id: Some(note.metadata.id),
                title: note.metadata.title.clone(),
                path: note.path.clone(),
                scope: note.scope.clone(),
                snippet: snippet(&note.body, &terms),
                managed: true,
                score,
            });
        }
    }
    for (note, document) in catalog.searchable_unmanaged().zip(&index.unmanaged) {
        if terms.iter().all(|term| document.matches(term)) {
            hits.push(SearchHit {
                id: None,
                title: note.title.clone(),
                path: note.path.clone(),
                scope: note.scope.clone(),
                snippet: snippet(&note.body, &terms),
                managed: false,
                score: score(&terms, &document.title, &document.tags, &document.body),
            });
        }
    }
    hits.sort_by(|left, right| {
        right
            .score
            .cmp(&left.score)
            .then_with(|| left.path.cmp(&right.path))
    });
    hits
}

impl SearchDocument {
    fn matches(&self, term: &str) -> bool {
        self.title.contains(term) || self.tags.contains(term) || self.body.contains(term)
    }
}

/// Resolves a managed note by UUID or notebook-relative path.
///
/// # Errors
///
/// Returns an error when the target is absent or a requested ID is duplicated.
pub fn show<'a>(catalog: &'a Catalog, target: &str) -> Result<&'a Note, QueryError> {
    if let Ok(id) = Uuid::parse_str(target) {
        return match catalog.lookup_id(id) {
            IdLookup::Unique(note) => Ok(note),
            IdLookup::Missing => Err(QueryError::NotFound(target.to_owned())),
            IdLookup::Duplicate => Err(QueryError::DuplicateId(id)),
        };
    }
    catalog
        .note_by_path(Path::new(target))
        .ok_or_else(|| QueryError::NotFound(target.to_owned()))
}

/// Builds the outbound and backlink report for one note.
///
/// # Errors
///
/// Returns an error when the requested ID is absent or duplicated.
pub fn links(catalog: &Catalog, id: Uuid) -> Result<LinkReport, QueryError> {
    let note = show(catalog, &id.to_string())?;
    let outbound = note
        .links
        .iter()
        .map(|link| resolve_link(catalog, link))
        .collect();
    let mut backlinks = catalog
        .notes()
        .iter()
        .filter(|candidate| candidate.links.iter().any(|link| link.id == id))
        .map(Note::summary)
        .collect::<Vec<_>>();
    backlinks.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(LinkReport {
        note: note.summary(),
        outbound,
        backlinks,
    })
}

fn resolve_link(catalog: &Catalog, link: &Link) -> ResolvedLink {
    let target = match catalog.lookup_id(link.id) {
        IdLookup::Unique(note) => Some(note),
        IdLookup::Missing | IdLookup::Duplicate => None,
    };
    ResolvedLink {
        id: link.id,
        label: link.label.clone(),
        title: target.map(|note| note.metadata.title.clone()),
        path: target.map(|note| note.path.clone()),
    }
}

fn score(terms: &[String], title: &str, tags: &str, body: &str) -> u32 {
    terms.iter().fold(0, |total, term| {
        total
            + if title.contains(term) {
                3
            } else if tags.contains(term) {
                2
            } else {
                u32::from(body.contains(term))
            }
    })
}

fn snippet(body: &str, terms: &[String]) -> String {
    const LIMIT: usize = 160;
    let line = body
        .lines()
        .find(|line| {
            let lower = line.to_lowercase();
            terms.iter().any(|term| lower.contains(term))
        })
        .or_else(|| body.lines().find(|line| !line.trim().is_empty()))
        .unwrap_or_default()
        .trim();
    if line.chars().count() <= LIMIT {
        line.to_owned()
    } else {
        format!("{}…", line.chars().take(LIMIT - 1).collect::<String>())
    }
}

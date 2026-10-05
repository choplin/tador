use std::path::PathBuf;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NoteMetadata {
    pub id: Uuid,
    pub title: String,
    pub created: NaiveDate,
    pub updated: NaiveDate,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified: Option<NaiveDate>,
    pub tags: Vec<String>,
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Link {
    pub id: Uuid,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct InvalidLink {
    pub target: String,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Note {
    #[serde(flatten)]
    pub metadata: NoteMetadata,
    pub path: PathBuf,
    pub scope: String,
    pub body: String,
    pub links: Vec<Link>,
    #[serde(skip)]
    pub invalid_links: Vec<InvalidLink>,
}

impl Note {
    #[must_use]
    pub fn summary(&self) -> NoteSummary {
        NoteSummary {
            id: self.metadata.id,
            title: self.metadata.title.clone(),
            path: self.path.clone(),
            scope: self.scope.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct NoteSummary {
    pub id: Uuid,
    pub title: String,
    pub path: PathBuf,
    pub scope: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct UnmanagedNote {
    pub title: String,
    pub tags: Vec<String>,
    pub path: PathBuf,
    pub scope: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SearchHit {
    pub id: Option<Uuid>,
    pub title: String,
    pub path: PathBuf,
    pub scope: String,
    pub snippet: String,
    pub managed: bool,
    #[serde(skip)]
    pub(crate) score: u32,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DiagnosticSeverity {
    Error,
    Info,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: DiagnosticSeverity,
    pub code: String,
    pub message: String,
    pub path: Option<PathBuf>,
    pub note_id: Option<Uuid>,
}

impl Diagnostic {
    pub fn error(
        code: impl Into<String>,
        message: impl Into<String>,
        path: Option<PathBuf>,
        note_id: Option<Uuid>,
    ) -> Self {
        Self {
            severity: DiagnosticSeverity::Error,
            code: code.into(),
            message: message.into(),
            path,
            note_id,
        }
    }

    pub fn info(
        code: impl Into<String>,
        message: impl Into<String>,
        path: Option<PathBuf>,
    ) -> Self {
        Self {
            severity: DiagnosticSeverity::Info,
            code: code.into(),
            message: message.into(),
            path,
            note_id: None,
        }
    }
}

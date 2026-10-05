use std::path::{Path, PathBuf};

use serde_yaml::{Error as YamlError, Value};
use thiserror::Error;
use uuid::Variant;

use crate::model::{InvalidLink, Link, Note, NoteMetadata, UnmanagedNote};

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("frontmatter is not terminated by a closing --- line")]
    UnterminatedFrontmatter,
    #[error("invalid frontmatter: {0}")]
    InvalidFrontmatter(#[from] YamlError),
    #[error("managed note ID `{0}` is not UUIDv7")]
    NonV7Id(uuid::Uuid),
    #[error("managed notes must be stored inside an explicit Scope directory")]
    MissingScope,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedMarkdown {
    Managed(Note),
    Unmanaged(UnmanagedNote),
}

/// Parses a notebook-relative Markdown file as managed or unmanaged content.
///
/// # Errors
///
/// Returns an error when a present frontmatter block is unterminated or cannot
/// be decoded as the managed-note schema.
pub fn parse(path: PathBuf, content: &str) -> Result<ParsedMarkdown, ParseError> {
    let normalized = content.replace("\r\n", "\n");
    let scope = scope_for(&path);
    let Some(after_opening) = normalized.strip_prefix("---\n") else {
        return Ok(ParsedMarkdown::Unmanaged(UnmanagedNote {
            title: infer_title(&path, &normalized),
            tags: Vec::new(),
            path,
            scope,
            body: normalized,
        }));
    };
    let (frontmatter, after_frontmatter) = if let Some(closing) = after_opening.find("\n---\n") {
        (&after_opening[..closing], &after_opening[closing + 5..])
    } else if let Some(frontmatter) = after_opening.strip_suffix("\n---") {
        (frontmatter, "")
    } else {
        return Err(ParseError::UnterminatedFrontmatter);
    };
    let body = after_frontmatter
        .strip_prefix('\n')
        .unwrap_or(after_frontmatter)
        .trim_end()
        .to_owned();
    let value: Value = serde_yaml::from_str(frontmatter)?;
    let has_id = value
        .as_mapping()
        .is_some_and(|mapping| mapping.contains_key(Value::String("id".to_owned())));
    if !has_id {
        let tags = value
            .as_mapping()
            .and_then(|mapping| mapping.get(Value::String("tags".to_owned())))
            .and_then(Value::as_sequence)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        let title = value
            .as_mapping()
            .and_then(|mapping| mapping.get(Value::String("title".to_owned())))
            .and_then(Value::as_str)
            .filter(|title| !title.trim().is_empty())
            .map_or_else(|| infer_title(&path, &body), str::to_owned);
        return Ok(ParsedMarkdown::Unmanaged(UnmanagedNote {
            title,
            tags,
            path,
            scope,
            body,
        }));
    }
    let managed_scope = managed_scope_for(&path).ok_or(ParseError::MissingScope)?;
    let metadata: NoteMetadata = serde_yaml::from_value(value)?;
    if metadata.id.get_version_num() != 7 || metadata.id.get_variant() != Variant::RFC4122 {
        return Err(ParseError::NonV7Id(metadata.id));
    }
    let (links, invalid_links) = extract_links(&body);
    Ok(ParsedMarkdown::Managed(Note {
        metadata,
        path,
        scope: managed_scope,
        body,
        links,
        invalid_links,
    }))
}

/// Renders managed metadata and a Markdown body in the canonical file format.
///
/// # Errors
///
/// Returns an error when the metadata cannot be serialized as YAML.
pub fn render(metadata: &NoteMetadata, body: &str) -> Result<String, YamlError> {
    let yaml = serde_yaml::to_string(metadata)?;
    Ok(format!("---\n{yaml}---\n\n{}\n", body.trim_end()))
}

#[must_use]
pub fn scope_for(path: &Path) -> String {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .map_or_else(
            || "global".to_owned(),
            |parent| parent.to_string_lossy().into_owned(),
        )
}

fn managed_scope_for(path: &Path) -> Option<String> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())?;
    let scope = parent.strip_prefix("_archived").unwrap_or(parent);
    (!scope.as_os_str().is_empty()).then(|| scope.to_string_lossy().into_owned())
}

fn infer_title(path: &Path, body: &str) -> String {
    body.lines()
        .find_map(|line| line.strip_prefix("# ").map(str::trim))
        .filter(|title| !title.is_empty())
        .map_or_else(
            || {
                path.file_stem().map_or_else(
                    || "Untitled".to_owned(),
                    |stem| stem.to_string_lossy().into_owned(),
                )
            },
            str::to_owned,
        )
}

fn extract_links(body: &str) -> (Vec<Link>, Vec<InvalidLink>) {
    let mut links = Vec::new();
    let mut invalid = Vec::new();
    let mut remainder = body;
    while let Some(start) = remainder.find("[[") {
        let after_start = &remainder[start + 2..];
        let Some(end) = after_start.find("]]") else {
            break;
        };
        let raw = &after_start[..end];
        let (target, label) = raw
            .split_once('|')
            .map_or((raw.trim(), None), |(target, label)| {
                (target.trim(), Some(label.trim()))
            });
        match uuid::Uuid::parse_str(target) {
            Ok(id) => links.push(Link {
                id,
                label: label.unwrap_or(target).to_owned(),
            }),
            Err(_) => invalid.push(InvalidLink {
                target: target.to_owned(),
                label: label.map(str::to_owned),
            }),
        }
        remainder = &after_start[end + 2..];
    }
    (links, invalid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_id_links_and_reports_non_id_links() {
        let id = uuid::Uuid::now_v7();
        let body = format!("See [[{id}|valid]] and [[title-link]].");
        let (links, invalid) = extract_links(&body);
        assert_eq!(links[0].id, id);
        assert_eq!(links[0].label, "valid");
        assert_eq!(invalid[0].target, "title-link");
    }
}

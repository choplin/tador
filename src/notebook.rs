use std::fs;
use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};

#[cfg(unix)]
use rustix::fs::{AtFlags, Mode, OFlags, linkat, mkdirat, open, openat, unlinkat};
#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;

use chrono::Local;
use thiserror::Error;
use uuid::Uuid;

use crate::markdown;
use crate::model::{Note, NoteMetadata};

#[derive(Debug, Error)]
pub enum NotebookError {
    #[error("invalid scope `{0}`")]
    InvalidScope(String),
    #[error("scope `{0}` crosses a symbolic link or leaves the notebook root")]
    UnsafeScope(String),
    #[error("title must not be empty")]
    EmptyTitle,
    #[error("could not serialize note: {0}")]
    Serialize(#[from] serde_yaml::Error),
    #[error("newly rendered note could not be parsed: {0}")]
    Parse(#[from] markdown::ParseError),
    #[error("newly rendered note was unexpectedly unmanaged")]
    RenderedNoteUnmanaged,
    #[error("notebook I/O failed: {0}")]
    Io(#[from] io::Error),
}

#[derive(Debug, Clone)]
pub struct Notebook {
    root: PathBuf,
}

impl Notebook {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Creates one managed note, including missing notebook directories.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty title, unsafe Scope, serialization
    /// failure, or filesystem failure. An existing target is never replaced.
    pub fn create(
        &self,
        title: &str,
        scope: &str,
        body: &str,
        tags: Vec<String>,
        sources: Vec<String>,
    ) -> Result<Note, NotebookError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(NotebookError::EmptyTitle);
        }
        validate_scope(scope)?;
        let id = Uuid::now_v7();
        let date = Local::now().date_naive();
        let metadata = NoteMetadata {
            id,
            title: title.to_owned(),
            created: date,
            updated: date,
            verified: None,
            tags,
            sources,
        };
        let directory = ensure_scope_directory(&self.root, scope)?;
        let base = slugify(title);
        let content = markdown::render(&metadata, body)?;
        let primary = format!("{base}.md");
        let file_name = match atomic_create(&directory, &primary, content.as_bytes(), id) {
            Ok(()) => primary,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                let short_id = &id.simple().to_string()[..8];
                let alternate = format!("{base}-{short_id}.md");
                atomic_create(&directory, &alternate, content.as_bytes(), id)?;
                alternate
            }
            Err(error) => return Err(error.into()),
        };
        let relative = Path::new(scope).join(file_name);
        match markdown::parse(relative, &content)? {
            crate::markdown::ParsedMarkdown::Managed(note) => Ok(note),
            crate::markdown::ParsedMarkdown::Unmanaged(_) => {
                Err(NotebookError::RenderedNoteUnmanaged)
            }
        }
    }
}

fn validate_scope(scope: &str) -> Result<(), NotebookError> {
    let path = Path::new(scope);
    if scope.trim().is_empty()
        || path.is_absolute()
        || path
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
        || path.components().any(|part| {
            let name = part.as_os_str().to_string_lossy();
            name.starts_with('.') || name == "_archived"
        })
    {
        return Err(NotebookError::InvalidScope(scope.to_owned()));
    }
    Ok(())
}

#[cfg(unix)]
struct ScopeDirectory {
    handle: fs::File,
}

#[cfg(not(unix))]
struct ScopeDirectory;

#[cfg(unix)]
fn ensure_scope_directory(root: &Path, scope: &str) -> Result<ScopeDirectory, NotebookError> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(root)?;
    let root_handle = open(
        root,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(io::Error::from)?;
    let mut directory = fs::File::from(root_handle);
    for component in Path::new(scope).components() {
        let Component::Normal(name) = component else {
            return Err(NotebookError::InvalidScope(scope.to_owned()));
        };
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let next = match openat(&directory, name, flags, Mode::empty()) {
            Ok(handle) => handle,
            Err(rustix::io::Errno::NOENT) => {
                match mkdirat(&directory, name, Mode::from_raw_mode(0o700)) {
                    Ok(()) | Err(rustix::io::Errno::EXIST) => {}
                    Err(error) => return Err(io::Error::from(error).into()),
                }
                openat(&directory, name, flags, Mode::empty()).map_err(io::Error::from)?
            }
            Err(error) => {
                return if error == rustix::io::Errno::LOOP {
                    Err(NotebookError::UnsafeScope(scope.to_owned()))
                } else {
                    Err(io::Error::from(error).into())
                };
            }
        };
        directory = fs::File::from(next);
    }
    Ok(ScopeDirectory { handle: directory })
}

#[cfg(not(unix))]
fn ensure_scope_directory(_root: &Path, _scope: &str) -> Result<ScopeDirectory, NotebookError> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "note creation is currently supported on Unix platforms",
    )
    .into())
}

fn slugify(title: &str) -> String {
    const MAX_SLUG_BYTES: usize = 180;
    let mut slug = String::new();
    let mut separator = false;
    for character in title.chars().flat_map(char::to_lowercase) {
        if character.is_alphanumeric() {
            if separator && !slug.is_empty() {
                slug.push('-');
            }
            if slug.len() + character.len_utf8() > MAX_SLUG_BYTES {
                break;
            }
            slug.push(character);
            separator = false;
        } else {
            separator = true;
        }
    }
    if slug.is_empty() {
        "note".to_owned()
    } else {
        slug
    }
}

#[cfg(unix)]
fn atomic_create(
    directory: &ScopeDirectory,
    file_name: &str,
    content: &[u8],
    id: Uuid,
) -> io::Result<()> {
    let temporary = format!(".{file_name}.{}.tmp", id.simple());
    let handle = openat(
        &directory.handle,
        temporary.as_str(),
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::from_raw_mode(0o600),
    )?;
    let mut file = fs::File::from(handle);
    let write_result = file.write_all(content).and_then(|()| file.sync_all());
    drop(file);
    if let Err(error) = write_result {
        let _ = unlinkat(&directory.handle, temporary.as_str(), AtFlags::empty());
        return Err(error);
    }
    let link_result = linkat(
        &directory.handle,
        temporary.as_str(),
        &directory.handle,
        file_name,
        AtFlags::empty(),
    );
    let _ = unlinkat(&directory.handle, temporary.as_str(), AtFlags::empty());
    link_result.map_err(io::Error::from)
}

#[cfg(not(unix))]
fn atomic_create(
    _directory: &ScopeDirectory,
    _file_name: &str,
    _content: &[u8],
    _id: Uuid,
) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "note creation is currently supported on Unix platforms",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_parent_scope() {
        assert!(validate_scope("../elsewhere").is_err());
    }

    #[test]
    fn preserves_unicode_in_slug() {
        assert_eq!(slugify("設計 ノート"), "設計-ノート");
    }

    #[test]
    fn bounds_slugs_at_a_utf8_boundary() {
        let slug = slugify(&"界".repeat(100));
        assert!(slug.len() <= 180);
        assert!(slug.is_char_boundary(slug.len()));
    }

    #[cfg(unix)]
    #[test]
    fn retained_scope_handle_cannot_be_redirected_by_a_later_symlink_swap() {
        use std::os::unix::fs::symlink;

        let notebook = tempfile::TempDir::new().unwrap();
        let outside = tempfile::TempDir::new().unwrap();
        let directory = ensure_scope_directory(notebook.path(), "scope").unwrap();
        fs::rename(
            notebook.path().join("scope"),
            notebook.path().join("detached"),
        )
        .unwrap();
        symlink(outside.path(), notebook.path().join("scope")).unwrap();

        atomic_create(&directory, "note.md", b"safe", Uuid::now_v7()).unwrap();

        assert_eq!(
            fs::read(notebook.path().join("detached/note.md")).unwrap(),
            b"safe"
        );
        assert!(fs::read_dir(outside.path()).unwrap().next().is_none());
    }
}

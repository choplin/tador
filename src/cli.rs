use std::env;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use serde::Serialize;
use thiserror::Error;
use urushi::{Align, TextStyle, ThemePreset, View};
use urushi_cli::{CliTheme, Summary, Warning};
use uuid::Uuid;

use crate::model::{DiagnosticSeverity, Note, SearchHit};
use crate::operation::{self, DoctorReport, OperationError, ReadSession};
use crate::query::LinkReport;
use crate::terminal_text::safe;
use crate::{Notebook, ui};

#[derive(Debug, Parser)]
#[command(name = "llm-wiki", version, about)]
pub struct Cli {
    /// Notebook root. Defaults to the XDG data directory.
    #[arg(long, global = true)]
    pub notebook: Option<PathBuf>,

    /// Emit stable JSON instead of human-oriented output.
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create a managed note with a `UUIDv7` identity.
    Create {
        #[arg(long)]
        title: String,
        #[arg(long, default_value = "global")]
        scope: String,
        #[arg(long, default_value = "")]
        body: String,
        #[arg(long = "tag")]
        tags: Vec<String>,
        #[arg(long = "source")]
        sources: Vec<String>,
    },
    /// Search title, tags, and body text.
    Search { query: String },
    /// Show a managed note by UUID or notebook-relative path.
    Show { target: String },
    /// Show outbound and inbound links for a note UUID.
    Links { id: Uuid },
    /// Diagnose malformed notes, duplicate IDs, and broken links.
    Doctor,
    /// Open the Urushi full-screen notebook browser.
    Ui {
        #[arg(default_value = "")]
        query: String,
    },
}

#[derive(Debug, Error)]
pub enum CliError {
    #[error(transparent)]
    Operation(#[from] OperationError),
    #[error("could not determine the default notebook because HOME is unset")]
    MissingHome,
    #[error("JSON output is not available for the interactive UI")]
    JsonUi,
    #[error("could not write output: {0}")]
    Output(#[from] io::Error),
    #[error("could not serialize JSON output: {0}")]
    Json(#[from] serde_json::Error),
    #[error("full-screen UI failed: {0}")]
    Ui(#[from] urushi_tui_app::Error),
}

/// Executes one parsed command.
///
/// # Errors
///
/// Returns an error when notebook resolution, an operation, serialization,
/// output, or the full-screen terminal runtime fails.
pub fn run(cli: Cli) -> Result<ExitCode, CliError> {
    let notebook = Notebook::new(resolve_notebook(cli.notebook)?);
    match cli.command {
        Command::Create {
            title,
            scope,
            body,
            tags,
            sources,
        } => {
            let note = operation::create(&notebook, &title, &scope, &body, tags, sources)?;
            output(cli.json, &note, || human_note_created(&note))?;
        }
        Command::Search { query } => {
            let hits = operation::search(&notebook, &query)?;
            output(cli.json, &hits, || human_search(&hits))?;
        }
        Command::Show { target } => {
            let note = operation::show(&notebook, &target)?;
            output(cli.json, &note, || human_note(&note))?;
        }
        Command::Links { id } => {
            let report = operation::links(&notebook, id)?;
            output(cli.json, &report, || human_links(&report))?;
        }
        Command::Doctor => {
            let report = operation::doctor(&notebook)?;
            output(cli.json, &report, || human_doctor(&report))?;
            return Ok(if report.ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            });
        }
        Command::Ui { query } => {
            if cli.json {
                return Err(CliError::JsonUi);
            }
            let session = ReadSession::open(&notebook)?;
            ui::run(session, query)?;
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn resolve_notebook(explicit: Option<PathBuf>) -> Result<PathBuf, CliError> {
    resolve_notebook_values(explicit, env::var_os("XDG_DATA_HOME"), env::var_os("HOME"))
}

fn resolve_notebook_values(
    explicit: Option<PathBuf>,
    data_home: Option<OsString>,
    home: Option<OsString>,
) -> Result<PathBuf, CliError> {
    if let Some(path) = explicit {
        return Ok(path);
    }
    if let Some(data_home) = data_home.filter(|value| !value.is_empty()) {
        return Ok(PathBuf::from(data_home).join("llm-wiki"));
    }
    home.filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .map(|home| home.join(".local/share/llm-wiki"))
        .ok_or(CliError::MissingHome)
}

fn output<T: Serialize>(
    json: bool,
    value: &T,
    human: impl FnOnce() -> Result<(), io::Error>,
) -> Result<(), CliError> {
    if json {
        let stdout = io::stdout();
        let mut handle = stdout.lock();
        serde_json::to_writer_pretty(&mut handle, value)?;
        writeln!(handle)?;
        Ok(())
    } else {
        human().map_err(Into::into)
    }
}

fn theme() -> CliTheme {
    let theme = ThemePreset::get("Catppuccin Mocha")
        .expect("Urushi ships the Catppuccin Mocha preset")
        .theme();
    CliTheme::from_theme(&theme)
}

fn human_note_created(note: &Note) -> io::Result<()> {
    let summary = Summary::new("Note created")
        .field("ID", note.metadata.id.to_string())
        .field("Title", safe(&note.metadata.title))
        .field("Scope", safe(&note.scope))
        .field("Path", safe(&note.path.display().to_string()));
    urushi::println_view(&theme().summary(&summary))
}

fn human_search(hits: &[SearchHit]) -> io::Result<()> {
    let styles = theme();
    let mut rows = vec![View::text(
        format!(
            "{} result{}",
            hits.len(),
            if hits.len() == 1 { "" } else { "s" }
        ),
        styles.get_style(urushi_cli::CliRole::Accent).clone(),
    )];
    for hit in hits {
        let identity = hit
            .id
            .map_or_else(|| "unmanaged".to_owned(), |id| id.to_string());
        rows.push(View::text(
            safe(&format!(
                "{}  {}  {}",
                hit.title,
                hit.path.display(),
                identity
            )),
            TextStyle::new(),
        ));
        if !hit.snippet.is_empty() {
            rows.push(View::text(
                safe(&format!("  {}", hit.snippet)),
                styles.get_style(urushi_cli::CliRole::Muted).clone(),
            ));
        }
    }
    urushi::println_view(&View::column(Align::Left, rows))
}

fn human_note(note: &Note) -> io::Result<()> {
    let summary = Summary::new(safe(&note.metadata.title))
        .field("ID", note.metadata.id.to_string())
        .field("Scope", safe(&note.scope))
        .field("Path", safe(&note.path.display().to_string()))
        .field("Tags", safe(&note.metadata.tags.join(", ")));
    urushi::println_view(&View::column(
        Align::Left,
        [
            theme().summary(&summary),
            View::text(safe(&note.body), TextStyle::new()),
        ],
    ))
}

fn human_links(report: &LinkReport) -> io::Result<()> {
    let mut rows = vec![
        theme().summary(
            &Summary::new(safe(&format!("Links for {}", report.note.title)))
                .field("Outbound", report.outbound.len().to_string())
                .field("Backlinks", report.backlinks.len().to_string()),
        ),
    ];
    rows.push(View::text("Outbound", TextStyle::new().bold()));
    rows.extend(report.outbound.iter().map(|link| {
        View::text(
            safe(&format!(
                "{}  {}",
                link.label,
                link.title.as_deref().unwrap_or("broken")
            )),
            TextStyle::new(),
        )
    }));
    rows.push(View::text("Backlinks", TextStyle::new().bold()));
    rows.extend(report.backlinks.iter().map(|note| {
        View::text(
            safe(&format!("{}  {}", note.title, note.path.display())),
            TextStyle::new(),
        )
    }));
    urushi::println_view(&View::column(Align::Left, rows))
}

fn human_doctor(report: &DoctorReport) -> io::Result<()> {
    let styles = theme();
    let header = if report.ok {
        styles.summary(
            &Summary::new("Notebook is healthy")
                .field("Managed", report.managed_notes.to_string())
                .field("Unmanaged", report.unmanaged_notes.to_string()),
        )
    } else {
        styles.warning(&Warning::new(
            "Notebook has errors",
            format!("{} diagnostic(s)", report.diagnostics.len()),
        ))
    };
    let mut rows = vec![header];
    rows.extend(report.diagnostics.iter().map(|diagnostic| {
        let marker = match diagnostic.severity {
            DiagnosticSeverity::Error => "error",
            DiagnosticSeverity::Info => "info",
        };
        View::text(
            safe(&format!(
                "{marker} [{}] {}{}",
                diagnostic.code,
                diagnostic.message,
                diagnostic
                    .path
                    .as_ref()
                    .map_or_else(String::new, |path| format!(" ({})", path.display()))
            )),
            TextStyle::new(),
        )
    }));
    urushi::println_view(&View::column(Align::Left, rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_notebook_wins() {
        let path = PathBuf::from("chosen");
        assert_eq!(resolve_notebook(Some(path.clone())).unwrap(), path);
    }

    #[test]
    fn empty_xdg_data_home_falls_back_to_home() {
        assert_eq!(
            resolve_notebook_values(
                None,
                Some(OsString::new()),
                Some(OsString::from("/home/example")),
            )
            .unwrap(),
            PathBuf::from("/home/example/.local/share/llm-wiki")
        );
    }
}

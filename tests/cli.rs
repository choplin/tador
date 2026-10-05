use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;
use tempfile::TempDir;
use uuid::Uuid;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

fn invoke(root: &Path, arguments: &[&str]) -> Output {
    Command::new(assert_cmd::cargo::cargo_bin!("llm-wiki"))
        .arg("--notebook")
        .arg(root)
        .arg("--json")
        .args(arguments)
        .output()
        .expect("run llm-wiki")
}

fn invoke_human(root: &Path, arguments: &[&str]) -> Output {
    Command::new(assert_cmd::cargo::cargo_bin!("llm-wiki"))
        .arg("--notebook")
        .arg(root)
        .args(arguments)
        .output()
        .expect("run llm-wiki")
}

fn successful_json(root: &Path, arguments: &[&str]) -> Value {
    let output = invoke(root, arguments);
    assert!(
        output.status.success(),
        "command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("valid JSON output")
}

fn create(root: &Path, title: &str, body: &str) -> Value {
    successful_json(
        root,
        &[
            "create",
            "--title",
            title,
            "--scope",
            "project-a",
            "--body",
            body,
            "--tag",
            "architecture",
            "--source",
            "docs/decision.md",
        ],
    )
}

#[test]
fn create_search_show_and_links_form_a_working_slice() {
    let temporary = TempDir::new().unwrap();
    let first = create(temporary.path(), "Stable identity", "IDs survive moves.");
    let first_id = first["id"].as_str().unwrap();
    let parsed_id = Uuid::parse_str(first_id).unwrap();
    assert_eq!(parsed_id.get_version_num(), 7);

    let second = create(
        temporary.path(),
        "Link semantics",
        &format!("Resolve [[{first_id}|stable identity]] by ID."),
    );
    let second_id = second["id"].as_str().unwrap();

    let search = successful_json(temporary.path(), &["search", "survive"]);
    assert_eq!(search.as_array().unwrap().len(), 1);
    assert_eq!(search[0]["id"], first_id);

    let shown = successful_json(temporary.path(), &["show", first_id]);
    assert_eq!(shown["title"], "Stable identity");
    assert_eq!(shown["scope"], "project-a");
    assert_eq!(shown["body"], "IDs survive moves.");

    let outbound = successful_json(temporary.path(), &["links", second_id]);
    assert_eq!(outbound["outbound"][0]["id"], first_id);
    assert_eq!(outbound["outbound"][0]["title"], "Stable identity");

    let backlinks = successful_json(temporary.path(), &["links", first_id]);
    assert_eq!(backlinks["backlinks"][0]["id"], second_id);
}

#[test]
fn title_collisions_use_a_suffix_without_leaving_temporary_files() {
    let temporary = TempDir::new().unwrap();
    let first = create(temporary.path(), "Same", "First.");
    let second = create(temporary.path(), "Same", "Second.");

    assert_ne!(first["path"], second["path"]);
    let entries = fs::read_dir(temporary.path().join("project-a"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().all(|name| {
        !Path::new(name)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("tmp"))
    }));
}

#[test]
fn missing_notebook_reads_as_empty_without_creating_it() {
    let temporary = TempDir::new().unwrap();
    let missing = temporary.path().join("not-created");
    let search = successful_json(&missing, &["search", "anything"]);
    assert_eq!(search, Value::Array(Vec::new()));
    assert!(!missing.exists());
}

#[test]
fn doctor_reports_duplicate_ids_malformed_notes_and_broken_links() {
    let temporary = TempDir::new().unwrap();
    let note = create(temporary.path(), "Duplicated", "Duplicate this note.");
    let relative = Path::new(note["path"].as_str().unwrap());
    let original = temporary.path().join(relative);
    fs::copy(&original, temporary.path().join("project-a/duplicate.md")).unwrap();
    let missing_id = Uuid::now_v7();
    create(
        temporary.path(),
        "Broken graph",
        &format!("Missing [[{missing_id}|target]]."),
    );
    fs::write(
        temporary.path().join("project-a/malformed.md"),
        "---\nid: definitely-not-a-uuid\n---\n",
    )
    .unwrap();

    let output = invoke(temporary.path(), &["doctor"]);
    assert!(!output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["ok"], false);
    let codes = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|diagnostic| diagnostic["code"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert!(codes.contains(&"duplicate-id"));
    assert!(codes.contains(&"invalid-note"));
    assert!(codes.contains(&"broken-link"));
    assert_eq!(report["managed_notes"], 1);

    let search = successful_json(temporary.path(), &["search", "Duplicated"]);
    assert!(search.as_array().unwrap().is_empty());
    let shown = invoke(temporary.path(), &["show", "project-a/duplicate.md"]);
    assert!(!shown.status.success());
    let shown = invoke(temporary.path(), &["show", note["id"].as_str().unwrap()]);
    assert!(!shown.status.success());
    assert!(String::from_utf8_lossy(&shown.stderr).contains("duplicated"));
}

#[test]
fn external_edits_are_visible_on_the_next_command() {
    let temporary = TempDir::new().unwrap();
    let note = create(temporary.path(), "Editable", "Before editing.");
    let path = temporary.path().join(note["path"].as_str().unwrap());
    let content = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        content.replace("Before editing.", "Externally refreshed."),
    )
    .unwrap();

    let search = successful_json(temporary.path(), &["search", "refreshed"]);
    assert_eq!(search[0]["id"], note["id"]);
}

#[test]
fn unmanaged_markdown_is_searchable_but_not_a_managed_target() {
    let temporary = TempDir::new().unwrap();
    fs::create_dir_all(temporary.path().join("global")).unwrap();
    fs::write(
        temporary.path().join("global/readme.md"),
        "---\ntitle: Direct note\ntags: [draft]\n---\n\nSearchable unmanaged material.\n",
    )
    .unwrap();

    let search = successful_json(temporary.path(), &["search", "unmanaged"]);
    assert_eq!(search[0]["managed"], false);
    assert!(search[0]["id"].is_null());

    let tag_search = successful_json(temporary.path(), &["search", "draft"]);
    assert_eq!(tag_search[0]["title"], "Direct note");

    let doctor = successful_json(temporary.path(), &["doctor"]);
    assert_eq!(doctor["ok"], true);
    assert_eq!(doctor["unmanaged_notes"], 1);
}

#[test]
fn managed_frontmatter_may_end_at_eof() {
    let temporary = TempDir::new().unwrap();
    fs::create_dir_all(temporary.path().join("global")).unwrap();
    let id = Uuid::now_v7();
    fs::write(
        temporary.path().join("global/empty.md"),
        format!(
            "---\nid: {id}\ntitle: Empty\ncreated: 2026-10-06\nupdated: 2026-10-06\ntags: []\nsources: []\n---"
        ),
    )
    .unwrap();

    let shown = successful_json(temporary.path(), &["show", &id.to_string()]);
    assert_eq!(shown["title"], "Empty");
    assert_eq!(shown["body"], "");
}

#[test]
fn archived_notes_are_hidden_from_search_but_remain_addressable() {
    let temporary = TempDir::new().unwrap();
    let note = create(temporary.path(), "Retired", "Archived needle.");
    let id = note["id"].as_str().unwrap();
    let referring = create(
        temporary.path(),
        "Active reference",
        &format!("Still points to [[{id}|retired knowledge]]."),
    );
    let original = temporary.path().join(note["path"].as_str().unwrap());
    let archived = temporary.path().join("_archived/project-a/retired.md");
    fs::create_dir_all(archived.parent().unwrap()).unwrap();
    fs::rename(original, &archived).unwrap();

    let search = successful_json(temporary.path(), &["search", "needle"]);
    assert!(search.as_array().unwrap().is_empty());
    let shown = successful_json(temporary.path(), &["show", id]);
    assert_eq!(shown["path"], "_archived/project-a/retired.md");
    assert_eq!(shown["scope"], "project-a");

    let outbound = successful_json(
        temporary.path(),
        &["links", referring["id"].as_str().unwrap()],
    );
    assert_eq!(outbound["outbound"][0]["title"], "Retired");
    assert_eq!(
        outbound["outbound"][0]["path"],
        "_archived/project-a/retired.md"
    );
    let backlinks = successful_json(temporary.path(), &["links", id]);
    assert_eq!(backlinks["backlinks"][0]["id"], referring["id"]);
}

#[test]
fn managed_notes_at_the_notebook_root_are_invalid() {
    let temporary = TempDir::new().unwrap();
    let id = Uuid::now_v7();
    fs::write(
        temporary.path().join("rooted.md"),
        format!(
            "---\nid: {id}\ntitle: Rooted\ncreated: 2026-10-06\nupdated: 2026-10-06\ntags: []\nsources: []\n---\n"
        ),
    )
    .unwrap();

    let output = invoke(temporary.path(), &["doctor"]);
    assert!(!output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["diagnostics"][0]["code"], "invalid-note");
    assert!(
        report["diagnostics"][0]["message"]
            .as_str()
            .unwrap()
            .contains("explicit Scope")
    );
}

#[test]
fn archived_managed_notes_require_an_original_scope() {
    let temporary = TempDir::new().unwrap();
    fs::create_dir_all(temporary.path().join("_archived")).unwrap();
    let id = Uuid::now_v7();
    fs::write(
        temporary.path().join("_archived/orphan.md"),
        format!(
            "---\nid: {id}\ntitle: Orphan\ncreated: 2026-10-06\nupdated: 2026-10-06\ntags: []\nsources: []\n---\n"
        ),
    )
    .unwrap();

    let output = invoke(temporary.path(), &["doctor"]);
    assert!(!output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["diagnostics"][0]["code"], "invalid-note");
}

#[test]
fn non_v7_ids_are_invalid_managed_notes() {
    let temporary = TempDir::new().unwrap();
    fs::create_dir_all(temporary.path().join("global")).unwrap();
    fs::write(
        temporary.path().join("global/old-id.md"),
        "---\nid: 00000000-0000-4000-8000-000000000000\ntitle: Old ID\ncreated: 2026-10-06\nupdated: 2026-10-06\ntags: []\nsources: []\n---\n",
    )
    .unwrap();

    let output = invoke(temporary.path(), &["doctor"]);
    assert!(!output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["diagnostics"][0]["code"], "invalid-note");
    assert!(
        report["diagnostics"][0]["message"]
            .as_str()
            .unwrap()
            .contains("not UUIDv7")
    );
}

#[test]
fn non_rfc_variant_ids_are_invalid_managed_notes() {
    let temporary = TempDir::new().unwrap();
    fs::create_dir_all(temporary.path().join("global")).unwrap();
    fs::write(
        temporary.path().join("global/non-rfc-id.md"),
        "---\nid: 00000000-0000-7000-0000-000000000000\ntitle: Non-RFC ID\ncreated: 2026-10-06\nupdated: 2026-10-06\ntags: []\nsources: []\n---\n",
    )
    .unwrap();

    let output = invoke(temporary.path(), &["doctor"]);
    assert!(!output.status.success());
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["diagnostics"][0]["code"], "invalid-note");
}

#[test]
fn long_ascii_and_unicode_titles_get_bounded_file_names() {
    let temporary = TempDir::new().unwrap();
    for title in [&"a".repeat(300), &"界".repeat(100)] {
        let note = create(temporary.path(), title, "Bounded path.");
        let name = Path::new(note["path"].as_str().unwrap())
            .file_name()
            .unwrap()
            .to_string_lossy();
        assert!(name.len() <= 184);
    }
}

#[cfg(unix)]
#[test]
fn newly_created_notebooks_and_notes_are_owner_only() {
    let parent = TempDir::new().unwrap();
    let root = parent.path().join("private-notebook");
    let note = create(&root, "Private", "Secret material.");
    let scope = root.join("project-a");
    let file = root.join(note["path"].as_str().unwrap());

    assert_eq!(
        fs::metadata(&root).unwrap().permissions().mode() & 0o777,
        0o700
    );
    assert_eq!(
        fs::metadata(&scope).unwrap().permissions().mode() & 0o777,
        0o700
    );
    assert_eq!(
        fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[test]
fn long_queries_do_not_overflow_relevance_scores() {
    let temporary = TempDir::new().unwrap();
    create(temporary.path(), "Needle", "Body");
    let query = std::iter::repeat_n("needle", 100)
        .collect::<Vec<_>>()
        .join(" ");
    let search = successful_json(temporary.path(), &["search", &query]);
    assert_eq!(search.as_array().unwrap().len(), 1);
}

#[test]
fn hidden_scopes_are_rejected_instead_of_becoming_invisible() {
    let temporary = TempDir::new().unwrap();
    let output = invoke(
        temporary.path(),
        &["create", "--title", "Hidden", "--scope", "nested/.private"],
    );
    assert!(!output.status.success());
    assert!(!temporary.path().join("nested/.private").exists());
}

#[cfg(unix)]
#[test]
fn scope_symlinks_cannot_escape_the_notebook() {
    use std::os::unix::fs::symlink;

    let notebook = TempDir::new().unwrap();
    let outside = TempDir::new().unwrap();
    symlink(outside.path(), notebook.path().join("escape")).unwrap();
    let output = invoke(
        notebook.path(),
        &["create", "--title", "Escaped", "--scope", "escape"],
    );
    assert!(!output.status.success());
    assert!(fs::read_dir(outside.path()).unwrap().next().is_none());
}

#[test]
fn human_output_escapes_controls_from_external_content() {
    let temporary = TempDir::new().unwrap();
    let note = create(
        temporary.path(),
        "Control\x1btitle",
        "Line with carriage\rreturn and escape\x1b.",
    );
    let output = invoke_human(temporary.path(), &["show", note["id"].as_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Control\\u{1b}title"));
    assert!(stdout.contains("carriage\\rreturn"));
    assert!(stdout.contains("escape\\u{1b}"));
}

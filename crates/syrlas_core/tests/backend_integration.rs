use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use syrlas_bridge::Profile;
use syrlas_core::db::Database;
use syrlas_core::rag::{chunk_document, index_chunks, select_context, DocumentKind};
use syrlas_core::repositories::Repositories;
use syrlas_core::{CommandRunner, CoreError, ProfileService, StreamController};

fn unique_temp_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock before unix epoch")
        .as_nanos();
    std::env::temp_dir().join(format!("syrlas_{name}_{nanos}"))
}

#[test]
fn migration_applies_foreign_keys_and_fts_search() {
    let db = Database::open_in_memory().expect("open in-memory database");
    let repositories = Repositories::new(db.clone());
    repositories
        .create_session("session-1", "Backend module")
        .expect("create session");
    repositories
        .add_message("session-1", "user", "Please inspect the Rust backend")
        .expect("add message");

    let chunks = chunk_document(
        DocumentKind::Code,
        Some("src/main.rs"),
        None,
        "fn main() {\n    println!(\"rust sqlite fts5\");\n}",
    );
    index_chunks(&repositories, "session-1", &chunks).expect("index chunks");

    let found = repositories
        .search_document_chunks("session-1", "sqlite", 10)
        .expect("search chunks");
    assert_eq!(found.len(), 1);
    assert!(found[0].content.contains("sqlite"));

    let fk_enabled: i64 = db
        .connection()
        .expect("connection")
        .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
        .expect("read foreign_keys");
    assert_eq!(fk_enabled, 1);
}

#[test]
fn approved_artifact_is_added_to_effective_prompt_without_mutating_override() {
    let db = Database::open_in_memory().expect("open in-memory database");
    let repositories = Repositories::new(db);
    repositories
        .create_session("session-1", "Profile test")
        .expect("create session");
    repositories
        .add_artifact("session-1", "architect", "Architecture", "Use SQLite WAL")
        .expect("add artifact");
    let profile = Profile {
        id: "architect-profile".to_string(),
        name: "Architect".to_string(),
        temperature: 0.2,
        top_p: 0.9,
        system_prompt: "Base prompt".to_string(),
    };
    let mut service = ProfileService::new(vec![profile], repositories);
    service
        .switch_profile("session-1", "architect-profile")
        .expect("switch profile");

    let preview = service
        .effective_prompt("session-1", "architect-profile", Some("External override"))
        .expect("preview prompt");
    assert!(preview.starts_with("External override"));
    assert!(preview.contains("Use SQLite WAL"));
}

#[test]
fn cancellation_controller_is_race_safe_for_cancelled_session() {
    let controller = StreamController::default();
    let token = controller.start("session-1").expect("start stream");
    assert!(controller.cancel("session-1").expect("cancel stream"));
    assert!(token.is_cancelled());
    assert!(!controller.cancel("session-1").expect("missing stream"));
}

#[test]
fn command_runner_rejects_allowlist_and_path_traversal() {
    let workspace = unique_temp_dir("commands");
    fs::create_dir_all(&workspace).expect("create workspace");
    let runner = CommandRunner::new(&workspace, &["cargo".to_string(), "npm".to_string()])
        .expect("create runner");

    assert!(matches!(
        runner.validate("rm", &[], ""),
        Err(CoreError::CommandNotAllowed(command)) if command == "rm"
    ));
    assert!(matches!(
        runner.validate("cargo", &["../secret".to_string()], ""),
        Err(CoreError::PathTraversal(argument)) if argument == "../secret"
    ));

    fs::remove_dir_all(&workspace).expect("remove temp workspace");
}

#[test]
fn chunking_is_differentiated_and_context_is_bounded() {
    let code = chunk_document(
        DocumentKind::Code,
        Some("src/lib.rs"),
        None,
        "fn one() {}\nfn two() {}",
    );
    assert_eq!(code.len(), 1);
    assert_eq!(code[0].metadata.kind, DocumentKind::Code);

    let db = Database::open_in_memory().expect("open in-memory database");
    let repositories = Repositories::new(db);
    repositories
        .create_session("session-1", "RAG test")
        .expect("create session");
    let document = chunk_document(
        DocumentKind::Document,
        Some("requirements.md"),
        Some(1),
        &"rust sqlite wal fts5 ".repeat(300),
    );
    index_chunks(&repositories, "session-1", &document).expect("index chunks");
    let context = select_context(&repositories, "session-1", "sqlite", 20).expect("select context");
    assert!(context.len() <= 80);
}

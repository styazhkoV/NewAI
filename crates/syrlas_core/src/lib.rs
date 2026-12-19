pub mod commands;
pub mod db;
pub mod error;
pub mod profiles;
pub mod rag;
pub mod repositories;
pub mod streaming;

pub use commands::CommandRunner;
pub use db::Database;
pub use error::CoreError;
pub use profiles::ProfileService;
pub use rag::{ChunkMetadataAndText, DocumentKind};
pub use repositories::Repositories;
pub use streaming::StreamController;

#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

uniffi::setup_scaffolding!();

pub mod agent;
mod apply;
pub mod cli;
mod clock;
pub mod connector;
mod db;
mod discard;
mod error;
mod external_import;
mod feed;
pub mod ffi;
mod git;
mod model;
pub mod openproject;
#[cfg(feature = "openproject")]
pub mod openproject_http;
pub mod previous;

mod restore;
mod search;
mod store;
mod transfer;

pub use error::CoreError;
pub use git::{CommitDetails, GitCommit};
pub use model::{
    AgentSession, Cycle, ItemLink, Lane, LinkKind, Module, NewProject, OutsideLink, Pin, PinKind, Priority, Project,
    SwimlaneMove, TaskChange, TaskItem, TaskKind, TaskLabel, TaskStatus, ThemeMode, TimeEntry, format_minutes,
    parse_minutes,
};
pub use search::SearchResults;
pub use store::ProjectStore;
pub use transfer::{ImportMode, ImportSummary};

/// The `openboard` command, for the app's executable when it starts under that name.
#[uniffi::export]
pub fn run_command_line(arguments: Vec<String>) -> i32 {
    cli::run(arguments)
}

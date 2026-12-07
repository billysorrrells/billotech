//! Oz core: the component registry, the process runner, the run log and the
//! native Rust modules. Every Oz front end (CLI, terminal app, desktop app)
//! sits on this one crate.
pub mod home;
pub mod native;
pub mod playbook;
pub mod report;
pub mod scope;
pub mod registry;
pub mod runner;
pub mod store;

pub use home::Home;
pub use registry::{all, Comp, Kind, Status};
pub use runner::Event;
pub use store::{Row, Store};

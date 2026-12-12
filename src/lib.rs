//! tally: a tiny plain-text double-entry ledger.
//!
//! The library holds all the logic; `main.rs` is a thin command-line shell
//! around it.

pub mod error;
pub mod model;
pub mod money;
pub mod parser;
pub mod report;

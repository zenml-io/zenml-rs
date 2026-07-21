//! Generated read-only smoke tests. One binary for the whole suite so
//! login happens exactly once (see `common::context`).
//!
//! Regenerate with: cargo run --manifest-path generator/Cargo.toml --bin generate_tests

// Options literals are generated with a trailing `..Default::default()`
// whether or not any field is left unset.
#![allow(clippy::needless_update)]

mod admin_read;
mod common;
mod workspace_read;

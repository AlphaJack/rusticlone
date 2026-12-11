//! The repository's folder, which every task writes in.

use std::{env, path::PathBuf};

/// The repository's root. `cargo run` says where the checkout it runs from is, which a binary built in another
/// worktree of the same target directory would not know.
pub(crate) fn root() -> PathBuf {
    let dir = env::var_os("CARGO_MANIFEST_DIR").map_or_else(|| env!("CARGO_MANIFEST_DIR").into(), PathBuf::from);
    dir.join("..")
}

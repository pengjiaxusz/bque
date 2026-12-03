pub mod checker;
pub mod updater;

pub(crate) const REPO_SLUG: &str = "pengjiaxusz/bque";

pub use checker::{check_and_print_notice, clean_old_binaries, maybe_spawn_background_check};
pub use updater::handle_update;

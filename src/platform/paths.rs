use std::{env, path::PathBuf};

/// Resolve bundled native assets beside the executable first, then use the
/// source-tree copy for development builds.
pub(crate) fn asset_path(relative: &str) -> PathBuf {
    let beside_exe = env::current_exe().ok().and_then(|exe| {
        exe.parent()
            .map(|parent| parent.join("assets").join("native").join(relative))
    });
    if let Some(path) = beside_exe.filter(|path| path.is_file()) {
        return path;
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("native")
        .join(relative)
}

/// Save location follows the XDG data home convention, with the historical
/// per-user data directory as fallback.
pub(crate) fn save_file_path() -> PathBuf {
    let base = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("duck-life-1-native").join("mydata.sav")
}

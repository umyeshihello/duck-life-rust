use std::{
    env,
    path::{Path, PathBuf},
};

include!(concat!(env!("OUT_DIR"), "/embedded_assets.rs"));

/// Name a native asset by its path relative to `assets/native/`. The asset
/// bytes are compiled into the executable by `build.rs`, so the returned path
/// is a lookup key, not a filesystem location.
pub(crate) fn asset_path(relative: &str) -> PathBuf {
    PathBuf::from(relative)
}

fn asset_key(path: &Path) -> String {
    path.components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

fn embedded(path: &Path) -> Option<&'static [u8]> {
    let key = asset_key(path);
    EMBEDDED_ASSETS
        .binary_search_by(|(candidate, _)| (*candidate).cmp(key.as_str()))
        .ok()
        .map(|index| EMBEDDED_ASSETS[index].1)
}

pub(crate) fn read_asset(path: &Path) -> std::io::Result<&'static [u8]> {
    embedded(path).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("asset {} is not embedded", path.display()),
        )
    })
}

pub(crate) fn asset_exists(path: &Path) -> bool {
    embedded(path).is_some()
}

/// PNG files directly inside an asset directory, in key order.
pub(crate) fn asset_dir_pngs(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let prefix = format!("{}/", asset_key(dir));
    let files: Vec<PathBuf> = EMBEDDED_ASSETS
        .iter()
        .filter_map(|(key, _)| key.strip_prefix(prefix.as_str()))
        .filter(|name| !name.contains('/') && name.ends_with(".png"))
        .map(|name| dir.join(name))
        .collect();
    if files.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("no embedded PNGs under {}", dir.display()),
        ));
    }
    Ok(files)
}

#[cfg(test)]
mod embedded_asset_tests {
    use super::*;

    #[test]
    fn table_is_sorted_and_contains_runtime_assets() {
        assert!(EMBEDDED_ASSETS.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert!(read_asset(&asset_path("fonts/14_Verdana.ttf")).is_ok());
        assert!(read_asset(&asset_path("sounds/79.ogg")).is_ok());
        assert!(asset_dir_pngs(&asset_path("sprites/DefineSprite_622")).unwrap().len() > 1);
        assert!(!asset_exists(&asset_path("missing/file.png")));
    }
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

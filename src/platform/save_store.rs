use std::{
    io,
    path::{Path, PathBuf},
};

use duck_life_desktop::save_data::SavedData;

/// Contract consumed by the app; platform-specific storage stays behind it.
pub(crate) trait SaveRepository {
    fn path(&self) -> &Path;
    fn load(&self) -> io::Result<SavedData>;
    fn flush(&self, saved: &SavedData) -> io::Result<()>;
}

/// Filesystem adapter for the existing SharedObject-compatible save format.
/// Gameplay rules use `SavedData`; this object owns only path and I/O policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FileSaveRepository {
    path: PathBuf,
}

impl FileSaveRepository {
    pub(crate) fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl SaveRepository for FileSaveRepository {
    fn path(&self) -> &Path {
        &self.path
    }

    fn load(&self) -> io::Result<SavedData> {
        SavedData::load_file(&self.path)
    }

    fn flush(&self, saved: &SavedData) -> io::Result<()> {
        saved.flush_to_file(&self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::{FileSaveRepository, SaveRepository};
    use duck_life_desktop::save_data::SavedData;
    use std::fs;

    #[test]
    fn filesystem_repository_loads_defaults_and_round_trips_saved_values() {
        let path =
            std::env::temp_dir().join(format!("duck-life-repository-{}.sav", std::process::id()));
        let _ = fs::remove_file(&path);
        let repository = FileSaveRepository::new(&path);

        let mut saved = repository.load().unwrap();
        assert_eq!(saved.get("money"), None);
        saved.set("money", 37.0);
        saved.set("hat3", 1.0);
        repository.flush(&saved).unwrap();

        let loaded = repository.load().unwrap();
        assert_eq!(loaded.get("money"), Some(37.0));
        assert_eq!(loaded.get("hat3"), Some(1.0));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn filesystem_repository_preserves_missing_file_defaults() {
        let path = std::env::temp_dir().join(format!(
            "duck-life-missing-repository-{}.sav",
            std::process::id()
        ));
        let _ = fs::remove_file(&path);
        let loaded = FileSaveRepository::new(path.clone()).load().unwrap();
        assert_eq!(loaded, SavedData::default());
        assert!(!path.exists());
    }
}

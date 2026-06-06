use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub root: PathBuf,
    pub database: PathBuf,
    pub media: PathBuf,
    pub backups: PathBuf,
}

impl AppPaths {
    pub fn new(root: impl AsRef<Path>) -> Self {
        let root = root.as_ref().to_path_buf();
        Self {
            database: root.join("collection.sqlite"),
            media: root.join("media"),
            backups: root.join("backups"),
            root,
        }
    }

    pub fn default_data_dir() -> PathBuf {
        if cfg!(target_os = "windows") {
            std::env::var("APPDATA")
                .map(|p| PathBuf::from(p).join("nue"))
                .unwrap_or_else(|_| PathBuf::from(".").join("nue-data"))
        } else {
            dirs_home().join(".local/share/nue")
        }
    }

    pub fn ensure_dirs(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.media)?;
        std::fs::create_dir_all(&self.backups)?;
        Ok(())
    }
}

fn dirs_home() -> PathBuf {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
}

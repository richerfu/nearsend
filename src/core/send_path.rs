//! A gallery item may only be readable through its original provider URI.
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
use tempfile::TempPath;

#[derive(Clone, Debug)]
pub enum SendPath {
    Local(PathBuf),
    // Keep the file alive across selection edits, retries and active share links.
    Cached { file: Arc<TempPath>, name: String },
}

impl SendPath {
    pub fn display_name(&self) -> String {
        match self {
            Self::Local(path) => path
                .file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned(),
            Self::Cached { name, .. } => name.clone(),
        }
    }

    pub fn history_path(&self) -> PathBuf {
        match self {
            Self::Local(path) => path.clone(),
            // History retains the original URI, never a disposable cache path.
            Self::Cached { .. } => PathBuf::new(),
        }
    }
}

impl AsRef<Path> for SendPath {
    fn as_ref(&self) -> &Path {
        match self {
            Self::Local(path) => path,
            Self::Cached { file, .. } => file.as_ref().as_ref(),
        }
    }
}

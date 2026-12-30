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

/// A provider may grant access to only some of the requested URIs.
#[derive(Default)]
pub struct ResolvedPaths {
    pub files: Vec<(String, SendPath)>,
    pub unreadable: usize,
}

pub async fn resolve_paths<F, Fut>(
    uris: Vec<String>,
    allow_folder: bool,
    local: impl Fn(&str) -> Option<(String, PathBuf)>,
    cache: F,
) -> ResolvedPaths
where
    F: Fn(String) -> Fut,
    Fut: std::future::Future<Output = Option<SendPath>>,
{
    let mut result = ResolvedPaths::default();
    for uri in uris {
        if let Some((source, path)) = local(&uri) {
            if (allow_folder && path.is_dir())
                || (path.is_file() && std::fs::File::open(&path).is_ok())
            {
                result.files.push((source, SendPath::Local(path)));
                continue;
            }
        }
        if uri.starts_with("file://media/") {
            if let Some(path) = cache(uri.clone()).await {
                result.files.push((uri, path));
                continue;
            }
        }
        result.unreadable += 1;
    }
    result
}

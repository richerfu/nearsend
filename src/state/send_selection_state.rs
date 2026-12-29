use crate::core::send_path::SendPath;
use std::path::PathBuf;

/// Canonical selected-send entry shared by send tab and the edit page.
#[derive(Clone, Debug)]
pub struct SendSelectionItem {
    pub path: SendPath,
    pub source_uri: Option<String>,
    pub name: String,
    pub size: u64,
    pub file_type: String,
    pub text_content: Option<String>,
}

impl SendSelectionItem {
    pub fn from_text(text: String) -> Self {
        let size = text.len() as u64;
        let name = text.clone();
        Self {
            path: SendPath::Local(PathBuf::from(name.clone())),
            source_uri: None,
            name,
            size,
            file_type: "text/plain".to_string(),
            text_content: Some(text),
        }
    }
}

#[derive(Default)]
pub struct SendSelectionState {
    items: Vec<SendSelectionItem>,
    revision: u64,
}

impl SendSelectionState {
    pub fn items(&self) -> &[SendSelectionItem] {
        &self.items
    }

    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    pub fn total_size(&self) -> u64 {
        self.items.iter().map(|f| f.size).sum()
    }

    pub fn clear(&mut self) {
        if !self.items.is_empty() {
            self.items.clear();
            self.revision = self.revision.wrapping_add(1);
        }
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.items.len() {
            self.items.remove(index);
            self.revision = self.revision.wrapping_add(1);
        }
    }

    pub fn add_text(&mut self, text: String) {
        self.items.push(SendSelectionItem::from_text(text));
        self.revision = self.revision.wrapping_add(1);
    }

    #[allow(dead_code)]
    pub fn add_paths_recursive(&mut self, paths: Vec<PathBuf>) -> usize {
        let mut added = 0usize;
        for path in paths {
            if path.is_dir() {
                added += self.add_directory_recursive(path);
            } else {
                added += self.add_single_file(path);
            }
        }
        added
    }

    pub fn already_selected(&self, picked: &[(String, SendPath)]) -> bool {
        !picked.is_empty()
            && picked
                .iter()
                .all(|(uri, path)| self.contains_file(path, Some(uri)))
    }

    fn contains_file(&self, path: &SendPath, uri: Option<&str>) -> bool {
        self.items.iter().any(|item| {
            item.text_content.is_none()
                && (item.path.as_ref() == path.as_ref()
                    || (uri.is_some() && item.source_uri.as_deref() == uri))
        })
    }

    pub fn add_picker_paths_recursive(&mut self, picked: Vec<(String, SendPath)>) -> usize {
        let mut added = 0usize;
        for (uri, path) in picked {
            if path.as_ref().is_dir() {
                added += self.add_directory_recursive(path.as_ref().to_owned());
            } else {
                let name = path.display_name();
                added += self.add_file_with_name(path, Some(uri), name);
            }
        }
        added
    }

    pub fn update_text(&mut self, index: usize, text: String) {
        if let Some(item) = self.items.get_mut(index) {
            let size = text.len() as u64;
            item.name = text.clone();
            item.path = SendPath::Local(PathBuf::from(text.clone()));
            item.source_uri = None;
            item.file_type = "text/plain".to_string();
            item.size = size;
            item.text_content = Some(text);
            self.revision = self.revision.wrapping_add(1);
        }
    }

    fn add_directory_recursive(&mut self, root: PathBuf) -> usize {
        let root_name = root
            .file_name()
            .map(|v| v.to_string_lossy().to_string())
            .unwrap_or_else(|| "folder".to_string());
        self.add_directory_entries(&root, &root, &root_name)
    }

    fn add_directory_entries(
        &mut self,
        root: &PathBuf,
        current: &PathBuf,
        root_name: &str,
    ) -> usize {
        let mut added = 0usize;
        let Ok(entries) = std::fs::read_dir(current) else {
            return 0;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                added += self.add_directory_entries(root, &path, root_name);
            } else if path.is_file() {
                let Ok(relative) = path.strip_prefix(root) else {
                    continue;
                };
                let relative_name = relative.to_string_lossy().replace('\\', "/");
                let display_name = format!("{}/{}", root_name, relative_name);
                added += self.add_file_with_name(SendPath::Local(path), None, display_name);
            }
        }
        added
    }

    #[allow(dead_code)]
    fn add_single_file(&mut self, path: PathBuf) -> usize {
        let path = SendPath::Local(path);
        let name = path.display_name();
        self.add_file_with_name(path, None, name)
    }

    fn add_file_with_name(
        &mut self,
        path: SendPath,
        source_uri: Option<String>,
        display_name: String,
    ) -> usize {
        if self.contains_file(&path, source_uri.as_deref()) {
            return 0;
        }
        let metadata = match std::fs::metadata(&path) {
            Ok(meta) if meta.is_file() => meta,
            _ => return 0,
        };
        self.items.push(SendSelectionItem {
            path,
            source_uri,
            name: display_name.clone(),
            size: metadata.len(),
            file_type: infer_file_type(&display_name),
            text_content: None,
        });
        self.revision = self.revision.wrapping_add(1);
        1
    }
}

fn infer_file_type(name: &str) -> String {
    let extension = name
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase());
    match extension.as_deref().unwrap_or_default() {
        "txt" | "md" | "json" | "csv" | "log" => "text/plain",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "svg" => "image/svg+xml",
        "heic" => "image/heic",
        "heif" => "image/heif",
        "mp4" => "video/mp4",
        "mov" => "video/quicktime",
        _ => "application/octet-stream",
    }
    .to_owned()
}

#[cfg(test)]
mod tests {
    use super::{SendPath, SendSelectionState};
    use std::fs;

    fn cached_image() -> SendPath {
        let file = tempfile::NamedTempFile::new().unwrap().into_temp_path();
        fs::write(&file, b"image data").unwrap();
        SendPath::Cached {
            file: file.into(),
            name: "夏天 1.JPG".into(),
        }
    }

    #[test]
    fn gallery_copy_keeps_the_original_identity_and_lives_through_upload() {
        let uri = "file://media/Photo/12/IMG_1/summer%201.JPG".to_string();
        let mut state = SendSelectionState::default();
        assert_eq!(
            state.add_picker_paths_recursive(vec![(uri.clone(), cached_image())]),
            1
        );
        let duplicate = vec![(uri.clone(), cached_image())];
        assert!(state.already_selected(&duplicate));
        let duplicate_path = duplicate[0].1.as_ref().to_owned();
        assert_eq!(state.add_picker_paths_recursive(duplicate), 0);
        assert!(!duplicate_path.exists());

        let selected = &state.items()[0];
        assert_eq!(selected.name, "夏天 1.JPG");
        assert_eq!(selected.size, 10);
        assert_eq!(selected.file_type, "image/jpeg");
        assert_eq!(selected.source_uri.as_ref(), Some(&uri));
        assert!(selected.path.history_path().as_os_str().is_empty());

        let upload = selected.path.clone();
        let cache_path = upload.as_ref().to_owned();
        state.clear();
        assert_eq!(fs::read(&upload).unwrap(), b"image data");
        drop(upload);
        assert!(!cache_path.exists());
    }

    #[test]
    fn a_missing_item_does_not_discard_the_rest_of_a_mixed_selection() {
        let dir = tempfile::tempdir().unwrap();
        let local = dir.path().join("notes.txt");
        fs::write(&local, b"hello").unwrap();
        let mut state = SendSelectionState::default();
        let count = state.add_picker_paths_recursive(vec![
            (
                "file://docs/missing".into(),
                SendPath::Local(dir.path().join("missing")),
            ),
            (
                "file://docs/notes.txt".into(),
                SendPath::Local(local.clone()),
            ),
            ("file://media/Photo/1".into(), cached_image()),
        ]);
        assert_eq!(count, 2);
        assert_eq!(state.total_size(), 15);
        assert_eq!(state.items()[0].path.history_path(), local);
        assert_eq!(state.items()[0].file_type, "text/plain");
        state.clear();
        assert!(local.is_file());
    }

    #[test]
    fn revision_tracks_same_size_edits_and_actual_removals() {
        let mut state = SendSelectionState::default();
        state.clear();
        state.remove(0);
        assert_eq!(state.revision(), 0);

        state.add_text("old".into());
        let revision = state.revision();
        let total_size = state.total_size();
        state.update_text(0, "new".into());
        assert_ne!(state.revision(), revision);
        assert_eq!(state.total_size(), total_size);

        let revision = state.revision();
        state.update_text(99, "ignored".into());
        state.remove(99);
        assert_eq!(state.revision(), revision);
        state.remove(0);
        assert_ne!(state.revision(), revision);

        state.add_text("last".into());
        let revision = state.revision();
        state.clear();
        assert_ne!(state.revision(), revision);
        assert!(state.items().is_empty());
    }
}

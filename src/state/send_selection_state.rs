use crate::core::send_path::{ResolvedPaths, SendPath};
use crate::state::transfer_state::TransferStatus;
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

#[derive(Default, Debug)]
pub struct ImportSummary {
    pub added: usize,
    pub unreadable: usize,
    pub duplicates: usize,
}

impl ImportSummary {
    pub fn notice(&self) -> Option<String> {
        if self.unreadable > 0 {
            let mut text = format!("已添加 {} 项，{} 项无法读取。", self.added, self.unreadable);
            if self.duplicates > 0 {
                text.push_str(&format!("另有 {} 项已在列表中。", self.duplicates));
            }
            text.push_str("请检查文件和访问权限后重新选择。");
            Some(text)
        } else if self.added == 0 {
            Some(
                if self.duplicates > 0 {
                    "所选文件已在发送列表中。"
                } else {
                    "未找到可发送的文件，请确认文件可读。"
                }
                .into(),
            )
        } else {
            None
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

    /// The indices are in selection order. Never remove newly added content
    /// or send it to an earlier target when a share arrives during an upload.
    pub fn finish_attempt(
        &mut self,
        revision: u64,
        indices: &[usize],
        statuses: &[TransferStatus],
        single: bool,
    ) -> Vec<usize> {
        if revision != self.revision {
            return Vec::new();
        }
        let mut retry = Vec::new();
        let mut removed = 0;
        let mut result = indices
            .iter()
            .copied()
            .zip(statuses.iter().copied())
            .peekable();
        let mut index = 0;
        self.items.retain(|_| {
            let current = index;
            index += 1;
            let Some((_, status)) = result.next_if(|(i, _)| *i == current) else {
                return true;
            };
            if status.retryable() {
                retry.push(current - removed);
            }
            if single && status == TransferStatus::Completed {
                removed += 1;
                return false;
            }
            true
        });
        if removed > 0 {
            self.revision = self.revision.wrapping_add(1);
        }
        retry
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

    fn contains_file(&self, path: &SendPath, uri: Option<&str>) -> bool {
        self.items.iter().any(|item| {
            item.text_content.is_none()
                && (item.path.as_ref() == path.as_ref()
                    || (uri.is_some() && item.source_uri.as_deref() == uri))
        })
    }

    pub fn import(&mut self, picked: ResolvedPaths, texts: Vec<String>) -> ImportSummary {
        let mut summary = ImportSummary {
            added: texts.len(),
            unreadable: picked.unreadable,
            duplicates: 0,
        };
        for text in texts {
            self.add_text(text);
        }
        for (uri, path) in picked.files {
            if path.as_ref().is_dir() {
                let name = path
                    .as_ref()
                    .file_name()
                    .map(|v| v.to_string_lossy().to_string())
                    .unwrap_or_else(|| "folder".to_string());
                self.add_directory_entries(path.as_ref(), &name, &mut summary);
            } else {
                let name = path.display_name();
                self.add_file_with_name(path, Some(uri), name, &mut summary);
            }
        }
        summary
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

    fn add_directory_entries(
        &mut self,
        dir: &std::path::Path,
        prefix: &str,
        summary: &mut ImportSummary,
    ) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            summary.unreadable += 1;
            return;
        };
        for entry in entries {
            let Ok(entry) = entry else {
                summary.unreadable += 1;
                continue;
            };
            let path = entry.path();
            let name = format!(
                "{prefix}/{}",
                entry.file_name().to_string_lossy().replace('\\', "/")
            );
            if path.is_dir() {
                self.add_directory_entries(&path, &name, summary);
            } else if path.is_file() && std::fs::File::open(&path).is_ok() {
                self.add_file_with_name(SendPath::Local(path), None, name, summary);
            } else {
                summary.unreadable += 1;
            }
        }
    }

    fn add_file_with_name(
        &mut self,
        path: SendPath,
        source_uri: Option<String>,
        display_name: String,
        summary: &mut ImportSummary,
    ) {
        if self.contains_file(&path, source_uri.as_deref()) {
            summary.duplicates += 1;
            return;
        }
        let metadata = match std::fs::metadata(&path) {
            Ok(meta) if meta.is_file() => meta,
            _ => {
                summary.unreadable += 1;
                return;
            }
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
        summary.added += 1;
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
    use super::{ResolvedPaths, SendPath, SendSelectionState};

    fn paths(files: Vec<(String, SendPath)>) -> ResolvedPaths {
        ResolvedPaths {
            files,
            unreadable: 0,
        }
    }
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
            state
                .import(paths(vec![(uri.clone(), cached_image())]), vec![])
                .added,
            1
        );
        let duplicate = vec![(uri.clone(), cached_image())];

        let duplicate_path = duplicate[0].1.as_ref().to_owned();
        assert_eq!(state.import(paths(duplicate), vec![]).duplicates, 1);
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
        let result = state.import(
            paths(vec![
                (
                    "file://docs/missing".into(),
                    SendPath::Local(dir.path().join("missing")),
                ),
                (
                    "file://docs/notes.txt".into(),
                    SendPath::Local(local.clone()),
                ),
                ("file://media/Photo/1".into(), cached_image()),
            ]),
            vec![],
        );
        assert_eq!(result.added, 2);
        assert_eq!(result.unreadable, 1);
        assert!(result
            .notice()
            .unwrap()
            .contains("已添加 2 项，1 项无法读取"));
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

#[cfg(test)]
mod retry_tests {
    use super::*;
    use TransferStatus::*;

    #[test]
    fn retry_identifies_items_even_with_duplicate_display_names_and_multiple_attempts() {
        for single in [true, false] {
            let mut state = SendSelectionState::default();
            for _ in 0..4 {
                state.add_text("same name".into());
            }
            let retry = state.finish_attempt(
                state.revision(),
                &[0, 1, 2, 3],
                &[Completed, Failed, Skipped, Failed],
                single,
            );
            assert_eq!(retry, if single { vec![0, 2] } else { vec![1, 3] });
            let retry =
                state.finish_attempt(state.revision(), &retry, &[Completed, Cancelled], single);
            assert_eq!(retry, if single { vec![1] } else { vec![3] });
            let revision = state.revision();
            state.add_text("new share".into());
            assert!(state
                .finish_attempt(revision, &retry, &[Failed], single)
                .is_empty());
            assert_eq!(state.items().last().unwrap().name, "new share");
        }
    }

    #[tokio::test]
    async fn share_and_picker_use_original_uri_when_only_provider_can_read_media() {
        let uri = "file://media/Photo/123/one.jpg".to_string();
        let paths = crate::core::send_path::resolve_paths(
            vec![uri.clone(), "file://docs/missing".into()],
            false,
            |uri| Some((uri.to_string(), PathBuf::from("/missing/one.jpg"))),
            |requested| async move {
                assert_eq!(requested, "file://media/Photo/123/one.jpg");
                let tmp = tempfile::NamedTempFile::new().unwrap().into_temp_path();
                std::fs::write(&tmp, b"test").unwrap();
                Some(SendPath::Cached {
                    file: tmp.into(),
                    name: "one.jpg".into(),
                })
            },
        )
        .await;
        let mut state = SendSelectionState::default();
        let summary = state.import(paths, vec![]);
        assert_eq!(summary.added, 1);
        assert_eq!(summary.unreadable, 1);
        assert!(summary
            .notice()
            .unwrap()
            .contains("已添加 1 项，1 项无法读取"));
        assert_eq!(state.items()[0].source_uri, Some(uri));
        assert_eq!(state.items()[0].file_type, "image/jpeg");
    }
}

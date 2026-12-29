use crate::core::send_path::SendPath;
use std::path::{Path, PathBuf};

use napi_ohos::{Error, Result};
use openharmony_ability_plugin_files::{dialog_type, FileDialogOptions, FilesExt as _};

use super::{
    device::current_device_class,
    openharmony::{self, NearSendPlatformExt as _},
};

pub const SYSTEM_FILE_PICKER_UNSUPPORTED_MESSAGE: &str = "系统能力不支持。";

#[cfg(target_env = "ohos")]
const FILE_SHARE_READ_MODE: u32 = 1 << 0;
#[cfg(target_env = "ohos")]
const FILE_SHARE_WRITE_MODE: u32 = 1 << 1;

async fn show_file_dialog(options: FileDialogOptions) -> Result<Vec<String>> {
    let response = openharmony::app()?.show_file_dialog(options).await?;
    Ok(response.files)
}

pub fn is_directory_picker_supported() -> bool {
    current_device_class().supports_directory_picker()
}

fn ensure_directory_picker_supported() -> Result<()> {
    if is_directory_picker_supported() {
        Ok(())
    } else {
        Err(Error::from_reason(SYSTEM_FILE_PICKER_UNSUPPORTED_MESSAGE))
    }
}

pub enum PathPickOutcome {
    Success(Vec<(String, SendPath)>),
    Cancelled,
    Failed,
}

pub async fn pick_send_paths(folder: bool) -> PathPickOutcome {
    let options = if folder {
        if !is_directory_picker_supported() {
            return PathPickOutcome::Failed;
        }
        FileDialogOptions::new(dialog_type::OPEN_FOLDER)
    } else {
        FileDialogOptions::new(dialog_type::OPEN_FILE).allow_many(true)
    };
    let uris = match show_file_dialog(options).await {
        Ok(uris) if uris.is_empty() => return PathPickOutcome::Cancelled,
        Ok(uris) => uris,
        Err(error) => {
            log::error!("pick from system failed: {error}");
            return PathPickOutcome::Failed;
        }
    };

    // The temporary picker grant is sufficient for sending. Persist document
    // access for history where available, without rejecting a mixed selection.
    let documents: Vec<_> = uris
        .iter()
        .filter(|uri| !uri.starts_with("file://media/"))
        .cloned()
        .collect();
    if persist_and_activate_uris_or_err(&documents, FILE_SHARE_READ_MODE).is_err() {
        log::warn!("persistent access unavailable, using temporary picker read access");
    }

    let mut picked = Vec::new();
    for uri in uris {
        if let Some((source_uri, path)) = picker_uri_to_path_with_uri(&uri) {
            if (folder && path.is_dir()) || (path.is_file() && std::fs::File::open(&path).is_ok()) {
                picked.push((source_uri, SendPath::Local(path)));
                continue;
            }
        }
        if uri.starts_with("file://media/") {
            match cache_media(&uri).await {
                Ok(path) => picked.push((uri, path)),
                Err(_) => log::warn!("cannot read gallery selection via URI"),
            }
        }
    }
    if picked.is_empty() {
        PathPickOutcome::Failed
    } else {
        PathPickOutcome::Success(picked)
    }
}

async fn cache_media(uri: &str) -> Result<SendPath> {
    let cached = openharmony::app()?.cache_media(uri.to_owned()).await?;
    let file = tempfile::TempPath::try_from_path(cached.path)
        .map_err(|e| Error::from_reason(format!("invalid cached media path: {e}")))?;
    let name = Path::new(&cached.name)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.contains('\\'))
        .ok_or_else(|| Error::from_reason("invalid gallery file name"))?;
    Ok(SendPath::Cached {
        file: file.into(),
        name: name.to_owned(),
    })
}

#[allow(dead_code)]
pub async fn pick_save_directory() -> Result<Option<PathBuf>> {
    ensure_directory_picker_supported()?;
    let uris = show_file_dialog(FileDialogOptions::new(dialog_type::OPEN_FOLDER)).await?;
    let Some(uri) = uris.first() else {
        return Ok(None);
    };
    #[cfg(target_env = "ohos")]
    persist_and_activate_uris_or_err(
        std::slice::from_ref(uri),
        FILE_SHARE_READ_MODE | FILE_SHARE_WRITE_MODE,
    )?;
    Ok(picker_uri_to_path(uri))
}

pub async fn pick_save_file(file_name: String) -> Result<Option<(String, PathBuf)>> {
    let uri = openharmony::app()?.pick_save_file(file_name).await?;
    if uri.trim().is_empty() {
        return Ok(None);
    }
    #[cfg(target_env = "ohos")]
    persist_and_activate_uris_or_err(
        std::slice::from_ref(&uri),
        FILE_SHARE_READ_MODE | FILE_SHARE_WRITE_MODE,
    )?;
    Ok(picker_uri_to_path_with_uri(&uri))
}

#[cfg(target_env = "ohos")]
fn persist_and_activate_uris_or_err(uris: &[String], operation_mode: u32) -> Result<()> {
    let policies = uris
        .iter()
        .map(|uri| uri.trim())
        .filter(|uri| !uri.is_empty())
        .map(|uri| ohos_fileshare_binding::PolicyInfo {
            uri: uri.to_string(),
            operation_mode,
        })
        .collect::<Vec<_>>();
    if policies.is_empty() {
        return Ok(());
    }
    ohos_fileshare_binding::persist_permission(&policies).map_err(|err| {
        Error::from_reason(format!("persist picker uri permission failed: {err}"))
    })?;

    activate_policies_or_err(&policies)
}

#[cfg(target_env = "ohos")]
fn activate_policies_or_err(policies: &[ohos_fileshare_binding::PolicyInfo]) -> Result<()> {
    ohos_fileshare_binding::activate_permission(policies)
        .map_err(|err| Error::from_reason(format!("activate picker uri permission failed: {err}")))
}

#[cfg(target_env = "ohos")]
pub fn activate_saved_directory_permission(path: &Path) -> Result<()> {
    let raw = path
        .to_str()
        .ok_or_else(|| Error::from_reason("save directory path is not valid UTF-8"))?;
    let uri = ohos_fileuri_binding::get_uri_from_path(raw)
        .map_err(|err| Error::from_reason(format!("resolve save directory uri failed: {err}")))?;
    let policies = [ohos_fileshare_binding::PolicyInfo {
        uri,
        operation_mode: FILE_SHARE_READ_MODE | FILE_SHARE_WRITE_MODE,
    }];
    activate_policies_or_err(&policies)
}

/// Convert picker output (URI or path) to PathBuf.
/// On OpenHarmony, prefer `ohos-fileuri-binding` to resolve URIs to native paths.
#[allow(dead_code)]
pub fn picker_uri_to_path(uri: &str) -> Option<PathBuf> {
    let trimmed = uri.trim();
    if trimmed.is_empty() {
        return None;
    }
    uri_to_native_path(trimmed)
}

/// Convert picker output to `(canonical_uri, native_path)`.
/// On OpenHarmony this canonicalizes to a standard file URI (bundleName + path when available).
pub fn picker_uri_to_path_with_uri(uri: &str) -> Option<(String, PathBuf)> {
    let trimmed = uri.trim();
    if trimmed.is_empty() {
        return None;
    }
    let native_path = uri_to_native_path(trimmed)?;
    let canonical_uri = canonicalize_uri(trimmed, &native_path);
    Some((canonical_uri, native_path))
}

#[cfg(target_env = "ohos")]
fn canonicalize_uri(original: &str, native_path: &Path) -> String {
    if original.starts_with("file://") && !original.trim_start_matches("file://").starts_with('/') {
        return original.to_string();
    }

    if let Some(path) = native_path.to_str() {
        if let Ok(uri) = ohos_fileuri_binding::get_uri_from_path(path) {
            return uri;
        }
    }

    if original.starts_with("file://") {
        original.to_string()
    } else if let Some(path) = native_path.to_str() {
        format!("file://{path}")
    } else {
        original.to_string()
    }
}

#[cfg(target_env = "ohos")]
fn uri_to_native_path(uri: &str) -> Option<PathBuf> {
    match ohos_fileuri_binding::get_path_from_uri(uri) {
        Ok(path) => Some(PathBuf::from(path)),
        Err(err) => {
            log::warn!("failed to convert picker uri via ohos-fileuri-binding: {err}");
            if let Some(path) = uri.strip_prefix("file://") {
                return Some(PathBuf::from(path));
            }
            Some(PathBuf::from(uri))
        }
    }
}

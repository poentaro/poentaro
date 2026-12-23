//! The extension every saved file ends in (from `file-extension.json`, which
//! the web app reads too), and the rename of files saved before the app was
//! called Poentaro, which end in the legacy `.jianpu`.

use std::collections::BTreeMap;

use super::path::TreePath;
use super::store_state::{BinnedFile, FileOperationContext, FileStoreState};

include!(concat!(env!("OUT_DIR"), "/file_extension_generated.rs"));

/// `name` as the user sees it: without its extension, current or legacy.
pub fn strip_file_extension(name: &str) -> &str {
    name.strip_suffix(FILE_EXTENSION)
        .or_else(|| name.strip_suffix(LEGACY_FILE_EXTENSION))
        .unwrap_or(name)
}

/// `path` with a legacy extension swapped for the current one, or `None`
/// when it doesn't end in the legacy extension.
pub fn current_extension_path(path: &str) -> Option<String> {
    path.strip_suffix(LEGACY_FILE_EXTENSION)
        .map(|stem| format!("{stem}{FILE_EXTENSION}"))
}

/// `state` with every file, active or binned, that ends in the legacy
/// extension renamed to end in the current one, keeping its content and id.
/// A file whose new path is already taken (by a file, folder or demo file)
/// keeps its legacy name; binned files hold no path, so they always take the
/// new one. `None` when nothing needs renaming.
pub fn rename_legacy_extensions(
    state: &FileStoreState,
    context: &FileOperationContext,
) -> Option<FileStoreState> {
    let occupied = state.occupied_paths(context);
    let renames: BTreeMap<&str, String> = state
        .user_files
        .keys()
        .filter_map(|path| {
            let renamed = current_extension_path(path)?;
            let taken = TreePath::parse(&renamed).map_or(true, |parsed| occupied.contains(&parsed));
            (!taken).then_some((path.as_str(), renamed))
        })
        .collect();
    let bin: BTreeMap<String, BinnedFile> = state
        .bin
        .iter()
        .map(|(id, file)| {
            let path = current_extension_path(&file.path).unwrap_or_else(|| file.path.clone());
            let text = file.text.clone();
            (id.clone(), BinnedFile { path, text })
        })
        .collect();
    if renames.is_empty() && bin == state.bin {
        return None;
    }
    let rename = |path: &String| renames.get(path.as_str()).unwrap_or(path).clone();
    Some(FileStoreState {
        active: rename(&state.active),
        user_files: rename_keys(&rename, &state.user_files),
        bin,
        file_ids: rename_keys(&rename, &state.file_ids),
        folders: state.folders.clone(),
    })
}

fn rename_keys<T: Clone>(
    rename: &impl Fn(&String) -> String,
    entries: &BTreeMap<String, T>,
) -> BTreeMap<String, T> {
    entries
        .iter()
        .map(|(path, value)| (rename(path), value.clone()))
        .collect()
}

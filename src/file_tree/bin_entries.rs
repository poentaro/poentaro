//! The bin as a list: each binned file's own name and where it used to live.

use super::path::TreePath;
use super::store_state::FileStoreState;

/// One binned file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinEntry {
    /// The file id, to hand back to `restore_file`.
    pub id: String,
    /// The full path it was deleted from.
    pub path: String,
    /// The file's own name (last path segment).
    pub name: String,
    /// The folder it was deleted from; `None` for the top level.
    pub location: Option<String>,
}

/// Every bin entry, sorted by name (case-insensitive), then location. A path
/// that is not a valid path is listed whole as a top-level name.
pub fn bin_entries(state: &FileStoreState) -> Vec<BinEntry> {
    let mut entries: Vec<BinEntry> = state
        .bin
        .iter()
        .map(|(id, file)| {
            let parsed = TreePath::parse(&file.path).ok();
            BinEntry {
                id: id.clone(),
                path: file.path.clone(),
                name: parsed
                    .as_ref()
                    .map_or(file.path.as_str(), TreePath::name)
                    .to_string(),
                location: parsed
                    .and_then(|path| path.parent())
                    .map(|parent| parent.as_str().to_string()),
            }
        })
        .collect();
    entries.sort_by_cached_key(|entry| {
        (
            entry.name.to_lowercase(),
            entry.location.clone().unwrap_or_default().to_lowercase(),
            entry.id.clone(),
        )
    });
    entries
}

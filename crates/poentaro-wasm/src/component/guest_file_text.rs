//! Conversion of the file store's `FileText` maps to and from WIT.
use super::*;
use poentaro::file_tree as tree;
use std::collections::BTreeMap;

pub(super) fn text_entries(map: BTreeMap<String, tree::FileText>) -> Vec<FileTextEntry> {
    map.into_iter()
        .map(|(key, value)| FileTextEntry {
            key,
            value: value.into(),
        })
        .collect()
}

pub(super) fn text_map_of(entries: Vec<FileTextEntry>) -> BTreeMap<String, tree::FileText> {
    entries
        .into_iter()
        .map(|entry| (entry.key, entry.value.into()))
        .collect()
}

impl From<tree::FileText> for FileText {
    fn from(text: tree::FileText) -> Self {
        match text {
            tree::FileText::Loaded(text) => Self::Loaded(text),
            tree::FileText::NotLoaded => Self::NotLoaded,
        }
    }
}

impl From<FileText> for tree::FileText {
    fn from(text: FileText) -> Self {
        match text {
            FileText::Loaded(text) => Self::Loaded(text),
            FileText::NotLoaded => Self::NotLoaded,
        }
    }
}

pub(super) fn bin_entries_of(bin: BTreeMap<String, tree::BinnedFile>) -> Vec<BinnedFile> {
    bin.into_iter()
        .map(|(id, file)| BinnedFile {
            id,
            path: file.path,
            text: file.text.into(),
        })
        .collect()
}

pub(super) fn bin_map_of(bin: Vec<BinnedFile>) -> BTreeMap<String, tree::BinnedFile> {
    bin.into_iter()
        .map(|file| {
            let binned = tree::BinnedFile {
                path: file.path,
                text: file.text.into(),
            };
            (file.id, binned)
        })
        .collect()
}

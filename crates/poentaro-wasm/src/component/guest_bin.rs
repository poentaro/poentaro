//! The bin's `Guest` methods: convert WIT values to `poentaro::file_tree`
//! types, call it, convert back.
#![allow(clippy::needless_pass_by_value)]
use super::*;
use poentaro::file_tree as tree;

pub(super) fn file_store_bin_entries(state: FileStoreState) -> Vec<BinEntry> {
    tree::bin_entries(&state.into())
        .into_iter()
        .map(|entry| BinEntry {
            key: entry.key,
            name: entry.name,
            location: entry.location,
        })
        .collect()
}

pub(super) fn file_store_restore_file(
    state: FileStoreState,
    bin_key: String,
    context: FileOperationContext,
) -> FileStoreResponse {
    store_response(tree::restore_file(&state.into(), &bin_key, &context.into()))
}

pub(super) fn file_store_delete_binned_file(
    state: FileStoreState,
    bin_key: String,
) -> FileStoreResponse {
    store_response(tree::delete_binned_file(&state.into(), &bin_key))
}

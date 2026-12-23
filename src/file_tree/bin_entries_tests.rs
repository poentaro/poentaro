use super::*;

/// A bin of files with ids `0`, `1`, ... deleted from `paths`.
fn store(paths: &[&str]) -> FileStoreState {
    FileStoreState {
        bin: paths
            .iter()
            .enumerate()
            .map(|(index, path)| {
                let binned = BinnedFile {
                    path: path.to_string(),
                    text: String::new().into(),
                };
                (index.to_string(), binned)
            })
            .collect(),
        ..Default::default()
    }
}

fn entry(id: &str, path: &str, name: &str, location: Option<&str>) -> BinEntry {
    BinEntry {
        id: id.to_string(),
        path: path.to_string(),
        name: name.to_string(),
        location: location.map(str::to_string),
    }
}

#[test]
fn entries_split_the_leaf_name_from_the_original_folder() {
    let state = store(&["Old.poentaro", "Hymns/Advent/Veni.poentaro"]);
    assert_eq!(
        bin_entries(&state),
        vec![
            entry("0", "Old.poentaro", "Old.poentaro", None),
            entry(
                "1",
                "Hymns/Advent/Veni.poentaro",
                "Veni.poentaro",
                Some("Hymns/Advent")
            ),
        ]
    );
}

#[test]
fn entries_sort_by_name_then_location_ignoring_case() {
    let state = store(&[
        "b/Veni.poentaro",
        "A/veni.poentaro",
        "Zed.poentaro",
        "Veni.poentaro",
    ]);
    let paths: Vec<String> = bin_entries(&state).into_iter().map(|e| e.path).collect();
    assert_eq!(
        paths,
        vec![
            "Veni.poentaro",
            "A/veni.poentaro",
            "b/Veni.poentaro",
            "Zed.poentaro"
        ]
    );
}

#[test]
fn files_deleted_from_one_path_are_separate_entries() {
    let state = store(&["a.poentaro", "a.poentaro"]);
    assert_eq!(
        bin_entries(&state),
        vec![
            entry("0", "a.poentaro", "a.poentaro", None),
            entry("1", "a.poentaro", "a.poentaro", None),
        ]
    );
}

#[test]
fn an_invalid_path_is_listed_whole_at_the_top_level() {
    let state = store(&["a//b.poentaro"]);
    assert_eq!(
        bin_entries(&state),
        vec![entry("0", "a//b.poentaro", "a//b.poentaro", None)]
    );
}

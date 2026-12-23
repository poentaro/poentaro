use super::*;

fn path(raw: &str) -> TreePath {
    TreePath::parse(raw).unwrap()
}

fn context() -> FileOperationContext {
    FileOperationContext {
        demo_files: vec![DemoFile {
            path: path("Demo.poentaro"),
            content: "demo content".to_string(),
        }],
        new_file_id: "new-id".to_string(),
    }
}

fn store(files: &[&str], bin: &[&str]) -> FileStoreState {
    FileStoreState {
        active: files.first().copied().unwrap_or_default().to_string(),
        user_files: files
            .iter()
            .map(|name| (name.to_string(), format!("content of {name}").into()))
            .collect(),
        bin: bin
            .iter()
            .map(|name| {
                let binned = BinnedFile {
                    path: name.to_string(),
                    text: format!("binned {name}").into(),
                };
                (format!("id:{name}"), binned)
            })
            .collect(),
        file_ids: files
            .iter()
            .map(|name| (name.to_string(), format!("id:{name}")))
            .collect(),
        folders: Vec::new(),
    }
}

fn file_names(state: &FileStoreState) -> Vec<&str> {
    state.user_files.keys().map(String::as_str).collect()
}

#[test]
fn create_file_at_top_level_is_named_and_active() {
    let state = store(&["a.poentaro"], &[]);
    let next = create_file(&state, None, "  Song ", "template", &context()).unwrap();
    assert_eq!(next.active, "Song.poentaro");
    assert_eq!(next.user_files["Song.poentaro"], "template");
    assert_eq!(next.file_ids["Song.poentaro"], "new-id");
}

#[test]
fn create_file_keeps_an_existing_extension() {
    let state = store(&[], &[]);
    let next = create_file(&state, None, "Song.poentaro", "t", &context()).unwrap();
    assert_eq!(next.active, "Song.poentaro");
}

#[test]
fn create_file_in_folder_is_scoped_to_that_folder() {
    let state = store(&["Song.poentaro", "Hymns/Other.poentaro"], &[]);
    let next = create_file(&state, Some(&path("Hymns")), "Song", "t", &context()).unwrap();
    assert_eq!(next.active, "Hymns/Song.poentaro");
}

#[test]
fn create_file_rejects_a_taken_name() {
    let state = store(&["Song.poentaro"], &[]);
    for taken in ["Song", "Song.poentaro"] {
        assert!(
            matches!(
                create_file(&state, None, taken, "t", &context()),
                Err(FileStoreError::Collision { .. })
            ),
            "{taken}"
        );
    }
}

#[test]
fn create_file_rejects_an_empty_or_nested_name() {
    let state = store(&[], &[]);
    assert!(create_file(&state, None, "  ", "t", &context()).is_err());
    assert!(create_file(&state, None, "A/B", "t", &context()).is_err());
}

#[test]
fn create_file_error_explains_a_clash_but_not_success() {
    let state = store(&["Song.poentaro"], &[]);
    assert!(create_file_error(&state, None, "Song", &context()).is_some());
    assert_eq!(create_file_error(&state, None, "New", &context()), None);
}

#[test]
fn create_file_inside_a_file_is_rejected() {
    let state = store(&["a.poentaro"], &[]);
    assert_eq!(
        create_file(&state, Some(&path("a.poentaro")), "t", "t", &context()),
        Err(FileStoreError::AncestorIsFile {
            path: path("a.poentaro")
        })
    );
}

#[test]
fn duplicate_stays_in_the_same_folder() {
    let state = store(&["Hymns/Advent/song.poentaro"], &[]);
    let next = duplicate_file(&state, &path("Hymns/Advent/song.poentaro"), &context()).unwrap();
    assert_eq!(next.active, "Hymns/Advent/song 2.poentaro");
    assert_eq!(
        next.user_files["Hymns/Advent/song 2.poentaro"],
        "content of Hymns/Advent/song.poentaro"
    );
    assert_ne!(
        next.file_ids["Hymns/Advent/song 2.poentaro"],
        "id:Hymns/Advent/song.poentaro"
    );
}

#[test]
fn duplicate_ignores_binned_names_and_copies_demo_files_to_top_level() {
    let state = store(&["a.poentaro"], &["a 2.poentaro"]);
    let next = duplicate_file(&state, &path("a.poentaro"), &context()).unwrap();
    assert_eq!(next.active, "a 2.poentaro");
    let next = duplicate_file(&state, &path("Demo.poentaro"), &context()).unwrap();
    assert_eq!(next.active, "Demo 2.poentaro");
    assert_eq!(next.user_files["Demo 2.poentaro"], "demo content");
}

#[test]
fn rename_keeps_content_and_file_id() {
    let state = store(&["a.poentaro"], &[]);
    let next = rename_file(&state, "a.poentaro", "b", &context()).unwrap();
    assert_eq!(file_names(&next), vec!["b.poentaro"]);
    assert_eq!(next.user_files["b.poentaro"], "content of a.poentaro");
    assert_eq!(next.file_ids["b.poentaro"], "id:a.poentaro");
    assert!(!next.file_ids.contains_key("a.poentaro"));
    assert_eq!(next.active, "b.poentaro");
}

#[test]
fn move_file_into_new_folder_keeps_file_id() {
    let state = store(&["a.poentaro"], &[]);
    let next = rename_file(&state, "a.poentaro", "Hymns/Advent/a.poentaro", &context()).unwrap();
    assert_eq!(file_names(&next), vec!["Hymns/Advent/a.poentaro"]);
    assert_eq!(next.file_ids["Hymns/Advent/a.poentaro"], "id:a.poentaro");
}

#[test]
fn rename_to_same_path_is_a_no_op() {
    let state = store(&["a.poentaro"], &[]);
    assert_eq!(
        rename_file(&state, "a.poentaro", " a ", &context()),
        Ok(state)
    );
}

#[test]
fn rename_collisions_are_rejected() {
    let state = store(&["a.poentaro", "b.poentaro", "F.poentaro/x.poentaro"], &[]);
    for target in ["b.poentaro", "F.poentaro", "Demo.poentaro"] {
        let result = rename_file(&state, "a.poentaro", target, &context());
        assert!(
            matches!(result, Err(FileStoreError::Collision { .. })),
            "{target}: {result:?}"
        );
    }
}

#[test]
fn rename_under_a_file_or_with_bad_path_is_rejected() {
    let state = store(&["a.poentaro", "b.poentaro"], &[]);
    assert!(matches!(
        rename_file(&state, "a.poentaro", "b.poentaro/c", &context()),
        Err(FileStoreError::AncestorIsFile { .. })
    ));
    assert!(matches!(
        rename_file(&state, "a.poentaro", "x//y", &context()),
        Err(FileStoreError::InvalidPath { .. })
    ));
    assert!(matches!(
        rename_file(&state, "a.poentaro", "folder/", &context()),
        Err(FileStoreError::InvalidPath { .. })
    ));
    assert!(matches!(
        rename_file(&state, "a.poentaro", &"x".repeat(1020), &context()),
        Err(FileStoreError::InvalidPath { .. })
    ));
}

#[test]
fn demo_and_missing_files_cannot_be_renamed_or_deleted() {
    let state = store(&["a.poentaro"], &[]);
    assert!(matches!(
        rename_file(&state, "Demo.poentaro", "x", &context()),
        Err(FileStoreError::DemoFileReadOnly { .. })
    ));
    assert!(matches!(
        delete_file(&state, "Demo.poentaro", &context()),
        Err(FileStoreError::DemoFileReadOnly { .. })
    ));
    assert!(matches!(
        delete_file(&state, "nope.poentaro", &context()),
        Err(FileStoreError::NotFound { .. })
    ));
}

#[test]
fn delete_bins_under_full_path_and_picks_next_active() {
    let state = store(&["A/a.poentaro", "b.poentaro"], &[]);
    let next = delete_file(&state, "A/a.poentaro", &context()).unwrap();
    let binned = &next.bin["id:A/a.poentaro"];
    assert_eq!(binned.path, "A/a.poentaro");
    assert_eq!(binned.text, "content of A/a.poentaro");
    assert_eq!(next.active, "b.poentaro");
    assert!(!next.file_ids.contains_key("A/a.poentaro"));
    let next = delete_file(&next, "b.poentaro", &context()).unwrap();
    assert_eq!(next.active, "Demo.poentaro");
}

#[test]
fn restore_goes_back_to_original_path_recreating_the_folder() {
    let state = store(&["b.poentaro"], &["Hymns/Advent/a.poentaro"]);
    let next = restore_file(&state, "id:Hymns/Advent/a.poentaro", &context()).unwrap();
    assert_eq!(next.active, "Hymns/Advent/a.poentaro");
    assert_eq!(
        next.user_files["Hymns/Advent/a.poentaro"],
        "binned Hymns/Advent/a.poentaro"
    );
    assert!(next.bin.is_empty());
    assert_eq!(
        next.file_ids["Hymns/Advent/a.poentaro"],
        "id:Hymns/Advent/a.poentaro"
    );
}

#[test]
fn restore_picks_unique_name_when_path_is_taken() {
    let deleted = delete_file(&store(&["F/a.poentaro"], &[]), "F/a.poentaro", &context()).unwrap();
    let state = create_file(&deleted, Some(&path("F")), "a", "new", &context()).unwrap();
    let next = restore_file(&state, "id:F/a.poentaro", &context()).unwrap();
    assert_eq!(next.active, "F/a 2.poentaro");
    assert_eq!(next.user_files["F/a 2.poentaro"], "content of F/a.poentaro");
    assert_eq!(
        next.user_files["F/a.poentaro"],
        state.user_files["F/a.poentaro"]
    );
    assert_eq!(next.file_ids["F/a 2.poentaro"], "id:F/a.poentaro");
    assert_eq!(next.file_ids["F/a.poentaro"], "new-id");
}

#[test]
fn a_binned_files_path_is_free_for_a_new_or_renamed_file() {
    let state = store(&["b.poentaro"], &["a.poentaro"]);
    let created = create_file(&state, None, "a", "new", &context()).unwrap();
    assert_eq!(created.active, "a.poentaro");
    assert_eq!(created.file_ids["a.poentaro"], "new-id");
    let renamed = rename_file(&state, "b.poentaro", "a", &context()).unwrap();
    assert_eq!(renamed.file_ids["a.poentaro"], "id:b.poentaro");
    for next in [created, renamed] {
        assert_eq!(next.bin, state.bin);
    }
}

#[test]
fn files_deleted_from_one_path_are_all_kept_and_restored() {
    let first = delete_file(&store(&["a.poentaro"], &[]), "a.poentaro", &context()).unwrap();
    let again = create_file(&first, None, "a", "second", &context()).unwrap();
    let both = delete_file(&again, "a.poentaro", &context()).unwrap();
    let ids: Vec<&str> = both.bin.keys().map(String::as_str).collect();
    assert_eq!(ids, vec!["id:a.poentaro", "new-id"]);
    assert!(both.bin.values().all(|file| file.path == "a.poentaro"));

    let one = restore_file(&both, "id:a.poentaro", &context()).unwrap();
    let two = restore_file(&one, "new-id", &context()).unwrap();
    assert_eq!(file_names(&two), vec!["a 2.poentaro", "a.poentaro"]);
    assert_eq!(two.user_files["a.poentaro"], "content of a.poentaro");
    assert_eq!(two.file_ids["a 2.poentaro"], "new-id");
    assert!(two.bin.is_empty());
}

#[test]
fn restore_under_a_file_fails_and_keeps_the_bin() {
    let state = store(&["F"], &["F/a.poentaro"]);
    assert!(matches!(
        restore_file(&state, "id:F/a.poentaro", &context()),
        Err(FileStoreError::AncestorIsFile { .. })
    ));
    assert!(matches!(
        restore_file(&state, "nope", &context()),
        Err(FileStoreError::NotFound { .. })
    ));
}

#[test]
fn rename_to_the_reserved_placeholder_leaf_is_rejected() {
    let state = store(&["a.poentaro"], &[]);
    let error = rename_file(&state, "a.poentaro", "Songs/.keep", &context()).unwrap_err();
    assert_eq!(
        error,
        FileStoreError::ReservedName {
            path: path("Songs/.keep")
        }
    );
    assert_eq!(
        error.to_string(),
        "`.keep` is a reserved name and cannot be used"
    );
}

#[test]
fn rename_error_reports_the_reserved_leaf() {
    let state = store(&["a.poentaro"], &[]);
    assert_eq!(
        rename_error(&state, "a.poentaro", "Songs/.keep", &context()).as_deref(),
        Some("`.keep` is a reserved name and cannot be used")
    );
}

#[test]
fn a_name_that_merely_starts_with_keep_is_fine() {
    let state = store(&["a.poentaro"], &[]);
    let next = rename_file(&state, "a.poentaro", "Songs/.keep.poentaro", &context()).unwrap();
    assert!(next.user_files.contains_key("Songs/.keep.poentaro"));
}

fn with_unloaded(state: &mut FileStoreState, name: &str) {
    state
        .user_files
        .insert(name.to_string(), FileText::NotLoaded);
}

#[test]
fn duplicating_a_file_that_is_not_loaded_asks_for_it_to_be_loaded() {
    let mut state = store(&["a.poentaro"], &[]);
    with_unloaded(&mut state, "a.poentaro");
    assert_eq!(
        duplicate_file(&state, &path("a.poentaro"), &context()),
        Err(FileStoreError::NotLoaded {
            path: "a.poentaro".to_string()
        })
    );
}

#[test]
fn rename_delete_and_restore_carry_a_file_that_is_not_loaded() {
    let mut state = store(&["a.poentaro"], &[]);
    with_unloaded(&mut state, "a.poentaro");
    let renamed = rename_file(&state, "a.poentaro", "b", &context()).unwrap();
    assert_eq!(renamed.user_files["b.poentaro"], FileText::NotLoaded);
    let deleted = delete_file(&renamed, "b.poentaro", &context()).unwrap();
    assert_eq!(deleted.bin["id:a.poentaro"].text, FileText::NotLoaded);
    let restored = restore_file(&deleted, "id:a.poentaro", &context()).unwrap();
    assert_eq!(restored.user_files["b.poentaro"], FileText::NotLoaded);
}

#[test]
fn deleting_a_binned_file_forgets_only_that_one() {
    let mut state = store(&["b.poentaro"], &["a.poentaro"]);
    let same_path = state.bin["id:a.poentaro"].clone();
    state.bin.insert("id:other".into(), same_path);
    let next = delete_binned_file(&state, "id:a.poentaro").unwrap();
    assert_eq!(next.bin.keys().collect::<Vec<_>>(), ["id:other"]);
    assert_eq!(next.user_files, state.user_files);
    assert_eq!(next.file_ids, state.file_ids);
    assert_eq!(next.active, state.active);
}

#[test]
fn deleting_a_binned_file_never_touches_a_live_one() {
    let state = store(&["a.poentaro"], &[]);
    assert!(matches!(
        delete_binned_file(&state, "id:a.poentaro"),
        Err(FileStoreError::NotFound { .. })
    ));
    let mut state = store(&["a.poentaro"], &["a.poentaro"]);
    state.file_ids.insert("a.poentaro".into(), "id:live".into());
    let next = delete_binned_file(&state, "id:a.poentaro").unwrap();
    assert!(next.bin.is_empty());
    assert_eq!(next.user_files, state.user_files);
    assert_eq!(next.file_ids, state.file_ids);
}

//! A file in the bin holds no path (migration 0013), run for real against
//! SQLite.
#![allow(clippy::disallowed_macros)]
#![cfg(not(target_arch = "wasm32"))]

mod support;

use sqlx::{Executor, Row, SqliteConnection};
use support::*;

const GET_FILE_BY_NAME: &str = include_str!("../queries/get_file_by_name.sql");
const GET_FILE_NAMES_BY_IDS_OR_NAMES: &str =
    include_str!("../queries/get_file_names_by_ids_or_names.sql");
const RENAME_FILE: &str = include_str!("../queries/rename_file.sql");
const RESTORE_FILE: &str = include_str!("../queries/restore_file.sql");
const TRASH_FILE: &str = include_str!("../queries/trash_file.sql");

type TestResult = Result<(), sqlx::Error>;

/// `old` was trashed from `a.poentaro` before the migration.
async fn setup() -> Result<SqliteConnection, sqlx::Error> {
    let mut connection = connect().await?;
    migrate_up_to_file_shares(&mut connection).await?;
    add_user(&mut connection, "u1").await?;
    add_user(&mut connection, "u2").await?;
    add_file(&mut connection, "old", "u1", "a.poentaro", "old").await?;
    trash_at(&mut connection, "old", 1).await?;
    connection.execute(BINNED_FILES_FREE_THEIR_PATH).await?;
    Ok(connection)
}

async fn trash_at(connection: &mut SqliteConnection, id: &str, now: i64) -> TestResult {
    sqlx::query(TRASH_FILE)
        .bind(now)
        .bind(id)
        .bind("u1")
        .execute(connection)
        .await?;
    Ok(())
}

/// The id of the file the agent API finds at `a.poentaro`.
async fn id_at_path(connection: &mut SqliteConnection) -> Result<String, sqlx::Error> {
    sqlx::query(GET_FILE_BY_NAME)
        .bind("u1")
        .bind("a.poentaro")
        .fetch_one(connection)
        .await?
        .try_get("id")
}

fn is_name_taken<T>(result: Result<T, sqlx::Error>) -> bool {
    result.is_err_and(|error| error.to_string().contains("UNIQUE constraint failed"))
}

#[tokio::test]
async fn a_new_file_takes_the_path_of_a_binned_one() -> TestResult {
    let mut connection = setup().await?;
    add_file(&mut connection, "new", "u1", "a.poentaro", "new").await?;
    assert_eq!(id_at_path(&mut connection).await?, "new");
    Ok(())
}

#[tokio::test]
async fn two_live_files_of_one_owner_never_share_a_path() -> TestResult {
    let mut connection = setup().await?;
    add_file(&mut connection, "new", "u1", "a.poentaro", "").await?;
    assert!(is_name_taken(
        add_file(&mut connection, "dup", "u1", "a.poentaro", "").await
    ));
    add_file(&mut connection, "theirs", "u2", "a.poentaro", "").await?;
    add_file(&mut connection, "b", "u1", "b.poentaro", "").await?;
    let renamed = sqlx::query(RENAME_FILE)
        .bind("a.poentaro")
        .bind(2)
        .bind("b")
        .bind("u1")
        .execute(&mut connection)
        .await;
    assert!(is_name_taken(renamed));
    Ok(())
}

#[tokio::test]
async fn a_restore_onto_a_live_path_is_refused() -> TestResult {
    let mut connection = setup().await?;
    add_file(&mut connection, "new", "u1", "a.poentaro", "").await?;
    let restored = sqlx::query(RESTORE_FILE)
        .bind("a.poentaro")
        .bind(2)
        .bind("old")
        .bind("u1")
        .execute(&mut connection)
        .await;
    assert!(is_name_taken(restored));
    Ok(())
}

#[tokio::test]
async fn files_binned_from_one_path_coexist_and_the_last_one_is_found() -> TestResult {
    let mut connection = setup().await?;
    add_file(&mut connection, "new", "u1", "a.poentaro", "").await?;
    trash_at(&mut connection, "new", 2).await?;
    assert_eq!(id_at_path(&mut connection).await?, "new");
    Ok(())
}

#[tokio::test]
async fn a_batch_rename_sees_only_live_files_holding_its_names() -> TestResult {
    let mut connection = setup().await?;
    add_file(&mut connection, "b", "u1", "b.poentaro", "").await?;
    add_file(&mut connection, "c", "u1", "c.poentaro", "").await?;
    let rows = sqlx::query(GET_FILE_NAMES_BY_IDS_OR_NAMES)
        .bind("u1")
        .bind(r#"["b"]"#)
        .bind(r#"["a.poentaro", "c.poentaro"]"#)
        .fetch_all(&mut connection)
        .await?;
    let mut ids: Vec<String> = rows
        .iter()
        .map(|row| row.try_get("id"))
        .collect::<Result<_, _>>()?;
    ids.sort();
    assert_eq!(ids, ["b", "c"]);
    Ok(())
}

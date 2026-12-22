//! Deleting a trashed file for good, run for real against SQLite with
//! foreign keys enforced: the row, its link and its versions go together.
#![allow(clippy::disallowed_macros)]
#![cfg(not(target_arch = "wasm32"))]

mod support;

use sqlx::{Executor, SqliteConnection};
use support::*;

const FILE_VERSIONS: &str =
    include_str!("../../../live-share-worker/migrations/0008_file_versions.sql");
const DELETE_SHARE: &str = include_str!("../queries/delete_share_of_trashed_file.sql");
const DELETE_FILE: &str = include_str!("../queries/delete_trashed_file.sql");

/// `f1` of `u1`, shared and with one earlier version.
async fn setup(trashed: bool) -> Result<SqliteConnection, sqlx::Error> {
    let mut connection = connect().await?;
    migrate_up_to_file_shares(&mut connection).await?;
    connection.execute(SHARES_POINT_AT_FILES).await?;
    connection.execute(FOLDER_SHARES).await?;
    connection.execute(FILE_VERSIONS).await?;
    add_user(&mut connection, "u1").await?;
    add_user(&mut connection, "u2").await?;
    add_file(&mut connection, "f1", "u1", "a.poentaro", "text").await?;
    connection
        .execute(
            "INSERT INTO shares (share_id, owner_user_id, file_id, created_at)
             VALUES ('s1', 'u1', 'f1', 1);
             INSERT INTO file_versions VALUES ('f1', 0, 1, 'patch', 1);",
        )
        .await?;
    if trashed {
        trash(&mut connection, "f1").await?;
    }
    Ok(connection)
}

/// Runs the two statements as `db::delete_trashed_file` batches them.
async fn delete(connection: &mut SqliteConnection, owner: &str) -> Result<u64, sqlx::Error> {
    let mut deleted = 0;
    for statement in [DELETE_SHARE, DELETE_FILE] {
        deleted = sqlx::query(statement)
            .bind("f1")
            .bind(owner)
            .execute(&mut *connection)
            .await?
            .rows_affected();
    }
    Ok(deleted)
}

async fn rows_left(connection: &mut SqliteConnection) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT (SELECT COUNT(*) FROM files) + (SELECT COUNT(*) FROM shares)
              + (SELECT COUNT(*) FROM file_versions)",
    )
    .fetch_one(connection)
    .await
}

#[tokio::test]
async fn a_trashed_file_goes_with_its_link_and_versions() -> Result<(), sqlx::Error> {
    let mut connection = setup(true).await?;
    assert_eq!(delete(&mut connection, "u1").await?, 1);
    assert_eq!(rows_left(&mut connection).await?, 0);
    Ok(())
}

#[tokio::test]
async fn a_live_file_is_kept_whole() -> Result<(), sqlx::Error> {
    let mut connection = setup(false).await?;
    assert_eq!(delete(&mut connection, "u1").await?, 0);
    assert_eq!(rows_left(&mut connection).await?, 3);
    Ok(())
}

#[tokio::test]
async fn another_account_cannot_delete_it() -> Result<(), sqlx::Error> {
    let mut connection = setup(true).await?;
    assert_eq!(delete(&mut connection, "u2").await?, 0);
    assert_eq!(rows_left(&mut connection).await?, 3);
    Ok(())
}

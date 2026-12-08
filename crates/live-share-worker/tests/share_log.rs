//! Row shapes of the `app_log` event an opened synced link writes.
#![allow(clippy::disallowed_macros)]

use live_share_worker::app_log::{
    FolderFileRevision, LogEvent, LogRow, Outcome, ShareEvent, ShareOpened, ShareShown,
};
use live_share_worker::model::{SharedFolder, SharedFolderFile, SyncedDoc};

fn opened(shown: ShareShown) -> LogEvent {
    LogEvent::Share(ShareEvent::Opened(ShareOpened {
        share_id: "mQjK_K5_wQj".to_string(),
        shown,
    }))
}

fn doc(revision: i64) -> SyncedDoc {
    SyncedDoc {
        ended: false,
        filename: "Song.poentaro".to_string(),
        content: "secret content".to_string(),
        revision,
        folder: None,
    }
}

#[test]
fn an_opened_file_link_records_the_revision_served() -> Result<(), serde_json::Error> {
    let row = opened(ShareShown::from(&doc(118))).to_row()?;

    assert_eq!(row.flow, "share");
    assert_eq!(row.kind, "opened");
    assert_eq!(row.outcome, Outcome::Ok);
    assert_eq!(row.subject.as_deref(), Some("share:mQjK_K5_wQj"));
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&row.detail_json)?,
        serde_json::json!({
            "share_id": "mQjK_K5_wQj",
            "shown": { "type": "file", "revision": 118 },
        })
    );
    Ok(())
}

#[test]
fn an_opened_folder_link_records_each_file_revision_but_no_content() {
    let folder_doc = SyncedDoc {
        folder: Some(SharedFolder {
            name: "band".to_string(),
            files: vec![SharedFolderFile {
                path: "Song.poentaro".to_string(),
                content: "secret content".to_string(),
                revision: 7,
            }],
            empty_folders: vec![],
        }),
        ..doc(0)
    };

    assert_eq!(
        ShareShown::from(&folder_doc),
        ShareShown::Folder {
            files: vec![FolderFileRevision {
                path: "Song.poentaro".to_string(),
                revision: 7,
            }],
        }
    );
}

#[test]
fn an_ended_link_records_ended() {
    let ended = SyncedDoc {
        ended: true,
        ..doc(5)
    };

    assert_eq!(ShareShown::from(&ended), ShareShown::Ended);
}

#[test]
fn a_too_large_folder_is_rejected() -> Result<(), serde_json::Error> {
    assert_eq!(
        opened(ShareShown::TooLarge).to_row()?.outcome,
        Outcome::Rejected
    );
    Ok(())
}

#[test]
fn a_row_decodes_back_into_its_event() -> Result<(), serde_json::Error> {
    let event = opened(ShareShown::File { revision: 3 });
    let row: LogRow = event.to_row()?;

    assert_eq!(LogEvent::try_from(&row)?, event);
    Ok(())
}

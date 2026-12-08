use serde::{Deserialize, Serialize};

use super::Outcome;
use crate::model::SyncedDoc;

/// A viewer opening a synced link (`open shared link`). Written once per
/// open, so a report of "the viewer still sees the old version" can be
/// checked against the revision that viewer was actually served.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "detail", rename_all = "snake_case")]
pub enum ShareEvent {
    Opened(ShareOpened),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareOpened {
    pub share_id: String,
    pub shown: ShareShown,
}

/// What the link answered. Never the content, only which revision of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ShareShown {
    /// Stopped, its file in the bin, or no link has this id.
    Ended,
    File {
        revision: i64,
    },
    Folder {
        files: Vec<FolderFileRevision>,
    },
    /// A folder over `folder_share`'s limits, answered with an error.
    TooLarge,
}

/// One file of a shared folder, by its path relative to the folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderFileRevision {
    pub path: String,
    pub revision: i64,
}

impl From<&SyncedDoc> for ShareShown {
    fn from(doc: &SyncedDoc) -> ShareShown {
        match doc {
            SyncedDoc { ended: true, .. } => ShareShown::Ended,
            SyncedDoc {
                folder: Some(folder),
                ..
            } => ShareShown::Folder {
                files: folder
                    .files
                    .iter()
                    .map(|file| FolderFileRevision {
                        path: file.path.clone(),
                        revision: file.revision,
                    })
                    .collect(),
            },
            SyncedDoc { revision, .. } => ShareShown::File {
                revision: *revision,
            },
        }
    }
}

impl ShareEvent {
    pub(super) fn outcome(&self) -> Outcome {
        match self {
            ShareEvent::Opened(ShareOpened {
                shown: ShareShown::TooLarge,
                ..
            }) => Outcome::Rejected,
            ShareEvent::Opened(_) => Outcome::Ok,
        }
    }

    /// `share:<share id>`, so every open of one link can be listed.
    pub(super) fn subject(&self) -> Option<String> {
        match self {
            ShareEvent::Opened(event) => Some(format!("share:{}", event.share_id)),
        }
    }
}

//! Appending messages to the queue.

use crate::types::{Lane, LaneStatus, Message, Queue, QueuedMessage, BATCH_LANE_PREFIX};

/// Appends `message` to the lane of `file_id`, creating the lane on first use.
/// A `SaveContent` replaces the lane's last message when that message is also
/// a `SaveContent` and is not currently in flight. An idle lane becomes
/// `Draining` so the scheduler picks the new message up. A `RenameFiles`
/// batch ignores `file_id`: it names its own files and gets a lane of its own
/// (`batch:<message id>`). A `DeleteTrashedFile` drops the file's unsent
/// saves, renames and restores, so a lane halted on one of them goes on.
pub fn enqueue(
    queue: Queue,
    file_id: &str,
    message: Message,
    message_id: &str,
    now_ms: u64,
) -> Queue {
    let lane_id = match &message {
        Message::RenameFiles { .. } => format!("{BATCH_LANE_PREFIX}{message_id}"),
        _ => file_id.to_string(),
    };
    let file_id = lane_id.as_str();
    let queued = QueuedMessage {
        message_id: message_id.to_string(),
        created_at_ms: now_ms,
        message,
        attempts: Vec::new(),
    };
    let Queue {
        mut lanes,
        revisions,
    } = queue;
    match lanes.iter_mut().find(|lane| lane.file_id == file_id) {
        Some(lane) => push_onto_lane(lane, queued),
        None => lanes.push(Lane {
            file_id: file_id.to_string(),
            status: LaneStatus::Draining,
            in_flight: None,
            messages: vec![queued],
        }),
    }
    Queue { lanes, revisions }
}

/// Drops the messages a deletion makes pointless. The file still has to exist
/// and be in the trash for the server to delete it, so creates and trashes
/// stay, and so does the message being sent.
fn drop_superseded_by_deletion(lane: &mut Lane) {
    let head_id = |lane: &Lane| lane.messages.first().map(|head| head.message_id.clone());
    let halted_on = head_id(lane);
    let in_flight = lane.in_flight.clone();
    lane.messages.retain(|queued| {
        in_flight.as_ref() == Some(&queued.message_id)
            || matches!(
                queued.message,
                Message::CreateFile { .. } | Message::TrashFile
            )
    });
    if head_id(lane) != halted_on && lane.status != LaneStatus::NeedsSignIn {
        lane.status = LaneStatus::Draining;
    }
}

fn push_onto_lane(lane: &mut Lane, queued: QueuedMessage) {
    if queued.message == Message::DeleteTrashedFile {
        drop_superseded_by_deletion(lane);
    }
    let coalescible = matches!(queued.message, Message::SaveContent { .. })
        && lane.messages.last().is_some_and(|last| {
            matches!(last.message, Message::SaveContent { .. })
                && lane.in_flight.as_deref() != Some(last.message_id.as_str())
        });
    if coalescible {
        lane.messages.pop();
    }
    lane.messages.push(queued);
    if lane.status == LaneStatus::Idle {
        lane.status = LaneStatus::Draining;
    }
}

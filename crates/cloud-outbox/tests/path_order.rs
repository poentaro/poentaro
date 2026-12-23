//! A message that takes a path never overtakes the message that frees it, even
//! when that one is waiting to be retried.
use cloud_outbox::enqueue::enqueue;
use cloud_outbox::scheduling::begin_send;
use cloud_outbox::types::*;

type TestResult = Result<(), String>;

const NOW: u64 = 1_000;

fn queue(messages: Vec<(&str, Message)>) -> Queue {
    let empty = Queue {
        lanes: vec![],
        revisions: vec![],
    };
    messages
        .into_iter()
        .zip(1..)
        .fold(empty, |queue, ((file_id, message), at)| {
            enqueue(queue, file_id, message, &format!("m{at}"), at)
        })
}

fn with_status(mut queue: Queue, file_id: &str, status: &LaneStatus) -> Queue {
    queue
        .lanes
        .iter_mut()
        .filter(|lane| lane.file_id == file_id)
        .for_each(|lane| lane.status = status.clone());
    queue
}

fn expect_sent(queue: Queue, message_id: Option<&str>) -> TestResult {
    let sent = begin_send(queue, NOW).request.map(|r| r.message_id);
    if sent.as_deref() == message_id {
        Ok(())
    } else {
        Err(format!("expected {message_id:?}, got {sent:?}"))
    }
}

fn waiting() -> LaneStatus {
    LaneStatus::Waiting {
        retry_at_ms: NOW + 1,
    }
}

fn failed() -> LaneStatus {
    LaneStatus::Failed { reason: "r".into() }
}

fn create() -> Message {
    Message::CreateFile {
        name: "a.poentaro".into(),
        content: String::new(),
    }
}

fn rename() -> Message {
    Message::RenameFile {
        to: "a.poentaro".into(),
    }
}

fn batch(file_id: &str) -> Message {
    Message::RenameFiles {
        moves: vec![RenameMove {
            file_id: file_id.into(),
            to: "A/a.poentaro".into(),
        }],
        folder: None,
    }
}

#[test]
fn taking_a_path_waits_for_an_earlier_trash() -> TestResult {
    for taking in [create(), rename(), batch("new"), Message::RestoreFile] {
        let queued = queue(vec![("old", Message::TrashFile), ("new", taking)]);
        expect_sent(with_status(queued, "old", &waiting()), None)?;
    }
    Ok(())
}

#[test]
fn a_restore_waits_for_everything_earlier_that_takes_a_path() -> TestResult {
    for earlier in [create(), rename(), Message::RestoreFile] {
        let queued = queue(vec![("new", earlier), ("old", Message::RestoreFile)]);
        expect_sent(with_status(queued, "new", &waiting()), None)?;
    }
    Ok(())
}

#[test]
fn unrelated_messages_go_ahead() -> TestResult {
    let save = Message::SaveContent {
        content: String::new(),
    };
    for (earlier, later) in [
        (Message::TrashFile, save.clone()),
        (Message::TrashFile, Message::TrashFile),
        (create(), create()),
        (save, Message::RestoreFile),
        (Message::DeleteTrashedFile, Message::RestoreFile),
        (Message::TrashFile, Message::DeleteTrashedFile),
    ] {
        let queued = queue(vec![("old", earlier), ("new", later)]);
        expect_sent(with_status(queued, "old", &waiting()), Some("m2"))?;
    }
    Ok(())
}

#[test]
fn a_later_trash_is_not_waited_for() -> TestResult {
    let queued = queue(vec![("new", create()), ("old", Message::TrashFile)]);
    expect_sent(queued, Some("m1"))
}

#[test]
fn a_file_that_needs_the_user_does_not_hold_up_new_files() -> TestResult {
    let queued = queue(vec![("old", Message::TrashFile), ("new", create())]);
    expect_sent(with_status(queued, "old", &failed()), Some("m2"))
}

#[test]
fn a_trash_behind_a_failed_folder_move_does_not_hold_up_new_files() -> TestResult {
    let queued = queue(vec![
        ("", batch("old")),
        ("old", Message::TrashFile),
        ("new", create()),
    ]);
    expect_sent(with_status(queued, "batch:m1", &failed()), Some("m3"))
}

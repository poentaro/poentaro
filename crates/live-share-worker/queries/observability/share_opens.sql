-- What did viewers of a synced link see? Every open of one link, newest
-- first, with the revision it served (`shown.type` is `file`, `folder`,
-- `ended` or `too_large`; a folder lists each file's path and revision).
-- Compare `revision` with the file's `files.revision` and `file_versions`
-- to tell a stale view from a stale save. A row with no `user_agent` is the
-- Pages Function reading the title for a link preview, not a viewer.
-- Replace the share id below with the link's (`?s=<share id>`).
SELECT
    DATETIME(at / 1000, 'unixepoch') AS at_utc,
    JSON_EXTRACT(detail, '$.shown.type') AS shown,
    JSON_EXTRACT(detail, '$.shown.revision') AS revision,
    JSON_EXTRACT(detail, '$.shown.files') AS folder_files,
    user_agent,
    worker_version
FROM app_log
WHERE subject = 'share:mQjK_K5_wQj'
ORDER BY at DESC
LIMIT 200;

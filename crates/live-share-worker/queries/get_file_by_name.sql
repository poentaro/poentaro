-- The owner's file at a path, for `POST /agent`, which addresses files by
-- path: the live one (at most one, `idx_files_owner_live_name`), else the one
-- trashed last from that path.
SELECT id,
       owner_user_id,
       name,
       content,
       revision,
       trashed_at,
       created_at,
       updated_at
FROM files
WHERE owner_user_id = ?1
  AND name = ?2
ORDER BY trashed_at IS NOT NULL, trashed_at DESC
LIMIT 1;

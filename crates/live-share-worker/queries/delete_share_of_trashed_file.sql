-- Deletes the link, live or ended, of the trashed file ?1 of owner ?2, right
-- before `delete_trashed_file.sql` deletes the file itself.
DELETE FROM shares
WHERE file_id IN (
    SELECT id FROM files
    WHERE id = ?1
      AND owner_user_id = ?2
      AND trashed_at IS NOT NULL
);

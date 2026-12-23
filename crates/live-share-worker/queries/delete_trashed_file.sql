-- Deletes file ?1 of owner ?2 for good. Only a trashed file: one restored in
-- the meantime (e.g. on another device) stays. Its `file_versions` cascade.
-- Runs after `delete_share_of_trashed_file.sql`, in the same batch, since
-- `shares.file_id` references `files(id)`.
DELETE FROM files
WHERE id = ?1
  AND owner_user_id = ?2
  AND trashed_at IS NOT NULL;

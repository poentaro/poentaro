-- A file in the bin no longer holds its path: only live files must have
-- distinct paths, so a new file can take the path of a deleted one, and
-- several deleted files can share a path. Every row that satisfied the old
-- index satisfies the new one, so this can't fail on existing data.
DROP INDEX idx_files_owner_name;

CREATE UNIQUE INDEX idx_files_owner_live_name
ON files(owner_user_id, name)
WHERE trashed_at IS NULL;

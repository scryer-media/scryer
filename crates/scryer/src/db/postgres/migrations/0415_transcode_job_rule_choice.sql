-- What started a transcode job and, when a lifecycle rule started it, what
-- the rule chose for the original file. All three are written when the job
-- is queued and never change. NULL on jobs queued before these columns.
--
-- `original_choice` is 'keep' or 'delete', as quality profile transcoding
-- stores the same choice. `started_by` is the job trigger source ('rule',
-- 'manual', ...), and `started_by_ref_id` the id of what started it, such as
-- the rule's id.
ALTER TABLE transcode_jobs ADD COLUMN original_choice text;
ALTER TABLE transcode_jobs ADD COLUMN started_by text;
ALTER TABLE transcode_jobs ADD COLUMN started_by_ref_id text;

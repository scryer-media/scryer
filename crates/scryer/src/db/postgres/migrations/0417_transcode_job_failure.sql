-- How the pass that failed a transcode job ended, in their own columns
-- beside the job's reason: the pass's end code, and ffmpeg's exit status
-- when it exited with one. NULL for every job no pass failed.
ALTER TABLE transcode_jobs ADD COLUMN failure_pass_end TEXT;
ALTER TABLE transcode_jobs ADD COLUMN failure_exit_code INTEGER;

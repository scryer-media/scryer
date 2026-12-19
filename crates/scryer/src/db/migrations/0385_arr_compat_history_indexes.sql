-- History reads of the Sonarr/Radarr compatibility API.
--
-- A grab of several episodes (a season pack or a multi-episode release)
-- records its episodes only in download_submission_episode_links, so finding
-- the grabs of one episode seeks the links by episode.
CREATE INDEX IF NOT EXISTS idx_download_submission_episode_links_episode_download
    ON download_submission_episode_links (episode_id, download_id);

-- A grab of one episode records it on the submission alone; its grabs are
-- sought by episode, newest first.
CREATE INDEX IF NOT EXISTS idx_download_submissions_episode_submitted_at
    ON download_submissions (episode_id, submitted_at);

-- Every grab, newest first.
CREATE INDEX IF NOT EXISTS idx_download_submissions_submitted_at
    ON download_submissions (submitted_at);

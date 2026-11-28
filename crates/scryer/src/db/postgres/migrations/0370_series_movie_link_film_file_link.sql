-- A series movie whose film is also a movie title can share one file with it
-- through a hard link. The pair is recorded on the series movie: the movie
-- title it shares the file with, whether the pair still holds the same bytes
-- ('linked') or stopped following ('broken'), the reason code a broken pair
-- stopped for, and when the pair was made. A movie title shares its file with
-- at most one series movie.
ALTER TABLE series_movie_links ADD COLUMN linked_movie_title_id TEXT;
ALTER TABLE series_movie_links ADD COLUMN file_link_state TEXT;
ALTER TABLE series_movie_links ADD COLUMN file_link_reason TEXT;
ALTER TABLE series_movie_links ADD COLUMN file_linked_at TEXT;
CREATE UNIQUE INDEX idx_series_movie_links_linked_movie_title
    ON series_movie_links(linked_movie_title_id)
    WHERE linked_movie_title_id IS NOT NULL;

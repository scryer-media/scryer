-- MyAnimeList facts for an anime title leave its tag bag for metadata
-- columns; see the SQLite file.

ALTER TABLE titles ADD COLUMN anime_mal_score double precision;
ALTER TABLE titles ADD COLUMN anime_media_type text;
ALTER TABLE titles ADD COLUMN anime_status text;

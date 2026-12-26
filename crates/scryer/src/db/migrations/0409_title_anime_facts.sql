-- MyAnimeList's score, media type and status for an anime title leave its tag
-- bag for metadata columns hydration writes. The upgrade hook fills them from
-- the bags.

ALTER TABLE titles ADD COLUMN anime_mal_score REAL;
ALTER TABLE titles ADD COLUMN anime_media_type TEXT;
ALTER TABLE titles ADD COLUMN anime_status TEXT;

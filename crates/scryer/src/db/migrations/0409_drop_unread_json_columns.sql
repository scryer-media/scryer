-- JSON columns nothing reads or writes any more.
ALTER TABLE collections DROP COLUMN special_movies_json;
ALTER TABLE collections DROP COLUMN interstitial_genres_json;
ALTER TABLE movie_entities DROP COLUMN genres_json;

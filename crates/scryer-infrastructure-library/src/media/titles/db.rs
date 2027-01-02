// A title's labels, search languages and search aliases are child rows, read
// here as one JSON list each through the per-title list views. Each entry is
// one comma-free expression, so list projections can split this on commas.
pub const TITLE_COLUMNS: &str = "id, library_id, name, facet, monitored, \
    (SELECT labels FROM title_label_lists WHERE title_id = id) AS tags, \
    external_ids, root_folder_id, created_by, created_at, \
    year, overview, poster_url, poster_local_path, background_url, background_local_path, \
    sort_title, catalog_sort_key, slug, imdb_id, runtime_minutes, popularity, \
    content_status, language, first_aired, network, studio, country, aliases, \
    metadata_language, metadata_fetched_at, min_availability, digital_release_date, movie_release_dates_json, folder_path, tagged_aliases_json, \
    quality_profile_id, release_numbering, monitor_type, monitor_specials, inter_season_movies, \
    filler_policy, recap_policy, search_languages_override, \
    (SELECT languages FROM title_search_language_lists WHERE title_id = id) AS search_languages, \
    (SELECT aliases FROM title_search_alias_lists WHERE title_id = id) AS search_aliases, \
    use_season_folders, library_numbering, library_layout_applied, community_layout_available, \
    anime_mal_score, anime_media_type, anime_status";

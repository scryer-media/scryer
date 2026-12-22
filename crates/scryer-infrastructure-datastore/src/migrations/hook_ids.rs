pub fn is_known_migration_hook_id(hook_id: &str) -> bool {
    match hook_id {
        "migrate_jellyfin_notification_channels_to_media_server_targets" => true,
        "migrate_title_root_folder_ids" => true,
        "migrate_title_catalog_sort_keys" => true,
        "migrate_title_catalog_order_keys" => true,
        "migrate_title_folder_ownership" => true,
        "migrate_title_folder_ownership_safe" => true,
        "repair_root_title_folders" => true,
        "repair_live_title_folders" => true,
        "migrate_title_image_blobs" => true,
        "converge_post_0_16_6_prerelease_schema" => true,
        "backfill_canonical_download_identity" => true,
        "disable_invalid_user_rule_runtime_wrappers" => true,
        "backfill_blake3_identities" => true,
        "compact_event_storage" => true,
        "migrate_synthetic_root_ids" => true,
        "adopt_existing_title_tag_definitions" => true,
        "compress_post_processing_output" => true,
        "backfill_import_skip_reason_projection" => true,
        "backfill_media_request_id_projection" => true,
        "scrub_stored_release_url_credentials" => true,
        "import_delay_profile_catalog" => true,
        "repair_title_folder_keys" => true,
        "convert_title_tag_labels" => true,
        "convert_title_acquisition_options" => true,
        "convert_title_monitoring_options" => true,
        "convert_title_search_overrides" => true,
        "convert_title_layout_options" => true,
        "convert_title_anime_facts" => true,
        "convert_title_content_certifications" => true,
        "convert_discovery_content_ratings" => true,
        "convert_facet_learning_titles" => true,
        "convert_indexer_client_protocols" => true,
        #[cfg(test)]
        "test_insert_hook_marker" => true,
        _ => false,
    }
}

pub fn validate_migration_hook_id(hook_id: &str) -> Result<(), String> {
    if is_known_migration_hook_id(hook_id) {
        Ok(())
    } else {
        Err(format!("unknown migration hook id '{hook_id}'"))
    }
}

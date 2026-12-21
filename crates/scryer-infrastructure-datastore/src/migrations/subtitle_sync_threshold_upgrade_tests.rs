use sqlx::sqlite::SqlitePoolOptions;

async fn store(pool: &sqlx::SqlitePool, key: &str, value: &str) {
    let definition_id = format!("subtitles:system:{key}");
    sqlx::query(
        "INSERT INTO settings_definitions
            (id, category, scope, key_name, data_type, default_value_json, is_sensitive,
             created_at, updated_at)
         VALUES (?, 'subtitles', 'system', ?, 'number', '0', 0,
             '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .bind(&definition_id)
    .bind(key)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO settings_values
            (id, setting_definition_id, scope, scope_id, value_json, source,
             created_at, updated_at)
         VALUES (?, ?, 'system', NULL, ?, 'user',
             '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .bind(format!("{definition_id}:value"))
    .bind(&definition_id)
    .bind(value)
    .execute(pool)
    .await
    .unwrap();
}

async fn stored(pool: &sqlx::SqlitePool, key: &str) -> String {
    sqlx::query_scalar(
        "SELECT v.value_json FROM settings_values v
         JOIN settings_definitions d ON d.id = v.setting_definition_id
         WHERE d.key_name = ?",
    )
    .bind(key)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// The series and movie thresholds after an upgrade from these stored values.
async fn upgraded(thresholds: [&str; 2], minimums: Option<[&str; 2]>) -> (String, String) {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    super::replay_source_catalog_for_fresh_install(&pool, Some(382), true)
        .await
        .expect("pre-upgrade catalog should apply");
    store(&pool, "subtitles.sync_threshold_series", thresholds[0]).await;
    store(&pool, "subtitles.sync_threshold_movie", thresholds[1]).await;
    if let Some(minimums) = minimums {
        store(&pool, "subtitles.minimum_score_series", minimums[0]).await;
        store(&pool, "subtitles.minimum_score_movie", minimums[1]).await;
    }
    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("upgrade applies");
    (
        stored(&pool, "subtitles.sync_threshold_series").await,
        stored(&pool, "subtitles.sync_threshold_movie").await,
    )
}

#[tokio::test]
async fn stored_default_thresholds_that_checked_nothing_are_raised() {
    let raised = ("99".to_string(), "98".to_string());
    assert_eq!(upgraded(["90", "70"], Some(["90", "70"])).await, raised);
    assert_eq!(upgraded(["90", "70"], Some(["95", "80"])).await, raised);
    assert_eq!(upgraded(["90", "70"], None).await, raised);
    assert_eq!(
        upgraded(["90", "70"], Some(["null", "\"90\""])).await,
        raised
    );
}

#[tokio::test]
async fn thresholds_the_operator_chose_are_kept() {
    // With a lower minimum, the old threshold did check some downloads.
    assert_eq!(
        upgraded(["90", "70"], Some(["80", "60"])).await,
        ("90".to_string(), "70".to_string())
    );
    assert_eq!(
        upgraded(["85", "0"], Some(["90", "70"])).await,
        ("85".to_string(), "0".to_string())
    );
}

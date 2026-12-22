use chrono::Utc;
use scryer_domain::{DownloadClientConfig, DownloadClientStatus};

use super::*;

fn config(client_type: &str, settings: &str) -> DownloadClientConfig {
    DownloadClientConfig {
        id: "client-a".to_string(),
        name: "Synthetic Client".to_string(),
        client_type: client_type.to_string(),
        config_json: settings.to_string(),
        client_priority: 3,
        is_enabled: true,
        status: DownloadClientStatus::default(),
        last_error: None,
        last_seen_at: None,
        proxy_config_id: None,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

#[test]
fn a_client_reports_its_address_and_no_secret() {
    let view = client_view(
        7,
        config(
            "infinidysk",
            r#"{"host":" infinidysk ","port":"8080","use_ssl":true,"url_base":"/dysk","api_key":"secret-key","password":"secret-pass"}"#,
        ),
        ArrQueueProtocol::Usenet,
        3,
        default_download_client_routing_entry(),
        "series",
    );
    assert_eq!(view.arr_id, 7);
    assert_eq!(view.implementation, "Sabnzbd");
    assert_eq!(view.host.as_deref(), Some("infinidysk"));
    assert_eq!(view.port, Some(8080));
    assert!(view.use_ssl);
    assert_eq!(view.url_base.as_deref(), Some("/dysk"));
    assert_eq!(view.priority, 3);
    let reported = format!("{view:?}");
    assert!(!reported.contains("secret"), "{reported}");
}

#[test]
fn the_category_is_the_routing_entrys_else_the_default() {
    let mut routing = default_download_client_routing_entry();
    routing.category = Some("tv-sonarr".to_string());
    let routed = client_view(
        1,
        config("sabnzbd", "{}"),
        ArrQueueProtocol::Usenet,
        3,
        routing,
        "series",
    );
    assert_eq!(routed.category.as_deref(), Some("tv-sonarr"));

    let unrouted = client_view(
        1,
        config("sabnzbd", "{}"),
        ArrQueueProtocol::Usenet,
        3,
        default_download_client_routing_entry(),
        "films-default",
    );
    assert_eq!(unrouted.category.as_deref(), Some("films-default"));
}

#[test]
fn a_client_off_for_the_facet_is_reported_disabled() {
    let mut routing = default_download_client_routing_entry();
    routing.enabled = false;
    let view = client_view(
        1,
        config("nzbget", r#"{"host":"nzbget","port":6789}"#),
        ArrQueueProtocol::Usenet,
        3,
        routing,
        "series",
    );
    assert!(!view.enabled);
    assert_eq!(view.implementation, "Nzbget");
    assert_eq!(view.port, Some(6789));
}

#[test]
fn unreadable_settings_report_no_address() {
    let view = client_view(
        1,
        config("weaver", "not json"),
        ArrQueueProtocol::Unknown,
        3,
        default_download_client_routing_entry(),
        "series",
    );
    assert_eq!(view.implementation, "weaver");
    assert_eq!(view.host, None);
    assert_eq!(view.port, None);
    assert!(!view.use_ssl);
    assert_eq!(view.url_base, None);
}

#[test]
fn a_client_saved_with_a_base_url_reports_its_parts() {
    let view = client_view(
        1,
        config(
            "sabnzbd",
            r#"{"base_url":"https://downloads.invalid:8443/sab/?apikey=secret-key"}"#,
        ),
        ArrQueueProtocol::Usenet,
        3,
        default_download_client_routing_entry(),
        "series",
    );
    assert_eq!(view.host.as_deref(), Some("downloads.invalid"));
    assert_eq!(view.port, Some(8443));
    assert!(view.use_ssl);
    assert_eq!(view.url_base.as_deref(), Some("/sab"));
    assert!(!format!("{view:?}").contains("secret"));
}

#[test]
fn a_client_the_routing_does_not_name_is_off_only_in_library_scope() {
    let raw = r#"{"client-a":{"enabled":true,"category":"tv-a"},"client-b":{"enabled":false}}"#;
    for (scope, unnamed_enabled) in [
        (ArrRoutingScope::Library, false),
        (ArrRoutingScope::Facet, true),
    ] {
        let routing = ArrClientRouting::parse(scope, raw).unwrap();
        assert!(routing.entry("client-a").enabled, "{scope:?}");
        assert_eq!(routing.entry("client-a").category.as_deref(), Some("tv-a"));
        assert!(!routing.entry("client-b").enabled, "{scope:?}");
        assert_eq!(
            routing.entry("client-c"),
            DownloadClientRoutingEntry {
                enabled: unnamed_enabled,
                ..default_download_client_routing_entry()
            },
            "{scope:?}"
        );
    }
    assert!(ArrClientRouting::parse(ArrRoutingScope::Library, "[]").is_none());
    assert!(ArrClientRouting::parse(ArrRoutingScope::Library, "not json").is_none());
}

#[test]
fn a_client_reports_the_place_a_grab_gives_it() {
    let raw = r#"{"client-late":{"enabled":true},"client-early":{"enabled":false}}"#;
    for scope in [ArrRoutingScope::Library, ArrRoutingScope::Facet] {
        let routing = ArrClientRouting::parse(scope, raw).unwrap();
        assert_eq!(routing.priority("client-late", 9), 1, "{scope:?}");
        assert_eq!(routing.priority("client-early", 1), 2, "{scope:?}");
        assert_eq!(routing.priority("client-unnamed", 1), 3, "{scope:?}");

        // Routing that names no client leaves each its own priority.
        let empty = ArrClientRouting::parse(scope, "{}").unwrap();
        assert_eq!(empty.priority("client-late", 9), 9, "{scope:?}");
    }
}

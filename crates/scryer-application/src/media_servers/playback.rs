use std::collections::{HashMap, HashSet};
use std::sync::{Arc, PoisonError, RwLock};

use scryer_domain::{
    ExternalAccountStatus, MediaServerConnection, MediaServerPlaybackEntityKind,
    MediaServerProvider, User,
};

use super::*;

const PLEX_WEB_APP_URL: &str = "https://app.plex.tv/desktop";
/// The address Silo's apps register for opening one item.
const SILO_APP_ITEM_URL: &str = "silo://item";

/// An authorized, provider-native link to a catalog item on a linked media server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaServerPlaybackLink {
    pub connection_id: String,
    pub display_name: String,
    pub provider: MediaServerProvider,
    pub href: String,
    /// Address that opens the item in the provider's own app on the device,
    /// for a provider whose app takes one.
    pub app_href: Option<String>,
}

/// The item a playback link opens for each movie that a media server holds as
/// several items, by connection and title id.
///
/// The stored mapping stands for the whole title: lifecycle safety and watch
/// signals read it, so a movie with several items has none. A link only has to
/// open the movie, so its item is kept apart from the mapping. Each full scan
/// replaces its connection's entries, and the first one runs at start-up. An
/// incremental scan that finds another item of a movie adds an entry, which
/// stays until the next full scan. Only movies with several items have an
/// entry, and while a movie has one, a stored mapping left from before stands
/// for one of its items only.
#[derive(Clone, Default)]
pub(crate) struct EditionItems(Arc<RwLock<HashMap<String, HashMap<String, String>>>>);

impl EditionItems {
    pub(crate) fn replace(&self, connection_id: &str, items: HashMap<String, String>) {
        let mut connections = self.0.write().unwrap_or_else(PoisonError::into_inner);
        if items.is_empty() {
            connections.remove(connection_id);
        } else {
            connections.insert(connection_id.to_string(), items);
        }
    }

    /// Adds entries between full scans; a movie already listed keeps its item.
    pub(crate) fn add(&self, connection_id: &str, items: HashMap<String, String>) {
        if items.is_empty() {
            return;
        }
        let mut connections = self.0.write().unwrap_or_else(PoisonError::into_inner);
        let listed = connections.entry(connection_id.to_string()).or_default();
        for (title_id, item_id) in items {
            listed.entry(title_id).or_insert(item_id);
        }
    }

    /// Whether the connection holds the title as several items.
    pub(crate) fn lists(&self, connection_id: &str, title_id: &str) -> bool {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(connection_id)
            .is_some_and(|items| items.contains_key(title_id))
    }

    /// `(connection id, title id, provider item id)` of every entry for
    /// `title_ids`.
    fn for_titles<'a>(
        &self,
        title_ids: impl Iterator<Item = &'a str> + Clone,
    ) -> Vec<(String, String, String)> {
        let connections = self.0.read().unwrap_or_else(PoisonError::into_inner);
        connections
            .iter()
            .flat_map(|(connection_id, items)| {
                title_ids.clone().filter_map(move |title_id| {
                    let item_id = items.get(title_id)?;
                    Some((connection_id.clone(), title_id.to_string(), item_id.clone()))
                })
            })
            .collect()
    }
}

/// Where one provider item opens: in a browser, and in the provider's app.
#[derive(Debug, PartialEq, Eq)]
struct PlaybackHrefs {
    href: String,
    app_href: Option<String>,
}

impl PlaybackHrefs {
    fn browser(href: String) -> Self {
        Self {
            href,
            app_href: None,
        }
    }
}

impl AppUseCase {
    /// List playback links for an exact, previously verified provider item.
    ///
    /// This deliberately has no provider search fallback: a link is returned only
    /// when the current user actively linked the exact configured connection and
    /// a catalog scan persisted a matching opaque provider item ID.
    pub async fn media_server_playback_links(
        &self,
        actor: &User,
        entity_kind: MediaServerPlaybackEntityKind,
        entity_id: &str,
    ) -> AppResult<Vec<MediaServerPlaybackLink>> {
        match entity_kind {
            MediaServerPlaybackEntityKind::Title => {
                self.get_title(actor, entity_id).await?.ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::CatalogReason::TitleNotFound,
                        format!("title {entity_id}"),
                    )
                })?;
            }
            MediaServerPlaybackEntityKind::Episode => {
                self.get_episode(actor, entity_id).await?.ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::MediaServerReason::EpisodeNotFound,
                        format!("episode {entity_id}"),
                    )
                })?;
            }
            // A season row only names the provider's season item; seasons
            // have no playback link of their own.
            MediaServerPlaybackEntityKind::Season => return Ok(Vec::new()),
        }

        let key = (entity_kind, entity_id.to_string());
        let mut links_by_entity = self
            .media_server_playback_links_for_authorized_entities(actor, std::slice::from_ref(&key))
            .await?;
        Ok(links_by_entity.remove(&key).unwrap_or_default())
    }

    /// Playback links for many episodes, read together.
    ///
    /// Every episode the actor can view has an entry, empty when no linked
    /// server holds it. An episode that is gone, or whose library the actor
    /// cannot view, has none: ask [`Self::media_server_playback_links`] for
    /// that one to learn which.
    pub async fn media_server_playback_links_for_episodes(
        &self,
        actor: &User,
        episode_ids: &[String],
    ) -> AppResult<HashMap<String, Vec<MediaServerPlaybackLink>>> {
        let visible = self
            .get_episodes_by_ids(actor, episode_ids)
            .await?
            .into_iter()
            .map(|episode| (MediaServerPlaybackEntityKind::Episode, episode.id))
            .collect::<Vec<_>>();
        let mut links = self
            .media_server_playback_links_for_authorized_entities(actor, &visible)
            .await?;
        Ok(visible
            .into_iter()
            .map(|key| {
                let episode_links = links.remove(&key).unwrap_or_default();
                (key.1, episode_links)
            })
            .collect())
    }

    /// Resolve links for entities that were already authorized by the calling use case.
    pub async fn media_server_playback_links_for_authorized_entities(
        &self,
        actor: &User,
        entities: &[(MediaServerPlaybackEntityKind, String)],
    ) -> AppResult<HashMap<(MediaServerPlaybackEntityKind, String), Vec<MediaServerPlaybackLink>>>
    {
        let entities = entities
            .iter()
            .filter(|(_, entity_id)| !entity_id.trim().is_empty())
            .cloned()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if entities.is_empty() {
            return Ok(HashMap::new());
        }

        // A caller with no linked account has no link to show, so the
        // mappings are read only once one is known.
        let active_account_connections = self
            .services
            .identity
            .external_accounts
            .list_by_user_id(&actor.id)
            .await?
            .into_iter()
            .filter(|account| account.status == ExternalAccountStatus::Active)
            .map(|account| (account.connection_id, account.provider))
            .collect::<HashSet<_>>();
        if active_account_connections.is_empty() {
            return Ok(HashMap::new());
        }

        let mappings = self
            .services
            .integrations
            .media_server_connections
            .list_playback_items_for_entities(&entities)
            .await?;
        let mut mappings = mappings
            .into_iter()
            .map(|item| {
                (
                    (item.connection_id, item.entity_kind, item.entity_id),
                    item.provider_item_id,
                )
            })
            .collect::<HashMap<_, _>>();
        let title_ids = entities
            .iter()
            .filter(|(kind, _)| *kind == MediaServerPlaybackEntityKind::Title)
            .map(|(_, title_id)| title_id.as_str());
        for (connection_id, title_id, item_id) in self
            .services
            .integrations
            .media_server_edition_items
            .for_titles(title_ids)
        {
            mappings
                .entry((
                    connection_id,
                    MediaServerPlaybackEntityKind::Title,
                    title_id,
                ))
                .or_insert(item_id);
        }
        if mappings.is_empty() {
            return Ok(HashMap::new());
        }

        let connections = self
            .services
            .integrations
            .media_server_connections
            .list(None)
            .await?
            .into_iter()
            .map(|connection| (connection.id.clone(), connection))
            .collect::<HashMap<_, _>>();

        let mut links_by_entity =
            HashMap::<(MediaServerPlaybackEntityKind, String), Vec<MediaServerPlaybackLink>>::new();
        for ((connection_id, entity_kind, entity_id), provider_item_id) in mappings {
            let Some(link) = (|| {
                let connection = connections.get(&connection_id)?;
                if !is_eligible_playback_connection(connection, &active_account_connections) {
                    return None;
                }
                let PlaybackHrefs { href, app_href } =
                    playback_hrefs(connection, &provider_item_id)?;
                Some(MediaServerPlaybackLink {
                    connection_id: connection.id.clone(),
                    display_name: connection.display_name.clone(),
                    provider: connection.provider.clone(),
                    href,
                    app_href,
                })
            })() else {
                continue;
            };
            links_by_entity
                .entry((entity_kind, entity_id))
                .or_default()
                .push(link);
        }
        for links in links_by_entity.values_mut() {
            links.sort_by(|left, right| {
                left.display_name
                    .cmp(&right.display_name)
                    .then_with(|| left.connection_id.cmp(&right.connection_id))
            });
        }
        Ok(links_by_entity)
    }
}

fn is_eligible_playback_connection(
    connection: &MediaServerConnection,
    active_accounts: &HashSet<(String, scryer_domain::ExternalAccountProvider)>,
) -> bool {
    connection.enabled
        && connection
            .provider
            .external_account_provider()
            .is_some_and(|provider| active_accounts.contains(&(connection.id.clone(), provider)))
}

fn playback_hrefs(
    connection: &MediaServerConnection,
    provider_item_id: &str,
) -> Option<PlaybackHrefs> {
    let item_id = provider_item_id.trim();
    if item_id.is_empty() {
        return None;
    }
    match &connection.provider {
        // Silo has no Jellyfin web client. Its own pages and its apps open an
        // item by the content id packed into the item id, which is made of
        // lowercase letters, digits and hyphens only.
        MediaServerProvider::Jellyfin if connection.is_silo() => {
            let base_url = connection.silo_api_url.as_deref()?.trim_end_matches('/');
            let content_id = crate::overlays::silo_content_id_from_item_id(item_id)?;
            Some(PlaybackHrefs {
                href: format!("{base_url}/item/{content_id}"),
                app_href: Some(format!("{SILO_APP_ITEM_URL}/{content_id}")),
            })
        }
        MediaServerProvider::Jellyfin => {
            let base_url = connection.external_url.as_deref()?.trim_end_matches('/');
            Some(PlaybackHrefs::browser(format!(
                "{base_url}/web/index.html#!/details?id={}&context=home",
                percent_encode(item_id)
            )))
        }
        MediaServerProvider::Emby => {
            let base_url = connection.external_url.as_deref()?.trim_end_matches('/');
            Some(PlaybackHrefs::browser(format!(
                "{base_url}/web/index.html#!/item?id={}&context=home",
                percent_encode(item_id)
            )))
        }
        MediaServerProvider::Plex => {
            let machine_id = connection.machine_id.as_deref()?.trim();
            if machine_id.is_empty() {
                return None;
            }
            let key = format!("/library/metadata/{item_id}");
            Some(PlaybackHrefs::browser(format!(
                "{PLEX_WEB_APP_URL}/#!/server/{}/details?key={}",
                percent_encode(machine_id),
                percent_encode(&key)
            )))
        }
    }
}

fn percent_encode(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use chrono::Utc;
    use scryer_domain::{
        AppPermissionMask, MediaServerConnection, MediaServerDefaultLibraryGrant,
        MediaServerPathMapping,
    };

    use super::*;

    fn connection(provider: MediaServerProvider) -> MediaServerConnection {
        MediaServerConnection {
            id: "connection-1".into(),
            provider,
            display_name: "Home".into(),
            base_url: "http://api.example.test".into(),
            external_url: Some("https://watch.example.test".into()),
            enabled: true,
            login_enabled: true,
            linking_enabled: true,
            auto_add_enabled: false,
            default_app_permissions: AppPermissionMask::NONE,
            default_library_grants: Vec::<MediaServerDefaultLibraryGrant>::new(),
            machine_id: Some("machine-1".into()),
            api_key: None,
            emby_server_id: None,
            emby_connect_enabled: false,
            silo_api_url: None,
            silo_server_id: None,
            path_mappings: Vec::<MediaServerPathMapping>::new(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    fn browser(href: &str) -> Option<PlaybackHrefs> {
        Some(PlaybackHrefs::browser(href.into()))
    }

    #[test]
    fn builds_jellyfin_and_emby_item_urls_from_external_url() {
        assert_eq!(
            playback_hrefs(&connection(MediaServerProvider::Jellyfin), "item-1"),
            browser("https://watch.example.test/web/index.html#!/details?id=item-1&context=home")
        );
        assert_eq!(
            playback_hrefs(&connection(MediaServerProvider::Emby), "item-1"),
            browser("https://watch.example.test/web/index.html#!/item?id=item-1&context=home")
        );
    }

    #[test]
    fn a_silo_item_opens_on_silos_own_page_and_in_its_app() {
        let mut connection = connection(MediaServerProvider::Jellyfin);
        connection.silo_api_url = Some("https://silo.example.test/".into());
        connection.silo_server_id = Some("silo-1".into());

        assert_eq!(
            playback_hrefs(&connection, "02c30306-e8b7-1902-0800-000000000000"),
            Some(PlaybackHrefs {
                href: "https://silo.example.test/item/episode-tvdb-416744-2-8".into(),
                app_href: Some("silo://item/episode-tvdb-416744-2-8".into()),
            })
        );
        // Silo serves no Jellyfin web client, so an item id that names no
        // content id gets no link at all.
        assert_eq!(playback_hrefs(&connection, "item-1"), None);
    }

    #[test]
    fn builds_plex_web_app_url_with_opaque_rating_key() {
        assert_eq!(
            playback_hrefs(&connection(MediaServerProvider::Plex), "123"),
            browser(
                "https://app.plex.tv/desktop/#!/server/machine-1/details?key=%2Flibrary%2Fmetadata%2F123"
            )
        );
    }

    #[test]
    fn jellyfin_and_emby_require_external_url() {
        let mut connection = connection(MediaServerProvider::Jellyfin);
        connection.external_url = None;
        assert_eq!(playback_hrefs(&connection, "item-1"), None);
    }

    #[test]
    fn playback_requires_an_active_account_for_the_exact_enabled_connection() {
        let mut connection = connection(MediaServerProvider::Jellyfin);
        let active_accounts = HashSet::from([(
            connection.id.clone(),
            scryer_domain::ExternalAccountProvider::Jellyfin,
        )]);

        assert!(is_eligible_playback_connection(
            &connection,
            &active_accounts
        ));
        connection.enabled = false;
        assert!(!is_eligible_playback_connection(
            &connection,
            &active_accounts
        ));
        connection.enabled = true;
        connection.id = "another-connection".into();
        assert!(!is_eligible_playback_connection(
            &connection,
            &active_accounts
        ));
    }

    #[test]
    fn playback_urls_never_include_connection_credentials() {
        let mut connection = connection(MediaServerProvider::Jellyfin);
        connection.api_key = Some("super-secret-token".into());

        let hrefs = playback_hrefs(&connection, "item-1").expect("playback URL");

        assert!(!hrefs.href.contains("super-secret-token"));
    }
}

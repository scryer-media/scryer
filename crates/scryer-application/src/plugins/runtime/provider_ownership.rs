use std::collections::{HashMap, HashSet};

/// A set of plugins that share one space of provider names. Saved settings
/// name a provider inside a family, so a name has one holder there; the same
/// name in two families is two different providers.
///
/// Archive extractors have none: they are found by installation, never by a
/// name they declare.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ProviderNameFamily {
    Indexer,
    DownloadClient,
    Subtitle,
    Notification,
    ListProvider,
}

impl ProviderNameFamily {
    /// The family of a stored or declared plugin type.
    fn of_plugin_type(plugin_type: &str) -> Option<Self> {
        if is_indexer_plugin_type(plugin_type) {
            return Some(Self::Indexer);
        }
        match plugin_type {
            "download_client" => Some(Self::DownloadClient),
            "subtitle_provider" => Some(Self::Subtitle),
            "notification" => Some(Self::Notification),
            "list_provider" => Some(Self::ListProvider),
            _ => None,
        }
    }

    /// Whether the host itself answers for this name, whatever is installed.
    fn host_reserves(self, name: &str) -> bool {
        match self {
            Self::DownloadClient => crate::NATIVE_DOWNLOAD_CLIENT_TYPES.contains(&name),
            Self::Indexer => is_reserved_first_party_provider(name),
            Self::Subtitle | Self::Notification | Self::ListProvider => false,
        }
    }
}

/// Who goes first when two installations claim one name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ProviderClaimRank {
    /// Shipped with the host.
    Builtin,
    /// Installed from the plugin catalog, whose entries are reviewed.
    Catalog,
    /// Installed from a repository or uploaded by the operator.
    Manual,
}

impl ProviderClaimRank {
    fn of(installation: &PluginInstallation) -> Self {
        if installation.is_builtin {
            return Self::Builtin;
        }
        match installation.source_kind {
            PluginSourceKind::Bundled => Self::Builtin,
            PluginSourceKind::Downloaded | PluginSourceKind::Community => Self::Catalog,
            PluginSourceKind::Manual => Self::Manual,
        }
    }

    /// Whether this claimant's own name wins over an alias another plugin
    /// declares. Catalog plugins do this on purpose: a dedicated plugin takes
    /// over a name an older or more general one still lists as an alias.
    fn name_beats_alias(self) -> bool {
        match self {
            Self::Builtin | Self::Catalog => true,
            Self::Manual => false,
        }
    }
}

struct ProviderClaim {
    plugin_id: String,
    family: ProviderNameFamily,
    name: String,
    aliases: Vec<String>,
    rank: ProviderClaimRank,
    installed_at: Option<chrono::DateTime<Utc>>,
}

impl ProviderClaim {
    fn of_installation(installation: &PluginInstallation) -> Option<Self> {
        Some(Self {
            plugin_id: installation.plugin_id.clone(),
            family: ProviderNameFamily::of_plugin_type(&installation.plugin_type)?,
            name: normalize_provider_key(&installation.provider_type),
            // A row without a readable descriptor cannot run, and still holds
            // its name.
            aliases: parse_persisted_plugin_descriptor(installation)
                .map(|descriptor| normalized_provider_aliases(&descriptor))
                .unwrap_or_default(),
            rank: ProviderClaimRank::of(installation),
            installed_at: Some(installation.installed_at),
        })
    }
}

fn normalized_provider_aliases(descriptor: &PluginDescriptor) -> Vec<String> {
    descriptor
        .provider_aliases()
        .iter()
        .map(|alias| normalize_provider_key(alias))
        .filter(|alias| !alias.is_empty())
        .collect()
}

type ProviderNameKey = (ProviderNameFamily, String);

/// Which installation holds each provider name and alias.
///
/// A disabled installation holds its name like an enabled one: its saved
/// settings are still there to come back to.
#[derive(Default)]
struct ProviderOwnership {
    names: HashMap<ProviderNameKey, String>,
    aliases: HashMap<ProviderNameKey, String>,
    /// Plugin ids whose provider name belongs to another installation.
    held: HashSet<String>,
}

impl ProviderOwnership {
    /// Settle every claim: built-ins first, then catalog plugins, then the
    /// earliest installed.
    fn resolve(mut claims: Vec<ProviderClaim>) -> Self {
        claims.sort_by(|left, right| {
            (left.rank, left.installed_at, &left.plugin_id).cmp(&(
                right.rank,
                right.installed_at,
                &right.plugin_id,
            ))
        });
        let mut ownership = Self::default();
        for claim in claims {
            let key = (claim.family, claim.name.clone());
            let taken = claim.rank != ProviderClaimRank::Builtin
                && ownership.name_is_taken(&claim.plugin_id, claim.rank, &key);
            if taken {
                ownership.held.insert(claim.plugin_id);
                continue;
            }
            ownership
                .names
                .entry(key)
                .or_insert_with(|| claim.plugin_id.clone());
            for alias in claim.aliases {
                ownership
                    .aliases
                    .entry((claim.family, alias))
                    .or_insert_with(|| claim.plugin_id.clone());
            }
        }
        ownership
    }

    /// Whether `plugin_id` may not answer to a provider name.
    fn name_is_taken(
        &self,
        plugin_id: &str,
        rank: ProviderClaimRank,
        key: &ProviderNameKey,
    ) -> bool {
        // A reserved indexer type is refused at install with its own reason;
        // rows from before that rule are left as they are.
        if key.0 == ProviderNameFamily::DownloadClient && key.0.host_reserves(&key.1) {
            return true;
        }
        if let Some(owner) = self.names.get(key) {
            return owner != plugin_id;
        }
        !rank.name_beats_alias()
            && self
                .aliases
                .get(key)
                .is_some_and(|owner| owner != plugin_id)
    }

    fn alias_is_taken(&self, plugin_id: &str, family: ProviderNameFamily, alias: &str) -> bool {
        let key = (family, normalize_provider_key(alias));
        key.0.host_reserves(&key.1)
            || self.names.get(&key).is_some_and(|owner| owner != plugin_id)
            || self
                .aliases
                .get(&key)
                .is_some_and(|owner| owner != plugin_id)
    }

    fn holds(&self, plugin_id: &str) -> bool {
        self.held.contains(plugin_id)
    }

    /// Take the aliases that belong to another plugin off a plugin about to
    /// run.
    fn drop_taken_aliases(&self, descriptor: &mut PluginDescriptor) {
        let Some(family) = ProviderNameFamily::of_plugin_type(descriptor.plugin_type()) else {
            return;
        };
        let plugin_id = descriptor.id.clone();
        let aliases = provider_aliases_mut(descriptor);
        let declared = aliases.len();
        aliases.retain(|alias| !self.alias_is_taken(&plugin_id, family, alias));
        let dropped = declared - aliases.len();
        if dropped > 0 {
            warn!(
                plugin_id = plugin_id.as_str(),
                dropped, "plugin runs without provider aliases that belong to another plugin"
            );
        }
    }
}

fn provider_aliases_mut(descriptor: &mut PluginDescriptor) -> &mut Vec<String> {
    match &mut descriptor.provider {
        ProviderDescriptor::Indexer(provider) => &mut provider.provider_aliases,
        ProviderDescriptor::DownloadClient(provider) => &mut provider.provider_aliases,
        ProviderDescriptor::Notification(provider) => &mut provider.provider_aliases,
        ProviderDescriptor::Subtitle(provider) => &mut provider.provider_aliases,
        ProviderDescriptor::ArchiveExtractor(provider) => &mut provider.provider_aliases,
        ProviderDescriptor::ListProvider(provider) => &mut provider.provider_aliases,
    }
}

impl AppUseCase {
    /// Claims of the built-ins the host ships, whether or not a row for them
    /// has been seeded yet. A built-in's plugin id is its provider type, which
    /// is what lets a catalog build of the same plugin take its place.
    fn host_builtin_claims(&self) -> Vec<ProviderClaim> {
        let integrations = &self.services.integrations;
        let mut shipped = Vec::new();
        if let Some(provider) = integrations.plugin_provider.available() {
            shipped.extend(
                provider
                    .builtin_provider_types()
                    .into_iter()
                    .map(|name| (LEGACY_INDEXER_PLUGIN_TYPE, name)),
            );
        }
        if let Some(provider) = integrations.subtitle_plugin_provider.available() {
            shipped.extend(
                provider
                    .builtin_provider_types()
                    .into_iter()
                    .map(|name| ("subtitle_provider", name)),
            );
        }
        if let Some(provider) = integrations.download_client_plugin_provider.available() {
            shipped.extend(
                provider
                    .builtin_provider_types()
                    .into_iter()
                    .map(|name| ("download_client", name)),
            );
        }
        if let Some(provider) = self.services.notifications.notification_provider() {
            shipped.extend(
                provider
                    .builtin_provider_types()
                    .into_iter()
                    .map(|name| ("notification", name)),
            );
        }
        shipped
            .into_iter()
            .filter_map(|(plugin_type, name)| {
                let name = normalize_provider_key(&name);
                Some(ProviderClaim {
                    family: ProviderNameFamily::of_plugin_type(plugin_type)?,
                    aliases: self
                        .host_builtin_descriptor(plugin_type, &name)
                        .map(|descriptor| normalized_provider_aliases(&descriptor))
                        .unwrap_or_default(),
                    plugin_id: name.clone(),
                    name,
                    rank: ProviderClaimRank::Builtin,
                    installed_at: None,
                })
            })
            .collect()
    }

    fn provider_ownership(&self, installations: &[PluginInstallation]) -> ProviderOwnership {
        let mut claims = self.host_builtin_claims();
        claims.extend(installations.iter().filter_map(ProviderClaim::of_installation));
        ProviderOwnership::resolve(claims)
    }

    async fn current_provider_ownership(&self) -> AppResult<ProviderOwnership> {
        let installations = self
            .services
            .customization
            .plugin_installations
            .list_plugin_installations()
            .await?;
        Ok(self.provider_ownership(&installations))
    }

    /// Refuse a plugin whose provider name belongs to another installation, a
    /// built-in or a native client.
    ///
    /// Everything saved for a provider is saved under its name: connection
    /// settings, credentials and members' accounts. Every path that puts a
    /// plugin into service asks here before it writes anything.
    async fn ensure_provider_name_available(
        &self,
        plugin_id: &str,
        plugin_type: &str,
        provider_type: &str,
        source_kind: PluginSourceKind,
    ) -> AppResult<()> {
        let Some(family) = ProviderNameFamily::of_plugin_type(plugin_type) else {
            return Ok(());
        };
        let rank = match source_kind {
            PluginSourceKind::Bundled => return Ok(()),
            PluginSourceKind::Downloaded | PluginSourceKind::Community => {
                ProviderClaimRank::Catalog
            }
            PluginSourceKind::Manual => ProviderClaimRank::Manual,
        };
        let key = (family, normalize_provider_key(provider_type));
        if self
            .current_provider_ownership()
            .await?
            .name_is_taken(plugin_id, rank, &key)
        {
            return Err(AppError::validation_refused(
                crate::PluginReason::ProviderNameTaken,
                PluginBlocker::ProviderNameTaken.sentence(),
            ));
        }
        Ok(())
    }

    /// Whether what runs and what is saved under this installation's provider
    /// name is its own. A plugin held back from a name another one holds must
    /// not take that one's runtime or settings with it when it leaves.
    async fn installation_holds_provider_name(
        &self,
        installation: &PluginInstallation,
    ) -> AppResult<bool> {
        let mut installations = self
            .services
            .customization
            .plugin_installations
            .list_plugin_installations()
            .await?;
        installations.retain(|other| other.plugin_id != installation.plugin_id);
        installations.push(installation.clone());
        Ok(!self
            .provider_ownership(&installations)
            .holds(&installation.plugin_id))
    }
}

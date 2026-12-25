use crate::types::library::*;

impl From<scryer_application::HeldSourcesReason> for HeldImportSourcesReasonValue {
    fn from(value: scryer_application::HeldSourcesReason) -> Self {
        use scryer_application::HeldSourcesReason as Reason;
        match value {
            Reason::SubtitlesPending => Self::SubtitlesPending,
            Reason::SourceCleanupIncomplete => Self::SourceCleanupIncomplete,
            Reason::Unknown => Self::Unknown,
            Reason::ArchiveExtractionFailed => Self::ArchiveExtractionFailed,
        }
    }
}

impl From<scryer_application::HeldDownloadClientPolicy> for HeldDownloadClientPolicyValue {
    fn from(value: scryer_application::HeldDownloadClientPolicy) -> Self {
        use scryer_application::HeldDownloadClientPolicy as Policy;
        match value {
            Policy::Removes => Self::Removes,
            Policy::RemovesAfterSeeding => Self::RemovesAfterSeeding,
            Policy::Keeps => Self::Keeps,
            Policy::Unknown => Self::Unknown,
        }
    }
}

impl From<scryer_application::HeldSourcesSettlement> for HeldImportSourcesSettlementValue {
    fn from(value: scryer_application::HeldSourcesSettlement) -> Self {
        use scryer_application::HeldSourcesSettlement as Settlement;
        match value {
            Settlement::Imported => Self::Imported,
            Settlement::AwaitingImport => Self::AwaitingImport,
            Settlement::Unchanged => Self::Unchanged,
            Settlement::Untracked => Self::Untracked,
            Settlement::NotSettled => Self::NotSettled,
            Settlement::Unproven => Self::Unproven,
        }
    }
}

impl From<scryer_application::HeldWorkspacePreserved> for HeldWorkspacePreservedValue {
    fn from(value: scryer_application::HeldWorkspacePreserved) -> Self {
        use scryer_application::HeldWorkspacePreserved as Preserved;
        match value {
            Preserved::NotOwned => Self::NotOwned,
            Preserved::Unsafe => Self::Unsafe,
            Preserved::HoldsUnimportedVideo => Self::HoldsUnimportedVideo,
            Preserved::InUse => Self::InUse,
            Preserved::Unverified => Self::Unverified,
            Preserved::RemovalFailed => Self::RemovalFailed,
            Preserved::DownloadNotImported => Self::DownloadNotImported,
        }
    }
}

impl From<scryer_application::HeldSourcesRelease> for HeldImportSourcesReleasedPayload {
    fn from(value: scryer_application::HeldSourcesRelease) -> Self {
        Self {
            workspace_removed: value.workspace_removed(),
            workspaces_removed: i32::try_from(value.workspaces_removed).unwrap_or(i32::MAX),
            import_id: value.import_id.into(),
            released_import_ids: value
                .released_import_ids
                .into_iter()
                .map(Into::into)
                .collect(),
            settlement: value.settlement.into(),
            client_policy: value.client_policy.into(),
            preserved_workspace_reasons: value
                .preserved_workspaces
                .into_iter()
                .map(Into::into)
                .collect(),
            workspace_lookup_incomplete: value.workspace_lookup_incomplete,
        }
    }
}

impl From<scryer_application::HeldSourcesReleaseOffer> for HeldImportSourcesPayload {
    fn from(value: scryer_application::HeldSourcesReleaseOffer) -> Self {
        Self {
            import_id: value.import_id.into(),
            import_ids: value.import_ids.into_iter().map(Into::into).collect(),
            title_names: value.title_names,
            reason: value.reason.into(),
            client_policy: value.client_policy.into(),
        }
    }
}

impl ExternalIdInput {
    /// Convert to the domain id, preserving the caller-supplied entity kind.
    ///
    /// Dropping `kind` here would hand the title store a wildcard id: a movie
    /// id whose source/value already exists on a series would resolve to that
    /// series instead of creating a distinct title, and the input would read
    /// back with a null kind.
    pub fn into_domain(self) -> scryer_domain::ExternalId {
        match self.kind {
            Some(kind) => scryer_domain::ExternalId::with_kind(self.source, kind, self.value),
            None => scryer_domain::ExternalId::new(self.source, self.value),
        }
    }
}

impl TitleArtworkKindValue {
    pub fn into_application(self) -> scryer_application::TitleImageKind {
        match self {
            Self::Poster => scryer_application::TitleImageKind::Poster,
            Self::Background => scryer_application::TitleImageKind::Fanart,
        }
    }

    pub fn from_application(kind: scryer_application::TitleImageKind) -> Self {
        match kind {
            scryer_application::TitleImageKind::Poster => Self::Poster,
            scryer_application::TitleImageKind::Fanart => Self::Background,
        }
    }
}

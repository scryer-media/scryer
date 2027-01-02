//! Refusal reasons for poster overlays and Plex list collections. A code
//! names the condition, never the wording, and a released code is never
//! renamed, reused or repurposed.

crate::reason_codes! {
    /// Why poster overlay work is refused, skipped or failed.
    pub enum OverlayReason {
        /// Poster overlays are not wired into this assembly.
        Unavailable => "OVERLAY_UNAVAILABLE",
        /// The reconcile interval is shorter than the minimum.
        ReconcileIntervalTooShort => "OVERLAY_RECONCILE_INTERVAL_TOO_SHORT",
        /// A template was saved without a name.
        TemplateNameEmpty => "OVERLAY_TEMPLATE_NAME_EMPTY",
        /// A template breaks the template contract.
        TemplateInvalid => "OVERLAY_TEMPLATE_INVALID",
        /// A preview named a facet other than movie, series or anime.
        PreviewFacetUnknown => "OVERLAY_PREVIEW_FACET_UNKNOWN",
        /// A preview's sample values hold an unknown token or an oversized value.
        PreviewSampleInvalid => "OVERLAY_PREVIEW_SAMPLE_INVALID",
        /// Poster push was switched for a connection whose server type cannot
        /// receive posters.
        PushProviderUnsupported => "OVERLAY_PUSH_PROVIDER_UNSUPPORTED",
        /// A media server refused a pushed poster because it does not take the
        /// image format (HTTP 415). The push steps to the next format.
        PushFormatUnsupported => "OVERLAY_PUSH_FORMAT_UNSUPPORTED",
        /// A poster copy stayed above the push size ceiling after every downscale.
        PushImageTooLarge => "OVERLAY_PUSH_IMAGE_TOO_LARGE",
        /// Plex collections are not wired into this assembly.
        PlexCollectionsUnavailable => "OVERLAY_PLEX_COLLECTIONS_UNAVAILABLE",
        /// Only public lists can be mirrored into Plex.
        CollectionListNotPublic => "OVERLAY_COLLECTION_LIST_NOT_PUBLIC",
        /// The list is not shown in Plex as a collection.
        CollectionNotShown => "OVERLAY_COLLECTION_NOT_SHOWN",
        /// The list's provider has no lists shown in Plex.
        CollectionProviderNotShown => "OVERLAY_COLLECTION_PROVIDER_NOT_SHOWN",
        /// A collection poster colour is not `#rrggbb`.
        CollectionColourInvalid => "OVERLAY_COLLECTION_COLOUR_INVALID",
        /// A collection poster label is longer than allowed.
        CollectionTextTooLong => "OVERLAY_COLLECTION_TEXT_TOO_LONG",
        /// An uploaded collection logo is larger than allowed.
        CollectionLogoTooLarge => "OVERLAY_COLLECTION_LOGO_TOO_LARGE",
        /// An uploaded collection logo is not a PNG, JPEG or WebP image.
        CollectionLogoUnsupported => "OVERLAY_COLLECTION_LOGO_UNSUPPORTED",
        /// A collection poster's logo source is not provider, custom or none.
        CollectionLogoSourceUnknown => "OVERLAY_COLLECTION_LOGO_SOURCE_UNKNOWN",
        /// A season or episode shows no image to draw a countdown badge on.
        ItemArtworkMissing => "OVERLAY_ITEM_ARTWORK_MISSING",
        /// The media server cannot take an image for this kind of item, such as a
        /// Silo episode, so it gets no countdown badge.
        ItemArtworkUnsupported => "OVERLAY_ITEM_ARTWORK_UNSUPPORTED",
        /// A season or episode image is larger than its server takes back in an
        /// upload, so it could not be restored and gets no countdown badge.
        ItemArtworkTooLarge => "OVERLAY_ITEM_ARTWORK_TOO_LARGE",
        /// A season or episode shows a badge Scryer drew, and no captured original
        /// is kept to put back.
        ItemOriginalUnavailable => "OVERLAY_ITEM_ORIGINAL_UNAVAILABLE",
        /// After an upload whose outcome is unknown, the server shows an image that
        /// is neither Scryer's nor the captured original. The original is kept and
        /// nothing is uploaded or put back.
        OriginalUncertain => "OVERLAY_ORIGINAL_UNCERTAIN",
        /// The poster a media server shows for a title after Scryer's upload cannot
        /// be read, so Scryer cannot tell whether it is still its own and neither
        /// uploads over it nor puts anything back.
        ServerPosterUnreadable => "OVERLAY_SERVER_POSTER_UNREADABLE",
        /// Episode overlays were switched on for a library whose facet has no
        /// episodes, such as a movie library.
        EpisodeOverlaysFacetUnsupported => "OVERLAY_EPISODE_FACET_UNSUPPORTED",
        /// An episode's upstream still could not be fetched, decoded or stored as
        /// its master, and the failure named no reason of its own. It is tried
        /// again later.
        EpisodeStillFetchFailed => "OVERLAY_EPISODE_STILL_FETCH_FAILED",
        /// An episode's stored master or overlay is missing, so nothing is drawn on
        /// it or pushed for it. It is tried again on a later pass.
        EpisodeMasterUnavailable => "OVERLAY_EPISODE_MASTER_UNAVAILABLE",
        /// A poster template was chosen where an episode template belongs, or the
        /// other way round, or a template was saved as a shape it does not have.
        TemplateShapeMismatch => "OVERLAY_TEMPLATE_SHAPE_MISMATCH",
        /// A default poster or episode template was asked to be deleted. It can be
        /// edited and started again from the shipped one, but always exists.
        TemplateDefaultUndeletable => "OVERLAY_TEMPLATE_DEFAULT_UNDELETABLE",
        /// The library named for overlays does not exist.
        LibraryNotFound => "OVERLAY_LIBRARY_NOT_FOUND",
        /// The overlay template named does not exist.
        TemplateNotFound => "OVERLAY_TEMPLATE_NOT_FOUND",
        /// The media server connection named for poster push does not exist.
        PushConnectionNotFound => "OVERLAY_PUSH_CONNECTION_NOT_FOUND",
        /// The list named for a Plex collection does not exist.
        CollectionListNotFound => "OVERLAY_COLLECTION_LIST_NOT_FOUND",
    }
}

/// Where a template or preview sample went wrong, carried beside
/// [`OverlayReason::TemplateInvalid`] and [`OverlayReason::PreviewSampleInvalid`] as their own
/// extensions. Each is present only when the refusal knows it.
pub mod facts {
    /// The 1-based line in the template SVG.
    pub const LINE: &str = "line";
    /// The 1-based column in the template SVG.
    pub const COLUMN: &str = "column";
    /// The element the problem is on, without angle brackets.
    pub const ELEMENT: &str = "element";
    /// The attribute the problem is on.
    pub const ATTRIBUTE: &str = "attribute";
    /// The value that was refused, as written.
    pub const VALUE: &str = "value";
    /// The template field, or preview sample field, the problem is about.
    pub const FIELD: &str = "field";

    /// Every fact key.
    pub const ALL: &[&str] = &[LINE, COLUMN, ELEMENT, ATTRIBUTE, VALUE, FIELD];
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::OverlayReason;

    #[test]
    fn reasons_are_distinct_area_prefixed_screaming_snake() {
        let mut distinct = std::collections::BTreeSet::new();
        for code in OverlayReason::CODES {
            assert!(distinct.insert(*code), "duplicate reason {code}");
            assert!(code.starts_with("OVERLAY_"), "{code}");
            assert!(
                code.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                "{code}"
            );
        }
    }
}

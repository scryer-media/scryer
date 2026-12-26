//! Reasons of sharing one film file between a series and a movie title.

crate::reason_codes! {
    /// Why a film file was not linked, followed or deleted across its two titles.
    pub enum FilmLinkReason {
        /// The movie title is not the film this series movie names.
        NotSameFilm => "FILM_LINK_NOT_SAME_FILM",
        /// The movie title or the series movie is already paired with another film entry.
        AlreadyPaired => "FILM_LINK_ALREADY_PAIRED",
        /// Both sides hold their own, different file, so there is nothing to link without replacing one.
        BothSidesHaveFiles => "FILM_LINK_BOTH_SIDES_HAVE_FILES",
        /// A side holds more than one file for the film, so the file to share is not clear.
        AmbiguousFiles => "FILM_LINK_AMBIGUOUS_FILES",
        /// The two titles live on different volumes, where a hard link cannot be made.
        CrossVolume => "FILM_LINK_CROSS_VOLUME",
        /// The filesystem holding the titles has no hard links.
        NotSupported => "FILM_LINK_NOT_SUPPORTED",
        /// A hard link was made but did not read back as the same file, and was removed.
        Unverifiable => "FILM_LINK_UNVERIFIABLE",
        /// Another file already holds the name the link would take.
        DestinationOccupied => "FILM_LINK_DESTINATION_OCCUPIED",
        /// The hard link could not be placed.
        PlacementFailed => "FILM_LINK_PLACEMENT_FAILED",
        /// The link was placed on disk but its file record could not be written.
        RecordFailed => "FILM_LINK_RECORD_FAILED",
        /// The other title's profile did not take the new file, so it kept its own.
        OtherSideDeclined => "FILM_LINK_OTHER_SIDE_DECLINED",
        /// The other title's facet is turned off, so its file was left as it was.
        FacetDisabled => "FILM_LINK_FACET_DISABLED",
        /// One title was moved to another volume, so the two no longer share a file.
        MovedAcrossVolumes => "FILM_LINK_MOVED_ACROSS_VOLUMES",
        /// The two names no longer hold the same file.
        NotShared => "FILM_LINK_NOT_SHARED",
        /// Deleting a linked file or title with its files needs a choice of which names go.
        DeleteChoiceRequired => "FILM_LINK_DELETE_CHOICE_REQUIRED",
        /// A file-only delete named a film file another title shares; which names
        /// go is a choice the caller has no way to make there.
        FileOnlyDeleteSharedFile => "FILM_LINK_FILE_ONLY_DELETE_SHARED_FILE",
        /// Deleting both names needs the delete permission on the other title too.
        DeleteOtherPermissionDenied => "FILM_LINK_DELETE_OTHER_PERMISSION_DENIED",
        /// The first removal was done, but the other title's file was kept.
        SecondDeleteFailed => "FILM_LINK_SECOND_DELETE_FAILED",
        /// The other title was being deleted, moved or changed, so the follow was skipped.
        OtherTitleBusy => "FILM_LINK_OTHER_TITLE_BUSY",
        /// Whether the two names hold one file could not be read.
        SharingUnknown => "FILM_LINK_SHARING_UNKNOWN",
        /// The actor lacks a permission the film link needs.
        PermissionDenied => "FILM_LINK_PERMISSION_DENIED",
        /// A title, file or series movie of the pair no longer exists.
        NotFound => "FILM_LINK_NOT_FOUND",
        /// The film link stopped on an unexpected failure, such as a database error.
        UnexpectedFailure => "FILM_LINK_UNEXPECTED_FAILURE",
    }
}

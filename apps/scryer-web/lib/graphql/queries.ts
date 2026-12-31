import {
  MEDIA_ANALYSIS_FIELDS,
  MEDIA_DISC_FIELDS,
} from "../types/media-analysis.ts";

export const DISCOVERY_ITEM_FIELDS = `
    id
    targetKey
    targetKind
    resolved
    resolvedTitleId
    displayTitle
    originalTitle
    sortTitle
    year
    posterUrl
    backgroundUrl
    overview
    contentType
    isAdult
    canonicalTags {
      key
      category
      name
      confidence
      sources
      sourceTagKeys
      isAdult
      isSpoiler
    }
    rating
    externalIds {
      source
      kind
      id
      key
    }
    statusTags
    sourceTags
    sources
    bestSource
    relationTypes
    relationSubtypes
    sourceCount
    edgeCount
    relationCount
    sourceSubjectCount
    rankScore
    matchedSubjectTitles
    matchedSubjectCount
    tmdbCollectionId
    tmdbCollectionName
    ownedInInput
    facetTerms
    contextTerms
    studioSlug
    personIds`;

const DISCOVERY_ITEM_DETAIL_FIELDS = `${DISCOVERY_ITEM_FIELDS}
    externalRatings {
      source
      value
      score
      normalized
      votes
      url
    }`;

const DISCOVERY_HOME_CARD_FIELDS = `
    id
    targetKey
    targetKind
    displayTitle
    originalTitle
    sortTitle
    year
    posterUrl
    contentType
    isAdult
    ownedInInput`;

const DISCOVERY_HOME_HERO_FIELDS = `${DISCOVERY_HOME_CARD_FIELDS}
    backgroundUrl
    overview
    rating
    ratingSources
    externalRatings {
      source
      value
      score
      normalized
      votes
      url
    }
    genreTags {
      key
      category
      name
      confidence
      sources
      sourceTagKeys
      isAdult
      isSpoiler
    }
    matchedSubjectCount`;

export const DISCOVERY_SECTION_FIELDS = `
    sectionId
    kind
    title
    labelKey
    seed {
      title
      facet
    }
    surface
    totalCount
    items {
${DISCOVERY_ITEM_FIELDS}
    }`;

const DISCOVERY_HOME_SECTION_FIELDS = `
    sectionId
    kind
    title
    labelKey
    seed {
      title
      facet
    }
    surface
    totalCount
    items {
${DISCOVERY_HOME_CARD_FIELDS}
    topReason
    }`;

export const discoveryHomeCardsQuery = `query DiscoveryHomeCards($input: DiscoveryHomeInput) {
  discoveryHomeCards(input: $input) {
    canViewPersonalized
    status {
      pendingContextChangeCount
    }
    heroItem {
${DISCOVERY_HOME_HERO_FIELDS}
    }
    publicSections {
${DISCOVERY_HOME_SECTION_FIELDS}
    }
    personalizedSections {
${DISCOVERY_HOME_SECTION_FIELDS}
    }
    completeCollection {
${DISCOVERY_HOME_SECTION_FIELDS}
    }
    browseLabels {
      family
      labelKey
      sectionId
      title
      itemCount
    }
  }
}`;

export const discoveryHomeFilterOptionsQuery = `query DiscoveryHomeFilterOptions($input: DiscoveryHomeFilterOptionsInput) {
  discoveryHomeFilterOptions(input: $input) {
    genres { key name }
    themes { key name }
    studioSlugs
  }
}`;

/** Stored values one Discover value condition can pick from. */
export const discoveryValueOptionsQuery = `query DiscoveryValueOptions(
  $field: DiscoveryValueFieldValue!,
  $input: DiscoveryHomeFilterOptionsInput
) {
  discoveryValueOptions(field: $field, input: $input)
}`;

export const discoveryItemsQuery = `query DiscoveryItems($input: DiscoveryItemsInput) {
  discoveryItems(input: $input) {
    totalCount
    canViewPersonalized
    items {
${DISCOVERY_ITEM_FIELDS}
    }
  }
}`;

export const discoverySectionPageQuery = `query DiscoverySectionPage($input: DiscoveryItemsInput) {
  discoveryItems(input: $input) {
    totalCount
    canViewPersonalized
    section {
${DISCOVERY_HOME_SECTION_FIELDS}
      generationIds
    }
  }
}`;

export const discoveryItemDetailQuery = `query DiscoveryItemDetail($input: DiscoveryItemDetailInput!) {
  discoveryItemDetail(input: $input) {
${DISCOVERY_ITEM_DETAIL_FIELDS}
  }
}`;

/** What the featured panel shows beyond a card, for a card that takes it over. */
export const discoveryItemHeroQuery = `query DiscoveryItemHero($input: DiscoveryItemDetailInput!) {
  discoveryItemDetail(input: $input) {
    targetKey
    backgroundUrl
    overview
    rating
    ratingSources
    externalRatings {
      source
      value
      score
      normalized
      votes
      url
    }
    canonicalTags {
      key
      category
      name
      confidence
      sources
      sourceTagKeys
      isAdult
      isSpoiler
    }
    matchedSubjectCount
  }
}`;

export const myDismissedDiscoveryItemsQuery = `query MyDismissedDiscoveryItems($limit: Int, $offset: Int) {
  myDismissedDiscoveryItems(limit: $limit, offset: $offset) {
    totalCount
    items {
      targetKey
      facet
      displayTitle
      year
    }
  }
}`;

const CATALOG_DISCOVERY_ITEM_FIELDS = `
    id
    targetKey
    targetKind
    resolved
    resolvedTitleId
    displayTitle
    originalTitle
    sortTitle
    year
    posterUrl
    backgroundUrl
    contentType
    isAdult
    canonicalTags {
      key
      category
      name
      confidence
      sources
      sourceTagKeys
      isAdult
      isSpoiler
    }
    externalIds {
      source
      kind
      id
      key
    }
    statusTags
    sourceTags
    rankScore
    ownedInInput`;

export const catalogDiscoveryQuery = `query CatalogDiscovery($input: CatalogDiscoveryInput!) {
  catalogDiscovery(input: $input) {
    canViewPersonalized
    groups {
      id
      kind
      surface
      labelValue
      labelKey
      totalCount
      items {
${CATALOG_DISCOVERY_ITEM_FIELDS}
      }
    }
  }
}`;

const TITLE_CANONICAL_TAG_FIELDS = `
      key
      category
      name
      confidence
      sources
      sourceTagKeys
      isAdult
      isSpoiler`;

const TITLE_RATING_SUMMARY_FIELDS = `
      rating
      ratingSources
      externalRatings {
        source
        value
        score
        normalized
        votes
        url
      }`;

/**
 * Credit kinds the metadata provider uses for on-screen performers. Crew kinds
 * (`director`, `writer`, `creator`, `composer`) are cached server-side but have
 * no UI yet, so the overview asks for exactly these.
 */
export const TITLE_CAST_CREDIT_KINDS = ["actor", "voice_actor"] as const;

/**
 * Credits fetched per title — the server's clamp. The overview splits these
 * into an original-cast rail and a dub rail (anime carries a Japanese and an
 * English voice actor per character), so fetching only one rail's worth would
 * starve whichever cast sorted second.
 */
export const TITLE_CAST_CREDIT_LIMIT = 50;

/**
 * Cast for the overview rails. The server does the kind filtering and
 * billing-order sort; the language split and per-rail cap happen client-side in
 * lib/utils/title-cast.
 */
const TITLE_CAST_CREDIT_FIELDS = `
      kind
      personName
      personOriginalName
      personImageUrl
      character
      language
      billingOrder
      episodeCount`;

const TITLE_CAST_CREDIT_SELECTION = `
    credits(kinds: [${TITLE_CAST_CREDIT_KINDS.map((kind) => `"${kind}"`).join(", ")}], limit: ${TITLE_CAST_CREDIT_LIMIT}) {${TITLE_CAST_CREDIT_FIELDS}
    }`;

export const PROVIDER_CONFIG_VALUE_FIELDS = `
    key
    label
    fieldType
    required
    defaultValue
    valueSource
    role
    hostBinding
    options { value label }
    helpText
    value {
      __typename
      ... on StringConfigValuePayload { stringValue: value }
      ... on BoolConfigValuePayload { boolValue: value }
      ... on IntConfigValuePayload { intValue: value }
      ... on FloatConfigValuePayload { floatValue: value }
      ... on SecretConfigValuePayload { stored }
    }`;

const SERIES_SIDE_PANEL_MOVIE_LINK_FIELDS = `
      id
      narrativeOrder
      afterSeason
      beforeSeason
      linkedEpisodeId
      continuityStatus
      movieForm
      signalSummary
      monitoringOverride
      metadataActive
      monitored
      tags
      movie {
        id
        title
        slug
        year
        overview
        posterUrl
        runtimeMinutes
        contentStatus
        imdbId
        tvdbId
        tmdbId
        malId
        anidbId
        ratings {${TITLE_RATING_SUMMARY_FIELDS}
        }
      }`;

const SERIES_SIDE_PANEL_EPISODE_ROW_FIELDS = `
      id
      titleId
      collectionId
      episodeType
      episodeNumber
      seasonNumber
      episodeLabel
      title
      sizeBytes
      airDate
      durationSeconds
      isFiller
      isRecap
      absoluteNumber
      layoutSeasonNumber
      layoutEpisodeNumber
      layoutSeasonName
      monitored
      mediaAvailability {
        state
        primaryQualityLabel
      }
      createdAt`;

const MOVIE_SIDE_PANEL_COLLECTION_FIELDS = `
      id
      titleId
      collectionType
      collectionIndex
      label
      orderedPath
      createdAt`;

const SERIES_SIDE_PANEL_COLLECTION_FIELDS = `
      id
      titleId
      collectionType
      collectionIndex
      label
      orderedPath
      narrativeOrder
      sizeBytes
      fileSizeBytes
      firstEpisodeNumber
      lastEpisodeNumber
      monitored
      episodesOwned
      episodesMonitored
      episodesTotal
      episodesOnDisk
      episodesExpected
      episodeRecordsTotal
      createdAt`;

export const TITLE_MEDIA_FILE_FIELDS = `
      analysis { ${MEDIA_ANALYSIS_FIELDS} }
      analysisAttempt {
        revision attemptedAt succeeded
        report { status bytesRead seeks elapsedMs budgetExhausted warnings { code message dvdNavigation streamId offset } }
        disc { ${MEDIA_DISC_FIELDS} }
      }
      id
      titleId
      episodeId
      seriesMovieLinkIds
      role
      filePath
      sizeBytes
      qualityLabel
      scanStatus
      qualityProfile { key isMain qualityProfileName titleHasMultipleQualityProfiles }
      createdAt
      videoCodec
      videoWidth
      videoHeight
      videoBitrateKbps
      videoBitDepth
      videoHdrFormat
      videoFrameRate
      videoProfile
      audioCodec
      audioChannels
      audioBitrateKbps
      audioLanguages
      audioStreams {
        profile
        name
        codec
        channels
        language
        inferredLanguage
        bitrateKbps
      }
      subtitleLanguages
      subtitleCodecs
      subtitleStreams {
        codec
        language
        name
        forced
        default
      }
      hasMultiaudio
      durationSeconds
      numChapters
      containerFormat
      sceneName
      releaseGroup
      sourceType
      resolution
      videoCodecParsed
      audioCodecParsed
      acquisitionScore
      scoringLog
      indexerSource
      grabbedReleaseTitle
      grabbedAt
      edition
      originalFilePath
      releaseHash
      releaseListing {
        publishedAt
        ageDaysAtGrab
        thumbsUp
        thumbsDown
        isPasswordProtected
        indexerLanguages
        extra
        capturedAt
      }`;

/**
 * The saved score evaluation is a per-file resolver that re-reads the file,
 * its title, episodes and quality profile to judge freshness. Request it only
 * from the detail queries whose UI shows the score summary, never from the
 * shared file fragment that bulk and maintenance queries reuse.
 */
export const TITLE_MEDIA_FILE_SCORE_FIELDS = `
      currentScoreEvaluation {
        score evaluatedAt needsRefresh timeSensitive rejectionCodes
        entries { code delta kind source origin }
      }`;

/**
 * What an encode was made from, for the media info dialog the detail queries
 * feed. Read with the file's row, but only those queries show it.
 */
export const TITLE_MEDIA_FILE_SOURCE_FIELDS = `
      transcoded
      source { kind filePath sizeBytes qualityLabel resolution videoCodecParsed originalReplaced }`;

const WANTED_ITEM_FIELDS = `
      id
      qualityProfile { key isMain qualityProfileName titleHasMultipleQualityProfiles }
      titleId
      titleName
      libraryId
      libraryName
      librarySlug
      episodeId
      collectionId
      mediaType
      lastSearchAt
      status
      sourceProvider
      currentScore
      convergenceState
      indexersCovered
      indexersRouted
      recencyLane
      mismatchRecoveryEligible
      createdAt
      updatedAt`;

const DOWNLOAD_QUEUE_ITEM_FIELDS = `
    id
    titleId
    episodeId
    titleName
    facet
    isScryerOrigin
    sourceProvider
    clientId
    clientName
    clientType
    state
    displayState
    progressPercent
    supportsPause
    supportsResume
    importTransferPhase
    importTransferBytes
    importTransferTotalBytes
    importTransferStartedAt
    importTransferUpdatedAt
    sizeBytes
    remainingSeconds
    queuedAt
    lastUpdatedAt
    attentionRequired
    attentionReason
    attentionReasonCode
    attentionDeclaredExtent {
      structure
      declaredEnd
      fileLength
      missingBytes
    }
    attentionSourceFault
    passwordFailureCode
    passwordRetryImportId
    heldImportSources {
      importId
      importIds
      titleNames
      reason
      clientPolicy
    }
    downloadClientItemId
    downloadId
    importStatus
    importErrorCode
    importErrorMessage
    importedAt
    deleteStatus
    deleteErrorMessage
    trackedState
    trackedStatus
    trackedStatusMessages
    trackedMatchType
    importActions {
      dismissImportWarning
      resumeImportTracking
      retryImportNow
      manualImportInteractive
      manualImportDirect
      assignTitle
      ignore
      markFailed
    }
    seedingState
    seedRatio
    seedRatioGoal
    seedTimeSeconds
    seedTimeGoalSeconds
    isPrivate
    queueScope {
      __typename
      ... on EpisodeScopePayload {
        episodeId
      }
      ... on EpisodeSetScopePayload {
        episodeIds
      }
      ... on SeriesMovieScopePayload {
        seriesMovieLinkId
      }
      ... on CollectionScopePayload {
        collectionId
      }
      ... on TitleScopePayload {
        wholeTitle
      }
      ... on OrphanScopePayload {
        orphaned
      }
    }`;

const SAME_FILM_PAIRING_FIELDS = `
      tmdbId
      seriesMovieLinkId
      seriesTitleId
      seriesTitleName
      seriesTitleFacet
      movieTitleId
      movieTitleName
      movieTitleFacet`;

/** Pairing fields plus whether the two titles share one file on disk. */
const SAME_FILM_PAIRING_WITH_LINK_FIELDS = `${SAME_FILM_PAIRING_FIELDS}
      fileLink {
        state
        reason
        linkedAt
      }`;

export const filmLinkAddCandidatesQuery = `query FilmLinkAddCandidates($tmdbId: String!, $libraryId: ID!, $rootPath: String!) {
  filmLinkAddCandidates(tmdbId: $tmdbId, libraryId: $libraryId, rootPath: $rootPath) {
    seriesMovieLinkId
    seriesTitleId
    seriesTitleName
    seriesFacet
    sharesVolume
  }
}`;

export const seriesMoviesTrackingFilmQuery = `query SeriesMoviesTrackingFilm($tmdbId: String!) {
  seriesMoviesTrackingFilm(tmdbId: $tmdbId) {${SAME_FILM_PAIRING_FIELDS}
  }
}`;

const MOVIE_SIDE_PANEL_TITLE_FIELDS = `
    id
    name
    facet
    libraryId
    libraryName
    librarySlug
    monitored
    tags: labels
    searchLanguages
    searchAliases
    playbackLinks {
      connectionId
      displayName
      provider
      href
    }
    externalIds {
      source
      value
    }
    year
    overview
    posterUrl
    posterSourceUrl
    backgroundUrl
    backgroundSourceUrl
    sortTitle
    slug
    imdbId
    runtimeMinutes
    canonicalTags {${TITLE_CANONICAL_TAG_FIELDS}
    }
    contentStatus
    language
    firstAired
    network
    studio
    country
    aliases
    metadataLanguage
    metadataLanguageOverride
    effectiveMetadataLanguage
    inheritsMetadataLanguage
    metadataFetchedAt
    minAvailability
    movieAvailability {
      status
      effectiveDate
      estimated
      reason
      market
      minimumAvailability
    }
    qualityProfileId
    qualityProfiles { key isMain qualityProfileId qualityProfileName origin enabled hasTitleChoice }
    requiredAudioLanguagesOverride
    effectiveRequiredAudioLanguages
    inheritsRequiredAudioLanguages
    effectivePreferredAudioLanguages
    inheritsPreferredAudioLanguages
    rootFolderId
    rootFolderPath
    renameEnabled
    monitorType
    useSeasonFolders
    useSeasonFoldersOverride
    effectiveUseSeasonFolders
    inheritsUseSeasonFolders
    monitorSpecials
    interSeasonMovies
    fillerPolicy
    recapPolicy
    createdAt
    collections {${MOVIE_SIDE_PANEL_COLLECTION_FIELDS}
    }
    sameFilmElsewhere {${SAME_FILM_PAIRING_WITH_LINK_FIELDS}
    }
    wantedItems {
      items {${WANTED_ITEM_FIELDS}
      }
    }
    certificationLabel
    ratings {${TITLE_RATING_SUMMARY_FIELDS}
    }${TITLE_CAST_CREDIT_SELECTION}
    mediaFiles {${TITLE_MEDIA_FILE_FIELDS}${TITLE_MEDIA_FILE_SCORE_FIELDS}${TITLE_MEDIA_FILE_SOURCE_FIELDS}
    }`;

const SERIES_SIDE_PANEL_TITLE_FIELDS = `
    id
    sizeBytes
    name
    facet
    libraryId
    librarySlug
    monitored
    tags: labels
    searchLanguages
    searchAliases
    playbackLinks {
      connectionId
      displayName
      provider
      href
    }
    externalIds {
      source
      value
    }
    year
    overview
    posterUrl
    posterSourceUrl
    backgroundUrl
    slug
    canonicalTags {${TITLE_CANONICAL_TAG_FIELDS}
    }
    contentStatus
    metadataLanguage
    metadataLanguageOverride
    effectiveMetadataLanguage
    inheritsMetadataLanguage
    network
    metadataFetchedAt
    qualityProfileId
    qualityProfiles { key isMain qualityProfileId qualityProfileName origin enabled hasTitleChoice }
    qualityTier
    effectiveRequiredAudioLanguages
    inheritsRequiredAudioLanguages
    effectivePreferredAudioLanguages
    inheritsPreferredAudioLanguages
    rootFolderId
    useSeasonFolders
    useSeasonFoldersOverride
    effectiveUseSeasonFolders
    inheritsUseSeasonFolders
    fillerPolicy
    recapPolicy
    releaseNumbering
    libraryNumbering
    communityLayoutAvailable
    effectiveFillerPolicy
    effectiveRecapPolicy
    renameEnabled
    createdAt
    collections {${SERIES_SIDE_PANEL_COLLECTION_FIELDS}
    }
    seriesMovieLinks {${SERIES_SIDE_PANEL_MOVIE_LINK_FIELDS}
    }
    sameFilmElsewhere {${SAME_FILM_PAIRING_WITH_LINK_FIELDS}
    }
    certificationLabel
    ratings {${TITLE_RATING_SUMMARY_FIELDS}
    }${TITLE_CAST_CREDIT_SELECTION}`;

export const TITLE_MUTATION_RESULT_FIELDS = `
    id
    name
    facet
    libraryId
    libraryName
    librarySlug
    monitored
    tags: labels
    externalIds {
      source
      value
    }
    year
    overview
    posterUrl
    posterSourceUrl
    backgroundUrl
    backgroundSourceUrl
    sortTitle
    slug
    imdbId
    runtimeMinutes
    canonicalTags {${TITLE_CANONICAL_TAG_FIELDS}
    }
    contentStatus
    language
    firstAired
    network
    studio
    country
    aliases
    metadataLanguage
    metadataLanguageOverride
    effectiveMetadataLanguage
    inheritsMetadataLanguage
    metadataFetchedAt
    qualityProfileId
    requiredAudioLanguagesOverride
    effectiveRequiredAudioLanguages
    inheritsRequiredAudioLanguages
    rootFolderId
    rootFolderPath
    monitorType
    useSeasonFolders
    useSeasonFoldersOverride
    effectiveUseSeasonFolders
    inheritsUseSeasonFolders
    monitorSpecials
    interSeasonMovies
    fillerPolicy
    recapPolicy
    createdAt`;

const HISTORY_SCORING_FIELDS = `scoring {
  candidateScore previousScore delta decisionCode decidedBy
  entries { code delta kind source origin }
  comparisons { fileId episodeIds previousScore delta }
}`;

const HISTORY_FILE_PLACEMENT_FIELDS = `filePlacements {
  path placement
  linkFallback { cause reason osErrorCode }
}`;

const TITLE_EVENT_FIELDS = `
    ${HISTORY_SCORING_FIELDS}
    ${HISTORY_FILE_PLACEMENT_FIELDS}
    qualityProfile { key isMain qualityProfileName titleHasMultipleQualityProfiles }
    id
    titleId
    episodeId
    collectionId
    eventType
    sourceTitle
    quality
    downloadId
    clientId
    clientName
    failureReason
    failureReasonCode
    importSourceFault
    blocklistReason
    dataJson
    occurredAt
    createdAt`;

const TITLE_RELEASE_BLOCKLIST_FIELDS = `
    id
    releaseName
    errorMessage
    attemptedAt
    markedBadFile
    contentSizeBytes
    fileName`;

const EXTERNAL_SUBTITLE_FIELDS = `
    id
    mediaFileId
    titleId
    episodeId
    sourceKind
    language
    provider
    providerFileId
    filePath
    score
    scorePercent
    hearingImpaired
    forced
    aiTranslated
    machineTranslated
    uploader
    releaseInfo
    synced
    downloadedAt`;

const EXTERNAL_SUBTITLE_BLOCKLIST_FIELDS = `
    id
    mediaFileId
    provider
    providerFileId
    language
    reason
    createdAt`;

const IMPORT_HISTORY_FIELDS = `
    id
    sourceSystem
    sourceRef
    sourceTitle
    facet
    importType
    status
    errorMessage
    decision
    skipReason
    titleId
    sourcePath
    destPath
    startedAt
    finishedAt
    createdAt`;

const CONFIG_FIELD_SELECTION = `
      key
      label
      fieldType
      required
      defaultValue
      valueSource
      role
      hostBinding
      options { value label configOverrides { key value } }
      helpText
      visibleWhen { key op values }
      requiredWhen { key op values }
      advanced`;

const PROVIDER_TYPE_FIELDS = `
    providerType
    name
    defaultBaseUrl
    availableHostBindings
    recommendedFacets
    supportedEvents
    supportsTest
    dynamicConfigTriggerKeys
    configFields {${CONFIG_FIELD_SELECTION}
    }`;

export const SUBTITLE_SETTINGS_FIELDS = `
    enabled
    languages {
      code
      hearingImpairedMode
      forced
    }
    autoDownloadOnImport
    minimumScoreSeries
    minimumScoreMovie
    searchIntervalHours
    includeAiTranslated
    includeMachineTranslated
    countEmbeddedImageSubtitles
    upgradeEnabled
    upgradeWindowDays
    cleanDownloadedSubtitles
    ocrEnabled
    ocrBacklogTime
    ocrBacklogHours
    syncEnabled
    syncThresholdSeries
    syncThresholdMovie
    syncMaxOffsetSeconds`;

export const SUBTITLE_PROVIDER_CONFIG_FIELDS = `
    id
    name
    providerType
    hasConfig
    storedSecretKeys
    enabledFacets
    isEnabled
    lastHealthStatus
    lastError
    lastErrorAt
    disabledUntil
    createdAt
    updatedAt`;

const NOTIFICATION_CHANNEL_FIELDS = `
    id
    name
    channelType
    mediaServerConnectionId
    config {${PROVIDER_CONFIG_VALUE_FIELDS}
    }
    storedSecretKeys
    isEnabled
    blockedReason
    createdAt
    updatedAt`;

export const MEDIA_SERVER_CONNECTION_FIELDS = `
    id
    provider
    displayName
    baseUrl
    externalUrl
    enabled
    loginEnabled
    linkingEnabled
    autoAddEnabled
    defaultAppPermissions
    defaultLibraryGrants {
      libraryId
      permissions
    }
    machineIdPresent
    apiKeyPresent
    embyServerIdPresent
    embyConnectEnabled
    siloApiUrl
    siloDetected
    pathMappings {
      sourcePath
      destinationPath
    }
    createdAt
    updatedAt`;

const NOTIFICATION_SUBSCRIPTION_FIELDS = `
    id
    channelId
    targetKind
    targetId
    eventType
    scope
    scopeId
    isEnabled
    createdAt
    updatedAt`;

const NOTIFICATION_TARGET_FIELDS = `
    id
    targetKind
    name
    providerType
    mediaServerProvider
    mediaServerConnectionId
    isEnabled`;

export const BACKUP_INFO_FIELDS = `
    filename
    sizeBytes
    createdAt
    formatVersion
    sourceEngine
    sourceMigrationKey
    trigger
    encrypted
    rowCounts {
      table
      rowCount
    }
    status
    errorMessage`;

export const DELETE_PREVIEW_FIELDS = `
    fingerprint
    totalFileCount
    mediaCount
    subtitleCount
    imageCount
    otherCount
    directoryCount
    requiresTypedConfirmation
    typedConfirmationPrompt
    targetLabel
    samplePaths`;

/** The media files apart from what is removed with them; media-file deletes only. */
export const DELETE_PREVIEW_MEDIA_FILES_FIELDS = `
    mediaFiles {
      recycledCount
      recycledSamplePaths
      missingCount
    }`;

const LINKED_FILM_PREVIEW_FIELDS = `
    linkedFilm {
      others {
        titleId
        titleName
        otherVisible
        fileId
        bytesShared
        previewFingerprint
      }
      thisNameOnly {
        titleIds
        paths
      }
      bothNames {
        titleIds
        paths
      }
    }`;

export const titleBySlugQuery = `query TitleBySlug($facet: MediaFacetValue!, $librarySlug: String, $slug: String!) {
  titleBySlug(facet: $facet, librarySlug: $librarySlug, slug: $slug) {
    id
    slug
    libraryId
    librarySlug
  }
}`;

export const titleRouteTargetQuery = `query TitleRouteTarget($id: ID!) {
  title(id: $id) {
    id
    facet
    slug
    libraryId
    librarySlug
  }
}`;

export const titleReleaseBlocklistQuery = `query TitleReleaseBlocklist($titleId: ID!, $limit: Int) {
  titleReleaseBlocklist(titleId: $titleId, limit: $limit) {${TITLE_RELEASE_BLOCKLIST_FIELDS}
  }
}`;

export const movieSidePanelTitleQuery = `query MovieSidePanelTitle($id: ID!) {
  title(id: $id) {${MOVIE_SIDE_PANEL_TITLE_FIELDS}
  }
}`;

export const movieAvailabilityQuery = `query MovieAvailability($id: ID!) {
  title(id: $id) {
    movieAvailability {
      status
      effectiveDate
      estimated
      reason
      market
      minimumAvailability
    }
  }
}`;

export const movieSidePanelOverviewQuery = `query MovieSidePanelOverview($id: ID!, $blocklistLimit: Int, $includePrivileged: Boolean! = true) {
  title(id: $id) {${MOVIE_SIDE_PANEL_TITLE_FIELDS}
  }
  titleAcquisitionDiagnostics(titleId: $id) @include(if: $includePrivileged) {
    recentDecisions {
      id
      wantedItemId
      titleId
      releaseTitle
      releaseUrl
      releaseSizeBytes
      decisionCode
      candidateScore
      currentScore
      scoreDelta
      explanationJson
      createdAt
    }
    decisionCounts {
      code
      count
    }
    wantedStatusCounts {
      status
      count
    }
    pendingReleaseCounts {
      status
      count
    }
    mismatchRecoveryEligibleCount
    latestDecisionAt
    latestWantedSearchAt
  }
  titleHistory: titleHistory(filter: { titleIds: [$id], limit: 50, offset: 0 }) @include(if: $includePrivileged) {
    items {${TITLE_EVENT_FIELDS}
    }
  }
  titleReleaseBlocklist(titleId: $id, limit: $blocklistLimit) @include(if: $includePrivileged) {${TITLE_RELEASE_BLOCKLIST_FIELDS}
  }
  externalSubtitles(titleId: $id) {${EXTERNAL_SUBTITLE_FIELDS}
  }
  setupStatus @include(if: $includePrivileged) {
    hasDownloadClients
  }
}`;

export const seriesSidePanelOverviewQuery = `query SeriesSidePanelOverview($id: ID!, $blocklistLimit: Int, $includePrivileged: Boolean! = true) {
  title(id: $id) {${SERIES_SIDE_PANEL_TITLE_FIELDS}
  }
  titleReleaseBlocklist(titleId: $id, limit: $blocklistLimit) @include(if: $includePrivileged) {${TITLE_RELEASE_BLOCKLIST_FIELDS}
  }
  externalSubtitles(titleId: $id) {${EXTERNAL_SUBTITLE_FIELDS}
  }
  setupStatus @include(if: $includePrivileged) {
    hasDownloadClients
  }
}`;

export const seriesCollectionEpisodesQuery = `query SeriesCollectionEpisodes($id: ID!) {
  collectionById(id: $id) {
    id
    episodes {${SERIES_SIDE_PANEL_EPISODE_ROW_FIELDS}
    }
  }
}`;

/** Minimal collection lookup used by the rule-editor scoring preview. */
export const ruleSetTestTitleCollectionsQuery = `query RuleSetTestTitleCollections($id: ID!) {
  title(id: $id) {
    id
    collections {
      id
      label
      collectionIndex
      collectionType
    }
  }
}`;

/** Every episode of a title, for the episode target picker. */
export const titleEpisodeTargetsQuery = `query TitleEpisodeTargets($id: ID!) {
  title(id: $id) {
    id
    collections {
      id
      episodes {
        id
        episodeType
        seasonNumber
        episodeNumber
        absoluteNumber
        title
      }
    }
  }
}`;

export const episodeCollectionRefQuery = `query EpisodeCollectionRef($titleId: ID!, $episodeId: ID!) {
  episode(titleId: $titleId, episodeId: $episodeId) {
    id
    collectionId
  }
}`;

export const titleOverviewDownloadFeedbackQuery = `query TitleOverviewDownloadFeedback($id: ID!) {
  downloadQueueItems: downloadQueue(titleId: $id, includeAllActivity: true, includeImportActivity: true, activityFilter: ALL) {${DOWNLOAD_QUEUE_ITEM_FIELDS}
  }
  completedDownloadQueueItems: downloadQueue(titleId: $id, includeAllActivity: true, includeHistoryOnly: true, activityFilter: ALL) {${DOWNLOAD_QUEUE_ITEM_FIELDS}
  }
}`;

export const titleDownloadQueueItemsQuery = `query TitleDownloadQueueItems($id: ID!) {
  title(id: $id) {
    id
    downloadQueueItems {${DOWNLOAD_QUEUE_ITEM_FIELDS}
    }
  }
}`;

export const currentReleaseFilesQuery = `query CurrentReleaseFiles($id: ID!) {
  title(id: $id) {
    id
    mediaFiles { role grabbedReleaseTitle sceneName originalFilePath filePath episodeId seriesMovieLinkIds episode { collectionId } }
  }
}`;

export const titleMediaFilesQuery = `query TitleMediaFiles($id: ID!) {
  title(id: $id) {
    id
    mediaFiles {${TITLE_MEDIA_FILE_FIELDS}
    }
  }
}`;

export const movieEntityDetailQuery = `query MovieEntityDetail($titleId: ID!, $movieId: ID!) {
  title(id: $titleId) {
    id
    mediaFiles {${TITLE_MEDIA_FILE_FIELDS}${TITLE_MEDIA_FILE_SCORE_FIELDS}${TITLE_MEDIA_FILE_SOURCE_FIELDS}
    }
  }
  movieEntity(titleId: $titleId, id: $movieId) {
    id
    credits {${TITLE_CAST_CREDIT_FIELDS}
    }
  }
}`;

export const episodeSidePanelDetailQuery = `query EpisodeSidePanelDetail($titleId: ID!, $episodeId: ID!) {
  episode(titleId: $titleId, episodeId: $episodeId) {
    id
    overview
    imageUrl
    playbackLinks {
      connectionId
      displayName
      provider
      href
    }
    mediaAvailability {
      state
      primaryQualityLabel
    }
    mediaFiles {${TITLE_MEDIA_FILE_FIELDS}${TITLE_MEDIA_FILE_SCORE_FIELDS}${TITLE_MEDIA_FILE_SOURCE_FIELDS}
    }
  }
}`;

export const deleteTitlePreviewQuery = `query DeleteTitlePreview($titleId: ID!) {
  deleteTitlePreview(titleId: $titleId) {${DELETE_PREVIEW_FIELDS}${LINKED_FILM_PREVIEW_FIELDS}
  }
}`;

// Folder-match correction: describes what claiming a candidate folder would do.
// Read-only — nothing is changed and no file is ever moved.
export const changeTitleFolderPreviewQuery = `query ChangeTitleFolderPreview($input: ChangeTitleFolderPreviewInput!) {
  changeTitleFolderPreview(input: $input) {
    title {
      id
      name
      folderPath
    }
    facet
    libraryId
    libraryName
    currentRootId
    currentRootPath
    selectedFolderPath
    selectedRootId
    selectedRootPath
    ownership
    currentOwner {
      id
      name
      folderPath
    }
    currentFolderTrackedMediaCount
    selectedFolderTrackedMediaCount
    filesWillMove
    noOp
    availableResolutions
  }
}`;

export const deleteTitlesPreviewQuery = `query DeleteTitlesPreview($input: DeleteTitlesPreviewInput!) {
  deleteTitlesPreview(input: $input) {
    preview {${DELETE_PREVIEW_FIELDS}
    }
    items {
      titleId
      error
      preview {${DELETE_PREVIEW_FIELDS}
      }
    }
    failedCount
    linkedFilmTitleIds
    linkedFilmOthers {
      titleId
      titleName
      otherVisible
      fileCount
      sizeBytes
      previewFingerprint
      fileId
    }
    bothNamesRequiresTypedConfirmation
  }
}`;

export function buildDeleteTitlePreviewBatchQuery(count: number): string {
  const variables = Array.from(
    { length: count },
    (_, index) => `$titleId${index}: ID!`,
  ).join(", ");
  const fields = Array.from(
    { length: count },
    (_, index) =>
      `item${index}: deleteTitlePreview(titleId: $titleId${index}) {${DELETE_PREVIEW_FIELDS}
  }`,
  ).join("\n");

  return `query DeleteTitlePreviewBatch(${variables}) {
${fields}
}`;
}

export const deleteMediaFilePreviewQuery = `query DeleteMediaFilePreview($fileId: ID!) {
  deleteMediaFilePreview(fileId: $fileId) {${DELETE_PREVIEW_FIELDS}${LINKED_FILM_PREVIEW_FIELDS}${DELETE_PREVIEW_MEDIA_FILES_FIELDS}
    recycleBinEnabled
    stopMonitoringDefault
  }
}`;

export const mediaIssueRecyclePreviewQuery = `query MediaIssueRecyclePreview($issueId: ID!) {
  mediaIssueRecyclePreview(issueId: $issueId) {
    preview {${DELETE_PREVIEW_FIELDS}
    }
    hardLinkReason
    permanent
  }
}`;

export const mediaFileBadRecyclePreviewQuery = `query MediaFileBadRecyclePreview($mediaFileId: ID!) {
  mediaFileBadRecyclePreview(mediaFileId: $mediaFileId) {
    preview {${DELETE_PREVIEW_FIELDS}
    }
    hardLinkReason
    permanent
  }
}`;

export const deleteEpisodeFilesPreviewQuery = `query DeleteEpisodeFilesPreview($input: DeleteEpisodeFilesPreviewInput!) {
  deleteEpisodeFilesPreview(input: $input) {
    preview {${DELETE_PREVIEW_FIELDS}
    }
    items {
      fileId
      episodeId
      episodeIds
      error
    }
    fileCount
    failedCount
    stopMonitoringDefault
  }
}`;

export const deleteExternalSubtitlePreviewQuery = `query DeleteExternalSubtitlePreview($externalSubtitleId: ID!) {
  deleteExternalSubtitlePreview(externalSubtitleId: $externalSubtitleId) {${DELETE_PREVIEW_FIELDS}
  }
}`;

const SUBTITLE_TEXT_PREVIEW_FIELDS = `
    externalSubtitleId
    format
    sizeBytes
    text
    truncated
    shiftedCues
    cleanupChanges
    contentHash`;

export const subtitlePreviewQuery = `query SubtitlePreview($externalSubtitleId: ID!) {
  subtitlePreview(externalSubtitleId: $externalSubtitleId) {${SUBTITLE_TEXT_PREVIEW_FIELDS}
  }
}`;

export const subtitleShiftPreviewQuery = `query SubtitleShiftPreview($externalSubtitleId: ID!, $offsetMs: Int!) {
  subtitleShiftPreview(externalSubtitleId: $externalSubtitleId, offsetMs: $offsetMs) {${SUBTITLE_TEXT_PREVIEW_FIELDS}
  }
}`;

export const subtitleCleanupPreviewQuery = `query SubtitleCleanupPreview($externalSubtitleId: ID!) {
  subtitleCleanupPreview(externalSubtitleId: $externalSubtitleId) {${SUBTITLE_TEXT_PREVIEW_FIELDS}
  }
}`;

export const subtitleResyncPreviewQuery = `query SubtitleResyncPreview($input: SubtitleResyncInput!) {
  subtitleResyncPreview(input: $input) {
    externalSubtitleId
    aligned
    offsetMs
    skippedReason
    preview {${SUBTITLE_TEXT_PREVIEW_FIELDS}
    }
  }
}`;

export const subtitleGenerationAvailableQuery = `query SubtitleGenerationAvailable {
  subtitleGenerationAvailable
}`;

export const imageSubtitleSourcesQuery = `query ImageSubtitleSources($mediaFileId: ID!) {
  imageSubtitleSources(mediaFileId: $mediaFileId) {
    sourceId
    kind
    codec
    label
    language
    forced
    hearingImpaired
    generatorAvailable
  }
}`;

export const uploadSubtitleMutation = `mutation UploadSubtitle($input: UploadSubtitleInput!, $file: Upload!) {
  uploadSubtitle(input: $input, file: $file) {
    externalSubtitleId
    mediaFileId
    language
    filePath
  }
}`;

export const applySubtitleShiftMutation = `mutation ApplySubtitleShift($input: ApplySubtitleShiftInput!) {
  applySubtitleShift(input: $input) {
    externalSubtitleId
    filePath
    synced
  }
}`;

export const applySubtitleCleanupMutation = `mutation ApplySubtitleCleanup($input: ApplySubtitleCleanupInput!) {
  applySubtitleCleanup(input: $input) {
    externalSubtitleId
    filePath
    synced
  }
}`;

export const applySubtitleResyncMutation = `mutation ApplySubtitleResync($input: ApplySubtitleResyncInput!) {
  applySubtitleResync(input: $input) {
    externalSubtitleId
    filePath
    synced
  }
}`;

export const externalSubtitleBlocklistEntriesQuery = `query ExternalSubtitleBlocklistEntries($mediaFileId: ID!) {
  externalSubtitleBlocklistEntries(mediaFileId: $mediaFileId) {${EXTERNAL_SUBTITLE_BLOCKLIST_FIELDS}
  }
}`;

export const RELEASE_SEARCH_RESULT_FIELDS = `
    source
    indexerId
    title
    link
    downloadUrl
    candidateToken
    queueScope {
      __typename
      ... on EpisodeScopePayload {
        episodeId
      }
      ... on EpisodeSetScopePayload {
        episodeIds
      }
      ... on SeriesMovieScopePayload {
        seriesMovieLinkId
      }
      ... on CollectionScopePayload {
        collectionId
      }
      ... on TitleScopePayload {
        wholeTitle
      }
      ... on OrphanScopePayload {
        orphaned
      }
    }
    sourceKind
    sizeBytes
    publishedAt
    thumbsUp
    thumbsDown
    parsedRelease {
      rawTitle
      normalizedTitle
      year
      releaseGroup
      quality
      source
      videoCodec
      videoEncoding
      audio
      isDualAudio
      isAtmos
      isDolbyVision
      detectedHdr
      parseConfidence
      isProperUpload
      revision
      isRemux
      isBdDisk
      isAiEnhanced
    }
    qualityProfileDecision {
      allowed
      blockCodes
      releaseScore
      preferenceScore
      audioLanguage {
        preferredRank
        preferredCount
        optionalHits
      }
      decidedBy
      scoringLog {
        code
        delta
        kind
        source
        ruleSetName
      }
    }
    seeders
    peers
    grabs
    infoHash
    freeleech
    downloadVolumeFactor
    leechers
    uploadVolumeFactor
    minimumSeedRatio
    minimumSeedTimeMinutes
    indexerFlags
    languages
    subtitles
    files
    year
    posterUrl
    autoEligible
    autoDecisionCode
    autoDecisionSummary`;

/**
 * A title search's results judged for each added quality profile, selected
 * by the title search documents only; a query search has none.
 */
export const QUALITY_PROFILE_SEARCH_RESULTS_SELECTION = `
    mainQualityProfileName
    qualityProfileResults {
      qualityProfileKey
      qualityProfileName
      results {${RELEASE_SEARCH_RESULT_FIELDS}
      }
    }`;

export const searchForTitleQuery = `query SearchReleasesForTitle($titleId: ID!) {
  searchReleases(input: { titleId: $titleId }) {${RELEASE_SEARCH_RESULT_FIELDS}
  }
}`;

export const searchForEpisodeQuery = `query SearchReleasesForEpisode($titleId: ID!, $season: String!, $episode: String!) {
  searchReleases(input: {
    titleId: $titleId,
    season: $season,
    episode: $episode
  }) {${RELEASE_SEARCH_RESULT_FIELDS}
  }
}`;

export const searchForSeriesMovieQuery = `query SearchReleasesForSeriesMovie($titleId: ID!, $seriesMovieLinkId: ID!) {
  searchReleases(input: {
    titleId: $titleId,
    seriesMovieLinkId: $seriesMovieLinkId
  }) {${RELEASE_SEARCH_RESULT_FIELDS}
  }
}`;

// Hotfix 0.17.1: server-side interactive release-search job; results stream in
// as each indexer completes and are polled via this query.
export const interactiveReleaseSearchQuery =
  interactiveReleaseSearchQueryWith();

/**
 * Parsed facts only the Indexers › Search refine rail reads. GraphQL merges
 * this second `parsedRelease` selection into the shared one, so title searches
 * keep their leaner documents.
 */
export const INDEXER_SEARCH_EXTRA_RESULT_FIELDS = `
    parsedRelease {
      audioChannels
      audioLanguages
    }`;

/** The poll document for the Indexers › Search pane. */
export const indexerSearchInteractiveReleaseSearchQuery =
  interactiveReleaseSearchQueryWith(INDEXER_SEARCH_EXTRA_RESULT_FIELDS);

function interactiveReleaseSearchQueryWith(extraResultFields = ""): string {
  // The Indexers › Search pane runs query searches, which judge no profile.
  const profileResults = extraResultFields
    ? ""
    : QUALITY_PROFILE_SEARCH_RESULTS_SELECTION;
  return `query InteractiveReleaseSearch($id: ID!) {
  interactiveReleaseSearch(id: $id) {
    id
    state
    nextCursor
    deadlineReached
    failureReason
    failureReasonCode
    results {${RELEASE_SEARCH_RESULT_FIELDS}${extraResultFields}
    }${profileResults}
    indexers {
      indexerId
      name
      priority
      status
      resultCount
      elapsedMs
      failureReason
      failureReasonCode
      retryAfterSeconds
      rateLimited
      skipReason
      skippedUntil
      capsSource
      capsReason
      capsRetryAfterSeconds
      unroutableResults {
        reason
        count
      }
    }
    startedAt
    completedAt
  }
}`;
}

export const TITLE_LIST_FIELDS = `
    id
    name
    facet
    libraryId
    libraryName
    librarySlug
    monitored
    tags: labels
    slug
    year
    posterUrl
    posterSourceUrl
    backgroundUrl
    backgroundSourceUrl
    qualityTier
    currentQualityTier
    sizeBytes
    episodesOwned
    episodesMonitored
    episodesTotal
    episodesOnDisk
    episodesExpected
    episodeRecordsTotal
    contentStatus
    metadataLanguage
    metadataLanguageOverride
    effectiveMetadataLanguage
    inheritsMetadataLanguage
    metadataFetchedAt
    createdAt`;

export type TitleCatalogTitleProjection = {
  graph?: boolean;
  includeSettings?: boolean;
  library?: boolean;
  quality?: boolean;
  profile?: boolean;
  size?: boolean;
  episodes?: boolean;
  runtime?: boolean;
  root?: boolean;
  ratings?: boolean;
  movieMedia?: boolean;
  popularity?: boolean;
  /** The title's provider ids, which the library graph joins on. */
  externalIds?: boolean;
};

export type TitleCatalogQueryBuildOptions = {
  includePageMetadata?: boolean;
  includeAggregates?: boolean;
};

const TITLE_CATALOG_BASE_FIELDS = `
    id
    name
    facet
    libraryId
    monitored
    tags: labels
    slug
    year
    posterUrl
    posterSourceUrl
    backgroundUrl
    backgroundSourceUrl
    contentStatus
    metadataLanguage
    metadataFetchedAt
    qualityProfileId
    rootFolderId
    monitorType
    useSeasonFolders
    monitorSpecials
    interSeasonMovies
    fillerPolicy
    recapPolicy
    createdAt`;

function titleCatalogListFields(projection: TitleCatalogTitleProjection = {}) {
  if (projection.graph) {
    return `id name facet libraryId monitored slug year posterUrl popularity imdbId
      externalIds { source value }
      ratings { rating ratingSources externalRatings { source normalized votes } }`;
  }
  const fields = [TITLE_CATALOG_BASE_FIELDS];
  if (projection.includeSettings !== false) {
    fields.push(`
    metadataLanguageOverride
    effectiveMetadataLanguage
    inheritsMetadataLanguage
    useSeasonFoldersOverride
    effectiveUseSeasonFolders
    inheritsUseSeasonFolders
    `);
  }
  if (projection.library) {
    fields.push(`
    libraryName
    librarySlug`);
  }
  if (projection.quality) {
    fields.push(`
    currentQualityTier`);
  }
  if (projection.profile) {
    fields.push(`
    qualityTier`);
  }
  if (projection.size) {
    fields.push(`
    sizeBytes`);
  }
  if (projection.episodes) {
    fields.push(`
    episodesOwned
    episodesMonitored
    episodesTotal
    episodesOnDisk
    episodesExpected
    episodeRecordsTotal`);
  }
  if (projection.runtime) {
    fields.push(`
    runtimeMinutes`);
  }
  if (projection.root) {
    fields.push(`
    rootFolderPath`);
  }
  if (projection.popularity) {
    fields.push(`
    popularity`);
  }
  if (projection.externalIds) {
    fields.push(`
    imdbId
    externalIds {
      source
      value
    }`);
  }
  if (projection.movieMedia) {
    fields.push(`
    mediaResolution
    mediaHdr
    mediaAudioCodec`);
  }
  if (projection.ratings) {
    fields.push(`
    ratings {
      rating
      ratingSources
      externalRatings {
        source
        value
        score
        normalized
        votes
        url
      }
    }`);
  }
  return fields.join("");
}

export const TITLE_COMMAND_PALETTE_FIELDS = `
    id
    name
    facet
    libraryId
    librarySlug
    slug
    sortTitle
    year
    posterUrl
    posterSourceUrl
    metadataFetchedAt
    createdAt`;

export const TITLE_CATALOG_SEARCH_FIELDS = `
    id
    name
    facet
    libraryId
    libraryName
    librarySlug
    monitored
    tags: labels
    slug
    sortTitle
    year
    posterUrl
    posterSourceUrl
    backgroundUrl
    backgroundSourceUrl
    rootFolderId
    rootFolderPath
    qualityTier
    sizeBytes
    episodesOwned
    episodesMonitored
    episodesTotal
    contentStatus
    metadataFetchedAt
    createdAt
    externalIds {
      source
      kind
      value
    }`;

export const TITLE_LIST_FIELDS_WITH_EXTERNAL_IDS = `${TITLE_LIST_FIELDS}
    imdbId
    externalIds {
      source
      value
    }`;

export const librariesQuery = `query Libraries($facet: MediaFacetValue, $permission: LibraryPermissionValue) {
  libraries(facet: $facet, permission: $permission) {
    id
    facet
    name
    slug
    isDefault
    isBootstrapDefaultRootSet
    roots {
      id
      path
      isDefault
    }
  }
}`;

/** The quality profile and scoring persona a library uses now, which the import wizard starts on. */
export const externalImportLibraryChoicesQuery = `query ExternalImportLibraryChoices($libraryId: ID!) {
  librarySettings(libraryId: $libraryId) {
    qualityProfileId
    scoringPersona
  }
}`;

/** Every library's stored roots plus the server path style, read before an import updates a library. */
export const externalImportLibraryRootsQuery = `query ExternalImportLibraryRoots {
  libraries {
    id
    roots {
      id
      path
      isDefault
    }
  }
  runtimeInfo {
    runtimePathStyle
  }
}`;

/** Fresh roots with their title counts, read before a save that drops roots. */
export const libraryRootTitleCountsQuery = `query LibraryRootTitleCounts($facet: MediaFacetValue, $permission: LibraryPermissionValue) {
  libraries(facet: $facet, permission: $permission) {
    id
    roots {
      id
      path
      isDefault
      titleCount
    }
  }
}`;

export const mediaRequestAdminLibrariesQuery = `query MediaRequestAdminLibraries($facet: MediaFacetValue) {
  libraries(facet: $facet, permission: MANAGE_TITLES) {
    id
    facet
    name
    slug
    isDefault
    qualityProfileId
    requestQualityProfileIds
    requestQualityProfileDefaultId
    inheritedRequiredAudioLanguages
    inheritedPreferredAudioLanguages
    roots {
      id
      path
      isDefault
    }
  }
}`;

export const mediaRequestRequesterLibrariesQuery = `query MediaRequestRequesterLibraries($facet: MediaFacetValue) {
  libraries(facet: $facet, permission: REQUEST) {
    id
    facet
    name
    slug
    isDefault
    requestQualityProfileIds
    requestQualityProfileDefaultId
    roots {
      id
      path
      isDefault
    }
  }
}`;

export const libraryAddedQualityProfilesQuery = `query LibraryAddedQualityProfiles($libraryId: ID!) {
  libraryAddedQualityProfiles(libraryId: $libraryId) {
    key
    qualityProfileId
    qualityProfileName
  }
}`;

/// The bulk edit's switches: each added quality profile a library adds, by
/// quality profile, since keys differ between libraries.
export const bulkAddedQualityProfilesQuery = `query BulkAddedQualityProfiles($libraryId: ID!) {
  libraryAddedQualityProfiles(libraryId: $libraryId) {
    qualityProfileId
    qualityProfileName
  }
}`;

/// The approval form's switches: each added quality profile's key and name.
export const approvalAddedQualityProfilesQuery = `query ApprovalAddedQualityProfiles($libraryId: ID!) {
  libraryAddedQualityProfiles(libraryId: $libraryId) {
    key
    qualityProfileName
  }
}`;

export const librarySettingsQuery = `query LibrarySettings($libraryId: ID!) {
  librarySettings(libraryId: $libraryId) {
    searchLanguages
    requiredAudioLanguagesOverride
    requiredAudioLanguages
    preferredAudioLanguagesOverride
    preferredAudioLanguages
    optionalAudioLanguagesOverride
    optionalAudioLanguages
    optionalAudioLanguagesKeepSearchingOverride
    optionalAudioLanguagesKeepSearching
    metadataLanguageOverride
    metadataLanguage
    useSeasonFoldersOverride
    useSeasonFolders
    defaultMonitorTypeOverride
    defaultMonitorType
    defaultTitleTags
    qualityProfileIdOverride
    qualityProfileId
    requestQualityProfileIdsOverride
    requestQualityProfileIds
    requestQualityProfileDefaultId
    scoringPersonaOverride
    scoringPersona
    fillerPolicyOverride
    fillerPolicy
    recapPolicyOverride
    recapPolicy
    monitorSpecialsOverride
    monitorSpecials
    interSeasonMoviesOverride
    interSeasonMovies
    monitorFillerMoviesOverride
    monitorFillerMovies
    nfoWriteOnImportOverride
    nfoWriteOnImport
    plexmatchWriteOnImportOverride
    plexmatchWriteOnImport
    importModeOverride
    importMode
    afterFileDeleteOverride
    afterFileDelete
    setPermissionsLinuxOverride
    setPermissionsLinux
    fileChmodOverride
    fileChmod
    folderChmodOverride
    folderChmod
    chownGroupOverride
    chownGroup
    defaultMovieAvailabilityOverride
    defaultMovieAvailability
    movieReleaseMarketOverride
    movieReleaseMarket
    movieAvailabilityDelayDaysOverride
    movieAvailabilityDelayDays
    indexerRoutingOverride {
      indexerId
      enabled
      categories
      priority
    }
    downloadClientRoutingOverride {
      clientId
      enabled
      category
      recentQueuePriority
      olderQueuePriority
      removeCompleted
      removeFailed
      seedingProfileId
    }
  }
}`;

export const titleCatalogFilterOptionsQuery = `query TitleCatalogFilterOptions(
  $facet: MediaFacetValue,
  $libraryIds: [ID!],
  $rootFolderIds: [ID!]
) {
  titleCatalogFilterOptions(
    facet: $facet,
    libraryIds: $libraryIds,
    rootFolderIds: $rootFolderIds
  ) {
    genres { key name }
    themes { key name }
    minimumYear
    maximumYear
  }
}`;

/** Stored values one catalog value condition can pick from. */
export const titleCatalogValueOptionsQuery = `query TitleCatalogValueOptions(
  $field: TitleCatalogValueFieldValue!,
  $facet: MediaFacetValue,
  $libraryIds: [ID!]
) {
  titleCatalogValueOptions(
    field: $field,
    facet: $facet,
    libraryIds: $libraryIds
  )
}`;

// The catalog's quality profile filter reads its choices here, not from the
// quality profile settings, which a viewer without settings access cannot read.
export const titleCatalogQualityProfileOptionsQuery = `query TitleCatalogQualityProfileOptions(
  $facet: MediaFacetValue,
  $libraryIds: [ID!]
) {
  titleCatalogQualityProfileOptions(facet: $facet, libraryIds: $libraryIds) {
    id
    name
  }
}`;

export const mySavedFiltersQuery = `query MySavedFilters {
  mySavedFilters {
    id
    scope
    name
    conditions
    view
    defaultFor
  }
}`;

export function buildTitlesQuery(
  projection: TitleCatalogTitleProjection = {},
  options: TitleCatalogQueryBuildOptions = {},
) {
  const includePageMetadata = options.includePageMetadata ?? true;
  const pageMetadataFields = includePageMetadata
    ? `
    hasMore${
      options.includeAggregates === false
        ? ""
        : `
    totalCount
    managedBytes
    filterCounts {
      all
      monitored
      unmonitored
      continuing
      ended
      missing
      partial
      complete
      needsAttention
    }`
    }`
    : "";
  return `query Titles(
  $facet: MediaFacetValue,
  $libraryIds: [ID!],
  $query: String,
  $filter: TitleCatalogFilterInput,
  $sort: TitleCatalogSortInput,
  $limit: Int,
  $offset: Int
) {
  titles(
    facet: $facet,
    libraryIds: $libraryIds,
    query: $query,
    filter: $filter,
    sort: $sort,
    limit: $limit,
    offset: $offset
  ) {
    items {
${titleCatalogListFields(projection)}
    }
${pageMetadataFields}
  }
}`;
}

/** Ids of every title matching the catalog filters, for select-all. */
export const titleCatalogIdsQuery = `query TitleCatalogIds(
  $facet: MediaFacetValue, $libraryIds: [ID!], $query: String,
  $filter: TitleCatalogFilterInput, $sort: TitleCatalogSortInput, $limit: Int, $offset: Int
) {
  titles(facet: $facet, libraryIds: $libraryIds, query: $query, filter: $filter, sort: $sort, limit: $limit, offset: $offset) {
    items { id }
    hasMore
  }
}`;

export const titleCatalogCountsQuery = `query TitleCatalogCounts(
  $facet: MediaFacetValue, $libraryIds: [ID!], $query: String,
  $filter: TitleCatalogFilterInput
) {
  titles(facet: $facet, libraryIds: $libraryIds, query: $query, filter: $filter) {
    totalCount
    filterCounts { all monitored unmonitored continuing ended }
  }
}`;

export const titleCatalogManagedBytesQuery = `query TitleCatalogManagedBytes(
  $facet: MediaFacetValue, $libraryIds: [ID!], $query: String,
  $filter: TitleCatalogFilterInput
) {
  titles(facet: $facet, libraryIds: $libraryIds, query: $query, filter: $filter) {
    managedBytes
  }
}`;

// The title picker reads only the matching items.
export const titlesQuery = buildTitlesQuery({}, { includeAggregates: false });

export const indexerGrabClientsQuery = `query IndexerGrabClients($searchId: ID!, $downloadUrl: String!, $titleId: ID) {
  indexerGrabClients(searchId: $searchId, downloadUrl: $downloadUrl, titleId: $titleId) {
    id name category mapped
  }
}`;

export const downloadClientCategoriesQuery = `query DownloadClientCategories($clientId: ID!) {
  downloadClientCategories(clientId: $clientId) { supported categories }
}`;

export const catalogSearchTitlesQuery = `query CatalogSearchTitles($facet: MediaFacetValue, $libraryIds: [ID!], $query: String, $limit: Int = 25) {
  titles(facet: $facet, libraryIds: $libraryIds, query: $query, limit: $limit) {
    items {
${TITLE_CATALOG_SEARCH_FIELDS}
    }
  }
}`;

export const commandPaletteTitlesQuery = `query CommandPaletteTitles($facet: MediaFacetValue, $libraryIds: [ID!], $query: String, $limit: Int = 25) {
  titles(facet: $facet, libraryIds: $libraryIds, query: $query, limit: $limit) {
    items {
${TITLE_COMMAND_PALETTE_FIELDS}
    }
  }
}`;

export const titlesByExternalIdsQuery = `query TitlesByExternalIds($source: String!, $values: [String!]!) {
  titlesByExternalIds(source: $source, values: $values) {
${TITLE_LIST_FIELDS_WITH_EXTERNAL_IDS}
  }
}`;

export const titleAutocompleteSelectionQuery = `query TitleAutocompleteSelection($id: ID!) {
  title(id: $id) {
${TITLE_LIST_FIELDS}
  }
}`;

export const titleMoreLikeThisQuery = `query TitleMoreLikeThis($id: ID!, $limit: Int = 12) {
  title(id: $id) {
    id
    moreLikeThis(limit: $limit) {
${DISCOVERY_ITEM_DETAIL_FIELDS}
    }
  }
}`;

export const discoveryNeighborsQuery = `query DiscoveryNeighbors($input: DiscoveryNeighborsInput!) {
  discoveryNeighbors(input: $input) {
    items {
${DISCOVERY_ITEM_DETAIL_FIELDS}
      groupId
    }
    groups {
      id
      labelKey
      label
      medoid
      size
    }
  }
}`;

/** One discovery title as a card, for a link that opens the title panel on it. */
export const discoveryPanelSubjectQuery = `query DiscoveryPanelSubject($input: DiscoveryItemDetailInput!) {
  discoveryItemDetail(input: $input) {
    id
    targetKey
    targetKind
    displayTitle
    originalTitle
    sortTitle
    year
    posterUrl
    contentType
    isAdult
    ownedInInput
  }
}`;

/** The cards of the other films in a film's collection, oldest first. */
export const discoveryCollectionMemberCardsQuery = `query DiscoveryCollectionMemberCards($input: DiscoveryCollectionMembersInput!) {
  discoveryCollectionMembers(input: $input) {
    id
    targetKey
    targetKind
    resolved
    resolvedTitleId
    displayTitle
    originalTitle
    sortTitle
    year
    posterUrl
    contentType
    isAdult
    statusTags
    sourceTags
    rankScore
    ownedInInput
  }
}`;

/** The cards of an anchor's related titles, for a strip that shows posters only. */
export const discoveryNeighborCardsQuery = `query DiscoveryNeighborCards($input: DiscoveryNeighborsInput!) {
  discoveryNeighbors(input: $input) {
    items {
      id
      targetKey
      targetKind
      resolved
      resolvedTitleId
      displayTitle
      originalTitle
      sortTitle
      year
      posterUrl
      contentType
      isAdult
      statusTags
      sourceTags
      rankScore
      ownedInInput
    }
  }
}`;

export const libraryGraphTitleDetailsQuery = `query LibraryGraphTitleDetails($id: ID!) {
  title(id: $id) {
    id
    overview
    backgroundUrl
    canonicalTags {${TITLE_CANONICAL_TAG_FIELDS}
    }
  }
}`;

export const libraryGraphQuery = `query LibraryGraph($input: LibraryGraphInput!) {
  libraryGraph(input: $input) {
    generatedAt
    viewKey
    nodes {
      subjectKey
      targetKey
      clusterId
    }
    edges {
      from
      to
      weight
      kinds
    }
    clusters {
      id
      labelKey
      label
      medoid
      size
    }
    subjectCount
    truncated
    unchanged
  }
}`;

type ReactiveRefreshVariableValue = string | number | null;

export type TitleSidePanelOverviewProjection = "MOVIE" | "SERIES";

export type ReactiveRefreshQueryActionInput =
  | {
      key: string;
      kind: "catalogTitles";
      facet?: string | null;
    }
  | {
      key: string;
      kind: "catalogTitle";
      titleId: string;
      projection?: TitleCatalogTitleProjection;
    }
  | {
      key: string;
      kind: "titleSidePanelOverview";
      titleId: string;
      blocklistLimit: number;
      projection: TitleSidePanelOverviewProjection;
      /**
       * Whether to ask for the title's history and release blocklist, and
       * whether a download client is configured, all of which the server
       * refuses to callers without privileged library access.
       * Omitted means yes.
       */
      includePrivileged?: boolean;
    }
  | {
      key: string;
      kind: "titleOverviewDownloadFeedback";
      titleId: string;
    }
  | {
      key: string;
      kind: "importHistory";
      limit?: number | null;
    };

export type ReactiveRefreshQueryActionPlan =
  | {
      key: string;
      kind: "catalogTitles";
      titlesAlias: string;
    }
  | {
      key: string;
      kind: "catalogTitle";
      titleAlias: string;
    }
  | {
      key: string;
      kind: "titleSidePanelOverview";
      titleAlias: string;
      titleHistoryAlias?: string;
      titleReleaseBlocklistAlias?: string;
      externalSubtitlesAlias: string;
      setupStatusAlias?: string;
    }
  | {
      key: string;
      kind: "titleOverviewDownloadFeedback";
      downloadQueueItemsAlias: string;
      completedDownloadQueueItemsAlias: string;
    }
  | {
      key: string;
      kind: "importHistory";
      importHistoryAlias: string;
    };

export function buildReactiveRefreshQuery(
  actions: ReactiveRefreshQueryActionInput[],
) {
  const variableDefinitions: string[] = [];
  const fields: string[] = [];
  const variables: Record<string, ReactiveRefreshVariableValue> = {};
  const actionPlans: ReactiveRefreshQueryActionPlan[] = [];

  actions.forEach((action, index) => {
    switch (action.kind) {
      case "catalogTitles": {
        const titlesAlias = `catalogTitlesAction${index}`;
        const facetVariableName = `catalogTitlesFacet${index}`;
        variableDefinitions.push(`$${facetVariableName}: MediaFacetValue`);
        fields.push(
          `  ${titlesAlias}: titles(facet: $${facetVariableName}) {\n    items {\n${TITLE_LIST_FIELDS}\n    }\n  }`,
        );
        variables[facetVariableName] = action.facet ?? null;
        actionPlans.push({ key: action.key, kind: action.kind, titlesAlias });
        break;
      }
      case "catalogTitle": {
        const titleAlias = `catalogTitleAction${index}`;
        const titleIdVariableName = `catalogTitleId${index}`;
        variableDefinitions.push(`$${titleIdVariableName}: ID!`);
        const titleFields = titleCatalogListFields(action.projection);
        fields.push(
          `  ${titleAlias}: title(id: $${titleIdVariableName}) {\n${titleFields}\n  }`,
        );
        variables[titleIdVariableName] = action.titleId;
        actionPlans.push({ key: action.key, kind: action.kind, titleAlias });
        break;
      }
      case "titleSidePanelOverview": {
        const titleIdVariableName = `titleSidePanelOverviewId${index}`;
        const blocklistLimitVariableName = `titleSidePanelOverviewBlocklistLimit${index}`;
        const titleAlias = `titleSidePanelOverviewTitleAction${index}`;
        const includePrivileged = action.includePrivileged !== false;
        const titleHistoryAlias =
          includePrivileged && action.projection === "MOVIE"
            ? `titleSidePanelOverviewHistoryAction${index}`
            : undefined;
        const titleReleaseBlocklistAlias = includePrivileged
          ? `titleSidePanelOverviewBlocklistAction${index}`
          : undefined;
        const externalSubtitlesAlias = `titleSidePanelOverviewExternalSubtitlesAction${index}`;
        const setupStatusAlias = includePrivileged
          ? `titleSidePanelOverviewSetupStatusAction${index}`
          : undefined;

        variableDefinitions.push(`$${titleIdVariableName}: ID!`);
        if (titleReleaseBlocklistAlias) {
          variableDefinitions.push(`$${blocklistLimitVariableName}: Int`);
        }
        const titleFields =
          action.projection === "SERIES"
            ? SERIES_SIDE_PANEL_TITLE_FIELDS
            : MOVIE_SIDE_PANEL_TITLE_FIELDS;
        fields.push(
          `  ${titleAlias}: title(id: $${titleIdVariableName}) {\n${titleFields}\n  }`,
        );
        if (titleHistoryAlias) {
          fields.push(
            `  ${titleHistoryAlias}: titleHistory(filter: { titleIds: [$${titleIdVariableName}], limit: 50, offset: 0 }) {\n    items {\n${TITLE_EVENT_FIELDS}\n    }\n  }`,
          );
        }
        if (titleReleaseBlocklistAlias) {
          fields.push(
            `  ${titleReleaseBlocklistAlias}: titleReleaseBlocklist(titleId: $${titleIdVariableName}, limit: $${blocklistLimitVariableName}) {\n${TITLE_RELEASE_BLOCKLIST_FIELDS}\n  }`,
          );
        }
        fields.push(
          `  ${externalSubtitlesAlias}: externalSubtitles(titleId: $${titleIdVariableName}) {\n${EXTERNAL_SUBTITLE_FIELDS}\n  }`,
        );
        if (setupStatusAlias) {
          fields.push(
            `  ${setupStatusAlias}: setupStatus {\n    hasDownloadClients\n  }`,
          );
        }
        variables[titleIdVariableName] = action.titleId;
        if (titleReleaseBlocklistAlias) {
          variables[blocklistLimitVariableName] = action.blocklistLimit;
        }
        actionPlans.push({
          key: action.key,
          kind: action.kind,
          titleAlias,
          titleHistoryAlias,
          titleReleaseBlocklistAlias,
          externalSubtitlesAlias,
          setupStatusAlias,
        });
        break;
      }
      case "titleOverviewDownloadFeedback": {
        const titleIdVariableName = `titleOverviewDownloadFeedbackId${index}`;
        const downloadQueueItemsAlias = `titleOverviewDownloadQueueAction${index}`;
        const completedDownloadQueueItemsAlias = `titleOverviewCompletedDownloadQueueAction${index}`;

        variableDefinitions.push(`$${titleIdVariableName}: ID!`);
        fields.push(
          `  ${downloadQueueItemsAlias}: downloadQueue(titleId: $${titleIdVariableName}, includeAllActivity: true, includeImportActivity: true, activityFilter: ALL) {\n${DOWNLOAD_QUEUE_ITEM_FIELDS}\n  }`,
        );
        fields.push(
          `  ${completedDownloadQueueItemsAlias}: downloadQueue(titleId: $${titleIdVariableName}, includeAllActivity: true, includeHistoryOnly: true, activityFilter: ALL) {\n${DOWNLOAD_QUEUE_ITEM_FIELDS}\n  }`,
        );
        variables[titleIdVariableName] = action.titleId;
        actionPlans.push({
          key: action.key,
          kind: action.kind,
          downloadQueueItemsAlias,
          completedDownloadQueueItemsAlias,
        });
        break;
      }
      case "importHistory": {
        const importHistoryAlias = `importHistoryAction${index}`;
        const limitVariableName = `importHistoryLimit${index}`;
        variableDefinitions.push(`$${limitVariableName}: Int`);
        fields.push(
          `  ${importHistoryAlias}: importHistory(limit: $${limitVariableName}) {\n${IMPORT_HISTORY_FIELDS}\n  }`,
        );
        variables[limitVariableName] = action.limit ?? null;
        actionPlans.push({
          key: action.key,
          kind: action.kind,
          importHistoryAlias,
        });
        break;
      }
      default: {
        const exhaustiveCheck: never = action;
        throw new Error(
          `unsupported reactive refresh action: ${exhaustiveCheck}`,
        );
      }
    }
  });

  if (fields.length === 0) {
    throw new Error("reactive refresh query requires at least one action");
  }

  const signature = variableDefinitions.length
    ? `(${variableDefinitions.join(", ")})`
    : "";

  return {
    query: `query ReactiveRefresh${signature} {\n${fields.join("\n")}\n}`,
    variables,
    actionPlans,
  };
}

export const mediaRenamePreviewBulkQuery = `query MediaRenamePreviewBulk($input: MediaRenamePreviewBulkInput!) {
  mediaRenamePreviewBulk(input: $input) {
    titleId
    fingerprint
    total
    renamable
    noop
    conflicts
    errors
    folderRepairs
    organizingFolderChanges
    namingContext { titleId language currentRelativePath proposedRelativePath organizingFolderChanged }
    items {
      collectionId
      currentPath
      proposedPath
      writeAction
    }
  }
}`;

export const mediaRenamePreviewQuery = `query MediaRenamePreview($input: MediaRenamePreviewInput!) {
  mediaRenamePreview(input: $input) {
    facet
    titleId
    template
    collisionPolicy
    missingMetadataPolicy
    fingerprint
    total
    renamable
    noop
    conflicts
    errors
    folderRepairs
    organizingFolderChanges
    namingContext { titleId language currentRelativePath proposedRelativePath organizingFolderChanged }
    items {
      collectionId
      seriesMovieLinkIds
      currentPath
      proposedPath
      normalizedFilename
      collision
      reasonCode
      writeAction
      sourceSizeBytes
      sourceMtimeUnixMs
    }
  }
}`;

// Only what the rename plan panel shows, for a Library numbering switch.
export const libraryNumberingSwitchPreviewQuery = `query LibraryNumberingSwitchPreview($input: LibraryNumberingSwitchPreviewInput!) {
  libraryNumberingSwitchPreview(input: $input) {
    fingerprint
    total
    renamable
    noop
    conflicts
    errors
    organizingFolderChanges
    namingContext { titleId language currentRelativePath proposedRelativePath organizingFolderChanged }
    items {
      collectionId
      currentPath
      proposedPath
      collision
      reasonCode
      writeAction
    }
  }
}`;

export const activityQuery = `query Activity($limit: Int, $offset: Int) {
  activityEvents(limit: $limit, offset: $offset) {
    id
    kind
    severity
    channels
    message
    actorKind
    actorUserId
    actorDisplayName
    titleId
    episodeIds
    occurredAt
  }
}`;

export const activitySubscriptionQuery = `subscription ActivityStream {
  activityEvents {
    id
    kind
    severity
    channels
    actorKind
    actorUserId
    actorDisplayName
    titleId
    facet
    episodeIds
    releaseName
    message
    occurredAt
  }
}`;

export const auditLogQuery = `query AuditLog($eventTypes: [DomainEventTypeValue!], $titleId: ID, $facet: MediaFacetValue, $beforeSequence: Long, $afterSequence: Long, $limit: Int) {
  auditLog(
    eventTypes: $eventTypes
    titleId: $titleId
    facet: $facet
    beforeSequence: $beforeSequence
    afterSequence: $afterSequence
    limit: $limit
  ) {
    sequence
    eventId
    occurredAt
    actorKind
    actorUserId
    actorDisplayName
    titleId
    facet
    eventType
    streamKind
    streamId
    payloadJson
  }
}`;

export const LIBRARY_SCAN_PROGRESS_FIELDS = `
  sessionId
  facet
  libraryId
  mode
  status
  startedAt
  updatedAt
  foundTitles
  titleMatchTotalKnown
  titleMatchProgress {
    total
    completed
    failed
  }
  hydrationTotalKnown
  hydrationProgress {
    total
    completed
    failed
  }
  mediaAnalysisTotalKnown
  mediaAnalysisProgress {
    total
    completed
    failed
  }
  summary {
    scanned
    matched
    imported
    skipped
    unmatched
    arrFilesDirect
    arrFilesFromHistory
    arrFilesConflicted
  }
  failureReason
`;

export const activeLibraryScansQuery = `query ActiveLibraryScans {
  activeLibraryScans {
${LIBRARY_SCAN_PROGRESS_FIELDS}
  }
}`;

export const libraryScanStateSubscriptionQuery = `subscription LibraryScanState {
  libraryScanState {
${LIBRARY_SCAN_PROGRESS_FIELDS}
  }
}`;

export const libraryScanSessionQuery = `query LibraryScanSession($sessionId: ID!) {
  libraryScanSession(sessionId: $sessionId) {
${LIBRARY_SCAN_PROGRESS_FIELDS}
  }
}`;

export const jobsQuery = `query Jobs {
  jobs {
    key
    customJobId
    displayName
    description
    category
    section
    manualTriggerAllowed
    usesLibraryScanProgress
    waitReason
    schedule {
      kind
      description
      intervalSeconds
      initialDelaySeconds
      basis
      window {
        startTimeLocal
        endTimeLocal
      }
      hostClock {
        now
        utcOffsetMinutes
      }
      nextRunAt
      lastIdleCheckAt
      errorReason
    }
  }
}`;

export const JOB_RUN_FIELDS = `
  id
  jobKey
  customJobId
  displayName
  category
  section
  status
  triggerSource
  startedAt
  completedAt
  summaryJson
  summaryText
  errorText
  progressJson
  libraryScanProgress {
${LIBRARY_SCAN_PROGRESS_FIELDS}
  }
`;

export const activeJobRunsQuery = `query ActiveJobRuns {
  activeJobRuns {
${JOB_RUN_FIELDS}
  }
}`;

export const jobRunsQuery = `query JobRuns($jobKey: JobKeyValue!, $customJobId: ID, $limit: Int) {
  jobRuns(jobKey: $jobKey, customJobId: $customJobId, limit: $limit) {
${JOB_RUN_FIELDS}
  }
}`;

export const recentJobRunsQuery = `query RecentJobRuns($limit: Int) {
  recentJobRuns(limit: $limit) {
${JOB_RUN_FIELDS}
  }
}`;

export const latestJobRunsQuery = `query LatestJobRuns {
  latestJobRuns {
${JOB_RUN_FIELDS}
  }
}`;

export const jobRunEventsSubscription = `subscription JobRunEvents {
  jobRunEvents {
${JOB_RUN_FIELDS}
  }
}`;

/**
 * What Activity shows for one run, and nothing more. The title a run works on
 * is asked for only where runs are loaded: over the event stream it would be
 * read again for every progress event.
 */
export const ACTIVITY_JOB_RUN_FIELDS = `
  id
  jobKey
  customJobId
  displayName
  status
  triggerSource
  startedAt
  completedAt
  summaryText
  errorText
  outcomeReason
  outcomeFacts { key value values }
  runsOn {
    worker
  }
  progress {
    done
    total
    unit
    estimatedFinishAt
    phase
  }
  queue {
    position
    waitingFor
    reasonFacts { key value values }
  }
  sourceRead {
    mode
    fallback
  }
  transcodeJobId
  controls {
    cancellable
    pausable
  }
  longRunning
`;

const JOB_SUBJECT_FIELDS = `
  subject {
    titleName
    seasonNumber
    episodeNumber
  }
`;

export const activityRunningJobsQuery = `query ActivityRunningJobs($failedLimit: Int) {
  activeJobRuns {
${ACTIVITY_JOB_RUN_FIELDS}${JOB_SUBJECT_FIELDS}
  }
  failedJobRuns(limit: $failedLimit) {
${ACTIVITY_JOB_RUN_FIELDS}${JOB_SUBJECT_FIELDS}
  }
}`;

export const activityJobRunEventsSubscription = `subscription ActivityJobRunEvents {
  jobRunEvents {
${ACTIVITY_JOB_RUN_FIELDS}
  }
}`;

/**
 * The transcode jobs no run shows yet: how many there are, and a page of them
 * only while Activity lists them.
 */
export const activityWaitingTranscodeJobsQuery = `query ActivityWaitingTranscodeJobs(
  $limit: Int
  $offset: Int
  $withJobs: Boolean!
) {
  waitingTranscodeJobs(limit: $limit, offset: $offset) {
    totalCount
    hasMore
    jobs @include(if: $withJobs) {
      id
      state
      reason
      reasonFacts { key value values }
      waitingFor
      queuedAt
      startedBy
${JOB_SUBJECT_FIELDS}
    }
  }
}`;

export const activityWaitingTranscodeJobsChangedSubscription = `subscription ActivityWaitingTranscodeJobsChanged {
  waitingTranscodeJobsChanged
}`;

const ACTIVITY_SERVICE_FIELDS = `    key
    state
    lastActivityAt
    nextWakeAt
    lastError
    activeRunId`;

export const activityServicesQuery = `query ActivityServices {
  services {
${ACTIVITY_SERVICE_FIELDS}
  }
}`;

export const activityServiceEventsSubscription = `subscription ActivityServiceEvents {
  serviceEvents {
${ACTIVITY_SERVICE_FIELDS}
  }
}`;

export const acquisitionSearchJobQuery = `query AcquisitionSearchJob($id: ID!) {
  acquisitionSearchJob(id: $id) {
    id
    state
    total
    processed
    grabbedCount
    failedCount
    currentTitle
    startedAt
    finishedAt
  }
}`;

export const usersQuery = `query Users($includeLinkedMediaServers: Boolean! = false) {
  users {
    id
    username
    loginEnabled
    isDefaultAdmin
    hasPassword
    passwordChangeRequired
    hasMfa
    hasPasskey
    accountKind
    linkedMediaServers @include(if: $includeLinkedMediaServers)
    appPermissions
    libraryPermissions {
      libraryId
      permissions
    }
  }
}`;

/** The user editor: the permissions stored on each account, never what
 *  groups add, so saving a user does not copy group permissions onto it. */
export const settingsUsersQuery = `query SettingsUsers($includeLinkedMediaServers: Boolean! = false) {
  users {
    id
    username
    loginEnabled
    isDefaultAdmin
    hasPassword
    passwordChangeRequired
    hasMfa
    hasPasskey
    accountKind
    linkedMediaServers @include(if: $includeLinkedMediaServers)
    ownAppPermissions
    ownLibraryPermissions {
      libraryId
      permissions
    }
    groups {
      groupId
      groupName
      source {
        kind
      }
      group {
        id
        name
        appPermissions
        allLibrariesPermissions
        libraryPermissions {
          libraryId
          permissions
        }
      }
    }
  }
}`;

export const permissionGroupsQuery = `query PermissionGroups($limit: Int, $offset: Int) {
  permissionGroups(limit: $limit, offset: $offset) {
    total
    groups {
      memberCount
      group {
        id
        name
        description
        appPermissions
        allLibrariesPermissions
        libraryPermissions {
          libraryId
          permissions
        }
      }
    }
  }
}`;

export const permissionGroupMembersQuery = `query PermissionGroupMembers($groupId: ID!, $limit: Int, $offset: Int) {
  permissionGroupMembers(groupId: $groupId, limit: $limit, offset: $offset) {
    total
    members {
      userId
      username
      sources {
        kind
      }
    }
  }
}`;

export const indexersQuery = `query Indexers($providerType: String) {
  indexers(providerType: $providerType) {
    id
    name
    providerType
    baseUrl
    proxyConfigId
    downloadClientId
    seedingProfileId
    hasProwlarrSeedCriteria
    prowlarrMinimumSeeders
    hasApiKey
    storedSecretKeys
    rateLimitSeconds
    rateLimitBurst
    maxQueriesPerMinute
    maxRequestsPerMonth
    maxGrabsPerMonth
    maxRequestsPerDay
    maxGrabsPerDay
    disabledUntil
    rateLimitedUntil
    isEnabled
    isManaged
    managedParentConfigId
    supportsManagedChildrenSync
    enableInteractiveSearch
    enableAutoSearch
    lastHealthStatus
    lastErrorMessage
    lastErrorAt
    lastQueryAt
    config {${PROVIDER_CONFIG_VALUE_FIELDS}
    }
    capsCategories {
      code
      label
    }
    createdAt
    updatedAt
  }
}`;

export const indexerProviderTypesQuery = `query IndexerProviderTypes {
  indexerProviderTypes {${PROVIDER_TYPE_FIELDS}
  }
}`;

export const pluginConfigFieldsQuery = `query PluginConfigFields($providerType: String!, $values: [ProviderConfigValueInput!]!) {
  pluginConfigFields(providerType: $providerType, values: $values) {
    fields {${CONFIG_FIELD_SELECTION}
    }
    hiddenFieldKeys
  }
}`;

/** The sign-in image for the draft settings; `values` is the whole draft. */
export const pluginLoginChallengeQuery = `query PluginLoginChallenge($providerType: String!, $values: [ProviderConfigValueInput!]!, $indexerId: ID, $proxyConfigId: ID) {
  pluginConfigFields(providerType: $providerType, values: $values, indexerId: $indexerId, proxyConfigId: $proxyConfigId) {
    loginChallenge {
      answerFieldKey
      contentType
      imageData
    }
  }
}`;

const proxyConfigFieldSelection = `
    id
    name
    providerType
    protocol
    baseUrl
    requestTimeoutSeconds
    hasCredentials
    remoteDns
    hasPrivateKey
    peerPublicKey
    hasPresharedKey
    tunnelPublicKey
    tunnelAddresses
    tunnelDnsServers
    tunnelMtu
    tunnelKeepaliveSeconds
    reachThroughProxyConfigId
    hostKeyFingerprint
    hostKeyPinnedAt
    isEnabled
    lastHealthStatus
    lastErrorMessage
    lastErrorAt
    createdAt
    updatedAt`;

export const proxyConfigsQuery = `query ProxyConfigs {
  proxyConfigs {${proxyConfigFieldSelection}
  }
}`;

export const downloadClientProviderTypesQuery = `query DownloadClientProviderTypes {
  downloadClientProviderTypes {${PROVIDER_TYPE_FIELDS}
    hostFsRequired
  }
}`;

export const downloadClientsQuery = `query DownloadClients {
  downloadClientConfigs {
    id
    name
    clientType
    baseUrl
    config {${PROVIDER_CONFIG_VALUE_FIELDS}
    }
    storedSecretKeys
    isEnabled
    status
    lastError
    lastSeenAt
    createdAt
    updatedAt
  }
}`;

export const mediaServerConnectionsQuery = `query MediaServerConnections($provider: MediaServerProviderValue) {
  mediaServerConnections(provider: $provider) {${MEDIA_SERVER_CONNECTION_FIELDS}
    watchSignalSync {
      lastStartedAt
      lastCleanSweepAt
      lastError
      lastErrorCode
      cleanSweepStale
      participantCount
      signalCount
    }
  }
  runtimeInfo {
    runtimePathStyle
  }
}`;

export const jellyfinServerUsersQuery = `query JellyfinServerUsers($connectionId: ID!, $search: String) {
  jellyfinServerUsers(connectionId: $connectionId, search: $search) {
    id
    username
    displayName
    avatarUrl
  }
}`;

export const mediaServerConnectionAccountsQuery = `query MediaServerConnectionAccounts($connectionId: ID!) {
  mediaServerConnectionAccounts(connectionId: $connectionId) {
    id
    username
    linked
  }
}`;

export const mediaServerUsersQuery = `query MediaServerUsers($search: String) {
  mediaServerUsers(search: $search) {
    connectionId
    connectionName
    provider
    status
    errorMessage
    users {
      id
      username
      displayName
      avatarUrl
    }
  }
}`;

export const downloadQueueQuery = `query DownloadQueue($includeAllActivity: Boolean, $includeHistoryOnly: Boolean, $includeImportActivity: Boolean, $titleId: ID, $activityFilter: DownloadActivityFilterValue) {
  downloadQueue(includeAllActivity: $includeAllActivity, includeHistoryOnly: $includeHistoryOnly, includeImportActivity: $includeImportActivity, titleId: $titleId, activityFilter: $activityFilter) {${DOWNLOAD_QUEUE_ITEM_FIELDS}
  }
}`;

export const downloadQueuePageQuery = `query DownloadQueuePage($limit: Int = 50, $offset: Int = 0, $filters: [DownloadActivityFilterValue!], $clientIds: [ID!], $scryerSubmittedOnly: Boolean = true, $titleId: ID, $sortKey: DownloadQueueSortKeyValue = STATUS, $sortDirection: SortDirectionValue = ASC) {
  downloadQueuePage(limit: $limit, offset: $offset, filters: $filters, clientIds: $clientIds, scryerSubmittedOnly: $scryerSubmittedOnly, titleId: $titleId, sortKey: $sortKey, sortDirection: $sortDirection) {
    items {${DOWNLOAD_QUEUE_ITEM_FIELDS}
    }
    hasMore
    totalCount
    availableClients {
      clientId
      clientName
      clientType
    }
    revision
    updatedAt
    ready
    stale
  }
}`;

export const downloadImportQuery = `query DownloadImport($limit: Int, $offset: Int, $filter: DownloadImportFilterValue) {
  downloadImport(limit: $limit, offset: $offset, filter: $filter) {
    items {${DOWNLOAD_QUEUE_ITEM_FIELDS}
    }
    hasMore
    totalCount
  }
}`;

export const downloadQueueSubscription = `subscription DownloadQueueStream($includeAllActivity: Boolean, $includeHistoryOnly: Boolean, $includeImportActivity: Boolean, $titleId: ID, $activityFilter: DownloadActivityFilterValue) {
  downloadQueue(includeAllActivity: $includeAllActivity, includeHistoryOnly: $includeHistoryOnly, includeImportActivity: $includeImportActivity, titleId: $titleId, activityFilter: $activityFilter) {${DOWNLOAD_QUEUE_ITEM_FIELDS}
  }
}`;

export const downloadQueueSyncSubscription = `subscription DownloadQueueSync {
  downloadQueueSync {
    revision
    updatedAt
  }
}`;

export const activeImportStreamsQuery = `query ActiveImportStreams {
  activeImportStreams {
    id
    importId
    libraryId
    facet
    sourcePath
    destinationPath
    phase
    bytes
    totalBytes
    queuedAt
    startedAt
    updatedAt
    cancellable
    cancellationRequested
  }
}`;

export const activeImportStreamsSyncSubscription = `subscription ActiveImportStreamsSync {
  activeImportStreamsSync {
    revision
    updatedAt
  }
}`;

export const importQueueCountQuery = `query ImportQueueCount {
  downloadImport(limit: 1, offset: 0, filter: ATTENTION) {
    totalCount
  }
}`;

const downloadClientFieldSelection = `
    id
    name
    clientType
    baseUrl
    config {${PROVIDER_CONFIG_VALUE_FIELDS}
    }
    proxyConfigId
    isEnabled
    status
    lastError
    lastSeenAt
    createdAt
    updatedAt`;

// The settings form also needs which secrets are saved, so an edit can leave
// a secret blank to keep it.
const settingsDownloadClientFieldSelection = `${downloadClientFieldSelection}
    storedSecretKeys`;

const indexerFieldSelection = `
    id
    name
    providerType
    baseUrl
    proxyConfigId
    downloadClientId
    seedingProfileId
    hasProwlarrSeedCriteria
    prowlarrMinimumSeeders
    hasApiKey
    storedSecretKeys
    rateLimitSeconds
    rateLimitBurst
    maxQueriesPerMinute
    maxRequestsPerMonth
    maxGrabsPerMonth
    maxRequestsPerDay
    maxGrabsPerDay
    disabledUntil
    rateLimitedUntil
    isEnabled
    isManaged
    managedParentConfigId
    supportsManagedChildrenSync
    enableInteractiveSearch
    enableAutoSearch
    lastHealthStatus
    lastErrorMessage
    lastErrorAt
    lastQueryAt
    config {${PROVIDER_CONFIG_VALUE_FIELDS}
    }
    capsCategories {
      code
      label
    }
    createdAt
    updatedAt`;

const qualityProfileCriteriaFields = `
      qualityTiers
      archivalQuality
      allowUnknownQuality
      sourceAllowlist
      sourceBlocklist
      videoCodecAllowlist
      videoCodecBlocklist
      audioCodecAllowlist
      audioCodecBlocklist
      dolbyVisionAllowed
      detectedHdrAllowed
      preferRemux
      allowBdDisk
      allowUpgrades
      ignoreProperRepack
      scoringOverrides {
        allowX265Non4K
        blockDvWithoutFallback
        preferCompactEncodes
        preferLosslessAudio
        blockUpscaled
      }
      cutoffTier
      minScoreToGrab
      cutoffScore
      minUpgradeScoreDelta
      minMissingEpisodesForPack
      minMissingPercentForSeriesPack
      decisionPipeline`;

const qualityProfileSettingsFieldSelection = `
    globalProfileId
    globalScoringPersona
    profiles {
      id
      name
      criteria {${qualityProfileCriteriaFields}
      }
    }
    categorySelections {
      scope
      overrideProfileId
      effectiveProfileId
      inheritsGlobal
    }
    categoryPersonaSelections {
      scope
      overridePersona
      effectivePersona
      inheritsGlobal
    }`;

const downloadClientRoutingFieldSelection = `
    clientId
    enabled
    category
    recentQueuePriority
    olderQueuePriority
    removeCompleted
    removeFailed
    seedingProfileId`;

const indexerRoutingFieldSelection = `
    indexerId
    enabled
    categories
    priority`;

const mediaSettingsFieldSelection = `
    scope
    libraryPath
    rootFolders {
      path
      isDefault
    }
    requiredAudioLanguages
    preferredAudioLanguages
    optionalAudioLanguages
    optionalAudioLanguagesKeepSearching
    useSeasonFolders
    folderTemplate
    seasonFolderTemplate
    specialsFolderTemplate
    renameEnabled
    renameTemplate
    renameCollisionPolicy
    renameMissingMetadataPolicy
    fillerPolicy
    recapPolicy
    monitorSpecials
    interSeasonMovies
    monitorFillerMovies
    nfoWriteOnImport
    plexmatchWriteOnImport
    importMode
    afterFileDelete
    setPermissionsLinux
    fileChmod
    folderChmod
    chownGroup`;

const libraryPathsFieldSelection = `
    moviePath
    seriesPath
    animePath`;

const serviceSettingsFieldSelection = `
    tlsCertPath
    tlsKeyPath
    trustedProxyIps
    trustedProxyOverride
    trustedProxySource
    publicUrl
    publicUrlSource
    publicUrlSaved
    publicUrlError
    publicUrlErrorCode
    publicUrlEditable
    basePath
    basePathSource
    bindAddress
    bindSource
    bindSavedHost
    bindEditable
    bindPinnedBy
    bindPending
    bindRestartRequired
    bindFallbackCode
    bindFallbackAddress
    bindFallbackReason
    passkeyRpId
    passkeyRpOrigin
    passkeyRpSource
    passkeyUserCount
    passkeyOnlyUserCount`;

// Batched query for quality profiles page: 5 requests → 1
export const qualityProfilesInitQuery = `query QualityProfilesInit {
  qualityProfileSettings {${qualityProfileSettingsFieldSelection}
  }
}`;

export const qualityProfileOptionsQuery = `query QualityProfileOptions {
  qualityProfileSettings {
    profiles {
      id
      name
    }
  }
}`;

// A title's settings panel reads these separately: the media settings need
// settings access that someone who only manages titles does not have, and that
// must not cost them the quality profile choices.
/** The profile each library's titles use when they have none of their own. */
export const titleSettingsLibraryQualityProfilesQuery = `query TitleSettingsLibraryQualityProfiles($facet: MediaFacetValue) {
  libraries(facet: $facet, permission: MANAGE_TITLES) {
    id
    qualityProfileId
  }
}`;

export const titleSettingsQualityProfilesQuery = `query TitleSettingsQualityProfiles {
  qualityProfileSettings {
    profiles {
      id
      name
    }
  }
}`;

export const titleSettingsDefaultRootFolderQuery = `query TitleSettingsDefaultRootFolder($scope: ContentScopeValue!) {
  mediaSettings(scope: $scope) {
    libraryPath
  }
}`;

export const cutoffUnmetTitlesPageQuery = `query CutoffUnmetTitlesPage($facet: MediaFacetValue, $libraryIds: [ID!], $limit: Int!, $offset: Int!) {
  cutoffUnmetTitlesPage(facet: $facet, libraryIds: $libraryIds, limit: $limit, offset: $offset) {
    items {
      titleId
      titleName
      titleSlug
      titleFacet
      libraryId
      libraryName
      librarySlug
      episodeId
      seasonNumber
      episodeNumber
      currentTier
      targetTier
      convergenceState
      indexersCovered
      indexersRouted
      qualityProfile { key isMain qualityProfileName titleHasMultipleQualityProfiles }
    }
    totalCount
    hasMore
  }
}`;

export const downloadClientsInitQuery = `query DownloadClientsInit {
  downloadClientConfigs {${settingsDownloadClientFieldSelection}
  }
  downloadClientProviderTypes {${PROVIDER_TYPE_FIELDS}
    hostFsRequired
  }
  proxyConfigs {${proxyConfigFieldSelection}
  }
  runtimeInfo {
    runtimePathStyle
  }
}`;

export const libraryDownloadClientsQuery = `query LibraryDownloadClients {
  downloadClientConfigs {${downloadClientFieldSelection}
  }
}`;

/**
 * The settings page's refresh. It reads the same full selection the init query
 * does, so a save does not blank the columns the list renders (base URL,
 * status, the assigned proxy); the slim `DownloadClients` document stays for
 * callers that only need a name for an id.
 */
export const settingsDownloadClientsQuery = `query SettingsDownloadClients {
  downloadClientConfigs {${settingsDownloadClientFieldSelection}
  }
}`;

export const weaverLinkQuery = `query WeaverLink($clientId: ID!) {
  weaverLink(clientId: $clientId) {
    scope
    linkedAt
    problem {
      reason
      message
    }
  }
}`;

export const weaverLinkAvailabilityQuery = `query WeaverLinkAvailability($clientId: ID!) {
  weaverLinkAvailability(clientId: $clientId)
}`;

export const indexersInitQuery = `query IndexersInit($providerType: String) {
  indexers(providerType: $providerType) {${indexerFieldSelection}
  }
  proxyConfigs {${proxyConfigFieldSelection}
  }
  indexerProviderTypes {${PROVIDER_TYPE_FIELDS}
  }
}`;

export const setupWizardProviderTypesInitQuery = `query SetupWizardProviderTypesInit {
  downloadClientProviderTypes {${PROVIDER_TYPE_FIELDS}
    hostFsRequired
  }
  indexerProviderTypes {${PROVIDER_TYPE_FIELDS}
  }
  runtimeInfo {
    runtimePathStyle
  }
}`;

export const rootFoldersQuery = `query RootFolders($facet: MediaFacetValue!) {
  rootFolders(facet: $facet) { path isDefault }
}`;

export const mediaSettingsInitQuery = `query MediaSettingsInit($scope: ContentScopeValue!) {
  qualityProfileSettings {${qualityProfileSettingsFieldSelection}
  }
  mediaSettings(scope: $scope) {${mediaSettingsFieldSelection}
  }
  runtimeInfo {
    runtimePathStyle
  }
}`;

export const globalSearchInitQuery = `query GlobalSearchInit($includeMediaSettings: Boolean! = false) {
  qualityProfileSettings {${qualityProfileSettingsFieldSelection}
  }
  manageableLibraries: libraries(permission: MANAGE_TITLES) {
    id
    facet
    name
    slug
    isDefault
    qualityProfileId
    defaultMonitorType
    inheritedRequiredAudioLanguages
    inheritedPreferredAudioLanguages
    roots {
      id
      path
      isDefault
      availableBytes
    }
  }
  requestableLibraries: libraries(permission: REQUEST) {
    id
    facet
    name
    slug
    isDefault
    requestQualityProfileIds
    defaultMonitorType
    requestQualityProfileDefaultId
    inheritedRequiredAudioLanguages
    inheritedPreferredAudioLanguages
    roots {
      id
      path
      isDefault
    }
  }
  movieSettings: mediaSettings(scope: MOVIE) @include(if: $includeMediaSettings) {${mediaSettingsFieldSelection}
  }
  seriesSettings: mediaSettings(scope: SERIES) @include(if: $includeMediaSettings) {${mediaSettingsFieldSelection}
  }
  animeSettings: mediaSettings(scope: ANIME) @include(if: $includeMediaSettings) {${mediaSettingsFieldSelection}
  }
}`;

export const globalSearchRequesterInitQuery = `query GlobalSearchRequesterInit {
  qualityProfileSettings {${qualityProfileSettingsFieldSelection}
  }
  requestableLibraries: libraries(permission: REQUEST) {
    id
    facet
    name
    slug
    isDefault
    requestQualityProfileIds
    defaultMonitorType
    requestQualityProfileDefaultId
    inheritedRequiredAudioLanguages
    inheritedPreferredAudioLanguages
    roots {
      id
      path
      isDefault
    }
  }
}`;

export const requestableLibrariesQuery = `query RequestableLibraries {
  requestableLibraries: libraries(permission: REQUEST) {
    id
    facet
    name
    slug
    isDefault
    requestQualityProfileIds
    defaultMonitorType
    requestQualityProfileDefaultId
    inheritedRequiredAudioLanguages
    inheritedPreferredAudioLanguages
    roots {
      id
      path
      isDefault
    }
  }
}`;

// Batched query for routing page bootstrap.
export const routingPageInitQuery = `query RoutingPageInit($scopeId: ContentScopeValue!) {
  downloadClientConfigs {${downloadClientFieldSelection}
  }
  indexers {${indexerFieldSelection}
  }
  downloadClientRouting(scope: $scopeId) {${downloadClientRoutingFieldSelection}
  }
  indexerRouting(scope: $scopeId) {${indexerRoutingFieldSelection}
  }
}`;

// TLS settings query
export const tlsSettingsQuery = `query TlsSettings {
  serviceSettings {${serviceSettingsFieldSelection}
  }
}`;

// What saving a public URL would do, computed by the server without saving.
export const publicUrlChangePreviewQuery = `query PublicUrlChangePreview($publicUrl: String, $reset: Boolean) {
  publicUrlChangePreview(publicUrl: $publicUrl, reset: $reset) {
    normalizedPublicUrl
    error
    errorCode
    passkeyImpact
    currentPasskeyRpId
    nextPasskeyRpId
    passkeyUserCount
    passkeyOnlyUserCount
    acknowledgementRequired
  }
}`;

// Acquisition settings query
export const acquisitionSettingsQuery = `query AcquisitionSettings {
  acquisitionSettings {
    enabled
    pollIntervalSeconds
    walkIntervalSeconds
    walkIntensity
    longTailBackfillMaxScopesPerCycle
    longTailReconvergeDays
    stalledTorrentRecoveryEnabled
    stalledTorrentTimeoutHours
  }
}`;

// The Movie facet's availability gate settings.
export const movieAvailabilitySettingsQuery = `query MovieAvailabilitySettings {
  mediaSettings(scope: MOVIE) {
    scope
    defaultMovieAvailability
    movieReleaseMarket
    movieAvailabilityDelayDays
  }
}`;

// The availability threshold a movie added to this library inherits.
export const libraryDefaultMovieAvailabilityQuery = `query LibraryDefaultMovieAvailability($libraryId: ID!) {
  librarySettings(libraryId: $libraryId) {
    defaultMovieAvailability
  }
}`;

export const libraryMonitorSpecialsQuery = `query LibraryMonitorSpecials($libraryId: ID!) {
  librarySettings(libraryId: $libraryId) {
    monitorSpecials
  }
}`;

export const setupPrivacySettingsQuery = `query SetupPrivacySettings {
  generalSettings {
    personalizedDiscoveryEnabled
    srrdbFilenameRecoveryEnabled
    thediscdbLookupEnabled
  }
}`;

export const setupVisibilitySettingsQuery = `query SetupVisibilitySettings {
  generalSettings {
    disabledFacets
    hiddenSubsystems
  }
}`;

export const generalSettingsQuery = `query GeneralSettings {
  generalSettings {
    disabledFacets
    adultContentAllowed
    localNetworkAnnounceEnabled
    hiddenSubsystems
    apiExplorerEnabled
    experimentalFeaturesEnabled
    personalizedDiscoveryEnabled
    discoveryCountry
    srrdbFilenameRecoveryEnabled
    thediscdbLookupEnabled
    keepHistoryForever
    historyRetentionDays
    imageCacheMaxSizeMb
    effectiveImageCacheMaxSizeBytes
    effectiveImageCacheMaxSizeMb
    imageCacheMaxSizeEnvOverrideActive
    pluginHttpCaBundlePem
    pluginHttpTrustedCertificates {
      fingerprintSha256
      pem
    }
    metadataLanguage
  }
}`;

export const myUiSettingsQuery = `query MyUiSettings {
  myUiSettings {
    theme
    palette
    style
    dateTimeFormat
    highlightColor
    secondaryColor
    highContrastMode
    reduceMotion
    hideSponsorButton
    discoveryGridHideOwned
    discoveryGridHideRequested
    discoveryHideWatched
    discoveryShowAdult
    density
    sidebarMode
    defaultLandingView
    hiddenFacets
    restoreLastCatalogFilters
    language
    tableColumns {
      deviceClass
      facet
      tableViewMode
      columnId
      columnOrder
      visible
    }
    catalogViews {
      deviceClass
      facet
      viewMode
      sort {
        key
        direction
      }
    }
    tours {
      tourId
      outcome
    }
    dashboardLayouts {
      breakpoint
      columns
      items {
        panelId
        x
        y
        w
        h
        settings
      }
    }
  }
}`;

export const securitySettingsQuery = `query SecuritySettings {
  securitySettings {
    formLoginEnabled
    passwordMinLength
    sessionDurationDays
    skipLoginForLocalIps
    apiKeysRestrictToSystemSettingsUsers
    mcpEnabled
    mcpEnabledEnvOverride
    mfaRequireConfigStepUp
    mfaRequirePasswordLogin
    mfaRequireJellyfinLogin
    mfaRequireEmbyLogin
    localTrustAllowedHosts
    restrictLocalTrustToTrustedProxies
    effectiveFormLoginEnabled
    envOverrideActive
    envOverrideDescription
  }
}`;

export const oauthClientRegistrationsQuery = `query OAuthClientRegistrations {
  oauthClientRegistrations {
    clientId
    displayName
    redirectUris
    enabled
    source
    kind
  }
}`;

export const externalAuthRuntimeSettingsQuery = `query ExternalAuthRuntimeSettings {
  externalAuthRuntimeSettings {
    loginProviders
    linkingProviders
    connections {
      id
      provider
      displayName
      loginEnabled
      linkingEnabled
      embyConnectEnabled
    }
  }
}`;

export const linkedAccountsQuery = `query LinkedAccounts($userId: ID) {
  linkedAccounts(userId: $userId) {
    id
    userId
    provider
    connectionId
    externalUserId
    username
    displayName
    avatarUrl
    status
    verifiedAt
    lastLoginAt
    createdAt
    updatedAt
  }
}`;

export const externalAccountInvitesQuery = `query ExternalAccountInvites {
  externalAccountInvites {
    id
    userId
    provider
    connectionId
    externalUserId
    username
    displayName
    avatarUrl
    status
    verifiedAt
    lastLoginAt
    createdAt
    updatedAt
  }
}`;

export const autoBackupSettingsQuery = `query AutoBackupSettings {
  autoBackupSettings {
    enabled
    dailyTimeLocal
    autoBackupKeyPresent
    autoBackupDisabledMissingKeyNotice
    nextRunAt
  }
}`;

export const backupSettingsQuery = `query BackupSettings {
  backupSettings {
    customBackupPath
    defaultBackupPath
    effectiveBackupPath
  }
}`;

export const delayProfilesQuery = `query DelayProfiles {
  delayProfiles {
    id
    name
    usenetDelayMinutes
    torrentDelayMinutes
    enableUsenet
    enableTorrent
    preferredProtocol
    minAgeMinutes
    bypassScoreThreshold
    bypassIfHighestQuality
    appliesToFacets
    facetsUnreadable
    tags
    libraryIds
    priority
    enabled
  }
}`;

export const TITLE_TAG_DEFINITION_FIELDS = `
    id
    label
    description
    titleCount
    seriesMovieCount
    createdAt`;

/// Readable by any authenticated caller: the picker and the catalog filter both
/// need the vocabulary, and the vocabulary says nothing about any one title.
export const titleTagDefinitionsQuery = `query TitleTagDefinitions {
  titleTagDefinitions {${TITLE_TAG_DEFINITION_FIELDS}
  }
}`;

export const SEEDING_PROFILE_FIELDS = `
    id
    name
    ratio
    seedTimeMinutes
    seasonPackMode
    seasonPackRatio
    seasonPackSeedTimeMinutes
    honorTrackerMinimums
    goalMetAction
    neverRemove
    minimumSeeders
    postImportTracking`;

export const seedingProfilesQuery = `query SeedingProfiles {
  seedingProfiles {${SEEDING_PROFILE_FIELDS}
  }
}`;

export const defaultSeedingProfileQuery = `query DefaultSeedingProfile {
  defaultSeedingProfile {
    seedingProfileId
    minimumSeedersFloor
  }
}`;

export const libraryPathsQuery = `query LibraryPaths {
  libraryPaths {${libraryPathsFieldSelection}
  }
}`;

export const subtitleSettingsQuery = `query SubtitleSettings {
  subtitleSettings {${SUBTITLE_SETTINGS_FIELDS}
  }
}`;

export const SUBTITLE_LANGUAGE_PROFILE_FIELDS = `
    id
    name
    isDefault
    items {
      language {
        code
        hearingImpairedMode
        forced
      }
      audioCondition
    }
    cutoff
    cutoffPosition`;

/** The first page of the profiles, the libraries, and the profile each one
 *  names. */
export const subtitleLanguageProfilesQuery = `query SubtitleLanguageProfiles($limit: Int!) {
  subtitleLanguageProfiles(limit: $limit) {
    items {${SUBTITLE_LANGUAGE_PROFILE_FIELDS}
    }
    hasMore
    libraryProfiles {
      libraryId
      profileId
      profileName
    }
  }
  libraries {
    id
    name
    facet
  }
}`;

/** What names a library's subtitle profile: the libraries with one of their
 *  own, and the default profile, always first, that the others use. */
export const librarySubtitleProfileQuery = `query LibrarySubtitleProfile {
  subtitleSettings { enabled }
  subtitleLanguageProfiles(limit: 1) {
    items { name }
    libraryProfiles { libraryId profileName }
  }
}`;

/** A later page of the profiles alone. */
export const moreSubtitleLanguageProfilesQuery = `query MoreSubtitleLanguageProfiles($limit: Int!, $offset: Int!) {
  subtitleLanguageProfiles(limit: $limit, offset: $offset) {
    items {${SUBTITLE_LANGUAGE_PROFILE_FIELDS}
    }
    hasMore
  }
}`;

/** The first page of profiles a title can pick from, and the one it names
 *  and uses. */
export const titleSubtitleLanguageProfileQuery = `query TitleSubtitleLanguageProfile($titleId: ID!, $limit: Int!) {
  subtitleLanguageProfiles(limit: $limit) {
    items {
      id
      name
    }
    hasMore
  }
  titleSubtitleLanguageProfile(titleId: $titleId) {
    assignedProfileId
    effectiveProfileId
    effectiveProfileName
  }
}`;

/** A later page of profiles a title can pick from. */
export const moreSubtitleLanguageProfileOptionsQuery = `query MoreSubtitleLanguageProfileOptions($limit: Int!, $offset: Int!) {
  subtitleLanguageProfiles(limit: $limit, offset: $offset) {
    items {
      id
      name
    }
    hasMore
  }
}`;

/** One page of the Wanted subtitles list. */
export const subtitleMissingFilesQuery = `query SubtitleMissingFiles($facets: [MediaFacetValue!], $libraryIds: [ID!], $ocrState: SubtitleMissingOcrFilterValue!, $after: String, $limit: Int!, $withTotal: Boolean!) {
  subtitleMissingFiles(facets: $facets, libraryIds: $libraryIds, ocrState: $ocrState, after: $after, limit: $limit) {
    items {
      mediaFileId
      titleId
      titleName
      libraryId
      facet
      fileName
      missing {
        code
        hearingImpairedMode
        forced
      }
      state
      nextSearchAt
      ocrState
      ocrFailureReason
    }
    nextCursor
    totalCount @include(if: $withTotal)
  }
}`;

export const subtitleProviderTypesQuery = `query SubtitleProviderTypes {
  subtitleProviderTypes {${PROVIDER_TYPE_FIELDS}
  }
}`;

export const subtitleProviderConfigsQuery = `query SubtitleProviderConfigs($providerType: String) {
  subtitleProviderConfigs(providerType: $providerType) {${SUBTITLE_PROVIDER_CONFIG_FIELDS}
  }
}`;

const SUBTITLE_OCR_GENERATOR_FIELDS = `
    providerType
    languages`;

export const subtitleOcrGeneratorsQuery = `query SubtitleOcrGenerators {
  subtitleOcrGenerators {${SUBTITLE_OCR_GENERATOR_FIELDS}
  }
}`;

export const subtitleSettingsInitQuery = `query SubtitleSettingsInit {
  subtitleSettings {${SUBTITLE_SETTINGS_FIELDS}
  }
  subtitleOcrGenerators {${SUBTITLE_OCR_GENERATOR_FIELDS}
  }
  subtitleProviderTypes {${PROVIDER_TYPE_FIELDS}
  }
  subtitleProviderConfigs {${SUBTITLE_PROVIDER_CONFIG_FIELDS}
  }
}`;

// Batched query for download client routing: 2 requests → 1
export const downloadClientRoutingInitQuery = `query DownloadClientRoutingInit($scopeId: ContentScopeValue!) {
  downloadClientConfigs {${downloadClientFieldSelection}
  }
  downloadClientRouting(scope: $scopeId) {${downloadClientRoutingFieldSelection}
  }
}`;

/** The indexer fields a library's routing list shows. */
export const libraryIndexersQuery = `query LibraryIndexers {
  indexers {
    id
    name
    isEnabled
    capsCategories {
      code
      label
    }
  }
}`;

export const indexerRoutingQuery = `query IndexerRouting($scopeId: ContentScopeValue!) {
  indexerRouting(scope: $scopeId) {${indexerRoutingFieldSelection}
  }
}`;

export const downloadClientRoutingQuery = `query DownloadClientRouting($scopeId: ContentScopeValue!) {
  downloadClientRouting(scope: $scopeId) {${downloadClientRoutingFieldSelection}
  }
}`;

export const downloadClientRoutingAllScopesQuery = `query DownloadClientRoutingAllScopes {
  movie: downloadClientRouting(scope: MOVIE) {${downloadClientRoutingFieldSelection}
  }
  series: downloadClientRouting(scope: SERIES) {${downloadClientRoutingFieldSelection}
  }
  anime: downloadClientRouting(scope: ANIME) {${downloadClientRoutingFieldSelection}
  }
}`;

// Batched query for indexer routing: 2 requests → 1
export const indexerRoutingInitQuery = `query IndexerRoutingInit($scopeId: ContentScopeValue!) {
  indexers {${indexerFieldSelection}
  }
  indexerRouting(scope: $scopeId) {${indexerRoutingFieldSelection}
  }
}`;

export const indexerRoutingAllScopesQuery = `query IndexerRoutingAllScopes {
  movie: indexerRouting(scope: MOVIE) {${indexerRoutingFieldSelection}
  }
  series: indexerRouting(scope: SERIES) {${indexerRoutingFieldSelection}
  }
  anime: indexerRouting(scope: ANIME) {${indexerRoutingFieldSelection}
  }
}`;

/** The signed-in member's own list policy; NONE hides the Lists page. */
export const myListPolicyQuery = `query MyListPolicy {
  myListPolicy
}`;

export const meQuery = `query Me {
  me {
    id
    username
    hasPassword
    hasMfa
    hasPasskey
    accountKind
    appPermissions
    libraryPermissions {
      libraryId
      permissions
    }
  }
}`;

export const authRuntimeStateQuery = `query AuthRuntimeState {
  authRuntimeState {
    initialAuthenticationStage
    initialAuthenticationCodeRequired
    passwordMinLength
    effectiveFormLoginEnabled
    skipLoginForLocalIps
    deviceSession
    pairsDevices
    passkeyEnabled
    defaultPersistSession
    envOverrideActive
    mfaRequirePasswordLogin
    mfaRequireConfigStepUp
    mfaRequireJellyfinLogin
    bindEditable
    bindPinnedBy
  }
}`;

export const oauthAuthorizationClientQuery = `query OAuthAuthorizationClient($clientId: String!, $redirectUri: String!, $scope: String) {
  oauthAuthorizationClient(clientId: $clientId, redirectUri: $redirectUri, scope: $scope) {
    clientId
    displayName
    scope
  }
}`;

export const myPasskeysQuery = `query MyPasskeys {
  myPasskeys {
    id
    friendlyName
    createdAt
    lastUsedAt
  }
}`;

export const myOauthAppsQuery = `query MyOauthApps {
  myOauthApps {
    grantId
    clientId
    clientName
    authorizedAt
    lastUsedAt
  }
}`;

export const myApiKeysQuery = `query MyApiKeys {
  canCreateMyApiKeys
  myApiKeys {
    id label actor expiresAt revokedAt lastUsedAt createdAt provisioningSource
    accessKind mcpAccess appPermissions allLibrariesPermissions
    libraryPermissions { libraryId permissions }
  }
}`;

export const myTotpQuery = `query MyTotp {
  myTotp {
    enabled
    createdAt
    lastUsedAt
    recoveryCodesRemaining
  }
}`;

export const importHistoryQuery = `query ImportHistory($limit: Int) {
  importHistory(limit: $limit) {${IMPORT_HISTORY_FIELDS}
  }
}`;

export const importHistoryChangedSubscription = `subscription ImportHistoryChanged {
  importHistoryChanged
}`;

export const mediaRequestsChangedSubscription = `subscription MediaRequestsChanged {
  mediaRequestsChanged {
    eventId
    eventType
    requestId
    libraryId
  }
}`;

export const indexersChangedSubscription = `subscription IndexersChanged {
  indexersChanged
}`;

export const providerCatalogChangedSubscription = `subscription ProviderCatalogChanged {
  providerCatalogChanged
}`;

export const pluginInstallProgressSubscription = `subscription PluginInstallProgress($pluginId: ID!) {
  pluginInstallProgress(pluginId: $pluginId) {
    pluginId
    operationKind
    state
    label
    stepIndex
    stepCount
    message
    error
  }
}`;

const EXTERNAL_IMPORT_MONITOR_WARMUP_PROGRESS_FIELDS = `
    sessionId
    status
    phase
    startedAt
    updatedAt
    overallTotalKnown
    overallProgress { total completed failed }
    moviesTotalKnown
    moviesProgress { total completed failed }
    seriesTotalKnown
    seriesProgress { total completed failed }
    episodeFetchTotalKnown
    episodeFetchExpectedTotal
    episodeFetchExpectedMonitoredTotal
    episodeFetchProgress { total completed failed }
    snapshotBuildTotalKnown
    snapshotBuildProgress { total completed failed }
    matchedMovieCount
    matchedSeriesCount
    unmatchedMovieCount
    unmatchedSeriesCount
    ambiguousMovieCount
    ambiguousSeriesCount
    errorMessage
`;

export const externalImportArrSourceWarmupStatusQuery = `query ExternalImportArrSourceWarmupStatus($sessionId: ID!) {
  externalImportArrSourceWarmupStatus(sessionId: $sessionId) {${EXTERNAL_IMPORT_MONITOR_WARMUP_PROGRESS_FIELDS}
  }
}`;

export const externalImportWarmupStatusQuery = `query ExternalImportWarmupStatus($sessionId: ID!) {
  externalImportWarmupStatus(sessionId: $sessionId) {${EXTERNAL_IMPORT_MONITOR_WARMUP_PROGRESS_FIELDS}
  }
}`;

// Aggregated title-fetch progress across every per-instance warmup session,
// used to gate the Summary step.
export const externalImportAggregateWarmupProgressQuery = `query ExternalImportAggregateWarmupProgress($input: ExternalImportAggregateWarmupProgressInput!) {
  externalImportAggregateWarmupProgress(input: $input) {
    status
    titlesTotalKnown
    titlesFetched
    titlesTotal
    errorMessage
  }
}`;

export const externalImportMonitorWarmupProgressSubscription = `subscription ExternalImportMonitorWarmupProgress($sessionId: ID!) {
  externalImportMonitorWarmupProgress(sessionId: $sessionId) {${EXTERNAL_IMPORT_MONITOR_WARMUP_PROGRESS_FIELDS}
  }
}`;

// Minimal quality-profile list for the import wizard's per-library Quality step.
export const wizardQualityProfilesQuery = `query WizardQualityProfiles {
  qualityProfileSettings {
    globalProfileId
    globalScoringPersona
    profiles { id name }
  }
}`;

// Sensitive import-wizard draft (API keys / passwords) is stored server-side as
// a single owner-scoped, encrypted draft; the rest of the wizard stays in
// sessionStorage. Status never exposes secrets and is readable by anyone.
export const externalImportSetupSecretDraftStatusQuery = `query ExternalImportSetupSecretDraftStatus {
  externalImportSetupSecretDraftStatus {
    hasDraft
    ownedByCurrentUser
    updatedAt
  }
}`;

const EXTERNAL_RULE_IMPORT_FACT_FIELDS = `code message details`;
export const externalRuleImportStatusQuery = `query ExternalRuleImportStatus($runId: ID!) {
  externalRuleImportStatus(runId: $runId) {
    runId
    status
    active
    revision
    updatedAt
    source
    baseUrl
    phase
    reason
    message
    counts {
      total
      pending
      saved
      savedNeedsReview
      savedFailedTranslation
      skippedExists
      failed
    }
    items {
      key
      sourceName
      savedName
      ruleSetId
      state
      reason
      message
      facts { ${EXTERNAL_RULE_IMPORT_FACT_FIELDS} }
    }
    facts { ${EXTERNAL_RULE_IMPORT_FACT_FIELDS} }
  }
}`;

// Returns null when there is no draft or another user owns it.
export const externalImportSetupSecretDraftQuery = `query ExternalImportSetupSecretDraft {
  externalImportSetupSecretDraft {
    updatedAt
    instanceApiKeys { instanceId kind apiKey }
    downloadClientApiKeyOverrides { dedupKey apiKey }
    downloadClientPasswordOverrides { dedupKey password }
    indexerApiKeyOverrides { dedupKey apiKey }
  }
}`;

export const settingsChangedSubscription = `subscription SettingsChanged {
  settingsChanged
}`;

// The signed-in user's recent toasts: the whole list on subscribe and again
// on every change, from any of the user's devices.
export const toastHistorySubscription = `subscription ToastHistory {
  toastHistory {
    entries {
      key
      tone
      title
      description
      card {
        name
        year
        posterUrl
        releaseName
        titlePath
        activityPath
      }
      dismissedAt
      seen
    }
  }
}`;

// Unified reactive-refresh feed. Drives ReactiveRefresh v2 invalidation: a
// single subscription replaces the per-concern "poke" subscriptions. Passing
// `afterSequence` on (re)subscribe replays missed events from the store for
// lossless catch-up.
export const domainEventFeedSubscription = `subscription DomainEventFeed($afterSequence: Long) {
  domainEventFeed(afterSequence: $afterSequence) {
    sequence
    eventId
    occurredAt
    actorKind
    actorUserId
    actorDisplayName
    titleId
    facet
    eventType
    streamKind
    streamId
    payloadJson
  }
}`;

export const systemHealthQuery = `query SystemHealth {
  systemHealth {
    serviceReady
    dbPath
    datastoreEngine
    datastoreMigrationKey
    runtimePathStyle
    totalTitles
    monitoredTitles
    totalUsers
    titlesMovie
    titlesSeries
    titlesAnime
    titlesOther
    recentEvents
    recentEventPreview
    dbMigrationVersion
    indexerStats {
      indexerId
      indexerName
      queriesLast24H
      successfulLast24H
      failedLast24H
      lastQueryAt
      apiRequestsToday
      apiRequestsWindowStartedAt
      apiRequestsObservedSince
      apiCurrent
      apiMax
      grabCurrent
      grabMax
    }
  }
}`;

export const smgVersionCompatibilityNoticeQuery = `query SmgVersionCompatibilityNotice {
  smgVersionCompatibilityNotice {
    status
    minimumVersion
    yourVersion
    message
    upgradeDeadline
  }
}`;

export const smgScryerUpdateNoticeQuery = `query SmgScryerUpdateNotice {
  smgScryerUpdateNotice {
    available
    currentVersion
    latestVersion
    latestTag
    releaseUrl
    publishedAt
    checkedAt
  }
}`;

export const applicationUpgradeStatusQuery = `query ApplicationUpgradeStatus {
  applicationUpgradeStatus {
    currentVersion
    updateVersion
    updateTag
    updateAvailable
    installationKind
    managementOwner
    eligible
    eligibilityReason
    activeRun {
${JOB_RUN_FIELDS}
    }
    latestRun {
${JOB_RUN_FIELDS}
    }
  }
}`;

export const startApplicationUpgradeMutation = `mutation StartApplicationUpgrade($input: StartApplicationUpgradeInput!) {
  startApplicationUpgrade(input: $input) {
    jobRun {
${JOB_RUN_FIELDS}
    }
  }
}`;

export const scryerVersionQuery = `query ScryerVersion {
  scryerVersion
}`;

export const instanceFeaturesQuery = `query InstanceFeatures {
  instanceFeatures {
    apiExplorerEnabled
    experimentalFeaturesEnabled
    personalizedDiscoveryEnabled
    transcodingDisabledByEnvironment
    disabledFacets
    adultContentAllowed
    hiddenSubsystems
    viewableFacets
  }
}`;

export const serviceLogsQuery = `query ServiceLogs($limit: Int) {
  serviceLogs(limit: $limit) {
    generatedAt
    lines
    count
  }
}`;

export const serviceLogLinesSubscription = `subscription ServiceLogLines {
  serviceLogLines
}`;

export const wantedNavigationCountsQuery = `query WantedNavigationCounts($libraryIds: [ID!], $titleSearch: String, $titleFilter: TitleCatalogFilterInput, $itemTypes: [WantedItemTypeValue!], $excludeItemTypes: [WantedItemTypeValue!], $cutoffFacet: MediaFacetValue) {
  wantedItems(wantedKind: MISSING, facet: null, libraryIds: $libraryIds, titleSearch: $titleSearch, titleFilter: $titleFilter, itemTypes: $itemTypes, excludeItemTypes: $excludeItemTypes, limit: 1, offset: 0) {
    totalCount
  }
  cutoffUnmetTitlesPage(facet: $cutoffFacet, libraryIds: $libraryIds, limit: 1, offset: 0) {
    totalCount
  }
  pendingReleases(filter: null, limit: 1, offset: 0) {
    totalCount
  }
}`;

export const wantedItemsQuery = `query WantedItems($wantedKind: WantedKindValue!, $facet: MediaFacetValue, $libraryIds: [ID!], $titleSearch: String, $titleFilter: TitleCatalogFilterInput, $itemTypes: [WantedItemTypeValue!], $excludeItemTypes: [WantedItemTypeValue!], $limit: Int, $offset: Int) {
  wantedItems(wantedKind: $wantedKind, facet: $facet, libraryIds: $libraryIds, titleSearch: $titleSearch, titleFilter: $titleFilter, itemTypes: $itemTypes, excludeItemTypes: $excludeItemTypes, limit: $limit, offset: $offset) {
    items {
      id
      titleId
      titleName
      titleSlug
      titleFacet
      libraryId
      libraryName
      librarySlug
      episodeId
      collectionId
      seasonNumber
      episodeNumber
      mediaType
      lastSearchAt
      status
      currentScore
      standbyCount
      latestReleaseDecision {
        decision
        decisionCode
        createdAt
      }
      qualityProfile { key isMain qualityProfileName titleHasMultipleQualityProfiles }
      mismatchRecoveryEligible
      convergenceState
      indexersCovered
      indexersRouted
      recencyLane
      createdAt
      updatedAt
      movieAvailability {
        status
        effectiveDate
        estimated
        reason
      }
    }
    totalCount
    hasMore
  }
}`;

export const releaseDecisionsQuery = `query ReleaseDecisions($wantedItemId: ID!, $limit: Int) {
  wantedItem(id: $wantedItemId) {
    id
    releaseDecisions(limit: $limit) {
      items {
        id
        wantedItemId
        titleId
        releaseTitle
        releaseUrl
        releaseSizeBytes
        decision
        decisionCode
        candidateScore
        currentScore
        scoreDelta
        explanationJson
        decidedBy
        createdAt
      }
      hasMore
    }
  }
}`;

export const pluginsQuery = `query Plugins {
  plugins {
    id
    name
    description
    version
    latestVersion
    pluginType
    providerType
    author
    official
    publisher
    supportTier
    status
    docsUrl
    sourceRepo
    builtin
    sourceKind
    blockedReason
    blockedReasonCode
    bytes
    isInstalled
    isEnabled
    installedVersion
    updateAvailable
    installInProgress
    defaultBaseUrl
  }
  pluginCatalogStatus {
    refreshState
    githubAvailable
    lastCheckedAt
    outageMessage
    blockedActions
    restoreWarnings
    lastError
  }
}`;

export const backupsQuery = `query Backups {
  backups {${BACKUP_INFO_FIELDS}
  }
}`;

export const recycleBinSettingsQuery = `query RecycleBinSettings {
  recycleBinSettings {
    enabled
    path
    retentionDays
    freeSpace {
      enabled
      unit
      value
    }
    effectivePaths
    validationError
  }
}`;

/**
 * The verification depth applied to download-client import copies. Location
 * operations force full depth and ignore this.
 */
export const verificationSettingsQuery = `query VerificationSettings {
  verificationSettings {
    depth
  }
}`;

export const pluginAutoUpdateSettingsQuery = `query PluginAutoUpdateSettings {
  pluginAutoUpdateSettings {
    enabled
  }
}`;

export const dashboardRecycleBinQuery = `query DashboardRecycleBin {
  recycledItems(limit: 15, deletionWithinHours: 72) {
    items {
      id
      fileName
      sizeBytes
      titleName
      libraryName
      scheduledDeletionAt
    }
    totalCount
  }
}`;

/** One upcoming lifecycle actions panel: only what its rows show. */
export const dashboardLifecycleUpcomingQuery = `query DashboardLifecycleUpcoming($states: [LifecycleCandidateState!], $ruleStates: [LifecycleRuleState!], $actions: [LifecycleActionHead!], $limit: Int) {
  lifecycleInstanceGates {
    enabled
    actionsPaused
  }
  lifecycleCandidates(states: $states, ruleStates: $ruleStates, actions: $actions, limit: $limit) {
    id
    ruleName
    subjectKind
    subjectLabel
    titleName
    state
    actions {
      heads
    }
    dueAt
    heldSince
  }
}`;

/** The transcoding panel's jobs: counts, and the few it lists. */
export const dashboardTranscodeJobsQuery = `query DashboardTranscodeJobs($limit: Int!) {
  transcodeSummary {
    jobs {
      running
      queued
      paused
      waiting { waitingFor jobs }
    }
    runningJobs(limit: $limit) {
      id
      jobRunId
      stage
      progress { done total phase }
      subject { titleName seasonNumber episodeNumber }
    }
    failedCount
  }
}`;

/** Whether transcodes may run now, and the workers to run them. */
export const dashboardTranscodeCapacityQuery = `query DashboardTranscodeCapacity {
  transcodeSettings {
    allowedNow
    blockedBy
    changesAt
  }
  transcodeSummary {
    workers { online offline }
  }
}`;

/** Only what moves a listed transcode job. */
export const dashboardTranscodeRunEventsSubscription = `subscription DashboardTranscodeRunEvents {
  jobRunEvents {
    id
    jobKey
    status
    completedAt
    progress { done total phase }
  }
}`;

/** The disc reading panel: open imports, and the drives of its workers. */
export const dashboardDiscReadingQuery = `query DashboardDiscReading($first: Int!) {
  opticalImports(first: $first, state: OPEN) {
    items {
      id
      driveId
      discLabel
      state
      readPhase
      selectionPhase
      attentionCode
      readAttempts { attempt mostAttempts }
      totalBytes
      receivedBytes
      readerReadBytes
      readerTotalBytes
      readerPhase
      discPlace
      titleId
      titleName
      progress { state stageCounts { stage count } }
    }
    hasNextPage
  }
  opticalDrives {
    id
    workerId
    workerName
    state
    formats
    label
  }
}`;

export const recycledItemHistoryQuery = `query RecycledItemHistory($id: ID!) {
  recycledItemHistory(id: $id) {
    items {
      ${HISTORY_SCORING_FIELDS}
      qualityProfile { key isMain qualityProfileName titleHasMultipleQualityProfiles }
      id titleId titleName facet posterUrl episodeId episodeIds collectionId
      eventType actorKind actorUserId actorDisplayName
      sourceTitle displayTitle sourceSystem sourceRef sourceProvider sourceHint
      quality downloadId clientId clientName importId skipReason
      retryRequiresPassword failureReasonCode importSourceFault failureReason
      blocklistReason
      sourcePath destPath dataJson occurredAt createdAt
    }
    truncated
  }
}`;

export const recycledItemsQuery = `query RecycledItems($libraryIds: [ID!]) {
  recycledItems(libraryIds: $libraryIds) {
    items {
      id
      originalPath
      fileName
      sizeBytes
      titleId
      titleName
      titleFacet
      episodeId
      reason
      recycledAt
      scheduledDeletionAt
      mediaRoot
      libraryId
      libraryName
    }
    totalCount
  }
}`;

export const previewRestoreRecycledItemsQuery = `query PreviewRestoreRecycledItems($ids: [ID!]!) {
  previewRestoreRecycledItems(ids: $ids) {
    fingerprint
    items {
      id
      originalPath
      destinationOccupied
      badFileEntryId
    }
  }
}`;

export const ruleSetsQuery = `query RuleSets {
  ruleSets {
    id
    name
    description
    enabled
    priority
    evaluationPhase
    disabledReason
    disabledReasonCode
    exclusiveGroup
    appliedFacets
    isManaged
    managedKey
    managedTagFilter
    createdAt
    updatedAt
  }
}`;

export const ruleSetQuery = `query RuleSet($id: ID!) {
  ruleSet(id: $id) {
    id
    name
    description
    regoSource
    enabled
    priority
    evaluationPhase
    disabledReason
    disabledReasonCode
    exclusiveGroup
    appliedFacets
    facetsUnreadable
    isManaged
    managedKey
    managedTagFilter
    createdAt
    updatedAt
    builderModel
  }
}`;

// ── Lifecycle Rules ─────────────────────────────────────────────────

/// Everything a rule's source declares it can do. Shared by the rule list, the
/// rule detail and validation, which all render the same summary.
export const LIFECYCLE_DECLARED_ACTIONS_FIELDS = `
      heads
      destructive
      qualityProfiles
      addTags
      removeTags
      libraries
      roots
      notifications
      transcodeProfiles`;

/// What a rule decided for one subject, on preview rows and candidates.
export const LIFECYCLE_DECIDED_ACTIONS_FIELDS = `
      heads
      qualityProfile
      addTags
      removeTags
      library
      root
      notification
      transcodeProfile`;

export const LIFECYCLE_RULE_SET_FIELDS = `
    id
    name
    description
    state
    editedSinceEnabled
    systemOwned
    libraryIds
    currentRevisionNumber
    graceDays
    declaredActions {${LIFECYCLE_DECLARED_ACTIONS_FIELDS}
    }
    schedule {
      kind
      everySeconds
      timeLocal
      days
      expression
    }
    nextRunAt
    maxTitlesPerRun
    loadRefusal
    createdAt
    updatedAt`;

const lifecycleRuleRevisionFieldSelection = `
    id
    ruleSetId
    revisionNumber
    regoSource
    graceDays
    sourceContentHash
    createdBy
    createdAt`;

export const lifecycleRuleSetsQuery = `query LifecycleRuleSets {
  lifecycleRuleSets {${LIFECYCLE_RULE_SET_FIELDS}
  }
}`;

/// Detail payload shared by the rule-set query and every mutation that returns
/// a rule set with its current revision and declared actions.
export const LIFECYCLE_RULE_SET_DETAIL_FIELDS = `
    ruleSet {${LIFECYCLE_RULE_SET_FIELDS}
    }
    revision {${lifecycleRuleRevisionFieldSelection}
    }
    declaredActions {${LIFECYCLE_DECLARED_ACTIONS_FIELDS}
    }`;

/// Opening the editor is the one reader of the builder model, so it is
/// selected here and not on the mutation payloads that share the detail fields.
export const lifecycleRuleSetQuery = `query LifecycleRuleSet($id: ID!) {
  lifecycleRuleSet(id: $id) {${LIFECYCLE_RULE_SET_DETAIL_FIELDS}
    builderModel
  }
}`;

/// Tag names for the rule builder's tag pickers; nothing else about a tag
/// shows there.
export const ruleBuilderTagLabelsQuery = `query RuleBuilderTagLabels {
  titleTagDefinitions {
    label
  }
}`;

/// Users a condition on a user-id fact picks from. Needs user management.
export const ruleBuilderUserOptionsQuery = `query RuleBuilderUserOptions {
  users {
    id
    username
  }
}`;

/// Lists a condition on a list-id fact picks from.
/** Libraries by id, for a rule condition on a fact that holds a library id. */
export const ruleBuilderLibraryOptionsQuery = `query RuleBuilderLibraryOptions {
  libraries {
    id
    name
  }
}`;

export const ruleBuilderListOptionsQuery = `query RuleBuilderListOptions {
  listSubscriptions {
    id
    name
  }
}`;

/// The outputs one rule family's builder offers, read once per page.
export const ruleBuilderSchemaQuery = `query RuleBuilderSchema($family: String!) {
  ruleBuilderSchema(family: $family) {
    family
    outputs {
      id
      head
      labelKey
      helpKey
      valueKind
      options
      min
      max
      maxItems
      maxBytes
      pattern
      template
      perItem
      destructive
      variants
      conflictsWith
      actionLabelKey
      choice {
        actionLabelKey
        labelKey
      }
    }
    outputRules {
      rule
      of
    }
    subjects {
      id
      labelKey
      inputPath
      outputs
    }
  }
}`;

/// A sequence's steps and each step's latest checkpoint, reduced to what the
/// step-progress list shows. Shared by candidates and action runs.
const LIFECYCLE_SEQUENCE_FIELDS = `
    actionSequence {
      steps {
        id
        kind
        parameters {
          targetLibrary
          targetRoot
        }
      }
    }
    sequenceSteps {
      step {
        id
      }
      run {
        state
        holdReason
        error
        causeCode
      }
      receipts {
        jobRunId
        state
      }
    }`;

/// Candidates, soonest due first. The server returns none while lifecycle
/// is switched off for the instance.
export const lifecycleCandidatesQuery = `query LifecycleCandidates($ruleSetId: ID, $states: [LifecycleCandidateState!], $libraryId: ID, $limit: Int) {
  lifecycleCandidates(ruleSetId: $ruleSetId, states: $states, libraryId: $libraryId, limit: $limit) {
    id
    ruleSetId
    ruleName
    fileCount
    totalSizeBytes
    subjectKind
    subjectId
    subjectLabel
    titleId
    titleName
    state
    stateReason
    stateCauseCode
    reasonCodes
    actions {${LIFECYCLE_DECIDED_ACTIONS_FIELDS}
    }${LIFECYCLE_SEQUENCE_FIELDS}
    firstMatchedAt
    dueAt
    heldSince
  }
}`;

/// What enabling a destructive rule asks the operator to acknowledge: the same
/// candidates as the table, reduced to the fields the confirmation lists.
export const lifecycleArmingCandidatesQuery = `query LifecycleArmingCandidates($ruleSetId: ID, $limit: Int) {
  lifecycleCandidates(ruleSetId: $ruleSetId, limit: $limit) {
    id
    state
    subjectKind
    subjectLabel
    titleName
  }
}`;

export const lifecycleEvaluationRunsQuery = `query LifecycleEvaluationRuns($ruleSetId: ID, $limit: Int) {
  lifecycleEvaluationRuns(ruleSetId: $ruleSetId, limit: $limit) {
    id
    ruleSetId
    revisionNumber
    status
    startedAt
    evaluatedCount
    matchedCount
    noMatchCount
    unknownCount
    errorCount
    durationMs
    error
  }
}`;

export const lifecycleActionRunsQuery = `query LifecycleActionRuns($ruleSetId: ID, $candidateId: ID, $limit: Int) {
  lifecycleActionRuns(ruleSetId: $ruleSetId, candidateId: $candidateId, limit: $limit) {
    id
    detail
    subjectKind
    subjectLabel
    titleName
    actionKind${LIFECYCLE_SEQUENCE_FIELDS}
    attempt
    status
    holdReason
    error
    causeCode
    startedAt
  }
}`;

/// Reading the gates requires system-settings management. A reader without it
/// gets a GraphQL error rather than a partial answer, so the caller catches it
/// and renders the panel read-locked instead of failing the whole section.
export const lifecycleInstanceGatesQuery = `query LifecycleInstanceGates {
  lifecycleInstanceGates {
    enabled
    actionsPaused
  }
}`;

export const LIFECYCLE_EXCLUSION_FIELDS = `
    id
    ruleSetId
    subjectKind
    subjectLabel
    titleName
    reason
    createdAt`;

export const lifecycleExclusionsQuery = `query LifecycleExclusions($ruleSetId: ID) {
  lifecycleExclusions(ruleSetId: $ruleSetId) {${LIFECYCLE_EXCLUSION_FIELDS}
  }
}`;

// ── Request Rules ─────────────────────────────────────────────────────
//
// Request rules are saved disabled. An enabled rule covering the library
// decides a request; with none, the requester's library permission does.

/// Every head a request rule's source defines and the literals they carry.
export const REQUEST_DECLARED_ACTIONS_FIELDS = `
      heads
      qualityProfiles
      leaseDays
      monitors
      monitorSeasons
      requiredAudioLanguages
      preferredAudioLanguages
      disabledQualityProfiles
      addTags
      notifications`;

export const REQUEST_RULE_SET_FIELDS = `
    id
    name
    description
    enabled
    libraryIds
    declaredActions {${REQUEST_DECLARED_ACTIONS_FIELDS}
    }
    createdAt
    updatedAt`;

/// What an approval would be changed to, with the rule set that set each
/// value, for the surfaces that show it to a manager: the author preview and
/// the approver's queue.
export const REQUEST_SHAPING_FIELDS = `
      qualityProfile { value ruleSetName }
      leaseDays { value ruleSetName }
      monitor { value ruleSetName }
      monitorSeasons { value ruleSetName }
      requiredAudioLanguages { value ruleSetName }
      preferredAudioLanguages { value ruleSetName }
      disabledQualityProfiles { value ruleSetName }
      notifications { value ruleSetName }
      conflicts`;

const requestRuleRevisionFieldSelection = `
    id
    ruleSetId
    revisionNumber
    regoSource
    sourceContentHash
    createdBy
    createdAt`;

/// Detail payload shared by the rule-set query and every mutation that returns
/// a rule set with its current revision.
export const REQUEST_RULE_SET_DETAIL_FIELDS = `
    ruleSet {${REQUEST_RULE_SET_FIELDS}
    }
    revision {${requestRuleRevisionFieldSelection}
    }`;

/// The full trace, votes included. Only ever asked for on the surfaces that
/// carry the authority to see them: the recent-decisions table (catalog
/// settings), the author preview, and a request read by a manager of its
/// library. A requester asking the same question receives the same shape with
/// `votes` empty — there is no flag saying which you got.
export const REQUEST_RULE_DECISION_FIELDS = `
    id
    requestId
    evaluatedAt
    effectiveOutcome
    policyOutcome
    fallback
    fallbackReason
    inputSchemaVersion
    votes {
      ruleSetId
      ruleSetName
      revisionNumber
      vote
      held
      reasonCodes
      tags
      error
    }
    reasons {
      code
      holdReason
      ruleName
    }
    tags`;

export const requestRuleSetsQuery = `query RequestRuleSets {
  requestRuleSets {${REQUEST_RULE_SET_FIELDS}
  }
}`;

export const requestRuleSetQuery = `query RequestRuleSet($id: ID!) {
  requestRuleSet(id: $id) {${REQUEST_RULE_SET_DETAIL_FIELDS}
    builderModel
  }
}`;

export const requestRuleRevisionsQuery = `query RequestRuleRevisions($ruleSetId: ID!) {
  requestRuleRevisions(ruleSetId: $ruleSetId) {${requestRuleRevisionFieldSelection}
  }
}`;

export const requestRuleDecisionsQuery = `query RequestRuleDecisions($limit: Int, $outcome: RequestDecisionOutcomeValue) {
  requestRuleDecisions(limit: $limit, outcome: $outcome) {${REQUEST_RULE_DECISION_FIELDS}
  }
}`;

export const mediaIssueQueueQuery = `query MediaIssueQueue($libraryIds: [ID!]!, $status: MediaIssueStatusValue, $reporterUserId: ID, $limit: Int, $offset: Int) {
  mediaIssueQueue(libraryIds: $libraryIds, status: $status, reporterUserId: $reporterUserId, limit: $limit, offset: $offset) {
    id
    libraryId
    title { name year posterUrl backgroundUrl }
    fileName
    affectedEpisodes {
      id
      seasonNumber
      episodeNumber
      episodeLabel
      title
    }
    reasonCode
    remediation
    authorizedRemediation
    status
    executionStatus
    executionErrorCode
    details
    createdAt
    updatedAt
  }
}`;

/// The requester's own pre-flight. It takes the submit input verbatim, which is
/// what makes the answer it gives the same one the submit path will reach, and
/// it carries no field a vote could travel in.
export const previewMyRequestDecisionQuery = `query PreviewMyRequestDecision($input: SubmitMediaRequestInput!) {
  previewMyRequestDecision(input: $input) {
    outcome
    metadataPartial
    fallback
    fallbackReason
    tags
    reasons {
      code
      holdReason
      ruleName
    }
    shaping {
      qualityProfile { value }
      leaseDays { value }
      monitor { value }
      monitorSeasons { value }
      requiredAudioLanguages { value }
      preferredAudioLanguages { value }
      conflicts
    }
  }
}`;

export const TITLE_CLAIM_FIELDS = `
    id
    titleId
    libraryId
    producer
    producerRef
    kind
    state
    durationDays
    startsAt
    expiresAt
    createdBy
    createdAt
    updatedAt
    releasedReason`;

export const titleClaimsQuery = `query TitleClaims($titleId: ID!) {
  titleClaims(titleId: $titleId) {${TITLE_CLAIM_FIELDS}
  }
}`;

// ── Community Rule Packs ──────────────────────────────────────────────

export const rulePackRegistryQuery = `query RulePackRegistry {
  rulePackRegistry {
    id
    name
    description
    author
    version
    customizable
  }
}`;

export const rulePackTemplatesQuery = `query RulePackTemplates($packId: String!) {
  rulePackTemplates(packId: $packId) {
    id
    title
    description
    category
    appliedFacets
    defaultEnabled
  }
}`;

export const trackedRulePacksQuery = `query TrackedRulePacks {
  trackedRulePacks {
    packId
    name
    version
    digest
    revision
    availableVersion
    autoUpdate
    autoUpdateAvailable
    lastError
    lastUpdated
    customizable
    members {
      templateId
      ruleSetId
      removed
      enabled
      priority
      name
      description
      appliedFacets
      facetScope
      managedTagFilter
      tagFilterSupported
    }
  }
}`;

// ── Notifications ─────────────────────────────────────────────────────

export const notificationChannelsQuery = `query NotificationChannels {
  notificationChannels {${NOTIFICATION_CHANNEL_FIELDS}
  }
}`;

export const notificationTargetsQuery = `query NotificationTargets {
  notificationTargets {${NOTIFICATION_TARGET_FIELDS}
  }
}`;

export const notificationSubscriptionsQuery = `query NotificationSubscriptions {
  notificationSubscriptions {${NOTIFICATION_SUBSCRIPTION_FIELDS}
  }
}`;

export const notificationProviderTypesQuery = `query NotificationProviderTypes {
  notificationProviderTypes {${PROVIDER_TYPE_FIELDS}
  }
}`;

/** Installed notification providers and their events, for the media-server refresh offer. */
export const mediaServerRefreshProvidersQuery = `query MediaServerRefreshProviders {
  notificationProviderTypes {
    providerType
    supportedEvents
  }
}`;

export const notificationEventTypesQuery = `query NotificationEventTypes {
  notificationEventTypes
}`;

export const notificationsInitQuery = `query NotificationsInit {
  notificationChannels {${NOTIFICATION_CHANNEL_FIELDS}
  }
  mediaServerConnections {${MEDIA_SERVER_CONNECTION_FIELDS}
  }
  notificationTargets {${NOTIFICATION_TARGET_FIELDS}
  }
  notificationSubscriptions {${NOTIFICATION_SUBSCRIPTION_FIELDS}
  }
  notificationProviderTypes {${PROVIDER_TYPE_FIELDS}
  }
  notificationEventTypes
  runtimeInfo {
    runtimePathStyle
  }
}`;

// ── Metadata Gateway (proxied through backend) ────────────────────────

const METADATA_SEARCH_FIELDS = `
    tvdbId
    smgId
    tmdbId
    primarySource
    externalIds {
      source
      kind
      value
    }
    name
    imdbId
    slug
    type
    year
    status
    overview
    popularity
    posterUrl
    language
    runtimeMinutes
    sortTitle`;

export const searchMetadataQuery = `query SearchMetadata($query: String!, $type: MediaFacetValue!, $limit: Int, $language: String! = "eng", $year: Int) {
  searchMetadata(query: $query, type: $type, limit: $limit, language: $language, year: $year) {${METADATA_SEARCH_FIELDS}
  }
}`;

/// Single-facet search for a user with a library they can request into but
/// not view: the same results, plus the viewer's libraries that already hold
/// each one.
export const searchMetadataRequesterQuery = `query SearchMetadataRequester($query: String!, $type: MediaFacetValue!, $limit: Int, $language: String! = "eng", $year: Int) {
  searchMetadata(query: $query, type: $type, limit: $limit, language: $language, year: $year) {${METADATA_SEARCH_FIELDS}
    presentInLibraryIds
  }
}`;

export const pendingImportTitleSearchQuery = `query PendingImportTitleSearch($pendingImportId: ID!, $query: String!, $limit: Int = 8, $language: String! = "eng", $year: Int) {
  pendingImportTitleSearch(pendingImportId: $pendingImportId, query: $query, limit: $limit, language: $language, year: $year) {${METADATA_SEARCH_FIELDS}
    existingTitleId
  }
}`;

export const pendingImportCountsQuery = `query PendingImportCounts {
  pendingImportCounts {
    movie
    series
    anime
  }
}`;

export const navigationBadgeCountsQuery = `query NavigationBadgeCounts {
  navigationBadgeCounts {
    pendingImportCounts {
      movie
      series
      anime
    }
    pendingMediaRequestCounts {
      movie
      series
      anime
    }
    activityImportCount
    pluginUpdateCount
    pluginBlockedCount
    opticalDiscsWaitingCount
  }
}`;

export const pendingImportsQuery = `query PendingImports($facet: MediaFacetValue!, $libraryIds: [ID!], $status: PendingImportStatusValue! = PENDING, $limit: Int = 50, $offset: Int = 0) {
  pendingImports(facet: $facet, libraryIds: $libraryIds, status: $status, limit: $limit, offset: $offset) {
    totalCount
    hasMore
    items {
      id
      libraryId
      facet
      status
      titleId
      titleName
      titleSlug
      titleFolderPath
      displayName
      path
      folderPath
      query
      yearHint
      reason
      searchAttempts {
        query
        resultCount
        topResults
        summary
      }
    }
  }
}`;

export const pendingImportBindingPreviewQuery = `query PendingImportBindingPreview($pendingImportId: ID!) {
  pendingImportBindingPreview(pendingImportId: $pendingImportId) {
    title {
      id
      name
      facet
      monitored
    }
    file {
      filePath
      fileName
      sizeBytes
      parsedSeason
      parsedEpisodes
      parsedAbsoluteNumbers
      suggestedEpisodeIds
    }
    availableEpisodes {
      id
      titleId
      collectionId
      episodeType
      episodeNumber
      seasonNumber
      absoluteNumber
      episodeLabel
      title
      monitored
    }
  }
}`;

export const searchMetadataMultiQuery = `query SearchMetadataMulti($query: String!, $limit: Int, $language: String! = "eng") {
  searchMetadataMulti(query: $query, limit: $limit, language: $language) {
    movies {${METADATA_SEARCH_FIELDS}
    }
    series {${METADATA_SEARCH_FIELDS}
    }
    anime {${METADATA_SEARCH_FIELDS}
    }
  }
}`;

/// Global search for a user with a library they can request into but not
/// view: the same results, plus the viewer's libraries that already hold each
/// one, since the catalog search cannot see those libraries.
export const searchMetadataMultiRequesterQuery = `query SearchMetadataMultiRequester($query: String!, $limit: Int, $language: String! = "eng") {
  searchMetadataMulti(query: $query, limit: $limit, language: $language) {
    movies {${METADATA_SEARCH_FIELDS}
      presentInLibraryIds
    }
    series {${METADATA_SEARCH_FIELDS}
      presentInLibraryIds
    }
    anime {${METADATA_SEARCH_FIELDS}
      presentInLibraryIds
    }
  }
}`;

export const metadataMovieQuery = `query MetadataMovie($input: MetadataMovieInput!) {
  metadataMovie(input: $input) {
    tvdbId
    smgId
    tmdbId
    name
    slug
    year
    status
    overview
    posterUrl
    language
    runtimeMinutes
    sortTitle
    imdbId
    studio
    tmdbReleaseDate
  }
}`;

/** What a title's flyout shows of a movie: its description, artwork, ratings and genres. */
export const metadataMovieSummaryQuery = `query MetadataMovieSummary($input: MetadataMovieInput!) {
  metadataMovie(input: $input) {
    name
    year
    overview
    posterUrl
    backgroundUrl
    runtimeMinutes
    externalRatings {
      source
      value
      score
      normalized
      votes
      url
    }
    genresAndThemes
  }
}`;

/** The same for a series, without its seasons or episodes. */
export const metadataSeriesSummaryQuery = `query MetadataSeriesSummary($input: MetadataSeriesInput!) {
  metadataSeries(input: $input) {
    name
    year
    overview
    posterUrl
    backgroundUrl
    runtimeMinutes
    externalRatings {
      source
      value
      score
      normalized
      votes
      url
    }
    genresAndThemes
  }
}`;

/** The facts and cast the discovery title panel adds to a movie's item. */
export const metadataMoviePanelQuery = `query MetadataMoviePanel($input: MetadataMovieInput!) {
  metadataMovie(input: $input) {
    slug
    status
    runtimeMinutes
    studio
    tmdbReleaseDate
    credits {
      kind
      personName
      personOriginalName
      personImageUrl
      character
      language
      billingOrder
      episodeCount
    }
  }
}`;

/** The same for a series, with its season numbers and no episodes. */
export const metadataSeriesPanelQuery = `query MetadataSeriesPanel($input: MetadataSeriesInput!) {
  metadataSeries(input: $input) {
    slug
    status
    runtimeMinutes
    network
    firstAired
    seasons {
      number
    }
    credits {
      kind
      personName
      personOriginalName
      personImageUrl
      character
      language
      billingOrder
      episodeCount
    }
  }
}`;

/**
 * A movie's trailers, asked apart from the panel's facts so that a trailer
 * failure leaves the rest of the panel standing.
 */
const TITLE_WATCH_PROVIDER_FIELDS = `
    watchProviders {
      providerId
      name
      access
    }`;

export const metadataMovieWatchProvidersQuery = `query MetadataMovieWatchProviders($input: MetadataMovieInput!) {
  metadataMovie(input: $input) {${TITLE_WATCH_PROVIDER_FIELDS}
  }
}`;

export const metadataSeriesWatchProvidersQuery = `query MetadataSeriesWatchProviders($input: MetadataSeriesInput!) {
  metadataSeries(input: $input) {${TITLE_WATCH_PROVIDER_FIELDS}
  }
}`;

export const metadataMovieTrailersQuery = `query MetadataMovieTrailers($input: MetadataMovieInput!) {
  metadataMovie(input: $input) {
    trailers {
      site
      key
      url
      language
      name
      kind
      official
    }
  }
}`;

export const metadataSeriesTrailersQuery = `query MetadataSeriesTrailers($input: MetadataSeriesInput!) {
  metadataSeries(input: $input) {
    trailers {
      site
      key
      url
      language
      name
      kind
      official
    }
  }
}`;

export const metadataSeriesQuery = `query MetadataSeries($input: MetadataSeriesInput!) {
  metadataSeries(input: $input) {
    tvdbId
    smgId
    tmdbId
    name
    sortName
    slug
    year
    status
    firstAired
    overview
    network
    runtimeMinutes
    posterUrl
    country
    aliases
    seasons {
      tvdbId
      number
      label
      episodeType
    }
    animeMovies {
      name
      year
      associationConfidence
      continuityStatus
      placement
      externalIds {
        source
        value
      }
    }
    episodes {
      tvdbId
      tmdbId
      episodeNumber
      seasonNumber
      name
      aired
      runtimeMinutes
      isFiller
      imageUrl
    }
  }
}`;

export const pendingReleasesQuery = `query PendingReleases($filter: PendingReleaseFilterInput, $limit: Int, $offset: Int, $includeQualityProfile: Boolean! = false) {
  pendingReleases(filter: $filter, limit: $limit, offset: $offset) {
    items {
      id
      qualityProfile @include(if: $includeQualityProfile) { key isMain qualityProfileName titleHasMultipleQualityProfiles }
      wantedItemId
      titleId
      releaseTitle
      releaseUrl
      releaseSizeBytes
      releaseScore
      scoringLogJson
      indexerSource
      publishedAt
      seeders
      addedAt
      delayUntil
      lastDecision
      lastDecisionCode
      role
      status
    }
    hasMore
    totalCount
  }
}`;

export const calendarEpisodesQuery = `query CalendarEpisodes($startDate: Date!, $endDate: Date!, $libraryIds: [ID!], $filter: CalendarFilterInput) {
  calendarEpisodes(startDate: $startDate, endDate: $endDate, libraryIds: $libraryIds, filter: $filter) {
    id
    titleId
    libraryId
    libraryName
    librarySlug
    titleName
    titleSlug
    titleFacet
    seasonNumber
    episodeNumber
    episodeTitle
    overview
    imageUrl
    titleBackgroundUrl
    airDate
    airDateEstimated
    monitored
    playbackLinks {
      connectionId
      displayName
      provider
      href
    }
    mediaAvailability {
      state
      primaryQualityLabel
    }
  }
}`;

// ── Setup Wizard ──────────────────────────────────────────────────────

export const titleSearchSetupStatusQuery = `query TitleSearchSetupStatus {
  setupStatus {
    hasDownloadClients
  }
}`;

/** Whether setup is done, for the check every page load makes. */
export const setupCompleteQuery = `query SetupComplete {
  setupStatus {
    setupComplete
  }
}`;

export const setupStatusQuery = `query SetupStatus {
  setupStatus {
    setupComplete
    hasDownloadClients
    hasIndexers
  }
}`;

/** What a fresh setup has saved, for its last page. */
export const setupSummaryQuery = `query SetupSummary {
  qualityProfileSettings {
    profiles {
      id
      name
      criteria {
        qualityTiers
      }
    }
    categorySelections {
      scope
      effectiveProfileId
      inheritsGlobal
    }
    categoryPersonaSelections {
      scope
      effectivePersona
      inheritsGlobal
    }
  }
  libraries {
    id
    facet
    isDefault
    roots {
      id
      path
      isDefault
    }
  }
  downloadClientConfigs {
    name
  }
  indexers {
    name
  }
}`;

export const browsePathQuery = `query BrowsePath($path: String!, $includeFiles: Boolean) {
  browsePath(path: $path, includeFiles: $includeFiles) {
    name
    path
    isDirectory
  }
}`;

// The places the folder browser starts from, with what each is and its room.
export const storageLocationsQuery = `query StorageLocations($path: String!) {
  browsePath(path: $path) {
    path
    storageKind
    availableBytes
    totalBytes
  }
}`;

export const SCRIPT_SCHEDULE_FIELDS = `
      kind
      everySeconds
      timeLocal
      days
      expression
`;

export const POST_PROCESSING_SCRIPT_FIELDS = `
    id
    name
    description
    scriptType
    scriptContent
    appliedFacets
    facetsUnreadable
    executionMode
    timeoutSecs
    priority
    enabled
    debug
    language
    trigger
    schedule {${SCRIPT_SCHEDULE_FIELDS}    }
    runOnStartup
    createdAt
    updatedAt
`;

/** Scripts that run after an import, the ones the post-processing settings manage. */
export const postProcessingScriptsQuery = `query PostProcessingScripts {
  postProcessingScripts(trigger: POST_IMPORT) {${POST_PROCESSING_SCRIPT_FIELDS}  }
}`;

/** Scripts that run on their own schedule, listed on the Jobs page. */
export const scheduledScriptsQuery = `query ScheduledScripts {
  postProcessingScripts(trigger: SCHEDULE) {${POST_PROCESSING_SCRIPT_FIELDS}  }
}`;

export const validateScriptScheduleQuery = `query ValidateScriptSchedule($schedule: ScriptScheduleInput!) {
  validateScriptSchedule(schedule: $schedule) {
    valid
    error
    description
    nextRuns
  }
}`;

export const SCRIPT_INTERPRETER_SETTINGS_FIELDS = `
    python
    powershell
    batch
    go
`;

export const scriptInterpreterSettingsQuery = `query ScriptInterpreterSettings {
  scriptInterpreterSettings {${SCRIPT_INTERPRETER_SETTINGS_FIELDS}  }
}`;

/** Which script languages the host can run, for the settings page and the script editor. */
export const scriptInterpreterAvailabilityQuery = `query ScriptInterpreterAvailability {
  scriptInterpreterAvailability {
    containerized
    interpreters {
      language
      command
      status
      resolvedPath
    }
  }
}`;

export const postProcessingScriptRunsQuery = `query PostProcessingScriptRuns($scriptId: ID!, $limit: Int) {
  postProcessingScriptRuns(scriptId: $scriptId, limit: $limit) {
    id
    scriptId
    scriptName
    titleId
    titleName
    facet
    filePath
    status
    exitCode
    stdoutTail
    stderrTail
    durationMs
    startedAt
    completedAt
  }
}`;

export const externalSubtitlesQuery = `query ExternalSubtitles($titleId: ID!) {
  externalSubtitles(titleId: $titleId) {${EXTERNAL_SUBTITLE_FIELDS}
  }
}`;

export const titleHistoryQuery = `query TitleHistory($filter: TitleHistoryFilterInput!, $titleFilter: TitleCatalogFilterInput) {
  titleHistory(filter: $filter, titleFilter: $titleFilter) {
    items {
      ${HISTORY_SCORING_FIELDS}
      ${HISTORY_FILE_PLACEMENT_FIELDS}
      qualityProfile { key isMain qualityProfileName titleHasMultipleQualityProfiles }
      id
      titleId
      titleName
      facet
      posterUrl
      episodeId
      episodeIds
      collectionId
      eventType
      actorKind
      actorUserId
      actorDisplayName
      sourceTitle
      displayTitle
      sourceSystem
      sourceRef
      sourceProvider
      sourceHint
      quality
      downloadId
      clientId
      clientName
      importId
      skipReason
      retryRequiresPassword
      failureReason
    failureReasonCode
      importSourceFault
      blocklistReason
      sourcePath
      destPath
      dataJson
      occurredAt
      createdAt
    }
    hasMore
  }
}`;

export const mediaRequestsQuery = `query MediaRequests($facet: MediaFacetValue, $libraryIds: [ID!], $status: MediaRequestStatusValue, $requesterUserId: ID, $limit: Int, $offset: Int) {
  mediaRequests(facet: $facet, libraryIds: $libraryIds, status: $status, requesterUserId: $requesterUserId, limit: $limit, offset: $offset) {
    id
    libraryId
    facet
    status
    identityFingerprint
    title
    sortTitle
    slug
    posterUrl
    backgroundUrl
    year
    overview
    runtimeMinutes
    language
    contentStatus
    rating
    ratingSources
    externalRatings {
      source
      value
      score
      normalized
      votes
      url
    }
    requestedQualityProfileId
    requestedQualityProfileName
    requestedMonitorType
    requestedMonitorSelection {
      seasonNumbers
      seriesMovies {
        name
        externalIds {
          source
          value
        }
      }
    }
    resolvedByUserId
    resolvedAt
    createdTitleId
    approvedQualityProfileId
    approvedQualityProfileName
    externalIds {
      source
      kind
      value
    }
    requesters {
      userId
      username
      avatarUrl
      requestedAt
    }
    createdByUserId
    createdAt
    updatedAt
    requestedLeaseDays
    requestedRequiredAudioLanguages
    requestedPreferredAudioLanguages
    approvedLeaseDays
    policyTags
    lease {
      requestedDays
      approvedDays
      state
      startsAt
      expiresAt
    }
    decision {${REQUEST_RULE_DECISION_FIELDS}
      shaping {${REQUEST_SHAPING_FIELDS}
      }
    }
  }
}`;

/** Only what says which title a request is for and how it stands. */
export const ownMediaRequestStatesQuery = `query OwnMediaRequestStates($limit: Int) {
  myMediaRequests(limit: $limit) {
    id
    libraryId
    facet
    status
    createdTitleId
    externalIds {
      source
      kind
      value
    }
  }
}`;

export const myMediaRequestsQuery = `query MyMediaRequests($facet: MediaFacetValue, $libraryIds: [ID!], $status: MediaRequestStatusValue, $limit: Int, $offset: Int) {
  myMediaRequests(facet: $facet, libraryIds: $libraryIds, status: $status, limit: $limit, offset: $offset) {
    id
    libraryId
    facet
    status
    identityFingerprint
    title
    sortTitle
    slug
    posterUrl
    backgroundUrl
    year
    overview
    runtimeMinutes
    language
    contentStatus
    rating
    ratingSources
    externalRatings {
      source
      value
      score
      normalized
      votes
      url
    }
    requestedQualityProfileId
    requestedQualityProfileName
    requestedMonitorType
    requestedMonitorSelection {
      seasonNumbers
      seriesMovies {
        name
        externalIds {
          source
          value
        }
      }
    }
    resolvedByUserId
    resolvedAt
    createdTitleId
    approvedQualityProfileId
    approvedQualityProfileName
    externalIds {
      source
      kind
      value
    }
    requesters {
      userId
      username
      avatarUrl
      requestedAt
    }
    createdByUserId
    createdAt
    updatedAt
    requestedLeaseDays
    requestedRequiredAudioLanguages
    requestedPreferredAudioLanguages
    approvedLeaseDays
    policyTags
    lease {
      requestedDays
      approvedDays
      state
      startsAt
      expiresAt
    }
    decision {${REQUEST_RULE_DECISION_FIELDS}
    }
  }
}`;

// ── Dashboard ──────────────────────────────────────────────────────────────
// Split by refresh cadence rather than by panel: the overview is the slow
// half-page of counters and provider health, while requests, imports and the
// import history each refetch on their own when the operator acts on them.

export const dashboardOverviewQuery = `query DashboardOverview($activityWindowHours: Int!) {
  me {
    id
    username
  }
  navigationBadgeCounts {
    activityImportCount
    pendingMediaRequestCounts {
      movie
      series
      anime
    }
  }
  dashboardSummary {
    titlesMovie
    titlesSeries
    titlesAnime
    indexerStats {
      indexerId
      indexerName
      queriesLast24H
      failedLast24H
      grabsLast24H
      apiCurrent
      apiMax
    }
  }
  dashboardActivityStats(windowHours: $activityWindowHours) {
    current {
      grabbed
      upgraded
      imported
      importFailed
    }
    previous {
      grabbed
      upgraded
      imported
      importFailed
    }
  }
  indexers {
    id
    name
    providerType
    isEnabled
    lastHealthStatus
    lastErrorMessage
    lastErrorAt
    rateLimitedUntil
  }
  downloadClientConfigs {
    id
    name
    clientType
    isEnabled
    status
    lastError
    lastSeenAt
  }
}`;

export const dashboardStorageQuery = `query DashboardStorage {
  storageRoots {
    path
    libraryId
    libraryName
    facet
    usedBytes
    totalBytes
    capacityCaveat
    libraryBytes
    rootBytes
  }
}`;

export const dashboardPendingRequestsQuery = `query DashboardPendingRequests($limit: Int) {
  mediaRequests(status: PENDING, order: OLDEST_CREATED, limit: $limit) {
    id
    libraryId
    facet
    title
    year
    posterUrl
    requestedQualityProfileId
    requestedMonitorType
    createdAt
    requesters {
      userId
      username
      avatarUrl
    }
  }
  libraries(permission: MANAGE_TITLES) {
    id
    name
    facet
    qualityProfileId
    requestQualityProfileDefaultId
  }
}`;

export const dashboardRecentImportsQuery = `query DashboardRecentImports($limit: Int!) {
  dashboardRecentImports(limit: $limit) {
    id titleId titleName posterUrl facet libraryId kind quality sizeBytes occurredAt
    episode { id seasonNumber episodeNumber title overview imageUrl airDate }
  }
}`;

export const indexerDownloadClientMappingCatalogQuery = `query IndexerDownloadClientMappingCatalog {
  indexerDownloadClientMappingCatalog {
    clients {
      id
      name
      clientType
      isEnabled
      healthStatus
    }
    indexers {
      id
      name
      downloadClientId
      protocolFamilies
      supportsMapping
      compatibleClientIds
    }
    providerCompatibility {
      providerType
      protocolFamilies
      supportsMapping
      compatibleClientIds
    }
  }
}`;

const LOCATION_PLAN_ITEM_FIELDS = `
      kind
      titleId
      mediaFileId
      sourcePath
      destinationPath
      sizeBytes
      sameVolume
      reasonCode
      detail`;

export const locationOperationPreviewQuery = `query LocationOperationPreview($input: LocationOperationPreviewInput!) {
  locationOperationPreview(input: $input) {
    folders { titleId source destination }
    planFingerprint
    operationType
    mode
    sourceLibraryId
    destinationLibraryId
    sourceRootId
    destinationRootId
    selection
    counts {
      itemsTotal
      titlesTotal
      filesTotal
      bytesTotal
      byKind {
        kind
        count
      }
    }
    sections {
      kind
      itemsTotal
      bytesTotal
      complete
      items {${LOCATION_PLAN_ITEM_FIELDS}
      }
    }
    classification {
      titlesTotal
      blocksStart
      groups {
        class
        count
        complete
        titles {
          titleId
          class
          sourceLibraryId
          sourceRootId
          sourceFolderPath
          destinationLibraryId
          destinationRootId
          reasonCode
          reason
          destinationIdentityMatch
          mergeTargetTitleId
          mergeTargetTitleName
          sameNamedDestinationTitleId
          sameNamedDestinationTitleName
          ambiguousDestinationTitleIds
          ambiguousDestinationCandidates {
            titleId
            titleName
            sharedIdentities
          }
        }
      }
    }
    freeSpace {
      destinationRequiredBytes
      destinationTotalRequiredBytes
      destinationAvailableBytes
      recycleRequiredBytes
      recycleAvailableBytes
      sameVolumeMove
      recycleOnOtherVolume
      recycleSharesDestinationVolume
      recyclingAvailable
      probed
      sufficient
    }
    verification {
      depth
      files
      bytes
      applies
    }
    confirmation {
      requirement
      typedPhrase
      typedPrompt
    }
    warnings
    blocksStart
    merges {
      sourceTitleId
      destinationTitleId
      destinationTitleName
      sourceLibraryId
      destinationLibraryId
      blocked
      blockedRecords {
        table
        reason
        sourceId
        detail
      }
      mediaFilesRepointed
      roleChanges {
        fileId
        sourceEpisodeId
        destinationEpisodeId
        previousRole
        newRole
        reason
        detail
        episodeLabel
        fileName
      }
      historyRowsCarried
      sourceRecordsDropped
      qualityProfileBlocks {
        fileId
        fileName
        reasonCode
      }
    }
  }
}`;

export const LOCATION_OPERATION_FIELDS = `
    id
    operationType
    mode
    state
    initiatedByUserId
    sourceLibraryId
    destinationLibraryId
    sourceRootId
    destinationRootId
    planFingerprint
    verificationDepth
    verificationFallbackCount
    counters {
      titlesTotal
      titlesProcessed
      titlesBlocked
      filesTotal
      filesProcessed
      bytesTotal
      bytesProcessed
      merges
      dedups
      renames
      noOps
      unresolved
    }
    detail
    reasonCode
    jobRunId
    workflowOperationId
    cancelRequested
    cancelRequestedAt
    confirmedAt
    startedAt
    createdAt
    updatedAt
    completedAt
    titleCheckpoints {
      titleId
      sequence
      state
      classification
      sourceLibraryId
      sourceRootId
      sourceFolderPath
      destinationLibraryId
      destinationRootId
      destinationFolderPath
      mergedIntoTitleId
      mergedIntoTitleName
      filesTotal
      filesVerified
      bytesTotal
      bytesVerified
      detail
      reasonCode
      startedAt
      updatedAt
      completedAt
    }`;

export const locationOperationQuery = `query LocationOperation($id: ID!) {
  locationOperation(id: $id) {${LOCATION_OPERATION_FIELDS}
  }
}`;

const LOCATION_TRANSFER_FIELDS = `
  generation revision progressBasisPoints etaSeconds totalCount hasMore
  operation {${LOCATION_OPERATION_FIELDS}}
  titles { titleId name state filesTotal filesDone bytesTotal copyBytes verificationBytes copying verifying recording currentFile hasException }
`;
export const locationOperationRetrySelectionQuery = `query LocationOperationRetrySelection($id: ID!) {
  locationOperationRetrySelection(id: $id) {
    operationId
    mode
    verificationDepth
    destinationLibraryId
    destinationRootId
    titles { titleId titleName sourceLibraryId sourceRootId sourceFolderPath }
    catalogBlockedTitleIds
  }
}`;
export const locationTransferSummaryQuery = `query LocationTransferSummary($id: ID!) {
  locationTransferSummary(id: $id) {${LOCATION_TRANSFER_FIELDS}}
}`;
export const locationTransferPageQuery = `query LocationTransferPage($id: ID!, $offset: Int!) {
  locationTransferPage(id: $id, offset: $offset) {${LOCATION_TRANSFER_FIELDS}}
}`;
export const locationTransferSummarySubscription = `subscription LocationTransferSummaryLive($id: ID!) {
  locationTransferSummary(id: $id) {${LOCATION_TRANSFER_FIELDS}}
}`;
export const locationTransferPageSubscription = `subscription LocationTransferPageLive($id: ID!, $offset: Int!) {
  locationTransferPage(id: $id, offset: $offset) {${LOCATION_TRANSFER_FIELDS}}
}`;
const LOCATION_TRANSFER_FILE_FIELDS = `${LOCATION_TRANSFER_FIELDS}
  files { sourcePath originalDestinationPath destinationPath sizeBytes state copyBytes verificationBytes verificationTotalBytes reasonCode detail }
`;
export const locationTransferFilesQuery = `query LocationTransferFiles($id: ID!, $titleId: ID!, $offset: Int!) {
  locationTransferFiles(id: $id, titleId: $titleId, offset: $offset) {${LOCATION_TRANSFER_FILE_FIELDS}}
}`;
export const locationTransferFilesSubscription = `subscription LocationTransferFilesLive($id: ID!, $titleId: ID!, $offset: Int!) {
  locationTransferFiles(id: $id, titleId: $titleId, offset: $offset) {${LOCATION_TRANSFER_FILE_FIELDS}}
}`;
export const locationTransferTitleOutcomeQuery = `query LocationTransferTitleOutcome($id: ID!, $titleId: ID!) {
  locationTransferTitleOutcome(id: $id, titleId: $titleId) {
    detail
    refusalReason
    refusalFacts
  }
}`;

/**
 * Which files the operation renamed and deduplicated (FR-091). Read separately
 * from the operation row because the per-file identities live in the stored
 * plan, which the two-second progress poll has no reason to load.
 */
export const locationOperationAssetsQuery = `query LocationOperationAssets($id: ID!) {
  locationOperationAssets(id: $id) {
    operationId
    renamesTotal
    renamesDone
    dedupsTotal
    dedupsDone
    titles {
      titleId
      titleName
      sequence
      settled
      checkpointState
      renames {
        sourcePath
        sourceName
        destinationPath
        destinationName
        provenanceLabel
        mediaFileId
        sizeBytes
        done
      }
      dedups {
        sourcePath
        sourceName
        survivingPath
        survivingName
        done
      }
    }
  }
}`;

/**
 * The plan fields both root-scoped previews share (US4, US5). Narrower than the
 * move dialog's selection: a root-scoped plan has no per-title classification
 * entries to read, and the titles that need naming come from the accounting
 * ledger instead (FR-023).
 */
const LOCATION_ROOT_PLAN_FIELDS = `
    planFingerprint
    operationType
    mode
    sourceLibraryId
    destinationLibraryId
    sourceRootId
    destinationRootId
    counts {
      itemsTotal
      titlesTotal
      filesTotal
      bytesTotal
      byKind {
        kind
        count
      }
    }
    sections {
      kind
      itemsTotal
      bytesTotal
      complete
      items {${LOCATION_PLAN_ITEM_FIELDS}
      }
    }
    classification {
      titlesTotal
      blocksStart
      groups {
        class
        count
      }
    }
    freeSpace {
      destinationRequiredBytes
      destinationTotalRequiredBytes
      destinationAvailableBytes
      recycleRequiredBytes
      recycleAvailableBytes
      sameVolumeMove
      recycleOnOtherVolume
      recycleSharesDestinationVolume
      recyclingAvailable
      probed
      sufficient
    }
    verification {
      depth
      files
      bytes
      applies
    }
    confirmation {
      requirement
      typedPhrase
      typedPrompt
    }
    warnings
    blocksStart`;

/** The every-title ledger, with no exclude affordance to offer (FR-023). */
const LOCATION_TITLE_ACCOUNTING_FIELDS = `
    assignedTotal
    relocating
    catalogOnly
    blocked
    accountsForEveryTitle
    blocksStart
    blockedTitles {
      titleId
      titleName
      reason
      reasonCode
    }`;

/** FR-027's three buckets plus the directory facts cleanup may act on. */
const LOCATION_ROOT_CONTENT_FIELDS = `
    managed {
      class
      total
      bytesTotal
      complete
      entries {
        path
        sizeBytes
        class
        canonicalSidecar
      }
    }
    companions {
      class
      total
      bytesTotal
      complete
      entries {
        path
        sizeBytes
        class
        canonicalSidecar
      }
    }
    unknown {
      class
      total
      bytesTotal
      complete
      entries {
        path
        sizeBytes
        class
        canonicalSidecar
      }
    }
    unknownBytes
    blocksSourceRemoval
    entryCount
    prunableDirectories {
      total
      complete
      paths
    }
    retainedDirectories {
      total
      complete
      paths
    }`;

/** What happens to the old location afterwards (FR-028, FR-031, FR-087). */
const LOCATION_ROOT_RETIREMENT_FIELDS = `
    sourceRootPath
    destinationRootPath
    retireConfigurationAfterRecycling
    recycleAllowlistPaths {
      total
      complete
      paths
    }
    requiresVerificationBeforeSourceRemoval
    emptyDirectoriesOnly
    removableDirectories {
      total
      complete
      paths
    }
    retainedDirectories {
      total
      complete
      paths
    }
    permitsSourceRemoval
    blockers {
      code
      detail
    }`;

/**
 * FR-020's **Change root**, both destinations: replacing one root's path with a
 * new location, or folding it into another root of the same library.
 *
 * One query, because it is one settings action. Name exactly one of
 * `destinationPath` and `destinationRootId`; a path that is already a root of
 * this library resolves to that root and is planned as a fold. One payload,
 * too: `retention` comes back for a path change and `classification` /
 * `defaultTransfer` for a fold, so the branch the server planned is readable
 * off the response.
 */
export const locationRootScopePreviewQuery = `query LocationRootScopePreview($input: LocationRootScopePreviewInput!) {
  locationRootScopePreview(input: $input) {
    plan {${LOCATION_ROOT_PLAN_FIELDS}
    }
    accounting {${LOCATION_TITLE_ACCOUNTING_FIELDS}
    }
    retention {
      rootId
      keepsRootId
      wasLibraryDefault
      remainsLibraryDefault
      retainedRole
      retainedTitleAssignments
    }
    classification {
      movingIntoUnusedFolders
      mergingWithDestinationTitles
      folderNameCollisions
      mediaCollisions
      dedupEligibleFiles
      companionCollisions
      untrackedSourceEntries
      catalogOnly
      blocked
    }
    defaultTransfer {
      sourceWasDefault
      destinationWasDefault
      destinationBecomesDefault
      transfersTheDefault
    }
    content {${LOCATION_ROOT_CONTENT_FIELDS}
    }
    retirement {${LOCATION_ROOT_RETIREMENT_FIELDS}
    }
  }
}`;

const LIST_COUNTS_FIELDS = `
      total
      inLibrary
      added
      requested
      held
      filtered
      excluded
      unresolved`;

export const LIST_SUBSCRIPTION_FIELDS = `
    id
    scope
    name
    providerUrl
    source {
      provider
      sourceType
      params {
        key
        value
      }
    }
    kinds
    enabled
    mode
    routes {
      kind
      libraryId
      qualityProfileId
      rootFolderId
      monitorType
      minAvailability
      useSeasonFolders
      releaseNumbering
      tags
      requiredAudioLanguages
      preferredAudioLanguages
    }
    filters {
      facet
      matchAny
      minimums { source value }
      unresolvedLabels
      kind
      scale
      value
      from
      to
      values
    }
    maxPerSync
    onLeave
    intervalSeconds
    sync {
      state
      lastAt
      nextAt
      errorMessage
      errorAt
      pausedUntil
    }
    counts {${LIST_COUNTS_FIELDS}
    }
    createdAt
    updatedAt
    accountId`;

const LIST_PREVIEW_FIELDS = `
    recognized
    provider
    sourceType
    params {
      key
      value
    }
    name
    kinds
    total
    inLibrary
    filtered
    excluded
    unresolved
    wouldAdd {
      canonicalSmgId
      seriesMovieParentSmgId
      externalRatings { source value score normalized votes url }
      genresAndThemes
      originalLanguage
      releaseDate
      itemKey
      displayTitle
      year
      kind
      posterUrl
    }`;

export const LIST_EXCLUSION_FIELDS = `
    id
    kind
    externalIds {
      source
      value
    }
    displayTitle
    year
    scope
    subscriptionId
    subscriptionName
    createdAt`;

/** What an "Also exclude from lists" delete needs to know about a title. */
export const listExclusionTitleQuery = `query ListExclusionTitle($id: ID!) {
  title(id: $id) {
    id
    name
    facet
    year
    externalIds {
      source
      value
    }
  }
}`;

export const listProvidersQuery = `query ListProviders {
  listProviders {
    providerType
    name
    summary
    blurb
    tile {
      bg
      ink
      abbr
    }
    coverage
    groups {
      label
      authBadge
      items {
        id
        name
        description
        kinds
        sourceType
        params {
          key
          label
          type
          options
          required
        }
        personal
        defaultIntervalSeconds
      }
    }
    notes {
      tone
      textKey
    }
    configFields {
      key
      label
      helpText
      type
      required
      secret
      isSet
      value
      options {
        value
        label
      }
    }
    memberKey {
      label
      helpText
      helpUrl
      approval
    }
    urlPatterns {
      pattern
      sourceType
      captures {
        group
        param
      }
    }
  }
}`;

const LIST_PROVIDER_SETTINGS_FIELDS = `
    providerType
    fields {
      key
      label
      helpText
      type
      required
      secret
      isSet
      value
      options {
        value
        label
      }
    }`;

export const listProviderSettingsQuery = `query ListProviderSettings {
  listProviderSettings {${LIST_PROVIDER_SETTINGS_FIELDS}
  }
}`;

export const titleListMembershipsQuery = `query TitleListMemberships($id: ID!) {
  title(id: $id) {
    id
    listMemberships {
      subscriptionId
      name
      state
      addedByList
      leftAt
    }
  }
}`;

export const listSubscriptionsQuery = `query ListSubscriptions {
  listSubscriptions {${LIST_SUBSCRIPTION_FIELDS}
  }
}`;

export const listSubscriptionDetailQuery = `query ListSubscriptionDetail($id: ID!, $membershipLimit: Int!, $membershipOffset: Int!, $runLimit: Int!) {
  listSubscription(id: $id) {${LIST_SUBSCRIPTION_FIELDS}
  }
  listSubscriptionMemberships(id: $id, limit: $membershipLimit, offset: $membershipOffset) {
    totalCount
    items {
      itemKey
      rank
      season
      kind
      state
      stateReason
      displayTitle
      year
      smgTitleId
      externalIds { source kind value }
      titleId
      seriesMovieLinkId
      requestId
      addedByList
      firstSeenAt
      lastSeenAt
    }
  }
  listSyncRuns(subscriptionId: $id, limit: $runLimit) {
    id
    startedAt
    finishedAt
    outcome
    counts {${LIST_COUNTS_FIELDS}
    }
    errorMessage
  }
}`;

export const listSubscriptionPreviewQuery = `query ListSubscriptionPreview($id: ID!, $filters: [ListFilterInput!], $kinds: [MediaFacetValue!], $maxPerSync: Int) {
  listSubscriptionPreview(id: $id, filters: $filters, kinds: $kinds, maxPerSync: $maxPerSync) {${LIST_PREVIEW_FIELDS}
  }
}`;

export const listUrlPreviewQuery = `query ListUrlPreview($url: String!) {
  listUrlPreview(url: $url) {${LIST_PREVIEW_FIELDS}
  }
}`;

export const listSourcePreviewQuery = `query ListSourcePreview($input: ListSourceInput!, $filters: [ListFilterInput!]!, $kinds: [MediaFacetValue!], $maxPerSync: Int) {
  listSourcePreview(input: $input, filters: $filters, kinds: $kinds, maxPerSync: $maxPerSync) {${LIST_PREVIEW_FIELDS}
  }
}`;

export const listExclusionsQuery = `query ListExclusions {
  listExclusions {${LIST_EXCLUSION_FIELDS}
  }
}`;

export const listMemberPoliciesQuery = `query ListMemberPolicies {
  listMemberPolicies {
    user {
      id
      username
    }
    policy
    listRequestsLast30d
  }
}`;

export const listLibraryEpisodePoliciesQuery = `query ListLibraryEpisodePolicies {
  libraries(facet: ANIME, permission: MANAGE_LIBRARY) {
    id
    settings {
      monitorSpecials
      fillerPolicy
      recapPolicy
    }
  }
}`;

export const listRouteOptionsQuery = `query ListRouteOptions {
  qualityProfileSettings {
    profiles {
      id
      name
    }
  }
  libraries(permission: MANAGE_TITLES) {
    id
    facet
    name
    slug
    isDefault
    defaultMonitorType
    qualityProfileId
    inheritedRequiredAudioLanguages
    inheritedPreferredAudioLanguages
    roots {
      id
      path
      isDefault
    }
  }
}`;

const GRAB_CONFLICT_FIELDS = `
        titleId
        titleName
        downloadClientId
        downloadClientType
        downloadClientItemId
        sourceTitle
        sourceKind
        state
        replaceable`;

// The outcome of a finished background grab: what the matching synchronous
// mutation would have returned, or that mutation's error.
export const grabJobResultQuery = `query GrabJobResult($id: ID!) {
  grabJobResult(id: $id) {
    queued {
      status
      jobId
      titleId
      titleName
      sourceTitle
      sourceKind
      conflict {${GRAB_CONFLICT_FIELDS}
        scope {
          __typename
          ... on EpisodeScopePayload {
            episodeId
          }
          ... on EpisodeSetScopePayload {
            episodeIds
          }
          ... on SeriesMovieScopePayload {
            seriesMovieLinkId
          }
          ... on CollectionScopePayload {
            collectionId
          }
          ... on TitleScopePayload {
            wholeTitle
          }
          ... on OrphanScopePayload {
            orphaned
          }
        }
      }
    }
    unlinked {
      downloadId
      clientName
      sourceTitle
    }
    standby {
      grabbed
      conflicts {${GRAB_CONFLICT_FIELDS}
      }
      cancelled {${GRAB_CONFLICT_FIELDS}
      }
      cancelFailed {${GRAB_CONFLICT_FIELDS}
      }
    }
    pending {
      id
      grabbed
    }
  }
}`;

export const libraryFullHashBackfillQuery = `query LibraryFullHashBackfill {
  libraries(permission: MANAGE_LIBRARY) {
    id
    fullHashBackfillEnabled
  }
}`;

export const manualImportVerdictsQuery = `query ManualImportVerdicts($selectionId: ID!, $files: [ManualImportVerdictRequestInput!]!) {
  manualImportVerdicts(selectionId: $selectionId, files: $files) {
    candidateId
    episodeIds
    verdict
  }
}`;

const OVERLAY_PASS_FIELDS = "queued running total processed rendered failed";

const OVERLAY_COUNTS_FIELDS = "enabledTitles rendered failed noArtwork";

export const overlayPassQuery = `query OverlayPass {
  overlayPass {${OVERLAY_PASS_FIELDS}}
}`;

/** Only the counts and the pass, after a change that moves them. */
export const overlayProgressQuery = `query OverlayProgress {
  overlays {
    counts {${OVERLAY_COUNTS_FIELDS}}
    pass {${OVERLAY_PASS_FIELDS}}
  }
}`;

/** Disk space one library's posters are estimated to take, before they are switched on. */
export const overlayPosterDiskEstimateQuery = `query OverlayPosterDiskEstimate($libraryId: ID!) {
  overlayDiskEstimate(libraryId: $libraryId) { posters { items bytes } }
}`;

/** Disk space one library's episode images are estimated to take, before they are switched on. */
export const overlayEpisodeDiskEstimateQuery = `query OverlayEpisodeDiskEstimate($libraryId: ID!) {
  overlayDiskEstimate(libraryId: $libraryId) { episodes { items bytes } }
}`;

/**
 * Episode stills that failed to fetch, per library with episode overlays on,
 * read when the overlay settings open. Reads the failed rows only.
 */
export const overlayEpisodeMasterFailuresQuery = `query OverlayEpisodeMasterFailures {
  overlayEpisodeMasters { libraryId failed topFailureReason }
}`;

/**
 * Episode still counts per library, read only when the operator asks for
 * them: the server counts every episode of those libraries.
 */
export const overlayEpisodeMasterCountsQuery = `query OverlayEpisodeMasterCounts {
  overlayEpisodeMasters { libraryId withFile ready pending }
}`;

/** One template with its SVG, when it is opened for editing. */
export const overlayTemplateQuery = `query OverlayTemplate($id: ID!) {
  overlayTemplate(id: $id) { id name svg shape countdownStyle isDefault }
}`;

/** A shape's default template as Scryer ships it, read when a template is started from it. */
export const overlayShippedTemplateQuery = `query OverlayShippedTemplate($shape: OverlayTemplateShape!) {
  overlayShippedTemplate(shape: $shape) { svg countdownStyle }
}`;

export const plexCollectionListsQuery = `query PlexCollectionLists {
  plexCollectionLists {
    subscriptionId name enabled titles pushedItems failedItems lastError
    provider slot position sortTitle
    posterEnabled posterBackground posterText posterLogoAvailable
    posterLogoSource posterCustomLogo
  }
}`;

/** Mirrored lists for the collection poster settings, with the server's limits on their fields. */
export const collectionPostersQuery = `query CollectionPosters {
  plexCollectionLists {
    subscriptionId name enabled provider
    posterEnabled posterBackground posterText posterLogoAvailable
    posterLogoSource posterCustomLogo
  }
  overlayLimits { collectionPosterTextMaxChars collectionLogoMaxBytes }
}`;

export const previewPlexCollectionPosterQuery = `query PreviewPlexCollectionPoster($input: PlexCollectionPosterInput!) {
  previewPlexCollectionPoster(input: $input) { image error errorReason }
}`;

export const overlaysQuery = `query Overlays {
  overlays {
    settings { reconcileIntervalSeconds showDeletionDates }
    libraries { libraryId libraryName facet enabled episodesEnabled episodesOffered templateId episodeTemplateId }
    templates { id name shape contentHash isDefault }
    counts {${OVERLAY_COUNTS_FIELDS}}
    pass {${OVERLAY_PASS_FIELDS}}
    countdownStyles { style }
    templateSpecVersion
    templateFields
    sampleOptions {
      resolutions { token label }
      hdr { token label }
      audio { token label }
      audioChannels
      seriesStatus { token label }
      videoCodec { token label }
      source { token label }
      frameRate { token label }
      aspectRatio { token label }
      streamingOriginal { token label }
    }
  }
}`;

export const previewOverlayTemplateQuery = `query PreviewOverlayTemplate($input: PreviewOverlayTemplateInput!) {
  previewOverlayTemplate(input: $input) {
    image
    backgroundUrl
    libraryPoster
    posterTitleId
    posterTitleName
    error
    errorReason
  }
}`;

export const overlayTemplateThumbnailsQuery = `query OverlayTemplateThumbnails($input: OverlayTemplateThumbnailsInput!) {
  overlayTemplateThumbnails(input: $input) { templateId image }
}`;

export const validateOverlayTemplateQuery = `query ValidateOverlayTemplate($svg: String!) {
  validateOverlayTemplate(svg: $svg) { valid error errorReason }
}`;

export const posterPushTargetsQuery = `query PosterPushTargets {
  posterPushTargets {
    connectionId displayName provider silo enabled available pushed changed failed
    itemBadges { kind badged unsupported skipped changed failed }
  }
}`;

export const downloadRemovalOptionsQuery = `query DownloadRemovalOptions($input: DownloadRemovalOptionsInput!) {
  downloadRemovalOptions(input: $input) {
    deleteFilesAvailable
    deleteFilesUnavailableReason
    deleteFilesByDefault
  }
}`;

/** Every artwork of one kind the title can use, for the artwork picker. */
export const titleArtworkQuery = `query TitleArtwork($titleId: ID!, $kind: TitleArtworkKindValue!) {
  titleArtwork(titleId: $titleId, kind: $kind) {
    kind
    hasChoice
    options {
      id
      thumbnailUrl
      source
      language
      width
      height
      automatic
      chosen
      unavailable
      listed
    }
  }
}`;

/** Whether the title uses a picked poster and background, for its settings row. */
export const titleArtworkChoicesQuery = `query TitleArtworkChoices($titleId: ID!) {
  poster: titleArtwork(titleId: $titleId, kind: POSTER) {
    hasChoice
  }
  background: titleArtwork(titleId: $titleId, kind: BACKGROUND) {
    hasChoice
  }
}`;

export const singleSignOnSignInQuery = `query SingleSignOnSignIn {
  singleSignOnSignIn {
    displayName
  }
}`;

/** The provider's name, and whether this user may confirm a protected
 *  change there instead of with Scryer's own second factor. */
export const oidcStepUpOfferQuery = `query OidcStepUpOffer {
  singleSignOnSignIn {
    displayName
  }
  oidcStepUpOffered
}`;

export const OIDC_PROVIDER_FIELDS = `
    id
    displayName
    enabled
    issuer
    clientId
    clientSecretSet
    groupsClaim
    requiredGroup
    addNewUsers
    caCertificatePem
    requireSecondFactor
    callbackUrl
    startingGroupIds
    mappings {
      providerGroup
      groupId
    }`;

export const oidcSettingsQuery = `query OidcSettings {
  oidcSettings {
    callbackUrl
    provider {${OIDC_PROVIDER_FIELDS}
    }
  }
}`;

/** How many people lose single sign-on if the provider is removed or its
 *  issuer changes, asked for only when a confirmation needs it. */
export const oidcLinkedAccountCountQuery = `query OidcLinkedAccountCount {
  oidcSettings {
    linkedAccountCount
  }
}`;

export const singleSignOnSignOutUrlQuery = `query SingleSignOnSignOutUrl {
  singleSignOnSignOutUrl
}`;

export const devicePairingModeQuery = `query DevicePairingMode {
  authRuntimeState {
    deviceSession
    pairsDevices
  }
}`;

export const pairedDevicesQuery = `query PairedDevices {
  pairedDevices {
    id
    browser
    platform
    createdAt
  }
}`;

// ── The app on a television ─────────────────────────────────
// Each TV screen reads only what it draws.

/** A row or a grid page of posters. The totals are read with a page that asks. */
export const tvTitlesQuery = `query TvTitles(
  $facet: MediaFacetValue!, $sort: TitleCatalogSortInput,
  $limit: Int!, $offset: Int!, $withTotals: Boolean! = false
) {
  titles(facet: $facet, sort: $sort, limit: $limit, offset: $offset) {
    items {
      id
      name
      year
      posterUrl
      backgroundUrl
      createdAt
      runtimeMinutes
      mediaResolution
      mediaHdr
      sizeBytes
    }
    hasMore
    totalCount @include(if: $withTotals)
    managedBytes @include(if: $withTotals)
  }
}`;

/** One title as the TV shows it. Files are read for a film, seasons for a show. */
export const tvTitleQuery = `query TvTitle($id: ID!, $withFiles: Boolean!, $withSeasons: Boolean!) {
  title(id: $id) {
    id
    name
    facet
    libraryId
    year
    overview
    posterUrl
    backgroundUrl
    runtimeMinutes
    monitored
    certificationLabel
    mediaResolution
    mediaHdr
    mediaAudioCodec
    ratings {
      rating
    }
    playbackLinks {
      connectionId
      displayName
      href
      appHref
    }
    mediaFiles @include(if: $withFiles) {
      id
      filePath
      sizeBytes
      qualityLabel
      videoCodec
      videoHeight
      videoHdrFormat
      audioCodec
      audioChannels
      subtitleLanguages
    }
    collections @include(if: $withSeasons) {
      id
      collectionType
      collectionIndex
      label
      posterUrl
      monitored
      episodesOnDisk
      episodesExpected
      episodesAired
    }
  }
}`;

/**
 * What a TV offers when adding a title to one facet: the quality profiles by
 * name, the default the server resolved for each scope, and the libraries
 * the viewer may add to with their folders.
 */
export const tvAddConfigQuery = `query TvAddConfig($facet: MediaFacetValue!) {
  qualityProfileSettings {
    globalProfileId
    profiles {
      id
      name
    }
    categorySelections {
      scope
      effectiveProfileId
    }
  }
  libraries(facet: $facet, permission: MANAGE_TITLES) {
    id
    name
    isDefault
    qualityProfileId
    defaultMonitorType
    inheritedRequiredAudioLanguages
    inheritedPreferredAudioLanguages
    roots {
      id
      path
      isDefault
      availableBytes
    }
  }
}`;

/** What is downloading, for the home screen's row. */
export const tvDownloadsQuery = `query TvDownloads($limit: Int!, $filters: [DownloadActivityFilterValue!]) {
  downloadQueuePage(limit: $limit, filters: $filters) {
    items {
      id
      titleId
      titleName
      facet
      progressPercent
    }
    totalCount
  }
}`;

export const tvActivityQuery = `query TvActivity($limit: Int!, $filters: [DownloadActivityFilterValue!]) {
  downloadQueuePage(limit: $limit, filters: $filters) {
    items {
      id
      titleId
      titleName
      facet
      displayState
      progressPercent
      sizeBytes
      remainingSeconds
      clientName
    }
    totalCount
  }
}`;

/** The newest finished downloads, for the list under the running ones. */
export const tvFinishedQuery = `query TvFinished($filter: TitleHistoryFilterInput!) {
  titleHistory(filter: $filter) {
    items {
      id
      titleId
      titleName
      displayTitle
      facet
      posterUrl
      eventType
      quality
      occurredAt
    }
  }
}`;

/** Library titles matching what was typed, as the TV's posters read them. */
export const tvSearchTitlesQuery = `query TvSearchTitles($query: String!, $limit: Int!) {
  titles(query: $query, limit: $limit) {
    items {
      id
      name
      facet
      year
      posterUrl
      backgroundUrl
      createdAt
      runtimeMinutes
      mediaResolution
      mediaHdr
      sizeBytes
    }
  }
}`;

/** Which of a search's found titles the library already holds. */
export const tvOwnedTitlesQuery = `query TvOwnedTitles($smg: [String!]!, $tvdb: [String!]!) {
  bySmg: titlesByExternalIds(source: "smg", values: $smg) {
    id
    externalIds {
      source
      value
    }
  }
  byTvdb: titlesByExternalIds(source: "tvdb", values: $tvdb) {
    id
    externalIds {
      source
      value
    }
  }
}`;

/** The TV calendar: only what one row shows and what opens its title. */
export const tvCalendarQuery = `query TvCalendar($startDate: Date!, $endDate: Date!) {
  calendarEpisodes(startDate: $startDate, endDate: $endDate) {
    id
    titleId
    libraryId
    titleName
    titleFacet
    seasonNumber
    episodeNumber
    episodeTitle
    imageUrl
    titleBackgroundUrl
    airDate
    airDateEstimated
    monitored
    mediaAvailability {
      state
    }
  }
}`;

/** A show's seasons by number, to open the one a calendar episode is in. */
export const tvSeasonPlacesQuery = `query TvSeasonPlaces($id: ID!) {
  title(id: $id) {
    id
    collections {
      id
      collectionType
      collectionIndex
    }
  }
}`;

/** The TV settings screen's heading. */
export const tvSettingsQuery = `query TvSettings {
  scryerVersion
}`;

/** Whether the TV can let other devices on the network reach Scryer. */
export const tvNetworkChoiceQuery = `query TvNetworkChoice {
  serviceSettings {
    bindEditable
  }
}`;

/** Posters of what is popular now, for TV setup's wall and cards. */
export const tvSetupPostersQuery = `query TvSetupPosters {
  discoveryHomeCards(input: { includePersonalized: false, limitPerSection: 20 }) {
    publicSections {
      items {
        targetKey
        targetKind
        contentType
        posterUrl
        isAdult
      }
    }
  }
}`;

/** The folders a TV lists under Storage: where, whose, and how full. */
export const tvStorageQuery = `query TvStorage {
  storageRoots {
    path
    libraryName
    usedBytes
    totalBytes
  }
}`;

/** A season's episodes on the TV: the row, and whether the file is here. */
export const tvSeasonQuery = `query TvSeason($id: ID!) {
  collectionById(id: $id) {
    id
    episodes {
      id
      episodeNumber
      title
      airDate
      overview
      imageUrl
      monitored
      mediaAvailability {
        state
      }
      playbackLinks {
        connectionId
        displayName
        href
        appHref
      }
    }
  }
}`;

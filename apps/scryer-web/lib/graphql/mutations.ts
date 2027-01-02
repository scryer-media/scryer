import {
  ACTIVITY_JOB_RUN_FIELDS,
  BACKUP_INFO_FIELDS,
  INDEXER_SEARCH_EXTRA_RESULT_FIELDS,
  JOB_RUN_FIELDS,
  LOCATION_OPERATION_FIELDS,
  LIFECYCLE_EXCLUSION_FIELDS,
  LIFECYCLE_DECIDED_ACTIONS_FIELDS,
  LIFECYCLE_DECLARED_ACTIONS_FIELDS,
  LIFECYCLE_RULE_SET_DETAIL_FIELDS,
  LIFECYCLE_RULE_SET_FIELDS,
  MEDIA_SERVER_CONNECTION_FIELDS,
  OIDC_PROVIDER_FIELDS,
  POST_PROCESSING_SCRIPT_FIELDS,
  PROVIDER_CONFIG_VALUE_FIELDS,
  QUALITY_PROFILE_SEARCH_RESULTS_SELECTION,
  RELEASE_SEARCH_RESULT_FIELDS,
  REQUEST_DECLARED_ACTIONS_FIELDS,
  REQUEST_RULE_DECISION_FIELDS,
  REQUEST_RULE_SET_DETAIL_FIELDS,
  REQUEST_RULE_SET_FIELDS,
  REQUEST_SHAPING_FIELDS,
  SCRIPT_INTERPRETER_SETTINGS_FIELDS,
  SEEDING_PROFILE_FIELDS,
  SUBTITLE_PROVIDER_CONFIG_FIELDS,
  SUBTITLE_SETTINGS_FIELDS,
  TITLE_CLAIM_FIELDS,
  TITLE_MUTATION_RESULT_FIELDS,
  TITLE_TAG_DEFINITION_FIELDS,
} from "./queries.ts";
import { MEDIA_DISC_FIELDS } from "../types/media-analysis.ts";

const AUTH_USER_FIELDS = `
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
      }`;

const LOGIN_PAYLOAD_FIELDS = `
    token
    user {${AUTH_USER_FIELDS}
    }
    expiresAt
    mfaVerifiedUntil
    securityActionVerifiedUntil
    mfaEnrollmentRequired
    passwordChangeRequired
    persistSession`;

export const loginMutation = `mutation Login($input: LoginInput!) {
  login(input: $input) {
${LOGIN_PAYLOAD_FIELDS}
  }
}`;

export const completeInitialAuthenticationMutation = `mutation CompleteInitialAuthentication($input: CompleteInitialAuthenticationInput!) {
  completeInitialAuthentication(input: $input) {
    completed
    restartRequiredForBind
    bindIgnoredBecausePinned
    login { ${LOGIN_PAYLOAD_FIELDS} }
  }
}`;

export const restartForNetworkChangeMutation = `mutation RestartForNetworkChange {
  restartForNetworkChange
}`;

export const completeRequiredPasswordChangeMutation = `mutation CompleteRequiredPasswordChange($input: CompleteRequiredPasswordChangeInput!) {
  completeRequiredPasswordChange(input: $input) {
${LOGIN_PAYLOAD_FIELDS}
  }
}`;

export const webauthnRegisterStartMutation = `mutation WebauthnRegisterStart {
  webauthnRegisterStart {
    challengeId
    optionsJson
    expiresAt
  }
}`;

export const webauthnRegisterCompleteMutation = `mutation WebauthnRegisterComplete($input: WebauthnRegisterCompleteInput!) {
  webauthnRegisterComplete(input: $input) {
    id
    friendlyName
    createdAt
    lastUsedAt
  }
}`;

export const webauthnAuthenticateStartMutation = `mutation WebauthnAuthenticateStart($username: String) {
  webauthnAuthenticateStart(username: $username) {
    challengeId
    optionsJson
    expiresAt
  }
}`;

export const webauthnAuthenticateCompleteMutation = `mutation WebauthnAuthenticateComplete($input: WebauthnCompleteInput!) {
  webauthnAuthenticateComplete(input: $input) {
${LOGIN_PAYLOAD_FIELDS}
  }
}`;

export const loginVerificationPasskeyStartMutation = `mutation LoginVerificationPasskeyStart($challengeId: ID!) {
  loginVerificationPasskeyStart(challengeId: $challengeId) {
    challengeId
    optionsJson
    expiresAt
  }
}`;

export const loginVerificationPasskeyCompleteMutation = `mutation LoginVerificationPasskeyComplete($input: LoginVerificationPasskeyCompleteInput!) {
  loginVerificationPasskeyComplete(input: $input) {
${LOGIN_PAYLOAD_FIELDS}
  }
}`;

export const loginVerificationTotpCompleteMutation = `mutation LoginVerificationTotpComplete($input: LoginVerificationTotpCompleteInput!) {
  loginVerificationTotpComplete(input: $input) {
${LOGIN_PAYLOAD_FIELDS}
  }
}`;

export const webauthnLoginEnrollmentStartMutation = `mutation WebauthnLoginEnrollmentStart {
  webauthnLoginEnrollmentStart {
    challengeId
    optionsJson
    expiresAt
  }
}`;

export const webauthnLoginEnrollmentCompleteMutation = `mutation WebauthnLoginEnrollmentComplete($input: WebauthnRegisterCompleteInput!) {
  webauthnLoginEnrollmentComplete(input: $input) {
    passkey {
      id
      friendlyName
      createdAt
      lastUsedAt
    }
    login {
${LOGIN_PAYLOAD_FIELDS}
    }
  }
}`;

export const deleteMyPasskeyMutation = `mutation DeleteMyPasskey($id: ID!) {
  deleteMyPasskey(id: $id) {
    id
  }
}`;

export const revokeMyOauthAppMutation = `mutation RevokeMyOauthApp($grantId: ID!) {
  revokeMyOauthApp(grantId: $grantId) {
    grantId
    revoked
  }
}`;

export const createMyApiKeyMutation = `mutation CreateMyApiKey($input: CreateMyApiKeyInput!) {
  createMyApiKey(input: $input) {
    apiKey
    key { id }
  }
}`;

export const updateMyApiKeyAccessMutation = `mutation UpdateMyApiKeyAccess($input: UpdateMyApiKeyAccessInput!) {
  updateMyApiKeyAccess(input: $input) { id }
}`;

export const revokeMyApiKeyMutation = `mutation RevokeMyApiKey($id: ID!) {
  revokeMyApiKey(id: $id) { id revoked }
}`;

export const totpEnrollmentStartMutation = `mutation TotpEnrollmentStart {
  totpEnrollmentStart {
    challengeId
    otpauthUrl
    secretBase32
    expiresAt
  }
}`;

export const totpEnrollmentCompleteMutation = `mutation TotpEnrollmentComplete($input: TotpEnrollmentCompleteInput!) {
  totpEnrollmentComplete(input: $input) {
    status {
      enabled
      createdAt
      lastUsedAt
      recoveryCodesRemaining
    }
    recoveryCodes
  }
}`;

export const completeLoginMfaEnrollmentMutation = `mutation CompleteLoginMfaEnrollment($input: TotpEnrollmentCompleteInput!) {
  completeLoginMfaEnrollment(input: $input) {
    status {
      enabled
      createdAt
      lastUsedAt
      recoveryCodesRemaining
    }
    recoveryCodes
    login {
${LOGIN_PAYLOAD_FIELDS}
    }
  }
}`;

export const mfaVerifyStepUpMutation = `mutation MfaVerifyStepUp($input: TotpVerifyInput!) {
  mfaVerifyStepUp(input: $input) {
${LOGIN_PAYLOAD_FIELDS}
  }
}`;

export const accountSecurityPasswordVerifyMutation = `mutation AccountSecurityPasswordVerify($currentPassword: String!) {
  accountSecurityPasswordVerify(currentPassword: $currentPassword) {
${LOGIN_PAYLOAD_FIELDS}
  }
}`;

export const accountSecurityPasskeyStartMutation = `mutation AccountSecurityPasskeyStart {
  accountSecurityPasskeyStart {
    challengeId
    optionsJson
    expiresAt
  }
}`;

export const accountSecurityPasskeyCompleteMutation = `mutation AccountSecurityPasskeyComplete($input: WebauthnCompleteInput!) {
  accountSecurityPasskeyComplete(input: $input) {
${LOGIN_PAYLOAD_FIELDS}
  }
}`;

export const totpDisableMutation = `mutation TotpDisable($input: TotpVerifyInput!) {
  totpDisable(input: $input) {
    enabled
    createdAt
    lastUsedAt
    recoveryCodesRemaining
  }
}`;

export const totpRegenerateRecoveryCodesMutation = `mutation TotpRegenerateRecoveryCodes($input: TotpVerifyInput!) {
  totpRegenerateRecoveryCodes(input: $input) {
    status {
      enabled
      createdAt
      lastUsedAt
      recoveryCodesRemaining
    }
    recoveryCodes
  }
}`;

export const createUserMutation = `mutation CreateUser($input: CreateUserInput!) {
  createUser(input: $input) {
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

export const setUserPasswordMutation = `mutation SetUserPassword($input: SetUserPasswordInput!) {
  setUserPassword(input: $input) {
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

export const setUserAppPermissionsMutation = `mutation SetUserAppPermissions($input: SetUserAppPermissionsInput!) {
  setUserAppPermissions(input: $input) {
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

export const setUserLibraryPermissionsMutation = `mutation SetUserLibraryPermissions($input: SetUserLibraryPermissionsInput!) {
  setUserLibraryPermissions(input: $input) {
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

const PERMISSION_GROUP_FIELDS = `
    id
    name
    description
    appPermissions
    allLibrariesPermissions
    libraryPermissions {
      libraryId
      permissions
    }`;

export const createPermissionGroupMutation = `mutation CreatePermissionGroup($input: PermissionGroupInput!) {
  createPermissionGroup(input: $input) {${PERMISSION_GROUP_FIELDS}
  }
}`;

export const updatePermissionGroupMutation = `mutation UpdatePermissionGroup($input: UpdatePermissionGroupInput!) {
  updatePermissionGroup(input: $input) {${PERMISSION_GROUP_FIELDS}
  }
}`;

export const deletePermissionGroupMutation = `mutation DeletePermissionGroup($id: ID!) {
  deletePermissionGroup(id: $id) {
    id
  }
}`;

export const addPermissionGroupMembersMutation = `mutation AddPermissionGroupMembers($input: PermissionGroupMembersInput!) {
  addPermissionGroupMembers(input: $input) {
    groupId
  }
}`;

export const removePermissionGroupMembersMutation = `mutation RemovePermissionGroupMembers($input: PermissionGroupMembersInput!) {
  removePermissionGroupMembers(input: $input) {
    groupId
  }
}`;

export const setUserPermissionGroupsMutation = `mutation SetUserPermissionGroups($input: SetUserPermissionGroupsInput!) {
  setUserPermissionGroups(input: $input) {
    id
  }
}`;

export const deleteUserMutation = `mutation DeleteUser($id: ID!) {
  deleteUser(id: $id) {
    id
  }
}`;

export const setUserLoginEnabledMutation = `mutation SetUserLoginEnabled($input: SetUserLoginEnabledInput!) {
  setUserLoginEnabled(input: $input) {
    id
    username
    loginEnabled
    isDefaultAdmin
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

export const resetUserMfaMutation = `mutation ResetUserMfa($id: ID!) {
  resetUserMfa(id: $id) {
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

export const deleteTitleMutation = `mutation DeleteTitle($input: DeleteTitleInput!) {
  deleteTitle(input: $input) {
    id
  }
}`;

export const deleteTitlesMutation = `mutation DeleteTitles($input: DeleteTitlesInput!) {
  deleteTitles(input: $input) {
    acceptedTitleIds
    jobRun {
      id
      jobKey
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
    }
  }
}`;

export const switchLibraryNumberingMutation = `mutation SwitchLibraryNumbering($input: SwitchLibraryNumberingInput!) {
  switchLibraryNumbering(input: $input) {
    title { id }
    rename { applied failed }
  }
}`;

export const renameTitlesMutation = `mutation RenameTitles($input: RenameTitlesInput!) {
  renameTitles(input: $input) {
    acceptedTitleIds
    jobRun {
      id
      jobKey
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
    }
  }
}`;

export const createIndexerMutation = `mutation CreateIndexer($input: CreateIndexerConfigInput!) {
  createIndexerConfig(input: $input) {
    id
    name
    providerType
    baseUrl
    proxyConfigId
    downloadClientId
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
    isEnabled
    isManaged
    managedParentConfigId
    supportsManagedChildrenSync
    enableInteractiveSearch
    enableAutoSearch
    lastHealthStatus
    lastErrorMessage
    lastErrorAt
    config {${PROVIDER_CONFIG_VALUE_FIELDS}
    }
    createdAt
    updatedAt
  }
}`;

export const updateIndexerMutation = `mutation UpdateIndexer($input: UpdateIndexerConfigInput!) {
  updateIndexerConfig(input: $input) {
    id
    name
    providerType
    baseUrl
    proxyConfigId
    downloadClientId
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
    isEnabled
    isManaged
    managedParentConfigId
    supportsManagedChildrenSync
    enableInteractiveSearch
    enableAutoSearch
    lastHealthStatus
    lastErrorMessage
    lastErrorAt
    config {${PROVIDER_CONFIG_VALUE_FIELDS}
    }
    createdAt
    updatedAt
  }
}`;

const PROXY_CONFIG_FIELDS = `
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

export const createProxyConfigMutation = `mutation CreateProxyConfig($input: CreateProxyConfigInput!) {
  createProxyConfig(input: $input) {${PROXY_CONFIG_FIELDS}
  }
}`;

export const updateProxyConfigMutation = `mutation UpdateProxyConfig($input: UpdateProxyConfigInput!) {
  updateProxyConfig(input: $input) {${PROXY_CONFIG_FIELDS}
  }
}`;

export const deleteProxyConfigMutation = `mutation DeleteProxyConfig($id: ID!) {
  deleteProxyConfig(id: $id) {
      id
}
}`;

export const testProxyConfigMutation = `mutation TestProxyConfig($id: ID!, $url: String) {
  testProxyConfig(id: $id, url: $url) {
    ok
    status
    message
    durationMs
    observedIp
    httpStatus
  }
}`;

/**
 * Trust-on-first-use reset: forgetting the pinned host key makes the next
 * connection pin whatever the server offers.
 */
export const resetProxyHostKeyMutation = `mutation ResetProxyHostKey($id: ID!) {
  resetProxyHostKey(id: $id) {${PROXY_CONFIG_FIELDS}
  }
}`;

export const deleteIndexerMutation = `mutation DeleteIndexer($id: ID!) {
  deleteIndexerConfig(id: $id) {
    id
  }
}`;

export const syncIndexerConfigMutation = `mutation SyncIndexerConfig($id: ID!) {
  syncIndexerConfig(id: $id) {
    parentConfigId
    createdIds
    updatedIds
    deletedIds
  }
}`;

export const testIndexerConnectionMutation = `mutation TestIndexerConnection($input: TestIndexerConnectionInput!) {
  testIndexerConnection(input: $input) {
    status
    message
    retryAfterSeconds
  }
}`;

export const createDownloadClientMutation = `mutation CreateDownloadClient($input: CreateDownloadClientConfigInput!) {
  createDownloadClientConfig(input: $input) {
    id
    name
    clientType
    baseUrl
    config {${PROVIDER_CONFIG_VALUE_FIELDS}
    }
    storedSecretKeys
    proxyConfigId
    isEnabled
    status
    lastError
    lastSeenAt
    createdAt
    updatedAt
  }
}`;

export const updateDownloadClientMutation = `mutation UpdateDownloadClient($input: UpdateDownloadClientConfigInput!) {
  updateDownloadClientConfig(input: $input) {
    id
    name
    clientType
    baseUrl
    config {${PROVIDER_CONFIG_VALUE_FIELDS}
    }
    storedSecretKeys
    proxyConfigId
    isEnabled
    status
    lastError
    lastSeenAt
    createdAt
    updatedAt
  }
}`;

export const testDownloadClientConnectionMutation = `mutation TestDownloadClientConnection($input: TestDownloadClientConnectionInput!) {
  testDownloadClientConnection(input: $input) {
    status
    message
    retryAfterSeconds
  }
}`;

export const startWeaverLinkMutation = `mutation StartWeaverLink($clientId: ID!) {
  startWeaverLink(clientId: $clientId) {
    authorizationUrl
  }
}`;

export const unlinkWeaverMutation = `mutation UnlinkWeaver($clientId: ID!) {
  unlinkWeaver(clientId: $clientId) {
    clientId
  }
}`;

export const deleteDownloadClientMutation = `mutation DeleteDownloadClient($id: ID!) {
  deleteDownloadClientConfig(id: $id) {
    id
    clearedIndexerMappingCount
  }
}`;

export const reorderDownloadClientsMutation = `mutation ReorderDownloadClients($input: ReorderDownloadClientConfigsInput!) {
  reorderDownloadClientConfigs(input: $input) {
    ids
  }
}`;

export const addTitleMutation = `mutation AddTitle($input: AddTitleInput!) {
  addTitle(input: $input) {
      title {${TITLE_MUTATION_RESULT_FIELDS}
    }
    fileLink { state reason linkedAt }
    linkRefusal
    automaticSearchAvailable
    metadataHydrationState
    reusedExistingTitle
    reusedQueuedDownload
    downloadJobId
    queuedDownload {
      jobId
      titleId
      titleName
      sourceTitle
      sourceKind
    }
  }
}`;

export const addTitleAndQueueMutation = `mutation AddTitleAndQueue($input: AddTitleInput!) {
  addTitleAndQueueDownload(input: $input) {
    title {${TITLE_MUTATION_RESULT_FIELDS}
    }
    metadataHydrationState
    reusedExistingTitle
    reusedQueuedDownload
    downloadJobId
    queuedDownload {
      jobId
      titleId
      titleName
      sourceTitle
      sourceKind
    }
  }
}`;

/// Fired once when the request dialog opens: the server reads the subject's
/// metadata and keeps it, and every preview and the submit read that record.
export const stageMyRequestMetadataMutation = `mutation StageMyRequestMetadata($input: StageMediaRequestMetadataInput!) {
  stageMyRequestMetadata(input: $input) {
    metadataPartial
  }
}`;

export const submitMediaRequestMutation = `mutation SubmitMediaRequest($input: SubmitMediaRequestInput!) {
  submitMediaRequest(input: $input) {
      requestId
}
}`;

export const approveMediaRequestMutation = `mutation ApproveMediaRequest($input: ApproveMediaRequestInput!) {
  approveMediaRequest(input: $input) {
    titleId
    wantedSearch {
      queuedCount
      skippedInProgressCount
    }
    searchError
    claimError
  }
}`;

export const dismissMediaRequestMutation = `mutation DismissMediaRequest($requestId: ID!) {
  dismissMediaRequest(requestId: $requestId) {
      requestId
}
}`;

export const reopenMediaRequestMutation = `mutation ReopenMediaRequest($requestId: ID!) {
  reopenMediaRequest(requestId: $requestId) {
    requestId
  }
}`;

export const updateMyMediaRequestMutation = `mutation UpdateMyMediaRequest($input: UpdateMediaRequestInput!) {
  updateMyMediaRequest(input: $input) {
    id
    libraryId
    facet
    status
    identityFingerprint
    title
    requestedQualityProfileId
    requestedQualityProfileName
    requestedMonitorType
    updatedAt
  }
}`;

export const cancelMyMediaRequestMutation = `mutation CancelMyMediaRequest($requestId: ID!) {
  cancelMyMediaRequest(requestId: $requestId) {
      requestId
}
}`;

export const deleteMediaFileMutation = `mutation DeleteMediaFile($input: DeleteMediaFileInput!) {
  deleteMediaFile(input: $input) {
    id
    jobRun {
      id
      jobKey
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
    }
  }
}`;

export const reassignEpisodeFileMutation = `mutation ReassignEpisodeFile($input: ReassignEpisodeFileInput!) {
  reassignEpisodeFile(input: $input) {
    file {
      id
      episodeId
      role
      filePath
    }
    previousPath
    previousEpisodeIds
    episodeIds
    demotedFileIds
    promotedFileIds
  }
}`;

const LIBRARY_ADDED_QUALITY_PROFILE_FIELDS = `
    key
    qualityProfileId
    qualityProfileName`;

export const setLibraryAddedQualityProfileMutation = `mutation SetLibraryAddedQualityProfile($input: SetLibraryAddedQualityProfileInput!) {
  setLibraryAddedQualityProfile(input: $input) {${LIBRARY_ADDED_QUALITY_PROFILE_FIELDS}
  }
}`;

export const removeLibraryAddedQualityProfileMutation = `mutation RemoveLibraryAddedQualityProfile($libraryId: ID!, $key: String!) {
  removeLibraryAddedQualityProfile(libraryId: $libraryId, key: $key) {${LIBRARY_ADDED_QUALITY_PROFILE_FIELDS}
  }
}`;

const TITLE_QUALITY_PROFILE_FIELDS = `
    key
    isMain
    qualityProfileId
    qualityProfileName
    origin
    enabled
    hasTitleChoice`;

export const setTitleQualityProfileChoiceMutation = `mutation SetTitleQualityProfileChoice($input: SetTitleQualityProfileChoiceInput!) {
  setTitleQualityProfileChoice(input: $input) {${TITLE_QUALITY_PROFILE_FIELDS}
  }
}`;

export const clearTitleQualityProfileChoiceMutation = `mutation ClearTitleQualityProfileChoice($titleId: ID!, $key: String!) {
  clearTitleQualityProfileChoice(titleId: $titleId, key: $key) {${TITLE_QUALITY_PROFILE_FIELDS}
  }
}`;

export const moveMediaFileToQualityProfileMutation = `mutation MoveMediaFileToQualityProfile($input: MoveMediaFileToQualityProfileInput!) {
  moveMediaFileToQualityProfile(input: $input) {
    file {
      id
      filePath
      role
      qualityProfile { key isMain qualityProfileName titleHasMultipleQualityProfiles }
    }
    previousPath
    arrivedAsPrimary
    leftPrimary
  }
}`;

export const deleteEpisodeFilesMutation = `mutation DeleteEpisodeFiles($input: DeleteEpisodeFilesInput!) {
  deleteEpisodeFiles(input: $input) {
    acceptedFileIds
    jobRun {
      id
      jobKey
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
    }
  }
}`;

export const scanLibraryMutation = `mutation ScanLibrary($input: ScanLibraryInput!) {
  scanLibrary(input: $input) {
    sessionId
    facet
    mode
    status
    startedAt
    updatedAt
  }
}`;

const LIBRARY_FIELDS = `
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
    }`;

export const createLibraryMutation = `mutation CreateLibrary($input: CreateLibraryInput!) {
  createLibrary(input: $input) {${LIBRARY_FIELDS}
  }
}`;

export const updateLibraryMutation = `mutation UpdateLibrary($input: UpdateLibraryInput!) {
  updateLibrary(input: $input) {${LIBRARY_FIELDS}
    roots {
      id
      titleCount
    }
    removedTitleCount
  }
}`;

export const deleteLibraryMutation = `mutation DeleteLibrary($id: ID!) {
  deleteLibrary(id: $id) {
    id
    jobRun {
      id
      jobKey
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
    }
  }
}`;

export const cancelLibraryScanMutation = `mutation CancelLibraryScan($sessionId: ID!) {
  cancelLibraryScan(sessionId: $sessionId) {
    sessionId
    accepted
  }
}`;

export const scanTitleLibraryMutation = `mutation ScanTitleLibrary($titleId: ID!) {
  scanTitleLibrary(titleId: $titleId) {
    scanned
    matched
    imported
    skipped
    unmatched
  }
}`;

export const resolvePendingImportMutation = `mutation ResolvePendingImport($input: ResolvePendingImportInput!) {
  resolvePendingImport(input: $input) {
    created
    metadataHydrationState
    title {
      id
      libraryId
      name
      facet
      monitored
      slug
    }
  }
}`;

export const bindPendingImportMutation = `mutation BindPendingImport($input: BindPendingImportInput!) {
  bindPendingImport(input: $input) {
    created
    libraryScan {
      scanned
      matched
      imported
      skipped
      unmatched
    }
    title {
      id
      name
      facet
      monitored
    }
  }
}`;

export const choosePendingImportLibraryNumberingMutation = `mutation ChoosePendingImportLibraryNumbering($input: ChoosePendingImportLibraryNumberingInput!) {
  choosePendingImportLibraryNumbering(input: $input) {
    title {
      id
      name
    }
  }
}`;

export const ignorePendingImportsMutation = `mutation IgnorePendingImports($pendingImportIds: [ID!]!) {
  ignorePendingImports(pendingImportIds: $pendingImportIds) {
    ignored {
      id
    }
    failed {
      id
      message
      code
      reason
    }
  }
}`;

export const triggerJobMutation = `mutation TriggerJob($jobKey: JobKeyValue!, $customJobId: ID) {
  triggerJob(jobKey: $jobKey, customJobId: $customJobId) {
${JOB_RUN_FIELDS}
  }
}`;

export const dismissFailedJobRunsMutation = `mutation DismissFailedJobRuns($ids: [ID!]!) {
  dismissFailedJobRuns(ids: $ids)
}`;

export const cancelJobRunMutation = `mutation CancelJobRun($id: ID!) {
  cancelJobRun(id: $id) {
${ACTIVITY_JOB_RUN_FIELDS}
  }
}`;

export const pauseJobRunMutation = `mutation PauseJobRun($id: ID!) {
  pauseJobRun(id: $id) {
${ACTIVITY_JOB_RUN_FIELDS}
  }
}`;

export const resumeJobRunMutation = `mutation ResumeJobRun($id: ID!) {
  resumeJobRun(id: $id) {
${ACTIVITY_JOB_RUN_FIELDS}
  }
}`;

export const activityCancelTranscodeJobMutation = `mutation ActivityCancelTranscodeJob($id: ID!) {
  cancelTranscodeJob(id: $id) {
    id
  }
}`;

export const pauseTranscodeJobMutation = `mutation PauseTranscodeJob($id: ID!) {
  pauseTranscodeJob(id: $id)
}`;

export const resumeTranscodeJobMutation = `mutation ResumeTranscodeJob($id: ID!) {
  resumeTranscodeJob(id: $id)
}`;

/**
 * Queue a failed or cancelled transcode job again, with the same file,
 * profile, original choice and trigger.
 */
export const retryTranscodeJobMutation = `mutation RetryTranscodeJob($id: ID!) {
  retryTranscodeJob(id: $id) {
    id
  }
}`;

export const updateSubtitleSettingsMutation = `mutation UpdateSubtitleSettings($input: UpdateSubtitleSettingsInput!) {
  updateSubtitleSettings(input: $input) {${SUBTITLE_SETTINGS_FIELDS}
  }
}`;

export const createSubtitleLanguageProfileMutation = `mutation CreateSubtitleLanguageProfile($input: SubtitleLanguageProfileInput!) {
  createSubtitleLanguageProfile(input: $input) {
    id
  }
}`;

export const updateSubtitleLanguageProfileMutation = `mutation UpdateSubtitleLanguageProfile($id: ID!, $input: SubtitleLanguageProfileInput!) {
  updateSubtitleLanguageProfile(id: $id, input: $input) {
    id
  }
}`;

export const deleteSubtitleLanguageProfileMutation = `mutation DeleteSubtitleLanguageProfile($id: ID!) {
  deleteSubtitleLanguageProfile(id: $id)
}`;

export const setLibrarySubtitleLanguageProfileMutation = `mutation SetLibrarySubtitleLanguageProfile($libraryId: ID!, $profileId: ID) {
  setLibrarySubtitleLanguageProfile(libraryId: $libraryId, profileId: $profileId) {
    id
  }
}`;

export const createSubtitleProviderConfigMutation = `mutation CreateSubtitleProviderConfig($input: CreateSubtitleProviderConfigInput!) {
  createSubtitleProviderConfig(input: $input) {${SUBTITLE_PROVIDER_CONFIG_FIELDS}
  }
}`;

export const updateSubtitleProviderConfigMutation = `mutation UpdateSubtitleProviderConfig($input: UpdateSubtitleProviderConfigInput!) {
  updateSubtitleProviderConfig(input: $input) {${SUBTITLE_PROVIDER_CONFIG_FIELDS}
  }
}`;

export const deleteSubtitleProviderConfigMutation = `mutation DeleteSubtitleProviderConfig($id: ID!) {
  deleteSubtitleProviderConfig(id: $id) {
    id
  }
}`;

export const testSubtitleProviderConnectionMutation = `mutation TestSubtitleProviderConnection($input: TestSubtitleProviderConnectionInput!) {
  testSubtitleProviderConnection(input: $input) {
    status
    message
    retryAfterSeconds
  }
}`;

export const updateAcquisitionSettingsMutation = `mutation UpdateAcquisitionSettings($input: UpdateAcquisitionSettingsInput!) {
  updateAcquisitionSettings(input: $input) {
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

export const updateMovieAvailabilitySettingsMutation = `mutation UpdateMovieAvailabilitySettings($input: UpdateMediaSettingsInput!) {
  updateMediaSettings(input: $input) {
    scope
    defaultMovieAvailability
    movieReleaseMarket
    movieAvailabilityDelayDays
  }
}`;

export const updateSetupPrivacySettingsMutation = `mutation UpdateSetupPrivacySettings($input: UpdateGeneralSettingsInput!) {
  updateGeneralSettings(input: $input) {
    personalizedDiscoveryEnabled
    srrdbFilenameRecoveryEnabled
    thediscdbLookupEnabled
  }
}`;

export const updateSetupVisibilitySettingsMutation = `mutation UpdateSetupVisibilitySettings($input: UpdateGeneralSettingsInput!) {
  updateGeneralSettings(input: $input) {
    disabledFacets
    hiddenSubsystems
  }
}`;

export const updateGeneralSettingsMutation = `mutation UpdateGeneralSettings($input: UpdateGeneralSettingsInput!) {
  updateGeneralSettings(input: $input) {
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

export const setMyUiSettingsMutation = `mutation SetMyUiSettings($input: SetMyUiSettingsInput!) {
  setMyUiSettings(input: $input) {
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

export const setMyCatalogViewMutation = `mutation SetMyCatalogView($input: SetMyCatalogViewInput!) {
  setMyCatalogView(input: $input) {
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

const UI_SETTINGS_PAYLOAD_FIELDS = `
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
    }`;

/** Replaces the saved dashboard layout for one breakpoint. */
export const setMyDashboardLayoutMutation = `mutation SetMyDashboardLayout($input: SetMyDashboardLayoutInput!) {
  setMyDashboardLayout(input: $input) {${UI_SETTINGS_PAYLOAD_FIELDS}
  }
}`;

/** Drops the saved dashboard layout for one breakpoint, or every one when null. */
export const resetMyDashboardLayoutMutation = `mutation ResetMyDashboardLayout($breakpoint: UiDashboardBreakpoint) {
  resetMyDashboardLayout(breakpoint: $breakpoint) {${UI_SETTINGS_PAYLOAD_FIELDS}
  }
}`;

/** Records guided tours the caller finished or skipped, so they are not offered again. */
export const recordMyUiToursMutation = `mutation RecordMyUiTours($input: RecordMyUiToursInput!) {
  recordMyUiTours(input: $input) {${UI_SETTINGS_PAYLOAD_FIELDS}
  }
}`;

export const clearTitleImageCacheMutation = `mutation ClearTitleImageCache {
  clearTitleImageCache {
      requestedAt
}
}`;

export const createBackupMutation = `mutation CreateBackup($input: CreateBackupInput!) {
  createBackup(input: $input) {${BACKUP_INFO_FIELDS}
  }
}`;

export const prepareBackupDownloadMutation = `mutation PrepareBackupDownload($input: PrepareBackupDownloadInput!) {
  prepareBackupDownload(input: $input) {
    downloadUrl
    downloadAuthorizationToken
    expiresAt
  }
}`;

export const deleteBackupMutation = `mutation DeleteBackup($input: DeleteBackupInput!) {
  deleteBackup(input: $input) {
    filename
    deleted
  }
}`;

const AUTO_BACKUP_SETTINGS_FIELDS = `
    enabled
    dailyTimeLocal
    autoBackupKeyPresent
    autoBackupDisabledMissingKeyNotice
    nextRunAt`;

const BACKUP_SETTINGS_FIELDS = `
    customBackupPath
    defaultBackupPath
    effectiveBackupPath`;

export const updateAutoBackupSettingsMutation = `mutation UpdateAutoBackupSettings($input: UpdateAutoBackupSettingsInput!) {
  updateAutoBackupSettings(input: $input) {${AUTO_BACKUP_SETTINGS_FIELDS}
  }
}`;

export const updateBackupSettingsMutation = `mutation UpdateBackupSettings($input: UpdateBackupSettingsInput!) {
  updateBackupSettings(input: $input) {${BACKUP_SETTINGS_FIELDS}
  }
}`;

export const acknowledgeAutoBackupDisabledMissingKeyNoticeMutation = `mutation AcknowledgeAutoBackupDisabledMissingKeyNotice {
  acknowledgeAutoBackupDisabledMissingKeyNotice {${AUTO_BACKUP_SETTINGS_FIELDS}
  }
}`;

export const updateSecuritySettingsMutation = `mutation UpdateSecuritySettings($input: UpdateSecuritySettingsInput!) {
  updateSecuritySettings(input: $input) {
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

const OAUTH_CLIENT_REGISTRATION_FIELDS = `
    clientId
    displayName
    redirectUris
    enabled
    source
    kind`;

export const createOAuthClientRegistrationMutation = `mutation CreateOAuthClientRegistration($input: CreateOAuthClientRegistrationInput!) {
  createOAuthClientRegistration: createOauthClientRegistration(input: $input) {${OAUTH_CLIENT_REGISTRATION_FIELDS}
  }
}`;

export const updateOAuthClientRegistrationMutation = `mutation UpdateOAuthClientRegistration($clientId: String!, $input: UpdateOAuthClientRegistrationInput!) {
  updateOauthClientRegistration(clientId: $clientId, input: $input) {${OAUTH_CLIENT_REGISTRATION_FIELDS}
  }
}`;

export const deleteOAuthClientRegistrationMutation = `mutation DeleteOAuthClientRegistration($clientId: String!) {
  deleteOauthClientRegistration(clientId: $clientId) {
    clientId
    deleted
  }
}`;

const LINKED_ACCOUNT_FIELDS = `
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
    updatedAt`;

export const createMediaServerConnectionMutation = `mutation CreateMediaServerConnection($input: CreateMediaServerConnectionInput!) {
  createMediaServerConnection(input: $input) {${MEDIA_SERVER_CONNECTION_FIELDS}
  }
}`;

export const updateMediaServerConnectionMutation = `mutation UpdateMediaServerConnection($input: UpdateMediaServerConnectionInput!) {
  updateMediaServerConnection(input: $input) {${MEDIA_SERVER_CONNECTION_FIELDS}
  }
}`;

export const deleteMediaServerConnectionMutation = `mutation DeleteMediaServerConnection($id: ID!) {
  deleteMediaServerConnection(id: $id) {
    id
  }
}`;

export const testMediaServerConnectionMutation = `mutation TestMediaServerConnection($input: TestMediaServerConnectionInput!) {
  testMediaServerConnection(input: $input) {
    status
    message
    retryAfterSeconds
  }
}`;

export const discoverPlexMediaServersMutation = `mutation DiscoverPlexMediaServers($plexAuthToken: String!) {
  discoverPlexMediaServers(plexAuthToken: $plexAuthToken) {
    id
    name
  }
}`;

export const discoverEmbyConnectServersMutation = `mutation DiscoverEmbyConnectServers($input: DiscoverEmbyConnectServersInput!) {
  discoverEmbyConnectServers(input: $input) {
    serverId
    name
    userType
    localAddress
    remoteAddress
    localApiBaseUrl
    remoteApiBaseUrl
    localStatus
    remoteStatus
    suggestedBaseUrl
  }
}`;

export const testEmbyConnectMutation = `mutation TestEmbyConnect($input: TestEmbyConnectInput!) {
  testEmbyConnect(input: $input) {
    status
    message
  }
}`;

export const createExternalAccountInviteMutation = `mutation CreateExternalAccountInvite($input: CreateExternalAccountInviteInput!) {
  createExternalAccountInvite(input: $input) {${LINKED_ACCOUNT_FIELDS}
  }
}`;

export const linkPlexAccountMutation = `mutation LinkPlexAccount($input: LinkPlexAccountInput!) {
  linkPlexAccount(input: $input) {${LINKED_ACCOUNT_FIELDS}
  }
}`;

export const linkJellyfinAccountMutation = `mutation LinkJellyfinAccount($input: LinkJellyfinAccountInput!) {
  linkJellyfinAccount(input: $input) {${LINKED_ACCOUNT_FIELDS}
  }
}`;

export const linkEmbyAccountMutation = `mutation LinkEmbyAccount($input: LinkEmbyAccountInput!) {
  linkEmbyAccount(input: $input) {${LINKED_ACCOUNT_FIELDS}
  }
}`;

export const unlinkExternalAccountMutation = `mutation UnlinkExternalAccount($linkedAccountId: ID!) {
  unlinkExternalAccount(linkedAccountId: $linkedAccountId) {
    linkedAccountId
  }
}`;

export const loginWithPlexMutation = `mutation LoginWithPlex($input: LoginWithPlexInput!) {
  loginWithPlex(input: $input) {
${LOGIN_PAYLOAD_FIELDS}
  }
}`;

export const loginWithJellyfinMutation = `mutation LoginWithJellyfin($input: LoginWithJellyfinInput!) {
  loginWithJellyfin(input: $input) {
${LOGIN_PAYLOAD_FIELDS}
  }
}`;

export const loginWithEmbyMutation = `mutation LoginWithEmby($input: LoginWithEmbyInput!) {
  loginWithEmby(input: $input) {
${LOGIN_PAYLOAD_FIELDS}
  }
}`;

export const upsertDelayProfileMutation = `mutation UpsertDelayProfile($input: DelayProfileInput!) {
  upsertDelayProfile(input: $input) {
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

export const deleteDelayProfileMutation = `mutation DeleteDelayProfile($id: ID!) {
  deleteDelayProfile(id: $id) {
    id
  }
}`;

/// A rename rewrites titles and delay profiles but never a rule source, so
/// every registry write returns the counts the settings section warns with.
const TITLE_TAG_REWRITE_COUNT_FIELDS = `
      titles
      seriesMovies
      delayProfiles
      lifecycleRuleSets
      releaseRuleSets
      managedTagFilters
      requestRuleSets`;

export const createTitleTagDefinitionMutation = `mutation CreateTitleTagDefinition($input: CreateTitleTagDefinitionInput!) {
  createTitleTagDefinition(input: $input) {
    definition {${TITLE_TAG_DEFINITION_FIELDS}
    }
    counts {${TITLE_TAG_REWRITE_COUNT_FIELDS}
    }
  }
}`;

export const updateTitleTagDefinitionMutation = `mutation UpdateTitleTagDefinition($input: UpdateTitleTagDefinitionInput!) {
  updateTitleTagDefinition(input: $input) {
    definition {${TITLE_TAG_DEFINITION_FIELDS}
    }
    counts {${TITLE_TAG_REWRITE_COUNT_FIELDS}
    }
  }
}`;

export const deleteTitleTagDefinitionMutation = `mutation DeleteTitleTagDefinition($id: ID!) {
  deleteTitleTagDefinition(id: $id) {
    id
    label
    counts {${TITLE_TAG_REWRITE_COUNT_FIELDS}
    }
  }
}`;

/// A patch, not a replacement: one denied library leaves the whole set
/// unchanged. `tags` is read from the title's labels.
export const updateTitleTagsMutation = `mutation UpdateTitleTags($input: UpdateTitleTagsInput!) {
  updateTitleTags(input: $input) {
    id
    tags: labels
  }
}`;

/// Switches one added quality profile on or off for every selected title in
/// one call; titles it does not apply to come back counted by reason.
export const setTitlesAddedQualityProfileEnabledMutation = `mutation SetTitlesAddedQualityProfileEnabled($input: SetTitlesAddedQualityProfileEnabledInput!) {
  setTitlesAddedQualityProfileEnabled(input: $input) {
    changed
    skipped {
      reason
      count
    }
  }
}`;

/// The series-movie twin of `updateTitleTags`. A series movie is a link row,
/// not a title, so its tags are patched by link id and read back off the link.
export const updateSeriesMovieTagsMutation = `mutation UpdateSeriesMovieTags($input: UpdateSeriesMovieTagsInput!) {
  updateSeriesMovieTags(input: $input) {
    id
    tags
  }
}`;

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

export const saveQualityProfileSettingsMutation = `mutation SaveQualityProfileSettings($input: SaveQualityProfileSettingsInput!) {
  saveQualityProfileSettings(input: $input) {${qualityProfileSettingsFieldSelection}
  }
}`;

export const deleteQualityProfileMutation = `mutation DeleteQualityProfile($id: ID!) {
  deleteQualityProfile(id: $id) {
${qualityProfileSettingsFieldSelection}
  }
}`;

export const updateDownloadClientRoutingMutation = `mutation UpdateDownloadClientRouting($input: UpdateDownloadClientRoutingInput!) {
  updateDownloadClientRouting(input: $input) {${downloadClientRoutingFieldSelection}
  }
}`;

export const updateIndexerRoutingMutation = `mutation UpdateIndexerRouting($input: UpdateIndexerRoutingInput!) {
  updateIndexerRouting(input: $input) {${indexerRoutingFieldSelection}
  }
}`;

export const updateMediaSettingsMutation = `mutation UpdateMediaSettings($input: UpdateMediaSettingsInput!) {
  updateMediaSettings(input: $input) {${mediaSettingsFieldSelection}
  }
}`;

export const updateServiceSettingsMutation = `mutation UpdateServiceSettings($input: UpdateServiceSettingsInput!) {
  updateServiceSettings(input: $input) {${serviceSettingsFieldSelection}
  }
}`;

export const triggerTitleMismatchRecoverySearchMutation = `mutation TriggerTitleMismatchRecoverySearch($titleId: ID!) {
  triggerTitleMismatchRecoverySearch(titleId: $titleId) {
    titleId
    queuedCount
  }
}`;

export const queueBestReleaseMutation = `mutation QueueBestRelease($input: QueueBestReleaseInput!) {
  queueBestRelease(input: $input) {
    status
    jobId
    titleId
    titleName
    sourceTitle
    sourceKind
    conflict {
      titleId
      titleName
      downloadClientId
      downloadClientType
      downloadClientItemId
      sourceTitle
      sourceKind
      state
      replaceable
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
}`;

export const queueManualImportMutation = `mutation QueueManualImport($input: QueueManualImportInput!) {
  queueManualImport(input: $input) {
    kind
    downloadClientItemId
    clientId
    clientType
    importId
    removed
  }
}`;

export const beginManualImportSelectionMutation = `mutation BeginManualImportSelection($input: BeginManualImportSelectionInput!) {
  beginManualImportSelection(input: $input) {
    selectionId
    archiveExtractionNeeded
    files {
      candidateId
      fileName
      sizeBytes
      videoFacts {
        containerFormat
        videoCodec
        audioCodec
        videoWidth
        videoHeight
        durationSeconds
        report { status warnings { code message dvdNavigation } }
        disc { ${MEDIA_DISC_FIELDS} }
      }
      discFolder {
        holdReasonCode
        automaticTitleId
        titleCount
        titles {
          id
          durationSeconds
          chapterCount
          clipCount
          angleCount
          audioTracks {
            language
            codec
            layout
          }
          subtitleTracks {
            language
          }
          dolbyVision
          sameClipsAs
          sameClipsCopiedTitleId
        }
      }
      quality
      parsedSeason
      parsedEpisodes
      suggestedEpisodeId
      suggestedEpisodeIds
      suggestedEpisodeLabel
      suggestedSeriesMovieLinkId
    }
    availableEpisodes {
      id
      titleId
      collectionId
      episodeType
      episodeNumber
      seasonNumber
      absoluteNumber
      title
      monitored
    }
    availableSeriesMovies {
      seriesMovieLinkId
      movieTitle
      year
      runtimeMinutes
    }
  }
}`;

export const pauseDownloadMutation = `mutation PauseDownload($input: PauseDownloadInput!) {
  pauseDownload(input: $input) {
    kind
    downloadClientItemId
    clientId
    clientType
    removed
    queueItem {
      id
      clientId
      clientType
      downloadClientItemId
      state
    }
  }
}`;

export const resumeDownloadMutation = `mutation ResumeDownload($input: ResumeDownloadInput!) {
  resumeDownload(input: $input) {
    kind
    downloadClientItemId
    clientId
    clientType
    removed
    queueItem {
      id
      clientId
      clientType
      downloadClientItemId
      state
    }
  }
}`;

export const deleteDownloadMutation = `mutation DeleteDownload($input: DeleteDownloadInput!) {
  deleteDownload(input: $input) {
    kind
    downloadClientItemId
    clientId
    commandId
    removed
    clientType
    queueItem {
      id
      clientId
      clientType
      downloadClientItemId
      state
      deleteStatus
      deleteErrorMessage
    }
  }
}`;

export function buildIgnoreTrackedDownloadBatchMutation(count: number): string {
  const variables = Array.from(
    { length: count },
    (_, index) => `$input${index}: IgnoreTrackedDownloadInput!`,
  ).join(", ");
  const fields = Array.from(
    { length: count },
    (_, index) =>
      `item${index}: ignoreTrackedDownload(input: $input${index}) { kind }`,
  ).join("\n");

  return `mutation IgnoreTrackedDownloads(${variables}) {
${fields}
}`;
}

export function buildDeleteDownloadBatchMutation(count: number): string {
  const variables = Array.from(
    { length: count },
    (_, index) => `$input${index}: DeleteDownloadInput!`,
  ).join(", ");
  const fields = Array.from(
    { length: count },
    (_, index) =>
      `item${index}: deleteDownload(input: $input${index}) { kind removed commandId }`,
  ).join("\n");

  return `mutation DeleteDownloads(${variables}) {
${fields}
}`;
}

export const setCollectionMonitoredMutation = `mutation SetCollectionMonitored($input: SetCollectionMonitoredInput!) {
  setCollectionMonitored(input: $input) {
    id
    monitored
    episodes {
      id
      titleId
      collectionId
      episodeType
      episodeNumber
      seasonNumber
      episodeLabel
      title
      overview
      airDate
      durationSeconds
      hasMultiAudio
      hasSubtitle
      isFiller
      absoluteNumber
      monitored
      createdAt
    }
  }
}`;

export const setEpisodeMonitoredMutation = `mutation SetEpisodeMonitored($input: SetEpisodeMonitoredInput!) {
  setEpisodeMonitored(input: $input) { id monitored }
}`;

export const linkSameFilmFilesMutation = `mutation LinkSameFilmFiles($input: LinkSameFilmFilesInput!) {
  linkSameFilmFiles(input: $input) { state reason linkedAt }
}`;

export const unlinkSameFilmFilesMutation = `mutation UnlinkSameFilmFiles($input: UnlinkSameFilmFilesInput!) {
  unlinkSameFilmFiles(input: $input)
}`;

export const setSeriesMovieMonitoredMutation = `mutation SetSeriesMovieMonitored($input: SetSeriesMovieMonitoredInput!) {
  setSeriesMovieMonitored(input: $input) { id monitored }
}`;

export const setTitleMonitoredMutation = `mutation SetTitleMonitored($input: SetTitleMonitoredInput!) {
  setTitleMonitored(input: $input) { id monitored }
}`;

export const updateTitleMutation = `mutation UpdateTitle($input: UpdateTitleInput!) {
  updateTitle(input: $input) {
    id
    name
    facet
    tags: labels
    searchLanguages
    searchAliases
    monitored
    minAvailability
    qualityProfileId
    rootFolderId
    rootFolderPath
    monitorType
    useSeasonFolders
    monitorSpecials
    interSeasonMovies
    fillerPolicy
    recapPolicy
  }
}`;

export function buildSetTitleMonitoredBatchMutation(count: number): string {
  const variables = Array.from(
    { length: count },
    (_, index) => `$input${index}: SetTitleMonitoredInput!`,
  ).join(", ");
  const fields = Array.from(
    { length: count },
    (_, index) =>
      `item${index}: setTitleMonitored(input: $input${index}) { id monitored }`,
  ).join("\n");

  return `mutation SetTitleMonitoredBatch(${variables}) {
${fields}
}`;
}

export function buildUpdateTitleBatchMutation(count: number): string {
  const variables = Array.from(
    { length: count },
    (_, index) => `$input${index}: UpdateTitleInput!`,
  ).join(", ");
  const fields = Array.from(
    { length: count },
    (_, index) => `item${index}: updateTitle(input: $input${index}) { id }`,
  ).join("\n");

  return `mutation UpdateTitleBatch(${variables}) {
${fields}
}`;
}

export function buildDeleteTitleBatchMutation(count: number): string {
  const variables = Array.from(
    { length: count },
    (_, index) => `$input${index}: DeleteTitleInput!`,
  ).join(", ");
  const fields = Array.from(
    { length: count },
    (_, index) => `item${index}: deleteTitle(input: $input${index}) {
      id
  }`,
  ).join("\n");

  return `mutation DeleteTitleBatch(${variables}) {
${fields}
}`;
}

export const fixTitleMatchMutation = `mutation FixTitleMatch($input: FixTitleMatchInput!) {
  fixTitleMatch(input: $input) {
    hydrated
    warnings
    libraryScan {
      scanned
      matched
      imported
      skipped
      unmatched
    }
    title {
      id
      name
      facet
      externalIds {
        source
        value
      }
      imdbId
      slug
      metadataFetchedAt
    }
  }
}`;

// Folder-match correction. Ownership of a folder another title holds is never
// taken silently: the caller must send SWAP or TAKE_OVER for that case.
export const applyTitleFolderChangeMutation = `mutation ApplyTitleFolderChange($input: ApplyTitleFolderChangeInput!) {
  applyTitleFolderChange(input: $input) {
    outcome
    title {
      id
      name
      folderPath
    }
    previousFolderPath
    detachedMediaFileCount
    scan {
      scanned
      matched
      imported
      skipped
      unmatched
    }
    swappedTitle {
      id
      name
      folderPath
    }
    swappedTitleScan {
      scanned
      matched
      imported
      skipped
      unmatched
    }
    displacedTitle {
      id
      name
      previousFolderPath
      repairReasonCode
    }
  }
}`;

export const setPrimaryMovieFileMutation = `mutation SetPrimaryMovieFile($input: SetPrimaryMovieFileInput!) {
  setPrimaryMovieFile(input: $input) {
    id
  }
}`;

// One server-side interactive search job replaces the retired
// per-item trigger mutations; progress is polled via acquisitionSearchJobQuery.
export const triggerAcquisitionSearchMutation = `mutation TriggerAcquisitionSearch($input: TriggerAcquisitionSearchInput!) {
  triggerAcquisitionSearch(input: $input) {
    jobRun {
      id jobKey displayName category section status triggerSource
      startedAt completedAt summaryJson summaryText errorText progressJson
    }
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

export const cancelAcquisitionSearchMutation = `mutation CancelAcquisitionSearch($id: ID!) {
  cancelAcquisitionSearch(id: $id) {
    id
    accepted
  }
}`;

// Hotfix 0.17.1: starts the server-side interactive release-search job; the
// snapshot is then polled via interactiveReleaseSearchQuery.
export const startInteractiveReleaseSearchMutation =
  startInteractiveReleaseSearchMutationWith();

/** The start document for the Indexers › Search pane. */
export const indexerSearchStartInteractiveReleaseSearchMutation =
  startInteractiveReleaseSearchMutationWith(INDEXER_SEARCH_EXTRA_RESULT_FIELDS);

function startInteractiveReleaseSearchMutationWith(
  extraResultFields = "",
): string {
  // The Indexers › Search pane runs query searches, which judge no profile.
  const profileResults = extraResultFields
    ? ""
    : QUALITY_PROFILE_SEARCH_RESULTS_SELECTION;
  return `mutation StartInteractiveReleaseSearch($input: SearchReleasesInput!) {
  startInteractiveReleaseSearch(input: $input) {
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
      skipReason
      skippedUntil
      rateLimited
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

// Fetches the following page of a query search from its `nextCursor`; the
// returned job is then polled like a started one.
export const continueInteractiveReleaseSearchMutation =
  continueInteractiveReleaseSearchMutationWith();

/** The next-page document for the Indexers › Search pane. */
export const indexerSearchContinueInteractiveReleaseSearchMutation =
  continueInteractiveReleaseSearchMutationWith(
    INDEXER_SEARCH_EXTRA_RESULT_FIELDS,
  );

function continueInteractiveReleaseSearchMutationWith(
  extraResultFields = "",
): string {
  return `mutation ContinueInteractiveReleaseSearch($after: String!, $first: Int) {
  continueInteractiveReleaseSearch(after: $after, first: $first) {
    id
    state
    nextCursor
    deadlineReached
    failureReason
    failureReasonCode
    results {${RELEASE_SEARCH_RESULT_FIELDS}${extraResultFields}
    }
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
      skipReason
      skippedUntil
      rateLimited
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

export const cancelInteractiveReleaseSearchMutation = `mutation CancelInteractiveReleaseSearch($id: ID!) {
  cancelInteractiveReleaseSearch(id: $id) {
    id
    accepted
  }
}`;

// Spec 0002 D4: a title-less search row carries no candidate token, so the grab
// dialog mints one against the title the operator picked and then queues it
// with the existing queue mutations. The payload is the same release row, now
// carrying `candidateToken` and the server-resolved `queueScope` (D11).
export const issueInteractiveReleaseCandidateTokenMutation = `mutation IssueInteractiveReleaseCandidateToken($input: IssueInteractiveReleaseCandidateTokenInput!) {
  issueInteractiveReleaseCandidateToken(input: $input) {${RELEASE_SEARCH_RESULT_FIELDS}
  }
}`;

// Starts a grab in the background. The request returns as soon as the job is
// recorded; `grabJobResultQuery` reads the outcome once the job has finished.
export const startGrabMutation = `mutation StartGrab($input: StartGrabInput!) {
  startGrab(input: $input) {
    jobRun {
      id jobKey displayName category section status triggerSource
      startedAt completedAt summaryJson summaryText errorText progressJson
    }
  }
}`;

export const pauseWantedItemMutation = `mutation PauseWantedItem($id: ID!) {
  pauseWantedItem(id: $id) {
    id
  }
}`;

export const resumeWantedItemMutation = `mutation ResumeWantedItem($id: ID!) {
  resumeWantedItem(id: $id) {
    id
  }
}`;

// ── RSS Sync ─────────────────────────────────────────────────────────────

export const triggerRssSyncMutation = `mutation TriggerRssSync {
  triggerRssSync {
    releasesFetched
    releasesMatched
    releasesGrabbed
    releasesHeld
  }
}`;

// ── Pending Releases ─────────────────────────────────────────────────────

export const dismissPendingReleaseMutation = `mutation DismissPendingRelease($id: ID!) {
  dismissPendingRelease(id: $id) {
    id
  }
}`;

// ── Plugins ──────────────────────────────────────────────────────────────

export const dismissPluginRestoreWarningsMutation = `mutation DismissPluginRestoreWarnings {
  dismissPluginRestoreWarnings {
    outageMessage
    blockedActions
    restoreWarnings
  }
}`;

export const refreshPluginCatalogMutation = `mutation RefreshPluginCatalog {
  refreshPluginCatalog {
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
    sourceUrl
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
}`;

export const beginInstallPluginMutation = `mutation BeginInstallPlugin($pluginId: ID!) {
  beginInstallPlugin(pluginId: $pluginId) {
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

export const uninstallPluginMutation = `mutation UninstallPlugin($pluginId: ID!) {
  uninstallPlugin(pluginId: $pluginId) {
    pluginId
  }
}`;

export const togglePluginMutation = `mutation TogglePlugin($input: TogglePluginInput!) {
  togglePlugin(input: $input) {
    id
    pluginId
    name
    description
    version
    sdkVersion
    sdkConstraint
    pluginType
    providerType
    isEnabled
    isBuiltin
    sourceKind
    sourceUrl
    publisher
    supportTier
    docsUrl
    sourceRepo
    manifestUrl
    wasmDigest
    artifactDigest
    installedAt
    updatedAt
  }
}`;

export const beginUpgradePluginMutation = `mutation BeginUpgradePlugin($pluginId: ID!) {
  beginUpgradePlugin(pluginId: $pluginId) {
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

export const inspectManualPluginRepoMutation = `mutation InspectManualPluginRepo($input: ManualPluginRepoInput!) {
  inspectManualPluginRepo(input: $input) {
    githubRepoUrl
    plugin {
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
      sourceUrl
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
  }
}`;

export const installManualPluginMutation = `mutation InstallManualPlugin($input: ManualPluginRepoInput!) {
  installManualPlugin(input: $input) {
    id
    pluginId
    name
    description
    version
    sdkVersion
    sdkConstraint
    pluginType
    providerType
    isEnabled
    isBuiltin
    sourceKind
    sourceUrl
    publisher
    supportTier
    docsUrl
    sourceRepo
    manifestUrl
    wasmDigest
    artifactDigest
    installedAt
    updatedAt
  }
}`;

export const installUploadedPluginMutation = `mutation InstallUploadedPlugin($input: ManualPluginUploadInput!) {
  installUploadedPlugin(input: $input) {
    id
    pluginId
    name
    description
    version
    sdkVersion
    sdkConstraint
    pluginType
    providerType
    isEnabled
    isBuiltin
    sourceKind
    sourceUrl
    publisher
    supportTier
    docsUrl
    sourceRepo
    manifestUrl
    wasmDigest
    artifactDigest
    installedAt
    updatedAt
  }
}`;

// ── Recycle Bin ─────────────────────────────────────────────────────────

export const restoreRecycledItemMutation = `mutation RestoreRecycledItem($id: ID!, $clearBadFile: Boolean) {
  restoreRecycledItem(id: $id, clearBadFile: $clearBadFile) {
    id
    jobRun {
      id
      jobKey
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
    }
  }
}`;

export const restoreRecycledItemsMutation = `mutation RestoreRecycledItems($input: RestoreRecycledItemsInput!) {
  restoreRecycledItems(input: $input) {
    ids
    jobRun {
      id
      jobKey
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
    }
  }
}`;

export const deleteRecycledItemMutation = `mutation DeleteRecycledItem($id: ID!) {
  deleteRecycledItem(id: $id) {
    id
    deleted
  }
}`;

export const deleteRecycledItemsMutation = `mutation DeleteRecycledItems($input: DeleteRecycledItemsInput!) {
  deleteRecycledItems(input: $input) {
    ids
    jobRun {
      id
      jobKey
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
    }
  }
}`;

export const emptyRecycleBinMutation = `mutation EmptyRecycleBin($libraryIds: [ID!]) {
  emptyRecycleBin(libraryIds: $libraryIds) {
    jobRun {
      id
      jobKey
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
    }
  }
}`;

export const updateRecycleBinSettingsMutation = `mutation UpdateRecycleBinSettings($input: UpdateRecycleBinSettingsInput!) {
  updateRecycleBinSettings(input: $input) {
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
    relocation {
      movedCount
      failures {
        entryId
        fromPath
        reason
      }
    }
  }
}`;

export const updateVerificationSettingsMutation = `mutation UpdateVerificationSettings($input: UpdateVerificationSettingsInput!) {
  updateVerificationSettings(input: $input) {
    depth
  }
}`;

export const updatePluginAutoUpdateSettingsMutation = `mutation UpdatePluginAutoUpdateSettings($input: UpdatePluginAutoUpdateSettingsInput!) {
  updatePluginAutoUpdateSettings(input: $input) {
    enabled
  }
}`;

// ── Notifications ────────────────────────────────────────────────────────

export const createNotificationChannelMutation = `mutation CreateNotificationChannel($input: CreateNotificationChannelInput!) {
  createNotificationChannel(input: $input) {
    id
    name
    channelType
    mediaServerConnectionId
    config {${PROVIDER_CONFIG_VALUE_FIELDS}
    }
    storedSecretKeys
    isEnabled
    createdAt
    updatedAt
  }
}`;

export const updateNotificationChannelMutation = `mutation UpdateNotificationChannel($input: UpdateNotificationChannelInput!) {
  updateNotificationChannel(input: $input) {
    id
    name
    channelType
    mediaServerConnectionId
    config {${PROVIDER_CONFIG_VALUE_FIELDS}
    }
    storedSecretKeys
    isEnabled
    createdAt
    updatedAt
  }
}`;

export const deleteNotificationChannelMutation = `mutation DeleteNotificationChannel($id: ID!) {
  deleteNotificationChannel(id: $id) {
    id
  }
}`;

export const testNotificationChannelMutation = `mutation TestNotificationChannel($id: ID!) {
  testNotificationChannel(id: $id) {
    id
    status
    message
    retryAfterSeconds
  }
}`;

export const createNotificationSubscriptionMutation = `mutation CreateNotificationSubscription($input: CreateNotificationSubscriptionInput!) {
  createNotificationSubscription(input: $input) {
    id
    channelId
    targetKind
    targetId
    eventType
    scope
    scopeId
    isEnabled
    createdAt
    updatedAt
  }
}`;

export const updateNotificationSubscriptionMutation = `mutation UpdateNotificationSubscription($input: UpdateNotificationSubscriptionInput!) {
  updateNotificationSubscription(input: $input) {
    id
    channelId
    targetKind
    targetId
    eventType
    scope
    scopeId
    isEnabled
    createdAt
    updatedAt
  }
}`;

export const deleteNotificationSubscriptionMutation = `mutation DeleteNotificationSubscription($id: ID!) {
  deleteNotificationSubscription(id: $id) {
    id
  }
}`;

// ── Rule Sets ────────────────────────────────────────────────────────────

export const createRuleSetMutation = `mutation CreateRuleSet($input: CreateRuleSetInput!) {
  createRuleSet(input: $input) {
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
    isManaged
    managedKey
    managedTagFilter
    createdAt
    updatedAt
  }
}`;

export const updateRuleSetMutation = `mutation UpdateRuleSet($input: UpdateRuleSetInput!) {
  updateRuleSet(input: $input) {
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
    isManaged
    managedKey
    managedTagFilter
    createdAt
    updatedAt
  }
}`;

export const deleteRuleSetMutation = `mutation DeleteRuleSet($id: ID!) {
  deleteRuleSet(id: $id) {
    id
  }
}`;

export const toggleRuleSetMutation = `mutation ToggleRuleSet($input: ToggleRuleSetInput!) {
  toggleRuleSet(input: $input) {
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
    isManaged
    managedKey
    managedTagFilter
    createdAt
    updatedAt
  }
}`;

export const validateRuleSetMutation = `mutation ValidateRuleSet($input: ValidateRuleSetInput!) {
  validateRuleSet(input: $input) {
    valid
    diagnostics { code message line column path }
    errors
  }
}`;

export const translateArrCustomFormatsMutation = `mutation TranslateArrCustomFormats($input: TranslateArrCustomFormatsInput!) {
  translateArrCustomFormats(input: $input) {
    regoSource
    name
    description
    appliedFacets
    formats {
      id
      name
      status
      diagnostics { code severity message location formatId specificationIndex }
      suggestedScores { label score }
      specifications { index negate }
      inspectionDiagnostics { code severity message location formatId specificationIndex }
    }
    diagnostics { code severity message location formatId specificationIndex }
    inspectionDiagnostics { code severity message location formatId specificationIndex }
  }
}`;

export const testRuleSetMutation = `mutation TestRuleSet($input: TestRuleSetInput!) {
  testRuleSet(input: $input) {
    score
    releaseName
    mediaFileId
    listing {
      protocol
      publishedAt
      ageDays
      thumbsUp
      thumbsDown
      isPasswordProtected
      indexerLanguages
      infoHash
      tracker
      trackerTorrentId
      extra
      capturedAt
    }
    allowed
    blocked
    minimumScoreMet
    profileName
    context {
      titleName
      libraryName
      facet
      language
      tags
      episodeLabel
    }
    parsed {
      releaseGroup
      quality
      source
      season
      episode
      edition
      videoCodec
      audio
      year
      audioLanguages
      sizeBytes
    }
    ruleSets {
      ruleSetId
      ruleSetName
      origin
      score
      matched
      blocked
      isDraft
      entries {
        code
        delta
        blocked
        kind
      }
      messages
    }
    draftContribution {
      score
      matched
      blocked
      applies
      enabled
      message
    }
    errors {
      code
      message
      ruleSetId
    }
  }
}`;

export const installTrackedRulePackMutation = `mutation InstallTrackedRulePack($packId: String!, $templateIds: [String!]!) {
  installTrackedRulePack(packId: $packId, templateIds: $templateIds) {
    packId
    revision
  }
}`;

export const previewTrackedRulePackUpdateMutation = `mutation PreviewTrackedRulePackUpdate($packId: String!) {
  previewTrackedRulePackUpdate(packId: $packId) {
    version
    digest
    revision
    addedTemplateIds
    changedTemplateIds
    removedTemplateIds
  }
}`;

export const updateTrackedRulePackMutation = `mutation UpdateTrackedRulePack($packId: String!, $version: String!, $digest: String!, $revision: Long!) {
  updateTrackedRulePack(packId: $packId, version: $version, digest: $digest, revision: $revision) {
    packId
    revision
  }
}`;

export const setTrackedRulePackSettingsMutation = `mutation SetTrackedRulePackSettings($packId: String!, $enabledTemplateIds: [String!]!, $priorities: [TrackedRulePackPriorityInput!]!, $autoUpdate: Boolean!, $expectedRevision: Long!, $tagFilters: [TrackedRulePackTagFilterInput!], $facetScopes: [TrackedRulePackFacetScopeInput!]) {
  setTrackedRulePackSettings(packId: $packId, enabledTemplateIds: $enabledTemplateIds, priorities: $priorities, autoUpdate: $autoUpdate, expectedRevision: $expectedRevision, tagFilters: $tagFilters, facetScopes: $facetScopes) {
    packId
    revision
  }
}`;

export const copyTrackedRulePackRuleMutation = `mutation CopyTrackedRulePackRule($ruleSetId: ID!, $name: String!, $description: String!, $regoSource: String!, $appliedFacets: [String!]!, $priority: Int!) {
  copyTrackedRulePackRule(ruleSetId: $ruleSetId, name: $name, description: $description, regoSource: $regoSource, appliedFacets: $appliedFacets, priority: $priority) {
    id
  }
}`;

export const uninstallTrackedRulePackMutation = `mutation UninstallTrackedRulePack($packId: String!, $revision: Long!) {
  uninstallTrackedRulePack(packId: $packId, revision: $revision) {
    packId
  }
}`;

// ── Lifecycle Rules ─────────────────────────────────────────────────
//
// Lifecycle rule sets are saved disabled. Preview runs a matcher read-only:
// it reports what a rule would select, and changes nothing.

export const createLifecycleRuleSetMutation = `mutation CreateLifecycleRuleSet($input: CreateLifecycleRuleSetInput!) {
  createLifecycleRuleSet(input: $input) {${LIFECYCLE_RULE_SET_DETAIL_FIELDS}
  }
}`;

export const updateLifecycleRuleSourceMutation = `mutation UpdateLifecycleRuleSource($input: UpdateLifecycleRuleSourceInput!) {
  updateLifecycleRuleSource(input: $input) {${LIFECYCLE_RULE_SET_DETAIL_FIELDS}
  }
}`;

export const updateLifecycleRuleMetadataMutation = `mutation UpdateLifecycleRuleMetadata($input: UpdateLifecycleRuleMetadataInput!) {
  updateLifecycleRuleMetadata(input: $input) {${LIFECYCLE_RULE_SET_FIELDS}
  }
}`;

export const deleteLifecycleRuleSetMutation = `mutation DeleteLifecycleRuleSet($id: ID!) {
  deleteLifecycleRuleSet(id: $id) {
    id
  }
}`;

export const validateLifecycleRuleMutation = `mutation ValidateLifecycleRule($input: ValidateLifecycleRuleInput!) {
  validateLifecycleRule(input: $input) {
    valid
    diagnostics { code message line column path }
    warnings { code message line column path }
    errors
    declaredActions {${LIFECYCLE_DECLARED_ACTIONS_FIELDS}
    }
  }
}`;

export const previewLifecycleRuleMutation = `mutation PreviewLifecycleRule($input: PreviewLifecycleRuleInput!) {
  previewLifecycleRule(input: $input) {
    ruleSetId
    sourceContentHash
    evaluatedAt
    titles {
      excluded
      dueAt
      dueAtIsEstimate
      subjectKind
      subjectId
      subjectLabel
      fileCount
      totalSizeBytes
      titleId
      titleName
      facet
      libraryId
      outcome
      reasonCodes
      error
      errorCode
      actions {${LIFECYCLE_DECIDED_ACTIONS_FIELDS}
      }
      facts
    }
  }
}`;

/// Enabling a rule that deletes files must confirm the reviewed revision, scope
/// and current candidate count. When the count no longer matches, the server
/// rejects the call with the real count in the message and the dialog re-asks
/// against that number. The caller refetches the list afterwards, so the
/// selection stays at what it needs to correlate the response.
export const setLifecycleRuleStateMutation = `mutation SetLifecycleRuleState($ruleSetId: ID!, $state: LifecycleRuleState!, $confirmation: LifecycleRuleArmingConfirmationInput) {
  setLifecycleRuleState(ruleSetId: $ruleSetId, state: $state, confirmation: $confirmation) {
    id
    state
  }
}`;

export const setLifecycleInstanceGatesMutation = `mutation SetLifecycleInstanceGates($input: SetLifecycleInstanceGatesInput!) {
  setLifecycleInstanceGates(input: $input) {
    enabled
    actionsPaused
  }
}`;

export const excludeLifecycleSubjectMutation = `mutation ExcludeLifecycleSubject($input: ExcludeLifecycleSubjectInput!) {
  excludeLifecycleSubject(input: $input) {${LIFECYCLE_EXCLUSION_FIELDS}
  }
}`;

export const removeLifecycleExclusionMutation = `mutation RemoveLifecycleExclusion($id: ID!) {
  removeLifecycleExclusion(id: $id) {
    id
  }
}`;

export const runLifecycleEvaluationNowMutation = `mutation RunLifecycleEvaluationNow($ruleSetId: ID) {
  runLifecycleEvaluationNow(ruleSetId: $ruleSetId) {
    started
    message
  }
}`;

export const runLifecycleActionHandlerNowMutation = `mutation RunLifecycleActionHandlerNow($ruleSetId: ID!) {
  runLifecycleActionHandlerNow(ruleSetId: $ruleSetId) {
    started
    message
  }
}`;

// ── Request Rules ─────────────────────────────────────────────────────
//
// A rule is created disabled; `setRequestRuleEnabled` turns it on or off.

export const createRequestRuleSetMutation = `mutation CreateRequestRuleSet($input: CreateRequestRuleSetInput!) {
  createRequestRuleSet(input: $input) {${REQUEST_RULE_SET_DETAIL_FIELDS}
  }
}`;

export const updateRequestRuleSourceMutation = `mutation UpdateRequestRuleSource($input: UpdateRequestRuleSourceInput!) {
  updateRequestRuleSource(input: $input) {${REQUEST_RULE_SET_DETAIL_FIELDS}
  }
}`;

export const updateRequestRuleMetadataMutation = `mutation UpdateRequestRuleMetadata($input: UpdateRequestRuleMetadataInput!) {
  updateRequestRuleMetadata(input: $input) {${REQUEST_RULE_SET_FIELDS}
  }
}`;

export const setRequestRuleEnabledMutation = `mutation SetRequestRuleEnabled($ruleSetId: ID!, $enabled: Boolean!) {
  setRequestRuleEnabled(ruleSetId: $ruleSetId, enabled: $enabled) {${REQUEST_RULE_SET_FIELDS}
  }
}`;

export const deleteRequestRuleSetMutation = `mutation DeleteRequestRuleSet($id: ID!) {
  deleteRequestRuleSet(id: $id) {
    id
  }
}`;

export const validateRequestRuleMutation = `mutation ValidateRequestRule($input: ValidateRequestRuleInput!) {
  validateRequestRule(input: $input) {
    valid
    diagnostics { code message line column path }
    warnings { code message line column path }
    errors
    declaredActions {${REQUEST_DECLARED_ACTIONS_FIELDS}
    }
  }
}`;

/// The author's preview. Unlike the requester's pre-flight it returns the input
/// document the matcher actually saw, which is the "why did this not match"
/// affordance, and a synthesised single-rule decision whose vote is the rule's
/// own — `revisionNumber` on it is 0 and must not be rendered as a revision.
export const previewRequestRuleMutation = `mutation PreviewRequestRule($input: PreviewRequestRuleInput!) {
  previewRequestRule(input: $input) {
    ruleSetId
    sourceContentHash
    metadataPartial
    undefinedTags
    inputDocument
    reportVote
    reportOutcome
    decision {${REQUEST_RULE_DECISION_FIELDS}
      shaping {${REQUEST_SHAPING_FIELDS}
      }
    }
  }
}`;

// ── Title retention claims ────────────────────────────────────────────
//
// Keeping a title permanently ends its lease: the lease is left CONVERTED as
// history and nothing replaces it, so the title carries no expiry. Each of the
// three mutations returns the claim it changed.

export const extendTitleClaimMutation = `mutation ExtendTitleClaim($input: ExtendTitleClaimInput!) {
  extendTitleClaim(input: $input) {${TITLE_CLAIM_FIELDS}
  }
}`;

export const convertTitleClaimToPermanentMutation = `mutation ConvertTitleClaimToPermanent($input: ConvertTitleClaimToPermanentInput!) {
  convertTitleClaimToPermanent(input: $input) {${TITLE_CLAIM_FIELDS}
  }
}`;

export const releaseTitleClaimMutation = `mutation ReleaseTitleClaim($input: ReleaseTitleClaimInput!) {
  releaseTitleClaim(input: $input) {${TITLE_CLAIM_FIELDS}
  }
}`;

export const setTitleRequiredAudioMutation = `mutation SetTitleRequiredAudio($input: SetTitleRequiredAudioInput!) {
  setTitleRequiredAudio(input: $input) {
    titleId
    facet
    languages
    updated
  }
}`;

// ── Setup Wizard ──────────────────────────────────────────────────────

export const completeSetupMutation = `mutation CompleteSetup($sourceImportRunId: ID) {
  completeSetup(sourceImportRunId: $sourceImportRunId) {
    completed
  }
}`;

// ── External Import (Sonarr/Radarr) ──────────────────────────────────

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

// Lightweight per-instance connection probe for the Connect step (fired on
// blur). Does NOT start a warmup — the wizard starts that separately on success.
export const validateExternalImportConnectionMutation = `mutation ValidateExternalImportConnection($input: ValidateExternalImportConnectionInput!) {
  validateExternalImportConnection(input: $input) {
    kind
    baseUrl
    connected
    version
    error
  }
}`;

// Per-instance warmup. Runs concurrently across distinct instances; returns a
// progress snapshot whose sessionId the wizard tracks per instance.
export const startExternalImportArrSourceWarmupMutation = `mutation StartExternalImportArrSourceWarmup($input: StartExternalImportArrSourceWarmupInput!) {
  startExternalImportArrSourceWarmup(input: $input) {${EXTERNAL_IMPORT_MONITOR_WARMUP_PROGRESS_FIELDS}
  }
}`;

export const startExternalImportProwlarrWarmupMutation = `mutation StartExternalImportProwlarrWarmup($input: StartExternalImportProwlarrWarmupInput!) {
  startExternalImportProwlarrWarmup(input: $input) {${EXTERNAL_IMPORT_MONITOR_WARMUP_PROGRESS_FIELDS}
  }
}`;

export const cancelExternalImportArrSourceWarmupMutation = `mutation CancelExternalImportArrSourceWarmup($sessionId: ID!) {
  cancelExternalImportArrSourceWarmup(sessionId: $sessionId) {
    sessionId
    canceled
  }
}`;

export const previewExternalImportMutation = `mutation PreviewExternalImport($input: PreviewExternalImportInput!) {
  previewExternalImport(input: $input) {
    prowlarrConnected
    prowlarrVersion
    prowlarrError
    arrSources {
      sessionId
      sourceKey
      kind
      baseUrl
      connected
      version
      status
      error
      fileEvidenceDirect
      fileEvidenceFromHistory
      fileEvidencePartial
    }
    rootFolders {
      sourceWarmupSessionId
      sourceKey
      kind
      arrRootPath
    }
    downloadClients {
      sourceKeys name implementation scryerClientType
      host port useSsl urlBase username apiKeyPresent
      dedupKey supported requiresPasswordOverride
    }
    indexers {
      sourceKeys name implementation scryerProviderType
      baseUrl apiKeyPresent dedupKey supported
      childCount childNames requiresApiKeyOverride apiKeyHelpUrl
    }
  }
}`;

const sourceImportJobFields = `runId active ready updatedAt items { key name configId kind state reason message }`;
export const startExternalImportSourcesMutation = `mutation StartExternalImportSources($requestKey: String!, $input: ExecuteExternalImportInput!) {
  startExternalImportSources(requestKey: $requestKey, input: $input) { ${sourceImportJobFields} }
}`;
export const externalImportSourceStatusMutation = `mutation ExternalImportSourceStatus($runId: ID!) {
  externalImportSourceStatus(runId: $runId) { ${sourceImportJobFields} }
}`;
export const retryExternalImportSourcesMutation = `mutation RetryExternalImportSources($runId: ID!, $corrections: [IndexerApiKeyOverrideInput!]!) {
  retryExternalImportSources(runId: $runId, corrections: $corrections) { ${sourceImportJobFields} }
}`;
export const skipExternalImportSourceMutation = `mutation SkipExternalImportSource($runId: ID!, $key: String!) {
  skipExternalImportSource(runId: $runId, key: $key) { ${sourceImportJobFields} }
}`;

// Starts a background import of external rules; progress arrives through the
// job-run stream and the final report through externalRuleImportStatusQuery.
export const startExternalRuleImportMutation = `mutation StartExternalRuleImport($requestKey: String!, $input: ExternalRuleImportInput!) {
  startExternalRuleImport(requestKey: $requestKey, input: $input) {
${JOB_RUN_FIELDS}
  }
}`;

export const finalizeExternalImportMutation = `mutation FinalizeExternalImport($input: FinalizeExternalImportInput!) {
  finalizeExternalImport(input: $input) {
    monitorWarmupSessionId
    finalizeSessionId
    progress {
      sessionId
      status
      snapshotBuildProgress { total completed failed }
      errorMessage
    }
  }
}`;

// Sensitive draft (API keys / passwords) — stored server-side, encrypted,
// owner-scoped singleton. Requires ManageSystemSettings + config step-up.
export const saveExternalImportSetupSecretDraftMutation = `mutation SaveExternalImportSetupSecretDraft($input: SaveExternalImportSetupSecretDraftInput!) {
  saveExternalImportSetupSecretDraft(input: $input) {
    overwroteAnotherUserDraft
    updatedAt
  }
}`;

export const clearExternalImportSetupSecretDraftMutation = `mutation ClearExternalImportSetupSecretDraft {
  clearExternalImportSetupSecretDraft {
      cleared
}
}`;

export const rehydrateAllMetadataMutation = `mutation RehydrateAllMetadata($input: RehydrateAllMetadataInput!) {
  rehydrateAllMetadata(input: $input) {
    language
    titlesCleared
  }
}`;

const ppScriptFields = POST_PROCESSING_SCRIPT_FIELDS;

export const updateScriptInterpreterSettingsMutation = `mutation UpdateScriptInterpreterSettings($input: ScriptInterpreterSettingsInput!) {
  updateScriptInterpreterSettings(input: $input) {${SCRIPT_INTERPRETER_SETTINGS_FIELDS}  }
}`;

export const createPostProcessingScriptMutation = `mutation CreatePostProcessingScript($input: CreatePostProcessingScriptInput!) {
  createPostProcessingScript(input: $input) {${ppScriptFields}}
}`;

export const updatePostProcessingScriptMutation = `mutation UpdatePostProcessingScript($input: UpdatePostProcessingScriptInput!) {
  updatePostProcessingScript(input: $input) {${ppScriptFields}}
}`;

export const deletePostProcessingScriptMutation = `mutation DeletePostProcessingScript($id: ID!) {
  deletePostProcessingScript(id: $id) {
    id
  }
}`;

export const togglePostProcessingScriptMutation = `mutation TogglePostProcessingScript($id: ID!, $inlineShellAcknowledged: Boolean) {
  togglePostProcessingScript(id: $id, inlineShellAcknowledged: $inlineShellAcknowledged) {${ppScriptFields}}
}`;

// Input type companions — keep in sync with the multi-instance external-import
// inputs in crates/scryer-interface-media-types/src/lib.rs.
export type DownloadClientApiKeyOverride = {
  dedupKey: string;
  apiKey: string;
};

export type DownloadClientPasswordOverride = {
  dedupKey: string;
  password: string;
};

export type IndexerApiKeyOverride = {
  dedupKey: string;
  apiKey: string;
};

export type ExternalArrSourceKind = "SONARR" | "RADARR";
export type ExternalImportConnectionKind = "SONARR" | "RADARR" | "PROWLARR";

export type ExternalImportConnectionInput = {
  baseUrl: string;
  apiKey: string;
};

export type ValidateExternalImportConnectionInput = {
  kind: ExternalImportConnectionKind;
  connection: ExternalImportConnectionInput;
};

export type StartExternalImportArrSourceWarmupInput = {
  kind: ExternalArrSourceKind;
  connection: ExternalImportConnectionInput;
};

export type StartExternalImportProwlarrWarmupInput = {
  connection: ExternalImportConnectionInput;
};

export type PreviewExternalImportInput = {
  sourceWarmupSessionIds: string[];
  prowlarrWarmupSessionId?: string | null;
  prowlarr?: ExternalImportConnectionInput | null;
};

export type ExecuteExternalImportInput = {
  sourceWarmupSessionIds: string[];
  prowlarr?: ExternalImportConnectionInput | null;
  selectedDownloadClientDedupKeys: string[];
  selectedIndexerDedupKeys: string[];
  downloadClientApiKeyOverrides: DownloadClientApiKeyOverride[];
  downloadClientPasswordOverrides: DownloadClientPasswordOverride[];
  indexerApiKeyOverrides: IndexerApiKeyOverride[];
};

// `sourceWarmupSessionId`/`sourceKey`/`kind` are null for a manually-added root
// (one no Sonarr/Radarr instance reported); such a root only registers its
// Scryer-host path on the target library and carries no monitored status.
export type ExternalImportSourceLibraryMappingInput = {
  sourceWarmupSessionId?: string | null;
  sourceKey?: string | null;
  kind?: ExternalArrSourceKind | null;
  arrRootPath: string;
  scryerRootPath: string;
  libraryId: string;
  facet: "MOVIE" | "SERIES" | "ANIME";
};

export type FinalizeExternalImportInput = {
  sourceImportRunId?: string | null;
  sourceWarmupSessionIds: string[];
  mappings: ExternalImportSourceLibraryMappingInput[];
};

export type ExternalImportAggregateWarmupProgressInput = {
  sourceWarmupSessionIds: string[];
};

export type ExternalImportSetupInstanceApiKeyInput = {
  instanceId: string;
  kind: ExternalImportConnectionKind;
  apiKey: string;
};

export type SaveExternalImportSetupSecretDraftInput = {
  instanceApiKeys: ExternalImportSetupInstanceApiKeyInput[];
  downloadClientApiKeyOverrides: DownloadClientApiKeyOverride[];
  downloadClientPasswordOverrides: DownloadClientPasswordOverride[];
  indexerApiKeyOverrides: IndexerApiKeyOverride[];
};

// ── Subtitle mutations ──────────────────────────────────────────────────────

export const searchSubtitlesMutation = `mutation SearchSubtitles($input: SearchSubtitlesInput!) {
  searchSubtitles(input: $input) {
    status
    language
    availableLanguages
    results {
      provider
      providerFileId
      language
      releaseInfo
      score
      scorePercent
      hearingImpaired
      forced
      aiTranslated
      machineTranslated
      uploader
      downloadCount
      hashMatched
      providerConfigId
    }
  }
}`;

export const downloadSubtitleMutation = `mutation DownloadSubtitle($input: DownloadSubtitleInput!) {
  downloadSubtitle(input: $input) {
    mediaFileId
    providerFileId
    downloaded
  }
}`;

export const deleteExternalSubtitleMutation = `mutation DeleteExternalSubtitle($input: DeleteExternalSubtitleInput!) {
  deleteExternalSubtitle(input: $input) {
    id
    deleted
  }
}`;

export const blocklistExternalSubtitleMutation = `mutation BlocklistExternalSubtitle($input: BlocklistExternalSubtitleInput!) {
  blocklistExternalSubtitle(input: $input) {
    id
    blocklisted
  }
}`;

export const submitMediaIssueMutation = `mutation SubmitMediaIssue($input: SubmitMediaIssueInput!) {
  submitMediaIssue(input: $input) {
    id
    status
    remediation
    authorizedRemediation
    executionStatus
    fileName
  }
}`;

export const approveMediaIssueMutation = `mutation ApproveMediaIssue($issueId: ID!) {
  approveMediaIssue(issueId: $issueId) {
    id
    status
    authorizedRemediation
    executionStatus
  }
}`;

export const approveMediaIssueRecycleSearchMutation = `mutation ApproveMediaIssueRecycleSearch($issueId: ID!, $previewFingerprint: String!, $recycleBothNames: Boolean) {
  approveMediaIssueRecycleSearch(
    issueId: $issueId
    previewFingerprint: $previewFingerprint
    recycleBothNames: $recycleBothNames
  ) {
    id
    status
    authorizedRemediation
    executionStatus
  }
}`;

export const rejectMediaIssueMutation = `mutation RejectMediaIssue($issueId: ID!) {
  rejectMediaIssue(issueId: $issueId) {
    id
    status
  }
}`;

export const clearTitleReleaseBlocklistEntryMutation = `mutation ClearTitleReleaseBlocklistEntry($id: ID!) {
  clearTitleReleaseBlocklistEntry(id: $id) {
    id
  }
}`;

// ── Import retry mutations ────────────────────────────────────────────────

export const retryImportMutation = `mutation RetryImport($input: RetryImportInput!) {
  retryImport(input: $input) {
    importId
    decision
    skipReason
    titleId
    sourcePath
    destPath
    errorMessage
  }
}`;

export const releaseHeldImportSourcesMutation = `mutation ReleaseHeldImportSources($input: ReleaseHeldImportSourcesInput!) {
  releaseHeldImportSources(input: $input) {
    importId
    releasedImportIds
    settlement
    clientPolicy
    workspaceRemoved
    workspacesRemoved
    preservedWorkspaceReasons
    workspaceLookupIncomplete
  }
}`;

export const cancelActiveImportMutation = `mutation CancelActiveImport($streamId: ID!) {
  cancelActiveImport(streamId: $streamId)
}`;

export const setTrackedDownloadImportDismissedMutation = `mutation SetTrackedDownloadImportDismissed($input: TrackedDownloadImportTrackingInput!) {
  setTrackedDownloadImportDismissed(input: $input)
}`;

export const ignoreTrackedDownloadMutation = `mutation IgnoreTrackedDownload($input: IgnoreTrackedDownloadInput!) {
  ignoreTrackedDownload(input: $input) {
    kind
    downloadClientItemId
    clientId
    clientType
    removed
    queueItem {
      id
      titleId
      titleName
      clientId
      clientType
      downloadClientItemId
      state
      trackedState
      trackedStatus
    }
  }
}`;

export const markTrackedDownloadFailedMutation = `mutation MarkTrackedDownloadFailed($input: MarkTrackedDownloadFailedInput!) {
  markTrackedDownloadFailed(input: $input) {
    kind
    downloadClientItemId
    clientId
    clientType
    removed
    queueItem {
      id
      titleId
      titleName
      clientId
      clientType
      downloadClientItemId
      state
      trackedState
      trackedStatus
    }
  }
}`;

export const retryTrackedDownloadImportMutation = `mutation RetryTrackedDownloadImport($input: RetryTrackedDownloadImportInput!) {
  retryTrackedDownloadImport(input: $input) {
    kind
    downloadClientItemId
    clientId
    clientType
  }
}`;

export const assignTrackedDownloadTitleMutation = `mutation AssignTrackedDownloadTitle($input: AssignTrackedDownloadTitleInput!) {
  assignTrackedDownloadTitle(input: $input) {
    kind
    downloadClientItemId
    clientId
    clientType
    removed
    queueItem {
      id
      titleId
      titleName
      facet
      clientId
      clientType
      downloadClientItemId
      state
      trackedState
      trackedStatus
    }
  }
}`;

/**
 * Why a subtitle search returned what it did. The server owns provider
 * readiness; the modal only renders the answer.
 */
export type SubtitleSearchStatus =
  "READY" | "NO_PROVIDERS" | "PROVIDER_UNAVAILABLE" | "DISABLED";

export type SubtitleSearchPayload = {
  status: SubtitleSearchStatus;
  language: string;
  availableLanguages: string[];
  results: SubtitleSearchResult[];
};

export type SubtitleSearchResult = {
  provider: string;
  providerFileId: string;
  language: string;
  releaseInfo: string | null;
  score: number;
  scorePercent: number;
  hearingImpaired: boolean;
  forced: boolean;
  aiTranslated: boolean;
  machineTranslated: boolean;
  uploader: string | null;
  downloadCount: number | null;
  hashMatched: boolean;
  providerConfigId: string | null;
};

export const setIndexerDownloadClientMappingMutation = `mutation SetIndexerDownloadClientMapping($input: SetIndexerDownloadClientMappingInput!) {
  setIndexerDownloadClientMapping(input: $input) {
    downloadClientId
  }
}`;

export const setIndexerSeedingProfileMutation = `mutation SetIndexerSeedingProfile($input: SetIndexerSeedingProfileInput!) {
  setIndexerSeedingProfile(input: $input) {
    id
    seedingProfileId
  }
}`;

export const createSeedingProfileMutation = `mutation CreateSeedingProfile($input: CreateSeedingProfileInput!) {
  createSeedingProfile(input: $input) {${SEEDING_PROFILE_FIELDS}
  }
}`;

export const updateSeedingProfileMutation = `mutation UpdateSeedingProfile($input: UpdateSeedingProfileInput!) {
  updateSeedingProfile(input: $input) {${SEEDING_PROFILE_FIELDS}
  }
}`;

export const deleteSeedingProfileMutation = `mutation DeleteSeedingProfile($id: ID!) {
  deleteSeedingProfile(id: $id) {
    id
  }
}`;

export const setDefaultSeedingProfileMutation = `mutation SetDefaultSeedingProfile($input: SetDefaultSeedingProfileInput!) {
  setDefaultSeedingProfile(input: $input) {
    seedingProfileId
    minimumSeedersFloor
  }
}`;

export const setMinimumSeedersFloorMutation = `mutation SetMinimumSeedersFloor($input: SetMinimumSeedersFloorInput!) {
  setMinimumSeedersFloor(input: $input) {
    seedingProfileId
    minimumSeedersFloor
  }
}`;

export const startLocationOperationMutation = `mutation StartLocationOperation($input: StartLocationOperationInput!) {
  startLocationOperation(input: $input) {
    planFingerprint
    operation {${LOCATION_OPERATION_FIELDS}
    }
  }
}`;

export const cancelLocationOperationMutation = `mutation CancelLocationOperation($id: ID!) {
  cancelLocationOperation(id: $id) {
    id
    cancelRequested
  }
}`;

export const abandonLocationOperationMutation = `mutation AbandonLocationOperation($id: ID!) {
  abandonLocationOperation(id: $id) {
    id
    abandoned
    detail
  }
}`;

export const resumeLocationOperationMutation = `mutation ResumeLocationOperation($id: ID!) {
  resumeLocationOperation(id: $id) {
    id
    resumed
    detail
  }
}`;

const LIST_SUBSCRIPTION_MUTATION_FIELDS = `
    id
    name
    enabled
    mode
    onLeave
    sync {
      state
      lastAt
      nextAt
      errorMessage
    }`;

export const subscribeListMutation = `mutation SubscribeList($input: SubscribeListInput!) {
  subscribeList(input: $input) {${LIST_SUBSCRIPTION_MUTATION_FIELDS}
  }
}`;

export const updateListSubscriptionMutation = `mutation UpdateListSubscription($id: ID!, $input: UpdateListSubscriptionInput!) {
  updateListSubscription(id: $id, input: $input) {${LIST_SUBSCRIPTION_MUTATION_FIELDS}
  }
}`;

export const setListSubscriptionEnabledMutation = `mutation SetListSubscriptionEnabled($id: ID!, $enabled: Boolean!) {
  setListSubscriptionEnabled(id: $id, enabled: $enabled) {${LIST_SUBSCRIPTION_MUTATION_FIELDS}
  }
}`;

export const syncListSubscriptionMutation = `mutation SyncListSubscription($id: ID!) {
  syncListSubscription(id: $id) {
    subscriptionIds
  }
}`;

export const syncAllListsMutation = `mutation SyncAllLists($scope: ListScope) {
  syncAllLists(scope: $scope) {
    subscriptionIds
  }
}`;

export const unsubscribeListMutation = `mutation UnsubscribeList($id: ID!) {
  unsubscribeList(id: $id)
}`;

export const addListExclusionMutation = `mutation AddListExclusion($input: AddListExclusionInput!) {
  addListExclusion(input: $input) {
    id
    displayTitle
    scope
  }
}`;

export const removeListExclusionMutation = `mutation RemoveListExclusion($id: ID!) {
  removeListExclusion(id: $id)
}`;

export const updateListProviderSettingsMutation = `mutation UpdateListProviderSettings($provider: String!, $changes: [ListProviderSettingChangeInput!]!) {
  updateListProviderSettings(provider: $provider, changes: $changes) {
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
    }
  }
}`;

export const setMemberListPolicyMutation = `mutation SetMemberListPolicy($userId: ID!, $policy: ListPolicy!) {
  setMemberListPolicy(userId: $userId, policy: $policy) {
    user {
      id
      username
    }
    policy
    listRequestsLast30d
  }
}`;

export const createFolderMutation = `mutation CreateFolder($parentPath: String!, $name: String!) {
  createFolder(parentPath: $parentPath, name: $name) {
    name
    path
    isDirectory
  }
}`;

export const setOverlayLibraryMutation = `mutation SetOverlayLibrary($input: SetOverlayLibraryInput!) {
  setOverlayLibrary(input: $input)
}`;

export const updateOverlaySettingsMutation = `mutation UpdateOverlaySettings($input: UpdateOverlaySettingsInput!) {
  updateOverlaySettings(input: $input) { reconcileIntervalSeconds }
}`;

export const setPosterPushConnectionMutation = `mutation SetPosterPushConnection($connectionId: ID!, $enabled: Boolean!) {
  setPosterPushConnection(connectionId: $connectionId, enabled: $enabled)
}`;

export const saveOverlayTemplateMutation = `mutation SaveOverlayTemplate($input: SaveOverlayTemplateInput!) {
  saveOverlayTemplate(input: $input) { id name shape contentHash isDefault }
}`;

export const deleteOverlayTemplateMutation = `mutation DeleteOverlayTemplate($id: ID!) {
  deleteOverlayTemplate(id: $id)
}`;

export const setPlexCollectionListMutation = `mutation SetPlexCollectionList($subscriptionId: ID!, $enabled: Boolean!) {
  setPlexCollectionList(subscriptionId: $subscriptionId, enabled: $enabled)
}`;

export const movePlexCollectionListMutation = `mutation MovePlexCollectionList($subscriptionId: ID!, $up: Boolean!) {
  movePlexCollectionList(subscriptionId: $subscriptionId, up: $up)
}`;

export const movePlexCollectionProviderMutation = `mutation MovePlexCollectionProvider($provider: String!, $up: Boolean!) {
  movePlexCollectionProvider(provider: $provider, up: $up)
}`;

export const setPlexCollectionPosterMutation = `mutation SetPlexCollectionPoster($input: PlexCollectionPosterInput!) {
  setPlexCollectionPoster(input: $input)
}`;

export const uploadPlexCollectionLogoMutation = `mutation UploadPlexCollectionLogo($subscriptionId: ID!, $imageBase64: String!) {
  uploadPlexCollectionLogo(subscriptionId: $subscriptionId, imageBase64: $imageBase64)
}`;

export const syncPlexCollectionsMutation = `mutation SyncPlexCollections {
  syncPlexCollections
}`;

export const rebuildOverlaysMutation = `mutation RebuildOverlays {
  rebuildOverlays
}`;

export const revertAllOverlaysMutation = `mutation RevertAllOverlays {
  revertAllOverlays
}`;

export const setLibraryFullHashBackfillMutation = `mutation SetLibraryFullHashBackfill($input: SetLibraryFullHashBackfillInput!) {
  setLibraryFullHashBackfill(input: $input) {
    id
    fullHashBackfillEnabled
  }
}`;

const SAVED_FILTER_FIELDS = `
    id
    scope
    name
    conditions
    view
    defaultFor`;

export const createMySavedFilterMutation = `mutation CreateMySavedFilter($input: CreateSavedFilterInput!) {
  createMySavedFilter(input: $input) {${SAVED_FILTER_FIELDS}
  }
}`;

export const updateMySavedFilterMutation = `mutation UpdateMySavedFilter($input: UpdateSavedFilterInput!) {
  updateMySavedFilter(input: $input) {${SAVED_FILTER_FIELDS}
  }
}`;

export const deleteMySavedFilterMutation = `mutation DeleteMySavedFilter($id: ID!) {
  deleteMySavedFilter(id: $id)
}`;

export const setMyDefaultSavedFilterMutation = `mutation SetMyDefaultSavedFilter($input: SetDefaultSavedFilterInput!) {
  setMyDefaultSavedFilter(input: $input) {${SAVED_FILTER_FIELDS}
  }
}`;

const TOAST_HISTORY_FIELDS = `
    unseenCount`;

export const recordToastMutation = `mutation RecordToast($input: RecordToastInput!) {
  recordToast(input: $input) {${TOAST_HISTORY_FIELDS}
  }
}`;

export const markToastsSeenMutation = `mutation MarkToastsSeen($keys: [String!]!) {
  markToastsSeen(keys: $keys) {${TOAST_HISTORY_FIELDS}
  }
}`;

export const removeToastMutation = `mutation RemoveToast($key: String!) {
  removeToast(key: $key) {${TOAST_HISTORY_FIELDS}
  }
}`;

export const clearToastHistoryMutation = `mutation ClearToastHistory {
  clearToastHistory {${TOAST_HISTORY_FIELDS}
  }
}`;

export const setTitleArtworkMutation = `mutation SetTitleArtwork($input: SetTitleArtworkInput!) {
  setTitleArtwork(input: $input) {
    id
  }
}`;

export const clearTitleArtworkChoiceMutation = `mutation ClearTitleArtworkChoice($input: ClearTitleArtworkChoiceInput!) {
  clearTitleArtworkChoice(input: $input) {
    id
  }
}`;

export const setTitleSubtitleLanguageProfileMutation = `mutation SetTitleSubtitleLanguageProfile($titleId: ID!, $profileId: ID) {
  setTitleSubtitleLanguageProfile(titleId: $titleId, profileId: $profileId) {
    assignedProfileId
    effectiveProfileId
    effectiveProfileName
  }
}`;

/** Queue a subtitle search for files of the Wanted subtitles list. */
export const startSubtitleGenerationMutation = `mutation StartSubtitleGeneration($input: StartSubtitleGenerationInput!) {
  startSubtitleGeneration(input: $input) {
    id
  }
}`;

export const startSubtitleMissingSearchMutation = `mutation StartSubtitleMissingSearch($input: SubtitleMissingSearchInput!) {
  startSubtitleMissingSearch(input: $input) {
${JOB_RUN_FIELDS}
  }
}`;

export const saveOidcProviderMutation = `mutation SaveOidcProvider($input: SaveOidcProviderInput!) {
  saveOidcProvider(input: $input) {${OIDC_PROVIDER_FIELDS}
  }
}`;

export const testOidcProviderMutation = `mutation TestOidcProvider($input: SaveOidcProviderInput!) {
  testOidcProvider(input: $input) {
    ok
    failedStep
    reason
    message
  }
}`;

export const addOidcGroupMappingMutation = `mutation AddOidcGroupMapping($input: OidcGroupMappingInput!) {
  addOidcGroupMapping(input: $input) {${OIDC_PROVIDER_FIELDS}
  }
}`;

export const removeOidcGroupMappingMutation = `mutation RemoveOidcGroupMapping($input: OidcGroupMappingInput!) {
  removeOidcGroupMapping(input: $input) {${OIDC_PROVIDER_FIELDS}
  }
}`;

export const deleteOidcProviderMutation = `mutation DeleteOidcProvider {
  deleteOidcProvider
}`;

export const createOidcClaimLinkMutation = `mutation CreateOidcClaimLink($userId: ID!) {
  createOidcClaimLink(userId: $userId) {
    url
    expiresAt
  }
}`;

export const completeOidcSignInMutation = `mutation CompleteOidcSignIn($input: CompleteOidcSignInInput!) {
  completeOidcSignIn(input: $input) {
${LOGIN_PAYLOAD_FIELDS}
  }
}`;

export const startOidcLinkMutation = `mutation StartOidcLink {
  startOidcLink
}`;

export const completeOidcLinkMutation = `mutation CompleteOidcLink($code: String!) {
  completeOidcLink(code: $code)
}`;

export const startOidcClaimMutation = `mutation StartOidcClaim($token: String!) {
  startOidcClaim(token: $token)
}`;

export const startOidcStepUpMutation = `mutation StartOidcStepUp($returnTo: String) {
  startOidcStepUp(returnTo: $returnTo)
}`;

export const dismissMyDiscoveryItemsMutation = `mutation DismissMyDiscoveryItems($input: DismissMyDiscoveryItemsInput!) {
  dismissMyDiscoveryItems(input: $input) {
    dismissedTargetKeys
  }
}`;

export const restoreMyDiscoveryItemsMutation = `mutation RestoreMyDiscoveryItems($targetKeys: [String!]!) {
  restoreMyDiscoveryItems(targetKeys: $targetKeys) {
    restoredCount
  }
}`;

export const restoreAllMyDiscoveryItemsMutation = `mutation RestoreAllMyDiscoveryItems {
  restoreAllMyDiscoveryItems {
    restoredCount
  }
}`;

export const showDevicePairingMutation = `mutation ShowDevicePairing {
  showDevicePairing {
    state
    code
    expiresInSeconds
    resumesInSeconds
    addresses
  }
}`;

export const closeDevicePairingMutation = `mutation CloseDevicePairing {
  closeDevicePairing
}`;

export const pairDeviceMutation = `mutation PairDevice($input: PairDeviceInput!) {
  pairDevice(input: $input) {
${LOGIN_PAYLOAD_FIELDS}
  }
}`;

export const removePairedDeviceMutation = `mutation RemovePairedDevice($id: ID!) {
  removePairedDevice(id: $id) {
    id
    removed
  }
}`;

/** Adds a found title from the TV; it reads only where to go next. */
export const tvAddTitleMutation = `mutation TvAddTitle($input: AddTitleInput!) {
  addTitle(input: $input) {
    title {
      id
      name
      facet
    }
    reusedExistingTitle
  }
}`;

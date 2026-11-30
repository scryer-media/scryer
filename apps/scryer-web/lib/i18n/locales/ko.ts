import type { LocaleDictionary } from "../types";

const ko: LocaleDictionary = {
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "이 Prowlarr 버전은 지원되지 않습니다. Prowlarr를 2.0 이상으로 업그레이드하세요.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "이 원하는 항목을 찾을 수 없습니다. 페이지를 새로 고치세요.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "최소 가용성은 announced, in_cinemas, released 중 하나여야 합니다.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG가 이 영화의 메타데이터를 반환하지 않았습니다.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "이 릴리스는 더 이상 검색 결과에 없습니다. 다시 검색하세요.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE": "SMG ID는 양수여야 합니다.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "TVDB ID는 숫자여야 합니다.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "설정 재정의를 삭제하려면 설정 범위와 키가 필요합니다.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "이 설정 키는 둘 이상의 범주에 있습니다.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "설정을 읽으려면 설정 범위와 키가 필요합니다.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "설정을 업데이트하려면 설정 범위와 키가 필요합니다.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "저장된 원격 경로 매핑이 올바르지 않습니다.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "이 플러그인은 진행 중인 설치가 없습니다.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "WebAuthn 인증 요청을 찾을 수 없습니다.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "WebAuthn 자격 증명을 찾을 수 없습니다.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Sonarr 또는 Radarr 가져오기 확인 결과를 더 이상 사용할 수 없습니다. 확인을 다시 시작하세요.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "수동 가져오기 매핑은 에피소드나 연결된 영화 중 하나만 대상으로 할 수 있습니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "수동 가져오기 매핑은 에피소드나 연결된 영화를 대상으로 해야 합니다.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "이 다운로드의 NZBGet 정리 정보를 더 이상 사용할 수 없습니다.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Prowlarr 가져오기 확인 결과를 더 이상 사용할 수 없습니다. 확인을 다시 시작하세요.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "인덱서 설정은 JSON 객체여야 합니다.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "인덱서 플러그인이 연결 URL 필드를 둘 이상 선언합니다.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "관리되는 각 하위 인덱서 항목에는 하위 키가 필요합니다.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "프록시 기본 URL이 올바르지 않습니다. 지원되는 스킴, 호스트, 포트를 포함한 전체 URL을 입력하세요.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "socks5h:// 및 socks4a:// 스킴은 프록시에서 이름을 확인합니다. 로컬에서 확인하려면 socks5:// 또는 socks4://를 사용하세요.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "이 미디어 유형에는 기본 라이브러리가 없습니다.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "이 미디어 유형에서는 이름 변경이 꺼져 있습니다.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "이름 변경 미리 보기 이후 파일이 변경되었습니다. 미리 보기를 다시 실행하세요.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "요청을 처리하는 동안 이 목록의 계정이 변경되었습니다. 페이지를 새로 고친 후 다시 시도하세요.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "복구 대상의 상위 폴더가 하나도 존재하지 않습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "없어진 원본의 전체 내용 해시와 일치하는 대상 파일이 없습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "복구 계획에 대상이 없습니다.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "이 복구의 라이브러리 루트가 더 이상 설정되어 있지 않습니다.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "원본과 대상이 모두 없습니다.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "이 루트 폴더는 라이브러리에 설정된 루트가 아닙니다.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG가 이 영화의 메타데이터를 반환하지 않았습니다.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "타이틀 이미지가 허용된 최대 크기보다 큽니다.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "이 채널 유형을 지원하는 알림 플러그인이 설치되어 있지 않습니다.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "OAuth 클라이언트를 찾을 수 없습니다.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "code_challenge는 올바른 S256 base64url 값이어야 합니다.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "code_challenge_method는 S256이어야 합니다.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "code_verifier는 RFC 7636 비예약 문자 43~128자여야 합니다.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "redirect_uri에는 프래그먼트를 포함할 수 없습니다.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "이 redirect_uri는 이 OAuth 클라이언트에 허용되지 않습니다.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "플러그인 카탈로그 리디렉션의 catalog_version은 0보다 커야 합니다.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "다운로드 클라이언트 설정이 올바르지 않습니다.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "이 플러그인은 플러그인 카탈로그에 없습니다.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "이 플러그인은 더 이상 설치되어 있지 않습니다.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "공식 NZBgeek 플러그인은 기본 제공 인덱서에서 전환하는 데 사용할 수 없습니다.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND":
    "이 플러그인은 설치되어 있지 않습니다.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "자막 제공자 설정은 JSON 객체여야 합니다.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "원래 규칙을 끄려면 복사할 원본 규칙이 필요합니다.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "이 미디어 파일을 타이틀에서 찾을 수 없습니다.",
  "error.reason.STANDBY_NOT_FOUND":
    "이 저장된 후보는 더 이상 존재하지 않습니다.",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "이 저장된 후보는 더 이상 사용할 수 없습니다. 목록을 새로 고친 뒤 다시 시도하세요.",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "저장된 릴리스를 대기열에 추가하지 못했습니다. 다시 시도할 수 있습니다.",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "이 릴리스는 타이틀의 차단 목록에 있습니다. 대기열에 추가하려면 차단 목록에서 제거하세요.",
  "error.reason.STANDBY_ALREADY_ACTIVE":
    "이 릴리스는 이미 다운로드 대기열에 있습니다.",
  "error.reason.STANDBY_TITLE_BUSY":
    "이 타이틀에 대해 다른 검색 또는 대기열 작업이 실행 중입니다. 완료된 뒤 다시 시도하세요.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "TOTP 인증 요청이 만료되었거나 존재하지 않습니다. 다시 로그인하세요.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "자신의 비밀번호는 사용자 관리가 아니라 프로필에서 변경하세요.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "이 다운로드 클라이언트는 더 이상 존재하지 않는 프록시를 사용합니다. 다른 프록시를 선택하세요.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG가 이 영화의 메타데이터를 반환하지 않았습니다.",
  "wanted.standby": "대기 · {{count}}",
  "wanted.standbyTooltip":
    "현재 가져오기가 실패하면 저장된 후보 {{count}}개를 순서대로 시도합니다.",
  "wanted.standbyScopeNote":
    "이 범위에 속한 행을 셉니다. 시즌 팩은 시즌의 기준 에피소드에서 셉니다.",
  "wanted.loadingStandby": "저장된 후보 불러오는 중…",
  "wanted.standbyCandidates": "대기 후보 · {{count}}",
  "wanted.downloadStandby": "다운로드",
  "wanted.downloadStandbyLabel": "{{name}} 다운로드",
  "wanted.standbyConflictTitle": "이미 진행 중인 다운로드가 있습니다",
  "wanted.standbyConflictDescription":
    "이 다운로드들과 함께 {{name}}을(를) 대기열에 추가하거나, 취소하고 대신 대기열에 추가합니다.",
  "wanted.standbyQueue": "대기열에 추가",
  "wanted.standbyQueuedRefreshFailed":
    "릴리스가 대기열에 추가되었지만 목록을 새로 고치지 못했습니다. 현재 상태를 보려면 페이지를 새로 고치세요.",
  "wanted.standbyCancelAndQueue": "취소하고 대기열에 추가",
  "wanted.standbyQueuedCancelFailed":
    "릴리스가 대기열에 추가되었지만 충돌하는 다운로드 {{count}}개를 취소하지 못해 아직 실행 중입니다.",
  "wanted.standbyRank": "순위 {{rank}}",
  "wanted.standbyIndexer": "인덱서",
  "wanted.standbySize": "크기",
  "wanted.standbySeeders": "시더",
  "wanted.standbyScore": "점수",
  "wanted.standbyAge": "경과 시간",
  "wanted.seasonPack": "시즌 팩",
  "wanted.noStandbyCandidates": "대기 후보 없음",
  "settings.oauthJellyfinCallbackCopied": "Jellyfin 콜백 URL을 복사했습니다.",
  "settings.oauthClientIdCopied": "OAuth 클라이언트 ID를 복사했습니다.",
  "status.copyFailedSelected":
    "복사하지 못했습니다. 텍스트가 선택되어 있으니 Ctrl+C 또는 ⌘C를 누르세요.",
  "status.copyFailed":
    "복사하지 못했습니다. 브라우저가 클립보드 접근을 거부했습니다.",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "미디어를 검증할 수 없어 기존 라이브러리 파일을 대체할 수 없습니다.",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "이 재생 목록 또는 동반 파일은 다른 파일에 의존할 수 있으므로 검토가 필요합니다.",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "미디어를 읽을 수 없습니다. 원본에 대한 접근 권한을 확인하고 다시 시도하세요.",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "미디어 구조가 잘못되었습니다. 가져오기 전에 원본 파일을 확인하세요.",
  "error.reason.MEDIA_PROBE_ENCRYPTED":
    "미디어가 암호화되어 검증할 수 없습니다.",

  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "시스템 시계가 5분 이상 차이 나서 Scryer가 메타데이터 게이트웨이에 연결할 수 없습니다. 시스템 시계를 동기화한 후 Scryer를 다시 시작하세요.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd에는 API 키 또는 사용자 이름과 비밀번호가 필요합니다.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "인덱서 기본 URL이 올바르지 않습니다.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "인덱서 기능을 새로 고치려면 기본 URL이 필요합니다.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "인덱서 설정이 올바르지 않습니다.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "NZBGet 작업 ID가 올바르지 않습니다.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "NZBGet 대기열 ID가 올바르지 않습니다.",
  "httpRelease.refusal.detailsUnavailable":
    "이 릴리스의 세부 정보를 더 이상 사용할 수 없습니다. 다시 검색해서 가져오세요.",
  "httpRelease.refusal.live":
    "이 릴리스는 라이브 스트림이므로 다운로드할 수 없습니다.",
  "httpRelease.refusal.upcoming": "이 릴리스는 아직 공개되지 않았습니다.",
  "httpRelease.refusal.removed": "이 릴리스는 제공자가 삭제했습니다.",
  "httpRelease.refusal.unsupportedTransport":
    "이 릴리스는 HTTP 다운로더가 가져올 수 있는 형식으로 제공되지 않습니다.",
  "httpRelease.refusal.separateTracks":
    "이 릴리스는 오디오와 비디오 트랙이 분리된 형태로만 제공되어 합칠 수 없습니다.",
  "httpRelease.refusal.noMediaResource":
    "이 릴리스에는 다운로드할 미디어 파일이 없습니다.",
  "httpRelease.refusal.noSubtitleResource":
    "이 릴리스에는 원하는 언어의 자막이 제공되지 않습니다.",
  "titleDelete.refusal.selection": "중복 없이 제목을 선택하세요.",
  "titleDelete.refusal.busy": "삭제가 이미 진행 중입니다.",
  "titleDelete.refusal.preview": "삭제 미리보기를 새로 고치고 확인하세요.",
  "titleDelete.refusal.confirmation": "삭제를 확인하려면 DELETE를 입력하세요.",
  "titleDelete.refusal.boundary":
    "제목 폴더는 라이브러리 루트 내부에 있어야 하며 루트 자체일 수 없습니다.",
  "titleDelete.refusal.ownership":
    "폴더의 소유 관계를 확인하지 못했습니다. 파일은 보존되었습니다.",
  "titleDelete.refusal.layout":
    "폴더 또는 내용을 하나의 제목으로 안전하게 삭제할 수 없습니다.",
  "titleDelete.refusal.unavailable":
    "라이브러리 루트에 접근할 수 없습니다. 접근을 복원하고 다시 미리보세요.",
  "titleDelete.refusal.outsideRoots":
    "파일 경로가 구성된 모든 라이브러리 루트 밖에 있습니다. 라이브러리 루트나 타이틀 폴더를 수정하고 다시 미리보세요.",
  "queue.attention.downloadPasswordRetry":
    "다운로드 비밀번호 재시도가 조정을 기다리고 있습니다. 클라이언트에 작업이 더 이상 없으면 이 다운로드를 제거하세요.",
  "titleDelete.refusal.recycle":
    "제목은 삭제되었지만 일부 휴지통 항목을 영구 삭제하지 못했습니다.",
  "titleDelete.refusal.retry":
    "카탈로그 정리에 실패했습니다. 새 미리보기를 받은 후 다시 시도하세요.",
  "settings.downloadClientHttpDownloadDir": "다운로드 폴더",
  "settings.downloadClientHttpDownloadDirHelp":
    "완료된 파일과 부분 파일이 기록되는 위치입니다(Scryer 기준 경로). 이 다운로더의 대기열은 그 안의 .scryer-http 폴더에 저장됩니다.",
  "settings.downloadClientHttpMaxConcurrentDownloads": "동시 다운로드",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "동시에 다운로드할 릴리스 수(1~8).",
  "settings.downloadClientHttpMaxConnectionsPerHost": "호스트당 연결 수",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "같은 서버에서 동시에 받을 수 있는 다운로드 수(1~8).",
  "settings.downloadClientHttpBandwidthLimit": "대역폭 제한(KiB/s)",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "이 컴퓨터로의 다운로드를 제한하며, 이 클라이언트의 모든 다운로드가 함께 사용합니다. 비워 두거나 0이면 제한이 없습니다.",
  "settings.downloadClientTorboxApiKey": "API 토큰",
  "settings.downloadClientTorboxApiKeyHelp": "TorBox 계정의 API 토큰입니다.",
  "settings.downloadClientTorboxCachedOnly": "캐시된 항목만",
  "settings.downloadClientTorboxCachedOnlyHelp":
    "TorBox에 아직 캐시되지 않은 다운로드를 거부합니다.",
  "httpRelease.refusal.filePathInvalid":
    "이 다운로드의 파일 경로를 다운로드 폴더 안에 저장할 수 없습니다.",
  "httpRelease.refusal.tooManyFiles":
    "이 다운로드의 파일 수가 한 다운로드에 담을 수 있는 수를 넘습니다.",
  "httpRelease.refusal.linkKeyInvalid":
    "이 다운로드의 파일에 사용할 수 있는 링크 참조가 없습니다.",
  "httpRelease.refusal.linkSourceUnavailable":
    "이 다운로드의 파일에 이 다운로더가 얻을 수 없는 링크가 필요합니다.",
  "httpRelease.refusal.linkRefused":
    "서버가 파일의 다운로드 링크를 계속 거부했습니다.",
  "httpRelease.refusal.linkUnavailable":
    "파일의 다운로드 링크를 사용할 수 있게 되지 않았습니다.",
  "error.reason.TORBOX_TOKEN_REJECTED": "TorBox가 API 토큰을 거부했습니다.",
  "error.reason.TORBOX_PLAN_RESTRICTED":
    "TorBox 요금제에 이 기능이 포함되어 있지 않습니다.",
  "error.reason.TORBOX_ACTIVE_LIMIT":
    "TorBox 계정이 활성 다운로드 한도에 도달했습니다.",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "TorBox 계정이 대기 기간 중이라 아직 새 다운로드를 받지 않습니다.",
  "error.reason.TORBOX_MONTHLY_LIMIT":
    "TorBox 계정이 월간 다운로드 한도에 도달했습니다.",
  "error.reason.TORBOX_HOURLY_LIMIT":
    "TorBox 새 다운로드의 시간당 한도에 도달했습니다.",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "이 다운로드는 TorBox 요금제가 허용하는 크기보다 큽니다.",
  "error.reason.TORBOX_NOT_CACHED":
    "TorBox에 이 다운로드의 캐시가 없으며, 이 클라이언트는 캐시된 다운로드만 받습니다.",
  "error.reason.TORBOX_INVALID_TORRENT": "TorBox가 토렌트를 읽지 못했습니다.",
  "error.reason.TORBOX_INVALID_NZB": "NZB를 읽을 수 없습니다.",
  "error.reason.TORBOX_DUPLICATE_ITEM":
    "이 다운로드는 이미 TorBox 계정에 있습니다.",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "TorBox에 이 항목이 없습니다.",
  "error.reason.TORBOX_LINK_OFFLINE": "TorBox 다운로드 링크가 오프라인입니다.",
  "error.reason.TORBOX_RATE_LIMITED":
    "TorBox가 요청을 받는 빈도를 제한하고 있습니다.",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox를 사용할 수 없습니다.",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox가 이 다운로드의 파일을 감염된 것으로 표시했습니다.",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox가 이 다운로드의 파일을 zip 압축 파일로만 제공합니다.",
  "error.reason.TORBOX_NO_VIDEO_FILE":
    "이 TorBox 다운로드에는 동영상 파일이 없습니다.",
  "error.reason.TORBOX_REMOTE_FAILED":
    "TorBox가 이 다운로드가 실패했다고 보고합니다.",
  "error.reason.TORBOX_ITEM_MISSING":
    "TorBox에 더 이상 이 다운로드가 없습니다.",
  "error.reason.TORBOX_STALLED": "이 다운로드가 TorBox에서 멈춰 있습니다.",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "이 TorBox 다운로드의 파일 이름을 이 시스템에 저장할 수 없습니다.",
  "error.reason.TORBOX_SOURCE_MISSING":
    "이 릴리스에는 TorBox로 보낼 마그넷 링크, 토렌트 파일 또는 NZB가 없습니다.",
  "error.reason.TORBOX_ACTION_UNSUPPORTED":
    "TorBox는 이 다운로드에 대해 이 작업을 지원하지 않습니다.",
  "error.reason.TORBOX_JOB_NOT_FOUND":
    "이 TorBox 클라이언트에는 그런 다운로드가 없습니다.",
  "error.reason.TORBOX_TOKEN_REQUIRED":
    "TorBox 클라이언트에 API 토큰이 없습니다.",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "TorBox 계정의 항목 수가 Scryer가 새 다운로드를 확인할 때 읽는 한도를 넘습니다. TorBox에서 항목을 일부 삭제하세요.",
  "settings.publicUrlTitle": "공개 URL",
  "settings.publicUrlHelp":
    "사용자와 서비스가 Scryer에 접속할 때 쓰는 주소입니다(예: https://scryer.example.com). 계정 연결과 OAuth에는 변경 사항이 즉시 적용되고, 패스키에는 Scryer를 다시 시작한 후 적용됩니다.",
  "settings.publicUrlLabel": "공개 URL",
  "settings.publicUrlEnvironmentLocked":
    "SCRYER_PUBLIC_URL로 설정되었습니다. 변경하려면 환경 변수를 수정하세요.",
  "settings.publicUrlInvalid":
    "설정된 공개 URL이 유효하지 않아 사용되지 않습니다: {{error}}",
  "settings.publicUrlError.invalid_url":
    "https://scryer.example.com 같은 절대 http 또는 https URL을 입력하세요.",
  "settings.publicUrlError.wildcard_host":
    "공개 URL에는 와일드카드가 아닌 단일 호스트를 지정해야 합니다.",
  "settings.publicUrlError.credentials":
    "공개 URL에 사용자 이름이나 비밀번호를 포함할 수 없습니다.",
  "settings.publicUrlError.query_or_fragment":
    "공개 URL에 쿼리 문자열이나 프래그먼트를 포함할 수 없습니다.",
  "settings.publicUrlError.path_not_allowed":
    "Scryer가 루트에서 제공되므로 공개 URL에 경로를 포함할 수 없습니다.",
  "settings.publicUrlError.path_mismatch":
    "공개 URL 경로는 비워 두거나 Scryer의 기본 경로와 같아야 합니다.",
  "settings.publicUrlError.environment_locked":
    "공개 URL은 SCRYER_PUBLIC_URL로 설정되어 있어 여기서 변경할 수 없습니다.",
  "settings.publicUrlError.save_and_reset":
    "공개 URL 저장과 지우기를 동시에 할 수 없습니다.",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "이 변경으로 등록된 패스키가 더 이상 작동하지 않습니다. 저장하려면 확인하세요.",
  "settings.publicUrlPasskeyRestart":
    "패스키는 Scryer를 다시 시작한 후 공개 URL 변경을 반영합니다.",
  "settings.publicUrlClear": "공개 URL 지우기",
  "settings.publicUrlSaved": "공개 URL을 저장했습니다.",
  "settings.publicUrlLoadError": "공개 URL을 불러올 수 없습니다.",
  "settings.publicUrlSaveError": "공개 URL을 저장할 수 없습니다.",
  "settings.publicUrlEffectiveValues": "적용 중인 값",
  "settings.publicUrlColumnSetting": "설정",
  "settings.publicUrlColumnValue": "값",
  "settings.publicUrlColumnSource": "출처",
  "settings.publicUrlEffective": "공개 URL",
  "settings.publicUrlBasePath": "기본 경로",
  "settings.publicUrlBindAddress": "바인드 주소",
  "settings.publicUrlTrustedProxies": "신뢰할 수 있는 프록시",
  "settings.publicUrlPasskeyRpId": "패스키 신뢰 당사자 ID",
  "settings.publicUrlPasskeyRpOrigin": "패스키 출처",
  "settings.publicUrlNotSet": "설정 안 됨",
  "settings.publicUrlSourceEnvironment": "환경 변수",
  "settings.publicUrlSourceSettings": "저장된 설정",
  "settings.publicUrlSourceDefault": "기본값",
  "settings.publicUrlSourcePublicUrl": "공개 URL",
  "settings.publicUrlPasskeyWarningTitle":
    "기존 패스키가 더 이상 작동하지 않습니다",
  "settings.publicUrlPasskeyWarningChanged":
    "{{rpId}}용 패스키가 등록되어 있습니다. 다음 재시작 후 패스키가 {{nextRpId}}(으)로 바뀌며 기존 패스키로는 더 이상 로그인할 수 없습니다.",
  "settings.publicUrlPasskeyWarningDisabled":
    "{{rpId}}용 패스키가 등록되어 있습니다. 이 공개 URL로는 패스키를 사용할 수 없으므로(https 도메인 이름 또는 localhost 필요) 다음 재시작 후 패스키가 꺼지고 기존 패스키로는 더 이상 로그인할 수 없습니다.",
  "settings.publicUrlPasskeyWarningCounts":
    "{{users}}명의 사용자가 패스키를 보유하고 있습니다. 그중 {{passkeyOnly}}명은 두 번째 인증 수단으로 인증 앱이 없어 잠기게 되며, 인증 수단이 재설정될 때까지 전혀 로그인할 수 없습니다.",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryer가 등록된 패스키 수를 확인하지 못했습니다. 일부 사용자가 잠길 수 있다고 가정하세요.",
  "settings.publicUrlPasskeyWarningRecovery":
    "접근을 복구하려면 아직 로그인할 수 있는 관리자가 {{users}}을(를) 열고 잠긴 각 사용자에 대해 {{reset}}을(를) 사용하거나, 공개 URL을 되돌리고 Scryer를 다시 시작하거나, SCRYER_RECOVERY_ADMIN_PASSWORD로 Scryer를 시작해 복구 관리자로 로그인하세요.",
  "settings.publicUrlPasskeyWarningConfirm": "그래도 저장",
  "scoring.mandatoryRejection": "필수 조건 미충족",
  "scoring.finalScoreRejection": "최종 점수 기준 미달",
  "settings.refFnBlockScore":
    "다른 점수로 상쇄할 수 있는 -10000점 감점을 반환합니다",
  "label.ready": "준비됨",
  "label.moreInfo": "추가 정보",
  "label.search": "검색",
  "label.autoSearch": "자동 검색",
  "label.interactiveSearch": "수동 검색",
  "label.interactive": "수동",
  "label.searching": "검색 중",
  "help.autoSearchTooltip":
    "이 항목에 대해 최신 릴리스를 자동으로 검색하고 대기열에 추가합니다.",
  "help.interactiveSearchTooltip":
    "이 항목을 지금 검색하고 릴리스 선택기를 열어 대기열에 추가할 항목을 선택합니다.",
  "series.searchSeason": "시즌 팩 검색",
  "help.seasonSearchTooltip":
    "이 시즌의 시즌 팩 릴리스를 인덱서에서 검색합니다.",
  "label.refresh": "새로고침",
  "label.refreshing": "새로고침 중…",
  "label.save": "저장",
  "label.saving": "저장 중…",
  "label.loading": "로딩 중…",
  "label.moveUp": "위로 이동",
  "label.moveDown": "아래로 이동",
  "label.update": "업데이트",
  "label.name": "이름",
  "label.load": "불러오기",
  "label.edit": "편집",
  "label.delete": "삭제",
  "label.actions": "동작",
  "label.create": "생성",
  "label.cancel": "취소",
  "folderBrowser.selectPath": "경로 선택",
  "folderBrowser.go": "이동",
  "folderBrowser.descriptionFileOrFolder":
    "Scryer 호스트의 경로를 탐색하여 파일 또는 폴더를 선택하세요.",
  "folderBrowser.descriptionFile":
    "Scryer 호스트의 경로를 탐색하여 파일을 선택하세요.",
  "folderBrowser.descriptionFolder":
    "Scryer 호스트의 경로를 탐색하여 폴더를 선택하세요.",
  "folderBrowser.loading": "폴더 불러오는 중",
  "folderBrowser.emptyFilesAndFolders": "파일 또는 하위 디렉터리가 없습니다",
  "folderBrowser.emptyFolders": "하위 디렉터리가 없습니다",
  "folderBrowser.error": "경로를 탐색할 수 없습니다.",
  "folderBrowser.browseRoot": "/ 탐색",
  "folderBrowser.selectFolder": "폴더 선택",
  "folderBrowser.newFolder": "새 폴더",
  "folderBrowser.newFolderName": "폴더 이름",
  "folderBrowser.create": "만들기",
  "folderBrowser.newFolderFailed": "폴더를 만들 수 없습니다.",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED": "폴더 이름을 입력하세요.",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "예약된 이름이라 폴더 이름으로 사용할 수 없습니다.",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    '폴더 이름에는 / \\ : * ? " < > | 또는 제어 문자를 사용할 수 없습니다.',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT":
    "폴더 이름은 점으로 끝날 수 없습니다.",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "폴더 이름은 점으로 시작할 수 없습니다. 폴더가 숨겨지기 때문입니다.",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG":
    "이 드라이브에서 사용하기에는 이름이 너무 깁니다.",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "이 드라이브는 해당 이름을 허용하지 않습니다. 더 단순한 이름을 사용해 보세요.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE":
    "절대 폴더 경로를 선택하세요.",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "현재 폴더가 더 이상 없거나 접근할 수 없습니다.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "현재 경로는 폴더가 아니라 파일입니다.",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "같은 이름의 파일이나 폴더가 이미 있습니다. 일부 드라이브는 대소문자를 구분하지 않습니다.",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "Scryer에 이 위치에 폴더를 만들 권한이 없습니다. Scryer를 실행하는 사용자(Docker에서는 PUID와 PGID)에 대한 폴더 권한을 확인하세요.",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "이 드라이브는 읽기 전용입니다. Scryer를 Docker에서 실행 중이라면 볼륨이 읽기 전용(:ro)으로 마운트되지 않았는지 확인하세요.",
  "error.reason.FOLDER_CREATE_DISK_FULL":
    "드라이브가 가득 찼거나 저장 공간 할당량을 모두 사용했습니다.",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "이 폴더에는 드라이브가 허용하는 최대 개수의 하위 폴더가 이미 있습니다.",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED":
    "이 위치에서는 폴더를 만들 수 없습니다.",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "드라이브 또는 네트워크 공유가 응답하지 않습니다. 연결 및 마운트 상태를 확인하세요.",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer가 폴더를 만들지 못했습니다. 자세한 내용은 서버 로그를 확인하세요.",
  "label.clear": "지우기",
  "label.add": "추가",
  "label.remove": "제거",
  "label.yes": "예",
  "label.no": "아니오",
  "label.filter": "필터",
  "label.filters": "필터",
  "label.enabled": "활성화됨",
  "label.disabled": "비활성화됨",
  "label.createEnabled": "활성화하여 만들기",
  "label.createDisabled": "비활성화하여 만들기",
  "unit.seconds": "초",
  "label.enable": "활성화",
  "label.disable": "비활성화",
  "label.version": "버전",
  "label.type": "유형",
  "label.title": "제목",
  "label.status": "상태",
  "label.testConnection": "연결 테스트",
  "external.openOn": "{{site}}에서 열기",
  "label.unknown": "알 수 없음",
  "label.deleting": "삭제 중…",
  "label.default": "기본값",
  "label.language": "언어",
  "label.unknownType": "알 수 없는 유형",
  "label.yearUnknown": "연도 미상",
  "label.noArt": "아트 없음",
  "color.magenta": "마젠타",
  "nav.dashboard": "대시보드",
  "nav.movies": "영화",
  "nav.series": "시리즈",
  "nav.anime": "애니메이션",
  "nav.activity": "활동",
  "nav.calendar": "캘린더",
  "nav.settings": "설정",
  "nav.library": "라이브러리",
  "nav.import": "가져오기",
  "nav.requests": "요청",
  "nav.logs": "로그",
  "nav.serviceLogs": "서비스 로그",
  "nav.auditLogs": "감사 로그",
  "nav.users": "사용자",
  "nav.securityAccess": "보안 및 접근",
  "nav.mobileTitle": "Scryer 내비게이션",
  "nav.mobileDescription": "기본 Scryer 내비게이션",
  "nav.mobileTrigger": "내비게이션 열기",
  "nav.group.overview": "개요",
  "nav.group.catalogs": "카탈로그",
  "nav.group.requests": "요청",
  "nav.group.automation": "자동화",
  "nav.group.integrations": "연동",
  "nav.group.system": "시스템",
  "nav.group.more": "더 보기",

  "dashboard.commandDescription": "운영 개요",
  "dashboard.greetingMorning": "좋은 아침입니다, {{name}}님",
  "dashboard.greetingAfternoon": "안녕하세요, {{name}}님",
  "dashboard.greetingEvening": "좋은 저녁입니다, {{name}}님",
  "dashboard.attentionCount": "{{count}}개 항목에 조치가 필요합니다",
  "dashboard.attentionCountOne": "1개 항목에 조치가 필요합니다",
  "dashboard.allClear": "모든 것이 정상입니다.",
  "dashboard.sourceRequests": "요청",
  "dashboard.sourceImports": "가져오기",
  "dashboard.sourcePlugins": "플러그인",
  "dashboard.sourceIndexers": "인덱서",
  "dashboard.pluginUpdateCount": "플러그인 업데이트 {{count}}개",
  "dashboard.pluginUpdateCountOne": "플러그인 업데이트 1개",
  "dashboard.pluginBreaking": "호환 불가",
  "dashboard.pluginUpdateAll": "모두 업데이트",
  "dashboard.pluginManage": "관리",
  "dashboard.statLibrary": "라이브러리",
  "dashboard.statWindow": "24시간",
  "dashboard.metricMovies": "영화",
  "dashboard.metricSeries": "시리즈",
  "dashboard.metricAnime": "애니메이션",
  "dashboard.metricQueued": "대기 중",
  "dashboard.metricUpgrades": "업그레이드",
  "dashboard.metricImported": "가져옴",
  "dashboard.metricFailed": "실패",
  "dashboard.deltaHint": "이전 24시간 대비 변화",
  "dashboard.manualImports": "수동 가져오기",
  "dashboard.recentlyImported": "최근 가져온 항목",
  "dashboard.storage": "저장소",
  "dashboard.activeQueue": "활성 대기열",
  "dashboard.viewAll": "전체",
  "dashboard.approveRequest": "{{name}} 승인",
  "dashboard.dismissRequest": "{{name}} 거부",
  "dashboard.upgradeBadge": "업그레이드",
  "dashboard.emptyRequests": "대기 중인 요청이 없습니다.",
  "dashboard.emptyImports": "조치가 필요한 가져오기가 없습니다.",
  "dashboard.emptyImported": "아직 가져온 항목이 없습니다.",
  "dashboard.emptyIndexers": "구성된 인덱서가 없습니다.",
  "dashboard.emptyClients": "구성된 다운로드 클라이언트가 없습니다.",
  "dashboard.emptyStorage": "구성된 루트 폴더가 없습니다.",
  "dashboard.emptyQueue": "진행 중인 다운로드가 없습니다.",
  "dashboard.columnIndexer": "인덱서",
  "dashboard.columnSearch": "검색",
  "dashboard.columnGrab": "가져옴",
  "dashboard.columnFail": "실패",
  "dashboard.columnQuota": "할당량",
  "dashboard.columnStatus": "상태",
  "dashboard.columnClient": "클라이언트",
  "dashboard.columnActive": "활성",
  "dashboard.columnQueue": "대기열",
  "dashboard.healthCount": "{{healthy}}/{{total}} 정상",
  "dashboard.erroringCount": "{{count}}개 오류",
  "dashboard.erroringCountOne": "1개 오류",
  "dashboard.downCount": "{{count}}개 중단",
  "dashboard.downCountOne": "1개 중단",
  "dashboard.unmetered": "무제한",
  "dashboard.statusOk": "정상",
  "dashboard.statusError": "오류",
  "dashboard.rootCount": "루트 {{count}}개",
  "dashboard.rootCountOne": "루트 1개",
  "dashboard.storageFree": "{{size}} 사용 가능",
  "dashboard.storageUnavailable": "사용량을 확인할 수 없음",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.tagLow": "부족",
  "dashboard.tagCrit": "위험",
  "dashboard.queueCount": "{{count}}개 활성",
  "dashboard.queueCountOne": "1개 활성",
  "settings.profile": "프로필",
  "settings.general": "일반",
  "settings.securityLoginSettings": "Login settings",
  "settings.securitySkipLocalIps": "Skip for local IPs",
  "settings.securitySkipLocalIpsHelp":
    "When enabled, callers from 10.0.0.0/8, 172.16.0.0/12, or 192.168.0.0/16 can access Scryer without signing in.",
  "settings.securitySavedPreference": "Saved preference",
  "settings.securityEffectiveMode": "Effective runtime mode",
  "settings.securityOverrideTitle": "Deployment override active",
  "settings.securityOverrideDescription":
    "Environment configuration is currently overriding the saved preference. Change the deployment config and restart Scryer for a different runtime mode.",
  "settings.securityOverrideReason": "Override source: {{override}}",
  "settings.securityModeEnabled": "Form login enabled",
  "settings.securityModeDisabled": "Open admin mode",
  "settings.securityConfirmTitle": "Enable form login?",
  "settings.securityConfirmDescription":
    "Enter your password before Scryer starts requiring login.",
  "settings.securityConfirmPassword": "Password",
  "settings.securityConfirmAction": "Enable",
  "settings.securityAdminPasswordRequiredTitle": "Set the admin password first",
  "settings.securityAdminPasswordRequiredDescription":
    "Form login requires the admin account to have a password. Open your profile to set the initial password, then return here to enable form login.",
  "settings.securityAdminPasswordRequiredAction": "Open Profile",
  "settings.securityDisableConfirmTitle": "Disable form login?",
  "settings.securityDisableConfirmDescription":
    "Scryer will return to open admin mode after reload.",
  "settings.securityDisableConfirmAction": "Disable",
  "settings.securityCredentialsInvalid": "Invalid password.",
  "settings.securityCredentialsInsufficient":
    "That account cannot manage settings.",
  "settings.securityEnabledSuccess": "Form login enabled.",
  "settings.securityDisabledSuccess":
    "Form login disabled. Reloading into open admin mode…",
  "settings.securityPreferenceSaved": "Security preference saved.",
  "settings.securityLoadFailed": "Failed to load security settings.",
  "settings.securitySaveFailed": "Failed to save security settings.",
  "settings.users": "사용자",
  "settings.indexers": "인덱서",
  "settings.indexerSearch": "인덱서 검색",
  "settings.pluginBeta": "베타",
  "settings.proxies": "프록시",
  "settings.proxyUsername": "사용자 이름",
  "settings.proxyPassword": "비밀번호",
  "settings.proxyCredentialsStored": "자격 증명 설정됨",
  "settings.proxyCredentialUnchanged": "변경 없음",
  "settings.proxyClearCredentials": "저장된 자격 증명 삭제",
  "settings.proxyCredentialsHelp":
    "자격 증명은 암호화되어 저장되며 다시 표시되지 않습니다. 프록시에 필요하지 않으면 두 항목을 비워 두세요.",
  "settings.proxyCredentialsStoredHelp":
    "이 프록시에 자격 증명이 저장되어 있습니다. 그대로 두려면 비워 두고, 교체하려면 새 값을 입력하세요.",
  "settings.proxyRemoteDns": "프록시에서 DNS 확인",
  "settings.proxyRemoteDnsHelp":
    "프록시에서 DNS를 확인하는 것은 socks5h 동작입니다. 이 컴퓨터가 아니라 프록시가 대상 호스트 이름을 조회합니다.",
  "settings.proxiesHelp":
    "프록시는 할당된 인덱서와 다운로드 클라이언트의 트래픽을 전달합니다. 솔버는 브라우저 챌린지에 응답하고, 표준 프록시는 HTTP 또는 SOCKS 홉이며, 터널은 자체 전송 경로를 엽니다.",
  "settings.proxyFamilySolver": "솔버",
  "settings.proxyFamilyStandard": "표준",
  "settings.proxyFamilyTunnel": "터널",
  "settings.proxyFamilyOther": "기타",
  "settings.proxyHealth": "상태",
  "settings.proxyLastError": "최근 오류",
  "settings.proxyHealthHealthy": "정상",
  "settings.proxyHealthUnhealthy": "비정상",
  "settings.proxyEmpty": "구성된 프록시가 없습니다.",
  "settings.proxyTest": "테스트",
  "settings.proxyTimeout": "제한 시간",
  "settings.proxyCreateNew": "프록시 연결",
  "settings.proxyCreate": "프록시 만들기",
  "settings.proxyUpdate": "프록시 업데이트",
  "settings.proxyDeleteConfirmDescription": "프록시 {{name}}을(를) 삭제할까요?",
  "settings.proxyValidation": "이름과 기본 URL은 필수입니다.",
  "settings.proxyEndpoint": "엔드포인트",
  "settings.proxyEndpointHelp":
    "ssh://호스트:포트. 생략하면 포트 22를 사용합니다.",
  "settings.proxyAssignment": "프록시",
  "settings.proxyDirect": "직접 연결(프록시 없음)",
  "settings.proxyMissing": "프록시 없음",
  "settings.proxyMissingHelp": "할당된 프록시를 찾을 수 없습니다.",
  "settings.proxyDisabledHelp": "할당된 프록시가 비활성화되어 있습니다.",
  "settings.proxyDisabledSuffix": "(비활성화됨)",
  "settings.proxyClearPassword": "저장된 비밀번호 지우기",
  "settings.proxyTunnelAuthHelp":
    "SSH에는 사용자 이름과 Ed25519 개인 키가 필요합니다. 비밀번호 인증은 지원하지 않습니다.",
  "settings.proxyPrivateKey": "개인 키",
  "settings.proxyPrivateKeyHelp":
    "Ed25519 개인 키만 지원합니다. `ssh-keygen -t ed25519`로 생성한 뒤 OpenSSH 개인 키를 붙여넣으세요.",
  "settings.proxyPrivateKeyStored": "개인 키 설정됨",
  "settings.proxyPrivateKeyUnchanged":
    "개인 키가 저장되어 있습니다. 교체하려면 새 키를 붙여넣으세요.",
  "settings.proxyClearPrivateKey": "저장된 개인 키 지우기",
  "settings.proxyPrivateKeyPassphrase": "키 암호",
  "settings.proxyPrivateKeyPassphraseHelp":
    "개인 키가 암호로 보호된 경우에만 필요합니다.",
  "settings.proxyHostKey": "호스트 키",
  "settings.proxyHostKeyPinnedAt": "{{time}}에 고정됨.",
  "settings.proxyHostKeyUnpinned":
    "아직 고정되지 않았습니다. 첫 연결에 성공하면 서버의 호스트 키를 고정합니다.",
  "settings.proxyHostKeyReset": "호스트 키 초기화",
  "settings.proxyHostKeyResetDescription":
    "고정된 호스트 키를 잊습니다. 다음 연결에서 서버가 제시하는 키를 그대로 신뢰하고 고정하므로, 서버의 키가 실제로 바뀐 경우에만 실행하세요.",
  "settings.proxyValidationTunnelUsername":
    "터널에는 사용자 이름이 필요합니다.",
  "settings.proxyValidationTunnelAuth":
    "SSH 터널에는 Ed25519 개인 키가 필요합니다.",
  "settings.downloadClientProxyHelp":
    "어떤 종류의 프록시든 할당할 수 있습니다. 네이티브 클라이언트의 요청은 플러그인이 보내지 않으므로 챌린지 솔버는 효과가 없습니다.",
  "status.proxyCreated": "프록시를 만들었습니다.",
  "status.proxyUpdated": "프록시를 업데이트했습니다.",
  "status.proxyDeleted": "프록시 {{name}}을(를) 삭제했습니다.",
  "status.proxyTestPassed": "프록시 테스트를 통과했습니다.",
  "status.proxyTestFailed": "프록시 테스트에 실패했습니다.",
  "status.editingProxy": "프록시 {{name}}을(를) 편집하는 중입니다.",
  "status.proxyHostKeyReset":
    "{{name}}의 호스트 키를 초기화했습니다. 다음 연결에서 다시 고정됩니다.",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://호스트:포트. 생략하면 포트 51820을 사용합니다.",
  "settings.proxyPrivateKeyHelpWireguard":
    "WireGuard 키는 32바이트 base64로, `wg genkey`가 출력하는 그대로입니다(`=`로 끝나는 44자)",
  "settings.proxyPeerPublicKey": "피어 공개 키",
  "settings.proxyPeerPublicKeyHelp":
    "서버 `[Peer]` 섹션의 `PublicKey` 줄입니다. 공개 키는 공개 정보이므로 전체가 표시됩니다.",
  "settings.proxyPresharedKey": "사전 공유 키",
  "settings.proxyPresharedKeyHelp":
    "선택 사항입니다. 서버가 사용하는 경우 `PresharedKey` 줄을 입력하세요.",
  "settings.proxyPresharedKeyStored": "사전 공유 키 설정됨",
  "settings.proxyPresharedKeyUnchanged":
    "사전 공유 키가 저장되어 있습니다. 교체하려면 새 키를 붙여넣으세요.",
  "settings.proxyClearPresharedKey": "저장된 사전 공유 키 지우기",
  "settings.proxyTunnelAddresses": "주소",
  "settings.proxyTunnelAddressesHelp":
    "`[Interface]` 섹션의 `Address` 줄입니다(예: 10.6.0.2/32). 한 줄에 하나씩 또는 쉼표로 구분하세요.",
  "settings.proxyTunnelDnsServers": "DNS 서버",
  "settings.proxyTunnelDnsServersHelp":
    "터널을 통해 사용할 선택적 리졸버입니다. 한 줄에 하나씩 또는 쉼표로 구분하세요. 지정하지 않으면 대상을 IP로 지정해야 합니다.",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "선택 사항이며 {{min}}에서 {{max}} 사이여야 합니다. 비워 두면 기본값 {{default}}을(를) 사용합니다.",
  "settings.proxyTunnelKeepalive": "킵얼라이브",
  "settings.proxyTunnelKeepaliveHelp":
    "선택 사항이며 단위는 초입니다. 비워 두면 기본값 {{default}}을(를) 사용하고, 0을 지정하면 킵얼라이브를 끕니다.",
  "settings.proxyTunnelPublicKey": "이 터널의 공개 키",
  "settings.proxyTunnelPublicKeyHelp":
    "이 값을 서버 `[Peer]` 섹션의 `PublicKey` 줄로 붙여넣으세요.",
  "settings.proxyTunnelPublicKeyPending": "개인 키를 저장하면 생성됩니다.",
  "settings.proxyTunnelPublicKeyCopy": "복사",
  "settings.proxyImportConfig": "WireGuard 구성 가져오기",
  "settings.proxyImportConfigHelp":
    "VPN 제공업체에서 받은 구성 전체를 붙여넣거나 .conf 파일을 선택하면 아래 필드가 채워집니다. 각 필드는 한 줄만 붙여넣어도 됩니다.",
  "settings.proxyImportConfigApply": "양식 채우기",
  "settings.proxyImportConfigFile": "파일 선택",
  "status.proxyImportConfigFilled": "WireGuard 구성에서 양식을 채웠습니다.",
  "status.proxyImportConfigUnreadable": "WireGuard 구성처럼 보이지 않습니다.",
  "status.proxyImportConfigFirstPeer":
    "피어가 {{count}}개입니다. 첫 번째만 가져왔습니다.",
  "status.proxyImportConfigIgnored":
    "{{keys}}은(는) 무시했습니다. 터널 프록시에서는 사용하지 않습니다.",
  "settings.proxyValidationWireguardPrivateKey":
    "WireGuard에는 개인 키가 필요합니다.",
  "settings.proxyValidationWireguardPeerPublicKey":
    "WireGuard에는 피어의 공개 키가 필요합니다.",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard에는 인터페이스 주소가 최소 하나 필요합니다(예: 10.6.0.2/32).",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}}이(가) WireGuard 키 형식이 아닙니다. 키는 32바이트 base64로, `wg genkey`가 출력하는 그대로입니다(`=`로 끝나는 44자).",
  "settings.proxyValidationWireguardMtu":
    "터널 MTU는 {{min}}에서 {{max}} 사이여야 합니다.",
  "settings.proxyValidationWireguardKeepalive":
    "킵얼라이브는 초 단위 정수이며 0을 지정하면 꺼집니다.",
  "status.proxyTunnelPublicKeyCopied": "공개 키를 복사했습니다.",
  "settings.qualityProfiles": "품질 프로필",
  "settings.downloadClients": "다운로드 클라이언트",
  "settings.downloadClientRouting": "다운로드 클라이언트 라우팅",
  "settings.moviesSettings": "영화 설정",
  "settings.seriesSettings": "시리즈 설정",
  "settings.animeSettings": "애니메이션 설정",
  "facetSettings.general": "일반",
  "facetSettings.quality": "품질",
  "facetSettings.renaming": "이름 변경",
  "facetSettings.routing": "라우팅",
  "facetSettings.scoringPersona": "스코어링 페르소나",
  "facetSettings.scoringPersonaOverrideLabel": "페르소나 재정의",
  "facetSettings.scoringPersonaUseDefault": "프로필 기본값 사용",
  "facetSettings.scoringBehavior": "스코어링 동작",
  "facetSettings.scoringBehaviorHint":
    "검색 시 릴리스 점수를 매기는 방식입니다. 페르소나에 의해 결정됩니다. 세부 조정은 품질 프로필을 편집하세요.",
  "persona.trait.balanced.source": "소스: 표준 선호 (BluRay > WEB-DL > WeRip)",
  "persona.trait.balanced.audio": "오디오: 균형 잡힌 코덱 가중치",
  "persona.trait.balanced.x265": "x265: 4K 미만에서 감점",
  "persona.trait.balanced.size": "파일 크기: 지나치게 큰 파일은 감점",
  "persona.trait.balanced.remux": "Remux: 기본적으로 우선시하지 않음",
  "persona.trait.balanced.hdr": "HDR: Dolby Vision 및 HDR10 가산점",
  "persona.trait.audiophile.source": "소스: BluRay 강력 선호",
  "persona.trait.audiophile.audio":
    "오디오: 무손실 코덱 높은 가중치 (TrueHD, DTS-X, FLAC)",
  "persona.trait.audiophile.x265": "x265: 4K 미만에서 강한 감점",
  "persona.trait.audiophile.size": "파일 크기: 큰 파일 선호",
  "persona.trait.audiophile.remux": "Remux: 매우 높은 가산점",
  "persona.trait.audiophile.hdr": "HDR: Dolby Vision 높은 가산점",
  "persona.trait.efficient.source": "소스: WEB-DL 및 WEB-Rip 선호",
  "persona.trait.efficient.audio": "오디오: 손실 코덱 허용 (DDP 선호)",
  "persona.trait.efficient.x265": "x265: 모든 해상도에서 가산점",
  "persona.trait.efficient.size":
    "파일 크기: 작은 인코드 선호, 지나치게 큰 파일은 크게 감점",
  "persona.trait.efficient.remux": "Remux: 우선시하지 않음",
  "persona.trait.efficient.hdr": "HDR: 표준",
  "persona.trait.compatible.source": "소스: WEB-DL 선호",
  "persona.trait.compatible.audio": "오디오: 호환성을 위해 DDP 및 AAC 우선",
  "persona.trait.compatible.x265": "x265: H.264를 H.265보다 선호",
  "persona.trait.compatible.size": "파일 크기: 지나치게 큰 파일은 감점",
  "persona.trait.compatible.remux": "Remux: 우선시하지 않음",
  "persona.trait.compatible.hdr": "HDR: Dolby Vision 감점 (호환성 위험)",
  "settings.moviesLibrarySettings": "영화 미디어 설정",
  "settings.seriesLibrarySettings": "시리즈 미디어 설정",
  "libraryFilter.all": "모든 라이브러리",
  "libraryFilter.selectedCount": "{{count}}개 라이브러리",
  "settings.rootFoldersLabel": "루트 폴더",
  "settings.rootFoldersEmpty":
    "루트 폴더가 설정되지 않았습니다. 최소 하나의 경로를 추가하세요.",
  "settings.rootFoldersHelp":
    "루트 폴더는 미디어가 저장되는 최상위 디렉토리입니다. 별표가 표시된 폴더가 새 타이틀의 기본 폴더입니다.",
  "settings.rootFolderAdd": "루트 폴더 추가",
  "settings.rootFolderEdit": "루트 폴더 편집",
  "settings.rootFolderConflict":
    "이 루트 폴더는 이미 {{libraries}}에서 사용 중입니다.",
  "settings.rootFolderSetDefault": "기본값으로 설정",
  "settings.libraryScanTitle": "라이브러리 스캔",
  "settings.libraryScanButton": "라이브러리 스캔",
  "settings.libraryScanRunning": "라이브러리 스캔 중…",
  "settings.libraryScanSummary":
    "{{imported}}개 가져옴, {{skipped}}개 건너뜀, {{unmatched}}개 매칭 안됨.",
  "settings.libraryScanFailed": "라이브러리 스캔 실패.",
  "settings.libraryScanCancel": "취소",
  "settings.libraryScanRunInBackground": "백그라운드에서 실행",
  "settings.libraryScanCancelFailed": "라이브러리 스캔을 취소하지 못했습니다.",
  "settings.libraryScanCanceledSummary":
    "라이브러리 스캔이 취소되었습니다. {{imported}} 가져옴, {{skipped}} 건너뛰기, {{unmatched}} 일치하지 않음.",
  "settings.libraryScanToastTitle": "{{facet}} 라이브러리 스캔",
  "settings.libraryScanDiscovering": "타이틀 확인 중…",
  "settings.libraryScanProgressPending": "탐색 대기 중…",
  "settings.libraryScanProgressCalculatingTotal": "총합 계산 중…",
  "settings.libraryScanProgressScannedCount": "{{count}}개 스캔됨",
  "settings.libraryScanTitleMatch": "타이틀 매칭",
  "settings.libraryScanFilesScanned": "미디어 분석",
  "settings.libraryScanNoTitleMatchNeeded": "타이틀 매칭이 필요하지 않습니다",
  "settings.libraryScanNoFilesToScan": "미디어 분석이 필요하지 않습니다",
  "settings.libraryScanAlreadyRunning":
    "{{facet}} 라이브러리 스캔이 이미 실행 중입니다.",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "jobs.title": "채용 정보",
  "jobs.schedule": "일정",
  "jobs.never": "절대",
  "jobs.runSummaryCompleted": "완료됨",
  "jobs.runSummaryRunning": "실행 중",
  "jobs.recentRuns": "최근 실행",
  "jobs.loadingRecentRuns": "최근 실행 로드 중…",
  "jobs.noRunsYet": "아직 기록된 실행이 없습니다.",
  "jobs.healthCheckIssues": "상태 점검 문제",
  "jobs.fullHashBackfillFailures": "해시를 계산할 수 없는 파일",
  "jobs.fullHashBackfillFailuresMore": "…외 {{count}}개 (표시 안 됨)",
  "jobs.nextRunPrefix": "다음 실행: {{value}}",
  "jobs.startedAt": "시작 {{value}}",
  "jobs.completedAt": "완료 {{value}}",
  "jobs.failedToTrigger": "작업을 실행하지 못했습니다",
  "jobs.column.name": "이름",
  "jobs.column.schedule": "일정",
  "jobs.column.nextRun": "다음 실행",
  "jobs.column.lastRun": "마지막 실행",
  "jobs.column.status": "상태",
  "jobs.action.run": "실행",
  "jobs.action.runNow": "지금 실행",
  "jobs.cancelSearchRequested":
    "취소를 요청했습니다. 현재 검색 단계가 끝난 뒤 나머지 단계가 중지됩니다.",
  "jobs.cancelSearchNotRunning": "이 검색은 더 이상 실행 중이 아닙니다.",
  "jobs.cancelSearchFailed": "검색을 취소하지 못했습니다.",
  "jobs.status.idle": "유휴",
  "jobs.status.queued": "대기 중",
  "jobs.status.discovering": "탐색 중",
  "jobs.status.running": "실행 중",
  "jobs.status.completed": "완료됨",
  "jobs.status.warning": "경고",
  "jobs.status.failed": "실패",
  "jobs.triggerSource.manual": "수동",
  "jobs.triggerSource.scheduledStartup": "시작 시 예약",
  "jobs.triggerSource.scheduledInterval": "예약 간격",
  "jobs.triggerSource.systemInternal": "시스템 내부",
  "deletePreview.counting": "삭제할 파일 수를 계산하는 중...",
  "deletePreview.error": "삭제 미리보기를 준비할 수 없습니다.",
  "deletePreview.folderUnknown":
    "이 작품의 파일이 어느 폴더에 있는지 알 수 없어 디스크에서 아무것도 삭제하지 않습니다.",
  "deletePreview.removeFromCatalogOnly": "카탈로그에서만 제거",
  "deletePreview.files": "파일",
  "deletePreview.media": "메디아",
  "deletePreview.subtitles": "자막",
  "deletePreview.images": "이미지",
  "deletePreview.other": "기타",
  "deletePreview.folders": "폴더",
  "deletePreview.samplePaths": "샘플 경로",
  "deletePreview.confirmPrompt": "삭제를 확인하려면 DELETE를 입력하세요.",
  "deletePreview.linkedFilm.heading":
    "이 영화 파일은 {{names}}와(과) 공유됩니다.",
  "deletePreview.linkedFilm.anotherTitle": "다른 타이틀",
  "deletePreview.linkedFilm.thisNameOnly": "이 이름만 제거",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}}은(는) 이름을 유지하며 파일은 디스크에 남습니다.",
  "deletePreview.linkedFilm.bothNames": "두 이름 모두 제거",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "{{names}}의 영화 파일도 삭제합니다. {{names}}은(는) 라이브러리에 남습니다. 파일이 디스크에서 제거됩니다.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "{{names}}의 영화 파일도 삭제합니다. 두 타이틀은 모두 유지됩니다.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · 파일 수: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "다른 타이틀의 이름은 제거할 수 없으므로 이 타이틀의 이름만 제거할 수 있습니다.",
  "deletePreview.linkedFilm.outsideSelection":
    "이 선택 범위 밖의 타이틀 {{count}}개",
  "settings.movieSettingsSaved": "영화 설정이 저장되었습니다.",
  "settings.seriesSettingsSaved": "시리즈 설정이 저장되었습니다.",
  "settings.qualityProfileSection": "품질 프로필",
  "settings.qualityProfileGlobalLabel": "기본 품질 프로필 (글로벌)",
  "settings.qualityProfileNameRequired": "품질 프로필 이름은 필수입니다.",
  "settings.qualityProfileGlobalHelp":
    "카테고리에서 별도로 지정하지 않은 경우 사용됩니다.",
  "settings.qualityProfileOverrideLabel": "{{category}} 품질 오버라이드",
  "settings.qualityProfileOverridesLabel": "카테고리별 품질 프로필 오버라이드",
  "settings.qualityProfileOverrideHelp":
    "이 콘텐츠 카테고리의 글로벌 기본값으로 되돌리려면 상속을 사용하세요.",
  "settings.qualityProfileInheritLabel": "글로벌에서 상속",
  "settings.qualityProfileCatalogInvalid":
    "품질 프로필 카탈로그가 유효한 JSON이 아닙니다.",
  "settings.qualityProfileUnknown": '알 수 없는 품질 프로필 ID "{{id}}".',
  "settings.qualitySettingsSaved": "품질 설정이 저장되었습니다.",
  "settings.audioLanguagePreferences": "오디오 언어 선호 설정",
  "settings.audioLanguagePreferencesInfo":
    "릴리스를 거부하지 않고 오디오 언어로 순위를 매깁니다. 필수 언어와 달리, 이 언어가 없는 릴리스도 더 나은 것이 없으면 받고, 더 나은 릴리스가 나오면 교체합니다.",
  "settings.libraryAudioLanguagePreferencesHelp":
    "이 라이브러리의 개별 값입니다. 목록을 비우거나 상속을 선택하면 카탈로그 기본값을 사용합니다.",
  "settings.audioPreferredLanguages": "선호 언어",
  "settings.audioPreferredLanguagesHint":
    "선호하는 순서대로 나열합니다. 첫 번째 언어가 있는 릴리스는 두 번째 언어만 있는 릴리스보다 순위가 높습니다. 어느 언어도 없는 파일은 계속 업그레이드 대상입니다.",
  "settings.audioPreferredMoveUp": "{{language}} 위로 이동",
  "settings.audioPreferredMoveDown": "{{language}} 아래로 이동",
  "settings.audioOptionalLanguages": "선택 언어",
  "settings.audioOptionalLanguagesHint":
    "있으면 좋은 언어입니다. 품질이 같은 릴리스 중에서는 이 언어를 더 많이 포함한 릴리스가 우선합니다.",
  "settings.audioOptionalKeepSearching": "선택 언어 계속 검색",
  "settings.audioOptionalKeepSearchingHint":
    "켜면 선택 언어가 빠진 파일은 계속 업그레이드 대상입니다. 끄면 그런 릴리스를 발견했을 때 교체는 하지만 검색은 하지 않습니다.",
  "settings.downloadClientRoutingSaved":
    "다운로드 클라이언트 라우팅이 저장되었습니다.",
  "settings.downloadClientRoutingSavedFor":
    '"{{name}}"에 대해 저장된 클라이언트 라우팅을 다운로드합니다.',
  "settings.delayProfiles": "지연 프로필",
  "settings.acquisition": "수집",
  "settings.acquisitionSaved": "수집 설정이 저장되었습니다.",
  "settings.acquisitionIntro":
    "RSS는 정상 상태의 수집 경로입니다. 각 항목은 인덱서마다 한 번씩 능동적으로 검색된 뒤 RSS로 감시됩니다. 능동 백필은 일정한 속도로 유한하게 실행됩니다.",
  "settings.acquisitionEnabled": "자동 수집 사용",
  "settings.acquisitionEnabledHelp":
    "백그라운드 수집 루프(수렴 검색 및 RSS 매칭)를 실행합니다.",
  "qualityProfile.minUpgradeScoreDelta": "동일 등급 최소 점수 차",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "같은 품질 등급의 릴리스는 현재 파일의 점수를 최소 이 값만큼 넘어야 합니다.",
  "qualityProfile.minMissingEpisodesForPack":
    "팩에 필요한 누락 에피소드 최소 수",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "시즌에서 이 수 이상의 에피소드가 누락된 경우에만 시즌 팩을 검색합니다. 기본값 2. 1로 설정하면 누락된 에피소드 하나에 대한 자동 검색도 팩을 받을 수 있으며, 이미 보유한 에피소드가 다운로드될 수 있습니다.",
  "qualityProfile.minMissingPercentForSeriesPack":
    "멀티 시즌 팩에 필요한 누락 에피소드 최소 비율(%)",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "시리즈 에피소드 중 이 비율을 초과하여 누락된 경우에만 멀티 시즌 팩을 고려합니다. 기본값 30. 0이면 누락된 에피소드가 하나라도 있으면 해당되고, 100이면 멀티 시즌 팩을 받지 않습니다.",
  "settings.acquisitionConvergence": "수렴 및 속도",
  "settings.acquisitionPollIntervalSeconds": "폴링 간격(초)",
  "settings.acquisitionPollIntervalSecondsHelp":
    "다운로드 클라이언트에서 실패한 다운로드를 확인하는 주기입니다.",
  "settings.acquisitionWalkIntervalSeconds": "검색 순회 간격(초)",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "라이브러리에서 누락되었거나 업그레이드할 수 있는 미디어를 확인하고 타이틀 묶음을 검색하는 주기입니다. 타이틀 추가, 품질 프로필 편집 등의 변경은 즉시 순회를 시작합니다. 순회는 폴링 간격보다 자주 실행되지 않습니다.",
  "settings.acquisitionMaxScopesPerCycle": "사이클당 최대 평가 항목 수",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "한 번의 백필 사이클에서 평가하는 상한입니다. 실제 요청 속도는 이 값이 아니라 인덱서 속도 제한이 결정합니다.",
  "settings.acquisitionReconvergeDays": "재수렴 주기(일)",
  "settings.acquisitionReconvergeDaysHelp":
    "0이면 비활성화(권장): 수렴된 항목은 RSS로 감시됩니다. 피드 누락이 확인된 경우에만 비상용 재확인으로 사용하세요.",
  "settings.delayProfileExisting": "기존 지연 프로필",
  "settings.delayProfileNone":
    "지연 프로필이 설정되지 않았습니다. 릴리스가 즉시 다운로드됩니다.",
  "settings.delayProfileCreate": "프로필 생성",
  "settings.delayProfileEdit": "프로필 편집",
  "settings.delayProfileNameLabel": "이름",
  "settings.delayProfileNamePlaceholder": "예: 더 나은 품질 대기",
  "settings.delayProfileNameRequired": "지연 프로필 이름은 필수입니다.",
  "settings.delayProfileUsenetDelay": "Usenet 지연 (분)",
  "settings.delayProfileUsenetDelayHelp":
    "Usenet 릴리스를 가져오기 전에 보류하는 시간입니다. 0 = 즉시 가져오기.",
  "settings.delayProfileTorrentDelay": "Torrent 지연 (분)",
  "settings.delayProfileTorrentDelayHelp":
    "Torrent 릴리스를 가져오기 전에 보류하는 시간입니다. 0 = 즉시 가져오기.",
  "settings.delayProfileProtocolModeLabel": "프로토콜 모드",
  "settings.delayProfileProtocolModeHelp":
    "지연은 인덱서가 릴리스를 게시한 시점부터 측정됩니다. 선호 프로토콜은 동등한 릴리스 중에서 선택하며 바이패스 적용 가능 여부를 결정합니다.",
  "settings.delayProfileProtocolMode.preferUsenet": "Usenet 선호",
  "settings.delayProfileProtocolMode.preferTorrent": "Torrent 선호",
  "settings.delayProfileProtocolMode.onlyUsenet": "Usenet만",
  "settings.delayProfileProtocolMode.onlyTorrent": "Torrent만",
  "settings.delayProfileMinAge": "최소 경과 시간 (분)",
  "settings.delayProfileMinAgeHelp":
    "Usenet 전용. 하드 게이트 — 이보다 새로운 릴리스는 점수에 관계없이 보류됩니다. 불완전한 NZB 가져오기를 방지합니다. 0 = 비활성화.",
  "settings.delayProfileBypassLabel": "바이패스 점수 임계값",
  "settings.delayProfileBypassPlaceholder": "바이패스하지 않으려면 비워두세요",
  "settings.delayProfileBypassHelp":
    "선호 프로토콜의 릴리스 점수가 이 임계값 이상이면 지연에 관계없이 즉시 가져옵니다.",
  "settings.delayProfileBypassHighestQualityLabel":
    "최고 품질에 대해 지연 우회",
  "settings.delayProfileBypassHighestQualityHelp":
    "선호 프로토콜을 사용하는 최고 품질의 적격 릴리스를 즉시 가져옵니다.",
  "settings.delayProfileFacetsLabel": "적용 대상",
  "settings.delayProfileFacetsHelp":
    "이 프로필이 적용되는 콘텐츠 유형입니다. 모두 선택 해제하면 모든 유형에 적용됩니다.",
  "settings.delayProfileLibrariesLabel": "라이브러리",
  "settings.delayProfileLibrariesHelp":
    "이 프로필이 적용되는 라이브러리입니다. 모두 선택된 상태로 두면 모든 라이브러리에 적용됩니다. 프로필의 마지막 라이브러리를 삭제하면 프로필이 비활성화됩니다.",
  "settings.delayProfileUnknownLibrary": "알 수 없는 라이브러리",
  "settings.delayProfileAllFacets": "전체",
  "settings.delayProfileTagsLabel": "태그",
  "settings.delayProfileTagsPlaceholder":
    "쉼표로 구분된 태그 (비우면 기본 적용)",
  "settings.delayProfileTagsHelp":
    "태그로 타이틀을 매칭합니다. 비워두면 기본 범용 프로필이 됩니다.",
  "settings.delayProfilePriorityLabel": "우선순위",
  "settings.delayProfilePriorityHelp":
    "낮은 숫자 = 높은 우선순위. 첫 번째 매칭 프로필이 적용됩니다.",
  "settings.delayProfileEnabledLabel": "활성화",
  "settings.delayProfilesSaved": "지연 프로필이 저장되었습니다.",
  "settings.delayProfileSaveError": "지연 프로필 저장에 실패했습니다.",
  "settings.downloadClientCreate": "다운로드 클라이언트 저장",
  "settings.downloadClientUpdate": "다운로드 클라이언트 업데이트",
  "settings.downloadClientUseSsl": "SSL 사용",
  "settings.downloadClientUrlBase": "URL 기본 경로",
  "settings.downloadClientUrlPreview": "계산된 기본 URL",
  "settings.downloadClientCategory": "카테고리",
  "settings.downloadClientRecentPriority": "최근 대기열 우선순위",
  "settings.downloadClientOlderPriority": "이전 대기열 우선순위",
  "settings.downloadClientPriorityForce": "강제",
  "settings.downloadClientPriorityVeryHigh": "매우 높음",
  "settings.downloadClientPriorityHigh": "높음",
  "settings.downloadClientPriorityNormal": "보통",
  "settings.downloadClientPriorityLow": "낮음",
  "settings.downloadClientPriorityVeryLow": "매우 낮음",
  "settings.downloadClientPriority": "우선순위",
  "settings.downloadClientRemoveCompleted": "완료 시 제거",
  "settings.downloadClientRemoveFailed": "실패 시 제거",
  "settings.downloadClientRemoveFailedTorrentHelp":
    "'실패 시 제거'는 클라이언트에서 실패한 다운로드에 적용됩니다. Scryer가 가져오기를 거부한 토런트는 항상 가져온 토런트처럼 정리됩니다. 목표까지 시드한 뒤 클라이언트가 제거합니다.",
  "settings.downloadClientUseSslInfo":
    "이 다운로드 클라이언트에 연결할 때 SSL/TLS를 사용합니다.",
  "settings.downloadClientRemotePathMappings": "Remote Path Mappings",
  "settings.downloadClientRemotePathMappingsHelp":
    "Map download-client paths reported inside its container or host to local paths Scryer can read. Enter one rule per line as REMOTE => LOCAL.",
  "settings.downloadClientFilesystemPathMapping":
    "Filesystem Path Mapping (Advanced)",
  "settings.downloadClientFilesystemPathMappingHelp":
    "Remote path mappings are rarely needed. Use them only when Scryer and this download client see the same download folder at different filesystem paths.",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "Remote Path",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "Path reported by the download client.",
  "settings.downloadClientRemotePathMappingsLocalLabel": "Local Path",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Path Scryer should use on this machine.",
  "settings.downloadClientRemotePathMappingsAdd": "Add Mapping",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "No path mappings configured yet. Add one only if Scryer cannot read the path reported by the download client.",
  "settings.downloadClientRemotePathMappingsExampleLabel": "Example",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "Remote Path is required when a mapping row is present.",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "Local Path is required when a mapping row is present.",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "Local Path must be an absolute path.",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "Remote Path duplicates another mapping in this client.",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd supports either an API key or username/password. For Decypharr, this is typically host :8282, URL base /sabnzbd, username = your Arr URL, password = your Arr token.",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "For Decypharr-backed qBittorrent, use your Arr URL as the username and your Arr token as the password.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Completed-download import only works from paths Scryer can read locally. Mount Decypharr output paths into Scryer and add remote path mappings when the reported paths differ.",
  "settings.downloadClientNamePlaceholder": "내 다운로드 클라이언트",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "예: api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "상태",
  "settings.downloadClientRoutingScope":
    "{{scope}}에 대한 다운로드 클라이언트 메타데이터",
  "settings.downloadClientRoutingGloballyEnabled": "전역 활성화",
  "settings.downloadClientRoutingEnabled": "활성화",
  "settings.noDownloadClientsFound": "다운로드 클라이언트를 찾을 수 없습니다.",
  "settings.indexerRoutingScope": "{{scope}}에 대한 인덱서 메타데이터",
  "settings.indexerRoutingCategories": "카테고리",
  "settings.indexerRoutingGloballyEnabled": "전역 활성화",
  "settings.indexerRoutingEnabled": "활성화",
  "settings.indexerRoutingCategoriesPlaceholder": "카테고리 선택",
  "settings.indexerRoutingNoIndexers": "인덱서를 찾을 수 없습니다.",
  "settings.indexerRoutingCustomCategories": "사용자 지정 코드",
  "settings.indexerRoutingCustomCategoryPlaceholder": "인덱서 caps의 숫자 ID",
  "settings.indexerRoutingCustomCategoryAdd": "추가",
  "settings.indexerRoutingIndexerCategories": "이 인덱서에도 있음",
  "settings.indexerCategorySeries": "Series",
  "settings.indexerCategoryMovies": "영화",
  "settings.indexerCategoryOther": "기타",
  "settings.indexerCategoryForeign": "외국어",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "스포츠",
  "settings.indexerCategoryAnime": "애니메이션",
  "settings.indexerCategoryDocumentary": "다큐멘터리",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "기타",
  "indexerCategory.labelCategory": "카테고리",
  "settings.downloadClientValidation": "이름과 호스트는 필수입니다.",
  "settings.downloadClientBaseUrlRequired":
    "유효한 호스트와 포트가 필요합니다.",
  "settings.renameTemplateLabel": "이름 변경 템플릿",
  "settings.renameTemplatePlaceholder": "자리 표시자",
  "settings.renameTemplateRequired": "이름 변경 템플릿은 필수입니다.",
  "settings.renameCollisionPolicyLabel": "충돌 정책",
  "settings.renameCollisionPolicySkip": "건너뛰기",
  "settings.renameCollisionPolicyError": "오류",
  "settings.renameCollisionPolicyReplaceIfBetter": "더 나으면 교체",
  "settings.renameMissingMetadataPolicyLabel": "메타데이터 누락 정책",
  "settings.renameMissingMetadataPolicyFallbackTitle": "제목으로 대체",
  "settings.renameMissingMetadataPolicySkip": "건너뛰기",
  "settings.renameSectionTitle": "파일 이름 변경",
  "settings.renameTokenTitle": "제목",
  "settings.renameTokenYear": "출시 연도",
  "settings.renameTokenTitleWithYear":
    "제목 뒤에 연도 추가 (제목이 이미 연도로 끝나지 않을 때만)",
  "settings.renameTokenTitleWithoutYear": "끝에 붙은 연도를 뺀 제목",
  "settings.renameTokenQuality": "품질 (예: 1080p)",
  "settings.renameTokenEdition": "에디션 (예: 감독판)",
  "settings.renameTokenImdbId": "IMDb ID",
  "settings.renameTokenTmdbId": "TMDb ID",
  "settings.renameTokenTvdbId": "TVDb ID",
  "settings.renameTokenAnidbId": "AniDB ID",
  "settings.renameTokenMalId": "MAL ID",
  "settings.renameTokenAnilistId": "AniList ID",
  "settings.renameTokenSource": "소스 (예: BluRay, WEB-DL)",
  "settings.renameTokenDynamicRange": "다이내믹 레인지 (예: HDR10, DV, HDR10+)",
  "settings.renameTokenRevision": "릴리스 리비전 (Proper/REPACK)",
  "settings.renameTokenIs3d": "3D 표시",
  "settings.renameTokenVideoCodec": "비디오 코덱 (예: x265)",
  "settings.renameTokenAudioCodec": "오디오 코덱 (예: DTS)",
  "settings.renameTokenAudioChannels": "오디오 채널 (예: 5.1)",
  "settings.renameTokenAudioLanguages": "오디오 트랙 언어 (예: JPN+ENG)",
  "settings.renameTokenVideoBitDepth": "비디오 비트 심도 (예: 10)",
  "settings.renameTokenSeason": "시즌 번호",
  "settings.renameTokenSeasonOrder": "시즌 순서 (서사 위치)",
  "settings.renameTokenSeasonName": "커뮤니티 번호 지정의 시즌 이름",
  "settings.renameTokenEpisode": "에피소드 번호",
  "settings.renameTokenAbsoluteEpisode": "절대 에피소드 번호",
  "settings.renameTokenEpisodeTitle": "에피소드 제목",
  "settings.renameTokenGroup": "릴리스 그룹",
  "settings.renameTokenExt": "파일 확장자",
  "settings.renameValidationUnmatchedOpen": "일치하지 않는 여는 괄호 '{'",
  "settings.renameValidationUnmatchedClose": "일치하지 않는 닫는 괄호 '}'",
  "settings.renameValidationUnknownToken": "알 수 없는 토큰: {{token}}",
  "settings.folderValidationUnknownToken":
    "폴더 템플릿은 {title}, {year} 및 외부 ID 토큰을 지원합니다. 잘못된 토큰: {{token}}",
  "settings.renameValidationEmpty": "이름 변경 템플릿은 비워둘 수 없습니다",
  "settings.mediaSettingsSaved": "미디어 설정이 저장되었습니다.",
  "rename.previewButton": "이름 변경 미리보기",
  "rename.previewing": "미리보기 중…",
  "rename.applyButton": "이름 변경 적용",
  "rename.applying": "적용 중…",
  "rename.currentPath": "현재의",
  "rename.proposedPath": "제안됨",
  "rename.planSummary":
    "{{total}}개 항목, {{renamable}}개 변경 가능, {{noop}}개 변경 없음, {{conflicts}}개 충돌, {{errors}}개 오류",
  "settings.sectionTitle": "설정 • {{section}}",
  "settings.generalText": "일반 애플리케이션 설정.",
  "settings.verificationDepthHelp":
    "원본에 손대기 전에 복사된 파일을 얼마나 엄격하게 검증할지 정합니다.",
  "settings.verificationDepthLabel": "검증 깊이",
  "settings.verificationDepthFull": "전체 다시 읽기",
  "settings.verificationDepthFullHelp":
    "복사본을 전부 다시 읽어 복사 중에 계산한 체크섬과 비교합니다.",
  "settings.verificationDepthQuick": "빠른 확인(기본값)",
  "settings.verificationDepthQuickHelp":
    "파일 크기와 앞뒤 표본을 비교합니다. 더 빠르지만 보장 수준은 낮습니다.",
  "settings.verificationDepthSaved": "검증 깊이를 저장했습니다.",
  "settings.generalPlaceholder": "언어 및 기타 글로벌 환경 설정을 구성합니다.",
  "settings.historyRetentionTitle": "기록 보존",
  "settings.historyRetentionHelp":
    "이 설정은 Scryer의 사용자 표시 기록과 감사 추적을 보존합니다. 변경 사항은 다음 하우스키핑 실행 시 적용됩니다.",
  "settings.historyRetentionExternalHelp":
    "수집 임시 데이터에 대한 운영 정리는 계속 실행되며, 이 설정은 SABnzbd, NZBGet, Weaver가 보존하는 기록에는 적용되지 않습니다.",
  "settings.featuresHeader": "기능",
  "settings.experimentalFeaturesLabel": "실험적 기능 사용",
  "settings.experimentalFeaturesHelp":
    "이 인스턴스의 모든 사용자를 위해 아직 마무리 중인 기능을 표시합니다. 라이브러리와 루트 간 타이틀 이동, 그리고 수명 주기 규칙입니다.",
  "settings.personalizedDiscoveryLabel": "개인화된 발견",
  "settings.personalizedDiscoveryHelp":
    "라이브러리 요약을 메타데이터 게이트웨이로 보내 보유한 작품을 기준으로 발견이 타이틀을 추천할 수 있게 합니다. 끄면 발견은 공개 피드만 사용합니다.",
  "settings.srrdbFilenameRecoveryLabel":
    "srrdb.com에서 난독화된 파일 이름 복구",
  "settings.srrdbFilenameRecoveryHelp":
    "SABnzbd 또는 NZBGet의 자동 가져오기에 난독화된 이름의 동영상 파일이 포함된 경우, Scryer는 각 파일의 CRC-32 체크섬과 크기를 제3자 서비스인 srrdb.com으로 보내 원래 파일 이름을 조회합니다. 라이브러리나 파일에 대한 다른 정보는 전송되지 않습니다. 디스크의 파일 이름은 절대 변경되지 않습니다.",
  "discovery.personalizedDisabled":
    "이 인스턴스에서는 개인화된 발견이 꺼져 있습니다.",
  "discovery.section.fromYourWatchlist": "보고 싶은 목록에서",
  "discovery.rail.becauseYouLike.action": "액션을 좋아하는 분께",
  "discovery.rail.becauseYouLike.adventure": "모험을 좋아하는 분께",
  "discovery.rail.becauseYouLike.comedy": "코미디를 좋아하는 분께",
  "discovery.rail.becauseYouLike.crime": "범죄물을 좋아하는 분께",
  "discovery.rail.becauseYouLike.documentary": "다큐멘터리를 좋아하는 분께",
  "discovery.rail.becauseYouLike.drama": "드라마를 좋아하는 분께",
  "discovery.rail.becauseYouLike.family": "가족 콘텐츠를 좋아하는 분께",
  "discovery.rail.becauseYouLike.fantasy": "판타지를 좋아하는 분께",
  "discovery.rail.becauseYouLike.history": "역사물을 좋아하는 분께",
  "discovery.rail.becauseYouLike.horror": "공포를 좋아하는 분께",
  "discovery.rail.becauseYouLike.mystery": "미스터리를 좋아하는 분께",
  "discovery.rail.becauseYouLike.romance": "로맨스를 좋아하는 분께",
  "discovery.rail.becauseYouLike.science-fiction": "공상과학을 좋아하는 분께",
  "discovery.rail.becauseYouLike.thriller": "스릴러를 좋아하는 분께",
  "discovery.rail.becauseYouLike.war": "전쟁 이야기를 좋아하는 분께",
  "discovery.rail.becauseYouLike.western": "서부극을 좋아하는 분께",
  "discovery.rail.becauseYouLike.sports": "스포츠 이야기를 좋아하는 분께",
  "discovery.rail.becauseYouLike.supernatural": "초자연물을 좋아하는 분께",
  "discovery.rail.becauseYouLike.coming-of-age": "성장 이야기를 좋아하는 분께",
  "discovery.rail.becauseYouLike.found-family":
    "유사 가족 이야기를 좋아하는 분께",
  "discovery.rail.becauseYouLike.revenge": "복수극을 좋아하는 분께",
  "discovery.rail.becauseYouLike.heist": "하이스트물을 좋아하는 분께",
  "discovery.rail.becauseYouLike.time-travel": "시간 여행을 좋아하는 분께",
  "discovery.rail.becauseYouLike.dystopia": "디스토피아를 좋아하는 분께",
  "discovery.rail.becauseYouLike.cyberpunk": "사이버펑크를 좋아하는 분께",
  "discovery.rail.becauseYouLike.superhero": "슈퍼히어로를 좋아하는 분께",
  "discovery.rail.becauseYouLike.vampire": "뱀파이어를 좋아하는 분께",
  "discovery.rail.becauseYouLike.zombie": "좀비를 좋아하는 분께",
  "discovery.rail.becauseYouLike.survival": "생존물을 좋아하는 분께",
  "discovery.rail.becauseYouLike.space": "우주 모험을 좋아하는 분께",
  "discovery.rail.becauseYouLike.detective": "탐정물을 좋아하는 분께",
  "discovery.rail.becauseYouLike.organized-crime":
    "조직 범죄물을 좋아하는 분께",
  "discovery.rail.becauseYouLike.period-drama": "시대극을 좋아하는 분께",
  "discovery.rail.becauseYouLike.psychological": "심리극을 좋아하는 분께",
  "discovery.rail.becauseYouLike.mythology": "신화를 좋아하는 분께",
  "discovery.rail.becauseYouLike.isekai": "이세계물을 좋아하는 분께",
  "discovery.rail.becauseYouLike.mecha": "메카를 좋아하는 분께",
  "discovery.rail.becauseYouLike.martial-arts": "무술을 좋아하는 분께",
  "discovery.rail.becauseYouLike.music": "음악 이야기를 좋아하는 분께",
  "discovery.rail.becauseYouLike.workplace": "직장물을 좋아하는 분께",
  "discovery.rail.becauseYouLike.medical": "의학 드라마를 좋아하는 분께",
  "discovery.rail.becauseYouLike.military": "군대물을 좋아하는 분께",
  "discovery.rail.becauseYouLike.spy": "스파이물을 좋아하는 분께",
  "discovery.rail.becauseYouLike.royal-politics": "왕실 암투를 좋아하는 분께",
  "discovery.rail.becauseYouLike.first-love": "첫사랑 이야기를 좋아하는 분께",
  "discovery.rail.becauseYouLike.forbidden-love": "금지된 사랑을 좋아하는 분께",
  "discovery.rail.becauseYouLike.lgbtq": "LGBTQ+ 이야기를 좋아하는 분께",
  "discovery.rail.becauseYouLike.samurai": "사무라이를 좋아하는 분께",
  "discovery.rail.becauseYouLike.magical-girl": "마법소녀를 좋아하는 분께",
  "settings.keepHistoryForever": "기록을 영구히 보존",
  "settings.historyRetentionDaysHeader": "기록 보존 기간",
  "settings.historyRetentionDaysSuffix": "일",
  "settings.securitySessionDurationSuffix": "일",
  "settings.historyRetentionValidation":
    "기록을 영구히 보존하지 않는 경우 기록 보존 일수는 최소 1이어야 합니다.",
  "settings.languageChangeTitle": "언어 변경",
  "settings.languageChangeWarning":
    "{{language}}로 변경하면 라이브러리의 모든 도서(이름, 설명, 정렬 제목)에 대한 메타데이터가 새 언어로 다시 다운로드됩니다. 라이브러리 크기에 따라 몇 분 정도 걸릴 수 있습니다. 인터페이스가 즉시 변경됩니다.",
  "settings.languageChangeConfirm": "언어 변경",
  "settings.metadataRehydrationStarted":
    "메타데이터 복원이 시작되었습니다. 제목은 백그라운드에서 업데이트됩니다.",
  "theme.light": "라이트",
  "theme.dark": "다크",
  "theme.system": "시스템",
  "search.globalPlaceholder": "영화, 시리즈, 애니메이션, 설정 검색…",
  "search.globalPlaceholderNoLibrary":
    "영화, 시리즈, 애니메이션, 설정, 작업 검색…",
  "search.overlayPlaceholder":
    "영화, 시리즈, 애니메이션, 라이브러리, 내비게이션 검색…",
  "search.overlayPlaceholderNoLibrary":
    "영화, 시리즈, 애니메이션, 설정, 작업 검색…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "전역 검색",
  "search.subtitle":
    "영화, 시리즈, 애니메이션, 라이브러리, 내비게이션을 검색합니다.",
  "search.subtitleNoLibrary":
    "영화, 시리즈, 애니메이션, 설정, 작업을 검색합니다.",
  "search.subtitleWithQuery": "“{{query}}” 결과",
  "search.statusLoading": "“{{query}}” 검색 중…",
  "search.statusResultOne": "“{{query}}” 결과 1개",
  "search.statusResultOther": "“{{query}}” 결과 {{count}}개",
  "search.statusNoResults": "“{{query}}”에 대한 일치 항목 없음",
  "search.tabAll": "전체",
  "search.tabLibrary": "라이브러리 내",
  "search.inLibrary": "라이브러리 내",
  "search.actionsAndSettings": "작업 및 설정",
  "search.alreadyInCollection": "이미 컬렉션에 있음",
  "search.resultCountOne": "결과 1개",
  "search.resultCountOther": "결과 {{count}}개",
  "search.monitored": "모니터링됨",
  "search.unmonitored": "모니터링되지 않음",
  "search.view": "보기",
  "search.viewAll": "모두 보기",
  "search.add": "추가",
  "search.addToAnotherLibrary": "다른 라이브러리에 추가",
  "search.requestForAnotherLibrary": "다른 라이브러리에 요청",
  "search.chooseLibraryToView": "{{name}}을(를) 볼 라이브러리 선택",
  "search.footerTip":
    "찾을 수 없나요? 다른 검색어를 시도하거나 인덱서를 확인하세요.",
  "search.searchTips": "검색 팁",
  "search.tipTitles":
    "영화, 시리즈, 애니메이션 제목, 카탈로그, 설정 섹션, 작업 이름으로 검색하세요.",
  "search.tipTitlesNoLibrary":
    "영화, 시리즈, 애니메이션 제목, 설정 섹션, 작업 이름으로 검색하세요.",
  "search.tipTabs":
    "탭을 사용해 라이브러리, 내비게이션 또는 카탈로그 유형으로 결과를 좁히세요.",
  "search.tipTabsNoLibrary":
    "탭을 사용해 내비게이션 또는 카탈로그 유형으로 결과를 좁히세요.",
  "search.tipIndexers":
    "메타데이터 결과에 없는 제목은 인덱서를 확인하기 전에 더 넓은 검색어를 사용하세요.",
  "search.noMatchesFor": "“{{query}}”에 대한 일치 항목 없음",
  "search.emptyHint":
    "다른 영화, 시리즈, 애니메이션, 카탈로그 이름, 설정 섹션 또는 작업을 시도하세요.",
  "search.emptyHintNoLibrary":
    "다른 영화, 시리즈, 애니메이션, 설정 섹션 또는 작업을 시도하세요.",
  "search.minimumQueryTitle": "계속 입력",
  "search.minimumQueryHint":
    "라이브러리와 메타데이터를 검색하려면 2자 이상 입력하세요.",
  "search.minimumQueryHintNoLibrary":
    "메타데이터를 검색하려면 2자 이상 입력하세요.",
  "search.noCatalogMatches": "관리 중인 카탈로그 매치가 아직 없습니다.",
  "search.noMetadataMatches": "이 섹션에서 아직 메타데이터 매치가 없습니다.",
  "search.alreadyCataloged": "이미 카탈로그에 있음",
  "search.cataloged": "카탈로그됨",
  "search.unavailable": "사용할 수 없음",
  "search.configureAdd": "추가 옵션 설정",
  "search.request": "요청",
  "search.requesting": "요청 중…",
  "search.addConfigLibrary": "라이브러리",
  "search.addConfigQualityProfile": "품질 프로필",
  "search.addConfigRootFolder": "루트 폴더",
  "search.addConfigSeasonFolder": "시즌 폴더",
  "search.addConfigMonitorType": "모니터 유형",
  "search.addConfigNoQualityProfiles": "품질 프로필이 설정되지 않았습니다.",
  "search.seasonFolder.enabled": "활성화",
  "search.seasonFolder.disabled": "비활성화",
  "search.monitorType.monitored": "모니터링됨",
  "search.monitorType.unmonitored": "모니터링되지 않음",
  "search.monitorType.futureEpisodes": "향후 에피소드",
  "search.monitorType.missingAndFutureEpisodes": "누락 + 향후 에피소드",
  "search.monitorType.allEpisodes": "모든 에피소드",
  "search.monitorType.none": "없음",
  "search.adding": "추가 중…",
  "search.facetMovie": "영화",
  "search.facetSeries": "Series",
  "search.facetAnime": "애니메이션",
  "search.metadataSearch": "메타데이터 검색",

  "toast.catalogAdded": "카탈로그에 추가됨",
  "toast.catalogAddedAutoSearch": "자동 검색이 대기열에 추가되었습니다.",
  "toast.viewInCatalog": "카탈로그에서 보기",

  "label.back": "뒤로",
  "label.copy": "복사",
  "label.copied": "복사됨",
  "label.dismiss": "닫기",
  "pwa.offline": "오프라인 상태입니다. 일부 기능을 사용할 수 없습니다.",
  "pwa.installApp": "Scryer 설치",
  "pwa.iosInstallHint":
    '공유 버튼을 누르고 "홈 화면에 추가"를 선택하여 설치하세요.',
  "title.addAndQueue": "타이틀 추가 및 대기열",
  "title.addToCatalog": "카탈로그에 추가",
  "title.name": "타이틀 이름",
  "title.namePlaceholder": "TVDB에서 제목으로 검색",
  "title.facet": "유형",
  "title.manageMovies": "영화 관리",
  "title.manageSeries": "시리즈 관리",
  "title.manageAnime": "애니메이션 관리",
  "title.monitored": "모니터링됨",
  "title.ended": "끝남",
  "title.continuing": "계속하다",
  "title.upcoming": "예정",
  "title.backToFacet": "{{facet}}로 돌아가기",
  "title.notFound": "제목을 찾을 수 없습니다.",
  "title.noPoster": "포스터 없음",
  "title.addedAt": "{{date}}에 추가됨",
  "title.monitorAction": "모니터링",
  "title.unmonitorAction": "모니터링 해제",
  "title.filterPlaceholder": "관리 중인 타이틀 필터",
  "title.loading": "데이터 없음",
  "title.noManaged": "이 섹션에 타이틀이 없습니다.",
  "title.statusTemplate": "{{count}}개 타이틀 로드됨.",
  "title.contextPanelTitle": "타이틀 세부 정보",
  "title.contextForYouTitle": "내 라이브러리 추천",
  "title.contextForYouTop": "인기",
  "title.contextForYouGenre": "{{genre}} 장르를 좋아한다면",
  "title.contextForYouEmptyTitle": "아직 추천이 없습니다",
  "title.contextForYouEmptyBody":
    "타이틀을 추가하거나 스캔하여 이 라이브러리 보기를 만드세요.",
  "title.topBilledCast": "주요 출연진",
  "title.dubCast": "더빙 성우진",
  "title.dubCastLanguage": "언어",
  "title.contextMoreLikeThis": "비슷한 타이틀",
  "title.contextAdded": "추가됨",
  "title.table.facet": "유형",
  "title.table.monitored": "모니터링됨",
  "title.table.qualityTier": "품질",
  "title.table.profile": "프로필",
  "title.table.episodes": "에피소드",
  "title.table.status": "상태",
  "title.table.size": "크기",
  "title.viewModeToggle": "보기 모드",
  "title.viewModeCompact": "컴팩트",
  "title.viewModePosterTable": "목록",
  "title.viewModePoster": "포스터 보기",
  "title.viewModeGraph": "그래프 보기",
  "libraryGraph.regionLabel": "라이브러리 그래프",
  "libraryGraph.resetView": "그래프 맞추기",
  "libraryGraph.clustersLabel": "클러스터",
  "libraryGraph.clusterAroundTitle": "{{title}} 주변",
  "libraryGraph.unplaced": "분류되지 않은 작품",
  "libraryGraph.collapsedCluster": "{{name}} ({{count}}개 작품)",
  "libraryGraph.linkedBy": "연결 이유",
  "libraryGraph.empty": "이 보기의 작품은 아직 라이브러리 그래프에 없습니다.",
  "libraryGraph.edgeKind.semantic": "비슷함",
  "libraryGraph.edgeKind.sequel": "속편",
  "libraryGraph.edgeKind.prequel": "프리퀄",
  "libraryGraph.edgeKind.coWatch": "함께 자주 시청됨",
  "libraryGraph.edgeKind.relation": "관련",
  "libraryGraph.edgeKind.affinity": "공통 관심사: {{label}}",
  "libraryGraph.edgeKind.sharedTaste": "공통 관심사",
  "libraryGraph.edgeKind.other": "연결됨",
  "libraryGraph.edgeKind.recommendation": "추천",
  "libraryGraph.notBuilt": "라이브러리 그래프가 아직 생성되지 않았습니다.",
  "discovery.refusal.neighborTargetKeyUnsupported":
    "이 작품은 더 이상 탐색할 수 없습니다.",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "이 작품은 이 라이브러리의 미디어 유형과 일치하지 않아 여기에서 탐색할 수 없습니다.",
  "libraryGraph.moreLikeThisEmpty": "아직 비슷한 작품이 없습니다.",
  "libraryGraph.backToOverview": "개요로 돌아가기",
  "libraryGraph.findingMoreLikeThis": "비슷한 작품을 찾는 중…",
  "libraryGraph.reason.recommendedBy": "{{sources}}에서 추천",
  "libraryGraph.reason.similarOn": "{{sources}}에서 비슷함",
  "libraryGraph.reason.shares": "공통점: {{terms}}",
  "libraryGraph.recommendationGroupsLabel": "추천 그룹",
  "libraryGraph.notInLibrary": "라이브러리에 없음",
  "libraryGraph.inLibrary": "라이브러리에 있음",
  "libraryGraph.focusedOutsideLibrary": "{{title}}, 라이브러리에 없음",
  "libraryGraph.trailLabel": "탐색함",
  "libraryGraph.canvasLabel":
    "라이브러리 그래프. 화살표 키로 클러스터 안의 작품 사이를 이동하고 Enter 키로 엽니다.",
  "title.seasonMonitored": "시즌 모니터링 중",
  "title.episodeMonitored": "에피소드 모니터링 중",
  "title.deleteFilesOnDisk": "디스크에서 파일 삭제",
  "title.seasonsAndEpisodes": "시즌 및 에피소드",
  "title.noTrackedSeasons": "이 작품에서는 아직 모니터링 중인 시즌이 없습니다.",
  "title.fetchingData": "데이터를 가져오는 중",
  "title.noFilesTracked": "추적 중인 파일이 없습니다.",
  "title.noFilesTrackedHint":
    "디스크에 있는 파일을 감지하려면 라이브러리 스캔을 실행하세요.",
  "title.configureRootFoldersHint":
    "이 라이브러리를 스캔하기 전에 패싯 설정에서 루트 데이터 폴더를 구성하세요.",
  "title.configureRootFoldersButton": "루트 데이터 폴더 구성",
  "title.descriptionUnavailable": "설명이 없습니다.",
  "title.canon": "정사",
  "title.mixed": "혼합",
  "title.specials": "스페셜",
  "title.seasonNumber": "시즌 {{number}}",
  "title.episodeRange": "에피소드 {{start}} - {{end}}",
  "title.episodeCountOne": "에피소드 {{count}}개",
  "title.episodeCountOther": "에피소드 {{count}}개",
  "title.noReleasesFound": "{{name}}에 대한 릴리스를 찾지 못했습니다.",
  "title.searchNeedsDownloadClientTitle":
    "검색에는 다운로드 클라이언트가 필요합니다",
  "title.searchNeedsDownloadClientDescription":
    "이 제목 페이지에서 검색 또는 대화형 검색을 사용하기 전에 다운로드 클라이언트를 하나 이상 구성하세요.",
  "title.searchNeedsDownloadClientAction": "다운로드 클라이언트 열기",
  "title.qualityProfile": "품질 프로필",
  "title.rootFolder": "루트 폴더",
  "title.defaultRootFolder": "기본값 ({{path}})",
  "title.inheritDefault": "기본값 상속",
  "title.monitoredSection": "모니터링 중인 {{facet}}",
  "title.searchReleasesAction": "Search Releases",
  "title.queueLatest": "최신 대기열",
  "search.addConfigRequiredAudio": "필수 오디오 언어",
  "search.addConfigPreferredAudio": "선호 오디오 언어",
  "search.addConfigAudioChoose": "언어 선택",
  "search.addConfigAudioRequireNone": "필수 없음",
  "title.preferredAudioLanguages": "선호 오디오 언어",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Scryer가 인식하지 못하는 오디오 언어입니다.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "자동 백업이 켜져 있는 동안에는 자동 백업 키를 지울 수 없습니다. 먼저 자동 백업을 끄세요.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "이 미디어 유형에는 기본 라이브러리가 없습니다.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "영화 기본 가용성은 announced, in_cinemas, released 중 하나여야 합니다.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "각 다운로드 클라이언트 라우팅 항목에는 다운로드 클라이언트를 지정해야 합니다.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "각 인덱서 라우팅 항목에는 인덱서를 지정해야 합니다.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "‘특별편 및 OVA 모니터링’은 애니메이션 라이브러리에서만 사용할 수 있습니다.",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "이 설정이 글로벌에서 상속하지 않을 때는 페르소나를 선택하세요.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "‘가져오기 시 .plexmatch 작성’은 시리즈와 애니메이션에서만 사용할 수 있습니다.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "‘가져오기 시 .plexmatch 작성’은 시리즈 및 애니메이션 라이브러리에서만 사용할 수 있습니다.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED": "품질 프로필이 필요합니다.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "이 설정이 글로벌에서 상속하지 않을 때는 품질 프로필을 선택하세요.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "이 제공자 유형을 지원하는 자막 플러그인이 설치되어 있지 않습니다.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "자막 제공자 설정은 올바른 JSON 객체여야 합니다.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "이 자막 제공자는 설정되어 있지 않습니다.",
  "lists.refusal.routeAudioLanguageUnknown":
    "경로의 오디오 언어를 Scryer가 인식하지 못합니다.",
  "requests.requestedAudioLanguages": "요청한 오디오 언어",
  "requests.requestedRequiredAudio": "필수: {{languages}}",
  "requests.requestedPreferredAudio": "선호: {{languages}}",
  "title.requiredAudioLanguages": "필수 오디오 언어",
  "title.originalAudioLanguagePerTitle": "원어(제목별)",
  "title.requiredAudioLanguagesFacetInfo":
    "이러한 언어는 이 패싯에 대한 릴리스 선택 및 가져오기 검증 중에 적용됩니다.",
  "title.fixMatchHeading": "메타데이터 일치 수정",
  "title.fixMatchAction": "경기 수정",
  "title.fixMatchDescriptionSeries":
    "이 타이틀에 대한 TVDB 일치를 복구합니다. 로컬 제목과 폴더 이름 지정은 동일하게 유지됩니다.",
  "title.fixMatchDialogTitle": "경기 수정",
  "title.fixMatchDialogDescription":
    "{{name}}에 대한 TVDB 일치를 복구합니다. 로컬 제목과 폴더 이름은 동일하게 유지됩니다. 시리즈와 애니메이션은 내부적으로 시즌과 에피소드를 재구성합니다.",
  "title.fixMatchUnnamed": "이 제목",
  "title.fixMatchSearchPlaceholder": "TVDB 타이틀 검색",
  "title.fixMatchCurrentTvdbId": "현재 TVDB ID",
  "title.fixMatchCurrentTvdbNone": "없음",
  "title.fixMatchSearching": "메타데이터 검색 중…",
  "title.fixMatchNoResults": "일치하는 메타데이터가 없습니다.",
  "title.fixMatchSelected": "선택된",
  "title.fixMatchChoose": "선택하다",
  "title.fixMatchApplying": "경기 수정 중…",
  "title.fixMatchApply": "일치 적용",
  "title.fixMatchSearchFailed": "메타데이터를 검색하지 못했습니다.",
  "title.fixMatchApplyFailed": "제목 일치를 수정하지 못했습니다.",
  "title.changeFolderHeading": "폴더 변경",
  "title.changeFolderDescription":
    "이 제목이 소유한 기존 폴더를 수정합니다. 파일은 이동되지 않습니다.",
  "title.changeFolderAction": "폴더 변경",
  "title.changeFolderDialogTitle": "폴더 변경",
  "title.changeFolderDialogDescription":
    "{{name}}에 해당하는 폴더를 선택하세요. Scryer가 소유권을 다시 지정하고 폴더를 다시 검사합니다. 파일은 이동되지 않습니다.",
  "title.changeFolderLibrary": "라이브러리",
  "title.changeFolderCurrentFolder": "현재 폴더",
  "title.changeFolderCurrentFolderUnknown": "폴더를 선택하면 표시됩니다",
  "title.changeFolderCurrentRoot": "현재 루트",
  "title.changeFolderCurrentRootUnknown": "알 수 없음",
  "title.changeFolderRootLabel": "루트",
  "title.changeFolderRootScopeHelp":
    "이 제목이 속한 라이브러리의 루트 안에 있는 폴더만 선택할 수 있습니다.",
  "title.changeFolderNoRoots":
    "이 제목의 라이브러리에는 탐색할 루트가 없습니다.",
  "title.changeFolderBrowseLoading": "폴더를 불러오는 중…",
  "title.changeFolderBrowseEmpty": "여기에는 하위 폴더가 없습니다.",
  "title.changeFolderBrowseFailed": "폴더 목록을 가져오지 못했습니다.",
  "title.changeFolderUp": "한 단계 위로",
  "title.changeFolderOpen": "열기",
  "title.changeFolderSelectPrompt":
    "변경 내용을 미리 보려면 폴더를 선택하세요.",
  "title.changeFolderPreviewLoading": "선택한 폴더를 확인하는 중…",
  "title.changeFolderPreviewFailed": "폴더 변경 미리보기에 실패했습니다.",
  "title.changeFolderSelectedFolder": "선택한 폴더",
  "title.changeFolderOwnershipUnowned": "이 폴더를 소유한 제목이 없습니다.",
  "title.changeFolderOwnershipThisTitle":
    "이 제목이 이미 이 폴더를 소유하고 있습니다.",
  "title.changeFolderOwnershipAnother": "{{name}}이(가) 이 폴더를 소유합니다.",
  "title.changeFolderNoOpHelp":
    "아무것도 제출되지 않습니다. 다른 폴더를 선택하거나 이 창을 닫으세요.",
  "title.changeFolderTrackedMediaCurrent": "현재 폴더의 추적 미디어: {{count}}",
  "title.changeFolderTrackedMediaSelected":
    "선택한 폴더의 추적 미디어: {{count}}",
  "title.changeFolderNoFilesMoved":
    "파일은 이동되지 않습니다. 폴더 일치와 그로부터 파생된 미디어 연결만 변경됩니다.",
  "title.changeFolderConflictHeading":
    "이 폴더는 이미 다른 제목에 속해 있습니다",
  "title.changeFolderChooseResolution":
    "계속하려면 '폴더 교환' 또는 '폴더 가져오기'를 선택하세요.",
  "title.changeFolderSwapAction": "폴더 교환",
  "title.changeFolderSwapExplanation":
    "{{owner}}이(가) 이 제목의 현재 폴더를 가져가고, 이 제목은 {{folder}}을(를) 가져갑니다. 두 제목 모두 다시 검사됩니다.",
  "title.changeFolderTakeOverAction": "폴더 가져오기",
  "title.changeFolderTakeOverExplanation":
    "이 제목이 {{folder}}을(를) 가져갑니다. {{owner}}은(는) 폴더가 없어져 일치하지 않는 상태가 되며 보류 중인 가져오기에서 복구해야 합니다.",
  "title.changeFolderConfirm": "폴더 변경",
  "title.changeFolderApplying": "폴더를 변경하는 중…",
  "title.changeFolderApplyFailed": "폴더 일치를 변경하지 못했습니다.",
  "title.changeFolderOutcomeAssigned":
    "{{name}}이(가) 이제 {{folder}}을(를) 소유합니다.",
  "title.changeFolderOutcomeSwapped":
    "{{name}}과(와) {{other}}이(가) 폴더를 교환했습니다.",
  "title.changeFolderOutcomeAlreadyOwned":
    "{{name}}이(가) 이미 해당 폴더를 소유하고 있어 변경된 사항이 없습니다.",
  "title.changeFolderDetachedMedia":
    "미디어 연결 {{count}}건이 해제되었습니다.",
  "title.changeFolderScanSummary":
    "검사: 검사 {{scanned}} • 일치 {{matched}} • 가져옴 {{imported}} • 미일치 {{unmatched}}",
  "title.changeFolderDisplacedNote":
    "{{name}}이(가) {{folder}}을(를) 잃고 이제 일치하지 않는 상태입니다. 보류 중인 가져오기에서 복구하세요. '사용자가 폴더 소유권을 변경함' 사유로 표시됩니다.",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "사용자가 폴더 소유권을 변경함",
  "pendingImports.folderOwnershipChangedHelp":
    "이 폴더가 다른 제목에 할당되어 이 제목에는 폴더가 없습니다. 제목을 열고 폴더 변경으로 올바른 폴더를 지정하거나, 무시를 사용해 이 항목을 숨기세요.",
  "pendingImports.title": "보류 중인 수입품",
  "pendingImports.description":
    "올바른 메타데이터 일치를 선택하여 {{facet}}에 대한 일치하지 않는 디스크 항목을 해결하세요.",
  "pendingImports.loading": "대기 중인 가져오기 로드 중…",
  "pendingImports.loadFailed": "대기 중인 가져오기를 로드하지 못했습니다.",
  "pendingImports.empty": "이 속성에 대해 보류 중인 가져오기가 없습니다.",
  "pendingImports.path": "경로",
  "pendingImports.searchPlaceholder": "메타데이터 제목 검색",
  "pendingImports.searching": "메타데이터 검색 중…",
  "pendingImports.searchFailed": "메타데이터를 검색하지 못했습니다.",
  "pendingImports.noSearchResults": "일치하는 메타데이터가 없습니다.",
  "pendingImports.searchAction": "검색 및 일치",
  "pendingImports.match": "일치",
  "pendingImports.resolveSuccess":
    "{{name}}에 대한 가져오기 보류 문제가 해결되었습니다.",
  "pendingImports.resolveFailed": "보류 중인 가져오기를 해결하지 못했습니다.",
  "pendingImports.prev": "이전의",
  "pendingImports.next": "다음",
  "pendingImports.pageRange": "{{start}}~{{end}} / {{total}}",
  "tvdb.searchResults": "TVDB 검색 결과",
  "tvdb.searchPrompt": "위에 제목을 입력하여 TVDB를 검색하세요.",
  "tvdb.searchByTvdb": "TVDB 검색",
  "nzb.searchResultsFor": "{{name}}에 대한 NZB 결과",
  "nzb.audioLanguagePreferred": "선호 언어",
  "nzb.audioLanguagePreferredRank": "선호 언어 #{{rank}}",
  "nzb.audioLanguageNotPreferred": "선호 언어 없음",
  "nzb.audioLanguageOptionalHits": "선택 +{{count}}",
  "nzb.audioLanguageHint": "오디오 언어 선호 설정에 따른 이 릴리스의 순위",
  "nzb.noResultsYet": "아직 릴리스 매치가 없습니다.",
  "nzb.searchFailed": "릴리스 검색에 실패했습니다.",
  "nzb.queue": "대기열",
  "nzb.queueAdditionalFile": "추가 파일로 대기열에 추가",
  "nzb.noConsideredResults": "품질 프로필을 통과한 릴리스가 없습니다.",
  "nzb.showScoringLog": "스코어링 로그 보기",
  "nzb.hideScoringLog": "스코어링 로그 숨기기",
  "nzb.score": "점수",
  "nzb.size": "크기",
  "nzb.scoringLog": "스코어링 로그",
  "nzb.total": "합계",
  "media.posterAlt": "{{name}} 포스터",
  "activity.history": "기록",
  "activity.scryerSubmitted": "Scryer가 제출함",
  "queue.title": "제목",
  "queue.client": "클라이언트",
  "queue.status": "상태",
  "queue.source": "소스",
  "queue.progress": "진행률",
  "queue.size": "크기",
  "queue.state.queued": "대기 중",
  "queue.state.downloading": "다운로드 중",
  "queue.state.verifying": "검증 중",
  "queue.state.repairing": "복구 중",
  "queue.state.extracting": "압축 해제 중",
  "queue.state.postProcessing": "후처리 중",
  "queue.state.paused": "일시 중지",
  "queue.state.completed": "완료됨",
  "queue.state.importing": "Importing",
  "queue.state.importPending": "가져오기 대기 중",
  "queue.state.importBlocked": "가져오기가 차단되었습니다.",
  "queue.state.failed": "실패",
  "queue.state.unknown": "알 수 없음",
  "queue.manualImport": "수동 가져오기",
  "queue.manualImporting": "대기열에 추가 중…",
  "queue.transfer.copying": "Copying",
  "queue.transfer.extracting": "Extracting",
  "queue.transfer.finalizing": "Finalizing",
  "queue.manualImportQueued": "수동 가져오기가 대기열에 추가되었습니다.",
  "queue.manualImportFailed": "수동 가져오기에 실패했습니다.",
  "queue.manualImportMultipleEpisodes": "이 파일에 여러 에피소드",
  "queue.manualImportMultipleEpisodesLabel": "이 파일에 여러 에피소드 지정",
  "queue.manualImportApplySuggestions": "모두에 제안 적용",
  "queue.manualImportApplySuggestionsSelected": "선택 항목에 제안 적용",
  "queue.manualImportSelectAll": "모두 선택",
  "queue.manualImportSelectNone": "선택 해제",
  "queue.manualImportSelectInvert": "선택 반전",
  "queue.manualImportSelectMatching": "일치 항목 선택",
  "queue.manualImportSelectMatchingLabel": "파일 이름에 포함…",
  "queue.manualImportSelectedCount": "{{count}}개 선택됨",
  "queue.manualImportSkipSelected": "선택 항목 건너뛰기",
  "queue.manualImportAssignSelected": "선택 항목에 대상 지정…",
  "queue.manualImportVerdict.UPGRADE": "업그레이드",
  "queue.manualImportVerdict.EQUAL": "동일한 품질",
  "queue.manualImportVerdict.DOWNGRADE": "다운그레이드",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "새 파일",
  "queue.manualImportVerdictEstimated": "추정",
  "queue.removeFailed": "제거 실패",
  "queue.manualImportTooltip":
    "수동 가져오기는 주의가 필요한 대기열 항목에서 사용할 수 있습니다.",
  "queue.releaseTitle": "릴리스",
  "queue.blockReason": "차단 사유",
  "queue.blockReasonFallbackUnassigned":
    "자동 가져오기가 라이브러리 제목을 식별하지 못했습니다. 계속하려면 제목을 지정하세요.",
  "queue.blockReasonFallbackEpisodic":
    "자동 가져오기가 시즌과 에피소드를 고유하게 매핑하지 못했습니다. 수동 가져오기를 열고 올바른 시즌과 에피소드를 지정하세요.",
  "queue.blockReasonFallbackReview":
    "자동 가져오기에 운영자 검토가 필요합니다. 수동 가져오기를 열고 파일 매핑을 확인하세요.",
  "queue.errorCode": "오류 코드",
  "queue.showDetails": "세부 정보 표시",
  "queue.hideDetails": "세부 정보 숨기기",
  "queue.assignTitle": "제목 지정",
  "queue.reassignTitle": "제목 변경",
  "queue.assignTitleTitle": "다운로드 제목 할당",
  "queue.assignTitleDescription":
    "차단된 다운로드가 속한 라이브러리 제목을 선택하세요. Scryer는 할당 후 가져오기를 다시 확인합니다.",
  "queue.assignTitlePlaceholder": "제목 검색…",
  "queue.assignTitleResults": "일치하는 제목",
  "queue.assignTitleEmpty": "일치하는 제목이 없습니다.",
  "queue.assignTitleQueued": "제목이 지정되었습니다. 가져오기가 재평가됩니다.",
  "queue.assignTitleFailed": "제목을 할당하지 못했습니다.",
  "queue.assignTitleBeforeImport":
    "수동 가져오기를 시작하기 전에 제목을 지정하세요.",
  "queue.ignore": "무시하다",
  "queue.ignoreSuccess": "다운로드가 무시되었습니다.",
  "queue.ignoreFailed": "다운로드를 무시하지 못했습니다.",
  "queue.releaseHeldSources": "보류된 소스 해제",
  "queue.releaseHeldSourcesConfirmTitle": "보류된 소스를 해제할까요?",
  "queue.releaseHeldSourcesConfirmDescription":
    "{{client}}의 {{download}} 가져오기는 완료되었지만 소스는 아직 보류 중입니다. 해제하면 이 다운로드의 모든 가져오기에 대한 보류가 풀립니다. 임시 압축 해제 폴더는 그 안의 모든 동영상을 가져왔고 다른 곳에서 사용하지 않을 때만 삭제됩니다.",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}}은(는) 완료된 다운로드를 제거하도록 설정되어 있습니다. Scryer가 가져오기를 확인하면 이 다운로드와 파일이 다운로드 클라이언트에서 제거됩니다.",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}}은(는) 완료된 다운로드를 유지하도록 설정되어 있으므로 이 다운로드는 다운로드 클라이언트에 남습니다.",
  "queue.releaseHeldSourcesSuccess": "보류된 소스를 해제했습니다.",
  "queue.releaseHeldSourcesFailed": "보류된 소스를 해제하지 못했습니다.",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "아직 확인이 필요한 자막 때문에 소스를 보류하고 있습니다. 해제하면 대기를 멈추고 경고를 지웁니다.",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "이 가져오기로 대체된 파일의 제거가 끝나지 않아 소스를 보류하고 있습니다.",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "이 다운로드의 압축 해제에 실패했으며, 압축이 풀리지 않은 아카이브는 가져온 적이 없습니다. 해제해도 예상된 모든 파일을 가져온 것이 증명된 경우에만 다운로드가 가져옴으로 표시되어 다운로드 클라이언트가 제거할 수 있습니다. 가져온 적이 없는 항목은 다운로드와 함께 제거됩니다.",
  "queue.releaseHeldSourcesReasonUnknown":
    "이 소스가 보류된 이유에 대한 기록이 없습니다. 해제해도 예상된 모든 파일을 가져온 것이 증명된 경우에만 다운로드가 가져옴으로 표시되어 다운로드 클라이언트가 제거할 수 있습니다. 이 다운로드에서 가져온 적이 없는 항목은 다운로드와 함께 제거됩니다.",
  "queue.releaseHeldSourcesTitles": "이 해제에 포함된 항목: {{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}}은(는) 시딩 요건을 충족한 완료된 다운로드를 제거합니다. Scryer가 가져오기를 확인하면 시딩이 끝날 때 이 다운로드와 파일이 제거됩니다.",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "해제 후 {{client}}이(가) 이 다운로드를 어떻게 처리할지 확인할 수 없습니다.",
  "queue.releaseHeldSourcesAwaitingImport":
    "보류된 소스를 해제했습니다. 다운로드를 모두 가져오지 못해 가져오기로 되돌렸으며 아무것도 제거하지 않았습니다.",
  "queue.releaseHeldSourcesNotSettled":
    "보류된 소스를 해제했지만 다운로드를 업데이트하지 못했습니다. 완료하려면 다시 해제하세요.",
  "queue.releaseHeldSourcesUnproven":
    "보류된 소스를 해제했지만 다운로드의 모든 파일을 가져왔다는 증거가 없어 가져옴으로 표시하지 않았고 아무것도 정리하지 않았습니다. 나머지를 가져오거나 직접 제거하세요.",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "보류된 소스를 해제했지만 다운로드가 확정되지 않았으며 아무것도 정리되지 않았습니다.",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "일부 임시 압축 해제 폴더를 유지했습니다: {{reasons}}.",
  "queue.releaseHeldSourcesPreservedNotOwned": "소유권을 확인할 수 없음",
  "queue.releaseHeldSourcesPreservedUnsafe":
    "예상치 못하거나 읽을 수 없는 내용",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo":
    "가져오지 않은 동영상이 있음",
  "queue.releaseHeldSourcesPreservedInUse": "다른 가져오기에서 아직 필요함",
  "queue.releaseHeldSourcesPreservedUnverified": "가져온 파일을 확인할 수 없음",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "제거 실패",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "다운로드 가져오기가 확인되지 않았습니다",
  "queue.releaseHeldSourcesPreservedLookupIncomplete":
    "모든 폴더를 확인할 수 없음",
  "queue.pause": "일시 중지",
  "queue.pauseSuccess": "다운로드가 일시 중지되었습니다.",
  "queue.pauseFailed": "다운로드 일시 중지 실패.",
  "queue.resume": "재개",
  "queue.resumeSuccess": "다운로드가 재개되었습니다.",
  "queue.resumeFailed": "다운로드 재개 실패.",
  "queue.deleting": "삭제 중…",
  "queue.deleteQueued": "제거가 대기열에 추가되었습니다.",
  "queue.deleteFailed": "다운로드 삭제 실패.",
  "queue.deleteConfirmTitle": "다운로드 제거",
  "queue.deleteConfirmDescription":
    "이 다운로드를 대기열에서 제거하시겠습니까? 이 작업은 되돌릴 수 없습니다.",
  "queue.manualUnavailableForResult":
    "이 결과는 수동 대기열 추가를 지원하지 않습니다.",
  "importHistory.retry": "가져오기 재시도",
  "importHistory.retryHelp":
    "이미 다운로드한 파일을 현재 할당 및 품질 프로필로 다시 평가합니다. 다시 다운로드하지 않습니다.",
  "importHistory.retryWithPassword": "비밀번호로 가져오기 재시도",
  "importHistory.passwordRequired": "비밀번호 필요",
  "importHistory.passwordPlaceholder": "아카이브 비밀번호",
  "importHistory.retrySuccess": "가져오기 재시도가 시작되었습니다",
  "system.title": "시스템 상태",
  "system.diagnosticsBundle.download": "진단 번들 다운로드",
  "system.diagnosticsBundle.preparing": "진단 준비 중…",
  "system.diagnosticsBundle.helper":
    "로그, 메트릭, 설정 요약을 관리자에게 보낼 하나의 파일로 묶습니다. 번들은 최선을 다해 정리되므로 Discord 티켓으로는 안전하게 공유할 수 있지만, GitHub 이슈나 Discord 공개 채널에 공유하는 것은 권장하지 않습니다.",
  "system.diagnosticsBundle.failed": "진단 번들을 다운로드하지 못했습니다.",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "진단을 다운로드하려면 다시 로그인하세요.",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "진단을 다운로드하려면 시스템 설정 권한이 필요합니다.",
  "system.diagnosticsBundle.refusal.failed":
    "진단 번들을 만들 수 없습니다. 자세한 내용은 서버 로그를 확인하세요.",
  "system.jobsTitle": "채용 정보",
  "system.loaded": "시스템 상태 로드됨.",
  "system.notReady": "서비스가 준비되지 않았습니다.",
  "system.serviceReady": "서비스 준비됨",
  "system.monitoredTitlesLabel": "모니터링 중인 타이틀",
  "system.dbPathLabel": "DB 경로",
  "system.totalTitlesLabel": "전체 타이틀",
  "system.usersLabel": "사용자",
  "system.facetLabel": "유형",
  "system.recentEventSample": "최근 이벤트 샘플",
  "system.sourcesTitle": "데이터 소스",
  "system.sourcesSupport":
    "이러한 서비스가 라이브러리 운영에 도움이 된다면, 가능하시다면 기부를 통해 지원을 고려해 주세요.",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "등록된 사용자",
  "settings.createUser": "사용자 생성",
  "settings.username": "사용자명",
  "settings.password": "비밀번호",
  "settings.permissions": "권한",
  "settings.noUsers": "로드된 사용자가 없습니다.",
  "settings.apiKey": "API 키",
  "settings.existingIndexers": "기존 인덱서",
  "settings.indexerProvider": "제공자",
  "settings.indexerInteractiveSearch": "수동 검색",
  "settings.indexerAutoSearch": "자동",
  "settings.indexerStatus": "상태",
  "settings.indexerDisabledUntil": "백오프 {{time}}",
  "settings.indexerCoolingDownUntil": "대기 중 · {{time}} 재개",
  "settings.indexerCoolingDownHelp":
    "인덱서가 Scryer에 속도를 늦춰 달라고 요청했습니다. 검색은 자동으로 재개됩니다.",
  "settings.indexerLastError": "오류 {{time}}",
  "settings.indexerLastSearched": "검색 {{time}}",
  "settings.indexerNoActivity": "활동 없음",
  "settings.indexerUpdate": "인덱서 업데이트",
  "settings.indexerCreate": "인덱서 생성",
  "settings.indexerFilterPlaceholder": "제공자 유형으로 필터",
  "settings.noIndexersFound": "인덱서를 찾을 수 없습니다.",
  "settings.indexerConfig": "플러그인 설정",
  "settings.indexerDynamicFieldsLoading": "이 선택에 대한 필드를 불러오는 중…",
  "settings.indexerDynamicFieldsError":
    "이 선택에 대한 필드를 불러오지 못했습니다: {{error}}",
  "settings.indexerLoginChallengeLoading": "로그인 이미지를 불러오는 중…",
  "settings.indexerLoginChallengeImageAlt": "로그인 이미지",
  "settings.indexerLoginChallengeError":
    "로그인 이미지를 불러오지 못했습니다: {{error}}",
  "settings.indexerLoginChallengeRefresh": "새 이미지",
  "settings.indexerLoginChallengeRefusal.malformed":
    "플러그인의 로그인 이미지를 읽을 수 없습니다.",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "이 인덱서는 Scryer가 표시할 수 없는 종류의 로그인 확인을 요구합니다.",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "로그인 이미지가 Scryer가 표시하지 않는 형식입니다.",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "로그인 이미지가 너무 커서 표시할 수 없습니다.",
  "settings.rules": "커스텀 규칙",
  "settings.noRulesFound": "커스텀 규칙이 설정되지 않았습니다.",
  "settings.trashPacksTitle": "TRaSH Guides 로케일 팩",
  "settings.trashPacksHelp":
    "TRaSH Guides에서 파생된 점수 전용 팩입니다. 기본적으로 비활성화되어 있습니다. 활성화된 팩은 조건이 일치하는 모든 항목에 적용되며, 태그 필터를 설정하면 팩의 로케일 조건 또는 지정한 태그와 일치하는 항목으로 좁혀집니다.",
  "settings.trashPackFrenchConflict":
    "“{{name}}”이(가) 이미 활성화되어 있습니다. 다른 프랑스어 팩을 활성화하기 전에 비활성화하세요.",
  "settings.ruleCreate": "규칙 생성",
  "settings.ruleUpdate": "규칙 업데이트",
  "settings.ruleDescription": "설명",
  "settings.ruleRegoSource": "Rego 소스",
  "settings.ruleAppliedFacets": "적용 유형",
  "settings.ruleAppliedFacetsHelp": "비워두면 모든 미디어 유형에 적용됩니다.",
  "settings.ruleValidating": "검증 중…",
  "settings.ruleValid": "규칙이 유효합니다.",
  "settings.ruleValidationRequired": "이름과 Rego 소스는 필수입니다.",
  "settings.ruleLibrary": "규칙 라이브러리",
  "settings.ruleLibraryDescription":
    "클릭 한 번으로 추가할 수 있는 기본 제공 규칙입니다. 템플릿을 선택하여 편집기에 반영하세요.",
  "settings.ruleLibraryAll": "전체",
  "settings.ruleLibraryCommunityEmpty":
    "사용 가능한 커뮤니티 규칙 팩이 없습니다. 새 팩이 있는지 확인하려면 플러그인 레지스트리를 새로 고치세요.",
  "settings.subtitles": "자막",
  "settings.sub.languages": "자막 언어",
  "settings.sub.languagePickerAriaLabel": "자막 언어 선택",
  "settings.sub.languagePickerSelect": "언어 선택...",
  "settings.sub.languagePickerSearch": "언어 검색...",
  "settings.sub.languagePickerEmpty": "언어를 찾을 수 없습니다.",
  "settings.sub.languagePickerRemove": "{{language}} 제거",
  "settings.sub.hiPreference": "청각 장애",
  "settings.sub.forcedOnly": "강제 자막만",
  "settings.sub.minScoreSeries": "시리즈 최소 매칭 점수",
  "settings.sub.minScoreMovie": "영화 최소 매칭 점수",
  "settings.sub.minScoreHelp":
    "이 점수 미만의 자막은 건너뜁니다. 시리즈는 에피소드 단위 매칭이 정확해야 하므로 더 높은 임계값이 필요합니다.",
  "settings.sub.searchInterval": "검색 간격(시간)",
  "settings.sub.autoDownload": "가져오기 시 자동 다운로드",
  "settings.sub.excludeAi": "AI 번역 자막 제외",
  "settings.sub.excludeMachine": "기계 번역된 자막 제외",
  "settings.sub.syncEnabled": "자막 타이밍 자동 보정",
  "settings.sub.syncEnabledHelp":
    "오디오 분석을 사용하여 다운로드한 자막의 타이밍 오차를 보정합니다.",
  "settings.sub.syncThresholdSeries": "이 점수 이하에서는 자동 수정(시리즈)",
  "settings.sub.syncThresholdMovie": "이 점수 이하에서는 자동 수정(영화)",
  "settings.sub.syncThresholdHelp":
    "점수가 낮은 자막에는 타이밍 문제가 있을 가능성이 더 높습니다. 이 점수 이상의 자막은 시기적절한 것으로 간주됩니다.",
  "settings.sub.syncMaxOffset": "최대 수정(초)",
  "settings.sub.syncMaxOffsetHelp":
    "이미 충분히 가까운 자막이 손상되는 것을 방지하려면 이 값보다 큰 타이밍 변경을 건너뜁니다.",
  "settings.postProcessing": "후처리",
  "settings.pp.title": "후처리 스크립트",
  "settings.pp.description":
    "미디어를 가져온 후 스크립트가 자동으로 실행됩니다. 차단 스크립트는 우선순위에 따라 실행됩니다. Fire-and-forget 스크립트는 가져오기 파이프라인을 지연시키지 않고 병렬로 실행됩니다.",
  "settings.pp.noScripts": "구성된 사후 처리 스크립트가 없습니다.",
  "settings.pp.name": "스크립트 이름",
  "settings.pp.namePlaceholder": "예를 들어 Plex에 알림",
  "settings.pp.descriptionLabel": "설명",
  "settings.pp.descriptionPlaceholder": "이 스크립트는 무엇을 합니까?",
  "settings.pp.scriptType": "스크립트 유형",
  "settings.pp.filePath": "파일 경로",
  "settings.pp.filePathHelp": "서버에서 실행 가능한 스크립트의 경로입니다.",
  "settings.pp.blocking": "블로킹",
  "settings.pp.fireAndForget": "화재 및 잊어 버리기",
  "settings.pp.executionMode": "실행 모드",
  "settings.pp.timeout": "시간 초과(초)",
  "settings.pp.timeoutLabel": "시간 초과",
  "settings.pp.priority": "우선순위",
  "settings.pp.priorityHelp": "낮은 숫자가 먼저 실행됩니다.",
  "settings.pp.facets": "적용 대상",
  "settings.pp.debug": "스크립트 출력 캡처",
  "settings.pp.runHistory": "실행 기록",
  "settings.pp.noRuns": "아직 처형이 없습니다.",
  "settings.pp.outputNotCaptured":
    "출력이 캡처되지 않았습니다. 출력을 보려면 이 스크립트에서 디버그 모드를 활성화하세요.",
  "settings.pp.envHeading": "환경 변수",
  "settings.pp.created": "스크립트가 생성되었습니다.",
  "settings.pp.updated": "스크립트가 업데이트되었습니다.",
  "settings.pp.deleted": "스크립트가 삭제되었습니다.",
  "settings.pp.toggled": "스크립트 {{state}}.",
  "settings.plugins": "플러그인",
  "settings.scripts": "스크립트",
  "settings.pluginsRefresh": "레지스트리 새로고침",
  "settings.pluginAutoUpdateEnabled": "플러그인 패치 자동 업데이트",
  "settings.pluginAutoUpdateEnabledHelp":
    "활성화하면 예약된 「Plugin Catalog Refresh」 작업(수동 실행 포함)이 공식 플러그인을 최신 패치 버전으로 업데이트하고(예: 1.0.1 → 1.0.2), 설치된 버전의 최적화 빌드가 있으면 함께 설치합니다. 마이너 및 메이저 버전은 운영자가 직접 관리합니다.",
  "settings.host": "호스트",
  "settings.port": "포트",
  "settings.baseUrl": "기본 URL",
  "settings.pluginsInstalled": "설치됨",
  "settings.pluginsAvailable": "사용 가능",
  "settings.pluginsNoInstalled": "설치된 플러그인이 없습니다.",
  "settings.pluginsNoAvailable": "현재 필터에 일치하는 플러그인이 없습니다.",
  "settings.pluginsNoPlugins":
    "플러그인을 찾을 수 없습니다. 레지스트리를 새로고침하여 사용 가능한 플러그인을 확인하세요.",
  "settings.pluginAllCategories": "모든 카테고리",
  "settings.pluginCategoryIndexer": "인덱서",
  "settings.pluginCategoryUsenetIndexer": "유즈넷 인덱서",
  "settings.pluginCategoryTorrentIndexer": "토렌트 인덱서",
  "settings.pluginCategoryDownloadClient": "다운로드 클라이언트",
  "settings.pluginCategoryArchiveExtractor": "아카이브 추출",
  "settings.pluginCategoryNotification": "알림",
  "settings.pluginCategorySubtitleProvider": "자막 제공자",
  "settings.pluginOfficialOnly": "공식만",
  "settings.pluginInstall": "설치",
  "settings.pluginInstalling": "설치 중…",
  "settings.pluginUninstall": "제거",
  "settings.pluginRevertToBundled": "내장 버전으로 되돌리기",
  "settings.pluginRevert": "되돌리기",
  "settings.pluginUninstallWarning":
    "이 플러그인을 제거하면 모든 설정이 영구적으로 삭제됩니다. 설정을 유지하려면 대신 플러그인을 비활성화하세요.",
  "settings.pluginRevertToBundledWarning":
    "이 작업은 '{{name}}'의 다운로드된 재정의를 제거하고 내장 플러그인으로 되돌립니다.",
  "settings.pluginBuiltin": "내장",
  "settings.pluginInstalled": "설치됨",
  "settings.pluginOfficial": "공식",
  "settings.pluginOverride": "재정의",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "업데이트: v{{version}}",
  "settings.pluginUpgrade": "v{{version}}으로 업그레이드",
  "settings.pluginOptimizedBuildAvailable": "최적화된 빌드 사용 가능",
  "settings.pluginInstallOptimizedBuild": "최적화된 빌드 설치",
  "status.pluginInstalled": "'{{name}}' 플러그인이 설치되었습니다.",
  "status.pluginInstallFailedWithReason":
    "Failed to install plugin '{{name}}': {{reason}}",
  "status.pluginRevertedToBundled":
    "'{{name}}' 플러그인이 내장 버전으로 되돌아갔습니다.",
  "status.pluginUninstalled": "'{{name}}' 플러그인이 제거되었습니다.",
  "status.pluginUpgraded":
    "'{{name}}' 플러그인이 v{{version}}으로 업그레이드되었습니다.",
  "status.pluginAutoUpdateSettingsSaved":
    "플러그인 자동 업데이트 설정이 저장되었습니다.",
  "status.pluginToggled": "'{{name}}' 플러그인이 {{state}}되었습니다.",
  "form.indexerNamePlaceholder": "내 Newznab 인덱서",
  "form.providerTypePlaceholder": "제공자 유형",
  "form.apiKeyInputPlaceholder": "API 키",
  "form.apiKeyStoredPlaceholder": "저장됨 (유지하려면 비워두세요)",
  "form.usernamePlaceholder": "사용자명",
  "form.passwordPlaceholder": "비밀번호",
  "form.newPasswordPlaceholder": "새 비밀번호",
  "form.indexerValidation": "이름, 제공자 유형, 기본 URL은 필수입니다.",
  "qualityProfile.noProfilesFound": "프로필을 찾을 수 없습니다.",
  "qualityProfile.editProfile": "품질 프로필 편집",
  "qualityProfile.profileNameLabel": "프로필 이름",
  "qualityProfile.qualityTiersAndArchival": "품질 티어 및 보관 품질",
  "qualityProfile.noQualityTiersSelected": "품질 티어가 선택되지 않았습니다.",
  "qualityProfile.removeQualityTier": "{{value}} 품질 티어 제거",
  "qualityProfile.addQualityTier": "{{value}}을(를) 선택에 추가",
  "qualityProfile.availableQualityTiers": "사용 가능한 품질 티어",
  "qualityProfile.allQualityTiersSelected": "모든 품질 티어가 선택되었습니다.",
  "qualityProfile.archivalQuality": "보관 품질",
  "qualityProfile.archivalQualityInfo":
    "장기 보존을 위한 품질 수준입니다. Scryer는 아직 보관 품질이 없으면 먼저 더 높은 품질을 다운로드한 다음, 보관 품질 릴리스가 발견되면 나중에 교체할 수 있습니다.",
  "qualityProfile.qualityTiers": "품질 티어",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "HDR 허용",
  "qualityProfile.detectedHdrAllowedInfo":
    "HDR로 감지된 릴리스를 허용합니다 (HDR10, HLG, Dolby Vision 등). 참고: 많은 릴리스 이름에 HDR이 명시적으로 포함되지 않아 HDR 릴리스를 완전히 걸러내지 못할 수 있습니다.",
  "qualityProfile.allowUnknownQuality": "알 수 없는 품질 허용",
  "qualityProfile.allowUnknownQualityInfo":
    "파서 규칙으로 품질을 식별할 수 없는 릴리스를 허용합니다. 비정상적인 인코드에 도움이 될 수 있지만 낮은 신뢰도의 매치를 허용할 수 있습니다.",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "Dolby Vision 릴리스를 허용합니다. 일부 디스플레이는 Dolby Vision 콘텐츠를 올바르게 렌더링하지 못하므로 모든 사용자에게 적합하지 않을 수 있습니다.",
  "qualityProfile.preferRemux": "Remux 선호",
  "qualityProfile.preferRemuxInfo":
    "Remux는 물리적 미디어의 전체 품질 복사본입니다. 주로 Audiophile 페르소나에서 유용합니다.",
  "qualityProfile.allowBdDisk": "BD 디스크",
  "qualityProfile.allowBdDiskInfo":
    "BD/디스크 이미지 릴리스 (ISO/블루레이 디스크 형태)가 프로필을 통과하도록 허용합니다.",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "업그레이드 허용",
  "qualityProfile.allowUpgradesInfo":
    "관리 중인 파일을 더 나은 매치로 교체할 수 있지만 선택한 보관 품질을 초과하지 않습니다.",
  "qualityProfile.sourceAllowlist": "소스",
  "qualityProfile.videoCodecAllowlist": "비디오 코덱",
  "qualityProfile.audioCodecAllowlist": "오디오 코덱",
  "qualityProfile.sourceAllowlistInfo":
    "선택한 소스 값과 일치하는 릴리스만 허용합니다 (예: WEB-DL, HDTV).",
  "qualityProfile.sourceBlocklistDefault":
    "기본적으로 소스 차단이 적용되지 않습니다.",
  "qualityProfile.videoCodecAllowlistInfo":
    "이 비디오 코덱으로 인코딩된 릴리스만 허용합니다.",
  "qualityProfile.videoCodecBlocklistDefault":
    "기본적으로 차단된 비디오 코덱이 없습니다.",
  "qualityProfile.audioCodecAllowlistInfo":
    "일치하는 오디오 코덱이 있는 릴리스만 허용합니다.",
  "qualityProfile.audioCodecBlocklistDefault":
    "기본적으로 차단된 오디오 코덱이 없습니다.",
  "qualityProfile.noSelectedItems": "선택된 항목 없음.",
  "qualityProfile.aboutSection": "{{title}} 정보",
  "qualityProfile.useDefaultQualityFallback": "기본 품질 대체 사용",
  "qualityProfile.defaultCategoryProfiles": "기본 카테고리 프로필",
  "qualityProfile.scoringAndPreferences": "스코어링 및 선호 설정",
  "qualityProfile.scoringAndPreferencesInfo":
    "릴리스 순위 및 필터링 방식을 제어합니다. 스코어링 페르소나, 선호 설정 및 업그레이드 동작을 설정하세요.",
  "qualityProfile.facetPersonaUseDefault": "기본값 사용",
  "qualityProfile.scoringPersona": "스코어링 페르소나",
  "qualityProfile.scoringPersonaInfo":
    "다양한 릴리스 품질을 우선시하는 스코어링 가중치 프리셋입니다. 대부분의 사용자에게 Balanced가 권장됩니다.",
  "qualityProfile.personaBalanced": "밸런스",
  "qualityProfile.personaAudiophile": "오디오파일",
  "qualityProfile.personaEfficient": "효율",
  "qualityProfile.personaCompatible": "호환성",
  "qualityProfile.scoringOverrides": "스코어링 오버라이드",
  "qualityProfile.scoringOverridesInfo":
    "선택한 페르소나와 관계없이 특정 스코어링 동작을 오버라이드합니다. 페르소나의 설정을 사용하려면 '기본값'으로 두세요.",
  "qualityProfile.overrideAllowX265Non4k": "비4K에서 x265 허용",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "4K 미만 해상도에서 x265/HEVC 인코딩된 릴리스를 허용합니다. 일부 장치는 낮은 해상도에서 x265를 처리하지 못합니다.",
  "qualityProfile.overrideBlockDvNoFallback": "대체 없는 DV 차단",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "HDR10 대체 레이어가 없는 Dolby Vision 릴리스를 차단합니다. 비DV 디스플레이에서 녹색/보라색으로 표시될 수 있습니다.",
  "qualityProfile.overridePreferCompact": "작은 인코드 선호",
  "qualityProfile.overridePreferCompactInfo":
    "작고 대역폭 효율적인 인코드에 가산점을 부여합니다. 저장 공간이 제한되거나 느린 연결에서 스트리밍할 때 유용합니다.",
  "qualityProfile.overridePreferLossless": "무손실 오디오 선호",
  "qualityProfile.overridePreferLosslessInfo":
    "무손실 오디오 트랙이 있는 릴리스에 가산점을 부여합니다 (TrueHD, FLAC, DTS-HD MA).",
  "qualityProfile.overrideBlockUpscaled": "AI 업스케일 차단",
  "qualityProfile.overrideBlockUpscaledInfo":
    "AI 업스케일된 릴리스를 차단합니다. 이러한 릴리스는 종종 아티팩트가 있으며 진정한 네이티브 해상도가 아닙니다.",
  "qualityProfile.cutoffTier": "컷오프 티어",
  "qualityProfile.cutoffTierInfo":
    "이 품질 티어 이상이 다운로드되면 업그레이드를 중단합니다. 불필요한 재다운로드를 방지합니다.",
  "qualityProfile.cutoffNone": "컷오프 없음",
  "qualityProfile.minScoreToGrab": "다운로드 최소 점수",
  "qualityProfile.minScoreToGrabInfo":
    "이 임계값 이상의 점수를 가진 릴리스만 다운로드합니다. 최소값이 없으면 비워두세요.",
  "qualityProfile.minScorePlaceholder": "최소값 없음",
  "qualityProfile.confirmDeleteTitle": "품질 프로필 삭제",
  "qualityProfile.confirmDeleteDescription":
    '"{{name}}" 품질 프로필을 삭제하시겠습니까? 이 작업은 취소할 수 없습니다.',
  "qualityProfile.deleteDisabledInUse":
    "이 프로필은 사용 중입니다. 삭제하기 전에 모든 제목과 카테고리 기본값에서 제거하세요.",
  "episode.details": "상세 정보",
  "episode.search": "검색",
  "episode.blocklist": "차단 목록",
  "episode.overview": "개요",
  "episode.fileOnDisk": "디스크의 파일",
  "episode.airDate": "방영일",
  "episode.numberLabel": "에피소드",
  "episode.quality": "품질",
  "episode.missing": "누락됨",
  "episode.noBlockedReleases": "이 에피소드에 기록된 차단된 릴리스가 없습니다.",
  "episode.untitledRelease": "제목 없는 릴리스",
  "episode.filler": "필러",
  "episode.recap": "총집편",
  "episode.titleTba": "미정",
  "episode.special": "특별편",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "대체",
  "mediaFile.pendingScan": "스캔 대기 중",
  "mediaFile.scanFailed": "스캔 실패",
  "mediaFile.primary": "기본",
  "mediaFile.additional": "추가",
  "mediaFile.makePrimary": "기본으로 설정",
  "mediaFile.audioCount": "{{count}}개 오디오",
  "mediaFile.subtitleCount": "{{count}}개 자막",
  "mediaFile.delete": "파일 삭제",
  "subtitle.search": "자막 검색",
  "subtitle.searching": "검색 중...",
  "subtitle.download": "다운로드",
  "subtitle.downloading": "다운로드 중...",
  "subtitle.noResults": "자막을 찾을 수 없습니다",
  "subtitle.score": "점수",
  "subtitle.scoreWithValue": "점수: {{score}}",
  "subtitle.hearingImpaired": "청각 장애",
  "subtitle.forced": "강제",
  "subtitle.aiTranslated": "AI 번역",
  "subtitle.machineTranslated": "기계 번역",
  "subtitle.external": "외부",
  "subtitle.manualSearch": "수동 검색",
  "subtitle.providerUnavailableTitle": "자막 서비스를 사용할 수 없음",
  "subtitle.providerUnavailableBody":
    "이 파일에서는 현재 자막 서비스를 사용할 수 없습니다.",
  "subtitle.blocklist": "차단 목록",
  "subtitle.blocklisted": "자막이 차단 목록에 추가되었습니다.",
  "subtitle.deleted": "자막을 삭제했습니다",
  "subtitle.onDisk": "디스크에 있음",
  "subtitle.releaseInfo": "출시",
  "subtitle.provider": "공급자",
  "subtitle.flags": "표시",
  "subtitle.synced": "동기화됨",
  "settings.fillerPolicyLabel": "필러 에피소드 정책",
  "settings.fillerPolicyDownloadAll": "모든 에피소드 다운로드",
  "settings.fillerPolicySkipFiller": "필러 에피소드 건너뛰기",
  "settings.recapPolicyLabel": "총집편 에피소드 정책",
  "settings.recapPolicyDownloadAll": "모든 에피소드 다운로드",
  "settings.recapPolicySkipRecap": "총집편 에피소드 건너뛰기",
  "settings.monitorSpecialsLabel": "특별편 및 OVA 모니터링",
  "settings.monitorSpecialsDescription":
    "애니메이션 추가 시 특별편 및 OVA를 자동으로 모니터링합니다",
  "settings.interSeasonMoviesLabel": "시즌 간 극장판",
  "settings.interSeasonMoviesDescription":
    "시즌 사이의 정식 극장판에 대한 서사 항목을 생성합니다",
  "settings.monitorFillerMoviesLabel": "필러 영화 모니터링",
  "settings.monitorFillerMoviesDescription":
    "다운로드 대기열에 필러로 분류된 영화 포함",
  "settings.sidecarFilesTitle": "사이드카 파일",
  "settings.libraryFullHashBackfillTitle": "백그라운드 해시",
  "settings.libraryFullHashBackfillLabel": "매일 밤 파일 해시",
  "settings.libraryFullHashBackfillDescription":
    "이 라이브러리의 모든 파일을 밤에 한 번 읽어 전체 콘텐츠 해시를 기록합니다. 스핀다운 상태로 두는 디스크의 라이브러리에서는 끄세요. 그러면 파일의 해시는 이동, 가져오기 또는 검사에 필요할 때만 읽습니다.",
  "settings.libraryFullHashBackfillDisableTitle": "야간 해시를 끄시겠습니까?",
  "settings.libraryFullHashBackfillDisableWarning":
    "이 기능을 끄면 특정 파일 이동이 100% 안전한지 Scryer가 보장하기 어려워집니다.",
  "settings.libraryFullHashBackfillDisableConfirm": "끄기",
  "settings.libraryFullHashBackfillEnabledStatus":
    "이 라이브러리의 야간 해시를 켰습니다.",
  "settings.libraryFullHashBackfillDisabledStatus":
    "이 라이브러리의 야간 해시를 껐습니다.",
  "settings.nfoWriteOnImportLabel": "가져오기 시 NFO 작성",
  "settings.nfoWriteOnImportDescription":
    "가져온 미디어와 함께 Kodi/Jellyfin/Emby 호환 .nfo 메타데이터 파일을 작성합니다. 기존 .nfo 파일은 절대 덮어쓰지 않습니다",
  "settings.plexmatchWriteOnImportLabel": "가져오기 시 .plexmatch 작성",
  "settings.plexmatchWriteOnImportDescription":
    "이름 추측 없이 정확한 시리즈 매칭을 위한 Plex 힌트 파일을 작성합니다",
  "settings.minAvailabilityLabel": "최소 가용성",
  "settings.minAvailability.announced": "공개됨",
  "settings.minAvailability.in_cinemas": "극장 상영 중",
  "settings.minAvailability.released": "출시됨",
  "status.titleRequired": "타이틀은 필수입니다.",
  "status.facetRequired": "유형은 필수입니다.",
  "status.catalogAddSuccess": "{{name}}을(를) 카탈로그에 추가했습니다.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}}을(를) 카탈로그에 추가했습니다. 자동 검색이 대기열에 추가되었습니다.",
  "status.queueSuccess": "{{name}} 대기열에 추가됨",
  "status.primaryMovieFileUpdated": "기본 영화 파일이 업데이트됨",
  "status.queuedLatest": "{{name}}의 최신 릴리스를 대기열에 추가했습니다",
  "status.nothingFound": "결과를 찾을 수 없습니다.",
  "status.searchingTvdb":
    '"{{query}}"에 대한 TVDB 메타데이터를 검색하는 중입니다.',
  "status.foundTvdb": "{{count}}개 TVDB 결과를 찾았습니다.",
  "status.foundNzb": "{{count}}개 NZBGeek 결과를 찾았습니다.",
  "status.renamePreviewGenerated":
    "이름 변경 미리보기 준비됨: {{total}}개 파일 중 {{renamable}}개 변경 가능.",
  "status.releaseMissingCandidateToken":
    "선택한 릴리스에 확인된 후보 토큰이 없습니다.",
  "status.deleteCatalogConfirm":
    "카탈로그에서 {{name}}을(를) 제거하시겠습니까? 아래 옵션으로 로컬 파일도 삭제할 수 있습니다.",
  "status.titleMatchUpdated": "{{name}}에 대한 일치 항목이 업데이트되었습니다.",
  "status.languageChanged":
    "인터페이스 언어가 {{language}}(으)로 변경되었습니다.",
  "status.editingIndexer": "인덱서 {{name}} 편집 중",
  "status.editingDownloadClient": "다운로드 클라이언트 {{name}} 편집 중",
  "status.deletingUser": "사용자 {{name}}을(를) 삭제하시겠습니까?",
  "status.deletingUserListsWarning":
    "이 사용자가 팔로우하는 목록과 해당 동기화 기록도 함께 삭제됩니다.",
  "status.deletingIndexer": "인덱서 {{name}}을(를) 삭제하시겠습니까?",
  "status.userRequired": "사용자명과 비밀번호가 필요합니다.",
  "status.passwordRequired": "비밀번호가 필요합니다.",
  "status.failedToCreate": "항목 생성에 실패했습니다.",
  "status.failedToDelete": "항목 삭제에 실패했습니다.",
  "status.failedToLoad": "데이터 로드에 실패했습니다.",
  "status.failedToUpdate": "항목 업데이트에 실패했습니다.",
  "status.indexerCreated": "인덱서가 저장되었습니다.",
  "status.indexerUpdated": "인덱서가 업데이트되었습니다.",
  "status.mismatchRecoveryQueued":
    "불일치 복구 항목 {{count}}개를 대기열에 추가했습니다.",
  "status.titleScanSuccess":
    "스캔 완료. {{imported}}개 가져옴, {{skipped}}개 건너뜀, {{unmatched}}개 매칭 안됨.",
  "status.titleMonitoringEnabled": "타이틀 모니터링이 활성화되었습니다.",
  "status.titleMonitoringDisabled": "타이틀 모니터링이 비활성화되었습니다.",
  "status.indexerDeleted": "인덱서 {{name}}이(가) 삭제되었습니다.",
  "plugins.failure.invalidConfig":
    "플러그인이 이 설정을 사용할 수 없습니다. 설정을 확인한 후 다시 시도하세요.",
  "plugins.failure.authFailed":
    "서비스가 로그인 정보를 거부했습니다. API 키, 사용자 이름 또는 비밀번호를 확인하세요.",
  "plugins.failure.rateLimited":
    "서비스가 Scryer에 요청 속도를 줄여 달라고 했습니다. 잠시 후 다시 시도하세요.",
  "plugins.failure.upstreamUnavailable":
    "서비스에 연결할 수 없거나 응답이 없습니다. 주소를 확인한 후 다시 시도하세요.",
  "plugins.failure.unsupported": "플러그인이 이 작업을 지원하지 않습니다.",
  "plugins.failure.temporary":
    "플러그인에 일시적인 문제가 발생했습니다. 잠시 후 다시 시도하세요.",
  "plugins.failure.permanent":
    "플러그인이 이 요청을 완료하지 못했습니다. 상황이 바뀌기 전까지는 다시 시도해도 해결되지 않습니다.",
  "plugins.failure.hostFailure":
    "플러그인이 예기치 않게 중지되었습니다. 자세한 내용은 Scryer 로그를 확인하세요.",
  "plugins.failure.timedOut": "플러그인 응답 시간이 너무 오래 걸렸습니다.",
  "plugins.failure.resourceLimit": "플러그인의 메모리가 부족합니다.",
  "plugins.failure.withDetail": "{{reason}} 세부 정보: {{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "서비스가 사용자 이름 또는 비밀번호를 거부했습니다. 둘 다 확인한 후 다시 시도하세요.",
  "plugins.failure.invalidApiKey":
    "서비스가 API 키를 거부했습니다. 키를 확인한 후 다시 시도하세요.",
  "plugins.failure.invalidPasskey":
    "서비스가 패스키를 거부했습니다. 패스키를 확인한 후 다시 시도하세요.",
  "plugins.failure.invalidCookie":
    "서비스가 세션 쿠키를 거부했습니다. 브라우저에서 새 쿠키를 복사한 후 다시 시도하세요.",
  "plugins.failure.captchaRequired":
    "서비스가 CAPTCHA를 요구합니다. 서비스 웹사이트에서 한 번 로그인한 후 다시 시도하세요.",
  "plugins.failure.twoFactorRequired":
    "이 로그인에는 2단계 인증 코드가 필요합니다. 대신 API 키나 앱 비밀번호를 사용하세요.",
  "plugins.failure.accountBanned":
    "서비스가 이 계정을 차단했습니다. 해결하려면 서비스에 문의하세요.",
  "plugins.failure.accountDisabled":
    "서비스가 이 계정을 비활성화했습니다. 서비스 웹사이트에서 계정을 확인하세요.",
  "plugins.failure.endpointNotFound":
    "이 주소에서 서비스를 찾을 수 없습니다. URL과 기본 경로를 확인하세요.",
  "plugins.failure.tlsError":
    "서비스와의 보안 연결에 실패했습니다. 주소와 인증서를 확인하세요.",
  "plugins.failure.invalidResponse":
    "플러그인이 서비스의 응답을 읽을 수 없습니다. 주소가 올바른 서비스를 가리키는지 확인하세요.",
  "plugins.failure.quotaExceeded":
    "계정이 서비스 할당량을 모두 사용했습니다. 초기화될 때까지 기다리거나 한도를 늘리세요.",
  "plugins.failure.itemNotFound": "서비스에 이 항목이 더 이상 없습니다.",
  "plugins.failure.downloadRejected":
    "다운로드 클라이언트가 이 다운로드를 거부했습니다.",
  "plugins.failure.pathNotWritable":
    "플러그인이 설정된 폴더에 쓸 수 없습니다. 폴더가 있고 쓰기 가능한지 확인하세요.",
  "plugins.failure.unknown": "플러그인이 문제를 보고했습니다: {{code}}",
  "status.testingIndexerConnection": "연결 테스트 중…",
  "status.indexerConnectionTestPassed": "인덱서 연결 테스트를 통과했습니다.",
  "status.indexerConnectionTestFailed": "인덱서 연결 테스트에 실패했습니다.",
  "status.ruleCreated": "규칙이 저장되었습니다.",
  "status.ruleUpdated": "규칙이 업데이트되었습니다.",
  "status.ruleDeleted": "규칙 {{name}}이(가) 삭제되었습니다.",
  "status.ruleToggled": "규칙 {{name}}이(가) {{state}}되었습니다.",
  "status.editingRule": "규칙 {{name}} 편집 중",
  "status.deletingRule": "규칙 {{name}}을(를) 삭제하시겠습니까?",
  "status.downloadClientCreated": "다운로드 클라이언트가 저장되었습니다.",
  "status.downloadClientUpdated": "다운로드 클라이언트가 업데이트되었습니다.",
  "status.testingDownloadClient": "{{client}} 연결 테스트 중…",
  "status.downloadClientConnectionTestPassed":
    "{{client}} 연결 테스트를 통과했습니다.",
  "status.downloadClientConnectionTestFailed":
    "{{client}} 연결 테스트에 실패했습니다.",
  "status.autoSearchNoCandidates":
    "{{name}}의 릴리스를 찾을 수 없습니다: 어떤 인덱서도 후보를 반환하지 않았습니다. 라우팅 카테고리와 인덱서 상태를 확인하세요.",
  "status.autoSearchAllRejected":
    "{{name}}의 릴리스를 찾을 수 없습니다: 자동 검색이 {{count}}개의 후보를 모두 거부했습니다. {{reasons}}",
  "status.queueFailed": "대기열 작업에 실패했습니다.",
  "status.apiError": "요청 실패",
  "user.created": "사용자 {{name}}이(가) 생성되었습니다.",
  "user.permissionsUpdated": "{{name}}의 권한이 업데이트되었습니다.",
  "user.passwordUpdated": "{{name}}의 비밀번호가 업데이트되었습니다.",
  "profile.accountInfo": "계정",
  "profile.changePassword": "비밀번호 변경",
  "profile.currentPassword": "현재 비밀번호",
  "profile.newPassword": "새 비밀번호",
  "profile.confirmPassword": "비밀번호 확인",
  "profile.passwordMismatch": "비밀번호가 일치하지 않습니다",
  "profile.passwordUpdated": "비밀번호가 성공적으로 변경되었습니다.",
  "auth.logoutButton": "로그아웃",
  "nav.wanted": "찾는 항목",
  "wanted.title": "원하는 항목",
  "wanted.refreshing": "새로고침 중…",
  "wanted.colLatestDecision": "최신 결정",
  "wanted.totalCount": "{{count}}개 항목",
  "wanted.colTitle": "제목",
  "wanted.colType": "유형",
  "wanted.colStatus": "상태",
  "wanted.colConvergence": "수렴 상태",
  "wanted.colLastSearch": "마지막 검색",
  "wanted.colIndexers": "인덱서",
  "wanted.convergence.searching": "검색 중 {{covered}}/{{routed}}",
  "wanted.convergence.converged": "RSS 감시 중",
  "wanted.convergence.convergedHint":
    "모든 인덱서를 검색했습니다. 새 릴리스는 RSS로 도착합니다. 다시 확인하려면 검색을 실행하세요.",
  "wanted.convergence.deferred": "인덱서 할당량 대기 중",
  "wanted.convergence.deferredHint":
    "남은 인덱서가 모두 쿨다운 중이거나 할당량이 소진되었습니다. 검색은 자동으로 재개됩니다.",
  "wanted.convergence.queuedHot": "대기 중 · 최신",
  "wanted.convergence.queuedCold": "대기 중 · 롱테일",
  "wanted.searchJobStarted": "검색을 시작했습니다.",
  "wanted.searchJobComplete":
    "검색 완료: {{processed}}개 검색, {{grabbed}}개 가져옴, {{failed}}개 실패.",
  "wanted.searchJobCancelled":
    "{{processed}}개 처리 후 검색이 취소되었습니다. {{grabbed}}개 가져옴.",
  "wanted.colPhase": "단계",
  "wanted.colScore": "점수",
  "wanted.searchNow": "지금 검색",
  "wanted.pause": "일시 중지",
  "wanted.resume": "재개",
  "wanted.actionRecoverMismatch": "불일치 복구",
  "wanted.status.wanted": "대기 중",
  "wanted.status.grabbed": "가져옴",
  "wanted.status.completed": "완료됨",
  "wanted.status.paused": "일시 중지됨",
  "wanted.type.movie": "영화",
  "wanted.type.episode": "에피소드",
  "wanted.type.seriesMovie": "시리즈 영화",
  "wanted.decision.eligible": "적격",
  "wanted.decision.titleMismatch": "제목 불일치",
  "wanted.decision.qualityBlocked": "품질로 차단됨",
  "wanted.decision.episodeAvailabilityBlocked": "방영일 대기 중",
  "wanted.decision.upgradeRejected": "업그레이드 거부됨",
  "wanted.decision.pendingDelay": "보류 중인 지연",
  "wanted.decision.alreadyActive": "이미 활성 상태",
  "wanted.decision.acceptInitial": "초기 수락",
  "wanted.decision.acceptUpgrade": "업그레이드 수락",
  "wanted.decision.rejectInsufficientDelta": "차이 부족",
  "wanted.decision.rejectCooldown": "대기 시간",
  "wanted.decision.rejectNotAllowed": "허용되지 않음",
  "wanted.loadingDecisions": "릴리스 결정 로딩 중…",
  "wanted.noDecisions": "아직 기록된 릴리스 결정이 없습니다.",
  "wanted.noItems": "원하는 항목을 찾을 수 없습니다.",
  "wanted.context.movie": "영화 원하는 아이템",
  "wanted.context.episode": "에피소드 수배 아이템",
  "wanted.context.seasonEpisode": "시즌 {{seasonNumber}} 에피소드 수배 아이템",
  "wanted.context.seriesMovie": "시리즈 영화 원하는 아이템",
  "wanted.prev": "이전",
  "wanted.next": "다음",
  "wanted.timeNow": "지금",
  "wanted.timeHoursMinutes": "{{hours}}h {{minutes}}m",
  "wanted.timeMinutes": "{{minutes}}m",
  "wanted.decRelease": "릴리스",
  "wanted.decDecision": "결정",
  "wanted.decScore": "점수",
  "wanted.decDelta": "델타",
  "wanted.decSize": "크기",
  "wanted.decDate": "날짜",
  "wanted.tabWanted": "원하는 항목",
  "wanted.tabCutoff": "컷오프 미충족",
  "cutoff.title": "업그레이드",
  "cutoff.searchAll": "전체 검색",
  "cutoff.searchProgress": "{{total}}개 중 {{current}}개 검색 중…",
  "cutoff.colTitleEpisode": "제목 / 에피소드",
  "cutoff.colCurrentQuality": "현재 품질",
  "cutoff.colTargetQuality": "목표 품질",
  "cutoff.noItems":
    "모니터링 중인 영화와 에피소드가 모두 품질 프로필 컷오프를 충족합니다.",
  "cutoff.totalCount": "컷오프 미달 항목 {{count}}개",
  "cutoff.filterFacet": "유형",
  "cutoff.allFacets": "모든 유형",
  "settings.notifications": "알림",
  "settings.notificationChannels": "채널",
  "settings.notificationSubscriptions": "구독",
  "settings.notificationChannelCreate": "채널 추가",
  "settings.notificationChannelUpdate": "채널 업데이트",
  "settings.notificationSubscriptionCreate": "구독 추가",
  "settings.notificationSubscriptionUpdate": "구독 업데이트",
  "settings.notificationNoChannels": "알림 채널이 설정되지 않았습니다.",
  "settings.notificationNoSubscriptions": "알림 구독이 설정되지 않았습니다.",
  "settings.notificationEventType": "이벤트 유형",
  "settings.notificationScope": "범위",
  "settings.notificationScope.global": "글로벌",
  "settings.notificationScope.facet": "한 면",
  "settings.notificationScope.title": "제목",
  "settings.notificationScopeId": "범위 ID",
  "settings.notificationScopeIdPlaceholderTitle": "타이틀 ID",
  "settings.notificationChannel": "채널",
  "settings.notificationTest": "테스트",
  "settings.notificationTestSuccess": "테스트 알림이 전송되었습니다.",
  "settings.notificationTestFailed": "테스트 알림 전송에 실패했습니다.",
  "settings.notificationProviderType": "제공자 유형",
  "settings.notificationNoProviders":
    "알림 플러그인이 설치되지 않았습니다. 먼저 플러그인 페이지에서 알림 플러그인을 설치하세요.",
  "settings.notificationJellyfinSubscriptionHint":
    "Import Complete is the usual post-import Jellyfin / Silo scan trigger. Only Jellyfin / Silo events that can refresh the library are available here.",
  "settings.notificationEvent.grab": "릴리스 가져옴",
  "settings.notificationEvent.download": "다운로드 실패함",
  "settings.notificationEvent.upgrade": "업그레이드 가져옴",
  "settings.notificationEvent.importComplete": "가져오기 완료",
  "settings.notificationEvent.importRejected": "가져오기가 차단되었습니다.",
  "settings.notificationEvent.rename": "파일 이름이 변경됨",
  "settings.notificationEvent.titleAdded": "제목이 추가되었습니다",
  "settings.notificationEvent.titleDeleted": "제목이 삭제되었습니다.",
  "settings.notificationEvent.titleMoved": "제목이 이동되었습니다.",
  "settings.notificationEvent.fileDeleted": "파일이 삭제되었습니다",
  "settings.notificationEvent.fileRestored": "파일이 복원되었습니다",
  "settings.notificationEvent.fileDeletedForUpgrade":
    "업그레이드를 위해 파일이 삭제되었습니다.",
  "settings.notificationEvent.postProcessingCompleted": "후처리 완료",
  "settings.notificationEvent.subtitleDownloaded": "자막 다운로드됨",
  "settings.notificationEvent.subtitleSearchFailed": "자막 검색 실패",
  "settings.notificationEvent.mediaRequestSubmitted": "미디어 요청 제출됨",
  "settings.notificationEvent.mediaRequestApproved": "미디어 요청 승인됨",
  "settings.notificationEvent.mediaRequestRejected": "미디어 요청 거부됨",
  "settings.notificationEvent.mediaRequestCanceled": "미디어 요청 취소됨",
  "settings.notificationEvent.healthIssue": "건강 문제",
  "settings.notificationEvent.healthRestored": "건강이 회복되었습니다",
  "settings.notificationEvent.applicationUpdate": "애플리케이션 업데이트",
  "settings.notificationEvent.manualInteractionRequired": "수동 상호작용 필요",
  "settings.notificationEvent.test": "테스트 알림",
  "settings.notificationEvent.listTitleAdded": "목록이 타이틀 추가",
  "settings.notificationEvent.listRequestSubmitted": "목록 요청 제출됨",
  "settings.notificationEvent.listItemHeld": "목록 항목 보류됨",
  "settings.notificationEvent.listTitleLeft": "타이틀이 목록에서 빠짐",
  "settings.notificationEvent.listSyncFailed": "목록 동기화 실패",
  "settings.notificationEvent.listUnfollowed": "목록 팔로우 해제됨",
  "status.notificationChannelCreated": "알림 채널이 저장되었습니다.",
  "status.notificationChannelUpdated": "알림 채널이 업데이트되었습니다.",
  "status.notificationChannelDeleted":
    "알림 채널 {{name}}이(가) 삭제되었습니다.",
  "status.notificationSubscriptionCreated": "알림 구독이 저장되었습니다.",
  "status.notificationSubscriptionUpdated": "알림 구독이 업데이트되었습니다.",
  "status.notificationSubscriptionDeleted": "알림 구독이 삭제되었습니다.",
  "status.editingNotificationChannel": "채널 {{name}} 편집 중",
  "status.deletingNotificationChannel":
    "알림 채널 {{name}}을(를) 삭제하시겠습니까?",
  "status.editingNotificationSubscription": "구독 편집 중",
  "status.deletingNotificationSubscription": "이 알림 구독을 삭제하시겠습니까?",
  "wanted.tabPending": "대기 중",
  "pending.title": "대기 중인 릴리스",
  "pending.noItems": "대기 중인 릴리스가 없습니다.",
  "pending.colRelease": "릴리스",
  "pending.colScore": "점수",
  "pending.colSize": "크기",
  "pending.colIndexer": "인덱서",
  "pending.colAddedAt": "추가됨",
  "pending.colDelayUntil": "사용 가능",
  "pending.colReason": "사유",
  "pending.colRole": "역할",
  "pending.role.primary": "기본",
  "pending.role.fallback": "대체",
  "pending.forceGrab": "지금 다운로드",
  "pending.dismiss": "닫기",
  "pending.grabbed": "릴리스가 다운로드되었습니다.",
  "pending.dismissed": "릴리스가 해제되었습니다.",
  "setup.welcomeTitle": "Scryer에 오신 것을 환영합니다",
  "setup.welcomeDescription": "시작하기 위한 기본 설정을 구성하겠습니다.",
  "setup.freshSetup": "처음부터 설정",
  "setup.freshSetupDescription":
    "미디어 경로를 설정하고, qBittorrent 같은 제공자를 설치하고, 클라이언트와 인덱서를 단계별로 추가합니다.",
  "setup.importSetup": "Sonarr / Radarr에서 가져오기",
  "setup.importSetupDescription": "기존 설정을 Scryer로 가져옵니다.",
  "setup.stepPersona": "페르소나",
  "setup.stepMediaPaths": "미디어 경로",
  "setup.stepPlugins": "플러그인",
  "setup.stepDownloadClient": "다운로드 클라이언트",
  "setup.stepIndexer": "인덱서",
  "setup.stepSummary": "요약",
  "setup.stepConnect": "연결",
  "setup.personaTitle": "품질 선호 설정",
  "setup.personaDescription":
    "각 콘텐츠 유형에 대한 품질 목표와 스코어링 초점을 선택하세요.",
  "setup.facetMovies": "영화",
  "setup.facetSeries": "시리즈",
  "setup.facetAnime": "애니메이션",
  "setup.qualityTarget": "품질",
  "setup.scoringFocus": "페르소나",
  "setup.personaBalancedDesc":
    "대부분의 설정에 적합한 기본값입니다. 리먹스를 추구하지 않으면서 좋은 품질을 제공합니다.",
  "setup.personaAudiophileDesc":
    "최고 충실도. BluRay, 리먹스, 무손실 오디오, HDR, 큰 파일을 우선합니다.",
  "setup.personaEfficientDesc":
    "GB당 최고 품질. x265, WEB-DL, 작은 인코드를 선호합니다.",
  "setup.personaCompatibleDesc":
    "모든 장치에서 재생. H.264를 H.265보다 선호하고, Dolby Vision을 회피하며, 폭넓은 호환성을 제공합니다.",
  "setup.pluginsTitle": "사용할 제공자를 설치하세요",
  "setup.pluginsDescription":
    "qBittorrent 같은 서비스는 Scryer에서 설정하기 전에 플러그인으로 추가해야 합니다.",
  "setup.pluginsBuiltInTitle": "기본 포함",
  "setup.pluginsBuiltInDescription":
    "NZBGet과 SABnzbd는 추가 설치 없이 바로 설정할 수 있습니다.",
  "setup.pluginsAvailableHint":
    "이 호스트에서 사용할 공식 플러그인을 설치하세요. 나중에 설정에서 변경할 수 있습니다.",
  "setup.pluginsNoneFound":
    "플러그인을 찾을 수 없습니다. 레지스트리를 새로고침하거나 내장 제공자로 계속하세요.",
  "setup.mediaPathsTitle": "미디어는 어디에 저장되어 있나요?",
  "setup.mediaPathsDescription":
    "Scryer가 영화와 시리즈를 정리할 루트 폴더를 설정하세요.",
  "setup.moviesPath": "영화 경로",
  "setup.seriesPath": "시리즈 경로",
  "setup.animePath": "애니메이션 경로",
  "setup.optional": "(선택 사항)",
  "setup.browse": "찾아보기",
  "setup.mediaPathNotReachable": "아직 접근할 수 없음",
  "setup.mediaPathsNotReachableWarning":
    "일부 미디어 경로에 아직 접근할 수 없습니다. 저장되었으며 나중에 설정에서 변경할 수 있습니다.",
  "setup.mediaPathsVerificationUnavailable":
    "이 경로를 확인할 수 없습니다. 계속 진행하고 나중에 설정에서 변경할 수 있습니다.",
  "setup.downloadClientTitle": "다운로드 클라이언트 추가",
  "setup.downloadClientDescription":
    "Scryer가 선호하는 클라이언트로 다운로드를 전송합니다. 이전 단계에서 설치한 플러그인이 여기에 표시됩니다.",
  "setup.indexerTitle": "인덱서 추가",
  "setup.indexerDescription":
    "인덱서는 Scryer가 검색하는 릴리스 데이터베이스를 제공합니다.",
  "setup.summaryTitle": "모든 준비가 완료되었습니다",
  "setup.summaryDescription":
    "설정한 내용입니다. 나중에 설정에서 변경할 수 있습니다.",
  "setup.summaryPersona": "페르소나",
  "setup.summaryMediaPaths": "미디어 경로",
  "setup.summaryDownloadClient": "다운로드 클라이언트",
  "setup.summaryIndexer": "인덱서",
  "setup.next": "다음",
  "setup.back": "뒤로",
  "setup.finish": "설정 완료",
  "setup.importOnly": "가져오기만",
  "setup.importAndScan": "가져오기 및 스캔",
  "setup.connectionSuccess": "연결 성공",
  "setup.connectionFailed": "연결 실패",
  "setup.saved": "저장됨",
  "setup.required": "이 필드는 필수입니다",
  "setup.skip": "건너뛰기",
  "setup.skipSetup": "설정 전체 건너뛰기",
  "setup.skipping": "건너뛰는 중…",
  "setup.findApiKey": "API 키 찾기",
  "setup.connectAndScan": "연결 및 스캔",
  "setup.connectError": "연결 실패",
  "setup.connected": "연결됨",
  "setup.notSupported": "지원되지 않음",
  "setup.importing": "가져오는 중…",
  "setup.summaryImportedClients": "다운로드 클라이언트 가져옴",
  "setup.summaryImportedIndexers": "인덱서 가져옴",
  "setup.apiKeyMasked":
    "Sonarr/Radarr가 이 API 키를 숨기고 있습니다. 이 클라이언트를 가져오려면 직접 입력하세요:",
  "settings.runSetupWizard": "설정 마법사 실행",
  "history.title": "기록",
  "history.empty": "기록 이벤트가 없습니다",
  "history.event": "이벤트",
  "history.titleColumn": "제목",
  "history.date": "날짜",
  "history.allEvents": "모든 이벤트",
  "history.grabbed": "가져옴",
  "history.downloadFailed": "다운로드 실패",
  "history.blocklisted": "차단됨",
  "history.imported": "가져오기 완료",
  "history.importFailed": "가져오기 실패",
  "history.importSkipped": "가져오기 건너뜀",
  "history.importRejectedByRule": "규칙으로 거부됨",
  "history.downloadCompleted": "다운로드 완료",
  "history.fileDeleted": "삭제됨",
  "history.fileRestored": "복원됨",
  "history.fileRenamed": "이름 변경됨",
  "history.rematched": "재매칭",
  "history.seedingStarted": "시딩 중",
  "history.seedingCompleted": "시딩 완료",
  "history.subtitleDownloaded": "자막 다운로드됨",
  "history.subtitleFailed": "자막 실패",
  "history.subtitleDeleted": "자막 삭제됨",
  "history.subtitleBlocklisted": "자막 차단됨",
  "history.downloadIgnored": "무시됨",
  "history.downloadMissing": "클라이언트에 표시되지 않음",
  "history.actions": "작업",
  "history.expandDetails": "이벤트 세부정보 펼치기",
  "history.collapseDetails": "이벤트 세부정보 접기",
  "history.collectionId": "컬렉션 ID",
  "history.episodeCountSingle": "1화",
  "history.episodeCountMultiple": "{{count}}화",
  "history.unknownEvent": "알 수 없음",
  "history.noMore": "더 이상 이벤트가 없습니다",
  "history.pageRange": "{{start}}~{{end}}",
  "history.loadMore": "더 보기",
  "settings.recycleBin": "휴지통",
  "settings.recycleBinEnabled": "휴지통 활성화",
  "settings.recycleBinEnabledHelp":
    "삭제되거나 교체된 미디어 파일은 영구 제거 전에 휴지통으로 이동됩니다.",
  "settings.recycleBinEnabledReadonly":
    "휴지통 상태는 구성을 관리할 수 있는 사용자가 제어합니다.",
  "settings.recycleBinSection": "재활용 미디어 파일 관리",
  "settings.recycleBinLibraryFilter": "라이브러리",
  "settings.recycleBinEmpty": "휴지통이 비어 있습니다.",
  "settings.recycleBinNoManageableLibraries":
    "휴지통 항목을 관리할 수 있는 라이브러리가 없습니다.",
  "settings.recycleBinRestore": "복원",
  "settings.recycleBinDelete": "삭제",
  "settings.recycleBinEmptyAll": "휴지통 비우기",
  "settings.recycleBinEmptyConfirm":
    "현재 휴지통 보기의 {{count}}개 항목을 영구적으로 삭제하시겠습니까? 이 작업은 취소할 수 없습니다.",
  "settings.recycleBinReason": "이유",
  "settings.recycleBinSize": "크기",
  "settings.recycleBinRecycled": "휴지통 이동 시간",
  "status.recycleBinSettingsSaved": "휴지통 설정이 저장되었습니다.",
  "settings.recycleBinPathExistingItems":
    "폴더를 변경하면 이미 휴지통에 있는 항목이 새 폴더로 이동됩니다. 이동할 수 없는 항목은 이전 폴더에 남으며 저장 후 여기에 표시됩니다.",
  "settings.recycleBinRelocatedOne":
    "휴지통 항목 {{count}}개를 새 폴더로 이동했습니다.",
  "settings.recycleBinRelocatedOther":
    "휴지통 항목 {{count}}개를 새 폴더로 이동했습니다.",
  "settings.recycleBinRelocationFailedOne":
    "휴지통 항목 {{count}}개를 이동하지 못했습니다:",
  "settings.recycleBinRelocationFailedOther":
    "휴지통 항목 {{count}}개를 이동하지 못했습니다:",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "휴지통 설정이 저장되었지만 일부 항목을 이동하지 못했습니다.",
  "appUpgrade.title": "애플리케이션 업그레이드",
  "appUpgrade.subtitle": "버전 및 업그레이드 관리",
  "appUpgrade.upgradeNow": "지금 업그레이드",
  "appUpgrade.confirmTitle": "애플리케이션을 업그레이드할까요?",
  "appUpgrade.confirmDescription": "{{version}}(으)로 업그레이드할까요?",
  "appUpgrade.confirmAction": "업그레이드 시작",
  "appUpgrade.restartNotice": "이 업그레이드 중에 Scryer가 다시 시작됩니다.",
  "appUpgrade.uacNotice": "Windows에서 로컬 권한 상승 메시지를 표시합니다.",
  "appUpgrade.startFailed": "업그레이드를 시작할 수 없습니다.",
  "appUpgrade.targetChanged":
    "사용 가능한 업데이트가 변경되었습니다. 확인한 후 다시 시도하세요.",
  "appUpgrade.loading": "업그레이드 상태를 불러오는 중…",
  "appUpgrade.currentVersion": "현재 버전",
  "appUpgrade.availableVersion": "사용 가능한 버전",
  "appUpgrade.noUpdate": "사용 가능한 업데이트 없음",
  "appUpgrade.installationKind": "설치 유형",
  "appUpgrade.managementOwner": "업그레이드 관리자",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "운영자",
  "appUpgrade.eligibility": "업그레이드 가능 여부",
  "appUpgrade.eligibility.eligible":
    "이 설치는 앱에서 업그레이드할 수 있습니다.",
  "appUpgrade.eligibility.managed_by_docker":
    "이 설치는 Docker에서 관리합니다.",
  "appUpgrade.eligibility.managed_by_homebrew":
    "이 설치는 Homebrew에서 관리합니다.",
  "appUpgrade.eligibility.managed_by_winget":
    "이 설치는 winget에서 관리합니다.",
  "appUpgrade.eligibility.windows_supervised":
    "이 Windows 설치는 외부에서 관리합니다.",
  "appUpgrade.eligibility.disabled_by_operator":
    "운영자가 앱 내 업그레이드를 비활성화했습니다.",
  "appUpgrade.eligibility.unsupported_layout":
    "이 설치 레이아웃은 지원되지 않습니다.",
  "appUpgrade.eligibility.install_dir_not_writable":
    "설치 디렉터리에 쓸 수 없습니다.",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS가 Scryer를 임시 사본에서 실행하고 있습니다. Scryer를 응용 프로그램 폴더로 옮긴 다음 실행하세요.",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer가 읽기 전용 볼륨에서 실행 중입니다. Scryer를 응용 프로그램 폴더로 끌어다 놓은 다음 실행하세요.",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "이 앱은 Scryer 앱이 시작한 것이 아니므로 업그레이드 후 다시 시작할 수 없습니다.",
  "appUpgrade.eligibility.unknown": "업그레이드 가능 여부를 알 수 없습니다.",
  "appUpgrade.rebootRequired":
    "이 업그레이드를 완료하려면 Windows를 다시 시작하세요.",
  "appUpgrade.activeRun": "업그레이드 진행 중",
  "appUpgrade.latestRun": "최근 업그레이드",
  "appUpgrade.runStatusLabel": "상태: {{status}}",
  "appUpgrade.runStatus.queued": "대기 중",
  "appUpgrade.runStatus.discovering": "준비 중",
  "appUpgrade.runStatus.running": "실행 중",
  "appUpgrade.runStatus.completed": "완료됨",
  "appUpgrade.runStatus.warning": "경고와 함께 완료됨",
  "appUpgrade.runStatus.failed": "실패함",
  "appUpgrade.phase.checking": "확인 중",
  "appUpgrade.phase.downloading": "다운로드 중",
  "appUpgrade.phase.verifying": "검증 중",
  "appUpgrade.phase.staging": "준비 중",
  "appUpgrade.phase.applying": "적용 중",
  "appUpgrade.phase.awaiting_elevation": "권한 상승 대기 중",
  "appUpgrade.phase.restarting": "다시 시작 중",
  "appUpgrade.phase.reboot_required": "다시 시작 필요",
  "appUpgrade.phase.unknown": "처리 중",
  "appUpgrade.downloadProgress": "{{total}} 중 {{downloaded}} 다운로드됨",
  "appUpgrade.downloadedBytes": "{{downloaded}} 다운로드됨",
  "appUpgrade.operatorGuidance": "운영자가 관리하는 업그레이드",
  "appUpgrade.guidance.winget": "관리자 터미널에서 이 명령을 실행하세요.",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker":
    "새 이미지를 가져오고 배포 구성으로 컨테이너를 다시 만드세요.",
  "appUpgrade.guidance.homebrew": "터미널에서 이 명령을 실행하세요.",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled":
    "환경 변수로 앱 내 업그레이드가 비활성화되었습니다.",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other":
    "이 설치의 운영자가 제공한 업그레이드 방법을 사용하세요.",
  "appUpgrade.installationKind.portable": "휴대용",
  "appUpgrade.installationKind.directMsi": "직접 MSI",
  "appUpgrade.installationKind.macosAppBundle": "macOS 앱",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows 관리됨",
  "appUpgrade.installationKind.disabled": "비활성화됨",
  "appUpgrade.installationKind.unsupported": "지원 안 됨",
  "appUpgrade.success": "{{version}}(으)로 업그레이드됨",
  "appUpgrade.failed": "업그레이드에 실패했습니다.",
  // ── Lifecycle rules ──
  "settings.lifecycleRules": "수명 주기 규칙",
  "nav.rules": "규칙",
  "settings.rulesScoring": "점수 규칙",
  "settings.lifecycleNavRules": "규칙",
  "settings.lifecycleNavTry": "규칙 시험",
  "settings.lifecycleNavHistory": "기록",
  "settings.lifecycleRuleAction": "작업",
  "settings.lifecycleRuleView": "보기",
  "settings.lifecycleRuleViewTitle": "기본 제공 규칙 보기",
  "settings.lifecycleRuleSystemOwnedNote":
    "이 규칙은 Scryer에 포함되어 있어 편집할 수 없습니다. 상태는 규칙 목록에서 변경하세요.",
  "settings.lifecycleRuleGraceDays": "유예 일수",
  "settings.lifecycleRuleGraceDaysHelp":
    "규칙이 처음 일치한 뒤 작업이 실행되기까지의 일수입니다(아직 실행되는 작업은 없습니다).",
  "settings.lifecycleRuleLibraries": "라이브러리 범위",
  "settings.lifecycleRuleLibrariesHelp":
    "모든 라이브러리를 선택하지 않으면 규칙이 전체 컬렉션에 적용됩니다.",
  "settings.lifecycleRuleLibrariesAll": "모든 라이브러리",
  "settings.lifecycleRuleCreate": "수명 주기 규칙 만들기",
  "settings.lifecycleRuleUpdate": "수명 주기 규칙 업데이트",
  "settings.lifecycleRuleCopy": "새 규칙으로 복사",
  "settings.lifecycleRuleCreateNew": "새 수명 주기 규칙 만들기",
  "settings.lifecycleRuleValidationRequired":
    "이름, 매처 소스, 작업은 필수입니다.",
  "settings.lifecycleRuleConfirmDiscardTitle":
    "저장하지 않은 변경 사항을 버릴까요?",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "수명 주기 규칙 편집기에 저장되지 않은 변경 사항이 있으며 사라집니다.",
  "settings.lifecycleRuleDeleting": "수명 주기 규칙 {{name}}을(를) 삭제할까요?",
  "settings.noLifecycleRulesFound": "아직 수명 주기 규칙이 없습니다.",
  "settings.lifecycleActionDoNothing": "아무 작업도 하지 않음",
  "settings.lifecycleActionUnmonitorScopeKeepFiles":
    "범위 모니터링 해제, 파일 유지",
  "settings.lifecycleActionDeleteTitleAndFiles": "타이틀과 해당 파일 삭제",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "타이틀 모니터링 해제, 모든 파일 삭제",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "시리즈 모니터링 해제, 기존 파일 삭제",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "범위 모니터링 해제, 해당 파일 삭제",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "시즌 모니터링 해제, 해당 파일 삭제, 시리즈가 비면 시리즈 삭제",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "시즌 모니터링 해제, 시리즈가 비면 시리즈 모니터링도 해제",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "품질 프로필을 변경하고, 변경된 경우 검색",
  "settings.lifecyclePreviewTitle": "미리 보기",
  "settings.lifecyclePreviewSubtitle":
    "실제 타이틀에 매처를 실행합니다. 미리 보기는 읽기 전용이며, 무엇이 일치할지 보고할 뿐 아무것도 변경하지 않습니다.",
  "settings.lifecyclePreviewLibrary": "라이브러리",
  "settings.lifecyclePreviewLibraryPlaceholder": "라이브러리 선택",
  "settings.lifecyclePreviewLimit": "타이틀 수",
  "settings.lifecyclePreviewLimitHelp": "실행당 최대 {{max}}개의 타이틀입니다.",
  "settings.lifecyclePreviewRun": "미리 보기 실행",
  "settings.lifecyclePreviewRunning": "미리 보기 실행 중...",
  "settings.lifecyclePreviewNoTitles": "평가된 타이틀이 없습니다.",
  "settings.lifecyclePreviewColOutcome": "결과",
  "settings.lifecyclePreviewColReasons": "사유 코드",
  "settings.lifecyclePreviewOutcomeMatch": "일치",
  "settings.lifecyclePreviewOutcomeNoMatch": "불일치",
  "settings.lifecyclePreviewOutcomeUnknown": "알 수 없음",
  "settings.lifecyclePreviewOutcomeError": "오류",
  "settings.lifecyclePreviewMeta": "평가 시각 {{time}} · 매처 {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "규칙",
  "settings.lifecyclePreviewRuleSelectPlaceholder": "저장된 규칙 선택",
  "settings.lifecycleRuleUpdated": "수명 주기 규칙을 업데이트했습니다.",
  "settings.lifecycleRuleCreated":
    "수명 주기 규칙을 만들었으며 비활성 상태로 저장했습니다.",
  "settings.lifecycleRuleDeleted":
    "수명 주기 규칙 {{name}}을(를) 삭제했습니다.",

  // ── 수명 주기 규칙 — 인스턴스 상태 ──

  // ── 수명 주기 규칙 — 인스턴스 게이트 ──

  // ── 수명 주기 규칙 — 모드와 무장 ──
  "settings.lifecycleArmDestructiveLoading":
    "이 규칙이 이미 보유한 후보를 세는 중…",
  "settings.lifecycleArmDestructiveCount":
    "후보 {{count}}건이 작업 대상이 될 수 있습니다.",
  "settings.lifecycleArmDestructiveNoCandidates":
    "지금 이 규칙에는 작업 대상이 될 후보가 없습니다.",
  "settings.lifecycleArmDestructiveCountChanged":
    "읽는 사이 수가 바뀌었습니다. 이 규칙은 이제 {{count}}건을 보유합니다. 숫자를 확인하고 다시 동의해 주세요.",
  "settings.lifecycleArmDestructiveAcknowledge":
    "이 규칙이 타이틀 {{count}}건의 파일을 삭제할 수 있음을 이해합니다.",

  // ── 수명 주기 규칙 — 후보 ──
  "settings.lifecycleCandidatesFilterRule": "규칙",
  "settings.lifecycleCandidatesFilterState": "상태",
  "settings.lifecycleCandidatesFilterLibrary": "라이브러리",
  "settings.lifecycleCandidatesAllRules": "모든 규칙",
  "settings.lifecycleCandidatesAllStates": "모든 상태",
  "settings.lifecycleCandidatesAllLibraries": "모든 라이브러리",
  "settings.lifecycleCandidatesColRule": "규칙",
  "settings.lifecycleCandidatesColState": "상태",
  "settings.lifecycleCandidatesColFirstMatched": "최초 일치",
  "settings.lifecycleCandidatesColDue": "기한",
  "settings.lifecycleCandidatesHeldSince": "{{time}}부터 보류 중",
  "settings.lifecycleCandidatesEmpty": "이 필터에 맞는 후보가 없습니다.",
  "settings.lifecycleCandidateExclude": "이 타이틀 제외",
  "settings.lifecycleCandidateStateObserving": "관찰 중",
  "settings.lifecycleCandidateStatePendingAction": "작업 대기",
  "settings.lifecycleCandidateStateDue": "기한 도래",
  "settings.lifecycleCandidateStateExecuting": "실행 중",
  "settings.lifecycleCandidateStateSucceeded": "성공",
  "settings.lifecycleCandidateStateFailed": "실패",
  "settings.lifecycleCandidateStateCanceled": "취소됨",
  "settings.lifecycleCandidateStateExcluded": "제외됨",
  "settings.lifecycleCandidateStateBlocked": "차단됨",
  "settings.lifecycleCountdownDueNow": "지금 기한",
  "settings.lifecycleCountdownInMinutes": "{{count}}분 후",
  "settings.lifecycleCountdownInHours": "{{count}}시간 후",
  "settings.lifecycleCountdownInDays": "{{count}}일 후",
  "settings.lifecycleCountdownOverdueMinutes": "{{count}}분 지남",
  "settings.lifecycleCountdownOverdueHours": "{{count}}시간 지남",
  "settings.lifecycleCountdownOverdueDays": "{{count}}일 지남",

  // ── 수명 주기 규칙 — 실행과 기록 ──
  "settings.lifecycleRunScope": "범위",
  "settings.lifecycleRunScopeAll": "모든 규칙",
  "settings.lifecycleRunEvaluationNow": "지금 평가",
  "settings.lifecycleRunEvaluationRunning": "평가 중…",
  "settings.lifecycleRunActionsNow": "지금 작업 실행",
  "settings.lifecycleRunActionsRunning": "작업 실행 중…",
  "settings.lifecycleRunStarted": "실행을 시작했습니다.",
  "settings.lifecycleRunNotStarted":
    "아무것도 시작되지 않았습니다: {{message}}",
  "settings.lifecycleEvaluationRunsTitle": "평가 실행",
  "settings.lifecycleEvaluationRunsEmpty": "아직 기록된 평가 실행이 없습니다.",
  "settings.lifecycleActionRunsTitle": "작업 실행",
  "settings.lifecycleActionRunsEmpty": "아직 기록된 작업 실행이 없습니다.",
  "settings.lifecycleRunColStarted": "시작",
  "settings.lifecycleRunColStatus": "상태",
  "settings.lifecycleRunColCounts": "건수",
  "settings.lifecycleRunColDuration": "소요 시간",
  "settings.lifecycleRunCounts":
    "평가 {{evaluated}} · 일치 {{matched}} · 불일치 {{noMatch}} · 알 수 없음 {{unknown}} · 오류 {{errors}}",
  "settings.lifecycleRunDuration": "{{seconds}}초",
  "settings.lifecycleRunRevision": "리비전 {{revision}}",
  "settings.lifecycleRunStatusRunning": "실행 중",
  "settings.lifecycleRunStatusSucceeded": "성공",
  "settings.lifecycleRunStatusFailed": "실패",
  "settings.lifecycleRunStatusHeld": "보류",
  "settings.lifecycleRunStatusAlreadySatisfied": "이미 충족됨",
  "settings.lifecycleRunStatusSkipped": "건너뜀",
  "settings.lifecycleActionRunColAttempt": "시도",

  // ── 수명 주기 규칙 — 제외 ──
  "settings.lifecycleExclusionsTitle": "제외 목록",
  "settings.lifecycleExclusionsSubtitle":
    "수명 주기 규칙이 절대 건드리면 안 되는 타이틀입니다. 전역 제외는 모든 규칙에 적용됩니다.",
  "settings.lifecycleExclusionsEmpty": "제외 항목이 없습니다.",
  "settings.lifecycleExclusionColScope": "범위",
  "settings.lifecycleExclusionColReason": "사유",
  "settings.lifecycleExclusionColCreated": "추가됨",
  "settings.lifecycleExclusionScopeGlobal": "모든 규칙",
  "settings.lifecycleExclusionRemove": "제외 해제",
  "settings.lifecycleExclusionRemoved": "{{title}}의 제외를 해제했습니다.",
  "settings.lifecycleExclusionRemoving": "{{title}}의 제외를 해제할까요?",
  "settings.lifecycleExcludeTitle": "수명 주기 규칙에서 제외",
  "settings.lifecycleExcludeBody":
    "{{title}}은(는) 다음 평가부터 제외되고, 해당 후보는 제외 상태로 바뀝니다.",
  "settings.lifecycleExcludeScope": "범위",
  "settings.lifecycleExcludeScopeGlobal": "모든 규칙",
  "settings.lifecycleExcludeReason": "사유",
  "settings.lifecycleExcludeReasonPlaceholder":
    "이 타이틀을 제외하는 이유 (선택)",
  "settings.lifecycleExcludeConfirm": "제외",
  "settings.lifecycleExcluded":
    "{{title}}을(를) 수명 주기 규칙에서 제외했습니다.",
  "settings.refLifecycleSeasonId": "판단 중인 시즌의 ID입니다.",
  "settings.refLifecycleEpisodeId": "판단 중인 에피소드의 ID입니다.",
  "settings.refLifecycleStorageRootId": "설정된 루트의 ID입니다.",
  "move.dialogTitle": "타이틀 이동",
  "move.destinationLibrary": "대상 라이브러리",
  "move.destinationRoot": "대상 루트",
  "move.destinationRootPlaceholder": "루트 선택",
  "move.actionHeading": "이동 위치…",
  "move.actionDescription":
    "이 타이틀의 파일을 다른 루트 폴더 또는 다른 라이브러리로 이동합니다.",
  "move.actionButton": "이동…",
  "move.kindRootHeading": "다른 루트로 이동",
  "move.kindLibraryHeading": "다른 라이브러리로 이동",
  "move.noOtherRoots":
    "이 라이브러리에는 옮길 다른 루트 폴더가 없습니다. 라이브러리에 루트를 추가하거나 타이틀을 다른 라이브러리로 옮기세요.",
  "move.back": "뒤로",
  "move.next": "다음",
  "move.destinationRootHelp":
    "대상을 바꾸면 타이틀을 저장하는 대신 이동 절차가 열립니다.",
  "move.destinationNoSelection": "선택된 타이틀이 없습니다.",
  "move.destinationMixedSourceLibraries":
    "선택 항목이 여러 라이브러리에 걸쳐 있습니다. 라이브러리별로 이동하세요.",
  "move.destinationCrossLibraryNotice":
    "이 타이틀들은 현재 라이브러리를 떠나 {{library}}에 속하게 됩니다.",
  "move.destinationLibraryInMoveWorkflow":
    "대상 루트를 고른 뒤, 이동 워크플로에서 다른 라이브러리를 선택하세요.",
  "move.transferIntoLibrary": "{{library}}(으)로 이관됩니다.",
  "move.sameNameWarning":
    "{{library}}에는 이미 “{{title}}”이라는 타이틀이 있습니다. Scryer는 이름으로 병합하지 않으므로, 이 이관 후에는 같은 이름의 타이틀이 두 개 남습니다.",
  "move.ambiguousDestinationHelp":
    "대상 라이브러리의 여러 타이틀이 이 타이틀과 같은 식별 정보를 공유하며, Scryer는 그중 하나를 임의로 고르지 않습니다. 먼저 대상 라이브러리에서 식별 정보를 정리한 뒤 이 타이틀을 다시 이동하세요.",
  "move.ambiguousCandidateShared": "{{identities}} 공유",
  "move.mergeStatement":
    "“{{title}}”(으)로 병합됩니다. 두 타이틀이 하나가 되어 이 타이틀의 식별 정보는 흡수되고 “{{title}}”의 설정이 우선합니다.",
  "move.mergeSummaryHeading": "이 병합이 하는 일",
  "move.mergeNoDetails": "이 병합에서 그 밖에 옮겨지는 항목은 없습니다.",
  "move.mergeBlockedHeading":
    "이 병합을 실행할 수 없습니다: 다음 레코드를 옮길 수 없습니다.",
  "move.mergeCarried":
    "미디어 파일 {{files}}개와 기록 {{history}}개가 함께 옮겨집니다.",
  "move.mergeDropped":
    "병합되는 제목의 다른 레코드 {{count}}개는 넘겨받지 않고 제목과 함께 사라집니다.",
  "move.mergeRoleChangesHeading": "파일 {{demotions}}개가 추가 사본이 됩니다",
  "move.mergeRoleChangesHeadingPlain": "파일 역할",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "“{{title}}”에는 이 에피소드들의 기본 파일이 이미 있습니다. 들어오는 파일은 추가 사본으로 보관되며, 기존 파일은 교체되지 않습니다.",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "“{{title}}”에는 기본 파일이 이미 있습니다. 들어오는 파일은 추가 사본으로 보관되며, 기존 파일은 교체되지 않습니다.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "이 이동에 포함된 다른 파일이 이미 이 에피소드들의 기본 파일이므로, 이 파일들은 추가 사본으로 보관됩니다.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "이 이동에 포함된 다른 파일이 이미 기본 파일이므로, 이 파일은 추가 사본으로 보관됩니다.",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "이 파일들은 여기서는 두 에피소드에 등록되어 있지만 대상에서는 하나의 에피소드입니다. 대상에서는 각 파일이 한 번만 등록됩니다.",
  "move.mergeRoleUnnamedFile": "파일 {{id}}",
  "move.catalogOnlyFastPath":
    "이 타이틀에는 디스크상의 파일이 없으므로 카탈로그만 재할당됩니다. 아무것도 이동하지 않으며 모드를 고를 필요도 없습니다.",
  "move.selectDestinationPrompt": "계획을 보려면 대상 루트를 선택하세요.",
  "move.previewLoading": "계획을 만드는 중…",
  "move.previewFailed": "이동 미리보기에 실패했습니다.",
  "move.planChanged":
    "미리 본 이후 계획이 바뀌었습니다. 확인하기 전에 새 계획을 검토하세요.",
  "move.rePreview": "다시 미리보기",
  "move.summaryTitles": "타이틀",
  "move.summaryFiles": "파일",
  "move.summarySize": "총 크기",
  "move.sampledItems": "표본",
  "move.blockedHeading": "{{count}}개 타이틀은 아직 이동할 수 없습니다",
  "move.blockedHelp":
    "선택을 해제하면 나머지를 이동할 수 있습니다. 또는 해당 작업이 끝날 때까지 기다리세요.",
  "move.deselect": "선택 해제",
  "move.deselectedCount": "{{count}}개 타이틀을 이 이동에서 제외했습니다.",
  "move.restoreSelection": "선택 복원",
  "move.titleFileSummary": "파일 {{files}}개 · {{size}}",
  "move.freeSpaceRequired":
    "대상에 {{required}}가 필요하며 {{available}}가 남아 있습니다.",
  "move.freeSpaceUnknown": "알 수 없음",
  "move.freeSpaceInsufficient": "대상에 여유 공간이 충분하지 않습니다.",
  "move.startRefusedNoSpace":
    "대상에 이 이동을 수행할 여유 공간이 충분하지 않습니다. 공간을 확보하거나 더 적은 수의 작품을 이동한 후 다시 시도하세요.",
  "move.freeSpaceNotProbed": "대상 볼륨을 측정할 수 없었습니다.",
  "move.freeSpaceRecycleOtherVolume":
    "휴지통이 다른 볼륨에 있어 {{required}}가 필요합니다.",
  "move.typedConfirmationPrompt": "확인하려면 문구를 입력하세요",
  "move.confirm": "이동 시작",
  "move.startFailed": "이동을 시작하지 못했습니다.",
  "move.operationLoading": "작업을 불러오는 중…",
  "move.operationLoadFailed": "작업을 불러오지 못했습니다.",
  "move.operationMissing": "해당 작업은 더 이상 존재하지 않습니다.",
  "move.operationProgress": "타이틀 {{titles}} · 파일 {{files}} · {{bytes}}",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst":
    "{{from}}이(가) {{to}}와(과) 중복되어 제거됨",
  "move.cancelAction": "작업 취소",
  "move.cancelRequested":
    "취소를 요청했습니다. 다음 타이틀에서 작업이 멈춥니다.",
  "move.cancelNotPossible": "이 작업은 이미 끝났습니다.",
  "move.cancelFailed": "취소를 요청하지 못했습니다.",
  "move.cancelDraining": "다음 타이틀에서 중지",
  "move.resumeAction": "재개",
  "move.resumeRequested": "마지막으로 검증된 지점부터 재개합니다.",
  "move.resumeNotPossible": "이 작업은 재개할 수 없습니다.",
  "move.resumeFailed": "작업을 재개하지 못했습니다.",
  "move.class.ROOT_MOVE": "대상 루트로 이동",
  "move.class.CROSS_LIBRARY_TRANSFER": "다른 라이브러리로 전송",
  "move.class.CATALOG_ONLY": "카탈로그만(디스크에 파일 없음)",
  "move.class.NO_OP": "이미 대상에 있음",
  "move.class.NEEDS_RESOLUTION": "결정이 필요함",
  "move.class.INCOMPATIBLE": "이동할 수 없음",
  "move.planKind.MOVE": "이동",
  "move.planKind.RENAME": "이름 변경",
  "move.planKind.MERGE": "병합",
  "move.planKind.DEDUP": "동일 파일과 병합될 수 있음",
  "move.planKind.CATALOG_CHANGE": "카탈로그 변경",
  "move.planKind.ROLE_CHANGE": "역할 변경",
  "move.planKind.NO_OP": "변경 없음",
  "move.planKind.BLOCKED": "차단됨",
  "move.planKind.UNMANAGED_CONTENT": "관리되지 않는 콘텐츠",
  "move.planKind.WARNING": "경고",
  "move.operationState.QUEUED": "대기 중",
  "move.operationState.PREPARING": "준비 중",
  "move.operationState.MOVING": "이동 중",
  "move.operationState.VERIFYING": "검증 중",
  "move.operationState.RECONCILING": "정리 중",
  "move.operationState.CLEANING_UP": "정리 작업 중",
  "move.operationState.COMPLETED": "완료됨",
  "move.operationState.COMPLETED_WITH_WARNINGS": "경고와 함께 완료됨",
  "move.operationState.CANCELED": "취소됨",
  "move.operationState.FAILED": "실패함",
  "move.checkpointState.PENDING": "대기 중",
  "move.checkpointState.MOVING": "이동 중",
  "move.checkpointState.VERIFYING": "검증 중",
  "move.checkpointState.RECONCILING": "정리 중",
  "move.checkpointState.CLEANING_UP": "정리 작업 중",
  "move.checkpointState.COMPLETED": "완료됨",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "경고와 함께 완료됨",
  "move.checkpointState.SKIPPED": "건너뜀",
  "move.checkpointState.BLOCKED": "차단됨",
  "move.checkpointState.FAILED": "실패함",
  "move.operationType.FOLDER_REASSIGNMENT": "폴더 재할당",
  "move.operationType.ROOT_MOVE": "루트 이동",
  "move.operationType.ROOT_CHANGE": "루트 변경",
  "move.operationType.ROOT_CONSOLIDATION": "루트 통합",
  "move.operationType.CROSS_LIBRARY_TRANSFER": "라이브러리 간 전송",
  "move.toastPreparing": "준비 중…",
  "move.toastTitlesProgress": "{{current}} / {{total}}개 타이틀",
  "move.toastDoneSubtitle": "이동 완료 · {{count}}개 타이틀",
  "move.toastWarningsSubtitle": "경고와 함께 완료됨 · {{count}}개 타이틀",
  "move.toastWarningsChip": "일부 타이틀은 활동에서 확인이 필요합니다.",
  "move.toastFailedSubtitle": "이동 실패",
  "move.toastCanceledSubtitle": "이동 취소됨",
  "move.startedHeading":
    "이동을 시작했습니다. 활동에서 진행 상황을 확인하세요.",
  "move.viewInActivity": "활동에서 보기",
  "rootChange.rowAction": "루트 변경",
  "rootChange.unavailableWhileUnsaved":
    "저장하지 않은 루트 변경 사항을 먼저 저장하거나 취소하세요.",
  "rootChange.dialogTitle": "루트 변경",
  "rootChange.dialogDescription":
    "{path}에 있는 모든 것이 이동합니다. 루트 전체 작업은 어떤 타이틀도 남겨 둘 수 없습니다.",
  "rootChange.destinationHeading": "이 루트가 갈 곳",
  "rootChange.destinationNewPath": "새 경로",
  "rootChange.destinationNewPathHelp":
    "루트는 고유성과 타이틀 할당을 유지하며 경로만 바뀝니다.",
  "rootChange.destinationExistingRoot": "이 라이브러리의 다른 루트",
  "rootChange.destinationExistingRootHelp":
    "이 루트는 선택한 루트로 통합되고, 그 설정은 폐기됩니다.",
  "rootChange.destinationNoOtherRoots":
    "이 라이브러리에는 통합할 다른 루트가 없습니다.",
  "rootChange.destinationPathPlaceholder": "/mnt/new-disk/movies",
  "rootChange.planChanged":
    "미리 보기 이후 계획이 바뀌었습니다. 확정하기 전에 다시 미리 보세요.",
  "rootChange.previewFailed": "이 루트 변경을 미리 볼 수 없습니다.",
  "rootChange.previewing": "루트 전체를 읽는 중입니다.",
  "rootChange.preview": "미리 보기",
  "rootChange.confirm": "시작",
  "rootChange.startFailed": "이 루트 변경을 시작할 수 없습니다.",
  "rootChange.startedHeading":
    "루트 변경이 시작되었습니다. 활동에서 확인하세요.",
  "rootChange.viewInActivity": "활동에서 보기",
  "rootChange.identityKeepsRoot":
    "이 루트는 고유성과 {titles}개의 타이틀 할당을 모두 유지합니다.",
  "rootChange.identityKeepsDefault": "이 라이브러리의 기본 루트로 유지됩니다.",
  "rootChange.identityLosesDefault":
    "더 이상 이 라이브러리의 기본 루트가 아닙니다.",
  "rootChange.consolidationStatement":
    "이 루트의 타이틀 {titles}개가 모두 선택한 루트로 이동합니다.",
  "rootChange.consolidationRetiresConfiguration":
    "원본 루트의 설정은 모든 항목이 도착하고 휴지통 처리가 끝난 뒤에 폐기됩니다.",
  "rootChange.defaultTransfers":
    "대상 루트가 이 라이브러리의 기본이 되므로 새 콘텐츠는 그곳에 저장됩니다.",
  "rootChange.defaultStays": "이 라이브러리의 기본 루트는 바뀌지 않습니다.",
  "rootChange.accountingHeading": "이 루트의 모든 타이틀",
  "rootChange.accountingAssigned": "할당됨",
  "rootChange.accountingRelocating": "이동",
  "rootChange.accountingCatalogOnly": "카탈로그만",
  "rootChange.accountingBlocked": "차단됨",
  "rootChange.accountingDoesNotClose":
    "세부 수치가 합계와 맞지 않습니다. 이 계획을 확정하지 마세요.",
  "rootChange.blockedTitlesHeading":
    "{count}개의 타이틀이 이 작업에 포함될 수 없습니다.",
  "rootChange.blockedTitlesNoExclude":
    "시작하기 전에 해결하세요. 루트 전체 작업은 어떤 타이틀도 남겨 둘 수 없습니다.",
  "rootChange.groupsHeading": "이 통합이 하는 일",
  "rootChange.group.movingIntoUnusedFolders": "빈 폴더로",
  "rootChange.group.mergingWithDestinationTitles": "병합",
  "rootChange.group.folderNameCollisions": "폴더 이름 사용 중",
  "rootChange.group.mediaCollisions": "미디어 이름 사용 중",
  "rootChange.group.dedupEligibleFiles": "동일할 수 있음",
  "rootChange.group.companionCollisions": "보조 파일 이름 사용 중",
  "rootChange.group.untrackedSourceEntries": "원본의 미추적 항목",
  "rootChange.renamedFoldersHeading": "이름이 바뀌는 폴더",
  "rootChange.renamedFoldersSampled": "여기에는 앞부분 폴더만 표시됩니다.",
  "rootChange.contentHeading": "이 루트에 있는 것",
  "rootChange.contentManaged": "추적 중인 미디어",
  "rootChange.contentCompanions": "보조 파일",
  "rootChange.contentUnknown": "설명되지 않음",
  "rootChange.contentSampled": "여기에는 앞부분 항목만 표시됩니다.",
  "rootChange.unknownContentHelp":
    "아무것도 추적하지 않는 콘텐츠가 {bytes} 있습니다. 옮기지도 삭제하지도 않으며, 그래서 이전 위치가 남습니다.",
  "rootChange.retirementHeading": "이후의 이전 위치",
  "rootChange.retirementEmptyDirectoriesOnly":
    "빈 디렉터리만 제거됩니다: {count}개.",
  "rootChange.retirementVerificationFirst":
    "대상 사본이 검증되기 전에는 원본에서 아무것도 제거되지 않습니다.",
  "rootChange.retirementRetainedHeading": "내용과 함께 남는 항목:",
  "rootChange.retirementBlockedHeading":
    "다음이 해결될 때까지 이전 위치는 유지됩니다:",
  "rootChange.retirementPermitted":
    "이전 위치를 폐기하는 데 걸림돌이 없습니다.",
  "rootChange.verificationStatement":
    "원본을 휴지통으로 보내기 전에 파일 {files}개({bytes})를 대상에서 전부 검증합니다.",
  "rootChange.insufficientSpace":
    "대상에 필요한 {required}의 여유 공간이 없습니다.",
  "rootChange.typedConfirmationPrompt": "확인하려면 문구를 입력하세요",
  "rootChange.reason.root_identity_retained":
    "루트는 고유성을 유지하며 경로만 바뀝니다.",
  "rootChange.reason.catalog_only_root_change":
    "추적 중인 파일이 없어 카탈로그 재할당만 이루어집니다.",
  "rootChange.reason.title_blocked_for_root_change":
    "이 타이틀은 아직 루트 변경에 포함될 수 없습니다.",
  "rootChange.reason.unknown_root_content":
    "어떤 타이틀도 설명하지 못하는 루트의 콘텐츠입니다.",
  "rootChange.reason.source_retirement_blocked":
    "이전 위치는 아직 폐기할 수 없습니다.",
  "rootChange.reason.file_outside_title_folder":
    "타이틀 폴더 밖에 있는 추적 파일입니다.",
  "rootChange.reason.hardlinked_source":
    "원본 파일에 다른 하드 링크가 있으며, 이동을 따라가지 않습니다.",
  "rootChange.reason.roots_consolidated":
    "이 루트의 모든 타이틀이 대상 루트로 이동합니다.",
  "rootChange.reason.default_root_transferred":
    "대상 루트가 이 라이브러리의 기본이 됩니다.",
  "rootChange.reason.moves_into_unused_folder":
    "아무도 쓰지 않는 폴더로 이동합니다.",
  "rootChange.reason.merges_with_destination_title":
    "고유성을 공유하는 대상 타이틀과 병합됩니다.",
  "rootChange.reason.folder_name_uniqued":
    "대상에서 폴더 이름이 사용 중이라 이 폴더의 이름을 바꿉니다.",
  "rootChange.reason.catalog_only_consolidation":
    "추적 중인 파일이 없어 카탈로그 재할당만 이루어집니다.",
  "rootChange.reason.destination_folder_exists": "대상 폴더가 이미 존재합니다.",
  "rootChange.retirementBlocker.blocked_titles":
    "일부 타이틀이 이 작업에 포함될 수 없습니다.",
  "rootChange.retirementBlocker.unexplained_source_content":
    "아무것도 설명하지 못하는 원본의 콘텐츠입니다.",
  "rootChange.refusal.root_change_path_not_absolute": "절대 경로를 입력하세요.",
  "rootChange.refusal.root_change_paths_overlap":
    "새 경로가 이전 경로 안에 있거나 그 반대입니다.",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "이 루트는 심볼릭 링크입니다. 먼저 실제 디렉터리를 가리키게 하세요.",
  "rootChange.refusal.root_change_source_root_unavailable":
    "지금 이 루트를 읽을 수 없어 내용을 계획할 수 없습니다.",
  "rootChange.refusal.root_change_destination_not_empty":
    "새 경로에 이미 콘텐츠가 있습니다. 비어 있거나 새로운 디렉터리를 선택하세요.",
  "rootChange.refusal.root_change_destination_parent_missing":
    "새 경로의 상위 디렉터리가 없습니다.",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "그 경로는 이미 다른 라이브러리의 루트로 설정되어 있습니다.",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "그 경로는 사용자 지정 휴지통과 겹칩니다. 휴지통을 포함하거나 휴지통 안에 있는 경로는 사용할 수 없습니다.",
  "rootChange.refusal.root_change_mode_not_supported":
    "루트 변경은 항상 파일을 옮깁니다. '파일이 이미 있음'은 여기서 제공되지 않습니다.",
  "rootChange.refusal.root_consolidation_path_not_absolute":
    "절대 경로를 입력하세요.",
  "rootChange.refusal.root_consolidation_same_root":
    "루트를 자기 자신으로 통합할 수 없습니다.",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "이 루트 중 하나가 다른 하나의 안에 있습니다.",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "이 루트는 심볼릭 링크입니다. 먼저 실제 디렉터리를 가리키게 하세요.",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "지금 이 루트를 읽을 수 없어 내용을 계획할 수 없습니다.",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "지금 대상 루트를 읽을 수 없어 이미 들어 있는 내용을 기준으로 계획할 수 없습니다.",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    "통합은 항상 파일을 옮깁니다. '파일이 이미 있음'은 여기서 제공되지 않습니다.",
  "indexerSearch.queryPlaceholder": "모든 인덱서에서 릴리스 검색…",
  "indexerSearch.scope.indexers": "인덱서",
  "indexerSearch.scope.indexersAll": "전체 ({{count}})",
  "indexerSearch.scope.indexersSome": "{{count}}개 선택됨",
  "indexerSearch.scope.indexersAllOption": "모든 인덱서",
  "indexerSearch.scope.categories": "카테고리",
  "indexerSearch.advanced": "고급",
  "indexerSearch.advanced.minSize": "최소 크기",
  "indexerSearch.advanced.maxSize": "최대 크기",
  "indexerSearch.advanced.minSeeders": "최소 시더",
  "indexerSearch.advanced.maxAge": "최대 경과",
  "indexerSearch.advanced.limit": "결과 제한",
  "indexerSearch.unit.gib": "GiB",
  "indexerSearch.unit.days": "일",
  "indexerSearch.unit.perIndexer": "인덱서당",
  "indexerSearch.saveSearch": "저장됨",
  "indexerSearch.saveCurrentSearch": "현재 검색 저장",
  "indexerSearch.savedSearchesEmpty": "저장된 검색이 아직 없습니다.",
  "indexerSearch.health.releases": "릴리스 {{count}}개",
  "indexerSearch.health.indexers": "인덱서 {{answered}}/{{total}}",
  "indexerSearch.health.elapsed": "{{seconds}}초",
  "indexerSearch.health.stillSearching": "{{total}}개 중 {{count}}개 검색 중",
  "indexerSearch.health.failed": "실패",
  "indexerSearch.health.coolingDown": "대기 중",
  "indexerSearch.health.skipped": "건너뜀",
  "indexerSearch.skipReason.indexerDisabled": "인덱서가 비활성화됨",
  "indexerSearch.skipReason.temporarilyDisabled": "일시적으로 비활성화됨",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "{{time}}까지 일시적으로 비활성화됨",
  "indexerSearch.skipReason.backedOff": "최근 오류로 대기 중",
  "indexerSearch.skipReason.backedOffUntil": "{{time}}까지 대기 중",
  "indexerSearch.skipReason.noTextSearch": "텍스트 검색을 지원하지 않음",
  "indexerSearch.health.retryFailed": "실패한 항목 재시도",
  "indexerSearch.refine.title": "좁히기",
  "indexerSearch.refine.reset": "초기화",
  "indexerSearch.facet.protocol": "프로토콜",
  "indexerSearch.facet.resolution": "해상도",
  "indexerSearch.facet.source": "소스",
  "indexerSearch.facet.videoCodec": "비디오 코덱",
  "indexerSearch.facet.audioCodec": "오디오 코덱",
  "indexerSearch.facet.audioChannels": "오디오 채널",
  "indexerSearch.facet.audio": "오디오 및 HDR",
  "indexerSearch.facet.flags": "플래그",
  "indexerSearch.facet.indexer": "인덱서",
  "indexerSearch.facet.size": "크기",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "{{count}}개 표시",
  "indexerSearch.sort.label": "정렬",
  "indexerSearch.column.release": "릴리스",
  "indexerSearch.column.indexer": "인덱서",
  "indexerSearch.column.size": "크기",
  "indexerSearch.column.age": "경과",
  "indexerSearch.column.peers": "피어",
  "indexerSearch.row.select": "릴리스 선택",
  "indexerSearch.row.grab": "가져오기",
  "indexerSearch.row.download": "파일 다운로드",
  "indexerSearch.download.unavailable":
    "이 릴리스는 마그넷 링크여서 내려받을 파일이 없습니다",
  "indexerSearch.row.expand": "세부 정보 표시",
  "indexerSearch.row.collapse": "세부 정보 숨기기",
  "indexerSearch.row.grabs": "{{count}}회 가져옴",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "릴리스 세부 정보",
  "indexerSearch.detail.publishDate": "게시일",
  "indexerSearch.detail.releaseGroup": "릴리스 그룹",
  "indexerSearch.detail.openOnIndexer": "인덱서에서 열기",
  "indexerSearch.detail.notAvailable": "제공되지 않음",
  "indexerSearch.age.hours": "{{count}}시간",
  "indexerSearch.age.days": "{{count}}일",
  "indexerSearch.age.months": "{{count}}개월",
  "indexerSearch.age.years": "{{count}}년",
  "indexerSearch.footer.selected": "{{count}}개 선택됨",
  "indexerSearch.footer.grabSelected": "선택 항목 가져오기",
  "indexerSearch.footer.downloadSelected": "{{count}}개 다운로드",
  "indexerSearch.empty.prompt": "검색어를 입력해 인덱서를 검색하세요.",
  "indexerSearch.empty.searching": "인덱서 검색 중…",
  "indexerSearch.empty.noResults": "일치하는 릴리스가 없습니다.",
  "grabDialog.title.one": "릴리스 가져오기",
  "grabDialog.title.many": "릴리스 {{count}}개 가져오기",
  "grabDialog.summary.mix": "혼합",
  "grabDialog.summary.mixed": "선택한 릴리스 {{count}}개",
  "grabDialog.assign.label": "제목에 할당",
  "grabDialog.assign.placeholder": "라이브러리 제목 검색…",
  "grabDialog.assign.count": "제목 {{total}}개 중 {{shown}}개",
  "grabDialog.assign.loading": "제목을 검색하는 중…",
  "grabDialog.assign.empty": "일치하는 라이브러리 제목이 없습니다.",
  "grabDialog.gap.missing": "{{count}}개 없음",
  "grabDialog.gap.complete": "완료",
  "grabDialog.gap.wanted": "필요함",
  "grabDialog.season": "시즌",
  "grabDialog.episode": "에피소드",
  "grabDialog.episodic.help":
    "둘 다 비워 두면 Scryer가 릴리스 이름에서 시즌과 에피소드를 읽습니다.",
  "grabDialog.episodic.incomplete":
    "시즌과 에피소드를 함께 입력하거나 둘 다 비워 두세요.",
  "grabDialog.client": "다운로드 클라이언트",
  "grabDialog.client.placeholder": "다운로드 클라이언트 선택",
  "grabDialog.client.none": "활성화된 다운로드 클라이언트가 없습니다.",
  "grabDialog.importPath": "가져오기 경로",
  "grabDialog.importPath.clientDefault": "다운로드 클라이언트 기본값",
  "grabDialog.option.replace": "기존 파일을 이 릴리스로 교체",
  "grabDialog.option.acknowledge":
    "이 릴리스가 {{codes}}에 의해 거부된 것을 이해합니다",
  "grabDialog.conflict": "{{name}}에는 이미 진행 중인 다운로드가 있습니다.",
  "grabDialog.status.unlinked": "{{name}}을(를) {{client}}(으)로 보냈습니다",
  "grabDialog.status.failed": "{{name}}: {{reason}}",
  "grabDialog.error.expired":
    "이 릴리스는 더 이상 진행 중인 검색에 없습니다. 검색을 다시 실행하세요.",
  "grabDialog.error.additionalScope":
    "{{name}}은(는) 여러 에피소드를 포함하므로 추가 파일로 대기열에 넣을 수 없습니다. 영화나 단일 에피소드만 가능합니다.",

  // ── 요청 규칙 ─────────────────────────────────────────────────────
  "settings.requestRules": "요청 규칙",
  "settings.noRequestRulesFound": "아직 요청 규칙이 없습니다.",
  "settings.requestRuleLibraries": "라이브러리",
  "settings.requestRuleLibrariesAll": "모든 라이브러리",
  "settings.requestRuleLibrariesHelp":
    "모든 항목을 선택하지 않으면 이 규칙이 모든 라이브러리의 요청에 적용됩니다.",
  "settings.requestRuleCopy": "규칙 복사",
  "settings.requestRuleCreate": "규칙 만들기",
  "settings.requestRuleUpdate": "규칙 업데이트",
  "settings.requestRuleCreateNew": "새 요청 규칙",
  "settings.requestRuleCreated":
    "요청 규칙을 만들었습니다. 활성화하기 전까지는 비활성 상태입니다.",
  "settings.requestRuleUpdated": "요청 규칙을 업데이트했습니다.",
  "settings.requestRuleDeleted": "요청 규칙 {{name}}을(를) 삭제했습니다.",
  "settings.requestRuleDeleting":
    "요청 규칙 {{name}}을(를) 삭제할까요? 기록된 결정은 유지됩니다.",
  "settings.requestRuleValidationRequired":
    "요청 규칙에는 이름과 매처가 필요합니다.",
  "settings.requestRuleConfirmDiscardTitle": "저장하지 않은 변경을 버릴까요?",
  "settings.requestRuleConfirmDiscardDescription":
    "편집기의 매처가 저장되지 않았습니다. 계속하면 대체됩니다.",
  "settings.requestPreviewTitle": "이 규칙을 요청으로 시험하기",
  "settings.requestPreviewSubtitle":
    "직접 설명한 요청에 매처 하나를 실행합니다. 제출되지도 기록되지도 않습니다.",
  "settings.requestPreviewRuleSelect": "규칙",
  "settings.requestPreviewRuleSelectPlaceholder": "규칙 선택",
  "settings.requestPreviewUser": "요청자",
  "settings.requestPreviewUserPlaceholder": "계정 선택",
  "settings.requestPreviewLibrary": "라이브러리",
  "settings.requestPreviewLibraryPlaceholder": "라이브러리 선택",
  "settings.requestPreviewProfile": "품질 프로필",
  "settings.requestPreviewProfilePlaceholder": "프로필 선택",
  "settings.requestPreviewMonitor": "모니터링",
  "settings.requestPreviewLease": "보관 기간",
  "settings.requestPreviewLeaseDays": "일수",
  "settings.requestPreviewMedia": "미디어",
  "settings.requestPreviewMediaPlaceholder": "제목 검색",
  "settings.requestPreviewMediaSelected": "{{title}}을(를) 사용합니다.",
  "settings.requestPreviewRun": "미리보기 실행",
  "settings.requestPreviewRunning": "실행 중…",
  "settings.requestPreviewMetadataPartial": "메타데이터 불완전",
  "settings.requestPreviewShowInput": "매처가 본 입력 보기",
  "settings.requestPreviewHideInput": "입력 숨기기",
  "settings.requestPreviewInputUnavailable":
    "입력 문서를 다시 읽을 수 없었습니다.",
  "settings.requestDecisionsTitle": "최근 결정",
  "settings.requestNavRules": "규칙",
  "settings.requestNavTry": "요청으로 시험",
  "settings.requestNavDecisions": "결정",
  "settings.requestDecisionsOutcomeFilter": "결과",
  "settings.requestDecisionsOutcomeAll": "모든 결과",
  "settings.requestDecisionsColTime": "평가 시각",
  "settings.requestDecisionsColOutcome": "결과",
  "settings.requestDecisionsColVotes": "투표",
  "settings.requestDecisionsColReasons": "사유",
  "settings.requestDecisionsEmpty": "기록된 결정이 아직 없습니다.",
  "settings.requestDecisionsPolicySaid": "규칙의 판단은 {{outcome}}이었습니다.",
  "settings.requestDecisionNoVotes": "투표한 규칙이 없습니다.",
  "settings.requestDecisionHeld": "보류",
  "search.keepFor": "보관 기간",
  "search.keepForForever": "영구",
  "search.keepForDays": "{{count}}일",
  "search.keepForCustom": "일수 지정…",
  "search.keepForCustomLabel": "보관할 일수",
  "search.keepForHelp":
    "Scryer가 이 미디어를 보관하는 기간입니다. 기간이 지나면 수명 주기 규칙이 삭제할 수 있습니다. 영구 보관은 만료되지 않습니다.",
  // Title tags: the administrator-defined registry in Settings, the per-title
  // picker, the bulk pickers, and the catalog filter.
  "settings.titleTags": "태그",
  "settings.titleTagsExisting": "정의된 태그",
  "settings.titleTagsHelp":
    "여기에서 정의한 태그만 타이틀에 적용할 수 있습니다. 태그 이름을 바꾸면 그 태그를 가진 모든 타이틀과 지연 프로필이 함께 바뀌고, 삭제하면 모든 타이틀에서 제거됩니다.",
  "settings.titleTagsNone": "아직 정의된 태그가 없습니다.",
  "settings.titleTagsLoadError": "태그를 불러오지 못했습니다.",
  "settings.titleTagLabelLabel": "라벨",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp":
    "소문자로 저장되며 여분의 공백은 제거됩니다. 최대 64자입니다.",
  "settings.titleTagDescriptionLabel": "설명",
  "settings.titleTagDescriptionPlaceholder": "이 태그의 용도(선택 사항)",
  "settings.titleTagTitleCount": "타이틀",
  "settings.titleTagCreate": "태그 정의",
  "settings.titleTagCreateNew": "새 태그 정의",
  "settings.titleTagEdit": "태그 편집",
  "settings.titleTagSaved": "태그를 저장했습니다.",
  "settings.titleTagSaveError": "태그를 저장하지 못했습니다.",
  "settings.titleTagDeleteError": "태그를 삭제하지 못했습니다.",
  "settings.titleTagDeleted":
    "{{count}}개 타이틀에서 {{label}}을(를) 삭제했습니다.",
  "settings.titleTagDeleteConfirmTitle": "태그 삭제",
  "settings.titleTagDeleteConfirm":
    "{{label}}은(는) {{count}}개 타이틀에 있습니다. 삭제하면 해당 타이틀 전부와 이 태그로 필터링하는 지연 프로필에서 제거됩니다. 이 태그를 지정한 규칙은 더 이상 일치하지 않습니다.",
  "settings.titleTagLabelRequired": "태그 라벨을 입력하세요.",
  "settings.titleTagLabelReserved":
    "라벨은 scryer:로 시작할 수 없습니다. 이 접두사는 Scryer가 직접 기록하는 설정용으로 예약되어 있습니다.",
  "settings.titleTagLabelTooLong": "라벨은 최대 64자입니다.",
  "settings.titleTagLabelInvalid": "라벨에는 제어 문자를 포함할 수 없습니다.",
  "settings.titleTagRenameSummary":
    "{{label}}(으)로 이름을 바꿨습니다. 타이틀 {{titles}}개, 시리즈 영화 {{seriesMovies}}개, 지연 프로필 {{delayProfiles}}개를 갱신했습니다.",
  "settings.titleTagRenameWarning":
    "규칙 소스는 다시 작성되지 않으므로 규칙 참조 {{count}}개가 여전히 이전 라벨 {{label}}을(를) 가리키며 더 이상 일치하지 않습니다: {{references}}.",
  "settings.titleTagReferenceLifecycleRuleSets":
    "수명 주기 규칙 세트 {{count}}개",
  "settings.titleTagReferenceReleaseRuleSets": "릴리스 규칙 세트 {{count}}개",
  "settings.titleTagReferenceManagedTagFilters": "관리형 태그 필터 {{count}}개",
  "settings.titleTagReferenceRequestRuleSets": "요청 규칙 세트 {{count}}개",
  "title.tagsLabel": "태그",
  "title.tagsNone": "태그 없음",
  "title.tagsAdd": "태그 추가…",
  "title.tagsRemove": "{{label}} 제거",
  "title.tagsEmptyRegistry":
    "No tags are defined yet. An administrator defines them in Settings > Tags.",
  "title.bulkAddTags": "태그 추가",
  "title.bulkRemoveTags": "태그 제거",
  "title.catalogFilters.themes": "테마",
  "title.catalogFilters.selectThemes": "테마 선택...",
  "title.catalogFilters.userTags": "태그",
  "title.catalogFilters.selectUserTags": "태그 선택...",

  // Series-movie tags and the lifecycle tag actions (WP4). The long-form
  // sentences carry the English string where no translation is available yet,
  // the same way the WP3 block above does.
  "settings.titleTagSeriesMovieCount": "시리즈 영화",
  "settings.lifecycleActionAddTags": "태그 추가",
  "settings.lifecycleActionRemoveTags": "태그 제거",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "삭제 대상 태그",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    'Caution: this template deletes the title and its files. It matches anything carrying the "remove" tag, after a week\'s grace, so tagging a title by hand is the whole trigger and untagging it inside the week calls the deletion off. Define "remove" in Settings > Tags first.',
  "settings.lifecycleTemplateFlagForReviewTitle": "검토 표시",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "Adds the needs-review tag to anything imported more than a year ago, so a person can decide what to do with it. Nothing is deleted.",

  "mediaFile.allInfo": "Info",
  "mediaFile.noAnalysis": "No native analysis recorded for this file yet.",
  "mediaInfo.sectionFile": "File",
  "mediaInfo.sectionVideo": "Video",
  "mediaInfo.sectionAudio": "Audio tracks",
  "mediaInfo.sectionSubtitles": "Subtitle tracks",
  "mediaInfo.sectionCaptions": "Caption services",
  "mediaInfo.sectionRelease": "Release",
  "mediaInfo.sectionChapters": "Chapters",
  "mediaInfo.sectionAttachments": "Attachments",
  "mediaInfo.path": "Path",
  "mediaInfo.size": "Size",
  "mediaInfo.container": "Container",
  "mediaInfo.duration": "Duration",
  "mediaInfo.chapterCount": "Chapters",
  "mediaInfo.scanStatus": "Scan status",
  "mediaInfo.role": "Role",
  "mediaInfo.added": "Added",
  "mediaInfo.originalPath": "Original path",
  "mediaInfo.releaseHash": "Release hash",
  "mediaInfo.resolution": "Resolution",
  "mediaInfo.videoCodec": "Codec",
  "mediaInfo.profile": "Profile",
  "mediaInfo.bitDepth": "Bit depth",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "Frame rate",
  "mediaInfo.videoBitrate": "Video bitrate",
  "mediaInfo.pixelFormat": "Pixel format",
  "mediaInfo.fieldOrder": "Field order",
  "mediaInfo.aspectRatio": "Aspect ratio",
  "mediaInfo.rotation": "Rotation",
  "mediaInfo.color": "Color primaries / transfer / matrix",
  "mediaInfo.contentLight": "Content light MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "Mastering display luminance",
  "mediaInfo.dolbyVision": "Dolby Vision profile",
  "mediaInfo.sceneName": "Scene name",
  "mediaInfo.releaseGroup": "Release group",
  "mediaInfo.sourceType": "Source",
  "mediaInfo.parsedResolution": "Parsed resolution",
  "mediaInfo.parsedVideoCodec": "Parsed video codec",
  "mediaInfo.parsedAudioCodec": "Parsed audio codec",
  "mediaInfo.edition": "Edition",
  "mediaInfo.indexer": "Indexer",
  "mediaInfo.grabbedTitle": "Grabbed release",
  "mediaInfo.grabbedAt": "Grabbed at",
  "mediaInfo.acquisitionScore": "Acquisition score",
  "mediaInfo.sectionReleaseListing": "Release listing",
  "mediaInfo.listingPublishedAt": "Published",
  "mediaInfo.listingAgeAtGrab": "Age at grab",
  "mediaInfo.listingAgeDays": "{{count}} days",
  "mediaInfo.listingThumbsUp": "Votes up",
  "mediaInfo.listingThumbsDown": "Votes down",
  "mediaInfo.listingPasswordProtected": "Password protected",
  "mediaInfo.listingIndexerLanguages": "Indexer languages",
  "mediaInfo.listingCapturedAt": "Captured at",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "Language",
  "mediaInfo.colCodec": "Codec",
  "mediaInfo.colProfile": "Profile",
  "mediaInfo.colChannels": "Channels",
  "mediaInfo.colBitrate": "Bitrate",
  "mediaInfo.colSampleRate": "Sample rate",
  "mediaInfo.colSampleDepth": "Sample depth",
  "mediaInfo.colRoles": "Roles",
  "mediaInfo.colName": "Name",
  "mediaInfo.inferredLanguageFootnote":
    "트랙에 언어 필드가 없어 트랙 이름에서 추정했습니다.",
  "mediaInfo.colForced": "Forced",
  "mediaInfo.colDefault": "Default",
  "mediaInfo.colStart": "Start",
  "mediaInfo.colEnd": "End",
  "mediaInfo.colTitle": "Title",
  "mediaInfo.colType": "Type",
  "mediaInfo.colSize": "Size",
  "mediaInfo.roleDefault": "Default",
  "mediaInfo.roleForced": "Forced",
  "mediaInfo.roleOriginal": "Original",
  "nav.lists": "목록",
  "lists.commandDescription":
    "공개 목록과 차트를 팔로우하고 작품을 자동으로 추가합니다.",
  "lists.tab.public": "공개 목록",
  "lists.tab.exclusions": "제외",
  "lists.exclusions.commandDescription":
    "어떤 목록도 추가할 수 없는 작품입니다.",
  "lists.action.retry": "다시 시도",
  "lists.action.syncAll": "모두 동기화",
  "lists.action.syncNow": "지금 동기화",
  "lists.action.unfollow": "팔로우 해제",
  "lists.url.label": "URL로 목록 팔로우",
  "lists.url.placeholder": "목록 또는 차트 URL 붙여넣기",
  "lists.url.submit": "목록 확인",
  "lists.url.help": "지원되는 제공자의 목록 주소를 붙여넣으세요.",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "Scryer가 팔로우할 수 없는 주소입니다. 지원되는 목록은 아래 제공자 카탈로그에서 확인하세요.",
  "lists.followed.heading": "팔로우 중인 목록",
  "lists.followed.empty": "아직 팔로우 중인 공개 목록이 없습니다.",
  "lists.followed.emptyManager":
    "아직 공개 목록이 없습니다. 위에 URL을 붙여넣거나 아래 카탈로그에서 고르세요.",
  "lists.table.list": "목록",
  "lists.table.coverage": "보유율",
  "lists.table.mode": "모드",
  "lists.table.lastSync": "마지막 동기화",
  "lists.table.neverSynced": "아직 동기화 안 됨",
  "lists.catalog.heading": "목록 둘러보기",
  "lists.catalog.providers": "목록 제공자",
  "lists.catalog.empty": "설치된 목록 제공자가 없습니다.",
  "lists.catalog.follow": "팔로우",
  "lists.catalog.every": "{{interval}}마다 동기화",
  "lists.catalog.auth.memberAccount": "멤버 계정",
  "lists.catalog.auth.serverKey": "서버 API 키",
  "lists.interval.minutes": "{{count}}분",
  "lists.interval.hours": "{{count}}시간",
  "lists.interval.days": "{{count}}일",
  "lists.kind.movie": "영화",
  "lists.kind.series": "시리즈",
  "lists.kind.anime": "애니메이션",
  "lists.mode.add": "추가",
  "lists.mode.hold": "승인 대기로 보류",
  "lists.mode.request": "요청",
  "lists.mode.discover": "디스커버에만 표시",
  "lists.modeHelp.add":
    "새 작품을 종류별로 선택한 모니터링 설정으로 추가합니다. 모니터링 중인 작품은 검색하고, 모니터링하지 않는 작품은 검색하지 않습니다.",
  "lists.modeHelp.hold":
    "새 작품마다 대기 중인 요청을 만들어 누군가 승인하도록 합니다.",
  "lists.modeHelp.request": "멤버 대신 새 작품을 요청합니다.",
  "lists.modeHelp.discover": "아무것도 추가하지 않고 목록의 작품만 기록합니다.",
  "lists.mode.discoverUnavailable":
    "목록이 디스커버에 표시되면 사용할 수 있습니다.",
  "lists.onLeave.keep": "작품 유지",
  "lists.onLeave.log": "기록만",
  "lists.onLeave.unmonitor": "모니터링 해제",
  "lists.onLeave.tag": "태그 추가",
  "lists.syncState.ok": "동기화됨",
  "lists.syncState.new": "아직 동기화 안 됨",
  "lists.syncState.fail": "동기화 실패",
  "lists.syncState.off": "일시 중지됨",
  "lists.membershipState.inLibrary": "라이브러리에 있음",
  "lists.membershipState.added": "추가됨",
  "lists.membershipState.requested": "요청됨",
  "lists.membershipState.held": "승인 대기",
  "lists.membershipState.rejected": "거절됨",
  "lists.membershipState.filtered": "필터됨",
  "lists.membershipState.excluded": "제외됨",
  "lists.membershipState.unresolved": "일치 항목 없음",
  "lists.membershipState.blockedPermission": "권한 없음",
  "lists.membershipState.discover": "디스커버 전용",
  "lists.membershipState.pending": "대기 중",
  "lists.runOutcome.succeeded": "성공",
  "lists.runOutcome.failed": "실패",
  "lists.runOutcome.skipped": "건너뜀",
  "lists.counts.inLibrary": "라이브러리에 있음",
  "lists.counts.added": "추가됨",
  "lists.counts.requested": "요청됨",
  "lists.counts.held": "보류됨",
  "lists.counts.filtered": "필터됨",
  "lists.counts.excluded": "제외됨",
  "lists.counts.unresolved": "일치 항목 없음",
  "lists.counts.empty": "아직 동기화된 항목 없음",
  "lists.follow.title": "목록 팔로우",
  "lists.follow.editTitle": "목록 편집",
  "lists.follow.submit": "목록 팔로우",
  "lists.follow.sourceHeading": "목록 정보",
  "lists.follow.order": "목록 순서",
  "lists.follow.orderHint": "제목을 이 순서대로 목록에서 읽습니다.",
  "lists.follow.orderUnset": "기본 순서",
  "lists.follow.order.rank": "목록 자체 순위",
  "lists.follow.order.added": "추가한 날짜",
  "lists.follow.order.released": "출시일",
  "lists.follow.name": "이름",
  "lists.follow.kinds": "포함",
  "lists.follow.modeHeading": "새 작품이 올라오면",
  "lists.follow.routesHeading": "작품을 추가할 위치",
  "lists.follow.filtersHeading": "필터",
  "lists.follow.syncHeading": "동기화",
  "lists.follow.maxPerSync": "동기화당 최대 작품 수",
  "lists.follow.maxPerSyncPlaceholder": "제한 없음",
  "lists.follow.onLeave": "작품이 목록에서 빠지면",
  "lists.follow.problem.name": "목록 이름을 입력하세요.",
  "lists.follow.problem.kinds": "작품 종류를 하나 이상 포함하세요.",
  "lists.follow.problem.mode": "새 작품을 어떻게 처리할지 선택하세요.",
  "lists.follow.problem.route": "포함한 종류마다 라이브러리를 선택하세요.",
  "lists.follow.problem.maxPerSync": "제한은 1 이상이어야 합니다.",
  "lists.follow.problem.params": "필수 목록 정보를 입력하세요.",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary": "이 종류의 작품을 관리하는 라이브러리가 없습니다.",
  "lists.filter.rating": "최소 평점",
  "lists.filter.ratingScale": "평점 출처",
  "lists.filter.ratingPlaceholder": "제한 없음",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "공개 연도",
  "lists.filter.yearFrom": "시작",
  "lists.filter.yearTo": "끝",
  "lists.filter.excludeGenres": "제외할 장르",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
  "lists.filter.languages": "원어",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "공개된 작품만",
  "lists.filter.releasedOnlyHelp":
    "아직 공개되지 않은 작품은 건너뜁니다. 동기화할 때마다 다시 확인합니다.",
  "lists.preview.heading": "미리 보기",
  "lists.preview.nextSyncHeading": "다음 동기화에서 추가될 항목",
  "lists.preview.run": "미리 보기",
  "lists.preview.failed": "이 목록을 미리 볼 수 없습니다.",
  "lists.preview.total": "목록",
  "lists.preview.inLibrary": "라이브러리에 있음",
  "lists.preview.wouldAdd": "추가 예정",
  "lists.preview.filtered": "필터됨",
  "lists.preview.excluded": "제외됨",
  "lists.preview.unresolved": "일치 없음",
  "lists.preview.unresolvedHelp":
    "{{count}}개 작품은 아직 일치 항목을 찾지 못했습니다. 동기화할 때마다 다시 시도합니다.",
  "lists.preview.wouldAddHeading": "다음 동기화에서 추가될 작품",
  "lists.preview.nothingToAdd": "지금은 새로 추가할 항목이 없습니다.",
  "lists.detail.coverage": "보유율",
  "lists.detail.settings": "설정",
  "lists.detail.interval": "일정",
  "lists.detail.nextSync": "다음 동기화",
  "lists.detail.noCap": "제한 없음",
  "lists.detail.openAtProvider": "제공자에서 열기",
  "lists.detail.pausedUntil":
    "제공자가 Scryer에 요청 속도를 줄이도록 요청했습니다. {{time}} 이후 동기화를 재개합니다.",
  "lists.detail.titles": "작품 ({{count}})",
  "lists.detail.title": "작품",
  "lists.detail.state": "상태",
  "lists.detail.noTitles": "아직 기록된 작품이 없습니다.",
  "lists.detail.sourceRank": "원본 순위",
  "lists.detail.pageRange": "전체 {{total}}개 항목 중 {{from}}–{{to}}",
  "lists.detail.previousPage": "이전",
  "lists.detail.nextPage": "다음",
  "lists.detail.history": "동기화 기록",
  "lists.detail.noRuns": "아직 동기화 기록이 없습니다.",
  "lists.detail.runCounts": "목록 {{total}} · 추가 {{added}} · 보류 {{held}}",
  "lists.unfollow.title": "{{name}} 팔로우를 해제할까요?",
  "lists.unfollow.description":
    "Scryer가 이 목록의 동기화를 중지합니다. 작품은 라이브러리에 남고, 대기 중인 요청은 요청 화면에 남습니다.",
  "lists.status.followed": "{{name}}을(를) 팔로우합니다.",
  "lists.status.updated": "{{name}}을(를) 저장했습니다.",
  "lists.status.unfollowed": "{{name}} 팔로우를 해제했습니다.",
  "lists.status.syncQueued": "{{name}} 동기화 중입니다.",
  "lists.status.syncAllQueued": "모든 목록을 동기화하는 중입니다.",
  "lists.exclusions.addHeading": "작품 제외",
  "lists.exclusions.titleLabel": "작품",
  "lists.exclusions.yearLabel": "연도",
  "lists.exclusions.kindLabel": "종류",
  "lists.exclusions.idsLabel": "외부 ID",
  "lists.exclusions.idsHelp": "source:id 형식으로 쉼표로 구분하세요.",
  "lists.exclusions.scopeLabel": "적용 대상",
  "lists.exclusions.scopeAll": "모든 목록",
  "lists.exclusions.scopeList": "{{name}}만",
  "lists.exclusions.add": "제외",
  "lists.exclusions.added": "{{name}}을(를) 목록에서 제외했습니다.",
  "lists.exclusions.removed":
    "이제 목록에서 {{name}}을(를) 다시 추가할 수 있습니다.",
  "lists.exclusions.empty": "제외된 작품이 없습니다.",
  "lists.exclusions.created": "추가일",
  "lists.exclusions.remove": "{{name}} 제외 해제",
  "lists.exclusions.removeTitle": "{{name}} 제외를 해제할까요?",
  "lists.exclusions.removeDescription":
    "다음 동기화 때 목록이 이 작품을 다시 추가할 수 있습니다.",
  "lists.exclusions.deleteCheckbox": "목록에서도 제외",
  "lists.exclusions.deleteNoIds":
    "{{name}}을(를) 삭제했지만 목록에서 제외할 외부 ID가 없습니다.",
  "lists.exclusions.deleteFailed":
    "{{name}}을(를) 삭제했지만 목록에서 제외하지 못했습니다. 목록 페이지에서 제외를 추가하세요.",
  "lists.policy.heading": "멤버 목록 정책",
  "lists.policy.help": "멤버의 개인 목록이 요청으로 바뀌는 방식을 정합니다.",
  "lists.policy.empty": "표시할 멤버가 없습니다.",
  "lists.policy.member": "멤버",
  "lists.policy.requests30d": "목록 요청 (30일)",
  "lists.policy.policy": "정책",
  "lists.policy.policyFor": "{{name}}의 목록 정책",
  "lists.policy.value.auto": "자동 승인",
  "lists.policy.value.approval": "승인 필요",
  "lists.policy.value.none": "목록 사용 안 함",
  "settings.refLifecycleFactsListsAddedByList":
    "사람이 아닌 목록이 대상을 라이브러리에 추가했는지 여부",
  "settings.refLifecycleFactsListsOnEnabledList":
    "활성화된 목록(공개 또는 개인)이 아직 대상을 포함하는지 여부",
  "settings.refLifecycleFactsListsNames":
    "아직 대상을 포함하는 활성화된 공개 목록의 이름",
  "settings.refLifecycleFactsListsLeftAll":
    "대상을 포함했던 모든 목록이 대상을 제외했는지 여부",
  "settings.refLifecycleFactsListsLeftAt": "마지막 목록이 대상을 제외한 시각",
  "settings.refLifecycleFactsListsLastListName":
    "대상이 가장 최근에 빠진 공개 목록",
  "settings.refLifecycleFactsListsAddedByListValue":
    "목록 동기화가 타이틀을 만든 경우 true. 목록 저장소를 읽을 수 없으면 사유 list_store_unreadable로 알 수 없음",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "활성화된 목록이 하나 이상 대상을 포함하는 동안 true",
  "settings.refLifecycleFactsListsNamesValue":
    "공개 목록 이름만 정렬하여 표시하며, 멤버의 개인 목록 이름은 표시하지 않음",
  "settings.refLifecycleFactsListsLeftAllValue":
    "대상을 포함했던 모든 목록이 제외하면 true. 아직 포함하는 목록이 있거나 목록에 오른 적이 없으면 false",
  "settings.refLifecycleFactsListsLeftAtValue":
    "RFC3339 타임스탬프. 대상을 포함하는 목록이 남아 있으면 사유 not_left_every_list로 값 없음",
  "settings.refLifecycleFactsListsLastListNameValue":
    "해당 공개 목록의 이름. 대상이 공개 목록에서 빠진 적이 없으면 사유 no_public_list_left로 값 없음",
  "settings.refLifecycleWatcherUserId": "Scryer 사용자의 ID입니다.",
  "settings.refLifecycleWatchProgressUserId": "Scryer 사용자의 ID입니다.",
  "lists.providerSettings.heading": "제공자 설정",
  "lists.providerSettings.copy":
    "이 서버에서 이 제공자의 모든 목록이 공유합니다.",
  "lists.providerSettings.required": "필수",
  "lists.providerSettings.secretStored": "저장됨",
  "lists.providerSettings.secretEmpty": "설정 안 됨",
  "lists.providerSettings.secretPlaceholder":
    "저장된 값을 유지하려면 비워 두세요",
  "lists.providerSettings.clearSecret": "지우기",
  "lists.providerSettings.keepSecret": "유지",
  "lists.providerSettings.save": "설정 저장",
  "lists.providerSettings.saved": "제공자 설정을 저장했습니다.",
  "title.listProvenance.added": "목록 {{name}}에서 추가됨",
  "title.listProvenance.left": "목록 {{name}}에서 빠짐",
  "lists.tab.personal": "개인",
  "lists.accounts.heading": "내 계정",
  "lists.accounts.copy":
    "계정을 연결하여 개인 목록과 관심 목록을 구독하세요. 계정과 개인 목록은 본인만 볼 수 있습니다.",
  "lists.accounts.connect": "연결",
  "lists.accounts.connected": "연결됨",
  "lists.accounts.reconnect": "다시 연결",
  "lists.accounts.waiting":
    "제공자 창에서 인증을 완료하세요. 승인은 자동으로 확인됩니다.",
  "lists.accounts.linkFailed":
    "계정을 연결하지 못했습니다. 다시 연결을 시작하세요.",
  "lists.accounts.pollRetrying":
    "지금은 승인 여부를 확인하지 못했습니다. 세션이 만료될 때까지 계속 시도합니다.",
  "lists.accounts.originNotAllowed":
    "이 주소에서는 계정을 연결할 수 없습니다. 게시된 컨테이너 포트, 리버스 프록시 또는 호스트 이름을 통해 Scryer에 접속한다면 관리자에게 Scryer의 공개 URL을 설정해 달라고 요청하세요. 그렇지 않다면 localhost 또는 Scryer가 수신 대기하는 주소로 여세요.",
  "lists.accounts.linkExpired":
    "계정 연결 세션이 만료되었습니다. 목록에서 새 연결을 시작하세요.",
  "lists.accounts.popupBlocked":
    "팝업을 허용하여 계정을 승인한 후 다시 연결하세요.",
  "lists.accounts.finishing": "계정 연결을 완료하는 중…",
  "lists.accounts.linked": "계정이 연결되었습니다.",
  "lists.accounts.returnToLists": "개인 목록으로 돌아가기",
  "lists.accounts.unlink": "계정 연결 해제",
  "lists.accounts.confirmUnlink": "연결 해제 확인",
  "lists.accounts.unlinkHelp":
    "연결을 해제하면 이 계정을 사용하는 구독이 제거됩니다. 라이브러리 파일은 보존됩니다.",
  "lists.accounts.unlinked": "계정 연결이 해제되었습니다.",
  "lists.providerApps.heading": "사용자 지정 OAuth",
  "lists.providerApps.copy":
    "기본 프로젝트 앱은 등록 없이 작동합니다. 이 인스턴스를 직접 연결하려면 자체 Trakt, AniList 또는 MyAnimeList 앱을 등록할 수 있습니다.",
  "lists.providerApps.simklDefault": "Simkl은 기본 프로젝트 앱을 사용합니다.",
  "lists.providerApps.useOwn": "자체 제공자 앱 사용",
  "lists.providerApps.clientId": "클라이언트 ID",
  "lists.providerApps.clientSecret": "클라이언트 비밀",
  "lists.providerApps.traktSecretHint":
    "Trakt에서는 선택 사항입니다. Trakt는 PKCE로 회원을 로그인시키며, 비밀은 기존 Trakt 앱에만 필요합니다.",
  "lists.providerApps.redirectUri": "리디렉션 URI",
  "lists.providerApps.redirectHelp":
    "이 인스턴스의 /lists/oauth/callback URL을 제공자에 등록하세요. 비밀을 비워 두면 저장된 값이 유지됩니다.",
  "episodeAssign.action": "에피소드에 할당",
  "episodeAssign.dialogTitle": "에피소드에 할당",
  "episodeAssign.dialogDescription":
    "{{name}}이(가) 속한 에피소드를 선택하세요. Scryer가 해당 에피소드에 맞게 파일 이름을 바꾸어 제자리로 옮깁니다.",
  "episodeAssign.pendingDescription":
    "Scryer가 {{name}}이(가) 어떤 에피소드인지 판단하지 못했습니다. 에피소드를 선택하면 Scryer가 그곳으로 가져옵니다.",
  "episodeAssign.unnamed": "이 파일",
  "episodeAssign.targetLabel": "에피소드",
  "episodeAssign.loadingEpisodes": "에피소드 불러오는 중…",
  "episodeAssign.loadFailed": "에피소드를 불러오지 못했습니다.",
  "episodeAssign.unchanged": "이 파일은 이미 이 에피소드에 할당되어 있습니다.",
  "episodeAssign.apply": "할당",
  "episodeAssign.applying": "할당 중…",
  "episodeAssign.replaceTitle": "이 에피소드에는 이미 파일이 있습니다",
  "episodeAssign.replaceDescription":
    "이 파일을 할당하면 에피소드의 기본 파일이 됩니다. 현재 파일은 추가 파일로 디스크에 남습니다.",
  "episodeAssign.replaceApply": "교체하고 할당",
  "episodeAssign.success": "파일을 할당하고 이름을 변경했습니다.",
  "episodeAssign.failed": "파일을 할당하지 못했습니다.",
  "episodeAssign.seasonGroup": "시즌 {{season}}",
  "episodeAssign.filterPlaceholder": "에피소드 필터…",
  "episodeAssign.filterLabel": "에피소드 필터",
  "episodeAssign.listLabel": "에피소드",
  "episodeAssign.noMatches": "일치하는 에피소드가 없습니다.",
  "episodeAssign.selectPlaceholder": "에피소드 선택…",
  "episodeAssign.refusal.noEpisodes": "에피소드를 하나 이상 선택하세요.",
  "episodeAssign.refusal.outsideTitle":
    "해당 에피소드는 다른 타이틀에 속합니다.",
  "episodeAssign.refusal.primaryConflict":
    "이 에피소드에는 이미 기본 파일이 있습니다.",
  "episodeAssign.refusal.notEpisodic":
    "시리즈와 애니메이션 파일만 에피소드에 할당할 수 있습니다.",
  "episodeAssign.refusal.unsupportedFile":
    "이 파일은 에피소드 간에 옮길 수 없습니다. 시리즈 영화 파일과 디스크 이미지는 제자리에 유지됩니다.",
  "episodeAssign.refusal.destinationOccupied":
    "이 에피소드가 만드는 이름을 이미 다른 파일이 사용하고 있습니다. 해당 파일을 옮기거나 제거한 뒤 다시 시도하세요.",
  "episodeAssign.refusal.renameRefused":
    "Scryer가 이 에피소드의 파일 이름을 정하지 못했습니다. 타이틀의 라이브러리 폴더와 이름 지정 템플릿을 확인하세요.",
  "episodeAssign.refusal.renameFailed":
    "파일을 새 이름으로 옮기지 못했습니다. 파일과 에피소드는 그대로 유지되었습니다.",
  "pendingImports.reason.anime_numbering_ambiguous":
    "에피소드 번호가 모호합니다",
  "settings.lifecycleExecutionReason.playbackHold":
    "보류: 이 타이틀이 미디어 서버에서 재생 중입니다.",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "보류: 미디어 서버에 재생 여부를 확인할 수 없었습니다.",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "보류: 미디어 서버에 저장된 시청 기록보다 최신 재생이 있습니다.",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "보류: 미디어 서버 기록에 시청 기록이 반영하지 않는 계정의 재생이 있습니다.",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "보류: 실행 전에 미디어 서버에서 시청 기록을 확인할 수 없었습니다.",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "보류: 연결된 미디어 서버에 일치하는 항목이 없어 실행 전에 시청 기록을 확인할 수 없었습니다.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "연결된 미디어 서버에 계정이 있는 누군가가 Scryer 연결 여부와 관계없이 재생했는지 여부. 누구인지는 밝히지 않습니다",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "연결된 미디어 서버에 계정이 있는 누군가가 마지막으로 재생한 시각",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "활성화된 미디어 서버의 어떤 계정이든 재생했으면 true이며, 계정이 Scryer 사용자에 연결되어 있는지는 상관없습니다. 시즌과 시리즈는 방영된 에피소드 중 하나라도 해당됩니다. 최근 48시간 안의 동기화가 모든 활성 연결의 모든 계정을 읽기 전까지는 audience_not_read 사유로 알 수 없으며, 시청 사실을 알 수 없을 때는 일반적인 사유로 알 수 없습니다.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "어떤 계정이든 가장 최근에 재생한 RFC3339 타임스탬프. 아무도 재생하지 않았으면 never_watched 사유로 값이 없고, 재생에 기록된 시각이 없으면 play_time_missing(시즌과 시리즈는 episode_play_time_missing), 모든 계정을 읽지 못했으면 audience_not_read 사유로 알 수 없습니다",
  "settings.lifecyclePreviewFacts": "규칙이 읽은 사실",
  "uiText.mON": "모니터",
  "setup.sourceImportProgress": "소스 가져오는 중",
  "setup.sourceImportInvalidRequest":
    "선택한 소스를 사용할 수 없습니다. 소스 검색을 새로 고친 후 다시 선택하세요.",
  "setup.sourceImportSelectionChanged":
    "제출된 소스 선택은 변경할 수 없습니다. 실패한 소스는 요약에서 다시 시도하세요.",
  "setup.sourceImportNotOwned":
    "이 소스 가져오기는 현재 계정에서 사용할 수 없습니다.",
  "setup.sourceImportQueueFull":
    "소스 가져오기 용량이 가득 찼습니다. 다른 가져오기가 끝난 후 다시 시도하세요.",
  "setup.sourceImportActive": "이 소스 가져오기는 아직 실행 중입니다.",
  "setup.sourceImportNotRetryable":
    "실패하거나 중단된 소스만 다시 시도하거나 건너뛸 수 있습니다.",
  "setup.sourceImportUnresolved":
    "설정을 완료하기 전에 해결되지 않은 소스를 다시 시도하거나 명시적으로 건너뛰세요.",
  "setup.sourceImportCredentialRequired":
    "계속하기 전에 소스 자격 증명을 입력하세요.",
  "setup.sourceImportConfigConflict":
    "예약된 구성이 변경되었습니다. 다시 시도하기 전에 소스를 검토하세요.",
  "setup.sourceImportSourceNotReady":
    "계속하기 전에 소스 검색이 끝날 때까지 기다리세요.",
  "setup.sourceImportResume": "진행 상황에 다시 연결",
  "setup.sourceImportLoading": "소스 가져오기 진행 상황을 불러오는 중",
  "setup.sourceImportCredential": "{{name}}의 수정된 자격 증명",
  "setup.sourceImportRetry": "실패한 소스 다시 시도",
  "setup.sourceImportSkip": "이 소스 건너뛰기",
  "setup.sourceImportItemFailed":
    "연결과 자격 증명을 확인한 후 다시 시도하거나 건너뛰세요.",
  "setup.sourceImportState.queued": "대기 중",
  "setup.sourceImportState.installing": "공급자 설치 중",
  "setup.sourceImportState.checking": "연결 확인 중",
  "setup.sourceImportState.saving": "구성 저장 중",
  "setup.sourceImportState.succeeded": "가져옴",
  "setup.sourceImportState.failed": "실패",
  "setup.sourceImportState.interrupted": "중단됨",
  "setup.sourceImportState.skipped": "건너뜀",
  "qualityProfile.decisionOrder": "판정 순서",
  "qualityProfile.decisionOrderInfo":
    "두 릴리스가 모두 이 프로필을 통과하면 Scryer는 위에서부터 이 단계를 확인합니다. 둘을 처음으로 구분하는 단계가 결정합니다. 점수는 항상 마지막에 결정합니다.",
  "qualityProfile.decisionGateQualityTier": "품질 등급",
  "qualityProfile.decisionGateQualityTierDescription":
    "이 프로필의 품질 선호 순서에서 더 위에 있는 등급의 릴리스가 이깁니다.",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "같은 등급, 같은 릴리스 그룹 안에서는 더 새로운 PROPER 또는 REPACK이 이깁니다.",
  "qualityProfile.decisionGatePreferredLanguage": "선호 언어",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "라이브러리의 선호 오디오 언어에서 더 위에 있는 오디오를 가진 릴리스가 이깁니다.",
  "qualityProfile.decisionGateOptionalLanguages": "선택 언어",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "라이브러리의 선택 오디오 언어를 더 많이 포함한 릴리스가 이깁니다.",
  "qualityProfile.decisionGateUnknown": "알 수 없는 단계 ({{value}})",
  "qualityProfile.decisionGateUnknownDescription":
    "이 버전의 웹 앱은 이 단계를 인식하지 못합니다. 현재 위치에 그대로 유지됩니다.",
  "qualityProfile.decisionGateScore": "점수",
  "qualityProfile.decisionGateScoreDescription":
    "점수가 높은 쪽이 이깁니다. 점수는 항상 마지막 단계입니다.",
  "qualityProfile.decisionScoreLocked": "항상 마지막",
  "qualityProfile.decisionStepRemove": "판정 순서에서 {{value}} 제거",
  "qualityProfile.decisionStepAdd": "판정 순서에 {{value}} 추가",
  "qualityProfile.decisionAvailableSteps": "사용하지 않는 단계",
  "qualityProfile.decisionAllStepsInUse": "모든 단계를 사용 중입니다.",
  "qualityProfile.decisionWarningTierAbsent":
    "품질 등급 단계가 없으면 낮은 등급의 릴리스가 높은 등급의 파일을 대체할 수 있고, 컷오프 등급은 적용되지 않습니다. 업그레이드 검색은 컷오프 점수로만 멈추며, 컷오프 점수도 없으면 파일이 있는 즉시 프로필이 충족됩니다.",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "언어 단계가 품질 등급보다 앞에 있어, 선호 언어의 낮은 등급 릴리스가 높은 등급의 파일을 대체할 수 있습니다.",
  "qualityProfile.decisionNoteRevisionAbsent":
    "PROPER/REPACK 단계가 없으면 PROPER 및 REPACK 릴리스는 자동으로 우선되지 않습니다. 점수 규칙으로는 여전히 가산할 수 있습니다.",
  "qualityProfile.decisionNoteLanguageGates":
    "언어 단계는 라이브러리에 선호 또는 선택 오디오 언어가 설정된 경우에만 효과가 있습니다.",
  "qualityProfile.cutoffTierNotApplicable":
    "판정 순서에 품질 등급 단계가 없으면 적용되지 않습니다.",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "품질 프로필의 판정 순서에서 각 단계는 한 번만 사용할 수 있습니다.",
  "qualityProfile.qualityPreferenceHelp":
    "선호도가 가장 높은 항목이 먼저입니다. 릴리스는 판정 순서의 품질 등급 단계에서 이 순서로 비교됩니다. 새 등급은 가장 낮은 선호도로 추가됩니다.",
  "qualityProfile.decidedBy": "결정 단계: {{step}}",
  "qualityProfile.cutoffScore": "컷오프 점수",
  "qualityProfile.cutoffScoreInfo":
    "디스크의 파일이 이 점수에 도달하면 프로필은 업그레이드 검색을 멈춥니다. 컷오프 점수를 쓰지 않으려면 비워 두세요.",
  "qualityProfile.cutoffScorePlaceholder": "컷오프 점수 없음",
  "qualityProfile.decisionStepDrag": "드래그하여 {{value}} 순서 변경",
  "qualityProfile.decisionStepMoveUp": "{{value}} 위로 이동",
  "qualityProfile.decisionStepMoveDown": "{{value}} 아래로 이동",
  "settings.proxyReachThrough": "경유",
  "settings.proxyReachThroughHelp":
    "Scryer는 선택한 전송 프록시 또는 터널을 통해 이 솔버로 요청을 보냅니다. 직접 연결은 Scryer 자체 네트워크에서 솔버에 연결합니다.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "챌린지 솔버는 다른 챌린지 솔버를 경유할 수 없습니다.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "챌린지 솔버는 자기 자신을 경유할 수 없습니다.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "솔버에 연결할 경유 프록시 또는 터널을 찾을 수 없습니다.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "솔버에 연결할 경유 프록시 또는 터널이 비활성화되어 있습니다.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "다른 프록시를 경유할 수 있는 것은 챌린지 솔버뿐입니다.",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "하나 이상의 챌린지 솔버가 이 프록시를 경유합니다. 먼저 변경하세요.",
  "tours.onboarding.welcome.title": "Scryer에 오신 것을 환영합니다",
  "tours.onboarding.welcome.body":
    "Scryer는 영화, 시리즈, 애니메이션을 찾아 다운로드하고 정리합니다. 간단히 둘러보겠습니다. 언제든지 건너뛸 수 있습니다.",
  "tours.onboarding.search.title": "무엇이든 검색",
  "tours.onboarding.search.body":
    "어디서든 타이틀, 설정, 작업을 찾을 수 있습니다. ⌘K 또는 Ctrl+K를 눌러 키보드로 검색을 여세요.",
  "tours.onboarding.libraries.title": "라이브러리",
  "tours.onboarding.libraries.body":
    "영화, 시리즈, 애니메이션마다 라이브러리가 있어 보유한 것, 없는 것, 받는 중인 것을 보여 줍니다.",
  "tours.onboarding.discover.title": "탐색과 요청",
  "tours.onboarding.discover.body":
    "라이브러리를 바탕으로 한 추천을 둘러보고 타이틀을 요청한 뒤, 각 요청은 요청 메뉴에서 확인하세요.",
  "tours.onboarding.lists.title": "목록",
  "tours.onboarding.lists.body":
    "Trakt나 Plex 관심 목록 같은 제공자의 목록을 팔로우하세요. Scryer가 동기화를 유지하고 해당 타이틀을 추가하거나 요청합니다.",
  "tours.onboarding.activity.title": "활동",
  "tours.onboarding.activity.body":
    "진행 중인 다운로드와 가져오기, 그리고 결정이 필요한 항목을 보여 줍니다.",
  "tours.onboarding.indexers.title": "인덱서와 다운로드 클라이언트",
  "tours.onboarding.indexers.body":
    "릴리스를 찾으려면 인덱서가 하나 이상, 받으려면 다운로드 클라이언트가 필요합니다. 다운로드 클라이언트는 바로 아래에 있습니다.",
  "tours.onboarding.indexers.action": "인덱서 추가",
  "tours.onboarding.qualityProfiles.title": "품질 프로필",
  "tours.onboarding.qualityProfiles.body":
    "품질 프로필은 타이틀에 허용할 품질과 Scryer가 더 나은 릴리스를 계속 찾을 조건을 정합니다.",
  "tours.onboarding.rules.title": "규칙",
  "tours.onboarding.rules.body":
    "규칙은 릴리스에 점수를 매겨 Scryer가 원하는 것은 우선하고 원하지 않는 것은 건너뛰게 합니다.",
  "tours.onboarding.mediaServers.title": "미디어 서버",
  "tours.onboarding.mediaServers.body":
    "Jellyfin / Silo, Plex 또는 Emby를 연결하면 Scryer가 시청한 항목을 알 수 있습니다. Scryer가 가져올 때 서버가 새로 고쳐지게 하려면 플러그인에서 해당 서버의 플러그인도 설치하세요.",
  "tours.onboarding.notifications.title": "알림",
  "tours.onboarding.notifications.body":
    "가져오기, 다운로드 시작, 확인이 필요한 일을 원하는 곳에서 알려 드립니다. 서비스는 이 플러그인 패널에서 추가합니다. Jellyfin / Silo, Plex, Emby도 여기 있습니다. 미디어 서버에 이미 연결되어 있어도, 이 패널에서 해당 서버의 플러그인을 설치해야 가져온 뒤 서버가 새로 고쳐집니다.",
  "tours.onboarding.plugins.title": "플러그인",
  "tours.onboarding.plugins.body":
    "플러그인은 인덱서, 다운로드 클라이언트, 알림 서비스를 추가합니다. 여기서 설치하고 업데이트하세요.",
  "tours.stepOf": "{{total}}단계 중 {{current}}단계",
  "tours.skip": "둘러보기 건너뛰기",
  "tours.back": "뒤로",
  "tours.next": "다음",
  "tours.done": "완료",
  "tours.saveFailed":
    "둘러보기 진행 상황을 저장하지 못해 이 둘러보기가 다시 표시될 수 있습니다.",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "다른 타이틀이 다른 변경을 처리하는 중입니다. 완료된 후 다시 시도하세요.",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "두 이름이 같은 파일인지 확인할 수 없어 아무것도 변경하지 않았습니다.",
  "error.reason.FILM_LINK_PERMISSION_DENIED":
    "다른 타이틀을 변경할 권한이 없습니다.",
  "error.reason.FILM_LINK_NOT_FOUND":
    "다른 타이틀 또는 그 파일이 더 이상 존재하지 않습니다.",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "예기치 않은 오류로 공유된 영화 파일을 처리하지 못했습니다.",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "타이틀에서 불량으로 표시된 파일을 교체하게 되므로 검토를 기다립니다.",
};

export default ko;

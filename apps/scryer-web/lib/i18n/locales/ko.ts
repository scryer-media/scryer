import type { LocaleDictionary } from "../types";

const ko: LocaleDictionary = {
  "settings.defaultMonitorType": "새 타이틀의 기본 모니터링",
  "settings.defaultMonitorTypeHelp":
    "타이틀을 추가하거나 요청할 때의 초기 선택입니다. 기존 타이틀과 목록 구독은 변경되지 않습니다.",
  "settings.libraryDefaultTitleTags": "새 타이틀의 태그",
  "settings.libraryDefaultTitleTagsHelp":
    "직접 추가하거나 목록에서 추가하거나 요청을 승인해 이 라이브러리에 추가되는 모든 타이틀에 붙습니다. 라이브러리 스캔으로 찾은 타이틀과 이미 있는 타이틀은 변경되지 않습니다.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "이 Prowlarr 버전은 지원되지 않습니다. Prowlarr를 2.0 이상으로 업그레이드하세요.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND":
    "프록시 구성을 찾을 수 없습니다.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "다운로드 클라이언트에 프록시가 할당되었지만 프록시 저장소가 연결되어 있지 않습니다.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "복구 검색 작업을 찾을 수 없습니다.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "릴리스 다운로드 URL이 올바르지 않습니다.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED":
    "지원되지 않는 릴리스 플래그입니다.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "릴리스 이름과 소스가 필요하며 길이 제한 안이어야 합니다.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "선택한 클라이언트에는 릴리스 프로토콜이 필요합니다.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE":
    "릴리스 크기는 음수일 수 없습니다.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "릴리스 URL 또는 플래그 목록이 입력 한도를 초과합니다.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "릴리스 URL은 HTTP, HTTPS 또는 올바른 magnet이어야 합니다.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED":
    "대체 비밀번호가 필요합니다.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID":
    "해석된 NZB 데이터가 올바르지 않습니다.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "라우팅된 다운로드 클라이언트를 찾을 수 없습니다.",
  "error.reason.ACQUISITION_INFINIDYSK_API_KEY_REQUIRED":
    "InfiniDysk에는 API 키가 필요합니다.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd에는 API 키 또는 사용자 이름/비밀번호가 필요합니다.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "이 찾는 항목을 찾을 수 없습니다. 페이지를 새로 고치세요.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED":
    "검색 실행자가 비활성화되어 있습니다.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "검색 실행자가 더 이상 없습니다.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE":
    "검색 실행자를 사용할 수 없습니다.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID":
    "저장된 검색 유형이 올바르지 않습니다.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED": "검색 유형이 필요합니다.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED":
    "지원되지 않는 검색 유형입니다.",
  "error.reason.ACQUISITION_SEARCH_RUNNING": "수집 검색이 이미 실행 중입니다.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "지원되지 않는 저장된 검색 버전입니다.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID":
    "시즌과 에피소드는 숫자 값을 포함해야 합니다.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED":
    "시즌과 에피소드가 필요합니다.",
  "error.reason.ACQUISITION_SEASON_INVALID": "시즌은 정수여야 합니다.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "시즌 팩 검색 대상에 검색 가능한 제목이나 외부 ID가 없습니다.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID":
    "시즌 값이 올바르지 않습니다.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "같은 이름의 시딩 프로필이 이미 있습니다.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND":
    "시딩 프로필을 찾을 수 없습니다.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "선택한 라이브러리를 사용할 수 없거나 이 엔드포인트와 호환되지 않습니다.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "선택한 시즌이 더 이상 이 타이틀과 일치하지 않습니다. 타이틀을 새로고침하고 다시 시도하세요.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "시리즈 영화 검색 대상에 검색 가능한 제목이 없습니다.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE":
    "데이터가 준비 크기 제한을 초과합니다.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "이 타이틀을 이동하는 중입니다. 이동이 끝나면 검색할 수 있습니다.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "타이틀을 찾을 수 없습니다.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "선택한 타이틀을 찾을 수 없습니다.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "타이틀에 이름이나 외부 ID가 없습니다.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "할당된 전송 프록시 구성이 올바르지 않습니다.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND":
    "찾는 항목을 찾을 수 없습니다.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID":
    "저장된 찾는 항목 종류가 올바르지 않습니다.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Weaver 작업 식별 정보가 올바르지 않습니다.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID":
    "Weaver 작업 ID가 올바르지 않습니다.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "이 Weaver는 토렌트에 쓰기에 너무 오래되었습니다. 토렌트에 사용하려면 Weaver를 업데이트하세요.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "API 키는 시스템 설정을 관리하는 사용자만 사용할 수 있습니다.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "개발용 API 키 선언의 조회 ID는 고유해야 합니다.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "개발용 API 키 선언이 올바르지 않습니다.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "개발용 API 키 조회 ID가 사용자가 관리하는 키와 충돌합니다.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "개발용 API 키 조회 ID의 비밀 값이 다릅니다.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "개발용 API 키 소유자가 존재하지 않습니다.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "환경 변수로 생성된 API 키는 SCRYER_DEV_API_KEYS로 관리됩니다.",
  "error.reason.API_KEY_EXPIRED_REVOKED":
    "API 키가 만료되었거나 폐기되었습니다.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "API 키 레이블에는 제어 문자를 사용할 수 없습니다.",
  "error.reason.API_KEY_LABEL_REQUIRED": "API 키 레이블이 필요합니다.",
  "error.reason.API_KEY_LABEL_TOO_LONG":
    "API 키 레이블은 120자를 넘을 수 없습니다.",
  "error.reason.API_KEY_OWNER_DISABLED":
    "API 키 소유자가 비활성화되어 있습니다.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS":
    "API 키 소유자가 더 이상 존재하지 않습니다.",
  "error.reason.API_KEY_VALUE_INVALID": "API 키가 올바르지 않습니다.",
  "error.reason.API_KEY_PERMISSION_NOT_HELD":
    "API 키에는 보유한 권한만 부여할 수 있습니다.",
  "error.reason.API_KEY_PERMISSION_NOT_OFFERED":
    "API 키는 사용자나 권한을 관리할 수 없습니다.",
  "error.reason.API_KEY_LIBRARY_NOT_FOUND":
    "이 API 키에 선택한 라이브러리가 존재하지 않습니다.",
  "error.reason.API_KEY_NOT_FOUND": "이 ID의 활성 API 키가 없습니다.",
  "error.reason.API_KEY_OUTSIDE_KEY_PERMISSIONS":
    "이 API 키에는 이 작업 권한이 부여되지 않았습니다.",
  "apiKeys.permissions.selectEverything": "모두 부여",
  "apiKeys.permissions.description":
    "키는 여기서 부여한 작업 중 사용자 본인도 할 수 있는 작업만 할 수 있습니다. 키는 사용자나 권한을 관리할 수 없습니다.",
  "apiKeys.permissions.mcpAccess": "MCP 허용",
  "apiKeys.permissions.mcpAccessDescription":
    "AI 어시스턴트가 Scryer의 MCP 엔드포인트를 통해 이 키를 사용할 수 있게 합니다.",
  "apiKeys.permissions.chooseSome": "이 API 키에 권한을 하나 이상 선택하세요.",
  "apiKeys.permissions.unableToSave":
    "이 API 키의 접근 권한을 저장할 수 없습니다.",
  "apiKeys.permissions.fullAccess": "전체 접근",
  "apiKeys.permissions.limited": "제한됨",
  "apiKeys.permissions.mcp": "MCP",
  "apiKeys.permissions.editAccess": "접근 권한 편집",
  "apiKeys.permissions.editTitle": "API 키 접근 권한",
  "apiKeys.permissions.editDescription":
    "“{{label}}”이(가) 할 수 있는 작업을 선택하세요.",
  "apiKeys.permissions.limitKey": "이 키를 선택한 권한으로 제한",
  "apiKeys.permissions.limitKeyDescription":
    "제한된 키에는 다시 전체 접근 권한을 줄 수 없습니다.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "애플리케이션 업데이트 알림을 사용할 수 없습니다.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "기존 애플리케이션 백업을 덮어쓰지 않습니다.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag가 현재 애플리케이션 업데이트 알림과 일치하지 않습니다.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag는 비워 둘 수 없습니다.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion이 현재 애플리케이션 업데이트 알림과 일치하지 않습니다.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion은 실행 중인 버전보다 새 버전이어야 합니다.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion은 비워 둘 수 없습니다.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "이 설치는 애플리케이션 업그레이드 대상이 아닙니다.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "설치 프로그램 다이제스트가 올바르지 않습니다.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "애플리케이션 업그레이드에 필요한 여유 공간이 부족합니다.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "애플리케이션 업그레이드 작업이 이미 실행 중입니다.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "애플리케이션 업그레이드 저널에 지원되지 않는 단계가 기록되어 있습니다.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "애플리케이션 업그레이드 저널이 지원되지 않는 스키마를 사용합니다.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "사용 가능한 애플리케이션 업데이트 알림이 없습니다.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "실행 중인 실행 파일에 상위 디렉터리가 없습니다.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "애플리케이션 업그레이드 실행을 찾을 수 없습니다.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "업그레이드 매니페스트 태그가 expectedTag와 일치하지 않습니다.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "업그레이드 매니페스트 버전이 expectedVersion과 일치하지 않습니다.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "이 작업을 수행할 권한이 없습니다.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "이 라이브러리에 접근할 권한이 없습니다.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "추가 파일 대기열 등록으로는 기존 미디어를 대체할 수 없습니다.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "추가 파일 대기열 등록은 아직 컬렉션 범위를 지원하지 않습니다.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "추가 파일 대기열 등록에는 타이틀 또는 에피소드 범위가 필요합니다.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "추가 파일 대기열 등록은 타이틀 및 단일 에피소드 범위만 지원합니다.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "추가 파일 타이틀 대기열 등록은 영화 타이틀만 지원합니다.",
  "error.reason.CATALOG_ANIME_SERIES_ANIDB_ID_UNKNOWN":
    "AniDB에 이 AniDB ID가 없습니다.",
  "error.reason.CATALOG_ANIME_SERIES_ANIDB_RECORD_UNAVAILABLE":
    "AniDB에 이 시리즈에 대한 사용 가능한 정보가 없습니다.",
  "error.reason.CATALOG_ANIME_SERIES_CREATE_DISABLED":
    "메타데이터 서비스가 현재 AniDB 또는 MyAnimeList ID로 시리즈를 추가하지 않습니다.",
  "error.reason.CATALOG_ANIME_SERIES_MAL_ID_UNKNOWN":
    "이 MyAnimeList ID에 해당하는 시리즈를 찾지 못했습니다.",
  "error.reason.CATALOG_ANIME_SERIES_PENDING":
    "이 애니메이션의 메타데이터를 아직 수집하는 중입니다. 나중에 다시 시도하세요.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "컬렉션 범위에서는 최적 릴리스 검색을 지원하지 않습니다.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND":
    "차단 목록 항목을 찾을 수 없습니다.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "타이틀은 라이브러리 간에 이동할 수 없으므로 타이틀 유형을 변경할 수 없습니다.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "컬렉션 필드를 하나 이상 입력해야 합니다.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED":
    "컬렉션 인덱스가 필요합니다.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "컬렉션을 찾을 수 없습니다.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED": "컬렉션 유형이 필요합니다.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN":
    "알 수 없는 컬렉션 유형입니다.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "구성된 품질 프로필이 카탈로그에 없습니다.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "디스크의 파일을 삭제하기 전에 삭제 미리보기를 확인해야 합니다.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "이 타이틀의 다운로드가 이미 대기열에 있습니다.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED":
    "선택한 다운로드 클라이언트가 비활성화되어 있습니다.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "선택한 다운로드 클라이언트가 존재하지 않습니다.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "선택한 다운로드 클라이언트를 사용할 수 없습니다.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED":
    "에피소드 필드를 하나 이상 입력해야 합니다.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER":
    "에피소드에 에피소드 번호가 없습니다.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER":
    "에피소드에 시즌 번호가 없습니다.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "에피소드를 찾을 수 없습니다.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "에피소드 검색에는 시즌이 필요합니다.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED": "에피소드 유형이 필요합니다.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN":
    "알 수 없는 에피소드 유형입니다.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "기존 다운로드를 더 이상 안전하게 대체할 수 없습니다.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "이 외부 ID는 이미 다른 타이틀에 할당되어 있습니다.",
  "error.reason.CATALOG_INDEXER_UNKNOWN":
    "선택한 인덱서 중 하나를 알 수 없습니다.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "수동 릴리스 검색을 찾을 수 없습니다.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "라이브러리를 찾을 수 없습니다.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "태그가 추가와 제거 양쪽에 모두 있습니다. 하나만 선택하세요.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "이 릴리스는 magnet 링크이므로 다운로드할 파일이 없습니다.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "이 미디어 파일의 삭제가 이미 진행 중입니다.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND":
    "미디어 파일을 찾을 수 없습니다.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_LINKED_TO_EPISODE":
    "이 파일에는 해당 에피소드가 없습니다.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "메타데이터 언어는 eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces, rus 중 하나여야 합니다.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "최소 가용성은 announced, in_cinemas, released 중 하나여야 합니다.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "최소 가용성은 영화 타이틀에만 적용됩니다.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "한 번에 최대 50개의 릴리스를 다운로드할 수 있습니다.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND":
    "영화 항목을 찾을 수 없습니다.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG가 이 영화의 메타데이터를 반환하지 않았습니다.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "영화 검색에는 시즌이나 에피소드를 포함할 수 없습니다.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "영화 타이틀에 표준 폴더 경로가 없습니다.",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "정의되지 않은 태그입니다. 적용하려면 관리자가 먼저 설정에서 추가해야 합니다.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "구성된 품질 프로필이 없습니다. 전역, 카테고리, 라이브러리 또는 타이틀 프로필을 선택하세요.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "이 릴리스에는 사용할 수 있는 다운로드 소스가 없습니다.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "보류 중인 이름 변경이 더 이상 없는 타이틀 태그를 참조합니다.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "기본 영화 파일은 영화 타이틀, 시리즈 영화 파일 또는 에피소드 파일에만 설정할 수 있습니다.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "타이틀 ID와 검색어 중 정확히 하나만 입력하세요.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "다운로드할 릴리스를 하나 이상 선택하세요.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "이 릴리스는 더 이상 검색 결과에 없습니다. 다시 검색하세요.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "릴리스에 프로토콜이 없습니다.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "릴리스에 사용할 수 있는 다운로드 소스가 없습니다.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "릴리스 크기가 서명된 후보와 일치하지 않습니다.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId는 타이틀 라이브러리의 루트를 참조해야 합니다.",
  "error.reason.CATALOG_ROOT_REQUIRED":
    "타이틀 라이브러리에는 루트 폴더가 하나 이상 있어야 합니다.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED": "검색어가 필요합니다.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "선택한 파일이 타이틀의 표준 영화 폴더 밖에 있습니다.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "선택한 릴리스 파일이 64 MiB 다운로드 묶음 한도를 초과합니다.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "시리즈 영화가 이 타이틀에 속하지 않습니다.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND":
    "시리즈 영화 연결을 찾을 수 없습니다.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND":
    "시리즈 영화를 찾을 수 없습니다.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED":
    "시리즈 영화를 하나 이상 지정해야 합니다.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "시리즈 영화 검색에는 시즌이나 에피소드를 포함할 수 없습니다.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE": "SMG ID는 양수여야 합니다.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND":
    "SMG에 이 타이틀의 시리즈가 없습니다.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID":
    "스냅샷 JSON이 올바르지 않습니다.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "스냅샷 타이틀이 없거나 모호합니다.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS":
    "스냅샷 타이틀이 더 이상 존재하지 않습니다.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "추가하거나 제거할 태그를 하나 이상 지정해야 합니다.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "이 유형의 타이틀에는 시리즈 메타데이터가 없습니다.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "타이틀에는 최대 50개의 태그만 붙일 수 있습니다. 이 변경을 적용하면 한도를 넘습니다.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED":
    "지원되지 않는 타이틀 유형입니다.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED":
    "타이틀 필드를 하나 이상 입력해야 합니다.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED":
    "타이틀 식별 정보가 필요합니다.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "타이틀 이름이 필요합니다.",
  "error.reason.CATALOG_TITLE_REQUIRED": "타이틀을 하나 이상 지정해야 합니다.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "이름 변경이 보류 중인 동안 타이틀 태그가 변경되었습니다.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "동시에 실행 중인 수동 검색이 너무 많습니다.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "TVDB ID는 숫자여야 합니다.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "후보 전환에는 예상 상태를 지정해야 합니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "수명 주기 작업 단계를 완료하려면 시도 결과가 있어야 합니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "수명 주기 규칙에 이미 이 타이틀의 활성 후보가 있습니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "수명 주기 시퀀스 진행은 페이지당 최대 100개의 후보만 받습니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "일반 수명 주기 작업 디스패치는 디스패치 중 상태에서 시작해야 합니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "실패한 수명 주기 시퀀스 표시에 실패한 단계 ID가 없습니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "수락된 수명 주기 작업 수신에는 실제 작업 실행 ID가 필요합니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "수명 주기 시퀀스 멤버십은 일치하지 않음이 확인될 때까지 종료 상태입니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "수명 주기 작업 수신 전환에는 예상 상태를 지정해야 합니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "수명 주기 시퀀스 수신 투영은 최대 700단계까지만 받습니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "재시도한 수명 주기 작업 단계는 시도 횟수를 늘려야 합니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "이 수명 주기 규칙에는 작업 기록이 있습니다. 대신 비활성화하세요.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "수명 주기 작업 단계가 저장된 시퀀스 식별 정보와 일치하지 않습니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "수명 주기 작업 단계 점유는 0 이상의 실행 중 시도로 시작해야 합니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "실패한 수명 주기 시퀀스 표시가 단계 접두부를 유지하지 않습니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "수명 주기 작업 단계 점유의 대상 식별 정보가 올바르지 않습니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "성공한 수명 주기 시퀀스 표시에 단계 증거가 완전하지 않습니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "수명 주기 종료 표시가 저장된 단계 증거와 일치하지 않습니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "수명 주기 시퀀스 종료 표시와 후보 종료 상태가 일치하지 않습니다.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "수명 주기 시퀀스 종료 표시의 예상 단계 ID가 올바르지 않습니다.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED":
    "플러그인이 더 이상 설치되어 있지 않습니다.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "플러그인 설정에는 설치된 플러그인이 필요합니다.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "품질 프로필을 대체하려면 범위가 필요합니다.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "품질 프로필 목록을 보려면 범위가 필요합니다.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "복사할 규칙 세트는 일반 사용자 규칙이어야 합니다.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "규칙 세트가 요청한 팩에 속하지 않습니다.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "설정 재정의를 삭제하려면 설정 범위와 키가 필요합니다.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "이 설정 키는 둘 이상의 범주에 있습니다.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "설정을 읽으려면 설정 범위와 키가 필요합니다.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "설정을 업데이트하려면 설정 범위와 키가 필요합니다.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY":
    "설정 값은 비워 둘 수 없습니다.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "자막 제공자 구성을 찾을 수 없습니다.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "자막 제공자 구성 필드를 하나 이상 입력해야 합니다.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY": "알 수 없는 설정 키입니다.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "백업 blob 데이터가 올바른 base64가 아닙니다.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "백업 blob 데이터에 base64 바이트가 없습니다.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "백업 행에 지원되지 않는 PostgreSQL bytea 값이 있습니다.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "복원된 데이터베이스가 외래 키 검증에 실패했습니다.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "백업 행에 SQLite i64 범위를 벗어난 정수가 있습니다.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "백업 행에 지원되지 않는 숫자 값이 있습니다.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "백업 행에 필수 열이 없습니다.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "백업 행의 필수 열에 null이 있습니다.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED":
    "테이블의 백업 행을 가져오지 못했습니다.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID":
    "테이블의 백업 행이 올바르지 않습니다.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT": "백업 행은 객체여야 합니다.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE": "백업 행을 읽지 못했습니다.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING":
    "테이블의 백업 데이터가 없습니다.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "백업 테이블 구성이 현재 복원 카탈로그와 일치하지 않습니다.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "백업 행의 필수 타임스탬프가 비어 있습니다.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "데이터베이스 마이그레이션 확인에 실패했습니다. 보류 중인 마이그레이션이 있습니다.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "준비된 백업 디렉터리 복원은 PostgreSQL에서만 지원됩니다.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE에 비밀번호가 없습니다.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "SCRYER_DB_PASSWORD_FILE을 읽지 못했습니다.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "PostgreSQL 데이터 저장소 URL에 데이터베이스 이름이 있어야 합니다.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "PostgreSQL 데이터 저장소 URL에 호스트가 있어야 합니다.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "데이터 저장소 URL에 PostgreSQL 비밀번호를 설정하지 못했습니다.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "PostgreSQL 데이터 저장소에는 SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE 또는 URL 비밀번호가 필요합니다.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "PostgreSQL 데이터 저장소 URL에 sslmode를 명시해야 합니다.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "이 PostgreSQL SSL 모드는 지원되지 않습니다.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "데이터 저장소 URL에 PostgreSQL 사용자 이름을 설정하지 못했습니다.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "PostgreSQL 데이터 저장소에는 SCRYER_DB_USER 또는 URL 사용자 이름이 필요합니다.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "복원된 도메인 이벤트 데이터를 인코딩하지 못했습니다.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "복원된 릴리스 설명을 압축하지 못했습니다.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "복원된 릴리스 설명을 인코딩하지 못했습니다.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "복원된 릴리스 설명이 있지만 null로 인코딩되어 있습니다.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID":
    "복원된 값에 올바르지 않은 JSON이 있습니다.",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "복원된 필수 값이 null입니다.",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "복원된 테이블의 행 수가 백업과 일치하지 않습니다.",
  "error.reason.DATASTORE_URL_INVALID": "SCRYER_DB_URL이 올바르지 않습니다.",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "데이터 저장소 URL은 SQLite 또는 PostgreSQL을 사용해야 합니다.",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "지원되지 않는 추천 컨텍스트 변경 유형입니다.",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND":
    "추천 홈 히어로를 찾을 수 없습니다.",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "추천 증분 새로고침의 변경 대상이 250개를 넘어 SMG 한도를 초과합니다.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "보류 중인 추천 변경의 이전 대상 JSON이 올바르지 않습니다.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "보류 중인 추천 변경의 원본 대상 JSON이 올바르지 않습니다.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "보류 중인 추천 변경에 원본 대상 JSON이 없습니다.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "보류 중인 추천 변경에 대상 키가 없습니다.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "보류 중인 추천 재매칭에 이전 대상 키가 없습니다.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "보류 중인 추천 제거에 대상 키가 없습니다.",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "다운로드 클라이언트 구성 JSON이 올바르지 않습니다.",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "다운로드 클라이언트 구성 JSON이 올바르지 않습니다.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "저장된 원격 경로 매핑이 올바르지 않습니다.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "원격 경로 매핑 줄이 이미 매핑된 원격 경로를 반복합니다.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "각 원격 경로 매핑 줄은 REMOTE => LOCAL 형식을 사용해야 합니다.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "원격 경로 매핑의 로컬 경로는 절대 경로여야 합니다.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "원격 경로 매핑의 원격 경로는 공백으로 끝날 수 없습니다.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "원격 경로 매핑의 원격 경로는 공백으로 시작할 수 없습니다.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "원격 경로 매핑 줄에 로컬 경로가 없습니다.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "원격 경로 매핑 줄에 원격 경로가 없습니다.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "이 플러그인은 진행 중인 설치가 없습니다.",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "에피소드를 찾을 수 없습니다.",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED":
    "이 라이브러리에 접근할 권한이 없습니다.",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "외부 계정이 이미 다른 제공자 신원에 연결되어 있습니다.",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "이 계정은 이미 다른 사용자에게 연결되어 있습니다.",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "외부 애플리케이션의 API 버전이 지원되지 않습니다.",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "외부 애플리케이션의 버전을 확인할 수 없습니다.",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "외부 애플리케이션이 API 버전을 알려 주지 않았습니다.",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST":
    "소스 URL의 호스트가 올바르지 않습니다.",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "가져오기 세션이 더 이상 없습니다. 다시 연결하세요.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "소스 URL이 다른 애플리케이션의 것입니다.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID":
    "소스 URL이 올바르지 않습니다.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "소스 URL에는 쿼리 문자열이나 프래그먼트를 포함할 수 없습니다.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "소스 애플리케이션에 연결할 수 없습니다. URL과 실행 여부를 확인하세요.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "소스 애플리케이션이 API 키를 거부했습니다.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "소스 애플리케이션에 요청이 너무 많습니다. 잠시 후 다시 시도하세요.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "소스 애플리케이션이 예상한 API를 제공하지 않습니다. URL과 기본 경로를 확인하세요.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "소스 애플리케이션이 Scryer가 읽을 수 없는 응답을 반환했습니다.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "소스 애플리케이션이 Scryer가 허용하는 것보다 많은 데이터를 반환했습니다.",
  "error.reason.RULE_IMPORT_INVALID_REQUEST":
    "이 규칙 가져오기 요청이 올바르지 않습니다.",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "이 가져오기는 이미 다른 소스로 시작되었습니다. 새 가져오기를 시작하세요.",
  "error.reason.RULE_IMPORT_NOT_OWNED":
    "이 규칙 가져오기가 없거나 다른 사용자의 것입니다.",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "실행 중인 규칙 가져오기가 너무 많습니다. 하나가 끝날 때까지 기다리세요.",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED":
    "이 소스에는 API 키가 필요합니다.",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer는 아직 이 소스의 규칙을 변환할 수 없습니다.",
  "error.reason.RULE_IMPORT_FETCH_FAILED":
    "소스 애플리케이션에서 규칙을 읽을 수 없습니다.",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "소스의 규칙 수가 한 번의 가져오기에서 허용하는 수보다 많습니다.",
  "error.reason.RULE_IMPORT_INTERRUPTED":
    "규칙 가져오기가 끝나기 전에 중단되었습니다.",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS":
    "같은 이름의 규칙이 이미 있어 건너뛰었습니다.",
  "error.reason.RULE_IMPORT_ITEM_FAILED": "이 규칙을 가져올 수 없습니다.",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "소스에서 일부 품질 프로필을 읽을 수 없습니다.",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "소스가 한 번의 가져오기에서 읽을 수 있는 것보다 많은 연결된 애플리케이션을 참조합니다.",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "이 사용자 지정 형식은 Scryer가 변환할 수 없는 조건을 사용하므로 규칙을 저장하지 않았습니다.",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "이 사용자 지정 형식을 읽을 수 없어 규칙을 저장하지 않았습니다.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "품질 프로필마다 이 형식의 점수가 다르며, Scryer가 그중 일부를 하나의 Scryer 품질 프로필에 대응시킬 수 없습니다. 검토하기 전까지 규칙 점수는 0입니다.",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer가 자체 설정으로 가져오기를 준비할 수 없습니다. 저장된 규칙이 없습니다.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "점수는 같은 이름의 Scryer 품질 프로필을 따릅니다.",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "모든 품질 프로필에서 이 형식의 점수가 0이므로 규칙 점수도 0입니다.",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "이 규칙 그룹을 변환할 수 없어 직접 완성할 시작 규칙으로 저장했습니다.",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr가 한 번의 가져오기에서 읽을 수 있는 것보다 많은 데이터를 반환했습니다.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "Maintainerr의 규칙 그룹을 읽을 수 없습니다.",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "Maintainerr의 규칙 카탈로그를 읽을 수 없습니다.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "Maintainerr의 규칙 그룹 수가 한 번의 가져오기에서 허용하는 수보다 많습니다.",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "Maintainerr가 반환한 Sonarr 또는 Radarr 품질 프로필을 읽을 수 없습니다.",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "이 버전의 외부 애플리케이션은 지원되지 않습니다. 더 새로운 메이저 버전이 필요합니다.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "라이브러리 루트를 타이틀 폴더로 지정할 수 없습니다.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "이 폴더를 다른 타이틀이 소유한 폴더와 비교할 수 없습니다.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "다른 타이틀이 소유한 폴더는 검사할 수 없습니다.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "타이틀 폴더를 검사할 수 없습니다.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "타이틀 폴더를 확인할 수 없습니다.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "이 폴더는 이미 다른 타이틀이 소유하고 있습니다.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "타이틀에 기록된 폴더가 타이틀 폴더가 아니라 라이브러리 루트입니다. 먼저 타이틀의 폴더를 수정하세요.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "이 폴더가 다른 타이틀이 소유한 폴더와 겹칩니다.",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "라이브러리 루트 밖의 타이틀 폴더는 지정할 수 없습니다.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "휴지통 복원 위치가 다른 타이틀이 소유한 폴더와 겹칩니다. 휴지통의 파일은 보존되었습니다.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "휴지통 복원 경로가 타이틀이 현재 소유한 폴더 밖에 있습니다. 복원하기 전에 폴더 변경을 해결하세요.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "이 타이틀은 이미 다른 폴더를 소유하고 있습니다.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "저장하는 동안 타이틀 폴더가 변경되었습니다. 다시 불러온 뒤 다시 시도하세요.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "타이틀 폴더는 상위 경로 이동이 없는 절대 경로여야 합니다.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "타이틀 폴더가 있는 드라이브 또는 볼륨이 없습니다.",
  "error.missingDriveNamed":
    "타이틀 폴더 {{titleFolder}}에 접근할 수 없습니다. 드라이브 또는 볼륨 {{missingDrive}}이(가) 없습니다.",
  "error.downloadClientFolderBehindLinkNamed":
    "다운로드 클라이언트 설정의 폴더가 링크이거나 링크를 거쳐 연결됩니다. 대신 다음 경로를 입력하세요: {{realPath}}",
  "error.downloadClientFolderUnreachableNamed":
    "다운로드 클라이언트 설정의 폴더 {{folder}}을(를) 사용할 수 없습니다. Scryer가 접근할 수 있는 기존 폴더의 전체 경로인지 확인하세요.",
  "error.weaverVersionUnsupportedNamed":
    "토렌트에는 Weaver {{requiredVersion}} 이상이 필요합니다. 이 Weaver의 버전은 {{reportedVersion}}입니다.",
  "error.downloadSubmitPayloadTooLargeForClientNamed":
    "다운로드 클라이언트 {{clientName}}에서 이 릴리스를 받을 수 없습니다. 필요한 요청 크기는 {{requestBytes}}이고 이 클라이언트의 한도는 {{limitBytes}}입니다.",
  "error.unprovenLinkLeftBehindNamed":
    "대상에 만든 링크가 소스와 같은 파일임을 확인할 수 없었고 제거할 수도 없어 {{leftBehindPath}}에 남아 있습니다. 소스는 보존되었습니다. 다시 시도하기 전에 해당 경로를 확인하세요.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "타이틀 폴더 경로가 필요합니다.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "구성된 미디어 루트가 비어 있습니다.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "구성된 미디어 루트가 디렉터리가 아닙니다.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "구성된 미디어 루트가 심볼릭 링크입니다.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "구성된 미디어 루트를 사용할 수 없습니다.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "구성된 미디어 루트를 읽을 수 없습니다.",
  "error.reason.FS_SAFETY_NETWORK_SHARE_ACCESS_DENIED":
    "네트워크 공유에서 이 경로에 대한 접근을 허용하지 않습니다.",
  "error.reason.FS_SAFETY_NETWORK_SHARE_LINK_COUNT_UNKNOWN":
    "이 파일은 네트워크 공유에 있으며, 공유에서는 다른 하드 링크가 있는지 알 수 없어 파일을 그대로 두었습니다.",
  "error.reason.FS_SAFETY_NETWORK_SHARE_NOT_CONNECTED":
    "네트워크 공유가 연결되어 있지 않습니다.",
  "error.reason.FS_SAFETY_NETWORK_SHARE_UNREACHABLE":
    "네트워크 공유가 응답하지 않았습니다.",
  "error.reason.FS_SAFETY_NETWORK_SHARE_UNREADABLE":
    "네트워크 공유의 이 경로를 읽을 수 없습니다.",
  "error.reason.HTTP_API_EXPLORER_DISABLED":
    "API 탐색기가 비활성화되어 있습니다.",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE":
    "API 탐색기 접근 모드가 중복되었습니다.",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID":
    "API 탐색기 접근 모드가 올바르지 않습니다.",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "API 탐색기 세션이 변경되었습니다.",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "API 탐색기에는 웹 세션이 필요합니다.",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID":
    "Authorization 헤더가 올바르지 않습니다.",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND": "백업 묶음을 찾을 수 없습니다.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "백업 다운로드 인증이 올바르지 않습니다.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "백업 다운로드 인증이 필요합니다.",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID":
    "백업 파일 이름이 올바르지 않습니다.",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND":
    "백업 메타데이터를 찾을 수 없습니다.",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "백업 다운로드 티켓 쿼리는 허용되지 않습니다.",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID":
    "릴리스 다운로드 요청이 올바르지 않습니다.",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "초기 설정 중에 기본 관리자 시드가 변경되었습니다.",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "이 조회 ID의 API 키는 환경 변수로 관리되지 않습니다.",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "인증 세션이 무효화되었습니다.",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED":
    "Emby 계정이 비활성화되어 있습니다.",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "Emby 관리자가 API 키 목록을 볼 수 없습니다.",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID":
    "Emby 아바타 식별자가 올바르지 않습니다.",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID":
    "Emby 기본 URL이 올바르지 않습니다.",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "Emby 기본 URL에는 경로를 포함할 수 없습니다.",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "Emby 기본 URL은 자격 증명, 쿼리, 프래그먼트가 없는 절대 HTTP(S) URL이어야 합니다.",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Emby Connect 자격 증명이 올바르지 않습니다.",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "Emby Connect 계정이 구성된 서버에 접근할 수 없습니다.",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Emby Connect 로그인에 실패했습니다.",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID":
    "Emby 자격 증명이 올바르지 않습니다.",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID":
    "Emby 자격 증명이 올바르지 않습니다.",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID":
    "Emby 엔드포인트 URL이 올바르지 않습니다.",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "Emby 계정은 로컬 관리자여야 합니다.",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "Emby 서버 식별 정보가 저장된 연결과 일치하지 않습니다.",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "입력한 URL은 Emby 서버가 아닙니다.",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "Emby API 키가 올바르지 않거나 사용자 목록을 볼 수 없습니다.",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "Emby 사용자 확인에 실패했습니다.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "연결할 때 외부 계정 식별 정보가 있어야 합니다.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "외부 계정을 찾을 수 없습니다.",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "Scryer API 키를 만들려면 Jellyfin 계정이 관리자여야 합니다.",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Jellyfin 관리자 자격 증명이 올바르지 않습니다.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "Jellyfin 관리자 토큰으로 API 키 목록을 볼 수 없습니다.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "Jellyfin API 키를 사용할 수 없습니다.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "Jellyfin API 키 URL이 올바르지 않습니다.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "Jellyfin API 키가 올바르지 않거나 사용자 목록 접근 권한이 없습니다.",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "Jellyfin 인증 URL이 올바르지 않습니다.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID":
    "Jellyfin 기본 URL이 올바르지 않습니다.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "Jellyfin 연결 기본 URL에는 쿼리나 프래그먼트를 포함할 수 없습니다.",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Jellyfin 자격 증명이 올바르지 않습니다.",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "입력한 URL이 Jellyfin 서버로 확인되지 않았습니다.",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "Jellyfin 시스템 정보 URL이 올바르지 않습니다.",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "Jellyfin 사용자 목록 URL이 올바르지 않습니다.",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID":
    "Jellyfin 사용자 ID가 올바르지 않습니다.",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "Jellyfin API 키가 올바르지 않거나 사용자 목록을 볼 수 없습니다.",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "Jellyfin 사용자 URL이 올바르지 않습니다.",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Jellyfin 사용자 확인에 실패했습니다.",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "마지막으로 남은 로그인 방법은 제거할 수 없습니다.",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "로그인 확인 요청을 찾을 수 없습니다.",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "미디어 서버 기본 URL이 올바르지 않습니다.",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "미디어 서버 새로고침에는 API 키가 필요합니다.",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "미디어 서버 카탈로그 스캔에는 API 키가 필요합니다.",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "미디어 서버 신호를 읽으려면 제공자 사용자 ID가 필요합니다.",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth 클라이언트가 비활성화되었거나 사용할 수 없습니다.",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND":
    "OAuth 권한 부여를 찾을 수 없습니다.",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "패스키 삭제 세션이 더 이상 유효하지 않습니다.",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "패스키 등록 세션이 더 이상 유효하지 않습니다.",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED":
    "더 이상 비밀번호를 변경할 필요가 없습니다.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID":
    "Plex 인증 토큰이 올바르지 않습니다.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED":
    "Plex 인증 토큰이 필요합니다.",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "Plex 새로고침에는 선택한 서버가 필요합니다.",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "Plex 카탈로그 스캔에는 선택한 서버가 필요합니다.",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "Plex 계정이 구성된 서버에 접근할 수 없습니다.",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "Plex 토큰이 올바르지 않거나 사용자 목록을 볼 수 없습니다.",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "복구 코드 교체 세션이 더 이상 유효하지 않습니다.",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND":
    "TOTP 확인 요청을 찾을 수 없습니다.",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND":
    "TOTP 자격 증명을 찾을 수 없습니다.",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "TOTP 비활성화 세션이 더 이상 유효하지 않습니다.",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "TOTP 등록 세션이 더 이상 유효하지 않습니다.",
  "error.reason.IDENTITY_USER_NOT_FOUND": "사용자를 찾을 수 없습니다.",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND":
    "사용자 UI 설정을 찾을 수 없습니다.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "WebAuthn 인증 요청을 찾을 수 없습니다.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "WebAuthn 자격 증명을 찾을 수 없습니다.",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "활성 가져오기 스트림을 찾을 수 없습니다.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "압축 파일 탐색의 디렉터리 또는 깊이 한도를 초과했습니다.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "압축 파일 탐색 항목 한도를 초과했습니다.",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "압축 파일 항목이 압축 해제 디렉터리를 벗어납니다.",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "다운로드의 압축 파일을 해제하는 중입니다. 가져오기가 완료를 기다립니다.",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "다운로드의 압축 해제 폴더에 Scryer가 만들지 않은 항목이 있어 그대로 두었습니다. 폴더를 비운 뒤 가져오기를 다시 시도하세요.",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "이전에 다운로드의 압축 해제가 실패했습니다. 아직 다음 시도 시각이 되지 않았습니다.",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "다운로드의 압축 해제에 실패했습니다. 가져오기가 나중에 다시 시도합니다.",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "다운로드의 압축 해제가 너무 오래 걸렸습니다. 가져오기가 나중에 다시 시도합니다.",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "다운로드의 압축 해제가 모든 시도에서 실패했습니다. 다시 시도하려면 가져오기를 재시도하세요.",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "이전에 다운로드의 압축 해제가 차단되었습니다. 다시 시도하려면 가져오기를 재시도하세요.",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "다운로드했지만 파일이 라이브러리에 있는 파일보다 낫지 않았습니다. 다시 다운로드되지 않도록 모든 인덱서에서 차단했습니다.",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "압축 해제 결과를 준비하기 전에 가져오기 대상이 확정되어야 합니다.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "압축 파일 안에 2단계보다 깊게 중첩된 압축 파일이 있습니다.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "압축 파일 안에 중첩된 압축 파일이 16개를 넘습니다.",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "압축 파일이 타이틀과 매칭되었지만 압축 해제된 파일을 복사 없이 타이틀 대상 위치로 옮길 수 없습니다.",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "압축 해제 출력 디렉터리가 준비 작업 공간 안에 있지 않습니다.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "압축 플러그인이 이 압축 형식의 해제를 지원하지 않습니다.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "압축 플러그인 매니페스트 출력이 일반 파일이 아닙니다.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "압축 플러그인 매니페스트에 기록된 압축 해제 파일 크기가 다릅니다.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "압축 플러그인 출력에 심볼릭 링크가 있습니다.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "압축 플러그인 출력에 디렉터리가 너무 많습니다.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "압축 플러그인 출력에 항목이 너무 많습니다.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "압축 플러그인 출력에 파일이 너무 많습니다.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "압축 플러그인 출력이 2 TiB 한도를 초과합니다.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "압축 플러그인 출력이 일반 파일이 아닙니다.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "압축 플러그인 출력이 너무 큽니다.",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "압축 파일이 타이틀과 매칭되었지만 타이틀 대상 위치에 다시 압축 해제할 수 없습니다.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "압축 파일 소스가 자체 압축 해제 출력 안에 있습니다.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "압축 파일 소스 메타데이터가 소스 디렉터리를 벗어납니다.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "압축 파일 소스 메타데이터가 항목 한도를 초과합니다.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "압축 파일 소스 메타데이터는 일반 파일을 가리켜야 합니다.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "압축 파일 소스가 일반 디렉터리가 아닙니다.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_ON_NETWORK_SHARE":
    "네트워크 공유에 있는 압축 파일은 압축 해제할 수 없습니다. 다운로드가 로컬 폴더에 있어야 합니다.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "압축 파일 소스는 심볼릭 링크일 수 없습니다.",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "압축 해제 준비 출력 디렉터리가 비어 있지 않습니다.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Sonarr 또는 Radarr 가져오기 확인 결과를 더 이상 사용할 수 없습니다. 확인을 다시 시작하세요.",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "재시도를 요청하는 동안 가져오기가 변경되었습니다. 기록을 새로고침하세요.",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "기록된 정리에 올바른 라우팅 귀속 정보가 없습니다.",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "정리 위치 정보가 재사용되었거나 식별 정보가 모호합니다.",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID":
    "기록된 정리 상태가 올바르지 않습니다.",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "다운로드 클라이언트의 출력 루트는 삭제하지 않습니다.",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "다운로드 클라이언트 데이터가 구성된 라이브러리 루트와 겹치므로 삭제하지 않습니다.",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "클라이언트가 완료된 다운로드를 보고하지 않습니다. 가져오기 재시도로는 실패했거나 진행 중인 다운로드를 다시 시작할 수 없습니다.",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "클라이언트 작업 ID가 이제 다른 다운로드에 속합니다. 남아 있는 파일은 수동 가져오기를 사용하세요.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "클라이언트가 보고한 자막이 일반 파일이 아닙니다.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "클라이언트가 보고한 자막이 재분석 지점입니다.",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "클라이언트가 다른 다운로드 식별 정보를 반환했습니다. 새로고침하고 다시 시도하세요.",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "완료된 다운로드가 아직 확인되지 않았습니다. 확인된 후 다시 해제하세요.",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "완료된 소스에 신뢰할 수 있는 다운로드 식별 정보가 없습니다. 수동 가져오기를 사용하세요.",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "소스에 더 이상 파일이 없어 복사본을 대상 위치에 유지했습니다.",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "기존 대상이 소스 파일 자체인지 확인할 수 없습니다. 아무것도 제거하지 않았습니다. 유지된 경로가 표시되면 소스는 원래 이름 대신 그 위치에 있습니다.",
  "error.reason.IMPORT_DESTINATION_CONTENT_DIFFERS":
    "이 가져오기가 배치하지 않은 파일이 이미 대상 이름에 있으며, 그 내용이 소스와 다릅니다. 두 파일을 모두 유지했습니다.",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "기존 대상이 소스 파일 자체라서 소스를 제거하면 유일한 사본이 사라집니다. 아무것도 제거하지 않았습니다.",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "이 가져오기가 놓지 않은 파일이 이미 대상 위치에 있습니다. 그 파일은 교체하지 않았습니다.",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "디스크 가져오기 대상은 명시적 에피소드 매핑과 정확히 일치해야 합니다.",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "디스크 선택에는 별도의 에피소드나 시리즈 영화 대상을 포함할 수 없습니다.",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "디스크 선택이 올바르지 않거나 매핑 한도를 초과했습니다.",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "디스크 타이틀에는 서로 다른 명시적 단일 에피소드 매핑이 필요합니다.",
  "error.reason.IMPORT_DISK_FULL": "파일을 가져올 디스크 공간이 부족합니다.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED":
    "이 다운로드는 이미 가져오는 중입니다.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "다운로드가 이미 처리되었습니다. 기록을 새로고침하세요.",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "이 다운로드는 가져오기 재시도 조정을 기다리고 있습니다.",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "다운로드가 사용 중이거나 가져오기가 변경되었습니다. 새로고침하고 다시 시도하세요.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "다운로드 클라이언트의 완료된 다운로드를 데이터 정리에 사용할 수 없습니다.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "다운로드 클라이언트 구성이 더 이상 이 소스와 일치하지 않습니다. 수동 가져오기를 사용하세요.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND":
    "다운로드 클라이언트를 찾을 수 없습니다.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "다운로드 클라이언트 경로 매핑의 로컬 루트를 사용할 수 없습니다.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "다운로드 클라이언트 데이터 정리 체크포인트가 디렉터리가 아닙니다.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "다운로드 클라이언트 데이터 정리에는 구성된 클라이언트 ID가 필요합니다.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "다운로드 클라이언트 데이터 경로는 절대 경로여야 합니다.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "다운로드 클라이언트 데이터 경로가 파일, 디렉터리, 심볼릭 링크 중 어느 것도 아닙니다.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "다운로드 클라이언트 데이터 경로가 클라이언트의 출력 루트 밖에 있습니다.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "다운로드 클라이언트 데이터 경로가 심볼릭 링크를 거칩니다.",
  "error.reason.IMPORT_DOWNLOAD_FAILED":
    "다운로드에 실패했습니다. 가져오기 전에 다운로드를 다시 시도하세요.",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "다운로드에 압축 파일 세트가 256개를 넘습니다.",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "이 다운로드에는 아직 안정적인 식별 정보가 없어 소스를 계속 보류합니다.",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "이 다운로드의 가져오기에는 해제를 승인할 기준 타이틀이 없습니다.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "다운로드 데이터 디렉터리가 더 이상 실제 디렉터리가 아닙니다.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "다운로드 데이터 디렉터리에 항목이 너무 많아 안전하게 목록을 만들 수 없습니다.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "다운로드 데이터 목록 항목이 안전한 상대 경로가 아닙니다.",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "클라이언트의 현재 다운로드 상태를 확인할 수 없습니다. 기록을 사용할 수 있게 되면 다시 시도하세요.",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "이 다운로드는 아직 가져오는 중입니다. 완료된 후 소스를 해제하세요.",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "접근할 수 있는 라이브러리가 없습니다.",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED": "에피소드를 불러올 수 없습니다.",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "에피소드를 찾을 수 없습니다.",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "에피소드형 디스크에는 재생 타이틀 매핑이 필요합니다. 영화 디스크에는 에피소드를 매핑할 수 없습니다.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "외부 가져오기 설정에 같은 항목이 두 번 이상 있습니다.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "외부 가져오기 설정의 instanceId가 중복되었습니다.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "외부 가져오기 설정의 비밀 값 초안은 비워 둘 수 없습니다. 대신 초안을 지우세요.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "외부 가져오기 설정의 비밀 값이 너무 깁니다.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "외부 가져오기 설정의 비밀 값은 비워 둘 수 없습니다.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "외부 가져오기 설정은 종류별로 최대 500개의 재정의를 지원합니다.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "외부 가져오기 설정은 최대 25개의 인스턴스 API 키를 지원합니다.",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "압축 해제 작업 공간에 접근할 수 없습니다.",
  "error.reason.IMPORT_FILE_NOT_FOUND": "소스 파일을 찾을 수 없습니다.",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "가져온 후 파일 데이터가 변경되었습니다. 소스와 클라이언트 항목을 유지합니다.",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "파일 데이터 정리에는 영구적인 작업 소유 정보가 필요합니다.",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "파일 데이터의 소유를 확인하지 못했습니다. 소스와 클라이언트 항목을 유지합니다.",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "이 다운로드의 출처인 받기 기록을 확인할 수 없습니다. 확인할 수 있게 되면 다시 해제하세요.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "가져온 동영상에 파일 이름 본문이 없습니다.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "가져온 동영상에 상위 디렉터리가 없습니다.",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "씬 자막에 할당된 디스크 용량이 부족합니다. 작업 공간은 보존되었습니다.",
  "error.reason.IMPORT_IO_FAILED": "파일 시스템 작업에 실패했습니다.",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED":
    "이 라이브러리에 접근할 권한이 없습니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "수동 가져오기 후보 ID는 고유해야 합니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "수동 가져오기 후보 ID가 필요합니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "수동 가져오기 후보가 하나 이상 필요합니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "수동 가져오기 에피소드 대상이 이 타이틀에 속하지 않습니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "수동 가져오기 에피소드 대상을 사용할 수 없습니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "수동 가져오기 파일에는 파일 이름이 있어야 합니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "수동 가져오기 파일이 신뢰할 수 있는 소스 루트 밖에 있습니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "수동 가져오기 파일 경로가 신뢰할 수 있는 소스 루트 밖에 있습니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "수동 가져오기 파일에 접근할 수 없습니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "수동 가져오기 매핑은 에피소드나 연결된 영화 중 하나만 대상으로 할 수 있습니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "수동 가져오기 매핑은 에피소드나 연결된 영화를 대상으로 해야 합니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "수동 가져오기 경로에 접근할 수 없습니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "수동 가져오기 요청자가 더 이상 존재하지 않습니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "수동 가져오기 요청에 요청자가 없습니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "수동 가져오기 시리즈 영화 대상이 이 타이틀에 속하지 않습니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "수동 가져오기 시리즈 영화 대상을 사용할 수 없습니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "수동 가져오기 소스의 표준 다운로드 식별 정보가 충돌합니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE":
    "수동 가져오기 소스가 파일이 아닙니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "수동 가져오기 소스 루트가 파일이나 디렉터리가 아닙니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "수동 가져오기 소스 루트가 필요합니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "수동 가져오기 소스 루트에 접근할 수 없습니다.",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "수동 가져오기 타이틀이 이 다운로드를 받은 Scryer 제출과 일치하지 않습니다.",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "직접 선택한 타이틀이 이 다운로드가 제출된 타이틀이 아닙니다.",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "매핑된 디스크 에피소드가 더 이상 가져오기 타이틀에 속하지 않습니다.",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "가져오기 메타데이터가 게시되기 전에 미디어 파일이 변경되었습니다.",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND": "미디어 파일을 찾을 수 없습니다.",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "구성된 미디어 루트를 확인할 수 없어 이 파일을 안전하게 업그레이드할 수 없습니다.",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "여러 씬 자막이 같은 대상 위치에 매핑됩니다. 소스는 보존되었습니다.",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "더 최근의 가져오기 시도가 이 다운로드를 소유하고 있습니다. 기록을 새로고침하세요.",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES":
    "이 가져오기는 소스를 보류하고 있지 않습니다.",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "재시도할 완료된 가져오기 시도가 없습니다. 수동 가져오기를 사용하세요.",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "NZBGet 정리 식별 정보가 변경되었습니다.",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "NZBGet 기록을 제거하면 보존 중이거나 확인되지 않은 데이터가 삭제됩니다.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "NZBGet 기본 삭제의 상위 항목을 사용할 수 없습니다.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "NZBGet 기본 삭제 경로를 확인하지 못했습니다.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "이 다운로드의 NZBGet 정리 정보를 더 이상 사용할 수 없습니다.",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "이전 파일이 현재 미디어 루트 밖에 있어 업그레이드를 거부합니다. 기존 파일을 이동, 교체 또는 삭제할 때까지 이전 루트를 구성된 상태로 두세요.",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "데이터 디렉터리의 소유를 확인하지 못해 공유 디렉터리 삭제를 거부합니다.",
  "error.reason.IMPORT_PAYLOAD_SHARE_LOCATION_UNRESOLVED":
    "이 다운로드를 가져온 네트워크 공유 폴더가 더 이상 저장된 위치로 연결되지 않습니다. 파일은 유지되었습니다.",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "데이터가 휴지통 루트와 겹칩니다.",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "다운로드 클라이언트 데이터 경로는 파일 시스템 루트이거나 상위 경로 이동을 포함할 수 없습니다.",
  "error.reason.IMPORT_PERMISSION_DENIED":
    "파일 시스템이 가져오기 접근을 거부했습니다.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Prowlarr 가져오기 확인 결과를 더 이상 사용할 수 없습니다. 확인을 다시 시작하세요.",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "가져오기 기록이 완료된 소스 식별 정보와 충돌합니다. 수동 가져오기를 사용하세요.",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "이전 파일의 루트에 대한 휴지통 설정을 확인할 수 없어 업그레이드를 거부합니다.",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "이전 파일이 일반 파일이 아니므로 업그레이드 중에 교체하지 않습니다.",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "이 소스를 해제하면 가져오기를 해결할 권한이 없는 타이틀의 가져오기도 해제됩니다.",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "가져오기를 찾을 수 없습니다.",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "이 가져오기 재시도가 이미 실행 중이거나 조정을 기다리고 있습니다.",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND":
    "재시도할 가져오기 기록을 찾을 수 없습니다.",
  "error.reason.IMPORT_DOWNLOAD_NO_LONGER_TRACKED":
    "이 가져오기는 완료되지 않았으며, Scryer가 해당 다운로드를 더 이상 추적하지 않습니다.",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "반복된 시도에 진척이 없어 자동 가져오기 재시도를 중단했습니다. 원인을 해결한 뒤 가져오기를 다시 시도하세요.",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "가져오기 메타데이터가 게시되기 전에 저장된 디스크 선택이 변경되었습니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "씬 자막 전체 크기 한도를 초과했습니다. 작업 공간은 보존되었습니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "씬 자막 전달 컨텍스트를 사용할 수 없습니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "씬 자막 대상 위치에 내용이 다른 파일이 이미 있습니다. 소스는 보존되었습니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "씬 자막 디렉터리 항목 한도를 초과했습니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "씬 자막 디렉터리 중첩 한도를 초과했습니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "씬 자막 파일 수 한도를 초과했습니다. 작업 공간은 보존되었습니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "씬 자막 핸들이 소유한 작업 공간 밖에 있거나 재분석 지점입니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "씬 자막 핸들 경로가 올바른 UTF-16이 아닙니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "씬 자막이 소유한 작업 공간 밖에 있습니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "씬 자막이 크기 제한 안의 일반 파일이 아닙니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "씬 자막이 일반 파일이 아닙니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "씬 자막 경로 구성 요소가 올바르지 않습니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "씬 자막 경로에 심볼릭 링크가 있습니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID":
    "씬 자막 경로가 올바르지 않습니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "씬 자막 경로에 파일 이름이 없습니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "씬 자막 크기 한도를 초과했습니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "씬 자막 준비에는 소유한 압축 작업 공간이 필요합니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "씬 자막 준비 작업 공간을 사용할 수 없습니다.",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "씬 자막 작업 공간 식별 정보가 변경되었습니다.",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "예약 스크립트에는 일정이 필요합니다.",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "스크립트를 찾을 수 없습니다.",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "스크립트의 트리거는 생성 후 변경할 수 없습니다.",
  "error.reason.IMPORT_SOURCE_JOB_FAILED": "소스 다운로드에 실패했습니다.",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE":
    "수동 가져오기 소스를 사용할 수 없습니다.",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "실패했거나 건너뛴 가져오기만 재시도할 수 있습니다.",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "이전 파일이 심볼릭 링크이므로 업그레이드 중에 교체하지 않습니다.",
  "error.reason.IMPORT_UNAVAILABLE":
    "이 가져오기는 더 이상 취소할 수 없습니다.",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH":
    "압축 파일 항목 경로가 안전하지 않습니다.",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "대체 파일 준비에 실패해 기존 파일을 유지했습니다.",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "휴지통 경로가 안전하지 않아 업그레이드를 거부합니다.",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "이 작업을 수행할 권한이 없습니다.",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "API 키가 가려진 자리 표시자로 보입니다. 실제 키를 입력하세요.",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "대상을 거치는 HTTP/3 CONNECT를 테스트하려면 인덱서를 할당하세요.",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "기본 URL에 자격 증명을 포함할 수 없습니다.",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED":
    "기본 URL에 호스트가 있어야 합니다.",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "기본 URL은 http 또는 https를 사용해야 합니다.",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "챌린지 해결 프록시는 사용자 이름이나 비밀번호를 받지 않습니다.",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED": "클라이언트 ID가 필요합니다.",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED":
    "클라이언트 이름은 비워 둘 수 없습니다.",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED":
    "클라이언트 유형이 필요합니다.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "이 다운로드는 이미 처리 중입니다.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "다운로드가 이미 해결되어 무시할 항목이 없습니다.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "다운로드 클라이언트 구성이 올바르지 않습니다.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "다운로드 클라이언트 구성을 찾을 수 없습니다.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "다운로드 클라이언트가 인덱서에 필요한 모든 프로토콜 계열을 지원하지 않습니다.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "이 다운로드 클라이언트는 비밀번호 재시도를 지원하지 않습니다.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "다운로드 클라이언트 필드를 하나 이상 입력해야 합니다.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "다운로드 클라이언트 항목 ID가 필요합니다.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "다운로드 클라이언트 이름이 필요합니다.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "이 다운로드 클라이언트 유형은 지원되지 않습니다.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "이 다운로드는 지금 수동으로 가져올 수 있는 상태가 아닙니다.",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "다운로드 제출을 찾을 수 없습니다.",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE":
    "다운로드를 더 이상 수동으로 가져올 수 없습니다.",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "외부 연결 경로를 테스트하기 전에 이 프록시를 활성화하세요.",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "필수 필드가 비어 있습니다.",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "보류된 소스를 정리할 수 없습니다.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "HTTP/3 CONNECT 엔드포인트는 경로, 쿼리, 프래그먼트 없는 https://host[:port] 형식이어야 합니다.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "HTTP/3 CONNECT에는 https 엔드포인트가 필요합니다.",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "HTTP 프록시 기본 URL은 http 또는 https를 사용해야 합니다.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "인덱서 구성 ID가 필요합니다.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID":
    "인덱서 구성이 올바르지 않습니다.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "인덱서 설정은 JSON 객체여야 합니다.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND":
    "인덱서 구성을 찾을 수 없습니다.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "인덱서 연결 테스트가 올바른 Newznab caps 문서를 반환하지 않았습니다.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "인덱서 연결 테스트에 실패했습니다.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "다운로드 클라이언트 연결 테스트에 실패했습니다.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FOLDER_UNREACHABLE":
    "다운로드 클라이언트 설정의 폴더를 사용할 수 없습니다. Scryer가 접근할 수 있는 기존 폴더의 전체 경로인지 확인하세요.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_READ_ONLY_FOLDER_INSIDE_WRITABLE":
    "다운로드 클라이언트 설정의 읽기 전용 폴더가 클라이언트가 변경할 수 있는 폴더 안에 있습니다. 서로 겹치지 않는 폴더를 선택하세요.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_WRITABLE_FOLDER_INSIDE_WRITABLE":
    "다운로드 클라이언트 설정의 쓰기 가능한 폴더가 클라이언트가 변경할 수 있는 다른 폴더 안에 있습니다. 서로 겹치지 않는 폴더를 선택하세요.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FOLDER_BEHIND_LINK":
    "다운로드 클라이언트 설정의 폴더가 링크이거나 링크를 거쳐 연결됩니다. 링크가 가리키는 실제 경로를 입력하세요.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "인덱서에 연결할 수 없습니다.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "인덱서 연결 URL이 필요합니다.",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "이 인덱서는 토렌트를 지원하지 않으므로 시딩 프로필을 할당할 수 없습니다.",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "인덱서 필드를 하나 이상 입력해야 합니다.",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED": "인덱서 ID가 필요합니다.",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED":
    "인덱서 이름은 비워 둘 수 없습니다.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "인덱서 플러그인이 연결 URL 필드를 둘 이상 선언합니다.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "인덱서 제공자가 지원하는 프로토콜 계열을 선언하지 않았습니다.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "이 인덱서 제공자 유형은 지원되지 않습니다.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "인덱서 제공자를 사용할 수 없습니다.",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED":
    "인덱서가 요청을 거부했습니다.",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "검증 중에 인덱서 설정이 변경되었습니다. 다시 불러온 뒤 다시 테스트하세요.",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED":
    "이 라이브러리에 접근할 권한이 없습니다.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "관리되는 하위 인덱서는 직접 동기화할 수 없습니다.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "관리되는 하위 인덱서는 상위 동기화로 제어됩니다.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "관리되는 하위 인덱서는 상위 동기화로 제어되므로 직접 편집할 수 없습니다.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "관리되는 하위 인덱서에는 하위 키가 필요합니다.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "관리되는 하위 인덱서에는 상위 항목이 필요합니다.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "관리되는 하위 계획에 같은 하위 키가 두 번 이상 있습니다.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "관리되는 각 하위 인덱서 항목에는 하위 키가 필요합니다.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "관리되는 하위 항목에는 이름이 필요합니다.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "관리되는 하위 항목에는 제공자 유형이 필요합니다.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "관리되는 하위 라우팅에 같은 범위가 두 번 이상 있습니다.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "관리되는 하위 라우팅 범위가 지원되지 않습니다.",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "관리되는 인덱서는 프록시를 사용할 수 없습니다. 챌린지 해결은 관리 애플리케이션이 담당합니다.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "수동 가져오기 후보를 사용할 수 없습니다.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "수동 가져오기 파일을 더 이상 사용할 수 없습니다.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_OTHER_PICK_QUEUED":
    "이 다운로드의 다른 수동 가져오기가 다른 선택 사항으로 이미 대기 중이거나 실행 중입니다. 이번 선택은 사용되지 않았습니다. 해당 가져오기가 끝날 때까지 기다린 후 다시 가져오세요.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "수동 가져오기 선택이 변경되었습니다. 가져오기 대화 상자를 다시 여세요.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "수동 가져오기 선택의 타이틀을 사용할 수 없습니다.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "수동 가져오기 선택을 사용할 수 없습니다. 가져오기 대화 상자를 다시 여세요.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "수동 가져오기 타이틀이 이 다운로드를 받은 Scryer 제출과 일치하지 않습니다.",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "매핑된 다운로드 클라이언트가 더 이상 존재하지 않습니다.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "분당 최대 쿼리 수는 1 이상이어야 하며, 제한을 두지 않으려면 비워 두세요.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "분당 최대 쿼리 수는 동기화하는 인덱서가 아니라 관리되는 각 인덱서에 설정합니다.",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "이 인덱서에 로컬로 설정한 월간 요청 한도에 도달했습니다.",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "이 인덱서에 로컬로 설정한 월간 받기 한도에 도달했습니다.",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "월간 인덱서 사용량을 안정적으로 확인할 수 없어 요청을 거부했습니다.",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "월간 요청 및 받기 한도는 양의 정수여야 하며, 제한을 두지 않으려면 비워 두세요.",
  "error.reason.INDEXER_DAILY_QUOTA_REQUEST_LIMIT_REACHED":
    "이 인덱서에 로컬로 설정한 일간 요청 한도에 도달했습니다.",
  "error.reason.INDEXER_DAILY_QUOTA_GRAB_LIMIT_REACHED":
    "이 인덱서에 로컬로 설정한 일간 받기 한도에 도달했습니다.",
  "error.reason.INDEXER_DAILY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "인덱서의 일간 사용량을 확실하게 확인할 수 없어 요청이 거부되었습니다.",
  "error.reason.INDEXER_DAILY_QUOTA_CONFIGURATION_INVALID":
    "일간 요청 및 받기 한도는 양의 정수여야 하며, 제한이 없으면 비워 두세요.",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "최소 시더 하한은 음수일 수 없습니다.",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "DNS 항목이 DNS 서버 주소가 아닙니다. `DNS` 줄에는 IP 주소를 입력합니다.",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "이 제공자 유형에 사용할 수 있는 인덱서 관리 클라이언트가 없습니다.",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "이 제공자 유형에 사용할 수 있는 인덱서 제공자가 없습니다.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "개인 키 암호는 SSH 터널에서만 사용합니다.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "호스트 키 고정은 SSH 터널 프록시에서만 사용합니다.",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "개인 키는 터널에서만 사용합니다.",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "비밀번호 재시도에는 정확한 다운로드 클라이언트가 필요합니다.",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "플러그인이 올바르지 않은 구성 필드를 반환했습니다.",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "개인 키는 -----BEGIN으로 시작하고 -----로 끝나는 PEM 블록이어야 합니다.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "이 제공자 유형은 관리되는 하위 동기화를 지원하지 않습니다.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED":
    "제공자 유형은 비워 둘 수 없습니다.",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Prowlarr 인덱서는 챌린지 해결기를 사용할 수 없습니다. 챌린지 처리는 Prowlarr가 담당합니다.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "Prowlarr 관리 상위 항목에는 시딩 프로필을 할당할 수 없습니다.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "Prowlarr 관리 상위 항목은 다운로드 클라이언트에 매핑할 수 없습니다.",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "이 유형의 프록시는 챌린지 해결 프로토콜을 사용하지 않습니다.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "프록시 기본 URL에 호스트가 있어야 합니다.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "프록시 기본 URL이 올바르지 않습니다. 지원되는 스킴, 호스트, 포트를 포함한 전체 URL을 입력하세요.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED":
    "프록시 기본 URL이 필요합니다.",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "프록시 구성을 찾을 수 없습니다.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "이 프록시는 활성화된 다운로드 클라이언트에 할당되어 있습니다.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "이 프록시는 활성화된 인덱서에 할당되어 있습니다.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "프록시 구성이 하나 이상의 다운로드 클라이언트에 할당되어 있습니다.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "프록시 구성이 하나 이상의 인덱서에 할당되어 있습니다.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED":
    "프록시 구성 ID가 필요합니다.",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND":
    "프록시 구성을 찾을 수 없습니다.",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID":
    "프록시 자격 증명이 올바르지 않습니다.",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "이 다운로드 클라이언트의 프록시가 비활성화되어 있습니다.",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "이 인덱서의 프록시가 비활성화되어 있습니다.",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "프록시 필드를 하나 이상 입력해야 합니다.",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED": "프록시 이름이 필요합니다.",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "프록시 비밀번호에는 사용자 이름이 필요합니다.",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "프록시 시간 제한은 1~120초여야 합니다.",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "프록시 기본 URL에 자격 증명을 넣을 수 없습니다. 사용자 이름과 비밀번호 필드를 사용하세요.",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "원격 DNS는 SOCKS 프록시에만 적용됩니다.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "시딩 프로필 필드를 하나 이상 입력해야 합니다.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "시딩 프로필 ID가 필요합니다.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND":
    "시딩 프로필을 찾을 수 없습니다.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "시딩 프로필이 아직 인덱서나 다운로드 클라이언트에 할당되어 있습니다.",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "SOCKS4 프록시는 자격 증명을 전달하지 않습니다. 인증 프록시에는 SOCKS5를 사용하세요.",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "SOCKS4 프록시 기본 URL은 socks4 또는 socks4a를 사용해야 합니다.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "socks5h:// 및 socks4a:// 스킴은 프록시에서 이름을 확인합니다. 로컬에서 확인하려면 socks5:// 또는 socks4://를 사용하세요.",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "SOCKS5 프록시 기본 URL은 socks5 또는 socks5h를 사용해야 합니다.",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID":
    "SSH 개인 키를 읽을 수 없습니다.",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "SSH 터널은 비밀번호를 받지 않습니다. Ed25519 또는 ML-DSA 개인 키를 사용하세요.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "SSH 터널에는 Ed25519 또는 ML-DSA 개인 키가 필요합니다.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "SSH 터널에는 사용자 이름이 필요합니다.",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "SSH 터널 기본 URL은 ssh를 사용해야 합니다.",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "저장된 프록시 프로토콜이 제공자와 일치하지 않습니다.",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "테스트 URL은 HTTP 또는 HTTPS를 사용하고 자격 증명을 포함하지 않아야 합니다.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "이 추적 중인 다운로드는 처리 중입니다.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND":
    "추적 중인 다운로드를 찾을 수 없습니다.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "가져오기가 차단되었거나 실패한 다운로드만 무시할 수 있습니다.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_WAITING_FOR_IMPORT_RETRY":
    "재시도를 기다리는 가져오기만 지금 재시도할 수 있습니다.",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE":
    "터널 MTU가 허용 범위를 벗어났습니다.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "WireGuard 인터페이스 주소가 올바르지 않습니다.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "WireGuard 터널에는 인터페이스 주소가 하나 이상 필요합니다. WireGuard 구성의 `Address` 줄을 복사하세요(예: `10.6.0.2/32`).",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "WireGuard 기본 URL은 wireguard를 사용해야 합니다.",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "피어 공개 키, 사전 공유 키, 터널 주소, DNS 서버, MTU, keepalive는 WireGuard 터널에서만 사용합니다.",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID":
    "WireGuard 키가 올바르지 않습니다.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "WireGuard 터널은 사용자 이름이나 비밀번호가 아니라 키로 인증합니다.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "WireGuard 터널에는 재설정할 호스트 키가 없습니다.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "WireGuard 터널에는 `[Peer]` 섹션의 피어 공개 키가 필요합니다.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "WireGuard 터널에는 개인 키가 필요합니다. WireGuard 키는 `wg genkey`가 출력하는 그대로의 32바이트 base64 값입니다(`=`로 끝나는 44자).",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "릴리스 받기 작업은 받기 뮤테이션에서 시작해야 합니다.",
  "error.reason.JOB_TASK_FAILED": "요청한 백그라운드 작업이 실패했습니다.",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "수집 검색 작업은 수집 검색 뮤테이션에서 시작해야 합니다.",
  "error.reason.JOB_ACTION_PERMISSION_DENIED":
    "이 작업을 수행할 권한이 없습니다.",
  "error.reason.JOB_ALREADY_RUNNING": "이 작업은 이미 실행 중입니다.",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "애플리케이션 업그레이드 작업은 애플리케이션 업그레이드 뮤테이션에서 시작해야 합니다.",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN":
    "아트워크 인코딩이 종료되는 중입니다.",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "백그라운드 라이브러리 새로고침이 일시적으로 비활성화되어 있습니다.",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "사용자 지정 작업 실행에 스크립트가 지정되지 않았습니다.",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "사용자 지정 작업 실행에는 실행할 예약 스크립트의 ID가 필요합니다.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "추천 증분 갱신에는 활성 세대가 필요합니다.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "추천 증분 갱신에는 이전 지문이 필요합니다.",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "휴지통 비우기가 이미 실행 중입니다.",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN":
    "전체 해시 보충이 종료되는 중입니다.",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED":
    "이 라이브러리에 접근할 권한이 없습니다.",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "라이브러리 삭제 작업은 라이브러리를 삭제해서 시작해야 합니다.",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "위치 작업은 위치 작업 뮤테이션에서 시작해야 합니다.",
  "error.reason.JOB_IMPORT_JOBS_INVALID":
    "가져오기는 다운로드가 완료되거나 수동 가져오기가 대기열에 추가될 때 시작됩니다.",
  "error.reason.JOB_SERVICE_PASS_JOBS_INVALID":
    "이 작업은 해당 백그라운드 서비스가 실행할 때 시작됩니다.",
  "error.reason.JOB_OWN_FLOW_JOBS_INVALID":
    "이 작업은 작업 목록이 아니라 전용 화면에서 시작합니다.",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "미디어 파일 삭제 작업은 미디어 파일 삭제 뮤테이션에서 시작해야 합니다.",
  "error.reason.JOB_NO_LIBRARIES": "이 작업을 실행할 라이브러리가 없습니다.",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "이 작업은 구성된 일정에 따라서만 실행할 수 있습니다.",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "원래 경로가 라이브러리 루트 밖에 있어 이 휴지통 항목을 복원하지 않습니다.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "휴지통 일괄 작업에는 같은 항목을 두 번 이상 포함할 수 없습니다.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "휴지통 일괄 작업은 최대 250개 항목으로 제한됩니다.",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "휴지통 항목을 하나 이상 선택하세요.",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND": "휴지통 항목을 찾을 수 없습니다.",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "이 휴지통 항목에 대한 작업이 이미 실행 중입니다.",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "휴지통 영구 삭제 작업은 휴지통 뮤테이션에서 시작해야 합니다.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "이 휴지통 항목의 복원이 이미 실행 중입니다.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "선택한 대상 위치 중 하나에 대한 휴지통 복원이 이미 실행 중입니다.",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "휴지통 복원 작업은 휴지통 복원 뮤테이션에서 시작해야 합니다.",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "휴지통 복원 미리보기가 오래되었습니다. 충돌 선택을 다시 검토하세요.",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "복원 대상이 일반 파일이 아니므로 교체하지 않습니다.",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "휴지통을 사용할 수 없어 파일을 교체하지 않습니다.",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "확인 후 복원 대상이 변경되었습니다. 이 항목을 미리 보고 다시 시도하세요.",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "이 예약 스크립트는 이미 실행 중입니다.",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED":
    "이 예약 스크립트는 비활성화되어 있습니다.",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "이 예약 스크립트가 더 이상 존재하지 않습니다.",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "스크립트를 찾을 수 없습니다.",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT":
    "이 스크립트는 예약 스크립트가 아닙니다.",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "선택한 휴지통 항목은 같은 복원 대상을 공유할 수 없습니다.",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "점수를 새로고침할 파일, 시즌 또는 타이틀을 선택하세요.",
  "error.reason.JOB_SYMLINK_REFUSED":
    "복원 대상이 심볼릭 링크이므로 교체하지 않습니다.",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "타이틀 삭제 작업은 타이틀 삭제 뮤테이션에서 시작해야 합니다.",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "타이틀 이름 변경 작업은 이름 변경 뮤테이션에서 시작해야 합니다.",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "휴지통을 볼 권한이 없습니다.",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "자동 타이틀 탐색의 깊이 한도에 도달했습니다.",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE":
    "일괄 크기는 양수여야 합니다.",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "이 컬렉션은 이 타이틀에 속하지 않습니다.",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "구성된 루트 폴더가 올바르지 않습니다.",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "기본 라이브러리는 삭제할 수 없습니다.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "이 미디어 유형에는 기본 라이브러리가 없습니다.",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "이 라이브러리에서 지원하는 기본 모니터링을 선택하세요.",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "단일 파일 삭제로는 디렉터리를 삭제하지 않습니다.",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "이 경로는 구성된 루트 폴더 밖에 있으므로 삭제하지 않습니다.",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "이 경로에는 상위 디렉터리가 없으므로 삭제하지 않습니다.",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING":
    "이 라이브러리는 이미 삭제 중입니다.",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "대상 폴더에 독립되었거나 확인되지 않은 타이틀 경계가 있습니다.",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "대상 위치에 이미 파일이 있어 이 휴지통 파일을 복원하지 않습니다.",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "에피소드 폴더 선택 그룹이 올바르지 않습니다.",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID":
    "에피소드 폴더 패턴이 올바르지 않습니다.",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED":
    "에피소드 ID가 하나 이상 필요합니다.",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED":
    "에피소드를 하나 이상 선택해야 합니다.",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND":
    "외부 자막을 찾을 수 없습니다.",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "보류 중인 가져오기 파일을 선택한 영화에 연결하지 못했습니다.",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "보류 중인 가져오기 파일을 선택한 에피소드에 연결하지 못했습니다.",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "대상 폴더에 이미 다른 타이틀 폴더가 있습니다. 이 폴더는 타이틀 폴더가 아닌 정리용 폴더입니다.",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "폴더 소유 충돌은 연결하거나 채택할 수 없습니다.",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "연결된 폴더는 스캔하기 전에 소유를 명시적으로 해결해야 합니다.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_LIBRARY":
    "연결된 폴더가 라이브러리 폴더 안을 가리키므로 변환하지 않았습니다.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_TITLE_FOLDER":
    "연결된 폴더가 다른 타이틀의 폴더 안을 가리키므로 변환하지 않았습니다.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_UNAVAILABLE":
    "연결된 폴더의 대상을 읽을 수 없어 변환하지 않았습니다.",
  "error.reason.LIBRARY_LINKED_FOLDER_LINKS_NOT_SUPPORTED":
    "이 라이브러리의 저장소는 링크를 지원하지 않아 연결된 폴더를 변환하지 않았습니다.",
  "error.reason.LIBRARY_LINKED_FOLDER_CONVERSION_FAILED":
    "연결된 폴더를 링크로 이루어진 폴더로 변환할 수 없습니다.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "수명 주기 삭제 파일이 변경되었습니다. 다시 평가해야 합니다.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "수명 주기 삭제 지문이 변경되었습니다.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "수명 주기 삭제 대상이 변경되었습니다. 다시 평가해야 합니다.",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND":
    "미디어 파일을 찾을 수 없습니다.",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "미디어 식별 정보가 제안된 타이틀 폴더와 충돌합니다.",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "사용할 수 있는 구성된 미디어 루트가 없어 이 파일을 삭제하거나 복원하지 않습니다.",
  "error.reason.LIBRARY_NAME_REQUIRED": "라이브러리 이름이 필요합니다.",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "안전하게 삭제하는 데 사용할 수 있는 구성된 루트 폴더가 없습니다.",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "이 타이틀에는 파일이 있으므로 라이브러리 번호 체계는 파일을 옮기는 이름 변경과 함께만 바뀝니다.",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "이 보류 중인 가져오기는 라이브러리 번호 체계 선택을 기다리고 있지 않습니다.",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "일부 파일을 새 번호 체계로 옮길 수 없어 변경하지 않았습니다.",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "이 번호 체계의 에피소드 구성을 저장할 수 없어 번호 체계와 파일을 그대로 두었습니다.",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "번호 체계는 변경되었지만 에피소드 구성을 저장할 수 없었고 이전 번호 체계로 되돌릴 수도 없었습니다. 파일은 이동하지 않았습니다.",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "선택한 에피소드 중 하나 이상이 대상 타이틀에 속하지 않습니다.",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "제공자에서 다운로드한 자막만 차단 목록에 추가할 수 있습니다.",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE":
    "소유한 폴더를 사용할 수 없습니다.",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT":
    "경로는 루트를 벗어날 수 없습니다.",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "경로 또는 이름 템플릿에 올바르지 않은 경로 구성 요소가 있습니다. . 과 .. 이외의 비어 있지 않은 상대 구성 요소만 사용하세요.",
  "error.reason.LIBRARY_PATH_INVALID": "경로는 절대 경로여야 합니다.",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY":
    "라이브러리 경로가 디렉터리가 아닙니다.",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "이 경로는 구성된 미디어 루트 밖에 있으므로 삭제하거나 복원하지 않습니다.",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "이 보류 중인 가져오기는 이미 해결 중입니다.",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "보류 중인 가져오기 디렉터리에 연결할 파일이 없습니다.",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "보류 중인 가져오기의 타이틀을 알 수 없습니다.",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "보류 중인 가져오기 파일을 사용할 수 없습니다.",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED":
    "보류 중인 가져오기 ID가 필요합니다.",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "한 번에 무시하려는 보류 중인 가져오기가 너무 많습니다.",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND":
    "보류 중인 가져오기를 찾을 수 없습니다.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "보류 중인 가져오기 경로가 파일이 아닌 폴더이므로 에피소드에 연결할 수 없습니다. 오래된 타이틀 연결을 지웠으니 보류 중인 가져오기를 다시 불러와 폴더를 타이틀에 다시 연결하세요.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID":
    "보류 중인 가져오기 경로가 없거나 올바르지 않습니다.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE":
    "보류 중인 가져오기 경로가 파일이 아닙니다.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "보류 중인 가져오기 경로가 파일이나 디렉터리가 아닙니다.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "보류 중인 가져오기 경로에 상위 폴더가 없습니다.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "보류 중인 가져오기 경로를 사용할 수 없습니다.",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "보류 중인 가져오기에는 명시적인 에피소드 연결이 필요합니다.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "기록된 미디어 경로에 폴더가 없습니다.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "기록된 미디어 경로가 타이틀이 소유한 폴더 밖에 있습니다.",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "기록된 자막 경로가 타이틀이 소유한 폴더 밖에 있습니다.",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "휴지통 경로가 안전하지 않아 이 파일을 휴지통으로 옮기지 않습니다.",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "휴지통 항목 ID가 올바른 불투명 ID가 아닙니다.",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "이 파일은 일반 파일이 아니므로 삭제하거나 복원하지 않습니다.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "이 미디어 유형에서는 이름 변경이 꺼져 있습니다.",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING":
    "이 타이틀의 이름 변경이 이미 실행 중입니다.",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP":
    "선택한 타이틀 폴더가 서로 겹칩니다.",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "제안된 이름 변경 경로가 라이브러리 루트 밖에 있습니다.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "이름 변경 미리 보기 이후 파일이 변경되었습니다. 미리 보기를 다시 실행하세요.",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "요청한 유형이 타이틀 유형과 일치하지 않습니다.",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND": "라이브러리를 찾을 수 없습니다.",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "이 미디어 유형에 구성된 라이브러리 루트가 없습니다.",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "이 라이브러리 루트는 이미 다른 라이브러리에서 사용 중입니다.",
  "error.reason.LIBRARY_ROOT_CANNOT_USED":
    "이 라이브러리 루트는 사용할 수 없습니다.",
  "error.reason.LIBRARY_ROOT_DUPLICATED":
    "라이브러리 안의 루트는 고유해야 합니다.",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "같은 루트가 두 번 나열되어 있습니다. 루트마다 항목을 하나만 두세요.",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "제거하도록 확인한 루트가 저장 내용과 더 이상 일치하지 않습니다. 라이브러리를 다시 불러온 뒤 다시 시도하세요.",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "이대로 저장하면 확인하지 않은 루트가 제거됩니다. 라이브러리를 다시 불러와 루트를 검토한 뒤 저장하세요.",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "그 폴더는 이미 이 라이브러리의 루트입니다. 다시 추가하지 말고 기존 루트를 유지하세요.",
  "error.reason.LIBRARY_ROOT_REQUIRED":
    "라이브러리에는 루트 폴더가 하나 이상 필요합니다.",
  "error.reason.LIBRARY_HOLDS_UNREADABLE_TITLES":
    "이 라이브러리 또는 루트에 이 버전의 Scryer가 읽을 수 없는 미디어 유형의 타이틀이 있어 제거할 수 없습니다.",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "제거하려는 루트 아래의 타이틀이 이동 또는 삭제 중입니다. 끝난 후 다시 시도하세요.",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING":
    "라이브러리 스캔이 이미 실행 중입니다.",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "라이브러리 스캔 세션을 취소할 수 없습니다.",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "이 폴더는 스캔할 수 있는 올바른 타이틀 경계가 아닙니다.",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND":
    "라이브러리 스캔 세션을 찾을 수 없습니다.",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED":
    "이 유형에서는 라이브러리 스캔을 지원하지 않습니다.",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "범위 지정 정책 삭제로는 디렉터리를 제거할 수 없습니다.",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "선택한 폴더가 정리용 폴더이거나 여러 타이틀이 섞인 구조입니다. 미디어가 들어 있는 타이틀 폴더를 선택하세요.",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "이 파일은 심볼릭 링크이므로 삭제하거나 복원하지 않습니다.",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "이름 템플릿에 짝이 맞지 않는 중괄호가 있습니다.",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "이름 템플릿에는 식별 토큰이 있어야 합니다.",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "템플릿 선택 그룹이 올바르지 않습니다.",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED": "이름 변경 템플릿이 필요합니다.",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "이름 템플릿에 지원되지 않는 토큰이 있습니다.",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "이 라이브러리에 이미 있는 타이틀입니다.",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY":
    "타이틀 디렉터리가 디렉터리가 아닙니다.",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "타이틀 폴더가 다른 타이틀과 겹쳐 미디어 삭제를 거부합니다.",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED":
    "타이틀 식별 정보가 필요합니다.",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "이름 변경 요청에 타이틀 ID가 중복되었습니다.",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "타이틀 라이브러리 스캔은 에피소드형 타이틀에서만 지원됩니다.",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER":
    "타이틀에 소유한 폴더가 없습니다.",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA":
    "타이틀에 기록된 미디어가 없습니다.",
  "error.reason.LIBRARY_TITLE_REQUIRED":
    "이름을 바꿀 타이틀이 하나 이상 필요합니다.",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "에피소드 폴더 토큰이 닫히지 않았습니다.",
  "error.reason.LIST_ACCOUNT_DISABLED": "계정이 비활성화되어 있습니다.",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND":
    "목록 계정 연결을 찾을 수 없습니다.",
  "error.reason.LIST_ACCOUNT_NOT_FOUND": "목록 계정을 찾을 수 없습니다.",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "추가 및 검색에는 타이틀 관리 권한이 필요합니다.",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK":
    "계정 연결을 시작할 수 없습니다.",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "목록에서 빠진 항목의 처리 방식을 바꾸려면 타이틀 관리 권한이 필요합니다.",
  "error.reason.LIST_EXCLUSION_NOT_FOUND": "목록 제외 항목을 찾을 수 없습니다.",
  "error.reason.LIST_OWNER_DISABLED": "목록 소유자가 비활성화되어 있습니다.",
  "error.reason.LIST_OWNER_NOT_FOUND": "목록 소유자를 찾을 수 없습니다.",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "이 구성원은 개인 목록을 사용할 수 없습니다.",
  "error.reason.LIST_PROVIDER_NOT_FOUND": "목록 제공자를 찾을 수 없습니다.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "요청을 처리하는 동안 이 목록의 계정이 변경되었습니다. 페이지를 새로 고친 후 다시 시도하세요.",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND": "목록 구독을 찾을 수 없습니다.",
  "error.reason.LIST_TITLE_NOT_FOUND": "타이틀을 찾을 수 없습니다.",
  "error.reason.LIST_USER_NOT_FOUND": "사용자를 찾을 수 없습니다.",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "카탈로그는 타이틀의 기록된 폴더 밖에 있는 파일을 매핑할 수 없습니다. 먼저 폴더 매핑을 수정하세요.",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "이 타이틀의 카탈로그 경로가 모호합니다. 이동하기 전에 폴더 매핑을 수정하세요.",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "확인된 계획에 이 타이틀에 대한 지시가 없습니다.",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "파일을 비교할 수 없습니다. 파일을 읽을 수 있는지 확인하고 다시 시도하세요. 소스는 보존되었습니다.",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "비교 중에 대상이 변경되었습니다. 소스는 보존되었습니다. 파일 변경이 멈춘 후 다시 시도하세요.",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "대상 사본의 내용이 이 이동에서 소스와 동일하다고 확인한 내용과 더 이상 같지 않습니다. 소스는 보존되었습니다. 다시 시도해 파일을 다시 비교하세요.",
  "error.reason.LOCATION_DESTINATION_HOLDS_UNREADABLE_TITLES":
    "대상 위치에 이 버전의 Scryer가 읽을 수 없는 미디어 유형의 타이틀이 있어 타이틀을 그곳으로 이동할 수 없습니다.",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "대상에 이 파일을 넣을 여유 공간이 부족합니다. 소스는 보존되었습니다. 대상의 공간을 확보한 뒤 다시 시도하세요.",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "대상 준비 경로에 이 이동이 쓰지 않은 파일이 있습니다. 두 파일 모두 보존되었습니다. 그 파일을 옮기거나 제거한 뒤 다시 시도하세요.",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer에 대상 위치에 이 파일을 쓸 권한이 없습니다. 소스는 보존되었습니다. 폴더 권한을 확인한 뒤 다시 시도하세요.",
  "error.reason.LOCATION_DESTINATION_REQUIRED":
    "대상 라이브러리 또는 루트를 선택하세요.",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND":
    "대상 타이틀을 찾을 수 없습니다.",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "기존 경로가 일반 파일이 아닙니다. 충돌하는 경로를 해결한 뒤 다시 시도하세요. 소스는 보존되었습니다.",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "소스 정리 전에 파일이 변경되었습니다. 소스는 보존되었습니다. 다시 시도해 다시 비교하세요.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "비교하는 동안 파일이 변경되었습니다. 소스는 보존되었습니다. 파일 변경이 멈춘 후 다시 시도하세요.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING":
    "해시를 계산하는 동안 파일이 변경되었습니다.",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "이 폴더는 이미 다른 타이틀이 소유하고 있습니다. 교환 또는 인수를 선택하세요.",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "이 폴더는 이 라이브러리의 루트 안에 있지 않습니다.",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "이 폴더는 다른 타이틀이 소유하고 있지 않으므로 이 해결 방법은 적용되지 않습니다.",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "이 폴더는 타이틀 폴더가 아닌 라이브러리 루트입니다.",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED": "폴더 경로가 필요합니다.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "전체 해시 보충이 이미 실행 중입니다.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED":
    "전체 해시 보충이 취소되었습니다.",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND": "라이브러리를 찾을 수 없습니다.",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND":
    "라이브러리 루트를 찾을 수 없습니다.",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED":
    "이 타이틀들은 병합할 수 없습니다.",
  "error.reason.LOCATION_MERGE_UNAVAILABLE":
    "병합에 올바른 식별 매핑이 없습니다.",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "둘 이상의 카탈로그 기록이 같은 경로를 가리키게 됩니다. 수동 이동을 확인하기 전에 카탈로그 충돌을 해결하세요.",
  "error.reason.LOCATION_OPERATION_NOT_FOUND": "위치 작업을 찾을 수 없습니다.",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "위치 작업의 소스 라이브러리를 사용할 수 없습니다.",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "이 위치 작업은 아직 실행 중입니다. 먼저 취소하거나 멈출 때까지 기다리세요.",
  "error.reason.LOCATION_OWNERSHIP_BUSY":
    "현재 위치 작업이 이 항목들을 점유하고 있습니다.",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "폴더에 . 또는 .. 구성 요소를 포함할 수 없습니다.",
  "error.reason.LOCATION_PATH_NOT_FOUND": "경로를 찾을 수 없습니다.",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "선택한 폴더가 라이브러리 루트 밖으로 해석됩니다.",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "타이틀에 기록된 폴더는 교환할 폴더가 아니라 라이브러리 루트입니다. 대신 폴더를 인수하세요.",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING":
    "복구가 이미 실행 중입니다.",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "복구가 이미 확정되었습니다. 영수증이 없으면 다른 복사를 승인할 수 없습니다.",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "콘텐츠 탐색 한도에 도달했습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "복구 대상의 상위 폴더가 하나도 존재하지 않습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "복구 대상이 올바른 타이틀 폴더가 아닙니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "콘텐츠 탐색 중에 대상이 변경되었습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "대상을 확보할 수 없습니다. 원본과 준비된 파일은 보존되었습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "대상 내용이 일치하지 않습니다. 두 파일 모두 보존되었습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "여러 대상 파일이 없어진 소스의 해시와 일치합니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "없어진 원본의 전체 내용 해시와 일치하는 대상 파일이 없습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "없어진 소스와 이름과 크기가 같은 대상 파일이 둘 이상입니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "없어진 소스와 이름과 크기가 같은 대상 파일이 없습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "생성된 대상의 목록 한도를 초과했습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "복구 계획에 대상이 없습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "대상이 타이틀 라이브러리 밖에 있습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "다른 타이틀이 겹치는 대상 폴더를 소유하고 있습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "복구 대상의 상위 항목이 디렉터리가 아닙니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "대상에 상위 항목이 없습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "복구 파일 대상이 서로 충돌하거나 타이틀 폴더를 벗어납니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "대상이 이미 다른 미디어 기록과 연결되어 있습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "확인된 대상 루트가 없습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN":
    "확인된 대상이 없습니다.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "생성된 대상에 관련 없는 콘텐츠가 있습니다. 소유는 아직 확정되지 않았습니다.",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "복구는 점 구간이 있는 경로를 따라가지 않습니다.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "파일 시스템 식별 정보를 사용할 수 없습니다.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "파일 시스템 식별 정보가 지원되지 않습니다.",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "복구 파일이 저장된 계획에 없습니다.",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "다른 타이틀이 소스 또는 대상 파일을 추적하고 있습니다.",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "폴더 탐색 한도에 도달했습니다. 자동 복구를 하지 않습니다.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "여러 폴더가 이 타이틀로 식별됩니다.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "정확한 폴더 식별 정보가 변경되었습니다. 소유는 아직 확정되지 않았습니다.",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "소유를 입증하는 미디어나 정확한 ID 폴더가 없습니다.",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "추적 중인 폴더 식별 정보가 타이틀과 모순됩니다.",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED": "전체 해시가 없습니다.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "생성된 대상이 이 복구에 기록된 폴더가 아닙니다.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "생성된 대상이 디렉터리가 아닙니다.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "생성된 대상이 소유 증거 없이 이미 존재합니다.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "폴더 식별 증거가 서로 충돌합니다.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "식별 사이드카 파일이 지원되지 않거나 너무 큽니다.",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "복구에는 하드 링크가 아닌 독립된 대상 사본이 필요합니다.",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "손상된 상위 폴더 바로 아래에 흩어진 미디어가 아닙니다.",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "미디어에 상위 폴더가 없습니다.",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "복구에는 운영 체제의 절대 파일 시스템 경로가 필요합니다.",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "타이틀 소유가 변경되었습니다. 원본은 보존되었습니다.",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE":
    "복구 경로를 사용할 수 없습니다.",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND":
    "복구 계획을 찾을 수 없습니다.",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED":
    "지원되지 않는 복구 계획입니다.",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "복구 대상이 구성된 휴지통 저장소와 겹칩니다.",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED":
    "복구에는 일반 파일이 필요합니다.",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "복구는 재분석 지점을 따라가지 않습니다.",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "라이브러리 루트가 변경되었습니다. 복구에 새 계획이 필요합니다.",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "타이틀 라이브러리에 구성된 루트가 없습니다.",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "타이틀 소유가 루트 손상 사례가 아닙니다.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "이 복구의 라이브러리 루트가 더 이상 설정되어 있지 않습니다.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "선택한 루트를 찾을 수 없습니다.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "선택한 루트가 손상된 상위 폴더 아래에 있지 않습니다.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "원본과 대상이 모두 없습니다.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED":
    "확인하는 동안 소스가 변경되었습니다.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "없어진 소스에 전체 내용 증명이 없습니다.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "소스 파일 이름을 사용할 수 없습니다.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "없어진 소스에 증명된 전체 해시가 없습니다.",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "추적 중인 소스가 확인된 폴더에도 없고 손상된 상위 폴더 바로 아래에도 없습니다.",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "소스의 상위 항목을 사용할 수 없습니다.",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN":
    "복구는 심볼릭 링크를 따라가지 않습니다.",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "복구 중에 타이틀이 변경되었습니다. 원래 매핑은 보존되었습니다.",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND":
    "타이틀을 찾을 수 없습니다.",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "추적 중인 미디어가 변경되었습니다. 원본은 보존되었습니다.",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "관련 미디어 파일을 전송할 수 없습니다. 함께 딸린 파일은 보존되었습니다.",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "관련 미디어 전송이 중단되었습니다. 소스는 보존되었습니다.",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "루트 이동은 라이브러리 하나에만 적용됩니다. 여러 라이브러리에 걸친 선택에는 대상 라이브러리를 선택하세요.",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED":
    "이 루트의 새 경로를 선택하세요.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "이 루트 폴더는 라이브러리에 설정된 루트가 아닙니다.",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "선택한 폴더가 다른 타이틀의 폴더와 겹칩니다. 소유는 변경하지 않았습니다.",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE":
    "이 선택에는 이동할 항목이 없습니다.",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "정리 과정에서 소스를 사본과 구별하려고 따로 옮겨 두었는데 원래 이름으로 되돌릴 수 없었습니다. 옮겨 둔 위치에 유지되며 아무것도 제거하지 않았습니다.",
  "error.setAsideSourceKeptNamed":
    "정리 과정에서 소스를 사본과 구별하려고 따로 옮겨 두었는데 원래 이름으로 되돌릴 수 없었습니다. {{leftBehindPath}}에 유지되며 아무것도 제거하지 않았습니다.",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "정리 전에 소스가 변경되어 보존했습니다.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "파일을 배치하는 동안 소스가 변경되었습니다.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "전송 중에 소스가 변경되었습니다. 소스는 보존되었습니다. 파일 변경이 멈춘 후 다시 시도하세요.",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "정리 전에 소스 또는 대상이 변경되었습니다.",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "소스와 대상이 같은 경로입니다.",
  "error.reason.LOCATION_STALE_PLAN":
    "계획이 변경되었습니다. 다시 미리 보세요.",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "이 타이틀에는 교환할 폴더가 없습니다. 대신 폴더를 인수하세요.",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "이동할 타이틀을 하나 이상 선택하세요.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "전송된 파일의 카탈로그 항목을 업데이트하려면 먼저 파일을 다시 검증해야 합니다.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "전송된 파일의 검증이 끝나지 않았습니다. 카탈로그 항목은 변경하지 않았습니다.",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "대상에 만든 링크가 소스와 같은 파일임을 확인할 수 없었고 제거할 수도 없어 그대로 남아 있습니다. 소스는 보존되었습니다. 다시 시도하기 전에 해당 경로를 확인하세요.",
  "error.reason.LOCATION_VERIFICATION_FAILED":
    "전송된 파일의 검증에 실패했습니다.",
  "error.reason.LOCATION_VERIFICATION_MISMATCH":
    "대상이 검증을 통과하지 못했습니다.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "이 규칙은 이미 라이브러리에 작업을 실행했으며, 삭제하면 수행한 작업 기록이 지워집니다. 대신 비활성으로 설정하세요. 규칙은 즉시 멈추고 기록은 유지됩니다.",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "수명 주기 파일 적용 범위가 모호합니다.",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "후보 수가 변경되었습니다. 활성화하기 전에 현재 수를 검토하세요.",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "하위 항목 삭제에는 에피소드나 시즌이 필요합니다.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "이 규칙은 지금 타이틀에 대해 작업을 실행 중입니다. 비활성화로 설정한 뒤 해당 작업이 끝나면 삭제하세요.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles의 Unmonitor 선행 단계가 호환되지 않습니다.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles에는 앞선 Unmonitor 단계가 필요합니다.",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND":
    "수명 주기 제외 항목을 찾을 수 없습니다.",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "필수 필드가 비어 있습니다.",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "수명 주기 파일 소유가 변경되었습니다.",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "수명 주기 파일 대상이 변경되었습니다. 다시 평가해야 합니다.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID":
    "유예 기간은 0일 이상이어야 합니다.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "유예 기간은 최대 3650일(10년)입니다.",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES":
    "영화 타이틀에는 에피소드 목록이 없습니다.",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "이 규칙은 특정 사람에 관한 정보를 읽으므로 저장하려면 권한 관리 권한이 필요합니다. 관리자에게 저장을 요청하거나 그 정보 없이 규칙을 다시 작성하세요.",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "미리보기는 최대 50개의 타이틀만 받습니다.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "미리보기에는 1~50개의 대상이 필요합니다.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "미리보기 대상이 없거나, 규칙 라이브러리 밖에 있거나, 선택한 타이틀과 범위에 속하지 않습니다.",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "확인하는 동안 규칙이 변경되었습니다. 삭제를 활성화하기 전에 다시 검토하세요.",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "삭제를 활성화하기 전에 규칙 구성을 다시 검토해야 합니다. 확인 창을 다시 여세요.",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED": "규칙 평가에 실패했습니다.",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED":
    "수명 주기 규칙을 컴파일하지 못했습니다.",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND":
    "수명 주기 규칙 세트를 찾을 수 없습니다.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "이 규칙은 Scryer에 기본 포함된 규칙이라 편집할 수 없습니다. 보기와 상태 변경만 가능합니다.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "이 규칙은 Scryer에 기본 포함된 규칙이라 삭제할 수 없습니다. 대신 비활성으로 설정하세요.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "이 규칙은 Scryer에 기본 포함된 규칙이라 이름을 바꿀 수 없습니다.",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID":
    "수명 주기 규칙 소스가 올바르지 않습니다.",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "이 규칙의 작업은 아무것도 바꾸지 않으므로 테스트 실행으로만 실행할 수 있습니다.",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED": "규칙 검증에 실패했습니다.",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "수명 주기 시퀀스 단계 매개변수가 올바르지 않습니다.",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED":
    "수명 주기 대상 ID가 필요합니다.",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID":
    "수명 주기 대상 종류가 올바르지 않습니다.",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "수명 주기 대상을 찾을 수 없거나 더 이상 이 타이틀에 속하지 않습니다.",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "수명 주기 모니터링 해제 후보의 식별 정보가 타이틀과 일치하지 않습니다.",
  "error.reason.MEDIA_ANALYSIS_INVALID":
    "미디어 분석 결과가 올바르지 않습니다.",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "아트워크 작업자 수는 2 또는 4여야 합니다.",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "캐시된 JPEG 인코더가 올바르지 않은 AVIF를 반환했습니다.",
  "error.reason.MEDIA_CACHED_WEBP_INVALID":
    "캐시된 JPEG 인코더가 올바르지 않은 WebP를 반환했습니다.",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG":
    "캐시된 이미지가 JPEG가 아닙니다.",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED":
    "캐시된 JPEG를 디코딩하지 못했습니다.",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "캐시된 JPEG 크기 또는 대상 너비가 올바르지 않습니다.",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED":
    "지원되지 않는 캐시된 JPEG 종류입니다.",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE":
    "캐시된 JPEG가 원본 크기 제한을 초과합니다.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE":
    "점유 연장은 미래 시점이어야 합니다.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "점유 연장은 유효한 유한 임대 기간을 늘려야 합니다.",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND": "컬렉션을 찾을 수 없습니다.",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY":
    "컬렉션 필드를 하나 이상 입력해야 합니다.",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND":
    "대상 라이브러리를 찾을 수 없습니다.",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "에피소드를 사용할 수 있게 하려면 먼저 디스크 분석을 검토해야 합니다.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "디스크 에피소드 매핑에는 ISO 이미지가 필요합니다.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE":
    "디스크 에피소드 매핑이 중복되었습니다.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "디스크 에피소드 매핑이 올바르지 않거나 불완전합니다.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "디스크 에피소드 매핑 한도를 초과했습니다.",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "디스크 에피소드가 다른 타이틀에 속하거나 더 이상 존재하지 않습니다.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_DISC":
    "디스크 타이틀은 ISO 이미지나 Blu-ray 폴더에서만 선택할 수 있습니다.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "디스크 선택에는 ISO 이미지가 필요합니다.",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "디스크 타이틀의 재생 시간이 매핑된 에피소드에 비해 타당하지 않습니다.",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "각 에피소드와 개별 재생 타이틀은 하나의 매핑에만 나타날 수 있습니다.",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "에피소드 매핑에는 시리즈 타이틀이 필요합니다.",
  "error.reason.MEDIA_EPISODE_NOT_FOUND": "에피소드를 찾을 수 없습니다.",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY":
    "에피소드 필드를 하나 이상 입력해야 합니다.",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS":
    "외부 ID가 이미 여러 타이틀에 매핑되어 있습니다.",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND":
    "유형 라이브러리를 찾을 수 없습니다.",
  "error.reason.MEDIA_FILE_NOT_FOUND": "미디어 파일을 찾을 수 없습니다.",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED":
    "미디어 파일 소유가 변경되었습니다.",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED": "이미지를 디코딩하지 못했습니다.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY":
    "이미지 크기는 0이 아니어야 합니다.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "이 이미지는 아트워크에 허용되는 픽셀 수를 초과합니다.",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED":
    "이미지 형식을 감지하지 못했습니다.",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED":
    "지원되지 않는 이미지 형식입니다.",
  "error.reason.MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED":
    "이 프로그레시브 JPEG는 Scryer가 디코딩할 수 없는 색상 서브샘플링 방식을 사용합니다.",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "이미지에서 인식된 디스크 타이틀이 없습니다.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "이미지 프록시 응답 데이터가 이미지 콘텐츠 유형과 일치하지 않습니다.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "지원되지 않는 이미지 프록시 콘텐츠 유형입니다.",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE":
    "이미지 프록시 응답이 너무 큽니다.",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED":
    "승인되지 않은 이미지 프록시 소스입니다.",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "이미지 소스가 공개 HTTP URL 검증에 실패했습니다.",
  "error.reason.MEDIA_IMAGE_TRUNCATED":
    "이미지 파일이 불완전합니다. 데이터가 마지막 픽셀 전에 끝납니다.",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND": "라이브러리를 찾을 수 없습니다.",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY":
    "라이브러리 경로는 디렉터리여야 합니다.",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE": "라이브러리 경로 오류입니다.",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "이 라이브러리 루트는 이미 구성되어 있습니다.",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND":
    "라이브러리 루트를 찾을 수 없습니다.",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "그 폴더는 이미 이 라이브러리의 루트입니다. 다시 추가하지 말고 기존 루트를 유지하세요.",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY":
    "라이브러리 루트 경로는 비워 둘 수 없습니다.",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "타이틀이 참조하는 동안에는 라이브러리 루트를 제거할 수 없습니다.",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE":
    "수명 주기 점유가 더 이상 유효하지 않습니다.",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND": "목록 계정을 찾을 수 없습니다.",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND":
    "목록 제외 항목을 찾을 수 없습니다.",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING":
    "목록 영화 선택이 없습니다.",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND":
    "목록 구독을 찾을 수 없습니다.",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND":
    "위치 작업을 찾을 수 없습니다.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "매핑된 디스크 타이틀의 분석이 불완전하거나 지원되지 않습니다.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "매핑된 디스크 타이틀의 재생 시간이 확정되지 않았습니다.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "매핑된 디스크 타이틀이 더 이상 없습니다. 매핑을 검토하세요.",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "매핑된 에피소드가 이 타이틀에 속하지 않습니다.",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "완전한 디스크 타이틀마다 에피소드 하나를 매핑하세요. 합쳐진 에피소드에는 별도로 제작된 재생 타이틀이 필요합니다.",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "검색 언어는 최대 16개까지 허용됩니다.",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED":
    "선택한 영화에 지원되는 식별 정보가 없습니다.",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "이 대상에는 네이티브 진단 기능이 컴파일되어 있지 않습니다.",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "숫자 디스크 타이틀 식별 정보가 올바르지 않습니다.",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED":
    "타이틀의 보류 중인 가져오기를 해결할 수 없습니다.",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "재생 매핑 연결 ID가 저장 대상과 일치하지 않습니다.",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "카탈로그 확정 전에 복구가 취소되었습니다. 원래 매핑은 보존되었습니다.",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "복구 카탈로그 증거 한도를 초과했습니다. 변경된 내용이 없습니다.",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED":
    "복구 식별 정보가 변경되었습니다.",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED":
    "복구 중에 미디어가 변경되었습니다.",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE":
    "현재 상태에서는 복구를 다시 계획할 수 없습니다.",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID":
    "복구 작업이 올바르지 않습니다.",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND":
    "복구 작업을 찾을 수 없습니다.",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED":
    "복구 계획이 변경되었거나 아직 해결되지 않았습니다.",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING": "복구 루트가 없습니다.",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "복구 준비 증거 한도를 초과했습니다.",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND":
    "복구 타이틀을 찾을 수 없습니다.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "복구에는 일치하는 전체 검증 영수증이 필요합니다.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "복구 파일에 영구 검증 영수증이 없습니다.",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "검사 전에 등록된 미디어 경로가 변경되었습니다.",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "이동 작업에는 이름 변경 대상 경로가 필요합니다.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "요청한 디스크 타이틀을 확정할 수 없습니다. 검사 상태를 검토하세요.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "요청한 디스크 타이틀이 존재하지 않습니다.",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "고급 모니터링은 시리즈 및 애니메이션 타이틀에만 적용됩니다.",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "승인 중에 요청 타이틀이 변경되었습니다. 다시 시도하세요.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "승인된 품질 프로필 이름이 필요합니다.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "승인된 품질 프로필이 필요합니다.",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "점유 연장은 유한 임대 기간을 미래로 늘려야 합니다.",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "이 미디어 요청의 소유자가 아닙니다.",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "외부 ID가 여러 타이틀에 매핑됩니다.",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED": "미디어 요청 ID가 필요합니다.",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "라이브러리 유형이 요청한 미디어 유형과 일치하지 않습니다.",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND":
    "라이브러리를 찾을 수 없습니다.",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "수명 주기 점유를 찾을 수 없습니다.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "목록 영화 승인은 선택한 영화를 유지해야 합니다.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "목록 영화 요청은 선택한 영화를 유지해야 합니다.",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "미디어 요청에는 검색 가능한 SMG 식별자가 있어야 합니다.",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "고급 모니터링에는 시즌이나 시리즈 영화가 하나 이상 필요합니다.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG가 이 영화의 메타데이터를 반환하지 않았습니다.",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "닫힌 미디어 요청만 다시 열 수 있습니다.",
  "error.reason.MEDIA_REQUEST_NOT_FOUND": "요청을 찾을 수 없습니다.",
  "error.reason.MEDIA_REQUEST_NOT_PENDING":
    "요청이 더 이상 대기 중이 아닙니다.",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING":
    "미디어 요청이 더 이상 대기 중이 아닙니다.",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "닫힌 미디어 요청만 다시 열 수 있습니다.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "품질 프로필 ID가 필요합니다.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "선택한 품질 프로필을 알 수 없습니다.",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED":
    "해제 사유가 필요합니다.",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "요청한 품질 프로필은 이 라이브러리에서 허용되지 않습니다.",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "요청 모니터링 유형이 지원되지 않습니다.",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED":
    "요청 타이틀이 필요합니다.",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND":
    "미디어 요청을 찾을 수 없습니다.",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING":
    "미디어 요청이 더 이상 대기 중이 아닙니다.",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "대상 라이브러리에 이미 있는 타이틀입니다.",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "타이틀을 수정하는 중입니다. 승인을 다시 시도하세요.",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "승인 중에 타이틀이 변경되었습니다. 다시 시도하세요.",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND": "타이틀을 찾을 수 없습니다.",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID":
    "일괄 크기는 0보다 커야 합니다.",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "알 수 없는 검색 언어가 있습니다. 검색 언어 선택기에 있는 언어를 선택하세요.",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED": "선택한 루트가 변경되었습니다.",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND":
    "시리즈 영화 연결을 찾을 수 없습니다.",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "계정은 Jellyfin 또는 Emby 서버에서만 선택할 수 있습니다. Plex 계정은 Plex로 로그인해 연결합니다.",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "미디어 서버 기본 URL은 HTTP 또는 HTTPS URL이어야 합니다.",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "미디어 서버 기본 URL에는 쿼리나 프래그먼트를 포함할 수 없습니다.",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED":
    "미디어 서버 기본 URL이 필요합니다.",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Emby 관리자 사용자 이름과 비밀번호가 모두 필요합니다.",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Jellyfin 관리자 사용자 이름과 비밀번호가 모두 필요합니다.",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "연결된 계정이 있는 연결의 제공자는 변경할 수 없습니다.",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "Emby 서버 URL을 변경하려면 저장된 API 키가 필요합니다.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "Emby API 키와 로컬 관리자 자격 증명 중 하나만 선택하세요.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "Jellyfin API 키와 Jellyfin 관리자 로그인 자격 증명 중 하나만 선택하세요.",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "미디어 서버 연결 ID가 필요합니다.",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "서버 연결을 찾을 수 없습니다.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "연결된 계정이 이 미디어 서버 연결을 참조하고 있습니다. 대신 비활성화하세요.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "알림 채널이 이 미디어 서버 연결을 참조하고 있습니다. 대신 비활성화하세요.",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "로그인, 계정 연결 또는 자동 추가를 활성화하기 전에 Plex 서버를 찾아 선택하세요.",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED":
    "Emby API 키가 필요합니다.",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND":
    "Emby 아바타를 찾을 수 없습니다.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby 연결에 확인된 서버 식별 정보가 없습니다.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "Emby 연결에는 확인된 통합 API 키가 필요합니다.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Emby 연결 테스트에는 저장된 통합 API 키가 필요합니다.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "Emby Connect 설정에서는 붙여 넣은 API 키나 로컬 관리자 자격 증명을 받지 않습니다.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "Emby Connect 로그인에는 확인된 서버 식별 정보가 필요합니다.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "Emby Connect 비밀번호가 필요합니다.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "이 연결에서는 Emby Connect 로그인이 비활성화되어 있습니다.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "Emby Connect 테스트에는 Emby 연결이 필요합니다.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "Emby Connect 사용자 이름 또는 이메일이 필요합니다.",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "Emby 서버 식별 정보가 저장된 연결과 일치하지 않습니다.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "Emby 사용자 목록을 보려면 Emby 연결이 필요합니다.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Emby 사용자 목록을 보려면 저장된 통합 API 키가 필요합니다.",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "활성화된 Emby 연결은 확인된 API 키를 유지해야 합니다.",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND": "에피소드를 찾을 수 없습니다.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "미디어 서버 외부 URL에는 자격 증명을 포함할 수 없습니다.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "미디어 서버 외부 URL은 HTTP 또는 HTTPS URL이어야 합니다.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "미디어 서버 외부 URL에는 쿼리나 프래그먼트를 포함할 수 없습니다.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "Jellyfin 사용자 목록을 보려면 Jellyfin 연결이 필요합니다.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "Jellyfin 사용자 목록을 보려면 저장된 API 키가 필요합니다. Jellyfin 사용자를 불러오려면 API 키를 저장하세요.",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "로컬 Emby 설정에서는 Emby Connect 자격 증명을 받지 않습니다.",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "미디어 서버 경로 매핑의 소스 경로는 고유해야 합니다.",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "Plex 계정이 선택한 서버에 접근할 수 없습니다.",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex가 해당 계정에서 접근할 수 있는 서버를 반환하지 않았습니다.",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "선택한 Emby Connect 서버 식별 정보가 접근 가능한 서버와 일치하지 않습니다.",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "선택한 Plex 서버가 Plex 검색 결과에 없습니다.",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "Emby Connect 서버를 선택하세요.",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "이 연결을 저장하기 전에 Plex 서버를 선택하세요.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "Plex 서버를 선택하기 전에 Plex로 로그인하세요.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "이 연결을 테스트하려면 Plex로 로그인하세요.",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "검사 중에 미디어 소스가 변경되었습니다.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "검사 중에 미디어 소스 또는 선택이 변경되었습니다. 새로고침하고 다시 시도하세요.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "매핑 중에 미디어 소스 또는 선택이 변경되었습니다. 새로고침하고 다시 시도하세요.",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "타이틀은 라이브러리 간에 이동할 수 없으므로 타이틀 유형을 변경할 수 없습니다.",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "지원되지 않는 타이틀 이미지 콘텐츠 유형입니다.",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "타이틀 이미지 호스트가 승인된 아트워크 제공자가 아닙니다.",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "타이틀 이미지 리디렉션은 허용되지 않습니다.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "타이틀 이미지가 허용된 최대 크기보다 큽니다.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "타이틀 이미지 URL에는 자격 증명을 포함할 수 없습니다.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY":
    "타이틀 이미지 URL은 비워 둘 수 없습니다.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "타이틀 이미지 URL에 호스트가 있어야 합니다.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID":
    "타이틀 이미지 URL이 올바르지 않습니다.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "타이틀 이미지 URL은 http 또는 https를 사용해야 합니다.",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED":
    "선택한 타이틀은 병합할 수 없습니다.",
  "error.reason.MEDIA_TITLE_NAME_EMPTY": "타이틀 이름은 비워 둘 수 없습니다.",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS":
    "타이틀 슬러그가 여러 타이틀에 매핑됩니다.",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED":
    "타이틀의 태그 한도에 도달했습니다.",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND": "타이틀 태그를 찾을 수 없습니다.",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY":
    "타이틀 필드를 하나 이상 입력해야 합니다.",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "전송에는 대상 라이브러리와 대상 루트가 모두 필요합니다.",
  "error.reason.MEDIA_VIDEO_NOT_FOUND":
    "선택한 미디어에서 비디오 스트림을 찾을 수 없습니다.",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "알림 채널은 미디어 서버 연결을 참조할 수 없습니다.",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED":
    "알림 채널이 비활성화되어 있습니다.",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "알림 채널의 미디어 서버 연결 제공자가 채널 유형과 일치하지 않습니다.",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED":
    "채널 이름은 비워 둘 수 없습니다.",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND": "채널을 찾을 수 없습니다.",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID":
    "채널 유형이 올바르지 않습니다.",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "알림 구성은 JSON 객체여야 합니다.",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "이 알림 이벤트 유형은 구독할 수 없습니다.",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN":
    "알 수 없는 알림 이벤트 유형입니다.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "미디어 서버 연결이 비활성화되어 있습니다.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "미디어 서버 연결을 찾을 수 없습니다.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "미디어 서버 알림 제공자는 미디어 서버 연결을 통해 지정해야 합니다.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "미디어 서버 알림 대상은 미디어 서버에서 관리해야 합니다.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "미디어 서버 제공자가 올바르지 않습니다.",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "Plex 미디어 서버 기본 URL이 올바르지 않습니다.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "이 채널 유형을 지원하는 알림 플러그인이 설치되어 있지 않습니다.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "이 알림 제공자는 선택한 이벤트 중 하나를 지원하지 않습니다.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "이 알림 제공자는 테스트 알림을 지원하지 않습니다.",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES":
    "이 알림 제공자에 필수 설정이 없습니다.",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE":
    "이 알림 제공자를 사용할 수 없습니다.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND":
    "구독을 찾을 수 없습니다.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "알림 구독 대상이 필요합니다.",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "이 대상 종류에는 알림 대상 ID가 필요합니다.",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID":
    "알림 대상 종류가 올바르지 않습니다.",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "대상 ID를 지정하면 알림 대상 종류도 필요합니다.",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "인증 없는 인가 코드는 더 이상 허용되지 않습니다.",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "인증 없는 갱신 권한 부여는 더 이상 허용되지 않습니다.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH":
    "인가 코드 바인딩이 일치하지 않습니다.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "인가 코드가 만료되었거나 이미 사용되었습니다.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID":
    "인가 코드가 올바르지 않습니다.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "인가 코드 세션이 더 이상 유효하지 않습니다.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE":
    "인가 코드가 더 이상 유효하지 않습니다.",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth 클라이언트가 비활성화되었거나 사용할 수 없습니다.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "OAuth 클라이언트 표시 이름이 필요합니다.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "OAuth 클라이언트 표시 이름은 120자를 넘을 수 없습니다.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "OAuth 클라이언트를 찾을 수 없습니다.",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "알 수 없는 OAuth 클라이언트입니다.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "code_challenge는 올바른 S256 base64url 값이어야 합니다.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "code_challenge_method는 S256이어야 합니다.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "code_verifier는 RFC 7636 비예약 문자 43~128자여야 합니다.",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "사용자 지정 OAuth 리디렉션 URI는 자격 증명이 없는 절대 HTTPS URL이어야 합니다.",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "OAuth 권한 부여가 취소되었거나 사용할 수 없습니다.",
  "error.reason.OAUTH_INVALID_SCOPE": "요청한 인가 범위는 지원되지 않습니다.",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "일치하는 Jellyfin 연결이 둘 이상입니다. 연결을 선택하세요.",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED": "PKCE 검증에 실패했습니다.",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID":
    "OAuth 리디렉션 URI는 고유해야 합니다.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "redirect_uri에는 프래그먼트를 포함할 수 없습니다.",
  "error.reason.OAUTH_REDIRECT_URI_INVALID":
    "OAuth 리디렉션 URI가 올바르지 않습니다.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "이 redirect_uri는 이 OAuth 클라이언트에 허용되지 않습니다.",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "OAuth 리디렉션 URI가 하나 이상 필요합니다.",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "갱신 토큰의 클라이언트가 일치하지 않습니다.",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID": "갱신 토큰이 올바르지 않습니다.",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED": "갱신 토큰이 재사용되었습니다.",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED": "갱신 토큰이 취소되었습니다.",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "갱신 토큰 세션이 더 이상 유효하지 않습니다.",
  "error.reason.OAUTH_TOKEN_MALFORMED": "OAuth 토큰 형식이 잘못되었습니다.",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS":
    "OAuth 사용자가 더 이상 존재하지 않습니다.",
  "error.reason.PLUGIN_ALREADY_INSTALLED":
    "이 플러그인은 이미 설치되어 있습니다.",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "플러그인이 이미 선택한 릴리스 버전입니다.",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "이 형식을 지원하는 압축 해제 플러그인이 여러 개 활성화되어 있습니다. 설정 → 플러그인에서 하나를 비활성화하세요.",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "압축 파일 플러그인 경로가 허용된 루트 밖에 있습니다.",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "압축 파일 플러그인 경로가 안전한 상대 경로가 아닙니다.",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "플러그인 아티팩트에는 다이제스트가 하나 이상 있어야 합니다.",
  "error.reason.PLUGIN_ARTIFACT_NOT_COMPONENT":
    "플러그인 파일이 WebAssembly 컴포넌트가 아닙니다.",
  "error.reason.PLUGIN_WASI_FILES_UNSUPPORTED":
    "이 플러그인은 해당 플러그인 계약으로는 파일을 사용할 수 없는 WASI 버전용으로 빌드되었습니다.",
  "error.reason.PLUGIN_WASI_VERSION_UNSUPPORTED":
    "이 플러그인은 현재 Scryer 버전에서 지원하지 않는 WASI 버전용으로 빌드되었습니다.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "이 플러그인 아티팩트에는 리디렉션이 허용되지 않습니다.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "플러그인 아티팩트 리디렉션에 Location 헤더가 없습니다.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "플러그인 아티팩트 리디렉션의 Location 헤더가 올바르지 않습니다.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "플러그인 아티팩트 리디렉션의 Location URL이 올바르지 않습니다.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "플러그인 아티팩트 다운로드가 너무 많이 리디렉션되었습니다.",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED":
    "플러그인 아티팩트를 신뢰할 수 없습니다.",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "이 플러그인은 이 Scryer 버전에서 차단되어 테스트할 수 없습니다.",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "이 대상에는 플러그인 brotli 압축 해제 기능이 컴파일되어 있지 않습니다.",
  "error.reason.PLUGIN_BUILT_INTO_HOST":
    "이 플러그인은 Scryer에 내장되어 있으며 Scryer와 함께 업데이트됩니다.",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "기본 포함 플러그인입니다. 로컬 빌드를 업로드하기 전에 다운로드한 대체 버전을 제거하세요.",
  "error.reason.PLUGIN_PROVIDER_NAME_TAKEN":
    "다른 플러그인이나 내장 클라이언트가 이 플러그인의 제공자 이름을 이미 사용하고 있습니다. 이 플러그인을 사용하려면 먼저 다른 플러그인을 제거하세요.",
  "error.reason.PLUGIN_UPLOAD_REPLACES_OTHER_SOURCE":
    "이 ID의 플러그인이 카탈로그나 저장소에서 설치되어 있습니다. 업로드한 파일이 이를 대체하고 저장된 설정을 이어받습니다.",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "기본 포함 정의가 없어 이 내장 플러그인을 되돌릴 수 없습니다.",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "내장 플러그인은 제거할 수 없습니다. 대신 비활성화하세요.",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "플러그인 카탈로그 리디렉션에 아티팩트가 없습니다.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "플러그인 카탈로그 리디렉션의 catalog_version은 0보다 커야 합니다.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "플러그인 카탈로그 리디렉션에서 사용 가능한 카탈로그를 얻지 못했습니다.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "플러그인 카탈로그 리디렉션 JSON이 올바르지 않습니다.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "플러그인 카탈로그 리디렉션에는 아티팩트가 하나 이상 있어야 합니다.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "플러그인 카탈로그 리디렉션이 지원되지 않는 스키마를 사용합니다.",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "플러그인 카탈로그가 지원되지 않는 스키마를 사용합니다.",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID":
    "플러그인 카탈로그 v3 JSON이 올바르지 않습니다.",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID":
    "카탈로그 버전이 올바르지 않습니다.",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "플러그인 카탈로그 버전은 0보다 커야 합니다.",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "런타임을 준비하는 동안 플러그인이 변경되었습니다.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "다운로드 클라이언트 설정이 올바르지 않습니다.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "커뮤니티 카탈로그 소스의 승인 등급은 verified_community여야 합니다.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "커뮤니티 카탈로그 소스는 정확히 하나의 플러그인만 게시해야 합니다.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "커뮤니티 카탈로그 소스가 승인된 플러그인이 아닌 다른 플러그인을 게시했습니다.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "커뮤니티 카탈로그 소스의 서명자 저장소가 승인된 저장소와 일치하지 않습니다.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "커뮤니티 카탈로그 소스의 소스 저장소가 승인된 저장소와 일치하지 않습니다.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "커뮤니티 카탈로그 소스의 지원 등급이 승인된 등급과 일치하지 않습니다.",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "커뮤니티 카탈로그 소스는 규칙 팩을 게시할 수 없습니다.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "플러그인 카탈로그에 같은 커뮤니티 소스 ID가 여러 번 나열되어 있습니다.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "커뮤니티 카탈로그 소스는 중첩된 커뮤니티 소스를 게시할 수 없습니다.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "커뮤니티 소스의 지원 등급은 verified_community여야 합니다.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "컴포넌트 디스크립터가 저장된 메타데이터와 다릅니다.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "초기화된 컴포넌트 디스크립터가 내장된 메타데이터와 다릅니다.",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "컴포넌트 교체로 플러그인 식별 정보가 변경되었습니다.",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "설치된 컴포넌트 때문에 플러그인 업그레이드가 차단되었습니다.",
  "error.reason.PLUGIN_HELD_PAYLOAD_NOT_IMPORTED":
    "플러그인이 Scryer가 보관하는 페이로드를 선언했지만, 해당 컴포넌트가 이에 접근하는 인터페이스를 가져오지 않습니다.",
  "error.reason.PLUGIN_HELD_PAYLOAD_NOT_DECLARED":
    "플러그인의 컴포넌트가 Scryer가 보관하는 페이로드용 인터페이스를 가져오지만, 디스크립터에 선언되어 있지 않습니다.",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "압축 해제된 데이터가 최대 크기를 초과합니다.",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "압축 해제 크기 제한이 이 플랫폼의 최대 버퍼 크기를 초과합니다.",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "다운로드한 플러그인의 디스크립터 ID가 레지스트리 ID와 일치하지 않습니다.",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED":
    "다이제스트 알고리즘이 없습니다.",
  "error.reason.PLUGIN_DIGEST_MISMATCH":
    "플러그인 아티팩트의 blake3 다이제스트가 일치하지 않습니다.",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID":
    "다이제스트 문자열이 올바르지 않습니다.",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID":
    "다이제스트 값은 16진수여야 합니다.",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED": "다이제스트 값이 없습니다.",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "플러그인 아티팩트에 blake3 다이제스트가 없습니다.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "다운로드한 플러그인의 플러그인 유형이 레지스트리가 기대하는 값과 일치하지 않습니다.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "다운로드한 플러그인의 제공자 유형이 레지스트리가 기대하는 값과 일치하지 않습니다.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "다운로드한 플러그인의 SDK 버전이 선택한 릴리스와 일치하지 않습니다.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "다운로드한 플러그인의 버전이 선택한 릴리스와 일치하지 않습니다.",
  "error.reason.PLUGIN_FIELD_REQUIRED": "필수 필드가 비어 있습니다.",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED": "GitHub 소유자가 없습니다.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "GitHub 저장소에는 소유자와 저장소 이름이 모두 있어야 합니다.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "GitHub 저장소 URL이 올바르지 않습니다.",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED":
    "GitHub 저장소 이름이 없습니다.",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "플러그인 카탈로그에 같은 플러그인 ID가 여러 번 나열되어 있습니다.",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "이 인스턴스에서는 해당 인덱서 호스트가 허용되지 않습니다.",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "설치된 팩 버전이 올바르지 않습니다.",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "설치된 플러그인 설정 디스크립터를 사용할 수 없습니다.",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID":
    "설치된 버전이 올바르지 않습니다.",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "플러그인의 저장된 디스크립터가 올바르지 않습니다.",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "목록 제공자는 구성원 본인의 목록만 읽으므로 해당 구성원의 연결된 계정이 필요합니다.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "수동 플러그인 카탈로그가 UTF-8이 아닙니다.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "수동 플러그인 카탈로그 소스에 GitHub 저장소가 없습니다.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "수동 플러그인에 소스 저장소가 없습니다.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "수동 플러그인 저장소는 github.com에 호스팅되어야 합니다.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "수동 플러그인 저장소는 정확히 하나의 플러그인 항목만 게시해야 합니다.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "수동 플러그인 저장소에 SDK와 호환되는 릴리스가 없습니다.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "수동 플러그인 저장소가 다른 소스 저장소의 플러그인을 게시했습니다.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "수동 플러그인 업로드 파일 이름이 필요합니다.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "수동 플러그인 업로드는 .wasm 또는 .wasm.zst 파일이어야 합니다.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "수동 플러그인 업로드 데이터가 올바른 base64가 아닙니다.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "수동 플러그인 업로드에는 위험에 대한 명시적 확인이 필요합니다.",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "플러그인에 저장된 디스크립터가 없습니다.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "플러그인에 저장된 WASM 다이제스트 알고리즘이 없습니다.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "플러그인에 저장된 WASM 다이제스트 값이 없습니다.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "플러그인에 저장된 WASM 데이터가 없습니다.",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "플러그인 아티팩트에 사용 가능한 blake3 다이제스트가 없습니다.",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "다이제스트는 지원되는 <algorithm>:<hex> 형식을 사용해야 합니다.",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "인덱서에 구성된 엔드포인트를 확인할 수 없습니다.",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "선택한 Newznab 제공자 프로필이 올바르지 않습니다.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "이 플러그인은 플러그인 카탈로그에 없습니다.",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "이 Scryer 버전과 호환되는 플러그인 릴리스가 더 이상 없습니다.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "이 플러그인은 더 이상 설치되어 있지 않습니다.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "공식 NZBgeek 플러그인은 기본 제공 인덱서에서 전환하는 데 사용할 수 없습니다.",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "데이터가 최대 크기를 초과합니다.",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "데이터가 너무 커서 압축 해제 크기를 검증할 수 없습니다.",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "이 제공자 유형은 공식 코드 전용으로 예약되어 있습니다.",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND":
    "프록시 구성을 찾을 수 없습니다.",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "이 다운로드 클라이언트에서는 프록시가 비활성화되어 있습니다.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "플러그인 릴리스 아티팩트의 크기는 0보다 커야 합니다.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "플러그인 릴리스 아티팩트에는 wasm_digests가 있어야 합니다.",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "플러그인 릴리스에 아티팩트 변형과 인코딩 행이 중복되어 있습니다.",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "플러그인 릴리스의 max_scryer_version이 올바르지 않습니다.",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "플러그인 릴리스의 min_scryer_version이 올바르지 않습니다.",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "플러그인 릴리스의 min_scryer_version이 max_scryer_version보다 큽니다.",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE":
    "릴리스에는 아티팩트가 하나 이상 있어야 합니다.",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID":
    "플러그인 릴리스 버전이 올바르지 않습니다.",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "플러그인에 같은 릴리스 버전이 여러 번 나열되어 있습니다.",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "플러그인이 공식 플러그인 전용인 호스트 프로세스 기능을 요청합니다.",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "필수 플러그인 설정이 없습니다.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND":
    "이 플러그인은 설치되어 있지 않습니다.",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "다운로드 중에 규칙 팩 카탈로그가 변경되었습니다.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "규칙 팩에 중복된 규칙 ID가 있습니다.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES":
    "규칙 팩에 규칙이 없습니다.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "규칙 팩에 필수 필드가 없는 규칙이 있습니다.",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "규칙 팩이 카탈로그 ID 및 버전과 일치하지 않습니다.",
  "error.reason.PLUGIN_RULE_PACK_EMPTY":
    "규칙 팩에 비어 있는 필수 필드가 있습니다.",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "플러그인 카탈로그에 같은 규칙 팩 ID가 여러 번 나열되어 있습니다.",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "규칙 팩의 min_scryer_version이 올바르지 않습니다.",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND": "규칙 팩을 찾을 수 없습니다.",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "규칙 팩에 호환되는 아티팩트가 없습니다.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "규칙 팩 릴리스에는 rule_pack_digests가 있어야 합니다.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "규칙 팩에 같은 릴리스 버전이 여러 번 나열되어 있습니다.",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "규칙 팩에서 선택한 아티팩트의 인코딩이 지원되지 않습니다.",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "규칙 팩이 지원되지 않는 스키마 버전을 사용합니다.",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "플러그인의 sdk_constraint가 올바르지 않습니다.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "플러그인에서 선택한 아티팩트의 크기가 카탈로그에 나열된 크기와 다릅니다.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "플러그인에서 선택한 아티팩트가 너무 커서 검증할 수 없습니다.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "플러그인에서 선택한 아티팩트의 인코딩이 지원되지 않습니다.",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "알 수 없는 플러그인 설정입니다.",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID":
    "플러그인 설정 값이 올바르지 않습니다.",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "이 대상에는 플러그인 서명 검증 기능이 컴파일되어 있지 않습니다.",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "플러그인의 서명자 저장소가 소스 저장소와 일치하지 않습니다.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "자막 제공자 설정은 JSON 객체여야 합니다.",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "자막 제공자에 필요한 호스트 바인딩이 없습니다.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "자막 입력 경로는 파일을 가리켜야 합니다.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE":
    "자막 입력이 크기 제한을 초과합니다.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG":
    "자막 입력이 길이 제한을 초과합니다.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "자막 동기화 경로는 파일을 가리켜야 합니다.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "자막 동기화 플러그인 출력이 일반 파일이 아닙니다.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "자막 동기화 플러그인 출력이 출력 디렉터리를 벗어납니다.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "자막 동기화 플러그인이 예상과 다른 출력 경로를 반환했습니다.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "자막 동기화 출력이 크기 제한을 초과합니다.",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "이 클라이언트 유형에서는 연결 테스트가 지원되지 않습니다.",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "이 플러그인 유형은 내장 준비를 지원하지 않습니다.",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "이 플러그인 유형은 내장 복원을 지원하지 않습니다.",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "이 플러그인 유형은 런타임 제거를 지원하지 않습니다.",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "이 플러그인 유형은 런타임 설치나 업데이트를 지원하지 않습니다.",
  "error.reason.PLUGIN_URL_INVALID":
    "URL이 올바르지 않습니다. http 또는 https를 사용해야 합니다.",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "다이제스트가 지원되지 않는 알고리즘을 사용합니다.",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "플러그인의 WASM 아티팩트가 128 MiB 제한보다 큽니다.",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "이 대상에는 플러그인 zstd 압축 기능이 컴파일되어 있지 않습니다.",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "이 대상에는 플러그인 zstd 압축 해제 기능이 컴파일되어 있지 않습니다.",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "이 클라이언트는 아티팩트 다운로드를 지원하지 않습니다.",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "캐시된 JPEG 인코딩을 사용할 수 없습니다.",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "카테고리는 제어 문자 없이 최대 255바이트여야 합니다.",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "클라이언트 라우팅 검색이 지원되지 않습니다.",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "이 분석기는 디스크 타이틀 선택을 지원하지 않습니다.",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND":
    "인덱서 구성을 찾을 수 없습니다.",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "검증 중에 인덱서 설정이 변경되었습니다. 새로고침하고 다시 시도하세요.",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "슬러그 조회에서 여러 타이틀이 발견되었습니다.",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT":
    "다운로드 클라이언트를 선택하세요.",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "이 분석기는 구조 진단을 지원하지 않습니다.",
  "error.reason.QUALITY_FILE_NOT_FOUND": "선택한 파일을 찾을 수 없습니다.",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "파일 점수 평가에 실패했습니다. 이전 평가가 유지됩니다.",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "파일 점수 입력이 변경되었습니다. 다시 새로고침하세요.",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND":
    "미디어 파일을 찾을 수 없습니다.",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND":
    "미디어 타이틀을 찾을 수 없습니다.",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "점수 새로고침이 다른 사용자에게 속해 있습니다.",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL":
    "점수 새로고침 대기열이 가득 찼습니다.",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "점수 새로고침 사용자가 더 이상 존재하지 않습니다.",
  "error.reason.QUALITY_SEASON_NOT_FOUND": "선택한 시즌을 찾을 수 없습니다.",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "파일, 시즌 또는 타이틀을 1~1000개 선택하세요.",
  "error.reason.QUALITY_TITLE_NOT_FOUND": "선택한 타이틀을 찾을 수 없습니다.",
  "error.reason.RELEASE_TOKEN_EXPIRED":
    "검색 결과가 만료되었습니다. 다시 검색하세요.",
  "error.reason.RELEASE_TOKEN_INVALID":
    "릴리스 선택을 확인할 수 없습니다. 다시 검색하세요.",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED":
    "요청 규칙 엔진을 빌드하지 못했습니다.",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED": "필수 필드가 비어 있습니다.",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "임대 기간은 1~3650일(10년) 또는 영구여야 합니다.",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "라이브러리 유형이 요청한 미디어 유형과 일치하지 않습니다.",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND":
    "라이브러리를 찾을 수 없습니다.",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "이 요청의 결정을 볼 수 없습니다.",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "미디어 요청에는 SMG 외부 식별자가 있어야 합니다.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "미디어 요청 ID가 필요합니다.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND":
    "미디어 요청을 찾을 수 없습니다.",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "이 규칙은 특정 사람에 관한 정보를 읽으므로 저장하려면 권한 관리 권한이 필요합니다. 관리자에게 저장을 요청하거나 그 정보 없이 규칙을 다시 작성하세요.",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "요청에는 태그를 최대 16개까지 달 수 있습니다.",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED":
    "규칙 평가에 실패했습니다.",
  "error.reason.REQUEST_RULE_COMPILE_FAILED": "규칙을 컴파일하지 못했습니다.",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED":
    "규칙 검증에 실패했습니다.",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND":
    "샘플 라이브러리를 찾을 수 없습니다.",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND":
    "샘플 요청자를 찾을 수 없습니다.",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND":
    "요청 규칙 세트를 찾을 수 없습니다.",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG": "태그는 최대 64자까지 가능합니다.",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "태그에 지원되지 않는 문자가 있습니다. 문자, 숫자, '.', '_', '-' 또는 공백을 사용하세요.",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "태그는 비워 둘 수 없습니다.",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "태그는 예약된 접두사 'scryer:'로 시작할 수 없습니다.",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "규칙 팩 자동 업데이트에는 설치된 major/minor의 안정 패치가 필요합니다.",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "기본 포함 규칙 팩 설치가 다른 변경과 충돌했습니다.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "기본 포함 TRaSH 팩에 템플릿이 없습니다.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID":
    "기본 포함 TRaSH 팩이 올바르지 않습니다.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "기본 포함 TRaSH 팩의 식별 정보 또는 스키마가 지원되지 않습니다.",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "이 템플릿의 중복된 레거시 로케일 규칙은 채택할 수 없습니다.",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "추적 중인 규칙을 복사하려면 원본을 비활성화해야 합니다.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "원래 규칙을 끄려면 복사할 원본 규칙이 필요합니다.",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "활성화된 템플릿은 선택한 팩의 고유한 구성원이어야 합니다.",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "영화 규칙을 테스트할 때는 에피소드를 선택할 수 없습니다.",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE":
    "에피소드가 이 타이틀에 속하지 않습니다.",
  "error.reason.RULE_EPISODE_NOT_FOUND": "에피소드를 찾을 수 없습니다.",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "시리즈나 애니메이션 규칙을 테스트할 때는 에피소드가 필요합니다.",
  "error.reason.RULE_FACETS_UNREADABLE":
    "이 규칙이 제한된 미디어 유형을 읽을 수 없습니다. 활성화하기 전에 미디어 유형을 선택하세요.",
  "error.reason.RULE_TAG_FILTER_UNREADABLE":
    "이 규칙이 제한된 태그를 읽을 수 없습니다. 활성화하기 전에 태그를 선택하세요.",
  "error.reason.RULE_EVALUATION_PHASE_UNREADABLE":
    "이 버전의 Scryer는 이 규칙을 언제 평가하는지 알 수 없어 활성화할 수 없습니다.",
  "error.reason.RULE_FACET_INVALID":
    "이 규칙에는 Scryer가 인식하는 미디어 유형만 선택하세요.",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE":
    "규칙 엔진을 빌드하지 못했습니다.",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "인덱서 언어가 너무 많아 점수 미리보기를 할 수 없습니다.",
  "error.reason.RULE_INPUT_RETIRED": "규칙이 폐기된 입력 필드를 사용합니다.",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "이 규칙은 간편 설정으로 관리됩니다. 규칙을 직접 편집하지 말고 해당 설정을 변경하세요.",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "관리되는 TRaSH Guides 로케일 팩은 미리 정해진 로케일 정책을 사용하므로 필터링할 수 없습니다.",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "관리되거나 추적 중인 규칙은 편집하기 전에 복사해야 합니다.",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "미디어 파일이 이 에피소드를 포함하지 않습니다.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "이 미디어 파일을 타이틀에서 찾을 수 없습니다.",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "배타적 그룹은 활성화된 규칙 하나만 사용할 수 있습니다.",
  "error.reason.RULE_PACK_ALREADY_INSTALLED":
    "이 규칙 팩은 이미 설치되어 있습니다.",
  "error.reason.RULE_PACK_FACET_INVALID": "규칙 팩 유형이 올바르지 않습니다.",
  "error.reason.RULE_PACK_FACET_SCOPE_OUTSIDE_DECLARED":
    "규칙은 해당 팩이 다루는 미디어 유형으로만 제한할 수 있습니다.",
  "error.reason.RULE_PACK_FACET_SCOPE_TEMPLATE_ID_DUPLICATED":
    "같은 변경에서 한 규칙의 미디어 유형이 두 번 설정되었습니다.",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "규칙 팩 설치가 다른 변경과 충돌했습니다.",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "규칙 팩 우선순위 템플릿 ID가 중복되었습니다.",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "규칙 팩 설정이 알 수 없거나 제거된 템플릿을 참조합니다.",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED":
    "규칙 팩 템플릿 ID가 중복되었습니다.",
  "error.reason.RULE_PACK_UPDATE_INVALID":
    "규칙 팩 업데이트는 더 새로운 버전이어야 합니다.",
  "error.reason.RULE_PACK_UP_TO_DATE": "규칙 팩이 이미 최신 상태입니다.",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "규칙 팩 버전 또는 다이제스트가 검증된 카탈로그 릴리스와 일치하지 않습니다.",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "미리보기에서는 규칙 편집과 복사를 동시에 할 수 없습니다.",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "미리보기에는 초안 또는 저장된 규칙 세트가 필요합니다.",
  "error.reason.RULE_PUBLISHED_INVALID":
    "게시 시각은 RFC 2822 또는 RFC 3339 타임스탬프여야 합니다.",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "릴리스 이름이 너무 길어 점수 미리보기를 할 수 없습니다.",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED":
    "이 팩의 규칙은 복사할 수 없습니다.",
  "error.reason.RULE_SET_FIELD_REQUIRED":
    "규칙 세트 필드를 하나 이상 입력해야 합니다.",
  "error.reason.RULE_SET_NOT_FOUND": "규칙 세트를 찾을 수 없습니다.",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK":
    "규칙 세트가 규칙 팩에 의해 추적되지 않습니다.",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE":
    "크기(바이트)는 음수일 수 없습니다.",
  "error.reason.RULE_SOURCE_INVALID": "규칙 소스가 올바르지 않습니다.",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "규칙 소스가 폐기된 필드를 사용합니다.",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "저장된 미디어 파일은 자체 크기와 목록 정보로 점수를 매깁니다. 크기와 목록 입력은 릴리스 이름에만 적용됩니다.",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "태그 필터는 관리되는 규칙 세트에만 적용됩니다.",
  "error.reason.RULE_TARGETS_PERSON":
    "요청 규칙은 특정 사람을 대상으로 할 수 없습니다.",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "저장된 규칙을 테스트할 때는 초안, 편집 또는 복사 컨텍스트를 포함할 수 없습니다.",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "릴리스 이름과 저장된 미디어 파일 중 하나만 테스트하세요.",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "타이틀과 함께 릴리스 이름 또는 저장된 미디어 파일이 필요합니다.",
  "error.reason.RULE_TITLE_REQUIRED": "타이틀이 필요합니다.",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "이 규칙은 커뮤니티 팩에서 추적합니다. 구성원 변경이 원자적으로 유지되도록 추적 팩을 통해 설정을 변경하거나, 내용을 사용자 지정하려면 복사하세요.",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "추적 중인 규칙 팩의 자동 업데이트가 비활성화되어 있습니다.",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "추적 중인 규칙 팩이 변경되었습니다. 새로고침하고 다시 시도하세요.",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND":
    "추적 중인 규칙 팩을 찾을 수 없습니다.",
  "error.reason.RULE_TRACKED_RULE_REQUIRED": "추적 중인 규칙이 없습니다.",
  "error.reason.RULE_VALIDATION_ERROR": "규칙 검증 오류입니다.",
  "error.reason.RULE_VALIDATION_FAILED": "규칙 검증에 실패했습니다.",
  "error.reason.RULE_VERSION_INVALID": "버전이 올바른 시맨틱 버전이 아닙니다.",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE": "투표 수는 음수일 수 없습니다.",
  "error.reason.RULE_TEST_DETAILS_URL_UNSUPPORTED":
    "상세 링크는 AnimeBytes 또는 Nyaa의 토렌트 페이지여야 합니다.",
  "error.reason.RULE_TEST_INFO_HASH_INVALID":
    "인포 해시는 16진수 40자리 또는 base32 문자 32자여야 합니다.",
  "error.reason.SCRIPTS_FACET_INVALID":
    "이 스크립트에는 Scryer가 인식하는 미디어 유형만 선택하세요.",
  "error.reason.SCRIPTS_FACETS_UNREADABLE":
    "이 스크립트가 제한된 미디어 유형을 읽을 수 없습니다. 활성화하기 전에 미디어 유형을 선택하세요.",
  "error.reason.SCRIPTS_SCHEDULE_INVALID": "스크립트 일정이 올바르지 않습니다.",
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
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET":
    "계정에 비밀번호가 설정되어 있지 않습니다.",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "알 수 없는 행위자 기능 클레임입니다.",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "SCRYER_DISABLE_DEFAULT_ADMIN으로 admin이 비활성화되어 있습니다. 기본 관리자를 사용하려면 해당 설정을 제거하고 다시 시작하세요.",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED":
    "관리자 비밀번호가 필요합니다.",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET에는 SCRYER_ADMIN_PASSWORD 또는 SCRYER_ADMIN_PASSWORD_FILE이 필요합니다.",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED":
    "관리자 사용자 이름이 필요합니다.",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN을 사용하려면 사용 가능한 비밀번호가 있는 다른 활성 로컬 전체 관리자가 필요합니다.",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Anonymous는 인증 없는 감사 기록용으로 예약되어 있습니다.",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "인증 세션이 무효화되었습니다.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "이 백업 번들은 암호화되어 있어 비밀번호가 필요합니다.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "이 백업에는 파일과 폴더 이외의 항목이 있어 복원할 수 없습니다.",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID":
    "백업 번들이 올바르지 않습니다.",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND":
    "백업 번들을 찾을 수 없습니다.",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "복원을 위해 이 백업의 압축을 풀 디스크 여유 공간이 부족합니다.",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "백업 번들을 아직 만드는 중입니다.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "백업의 테이블이 이 Scryer 버전에서 복원할 수 있는 테이블과 일치하지 않습니다.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "이 백업에는 Scryer 백업보다 많은 항목이 있어 복원할 수 없습니다.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "백업 체크섬 매니페스트가 불완전합니다.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH":
    "백업 체크섬이 일치하지 않습니다.",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED": "백업을 만들 수 없습니다.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "알 수 없는 백업 다운로드 대상입니다.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "백업 다운로드 토큰의 파일 이름이 요청과 일치하지 않습니다.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID":
    "백업 다운로드 토큰이 올바르지 않습니다.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "백업 다운로드 토큰 종류가 올바르지 않습니다.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "백업 다운로드 토큰의 대상이 행위자와 일치하지 않습니다.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "백업 다운로드 토큰의 대상이 비어 있습니다.",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "백업 암호화 메타데이터가 올바르지 않습니다.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "백업 내보내기에는 구성된 암호화 마스터 키가 필요합니다.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "백업 내보내기에는 비어 있지 않은 비밀번호가 필요합니다.",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID":
    "백업 파일 이름이 올바르지 않습니다.",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "이 백업 형식 버전은 지원되지 않습니다.",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID":
    "백업 매니페스트가 올바르지 않습니다.",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING":
    "백업 매니페스트가 없습니다.",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND":
    "백업 메타데이터를 찾을 수 없습니다.",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "백업 부분 경로가 번들 루트를 벗어납니다.",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "백업 부분 경로는 일반 파일이어야 합니다.",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "백업 부분 경로를 읽을 수 없습니다.",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "전체 백업에는 백업 비밀번호가 필요합니다.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID":
    "백업 비밀 데이터가 올바르지 않습니다.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING":
    "백업 비밀 데이터가 없습니다.",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "초기 관리자에게 사용 가능한 자격 증명이 없습니다.",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "새 초기 관리자에는 SCRYER_ADMIN_PASSWORD 또는 SCRYER_ADMIN_PASSWORD_FILE이 필요합니다.",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "현재 사용자의 로그인 상태는 변경할 수 없습니다.",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "SCRYER_DISABLE_DEFAULT_ADMIN이 true인 동안에는 admin을 만들 수 없습니다.",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER":
    "현재 사용자는 삭제할 수 없습니다.",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "기본 admin은 삭제할 수 없습니다. 대신 로그인을 비활성화하세요.",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "마지막 전체 관리자는 삭제할 수 없습니다.",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "마지막 전체 관리자의 권한은 낮출 수 없습니다.",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "사용 가능한 다른 관리자 없이 admin을 비활성화할 수 없습니다.",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "사용 가능한 마지막 전체 관리자는 비활성화할 수 없습니다.",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "SCRYER_DISABLE_DEFAULT_ADMIN이 true인 동안에는 admin을 프로비저닝하거나 선택할 수 없습니다.",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "본인의 사용자 관리 또는 권한 관리 접근 권한은 제거할 수 없습니다.",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "본인의 인증 수단은 초기화할 수 없습니다.",
  "error.reason.SECURITY_GRANT_EXCEEDS_ACTOR":
    "본인이 보유한 권한만 부여할 수 있습니다.",
  "error.reason.SECURITY_TARGET_OUTRANKS_ACTOR":
    "이 사용자는 본인에게 없는 권한을 가지고 있으므로 해당 계정을 관리할 수 없습니다.",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "이 사용자의 백업 다운로드 서명 키를 확인할 수 없습니다.",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "이 사용자의 릴리스 후보 서명 키를 확인할 수 없습니다.",
  "error.reason.SECURITY_CONNECTION_DISABLED":
    "이 로그인 연결은 비활성화되어 있습니다.",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "이 로그인 연결은 외부 로그인용으로 구성되어 있지 않습니다.",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "외부 계정에 Scryer 사용자 이름을 할당할 수 없습니다.",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "자격 증명이 올바르지 않습니다.",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE":
    "자격 증명을 사용할 수 없습니다.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT":
    "현재 비밀번호가 올바르지 않습니다.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID":
    "현재 비밀번호가 올바르지 않습니다.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED":
    "현재 비밀번호가 필요합니다.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "재인증하려면 현재 비밀번호가 필요합니다.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "인증 중에 검색 가능한 패스키 자격 증명이 변경되었습니다.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "검색 가능한 패스키 자격 증명이 확인된 사용자의 것이 아닙니다.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "검색 가능한 패스키 자격 증명을 찾을 수 없습니다.",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "Emby 계정이 이미 연결되었거나 초대되었습니다.",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby 연결에 확인된 서버 식별 정보가 없습니다.",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "이 연결에서는 Emby Connect 로그인이 비활성화되어 있습니다.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Emby 초대에는 저장된 통합 API 키가 필요합니다.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Emby 초대에는 선택기에서 Emby 사용자를 선택해야 합니다.",
  "error.reason.SECURITY_EMBY_SIGN_FAILED": "Emby 로그인에 실패했습니다.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "암호화된 백업 헤더가 잘려 있습니다.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "암호화된 백업 메타데이터 헤더가 잘려 있습니다.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "암호화된 백업 메타데이터가 잘려 있습니다.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "암호화된 백업 데이터 길이가 올바르지 않습니다.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "암호화된 백업 데이터 길이가 잘려 있습니다.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "암호화된 백업 데이터가 잘렸거나 올바르지 않습니다.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "이 암호화된 백업 버전은 지원되지 않습니다.",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "외부에서 관리되는 사용자는 Scryer 비밀번호를 설정할 수 없습니다.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED":
    "외부 계정이 비활성화되어 있습니다.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "외부 계정이 비활성화되어 있어 관리자가 복구해야 합니다.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "외부 계정을 찾을 수 없습니다.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED":
    "외부 계정이 초대되지 않았습니다.",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "다음 백업 날짜를 계산하지 못했습니다.",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "백업 번들을 복호화하지 못했습니다. 비밀번호가 틀렸거나 데이터가 손상되었습니다.",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "비밀번호에서 백업 암호화 키를 도출하지 못했습니다.",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "검색 가능한 패스키 인증을 완료하지 못했습니다.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "패스키 인증을 완료하지 못했습니다.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "패스키 등록을 완료하지 못했습니다.",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "검색 가능한 패스키 인증을 식별하지 못했습니다.",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "구성된 로컬 백업 시각을 확인하지 못했습니다.",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "검색 가능한 패스키 인증을 시작하지 못했습니다.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "패스키 인증을 시작하지 못했습니다.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "패스키 등록을 시작하지 못했습니다.",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "Jellyfin 계정이 이미 연결되었거나 초대되었습니다.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "Jellyfin 연결 인가가 변경되었습니다.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "Jellyfin 연결을 사용할 수 없습니다.",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Jellyfin 자격 증명이 올바르지 않습니다.",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Jellyfin 초대에는 선택기에서 Jellyfin 사용자를 선택해야 합니다.",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Scryer가 변경 불가능한 사용자 ID를 확인할 수 있도록 Jellyfin 초대에는 저장된 Jellyfin API 키가 필요합니다.",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "Jellyfin 연결 인가가 변경되었습니다.",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID":
    "Jellyfin 사용자 ID가 올바르지 않습니다.",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Jellyfin 사용자 확인에 실패했습니다.",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "로컬 비밀번호나 패스키 없이 마지막 외부 로그인의 연결을 해제할 수 없습니다.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "로그인 확인 챌린지가 이미 사용되었습니다.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "로그인 확인 챌린지가 만료되었습니다.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "로그인 확인 챌린지가 무효화되었습니다.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "로그인 확인 챌린지를 사용할 수 없습니다.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "로그인 확인 사용자를 사용할 수 없습니다.",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "백업 다운로드 토큰 형식이 잘못되었습니다.",
  "error.reason.SECURITY_MALFORMED_TOKEN": "토큰 형식이 잘못되었습니다.",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING":
    "수동 백업이 이미 실행 중입니다.",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "새 비밀번호는 임시 비밀번호와 달라야 합니다.",
  "error.reason.SECURITY_NOT_ENABLED":
    "이 로그인 제공자는 이 용도로 활성화되어 있지 않습니다.",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE":
    "OAuth 클라이언트를 사용할 수 없습니다.",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "OAuth 권한 부여는 Jellyfin 연결에 사용할 수 없습니다.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "OAuth 토큰에는 행위자 기능을 담을 수 없습니다.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "OAuth 토큰에는 앱 권한을 담을 수 없습니다.",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID":
    "OAuth 토큰 클레임이 올바르지 않습니다.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "패스키 인증이 구성되어 있지 않습니다.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "패스키 인증 응답 데이터가 올바르지 않습니다.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "양식 로그인이 비활성화된 동안에는 패스키 인증을 사용할 수 없습니다.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "패스키 챌린지가 현재 사용자의 것이 아닙니다.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "패스키 챌린지가 이 로그인 확인에 속하지 않습니다.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED":
    "패스키 챌린지가 만료되었습니다.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "패스키 챌린지가 행위자에 바인딩되어 있지 않습니다.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "패스키 챌린지가 인증 절차가 아닙니다.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND":
    "패스키 챌린지를 찾을 수 없습니다.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "패스키 챌린지가 등록 절차가 아닙니다.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "패스키 챌린지 세션이 무효화되었습니다.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "패스키 챌린지에 인증 절차가 저장되어 있습니다.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "패스키 챌린지에 등록 절차가 저장되어 있습니다.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "패스키 챌린지의 인증 목적이 예상과 다릅니다.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "패스키 챌린지의 등록 목적이 예상과 다릅니다.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "인증 중에 패스키 자격 증명이 변경되었습니다.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "패스키 자격 증명이 챌린지 사용자의 것이 아닙니다.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "패스키 자격 증명이 이 로그인 확인에 속하지 않습니다.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "이 자격 증명 ID의 패스키가 이미 등록되어 있습니다.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND":
    "패스키 자격 증명을 찾을 수 없습니다.",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "패스키 인증 수단을 더 이상 사용할 수 없습니다.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "패스키 재인증 챌린지가 다른 사용자의 것입니다.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "이 계정에서는 패스키 재인증을 사용할 수 없습니다.",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "패스키 등록 응답 데이터가 올바르지 않습니다.",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "비밀번호 변경 등록 토큰 클레임이 올바르지 않습니다.",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "지원되지 않는 비밀번호 해시 버전입니다.",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "비밀번호는 {{minLength}}자 이상이어야 합니다.",
  "error.passwordLengthRequirement":
    "비밀번호가 구성된 길이 요구 사항을 충족하지 않습니다.",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "이 계정에서는 비밀번호 재인증을 사용할 수 없습니다.",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "비밀번호가 필요합니다.",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "Plex 계정이 이미 연결되었거나 초대되었습니다.",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Plex 초대에는 선택기에서 Plex 사용자를 선택해야 합니다.",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Scryer가 변경 불가능한 사용자 ID를 확인할 수 있도록 Plex 초대에는 저장된 Plex 토큰이 필요합니다.",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "Plex로 인증하려면 먼저 Plex 서버를 검색해야 합니다.",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "준비된 백업 디렉터리에 지원되지 않는 항목이 있습니다.",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "복구 관리자 로그인은 환경 설정으로 관리됩니다.",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "복구 관리자 사용자가 외부에서 관리되므로 로컬 로그인용으로 복구할 수 없습니다.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "릴리스 후보가 만료되었습니다. 다시 검색하세요.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "릴리스 후보 토큰의 에피소드 세트 범위가 비어 있습니다.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "릴리스 후보 토큰 종류가 올바르지 않습니다.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "릴리스 후보 토큰에 컬렉션 범위 ID가 없습니다.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "릴리스 후보 토큰에 에피소드 범위 ID가 없습니다.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "릴리스 후보 토큰에 에피소드 세트 범위 ID가 없습니다.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "릴리스 후보 토큰에 시리즈 영화 범위 ID가 없습니다.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "릴리스 후보 토큰에는 소스 힌트가 필요합니다.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "릴리스 후보 토큰에는 소스 타이틀이 필요합니다.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "릴리스 후보 토큰 범위가 요청과 일치하지 않습니다.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "릴리스 후보 토큰의 대상이 행위자와 일치하지 않습니다.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "릴리스 후보 토큰의 타이틀이 요청과 일치하지 않습니다.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "릴리스 후보 토큰의 범위를 알 수 없습니다.",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "릴리스의 시더 수가 이 인덱서의 최소값보다 적습니다.",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "요청한 로그인 확인 수단을 사용할 수 없습니다.",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "사용자 이름 recovery-admin은 인스턴스 복구용으로 예약되어 있습니다.",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "제한된 인증 토큰에는 행위자 기능을 담을 수 없습니다.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME이 기존 사용자 이름과 충돌합니다. 저장된 철자를 정확히 사용하세요.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME은 예약되지 않은 로컬 관리자를 지정해야 합니다.",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "선택한 초기 계정은 이미 활성화된 로컬 전체 관리자여야 합니다. 잠긴 경우에는 복구를 사용하세요.",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "구성된 서버에서 선택한 Emby 사용자를 찾을 수 없습니다.",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "구성된 서버에서 선택한 Jellyfin 사용자를 찾을 수 없습니다.",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "구성된 계정에서 선택한 Plex 사용자를 찾을 수 없습니다.",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "세션 기간은 1~365일이어야 합니다.",
  "error.reason.SECURITY_TOKEN_INVALID": "토큰이 올바르지 않습니다.",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS":
    "토큰 대상이 더 이상 존재하지 않습니다.",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN": "알 수 없는 토큰 대상입니다.",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED":
    "TOTP가 이미 활성화되어 있습니다.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "TOTP 인증 요청이 만료되었거나 존재하지 않습니다. 다시 로그인하세요.",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "TOTP 등록 챌린지가 만료되었습니다.",
  "error.reason.SECURITY_USERNAME_REQUIRED": "사용자 이름이 필요합니다.",
  "error.reason.SECURITY_USER_ALREADY_EXISTS": "이미 존재하는 사용자입니다.",
  "error.reason.SECURITY_USER_NOT_FOUND": "사용자를 찾을 수 없습니다.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "자신의 비밀번호는 사용자 관리가 아니라 프로필에서 변경하세요.",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID":
    "v2 비밀번호 해시가 올바르지 않습니다.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "확인된 외부 ID의 연결이 요청한 연결과 일치하지 않습니다.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "확인된 외부 ID의 제공자가 요청한 제공자와 일치하지 않습니다.",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED":
    "이 작업을 수행할 권한이 없습니다.",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND":
    "완료된 다운로드를 찾을 수 없습니다.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "다운로드 클라이언트에 비활성화된 프록시가 할당되어 있습니다.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "다운로드 클라이언트 항목 ID가 필요합니다.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "이 다운로드 클라이언트는 더 이상 존재하지 않는 프록시를 사용합니다. 다른 프록시를 선택하세요.",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED":
    "이 라이브러리에 접근할 권한이 없습니다.",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS":
    "유지 관리 작업이 진행 중입니다.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG가 이 영화의 메타데이터를 반환하지 않았습니다.",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED":
    "타이틀 식별 정보가 필요합니다.",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE":
    "타이틀 ID는 양수여야 합니다.",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "획득 폴링 간격은 1초 이상이어야 합니다.",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "획득 임곗값은 음수일 수 없습니다.",
  "error.reason.SETTINGS_STALLED_TORRENT_TIMEOUT_OUT_OF_RANGE":
    "멈춘 토렌트 제한 시간은 1~720시간이어야 합니다.",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "획득 순회 간격은 1초 이상이어야 합니다.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "애니메이션 전용 설정에는 애니메이션 라이브러리가 필요합니다.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "애니메이션 전용 설정에는 anime 범위가 필요합니다.",
  "wanted.standby": "대기 · {{count}}",
  "wanted.standbyTooltip":
    "현재 받기가 실패하면 저장된 후보 {{count}}개를 시도합니다.",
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
  "pendingImports.conflict.returnToConflicts": "폴더 충돌로 돌아가기",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "이 폴더 이름을 바꾸면 추가 영화 파일이 타이틀 폴더 밖에 남게 됩니다. 폴더 이름을 유지하거나, 이름을 바꾸기 전에 추가 파일과 함께 타이틀을 이동하세요.",
  "pendingImports.conflict.taskMissing":
    "이 해결 작업을 더 이상 사용할 수 없습니다. 활동에서 위치 작업을 확인하거나 이 진행 패널을 닫으세요.",
  "pendingImports.conflict.hideProgress": "진행 상황 숨기기",
  "pendingImports.conflict.showFiles": "파일 표시",
  "pendingImports.conflict.sampledFiles":
    "경로는 일부만 표시됩니다. 개수에는 모든 파일이 포함됩니다.",
  "pendingImports.conflict.ownershipHelp":
    "이 타이틀은 이미 {{folder}}을(를) 소유하고 있습니다. 모두 채택 또는 하나만 유지를 미리 보고 폴더를 정리하거나, 이 폴더가 다른 타이틀의 것이라면 매칭 수정을 사용하세요.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "해결할 보류 중인 폴더 충돌을 선택하세요.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "선택한 충돌이 더 이상 없습니다. 페이지를 새로고침하세요.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED":
    "이 충돌은 이 워크플로로 해결할 수 없습니다.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "충돌 파일 또는 폴더가 더 이상 없습니다. 접근을 복구하거나 라이브러리를 다시 스캔하세요.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "충돌 폴더 경로가 디렉터리가 아닌 파일을 가리킵니다.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "Scryer에 충돌 파일 또는 폴더를 읽을 권한이 없습니다.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "충돌 파일 또는 폴더를 읽을 수 없습니다. 스토리지 접근을 확인하고 미리보기를 새로고침하세요.",
  "error.reason.LOCATION_CONFLICT_NETWORK_SHARE_UNSUPPORTED":
    "네트워크 공유에 있는 폴더는 통합할 수 없습니다.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "충돌 미리보기를 준비할 수 없습니다. 미리보기를 새로고침하고, 계속 실패하면 서버 로그를 확인하세요.",
  "pendingImports.conflict.actionableCount":
    "{{failed}}개는 해결할 수 없어 건너뜁니다.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "폴더가 허용된 루트 밖에 있거나 안전하게 접근할 수 없습니다.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "폴더 소유가 변경되었습니다. 미리보기를 새로고침하세요.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "이 충돌을 해결하는 데 필요한 미디어가 없습니다.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "파일 또는 폴더 소유가 변경되었습니다. 적용하기 전에 미리보기를 새로고침하세요.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "계속하기 전에 표시된 영구 삭제를 확인하세요.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "미리보기 이후 파일이 변경되었습니다. 미리보기를 새로고침하세요.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "휴지통 위치를 사용할 수 없습니다. 접근을 복구한 뒤 다시 시도하세요.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "충돌 폴더에 다른 타이틀을 가리키는 영화가 있습니다. 각 영화를 자체 폴더로 옮긴 뒤 미리보기를 새로고침하세요.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "이 타이틀은 여러 파트로 나뉘어 있어 파일 하나만 유지하면 나머지가 제거됩니다. 대신 모두 채택을 사용하세요.",
  "pendingImports.conflict.select": "충돌 선택",
  "pendingImports.conflict.adoptAll": "모두 채택",
  "pendingImports.conflict.keepOne": "하나만 유지",
  "pendingImports.conflict.title": "폴더 충돌 해결",
  "pendingImports.conflict.policy": "미디어 정책",
  "pendingImports.conflict.leftovers": "남은 파일",
  "pendingImports.conflict.preserveAll": "모든 파일 보존",
  "pendingImports.conflict.mediaOnly": "미디어 파일만 보존",
  "pendingImports.conflict.preview": "미리보기 새로고침",
  "pendingImports.conflict.sampled":
    "일부 표본입니다. 개수에는 선택 전체가 포함됩니다.",
  "pendingImports.conflict.titleColumn": "타이틀",
  "pendingImports.conflict.primary": "기본 파일",
  "pendingImports.conflict.moveBytes": "이동할 크기",
  "pendingImports.conflict.recycleBytes": "휴지통으로 보낼 크기",
  "pendingImports.conflict.leftoverFiles": "남은 파일",
  "pendingImports.conflict.renamedFiles": "{{count}}개 이름 변경",
  "pendingImports.conflict.filesBytes": "파일 {{count}}개 · {{bytes}}",
  "pendingImports.conflict.filesBytes.one": "파일 {{count}}개 · {{bytes}}",
  "pendingImports.conflict.apply": "해결 적용",
  "pendingImports.conflict.permanentTitle": "파일을 영구 삭제할까요?",
  "pendingImports.conflict.permanentDescription":
    "휴지통이 구성되어 있지 않습니다. 미리 본 파일 {{count}}개({{bytes}})가 영구 삭제됩니다. 이 작업은 되돌릴 수 없습니다.",
  "pendingImports.conflict.permanentConfirm": "영구 삭제",
  "pendingImports.conflict.previewFailed":
    "이 충돌을 미리 볼 수 없습니다. 다시 시도하세요.",
  "pendingImports.conflict.applyFailed":
    "충돌 해결을 시작할 수 없습니다. 미리보기를 새로고침하고 다시 시도하세요.",
  "pendingImports.conflict.progress":
    "충돌 {{total}}개 중 {{settled}}개 정리됨, {{failed}}개 실패.",
  "pendingImports.conflict.completed":
    "해결 완료: {{total}}개 중 {{settled}}개 정리됨, {{failed}}개 실패.",
  "pendingImports.conflict.progressUnavailable":
    "진행 상황을 일시적으로 확인할 수 없습니다. 백그라운드 작업은 계속될 수 있으니 활동을 확인하세요.",
  "pendingImports.conflict.operation": "작업 {{id}} 보기",
  "pendingImports.conflict.selectPage": "이 페이지의 충돌 선택",
  "pendingImports.conflict.selected": "{{count}}개 선택됨",
  "pendingImports.conflict.selectedConflicts": "{{count}}개가 폴더 충돌입니다",
  "pendingImports.conflict.resolveSelected": "선택 항목 해결",
  "move.operationType.FOLDER_CONSOLIDATION": "폴더 통합",
  "move.operationType.FOLDER_KEEP_ONE": "폴더 하나만 유지",
  "settings.copyVerificationTitle": "복사 검증",
  "settings.copyVerificationScope":
    "다운로드 클라이언트 가져오기와 라이브러리 및 루트 이동에 적용됩니다. 기본값은 빠름입니다.",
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
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED":
    "파일이 컨테이너에 선언된 것보다 짧아 일부가 없습니다. 가져오기가 검토를 기다립니다.",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED_DETAIL":
    "컨테이너({{structure}})는 {{declaredEnd}}를 선언하지만 파일은 {{fileLength}}이므로 {{missingBytes}}가 없습니다. 가져오기가 검토를 기다립니다.",
  "media.extentStructure.matroskaSegment": "Matroska 세그먼트",
  "media.extentStructure.matroskaSeekEntry": "Matroska 탐색 항목",
  "media.extentStructure.mp4TopLevelBox": "MP4 최상위 박스",
  "media.extentStructure.mp4SampleTable": "MP4 샘플 테이블",
  "media.extentStructure.riffSize": "RIFF 헤더 크기",
  "media.extentStructure.aviMovi": "AVI movi 목록",
  "media.extentStructure.aviIndex": "AVI 인덱스",
  "media.extentStructure.unknown": "알 수 없는 구조",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "이 파일은 해당 타이틀의 불량 파일로 표시되어 있어 가져오지 않았습니다.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "타이틀의 불량 파일을 확인할 수 없어 가져오기가 검토를 기다립니다.",
  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "시스템 시계가 5분 이상 차이 나서 Scryer가 메타데이터 게이트웨이에 연결할 수 없습니다. 시스템 시계를 동기화한 후 Scryer를 다시 시작하세요.",
  "initialAuth.title": "Scryer 접근 설정",
  "initialAuth.description":
    "계속하기 전에 이 인스턴스에 로그인이 필요한지 선택하세요.",
  "initialAuth.choose": "사용자가 Scryer에 어떻게 접근해야 하나요?",
  "initialAuth.passwordMode": "관리자 비밀번호 필요",
  "initialAuth.noAuthMode": "인증 없이 계속",
  "initialAuth.environment":
    "시작 환경에서 사용할 수 있는 인증 모드를 제한하고 있습니다.",
  "initialAuth.admin":
    "admin의 비밀번호를 설정하세요. 최소 {{minLength}}자 이상이어야 합니다.",
  "initialAuth.password": "새 비밀번호",
  "initialAuth.confirm": "비밀번호 확인",
  "initialAuth.mismatch": "비밀번호가 일치하지 않습니다.",
  "initialAuth.acknowledge":
    "인증되지 않은 이 인스턴스에 접근할 수 있는 사람은 누구나 관리자로 행동할 수 있음을 이해합니다. 기존 네트워크 제한은 계속 적용됩니다.",
  "initialAuth.networkHeading": "누가 Scryer에 접근할 수 있나요?",
  "initialAuth.networkLocal": "이 컴퓨터만",
  "initialAuth.networkLocalBody": "localhost에서 접근할 수 있습니다.",
  "initialAuth.networkOther": "다른 컴퓨터도 Scryer와 통신 가능",
  "initialAuth.networkOtherBody":
    "네트워크의 다른 기기에서 Scryer에 접근할 수 있습니다. 다시 시작한 후 적용됩니다.",
  "initialAuth.networkContainer":
    "네트워크 접근은 컨테이너가 공개하는 포트로 결정됩니다.",
  "initialAuth.networkEnvironment":
    "이 설치는 SCRYER_BIND로 Scryer의 주소를 고정합니다.",
  "initialAuth.noAuthNetworkWarning":
    "인증이 없으면 네트워크에서 Scryer에 접근할 수 있는 누구나 전체 관리자 권한을 얻으며, 다른 컴퓨터에서의 인증 없는 접근은 더 이상 권장되지 않습니다. 다른 컴퓨터에서 Scryer를 사용해야 한다면 대신 “관리자 비밀번호 필요”를 선택하세요.",
  "initialAuth.restartTitle": "Scryer 다시 시작",
  "initialAuth.restartBody":
    "설정이 저장되었습니다. 다시 시작하면 다른 컴퓨터에서 Scryer에 접근할 수 있습니다.",
  "initialAuth.restartNow": "지금 다시 시작",
  "initialAuth.restartLater": "나중에 다시 시작",
  "initialAuth.restarting": "Scryer 다시 시작 중…",
  "initialAuth.restartUnreachable":
    "Scryer가 45초 동안 응답하지 않았습니다. 서버 출력을 확인한 뒤 이 페이지를 다시 불러오세요.",
  "initialAuth.code": "설정 코드",
  "initialAuth.codeHelp":
    "일회용 코드는 서버 콘솔이나 컨테이너/서비스 출력에서 찾을 수 있습니다. 데스크톱에서는 Scryer 데이터 폴더의 logs/console.log를 여세요. Scryer를 다시 시작하면 코드가 바뀝니다.",
  "initialAuth.continue": "비밀번호 저장 후 계속",
  "initialAuth.continueWithout": "인증 없음 확인 후 계속",
  "initialAuth.saving": "저장 중…",
  "initialAuth.loadFailed":
    "인증 설정 상태를 불러올 수 없습니다. 계속하려면 다시 시도하세요.",
  "initialAuth.retry": "다시 시도",
  "initialAuth.saveFailed": "인증 설정을 저장할 수 없습니다.",
  "initialAuth.required": "계속하기 전에 인증 설정을 완료하세요.",
  "initialAuth.alreadyCompleted":
    "인증 설정이 이미 완료되었습니다. 계속하려면 새로고침하세요.",
  "initialAuth.replaceRequired":
    "임시 관리자 비밀번호로 로그인한 뒤 비밀번호를 바꾸세요.",
  "initialAuth.invalidCode":
    "서버 콘솔에 표시된 설정 코드를 입력하세요. 데스크톱에서는 Scryer 데이터 폴더의 logs/console.log에 있습니다.",
  "initialAuth.rateLimited":
    "잘못된 설정 코드를 너무 많이 입력했습니다. 1분 후 다시 시도하세요.",
  "initialAuth.modeConflict":
    "이 선택은 시작 환경 또는 제공된 비밀번호와 충돌합니다.",
  "initialAuth.acknowledgeRequired": "인증 없이 계속할지 확인하세요.",
  "initialAuth.sessionExpired":
    "이 임시 세션이 만료되었습니다. 계속하려면 다시 로그인하세요.",
  "initialAuth.replacementTitle": "새 비밀번호 선택",
  "initialAuth.replacementDescription":
    "임시 관리자 비밀번호로 로그인했습니다. 본인만 아는 다른 비밀번호로 바꾸세요.",
  "initialAuth.showPasswords": "비밀번호 표시",
  "initialAuth.signOut": "로그아웃",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED":
    "외부 계정을 연결할 수 없습니다.",
  "error.reason.CATALOG_TAG_INVALID": "타이틀 태그가 올바르지 않습니다.",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "포트 없이 127.0.0.1 또는 192.168.1.20 같은 IP 주소를 입력하세요.",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "이 설치에서는 SCRYER_BIND가 Scryer의 주소를 설정하므로 여기서 변경할 수 없습니다.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "주소와 기본값 중 하나만 선택하세요.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer가 이미 이 네트워크 설정을 사용 중이므로 다시 시작할 필요가 없습니다.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "여기서는 Scryer가 스스로 다시 시작할 수 없습니다. 처음 시작한 방식대로 다시 시작하세요.",
  "error.reason.SETTINGS_DISCOVERY_COUNTRY_INVALID":
    "두 글자 국가 코드로 국가를 선택하세요.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "지연 프로필 카탈로그가 올바르지 않습니다.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "신뢰할 수 있는 프록시 정책이 올바르지 않습니다.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID":
    "시딩 프로필이 올바르지 않습니다.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_DELETE_UNSUPPORTED":
    "이 다운로드 클라이언트는 다운로드의 파일을 삭제할 수 없습니다.",
  "error.reason.DOWNLOAD_SUBMIT_PAYLOAD_TOO_LARGE_FOR_CLIENT":
    "이 다운로드 클라이언트는 이 릴리스를 받을 수 없습니다. 필요한 요청이 Scryer가 이 클라이언트에 보내는 크기보다 큽니다.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_IN_USE":
    "가져오기가 아직 이 다운로드의 파일을 사용 중입니다. 파일 없이 제거하거나 나중에 다시 시도하세요.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_MAY_BE_LIBRARY_FILES":
    "이 다운로드의 파일은 라이브러리 파일이거나 그럴 수 있으므로 함께 삭제할 수 없습니다.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "플러그인 디스크립터가 이 SDK와 호환되지 않습니다.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "플러그인 디스크립터가 올바르지 않은 호스트 권한을 요청합니다.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "WebSocket 연결에는 API 키를 사용할 수 없습니다.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "인증 없는 WebSocket 접근에는 Scryer 웹 클라이언트 증명이 필요합니다.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "허용된 호스트 이름이 올바르지 않습니다. 스킴, 포트, 경로 없이 최대 64개의 호스트 이름을 입력하세요.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "이 목록에는 이 페이지가 사용 중인 호스트 이름이 빠져 있어 저장하면 이 페이지가 차단됩니다. 먼저 그 이름을 추가하세요.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "신뢰할 수 있는 프록시에서 온 전달 주소만 신뢰하려면 먼저 신뢰할 수 있는 프록시를 추가하세요.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "허용된 호스트 이름 목록에 없는 호스트 이름으로 Scryer에 접근했습니다.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "아티팩트 URL이 사설 주소 또는 그 밖의 금지된 대상으로 해석됩니다.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE":
    "아티팩트 호스트를 해석할 수 없습니다.",
  "error.reason.INDEXER_CATEGORY_MISMATCH":
    "인덱서 카테고리가 릴리스 대상과 일치하지 않습니다.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING":
    "씬 자막을 아직 준비하는 중입니다",
  "importHistory.skipReason.ALREADY_IMPORTED": "이미 가져옴",
  "importHistory.skipReason.DUPLICATE_FILE": "중복 파일",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED":
    "다운로드 후 규칙에 의해 차단됨",
  "importHistory.skipReason.POLICY_MISMATCH": "가져오기 정책과 일치하지 않음",
  "importHistory.skipReason.UNRESOLVED_IDENTITY": "타이틀을 식별할 수 없음",
  "importHistory.skipReason.UNPARSEABLE_EPISODE": "에피소드를 식별할 수 없음",
  "importHistory.skipReason.NO_VIDEO_FILES": "동영상 파일을 찾을 수 없음",
  "importHistory.skipReason.UNWANTED_EXECUTABLES":
    "다운로드에 원치 않는 실행 파일이 포함됨",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS": "다운로드가 아직 진행 중임",
  "importHistory.skipReason.SOURCE_CHANGED": "검사 후 소스가 변경됨",
  "importHistory.skipReason.SOURCE_UNAVAILABLE":
    "소스를 일시적으로 사용할 수 없음",
  "importHistory.skipReason.DISK_FULL": "디스크 공간 부족",
  "importHistory.skipReason.PERMISSION_DENIED": "권한 거부됨",
  "importHistory.skipReason.PASSWORD_REQUIRED": "압축 파일 비밀번호 필요",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "압축 해제 도구 필요",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "압축 해제 시간 초과",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "다시 시도할 때까지 압축 해제가 차단됨",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT": "타이틀 폴더 확인 필요",
  "importHistory.sourceFault.IMPORT_SOURCE_MISSING":
    "완료된 다운로드가 해당 위치에 없습니다.",
  "importHistory.sourceFault.IMPORT_SOURCE_ACCESS_DENIED":
    "완료된 다운로드에 대한 접근이 거부되었습니다.",
  "importHistory.sourceFault.IMPORT_SOURCE_SHARE_NOT_CONNECTED":
    "완료된 다운로드가 있는 네트워크 공유가 연결되어 있지 않습니다.",
  "importHistory.sourceFault.IMPORT_SOURCE_HOST_UNREACHABLE":
    "완료된 다운로드가 있는 서버에 연결할 수 없습니다.",
  "importHistory.sourceFault.IMPORT_SOURCE_CONNECTION_REFUSED":
    "완료된 다운로드가 있는 서버가 연결을 거부했습니다.",
  "importHistory.sourceFault.IMPORT_SOURCE_TIMED_OUT":
    "완료된 다운로드를 읽는 시간이 초과되었습니다.",
  "importHistory.sourceFault.IMPORT_SOURCE_CONNECTION_LOST":
    "완료된 다운로드를 읽는 중 서버와의 연결이 끊어졌습니다.",
  "importHistory.sourceFault.IMPORT_SOURCE_SIGN_IN_REFUSED":
    "서버가 네트워크 공유 로그인을 거부했습니다.",
  "importHistory.sourceFault.IMPORT_SOURCE_SHARE_NOT_FOUND":
    "서버에 해당 이름의 네트워크 공유가 없습니다.",
  "importHistory.sourceFault.IMPORT_SOURCE_FOLDER_SHARED":
    "완료된 다운로드가 다른 다운로드와 공유될 수 있는 폴더에 있으며, 다운로드 클라이언트가 어떤 파일이 이 다운로드의 것인지 알려줄 수 없습니다.",
  "importHistory.sourceFault.IMPORT_SOURCE_FILES_NOT_REPORTED":
    "다운로드 클라이언트가 이 다운로드에 속한 파일을 아직 알려주지 않았습니다.",
  "importHistory.sourceFault.IMPORT_SOURCE_UNREADABLE":
    "완료된 다운로드를 읽을 수 없습니다.",
  "error.reason.LIST_SOURCE_RATE_LIMITED":
    "목록 제공자가 요청 횟수를 줄여 달라고 했습니다.",
  "error.reason.LIST_SOURCE_UNAVAILABLE": "목록 제공자에 연결할 수 없습니다.",
  "error.reason.LIST_SOURCE_FAILED":
    "제공자가 읽을 수 있는 목록을 반환하지 않았습니다.",
  "error.fallback.accountSecurityVerificationFailed":
    "계정 보안 확인에 실패했습니다.",
  "error.fallback.connectedAppCouldNotBeRevoked":
    "연결된 앱을 해제할 수 없습니다.",
  "error.fallback.connectedAppsCouldNotBeLoaded":
    "연결된 앱을 불러올 수 없습니다.",
  "error.fallback.connectionFailed": "연결 실패",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "연결에 성공했지만 Prowlarr 검색을 시작할 수 없습니다",
  "error.fallback.connectionTestFailed": "연결 테스트 실패",
  "error.fallback.embyConnectTestFailed": "Emby Connect 테스트 실패",
  "error.fallback.failedToCompleteSetup": "설정을 완료하지 못했습니다",
  "error.fallback.failedToCreateLibrary": "라이브러리를 만들지 못했습니다",
  "error.fallback.failedToFinalizeImport": "가져오기를 마무리하지 못했습니다",
  "error.fallback.failedToLoadImportActivity":
    "가져오기 활동을 불러오지 못했습니다.",
  "error.fallback.failedToLoadImportProgress":
    "가져오기 진행 상황을 불러오지 못했습니다",
  "error.fallback.failedToLoadPreview": "미리보기를 불러오지 못했습니다",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "Prowlarr 검색 상태를 불러오지 못했습니다",
  "error.fallback.failedToLoadQueue": "대기열을 불러오지 못했습니다.",
  "error.fallback.failedToLoadWarmupProgress":
    "준비 진행 상황을 불러오지 못했습니다",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "Prowlarr 검색을 다시 시작하지 못했습니다",
  "error.fallback.failedToSave": "저장하지 못했습니다",
  "error.fallback.failedToUpdateFacetVisibility":
    "표시할 미디어 유형을 업데이트하지 못했습니다.",
  "error.fallback.failedToUpdateDiscoveryShowAdult":
    "성인 타이틀 표시 여부를 업데이트하지 못했습니다.",
  "error.fallback.failedToUpdateSponsorPreference":
    "후원자 설정을 업데이트하지 못했습니다.",
  "error.fallback.importFailed": "가져오기 실패",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "생성 결과가 확실하지 않습니다. 다시 시도하기 전에 OAuth 애플리케이션을 다시 불러오세요.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "이 OAuth 요청의 클라이언트 또는 리디렉션 URI가 올바르지 않습니다.",
  "error.fallback.unableToAuthorizeThisIntegration":
    "이 통합을 승인할 수 없습니다.",
  "error.fallback.unableToCancelImport": "가져오기를 취소할 수 없습니다.",
  "error.fallback.unableToCreateAPIKey": "API 키를 만들 수 없습니다.",
  "error.fallback.unableToDeleteOAuthApplication":
    "OAuth 애플리케이션을 삭제할 수 없습니다.",
  "error.fallback.unableToLoadAPIKeys": "API 키를 불러올 수 없습니다.",
  "error.fallback.unableToLoadOAuthApplications":
    "OAuth 애플리케이션을 불러올 수 없습니다.",
  "error.fallback.unableToRevokeAPIKey": "API 키를 폐기할 수 없습니다.",
  "error.fallback.unableToSaveOAuthApplication":
    "OAuth 애플리케이션을 저장할 수 없습니다.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "다른 검색이 실행 중입니다. 이 검색을 시작하기 전에 끝날 때까지 기다리거나 취소하세요.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "다운로드 아티팩트 리디렉션 반복 한도를 모두 사용했습니다.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "다운로드 아티팩트가 리디렉션 한도를 초과했습니다.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "다운로드 아티팩트 리디렉션이 순환했습니다.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "다운로드 아티팩트 리디렉션은 HTTP(S) 또는 magnet URL을 사용해야 합니다.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "아티팩트 다운로드를 지원하지 않습니다. 연결된 인덱서 아티팩트 리졸버가 없습니다.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "자동 검색에는 타이틀이 필요합니다.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "자동 검색에는 타이틀이 필요하며 찾는 항목을 선택할 수 없습니다.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "대역폭 제한은 0 이상이어야 합니다.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "표준 다운로드 제출에는 다운로드 ID가 필요합니다.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED": "클라이언트 ID가 필요합니다.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "이 다운로드 클라이언트 유형은 연결 테스트를 지원하지 않습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "다운로드 아티팩트 리디렉션 위치가 올바르지 않습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "다운로드 아티팩트 리디렉션에 위치가 없습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "릴리스에 가져올 다운로드 아티팩트가 없습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "다운로드 URL을 해석했지만 결과가 NZB, magnet URI, 토렌트 파일 중 어느 것도 아닙니다.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "다운로드 아티팩트 URL이 올바르지 않습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "다운로드 클라이언트에 올바른 기본 URL이 없습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "다운로드 클라이언트 구성 JSON이 올바르지 않습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "다운로드 클라이언트 구성을 찾을 수 없습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd에는 API 키 또는 사용자 이름과 비밀번호가 필요합니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED":
    "다운로드 클라이언트가 비활성화되어 있습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "구성에서 기본 URL을 계산할 수 없습니다. 호스트가 필요합니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "다운로드 클라이언트 항목을 찾을 수 없습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND":
    "다운로드 클라이언트를 찾을 수 없습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "이 유형으로 구성된 다운로드 클라이언트가 없습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "이 다운로드 클라이언트 유형은 지원되지 않습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "다운로드 클라이언트가 없거나 비활성화되어 있습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "다운로드 클라이언트 구성 필드를 하나 이상 입력해야 합니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "URL에 자격 증명을 포함할 수 없습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "URL에 호스트가 있어야 합니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID":
    "URL이 올바르지 않습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "URL은 http 또는 https를 사용해야 합니다.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "HTTP 다운로더에는 절대 경로의 다운로드 디렉터리가 필요합니다.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "다운로드 디렉터리가 디렉터리가 아닙니다.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "다운로드 디렉터리에 쓸 수 없습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "HTTP 다운로더에는 다운로드 디렉터리가 필요합니다.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "다운로드 디렉터리에 접근할 수 없습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE":
    "다운로드를 일시 중지할 수 없습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE":
    "다운로드를 재개할 수 없습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "프록시된 다운로드 URL이 할당된 인덱서 출처와 일치하지 않습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "할당된 다운로드 클라이언트 프록시가 비활성화되어 있습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND":
    "다운로드 프록시를 찾을 수 없습니다.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "선택한 다운로드 클라이언트를 더 이상 사용할 수 없습니다. 라우팅을 새로고침하고 다시 시도하세요.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "다운로드 소스는 NZB URL이어야 합니다.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "다운로드를 대기열에 넣으려면 소스 힌트가 필요합니다.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "다운로드 제출을 찾을 수 없습니다.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID":
    "에피소드 값이 올바르지 않습니다.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "다운로드 아티팩트 리디렉션은 HTTP(S) URL을 사용해야 합니다.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "이 다운로드는 이미 HTTP 다운로더에 제출되었습니다.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND":
    "HTTP 다운로드를 찾을 수 없습니다.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "HTTP 다운로더 대기열에 쓸 수 없습니다.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "HTTP 다운로더 대기열을 검사할 수 없습니다.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "HTTP 다운로더 설정이 허용 범위를 벗어났습니다.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "지원되지 않는 ID 검색 유형입니다.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "인덱서 아티팩트 소스가 필요합니다.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "인덱서 기본 URL이 올바르지 않습니다.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "인덱서 기능을 새로 고치려면 기본 URL이 필요합니다.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "인덱서 caps 새로고침에 할당된 프록시가 전달되지 않아 직접 전송을 거부합니다.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "인덱서 설정이 올바르지 않습니다.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND":
    "인덱서 구성을 찾을 수 없습니다.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "인덱서 오류 커서가 올바르지 않습니다.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "인덱서 매핑이 변경되었습니다. 라우팅을 새로고침하고 다시 시도하세요.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND": "인덱서를 찾을 수 없습니다.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "이 인덱서 제공자는 지원되지 않습니다.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "이 인덱서의 프록시가 비활성화되어 있습니다.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND":
    "인덱서 프록시를 찾을 수 없습니다.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "인덱서가 다른 항목을 반환해 제출을 거부합니다.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "인덱서가 다른 페이지를 반환해 제출을 거부합니다.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "인덱서 라우팅을 사용할 수 없습니다.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "검증 중에 인덱서 설정이 변경되었습니다. 다시 불러온 뒤 다시 시도하세요.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "인덱서 구성 필드를 하나 이상 입력해야 합니다.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "magnet에는 토렌트 프로토콜이 필요합니다.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "수명 주기 검색 디스패치에는 수락된 수신 의도가 필요합니다.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "수명 주기 검색 디스패치에는 미리 할당된 작업 실행 ID가 필요합니다.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "매칭된 타이틀을 찾을 수 없습니다.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "해당 에피소드가 일시 중지되었거나 이미 다운로드 중입니다. 일시 중지된 수집을 재개하거나 다운로드가 끝날 때까지 기다리세요.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "라우팅에서 허용하는 활성화된 호환 다운로드 클라이언트가 없습니다.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "NZBGet 작업 ID가 올바르지 않습니다.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "NZBGet의 KeepHistory 설정이 0이라 완료된 다운로드가 Scryer가 가져오기 전에 제거됩니다. NZBGet에서 KeepHistory를 1 이상으로 설정하세요.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet이 이 요청 시그니처를 지원하지 않습니다.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "NZBGet 대기열 ID가 올바르지 않습니다.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "이 NZBGet 버전은 너무 오래되었습니다. Scryer에는 NZBGet 12.0 이상이 필요합니다.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "해석된 NZB 아티팩트가 크기 제한을 초과합니다.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "NZB 다운로드 데이터의 압축 형식이 지원되지 않습니다. 일반, gzip, zlib, zstd NZB만 준비할 수 있습니다.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "압축된 NZB 데이터를 압축 해제할 수 없습니다.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "NZB 다운로드 데이터가 XML 형식이 아닙니다.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "NZB 다운로드 데이터의 루트 요소는 <nzb>여야 합니다.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED":
    "NZB XML 텍스트를 디코딩하지 못했습니다.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "NZB 다운로드 데이터의 루트 요소 밖에 내용이 있습니다.",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "NZB 다운로드 데이터가 올바른 XML이 아닙니다. 파일이 예기치 않게 끝났습니다.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "출력 이름이 일반 파일 이름이 아닙니다.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "작업 ID와 대체 비밀번호가 필요합니다.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "이 릴리스에 포함된 콘텐츠의 수집이 일시 중지되었습니다. 검색하기 전에 재개하세요.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "이 검색이 대기하는 동안 수집이 일시 중지되었습니다. 검색하기 전에 재개하세요.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr가 구성된 자격 증명을 거부했습니다.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID":
    "Prowlarr 구성이 올바르지 않습니다.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Prowlarr 상위 구성은 관리 전용입니다. 동기화된 하위 인덱서로 검색하세요.",
  "httpRelease.refusal.detailsUnavailable":
    "이 릴리스의 세부 정보를 더 이상 사용할 수 없습니다. 받으려면 다시 검색하세요.",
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
  "httpRelease.refusal.noAudioResource":
    "필요한 오디오 언어를 충족하는 미디어 리소스가 없습니다.",
  "httpRelease.refusal.unsupportedAuth":
    "이 리소스에는 HTTP 다운로더가 제공할 수 없는 제공자 로그인이 필요합니다.",
  "httpRelease.refusal.unknownContainer":
    "다운로드한 데이터를 지원되는 비디오 컨테이너로 식별할 수 없습니다. 부분 파일은 보존되었습니다.",
  "httpRelease.refusal.destinationExists":
    "대상이 이미 있습니다. 기존 파일은 그대로 두었습니다.",
  "httpRelease.refusal.publicationFailed":
    "이 파일 시스템에서 다운로드를 안전하게 게시할 수 없습니다. 부분 파일은 보존되었습니다.",
  "httpRelease.refusal.recoveryUnverified":
    "기존 출력이 이 다운로드와 일치하는지 확인할 수 없습니다. 검사할 수 있도록 보존했습니다.",
  "palette.title": "색상 팔레트",
  "palette.description": "모든 기기에서 사용할 계정의 테마를 선택하세요.",
  "palette.scryerDefault": "Scryer 기본",
  "palette.slate": "슬레이트",
  "palette.ocean": "오션",
  "palette.forest": "포레스트",
  "palette.plum": "플럼",
  "palette.ember": "엠버",
  "palette.graphite": "그래파이트",
  "palette.papyrus": "파피루스",
  "palette.terminal": "터미널",
  "palette.arctic": "북극",
  "palette.highContrast": "고대비",
  "palette.dune": "사구",
  "palette.sequoia": "세쿼이아",
  "palette.dusk": "황혼",
  "palette.lagoon": "라군",
  "palette.psychosis": "사이코시스",
  "palette.neon": "네온",
  "palette.reactor": "리액터",
  "palette.acid": "애시드",
  "palette.synthwave": "신스웨이브",
  "palette.style": "스타일",
  "palette.styleStandard": "표준",
  "palette.styleSquare": "사각형",
  "palette.styleGlass": "글래스",
  "palette.choose": "색상 팔레트 선택",
  "palette.saveFailed":
    "테마를 저장하지 못했습니다. 이전 선택으로 되돌렸습니다.",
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
  "queue.attention.importWaitsForOther":
    "같은 클라이언트 작업의 다른 가져오기가 아직 끝나지 않았습니다. 끝나면 이 가져오기가 자동으로 시작됩니다.",
  "titleDelete.refusal.recycle":
    "제목은 삭제되었지만 일부 휴지통 항목을 영구 삭제하지 못했습니다.",
  "titleDelete.refusal.retry":
    "카탈로그 정리에 실패했습니다. 새 미리보기를 받은 후 다시 시도하세요.",
  "titleDelete.refusal.recycleBinChanged":
    "휴지통이 켜지거나 꺼졌습니다. 미리보기를 다시 확인한 후 확인하세요.",
  "titleDelete.refusal.recycleBinDisabled":
    "휴지통이 꺼져 있어 아무것도 삭제되지 않았습니다. 미리보기를 다시 확인하세요.",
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
  "settings.downloadClientInfinidyskApiKeyHelp":
    "InfiniDysk의 설정 → 다운로드 클라이언트에서 호스트, 포트, API 키를 복사하세요. Scryer는 InfiniDysk의 완료 폴더와 마운트를 같은 경로로 보거나 경로 매핑을 통해 볼 수 있어야 합니다. InfiniDysk에서 작업을 제거해도 마운트의 파일은 삭제되지 않습니다.",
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
  "httpRelease.refusal.diskFull":
    "파일을 다운로드하는 동안 디스크 공간이 부족해졌습니다.",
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
  "error.reason.DOWNLOAD_FAILURE_STALLED":
    "이 토렌트가 멈췄습니다. 설정된 시간 동안 다운로드가 진행되지 않았습니다.",
  "error.reason.DOWNLOAD_FAILURE_STALLED_ENTRY_KEPT":
    "이 토렌트는 다운로드가 멈춰 완료되지 않았습니다. 시딩 프로필이 제거하지 않도록 설정되어 있거나 클라이언트가 비공개로 보고하므로, 일부만 받은 데이터와 함께 다운로드 클라이언트에 남습니다. 더 이상 필요하지 않으면 클라이언트에서 직접 제거하세요.",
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
  "settings.publicUrlBindPending": "다시 시작한 후의 수신 주소",
  "settings.networkGroupTitle": "네트워크",
  "settings.networkTitle": "Scryer에 접속할 수 있는 대상",
  "settings.networkHelp":
    "이 컴퓨터에서만 Scryer를 열 수 있게 할지, 네트워크의 다른 컴퓨터에서도 열 수 있게 할지 선택하세요. 변경 사항은 Scryer를 다시 시작한 후 적용됩니다.",
  "settings.networkAdvanced": "고급",
  "settings.networkCustom": "이 컴퓨터의 특정 주소",
  "settings.networkCustomLabel": "IP 주소",
  "settings.networkCustomHelp":
    "네트워크상의 주소처럼 이 컴퓨터에 속한 IP 주소를 입력하세요. Scryer는 현재 포트를 그대로 사용합니다.",
  "settings.networkPinnedEnvironment":
    "Scryer 실행 구성의 SCRYER_BIND가 이 설정을 재정의하므로 이 컨트롤은 비활성화되어 있습니다. cargo xtask serve로 시작한 개발 실행에서는 자동으로 설정됩니다. 실행 구성에서 주소를 변경하고 Scryer를 다시 시작하거나, 재정의를 제거하여 여기서 관리하세요.",
  "settings.networkPinnedContainer":
    "네트워크 접근은 컨테이너가 게시하는 포트로 결정되므로 여기서 변경할 수 없습니다.",
  "settings.networkClear": "기본값 사용",
  "settings.networkSaved": "네트워크 접근 설정을 저장했습니다.",
  "settings.networkLoadError": "네트워크 접근 설정을 불러올 수 없습니다.",
  "settings.networkSaveError": "네트워크 접근 설정을 저장할 수 없습니다.",
  "settings.networkPendingSource": "다시 시작 후",
  "settings.networkRestartPending":
    "Scryer는 다시 시작한 후 {{address}}에서 수신합니다.",
  "settings.networkRestartNow": "지금 다시 시작",
  "settings.networkRestarting": "Scryer를 다시 시작하는 중…",
  "settings.networkRestartUnreachable":
    "Scryer가 45초 동안 응답하지 않았습니다. 접속 대상을 변경했다면 새 주소({{address}})에서 여세요. 아니면 서버 출력을 확인하세요.",
  "settings.networkRestartFailed": "Scryer를 다시 시작할 수 없습니다.",
  "settings.networkFallbackTitle":
    "Scryer가 구성된 주소 대신 {{address}}에서 수신하고 있습니다.",
  "settings.networkFallback.unbindable":
    "Scryer가 {{address}}을(를) 사용할 수 없어 이 컴퓨터에서만 접속할 수 있는 상태로 유지했습니다. 주소가 이 컴퓨터에 속하는지 확인한 후 다시 선택하세요.",
  "settings.networkFallback.storedInvalid":
    "저장된 네트워크 주소가 올바르지 않아 Scryer가 기본값을 사용했습니다. 다시 선택하여 바꾸세요.",
  "settings.networkFallback.storedUnreadable":
    "저장된 네트워크 주소를 읽을 수 없어 Scryer가 기본값을 사용했습니다. 다시 선택하여 바꾸세요.",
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
  "settings.pluginSettings": "플러그인 설정",
  "settings.pluginSettingsLoadFailed": "플러그인 설정을 불러오지 못했습니다.",
  "settings.pluginSettingsLoading": "플러그인 설정을 불러오는 중…",
  "settings.additionalArchivePasswords": "추가 비밀번호",
  "settings.additionalArchivePasswordsHelp":
    "한 줄에 비밀번호 하나씩 입력하세요. 압축 파일에 비밀번호가 필요할 때만 시도합니다.",
  "settings.pluginSecretSaved":
    "저장된 값이 있습니다. 새 값을 입력하거나 지우세요.",
  "settings.showEnteredPasswords": "입력한 비밀번호 표시",
  "settings.hideEnteredPasswords": "입력한 비밀번호 숨기기",
  "settings.pluginSettingsSaveFailed": "플러그인 설정을 저장하지 못했습니다.",
  "settings.regoValidationUnavailable":
    "검증을 사용할 수 없습니다. 연결을 확인하고 다시 저장해 보세요.",
  "settings.regoValidationFailed":
    "규칙 검증에 실패했습니다. 오류를 표시합니다.",
  "settings.regoFileAvailability":
    "미디어 정보가 있는 가져온 파일을 평가할 때만 사용할 수 있습니다. 릴리스 검색 중에는 input.file이 null이므로 필드를 읽기 전에 확인하세요.",
  "settings.regoExtraAvailability":
    "인덱서가 제공하는 속성입니다. 키는 인덱서마다 다르며 자동 제안되지 않습니다.",
  "settings.regoSnippetLabel": "스니펫",
  "settings.regoHelper.blockScore":
    "표준 차단 감점(-10000)을 반환합니다. 다른 점수 항목이 이 감점을 상쇄할 수 있습니다.",
  "settings.regoHelper.sizeGib": "바이트 수를 기비바이트(GiB)로 변환합니다.",
  "settings.regoHelper.langMatches":
    "언어 코드를 다른 코드나 지원되는 언어 별칭과 비교합니다.",
  "settings.regoHelper.normalizeSource":
    "webdl을 WEB-DL로 바꾸는 것처럼 소스 레이블을 정규화합니다.",
  "settings.regoHelper.normalizeCodec":
    "x265를 H.265로 바꾸는 것처럼 코덱 레이블을 정규화합니다.",
  "settings.regoHelper.lower": "문자열을 소문자로 변환합니다.",
  "settings.regoHelper.upper": "문자열을 대문자로 변환합니다.",
  "settings.regoHelper.count":
    "배열, 집합 또는 객체의 항목 수나 문자열의 문자 수를 셉니다.",
  "settings.regoHelper.objectGet":
    "객체 키를 읽고, 없으면 기본값을 반환합니다. 요청 및 수명 주기 규칙에서는 이름 있는 입력 사실을 사용하세요.",
  "settings.regoHelper.startsWith": "문자열이 접두사로 시작하는지 반환합니다.",
  "settings.regoSnippet.scoreEntry":
    "릴리스 조건이 일치하면 이름 있는 점수 조정을 추가합니다.",
  "settings.regoSnippet.tagScore":
    "타이틀 태그에 대한 점수 조정을 추가합니다. 태그와 점수 자리 표시자를 바꾸세요.",
  "settings.regoSnippet.nullableField":
    "릴리스 그룹 이름을 소문자로 비교하기 전에 릴리스 그룹이 있는지 확인합니다.",
  "settings.regoSnippet.denyRequest":
    "성인 콘텐츠 사실이 참이면 요청을 거부합니다.",
  "settings.regoSnippet.manualRequest":
    "최근 승인 수가 임곗값에 도달하면 수동 검토를 요구합니다.",
  "settings.regoHelper.daysSince":
    "RFC3339 타임스탬프와 평가 시각 사이의 일수(정수)입니다. 수명 주기 규칙 전용입니다.",
  "settings.regoSnippet.unmonitorTagged":
    "태그가 있는 대상의 모니터링을 해제합니다.",
  "settings.regoSnippet.tagAfterDays":
    "지정한 일수보다 오래전에 추가된 대상에 태그를 지정합니다.",
  "settings.regoSnippet.setProfile":
    "용량이 큰 타이틀을 지정한 품질 프로필로 옮깁니다.",
  "settings.trustedProxiesTitle": "요청 제한용 신뢰할 수 있는 프록시",
  "settings.trustedProxiesHelp":
    "요청 제한을 위해 클라이언트를 식별할 때 이 프록시 주소에서 온 X-Forwarded-For만 신뢰합니다. 로그인 규칙, 로컬 접근, 요청 제한 예외는 바뀌지 않습니다. 변경 사항은 즉시 적용됩니다.",
  "settings.trustedProxiesAddresses":
    "IPv4, IPv6 또는 CIDR 주소(한 줄에 하나씩 또는 쉼표로 구분)",
  "settings.trustedProxiesEmptyHelp":
    "빈 목록을 저장하면 어떤 프록시도 신뢰하지 않습니다. 저장된 설정은 SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS보다 우선합니다.",
  "settings.trustedProxiesSavedSource": "출처: 저장된 설정",
  "settings.trustedProxiesEnvironmentSource":
    "출처: 환경 변수(기본값은 신뢰할 수 있는 프록시 없음)",
  "settings.trustedProxiesReset": "환경 변수/기본값 사용",
  "settings.trustedProxiesSaved": "신뢰할 수 있는 프록시 정책을 적용했습니다.",
  "settings.trustedProxiesLoadError":
    "신뢰할 수 있는 프록시 설정을 불러올 수 없습니다.",
  "settings.trustedProxiesSaveError":
    "신뢰할 수 있는 프록시 설정을 저장할 수 없습니다.",
  "mediaInfo.discIntactImport":
    "디스크 이미지는 하나의 파일로 가져옵니다. 에피소드로 쓰려면 각 디스크 타이틀을 명시적으로 매핑하세요.",
  "mediaInfo.dvdNavigation.DYNAMIC_NAVIGATION":
    "디스크의 명령이 이 타이틀의 재생 내용을 정하므로 내용을 알 수 없습니다.",
  "mediaInfo.dvdNavigation.PROGRAM_CHAINS_NOT_LINKED":
    "이 타이틀의 파트가 디스크에 나열된 순서대로 연결되어 있지 않아 재생 순서를 알 수 없습니다.",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_REVISITED":
    "이 타이틀은 이미 지나간 파트로 되돌아가므로 재생 순서를 알 수 없습니다.",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_LOOP":
    "이 타이틀의 마지막 파트가 타이틀 안으로 다시 연결되어 끝이 분명하지 않습니다.",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_ANGLES":
    "이 타이틀에는 여러 파트와 여러 카메라 앵글이 있어 재생 순서를 알 수 없습니다.",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_STREAMS_DIFFER":
    "이 타이틀의 파트마다 트랙이나 자막 색상이 달라 하나의 타이틀로 읽을 수 없습니다.",
  "mediaInfo.dvdNavigation.INTERACTIVE_PROGRAM_CHAIN":
    "이 타이틀은 정지 화면에서 멈추거나 순서대로 재생되지 않습니다.",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_COMMANDS":
    "디스크의 명령에 따라 이 타이틀의 재생 내용이 달라질 수 있습니다.",
  "mediaInfo.dvdNavigation.INTERLEAVED_ANGLES":
    "이 타이틀의 카메라 앵글이 서로 섞여 기록되어 있어 구분할 수 없습니다.",
  "mediaInfo.dvdNavigation.CELL_NAVIGATION":
    "이 타이틀의 일부가 정지 화면에서 멈추거나 디스크의 명령을 실행합니다.",
  "mediaInfo.discReviewRequired": "디스크 분석 검토 필요",
  "mediaInfo.discImportMovie": "영화 가져오기",
  "mediaInfo.discSkip": "건너뛰기(할당 안 함)",
  "mediaInfo.discAutomaticChoice": "자동으로 가장 긴 타이틀",
  "mediaInfo.discFolderImport":
    "이 Blu-ray 폴더에서 어느 타이틀이 본편인지 선택하세요. 그 타이틀만 가져옵니다.",
  "mediaInfo.discFolderTranscodingOff":
    "이 서버에서는 트랜스코딩을 사용할 수 없어 여기서 디스크 타이틀을 고를 수 없습니다.",
  "mediaInfo.discFolderHeld":
    "자동 가져오기가 이 디스크를 보류했습니다: {{reason}}",
  "mediaInfo.discFolderAutomatic": "자동 선택",
  "mediaInfo.discFolderListedTitles":
    "디스크의 타이틀 {{total}}개 중 영화 본편이 될 만큼 긴 것은 {{count}}개입니다. 나머지는 표시되지 않습니다.",
  "mediaInfo.discFolderListedTitles.one":
    "디스크의 타이틀 {{total}}개 중 영화 본편이 될 만큼 긴 것은 {{count}}개입니다. 나머지는 표시되지 않습니다.",
  "mediaInfo.discFolderTitleFacts":
    "챕터 {{chapters}} · 클립 {{clips}} · 앵글 {{angles}}",
  "mediaInfo.discFolderAudio": "오디오: {{tracks}}",
  "mediaInfo.discFolderSubtitles": "자막: {{languages}}",
  "mediaInfo.discFolderDolbyVision": "Dolby Vision",
  "mediaInfo.discFolderSameClips": "{{titles}}과(와) 같은 클립을 재생합니다",
  "mediaInfo.discFolderFullestStreams":
    "가장 완전한 스트림 목록, 자동 가져오기가 복사함",
  "mediaInfo.discAudioOtherCodec": "기타 코덱",
  "mediaInfo.discAudioLayout.MONO": "모노",
  "mediaInfo.discAudioLayout.STEREO": "스테레오",
  "mediaInfo.discAudioLayout.MULTI_CHANNEL": "멀티채널",
  "mediaInfo.discAudioLayout.STEREO_AND_MULTI_CHANNEL": "스테레오 + 멀티채널",
  "mediaInfo.discNoTitles":
    "지원되는 디스크 타이틀을 찾지 못했습니다. 소스는 그대로 남아 있습니다.",
  "scoring.mandatoryRejection": "필수 조건 미충족",
  "scoring.finalScoreRejection": "최종 점수 기준 미달",
  "settings.refFnBlockScore":
    "다른 점수로 상쇄할 수 있는 -10000점 감점을 반환합니다",
  "settings.refFnSizeGib":
    "바이트를 GiB로 변환합니다(예: scryer.size_gib(input.release.size_bytes) > 50)",
  "settings.refFnLangMatches":
    '별칭을 포함해 ISO 639-3 코드를 비교합니다(예: scryer.lang_matches("jpn", "ja")는 true)',
  "settings.refFnNormalizeSource":
    '소스 이름을 정규화합니다(예: "webdl"은 "WEB-DL"이 됨)',
  "settings.refFnNormalizeCodec":
    '코덱 이름을 정규화합니다(예: "h264"는 "H.264"가 됨)',
  "settings.refSectionSandbox": "샌드박스 및 제한",
  "settings.refSandboxIntro":
    "모든 사용자 규칙은 샌드박스 Rego 평가기 안에서 다음 제한과 함께 실행됩니다:",
  "settings.refSandboxNoIO":
    "네트워크 및 파일 시스템 접근 불가 — 규칙은 HTTP 요청, 파일 읽기 등 어떤 I/O도 수행할 수 없습니다. http.send 같은 표준 OPA 기본 제공 함수는 사용할 수 없습니다.",
  "settings.refSandboxPkgIsolation":
    "패키지 격리 — 각 규칙은 자동으로 자체 패키지 네임스페이스에 배치되며 다른 규칙을 수정할 수 없습니다. 기준 규칙이 아닌 규칙은 data.scryer.rules.user.<id>로 다른 규칙의 출력을 읽을 수 있습니다.",
  "settings.refSandboxReadOnly":
    "읽기 전용 입력 — 규칙은 input 문서를 읽기만 할 수 있습니다. 애플리케이션 상태를 수정하거나 평가 사이에 데이터를 유지할 수 없습니다.",
  "settings.refSandboxOutputRestricted":
    "score_entry로 출력 제한 — 각 규칙에서 score_entry 맵만 추출됩니다. 다른 정의나 할당은 무시됩니다.",
  "settings.refSandboxIntegerOnly":
    "정수 점수 변화량만 허용 — score_entry의 값은 i32 범위의 정수여야 합니다. 실수는 검증 단계에서 거부됩니다(변환하려면 round()나 ceil()을 사용하세요).",
  "settings.refSandboxValidation":
    "저장 전 검증 — 규칙은 저장하기 전에 컴파일되고 합성 입력으로 시험 실행됩니다. 올바르지 않은 규칙은 거부됩니다.",
  "settings.refSandboxErrorIsolation":
    "오류 격리 — 규칙 하나가 실행 중 실패해도 나머지 규칙은 정상적으로 평가됩니다. 스코어링 중 실패하면 로그에 기록되고 해당 규칙은 0점을 기여합니다. 다운로드 후 가져오기 검사에서 규칙이 실패하면 가져오기가 검토 대기 상태가 됩니다.",
  "settings.refSectionOutput": "규칙 출력 형식",
  "settings.refOutputIntro":
    "규칙은 문자열 키(점수 코드)를 정숫값(점수 변화량)에 대응시키는 맵을 반환하는 score_entry 규칙을 정의해야 합니다. 양수 값은 릴리스를 우대하고 음수 값은 감점하며, scryer.block_score()는 상쇄 가능한 -10000 감점을 기여합니다. 적격 여부는 모든 기여를 합산한 후 결정되며, 필수 프로필 요구 사항은 계속 차단 조건으로 작동합니다. input.file은 다운로드 후 평가 전까지 null이므로 파일 기반 규칙은 다운로드 전에는 자연스럽게 아무 작업도 하지 않습니다.",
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
  "series.interactiveSearchSeason": "시즌 검색",
  "help.seasonInteractiveSearchTooltip":
    "이 시즌 전체를 지금 검색하고 대기열에 넣을 릴리스를 선택합니다.",
  "label.refresh": "새로고침",
  "label.loadMore": "더 불러오기",
  "label.refreshing": "새로고침 중…",
  "label.retry": "다시 시도",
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
  "label.account": "계정",
  "label.actions": "동작",
  "label.advanced": "고급",
  "label.custom": "사용자 지정",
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
  "label.discard": "변경 사항 취소",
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
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK":
    "카탈로그 필터 항목은 비워 둘 수 없습니다.",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "최소 평점을 0~10 사이로 선택하세요.",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID":
    "올바른 카탈로그 태그를 선택하세요.",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID":
    "최소 연도는 최대 연도보다 클 수 없습니다.",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED": "구성 키를 입력하세요.",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID":
    "올바른 유한한 숫자를 입력하세요.",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS":
    "구성 값은 정확히 하나만 입력하세요.",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE":
    "구성 값이 허용 범위를 벗어났습니다.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED":
    "실행할 사용자 지정 작업을 선택하세요.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "사용자 지정 작업 식별자는 사용자 지정 작업에만 사용할 수 있습니다.",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "지원되는 미디어 유형을 선택하세요.",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK":
    "추천 필터 항목은 비워 둘 수 없습니다.",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "섹션당 결과 수를 올바르게 선택하세요.",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK":
    "열 추천 섹션을 선택하세요.",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "최소 평점을 0~10 사이로 선택하세요.",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "지원되는 추천 화면을 선택하세요.",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "최소 연도는 최대 연도보다 클 수 없습니다.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND":
    "다운로드 클라이언트를 찾을 수 없습니다.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "선택한 다운로드 클라이언트의 제공자 유형이 다릅니다.",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID":
    "다운로드 식별자가 올바르지 않습니다.",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "지원되는 타이틀 기록 이벤트 유형을 선택하세요.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "요청마다 고유한 멱등성 키가 있어야 합니다.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED": "멱등성 키가 필요합니다.",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "선택한 라이브러리의 미디어 유형이 다릅니다.",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "각 소스 루트는 한 번만 매핑할 수 있습니다.",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "매핑의 미디어 유형이 호환되지 않습니다.",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "계속하기 전에 모든 소스 루트를 매핑하세요.",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED":
    "소스를 연결하거나 매핑을 추가하세요.",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "매핑하기 전에 다시 연결하여 소스 루트를 찾으세요.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "소스 매핑에는 소스 키와 유형이 필요합니다.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "매핑이 연결된 소스와 일치하지 않습니다.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "매핑이 선택하지 않은 소스를 가리킵니다.",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "Prowlarr 소스를 하나만 선택하세요.",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "선택한 라이브러리에 속한 루트를 선택하세요.",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "계속하기 전에 소스 탐색이 끝날 때까지 기다리세요.",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "Arr 또는 Prowlarr 소스를 하나 이상 연결하세요.",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "Arr 인스턴스 기본 URL을 입력하세요.",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "인덱서 오류 수를 1~100 사이로 선택하세요.",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "계속하려면 대화형 세션으로 로그인하세요.",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "시리즈 또는 애니메이션 목록의 에피소드 정책을 하나 선택하세요.",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "올바른 표준 제외 항목을 선택하세요.",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "제외할 목록을 선택하세요.",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED":
    "이 목록 필터의 미디어 유형을 선택하세요.",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED":
    "지원되는 원어를 선택하세요.",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC":
    "여기서는 공개 목록만 팔로우할 수 있습니다.",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "최소 평점 필터 수를 줄이세요.",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "소스 척도 범위 안에서 최소 평점을 선택하세요.",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "평점 필터의 척도를 선택하세요.",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "지원되는 평점 소스를 선택하세요.",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED":
    "평점 필터의 값을 입력하세요.",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "대상 경로와 루트 중 하나만 선택하세요.",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "타이틀 또는 라이브러리 루트 중 하나를 선택하세요.",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "이 로그인 방식에 일관된 MFA 요구 사항을 선택하세요.",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "Jellyfin 로그인의 MFA 요구 사항을 선택하세요.",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND":
    "수명 주기 규칙을 찾을 수 없습니다.",
  "error.reason.INTERFACE_METADATA_DATE_INVALID":
    "올바른 메타데이터 날짜를 입력하세요.",
  "error.reason.INTERFACE_METADATA_ID_INVALID":
    "올바른 메타데이터 식별자를 입력하세요.",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND":
    "알림 채널을 찾을 수 없습니다.",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "지원되는 프록시 프로토콜을 선택하세요.",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "지원되는 프록시 제공자를 선택하세요.",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID":
    "요청 시간 제한은 양수여야 합니다.",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "품질 프로필 식별자를 입력하세요.",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "품질 프로필 이름을 입력하세요.",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "팩의 최소 누락 에피소드 수는 1 이상으로 입력하세요.",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "다중 시즌 팩의 비율은 0~100 사이로 입력하세요.",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "품질 티어를 하나 이상 추가하세요.",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "올바른 품질 프로필 값을 입력하세요.",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "릴리스 추가 데이터는 JSON 객체여야 합니다.",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "시즌과 에피소드를 모두 선택하세요.",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "시리즈 영화 검색에는 시즌이나 에피소드를 포함할 수 없습니다.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "이 검색은 자유 텍스트가 아니라 타이틀을 받습니다. 자유 텍스트 검색은 수동 검색으로 실행하세요.",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "릴리스를 검색할 타이틀을 선택하세요.",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "임대 기간과 무제한 임대 중 하나만 선택하세요.",
  "error.reason.INTERFACE_RESERVED_TAG":
    "예약된 태그는 타이틀 옵션에서 변경하세요.",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED":
    "복원은 설정이 완료되기 전에만 사용할 수 있습니다.",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE":
    "이 설치에서는 복원을 사용할 수 없습니다.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "계속하기 전에 복원 번들을 다시 검사하세요.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID":
    "업로드한 복원 번들이 올바르지 않습니다.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "복원 업로드를 찾을 수 없습니다. 번들을 다시 검사하세요.",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED": "루트 폴더를 선택하세요.",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "에피소드 또는 시즌 제외의 대상을 선택하세요.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "저장된 규칙과 저장되지 않은 매처 중 하나만 선택하세요.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "저장된 규칙을 선택하거나 작업이 포함된 초안을 입력하세요.",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "타이틀과 라이브러리 중 하나만 선택하세요.",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED":
    "미리 볼 타이틀 또는 라이브러리를 선택하세요.",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "이 매처를 미리 보려면 규칙 소스를 입력하세요.",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "대상을 선택할 때는 라이브러리를 선택하지 말고 타이틀을 선택하세요.",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "인라인 셸 스크립트 실행에 동의하세요.",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND": "스크립트를 찾을 수 없습니다.",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "스크립트 경로는 절대 경로여야 합니다.",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED":
    "스크립트 파일 경로를 입력하세요.",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "이 일정에 필요한 필드를 모두 입력하세요.",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "다른 트리거를 사용하려면 새 스크립트를 만드세요.",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "지원되는 후처리 스크립트 유형을 선택하세요.",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "자막 파일을 삭제하기 전에 미리 보고 확인하세요.",
  "error.reason.INTERFACE_TAG_NOT_FOUND": "타이틀 태그를 찾을 수 없습니다.",
  "error.reason.INTERFACE_TIMESTAMP_INVALID": "올바른 타임스탬프를 입력하세요.",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE":
    "이 설치는 요청한 업그레이드 대상이 아닙니다.",
  "error.libraryScanAlreadyRunning": "라이브러리 스캔이 이미 실행 중입니다.",
  "error.externalImportSessionGone":
    "이 가져오기 세션이 만료되었습니다. 계속하려면 다시 연결하세요.",
  "error.tagAlreadyExists": "같은 이름의 태그가 이미 있습니다.",
  "error.ruleTargetsPerson":
    "규칙에서 요청자 필드를 사용하려면 권한 관리 권한이 필요합니다.",
  "error.rulePackUpToDate": "이 규칙 팩은 이미 최신 상태입니다.",
  "error.lifecycleArmCountMismatch":
    "후보 수가 변경되었습니다. 현재 수를 다시 검토하고 확인하세요.",
  "error.mfaStepUpRequired":
    "설정 인증이 만료되었습니다. 계속하려면 인증 앱 코드를 입력하세요.",
  "error.reauthenticationRequired": "계속하려면 본인 확인을 하세요.",
  "error.rateLimited": "요청이 너무 많습니다. 잠시 후 다시 시도하세요.",
  "error.authenticationRequired": "계속하려면 로그인하세요.",
  "error.internal": "내부 서버 오류",
  "error.internalReference": "내부 서버 오류입니다. 참조 ID: {{id}}",
  "error.disconnected": "연결 끊김",
  "label.clear": "지우기",
  "label.add": "추가",
  "label.remove": "제거",
  "label.yes": "예",
  "label.no": "아니오",
  "label.filter": "필터",
  "label.filterOptions": "옵션 필터링",
  "label.noMatchingOptions": "일치하는 옵션 없음",
  "label.filters": "필터",
  "label.enabled": "활성화됨",
  "label.disabled": "비활성화됨",
  "label.createEnabled": "활성화하여 만들기",
  "label.createDisabled": "비활성화하여 만들기",
  "unit.seconds": "초",
  "unit.hours": "시간",
  "unit.days": "일",
  "label.enable": "활성화",
  "label.disable": "비활성화",
  "label.version": "버전",
  "label.type": "유형",
  "label.title": "제목",
  "label.status": "상태",
  "label.duration": "길이",
  "label.output": "출력",
  "label.testConnection": "연결 테스트",
  "external.openOn": "{{site}}에서 열기",
  "label.unknown": "알 수 없음",
  "label.multiEpisodePack": "다중 에피소드 팩",
  "label.multiEpisodePackHint":
    "이 릴리스에는 검색한 에피소드 외의 에피소드도 포함되어 있습니다.",
  "label.unchanged": "변경 없음",
  "label.deleting": "삭제 중…",
  "label.default": "기본값",
  "label.language": "언어",
  "label.movies": "영화",
  "label.series": "시리즈",
  "label.anime": "애니메이션",
  "label.unknownType": "알 수 없는 유형",
  "label.yearUnknown": "연도 미상",
  "label.noArt": "아트 없음",
  "label.none": "없음",
  "color.magenta": "마젠타",
  "color.crab": "크랩",
  "nav.dashboard": "대시보드",
  "nav.movies": "영화",
  "nav.series": "시리즈",
  "nav.anime": "애니메이션",
  "nav.discovery": "추천",
  "nav.activity": "활동",
  "nav.calendar": "캘린더",
  "nav.settings": "설정",
  "nav.library": "라이브러리",
  "nav.catalog": "카탈로그",
  "nav.import": "가져오기",
  "nav.requests": "요청",
  "requests.empty": "이 필터에 해당하는 대기 중인 요청이 없습니다.",
  "requests.emptyMine": "이 필터에 해당하는 요청이 없습니다.",
  "requests.requesterPreflightDeny": "이 요청은 거절됩니다.",
  "requests.requesterEmpty":
    "아직 요청한 항목이 없습니다. 보고 싶은 작품을 찾아 요청하세요.",
  "requests.mode.admin": "대기열",
  "requests.mode.mine": "내 요청",
  "requests.approve": "승인",
  "requests.approveTitle": "요청 승인",
  "requests.approvedQualityProfile": "승인된 품질 프로필",
  "requests.approvedMonitorType": "승인된 모니터링",
  "requests.dismiss": "거절",
  "requests.reopen": "다시 열기",
  "requests.requesterFilter.label": "요청자",
  "requests.requesterFilter.all": "모든 요청자",
  "status.requestReopened": "{{name}}의 요청을 다시 열었습니다.",
  "requests.modify": "수정",
  "requests.modifyTitle": "요청 수정",
  "requests.saveChanges": "변경 사항 저장",
  "requests.cancelRequest": "요청 취소",
  "requests.cancelRequestConfirm":
    "{{name}}의 요청이 철회됩니다. 나중에 다시 요청할 수 있습니다.",
  "requests.keepRequest": "요청 유지",
  "requests.requesters": "요청자",
  "requests.requestedQualityProfile": "요청된 품질 프로필",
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
  "nav.group.discover": "둘러보기",
  "discovery.requesterEmpty":
    "아직 둘러볼 항목이 없습니다. 볼 만한 작품을 검색해 요청하세요.",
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
  "dashboard.newImportBadge": "새로 가져옴",
  "dashboard.emptyRequests": "대기 중인 요청이 없습니다.",
  "dashboard.emptyImports": "조치가 필요한 가져오기가 없습니다.",
  "dashboard.emptyImported": "아직 가져온 항목이 없습니다.",
  "dashboard.emptyIndexers": "구성된 인덱서가 없습니다.",
  "dashboard.emptyClients": "구성된 다운로드 클라이언트가 없습니다.",
  "dashboard.emptyStorage": "구성된 루트 폴더가 없습니다.",
  "dashboard.emptyQueue": "진행 중인 다운로드가 없습니다.",
  "dashboard.columnIndexer": "인덱서",
  "dashboard.columnSearch": "검색",
  "dashboard.columnGrab": "받기",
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
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop은 이 폴더에 대해 Mac의 기본 디스크 값을 보고합니다. 실제 여유 공간은 다를 수 있습니다.",
  "dashboard.storageUnavailable": "사용량을 확인할 수 없음",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.storageLibrarySize": "이 라이브러리에 {{size}}",
  "dashboard.storageRootSize": "여기에 {{size}}",
  "dashboard.storageRingHint":
    "이 폴더는 디스크의 {{folder}}%를 차지합니다. 디스크는 {{disk}}% 찼습니다.",
  "dashboard.tagLow": "부족",
  "dashboard.tagCrit": "위험",
  "dashboard.queueCount": "{{count}}개 활성",
  "dashboard.queueCountOne": "1개 활성",
  "dashboard.columnType": "유형",
  "dashboard.requestedBy": "요청자: {{names}}",
  "dashboard.panel.stats": "한눈에 보기",
  "dashboard.panel.statsDescription":
    "라이브러리 크기와 최근 24시간의 받기 및 가져오기입니다.",
  "dashboard.panel.requestsDescription":
    "승인을 기다리는 요청이며 오래된 순으로 표시됩니다.",
  "dashboard.panel.manualImportsDescription":
    "자동으로 가져올 수 없었던 다운로드입니다.",
  "dashboard.panel.recentlyImportedDescription":
    "라이브러리에 최근 추가된 타이틀과 에피소드입니다.",
  "dashboard.panel.indexersDescription":
    "인덱서 상태, 검색, 받기 및 API 할당량입니다.",
  "dashboard.panel.downloadClientsDescription":
    "다운로드 클라이언트 상태와 실시간 활동입니다.",
  "dashboard.panel.storageDescription": "루트 폴더별 사용 공간입니다.",
  "dashboard.panel.activeQueueDescription":
    "지금 다운로드 중인 항목과 남은 시간입니다.",
  "dashboard.recycleBin": "삭제 대기 중",
  "dashboard.panel.recycleBinDescription":
    "앞으로 72시간 안에 영구 삭제될 휴지통 파일이며, 기한이 지난 항목도 포함됩니다.",
  "dashboard.recycleBinEmpty":
    "앞으로 72시간 안에 삭제될 휴지통 항목이 없습니다.",
  "dashboard.recycleBinWindow": "앞으로 72시간",
  "dashboard.recycleBinDueNow": "지금 삭제",
  "dashboard.recycleBinDueIn": "{{hours}}시간 후",
  "dashboard.panel.transcodingDescription":
    "트랜스코딩 중인 파일, 대기 중이거나 실패한 수, 온라인 워커 수를 표시합니다.",
  "dashboard.transcodingEmpty":
    "트랜스코딩 중이거나 대기 중인 항목이 없습니다.",
  "dashboard.transcodingOff": "트랜스코딩이 꺼져 있습니다.",
  "dashboard.transcodingWorkers": "온라인 워커: {{total}}개 중 {{online}}개",
  "dashboard.moreRows": "외 {{count}}개",
  "dashboard.discReading": "디스크 읽기",
  "dashboard.panel.discReadingDescription":
    "읽고 가져오는 중인 디스크, 조치가 필요한 디스크, 검사를 기다리는 디스크를 표시합니다.",
  "dashboard.discReadingEmpty": "읽거나 가져오는 중인 디스크가 없습니다.",
  "dashboard.discReadingMore": "더 많은 가져오기는 광 디스크에 있습니다.",
  "dashboard.discReadingStart": "가져오기 시작",
  "dashboard.discReadingInsert": "디스크를 다시 넣으세요",
  "dashboard.lifecycleUpcoming": "예정된 수명 주기 작업",
  "dashboard.panel.lifecycleUpcomingDescription":
    "활성화된 수명 주기 규칙이 곧 실행할 작업이며 가까운 순으로 표시됩니다. 서로 다른 작업을 따라가려면 여러 번 추가하세요.",
  "dashboard.lifecycleUpcomingEmpty":
    "예정된 작업이 있는 활성 수명 주기 규칙이 없습니다.",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "이 작업 중 하나가 예정된 활성 수명 주기 규칙이 없습니다.",
  "dashboard.lifecycleUpcomingOff":
    "이 인스턴스에서는 수명 주기 규칙이 꺼져 있어 예정된 작업이 없습니다.",
  "dashboard.lifecycleUpcomingPaused": "작업 일시 중지됨",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "이 패널이 따라갈 작업과 패널 이름을 선택하세요.",
  "dashboard.lifecycleUpcomingName": "패널 이름",
  "dashboard.lifecycleUpcomingAllActions": "모든 작업",
  "dashboard.layout.edit": "대시보드 편집",
  "dashboard.layout.editing": "대시보드 편집 중",
  "dashboard.layout.editHint":
    "패널을 끌어 이동하고, 가장자리나 모서리를 끌어 크기를 조절하세요.",
  "dashboard.layout.editHintStacked": "패널을 끌어 순서를 바꾸세요.",
  "dashboard.layout.panels": "패널",
  "dashboard.layout.reset": "기본값으로 재설정",
  "dashboard.layout.resetConfirmTitle": "대시보드를 재설정할까요?",
  "dashboard.layout.resetConfirmDescription":
    "모든 화면 크기가 기본 레이아웃으로 돌아갑니다. 저장된 배치는 제거됩니다.",
  "dashboard.layout.unsavedTitle": "저장되지 않은 대시보드 변경 사항",
  "dashboard.layout.unsavedDescription":
    "대시보드 배치를 변경하고 저장하지 않았습니다. 변경 사항을 버리고 나갈까요?",
  "dashboard.layout.trayTitle": "대시보드 패널",
  "dashboard.layout.trayDescription":
    "패널을 대시보드로 끌어 놓거나 끝에 추가하세요.",
  "dashboard.layout.placed": "대시보드에 있음",
  "dashboard.layout.addPanel": "{{name}} 추가",
  "dashboard.layout.dragPanel": "{{name}}을(를) 대시보드로 끌어 놓기",
  "dashboard.layout.movePanel": "{{name}} 이동",
  "dashboard.layout.removePanel": "{{name}} 제거",
  "dashboard.layout.configurePanel": "{{name}} 구성",
  "dashboard.layout.applyPanelSettings": "적용",
  "dashboard.layout.empty":
    "대시보드에 패널이 없습니다. 패널을 열어 추가하세요.",
  "dashboard.layout.saved": "대시보드 레이아웃을 저장했습니다.",
  "dashboard.layout.saveFailed": "대시보드 레이아웃을 저장할 수 없습니다.",
  "dashboard.layout.resetDone": "대시보드를 기본 레이아웃으로 재설정했습니다.",
  "dashboard.layout.resetFailed": "대시보드 레이아웃을 재설정할 수 없습니다.",
  "dashboard.layout.refusal.columnsOutOfRange":
    "이 레이아웃은 서버가 허용하지 않는 열 수를 사용합니다.",
  "dashboard.layout.refusal.tooManyPanels":
    "이 레이아웃의 패널 수가 서버 허용 한도를 넘습니다.",
  "dashboard.layout.refusal.panelIdInvalid":
    "이 레이아웃에 서버가 인식하지 못하는 패널이 있습니다.",
  "dashboard.layout.refusal.panelIdDuplicate":
    "이 레이아웃에 같은 패널이 두 번 배치되어 있습니다.",
  "dashboard.layout.refusal.outsideGrid":
    "이 레이아웃의 패널 하나가 그리드 밖에 있습니다.",
  "dashboard.layout.refusal.sizeInvalid":
    "이 레이아웃의 패널 하나에 너비나 높이가 없습니다.",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "이 레이아웃의 패널 하나에 서버가 저장할 수 없는 설정이 있습니다.",
  "discovery.failedToLoad": "추천을 불러오지 못했습니다",
  "discovery.featured": "주요 추천",
  "discovery.add": "추가",
  "discovery.request": "요청",
  "discovery.requested": "요청됨",
  "discovery.openFilters": "필터 열기",
  "discovery.closeFilters": "필터 닫기",
  "discovery.filters": "필터",
  "discovery.contentType": "콘텐츠 유형",
  "discovery.type.movies": "영화",
  "discovery.type.series": "시리즈",
  "discovery.type.anime": "애니메이션",
  "discovery.genres": "장르",
  "discovery.selectGenres": "장르 선택...",
  "discovery.tags": "태그",
  "discovery.selectTags": "태그 선택...",
  "discovery.emptyTitle": "아직 추천 항목이 없습니다",
  "discovery.emptyDescription":
    "동기화에 데이터가 생기면 추천 피드가 여기에 표시됩니다.",
  "discovery.clearAll": "모두 지우기",
  "discovery.releaseYear": "공개 연도",
  "discovery.studio": "스튜디오",
  "discovery.section.newOnStreaming": "스트리밍 신작",
  "discovery.section.newOnPhysical": "블루레이 신작",
  "discovery.section.streamingFavorites": "스트리밍 인기작",
  "discovery.section.rightNow": "지금 인기",
  "discovery.section.fromYourTaste": "취향 맞춤",
  "settings.profile": "프로필",
  "settings.general": "일반",
  "settings.backups": "백업",
  "settings.enableFormLogin": "로그인 사용",
  "settings.securityLoginSettings": "로그인 설정",
  "settings.securityPasswordMinLength": "최소 비밀번호 길이",
  "settings.securitySessionDuration": "로그인 유지 기간",
  "settings.securitySessionDurationInvalid":
    "세션 유지 기간은 1~365일 사이의 정수여야 합니다.",
  "settings.securityPasswordMinLengthInvalid":
    "최소 비밀번호 길이는 {{min}} 이상이어야 합니다.",
  "settings.openMediaServers": "미디어 서버 열기",
  "settings.securitySkipLocalIps": "로컬 IP는 로그인 생략",
  "settings.securitySkipLocalIpsHelp":
    "활성화하면 10.0.0.0/8, 172.16.0.0/12 또는 192.168.0.0/16에서 접속한 호출자는 로그인하지 않고 Scryer에 접근할 수 있습니다.",
  "settings.securityMcpEnabled": "MCP 서버 허용",
  "settings.securityMcpEnabledHelp":
    "코딩 에이전트가 API 키로 /mcp의 MCP를 통해 Scryer 스킬을 사용할 수 있게 합니다. 끄면 모든 MCP 요청이 거부되며, API 키는 GraphQL API에서 계속 작동합니다.",
  "settings.securityMcpEnvOverride":
    "SCRYER_MCP_ENABLED가 설정되어 있어 MCP 서버의 응답 여부를 결정합니다. 저장된 선택은 이 변수를 제거한 후 적용됩니다.",
  "settings.securityLocalTrust": "로컬 네트워크 신뢰",
  "settings.securityLocalTrustHelp":
    "관리자 모드 개방과 로컬 IP 건너뛰기는 요청이 오는 주소를 근거로 요청을 신뢰합니다. 이 설정은 그 신뢰 범위를 좁힙니다.",
  "settings.securityLocalTrustProxyWarning":
    "클라이언트 주소를 전달하지 않는 리버스 프록시 뒤에서는 안전하지 않습니다. 이 경우 모든 요청이 프록시의 로컬 주소에서 오는 것으로 보여 로그인을 건너뜁니다.",
  "settings.securityAuthlessProxyWarning":
    "로그인이 없으면 Scryer는 로컬 주소에서 오는 모든 호출을 허용합니다. 클라이언트 주소를 전달하지 않는 리버스 프록시 뒤에서는 모든 방문자가 프록시의 로컬 주소에서 오는 것으로 보여 전체 접근 권한을 얻습니다.",
  "settings.securityRestrictLocalTrustToProxies":
    "신뢰할 수 있는 프록시가 전달한 주소만 신뢰",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "켜면 목록에 있는 신뢰할 수 있는 프록시는 로컬 클라이언트 주소를 전달할 때만 로컬로 간주되며, 다른 호출자의 전달 헤더는 신뢰하지 않습니다. 직접 연결하는 로컬 호출자는 계속 로컬로 간주됩니다. 신뢰할 수 있는 프록시가 하나 이상 필요합니다.",
  "settings.securityLocalTrustAllowedHosts": "허용된 호스트 이름",
  "settings.securityLocalTrustAllowedHostsHelp":
    "주소로 신뢰된 요청은 IP 주소, localhost, 공개 URL 호스트 또는 이 호스트 이름 중 하나를 지정해야 합니다. 이렇게 하면 DNS 리바인딩이 차단됩니다. 한 줄에 이름 하나씩 입력하고, 비워 두면 검사를 끕니다.",
  "settings.securityMfaConfigStepUp": "구성 변경 시 MFA 추가 인증 요구",
  "settings.securityMfaConfigStepUpHelp":
    "사용하면 시스템 및 미디어 유형 구성을 변경할 때 최근 MFA 인증이 필요합니다.",
  "settings.securityMfaPasswordLogin": "비밀번호 로그인 시 MFA 요구",
  "settings.securityMfaPasswordLoginHelp":
    "사용하면 Scryer 사용자 이름과 비밀번호로 로그인할 때 일회용 코드가 필요합니다. 패스키는 바뀌지 않습니다.",
  "settings.securityTotpJellyfinLogin": "Jellyfin 로그인 시 MFA 요구",
  "settings.securityTotpJellyfinLoginHelp":
    "사용하면 Jellyfin 비밀번호 전달 로그인에 사용자가 등록한 Scryer 패스키 또는 인증 앱 요소가 필요합니다.",
  "settings.securityTotpEmbyLoginHelp":
    "사용하면 로컬 Emby 계정이나 Emby Connect를 통한 Emby 로그인에 사용자가 등록한 Scryer 패스키 또는 인증 앱 요소가 필요합니다.",
  "settings.securitySavedPreference": "저장된 기본 설정",
  "settings.securityEffectiveMode": "적용 중인 런타임 모드",
  "settings.securityOverrideTitle": "배포 재정의 활성",
  "settings.securityOverrideDescription":
    "환경 구성이 현재 저장된 기본 설정을 재정의하고 있습니다. 다른 런타임 모드를 사용하려면 배포 구성을 변경하고 Scryer를 재시작하세요.",
  "settings.securityOverrideReason": "재정의 출처: {{override}}",
  "settings.securityModeEnabled": "양식 로그인 사용",
  "settings.securityModeDisabled": "개방형 관리자 모드",
  "settings.securityConfirmTitle": "양식 로그인을 활성화할까요?",
  "settings.securityConfirmDescription":
    "Scryer가 로그인을 요구하기 전에 비밀번호를 입력하세요.",
  "settings.securityConfirmPassword": "비밀번호",
  "settings.securityConfirmAction": "활성화",
  "settings.securitySetAdminPasswordTitle": "관리자 비밀번호 설정",
  "settings.securitySetAdminPasswordDescription":
    "계정에 아직 비밀번호가 없습니다. 지금 비밀번호를 정하면 Scryer가 이 비밀번호로 로그인을 사용하도록 설정합니다.",
  "settings.securitySetAdminPasswordAction": "비밀번호 설정 및 사용",
  "settings.securitySetAdminPasswordMinLength": "{{count}}자 이상.",
  "settings.securityPasswordTooShort":
    "비밀번호는 {{count}}자 이상이어야 합니다.",
  "settings.securityDisableConfirmTitle": "양식 로그인을 비활성화할까요?",
  "settings.securityDisableConfirmDescription":
    "다시 불러오면 Scryer가 개방형 관리자 모드로 돌아갑니다.",
  "settings.securityDisableConfirmAction": "비활성화",
  "settings.securityCredentialsInvalid": "비밀번호가 올바르지 않습니다.",
  "settings.securityCredentialsInsufficient":
    "이 계정은 설정을 관리할 수 없습니다.",
  "settings.mfaStepUpTitle": "설정을 열려면 인증하세요",
  "settings.securityAccessControl": "접근 제어",
  "profile.apiKeyMfaTitle": "API 키를 만들려면 인증하세요",
  "profile.apiKeyMfaDescription":
    "API 키 생성을 계속하려면 인증 앱 코드나 복구 코드를 입력하세요.",
  "profile.apiKeyMfaCode": "인증 앱 코드 또는 복구 코드",
  "settings.mfaStepUpDescription":
    "구성 설정을 보거나 변경하기 전에 인증 앱 코드를 입력하세요.",
  "settings.mfaStepUpSubmit": "계속",
  "settings.mfaStepUpVerifying": "확인하는 중...",
  "settings.mfaStepUpVerified": "설정 접근이 확인되었습니다.",
  "settings.mfaStepUpFailed": "코드를 확인할 수 없습니다. 다시 시도하세요.",
  "settings.mfaStepUpRequiredAgain":
    "설정 인증이 만료되었습니다. 계속하려면 새 인증 앱 코드를 입력하세요.",
  "settings.mfaStepUpPolicyLoadFailed": "설정 인증 상태를 불러올 수 없습니다",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "구성 설정을 보거나 변경하기 전에 다시 시도하세요.",
  "settings.mfaStepUpPolicyRetry": "다시 시도",
  "settings.securityEnabledSuccess": "양식 로그인을 활성화했습니다.",
  "settings.securityDisabledSuccess":
    "양식 로그인을 비활성화했습니다. 개방형 관리자 모드로 다시 불러오는 중…",
  "settings.securityPreferenceSaved": "보안 기본 설정을 저장했습니다.",
  "settings.securityLoadFailed": "보안 설정을 불러오지 못했습니다.",
  "settings.securitySaveFailed": "보안 설정을 저장하지 못했습니다.",
  "settings.externalAuthLoginEnabled": "로그인 사용",
  "settings.mediaServerLoginRequiresFormLogin":
    "미디어 서버 로그인을 사용하기 전에 양식 로그인을 사용하도록 설정하세요.",
  "settings.openSecuritySettings": "보안 설정 열기",
  "settings.externalAuthLinkingEnabled": "연결 사용",
  "settings.externalAccountInvites": "외부 계정 초대",
  "settings.externalAccountInviteRequired":
    "사용자와 미디어 서버 계정을 선택하세요.",
  "settings.externalAccountInviteCreated": "외부 계정 초대를 만들었습니다.",
  "settings.externalAccountInviteFailed": "외부 계정 초대를 만들지 못했습니다.",
  "settings.mediaServerUser": "미디어 서버 사용자",
  "settings.mediaServerUserSearchPlaceholder": "미디어 서버 사용자 검색",
  "settings.mediaServerUserSearchFailed":
    "미디어 서버 사용자 검색에 실패했습니다.",
  "settings.mediaServerUserPickerEmpty":
    "미디어 서버 사용자를 찾지 못했습니다.",
  "settings.mediaServerUserPickerServerEmpty":
    "이 서버에서 사용자를 찾지 못했습니다.",
  "settings.previousExternalAccountInvites": "이전 초대",
  "settings.noExternalAccountInvites": "아직 외부 계정 초대가 없습니다.",
  "settings.externalAccountInviteStatusDisabled": "비활성화됨",
  "settings.externalAccountInviteStatusLoggedIn": "로그인함",
  "settings.externalAccountInviteStatusPending": "대기 중",
  "settings.externalAccountInviteStatusActive": "활성",
  "settings.externalAccountInviteProviderUser": "제공자 사용자",
  "settings.externalAccountInviteCreatedAt": "생성일",
  "settings.externalAccountInviteLastLogin": "마지막 로그인",
  "settings.provider": "제공자",
  "settings.createInvite": "초대 만들기",
  "settings.users": "사용자",
  "settings.indexers": "인덱서",
  "settings.indexerSearch": "인덱서 검색",
  "settings.indexerClients": "클라이언트 관리",
  "indexerClients.endpoints": "엔드포인트",
  "indexerClients.existing": "인덱서 클라이언트",
  "indexerClients.none": "아직 인덱서 클라이언트가 없습니다.",
  "indexerClients.key": "키",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "{{name}}의 키를 교체할까요?",
  "indexerClients.revokeConfirmTitle": "{{name}}의 키를 폐기할까요?",
  "indexerClients.mfaTitle": "인덱서 클라이언트를 변경하려면 인증하세요",
  "indexerClients.mfaDescription":
    "인덱서 클라이언트 변경을 계속하려면 인증 앱 코드나 복구 코드를 입력하세요.",
  "indexerClients.secretOnce":
    "이 키를 지금 저장하세요. 다시 표시되지 않습니다.",
  "indexerClients.apiKey": "API 키",
  "indexerClients.keyActive": "키 활성",
  "indexerClients.keyRevoked": "키 폐기됨",
  "indexerClients.lastUsed": "마지막 사용",
  "indexerClients.never": "없음",
  "indexerClients.outcome.caps": "기능 응답 준비됨",
  "indexerClients.outcome.search": "검색 응답 준비됨",
  "indexerClients.outcome.partial": "부분 검색 응답 준비됨",
  "indexerClients.outcome.artifact": "다운로드 파일 받음",
  "indexerClients.outcome.refused": "요청 거부됨",
  "indexerClients.outcome.unavailable": "일시적으로 요청을 처리할 수 없음",
  "indexerClients.outcome.failed": "요청 실패",
  "indexerClients.outcome.unknown": "결과 알 수 없음",
  "indexerClients.edit": "클라이언트 편집",
  "indexerClients.rotate": "키 교체",
  "indexerClients.revoke": "키 폐기",
  "indexerClients.create": "클라이언트 만들기",
  "indexerClients.name": "클라이언트 이름",
  "indexerClients.protocols": "허용된 프로토콜",
  "indexerClients.grants": "허용된 인덱서",
  "indexerClients.allCategories": "이 인덱서의 모든 카테고리 허용",
  "indexerClients.grantAll": "모든 인덱서 허용",
  "indexerClients.grantIndexer": "인덱서",
  "indexerClients.granted": "허용됨",
  "indexerClients.grantAllCategories": "모든 카테고리",
  "indexerClients.enableRequiresKey":
    "이 클라이언트를 사용하도록 설정하기 전에 키를 교체하세요.",
  "indexerClients.error.enableRequiresKey":
    "이 클라이언트의 키가 폐기되었습니다. 사용하도록 설정하기 전에 키를 교체하세요.",
  "indexerClients.categories": "허용된 카테고리",
  "indexerClients.noCategories":
    "선택한 카테고리가 없습니다. 이 인덱서는 클라이언트에 결과를 반환하지 않습니다.",
  "indexerClients.save": "클라이언트 저장",
  "indexerClients.keyChangeWarning":
    "현재 키와 해당 다운로드 링크는 즉시 작동을 멈춥니다. 접근을 복구하려면 도구에 새 키를 입력하세요.",
  "indexerClients.error.session":
    "인덱서 클라이언트를 관리하려면 계정으로 로그인하세요. 로컬 IP 로그인 건너뛰기는 클라이언트 키에는 적용되지 않습니다.",
  "indexerClients.error.permissions":
    "인덱서 클라이언트를 관리하려면 모든 애플리케이션 권한이 필요합니다.",
  "indexerClients.error.key":
    "클라이언트 키가 올바르지 않거나 폐기되었거나 비활성화되었습니다.",
  "indexerClients.error.unavailable":
    "인덱서 클라이언트 관리를 사용할 수 없습니다.",
  "indexerClients.error.missing":
    "이 클라이언트가 더 이상 없습니다. 클라이언트 목록을 새로 고치세요.",
  "indexerClients.error.changed":
    "이 클라이언트가 변경되었습니다. 저장하기 전에 클라이언트 목록을 새로 고치고 다시 여세요.",
  "indexerClients.error.name":
    "제어 문자 없이 1~120바이트의 클라이언트 이름을 입력하세요.",
  "indexerClients.error.grant":
    "기존 개별 인덱서를 각각 한 번씩, 올바른 카테고리 제한과 함께 선택하세요.",
  "indexerClients.error.revision":
    "이 클라이언트의 수정 가능 횟수를 모두 사용했습니다.",
  "settings.pluginBeta": "베타",
  "settings.pluginDeprecated": "지원 중단됨",
  "settings.pluginBlocked": "차단됨",
  "settings.pluginBlockedNotRunning": "실행 안 함",
  "settings.pluginSource": "소스",
  "settings.pluginDocs": "문서",
  "settings.pluginInstallManually": "수동 설치",
  "settings.pluginManualUploadTitle": "로컬 파일 업로드",
  "settings.pluginManualUploadHelp":
    "빠른 반복 작업을 위해 로컬 플러그인 빌드를 업로드하세요. Scryer는 원시 .wasm 파일과 .wasm.zst 번들을 받습니다.",
  "settings.pluginManualUploadSelect": "플러그인 파일 선택",
  "settings.pluginManualUploadInstall": "파일 검토 및 설치",
  "settings.pluginManualUploadNoFile": "선택한 플러그인 파일이 없습니다.",
  "settings.pluginManualUploadFormats": "허용 형식: .wasm 및 .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "수동 플러그인 업로드는 .wasm 또는 .wasm.zst 파일이어야 합니다.",
  "settings.pluginManualUploadConfirmTitle": "로컬 플러그인 파일을 설치할까요?",
  "settings.pluginManualUploadConfirmDescription":
    "검증되지 않은 로컬 플러그인 코드를 Scryer 안에서 실행하려고 합니다. 직접 빌드했거나 명시적으로 신뢰하는 파일만 설치하세요.",
  "settings.pluginManualUploadConfirmCheckbox":
    "이 플러그인이 매니페스트에 선언된 권한으로 사용자 지정 코드를 실행한다는 것을 이해합니다.",
  "settings.pluginManualUploadConfirmAction": "로컬 플러그인 설치",
  "settings.pluginManualUploadReplaceTitle": "설치된 플러그인을 교체할까요?",
  "settings.pluginManualUploadReplaceAction": "플러그인 교체",
  "settings.pluginManualRepoTitle": "GitHub 저장소에서 설치",
  "settings.pluginManualRepoHelp":
    "Scryer 플러그인 카탈로그 형식을 게시하는 GitHub 플러그인 저장소에서 검증되지 않은 플러그인을 직접 설치합니다.",
  "settings.pluginManualRepoUrl": "GitHub 플러그인 저장소",
  "settings.pluginInspectManual": "저장소 검사",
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
  "settings.proxyTestTitle": "{{name}} 테스트",
  "settings.proxyTestUrl": "테스트 URL",
  "settings.proxyTestDescription":
    "저장된 프록시를 통해 이 URL을 가져오고 엔드포인트가 보고한 공인 IP를 표시합니다.",
  "settings.proxyTestSolverDescription":
    "솔버에게 이 URL을 가져오게 하고 나가는 IP를 표시합니다. 가져오기만 확인하며, 챌린지 해결이나 다른 Scryer 트래픽이 사용하는 경로는 확인하지 않습니다.",
  "settings.proxyTestRunning": "나가는 연결을 테스트하는 중…",
  "settings.proxyTestExitIp": "프록시 출구 IP",
  "settings.proxyTestSolverIp": "솔버 출구 IP",
  "settings.proxyTestNoIp": "응답에 인식할 수 있는 IP가 없습니다.",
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
    "SSH에는 사용자 이름과 Ed25519 또는 ML-DSA 개인 키가 필요합니다. 비밀번호 인증은 지원하지 않습니다.",
  "settings.proxyPrivateKey": "개인 키",
  "settings.proxyPrivateKeyHelp":
    "Ed25519 및 ML-DSA(ssh-mldsa44-ed25519) 개인 키를 지원합니다. `ssh-keygen -t mldsa44-ed25519`(OpenSSH 10.6 이상) 또는 `ssh-keygen -t ed25519`로 생성한 뒤 OpenSSH 개인 키를 붙여넣으세요.",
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
    "SSH 터널에는 Ed25519 또는 ML-DSA 개인 키가 필요합니다.",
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
  "settings.mediaServers": "미디어 서버",
  "settings.downloadClientRouting": "다운로드 클라이언트 라우팅",
  "settings.indexerRouting": "인덱서 라우팅",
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
  "settings.librariesLabel": "라이브러리",
  "settings.libraryNameLabel": "라이브러리 이름",
  "settings.libraryNamePlaceholder": "어린이",
  "settings.libraryNewButton": "새 라이브러리",
  "settings.librarySaveAndScanButton": "저장 및 스캔",
  "settings.librarySaveOnlyButton": "저장만",
  "settings.libraryDeleteButton": "라이브러리 삭제",
  "settings.libraryDeleteConfirm":
    "{{name}}을(를) 삭제할까요? 디스크의 미디어 파일은 제거되지 않습니다.",
  "settings.libraryRemoveRootsTitle": "루트 폴더 제거",
  "settings.libraryRemoveRootsConfirm":
    "{{paths}}을(를) 제거하면 그 아래의 모든 타이틀도 카탈로그에서 제거됩니다. 디스크의 미디어 파일은 제거되지 않습니다.",
  "settings.libraryRemoveRootsEntry": "{{path}}(타이틀 {{count}}개)",
  "settings.libraryRemoveRootsEntry.one": "{{path}}(타이틀 {{count}}개)",
  "settings.libraryRootsRemovedTitles":
    "라이브러리를 저장했습니다. 카탈로그에서 제거된 타이틀: {{count}}개.",
  "settings.libraryEmpty": "사용할 수 있는 라이브러리가 없습니다.",
  "settings.libraryCreated": "라이브러리를 만들었습니다.",
  "settings.librarySaved": "라이브러리를 저장했습니다.",
  "settings.libraryDeleted": "라이브러리를 삭제했습니다.",
  "settings.librarySaveFailed": "라이브러리를 저장하지 못했습니다.",
  "settings.libraryDeleteFailed": "라이브러리를 삭제하지 못했습니다.",
  "settings.libraryDeleteQueued":
    "라이브러리를 삭제하는 중입니다. 타이틀이 제거될 때까지 목록에 남아 있습니다.",
  "settings.libraryDeleteProgressClearing":
    "타이틀 기록 정리 중: {{total}}개 중 {{processed}}개",
  "settings.libraryDeleteProgressDeleting":
    "타이틀 제거 중: {{total}}개 중 {{processed}}개",
  "settings.librarySettingsLoadFailed":
    "라이브러리 설정을 불러오지 못했습니다.",
  "settings.libraryRequiredAudioLabel": "필수 오디오",
  "settings.libraryEffectiveAudio": "적용값: {{value}}",
  "settings.libraryEffectiveValue": "적용값: {{value}}",
  "settings.searchLanguages": "릴리스 검색 언어",
  "settings.searchLanguagesHelp":
    "추가로 검색할 릴리스 이름의 언어이며 순서대로 사용됩니다. 자동 검색은 순서대로 대체 사용하고, 수동 검색은 모두 시도합니다.",
  "settings.searchAliases": "사용자 지정 릴리스 이름",
  "settings.searchAliasesHelp": "이름은 세미콜론으로 구분하세요",
  "settings.libraryMetadataLanguageLabel": "메타데이터 언어",
  "settings.libraryEffectiveMetadataLanguage": "적용값: {{value}}",
  "settings.librarySeasonFoldersLabel": "시즌 폴더",
  "settings.libraryEffectiveSeasonFolders": "적용값: {{value}}",
  "settings.libraryInheritGlobal": "전역 기본값 상속",
  "settings.useSeasonFoldersLabel": "시즌 폴더 사용",
  "settings.useSeasonFoldersHelp":
    "에피소드 파일을 해당 시즌 또는 스페셜 폴더에 넣습니다.",
  "settings.libraryQualityProfileLabel": "품질 프로필",
  "settings.libraryRequestQualityProfilesLabel": "요청 프로필",
  "settings.libraryRequestQualityProfilesHelp":
    "비워 두면 요청에 라이브러리 품질 프로필을 사용합니다.",
  "settings.libraryInheritFacet": "카탈로그 기본값 상속",
  "settings.libraryCustomRouting": "사용자 지정 라이브러리 라우팅",
  "settings.libraryEffectiveProfile": "적용값: {{value}}",
  "settings.libraryScoringPersonaLabel": "스코어링 페르소나",
  "settings.libraryEffectivePersona": "적용값: {{value}}",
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
  "settings.rootFolderInvalid": "올바르지 않음",
  "settings.rootFolderInvalidTooltip":
    "Scryer가 호스트에서 이 루트 폴더를 탐색할 수 없습니다.",
  "settings.rootFolderValidationUnavailable":
    "루트 폴더 검증을 일시적으로 사용할 수 없습니다. 저장된 경로를 올바르지 않음으로 표시하지 않았습니다.",
  "settings.unsavedLibraryChangesTitle": "저장되지 않은 라이브러리 변경 사항",
  "settings.unsavedLibraryChangesConfirm":
    "저장하지 않은 라이브러리 변경 사항을 버리고 이 페이지를 나갈까요?",
  "settings.libraryScanTitle": "라이브러리 스캔",
  "settings.libraryScanButton": "라이브러리 스캔",
  "settings.libraryScanRunning": "라이브러리 스캔 중…",
  "settings.libraryScanSummary":
    "{{matched}}개 매칭됨, {{imported}}개 가져옴, {{skipped}}개 건너뜀, {{unmatched}}개 매칭 안됨.",
  "settings.libraryScanFailed": "라이브러리 스캔 실패.",
  "settings.libraryScanCancel": "취소",
  "settings.libraryScanRunInBackground": "백그라운드에서 실행",
  "settings.libraryScanCancelFailed": "라이브러리 스캔을 취소하지 못했습니다.",
  "settings.libraryScanCanceledSummary":
    "라이브러리 스캔이 취소되었습니다. {{matched}}개 매칭됨, {{imported}} 가져옴, {{skipped}} 건너뛰기, {{unmatched}} 일치하지 않음.",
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
  "settings.libraryScanScanningSubtitle":
    "타이틀 {{count}}개 발견 · 미디어 분석 중…",
  "settings.libraryScanDoneSubtitle": "스캔 완료 · 타이틀 {{count}}개",
  "settings.libraryScanIssuesSubtitle": "문제와 함께 완료 · 타이틀 {{count}}개",
  "settings.libraryScanFailedSubtitle": "스캔 실패",
  "settings.libraryScanCanceledSubtitle": "스캔 취소됨",
  "settings.libraryScanBadgeDone": "완료",
  "settings.libraryScanBadgeReview": "검토",
  "settings.libraryScanBadgeFailed": "실패",
  "settings.libraryScanBadgeCanceled": "취소됨",
  "settings.libraryScanViewTitles": "타이틀 {{count}}개 보기",
  "settings.libraryScanReviewUnmatched": "일치하지 않은 항목 {{count}}개 검토",
  "jobs.title": "작업",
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
  "jobs.nothingToDo": "할 일 없음, {{value}} 확인함",
  "jobs.startedAt": "시작 {{value}}",
  "activity.jobs.queuedAt": "대기열 추가 {{value}}",
  "jobs.completedAt": "완료 {{value}}",
  "jobs.failedToTrigger": "작업을 실행하지 못했습니다",
  "jobs.column.name": "이름",
  "jobs.column.schedule": "일정",
  "jobs.column.nextRun": "다음 실행",
  "jobs.column.lastRun": "마지막 실행",
  "jobs.column.status": "상태",
  "jobs.action.run": "실행",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "이 일정이 더 이상 유효하지 않아 스크립트가 이 일정으로 실행되지 않습니다. 스크립트를 편집하여 새 일정을 선택하세요.",
  "jobs.scheduleReason.unknown":
    "이 일정을 평가할 수 없어 스크립트가 이 일정으로 실행되지 않습니다.",
  "jobs.action.runNow": "지금 실행",
  "jobs.cancelSearchRequested":
    "취소를 요청했습니다. 현재 검색 단계가 끝난 뒤 나머지 단계가 중지됩니다.",
  "jobs.cancelSearchNotRunning": "이 검색은 더 이상 실행 중이 아닙니다.",
  "jobs.cancelSearchFailed": "검색을 취소하지 못했습니다.",
  "jobs.action.runArtworkNow": "지금 실행(일정 무시)",
  "jobs.status.idle": "유휴",
  "jobs.status.queued": "대기 중",
  "jobs.status.discovering": "탐색 중",
  "jobs.status.running": "실행 중",
  "jobs.status.completed": "완료됨",
  "jobs.status.warning": "경고",
  "jobs.status.failed": "실패",
  "jobs.status.paused": "일시 중지됨",
  "jobs.status.cancelling": "취소 중",
  "jobs.status.cancelled": "취소됨",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "다운로드 작업 공간 {{workspaces}}개에 압축을 푼 파일 {{bytes}}바이트가 있습니다",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "다운로드 {{blocked}}개가 매번 압축 풀기에 실패했습니다. 다시 시도하려면 가져오기를 재시도하세요",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "라이브러리 루트의 .scry-ex 폴더에 있는 항목 {{unmarked}}개는 Scryer가 만든 것이 아니므로 그대로 두었습니다",
  "jobs.healthCheckReason.WEAVER_LINK_ENDED":
    "Weaver가 연결을 종료한 Weaver 다운로드 클라이언트: {{clients}}개.",
  "jobs.healthCheckReason.WEAVER_LINK_CLIENT_REJECTED":
    "Weaver가 더 이상 Scryer를 인식하지 못하는 Weaver 다운로드 클라이언트: {{clients}}개.",
  "jobs.healthCheckReason.WEAVER_LINK_ADDRESS_CHANGED":
    "연결했던 것과 다른 Weaver를 가리키는 Weaver 다운로드 클라이언트: {{clients}}개.",
  "jobs.healthCheckReason.CATALOG_FACET_UNREADABLE":
    "이 버전의 Scryer가 읽을 수 없는 미디어 유형의 타이틀이 {{titles}}개, 라이브러리가 {{libraries}}개 있습니다. 이 항목에는 아무 작업도 하지 않으며 파일은 그대로 둡니다.",
  "jobs.triggerSource.manual": "수동",
  "jobs.triggerSource.scheduledStartup": "시작 시 예약",
  "jobs.triggerSource.scheduledInterval": "예약 간격",
  "jobs.triggerSource.scheduledDaily": "매일 예약됨",
  "jobs.triggerSource.systemInternal": "시스템 내부",
  "jobs.triggerSource.rule": "규칙",
  "jobs.triggerSource.qualityProfile": "품질 프로필",
  "jobs.builtin.title": "작업 일정",
  "jobs.custom.title": "내 작업",
  "jobs.custom.description":
    "일정에 따라 또는 필요할 때 실행하는 스크립트입니다.",
  "jobs.custom.add": "작업 추가",
  "jobs.custom.addTitle": "작업 추가",
  "jobs.custom.editTitle": "작업 편집",
  "jobs.custom.editorDescription":
    "스크립트를 작성하거나 디스크의 스크립트를 지정한 다음 실행 시점을 선택하세요.",
  "jobs.custom.empty":
    "아직 작업이 없습니다. 일정에 따라 실행할 스크립트를 추가하세요.",
  "jobs.custom.edit": "작업 편집",
  "jobs.custom.enable": "작업 사용",
  "jobs.custom.disable": "작업 사용 안 함",
  "jobs.custom.disabled": "비활성화됨",
  "jobs.custom.delete": "작업 삭제",
  "jobs.custom.capturedOutput": "캡처된 출력",
  "jobs.custom.noOutput": "아직 출력이 캡처된 실행이 없습니다.",
  "jobs.custom.started": "시작",
  "jobs.custom.duration": "소요 시간",
  "jobs.custom.exitCode": "종료 코드",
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
  "deletePreview.movedToRecycleBin": "휴지통으로 이동: {{count}}",
  "deletePreview.missingOnDisk": "카탈로그에는 있지만 디스크에 없음: {{count}}",
  "deletePreview.confirmPrompt": "삭제를 확인하려면 DELETE를 입력하세요.",
  "deletePreview.linkedFilm.heading":
    "이 영화 파일은 {{names}}와(과) 공유됩니다.",
  "deletePreview.linkedFilm.anotherTitle": "다른 타이틀",
  "deletePreview.linkedFilm.thisNameOnly": "이 이름만 제거",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}}은(는) 이름을 유지하며 파일은 디스크에 남습니다.",
  "deletePreview.linkedFilm.bothNames": "두 이름 모두 제거",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "라이브러리에 남는 {{names}}의 영화 파일도 삭제합니다. 파일이 디스크에서 제거됩니다.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "{{names}}의 영화 파일도 삭제합니다. 두 타이틀은 모두 유지됩니다.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · 파일 수: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "다른 타이틀의 이름은 제거할 수 없으므로 이 타이틀의 이름만 제거할 수 있습니다.",
  "deletePreview.linkedFilm.outsideSelection":
    "이 선택 범위 밖의 타이틀 {{count}}개",
  "title.filmLink.linked": "두 타이틀이 디스크의 파일 하나를 공유합니다.",
  "title.filmLink.broken":
    "이 타이틀들은 더 이상 디스크의 파일 하나를 공유하지 않습니다.",
  "title.filmLink.none": "각 타이틀에 디스크의 자체 파일이 있습니다.",
  "title.filmLink.link": "파일 하나 공유",
  "title.filmLink.unlink": "공유 중지",
  "title.filmLink.linkedStatus": "이제 두 타이틀이 파일 하나를 공유합니다.",
  "title.filmLink.unlinkedStatus":
    "두 타이틀이 더 이상 파일을 공유하지 않습니다. 두 이름은 모두 유지됩니다.",
  "title.filmLink.addRefused":
    "영화를 추가했지만 파일은 공유되지 않았습니다: {{reason}}",
  "title.filmLink.addHeading": "이미 디스크에 있는 파일 공유",
  "title.filmLink.addNone": "파일 공유 안 함",
  "title.filmLink.addShareWith": "{{name}}에 이미 있는 파일 공유",
  "title.filmLink.addShareHint":
    "디스크의 파일 하나가 두 타이틀 모두에 사용됩니다.",
  "error.reason.FILM_LINK_NOT_SAME_FILM":
    "이 영화는 시리즈 영화가 가리키는 영화가 아닙니다.",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "이 타이틀 중 하나가 이미 이 영화의 다른 항목과 짝지어져 있습니다.",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES":
    "두 타이틀 모두 이미 자체 파일이 있습니다.",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "한 타이틀에 이 영화의 파일이 둘 이상 있어 어느 파일을 공유할지 명확하지 않습니다.",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "두 타이틀이 서로 다른 볼륨에 있어 파일 하나를 공유할 수 없습니다.",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "이 타이틀들이 있는 디스크에서는 두 이름이 파일 하나를 공유할 수 없습니다.",
  "error.reason.FILM_LINK_UNVERIFIABLE":
    "공유 파일을 확인할 수 없어 다시 제거했습니다.",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "공유 파일이 사용할 이름을 다른 파일이 이미 사용하고 있습니다.",
  "error.reason.FILM_LINK_PLACEMENT_FAILED": "파일을 공유할 수 없습니다.",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "디스크에서 파일을 공유했지만 기록을 저장할 수 없었습니다. 새 이름은 그대로 두었습니다.",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "다른 타이틀의 품질 프로필이 이 파일을 받아들이지 않아 자체 파일을 유지했습니다.",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "다른 타이틀의 미디어 유형이 꺼져 있어 해당 파일은 그대로 두었습니다.",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "한 타이틀이 다른 볼륨으로 이동하여 두 타이틀이 더 이상 파일을 공유하지 않습니다.",
  "error.reason.FILM_LINK_NOT_SHARED":
    "두 이름이 더 이상 같은 파일을 가리키지 않습니다.",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "이 이름만 제거할지 두 이름 모두 제거할지 선택하세요.",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "두 이름을 모두 제거하려면 다른 타이틀을 관리할 권한도 필요합니다.",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "첫 번째 이름은 제거했지만 다른 타이틀의 파일은 유지되었습니다.",
  "settings.movieSettingsSaved": "영화 설정이 저장되었습니다.",
  "settings.seriesSettingsSaved": "시리즈 설정이 저장되었습니다.",
  "settings.qualityProfileSection": "품질 프로필",
  "settings.qualityProfileGlobalLabel": "기본 품질 프로필 (글로벌)",
  "settings.qualityProfileNameRequired": "품질 프로필 이름은 필수입니다.",
  "settings.qualityProfileNameDuplicate": "품질 프로필 이름은 고유해야 합니다.",
  "settings.qualityProfileGlobalHelp":
    "카테고리에서 별도로 지정하지 않은 경우 사용됩니다.",
  "settings.qualityProfileOverrideLabel": "{{category}} 품질 오버라이드",
  "settings.qualityProfileOverridesLabel": "카테고리별 품질 프로필 오버라이드",
  "settings.qualityProfileOverrideHelp":
    "이 콘텐츠 카테고리의 글로벌 기본값으로 되돌리려면 상속을 사용하세요.",
  "settings.qualityProfileInheritLabel": "글로벌에서 상속",
  "settings.qualityProfileInheritNamed": "글로벌에서 상속 ({{name}})",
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
  "settings.acquisitionEnabled": "자동 수집",
  "settings.acquisitionEnabledHelp":
    "인덱서에서 누락되었거나 업그레이드할 수 있는 항목을 검색하고, RSS 피드를 따라가며, 실패한 다운로드를 처리합니다. 끄면 Scryer는 요청할 때만 검색합니다.",
  "qualityProfile.minUpgradeScoreDelta": "동일 티어 최소 점수 차",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "같은 품질 티어의 릴리스는 현재 파일의 점수를 최소 이 값만큼 넘어야 합니다.",
  "qualityProfile.minMissingEpisodesForPack":
    "팩에 필요한 누락 에피소드 최소 수",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "시즌에서 이 수 이상의 에피소드가 누락된 경우에만 시즌 팩을 검색합니다. 기본값 2. 1로 설정하면 누락된 에피소드 하나에 대한 자동 검색도 팩을 받을 수 있으며, 이미 보유한 에피소드가 다운로드될 수 있습니다.",
  "qualityProfile.minMissingPercentForSeriesPack":
    "멀티 시즌 팩에 필요한 누락 에피소드 최소 비율(%)",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "시리즈 에피소드 중 이 비율을 초과하여 누락된 경우에만 멀티 시즌 팩을 고려합니다. 기본값 30. 0이면 누락된 에피소드가 하나라도 있으면 해당되고, 100이면 멀티 시즌 팩을 받지 않습니다.",
  "settings.acquisitionConvergence": "검색 일정",
  "settings.acquisitionPollIntervalSeconds": "다운로드 확인 간격",
  "settings.acquisitionPollIntervalSecondsHelp":
    "실패한 다운로드가 있는지 다운로드 클라이언트를 확인하는 주기입니다. 변경 사항은 Scryer를 다시 시작한 뒤 적용됩니다.",
  "settings.acquisitionWalkIntervalSeconds": "라이브러리 검색 간격",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Scryer가 누락되었거나 업그레이드할 수 있는 항목을 살펴보고 그중 일부를 검색하는 주기입니다. 타이틀을 추가하거나 품질 프로필을 바꾸면 바로 검색이 시작됩니다.",
  "settings.acquisitionWalkIntensity": "검색 강도",
  "settings.acquisitionWalkIntensityHelp":
    "라이브러리 검색이 기기를 얼마나 쓸 수 있는지입니다. 보통은 찾는 항목이 10,000개를 넘으면 조용히로 바뀝니다. 적극적은 바뀌지 않습니다.",
  "settings.acquisitionWalkIntensity.QUIET":
    "조용히: 약 10분의 1 시간 동안, 한 번에 타이틀 하나",
  "settings.acquisitionWalkIntensity.NORMAL":
    "보통: 약 5분의 1 시간 동안, 한 번에 타이틀 두 개",
  "settings.acquisitionWalkIntensity.EAGER":
    "적극적: 약 절반 시간 동안, 한 번에 타이틀 네 개",
  "settings.acquisitionMaxScopesPerCycle": "검색당 확인할 항목 수",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "한 번의 라이브러리 검색이 살펴보는 찾는 항목의 최대 수입니다. 실제로 보내는 검색 수는 인덱서의 속도 제한이 정합니다.",
  "settings.stalledTorrentRecovery": "멈춘 토렌트 복구",
  "settings.stalledTorrentRecoveryHelp":
    'Scryer가 가져온 토렌트가 아래 시간 동안 아무것도 다운로드하지 않으면 Scryer가 실패로 처리하고 해당 릴리스를 차단 목록에 추가한 뒤 다른 릴리스를 찾습니다. 다운로드 클라이언트의 "실패 시 제거" 설정이 켜져 있으면 토렌트와 일부만 받은 데이터를 제거합니다. 단, 시딩 프로필이 제거하지 않도록 설정되어 있거나 클라이언트가 비공개 토렌트로 보고하면 제거하지 않습니다.',
  "settings.stalledTorrentTimeout": "토렌트를 실패로 처리할 시간",
  "settings.stalledTorrentTimeoutHelp":
    "다운로드가 전혀 진행되지 않은 시간으로, 1~720시간입니다.",
  "settings.acquisitionReconvergeDays": "다시 검색할 때까지",
  "settings.acquisitionReconvergeDaysHelp":
    "항목을 모든 인덱서에서 검색한 뒤에는 RSS 피드가 새 릴리스를 지켜봅니다. 피드가 놓치는 경우에 대비해 그래도 다시 검색할 일수를 정하세요. 0이면 꺼집니다.",
  "settings.movieAvailability": "영화 공개 상태",
  "settings.libraryMovieAvailabilityDescription":
    "이 라이브러리에 대해 영화 유형의 공개 상태 설정을 재정의합니다. 각 영화는 여전히 자체 최소 공개 상태를 설정할 수 있습니다.",
  "settings.movieAvailabilityFacetDescription":
    "자동 검색이 영화를 찾기 시작하는 시점입니다. 각 영화 라이브러리는 이 설정을 재정의할 수 있고, 각 영화는 자체 최소 공개 상태를 설정할 수 있습니다.",
  "settings.movieDefaultAvailability": "기본 최소 공개 상태",
  "settings.movieDefaultAvailabilityHelp":
    "자체 최소 공개 상태를 설정하지 않은 모든 영화에 적용됩니다.",
  "settings.movieReleaseMarket": "개봉 시장",
  "settings.movieReleaseMarketHelp":
    "극장, 디지털, 실물 매체 출시일을 선택하는 데 사용하는 두 글자 ISO-3166 국가 코드입니다.",
  "settings.movieAvailabilityDelay": "공개 상태 오프셋(일)",
  "settings.movieAvailabilityDelayHelp":
    "음수 값은 더 일찍 획득하게 하고, 양수 값은 늦춥니다. 0이면 출시일에 시작합니다.",
  "settings.movieAvailabilityStatus.available": "공개됨",
  "settings.movieAvailabilityStatus.waiting": "대기 중",
  "settings.movieAvailabilityStatus.unknown": "알 수 없음",
  "settings.movieAvailability.known": "확정 날짜",
  "settings.movieAvailability.estimated": "예상 날짜",
  "settings.movieAvailability.reason.available": "선택한 기준에 도달했습니다.",
  "settings.movieAvailability.reason.release_dates_unknown":
    "출시일이 아직 알려지지 않았습니다.",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "선택한 시장의 날짜를 새로 고치는 중입니다.",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "극장 개봉일을 알 수 없습니다.",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "디지털 또는 실물 매체 출시일을 알 수 없습니다.",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "알려진 홈 출시일을 읽을 수 없습니다.",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "모든 시장에서 가장 이른 디지털 또는 실물 매체 출시일을 기준으로 추정했습니다.",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "모든 시장에서 가장 이른 극장 개봉일로부터 90일 후로 추정했습니다.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "모든 시장에서 가장 이른 극장 개봉일을 기준으로 추정했습니다.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "모든 시장에서 가장 이른 홈 출시일을 기준으로 추정했습니다.",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "출시일을 기다리는 중입니다.",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "적용 출시일이 범위를 벗어났습니다.",
  "settings.delayProfileExisting": "기존 지연 프로필",
  "settings.delayProfileNone":
    "지연 프로필이 설정되지 않았습니다. 릴리스가 즉시 다운로드됩니다.",
  "settings.delayProfileCreate": "프로필 생성",
  "settings.delayProfileCreateNew": "새 지연 프로필 만들기",
  "settings.delayProfileEdit": "프로필 편집",
  "settings.delayProfileConfirmDiscardTitle":
    "현재 지연 프로필 편집 내용을 버릴까요?",
  "settings.delayProfileConfirmDiscardDescription":
    "현재 지연 프로필 편집 내용이 사라집니다.",
  "settings.delayProfileDeleteConfirm": "이 지연 프로필을 삭제할까요?",
  "settings.delayProfileNameLabel": "이름",
  "settings.delayProfileNamePlaceholder": "예: 더 나은 품질 대기",
  "settings.delayProfileNameRequired": "지연 프로필 이름은 필수입니다.",
  "settings.delayProfileUsenetDelay": "Usenet 지연 (분)",
  "settings.delayProfileUsenetDelayHelp":
    "Usenet 릴리스를 받기 전에 보류하는 시간입니다. 0 = 즉시 받기.",
  "settings.delayProfileTorrentDelay": "Torrent 지연 (분)",
  "settings.delayProfileTorrentDelayHelp":
    "토렌트 릴리스를 받기 전에 보류하는 시간입니다. 0 = 즉시 받기.",
  "settings.delayProfileProtocolModeLabel": "프로토콜 모드",
  "settings.delayProfileProtocolModeHelp":
    "지연은 인덱서가 릴리스를 게시한 시점부터 측정됩니다. 선호 프로토콜은 동등한 릴리스 중에서 선택하며 바이패스 적용 가능 여부를 결정합니다.",
  "settings.delayProfileProtocolMode.preferUsenet": "Usenet 선호",
  "settings.delayProfileProtocolMode.preferTorrent": "Torrent 선호",
  "settings.delayProfileProtocolMode.onlyUsenet": "Usenet만",
  "settings.delayProfileProtocolMode.onlyTorrent": "Torrent만",
  "settings.delayProfileMinAge": "최소 경과 시간 (분)",
  "settings.delayProfileMinAgeHelp":
    "Usenet 전용. 하드 게이트 — 이보다 새로운 릴리스는 점수에 관계없이 보류됩니다. 불완전한 NZB를 받지 않도록 합니다. 0 = 비활성화.",
  "settings.delayProfileBypassLabel": "바이패스 점수 임계값",
  "settings.delayProfileBypassPlaceholder": "바이패스하지 않으려면 비워두세요",
  "settings.delayProfileBypassHelp":
    "선호 프로토콜의 릴리스 점수가 이 임계값 이상이면 지연에 관계없이 즉시 받습니다.",
  "settings.delayProfileBypassHighestQualityLabel":
    "최고 품질에 대해 지연 우회",
  "settings.delayProfileBypassHighestQualityHelp":
    "선호 프로토콜을 사용하는 최고 품질의 적격 릴리스를 즉시 받습니다.",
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
  "settings.seedingProfiles": "시딩 프로필",
  "settings.seedingProfileExisting": "기존 시딩 프로필",
  "settings.seedingProfileNone":
    "구성된 시딩 프로필이 없습니다. 토렌트는 Scryer 시딩 목표 없이 받아지며 다운로드 클라이언트 자체 제한을 따릅니다.",
  "settings.seedingProfileCreate": "프로필 만들기",
  "settings.seedingProfileCreateNew": "새 시딩 프로필 만들기",
  "settings.seedingProfileEdit": "프로필 편집",
  "settings.seedingProfileConfirmDiscardTitle":
    "현재 시딩 프로필 편집 내용을 버릴까요?",
  "settings.seedingProfileConfirmDiscardDescription":
    "현재 시딩 프로필 편집 내용이 사라집니다.",
  "settings.seedingProfileDeleteConfirm": "이 시딩 프로필을 삭제할까요?",
  "settings.seedingProfileNameLabel": "이름",
  "settings.seedingProfileNamePlaceholder": "예: 비공개 트래커 — 비율 1.0",
  "settings.seedingProfileGoalPlaceholder":
    "비워 두면 클라이언트 자체 제한을 사용합니다",
  "settings.seedingProfileRatioLabel": "비율",
  "settings.seedingProfileRatioHelp":
    "이 공유 비율에 도달하면 시딩을 멈춥니다. 시딩 의무가 없으면 0.00을 입력하세요. 적용되는 트래커 최솟값이 이 값을 높일 수 있습니다. 비워 두면 다운로드 클라이언트 자체 제한을 따릅니다.",
  "settings.seedingProfileNameRequired": "이 프로필의 이름을 입력하세요.",
  "settings.seedingProfileRatioInvalid":
    "0 이상의 숫자를 입력하거나 비워 두세요.",
  "settings.seedingProfileDurationInvalid":
    "90m, 36h, 1d 12h, 2w와 같은 기간을 입력하거나 비워 두세요.",
  "settings.seedingProfileMinimumSeedersInvalid":
    "0 이상의 정수를 입력하거나 비워 두세요.",
  "settings.seedingProfileSeedTimeFormatHint":
    "90m, 36h, 1d 12h, 2w와 같은 기간입니다. 숫자만 입력하면 분 단위입니다.",
  "settings.seedingProfileSeedTimeLabel": "시딩 시간",
  "settings.seedingProfileMinimumSeedersLabel": "최소 시더 수",
  "settings.seedingProfileMinimumSeedersHelp":
    "이 프로필을 사용하는 인덱서의 릴리스는 시더가 이 수 이상이어야 받습니다. 비워 두면 시스템 기본값을 사용하고, 0을 입력하면 검사를 끕니다.",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "시더 수를 보고하지 않는 인덱서는 항상 대상이 됩니다.",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "다운로드 클라이언트 라우팅 항목으로만 할당된 프로필은 최솟값을 적용하지 않습니다. 검사는 클라이언트를 고르기 전에 실행되므로 인덱서의 프로필, Prowlarr에서 가져온 프로필, 기본 프로필 순으로 확인합니다.",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "빈 필드는 Prowlarr에서 가져온 값이 아니라 기본 최소 시더 수 설정을 상속합니다. 이 프로필을 Prowlarr가 관리하는 인덱서에 할당하면 가져온 최솟값이 대체됩니다.",
  "settings.seedingProfileMinimumSeedersPlaceholder":
    "비워 두면 시스템 기본값을 사용합니다",
  "settings.seedingProfileMinimumSeedersOffBadge": "시더 검사 꺼짐",
  "settings.seedingProfileMinimumSeedersBadge": "시더 ≥ {{value}}",
  "settings.seedingMinimumSeedersFloorLabel": "기본 최소 시더 수",
  "settings.seedingMinimumSeedersFloorHelp":
    "릴리스가 나온 인덱서에 적용되는 시딩 프로필이 없을 때 사용됩니다. 0을 입력하면 모든 곳에서 시더가 없는 릴리스를 허용합니다.",
  "settings.seedingMinimumSeedersFloorSaved":
    "기본 최소 시더 수를 저장했습니다.",
  "settings.seedingProfileSeedTimeHelp":
    "토렌트를 이 시간만큼 시딩하면 시딩을 멈춥니다. 비워 두면 다운로드 클라이언트 자체 제한을 따릅니다.",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "Transmission에는 총 시딩 시간 제한이 없으므로 이 값은 유휴 제한으로 적용됩니다.",
  "settings.seedingProfileBehaviorColumn": "동작",
  "settings.seedingProfileSeasonPackSummary": "시즌 팩: {{value}}",
  "settings.seedingProfileIgnoresMinimums": "트래커 최솟값 무시",
  "settings.seedingProfileNoneAvailable":
    "아직 프로필이 없습니다 — 설정 → 시딩 프로필에서 만드세요",
  "settings.seedingProfileSeasonPackAdvanced": "시즌 팩 재정의(고급)",
  "settings.seedingProfileSeasonPackModeLabel": "시즌 팩 목표",
  "settings.seedingProfileSeasonPackModeHelp":
    "상속은 시즌 팩에도 위의 목표를 사용합니다. 재정의는 대신 시즌 팩 목표를 적용합니다.",
  "settings.seedingProfileSeasonPackInherit": "상속",
  "settings.seedingProfileSeasonPackOverride": "재정의",
  "settings.seedingProfileSeasonPackRatioLabel": "시즌 팩 비율",
  "settings.seedingProfileSeasonPackSeedTimeLabel": "시즌 팩 시딩 시간",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "재정의 모드에서만 사용됩니다. 비율 0.00은 시딩 의무가 없으며, 적용되는 트래커 최솟값이 이 값을 높일 수 있습니다. 빈 필드는 해당 목표를 다운로드 클라이언트에 맡깁니다.",
  "settings.seedingProfileHonorTrackerMinimumsLabel": "트래커 최솟값 준수",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "릴리스가 명시한 최소 비율과 시딩 시간까지 목표를 높여, 비공개 트래커에 힛앤런으로 기록되지 않게 합니다.",
  "settings.seedingProfilePostImportTrackingLabel": "가져온 후",
  "settings.seedingProfilePostImportTrackingHelp":
    "파일을 가져온 후에도 Scryer가 토렌트를 계속 관리할지 정합니다.",
  "settings.seedingProfilePostImportTrackingPark":
    "목표를 달성할 때까지 계속 관리",
  "settings.seedingProfilePostImportTrackingHandOff":
    "다운로드 클라이언트에 넘기기",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "넘겨짐",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "가져온 후 Scryer는 이 토렌트 관리를 중단합니다. 항목은 클라이언트에 남고, 자동으로 제거되지 않으며, 대기열에서 빠집니다. 시딩 목표와 목표 달성 시 동작은 더 이상 적용되지 않고 클라이언트 자체 제한이 적용됩니다. 토렌트가 시딩 중인 동안에도 파일은 하드 링크나 복사로 가져옵니다.",
  "settings.seedingProfileGoalMetActionLabel": "목표를 달성하면",
  "settings.seedingProfileGoalMetActionHelp":
    "시딩 목표에 도달한 후 토렌트를 어떻게 처리할지 정합니다.",
  "settings.seedingProfileGoalMetRemoveEntry": "항목 제거",
  "settings.seedingProfileGoalMetStopSeeding": "시딩 중지",
  "settings.seedingProfileGoalMetKeep": "계속 시딩",
  "settings.seedingProfileNeverRemoveLabel": "제거하지 않음",
  "settings.seedingProfileNeverRemoveHelp":
    "목표를 달성한 후에도 이 프로필로 받은 토렌트의 자동 제거를 모두 막습니다. 직접 제거해야 합니다.",
  "settings.seedingProfileNeverRemoveBadge": "제거하지 않음",
  "settings.seedingProfileDefaultTitle": "기본 시딩 프로필",
  "settings.seedingProfileDefaultLabel":
    "더 구체적으로 일치하는 항목이 없을 때 적용",
  "settings.seedingProfileDefaultHelp":
    "인덱서나 다운로드 클라이언트 라우팅 항목에 프로필이 지정되지 않은 토렌트 받기에 사용됩니다.",
  "settings.seedingProfileDefaultNone":
    "기본값 없음 — 클라이언트 자체 제한 사용",
  "settings.seedingProfileDefaultBadge": "기본값",
  "settings.seedingProfileMissing": '"{{id}}" 프로필 없음',
  "settings.seedingProfileSaved": "시딩 프로필을 저장했습니다.",
  "settings.seedingProfileSaveError": "시딩 프로필을 저장하지 못했습니다.",
  "settings.seedingProfileDeleted": "시딩 프로필을 삭제했습니다.",
  "settings.seedingProfileDeleteError": "시딩 프로필을 삭제하지 못했습니다.",
  "settings.seedingProfileDefaultSaved": "기본 시딩 프로필을 저장했습니다.",
  "settings.seedingProfileProwlarrManaged": "Prowlarr에서 관리",
  "settings.seedingProfileProwlarrManagedMinimum":
    "Prowlarr에서 관리 · 최소 시더 {{count}}명",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "Prowlarr에서 관리 · 최소 시더 1명",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "Prowlarr에서 관리 · 시더 검사 꺼짐",
  "settings.seedingProfileInherit": "기본값 상속",
  "settings.seedingProfileInheritProwlarrMinimum":
    "기본값 상속 · Prowlarr 최소 시더 {{count}}명",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "기본값 상속 · Prowlarr 최소 시더 1명",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "기본값 상속 · Prowlarr 시더 검사 꺼짐",
  "settings.seedingProfileRoutingInherit": "전역 기본값 상속",
  "settings.seedingProfileColumn": "시딩 프로필",
  "settings.seedingProfileIndexerLabel": "{{name}}의 시딩 프로필",
  "settings.seedingProfileRoutingLabel": "{{name}}의 시딩 프로필",
  "settings.seedingProfileNotApplicable": "토렌트 인덱서 전용",
  "status.indexerSeedingProfileSaving": "시딩 프로필 저장 중…",
  "status.indexerSeedingProfileSaved":
    '"{{name}}"의 시딩 프로필을 저장했습니다.',
  "settings.mediaServersSection": "미디어 서버 연결",
  "settings.mediaServerCreate": "미디어 서버 저장",
  "settings.mediaServerCreateNew": "새 미디어 서버 연결",
  "settings.mediaServerUpdate": "미디어 서버 업데이트",
  "settings.mediaServerConfirmDiscardTitle":
    "현재 미디어 서버 편집 내용을 버릴까요?",
  "settings.mediaServerConfirmDiscardDescription":
    "현재 미디어 서버 편집 내용이 사라집니다.",
  "settings.mediaServerAuthCapabilities": "권한",
  "settings.mediaServerAutoAddEnabled": "새로 확인된 사용자 자동 추가",
  "settings.mediaServerRefreshOffer":
    "Scryer가 미디어를 가져오거나, 이름을 바꾸거나, 삭제하거나, 이동하면 이 서버의 라이브러리 새로 고침",
  "settings.mediaServerRefreshOfferHelp":
    "알림에서 이 연결을 다음 이벤트에 구독합니다: {{events}}. 알림에서 변경하거나 제거할 수 있습니다.",
  "settings.mediaServerRefreshPluginMissing":
    "가져온 후 라이브러리를 새로 고치려면 이 서버의 알림 플러그인이 필요하지만 설치되어 있지 않습니다. 설치하려면 다음을 여세요:",
  "settings.mediaServerPathMappings": "경로 매핑",
  "settings.mediaServerPathMappingsHelp":
    "각 규칙은 서버 경로 => Scryer 경로 형식으로 저장됩니다.",
  "settings.mediaServerValidation": "이름과 기본 URL은 필수입니다.",
  "settings.noMediaServersFound": "미디어 서버 연결이 없습니다.",
  "settings.capabilities": "기능",
  "settings.credentials": "자격 증명",
  "settings.watchHistory": "시청 기록",
  "settings.watchHistoryNotRead": "아직 읽지 않음",
  "settings.watchHistoryLastFullRead": "마지막 전체 읽기 {{time}}",
  "settings.watchHistoryIncomplete": "마지막 읽기 불완전",
  "settings.watchHistoryIncompleteHelp":
    "수명 주기 규칙은 활성화된 모든 미디어 서버를 전부 읽을 때까지 시청 기록을 알 수 없는 것으로 취급합니다. 이유: {{reason}}",
  "settings.watchHistorySignalCount":
    "연결된 계정 {{accounts}}개의 시청 항목 {{count}}개",
  "settings.watchHistoryDisabled": "비활성화된 동안 읽지 않음",
  "settings.watchHistoryStale": "오래됨",
  "settings.watchHistoryStaleHelp":
    "수명 주기 규칙은 활성화된 모든 미디어 서버를 최근에 전부 읽을 때까지 시청 기록을 알 수 없는 것으로 취급합니다.",
  "settings.watchSyncReason.credentialMissing":
    "이 연결에 저장된 API 키가 없습니다.",
  "settings.watchSyncReason.providerUnsupported":
    "이 미디어 서버 유형은 시청 기록 읽기를 지원하지 않습니다.",
  "settings.watchSyncReason.baseUrlInvalid":
    "연결의 기본 URL을 주소로 사용할 수 없습니다.",
  "settings.watchSyncReason.plexServerNotSelected":
    "이 연결에 선택된 Plex 서버가 없습니다.",
  "settings.watchSyncReason.plexServerUnreachable":
    "선택한 Plex 서버가 계정에 없거나 접속할 주소가 없습니다.",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "연결된 Plex 계정의 ID를 서버에서 조회할 수 없습니다.",
  "settings.watchSyncReason.participantIdMissing":
    "연결된 계정에 미디어 서버 사용자 ID가 없습니다.",
  "settings.watchSyncReason.accessDenied": "미디어 서버가 접근을 거부했습니다.",
  "settings.watchSyncReason.requestRejected":
    "미디어 서버가 요청을 거부했습니다.",
  "settings.watchSyncReason.requestFailed": "미디어 서버에 연결할 수 없습니다.",
  "settings.watchSyncReason.responseUnreadable":
    "미디어 서버가 Scryer가 읽을 수 없는 응답을 보냈습니다.",
  "settings.watchSyncReason.itemsUnreadable":
    "일부 시청 항목을 읽을 수 없습니다.",
  "settings.watchSyncReason.pagingNotHonoured":
    "미디어 서버가 요청대로 시청 기록을 페이지 단위로 반환하지 않았습니다.",
  "settings.watchSyncReason.filterNotHonoured":
    "시청한 항목을 요청했는데 미디어 서버가 시청하지 않은 항목을 반환했습니다.",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "시청한 일부 영화를 라이브러리 타이틀과 일치시킬 수 없습니다.",
  "settings.watchSyncReason.unplacedFavorites":
    "일부 즐겨찾기를 라이브러리 미디어와 일치시킬 수 없어 해당 계정의 즐겨찾기는 알려진 것으로 계산하지 않습니다.",
  "settings.watchSyncReason.storeFailed":
    "Scryer가 읽은 시청 기록을 저장할 수 없습니다.",
  "settings.watchSyncReason.sourceUnavailable":
    "이 빌드에서는 시청 기록 읽기를 사용할 수 없습니다.",
  "settings.apiKeyConfigured": "API 키 저장됨",
  "settings.apiKeyMissing": "API 키 없음",
  "settings.plexServerSelected": "Plex 서버 선택됨",
  "settings.plexServerMissing": "Plex 서버 선택 안 됨",
  "settings.discoverPlexServers": "Plex로 로그인하여 서버 찾기",
  "settings.plexServer": "Plex 서버",
  "settings.plexServerDiscoveryEmpty":
    "Plex가 접근 가능한 서버를 반환하지 않았습니다.",
  "settings.plexServerDiscoveryRequired":
    "Plex 로그인, 연결 또는 자동 추가를 사용하기 전에 Plex로 로그인하고 서버를 선택하세요.",
  "settings.setupViaApiKey": "API 키로 설정",
  "settings.loginAsAdmin": "관리자로 로그인",
  "settings.clearSavedApiKey": "저장된 API 키 지우기",
  "settings.adminUsername": "관리자 사용자 이름",
  "settings.adminPassword": "관리자 비밀번호",
  "settings.downloadClientCreate": "다운로드 클라이언트 저장",
  "settings.downloadClientCreateNew": "다운로드 클라이언트 연결",
  "settings.downloadClientUpdate": "다운로드 클라이언트 업데이트",
  "settings.downloadClientConfirmDiscardTitle":
    "현재 다운로드 클라이언트 편집 내용을 버릴까요?",
  "settings.downloadClientConfirmDiscardDescription":
    "현재 다운로드 클라이언트 편집 내용이 사라집니다.",
  "settings.downloadClientUseSsl": "SSL 사용",
  "settings.downloadClientOptionalField": "{{label}} (선택 사항)",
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
  "settings.downloadClientRemotePathMappings": "원격 경로 매핑",
  "settings.downloadClientRemotePathMappingsHelp":
    "Map download-client paths reported inside its container or host to local paths Scryer can read. Enter one rule per line as REMOTE => LOCAL.",
  "settings.downloadClientFilesystemPathMapping": "파일 시스템 경로 매핑(고급)",
  "settings.downloadClientFilesystemPathMappingHelp":
    "원격 경로 매핑은 거의 필요하지 않습니다. Scryer와 이 다운로드 클라이언트가 같은 다운로드 폴더를 서로 다른 파일 시스템 경로로 볼 때만 사용하세요.",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "원격 경로",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "다운로드 클라이언트가 보고한 경로입니다.",
  "settings.downloadClientRemotePathMappingsLocalLabel": "로컬 경로",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "이 컴퓨터에서 Scryer가 사용할 경로입니다.",
  "settings.downloadClientRemotePathMappingsAdd": "매핑 추가",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "아직 구성된 경로 매핑이 없습니다. Scryer가 다운로드 클라이언트가 보고한 경로를 읽을 수 없을 때만 추가하세요.",
  "settings.downloadClientRemotePathMappingsExampleLabel": "예시",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "매핑 행이 있으면 원격 경로는 필수입니다.",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "매핑 행이 있으면 로컬 경로는 필수입니다.",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "로컬 경로는 절대 경로여야 합니다.",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "원격 경로가 이 클라이언트의 다른 매핑과 중복됩니다.",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd는 API 키 또는 사용자 이름/비밀번호를 지원합니다. Decypharr의 경우 보통 호스트 :8282, URL 기본 경로 /sabnzbd, 사용자 이름 = Arr URL, 비밀번호 = Arr 토큰입니다.",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "NzbDav의 경우 SAB 호환 완료 다운로드를 마운트된 completed-symlinks 경로로 지정하고, Scryer가 해당 마운트를 로컬에서 읽을 수 있는지 확인하세요. NzbDav가 다른 경로를 보고하면 원격 경로 매핑을 추가하세요.",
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
  "settings.downloadClientLastError": "오류",
  "settings.downloadClientLastSeen": "{{time}} 확인됨",
  "settings.downloadClientNoActivity": "활동 없음",
  "settings.downloadClientRoutingScope":
    "{{scope}}에 대한 다운로드 클라이언트 메타데이터",
  "settings.downloadClientRoutingGloballyEnabled": "전역 활성화",
  "settings.downloadClientRoutingEnabled": "활성화",
  "settings.noDownloadClientsFound": "다운로드 클라이언트를 찾을 수 없습니다.",
  "settings.indexerRoutingScope": "{{scope}} 인덱서 라우팅",
  "settings.indexerRoutingCategories": "카테고리",
  "settings.indexerRoutingGloballyEnabled": "전역 활성화",
  "settings.indexerRoutingEnabled": "활성화",
  "settings.indexerRoutingCategoriesPlaceholder": "카테고리 선택",
  "settings.indexerRoutingNoIndexers": "인덱서를 찾을 수 없습니다.",
  "settings.indexerRoutingCustomCategories": "사용자 지정 코드",
  "settings.indexerRoutingCustomCategoryPlaceholder": "인덱서 caps의 숫자 ID",
  "settings.indexerRoutingCustomCategoryAdd": "추가",
  "settings.indexerRoutingIndexerCategories": "이 인덱서에도 있음",
  "settings.indexerCategorySeries": "시리즈",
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
  "settings.folderTemplateLabel": "폴더 템플릿",
  "settings.folderTemplatePlaceholder": "자리 표시자",
  "settings.folderTemplateRequired": "폴더 템플릿이 필요합니다.",
  "settings.seasonFolderTemplateLabel": "시즌 폴더 템플릿",
  "settings.seasonFolderTemplatePlaceholder": "Season {season}",
  "settings.seasonFolderTemplateRequired": "시즌 폴더 템플릿이 필요합니다.",
  "settings.specialsFolderTemplateLabel": "스페셜 폴더 템플릿",
  "settings.specialsFolderTemplatePlaceholder": "Specials",
  "settings.specialsFolderTemplateRequired": "스페셜 폴더 템플릿이 필요합니다.",
  "settings.seasonFolderTemplateMustContainSeason":
    "시즌 폴더 템플릿에는 {season}이 포함되어야 합니다.",
  "settings.seasonFolderValidationUnknownToken":
    "시즌 폴더 템플릿은 {season}, 제목, 연도, 외부 ID 토큰을 지원합니다. 잘못된 토큰: {{token}}",
  "settings.folderRenameSectionTitle": "폴더 이름 변경",
  "settings.renameTemplateLabel": "이름 변경 템플릿",
  "settings.renameTemplateNoExtensionTitle": "{ext} 없이 저장할까요?",
  "settings.renameTemplateNoExtensionDescription":
    "이 이름 변경 템플릿에는 {ext} 토큰이 없습니다. Scryer가 각 파일의 확장자를 이름 끝에 추가합니다.",
  "settings.renameTemplateNoExtensionConfirm": "그래도 저장",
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
  "settings.renameReferenceTitle": "참조",
  "settings.renameReferenceTokens": "토큰",
  "settings.renameReferenceFunctions": "함수",
  "settings.renameReferenceFiles": "파일 템플릿에 추가",
  "settings.renameReferenceFolders": "폴더 템플릿에 추가",
  "settings.renameLiteralBracesLabel": "리터럴 중괄호",
  "settings.renameFunctionTruncateTitle": "길이",
  "settings.renameFunctionOptionalGroupTitle": "선택적 그룹",
  "settings.renameOptionalGroupDescription":
    "가드 토큰에 값이 있을 때만 그룹을 출력합니다. 선택적 그룹은 중첩할 수 없습니다.",
  "settings.renameFunctionWhitespaceTitle": "공백",
  "settings.renameFunctionWhitespaceDescription":
    "공백 필터 하나를 사용해 토큰 텍스트의 구분자를 선택하세요.",
  "settings.renameFunctionPaddingTitle": "숫자 채우기",
  "settings.renameFunctionChainTitle": "연결",
  "settings.renameFunctionBracesTitle": "중괄호",
  "settings.renameTruncateFilterLabel": "토큰을 처음 N자로 제한합니다.",
  "settings.renameNumberPaddingLabel": "숫자 토큰을 N자리로 채웁니다.",
  "settings.renameSpaceUnderscoreFilterLabel": "공백을 밑줄로 바꿉니다.",
  "settings.renameSpaceDotFilterLabel": "공백을 점으로 바꿉니다.",
  "settings.renameSpaceDashFilterLabel": "공백을 하이픈으로 바꿉니다.",
  "settings.renameSpaceRemoveFilterLabel": "토큰 값에서 공백을 제거합니다.",
  "settings.renameFilterChainLabel": "필터를 왼쪽에서 오른쪽으로 실행합니다.",
  "settings.renameTokenTitle": "제목",
  "settings.renameTokenYear": "출시 연도",
  "settings.renameTokenTitleWithYear":
    "제목 뒤에 연도 추가 (제목이 이미 연도로 끝나지 않을 때만)",
  "settings.renameTokenTitleWithoutYear": "끝에 붙은 연도를 뺀 제목",
  "settings.renameTokenTitleWithArticle":
    "메타데이터 언어에 따라 앞의 관사를 끝으로 옮긴 제목",
  "settings.renameTokenTitleFirstCharacter":
    "언어별 관사 정렬 후의 첫 글자 또는 숫자입니다. 비라틴 문자는 그대로 두며, 없으면 _를 사용합니다",
  "rename.namingLanguage": "이름 지정 언어: {{language}}",
  "rename.organizingFolderChanges": "정리 폴더가 바뀌는 타이틀: {{count}}개",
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
  "settings.renameValidationInvalidPadding":
    "숫자 채우기는 0~240 사이의 ASCII 정수여야 합니다: {{padding}}",
  "settings.renameValidationInvalidFilter": "잘못된 토큰 필터: {{filter}}",
  "settings.folderValidationUnknownToken":
    "폴더 템플릿은 {title}, {year} 및 외부 ID 토큰을 지원합니다. 잘못된 토큰: {{token}}",
  "settings.folderValidationEmpty": "폴더 템플릿은 비워 둘 수 없습니다",
  "settings.folderValidationLeafTitleToken":
    "템플릿의 마지막 폴더에는 제목 또는 외부 ID 토큰이 있어야 합니다",
  "settings.folderValidationIllegalCharacter":
    "폴더 템플릿에 파일 시스템에서 사용할 수 없는 문자가 있습니다: {{character}}",
  "settings.renameValidationEmpty": "이름 변경 템플릿은 비워둘 수 없습니다",
  "settings.renameValidationInvalidOptionalGroup": "잘못된 선택적 그룹",
  "settings.renameValidationNestedOptionalGroup":
    "선택적 그룹은 중첩할 수 없습니다",
  "settings.renameValidationUnsupportedOptionalFallback":
    "선택적 그룹은 대체 분기를 지원하지 않습니다",
  "settings.mediaSettingsSaved": "미디어 설정이 저장되었습니다.",
  "rename.previewButton": "이름 변경 미리보기",
  "rename.previewing": "미리보기 중…",
  "rename.applyButton": "이름 변경 적용",
  "rename.applying": "적용 중…",
  "rename.currentPath": "현재의",
  "rename.proposedPath": "제안됨",
  "rename.planSummary":
    "{{total}}개 항목, {{renamable}}개 변경 가능, {{noop}}개 변경 없음, {{conflicts}}개 충돌, {{errors}}개 오류",
  "rename.noRenamableFiles": "이름을 바꿀 파일이 없습니다.",
  "rename.blockedFiles":
    "이름을 바꿀 수 없는 파일 {{count}}개 때문에 이 타이틀의 이름을 바꿀 수 없습니다.",
  "rename.sampleNote":
    "이름을 바꿀 파일 {{renamable}}개 중 처음 {{shown}}개를 표시합니다.",
  "settings.sectionTitle": "설정 • {{section}}",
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
  "settings.uiSaved": "표시 설정을 저장했습니다.",
  "settings.generalPlaceholder": "언어 및 기타 글로벌 환경 설정을 구성합니다.",
  "settings.dateTimeFormatLabel": "날짜 및 시간 형식",
  "settings.dateTimeFormatLocale": "지역 기본값",
  "settings.dateTimeFormatIso24h": "YYYY-MM-DD, 24시간제",
  "settings.dateTimeFormatHelp":
    "인터페이스에서 날짜와 시간을 표시하는 방식을 설정합니다.",
  "settings.historyRetentionTitle": "기록 보존",
  "settings.historyRetentionHelp":
    "이 설정은 Scryer의 사용자 표시 기록과 감사 추적을 보존합니다. 변경 사항은 다음 하우스키핑 실행 시 적용됩니다.",
  "settings.historyRetentionExternalHelp":
    "수집 임시 데이터에 대한 운영 정리는 계속 실행되며, 이 설정은 SABnzbd, NZBGet, Weaver가 보존하는 기록에는 적용되지 않습니다.",
  "settings.featuresHeader": "기능",
  "settings.languageAndFormatTitle": "언어 및 형식",
  "settings.apiExplorerLabel": "API 탐색기 사용",
  "settings.apiExplorerHelp":
    "시스템 설정 관리 권한이 있는 사용자의 API 탐색 항목에 GraphiQL을 추가합니다. 요청은 API 키 또는 OAuth 라이브러리 권한으로 실행됩니다.",
  "apiExplorer.accessMode": "접근 방식",
  "apiExplorer.renameTab": "탭 이름 변경",
  "apiExplorer.tabName": "탭 이름",
  "apiExplorer.apiKey": "API 키",
  "apiExplorer.oauth": "OAuth 앱",
  "apiExplorer.apiKeyHelp":
    "대화형 계정 접근 없이 앱 및 라이브러리 권한을 사용합니다. 구독은 사용할 수 없습니다.",
  "apiExplorer.oauthHelp":
    "라이브러리 권한만 사용합니다. 앱 설정과 계정 작업은 사용할 수 없습니다.",
  "apiExplorer.sessionHelp":
    "현재 세션을 사용합니다. 자격 증명이나 클라이언트 설정이 필요 없습니다.",
  "settings.experimentalFeaturesLabel": "실험적 기능 사용",
  "settings.experimentalFeaturesHelp":
    "이 인스턴스의 모든 사용자를 위해 아직 마무리 중인 기능을 표시합니다. 라이브러리와 루트 간 타이틀 이동, 그리고 수명 주기 규칙입니다.",
  "settings.discoveryCountryLabel": "발견 국가",
  "settings.discoveryCountryHelp":
    "발견 목록과 타이틀을 시청할 수 있는 곳을 가져올 때 사용하는 국가입니다. 변경하면 발견이 새로 고쳐집니다.",
  "settings.discoveryCountrySearch": "국가 검색...",
  "settings.discoveryCountryNoMatch": "국가를 찾을 수 없습니다",
  "settings.discoveryCountryLoadFailed":
    "발견 국가를 불러올 수 없습니다. 페이지를 새로 고쳐 다시 시도하세요.",
  "settings.discoveryCountrySaveFailed": "발견 국가가 저장되지 않았습니다.",
  "settings.personalizedDiscoveryLabel": "개인화된 발견",
  "settings.personalizedDiscoveryHelp":
    "라이브러리 요약을 메타데이터 게이트웨이로 보내 보유한 작품을 기준으로 발견이 타이틀을 추천할 수 있게 합니다. 시청 데이터는 게이트웨이로 절대 전송되지 않습니다. 나와 사용자들이 시청한 내용은 내 서버에만 남습니다. 끄면 발견은 공개 피드만 사용합니다.",
  "settings.hiddenSubsystemsLabel": "기능",
  "settings.hiddenSubsystemsHelp":
    "여기서 아무도 쓰지 않는 기능을 끄면 모든 사용자의 메뉴와 검색에서 사라집니다. 표시되는 내용만 바뀝니다. 이미 설정된 것은 계속 실행되고 아무것도 삭제되지 않습니다. 트랜스코딩은 예외입니다. 꺼져 있는 동안에는 새 워커가 연결을 요청할 수 없고 Scryer가 로컬 네트워크에 자신을 알리지 않습니다. 트랜스코딩을 켜면 워커가 연결하는 포트가 열리며, 꺼도 Scryer를 다시 시작할 때까지 그 포트는 닫히지 않습니다.",
  "settings.localNetworkAnnounceLabel": "로컬 네트워크에 Scryer 알리기",
  "settings.localNetworkAnnounceHelp":
    "다른 컴퓨터의 트랜스코딩 앱이 이 Scryer를 찾아 URL을 제안할 수 있습니다. 트랜스코딩이 켜져 있는 동안에만 적용됩니다. Docker의 Scryer는 보통 이 방법으로 찾을 수 없으니 앱에 URL을 직접 입력하세요.",
  "settings.adultContentAllowedLabel": "성인 콘텐츠 허용",
  "settings.adultContentAllowedHelp":
    "사용자마다 추천과 검색에서 성인 타이틀을 볼지 선택할 수 있게 합니다. 각자 자신의 프로필에서도 켜기 전에는 누구에게도 표시되지 않습니다. 이미 있는 타이틀에는 영향을 주지 않습니다.",
  "settings.disabledFacetsLabel": "미디어 유형",
  "settings.disabledFacetsHelp":
    "모든 사용자에게 미디어 유형을 끕니다. 탐색, 추천, 검색, 선택 목록에서 사라지고 해당 유형의 검색, 스캔, 새로 고침이 멈춥니다. 이미 있는 타이틀은 계속 열 수 있습니다.",
  "settings.disabledFacetsLastEnabled":
    "미디어 유형을 하나 이상 켜 두어야 합니다.",
  "settings.thediscdbLookupLabel":
    "Blu-ray의 어느 타이틀이 본편인지 TheDiscDB에 문의",
  "settings.thediscdbLookupHelp":
    "자동 가져오기가 Blu-ray 디스크 폴더인 경우, Scryer는 디스크 동영상 파일의 크기로 만든 지문을 제3자 서비스인 TheDiscDB에 보내 어느 타이틀이 본편인지 찾습니다. 라이브러리나 디스크에 관한 그 밖의 정보는 전송되지 않습니다.",
  "settings.srrdbFilenameRecoveryLabel":
    "srrdb.com에서 난독화된 파일 이름 복구",
  "settings.srrdbFilenameRecoveryHelp":
    "SABnzbd 또는 NZBGet의 자동 가져오기에 난독화된 이름의 동영상 파일이 포함된 경우, Scryer는 각 파일의 CRC-32 체크섬과 크기를 제3자 서비스인 srrdb.com으로 보내 원래 파일 이름을 조회합니다. 라이브러리나 파일에 대한 다른 정보는 전송되지 않습니다. 디스크의 파일 이름은 절대 변경되지 않습니다.",
  "discovery.personalizedDisabled":
    "이 인스턴스에서는 개인화된 발견이 꺼져 있습니다.",
  "discovery.browseBy.action": "액션",
  "discovery.browseBy.adventure": "모험",
  "discovery.browseBy.comedy": "코미디",
  "discovery.browseBy.crime": "범죄",
  "discovery.browseBy.documentary": "다큐멘터리",
  "discovery.browseBy.drama": "드라마",
  "discovery.browseBy.family": "가족",
  "discovery.browseBy.fantasy": "판타지",
  "discovery.browseBy.history": "역사",
  "discovery.browseBy.horror": "공포",
  "discovery.browseBy.mystery": "미스터리",
  "discovery.browseBy.romance": "로맨스",
  "discovery.browseBy.science-fiction": "SF",
  "discovery.browseBy.thriller": "스릴러",
  "discovery.browseBy.war": "전쟁",
  "discovery.browseBy.western": "서부극",
  "discovery.browseBy.sports": "스포츠",
  "discovery.browseBy.supernatural": "초자연",
  "discovery.browseBy.coming-of-age": "성장물",
  "discovery.browseBy.found-family": "유사 가족",
  "discovery.browseBy.revenge": "복수",
  "discovery.browseBy.heist": "하이스트",
  "discovery.browseBy.time-travel": "시간 여행",
  "discovery.browseBy.dystopia": "디스토피아",
  "discovery.browseBy.cyberpunk": "사이버펑크",
  "discovery.browseBy.superhero": "슈퍼히어로",
  "discovery.browseBy.vampire": "뱀파이어",
  "discovery.browseBy.zombie": "좀비",
  "discovery.browseBy.survival": "서바이벌",
  "discovery.browseBy.space": "우주",
  "discovery.browseBy.detective": "탐정",
  "discovery.browseBy.organized-crime": "조직 범죄",
  "discovery.browseBy.period-drama": "시대극",
  "discovery.browseBy.psychological": "심리",
  "discovery.browseBy.mythology": "신화",
  "discovery.browseBy.isekai": "이세계",
  "discovery.browseBy.mecha": "메카",
  "discovery.browseBy.martial-arts": "무술",
  "discovery.browseBy.music": "음악",
  "discovery.browseBy.workplace": "직장",
  "discovery.browseBy.medical": "의학",
  "discovery.browseBy.military": "군사",
  "discovery.browseBy.spy": "첩보",
  "discovery.browseBy.royal-politics": "궁중 암투",
  "discovery.browseBy.first-love": "첫사랑",
  "discovery.browseBy.forbidden-love": "금지된 사랑",
  "discovery.browseBy.lgbtq": "LGBTQ+",
  "discovery.browseBy.samurai": "사무라이",
  "discovery.browseBy.magical-girl": "마법소녀",
  "discovery.browseBy.genreHeading": "장르별 둘러보기",
  "discovery.browseBy.themeHeading": "테마별 둘러보기",
  "discovery.browseBy.titleCount": "타이틀 {{count}}개",
  "discovery.railScroll.right": "{{heading}}: 오른쪽으로 스크롤",
  "discovery.railScroll.left": "{{heading}}: 왼쪽으로 스크롤",
  "discovery.section.seeAll": "모두 보기",
  "discovery.section.seeAllLabel": "모두 보기: {{section}}",
  "discovery.section.backToDiscovery": "추천으로 돌아가기",
  "discovery.section.titleCount": "타이틀 {{count}}개",
  "discovery.section.sortLabel": "정렬 기준",
  "discovery.section.sort.relevance": "관련성",
  "discovery.section.sort.popularity": "인기도",
  "discovery.section.sort.rating": "평점",
  "discovery.section.sort.releaseDate": "공개일",
  "discovery.section.sort.title": "제목",
  "discovery.section.hideOwned": "보유 항목 숨기기",
  "discovery.section.hideRequested": "요청한 항목 숨기기",
  "discovery.section.empty": "이 필터와 일치하는 타이틀이 없습니다.",
  "discovery.section.loadMore": "더 불러오기",
  "discovery.panel.inLibrary": "라이브러리에 있음",
  "discovery.panel.watchTrailer": "예고편 보기",
  "discovery.panel.trailer": "예고편",
  "discovery.panel.playTrailer": "{{title}} 예고편 재생",
  "discovery.panel.openTrailer": "새 탭에서 열기",
  "discovery.panel.noTrailer": "이 타이틀에 등록된 예고편이 없습니다.",
  "discovery.panel.noWatchOffers":
    "해당 국가에 등록된 스트리밍, 대여 또는 구매 정보가 없습니다.",
  "discovery.panel.noCast": "이 타이틀에 등록된 출연진이 없습니다.",
  "discovery.panel.mediaFailed":
    "출연진, 예고편, 시청 가능한 곳을 불러오지 못했습니다.",
  "discovery.panel.relatedFailed": "비슷한 타이틀을 불러오지 못했습니다.",
  "discovery.panel.noRelated": "아직 알려진 비슷한 타이틀이 없습니다.",
  "discovery.panel.becauseOf": "{{titles}} 기반 추천",
  "discovery.panel.partOfCollection": "{{collection}}의 일부",
  "discovery.panel.detailFailed":
    "이 타이틀의 추가 정보를 불러오지 못했습니다.",
  "discovery.panel.seasonCount": "시즌 {{count}}개",
  "discovery.panel.titleUnavailable":
    "발견에 아직 이 타이틀의 세부 정보가 없습니다.",
  "discovery.panel.collectionFilms": "{{collection}}의 다른 작품",
  "discovery.panel.collectionFilmsFailed": "다른 영화를 불러올 수 없습니다.",
  "discovery.panel.whereToWatch": "시청 가능한 곳",
  "discovery.panel.watchStream": "스트리밍",
  "discovery.panel.watchRent": "대여",
  "discovery.panel.watchBuy": "구매",
  "discovery.panel.watchAttribution": "제공 정보 출처: JustWatch",
  "discovery.section.preferenceSaveFailed":
    "그리드 기본 설정을 저장할 수 없습니다.",
  "discovery.section.becauseYouWatched": "{{title}} 작품을 시청한 분께",
  "discovery.section.fromYourWatchlist": "보고 싶은 목록에서",
  "discovery.section.almostComplete": "거의 다 모음",
  "discovery.section.nextAnimeSeason": "다음 애니메이션 시즌",
  "discovery.section.mostAnticipatedAnime": "가장 기대되는 애니메이션",
  "discovery.section.popularInAnime": "인기 애니메이션",
  "discovery.section.thisSeasonInAnime": "이번 시즌 애니메이션",
  "discovery.section.comingSoonMovies": "공개 예정: 영화",
  "discovery.section.comingSoonSeries": "공개 예정: 시리즈",
  "discovery.section.topRatedForYou": "맞춤 최고 평점",
  "discovery.section.topRated": "최고 평점",
  "discovery.section.recommended": "추천",
  "discovery.notInterested": "관심 없음",
  "discovery.topReason.directRelation": "라이브러리와 관련됨",
  "discovery.topReason.audienceOverlap": "팬들이 함께 시청",
  "discovery.topReason.sameCollection": "같은 컬렉션",
  "discovery.topReason.sharedCollectionOrCreators": "같은 제작진 또는 컬렉션",
  "discovery.topReason.similarTaste": "취향에 맞음",
  "discovery.topReason.sharedGenresAndTags": "비슷한 장르와 태그",
  "discovery.topReason.similarStory": "비슷한 줄거리",
  "discovery.topReason.popular": "인기",
  "discovery.topReason.charting": "차트 진입",
  "discovery.topReason.newRelease": "신작",
  "discovery.topReason.curated": "큐레이션 목록",
  "discovery.hiddenTitles": "숨긴 타이틀",
  "discovery.showHidden": "숨긴 항목 표시",
  "discovery.dismissedToast": "“{{name}}”은(는) 더 이상 추천되지 않습니다.",
  "discovery.undo": "실행 취소",
  "discovery.dismissFailed": "타이틀을 숨기지 못했습니다.",
  "discovery.restore": "복원",
  "discovery.restoreTitle": "{{name}} 복원",
  "discovery.restoreAll": "모두 복원",
  "discovery.restoreFailed": "타이틀을 되돌리지 못했습니다.",
  "discovery.hiddenTitlesDescription":
    "관심 없음으로 표시한 타이틀입니다. 복원하면 다시 추천될 수 있습니다.",
  "discovery.hiddenTitlesEmpty": "숨긴 타이틀이 없습니다.",
  "discovery.hiddenTitlesFailed": "숨긴 타이틀을 불러오지 못했습니다.",
  "discovery.hideWatched": "시청한 항목 숨기기",
  "discovery.hideWatchedHelp":
    "연결된 미디어 서버에서 끝까지 본 영화를 개인 추천에서 제외합니다.",
  "discovery.refusal.dismissalTargetUnknown":
    "이 타이틀은 더 이상 추천에 없습니다.",
  "discovery.refusal.dismissalBatchTooLarge":
    "한 번에 선택한 타이틀이 너무 많습니다. 수를 줄여 보세요.",
  "discovery.updatePending": "업데이트 대기 중",
  "discovery.updatePendingHint":
    "새 라이브러리 변경 사항은 다음 동기화 후에 표시됩니다.",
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
  "settings.generalSaved": "일반 설정을 저장했습니다.",
  "settings.historyRetentionValidation":
    "기록을 영구히 보존하지 않는 경우 기록 보존 일수는 최소 1이어야 합니다.",
  "settings.imageCacheTitle": "이미지 캐시",
  "settings.imageCacheMaxSizeLabel": "이미지 캐시 크기",
  "settings.imageCacheMbSuffix": "MiB",
  "settings.imageCacheEnvOverride":
    "SCRYER_IMAGE_CACHE_MAX_BYTES가 활성 상태입니다. 이 값이 적용되며, 저장된 제한은 환경 변수 재정의를 제거한 후 적용됩니다.",
  "settings.imageCacheMaxSizeValidation":
    "이미지 캐시 최대 크기는 1MiB 이상이어야 합니다.",
  "settings.clearImageCache": "이미지 캐시 지우기",
  "settings.clearingImageCache": "이미지 캐시를 지우는 중…",
  "settings.imageCacheClearQueued": "이미지 캐시 초기화를 대기열에 넣었습니다.",
  "settings.pluginHttpTrustTitle": "플러그인 HTTPS 신뢰 인증서",
  "settings.pluginHttpTrustAdvancedLabel": "고급 기능",
  "settings.pluginHttpTrustStoredCount": "{{count}}개 저장됨",
  "settings.pluginHttpTrustDescription":
    "비공개 또는 자체 관리 인증 기관을 추가하여 WASM 플러그인의 나가는 HTTPS 신뢰를 확장합니다.",
  "settings.pluginHttpTrustWarningTitle": "인증 기관을 신뢰할 때만 사용하세요",
  "settings.pluginHttpTrustWarningBody":
    "이 인증서는 플러그인의 나가는 요청에 대한 HTTPS 신뢰를 확장합니다. 직접 관리하거나 명시적으로 신뢰하는 인증 기관 파일만 업로드하세요.",
  "settings.pluginHttpTrustUploadButton": "신뢰 인증서 업로드",
  "settings.pluginHttpTrustClearButton": "모두 지우기",
  "settings.pluginHttpTrustEmpty": "업로드한 추가 신뢰 인증서가 없습니다.",
  "settings.pluginHttpTrustEntryLabel": "신뢰 인증서",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "업로드한 파일에 PEM 인증서 블록이나 DER 인증서가 없습니다.",
  "settings.pluginHttpTrustUploadTrailingText":
    "업로드한 PEM 파일에 인증서가 아닌 예상치 못한 텍스트가 있습니다.",
  "settings.pluginHttpTrustUploadInvalidCertificate":
    "업로드한 인증서를 구문 분석할 수 없습니다.",
  "settings.pluginHttpTrustUploadReadError":
    "업로드한 인증서 파일을 처리할 수 없습니다.",
  "settings.languageChangeTitle": "언어 변경",
  "settings.languageChangeWarning":
    "{{language}}로 변경하면 라이브러리의 모든 도서(이름, 설명, 정렬 제목)에 대한 메타데이터가 새 언어로 다시 다운로드됩니다. 라이브러리 크기에 따라 몇 분 정도 걸릴 수 있습니다. 인터페이스가 즉시 변경됩니다.",
  "settings.languageChangeConfirm": "언어 변경",
  "settings.metadataRehydrationStarted":
    "메타데이터 복원이 시작되었습니다. 제목은 백그라운드에서 업데이트됩니다.",
  "settings.metadataLanguageMismatch":
    "제목과 설명을 다음 언어로 가져옵니다: {{current}}",
  "settings.metadataLanguageApply": "메타데이터에 {{language}} 사용",
  "theme.label": "테마",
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
  "search.requesterPrompt": "볼 만한 작품 검색…",
  "search.requesterHint":
    "제목을 2자 이상 입력한 다음 보고 싶은 작품을 요청하세요.",
  "search.requesterNoMatches":
    "찾을 수 없나요? 철자를 확인하거나 다른 제목으로 검색해 보세요.",
  "search.requesting": "요청 중…",
  "search.addConfigLibrary": "라이브러리",
  "search.addConfigQualityProfile": "품질 프로필",
  "search.addConfigRootFolder": "루트 폴더",
  "search.addConfigSeasonFolder": "시즌 폴더",
  "search.addConfigMinAvailabilityNoReleaseDate":
    "아직 알려진 출시일이 없습니다. 자동 검색은 출시일이 정해질 때까지 기다립니다.",
  "search.addConfigMonitorType": "모니터 유형",
  "search.addConfigNoQualityProfiles": "품질 프로필이 설정되지 않았습니다.",
  "search.seasonFolder.enabled": "활성화",
  "search.seasonFolder.disabled": "비활성화",
  "search.monitorType.monitored": "모니터링됨",
  "search.monitorType.unmonitored": "모니터링되지 않음",
  "search.monitorType.futureEpisodes": "향후 에피소드",
  "search.monitorType.missingAndFutureEpisodes": "누락 + 향후 에피소드",
  "search.monitorType.allEpisodes": "모든 에피소드",
  "search.monitorType.firstSeason": "첫 번째 시즌",
  "search.monitorType.pilot": "파일럿 에피소드",
  "search.monitorType.allSeasonPilots": "모든 시즌의 첫 에피소드",
  "search.monitorType.none": "없음",
  "search.monitorType.advanced": "고급",
  "monitorSelection.seasons": "시즌",
  "monitorSelection.seriesMovies": "시리즈 영화",
  "monitorSelection.specials": "스페셜",
  "monitorSelection.season": "시즌 {{number}}",
  "monitorSelection.seasonNamed": "시즌 {{number}}: {{name}}",
  "monitorSelection.selectAll": "모두 선택",
  "monitorSelection.clear": "지우기",
  "monitorSelection.retry": "다시 시도",
  "monitorSelection.loading": "시즌을 불러오는 중…",
  "monitorSelection.loadFailed": "이 타이틀의 시즌을 불러올 수 없습니다.",
  "monitorSelection.noSeasons": "이 타이틀에 대해 반환된 시즌이 없습니다.",
  "monitorSelection.unavailable":
    "고급 모니터링에는 TVDB 일치가 필요하지만 이 결과에는 없습니다.",
  "monitorSelection.emptyHint": "시즌 또는 시리즈 영화를 하나 이상 선택하세요.",
  "monitorSelection.summaryPrefix": "요청: {{selection}}",
  "monitorSelection.summaryMovies": "영화: {{movies}}",
  "search.adding": "추가 중…",
  "search.facetMovie": "영화",
  "search.facetSeries": "시리즈",
  "search.facetAnime": "애니메이션",
  "search.metadataSearch": "메타데이터 검색",
  "toast.catalogAdded": "카탈로그에 추가됨",
  "toast.catalogAddedAutoSearch": "자동 검색이 대기열에 추가되었습니다.",
  "toast.releaseGrabbed": "릴리스를 받았습니다",
  "toast.titleImported": "타이틀을 가져왔습니다",
  "toast.viewInCatalog": "카탈로그에서 보기",
  "toast.viewInActivity": "활동에서 보기",
  "label.back": "뒤로",
  "label.close": "닫기",
  "label.copy": "복사",
  "label.copied": "복사됨",
  "label.dismiss": "닫기",
  "pwa.offline": "오프라인 상태입니다. 일부 기능을 사용할 수 없습니다.",
  "pwa.updateAvailable":
    "Scryer의 새 버전이 준비되었습니다. 페이지를 다시 불러오면 적용됩니다.",
  "pwa.reload": "다시 불러오기",
  "pwa.installApp": "Scryer 설치",
  "pwa.iosInstallHint":
    '공유 버튼을 누르고 "홈 화면에 추가"를 선택하여 설치하세요.',
  "smgUpgrade.deprecatedTitle": "Scryer 업데이트 권장",
  "smgUpgrade.deprecatedBody":
    "이 Scryer 버전은 곧 지원이 종료됩니다. 계속 사용하려면 빨리 업그레이드하세요.",
  "smgUpgrade.blockedTitle": "Scryer 업데이트 필요",
  "smgUpgrade.blockedBody":
    "이 Scryer 버전은 더 이상 지원되지 않습니다. 계속 사용하려면 지금 업그레이드하세요.",
  "smgUpgrade.minimumVersion": "지원되는 최소 버전: {{version}}",
  "smgUpgrade.deadline": "지원 종료일: {{date}}",
  "smgUpdate.title": "Scryer 업데이트 사용 가능",
  "smgUpdate.body":
    "현재 {{current}}을(를) 실행 중입니다. 최신 버전은 {{latest}}입니다.",
  "smgUpdate.releaseNotes": "릴리스 노트",
  "title.addAndQueue": "타이틀 추가 및 대기열",
  "title.addToCatalog": "카탈로그에 추가",
  "title.name": "타이틀 이름",
  "title.namePlaceholder": "TVDB에서 제목으로 검색",
  "title.facet": "유형",
  "title.manageMovies": "영화 관리",
  "title.manageSeries": "시리즈 관리",
  "title.manageAnime": "애니메이션 관리",
  "title.monitored": "모니터링됨",
  "title.unmonitored": "모니터링되지 않음",
  "title.ended": "끝남",
  "title.continuing": "계속하다",
  "title.upcoming": "예정",
  "title.backToFacet": "{{facet}}로 돌아가기",
  "title.notFound": "제목을 찾을 수 없습니다.",
  "title.noPoster": "포스터 없음",
  "title.addedAt": "{{date}}에 추가됨",
  "title.monitorAction": "모니터링",
  "title.unmonitorAction": "모니터링 해제",
  "title.renameAction": "이름 변경",
  "title.moveAction": "이동",
  "title.filterPlaceholder": "관리 중인 타이틀 필터",
  "title.loading": "데이터 없음",
  "title.noManaged": "이 섹션에 타이틀이 없습니다.",
  "title.statusTemplate": "{{count}}개 타이틀 로드됨.",
  "title.contextPanelTitle": "타이틀 세부 정보",
  "title.contextTitleList": "타이틀 목록",
  "title.contextListDisclosure": "목록",
  "title.showTitleList": "목록 표시",
  "title.sortBy": "정렬 기준",
  "title.sortAscending": "오름차순",
  "title.sortDescending": "내림차순",
  "title.sameFilmAsSeriesMovie":
    "{{titles}}의 시리즈 영화로도 추적되고 있습니다.",
  "title.sameFilmAsMovieTitle": "영화로도 추적되고 있습니다: {{titles}}.",
  "title.sameFilmBeforeAdd":
    "이미 {{titles}}의 시리즈 영화로 추적되고 있습니다.",
  "title.sameFilmMarker": "영화로도 추적됨",
  "title.hideTitleList": "목록 숨기기",
  "title.contextForYouTitle": "내 라이브러리 추천",
  "title.contextForYouTop": "인기",
  "title.contextPopular": "인기",
  "title.contextForYouTopMoviesThisWeek": "이번 주 인기 영화",
  "title.contextForYouTopSeriesThisWeek": "이번 주 인기 시리즈",
  "title.contextForYouTopAnimeThisWeek": "이번 주 인기 애니메이션",
  "title.contextForYouGenre": "{{genre}} 장르를 좋아한다면",
  "title.contextForYouTag": "{{tag}}을(를) 좋아하시니까",
  "title.contextForYouAcclaimed": "호평작 - 라이브러리에 없음",
  "title.contextForYouCompleteCollection": "컬렉션 완성하기",
  "title.contextForYouReasonTop": "라이브러리와 잘 맞는 항목",
  "title.contextForYouReasonWeekly": "이번 주 라이브러리 신호",
  "title.contextForYouReasonGenre": "{{genre}} 취향과 일치",
  "title.contextForYouReasonTag": "{{tag}} 취향과 일치",
  "title.contextForYouReasonAcclaimed": "평점이 높고 라이브러리에 없음",
  "title.contextForYouReasonCollection": "보유한 컬렉션의 일부",
  "title.contextForYouEmptyTitle": "아직 추천이 없습니다",
  "title.contextForYouEmptyBody":
    "타이틀을 추가하거나 스캔하여 이 라이브러리 보기를 만드세요.",
  "title.topBilledCast": "주요 출연진",
  "title.dubCast": "더빙 성우진",
  "title.dubCastLanguage": "언어",
  "title.contextMoreLikeThis": "비슷한 타이틀",
  "title.contextBlockedReleases": "차단된 릴리스",
  "title.clearBlockedRelease": "차단 목록에서 {{releaseName}} 제거",
  "title.clearBlockedReleaseHint":
    "이 릴리스를 차단 목록에서 제거하여 다시 받을 수 있게 합니다",
  "title.markedBadFile": "불량으로 표시됨",
  "title.badFileEntry": "불량 파일({{size}})",
  "title.unmarkBadFile": "불량 파일 {{releaseName}} 표시 해제",
  "title.unmarkBadFileAction": "불량 표시 해제",
  "title.unmarkBadFileHint":
    "같은 콘텐츠를 다시 가져올 수 있도록 이 파일의 표시를 해제합니다.",
  "title.contextAdded": "추가됨",
  "title.columns": "열",
  "title.toggleColumns": "열 표시 전환",
  "title.table.groupCore": "기본",
  "title.table.groupRatings": "평점",
  "title.table.groupMedia": "미디어",
  "title.table.groupOperational": "운영",
  "title.table.facet": "유형",
  "title.table.library": "라이브러리",
  "title.table.monitored": "모니터링됨",
  "title.table.qualityTier": "품질",
  "title.table.profile": "프로필",
  "title.table.episodes": "에피소드",
  "title.table.year": "연도",
  "title.table.runtime": "러닝타임",
  "title.table.avgRuntime": "평균 러닝타임",
  "title.table.episodeProgressTooltip": "에피소드 {{owned}} / {{total}}",
  "title.table.episodeProgressExpectedTooltip":
    "에피소드 {{onDisk}} / {{expected}}(전체: {{total}})",
  "title.table.status": "상태",
  "title.table.root": "루트",
  "title.table.popularity": "인기도",
  "title.table.resolution": "해상도",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "오디오 코덱",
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
  "libraryGraph.builtByDiscoverySync":
    '그래프는 "추천 동기화" 작업이 생성합니다.',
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
  "title.bulkSelectionCount": "{{count}}개 선택됨",
  "title.bulkSelectionPanelTitle": "일괄 선택",
  "title.bulkEditTitle": "선택한 타이틀 편집",
  "title.bulkEditDescription":
    "선택한 타이틀 {{count}}개에 변경 사항을 적용합니다.",
  "title.bulkDeleteTitle": "선택한 타이틀 삭제",
  "title.bulkDeleteDescription":
    "선택한 타이틀 {{count}}개를 카탈로그에서 제거합니다.",
  "title.bulkRenameTitle": "선택한 타이틀 이름 변경",
  "title.bulkRenameDescription":
    "선택한 타이틀 {{count}}개의 이름 변경을 미리 보고 적용합니다.",
  "title.selectTitle": "{{name}} 선택",
  "title.menuOpen": "열기",
  "title.menuSelect": "선택",
  "title.menuDeselect": "선택 해제",
  "title.menuActionsFor": "{{name}} 작업",
  "title.selectAllTitles": "표시된 모든 타이틀 선택",
  "title.seasonMonitored": "시즌 모니터링 중",
  "title.episodeMonitored": "에피소드 모니터링 중",
  "title.seriesMovieMonitored": "시리즈 영화 모니터링 중",
  "title.deleteFilesOnDisk": "디스크에서 파일 삭제",
  "title.seasonsAndEpisodes": "시즌 및 에피소드",
  "title.noTrackedSeasons": "이 작품에서는 아직 모니터링 중인 시즌이 없습니다.",
  "title.fetchingData": "데이터를 가져오는 중",
  "title.files": "파일",
  "title.noFilesTracked": "추적 중인 파일이 없습니다.",
  "title.noFilesTrackedHint":
    "디스크에 있는 파일을 감지하려면 라이브러리 스캔을 실행하세요.",
  "title.configureRootFoldersHint":
    "이 라이브러리를 스캔하기 전에 패싯 설정에서 루트 데이터 폴더를 구성하세요.",
  "title.invalidRootFoldersTitle": "하나 이상의 루트 폴더가 올바르지 않습니다.",
  "title.invalidRootFoldersHint":
    "라이브러리 스캔을 실행하기 전에 미디어 유형 설정에서 구성된 루트 데이터 폴더를 수정하세요.",
  "title.configureRootFoldersButton": "루트 데이터 폴더 구성",
  "title.descriptionUnavailable": "설명이 없습니다.",
  "title.canon": "정사",
  "title.mixed": "혼합",
  "title.specials": "스페셜",
  "title.seasonNumber": "시즌 {{number}}",
  "title.episodeRange": "에피소드 {{start}} - {{end}}",
  "title.episodeCountOne": "에피소드 {{count}}개",
  "title.episodeCountOther": "에피소드 {{count}}개",
  "title.contextReleaseSearchSummary":
    "릴리스 {{releaseCount}}개 · 인덱서 {{indexerCount}}개 검색함",
  "title.contextReleaseSearchProgress":
    "릴리스 {{releaseCount}}개 · 인덱서 {{done}}/{{total}}",
  "title.contextReleaseSearchSummaryDetailed":
    "릴리스 {{releaseCount}}개 · 인덱서 {{searched}}/{{total}}개 검색함",
  "title.contextReleaseSearchIndexerFailures":
    "인덱서 {{count}}개 실패: {{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "인덱서 {{count}}개 건너뜀: {{names}}",
  "title.contextReleaseSearchIndexerPartlySearched":
    "쿼리 한도를 넘어 일부만 검색한 인덱서 {{count}}개: {{names}}",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}: {{seconds}}초 후 다시 요청 가능",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "유즈넷 릴리스 {{count}}개 숨김, 활성화된 유즈넷 다운로드 클라이언트 없음: {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "토렌트 릴리스 {{count}}개 숨김, 활성화된 토렌트 다운로드 클라이언트 없음: {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "직접 다운로드 릴리스 {{count}}개 숨김, 활성화된 HTTP 다운로드 클라이언트 없음: {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "유즈넷 릴리스 {{count}}개 숨김, 활성화된 다운로드 클라이언트의 플러그인이 로드되지 않음: {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "토렌트 릴리스 {{count}}개 숨김, 활성화된 다운로드 클라이언트의 플러그인이 로드되지 않음: {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "직접 다운로드 릴리스 {{count}}개 숨김, 활성화된 다운로드 클라이언트의 플러그인이 로드되지 않음: {{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "릴리스 {{count}}개 숨김, 받아 줄 활성 다운로드 클라이언트 없음: {{names}}",
  "title.noReleasesFound": "{{name}}에 대한 릴리스를 찾지 못했습니다.",
  "title.searchNeedsDownloadClientTitle":
    "검색에는 다운로드 클라이언트가 필요합니다",
  "title.searchNeedsDownloadClientDescription":
    "이 타이틀 페이지에서 검색 또는 수동 검색을 사용하기 전에 다운로드 클라이언트를 하나 이상 구성하세요.",
  "title.searchNeedsDownloadClientAction": "다운로드 클라이언트 열기",
  "title.qualityProfile": "품질 프로필",
  "title.rootFolder": "루트 폴더",
  "title.catalogFilters.allRootFolders": "모든 루트 폴더",
  "title.catalogFilters.selectedCount": "{{count}}개 선택됨",
  "title.catalogFilters.minimumYear": "최소 공개 연도",
  "title.catalogFilters.maximumYear": "최대 공개 연도",
  "title.catalogFilters.loadError": "필터 옵션을 새로 고칠 수 없습니다.",
  "title.catalogFilters.retry": "필터 옵션 다시 시도",
  "title.defaultRootFolder": "기본값 ({{path}})",
  "title.inheritDefault": "기본값 상속",
  "title.inheritQualityProfile": "상속 ({{name}})",
  "title.monitoredSection": "모니터링 중인 {{facet}}",
  "title.searchReleasesAction": "릴리스 검색",
  "title.queueLatest": "최신 대기열",
  "search.addConfigRequiredAudio": "필수 오디오 언어",
  "search.addConfigPreferredAudio": "선호 오디오 언어",
  "search.addConfigAudioChoose": "언어 선택",
  "search.addConfigAudioRequireNone": "필수 없음",
  "search.addConfigInheritLibrary": "라이브러리 상속",
  "title.preferredAudioLanguages": "선호 오디오 언어",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Scryer가 인식하지 못하는 오디오 언어입니다.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "자동 백업에는 백업 키가 필요합니다.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "자동 백업이 켜져 있는 동안에는 자동 백업 키를 지울 수 없습니다. 먼저 자동 백업을 끄세요.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "자동 백업 키는 같은 요청에서 교체와 삭제를 동시에 할 수 없습니다.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "자동 백업 키는 공백이 아닌 문자 8자 이상이어야 합니다.",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID":
    "백업 경로는 디렉터리여야 합니다.",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE":
    "백업 경로에 쓸 수 없습니다.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "이 품질 프로필은 전역 기본값이므로 제거할 수 없습니다.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "라이브러리가 요청에 이 품질 프로필을 허용하고 있어 제거할 수 없습니다.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "라이브러리가 이 품질 프로필을 사용하고 있어 제거할 수 없습니다.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "이 품질 프로필은 미디어 유형에 구성된 프로필이므로 제거할 수 없습니다.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "대기 중인 미디어 요청이 이 품질 프로필을 사용하고 있어 제거할 수 없습니다.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "타이틀이 이 품질 프로필을 사용하고 있어 제거할 수 없습니다.",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "신뢰할 수 있는 프록시의 저장과 초기화를 동시에 할 수 없습니다.",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "카탈로그 보기 열은 저장된 기기 종류 및 유형과 일치해야 합니다.",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "신뢰할 수 있는 인증서 번들에 읽을 수 있는 X.509 인증서가 없습니다.",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "양식 로그인을 활성화하기 전에 기본 admin 비밀번호를 변경하세요.",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "양식 로그인을 활성화하기 전에 활성화된 전체 관리자 로그인을 구성하세요.",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "수렴 주기당 범위 상한은 1 이상이어야 합니다.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "이 미디어 유형에는 기본 라이브러리가 없습니다.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "영화 기본 가용성은 announced, in_cinemas, released 중 하나여야 합니다.",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED":
    "지연 프로필 ID가 필요합니다.",
  "error.reason.SETTINGS_DELAY_PROFILE_FACETS_UNREADABLE":
    "이 지연 프로필이 제한된 미디어 유형을 읽을 수 없습니다. 활성화하기 전에 미디어 유형을 선택하세요.",
  "error.reason.SETTINGS_DELAY_PROFILE_FACET_INVALID":
    "이 지연 프로필에는 Scryer가 인식하는 미디어 유형만 선택하세요.",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "지연 프로필이 알 수 없는 라이브러리를 지정합니다.",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND":
    "지연 프로필을 찾을 수 없습니다.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "각 다운로드 클라이언트 라우팅 항목에는 다운로드 클라이언트를 지정해야 합니다.",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "신뢰할 수 있는 인증서 항목마다 X.509 인증서가 정확히 하나 있어야 합니다.",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY":
    "백업 디렉터리를 만들지 못했습니다.",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "신뢰할 수 있는 인증서의 뒤쪽 PEM 내용을 구문 분석하지 못했습니다.",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "신뢰할 수 있는 인증서 PEM 블록을 구문 분석하지 못했습니다.",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "백업 경로 확인용 파일을 제거하지 못했습니다.",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "로그인 없이 실행하면 기본 admin 계정을 사용하므로 SCRYER_DISABLE_DEFAULT_ADMIN이 true인 동안에는 양식 로그인을 끌 수 없습니다. 먼저 해당 설정을 제거하고 다시 시작하세요.",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "기록 보존 기간은 1일 이상이어야 합니다.",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "이미지 캐시 최대 크기는 1MiB 이상이어야 합니다.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "각 인덱서 라우팅 항목에는 인덱서를 지정해야 합니다.",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "언어는 문자, 숫자 또는 하이픈으로 된 16자 이하의 언어 코드여야 합니다.",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED":
    "이 라이브러리에 접근할 권한이 없습니다.",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND": "라이브러리를 찾을 수 없습니다.",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "제한값은 필수이며 0보다 커야 합니다.",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "미디어 설정 변경이 하나 이상 필요합니다.",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "메타데이터 언어는 eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces, rus 중 하나여야 합니다.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "‘특별편 및 OVA 모니터링’은 애니메이션 라이브러리에서만 사용할 수 있습니다.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_NOT_VALID_FOR_MOVIES":
    "특별편 모니터링은 영화에서 사용할 수 없습니다.",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "영화 표 설정에는 에피소드 열을 포함할 수 없습니다.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "영화 공개 상태 설정에는 영화 라이브러리가 필요합니다.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "영화 공개 상태 설정에는 movie 범위가 필요합니다.",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "영화 개봉 시장은 두 글자 ISO-3166 국가 코드여야 합니다.",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "인터프리터는 절대 경로이거나 경로 구분자가 없는 명령 이름이어야 합니다.",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "색상은 #RRGGBB 형식의 16진수 색상이어야 합니다.",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "비밀번호 최소 길이는 8 이상이어야 합니다.",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "권한 그룹이 올바르지 않습니다. 숫자 그룹 ID가 허용 범위를 벗어났습니다.",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "이 설정이 글로벌에서 상속하지 않을 때는 페르소나를 선택하세요.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "‘가져오기 시 .plexmatch 작성’은 시리즈와 애니메이션에서만 사용할 수 있습니다.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "‘가져오기 시 .plexmatch 작성’은 시리즈 및 애니메이션 라이브러리에서만 사용할 수 있습니다.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED": "품질 프로필이 필요합니다.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "이 설정이 글로벌에서 상속하지 않을 때는 품질 프로필을 선택하세요.",
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "두 품질 프로필 ID가 대소문자만 다릅니다.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "대소문자만 다른 프로필 ID가 있어 이 품질 프로필 ID가 모호합니다.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "품질 프로필 ID가 필요합니다.",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND":
    "품질 프로필을 찾을 수 없습니다.",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN":
    "알 수 없는 품질 프로필입니다.",
  "error.reason.SETTINGS_RECYCLE_BIN_FREE_SPACE_THRESHOLD_OUT_OF_RANGE":
    "휴지통 여유 공간 임계값이 범위를 벗어났습니다.",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "휴지통 경로가 안전하지 않거나 관리 중인 미디어와 겹칩니다.",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "휴지통 보관 기간은 1~3650일이어야 합니다.",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "알 수 없는 요청 품질 프로필이 있습니다.",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "재수렴 백스톱 값은 음수일 수 없습니다.",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED":
    "루트 폴더 경로가 필요합니다.",
  "error.reason.SETTINGS_ROOT_REQUIRED": "루트 폴더가 하나 이상 필요합니다.",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "시즌 폴더는 시리즈 및 애니메이션 라이브러리에서만 사용할 수 있습니다.",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "시즌 폴더 템플릿은 시리즈와 애니메이션에서만 지원됩니다.",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "세션 유지 기간은 1~365일이어야 합니다.",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "이 설정 값이 올바르지 않습니다. 권한 마스크는 3자리 또는 4자리 8진수여야 합니다.",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "소스가 필요합니다.",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "자막 최소 점수 비율은 0~100 사이여야 합니다.",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "자막 검색 간격은 1시간 이상이어야 합니다.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "자막 동기화 최대 오프셋은 음수일 수 없습니다.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "자막 동기화 임곗값 비율은 0~100 사이여야 합니다.",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "표 열 순서는 0 이상이어야 합니다.",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED":
    "지원되지 않는 표 열이 있습니다.",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "타이틀 이미지 캐시 새로 고침이 이미 실행 중입니다.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "신뢰할 수 있는 인증서 번들에는 PEM으로 인코딩된 X.509 인증서가 있어야 합니다.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "신뢰할 수 있는 인증서 번들에는 X.509 인증서 PEM 블록만 넣을 수 있습니다.",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "미디어 유형을 하나 이상 표시해야 합니다.",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED":
    "미디어 유형을 하나 이상 켜 두어야 합니다.",
  "error.reason.SETTINGS_ADULT_CONTENT_NOT_ALLOWED":
    "이 인스턴스에서는 성인 콘텐츠가 허용되지 않습니다.",
  "error.reason.SETTINGS_FACET_DISABLED":
    "이 인스턴스에서는 이 미디어 유형이 꺼져 있습니다.",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "표의 열 설정에 같은 열이 두 번 이상 있습니다.",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "품질 프로필을 볼 권한이 없습니다.",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "휴지통 설정을 볼 권한이 없습니다.",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "검증 설정을 볼 권한이 없습니다.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "압축 파일 플러그인이 이 자막 압축 형식을 지원하지 않습니다.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "압축 파일 플러그인의 출력이 출력 루트를 벗어났습니다.",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "자막 압축 파일에 지원되는 자막 파일이 없습니다.",
  "error.reason.SUBTITLES_EXISTING_SUBTITLE_NOT_DOWNLOADED":
    "Scryer가 다운로드하지 않은 자막이 이미 그 경로에 있습니다. 그대로 두었습니다.",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "파일이 너무 작아 자막용 파일 해시를 계산할 수 없습니다.",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND":
    "미디어 파일을 찾을 수 없습니다.",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "활성화된 자막 제공자가 구성되어 있지 않습니다.",
  "error.reason.SUBTITLES_PROFILE_CUTOFF_NOT_IN_PROFILE":
    "컷오프는 프로필의 언어 중 하나여야 합니다.",
  "error.reason.SUBTITLES_PROFILE_DEFAULT_NOT_DELETABLE":
    "기본 자막 프로필은 삭제할 수 없습니다.",
  "error.reason.SUBTITLES_PROFILE_IN_USE":
    "이 자막 프로필은 아직 라이브러리나 타이틀에 할당되어 있습니다.",
  "error.reason.SUBTITLES_PROFILE_NAME_REQUIRED":
    "자막 프로필에는 이름이 필요합니다.",
  "error.reason.SUBTITLES_PROFILE_NAME_TAKEN":
    "다른 자막 프로필이 이미 이 이름을 사용합니다.",
  "error.reason.SUBTITLES_PROFILE_NOT_FOUND": "자막 프로필을 찾을 수 없습니다.",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "자막 사이드카 파일은 심볼릭 링크일 수 없습니다.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "자막 압축 파일에 파일이 너무 많습니다.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "자막 압축 파일에 순위가 같은 자막 파일이 여러 개 있습니다.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "자막 아티팩트에 파일이 너무 많습니다.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "자막 아티팩트가 중첩 또는 입력 제한을 초과합니다.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "자막 아티팩트의 압축을 풀면 128MiB 제한을 넘습니다.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "지원되지 않는 자막 아티팩트 형식입니다.",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED":
    "지원되지 않는 자막 형식입니다.",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "자막 언어 코드가 올바르지 않습니다.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "이 제공자 유형을 지원하는 자막 플러그인이 설치되어 있지 않습니다.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "자막 제공자 구성 필드를 하나 이상 입력해야 합니다.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "자막 제공자 설정은 올바른 JSON 객체여야 합니다.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "자막 제공자 구성 이름은 비워 둘 수 없습니다.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "자막 제공자 구성을 찾을 수 없습니다.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "이 자막 제공자는 설정되어 있지 않습니다.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "자막 제공자 유형은 비워 둘 수 없습니다.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "내용을 검사하는 동안 자막 사이드카 파일이 변경되었습니다.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "자막 사이드카 파일이 내용 검사 크기 제한을 초과합니다.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "자막 사이드카는 일반 파일이어야 합니다.",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "타이틀을 찾을 수 없습니다.",
  "error.reason.TITLE_NOT_FOUND": "타이틀을 찾을 수 없습니다.",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "수명 주기 검색에는 해당 획득 작업 실행에 대해 수락된 접수 확인이 필요합니다.",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "수동 정리에는 타이틀과 미디어 유형이 필요합니다.",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "다운로드가 재시도 조정을 기다리고 있습니다.",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "재시도 중에 다운로드 연결이 변경되었습니다. 조정이 필요합니다.",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "이 다운로드에는 아직 고정된 식별 정보가 없어 소스를 계속 보존합니다.",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "다운로드 재시도가 더 이상 이 작업을 소유하지 않습니다.",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "다운로드 제출 내역을 찾을 수 없습니다.",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND": "가져오기를 찾을 수 없습니다.",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "소스 해제를 요청하는 동안 가져오기가 변경되었습니다. 대기열을 새로 고치세요.",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "가져오기 재시도 대상 다운로드를 찾을 수 없습니다.",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "이 다운로드는 아직 가져오는 중입니다. 가져오기가 끝나면 소스를 해제하세요.",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "이 다운로드의 다른 가져오기가 소스를 붙잡고 있습니다. 대기열을 새로 고치세요.",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND": "작업을 찾을 수 없습니다.",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "비밀번호 재시도가 조정을 기다리고 있습니다. 연결은 유지됩니다.",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "재시도 응답이 다른 다운로드의 것입니다. 조정이 필요합니다.",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "재시도 응답이 관찰된 진행 상황과 충돌합니다. 조정이 필요합니다.",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "소스 정리가 이미 이 다운로드를 담당하고 있습니다.",
  "error.ruleUnknownInputPath":
    "알 수 없는 규칙 입력 경로입니다: {{path}}. 문서화된 필드를 선택하세요.",
  "error.ruleDynamicInputPath":
    "이 규칙 입력 경로는 정적으로 해석할 수 없습니다: {{path}}. 필드 이름을 직접 지정하세요.",
  "error.rulePackageRequired": "규칙은 할당된 패키지를 선언해야 합니다.",
  "error.ruleInputImportUnsupported":
    "규칙 입력을 다른 이름으로 가져오지 말고 직접 참조하세요.",
  "error.ruleActionValueNotLiteral":
    "이 헤드에는 일반 리터럴을 지정하세요. 따옴표로 묶은 문자열, set_lease_days에는 정수, 태그 및 오디오 언어 헤드에는 따옴표로 묶은 문자열 목록을 사용합니다.",
  "error.ruleActionValueInvalid":
    "이 헤드의 값이 올바르지 않습니다. 이름은 비워 둘 수 없고, 태그는 올바른 태그 레이블이어야 하며, 임대 기간은 0~3650일이고, 모니터링과 언어 값은 Scryer가 제공하는 값이어야 합니다.",
  "error.ruleActionUnknownQualityProfile":
    "이 이름의 품질 프로필이 없어 규칙이 적용할 수 없습니다.",
  "error.ruleActionUndefinedTag":
    "이 태그는 설정 › 태그에 정의되어 있지 않아 규칙이 적용될 때 제외됩니다.",
  "settings.regoSnippet.shapeRequest":
    "조건이 참일 때 승인이 기록할 임대 기간을 설정합니다.",
  "settings.regoSnippet.tagRequest":
    "조건이 참일 때 요청된 타이틀에 태그를 지정합니다.",
  "error.ruleHostHelperRedefined":
    "days_since는 Scryer가 제공하므로 다시 정의할 수 없습니다. 직접 만든 헬퍼에는 다른 이름을 지정하세요.",
  "error.ruleUnreferencedRule":
    "이 규칙은 작업이 아니며 소스의 다른 곳에서도 사용하지 않습니다. 작업으로 의도했다면 철자를 확인하세요.",
  "error.ruleMatchRequired":
    "이 수명 주기 매처에 불리언 match 규칙을 정의하세요.",
  "error.ruleVoteRequired":
    "이 요청 규칙에 투표(approve, deny 또는 manual), 승인을 조정하는 값 또는 add_tags를 정의하세요.",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "작업과 작업 시퀀스 중 하나만 선택하세요.",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED":
    "작업 또는 작업 시퀀스를 선택하세요.",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "시퀀스를 만들려면 작업 시퀀스 입력을 사용하세요.",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "작업 시퀀스 스키마 버전은 음수일 수 없습니다.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "모니터링 해제 단계에는 하위 항목 옵션만 지정할 수 있습니다.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "모니터링 해제 단계에 하위 항목을 포함할지 선택하세요.",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "품질 프로필 단계에는 대상 프로필만 지정할 수 있습니다.",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "이 단계의 대상 품질 프로필을 선택하세요.",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "검색 단계에는 검색 조건만 지정할 수 있습니다.",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "이 단계의 검색 조건을 선택하세요.",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "태그 단계에는 태그만 지정할 수 있습니다.",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED": "이 단계의 태그를 선택하세요.",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "이 작업 단계는 매개변수를 받지 않습니다.",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "미리 보기 임대 기간과 무제한 임대 중 하나만 선택하세요.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "발표됨, 극장 개봉, 출시됨 중에서 공개 상태를 선택하세요.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "최소 공개 상태는 영화에만 설정할 수 있습니다.",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "시즌 폴더는 시리즈나 애니메이션에만 설정할 수 있습니다.",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "릴리스 번호 체계는 시리즈나 애니메이션에만 설정할 수 있습니다.",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "라이브러리 번호 체계는 시리즈나 애니메이션에만 설정할 수 있습니다.",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "고급 모니터링은 시리즈나 애니메이션에만 설정할 수 있습니다.",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "고급 모니터링할 시즌 또는 시리즈 영화를 하나 이상 선택하세요.",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "시즌이나 시리즈 영화를 선택하려면 고급 모니터링을 사용하세요.",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "지원되는 메타데이터 언어를 선택하세요.",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "검색 옵션은 최대 32개까지 선택할 수 있습니다.",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "검색 별칭은 제어 문자 없이 1~200자여야 합니다.",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "구성된 라이브러리 루트를 선택하세요.",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "타이틀 라이브러리에 속한 루트를 선택하세요.",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE":
    "타이틀 라이브러리를 사용할 수 없습니다.",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "지원되는 검색 언어를 선택하세요.",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID":
    "구성은 올바른 JSON이어야 합니다.",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "알림 구성은 올바른 JSON이어야 합니다.",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "미디어 서버 로그인을 사용하기 전에 양식 로그인을 사용하도록 설정하세요.",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "이 작업에는 OAuth 세션을 사용하세요.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING": "디렉터리가 없습니다.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE":
    "디렉터리를 읽을 수 없습니다.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE":
    "디렉터리를 열 수 없습니다.",
  "error.reason.INTERFACE_RULE_ACTION_INVALID":
    "수명 주기 작업 정의가 올바르지 않습니다.",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID":
    "요청 규칙 샘플이 올바르지 않습니다.",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "자동 검색에는 찾는 항목 필터 없이 타이틀과 선택적 시즌이 필요합니다.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE":
    "절대 디렉터리 경로를 선택하세요.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY": "디렉터리를 선택하세요.",
  "lists.refusal.routeAudioLanguageUnknown":
    "경로의 오디오 언어를 Scryer가 인식하지 못합니다.",
  "lists.refusal.syncCapInvalid":
    "동기화당 최대 타이틀 수는 1 이상이어야 합니다.",
  "lists.refusal.disabled": "이 목록은 꺼져 있습니다. 동기화하려면 켜세요.",
  "lists.refusal.exclusionIdsRequired":
    "제외 항목에는 ID가 하나 이상 필요합니다.",
  "lists.refusal.exclusionTitleRequired": "제외 항목에는 타이틀이 필요합니다.",
  "lists.refusal.accountRequired": "연결된 계정을 선택하세요.",
  "lists.refusal.accountReconnectRequired":
    "계속 사용하려면 이 계정을 다시 연결하세요.",
  "lists.refusal.accountProviderMismatch":
    "해당 계정은 다른 제공자의 계정입니다.",
  "lists.refusal.accountIdentityMissing":
    "제공자가 누구의 계정인지 알려 주지 않았습니다. 다시 연결하세요.",
  "lists.refusal.accountIdentityUnverified":
    "계정을 확인할 수 없습니다. 다시 연결하세요.",
  "lists.refusal.accountLinkingUnsupported":
    "이 제공자는 계정 연결을 지원하지 않습니다.",
  "lists.refusal.accountLinkOriginInvalid":
    "이 주소에서는 계정 연결을 시작할 수 없습니다.",
  "lists.refusal.accountLinksTooMany":
    "완료를 기다리는 계정 연결이 너무 많습니다. 하나를 완료하거나 만료될 때까지 기다린 다음 다시 연결하세요.",
  "lists.refusal.accountLinkResultInvalid":
    "제공자의 응답을 사용할 수 없습니다. 연결을 다시 시작하세요.",
  "lists.refusal.accountLinkIssuerInvalid":
    "응답이 제공자에게서 온 것이 아닙니다. 연결을 다시 시작하세요.",
  "lists.refusal.accountKeyUnsupported":
    "이 제공자의 계정은 키로 연결하지 않습니다.",
  "lists.refusal.accountKeyRequired":
    "이 제공자는 사용자 본인의 키로 연결하는데, 설치된 제공자 플러그인이 키를 요청하지 않습니다. 관리자가 플러그인을 업데이트해야 합니다.",
  "lists.refusal.accountKeyInvalid":
    "키 형식이 아닌 것 같습니다. 공백 없이 한 줄로 붙여 넣으세요.",
  "lists.refusal.accountKeyRejected":
    "제공자가 해당 키를 받아들이지 않았습니다. 전체를 복사했는지 확인한 다음 다시 시도하세요.",
  "lists.refusal.accountAuthUnavailable":
    "이 서버에서는 계정 연결을 사용할 수 없습니다.",
  "lists.refusal.accountAuthAccessDenied":
    "제공자가 접근을 허용하지 않았습니다. 다시 연결하고 요청을 승인하세요.",
  "lists.refusal.accountAuthAuthorizationFailed":
    "제공자가 승인을 받아들이지 않았습니다. 연결을 다시 시작하세요.",
  "lists.refusal.accountAuthBusy":
    "Scryer가 지금 너무 많은 계정 연결을 처리하고 있습니다. 잠시 후 다시 시도하세요.",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "Scryer 로그인 서비스가 이 서버를 확인할 수 없습니다. 몇 분 후 다시 시도하세요. 계속 발생하면 관리자가 서버 시계가 정확한지, 인터넷에 연결할 수 있는지 확인해야 합니다.",
  "lists.refusal.accountAuthInvalidProviderApp":
    "이 서버 자체의 제공자 앱에 설정된 콜백 주소가 Scryer를 연 주소와 일치하지 않습니다. 관리자가 제공자 설정에서 수정해야 합니다.",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "제공자의 응답을 사용할 수 없습니다. 연결을 다시 시작하세요.",
  "lists.refusal.accountAuthInvalidRequest":
    "연결 요청을 사용할 수 없습니다. 연결을 다시 시작하세요.",
  "lists.refusal.accountAuthProviderNotConfigured":
    "이 제공자는 아직 계정 연결용으로 설정되지 않았습니다. 관리자가 제공자 설정을 마쳐야 합니다.",
  "lists.refusal.accountAuthProviderRejected":
    "제공자가 연결을 거부했습니다. 연결을 다시 시작하세요.",
  "lists.refusal.accountAuthProviderUnavailable":
    "제공자가 지금 응답하지 않습니다. 나중에 다시 시도하세요.",
  "lists.refusal.accountAuthRateLimited":
    "제공자가 Scryer에 속도를 늦추도록 요청했습니다. 1분 기다린 다음 다시 시도하세요.",
  "lists.refusal.accountAuthReconnectRequired":
    "제공자가 더 이상 이 로그인을 받아들이지 않습니다. 연결을 다시 시작하세요.",
  "lists.refusal.accountAuthRelayUnavailable":
    "Scryer 로그인 서비스가 지금 응답하지 않습니다. 나중에 다시 시도하세요.",
  "lists.refusal.accountAuthTransportUnavailable":
    "이 서버가 제공자에 연결할 수 없습니다. 인터넷 연결을 확인한 다음 다시 시도하세요.",
  "lists.refusal.accountAuthUnsupported":
    "이 제공자의 계정은 이 방식으로 연결할 수 없습니다.",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "이 제공자는 자체 앱을 사용하지 않습니다. 관리자가 제공자 설정에서 제거해야 합니다.",
  "lists.refusal.providerAppUnsupported":
    "이 제공자는 자체 앱을 사용하지 않습니다.",
  "lists.refusal.providerAppRedirectInvalid":
    "리디렉션 URI가 올바른 URL이 아닙니다.",
  "lists.refusal.providerAppIncomplete":
    "제공자 앱에는 클라이언트 ID, 제공자가 요구하는 경우 시크릿, 올바른 계정 콜백 URI가 필요합니다.",
  "requests.requestedAudioLanguages": "요청한 오디오 언어",
  "requests.requestedRequiredAudio": "필수: {{languages}}",
  "requests.requestedPreferredAudio": "선호: {{languages}}",
  "requests.requestedMonitorType": "요청된 모니터링",
  "requests.libraryDefaultProfile": "라이브러리 기본값",
  "requests.updated": "업데이트됨",
  "requests.status.pending": "대기 중",
  "requests.status.approved": "승인됨",
  "requests.status.canceled": "취소됨",
  "status.requestApproved": "{{name}}을(를) 승인했습니다.",
  "status.requestApprovedSearchFailed":
    "{{name}}을(를) 승인했지만 찾는 항목 검색을 대기열에 넣지 못했습니다: {{error}}",
  "status.requestDismissed": "{{name}}의 요청을 거절했습니다.",
  "status.requestUpdated": "{{name}}의 요청을 업데이트했습니다.",
  "status.requestCanceled": "{{name}}의 요청을 취소했습니다.",
  "title.requiredAudioLanguages": "필수 오디오 언어",
  "title.originalAudioLanguagePerTitle": "원어(제목별)",
  "title.requiredAudioLanguagesFacetInfo":
    "이러한 언어는 이 패싯에 대한 릴리스 선택 및 가져오기 검증 중에 적용됩니다.",
  "title.fixMatchHeading": "메타데이터 일치 수정",
  "title.fixMatchAction": "일치 수정",
  "title.fixMatchDescriptionMovie":
    "이 영화의 TVDB 일치를 바로잡습니다. 로컬 타이틀과 폴더 이름은 그대로 유지됩니다.",
  "title.fixMatchDescriptionSeries":
    "이 타이틀에 대한 TVDB 일치를 복구합니다. 로컬 제목과 폴더 이름 지정은 동일하게 유지됩니다.",
  "title.fixMatchDialogTitle": "일치 수정",
  "title.fixMatchDialogDescription":
    "{{name}}에 대한 TVDB 일치를 복구합니다. 로컬 제목과 폴더 이름은 동일하게 유지됩니다. 시리즈와 애니메이션은 내부적으로 시즌과 에피소드를 재구성합니다.",
  "title.fixMatchUnnamed": "이 타이틀",
  "title.fixMatchSearchPlaceholder": "TVDB 타이틀 검색",
  "title.fixMatchCurrentTvdbId": "현재 TVDB ID",
  "title.fixMatchCurrentTvdbNone": "없음",
  "title.fixMatchSearching": "메타데이터 검색 중…",
  "title.fixMatchNoResults": "일치하는 메타데이터가 없습니다.",
  "title.fixMatchSelected": "선택됨",
  "title.fixMatchChoose": "선택",
  "title.fixMatchApplying": "일치 수정 중…",
  "title.fixMatchApply": "일치 적용",
  "title.fixMatchSearchFailed": "메타데이터를 검색하지 못했습니다.",
  "title.fixMatchApplyFailed": "타이틀 일치를 수정하지 못했습니다.",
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
  "pendingImports.ownershipConflictHelp":
    "이 타이틀은 {{folder}}에 할당되어 있습니다. 이 폴더의 파일을 그곳으로 옮기거나 중복 폴더를 삭제한 다음 다시 스캔하세요.",
  "pendingImports.bindEpisodes": "에피소드 연결",
  "pendingImports.bindPreviewLoadFailed":
    "연결 미리 보기를 불러오지 못했습니다",
  "pendingImports.bindFailed": "대기 중인 가져오기를 연결하지 못했습니다.",
  "pendingImports.selectAtLeastOneEpisode": "에피소드를 하나 이상 선택하세요.",
  "pendingImports.loadingEpisodeBindings": "에피소드 연결을 불러오는 중...",
  "pendingImports.parsedHints": "분석된 힌트:",
  "pendingImports.parsedHintSeason": " 시즌 {{season}}",
  "pendingImports.parsedHintEpisodes": " • 에피소드 {{episodes}}",
  "pendingImports.parsedHintAbsolute": " • 절대 번호 {{absolute}}",
  "pendingImports.useSuggested": "제안 사용",
  "pendingImports.specials": "스페셜",
  "pendingImports.seasonNumber": "시즌 {{number}}",
  "pendingImports.selectSeason": "시즌 선택",
  "pendingImports.bindSelectedEpisodes": "선택한 에피소드 연결",
  "pendingImports.episodeNumberLabel": "에피소드 {{number}}",
  "pendingImports.title": "보류 중인 수입품",
  "pendingImports.description":
    "올바른 메타데이터 일치를 선택하여 {{facet}}에 대한 일치하지 않는 디스크 항목을 해결하세요.",
  "pendingImports.unresolvedCountOne": "미해결 1개",
  "pendingImports.unresolvedCountOther": "미해결 {{count}}개",
  "pendingImports.loading": "대기 중인 가져오기 로드 중…",
  "pendingImports.loadFailed": "대기 중인 가져오기를 로드하지 못했습니다.",
  "pendingImports.empty": "이 속성에 대해 보류 중인 가져오기가 없습니다.",
  "pendingImports.path": "경로",
  "pendingImports.searchPlaceholder": "메타데이터 제목 검색",
  "pendingImports.searchYearLabel": "연도",
  "pendingImports.searchYearPlaceholder": "연도",
  "pendingImports.searchYearClear": "연도 지우기",
  "pendingImports.searchYearHint":
    "연도는 스캔에서 가져온 값입니다. 파일 이름의 연도가 틀렸다면 지워서 검색 범위를 넓히세요.",
  "pendingImports.searching": "메타데이터 검색 중…",
  "pendingImports.searchFailed": "메타데이터를 검색하지 못했습니다.",
  "pendingImports.searchRequestFailed": "메타데이터 검색 실패: {{error}}",
  "pendingImports.noSearchResults": "일치하는 메타데이터가 없습니다.",
  "pendingImports.searchAction": "검색 및 일치",
  "pendingImports.match": "일치",
  "pendingImports.alreadyInLibrary": "이미 이 라이브러리에 있음",
  "pendingImports.attachToExistingTitle": "기존 타이틀에 연결",
  "pendingImports.attachSuccess":
    "대기 중인 가져오기를 {{name}}에 연결했습니다.",
  "pendingImports.ignoredSection": "무시한 가져오기",
  "pendingImports.ignore": "무시",
  "pendingImports.ignoreConfirmTitle": "가져오기를 무시할까요?",
  "pendingImports.selectItem": "{{name}} 선택",
  "pendingImports.selectAll": "모든 가져오기 선택",
  "pendingImports.bulkIgnoreConfirmTitle": "선택한 가져오기를 무시할까요?",
  "pendingImports.bulkIgnoreConfirmDescription":
    "선택한 가져오기 {{count}}개를 무시한 가져오기로 옮길까요?",
  "pendingImports.bulkIgnoreResult":
    "가져오기 {{ignored}}개를 무시했습니다. {{failed}}개는 실패했습니다.",
  "pendingImports.ignoreSuccess": "{{name}}의 가져오기를 무시했습니다.",
  "pendingImports.ignoreFailed": "대기 중인 가져오기를 무시하지 못했습니다.",
  "pendingImports.resolveSuccess":
    "{{name}}에 대한 가져오기 보류 문제가 해결되었습니다.",
  "pendingImports.resolveFailed": "보류 중인 가져오기를 해결하지 못했습니다.",
  "pendingImports.prev": "이전의",
  "pendingImports.next": "다음",
  "pendingImports.pageRange": "{{start}}~{{end}} / {{total}}",
  "pendingImports.library": "라이브러리:",
  "pendingImports.knownTitle": "알려진 타이틀:",
  "pendingImports.reason.invalid_title_folder_ownership":
    "타이틀 폴더 복구 필요",
  "pendingImports.invalidOwnershipHelp":
    "이 타이틀이 라이브러리 루트나 그 상위 폴더를 잘못 소유하고 있습니다. 활동에서 타이틀 폴더 복구를 확인하세요. 원본 파일은 보존되어 있으니 기록된 루트로 파일을 옮기지 마세요.",
  "pendingImports.reason.no_acceptable_metadata_match":
    "충분히 일치하는 메타데이터 결과가 없음",
  "pendingImports.reason.title_already_owns_another_folder":
    "타이틀이 이미 다른 폴더를 소유하고 있음",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "메타데이터 조회로 이 폴더의 외부 ID를 확인하지 못했습니다. 다음 스캔에서 다시 시도합니다",
  "pendingImports.reason.LIBRARY_SCAN_ANIME_PENDING":
    "이 애니메이션의 메타데이터를 아직 수집하는 중입니다. 다음 스캔에서 이 폴더를 다시 확인합니다",
  "pendingImports.reason.LIBRARY_SCAN_GATEWAY_UNAVAILABLE":
    "메타데이터 서비스가 지금 이 폴더의 ID를 조회하지 못했습니다. 다음 스캔에서 다시 시도합니다",
  "pendingImports.reason.LIBRARY_SCAN_ANIDB_RECORD_UNAVAILABLE":
    "AniDB에 이 폴더의 AniDB ID에 대한 사용 가능한 정보가 없습니다",
  "pendingImports.reason.LIBRARY_SCAN_ANIDB_ID_UNKNOWN":
    "AniDB에 이 폴더의 AniDB ID가 없습니다",
  "pendingImports.reason.LIBRARY_SCAN_MAL_ID_UNKNOWN":
    "이 폴더의 MyAnimeList ID에 해당하는 시리즈를 찾지 못했습니다",
  "pendingImports.reason.LIBRARY_SCAN_ANIME_CREATE_DISABLED":
    "메타데이터 서비스가 현재 AniDB 또는 MyAnimeList ID로 시리즈를 추가하지 않습니다",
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
  "nzb.currentFile": "현재 파일",
  "nzb.searchFailed": "릴리스 검색에 실패했습니다.",
  "nzb.queue": "대기열",
  "nzb.movieAvailabilityWarning": "자동 검색 대기 중: {{reason}}",
  "nzb.queueAdditionalFile": "추가 파일로 대기열에 추가",
  "nzb.noConsideredResults": "품질 프로필을 통과한 릴리스가 없습니다.",
  "nzb.showScoringLog": "스코어링 로그 보기",
  "nzb.hideScoringLog": "스코어링 로그 숨기기",
  "nzb.score": "점수",
  "nzb.recommended": "권장",
  "nzb.size": "크기",
  "nzb.scoringLog": "스코어링 로그",
  "nzb.total": "합계",
  "media.posterAlt": "{{name}} 포스터",
  "activity.filterBarLabel": "다운로드 활동 필터",
  "activity.import": "가져오기",
  "activity.activity": "활동",
  "activity.history": "기록",
  "activity.running.title": "Scryer에서 실행 중",
  "activity.running.waiting": "대기 중인 트랜스코드: {{count}}",
  "activity.running.showAllFailures": "모든 실패 보기 ({{count}})",
  "activity.running.dismissAll": "모두 닫기",
  "activity.running.openRun": "작업에서 보기",
  "activity.jobs.runsInScryer": "Scryer에서 실행",
  "activity.jobs.runsOnWorker": "{{worker}}에서 실행",
  "activity.jobs.finishesAt": "완료 예상 {{value}}",
  "activity.jobs.pause": "일시 중지",
  "activity.jobs.resume": "재개",
  "activity.jobs.cancel": "취소",
  "activity.jobs.controlFailed": "작업을 변경하지 못했습니다.",
  "activity.jobs.retryFailed": "작업을 다시 시도할 수 없습니다.",
  "activity.jobs.services.title": "백그라운드 서비스",
  "activity.jobs.services.wantedWalk": "찾는 항목 순회",
  "activity.jobs.services.titleHydration": "타이틀 메타데이터",
  "activity.jobs.services.posterOverlays": "포스터 오버레이",
  "activity.jobs.services.mediaServerPlayback": "미디어 서버 매칭",
  "activity.jobs.services.downloadQueue": "다운로드 대기열",
  "activity.jobs.services.weaverBridge": "Weaver 브리지",
  "activity.jobs.services.jobScheduler": "작업 스케줄러",
  "activity.jobs.services.libraryRefresh": "라이브러리 새로 고침",
  "activity.jobs.services.artworkSchedule": "아트워크 인코딩",
  "activity.jobs.services.fullHashBackfill": "전체 해시 보충",
  "activity.jobs.services.subtitleSchedule": "자막 검색",
  "activity.jobs.services.autoBackupSchedule": "자동 백업",
  "activity.jobs.services.customJobSchedule": "예약된 스크립트",
  "activity.jobs.services.manualImports": "수동 가져오기",
  "activity.jobs.services.downloadDeletes": "다운로드 제거",
  "activity.jobs.services.notifications": "알림",
  "activity.jobs.services.navigationBadges": "탐색 배지",
  "activity.jobs.services.storageCapacity": "저장 공간",
  "activity.jobs.services.lifecyclePlaybackWatch": "수명 주기 재생 감시",
  "activity.jobs.services.runtimeHealth": "런타임 상태",
  "activity.jobs.services.imageCache": "이미지 캐시",
  "activity.jobs.services.state.idle": "유휴",
  "activity.jobs.services.state.working": "작업 중",
  "activity.jobs.services.state.waiting": "대기 중",
  "activity.jobs.services.state.failing": "실패 중",
  "activity.jobs.services.lastActivity": "마지막 활동 {{value}}",
  "activity.jobs.services.nextWake": "다음 실행 {{value}}",
  "activity.jobs.services.noActivity": "Scryer 시작 이후 활동 없음",
  "activity.jobs.progress.items": "항목 {{done}}/{{total}}개",
  "activity.jobs.progress.files": "파일 {{done}}/{{total}}개",
  "activity.jobs.progress.titles": "타이틀 {{done}}/{{total}}개",
  "activity.jobs.progress.bytes": "{{done}}/{{total}}",
  "activity.jobs.progress.frames": "프레임 {{done}}/{{total}}개",
  "activity.jobs.progress.seconds": "{{done}}/{{total}} 인코딩됨",
  "activity.jobs.progressDone.items": "항목 {{done}}개",
  "activity.jobs.progressDone.files": "파일 {{done}}개",
  "activity.jobs.progressDone.titles": "타이틀 {{done}}개",
  "activity.jobs.progressDone.bytes": "{{done}}",
  "activity.jobs.progressDone.frames": "프레임 {{done}}개",
  "activity.jobs.progressDone.seconds": "{{done}} 인코딩됨",
  "activity.jobs.refusal.notActive": "이 작업은 이미 끝났습니다.",
  "activity.jobs.refusal.notCancellable": "이 작업은 취소할 수 없습니다.",
  "activity.jobs.refusal.notPausable": "이 작업은 일시 중지할 수 없습니다.",
  "activity.jobs.refusal.notPaused": "이 작업은 일시 중지된 상태가 아닙니다.",
  "activity.jobs.refusal.cancelRequested": "이 작업은 이미 취소 중입니다.",
  "activity.jobs.refusal.controlDenied":
    "이 작업을 시작한 사람이나 관리자만 변경할 수 있습니다.",
  "activity.jobs.refusal.sharedCancelDenied":
    "이 작업은 모든 사용자를 위해 실행되므로 관리자만 취소할 수 있습니다.",
  "activity.jobs.outcome.cancelled": "취소됨",
  "activity.jobs.outcome.abandoned": "결과를 알리지 않고 중지됨",
  "activity.jobs.imagePhase.waitingForScans": "라이브러리 스캔 대기 중",
  "activity.jobs.imagePhase.encoding": "아트워크 인코딩 중",
  "activity.jobs.imagePhase.refreshingUrls": "아트워크 링크 새로 고치는 중",
  "activity.jobs.imagePhase.clearingCache": "이미지 캐시 지우는 중",
  "activity.jobs.imagePhase.rendering": "포스터 렌더링 중",
  "activity.jobs.imageOutcome.outsideWindow":
    "야간 시간대가 끝나 중지됨. 나머지는 다음 시간대를 기다립니다",
  "activity.jobs.imageOutcome.imagesFailed":
    "일부 이미지가 실패함. 이후 실행에서 다시 시도합니다",
  "activity.jobs.imageOutcome.collectionSyncFailed":
    "포스터는 업데이트했지만 미디어 서버와의 컬렉션 동기화에 실패함",
  "activity.jobs.queuePosition": "대기열 {{position}}번째 · {{reason}}",
  "transcoding.job.reason.passFailed": "인코딩이 계속 실패했습니다.",
  "transcoding.job.reason.passEnd.ffmpegFailed":
    "인코딩이 계속 실패했습니다: ffmpeg가 오류로 종료되었습니다.",
  "transcoding.job.reason.passEnd.stalled":
    "인코딩이 계속 실패했습니다: ffmpeg가 너무 오랫동안 진행되지 않았습니다.",
  "transcoding.job.reason.passEnd.uploadFailed":
    "인코딩이 계속 실패했습니다: 워커가 출력을 Scryer로 보내지 못했습니다.",
  "transcoding.job.reason.passEnd.workerError":
    "인코딩이 계속 실패했습니다: 워커가 ffmpeg를 시작하거나 감시하지 못했습니다.",
  "transcoding.job.reason.passEnd.sourceFailed":
    "인코딩이 계속 실패했습니다: 인코딩 중 원본 읽기에 실패했습니다.",
  "transcoding.job.reason.passEnd.scratchLow":
    "인코딩이 계속 실패했습니다: 워커의 임시 공간이 부족했습니다.",
  "transcoding.job.reason.passEnd.workerPanicked":
    "인코딩이 계속 실패했습니다: 실행 중 워커 자체가 실패했습니다.",
  "transcoding.job.reason.passRefused": "워커가 인코딩 실행을 거부했습니다.",
  "transcoding.job.reason.workerRefused": "워커가 작업을 받지 않았습니다.",
  "transcoding.job.reason.sourceSizeOutOfRange":
    "원본 파일이 워커가 받는 크기보다 크거나 작습니다.",
  "transcoding.job.reason.sourceUnreadable": "원본 파일을 읽을 수 없습니다.",
  "transcoding.job.reason.sourceChanged":
    "작업을 대기열에 넣은 뒤 원본 파일의 크기가 바뀌었습니다.",
  "transcoding.job.reason.sourceMoved":
    "작업을 대기열에 넣은 뒤 원본 파일이 교체되거나 이동되거나 삭제되었습니다.",
  "transcoding.job.reason.assemblyUnavailable":
    "모든 부분이 준비되었지만 이 Scryer는 아직 하나의 파일로 합칠 수 없습니다.",
  "transcoding.job.reason.assemblyFailed":
    "부분을 하나의 파일로 합치지 못했습니다.",
  "transcoding.join.reason.inputUnreadable": "부분을 읽을 수 없었습니다.",
  "transcoding.join.reason.outputUnwritable": "합친 파일을 쓸 수 없었습니다.",
  "transcoding.join.reason.notMatroska": "부분이 Matroska 파일이 아닙니다.",
  "transcoding.join.reason.malformed": "부분에 손상된 데이터가 있습니다.",
  "transcoding.join.reason.truncated": "부분이 너무 일찍 끝납니다.",
  "transcoding.join.reason.elementTooLarge":
    "부분에 합치기가 허용하는 것보다 큰 요소가 있습니다.",
  "transcoding.join.reason.jobOutOfBounds":
    "작업의 부분이나 트랙이 합치기가 허용하는 것보다 많거나 하나도 없습니다.",
  "transcoding.join.reason.timestampScaleMismatch":
    "부분들의 타임스탬프 단위가 같지 않습니다.",
  "transcoding.join.reason.timestampOutOfRange":
    "합친 파일에 들어가지 않는 타임스탬프가 있습니다.",
  "transcoding.join.reason.unknownTrack":
    "부분에 선언하지 않은 트랙의 패킷이 있습니다.",
  "transcoding.join.reason.segmentNotVideoOnly":
    "인코딩된 영상 세그먼트에 영상 트랙이 정확히 하나가 아닙니다.",
  "transcoding.join.reason.segmentTrackMismatch":
    "인코딩된 영상 세그먼트의 트랙이 첫 세그먼트의 트랙과 다릅니다.",
  "transcoding.join.reason.segmentTurnMismatch":
    "인코딩된 영상 세그먼트가 소스와 다른 화면 회전을 지정합니다.",
  "transcoding.join.reason.segmentEmpty":
    "인코딩된 영상 세그먼트에 프레임이 없습니다.",
  "transcoding.join.reason.segmentNotKeyStart":
    "인코딩된 영상 세그먼트가 키프레임으로 시작하지 않습니다.",
  "transcoding.join.reason.segmentOverlap":
    "인코딩된 영상 세그먼트가 앞 세그먼트와 겹칩니다.",
  "transcoding.join.reason.segmentGap":
    "인코딩된 두 영상 세그먼트 사이에 빈틈이 있습니다.",
  "transcoding.join.reason.segmentTooLong":
    "인코딩된 영상 세그먼트의 프레임이 합치기가 허용하는 것보다 많습니다.",
  "transcoding.join.reason.sideLayoutMismatch":
    "오디오와 자막 부분의 트랙이 첫 부분과 다릅니다.",
  "transcoding.join.reason.ledgerMismatch":
    "오디오와 자막 부분의 기록이 각 트랙을 정확히 한 번씩 적고 있지 않습니다.",
  "transcoding.join.reason.sideResumeMismatch":
    "오디오와 자막 부분이 기록에 적힌 패킷에서 이어지지 않습니다.",
  "transcoding.join.reason.sideResumeNotKey":
    "오디오와 자막 부분이 키 패킷이 아닌 패킷에서 트랙을 이어 갑니다.",
  "transcoding.join.reason.sideOverlap":
    "오디오와 자막 부분이 앞 부분과 겹칩니다.",
  "transcoding.join.reason.sidePieceShort":
    "오디오와 자막 부분이 기록상 남겨야 할 패킷보다 먼저 끝납니다.",
  "transcoding.join.reason.metadataAttachmentsMissing":
    "글꼴 같은 소스의 첨부 파일이 그것을 담아야 할 부분에 없습니다.",
  "transcoding.join.reason.appendPlanInvalid":
    "본편의 부분을 합치는 계획이 올바르지 않습니다.",
  "transcoding.join.reason.appendTrackMismatch":
    "본편의 한 부분에 트랙이 없거나 그 자리에 다른 스트림이 있습니다.",
  "transcoding.join.reason.appendSeamCheckFailed":
    "본편의 두 부분이 만나는 곳에서 트랙의 빈틈이나 겹침이 한도를 넘습니다.",
  "transcoding.join.reason.appendDurationMismatch":
    "트랙의 길이가 본편의 길이와 맞지 않습니다.",
  "transcoding.join.reason.appendFramesMissing":
    "본편의 한 부분에서 영상 또는 오디오 트랙의 프레임이 빠져 있습니다.",
  "transcoding.join.reason.appendNotMonotonic":
    "오디오 트랙의 타임스탬프가 거꾸로 갑니다.",
  "transcoding.join.reason.appendRecordMismatch":
    "복사의 진행 기록이 다른 복사의 것이거나 읽을 수 없습니다.",
  "transcoding.join.reason.appendRecordIo":
    "복사의 진행 기록을 읽거나 쓸 수 없었습니다.",
  "transcoding.join.reason.appendOutputShort":
    "영화 파일이 진행 기록에 적힌 것보다 짧습니다.",
  "transcoding.join.reason.appendIncomplete":
    "본편의 모든 부분을 추가하기 전에 복사가 끝났습니다.",
  "transcoding.join.reason.appendDvLayerMismatch":
    "본편의 한 부분에서 Dolby Vision 기본 레이어와 향상 레이어가 짝을 이루지 않습니다.",
  "transcoding.join.reason.appendDvLayerMalformed":
    "Dolby Vision 레이어를 읽은 그대로 병합할 수 없었습니다.",
  "transcoding.job.reason.waitingForScratchSpace":
    "Scryer의 트랜스코딩 임시 폴더에 여유 공간이 생기기를 기다리는 중입니다.",
  "transcoding.job.reason.passEnd.stopTimedOut":
    "인코딩이 계속 실패했습니다: 중지하라고 지시했지만 ffmpeg가 멈추지 않았습니다. 종료될 때까지 작업자는 다른 인코딩을 받지 않습니다.",
  "transcoding.job.reason.passEnd.fieldScanTimedOut":
    "인코딩이 계속 실패했습니다: 소스 화면이 인터레이스인지 확인하는 샘플링이 제시간에 끝나지 않았습니다.",
  "transcoding.job.reason.sourceInterlaced":
    "소스 영상이 인터레이스입니다. 전문가 프로필의 인코딩이나 길이를 알 수 없는 소스의 인코딩은 디인터레이스하지 않으므로 작업을 시작하지 않았습니다.",
  "transcoding.job.reason.sourceInterlacedOrder":
    "소스 영상이 인터레이스({{order}})입니다. 전문가 프로필의 인코딩이나 길이를 알 수 없는 소스의 인코딩은 디인터레이스하지 않으므로 작업을 시작하지 않았습니다.",
  "transcoding.job.reason.sourceInterlacedCounted":
    "소스 영상이 인터레이스입니다: 읽은 픽처 {{pictures}}개 중 {{interlaced}}개가 인터레이스입니다. 전문가 프로필의 인코딩이나 길이를 알 수 없는 소스의 인코딩은 디인터레이스하지 않으므로 작업을 시작하지 않았습니다.",
  "transcoding.job.reason.sourceScanUnknown":
    "분석에서 소스 영상의 픽처를 읽지 않아 인터레이스인지 판단할 수 없습니다. 파일을 다시 분석하면 판단할 수 있습니다.",
  "transcoding.job.reason.sourceScanUnknownCodec":
    "분석에서 소스의 {{codec}} 영상 픽처를 읽지 않아 인터레이스인지 판단할 수 없습니다. 파일을 다시 분석하면 판단할 수 있습니다.",
  "transcoding.job.fieldOrder.topFirst": "상위 필드 우선",
  "transcoding.job.fieldOrder.bottomFirst": "하위 필드 우선",
  "transcoding.job.reason.waitingForScratchSpaceBytes":
    "Scryer의 트랜스코딩 임시 폴더에 여유 공간이 생기기를 기다리는 중입니다: 여유 {{available}}, 필요 {{required}}.",
  "transcoding.job.reason.notFound": "트랜스코딩 작업이 더 이상 없습니다.",
  "transcoding.job.reason.mediaFileNotFound": "미디어 파일이 더 이상 없습니다.",
  "transcoding.job.reason.profileNotFound":
    "트랜스코딩 프로필이 더 이상 없습니다.",
  "transcoding.job.reason.alreadyQueued":
    "이 파일에는 아직 끝나지 않은 트랜스코딩이 있습니다.",
  "transcoding.job.reason.queueFull":
    "트랜스코딩 대기열이 가득 찼습니다. 대기열의 작업이 끝날 때까지 기다려 주세요.",
  "transcoding.job.reason.queueFullMax":
    "트랜스코딩 대기열이 가득 찼습니다: 끝나지 않은 작업은 최대 {{max}}개까지입니다.",
  "transcoding.job.reason.sourceNotAnalyzed":
    "파일이 아직 분석되지 않아 스트림을 알 수 없습니다. 먼저 분석하세요.",
  "transcoding.job.reason.sourceAnalysisFailed":
    "이 파일의 분석 결과는 이전 릴리스의 것이며 다시 분석하지 못했습니다. 파일이 손상되었거나 중간에 끝나거나 비디오가 없습니다.",
  "transcoding.job.reason.waitingForSource":
    "원본 파일을 읽을 수 있을 때까지 기다리는 중입니다. 파일을 읽을 수 있게 되면 작업이 시작됩니다.",
  "transcoding.job.reason.waitingToPlan":
    "Scryer가 이 작업을 준비하지 못했습니다. 작업은 대기열에 남아 있습니다.",
  "transcoding.job.sourceFolderAway":
    "라이브러리 폴더의 내용을 나열할 수 없습니다. 공유가 마운트되지 않았을 수 있습니다.",
  "transcoding.job.reason.sourceGiveUp":
    "{{time}}까지 파일을 읽을 수 없으면 작업이 종료됩니다.",
  "transcoding.job.reason.queueFromTitle":
    "타이틀에서 파일을 다시 대기열에 추가하세요.",
  "transcoding.job.sourceCause.readersBusy":
    "다른 파일을 아직 읽는 중이어서 이 파일은 시도하지 않았습니다.",
  "transcoding.job.sourceCause.missing": "파일이 해당 경로에 없습니다.",
  "transcoding.job.sourceCause.unreachable":
    "디스크 또는 공유가 응답하지 않습니다.",
  "transcoding.job.sourceCause.timedOut":
    "파일을 읽는 데 시간이 너무 오래 걸렸습니다.",
  "transcoding.job.sourceCause.permissionDenied":
    "Scryer에 파일을 읽을 권한이 없습니다.",
  "transcoding.job.sourceCause.io":
    "파일을 읽는 동안 디스크 또는 공유에 오류가 발생했습니다.",
  "transcoding.job.reason.sourceFormatUnsupported":
    "트랜스코딩으로 이 파일의 컨테이너를 읽을 수 없습니다.",
  "transcoding.job.reason.nothingToChange":
    "리먹스 프로필이며 Blu-ray 또는 DVD 디스크만 복사합니다. 미디어 파일은 그대로 둡니다.",
  "transcoding.job.reason.expertEncoderUnknown":
    "전문가 비디오 인수에 트랜스코딩이 실행하는 인코더가 지정되어 있지 않습니다. -c:v로 AV1 또는 HEVC 인코더를 지정하세요.",
  "transcoding.job.reason.expertEncoderUnknownNamed":
    "전문가 비디오 인수에 지정된 {{encoder}}은(는) 트랜스코딩이 실행하지 않습니다. -c:v로 AV1 또는 HEVC 인코더를 지정하세요.",
  "transcoding.job.reason.expertDurationUnknown":
    "전문가 비디오 인코딩에는 파일 길이가 필요하지만 분석에서 얻지 못했습니다. 파일을 다시 분석하세요.",
  "transcoding.job.reason.expertOutputFormat":
    "전문가 인코딩 결과가 Matroska의 AV1 또는 HEVC 비디오가 아니어서 라이브러리에 추가하지 않았습니다. 원본은 유지했습니다.",
  "transcoding.job.reason.resumeSettingsChanged":
    "지금까지 만든 부분이 다른 패스, 다른 ffmpeg 또는 다른 원본을 사용해 이번 실행은 처음부터 시작했습니다.",
  "transcoding.job.reason.resumeOpusNoGrid":
    "원본 오디오에 Opus 인코더가 이어서 시작할 지점이 없어 해당 트랙을 처음부터 다시 만들었습니다.",
  "transcoding.job.reason.resumeOpusNoCues":
    "원본에 탐색 색인(Cues)이 없어 Opus 트랙을 처음부터 다시 만들었습니다.",
  "transcoding.job.reason.resumeOpusPhaseBreak":
    "실행이 이어진 위치 근처에 원본 오디오와 맞는 지점이 없어 Opus 트랙을 처음부터 다시 만들었습니다.",
  "transcoding.job.reason.expertOutputFormatNamed":
    "전문가 인코딩 결과가 {{container}}의 {{codec}}(으)로, Matroska의 AV1 또는 HEVC 비디오가 아니어서 라이브러리에 추가하지 않았습니다. 원본은 유지했습니다.",
  "transcoding.job.reason.attachmentsWithoutSideTrack":
    "파일에 첨부 파일이 있으며, 트랜스코딩으로 이 컨테이너에서 이를 옮길 방법이 없습니다.",
  "transcoding.job.reason.settingUnsupported":
    "프로필이 트랜스코딩에서 아직 수행할 수 없는 설정을 요구합니다.",
  "transcoding.job.reason.settingUnsupportedNamed":
    "프로필이 트랜스코딩에서 아직 수행할 수 없는 설정을 요구합니다: {{setting}}.",
  "transcoding.job.reason.stateConflict":
    "트랜스코딩 작업이 이 요청을 허용하지 않는 상태입니다.",
  "transcoding.job.reason.scratchPathOutside":
    "기록된 임시 경로가 Scryer의 트랜스코딩 임시 폴더 밖에 있어 삭제하지 않았습니다.",
  "transcoding.job.reason.retryUnsupportedSubject":
    "디스크 가져오기의 복사본은 여기가 아니라 해당 가져오기에서 다시 대기열에 넣습니다.",
  "transcoding.job.reason.destinationTakenAt":
    "트랜스코딩 결과가 놓일 {{destination}}에 이미 다른 파일이 있습니다. 아무것도 덮어쓰지 않았습니다.",
  "transcoding.job.reason.waitingForFfmpegFix":
    "이 작업을 실행할 수 있는 작업자가 있지만, 그 ffmpeg가 작업에 필요한 릴리스보다 오래되었습니다. 작업자의 ffmpeg를 업데이트하세요.",
  "transcoding.job.reason.placementWaitingForSpace":
    "트랜스코딩 결과는 검증되어 보관 중이지만 라이브러리 볼륨에 아직 공간이 없습니다.",
  "transcoding.job.reason.placementWaitingForSpaceBytes":
    "트랜스코딩 결과는 검증되어 보관 중이지만 라이브러리 볼륨의 여유 공간은 {{available}}이고 {{required}}이 필요합니다.",
  "transcoding.job.reason.placementWaitingForSpaceNeeds":
    "트랜스코딩 결과는 검증되어 보관 중이지만 라이브러리 볼륨에 필요한 {{required}}의 공간이 아직 없습니다.",
  "transcoding.job.reason.placementWaiting":
    "트랜스코딩 결과는 검증되어 보관 중이지만 아직 라이브러리에 배치하지 못했습니다. 원본은 그대로입니다.",
  "transcoding.job.reason.placementRetryAt":
    "Scryer가 늦어도 {{time}}까지 다시 시도합니다.",
  "transcoding.job.reason.placementAttempts":
    "지금까지 시도 횟수: {{attempts}}.",
  "transcoding.job.reason.pausedByOperator": "관리자가 일시 중지했습니다.",
  "transcoding.job.reason.pausedBySchedule":
    "트랜스코딩 일정 밖이라 일시 중지되었습니다.",
  "transcoding.job.reason.pausedByPauseSwitch":
    "트랜스코딩이 일시 중지되어 일시 중지되었습니다.",
  "transcoding.job.reason.waitingForSchedule":
    "트랜스코딩 일정이 허용할 때까지 기다리는 중입니다.",
  "transcoding.job.reason.waitingForPauseSwitch":
    "트랜스코딩이 다시 시작되기를 기다리는 중입니다.",
  "transcoding.job.reason.waitingForWorker":
    "워커가 연결되기를 기다리는 중입니다.",
  "transcoding.job.reason.waitingForFreeWorker":
    "비어 있는 워커를 기다리는 중입니다.",
  "transcoding.job.reason.waitingForCapableWorker":
    "프로필의 인코더가 있는 워커를 기다리는 중입니다.",
  "transcoding.job.reason.waitingForTenBitEncoder":
    "10비트 영상을 쓸 수 있는 인코더가 있는 워커를 기다리는 중입니다.",
  "transcoding.job.reason.waitingForDolbyVisionEncoder":
    "프로필의 인코더로 Dolby Vision을 쓸 수 있는 ffmpeg가 있는 워커를 기다리는 중입니다.",
  "transcoding.job.reason.waitingForNewerWorker":
    "이 작업을 실행할 만큼 최신인 워커를 기다리는 중입니다.",
  "transcoding.job.reason.attachmentsLost":
    "인코딩된 파일에 소스에 있는 첨부 파일이 없습니다.",
  "transcoding.job.reason.guardBitDepth":
    "인코더가 이 소스에 대해 프로필의 비트 심도를 쓸 수 없습니다.",
  "transcoding.job.reason.guardFilter":
    "워커의 ffmpeg에 인코딩에 필요한 필터가 없습니다.",
  "transcoding.job.reason.guardSubtitle":
    "워커의 ffmpeg가 인코딩에 필요한 자막 트랙을 변환할 수 없습니다.",
  "transcoding.job.reason.waitingInQueue": "앞선 작업을 기다리는 중입니다.",
  "transcoding.job.reason.waitingForWorkerReturn":
    "담당 워커가 다시 연결되기를 기다리는 중입니다.",
  "transcoding.job.reason.waitingForDisc":
    "디스크가 드라이브에 다시 넣어지기를 기다리는 중입니다.",
  "transcoding.job.reason.waitingForDiscCopyWorker":
    "디스크 사본이 있는 워커를 기다리는 중입니다.",
  "transcoding.job.reason.waitingForWorkerScratch":
    "디스크 사본이 있는 워커에 여유 공간이 생기기를 기다리는 중입니다.",
  "transcoding.job.reason.waitingToReadAgain":
    "시도가 실패한 뒤 디스크를 다시 읽기를 기다리는 중입니다.",
  "transcoding.job.reason.notWorthEncoding":
    "트랜스코딩 결과가 원본보다 작지 않아 라이브러리에 추가하지 않았습니다.",
  "transcoding.job.reason.outputRejected":
    "트랜스코딩 결과가 검증에 실패하여 라이브러리에 추가하지 않았습니다.",
  "transcoding.job.reason.outputTrackMismatch":
    "완성된 파일이 소스와의 검사를 통과하지 못해 라이브러리에 추가하지 않았습니다. 원본은 그대로 두었습니다.",
  "transcoding.job.outputCheck.tracks":
    "완성된 파일에는 트랙이 {{output}}개 있지만 소스에는 {{source}}개 있습니다.",
  "transcoding.job.outputCheck.start":
    "소스 스트림 {{stream}}은(는) 완성된 파일에서 {{output}} ms에 시작하지만 소스에서는 {{source}} ms에 시작합니다.",
  "transcoding.job.outputCheck.end":
    "소스 스트림 {{stream}}은(는) 완성된 파일에서 {{output}} ms에 끝나지만 소스에서는 {{source}} ms에 끝납니다.",
  "transcoding.job.outputCheck.packets":
    "완성된 파일에서 소스 스트림 {{stream}}의 영상에 프레임이 없습니다.",
  "transcoding.job.outputCheck.segments":
    "인코딩된 영상 세그먼트 {{source}}이(가) 완성된 파일에 없습니다. 합쳐진 세그먼트는 {{output}}개입니다.",
  "transcoding.job.outputCheck.content":
    "소스 스트림 {{stream}}이(가) 복사되었지만, 소스의 {{source}} ms부터의 패킷이 완성된 파일의 {{output}} ms 패킷과 다릅니다.",
  "transcoding.job.outputCheck.contentMissing":
    "소스 스트림 {{stream}}이(가) 복사되었지만, 소스의 {{source}} ms부터의 패킷이 완성된 파일에 없습니다.",
  "transcoding.job.outputCheck.turn":
    "소스의 화면은 {{source}}° 회전되어 있지만 완성된 파일의 영상은 {{output}}° 회전되어 있습니다.",
  "transcoding.job.outputCheck.turnLost":
    "소스의 화면은 {{source}}° 회전되어 있지만 완성된 파일의 영상에서는 그 회전이 사라졌습니다.",
  "transcoding.job.reason.placementFailed":
    "트랜스코딩 결과를 라이브러리에 배치할 수 없습니다. 원본은 그대로 두었습니다.",
  "transcoding.job.reason.destinationTaken":
    "트랜스코딩 결과가 들어갈 위치에 이미 다른 파일이 있습니다. 아무것도 덮어쓰지 않았습니다.",
  "transcoding.job.reason.originalNotChosen":
    "품질 프로필에 원본을 유지할지 삭제할지 선택되어 있지 않아 원본은 그대로 두었습니다.",
  "transcoding.job.reason.episodeUnlinked":
    "파일이 더 이상 어떤 에피소드에도 연결되어 있지 않아 트랜스코드를 배치하지 않았고 원본은 그대로 두었습니다.",
  "transcoding.job.reason.diedWithScryer":
    "Scryer가 이 트랜스코드를 직접 실행하던 중 중지되어 트랜스코드를 다시 시작하지 않았습니다.",
  "transcoding.job.reason.waitingAfterLostRun":
    "마지막 실행이 호스트나 연결 문제로 끊어져 다음 실행은 잠시 기다립니다.",
  "transcoding.job.reason.waitingAfterLostRunCounted":
    "마지막 실행이 호스트나 연결 문제로 끊어져({{count}}회 연속) 다음 실행은 잠시 기다립니다.",
  "transcoding.job.reason.runsKeptBeingLost":
    "새 세그먼트를 완료하지 못한 채 실행이 호스트나 연결 문제로 계속 끊어져 트랜스코딩을 중단했습니다.",
  "transcoding.job.reason.runsKeptBeingLostCounted":
    "새 세그먼트를 완료하지 못한 채 실행이 호스트나 연결 문제로 {{count}}회 연속 끊어져 트랜스코딩을 중단했습니다.",
  "transcoding.job.reason.workerAwayTooLong":
    "작업자가 Scryer가 기다리는 시간보다 오래 자리를 비워 트랜스코딩이 다른 작업자를 위해 대기열로 돌아갔습니다.",
  "transcoding.job.reason.workerAwayTooLongFor":
    "작업자가 {{minutes}}분 넘게 자리를 비워 트랜스코딩이 다른 작업자를 위해 대기열로 돌아갔습니다.",
  "transcoding.job.reason.diedWithScryerCounted":
    "Scryer가 직접 실행하는 이 단계({{phase}}) 중에 {{count}}회 멈춰 트랜스코딩을 다시 시작하지 않았습니다.",
  "transcoding.job.reason.runPanicked":
    "Scryer 내부 오류로 트랜스코드가 중지되었습니다.",
  "transcoding.job.reason.ffmpegCrashed":
    "인코딩 중 ffmpeg가 비정상 종료되어 트랜스코드를 다시 시도하지 않았고 원본은 그대로 두었습니다.",
  "transcoding.job.reason.discSeamCheckFailed":
    "디스크 본편의 두 부분을 깔끔하게 잇지 못해 영화 파일을 만들지 않았습니다. 디스크는 그대로 두었습니다.",
  "transcoding.job.reason.discTrackMismatch":
    "디스크 본편의 한 부분에 나머지와 같은 트랙이 없어 영화 파일을 만들지 않았습니다. 디스크는 그대로 두었습니다.",
  "transcoding.job.reason.discSourceChanged":
    "작업을 대기열에 넣은 뒤 디스크의 비디오 파일이 바뀌어 영화 파일을 만들지 않았습니다. 가져오기는 검토를 위해 보류되었습니다.",
  "transcoding.job.reason.discCopyGone":
    "워커에 디스크 사본이 더 이상 없어 파일을 만들지 못했습니다. 디스크를 다시 읽으세요.",
  "transcoding.job.reason.discTitleChanged":
    "인코딩하는 동안 워커에 있는 타이틀 파일이 바뀌어 파일을 만들지 못했습니다. 가져오기를 다시 시도하세요.",
  "transcoding.job.reason.discCopyDamaged":
    "워커에 있는 디스크 사본이 손상되어 파일을 만들지 못했습니다. 디스크를 다시 읽으세요.",
  "transcoding.job.reason.discAppendFailed":
    "디스크 본편의 한 부분을 영화 파일에 추가하지 못했습니다. 디스크는 그대로 두었습니다.",
  "transcoding.job.reason.discDolbyVisionNotCarried":
    "디스크 본편의 Dolby Vision을 영화 파일로 옮기지 못했습니다. 레이어를 합치지 못했거나 트랜스코딩 프로필이 오디오만 변환합니다. 영화 파일을 만들지 않았습니다. 디스크는 그대로 두었습니다.",
  "transcoding.job.reason.discVideoNotCarried":
    "DVD 타이틀의 일부에 영상이 없어 파일을 만들지 않았습니다. 디스크는 그대로 두었습니다.",
  "transcoding.job.reason.discAudioNotCarried":
    "DVD 타이틀의 오디오 트랙이 영상 파일에 하나도 없어 파일을 만들지 않았습니다. 디스크는 그대로 두었습니다.",
  "transcoding.job.reason.dolbyVisionSourceUnsupported":
    "이 파일의 Dolby Vision은 이 인코딩으로 옮길 수 없습니다. HEVC의 Dolby Vision 프로필 7과 8은 AV1이나 HEVC로 옮길 수 있고, 프로필 5는 HEVC로만 옮길 수 있습니다. HDR은 유지하고 Dolby Vision은 버리는 트랜스코딩 프로필을 선택하세요.",
  "transcoding.job.reason.dolbyVisionSettingUnsupported":
    "이 파일에는 Dolby Vision이 있으며, 10비트 소프트웨어 인코딩(AV1은 SVT-AV1 또는 libaom, HEVC는 x265)만 이를 옮길 수 있는데 트랜스코딩 프로필 설정이 이를 허용하지 않습니다.",
  "transcoding.job.reason.dolbyVisionLost":
    "트랜스코딩 결과에서 소스의 Dolby Vision이 사라져 라이브러리에 추가하지 않았습니다.",
  "transcoding.job.reason.tonemapDolbyVisionIpt":
    "소스가 Dolby Vision 프로필 5라서 SDR로 변환할 HDR10 영상이 없습니다.",
  "transcoding.job.reason.tonemapSourceUnknown":
    "소스가 HDR이지만 분석 결과에 PQ인지 HLG인지 나와 있지 않아 SDR로 변환할 수 없습니다.",
  "transcoding.job.reason.dolbyVisionNeedsMasteringDisplay":
    "x265는 HDR10 마스터링 디스플레이 정보가 있을 때만 이 파일의 Dolby Vision을 쓸 수 있는데, 소스에는 없습니다. 원본은 그대로 두었습니다. 이 타이틀에는 HDR은 유지하고 Dolby Vision은 버리는 트랜스코딩 프로필이나 AV1로 인코딩하는 프로필을 선택하세요.",
  "transcoding.job.reason.inputSeekFailed":
    "ffmpeg가 소스의 시작 지점으로 탐색하지 못해 출력이 잘못된 시점에서 시작될 뻔했습니다.",
  "transcoding.job.reason.inputSeekLandedLate":
    "ffmpeg의 소스 탐색이 두 번 모두 요청한 시점보다 뒤에 도달해 프레임이 요청한 것과 달랐을 것입니다.",
  "transcoding.job.reason.guardDolbyVision":
    "인코더가 Dolby Vision을 쓸 수 없습니다: SVT-AV1, libaom, x265만 10비트로 쓸 수 있습니다.",
  "transcoding.job.phase.encoding": "인코딩 중",
  "transcoding.job.phase.assembling": "부분 합치는 중",
  "transcoding.job.phase.placing": "검증 및 배치 중",
  "transcoding.job.phase.appending": "디스크 부분 추가 중",
  "transcoding.job.source.mapped":
    "워커 호스트에 매핑된 저장소에서 소스를 읽습니다.",
  "transcoding.job.source.link": "링크를 통해 소스를 읽습니다.",
  "transcoding.job.source.linkFallback":
    "링크를 통해 소스를 읽습니다: {{reason}}",
  "transcoding.job.sourceFallback.invalid": "매핑된 경로를 사용할 수 없습니다",
  "transcoding.job.sourceFallback.inScratch":
    "매핑된 경로가 워커의 작업 폴더 안에 있습니다",
  "transcoding.job.sourceFallback.notFound": "매핑된 파일을 찾을 수 없습니다",
  "transcoding.job.sourceFallback.notAFile": "매핑된 경로가 파일이 아닙니다",
  "transcoding.job.sourceFallback.permissionDenied":
    "워커에 매핑된 파일을 읽을 권한이 없습니다",
  "transcoding.job.sourceFallback.sizeDiffers": "매핑된 파일의 크기가 다릅니다",
  "transcoding.job.sourceFallback.sampleDiffers":
    "매핑된 파일의 내용이 다릅니다",
  "transcoding.job.sourceFallback.ioError": "매핑된 파일을 읽지 못했습니다",
  "transcoding.job.sourceFallback.timedOut":
    "매핑된 파일을 읽는 데 너무 오래 걸렸습니다",
  "transcoding.job.sourceFallback.readFailed":
    "패스 도중 매핑된 파일을 더 이상 읽을 수 없었습니다",
  "transcoding.job.sourceFallback.failedEarlier":
    "매핑된 파일이 이전 패스에서 실패했습니다",
  "transcoding.job.sourceFallback.sourceUnreadable":
    "Scryer가 확인을 위해 소스를 읽을 수 없었습니다",
  "transcoding.job.sourceFallback.proofMalformed":
    "소스에 저장된 내용 증명이 잘못되었습니다",
  "activity.importFilter.pending": "대기 중",
  "activity.importFilter.blocked": "차단됨",
  "activity.importFilter.failed": "실패",
  "activity.activityFilter.downloading": "다운로드 중",
  "activity.activityFilter.queued": "대기열에 있음",
  "activity.activityFilter.paused": "일시 중지됨",
  "activity.activityFilter.postProcessing": "후처리 중",
  "activity.activityFilter.seeding": "시딩 중",
  "activity.activityFilter.warning": "경고",
  "activity.historyFilter.all": "전체",
  "activity.scryerSubmitted": "Scryer가 제출함",
  "activity.selectAllImportItems": "모든 가져오기 항목 선택",
  "activity.selectImportItem": "가져오기 항목 선택",
  "activity.selectedImportCount": "{{count}}개 선택됨",
  "activity.importEmpty": "가져오기 항목이 없습니다.",
  "activity.activeImport.cancelling": "취소 중",
  "activity.activeImport.phase.queued": "가져오기 대기 중",
  "activity.activeImport.phase.extracting": "압축 해제 중",
  "activity.activeImport.phase.placing": "배치 중",
  "activity.activeImport.phase.copying": "복사 중",
  "activity.activeImport.phase.verifying": "검증 중",
  "activity.activeImport.phase.finalizing": "마무리 중",
  "activity.activeImport.showFewer": "진행 중인 가져오기 간단히 보기",
  "activity.activeImport.showMore": "진행 중인 가져오기 더 보기 ({{count}})",
  "activity.seeding.showFewer": "시딩 중인 다운로드 간단히 보기",
  "activity.seeding.showMore": "시딩 중인 다운로드 더 보기 ({{count}})",
  "activity.activityEmpty": "진행 중인 다운로드가 없습니다.",
  "activity.queueStale":
    "대기열 데이터가 오래되었습니다. 마지막으로 성공한 새로 고침 결과를 표시합니다.",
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
  "queue.state.importedSeeding": "가져옴 · 시딩 중",
  "queue.state.importing": "가져오는 중",
  "queue.state.importPending": "가져오기 대기 중",
  "queue.state.waitingForDiskSpace": "디스크 공간 대기 중",
  "activity.refreshTimedOut": "새로 고침 시간 초과",
  "activity.refreshBehind":
    "대기열 새로 고침이 최신 업데이트에 도달하지 못했습니다. 다시 시도하세요.",
  "activity.retry": "다시 시도",
  "activity.loadMore": "더 불러오기",
  "activity.staleData":
    "마지막으로 성공한 결과를 표시합니다. 새로 고침에 실패했습니다.",
  "activity.countUnknown": "가져오기 확인 필요 수를 아직 알 수 없습니다",
  "activity.runningJobs": "장시간 실행 중인 작업: {{count}}개",
  "activity.countStale": "가져오기 확인 필요 수가 오래되었을 수 있습니다",
  "queue.state.importBlocked": "가져오기가 차단되었습니다.",
  "queue.state.warning": "경고",
  "queue.state.failed": "실패",
  "queue.state.ignored": "무시됨",
  "queue.state.unknown": "알 수 없음",
  "queue.retryImportNow": "지금 가져오기 재시도",
  "queue.retryImportNowSuccess": "곧 가져오기가 실행됩니다.",
  "queue.retryImportNowFailed": "가져오기를 재시도하지 못했습니다.",
  "queue.manualImport": "수동 가져오기",
  "queue.manualImporting": "대기열에 추가 중…",
  "queue.transfer.copying": "복사 중",
  "queue.transfer.extracting": "압축 해제 중",
  "queue.transfer.finalizing": "마무리 중",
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
  "queue.manualImportQueueFiles": "파일 {{count}}개를 대기열에 추가",
  "queue.manualImportQueueSelectedFiles":
    "선택한 파일 {{count}}개를 대기열에 추가",
  "queue.manualImportQueueFiles.one": "파일 {{count}}개를 대기열에 추가",
  "queue.manualImportQueueSelectedFiles.one":
    "선택한 파일 {{count}}개를 대기열에 추가",
  "queue.manualImportSelectedOnlyHint": "선택한 행만 대기열에 추가됩니다",
  "queue.manualImportSkipSelected": "선택 항목 건너뛰기",
  "queue.manualImportAssignSelected": "선택 항목에 대상 지정…",
  "queue.manualImportTargetFilterLabel": "가져오기 대상 필터",
  "queue.manualImportTargetListLabel": "가져오기 대상",
  "queue.manualImportTargetNoMatches": "일치하는 대상이 없습니다.",
  "queue.manualImportTargetSelectPlaceholder": "대상 선택…",
  "queue.manualImportScanningFiles": "파일 스캔 중…",
  "queue.manualImportExtractingArchives":
    "압축 파일을 해제하는 중입니다. 시간이 걸릴 수 있습니다…",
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
  "queue.seeding.stateSeeding": "시딩 중",
  "queue.seeding.stateGoalMet": "시딩 목표 달성",
  "queue.seeding.stateHeldPrivate": "시딩 중 · 비공개",
  "queue.seeding.stateNeverRemove": "계속 시딩",
  "queue.seeding.ratio": "비율 {{value}}",
  "queue.seeding.seedTime": "시딩 {{value}}",
  "queue.seeding.private": "비공개 트래커",
  "queue.seeding.privateTooltip":
    "비공개 트래커입니다. 시딩 프로필 목표를 달성하지 않는 한 Scryer는 이 토렌트를 클라이언트에서 직접 제거하지 않습니다.",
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
  "queue.assignTitleSearchHint": "검색할 타이틀 이름을 입력하세요…",
  "queue.assignTitleQueued": "제목이 지정되었습니다. 가져오기가 재평가됩니다.",
  "queue.assignTitleFailed": "제목을 할당하지 못했습니다.",
  "queue.assignTitleBeforeImport":
    "수동 가져오기를 시작하기 전에 제목을 지정하세요.",
  "queue.ignore": "무시하다",
  "queue.dismissImportWarning": "경고 무시 — 계속 시딩",
  "queue.resumeImportTracking": "가져오기 추적 재개",
  "queue.state.importDismissed": "가져오기 경고 무시됨",
  "activity.importFilter.dismissed": "무시한 경고",
  "queue.importTrackingFailed": "가져오기 추적을 변경할 수 없습니다.",
  "queue.importDismissedSuccess":
    "경고를 무시했습니다. 다운로드 클라이언트 항목, 시딩, 파일은 그대로 두었습니다. 추적을 재개하려면 무시한 경고에서 찾으세요.",
  "queue.importTrackingResumed":
    "가져오기 추적을 재개했습니다. 일반 가져오기 검사는 계속 적용됩니다.",
  "queue.importCancelRequested": "가져오기 취소를 요청했습니다.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "차단된 가져오기만 무시할 수 있고, 무시한 가져오기만 재개할 수 있습니다. 대기열을 새로 고친 후 다시 시도하세요.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "이 다운로드에는 확인된 Scryer 받기 기록이 없습니다. 차단 목록에 추가하거나 삭제하지 않았으며, 대체 검색도 요청하지 않았습니다.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "이 클라이언트 항목은 이제 다른 다운로드에 속합니다. 대기열을 새로 고친 후 다시 시도하세요.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "이 다운로드는 이미 가져왔거나, 실패했거나, 무시되었으므로 경고를 더 이상 변경할 수 없습니다.",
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
  "queue.markFailedSearchAgain": "차단 목록 추가, 데이터 삭제 후 다시 검색",
  "queue.markFailedOnly": "차단 목록 추가 및 데이터 삭제",
  "queue.markFailedSearchSuccess":
    "차단 목록 추가와 데이터 제거를 요청했습니다. 재획득이 활성화되었습니다.",
  "queue.markFailedOnlySuccess":
    "재획득 없이 차단 목록 추가와 데이터 제거를 요청했습니다.",
  "queue.markFailedFailed": "다운로드를 실패로 표시하지 못했습니다.",
  "queue.bulkIgnoreSuccess": "다운로드 {{count}}개를 무시했습니다.",
  "queue.bulkIgnorePartial":
    "다운로드 {{count}}개를 무시했습니다. {{failed}}개는 실패했습니다.",
  "queue.bulkIgnoreFailed": "선택한 다운로드를 무시하지 못했습니다.",
  "queue.pause": "일시 중지",
  "queue.pauseSuccess": "다운로드가 일시 중지되었습니다.",
  "queue.pauseFailed": "다운로드 일시 중지 실패.",
  "queue.resume": "재개",
  "queue.resumeSuccess": "다운로드가 재개되었습니다.",
  "queue.passwordRetryAccepted":
    "비밀번호를 업데이트했고 재시도가 수락되었습니다.",
  "queue.passwordRetryRefused":
    "다운로드 클라이언트가 재시도를 거부했습니다. 다운로드는 보존되었습니다.",
  "queue.passwordRetryUncertain":
    "재시도 결과가 불확실합니다. 조정을 기다리는 동안 다운로드를 보존하며, 재시도를 다시 보내지 않았습니다.",
  "queue.passwordRetryFailed":
    "비밀번호 재시도를 시작할 수 없습니다. 작업을 새로 고쳐 현재 상태를 확인하세요.",
  "queue.resumeFailed": "다운로드 재개 실패.",
  "queue.deleting": "삭제 중…",
  "queue.deleteQueued": "제거가 대기열에 추가되었습니다.",
  "queue.deleteFailed": "다운로드 삭제 실패.",
  "queue.removeFromDownloader": "다운로더에서 제거",
  "queue.deleteConfirmTitle": "다운로드 제거",
  "queue.deleteConfirmDescription":
    "이 다운로드를 대기열에서 제거하시겠습니까? 이 작업은 되돌릴 수 없습니다.",
  "queue.bulkDeleteQueued":
    "다운로드 {{count}}개를 다운로더에서 제거하도록 대기열에 넣었습니다.",
  "queue.bulkDeletePartial":
    "다운로드 {{count}}개의 제거를 대기열에 넣었습니다. {{failed}}개는 실패했습니다.",
  "queue.bulkDeleteFailed": "선택한 다운로드를 삭제하지 못했습니다.",
  "queue.bulkDeleteConfirmTitle": "선택한 항목을 다운로더에서 제거",
  "queue.bulkDeleteConfirmDescription":
    "선택한 다운로드 {{count}}개를 다운로더에서 제거할까요? 파일은 디스크에 남습니다. 제거에 성공하면 무시됩니다.",
  "queue.removeDialog.deleteFiles": "다운로드한 파일 삭제",
  "queue.removeDialog.filesDeleted":
    "다운로드 클라이언트가 이 다운로드와 함께 파일도 삭제합니다.",
  "queue.removeDialog.filesKept":
    "다운로드의 파일은 디스크에 남습니다. 다운로더의 항목만 제거됩니다.",
  "queue.seedingWarning.unmet":
    "이 토렌트는 시드 목표를 달성하지 않았습니다. 제거하면 시드가 바로 중단됩니다.",
  "queue.seedingWarning.unknown":
    "Scryer는 이 토렌트가 시드 목표를 달성했는지 알 수 없습니다. 제거하면 시드가 바로 중단됩니다.",
  "queue.markFailedConfirmDescription":
    "릴리스가 차단 목록에 추가되고 다운로드 클라이언트가 이 다운로드와 파일을 삭제합니다.",
  "queue.manualUnavailableForResult":
    "이 결과는 수동 대기열 추가를 지원하지 않습니다.",
  "queue.belowMinimumSeeders": "이 인덱서의 최소 시더 수에 못 미칩니다.",
  "importHistory.retry": "가져오기 재시도",
  "importHistory.retryHelp":
    "이미 다운로드한 파일을 현재 할당 및 품질 프로필로 다시 평가합니다. 다시 다운로드하지 않습니다.",
  "importHistory.retryWithPassword": "비밀번호로 가져오기 재시도",
  "importHistory.passwordRequired": "비밀번호 필요",
  "importHistory.passwordPlaceholder": "아카이브 비밀번호",
  "importHistory.showPassword": "비밀번호 표시",
  "importHistory.hidePassword": "비밀번호 숨기기",
  "importHistory.retrySuccess": "가져오기 재시도가 시작되었습니다",
  "system.title": "시스템 상태",
  "system.diagnosticsBundle.download": "진단 번들 다운로드",
  "system.diagnosticsBundle.preparing": "진단 준비 중…",
  "system.diagnosticsBundle.helper":
    "로그, 메트릭, 설정 요약을 관리자에게 보낼 하나의 파일로 묶습니다. 번들은 최선을 다해 정리되므로 Discord 티켓으로는 안전하게 공유할 수 있지만, GitHub 이슈나 Discord 공개 채널에 공유하는 것은 권장하지 않습니다.",
  "system.logLevel.all": "모든 수준",
  "system.logLevel.warn": "경고",
  "system.logLevel.info": "정보",
  "system.logLevel.debug": "디버그",
  "system.logLevel.trace": "추적",
  "system.copyEventJson": "이벤트 JSON 복사",
  "system.diagnosticsBundle.failed": "진단 번들을 다운로드하지 못했습니다.",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "진단을 다운로드하려면 다시 로그인하세요.",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "진단을 다운로드하려면 시스템 설정 권한이 필요합니다.",
  "system.diagnosticsBundle.refusal.failed":
    "진단 번들을 만들 수 없습니다. 자세한 내용은 서버 로그를 확인하세요.",
  "system.jobsTitle": "작업",
  "system.auditTitle": "감사",
  "system.auditLoaded": "감사 로그를 불러왔습니다.",
  "system.auditEmpty": "감사 이벤트가 없습니다.",
  "system.auditTarget": "대상",
  "system.auditStream": "스트림",
  "system.loaded": "시스템 상태 로드됨.",
  "system.notReady": "서비스가 준비되지 않았습니다.",
  "system.serviceReady": "서비스 준비됨",
  "system.monitoredTitlesLabel": "모니터링 중인 타이틀",
  "system.dbPathLabel": "DB 경로",
  "system.totalTitlesLabel": "전체 타이틀",
  "system.usersLabel": "사용자",
  "system.facetLabel": "미디어 유형",
  "system.recentEventSample": "최근 이벤트 샘플",
  "system.sourcesTitle": "데이터 소스",
  "system.sourcesSupport":
    "이러한 서비스가 라이브러리 운영에 도움이 된다면, 가능하시다면 기부를 통해 지원을 고려해 주세요.",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "등록된 사용자",
  "settings.user": "사용자",
  "settings.createUser": "사용자 생성",
  "settings.username": "사용자명",
  "settings.password": "비밀번호",
  "settings.passwordMinLengthError": "비밀번호는 {{min}}자 이상이어야 합니다.",
  "settings.permissions": "권한",
  "settings.noUsers": "로드된 사용자가 없습니다.",
  "settings.temporaryPassword": "임시 비밀번호",
  "settings.resetPassword": "비밀번호 재설정",
  "settings.setTemporaryPassword": "임시 비밀번호 설정",
  "settings.temporaryPasswordHelp":
    "사용자는 로컬 로그인 후 이 비밀번호를 바꿔야 합니다. 안전한 별도 경로로 전달하세요.",
  "settings.passwordChangeRequired": "비밀번호 변경 필요",
  "settings.temporaryPasswordResetTitle": "임시 비밀번호를 설정할까요?",
  "settings.temporaryPasswordResetDescription":
    "{{name}}의 활성 세션이 모두 폐기되며, 로컬 로그인 후 새 비밀번호를 정해야 합니다.",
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
  "settings.indexerSyncNow": "지금 동기화",
  "settings.indexerUpdate": "인덱서 업데이트",
  "settings.indexerCreate": "인덱서 생성",
  "settings.indexerCreateNew": "인덱서 연결",
  "settings.indexerManagedParentHint":
    "Prowlarr 상위 구성은 관리 전용입니다. 검색 모드는 동기화된 하위 인덱서에서 가져옵니다.",
  "settings.indexerConfirmDiscardTitle": "현재 인덱서 편집 내용을 버릴까요?",
  "settings.indexerConfirmDiscardDescription":
    "현재 인덱서 편집 내용이 사라집니다.",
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
  "settings.advancedConfig": "고급",
  "settings.managedIndexerBadge": "관리됨",
  "settings.managedByIndexer": "{{name}}에서 관리",
  "settings.managedByParent": "상위 항목에서 관리",
  "settings.managesIndexerCount": "인덱서 {{count}}개 관리",
  "settings.managedIndexerReadOnly":
    "관리되는 인덱서는 상위 동기화로 제어되므로 직접 편집할 수 없습니다.",
  "settings.indexerRateLimits": "요청 제한",
  "settings.indexerDownloadClient": "다운로드 클라이언트",
  "settings.indexerDownloadClientLabel": "{{name}}의 다운로드 클라이언트",
  "settings.indexerDownloadClientAutomatic": "자동",
  "settings.indexerDownloadClientLoading": "다운로드 클라이언트를 불러오는 중…",
  "settings.indexerDownloadClientLoadRetry":
    "다운로드 클라이언트 다시 불러오기",
  "settings.indexerDownloadClientCatalogStale":
    "다운로드 클라이언트 옵션이 오래되었을 수 있습니다.",
  "settings.indexerDownloadClientSelectionInvalid":
    "자동 또는 이 인덱서와 호환되는 다운로드 클라이언트를 선택하세요.",
  "settings.indexerDownloadClientNotApplicable": "해당 없음",
  "settings.indexerDownloadClientDisabled": "비활성화됨",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}}이(가) 비활성화되어 있습니다. 활성화할 때까지 받기가 실패합니다.",
  "settings.indexerDownloadClientChooseAutomatic": "자동 선택",
  "settings.indexerDownloadClientInvalidOption": "올바르지 않음: {{name}}",
  "settings.indexerDownloadClientInvalidMissing":
    "매핑된 다운로드 클라이언트가 없습니다. 올바른 클라이언트나 자동을 선택하세요.",
  "settings.indexerDownloadClientInvalidIncompatible":
    "매핑된 다운로드 클라이언트가 이 인덱서와 호환되지 않습니다.",
  "settings.indexerDownloadClientInvalidUnavailable":
    "매핑된 다운로드 클라이언트를 사용할 수 없습니다. 올바른 클라이언트나 자동을 선택하세요.",
  "settings.downloadClientDeleteConfirmDescription":
    "{{name}}을(를) 삭제할까요? 여기에 매핑된 인덱서는 자동으로 되돌아갑니다.",
  "settings.mfa": "MFA",
  "settings.passkey": "패스키",
  "settings.setUp": "설정됨",
  "settings.notSetUp": "설정 안 됨",
  "settings.resetMfa": "인증 요소 재설정",
  "settings.resetMfaConfirm":
    "{{name}}의 인증 요소를 재설정할까요? 모든 활성 세션과 등록된 인증 요소가 폐기되며, 기본 자격 증명을 다시 입력해야 합니다. 로그인 정책에서 MFA를 요구하면 새 패스키나 인증 앱을 등록해야 하고, 그렇지 않으면 다음 비밀번호 로그인은 등록 없이 성공합니다.",
  "settings.loginEnabled": "로그인 사용",
  "settings.loginDisabled": "로그인 사용 안 함",
  "settings.accountOrigin.scryer": "Scryer 계정",
  "settings.accountOrigin.mediaServerLogin": "{{provider}} 로그인으로 생성됨",
  "settings.accountOrigin.mediaServerLoginUnknown":
    "미디어 서버 로그인으로 생성됨",
  "settings.linkedMediaServer": "{{provider}}에 연결됨",
  "settings.enableLogin": "로그인 사용",
  "settings.disableLogin": "로그인 사용 안 함",
  "settings.disableLoginConfirm":
    "{{name}}의 로그인을 사용 안 함으로 설정할까요? 자격 증명과 인증 요소는 유지되지만 기존 세션은 폐기됩니다.",
  "settings.rules": "커스텀 규칙",
  "settings.noRulesFound": "커스텀 규칙이 설정되지 않았습니다.",
  "settings.trashPacksTitle": "TRaSH Guides 로케일 팩",
  "settings.trashPacksHelp":
    "TRaSH Guides에서 파생된 점수 전용 팩입니다. 기본적으로 비활성화되어 있습니다. 활성화된 팩은 조건이 일치하는 모든 항목에 적용되며, 태그 필터를 설정하면 팩의 로케일 조건 또는 지정한 태그와 일치하는 항목으로 좁혀집니다.",
  "settings.trashPackFrenchConflict":
    "“{{name}}”이(가) 이미 활성화되어 있습니다. 다른 프랑스어 팩을 활성화하기 전에 비활성화하세요.",
  "settings.ruleCreate": "규칙 생성",
  "settings.ruleCreateNew": "새 규칙 만들기",
  "settings.ruleCopyAsCustom": "사용자 지정 규칙으로 복사",
  "settings.ruleUpdate": "규칙 업데이트",
  "settings.ruleApplyTemplate": "템플릿 적용",
  "settings.ruleConfirmDiscardTitle": "현재 규칙 편집 내용을 버릴까요?",
  "settings.ruleConfirmDiscardDescription": "현재 규칙 편집 내용이 사라집니다.",
  "settings.ruleDisabledReason.RULE_INPUT_RETIRED":
    "폐기된 input.release.guide_facts 필드를 사용합니다. 활성화하기 전에 규칙 소스를 업데이트하세요",
  "settings.ruleDisabledReason.UNRECOGNIZED":
    "이 버전이 인식하지 못하는 이유로 Scryer가 이 규칙을 비활성화했습니다.",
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
  "settings.scoringNavRules": "규칙",
  "settings.scoringNavCommunity": "커뮤니티",
  "settings.communityRulePacks": "사용 가능한 규칙 팩",
  "settings.communityRulePacksAllInstalled":
    "모든 커뮤니티 규칙 팩이 이미 설치되어 있습니다.",
  "settings.rulePackAuthor": "작성자",
  "settings.rulePackInstall": "설치",
  "settings.rulePackInstalling": "설치하는 중…",
  "settings.rulePackTagFilter": "태그 필터",
  "settings.rulePackTagFilterAll": "모든 타이틀",
  "settings.rulePackFacetScopeAll": "팩 전체 적용 대상",
  "settings.rulePackFacetScopeLast":
    "규칙에는 미디어 유형이 하나 이상 있어야 합니다. 규칙을 완전히 중지하려면 끄세요.",
  "settings.rulePackFacetScopeNowhere":
    "이 규칙은 어디에도 적용되지 않습니다. 팩이 이 규칙이 제한된 미디어 유형을 더 이상 다루지 않습니다. 다시 사용하려면 하나를 선택하세요.",
  "settings.rulePackFacetScopeRule": "{{name}}의 미디어 유형",
  "settings.ruleLibraryCommunityEmpty":
    "사용 가능한 커뮤니티 규칙 팩이 없습니다. 새 팩이 있는지 확인하려면 플러그인 레지스트리를 새로 고치세요.",
  "settings.arrImportAction": "Arr에서 가져오기",
  "settings.ruleAiPrompt": "AI 프롬프트",
  "settings.ruleAiPromptTitle": "AI로 규칙 만들기",
  "settings.ruleAiPromptDescription":
    "원하는 결과를 설명한 다음 프롬프트를 AI 어시스턴트에 복사하세요.",
  "settings.ruleAiPromptOutcome": "원하는 결과",
  "settings.ruleAiPromptOutcomePlaceholder":
    "예: 일본어 오디오가 있는 릴리스에 100점을 줍니다.",
  "settings.ruleAiPromptCopy": "프롬프트 복사",
  "settings.ruleAiPromptCopied": "복사됨",
  "settings.arrImportTitle": "Arr 사용자 지정 형식 가져오기",
  "settings.arrImportSource": "소스 애플리케이션",
  "settings.arrImportJson": "사용자 지정 형식 JSON",
  "settings.arrImportJsonPlaceholder":
    "사용자 지정 형식 하나 또는 사용자 지정 형식 배열을 붙여 넣으세요.",
  "settings.arrImportReviewAction": "형식 검토",
  "settings.arrImportReview": "변환할 준비가 된 사용자 지정 형식 {{count}}개",
  "settings.arrImportNoFormats":
    "이 JSON에서 올바른 사용자 지정 형식을 찾지 못했습니다.",
  "settings.arrImportInvalidJson":
    "Sonarr나 Radarr에서 내보낸 올바른 JSON을 붙여 넣으세요.",
  "settings.arrImportRefusalTooLarge":
    "JSON은 {{maxBytes}}바이트 이하로 붙여 넣으세요.",
  "settings.arrImportRefusalEmpty":
    "사용자 지정 형식을 하나 이상 붙여 넣으세요.",
  "settings.arrImportRefusalTooMany":
    "사용자 지정 형식은 한 번에 {{maxFormats}}개 이하로 붙여 넣으세요.",
  "settings.arrImportReviewFailed": "이 사용자 지정 형식을 검토할 수 없습니다.",
  "settings.arrImportScore": "점수",
  "settings.arrImportScoreRequired":
    "변환하기 전에 {{name}}의 정수 점수를 입력하세요.",
  "settings.arrImportSuggestedScore": "제안 점수: {{score}}.",
  "settings.arrImportUseSuggestion": "제안 사용",
  "settings.arrImportScoreReasonExported":
    "내보낸 데이터에 포함된 점수를 사용합니다.",
  "settings.arrImportScoreReasonDefault":
    "내보낸 데이터의 기본 점수를 사용합니다. 다른 프로필 선택지는 아래에 있습니다.",
  "settings.arrImportScoreReasonPreference": "형식 이름이 선호를 나타냅니다.",
  "settings.arrImportScoreReasonPenalty":
    "형식 이름이 바람직하지 않은 항목을 나타냅니다.",
  "settings.arrImportScoreReasonExtras":
    "형식이 부가 영상이나 샘플을 식별하는 것으로 보입니다.",
  "settings.arrImportAmbiguousScore":
    "이 형식에는 제안 점수가 여러 개 있습니다. 적용할 점수를 선택하세요.",
  "settings.arrImportTranslate": "Rego로 변환",
  "settings.arrImportTranslationFailed":
    "변환에 실패했습니다. 붙여 넣은 JSON은 검토하거나 다시 시도할 수 있도록 남아 있습니다.",
  "settings.arrImportResultSummary":
    "{{translated}}개 변환됨, {{disabled}}개는 수동 수정을 위해 비활성화됨.",
  "settings.arrImportDraftName": "가져온 Arr 사용자 지정 형식",
  "settings.arrImportDraftDescription":
    "Arr 사용자 지정 형식 JSON에서 가져왔습니다.",
  "settings.arrImportDiagnostics": "변환 메모",
  "settings.arrImportApply": "가져온 초안 사용",
  "settings.arrImportDialogDescription":
    "Sonarr 또는 Radarr 사용자 지정 형식을 스코어링 규칙으로 가져옵니다.",
  "settings.arrImportTabConnect": "연결",
  "settings.arrImportTabPaste": "JSON 붙여 넣기",
  "settings.arrImportBaseUrl": "기본 URL",
  "settings.arrImportApiKey": "API 키",
  "settings.arrImportStart": "가져오기 시작",
  "settings.arrImportStartAnother": "다시 가져오기",
  "settings.arrImportRunning": "사용자 지정 형식을 가져오는 중…",
  "settings.arrImportRunFailed":
    "규칙을 저장하기 전에 가져오기가 중단되었습니다.",
  "settings.arrImportCounts":
    "사용자 지정 형식 {{total}}개: {{saved}}개 저장, {{review}}개 검토 필요, {{skipped}}개 건너뜀, {{failed}}개 실패",
  "settings.arrImportStateSaved": "저장됨, 비활성화됨",
  "settings.arrImportStateNeedsReview": "저장됨, 비활성화됨, 검토 필요",
  "settings.arrImportStateSavedFailedTranslation": "변환 없이 저장됨",
  "settings.arrImportStateSkipped": "이미 있음, 건너뜀",
  "settings.arrImportStatePending": "대기 중",
  "settings.arrImportStateFailed": "가져오지 않음",
  "settings.arrImportUnmatchedProfiles":
    "같은 이름의 Scryer 프로필이 없는 품질 프로필: {{names}}",
  "settings.arrImportDuplicateProfiles":
    "소스에서 다른 점수로 반복되는 품질 프로필 이름: {{names}}",
  "settings.arrImportDiagnosticAt": "{{message}}({{location}})",
  "settings.maintainerrImportAction": "Maintainerr에서 마이그레이션",
  "settings.maintainerrImportTitle": "Maintainerr에서 마이그레이션",
  "settings.maintainerrImportDescription":
    "Scryer가 실행 중인 Maintainerr의 규칙 그룹을 읽어 각각 수명 주기 규칙으로 저장합니다.",
  "settings.maintainerrImportBaseUrl": "Maintainerr URL",
  "settings.maintainerrImportStart": "가져오기 시작",
  "settings.maintainerrImportStartAnother": "다시 가져오기",
  "settings.maintainerrImportRunning": "규칙 그룹을 가져오는 중…",
  "settings.maintainerrImportRunningCount":
    "규칙 그룹을 가져오는 중… {{total}}개 중 {{done}}개",
  "settings.maintainerrImportRunFailed":
    "모든 규칙 그룹을 저장하기 전에 가져오기가 중단되었습니다.",
  "settings.maintainerrImportCounts":
    "규칙 그룹 {{total}}개: {{saved}}개 저장, {{untranslated}}개 변환 없이 저장, {{skipped}}개 건너뜀, {{failed}}개 가져오지 않음",
  "settings.maintainerrImportStateSaved": "저장됨, 비활성화됨",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "변환 없이 저장됨, 비활성화됨",
  "settings.maintainerrImportStateSkipped": "이미 있음, 건너뜀",
  "settings.maintainerrImportStatePending": "대기 중",
  "settings.maintainerrImportStateFailed": "가져오지 않음",
  "settings.maintainerrImportSeverityError": "변환되지 않음",
  "settings.maintainerrImportSeverityWarning": "확인 필요",
  "settings.maintainerrImportDiagnostic": "{{severity}}: {{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}: {{message}}(규칙 {{rule}})",
  "settings.maintainerrImportCode.groupInvalid":
    "Maintainerr가 결합하는 방식대로라면 이 그룹의 규칙은 절대 일치할 수 없습니다.",
  "settings.maintainerrImportCode.groupRulesDisabled":
    "이 그룹은 규칙을 사용하지 않습니다.",
  "settings.maintainerrImportCode.groupRulesEmpty":
    "이 그룹에 규칙이 없습니다.",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "이 그룹의 규칙이 수명 주기 규칙 하나에 담을 수 있는 수보다 많습니다.",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "이 그룹의 미디어 유형은 Scryer가 처리하는 유형이 아닙니다.",
  "settings.maintainerrImportCode.ruleInvalid":
    "형식이 잘못된 규칙이 있습니다.",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "규칙이 비교하는 다른 속성이 없습니다.",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "사용자별 규칙에 사용자가 지정되지 않았습니다.",
  "settings.maintainerrImportCode.applicationUnknown":
    "규칙이 Maintainerr 목록에 없는 애플리케이션을 읽습니다. 보통 연결되지 않은 애플리케이션입니다.",
  "settings.maintainerrImportCode.propertyUnknown":
    "규칙이 Maintainerr 목록에 없는 속성을 읽습니다.",
  "settings.maintainerrImportCode.propertyUnmapped":
    "규칙이 Scryer에 대응하는 사실이 없는 속성을 읽습니다.",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "규칙이 미디어 서버 컬렉션, 재생 목록 또는 레이블을 읽습니다.",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "규칙이 Scryer에서는 다른 미디어 유형에만 있는 속성을 읽습니다.",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "규칙의 비교를 Scryer에서 정확히 표현할 수 없습니다.",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "규칙이 날짜가 같은지 비교하는데, 이는 Maintainerr의 시간대에 따라 달라집니다.",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "규칙이 Scryer가 일부만 보유한 목록을 읽는데, Maintainerr라면 일치하지 않을 타이틀이 일치할 수 있습니다.",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "규칙이 값이 없는 경우에 일치하는데, Maintainerr에는 있는 값이 Scryer에는 없을 수 있습니다.",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "규칙이 Scryer와 Maintainerr가 다르게 기록할 수 있는 날짜를 비교하는데, Maintainerr라면 일치하지 않을 타이틀이 일치할 수 있는 방향입니다.",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "규칙이 어떤 Scryer 사용자와도 이름이 같지 않은 사용자를 지정하므로, 그 사용자의 재생 기록이 없는 모든 타이틀과 일치하게 됩니다.",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "Maintainerr에서는 이 그룹이 미디어 서버 라이브러리 하나에 적용되지만, 가져온 규칙은 모든 Scryer 라이브러리에 적용됩니다.",
  "settings.maintainerrImportCode.customValueInvalid":
    "규칙의 값을 Maintainerr와 같은 방식으로 읽을 수 없습니다.",
  "settings.maintainerrImportCode.actionMissing": "이 그룹에 작업이 없습니다.",
  "settings.maintainerrImportCode.actionUnsupported":
    "이 그룹의 작업은 해당 미디어 유형에 대응하는 Scryer 작업이 없습니다.",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "이 그룹의 품질 프로필은 Sonarr나 Radarr 목록에 있는 프로필이 아닙니다.",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "이 그룹의 품질 프로필과 이름이 같은 Scryer 품질 프로필이 없습니다.",
  "settings.maintainerrImportCode.sourceTooLarge":
    "변환된 규칙이 수명 주기 규칙의 최대 크기보다 큽니다.",
  "settings.maintainerrImportCode.sourceInvalid":
    "변환된 규칙이 수명 주기 규칙 검증을 통과하지 못했습니다.",
  "settings.maintainerrImportCode.usernameUnknown":
    "규칙이 어떤 Scryer 사용자와도 이름이 같지 않은 사용자를 지정하므로, 그 사용자에 대해서는 아무것도 일치하지 않습니다.",
  "settings.maintainerrImportCode.factApproximate":
    "규칙이 Maintainerr와 약간 다른 Scryer 사실을 읽습니다.",
  "settings.maintainerrImportCode.actionApproximate":
    "이 그룹의 작업은 Maintainerr와 약간 다른 Scryer 작업에 대응합니다.",
  "settings.arrImportDiagnosticAtCondition": "{{message}}(조건 {{number}})",
  "settings.refTitle": "입력 컨텍스트 참조",
  "settings.refSubtitle":
    "Rego 규칙에서 사용할 수 있는 모든 필드의 전체 참조를 보려면 클릭하여 펼치세요.",
  "settings.refIntro":
    "모든 규칙은 최상위 문서 다섯 개가 있는 input 객체를 받습니다. Rego 코드에서는 input.release, input.profile, input.context, input.builtin_score, input.file로 접근합니다. 인덱서 결과를 평가할 때 input.file은 null이며, 파일 자체를 분석한 경우(다운로드 후 가져오기 검사 시, 그리고 이미 라이브러리에 있는 파일을 다시 평가할 때)에는 값이 채워집니다.",
  "settings.refColField": "필드",
  "settings.refColType": "유형",
  "settings.refColDescription": "설명",
  "settings.refColFunction": "함수",
  "settings.refColReturns": "반환값",
  "settings.refSectionRelease": "— 분석된 릴리스 메타데이터",
  "settings.refReleaseRawTitle": "인덱서에서 받은 분석 전 원본 릴리스 제목",
  "settings.refReleaseQuality":
    "감지된 품질 티어, 소문자(예: 2160p, 1080p, 720p)",
  "settings.refReleaseSource":
    "이름에서 분석한 미디어 소스(예: WEB-DL, WEBRip, BluRay, HDTV). scryer.normalize_source는 대문자 형식(WEBDL, WEBRIP, BLURAY)을 반환합니다",
  "settings.refReleaseVideoCodec": "비디오 코덱(예: H.265, H.264, AV1)",
  "settings.refReleaseAudio": "기본 오디오 코덱(예: DDP, AAC, TRUEHD, DTSMA)",
  "settings.refReleaseAudioCodecs": "감지된 모든 오디오 코덱 배열",
  "settings.refReleaseNormalizedTokens":
    "릴리스 파서가 생성한 정규화된 토큰(순서 유지)",
  "settings.refReleaseAudioChannels": "오디오 채널 구성(예: 5.1, 7.1, 2.0)",
  "settings.refReleaseLangsAudio":
    "ISO 639-3 오디오 언어 코드(예: eng, jpn). 릴리스를 받을 때 고정된 인덱서 목록의 보고 언어와 Scryer가 추론한 언어를 포함합니다. 듀얼 오디오 또는 MULTi 표시는 타이틀의 원어를 추가하고(언어가 명시되지 않았으면 eng도 추가), 프로필이 오디오 언어를 요구하면 표시가 없는 릴리스에 원어를 추가합니다. 목록 스냅샷을 보관하기 전에 스캔, 편입 또는 가져온 파일은 이름과 파일에 나타난 정보만 반영합니다",
  "settings.refReleaseIndexerLanguages":
    "릴리스를 받을 때 고정된, 인덱서 목록 자체가 보고한 ISO 639-3 오디오 언어 코드. 이름이나 타이틀에서 추론하지 않으며, 인덱서가 아무것도 보고하지 않았으면 비어 있습니다",
  "settings.refReleaseLangsSub": "ISO 639-3 자막 언어 코드",
  "settings.refReleaseIsDualAudio":
    "릴리스 이름에 듀얼 오디오 표시가 있으면 true",
  "settings.refReleaseIsAtmos": "Dolby Atmos 오디오가 있으면 true",
  "settings.refReleaseIsDV": "Dolby Vision 메타데이터가 감지되면 true",
  "settings.refReleaseHasHdrFallback":
    "릴리스 파서가 HDR 대체 레이어를 감지하면 true",
  "settings.refReleaseDetectedHdr": "HDR이 감지되면 true(DV 제외)",
  "settings.refReleaseIsRemux": "완전한 리먹스(트랜스코딩 없음)이면 true",
  "settings.refReleaseIsBdDisk": "블루레이 디스크 소스이면 true",
  "settings.refReleaseStereoscopy":
    "릴리스 이름이 주장하는 화면 방식. null은 알 수 없음을 뜻합니다",
  "settings.refSectionStereoscopy": "— 입체 영상 방식",
  "settings.refStereoPresentation":
    "two_d, three_d 또는 mixed_2d_3d. 이름상의 주장이며 확인된 스트림 속성이 아닙니다",
  "settings.refStereoLayout":
    "side_by_side, top_bottom, frame_sequential, row_interleaved, column_interleaved, checkerboard 또는 anaglyph. 지정되지 않았거나, 충돌하거나, 혼합된 경우 null",
  "settings.refStereoSampling":
    "사이드 바이 사이드나 탑/바텀의 경우 half 또는 full. 알 수 없으면 null",
  "settings.refStereoEncoding":
    "3D 표시로 명시적으로 확인된 경우 mvc. 알 수 없으면 null",
  "settings.refReleaseStereoscopyTokens":
    "표준 입체 토큰: stereo:two_d, stereo:three_d, stereo:mixed_2d_3d, stereo:has_3d, stereo:layout:<layout>, stereo:sampling:half/full, stereo:encoding:mvc, stereo:<field>_conflict. 비어 있으면 알 수 없음을 뜻합니다. 원본 normalized_tokens는 원래 의미를 유지합니다.",
  "settings.refReleaseRevision":
    "숫자 릴리스 리비전: 원본은 0, PROPER/REPACK/RERIP은 1, REPACK2는 2 등",
  "settings.refReleaseIsProper": "릴리스에 Proper 태그가 있으면 true",
  "settings.refReleaseIsRepack": "릴리스에 Repack 태그가 있으면 true",
  "settings.refReleaseIsAiEnhanced":
    "파서가 AI 향상 인코딩 표시를 감지하면 true",
  "settings.refReleaseIsHardcodedSubs":
    "릴리스 이름에서 하드코딩된 자막이 감지되면 true",
  "settings.refReleaseIsPasswordProtected":
    "인덱서 목록에서 릴리스를 비밀번호 보호로 표시했으면 true. 릴리스를 받을 때 고정된 인덱서 목록 사실이며, 인덱서가 밝히지 않았거나 목록 스냅샷을 보관하기 전에 스캔, 편입 또는 가져온 파일은 null입니다",
  "settings.refReleaseIsHdr10Plus":
    "릴리스 메타데이터에서 HDR10+가 감지되면 true",
  "settings.refReleaseIsHlg": "릴리스 메타데이터에서 HLG가 감지되면 true",
  "settings.refReleaseIs10Bit":
    "릴리스 메타데이터에서 10비트 비디오가 감지되면 true",
  "settings.refReleaseIsUncensored": "릴리스에 무삭제 태그가 있으면 true",
  "settings.refReleaseIsDubsOnly": "릴리스에 더빙 전용 태그가 있으면 true",
  "settings.refReleaseHasReleaseGroup":
    "비어 있지 않은 릴리스 그룹이 분석되면 true",
  "settings.refReleaseIsObfuscated":
    "릴리스 이름이 난독화된 것으로 보이면 true",
  "settings.refReleaseIsRetagged":
    "릴리스 이름이 재태그되었거나 재게시된 것으로 보이면 true",
  "settings.refReleaseStreamingService":
    "감지된 스트리밍 서비스 태그(있는 경우)",
  "settings.refReleaseEdition": "extended, IMAX, criterion 같은 에디션 태그",
  "settings.refReleaseAnimeVersion":
    "v2나 v3 같은 애니메이션 버전 번호(있는 경우)",
  "settings.refReleaseEpisodeReleaseType":
    "single_episode, multi_episode, season_pack, unknown 같은 에피소드 묶음 종류",
  "settings.refReleaseIsSeasonPack":
    "릴리스에 전체 또는 일부 시즌 팩이 포함된 것으로 보이면 true",
  "settings.refReleaseIsMultiEpisode":
    "릴리스에 여러 에피소드가 포함된 것으로 보이면 true",
  "settings.refReleaseGroup": "릴리스 그룹 또는 업로더 이름",
  "settings.refReleaseYear": "릴리스 연도",
  "settings.refReleaseParseConf": "분석 신뢰도 점수(0.0~1.0)",
  "settings.refReleaseSizeBytes":
    "파일 크기(바이트). 변환하려면 scryer.size_gib()를 사용하세요",
  "settings.refReleaseAgeDays":
    "인덱서 게시 시각부터 릴리스를 받은 시점까지의 일수(정수). 받을 때 고정된 인덱서 목록 사실로, 받은 시점의 경과일이며 이후 바뀌지 않습니다. 아직 받지 않은 릴리스는 현재 기준으로 계산합니다. 게시 시각을 모르면 null이며, 목록 스냅샷을 보관하기 전에 스캔, 편입 또는 가져온 파일도 null입니다",
  "settings.refReleaseThumbsUp":
    "인덱서의 추천(좋아요) 수. 릴리스를 받을 때 고정된 인덱서 목록 사실이며, 인덱서가 투표를 보고하지 않았거나 목록 스냅샷을 보관하기 전에 스캔, 편입 또는 가져온 파일은 null입니다",
  "settings.refReleaseThumbsDown":
    "인덱서의 비추천(싫어요) 수. 릴리스를 받을 때 고정된 인덱서 목록 사실이며, 인덱서가 투표를 보고하지 않았거나 목록 스냅샷을 보관하기 전에 스캔, 편입 또는 가져온 파일은 null입니다",
  "settings.refReleaseInfoHash":
    "목록에 있는 토렌트의 BitTorrent v1 인포 해시(소문자 16진수 40자리). Usenet, v2 전용 토렌트, 인덱서가 보고하지 않은 경우에는 null",
  "settings.refReleaseTracker":
    "목록이 연결하는 토렌트 페이지의 트래커: animebytes 또는 nyaa. 그 외 모든 목록에서는 null",
  "settings.refReleaseTrackerTorrentId":
    "해당 트래커에서의 토렌트 번호(텍스트). tracker가 null이면 항상 null",
  "settings.refReleaseExtra":
    "인덱서별 목록 속성(단일 값 및 값 목록)이며 input.release.extra.<key>로 읽을 수 있습니다. 릴리스를 받을 때 고정된 인덱서 목록 사실입니다. 목록 스냅샷을 보관하기 전에 스캔, 편입 또는 가져온 파일은 빈 객체이므로 모든 input.release.extra.<key> 조회가 null이 아니라 undefined이며, == null 같은 비교는 일치하지 않습니다",
  "settings.refReleaseProtocol":
    "다운로드 프로토콜: usenet, torrent 또는 http. 알 수 없으면 null입니다. 가져오기와 이후 재평가를 위해 목록에서 고정됩니다. 과거 파일은 목록에 프로토콜 메타데이터가 남아 있지 않으면 알 수 없음으로 유지됩니다.",
  "settings.ruleTestListingProtocol": "다운로드 프로토콜",
  "settings.ruleTestModeLabel": "테스트 대상",
  "settings.ruleTestModeRelease": "릴리스 이름",
  "settings.ruleTestModeStoredFile": "저장된 파일 테스트",
  "settings.ruleTestStoredFile": "저장된 파일",
  "settings.ruleTestStoredFileHelp":
    "파일 자체의 크기와 받을 때 고정된 인덱서 목록 사실로 평가합니다.",
  "settings.ruleTestStoredFileSelectTitle":
    "먼저 라이브러리 타이틀을 선택하세요",
  "settings.ruleTestStoredFileLoading": "파일을 불러오는 중…",
  "settings.ruleTestStoredFilePlaceholder": "파일 선택",
  "settings.ruleTestStoredFileNone":
    "이 타이틀 또는 에피소드에 파일이 없습니다",
  "settings.ruleTestStoredFileFilter": "파일 필터링",
  "settings.ruleTestStoredFileLoadFailed":
    "이 타이틀의 파일을 불러올 수 없습니다.",
  "settings.ruleTestListingFacts": "목록 사실",
  "settings.ruleTestListingFactsHelp":
    "선택 사항인 인덱서 목록 사실입니다. 비워 둔 항목은 규칙에서 알 수 없음(null)으로 처리됩니다. 릴리스의 경과일은 게시 시각부터 현재까지로 계산합니다.",
  "settings.ruleTestListingPublishedAt": "게시 시각",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31, 2024-01-31T12:00:00Z 또는 Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "추천",
  "settings.ruleTestListingThumbsDown": "비추천",
  "settings.ruleTestListingInfoHash": "인포 해시",
  "settings.ruleTestListingDetailsUrl": "상세 링크(AnimeBytes 또는 Nyaa)",
  "settings.ruleTestListingTrackerTorrent": "트래커의 토렌트",
  "settings.ruleTestListingPasswordProtected": "비밀번호 보호",
  "settings.ruleTestListingUnknown": "알 수 없음",
  "settings.ruleTestListingYes": "예",
  "settings.ruleTestListingNo": "아니요",
  "settings.ruleTestListingIndexerLanguages": "인덱서 언어(쉼표로 구분)",
  "settings.ruleTestListingExtra": "추가 속성(JSON 객체)",
  "settings.ruleTestListingPublishedAtInvalid":
    "게시 시각은 날짜(2024-01-31), 초와 시간대가 포함된 RFC 3339 시각(2024-01-31T12:00:00Z) 또는 RFC 2822 날짜(Wed, 31 Jan 2024 12:00:00 +0000)여야 합니다.",
  "settings.ruleTestListingVotesInvalid": "투표 수는 0 이상의 정수여야 합니다.",
  "settings.ruleTestListingInfoHashInvalid":
    "인포 해시는 16진수 40자리 또는 base32 문자 32자여야 합니다.",
  "settings.ruleTestListingExtraInvalid": "추가 속성은 JSON 객체여야 합니다.",
  "settings.ruleTestResultRelease": "평가된 릴리스",
  "settings.ruleTestResultListingUnknown":
    "목록 사실 알 수 없음: 이 파일은 목록 스냅샷을 보관하기 전에 스캔, 편입 또는 가져온 파일이므로 모든 목록 사실이 규칙에서 null입니다.",
  "settings.ruleTestResultAgeDays": "경과일(일)",
  "settings.ruleTestResultAgeAtGrab": "받을 때 {{days}}",
  "settings.ruleTestResultCapturedAt": "기록 시각",
  "settings.refSectionProfile": "— 활성 품질 프로필 구성",
  "settings.refProfileId": "프로필 고유 식별자",
  "settings.refProfileName": "프로필 표시 이름",
  "settings.refProfileMain":
    "타이틀의 기본 품질 프로필인지 여부. 추가된 품질 프로필이면 false",
  "settings.refProfileQualityTiers": "허용되는 품질 티어 목록(순서 있음)",
  "settings.refProfileArchivalQuality": "보관용으로 간주하는 최고 품질 티어",
  "settings.refProfileAllowUnknown": "인식되지 않은 품질의 허용 여부",
  "settings.refProfileSourceAllow": "허용된 소스(비어 있으면 모두 허용)",
  "settings.refProfileSourceBlock": "차단된 소스",
  "settings.refProfileVCodecAllow": "허용된 비디오 코덱(비어 있으면 모두 허용)",
  "settings.refProfileVCodecBlock": "차단된 비디오 코덱",
  "settings.refProfileACodecAllow": "허용된 오디오 코덱(비어 있으면 모두 허용)",
  "settings.refProfileACodecBlock": "차단된 오디오 코덱",
  "settings.refProfileAtmosPreferred": "가능하면 Dolby Atmos를 선호",
  "settings.refProfileDVAllowed": "Dolby Vision 릴리스 허용",
  "settings.refProfileHdrAllowed": "HDR 릴리스 허용",
  "settings.refProfilePreferRemux": "완전한 리먹스 릴리스를 선호",
  "settings.refProfileAllowBdDisk": "블루레이 디스크 소스 허용",
  "settings.refProfileAllowUpgrades": "기존 파일 업그레이드 허용",
  "settings.refProfilePreferDualAudio": "듀얼 오디오 릴리스를 선호",
  "settings.refProfileRequiredLangs": "필수 오디오 언어(ISO 639-3 코드)",
  "settings.refProfileScoringPersona":
    "확정된 페르소나: balanced, audiophile, efficient 또는 compatible",
  "settings.refProfileScoringOverrides":
    "명시적 프로필 선택. null이면 페르소나 기본값을 그대로 둡니다",
  "settings.refSectionScoringOverrides": "— 스코어링 재정의",
  "settings.refOverrideX265":
    "4K가 아닌 HEVC 허용. null이면 페르소나 기본값 상속",
  "settings.refOverrideDolbyVision":
    "대체 레이어 없는 Dolby Vision 거부. null이면 페르소나 기본값 상속",
  "settings.refOverrideCompact":
    "용량이 작은 인코딩 선호. null이면 페르소나 기본값 상속",
  "settings.refOverrideLossless":
    "무손실 오디오 선호. null이면 페르소나 기본값 상속",
  "settings.refOverrideUpscaled":
    "업스케일 릴리스 감점. null이면 페르소나 기본값 상속",
  "settings.refCtxCoverageTotalRuntime":
    "릴리스가 포함하는 범위의 총 러닝타임(분, 알려진 경우)",
  "settings.refCtxCoverageMemberRuntime":
    "포함된 항목 하나의 러닝타임(분, 알려진 경우)",
  "settings.refCtxCoverageMemberCount": "포함된 항목 수(알려진 경우)",
  "settings.refSectionContext": "— 타이틀 및 검색 컨텍스트",
  "settings.refCtxTitleId":
    "구체적인 타이틀을 이미 알고 있을 때의 Scryer 내부 타이틀 ID",
  "settings.refCtxLibraryName":
    "평가가 특정 라이브러리로 한정될 때 확정된 라이브러리 이름",
  "settings.refCtxMediaType":
    "평가 중인 미디어 유형. 보통 movie, series 또는 anime",
  "settings.refCtxCategory": "스코어링과 규칙 평가에 사용하는 카테고리 힌트",
  "settings.refCtxOriginalLanguage":
    "메타데이터가 제공하는 경우 정규화된 원래 타이틀 언어",
  "settings.refCtxOriginalCountry":
    "메타데이터가 제공하는 경우 정규화된 원래 타이틀 국가",
  "settings.refCtxInferredOriginalAudioLanguage":
    "표시가 없는 릴리스에 대해 추론한 정규화된 원어 오디오 언어",
  "settings.refCtxTags":
    "타이틀에 붙은 사용자 정의 태그(소문자)로, 관리자가 설정에서 관리하는 태그 목록에서 가져옵니다. 예약된 scryer: 설정 항목은 제외됩니다",
  "settings.refCtxHasExisting":
    "이 슬롯을 이미 채운 파일이 있으면 true. 다운로드 후 가져오기 검사에서만 설정되며, 인덱서 결과를 평가할 때는 항상 false입니다",
  "settings.refCtxExistingScore":
    "슬롯에 이미 있는 파일의 규칙 포함 전체 점수. 다운로드 후 가져오기 검사에서만 설정되며, 그 외에는 null입니다",
  "settings.refCtxSearchMode":
    "점수가 사용되는 곳: canonical(검색, 받기, 라이브러리 평가) 또는 post_download(다운로드한 파일의 가져오기 검사)",
  "settings.refCtxRuntimeMin":
    "평가 대상의 러닝타임(분). 다중 에피소드나 시즌 릴리스는 에피소드 합계입니다",
  "settings.refCtxIsAnime": "타이틀이 애니메이션으로 분류되면 true",
  "settings.refCtxIsFiller": "에피소드가 필러로 표시되면 true",
  "settings.refSectionBuiltinScore": "— 기본 제공 스코어링 엔진 결과",
  "settings.refBuiltinTotal":
    "기본 제공 스코어링 엔진의 총점. 기준 규칙이 있으면 이후 규칙은 여기서 기준 소계를 보며, 기준 규칙 자체는 0을 봅니다",
  "settings.refBuiltinBlocked": "기본 제공 규칙이 이 릴리스를 차단하면 true",
  "settings.refBuiltinCodes":
    "적용된 점수 코드 목록(예: quality_resolution_1080p). 기준 규칙이 있으면 그 코드도 포함됩니다",
  "settings.refSectionFile":
    "— 분석된 파일 메타데이터(인덱서 결과를 평가할 때는 null)",
  "settings.refFileVideoCodec": "미디어 분석으로 확인된 비디오 코덱",
  "settings.refFileVideoWidth": "확인된 비디오 너비(픽셀)",
  "settings.refFileVideoHeight": "확인된 비디오 높이(픽셀)",
  "settings.refFileVideoBitrateKbps": "확인된 비디오 비트레이트(kbps)",
  "settings.refFileVideoBitDepth": "확인된 비디오 비트 심도",
  "settings.refFileVideoHdrFormat":
    "Dolby Vision, HDR10, HDR10+, HLG 같은 확인된 HDR 형식",
  "settings.refFileDoviProfile": "Dolby Vision 프로필 번호(있는 경우)",
  "settings.refFileDoviBlCompatId":
    "Dolby Vision 베이스 레이어 호환성 ID(있는 경우)",
  "settings.refFileVideoFrameRate":
    "미디어 분석으로 확인된 프레임 레이트 문자열",
  "settings.refFileVideoProfile": "Main 10이나 High 같은 확인된 코덱 프로필",
  "settings.refFileAudioCodec": "확인된 기본 오디오 코덱",
  "settings.refFileAudioProfile":
    "LC, Dolby TrueHD + Dolby Atmos, DTS-HD MA + DTS:X IMAX 같은 확인된 기본 오디오 프로필 또는 확장 레이블",
  "settings.refFileAudioChannels": "확인된 기본 오디오 채널 수",
  "settings.refFileAudioBitrateKbps": "확인된 기본 오디오 비트레이트(kbps)",
  "settings.refFileAudioLanguages": "실제 파일에서 감지된 모든 오디오 언어",
  "settings.refFileAudioStreams":
    "오디오 스트림별 세부 정보. 아래 input.file.audio_streams[]를 참조하세요",
  "settings.refFileSubtitleLanguages": "실제 파일에서 감지된 모든 자막 언어",
  "settings.refFileSubtitleCodecs": "실제 파일에서 감지된 모든 자막 코덱",
  "settings.refFileSubtitleStreams":
    "자막 스트림별 세부 정보. 아래 input.file.subtitle_streams[]를 참조하세요",
  "settings.refFileHasMultiAudio":
    "실제 파일에 오디오 스트림이 여러 개 있으면 true",
  "settings.refFileDurationSeconds": "확인된 재생 시간(초)",
  "settings.refFileNumChapters": "컨테이너가 챕터를 제공할 때 확인된 챕터 수",
  "settings.refFileContainerFormat": "matroska나 mp4 같은 확인된 컨테이너 형식",
  "settings.refSectionAudioStreams": "— 중첩된 오디오 스트림 항목",
  "settings.refAudioStreamCodec": "스트림별 오디오 코덱",
  "settings.refAudioStreamProfile":
    "스트림별 확인된 오디오 프로필 또는 확장 레이블",
  "settings.refAudioStreamChannels": "스트림별 채널 수",
  "settings.refAudioStreamLanguage": "스트림별 언어 코드",
  "settings.refAudioStreamName": "스트림별 오디오 트랙 제목(있는 경우)",
  "settings.refAudioStreamBitrateKbps": "스트림별 비트레이트(kbps)",
  "settings.refSectionSubtitleStreams": "— 중첩된 자막 스트림 항목",
  "settings.refSubtitleStreamCodec": "스트림별 자막 코덱",
  "settings.refSubtitleStreamLanguage": "스트림별 언어 코드",
  "settings.refSubtitleStreamName": "스트림별 자막 트랙 제목(있는 경우)",
  "settings.refSubtitleStreamForced":
    "자막 스트림이 강제로 표시되어 있으면 true",
  "settings.refSubtitleStreamDefault":
    "자막 스트림이 기본으로 표시되어 있으면 true",
  "settings.refSectionBuiltins": "Scryer 사용자 지정 함수",
  "settings.refBuiltinsIntro":
    "이 헬퍼 함수는 핵심 Rego 기본 제공 함수, regex, time과 함께 Rego 규칙에서 사용할 수 있습니다. encoding, glob, semver, net, http 같은 다른 OPA 기본 제공 함수 그룹은 사용할 수 없습니다.",
  "settings.subtitles": "자막",
  "settings.subtitlesDescription":
    "자막 언어, 일치 임곗값, 동기화 동작, 제공자 연결을 구성합니다.",
  "settings.existingSubtitleProviders": "구성된 자막 제공자",
  "settings.subtitleProviderType": "제공자",
  "settings.subtitleProviderStatus": "상태",
  "settings.subtitleProviderFacets": "콘텐츠 유형",
  "settings.subtitleProviderFacetsHelp":
    "Scryer는 선택한 콘텐츠 유형에 대해서만 이 제공자를 검색합니다. 플러그인 권장 사항이 기본값을 정하지만 선택을 제한하지는 않습니다.",
  "settings.subtitleProviderEmpty": "아직 구성된 자막 제공자가 없습니다.",
  "settings.subtitleProviderCreate": "자막 제공자 추가",
  "settings.subtitleProviderCreateNew": "새 자막 제공자 만들기",
  "settings.subtitleProviderEdit": "자막 제공자 편집",
  "settings.subtitleProviderConfirmDiscardTitle":
    "현재 자막 제공자 편집 내용을 버릴까요?",
  "settings.subtitleProviderConfirmDiscardDescription":
    "현재 자막 제공자 편집 내용이 사라집니다.",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "자막 제공자를 만들었습니다.",
  "settings.subtitleProviderUpdated": "자막 제공자를 업데이트했습니다.",
  "settings.subtitleProviderDeleted": "{{name}}을(를) 삭제했습니다.",
  "settings.subtitleProviderNoActivity": "아직 활동 없음",
  "settings.subtitleProviderDisabledUntil": "{{time}}까지 비활성화됨",
  "settings.subtitleProviderLastError": "마지막 오류 {{time}}",
  "settings.subtitleProviderUnknownType":
    "이 제공자 유형은 설치되어 있지만 필드 스키마를 아직 사용할 수 없습니다.",
  "settings.subtitleProviderSecretStored":
    "바꾸지 않으면 저장된 값을 유지합니다",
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
  "settings.sub.hiExclude": "청각 장애인용 제외",
  "settings.sub.hiAccept": "청각 장애인용 허용",
  "settings.sub.hiRequire": "청각 장애인용 필수",
  "settings.sub.forcedRow": "강제",
  "settings.sub.addForcedRow": "강제 자막도 받기",
  "settings.sub.addFullRow": "전체 자막도 받기",
  "settings.sub.profilesTitle": "언어 프로필",
  "settings.sub.profilesDescription":
    "각 라이브러리가 원하는 자막 언어입니다. 프로필이 없는 라이브러리는 기본 프로필을 사용합니다.",
  "settings.sub.profileNew": "새 프로필",
  "settings.sub.profileEdit": "프로필 편집",
  "settings.sub.profileDefaultBadge": "기본",
  "settings.sub.profileNoLanguages": "언어 없음",
  "settings.sub.profileNoLanguagesHelp":
    "언어가 없는 프로필은 자막을 원하지 않습니다.",
  "settings.sub.libraryProfiles": "라이브러리 프로필",
  "settings.sub.libraryProfileLabel": "{{library}} 프로필",
  "settings.sub.profileAudioCondition": "오디오 조건",
  "settings.sub.profileAudioAny": "항상",
  "settings.sub.profileAudioSkip": "오디오가 이 언어이면 건너뛰기",
  "settings.sub.profileAudioOnly": "오디오가 이 언어일 때만",
  "settings.sub.profileCutoff": "컷오프",
  "settings.sub.profileCutoffHelp": "이것을 찾으면 검색을 멈춥니다.",
  "settings.sub.profileCutoffNone": "모든 언어",
  "settings.sub.profileCutoffAny": "아무 언어 하나",
  "settings.sub.profileSaved": "프로필 {{name}}을(를) 저장했습니다.",
  "settings.sub.profileDeleted": "프로필 {{name}}을(를) 삭제했습니다.",
  "settings.sub.profileDeleteConfirm": "자막 프로필 {{name}}을(를) 삭제할까요?",
  "settings.sub.profileDeleteDescription":
    "라이브러리나 타이틀이 아직 사용 중인 프로필은 삭제할 수 없습니다.",
  "settings.sub.profileInUseByLibrary":
    "{{library}} 라이브러리에서 이 자막 프로필을 사용하고 있습니다. 먼저 다른 프로필을 선택하세요.",
  "settings.sub.profileInUseByTitle":
    "{{title}} 타이틀에서 이 자막 프로필을 사용하고 있습니다. 먼저 다른 프로필을 선택하세요.",
  "settings.sub.libraryProfileSaved":
    "{{library}}의 자막 프로필을 업데이트했습니다.",
  "settings.sub.removeLanguageRow": "이 행 제거",
  "settings.sub.countImageSubtitles": "내장 이미지 자막 포함",
  "settings.sub.countImageSubtitlesHelp":
    "동영상 안의 PGS 및 VobSub 트랙을 해당 언어로 칩니다. 그래도 텍스트 자막을 받으려면 끄세요. 해설 트랙은 절대 포함하지 않습니다.",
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
  "settings.sub.syncPluginRequiredTitle": "향상된 자막 동기화 필요",
  "settings.sub.syncPluginRequiredDescription":
    "자동 타이밍 보정 설정을 사용하려면 {{plugin}}을(를) 설치하세요.",
  "settings.sub.syncPluginLoadingCatalog": "플러그인 카탈로그를 확인하는 중...",
  "settings.sub.syncPluginInstall": "플러그인 설치",
  "settings.sub.syncPluginInstalling": "설치하는 중...",
  "settings.sub.syncPluginUnavailable":
    "플러그인 카탈로그에서 Enhanced Subtitle Sync를 사용할 수 없습니다.",
  "settings.sub.syncPluginBlocked":
    "Enhanced Subtitle Sync를 설치할 수 없습니다: {{reason}}",
  "settings.sub.syncPluginDisabled":
    "Enhanced Subtitle Sync가 설치되어 있지만 비활성화되어 있습니다. 타이밍 보정을 사용하려면 플러그인에서 활성화하세요.",
  "settings.sub.syncPluginInstalled": "{{plugin}} 설치됨",
  "settings.sub.syncPluginLoadFailed":
    "플러그인 카탈로그를 불러올 수 없습니다.",
  "settings.sub.syncPluginInstallFailed":
    "{{plugin}}을(를) 설치할 수 없습니다: {{error}}",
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
  "settings.pp.envDescription":
    "스크립트는 SCRYER_METADATA의 JSON 페이로드와 아래의 편의 변수를 받습니다. Scryer에 값이 없으면 null일 수 있습니다.",
  "settings.pp.created": "스크립트가 생성되었습니다.",
  "settings.pp.updated": "스크립트가 업데이트되었습니다.",
  "settings.pp.deleted": "스크립트가 삭제되었습니다.",
  "settings.pp.toggled": "스크립트 {{state}}.",
  "settings.pp.createNewScript": "새 스크립트 만들기",
  "settings.pp.confirmDiscardTitle":
    "현재 후처리 스크립트 편집 내용을 버릴까요?",
  "settings.pp.confirmDiscardDescription":
    "현재 후처리 스크립트 편집 내용이 사라집니다.",
  "settings.pp.inlineShellConfirmTitle": "인라인 셸 스크립트를 허용할까요?",
  "settings.pp.inlineShellConfirmDescription":
    "인라인 후처리 스크립트는 가져온 후 서버 셸에서 실행됩니다. 검토하고 신뢰하는 스크립트만 저장하세요.",
  "settings.pp.inlineShellConfirm": "인라인 셸 허용",
  "settings.plugins": "플러그인",
  "settings.scripts": "스크립트",
  "settings.pluginRuntimeMemoryEstimate": "예상 플러그인 런타임 메모리 사용량",
  "settings.pluginsRefresh": "레지스트리 새로고침",
  "settings.pluginAutoUpdateEnabled": "플러그인 패치 자동 업데이트",
  "settings.pluginAutoUpdateEnabledHelp":
    "활성화하면 예약된 「Plugin Catalog Refresh」 작업(수동 실행 포함)이 공식 플러그인을 최신 패치 버전으로 업데이트하고(예: 1.0.1 → 1.0.2), 설치된 버전의 최적화 빌드가 있으면 함께 설치합니다. 마이너 및 메이저 버전은 운영자가 직접 관리합니다.",
  "settings.pluginsUpdateAll": "모두 업데이트",
  "settings.pluginsUpdatingAll": "모두 업데이트하는 중…",
  "settings.host": "호스트",
  "settings.port": "포트",
  "settings.baseUrl": "기본 URL",
  "settings.externalUrl": "외부 URL",
  "settings.externalUrlHint":
    "Jellyfin 또는 Emby 재생 링크에 사용하는 브라우저용 URL입니다.",
  "label.watchIn": "다음에서 보기:",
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
  "settings.pluginInstallDownloading": "다운로드 중",
  "settings.pluginInstallVerifying": "확인 중",
  "settings.pluginInstallInstalling": "설치 중",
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
  "settings.pluginVerifiedCommunity": "검증된 커뮤니티",
  "settings.pluginUnverified": "검증되지 않음",
  "settings.pluginOverride": "재정의",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "업데이트: v{{version}}",
  "settings.pluginUpgrade": "v{{version}}으로 업그레이드",
  "settings.pluginOptimizedBuildAvailable": "최적화된 빌드 사용 가능",
  "settings.pluginInstallOptimizedBuild": "최적화된 빌드 설치",
  "status.pluginInstalled": "'{{name}}' 플러그인이 설치되었습니다.",
  "status.pluginInstallAlreadyInProgress":
    "플러그인 '{{name}}'을(를) 이미 설치하거나 업그레이드하는 중입니다.",
  "status.pluginInstallFailedWithReason":
    "플러그인 '{{name}}'을(를) 설치하지 못했습니다: {{reason}}",
  "status.pluginRevertedToBundled":
    "'{{name}}' 플러그인이 내장 버전으로 되돌아갔습니다.",
  "status.pluginUninstalled": "'{{name}}' 플러그인이 제거되었습니다.",
  "status.pluginUpgraded":
    "'{{name}}' 플러그인이 v{{version}}으로 업그레이드되었습니다.",
  "status.pluginsUpgradeQueued":
    "플러그인 {{count}}개의 업그레이드를 대기열에 넣었습니다.",
  "status.pluginAutoUpdateSettingsSaved":
    "플러그인 자동 업데이트 설정이 저장되었습니다.",
  "status.pluginToggled": "'{{name}}' 플러그인이 {{state}}되었습니다.",
  "status.catalogRefreshed": "플러그인 카탈로그를 새로 고쳤습니다.",
  "form.indexerNamePlaceholder": "내 Newznab 인덱서",
  "form.indexerRateLimitSeconds": "쿼리 사이 최소 간격(초)",
  "form.indexerRateLimitSecondsPlaceholder": "지연 없음",
  "form.indexerRateLimitSecondsInvalid":
    "쿼리 사이 최소 간격은 정수여야 하며, 지연이 없으면 비워 두세요.",
  "form.indexerMaxQueriesPerMinute": "분당 최대 쿼리 수",
  "form.indexerMaxQueriesPerMinutePlaceholder": "제한 없음",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "분당 최대 쿼리 수는 1 이상의 정수여야 하며, 제한이 없으면 비워 두세요.",
  "form.indexerMaxRequestsPerMonth": "월별 최대 요청 수",
  "form.indexerMaxGrabsPerMonth": "월별 최대 받기 수",
  "form.indexerMonthlyLimitPlaceholder": "제한 없음",
  "form.indexerMonthlyLimitHelp":
    "이 Scryer 인스턴스에서 관찰한 트래픽만 셉니다. 받기는 릴리스를 내려받기 전에 예약되며, 결과가 불확실하면 계속 집계됩니다. 제한은 매월 1일 00:00 UTC에 초기화됩니다.",
  "form.indexerMaxRequestsPerMonthInvalid":
    "월별 최대 요청 수는 1 이상의 정수여야 하며, 제한이 없으면 비워 두세요.",
  "form.indexerMaxGrabsPerMonthInvalid":
    "월별 최대 받기 수는 1 이상의 정수여야 하며, 제한이 없으면 비워 두세요.",
  "form.indexerMaxRequestsPerDay": "일별 최대 요청 수",
  "form.indexerMaxGrabsPerDay": "일별 최대 받기 수",
  "form.indexerDailyLimitHelp":
    "일별 한도는 UTC 기준 달력 날짜로 계산되며 매일 00:00 UTC에 초기화됩니다.",
  "form.indexerMaxRequestsPerDayInvalid":
    "일별 최대 요청 수는 1 이상의 정수여야 하며, 제한이 없으면 비워 두세요.",
  "form.indexerMaxGrabsPerDayInvalid":
    "일별 최대 받기 수는 1 이상의 정수여야 하며, 제한이 없으면 비워 두세요.",
  "form.providerTypePlaceholder": "제공자 유형",
  "form.subtitleProviderValidation": "이름과 제공자 유형은 필수입니다.",
  "form.subtitleProviderFacetsRequired":
    "콘텐츠 유형을 하나 이상 선택하세요. Scryer는 콘텐츠 유형이 없는 제공자는 검색하지 않습니다.",
  "form.apiKeyInputPlaceholder": "API 키",
  "form.apiKeyStoredPlaceholder": "저장됨 (유지하려면 비워두세요)",
  "form.usernamePlaceholder": "사용자명",
  "form.passwordPlaceholder": "비밀번호",
  "form.newPasswordPlaceholder": "새 비밀번호",
  "form.indexerValidation": "이름, 제공자 유형, 기본 URL은 필수입니다.",
  "qualityProfile.noProfilesFound": "프로필을 찾을 수 없습니다.",
  "qualityProfile.createNewProfile": "새 품질 프로필 만들기",
  "qualityProfile.editProfile": "품질 프로필 편집",
  "qualityProfile.confirmDiscardTitle":
    "현재 품질 프로필 편집 내용을 버릴까요?",
  "qualityProfile.confirmDiscardDescription":
    "현재 품질 프로필 편집 내용이 사라집니다.",
  "qualityProfile.profileNameLabel": "프로필 이름",
  "qualityProfile.qualityTiersAndArchival": "품질 티어 및 보관 품질",
  "qualityProfile.qualityPreference": "품질 선호도",
  "qualityProfile.noQualityTiersSelected": "품질 티어가 선택되지 않았습니다.",
  "qualityProfile.removeQualityTier": "{{value}} 품질 티어 제거",
  "qualityProfile.addQualityTier": "{{value}}을(를) 선택에 추가",
  "qualityProfile.availableQualityTiers": "사용 가능한 품질 티어",
  "qualityProfile.allQualityTiersSelected": "모든 품질 티어가 선택되었습니다.",
  "qualityProfile.archivalQuality": "보관 품질",
  "qualityProfile.archivalQualityInfo": "장기 보존을 위한 품질 수준입니다.",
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
  "episode.airingToday": "오늘 방영",
  "episode.notAired": "미방영",
  "episode.noBlockedReleases": "이 에피소드에 기록된 차단된 릴리스가 없습니다.",
  "episode.untitledRelease": "제목 없는 릴리스",
  "episode.filler": "필러",
  "episode.recap": "총집편",
  "episode.titleTba": "미정",
  "episode.special": "특별편",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "대체",
  "seasonSection.seasonSearchResults": "{{season}} 검색 결과",
  "seasonSection.noEpisodeRecords": "이 시즌에 대한 에피소드 기록이 없습니다.",
  "seriesOverview.selectColumn": "선택",
  "seriesOverview.layoutSeasonOther": "기타 에피소드",
  "seriesOverview.officialEpisodeNumber": "공식 번호: {{number}}",
  "seriesOverview.selectEpisodeForDelete": "{{name}} 선택",
  "seriesOverview.selectSeasonForDelete": "{{name}}의 모든 에피소드 선택",
  "seriesOverview.deleteSelectedEpisodeFiles": "선택한 {{count}}개 삭제",
  "seriesOverview.deleteEpisodeFilesTitle": "선택한 에피소드 파일 삭제",
  "seriesOverview.deleteEpisodeFilesDescription":
    "선택한 에피소드의 디스크 파일을 영구 삭제합니다. 에피소드 기록은 유지됩니다.",
  "seriesOverview.deleteEpisodeFilesSummary":
    "에피소드 {{episodes}}개에 걸친 파일 {{files}}개",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "파일 {{count}}개는 미리 볼 수 없어 삭제에 실패할 수 있습니다.",
  "mediaFile.pendingScan": "스캔 대기 중",
  "mediaFile.scanFailed": "스캔 실패",
  "mediaFile.reviewRequired": "검토 필요",
  "mediaFile.discReviewInventory":
    "최근 검사에서 찾은 타이틀입니다. 검증된 선택을 저장할 때까지 저장된 선택과 에피소드 매핑은 그대로 유지됩니다.",
  "scoring.current": "현재 점수",
  "scoring.score": "점수",
  "scoring.previous": "이전 점수",
  "scoring.change": "변화",
  "scoring.decision": "판정",
  "scoring.manualOverride": "수동 선택",
  "scoring.needsRefresh": "새로 고침 필요",
  "scoring.timeSensitive": "시간에 따라 변함",
  "scoring.customRule": "사용자 지정 규칙",
  "scoring.systemRule": "시스템 규칙",
  "scoring.rejected": "거부됨",
  "scoring.refreshOne": "점수 새로 고침",
  "scoring.refreshSelected": "점수 새로 고침",
  "scoring.refreshFailed":
    "점수를 새로 고칠 수 없습니다. 선택 항목과 권한을 확인하세요.",
  "mediaFile.primary": "기본",
  "mediaFile.additional": "추가",
  "mediaFile.makePrimary": "기본으로 설정",
  "mediaFile.audioCount": "{{count}}개 오디오",
  "mediaFile.commentary": "코멘터리",
  "mediaFile.audioDescription": "화면 해설",
  "mediaFile.hearingImpaired": "청각 장애인용",
  "mediaFile.program": "프로그램 {{id}}",
  "mediaFile.discTitle": "디스크 재생 타이틀",
  "mediaFile.discReviewAction": "디스크 확인 필요",
  "mediaFile.discOutcomeAutomatic":
    "타이틀 {{id}}({{duration}})을(를) 재생합니다. 가장 긴 완전한 타이틀로 자동 선택되었습니다.",
  "mediaFile.discOutcomeManual":
    "타이틀 {{id}}({{duration}})을(를) 재생합니다. 직접 선택했으며, 이 디스크의 자동 선택은 꺼져 있습니다.",
  "mediaFile.discOutcomeUnselected":
    "재생할 수 있는 타이틀을 선택할 수 없습니다. 아래에서 하나를 고르세요.",
  "mediaFile.discOutcomeIncomplete":
    "선택한 타이틀의 검사가 완료되지 않았습니다({{status}}). 완전한 타이틀을 고르거나 파일을 다시 확인하세요.",
  "mediaFile.discChooseTitle": "재생할 타이틀",
  "mediaFile.discAutomaticCurrent": "현재 타이틀 {{id}}",
  "mediaFile.discTitleChapterCount": "챕터 {{count}}개",
  "mediaFile.discTitleAudioCount": "오디오 트랙 {{count}}개",
  "mediaFile.discTitleNotSelectable": "검사 {{status}}",
  "mediaFile.discTitleMissing": "더 이상 디스크에 없음",
  "mediaFile.discPlaying": "재생 중",
  "mediaFile.discUseTitle": "이 타이틀 사용",
  "mediaFile.discStreamsAndChapters": "스트림 및 챕터",
  "mediaFile.discTechnicalDetails": "기술 세부 정보",
  "mediaFile.discTitleIdentity": "타이틀 {{id}}",
  "mediaFile.discInspectTitles": "타이틀 스트림 및 챕터 검사",
  "mediaFile.discAngleInventory":
    "앵글 {{count}}개. 미디어 검사는 가능한 경우 첫 번째 앵글을 대상으로 합니다.",
  "mediaFile.discTitleAliases": "동일한 타이틀 ID: {{ids}}",
  "mediaFile.discTitleBudgetExhausted":
    "이 타이틀의 검사가 탐색 한도에 도달했습니다.",
  "mediaFile.discTitleStreams": "타이틀 스트림",
  "mediaFile.discTitleStreamsUnknown":
    "이 타이틀의 스트림 메타데이터를 복구하지 못했습니다.",
  "mediaFile.discTitleChapters": "타이틀 챕터",
  "mediaFile.discTitleChaptersUnknown":
    "이 타이틀의 챕터 메타데이터를 복구하지 못했습니다.",
  "mediaFile.discChapterIdentity": "챕터 {{id}}",
  "mediaFile.discEpisodeMapping": "디스크 타이틀을 에피소드에 매핑",
  "mediaFile.discMappingScope":
    "디스크에 수록된 재생 타이틀마다 에피소드를 하나씩 선택하세요. 매핑되지 않은 타이틀은 에피소드를 사용 가능하게 만들지 않습니다. ISO는 하나의 파일로 유지됩니다.",
  "mediaFile.discMappingSave": "에피소드 매핑 저장",
  "mediaFile.discMappingFailed": "에피소드 매핑을 저장할 수 없습니다",
  "mediaFile.discMappingLoading": "에피소드를 불러오는 중…",
  "mediaFile.discMappingNone": "에피소드 없음",
  "mediaFile.discAutomatic": "자동으로 가장 긴 유효 타이틀",
  "mediaFile.discSaving": "타이틀을 검사하는 중…",
  "mediaFile.discSelectionFailed": "디스크 타이틀 선택을 저장할 수 없습니다",
  "mediaFile.analysisHeading": "미디어 검사 {{status}}",
  "mediaFile.analysisLatestInspection": "최근 검사 {{status}}, {{time}}",
  "mediaFile.analysisPreviousRetained": "이전에 저장된 검사 결과를 유지합니다.",
  "mediaFile.analysisNoneSaved": "이 파일에 저장된 검사 결과가 없습니다.",
  "mediaFile.analysisBudgetExhausted": "검사 한도를 모두 사용했습니다.",
  "mediaFile.analysisSummary":
    "길이 {{duration}} · 전체 {{overall}} · 비디오 {{video}}",
  "mediaFile.analysisBudgetStopped": "탐색 한도에 도달해 검사를 중단했습니다.",
  "mediaFile.analysisProgram": "프로그램 {{id}}",
  "mediaFile.analysisProgramStreams": "스트림 {{ids}}",
  "mediaFile.analysisSelected": "선택됨",
  "mediaFile.analysisChapters": "챕터",
  "mediaFile.analysisAttachments": "첨부 파일",
  "mediaFile.analysisUnknownType": "알 수 없는 유형",
  "mediaFile.analysisBytes": "{{count}}바이트",
  "mediaFile.analysisCaptionService":
    "{{standard}} 캡션 서비스 {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "알 수 없는 언어",
  "mediaFile.streamUnknownCodec": "알 수 없는 코덱",
  "mediaFile.streamLanguage": "언어",
  "mediaFile.streamProfileLevel": "프로필 / 레벨",
  "mediaFile.streamBitrate": "비트레이트",
  "mediaFile.streamEstimatedBitrate": "추정 비트레이트",
  "mediaFile.streamDimensions": "크기",
  "mediaFile.streamPixelFormat": "픽셀 형식 / 심도",
  "mediaFile.streamFieldOrder": "필드 순서",
  "mediaFile.streamAspectRotation": "화면비 / 회전",
  "mediaFile.streamDeclaredFrameRate": "선언된 프레임 레이트",
  "mediaFile.streamObservedFrameRate": "관찰된 프레임 레이트",
  "mediaFile.streamVfrUnknown": "가변 프레임 레이트 여부 알 수 없음",
  "mediaFile.streamVfrObserved": "가변 프레임 레이트 관찰됨",
  "mediaFile.streamVfrNotObserved": "고정 프레임 레이트",
  "mediaFile.streamHdr": "HDR 신호",
  "mediaFile.streamNoHdr": "없음",
  "mediaFile.streamColor": "색 원색 / 전달 특성 / 행렬",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "마스터링 휘도",
  "mediaFile.streamDolbyVision": "Dolby Vision 프로필 / 호환성",
  "mediaFile.streamChannels": "채널 / 레이아웃",
  "mediaFile.streamSampleRate": "샘플 레이트 / 형식",
  "mediaFile.streamSampleDepth": "샘플 심도",
  "mediaFile.streamUnknownLayout": "알 수 없는 레이아웃",
  "mediaFile.diagnose": "구조 헤더 검사",
  "mediaFile.diagnosing": "헤더를 검사하는 중…",
  "mediaFile.diagnosticsFailed": "이 파일을 검사할 수 없습니다",
  "mediaFile.diagnosticsScope":
    "제한된 헤더 샘플링은 모든 패킷이나 디코딩된 영상 및 오디오 내용을 검증하지 않습니다.",
  "mediaFile.diagnosticsRead": "{{milliseconds}}ms 동안 {{bytes}}바이트 읽음",
  "mediaFile.diagnosticsSamples":
    "전송 패킷 {{packets}}개와 프레임 헤더 {{frames}}개 샘플링함",
  "mediaFile.diagnosticsCoverage": "소스 바이트의 {{percent}}% 검사함",
  "mediaFile.diagnosticsRanges": "검사한 바이트 범위",
  "mediaFile.diagnosticsTruncated":
    "보고서 한도에 도달하여 일부 범위나 경고가 생략되었습니다.",
  "mediaFile.subtitleCount": "{{count}}개 자막",
  "mediaFile.delete": "파일 삭제",
  "mediaFile.deletePermanently": "영구 삭제",
  "mediaFile.deleteRecycleHint":
    "삭제하면 파일이 휴지통으로 이동하며 휴지통에서 복원할 수 있습니다. .nfo 및 자막 파일은 그대로 남습니다.",
  "mediaFile.markBad": "불량 표시",
  "mediaFile.markBadFile": "불량 표시: {{file}}",
  "mediaFile.numberedVersion": "파일 버전 {{number}}",
  "mediaFile.markBadDescription":
    "{{file}}을(를) 불량으로 신고합니다. 이후 처리는 신고 규칙이나 운영자가 결정합니다.",
  "mediaFile.markBadOnly": "불량 표시만",
  "mediaFile.markBadOnlyHint":
    "파일을 디스크에 두고 불량으로 표시하여 이 타이틀에 같은 파일을 다시 가져오지 않게 합니다.",
  "mediaFile.markBadDeleteSearch": "불량 표시, 삭제 후 검색",
  "mediaFile.markBadDeleteSearchHint":
    "운영자에게 파일 삭제와 대체 파일 검색도 요청합니다.",
  "mediaFile.markBadReason": "이 파일에 어떤 문제가 있나요?",
  "mediaIssue.reasonLabel": "이유",
  "mediaIssue.reason.corrupted": "재생되지 않거나 손상된 채로 재생됨",
  "mediaIssue.reason.wrongContent": "잘못된 영화 또는 에피소드",
  "mediaIssue.reason.wrongLanguage": "잘못된 오디오 언어",
  "mediaIssue.reason.audioOutOfSync": "오디오 싱크 어긋남",
  "mediaIssue.reason.poorQuality": "표시된 품질보다 훨씬 나쁨",
  "mediaIssue.reason.other": "기타",
  "mediaFile.submitBadReport": "신고 제출",
  "mediaFile.markBadSubmitted": "불량 미디어 신고를 제출했습니다",
  "mediaFile.markBadApplied": "파일을 불량으로 표시했습니다",
  "mediaFile.markBadDeleting":
    "파일을 불량으로 표시했습니다. 삭제하고 대체 파일을 검색하는 중입니다.",
  "mediaFile.markBadSubmitFailed":
    "신고를 제출할 수 없습니다. 이 버전을 아직 사용할 수 있는지 확인하고 다시 시도하세요.",
  "mediaIssue.reviewTitle": "불량 미디어 검토",
  "mediaIssue.reviewHint":
    "불량으로 표시된 파일은 해당 타이틀의 차단된 릴리스에서 표시를 해제할 수 있습니다.",
  "mediaIssue.library": "라이브러리",
  "mediaIssue.reviewStatus": "검토 상태",
  "mediaIssue.pending": "검토 대기 중",
  "mediaIssue.approved": "수락됨",
  "mediaIssue.rejected": "거부됨",
  "mediaIssue.canceled": "취소됨",
  "mediaIssue.allReports": "모든 신고",
  "mediaIssue.noPending": "이 라이브러리에서 검토를 기다리는 신고가 없습니다.",
  "mediaIssue.noReports": "이 라이브러리에 불량 미디어 신고가 없습니다.",
  "mediaIssue.reportsFailed":
    "신고를 불러올 수 없습니다. 새로 고쳐 다시 시도하세요.",
  "mediaIssue.previousPage": "이전 페이지",
  "mediaIssue.nextPage": "다음 페이지",
  "mediaIssue.viewReport": "신고 보기",
  "mediaIssue.hideReport": "신고 숨기기",
  "mediaIssue.episodes": "에피소드",
  "mediaIssue.requestedAction": "요청된 조치",
  "mediaIssue.approvedAction": "수행된 조치",
  "mediaIssue.executionError": "실행 오류",
  "mediaIssue.notStarted": "시작된 조치 없음",
  "mediaIssue.blocked": "불량으로 표시됨",
  "mediaIssue.deleting": "삭제 중",
  "mediaIssue.deleteFailed": "삭제 실패",
  "mediaIssue.noEligibleRelease": "적합한 대체 릴리스 없음",
  "mediaIssue.downloadQueued": "대체 다운로드 대기 중",
  "mediaIssue.replacementImported": "대체 파일 가져옴",
  "mediaIssue.searching": "대체 검색",
  "mediaIssue.delete": "삭제",
  "mediaIssue.deleteTitle": "이 파일을 삭제하고 다시 검색할까요?",
  "mediaIssue.deleteHint":
    "파일을 불량으로 표시하고, 다운로드 폴더에 남은 사본과 함께 삭제합니다. 그런 다음 Scryer가 대체 파일을 검색합니다.",
  "mediaIssue.deleteRecycleHint":
    "파일을 불량으로 표시하고, 다운로드 폴더에 남은 사본과 함께 휴지통으로 옮깁니다. 그런 다음 Scryer가 대체 파일을 검색합니다.",
  "mediaIssue.deletePermanentHint":
    "휴지통이 꺼져 있습니다. 파일을 불량으로 표시하고, 다운로드 폴더에 남은 사본과 함께 영구 삭제합니다. 그런 다음 Scryer가 대체 파일을 검색합니다.",
  "mediaIssue.deleteAndSearch": "삭제 후 검색",
  "mediaIssue.markBadKeepFile": "불량 표시, 파일 유지",
  "mediaIssue.markBadTitle": "이 파일을 불량으로 표시할까요?",
  "mediaIssue.markBadHint":
    "파일은 디스크에 남습니다. 이 타이틀에 같은 파일을 다시 가져오지 않습니다.",
  "mediaIssue.rejectTitle": "이 신고를 거부할까요?",
  "mediaIssue.hardLinkedPair":
    "이 파일은 다운로드 폴더의 사본과 하드 링크되어 있어 두 이름이 같은 데이터를 가리킵니다. 두 이름을 모두 지워야 공간이 확보됩니다. 두 이름을 모두 삭제하거나 취소하세요.",
  "mediaIssue.deleteBothNames": "두 이름 모두 삭제",
  "mediaIssue.unexpectedPreviewScope":
    "미리 보기가 정확히 하나의 미디어 파일을 가리키지 않아 이 파일을 삭제할 수 없습니다.",
  "mediaIssue.reviewSaved":
    "검토를 저장했습니다. 실행 상태를 보려면 모든 신고로 전환하세요.",
  "mediaIssue.recycleBinUnavailable":
    "휴지통이 켜져 있지만 사용할 수 없어 아무것도 삭제하지 않았습니다. 휴지통 설정을 확인하거나, 파일을 불량으로 표시하고 유지하세요.",
  "mediaIssue.remediationUnavailable":
    "이 신고는 선택한 조치의 대상이 아닙니다.",
  "mediaIssue.reportedFileChanged":
    "신고된 파일이 더 이상 신고 내용과 일치하지 않습니다. 현재 파일에 대해 새로 신고해 달라고 요청하세요.",
  "mediaIssue.reject": "거부",
  "mediaIssue.rejectHint":
    "파일을 불량으로 표시하지 않으며 디스크에서도 아무것도 바뀌지 않습니다.",
  "subtitle.batchProgress":
    "자막 검색 중: {{total}}개 중 {{completed}}개 처리됨.",
  "subtitle.batchCompleted":
    "자막 검색 완료: {{downloaded}}개 다운로드, 경고가 있는 항목 {{warnings}}개.",
  "subtitle.batchRunFailed":
    "자막 검색에 실패했습니다. 작업 세부 정보를 확인하고 다시 시도하세요.",
  "subtitle.batchSearch": "자막 검색",
  "subtitle.batchQueued": "자막 검색을 백그라운드 대기열에 넣었습니다.",
  "subtitle.batchFailed": "자막 검색을 대기열에 넣을 수 없습니다.",
  "subtitle.batchSelectionInvalid":
    "같은 시리즈에서 에피소드를 1~1000개 선택하세요.",
  "subtitle.batchLanguagesRequired":
    "검색하기 전에 원하는 자막 언어를 구성하세요.",
  "subtitle.batchAlreadyRunning":
    "에피소드 자막 일괄 작업이 이미 실행 중입니다.",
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
  "subtitle.providersRequiredTitle": "자막 제공자 필요",
  "subtitle.providersRequiredBody":
    "자막을 검색하기 전에 자막 제공자를 하나 이상 추가하고 활성화하세요.",
  "subtitle.providersRequiredAction": "자막 제공자 열기",
  "subtitle.providerUnavailableTitle": "자막 서비스를 사용할 수 없음",
  "subtitle.providerUnavailableBody":
    "이 파일에서는 현재 자막 서비스를 사용할 수 없습니다.",
  "subtitle.subtitlesDisabledTitle": "자막 다운로드가 꺼져 있습니다",
  "subtitle.subtitlesDisabledBody":
    "자막을 검색하기 전에 자막 설정에서 자막 다운로드를 켜세요.",
  "subtitle.blocklist": "차단 목록",
  "subtitle.blocklisted": "자막이 차단 목록에 추가되었습니다.",
  "subtitle.deleteTitle": "이 자막 파일을 삭제할까요?",
  "subtitle.deletePermanentHint":
    "파일이 영구 삭제됩니다. 휴지통으로 이동하지 않습니다.",
  "subtitle.deleted": "자막을 삭제했습니다",
  "subtitle.onDisk": "디스크에 있음",
  "subtitle.adjusted": "조정됨",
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
  "settings.releaseNumberingLabel": "릴리스 번호 체계",
  "settings.releaseNumberingAuto": "자동",
  "settings.releaseNumberingOfficial": "공식 순서",
  "settings.releaseNumberingAlternate": "대체 순서",
  "settings.releaseNumberingDvd": "DVD 순서",
  "settings.releaseNumberingHelper":
    "릴리스 이름의 에피소드 번호를 읽는 방식입니다. 대체 순서나 DVD 순서를 선택하면 시리즈의 에피소드 목록도 해당 순서를 따릅니다.",
  "settings.libraryNumberingLabel": "라이브러리 번호 체계",
  "settings.libraryNumberingOfficial": "공식 시즌",
  "settings.libraryNumberingCommunity": "커뮤니티 시즌",
  "settings.libraryNumberingSameAsOfficial": "이 시리즈는 공식 시즌과 같음",
  "settings.libraryNumberingSwitchTitle":
    "새 라이브러리 번호 체계에 맞게 파일 이름 변경",
  "settings.libraryNumberingSwitched": "라이브러리 번호 체계를 변경했습니다",
  "settings.monitorSpecialsLabel": "특별편 및 OVA 모니터링",
  "settings.monitorSpecialsDescription":
    "애니메이션 추가 시 특별편 및 OVA를 자동으로 모니터링합니다",
  "settings.monitorSpecialsSeriesLabel": "특별편 모니터링",
  "settings.monitorSpecialsSeriesDescription":
    "시리즈를 추가할 때 특별편을 자동으로 모니터링합니다",
  "settings.interSeasonMoviesLabel": "시즌 간 극장판",
  "settings.interSeasonMoviesDescription":
    "시즌 사이의 정식 극장판에 대한 서사 항목을 생성합니다",
  "settings.monitorFillerMoviesLabel": "필러 영화 모니터링",
  "settings.monitorFillerMoviesDescription":
    "다운로드 대기열에 필러로 분류된 영화 포함",
  "settings.afterFileDelete": "파일 삭제 후",
  "settings.afterFileDeleteStopMonitoring": "모니터링 중지",
  "settings.afterFileDeleteKeepMonitoring": "모니터링 유지",
  "settings.importModeLabel": "가져오기 모드",
  "settings.importModeDescription":
    "검증된 라이브러리 가져오기 후 Scryer가 다운로드 쪽 파일을 보존할지 제거할지 선택하세요.",
  "settings.importModeHardlinkCopy": "하드 링크 / 복사",
  "settings.importModeMove": "이동",
  "settings.setPermissionsLinuxLabel": "Unix 권한 설정",
  "settings.setPermissionsLinuxDescription":
    "Unix에서 가져올 때 구성한 파일 모드와 그룹을 적용합니다. 숫자 그룹은 GID로 처리됩니다.",
  "settings.fileChmodLabel": "파일 chmod",
  "settings.folderChmodLabel": "폴더 chmod",
  "settings.chownGroupLabel": "소유 그룹",
  "settings.fileChmodDeriveFromFolder": "폴더 chmod에서 파생",
  "settings.chmodPresetOwnerWriteEveryoneRead": "소유자 쓰기, 나머지 모두 읽기",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "소유자 및 그룹 쓰기, 기타 읽기",
  "settings.chmodPresetOwnerGroupWrite": "소유자 및 그룹 쓰기",
  "settings.chmodPresetOwnerWriteGroupRead": "소유자 쓰기, 그룹 읽기",
  "settings.chmodPresetEveryoneWrite": "모두 쓰기",
  "settings.chmodPresetCustom": "사용자 지정",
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
  "settings.identityStorageTitle": "식별 및 저장소",
  "settings.mediaProfilesTitle": "미디어 프로필",
  "settings.mediaProfilesHelp":
    "카탈로그를 따르려면 카탈로그 기본값 상속으로 두고, 아니면 라이브러리별로 재정의하세요. 적용되는 값은 각 컨트롤 아래에 표시됩니다.",
  "settings.importBehaviorTitle": "가져오기 동작",
  "settings.libraryUnsavedChanges": "저장되지 않은 변경 사항",
  "settings.nfoWriteOnImportLabel": "가져오기 시 NFO 작성",
  "settings.nfoWriteOnImportDescription":
    "가져온 미디어와 함께 Kodi/Jellyfin/Emby 호환 .nfo 메타데이터 파일을 작성합니다. 기존 .nfo 파일은 절대 덮어쓰지 않습니다",
  "settings.plexmatchWriteOnImportLabel": "가져오기 시 .plexmatch 작성",
  "settings.plexmatchWriteOnImportDescription":
    "이름 추측 없이 정확한 시리즈 매칭을 위한 Plex 힌트 파일을 작성합니다",
  "settings.minAvailabilityLabel": "최소 가용성",
  "settings.minAvailability.default": "라이브러리 기본값 사용",
  "settings.minAvailability.announced": "공개됨",
  "settings.minAvailability.in_cinemas": "극장 상영 중",
  "settings.minAvailability.released": "출시됨",
  "status.titleRequired": "타이틀은 필수입니다.",
  "status.facetRequired": "유형은 필수입니다.",
  "status.catalogAddSuccess": "{{name}}을(를) 카탈로그에 추가했습니다.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}}을(를) 카탈로그에 추가했습니다. 자동 검색이 대기열에 추가되었습니다.",
  "status.requestSubmitted": "{{name}}에 대한 요청을 제출했습니다.",
  "status.queueSuccess": "{{name}} 대기열에 추가됨",
  "status.primaryMovieFileUpdated": "기본 영화 파일이 업데이트됨",
  "status.primaryEpisodeFileUpdated": "기본 에피소드 파일이 업데이트됨",
  "status.blocklistEntryCleared": "차단된 릴리스를 제거했습니다",
  "status.episodeFilesDeleteQueued":
    "에피소드 파일 {{count}}개의 삭제를 대기열에 넣었습니다",
  "status.episodeFilesDeleted": "에피소드 파일 {{count}}개를 삭제했습니다",
  "status.mediaFileDeleteQueued": "미디어 파일 삭제를 대기열에 넣었습니다",
  "status.mediaFileDeleted": "미디어 파일을 삭제했습니다",
  "libraryFiles.manage": "파일 관리",
  "libraryFiles.openTitle": "타이틀 열기",
  "libraryFiles.allSeasons": "모든 시즌",
  "libraryFiles.unassignedOnly": "할당 안 된 파일만",
  "libraryFiles.noMatches": "이 필터와 일치하는 파일이 없습니다.",
  "libraryFiles.clearFilters": "필터 지우기",
  "libraryFiles.selectPage": "이 페이지의 모든 파일 선택",
  "libraryFiles.deleteFiles": "파일 삭제",
  "libraryFiles.deleteRecycleHint":
    "삭제하면 파일이 휴지통으로 이동하며 휴지통에서 복원할 수 있습니다. 해당 .nfo 및 자막 파일은 그대로 남습니다.",
  "libraryFiles.excludedCount": "삭제되지 않음: {{count}}",
  "libraryFiles.excluded.linkedFilm":
    "이 파일은 다른 타이틀의 연결된 영화와 공유됩니다.",
  "libraryFiles.excluded.preview": "이 파일의 삭제를 확인할 수 없습니다.",
  "libraryFiles.excluded.folderUnknown": "타이틀의 폴더를 알 수 없습니다.",
  "libraryFiles.excluded.outsideFolder":
    "파일 또는 해당 자막이 타이틀 폴더 밖에 있습니다.",
  "libraryFiles.excluded.outsideRoots":
    "파일 또는 해당 타이틀 폴더가 라이브러리 루트 안에 있지 않습니다.",
  "libraryFiles.excluded.rootUnavailable":
    "이 파일이 있는 라이브러리 루트에 접근할 수 없습니다.",
  "libraryFiles.excluded.recycleBinDisabled":
    "이 파일의 라이브러리 루트에서 휴지통이 꺼져 있습니다.",
  "error.reason.MEDIA_FILES_SEASON_WITHOUT_TITLE":
    "시즌을 선택하기 전에 타이틀을 선택하세요.",
  "error.reason.MEDIA_FILES_TOO_MANY_FILTER_VALUES":
    "필터에 선택된 값이 너무 많습니다.",
  "error.reason.MEDIA_FILES_NONE_CHOSEN": "파일을 하나 이상 선택하세요.",
  "error.reason.MEDIA_FILES_TOO_MANY_CHOSEN":
    "한 번에 삭제하기에는 선택한 파일이 너무 많습니다.",
  "error.reason.MEDIA_FILES_SPAN_FACETS":
    "선택한 파일은 모두 같은 미디어 유형이어야 합니다.",
  "error.reason.MEDIA_FILES_NONE_DELETABLE":
    "선택한 파일 중 삭제할 수 있는 파일이 없습니다.",
  "status.mediaFilesDeleteQueued":
    "파일 {{count}}개의 삭제를 대기열에 넣었습니다",
  "status.mediaFilesDeleted": "파일 {{count}}개를 삭제했습니다",
  "status.queuedLatest": "{{name}}의 최신 릴리스를 대기열에 추가했습니다",
  "status.nothingFound": "결과를 찾을 수 없습니다.",
  "status.searchingTvdb":
    '"{{query}}"에 대한 TVDB 메타데이터를 검색하는 중입니다.',
  "status.foundTvdb": "{{count}}개 TVDB 결과를 찾았습니다.",
  "status.foundNzb": "{{count}}개 NZBGeek 결과를 찾았습니다.",
  "status.renamePreviewGenerated":
    "이름 변경 미리보기 준비됨: {{total}}개 파일 중 {{renamable}}개 변경 가능.",
  "status.renameQueued":
    "백그라운드에서 이름을 바꾸는 중입니다. 진행 상황은 활동에 표시됩니다.",
  "status.releaseMissingCandidateToken":
    "선택한 릴리스에 확인된 후보 토큰이 없습니다.",
  "status.searchResultsExpired": "검색 결과가 만료되었습니다. 다시 검색하세요",
  "status.deleteCatalogConfirm":
    "카탈로그에서 {{name}}을(를) 제거하시겠습니까? 아래 옵션으로 로컬 파일도 삭제할 수 있습니다.",
  "status.bulkMonitorSuccess": "타이틀 {{count}}개를 모니터링합니다.",
  "status.bulkMonitorPartial":
    "타이틀 {{count}}개를 모니터링합니다. {{failed}}개는 실패했습니다.",
  "status.bulkMonitorFailed": "선택한 타이틀을 모니터링하지 못했습니다.",
  "status.bulkUnmonitorSuccess":
    "타이틀 {{count}}개의 모니터링을 해제했습니다.",
  "status.bulkUnmonitorPartial":
    "타이틀 {{count}}개의 모니터링을 해제했습니다. {{failed}}개는 실패했습니다.",
  "status.bulkUnmonitorFailed":
    "선택한 타이틀의 모니터링을 해제하지 못했습니다.",
  "status.bulkTitleUpdateSuccess": "타이틀 {{count}}개를 업데이트했습니다.",
  "status.bulkTitleUpdatePartial":
    "타이틀 {{count}}개를 업데이트했습니다. {{failed}}개는 실패했습니다.",
  "status.bulkTitleUpdateFailed": "선택한 타이틀을 업데이트하지 못했습니다.",
  "status.bulkDeletePreviewFailed":
    "선택한 타이틀 {{failed}}개의 삭제 미리 보기를 준비하지 못했습니다.",
  "status.bulkTitleDeleteFailed": "선택한 타이틀을 삭제하지 못했습니다.",
  "status.bulkRenamePreviewFailed":
    "타이틀 {{failed}}개의 이름 변경을 미리 보지 못했습니다.",
  "status.bulkRenameFailed": "선택한 타이틀의 이름을 바꾸지 못했습니다.",
  "status.bulkRenameQueued":
    "백그라운드에서 타이틀 {{count}}개의 이름을 바꾸는 중입니다. 진행 상황은 활동에 표시됩니다.",
  "status.bulkRenameForbidden":
    "선택한 모든 라이브러리에서 타이틀 이름을 바꿀 권한이 없습니다.",
  "status.titleMatchUpdated": "{{name}}에 대한 일치 항목이 업데이트되었습니다.",
  "status.languageChanged":
    "인터페이스 언어가 {{language}}(으)로 변경되었습니다.",
  "status.languageSaveFailed":
    "언어를 프로필에 저장할 수 없습니다. 다른 브라우저는 현재 언어를 유지합니다.",
  "status.catalogViewSaveFailed":
    "이 레이아웃을 프로필에 저장할 수 없습니다. 이 브라우저에만 적용됩니다.",
  "status.editingIndexer": "인덱서 {{name}} 편집 중",
  "status.editingDownloadClient": "다운로드 클라이언트 {{name}} 편집 중",
  "status.editingSubtitleProvider": "자막 제공자 {{name}} 편집 중",
  "status.deletingUser": "사용자 {{name}}을(를) 삭제하시겠습니까?",
  "status.deletingUserListsWarning":
    "이 사용자가 팔로우하는 목록과 해당 동기화 기록도 함께 삭제됩니다.",
  "status.userDeleted": "사용자 {{name}}을(를) 삭제했습니다.",
  "status.userLoginEnabled": "{{name}}의 로그인을 사용하도록 설정했습니다.",
  "status.userLoginDisabled":
    "{{name}}의 로그인을 사용 안 함으로 설정했습니다.",
  "status.deletingIndexer": "인덱서 {{name}}을(를) 삭제하시겠습니까?",
  "status.deletingSubtitleProvider": "자막 제공자 {{name}}을(를) 삭제할까요?",
  "status.userRequired": "사용자명과 비밀번호가 필요합니다.",
  "status.passwordRequired": "비밀번호가 필요합니다.",
  "status.failedToCreate": "항목 생성에 실패했습니다.",
  "status.failedToDelete": "항목 삭제에 실패했습니다.",
  "status.failedToLoad": "데이터 로드에 실패했습니다.",
  "status.failedToUpdate": "항목 업데이트에 실패했습니다.",
  "status.managePermissionsRequired":
    "권한을 편집하려면 권한 관리 권한이 필요합니다.",
  "status.indexerCreated": "인덱서가 저장되었습니다.",
  "status.indexerUpdated": "인덱서가 업데이트되었습니다.",
  "status.indexerSynced": "{{name}}이(가) 관리하는 인덱서를 동기화했습니다.",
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
  "plugins.failure.pathNotWritable": "플러그인이 설정된 폴더에 쓸 수 없습니다.",
  "plugins.failure.unknown": "플러그인이 문제를 보고했습니다: {{code}}",
  "status.testingIndexerConnection": "연결 테스트 중…",
  "status.indexerConnectionTestPassed": "인덱서 연결 테스트를 통과했습니다.",
  "status.indexerConnectionTestFailed": "인덱서 연결 테스트에 실패했습니다.",
  "status.testingSubtitleProviderConnection":
    "자막 제공자 연결을 테스트하는 중…",
  "status.subtitleProviderConnectionTestPassed":
    "자막 제공자 연결 테스트에 성공했습니다.",
  "status.subtitleProviderConnectionTestFailed":
    "자막 제공자 연결 테스트에 실패했습니다.",
  "status.ruleCreated": "규칙이 저장되었습니다.",
  "status.ruleUpdated": "규칙이 업데이트되었습니다.",
  "status.ruleDeleted": "규칙 {{name}}이(가) 삭제되었습니다.",
  "status.ruleToggled": "규칙 {{name}}이(가) {{state}}되었습니다.",
  "status.editingRule": "규칙 {{name}} 편집 중",
  "status.deletingRule": "규칙 {{name}}을(를) 삭제하시겠습니까?",
  "status.mediaServerCreated": "미디어 서버 연결을 저장했습니다.",
  "status.mediaServerRefreshSubscriptionFailed":
    "미디어 서버 연결을 저장했지만 다음 라이브러리 새로 고침 구독은 만들지 못했습니다: {{events}}. {{reason}}",
  "status.mediaServerUpdated": "미디어 서버 연결을 업데이트했습니다.",
  "status.mediaServerDeleted": "미디어 서버 {{name}}을(를) 삭제했습니다.",
  "status.plexServersDiscovered": "Plex 서버를 불러왔습니다.",
  "status.editingMediaServer": "미디어 서버 {{name}} 편집 중",
  "status.deletingMediaServer": "미디어 서버 {{name}}을(를) 삭제할까요?",
  "status.testingMediaServerConnection": "{{server}} 연결을 테스트하는 중…",
  "status.mediaServerConnectionTestPassed":
    "{{server}} 연결 테스트에 성공했습니다.",
  "status.mediaServerConnectionTestFailed":
    "{{server}} 연결 테스트에 실패했습니다.",
  "status.downloadClientCreated": "다운로드 클라이언트가 저장되었습니다.",
  "status.downloadClientUpdated": "다운로드 클라이언트가 업데이트되었습니다.",
  "status.downloadClientDeletedWithMappings":
    "다운로드 클라이언트 {{name}}을(를) 삭제했습니다. 인덱서 {{count}}개가 자동으로 되돌아갔습니다.",
  "status.indexerDownloadClientMappingSaving":
    "다운로드 클라이언트 라우팅을 저장하는 중…",
  "status.indexerDownloadClientMappingSaved":
    "{{name}}의 다운로드 클라이언트 라우팅을 저장했습니다.",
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
  "status.grabFailed": "받기에 실패했습니다.",
  "status.grabResultUnavailable":
    "받기는 끝났지만 결과를 더 이상 볼 수 없습니다. 다운로드 대기열을 확인하세요.",
  "status.grabOutcomeUnknown":
    "받기를 끝까지 추적할 수 없습니다. 다운로드 대기열을 확인하세요.",
  "status.apiError": "요청 실패",
  "status.permissionDenied": "이 작업을 수행할 권한이 없습니다.",
  "user.created": "사용자 {{name}}이(가) 생성되었습니다.",
  "user.permissionsUpdated": "{{name}}의 권한이 업데이트되었습니다.",
  "user.passwordUpdated": "{{name}}의 비밀번호가 업데이트되었습니다.",
  "user.mfaReset": "{{name}}의 인증 요소를 재설정했습니다.",
  "profile.accountInfo": "계정",
  "profile.appearance": "모양",
  "profile.facetVisibility": "미디어 유형",
  "profile.facetVisibilityDescription":
    "탐색, 추천, 검색, 선택 목록에 표시할 미디어 유형을 선택하세요. 이미 있는 타이틀은 계속 열 수 있습니다.",
  "profile.facetVisibilityLastVisible":
    "미디어 유형을 하나 이상 표시해야 합니다.",
  "profile.facetVisibilityDisabledByAdmin":
    "관리자가 모든 사용자에게 이 미디어 유형을 껐습니다.",
  "profile.facetVisibilitySaved": "미디어 유형 기본 설정을 저장했습니다.",
  "profile.discoveryShowAdult": "추천과 검색에 성인 타이틀 표시",
  "profile.discoveryShowAdultDescription":
    "이 설정을 켤 때까지 성인 타이틀은 추천과 타이틀 검색에 표시되지 않습니다. 이미 있는 타이틀에는 영향을 주지 않습니다.",
  "profile.discoveryShowAdultNotAllowed":
    "관리자가 이 인스턴스에서 성인 콘텐츠를 허용하지 않았습니다.",
  "profile.discoveryShowAdultSaved": "성인 타이틀 기본 설정을 저장했습니다.",
  "profile.appearanceDescription":
    "계정에 표시되는 Scryer의 모양을 원하는 대로 설정하세요.",
  "profile.highlightColor": "강조 색상",
  "profile.highlightColorHelp":
    "선택 항목, 활성 탐색, 배지, 주요 작업에 사용됩니다.",
  "profile.highlightColorCustom": "사용자 지정 색상",
  "profile.highlightColorModel": "색상 모델",
  "profile.highlightColorApply": "색상 적용",
  "profile.highlightColorCancel": "취소",
  "profile.highlightColorSaved": "강조 색상을 업데이트했습니다.",
  "profile.highlightColorSaveFailed": "강조 색상을 업데이트하지 못했습니다.",
  "color.indigo": "인디고",
  "color.violet": "바이올렛",
  "color.sky": "스카이",
  "color.teal": "틸",
  "color.emerald": "에메랄드",
  "color.green": "그린",
  "color.cyan": "시안",
  "color.rose": "로즈",
  "color.red": "레드",
  "color.fuchsia": "푸크시아",
  "profile.changePassword": "비밀번호 변경",
  "profile.currentPassword": "현재 비밀번호",
  "profile.newPassword": "새 비밀번호",
  "profile.confirmPassword": "비밀번호 확인",
  "profile.passwordMismatch": "비밀번호가 일치하지 않습니다",
  "profile.passwordUpdated": "비밀번호가 성공적으로 변경되었습니다.",
  "profile.passkeys": "패스키",
  "profile.passkeysDescription":
    "기기에서 더 빠르게 로그인할 수 있도록 패스키를 추가하거나 제거하세요.",
  "profile.passkeyAdd": "패스키 추가",
  "profile.passkeyAdding": "패스키를 추가하는 중…",
  "profile.passkeyLabel": "패스키",
  "profile.passkeyCreatedAt": "생성일",
  "profile.passkeyLastUsedAt": "마지막 사용",
  "profile.passkeyNeverUsed": "사용한 적 없음",
  "profile.passkeyAdded": "패스키를 추가했습니다.",
  "profile.passkeyDeleted": "패스키를 삭제했습니다.",
  "profile.passkeyDeleteConfirmTitle": "패스키를 삭제할까요?",
  "profile.passkeyDeleteConfirmDescription":
    "이 패스키로는 더 이상 계정에 로그인할 수 없습니다.",
  "profile.passkeyDeleteFailed": "패스키를 삭제하지 못했습니다.",
  "profile.passkeyOperationFailed": "패스키 요청에 실패했습니다.",
  "profile.totp": "인증 앱",
  "profile.totpDescription":
    "추가 인증에 1Password 또는 다른 인증 앱의 일회용 코드를 사용합니다.",
  "profile.totpStartEnrollment": "인증 앱 설정",
  "profile.totpOpenSetupLink": "설정 링크 열기",
  "profile.totpSecret": "설정 키",
  "profile.totpCode": "일회용 코드",
  "profile.totpVerifyAndEnable": "확인 및 사용",
  "profile.totpEnabled": "인증 앱을 사용하도록 설정했습니다.",
  "profile.totpDisabled": "인증 앱 연결을 해제했습니다.",
  "profile.totpEnabledAt": "사용 시작",
  "profile.totpLastUsedAt": "마지막 사용",
  "profile.totpRecoveryRemaining": "남은 복구 코드",
  "profile.totpRecoveryCodes": "복구 코드",
  "profile.totpActionDescription":
    "이 인증 앱을 관리하려면 인증 앱 코드를 입력하세요.",
  "profile.totpDisable": "인증 앱 연결 해제",
  "profile.totpRegenerateRecoveryCodes": "새 복구 코드",
  "profile.totpRecoveryCodesRegenerated": "복구 코드를 다시 생성했습니다.",
  "profile.totpOperationFailed": "인증 앱 요청에 실패했습니다.",
  "profile.linkedAccountsEmpty": "아직 연결된 외부 계정이 없습니다.",
  "profile.linkedAccountsLoadFailed": "연결된 계정을 불러오지 못했습니다.",
  "profile.linkAccountLoadFailed": "연결 옵션을 불러오지 못했습니다.",
  "profile.linkedAccountConnection": "연결",
  "profile.linkedAccountUnknownConnection": "알 수 없는 연결",
  "profile.linkedAccountStatus": "상태",
  "profile.linkJellyfinAccount": "Jellyfin / Silo 연결",
  "profile.linkPlexAccount": "Plex 연결",
  "profile.linkAccountConnection": "연결",
  "profile.linkAccountUsername": "사용자 이름",
  "profile.linkAccountChooseAccount": "계정 선택",
  "profile.linkAccountAlreadyLinked": "{{username}}(이미 연결됨)",
  "profile.linkAccountPassword": "비밀번호",
  "profile.linkAccountPasswordlessHint":
    "이 Jellyfin 계정에 비밀번호가 없으면 비워 두세요. 비밀번호 없는 계정은 연결할 수 있지만 Scryer 로그인에는 사용할 수 없습니다.",
  "profile.linkAccountSubmit": "계정 연결",
  "profile.linkAccountCancel": "취소",
  "profile.linkAccountNoConnections": "사용할 수 있는 연결이 없습니다.",
  "profile.linkAccountLinked": "외부 계정을 연결했습니다.",
  "profile.linkAccountFailed": "외부 계정을 연결하지 못했습니다.",
  "profile.signInWithPlexToLink": "Plex로 로그인",
  "profile.unlinkAccount": "연결 해제",
  "profile.linkedAccountUnlinked": "연결된 계정을 제거했습니다.",
  "profile.linkedAccountUnlinkFailed": "계정 연결을 해제하지 못했습니다.",
  "auth.signIn": "로그인",
  "auth.signingIn": "로그인하는 중…",
  "auth.username": "사용자 이름",
  "auth.password": "비밀번호",
  "auth.totpCode": "일회용 코드",
  "auth.signInFailedGeneric":
    "로그인에 실패했습니다. 로그인 정보를 확인하고 다시 시도하세요.",
  "auth.signInRateLimited":
    "로그인 시도가 너무 많습니다. 잠시 기다린 후 다시 시도하세요.",
  "auth.signInWithScryerPassword": "Scryer 비밀번호로 로그인",
  "auth.signInWithJellyfin": "Jellyfin / Silo로 로그인",
  "auth.jellyfinFailed": "Jellyfin 로그인에 실패했습니다.",
  "auth.signInWithPlex": "Plex로 로그인",
  "auth.plexFailed": "Plex 로그인에 실패했습니다.",
  "auth.plexPinFlowPending": "Plex 창에서 로그인을 완료하세요.",
  "auth.passkeySigningIn": "패스키로 로그인하는 중…",
  "auth.passkeyUnsupported": "이 브라우저는 패스키를 지원하지 않습니다.",
  "auth.passkeyCancelled": "패스키 요청이 취소되었습니다.",
  "auth.totpCodeRequired":
    "로그인을 완료하려면 Scryer 일회용 코드를 입력하세요.",
  "auth.mfaSetupTitle": "Scryer MFA 설정",
  "auth.mfaSetupDescription":
    "로그인에 성공했습니다. 이후 로그인을 확인할 수 있도록 지금 Scryer 일회용 코드를 설정하세요.",
  "auth.mfaSetupStartFailed": "MFA 설정을 시작할 수 없습니다.",
  "auth.mfaSetupCompleteFailed": "MFA 설정을 완료할 수 없습니다.",
  "auth.mfaSetupCancel": "로그인으로 돌아가기",
  "auth.mfaRecoveryCodesDescription":
    "이 복구 코드를 안전한 곳에 보관하세요. 인증 앱에 접근할 수 없을 때 각 코드를 한 번씩 사용할 수 있습니다.",
  "auth.continue": "계속",
  "auth.logoutButton": "로그아웃",
  "nav.wanted": "찾는 항목",
  "wanted.title": "찾는 항목",
  "wanted.refreshing": "새로고침 중…",
  "wanted.filterTitle": "타이틀 필터",
  "wanted.filterTitlePlaceholder": "타이틀 필터링…",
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
  "wanted.searchJobProgress":
    "검색 단계 {{total}}개 중 {{processed}}개 완료. {{title}}",
  "wanted.searchNoEligibleWork":
    "다운로드하거나 업그레이드할 모니터링 항목이 없습니다.",
  "wanted.searchNoAcceptableReleases":
    "검색이 완료되었지만 허용 가능한 릴리스가 없습니다.",
  "wanted.searchSnapshotMissing":
    "검색 응답이 불완전합니다. 다시 시도하기 전에 활동을 확인하세요.",
  "wanted.searchInvalidSeason":
    "이 시즌을 식별할 수 없습니다. 타이틀을 새로 고친 후 다시 시도하세요.",
  "wanted.searchJobComplete":
    "검색 완료: {{processed}}개 검색, {{grabbed}}개 받음, {{failed}}개 실패.",
  "wanted.searchJobCancelled":
    "{{processed}}개 처리 후 검색이 취소되었습니다. {{grabbed}}개 받음.",
  "wanted.colPhase": "단계",
  "wanted.colScore": "점수",
  "wanted.searchNow": "지금 검색",
  "wanted.pause": "일시 중지",
  "wanted.resume": "재개",
  "wanted.actionRecoverMismatch": "불일치 복구",
  "wanted.status.wanted": "대기 중",
  "wanted.status.grabbed": "받음",
  "wanted.status.completed": "완료됨",
  "wanted.status.paused": "일시 중지됨",
  "wanted.type.movie": "영화",
  "wanted.type.episode": "에피소드",
  "wanted.type.seriesMovie": "시리즈 영화",
  "wanted.decision.eligible": "적격",
  "wanted.decision.titleMismatch": "제목 불일치",
  "wanted.decision.titleYearMismatch": "연도가 다름",
  "wanted.decision.episodicReleaseForMovie": "영화가 아닌 에피소드",
  "wanted.decision.episodeMismatch": "에피소드 불일치",
  "wanted.decision.categoryMismatch": "카테고리 불일치",
  "wanted.decision.ambiguousIdentity": "식별 정보가 모호함",
  "wanted.decision.qualityBlocked": "품질로 차단됨",
  "wanted.decision.episodeAvailabilityBlocked": "방영일 대기 중",
  "wanted.decision.minimumSeeders": "시더가 너무 적음",
  "wanted.decision.packBelowMissingThreshold": "팩이 누락 임곗값 미만",
  "wanted.decision.packForSingleEpisode": "에피소드 하나에 팩",
  "wanted.decision.upgradeRejected": "업그레이드 거부됨",
  "wanted.decision.pendingDelay": "보류 중인 지연",
  "wanted.decision.alreadyActive": "이미 활성 상태",
  "wanted.decision.parseAmbiguous": "릴리스 이름이 모호함",
  "wanted.decision.parseUnparseable": "릴리스 이름을 인식할 수 없음",
  "wanted.decision.numberingPackUnresolved": "팩의 에피소드가 불분명함",
  "wanted.decision.episodeNotMonitored": "모니터링되지 않는 에피소드",
  "wanted.decision.acquisitionPaused": "수집 일시 중지됨",
  "wanted.decision.acquisitionStateUnavailable": "수집 상태를 확인할 수 없음",
  "wanted.decision.negativeScore": "음수 점수",
  "wanted.decision.cutoffReached": "컷오프 충족",
  "wanted.decision.properForOldFile":
    "기존 파일이 PROPER로 교체하기에 너무 오래됨",
  "wanted.decision.queuedBetterOrEqual":
    "동등하거나 더 나은 릴리스 다운로드 중",
  "wanted.decision.protocolDisabled": "지연 프로필에서 프로토콜 비활성화됨",
  "wanted.decision.downloadSourceGone": "인덱서에 더 이상 없음",
  "wanted.decision.repackGroupMismatch": "다른 그룹의 REPACK",
  "wanted.decision.movieAvailabilityBlocked": "영화 공개 대기 중",
  "wanted.decision.subtitlesOnly": "자막만 있고 비디오 없음",
  "wanted.decision.animeNumberingAmbiguous": "에피소드 번호가 모호함",
  "wanted.decision.queuedItemBlocksUpgrade": "현재 다운로드 대기 중",
  "wanted.decision.acceptInitial": "초기 수락",
  "wanted.decision.acceptUpgrade": "업그레이드 수락",
  "wanted.decision.rejectInsufficientDelta": "차이 부족",
  "wanted.decision.rejectCooldown": "대기 시간",
  "wanted.decision.rejectNotAllowed": "허용되지 않음",
  "wanted.loadingDecisions": "릴리스 결정 로딩 중…",
  "wanted.noDecisions": "아직 기록된 릴리스 결정이 없습니다.",
  "wanted.noItems": "찾는 항목이 없습니다.",
  "wanted.context.movie": "영화 찾는 항목",
  "wanted.context.episode": "에피소드 수배 아이템",
  "wanted.context.seasonEpisode": "시즌 {{seasonNumber}} 에피소드 수배 아이템",
  "wanted.context.seriesMovie": "시리즈 영화 찾는 항목",
  "wanted.prev": "이전",
  "wanted.next": "다음",
  "wanted.timeNow": "지금",
  "wanted.timeHoursMinutes": "{{hours}}시간 {{minutes}}분",
  "wanted.timeMinutes": "{{minutes}}분",
  "wanted.decRelease": "릴리스",
  "wanted.decDecision": "결정",
  "wanted.decScore": "점수",
  "wanted.decDelta": "델타",
  "wanted.decSize": "크기",
  "wanted.decDate": "날짜",
  "wanted.scoreBreakdown": "점수 세부 내역",
  "wanted.tabWanted": "찾는 항목",
  "wanted.tabCutoff": "컷오프 미충족",
  "wanted.tabWaiting": "공개 대기",
  "waiting.title": "공개 대기",
  "waiting.noItems": "공개를 기다리는 모니터링 중인 영화가 없습니다.",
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
  "settings.notificationChannelCreateNew": "새 채널 만들기",
  "settings.notificationChannelUpdate": "채널 업데이트",
  "settings.notificationSubscriptionCreate": "구독 추가",
  "settings.notificationSubscriptionCreateNew": "새 구독 만들기",
  "settings.notificationSubscriptionUpdate": "구독 업데이트",
  "settings.notificationChannelConfirmDiscardTitle":
    "현재 채널 편집 내용을 버릴까요?",
  "settings.notificationChannelConfirmDiscardDescription":
    "현재 알림 채널 편집 내용이 사라집니다.",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "현재 구독 편집 내용을 버릴까요?",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "현재 알림 구독 편집 내용이 사라집니다.",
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
    "가져오기 완료는 일반적인 가져오기 후 Jellyfin / Silo 스캔 트리거입니다. 여기에는 라이브러리를 새로 고칠 수 있는 Jellyfin / Silo 이벤트만 표시됩니다.",
  "settings.notificationEvent.grab": "릴리스 받음",
  "settings.notificationEvent.download": "다운로드 실패함",
  "settings.notificationEvent.upgrade": "업그레이드 가져옴",
  "settings.notificationEvent.importComplete": "가져오기 완료",
  "settings.notificationEvent.importRejected": "가져오기 거부됨",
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
  "pending.reason.pendingDelay": "지연 프로필로 보류됨",
  "pending.reason.minimumAge": "Usenet 최소 경과 시간 미달",
  "pending.reason.releaseAgeUnknown": "릴리스 경과 시간을 알 수 없음",
  "pending.reason.downloadClientUnavailable":
    "사용 가능한 다운로드 클라이언트 없음",
  "pending.reason.ambiguousIdentity": "일치가 불분명하여 확인 필요",
  "pending.role.primary": "기본",
  "pending.role.fallback": "대체",
  "pending.status.needsReview": "검토 필요",
  "pending.phase.needsReview": "검토",
  "pending.forceGrab": "지금 다운로드",
  "pending.dismiss": "닫기",
  "pending.grabbed": "릴리스가 다운로드되었습니다.",
  "pending.grabRejected":
    "받기 거부됨 — 릴리스가 차단되었거나 사용할 수 없습니다.",
  "pending.dismissed": "릴리스가 해제되었습니다.",
  "setup.welcomeTitle": "Scryer에 오신 것을 환영합니다",
  "setup.welcomeDescription": "시작하기 위한 기본 설정을 구성하겠습니다.",
  "setup.freshSetup": "처음부터 설정",
  "setup.freshSetupDescription":
    "미디어 경로를 설정하고, qBittorrent 같은 제공자를 설치하고, 클라이언트와 인덱서를 단계별로 추가합니다.",
  "setup.importSetup": "Sonarr / Radarr에서 가져오기",
  "setup.importSetupDescription": "기존 설정을 Scryer로 가져옵니다.",
  "setup.restoreSetup": "백업에서 복원",
  "setup.restoreSetupDescription":
    "Scryer 백업 번들을 업로드하여 이 새 인스턴스를 복원합니다.",
  "setup.stepAppearance": "모양",
  "setup.appearanceTitle": "모양 선택",
  "setup.appearanceDescription":
    "계정의 스타일과 색상을 선택하세요. 프로필에서 언제든지 변경할 수 있습니다.",
  "setup.stepVisibility": "표시할 항목",
  "setup.visibilityTitle": "표시할 항목 선택",
  "setup.visibilityNote": "여기에서 끈 항목은 나중에 설정에서 켤 수 있습니다.",
  "setup.visibilitySubtitles": "선택한 언어의 자막을 찾아 다운로드합니다.",
  "setup.visibilityOverlays":
    "미디어 서버의 포스터에 해상도, 오디오 등의 배지를 추가합니다.",
  "setup.visibilityTranscoding":
    "기기에서 재생할 수 있는 형식과 크기로 파일을 변환합니다.",
  "setup.visibilityPostProcessing":
    "다운로드를 가져온 뒤 직접 만든 스크립트를 실행합니다.",
  "setup.visibilityLists":
    "공개 목록과 차트를 팔로우하고 그 타이틀을 자동으로 추가합니다.",
  "setup.visibilityProxies":
    "인덱서와 다운로드 트래픽을 설정한 프록시를 통해 보냅니다.",
  "setup.stepPrivacy": "개인정보",
  "setup.privacyTitle": "개인정보 보호",
  "setup.privacyDescription":
    "미디어 파일은 서버에 그대로 남아 있습니다. 이 선택으로 Scryer가 다른 서비스에 보내는 내용이 정해집니다. 세 옵션 모두 나중에 설정에서 바꿀 수 있습니다.",
  "setup.privacyPolicyLink": "Scryer 개인정보 처리방침 읽기",
  "setup.privacyDiscoveryIs":
    "라이브러리에 있는 타이틀의 메타데이터 ID(TMDB, TVDB, AniDB 등)만 Scryer 메타데이터 게이트웨이로 보내, 발견이 보유한 작품과 비슷한 타이틀을 추천할 수 있게 합니다.",
  "setup.privacyDiscoveryIsNot":
    "시청 데이터는 게이트웨이로 절대 전송되지 않습니다. 나와 사용자들이 시청한 내용은 내 서버에만 남습니다. 라이브러리 데이터는 익명으로 처리되며 보관되지 않습니다. 게이트웨이는 추천을 만드는 동안에만 데이터를 보관한 뒤 삭제합니다. 개인을 식별할 수 있는 정보는 절대 포함되지 않습니다.",
  "setup.privacySrrdbIs":
    "SABnzbd 또는 NZBGet 다운로드의 파일 이름이 난독화되어 있으면, Scryer는 각 동영상 파일의 체크섬과 크기를 srrdb.com으로 보내 원래 이름을 찾습니다.",
  "setup.privacySrrdbIsNot":
    "파일 이름, 경로 또는 라이브러리에 관한 다른 정보는 보내지 않으며, 파일 이름을 바꾸지도 않습니다.",
  "setup.privacyDiscdbIs":
    "자동 가져오기가 Blu-ray 디스크 폴더인 경우, Scryer는 디스크 동영상 파일의 크기로 만든 지문을 TheDiscDB에 보내 디스크의 어느 타이틀이 본편인지 찾습니다.",
  "setup.privacyDiscdbIsNot":
    "파일 이름, 경로 등 라이브러리나 디스크에 관한 다른 어떤 정보도 보내지 않습니다.",
  "setup.stepMediaPaths": "미디어 경로",
  "setup.stepPlugins": "플러그인",
  "setup.stepDownloadClient": "다운로드 클라이언트",
  "setup.stepIndexer": "인덱서",
  "setup.stepSummary": "요약",
  "setup.stepConnect": "연결",
  "setup.stepRestore": "복원",
  "setup.restoreTitle": "백업 번들에서 복원",
  "setup.restoreDropTargetTitle": "백업 번들을 여기로 끌어다 놓으세요",
  "setup.restoreDropTargetFormats": "암호화된 .enc 백업만 지원됩니다.",
  "setup.restoreSelectFile": "파일 선택",
  "setup.restoreClearFile": "선택 해제",
  "setup.restoreNoFile": "계속하려면 백업 번들을 선택하세요.",
  "setup.restorePasswordRequired": "계속하기 전에 번들 비밀번호를 입력하세요.",
  "setup.restoreInspect": "번들 검사",
  "setup.restoreApply": "지금 복원",
  "setup.restoreChooseAnother": "다른 번들 선택",
  "setup.restoreSummaryTitle": "번들 내용",
  "setup.restoreConfirmDescription":
    "새로 설정한 데이터베이스를 교체하고, 복원된 인스턴스 비밀 값을 기록한 후, 복원된 인스턴스로 Scryer를 다시 시작합니다.",
  "setup.restoreRefusal.deadlineExceeded":
    "복원이 1시간 제한을 넘어 안전하게 중지되었습니다. 다시 시도하세요.",
  "setup.restoreRefusal.maintenanceActive":
    "복원 또는 복구가 이미 진행 중입니다. 끝날 때까지 기다리세요.",
  "setup.restoreRefusal.interrupted":
    "복원이 끝나기 전에 중단되었습니다. 다시 시도하세요.",
  "setup.restoreRefusal.attemptNotFound":
    "이 복원 시도가 더 이상 없습니다. 복원을 다시 시작하세요.",
  "setup.restoreRefusal.recoveryRequired":
    "복원이 안전한지 확인할 수 없습니다. 다시 시도하기 전에 서버 로그를 확인하세요.",
  "setup.restoreRefusal.operationInvalid":
    "복원 요청은 단독으로 보내야 합니다. 페이지를 다시 불러온 후 다시 시도하세요.",
  "setup.restoreRefusal.restartFailed":
    "복원은 준비되었지만 Scryer가 복원된 상태로 다시 시작하지 못했습니다. 복원 재시도는 백업을 다시 준비하지 않고 재시작만 다시 실행합니다. 또는 Scryer를 다시 시작하여 완료하세요.",
  "setup.restoreCreatedAt": "생성일",
  "setup.restoreSourceVersion": "소스 버전",
  "setup.restoreSourceEngine": "소스 엔진",
  "setup.restoreMigrationKey": "소스 마이그레이션 키",
  "setup.restoreTotalRows": "전체 행 수",
  "setup.personaTitle": "품질 선호 설정",
  "setup.personaDescription":
    "콘텐츠 유형마다 시작점을 고르세요. 이것은 기본 설정일 뿐이며, 각 품질 프로필은 나중에 설정 → 품질 프로필에서 자세히 조정할 수 있습니다.",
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
  "setup.recommendedHeading": "권장",
  "setup.recommendedHint":
    "대부분의 설정에 필요한 플러그인입니다. Scryer 사용 방식에 맞는 것을 설치하세요.",
  "setup.recommendedArchiveTitle": "압축 해제",
  "setup.recommendedArchiveReason":
    "토렌트를 사용하거나 자막을 다운로드한다면 설치하세요. 둘 다 RAR이나 ZIP 압축 파일로 오는 경우가 많습니다.",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "자막",
  "setup.recommendedSubtitlesReason":
    "Scryer로 자막을 관리한다면 설치하세요. Enhanced Sync는 자막을 영상에 맞추고, OpenSubtitles는 영화와 TV를, Jimaku와 AnimeTosho는 애니메이션을 다룹니다.",
  "setup.recommendedAdvancedIndexersTitle": "고급 인덱서",
  "setup.recommendedAdvancedIndexersReason":
    "Prowlarr의 Cardigann 엔진 기반의 복잡한 인덱서를 사용한다면 설치하세요.",
  "setup.recommendedMediaServerTitle": "미디어 서버",
  "setup.recommendedMediaServerReason":
    "Scryer가 무언가를 가져오면 미디어 서버를 새로 고칩니다. 사용하는 서버를 고르세요.",
  "setup.rulePacksHeading": "규칙 팩",
  "setup.rulePacksHint":
    "Scryer가 가장 좋은 릴리스를 고르도록 돕는 커뮤니티 스코어링 규칙입니다. 나중에 설정 → 규칙에서 조정할 수 있습니다.",
  "setup.rulePackTrashTitle": "TRaSH Guides",
  "setup.rulePackTrashReason":
    "릴리스 그룹, 오디오, HDR, 크기, 원치 않는 릴리스에 대한 TRaSH Guides 권장 사항에 따라 릴리스를 평가합니다.",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "애니메이션을 수집한다면 켜세요. SeaDex가 최고로 꼽은 릴리스를 선호합니다.",
  "setup.rulePackUnavailable":
    "지금은 사용할 수 없습니다. 레지스트리를 새로 고쳐 다시 시도하세요.",
  "setup.otherPluginsHeading": "추가 플러그인",
  "setup.mediaPathsTitle": "미디어는 어디에 저장되어 있나요?",
  "setup.mediaPathsDescription":
    "Scryer가 미디어를 정리할 루트 폴더를 설정하세요.",
  "setup.moviesPath": "영화 경로",
  "setup.seriesPath": "시리즈 경로",
  "setup.animePath": "애니메이션 경로",
  "setup.optional": "(선택 사항)",
  "setup.browse": "찾아보기",
  "setup.addMediaFolder": "폴더 추가",
  "setup.removeMediaFolder": "폴더 제거",
  "setup.mediaPathsNoneChosen":
    "선택한 폴더가 없으므로 이 라이브러리는 그대로 유지됩니다.",
  "setup.mediaPathNotReachable": "아직 접근할 수 없음",
  "setup.mediaPathsNotReachableWarning":
    "일부 미디어 경로에 아직 접근할 수 없습니다. 저장되었으며 나중에 설정에서 변경할 수 있습니다.",
  "setup.mediaPathsStoredRootsLoaded":
    "라이브러리에 저장된 폴더를 불러와 목록을 대체했습니다. 폴더를 검토한 후 다음을 다시 누르세요.",
  "setup.mediaPathsVerificationUnavailable":
    "이 경로를 확인할 수 없습니다. 계속 진행하고 나중에 설정에서 변경할 수 있습니다.",
  "setup.downloadClientTitle": "다운로드 클라이언트 추가",
  "setup.downloadClientDescription":
    "Scryer가 선호하는 클라이언트로 다운로드를 전송합니다. 이전 단계에서 설치한 플러그인이 여기에 표시됩니다.",
  "setup.weaverHook":
    "Weaver를 처음 들어 보셨나요? Usenet과 토렌트를 위한 최고의 다운로더로, Scryer와 함께 쓰도록 만들어졌습니다.",
  "setup.weaverHookLink": "살펴보기",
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
  "setup.summarySkipped": "건너뜀",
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
  "setup.monitorWarmupTitle": "모니터링 상태 가져오기 준비 중",
  "setup.monitorWarmupDescription":
    "마지막 가져오기 단계가 빨라지도록 Scryer가 백그라운드에서 모니터링 상태를 가져오고 있습니다.",
  "setup.monitorWarmupQueued": "진행 정보를 기다리는 중…",
  "setup.monitorWarmupLoadingIndexers": "인덱서 찾는 중",
  "setup.monitorWarmupLoadingMovies": "영화 불러오는 중",
  "setup.monitorWarmupLoadingSeries": "시리즈 불러오는 중",
  "setup.monitorWarmupLoadingEpisodes": "에피소드 불러오는 중",
  "setup.monitorWarmupBuildingSnapshot": "스냅샷 만드는 중",
  "setup.monitorWarmupReady": "준비 완료",
  "setup.monitorWarmupFailed":
    "백그라운드 준비 중 오류가 발생했습니다. 가져오기를 시작하면 Scryer가 다시 시도합니다.",
  "setup.monitorWarmupCanceled":
    "백그라운드 준비가 취소되었습니다. 필요하면 Scryer가 다시 시작합니다.",
  "setup.importFinalizeFailed":
    "Scryer가 이 가져오기의 모니터링 상태 준비를 끝내지 못했습니다.",
  "setup.apiKeyMasked":
    "Sonarr/Radarr가 이 API 키를 숨기고 있습니다. 이 클라이언트를 가져오려면 직접 입력하세요:",
  "setup.stepLibraries": "라이브러리",
  "setup.stepQuality": "품질",
  "setup.stepSources": "소스",
  "setup.continue": "계속",
  "setup.finishImport": "가져오기 완료",
  "setup.connectMultiTitle": "Sonarr, Radarr, Prowlarr 연결",
  "setup.connectMultiDescription":
    "Scryer가 가져올 모든 인스턴스의 URL과 API 키를 추가하세요. 종류별로 여러 개를 연결할 수 있으며, 하나 이상 필요합니다.",
  "setup.librariesTitle": "라이브러리 및 매핑",
  "setup.librariesDescription":
    "콘텐츠를 분류할 방식마다 라이브러리를 만들고, 모든 소스 루트를 라이브러리에 매핑하세요.",
  "setup.qualityPersonaTitle": "품질 및 페르소나",
  "setup.qualityPersonaDescription":
    "매핑한 각 라이브러리의 품질 프로필과 튜닝 페르소나를 고르세요.",
  "setup.sourcesTitle": "클라이언트 및 인덱서",
  "setup.sourcesDescription":
    "가져올 다운로드 클라이언트와 인덱서를 선택하세요.",
  "setup.importReadyTitle": "가져오기 준비 완료",
  "setup.importReadyDescription":
    "Scryer가 가져오기 전에 모든 내용을 검토하세요.",
  "setup.addInstance": "{{product}} 추가",
  "setup.instanceName": "인스턴스 이름",
  "setup.unnamedInstance": "이름 없는 인스턴스",
  "setup.removeInstance": "인스턴스 제거",
  "setup.prowlarrDiscoveryFailed": "Prowlarr 인덱서를 찾지 못했습니다.",
  "setup.importInstanceUrl": "URL",
  "setup.testing": "테스트하는 중…",
  "setup.couldntConnect": "연결할 수 없음",
  "setup.enterUrlAndKey": "확인하려면 URL과 API 키를 입력하세요",
  "setup.apiKeyHelpHint": "설정 → 일반",
  "setup.secretDraftOtherUserWarning":
    "다른 사용자가 저장한 가져오기 초안이 있습니다. 여기에 키를 입력하면 그 사용자가 저장한 자격 증명이 대체됩니다.",
  "setup.sourceRoots": "소스 루트",
  "setup.addSourceRoot": "소스 루트 추가",
  "setup.chooseFolder": "폴더 선택…",
  "setup.unmappedCountOne": "매핑 안 됨 1개",
  "setup.unmappedCountMany": "매핑 안 됨 {{count}}개",
  "setup.allRootsMapped":
    "모든 소스 루트가 매핑되었습니다 — 할당을 해제하려면 여기로 다시 끌어 오세요",
  "setup.dragRootIntoLibrary": "각 루트를 라이브러리로 끌어 놓으세요",
  "setup.dropRootsHere": "루트를 여기에 놓으세요",
  "setup.removeSourceRoot": "소스 루트 제거",
  "setup.manualRootPathAria": "수동 소스 루트 경로",
  "setup.renameLibraryAria": "{{name}} 이름 변경",
  "setup.previewLoading": "인스턴스에서 소스 루트를 불러오는 중…",
  "setup.previewError": "소스 루트를 불러올 수 없습니다.",
  "setup.retry": "다시 시도",
  "setup.noCompatibleLibrary": "아직 호환되는 라이브러리가 없습니다.",
  "setup.createFacetLibrary": "{{facet}} 라이브러리 만들기",
  "setup.addLibrary": "라이브러리 추가",
  "setup.newLibraryFor": "새 라이브러리 유형…",
  "setup.cancel": "취소",
  "setup.renameLibrary": "이름 변경",
  "setup.renameInstance": "이름 변경",
  "setup.deleteLibrary": "라이브러리 삭제",
  "setup.remap": "다시 매핑",
  "setup.assignToLibrary": "라이브러리에 할당",
  "setup.moveToAnotherLibrary": "다른 라이브러리로 이동",
  "setup.assignSheetTitle": "라이브러리에 할당",
  "setup.moveToUnassigned": "할당 안 됨으로 이동",
  "setup.noPathSet": "(경로 없음)",
  "setup.remapTitle": "경로 다시 매핑",
  "setup.remapExplain":
    "Scryer는 모니터링 상태를 올바르게 다시 적용할 수 있도록 {{instance}}이(가) 보고한 경로를 출처 정보로 보관합니다. Scryer 호스트에서 해당 파일이 다른 경로에 있다면 아래에 설정하세요.",
  "setup.remapAsReported": "소스가 보고한 경로",
  "setup.remapScryerHostPath": "Scryer 호스트의 경로",
  "setup.remapResetToSource": "소스 경로로 재설정",
  "setup.remapSave": "다시 매핑 저장",
  "setup.mappedPathValidationChecking":
    "Scryer가 매핑된 모든 소스 경로에 접근할 수 있는지 확인하는 중…",
  "setup.invalidMappedPathTitle":
    "Scryer가 이 매핑된 소스 경로에 접근할 수 없습니다",
  "setup.invalidMappedPathsTitle":
    "Scryer가 매핑된 소스 경로 {{count}}개에 접근할 수 없습니다",
  "setup.invalidMappedPathsHelp":
    "이 루트들은 할당되었지만 경로가 Scryer에서 보이지 않습니다. 계속하기 전에 각각을 Scryer 호스트의 해당 폴더로 다시 매핑하세요.",
  "setup.remapInvalidRootAria": "{{path}}의 {{name}} 다시 매핑",
  "setup.library": "라이브러리",
  "setup.qualityProfile": "품질 프로필",
  "setup.persona": "페르소나",
  "setup.qualityNoLibraries":
    "품질을 설정하려면 소스 루트를 하나 이상 라이브러리에 매핑하세요.",
  "setup.persona.balanced.name": "균형",
  "setup.persona.balanced.desc": "적당한 용량에 탄탄한 품질",
  "setup.persona.audiophile.name": "오디오 애호가",
  "setup.persona.audiophile.desc": "최고 충실도, 더 큰 파일",
  "setup.persona.efficient.name": "효율",
  "setup.persona.efficient.desc": "작은 인코딩, 디스크 절약",
  "setup.persona.compatible.name": "호환",
  "setup.persona.compatible.desc": "다이렉트 플레이에 적합, 폭넓은 지원",
  "setup.downloadClients": "다운로드 클라이언트",
  "setup.indexers": "인덱서",
  "setup.merged": "병합됨",
  "setup.from": "출처",
  "setup.passwordRequired": "비밀번호가 필요합니다.",
  "setup.indexerApiKeyHelpLink": "인덱서 API 키 찾기",
  "setup.provenanceSource": "소스",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "클라이언트와 인덱서를 불러오는 중…",
  "setup.duplicatesMerged": "인스턴스 간 중복 항목 병합됨",
  "setup.summaryLibraries": "라이브러리",
  "setup.summaryLibrariesDetail": "영화, 시리즈, 애니메이션 전체",
  "setup.summaryInstancesConnected": "연결된 인스턴스",
  "setup.summaryInstancesConnectedDetail":
    "Sonarr {{sonarr}}개 · Radarr {{radarr}}개",
  "setup.summaryRootsMapped": "매핑된 소스 루트",
  "setup.summaryRootsMappedDetail": "Scryer 라이브러리로 연결됨",
  "setup.summaryPathsRemapped": "다시 매핑된 경로",
  "setup.summaryPathsRemappedDetail": "모니터링 상태를 위해 출처 정보 보관",
  "setup.summaryClientsMerged": "인스턴스 간 병합됨",
  "setup.summaryIndexersEnabled": "지원 및 활성화됨",
  "settings.runSetupWizard": "설정 마법사 실행",
  "history.title": "기록",
  "history.empty": "기록 이벤트가 없습니다",
  "history.loadError": "기록을 불러올 수 없습니다.",
  "history.retry": "다시 시도",
  "history.event": "이벤트",
  "history.initial": "최초",
  "history.upgrade": "업그레이드",
  "history.prospectiveEpisodes": "예정 에피소드",
  "history.titleColumn": "제목",
  "history.date": "날짜",
  "history.actor": "수행자",
  "history.allEvents": "모든 이벤트",
  "history.eventTypes": "이벤트 유형",
  "history.eventTypesSelected": "이벤트 유형 {{count}}개",
  "history.grabbed": "받음",
  "history.downloadFailed": "다운로드 실패",
  "history.blocklisted": "차단됨",
  "history.scanned": "스캔됨",
  "history.imported": "가져오기 완료",
  "history.importFailed": "가져오기 실패",
  "history.importSkipped": "가져오기 건너뜀",
  "history.importRejectedByRule": "규칙으로 거부됨",
  "history.downloadCompleted": "다운로드 완료",
  "history.fileUpgraded": "업그레이드됨",
  "history.fileRecycled": "휴지통으로 이동됨",
  "history.fileDeleted": "삭제됨",
  "history.fileRestored": "복원됨",
  "history.markedBad": "불량으로 표시됨",
  "history.fileRenamed": "이름 변경됨",
  "history.titleMoved": "이동됨",
  "history.rematched": "재매칭",
  "history.seedingStarted": "시딩 중",
  "history.seedingCompleted": "시딩 완료",
  "history.seedingOutcome.removed": "다운로드 클라이언트에서 제거됨",
  "history.seedingOutcome.paused": "다운로드 클라이언트에서 일시 정지됨",
  "history.seedingOutcome.kept": "다운로드 클라이언트에 유지됨",
  "history.seedingOutcome.vanished": "다운로드 클라이언트에 이미 없음",
  "history.seedingOutcome.handedOff":
    "다운로드 클라이언트에 남겨 두고 더 이상 추적하지 않음",
  "history.seedingReason.notTorrent": "토렌트가 아님",
  "history.seedingReason.notInClient":
    "다운로드 클라이언트에 토렌트가 더 이상 없음",
  "history.seedingReason.blackhole": "제거하면 파일이 삭제됨",
  "history.seedingReason.privateWithoutGoal": "시딩 목표가 없는 비공개 토렌트",
  "history.seedingReason.goalUnmet": "시딩 목표를 아직 달성하지 못함",
  "history.seedingReason.clientLimitMet":
    "다운로드 클라이언트가 시딩 한도에 도달했다고 보고함",
  "history.seedingReason.clientLimitUnmet":
    "다운로드 클라이언트가 시딩 한도에 도달하지 않았다고 보고함",
  "history.seedingReason.noVerdict":
    "시딩 목표가 없고 다운로드 클라이언트가 완료 여부를 알려 주지 않음",
  "history.seedingReason.handedOff": "가져오기 후 인계됨",
  "history.seedingReason.unfinishedPrivate": "완료되지 않은 비공개 토렌트",
  "history.seedingReason.unfinishedNoGoal": "시딩할 것이 없는 미완료 토렌트",
  "history.seedingReason.stateUnavailable": "시딩 상태를 읽을 수 없음",
  "history.seedingReason.protocolUnavailable":
    "다운로드 클라이언트의 프로토콜을 읽을 수 없음",
  "history.seedingReason.goalsUnavailable": "저장된 시딩 목표를 읽을 수 없음",
  "history.seedingReason.removalOff": "완료된 다운로드 제거가 꺼져 있음",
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
  "history.placement": "배치",
  "history.placementHardLink": "하드 링크됨",
  "history.placementCopy": "복사됨",
  "history.placementServerCopy": "서버에서 복사됨",
  "history.placementSymlink": "심볼릭 링크됨",
  "history.placementRenamed": "제자리로 이동됨",
  "history.placementAlreadyPresent": "이미 라이브러리에 있음",
  "history.linkFallbackFailed": "하드 링크에 실패하여 복사함",
  "history.linkFallbackNotPossible": "이곳에서는 하드 링크가 불가능하여 복사함",
  "history.linkFallbackUnverifiable": "하드 링크를 확인할 수 없어 복사함",
  "history.linkFallbackError": "오류 {{code}}",
  "indexerErrors.title": "인덱서 오류 기록",
  "indexerErrors.scopedTitle": "{{indexer}} — 오류 기록",
  "indexerErrors.history": "오류 기록",
  "indexerErrors.refresh": "새로 고침",
  "indexerErrors.retry": "다시 시도",
  "indexerErrors.loading": "인덱서 오류를 불러오는 중…",
  "indexerErrors.loadingResponse": "캡처된 응답을 불러오는 중…",
  "indexerErrors.loadMore": "더 불러오기",
  "indexerErrors.noMore": "캡처된 응답이 더 없습니다",
  "indexerErrors.loadError": "인덱서 오류 기록을 불러올 수 없습니다.",
  "indexerErrors.detailLoadError": "캡처된 응답을 불러올 수 없습니다.",
  "indexerErrors.detailMissing": "이 캡처된 응답은 더 이상 사용할 수 없습니다.",
  "indexerErrors.empty": "최근 30일 동안 기록된 인덱서 오류가 없습니다.",
  "indexerErrors.retentionNotice":
    "인덱서 오류는 30일 동안 보관됩니다. HTTP 응답에는 캡처된 헤더와 본문이 포함되며, 전송 실패는 진단 정보만 보관합니다.",
  "indexerErrors.occurred": "발생 시각",
  "indexerErrors.indexer": "인덱서",
  "indexerErrors.operation": "작업",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "분류",
  "indexerErrors.message": "메시지",
  "indexerErrors.contentType": "콘텐츠 유형",
  "indexerErrors.providerCode": "제공자 코드 {{code}}",
  "indexerErrors.expand": "캡처된 응답 펼치기",
  "indexerErrors.collapse": "캡처된 응답 접기",
  "indexerErrors.response": "캡처된 HTTP 응답",
  "indexerErrors.noHttpResponse":
    "HTTP 응답을 받지 못했습니다. 이 전송 실패에는 진단 정보만 있습니다.",
  "indexerErrors.headers": "응답 헤더",
  "indexerErrors.noHeaders": "캡처된 응답 헤더가 없습니다.",
  "indexerErrors.body": "응답 본문",
  "indexerErrors.formatted": "서식 적용",
  "indexerErrors.raw": "원본",
  "indexerErrors.redacted": "[저장 전 가림 처리됨]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "미리 보기는 {{size}} 중 처음 1MiB로 제한됩니다. 캡처된 모든 바이트를 검사하려면 전체 본문을 다운로드하세요.",
  "indexerErrors.emptyBody": "응답 본문이 비어 있습니다.",
  "indexerErrors.binaryBody":
    "이 {{size}} 응답은 올바른 UTF-8이 아닙니다. 캡처된 바이트를 검사하려면 다운로드하세요.",
  "indexerErrors.downloadFullBody": "전체 본문 다운로드",
  "settings.autoBackupsTitle": "자동 백업",
  "settings.autoBackupsDisabledMissingKeyToastTitle":
    "자동 백업이 비활성화되었습니다",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "이제 자동 백업에는 저장된 백업 키가 필요합니다. 백업을 열어 키를 설정하고 다시 사용하도록 설정하세요.",
  "settings.autoBackupsDisabledMissingKeyToastAction": "백업 열기",
  "settings.autoBackupsTime": "매일 백업 시각",
  "settings.autoBackupsHour": "시",
  "settings.autoBackupsMinute": "분",
  "settings.autoBackupsNextRun": "다음 자동 백업",
  "settings.autoBackupsNextRunNeedsKey":
    "비활성화됨(먼저 비밀번호를 저장하세요)",
  "settings.autoBackupsKeyLabel": "자동 백업 키",
  "settings.autoBackupsKeyHelpLabel": "자동 백업 키 정보",
  "settings.autoBackupsSetKey": "자동 백업 키 설정",
  "settings.autoBackupsKeyAlreadySetHint": "(백업 키가 이미 설정됨)",
  "settings.autoBackupsKeyCleared": "백업 키를 지웠습니다.",
  "settings.autoBackupsClearKeyTitle": "백업 키를 지울까요?",
  "settings.autoBackupsClearKeyConfirm":
    "저장된 자동 백업 키가 제거됩니다. 이 키로 만든 기존 백업을 복원하려면 여전히 이 키가 필요합니다.",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "저장된 자동 백업 키가 제거되며, 새 키를 저장할 때까지 자동 백업이 꺼집니다. 이 키로 만든 기존 백업을 복원하려면 여전히 이 키가 필요합니다.",
  "settings.autoBackupsKeyClearedBackupsOff":
    "백업 키를 지웠습니다. 새 키를 저장할 때까지 자동 백업이 꺼집니다.",
  "settings.autoBackupsKeyHelp":
    "기존에 저장된 키를 유지하려면 비워 두세요. 교체하려면 공백이 아닌 문자 {{count}}자 이상의 새 값을 입력하세요.",
  "settings.autoBackupsKeyRequired":
    "자동 백업에는 공백이 아닌 문자 {{count}}자 이상의 저장된 백업 키가 필요합니다.",
  "settings.autoBackupsKeyTooShort":
    "자동 백업 키는 공백이 아닌 문자 {{count}}자 이상이어야 합니다.",
  "settings.autoBackupsShowKey": "자동 백업 키 표시",
  "settings.autoBackupsHideKey": "자동 백업 키 숨기기",
  "settings.autoBackupsSaved": "자동 백업 설정을 저장했습니다.",
  "settings.backupLocationTitle": "백업 위치",
  "settings.backupLocationCustomPath": "백업 폴더",
  "settings.backupLocationBrowse": "찾아보기",
  "settings.backupLocationEffectivePath": "백업 저장 위치",
  "settings.backupLocationReset": "기본값 사용",
  "settings.backupLocationResetTitle": "기본 백업 폴더를 사용할까요?",
  "settings.backupLocationResetConfirm":
    "새 백업은 {{path}}에 저장됩니다. 기존 백업은 그대로 남으며, 다시 전환할 때까지 숨겨집니다.",
  "settings.backupLocationPickerTitle": "백업 폴더 선택",
  "settings.backupLocationSaved": "백업 위치를 저장했습니다.",
  "settings.backupsSavedTitle": "저장된 백업",
  "settings.backupsEmpty": "아직 만든 백업이 없습니다.",
  "settings.backupsCreate": "백업 만들기",
  "settings.backupsCreateTitle": "백업 번들 만들기",
  "settings.backupsCreateDescription":
    "이 백업을 비밀번호로 보호하세요. 복원할 때 같은 비밀번호가 필요합니다.",
  "settings.backupsConfirmPassword": "비밀번호 확인",
  "settings.backupsPasswordMismatch": "비밀번호가 일치하지 않습니다",
  "settings.backupsQueued": "백그라운드에서 백업 생성을 시작했습니다.",
  "settings.backupsDeletedCount": "백업 {{count}}개를 삭제했습니다.",
  "settings.backupsDeleteFailedCount":
    "백업 {{count}}개를 삭제하지 못했습니다.",
  "settings.backupsCreating": "만드는 중",
  "settings.backupsReady": "준비됨",
  "settings.backupsInvalid": "올바르지 않음",
  "settings.backupsFailed": "실패",
  "settings.backupsEncrypted": "암호화됨",
  "settings.backupsPlaintext": "평문",
  "settings.backupsManual": "수동",
  "settings.backupsAutomatic": "자동",
  "settings.backupsDownload": "다운로드",
  "settings.backupsDelete": "삭제",
  "settings.backupsDeleteConfirm":
    "이 백업 번들을 서버에서 삭제할까요? 다운로드한 사본에는 영향이 없습니다.",
  "settings.backupsDeleteSelected": "선택 항목 삭제",
  "settings.backupsDeleteSelectedConfirm":
    "선택한 백업 번들 {{count}}개를 서버에서 삭제할까요? 다운로드한 사본에는 영향이 없습니다.",
  "settings.backupsSelect": "{{name}} 선택",
  "settings.backupsSelectAll": "모든 백업 선택",
  "settings.unsavedBackupChangesTitle": "저장되지 않은 백업 설정",
  "settings.unsavedBackupChangesConfirm":
    "저장되지 않은 백업 설정 변경 사항이 있습니다. 저장하지 않고 나갈까요?",
  "settings.recycleBin": "휴지통",
  "settings.recycleBinEnabled": "휴지통 활성화",
  "settings.recycleBinEnabledHelp":
    "삭제되거나 교체된 미디어 파일은 영구 제거 전에 휴지통으로 이동됩니다.",
  "settings.recycleBinEnabledReadonly":
    "휴지통 상태는 구성을 관리할 수 있는 사용자가 제어합니다.",
  "settings.recycleBinPath": "휴지통 폴더",
  "settings.recycleBinPathPlaceholder": "각 라이브러리 루트의 .scryer-recycle",
  "settings.recycleBinPathHelp":
    "비워 두면 각 라이브러리 루트 안의 .scryer-recycle 폴더를 사용합니다. 사용자 지정 폴더는 모든 라이브러리 루트 밖의 절대 경로여야 합니다.",
  "settings.recycleBinPathFilesystemWarning":
    "폴더를 미디어와 같은 파일 시스템에 두세요. 다른 파일 시스템이면 휴지통으로 보낼 때 각 파일을 복사한 후 원본을 삭제하므로 느리고, 다운로드 클라이언트와 공유하는 하드 링크가 끊어집니다.",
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
  "settings.recycleBinReasonUpgrade": "업그레이드",
  "settings.recycleBinReasonReplaced": "교체됨",
  "settings.recycleBinReasonDeleted": "삭제됨",
  "settings.recycleBinReasonInvalid": "잘못됨",
  "settings.recycleBinReasonLanguage": "언어",
  "settings.recycleBinReasonRuleBlocked": "규칙으로 차단됨",
  "settings.recycleBinSize": "크기",
  "settings.recycleBinRecycled": "휴지통 이동 시간",
  "settings.recycleBinScheduledDeletion": "예약된 삭제",
  "settings.recycleBinFilterPlaceholder": "파일 또는 타이틀 이름으로 필터링",
  "settings.recycleBinFilterAria":
    "파일 또는 타이틀 이름으로 휴지통 파일 필터링",
  "settings.recycleBinSelectedCount": "{{count}}개 선택됨",
  "settings.recycleBinRestoreSelected": "선택 항목 복원",
  "settings.recycleBinDeleteSelected": "선택 항목 삭제",
  "settings.recycleBinClearSelection": "선택 해제",
  "settings.recycleBinNoFilterMatches":
    "이 필터와 일치하는 휴지통 파일이 없습니다.",
  "settings.recycleBinSelectAllFiltered": "필터링된 모든 휴지통 파일 선택",
  "settings.recycleBinSelectTitle": "{{title}} 선택",
  "settings.recycleBinSelectFile": "{{name}} 선택",
  "settings.recycleBinUnassociatedFiles": "연결되지 않은 파일",
  "settings.recycleBinHistory": "관련 타이틀 기록",
  "settings.recycleBinHistoryFor": "{{name}}의 관련 기록 표시",
  "settings.recycleBinHistoryEmpty":
    "이 인스턴스에는 연결된 기록이 없습니다. 타이틀이나 이벤트가 없거나, 항목이 파일 및 획득 연결 보관 이전에 생성되었을 수 있습니다.",
  "settings.recycleBinHistoryTruncated":
    "이 요약은 타이틀의 최근 획득 및 파일 이벤트 5,000개 중 관련 이벤트를 최대 50개까지 보여 줍니다. 그보다 오래된 관련 기록은 포함되지 않을 수 있습니다.",
  "settings.recycleBinFileCountOne": "파일 {{count}}개",
  "settings.recycleBinFileCountOther": "파일 {{count}}개",
  "settings.recycleBinBatchLimit":
    "휴지통 파일은 한 번에 최대 {{count}}개까지 선택하세요.",
  "settings.recycleBinRestoreQueuedOne":
    "휴지통 파일 {{count}}개의 복원을 대기열에 넣었습니다.",
  "settings.recycleBinRestoreQueuedOther":
    "휴지통 파일 {{count}}개의 복원을 대기열에 넣었습니다.",
  "settings.recycleBinDeleteQueuedOne":
    "휴지통 파일 {{count}}개의 삭제를 대기열에 넣었습니다.",
  "settings.recycleBinDeleteQueuedOther":
    "휴지통 파일 {{count}}개의 삭제를 대기열에 넣었습니다.",
  "settings.recycleBinRestoreSelectedTitle": "휴지통 파일 복원",
  "settings.recycleBinRestoreOccupiedOne":
    "대상 위치 {{count}}개에 이미 파일이 있습니다. 두 파일을 모두 유지할지, 복원하기 전에 현재 파일을 휴지통으로 옮길지 선택하세요.",
  "settings.recycleBinRestoreOccupiedOther":
    "대상 위치 {{count}}개에 이미 파일이 있습니다. 두 파일을 모두 유지할지, 복원하기 전에 현재 파일을 휴지통으로 옮길지 선택하세요.",
  "settings.recycleBinRestoreDescriptionOne":
    "선택한 파일 {{count}}개를 원래 경로로 복원합니다.",
  "settings.recycleBinRestoreDescriptionOther":
    "선택한 파일 {{count}}개를 원래 경로로 복원합니다.",
  "settings.recycleBinRestoreBadFileOne":
    "항목 1개는 해당 타이틀에서 불량으로 표시된 파일입니다.",
  "settings.recycleBinRestoreBadFileOther":
    "항목 {{count}}개는 해당 타이틀에서 불량으로 표시된 파일입니다.",
  "settings.recycleBinRestoreClearBadFiles":
    "그래도 복원하고 불량 표시를 해제합니다. 해당 타이틀을 관리할 권한이 필요합니다.",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "선택한 휴지통 파일 {{count}}개를 영구 삭제합니다. 이 작업은 되돌릴 수 없습니다.",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "선택한 휴지통 파일 {{count}}개를 영구 삭제합니다. 이 작업은 되돌릴 수 없습니다.",
  "settings.recycleBinKeepBothAndRestore": "둘 다 유지하고 복원",
  "settings.recycleBinReplaceExistingAndRestore": "기존 파일 교체 후 복원",
  "settings.recycleBinKeepBoth": "둘 다 유지",
  "settings.recycleBinKeepBothDescription":
    "충돌하는 파일은 -restored 접미사를 붙여 복원합니다.",
  "settings.recycleBinReplaceExisting": "기존 파일 교체",
  "settings.recycleBinReplaceExistingDescription":
    "현재 파일을 각각 휴지통으로 옮긴 다음 선택한 파일을 제자리에 복원합니다.",
  "status.recycleBinSettingsSaved": "휴지통 설정이 저장되었습니다.",
  "settings.recycleBinPathExistingItems":
    "폴더를 변경하면 이미 휴지통에 있는 항목이 새 폴더로 이동됩니다. 이동할 수 없는 항목은 이전 폴더에 남으며 저장 후 여기에 표시됩니다.",
  "settings.recycleBinRetentionDays": "휴지통 파일 보관 기간(일)",
  "settings.recycleBinRetentionDaysHelp":
    "휴지통의 파일은 이 일수가 지나면 영구 삭제됩니다.",
  "settings.recycleBinRetentionDaysInvalid":
    "{{min}}~{{max}} 사이의 정수 일수를 입력하세요.",
  "settings.recycleBinFreeSpaceEnabled":
    "여유 공간이 부족하면 가장 오래된 파일 지우기",
  "settings.recycleBinFreeSpaceHelp":
    "휴지통 디스크의 여유 공간이 이 값보다 적은 동안 휴지통의 파일이 가장 오래된 것부터, 다시 충분해질 때까지 영구 삭제됩니다. 업그레이드로 교체된 파일은 라이브러리에 교체본이 남아 있을 때만 삭제됩니다.",
  "settings.recycleBinFreeSpaceThreshold": "확보할 여유 공간",
  "settings.recycleBinFreeSpaceUnit": "단위",
  "settings.recycleBinFreeSpaceUnitPercent": "디스크의 %",
  "settings.recycleBinFreeSpaceUnitGigabytes": "GB",
  "settings.recycleBinFreeSpaceThresholdInvalid":
    "1에서 {{max}} 사이의 정수를 입력하세요.",
  "settings.recycleBinEffectivePaths": "삭제된 파일의 현재 이동 위치:",
  "settings.recycleBinNoEffectivePaths":
    "아직 구성된 라이브러리 루트가 없습니다.",
  "settings.recycleBinValidationError":
    "이 문제를 해결할 때까지 자동 정리가 일시 중지됩니다: {{error}}",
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
  "settings.lifecycleRules": "수명 주기 규칙",
  "nav.rules": "규칙",
  "settings.rulesScoring": "점수 규칙",
  "settings.lifecycleNavRules": "규칙",
  "settings.lifecycleNavTry": "규칙 시험",
  "settings.lifecycleNavHistory": "기록",
  "settings.lifecycleRuleAction": "작업",
  "settings.lifecycleActionSequence": "작업 시퀀스",
  "settings.lifecycleSequenceObserveOnly": "시험 실행만",
  "settings.lifecycleSequenceHistoryWaiting": "이전 단계 대기 중",
  "settings.lifecycleSequenceHistorySearchRequested": "검색 요청됨",
  "settings.lifecycleSequenceHistorySearchAccepted": "수락됨",
  "settings.lifecycleSequenceHistoryJob": "작업 {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "모니터링 해제",
  "settings.lifecycleSequenceStepDeleteFiles": "파일 삭제",
  "settings.lifecycleSequenceStepChangeQualityProfile": "품질 프로필 변경",
  "settings.lifecycleSequenceStepSearch": "검색",
  "settings.lifecycleSequenceStepAddTags": "태그 추가",
  "settings.lifecycleSequenceStepRemoveTags": "태그 제거",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles": "타이틀 및 파일 삭제",
  "settings.lifecycleRuleView": "보기",
  "settings.lifecycleRuleViewTitle": "기본 제공 규칙 보기",
  "settings.lifecycleRuleSystemOwnedNote":
    "이 규칙은 Scryer에 포함되어 있어 편집할 수 없습니다. 상태는 규칙 목록에서 변경하세요.",
  "settings.lifecycleSwitchEnabled": "수명 주기",
  "settings.lifecycleSwitchEnabledHelp":
    "이 인스턴스에서 규칙을 평가하고 후보를 표시합니다.",
  "settings.lifecycleSwitchActionsPaused": "모든 작업 일시 중지",
  "settings.lifecycleSwitchActionsPausedHelp":
    "일시 중지된 동안 활성화된 규칙은 후보를 계속 기록하지만, 모니터링 해제, 변경, 삭제는 하지 않습니다.",
  "settings.lifecycleSwitchesLocked":
    "수명 주기 스위치를 읽으려면 시스템 설정 권한이 필요합니다. 수명 주기 규칙이 켜져 있는지, 작업이 일시 중지되었는지 관리자에게 문의하세요.",
  "settings.lifecycleSwitchesUpdated": "수명 주기 설정을 업데이트했습니다.",
  "settings.lifecycleUnpauseConfirmTitle": "수명 주기 작업을 재개할까요?",
  "settings.lifecycleUnpauseConfirmBody":
    "활성화된 규칙은 각 유예 기간이 지나면 후보에 작업을 수행하며, 파일을 삭제하는 규칙도 포함됩니다.",
  "settings.lifecycleUnpauseConfirmAction": "작업 재개",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "이 인스턴스에서는 수명 주기 규칙이 켜져 있지 않아 후보가 표시되지 않습니다.",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "모든 규칙이 비활성화되어 있어 아무것도 평가하지 않습니다. 먼저 규칙을 시험 실행으로 설정하세요.",
  "settings.lifecycleArmDestructiveIntro":
    "{{name}}은(는) 파일을 삭제합니다. 활성화하면 작업이 일시 중지되지 않은 한 각 유예 기간이 지나는 대로 아래 후보에 작업을 수행합니다.",
  "settings.lifecycleArmDestructiveTitle":
    "파일을 삭제하는 규칙을 활성화할까요?",
  "settings.lifecycleRuleGraceDays": "유예 일수",
  "settings.lifecycleRuleGraceDaysHelp":
    "규칙이 처음 일치한 뒤 작업이 실행되기까지의 일수입니다(아직 실행되는 작업은 없습니다).",
  "settings.lifecycleRuleScheduleHelp":
    "각 규칙은 자체 일정에 따라 실행됩니다. 실행 시 규칙을 평가한 다음, 유예 기간이 끝난 후보에 작업을 적용합니다. 일정을 바꿔도 규칙의 상태는 유지됩니다. 매일, 매주, cron 시각은 서버의 현지 시간을 사용합니다.",
  "settings.lifecycleRuleScheduleManualHelp":
    "이 규칙은 자동으로 실행되지 않습니다. 실행 및 기록에서 시작하세요.",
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
  "settings.lifecycleRuleState": "상태",
  "settings.lifecycleRuleStateHelp":
    "비활성화된 규칙은 평가되지 않습니다. 시험 실행은 후보를 기록만 하고 작업하지 않습니다. 활성화된 규칙은 각 유예 기간이 지나면 후보에 작업을 수행합니다.",
  "settings.lifecycleRuleStateUpdated": "{{name}}을(를) 업데이트했습니다.",
  "settings.lifecycleRuleStateDisabled": "비활성화됨",
  "settings.lifecycleRuleStateDisabledHelp": "평가하지 않습니다.",
  "settings.lifecycleRuleStateDryRun": "시험 실행",
  "settings.lifecycleRuleStateDryRunHelp":
    "후보를 기록하고 작업은 하지 않습니다.",
  "settings.lifecycleRuleStateEnabled": "활성화됨",
  "settings.lifecycleRuleStateEnabledHelp":
    "유예 기간이 지나면 후보에 작업을 수행합니다.",
  "settings.lifecycleRuleEditedSinceEnabled":
    "활성화한 후 편집되었습니다. 후보를 검토하고 다시 활성화하세요.",
  "settings.lifecycleRuleSystemOwned": "기본 제공",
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
  "settings.lifecycleArmDestructiveConfirm": "활성화",
  "settings.lifecycleCandidatesTitle": "곧 정리될 항목",
  "settings.lifecycleCandidatesSubtitle":
    "규칙과 일치한 타이틀이며, 기한이 가까운 순으로 표시됩니다. 여기 있는 항목에는 아직 작업이 수행되지 않았습니다.",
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
  "settings.lifecycleRunScope": "범위",
  "settings.lifecycleRunScopeAll": "모든 규칙",
  "settings.lifecycleRunEvaluationNow": "지금 평가",
  "settings.lifecycleRunEvaluationRunning": "평가 중…",
  "settings.lifecycleRunActionsNow": "지금 작업 실행",
  "settings.lifecycleRunActionsRunning": "작업 실행 중…",
  "settings.lifecycleRunActionsNeedsRule":
    "지금 작업을 수행하려면 위에서 규칙 하나를 선택하세요.",
  "settings.lifecycleRunActionsHeldHelp":
    "지금 실행하면 예약 실행과 마찬가지로 먼저 규칙을 평가하므로 보류된 타이틀도 다시 확인합니다. 평가로 추가된 타이틀이 이미 기한이 지났다면(예: 유예 기간이 없는 규칙) 삭제를 포함해 같은 실행에서 작업이 수행됩니다.",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "작업을 수행할 규칙을 선택하세요. 규칙은 자기 자신에 대해서만 작동하므로 지금 실행하려면 규칙 하나가 필요합니다.",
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
  "settings.refLifecycleTitle": "수명 주기 입력 참조",
  "settings.refLifecycleIntro":
    "모든 수명 주기 규칙은 대상마다 input 객체 하나를 받습니다. input.subject는 평가 대상을, input.library는 대상이 있는 위치를, input.facts는 사실 스냅샷을 담고, 평가 정보는 input 자체에 있습니다. 사실은 일반 값이며, 보고할 내용이 없으면 키 자체가 없습니다. 따라서 상태 검사 대신 input.facts.monitored처럼 작성하세요. 규칙이 Scryer가 해당 대상에 대해 관찰하지 못한 사실을 읽으면 Scryer가 대상을 보류하므로, 그런 확인 코드를 직접 작성할 필요가 없습니다.",
  "settings.refLifecycleOutputTitle": "규칙 출력",
  "settings.refLifecycleOutputIntro":
    "규칙은 actions와 선택 항목인 unknown, reasons를 정의하여 수행할 작업을 지정합니다. 대상에 대해 하나 이상의 작업이 참이면 대상이 일치합니다. 정확히 이 형태가 아닌 판정은 강제 변환하지 않고 거부합니다.",
  "settings.refLifecycleOutputUnknown":
    "unknown — 불리언. 규칙 자체가 판단할 정보가 부족할 때 설정합니다. unknown은 항상 일치보다 우선합니다. Scryer가 관찰하지 못한 사실은 이미 처리되므로 직접 판단할 때만 사용하세요.",
  "settings.refLifecycleOutputReasons":
    "reasons — 판정을 설명하는 짧은 기계용 코드의 목록 또는 집합으로, 최대 32개이며 각각 120자 이하입니다. 후보에 저장되고 미리 보기에 표시됩니다.",
  "settings.refLifecycleOutputNoPackage":
    "package나 import 줄을 쓰지 마세요. Scryer가 규칙을 저장할 때 둘 다 추가하고, 편집기에 표시할 때 다시 제거합니다.",
  "settings.refLifecycleSectionInput": "— 평가 정보",
  "settings.refLifecycleInputSchemaVersion":
    "이 규칙이 기준으로 작성된 수명 주기 입력 문서의 버전",
  "settings.refLifecycleInputEvaluationTime":
    "실행마다 한 번 기록되는 RFC3339 시각으로, 모든 대상이 같은 시계를 기준으로 비교합니다. 날짜 계산에 사용하세요. time.now_ns()도 있지만, 재시도할 때 같은 대상의 판정이 달라질 수 있습니다.",
  "settings.refLifecycleSectionSubject":
    "— 평가 중인 타이틀, 시즌 또는 에피소드",
  "settings.lifecycleFileSummary": "파일 {{count}}개 · {{size}}",
  "settings.lifecycleTestTitle": "테스트할 타이틀 선택",
  "settings.lifecyclePreviewExcluded": "작업에서 제외됨",
  "settings.lifecyclePreviewEstimatedDue": "지금 일치하면: {{time}}",
  "settings.lifecyclePreviewDue": "유예 기한: {{time}}",
  "settings.lifecyclePreviewSubject": "테스트 대상",
  "settings.lifecyclePreviewSample": "라이브러리 샘플",
  "settings.lifecycleRuleTemplate": "템플릿",
  "settings.lifecycleRuleTemplatePlaceholder": "템플릿에서 시작",
  "settings.lifecycleFileDeleted": "삭제됨",
  "settings.lifecycleFilePending": "대기 중",
  "settings.lifecycleFileColPath": "파일",
  "settings.lifecycleFileResults": "파일 결과",
  "settings.lifecycleFileProgress":
    "{{completed}}개 삭제됨 · {{remaining}}개 남음",
  "settings.refLifecycleSubjectId":
    "선택한 범위의 Scryer 타이틀, 컬렉션 또는 에피소드 ID",
  "settings.refLifecycleCollectionId":
    "시즌 및 에피소드 대상이 속한 시즌 컬렉션 ID(알려진 경우)",
  "settings.refLifecycleSubjectKind": "평가 단위: title, season 또는 episode",
  "settings.refLifecycleSubjectTitleId": "대상이 속한 타이틀의 Scryer 식별자",
  "settings.refLifecycleSubjectSeasonNumber":
    "시즌 및 에피소드 대상의 시즌 번호(알려진 경우)",
  "settings.refLifecycleSubjectEpisodeId":
    "에피소드 식별자. 에피소드 대상에만 있습니다",
  "settings.refLifecycleSubjectFacet":
    "타이틀의 미디어 유형(movie, series, anime)",
  "settings.refLifecycleSubjectName":
    "타이틀, 시즌 또는 에피소드의 표시 레이블",
  "settings.refLifecycleSubjectYear": "타이틀의 공개 연도(알려진 경우)",
  "settings.refLifecycleSectionLibrary": "— 대상이 있는 라이브러리",
  "settings.refLifecycleLibraryId": "대상을 보유한 라이브러리의 식별자",
  "settings.refLifecycleLibraryName": "해당 라이브러리의 표시 이름",
  "settings.refLifecycleSectionQualityProfile": "— 이 평가의 대상 품질 프로필",
  "settings.refLifecycleQualityProfileId": "품질 프로필 ID(알려진 경우)",
  "settings.refLifecycleQualityProfileName": "품질 프로필 이름(알려진 경우)",
  "settings.refLifecycleQualityProfileMain":
    "타이틀의 기본 품질 프로필인지 여부",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title"은 모든 파일을 기준으로 타이틀 전체 작업을 결정하고, "quality_profile"은 이 프로필의 파일만 대상으로 파일, 검색, 품질 프로필, 자막 작업을 결정합니다',
  "settings.refLifecycleSectionSeason": "시즌(시즌 헤드 전용)",
  "settings.refLifecycleSeasonId": "판단 중인 시즌의 ID입니다.",
  "settings.refLifecycleSeasonFacts":
    "delete_season_files 같은 시즌 헤드가 읽는 시즌 자체의 사실입니다.",
  "settings.refLifecycleSeasonObservations": "시즌 사실의 관찰 정보입니다.",
  "settings.refLifecycleSectionEpisode": "에피소드(에피소드 헤드 전용)",
  "settings.refLifecycleEpisodeId": "판단 중인 에피소드의 ID입니다.",
  "settings.refLifecycleEpisodeNumber":
    "시즌 안의 에피소드 번호(알려진 경우)입니다.",
  "settings.refLifecycleEpisodeFacts":
    "delete_episode_files 같은 에피소드 헤드가 읽는 에피소드 자체의 사실입니다.",
  "settings.refLifecycleEpisodeObservations":
    "에피소드 사실의 관찰 정보입니다.",
  "settings.refLifecycleFactsStorageRoots":
    "대상의 파일이 있는 구성된 루트마다 하나씩, 해당 루트의 여유 공간과 함께 제공됩니다. 그중 하나라도 읽을 수 없으면 알 수 없음입니다.",
  "settings.refLifecycleSectionStorageRoots": "저장소 루트",
  "settings.refLifecycleStorageRootId": "설정된 루트의 ID입니다.",
  "settings.refLifecycleStorageRootPath": "구성된 루트의 경로입니다.",
  "settings.refLifecycleStorageRootAvailableBytes":
    "루트 볼륨의 여유 바이트입니다.",
  "settings.refLifecycleStorageRootTotalBytes":
    "루트 볼륨의 전체 바이트입니다.",
  "settings.refLifecycleStorageRootAvailablePercent":
    "루트 볼륨의 여유 공간을 전체 대비 백분율로 나타낸 값입니다.",
  "settings.refLifecycleFactsStorageRootsValue":
    "대상의 파일이 있는 루트(알려진 경우)입니다.",
  "settings.refLifecycleSectionFacts":
    "— 사실 스냅샷. 각 사실은 일반 값이며, 사실이 없거나 관찰할 수 없으면 키가 없습니다",
  "settings.refLifecycleFactsMonitored": "대상의 모니터링 여부",
  "settings.refLifecycleFactsTags":
    "소유 타이틀에서 상속한 사용자 정의 태그(소문자)로, 관리자가 설정에서 관리하는 태그 목록에서 가져옵니다. 예약된 scryer: 설정 항목은 제외됩니다",
  "settings.refLifecycleFactsQualityProfileId":
    "소유 타이틀에서 상속한 품질 프로필",
  "settings.refLifecycleFactsAddedAt": "대상이 라이브러리에 추가된 시각",
  "settings.refLifecycleFactsAddedByUserId":
    "대상을 추가한 사용자. 스캔이나 추천으로 생성된 경우 없습니다",
  "settings.refLifecycleFactsAddedByUsername": "대상을 추가한 사용자의 이름",
  "settings.refLifecycleFactsRequested":
    "미디어 요청으로 대상이 생성되었는지 여부",
  "settings.refLifecycleFactsRequestedByUserIds":
    "대상을 요청한 사용자: 제출자와 추가 요청자",
  "settings.refLifecycleFactsRequestedByUsernames": "해당 요청자의 이름",
  "settings.refLifecycleFactsRequestedAt": "타이틀이 처음 요청된 시각",
  "settings.refLifecycleFactsFirstImportedAt": "대상의 파일을 처음 가져온 시각",
  "settings.refLifecycleFactsLastUpgradedAt":
    "대상이 마지막으로 업그레이드된 시각. 아직 수집하지 않으므로 항상 알 수 없음입니다.",
  "settings.refLifecycleFactsHasFile":
    "대상에 디스크 파일이 하나 이상 있는지 여부",
  "settings.refLifecycleFactsFileCount": "대상의 디스크 파일 수",
  "settings.refLifecycleFactsTotalFileSizeBytes":
    "대상 파일의 디스크 크기 합계",
  "settings.refLifecycleFactsFiles": "파일별 미디어 정보가 포함된 대상의 파일",
  "settings.refLifecycleFactsEpisodeCount": "대상에 포함된 에피소드 수",
  "settings.refLifecycleFactsEpisodeFileCount": "그중 파일이 있는 에피소드 수",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "그중 모니터링 중인 에피소드 수",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "그중 필러 또는 요약 정책 때문에 모니터링하지 않는 에피소드 수",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "쇼 안에서 방영일 기준 에피소드 순위",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "다운로드된 최신 적격 에피소드 기준 시즌 순위",
  "settings.refLifecycleFactsActiveDownloads":
    "대상의 다운로드가 진행 중인지 여부. 아직 수집하지 않으므로 항상 알 수 없음입니다.",
  "settings.refLifecycleFactsWatchedByUserIds":
    "대상을 시청한 사용자. 시즌이나 쇼 전체의 경우 파일이 없는 에피소드를 포함해 방영된 모든 에피소드를 시청한 사용자만 해당합니다. 향후 에피소드는 제외되며, 방영일이 확정되지 않았거나 신호가 불완전하면 알 수 없음입니다. 방영된 에피소드가 없는 시즌이나 쇼는 시청 완료로 간주되지 않습니다.",
  "settings.refLifecycleFactsLastWatchedAt":
    "누군가 대상을 마지막으로 재생한 시각",
  "settings.refLifecycleFactsWatchedByUsernames": "대상을 시청한 사용자의 이름",
  "settings.refLifecycleFactsWatchedByUsers":
    "대상을 시청한 각 사용자와 최근 재생 시각, 재생 횟수",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "대상의 요청자 중 한 명 이상이 재생했는지 여부",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "대상의 요청자 모두가 재생했는지 여부",
  "settings.refLifecycleFactsRequestLeaseState":
    "대상의 요청 임대 종합 상태: none, dormant, active 또는 expired",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "대상의 마지막 유효 임대가 만료되는 시각",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "아직 대상을 보유하고 있는 요청 임대 수",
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
  "move.noOtherLibraries":
    "이 타이틀을 받을 수 있는, 관리 중인 다른 라이브러리가 없습니다.",
  "move.back": "뒤로",
  "move.next": "다음",
  "move.destinationNoSelection": "선택된 타이틀이 없습니다.",
  "move.destinationMixedSourceLibraries":
    "선택 항목이 여러 라이브러리에 걸쳐 있습니다. 라이브러리별로 이동하세요.",
  "move.destinationCrossLibraryNotice":
    "이 타이틀들은 현재 라이브러리를 떠나 {{library}}에 속하게 됩니다.",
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
  "move.gatheringInfo": "모든 정보를 수집하는 중...",
  "move.methodManaged": "Scryer가 파일 이동",
  "move.methodManual": "직접 파일 이동",
  "move.manualLoading": "폴더 안내를 불러오는 중...",
  "move.manualInstructions": "파일을 이동한 다음 돌아와서 다음을 클릭하세요.",
  "move.changeDestination": "대상 변경",
  "move.manualMappingChanged":
    "카탈로그 위치가 변경되었습니다. 다음을 다시 클릭하기 전에 업데이트된 폴더를 검토하세요.",
  "move.facetConversion":
    "이 이동으로 미디어 유형이 {{from}}에서 {{to}}(으)로 바뀝니다. 파일 이름은 그대로 유지됩니다.",
  "move.facetConversionSampled":
    "일부 타이틀만 확인했으므로 다른 설정도 영향을 받을 수 있습니다.",
  "move.facetSettingsChange": "이동 후 다르게 작동하는 설정:",
  "move.facetSettingsUnused": "유지되지만 더 이상 사용되지 않는 설정:",
  "move.facetSettingsRemoved": "제거되는 값:",
  "move.facetSettingMalScore": "MyAnimeList 점수",
  "move.facetSettingAnimeType": "애니메이션 유형",
  "move.facetSettingAnimeStatus": "애니메이션 상태",
  "move.manualStructure":
    "파일 이름과 상대 디렉터리를 유지하면서 아래 대상 폴더를 사용하세요. 다음을 누르면 카탈로그가 업데이트되며, 파일을 이동했다고 간주합니다. Scryer는 파일을 확인하거나 변경하지 않습니다.",
  "move.manualSource": "현재 폴더",
  "move.manualDestination": "이동할 폴더",
  "move.retryInstructions": "안내 다시 불러오기",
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
  "move.transferShowMore": "더 보기",
  "move.groupShowing": "{{total}}개 중 {{shown}}개 표시",
  "move.groupShowMore": "{{count}}개 더 보기",
  "move.transferFilesForTitle": "{{title}}의 파일 표시",
  "move.transferFilePath": "파일",
  "move.transferCopyProgress": "배치",
  "move.transferPlacementAwaitingComparison": "비교 대기 중",
  "move.transferVerifyProgress": "검증",
  "move.transferNoFiles": "이 타이틀의 파일 전송이 없습니다.",
  "move.transferFileState.QUEUED": "대기 중",
  "move.transferFileState.WAITING_FOR_STORAGE": "저장소 대기 중 · 2분마다 확인",
  "move.transferFileState.DUPLICATE": "중복(복사 안 함)",
  "move.transferFileState.MOVING": "이동 중",
  "move.transferFileState.VERIFYING": "검증 중",
  "move.transferFileState.COMPARING": "파일 비교 중",
  "move.transferFileState.RECORDING": "결과 기록 중",
  "move.transferFileState.DONE": "완료",
  "move.transferFileState.FAILED": "오류",
  "move.transferFileState.BLOCKED": "차단됨",
  "move.transferFileState.CANCELED": "취소됨",
  "move.transferFileState.NOT_PROCESSED": "처리되지 않음",
  "move.transferShowLess": "간단히 보기",
  "move.transferOverallProgress": "전체 진행률",
  "move.transferEstimating": "예상 중…",
  "move.transferDisconnected": "다시 연결하는 중…",
  "move.transferEta": "약 {{minutes}}분 남음",
  "move.transferColumnTitle": "타이틀",
  "move.transferColumnStatus": "상태",
  "move.transferColumnFiles": "완료/전체 파일",
  "move.transferColumnCurrentFile": "현재 파일",
  "move.transferColumnProgress": "진행률",
  "move.transferRange": "{{total}}개 중 {{from}}–{{to}}",
  "move.transferPrevious": "이전",
  "move.transferNext": "다음",
  "move.transferActive": "{{copying}}개 이동 중 · {{verifying}}개 검증 중",
  "move.transferActiveRecording":
    "{{copying}}개 이동 중 · {{verifying}}개 검증 중 · {{recording}}개 기록 중",
  "move.transferTitleRecording": "결과 기록 중",
  "move.transferDetailPending": "추가 세부 정보가 없습니다.",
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
  "move.retryAction": "재시도",
  "move.retryRequested": "마지막으로 검증된 체크포인트부터 재시도합니다.",
  "move.retryNotPossible": "이 작업은 재시도할 수 없습니다.",
  "move.retryFailed": "작업을 재시도하지 못했습니다.",
  "move.abandonAction": "포기",
  "move.abandonRequested":
    "포기했습니다. 타이틀과 루트가 해제되었습니다. 완료된 타이틀은 변경되지 않으며, 저장소가 돌아오면 재시도로 나머지를 이동합니다.",
  "move.abandonNotPossible": "이 작업은 이미 중지되었습니다.",
  "move.abandonFailed": "작업을 포기하지 못했습니다.",
  "move.stalledNoRunner": "실행기 없음",
  "move.stalledGuidance":
    "이 작업을 처리하는 실행기가 없습니다. 저장소가 돌아왔다면 재개를 누르세요. 돌아오지 않는다면 포기를 눌러 타이틀과 루트를 해제하세요. 그 후에 재시도를 사용할 수 있습니다.",
  "move.planAgainAction": "다시 계획",
  "move.planAgainTitleAction": "이 타이틀 다시 계획",
  "move.planAgainFailed": "이동 대화 상자를 열 수 없습니다.",
  "move.planAgainCatalogBlocked":
    "파일 검증 후 카탈로그 업데이트가 끝나지 않은 타이틀 {{count}}개는 다시 계획에서 제외됩니다. 재시도로 마무리하세요.",
  "move.reason.ownership_conflict":
    "다른 작업이 아직 이 타이틀 또는 루트 일부를 소유하고 있습니다. 해당 작업이 끝날 때까지 기다리거나 취소한 다음 재시도하세요.",
  "move.reason.storage_error":
    "파일을 읽거나 쓸 수 없습니다. 원본에서는 아무것도 제거되지 않았습니다. 저장소 문제(여유 공간, 권한, 마운트)를 해결한 다음 재시도하세요. 이미 검증된 파일은 다시 복사하지 않습니다.",
  "move.reason.verification_mismatch":
    "복사한 파일이 원본과 일치하지 않습니다. 원본은 그대로이며 사본은 신뢰하지 않습니다. 재시도하세요. 같은 파일이 다시 실패하면 대상 디스크를 확인하세요.",
  "move.reason.stale_plan":
    "미리 보기 이후 계획의 기반이 바뀌었습니다. 완료된 타이틀은 일관된 상태입니다. 새 미리 보기로 계속하려면 이동을 다시 계획하세요.",
  "move.reason.merge_unavailable":
    "이 타이틀은 더 이상 대상에 병합할 수 없습니다. 대상 타이틀을 수정하거나 선택을 해제한 다음 이동을 다시 계획하세요.",
  "move.reason.catalog_write_failed":
    "파일은 복사 및 검증되었지만 카탈로그 업데이트에 실패했습니다. 원본에서는 아무것도 제거되지 않았습니다. 재시도하여 카탈로그 업데이트를 마치세요. 성공할 때까지 이 타이틀의 새 이동을 계획하지 마세요.",
  "move.reason.source_cleanup_failed":
    "이동은 끝났지만 이전 사본을 제거할 수 없습니다. 재시도하여 제거하거나, 타이틀이 새 위치에서 재생되는지 확인한 뒤 이전 폴더를 직접 삭제하세요.",
  "move.reason.stranded":
    "이 작업은 접수되었지만 실행되지 않았습니다. 재시도하거나 이동을 다시 계획하세요.",
  "move.reason.canceled":
    "타이틀 경계에서 취소되었습니다. 완료된 타이틀은 변경되지 않습니다. 나머지를 이동하려면 재시도하세요.",
  "move.reason.abandoned":
    "포기했습니다. 완료된 타이틀은 변경되지 않습니다. 저장소가 돌아오면 재시도하세요.",
  "move.reason.root_unavailable":
    "이 작업에 필요한 루트를 사용할 수 없습니다. 다시 마운트되면 재개하거나, 작업을 포기하여 타이틀을 해제하세요.",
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
  "move.transferDismiss": "닫기",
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
  "move.operationType.TITLE_FOLDER_RECOVERY": "타이틀 폴더 복구(원본 보존)",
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
  "rootChange.refusal.root_holds_unreadable_titles":
    "이 루트 중 하나에 이 버전의 Scryer가 읽을 수 없는 미디어 유형의 타이틀이 있어 루트를 변경할 수 없습니다.",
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
  "indexerSearch.page.next": "다음 페이지",
  "indexerSearch.page.localSort":
    "정렬과 필터는 이 페이지에 적용됩니다. 새 페이지는 서버의 최신순을 따릅니다.",
  "indexerSearch.page.pending":
    "일부 인덱서가 아직 검색 중입니다. 계속해서 결과를 더 확인하세요.",
  "indexerSearch.error.capacity":
    "검색 캐시가 가득 찼습니다. 다른 검색이 끝난 후 새 검색을 시작하세요.",
  "indexerSearch.error.cursor":
    "인덱서가 같은 페이지 커서를 반복하여 이 검색을 계속할 수 없습니다.",
  "indexerSearch.error.offset":
    "이 검색 이어가기가 잘못되었습니다. 검색을 다시 시작하세요.",
  "indexerSearch.error.cancelled": "이 검색은 취소되었습니다.",
  "indexerSearch.error.expired":
    "이 페이지가 만료되었습니다. 검색을 다시 시작하세요.",
  "indexerSearch.error.limited":
    "선택한 인덱서가 모두 대기 중입니다. 나중에 다시 시도하세요.",
  "indexerSearch.error.unavailable":
    "선택한 인덱서 중 이 검색에 응답할 수 있는 것이 없습니다.",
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
  "indexerSearch.health.partial": "{{count}} · 일부",
  "indexerSearch.health.skipped": "건너뜀",
  "indexerSearch.skipReason.indexerDisabled": "인덱서가 비활성화됨",
  "indexerSearch.skipReason.temporarilyDisabled": "일시적으로 비활성화됨",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "{{time}}까지 일시적으로 비활성화됨",
  "indexerSearch.skipReason.backedOff": "최근 오류로 대기 중",
  "indexerSearch.skipReason.backedOffUntil": "{{time}}까지 대기 중",
  "indexerSearch.skipReason.noTextSearch": "텍스트 검색을 지원하지 않음",
  "indexerSearch.skipReason.queryBudget": "쿼리 한도 초과",
  "indexerSearch.skipReason.queryBudgetUntil": "{{time}}까지 쿼리 한도 초과",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "쿼리 한도 초과, {{seconds}}초 후 다시 요청 가능",
  "indexerSearch.queryBudget.partlySearched":
    "일부만 검색됨: 쿼리 한도로 나머지 요청이 중단되었습니다. 보낸 요청의 결과는 유지됩니다.",
  "indexerSearch.caps.fresh": "캐시된 스냅샷의 기능",
  "indexerSearch.caps.managed": "관리형 인덱서의 기능",
  "indexerSearch.caps.refreshed": "기능 새로 고침됨",
  "indexerSearch.caps.stale": "이전 기능 사용 중",
  "indexerSearch.caps.permissive": "기능을 알 수 없음, 요청한 검색 시도 중",
  "indexerSearch.caps.provider": "제공자가 선언한 기능",
  "indexerSearch.caps.unknown": "기능 출처를 사용할 수 없음",
  "indexerSearch.caps.refreshFailed": "기능 새로 고침 실패",
  "indexerSearch.caps.refreshDeferred": "기능 새로 고침 연기됨",
  "indexerSearch.caps.refreshUnavailable": "기능 새로 고침을 사용할 수 없음",
  "indexerSearch.caps.retryAfter": "제공자 재시도 지연: {{seconds}}초",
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
  "indexerSearch.facet.torrent": "토렌트",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "프리리치",
  "indexerSearch.facet.uploadFactor": "업로드 {{factor}}×",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "{{count}}개 표시",
  "indexerSearch.sort.label": "정렬",
  "indexerSearch.column.release": "릴리스",
  "indexerSearch.column.indexer": "인덱서",
  "indexerSearch.column.size": "크기",
  "indexerSearch.column.age": "경과",
  "indexerSearch.column.peers": "피어 / 받기 수",
  "indexerSearch.row.select": "릴리스 선택",
  "indexerSearch.row.grab": "받기",
  "indexerSearch.row.download": "파일 다운로드",
  "indexerSearch.download.unavailable":
    "이 릴리스는 마그넷 링크여서 내려받을 파일이 없습니다",
  "indexerSearch.row.expand": "세부 정보 표시",
  "indexerSearch.row.collapse": "세부 정보 숨기기",
  "indexerSearch.row.grabs": "{{count}}회 받음",
  "indexerSearch.row.swarm":
    "시더 {{seeders}} · 리처 {{leechers}} · 피어 {{peers}}",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "토렌트",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "릴리스 세부 정보",
  "indexerSearch.detail.publishDate": "게시일",
  "indexerSearch.detail.releaseGroup": "릴리스 그룹",
  "indexerSearch.detail.openOnIndexer": "인덱서에서 열기",
  "indexerSearch.detail.notAvailable": "제공되지 않음",
  "indexerSearch.detail.leechers": "리처",
  "indexerSearch.detail.volumeFactors": "다운로드 / 업로드 배율",
  "indexerSearch.detail.minimumSeedRatio": "최소 시드 비율",
  "indexerSearch.detail.minimumSeedTime": "최소 시드 시간",
  "indexerSearch.age.hours": "{{count}}시간",
  "indexerSearch.age.days": "{{count}}일",
  "indexerSearch.age.months": "{{count}}개월",
  "indexerSearch.age.years": "{{count}}년",
  "indexerSearch.footer.selected": "{{count}}개 선택됨",
  "indexerSearch.footer.grabSelected": "선택 항목 받기",
  "indexerSearch.footer.downloadSelected": "{{count}}개 다운로드",
  "indexerSearch.empty.prompt": "검색어를 입력해 인덱서를 검색하세요.",
  "indexerSearch.empty.searching": "인덱서 검색 중…",
  "indexerSearch.empty.noResults": "일치하는 릴리스가 없습니다.",
  "grabDialog.title.one": "릴리스 받기",
  "grabDialog.title.many": "릴리스 {{count}}개 받기",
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
  "grabDialog.assign.suggested": "추천 타이틀",
  "grabDialog.routing.loading": "다운로드 클라이언트 확인 중…",
  "grabDialog.routing.single": "릴리스 1개",
  "grabDialog.routing.group": "릴리스 {{count}}개",
  "grabDialog.category": "카테고리",
  "grabDialog.category.default": "클라이언트 기본값",
  "grabDialog.footer.partial": "{{count}}개 제출됨",
  "grabDialog.cta.grab": "받기",
  "grabDialog.client": "다운로드 클라이언트",
  "grabDialog.client.placeholder": "다운로드 클라이언트 선택",
  "grabDialog.client.none": "활성화된 다운로드 클라이언트가 없습니다.",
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
  "settings.requestRules": "요청 규칙",
  "settings.noRequestRulesFound": "아직 요청 규칙이 없습니다.",
  "settings.requestRulesDefault":
    "활성화된 규칙이 없으면 자동 승인 권한이 있는 멤버의 요청은 승인되고, 그 밖의 모든 요청은 검토를 기다립니다.",
  "settings.requestRuleEnabledUpdated": "{{name}}을(를) 업데이트했습니다.",
  "settings.requestRuleRequesterFieldsHint":
    "이 규칙은 요청자 필드를 읽으므로 저장하려면 관리 권한이 필요합니다.",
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
  "settings.requestPreviewUndefinedTags":
    "적용하려면 먼저 설정 › 태그에서 정의하세요.",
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
  "settings.requestDecisionOtherRules": "평가된 다른 규칙: {{count}}개",
  "settings.requestDecisionHeld": "보류",
  "settings.requestTemplateGallery": "시작 규칙",
  "settings.requestTemplateGalleryTagNote":
    "태그를 내보내는 템플릿은 해당 태그가 설정 › 태그에 정의되어 있어야 합니다. 정의되지 않은 태그는 요청이 결정될 때 버려집니다.",
  "settings.requestTemplateApply": "편집기로 불러오기",
  "settings.requestTemplatePersonTargetedBadge": "특정인 지정",
  "settings.requestTemplateNamedRequestersTitle":
    "지정 요청자, 가족 등급 미디어",
  "settings.requestTemplateNamedRequestersDescription":
    "등급이 가족 등급이면 지정한 세 사람의 요청을 승인하고, 그중 가장 가족 친화적인 것에 태그를 붙입니다. 이름은 자리표시자이므로 저장하기 전에 계정 선택기로 바꾸세요.",
  "settings.requestTemplateShortLeaseTitle": "한 사람의 짧은 임대 기간",
  "settings.requestTemplateShortLeaseDescription":
    "지정한 한 사람이 2주 이하로 미디어를 보관해 달라고 요청하면 승인합니다. 영구 보관 요청에는 일수가 없으므로 여기서 승인되지 않습니다.",
  "settings.requestTemplateLowResolutionTitle": "저해상도 요청",
  "settings.requestTemplateLowResolutionDescription":
    "지정한 한 사람이 선택한 품질 프로필의 최고 해상도가 720p 이하이면 요청을 승인합니다.",
  "settings.requestTemplateDenyAdultTitle": "성인 콘텐츠 거부",
  "settings.requestTemplateDenyAdultDescription":
    "메타데이터에서 성인용으로 표시한 미디어의 요청을 모두 거부하고 이유를 기록합니다. 특정인을 지정하지 않으므로 모든 요청자에게 적용됩니다.",
  "settings.requestTemplateMonthlyQuotaTitle": "월별 승인 한도",
  "settings.requestTemplateMonthlyQuotaDescription":
    "요청자가 최근 30일 동안 5건을 승인받았으면 요청을 검토로 보냅니다. 거부하지 않고 사람에게 확인을 요청합니다.",
  "settings.requestTemplateHoldApprovalListsTitle":
    "승인 정책 멤버의 목록 요청 보류",
  "settings.requestTemplateHoldApprovalListsDescription":
    "목록 소유자의 목록 정책이 승인이면 목록 요청을 검토로 보냅니다. 수동 요청은 그대로 둡니다.",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "1080p 초과 개인 목록 요청 거부",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "멤버의 개인 목록에서 온 요청의 품질 프로필이 1080p를 넘으면 거부합니다. 공개 목록과 수동 요청은 그대로 둡니다.",
  "settings.refReqTitle": "요청 입력 참조",
  "settings.refReqIntro":
    "요청 규칙은 요청, 요청한 사람, 대상 라이브러리, Scryer가 미디어에 대해 아는 내용을 설명하는 문서 하나를 읽습니다. 사실은 일반 값입니다. Scryer가 관찰하지 못한 사실은 그냥 없으며, 없는 사실을 읽는 규칙은 추측하는 대신 요청을 사람에게 보류하므로 그런 확인 코드를 직접 작성할 필요가 없습니다.",
  "settings.refReqOutputTitle": "요청 규칙이 정의하는 항목",
  "settings.refReqOutputIntro":
    "규칙은 투표, 승인 내용을 정하는 값, add_tags 중 하나는 정의해야 하며, 아무것도 정의하지 않으면 저장할 때 거부됩니다. 값이 있는 헤드는 :=로 일반 리터럴을 받습니다.",
  "settings.refReqOutputApprove":
    "approve — 사람이 보지 않아도 요청을 승인할 수 있습니다.",
  "settings.refReqOutputDeny":
    "deny — 요청을 거부합니다. 규칙 간에는 거부가 다른 모든 투표보다 우선하고, 한 규칙 안에서는 manual이 deny보다 우선합니다.",
  "settings.refReqOutputManual":
    "manual — 다른 규칙이 거부하지 않는 한 요청을 사람에게 보냅니다. 오류가 나거나 보류된 규칙은 manual로 칩니다.",
  "settings.refReqOutputTags":
    'add_tags := ["…"] — 타이틀에 붙일 태그로, 승인될 때만 적용됩니다.',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "Profile name" — 요청한 품질 프로필 대신 이 품질 프로필로 승인합니다.',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 — 이 임대 기간으로 승인합니다. 0은 타이틀을 영구 보관하며, 그 밖에는 1~3650일입니다.",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" — 이 모니터링으로 승인합니다. 영화는 MONITORED 또는 UNMONITORED, 시리즈와 애니메이션은 FUTURE_EPISODES, MISSING_AND_FUTURE_EPISODES, ALL_EPISODES, PILOT, ALL_SEASON_PILOTS 또는 NONE입니다.',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] — 시리즈와 애니메이션에서 이 시즌만 모니터링하도록 승인합니다. 요청한 모니터링을 대체하며 set_monitor와 함께 쓸 수 없습니다.",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] 및 set_preferred_audio_languages := ["jpn", "eng"] — 요청한 오디오 언어 목록을 대체합니다.',
  "settings.refReqOutputNotify": 'notify := "…" — 이 알림을 보냅니다.',
  "settings.refReqOutputShapingOutcome":
    "자동 승인된 요청은 이 값을 받습니다. 검토 대기 중인 요청은 승인자에게 이 값을 제안으로 보여 주고, 거부된 요청은 추적에만 나열합니다. 두 규칙이 같은 항목에 다른 값을 설정하면 요청은 검토 대기로 보류됩니다.",
  "settings.refReqOutputNoSchedule":
    "요청 규칙에는 일정이 없습니다. 모든 요청과 요청자의 사전 확인 때 실행됩니다.",
  "settings.refReqOutputReasons":
    'reasons contains "…" — 요청자에게 표시되는 고정 코드입니다.',
  "settings.refReqOutputNoPackage":
    "package나 import 줄을 쓰지 마세요. Scryer가 둘 다 생성하고, 매처를 이 편집기에 넘길 때 다시 제거합니다.",
  "search.keepFor": "보관 기간",
  "search.keepForForever": "영구",
  "search.keepForDays": "{{count}}일",
  "search.keepForCustom": "일수 지정…",
  "search.keepForCustomLabel": "보관할 일수",
  "search.keepForHelp":
    "Scryer가 이 미디어를 보관하는 기간입니다. 기간이 지나면 수명 주기 규칙이 삭제할 수 있습니다. 영구 보관은 만료되지 않습니다.",
  "requests.preflightAutoApprove": "자동으로 승인됩니다",
  "requests.preflightManualReview": "승인이 필요합니다",
  "requests.preflightDeny": "거부됩니다: {{reasons}}",
  "requests.preflightTags": "{{tags}} 태그가 붙습니다.",
  "requests.shapingTitle": "승인 시 다음과 같이 변경됩니다",
  "requests.shapingSetBy": "{{rule}}에서 설정",
  "requests.shapingConflict":
    "{{head}}: 규칙이 서로 다른 값을 설정하여 사람이 결정합니다",
  "requests.shapingSuggested": "규칙 {{rule}}의 제안",
  "requests.shapingLeaseDays": "{{count}}일",
  "requests.shapingSeasons": "시즌 {{seasons}}",
  "requests.fallbackShapingConflict":
    "규칙이 같은 항목에 서로 다른 값을 설정하여 사람이 결정합니다.",
  "requests.fallbackShapingInvalid":
    "규칙은 승인하려 하지만 설정한 값을 이 요청에 적용할 수 없어 사람이 결정합니다.",
  "requests.fallbackReportConflict":
    "신고 규칙들이 이 신고에 대해 의견이 달라 사람이 결정합니다.",
  "settings.refReqSectionReport":
    "— 신고 규칙이 결정하는 불량 파일 신고. 미디어 요청에는 없습니다",
  "settings.refReqReportReason":
    "corrupted, wrong_content, wrong_language, audio_out_of_sync, poor_quality 또는 other",
  "settings.refReqReportRemediation":
    "신고자가 요청한 조치: mark_bad 또는 recycle_and_search",
  "settings.refReqReportProvenance":
    "파일이 알려진 받기에서 왔으면 grabbed, 그렇지 않으면 unknown",
  "settings.refReqReportHasDetails": "신고자가 문제를 설명했는지 여부",
  "settings.refReqReportTitleId": "신고된 파일의 타이틀",
  "settings.refReqReportMediaFileId": "신고된 파일. 경로는 노출되지 않습니다",
  "settings.refReqReportAffectedEpisodeIds": "신고된 파일에 담긴 에피소드",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "신고된 파일이 제공하는 시리즈-영화 연결",
  "settings.refReqSectionReportFacts":
    "— Scryer가 신고자와 미디어에 대해 아는 내용",
  "settings.refReqSectionReportObservations":
    "— 각 신고 사실을 알고 있는지 여부",
  "settings.refReqReportFactsReporterRequestedMedia":
    "신고자의 승인된 요청이 타이틀을 생성했고 신고된 미디어를 포함하면 true",
  "settings.refReqReportFactsReporterRequestedMediaValue":
    "알려진 경우 사실의 값",
  "settings.requestPreviewReportReview":
    "이 샘플 신고를 제출하면 검토 대기로 남습니다.",
  "settings.requestPreviewReportReject": "이 샘플 신고를 제출하면 거부됩니다.",
  "settings.requestPreviewReportMarkBad":
    "이 샘플 신고를 제출하면 파일이 불량으로 표시됩니다. 요청된 삭제 및 검색은 여전히 운영자를 기다립니다.",
  "requests.preflightReason": "이유: {{reason}}",
  "requests.preflightMetadataPartial":
    "Scryer가 이 타이틀의 정보를 모두 읽을 수 없어 사람이 결정합니다.",
  "requests.leaseForever": "영구 보관",
  "requests.leaseRequested": "{{count}}일 요청",
  "requests.leaseDormant": "첫 가져오기부터 {{count}}일",
  "requests.leaseActive": "{{date}}까지 보관",
  "requests.leaseExpired": "임대 기간 만료",
  "requests.leaseReleased": "임대 해제됨",
  "requests.decisionTitle": "결정 방식",
  "requests.decisionPolicySaid":
    "규칙은 {{outcome}}(이)라고 했지만, 다른 요인이 요청을 결정했습니다.",
  "requests.decisionVotes": "규칙 투표",
  "requests.decisionNothingToShow": "이 요청에 의견을 낸 규칙이 없습니다.",
  "requests.decisionOutcomeAutoApprove": "규칙으로 승인됨",
  "requests.decisionOutcomeManualReview": "검토로 보냄",
  "requests.decisionOutcomeDeny": "규칙으로 거부됨",
  "requests.denyReason": "거부 사유: {{reasons}}",
  "requests.heldReason.titleDetails": "타이틀 세부 정보를 사용할 수 없음",
  "requests.heldReason.notCollected": "이 타이틀에 대해 아직 수집되지 않음",
  "requests.heldReason.libraryRecords": "라이브러리 기록을 사용할 수 없음",
  "requests.heldReason.watchlist": "보고 싶은 목록이 최신 상태가 아님",
  "requests.heldReason.lists": "목록을 사용할 수 없음",
  "requests.heldReason.storage": "여유 공간을 알 수 없음",
  "requests.policyTagsLabel": "붙을 태그",
  "requests.voteApprove": "승인",
  "requests.voteDeny": "거부",
  "requests.voteManual": "검토",
  "requests.voteAbstain": "의견 없음",
  "requests.voteNone": "투표 없음",
  "requests.voteFailed": "실행 실패",
  "requests.fallbackRuleManual": "규칙이 사람의 확인을 요청했습니다.",
  "requests.fallbackHeld": "규칙이 읽는 정보를 알 수 없어 결정하지 못했습니다.",
  "requests.fallbackError":
    "규칙 실행에 실패하여 요청이 사람에게 넘어갔습니다.",
  "requests.fallbackErrorRules":
    "{{rules}} 실행에 실패하여 요청이 사람에게 넘어갔습니다.",
  "requests.fallbackNoRuleMatched": "이 요청과 일치하는 규칙이 없습니다.",
  "requests.fallbackLibraryPermission":
    "요청자의 요청 자동 승인 권한으로 승인되었습니다.",
  "requests.approvedLease": "보관 기간",
  "requests.approvedLeaseKeepForever": "요청대로 영구",
  "requests.approvedLeaseKeepRequested": "요청대로 {{count}}일",
  "requests.approvedAudioLanguages": "오디오 언어",
  "requests.approvedTags": "태그",
  "requests.approvedTagsHelp":
    "승인하면 타이틀에 적용됩니다. 규칙이 내보낸 태그로 미리 채워지며, 관리자가 설정 > 태그에 정의한 태그를 추가하거나 제거할 수 있습니다.",
  "requests.approvedTagsNone": "적용할 태그가 없습니다.",
  "requests.claimsShow": "보존",
  "requests.claimsHide": "보존 숨기기",
  "requests.claimsEmpty": "이 타이틀을 보존하는 항목이 없습니다.",
  "requests.claimExpiresAt": "{{date}}까지 보존",
  "requests.claimDurationDays": "첫 가져오기부터 {{count}}일",
  "requests.claimReleasedReason": "해제됨: {{reason}}",
  "requests.claimStateDormant": "가져오기 대기 중",
  "requests.claimStateActive": "보존 중",
  "requests.claimStateExpired": "만료됨",
  "requests.claimStateReleased": "해제됨",
  "requests.claimStateConverted": "대체됨",
  "requests.claimExtend": "연장",
  "requests.claimExtendTitle": "이 보존 연장",
  "requests.claimExtendUntil": "보존 기한",
  "requests.claimMakePermanent": "영구 보존",
  "requests.claimRelease": "해제",
  "requests.claimReleaseTitle": "이 보존 해제",
  "requests.claimReleaseReason": "사유",
  "requests.claimReleaseReasonPlaceholder": "이 보존을 해제하는 이유",
  "requests.claimReleaseReasonHelp": "사유는 필수이며 보존 기록에 남습니다.",
  "status.requestApprovedClaimFailed":
    "{{name}}을(를) 승인했지만 보존 항목이 없습니다: {{error}}",
  "status.claimExtended": "보존을 연장했습니다.",
  "status.claimMadePermanent": "이제 타이틀을 영구 보존합니다.",
  "status.claimReleased": "보존을 해제했습니다.",
  "settings.refReqSectionInput": "— 결정 중인 요청",
  "settings.refReqInputSchemaVersion":
    "이 문서 형태의 버전. 필드가 추가될 때만 바뀝니다",
  "settings.refReqInputEvaluationTime": "요청을 평가한 RFC3339 타임스탬프",
  "settings.refReqSectionNow":
    "— 평가 시점의 시계로, 요청이 도착한 시각에 따라 달라지는 규칙용입니다",
  "settings.refReqNowWeekday": "UTC 기준 요일, 영어 소문자(monday … sunday)",
  "settings.refReqNowHourUtc": "UTC 기준 시각(0~23)",
  "settings.refReqSectionRequester":
    "— 요청한 사람. 이 중 하나라도 읽는 매처는 저장하려면 권한 관리 권한이 필요합니다",
  "settings.refReqRequesterUserId": "요청한 계정의 식별자",
  "settings.refReqRequesterUsername": "요청한 계정의 사용자 이름",
  "settings.refReqRequesterAccountKind":
    "계정 생성 방식: local, 또는 ID 제공자를 통한 첫 로그인 시 만들어진 계정이면 external_auto_provisioned",
  "settings.refReqRequesterAppPermissions":
    "계정이 보유한 애플리케이션 전체 권한",
  "settings.refReqRequesterLibraryPermissions":
    "요청 대상 라이브러리에 대해 계정이 보유한 권한",
  "settings.refReqRequesterLinkedProviders":
    "계정에 연결된 미디어 서버 및 ID 제공자",
  "settings.refReqRequesterCreatedAt":
    "계정이 생성된 시각. Scryer가 기록하기 전에 생성된 계정에는 없습니다",
  "settings.refReqRequesterLastLoginAt":
    "계정이 마지막으로 로그인한 시각. Scryer에 로그인 기록이 없으면 없습니다",
  "settings.refReqRequesterAccountAgeDays":
    "계정이 생성된 후 지난 일수(정수). 생성 시각이 없으면 없습니다",
  "settings.refReqSectionLibrary": "— 요청 대상 라이브러리",
  "settings.refReqLibraryId": "라이브러리의 식별자",
  "settings.refReqLibraryName": "라이브러리의 이름",
  "settings.refReqLibraryFacet":
    "라이브러리의 미디어 유형(movie, series 또는 anime)",
  "settings.refReqLibraryIsDefault": "해당 유형의 기본 라이브러리이면 true",
  "settings.refReqSectionRequest": "— 요청한 내용",
  "settings.refReqRequestOrigin":
    "요청 출처: manual, public_list 또는 personal_list",
  "settings.refReqRequestTitle": "요청 시점의 타이틀",
  "settings.refReqRequestYear": "공개 연도(제공자가 아는 경우)",
  "settings.refReqRequestExternalIds":
    "제공자 식별자. 아래 input.request.external_ids를 참조하세요",
  "settings.refReqRequestQualityProfileId":
    "요청자가 선택한 품질 프로필의 식별자",
  "settings.refReqRequestQualityProfileName": "해당 프로필의 이름",
  "settings.refReqRequestMonitorType":
    "요청자가 요청한 모니터링으로, 소문자이며 공백, 대시, 밑줄을 제거한 값(예: allepisodes)",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "고급 모니터링 선택이 지정한 시즌 수",
  "settings.refReqRequestMonitorSelectionSeasons":
    "고급 모니터링 선택이 지정한 시즌 번호(낮은 순). 선택이 없으면 null입니다",
  "settings.refReqRequestLeaseForever":
    "요청자가 미디어를 영구 보관해 달라고 요청했으면 true",
  "settings.refReqRequestLeaseDays":
    "요청자가 보관을 요청한 일수. 영구 보관을 요청했으면 null입니다",
  "settings.refReqRequestRequiredAudioLanguages":
    "요청자가 타이틀에 반드시 있어야 한다고 한 오디오 언어. null이면 라이브러리 설정을 따르고, 빈 목록이면 요구 사항이 없습니다",
  "settings.refReqRequestPreferredAudioLanguages":
    "요청자가 선호하는 오디오 언어(순서대로). null이면 라이브러리 설정을 따릅니다",
  "settings.refReqRequestList":
    "요청을 제출한 목록. 아래 input.request.list를 참조하세요. 수동 요청에는 없습니다",
  "settings.refReqSectionExternalIds":
    "— input.request.external_ids의 제공자 식별자",
  "settings.refReqSectionRequestList":
    "— 목록 요청의 출처 목록(input.request.list). 수동 요청이거나 목록을 읽을 수 없으면 없습니다",
  "settings.refReqRequestListSubscriptionId": "목록의 식별자",
  "settings.refReqRequestListName":
    "목록의 이름. 개인 목록은 이름이 공개되지 않으므로 없습니다",
  "settings.refReqRequestListScope": "public 또는 personal",
  "settings.refReqRequestListMode":
    "목록이 항목을 처리하는 방식: add, hold, request 또는 discover",
  "settings.refReqRequestListProvider": "목록 제공자",
  "settings.refReqRequestListOwnerIsRequester": "목록 소유자가 요청자이면 true",
  "settings.refReqRequestListOwnerListPolicy":
    "소유자의 목록 정책: auto, approval 또는 none. 저장된 값이 없으면 approval입니다",
  "settings.refReqRequestListRank":
    "목록에서 항목의 순위. 목록이 순위를 매기지 않으면 없습니다",
  "settings.refReqRequestListIsWatchlist":
    "목록이 연결된 계정에 있는 소유자 본인의 나중에 볼 목록이면 true",
  "settings.refReqRequestListSourceType":
    "제공자 측 목록 종류(소문자, 예: watchlist, plantowatch, list)",
  "settings.refReqExternalIdsTmdb": "TMDB 식별자(제공자에게 있는 경우)",
  "settings.refReqExternalIdsImdb": "IMDb 식별자(제공자에게 있는 경우)",
  "settings.refReqExternalIdsTvdb": "TVDB 식별자(제공자에게 있는 경우)",
  "settings.refReqSectionFacts":
    "— Scryer가 미디어와 이 요청자의 이력에 대해 아는 내용. Scryer가 관찰하지 못한 사실은 없으며, 없는 사실을 읽으면 요청이 사람에게 보류됩니다",
  "settings.refReqFactsAgeRating": "등급이 의미하는 최소 연령",
  "settings.refReqFactsCertifications":
    "메타데이터의 모든 등급 인증. 아래 input.facts.certifications[]를 참조하세요",
  "settings.refReqFactsCertificationLabel":
    "미국 등급 레이블(예: G, PG, PG-13, R)",
  "settings.refReqFactsCertificationRank":
    "해당 레이블을 낮은 순으로 매긴 숫자로, 규칙이 레이블을 나열하는 대신 비교할 수 있게 합니다",
  "settings.refReqFactsCommonsenseRecommended":
    "Common Sense Media가 해당 연령대에 타이틀을 추천하는지 여부",
  "settings.refReqFactsGenres": "타이틀의 장르 이름",
  "settings.refReqFactsCanonicalTagKeys": "타이틀의 Scryer 표준 태그 키",
  "settings.refReqFactsThemes": "타이틀의 테마 이름",
  "settings.refReqFactsIsAdult":
    "메타데이터에서 타이틀을 성인용으로 표시하는지 여부",
  "settings.refReqFactsRating": "종합 메타데이터 평점",
  "settings.refReqFactsRatingsBySource": "같은 평점을 출처별로 나눈 값",
  "settings.refReqFactsTmdbVoteAverage": "TMDB 평균 평점",
  "settings.refReqFactsTmdbVoteCount": "평균 평점의 투표 수",
  "settings.refReqFactsPopularity": "제공자 인기도 점수",
  "settings.refReqFactsRuntimeMinutes": "러닝타임(분)",
  "settings.refReqFactsOriginalLanguage": "원어 코드",
  "settings.refReqFactsCountry": "제작 국가",
  "settings.refReqFactsNetwork": "방영한 방송사",
  "settings.refReqFactsStudio": "제작한 스튜디오",
  "settings.refReqFactsContentStatus":
    "제공자 콘텐츠 상태(예: Continuing, Ended)",
  "settings.refReqFactsReleaseDate": "개봉일(영화)",
  "settings.refReqFactsFirstAired": "첫 방영일(시리즈)",
  "settings.refReqFactsReleaseAgeDays": "개봉 또는 첫 방영 후 지난 일수",
  "settings.refReqFactsAwardCount": "메타데이터에 기록된 수상 횟수",
  "settings.refReqFactsQualityProfileTiers":
    "요청자가 선택한 품질 프로필의 티어 이름",
  "settings.refReqFactsQualityProfileMaxResolution":
    "해당 프로필이 허용하는 최대 세로 해상도(픽셀)",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "해당 프로필이 첫 받기 후에도 계속 업그레이드하는지 여부",
  "settings.refReqFactsExistsInLibraryIds":
    "이미 이 타이틀을 보유한 라이브러리",
  "settings.refReqFactsPreviousRequestCount":
    "이전에 누구든 이 타이틀을 요청한 횟수",
  "settings.refReqFactsPreviouslyDenied":
    "이전 요청 중 거부된 것이 있는지 여부",
  "settings.refReqFactsPreviouslyApproved":
    "이전 요청 중 승인된 것이 있는지 여부",
  "settings.refReqFactsPendingRequestCount":
    "이 요청자의 요청 중 아직 대기 중인 수",
  "settings.refReqFactsApprovedLast30d":
    "최근 30일 동안 승인된 이 요청자의 요청 수",
  "settings.refReqFactsDeniedLast30d": "최근 30일 동안 거부된 수",
  "settings.refReqFactsTotalApproved": "이 요청자의 요청 중 지금까지 승인된 수",
  "settings.refReqFactsActiveLeaseCount":
    "이 요청자가 현재 임대 기간을 보유한 타이틀 수",
  "settings.refReqFactsDaysSinceLastRequest":
    "이 요청자가 마지막으로 요청한 후 지난 일수",
  "settings.refReqFactsLibraryTitleCount": "대상 라이브러리의 타이틀 수",
  "settings.refReqFactsSeasonCount": "시리즈의 시즌 수(시리즈만)",
  "settings.refReqFactsEpisodeCount": "시리즈의 일반 에피소드 수(시리즈만)",
  "settings.refReqFactsAiredEpisodeCount": "그중 평가일까지 방영된 에피소드 수",
  "settings.refReqFactsUnairedEpisodeCount":
    "그중 아직 방영되지 않은 에피소드 수",
  "settings.refReqFactsNextEpisodeAirDate": "다음 에피소드 방영일",
  "settings.refReqFactsTheatricalReleaseDate": "극장 개봉일(영화)",
  "settings.refReqFactsDigitalReleaseDate": "디지털 출시일(영화)",
  "settings.refReqFactsPhysicalReleaseDate": "실물(디스크) 출시일(영화)",
  "settings.refReqFactsHomeReleaseAvailable":
    "영화가 디지털 또는 디스크로 출시되었는지 여부",
  "settings.refReqFactsDaysUntilRelease": "영화의 첫 공개까지 남은 일수",
  "settings.refReqFactsOtherRequesterCount": "이 타이틀을 요청한 다른 멤버 수",
  "settings.refReqFactsPendingByOtherRequester":
    "이 타이틀에 대한 다른 멤버의 요청이 대기 중인지 여부",
  "settings.refReqFactsOnRequesterWatchlist":
    "타이틀이 요청자 본인의 시청 목록에 있는지 여부",
  "settings.refReqFactsRequesterWatchlistDays":
    "타이틀이 요청자의 시청 목록에 있었던 기간",
  "settings.refReqFactsListExcluded":
    "목록 제외 항목이 이 타이틀에 적용되는지 여부",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "이 요청자의 요청으로 대상 라이브러리에 추가된 타이틀 수",
  "settings.refReqFactsStorageRootId": "타이틀이 저장될 루트 폴더",
  "settings.refReqFactsStorageAvailableBytes": "해당 루트의 여유 공간(바이트)",
  "settings.refReqFactsStorageTotalBytes":
    "해당 루트 파일 시스템의 전체 크기(바이트)",
  "settings.refReqFactsStorageAvailablePercent":
    "해당 루트의 여유 공간(백분율)",
  "settings.refReqSectionCertifications":
    "— input.facts.certifications의 등급 인증마다 하나씩",
  "settings.refReqCertCountry": "등급 인증을 발급한 국가",
  "settings.refReqCertValue": "등급 인증 자체(예: PG-13)",
  "settings.refReqCertSource": "등급 인증의 출처",
  "settings.refReqSectionObservations":
    "— 같은 사실의 전체 정보로, absent와 unknown을 구분하거나 이유를 읽어야 하는 규칙용입니다. 여기서 사실을 읽으면 그 사실은 자동 보류에서 제외되므로, 세 가지 값의 답을 직접 책임져야 합니다.",
  "settings.refReqObsStatus":
    "known, absent 또는 unknown. absent는 소스가 응답했지만 값이 없다는 뜻이고, unknown은 Scryer가 알아낼 수 없었다는 뜻입니다. value를 읽기 전에 확인하세요. unknown 사실은 false, 0, 빈 문자열로 강제 변환되지 않습니다.",
  "settings.refReqObsObservedAt": "소스가 시각을 기록한 경우 값이 관찰된 시각",
  "settings.refReqObsReason":
    "사실이 알 수 없음인 이유 또는 absent 사실에 값이 없는 이유를 설명하는 고정 기계용 코드",
  "settings.refReqSectionObsCertifications":
    "— input.observations.certifications.value의 등급 인증마다 하나씩",
  "settings.refReqFactsAgeRatingValue":
    "등급이 의미하는 최소 연령. 메타데이터에 없으면 이유 no_age_rating과 함께 absent입니다",
  "settings.refReqFactsCertificationsValue":
    "등급 인증마다 하나씩. 아래 input.observations.certifications.value[]를 참조하세요",
  "settings.refReqFactsCertificationLabelValue":
    "미국 등급 레이블. 메타데이터에 미국 등급이 없으면 absent입니다",
  "settings.refReqFactsCertificationRankValue":
    "해당 레이블을 낮은 순으로 매긴 숫자. Scryer가 순위를 매기지 않는 레이블이면 absent입니다",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "Common Sense Media가 해당 연령대에 타이틀을 추천하면 true",
  "settings.refReqFactsGenresValue":
    "중복을 제거한 장르 이름. 메타데이터에 장르가 없으면 빈 목록입니다",
  "settings.refReqFactsCanonicalTagKeysValue": "중복을 제거한 표준 태그 키",
  "settings.refReqFactsThemesValue": "중복을 제거한 테마 이름",
  "settings.refReqFactsIsAdultValue":
    "메타데이터에서 타이틀을 성인용으로 표시하면 true",
  "settings.refReqFactsRatingValue": "종합 평점(숫자)",
  "settings.refReqFactsRatingsBySourceValue":
    "출처 이름을 키로 하고 각 값이 해당 출처의 평점인 객체",
  "settings.refReqFactsTmdbVoteAverageValue": "TMDB 평균 평점(숫자)",
  "settings.refReqFactsTmdbVoteCountValue": "평균 평점의 투표 수",
  "settings.refReqFactsPopularityValue": "인기도 점수(숫자)",
  "settings.refReqFactsRuntimeMinutesValue": "러닝타임(정수 분)",
  "settings.refReqFactsOriginalLanguageValue": "원어(코드)",
  "settings.refReqFactsCountryValue": "제작 국가",
  "settings.refReqFactsNetworkValue": "방송사 이름",
  "settings.refReqFactsStudioValue": "스튜디오 이름",
  "settings.refReqFactsContentStatusValue": "제공자의 콘텐츠 상태 문자열",
  "settings.refReqFactsReleaseDateValue":
    "소스가 보고한 그대로의 개봉일(RFC3339 또는 YYYY-MM-DD)",
  "settings.refReqFactsFirstAiredValue":
    "소스가 보고한 그대로의 첫 방영일(RFC3339 또는 YYYY-MM-DD)",
  "settings.refReqFactsReleaseAgeDaysValue":
    "개봉 또는 첫 방영 후 지난 일수(정수)",
  "settings.refReqFactsAwardCountValue":
    "기록된 수상 횟수. 없으면 확인된 0입니다",
  "settings.refReqFactsAwards":
    "타이틀이 받은 모든 상. 아래 input.facts.awards[]를 참조하세요",
  "settings.refReqFactsAwardsValue":
    "받은 상마다 하나씩. 받은 상이 없으면 확인된 빈 목록입니다. 아래 input.observations.awards.value[]를 참조하세요",
  "settings.refReqSectionAwards": "— input.facts.awards의 받은 상마다 하나씩",
  "settings.refReqSectionObsAwards":
    "— input.observations.awards.value의 받은 상마다 하나씩",
  "settings.refReqAwardName": "상 이름",
  "settings.refReqAwardId": "상의 Wikidata ID(예: Q102427)",
  "settings.refReqAwardYear": "수상 연도(알려진 경우)",
  "settings.refReqAwardRecipient":
    "수상자: 타이틀 자체 또는 타이틀로 상을 받은 인물",
  "settings.refReqAwardRecipientId": "수상자의 Wikidata ID",
  "settings.refReqAwardGivenTo":
    "타이틀이 받았으면 work, 인물이 타이틀로 받았으면 person",
  "settings.refReqFactsQualityProfileTiersValue":
    "선택한 프로필의 티어 이름(프로필 순서대로)",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "프로필이 허용하는 최대 세로 해상도(픽셀)",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "프로필이 첫 받기 후에도 계속 업그레이드하면 true",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "이미 타이틀을 보유한 라이브러리의 식별자. 없으면 빈 목록입니다",
  "settings.refReqFactsPreviousRequestCountValue":
    "모든 요청자의 이 타이틀에 대한 이전 요청 수",
  "settings.refReqFactsPreviouslyDeniedValue":
    "이전 요청 중 거부된 것이 있으면 true",
  "settings.refReqFactsPreviouslyApprovedValue":
    "이전 요청 중 승인된 것이 있으면 true",
  "settings.refReqFactsPendingRequestCountValue":
    "아직 결정을 기다리는 이 요청자의 요청 수",
  "settings.refReqFactsApprovedLast30dValue":
    "평가 시각 기준 최근 30일 동안 승인된 수",
  "settings.refReqFactsDeniedLast30dValue":
    "평가 시각 기준 최근 30일 동안 거부된 수",
  "settings.refReqFactsTotalApprovedValue":
    "지금까지 승인된 이 요청자의 요청 수",
  "settings.refReqFactsActiveLeaseCountValue":
    "대기 중인 임대를 포함해 이 요청자가 현재 임대 기간을 보유한 타이틀 수",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "요청자의 이전 요청 후 지난 일수(정수). 첫 요청이면 이유 no_previous_request와 함께 absent입니다",
  "settings.refReqFactsLibraryTitleCountValue": "대상 라이브러리의 타이틀 수",
  "settings.refReqFactsSeasonCountValue":
    "시즌 수. 영화는 이유 not_a_series와 함께 absent이고, 요청에 시리즈 형태 정보가 없으면 이유 metadata_unavailable과 함께 unknown입니다",
  "settings.refReqFactsEpisodeCountValue":
    "일반 에피소드 수. absent와 unknown은 season_count와 같습니다",
  "settings.refReqFactsAiredEpisodeCountValue":
    "요청 시점에 방영된 에피소드에 평가일 당일 또는 그 이전으로 예정된 에피소드를 더한 수",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count에서 aired_episode_count를 뺀 값. 0 아래로 내려가지 않습니다",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "평가일 이후 첫 에피소드의 YYYY-MM-DD. 예정된 에피소드가 없으면 이유 no_scheduled_episode와 함께 absent입니다",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "YYYY-MM-DD. 없으면 이유 no_theatrical_release_date, 시리즈이면 이유 not_a_movie와 함께 absent이고, 날짜를 수집하지 못했으면 이유 not_yet_collected 또는 metadata_unavailable과 함께 unknown입니다",
  "settings.refReqFactsDigitalReleaseDateValue":
    "YYYY-MM-DD. 없으면 이유 no_digital_release_date와 함께 absent이고, 그 밖에는 theatrical_release_date와 같습니다",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "YYYY-MM-DD. 없으면 이유 no_physical_release_date와 함께 absent이고, 그 밖에는 theatrical_release_date와 같습니다",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "디지털 또는 실물 출시일이 평가일 당일 또는 그 이전이면 true",
  "settings.refReqFactsDaysUntilReleaseValue":
    "알려진 가장 이른 날짜까지 남은 일수(정수). 이미 공개되었으면 이유 already_released, 알려진 날짜가 없으면 no_release_date와 함께 absent입니다",
  "settings.refReqFactsOtherRequesterCountValue":
    "서로 다른 다른 요청자 수. Scryer가 요청을 읽을 수 없으면 이유 catalog_unavailable과 함께 unknown입니다",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "다른 멤버의 요청이 아직 결정을 기다리면 true. unknown은 other_requester_count와 같습니다",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "요청자가 연결한 동기화된 시청 목록에 타이틀이 있으면 true. 연결한 시청 목록이 없으면 이유 no_watchlist_linked와 함께 absent이고, 목록을 신뢰할 수 없으면 이유 watchlist_not_synced, watchlist_stale 또는 list_store_unreadable과 함께 unknown입니다",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "시청 목록에 처음 나타난 후 지난 일수(정수). 시청 목록에 없으면 이유 not_on_a_watchlist와 함께 absent이고, 그 밖에는 on_requester_watchlist와 같습니다",
  "settings.refReqFactsListExcludedValue":
    "모든 목록용 제외 항목 또는 이 요청의 출처 목록용 제외 항목에 타이틀이 있으면 true. 읽을 수 없으면 이유 list_exclusions_unavailable과 함께 unknown입니다",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "이 요청자의 요청으로 생성된 대상 라이브러리의 타이틀 수. 셀 수 없으면 이유 requester_titles_unavailable과 함께 unknown입니다",
  "settings.refReqFactsStorageRootIdValue":
    "라이브러리의 기본 루트 또는 첫 번째 루트의 식별자. 라이브러리에 루트가 없으면 이유 storage_root_unavailable과 함께 unknown입니다",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Scryer가 최대 10분 전에 마지막으로 루트를 샘플링했을 때의 여유 바이트. 시점은 observed_at에 있습니다. 0이 아닌 unknown이며 이유는 storage_not_sampled, storage_sample_stale 또는 storage_capacity_unavailable입니다",
  "settings.refReqFactsStorageTotalBytesValue":
    "같은 샘플의 전체 바이트. unknown은 storage_available_bytes와 같습니다",
  "settings.refReqFactsStorageAvailablePercentValue":
    "같은 샘플에서 여유 바이트에 100을 곱하고 전체 바이트로 나눈 값. unknown은 storage_available_bytes와 같습니다",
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
    "아직 정의된 태그가 없습니다. 관리자가 설정 > 태그에서 정의합니다.",
  "title.bulkAddTags": "태그 추가",
  "title.bulkAddedQualityProfiles": "추가 품질 프로필",
  "title.bulkQualityProfileSkipped":
    "타이틀 {{count}}개는 변경되지 않았습니다: {{reason}}",
  "title.bulkQualityProfileSkippedOther":
    "이 변경은 해당 타이틀에 적용되지 않습니다.",
  "title.bulkRemoveTags": "태그 제거",
  "title.catalogFilters.themes": "테마",
  "title.catalogFilters.selectThemes": "테마 선택...",
  "title.catalogFilters.userTags": "태그",
  "title.catalogFilters.selectUserTags": "태그 선택...",
  "title.catalogFilters.incompleteFiles": "없음 또는 일부",
  "title.catalogFilters.onDiskFiles": "완료 또는 확인 필요",
  "title.catalogFilters.presenceMissing": "없음",
  "title.catalogFilters.presenceMissingHint": "디스크에 아무것도 없습니다.",
  "title.catalogFilters.presencePartial": "일부",
  "title.catalogFilters.presencePartialHint":
    "디스크에 일부 파일이 있고, 방영되었지만 파일이 없는 모니터링 에피소드가 있습니다. 영화는 파일이 하나이므로 일부 상태가 되지 않습니다.",
  "title.catalogFilters.presenceComplete": "완료",
  "title.catalogFilters.presenceCompleteHint":
    "모니터링 중인 모든 항목이 디스크에 있습니다. 방영된 모니터링 에피소드마다 파일이 있거나, 영화 자체 파일이 있습니다.",
  "title.catalogFilters.needsAttention": "확인 필요",
  "title.catalogFilters.needsAttentionHint":
    "스캔에 실패했거나 검토가 필요한 파일이 있어, 사용하기 전에 확인해야 합니다.",
  "settings.titleTagSeriesMovieCount": "시리즈 영화",
  "settings.lifecycleActionAddTags": "태그 추가",
  "settings.lifecycleActionRemoveTags": "태그 제거",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "삭제 대상 태그",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    '주의: 이 템플릿은 타이틀과 파일을 삭제합니다. 일주일의 유예 기간이 지난 뒤 "remove" 태그가 있는 모든 항목과 일치하므로, 타이틀에 직접 태그를 붙이는 것만으로 작동하고 일주일 안에 태그를 떼면 삭제가 취소됩니다. 먼저 설정 > 태그에서 "remove"를 정의하세요.',
  "settings.lifecycleTemplateFlagForReviewTitle": "검토 표시",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "1년보다 전에 가져온 모든 항목에 needs-review 태그를 추가하여 사람이 처리 방법을 결정할 수 있게 합니다. 아무것도 삭제하지 않습니다.",
  "mediaFile.allInfo": "정보",
  "mediaFile.noAnalysis":
    "이 파일에 대한 네이티브 분석이 아직 기록되지 않았습니다.",
  "mediaInfo.sectionFile": "파일",
  "mediaInfo.sectionVideo": "비디오",
  "mediaInfo.sectionAudio": "오디오 트랙",
  "mediaInfo.sectionSubtitles": "자막 트랙",
  "mediaInfo.sectionCaptions": "캡션 서비스",
  "mediaInfo.sectionRelease": "릴리스",
  "mediaInfo.sectionChapters": "챕터",
  "mediaInfo.sectionAttachments": "첨부 파일",
  "mediaInfo.path": "경로",
  "mediaInfo.size": "크기",
  "mediaInfo.container": "컨테이너",
  "mediaInfo.duration": "재생 시간",
  "mediaInfo.chapterCount": "챕터",
  "mediaInfo.scanStatus": "스캔 상태",
  "mediaInfo.role": "역할",
  "mediaInfo.added": "추가됨",
  "mediaInfo.originalPath": "원래 경로",
  "mediaInfo.releaseHash": "릴리스 해시",
  "mediaInfo.resolution": "해상도",
  "mediaInfo.videoCodec": "코덱",
  "mediaInfo.profile": "프로필",
  "mediaInfo.bitDepth": "비트 심도",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "프레임 속도",
  "mediaInfo.videoBitrate": "비디오 비트레이트",
  "mediaInfo.pixelFormat": "픽셀 형식",
  "mediaInfo.fieldOrder": "필드 순서",
  "mediaInfo.aspectRatio": "화면 비율",
  "mediaInfo.rotation": "회전",
  "mediaInfo.color": "색 원색 / 전달 특성 / 행렬",
  "mediaInfo.contentLight": "콘텐츠 밝기 MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "마스터링 디스플레이 휘도",
  "mediaInfo.dolbyVision": "Dolby Vision 프로필",
  "mediaInfo.sceneName": "씬 이름",
  "mediaInfo.releaseGroup": "릴리스 그룹",
  "mediaInfo.sourceType": "소스",
  "mediaInfo.parsedResolution": "파싱된 해상도",
  "mediaInfo.parsedVideoCodec": "파싱된 비디오 코덱",
  "mediaInfo.parsedAudioCodec": "파싱된 오디오 코덱",
  "mediaInfo.edition": "에디션",
  "mediaInfo.indexer": "인덱서",
  "mediaInfo.grabbedTitle": "받은 릴리스",
  "mediaInfo.grabbedAt": "받은 시각",
  "mediaInfo.acquisitionScore": "획득 점수",
  "mediaInfo.sectionReleaseListing": "릴리스 목록 정보",
  "mediaInfo.listingPublishedAt": "게시됨",
  "mediaInfo.listingAgeAtGrab": "받을 때 경과 기간",
  "mediaInfo.listingAgeDay": "{{count}}일",
  "mediaInfo.listingAgeDays": "{{count}}일",
  "mediaInfo.listingThumbsUp": "추천 수",
  "mediaInfo.listingThumbsDown": "비추천 수",
  "mediaInfo.listingPasswordProtected": "비밀번호 보호",
  "mediaInfo.listingIndexerLanguages": "인덱서 언어",
  "mediaInfo.listingCapturedAt": "수집 시각",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "언어",
  "mediaInfo.colCodec": "코덱",
  "mediaInfo.colProfile": "프로필",
  "mediaInfo.colChannels": "채널",
  "mediaInfo.colBitrate": "비트레이트",
  "mediaInfo.colSampleRate": "샘플 레이트",
  "mediaInfo.colSampleDepth": "샘플 비트 심도",
  "mediaInfo.colRoles": "역할",
  "mediaInfo.colName": "이름",
  "mediaInfo.inferredLanguageFootnote":
    "트랙에 언어 필드가 없어 트랙 이름에서 추정했습니다.",
  "mediaInfo.colForced": "강제",
  "mediaInfo.colDefault": "기본",
  "mediaInfo.colStart": "시작",
  "mediaInfo.colEnd": "끝",
  "mediaInfo.colTitle": "제목",
  "mediaInfo.colType": "유형",
  "mediaInfo.colSize": "크기",
  "mediaInfo.roleDefault": "기본",
  "mediaInfo.roleForced": "강제",
  "mediaInfo.roleOriginal": "원본",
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
    "아직 공개 목록이 없습니다. 아래 '목록 둘러보기'에서 고르거나, 그곳에서 '사용자 지정'을 선택해 목록 URL을 붙여넣으세요.",
  "lists.followed.emptyPersonal":
    "아직 개인 목록이 없습니다. 아래의 내 계정에서 목록을 팔로우하세요.",
  "lists.table.list": "목록",
  "lists.table.coverage": "보유율",
  "lists.table.mode": "모드",
  "lists.table.lastSync": "마지막 동기화",
  "lists.table.neverSynced": "아직 동기화 안 됨",
  "lists.catalog.heading": "목록 둘러보기",
  "lists.catalog.providers": "목록 제공자",
  "lists.catalog.empty": "설치된 목록 제공자가 없습니다.",
  "lists.catalog.follow": "팔로우",
  "lists.catalog.followed": "팔로우함",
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
  "lists.syncState.waiting": "동기화 대기 중",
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
  "lists.reason.mediaTypeNotIncluded":
    "이 목록은 이 종류의 타이틀을 유지하도록 설정되어 있지 않습니다.",
  "lists.reason.noRoute": "이 종류의 타이틀에 선택된 라이브러리가 없습니다.",
  "lists.reason.duplicateTarget": "이 목록의 다른 항목이 같은 타이틀입니다.",
  "lists.reason.specials": "이 목록에서는 스페셜을 유지하지 않습니다.",
  "lists.reason.filler": "필러 설정으로 제외되었습니다.",
  "lists.reason.recap": "요약 설정으로 제외되었습니다.",
  "lists.reason.rating": "평점이 최솟값보다 낮습니다.",
  "lists.reason.missingRating": "최솟값과 비교할 평점이 없습니다.",
  "lists.reason.genre": "이 목록에서 제외하는 장르나 테마가 있습니다.",
  "lists.reason.missingGenre":
    "장르를 아직 알 수 없어 장르 필터를 통과할 수 없습니다.",
  "lists.reason.adult": "이 목록에서 제외하는 성인 타이틀입니다.",
  "lists.reason.missingAdult":
    "성인 타이틀인지 아직 알 수 없어 성인 필터를 통과할 수 없습니다.",
  "lists.reason.releaseYear": "공개 연도가 범위를 벗어났습니다.",
  "lists.reason.missingReleaseYear": "공개 연도를 알 수 없습니다.",
  "lists.reason.format": "이 목록이 유지하는 형식이 아닙니다.",
  "lists.reason.language": "원어가 이 목록이 유지하는 언어가 아닙니다.",
  "lists.reason.missingLanguage": "원어를 알 수 없습니다.",
  "lists.reason.streamingService":
    "사용 중인 스트리밍 서비스 중 하나에 있습니다.",
  "lists.reason.unreleased": "아직 공개되지 않았습니다.",
  "lists.reason.missingReleaseDate": "공개일을 알 수 없습니다.",
  "lists.reason.directorCredit": "감독 크레딧이 아닙니다.",
  "lists.reason.sequelWithoutBase": "라이브러리에 없는 타이틀의 속편입니다.",
  "lists.reason.ambiguousSeriesMovie":
    "시리즈의 영화 여러 편 중 어느 것일 수도 있어 매칭하지 않았습니다.",
  "lists.reason.notPermitted":
    "목록 소유자에게 추가 또는 요청 권한이 없습니다.",
  "lists.reason.refused": "추가가 거부되었습니다.",
  "lists.reason.notFound": "추가할 때 찾을 수 없었습니다.",
  "lists.reason.actionFailed":
    "추가에 실패했습니다. 다음 동기화 때 다시 시도합니다.",
  "lists.reason.requestRejected": "요청이 거절되었습니다.",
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
  "lists.filter.ratings": "평점",
  "lists.filter.all": "모두",
  "lists.filter.any": "하나 이상",
  "lists.filter.match": "평점 최솟값 충족",
  "lists.filter.canonical": "제외 장르/테마",
  "lists.filter.searchCanonical": "장르 및 테마 검색…",
  "lists.filter.vocabularyError": "표준 장르와 테마를 사용할 수 없습니다.",
  "lists.filter.retry": "재시도",
  "lists.filter.unavailable": "사용할 수 없음: {{label}}",
  "lists.filter.unresolved": "수정 필요: {{label}}",
  "lists.filter.excludeAdult": "성인 타이틀 제외",
  "lists.filter.excludeAdultHelp":
    "성인용으로 표시된 타이틀을 제외합니다. 세부 정보를 아직 모르는 타이틀은 알게 될 때까지 제외됩니다.",
  "title.tagsCreateSelect": "“{{label}}” 만들고 선택",
  "title.tagsSearch": "태그 검색 또는 만들기…",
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
  "lists.detail.olderRuns": "이전 동기화 표시",
  "lists.detail.runCounts": "목록 {{total}} · 추가 {{added}} · 보류 {{held}}",
  "lists.unfollow.title": "{{name}} 팔로우를 해제할까요?",
  "lists.unfollow.description":
    "Scryer가 이 목록의 동기화를 중지합니다. 작품은 라이브러리에 남고, 대기 중인 요청은 요청 화면에 남습니다.",
  "lists.status.followed": "{{name}}을(를) 팔로우합니다.",
  "lists.status.updated": "{{name}}을(를) 저장했습니다.",
  "lists.status.unfollowed": "{{name}} 팔로우를 해제했습니다.",
  "lists.status.syncQueued": "{{name}} 동기화 중입니다.",
  "lists.status.syncAllQueued": "모든 목록을 동기화하는 중입니다.",
  "lists.refusal.alreadyFollowed": "이미 팔로우 중인 목록입니다.",
  "lists.refusal.sourceRequired":
    "제공자와 목록을 선택하거나 링크를 붙여 넣으세요.",
  "lists.refusal.linkNotRecognized":
    "Scryer가 팔로우할 수 있는 목록 링크가 아닙니다.",
  "lists.refusal.providerNotInstalled":
    "해당 목록 제공자가 설치되어 있지 않습니다.",
  "lists.refusal.providerUnavailable":
    "해당 목록 제공자를 지금 사용할 수 없습니다.",
  "lists.refusal.sourceNotOffered":
    "해당 제공자는 이 목록을 제공하지 않습니다.",
  "lists.refusal.chartUnavailable": "해당 차트는 더 이상 사용할 수 없습니다.",
  "lists.refusal.memberAccountOnly":
    "이 목록은 멤버 본인의 계정이 필요하므로 모두를 위해 팔로우할 수 없습니다.",
  "lists.refusal.modeNotAllowed":
    "이 종류의 목록에서는 해당 작업을 사용할 수 없습니다.",
  "lists.refusal.kindsRequired": "타이틀 종류를 하나 이상 선택하세요.",
  "lists.refusal.routeLibraryRequired":
    "모든 타이틀 종류에 라이브러리를 선택하세요.",
  "lists.refusal.routeLibraryNotFound": "선택한 라이브러리가 더 이상 없습니다.",
  "lists.exclusions.addHeading": "작품 제외",
  "lists.exclusions.titleLabel": "작품",
  "lists.exclusions.titlePlaceholder": "타이틀 검색",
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
  "lists.exclusions.bulkDeleteNoIds":
    "제거한 타이틀 중 {{count}}개는 목록에서 제외할 외부 ID가 없습니다.",
  "lists.exclusions.bulkDeleteFailed":
    "제거한 타이틀 중 {{count}}개를 목록에서 제외하지 못했습니다. 목록 페이지에서 해당 제외 항목을 추가하세요.",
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
  "settings.refLifecycleFactsListsEnabledIds":
    "아직 대상을 포함한 활성 목록(공개 또는 개인)의 식별자",
  "settings.refLifecycleFactsListsPublicCount":
    "아직 대상을 포함한 공개 목록 수",
  "settings.refLifecycleFactsListsPersonalCount":
    "아직 대상을 포함한 개인 목록 수",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "아직 대상을 포함한 목록이 처음 대상을 올린 시각",
  "settings.refLifecycleFactsListsLastSeenAt":
    "아직 대상을 포함한 목록이 마지막으로 대상을 올린 시각",
  "settings.refLifecycleFactsListsDaysOnList":
    "아직 대상을 포함한 목록이 처음 대상을 올린 후 지난 일수(정수)",
  "settings.refLifecycleFactsListsBestRank":
    "아직 대상을 포함한 목록들이 매긴 최고(가장 낮은) 순위",
  "settings.refLifecycleFactsListsOnLeave":
    "대상을 포함한 활성 목록이 대상을 뺄 때 수행하는 작업",
  "settings.refLifecycleFactsListsLeftHandled":
    "모든 목록 이탈에 이탈 시 작업이 적용되었는지 여부",
  "settings.refLifecycleFactsListsMembershipStates":
    "아직 대상을 포함한 목록에서의 대상 상태",
  "settings.refLifecycleFactsRequestOrigin": "타이틀을 생성한 요청의 출처",
  "settings.refLifecycleFactsRequestListName": "타이틀을 요청한 공개 목록",
  "settings.refLifecycleObsStatus":
    "known, absent 또는 unknown. absent는 소스가 응답했지만 값이 없다는 뜻이고, unknown은 Scryer가 알아낼 수 없었다는 뜻입니다. value를 읽기 전에 확인하세요. unknown 사실은 false, 0, 빈 문자열로 강제 변환되지 않습니다.",
  "settings.refLifecycleSectionObservations":
    "— 같은 사실의 전체 정보로, absent와 unknown을 구분하거나 이유를 읽어야 하는 규칙용입니다. 여기서 사실을 읽으면 그 사실은 자동 보류에서 제외되므로, 세 가지 값의 답을 직접 책임져야 합니다.",
  "settings.refLifecycleSectionObsFiles":
    "— input.observations.files.value의 파일마다 하나씩",
  "settings.refLifecycleObsObservedAt":
    "소스가 시각을 기록한 경우 값이 관찰된 시각",
  "settings.refLifecycleObsReason":
    "사실이 알 수 없음인 이유 또는 absent 사실에 값이 없는 이유를 설명하는 고정 기계용 코드",
  "settings.refLifecycleFactsMonitoredValue": "대상을 모니터링 중이면 true",
  "settings.refLifecycleFactsTagsValue":
    "관리자 태그 목록의 소문자 사용자 정의 태그 이름. 예약된 scryer: 설정 항목은 포함되지 않습니다",
  "settings.refLifecycleFactsQualityProfileIdValue":
    "할당된 품질 프로필의 식별자",
  "settings.refLifecycleFactsAddedAtValue": "대상이 추가된 RFC3339 타임스탬프",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "대상을 추가한 사용자의 식별자. 아무도 추가하지 않았다면 이유는 title_added_by_system입니다",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "해당 사용자의 사용자 이름. 계정이 없어졌으면 이유 user_not_found와 함께 unknown입니다",
  "settings.refLifecycleFactsRequestedValue":
    "미디어 요청 하나 이상이 대상을 생성했으면 true, 그렇지 않으면 확인된 false",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "중복을 제거한 요청자 식별자. 요청되지 않은 대상이면 빈 목록입니다",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "요청자 사용자 이름. 해당 계정 중 하나라도 없어졌으면 이유 user_not_found와 함께 unknown입니다",
  "settings.refLifecycleFactsRequestedAtValue":
    "타이틀을 생성한 가장 오래된 요청의 RFC 3339 시각. 요청으로 생성되지 않았으면 이유 title_not_requested와 함께 absent입니다",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "첫 가져오기의 RFC3339 타임스탬프",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "항상 이유 not_yet_collected와 함께 unknown입니다. Scryer가 아직 업그레이드를 기록하지 않으므로 이 값을 읽는 규칙은 보류됩니다",
  "settings.refLifecycleFactsHasFileValue":
    "디스크에 파일이 하나 이상 있으면 true",
  "settings.refLifecycleFactsFileCountValue": "디스크의 파일 수",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "해당 파일의 크기 합계(바이트)",
  "settings.refLifecycleFactsFilesValue":
    "파일마다 하나씩. 아래 input.observations.files.value[]를 참조하세요",
  "settings.refLifecycleFactsEpisodeCountValue": "범위에 포함된 에피소드 수",
  "settings.refLifecycleFactsEpisodeFileCountValue":
    "그중 파일이 있는 에피소드 수",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "그중 모니터링 중인 에피소드 수",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "그중 필러 또는 요약 정책으로 모니터링하지 않는 에피소드 수. 애니메이션이 아닌 타이틀은 항상 0입니다",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "1위는 다운로드된 최신 적격 방영 에피소드(스페셜 제외)입니다. 방영일이 같으면 시즌 및 에피소드 번호, 그다음 고정 ID 순으로 정합니다.",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "1위는 다운로드된 최신 적격 방영 에피소드(스페셜 제외)가 있는 시즌입니다. 보호된 파일도 순위를 차지합니다.",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "항상 이유 not_yet_collected와 함께 unknown입니다. 다운로드 상태를 아직 읽지 않으므로 이 값을 읽는 규칙은 보류됩니다",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "재생한 모든 사람의 식별자(정렬 및 중복 제거). 빈 목록은 아무도 재생하지 않았다는 뜻입니다. 시즌이나 쇼는 파일이 없는 에피소드를 포함해 방영된 모든 에피소드를 시청해야 집계됩니다. 향후 에피소드는 제외되며, 에피소드 기록이 없거나 방영일이 확정되지 않으면 unknown입니다. 시청 사실은 연결된 미디어 서버가 없을 때(no_media_server_connection), 연결이 한 번도 정상 동기화되지 않았을 때(signal_sync_never_succeeded), 마지막 정상 동기화가 48시간보다 오래되었을 때(signals_stale), 확인된 미디어 서버 계정을 연결한 사람이 없을 때(no_linked_participants), 연결된 계정은 있지만 아직 동기화로 읽지 않았을 때(participants_not_yet_swept), 재생을 Scryer 사용자에게 귀속할 수 없을 때(signal_identity_missing) unknown입니다.",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "watched_by_user_ids의 사용자 이름(같은 순서). 해당 ID가 unknown이면 unknown이고, 그 계정 중 하나라도 없어졌으면 이유 user_not_found와 함께 unknown입니다",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "watched_by_user_ids의 사용자마다 하나씩(같은 순서)이며, 관찰된 모든 미디어 서버를 합산합니다. watched_by_usernames가 unknown이면 unknown입니다",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "가장 최근 재생의 RFC3339 타임스탬프. 아무도 재생하지 않았으면 이유 never_watched와 함께 absent이고, 재생 시각이 기록되지 않았으면 이유 play_time_missing과 함께 unknown입니다",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "요청자 중 한 명 이상이 재생했으면 true. 방영된 에피소드가 없는 시즌이나 쇼는 확인된 false입니다. 아무도 요청하지 않았으면 이유 title_not_requested와 함께 absent이고, 요청자에게 연결된 미디어 서버 계정이 없으면 requester_not_linked, 요청자의 연결된 계정을 아직 동기화로 읽지 않았으면 requester_not_yet_swept 이유와 함께 unknown입니다",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "모든 요청자가 재생했으면 true. 방영된 에피소드가 없는 시즌이나 쇼는 확인된 false입니다. 아무도 요청하지 않았으면 이유 title_not_requested와 함께 absent이고, 요청자에게 연결된 미디어 서버 계정이 없으면 requester_not_linked, 요청자의 연결된 계정을 아직 동기화로 읽지 않았으면 requester_not_yet_swept 이유와 함께 unknown입니다",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "대상에 요청 임대가 기록된 적이 없으면 none, 임대가 첫 가져오기를 기다리고 있으면 dormant, 임대가 진행 중이면 active, 모든 임대가 끝나면 expired입니다. 해제되거나 전환된 임대는 소진된 것이 아니라 철회된 것이므로 상태를 expired로 만들지 않습니다. 만료는 평가 시각을 기준으로 측정하므로, 기간이 끝나는 순간 임대는 만료로 읽힙니다.",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "유효한 임대 중 가장 늦은 만료의 RFC3339 타임스탬프. 대상을 보유한 임대가 없으면 이유 no_live_lease와 함께 absent입니다",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "대기 중인 임대를 포함해 아직 대상을 보유한 임대 수",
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
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "정렬된 목록 식별자. 목록 이름은 포함하지 않습니다",
  "settings.refLifecycleFactsListsPublicCountValue":
    "활성 또는 일시 중지된 공개 목록 수",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "활성 또는 일시 중지된 개인 목록 수",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "RFC3339 타임스탬프. 대상을 포함한 목록이 없으면 이유 not_on_a_list와 함께 absent입니다",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "RFC3339 타임스탬프. 대상을 포함한 목록이 없으면 이유 not_on_a_list와 함께 absent입니다",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "평가 시각까지의 일수(정수). 대상을 포함한 목록이 없으면 이유 not_on_a_list와 함께 absent입니다",
  "settings.refLifecycleFactsListsBestRankValue":
    "순위 번호. 대상을 포함한 목록 중 순위를 매긴 목록이 없으면 이유 no_list_rank와 함께 absent입니다",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "keep, log, unmonitor, tag 중 정렬된 값",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "모든 이탈이 처리되면 true. 대상을 뺀 목록이 없으면 이유 no_list_left와 함께 absent입니다",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "in_library, added, requested, held 같은 정렬된 상태",
  "settings.refLifecycleFactsRequestOriginValue":
    "manual, public_list, personal_list 중 하나. 요청으로 타이틀이 생성되지 않았으면 이유 title_not_requested와 함께 absent입니다",
  "settings.refLifecycleFactsRequestListNameValue":
    "해당 공개 목록의 이름. 수동 요청과 개인 목록 요청은 개인 목록 이름을 밝히지 않으므로 이유 no_public_request_list와 함께 absent입니다",
  "settings.refLifecycleSectionFiles": "— input.facts.files의 파일마다 하나씩",
  "settings.refLifecycleFileSizeBytes": "파일 크기(바이트)",
  "settings.refLifecycleFileQuality": "파일의 감지된 품질(예: 2160P, 1080P)",
  "settings.refLifecycleFileVideoCodec": "파일의 비디오 코덱(예: H.265, H.264)",
  "settings.refLifecycleFileIs3d":
    "미디어 메타데이터에 3D 영상이 선언되어 있으면 true. false는 아직 분석하지 않은 파일을 포함해 감지되지 않았다는 뜻입니다.",
  "settings.refLifecycleFileVideoWidth": "비디오 너비(픽셀)",
  "settings.refLifecycleFileVideoHeight": "비디오 높이(픽셀)",
  "settings.refLifecycleFactsRuntimeMinutes":
    "메타데이터 제공자가 제공한 러닝타임(분)",
  "settings.refLifecycleFactsOriginalLanguage": "타이틀의 원어",
  "settings.refLifecycleFactsSeriesStatus":
    "메타데이터 제공자가 제공한 쇼의 상태(예: 방영 중, 종영)",
  "settings.refLifecycleFactsFirstAired": "쇼의 첫 방영일(YYYY-MM-DD)",
  "settings.refLifecycleFactsNetwork": "쇼를 방영하는 방송사",
  "settings.refLifecycleFactsStudio": "타이틀을 제작한 스튜디오",
  "settings.refLifecycleFactsCountry": "제작 국가",
  "settings.refLifecycleFactsPopularity": "메타데이터 제공자의 인기도 점수",
  "settings.refLifecycleFactsReleaseDate": "영화의 개봉일(YYYY-MM-DD)",
  "settings.refLifecycleFactsDaysSinceAdded":
    "대상이 추가된 후 지난 일수(정수)",
  "settings.refLifecycleFactsMaxVideoHeight":
    "대상 파일 중 가장 높은 비디오 스트림의 높이(픽셀)",
  "settings.refLifecycleFactsSeasonCount": "스페셜을 제외한 쇼의 시즌 수",
  "settings.refLifecycleFactsAiredEpisodeCount": "방영된 쇼의 일반 에피소드 수",
  "settings.refLifecycleFactsUnairedEpisodeCount":
    "아직 방영되지 않은 쇼의 일반 에피소드 수",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "파일이 없는 방영된 모니터링 에피소드 수",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "방영된 에피소드 중 파일이 있는 에피소드 비율(%)",
  "settings.refLifecycleFactsLatestSeasonNumber": "쇼의 최신 시즌 번호",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "쇼에서 가장 최근에 방영된 에피소드의 방영일(YYYY-MM-DD)",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "쇼의 다음 예정 에피소드 방영일(YYYY-MM-DD)",
  "settings.refLifecycleFactsGenres": "타이틀에 저장된 메타데이터의 장르 이름",
  "settings.refLifecycleFactsRating": "타이틀에 저장된 평점 요약",
  "settings.refLifecycleFactsRatings": "평점 요약의 근거가 되는 모든 외부 평점",
  "settings.refLifecycleFactsPlayCountTotal":
    "활성화된 모든 미디어 서버의 모든 계정이 대상을 재생한 횟수 합계. 특정 사용자를 밝히지 않습니다",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "시청 목록에 타이틀을 담은 사용자",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "시청 목록에 타이틀을 담은 사용자의 사용자 이름",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "시청 목록에 타이틀을 담은 사용자가 있는지 여부",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "타이틀 요청자 중 한 명의 시청 목록에 타이틀이 있는지 여부",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Scryer가 시청 목록에서 타이틀을 처음 본 시각",
  "settings.refLifecycleFactsWatchlistOrigins":
    "현재 타이틀을 시청 목록에 담고 있는 제공자",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "Jellyfin 또는 Emby에서 대상을 즐겨찾기로 표시한 사용자",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "Jellyfin 또는 Emby에서 대상을 즐겨찾기로 표시한 사용자의 사용자 이름",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "Jellyfin 또는 Emby에서 대상을 즐겨찾기로 표시한 사용자가 있는지 여부",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "타이틀 요청자 중 한 명이 Jellyfin 또는 Emby에서 대상을 즐겨찾기로 표시했는지 여부",
  "settings.refLifecycleFactsSeasonProgress":
    "범위 안의 시즌마다 하나씩, 시청자가 어디까지 봤는지 담습니다. 스페셜은 제외됩니다",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "타이틀 요청자 중 한 명이 재생했거나 지금 재생 중인 가장 먼 에피소드의 시즌",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "타이틀 요청자 중 한 명이 재생했거나 지금 재생 중인 가장 먼 에피소드의 시즌 내 번호",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "가장 먼 시즌의 방영된 에피소드 중 요청자가 재생한 비율(0~100). 방영 여부를 알 수 없는 에피소드가 시즌에 있으면 알 수 없음입니다",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "요청자가 가장 최근에 재생했거나 재생 중인 에피소드의 시즌",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "요청자가 가장 최근에 재생했거나 재생 중인 에피소드의 시즌 내 번호",
  "settings.refLifecycleFactsWatchProgressByUser":
    "범위 안의 에피소드를 재생한 연결된 사용자마다 하나씩, 어디까지 봤는지 담습니다",
  "settings.refLifecycleFileAudioCodec": "파일 주 오디오 스트림의 오디오 코덱",
  "settings.refLifecycleFileAudioChannels": "오디오 채널 수",
  "settings.refLifecycleFileAudioBitrateKbps": "오디오 비트레이트(kbps)",
  "settings.refLifecycleFileVideoBitrateKbps": "비디오 비트레이트(kbps)",
  "settings.refLifecycleFileVideoBitDepth": "비디오 비트 심도",
  "settings.refLifecycleFileVideoHdrFormat":
    "비디오의 HDR 형식(예: HDR10, Dolby Vision)",
  "settings.refLifecycleSectionRatings":
    "— input.facts.ratings의 외부 평점마다 하나씩",
  "settings.refLifecycleSectionObsRatings":
    "— input.observations.ratings.value의 외부 평점마다 하나씩",
  "settings.refLifecycleSectionWatchedByUsers":
    "— input.facts.watched_by_users의 시청자마다 하나씩",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— input.observations.watched_by_users.value의 시청자마다 하나씩",
  "settings.refLifecycleWatcherUserId": "Scryer 사용자의 ID입니다.",
  "settings.refLifecycleWatcherUsername": "Scryer 사용자의 사용자 이름",
  "settings.refLifecycleWatcherLastPlayedAt":
    "대상을 마지막으로 재생한 시각. 재생 중 하나라도 시각이 없으면 null입니다",
  "settings.refLifecycleWatcherPlayCount":
    "미디어 서버 전체에서 합산한 대상 재생 횟수",
  "settings.refLifecycleSectionSeasonProgress":
    "— input.facts.season_progress의 시즌마다 하나씩",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— input.observations.season_progress.value의 시즌마다 하나씩",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— input.facts.watch_progress_by_user의 시청자마다 하나씩",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— input.observations.watch_progress_by_user.value의 시청자마다 하나씩",
  "settings.refLifecycleSeasonProgressSeasonNumber": "시즌 번호",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "시즌에서 방영된 에피소드 수. 방영 여부를 알 수 없는 에피소드가 있으면 null입니다",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "요청자 한 명이 재생한 시즌의 방영 에피소드 최대 수. 요청한 사람이 없거나 방영 수가 null이면 null입니다",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "요청자 한 명이 재생했거나 지금 재생 중인 시즌의 가장 높은 에피소드(방영일 무관). 없으면 null입니다",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "연결된 사용자 누구든 재생한 시즌의 방영 에피소드 수. 방영 수가 null이면 null입니다",
  "settings.refLifecycleWatchProgressUserId": "Scryer 사용자의 ID입니다.",
  "settings.refLifecycleWatchProgressUsername": "Scryer 사용자의 사용자 이름",
  "settings.refLifecycleWatchProgressIsRequester":
    "사용자가 타이틀을 요청했는지 여부",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "사용자가 재생한 범위 안의 에피소드 수(방영 여부 무관)",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "사용자가 재생했거나 지금 재생 중인 가장 먼 에피소드의 시즌",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "사용자가 재생했거나 지금 재생 중인 가장 먼 에피소드의 시즌 내 번호",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "사용자가 가장 최근에 재생한 에피소드(지금 재생 중인 에피소드 포함)의 시즌. 재생 중 하나라도 시각이 없으면 null입니다",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "사용자가 가장 최근에 재생한 에피소드(지금 재생 중인 에피소드 포함)의 번호. 재생 중 하나라도 시각이 없으면 null입니다",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "사용자가 범위 안의 에피소드를 마지막으로 재생했거나 재생 중인 것이 마지막으로 확인된 시각. 재생 중 하나라도 시각이 없으면 null입니다",
  "settings.refLifecycleRatingSource": "평점 출처",
  "settings.refLifecycleRatingValue":
    "출처 자체 척도의 평점(출처가 제공하는 경우)",
  "settings.refLifecycleRatingNormalized":
    "출처 간 비교할 수 있는 Scryer 공통 척도의 평점",
  "settings.refLifecycleRatingVotes":
    "평점의 근거가 된 투표 수(출처가 제공하는 경우)",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "러닝타임(분). 메타데이터 제공자가 값을 주지 않으면 absent입니다",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "원어. 메타데이터 제공자가 값을 주지 않으면 absent입니다",
  "settings.refLifecycleFactsSeriesStatusValue":
    "제공자가 준 쇼 상태. 영화이거나 제공자가 값을 주지 않으면 absent입니다",
  "settings.refLifecycleFactsFirstAiredValue":
    "첫 방영일(YYYY-MM-DD). 타임스탬프가 아닌 날짜입니다. 영화이거나 제공자가 값을 주지 않으면 absent입니다",
  "settings.refLifecycleFactsNetworkValue":
    "방송사 이름. 제공자가 값을 주지 않으면 absent입니다",
  "settings.refLifecycleFactsStudioValue":
    "스튜디오 이름. 제공자가 값을 주지 않으면 absent입니다",
  "settings.refLifecycleFactsCountryValue":
    "제작 국가. 제공자가 값을 주지 않으면 absent입니다",
  "settings.refLifecycleFactsPopularityValue":
    "인기도 점수. 제공자가 값을 주지 않으면 absent입니다",
  "settings.refLifecycleFactsReleaseDateValue":
    "개봉일(YYYY-MM-DD): Scryer가 아는 영화의 가장 이른 개봉일로, 종류와 시장을 가리지 않습니다. 쇼이거나 가져온 개봉일에 날짜가 없으면 absent이고, 영화에 날짜가 없고 개봉일을 아직 가져오지 않았으면 이유 not_yet_collected와 함께 unknown입니다",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "평가 시각 기준으로 대상이 추가된 후 지난 일수(정수)",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "파일 중 가장 높은 비디오 스트림의 높이(픽셀). 높이를 보고하는 파일이 없으면 absent입니다. 스캔에 실패했거나 검토가 필요한 파일을 포함해 타이틀의 모든 파일 스캔이 완료될 때까지 이유 not_yet_collected와 함께 unknown입니다",
  "settings.refLifecycleFactsSeasonCountValue":
    "대상과 관계없이 쇼 전체 에피소드 목록의 시즌 수(스페셜 제외). 영화는 absent이고, 에피소드 저장소를 읽을 수 없으면 이유 episode_store_unreadable, 쇼에 저장된 일반 에피소드가 아직 없으면 이유 episode_list_empty와 함께 unknown입니다",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "방영일이 평가일 당일 또는 그 이전인 일반 에피소드 수. 방영일이 없는 에피소드는 방영되지 않은 것으로 칩니다. 영화는 absent이고, 에피소드 저장소를 읽을 수 없으면 이유 episode_store_unreadable, 쇼에 저장된 일반 에피소드가 아직 없으면 이유 episode_list_empty와 함께 unknown입니다",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "방영일이 없거나 평가일 이후인 일반 에피소드 수. 영화는 absent이고, 에피소드 저장소를 읽을 수 없으면 이유 episode_store_unreadable, 쇼에 저장된 일반 에피소드가 아직 없으면 이유 episode_list_empty와 함께 unknown입니다",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "방영되었고 모니터링 중이며 파일이 없는 일반 에피소드 수. 영화는 absent이고, 에피소드 저장소를 읽을 수 없으면 이유 episode_store_unreadable, 쇼에 저장된 일반 에피소드가 아직 없으면 이유 episode_list_empty와 함께 unknown입니다",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "방영된 에피소드 중 파일이 있는 에피소드의 백분율. 방영된 것이 없으면 이유 no_aired_episode와 함께 absent이고, 에피소드 저장소를 읽을 수 없으면 이유 episode_store_unreadable, 쇼에 저장된 일반 에피소드가 아직 없으면 이유 episode_list_empty와 함께 unknown입니다",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "가장 높은 일반 시즌 번호. 영화이거나 시즌이 없는 쇼는 absent이고, 에피소드 저장소를 읽을 수 없으면 이유 episode_store_unreadable, 쇼에 저장된 일반 에피소드가 아직 없으면 이유 episode_list_empty와 함께 unknown입니다",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "가장 최근에 방영된 일반 에피소드의 방영일(YYYY-MM-DD). 방영된 것이 없으면 이유 no_aired_episode와 함께 absent이고, 에피소드 저장소를 읽을 수 없으면 이유 episode_store_unreadable, 쇼에 저장된 일반 에피소드가 아직 없으면 이유 episode_list_empty와 함께 unknown입니다",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "평가일 이후 가장 이른 방영일(YYYY-MM-DD). 예정된 에피소드가 없으면 이유 no_scheduled_episode와 함께 absent이고, 에피소드 저장소를 읽을 수 없으면 이유 episode_store_unreadable, 쇼에 저장된 일반 에피소드가 아직 없으면 이유 episode_list_empty와 함께 unknown입니다",
  "settings.refLifecycleFactsGenresValue":
    "장르 이름. 저장된 메타데이터를 읽을 수 없으면 이유 metadata_unreadable과 함께 unknown입니다",
  "settings.refLifecycleFactsRatingValue":
    "평점 요약. 타이틀을 평가한 출처가 없으면 absent이고, 평점 저장소를 읽을 수 없으면 이유 metadata_unreadable과 함께 unknown입니다",
  "settings.refLifecycleFactsRatingsValue":
    "외부 평점마다 하나씩. 평점 저장소를 읽을 수 없으면 이유 metadata_unreadable과 함께 unknown입니다",
  "settings.refLifecycleFactsAgeRating":
    "타이틀에 저장된 콘텐츠 등급의 최소 연령",
  "settings.refLifecycleFactsCertifications":
    "타이틀에 저장된 콘텐츠 등급의 모든 등급 인증. 아래 input.facts.certifications[]를 참조하세요",
  "settings.refLifecycleFactsCertificationLabel":
    "미국 등급 레이블(예: G, PG, PG-13, R)",
  "settings.refLifecycleFactsCertificationRank":
    "해당 레이블을 낮은 순으로 매긴 숫자로, 규칙이 레이블을 나열하는 대신 비교할 수 있게 합니다",
  "settings.refLifecycleFactsAwardCount":
    "저장된 메타데이터 기준 타이틀의 수상 횟수",
  "settings.refLifecycleFactsAwards":
    "타이틀이 받은 모든 상. 아래 input.facts.awards[]를 참조하세요",
  "settings.refLifecycleFactsAgeRatingValue":
    "저장된 콘텐츠 등급이 제시하는 최소 연령(미국 등급 우선). 연령을 제시하는 등급이 없으면 이유 no_age_rating과 함께 absent이고, Scryer가 메타데이터 보관을 시작한 뒤 또는 재매칭 뒤에 타이틀의 메타데이터가 저장될 때까지는 이유 metadata_not_stored, 저장소를 읽을 수 없으면 이유 metadata_unreadable과 함께 unknown입니다",
  "settings.refLifecycleFactsCertificationsValue":
    "등급 인증마다 하나씩. 없으면 이유 no_certifications와 함께 absent이고, Scryer가 메타데이터 보관을 시작한 뒤 또는 재매칭 뒤에 타이틀의 메타데이터가 저장될 때까지는 이유 metadata_not_stored, 저장소를 읽을 수 없으면 이유 metadata_unreadable과 함께 unknown입니다",
  "settings.refLifecycleFactsCertificationLabelValue":
    "미국 등급 레이블. 없으면 이유 no_us_certification과 함께 absent이고, Scryer가 메타데이터 보관을 시작한 뒤 또는 재매칭 뒤에 타이틀의 메타데이터가 저장될 때까지는 이유 metadata_not_stored, 저장소를 읽을 수 없으면 이유 metadata_unreadable과 함께 unknown입니다",
  "settings.refLifecycleFactsCertificationRankValue":
    "해당 레이블을 낮은 순으로 매긴 숫자. 미국 레이블이 없으면 이유 no_us_certification, Scryer가 순위를 매기지 않는 레이블이면 unrankable_certification과 함께 absent이고, Scryer가 메타데이터 보관을 시작한 뒤 또는 재매칭 뒤에 타이틀의 메타데이터가 저장될 때까지는 이유 metadata_not_stored, 저장소를 읽을 수 없으면 이유 metadata_unreadable과 함께 unknown입니다",
  "settings.refLifecycleFactsAwardCountValue":
    "수상 횟수. 받은 상이 없으면 확인된 0이고, Scryer가 메타데이터 보관을 시작한 뒤 또는 재매칭 뒤에 타이틀의 메타데이터가 저장될 때까지는 이유 metadata_not_stored, 저장소를 읽을 수 없으면 이유 metadata_unreadable과 함께 unknown입니다",
  "settings.refLifecycleFactsAwardsValue":
    "받은 상마다 하나씩. 받은 상이 없으면 확인된 빈 목록이고, Scryer가 메타데이터 보관을 시작한 뒤 또는 재매칭 뒤에 타이틀의 메타데이터가 저장될 때까지는 이유 metadata_not_stored, 저장소를 읽을 수 없으면 이유 metadata_unreadable과 함께 unknown입니다",
  "settings.refLifecycleSectionCertifications":
    "— input.facts.certifications의 등급 인증마다 하나씩",
  "settings.refLifecycleSectionObsCertifications":
    "— input.observations.certifications.value의 등급 인증마다 하나씩",
  "settings.refLifecycleSectionAwards":
    "— input.facts.awards의 받은 상마다 하나씩",
  "settings.refLifecycleSectionObsAwards":
    "— input.observations.awards.value의 받은 상마다 하나씩",
  "settings.refLifecycleCertCountry": "등급 인증을 발급한 국가",
  "settings.refLifecycleCertValue": "등급 인증 자체(예: PG-13)",
  "settings.refLifecycleCertSource": "등급 인증의 출처",
  "settings.refLifecycleAwardName": "상 이름",
  "settings.refLifecycleAwardId": "상의 Wikidata ID(예: Q102427)",
  "settings.refLifecycleAwardYear": "수상 연도(알려진 경우)",
  "settings.refLifecycleAwardRecipient":
    "수상자: 타이틀 자체 또는 타이틀로 상을 받은 인물",
  "settings.refLifecycleAwardRecipientId": "수상자의 Wikidata ID",
  "settings.refLifecycleAwardGivenTo":
    "타이틀이 받았으면 work, 인물이 타이틀로 받았으면 person",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "Scryer 사용자와의 연결 여부와 관계없이, 활성화된 모든 미디어 서버의 모든 계정의 재생 횟수 합계. 모든 계정을 최근에 읽을 때까지 이유 audience_not_read와 함께 unknown이며, 시청 사실이 unknown일 때는 일반적인 시청 사실 이유와 함께 unknown입니다.",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "시청 목록에 타이틀을 담은 사용자의 ID. 시청 목록은 사용자 본인의 활성화되고 로그인된 Plex, Trakt, TMDb 또는 MDBList 시청 목록, Simkl 또는 MyAnimeList 볼 예정 목록, AniList 계획 목록입니다. 한 번도 동기화되지 않았거나, 마지막 동기화가 실패했거나, 꺼져 있거나, 동기화하지 않도록 설정되었거나, 계정을 잃은 시청 목록이 있으면 이유 watchlist_not_synced, 최근에 동기화되지 않은 시청 목록이 있으면 이유 watchlist_stale과 함께 unknown입니다.",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "시청 목록에 타이틀을 담은 사용자의 사용자 이름. 그중 한 명이 더 이상 없으면 이유 user_not_found와 함께, 최근에 동기화되지 않은 시청 목록이 있으면 이유 watchlist_not_synced 또는 watchlist_stale과 함께 unknown입니다",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "사용자 중 누군가의 시청 목록에 타이틀이 있으면 true. 최근에 동기화되지 않은 시청 목록이 있으면 이유 watchlist_not_synced 또는 watchlist_stale과 함께 unknown입니다",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "요청자의 시청 목록에 타이틀이 있으면 true. 아무도 요청하지 않았으면 이유 title_not_requested와 함께 absent이고, 최근에 동기화되지 않은 시청 목록이 있으면 이유 watchlist_not_synced 또는 watchlist_stale과 함께 unknown입니다",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "Scryer가 시청 목록에서 타이틀을 처음 본 RFC3339 타임스탬프. 타이틀을 담은 시청 목록이 없으면 이유 not_on_a_watchlist와 함께 absent이고, 최근에 동기화되지 않은 시청 목록이 있으면 이유 watchlist_not_synced 또는 watchlist_stale과 함께 unknown입니다",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "현재 타이틀을 시청 목록에 담고 있는 제공자. 최근에 동기화되지 않은 시청 목록이 있으면 이유 watchlist_not_synced 또는 watchlist_stale과 함께 unknown입니다",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "활성화된 Jellyfin 또는 Emby 서버에서 대상을 즐겨찾기로 표시한 사용자의 ID. 타이틀은 자신에 대한 모든 즐겨찾기를 셉니다. 시리즈나 시즌 즐겨찾기는 시리즈의 모든 시즌과 에피소드에 적용되고, 에피소드 즐겨찾기는 해당 에피소드와 그 시즌, 시리즈에 적용됩니다. Scryer는 Plex 즐겨찾기를 읽을 수 없습니다. 활성화된 서버가 모두 Plex이면 이유 favorites_unsupported, 연결된 사용자를 Plex로만 볼 수 있으면 이유 favorite_member_unobservable과 함께 unknown입니다. 연결된 사용자의 즐겨찾기를 최근에 완전히 읽지 않았으면 이유 favorites_member_not_read, 저장된 즐겨찾기를 읽을 수 없으면 이유 favorites_unreadable과 함께 unknown입니다. 업그레이드 후에는 첫 동기화가 즐겨찾기를 읽을 때까지 즐겨찾기 사실이 unknown으로 유지됩니다.",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "대상을 즐겨찾기로 표시한 사용자의 사용자 이름으로, favorited_by_user_ids와 같은 방식으로 셉니다. 그중 한 명이 더 이상 없으면 이유 user_not_found와 함께, 그 밖에는 favorited_by_user_ids와 같은 이유로 unknown입니다.",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "Jellyfin 또는 Emby에서 읽은 즐겨찾기가 대상에 적용되면 true이며, favorited_by_user_ids와 같은 방식으로 세고 계정이 Scryer 사용자와 연결되었는지는 따지지 않습니다. 활성화된 모든 Jellyfin 및 Emby 서버의 모든 계정 즐겨찾기를 최근에 완전히 읽었는데 대상에 적용되는 것이 없으면 false입니다. 해당 서버의 일부 계정을 최근에 완전히 읽지 않았으면 이유 audience_favorites_not_read, Plex 서버가 활성화되어 있으면 Plex 계정에 Scryer가 읽을 수 없는 즐겨찾기가 있을 수 있으므로 이유 audience_favorites_unsupported와 함께 unknown이며, favorited_by_user_ids와 마찬가지로 이유 favorites_unsupported, favorite_member_unobservable 또는 favorites_unreadable과 함께 unknown일 수 있습니다.",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "요청자가 대상을 즐겨찾기로 표시했으면 true이며, favorited_by_user_ids와 같은 방식으로 셉니다. 아무도 요청하지 않았으면 이유 title_not_requested와 함께 absent이고, 요청자에게 연결된 미디어 서버 계정이 없으면 이유 requester_not_linked, 요청자의 즐겨찾기를 최근에 완전히 읽지 않았으면 이유 favorites_member_not_read와 함께 unknown이며, favorited_by_user_ids와 마찬가지로 이유 favorites_unsupported, favorite_member_unobservable 또는 favorites_unreadable과 함께 unknown일 수 있습니다.",
  "settings.refLifecycleFactsSeasonProgressValue":
    "범위 안의 시즌마다 하나씩, 시즌 번호 순입니다. 재생한 에피소드는 방영일과 관계없이 시청자가 어디까지 봤는지에 반영됩니다. 방영 여부를 알 수 없는 에피소드가 있는 시즌은 방영 및 시청 수가 null입니다. 요청자 수치는 가장 많이 본 요청자 한 명의 것이며, 요청한 사람이 없으면 null입니다. 요청자를 관찰할 수 없으면 이유 requester_not_linked 또는 requester_not_yet_swept와 함께 unknown입니다. 시청 신호가 불완전하거나 오래되었거나, 재생된 항목에 연결된 사용자가 없으면 unknown이며, 영화는 이유 not_a_series와 함께 absent입니다.",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "요청자 누구든 재생했거나 지금 재생 중인 가장 높은 시즌과 에피소드. 이전 에피소드를 다시 봐도 낮아지지 않습니다. 아무도 타이틀을 요청하지 않았으면 이유 title_not_requested, 범위 안의 에피소드를 재생했거나 재생 중인 요청자가 없으면 이유 never_watched와 함께 absent이고, 요청자를 관찰할 수 없으면 이유 requester_not_linked 또는 requester_not_yet_swept와 함께 unknown입니다. 시청 신호가 불완전하거나 오래되었거나, 재생된 항목에 연결된 사용자가 없으면 unknown이며, 영화는 이유 not_a_series와 함께 absent입니다.",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "requester_furthest_season_number의 가장 먼 에피소드의 시즌 내 번호. 아무도 타이틀을 요청하지 않았으면 이유 title_not_requested, 범위 안의 에피소드를 재생했거나 재생 중인 요청자가 없으면 이유 never_watched와 함께 absent이고, 요청자를 관찰할 수 없으면 이유 requester_not_linked 또는 requester_not_yet_swept와 함께 unknown입니다. 시청 신호가 불완전하거나 오래되었거나, 재생된 항목에 연결된 사용자가 없으면 unknown이며, 영화는 이유 not_a_series와 함께 absent입니다.",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "가장 먼 시즌의 방영된 에피소드 중 그 시즌의 요청자가 재생한 에피소드를 시즌 방영 에피소드 대비 백분율로 나타낸 값. 지금 재생 중인 에피소드는 가장 먼 시즌을 옮기지만, 동기화가 재생을 기록한 뒤에야 재생한 것으로 셉니다. 그 시즌에 방영 여부를 알 수 없는 에피소드가 있으면 이유 episode_air_date_unresolved와 함께 unknown입니다. 아무도 타이틀을 요청하지 않았으면 이유 title_not_requested, 범위 안의 에피소드를 재생했거나 재생 중인 요청자가 없으면 이유 never_watched와 함께 absent이고, 요청자를 관찰할 수 없으면 이유 requester_not_linked 또는 requester_not_yet_swept와 함께 unknown입니다. 시청 신호가 불완전하거나 오래되었거나, 재생된 항목에 연결된 사용자가 없으면 unknown이며, 영화는 이유 not_a_series와 함께 absent입니다.",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "요청자가 가장 최근에 재생한 에피소드(지금 재생 중인 에피소드 포함)의 시즌. 재생 중 하나라도 시각이 없으면 이유 episode_play_time_missing과 함께 unknown입니다. 아무도 타이틀을 요청하지 않았으면 이유 title_not_requested, 범위 안의 에피소드를 재생했거나 재생 중인 요청자가 없으면 이유 never_watched와 함께 absent이고, 요청자를 관찰할 수 없으면 이유 requester_not_linked 또는 requester_not_yet_swept와 함께 unknown입니다. 시청 신호가 불완전하거나 오래되었거나, 재생된 항목에 연결된 사용자가 없으면 unknown이며, 영화는 이유 not_a_series와 함께 absent입니다.",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "요청자가 가장 최근에 재생한 에피소드(지금 재생 중인 에피소드 포함)의 시즌 내 번호. 재생 중 하나라도 시각이 없으면 이유 episode_play_time_missing과 함께 unknown입니다. 아무도 타이틀을 요청하지 않았으면 이유 title_not_requested, 범위 안의 에피소드를 재생했거나 재생 중인 요청자가 없으면 이유 never_watched와 함께 absent이고, 요청자를 관찰할 수 없으면 이유 requester_not_linked 또는 requester_not_yet_swept와 함께 unknown입니다. 시청 신호가 불완전하거나 오래되었거나, 재생된 항목에 연결된 사용자가 없으면 unknown이며, 영화는 이유 not_a_series와 함께 absent입니다.",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "범위 안의 에피소드를 재생한 연결된 사용자마다 하나씩, 사용자 ID 순입니다. 그중 한 명이 더 이상 없으면 이유 user_not_found와 함께 unknown입니다. 시청 신호가 불완전하거나 오래되었거나, 재생된 항목에 연결된 사용자가 없으면 unknown이며, 영화는 이유 not_a_series와 함께 absent입니다.",
  "settings.refLifecycleFileAudioLanguages": "파일에 있는 오디오 언어",
  "settings.refLifecycleFileSubtitleLanguages": "파일에 있는 자막 언어",
  "settings.refLifecycleFileAddedAt": "파일이 추가된 RFC3339 타임스탬프",
  "settings.refLifecycleFactsSeriesMovies":
    "이 쇼의 타임라인에 연결된 영화로, 각각 자체 태그를 가집니다. 쇼에만 있습니다. 영화 대상에는 키 자체가 없고, 연결된 영화가 없는 쇼에는 확인된 빈 값입니다. add_tags와 remove_tags는 여기에 쓰지 않으며 대상 타이틀에 작용합니다.",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "연결된 영화마다 하나씩. 아래 input.observations.series_movies.value[]를 참조하세요",
  "settings.refLifecycleSectionSeriesMovies":
    "— input.facts.series_movies의 연결된 영화마다 하나씩",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— input.observations.series_movies.value의 연결된 영화마다 하나씩",
  "settings.refLifecycleSeriesMovieLinkId": "시리즈 영화 연결의 식별자",
  "settings.refLifecycleSeriesMovieName": "연결된 영화의 제목",
  "settings.refLifecycleSeriesMovieYear":
    "연결된 영화의 공개 연도(알려진 경우)",
  "settings.refLifecycleSeriesMovieMonitored":
    "이 연결된 영화의 획득이 활성화되어 있는지 여부",
  "settings.refLifecycleSeriesMovieHasFile":
    "이 연결된 영화에 디스크 파일이 있는지 여부",
  "settings.refLifecycleSeriesMovieTags":
    "이 연결된 영화의 사용자 정의 태그로, 타이틀 태그와 같은 태그 목록에서 가져옵니다. 시리즈 영화는 자체 태그를 가지며 쇼의 태그를 상속하지 않습니다.",
  "settings.ruleBuilderModeLabel": "편집기",
  "settings.ruleBuilderModeSimple": "간단",
  "settings.ruleBuilderUnavailable":
    "이 규칙의 소스는 직접 편집되었거나 간단 빌더에서 만든 것이 아니므로 Rego로만 편집할 수 있습니다.",
  "settings.ruleBuilderEditAsRego": "Rego로 편집",
  "settings.ruleBuilderEditAsRegoTitle": "이 규칙을 Rego로 편집할까요?",
  "settings.ruleBuilderEditAsRegoIntro":
    "코드를 편집하면 고급 규칙으로 유지되어야 하며, 저장한 후에도 간단 모드에서 다시 열 수 없습니다.",
  "settings.ruleBuilderIncomplete":
    "완료되지 않은 선택이 있습니다. 빌더에 표시된 항목을 수정한 다음 저장하세요.",
  "settings.ruleBuilderConditions": "조건",
  "settings.ruleBuilderJoinAll": "모든 조건 일치",
  "settings.ruleBuilderJoinAny": "하나 이상의 조건 일치",
  "settings.ruleBuilderAddCondition": "조건 추가",
  "settings.ruleBuilderActionSubject": "적용 대상",
  "settings.ruleBuilderAction": "작업",
  "settings.ruleBuilderActionPlaceholder": "작업 선택",
  "settings.ruleBuilderActionConditions": "다음 경우에만",
  "settings.ruleBuilderActionConditionsHelp":
    "이 작업은 규칙 조건에 더해 이 조건도 일치할 때만 실행됩니다. 다른 작업에는 영향을 주지 않습니다.",
  "settings.ruleBuilderAddActionCondition": "이 작업 전용 조건 추가",
  "settings.ruleBuilderAddAction": "작업 추가",
  "settings.ruleBuilderProblemActionRequired": "작업을 선택하세요.",
  "settings.ruleBuilderFact": "사실",
  "settings.ruleBuilderFactPlaceholder": "사실 선택",
  "settings.ruleBuilderOperator": "비교",
  "settings.ruleBuilderValue": "값",
  "settings.ruleBuilderDays": "일",
  "settings.lifecycleBuilderActionsHelp":
    "작업은 나열된 순서대로 실행됩니다. 함께 사용할 수 없는 작업은 충돌하는 작업을 선택하면 비활성화됩니다.",
  "settings.ruleBuilderOutputConflict":
    "{{outputs}}와(과) 함께 사용할 수 없습니다.",
  "settings.ruleBuilderQualityProfilePlaceholder": "품질 프로필 선택",
  "settings.ruleBuilderUserPlaceholder": "사용자 선택",
  "settings.ruleBuilderListPlaceholder": "목록 선택",
  "settings.lifecycleBuilderLibraryPlaceholder": "라이브러리 선택",
  "settings.lifecycleBuilderRootPlaceholder": "루트 폴더 선택",
  "settings.ruleBuilderTagsPlaceholder": "태그 선택",
  "settings.ruleBuilderNoTags": "아직 만든 태그가 없습니다.",
  "settings.ruleBuilderActionChoice": "옵션",
  "settings.ruleBuilderActionChoicePlaceholder": "옵션 선택",
  "settings.ruleBuilderProblemActionChoiceRequired":
    "이 작업의 옵션을 선택하세요.",
  "settings.ruleBuilderTranscodeProfilePlaceholder": "트랜스코딩 프로필 선택",
  "settings.ruleBuilderNoTranscodeProfiles":
    "아직 만든 트랜스코딩 프로필이 없습니다.",
  "settings.lifecycleSequenceStepTranscodeKeep": "트랜스코딩하고 원본 유지",
  "settings.lifecycleSequenceStepTranscodeReplace": "트랜스코딩하고 원본 교체",
  "settings.lifecycleExecutionReason.transcodeProfileUnresolved":
    "보류: 이 규칙이 지정한 이름의 트랜스코딩 프로필이 없습니다.",
  "settings.lifecycleExecutionReason.transcodeRefused":
    "보류: 트랜스코딩 대기열에 추가할 수 없는 파일이 있습니다. 파일은 그대로 있으며 이 단계를 재시도합니다.",
  "error.reason.LIFECYCLE_TRANSCODE_PROFILE_NOT_FOUND":
    "이 규칙이 지정한 이름의 트랜스코딩 프로필이 없습니다.",
  "settings.refLifecycleFileTranscoded":
    "Scryer의 트랜스코딩으로 이 파일을 만들었으면 참",
  "settings.refLifecycleFileTranscodeProfile":
    "이 파일을 만든 트랜스코딩 프로필 이름. 트랜스코딩되지 않은 파일에는 없음",
  "settings.refLifecycleFileSource":
    "이 파일을 만든 원본 파일의 정보. 트랜스코딩되지 않은 파일은 파일 자체",
  "settings.refLifecycleSectionFileSource":
    "— input.facts.files의 각 파일의 원본",
  "settings.refLifecycleSectionObsFileSource":
    "— input.observations.files.value의 각 파일의 원본",
  "settings.ruleBuilderOpIsTrue": "참임",
  "settings.ruleBuilderOpIsFalse": "거짓임",
  "settings.ruleBuilderOpEquals": "같음",
  "settings.ruleBuilderOpNotEquals": "같지 않음",
  "settings.ruleBuilderOpGreaterThan": "보다 큼",
  "settings.ruleBuilderOpGreaterOrEqual": "이상",
  "settings.ruleBuilderOpLessThan": "보다 작음",
  "settings.ruleBuilderOpLessOrEqual": "이하",
  "settings.ruleBuilderOpContains": "포함",
  "settings.ruleBuilderOpNotContains": "포함하지 않음",
  "settings.ruleBuilderOpIsEmpty": "비어 있음",
  "settings.ruleBuilderOpIsNotEmpty": "비어 있지 않음",
  "settings.ruleBuilderOpMoreThanDaysAgo": "N일보다 이전",
  "settings.ruleBuilderOpLessThanDaysAgo": "N일 이내",
  "settings.ruleBuilderOpHasValue": "값 있음",
  "settings.ruleBuilderOpHasNoValue": "값 없음",
  "settings.ruleBuilderProblemNoConditions": "조건을 하나 이상 추가하세요.",
  "settings.ruleBuilderOpIsOneOf": "다음 중 하나임",
  "settings.ruleBuilderOpIsNotOneOf": "다음 중 어느 것도 아님",
  "settings.ruleBuilderOpContainsAny": "다음 중 하나 이상 포함",
  "settings.ruleBuilderOpContainsNone": "다음 중 어느 것도 포함하지 않음",
  "settings.ruleBuilderValues": "값",
  "settings.ruleBuilderValuesPerLine": "한 줄에 값 하나",
  "settings.ruleBuilderProblemNoOutputs": "결과를 하나 이상 선택하세요.",
  "settings.ruleBuilderProblemFactRequired": "사실을 선택하세요.",
  "settings.ruleBuilderProblemFactUnknown":
    "이 규칙에서는 이 사실을 사용할 수 없습니다.",
  "settings.ruleBuilderProblemOperatorInvalid":
    "이 사실에 사용할 비교를 선택하세요.",
  "settings.ruleBuilderProblemValueRequired": "값을 입력하세요.",
  "settings.ruleBuilderProblemValueNotNumber": "숫자를 입력하세요.",
  "settings.ruleBuilderProblemValueNotDays":
    "100000 이하의 정수 일수를 입력하세요.",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "이 값에는 규칙에 담을 수 없는 문자가 있습니다.",
  "settings.ruleBuilderProblemValueDuplicate":
    "각 항목은 한 번만 나열할 수 있습니다.",
  "settings.ruleBuilderProblemOutputNotInScope":
    "이 규칙에서는 이 옵션을 사용할 수 없습니다.",
  "settings.ruleBuilderProblemOutputsConflict":
    "이 옵션은 선택한 다른 옵션과 함께 사용할 수 없습니다.",
  "settings.ruleBuilderProblemOutputRequired":
    "다음 중 하나를 선택하세요: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotWhole": "정수를 입력하세요.",
  "settings.ruleBuilderProblemValueOutOfRange":
    "이 숫자는 허용 범위를 벗어났습니다.",
  "settings.ruleBuilderProblemValueNotOffered":
    "제공된 값 중 하나를 선택하세요.",
  "settings.ruleBuilderProblemValueInvalid":
    "이 값에 여기서 허용되지 않는 문자가 있습니다.",
  "settings.ruleBuilderProblemValueTooLong": "이 값이 너무 깁니다.",
  "settings.ruleBuilderProblemValueTooMany": "이 목록의 항목이 너무 많습니다.",
  "settings.ruleBuilderProblemOutputUnknown":
    "이 규칙은 이 버전이 알지 못하는 옵션을 지정합니다.",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "이 옵션에는 {{outputs}}도 필요합니다.",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "더 이상 제공되지 않음: {{values}}. 다른 값을 고를 때까지 규칙에 유지됩니다.",
  "settings.ruleBuilderSchemaLoading":
    "간단 편집기를 불러오는 중입니다. 그동안 Rego 편집기를 사용할 수 있습니다.",
  "settings.ruleBuilderSchemaFailed":
    "간단 편집기를 불러올 수 없습니다. 규칙을 Rego로 편집하거나 페이지를 다시 열어 재시도하세요.",
  "settings.scoringBuilderOutputs": "점수",
  "settings.scoringBuilderOutputsHelp":
    "하나를 선택하세요: 릴리스 점수에 점수를 더하거나 릴리스를 차단합니다. 코드는 결정 추적에서 점수 항목의 이름이 됩니다.",
  "settings.scoringBuilderAdjustScore": "점수 조정",
  "settings.scoringBuilderBlock": "릴리스 차단",
  "settings.scoringBuilderCode": "코드",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "점수",
  "settings.requestBuilderOutputs": "결정 및 변경",
  "settings.requestBuilderOutputsHelp":
    "투표는 최대 하나만 선택하세요: 승인, 거부 또는 검토 보류. 규칙은 투표 여부와 관계없이 승인 시 기록되는 내용을 바꾸거나, 태그를 추가하거나, 알림을 보낼 수도 있습니다. 이유 코드는 이들 모두와 함께 쓸 수 있습니다.",
  "settings.requestBuilderMonitorPlaceholder": "모니터링 선택",
  "settings.requestBuilderLanguagesPlaceholder": "언어 선택",
  "settings.requestDeclaredActionsTitle": "이 규칙이 할 수 있는 작업",
  "settings.requestDeclaredActionsNone": "선언된 작업 없음",
  "settings.requestRuleWarningsTitle": "경고",
  "settings.requestRuleWarningLocation": "{{line}}행 {{column}}열:",
  "settings.requestBuilderOriginManual": "직접 요청함",
  "settings.requestBuilderOriginPublicList": "공개 목록에서",
  "settings.requestBuilderOriginPersonalList": "개인 목록에서",
  "settings.lifecycleDeclaredActionsNone": "작업 없음",
  "settings.lifecycleDecidedActionsNone": "작업 없음",
  "settings.lifecycleRuleWarningsTitle": "경고",
  "settings.lifecycleRuleWarningLocation": "{{line}}행 {{column}}열:",
  "settings.refLifecycleOutputFlagHeads":
    "값이 없는 작업은 불리언입니다. if로 정의하며, 본문이 성립하면 작업이 적용됩니다. 타이틀용: unmonitor, monitor, search, fetch_subtitles, delete_files, delete_title. 시리즈의 한 시즌용: monitor_season, unmonitor_season, delete_season_files, fetch_season_subtitles. 한 에피소드용: monitor_episode, unmonitor_episode, delete_episode_files, fetch_episode_subtitles.",
  "settings.refLifecycleOutputValueHeads":
    "값이 있는 작업은 :=로 리터럴을 할당합니다. set_quality_profile, move_to_library, move_to_root, notify, notify_season, notify_episode는 문자열을, add_tags와 remove_tags는 문자열 목록을 받습니다. else 체인으로 리터럴 중에서 고를 수 있지만 계산된 값은 거부됩니다.",
  "settings.refLifecycleOutputHelpers":
    "그 밖의 규칙 이름은 직접 만든 도우미입니다. 작업, unknown 또는 reasons가 사용할 때만 효과가 있습니다.",
  "settings.refLifecycleActionsTitle": "작업",
  "settings.refLifecycleActionsOrder":
    "Scryer는 소스에 나열된 순서와 관계없이 대상의 작업을 다음 순서로 적용합니다: {{order}}.",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp)는 RFC3339 타임스탬프와 평가 시각 사이의 일수(정수)를 반환하므로, days_since(input.facts.added_at) > 180은 180일보다 전에 추가되었다는 뜻입니다.",
  "settings.refLifecycleActionsNotify":
    "notify는 규칙의 다른 작업이 실제로 무언가를 바꾼 뒤, 또는 notify가 규칙의 유일한 작업이면 즉시 메시지를 한 번 보냅니다. 모든 작업이 이미 적용된 상태였다면 아무것도 보내지 않습니다. 미리 보기와 시험 실행에서는 보내지 않습니다.",
  "settings.refLifecycleActionsConflicts":
    "충돌하는 작업은 어느 쪽도 적용하지 않고 이유와 함께 보류됩니다. monitor와 unmonitor, 또는 같은 태그를 추가하면서 제거하는 경우처럼 한 대상 안의 충돌뿐 아니라, 쇼를 모니터링하면서 한 시즌의 파일을 삭제하는 경우처럼 타이틀과 그 시즌 또는 에피소드, 시즌과 그 에피소드 사이의 충돌도 포함됩니다.",
  "settings.refLifecycleTagActionsTitle": "태그 작업",
  "settings.refLifecycleTagActionsNote":
    "add_tags와 remove_tags는 일치한 타이틀에 사용자 태그를 씁니다. 모든 레이블은 관리자가 설정에서 관리하는 태그 목록에 있어야 하며 소문자로 저장됩니다. 나중에 삭제된 태그를 지정한 규칙은 태그를 쓰는 대신 tag_not_defined로 보류됩니다.",
  "settings.refLifecycleTagOscillationNote":
    "같은 타이틀의 같은 레이블에 반대 패치를 쓰는 두 규칙은 마지막으로 실행된 쪽이 이기게 두지 않고 두 후보를 모두 tag_patch_conflict로 보류합니다. 한 규칙이 레이블을 추가하고 다른 규칙이 나중 실행에서 제거하는 경우는 이 방식으로 잡히지 않습니다. 이는 태그를 끝없이 바꾸는 작성 실수이므로, 두 규칙이 동시에 일치하지 않도록 범위를 정하세요.",
  "settings.lifecycleTemplateGallery": "시작 템플릿",
  "settings.lifecycleTemplateApply": "템플릿 사용",
  "settings.lifecycleTemplateFacetMovie": "영화",
  "settings.lifecycleTemplateFacetShow": "쇼",
  "settings.lifecycleTemplateGraceBadge": "유예 {{count}}일",
  "settings.lifecycleTemplateNoGraceBadge": "유예 기간 없음",
  "settings.lifecycleTemplateNeedsProfileBadge": "대상 프로필 지정 필요",
  "settings.lifecycleTemplateDeadWantedTitle": "방치된 찾는 항목",
  "settings.lifecycleTemplateDeadWantedDescription":
    "모니터링 중이지만 파일이 한 번도 도착하지 않은 타이틀입니다. 사실은 일반 값이므로, Scryer가 모니터링 또는 파일 상태를 볼 수 없는 타이틀은 일치하는 대신 보류됩니다. 30일 유예 기간이 지나면 범위의 모니터링을 해제하고, 이미 디스크에 있는 파일은 그대로 둡니다.",
  "settings.lifecycleTemplateLibraryAgingTitle": "라이브러리 노후화",
  "settings.lifecycleTemplateLibraryAgingDescription":
    '주의: 이 템플릿은 타이틀과 파일을 삭제합니다. 파일이 있는 항목은 "keep" 태그가 없으면 기간이 지나 정리됩니다. 먼저 180일 유예 기간이 적용되며, 무엇이든 제거하려면 인스턴스 게이트와 이 규칙 자체의 활성화가 모두 허용해야 합니다.',
  "settings.lifecycleTemplateAddedLongAgoTitle": "180일보다 전에 추가됨",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "180일보다 전에 추가된 타이틀과 일치합니다. 범위의 모니터링을 해제하고 파일은 유지합니다. 추가 날짜가 기록되지 않은 타이틀은 일치하지 않습니다.",
  "settings.lifecycleTemplateOversizedTitle": "용량이 큰 릴리스",
  "settings.lifecycleTemplateOversizedDescription":
    '파일 합계가 40GB를 넘는 타이틀입니다. 타이틀을 지정한 품질 프로필로 옮기고 다시 검색합니다. 저장하기 전에 "Compact 1080p" 자리표시자를 사용자의 프로필 중 하나로 바꾸세요.',
  "settings.lifecycleTemplateFourKPurgeTitle": "4K 정리",
  "settings.lifecycleTemplateFourKPurgeDescription":
    '2160p 파일이 있는 모든 타이틀입니다. 7일 유예 기간이 지나면 지정한 품질 프로필로 옮기고 다시 검색합니다. 저장하기 전에 소스의 "Compact 1080p" 자리표시자를 사용자의 프로필 중 하나로 바꾸세요.',
  "settings.lifecycleTemplateRequestedExpiryTitle": "요청 미디어 만료",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    '주의: 이 템플릿은 타이틀과 파일을 삭제합니다. 요청으로 들어온 타이틀은 "keep" 태그가 없으면 120일 후 정리됩니다.',
  "settings.lifecycleTemplateDepartedRequesterTitle": "떠난 요청자",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    '주의: 이 템플릿은 타이틀과 파일을 삭제합니다. 지정한 사용자 한 명이 요청한 타이틀과 일치합니다. 저장하기 전에 "departed-user" 자리표시자를 원하는 사용자 이름으로 바꾸지 않으면 아무것도 일치하지 않습니다.',
  "settings.lifecycleTemplateSystemAddedTitle": "시스템 추가 항목 정리",
  "settings.lifecycleTemplateSystemAddedDescription":
    "사람이 추가하지 않고 스캔으로 발견되었으며 파일이 있는 타이틀입니다. 60일이 지나면 범위의 모니터링을 해제하고 파일은 그대로 둡니다.",
  "settings.lifecycleTemplateWatchedRequestedTitle": "요청한 모두가 시청함",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "주의: 이 템플릿은 타이틀과 파일을 삭제합니다. 30일 유예 기간이 지난 뒤, 모든 요청자가 재생한 요청 영화와 일치합니다. 영화 전용입니다. Scryer는 재생을 영화와 에피소드 단위로만 기록하고 쇼 단위로는 기록하지 않으므로, 시리즈는 일치하지 않고 보류됩니다. 요청자에게 연결된 미디어 서버 계정이 없거나 마지막 신호 동기화가 48시간보다 오래된 경우에도 보류합니다. 시청 정보가 불완전하면 삭제 근거가 되지 않습니다.",
  "settings.lifecycleTemplateExpiredLeasesTitle": "만료된 요청 임대 기간",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "주의: 이 템플릿은 타이틀과 파일을 삭제합니다. 7일 유예 기간이 지난 뒤, 요청 임대 기간이 모두 끝난 타이틀과 일치합니다. 아직 시작되지 않은 임대(타이틀을 아직 가져오지 않음)와 임대가 한 번도 없었던 타이틀은 그대로 둡니다.",
  "settings.lifecycleTemplateNoProfileTitle": "품질 프로필 없음",
  "settings.lifecycleTemplateNoProfileDescription":
    "품질 프로필이 할당되지 않은 타이틀입니다. 사람이 프로필을 고를 수 있도록 needs-review 태그를 추가하며, 그 밖에는 아무것도 바꾸지 않습니다.",
  "settings.lifecycleTemplateNewestEpisodesTitle":
    "다운로드된 최신 에피소드 3개 유지",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "주의: 이 에피소드 범위 템플릿은 방영일 기준으로 최신 3개보다 오래된 다운로드 에피소드의 모니터링을 해제하고 삭제합니다. 스페셜, 향후 에피소드, 파일이 없는 에피소드, 날짜가 확정되지 않은 에피소드는 순위가 없으므로 일치하지 않습니다. 보호된 에피소드도 최신 3개 자리를 차지합니다.",
  "settings.lifecycleTemplateNewestSeasonsTitle":
    "다운로드된 최신 시즌 2개 유지",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "주의: 이 시즌 범위 템플릿은 각 시즌의 다운로드된 최신 적격 에피소드 기준으로 최신 2개보다 오래된 시즌의 모니터링을 해제하고 파일을 삭제합니다. 스페셜, 향후 에피소드, 파일이 없는 에피소드, 날짜가 확정되지 않은 에피소드는 순위가 없으며, 보호된 시즌도 자리를 차지합니다.",
  "settings.lifecycleTemplateLeftEveryListTitle": "모든 목록에서 빠짐",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "공개 및 개인 목록 모두에서 빠진 타이틀로, 각 이탈이 처리되고 마지막 이탈이 30일보다 오래된 경우입니다. 범위의 모니터링을 해제하고 파일은 그대로 둡니다.",
  "settings.lifecycleTemplateListAddedUnwatchedTitle":
    "목록으로 추가되었지만 시청하지 않음",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "목록이 90일보다 전에 추가했지만 아무도 재생하지 않은 타이틀에 needs-review 태그를 추가합니다. 시청 정보가 불완전하면 보류합니다. 아무것도 삭제하지 않습니다.",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "요청자가 80% 시청하면 다음 시즌",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "요청자가 이전 시즌 방영 에피소드의 80%(예: 10화 중 8화)에 도달하면 시즌을 모니터링하며, 이때 검색도 함께 실행됩니다. 요청자가 해당 에피소드를 시작한 후 약 15분 이내에 이루어집니다. 첫 시즌만 요청하면 이후 시즌은 시청하는 대로 이어집니다. 요청자가 이미 다 본 시즌은 그대로 둡니다. 시청 정보가 불완전하면 보류합니다. 아무것도 삭제하지 않습니다.",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle":
    "Pulsarr: Pilot Rolling",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "파일럿 에피소드 모니터링 유형으로 추가한 쇼용입니다. 시청자 누구든 파일럿을 시작하면 시즌 1의 나머지를 모니터링하고, 이후 각 시즌은 시청자 누구든 이전 시즌의 끝에서 두 에피소드 전에 도달하면 모니터링합니다. 시즌을 모니터링하면 검색도 함께 실행됩니다. 해당 에피소드가 시작된 후 약 15분 이내에 이루어집니다. 누군가 이미 다 본 시즌은 그대로 둡니다. 시청 정보가 불완전하면 보류합니다. 아무것도 삭제하지 않습니다.",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr: First Season Rolling",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "첫 번째 시즌 모니터링 유형으로 추가한 쇼용입니다. 이후 각 시즌은 시청자 누구든 이전 시즌의 끝에서 두 에피소드 전에 도달하면 모니터링하며, 이때 검색도 함께 실행됩니다. 해당 에피소드가 시작된 후 약 15분 이내에 이루어집니다. 이미 전부 모니터링 중이거나 누군가 이미 다 본 시즌은 그대로 둡니다. 시청 정보가 불완전하면 보류합니다. 아무것도 삭제하지 않습니다.",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr: All Season Pilot Rolling",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "모든 시즌의 첫 에피소드 모니터링 유형으로 추가한 쇼용입니다. 시청자 누구든 시즌의 첫 에피소드를 시작하면 그 시즌의 나머지를 모니터링하며, 이때 검색도 함께 실행됩니다. 해당 에피소드가 시작된 후 약 15분 이내에 이루어집니다. 누군가 이미 다 본 시즌은 그대로 둡니다. 시청 정보가 불완전하면 보류합니다. 아무것도 삭제하지 않습니다.",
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
  "script.editor.jobNamePlaceholder": "예: 야간 정리",
  "script.editor.inline": "인라인",
  "script.editor.interpreter": "인터프리터",
  "script.editor.interpreterHelp":
    "스크립트를 실행하는 인터프리터입니다. 인터프리터 경로는 설정 > 스크립트에서 지정하세요.",
  "script.editor.interpreterNotFound":
    "이 호스트에서 {{command}}을(를) 찾을 수 없어 이 스크립트를 실행할 수 없습니다. 설치하거나 설정 > 스크립트에서 경로를 지정하세요.",
  "script.editor.interpreterUnsupported":
    "{{language}} 스크립트는 이 운영 체제에서 실행할 수 없습니다.",
  "script.editor.format": "들여쓰기 정리",
  "script.editor.formatHelp":
    "선택한 언어로 스크립트 들여쓰기를 다시 정리합니다(Shift+Alt+F).",
  "script.editor.assistanceHint":
    "Ctrl+Space: 제안 · Tab: 들여쓰기 · Shift+Alt+F: 들여쓰기 정리",
  "script.editor.injectedVariable": "Scryer 환경 변수",
  "script.editor.snippet": "언어 스니펫",
  "script.editor.env.SCRYER_METADATA":
    "이 가져오기 또는 예약 작업을 설명하는 JSON 메타데이터입니다. 환경 변수에서 읽어 JSON으로 파싱하세요.",
  "script.editor.env.SCRYER_EVENT":
    "스크립트를 시작한 이벤트: post_import 또는 scheduled_job.",
  "script.editor.env.SCRYER_FILE_PATH": "가져온 미디어 파일의 전체 경로입니다.",
  "script.editor.env.SCRYER_FACET":
    "가져온 타이틀의 미디어 유형: movie, series 또는 anime.",
  "script.editor.env.SCRYER_TITLE_NAME": "가져온 타이틀의 이름입니다.",
  "script.editor.env.SCRYER_TITLE_ID": "가져온 타이틀의 Scryer 식별자입니다.",
  "script.editor.env.SCRYER_JOB_ID": "예약 작업의 Scryer 식별자입니다.",
  "script.editor.env.SCRYER_JOB_NAME": "예약 작업의 이름입니다.",
  "script.editor.env.SCRYER_RUN_ID": "이 예약 작업 실행의 식별자입니다.",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "이 작업 실행이 시작된 방식(예: manual, startup, schedule)입니다.",
  "script.editor.inlineHelp": "스크립트는 위에서 선택한 언어로 실행됩니다.",
  "script.editor.filePathHelp":
    "Scryer 호스트에 있는 스크립트의 절대 경로입니다.",
  "script.editor.selectFile": "스크립트 파일 선택",
  "script.editor.fileRequired": "저장하기 전에 스크립트 파일을 선택하세요.",
  "script.editor.required": "이름과 스크립트는 필수입니다.",
  "script.editor.schedule": "일정",
  "script.language.shell": "셸",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "출력 스트림",
  "script.output.filter.combined": "통합",
  "script.output.filter.stdout": "Stdout",
  "script.output.filter.stderr": "Stderr",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "실행",
  "script.schedule.kind.manual": "수동",
  "script.schedule.kind.interval": "간격",
  "script.schedule.kind.daily": "매일",
  "script.schedule.kind.weekly": "매주",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Scryer 시작 시에도 실행",
  "script.schedule.manualHelp": "지금 실행을 선택할 때만 작업이 실행됩니다.",
  "script.schedule.every": "간격",
  "script.schedule.unit": "단위",
  "script.schedule.unit.minutes": "분",
  "script.schedule.unit.hours": "시간",
  "script.schedule.unit.days": "일",
  "script.schedule.minimumInterval": "가장 짧은 간격은 1분입니다.",
  "script.schedule.time": "시각",
  "script.schedule.days": "요일",
  "script.schedule.day.monday": "월",
  "script.schedule.day.tuesday": "화",
  "script.schedule.day.wednesday": "수",
  "script.schedule.day.thursday": "목",
  "script.schedule.day.friday": "금",
  "script.schedule.day.saturday": "토",
  "script.schedule.day.sunday": "일",
  "script.schedule.cronExpression": "Cron 표현식",
  "script.schedule.cronHelp": "다섯 필드: 분, 시, 일, 월, 요일.",
  "script.schedule.cronUnreadable": "이 표현식은 설명할 수 없습니다.",
  "script.schedule.invalid": "잘못된 일정",
  "script.schedule.nextRuns": "다음 실행",
  "script.schedule.describe.everySeconds": "{{count}}초마다",
  "script.schedule.describe.everyMinute": "1분마다",
  "script.schedule.describe.everyMinutes": "{{count}}분마다",
  "script.schedule.describe.everyHour": "1시간마다",
  "script.schedule.describe.everyHours": "{{count}}시간마다",
  "script.schedule.describe.everyDay": "매일",
  "script.schedule.describe.everyDays": "{{count}}일마다",
  "script.schedule.describe.daily": "매일 {{time}}",
  "script.schedule.describe.weekly": "{{days}} {{time}}",
  "settings.scriptInterpreters.title": "스크립트 인터프리터",
  "settings.scriptInterpreters.description":
    "Scryer가 각 언어로 작성된 스크립트를 실행할 때 사용하는 프로그램입니다. 비워 두면 PATH에서 찾은 프로그램을 사용합니다.",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "Scryer 컨테이너 이미지에는 인터프리터가 포함되어 있지 않습니다. 필요한 인터프리터를 설치하고 이 경로가 해당 인터프리터를 가리키도록 설정하세요.",
  "settings.scriptInterpreters.powershellHelp":
    "PowerShell 스크립트는 PowerShell 7인 pwsh로 실행됩니다.",
  "settings.scriptInterpreters.statusAvailable": "{{path}}에서 찾음",
  "settings.scriptInterpreters.statusNotFound":
    "이 호스트에서 {{command}}을(를) 찾을 수 없습니다. 이 언어의 스크립트는 실행할 수 없습니다.",
  "settings.scriptInterpreters.statusUnsupported":
    "이 운영 체제에서는 사용할 수 없습니다.",
  "settings.scriptInterpreters.containerPythonTitle": "컨테이너에 Python 추가",
  "settings.scriptInterpreters.containerPythonSteps":
    "Scryer 이미지를 기반으로 Python을 설치하는 이미지를 빌드하고 기본 이미지 대신 실행하세요:",
  "settings.scriptInterpreters.containerPythonAfter":
    "그러면 여기에서 경로를 설정하지 않아도 Python을 찾습니다. 스크립트가 가져오는 패키지는 같은 이미지에 설치해야 합니다.",
  "settings.scriptInterpreters.saved": "인터프리터 경로를 저장했습니다",
  "lists.tab.personal": "개인",
  "lists.accounts.heading": "내 계정",
  "lists.accounts.copy":
    "계정을 연결하여 개인 목록과 관심 목록을 구독하세요. 계정과 개인 목록은 본인만 볼 수 있습니다.",
  "lists.accounts.connect": "연결",
  "lists.accounts.installProviders":
    "아래에서 개인 목록 제공자를 설치하고 활성화한 다음 여기에서 계정을 연결하세요.",
  "lists.plugins.heading": "목록 제공자 플러그인",
  "lists.accounts.askForProviders":
    "계정을 연결하고 비공개 목록이나 시청 목록을 팔로우하려면 관리자에게 목록 제공자 플러그인을 설치하고 활성화해 달라고 요청하세요.",
  "profile.listAccounts": "개인 목록 계정",
  "profile.mediaServerAccounts": "미디어 서버 계정",
  "lists.accounts.connected": "연결됨",
  "lists.accounts.reconnect": "다시 연결",
  "lists.accounts.connectAnother": "다른 계정 연결",
  "lists.accounts.connectAnotherHint":
    "제공자는 해당 사이트에 로그인된 계정을 연결합니다. 다른 계정을 추가하려면 제공자 창에서 그 계정으로 로그인하세요.",
  "lists.accounts.notConnected": "연결 안 됨",
  "lists.accounts.needsReconnect": "다시 연결 필요",
  "lists.accounts.waiting":
    "제공자 창에서 인증을 완료하세요. 승인은 자동으로 확인됩니다.",
  "lists.accounts.key.checking": "제공자에게 키를 확인하는 중…",
  "lists.accounts.key.where": "찾는 위치",
  "lists.accounts.key.private":
    "키는 이 서버에 암호화되어 저장되며, 사용자 본인의 목록에만 사용되고 다시 표시되지 않습니다.",
  "lists.accounts.key.replace":
    "새 키를 저장하면 이 계정에 저장된 키가 대체됩니다.",
  "lists.accounts.key.approval":
    "키가 수락되면 연결을 승인할 수 있는 제공자 창이 열립니다.",
  "lists.accounts.key.missing": "먼저 키를 입력하세요.",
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
  "episodeAssign.suggested": "추천",
  "episodeAssign.apply": "할당",
  "episodeAssign.originalReleaseName": "원본 릴리스 이름",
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
  "pendingImports.reason.library_layout_choice_required":
    "이 파일은 공식 시즌과 커뮤니티 시즌 중 어느 쪽을 따를 수도 있습니다",
  "pendingImports.layoutChoice.official": "파일이 공식 시즌을 사용함",
  "pendingImports.layoutChoice.community": "파일이 커뮤니티 시즌을 사용함",
  "pendingImports.layoutChoice.failed":
    "라이브러리 번호 체계를 저장하지 못했습니다.",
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
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "이 규칙은 삭제를 수행하지만 실행당 타이틀 한도가 없어 작업이 실행되지 않습니다. 평가와 미리 보기는 계속되며, 작업을 수행하게 하려면 한도를 설정하세요.",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "보류됨: 즐겨찾기를 마지막으로 읽은 뒤, 미디어 서버의 계정이 이 항목 또는 확인한 에피소드의 시리즈나 시즌을 즐겨찾기로 표시했습니다.",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "보류됨: 작업이 실행되기 전에 규칙이 비활성화되었거나, 시험 실행으로 설정되었거나, 활성화가 해제되었거나, 안전 게이트가 닫혔습니다.",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "작업 안 함: 작업 직전에 다시 확인했더니 타이틀이 더 이상 규칙과 일치하지 않습니다.",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "보류됨: 작업 직전에 다시 확인했더니 규칙이 결정할 수 없었습니다. 다음 실행 때 다시 확인합니다.",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "보류됨: 타이틀의 받기, 다운로드 또는 가져오기가 진행 중입니다.",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "보류됨: Scryer가 타이틀의 받기, 다운로드 또는 가져오기가 진행 중인지 알 수 없었습니다.",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "보류됨: 저장 공간 정리가 파일을 삭제하는 중입니다. 끝날 때까지 작업이 기다립니다.",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "보류됨: 시즌이나 에피소드에 대한 타이틀 전체 작업처럼 이 대상에서는 실행할 수 없는 작업입니다.",
  "settings.lifecycleExecutionReason.titleMissing":
    "타이틀이 더 이상 라이브러리에 없어 아무것도 하지 않았습니다.",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "보류됨: 타이틀의 파일을 이동하거나 이름을 바꾸는 중입니다. 끝나면 작업이 실행됩니다.",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "작업 단계를 모두 소진한 이전 실행에서 보류되었습니다. 이제 실행에 그 한도가 없으므로 다음 실행 때 작업이 실행됩니다.",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "보류됨: 이번 실행에서 삭제가 반복해서 실패하여 남은 삭제는 다음 실행을 기다립니다.",
  "settings.lifecycleExecutionReason.actionSucceeded": "작업을 완료했습니다.",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "변경할 것 없음: 타이틀이 이미 작업 후의 상태였습니다.",
  "settings.lifecycleExecutionReason.retryPending":
    "일시적일 수 있는 이유로 작업이 실패했습니다. 다시 시도합니다.",
  "settings.lifecycleExecutionReason.actionFailed":
    "작업이 실패했으며 다시 시도하지 않습니다. 오류는 작업 기록에 있습니다.",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "Scryer가 재시작되는 등의 이유로 작업이 끝나기 전에 중지되었습니다. 다시 실행되도록 해제했습니다.",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "보류됨: 일부 파일을 이 시즌 또는 에피소드의 에피소드에 대응시킬 수 없어 삭제가 안전하지 않습니다.",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "보류됨: 이 규칙이 설정하는 품질 프로필 이름이 더 이상 정확히 하나의 프로필을 가리키지 않습니다. 이름이 바뀌었거나 제거되었거나, 두 프로필이 같은 이름을 사용합니다.",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "보류됨: 같은 태그를 추가하면서 제거하는 경우처럼 이 대상에 결정된 작업을 함께 실행할 수 없습니다.",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "보류됨: 작업 직전에 다시 확인했더니 규칙이 이제 다른 작업을 결정합니다. 다음 평가에서 이 후보를 대체합니다.",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "보류됨: 이 후보에는 규칙의 현재 소스가 더 이상 선언하지 않는 작업이 있어 실행되지 않습니다.",
  "settings.lifecycleRuleMaxTitlesPerRun": "실행당 타이틀",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "이 규칙이 한 번 실행할 때 작업할 최대 타이틀 수입니다. 파일이나 타이틀을 삭제하는 규칙에는 이 한도가 필요합니다.",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "제한 없음",
  "settings.lifecycleRuleLoadRefused":
    "이 규칙은 저장된 상태로는 실행할 수 없습니다.",
  "settings.lifecycleSequenceStepMonitor": "모니터링",
  "settings.lifecycleSequenceStepFetchSubtitles": "자막 가져오기",
  "settings.lifecycleSequenceStepMoveToLibrary": "라이브러리로 이동",
  "settings.lifecycleSequenceStepMoveToRoot": "루트 폴더로 이동",
  "settings.notificationEvent.lifecycleRuleNotified": "수명 주기 규칙 알림",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "보류됨: 이 규칙이 쓰는 태그가 설정 › 태그에 더 이상 정의되어 있지 않습니다.",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "보류됨: 다른 규칙이 이 규칙이 제거하는 태그를 추가하거나, 이 규칙이 추가하는 태그를 제거하려 합니다.",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "보류됨: 다른 규칙이 최근 이 타이틀의 모니터링을 반대로 바꾸었습니다.",
  "settings.lifecycleExecutionReason.actionsConflict":
    "보류됨: 규칙이 함께 실행할 수 없는 작업을 결정하여 아무것도 적용하지 않았습니다.",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "보류됨: 이 이동이 지정한 라이브러리가 더 이상 정확히 하나의 라이브러리와 일치하지 않습니다.",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "보류됨: 이 이동이 지정한 라이브러리는 다른 종류의 타이틀을 보관합니다.",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "보류됨: 이 이동이 지정한 루트 폴더는 타이틀 라이브러리의 루트가 아닙니다.",
  "settings.lifecycleExecutionReason.moveRefused":
    "보류됨: 이동이 거부되었거나 계획이 오래되었습니다. 파일은 그대로 있으며 이동을 재시도합니다.",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "작업 안 함: 결정 대상이던 품질 프로필이 더 이상 이 타이틀의 것이 아닙니다. 제거되었거나 꺼졌습니다.",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "추가 품질 프로필에서는 시즌이나 에피소드의 파일을 삭제할 수 없습니다. 해당 프로필의 타이틀 전체 파일만 삭제할 수 있습니다.",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "이동 계획이 시작 전에 바뀌었습니다. 다음 패스에서 다시 계획합니다.",
  "settings.lifecycleExecutionCause.blockedItems":
    "일부 파일은 이동하기 전에 결정이 필요합니다.",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "대상에 이 파일을 넣을 공간이 없습니다.",
  "error.ruleActionRequired":
    "이 규칙이 무언가를 할 수 있도록 unmonitor, delete_files, add_tags 같은 작업을 하나 이상 정의하세요.",
  "error.ruleActionHeadFunction":
    "작업은 함수로 작성할 수 없습니다. 대신 규칙으로 작성하세요.",
  "error.ruleMixesReportAndRequestHeads":
    "규칙은 미디어 요청과 불량 파일 신고 중 하나만 결정합니다. 신고 헤드(mark_bad, reject_report)를 별도 규칙으로 옮기세요.",
  "error.ruleForeignDataReference":
    "이 규칙은 자체 패키지 밖의 데이터를 읽습니다. 대신 input을 사용하세요.",
  "error.ruleWithTargetNotAllowed":
    '이 규칙은 "with"로 {{path}}을(를) 대체할 수 없습니다. 결정은 Scryer가 관찰한 내용에 기반해야 합니다.',
  "error.ruleHeadDefinedAsFunction":
    "{{path}}은(는) Scryer에서 의미가 있으므로 함수일 수 없습니다. 대신 규칙으로 작성하세요.",
  "error.ruleQualityProfileUnknown":
    "이 이름의 품질 프로필이 없어 규칙이 적용할 수 없습니다.",
  "error.ruleQualityProfileAmbiguous":
    "이 이름의 품질 프로필이 둘 이상입니다. 규칙이 하나의 프로필을 지정하도록 하나의 이름을 바꾸세요.",
  "error.ruleAddedQualityProfileUnknown":
    "이 규칙이 적용되는 라이브러리 중 이 이름의 품질 프로필을 추가한 곳이 없어 규칙이 이를 끌 수 없습니다.",
  "error.ruleAddedQualityProfileAmbiguous":
    "이 규칙이 적용되는 라이브러리에 이 이름의 품질 프로필이 둘 이상 추가되어 있습니다. 규칙이 하나의 프로필을 가리키도록 하나의 이름을 바꾸세요.",
  "error.ruleMonitorUnsupported":
    "이 규칙이 적용되는 라이브러리 중 이 모니터링 유형을 받는 라이브러리가 없습니다.",
  "error.ruleAudioLanguageUnknown": "Scryer가 알지 못하는 오디오 언어입니다.",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "실행당 타이틀을 설정하세요. 규칙의 다음 작업에 필요합니다: {{actions}}.",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "규칙에 정의된 작업이 없어 아무것도 할 수 없습니다.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "이 이동이 지정한 라이브러리는 규칙의 라이브러리와 다른 종류의 타이틀을 보관합니다.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND":
    "이 이동이 지정한 라이브러리가 없습니다.",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "이 이동이 지정한 루트 폴더는 구성된 라이브러리 루트가 아닙니다.",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "규칙이 이 대상에 결정도 오류도 내지 않았습니다.",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "이 규칙이 설정하는 품질 프로필이 없습니다.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "실행당 타이틀은 1 이상이어야 합니다.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "실행당 타이틀을 설정하세요. 이 규칙은 삭제할 수 있습니다.",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "다른 저장이 먼저 이 규칙을 변경했습니다. 아무것도 저장되지 않았습니다. 규칙을 다시 불러온 다음 다시 시도하세요.",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "이 규칙은 규칙이 자체 작업을 선언하기 전에 저장되어 실행되지 않습니다. 다시 실행하려면 소스를 교체하세요.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "연결된 미디어 서버에 계정이 있는 누군가가 Scryer 연결 여부와 관계없이 재생했는지 여부. 누구인지는 밝히지 않습니다",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "연결된 미디어 서버에 계정이 있는 누군가가 마지막으로 재생한 시각",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "활성화된 미디어 서버의 어떤 계정이든 재생했으면 true이며, 계정이 Scryer 사용자에 연결되어 있는지는 상관없습니다. 시즌과 시리즈는 방영된 에피소드 중 하나라도 해당됩니다. 최근 48시간 안의 동기화가 모든 활성 연결의 모든 계정을 읽기 전까지는 audience_not_read 사유로 알 수 없으며, 시청 사실을 알 수 없을 때는 일반적인 사유로 알 수 없습니다.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "어떤 계정이든 가장 최근에 재생한 RFC3339 타임스탬프. 아무도 재생하지 않았으면 never_watched 사유로 값이 없고, 재생에 기록된 시각이 없으면 play_time_missing(시즌과 시리즈는 episode_play_time_missing), 모든 계정을 읽지 못했으면 audience_not_read 사유로 알 수 없습니다",
  "settings.lifecyclePreviewFacts": "규칙이 읽은 사실",
  "uiText.tables": "테이블",
  "uiText.table": "테이블",
  "uiText.rows": "행",
  "uiText.restoreWarnings": "복원 경고",
  "uiText.libraryTitle": "라이브러리 타이틀",
  "uiText.sizeGiBOptional": "크기(GiB, 선택 사항)",
  "uiText.inputsChangedResultIsStale": "입력이 변경되어 결과가 오래되었습니다.",
  "uiText.incompleteScoringPreview": "불완전한 스코어링 미리 보기",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "이 결과에는 평가 오류가 있어 다운로드 허용 여부를 판단할 수 없습니다.",
  "uiText.profile": "프로필:",
  "uiText.context": "컨텍스트:",
  "uiText.tags": "태그:",
  "uiText.evaluationErrors": "평가 오류",
  "uiText.createAnIntegrationAPIKeyInWeaver":
    "Weaver에서 통합 API 키를 만드세요:",
  "uiText.openWeaverSecuritySettings": "Weaver 보안 설정 열기",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "위의 Weaver URL을 완성하면 링크가 생성됩니다.",
  "settings.weaverLinkTitle": "Weaver 연결",
  "settings.weaverLinkConnect": "Weaver에 연결",
  "settings.weaverLinkConnectAgain": "다시 연결",
  "settings.weaverLinkDisconnect": "연결 해제",
  "settings.weaverLinkLinkedAt": "{{date}}에 연결됨",
  "settings.weaverLinkScopeRead": "읽기 전용",
  "settings.weaverLinkScopeControl": "다운로드 관리",
  "settings.weaverLinkScopeAdmin": "전체 액세스",
  "settings.weaverLinkSaveFirst": "연결하기 전에 클라이언트를 저장하세요.",
  "settings.weaverLinkConnected": "Weaver에 연결되었습니다.",
  "settings.weaverLinkDisconnected": "Weaver 연결이 해제되었습니다.",
  "settings.downloadClientWeaverBrowserUrl": "브라우저에서의 Weaver 주소",
  "settings.downloadClientWeaverBrowserUrlHelp":
    "브라우저가 Scryer와 다른 주소로 Weaver에 접속할 때 설정하세요. 비워 두면 위의 주소를 사용합니다.",
  "uiText.discoveringProwlarrIndexers": "Prowlarr 인덱서를 찾는 중…",
  "uiText.sponsor": "후원",
  "uiText.social": "소셜",
  "uiText.kbps": "kbps",
  "uiText.forced": "[강제]",
  "uiText.default": "[기본]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "파일을 에피소드 또는 시리즈 영화에 매칭할 대상:",
  "uiText.openDownloadClientsSettings": "다운로드 클라이언트 설정 열기",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "이 다운로드에는 압축 파일이 있습니다. 미디어 파일을 매핑하기 전에 압축을 푸세요.",
  "uiText.extractArchivesPreview": "압축 풀기 및 미리 보기",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "이 다운로드의 비디오 파일에 인식할 수 있는 확장자가 없습니다.",
  "uiText.queueing": "대기열에 추가하는 중...",
  "uiText.more": "더 보기",
  "uiText.noSubs": "자막 없음",
  "uiText.mON": "모니터",
  "uiText.oAuthApplications": "OAuth 애플리케이션",
  "uiText.jellyfinPluginOAuth": "Jellyfin 플러그인 OAuth",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "Jellyfin 플러그인용 독립 OAuth 클라이언트를 만듭니다. Jellyfin 미디어 서버 연결이나 계정 연결이 필요하지 않습니다.",
  "uiText.oAuthClient": "OAuth 클라이언트:",
  "uiText.automaticAccountLinking": "자동 계정 연결:",
  "uiText.accountLinkingCannotUseThisPublicURL":
    "계정 연결에 이 공개 URL을 사용할 수 없습니다:",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "플러그인은 계속 로그인됩니다. 이 문제가 해결될 때까지는 라이브러리 접근 권한만 부여합니다.",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "Jellyfin 플러그인으로 등록된 OAuth 클라이언트가 둘 이상입니다. 플러그인이 로그인하기 전에 하나만 남기고 삭제하세요.",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "이 클라이언트에 등록된 콜백 URL이 없습니다. 편집하여 플러그인 콜백을 추가하세요.",
  "uiText.publicJellyfinBaseURL": "공개 Jellyfin 기본 URL",
  "uiText.createJellyfinPluginClient": "Jellyfin 플러그인 클라이언트 만들기",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Jellyfin 플러그인 OAuth 클라이언트 조정 대기 중",
  "uiText.retryClientList": "클라이언트 목록 재시도",
  "uiText.managedApplications": "관리형 애플리케이션",
  "uiText.managedByScryer": "Scryer에서 관리",
  "uiText.customApplications": "사용자 지정 애플리케이션",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "등록된 사용자 지정 OAuth 애플리케이션이 없습니다.",
  "uiText.displayName": "표시 이름",
  "uiText.hTTPSCallbackURLs": "HTTPS 콜백 URL",
  "uiText.oneExactHTTPSURLPerLine": "한 줄에 정확한 HTTPS URL 하나.",
  "uiText.multiFactorAuthentication": "다단계 인증",
  "uiText.local": "· 로컬",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "설정하려면 선택한 Emby Connect 사용자가 로컬 관리자여야 합니다.",
  "uiText.embyConnectUsernameOrEmail": "Emby Connect 사용자 이름 또는 이메일",
  "uiText.embyServer": "Emby 서버",
  "uiText.remote": "· 원격",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "사용자가 Emby Connect로 로그인하도록 허용",
  "uiText.testConnect": "Connect 테스트",
  "uiText.defaultPermissions": "기본 권한",
  "uiText.allowed": "허용됨",
  "uiText.denied": "거부됨",
  "uiText.aPIKeys": "API 키",
  "uiText.copyThisKeyNow": "지금 이 키를 복사하세요",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "보안을 위해 Scryer는 이 키를 다시 표시하지 않습니다.",
  "uiText.copyKey": "키 복사",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "현재 보안 정책에 따라 API 키 생성이 비활성화되어 있습니다.",
  "uiText.loadingAPIKeys": "API 키를 불러오는 중…",
  "uiText.noAPIKeysYet": "아직 API 키가 없습니다.",
  "uiText.expires": "만료",
  "uiText.sponsorButton": "후원 버튼",
  "uiText.showTheSponsorLinkInTheNavigationFooter":
    "탐색 바닥글에 후원 링크를 표시합니다.",
  "uiText.connectedApps": "연결된 앱",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "사용자 본인으로 Scryer에 접근하도록 승인된 OAuth 통합입니다.",
  "uiText.noConnectedApps": "연결된 앱이 없습니다.",
  "uiText.authorized": "승인:",
  "uiText.lastUsed": "마지막 사용:",
  "uiText.revoke": "폐기",
  "uiText.linkEmbyAccount": "Emby 계정 연결",
  "uiText.verifyAccountSecurity": "계정 보안 확인",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "패스키, TOTP 또는 복구 코드를 관리하기 전에 현재 인증 요소를 확인하세요.",
  "uiText.tOTPOrRecoveryCode": "TOTP 또는 복구 코드",
  "uiText.verifyPassword": "비밀번호 확인",
  "uiText.verifyWithPasskey": "패스키로 확인",
  "uiText.verifyCode": "코드 확인",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "이 계정에는 사용할 수 있는 재인증 요소가 없습니다. 로그아웃했다가 다시 로그인한 다음 계정 보안 변경을 재시도하세요.",
  "uiText.managedByThePackAuthor": "팩 작성자가 관리합니다.",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "미디어 서버(예: Jellyfin)에 알리려면 먼저 다음을 만드세요:",
  "uiText.mediaServerConnection": "미디어 서버 연결",
  "uiText.enterDetailsManually": "세부 정보 직접 입력",
  "uiText.bundle": "번들",
  "uiText.filesystem": "파일 시스템",
  "uiText.serviceHealth": "서비스 상태",
  "uiText.datastore": "데이터 저장소",
  "uiText.migration": "마이그레이션",
  "uiText.indexerStatsLast24h": "인덱서 통계(최근 24시간)",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "횟수는 Scryer가 보내는 요청을 기준으로 합니다. Prowlarr 하위 인덱서 횟수에는 Prowlarr가 내부적으로 보내는 요청이 포함되지 않습니다.",
  "uiText.lastQuery": "마지막 쿼리:",
  "uiText.observedCallsToday": "오늘 관찰된 호출:",
  "uiText.since": "(시작:",
  "uiText.observedSince": "관찰 시작",
  "uiText.searchRuns": "검색 실행:",
  "uiText.failed": "실패)",
  "uiText.providerAPIUsage": "제공자 API 사용량:",
  "uiText.providerGrabUsage": "제공자 받기 사용량:",
  "uiText.noIndexerActivityInTheLast24Hours":
    "최근 24시간 동안 인덱서 활동이 없습니다.",
  "uiText.eventsLoaded": "개 이벤트 불러옴",
  "uiText.movie": "영화",
  "uiText.wantedItem": "찾는 항목",
  "uiText.confirmItSYou": "본인 확인",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "로그인을 마치려면 등록된 인증 요소를 완료하세요.",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead":
    "대신 인증 앱 또는 복구 코드 사용",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "패스키를 사용할 수 없나요? 계정을 복구하려면 관리자에게 문의하세요.",
  "uiText.backToSignIn": "로그인으로 돌아가기",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "패스키 또는 인증 앱으로 계정을 보호하세요.",
  "uiText.createAPasskey": "패스키 만들기",
  "uiText.useAnAuthenticatorAppInstead": "대신 인증 앱 사용",
  "uiText.keepMeSignedIn": "로그인 상태 유지",
  "uiText.signInWithEmby": "Emby로 로그인",
  "uiText.completingAuthorization": "승인을 완료하는 중…",
  "uiText.scopes": "범위",
  "uiText.libraryAccess": "라이브러리 접근",
  "uiText.jellyfinAccountLinking": "Jellyfin 계정 연결",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "계정 연결이 허용되지 않음: 적합한 Jellyfin 연결이 없습니다.",
  "uiText.retryValidation": "검증 재시도",
  "uiText.deny": "거부",
  "uiText.isReadyToApply": "적용할 준비가 되었습니다.",
  "uiText.installedRulePacks": "설치된 규칙 팩",
  "uiText.pack": "팩",
  "uiText.lastUpdated": "마지막 업데이트",
  "uiText.autoUpdate": "자동 업데이트",
  "uiText.available": "사용 가능",
  "uiText.updateFailed": "업데이트 실패",
  "uiText.check": "확인",
  "uiText.removedUpstream": "업스트림에서 제거됨",
  "uiText.serviceIsRestarting": "서비스를 재시작하는 중…",
  "uiText.noArt": "아트 없음",
  "uiText.loadingView": "보기를 불러오는 중…",
  "uiText.loadingLibrary": "라이브러리를 불러오는 중...",
  "uiText.checkingYourTitlesAndLibrarySetup":
    "타이틀과 라이브러리 설정을 확인하는 중입니다.",
  "uiText.currentDownload": "현재 다운로드:",
  "uiText.state": "상태:",
  "uiText.pageNotFound": "페이지를 찾을 수 없음",
  "uiText.thePageYouRequestedDoesNotExist": "요청한 페이지가 없습니다.",
  "uiText.goToHome": "홈으로 이동",
  "uiText.liveServiceOutput": "실시간 서비스 출력",
  "uiText.buffered": "버퍼됨",
  "uiText.line": "줄",
  "uiText.streamLive": "실시간",
  "uiText.streamDisconnected": "연결 끊김",
  "uiText.liveTailNotice":
    "실시간 모드에서는 버퍼된 항목 {{buffered}}개 중 최근 {{shown}}줄을 표시합니다. 더 많은 기록을 보려면 일시 중지하거나 필터링하세요.",
  "uiText.shown": "표시됨 ·",
  "uiText.matching": "일치",
  "uiText.noLogsAvailableYet": "아직 로그가 없습니다.",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "이 레거시 텍스트 로그 줄에는 JSON 이벤트 페이로드가 없습니다.",
  "uiText.aPIExplorerIsUnavailable": "API 탐색기를 사용할 수 없습니다.",
  "uiText.home": "홈",
  "uiText.managedTRaSHGuides": "관리형 TRaSH Guides",
  "uiText.scoreOnlyLocalePackFor": "점수 전용 로캘 팩:",
  "routeError.notFoundDetail": "찾는 페이지가 없거나 이동되었습니다.",
  "routeError.requestFailed": "요청 실패",
  "routeError.serverStatus": "서버가 오류를 반환했습니다({{status}}).",
  "routeError.somethingWrong": "문제가 발생했습니다",
  "routeError.unexpected": "예기치 않은 오류",
  "routeError.unknownDetail":
    "이 페이지를 불러오는 중 알 수 없는 오류가 발생했습니다.",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "스코어링 미리 보기 전용입니다. 이 규칙을 저장하거나, 다운로드를 허용하거나, 기록을 만들지 않습니다.",
  "rules.previewDraftSafety":
    "스코어링 미리 보기 전용입니다. 이 초안을 저장하거나, 다운로드를 허용하거나, 기록을 만들지 않습니다.",
  "uiAttr.18_and_over": "18세 이상",
  "uiAttr.My_Indexer": "내 인덱서",
  "uiAttr.Select_provider": "제공자 선택",
  "uiAttr.My_Download_Client": "내 다운로드 클라이언트",
  "uiAttr.Social_links": "소셜 링크",
  "uiAttr.Cancel_import": "가져오기 취소",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "대기 중이거나 진행 중인 가져오기를 중지합니다. 원본 파일은 보존되며 임시 가져오기 출력만 제거됩니다.",
  "uiAttr.Calendar_monitoring_filter": "캘린더 모니터링 필터",
  "uiAttr.Calendar_media_types": "캘린더 미디어 유형",
  "uiAttr.Refresh_requests": "요청 새로 고침",
  "uiAttr.Request_filters": "요청 필터",
  "uiAttr.Level": "수준",
  "uiAttr.Filter_log_text": "로그 텍스트 필터...",
  "uiAttr.App": "앱",
  "uiAttr.Replace_in_progress_download": "진행 중인 다운로드를 교체할까요?",
  "uiAttr.API_explorer": "API 탐색기",
  "uiAttr.Search_movies_shows_and_anime": "영화, 쇼, 애니메이션 검색",
  "uiAttr.Library_title": "라이브러리 타이틀",
  "uiAttr.Episode": "에피소드",
  "uiAttr.Unknown": "알 수 없음",
  "uiAttr.New_API_key": "새 API 키",
  "uiAttr.e_g_Home_automation": "예: 홈 자동화",
  "uiAttr.Expires": "만료",
  "uiAttr.Revoke_API_key": "API 키를 폐기할까요?",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL": "Jellyfin 플러그인 콜백 URL 복사",
  "uiAttr.Example_integration": "예시 통합",
  "uiAttr.Enabled": "활성화됨",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "비활성화하면 이 애플리케이션의 기존 권한 부여와 토큰이 모두 즉시 폐기됩니다.",
  "uiAttr.Delete_OAuth_application": "OAuth 애플리케이션을 삭제할까요?",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "이 애플리케이션을 삭제하면 기존 OAuth 권한 부여와 토큰이 즉시 폐기됩니다. 이 작업은 되돌릴 수 없습니다.",
  "uiAttr.Copy_OAuth_client_ID": "OAuth 클라이언트 ID 복사",
  "uiAttr.Current_password": "현재 비밀번호",
  "uiAttr.TOTP_or_recovery_code": "TOTP 또는 복구 코드",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "API 키를 시스템 설정 권한 사용자로 제한",
  "uiAttr.Require_MFA_for_Emby_login": "Emby 로그인에 MFA 필요",
  "uiAttr.Show_Sponsor_button": "후원 버튼 표시",
  "uiAttr.Permissions": "권한",
  "uiAttr.Block_releases_over_100_GiB": "100GiB 초과 릴리스 차단",
  "uiAttr.My_Webhook": "내 웹훅",
  "uiAttr.Installed_rule_packs": "설치된 규칙 팩",
  "uiAttr.Apply_rule_pack_update": "규칙 팩 업데이트 적용",
  "uiAttr.Uninstall_rule_pack": "규칙 팩 제거",
  "uiAttr.Select_a_server": "서버 선택",
  "uiAttr.Preparing_authorization": "승인 준비 중",
  "uiAttr.Granted_scopes": "부여된 범위",
  "uiAttr.Authenticator_or_recovery_code": "인증 앱 또는 복구 코드",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "인증 앱의 코드 또는 복구 코드를 입력하세요.",
  "catalog.summary.movie": "타이틀 {{formattedCount}}개",
  "catalog.summary.movies": "타이틀 {{formattedCount}}개",
  "catalog.summary.series": "시리즈 {{formattedCount}}개",
  "catalog.summary.anime": "애니메이션 {{formattedCount}}개",
  "requests.queueTitle": "요청 대기열",
  "requests.type.label": "요청 유형",
  "requests.type.all": "모든 유형",
  "requests.type.title": "작품 요청",
  "requests.type.reports": "불량 파일 신고",
  "requests.type.report": "불량 파일 신고",
  "requests.loadOlderReports": "이전 신고 불러오기",
  "requests.noMatchingQueueItems": "이 필터와 일치하는 대기열 항목이 없습니다.",
  "requests.myTitle": "내 요청",
  "requests.myCopy":
    "Scryer에 요청한 타이틀을 확인하세요. 이용할 수 있게 되면 알림을 받습니다.",
  "requests.facetFilter.label": "미디어 유형",
  "requests.status.dismissed": "닫힘",
  "label.movie": "영화",
  "label.all": "전체",
  "calendar.locale": "ko",
  "calendar.today": "오늘",
  "calendar.month": "월",
  "calendar.week": "주",
  "calendar.type.anime": "애니메이션",
  "calendar.type.movie": "영화",
  "calendar.type.series": "시리즈",
  "calendar.notReleased": "미공개",
  "calendar.seasonEpisode": "시즌 {{season}}, 에피소드 {{episode}}",
  "calendar.episode": "에피소드 {{episode}}",
  "calendar.library": "라이브러리: {{library}}",
  "calendar.typeLabel": "유형: {{type}}",
  "calendar.notMonitored": "(모니터링 안 함)",
  "calendar.watchOptionsFor": "{{title}} 시청 옵션",
  "calendar.dateAtTime": "{{date}} {{time}}",
  "oauth.ui.OAuth_application_updated":
    "OAuth 애플리케이션을 업데이트했습니다.",
  "oauth.ui.OAuth_application_created": "OAuth 애플리케이션을 만들었습니다.",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "올바른 공개 HTTPS Jellyfin 기본 URL을 입력하세요.",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "여러 사용자 지정 OAuth 클라이언트가 정확히 이 Jellyfin 콜백을 사용합니다. 계속하기 전에 중복을 제거하세요.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "Jellyfin 플러그인 OAuth 클라이언트가 이미 구성되어 있습니다.",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "생성 결과가 확실하지 않습니다. 다시 생성하기 전에 OAuth 애플리케이션을 다시 불러옵니다.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "Jellyfin 플러그인 OAuth 클라이언트를 만들었습니다.",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "OAuth 애플리케이션을 삭제하고 권한 부여를 폐기했습니다.",
  "oauth.ui.reconciling_the_created_client": "생성된 클라이언트 조정 중",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "모호함: 여러 사용자 지정 클라이언트가 정확히 이 콜백을 사용합니다. 계속하기 전에 중복을 제거하세요",
  "oauth.ui.not_configured_for_this_callback": "이 콜백에 구성되지 않음",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "모호함: 이 공개 URL과 일치하는 적합한 Jellyfin 연결이 둘 이상입니다",
  "oauth.ui.connection_status_unavailable": "연결 상태를 확인할 수 없음",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "연결 바인딩을 확인하려면 공개 HTTPS URL을 입력하세요",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "계정 연결, API 키, 정확히 이 공개 URL을 갖춘 활성화된 Jellyfin 연결이 정확히 하나 필요합니다",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "정확한 콜백을 생성하려면 공개 HTTPS URL을 입력하세요.",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "Scryer 기본 제공 네이티브 콜백 정책을 사용합니다.",
  "oauth.ui.Register_an_application": "애플리케이션 등록",
  "oauth.ui.Save_application": "애플리케이션 저장",
  "oauth.ui.Create_application": "애플리케이션 만들기",
  "oauth.ui.Delete_application": "애플리케이션 삭제",
  "rules.template.freeleech-bonus.title": "프리리치 릴리스 우대",
  "rules.template.freeleech-bonus.description":
    "Torznab 인덱서의 프리리치 릴리스에 500점을 더합니다",
  "rules.template.halfleech-bonus.title": "하프리치 릴리스 우대",
  "rules.template.halfleech-bonus.description":
    "하프리치(다운로드 50%) 릴리스에 200점을 더합니다",
  "rules.template.well-seeded-bonus.title": "시드가 많은 토렌트 선호",
  "rules.template.well-seeded-bonus.description":
    "시더가 10명 이상인 릴리스는 우대하고 3명 미만인 릴리스는 감점합니다. 수치는 릴리스를 찾거나 받았을 때 인덱서가 표시한 값입니다",
  "rules.template.block-exe-torrents.title": ".exe 토렌트 금지",
  "rules.template.block-exe-torrents.description":
    "제목에 실행 파일 확장자가 있는 토렌트를 크게 감점합니다",
  "rules.template.prefer-web-dl.title": "WEBRip보다 WEB-DL 선호",
  "rules.template.prefer-web-dl.description":
    "WEB-DL 소스 릴리스에 100점을 더합니다",
  "rules.template.prefer-hevc.title": "HEVC 선호",
  "rules.template.prefer-hevc.description":
    "HEVC 릴리스에 100점을 더하고 4K의 x264는 200점 감점합니다",
  "rules.template.size-limits.title": "작은 릴리스 선호, 큰 릴리스 감점",
  "rules.template.size-limits.description":
    "5GiB 미만 릴리스는 우대하고 100GiB 초과는 -10000을 적용합니다",
  "rules.template.prefer-atmos-audio.title": "Atmos 오디오 선호",
  "rules.template.prefer-atmos-audio.description":
    "Atmos 릴리스에 작은 가산점을 주고 Atmos가 없으면 약간 감점합니다",
  "rules.template.release-group-scores.title": "릴리스 그룹 선호",
  "rules.template.release-group-scores.description":
    "나열한 그룹의 릴리스를 우대합니다. 대신 감점하려면 음수 점수를 사용하세요",
  "rules.template.block-old-releases.title": "1년보다 오래된 릴리스 감점",
  "rules.template.block-old-releases.description":
    "찾거나 받았을 때 365일보다 오래된 릴리스를 크게 감점합니다. 경과 기간은 받을 때 고정되므로 라이브러리에 있다고 해서 파일이 오래된 것으로 바뀌지 않습니다. 경과 기간을 알 수 없는 릴리스는 감점하지 않습니다",
  "rules.template.block-obfuscated-retagged.title":
    "난독화 또는 리태그 릴리스 감점",
  "rules.template.block-obfuscated-retagged.description":
    "정규화된 난독화 또는 리태그 신호가 있는 릴리스를 크게 감점합니다",
  "rules.template.block-hardcoded-subs.title": "하드코딩 자막 감점",
  "rules.template.block-hardcoded-subs.description":
    "하드코딩(번인) 자막이 있는 릴리스를 크게 감점합니다",
  "rules.category.All": "전체",
  "rules.category.Torrent": "토렌트",
  "rules.category.Quality": "품질",
  "rules.category.Size": "크기",
  "rules.category.Audio": "오디오",
  "rules.category.Groups": "그룹",
  "rules.category.Penalties": "감점",
  "jobs.builtin.LibraryScanMovies.name": "라이브러리 스캔: 영화",
  "jobs.builtin.LibraryScanMovies.description":
    "영화 라이브러리를 스캔하고 누락된 영화 파일을 가져옵니다.",
  "jobs.builtin.LibraryScanSeries.name": "라이브러리 스캔: 시리즈",
  "jobs.builtin.LibraryScanSeries.description":
    "시리즈 라이브러리를 스캔하고 에피소드 파일을 조정합니다.",
  "jobs.builtin.LibraryScanAnime.name": "라이브러리 스캔: 애니메이션",
  "jobs.builtin.LibraryScanAnime.description":
    "애니메이션 라이브러리를 스캔하고 에피소드 파일을 조정합니다.",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "백그라운드 라이브러리 새로 고침: 영화",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "새로 발견된 폴더나 파일을 위한 가벼운 영화 라이브러리 새로 고침입니다.",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "백그라운드 라이브러리 새로 고침: 시리즈",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "새 폴더와 추가된 파일 변경을 찾는 가벼운 시리즈 새로 고침입니다.",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name":
    "백그라운드 라이브러리 새로 고침: 애니메이션",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "새 폴더와 추가된 파일 변경을 찾는 가벼운 애니메이션 새로 고침입니다.",
  "jobs.builtin.ProwlarrSync.name": "Prowlarr 동기화",
  "jobs.builtin.ProwlarrSync.description":
    "활성화된 관리형 Prowlarr 상위 항목을 동기화하고 하위 인덱서를 조정합니다.",
  "jobs.builtin.RssSync.name": "RSS 동기화",
  "jobs.builtin.RssSync.description":
    "활성화된 인덱서에서 RSS 피드를 가져와 새 릴리스를 평가합니다.",
  "jobs.builtin.SubtitleSearch.name": "자막 검색",
  "jobs.builtin.SubtitleSearch.description":
    "모니터링 중인 미디어의 누락된 자막을 검색합니다.",
  "jobs.builtin.PluginRegistryRefresh.name": "플러그인 카탈로그 새로 고침",
  "jobs.builtin.PluginRegistryRefresh.description":
    "설치된 플러그인 카탈로그 메타데이터를 새로 고칩니다.",
  "jobs.builtin.Housekeeping.name": "유지 관리",
  "jobs.builtin.Housekeeping.description":
    "오래된 기록을 정리하고 만료된 아티팩트를 제거합니다.",
  "jobs.builtin.HealthChecks.name": "상태 점검",
  "jobs.builtin.HealthChecks.description":
    "구성된 시스템 상태 점검을 실행합니다.",
  "jobs.builtin.AutoBackup.name": "자동 백업",
  "jobs.builtin.AutoBackup.description":
    "매일 백업 스냅샷을 만들고 가장 최근에 성공한 자동 백업을 유지합니다.",
  "jobs.builtin.PendingReleaseProcessing.name": "대기 중 릴리스 처리",
  "jobs.builtin.PendingReleaseProcessing.description":
    "호환성용 작업입니다. 대기 중인 릴리스는 RSS 동기화 중에 다시 평가됩니다.",
  "jobs.builtin.StagedNzbPrune.name": "스테이징된 NZB 정리",
  "jobs.builtin.StagedNzbPrune.description":
    "만료된 스테이징 NZB 아티팩트를 정리합니다.",
  "jobs.builtin.FullHashBackfill.name": "전체 해시 백필",
  "jobs.builtin.FullHashBackfill.description":
    "중복 감지와 이동 검증에 비교 대상이 생기도록, 누락된 전체 파일 콘텐츠 해시를 천천히 계산합니다.",
  "jobs.builtin.DiscoverySync.name": "추천 동기화",
  "jobs.builtin.DiscoverySync.description":
    "로컬 추천의 최신 상태를 평가하고 SMG 추천 스냅샷을 새로 고칩니다.",
  "jobs.builtin.ArtworkEncoding.name": "아트워크 인코딩",
  "jobs.builtin.ArtworkEncoding.description":
    "대기 중인 아트워크를 야간에 인코딩합니다. 지금 실행은 야간 시간대를 무시합니다.",
  "jobs.builtin.TitleImageCacheRefresh.name": "타이틀 이미지 캐시 새로 고침",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "SMG에서 원격 아트워크 URL을 새로 고치고 로컬에서 처리한 타이틀 이미지를 다시 만듭니다.",
  "jobs.builtin.TitleDeletion.name": "타이틀 삭제",
  "jobs.builtin.TitleDeletion.description":
    "선택한 타이틀을 카탈로그에서 삭제합니다.",
  "jobs.builtin.LibraryDeletion.name": "라이브러리 삭제",
  "jobs.builtin.LibraryDeletion.description":
    "라이브러리를 삭제하고 그 타이틀을 카탈로그에서 제거하며, 디스크의 파일은 그대로 둡니다.",
  "jobs.builtin.TitleRename.name": "타이틀 이름 변경",
  "jobs.builtin.TitleRename.description":
    "선택한 타이틀의 파일 이름을 변경합니다.",
  "jobs.builtin.MediaFileRescore.name": "파일 점수 새로 고침",
  "jobs.builtin.MediaFileRescore.description":
    "선택한 파일을 현재 스코어링 규칙으로 평가합니다.",
  "jobs.builtin.MediaFileDeletion.name": "미디어 파일 삭제",
  "jobs.builtin.MediaFileDeletion.description":
    "디스크와 카탈로그에서 미디어 파일을 삭제합니다.",
  "jobs.builtin.RecycleBinRestore.name": "휴지통 복원",
  "jobs.builtin.RecycleBinRestore.description":
    "휴지통의 파일을 라이브러리로 복원합니다.",
  "jobs.builtin.RecycleBinPurge.name": "휴지통 비우기",
  "jobs.builtin.RecycleBinPurge.description":
    "선택한 휴지통 파일을 영구 삭제합니다.",
  "jobs.builtin.AcquisitionSearch.name": "획득 검색",
  "jobs.builtin.AcquisitionSearch.description":
    "선택한 찾는 항목/업그레이드 범위에 대한 수동 획득 검색입니다.",
  "jobs.builtin.ReleaseGrab.name": "릴리스 받기",
  "jobs.builtin.ReleaseGrab.description":
    "운영자가 선택한 릴리스 하나를 백그라운드에서 다운로드 클라이언트에 전달합니다.",
  "jobs.builtin.ApplicationUpgrade.name": "애플리케이션 업그레이드",
  "jobs.builtin.ApplicationUpgrade.description":
    "서명된 애플리케이션 업그레이드를 다운로드, 검증, 적용합니다.",
  "jobs.builtin.LifecycleRuleEvaluation.name": "수명 주기 규칙 평가",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "일정에 따라 요청 임대 기간을 시작하고 만료합니다. 각 수명 주기 규칙은 자체 일정에 따라 평가됩니다. 지금 실행하면 활성화된 모든 규칙을 평가하며 작업은 수행하지 않습니다.",
  "jobs.builtin.MediaServerSignalSync.name": "미디어 서버 신호 동기화",
  "jobs.builtin.MediaServerSignalSync.description":
    "활성화된 미디어 서버 연결에서 확인된 연결 계정의 재생 상태를 읽어 정규화된 시청 신호로 저장합니다.",
  "jobs.builtin.ListSync.name": "목록 동기화",
  "jobs.builtin.ListSync.description":
    "예정된 목록 구독을 읽은 다음, 각 목록 설정에 따라 타이틀을 추가, 요청 또는 기록합니다.",
  "jobs.builtin.LocationOperation.name": "위치 작업",
  "jobs.builtin.LocationOperation.description":
    "루트 또는 라이브러리 간에 타이틀 콘텐츠와 카탈로그 위치를 옮깁니다.",
  "jobs.builtin.ExternalRuleImport.name": "외부 규칙 가져오기",
  "jobs.builtin.ExternalRuleImport.description":
    "Sonarr 또는 Radarr 사용자 지정 형식이나 Maintainerr 규칙 그룹을 비활성화된 규칙으로 가져옵니다.",
  "jobs.builtin.DownloadImport.name": "다운로드 가져오기",
  "jobs.builtin.DownloadImport.description":
    "완료된 다운로드를 라이브러리로 가져옵니다.",
  "jobs.builtin.ManualImport.name": "수동 가져오기",
  "jobs.builtin.ManualImport.description":
    "수동 가져오기에서 선택한 파일을 가져옵니다.",
  "jobs.builtin.WantedWalk.name": "찾는 항목 순회",
  "jobs.builtin.WantedWalk.description":
    "검색할 때가 된 찾는 항목을 인덱서에서 검색합니다.",
  "jobs.builtin.PosterOverlayReconcile.name": "포스터 오버레이 갱신",
  "jobs.builtin.PosterOverlayReconcile.description":
    "안전 확인. 모든 포스터 오버레이를 해당 타이틀과 라이브러리에 맞게 최신 상태로 만듭니다.",
  "jobs.builtin.MediaServerPlaybackReconcile.name": "미디어 서버 재생 대조",
  "jobs.builtin.MediaServerPlaybackReconcile.description":
    "라이브러리의 타이틀과 에피소드를 각 미디어 서버의 항목과 매칭합니다.",
  "jobs.builtin.TitleHydration.name": "타이틀 메타데이터 새로 고침",
  "jobs.builtin.TitleHydration.description":
    "새로 고칠 때가 된 타이틀의 메타데이터를 가져옵니다.",
  "jobs.builtin.BackupRestore.name": "백업 복원",
  "jobs.builtin.BackupRestore.description":
    "업로드한 백업을 확인하거나, 다음 재시작 때 이 인스턴스의 데이터를 대체하도록 준비합니다.",
  "jobs.builtin.InteractiveReleaseSearch.name": "대화형 검색",
  "jobs.builtin.InteractiveReleaseSearch.description":
    "한 타이틀 또는 입력한 검색어의 릴리스를 인덱서에서 검색합니다.",
  "jobs.builtin.ExternalImportWarmup.name": "가져오기 원본 읽기",
  "jobs.builtin.ExternalImportWarmup.description":
    "가져오기 전에 Sonarr, Radarr 또는 Prowlarr에서 타이틀과 설정을 읽습니다.",
  "jobs.builtin.Transcode.name": "트랜스코드",
  "jobs.builtin.Transcode.description":
    "트랜스코드 프로필로 미디어 파일 하나를 다시 인코딩합니다.",
  "jobs.builtin.CustomJob.name": "사용자 지정 작업",
  "jobs.builtin.CustomJob.description":
    "사용자 정의 스크립트를 자체 일정에 따라 실행합니다.",
  "jobs.builtinText.Manual_only": "수동 전용",
  "jobs.builtinText.Daily_at_configured_local_time": "구성된 현지 시각에 매일",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "매일 보조 실행이 있는 동적 추천 평가기",
  "jobs.scheduleText.intervalInWindow":
    "{{interval}}, 호스트 현지 시각 {{start}}–{{end}}",
  "jobs.builtinText.Re_evaluated_during_RSS_sync": "RSS 동기화 중에 다시 평가",
  "jobs.scheduleText.indexerPaced":
    "인덱서별로 스케줄러가 조절(목표 {{minutes}}분)",
  "jobs.builtinText.Based_on_subtitle_settings_interval": "자막 설정 간격 기준",
  "jobs.scheduleText.overlaySettings":
    "오버레이 동기화 설정 기준, 호스트 현지 시각 {{start}}–{{end}}",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "대기 중인 아트워크를 인코딩합니다. 지금 실행은 야간 시간대를 무시합니다. 대기 중인 아트워크를 기다리는 중입니다.",
  "providerConfig.Known_provider": "알려진 제공자",
  "providerConfig.Base_URL": "기본 URL",
  "providerConfig.API_Key": "API 키",
  "providerConfig.API_key": "API 키",
  "providerConfig.API_Path": "API 경로",
  "providerConfig.API_path": "API 경로",
  "providerConfig.Host": "호스트",
  "providerConfig.Hostname": "호스트 이름",
  "providerConfig.Port": "포트",
  "providerConfig.Username": "사용자 이름",
  "providerConfig.Password": "비밀번호",
  "providerConfig.Category": "카테고리",
  "providerConfig.Categories": "카테고리",
  "providerConfig.Tags": "태그",
  "providerConfig.Priority": "우선순위",
  "providerConfig.Default": "기본값",
  "providerConfig.Custom": "사용자 지정",
  "providerConfig.None": "없음",
  "providerConfig.Timeout": "시간 제한",
  "providerConfig.Request_timeout": "요청 시간 제한",
  "providerConfig.Use_SSL": "SSL 사용",
  "providerConfig.Verify_SSL": "SSL 확인",
  "providerConfig.Verify_SSL_certificate": "SSL 인증서 확인",
  "providerConfig.URL_Base": "URL 기본 경로",
  "providerConfig.URL_base": "URL 기본 경로",
  "providerConfig.URL_Path": "URL 경로",
  "providerConfig.Download_directory": "다운로드 디렉터리",
  "providerConfig.Completed_directory": "완료 디렉터리",
  "providerConfig.Polling_interval": "폴링 간격",
  "providerConfig.Rate_limit": "속도 제한",
  "providerConfig.Search_limit": "검색 제한",
  "providerConfig.Page_size": "페이지 크기",
  "providerConfig.Proxy": "프록시",
  "providerConfig.Enable_RSS": "RSS 활성화",
  "providerConfig.Enable_search": "검색 활성화",
  "providerConfig.Seed_ratio": "시드 비율",
  "providerConfig.Seed_time": "시드 시간",
  "providerConfig.Minimum_seeders": "최소 시더",
  "providerConfig.about": "{{label}} 정보",
  "providerConfig.browse": "{{label}} 찾아보기",
  "providerConfig.select": "{{label}} 선택",
  "jobs.artworkWindow":
    "호스트 현지 시각 매일 {{start}}–{{end}}, 현재 호스트 시각 {{clock}}",
  "uiAttr.Replace_download": "다운로드 교체",
  "uiAttr.Keep_current": "현재 유지",
  "uiAttr.Revoke_key": "키 폐기",
  "uiAttr.Cancel": "취소",
  "uiAttr.All": "전체",
  "uiAttr.Global": "전역",
  "uiAttr.Apply_update": "업데이트 적용",
  "uiAttr.Uninstall": "제거",
  "uiAttr.Back": "뒤로",
  "permissions.MANAGE_USERS": "사용자 관리",
  "permissions.MANAGE_PERMISSIONS": "권한 관리",
  "permissions.MANAGE_SYSTEM_SETTINGS": "시스템 설정 관리",
  "permissions.MANAGE_CATALOG_SETTINGS": "카탈로그 설정 관리",
  "permissions.MANAGE_LISTS": "목록 관리",
  "permissions.VIEW": "보기",
  "permissions.MANAGE_TITLES": "타이틀 관리",
  "permissions.RESOLVE_IMPORTS": "가져오기 해결",
  "permissions.MANAGE_LIBRARY": "라이브러리 관리",
  "permissions.REQUEST": "요청",
  "permissions.AUTO_APPROVE_REQUESTS": "요청 자동 승인",
  "permissions.MANAGE_SUBTITLES": "자막 관리",
  "permissions.selectAll": "모두 선택",
  "permissions.unselectAll": "모두 선택 해제",
  "permissions.includedBy": "{{permission}}에 포함됨",
  "permissions.facet.MOVIE": "영화",
  "permissions.facet.SERIES": "시리즈",
  "permissions.facet.ANIME": "애니메이션",
  "apiKeys.ui.Revoked": "폐기됨",
  "apiKeys.ui.Expired": "만료됨",
  "apiKeys.ui.Policy_disabled": "정책으로 비활성화됨",
  "apiKeys.ui.Active": "활성",
  "apiKeys.ui.Enter_a_name_for_this_API_key": "이 API 키의 이름을 입력하세요.",
  "apiKeys.ui.API_key_copied": "API 키를 복사했습니다",
  "apiKeys.ui.Copy_API_key": "API 키 복사",
  "apiKeys.ui.30_days": "30일",
  "apiKeys.ui.90_days": "90일",
  "apiKeys.ui.1_year": "1년",
  "apiKeys.ui.Never": "안 함",
  "apiKeys.ui.Creating": "만드는 중…",
  "apiKeys.ui.Create_API_key": "API 키 만들기",
  "apiKeys.ui.Revoking": "폐기하는 중…",
  "apiKeys.ui.Revoke": "폐기",
  "jobs.artworkWait.nightly":
    "대기 중인 아트워크를 인코딩합니다. 지금 실행은 야간 시간대를 무시합니다. 야간 시간대를 기다리는 중입니다.",
  "jobs.artworkWait.scan":
    "대기 중인 아트워크를 인코딩합니다. 지금 실행은 야간 시간대를 무시합니다. 라이브러리 스캔을 기다리는 중입니다.",
  "jobs.artworkWait.retry":
    "대기 중인 아트워크를 인코딩합니다. 지금 실행은 야간 시간대를 무시합니다. 작업 오류 후 1분 뒤 다시 시도하기 위해 기다리는 중입니다.",
  "jobs.artworkWait.repeatedErrors":
    "대기 중인 아트워크를 인코딩합니다. 지금 실행은 야간 시간대를 무시합니다. 작업 오류가 반복되어 다음 시간대나 새 아트워크를 기다리는 중입니다.",
  "auth.mfaVerify": "확인",
  "auth.mfaVerifying": "확인하는 중",
  "oauth.authorizeClient": "{{name}} 승인",
  "oauth.authorizeIntegration": "통합 승인",
  "oauth.authorize": "승인",
  "oauth.authorizeAsAnonymous": "익명으로 승인",
  "oauth.ui.ready": "준비됨",
  "oauth.ui.exactCallback": "정확한 콜백: {{url}}",
  "oauth.ui.editApplication": "{{name}} 편집",
  "apiKeys.ui.Action": "작업",
  "apiKeys.ui.Managed": "관리형",
  "apiKeys.ui.Actor": "행위자",
  "apiKeys.ui.Created": "생성됨",
  "apiKeys.ui.Last_used": "마지막 사용",
  "apiKeys.ui.revokeDescription":
    "“{{label}}”은(는) 즉시 작동을 멈춥니다. 이 작업은 되돌릴 수 없습니다.",
  "routeError.serverStatusText":
    "서버가 오류를 반환했습니다({{status}} {{statusText}}).",
  "routeError.technicalDetails": "기술 세부 정보",
  "routeError.retry": "재시도",
  "mediaFile.bitDepthValue": "{{depth}}비트",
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
  "setup.fetchingMonitoredStatus": "모니터링 상태를 가져오는 중…",
  "setup.fetchingMonitoredStatusDetail":
    "백그라운드에서 인스턴스로부터 각 타이틀의 모니터링 상태를 가져오고 있습니다.",
  "setup.monitoredStatusSynced": "모니터링 상태 동기화됨",
  "setup.monitoredStatusSyncedDetail":
    "모든 타이틀의 모니터링 상태를 인스턴스에서 가져왔습니다.",
  "setup.importGateHint":
    "모니터링 상태 동기화가 끝나야 가져오기를 완료할 수 있습니다.",
  "setup.importGateDoneHint": "완료 — 이제 가져오기를 끝낼 수 있습니다.",
  "setup.titlesFetched": "타이틀 {{fetched}} / {{total}}",
  "setup.importWarmupFailedTitle": "모니터링 상태 동기화 실패",
  "setup.importWarmupFailedDetail":
    "Scryer가 인스턴스에서 모니터링 상태를 끝까지 가져오지 못했습니다. 연결을 확인하고 다시 시도하세요.",
  "setup.importWarmupRetrying": "동기화를 다시 시작하는 중…",
  "setup.importWarmupSessionExpiredTitle": "가져오기 준비 만료됨",
  "setup.importWarmupSessionExpired":
    "가져오기 준비를 더 이상 사용할 수 없습니다. Scryer가 다시 시작되었거나 너무 오래 유휴 상태였을 수 있습니다. 새 가져오기를 시작하려면 인스턴스에 다시 연결하세요.",
  "setup.importReconnect": "다시 연결",
  "setup.applyingImport": "가져오기를 적용하는 중…",
  "setup.applyingImportDetail":
    "가져온 모니터링 상태를 라이브러리에 기록하고 있습니다. 페이지를 떠나도 계속 실행됩니다.",
  "setup.importApplied": "가져오기 적용됨",
  "setup.importAppliedDetail":
    "가져온 모든 타이틀의 모니터링 상태를 라이브러리에 기록했습니다.",
  "setup.importFinalizeFailedTitle": "가져오기를 완료하지 못했습니다",
  "setup.importFileEvidence":
    "{{source}}에서 파일 {{direct}}개의 릴리스 정보를 직접, {{history}}개는 다운로드 기록을 통해 제공했습니다.",
  "setup.importFileEvidencePartial":
    "일부 파일 정보나 다운로드 기록을 읽을 수 없습니다. 스캔은 사용 가능한 릴리스 정보를 사용합니다.",
  "settings.libraryScanArrEvidence":
    "릴리스 정보는 파일 {{direct}}개는 Arr 파일에서, {{history}}개는 연결된 기록에서 가져왔습니다. 건너뛴 충돌: {{conflicts}}개.",
  "setup.titlesApplied": "타이틀 {{applied}} / {{total}}",
  "setup.importUnmappedRootsNotice":
    "감지된 일부 소스 폴더에 아직 라이브러리가 필요합니다. 완료하기 전에 라이브러리 단계로 돌아가 매핑하세요.",
  "qualityProfile.decisionOrder": "판정 순서",
  "qualityProfile.decisionOrderInfo":
    "두 릴리스가 모두 이 프로필을 통과하면 Scryer는 위에서부터 이 단계를 확인합니다. 둘을 처음으로 구분하는 단계가 결정합니다. 점수는 항상 마지막에 결정합니다.",
  "qualityProfile.decisionGateQualityTier": "품질 티어",
  "qualityProfile.decisionGateQualityTierDescription":
    "이 프로필의 품질 선호 순서에서 더 위에 있는 티어의 릴리스가 이깁니다.",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "같은 티어, 같은 릴리스 그룹 안에서는 더 새로운 PROPER 또는 REPACK이 이깁니다.",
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
    "품질 티어 단계가 없으면 낮은 티어의 릴리스가 높은 티어의 파일을 대체할 수 있고, 컷오프 티어는 적용되지 않습니다. 업그레이드 검색은 컷오프 점수로만 멈추며, 컷오프 점수도 없으면 파일이 있는 즉시 프로필이 충족됩니다.",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "언어 단계가 품질 티어보다 앞에 있어, 선호 언어의 낮은 티어 릴리스가 높은 티어의 파일을 대체할 수 있습니다.",
  "qualityProfile.decisionNoteRevisionAbsent":
    "PROPER/REPACK 단계가 없으면 PROPER 및 REPACK 릴리스는 자동으로 우선되지 않습니다. 점수 규칙으로는 여전히 가산할 수 있습니다.",
  "qualityProfile.decisionNoteLanguageGates":
    "언어 단계는 라이브러리에 선호 또는 선택 오디오 언어가 설정된 경우에만 효과가 있습니다.",
  "qualityProfile.cutoffTierNotApplicable":
    "판정 순서에 품질 티어 단계가 없으면 적용되지 않습니다.",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "품질 프로필의 판정 순서에서 각 단계는 한 번만 사용할 수 있습니다.",
  "qualityProfile.qualityPreferenceHelp":
    "선호도가 가장 높은 항목이 먼저입니다. 릴리스는 판정 순서의 품질 티어 단계에서 이 순서로 비교됩니다. 새 티어는 가장 낮은 선호도로 추가됩니다.",
  "qualityProfile.moveQualityTierUp": "{{value}} 위로 이동",
  "qualityProfile.moveQualityTierDown": "{{value}} 아래로 이동",
  "qualityProfile.dragQualityTier": "끌어서 {{value}} 순서 변경",
  "qualityProfile.decidedBy": "결정 단계: {{step}}",
  "qualityProfile.cutoffScore": "컷오프 점수",
  "qualityProfile.cutoffScoreInfo":
    "디스크의 파일이 이 점수에 도달하면 프로필은 업그레이드 검색을 멈춥니다. 컷오프 점수를 쓰지 않으려면 비워 두세요.",
  "qualityProfile.cutoffScorePlaceholder": "컷오프 점수 없음",
  "qualityProfile.decisionStepDrag": "드래그하여 {{value}} 순서 변경",
  "qualityProfile.decisionStepMoveUp": "{{value}} 위로 이동",
  "qualityProfile.decisionStepMoveDown": "{{value}} 아래로 이동",
  "ruleOutput.lifecycle.add_tags": "태그 추가",
  "ruleOutput.lifecycle.remove_tags": "태그 제거",
  "ruleOutput.lifecycle.set_quality_profile": "품질 프로필 변경",
  "ruleOutput.lifecycle.monitor": "모니터링",
  "ruleOutput.lifecycle.search": "검색",
  "ruleOutput.lifecycle.fetch_subtitles": "자막 가져오기",
  "ruleOutput.lifecycle.move_to_library": "라이브러리로 이동",
  "ruleOutput.lifecycle.move_to_root": "루트 폴더로 이동",
  "ruleOutput.lifecycle.unmonitor": "모니터링 해제",
  "ruleOutput.lifecycle.delete_files": "파일 삭제",
  "ruleOutput.lifecycle.delete_title": "타이틀 및 파일 삭제",
  "ruleOutput.lifecycle.notify": "알림",
  "ruleOutput.lifecycle.monitor_season": "시즌 모니터링",
  "ruleOutput.lifecycle.fetch_season_subtitles": "시즌 자막 가져오기",
  "ruleOutput.lifecycle.unmonitor_season": "시즌 모니터링 해제",
  "ruleOutput.lifecycle.delete_season_files": "시즌 파일 삭제",
  "ruleOutput.lifecycle.notify_season": "시즌 알림",
  "ruleOutput.lifecycle.monitor_episode": "에피소드 모니터링",
  "ruleOutput.lifecycle.fetch_episode_subtitles": "에피소드 자막 가져오기",
  "ruleOutput.lifecycle.unmonitor_episode": "에피소드 모니터링 해제",
  "ruleOutput.lifecycle.delete_episode_files": "에피소드 파일 삭제",
  "ruleOutput.lifecycle.notify_episode": "에피소드 알림",
  "ruleOutput.lifecycle.transcode": "트랜스코딩",
  "ruleOutput.lifecycle.transcode.keep": "원본 유지",
  "ruleOutput.lifecycle.transcode.replace": "원본 교체",
  "ruleOutput.lifecycle.transcode_keep": "트랜스코딩하고 원본 유지",
  "ruleOutput.lifecycle.transcode_replace": "트랜스코딩하고 원본 교체",
  "ruleOutput.lifecycle.transcode_season_keep":
    "시즌을 트랜스코딩하고 원본 유지",
  "ruleOutput.lifecycle.transcode_season_replace":
    "시즌을 트랜스코딩하고 원본 교체",
  "ruleOutput.lifecycle.transcode_episode_keep":
    "에피소드를 트랜스코딩하고 원본 유지",
  "ruleOutput.lifecycle.transcode_episode_replace":
    "에피소드를 트랜스코딩하고 원본 교체",
  "ruleSubject.lifecycle.title": "타이틀",
  "ruleSubject.lifecycle.season": "시즌",
  "ruleSubject.lifecycle.episode": "에피소드",
  "ruleOutput.lifecycle.notify.placeholder": "알림 텍스트",
  "ruleOutput.request.approve": "승인",
  "ruleOutput.request.deny": "거부",
  "ruleOutput.request.manual": "검토 보류",
  "ruleOutput.request.set_quality_profile": "품질 프로필",
  "ruleOutput.request.set_lease_days": "임대 기간",
  "ruleOutput.request.set_lease_days.placeholder": "일수 또는 영구 보관은 0",
  "ruleOutput.request.set_monitor": "모니터링",
  "ruleOutput.request.set_monitor_seasons": "모니터링 시즌",
  "ruleOutput.request.set_monitor_seasons.placeholder":
    "쉼표로 구분한 시즌 번호",
  "ruleOutput.request.set_required_audio_languages": "필수 오디오 언어",
  "ruleOutput.request.set_preferred_audio_languages": "선호 오디오 언어",
  "ruleOutput.request.disable_quality_profiles": "품질 프로필 끄기",
  "ruleOutput.request.add_tags": "태그 추가",
  "ruleOutput.request.notify": "알림",
  "ruleOutput.request.mark_bad": "파일 불량 표시",
  "ruleOutput.request.reject_report": "신고 거부",
  "ruleOutput.request.notify.placeholder": "알림 텍스트",
  "ruleOutput.request.reasons": "이유 코드",
  "ruleOutput.request.reasons.placeholder": "한 줄에 이유 코드 하나",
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
  "tours.onboarding.welcome.requesterBody":
    "볼 만한 작품을 찾아 요청하세요. 간단히 둘러보겠습니다. 언제든지 건너뛸 수 있습니다.",
  "tours.onboarding.search.title": "무엇이든 검색",
  "tours.onboarding.search.body":
    "어디서든 타이틀, 설정, 작업을 찾을 수 있습니다. ⌘K 또는 Ctrl+K를 눌러 키보드로 검색을 여세요.",
  "tours.onboarding.search.requesterBody":
    "어디서나 작품을 찾아 요청하세요. ⌘K 또는 Ctrl+K를 누르면 키보드로 검색을 열 수 있습니다.",
  "tours.onboarding.libraries.title": "라이브러리",
  "tours.onboarding.libraries.body":
    "영화, 시리즈, 애니메이션마다 라이브러리가 있어 보유한 것, 없는 것, 받는 중인 것을 보여 줍니다.",
  "tours.onboarding.discover.title": "탐색과 요청",
  "tours.onboarding.discover.body":
    "라이브러리를 바탕으로 한 추천을 둘러보고 타이틀을 요청한 뒤, 각 요청은 요청 메뉴에서 확인하세요.",
  "tours.onboarding.discover.requesterBody":
    "추천 작품을 둘러보고 요청한 뒤 내 요청에서 진행 상황을 확인하세요.",
  "tours.onboarding.lists.title": "목록",
  "tours.onboarding.lists.body":
    "Trakt나 Plex 관심 목록 같은 제공자의 목록을 팔로우하세요. Scryer가 동기화를 유지하고 해당 타이틀을 추가하거나 요청합니다.",
  "tours.onboarding.activity.title": "활동",
  "tours.onboarding.activity.body":
    "진행 중인 다운로드와 가져오기, 그리고 결정이 필요한 항목을 보여 줍니다.",
  "tours.onboarding.indexers.title": "인덱서와 다운로드 클라이언트",
  "tours.onboarding.indexers.body":
    "릴리스를 찾으려면 인덱서가 하나 이상, 받으려면 다운로드 클라이언트가 필요합니다. 다운로드 클라이언트는 메뉴의 다음 항목입니다.",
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
    "그랩, 가져오기 등 주의가 필요한 모든 일을 원하는 곳에서 받아 보세요. 서비스마다 채널을 추가한 다음, 무엇을 알릴지 구독을 추가하세요. 서비스는 이 페이지 옆의 플러그인 패널에서 가져옵니다. Jellyfin / Silo, Plex, Emby도 그곳에 있습니다. 미디어 서버에 이미 연결되어 있어도, 가져오기 후 서버가 새로 고쳐지는 것은 해당 플러그인을 설치한 뒤부터입니다.",
  "tours.onboarding.plugins.title": "플러그인",
  "tours.onboarding.plugins.body":
    "플러그인은 인덱서, 다운로드 클라이언트, 알림 서비스를 추가합니다. 여기서 설치하고 업데이트하세요.",
  "tours.release0240.welcome.title": "Scryer 0.24.0의 새로운 기능",
  "tours.release0240.welcome.body":
    "이번 릴리스의 주요 추가 기능을 간단히 살펴봅니다. 언제든지 건너뛸 수 있습니다.",
  "tours.release0240.qualityProfiles.title": "한 타이틀을 여러 품질로 보관",
  "tours.release0240.qualityProfiles.body":
    "이제 라이브러리는 같은 타이틀의 4K와 1080p처럼 여러 품질 프로필마다 파일을 하나씩 보관할 수 있습니다. 여기 추가 품질 프로필에서 추가하세요.",
  "tours.release0240.filters.title": "저장할 수 있는 필터",
  "tours.release0240.filters.body":
    "조건으로 필터를 만들어 저장해 두세요. 저장한 필터는 카탈로그, 추천, 찾는 항목, 캘린더, 기록에서 사용할 수 있습니다.",
  "tours.release0240.overlays.title": "포스터 오버레이",
  "tours.release0240.overlays.body":
    "Scryer가 포스터와 에피소드 타이틀 카드에 품질 배지를 그려 미디어 서버로 보낼 수 있습니다. 라이브러리와 템플릿을 여기에서 선택하세요.",
  "tours.release0240.jobs.title": "긴 작업은 활동에 표시됩니다",
  "tours.release0240.jobs.body":
    "스캔, 이동, 트랜스코드 같은 긴 작업은 실행되는 동안 다운로드 위에 표시됩니다. 실패한 작업은 닫을 때까지 그대로 남습니다.",
  "tours.release0240.notifications.title": "한곳에 모인 알림",
  "tours.release0240.notifications.body":
    "종 아이콘은 닫은 메시지를 보관하고 백그라운드에서 아직 실행 중인 작업을 보여 줍니다.",
  "tours.release0240.transcoding.title": "트랜스코딩(베타)",
  "tours.release0240.transcoding.body":
    "트랜스코딩 프로필을 저장하고 품질 프로필에 하나를 지정하면 Scryer가 해당 파일을 워커에서 다시 인코딩합니다. 워커로는 이 서버, 워커를 실행하는 컴퓨터, SSH 호스트를 쓸 수 있습니다. 워커를 추가하고 실행 시간을 여기에서 정하세요.",
  "tours.release0240.appearance.title": "새 스타일과 팔레트",
  "tours.release0240.appearance.body":
    "계정 스타일을 표준, 사각형, 글래스 중에서 고르고, 터미널, 고대비, 글래스용 네온 팔레트 등 새 팔레트에서 선택하세요.",
  "tours.stepOf": "{{total}}단계 중 {{current}}단계",
  "tours.skip": "둘러보기 건너뛰기",
  "tours.back": "뒤로",
  "tours.next": "다음",
  "tours.done": "완료",
  "tours.searchInvitation":
    "이제 직접 해 볼 차례입니다. 무엇이든 검색해 보세요.",
  "tours.sampleNotification.title": "테스트 알림입니다",
  "tours.sampleNotification.body":
    "닫은 메시지는 여기에 모이므로 나중에 읽을 수 있습니다.",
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
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE":
    "이 신고에는 선택한 작업을 적용할 수 없습니다.",
  "error.reason.MEDIA_RECYCLE_FAILED": "파일을 삭제할 수 없습니다.",
  "error.reason.MEDIA_DETAILS_TOO_LONG":
    "세부 정보가 너무 깁니다. 최대 4096자까지 입력하세요.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "사유가 기타인 경우 문제를 설명하세요.",
  "error.reason.MEDIA_REASON_UNKNOWN": "알 수 없는 신고 사유입니다.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "이 파일에는 다른 하드 링크가 있어 삭제해도 공간이 확보되지 않습니다. 대신 불량으로 표시하세요.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "이 파일은 다운로드 사본과 하드 링크되어 있습니다. 두 이름을 모두 삭제하거나 취소하세요.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "이 플랫폼에서는 신고된 파일을 삭제할 수 없습니다. 대신 불량으로 표시하세요.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "이 항목은 해당 타이틀의 불량 파일로 표시된 파일입니다. 복원하고 표시를 해제하려면 확인하세요.",
  "settings.overlays.pushItemSeasons": "시즌 포스터:",
  "settings.overlays.pushItemEpisodes": "에피소드 타이틀 카드:",
  "settings.overlays.pushItemBadged": "Scryer 이미지 표시: {{count}}",
  "settings.overlays.pushItemUnsupported": "서버에서 지원하지 않음: {{count}}",
  "settings.overlays.pushItemSkipped": "건너뜀: {{count}}",
  "settings.overlays.showDeletionDates": "라이프사이클 삭제 날짜 표시",
  "settings.overlays.showDeletionDatesHelp":
    "라이프사이클 규칙이 곧 삭제할 작품, 시즌, 에피소드에 포스터 전송이 켜진 미디어 서버와 Scryer에서 'N일 후 삭제' 배지를 표시합니다. 라이브러리의 오버레이를 켤 필요는 없습니다.",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "Silo API 주소는 자격 증명, 쿼리, 프래그먼트가 없는 HTTP 또는 HTTPS URL이어야 합니다.",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "Silo API 주소가 Silo로 응답하지 않았습니다.",
  "settings.mediaServerSiloApiUrl": "Silo API 주소",
  "settings.mediaServerSiloApiUrlHelp":
    "Silo를 통해 제공되는 Jellyfin 연결용: Silo 자체 API 주소로, 오버레이 전송처럼 Jellyfin API로 할 수 없는 작업에 Scryer가 사용합니다. Jellyfin이면 비워 두세요.",
  "settings.mediaServerSiloDetected": "Silo 감지됨",
  "settings.overlays.title": "오버레이",
  "settings.overlays.navTemplates": "라이브러리 템플릿",
  "settings.overlays.navCollections": "목록 및 컬렉션",
  "settings.overlays.navSync": "동기화",
  "settings.overlays.loadError": "오버레이 설정을 불러올 수 없습니다.",
  "settings.overlays.saveError": "변경 사항을 저장할 수 없습니다.",
  "settings.overlays.revertError": "포스터를 되돌릴 수 없습니다.",
  "settings.overlays.validateError": "템플릿을 확인할 수 없습니다.",
  "settings.overlays.statusTitle": "상태",
  "settings.overlays.counts":
    "활성화된 라이브러리의 포스터 {{total}}개 중 {{rendered}}개에 오버레이가 있습니다.",
  "settings.overlays.failedCount": "{{count}}개를 그리지 못했습니다.",
  "settings.overlays.noArtworkCount":
    "{{count}}개는 아직 그릴 포스터 이미지가 없습니다.",
  "settings.overlays.rebuild": "지금 다시 만들기",
  "settings.overlays.rebuildQueued":
    "오버레이 다시 만들기를 시작했습니다. 변경되지 않은 포스터는 건너뜁니다.",
  "settings.overlays.passRunning":
    "다시 만드는 중: 타이틀 {{total}}개 중 {{processed}}개 확인, {{rendered}}개 다시 그림.",
  "settings.overlays.passQueued": "다시 만들기가 대기열에 있습니다.",
  "settings.overlays.pushTitle": "미디어 서버",
  "settings.overlays.pushHelp":
    "이후 서버에서 직접 바꾼 포스터는 그대로 둡니다. 서버를 끄면 오버레이가 없는 각 포스터가 그 서버로 돌아갑니다.",
  "settings.overlays.pushFor": "{{server}}에 포스터 전송",
  "settings.overlays.pushOn": "포스터가 {{server}}에 전송됩니다.",
  "settings.overlays.pushOff":
    "오버레이가 없는 포스터가 {{server}}에 복원됩니다.",
  "settings.overlays.pushCounts": "최신: {{count}}개",
  "settings.overlays.pushChangedCount":
    "서버에서 변경되어 그대로 둠: {{count}}개",
  "settings.overlays.pushFailedCount": "실패: {{count}}개",
  "settings.overlays.pushUnavailable":
    "연결할 수 없음: 연결이 꺼져 있거나 자격 증명이 없습니다.",
  "settings.overlays.pushSilo": "Silo",
  "settings.overlays.pushNoServers":
    "아직 미디어 서버 연결이 없습니다. 미디어 서버에서 추가하세요.",
  "settings.overlays.pushLoadError": "미디어 서버를 불러올 수 없습니다.",
  "settings.overlays.refusal.unavailable":
    "이 서버에서는 오버레이를 사용할 수 없습니다.",
  "settings.overlays.refusal.reconcileIntervalTooShort":
    "전체 확인 사이의 간격은 15분 이상이어야 합니다.",
  "settings.overlays.refusal.templateNameEmpty": "템플릿 이름을 입력하세요.",
  "settings.overlays.refusal.previewFacetUnknown":
    "미리 보기 포스터는 영화, 시리즈 또는 애니메이션 라이브러리에서 가져옵니다.",
  "settings.overlays.refusal.pushProviderUnsupported":
    "이 종류의 서버에는 포스터를 전송할 수 없습니다.",
  "settings.overlays.refusal.pushFormatUnsupported":
    "서버가 이 이미지 형식의 포스터를 받지 않습니다.",
  "settings.overlays.refusal.pushImageTooLarge":
    "포스터를 줄인 뒤에도 너무 커서 전송할 수 없습니다.",
  "settings.overlays.refusal.plexCollectionsUnavailable":
    "이 서버에서는 Plex 컬렉션을 사용할 수 없습니다.",
  "settings.overlays.refusal.collectionListNotPublic":
    "공개 목록만 Plex에서 컬렉션으로 표시할 수 있습니다.",
  "settings.overlays.refusal.collectionNotShown":
    "먼저 이 목록을 Plex에서 컬렉션으로 표시하세요.",
  "settings.overlays.refusal.collectionProviderNotShown":
    "이 제공자의 목록 중 Plex에 표시되는 것이 없습니다.",
  "settings.overlays.refusal.collectionColourInvalid":
    "색상은 #rrggbb 형식으로 입력하세요.",
  "settings.overlays.refusal.collectionTextTooLong":
    "라벨은 최대 60자까지 입력할 수 있습니다.",
  "settings.overlays.refusal.collectionLogoTooLarge":
    "로고는 최대 2 MB까지 가능합니다.",
  "settings.overlays.refusal.collectionLogoUnsupported":
    "로고는 PNG, JPEG 또는 WebP 이미지여야 합니다.",
  "settings.overlays.refusal.collectionLogoSourceUnknown":
    "로고는 제공자 로고나 업로드한 이미지를 쓰거나, 로고 없이 두어야 합니다.",
  "settings.overlays.refusal.episodeFacetUnsupported":
    "에피소드 오버레이는 시리즈와 애니메이션 라이브러리에서만 사용할 수 있습니다.",
  "settings.overlays.refusal.episodeStillFetchFailed":
    "에피소드 이미지를 가져올 수 없습니다. 나중에 다시 시도합니다.",
  "settings.overlays.revertAll": "모두 원본으로 되돌리기",
  "settings.overlays.revertConfirmTitle": "모든 포스터를 되돌릴까요?",
  "settings.overlays.revertConfirm":
    "모든 라이브러리에서 오버레이가 꺼지고 각 포스터는 다시 원본에서 제공됩니다. 그려진 오버레이는 삭제되며 원본은 보존됩니다.",
  "settings.overlays.reverted": "포스터 {{count}}개를 원본으로 되돌렸습니다.",
  "settings.overlays.librariesTitle": "라이브러리",
  "settings.overlays.library": "라이브러리",
  "settings.overlays.template": "템플릿",
  "settings.overlays.enabled": "사용",
  "settings.overlays.enableFor": "{{library}}의 포스터 오버레이",
  "settings.overlays.episodes": "에피소드",
  "settings.overlays.episodesFor": "{{library}}의 에피소드 오버레이",
  "settings.overlays.enablePostersTitle": "포스터 오버레이를 켤까요?",
  "settings.overlays.enablePostersConfirm":
    "Scryer는 {{library}}의 모든 타이틀에 대해 그린 포스터를 데이터 폴더에 저장합니다. 공간이 충분한지 확인하세요.",
  "settings.overlays.enableEpisodesTitle": "에피소드 오버레이를 켤까요?",
  "settings.overlays.enableEpisodesConfirm":
    "Scryer는 {{library}}에서 파일이 있는 모든 에피소드에 대해 자체 이미지를 데이터 폴더에 저장하므로 디스크 공간을 많이 차지할 수 있습니다. Scryer는 미디어 서버의 에피소드 이미지를 원본 에피소드 스틸의 Scryer 사본으로 바꿉니다. 나중에 끄면 기본 스틸만 돌아오며, 이전에 있던 사용자 지정 타이틀 카드는 돌아오지 않습니다.",
  "settings.overlays.diskEstimatePosters":
    "예상 디스크 공간: {{size}} (타이틀 {{count}}개)",
  "settings.overlays.diskEstimateEpisodes":
    "예상 디스크 공간: {{size}} (파일이 있는 에피소드 {{count}}개)",
  "settings.overlays.diskEstimateLoading": "디스크 공간을 예상하는 중…",
  "settings.overlays.diskEstimateError": "디스크 공간을 예상할 수 없습니다.",
  "settings.overlays.episodeStillsTitle": "에피소드 이미지",
  "settings.overlays.episodeStillsFailed":
    "가져오기 실패: {{count}}. 가장 흔한 이유: {{reason}}",
  "settings.overlays.episodeStillsNoFailures":
    "가져오기에 실패한 항목이 없습니다.",
  "settings.overlays.episodeStillsCount": "에피소드 집계",
  "settings.overlays.episodeStillsCounting": "집계 중…",
  "settings.overlays.episodeStillsCounts":
    "파일이 있는 에피소드: {{withFile}}. 보관된 이미지: {{ready}}. 대기 중: {{pending}}.",
  "settings.overlays.episodeStillsLoadError":
    "에피소드 이미지 상태를 불러올 수 없습니다.",
  "settings.overlays.episodeStillsCountError": "에피소드를 집계할 수 없습니다.",
  "settings.overlays.turnOn": "켜기",
  "settings.overlays.countdownTitle": "삭제 카운트다운",
  "settings.overlays.templateCountdownHelp":
    "라이프사이클 규칙이 곧 삭제할 작품에 표시됩니다. 템플릿이 라이프사이클 필드를 직접 표시하면 표시되지 않습니다.",
  "settings.overlays.countdownStyle.cornerRibbon": "오른쪽 위 모서리 리본",
  "settings.overlays.countdownStyle.cornerRibbonLeft": "왼쪽 위 모서리 리본",
  "settings.overlays.countdownStyle.flag": "깃발",
  "settings.overlays.countdownStyle.bookmark": "책갈피",
  "settings.overlays.countdownStyle.badge": "배지",
  "settings.overlays.episodeCountdownStyle.band": "아래쪽 띠",
  "settings.overlays.episodeCountdownStyle.cornerRibbonLeft":
    "왼쪽 아래 모서리 리본",
  "settings.overlays.renderingTitle": "그리기",
  "settings.overlays.reconcileHours": "안전 확인 주기(시간)",
  "settings.overlays.reconcileHelp":
    "확인은 밤사이 오전 3시부터 9시 사이에만 실행됩니다.",
  "settings.overlays.settingsSaved": "오버레이 설정을 저장했습니다.",
  "settings.overlays.settingsInvalid": "두 설정 모두에 숫자를 입력하세요.",
  "settings.overlays.templatesTitle": "템플릿",
  "settings.overlays.newTemplate": "새 템플릿",
  "settings.overlays.templateName": "이름",
  "settings.overlays.templateNameRequired": "템플릿 이름을 입력하세요.",
  "settings.overlays.templateSvg": "SVG",
  "settings.overlays.templateFormatVersion": "템플릿 형식 버전 {{version}}",
  "settings.overlays.templateFieldsTitle": "필드",
  "settings.overlays.validate": "템플릿 확인",
  "settings.overlays.addBadge": "배지 추가",
  "settings.overlays.badges": "배지",
  "settings.overlays.noBadges": "아직 배지가 없습니다. 위에서 추가하세요.",
  "settings.overlays.removeBadge": "배지 제거",
  "settings.overlays.badgeKindResolution": "해상도",
  "settings.overlays.badgeKindHdr": "HDR",
  "settings.overlays.badgeKindAudio": "음향",
  "settings.overlays.badgeKindEdition": "에디션",
  "settings.overlays.badgeKindGenre": "장르",
  "settings.overlays.badgeKindStatus": "시리즈 상태",
  "settings.overlays.badgeKindRatings": "평점",
  "settings.overlays.ratingSources": "출처",
  "settings.overlays.ratingSourcesNone": "출처 선택",
  "settings.overlays.ratingsHelp":
    "타이틀에 점수가 없는 출처의 타일은 빠지고 나머지가 당겨집니다.",
  "settings.overlays.ratingLayout": "로고",
  "settings.overlays.ratingLayoutAbove": "점수 위",
  "settings.overlays.ratingLayoutBeside": "점수 옆",
  "settings.overlays.stackDirection": "쌓는 방향",
  "settings.overlays.stackDown": "아래로",
  "settings.overlays.stackUp": "위로",
  "settings.overlays.stackRight": "오른쪽으로",
  "settings.overlays.stackLeft": "왼쪽으로",
  "settings.overlays.stackGap": "간격",
  "settings.overlays.textFit": "텍스트 맞춤",
  "settings.overlays.textFitOff": "고정 크기",
  "settings.overlays.textFitShrink": "맞도록 축소",
  "settings.overlays.textFitWrap": "최대 {{lines}}줄로 줄바꿈",
  "settings.overlays.formatLogos": "형식 로고 표시",
  "settings.overlays.badgeKindCodec": "비디오 코덱",
  "settings.overlays.badgeKindSource": "소스",
  "settings.overlays.badgeKindCountdown": "삭제 카운트다운",
  "settings.overlays.countdownToday": "오늘 삭제",
  "settings.overlays.countdownTomorrow": "내일 삭제",
  "settings.overlays.countdownInDays": "{{count}}일 후 삭제",
  "settings.overlays.previewOn": "미리 볼 포스터",
  "settings.overlays.previewOnEpisodes": "미리 볼 에피소드",
  "settings.overlays.previewEpisodePlaceholder":
    "자리 표시자에 표시합니다. 라이브러리의 에피소드 이미지가 아직 저장되지 않았습니다.",
  "settings.overlays.episodeTemplatesTitle": "에피소드 템플릿",
  "settings.overlays.defaultTemplateBadge": "기본",
  "settings.overlays.newEpisodeTemplate": "새 에피소드 템플릿",
  "settings.overlays.episodeTemplate": "에피소드 템플릿",
  "settings.overlays.episodeTemplateFor": "{{library}}의 에피소드 템플릿",
  "settings.overlays.duplicateTemplate": "복제",
  "settings.overlays.templateCopyName": "{{name}} (사본)",
  "settings.overlays.deleteEpisodeTemplateConfirm":
    '"{{name}}"을(를) 사용하는 라이브러리는 기본 에피소드 템플릿으로 전환되고 에피소드 이미지가 다시 그려집니다.',
  "settings.overlays.refusal.templateShapeMismatch":
    "이 템플릿은 다른 이미지 모양용입니다. 포스터에는 포스터 템플릿을, 에피소드에는 에피소드 템플릿을 사용하세요.",
  "settings.overlays.refusal.templateDefaultUndeletable":
    "기본 템플릿은 삭제할 수 없습니다. 대신 편집하거나 다시 시작하세요.",
  "settings.overlays.refusal.libraryNotFound":
    "이 라이브러리는 더 이상 존재하지 않습니다.",
  "settings.overlays.refusal.templateNotFound":
    "이 템플릿은 더 이상 존재하지 않습니다.",
  "settings.overlays.refusal.pushConnectionNotFound":
    "이 미디어 서버 연결은 더 이상 존재하지 않습니다.",
  "settings.overlays.refusal.collectionListNotFound":
    "이 목록은 더 이상 존재하지 않습니다.",
  "settings.overlays.previewOnMovies": "영화",
  "settings.overlays.previewOnSeries": "시리즈",
  "settings.overlays.previewOnAnime": "애니메이션",
  "settings.overlays.previewShuffle": "무작위",
  "settings.overlays.previewLibraryPosterTitle":
    "라이브러리의 {{title}}에 표시됨.",
  "settings.overlays.previewCatalogPosterTitle":
    "라이브러리의 {{title}} 작은 포스터 위에 표시합니다. 실제 렌더링은 원본 크기 포스터를 사용합니다.",
  "settings.overlays.badgeKindCustom": "텍스트",
  "settings.overlays.badgeText": "텍스트",
  "settings.overlays.badgeTextHelp":
    "고정 텍스트와 필드 자리 표시자. 예: {{example}}.",
  "settings.overlays.showWhen": "표시 조건",
  "settings.overlays.hideWhen": "숨김 조건",
  "settings.overlays.conditionHelp":
    "배지는 표시 조건에서 선택한 값 중 숨김 조건에서 선택한 값을 제외하고 표시됩니다.",
  "settings.overlays.conditionTextOnly":
    "이 조건은 드롭다운으로 표시할 수 없는 구문을 사용하므로 텍스트로 편집합니다: 필드(값이 있음), 필드=a|b 또는 필드!=a|b, 절 사이에는 ;를 씁니다.",
  "settings.overlays.conditionField": "표시 대상",
  "settings.overlays.conditionFieldNone": "항상(조건 없음)",
  "settings.overlays.conditionAll": "모두",
  "settings.overlays.conditionNever": "표시 안 함",
  "settings.overlays.editionValuesHelp":
    "쉼표로 구분한 에디션 이름입니다(예: Director's Cut, Extended). 모든 에디션에 표시하려면 표시 조건을 비워 두세요. 숨김이 우선합니다.",
  "settings.overlays.genreValuesHelp":
    "Scryer에 표시되는 그대로의 장르 이름을 쉼표로 구분해 입력합니다(예: Science Fiction, Comedy). 모든 장르에 표시하려면 표시 조건을 비워 두세요. 숨김이 우선합니다.",
  "settings.overlays.badgeKindContentRating": "관람 등급",
  "settings.overlays.badgeKindNetwork": "방송사",
  "settings.overlays.badgeKindStudio": "스튜디오",
  "settings.overlays.badgeKindStreamingOriginal": "스트리밍 오리지널",
  "settings.overlays.badgeKindAspectRatio": "화면비",
  "settings.overlays.badgeKindFrameRate": "프레임 속도",
  "settings.overlays.badgeKindBitDepth": "비트 심도",
  "settings.overlays.conditionFieldOriginalLanguage": "원어",
  "settings.overlays.conditionFieldCountry": "국가",
  "settings.overlays.conditionFieldUserTag": "태그",
  "settings.overlays.conditionFieldList": "목록",
  "settings.overlays.namesValuesHelp":
    "Scryer에 표시되는 그대로의 이름을 쉼표로 구분해 입력합니다(예: Example TV, Example Studios). 모든 값에 표시하려면 표시 조건을 비워 두세요. 숨김이 우선합니다.",
  "settings.overlays.codeValuesHelp":
    "두 글자 또는 세 글자 코드를 쉼표로 구분해 입력합니다(예: en, ja). 모든 값에 표시하려면 표시 조건을 비워 두세요. 숨김이 우선합니다.",
  "settings.overlays.positionX": "X",
  "settings.overlays.positionY": "Y",
  "settings.overlays.width": "너비",
  "settings.overlays.height": "높이",
  "settings.overlays.fontSize": "글꼴 크기",
  "settings.overlays.letterSpacing": "자간",
  "settings.overlays.cornerRadius": "모서리 반경",
  "settings.overlays.backgroundOpacity": "배경 불투명도(%)",
  "settings.overlays.textColor": "텍스트 색상",
  "settings.overlays.backgroundColor": "배경 색상",
  "settings.overlays.textAlign": "텍스트 정렬",
  "settings.overlays.alignLeft": "왼쪽",
  "settings.overlays.alignCenter": "가운데",
  "settings.overlays.alignRight": "오른쪽",
  "settings.overlays.editAsSvg": "SVG로 편집",
  "settings.overlays.unsupportedTemplate":
    "이 템플릿은 시각적 편집기가 표시할 수 없는 SVG를 사용하므로 아래에서 SVG로만 편집할 수 있습니다.",
  "settings.overlays.resetToShipped": "제공된 기본값에서 다시 시작",
  "settings.overlays.preview": "미리 보기",
  "settings.overlays.previewRendering": "미리 보기 그리는 중",
  "settings.overlays.previewLibraryPoster": "라이브러리의 포스터에 표시됨.",
  "settings.overlays.previewPlaceholder":
    "임시 이미지에 표시됨: 이 종류의 라이브러리에는 아직 그려진 포스터가 없습니다.",
  "settings.overlays.previewError": "미리 보기를 그릴 수 없습니다.",
  "settings.overlays.sampleTitle": "미리 보기 값",
  "settings.overlays.sampleChannels": "채널",
  "settings.overlays.sampleNone": "없음",
  "settings.overlays.sampleShowCountdown": "삭제 카운트다운 표시",
  "settings.overlays.sampleEditionDefault": "감독판",
  "settings.overlays.templateValid": "템플릿이 유효합니다.",
  "settings.overlays.deleteTemplateTitle": "템플릿을 삭제할까요?",
  "settings.overlays.deleteTemplateConfirm":
    '"{{name}}"을(를) 사용하는 라이브러리는 기본 포스터 템플릿으로 전환되고 포스터가 다시 만들어집니다.',
  "lists.plexCollection.heading": "Plex 컬렉션",
  "lists.plexCollection.toggle": "이 목록을 Plex에서 컬렉션으로 표시",
  "lists.plexCollection.help":
    "컬렉션 이름은 목록 이름을 따릅니다. 타이틀은 목록에 있는 동안 컬렉션에 들어가고 목록에서 빠지면 제외됩니다. Plex에서 직접 만든 컬렉션은 변경되지 않습니다.",
  "lists.plexCollection.status":
    "목록의 타이틀 {{titles}}개에서 Plex 항목 {{pushed}}개가 컬렉션에 있습니다.",
  "lists.plexCollection.failed":
    "항목 {{count}}개를 업데이트할 수 없습니다: {{error}}",
  "lists.plexCollection.syncNow": "지금 Plex 컬렉션 동기화",
  "lists.plexCollection.syncQueued": "Plex 컬렉션 동기화를 시작했습니다.",
  "lists.plexCollection.saveFailed": "Plex 컬렉션 설정을 변경할 수 없습니다.",
  "lists.plexCollection.syncFailed": "Plex 컬렉션 동기화를 시작할 수 없습니다.",
  "lists.plexCollection.sortTitle": "Plex에서 {{sortTitle}}(으)로 정렬됨",
  "lists.plexCollection.order": "컬렉션 순서",
  "lists.plexCollection.orderTitle": "Plex 컬렉션 순서",
  "lists.plexCollection.orderHelp":
    "각 제공자는 !1000_부터 !9000_까지의 번호 블록을 가지며, 그 목록들은 블록 안에서 정렬됩니다. 목록을 옮겨도 제공자의 블록 안에 머물고, 제공자를 옮기면 블록 전체가 옮겨집니다. Plex에서 바꾼 내용은 다음에 여기서 순서를 바꿀 때 대체됩니다.",
  "lists.plexCollection.orderEmpty":
    "아직 Plex에서 컬렉션으로 표시되는 목록이 없습니다.",
  "lists.plexCollection.moveUp": "위로 이동",
  "lists.plexCollection.moveDown": "아래로 이동",
  "lists.plexCollection.moveFailed": "컬렉션 순서를 변경할 수 없습니다.",
  "settings.collectionPosters.title": "컬렉션 포스터",
  "settings.collectionPosters.list": "목록",
  "settings.collectionPosters.poster": "포스터",
  "settings.collectionPosters.on": "켜짐",
  "settings.collectionPosters.off": "꺼짐",
  "settings.collectionPosters.help":
    "Scryer는 여기서 디자인을 바꿀 때만 포스터를 다시 업로드하며, Plex에서 바꾼 포스터는 그때까지 그대로 둡니다.",
  "settings.collectionPosters.empty":
    "아직 Plex에서 컬렉션으로 표시되는 목록이 없습니다.",
  "settings.collectionPosters.enabled": "이 컬렉션의 포스터 그리기",
  "settings.collectionPosters.background": "배경",
  "settings.collectionPosters.label": "라벨",
  "settings.collectionPosters.labelHelp": "비워 두면 목록 이름이 표시됩니다.",
  "settings.collectionPosters.logoSource": "로고",
  "settings.collectionPosters.logoSource.provider": "제공자 로고",
  "settings.collectionPosters.logoSource.custom": "내 이미지",
  "settings.collectionPosters.logoSource.none": "없음",
  "settings.collectionPosters.logoUpload": "이미지 업로드",
  "settings.collectionPosters.logoReplace": "이미지 교체",
  "settings.collectionPosters.logoHelp":
    "최대 2 MB의 PNG, JPEG 또는 WebP로, 라벨 위에 맞게 크기가 조정됩니다. 투명한 배경이 가장 보기 좋습니다.",
  "settings.collectionPosters.logoMissing":
    "아직 업로드한 이미지가 없습니다(최대 2 MB의 PNG, JPEG 또는 WebP). 그때까지 로고는 그려지지 않습니다.",
  "settings.collectionPosters.logoTooLarge": "이 이미지는 2 MB를 넘습니다.",
  "settings.collectionPosters.logoUploaded":
    "이미지를 업로드했습니다. 사용하려면 포스터를 저장하세요.",
  "settings.collectionPosters.logoUploadFailed":
    "이미지를 업로드할 수 없습니다.",
  "settings.collectionPosters.noLogo": "Scryer에 이 제공자의 로고가 없습니다.",
  "settings.collectionPosters.resetColour": "제공자 색상",
  "settings.collectionPosters.save": "포스터 저장",
  "settings.collectionPosters.saved":
    "포스터를 저장했습니다. 다음 컬렉션 동기화 때 Plex에 반영됩니다.",
  "settings.collectionPosters.saveFailed": "포스터를 저장할 수 없습니다.",
  "settings.collectionPosters.previewAlt": "{{name}}의 포스터 미리 보기",
  "filterBuilder.matchAria": "평점 조건 결합 방식",
  "filterBuilder.matchAll": "모두",
  "filterBuilder.matchAny": "하나라도",
  "filterBuilder.exclude": "제외",
  "filterBuilder.not": "제외",
  "filterBuilder.search": "검색...",
  "filterBuilder.any": "전체",
  "filterBuilder.excludeAria": "{{label}} 제외",
  "filterBuilder.nothingExcluded": "제외 항목 없음",
  "filterBuilder.chipInclude": "클릭하여 포함",
  "filterBuilder.chipIncluded": "포함됨. 클릭하여 제외",
  "filterBuilder.chipExcluded": "제외됨. 클릭하여 해제",
  "filterBuilder.legendInclude": "포함",
  "filterBuilder.legendExclude": "제외",
  "filterBuilder.legendCycle": "다시 클릭하면 전환",
  "filterBuilder.removeCondition": "조건 삭제",
  "filterBuilder.atLeast": "이상",
  "filterBuilder.atMost": "이하",
  "filterBuilder.exactly": "정확히",
  "filterBuilder.between": "범위",
  "filterBuilder.inNext": "앞으로",
  "filterBuilder.inLast": "지난",
  "filterBuilder.notInNext": "앞으로 아님",
  "filterBuilder.notInLast": "지난 기간 아님",
  "filterBuilder.before": "이전",
  "filterBuilder.after": "이후",
  "filterBuilder.contains": "포함",
  "filterBuilder.doesNotContain": "포함하지 않음",
  "filterBuilder.startsWith": "다음으로 시작",
  "filterBuilder.doesNotStartWith": "다음으로 시작하지 않음",
  "filterBuilder.endsWith": "다음으로 끝남",
  "filterBuilder.doesNotEndWith": "다음으로 끝나지 않음",
  "filterBuilder.is": "일치",
  "filterBuilder.isNot": "일치하지 않음",
  "filterBuilder.operatorAria": "비교 방식",
  "filterBuilder.fieldAria": "필드",
  "filterBuilder.value": "값",
  "filterBuilder.maximum": "상한",
  "filterBuilder.to": "~",
  "filterBuilder.and": "및",
  "filterBuilder.days": "일",
  "filterBuilder.dayCount": "일수",
  "filterBuilder.date": "날짜",
  "filterBuilder.endDate": "종료 날짜",
  "filterBuilder.minimumVotes": "최소 투표 수 추가",
  "filterBuilder.minimumVotesAria": "최소 투표 수",
  "filterBuilder.votesSuffix": "표 이상",
  "filterBuilder.removeMinimumVotes": "최소 투표 수 삭제",
  "filterBuilder.unitMinutes": "분",
  "filterBuilder.yes": "예",
  "filterBuilder.no": "아니요",
  "title.catalogFilters.sectionRatings": "평점",
  "title.catalogFilters.ratingSource": "평점 출처",
  "title.catalogFilters.addRating": "평점 추가",
  "title.catalogFilters.hideUnrated": "이 평점이 없는 타이틀 숨기기",
  "title.catalogFilters.legacyMinimumRating": "최소 평점 {{value}}",
  "title.catalogFilters.sectionAbout": "작품 정보",
  "title.catalogFilters.originalLanguage": "원어",
  "title.catalogFilters.country": "국가",
  "title.catalogFilters.studio": "스튜디오",
  "title.catalogFilters.network": "방송사",
  "title.catalogFilters.ageRating": "등급",
  "title.catalogFilters.sectionDates": "날짜",
  "title.catalogFilters.addDate": "날짜 추가",
  "title.catalogFilters.dateRelease": "공개일",
  "title.catalogFilters.dateDigitalRelease": "디지털 공개일",
  "title.catalogFilters.dateFirstAired": "첫 방송",
  "title.catalogFilters.dateEpisodeAired": "에피소드 방송일",
  "title.catalogFilters.dateAdded": "추가일",
  "title.catalogFilters.sectionFiles": "파일",
  "title.catalogFilters.resolution": "해상도",
  "title.catalogFilters.hdrFormat": "HDR 형식",
  "title.catalogFilters.audioCodec": "오디오 코덱",
  "title.catalogFilters.sectionLibrary": "내 라이브러리",
  "title.catalogFilters.qualityProfile": "품질 프로필",
  "title.catalogFilters.minimumAvailability": "최소 공개 상태",
  "title.catalogFilters.seasonsMonitored": "모니터링 중인 시즌",
  "title.catalogFilters.episodesMonitored": "모니터링 중인 에피소드",
  "title.catalogFilters.monitoredAll": "모두",
  "title.catalogFilters.monitoredSome": "일부",
  "title.catalogFilters.monitoredNone": "없음",
  "title.catalogFilters.hasMissingSeason": "누락된 시즌 있음",
  "title.catalogFilters.releaseGroup": "릴리스 그룹",
  "title.catalogFilters.sectionNumbers": "크기 및 개수",
  "title.catalogFilters.addNumber": "크기 또는 개수 추가",
  "title.catalogFilters.sizeOnDisk": "디스크 사용량",
  "title.catalogFilters.averageEpisodeSize": "평균 에피소드 크기",
  "title.catalogFilters.seasonCount": "시즌 수",
  "title.catalogFilters.episodeProgress": "디스크에 있는 에피소드",
  "title.catalogFilters.runtime": "상영 시간",
  "title.catalogFilters.sectionText": "텍스트",
  "title.catalogFilters.addText": "텍스트 추가",
  "title.catalogFilters.textTitle": "제목",
  "title.catalogFilters.textPath": "경로",
  "title.catalogFilters.textFileName": "파일 이름",
  "savedFilters.mine": "저장한 필터",
  "savedFilters.manage": "관리",
  "savedFilters.loadFailed": "저장한 필터를 불러올 수 없습니다.",
  "savedFilters.none": "저장한 필터 없음",
  "savedFilters.defaultMarker": "기본값",
  "savedFilters.save": "필터 저장",
  "savedFilters.saveTitle": "이 필터 저장",
  "savedFilters.saveHint":
    "저장한 필터는 나만 볼 수 있으며, 로그인한 모든 기기에서 사용할 수 있습니다.",
  "savedFilters.namePlaceholder": "필터 이름",
  "savedFilters.openWithThis": "이 카탈로그를 이 필터로 열기",
  "savedFilters.keepView": "현재 보기와 정렬 유지",
  "savedFilters.unsaved": "이 필터에 저장하지 않은 변경 사항이 있습니다.",
  "savedFilters.update": "업데이트",
  "savedFilters.saveAsNew": "새로 저장",
  "savedFilters.revert": "되돌리기",
  "savedFilters.saveFailed": "필터를 저장할 수 없습니다.",
  "savedFilters.title": "저장한 필터",
  "savedFilters.description":
    "어느 페이지에서든 저장한 필터입니다. 조건을 사용할 수 있는 모든 페이지에서 작동합니다. 나만 볼 수 있습니다.",
  "savedFilters.restoreLast":
    "기본 필터가 없는 카탈로그는 마지막으로 사용한 필터와 정렬로 열기",
  "savedFilters.restoreFailed": "설정을 저장할 수 없습니다.",
  "savedFilters.conditionCount": "조건: {{count}}",
  "savedFilters.noConditions": "조건 없음",
  "savedFilters.needsCondition":
    "먼저 필터를 하나 이상 설정한 다음 저장하세요.",
  "savedFilters.keepsView": "보기와 정렬 유지",
  "savedFilters.rename": "이름 바꾸기",
  "savedFilters.renameAria": "저장한 필터 이름",
  "savedFilters.confirmDelete": "필터 삭제",
  "savedFilters.defaultFailed": "기본 필터를 변경할 수 없습니다.",
  "savedFilters.deleteFailed": "필터를 삭제할 수 없습니다.",
  "savedFilters.empty":
    "아직 저장한 필터가 없습니다. 아무 페이지의 필터 패널에서 저장하세요.",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "이 필터의 조건 또는 값이 하나의 필터에 허용된 수를 넘습니다.",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG":
    "필터 값이 너무 깁니다.",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "목록에서 평점 출처를 선택하세요.",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "이 필터의 숫자를 확인하세요. 각 항목에 값이 있어야 하고, 음수는 사용할 수 없으며, 범위는 작은 값에서 큰 값 순이어야 합니다.",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "이 필터의 날짜를 확인하세요. 각 항목에 올바른 날짜 또는 일수가 있어야 하고, 범위는 이전 날짜에서 이후 날짜 순이어야 합니다.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "저장할 필터의 이름을 입력하세요.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG":
    "저장할 필터 이름이 너무 깁니다.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN":
    "여기에 같은 이름의 저장한 필터가 이미 있습니다.",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "여기에 저장할 수 있는 필터 수의 한도에 도달했습니다. 새로 저장하려면 하나를 삭제하세요.",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND":
    "해당 저장한 필터가 더 이상 없습니다.",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE":
    "이 필터는 너무 커서 저장할 수 없습니다.",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID":
    "내용이 올바르지 않아 이 필터를 저장할 수 없습니다.",
  "filterBuilder.listIncomplete":
    "이 목록은 불완전합니다. 처음 2,000개의 값만 표시됩니다.",
  "title.catalogFilters.unknownProfile": "알 수 없는 프로필",
  "savedFilters.unreadable":
    "최신 버전의 Scryer에서 저장되어 여기서는 적용할 수 없습니다.",
  "discovery.originalTitle": "원제",
  "savedFilters.openDiscoverWithThis": "추천을 이 필터로 열기",
  "pageFilters.button": "필터",
  "pageFilters.clearAll": "모두 지우기",
  "pageFilters.sectionItem": "항목",
  "pageFilters.itemType": "항목 유형",
  "pageFilters.itemMovie": "영화",
  "pageFilters.itemEpisode": "에피소드",
  "pageFilters.itemSpecial": "특별편",
  "pageFilters.sectionEntry": "일정",
  "pageFilters.entryKind": "일정 유형",
  "pageFilters.kindSeriesPremiere": "시리즈 첫 방송",
  "pageFilters.kindSeasonPremiere": "시즌 첫 방송",
  "pageFilters.kindSeasonFinale": "시즌 마지막 회",
  "pageFilters.kindSpecial": "특별편",
  "pageFilters.episodeTitle": "에피소드 제목",
  "pageFilters.sectionEvent": "이벤트",
  "pageFilters.startedBy": "시작한 주체",
  "pageFilters.actorUser": "사용자",
  "pageFilters.actorAnonymous": "익명",
  "pageFilters.actorSystem": "시스템",
  "pageFilters.eventTime": "이벤트 시간",
  "pageFilters.addEventTime": "이벤트 시간 추가",
  "savedFilters.openPageWithThis": "이 페이지를 이 필터로 열기",
  "savedFilters.notApplicable":
    "이 필터는 여기에서 볼 수 없는 미디어 유형만 다룹니다.",
  "error.reason.INTERFACE_FILTER_BLANK": "필터 항목은 비워 둘 수 없습니다.",
  "title.catalogFilters.minimumAge": "최소 연령",
  "title.catalogFilters.certificationLevel": "등급 단계",
  "unit.years": "세",
  "filterBuilder.choose": "선택",
  "savedFilters.skippedHere": "여기에 적용되지 않는 조건: {{count}}",
  "savedFilters.savedOn": "{{page}}에서 저장됨",
  "savedFilters.defaultFor": "기본값으로 쓰는 곳:",
  "error.reason.IMPORT_DISC_TITLE_UNCLEAR":
    "디스크가 어느 타이틀이 본편인지 알려 주지 않습니다. 수동 가져오기에서 확인하세요.",
  "error.reason.IMPORT_DISC_STREAMS_UNCLEAR":
    "본편의 오디오 및 자막 트랙이 디스크의 모든 부분에서 같지 않거나, 그중 하나를 그대로 옮길 수 없습니다. 수동 가져오기에서 확인하세요.",
  "error.reason.IMPORT_DISC_SCRAMBLED":
    "디스크가 아직 복사 방지되어 있어 읽을 수 없습니다.",
  "error.reason.IMPORT_DISC_NAVIGATION_INCOMPLETE":
    "디스크의 인덱스 또는 재생 목록 중 하나가 없거나 읽을 수 없습니다.",
  "error.reason.IMPORT_DISC_MULTI_ANGLE":
    "이 디스크의 본편에는 카메라 앵글이 둘 이상 있습니다. 수동 가져오기에서 확인하세요.",
  "error.reason.IMPORT_DISC_BDJ_UNRESOLVED":
    "이 디스크는 Java 프로그램에서 타이틀을 시작하므로 본편을 자동으로 찾을 수 없습니다. 수동 가져오기에서 확인하세요.",
  "error.reason.IMPORT_DISC_STILL_OR_INTERACTIVE":
    "이 디스크의 긴 타이틀은 모두 정지 화면에서 멈추거나 입력을 기다립니다.",
  "error.reason.IMPORT_DISC_FORMAT_UNSUPPORTED":
    "이 디스크는 Blu-ray도 DVD도 아닙니다. Blu-ray와 DVD 디스크만 영화 파일로 변환할 수 있습니다.",
  "error.reason.IMPORT_DISC_REMUX_QUEUED":
    "디스크를 영화 파일로 만드는 중입니다. 완료되면 가져오기가 계속됩니다.",
  "error.reason.IMPORT_DISC_REMUX_ENDED":
    "디스크가 영화 파일로 만들어지지 않았습니다. 복사가 끝나기 전에 종료되었습니다. 수동 가져오기에서 확인하여 다시 복사하거나 다른 타이틀을 선택하세요.",
  "error.reason.IMPORT_DISC_NO_REMUX_POLICY":
    "타이틀의 품질 프로필에 트랜스코딩 프로필이 없어 디스크를 영화 파일로 만들 수 없습니다. 품질 프로필에서 선택하거나 수동 가져오기에서 확인하세요.",
  "error.reason.IMPORT_DISC_TRANSCODING_DISABLED":
    "이 다운로드는 디스크 폴더이며 이 서버에서 트랜스코딩이 꺼져 있어 영화 파일로 만들 수 없습니다. 다운로드는 검토를 위해 보관됩니다.",
  "error.reason.IMPORT_DISC_SEAM_UNALIGNED":
    "이 디스크 본편의 한 부분은 클립에서 깔끔하게 잘라 낼 수 없습니다. 수동 가져오기에서 확인하세요.",
  "error.reason.IMPORT_DISC_LAYOUT_TOO_LARGE":
    "이 디스크의 본편은 Scryer가 하나의 원본으로 읽을 수 있는 것보다 많은 조각으로 나뉘어 있습니다. 수동 가져오기에서 확인하세요.",
  "error.reason.IMPORT_DISC_DOLBY_VISION_UNCLEAR":
    "이 디스크의 본편은 Dolby Vision이지만 어느 스트림에 담겨 있는지 Scryer가 알 수 없어 디스크를 복사하지 않았습니다. 수동 가져오기에서 확인하세요.",
  "error.reason.IMPORT_DISC_DOLBY_VISION_NEEDS_REMUX":
    "이 디스크의 본편에는 Dolby Vision이 있으며, 타이틀의 트랜스코딩 프로필로는 이를 잃게 됩니다. 오디오만 변환하거나 Dolby Vision을 옮길 수 없는 설정으로 영상을 인코딩하기 때문입니다. SVT-AV1 또는 libaom으로 10비트 AV1을, 또는 x265로 10비트 HEVC를 인코딩하는 트랜스코딩 프로필이나 복사만 하는 프로필을 선택하거나, 수동 가져오기에서 검토하세요.",
  "error.reason.IMPORT_DISC_OTHER_TITLE_QUEUED":
    "이 다운로드의 다른 타이틀을 이 가져오기용 영화 파일로 이미 만드는 중입니다. 이 선택은 사용되지 않았습니다. 그 작업이 끝날 때까지 기다리거나 취소한 뒤 다시 선택하세요.",
  "error.reason.IMPORT_DISC_TITLE_ALREADY_PLACED":
    "이 다운로드의 디스크가 이미 영화 파일을 라이브러리에 넣었으므로, 다른 타이틀은 복사하지 않습니다. 라이브러리 파일은 그대로 유지됩니다.",
  "error.reason.IMPORT_INCUMBENT_PLACED_BY_THIS_DOWNLOAD":
    "이 다운로드가 이미 이 영화를 라이브러리에 넣었으므로, 디스크에서 복사한 타이틀은 다시 가져오지 않았습니다. 라이브러리 파일은 그대로 유지되었습니다.",
  "error.reason.IMPORT_EPISODE_TITLE_NAMES_ANOTHER_EPISODE":
    "파일 번호는 한 에피소드를 가리키지만, 이름에는 이 시리즈의 다른 에피소드 제목이 들어 있습니다. 수동 가져오기에서 올바른 에피소드를 지정하세요.",
  "error.reason.IMPORT_DESTINATION_PARENT_CHANGED":
    "파일을 배치하는 동안 대상 폴더가 바뀌어 파일이 라이브러리에 추가되지 않았습니다. 가져오기를 다시 시도합니다.",
  "error.reason.IMPORT_REPORTED_SOURCE_IS_LIBRARY_FILE":
    "다운로드 클라이언트가 보고한 파일은 이미 라이브러리의 다른 타이틀에 속해 있습니다. 아무것도 가져오지 않았으며 파일은 그대로 두었습니다.",
  "error.reason.IMPORT_REPORTED_SOURCE_IN_RECYCLE_FOLDER":
    "다운로드 클라이언트가 보고한 파일이 휴지통 폴더에 있습니다. 아무것도 가져오지 않았으며 파일은 그대로 두었습니다.",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "이 타이틀에는 해당 품질 프로필이 없거나, 이 타이틀에서 꺼져 있습니다.",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "파일의 대상 위치가 이미 이 타이틀의 다른 품질 프로필용으로 보관되어 있어, 이 다운로드는 수동 가져오기를 기다립니다.",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "교체될 라이브러리 파일이 이 타이틀의 다른 품질 프로필용으로 보관되어 있어 그대로 두었습니다.",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "이 항목은 이 타이틀의 다른 품질 프로필에 속합니다. 페이지를 새로 고친 후 다시 시도하세요.",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "이 찾는 항목은 다른 타이틀에 속합니다. 페이지를 새로 고친 후 다시 시도하세요.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "라이브러리가 기본 품질 프로필 외에 이 품질 프로필을 추가했거나 타이틀이 이 프로필의 파일을 보관하고 있어 제거할 수 없습니다.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "이름 변경 템플릿에서 {quality_profile} 또는 이를 포함한 선택적 그룹이 점 바로 뒤에 있습니다. 대신 앞에 공백이나 대시를 넣으세요.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "이 라이브러리는 품질 프로필을 추가하므로 이름 변경 템플릿에 {quality_profile}이(가) 있어야 합니다. 템플릿에 토큰을 추가한 뒤 다시 저장하세요.",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "이 파일들은 타이틀의 서로 다른 품질 프로필에 속하므로, 그중에서 기본 파일 하나를 고를 수 없습니다.",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "병합하면 대상 타이틀의 라이브러리가 추가하지 않은 품질 프로필의 파일이 들어옵니다. 먼저 해당 품질 프로필을 대상 라이브러리에 추가하세요.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "해당 품질 프로필에서 이 파일이 갖게 될 이름을 디스크의 다른 파일이 이미 사용하고 있습니다.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "이동 중에 파일이 바뀌어 아무것도 이동하지 않았습니다. 다시 시도하세요.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "이 타이틀에는 해당 품질 프로필이 없거나, 이 타이틀에서 꺼져 있습니다.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "파일 이름을 바꾸지 못했습니다. 파일은 그대로 남아 있습니다.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "해당 품질 프로필에서 파일 이름을 정할 수 없었습니다. 라이브러리의 이름 변경 템플릿을 확인하세요.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "이 파일은 이미 해당 품질 프로필에 속합니다.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "해당 품질 프로필은 다른 루트 폴더에 파일을 두며, 그곳으로 파일을 옮기는 기능은 아직 지원되지 않습니다.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "이 파일은 다른 타이틀의 연결된 영화와 공유되므로 다른 품질 프로필로 옮길 수 없습니다.",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "이 라이브러리는 이미 해당 품질 프로필을 추가했습니다.",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "해당 품질 프로필을 찾을 수 없습니다. 페이지를 새로 고친 뒤 다시 시도하세요.",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND":
    "라이브러리를 찾을 수 없습니다.",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "기본 품질 프로필은 여기서 바꿀 수 없습니다.",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "교체 파일이 교체될 파일과 다른 품질 프로필에 속합니다.",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "이미 라이브러리의 기본 품질 프로필입니다. 다른 프로필을 선택하세요.",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "각 품질 프로필의 파일은 타이틀 폴더에 있으므로, 각자의 이름을 갖도록 이름 변경 템플릿에 {quality_profile}이(가) 있어야 합니다. 템플릿에 토큰을 추가한 뒤 다시 시도하세요.",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "품질 프로필의 파일을 다른 루트 폴더에 두는 기능은 아직 사용할 수 없습니다.",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND": "타이틀을 찾을 수 없습니다.",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "이 타이틀의 라이브러리는 이 품질 프로필을 추가하지 않습니다.",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "이 타이틀은 이 품질 프로필 대신 다른 품질 프로필을 사용합니다.",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "한 번에 변경하기에는 선택한 타이틀이 너무 많습니다. 타이틀을 줄인 뒤 다시 시도하세요.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "해당 품질 프로필은 이 타이틀의 라이브러리에 추가되어 있지 않습니다. 페이지를 새로 고친 뒤 다시 시도하세요.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE":
    "해당 품질 프로필은 더 이상 존재하지 않습니다.",
  "qualityProfiles.addedFallback": "추가 품질 프로필",
  "qualityProfiles.mainFallback": "기본 품질 프로필",
  "qualityProfiles.wanted": "대기 중",
  "qualityProfiles.noFileYet": "아직 파일이 없습니다.",
  "qualityProfiles.moveAction": "다른 품질 프로필로 이동",
  "qualityProfiles.import.asDownloaded": "다운로드 그대로",
  "qualityProfiles.import.fileLabel": "{{file}}의 품질 프로필",
  "qualityProfiles.library.addLabel": "품질 프로필 추가",
  "qualityProfiles.library.empty":
    "추가 품질 프로필이 없습니다. 타이틀은 기본 품질 프로필의 파일만 보관합니다.",
  "qualityProfiles.library.heading": "추가 품질 프로필",
  "qualityProfiles.library.help":
    "이 라이브러리의 타이틀은 여기에 추가한 품질 프로필마다 파일을 하나씩 더 보관하며, 타이틀 폴더에서 기본 파일 옆에 둡니다. 이름 변경 템플릿에 {quality_profile}이(가) 있어야 합니다.",
  "qualityProfiles.library.openRenaming": "이름 변경 템플릿 열기",
  "qualityProfiles.library.loadFailed":
    "추가 품질 프로필을 불러오지 못했습니다.",
  "qualityProfiles.library.profileLabel": "품질 프로필",
  "qualityProfiles.library.remove": "{{name}} 제거",
  "qualityProfiles.library.removeDescription":
    "타이틀이 {{name}} 검색을 멈춥니다. 해당 찾는 항목과 대기 중인 릴리스는 취소되고, 아직 진행 중인 다운로드는 수동 가져오기를 기다립니다. 이미 보관 중인 파일은 디스크에 남으며, 아무것도 삭제되지 않습니다. 나중에 다시 추가해도 그 파일은 다시 연결되지 않습니다.",
  "qualityProfiles.library.removeTitle": "이 품질 프로필을 제거할까요?",
  "qualityProfiles.library.saveFailed":
    "추가 품질 프로필을 저장하지 못했습니다.",
  "qualityProfiles.merge.blockedHeading":
    "이 파일들은 대상 타이틀의 라이브러리가 추가하지 않은 품질 프로필에 속합니다:",
  "qualityProfiles.merge.planItemBlocked":
    "대상 타이틀의 라이브러리가 추가하지 않은 품질 프로필에 속합니다.",
  "qualityProfiles.merge.unnamedFile": "이름 없는 파일",
  "qualityProfiles.move.arrivedAsAdditional":
    "해당 품질 프로필에 이미 기본 파일이 있어 이 파일은 추가 파일로 보관됩니다.",
  "qualityProfiles.move.confirm": "이동",
  "qualityProfiles.move.description":
    "{{file}}이(가) 속할 품질 프로필을 선택하세요. 파일 이름이 그에 맞게 바뀝니다.",
  "qualityProfiles.move.destination": "품질 프로필",
  "qualityProfiles.move.done": "{{file}}이(가) 이제 {{name}}에 속합니다.",
  "qualityProfiles.move.failed": "파일을 이동하지 못했습니다.",
  "qualityProfiles.move.leftPrimary": "{{name}}에 이제 기본 파일이 없습니다.",
  "qualityProfiles.move.nothingDeleted":
    "아무것도 삭제되지 않습니다. 이 파일의 품질 프로필과 이름만 바뀝니다.",
  "qualityProfiles.move.title": "다른 품질 프로필로 이동",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "이 타이틀에는 {{name}} 품질 프로필이 없거나, 이 타이틀에서 꺼져 있습니다.",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "이 타이틀에는 {{name}} 품질 프로필이 없거나, 이 타이틀에서 꺼져 있습니다.",
  "qualityProfiles.title.help":
    "이 타이틀이 파일을 보관할 추가 품질 프로필을 선택하세요. 기본 품질 프로필은 항상 적용됩니다.",
  "qualityProfiles.title.keepFiles": "{{name}} 파일 보관",
  "qualityProfiles.newTitle.mainAlwaysOn": "항상 켜짐",
  "qualityProfiles.newTitle.help":
    "타이틀은 기본 품질 프로필과 라이브러리가 추가하는 각 프로필과 함께 추가되며, 각각의 파일을 보관합니다. 파일을 보관하지 않을 프로필은 끄세요.",
  "qualityProfiles.newTitle.heading": "이 타이틀이 파일을 보관하는 품질 프로필",
  "qualityProfiles.title.fromLibrary": "라이브러리에서",
  "qualityProfiles.searchResults.filterLabel": "결과 표시 대상",
  "qualityProfiles.mainBadge": "기본",
  "qualityProfiles.autoSearch.forProfile": "{{name}}(으)로 검색",
  "qualityProfiles.autoSearch.menuLabel": "검색할 품질 프로필 선택",
  "qualityProfiles.title.offConfirm": "끄기",
  "qualityProfiles.title.offDescription":
    "이 타이틀이 {{name}} 검색을 멈춥니다. 이 타이틀의 해당 찾는 항목과 대기 중인 릴리스는 취소되고, 아직 진행 중인 다운로드는 수동 가져오기를 기다립니다. 언제든지 다시 켤 수 있습니다.",
  "qualityProfiles.title.offTitle": "이 타이틀에서 {{name}}을(를) 끌까요?",
  "qualityProfiles.title.ownChoice": "이 타이틀에 설정됨",
  "qualityProfiles.title.saveFailed": "품질 프로필 선택을 저장하지 못했습니다.",
  "qualityProfiles.title.useLibrary": "라이브러리 설정 사용",
  "rename.blocked.episodeOutsideOrder":
    "이 파일에는 시리즈의 에피소드 순서에 번호가 없는 에피소드가 있어 현재 이름을 그대로 유지합니다.",
  "rename.blocked.episodeTypeUnknown":
    "이 파일에는 이 버전의 Scryer가 알지 못하는 유형의 에피소드가 있어 현재 이름을 그대로 유지합니다.",
  "rename.blocked.qualityProfileNamesUnavailable":
    "이 타이틀의 품질 프로필 이름을 읽을 수 없어 파일 이름을 그대로 유지합니다.",
  "settings.renameFunctionQualityProfileTitle": "품질 프로필",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile}은(는) 파일이 속한 추가 품질 프로필의 이름이며 기본 프로필에서는 비어 있으므로, 기본 파일 이름에서는 그룹이 빠집니다. 추가 품질 프로필이 있는 라이브러리에는 이 토큰이 필요합니다.",
  "settings.renameTokenQualityProfile": "품질 프로필 (추가 프로필만)",
  "wanted.decision.heldForOtherProfile": "다른 품질 프로필을 위해 보류됨",
  "notifications.title": "알림",
  "notifications.titleWithCount": "알림 ({{count}})",
  "notifications.empty": "아직 아무것도 없습니다",
  "notifications.emptyHint":
    "닫은 메시지와 백그라운드로 보낸 작업이 여기에 표시됩니다.",
  "notifications.background": "백그라운드에서 실행 중",
  "notifications.recent": "최근",
  "notifications.clearAll": "모두 지우기",
  "transcoding.title": "트랜스코딩",
  "transcoding.disabledByEnvironment":
    "이 서버의 호스트가 {{variable}}(으)로 트랜스코딩을 껐습니다. Scryer에서 켤 수 없습니다.",
  "transcoding.refusal.disabledByEnvironment":
    "이 서버의 호스트가 트랜스코딩을 껐습니다.",
  "transcoding.tab.settings": "설정",
  "transcoding.tab.profiles": "프로필",
  "transcoding.localWorker.machineName": "이 컴퓨터",
  "transcoding.localWorker.heading": "이 컴퓨터의 워커",
  "transcoding.localWorker.notStarted": "아직 시작되지 않음",
  "transcoding.localWorker.restartingAt": "{{time}}에 다시 시작합니다.",
  "transcoding.localWorker.restart": "워커 다시 시작",
  "transcoding.localWorker.restartStarted": "워커를 다시 시작하는 중입니다.",
  "transcoding.localWorker.restartConfirmTitle": "워커를 다시 시작할까요?",
  "transcoding.localWorker.restartConfirm":
    "작업을 처리하는 중입니다. 작업은 대기열로 돌아가 처음부터 다시 시작됩니다.",
  "transcoding.localWorker.exit.ended": "중지되었습니다.",
  "transcoding.localWorker.exit.usage":
    "중지되었습니다: Scryer가 시작할 때 준 인수를 거부했습니다.",
  "transcoding.localWorker.exit.stateUnusable":
    "중지되었습니다: 상태 폴더를 사용할 수 없습니다.",
  "transcoding.localWorker.exit.scratchUnusable":
    "중지되었습니다: 작업 폴더를 사용할 수 없습니다.",
  "transcoding.localWorker.exit.scratchLocked":
    "중지되었습니다: 다른 워커 프로세스가 작업 폴더를 사용 중입니다.",
  "transcoding.localWorker.exit.notEnrolled":
    "중지되었습니다: Scryer에 등록되어 있지 않습니다.",
  "transcoding.localWorker.exit.refused":
    "중지되었습니다: Scryer가 거부했습니다.",
  "transcoding.localWorker.exit.coreNotTrusted":
    "중지되었습니다: 응답한 Scryer가 등록된 Scryer가 아닙니다.",
  "transcoding.localWorker.exit.failed":
    "오류 후 중지되었습니다. 자세한 내용은 Scryer 로그에 있습니다.",
  "transcoding.localWorker.exit.killed":
    "갑자기 종료되었습니다. 자세한 내용은 Scryer 로그에 있습니다.",
  "transcoding.localWorker.exit.linkTimeout":
    "연결에서 제시간에 응답하지 않아 Scryer가 중지했습니다.",
  "transcoding.localWorker.exit.startFailed":
    "시작할 수 없습니다. 자세한 내용은 Scryer 로그에 있습니다.",
  "transcoding.local.enabledHelp":
    "이 컴퓨터에서 트랜스코딩 작업을 실행합니다. 켜면 Scryer의 트랜스코딩 워커와 ffmpeg가 설치되며, 각 릴리스는 사용 전에 검증됩니다. 끄면 제거됩니다.",
  "transcoding.local.enableTitle": "이 컴퓨터에서 트랜스코딩할까요?",
  "transcoding.local.enableDescription":
    "이 컴퓨터에서 트랜스코딩하려면 Scryer가 추가 소프트웨어인 트랜스코딩 워커와 ffmpeg를 설치해야 합니다.",
  "transcoding.local.enableConfirm": "설치하고 켜기",
  "transcoding.local.disableTitle": "이 컴퓨터에서 트랜스코딩을 중지할까요?",
  "transcoding.local.disableDescription":
    "이 컴퓨터에서의 트랜스코딩을 끄면 설치된 소프트웨어가 제거됩니다. 이 컴퓨터에서 실행 중인 작업은 중지되고 대기열로 돌아가 다른 워커를 기다린 뒤 처음부터 다시 시작됩니다.",
  "transcoding.local.disableConfirm": "끄고 제거",
  "transcoding.local.autoUpdateOffTitle": "자동 업데이트를 끌까요?",
  "transcoding.local.autoUpdateOffDescription":
    "업데이트를 끄면 Scryer가 취약점을 패치하기 위해 이 소프트웨어를 업데이트할 수 없습니다.",
  "transcoding.local.autoUpdateOffConfirm": "업데이트 끄기",
  "transcoding.local.autoUpdateHelp":
    "트랜스코딩 워커와 ffmpeg의 새 릴리스가 게시되면 설치합니다. 새 릴리스가 검증될 때까지 설치된 릴리스를 계속 사용합니다.",
  "transcoding.local.removing": "설치된 소프트웨어를 제거하는 중…",
  "transcoding.local.installNow": "지금 설치",
  "transcoding.managedFfmpeg.unavailable":
    "이 플랫폼용 Scryer ffmpeg 빌드는 없습니다.",
  "transcoding.managedFfmpeg.notInstalled": "설치되지 않았습니다.",
  "transcoding.managedFfmpeg.installed": "설치됨: {{version}}",
  "transcoding.managedFfmpeg.updateAvailable":
    "버전 {{version}}을(를) 사용할 수 있습니다.",
  "transcoding.managedFfmpeg.upToDate": "최신 상태입니다.",
  "transcoding.managedFfmpeg.notChecked":
    "아직 업데이트를 확인하지 않았습니다.",
  "transcoding.managedFfmpeg.lastChecked": "마지막 확인: {{time}}.",
  "transcoding.managedFfmpeg.check": "업데이트 확인",
  "transcoding.managedFfmpeg.outdated":
    "Scryer의 ffmpeg {{installed}}은(는) 너무 오래되어 디스크를 읽거나 메뉴를 표시하거나 미리 보기를 만들 수 없습니다. 다른 트랜스코딩은 계속 실행합니다. 디스크 작업을 하려면 {{required}}(으)로 업그레이드하세요.",
  "transcoding.managedFfmpeg.phase.verifying": "릴리스 {{version}} 검증 중…",
  "transcoding.managedFfmpeg.phase.downloading":
    "{{version}} 다운로드 중: {{total}} 중 {{downloaded}}",
  "transcoding.managedFfmpeg.phase.unpacking": "{{version}} 압축 해제 중…",
  "transcoding.managedFfmpeg.lastFailure":
    "마지막 시도가 실패했습니다({{time}}): {{reason}}",
  "transcoding.managedFfmpeg.autoUpdate": "자동 업데이트",
  "transcoding.managedFfmpeg.enabled": "이 컴퓨터에서 트랜스코딩",
  "transcoding.refusal.managedFfmpegHostTooSmall":
    "이 컴퓨터는 소형 호스트이므로 원격 워커와 SSH 호스트에서만 트랜스코딩합니다.",
  "transcoding.refusal.managedFfmpegNotInstalled":
    "Scryer ffmpeg가 설치되어 있지 않습니다.",
  "transcoding.refusal.managedFfmpegPlatformUnsupported":
    "이 플랫폼용 Scryer ffmpeg 빌드는 없습니다.",
  "transcoding.refusal.managedFfmpegInstallInProgress":
    "Scryer ffmpeg 설치 또는 업데이트가 이미 진행 중입니다.",
  "transcoding.refusal.managedFfmpegAlreadyInstalled":
    "Scryer ffmpeg가 이미 설치되어 있습니다. 변경하려면 업데이트를 사용하세요.",
  "transcoding.refusal.managedFfmpegNoUpdate":
    "더 새로운 Scryer ffmpeg 릴리스가 알려져 있지 않습니다.",
  "transcoding.refusal.managedFfmpegReleaseUnreachable":
    "ffmpeg 릴리스를 내려받을 수 없습니다. 나중에 다시 시도하세요.",
  "transcoding.refusal.managedFfmpegSignatureInvalid":
    "ffmpeg 릴리스의 서명을 검증할 수 없어 아무것도 설치하지 않았습니다.",
  "transcoding.refusal.managedFfmpegManifestInvalid":
    "Scryer가 ffmpeg 릴리스의 매니페스트를 읽을 수 없어 아무것도 설치하지 않았습니다.",
  "transcoding.refusal.managedFfmpegArchiveMismatch":
    "내려받은 ffmpeg 아카이브가 릴리스와 일치하지 않아 아무것도 설치하지 않았습니다.",
  "transcoding.refusal.managedFfmpegArchiveUnsafe":
    "ffmpeg 아카이브에 안전하지 않은 항목이 있어 아무것도 설치하지 않았습니다.",
  "transcoding.refusal.managedFfmpegBinaryMismatch":
    "아카이브의 ffmpeg가 릴리스와 일치하지 않아 아무것도 설치하지 않았습니다.",
  "transcoding.refusal.managedFfmpegWriteFailed":
    "이 컴퓨터에 Scryer ffmpeg를 저장할 수 없습니다.",
  "transcoding.refusal.managedFfmpegVerificationNotCompiled":
    "이 Scryer 빌드는 ffmpeg 릴리스를 검증할 수 없으므로 아무것도 설치하지 않습니다.",
  "transcoding.managedFfmpeg.binaryMissing":
    "이 릴리스의 바이너리가 없습니다. Scryer ffmpeg를 다시 사용하려면 다시 설치하세요.",
  "transcoding.refusal.managedFfmpegGlibcTooOld":
    "이 Scryer ffmpeg 빌드에는 glibc {{required}} 이상이 필요하지만 이 컴퓨터의 glibc는 {{host}}이므로 아무것도 설치하지 않았습니다.",
  "transcoding.refusal.managedFfmpegNewBinaryDidNotRun":
    "Scryer ffmpeg {{version}}을(를) 다운로드했지만 실행되지 않아 설치하지 않았습니다.",
  "transcoding.refusal.managedFfmpegNewBinaryDidNotRunKept":
    "Scryer ffmpeg {{version}}을(를) 다운로드했지만 실행되지 않아 사용하지 않습니다. {{kept}}을(를) 계속 사용합니다.",
  "transcoding.refusal.managedFfmpegNewBinaryTooOld":
    "Scryer ffmpeg {{version}}을(를) 다운로드했지만 Scryer에 필요한 것보다 오래된 버전으로 보고되어 설치하지 않았습니다.",
  "transcoding.refusal.managedFfmpegNewBinaryTooOldKept":
    "Scryer ffmpeg {{version}}을(를) 다운로드했지만 Scryer에 필요한 것보다 오래된 버전으로 보고되어 사용하지 않습니다. {{kept}}을(를) 계속 사용합니다.",
  "transcoding.refusal.managedFfmpegInstallFailed":
    "Scryer ffmpeg를 설치할 수 없습니다. 자세한 내용은 서버 로그를 확인하세요.",
  "transcoding.refusal.managedFfmpegRemoveFailed":
    "Scryer ffmpeg를 제거할 수 없습니다. Scryer가 곧 다시 시도합니다.",
  "transcoding.managedWorker.heading": "트랜스코딩 워커",
  "transcoding.managedWorker.binaryMissing":
    "이 릴리스의 워커가 없습니다. 이 컴퓨터에서 다시 트랜스코딩하려면 다시 설치하세요.",
  "transcoding.managedWorker.unavailable":
    "이 플랫폼용 트랜스코딩 워커 빌드는 제공되지 않습니다.",
  "transcoding.managedWorker.outdated":
    "워커 {{installed}}은(는) 이 버전의 Scryer에 필요한 {{required}}보다 오래되어 시작되지 않습니다. 이 컴퓨터에서 트랜스코딩하려면 {{required}}을(를) 설치하세요.",
  "transcoding.refusal.managedWorkerNotInstalled":
    "트랜스코딩 워커가 설치되어 있지 않습니다.",
  "transcoding.refusal.localWorkerSwitchedOff":
    "이 컴퓨터에서의 트랜스코딩이 꺼져 있어 다시 시작할 워커가 없습니다.",
  "transcoding.refusal.localWorkerNoScratch":
    "Scryer에 트랜스코딩용 작업 폴더가 없어 이 컴퓨터의 워커를 실행할 수 없습니다.",
  "transcoding.refusal.managedWorkerInstallInProgress":
    "트랜스코딩 워커의 설치 또는 업데이트가 이미 진행 중입니다.",
  "transcoding.refusal.managedWorkerAlreadyInstalled":
    "트랜스코딩 워커가 이미 설치되어 있습니다. 변경하려면 업데이트를 사용하세요.",
  "transcoding.refusal.managedWorkerNoUpdate":
    "트랜스코딩 워커의 더 새로운 릴리스가 알려져 있지 않습니다.",
  "transcoding.refusal.managedWorkerReleaseUnreachable":
    "트랜스코딩 워커 릴리스를 다운로드할 수 없습니다. 나중에 다시 시도하세요.",
  "transcoding.refusal.managedWorkerSignatureInvalid":
    "트랜스코딩 워커 릴리스의 서명을 검증할 수 없어 아무것도 설치하지 않았습니다.",
  "transcoding.refusal.managedWorkerManifestInvalid":
    "Scryer가 트랜스코딩 워커 릴리스의 매니페스트를 읽을 수 없어 아무것도 설치하지 않았습니다.",
  "transcoding.refusal.managedWorkerArchiveMismatch":
    "다운로드한 트랜스코딩 워커 아카이브가 릴리스와 일치하지 않아 아무것도 설치하지 않았습니다.",
  "transcoding.refusal.managedWorkerArchiveUnsafe":
    "트랜스코딩 워커 아카이브에 안전하지 않은 항목이 있어 아무것도 설치하지 않았습니다.",
  "transcoding.refusal.managedWorkerBinaryMismatch":
    "트랜스코딩 워커 아카이브의 프로그램이 릴리스와 일치하지 않아 아무것도 설치하지 않았습니다.",
  "transcoding.refusal.managedWorkerWriteFailed":
    "트랜스코딩 워커를 이 컴퓨터에 저장할 수 없습니다.",
  "transcoding.refusal.managedWorkerVerificationNotCompiled":
    "이 Scryer 빌드는 트랜스코딩 워커 릴리스를 검증할 수 없어 설치하지 않습니다.",
  "transcoding.refusal.managedWorkerGlibcTooOld":
    "이 트랜스코딩 워커 빌드에는 glibc {{required}} 이상이 필요하지만 이 컴퓨터에는 glibc {{host}}가 있어 아무것도 설치하지 않았습니다.",
  "transcoding.refusal.managedWorkerInstallFailed":
    "트랜스코딩 워커를 설치할 수 없습니다. 자세한 내용은 서버 로그를 확인하세요.",
  "transcoding.refusal.managedWorkerRemoveFailed":
    "트랜스코딩 워커를 제거할 수 없습니다. Scryer가 곧 다시 시도합니다.",
  "transcoding.refusal.managedWorkerNewBinaryDidNotRun":
    "트랜스코딩 워커 {{version}}을(를) 다운로드했지만 실행되지 않아 설치하지 않았습니다.",
  "transcoding.refusal.managedWorkerNewBinaryDidNotRunKept":
    "트랜스코딩 워커 {{version}}을(를) 다운로드했지만 실행되지 않아 사용하지 않습니다. {{kept}}을(를) 계속 사용합니다.",
  "transcoding.refusal.managedWorkerNewBinaryWrongVersion":
    "트랜스코딩 워커 {{version}}을(를) 다운로드했지만 다른 버전을 보고하여 설치하지 않았습니다.",
  "transcoding.refusal.managedWorkerNewBinaryWrongVersionKept":
    "트랜스코딩 워커 {{version}}을(를) 다운로드했지만 다른 버전을 보고하여 사용하지 않습니다. {{kept}}을(를) 계속 사용합니다.",
  "transcoding.settings.addWindow": "시간대 추가",
  "transcoding.settings.allowedAlways": "지금 트랜스코딩을 실행할 수 있습니다.",
  "transcoding.settings.allowedUntil":
    "{{time}}까지 트랜스코딩을 실행할 수 있습니다.",
  "transcoding.settings.blockedOutsideWindow":
    "지금은 트랜스코딩 일정 밖입니다.",
  "transcoding.settings.blockedPaused": "트랜스코딩이 일시 중지되었습니다.",
  "transcoding.settings.blockedUntil":
    "{{time}}까지는 트랜스코딩 일정 밖입니다.",
  "transcoding.settings.noWindows":
    "시간대 없음: 트랜스코딩은 언제든 실행할 수 있습니다.",
  "transcoding.settings.paused": "트랜스코딩 일시 중지",
  "transcoding.settings.pausedHelp":
    "이 설정을 끌 때까지 실행 중인 인코딩은 일시 중지되고 대기 중인 인코딩은 기다립니다.",
  "transcoding.settings.removeWindow": "시간대 제거",
  "transcoding.settings.saved": "트랜스코딩 설정을 저장했습니다.",
  "transcoding.settings.schedule": "일정",
  "transcoding.settings.scheduleHelp":
    "트랜스코딩은 이 인스턴스의 현지 시간 기준으로 이 시간대 안에서만 실행됩니다. 워커마다 자체 일정을 지정할 수 있습니다.",
  "transcoding.settings.windowEnd": "종료",
  "transcoding.settings.windowHelp":
    "종료가 시작보다 늦지 않은 시간대는 자정을 넘어 이어집니다. 시작과 종료가 같으면 시작부터 꼬박 24시간입니다.",
  "transcoding.settings.windowStart": "시작",
  "transcoding.settings.windowStartFor": "시간대 {{number}} 시작",
  "transcoding.settings.windowEndFor": "시간대 {{number}} 종료",
  "transcoding.detailsFor": "{{name}} 세부 정보",
  "transcoding.profile.audio": "오디오",
  "transcoding.profile.audioCopied": "오디오 트랙은 그대로 복사됩니다.",
  "transcoding.profile.deleteHelp":
    "트랜스코딩 프로필이 삭제됩니다. 되돌릴 수 없습니다.",
  "transcoding.profile.deleteTitle": "{{name}}을(를) 삭제할까요?",
  "transcoding.profile.empty": "아직 트랜스코딩 프로필이 없습니다.",
  "transcoding.profile.reportedBy": "보고한 곳: {{machines}}.",
  "transcoding.profile.noToneMappingMachine":
    "HDR을 SDR로 변환할 수 있다고 보고한 머신이 아직 없습니다. HDR 소스는 변환할 수 있는 머신이 생길 때까지 기다립니다.",
  "transcoding.profile.new": "새 프로필",
  "transcoding.profile.saved": "트랜스코딩 프로필을 저장했습니다.",
  "transcoding.profile.video": "비디오",
  "transcoding.profile.videoCopied": "비디오는 그대로 복사됩니다.",
  "transcoding.profile.title": "트랜스코딩 프로필",
  "transcoding.profile.editTitle": "트랜스코딩 프로필 편집",
  "transcoding.profile.usedBy": "사용처",
  "transcoding.profile.rules": "규칙:",
  "transcoding.profile.notUsed": "사용 안 함",
  "transcoding.profile.copiedUnchanged": "그대로 복사",
  "transcoding.profile.customArguments": "사용자 지정 인수",
  "transcoding.profile.qualityValue": "품질 {{value}}",
  "transcoding.profile.nothingEncoded":
    "비디오와 오디오가 모두 꺼져 있어 이 프로필은 아무것도 바꾸지 않습니다. 디스크를 그대로 복사하려면 리먹스를 선택하세요.",
  "transcoding.profile.kind.ENCODE": "인코딩",
  "transcoding.profile.kind.REMUX": "리먹스",
  "transcoding.profile.kindHelp.ENCODE":
    "비디오, 오디오 또는 둘 다 다시 인코딩합니다.",
  "transcoding.profile.kindHelp.REMUX":
    "Blu-ray 또는 DVD 디스크를 MKV 파일 하나로 복사합니다. 다시 인코딩하지 않으며 다른 파일은 그대로 둡니다.",
  "transcoding.profile.videoOffHelp": "끄면 비디오를 그대로 복사합니다.",
  "transcoding.profile.audioOffHelp":
    "끄면 모든 오디오 트랙을 그대로 복사합니다.",
  "transcoding.profile.appliesTo": "적용 대상",
  "transcoding.profile.blurayDiscs": "Blu-ray 또는 DVD 디스크",
  "transcoding.profile.remuxDiscs": "MKV 하나로 복사",
  "transcoding.profile.otherFiles": "그 밖의 모든 파일",
  "transcoding.profile.otherFilesLeft": "그대로 둠",
  "transcoding.profile.discFirst": "먼저",
  "transcoding.profile.discFirstValue": "메인 타이틀을 MKV 하나로 복사",
  "transcoding.profile.discThen": "그다음",
  "transcoding.profile.discThenEncode": "위 설정으로 인코딩",
  "transcoding.profile.discThenRemux": "복사한 그대로 원래 코덱으로 유지",
  "transcoding.profile.discLpcm": "LPCM 오디오",
  "transcoding.profile.discLpcmValue": "FLAC으로 저장",
  "transcoding.field.output": "출력",
  "transcoding.hardware.setByArguments": "비디오 인수로 정해짐",
  "transcoding.help.hardware":
    "GPU 우선은 GPU에서 인코딩하고, 작업을 맡을 GPU가 없으면 CPU에서 인코딩합니다. GPU 필수는 GPU에서만 인코딩합니다.",
  "transcoding.expert.videoArguments": "비디오 인수",
  "transcoding.expert.audioArguments": "오디오 인수",
  "transcoding.expert.commandLine": "명령줄",
  "transcoding.expert.test": "테스트",
  "transcoding.expert.testMachine": "테스트 대상",
  "transcoding.expert.noTestMachine":
    "테스트할 머신이 없습니다. 이 컴퓨터에서의 트랜스코딩을 켜거나, SSH 호스트를 추가하거나, 워커를 연결하세요.",
  "transcoding.expert.testPassed":
    "{{machine}}에서 통과: {{seconds}}초 동안 {{frames}}프레임",
  "transcoding.expert.testFailed": "{{machine}}에서 실패",
  "transcoding.refusal.testNothingToTest":
    "테스트할 비디오 또는 오디오 인수를 추가하세요.",
  "transcoding.refusal.testMachineNotFound":
    "해당 워커는 더 이상 존재하지 않습니다.",
  "transcoding.refusal.testMachineNotConnected":
    "해당 워커가 연결되어 있지 않습니다.",
  "transcoding.refusal.testMachineTooOld":
    "해당 워커의 버전은 테스트를 실행할 수 없습니다. 인수를 테스트하려면 업데이트하세요.",
  "transcoding.refusal.testMachineBusy":
    "해당 머신이 트랜스코드 작업을 실행 중입니다. 작업이 끝난 뒤 다시 시도하세요.",
  "transcoding.refusal.testMachineTesting":
    "해당 머신이 이미 테스트를 실행 중입니다.",
  "transcoding.refusal.testConnectionLost":
    "테스트가 끝나기 전에 워커 연결이 끊어졌습니다.",
  "transcoding.refusal.testNoAnswer":
    "워커가 테스트 종료 결과를 보고하지 않았습니다.",
  "transcoding.refusal.testMachineUnable":
    "워커가 테스트를 실행할 수 없습니다: ffmpeg 또는 작업 폴더를 사용할 수 없습니다.",
  "transcoding.refusal.testTimedOut":
    "테스트가 제한 시간 안에 끝나지 않았습니다.",
  "transcoding.compare.action": "테스트 및 육안 확인",
  "transcoding.compare.title": "원본과 비교",
  "transcoding.compare.description":
    "머신이 파일 영상의 30초를 복사하고, 그 복사본을 저장 여부와 관계없이 이 양식의 현재 설정으로 인코딩합니다. 두 영상을 여기서 함께 재생합니다.",
  "transcoding.compare.caveat":
    "일부 형식에서만 작동하며 모든 형식에서 작동한다고 보장하지 않습니다.",
  "transcoding.compare.titleField": "타이틀",
  "transcoding.compare.file": "파일",
  "transcoding.compare.noFiles": "이 타이틀에는 파일이 없습니다.",
  "transcoding.compare.start": "시작 위치",
  "transcoding.compare.run": "비교",
  "transcoding.compare.running": "구간을 복사하고 인코딩하는 중…",
  "transcoding.compare.failed": "비교가 완료되지 않았습니다.",
  "transcoding.compare.source": "원본",
  "transcoding.compare.encode": "인코딩",
  "transcoding.compare.halfSize": "{{half}} · {{size}}",
  "transcoding.compare.play": "재생",
  "transcoding.compare.pause": "일시 정지",
  "transcoding.compare.position": "재생 위치",
  "transcoding.compare.sideBySide": "나란히",
  "transcoding.compare.dividerMode": "분할선",
  "transcoding.compare.fullScreen": "전체 화면",
  "transcoding.compare.exitFullScreen": "전체 화면 종료",
  "transcoding.compare.cannotPlay":
    "브라우저에서 이 파일을 재생할 수 없습니다.",
  "transcoding.compare.loadFailed": "이 파일을 불러올 수 없습니다.",
  "transcoding.refusal.testNoVideoEncode":
    "이 프로필은 영상을 인코딩하지 않으므로 비교할 것이 없습니다.",
  "transcoding.refusal.testSourceNotPlayable":
    "비교에서는 {{codec}} 원본 영상을 표시할 수 없습니다.",
  "transcoding.refusal.testSourceDolbyVision":
    "비교에서는 Dolby Vision 프로필 {{profile}}을(를) 표시할 수 없습니다.",
  "transcoding.refusal.testStartOutOfRange":
    "시작 위치는 파일 안에 있어야 합니다. 파일 길이는 {{seconds}}초입니다.",
  "transcoding.refusal.testMachineCannotEncode":
    "해당 머신에는 이 프로필의 영상용 인코더가 없습니다.",
  "transcoding.refusal.testSourceChanged":
    "머신이 읽는 동안 파일이 변경되었습니다.",
  "transcoding.qualityProfile.help":
    "이 품질 프로필로 가져온 파일을 트랜스코딩 프로필로 변환합니다.",
  "transcoding.qualityProfile.noProfiles": "아직 트랜스코딩 프로필이 없습니다.",
  "transcoding.qualityProfile.createProfile": "트랜스코딩 프로필 만들기",
  "transcoding.qualityProfile.noTranscode": "트랜스코딩 안 함",
  "transcoding.qualityProfile.original": "원본 파일",
  "transcoding.original.placeholder": "유지 또는 삭제 선택",
  "transcoding.qualityProfile.profile": "트랜스코딩 프로필",
  "transcoding.qualityProfile.saved": "트랜스코딩 선택을 저장했습니다.",
  "transcoding.original.KEEP": "원본 유지",
  "transcoding.original.DELETE": "원본 삭제",
  "transcoding.originalHelp.KEEP":
    "인코딩이 라이브러리에 들어간 뒤에도 원본 파일은 유지됩니다.",
  "transcoding.originalHelp.DELETE":
    "인코딩이 검증되어 라이브러리에 들어가면 원본 파일은 제거되며, 휴지통이 켜져 있으면 휴지통으로 이동합니다. 디스크의 경우 다운로드 클라이언트에서 ‘완료 시 제거’가 켜져 있으면 부가 영상을 포함한 다운로드 전체가 영구 삭제됩니다. 토렌트는 먼저 시딩을 마칩니다.",
  "transcoding.mediaInfo.sectionSource": "인코딩 원본",
  "transcoding.mediaInfo.kind": "생성 방식",
  "transcoding.mediaInfo.kind.TRANSCODE": "Scryer 트랜스코딩",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE": "Scryer 밖에서 만든 인코딩",
  "transcoding.queue.action": "트랜스코딩",
  "transcoding.queue.title": "이 파일 트랜스코딩",
  "transcoding.queue.description":
    "Scryer가 선택한 프로필로 이 파일을 인코딩하며, 바꾸기를 선택하지 않으면 원본을 옆에 그대로 둡니다.",
  "transcoding.queue.pickProfile": "프로필 선택",
  "transcoding.queue.replace": "원본 바꾸기",
  "transcoding.queue.replaceHelp":
    "인코딩 결과가 라이브러리에 들어가면 휴지통 설정에 따라 원본을 제거합니다.",
  "transcoding.queue.queued": "트랜스코딩 대기열에 추가했습니다.",
  "transcoding.queue.retried":
    "트랜스코딩 프로필의 현재 설정으로 다시 대기열에 추가했습니다.",
  "transcoding.queue.failed": "트랜스코딩을 대기열에 추가할 수 없습니다.",
  "transcoding.mediaInfo.originalReplaced": "원본이 바뀜",
  "transcoding.mediaInfo.originalReplacedHelp":
    "이 인코딩의 원본 파일이 그 후 업그레이드, 교체 또는 삭제되었습니다.",
  "transcoding.mediaInfo.sourceFile": "원본 파일",
  "transcoding.mediaInfo.quality": "품질",
  "transcoding.record.button": "트랜스코딩 정보",
  "transcoding.record.title": "트랜스코딩 정보",
  "transcoding.record.description": "Scryer가 이 파일을 만드는 데 사용한 것.",
  "transcoding.record.none":
    "이 파일에는 트랜스코딩 기록이 보관되어 있지 않습니다.",
  "transcoding.record.sectionProfile": "프로필 설정",
  "transcoding.record.sectionChoices": "자동 선택",
  "transcoding.record.sectionInput": "인코더 입력",
  "transcoding.record.sectionTool": "트랜스코더",
  "transcoding.record.profile": "프로필",
  "transcoding.record.revision": "리비전",
  "transcoding.record.videoEncoder": "비디오 인코더",
  "transcoding.record.rate": "전송률 제어",
  "transcoding.record.rate.CRF": "CRF {{value}}",
  "transcoding.record.rate.CQ": "CQ {{value}}",
  "transcoding.record.rate.QUALITY": "품질 {{value}}",
  "transcoding.record.rate.BITRATE": "{{value}} kbps",
  "transcoding.record.preset": "속도 프리셋",
  "transcoding.record.presetSource.PROFILE": "{{preset}}, 프로필에서 지정",
  "transcoding.record.presetSource.EFFORT_DEFAULT":
    "{{preset}}, 작업 강도에 대한 인코더 기본값",
  "transcoding.record.hdr.SDR": "HDR 아님",
  "transcoding.record.hdr.KEPT": "HDR 유지",
  "transcoding.record.hdr.KEPT_WITHOUT_METADATA":
    "HDR 유지, 마스터링 메타데이터 없음",
  "transcoding.record.hdr.TONE_MAPPED": "HDR을 SDR로 변환함",
  "transcoding.record.fields": "인터레이스",
  "transcoding.record.fields.PROGRESSIVE": "프로그레시브, 그대로 유지",
  "transcoding.record.fields.SOFT_TELECINE":
    "풀다운 플래그가 있는 필름, 그대로 유지",
  "transcoding.record.fields.HARD_TELECINE":
    "텔레시네된 필름, 필름 프레임 속도로 역텔레시네",
  "transcoding.record.fields.INTERLACED":
    "인터레이스, 필드 속도로 디인터레이스",
  "transcoding.record.fields.MIXED":
    "혼합 또는 불확실, 필드 속도로 디인터레이스",
  "transcoding.record.fields.UNKNOWN": "이 버전에서 알 수 없음",
  "transcoding.record.filmRate.APPLIED":
    "풀다운 플래그가 있는 필름, 필름 프레임 속도로 설정",
  "transcoding.record.filmRate.UNKNOWN":
    "풀다운 플래그가 있는 필름, 결과를 이 버전에서 알 수 없음",
  "transcoding.record.filmRate.KEPT.NO_FIRST_FRAME":
    "풀다운 플래그가 있는 필름, 원본 타이밍 유지: 첫 프레임에 타임스탬프가 없음",
  "transcoding.record.filmRate.KEPT.NO_TIME":
    "풀다운 플래그가 있는 필름, 원본 타이밍 유지: 타임스탬프가 없는 프레임이 있음",
  "transcoding.record.filmRate.KEPT.UNEVEN_STEP":
    "풀다운 플래그가 있는 필름, 원본 타이밍 유지: 2개 또는 3개 필드 동안 표시되지 않는 프레임이 있음",
  "transcoding.record.filmRate.KEPT.OFF_RATE":
    "풀다운 플래그가 있는 필름, 원본 타이밍 유지: 필름 프레임 속도에 맞지 않는 프레임이 있음",
  "transcoding.record.filmRate.KEPT.UNREAD":
    "풀다운 플래그가 있는 필름, 원본 타이밍 유지: 프레임 타임스탬프를 읽을 수 없음",
  "transcoding.record.filmRate.KEPT.OUT_OF_TIME":
    "풀다운 플래그가 있는 필름, 원본 타이밍 유지: 모든 프레임을 읽는 데 너무 오래 걸림",
  "transcoding.record.filmRate.KEPT.COMPARISON":
    "풀다운 플래그가 있는 필름, 원본 타이밍 유지: 비교는 원본 타이밍을 유지함",
  "transcoding.record.filmRate.KEPT.UNKNOWN":
    "풀다운 플래그가 있는 필름, 원본 타이밍 유지: 이유를 이 버전에서 알 수 없음",
  "transcoding.record.filmRate.atFrame": "{{reason}} (프레임 {{frame}})",
  "transcoding.record.bitDepth.SOURCE": "원본과 동일",
  "transcoding.record.sourceBitDepth": "원본 비트 심도",
  "transcoding.record.bits": "{{count}}비트",
  "transcoding.record.bits.one": "{{count}}비트",
  "transcoding.record.notices": "유지되지 않는 항목",
  "transcoding.record.contentType": "콘텐츠 유형",
  "transcoding.record.contentType.ANIME": "애니메",
  "transcoding.record.contentType.ANIMATION": "애니메이션",
  "transcoding.record.contentType.ACTION": "액션",
  "transcoding.record.contentType.STANDARD": "표준",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_FACET_ANIME":
    "애니메 분류에 있음",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_EXTERNAL_ID":
    "애니메 카탈로그 ID가 있음",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_TAG":
    "애니메 태그가 있음",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIME":
    "장르: 애니메",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIMATION":
    "장르: 애니메이션",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ACTION":
    "장르: 액션",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_NO_SIGNAL":
    "다른 유형을 가리키는 정보 없음",
  "transcoding.record.tuning": "콘텐츠 유형별 설정",
  "transcoding.record.tuningChange":
    "{{setting}}을(를) {{after}}(으)로 설정 (표 {{version}})",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_EXPERT_PROFILE":
    "없음: 전문가 프로필의 설정을 그대로 사용합니다",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_ENCODER":
    "없음: 이 인코더에는 콘텐츠 유형별 설정이 없습니다",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_CONTENT":
    "콘텐츠 유형을 감지했습니다. 이 유형에 대해 바뀐 설정은 없습니다",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_BY_CONTENT_OFF":
    "없음: 이 프로필은 콘텐츠 유형에 따라 설정을 고르지 않습니다",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NO_VIDEO_ENCODE":
    "없음: 영상은 그대로 복사됩니다",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_CONTENT_UNKNOWN":
    "없음: 타이틀의 콘텐츠 유형을 알 수 없습니다",
  "transcoding.record.tuningSkipped": "{{setting}} 제외됨: {{reason}}",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_NOT_SCRYER_FFMPEG":
    "실행기의 ffmpeg가 Scryer 빌드가 아닙니다",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_FIELD_NOT_READ":
    "실행기가 이 설정을 읽지 않습니다",
  "transcoding.record.tuningSetting.x265Tune": "x265 튜닝(tune)",
  "transcoding.record.tuningSetting.svtAv1VarianceBoostStrength":
    "SVT-AV1 variance boost 강도",
  "transcoding.record.argumentsCutByWorker":
    "워커가 보고 한도에 맞추려고 이 명령을 줄였습니다.",
  "transcoding.record.argumentsCutByScryer":
    "Scryer는 전체 명령을 실행했습니다. 이 기록은 한도에 맞추려고 줄여서 보관합니다.",
  "transcoding.record.origin.RUN_BY_SCRYER": "Scryer가 실행한 그대로",
  "transcoding.record.origin.AWAITING_REPORT":
    "워커가 실행한 인수를 아직 보고하지 않았습니다",
  "transcoding.record.notReportedYet": "아직 보고되지 않음",
  "transcoding.record.origin.NOT_REPORTED":
    "워커가 이 실행의 인수를 보고하지 않았습니다",
  "transcoding.record.notReported": "보고되지 않음",
  "transcoding.record.origin.REPORTED_BY_WORKER": "워커가 실행한 그대로",
  "transcoding.record.commandLine": "명령줄",
  "transcoding.record.noArguments": "아직 기록된 인수가 없습니다.",
  "transcoding.record.refused": "Scryer가 인수를 만들지 못했습니다({{code}}).",
  "transcoding.record.executor": "실행 위치",
  "transcoding.record.executor.SCRYER_FFMPEG": "Scryer의 ffmpeg",
  "transcoding.record.executor.SSH_HOST": "SSH 호스트",
  "transcoding.record.executor.REMOTE_WORKER": "원격 워커",
  "transcoding.record.encoderLibrary": "인코더 라이브러리",
  "transcoding.record.ffmpegVersion": "ffmpeg 버전",
  "transcoding.record.ffmpegRelease": "ffmpeg 릴리스",
  "transcoding.record.distribution": "ffmpeg 빌드",
  "transcoding.record.distribution.SCRYER_MANAGED":
    "Scryer가 관리하는 scryer-ffmpeg",
  "transcoding.record.distribution.SCRYER_FORK": "scryer-ffmpeg",
  "transcoding.record.forkReleaseTag": "scryer-ffmpeg 릴리스",
  "transcoding.record.forkLevel": "포크 수준",
  "transcoding.field.audioAction": "오디오 트랙",
  "transcoding.field.bitDepth": "비트 심도",
  "transcoding.field.bitratePerChannel": "채널당 비트레이트",
  "transcoding.field.channels": "채널",
  "transcoding.field.effort": "처리 강도",
  "transcoding.field.format": "형식",
  "transcoding.field.hardware": "하드웨어",
  "transcoding.field.byContent": "콘텐츠 유형에 따라 인코더 설정 선택",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "언어",
  "transcoding.field.level": "수준",
  "transcoding.field.lossless": "무손실 오디오",
  "transcoding.field.quality": "품질",
  "transcoding.field.qualityScale": "품질(1~10)",
  "transcoding.field.resolution": "해상도",
  "transcoding.help.effort":
    "강도를 높이면 같은 품질에서 파일이 작아지지만 시간이 더 걸립니다.",
  "transcoding.help.byContent":
    "Scryer는 애니메이션과 실사를 구분하고, 해당 영상 유형에 맞게 인코더가 제공하는 튜닝을 더합니다. 품질, 비트레이트, 속도는 설정한 그대로 유지됩니다.",
  "transcoding.help.qualityScale":
    "10이 가장 높은 품질이며 파일도 가장 큽니다.",
  "transcoding.help.resolution":
    "‘원본과 동일’은 원래 프레임 크기를 유지합니다.",
  "transcoding.help.simpleVideo":
    "간단에서는 비트 심도와 처리 강도를 Scryer가 고릅니다.",
  "transcoding.help.hdr":
    "SDR로 변환은 HDR 소스를 SDR로 바꾸고 Dolby Vision을 버립니다. SDR 소스는 그대로 인코딩됩니다. H.264는 항상 8비트 SDR입니다.",
  "transcoding.level.SIMPLE": "간단",
  "transcoding.level.INTERMEDIATE": "중급",
  "transcoding.level.EXPERT": "전문가",
  "transcoding.levelHelp.SIMPLE":
    "품질 사전 설정을 고르면 나머지는 Scryer가 정합니다.",
  "transcoding.levelHelp.INTERMEDIATE":
    "품질을 1~10으로 정하고 HDR, 비트 심도, 처리 강도를 선택합니다.",
  "transcoding.levelHelp.EXPERT": "ffmpeg 인수를 직접 작성합니다.",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.videoFormat.H264": "H.264",
  "transcoding.resolution.SAME_AS_SOURCE": "원본과 동일",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "고품질",
  "transcoding.qualityPreset.BALANCED": "균형",
  "transcoding.qualityPreset.SMALL_FILE": "작은 파일",
  "transcoding.hdr.AUTOMATIC": "자동",
  "transcoding.hdr.TO_SDR": "SDR로 변환",
  "transcoding.hdr.KEEP": "HDR 유지",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION": "HDR 유지, Dolby Vision 제거",
  "transcoding.bitDepth.TEN": "10비트",
  "transcoding.bitDepth.EIGHT": "8비트",
  "transcoding.bitDepth.SAME_AS_SOURCE": "원본과 동일",
  "transcoding.effort.SLOW": "느림(작은 파일)",
  "transcoding.effort.NORMAL": "보통",
  "transcoding.effort.FAST": "빠름(큰 파일)",
  "transcoding.hardware.PREFER_GPU": "GPU 우선",
  "transcoding.hardware.GPU_ONLY": "GPU 필수",
  "transcoding.hardware.CPU_ONLY": "CPU만",
  "transcoding.help.audioAction.CONVERT_EVERY_TRACK":
    "오디오 트랙은 {{format}}(으)로 인코딩됩니다.",
  "transcoding.help.audioAction.ADD_STEREO_TRACK":
    "원본 오디오 트랙은 유지되고 {{format}} 스테레오 트랙이 추가됩니다.",
  "transcoding.expert.argumentsBlank":
    "인수 없이 켜져 있습니다. ffmpeg 인수를 입력하거나 끄세요.",
  "transcoding.expert.needsPermission":
    "전문가 모드에는 {{permission}} 권한이 필요합니다.",
  "transcoding.expert.videoArgumentsHelp":
    "인코더는 -c:v로, 필터는 -vf로 지정하세요. -vcodec이나 -filter:v 같은 다른 표기는 거부됩니다.",
  "transcoding.expert.audioArgumentsHelp":
    "인코더는 -c:a로, 필터는 -af로 지정하세요. -acodec이나 -filter:a 같은 다른 표기는 거부됩니다.",
  "transcoding.profile.confirmDiscardTitle":
    "이 프로필의 변경 사항을 버릴까요?",
  "transcoding.profile.confirmDiscardDescription":
    "이 프로필에서 저장하지 않은 변경 사항이 사라집니다.",
  "transcoding.gpu.dolbyVisionRefusedAutomatic":
    "GPU 인코더는 Dolby Vision을 기록할 수 없으므로, GPU 필수에서는 Dolby Vision이 있는 미디어 파일이 거부됩니다.",
  "transcoding.gpu.byContentOnCpu":
    "SVT-AV1 또는 x265로 CPU에서 인코딩할 때만 적용됩니다.",
  "transcoding.gpu.eightBitOnCpu":
    "8비트 출력은 CPU 인코딩으로만 만들 수 있으므로, 8비트보다 깊은 원본은 CPU에서 인코딩됩니다.",
  "transcoding.gpu.eightBitRefused":
    "8비트 출력은 CPU 인코딩으로만 만들 수 있으므로, GPU 필수에서는 8비트보다 깊은 원본이 거부됩니다.",
  "transcoding.gpu.dolbyVisionOnCpu":
    "GPU 인코더는 Dolby Vision을 기록할 수 없으므로, Dolby Vision이 있는 미디어 파일은 CPU에서 인코딩됩니다.",
  "transcoding.gpu.dolbyVisionRefused":
    "GPU 인코더는 Dolby Vision을 기록할 수 없으므로, GPU 필수에서는 Dolby Vision이 있는 미디어 파일이 거부됩니다. HDR 유지, Dolby Vision 제거를 선택하면 GPU에서 인코딩됩니다.",
  "transcoding.gpu.effortNvencOnly":
    "GPU에서는 NVIDIA 인코더만 처리 강도를 사용합니다.",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "모든 트랙 변환",
  "transcoding.audioAction.ADD_STEREO_TRACK": "스테레오 트랙 추가",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "스테레오",
  "transcoding.audioChannels.SAME_AS_SOURCE": "원본과 동일",
  "transcoding.audioChannels.SURROUND_51": "5.1 서라운드",
  "transcoding.lossless.KEEP": "무손실 트랙 유지",
  "transcoding.lossless.CONVERT": "무손실 트랙 변환",
  "transcoding.audioLanguages.ALL": "모든 언어",
  "transcoding.audioLanguages.ORIGINAL_AND_USER": "원어 및 선호 언어",
  "transcoding.refusal.audioBitrateNotOffered":
    "해당 오디오 비트레이트는 제공되지 않습니다.",
  "transcoding.refusal.expertArguments":
    "이 ffmpeg 인수는 이 프로필에 맞지 않습니다. 프로필의 인코더를 지정하는지 확인하세요.",
  "transcoding.refusal.expertArgumentsNamed":
    "인수가 지정한 {{argument}}은(는) 이 프로필의 인코더가 아닙니다. -c:v로 프로필의 인코더를 지정하세요.",
  "transcoding.refusal.expertText":
    "ffmpeg 인수를 읽을 수 없습니다. 모든 따옴표를 닫고 백슬래시로 끝내지 마세요.",
  "transcoding.refusal.expertTextNamed":
    "{{argument}}에서 ffmpeg 인수를 읽을 수 없습니다. 모든 따옴표를 닫고 백슬래시로 끝내지 마세요.",
  "transcoding.refusal.expertTooLong": "ffmpeg 인수가 너무 깁니다. 줄이세요.",
  "transcoding.refusal.expertTooLongNamed":
    "{{argument}}(으)로 시작하는 인수가 너무 깁니다. 줄이세요.",
  "transcoding.refusal.expertWord":
    "불필요한 단어를 제거하세요. 출력은 Scryer가 직접 쓰므로 모든 단어는 옵션이나 그 값이어야 합니다.",
  "transcoding.refusal.expertWordNamed":
    "{{argument}}을(를) 제거하세요. 출력은 Scryer가 직접 쓰므로 모든 단어는 옵션이나 그 값이어야 합니다.",
  "transcoding.refusal.expertOption":
    "Scryer가 직접 설정하거나 인코딩 범위를 벗어나는 옵션을 제거하세요.",
  "transcoding.refusal.expertOptionNamed":
    "{{argument}}을(를) 제거하세요. Scryer가 직접 설정하거나 인코딩 범위를 벗어나는 옵션입니다.",
  "transcoding.refusal.expertNoValue":
    "값이 없는 옵션이 있습니다. 값을 지정하거나 옵션을 제거하세요.",
  "transcoding.refusal.expertNoValueNamed":
    "{{argument}}에 값을 지정하거나 제거하세요.",
  "transcoding.refusal.expertSpelling":
    "인코더는 -c:v 또는 -c:a로, 필터는 -vf 또는 -af로 지정하세요.",
  "transcoding.refusal.expertSpellingNamed":
    "{{argument}}을(를) 허용된 형식으로 쓰세요. 비디오는 -c:v와 -vf, 오디오는 -c:a와 -af입니다.",
  "transcoding.refusal.expertSpellingAs": "{{accepted}}(으)로 쓰세요.",
  "transcoding.refusal.expertSpellingNamedAs":
    "{{argument}}을(를) {{accepted}}(으)로 쓰세요.",
  "transcoding.refusal.expertFilters":
    "필터 체인은 하나만 쓰고 필터는 쉼표로 구분하세요.",
  "transcoding.refusal.expertFiltersNamed":
    "두 번째 {{argument}}을(를) 제거하세요. 필터 체인은 하나만 쓰고 필터는 쉼표로 구분하세요.",
  "transcoding.refusal.expertStreams":
    "오디오 인수의 메타데이터 옵션은 -metadata:s:a처럼 오디오 스트림을 지정해야 합니다.",
  "transcoding.refusal.expertStreamsNamed":
    "{{argument}}은(는) -metadata:s:a처럼 오디오 스트림을 지정해야 합니다.",
  "transcoding.refusal.expertEncoder": "-c:v로 비디오 인코더를 지정하세요.",
  "transcoding.refusal.expertEncoderNamed":
    "{{argument}}을(를) 인코더로 바꾸세요. 스트림을 그대로 두려면 인수를 비워 두세요.",
  "transcoding.refusal.nameRequired": "이름을 입력하세요.",
  "transcoding.refusal.nameTooLong": "이름이 너무 깁니다.",
  "transcoding.refusal.profileInUse":
    "품질 프로필이 이 트랜스코딩 프로필을 사용 중입니다. 먼저 그 선택을 해제하세요.",
  "transcoding.refusal.profileNameTaken":
    "이 이름의 트랜스코딩 프로필이 이미 있습니다.",
  "transcoding.refusal.profileNotFound":
    "이 트랜스코딩 프로필은 더 이상 존재하지 않습니다.",
  "transcoding.refusal.qualityOutOfRange": "품질은 1~10이어야 합니다.",
  "transcoding.refusal.qualityProfileNotFound":
    "이 품질 프로필은 더 이상 존재하지 않습니다.",
  "transcoding.refusal.qualityProfileNotSaved":
    "트랜스코딩 프로필을 고르기 전에 이 품질 프로필을 저장하세요.",
  "transcoding.refusal.originalNotChosen":
    "원본 파일을 유지할지 삭제할지 선택하세요.",
  "transcoding.refusal.settingNotAtLevel":
    "{{field}}은(는) 이 수준에서 사용할 수 없습니다.",
  "transcoding.refusal.settingNotCarriedOut":
    "{{field}}은(는) 아직 어떤 트랜스코딩에서도 적용할 수 없습니다. 다른 값을 선택하거나 비워 두세요.",
  "transcoding.refusal.sdrOnlyFormat": "H.264는 항상 8비트 SDR입니다.",
  "transcoding.refusal.settingRequired": "{{field}}은(는) 필수입니다.",
  "transcoding.refusal.settingNotForKind":
    "{{field}}은(는) 리먹스 프로필에 적용되지 않습니다.",
  "transcoding.refusal.nothingToEncode":
    "이 프로필은 아무것도 변환하지 않습니다. 비디오, 오디오 또는 둘 다를 켜세요.",
  "transcoding.refusal.tooManyWindows":
    "일정에는 시간대를 최대 {{max}}개까지 둘 수 있습니다.",
  "transcoding.refusal.unnamedSetting": "어떤 설정",
  "transcoding.refusal.windowTimeInvalid":
    "시간대 {{window}}의 시작 또는 종료 시간이 올바르지 않습니다.",
  "transcoding.refusal.windowWithoutDays":
    "시간대 {{window}}에 선택된 요일이 없습니다.",
  "transcoding.refusal.workerScheduleWindowsNotTaken":
    "여기서는 워커의 자체 시간대만 설정할 수 있습니다.",
  "transcoding.refusal.workerAlreadyRevoked": "이 워커는 이미 해지되었습니다.",
  "transcoding.refusal.workerLimitReached":
    "워커는 최대 {{max}}개까지 등록할 수 있습니다.",
  "transcoding.refusal.workerNameReserved":
    "이 이름은 Scryer가 직접 시작하는 워커용으로 예약되어 있습니다. 콜론이 없고 local이 아닌 이름을 고르세요.",
  "transcoding.refusal.workerStartedByScryer":
    "이 워커는 Scryer가 직접 시작합니다. 해당 SSH 호스트나 로컬 워커 설정에서 변경하세요.",
  "transcoding.refusal.workerNameTaken": "이 이름의 워커가 이미 있습니다.",
  "transcoding.refusal.pairingNotFound":
    "이 워커는 더 이상 대기 중이 아닙니다. 워커의 앱에서 다시 연결하세요.",
  "transcoding.refusal.pairingAlreadyRegistered":
    "이 컴퓨터는 이미 워커로 등록되어 있습니다. 다시 연결하려면 목록에서 제거하세요.",
  "transcoding.refusal.pairingDisabled":
    "트랜스코딩이 꺼져 있거나 Scryer가 워커를 받지 않는 동안에는 이 방법으로 연결할 수 없습니다.",
  "transcoding.refusal.workerNotFound": "이 워커는 더 이상 존재하지 않습니다.",
  "transcoding.health.scratchNotWritable":
    "작업 폴더가 쓰기 테스트에 실패했습니다.",
  "transcoding.health.scratchBelowFloor":
    "작업 폴더의 여유 공간이 워커에 필요한 양보다 적습니다.",
  "transcoding.health.ffmpegMissing": "ffmpeg를 찾을 수 없습니다.",
  "transcoding.health.noUsableEncoder":
    "워커의 ffmpeg에 Scryer가 사용할 수 있는 인코더가 없습니다.",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder":
    "워커가 하드웨어만 쓰도록 설정되어 있지만 테스트를 통과한 하드웨어 인코더가 없습니다.",
  "transcoding.health.clockSkew":
    "워커의 시계가 Scryer의 시계와 연결이 허용하는 범위보다 더 차이 납니다.",
  "transcoding.health.scratchGroupWritable":
    "작업 폴더의 그룹에 속한 다른 사용자가 폴더 안의 파일을 변경할 수 있습니다. 이 폴더에서 그룹의 쓰기 권한을 제거하세요.",
  "transcoding.health.sourceGuardUnavailable":
    "워커가 ffmpeg의 소스 파일 읽기를 보호할 수 없어 작업을 받지 않습니다.",
  "transcoding.health.probing":
    "워커가 시작 중이며 작업 폴더와 ffmpeg를 아직 테스트하고 있습니다. 테스트가 끝나면 작업을 받습니다.",
  "transcoding.health.paused":
    "워커가 해당 컴퓨터에서 일시 중지되었습니다. 그곳에서 다시 시작할 때까지 새 작업을 받지 않습니다.",
  "transcoding.health.ffmpegTooOld":
    "워커의 ffmpeg {{release}}은(는) Scryer가 사용하는 가장 오래된 버전인 {{minimum}}보다 오래되어 작업을 받지 않습니다.",
  "transcoding.health.ffmpegReleaseUnknown":
    "워커의 ffmpeg가 버전 번호를 보고하지 않습니다. Scryer에는 ffmpeg {{minimum}} 이상이 필요하므로 작업을 받지 않습니다.",
  "transcoding.pairing.title": "연결 대기 중",
  "transcoding.pairing.help":
    "다른 컴퓨터에서 트랜스코딩 앱을 열고 이 Scryer의 URL을 입력하세요. 앱에 코드가 표시되고 여기서 5분 동안 대기합니다. 코드가 일치할 때만 승인하세요.",
  "transcoding.pairing.empty": "대기 중인 워커가 없습니다.",
  "transcoding.pairing.loadFailed": "대기 중인 워커를 불러오지 못했습니다.",
  "transcoding.pairing.code": "코드",
  "transcoding.pairing.address": "주소",
  "transcoding.pairing.timeLeft": "남은 시간",
  "transcoding.pairing.approveTitle": "이 워커를 승인할까요?",
  "transcoding.pairing.approveHelp":
    "앱에 같은 코드가 표시될 때만 승인하세요. 그러면 워커가 연결하여 Scryer를 위해 인코딩을 실행할 수 있습니다.",
  "transcoding.pairing.approved": "{{name}}이(가) 승인되어 연결할 수 있습니다.",
  "transcoding.workers.title": "워커",
  "transcoding.workers.help":
    "워커는 Scryer를 위해 ffmpeg 인코딩을 실행하는 컴퓨터입니다. 여기서 등록한 뒤 토큰을 전달하세요.",
  "transcoding.workers.empty": "등록된 워커가 없습니다.",
  "transcoding.workers.register": "워커 등록",
  "transcoding.workers.registerHelp":
    "워커 이름을 정하세요. 그러면 Scryer가 연결용 토큰을 한 번만 보여 줍니다.",
  "transcoding.workers.tokenTitle": "{{name}}의 토큰",
  "transcoding.workers.tokenHelp":
    "이 토큰을 워커에 전달해 연결하세요. 지금만 표시되고, 한 번만 쓸 수 있으며, 사용하지 않으면 만료됩니다.",
  "transcoding.workers.enrolmentHelp":
    "이 등록 문자열을 워커에 전달해 연결하세요. Scryer의 웹 주소, 키 지문, 토큰이 담겨 있습니다. 지금만 표시되고, 한 번만 쓸 수 있으며, 사용하지 않으면 만료됩니다.",
  "transcoding.workers.noAddress":
    "이 워커에 알려 줄 주소가 없어 토큰만 표시됩니다. 설정에서 공개 URL을 지정한 다음 이 워커를 제거하고 다시 등록하면 등록 문자열을 받을 수 있습니다.",
  "transcoding.link.failed":
    "워커가 연결할 수 없습니다. Scryer가 워커용 키를 불러오지 못했습니다. 이유는 Scryer 로그에 있습니다.",
  "transcoding.workers.disconnected": "연결 안 됨",
  "transcoding.workers.holdsJob": "작업을 보유 중",
  "transcoding.workers.tokenExpires": "토큰 만료: {{time}}",
  "transcoding.workers.lastSeen": "마지막 확인: {{time}}",
  "transcoding.workers.lastSeenLabel": "마지막 확인",
  "transcoding.workers.linkProtocol": "연결 프로토콜",
  "transcoding.workers.health": "상태",
  "transcoding.workers.healthOk": "보고된 문제 없음",
  "transcoding.workers.lastExit": "마지막 중지",
  "transcoding.workers.busy": "인코딩 중",
  "transcoding.workers.idle": "대기 중",
  "transcoding.workers.startingUp": "시작 중",
  "transcoding.workers.takesNoJobs": "작업을 받지 않음",
  "transcoding.workers.rename": "이름 바꾸기",
  "transcoding.workers.revoke": "해지",
  "transcoding.workers.revokeTitle": "{{name}}을(를) 해지할까요?",
  "transcoding.workers.revokeHelp":
    "워커는 더 이상 연결할 수 없습니다. 제거할 때까지 이 목록에 남습니다.",
  "transcoding.workers.removeTitle": "{{name}}을(를) 제거할까요?",
  "transcoding.workers.removeHelp":
    "워커가 이 목록에서 사라지며 더 이상 연결할 수 없습니다.",
  "transcoding.workers.runtime": "실행 방식",
  "transcoding.workers.runtime.CONTAINER": "컨테이너",
  "transcoding.workers.runtime.NATIVE": "네이티브",
  "transcoding.workers.runtime.UNKNOWN": "알 수 없음",
  "transcoding.workers.status.REVOKED": "해지됨",
  "transcoding.workers.status.AWAITING_ENROLMENT": "연결 대기 중",
  "transcoding.workers.approvedWaiting": "승인됨, 연결 대기 중",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "토큰 만료됨",
  "transcoding.workers.status.NEVER_CONNECTED": "연결됨, 아직 응답 없음",
  "transcoding.workers.status.SEEN": "응답함",
  "transcoding.workers.system": "시스템",
  "transcoding.workers.cpu": "CPU",
  "transcoding.workers.cpuWithThreads": "{{model}} ({{threads}}스레드)",
  "transcoding.workers.memory": "메모리",
  "transcoding.workers.scratch": "작업 공간",
  "transcoding.workers.scratchFreeOfTotal": "{{total}} 중 {{free}} 여유",
  "transcoding.workers.scratchKept": "디스크 읽기에서 {{kept}} 보관 중",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegNotFound": "찾을 수 없음",
  "transcoding.workers.ffmpegNoRelease": "버전 번호 없음",
  "transcoding.workers.ffmpegSource.BUNDLED": "워커에 포함됨",
  "transcoding.workers.ffmpegSource.OPERATOR": "워커 설정에서 지정됨",
  "transcoding.workers.ffmpegSource.PATH": "시스템 경로에서 찾음",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Jellyfin 빌드",
  "transcoding.workers.ffmpegSource.UNKNOWN": "출처 알 수 없음",
  "transcoding.workers.ffmpegBuild.CURRENT": "Scryer 빌드",
  "transcoding.workers.ffmpegBuild.OUTDATED":
    "Scryer 빌드, 디스크와 메뉴 작업에는 너무 오래됨",
  "transcoding.workers.ffmpegBuild.OUTSIDE":
    "외부 빌드, 디스크와 메뉴 작업 불가",
  "transcoding.workers.encoders": "인코더",
  "transcoding.workers.hardwareEncoders": "하드웨어 인코더",
  "transcoding.workers.standing.behind": "업데이트 가능: {{version}}",
  "transcoding.workers.standing.behindUnknown": "업데이트 가능",
  "transcoding.workers.standing.refused":
    "너무 오래되어 연결할 수 없습니다. 업데이트하세요",
  "transcoding.workers.standing.tooNew":
    "이 Scryer에는 너무 최신입니다. Scryer를 업데이트하세요",
  "transcoding.workers.standing.latestUnknown": "최신 버전 알 수 없음",
  "transcoding.refusal.tooManyParkedJobs":
    "작업을 받지 않음: 이 워커가 보류된 작업을 너무 많이 가지고 있습니다. 다시 작업을 받으려면 해제하세요.",
  "transcoding.refusal.parkedAfterFailedPasses":
    "작업을 받지 않음: 이 워커가 서로 다른 작업에서 패스를 연속으로 여러 번 실패했습니다. 다음 체크인 후 다시 작업을 받습니다.",
  "transcoding.refusal.subtitleUnsupported":
    "이 파일에는 트랜스코딩으로 옮길 수 없는 자막 트랙이 있습니다: TTML, 텔레텍스트 또는 Scryer가 알지 못하는 형식입니다.",
  "transcoding.notice.losesHdr10Plus":
    "인코딩 시 소스의 HDR10+ 동적 메타데이터가 빠지고 HDR10만 남습니다.",
  "transcoding.notice.losesEmbeddedCaptions":
    "인코딩 시 소스 영상에 들어 있는 폐쇄 자막({{standards}})이 빠집니다.",
  "transcoding.notice.coverNotCarried":
    "소스의 커버 이미지는 출력에 포함되지 않습니다.",
  "transcoding.notice.scanUndecided":
    "분석에서 소스 영상이 인터레이스인지 판단할 수 없었습니다. 인코딩 시 디인터레이스하지 않습니다.",
  "transcoding.notice.scanUndecidedCounted":
    "분석에서 읽은 픽처 {{pictures}}개 중 {{progressive}}개는 프로그레시브, {{interlaced}}개는 인터레이스여서 소스 영상이 인터레이스인지 판단할 수 없었습니다. 인코딩 시 디인터레이스하지 않습니다.",
  "transcoding.notice.chromaSubsampledTo420":
    "소스의 크로마는 {{chroma}}이며, 인코딩은 4:2:0입니다.",
  "transcoding.notice.objectAudioCopied":
    "객체 기반 오디오 트랙({{objectAudio}})은 Opus로 변환하지 않고 그대로 복사합니다.",
  "transcoding.notice.hdrColourIncomplete":
    "HDR 소스에 색 정보 일부({{missing}})가 빠져 있습니다. 인코딩 시 소스가 밝힌 내용만 기록합니다.",
  "transcoding.notice.hdrMasteringNotWritten":
    "이 소스에서는 인코더 {{encoder}}에 HDR 마스터링 정보나 밝기 수준 메타데이터가 전달되지 않습니다.",
  "transcoding.refusal.parkedJobNotFound":
    "워커에 더 이상 이 보류된 작업이 없습니다.",
  "transcoding.workers.parkedBadge": "보류된 작업: {{count}}",
  "transcoding.workers.parkedJobs": "보류된 작업",
  "transcoding.workers.parkedTitle": "{{name}}의 보류된 작업",
  "transcoding.workers.parkedHelp":
    "워커가 같은 방식으로 계속 실패해서 이 작업들을 보류했습니다. 작업을 해제하면 다시 처리할 수 있습니다.",
  "transcoding.workers.parkedEmpty": "이 워커에 보류된 작업이 없습니다.",
  "transcoding.workers.parkedJob": "작업",
  "transcoding.workers.parkedJobGone": "더 이상 존재하지 않는 작업",
  "transcoding.workers.parkedRun": "실행",
  "transcoding.workers.parkedReason": "이유",
  "transcoding.workers.parkedStrikes": "연속 실패 횟수",
  "transcoding.workers.parkedAt": "보류 시각",
  "transcoding.workers.parkedRelease": "해제",
  "transcoding.workers.parkedReleaseTitle": "이 작업을 해제할까요?",
  "transcoding.workers.parkedReleaseHelp":
    "이 작업은 더 이상 {{name}}의 보류 작업으로 세지 않으며, 워커가 다시 처리할 수 있습니다.",
  "transcoding.workers.parkedReason.panicLoop":
    "워커가 이 작업에서 반복해서 패닉했습니다.",
  "transcoding.workers.parkedReason.crashLoop":
    "워커가 이 작업에서 반복해서 비정상 종료했습니다.",
  "transcoding.workers.parkedReason.unknown":
    "이 Scryer가 알지 못하는 이유입니다.",
  "transcoding.workers.capabilities": "기능",
  "transcoding.capabilities.title": "{{name}}의 기능",
  "transcoding.capabilities.help":
    "이 워커의 ffmpeg와 하드웨어가 마지막 체크인에서 보고한 내용입니다.",
  "transcoding.capabilities.none": "이 워커는 아직 기능을 보고하지 않았습니다.",
  "transcoding.capabilities.unavailable":
    "워커가 다음 ffmpeg 목록을 읽지 못했습니다: {{listings}}",
  "transcoding.capabilities.build": "ffmpeg 빌드",
  "transcoding.capabilities.licence": "라이선스",
  "transcoding.capabilities.compiler": "컴파일러",
  "transcoding.capabilities.libraries": "라이브러리",
  "transcoding.capabilities.libraryBuiltLinked":
    "빌드 {{built}}, 실행 {{linked}}",
  "transcoding.capabilities.configuration": "configure 플래그 ({{count}})",
  "transcoding.capabilities.videoEncoders": "비디오 인코더",
  "transcoding.capabilities.videoEncodersEmpty":
    "이 ffmpeg에는 Scryer가 사용하는 비디오 인코더가 없습니다.",
  "transcoding.capabilities.hardware": "하드웨어",
  "transcoding.capabilities.software": "소프트웨어",
  "transcoding.capabilities.bitDepths": "비트 심도",
  "transcoding.capabilities.pixelFormats": "픽셀 형식",
  "transcoding.capabilities.profiles": "프로필",
  "transcoding.capabilities.hardwareDevices": "장치 유형",
  "transcoding.capabilities.gpus": "GPU",
  "transcoding.capabilities.gpusEmpty": "GPU를 찾지 못했습니다.",
  "transcoding.capabilities.driver": "드라이버",
  "transcoding.capabilities.families": "제품군",
  "transcoding.capabilities.encodersPassed": "통과한 인코더",
  "transcoding.capabilities.decodersPassed": "통과한 디코더",
  "transcoding.capabilities.probes": "하드웨어 테스트",
  "transcoding.capabilities.probesEmpty": "실행된 하드웨어 테스트가 없습니다.",
  "transcoding.capabilities.probePassed": "통과",
  "transcoding.capabilities.probeFailed": "실패",
  "transcoding.capabilities.probeKind.ENCODE": "인코딩",
  "transcoding.capabilities.probeKind.DECODE": "디코딩",
  "transcoding.capabilities.probeFailure.DEVICE_MISSING": "장치를 찾지 못함",
  "transcoding.capabilities.probeFailure.SPAWN_FAILED":
    "ffmpeg를 시작하지 못함",
  "transcoding.capabilities.probeFailure.EXITED_NON_ZERO":
    "ffmpeg가 오류로 종료됨",
  "transcoding.capabilities.probeFailure.TIMEOUT": "시간 초과",
  "transcoding.capabilities.probeFailure.NO_OUTPUT":
    "ffmpeg가 아무것도 만들지 않음",
  "transcoding.capabilities.probeFailure.UNKNOWN": "알 수 없는 이유",
  "transcoding.capabilities.hwaccels": "하드웨어 디코딩 방식",
  "transcoding.capabilities.listings": "ffmpeg 목록",
  "transcoding.capabilities.decoders": "디코더 ({{count}})",
  "transcoding.capabilities.encoders": "인코더 ({{count}})",
  "transcoding.capabilities.demuxers": "디먹서 ({{count}})",
  "transcoding.capabilities.muxers": "먹서 ({{count}})",
  "transcoding.capabilities.filters": "필터 ({{count}})",
  "transcoding.capabilities.bitstreamFilters": "비트스트림 필터 ({{count}})",
  "transcoding.capabilities.inputProtocols": "입력 프로토콜 ({{count}})",
  "transcoding.capabilities.outputProtocols": "출력 프로토콜 ({{count}})",
  "transcoding.capabilities.licence.LGPL21_OR_LATER": "LGPL 2.1 이상",
  "transcoding.capabilities.licence.LGPL3_OR_LATER": "LGPL 3 이상",
  "transcoding.capabilities.licence.GPL2_OR_LATER": "GPL 2 이상",
  "transcoding.capabilities.licence.GPL3_OR_LATER": "GPL 3 이상",
  "transcoding.capabilities.licence.NONFREE": "비자유: 재배포할 수 없음",
  "transcoding.capabilities.listing.DECODERS": "디코더",
  "transcoding.capabilities.listing.ENCODERS": "인코더",
  "transcoding.capabilities.listing.ENCODER_HELP": "인코더 세부 정보",
  "transcoding.capabilities.listing.HWACCELS": "하드웨어 디코딩 방식",
  "transcoding.capabilities.listing.DEMUXERS": "디먹서",
  "transcoding.capabilities.listing.MUXERS": "먹서",
  "transcoding.capabilities.listing.FILTERS": "필터",
  "transcoding.capabilities.listing.BITSTREAM_FILTERS": "비트스트림 필터",
  "transcoding.capabilities.listing.PROTOCOLS": "프로토콜",
  "transcoding.capabilities.listing.BUILD_CONF": "빌드 구성",
  "transcoding.capabilities.listing.UNKNOWN": "알 수 없는 목록",
  "transcoding.capabilities.vendor.virtio": "가상 GPU",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS":
    "이 프록시를 통해 SSH 트랜스코드 호스트에 연결합니다.",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS":
    "이 프록시를 통해 활성화된 SSH 트랜스코드 호스트에 연결합니다.",
  "error.proxyUsedByTranscodeSshHostsNamed":
    "SSH 트랜스코드 호스트 {{name}}은(는) 이 프록시를 통해 연결됩니다. 먼저 다른 프록시를 선택하거나 호스트를 제거하세요.",
  "error.proxyUsedByEnabledTranscodeSshHostsNamed":
    "활성화된 SSH 트랜스코드 호스트 {{name}}은(는) 이 프록시를 통해 연결됩니다. 먼저 호스트를 끄거나 다른 프록시를 선택하세요.",
  "transcoding.refusal.mappingTooMany":
    "워커나 SSH 호스트에는 저장소 매핑을 최대 {{max}}개까지 둘 수 있습니다.",
  "transcoding.refusal.mappingPathRequired":
    "매핑 {{row}}, {{side}}: 경로를 입력하세요.",
  "transcoding.refusal.mappingPathTooLong":
    "매핑 {{row}}, {{side}}: 경로가 {{max}}자를 넘습니다.",
  "transcoding.refusal.mappingPathNotAbsolute":
    "매핑 {{row}}, {{side}}: 드라이브나 공유의 루트부터 시작하는 전체 경로를 입력하세요.",
  "transcoding.refusal.mappingPathInvalid":
    "매핑 {{row}}, {{side}}: 이 경로는 매핑할 수 없습니다.",
  "transcoding.refusal.mappingDuplicate":
    "매핑 {{row}}이(가) 다른 매핑이 이미 매핑한 Scryer 경로를 매핑합니다.",
  "transcoding.refusal.sshHostNameTaken":
    "이 이름의 SSH 호스트가 이미 있습니다.",
  "transcoding.refusal.sshHostNotFound":
    "이 SSH 호스트는 더 이상 존재하지 않습니다.",
  "transcoding.refusal.sshHostLimitReached":
    "SSH 호스트는 최대 {{max}}개까지 추가할 수 있습니다.",
  "transcoding.refusal.sshHostProxyRequired":
    "이 호스트에 연결할 SSH 터널 프록시를 선택하세요.",
  "transcoding.refusal.sshHostProxyNotFound":
    "해당 프록시는 더 이상 존재하지 않습니다.",
  "transcoding.refusal.sshHostProxyNotSshTunnel":
    "SSH 호스트는 SSH 터널 프록시를 통해 연결합니다. 프록시를 선택하세요.",
  "transcoding.refusal.sshHostProxyDisabled":
    "이 호스트를 켜기 전에 프록시를 켜세요.",
  "transcoding.refusal.sshHostFfmpegPathInvalid":
    "최대 {{max}}자의 전체 경로를 입력하거나, 워커에 포함된 ffmpeg를 쓰려면 비워 두세요.",
  "transcoding.refusal.sshHostScratchDirRequired":
    "인코딩 출력을 저장할 호스트의 폴더를 입력하세요.",
  "transcoding.refusal.sshHostScratchDirInvalid":
    "작업 폴더는 호스트의 전체 경로여야 하며 최대 {{max}}자입니다.",
  "transcoding.refusal.startedWorkerLinkDown":
    "Scryer의 워커 연결이 실행 중이 아니어서 시작한 워커가 연결할 수 없습니다.",
  "transcoding.refusal.startedWorkerRevoked":
    "이 워커는 취소되어 시작하지 않습니다.",
  "transcoding.refusal.startedWorkerKeyMismatch":
    "워커가 Scryer에 저장된 키와 다른 키를 제시했습니다.",
  "transcoding.refusal.startedWorkerProtocolMismatch":
    "워커가 이 Scryer가 지원하지 않는 연결 버전을 사용합니다. 맞는 scryer-transcode-worker를 설치하세요.",
  "transcoding.refusal.startedWorkerHandshakeFailed":
    "워커와의 연결 핸드셰이크에 실패했습니다.",
  "transcoding.refusal.startedWorkerLinkTimeout":
    "워커가 연결에서 제시간에 응답하지 않았습니다.",
  "transcoding.refusal.startedWorkerNotFound":
    "Scryer가 이 워커를 실행하고 있지 않습니다.",
  "transcoding.refusal.sshWorkerStreamsMissing":
    "호스트가 입력과 출력을 연결하지 않은 채 워커를 시작했습니다.",
  "transcoding.refusal.sshWorkerNotFound":
    "호스트가 해당 경로에서 워커를 찾지 못했습니다.",
  "transcoding.refusal.sshWorkerNotExecutable":
    "해당 경로의 워커를 호스트에서 실행할 수 없습니다. 찾을 수 없거나 실행 파일이 아니거나, 다른 아키텍처용으로 빌드되었습니다.",
  "transcoding.refusal.sshWorkerUsage":
    "워커가 Scryer의 명령줄을 받아들이지 않았습니다. SSH로 실행하기에는 너무 오래된 버전일 수 있습니다.",
  "transcoding.refusal.sshWorkerStateUnusable":
    "워커가 작업 폴더 안의 상태 폴더를 사용할 수 없었습니다.",
  "transcoding.refusal.sshWorkerScratchUnusable":
    "워커가 작업 폴더를 사용할 수 없었습니다.",
  "transcoding.refusal.sshWorkerScratchLocked":
    "다른 워커가 작업 폴더를 사용하고 있습니다.",
  "transcoding.refusal.sshWorkerNotEnrolled":
    "워커가 Scryer에 등록되어 있지 않습니다.",
  "transcoding.refusal.sshWorkerRefused": "Scryer가 워커를 거부했습니다.",
  "transcoding.refusal.sshWorkerCoreNotTrusted":
    "응답한 Scryer가 워커가 등록된 Scryer가 아닙니다.",
  "transcoding.refusal.sshWorkerStreamNotClean":
    "워커가 시작되기 전에 호스트의 무언가가 텍스트를 출력했습니다. 보통 셸 시작 파일입니다. 터미널이 없을 때는 아무것도 출력하지 않도록 하세요.",
  "transcoding.refusal.sshWorkerFailed": "워커가 실패로 종료되었습니다.",
  "transcoding.refusal.sshHostWorkerPathRequired":
    "호스트에 있는 scryer-transcode-worker의 전체 경로를 입력하세요.",
  "transcoding.refusal.sshHostWorkerPathInvalid":
    "워커 경로는 호스트의 전체 경로여야 하며 최대 {{max}}자입니다.",
  "transcoding.refusal.sshHostProxyUnusable":
    "이 호스트의 프록시에 Scryer가 연결하는 데 필요한 설정이 없습니다. 프록시를 확인하세요.",
  "transcoding.refusal.sshHostKeyMismatch":
    "호스트의 SSH 키가 프록시에 고정된 키와 일치하지 않습니다.",
  "transcoding.refusal.sshHostConnectFailed":
    "Scryer가 호스트에 연결하지 못했습니다.",
  "transcoding.refusal.sshHostAuthFailed":
    "호스트가 프록시의 사용자와 키를 받아들이지 않았습니다.",
  "transcoding.refusal.sshHostExecRefused":
    "호스트가 명령 실행을 거부했습니다.",
  "transcoding.refusal.sshHostChannelClosed":
    "명령이 끝나기 전에 호스트가 닫았습니다.",
  "transcoding.refusal.sshHostConnectionLost":
    "호스트와의 연결이 끊어졌습니다.",
  "transcoding.refusal.sshHostScratchDirUnsafe":
    "작업 폴더에는 %나 제어 문자를 넣을 수 없습니다.",
  "transcoding.mappings.open": "저장소 매핑",
  "transcoding.mappings.title": "{{name}}의 저장소 매핑",
  "transcoding.mappings.help":
    "이 컴퓨터에 Scryer의 미디어 저장소가 마운트되어 있다면, Scryer에서 보는 각 폴더를 이 컴퓨터에서 보는 같은 폴더에 매핑하세요. 그러면 인코딩이 연결을 통해 받는 대신 그 위치에서 파일을 읽습니다.",
  "transcoding.mappings.checkHelp":
    "매핑된 파일을 사용하기 전에 컴퓨터가 Scryer에 있는 것과 같은 파일인지 확인합니다. 다르거나 읽을 수 없으면 파일을 연결을 통해 보냅니다.",
  "transcoding.mappings.empty":
    "저장소 매핑이 없습니다. 파일은 연결을 통해 보냅니다.",
  "transcoding.mappings.add": "매핑 추가",
  "transcoding.mappings.removeRow": "매핑 {{row}} 제거",
  "transcoding.mappings.scryerPath": "Scryer의 경로",
  "transcoding.mappings.hostPath": "이 컴퓨터의 경로",
  "transcoding.mappings.path": "경로",
  "transcoding.workerSchedule.title": "{{name}}의 일정",
  "transcoding.workerSchedule.help":
    "이 워커가 인코딩을 실행할 수 있는 시간입니다. 트랜스코딩을 일시 중지하면 여전히 모든 워커가 멈추며, 디스크 읽기는 언제든 실행됩니다.",
  "transcoding.workerSchedule.followInstance": "인스턴스 일정 따르기",
  "transcoding.workerSchedule.ownWindows": "자체 시간대",
  "transcoding.workerSchedule.always": "항상 허용",
  "transcoding.workerSchedule.noWindows":
    "아직 시간대가 없습니다. 하나 이상 추가하세요.",
  "transcoding.workerSchedule.outside": "지금은 일정 밖입니다",
  "transcoding.workerSchedule.outsideUntil": "{{time}}까지 일정 밖입니다",
  "transcoding.threads.open": "CPU 스레드",
  "transcoding.threads.openCount": "CPU 스레드: {{count}}",
  "transcoding.threads.title": "{{name}}의 CPU 스레드",
  "transcoding.threads.help":
    "이 컴퓨터가 인코딩의 디코딩, 필터, 소프트웨어 인코딩에 쓰는 CPU 스레드 수입니다. SVT-AV1은 병렬성을 스레드가 아닌 단계로 설정하므로, SVT-AV1에서는 이 수가 대략적입니다.",
  "transcoding.threads.olderWorker":
    "이 설정을 읽지 못하는 오래된 워커는 이 설정 없이 인코딩합니다.",
  "transcoding.threads.automatic":
    "자동: 인코딩의 각 부분이 이 컴퓨터에 맞게 정합니다",
  "transcoding.threads.count": "스레드 수 지정",
  "transcoding.threads.countLabel": "스레드",
  "transcoding.refusal.threadsOutOfBounds":
    "스레드 수를 1에서 {{max}} 사이로 입력하세요.",
  "transcoding.refusal.threadsCountMismatch":
    "자동을 선택하거나 스레드 수를 정수로 입력하세요.",
  "transcoding.sshHosts.title": "SSH 호스트",
  "transcoding.sshHosts.help":
    "Scryer가 SSH 터널 프록시를 통해 연결해 ffmpeg를 실행하는 컴퓨터입니다. 각 호스트는 워커처럼 한 번에 인코딩 하나를 실행합니다.",
  "transcoding.sshHosts.add": "SSH 호스트 추가",
  "transcoding.sshHosts.edit": "SSH 호스트 편집",
  "transcoding.sshHosts.confirmDiscardTitle":
    "이 SSH 호스트의 변경 사항을 취소할까요?",
  "transcoding.sshHosts.confirmDiscardDescription":
    "이 SSH 호스트의 저장하지 않은 변경 사항이 사라집니다.",
  "transcoding.sshHosts.empty": "추가된 SSH 호스트가 없습니다.",
  "transcoding.sshHosts.noProxies":
    "SSH 호스트는 SSH 터널 프록시를 통해 연결하는데, 아직 설정된 프록시가 없습니다.",
  "transcoding.sshHosts.openProxies": "프록시 설정",
  "transcoding.sshHosts.enabledFor": "{{name}} 사용",
  "transcoding.sshHosts.proxyRemoved": "프록시 삭제됨",
  "transcoding.sshHosts.proxyMissingHelp":
    "이 호스트가 사용하던 프록시가 더 이상 존재하지 않습니다. 호스트를 편집해 다른 프록시를 선택하세요.",
  "transcoding.sshHosts.proxyOffHelp":
    "이 호스트의 프록시가 꺼져 있어 호스트를 사용하지 않습니다.",
  "transcoding.sshHosts.dialogHelp":
    "Scryer는 프록시의 사용자, 키, 고정된 호스트 키로 연결합니다.",
  "transcoding.sshHosts.proxy": "SSH 터널 프록시",
  "transcoding.sshHosts.proxyPlaceholder": "프록시 선택",
  "transcoding.sshHosts.proxyOffOption": "{{name}} (꺼짐)",
  "transcoding.sshHosts.proxyHelp": "SSH 터널 프록시만 표시됩니다.",
  "transcoding.sshHosts.ffmpegPath": "ffmpeg 경로",
  "transcoding.sshHosts.ffmpegPathHelp":
    "워커에 포함된 ffmpeg를 쓰려면 비워 두세요. 다른 ffmpeg는 전체 경로가 필요하고, 지원되지 않으며, 디스크나 메뉴 작업을 하지 못합니다.",
  "transcoding.sshHosts.workerPath": "워커 경로",
  "transcoding.sshHosts.workerPathHelp":
    "호스트에 있는 scryer-transcode-worker 실행 파일의 전체 경로입니다. 예: /opt/scryer-transcode/scryer-transcode-worker. 릴리스 압축 파일의 나머지도 ffmpeg 폴더를 포함해 그 옆에 두세요.",
  "transcoding.sshHosts.scratchDir": "작업 폴더",
  "transcoding.sshHosts.scratchDirHelp":
    "인코딩이 출력을 쓰는 호스트의 폴더입니다.",
  "transcoding.sshHosts.workerNotStarted": "아직 시작되지 않음",
  "transcoding.sshHosts.workerStartingAgainAt": "{{time}}에 다시 시작합니다.",
  "transcoding.sshHosts.resetWorkerKey": "워커 키 재설정",
  "transcoding.sshHosts.resetWorkerKeyTitle":
    "{{name}}의 워커 키를 재설정할까요?",
  "transcoding.sshHosts.resetWorkerKeyHelp":
    "Scryer는 이 호스트의 워커가 제시한 키를 잊고, 다음 시작 때 제시하는 키를 저장합니다. 워커의 상태 폴더가 사라졌거나 호스트를 다시 구축한 경우에 사용하세요. 연결이 끊기고 실행 중인 작업은 대기열로 돌아갑니다.",
  "transcoding.sshHosts.resetWorkerKeyDone": "워커 키를 재설정했습니다.",
  "transcoding.sshHosts.removeTitle": "{{name}}을(를) 제거할까요?",
  "transcoding.sshHosts.removeHelp":
    "호스트와 저장소 매핑이 이 목록에서 사라집니다. 호스트에서는 아무것도 바뀌지 않습니다.",
  "titleArtwork.rowLabel": "아트워크",
  "titleArtwork.poster": "포스터",
  "titleArtwork.background": "배경",
  "titleArtwork.automatic": "자동",
  "titleArtwork.chosenByYou": "직접 선택함",
  "titleArtwork.change": "변경",
  "titleArtwork.changeArtwork": "아트워크 변경",
  "titleArtwork.dialogTitle": "아트워크 선택",
  "titleArtwork.useAutomatic": "자동 사용",
  "titleArtwork.usePoster": "이 포스터 사용",
  "titleArtwork.useBackground": "이 배경 사용",
  "titleArtwork.noText": "텍스트 없음",
  "titleArtwork.unavailable": "사용할 수 없음",
  "titleArtwork.noLongerListed": "더 이상 목록에 없음",
  "titleArtwork.resolution": "{{width}}×{{height}}",
  "titleArtwork.empty": "사용할 수 있는 아트워크가 없습니다",
  "titleArtwork.loadFailed": "아트워크를 불러올 수 없습니다.",
  "titleArtwork.saveFailed": "아트워크를 변경할 수 없습니다.",
  "titleArtwork.languageFilter": "언어로 필터",
  "titleArtwork.optionLabel": "{{source}} 아트워크, {{language}}",
  "titleArtwork.optionLabelWithSize":
    "{{source}} 아트워크, {{language}}, {{width}}×{{height}}",
  "titleArtwork.refusal.notFound":
    "이 아트워크는 더 이상 이 타이틀에 저장되어 있지 않습니다. 목록을 다시 불러왔으니 다시 선택하세요.",
  "titleArtwork.refusal.unavailable":
    "이미지 호스트가 더 이상 이 아트워크를 제공하지 않습니다. 다른 것을 선택하세요.",
  "titleArtwork.refusal.fetchFailed":
    "지금은 이 아트워크를 가져올 수 없습니다. 변경된 내용은 없습니다. 잠시 후 다시 시도하세요.",
  "wanted.tabSubtitles": "자막",
  "subtitleMissing.noItems": "원하는 자막이 없는 모니터링 파일이 없습니다.",
  "subtitleMissing.loadFailed": "자막이 없는 파일을 불러오지 못했습니다.",
  "subtitleMissing.totalCount": "자막이 없는 파일: {{count}}",
  "subtitleMissing.searchSelected": "선택 항목 검색 ({{count}})",
  "subtitleMissing.searchAll": "모두 검색",
  "subtitleMissing.searchAllHint":
    "이 목록의 처음 1000개 파일을 백그라운드에서 검색합니다.",
  "subtitleMissing.selectPage": "이 페이지의 모든 파일 선택",
  "subtitleMissing.selectFile": "{{name}} 선택",
  "subtitleMissing.columnFile": "파일",
  "subtitleMissing.columnMissing": "누락된 언어",
  "subtitleMissing.stateSearchDue": "검색 예정",
  "subtitleMissing.stateNothingFound":
    "아직 찾지 못했습니다. 다음 검색: {{time}}",
  "subtitleMissing.selectionInvalid":
    "이 목록에서 1개에서 1000개 사이의 파일을 선택하세요.",
  "subtitleMissing.alreadyRunning": "자막 검색 배치가 이미 실행 중입니다.",
  "subtitle.titleProfileHeading": "자막 프로필",
  "subtitle.titleProfileHelp": "이 타이틀에 대해 검색하는 자막 언어입니다.",
  "subtitle.titleProfileFromLibrary": "라이브러리 프로필",
  "subtitle.titleProfileFromLibraryNamed": "라이브러리 프로필 ({{name}})",
  "subtitle.titleProfileSaveFailed": "자막 프로필을 변경하지 못했습니다.",
  "error.reason.SUBTITLES_MISSING_CURSOR_INVALID":
    "이 목록은 오래되었습니다. 다시 불러오세요.",
  "settings.sub.upgradeEnabled": "완전히 일치하지 않는 자막 업그레이드",
  "settings.sub.upgradeEnabledHelp":
    "Scryer가 완전 일치 없이 선택한 자막에 대해 12시간마다 더 나은 자막을 다시 검색하고, 확실히 더 나은 자막으로만 교체합니다. 이전 파일은 휴지통으로 이동하며, 휴지통이 꺼져 있으면 아무것도 교체하지 않습니다. 직접 선택하거나 가져오거나 편집한 자막은 절대 건드리지 않습니다.",
  "settings.sub.upgradeWindowDays": "업그레이드 검색 기간 (일)",
  "settings.recycleBinReasonSubtitleUpgrade": "자막 업그레이드",
  "error.reason.SETTINGS_SUBTITLE_UPGRADE_WINDOW_OUT_OF_RANGE":
    "자막 업그레이드 기간은 1일에서 30일 사이여야 합니다.",
  "subtitle.tools.upload": "자막 업로드",
  "subtitle.tools.uploadHint":
    "자막은 Scryer의 자막 이름으로 동영상 옆에 저장됩니다. 기존 자막은 절대 바뀌지 않습니다.",
  "subtitle.tools.file": "자막 파일",
  "subtitle.tools.language": "언어 코드",
  "subtitle.tools.uploaded": "자막을 업로드했습니다.",
  "subtitle.tools.open": "자막 도구",
  "subtitle.tools.view": "보기",
  "subtitle.tools.shift": "이동",
  "subtitle.tools.resync": "다시 동기화",
  "subtitle.tools.offsetMs": "오프셋(밀리초)",
  "subtitle.tools.previewOnly":
    "미리 보기만 합니다. 디스크의 파일은 바뀌지 않습니다.",
  "subtitle.tools.runPreview": "미리 보기",
  "subtitle.tools.truncated": "자막의 앞부분만 표시됩니다.",
  "subtitle.tools.shiftedCues": "이동한 대사: {{count}}",
  "subtitle.tools.audioTrack": "오디오 트랙",
  "subtitle.tools.defaultAudio": "기본 오디오 트랙",
  "subtitle.tools.reference": "참조 자막",
  "subtitle.tools.noReference": "없음",
  "subtitle.tools.embeddedTrack": "내장 트랙 {{number}}",
  "subtitle.tools.aligned": "{{offset}}ms 오프셋으로 맞췄습니다.",
  "subtitle.tools.skip.alreadyInSync": "자막이 이미 동기화되어 있습니다.",
  "subtitle.tools.skip.offsetTooLarge": "찾은 오프셋이 허용 최대값보다 큽니다.",
  "subtitle.tools.skip.audioUnreadable": "오디오 트랙을 읽을 수 없습니다.",
  "subtitle.tools.skip.formatUnsupported":
    "동기화 엔진이 이 자막 형식을 읽을 수 없습니다.",
  "subtitle.tools.skip.pluginMissing":
    "자막 동기화 플러그인이 설치되지 않았거나 너무 오래되었습니다.",
  "subtitle.tools.skip.noMatch": "신뢰할 수 있는 정렬을 찾지 못했습니다.",
  "error.reason.SUBTITLES_SUBTITLE_NOT_FOUND": "자막을 찾을 수 없습니다.",
  "error.reason.SUBTITLES_UPLOAD_EMPTY": "업로드한 파일이 비어 있습니다.",
  "error.reason.SUBTITLES_UPLOAD_UNREADABLE":
    "업로드한 파일을 읽을 수 없습니다.",
  "error.reason.SUBTITLES_UPLOAD_TOO_LARGE": "자막이 8MiB보다 큽니다.",
  "error.reason.SUBTITLES_UPLOAD_FORMAT_UNSUPPORTED":
    "SRT, ASS, SSA 또는 WebVTT 자막을 업로드하세요.",
  "error.reason.SUBTITLES_UPLOAD_DESTINATION_TAKEN":
    "이 파일에는 이 언어와 플래그의 자막이 이미 있습니다.",
  "error.reason.SUBTITLES_TIMING_FORMAT_UNSUPPORTED":
    "SRT, WebVTT, ASS, SSA 자막만 이동할 수 있습니다.",
  "error.reason.SUBTITLES_SHIFT_OUT_OF_RANGE":
    "이동은 어느 방향이든 최대 10시간입니다.",
  "error.reason.SUBTITLES_RESYNC_REFERENCE_INVALID":
    "이 참조는 이 자막에 사용할 수 없습니다.",
  "error.reason.SUBTITLES_RESYNC_AUDIO_TRACK_INVALID":
    "언어가 있는 오디오 트랙을 선택하세요.",
  "settings.sub.cleanDownloaded": "다운로드하거나 업로드한 자막 정리",
  "settings.sub.cleanDownloadedHelp":
    "다운로드하거나 업로드한 SRT 자막을 저장하기 전에 해당 언어용으로 설치된 정리 플러그인의 규칙으로 처리합니다. 이미 디스크에 있는 자막은 변경되지 않습니다.",
  "subtitle.generated": "생성됨",
  "subtitle.generate.title": "이미지 자막으로 자막 만들기",
  "subtitle.generate.hint":
    "PGS 또는 VobSub 자막을 읽고 인식된 텍스트를 동영상 옆에 저장합니다. 기존 파일은 절대 대체되지 않습니다.",
  "subtitle.generate.none": "이 파일에는 이미지 자막이 없습니다.",
  "subtitle.generate.source": "이미지 자막",
  "subtitle.generate.start": "시작",
  "subtitle.generate.started": "자막 생성을 시작했습니다.",
  "subtitle.generate.noPlugin": "플러그인 없음",
  "subtitle.generate.kindEmbedded": "트랙",
  "subtitle.generate.kindSup": "SUP 파일",
  "subtitle.generate.kindIdxSub": "IDX/SUB 파일",
  "error.reason.SUBTITLES_GENERATE_SOURCE_INVALID":
    "해당 이미지 자막은 이 파일에서 사용할 수 없습니다.",
  "error.reason.SUBTITLES_GENERATE_TRACK_UNSUPPORTED":
    "이 이미지 자막 트랙은 읽을 수 없는 방식으로 저장되어 있습니다.",
  "error.reason.SUBTITLES_GENERATE_INPUT_UNREADABLE":
    "이미지 자막을 읽을 수 없습니다.",
  "error.reason.SUBTITLES_GENERATE_INPUT_EMPTY":
    "이미지 자막에 인식할 텍스트가 없습니다.",
  "error.reason.SUBTITLES_GENERATE_INPUT_TOO_LARGE":
    "이미지 자막이 너무 커서 처리할 수 없습니다.",
  "error.reason.SUBTITLES_GENERATE_READ_LIMIT":
    "이 트랙을 읽으려면 허용된 것보다 더 많은 동영상을 읽어야 합니다.",
  "error.reason.SUBTITLES_GENERATE_GENERATOR_UNAVAILABLE":
    "이 이미지 자막에서 이 언어의 자막을 만들 수 있는 플러그인이 설치되어 있지 않습니다.",
  "error.reason.SUBTITLES_GENERATE_ALREADY_RUNNING":
    "이 파일의 자막을 이미 만들고 있습니다.",
  "error.reason.SUBTITLES_GENERATE_DESTINATION_TAKEN":
    "이 파일에는 이 언어와 플래그의 자막이 이미 있습니다.",
  "error.reason.SUBTITLES_GENERATE_NOT_RECORDED":
    "생성된 자막을 기록할 수 없습니다.",
  "error.reason.SUBTITLES_GENERATE_LANGUAGE_REQUIRED":
    "자막 언어를 선택하세요.",
  "error.reason.SUBTITLES_GENERATE_RESOURCE_UNAVAILABLE":
    "플러그인의 인식 데이터를 다운로드할 수 없습니다.",
  "error.reason.PLUGIN_DESCRIPTOR_RESOURCES_INVALID":
    "플러그인 설명자에 잘못된 리소스가 선언되어 있습니다.",
  "error.reason.SUBTITLES_SYNC_PLUGIN_UNAVAILABLE":
    "자막을 다시 동기화하려면 자막 동기화 플러그인을 설치하세요.",
  "error.reason.SUBTITLES_RESYNC_EMBEDDED_READ_LIMIT":
    "내장 트랙이 다시 동기화할 때 읽는 동영상 범위를 넘어갑니다. 대신 오디오 트랙이나 외부 자막을 선택하세요.",
  "error.reason.SUBTITLES_UPLOAD_NOT_RECORDED":
    "자막을 저장할 수 없습니다. 다시 시도하세요.",
  "subtitle.tools.apply": "적용",
  "subtitle.tools.applyConfirm":
    "현재 자막 파일은 휴지통으로 이동하고 이 버전이 같은 이름으로 그 자리를 대신합니다.",
  "subtitle.tools.applied":
    "자막이 변경되었습니다. 이전 파일은 휴지통에 있습니다.",
  "settings.recycleBinReasonSubtitleAdjusted": "자막 이동 또는 재동기화",
  "error.reason.SUBTITLES_APPLY_BUSY":
    "다른 자막 작업이 이 파일을 처리 중입니다. 잠시 후 다시 시도하세요.",
  "error.reason.SUBTITLES_APPLY_RECYCLE_BIN_UNAVAILABLE":
    "휴지통이 꺼져 있거나 파일을 받을 수 없어 이전 자막을 보관할 수 없습니다. 아무것도 변경되지 않았습니다.",
  "error.reason.SUBTITLES_APPLY_FILE_CHANGED":
    "변경을 적용하는 동안 자막 파일이 바뀌었습니다. 아무것도 교체되지 않았습니다. 다시 미리 보세요.",
  "error.reason.SUBTITLES_APPLY_UNCHANGED": "자막이 전혀 바뀌지 않습니다.",
  "error.reason.SUBTITLES_APPLY_RESYNC_NOT_ALIGNED":
    "동기화 엔진이 새 타이밍을 찾지 못해 적용할 것이 없습니다.",
  "error.reason.SUBTITLES_APPLY_PREVIEW_CHANGED":
    "결과가 더 이상 미리 보기와 같지 않습니다. 적용하기 전에 다시 미리 보기하세요.",
  "settings.groups.title": "그룹",
  "settings.groups.description":
    "그룹은 구성원 자신의 계정 권한에 더해 권한을 부여합니다. 그룹은 접근 권한을 추가하기만 합니다.",
  "settings.groups.create": "그룹 만들기",
  "settings.groups.edit": "그룹 편집",
  "settings.groups.delete": "그룹 삭제",
  "settings.groups.empty": "아직 그룹이 없습니다.",
  "settings.groups.descriptionLabel": "설명",
  "settings.groups.allLibraries": "새 라이브러리를 포함한 모든 라이브러리",
  "settings.groups.members": "구성원",
  "settings.groups.membersTitle": "{{name}} 구성원",
  "settings.groups.noMembers": "구성원이 없습니다.",
  "settings.groups.membersMore":
    "구성원 {{total}}명 중 {{shown}}명을 표시합니다.",
  "settings.groups.groupsMore": "그룹 {{total}}개 중 {{shown}}개를 표시합니다.",
  "settings.groups.addMembers": "구성원 추가",
  "settings.groups.removeMember": "그룹에서 제거",
  "settings.groups.ssoBadge": "통합 인증(SSO)",
  "settings.groups.ssoManaged":
    "통합 인증(SSO)으로 설정되었습니다. 로그인 제공자에서 변경하세요.",
  "settings.groups.userGroups": "그룹",
  "settings.groups.summaryApp": "앱: {{permissions}}",
  "settings.groups.summaryAllLibraries": "모든 라이브러리: {{permissions}}",
  "settings.groups.summaryLibraries":
    "선택한 라이브러리({{count}})에 권한을 추가합니다",
  "settings.groups.summaryNone": "권한 없음",
  "settings.groups.deleteConfirm":
    "{{name}} 그룹을 삭제할까요? 구성원({{count}}명)은 이 그룹이 부여한 권한을 잃습니다. 각자 계정의 권한은 유지됩니다.",
  "settings.groups.created": "{{name}} 그룹을 만들었습니다.",
  "settings.groups.updated": "{{name}} 그룹을 저장했습니다.",
  "settings.groups.deleted": "{{name}} 그룹을 삭제했습니다.",
  "settings.groups.membersUpdated": "{{name}} 구성원을 업데이트했습니다.",
  "settings.groups.userGroupsUpdated": "{{name}}의 그룹을 업데이트했습니다.",
  "settings.groups.sourcesTitle": "접근 권한의 출처",
  "settings.groups.sourceOwn": "본인 계정",
  "settings.groups.sourcesEmpty": "권한이 없습니다.",
  "error.reason.GROUP_NAME_TAKEN": "같은 이름의 그룹이 이미 있습니다.",
  "error.reason.GROUP_NAME_INVALID": "그룹 이름은 100자 이하로 지정하세요.",
  "error.reason.GROUP_DESCRIPTION_INVALID": "설명은 500자 이하여야 합니다.",
  "error.reason.GROUP_LAST_ADMINISTRATOR":
    "이 변경으로 로그인할 수 있고 모든 앱 권한을 가진 관리자가 남지 않게 됩니다. 아무것도 변경되지 않았습니다.",
  "error.reason.GROUP_OWN_ACCESS_REQUIRED":
    "이 변경으로 사용자 또는 권한을 관리하는 본인의 권한이 사라집니다. 아무것도 변경되지 않았습니다.",
  "error.reason.GROUP_MEMBERSHIP_OWNED_BY_SSO":
    "이 구성원 자격은 통합 인증(SSO)이 관리합니다. 로그인 제공자에서 변경하세요.",
  "error.reason.GROUP_TOO_MANY_ITEMS":
    "한 번의 변경에 사용자나 그룹이 너무 많습니다. 더 작은 단계로 나누어 변경하세요.",
  "error.reason.GROUP_NOT_FOUND": "이 그룹은 더 이상 존재하지 않습니다.",
  "error.reason.GROUP_MEMBER_NOT_FOUND":
    "해당 사용자 중 한 명이 더 이상 존재하지 않습니다.",
  "error.reason.GROUP_LIBRARY_NOT_FOUND":
    "해당 라이브러리 중 하나가 더 이상 존재하지 않습니다.",
  "sso.title": "통합 인증(SSO)",
  "sso.description": "OpenID Connect 공급자로 로그인할 수 있게 합니다.",
  "sso.enabled": "로그인 페이지에 통합 인증 표시",
  "sso.displayName": "공급자 이름",
  "sso.issuer": "발급자 URL",
  "sso.clientId": "클라이언트 ID",
  "sso.clientSecret": "클라이언트 시크릿",
  "sso.clientSecretKept": "저장됨. 유지하려면 비워 두세요.",
  "sso.requiredGroup": "필수 공급자 그룹",
  "sso.requiredGroupHint": "비워 두면 공급자의 누구나 로그인할 수 있습니다.",
  "sso.callbackUrl": "공급자용 리디렉션 URL",
  "sso.callbackUrlMissing":
    "먼저 설정 → 보안 및 접근에서 공개 URL을 설정하세요.",
  "sso.addNewUsers": "첫 로그인 시 계정 만들기",
  "sso.startingGroups": "새 계정의 그룹",
  "sso.requireSecondFactor": "Scryer 2단계 인증도 요구",
  "sso.caCertificate": "공급자 CA 인증서(PEM, 선택 사항)",
  "sso.backChannelNote":
    "공급자의 백채널 로그아웃 URL을 /auth/oidc/backchannel-logout으로 설정하면 그곳에서 로그아웃할 때 Scryer 세션도 종료됩니다. API 키에는 영향이 없습니다.",
  "sso.test": "테스트",
  "sso.testPassed": "공급자의 검색 문서와 키를 불러왔습니다.",
  "sso.testFailed": "공급자를 확인할 수 없습니다.",
  "sso.saved": "통합 인증을 저장했습니다.",
  "sso.delete": "공급자 제거",
  "sso.deleteConfirm":
    "통합 인증 공급자를 제거할까요? 이것으로만 로그인하는 사람은 다른 로그인 방법이 필요합니다.",
  "error.reason.OIDC_STEP_UP_NOT_ALLOWED":
    "대신 인증 앱이나 패스키로 확인하세요.",
  "error.reason.OIDC_SIGN_IN_OTHER_BROWSER":
    "로그인을 시작한 브라우저에서 마치세요.",
  "error.reason.WEAVER_LINK_NOT_AVAILABLE":
    "이 Weaver는 연결을 지원하지 않습니다.",
  "error.reason.WEAVER_LINK_UNREACHABLE": "Weaver에 연결할 수 없습니다.",
  "error.reason.WEAVER_LINK_CLIENT_NOT_WEAVER":
    "이 방법으로는 Weaver 다운로드 클라이언트만 연결할 수 있습니다.",
  "error.reason.WEAVER_LINK_CLIENT_ADDRESS_INVALID":
    "다운로드 클라이언트의 주소가 올바르지 않습니다.",
  "error.reason.WEAVER_LINK_BROWSER_ADDRESS_INVALID":
    "브라우저용 Weaver 주소가 올바르지 않습니다.",
  "error.reason.WEAVER_LINK_PUBLIC_ADDRESS_REQUIRED":
    "연결하려면 공개 URL로 Scryer를 열거나 설정에서 공개 URL을 수정하세요.",
  "error.reason.WEAVER_LINK_FLOW_EXPIRED":
    "연결이 만료되었거나 다른 브라우저에서 시작되었습니다.",
  "error.reason.WEAVER_LINK_BUSY": "응답을 기다리는 연결이 너무 많습니다.",
  "error.reason.WEAVER_LINK_DENIED": "Weaver에서 액세스가 거부되었습니다.",
  "error.reason.WEAVER_LINK_AUTHORIZATION_REFUSED":
    "Weaver가 연결 요청을 거절했습니다.",
  "error.reason.WEAVER_LINK_PERMISSION_LOST":
    "더 이상 다운로드 클라이언트를 변경할 수 없습니다.",
  "error.reason.WEAVER_LINK_REGISTRATION_REFUSED":
    "Weaver가 Scryer를 등록하지 않았습니다.",
  "error.reason.WEAVER_LINK_ANSWER_INVALID":
    "Weaver가 Scryer에서 사용할 수 없는 응답을 보냈습니다.",
  "error.reason.WEAVER_LINK_ENDED": "Weaver가 이 연결을 종료했습니다.",
  "error.reason.WEAVER_LINK_CLIENT_REJECTED":
    "Weaver가 더 이상 Scryer를 인식하지 못합니다.",
  "error.reason.WEAVER_LINK_ADDRESS_CHANGED":
    "주소가 이제 연결했던 것과 다른 Weaver를 가리킵니다.",
  "error.reason.WEAVER_LINK_ACCESS_INSUFFICIENT":
    "Weaver가 연결된 앱에 이 작업을 허용하지 않습니다.",
  "error.reason.WEAVER_LINK_FAILED": "Scryer가 연결을 완료하지 못했습니다.",
  "sso.issuerChangeTitle": "발급자를 변경할까요?",
  "sso.issuerChangeConfirm":
    "새 발급자는 다른 사람들입니다. 모든 통합 인증 연결과 공급자가 부여한 모든 그룹 멤버십이 제거됩니다.",
  "sso.linkedAccountCount": "통합 인증을 잃는 사람: {{count}}",
  "sso.mappings": "그룹 매핑",
  "sso.mappingsHint":
    "각 공급자 그룹은 Scryer 그룹을 부여합니다. 새 매핑은 각 사용자의 다음 로그인부터 적용됩니다. 매핑을 제거하면 그 매핑이 준 접근 권한만 사라지며, 수동으로 준 접근 권한은 바뀌지 않습니다.",
  "sso.mappingProviderGroup": "공급자 그룹",
  "sso.mappingGroup": "Scryer 그룹",
  "sso.signInWith": "{{name}}(으)로 로그인",
  "sso.signInFailed": "통합 인증을 완료하지 못했습니다. 다시 시도하세요.",
  "sso.claimTitle": "계정 연결",
  "sso.claimDescription":
    "{{name}}(으)로 로그인해 기존 Scryer 계정에 연결하세요. 이 링크는 한 번만 사용할 수 있습니다.",
  "sso.confirmWith": "{{name}}(으)로 확인",
  "sso.linkWith": "{{name}} 연결",
  "sso.linkFailed": "연결을 시작할 수 없습니다.",
  "sso.linked": "통합 인증 계정을 연결했습니다.",
  "sso.claimLinkCreate": "통합 인증 링크 만들기",
  "sso.claimLinkFailed": "링크를 만들 수 없습니다.",
  "sso.claimLinkCopied": "링크를 복사했습니다.",
  "sso.claimLinkHint":
    "이 일회용 링크를 해당 사용자에게 보내세요. 다음 통합 인증 로그인이 이 계정에 연결됩니다.",
  "error.reason.OIDC_PROVIDER_NOT_CONFIGURED":
    "통합 인증이 설정되지 않았습니다.",
  "error.reason.OIDC_PUBLIC_URL_REQUIRED":
    "통합 인증에는 공개 URL이 필요합니다. 설정 → 보안 및 접근에서 설정하세요.",
  "error.reason.OIDC_DISPLAY_NAME_INVALID":
    "공급자 이름을 100자 이하로 입력하세요.",
  "error.reason.OIDC_CLIENT_SECRET_REQUIRED": "클라이언트 시크릿을 입력하세요.",
  "error.reason.OIDC_REQUIRED_GROUP_INVALID":
    "필수 그룹 이름이 올바르지 않습니다.",
  "error.reason.OIDC_GROUP_MAPPING_INVALID":
    "이 그룹 매핑이 올바르지 않습니다.",
  "error.reason.OIDC_SIGN_IN_EXPIRED":
    "로그인이 너무 오래 걸렸거나 다른 브라우저에서 시작되었습니다. 다시 시도하세요.",
  "error.reason.OIDC_SIGN_IN_BUSY":
    "진행 중인 로그인이 너무 많습니다. 잠시 후 다시 시도하세요.",
  "error.reason.OIDC_RETURN_PATH_INVALID": "돌아갈 페이지가 올바르지 않습니다.",
  "error.reason.OIDC_ACCOUNT_NOT_LINKED":
    "이 로그인에 연결된 Scryer 계정이 없습니다. 관리자에게 링크를 요청하세요.",
  "error.reason.OIDC_ACCOUNT_DISABLED":
    "이 Scryer 계정은 로그인할 수 없습니다.",
  "error.reason.OIDC_REQUIRED_GROUP_MISSING":
    "공급자 계정이 Scryer 로그인이 허용된 그룹에 속해 있지 않습니다.",
  "error.reason.OIDC_GROUPS_CLAIM_TOO_MANY":
    "공급자 계정이 속한 그룹이 너무 많아 Scryer가 읽을 수 없습니다.",
  "error.reason.OIDC_CLAIM_LINK_INVALID":
    "이 링크는 만료되었거나 이미 사용되었습니다. 새 링크를 요청하세요.",
  "error.reason.OIDC_IDENTITY_ALREADY_LINKED":
    "이 공급자 계정은 이미 다른 Scryer 계정에 연결되어 있습니다.",
  "error.reason.OIDC_USER_ALREADY_LINKED":
    "이 Scryer 계정은 이미 공급자 계정에 연결되어 있습니다.",
  "error.reason.OIDC_STEP_UP_SUBJECT_MISMATCH":
    "이 Scryer 계정에 연결된 공급자 계정으로 확인하세요.",
  "error.reason.OIDC_AUTH_TIME_REQUIRED":
    "공급자가 로그인 시각을 알려 주지 않아 확인할 수 없습니다.",
  "error.reason.OIDC_CODE_INVALID":
    "이 로그인이 만료되었습니다. 다시 로그인하세요.",
  "error.reason.OIDC_NOT_LINKED_FOR_STEP_UP":
    "확인에 사용하기 전에 프로필에서 공급자 계정을 연결하세요.",
  "settings.sub.ocrTitle": "이미지 자막 OCR",
  "settings.sub.ocrEnabled": "이미지 자막으로 텍스트 자막 만들기",
  "settings.sub.ocrEnabledHelp":
    "파일에 원하는 언어의 PGS 또는 VobSub 자막이 있으면, 제공자를 검색하는 대신 설치된 OCR 플러그인이 이를 읽고 텍스트를 동영상 옆에 저장합니다. 새 파일과 업그레이드된 파일은 바로 읽고, 이미 라이브러리에 있는 파일은 야간 실행을 기다립니다.",
  "settings.sub.ocrLanguages": "읽을 수 있는 언어: {{languages}}",
  "settings.sub.ocrLanguagesAny":
    "설치된 플러그인은 모델이 있는 모든 언어를 읽습니다.",
  "settings.sub.ocrBacklogTime": "야간 시작 시각",
  "settings.sub.ocrBacklogHours": "실행 시간(시간)",
  "settings.sub.ocrBacklogHelp":
    "이미 라이브러리에 있는 파일은 시작 시각부터 실행 시간이 끝날 때까지 하나씩 읽습니다. 나머지는 다음 날 밤을 기다립니다.",
  "settings.sub.ocrModelNote":
    "한 언어의 첫 파일은 그 언어의 모델을 다운로드하므로 몇 분 걸릴 수 있습니다.",
  "settings.sub.ocrPluginRequiredTitle": "OCR 플러그인 필요",
  "settings.sub.ocrPluginRequiredDescription":
    "이미지 자막으로 텍스트 자막을 만들려면 {{plugin}}을(를) 설치하세요.",
  "settings.sub.ocrPluginUnavailable":
    "OCR 플러그인을 플러그인 카탈로그에서 사용할 수 없습니다.",
  "settings.sub.ocrPluginDisabled":
    "OCR 플러그인이 설치되어 있지만 비활성화되어 있습니다. 이미지 자막으로 텍스트 자막을 만들려면 플러그인에서 활성화하세요.",
  "settings.sub.ocrPluginBlocked":
    "OCR 플러그인을 설치할 수 없습니다: {{reason}}",
  "settings.sub.cleanupPluginRequiredTitle": "정리 플러그인 필요",
  "settings.sub.cleanupPluginRequiredDescription":
    "다운로드하거나 업로드한 자막을 정리하려면 {{plugin}}을(를) 설치하세요.",
  "settings.sub.cleanupPluginUnavailable":
    "정리 플러그인을 플러그인 카탈로그에서 사용할 수 없습니다.",
  "settings.sub.cleanupPluginDisabled":
    "정리 플러그인이 설치되어 있지만 비활성화되어 있습니다. 다운로드하거나 업로드한 자막을 정리하려면 플러그인에서 활성화하세요.",
  "settings.sub.cleanupPluginBlocked":
    "정리 플러그인을 설치할 수 없습니다: {{reason}}",
  "subtitle.tools.cleanup": "OCR 오류 수정",
  "subtitle.tools.cleanupHelp":
    "이 자막을 해당 언어용으로 설치된 정리 플러그인의 규칙으로 처리하고 결과를 미리 봅니다. 적용하면 유지됩니다.",
  "subtitle.tools.cleanupChanges": "변경된 줄: {{count}}",
  "subtitleMissing.ocrImmediate": "OCR 대기 중",
  "subtitleMissing.ocrBacklog": "야간 OCR",
  "subtitleMissing.ocrFailed": "OCR 실패",
  "subtitleMissing.ocrFilter": "OCR 상태",
  "subtitleMissing.ocrAll": "모든 OCR 상태",
  "subtitleMissing.ocrNone": "OCR 없음",
  "jobs.builtin.SubtitleOcrBacklog.name": "이미지 자막 OCR",
  "jobs.builtin.SubtitleOcrBacklog.description":
    "OCR을 기다리는 파일의 이미지 자막 트랙으로 실행 시간이 끝날 때까지 하나씩 텍스트 자막을 만듭니다.",
  "jobs.builtinText.Daily_at_the_OCR_start_time_for_the_OCR_run_length":
    "매일 OCR 시작 시각에 OCR 실행 시간 동안",
  "activity.jobs.services.subtitleOcrSchedule": "이미지 자막 OCR",
  "activity.jobs.subtitleOcrOutcome.windowEnded":
    "실행 시간이 끝나 중지했습니다. 나머지는 다음 실행을 기다립니다",
  "activity.jobs.subtitleOcrOutcome.filesFailed":
    "일부 파일이 실패했습니다. 해당 파일은 대신 제공자에서 검색합니다",
  "error.reason.SUBTITLES_GENERATE_DISABLED":
    "이미지 자막 OCR이 자막 설정에서 꺼져 있습니다.",
  "error.reason.SUBTITLES_GENERATE_NO_TEXT":
    "이 이미지 자막에서 텍스트를 인식하지 못했습니다.",
  "error.reason.SUBTITLES_GENERATE_OUTPUT_TOO_LARGE":
    "인식된 자막이 허용된 크기보다 큽니다.",
  "error.reason.SUBTITLES_GENERATE_TIMED_OUT":
    "이 이미지 자막을 읽는 데 시간이 너무 오래 걸려 중지했습니다.",
  "error.reason.SUBTITLES_GENERATE_FAILED":
    "OCR 플러그인이 이 이미지 자막으로 자막을 만들지 못했습니다.",
  "error.reason.SUBTITLES_CLEANUP_LANGUAGE_UNSUPPORTED":
    "이 자막의 언어에 대한 규칙이 있는 정리 플러그인이 설치되어 있지 않습니다.",
  "error.reason.SUBTITLES_CLEANUP_FORMAT_UNSUPPORTED":
    "SRT 자막만 정리할 수 있습니다.",
  "error.reason.SUBTITLES_CLEANUP_FAILED":
    "정리 플러그인이 이 자막을 정리하지 못했습니다.",
  "error.reason.SETTINGS_SUBTITLE_OCR_BACKLOG_TIME_INVALID":
    "OCR 시작 시각은 HH:MM 형식의 시각이어야 합니다.",
  "error.reason.SETTINGS_SUBTITLE_OCR_BACKLOG_HOURS_OUT_OF_RANGE":
    "OCR 실행 시간은 1~24시간이어야 합니다.",
  "pairing.title": "다른 기기",
  "pairing.addDevice": "기기 추가",
  "pairing.instructions":
    "코드를 스캔하거나 이 주소를 열고 아래 코드를 입력하세요.",
  "pairing.newCodeIn": "{{time}} 후 새 코드",
  "pairing.paused":
    "잘못된 코드가 너무 많아 페어링이 일시 중지되었습니다. {{time}} 후에 새 코드가 표시됩니다.",
  "pairing.networkOff": "Scryer는 이 기기의 연결만 받고 있습니다.",
  "pairing.noDevices": "페어링된 다른 기기가 없습니다.",
  "pairing.deviceLabel": "{{platform}}의 {{browser}}",
  "pairing.unknownDevice": "알 수 없는 기기",
  "pairing.added": "{{date}}에 추가됨",
  "pairing.qrLabel": "페어링 QR 코드",
  "pairing.failed": "문제가 발생했습니다.",
  "pairing.enterTitle": "이 기기 페어링",
  "pairing.enterDescription":
    "Scryer를 실행하는 기기의 설정, 보안에 표시된 코드를 입력하세요.",
  "pairing.codeLabel": "페어링 코드",
  "pairing.pair": "페어링",
  "pairing.pairing": "페어링 중…",
  "error.reason.DEVICE_PAIRING_NOT_OFFERED":
    "제공 중인 페어링 코드가 없습니다.",
  "error.reason.DEVICE_PAIRING_CODE_WRONG": "화면의 코드와 다릅니다.",
  "error.reason.DEVICE_PAIRING_PAUSED": "잘못된 코드가 너무 많습니다.",
  "error.reason.DEVICE_PAIRING_DEVICE_LIMIT": "페어링된 기기가 너무 많습니다.",
  "error.reason.DEVICE_PAIRING_REMOVED": "이 기기는 제거되었습니다.",
  "error.reason.DEVICE_PAIRING_OWN_SCREEN_ONLY":
    "Scryer를 실행하는 기기에서만 기기를 추가하거나 제거할 수 있습니다.",
  "error.reason.DEVICE_PAIRING_SESSION_FIXED":
    "페어링된 기기는 다른 세션을 시작할 수 없습니다.",
  "tvSetup.keyOk": "OK",
  "tvSetup.keyBack": "뒤로",
  "tvSetup.hintChoose": "선택",
  "tvSetup.hintMove": "이동",
  "tvSetup.hintBack": "이전 단계",
  "tvSetup.hintToggle": "켜기 또는 끄기",
  "tvSetup.hintItsFolders": "해당 폴더",
  "tvSetup.hintOpenFolder": "폴더 열기",
  "tvSetup.progressCollect": "라이브러리",
  "tvSetup.progressStorage": "저장 공간",
  "tvSetup.progressQuality": "화질",
  "tvSetup.progressDownloader": "다운로더",
  "tvSetup.progressIndexer": "인덱서",
  "tvSetup.welcomeTitle": "Scryer 설정",
  "tvSetup.fromPhoneShort": "휴대폰에서",
  "tvSetup.skip": "지금은 건너뛰기",
  "tvSetup.recommended": "권장",
  "tvSetup.phoneWaiting": "휴대폰 또는 노트북을 기다리는 중",
  "tvSetup.phoneTitle": "휴대폰이나 노트북에서 마무리하세요",
  "tvSetup.phoneStep1": "이 TV와 같은 네트워크에 연결",
  "tvSetup.phoneStep2": "코드 스캔",
  "tvSetup.phoneStep2Note": "또는 브라우저에서 주소를 열고 코드를 입력하세요.",
  "tvSetup.phoneStep3": "그곳에서 계속",
  "tvSetup.phoneStep3Note":
    "휴대폰은 로그인된 상태로 유지됩니다. 설정에서 언제든지 제거할 수 있습니다.",
  "tvSetup.phoneHere": "그냥 여기서 설정",
  "tvSetup.pairOrOpen": "또는 이 주소를 열고 코드를 입력하세요",
  "tvSetup.pairNetworkOff":
    "지금은 Scryer가 이 TV에만 응답합니다. 홈 네트워크에도 응답하게 하면 휴대폰이나 노트북이 참여할 수 있습니다.",
  "tvSetup.pairAllow": "다른 기기 허용",
  "tvSetup.pairAllowNote":
    "Scryer가 다시 시작되며 몇 초가 걸립니다. 기기가 들어오려면 여전히 이 화면의 코드가 필요합니다.",
  "tvSetup.collectTitle": "무엇을 모으시나요?",
  "tvSetup.storageTitle": "라이브러리를 어디에 둘까요?",
  "tvSetup.storageOwn": "Scryer 전용 폴더",
  "tvSetup.storageInternal": "내부 저장 공간",
  "tvSetup.storageRoom": "{{total}} 중 {{available}} 남음",
  "tvSetup.storageRoomUnknown": "남은 공간을 알 수 없음",
  "tvSetup.storageSmall": "라이브러리를 두기에는 너무 작음",
  "tvSetup.storageNone": "저장 공간을 찾지 못했습니다.",
  "tvSetup.storagePlanTitle": "{{name}}의 새 라이브러리",
  "tvSetup.storageFits": "1080p로 들어가는 영화: 약 {{count}}편",
  "tvSetup.storageShared":
    "이 TV의 미디어 서버가 새 파일을 바로 읽을 수 있습니다.",
  "tvSetup.storageOwnPrivate": "다른 앱은 이 폴더를 읽을 수 없습니다.",
  "tvSetup.storageUse": "이 드라이브 사용",
  "tvSetup.chooseFolders": "폴더 선택",
  "tvSetup.foldersTitle": "폴더를 고르세요",
  "tvSetup.foldersBody":
    "이미 가지고 있는 라이브러리용입니다. Scryer는 있는 것을 읽고 새 항목을 그 옆에 정리합니다.",
  "tvSetup.foldersChoose": "폴더 선택",
  "tvSetup.foldersChoosing": "선택 중",
  "tvSetup.foldersChosen": "선택됨",
  "tvSetup.foldersLeft": "계속하려면 각각에 폴더를 골라 주세요.",
  "tvSetup.foldersFor": "{{name}}용 폴더",
  "tvSetup.foldersUp": "한 폴더 위로",
  "tvSetup.foldersUse": "{{name}} 사용",
  "tvSetup.foldersNew": "새 폴더: {{name}}",
  "tvSetup.foldersTooMany": "처음 {{count}}개 폴더를 표시합니다.",
  "tvSetup.foldersAllChosen": "모든 폴더를 골랐습니다.",
  "tvSetup.qualityTitle": "화질은 어느 정도로 할까요?",
  "tvSetup.qualityBody":
    "Scryer가 목표로 하는 화질입니다. 이 수준까지 찾을 수 있는 가장 좋은 릴리스를 받고, 더 좋은 것이 나오면 교체합니다.",
  "tvSetup.qualityFilmSize": "영화 한 편 용량, 약",
  "tvSetup.qualityFits": "들어가는 영화 수, 약",
  "tvSetup.qualityCounted":
    "{{name}}의 남은 공간 {{available}} 기준으로 계산했습니다. 영화, 시리즈, 애니메이션은 나중에 설정에서 각각 다르게 할 수 있습니다.",
  "tvSetup.qualityLater":
    "영화, 시리즈, 애니메이션은 나중에 설정에서 각각 다르게 할 수 있습니다.",
  "tvSetup.scryerDoes": "찾고 정리",
  "tvSetup.weaverDoes": "다운로드",
  "tvSetup.weaverLooking": "이 TV에서 Weaver를 찾는 중…",
  "tvSetup.weaverHere": "Weaver가 이 TV에 있습니다",
  "tvSetup.weaverHereBody":
    "Scryer가 Weaver에 접근 권한을 요청합니다. Weaver 화면에서 한 번만 허용하면 되고, 입력할 것은 없습니다.",
  "tvSetup.weaverConnect": "Weaver 연결",
  "tvSetup.weaverConnected": "Weaver가 연결되었습니다",
  "tvSetup.weaverMay": "Scryer 권한",
  "tvSetup.weaverRuns": "Weaver 실행 위치",
  "tvSetup.weaverOnThisTv": "이 TV",
  "tvSetup.otherDownloader": "다른 다운로더 사용",
  "tvSetup.otherDownloaderNote": "네트워크의 SABnzbd, NZBGet, qBittorrent 등",
  "tvSetup.downloaderTitle": "Scryer를 위해 무엇이 다운로드할까요?",
  "tvSetup.weaverNotInstalled": "Weaver가 아직 이 TV에 없습니다.",
  "tvSetup.weaverNotStarted": "Weaver가 이 TV에 있지만 실행 중이 아닙니다.",
  "tvSetup.weaverNotAnswering": "Weaver가 응답하지 않습니다.",
  "tvSetup.weaverNotRecognised":
    "이 TV의 Weaver는 이 Scryer의 요청을 받지 않습니다.",
  "tvSetup.weaverNoAddress": "Weaver가 실행 위치를 알려 주지 않았습니다.",
  "tvSetup.lookAgain": "다시 확인",
  "tvSetup.lookAgainNote": "이제 Weaver가 설치되어 실행 중입니다",
  "tvSetup.skipDownloaderNote":
    "Scryer가 검색은 할 수 있지만 아직 아무것도 내려받지 않습니다",
  "tvSetup.weaverWhat": "유즈넷과 토렌트, 이 TV에서",
  "tvSetup.indexerTitle": "한 단계는 키보드가 필요합니다",
  "tvSetup.indexerBody":
    "인덱서는 Scryer가 검색하는 곳입니다. 추가하려면 주소와 긴 키가 필요하므로 휴대폰이나 노트북에서 진행하세요.",
  "tvSetup.indexerWaiting": "인덱서를 기다리는 중",
  "tvSetup.indexerSaved": "인덱서가 저장되었습니다",
  "tvSetup.indexerPaired": "휴대폰 또는 노트북이 페어링되었습니다",
  "tvSetup.indexerPairedNote": "그 기기의 설정에서 인덱서를 추가하세요",
  "tvSetup.readyTitle": "Scryer가 준비되었습니다",
  "tvSetup.readyCollecting": "모으는 것",
  "tvSetup.readyWeaverHere": "Weaver, 이 TV",
  "tvSetup.readyAdded": "추가됨",
  "tvSetup.readyDownloaderNone": "아직 없어서 아무것도 내려받지 않습니다",
  "tvSetup.readyIndexerNone": "아직 없어서 아무것도 찾지 못합니다",
  "tvSetup.readyOpen": "Scryer 열기",
  "tvSetup.readyAddIndexer": "인덱서 추가",
  "tvApp.rail": "기본 메뉴",
  "tvApp.newest": "라이브러리의 최신 항목",
  "tvApp.recentlyAdded": "최근 추가됨",
  "tvApp.seeAll": "모두 보기",
  "tvApp.downloading": "지금 다운로드 중",
  "tvApp.watchIn": "{{server}}에서 보기",
  "tvApp.searchBetter": "더 좋은 릴리스 찾기",
  "tvApp.searchTitle": "검색하기",
  "tvApp.searchEpisodes": "누락된 에피소드 검색",
  "tvApp.searchStarted": "{{title}} 검색 중",
  "tvApp.searchSeasonStarted": "{{title}} 시즌 {{number}} 검색 중",
  "tvApp.searchFailed": "검색을 시작할 수 없습니다",
  "tvApp.saveFailed": "저장할 수 없습니다",
  "tvApp.loadFailed": "불러올 수 없습니다",
  "tvApp.emptyHome": "라이브러리가 비어 있습니다",
  "tvApp.emptyLibrary": "아직 아무것도 없습니다",
  "tvApp.titleGone": "이 타이틀은 더 이상 라이브러리에 없습니다",
  "tvApp.titlesCount": "타이틀: {{count}}",
  "tvApp.onDisk": "디스크: {{size}}",
  "tvApp.noFile": "아직 파일 없음",
  "tvApp.noFileWatching": "Scryer가 릴리스를 기다리고 있습니다.",
  "tvApp.noFileNotWatching":
    "이 타이틀은 모니터링되지 않아 Scryer가 찾지 않습니다.",
  "tvApp.factHdr": "HDR",
  "tvApp.specials": "스페셜",
  "tvApp.episodesHave": "에피소드: {{have}} / {{expected}}",
  "tvApp.activityEmpty": "다운로드 중인 항목이 없습니다",
  "tvApp.timeLeft": "{{time}} 남음",
  "tvApp.searchPrompt": "라이브러리의 타이틀이나 추가할 새 타이틀 찾기",
  "tvApp.searchNew": "아직 라이브러리에 없음",
  "tvApp.addOptions": "옵션",
  "tvApp.addTo": "{{library}}에 추가",
  "tvApp.alreadyInLibrary": "{{name}}은(는) 이미 라이브러리에 있습니다",
  "tvApp.addFailed": "추가할 수 없습니다",
  "tvApp.tomorrow": "내일",
  "tvApp.calendarEmpty": "앞으로 2주 동안 예정된 항목이 없습니다",
  "tvApp.storageEmpty": "아직 라이브러리 폴더가 없습니다.",
  "tvApp.seasonEmpty": "이 시즌에는 아직 에피소드가 없습니다",
  "tvApp.searchNewFailed": "새 타이틀을 검색할 수 없습니다",
  "tvApp.emptyHomeSearchNote": "영화나 시리즈를 검색해 추가하세요.",
  "label.scrollDownIn": "{{label}}: 아래로 스크롤",
  "title.metadataInactive": "메타데이터 비활성",
  "title.table.ratingScryer": "Scryer 평점",
  "label.notApplicable": "해당 없음",
  "rulePacks.changesAdded": "추가됨 ({{count}})",
  "rulePacks.changesChanged": "변경됨 ({{count}})",
  "rulePacks.changesRemoved": "제거됨 ({{count}})",
  "rulePacks.reviewChanges": "적용하기 전에 {{name}}의 변경 사항을 검토하세요.",
  "rulePacks.removeConfirm":
    "{{name}} 및 추적 중인 규칙을 제거할까요? 사용자 지정 복사본은 유지됩니다.",
  "manualImport.archivePluginRequired":
    "다운로드에 압축 파일이 포함되어 있어 이 가져오기가 차단되었습니다. 압축 해제 플러그인을 설치, 업데이트 또는 활성화한 후 다시 가져오세요.",
  "pending.status.waiting": "대기 중",
  "pending.status.standby": "예비",
  "pending.status.processing": "처리 중",
  "pending.status.superseded": "대체됨",
  "pending.status.expired": "만료됨",
  "pending.status.dismissed": "거절됨",
  "pending.phase.closed": "종료됨",
  "pending.phase.scheduled": "예약됨",
  "label.scrollRight": "오른쪽으로 스크롤",
  "label.scrollLeft": "왼쪽으로 스크롤",
  "transcoding.tab.optical": "광 디스크",
  "activity.optical": "광 디스크",
  "optical.settings.title": "광 디스크",
  "optical.settings.help":
    "트랜스코딩 워커의 드라이브에 있는 Blu-ray 및 DVD 디스크에서 영화와 에피소드를 가져옵니다.",
  "optical.settings.needsPermission":
    "시스템 설정을 관리하는 관리자만 광 디스크 설정을 변경할 수 있습니다.",
  "optical.settings.enabled": "광 디스크에서 가져오기",
  "optical.settings.enabledHelp":
    "꺼져 있는 동안에는 드라이브가 표시되지 않고 디스크를 읽을 수 없습니다.",
  "optical.settings.ejectAfterRead": "읽은 후 꺼내기",
  "optical.settings.ejectAfterReadHelp":
    "디스크를 성공적으로 읽으면 트레이를 엽니다.",
  "optical.workerDrives": "광 드라이브",
  "optical.driveNumber": "드라이브 {{number}}",
  "optical.inspecting": "검사 중…",
  "optical.noDrives": "연결된 광 드라이브가 없습니다.",
  "optical.noDrivesHelp":
    "광 디스크에서 가져오기가 켜져 있고 드라이브가 있는 워커가 연결되면 여기에 드라이브가 표시됩니다.",
  "optical.driveState.EMPTY": "디스크 없음",
  "optical.driveState.LOADING": "디스크 로드 중",
  "optical.driveState.READY": "디스크 준비됨",
  "optical.driveState.READING": "읽는 중",
  "optical.driveState.PERMISSION_DENIED": "드라이브에 접근할 수 없음",
  "optical.driveState.UNAVAILABLE": "응답 없음",
  "optical.driveState.FAULTED": "드라이브 오류",
  "optical.driveState.UNKNOWN": "알 수 없음",
  "optical.discFormat.UNKNOWN": "기타 형식",
  "optical.refusal.disabled": "광 디스크에서 가져오기가 꺼져 있습니다.",
  "optical.refusal.driveNotFound":
    "해당 드라이브는 더 이상 연결되어 있지 않습니다.",
  "optical.refusal.driveBusy": "드라이브가 디스크를 읽는 중입니다.",
  "optical.refusal.drivePermissionDenied":
    "워커가 광 드라이브에 접근할 수 없습니다.",
  "optical.refusal.discChanged":
    "드라이브의 디스크가 바뀌었습니다. 다시 검사하세요.",
  "optical.refusal.discRemoved": "드라이브가 비어 있습니다.",
  "optical.refusal.anotherDisc":
    "드라이브에 다른 디스크가 있습니다. 이 가져오기가 읽던 디스크를 다시 넣으세요.",
  "optical.refusal.discUnreadable": "디스크를 읽을 수 없습니다.",
  "optical.refusal.discCopyProtected":
    "복사 방지 때문에 드라이브가 이 디스크의 정보 파일 읽기를 거부했습니다.",
  "optical.refusal.discFormatUnsupported": "지원하지 않는 디스크 형식입니다.",
  "optical.refusal.navigationTooLarge":
    "디스크의 탐색 파일이 너무 커서 읽을 수 없습니다.",
  "optical.refusal.readerUnavailable":
    "이번 읽기에 사용할 리더가 워커에 준비되어 있지 않거나 이 디스크를 읽을 수 없습니다.",
  "optical.refusal.readerKeysMissing":
    "FreeMKV에 이 디스크의 키가 없습니다. 등록된 MakeMKV로 읽거나, Blu-ray인 경우 이 디스크의 키가 들어 있는 키 파일을 추가하세요.",
  "optical.refusal.readerRegistrationRequired":
    "이 디스크를 읽으려면 MakeMKV에 등록 키가 필요합니다.",
  "optical.refusal.readerCannotOpen": "리더가 디스크를 열지 못했습니다.",
  "optical.refusal.readerFailed": "리더가 오류로 중지되었습니다.",
  "optical.refusal.workerScratchInsufficient":
    "워커에 디스크를 읽을 여유 공간이 부족합니다.",
  "optical.refusal.scratchInsufficient":
    "Scryer에 디스크를 받을 여유 공간이 부족합니다.",
  "optical.refusal.workerDisconnected": "워커 연결이 끊어졌습니다.",
  "optical.refusal.workerBusy":
    "워커가 다른 작업을 처리하느라 거부했습니다. 다시 시도하세요.",
  "optical.refusal.readIncomplete":
    "디스크 전체를 읽기 전에 읽기가 끝났습니다.",
  "optical.refusal.uploadFailed":
    "워커에서 Scryer로 복사하지 못했습니다. 다시 시도하세요.",
  "optical.refusal.readerStalled":
    "디스크 리더가 더 이상 진행하지 못했습니다. 필요하면 디스크를 닦은 뒤 다시 시도하세요.",
  "optical.refusal.workerFailed":
    "드라이브의 워커에서 내부 오류가 발생했습니다. 다시 시도하세요.",
  "optical.refusal.workerRefused":
    "드라이브의 워커가 자체 문제로 거부했습니다. 워커를 확인한 뒤 다시 시도하세요.",
  "optical.refusal.uploadVerificationFailed":
    "워커에서 받은 사본이 검증에 실패했습니다.",
  "optical.refusal.selectionStale":
    "디스크의 타이틀이 바뀌었습니다. 선택을 다시 확인하세요.",
  "optical.refusal.selectionTooLarge": "선택한 타이틀이 너무 많습니다.",
  "optical.refusal.copyExpired": "이 디스크의 사본이 만료되었습니다.",
  "optical.refusal.previewUnavailable":
    "연결된 워커 중 미리 보기를 만들 수 있는 워커가 없습니다. Scryer의 ffmpeg를 사용하는 워커를 연결하세요.",
  "optical.refusal.previewLimit":
    "실행 중인 미리 보기가 너무 많습니다. 잠시 후 다시 시도하세요.",
  "optical.refusal.settingInvalid":
    "경로가 너무 길거나 제어 문자가 포함되어 있습니다.",
  "optical.discFormat.BLU_RAY": "Blu-ray",
  "optical.discFormat.UHD": "UHD Blu-ray",
  "optical.discFormat.DVD": "DVD",
  "optical.refusal.navigationTimedOut":
    "워커가 디스크의 탐색 파일을 제시간에 읽지 못했습니다.",
  "optical.refusal.importNotFound":
    "이 디스크 가져오기가 더 이상 존재하지 않습니다.",
  "optical.refusal.importNotReady":
    "디스크가 아직 검사되지 않았거나 읽기가 이미 시작되었습니다.",
  "optical.refusal.importEnded": "이 디스크 가져오기는 이미 끝났습니다.",
  "optical.refusal.cursorInvalid": "목록이 바뀌었습니다. 다시 불러오세요.",
  "optical.refusal.ejectFailed": "드라이브 트레이를 열 수 없습니다.",
  "optical.refusal.workerDisabled":
    "이 워커에서는 디스크 읽기가 꺼져 있습니다.",
  "optical.refusal.workerFfmpegUnsupported":
    "이 워커는 Scryer의 충분히 최신인 ffmpeg 빌드를 사용하지 않아 디스크를 읽거나 메뉴를 표시하거나 미리 보기를 만들 수 없습니다. 워커와 ffmpeg를 업데이트하고 다른 ffmpeg를 지정하지 마세요.",
  "optical.refusal.workerPaused":
    "이 드라이브의 워커가 해당 컴퓨터에서 일시 중지되었습니다. 그곳에서 다시 시작한 후 다시 시도하세요.",
  "optical.refusal.keyFileNameInvalid":
    "키 파일에 일반 파일 이름을 지정하세요.",
  "optical.refusal.makemkvKeyInvalid":
    "MakeMKV 등록 키가 아닙니다. 전체가 복사되었는지 확인하세요.",
  "optical.refusal.keyFileEmpty": "키 파일이 비어 있습니다.",
  "optical.refusal.keyFileTooLarge": "키 파일은 최대 256MiB까지 가능합니다.",
  "optical.refusal.keyFileLimit":
    "Scryer는 키 파일을 최대 16개까지 보관합니다. 먼저 하나를 제거하세요.",
  "optical.refusal.keyFileNotFound":
    "해당 키 파일은 더 이상 보관되지 않습니다.",
  "optical.refusal.keyFileUploadBusy":
    "다른 키 파일을 업로드하는 중입니다. 완료된 후 다시 시도하세요.",
  "optical.refusal.menuPictureNotFound":
    "디스크 메뉴에 해당 이미지가 없습니다.",
  "optical.refusal.previewNotFound": "가져오기에 해당 미리 보기가 없습니다.",
  "optical.refusal.previewCannotBeRemade":
    "이 미리 보기는 다시 만들 수 없습니다. 디스크의 사본이 더 이상 보관되어 있지 않습니다.",
  "optical.refusal.previewTimedOut":
    "미리 보기가 제시간에 만들어지지 않았습니다.",
  "optical.refusal.previewTicketInvalid":
    "이 클립을 더 이상 열 수 없습니다. 다시 여세요.",
  "optical.refusal.previewTicketExpired":
    "이 클립에 대한 접근이 만료되었습니다. 다시 여세요.",
  "optical.drive.import": "가져오기",
  "optical.drive.continueImport": "가져오기 계속",
  "optical.drive.eject": "꺼내기",
  "optical.ejected": "드라이브 트레이가 열렸습니다.",
  "optical.importCancelled": "디스크 가져오기가 취소되었습니다.",
  "optical.imports.title": "디스크 가져오기",
  "optical.imports.empty": "아직 디스크 가져오기가 없습니다.",
  "optical.importView.title": "디스크 가져오기",
  "optical.discImport.titleHeading": "디스크 가져오기",
  "optical.discImport.chooseTitle":
    "이 디스크를 가져올 라이브러리 타이틀을 선택하세요.",
  "optical.discImport.titlePlaceholder": "라이브러리 검색",
  "optical.menu.pending": "디스크 메뉴는 디스크 복사가 끝나면 표시됩니다.",
  "optical.menu.fetchingAhead":
    "디스크 메뉴를 가져와 그리는 중… 오래 걸릴 수 있으며, 그동안 타이틀을 선택할 수 있습니다.",
  "optical.import.runInBackground": "백그라운드에서 실행",
  "optical.menu.fetchingProtected":
    "디스크에서 보호된 메뉴를 읽는 중: {{total}} 중 {{read}}",
  "optical.menu.aheadNoRegistration":
    "메뉴는 복사 후에 표시됩니다. 워커의 MakeMKV가 등록되어 있으면 복사 전에 표시될 수 있습니다.",
  "optical.menu.aheadLibraryMissing":
    "메뉴는 복사 후에 표시됩니다. 워커에 MakeMKV 라이브러리가 설치되어 있지 않습니다.",
  "optical.menu.aheadLibraryNotLoaded":
    "메뉴는 복사 후에 표시됩니다. 워커에 MakeMKV 라이브러리가 있지만 시스템이 불러오지 못했습니다.",
  "optical.menu.aheadNoRoom":
    "메뉴는 복사 후에 표시됩니다. 워커에 메뉴 파일을 저장할 여유 공간이 부족합니다.",
  "optical.menu.aheadCopyProtected":
    "메뉴는 복사 후에 표시됩니다. 디스크의 복사 방지 때문에 워커가 메뉴를 미리 읽지 못했습니다.",
  "optical.menu.aheadStalled":
    "메뉴는 복사 후에 표시됩니다. 워커가 메뉴를 읽는 동안 디스크에서 더 이상 데이터가 오지 않았습니다.",
  "optical.menu.language": "메뉴 언어: {{language}}",
  "optical.menu.java":
    "이 디스크의 메뉴는 Java 메뉴이며 각 항목이 무엇을 재생하는지 알 수 없습니다. 재생 순서, 챕터 프레임, 클립은 계속 사용할 수 있습니다.",
  "optical.menu.partial":
    "이 디스크의 메뉴를 전부 표시하지 못했으므로 빠진 페이지나 항목, 그림이 있을 수 있습니다.",
  "optical.menu.nothing":
    "이 디스크의 메뉴에는 선택할 것이 있는 페이지가 없습니다.",
  "optical.menu.cutShort":
    "이 디스크의 메뉴를 그리는 작업이 페이지가 하나도 완성되기 전에 중단되었습니다.",
  "optical.menu.damaged":
    "이 디스크의 메뉴를 표시하지 못했습니다. 필요한 파일이 없거나 손상되었습니다.",
  "optical.menu.scrambled":
    "이 디스크의 메뉴를 표시하지 못했습니다. 파일이 아직 암호화되어 있습니다.",
  "optical.menu.limit":
    "이 디스크의 메뉴를 표시하지 못했습니다. 주어진 것보다 많은 메모리나 시간이 필요합니다.",
  "optical.menu.none": "이 디스크에는 메뉴가 없습니다.",
  "optical.menu.unreadable":
    "디스크 메뉴를 읽지 못했습니다. 재생 순서, 챕터 프레임, 클립은 계속 사용할 수 있습니다.",
  "optical.menu.page": "{{count}}페이지 중 {{number}}페이지",
  "optical.menu.buttonLabel": "버튼 {{number}}: {{action}}",
  "optical.menu.opensPage": "메뉴 페이지 {{number}} 열기",
  "optical.menu.heading": "디스크 메뉴",
  "optical.menu.enlarge": "크게",
  "optical.menu.selectsTitle": "{{title}} 선택",
  "optical.menu.selectsTitleChapter": "{{title}}, 챕터 {{chapter}}부터 선택",
  "optical.menu.audioTrack": "오디오 트랙 {{number}}",
  "optical.menu.subtitleTrack": "자막 트랙 {{number}}",
  "optical.menu.angle": "앵글 {{number}}",
  "optical.menu.playAll":
    "타이틀 {{count}}개를 차례로 재생하며 아무것도 선택하지 않습니다",
  "optical.menu.playAllAs":
    "{{title}}(으)로 모두 재생하며 아무것도 선택하지 않습니다",
  "optical.menu.titleNotOffered": "가져오기 대상이 아닌 타이틀을 재생합니다",
  "optical.menu.selectsNothing": "이 디스크에서 아무것도 선택하지 않습니다",
  "optical.menu.dependsOn.resume":
    "메뉴를 열 때 재생 중이던 타이틀을 이어서 재생합니다",
  "optical.menu.dependsOn.before":
    "재생할 내용은 이전에 선택하거나 재생한 것에 따라 달라집니다",
  "optical.menu.dependsOn.random": "무작위로 재생합니다",
  "optical.menu.dependsOn.timer": "재생할 내용은 타이머에 따라 달라집니다",
  "optical.menu.dependsOn.selection":
    "재생할 내용은 다른 페이지에서 선택된 버튼에 따라 달라집니다",
  "optical.menu.dependsOn.position":
    "재생할 내용은 타이틀을 어디까지 재생했는지에 따라 달라집니다",
  "optical.menu.dependsOn.unread":
    "무엇을 재생하는지 알 수 없습니다. 메뉴의 일부를 읽지 못했습니다",
  "optical.menu.dependsOn.nowhere":
    "이 디스크에서 아무 데로도 이어지지 않습니다",
  "optical.menu.dependsOn.limit":
    "무엇을 재생하는지 알 수 없습니다. 명령이 너무 길어 따라갈 수 없습니다",
  "optical.menu.dependsOn.unknown":
    "재생할 내용은 디스크를 재생하는 동안에만 정해집니다",
  "activity.opticalWaiting": "가져오기를 기다리는 디스크: {{count}}",
  "optical.discKind.audioCd": "오디오 CD",
  "optical.drive.notVideo": "비디오 디스크가 아님",
  "optical.drive.imported": "가져옴",
  "optical.status.starting": "타이틀 목록 확인 중",
  "optical.start.planTranscodeWith": "{{profile}}(으)로 트랜스코딩",
  "optical.refusal.startFailed":
    "가져오기를 시작하지 못했습니다. 다시 시작하세요.",
  "optical.refusal.titleNotDecrypted":
    "이 타이틀의 일부가 암호화된 채로 남았습니다. 다시 읽으세요.",
  "optical.refusal.titleSyncLost":
    "MakeMKV가 이 타이틀에 대해 비디오가 아닌 데이터를 반환했습니다. 다시 읽으세요.",
  "optical.refusal.titleLibraryEnded":
    "이 타이틀을 읽는 중에 MakeMKV가 중지되었습니다. 다시 읽으세요.",
  "optical.refusal.titleLibraryMissing":
    "워커에 MakeMKV 라이브러리가 설치되어 있지 않습니다.",
  "optical.refusal.titleLibraryNotLoaded":
    "워커에 MakeMKV 라이브러리가 있지만 시스템이 불러오지 못했습니다.",
  "optical.refusal.titleDiscNotOpened": "MakeMKV가 디스크를 열지 못했습니다.",
  "optical.refusal.titleNoRegistration":
    "워커의 MakeMKV가 등록되어 있지 않습니다.",
  "optical.refusal.titleNotOnDisc":
    "디스크에 이 타이틀의 비디오가 모두 들어 있지 않습니다.",
  "optical.refusal.titleReadStopped": "이 타이틀 읽기가 중지되었습니다.",
  "optical.refusal.titleReadTimedOut":
    "이 타이틀을 읽는 데 시간이 너무 오래 걸렸습니다.",
  "optical.refusal.titleNoRoom":
    "워커에 이 타이틀을 위한 여유 공간이 부족합니다.",
  "optical.refusal.titleNotWritten": "워커가 이 타이틀을 저장하지 못했습니다.",
  "optical.refusal.titleHelperFailed": "워커에서 이 타이틀을 읽지 못했습니다.",
  "optical.cause.rangesNotRead":
    "선택한 타이틀의 비디오를 모두 읽지 못했습니다.",
  "optical.preview.none": "아직 미리 보기가 없습니다.",
  "optical.earlyPreview.scrambled":
    "이 디스크의 미리 보기는 디스크를 읽는 동안 표시됩니다.",
  "optical.earlyPreview.stopped": "미리 보기 만들기가 중지되었습니다.",
  "optical.earlyPreview.notSupported":
    "이 워커는 읽기 전에 미리 보기를 만들 수 없습니다.",
  "optical.earlyPreview.noTitles": "디스크에 미리 볼 타이틀이 없습니다.",
  "optical.earlyPreview.titleLimit":
    "디스크에 타이틀이 너무 많아 모두 미리 볼 수 없습니다.",
  "optical.earlyPreview.noPicture":
    "이 타이틀에서 이미지를 가져오지 못했습니다.",
  "optical.earlyPreview.clipUnreadable":
    "미리 보기를 위해 이 타이틀의 비디오를 읽지 못했습니다.",
  "optical.earlyPreview.decryptFailed":
    "미리 보기를 위해 디스크의 비디오를 복호화하지 못했습니다.",
  "optical.earlyPreview.noRoom":
    "워커에 미리 보기를 위한 여유 공간이 부족합니다.",
  "optical.earlyPreview.timedOut":
    "미리 보기를 만드는 데 시간이 너무 오래 걸렸습니다.",
  "optical.earlyPreview.uploadFailed":
    "미리 보기가 Scryer에 도착하지 않았습니다.",
  "optical.preview.showFrames": "챕터 프레임 보기",
  "optical.preview.show": "미리 보기",
  "optical.preview.hide": "미리 보기 숨기기",
  "optical.preview.titleNotCopiedYet":
    "이 타이틀이 디스크에서 복사되면 미리 보기를 사용할 수 있습니다.",
  "optical.preview.readFailed":
    "디스크를 읽지 못해 미리 보기를 만들 사본이 없습니다.",
  "optical.preview.selectedTitlesOnly":
    "미리 보기에는 디스크 전체의 사본이 필요합니다. 이 가져오기는 선택한 타이틀만 복사합니다.",
  "optical.preview.discOnWorker":
    "미리 보기에는 Scryer에 있는 디스크 사본이 필요합니다. 이 디스크는 읽은 워커에 남습니다.",
  "optical.preview.waiting": "미리 보기를 만드는 워커를 기다리는 중…",
  "optical.preview.running": "미리 보기를 만드는 중…",
  "optical.preview.failed": "미리 보기를 만들 수 없습니다.",
  "optical.preview.remake": "다시 만들기",
  "optical.preview.gone": "이 미리 보기는 더 이상 보관되지 않습니다.",
  "optical.preview.readIncomplete":
    "이 미리 보기를 만들 수 없습니다. 디스크 사본에 필요한 파일이 없습니다.",
  "optical.preview.sheet": "프레임, 시트 {{number}}",
  "optical.status.inspecting": "검사 중",
  "optical.status.inspectionFailed": "검사 실패",
  "optical.status.inspected": "검사 완료",
  "optical.status.queued": "대기 중",
  "optical.status.reading": "읽는 중",
  "optical.status.heldForDisc": "디스크 대기 중",
  "optical.status.waitingForWorker": "워커 대기 중",
  "optical.status.readFailed": "읽기 실패",
  "optical.status.readPaused": "일시 중지됨",
  "optical.status.awaitingSelection": "타이틀 선택",
  "optical.status.importing": "가져오는 중",
  "optical.status.titleFailed": "타이틀 하나가 실패함",
  "optical.status.completed": "완료",
  "optical.status.cancelled": "취소됨",
  "optical.status.expired": "만료됨",
  "optical.status.failed": "실패",
  "optical.status.attentionUnknown": "이 가져오기는 확인이 필요합니다.",
  "optical.progress.needsYou": "조치 필요",
  "optical.progress.starting": "워커에서 디스크 읽기를 시작하는 중",
  "optical.progress.workerReadOf":
    "워커에서 디스크 읽는 중: {{total}} 중 {{read}}",
  "optical.progress.checkingOf":
    "워커에서 읽은 내용 확인 중: {{total}} 중 {{checked}}",
  "optical.progress.copyOf": "Scryer로 복사 중: {{total}} 중 {{received}}",
  "optical.progress.copySoFar": "Scryer로 복사 중: 지금까지 {{received}}",
  "optical.progress.resuming":
    "이전 읽기를 이어서 진행 중: {{total}} 중 {{received}} 이미 수신됨",
  "optical.action.view": "보기",
  "optical.action.review": "검토",
  "optical.reader.freemkv": "FreeMKV",
  "optical.reader.makemkv": "MakeMKV",
  "optical.reader.dvdcss": "libdvdcss(내장, DVD용)",
  "optical.reader.makemkvNetwork":
    "MakeMKV는 실행될 때 네트워크를 통해 제작사에 연결하며, Scryer는 이를 끌 수 없습니다.",
  "optical.place.worker":
    "디스크에서 읽은 내용은 읽은 워커에 남습니다. 그 워커가 타이틀을 만들어 타이틀만 Scryer로 보냅니다.",
  "optical.place.profileEncodes":
    "디스크를 읽는 워커가 품질 프로필로 타이틀을 인코딩할 수도 없고 다른 워커가 인코딩할 타이틀을 만들 수도 없어 디스크에서 읽은 내용을 Scryer로 보냅니다.",
  "optical.place.discFormat": "DVD이므로 디스크 전체를 Scryer로 보냅니다.",
  "optical.place.titlesNotChosen":
    "읽기 전에 선택한 타이틀이 없으므로 디스크 전체를 Scryer로 보냅니다.",
  "optical.place.workerTooOld":
    "이 워커 버전은 자체 사본에서 타이틀을 만들 수 없으므로 디스크에서 읽은 내용을 Scryer로 보냅니다.",
  "optical.place.workerCannotCopy":
    "워커가 타이틀을 복사할 수 없으므로 디스크에서 읽은 내용을 Scryer로 보냅니다.",
  "optical.place.workerGetsNoJobs":
    "디스크를 읽는 워커에 지금은 트랜스코딩 작업이 배정되지 않으므로 디스크에서 읽은 내용을 Scryer로 보냅니다.",
  "optical.place.workerLacksRoom":
    "워커에 타이틀을 만들 여유 공간이 부족하므로 디스크에서 읽은 내용을 Scryer로 보냅니다.",
  "optical.place.alreadyStarted":
    "이전 읽기에서 이미 일부를 보냈으므로 디스크에서 읽은 내용을 Scryer로 보냅니다.",
  "optical.reader.ready": "{{reader}} 준비됨",
  "optical.reader.missingExecutable": "{{reader}}: 설치되지 않음",
  "optical.reader.missingKeys": "{{reader}}: 키 파일 없음",
  "optical.reader.missingRegistration": "{{reader}}: 등록 없음",
  "optical.import.disc": "디스크",
  "optical.import.unlabelled": "레이블 없는 디스크",
  "optical.import.noTitle": "아직 선택한 타이틀이 없음",
  "optical.import.copyKeptUntil": "{{date}}까지 사본 보관",
  "optical.film.target": "가져올 대상",
  "optical.film.targetHidden":
    "이 디스크에 선택된 타이틀을 볼 수 있는 권한이 없습니다.",
  "optical.film.qualityProfile": "품질 프로필: {{profile}}",
  "optical.film.chooseTitle":
    "이 디스크에서 영화인 타이틀을 선택하세요. 그 타이틀만 가져옵니다.",
  "optical.mapping.discTitle": "디스크 타이틀",
  "optical.mapping.episodes": "에피소드",
  "optical.mapping.overlap": "다른 타이틀에도 있는 에피소드",
  "optical.split.chaptersOf": "{{title}}, 챕터 {{chapters}}",
  "optical.split.chapterOf": "{{title}}, 챕터 {{chapters}}",
  "optical.split.open": "챕터로 나누기",
  "optical.split.heading": "{{title}}을(를) 챕터로 나누기",
  "optical.split.intro":
    "에피소드가 시작되는 챕터를 모두 선택하세요. 에피소드마다 별도의 파일이 됩니다.",
  "optical.split.chapterAt": "챕터 {{chapter}} · {{time}}",
  "optical.split.cutClean": "깔끔한 시작",
  "optical.split.cutInside":
    "여기서 에피소드를 시작할 수 있지만 잘리는 지점이 덜 깔끔합니다.",
  "optical.split.cutNotPossible":
    "여기서는 에피소드를 시작할 수 없습니다. 디스크의 이 챕터에는 안전하게 자를 지점이 없습니다.",
  "optical.split.lastChapter": "사용할 마지막 챕터",
  "optical.split.useWhole": "타이틀 전체 사용",
  "optical.split.followMenu": "디스크 메뉴대로 나누기",
  "optical.split.unused": "사용하지 않는 챕터: {{chapters}}",
  "optical.split.parentNotOffered":
    "챕터로 나누었습니다. 에피소드는 아래 각 부분에 지정하세요.",
  "optical.split.cleared":
    "타이틀이 다르게 나뉘었거나 더 이상 목록에 없어 연결이 해제됨: {{episodes}}",
  "optical.split.noMenu":
    "나누지 않음: 디스크에 에피소드 시작 위치를 보여 주는 메뉴가 없습니다.",
  "optical.split.menuNotRead":
    "아직 나누지 않음: 디스크 메뉴를 읽지 않았습니다.",
  "optical.split.noChapterButtons":
    "나누지 않음: 디스크 메뉴에 이 타이틀의 챕터로 이동하는 버튼이 없습니다.",
  "optical.split.startsUnclear":
    "나누지 않음: 디스크 메뉴에서 각 에피소드가 시작되는 위치가 분명하지 않습니다.",
  "optical.split.separateTitles":
    "나누지 않음: 디스크에 에피소드가 각각 별도의 타이틀로 있습니다.",
  "optical.split.notSplittable": "이 타이틀은 챕터로 나눌 수 없습니다.",
  "optical.mapping.partOf": "{{title}}의 항목 {{number}}",
  "optical.mapping.playsParts": "{{count}}개 항목을 차례로 재생합니다",
  "optical.mapping.playAllNotOffered":
    "모두 재생: 디스크의 다른 타이틀을 차례로 재생하며 가져오지 않습니다.",
  "optical.mapping.possiblePlayAll":
    "목록의 타이틀 두 개를 이어서 재생합니다. 이 타이틀 또는 그 두 개 중 하나만 연결하세요.",
  "optical.mapping.menuButton": "{{title}}의 메뉴 버튼",
  "optical.mapping.chooseEpisodes": "{{title}}의 에피소드",
  "optical.mapping.chooseEpisodesPlaceholder": "에피소드 선택",
  "optical.mapping.playClip": "클립 재생",
  "optical.makemkvKey.title": "MakeMKV 등록 키",
  "optical.makemkvKey.help":
    "선택 사항. MakeMKV로 디스크를 읽고 자체 등록이 없는 모든 워커에 전송됩니다. 워커 자체의 등록이 우선합니다.",
  "optical.makemkvKey.label": "등록 키",
  "optical.makemkvKey.note":
    "암호화되어 저장됩니다. Scryer는 다시 표시하지 않습니다.",
  "optical.makemkvKey.set": "등록 키가 저장되어 있습니다.",
  "optical.makemkvKey.replace": "교체",
  "optical.makemkvKey.savedStatus": "MakeMKV 등록 키를 저장했습니다.",
  "optical.makemkvKey.removedStatus": "MakeMKV 등록 키를 제거했습니다.",
  "optical.registration.worker": "MakeMKV 등록: 워커 자체 등록",
  "optical.registration.scryer": "MakeMKV 등록: Scryer의 키",
  "optical.registration.unregistered": "MakeMKV 등록: 없음",
  "optical.registration.unsupported":
    "MakeMKV 등록: 워커에서만 설정 가능하며 Scryer의 키를 받지 않음",
  "optical.registration.unknown": "MakeMKV 등록: 출처 알 수 없음",
  "optical.registration.keyUnused":
    "MakeMKV가 워커 호스트에 이미 있는 등록을 사용합니다. 워커가 가진 키는 사용되지 않습니다.",
  "optical.registration.enter": "키 입력",
  "optical.keyFiles.title": "내 키 파일",
  "optical.keyFiles.help":
    "선택 사항. 추가한 키 파일은 디스크를 읽는 모든 워커에 워커가 이미 가진 키와 함께 전송됩니다.",
  "optical.keyFiles.never":
    "Scryer는 키를 다운로드하지 않습니다. 여기에 추가한 파일만 전송됩니다.",
  "optical.keyFiles.add": "키 파일 추가",
  "optical.keyFiles.empty":
    "추가된 키 파일이 없습니다. 워커는 이미 가진 키를 사용합니다.",
  "optical.keyFiles.added": "{{date}}에 추가됨",
  "optical.keyFiles.heldBy": "보유한 워커: {{count}}",
  "optical.keyFiles.unrecorded": "기록이 없는 키 파일",
  "optical.keyFiles.unrecordedHelp":
    "Scryer의 키 폴더에는 있지만 데이터베이스에는 없습니다. 예를 들어 이전 백업을 복원한 뒤에 생길 수 있습니다. 워커로 전송되지 않으며, 제거할 때까지 Scryer가 보관합니다.",
  "optical.keyFiles.addedStatus": "키 파일을 추가했습니다.",
  "optical.keyFiles.removedStatus": "키 파일을 제거했습니다.",
  "optical.keyFiles.uploading": "키 파일 업로드 중… {{percent}}%",
  "optical.workers.startedWithout":
    "이 워커는 디스크 읽기 없이 시작되어 여기서 켤 수 없습니다.",
  "optical.workers.readDiscs": "디스크 읽기",
  "optical.refusal.selectionLocked":
    "선택한 타이틀이 이미 복사 중이거나 라이브러리에 있어 선택을 더 이상 바꿀 수 없습니다.",
  "optical.refusal.selectionInvalid":
    "이 타이틀들은 함께 가져올 수 없습니다. 이 디스크에 있는 타이틀을 각각 한 번씩 선택하세요.",
  "optical.refusal.episodesRequired":
    "선택한 각 타이틀에 에피소드를 지정하거나 해당 타이틀을 제외하세요.",
  "optical.refusal.episodeChosenTwice":
    "이 타이틀에는 다른 타이틀에도 있는 에피소드가 있습니다. 각 에피소드는 한 타이틀에만 지정하세요.",
  "optical.refusal.episodeNotInTitle":
    "이 타이틀의 에피소드 중 시리즈의 에피소드가 아닌 것이 있습니다. 에피소드를 다시 선택하세요.",
  "optical.refusal.episodeSeasonsMixed":
    "이 타이틀의 에피소드가 서로 다른 시즌에 속해 있습니다. 한 타이틀에는 한 시즌의 에피소드만 지정합니다.",
  "optical.refusal.titlePlayAll":
    "이 타이틀은 선택한 다른 타이틀을 차례로 재생합니다. 이 타이틀을 제외하세요.",
  "optical.refusal.titleDuplicate":
    "이 타이틀은 선택한 다른 타이틀과 같은 내용을 재생합니다. 둘 중 하나를 선택하세요.",
  "optical.refusal.titleUnsupported":
    "Scryer는 이 타이틀을 복사할 수 없습니다. 디스크 리더가 내용을 파악하지 못했습니다. 이 타이틀을 제외하세요.",
  "optical.unsupportedCause.HOLDS_ON_STILL": "일부가 정지 화면에서 멈춥니다.",
  "optical.unsupportedCause.CLIP_TRACKS_DIFFER":
    "클립마다 비디오, 오디오, 자막 트랙이 서로 다릅니다.",
  "optical.unsupportedCause.CLIP_DESCRIPTION_UNUSABLE":
    "디스크에 있는 클립 정보 중 하나를 사용할 수 없었습니다.",
  "optical.unsupportedCause.CLIP_FORMATS_DIFFER":
    "클립마다 비디오 또는 오디오 형식이 서로 다릅니다.",
  "optical.unsupportedCause.CLIP_UNSUPPORTED":
    "클립 중 하나가 Scryer가 읽을 수 없는 형식입니다.",
  "optical.refusal.titleNavigationUnsupported":
    "디스크가 이 타이틀을 재생하는 방식을 Scryer가 따라갈 수 없어 내용을 알 수 없습니다.",
  "optical.refusal.titleStill": "이 타이틀은 정지 화면입니다.",
  "optical.refusal.titleRepeatsClip":
    "이 타이틀은 메뉴 뒤의 반복 영상처럼 디스크의 같은 부분을 두 번 이상 재생합니다.",
  "optical.refusal.titleDeleted":
    "이 타이틀이 배치되기 전에 라이브러리 타이틀이 삭제되었습니다.",
  "optical.refusal.importCancelled":
    "이 타이틀이 배치되기 전에 가져오기가 취소되었습니다.",
  "optical.refusal.titleNotRetryable":
    "파일 없이 끝난 타이틀이 없어 다시 시도할 것이 없습니다.",
  "optical.refusal.readNotAcceptable":
    "읽기에서 완전히 읽지 못한 파일을 기다리는 선택된 타이틀이 없어 승인할 읽기가 없습니다.",
  "optical.refusal.profileNotFound":
    "품질 프로필 또는 이 프로필이 사용하는 트랜스코딩 프로필이 더 이상 없습니다. 다른 품질 프로필을 선택하세요.",
  "optical.workers.title": "디스크 읽기",
  "optical.workers.help":
    "각 워커에서 Scryer가 디스크를 읽는지 여부와 각 워커에 있는 리더.",
  "optical.workers.empty": "디스크를 읽는 연결된 워커가 없습니다.",
  "optical.workers.unnamed": "이름 없는 워커",
  "optical.workers.builtIn": "내장",
  "optical.title.running": "복사 중",
  "optical.title.placed": "라이브러리에 있음",
  "optical.title.held": "보류됨",
  "optical.title.failed": "실패",
  "optical.title.cancelled": "취소됨",
  "optical.import.chosenTitles": "선택한 타이틀",
  "optical.import.titlesPlaced":
    "{{total}}개 중 {{placed}}개가 라이브러리에 있음",
  "optical.import.confirm": "선택 확인",
  "optical.import.retry": "다시 시도",
  "optical.import.retryAll": "모두 다시 시도",
  "optical.import.unreadableHeld":
    "이 타이틀의 일부를 읽지 못했을 수 있습니다: {{files}}. 이 읽기를 그대로 사용하거나 디스크를 닦은 뒤 다시 읽으세요.",
  "optical.import.readsDisagreeHeld":
    "디스크를 두 번 읽은 결과 데이터가 서로 달랐습니다: {{files}}. 첫 번째 사본을 그대로 사용하거나 디스크를 닦은 뒤 다시 읽으세요.",
  "optical.import.acceptRead": "이 읽기 사용",
  "optical.import.acceptReadAll": "모두에 이 읽기 사용",
  "optical.import.unlistedTitle": "디스크에 더 이상 없는 타이틀",
  "optical.refusal.driveReadError":
    "디스크의 일부를 읽지 못했습니다. 원인은 디스크(긁힘, 얼룩 또는 먼지)일 수도 있고 드라이브 자체일 수도 있습니다. 디스크를 중심에서 바깥쪽으로 부드럽게 닦은 뒤 다시 읽어 보세요. 또 멈추면 다른 드라이브를 사용해 보세요.",
  "optical.refusal.readHashMismatch":
    "읽은 내용의 일부가 디스크의 체크섬과 일치하지 않았습니다. 디스크를 다시 읽으면 대개 해결됩니다.",
  "optical.refusal.readsDisagree":
    "디스크를 두 번 읽은 결과 같은 파일의 데이터가 서로 달랐습니다.",
  "optical.refusal.readerAuthRefused":
    "드라이브가 리더의 디스크 잠금 해제를 허용하지 않았습니다. 다시 읽거나 아래에서 다른 리더를 선택하세요.",
  "optical.refusal.readerDriveUnresolved":
    "MakeMKV가 이 디스크가 든 드라이브를 확인하지 못해 아무것도 읽지 않았습니다. 다시 읽거나 아래에서 다른 리더를 선택하세요.",
  "optical.refusal.titleNotMapped":
    "MakeMKV가 이 타이틀을 단독으로 제공하지 않습니다.",
  "optical.refusal.titleTooLarge":
    "이 타이틀이 확보해 둔 공간보다 커서 전송되지 않았습니다. 다시 읽으세요.",
  "optical.refusal.titlesModeUnavailable":
    "워커의 MakeMKV는 개별 타이틀을 읽을 수 없습니다. 대신 Scryer가 디스크 전체를 읽습니다.",
  "optical.refusal.titleScanRequired":
    "먼저 MakeMKV로 디스크의 타이틀을 나열하세요.",
  "optical.refusal.titleScanTimedOut":
    "MakeMKV가 디스크의 타이틀을 나열하는 데 너무 오래 걸렸습니다. 대신 Scryer가 디스크 전체를 읽습니다.",
  "optical.refusal.titleNotOffered":
    "선택한 타이틀 중 단독으로 읽을 수 없는 것이 있습니다. 다른 타이틀을 선택하세요.",
  "optical.refusal.titleNotListed": "MakeMKV 목록에 이 타이틀이 없습니다.",
  "optical.refusal.titleClipNotOffered":
    "MakeMKV는 이것을 더 긴 타이틀의 일부로만 제공합니다.",
  "optical.refusal.titleListedMoreThanOnce":
    "MakeMKV 목록에 이 타이틀일 수 있는 항목이 둘 이상 있습니다.",
  "optical.refusal.titleClipsDiffer":
    "MakeMKV의 이 타이틀은 다른 비디오 파일을 재생합니다.",
  "optical.refusal.titleUndescribed":
    "MakeMKV가 이 타이틀에 대해 제공하는 정보가 너무 적어 단독으로 읽을 수 없습니다.",
  "optical.refusal.pieceRangeInvalid": "이 챕터는 이 타이틀에 없습니다.",
  "optical.refusal.piecesOverlap":
    "선택한 타이틀의 두 부분에 같은 챕터가 있습니다. 각 챕터는 한 부분에만 들어갈 수 있습니다.",
  "optical.refusal.pieceMultiAngle":
    "이 타이틀에는 카메라 앵글이 여러 개 있어 나눌 수 없습니다.",
  "optical.refusal.pieceCutInsideClip":
    "이 챕터 중 하나에는 디스크에서 안전하게 자를 지점이 없습니다. 다른 챕터에서 에피소드를 시작하세요.",
  "optical.refusal.pieceStartUnclear":
    "Scryer가 이 챕터 중 하나가 디스크의 어디에서 시작되는지 알 수 없습니다. 다른 챕터를 선택하세요.",
  "optical.refusal.titlePartOfClip":
    "이 타이틀은 비디오 파일의 일부만 재생하며, MakeMKV는 그 부분만 읽을 수 없습니다.",
  "optical.refusal.titleReadError":
    "이 타이틀을 디스크에서 읽지 못했습니다. 디스크를 닦은 다음 다시 읽으세요.",
  "optical.refusal.titleHashMismatch":
    "이 타이틀이 워커가 읽은 그대로 도착하지 않았습니다. 다시 읽으세요.",
  "optical.refusal.titleReadFailed":
    "MakeMKV가 이 타이틀로 파일을 만들지 못했습니다. 다시 읽으세요.",
  "optical.refusal.titleNotRead":
    "이 타이틀을 읽지 않았습니다. 디스크를 다시 넣고 다시 읽으세요.",
  "optical.refusal.workerCopyGone":
    "워커에 이 디스크의 사본이 더 이상 없습니다. 디스크를 다시 넣고 다시 읽으세요.",
  "optical.refusal.workerCopyDamaged":
    "워커에 있는 이 디스크의 사본이 손상되었습니다. 디스크를 다시 넣고 다시 읽으세요.",
  "optical.read.stoppedTitle": "읽기가 끝나기 전에 멈췄습니다",
  "optical.read.stoppedUnknown":
    "Scryer가 알 수 없는 이유로 읽기가 멈췄습니다.",
  "optical.read.nothingLost":
    "잃은 것은 없습니다. 디스크와 선택 내용은 그대로이며 읽기를 다시 시작할 수 있습니다.",
  "optical.read.earlierKept":
    "이전 읽기는 모든 파일과 함께 그대로 보관됩니다. 아래 타이틀에 계속 사용하거나 디스크를 다시 읽을 수 있습니다.",
  "optical.read.triedHeading": "시도한 리더",
  "optical.read.triedFinished": "완료",
  "optical.read.triedSame": "위의 이유로 멈췄습니다",
  "optical.read.workerSaid": "워커가 보낸 메시지",
  "optical.cause.driveCheck":
    "읽기를 시작하기 전에 드라이브를 확인하지 못했습니다.",
  "optical.cause.navigation": "디스크의 탐색 파일을 읽지 못했습니다.",
  "optical.cause.menuClips":
    "워커가 디스크 메뉴를 그리는 데 쓰는 파일을 가져오지 못했습니다.",
  "optical.cause.scratchRoom":
    "워커에 디스크를 복사할 여유 공간이 부족했습니다.",
  "optical.cause.rereadRoom":
    "워커에 보관 중인 파일과 함께 디스크를 다시 복사할 여유 공간이 부족했습니다.",
  "optical.cause.scratchFolder": "워커가 작업 폴더를 준비하지 못했습니다.",
  "optical.cause.notStarted":
    "이 리더는 이 디스크에 사용할 수 없어 시작되지 않았습니다.",
  "optical.cause.output": "워커가 리더의 보고 내용을 이해하지 못했습니다.",
  "optical.cause.message": "리더가 자체 메시지를 내고 중지되었습니다.",
  "optical.cause.error": "리더가 오류를 보고했습니다.",
  "optical.cause.exited": "리더가 오류와 함께 종료되었습니다.",
  "optical.cause.killed": "워커의 시스템이 리더를 종료했습니다.",
  "optical.cause.noEnd": "리더가 결과를 알리지 않고 중지되었습니다.",
  "optical.cause.noTree":
    "리더가 끝났지만 사용할 수 있는 디스크 사본이 없습니다.",
  "optical.cause.imageNotUnpacked":
    "워커가 리더가 만든 디스크 사본의 압축을 풀지 못했습니다.",
  "optical.cause.dvdNotOpened": "libdvdcss가 이 디스크를 열지 못했습니다.",
  "optical.cause.dvdKeyNotFound":
    "libdvdcss가 이 디스크 영상의 키를 찾지 못했습니다.",
  "optical.cause.dvdStillScrambled":
    "libdvdcss가 읽은 영상의 일부가 여전히 암호화되어 있었습니다.",
  "optical.cause.dvdKeyWrong":
    "libdvdcss가 찾은 키가 이 디스크의 영상과 맞지 않습니다.",
  "optical.cause.dvdNotPlaced":
    "디스크에 모든 영상의 위치가 나와 있지 않아 libdvdcss가 읽지 못했습니다.",
  "optical.cause.dvdSectorNotRead":
    "libdvdcss가 이 디스크 영상의 일부를 읽지 못했습니다.",
  "optical.cause.dvdChecksFailed":
    "libdvdcss가 디스크를 읽었지만 영상이 검사를 통과하지 못해 아무것도 전송되지 않았습니다.",
  "optical.cause.scanTimedOut":
    "디스크의 타이틀 목록을 만드는 데 너무 오래 걸렸습니다.",
  "optical.cause.scanTooLarge":
    "MakeMKV의 디스크 타이틀 목록이 너무 크거나 불완전했습니다.",
  "optical.cause.fileNotReported":
    "리더가 디스크의 파일 하나를 복사했다고 보고하지 않았습니다.",
  "optical.cause.fileIncomplete": "리더가 파일의 일부만 복사했습니다.",
  "optical.cause.fileMissing": "리더의 사본에 파일이 하나 없습니다.",
  "optical.cause.fileAmbiguous":
    "워커가 복사된 파일 중 어느 것이 필요한 파일인지 구별하지 못했습니다.",
  "optical.cause.fileLength": "복사된 파일의 크기가 올바르지 않습니다.",
  "optical.cause.fileUnopened": "워커가 복사된 파일을 열지 못했습니다.",
  "optical.cause.folder": "워커가 리더의 사본에서 파일을 찾아볼 수 없었습니다.",
  "optical.cause.upload": "워커에서 Scryer로 파일을 보내지 못했습니다.",
  "optical.cause.fileKept":
    "워커가 이미 보낸 파일의 자체 사본을 제거하지 못했습니다.",
  "optical.cause.keptInUse":
    "워커가 이 읽기의 이전 시도에서 보관한 파일을 아직 사용하고 있었습니다.",
  "optical.cause.damaged": "일부 파일에 리더가 읽지 못한 부분이 있습니다.",
  "optical.cause.unvouched":
    "모든 파일을 복사했지만 리더가 올바른지 확인할 수 없습니다.",
  "optical.cause.readsDisagree":
    "디스크를 두 번 읽은 결과 일부 파일의 데이터가 서로 달랐습니다.",
  "optical.cause.notHeld": "읽고 있던 디스크가 더 이상 드라이브에 없었습니다.",
  "optical.cause.titleNotSent": "선택한 타이틀 중 일부가 복사되지 않았습니다.",
  "optical.cause.titleNotMapped":
    "MakeMKV에 이 타이틀과 일치하는 단일 타이틀이 없습니다.",
  "optical.cause.titleTooLarge": "타이틀이 확보해 둔 공간보다 큽니다.",
  "optical.cause.titleNoFile":
    "MakeMKV가 이 타이틀의 파일을 만들지 않았습니다.",
  "optical.upload.refused": "Scryer가 파일을 거부했습니다.",
  "optical.upload.busy": "Scryer가 너무 바빠서 파일을 받지 못했습니다.",
  "optical.upload.timedOut": "Scryer가 제시간에 응답하지 않았습니다.",
  "optical.upload.connection": "Scryer에 연결하지 못했습니다.",
  "optical.upload.sourceUnreadable": "워커가 보내던 파일을 읽지 못했습니다.",
  "optical.upload.sourceDamaged":
    "워커가 보내려고 보관한 파일이 디스크에서 읽은 뒤에 변경되었습니다.",
  "optical.upload.storeFull": "Scryer의 트랜스코딩 임시 폴더가 가득 찼습니다.",
  "optical.upload.storeFailed":
    "Scryer가 트랜스코딩 임시 폴더에 쓰지 못했습니다.",
  "optical.upload.chunkMismatch":
    "파일의 일부가 보낸 내용과 다르게 도착했습니다.",
  "optical.upload.incomplete": "파일의 일부가 도착하지 않았습니다.",
  "optical.upload.stopped": "워커가 전송을 중지했습니다.",
  "optical.upload.workerFailed": "워커에서 내부 오류가 발생했습니다.",
  "optical.fact.file": "파일: {{file}}",
  "optical.fact.affected": "해당: {{total}}개 중 {{count}}개",
  "optical.fact.files": "해당 파일 수: {{count}}",
  "optical.fact.read": "디스크에서 읽음: {{total}} 중 {{read}}",
  "optical.fact.expected": "예상: {{size}}",
  "optical.fact.found": "실제: {{size}}",
  "optical.fact.needed": "필요: {{size}}",
  "optical.fact.free": "여유: {{size}}",
  "optical.fact.code": "코드: {{code}}",
  "optical.read.gotAsFar":
    "읽기가 멈췄을 때 {{total}} 중 {{received}}이(가) Scryer에 도착했습니다.",
  "optical.read.readerLabel": "다음 읽기에 사용할 리더",
  "optical.read.readerAutomatic": "자동",
  "optical.read.readerAutomaticHelp":
    "DVD는 libdvdcss를 먼저 사용합니다. 그다음 MakeMKV가 등록되어 있으면 MakeMKV, 이어서 FreeMKV.",
  "optical.read.readerAlone": "이 리더만 사용하며 전환하지 않습니다.",
  "optical.read.again": "다시 읽기",
  "optical.attempt.of": "시도 {{attempt}}/{{most}}",
  "optical.attempt.filesKept":
    "완료되어 보관 중인 파일: {{finished}}/{{total}}",
  "optical.attempt.nextAt": "다음 시도: {{time}}",
  "optical.attempt.paused":
    "모든 시도가 실패했습니다. 완료된 파일은 보관됩니다. 다시 시도하여 이어서 진행하거나 가져오기를 취소하세요.",
  "optical.attempt.lastFailure": "마지막 실패: {{reason}}",
  "optical.read.hashesUnverified":
    "이번 읽기에서는 디스크의 체크섬을 확인할 수 없어 파일을 확인 없이 읽었습니다.",
  "optical.disc.removable": "디스크를 꺼낼 수 있습니다.",
  "optical.disc.ejected": "디스크가 배출되었으며 꺼낼 수 있습니다.",
  "optical.disc.ejectFailed":
    "디스크가 배출되지 않았습니다: {{reason}} 직접 꺼낼 수 있습니다.",
  "optical.import.cancelDescription":
    "가져오기와 이를 위해 디스크에서 읽은 모든 내용이 버려집니다. 이미 라이브러리에 배치된 타이틀은 그대로 유지됩니다.",
  "optical.import.keepImport": "가져오기 유지",
  "optical.refusal.readUnvouched":
    "리더가 문제를 보고하지 않고 끝났지만 이 타이틀을 전부 읽었는지 확인할 수 없습니다.",
  "optical.refusal.existingFilesUnanswered":
    "선택한 에피소드 또는 영화에 이미 파일이 있습니다. 교체할지 지정하세요.",
  "optical.refusal.existingFileKept":
    "라이브러리에 이 타이틀의 파일이 이미 있으며 유지하도록 답했습니다.",
  "optical.refusal.dolbyVisionLost":
    "이 품질 프로필을 쓰면 선택한 타이틀의 Dolby Vision이 사라집니다. 비디오를 그대로 복사하는 품질 프로필을 선택하거나 타이틀을 제외하세요.",
  "optical.refusal.profileNotEncodable":
    "이 품질 프로필로 인코딩할 수 있는 연결된 워커가 없습니다. 가능한 워커를 연결하거나 다른 프로필을 선택하세요.",
  "optical.refusal.titleFailed":
    "이 타이틀이 실패했지만 Scryer에 원인이 기록되지 않았습니다. 다시 시도하세요.",
  "optical.status.titleHeld": "확인이 필요한 타이틀이 있음",
  "optical.refusal.readNotDescrambled":
    "이 디스크에서 읽은 내용의 일부가 아직 암호화되어 있어 재생되지 않습니다. 디스크를 닦고 다시 읽으세요.",
  "optical.refusal.readIncompleteTitle":
    "이 디스크에서 읽은 내용이 이 타이틀이 끝나기 전에 끊깁니다. 디스크를 닦고 다시 읽으세요.",
  "optical.import.notDescrambledHeld":
    "이 타이틀의 일부가 아직 암호화되어 있어 재생되지 않습니다: {{files}}. 디스크를 닦고 다시 읽거나 이 읽기를 그대로 사용하세요.",
  "optical.import.incompleteHeld":
    "이 읽기는 이 타이틀이 끝나기 전에 끊깁니다: {{files}}. 디스크를 닦고 다시 읽거나 이 읽기를 그대로 사용하세요.",
  "optical.evidence.vouched": "확인됨: 이 타이틀을 모두 읽었습니다.",
  "optical.evidence.damaged": "확인됨: 이 타이틀의 일부가 손상되었습니다.",
  "optical.evidence.notDescrambled":
    "확인됨: 이 타이틀의 일부가 아직 암호화되어 있습니다.",
  "optical.evidence.incomplete": "확인됨: 이 타이틀의 끝부분이 없습니다.",
  "optical.evidence.inconclusive":
    "확인했지만 이 타이틀을 모두 읽었는지는 확실하지 않습니다.",
  "optical.evidence.badAt":
    "{{size}}가 불량이며, 첫 위치는 {{file}}의 섹터 {{sector}}입니다.",
  "optical.import.unvouchedHeld":
    "리더가 문제를 보고하지 않았지만 이 타이틀을 전부 읽었는지 확인할 수 없습니다: {{files}}. 이 읽기를 그대로 사용하거나 디스크를 다시 읽으세요.",
  "optical.start.series": "디스크를 읽고 타이틀 가져오기 ({{count}})",
  "optical.start.film": "디스크를 읽고 영화 가져오기",
  "optical.start.planTitles": "선택한 타이틀만 읽음 ({{count}})",
  "optical.start.planDisc": "디스크 전체를 읽음",
  "optical.start.planSize": "약 {{size}}",
  "optical.start.planRemux": "Remux로 유지",
  "optical.start.planRemuxSize": "약 {{size}}의 Remux로 유지",
  "optical.start.planTranscode": "트랜스코딩",
  "optical.start.cannot": "이 가져오기는 아직 시작할 수 없습니다. {{reason}}",
  "optical.start.profileNotEncodable":
    '트랜스코딩 프로필 "{{profile}}"은(는) {{format}}(으)로 인코딩하는데, 이를 할 수 있는 연결된 워커가 없습니다. 가능한 워커를 연결하거나 다른 품질 프로필을 선택하세요.',
  "optical.start.paused":
    "트랜스코딩이 일시 중지되었습니다. 디스크는 읽을 수 있지만 타이틀은 트랜스코딩이 재개될 때까지 기다립니다.",
  "optical.start.scheduleOpens":
    "이 워커의 트랜스코딩 일정은 {{time}}에 열립니다. 디스크는 지금 읽을 수 있으며 타이틀은 그때부터 인코딩됩니다.",
  "optical.start.scheduleNever":
    "이 워커의 트랜스코딩 일정에 인코딩이 허용되는 시간이 없습니다. 디스크는 읽을 수 있지만 타이틀은 일정이 바뀔 때까지 기다립니다.",
  "optical.answers.heading": "이 가져오기에 대한 질문",
  "optical.answers.profileOfTitle": "타이틀 자체 프로필",
  "optical.answers.dolbyVision":
    "이 품질 프로필을 쓰면 다음 타이틀의 Dolby Vision이 사라집니다: {{titles}}. 비디오를 그대로 복사하는 프로필을 선택하거나 이 타이틀들을 제외하세요.",
  "optical.answers.unvouched": "리더가 문제를 보고하지 않으면 읽기 사용",
  "optical.answers.unvouchedHelp":
    "일부 리더는 모든 파일을 전부 읽었는지 확인할 수 없습니다. 손상이 보고된 타이틀은 여전히 사용자의 확인을 기다립니다.",
  "optical.answers.existing": "라이브러리에 이미 파일이 있음: {{titles}}",
  "optical.answers.replace": "기존 파일 교체",
  "optical.answers.replaceHelp":
    "모든 업그레이드와 마찬가지로 새 파일이 자리를 잡은 뒤에만 이전 파일이 제거됩니다.",
  "optical.answers.keep": "기존 파일 유지",
  "optical.answers.keepHelp":
    "이 답을 바꾸지 않으면 디스크의 타이틀을 가져오지 않습니다.",
  "optical.answers.given": "내 답변",
  "optical.answers.unvouchedHeld":
    "리더가 전부 읽었는지 확인할 수 없는 타이틀은 사용자의 확인을 기다립니다.",
  "optical.answers.unvouchedUsed":
    "리더가 문제를 보고하지 않으면 그 읽기를 사용합니다.",
  "optical.answers.unvouchedUsedBy":
    "리더가 문제를 보고하지 않으면 그 읽기를 사용합니다. 승인: {{name}}, {{time}}.",
  "optical.answers.existingReplaced": "기존 파일을 교체합니다.",
  "optical.answers.existingKept": "기존 파일을 유지합니다.",
  "optical.answers.nothingAsked": "이 가져오기에는 답변이 필요하지 않았습니다.",
  "optical.answers.save": "답변 저장",
  "optical.mapping.change": "변경",
  "optical.mapping.details": "{{title}} 세부 정보",
  "optical.mapping.remove": "{{title}} 제거",
  "optical.mapping.removed": "제거됨",
  "optical.mapping.restore": "{{title}} 다시 추가",
  "optical.mapping.notImported": "가져오지 않음",
  "optical.assign.playAll":
    "이 버튼은 모든 에피소드를 차례로 재생하므로 에피소드 하나에 연결할 수 없습니다. 에피소드 자체의 버튼을 클릭하세요.",
  "optical.assign.listing": "{{title}}을(를) 목록에 추가하는 중…",
  "optical.assign.notImportable":
    "{{title}}은(는) 가져올 수 없어 아무것도 연결하지 않았습니다.",
  "optical.assign.buttonHolds": "{{action}}; {{episodes}} 포함",
  "optical.suggestions.otherTitle":
    "TheDiscDB가 이 디스크를 알고 있지만 이 시리즈로는 아니므로 제안이 없습니다.",
  "optical.suggestions.filled": "Scryer가 채움",
  "networkShares.title": "네트워크 공유",
  "networkShares.help": "Scryer가 NAS나 다른 컴퓨터의 공유에 직접 연결합니다.",
  "networkShares.empty": "아직 네트워크 공유가 없습니다.",
  "networkShares.share": "공유",
  "networkShares.passwordKeep": "현재 비밀번호를 유지하려면 비워 두세요",
  "networkShares.domain": "도메인(선택 사항)",
  "networkShares.requireEncryption": "암호화된 연결 필수",
  "networkShares.add": "공유 추가",
  "networkShares.changeAccount": "계정 변경",
  "networkShares.checking": "확인 중…",
  "networkShares.space": "{{total}} 중 {{available}} 사용 가능",
  "networkShares.protectionEncrypted": "암호화된 연결",
  "networkShares.protectionSigned": "서명된 연결, 암호화되지 않음",
  "networkShares.protectionUnprotected": "보호되지 않은 연결",
  "networkShares.failed": "네트워크 공유 요청에 실패했습니다.",
  "networkShares.noSharesFound": "서버가 이 계정에 제공하는 공유가 없습니다.",
  "error.reason.NETWORK_SHARE_HOST_INVALID":
    "서버는 호스트 이름 또는 IP 주소여야 합니다.",
  "error.reason.NETWORK_SHARE_NAME_INVALID":
    "슬래시 없이 공유 이름 하나를 입력하세요.",
  "error.reason.NETWORK_SHARE_PORT_INVALID":
    "포트는 1에서 65535 사이여야 합니다.",
  "error.reason.NETWORK_SHARE_ACCOUNT_INVALID":
    "사용자 이름, 비밀번호 또는 도메인이 너무 깁니다.",
  "error.reason.NETWORK_SHARE_ALREADY_ADDED": "이 공유는 이미 추가되었습니다.",
  "error.reason.NETWORK_SHARE_LIMIT": "네트워크 공유를 더 추가할 수 없습니다.",
  "error.reason.NETWORK_SHARE_NOT_FOUND":
    "이 네트워크 공유는 더 이상 존재하지 않습니다.",
  "error.reason.NETWORK_SHARE_IN_USE":
    "라이브러리 폴더 또는 휴지통이 이 공유에 있습니다.",
  "error.reason.NETWORK_SHARE_HOST_NOT_FOUND": "서버 이름을 찾을 수 없습니다.",
  "error.reason.NETWORK_SHARE_UNREACHABLE": "서버에 연결할 수 없습니다.",
  "error.reason.NETWORK_SHARE_CONNECTION_REFUSED":
    "서버가 연결을 거부했습니다.",
  "error.reason.NETWORK_SHARE_TIMED_OUT": "서버가 제때 응답하지 않았습니다.",
  "error.reason.NETWORK_SHARE_CONNECTION_LOST": "서버와의 연결이 끊어졌습니다.",
  "error.reason.NETWORK_SHARE_SIGN_IN_REFUSED":
    "서버가 사용자 이름 또는 비밀번호를 거부했습니다.",
  "error.reason.NETWORK_SHARE_GUEST_ONLY":
    "서버가 이 계정을 게스트로 로그인시켰습니다.",
  "error.reason.NETWORK_SHARE_SESSION_REFUSED":
    "서버가 이 계정의 세션을 거부했습니다.",
  "error.reason.NETWORK_SHARE_ENCRYPTION_UNAVAILABLE":
    "서버가 연결을 암호화할 수 없습니다.",
  "error.reason.NETWORK_SHARE_ENCRYPTION_REQUIRED":
    "서버가 암호화를 요구하며, 이를 위해 사용자 이름과 비밀번호가 필요합니다.",
  "error.reason.NETWORK_SHARE_SHARE_NOT_FOUND":
    "서버에 해당 이름의 공유가 없습니다.",
  "error.reason.NETWORK_SHARE_ACCESS_DENIED":
    "이 계정은 공유를 열 수 없습니다.",
  "error.reason.NETWORK_SHARE_BAD_ANSWER":
    "서버의 응답을 읽거나 신뢰할 수 없습니다.",
  "error.reason.NETWORK_SHARE_NOT_BUILT_IN":
    "이 Scryer 빌드는 네트워크 공유에 연결할 수 없습니다.",
  "error.reason.NETWORK_SHARE_MEDIA_INSPECTION_UNSUPPORTED":
    "디스크 이미지와 미디어 진단은 네트워크 공유에서 읽을 수 없습니다.",
  "error.reason.NETWORK_SHARE_FAILED": "공유를 사용할 수 없습니다.",
  "networkShares.stepServer": "서버",
  "networkShares.stepAccount": "계정",
  "networkShares.chooseServer": "서버 선택",
  "networkShares.searchAgain": "다시 검색",
  "networkShares.searching": "네트워크에서 파일 서버를 찾는 중…",
  "networkShares.searchFailed": "네트워크를 검색할 수 없습니다.",
  "networkShares.noServersFound": "응답한 파일 서버가 없습니다.",
  "networkShares.unnamedServer": "이름 없는 서버",
  "networkShares.foundNote":
    "이 서버들이 네트워크에서 응답했습니다. Scryer는 선택한 서버에만 연결합니다.",
  "networkShares.typeAddress": "서버 이름 또는 주소 입력",
  "networkShares.connect": "연결",
  "networkShares.connecting": "연결 중…",
  "networkShares.addressUnreadable": "서버를 가리키지 않습니다.",
  "networkShares.signInTo": "{{server}}에 로그인",
  "networkShares.guest": "게스트",
  "networkShares.chooseShare": "{{server}}의 공유 선택",
  "networkShares.connectedAsGuest": "게스트로 연결되었습니다.",
  "networkShares.connectedAs": "{{username}}(으)로 연결되었습니다.",
  "networkShares.useAccount": "계정 사용",
  "networkShares.typeShare": "공유 이름 입력",
  "tvApp.comingUp": "공개 예정",
  "tvApp.recentlyFinished": "최근 종료됨",
  "tvApp.recentSearches": "최근 검색",
  "tvApp.removeRecentSearch": "최근 검색에서 “{{text}}” 제거",
  "tvApp.downloadNoTitle":
    "“{{name}}”은(는) 라이브러리의 타이틀에 연결되어 있지 않습니다",
  "tvApp.moreOptions": "옵션 더 보기",
  "tvApp.phoneSetup": "휴대폰이나 컴퓨터에서 설정",
  "tvApp.phoneSetupNote": "키보드로 Scryer의 모든 기능을 사용합니다",
  "tvApp.phoneShareNote": "주소와 비밀번호를 그곳에서 입력하세요",
  "tvApp.serverNote": "주소, 버전, 파일 접근 권한, 서버 중지",
  "tvApp.openFullAppHere": "여기서 전체 앱 열기",
  "tvApp.openFullAppNote": "리모컨이 아닌 마우스나 터치용입니다",
  "tvApp.shareAdded": "{{share}} 추가됨",
  "tvApp.shareRemoved": "{{share}} 제거됨",
  "tvApp.shareRemoveNote":
    "제거하면 Scryer가 이 공유를 더 이상 사용하지 않고 계정 정보를 지웁니다. 파일은 삭제되지 않습니다.",
  "tvApp.more": "더 보기",
  "tvApp.refreshTitle": "이 타이틀 새로고침",
  "tvApp.refreshStarted": "{{title}} 새로고침 중",
  "tvApp.searchEpisode": "이 에피소드 검색",
  "tvApp.emptyHomeNote": "휴대폰이나 컴퓨터에서 타이틀을 추가하세요.",
  "tvSetup.lookTitle": "모양 선택",
  "tvSetup.lookBody":
    "OK를 누르면 모양이 적용되어 바로 볼 수 있습니다. 설정에서 언제든지 바꿀 수 있습니다.",
  "tvSetup.privacySrrdbShort": "파일 이름 복구",
  "tvSetup.privacyDiscdbShort": "블루레이 타이틀 조회",
  "tvApp.shareRemoveAsk": "{{share}}을(를) 제거할까요?",
  "validation.wholeNumberRange":
    "{{min}}에서 {{max}} 사이의 정수를 입력하세요.",
  "validation.fieldRequired": "{{field}} 항목은 필수입니다.",
  "error.reason.OIDC_ISSUER_INVALID":
    "발급자를 사용자 이름, 쿼리, 프래그먼트가 없는 전체 https:// 주소로 입력하세요.",
  "error.reason.OAUTH_CLIENT_ID_INVALID":
    "클라이언트 ID가 비어 있거나 너무 깁니다.",
  "error.reason.OAUTH_CLIENT_SECRET_INVALID":
    "클라이언트 시크릿이 올바르지 않습니다.",
  "error.reason.OAUTH_ENDPOINT_INVALID":
    "공급자가 알려 준 주소를 Scryer가 사용할 수 없습니다. 주소는 https://로 시작해야 합니다.",
  "error.reason.OAUTH_CA_CERTIFICATE_INVALID":
    "공급자의 CA 인증서를 읽을 수 없습니다.",
  "error.reason.OAUTH_PROVIDER_UNREACHABLE":
    "공급자에 연결할 수 없습니다. 주소와 실행 여부를 확인하세요.",
  "error.reason.OAUTH_PROVIDER_TIMEOUT":
    "공급자가 제시간에 응답하지 않았습니다.",
  "error.reason.OAUTH_PROVIDER_TLS":
    "공급자의 인증서가 거부되었습니다. 사설 CA를 사용하는 경우 해당 인증서를 추가하세요.",
  "error.reason.OAUTH_PROVIDER_ADDRESS_REFUSED":
    "공급자가 사설 주소에 있으며, 여기서는 허용되지 않습니다.",
  "error.reason.OAUTH_PROVIDER_UNAVAILABLE":
    "공급자에 대한 마지막 요청이 방금 실패했습니다. 잠시 후 다시 시도하세요.",
  "error.reason.OAUTH_PROVIDER_HTTP_STATUS":
    "공급자가 오류로 응답했습니다. 주소를 확인하세요.",
  "error.reason.OAUTH_RESPONSE_TOO_LARGE": "공급자의 응답이 너무 큽니다.",
  "error.reason.OAUTH_RESPONSE_MALFORMED":
    "공급자의 응답을 읽을 수 없습니다. 주소를 확인하세요.",
  "error.reason.OIDC_DISCOVERY_INVALID":
    "공급자의 디스커버리 문서가 불완전하거나 올바르지 않습니다.",
  "error.reason.OIDC_DISCOVERY_ISSUER_MISMATCH":
    "공급자가 다른 발급자 URL을 사용합니다. 공급자가 알려 준 그대로 발급자를 입력하세요.",
  "error.reason.OIDC_DISCOVERY_UNSUPPORTED":
    "Scryer 로그인에 필요한 기능을 공급자가 지원하지 않습니다.",
  "error.reason.OIDC_JWKS_INVALID":
    "공급자에 Scryer가 사용할 수 있는 서명 키가 없습니다.",
  "sso.issuerChangeAction": "발급자 변경",
  "networkShares.removeTitle": "{{name}}을(를) 제거할까요?",
  "networkShares.removeDescription":
    "Scryer가 이 공유와의 연결을 끊고 계정 정보를 삭제합니다. 공유에 있는 파일은 그대로 유지됩니다.",
  "settings.overlays.contentRatingValuesHelp":
    "해당 국가가 표기하는 그대로의 등급을 쉼표로 구분해 입력합니다(예: PG-13, TV-14). 모든 값에 표시하려면 표시 조건을 비워 두세요. 숨김이 우선합니다.",
  "settings.weaverLinkAfterSaving":
    "API 키를 비워 두고 저장한 뒤 키 없이 Weaver에 연결할 수 있습니다.",
};

export default ko;

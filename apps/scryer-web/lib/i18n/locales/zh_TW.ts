import type { LocaleDictionary } from "../types";

const zh_TW: LocaleDictionary = {
  "settings.defaultMonitorType": "新作品的預設監控方式",
  "settings.defaultMonitorTypeHelp":
    "新增或請求作品時的初始選項。現有作品與清單訂閱不受影響。",
  "settings.libraryDefaultTitleTags": "新作品的標籤",
  "settings.libraryDefaultTitleTagsHelp":
    "會加到每個新增至此媒體庫的作品，無論是手動新增、從清單新增或核准請求新增。由媒體庫掃描找到的作品及已在此處的作品不受影響。",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "不支援此 Prowlarr 版本。請將 Prowlarr 升級至 2.0 或更新版本。",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND": "找不到 Proxy 設定。",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "下載用戶端已指派 Proxy，但 Proxy 儲存庫未連接。",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "找不到復原搜尋工作。",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "發行下載 URL 無效。",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED": "不支援的發行旗標。",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "發行名稱與來源為必填，且長度必須有上限。",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "所選的用戶端需要發行協定。",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE": "發行大小不得為負數。",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "發行 URL 或旗標清單超過輸入上限。",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "發行 URL 必須使用 HTTP、HTTPS 或有效的 magnet。",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED": "需要替換密碼。",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID": "解析出的 NZB 位元組無效。",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "找不到路由指定的下載用戶端。",
  "error.reason.ACQUISITION_INFINIDYSK_API_KEY_REQUIRED":
    "InfiniDysk 需要 API 金鑰。",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd 需要 API 金鑰或使用者名稱／密碼。",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "找不到此待尋項目。請重新整理頁面。",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED": "搜尋執行者已停用。",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "搜尋執行者已不存在。",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE": "搜尋執行者無法使用。",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID": "已儲存的搜尋媒體類型無效。",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED": "需要搜尋媒體類型。",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED": "不支援的搜尋媒體類型。",
  "error.reason.ACQUISITION_SEARCH_RUNNING": "已有取得搜尋正在執行。",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "不支援的已儲存搜尋版本。",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID": "季與集必須包含數值。",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED": "季與集為必填。",
  "error.reason.ACQUISITION_SEASON_INVALID": "季必須是整數。",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "整季包搜尋對象沒有可搜尋的作品名稱或外部 ID。",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID": "季值無效。",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "已有同名的做種設定檔。",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND": "找不到做種設定檔。",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "所選的媒體庫無法使用，或與此端點不相容。",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "所選的季已不符合此作品。請重新整理作品後再試一次。",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "影集電影搜尋對象沒有可搜尋的名稱。",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE": "內容超過暫存大小上限。",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "此作品正在移動中。移動完成後即可搜尋。",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "找不到作品。",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "找不到所選的作品。",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "作品沒有名稱或外部 ID。",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "指派的傳輸 Proxy 設定無效。",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND": "找不到待尋項目。",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID": "已儲存的待尋類型無效。",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Weaver 工作身分無效。",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID": "Weaver 工作 ID 無效。",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "此 Weaver 版本過舊，無法用於 Torrent。請更新 Weaver 以用於 Torrent。",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "API 金鑰僅限可管理系統設定的使用者使用。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "開發用 API 金鑰宣告必須具有唯一的查詢 ID。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "開發用 API 金鑰宣告無效。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "開發用 API 金鑰查詢 ID 與使用者管理的金鑰衝突。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "開發用 API 金鑰查詢 ID 的密鑰不同。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "開發用 API 金鑰的擁有者不存在。",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "由環境變數建立的 API 金鑰由 SCRYER_DEV_API_KEYS 管理。",
  "error.reason.API_KEY_EXPIRED_REVOKED": "API 金鑰已過期或已撤銷。",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "API 金鑰標籤不得包含控制字元。",
  "error.reason.API_KEY_LABEL_REQUIRED": "API 金鑰標籤為必填。",
  "error.reason.API_KEY_LABEL_TOO_LONG": "API 金鑰標籤不得超過 120 個字元。",
  "error.reason.API_KEY_OWNER_DISABLED": "API 金鑰擁有者已停用。",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS": "API 金鑰擁有者已不存在。",
  "error.reason.API_KEY_VALUE_INVALID": "API 金鑰無效。",
  "error.reason.API_KEY_PERMISSION_NOT_HELD":
    "只能為 API 金鑰授予您擁有的許可權。",
  "error.reason.API_KEY_PERMISSION_NOT_OFFERED":
    "API 金鑰不能管理使用者或許可權。",
  "error.reason.API_KEY_LIBRARY_NOT_FOUND": "為此 API 金鑰選擇的媒體庫不存在。",
  "error.reason.API_KEY_NOT_FOUND": "您沒有使用此 ID 的有效 API 金鑰。",
  "error.reason.API_KEY_OUTSIDE_KEY_PERMISSIONS":
    "此 API 金鑰未獲授權執行此操作。",
  "apiKeys.permissions.selectEverything": "全部授予",
  "apiKeys.permissions.description":
    "金鑰只能執行此處授予且您本人也有權執行的操作。金鑰永遠不能管理使用者或許可權。",
  "apiKeys.permissions.mcpAccess": "允許 MCP",
  "apiKeys.permissions.mcpAccessDescription":
    "允許 AI 助理透過 Scryer 的 MCP 端點使用此金鑰。",
  "apiKeys.permissions.chooseSome": "請為此 API 金鑰至少選擇一項許可權。",
  "apiKeys.permissions.unableToSave": "無法儲存此 API 金鑰的存取權限。",
  "apiKeys.permissions.fullAccess": "完整存取",
  "apiKeys.permissions.limited": "受限",
  "apiKeys.permissions.mcp": "MCP",
  "apiKeys.permissions.editAccess": "編輯存取權限",
  "apiKeys.permissions.editTitle": "API 金鑰存取權限",
  "apiKeys.permissions.editDescription": "選擇「{{label}}」可以執行的操作。",
  "apiKeys.permissions.limitKey": "將此金鑰限制為所選許可權",
  "apiKeys.permissions.limitKeyDescription": "受限金鑰無法再次取得完整存取。",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "無法取得應用程式更新通知。",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "拒絕覆寫現有的應用程式備份。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag 與目前的應用程式更新通知不符。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag 不得為空。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion 與目前的應用程式更新通知不符。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion 必須比執行中的版本更新。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion 不得為空。",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "此安裝不符合應用程式升級資格。",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "安裝程式摘要無效。",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "可用空間不足以進行應用程式升級。",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "已有應用程式升級工作正在執行。",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "應用程式升級日誌記錄了不支援的階段。",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "應用程式升級日誌使用了不支援的結構。",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "沒有可用的應用程式更新通知。",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "執行中的執行檔沒有上層目錄。",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "找不到應用程式升級執行紀錄。",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "升級資訊清單的標記與 expectedTag 不符。",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "升級資訊清單的版本與 expectedVersion 不符。",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "您沒有執行此動作的權限。",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "您沒有此媒體庫的存取權。",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "額外檔案排入佇列無法取代現有媒體。",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "額外檔案排入佇列尚不支援合集範圍。",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "額外檔案排入佇列需要作品或單集範圍。",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "額外檔案排入佇列只支援作品與單一集數範圍。",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "額外檔案的作品排入佇列只支援電影作品。",
  "error.reason.CATALOG_ANIME_SERIES_ANIDB_ID_UNKNOWN":
    "AniDB 沒有此 AniDB ID。",
  "error.reason.CATALOG_ANIME_SERIES_ANIDB_RECORD_UNAVAILABLE":
    "AniDB 沒有此影集的可用紀錄。",
  "error.reason.CATALOG_ANIME_SERIES_CREATE_DISABLED":
    "中繼資料服務目前不會依 AniDB 或 MyAnimeList ID 新增影集。",
  "error.reason.CATALOG_ANIME_SERIES_MAL_ID_UNKNOWN":
    "找不到與此 MyAnimeList ID 對應的影集。",
  "error.reason.CATALOG_ANIME_SERIES_PENDING":
    "此動漫的中繼資料仍在收集中。請稍後再試。",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "合集範圍不支援最佳發行搜尋。",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND": "找不到封鎖清單項目。",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "不支援變更作品的媒體類型，因為作品無法在媒體庫之間移動。",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "必須提供至少一個合集欄位。",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED": "合集索引為必填。",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "找不到合集。",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED": "合集類型為必填。",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN": "未知的合集類型。",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "目錄中缺少某個已設定的品質設定檔。",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "刪除磁碟上的檔案前，需要確認刪除預覽。",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "此作品已有下載在佇列中。",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED": "所選的下載用戶端已停用。",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "所選的下載用戶端不存在。",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "所選的下載用戶端不符合資格。",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED": "必須提供至少一個集數欄位。",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER": "此集缺少集數編號。",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER": "此集缺少季編號。",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "找不到此集。",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "單集搜尋需要指定季。",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED": "集數類型為必填。",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "未知的集數類型。",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "現有的下載已無法安全取代。",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "此外部 ID 已指派給其他作品。",
  "error.reason.CATALOG_INDEXER_UNKNOWN": "所選的索引器中有一個未知。",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "找不到互動式發行搜尋。",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "找不到媒體庫。",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "某個標籤同時列在新增與移除中；請擇一。",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "此發行是 magnet 連結，沒有可下載的檔案。",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "此媒體檔案已有刪除作業正在執行。",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND": "找不到媒體檔案。",
  "error.reason.CATALOG_MEDIA_FILE_NOT_LINKED_TO_EPISODE": "此檔案不包含該集。",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "中繼資料語言必須是 eng、spa、fra、deu、ita、por、kor、zho、jpn、nld、ces 或 rus 之一。",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "最低可用性必須是 announced、in_cinemas 或 released 之一。",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "最低可用性只適用於電影作品。",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "一次最多可下載 50 個發行。",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND": "找不到電影實體。",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG 沒有傳回此電影的中繼資料。",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "電影搜尋不能包含季或集。",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "電影作品沒有標準資料夾路徑。",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "這不是已定義的標籤；必須由管理員先在「設定」中新增才能套用。",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "尚未設定品質設定檔；請選擇全域、分類、媒體庫或作品的設定檔。",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "此發行沒有可用的下載來源。",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "待處理的重新命名參照了已不存在的作品標籤。",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "主要電影檔案只能為電影作品、影集電影檔案或單集檔案設定。",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "請只提供作品 ID 或查詢其中之一。",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "請至少選取一個要下載的發行。",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "此釋出已不在搜尋結果中。請重新搜尋。",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "此發行沒有協定。",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "此發行沒有可用的下載來源。",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "發行大小與簽署的候選項目不符。",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId 必須參照作品所屬媒體庫的根目錄。",
  "error.reason.CATALOG_ROOT_REQUIRED": "作品所屬媒體庫必須至少有一個根目錄。",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED": "搜尋查詢為必填。",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "所選的檔案位於作品的標準電影資料夾之外。",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "所選的發行檔案超過 64 MiB 的下載套件上限。",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "影集電影不屬於此作品。",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND": "找不到影集電影連結。",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND": "找不到影集電影。",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED": "必須提供至少一部影集電影。",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "影集電影搜尋不能包含季或集。",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE": "SMG ID 必須是正數。",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND": "SMG 沒有此作品的影集。",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID": "快照 JSON 無效。",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "快照作品遺失或不明確。",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS": "快照作品已不存在。",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "必須提供至少一個要新增或移除的標籤。",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "此類型的作品沒有影集中繼資料。",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "一部作品最多可有 50 個標籤；此變更會超過上限。",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED": "不支援的作品媒體類型。",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED": "必須提供至少一個作品欄位。",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED": "需要作品身分。",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "作品名稱為必填。",
  "error.reason.CATALOG_TITLE_REQUIRED": "必須提供至少一部作品。",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "作品標籤在重新命名待處理期間已變更。",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "同時進行的互動式搜尋過多。",
  "error.reason.CATALOG_TVDB_ID_INVALID": "TVDB ID 必須是數字。",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "候選轉換必須指明其預期的狀態。",
  "error.reason.STANDBY_NOT_FOUND": "此已儲存的候選版本已不存在。",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "此已儲存的候選版本已不可用。請重新整理清單後再試。",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "已儲存的版本無法加入佇列。仍可稍後重試。",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "此版本在該標題的封鎖清單中。請先從封鎖清單移除再加入佇列。",
  "error.reason.STANDBY_ALREADY_ACTIVE": "此版本已在下載佇列中。",
  "error.reason.STANDBY_TITLE_BUSY":
    "該標題正在進行另一項搜尋或佇列操作。請待其完成後再試。",
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET": "此帳號未設定密碼。",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "不明的執行者功能宣告。",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "admin 已被 SCRYER_DISABLE_DEFAULT_ADMIN 停用；請移除該設定並重新啟動，才能使用預設管理員。",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED": "管理員密碼為必填。",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET 需要 SCRYER_ADMIN_PASSWORD 或 SCRYER_ADMIN_PASSWORD_FILE。",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED": "管理員使用者名稱為必填。",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN 需要另一個已啟用、具有可用密碼的本機完整管理員。",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Anonymous 保留給免驗證稽核歸屬使用。",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "驗證工作階段已失效。",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "此備份套件已加密，需要密碼。",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "此備份包含檔案與資料夾以外的內容，因此無法還原。",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID": "備份套件無效。",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND": "找不到備份套件。",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "沒有足夠的可用磁碟空間來解開此備份以進行還原。",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "備份套件仍在建立中。",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "備份的資料表與此版本 Scryer 可還原的內容不符。",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "此備份的項目數超過 Scryer 備份應有的數量，因此無法還原。",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "備份總和檢查碼清單不完整。",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH": "某個備份總和檢查碼不符。",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED": "無法建立備份。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "不明的備份下載主體。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "備份下載權杖的檔案名稱與請求不符。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID": "無效的備份下載權杖。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "無效的備份下載權杖種類。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "備份下載權杖的主體與執行者不符。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "備份下載權杖的主體是空的。",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "備份加密中繼資料無效。",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "匯出備份需要已設定的加密主金鑰。",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "匯出備份需要非空白的密碼。",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID": "無效的備份檔案名稱。",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "不支援此備份格式版本。",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID": "備份清單無效。",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING": "缺少備份清單。",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND": "找不到備份中繼資料。",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "備份部分的路徑超出套件根目錄。",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "備份部分的路徑必須是一般檔案。",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "無法讀取備份部分的路徑。",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "完整備份需要備份密碼。",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID": "備份機密內容無效。",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING": "缺少備份機密內容。",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "初始管理員沒有可用的認證資訊。",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "新的初始管理員需要 SCRYER_ADMIN_PASSWORD 或 SCRYER_ADMIN_PASSWORD_FILE。",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "無法變更目前使用者的登入狀態。",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "SCRYER_DISABLE_DEFAULT_ADMIN 為 true 時無法建立 admin。",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER": "無法刪除目前使用者。",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "無法刪除預設管理員；請改為停用其登入。",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "無法刪除最後一位完整管理員。",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "無法降級最後一位完整管理員。",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "沒有其他可用的管理員時，無法停用 admin。",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "無法停用最後一位可用的完整管理員。",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "SCRYER_DISABLE_DEFAULT_ADMIN 為 true 時無法佈建或選取 admin。",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "無法移除您自己的使用者管理或權限管理存取權。",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "無法重設您自己的驗證因素。",
  "error.reason.SECURITY_GRANT_EXCEEDS_ACTOR": "您只能授予自己擁有的權限。",
  "error.reason.SECURITY_TARGET_OUTRANKS_ACTOR":
    "該使用者擁有您沒有的權限，因此您無法管理其帳號。",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "無法解析此使用者的備份下載簽署金鑰。",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "無法解析此使用者的發行候選簽署金鑰。",
  "error.reason.SECURITY_CONNECTION_DISABLED": "此登入連線已停用。",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "此登入連線未設定外部登入。",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "無法為外部帳號配置 Scryer 使用者名稱。",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "認證資訊無效。",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE": "無法使用認證資訊。",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT": "目前的密碼不正確。",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID": "目前的密碼無效。",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED": "目前的密碼為必填。",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "重新驗證需要目前的密碼。",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "驗證期間可探索的通行金鑰認證已變更。",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "可探索的通行金鑰認證不屬於解析出的使用者。",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "找不到可探索的通行金鑰認證。",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "Emby 帳號已連結或已受邀。",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby 連線沒有已驗證的伺服器身分。",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "此連線已停用 Emby Connect 登入。",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Emby 邀請需要已儲存的整合 API 金鑰。",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Emby 邀請需要從選擇器中選取 Emby 使用者。",
  "error.reason.SECURITY_EMBY_SIGN_FAILED": "Emby 登入失敗。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "加密備份標頭不完整。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "加密備份中繼資料標頭不完整。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "加密備份中繼資料不完整。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "加密備份內容長度無效。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "加密備份內容長度不完整。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "加密備份內容不完整或無效。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "不支援此加密備份版本。",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "外部管理的使用者無法設定 Scryer 密碼。",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED": "外部帳號已停用。",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "外部帳號已停用，必須由管理員修復。",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND": "找不到外部帳號。",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED": "外部帳號未受邀。",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "無法計算下一個備份日。",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "無法解密備份套件：密碼錯誤或資料損毀。",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "無法從密碼衍生備份加密金鑰。",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "無法完成可探索通行金鑰驗證。",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "無法完成通行金鑰驗證。",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "無法完成通行金鑰註冊。",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "無法識別可探索通行金鑰驗證。",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "無法解析已設定的本機備份時間。",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "無法開始可探索通行金鑰驗證。",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "無法開始通行金鑰驗證。",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "無法開始通行金鑰註冊。",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "Jellyfin 帳號已連結或已受邀。",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "Jellyfin 連線授權已變更。",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "Jellyfin 連線無法使用。",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Jellyfin 認證資訊無效。",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Jellyfin 邀請需要從選擇器中選取 Jellyfin 使用者。",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Jellyfin 邀請需要已儲存的 Jellyfin API 金鑰，Scryer 才能解析不可變的使用者 ID。",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "Jellyfin 連結授權已變更。",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID": "Jellyfin 使用者 ID 無效。",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Jellyfin 使用者驗證失敗。",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "沒有本機密碼或通行金鑰時，無法取消連結最後一個外部登入。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "登入驗證挑戰已使用過。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "登入驗證挑戰已過期。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "登入驗證挑戰已失效。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "登入驗證挑戰無法使用。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "登入驗證使用者無法使用。",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "備份下載權杖格式錯誤。",
  "error.reason.SECURITY_MALFORMED_TOKEN": "權杖格式錯誤。",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING": "手動備份已在執行中。",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "新密碼必須與暫時密碼不同。",
  "error.reason.SECURITY_NOT_ENABLED": "此登入提供者未針對此用途啟用。",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE": "OAuth 用戶端無法使用。",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "此 OAuth 授權不符合 Jellyfin 連結的資格。",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "OAuth 權杖不能攜帶執行者功能。",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "OAuth 權杖不能攜帶應用程式權限。",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID": "無效的 OAuth 權杖宣告。",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "尚未設定通行金鑰驗證。",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "無效的通行金鑰驗證回應內容。",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "表單登入停用時無法使用通行金鑰驗證。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "通行金鑰挑戰不屬於目前使用者。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "通行金鑰挑戰不屬於此登入驗證。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED": "通行金鑰挑戰已過期。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "通行金鑰挑戰未綁定執行者。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "通行金鑰挑戰不是驗證程序。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND": "找不到通行金鑰挑戰。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "通行金鑰挑戰不是註冊程序。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "通行金鑰挑戰工作階段已失效。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "通行金鑰挑戰儲存的是驗證程序。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "通行金鑰挑戰儲存的是註冊程序。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "通行金鑰挑戰的驗證用途不符預期。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "通行金鑰挑戰的註冊用途不符預期。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "驗證期間通行金鑰認證已變更。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "通行金鑰認證不屬於挑戰的使用者。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "通行金鑰認證不屬於此登入驗證。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "已註冊具有此認證 ID 的通行金鑰。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND": "找不到通行金鑰認證。",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "通行金鑰因素已無法使用。",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "通行金鑰重新驗證挑戰屬於其他使用者。",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "此帳號無法使用通行金鑰重新驗證。",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "無效的通行金鑰註冊回應內容。",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "無效的密碼變更註冊權杖宣告。",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "不支援的密碼雜湊版本。",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "密碼至少需要 {{minLength}} 個字元。",
  "error.passwordLengthRequirement": "密碼不符合設定的長度要求。",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "此帳號無法使用密碼重新驗證。",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "密碼為必填。",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "Plex 帳號已連結或已受邀。",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Plex 邀請需要從選擇器中選取 Plex 使用者。",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Plex 邀請需要已儲存的 Plex 權杖，Scryer 才能解析不可變的使用者 ID。",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "使用 Plex 驗證前必須先探索 Plex 伺服器。",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "準備好的備份目錄包含不支援的項目。",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "recovery-admin 登入由環境管理。",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "復原管理員使用者由外部管理，無法修復為本機登入。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "發行候選已過期；請重新搜尋。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "發行候選權杖的集數集合範圍是空的。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "無效的發行候選權杖種類。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "發行候選權杖缺少系列範圍 ID。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "發行候選權杖缺少集數範圍 ID。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "發行候選權杖缺少集數集合範圍 ID。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "發行候選權杖缺少影集電影範圍 ID。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "發行候選權杖需要來源提示。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "發行候選權杖需要來源標題。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "發行候選權杖的範圍與請求不符。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "發行候選權杖的主體與執行者不符。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "發行候選權杖的作品與請求不符。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "發行候選權杖的範圍不明。",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "此發行回報的做種者少於此索引器的最低要求。",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "要求的登入驗證因素無法使用。",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "使用者名稱 recovery-admin 保留給執行個體復原使用。",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "受限的驗證權杖不能攜帶執行者功能。",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME 與現有的使用者名稱衝突；請使用其儲存時的確切拼寫。",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME 必須指定非保留的本機管理員。",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "所選的初始帳號必須已是啟用中的本機完整管理員；帳號鎖定請使用復原。",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "在已設定的伺服器上找不到所選的 Emby 使用者。",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "在已設定的伺服器上找不到所選的 Jellyfin 使用者。",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "在已設定的帳號中找不到所選的 Plex 使用者。",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "工作階段期限必須介於 1 到 365 天之間。",
  "error.reason.SECURITY_TOKEN_INVALID": "無效的權杖。",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS": "權杖主體已不存在。",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN": "不明的權杖主體。",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED": "TOTP 已啟用。",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "TOTP 驗證已過期或不存在。請重新登入。",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "TOTP 註冊挑戰已過期。",
  "error.reason.SECURITY_USERNAME_REQUIRED": "使用者名稱為必填。",
  "error.reason.SECURITY_USER_ALREADY_EXISTS": "此使用者已存在。",
  "error.reason.SECURITY_USER_NOT_FOUND": "找不到使用者。",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "請在個人資料中變更自己的密碼，而不是在使用者管理中。",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID": "無效的 v2 密碼雜湊。",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "已驗證的外部身分連線與要求的連線不符。",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "已驗證的外部身分提供者與要求的提供者不符。",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED": "您沒有執行此動作的權限。",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND": "找不到已完成的下載。",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "此下載用戶端被指派了已停用的 Proxy。",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "下載用戶端項目 ID 為必填。",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "此下載用戶端使用的代理伺服器已不存在。請為它選擇其他代理伺服器。",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED": "您沒有此媒體庫的存取權。",
  "wanted.downloadStandby": "下載",
  "wanted.downloadStandbyLabel": "下載 {{name}}",
  "wanted.standbyConflictTitle": "已有下載正在進行",
  "wanted.standbyConflictDescription":
    "將 {{name}} 與這些下載一同加入佇列，或取消它們並改為加入此版本。",
  "wanted.standbyQueue": "加入佇列",
  "wanted.standbyQueuedRefreshFailed":
    "該版本已加入佇列，但清單無法重新整理。請重新整理頁面以查看目前狀態。",
  "wanted.standbyCancelAndQueue": "取消並加入佇列",
  "wanted.standbyQueuedCancelFailed":
    "該版本已加入佇列，但有 {{count}} 個衝突下載無法取消，仍在執行。",
  "settings.oauthJellyfinCallbackCopied": "已複製 Jellyfin 回呼 URL。",
  "settings.oauthClientIdCopied": "已複製 OAuth 用戶端 ID。",
  "status.copyFailedSelected": "無法複製。文字已選取，請按 Ctrl+C 或 ⌘C。",
  "status.copyFailed": "無法複製：瀏覽器拒絕了剪貼簿存取。",
  "pendingImports.conflict.returnToConflicts": "返回資料夾衝突",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "此資料夾重新命名會讓一個額外的電影檔案留在作品資料夾之外。請保留資料夾名稱，或在重新命名前將作品連同其額外檔案一起移動。",
  "pendingImports.conflict.taskMissing":
    "此解決工作已不存在。請到「活動」查看其位置作業，或關閉此進度面板。",
  "pendingImports.conflict.hideProgress": "隱藏進度",
  "pendingImports.conflict.showFiles": "顯示檔案",
  "pendingImports.conflict.sampledFiles":
    "僅顯示部分路徑樣本；數量包含所有檔案。",
  "pendingImports.conflict.ownershipHelp":
    "此作品已擁有 {{folder}}。預覽「全部接管」或「保留一個」來整理其資料夾；若此資料夾屬於其他作品，請使用「修正比對」。",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "請選取要解決的待處理資料夾衝突。",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "所選的衝突已不存在。請重新整理頁面。",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED": "此衝突無法以此流程解決。",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "某個衝突檔案或資料夾已不存在。請恢復存取或重新掃描媒體庫。",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "某個衝突資料夾路徑指向檔案而非目錄。",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "Scryer 沒有權限讀取某個衝突檔案或資料夾。",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "無法讀取某個衝突檔案或資料夾。請檢查儲存空間存取並重新整理預覽。",
  "error.reason.LOCATION_CONFLICT_NETWORK_SHARE_UNSUPPORTED":
    "網路共用上的資料夾無法合併。",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "無法準備衝突預覽。請重新整理預覽；若仍失敗，請檢查伺服器記錄。",
  "pendingImports.conflict.actionableCount":
    "{{failed}} 個無法解決，將會略過。",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "某個資料夾位於允許的根目錄之外，或無法安全存取。",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "資料夾歸屬已變更。請重新整理預覽。",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "解決此衝突所需的媒體已遺失。",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "檔案或資料夾歸屬已變更。套用前請重新整理預覽。",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "繼續前請確認列出的永久刪除項目。",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "預覽後有檔案已變更。請重新整理預覽。",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "資源回收目的地無法使用。請恢復存取後再試一次。",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "某個衝突資料夾內有一部標示為其他作品的電影。請將每部電影移到各自的資料夾，然後重新整理預覽。",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "此作品分成多個部分，只保留一個檔案會移除其他部分。請改用「全部接管」。",
  "pendingImports.conflict.select": "選取衝突",
  "pendingImports.conflict.adoptAll": "全部接管",
  "pendingImports.conflict.keepOne": "保留一個",
  "pendingImports.conflict.title": "解決資料夾衝突",
  "pendingImports.conflict.policy": "媒體原則",
  "pendingImports.conflict.leftovers": "剩餘檔案",
  "pendingImports.conflict.preserveAll": "保留所有檔案",
  "pendingImports.conflict.mediaOnly": "只保留媒體檔案",
  "pendingImports.conflict.preview": "重新整理預覽",
  "pendingImports.conflict.sampled": "這是樣本。數量包含整個選取範圍。",
  "pendingImports.conflict.titleColumn": "作品",
  "pendingImports.conflict.primary": "主要檔案",
  "pendingImports.conflict.moveBytes": "待移動",
  "pendingImports.conflict.recycleBytes": "待回收",
  "pendingImports.conflict.leftoverFiles": "剩餘檔案",
  "pendingImports.conflict.renamedFiles": "已重新命名 {{count}} 個",
  "pendingImports.conflict.filesBytes": "{{count}} 個檔案 · {{bytes}}",
  "pendingImports.conflict.filesBytes.one": "{{count}} 個檔案 · {{bytes}}",
  "pendingImports.conflict.apply": "套用解決方式",
  "pendingImports.conflict.permanentTitle": "要永久刪除檔案嗎？",
  "pendingImports.conflict.permanentDescription":
    "未設定資源回收筒。預覽中的 {{count}} 個檔案（{{bytes}}）將被永久刪除。此操作無法復原。",
  "pendingImports.conflict.permanentConfirm": "永久刪除",
  "pendingImports.conflict.previewFailed": "無法預覽這些衝突。請再試一次。",
  "pendingImports.conflict.applyFailed":
    "無法開始解決衝突。請重新整理預覽後再試一次。",
  "pendingImports.conflict.progress":
    "已處理 {{total}} 個衝突中的 {{settled}} 個；{{failed}} 個失敗。",
  "pendingImports.conflict.completed":
    "解決完成：{{total}} 個中已處理 {{settled}} 個；{{failed}} 個失敗。",
  "pendingImports.conflict.progressUnavailable":
    "暫時無法取得進度。背景工作可以繼續執行；請查看「活動」。",
  "pendingImports.conflict.operation": "檢視作業 {{id}}",
  "pendingImports.conflict.selectPage": "選取此頁的衝突",
  "pendingImports.conflict.selected": "已選取 {{count}} 個",
  "pendingImports.conflict.selectedConflicts": "{{count}} 個為資料夾衝突",
  "pendingImports.conflict.resolveSelected": "解決所選項目",
  "move.operationType.FOLDER_CONSOLIDATION": "資料夾合併",
  "move.operationType.FOLDER_KEEP_ONE": "保留一個資料夾",
  "settings.copyVerificationTitle": "複製驗證",
  "settings.copyVerificationScope":
    "適用於下載用戶端匯入以及媒體庫與根目錄移動。預設為「快速」。",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "無法驗證此媒體，因此不能取代媒體庫中的現有檔案。",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "此播放清單或附屬檔案可能依賴其他檔案，需要檢查。",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "無法讀取媒體。請檢查來源檔案的存取權限後重試。",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "媒體結構格式錯誤。請在匯入前檢查來源檔案。",
  "error.reason.MEDIA_PROBE_ENCRYPTED": "媒體已加密，無法驗證。",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED":
    "檔案比其容器宣告的短，部分內容缺失。匯入將等待審查。",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED_DETAIL":
    "容器（{{structure}}）宣告了 {{declaredEnd}}，但檔案只有 {{fileLength}}，缺少 {{missingBytes}}。匯入將等待審查。",
  "media.extentStructure.matroskaSegment": "Matroska 區段",
  "media.extentStructure.matroskaSeekEntry": "Matroska 尋址項目",
  "media.extentStructure.mp4TopLevelBox": "MP4 頂層方塊",
  "media.extentStructure.mp4SampleTable": "MP4 樣本表",
  "media.extentStructure.riffSize": "RIFF 標頭大小",
  "media.extentStructure.aviMovi": "AVI movi 清單",
  "media.extentStructure.aviIndex": "AVI 索引",
  "media.extentStructure.unknown": "未知結構",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "此檔案已被標記為此作品的不良檔案，因此未匯入。",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "無法檢查此作品的不良檔案，因此匯入將等待審查。",
  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "系統時鐘偏差超過 5 分鐘，Scryer 無法連線至中繼資料閘道。請同步系統時鐘並重新啟動 Scryer。",
  "initialAuth.title": "設定 Scryer 的存取方式",
  "initialAuth.description": "繼續之前，請選擇此執行個體是否需要登入。",
  "initialAuth.choose": "其他人應如何存取 Scryer？",
  "initialAuth.passwordMode": "需要管理員密碼",
  "initialAuth.noAuthMode": "不驗證直接繼續",
  "initialAuth.environment": "您的啟動環境限制了可用的驗證模式。",
  "initialAuth.admin": "設定 admin 的密碼。至少使用 {{minLength}} 個字元。",
  "initialAuth.password": "新密碼",
  "initialAuth.confirm": "確認密碼",
  "initialAuth.mismatch": "兩次輸入的密碼不一致。",
  "initialAuth.acknowledge":
    "我了解任何能連到此未驗證執行個體的人都可以以管理員身分操作。現有的網路限制仍然適用。",
  "initialAuth.networkHeading": "誰可以連到 Scryer？",
  "initialAuth.networkLocal": "只有這台電腦",
  "initialAuth.networkLocalBody": "可透過 localhost 連線。",
  "initialAuth.networkOther": "其他電腦可以連線到 Scryer",
  "initialAuth.networkOtherBody":
    "您網路上的其他裝置可以連到 Scryer。重新啟動後生效。",
  "initialAuth.networkContainer": "網路存取由您的容器所發布的連接埠決定。",
  "initialAuth.networkEnvironment":
    "此安裝以 SCRYER_BIND 固定了 Scryer 的位址。",
  "initialAuth.noAuthNetworkWarning":
    "若不驗證，您網路上任何能連到 Scryer 的人都會取得完整的管理員權限，而且從其他電腦進行未驗證存取已不建議使用。若其他電腦需要使用 Scryer，請改選「需要管理員密碼」。",
  "initialAuth.restartTitle": "重新啟動 Scryer",
  "initialAuth.restartBody":
    "設定已儲存。Scryer 重新啟動後，其他電腦即可連線。",
  "initialAuth.restartNow": "立即重新啟動",
  "initialAuth.restartLater": "稍後重新啟動",
  "initialAuth.restarting": "正在重新啟動 Scryer…",
  "initialAuth.restartUnreachable":
    "Scryer 已 45 秒沒有回應。請檢查伺服器輸出，然後重新載入此頁面。",
  "initialAuth.code": "設定代碼",
  "initialAuth.codeHelp":
    "一次性代碼可在伺服器主控台或容器／服務輸出中找到。桌面版請開啟 Scryer 資料資料夾中的 logs/console.log。重新啟動 Scryer 會更換代碼。",
  "initialAuth.continue": "儲存密碼並繼續",
  "initialAuth.continueWithout": "確認不驗證並繼續",
  "initialAuth.saving": "正在儲存…",
  "initialAuth.loadFailed": "無法載入驗證設定狀態。請重試以繼續。",
  "initialAuth.retry": "重試",
  "initialAuth.saveFailed": "無法儲存驗證設定。",
  "initialAuth.required": "繼續之前請完成驗證設定。",
  "initialAuth.alreadyCompleted": "驗證設定已完成。請重新整理以繼續。",
  "initialAuth.replaceRequired": "請以臨時管理員密碼登入並更換它。",
  "initialAuth.invalidCode":
    "請輸入伺服器主控台中的設定代碼；桌面版請查看 Scryer 資料資料夾中的 logs/console.log。",
  "initialAuth.rateLimited": "錯誤的設定代碼次數過多。請等待一分鐘後再試一次。",
  "initialAuth.modeConflict": "此選擇與啟動環境或提供的密碼衝突。",
  "initialAuth.acknowledgeRequired": "請確認您要在不驗證的情況下繼續。",
  "initialAuth.sessionExpired": "此臨時工作階段已過期。請重新登入以繼續。",
  "initialAuth.replacementTitle": "選擇新密碼",
  "initialAuth.replacementDescription":
    "此次登入使用的是臨時管理員密碼。請更換為只有您知道的其他密碼。",
  "initialAuth.showPasswords": "顯示密碼",
  "initialAuth.signOut": "登出",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED": "無法連結外部帳號。",
  "error.reason.CATALOG_TAG_INVALID": "作品標籤無效。",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "請輸入 IP 位址，例如 127.0.0.1 或 192.168.1.20，不含連接埠。",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "此安裝以 SCRYER_BIND 設定 Scryer 的位址，因此無法在此變更。",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "請選擇一個位址或預設值，不能兩者都選。",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer 已在使用此網路設定，無須重新啟動。",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "Scryer 無法在此自行重新啟動。請以您啟動它的方式重新啟動。",
  "error.reason.SETTINGS_DISCOVERY_COUNTRY_INVALID":
    "請以兩個字母的代碼選擇國家/地區。",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID": "延遲設定檔目錄無效。",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "受信任 Proxy 原則無效。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID": "做種設定檔無效。",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_DELETE_UNSUPPORTED":
    "此下載用戶端無法刪除下載的檔案。",
  "error.reason.DOWNLOAD_SUBMIT_PAYLOAD_TOO_LARGE_FOR_CLIENT":
    "此下載用戶端無法接收此發行：所需的請求超出 Scryer 傳送給此用戶端的大小上限。",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_IN_USE":
    "匯入仍在使用此下載的檔案。請在保留檔案的情況下移除，或稍後再試。",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_MAY_BE_LIBRARY_FILES":
    "此下載的檔案是或可能是媒體櫃檔案，因此不能隨下載一併刪除。",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "外掛描述與此 SDK 不相容。",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "外掛描述要求了無效的主機權限。",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "WebSocket 連線不支援 API 金鑰。",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "未驗證的 WebSocket 存取需要 Scryer 網頁用戶端證明。",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "某個允許的主機名稱無效。請輸入最多 64 個主機名稱，不含協定、連接埠或路徑。",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "此清單未包含此頁面正在使用的主機名稱，儲存後會將此頁面鎖在外面。請先加入該名稱。",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "在僅信任來自受信任 Proxy 的轉送位址之前，請先新增一個受信任 Proxy。",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "連到 Scryer 所用的主機名稱不在其允許的主機名稱清單中。",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "成品 URL 解析到私人或其他被禁止的目的地。",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE": "無法解析成品主機。",
  "error.reason.INDEXER_CATEGORY_MISMATCH": "索引器分類與發行內容不符。",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING": "Scene 字幕仍在準備中",
  "importHistory.skipReason.ALREADY_IMPORTED": "已匯入",
  "importHistory.skipReason.DUPLICATE_FILE": "重複的檔案",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED": "被下載後規則封鎖",
  "importHistory.skipReason.POLICY_MISMATCH": "不符合匯入原則",
  "importHistory.skipReason.UNRESOLVED_IDENTITY": "無法確定作品身分",
  "importHistory.skipReason.UNPARSEABLE_EPISODE": "無法識別集數",
  "importHistory.skipReason.NO_VIDEO_FILES": "找不到影片檔案",
  "importHistory.skipReason.UNWANTED_EXECUTABLES": "下載內容包含不需要的執行檔",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS": "下載仍在進行中",
  "importHistory.skipReason.SOURCE_CHANGED": "檢查後來源已變更",
  "importHistory.skipReason.SOURCE_UNAVAILABLE": "來源暫時無法使用",
  "importHistory.skipReason.DISK_FULL": "磁碟空間不足",
  "importHistory.skipReason.PERMISSION_DENIED": "權限遭拒",
  "importHistory.skipReason.PASSWORD_REQUIRED": "壓縮檔需要密碼",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "需要解壓縮工具",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT": "解壓縮逾時",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "解壓縮已封鎖，需重試才能繼續",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT": "作品資料夾需要處理",
  "importHistory.sourceFault.IMPORT_SOURCE_MISSING": "已完成的下載不在其位置。",
  "importHistory.sourceFault.IMPORT_SOURCE_ACCESS_DENIED":
    "對已完成下載的存取遭拒。",
  "importHistory.sourceFault.IMPORT_SOURCE_SHARE_NOT_CONNECTED":
    "已完成下載所在的網路共用未連線。",
  "importHistory.sourceFault.IMPORT_SOURCE_HOST_UNREACHABLE":
    "無法連線到已完成下載所在的伺服器。",
  "importHistory.sourceFault.IMPORT_SOURCE_CONNECTION_REFUSED":
    "已完成下載所在的伺服器拒絕了連線。",
  "importHistory.sourceFault.IMPORT_SOURCE_TIMED_OUT": "讀取已完成的下載逾時。",
  "importHistory.sourceFault.IMPORT_SOURCE_CONNECTION_LOST":
    "讀取已完成的下載時，與伺服器的連線已中斷。",
  "importHistory.sourceFault.IMPORT_SOURCE_SIGN_IN_REFUSED":
    "伺服器拒絕了網路共用的登入。",
  "importHistory.sourceFault.IMPORT_SOURCE_SHARE_NOT_FOUND":
    "伺服器上沒有該名稱的網路共用。",
  "importHistory.sourceFault.IMPORT_SOURCE_FOLDER_SHARED":
    "已完成的下載位於可能與其他下載共用的資料夾中，下載用戶端無法指明哪些檔案屬於它。",
  "importHistory.sourceFault.IMPORT_SOURCE_FILES_NOT_REPORTED":
    "下載用戶端尚未回報哪些檔案屬於此下載。",
  "importHistory.sourceFault.IMPORT_SOURCE_UNREADABLE":
    "無法讀取已完成的下載。",
  "error.reason.LIST_SOURCE_RATE_LIMITED": "清單提供者要求減少請求次數。",
  "error.reason.LIST_SOURCE_UNAVAILABLE": "無法連線到清單提供者。",
  "error.reason.LIST_SOURCE_FAILED": "提供者沒有傳回可讀取的清單。",
  "error.fallback.accountSecurityVerificationFailed": "帳號安全性驗證失敗。",
  "error.fallback.connectedAppCouldNotBeRevoked": "無法撤銷已連結的應用程式。",
  "error.fallback.connectedAppsCouldNotBeLoaded": "無法載入已連結的應用程式。",
  "error.fallback.connectionFailed": "連線失敗",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "連線成功，但無法開始 Prowlarr 探索",
  "error.fallback.connectionTestFailed": "連線測試失敗",
  "error.fallback.embyConnectTestFailed": "Emby Connect 測試失敗",
  "error.fallback.failedToCompleteSetup": "無法完成設定",
  "error.fallback.failedToCreateLibrary": "無法建立媒體庫",
  "error.fallback.failedToFinalizeImport": "無法完成匯入",
  "error.fallback.failedToLoadImportActivity": "無法載入匯入活動。",
  "error.fallback.failedToLoadImportProgress": "無法載入匯入進度",
  "error.fallback.failedToLoadPreview": "無法載入預覽",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "無法載入 Prowlarr 探索狀態",
  "error.fallback.failedToLoadQueue": "無法載入佇列。",
  "error.fallback.failedToLoadWarmupProgress": "無法載入預熱進度",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "無法重新開始 Prowlarr 探索",
  "error.fallback.failedToSave": "無法儲存",
  "error.fallback.failedToUpdateFacetVisibility": "無法更新要顯示的媒體類型。",
  "error.fallback.failedToUpdateDiscoveryShowAdult":
    "無法更新是否顯示成人作品。",
  "error.fallback.failedToUpdateSponsorPreference": "無法更新贊助偏好設定。",
  "error.fallback.importFailed": "匯入失敗",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "建立結果不確定。請重新載入 OAuth 應用程式後再試一次。",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "此 OAuth 請求的用戶端或重新導向 URI 無效。",
  "error.fallback.unableToAuthorizeThisIntegration": "無法授權此整合。",
  "error.fallback.unableToCancelImport": "無法取消匯入。",
  "error.fallback.unableToCreateAPIKey": "無法建立 API 金鑰。",
  "error.fallback.unableToDeleteOAuthApplication": "無法刪除 OAuth 應用程式。",
  "error.fallback.unableToLoadAPIKeys": "無法載入 API 金鑰。",
  "error.fallback.unableToLoadOAuthApplications": "無法載入 OAuth 應用程式。",
  "error.fallback.unableToRevokeAPIKey": "無法撤銷 API 金鑰。",
  "error.fallback.unableToSaveOAuthApplication": "無法儲存 OAuth 應用程式。",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "另一個搜尋正在執行。請等它完成或取消後再開始此搜尋。",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "下載成品的重新導向次數已用盡。",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "下載成品超過重新導向上限。",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "下載成品的重新導向形成迴圈。",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "下載成品的重新導向必須使用 HTTP(S) 或 magnet URL。",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "不支援成品下載：未連接索引器成品解析器。",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "自動搜尋需要指定作品。",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "自動搜尋需要指定作品，且無法選取待尋項目。",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "頻寬限制必須大於或等於零。",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "標準下載提交需要下載 ID。",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED": "需要用戶端 ID。",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "此下載用戶端類型不支援連線測試。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "下載成品的重新導向位置無效。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "下載成品的重新導向缺少位置。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "此發行沒有可擷取的下載成品。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "已解析下載 URL，但結果不是 NZB、magnet URI 或 torrent 檔案。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "下載成品 URL 無效。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "下載用戶端沒有有效的基礎 URL。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "下載用戶端設定 JSON 無效。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "找不到下載用戶端設定。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd 需要 API 金鑰，或使用者名稱與密碼。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED": "下載用戶端已停用。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "無法從設定計算基礎 URL－需要主機。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "找不到下載用戶端項目。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND": "找不到下載用戶端。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "沒有為此類型設定下載用戶端。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "不支援此下載用戶端類型。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "下載用戶端不存在或已停用。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "必須提供至少一個下載用戶端設定欄位。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "URL 不得包含內嵌的認證資訊。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "URL 必須包含主機。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "URL 無效。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "URL 必須使用 http 或 https。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "HTTP 下載器需要絕對的下載目錄路徑。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "下載目錄不是目錄。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "下載目錄無法寫入。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "HTTP 下載器需要下載目錄。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "無法存取下載目錄。",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE": "某個下載無法暫停。",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE": "某個下載無法繼續。",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "經 Proxy 的下載 URL 與指派的索引器來源不符。",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "指派的下載用戶端 Proxy 已停用。",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND": "找不到下載 Proxy。",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "所選的下載用戶端已不符合資格。請重新整理路由後重試。",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "下載來源必須是 NZB URL。",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "將下載加入佇列需要來源提示。",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND": "找不到下載提交。",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID": "集數值無效。",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "下載成品的重新導向必須使用 HTTP(S) URL。",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "此下載已提交給 HTTP 下載器。",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND": "找不到 HTTP 下載。",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "HTTP 下載器佇列無法寫入。",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "無法檢查 HTTP 下載器佇列。",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "某個 HTTP 下載器設定超出允許範圍。",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "不支援的 ID 搜尋媒體類型。",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "需要索引器成品來源。",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "索引器基礎 URL 無效。",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "重新整理索引器功能需要其基礎 URL。",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "重新整理索引器功能時未取得其指派的 Proxy；拒絕直接傳送。",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID": "索引器設定無效。",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND": "找不到索引器設定。",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "索引器錯誤游標無效。",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "索引器對應已變更；請重新整理路由後重試。",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND": "找不到索引器。",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "不支援此索引器提供者。",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "此索引器的 Proxy 已停用。",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND": "找不到索引器 Proxy。",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "索引器解析到不同的項目；拒絕提交。",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "索引器解析到不同的頁面；拒絕提交。",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "索引器路由無法使用。",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "驗證期間索引器設定已變更；請重新載入後再試一次。",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "必須提供至少一個索引器設定欄位。",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "magnet 需要 torrent 協定。",
  "httpRelease.refusal.detailsUnavailable":
    "此發布的詳細資料已無法使用。請重新搜尋以取得。",
  "httpRelease.refusal.live": "此發布是直播，無法下載。",
  "httpRelease.refusal.upcoming": "此發布尚未公開。",
  "httpRelease.refusal.removed": "此發布已被提供者移除。",
  "httpRelease.refusal.unsupportedTransport":
    "此發布未以 HTTP 下載器可取得的形式提供。",
  "httpRelease.refusal.separateTracks":
    "此發布僅以分開的音訊與視訊軌提供，無法合併。",
  "httpRelease.refusal.noMediaResource": "此發布沒有可下載的媒體檔案。",
  "httpRelease.refusal.noSubtitleResource": "此發布未提供所需語言的字幕。",
  "httpRelease.refusal.noAudioResource": "沒有媒體資源符合所需的音訊語言。",
  "httpRelease.refusal.unsupportedAuth":
    "此資源需要提供者登入，而 HTTP 下載器無法提供。",
  "httpRelease.refusal.unknownContainer":
    "無法將下載的內容辨識為支援的視訊容器。已保留部分檔案。",
  "httpRelease.refusal.destinationExists": "目的地已存在。現有檔案未受影響。",
  "httpRelease.refusal.publicationFailed":
    "無法在此檔案系統上安全地發布下載。已保留部分檔案。",
  "httpRelease.refusal.recoveryUnverified":
    "無法根據此下載驗證現有輸出。已將其保留以供檢查。",
  "palette.title": "色彩配置",
  "palette.description": "為您的帳號選擇在所有裝置上的外觀。",
  "palette.scryerDefault": "Scryer 預設",
  "palette.slate": "石板",
  "palette.ocean": "海洋",
  "palette.forest": "森林",
  "palette.plum": "梅紫",
  "palette.ember": "餘燼",
  "palette.graphite": "石墨",
  "palette.papyrus": "莎草紙",
  "palette.terminal": "終端機",
  "palette.arctic": "極地",
  "palette.highContrast": "高對比",
  "palette.dune": "沙丘",
  "palette.sequoia": "紅杉",
  "palette.dusk": "黃昏",
  "palette.lagoon": "潟湖",
  "palette.psychosis": "精神錯亂",
  "palette.neon": "霓虹",
  "palette.reactor": "反應爐",
  "palette.acid": "酸性",
  "palette.synthwave": "合成器浪潮",
  "palette.style": "樣式",
  "palette.styleStandard": "標準",
  "palette.styleSquare": "方正",
  "palette.styleGlass": "玻璃",
  "palette.choose": "選擇色彩配置",
  "palette.saveFailed": "無法儲存您的外觀。已還原先前的選擇。",
  "titleDelete.refusal.selection": "請選取不重複的作品。",
  "titleDelete.refusal.busy": "刪除作業已在進行中。",
  "titleDelete.refusal.preview": "請重新整理刪除預覽並確認。",
  "titleDelete.refusal.confirmation": "輸入 DELETE 以確認刪除。",
  "titleDelete.refusal.boundary":
    "作品資料夾必須位於媒體庫根目錄內，不能是根目錄本身。",
  "titleDelete.refusal.ownership": "無法確認資料夾的歸屬。檔案已保留。",
  "titleDelete.refusal.layout": "無法將此資料夾或其內容視為單一作品安全刪除。",
  "titleDelete.refusal.unavailable":
    "媒體庫根目錄無法使用。請恢復存取後重新預覽。",
  "titleDelete.refusal.outsideRoots":
    "檔案路徑不在任何已設定的媒體庫根目錄內。請修正媒體庫根目錄或標題資料夾後重新預覽。",
  "queue.attention.downloadPasswordRetry":
    "下載密碼重試正在等待核對。如果用戶端已不再有該工作，請移除此下載。",
  "queue.attention.importWaitsForOther":
    "同一用戶端工作的另一個匯入尚未完成。完成後，此匯入會自動開始。",
  "titleDelete.refusal.recycle": "作品已刪除，但部分資源回收筒項目無法清除。",
  "titleDelete.refusal.retry": "目錄清理失敗。請取得新的預覽後再試一次。",
  "titleDelete.refusal.recycleBinChanged":
    "資源回收筒已被開啟或關閉。請重新預覽並確認。",
  "titleDelete.refusal.recycleBinDisabled":
    "資源回收筒已關閉，因此沒有刪除任何內容。請重新預覽。",
  "settings.downloadClientHttpDownloadDir": "下載資料夾",
  "settings.downloadClientHttpDownloadDirHelp":
    "完成的檔案及其部分檔案的寫入位置（Scryer 看到的路徑）。此下載器的佇列儲存在其中的 .scryer-http 資料夾內。",
  "settings.downloadClientHttpMaxConcurrentDownloads": "同時下載數",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "同時下載的發佈數量（1 到 8）。",
  "settings.downloadClientHttpMaxConnectionsPerHost": "每個主機的連線數",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "可同時從同一伺服器取得的下載數量（1 到 8）。",
  "settings.downloadClientHttpBandwidthLimit": "頻寬限制（KiB/s）",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "限制下載到本機的速度，由此用戶端的所有下載共用。留空或 0 表示不限制。",
  "settings.downloadClientTorboxApiKey": "API 權杖",
  "settings.downloadClientInfinidyskApiKeyHelp":
    "從 InfiniDysk 的「設定 → 下載用戶端」複製主機、連接埠和 API 金鑰。Scryer 必須能以相同路徑（或透過路徑對應）看到 InfiniDysk 的完成資料夾及其掛載。從 InfiniDysk 移除工作絕不會刪除掛載中的檔案。",
  "settings.downloadClientTorboxApiKeyHelp": "TorBox 帳戶的 API 權杖。",
  "settings.downloadClientTorboxCachedOnly": "僅限已快取",
  "settings.downloadClientTorboxCachedOnlyHelp": "拒絕 TorBox 尚未快取的下載。",
  "httpRelease.refusal.filePathInvalid":
    "此下載中有檔案的路徑無法儲存到其下載資料夾內。",
  "httpRelease.refusal.tooManyFiles":
    "此下載的檔案數量超過單一下載可容納的數量。",
  "httpRelease.refusal.linkKeyInvalid": "此下載中有檔案沒有可用的連結參照。",
  "httpRelease.refusal.linkSourceUnavailable":
    "此下載中有檔案需要此下載器無法取得的連結。",
  "httpRelease.refusal.linkRefused": "伺服器一再拒絕某個檔案的下載連結。",
  "httpRelease.refusal.linkUnavailable": "某個檔案始終沒有可用的下載連結。",
  "httpRelease.refusal.diskFull": "下載檔案時磁碟空間不足。",
  "error.reason.TORBOX_TOKEN_REJECTED": "TorBox 拒絕了 API 權杖。",
  "error.reason.TORBOX_PLAN_RESTRICTED": "TorBox 方案不包含此功能。",
  "error.reason.TORBOX_ACTIVE_LIMIT": "TorBox 帳戶已達到進行中下載數量的上限。",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "TorBox 帳戶處於冷卻期，暫不接受新的下載。",
  "error.reason.TORBOX_MONTHLY_LIMIT": "TorBox 帳戶已達到每月下載上限。",
  "error.reason.TORBOX_HOURLY_LIMIT": "已達到每小時新增 TorBox 下載的上限。",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "此下載超過 TorBox 方案允許的大小。",
  "error.reason.TORBOX_NOT_CACHED":
    "TorBox 沒有快取此下載，而此用戶端只接受已快取的下載。",
  "error.reason.TORBOX_INVALID_TORRENT": "TorBox 無法讀取該種子。",
  "error.reason.TORBOX_INVALID_NZB": "無法讀取 NZB。",
  "error.reason.TORBOX_DUPLICATE_ITEM": "此下載已在 TorBox 帳戶中。",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "TorBox 沒有此項目。",
  "error.reason.TORBOX_LINK_OFFLINE": "TorBox 下載連結已離線。",
  "error.reason.TORBOX_RATE_LIMITED": "TorBox 正在限制接受要求的頻率。",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox 無法使用。",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox 將此下載中的一個檔案標記為已感染。",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox 只以 zip 壓縮檔形式提供此下載中的一個檔案。",
  "error.reason.TORBOX_NO_VIDEO_FILE": "此 TorBox 下載中沒有影片檔案。",
  "error.reason.TORBOX_REMOTE_FAILED": "TorBox 回報此下載失敗。",
  "error.reason.TORBOX_ITEM_MISSING": "TorBox 中已不再有此下載。",
  "error.reason.DOWNLOAD_FAILURE_STALLED":
    "此種子已停滯：在設定的時間內沒有下載進度。",
  "error.reason.DOWNLOAD_FAILURE_STALLED_ENTRY_KEPT":
    "此種子已停止下載，且從未完成。由於其做種設定檔設為永不移除，或用戶端回報其為私有種子，它會連同未完成的資料保留在下載用戶端中。如不再需要，請自行在用戶端中移除。",
  "error.reason.TORBOX_STALLED": "此下載在 TorBox 上停滯。",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "此 TorBox 下載中的檔案名稱無法在此系統上儲存。",
  "error.reason.TORBOX_SOURCE_MISSING":
    "此發行沒有可傳送到 TorBox 的磁力連結、種子檔案或 NZB。",
  "error.reason.TORBOX_ACTION_UNSUPPORTED": "TorBox 不支援對此下載執行此操作。",
  "error.reason.TORBOX_JOB_NOT_FOUND": "此 TorBox 用戶端沒有該下載。",
  "error.reason.TORBOX_TOKEN_REQUIRED": "TorBox 用戶端沒有 API 權杖。",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "TorBox 帳戶中的項目多於 Scryer 檢查新下載時讀取的數量。請在 TorBox 中刪除一些項目。",
  "settings.publicUrlTitle": "公開 URL",
  "settings.publicUrlHelp":
    "使用者與服務存取 Scryer 所用的位址，例如 https://scryer.example.com。帳戶連結與 OAuth 會立即使用變更；通行金鑰要在 Scryer 重新啟動後才使用。",
  "settings.publicUrlLabel": "公開 URL",
  "settings.publicUrlEnvironmentLocked":
    "由 SCRYER_PUBLIC_URL 設定。請修改環境變數以變更。",
  "settings.publicUrlInvalid": "已設定的公開 URL 無效，未被使用：{{error}}",
  "settings.publicUrlError.invalid_url":
    "請輸入絕對的 http 或 https URL，例如 https://scryer.example.com。",
  "settings.publicUrlError.wildcard_host":
    "公開 URL 必須指定單一主機，不能使用萬用字元。",
  "settings.publicUrlError.credentials": "公開 URL 不能包含使用者名稱或密碼。",
  "settings.publicUrlError.query_or_fragment":
    "公開 URL 不能包含查詢字串或片段。",
  "settings.publicUrlError.path_not_allowed":
    "Scryer 在根路徑提供服務，因此公開 URL 不能包含路徑。",
  "settings.publicUrlError.path_mismatch":
    "公開 URL 的路徑必須留空或與 Scryer 的基本路徑相同。",
  "settings.publicUrlError.environment_locked":
    "公開 URL 由 SCRYER_PUBLIC_URL 設定，無法在此變更。",
  "settings.publicUrlError.save_and_reset": "不能同時儲存與清除公開 URL。",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "此變更會使已註冊的通行金鑰失效。請確認後再儲存。",
  "settings.publicUrlPasskeyRestart":
    "通行金鑰會在 Scryer 重新啟動後採用變更後的公開 URL。",
  "settings.publicUrlClear": "清除公開 URL",
  "settings.publicUrlSaved": "已儲存公開 URL。",
  "settings.publicUrlLoadError": "無法載入公開 URL。",
  "settings.publicUrlSaveError": "無法儲存公開 URL。",
  "settings.publicUrlEffectiveValues": "生效值",
  "settings.publicUrlColumnSetting": "設定",
  "settings.publicUrlColumnValue": "值",
  "settings.publicUrlColumnSource": "來源",
  "settings.publicUrlEffective": "公開 URL",
  "settings.publicUrlBasePath": "基礎路徑",
  "settings.publicUrlBindAddress": "綁定位址",
  "settings.publicUrlBindPending": "重新啟動後的監聽位址",
  "settings.networkGroupTitle": "網路",
  "settings.networkTitle": "誰可以連線到 Scryer",
  "settings.networkHelp":
    "選擇只有這台電腦，或網路上的其他電腦也能開啟 Scryer。變更會在 Scryer 重新啟動後生效。",
  "settings.networkAdvanced": "進階",
  "settings.networkCustom": "這台電腦上的特定位址",
  "settings.networkCustomLabel": "IP 位址",
  "settings.networkCustomHelp":
    "輸入屬於這台電腦的 IP 位址，例如它在網路上的位址。Scryer 會保留目前的連接埠。",
  "settings.networkPinnedEnvironment":
    "這些控制項已停用，因為 Scryer 啟動設定中的 SCRYER_BIND 覆寫了此設定。以 cargo xtask serve 啟動的開發執行會自動設定它。請在啟動設定中變更位址並重新啟動 Scryer，或移除覆寫以在此管理。",
  "settings.networkPinnedContainer":
    "網路存取由您的容器發布的連接埠決定，因此無法在此變更。",
  "settings.networkClear": "使用預設值",
  "settings.networkSaved": "已儲存網路存取設定。",
  "settings.networkLoadError": "無法載入網路存取設定。",
  "settings.networkSaveError": "無法儲存網路存取設定。",
  "settings.networkPendingSource": "重新啟動後",
  "settings.networkRestartPending": "Scryer 重新啟動後將在 {{address}} 監聽。",
  "settings.networkRestartNow": "立即重新啟動",
  "settings.networkRestarting": "正在重新啟動 Scryer…",
  "settings.networkRestartUnreachable":
    "Scryer 已 45 秒沒有回應。若您變更了可連線的對象，請在新位址（{{address}}）開啟它，或檢查伺服器輸出。",
  "settings.networkRestartFailed": "無法重新啟動 Scryer。",
  "settings.networkFallbackTitle":
    "Scryer 正在 {{address}} 監聽，而非設定的位址。",
  "settings.networkFallback.unbindable":
    "Scryer 無法使用 {{address}}，因此維持只能從這台電腦連線。請確認該位址屬於這台電腦，然後再選擇一次。",
  "settings.networkFallback.storedInvalid":
    "已儲存的網路位址無效，因此 Scryer 使用了預設值。請再選擇一次以取代它。",
  "settings.networkFallback.storedUnreadable":
    "無法讀取已儲存的網路位址，因此 Scryer 使用了預設值。請再選擇一次以取代它。",
  "settings.publicUrlTrustedProxies": "受信任的 Proxy",
  "settings.publicUrlPasskeyRpId": "通行金鑰依賴方 ID",
  "settings.publicUrlPasskeyRpOrigin": "通行金鑰來源",
  "settings.publicUrlNotSet": "未設定",
  "settings.publicUrlSourceEnvironment": "環境變數",
  "settings.publicUrlSourceSettings": "已儲存的設定",
  "settings.publicUrlSourceDefault": "預設",
  "settings.publicUrlSourcePublicUrl": "公開 URL",
  "settings.publicUrlPasskeyWarningTitle": "現有通行金鑰將無法使用",
  "settings.publicUrlPasskeyWarningChanged":
    "已為 {{rpId}} 註冊通行金鑰。下次重新啟動後，通行金鑰會改用 {{nextRpId}}，所有現有通行金鑰都無法再登入。",
  "settings.publicUrlPasskeyWarningDisabled":
    "已為 {{rpId}} 註冊通行金鑰。此公開 URL 無法使用通行金鑰（需要 https 網域名稱或 localhost），因此下次重新啟動後通行金鑰會被關閉，所有現有通行金鑰都無法再登入。",
  "settings.publicUrlPasskeyWarningCounts":
    "{{users}} 位使用者擁有通行金鑰。其中 {{passkeyOnly}} 位沒有驗證器應用程式作為第二因素，將會被鎖定：在其驗證因素被重設前完全無法登入。",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryer 無法統計已註冊的通行金鑰；請假設部分使用者會被鎖定。",
  "settings.publicUrlPasskeyWarningRecovery":
    "若要恢復存取，仍可登入的管理員可以開啟「{{users}}」，為每位被鎖定的使用者使用「{{reset}}」；或還原公開 URL 並重新啟動 Scryer；或以 SCRYER_RECOVERY_ADMIN_PASSWORD 啟動 Scryer，以復原管理員身分登入。",
  "settings.publicUrlPasskeyWarningConfirm": "仍然儲存",
  "settings.pluginSettings": "外掛設定",
  "settings.pluginSettingsLoadFailed": "無法載入外掛設定。",
  "settings.pluginSettingsLoading": "正在載入外掛設定…",
  "settings.additionalArchivePasswords": "其他密碼",
  "settings.additionalArchivePasswordsHelp":
    "每行一個密碼。只在壓縮檔需要密碼時嘗試。",
  "settings.pluginSecretSaved": "已儲存一個值。請輸入新值或將其清除。",
  "settings.showEnteredPasswords": "顯示輸入的密碼",
  "settings.hideEnteredPasswords": "隱藏輸入的密碼",
  "settings.pluginSettingsSaveFailed": "無法儲存外掛設定。",
  "settings.regoValidationUnavailable": "無法驗證。請檢查連線後再試著儲存。",
  "settings.regoValidationFailed": "規則驗證失敗。顯示錯誤。",
  "settings.regoFileAvailability":
    "只有在以媒體資訊為匯入檔案評分時可用。發行搜尋期間 input.file 為 null；讀取欄位前請先檢查。",
  "settings.regoExtraAvailability":
    "索引器提供的屬性。鍵值因索引器而異，不提供建議。",
  "settings.regoSnippetLabel": "程式碼片段",
  "settings.regoHelper.blockScore":
    "傳回標準封鎖扣分（-10000）。其他評分項目仍可抵銷此扣分。",
  "settings.regoHelper.sizeGib": "將位元組數轉換為 GiB。",
  "settings.regoHelper.langMatches":
    "將語言代碼與另一個代碼或支援的語言別名比較。",
  "settings.regoHelper.normalizeSource":
    "正規化來源標籤，例如將 webdl 轉為 WEB-DL。",
  "settings.regoHelper.normalizeCodec":
    "正規化編解碼器標籤，例如將 x265 轉為 H.265。",
  "settings.regoHelper.lower": "將字串轉為小寫。",
  "settings.regoHelper.upper": "將字串轉為大寫。",
  "settings.regoHelper.count":
    "計算陣列、集合或物件中的項目數，或字串中的字元數。",
  "settings.regoHelper.objectGet":
    "讀取物件鍵，不存在時傳回預設值。在請求與生命週期規則中請使用具名的輸入事實。",
  "settings.regoHelper.startsWith": "傳回字串是否以某個前綴開頭。",
  "settings.regoSnippet.scoreEntry": "當發行條件符合時，新增具名的評分調整。",
  "settings.regoSnippet.tagScore":
    "為作品標籤新增評分調整。請替換標籤與分數的預留位置。",
  "settings.regoSnippet.nullableField":
    "在比較發行群組的小寫名稱前，先檢查是否有發行群組。",
  "settings.regoSnippet.denyRequest":
    "當請求的成人內容事實為 true 時拒絕請求。",
  "settings.regoSnippet.manualRequest":
    "當近期核准數達到門檻時，要求手動審查。",
  "settings.regoHelper.daysSince":
    "RFC3339 時間戳記與評估時間之間的完整天數。僅限生命週期規則。",
  "settings.regoSnippet.unmonitorTagged": "取消監控帶有某個標籤的對象。",
  "settings.regoSnippet.tagAfterDays": "為新增超過指定天數的對象加上標籤。",
  "settings.regoSnippet.setProfile": "將大型作品移到指定的品質設定檔。",
  "settings.trustedProxiesTitle": "速率限制信任的 Proxy",
  "settings.trustedProxiesHelp":
    "僅在識別用於速率限制的用戶端時信任來自這些 Proxy 位址的 X-Forwarded-For。這不會變更登入規則、本機存取或速率限制旁路。變更將立即生效。",
  "settings.trustedProxiesAddresses":
    "IPv4、IPv6 或 CIDR 位址（每行一個或以逗號分隔）",
  "settings.trustedProxiesEmptyHelp":
    "儲存空清單表示不信任任何 Proxy。已儲存的設定將覆寫 SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS。",
  "settings.trustedProxiesSavedSource": "來源：已儲存的設定",
  "settings.trustedProxiesEnvironmentSource":
    "來源：環境變數（預設為不信任任何 Proxy）",
  "settings.trustedProxiesReset": "使用環境變數/預設值",
  "settings.trustedProxiesSaved": "已套用受信任的 Proxy 政策。",
  "settings.trustedProxiesLoadError": "無法載入受信任的 Proxy 設定。",
  "settings.trustedProxiesSaveError": "無法儲存受信任的 Proxy 設定。",
  "mediaInfo.discIntactImport":
    "光碟映像檔將作為單一檔案匯入。若為影集，請為各單集明確對應已製作的標題。",
  "mediaInfo.dvdNavigation.DYNAMIC_NAVIGATION":
    "此標題播放什麼由光碟本身的指令決定，因此無法得知其內容。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAINS_NOT_LINKED":
    "此標題的各部分沒有依光碟列出的順序相連，因此無法得知播放順序。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_REVISITED":
    "此標題會返回已經離開的部分，因此無法得知播放順序。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_LOOP":
    "此標題的最後一部分又連結回標題內部，因此沒有明確的結尾。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_ANGLES":
    "此標題有多個部分和多個攝影機角度，因此無法得知播放順序。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_STREAMS_DIFFER":
    "此標題各部分的音軌或字幕顏色不同，因此無法作為一個標題讀取。",
  "mediaInfo.dvdNavigation.INTERACTIVE_PROGRAM_CHAIN":
    "此標題會停在靜止畫面，或不依順序播放。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_COMMANDS":
    "光碟本身的指令可能會改變此標題播放的內容。",
  "mediaInfo.dvdNavigation.INTERLEAVED_ANGLES":
    "此標題的攝影機角度交錯儲存，因此無法區分。",
  "mediaInfo.dvdNavigation.CELL_NAVIGATION":
    "此標題的一部分會停在靜止畫面，或執行光碟的指令。",
  "mediaInfo.discReviewRequired": "光碟分析需要審查",
  "mediaInfo.discImportMovie": "匯入電影",
  "mediaInfo.discSkip": "略過 (未分配)",
  "mediaInfo.discAutomaticChoice": "自動選擇最長標題",
  "mediaInfo.discFolderImport":
    "請選擇此 Blu-ray 資料夾中哪個標題是正片。只會匯入該標題。",
  "mediaInfo.discFolderTranscodingOff":
    "此伺服器無法使用轉碼，因此無法在這裡選擇光碟標題。",
  "mediaInfo.discFolderHeld": "自動匯入暫緩了此光碟：{{reason}}",
  "mediaInfo.discFolderAutomatic": "自動選擇",
  "mediaInfo.discFolderListedTitles":
    "光碟的 {{total}} 個標題中有 {{count}} 個長度足以成為正片；其餘未列出。",
  "mediaInfo.discFolderListedTitles.one":
    "光碟的 {{total}} 個標題中有 {{count}} 個長度足以成為正片；其餘未列出。",
  "mediaInfo.discFolderTitleFacts":
    "章節 {{chapters}} · 片段 {{clips}} · 視角 {{angles}}",
  "mediaInfo.discFolderAudio": "音訊：{{tracks}}",
  "mediaInfo.discFolderSubtitles": "字幕：{{languages}}",
  "mediaInfo.discFolderDolbyVision": "Dolby Vision",
  "mediaInfo.discFolderSameClips": "與 {{titles}} 播放相同的片段",
  "mediaInfo.discFolderFullestStreams": "最完整的串流清單，自動匯入會複製它",
  "mediaInfo.discAudioOtherCodec": "其他編解碼器",
  "mediaInfo.discAudioLayout.MONO": "單聲道",
  "mediaInfo.discAudioLayout.STEREO": "立體聲",
  "mediaInfo.discAudioLayout.MULTI_CHANNEL": "多聲道",
  "mediaInfo.discAudioLayout.STEREO_AND_MULTI_CHANNEL": "立體聲 + 多聲道",
  "mediaInfo.discNoTitles": "未找到支援的光碟標題。原始檔案將保留原位。",
  "scoring.mandatoryRejection": "未滿足強制要求",
  "scoring.finalScoreRejection": "最終評分不合格",
  "label.ready": "就緒",
  "label.moreInfo": "更多資訊",
  "label.search": "搜尋",
  "label.autoSearch": "自動搜尋",
  "label.interactiveSearch": "手動搜尋",
  "label.interactive": "手動",
  "label.searching": "搜尋中",
  "help.autoSearchTooltip": "自動搜尋並將此專案的最新匹配版本加入佇列。",
  "help.interactiveSearchTooltip":
    "立即搜尋此專案並開啟版本選擇器來選擇要加入佇列的內容。",
  "series.searchSeason": "搜尋季度合集",
  "help.seasonSearchTooltip": "在索引器中搜索此季度的合集版本。",
  "series.interactiveSearchSeason": "搜尋本季",
  "help.seasonInteractiveSearchTooltip":
    "立即搜尋整季，並選擇要加入佇列的發行。",
  "label.refresh": "重新整理",
  "label.loadMore": "載入更多",
  "label.refreshing": "重新整理中…",
  "label.retry": "重試",
  "label.save": "儲存",
  "label.saving": "儲存中…",
  "label.loading": "載入中…",
  "label.moveUp": "上移",
  "label.moveDown": "下移",
  "label.update": "更新",
  "label.name": "名稱",
  "label.load": "載入",
  "label.edit": "編輯",
  "label.delete": "刪除",
  "label.account": "帳號",
  "label.actions": "操作",
  "label.advanced": "進階",
  "label.custom": "自訂",
  "label.create": "建立",
  "label.cancel": "取消",
  "folderBrowser.selectPath": "選擇路徑",
  "folderBrowser.go": "前往",
  "folderBrowser.descriptionFileOrFolder":
    "瀏覽 Scryer 主機上的路徑並選擇檔案或資料夾。",
  "folderBrowser.descriptionFile": "瀏覽 Scryer 主機上的路徑並選擇檔案。",
  "folderBrowser.descriptionFolder": "瀏覽 Scryer 主機上的路徑並選擇資料夾。",
  "folderBrowser.loading": "正在載入資料夾",
  "folderBrowser.emptyFilesAndFolders": "沒有檔案或子目錄",
  "folderBrowser.emptyFolders": "沒有子目錄",
  "folderBrowser.error": "無法瀏覽該路徑。",
  "folderBrowser.browseRoot": "瀏覽 /",
  "folderBrowser.selectFolder": "選擇資料夾",
  "folderBrowser.newFolder": "新增資料夾",
  "folderBrowser.newFolderName": "資料夾名稱",
  "folderBrowser.create": "建立",
  "folderBrowser.newFolderFailed": "無法建立資料夾。",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED": "請輸入資料夾名稱。",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "此名稱為保留名稱，不能用作資料夾名稱。",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    '資料夾名稱不能包含 / \\ : * ? " < > | 或控制字元。',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT": "資料夾名稱不能以點結尾。",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "資料夾名稱不能以點開頭，否則資料夾會被隱藏。",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG": "此名稱對這個磁碟機來說太長。",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "此磁碟機不接受這個名稱，請改用較簡單的名稱。",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE": "請選擇絕對資料夾路徑。",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "目前的資料夾已不存在或無法存取。",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "目前的路徑是檔案，而不是資料夾。",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "這裡已有同名的檔案或資料夾。部分磁碟機不區分大小寫。",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "Scryer 無權在此建立資料夾。請檢查執行 Scryer 的使用者（Docker 中的 PUID 和 PGID）對該資料夾的權限。",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "此磁碟機為唯讀。如果 Scryer 在 Docker 中執行，請檢查磁碟區是否以唯讀方式（:ro）掛載。",
  "error.reason.FOLDER_CREATE_DISK_FULL": "磁碟機已滿，或儲存配額已用完。",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "此資料夾內的子資料夾數量已達磁碟機允許的上限。",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED": "此位置不支援建立資料夾。",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "磁碟機或網路共用沒有回應。請檢查它是否已連接並掛載。",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer 無法建立資料夾。詳細資料請查看伺服器記錄。",
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK": "目錄篩選項目不能是空白。",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "請選擇 0 到 10 之間的最低評分。",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID": "請選擇有效的目錄標籤。",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID": "最小年份不能大於最大年份。",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED": "請輸入設定鍵。",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID": "請輸入有效的有限數字。",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS": "請恰好提供一個設定值。",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE": "設定值超出允許範圍。",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED": "請選擇要執行的自訂工作。",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "自訂工作識別碼只能搭配自訂工作使用。",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "請選擇支援的媒體類型。",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK": "探索篩選項目不能是空白。",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "請選擇有效的每區段結果數量。",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK": "請選擇要開啟的探索區段。",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "請選擇 0 到 10 之間的最低評分。",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "請選擇支援的探索頁面。",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "最小年份不能大於最大年份。",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND": "找不到下載用戶端。",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "所選的下載用戶端使用不同的提供者類型。",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID": "下載識別碼無效。",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "請選擇支援的作品紀錄事件類型。",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "每個請求都必須有唯一的冪等鍵。",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED": "需要冪等鍵。",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "所選媒體庫的媒體類型不同。",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "每個來源根目錄只能對應一次。",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "此對應的媒體類型不相容。",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "繼續前請對應每個來源根目錄。",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED": "請連接來源或新增對應。",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "請重新連線以探索來源根目錄後再進行對應。",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "來源對應需要來源鍵與類型。",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "此對應與已連接的來源不符。",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "此對應參照了未選取的來源。",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "請選擇一個 Prowlarr 來源。",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "請選擇屬於所選媒體庫的根目錄。",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "請等待來源探索完成後再繼續。",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "請至少連接一個 Arr 或 Prowlarr 來源。",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "請輸入 Arr 執行個體的基礎 URL。",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "請選擇 1 到 100 個索引器錯誤。",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "請以互動式工作階段登入以繼續。",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "請為影集或動漫清單選擇一種集數原則。",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "請選擇有效的標準排除項目。",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "請選擇要排除的清單。",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED": "請為此清單篩選選擇媒體類型。",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED": "請選擇支援的原始語言。",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC": "這裡只能追蹤公開清單。",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "請減少最低評分篩選的數量。",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "請在來源的評分範圍內選擇最低評分。",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "請為評分篩選選擇評分制。",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "請選擇支援的評分來源。",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED": "請輸入評分篩選的值。",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "請選擇目的地路徑或根目錄，不能兩者都選。",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "請選擇作品或媒體庫根目錄其中之一。",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "請為此登入方式選擇一致的 MFA 要求。",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "請為 Jellyfin 登入選擇 MFA 要求。",
  "label.discard": "放棄變更",
  "label.clear": "清除",
  "label.add": "新增",
  "label.remove": "移除",
  "label.yes": "是",
  "label.no": "否",
  "label.filter": "過濾",
  "label.filterOptions": "篩選選項",
  "label.noMatchingOptions": "無相符選項",
  "label.filters": "過濾器",
  "label.enabled": "已啟用",
  "label.disabled": "已停用",
  "label.createEnabled": "建立並啟用",
  "label.createDisabled": "建立但停用",
  "unit.seconds": "秒",
  "unit.hours": "小時",
  "unit.days": "天",
  "label.enable": "啟用",
  "label.disable": "停用",
  "label.version": "版本",
  "label.type": "型別",
  "label.title": "標題",
  "label.status": "狀態",
  "label.duration": "時長",
  "label.output": "輸出",
  "label.testConnection": "測試連線",
  "external.openOn": "在 {{site}} 開啟",
  "label.unknown": "未知",
  "label.multiEpisodePack": "多集整合包",
  "label.multiEpisodePackHint": "此版本涵蓋的內容超過您搜尋的單集。",
  "label.unchanged": "未變更",
  "label.deleting": "刪除中…",
  "label.default": "預設",
  "label.language": "語言",
  "label.movies": "電影",
  "label.series": "影集",
  "label.anime": "動畫",
  "label.unknownType": "未知型別",
  "label.yearUnknown": "年份未知",
  "label.noArt": "無封面",
  "label.none": "無",
  "nav.dashboard": "儀表板",
  "nav.movies": "電影",
  "nav.series": "影集",
  "nav.anime": "動漫",
  "nav.discovery": "探索",
  "nav.activity": "活動",
  "nav.calendar": "日曆",
  "nav.settings": "設定",
  "nav.library": "媒體庫",
  "nav.catalog": "目錄",
  "nav.import": "匯入",
  "nav.logs": "日誌",
  "nav.serviceLogs": "服務日誌",
  "nav.auditLogs": "審計日誌",
  "nav.users": "使用者",
  "nav.securityAccess": "安全與訪問",
  "nav.mobileTitle": "Scryer 導航",
  "nav.mobileDescription": "Scryer 主導航",
  "nav.mobileTrigger": "開啟導航",
  "nav.group.overview": "概覽",
  "nav.group.catalogs": "目錄",
  "nav.group.discover": "探索",
  "discovery.requesterEmpty":
    "這裡還沒有可瀏覽的內容。搜尋想看的內容並送出請求。",
  "nav.group.requests": "請求",
  "nav.group.automation": "自動化",
  "nav.group.integrations": "整合",
  "nav.group.system": "系統",
  "nav.group.more": "更多",
  "dashboard.commandDescription": "執行概覽",
  "dashboard.greetingMorning": "早上好，{{name}}",
  "dashboard.greetingAfternoon": "下午好，{{name}}",
  "dashboard.greetingEvening": "晚上好，{{name}}",
  "dashboard.attentionCount": "{{count}} 項需要處理",
  "dashboard.attentionCountOne": "1 項需要處理",
  "dashboard.allClear": "一切執行正常。",
  "dashboard.sourceRequests": "請求",
  "dashboard.sourceImports": "匯入",
  "dashboard.sourcePlugins": "外掛",
  "dashboard.sourceIndexers": "索引器",
  "dashboard.pluginUpdateCount": "{{count}} 個外掛更新",
  "dashboard.pluginUpdateCountOne": "1 個外掛更新",
  "dashboard.pluginBreaking": "不相容",
  "dashboard.pluginUpdateAll": "全部更新",
  "dashboard.pluginManage": "管理",
  "dashboard.statLibrary": "媒體庫",
  "dashboard.statWindow": "24 小時",
  "dashboard.metricMovies": "電影",
  "dashboard.metricSeries": "影集",
  "dashboard.metricAnime": "動畫",
  "dashboard.metricQueued": "已排隊",
  "dashboard.metricUpgrades": "升級",
  "dashboard.metricImported": "已匯入",
  "dashboard.metricFailed": "失敗",
  "dashboard.deltaHint": "與前 24 小時相比的變化",
  "dashboard.manualImports": "手動匯入",
  "dashboard.recentlyImported": "最近匯入",
  "dashboard.storage": "儲存",
  "dashboard.activeQueue": "活動佇列",
  "dashboard.viewAll": "全部",
  "dashboard.approveRequest": "批准 {{name}}",
  "dashboard.dismissRequest": "忽略 {{name}}",
  "dashboard.upgradeBadge": "升級",
  "dashboard.newImportBadge": "新匯入",
  "dashboard.emptyRequests": "沒有待處理的請求。",
  "dashboard.emptyImports": "沒有需要處理的匯入。",
  "dashboard.emptyImported": "尚未匯入任何內容。",
  "dashboard.emptyIndexers": "尚未配置索引器。",
  "dashboard.emptyClients": "尚未配置下載使用者端。",
  "dashboard.emptyStorage": "尚未配置根目錄。",
  "dashboard.emptyQueue": "當前沒有下載任務。",
  "dashboard.columnIndexer": "索引器",
  "dashboard.columnSearch": "搜尋",
  "dashboard.columnGrab": "抓取",
  "dashboard.columnFail": "失敗",
  "dashboard.columnQuota": "配額",
  "dashboard.columnStatus": "狀態",
  "dashboard.columnClient": "使用者端",
  "dashboard.columnActive": "活動",
  "dashboard.columnQueue": "佇列",
  "dashboard.healthCount": "{{healthy}}/{{total}} 正常",
  "dashboard.erroringCount": "{{count}} 個異常",
  "dashboard.erroringCountOne": "1 個異常",
  "dashboard.downCount": "{{count}} 個離線",
  "dashboard.downCountOne": "1 個離線",
  "dashboard.unmetered": "無配額限制",
  "dashboard.statusOk": "正常",
  "dashboard.statusError": "錯誤",
  "dashboard.rootCount": "{{count}} 個根目錄",
  "dashboard.rootCountOne": "1 個根目錄",
  "dashboard.storageFree": "剩餘 {{size}}",
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop 對此資料夾回報的是 Mac 主磁碟的資料，實際可用空間可能不同。",
  "dashboard.storageUnavailable": "無法獲取使用量",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.storageLibrarySize": "此媒體庫佔 {{size}}",
  "dashboard.storageRootSize": "此處 {{size}}",
  "dashboard.storageRingHint":
    "此資料夾佔磁碟的 {{folder}}%，磁碟已使用 {{disk}}%。",
  "dashboard.tagLow": "偏低",
  "dashboard.tagCrit": "緊急",
  "dashboard.queueCount": "{{count}} 個進行中",
  "dashboard.queueCountOne": "1 個進行中",
  "dashboard.columnType": "類型",
  "dashboard.requestedBy": "由 {{names}} 請求",
  "dashboard.panel.stats": "概覽",
  "dashboard.panel.statsDescription":
    "媒體庫大小，以及過去 24 小時的抓取與匯入。",
  "dashboard.panel.requestsDescription": "等待核准的請求，最舊的在前。",
  "dashboard.panel.manualImportsDescription": "無法自行匯入的下載。",
  "dashboard.panel.recentlyImportedDescription": "最近加入媒體庫的作品與集數。",
  "dashboard.panel.indexersDescription":
    "索引器健康狀態、搜尋、抓取與 API 配額。",
  "dashboard.panel.downloadClientsDescription":
    "下載用戶端健康狀態與即時活動。",
  "dashboard.panel.storageDescription": "每個根目錄已使用的空間。",
  "dashboard.panel.activeQueueDescription": "目前正在下載的內容與剩餘時間。",
  "dashboard.recycleBin": "待刪除",
  "dashboard.panel.recycleBinDescription":
    "將在未來 72 小時內永久刪除的資源回收筒檔案，包括已逾期的項目。",
  "dashboard.recycleBinEmpty": "未來 72 小時內沒有資源回收筒項目要刪除。",
  "dashboard.recycleBinWindow": "未來 72 小時",
  "dashboard.recycleBinDueNow": "現在到期",
  "dashboard.recycleBinDueIn": "{{hours}} 小時後",
  "dashboard.panel.transcodingDescription":
    "正在轉碼的檔案、等待或失敗的數量，以及上線的工作節點數量。",
  "dashboard.transcodingEmpty": "沒有正在轉碼或等待的項目。",
  "dashboard.transcodingOff": "轉碼已關閉。",
  "dashboard.transcodingWorkers": "上線的工作節點：{{online}} / {{total}}",
  "dashboard.moreRows": "還有 {{count}} 個",
  "dashboard.discReading": "光碟讀取",
  "dashboard.panel.discReadingDescription":
    "正在讀取和匯入的光碟、需要你處理的光碟，以及等待檢查的光碟。",
  "dashboard.discReadingEmpty": "沒有正在讀取或匯入的光碟。",
  "dashboard.discReadingMore": "更多匯入列在「光碟」中。",
  "dashboard.discReadingStart": "開始匯入",
  "dashboard.discReadingInsert": "請放回光碟",
  "dashboard.lifecycleUpcoming": "即將執行的生命週期動作",
  "dashboard.panel.lifecycleUpcomingDescription":
    "已啟用的生命週期規則即將執行的動作，最近的在前。可多次新增以追蹤不同的動作。",
  "dashboard.lifecycleUpcomingEmpty":
    "沒有已啟用的生命週期規則有即將執行的動作。",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "沒有已啟用的生命週期規則即將執行這些動作。",
  "dashboard.lifecycleUpcomingOff":
    "此執行個體已關閉生命週期規則，因此沒有即將執行的動作。",
  "dashboard.lifecycleUpcomingPaused": "動作已暫停",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "選擇此面板追蹤哪些動作以及其名稱。",
  "dashboard.lifecycleUpcomingName": "面板名稱",
  "dashboard.lifecycleUpcomingAllActions": "所有動作",
  "dashboard.layout.edit": "編輯儀表板",
  "dashboard.layout.editing": "正在編輯儀表板",
  "dashboard.layout.editHint": "拖曳面板以移動，拖曳邊緣或角落以調整大小。",
  "dashboard.layout.editHintStacked": "拖曳面板以重新排序。",
  "dashboard.layout.panels": "面板",
  "dashboard.layout.reset": "重設為預設值",
  "dashboard.layout.resetConfirmTitle": "要重設儀表板嗎？",
  "dashboard.layout.resetConfirmDescription":
    "所有螢幕尺寸都會回到預設配置。您已儲存的排列會被移除。",
  "dashboard.layout.unsavedTitle": "儀表板變更尚未儲存",
  "dashboard.layout.unsavedDescription":
    "您重新排列了儀表板但尚未儲存。要離開並捨棄這些變更嗎？",
  "dashboard.layout.trayTitle": "儀表板面板",
  "dashboard.layout.trayDescription": "將面板拖曳到儀表板上，或加到最後。",
  "dashboard.layout.placed": "已在儀表板上",
  "dashboard.layout.addPanel": "新增 {{name}}",
  "dashboard.layout.dragPanel": "將 {{name}} 拖曳到儀表板上",
  "dashboard.layout.movePanel": "移動 {{name}}",
  "dashboard.layout.removePanel": "移除 {{name}}",
  "dashboard.layout.configurePanel": "設定 {{name}}",
  "dashboard.layout.applyPanelSettings": "套用",
  "dashboard.layout.empty": "儀表板上沒有面板。開啟「面板」以新增。",
  "dashboard.layout.saved": "已儲存儀表板配置。",
  "dashboard.layout.saveFailed": "無法儲存儀表板配置。",
  "dashboard.layout.resetDone": "儀表板已重設為預設配置。",
  "dashboard.layout.resetFailed": "無法重設儀表板配置。",
  "dashboard.layout.refusal.columnsOutOfRange":
    "此配置使用了伺服器不接受的欄數。",
  "dashboard.layout.refusal.tooManyPanels":
    "此配置的面板數超過伺服器允許的上限。",
  "dashboard.layout.refusal.panelIdInvalid":
    "此配置指定了伺服器無法辨識的面板。",
  "dashboard.layout.refusal.panelIdDuplicate": "此配置將同一個面板放置了兩次。",
  "dashboard.layout.refusal.outsideGrid": "此配置中有面板位於格線之外。",
  "dashboard.layout.refusal.sizeInvalid": "此配置中有面板沒有寬度或高度。",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "此配置中有面板的設定無法由伺服器儲存。",
  "discovery.failedToLoad": "載入探索失敗",
  "discovery.featured": "精選",
  "discovery.add": "新增",
  "discovery.request": "請求",
  "discovery.requested": "已請求",
  "discovery.openFilters": "開啟篩選",
  "discovery.closeFilters": "關閉篩選",
  "discovery.filters": "篩選條件",
  "discovery.contentType": "內容類型",
  "discovery.type.movies": "電影",
  "discovery.type.series": "影集",
  "discovery.type.anime": "動畫",
  "discovery.genres": "類型",
  "discovery.selectGenres": "選擇類型…",
  "discovery.tags": "標籤",
  "discovery.selectTags": "選擇標籤…",
  "discovery.emptyTitle": "尚無探索項目",
  "discovery.emptyDescription": "同步取得資料後，探索摘要將顯示於此。",
  "discovery.clearAll": "全部清除",
  "discovery.releaseYear": "發行年份",
  "discovery.studio": "製片商",
  "discovery.section.newOnStreaming": "串流新上架",
  "discovery.section.newOnPhysical": "藍光新發行",
  "discovery.section.streamingFavorites": "串流最愛",
  "discovery.section.rightNow": "當前熱門",
  "discovery.section.fromYourTaste": "依您的喜好推薦",
  "discovery.section.becauseYouWatched": "因為您看過《{{title}}》",
  "discovery.section.fromYourWatchlist": "來自您的待看清單",
  "discovery.section.almostComplete": "即將完整",
  "discovery.section.nextAnimeSeason": "下季新番",
  "discovery.section.mostAnticipatedAnime": "最受期待的動畫",
  "discovery.section.popularInAnime": "熱門動畫",
  "discovery.section.thisSeasonInAnime": "本季新番",
  "discovery.section.comingSoonMovies": "即將上映電影",
  "discovery.section.comingSoonSeries": "即將播出影集",
  "discovery.section.topRatedForYou": "為您推薦高分",
  "discovery.section.topRated": "最高評分",
  "discovery.section.recommended": "推薦",
  "discovery.notInterested": "不感興趣",
  "discovery.topReason.directRelation": "與媒體庫相關",
  "discovery.topReason.audienceOverlap": "粉絲也在看",
  "discovery.topReason.sameCollection": "同一合集",
  "discovery.topReason.sharedCollectionOrCreators": "相同創作者或合集",
  "discovery.topReason.similarTaste": "符合口味",
  "discovery.topReason.sharedGenresAndTags": "類型和標籤相近",
  "discovery.topReason.similarStory": "劇情相似",
  "discovery.topReason.popular": "熱門",
  "discovery.topReason.charting": "登上排行榜",
  "discovery.topReason.newRelease": "新發行",
  "discovery.topReason.curated": "精選片單",
  "discovery.hiddenTitles": "已隱藏作品",
  "discovery.showHidden": "顯示已隱藏",
  "discovery.dismissedToast": "不會再向你推薦「{{name}}」。",
  "discovery.undo": "復原",
  "discovery.dismissFailed": "無法隱藏該作品。",
  "discovery.restore": "還原",
  "discovery.restoreTitle": "還原 {{name}}",
  "discovery.restoreAll": "全部還原",
  "discovery.restoreFailed": "無法還原該作品。",
  "discovery.hiddenTitlesDescription":
    "你標記為不感興趣的作品。還原後可能會再次推薦。",
  "discovery.hiddenTitlesEmpty": "你沒有隱藏任何作品。",
  "discovery.hiddenTitlesFailed": "無法載入已隱藏的作品。",
  "discovery.hideWatched": "隱藏我看過的內容",
  "discovery.hideWatchedHelp":
    "在已連結的媒體伺服器上看完的電影不會出現在你的個人推薦中。",
  "discovery.refusal.dismissalTargetUnknown": "該作品已不在探索中。",
  "discovery.refusal.dismissalBatchTooLarge":
    "一次選取的作品過多，請減少數量。",
  "discovery.updatePending": "等待更新",
  "discovery.updatePendingHint": "新的媒體庫變更將在下次同步後顯示。",
  "settings.profile": "配置",
  "settings.general": "通用",
  "settings.backups": "備份",
  "settings.enableFormLogin": "啟用登入",
  "settings.securityLoginSettings": "登入設定",
  "settings.securityPasswordMinLength": "密碼長度下限",
  "settings.securitySessionDuration": "登入有效期限",
  "settings.securitySessionDurationInvalid":
    "登入有效期限必須是 1 到 365 天之間的整數。",
  "settings.securityPasswordMinLengthInvalid":
    "密碼長度下限必須至少為 {{min}}。",
  "settings.openMediaServers": "開啟媒體伺服器",
  "settings.securitySkipLocalIps": "本機 IP 略過登入",
  "settings.securitySkipLocalIpsHelp":
    "啟用時，來自 10.0.0.0/8、172.16.0.0/12 或 192.168.0.0/16 的呼叫者無需登入即可存取 Scryer。",
  "settings.securityMcpEnabled": "允許 MCP 伺服器",
  "settings.securityMcpEnabledHelp":
    "讓程式設計代理程式透過 /mcp 以 API 金鑰經由 MCP 使用 Scryer 的技能。關閉時，所有 MCP 請求都會被拒絕；API 金鑰仍可用於 GraphQL API。",
  "settings.securityMcpEnvOverride":
    "已設定 SCRYER_MCP_ENABLED，由它決定 MCP 伺服器是否回應。移除該變數後才會套用已儲存的選擇。",
  "settings.securityLocalTrust": "本機網路信任",
  "settings.securityLocalTrustHelp":
    "開放管理模式與「本機 IP 略過登入」會依請求的來源位址信任請求。這些設定可縮小該信任範圍。",
  "settings.securityLocalTrustProxyWarning":
    "位於未轉送用戶端位址的反向 Proxy 後方時並不安全。此時每個請求都會來自 Proxy 的本機位址並略過登入。",
  "settings.securityAuthlessProxyWarning":
    "不登入時，Scryer 會接受任何來自本機位址的呼叫者。位於未轉送用戶端位址的反向 Proxy 後方時，每位訪客都會來自 Proxy 的本機位址並取得完整存取權。",
  "settings.securityRestrictLocalTrustToProxies":
    "只信任來自受信任 Proxy 的轉送位址",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "開啟時，列出的受信任 Proxy 只有在轉送本機用戶端位址時才視為本機，且不信任來自其他呼叫者的轉送標頭。直接連線的本機呼叫者仍視為本機。至少需要一個受信任的 Proxy。",
  "settings.securityLocalTrustAllowedHosts": "允許的主機名稱",
  "settings.securityLocalTrustAllowedHostsHelp":
    "依位址信任的請求必須指定 IP 位址、localhost、公開 URL 主機或這些主機名稱之一。這可阻擋 DNS 重新繫結。每行一個名稱；留空則關閉此檢查。",
  "settings.securityMfaConfigStepUp": "設定變更需要 MFA 提權驗證",
  "settings.securityMfaConfigStepUpHelp":
    "啟用後，變更系統與面向設定時需要最近通過 MFA 驗證。",
  "settings.securityMfaPasswordLogin": "密碼登入需要 MFA",
  "settings.securityMfaPasswordLoginHelp":
    "啟用後，使用 Scryer 使用者名稱與密碼登入時需要單次動態驗證碼。通行密鑰登入不受影響。",
  "settings.securityTotpJellyfinLogin": "Jellyfin 登入需要 MFA",
  "settings.securityTotpJellyfinLoginHelp":
    "啟用後，Jellyfin 密碼穿透登入需要使用者已註冊的 Scryer 通行密鑰或驗證器要素。",
  "settings.securityTotpEmbyLoginHelp":
    "啟用後，透過本機 Emby 帳戶或 Emby Connect 登入 Emby 時，需要使用者已註冊的 Scryer 通行金鑰或驗證器要素。",
  "settings.securitySavedPreference": "已儲存的偏好設定",
  "settings.securityEffectiveMode": "實際執行模式",
  "settings.securityOverrideTitle": "部署覆寫生效中",
  "settings.securityOverrideDescription":
    "環境設定目前正在覆寫已儲存的偏好設定。若要使用不同的執行模式，請變更部署設定並重新啟動 Scryer。",
  "settings.securityOverrideReason": "覆寫來源：{{override}}",
  "settings.securityModeEnabled": "已啟用表單登入",
  "settings.securityModeDisabled": "開放管理模式",
  "settings.securityConfirmTitle": "要啟用表單登入嗎？",
  "settings.securityConfirmDescription":
    "在 Scryer 開始要求登入前，請輸入您的密碼。",
  "settings.securityConfirmPassword": "密碼",
  "settings.securityConfirmAction": "啟用",
  "settings.securitySetAdminPasswordTitle": "設定管理員密碼",
  "settings.securitySetAdminPasswordDescription":
    "您的帳號尚未設定密碼。立即選擇一組密碼，Scryer 將會以此密碼啟用登入功能。",
  "settings.securitySetAdminPasswordAction": "設定密碼並啟用",
  "settings.securitySetAdminPasswordMinLength": "至少 {{count}} 個字元。",
  "settings.securityPasswordTooShort": "密碼必須至少為 {{count}} 個字元。",
  "settings.securityDisableConfirmTitle": "要停用表單登入嗎？",
  "settings.securityDisableConfirmDescription":
    "重新載入後，Scryer 將回到開放管理模式。",
  "settings.securityDisableConfirmAction": "停用",
  "settings.securityCredentialsInvalid": "密碼無效。",
  "settings.securityCredentialsInsufficient": "該帳號無法管理設定。",
  "settings.mfaStepUpTitle": "驗證以開啟設定",
  "settings.securityAccessControl": "存取控制",
  "profile.apiKeyMfaTitle": "驗證以建立 API 金鑰",
  "profile.apiKeyMfaDescription": "輸入驗證器或復原碼以繼續建立您的 API 金鑰。",
  "profile.apiKeyMfaCode": "驗證器或復原碼",
  "settings.mfaStepUpDescription":
    "在檢視或變更組態設定之前，請先輸入驗證器代碼。",
  "settings.mfaStepUpSubmit": "繼續",
  "settings.mfaStepUpVerifying": "正在驗證…",
  "settings.mfaStepUpVerified": "已驗證設定存取權限。",
  "settings.mfaStepUpFailed": "無法驗證該代碼。請重試。",
  "settings.mfaStepUpRequiredAgain":
    "您的設定驗證已過期。請輸入新的驗證器代碼以繼續。",
  "settings.mfaStepUpPolicyLoadFailed": "無法載入設定驗證狀態",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "在檢視或變更組態設定之前請重試。",
  "settings.mfaStepUpPolicyRetry": "重試",
  "settings.securityEnabledSuccess": "已啟用表單登入。",
  "settings.securityDisabledSuccess":
    "已停用表單登入。正在重新載入為開放管理模式…",
  "settings.securityPreferenceSaved": "已儲存安全性偏好設定。",
  "settings.securityLoadFailed": "無法載入安全性設定。",
  "settings.securitySaveFailed": "無法儲存安全性設定。",
  "settings.externalAuthLoginEnabled": "已啟用登入",
  "settings.mediaServerLoginRequiresFormLogin":
    "啟用媒體伺服器登入之前，請先啟用表單登入。",
  "settings.openSecuritySettings": "開啟安全性設定",
  "settings.externalAuthLinkingEnabled": "已啟用關聯",
  "settings.externalAccountInvites": "外部帳號邀請",
  "settings.externalAccountInviteRequired":
    "請選取一位使用者與媒體伺服器帳號。",
  "settings.externalAccountInviteCreated": "已建立外部帳號邀請。",
  "settings.externalAccountInviteFailed": "建立外部帳號邀請失敗。",
  "settings.mediaServerUser": "媒體伺服器使用者",
  "settings.mediaServerUserSearchPlaceholder": "搜尋媒體伺服器使用者",
  "settings.mediaServerUserSearchFailed": "搜尋媒體伺服器使用者失敗。",
  "settings.mediaServerUserPickerEmpty": "找不到媒體伺服器使用者。",
  "settings.mediaServerUserPickerServerEmpty": "在此伺服器上找不到使用者。",
  "settings.previousExternalAccountInvites": "過往邀請",
  "settings.noExternalAccountInvites": "尚無外部帳號邀請。",
  "settings.externalAccountInviteStatusDisabled": "已停用",
  "settings.externalAccountInviteStatusLoggedIn": "已登入",
  "settings.externalAccountInviteStatusPending": "等待中",
  "settings.externalAccountInviteStatusActive": "使用中",
  "settings.externalAccountInviteProviderUser": "提供者使用者",
  "settings.externalAccountInviteCreatedAt": "建立時間",
  "settings.externalAccountInviteLastLogin": "上次登入",
  "settings.provider": "提供者",
  "settings.createInvite": "建立邀請",
  "settings.users": "使用者",
  "settings.indexers": "索引器",
  "settings.indexerSearch": "索引器搜尋",
  "settings.indexerClients": "用戶端管理",
  "indexerClients.endpoints": "端點",
  "indexerClients.existing": "索引器用戶端",
  "indexerClients.none": "尚無索引器用戶端。",
  "indexerClients.key": "金鑰",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "要輪替 {{name}} 的金鑰嗎？",
  "indexerClients.revokeConfirmTitle": "要撤銷 {{name}} 的金鑰嗎？",
  "indexerClients.mfaTitle": "驗證以變更索引器用戶端",
  "indexerClients.mfaDescription":
    "請輸入驗證器或復原代碼，以繼續變更索引器用戶端。",
  "indexerClients.secretOnce": "請立即儲存此金鑰。它不會再次顯示。",
  "indexerClients.apiKey": "API 金鑰",
  "indexerClients.keyActive": "金鑰有效",
  "indexerClients.keyRevoked": "金鑰已撤銷",
  "indexerClients.lastUsed": "上次使用",
  "indexerClients.never": "從未",
  "indexerClients.outcome.caps": "已準備功能回應",
  "indexerClients.outcome.search": "已準備搜尋回應",
  "indexerClients.outcome.partial": "已準備部分搜尋回應",
  "indexerClients.outcome.artifact": "已取得下載",
  "indexerClients.outcome.refused": "請求被拒絕",
  "indexerClients.outcome.unavailable": "請求暫時無法使用",
  "indexerClients.outcome.failed": "請求失敗",
  "indexerClients.outcome.unknown": "無法取得結果",
  "indexerClients.edit": "編輯用戶端",
  "indexerClients.rotate": "輪替金鑰",
  "indexerClients.revoke": "撤銷金鑰",
  "indexerClients.create": "建立用戶端",
  "indexerClients.name": "用戶端名稱",
  "indexerClients.protocols": "允許的協定",
  "indexerClients.grants": "已授權的索引器",
  "indexerClients.allCategories": "允許此索引器上的所有分類",
  "indexerClients.grantAll": "授權所有索引器",
  "indexerClients.grantIndexer": "索引器",
  "indexerClients.granted": "已授權",
  "indexerClients.grantAllCategories": "所有分類",
  "indexerClients.enableRequiresKey": "啟用此用戶端前請先輪替金鑰。",
  "indexerClients.error.enableRequiresKey":
    "此用戶端的金鑰已撤銷。啟用前請先輪替金鑰。",
  "indexerClients.categories": "允許的分類",
  "indexerClients.noCategories":
    "未選取任何分類：此索引器不會向用戶端傳回任何結果。",
  "indexerClients.save": "儲存用戶端",
  "indexerClients.keyChangeWarning":
    "目前的金鑰及其擷取連結會立即失效。請以新金鑰更新工具以恢復存取。",
  "indexerClients.error.session":
    "請以您的帳號登入以管理索引器用戶端。本機 IP 略過登入不涵蓋用戶端金鑰。",
  "indexerClients.error.permissions": "管理索引器用戶端需要所有應用程式權限。",
  "indexerClients.error.key": "用戶端金鑰無效、已撤銷或已停用。",
  "indexerClients.error.unavailable": "無法使用索引器用戶端管理。",
  "indexerClients.error.missing": "此用戶端已不存在。請重新整理用戶端清單。",
  "indexerClients.error.changed":
    "此用戶端已變更。請重新整理用戶端清單，並在儲存前重新開啟它。",
  "indexerClients.error.name":
    "請輸入 1 到 120 位元組、不含控制字元的用戶端名稱。",
  "indexerClients.error.grant":
    "請各選取一次現有的個別索引器，並設定有效的分類限制。",
  "indexerClients.error.revision": "此用戶端的修訂容量已用盡。",
  "settings.proxies": "代理",
  "settings.proxyUsername": "使用者名稱",
  "settings.proxyPassword": "密碼",
  "settings.proxyCredentialsStored": "已設定憑據",
  "settings.proxyCredentialUnchanged": "保持不變",
  "settings.proxyClearCredentials": "清除已儲存的憑據",
  "settings.proxyCredentialsHelp":
    "憑據以加密方式儲存，不會再次顯示。如果代理不需要憑據，請將兩項留空。",
  "settings.proxyCredentialsStoredHelp":
    "該代理已儲存憑據。留空以保留，或輸入新值以替換。",
  "settings.proxyRemoteDns": "在代理端解析 DNS",
  "settings.proxyRemoteDnsHelp":
    "在代理端解析 DNS 即 socks5h 行為：由代理解析目標主機名，而不是本機。",
  "settings.proxiesHelp":
    "代理會為分配給它的索引器和下載使用者端轉發流量。求解器負責應答瀏覽器挑戰，標準代理是 HTTP 或 SOCKS 中轉，隧道則自行建立傳輸通道。",
  "settings.proxyFamilySolver": "求解器",
  "settings.proxyFamilyStandard": "標準",
  "settings.proxyFamilyTunnel": "隧道",
  "settings.proxyFamilyOther": "其他",
  "settings.proxyHealth": "健康狀態",
  "settings.proxyLastError": "最近錯誤",
  "settings.proxyHealthHealthy": "正常",
  "settings.proxyHealthUnhealthy": "異常",
  "settings.proxyEmpty": "尚未配置代理。",
  "settings.proxyTest": "測試",
  "settings.proxyTestTitle": "測試 {{name}}",
  "settings.proxyTestUrl": "測試 URL",
  "settings.proxyTestDescription":
    "透過已儲存的 Proxy 抓取此 URL，並顯示端點回報的公開 IP。",
  "settings.proxyTestSolverDescription":
    "要求求解器抓取此 URL 並顯示其傳出 IP。此操作僅檢查抓取功能，不會驗證挑戰求解或 Scryer 其他流量所使用的路由。",
  "settings.proxyTestRunning": "正在測試對外連線…",
  "settings.proxyTestExitIp": "Proxy 出口 IP",
  "settings.proxyTestSolverIp": "求解器出口 IP",
  "settings.proxyTestNoIp": "回應中不包含可識別的 IP。",
  "settings.proxyTimeout": "超時",
  "settings.proxyCreateNew": "連線代理",
  "settings.proxyCreate": "建立代理",
  "settings.proxyUpdate": "更新代理",
  "settings.proxyDeleteConfirmDescription": "刪除代理 {{name}}？",
  "settings.proxyValidation": "名稱和基礎 URL 為必填項。",
  "settings.proxyEndpoint": "端點",
  "settings.proxyEndpointHelp": "ssh://主機:埠。省略埠時使用 22。",
  "settings.proxyAssignment": "代理",
  "settings.proxyDirect": "直連（不使用代理）",
  "settings.proxyMissing": "代理缺失",
  "settings.proxyMissingHelp": "未找到已分配的代理。",
  "settings.proxyDisabledHelp": "已分配的代理已停用。",
  "settings.proxyDisabledSuffix": "（已停用）",
  "settings.proxyClearPassword": "清除已儲存的密碼",
  "settings.proxyTunnelAuthHelp":
    "SSH 需要使用者名稱和 Ed25519 或 ML-DSA 私鑰，不支援密碼認證。",
  "settings.proxyPrivateKey": "私鑰",
  "settings.proxyPrivateKeyHelp":
    "支援 Ed25519 和 ML-DSA (ssh-mldsa44-ed25519) 私鑰；請使用 `ssh-keygen -t mldsa44-ed25519`（OpenSSH 10.6 或更新版本）或 `ssh-keygen -t ed25519` 生成，並貼上 OpenSSH 格式的私鑰。",
  "settings.proxyPrivateKeyStored": "已設定私鑰",
  "settings.proxyPrivateKeyUnchanged": "已儲存私鑰。貼上新的私鑰即可替換。",
  "settings.proxyClearPrivateKey": "清除已儲存的私鑰",
  "settings.proxyPrivateKeyPassphrase": "私鑰口令",
  "settings.proxyPrivateKeyPassphraseHelp": "僅當私鑰受口令保護時才需要填寫。",
  "settings.proxyHostKey": "主機金鑰",
  "settings.proxyHostKeyPinnedAt": "固定於 {{time}}。",
  "settings.proxyHostKeyUnpinned":
    "尚未固定。首次連線成功時會固定伺服器的主機金鑰。",
  "settings.proxyHostKeyReset": "重設主機金鑰",
  "settings.proxyHostKeyResetDescription":
    "忘記已固定的主機金鑰。下次連線會直接信任並固定伺服器提供的金鑰，因此只有在確認伺服器金鑰確實更換時才執行。",
  "settings.proxyValidationTunnelUsername": "隧道需要使用者名稱。",
  "settings.proxyValidationTunnelAuth": "SSH 隧道需要 Ed25519 或 ML-DSA 私鑰。",
  "settings.downloadClientProxyHelp":
    "可以分配任意型別的代理。原生使用者端的請求並非由外掛發出，因此挑戰求解器對其無效。",
  "status.proxyCreated": "已建立代理。",
  "status.proxyUpdated": "已更新代理。",
  "status.proxyDeleted": "已刪除代理 {{name}}。",
  "status.proxyTestPassed": "代理測試通過。",
  "status.proxyTestFailed": "代理測試失敗。",
  "status.editingProxy": "正在編輯代理 {{name}}。",
  "status.proxyHostKeyReset":
    "已重設 {{name}} 的主機金鑰。下次連線會重新固定。",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://主機:埠。省略埠時使用 51820。",
  "settings.proxyPrivateKeyHelpWireguard":
    "WireGuard 金鑰是 32 位元組的 base64，與 `wg genkey` 輸出的完全一致（44 個字元，以 `=` 結尾）",
  "settings.proxyPeerPublicKey": "對端公鑰",
  "settings.proxyPeerPublicKeyHelp":
    "伺服器 `[Peer]` 段中的 `PublicKey` 行。公鑰本就是公開的，因此完整顯示。",
  "settings.proxyPresharedKey": "預共享金鑰",
  "settings.proxyPresharedKeyHelp":
    "可選。伺服器使用預共享金鑰時，填入 `PresharedKey` 行。",
  "settings.proxyPresharedKeyStored": "已設定預共享金鑰",
  "settings.proxyPresharedKeyUnchanged":
    "已儲存預共享金鑰。貼上新的金鑰可替換它。",
  "settings.proxyClearPresharedKey": "清除已儲存的預共享金鑰",
  "settings.proxyTunnelAddresses": "地址",
  "settings.proxyTunnelAddressesHelp":
    "`[Interface]` 段中的 `Address` 行，例如 10.6.0.2/32。每行一個，或用逗號分隔。",
  "settings.proxyTunnelDnsServers": "DNS 伺服器",
  "settings.proxyTunnelDnsServersHelp":
    "通過隧道訪問的可選解析器，每行一個或用逗號分隔。不填時只能用 IP 地址訪問目標。",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "可選，取值在 {{min}} 到 {{max}} 之間。留空則使用預設值 {{default}}。",
  "settings.proxyTunnelKeepalive": "保活間隔",
  "settings.proxyTunnelKeepaliveHelp":
    "可選，單位為秒。留空則使用預設值 {{default}}，填 0 可關閉保活。",
  "settings.proxyTunnelPublicKey": "此隧道的公鑰",
  "settings.proxyTunnelPublicKeyHelp":
    "把這一行貼上到伺服器 `[Peer]` 段的 `PublicKey` 中。",
  "settings.proxyTunnelPublicKeyPending": "儲存私鑰後生成。",
  "settings.proxyTunnelPublicKeyCopy": "複製",
  "settings.proxyImportConfig": "匯入 WireGuard 配置",
  "settings.proxyImportConfigHelp":
    "貼上 VPN 提供商給你的整份配置，或選擇 .conf 檔案，下面的欄位會據此填充。每個欄位同樣接受單獨貼上的一行。",
  "settings.proxyImportConfigApply": "填充表單",
  "settings.proxyImportConfigFile": "選擇檔案",
  "status.proxyImportConfigFilled": "已根據 WireGuard 配置填充表單。",
  "status.proxyImportConfigUnreadable": "這看起來不是 WireGuard 配置。",
  "status.proxyImportConfigFirstPeer":
    "其中有 {{count}} 個對端；只匯入了第一個。",
  "status.proxyImportConfigIgnored": "已忽略 {{keys}}，隧道代理不會使用它。",
  "settings.proxyValidationWireguardPrivateKey": "WireGuard 需要私鑰。",
  "settings.proxyValidationWireguardPeerPublicKey": "WireGuard 需要對端公鑰。",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard 至少需要一個介面地址，例如 10.6.0.2/32。",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}}看起來不是 WireGuard 金鑰：金鑰是 32 位元組的 base64，與 `wg genkey` 輸出的完全一致（44 個字元，以 `=` 結尾）。",
  "settings.proxyValidationWireguardMtu":
    "隧道 MTU 必須在 {{min}} 到 {{max}} 之間。",
  "settings.proxyValidationWireguardKeepalive":
    "保活間隔是以秒為單位的整數，填 0 可關閉。",
  "status.proxyTunnelPublicKeyCopied": "已複製公鑰。",
  "settings.qualityProfiles": "品質配置",
  "settings.downloadClients": "下載使用者端",
  "settings.mediaServers": "媒體伺服器",
  "settings.downloadClientRouting": "下載使用者端路由",
  "settings.indexerRouting": "索引器路由",
  "settings.moviesSettings": "電影設定",
  "settings.seriesSettings": "影集設定",
  "settings.animeSettings": "動漫設定",
  "facetSettings.general": "通用",
  "facetSettings.quality": "品質",
  "facetSettings.renaming": "重新命名",
  "facetSettings.routing": "路由",
  "facetSettings.scoringPersona": "評分人格",
  "facetSettings.scoringPersonaOverrideLabel": "人格覆蓋",
  "facetSettings.scoringPersonaUseDefault": "使用配置預設值",
  "facetSettings.scoringBehavior": "評分行為",
  "facetSettings.scoringBehaviorHint":
    "搜尋時版本的評分方式。由人格決定。編輯品質配置以進行精細控制。",
  "persona.trait.balanced.source": "來源：標準偏好（BluRay > WEB-DL > WeRip）",
  "persona.trait.balanced.audio": "音訊：均衡編碼器權重",
  "persona.trait.balanced.x265": "x265：4K 以下扣分",
  "persona.trait.balanced.size": "檔案大小：過大的檔案會被扣分",
  "persona.trait.balanced.remux": "Remux：預設不優先",
  "persona.trait.balanced.hdr": "HDR：Dolby Vision 和 HDR10 加分",
  "persona.trait.audiophile.source": "來源：強烈偏好 BluRay",
  "persona.trait.audiophile.audio":
    "音訊：無損編碼器高權重（TrueHD、DTS-X、FLAC）",
  "persona.trait.audiophile.x265": "x265：4K 以下強烈扣分",
  "persona.trait.audiophile.size": "檔案大小：偏好較大檔案",
  "persona.trait.audiophile.remux": "Remux：非常高的加分",
  "persona.trait.audiophile.hdr": "HDR：Dolby Vision 高度加分",
  "persona.trait.efficient.source": "來源：偏好 WEB-DL 和 WEB-Rip",
  "persona.trait.efficient.audio": "音訊：有損編碼器可接受（偏好 DDP）",
  "persona.trait.efficient.x265": "x265：所有解析度加分",
  "persona.trait.efficient.size":
    "檔案大小：偏好緊湊編碼，過大的檔案會被大幅扣分",
  "persona.trait.efficient.remux": "Remux：不優先",
  "persona.trait.efficient.hdr": "HDR：標準",
  "persona.trait.compatible.source": "來源：偏好 WEB-DL",
  "persona.trait.compatible.audio": "音訊：DDP 和 AAC 優先，支援廣泛裝置",
  "persona.trait.compatible.x265": "x265：H.264 優於 H.265",
  "persona.trait.compatible.size": "檔案大小：過大的檔案會被扣分",
  "persona.trait.compatible.remux": "Remux：不優先",
  "persona.trait.compatible.hdr": "HDR：Dolby Vision 扣分（相容性風險）",
  "settings.moviesLibrarySettings": "電影媒體設定",
  "settings.seriesLibrarySettings": "影集媒體設定",
  "libraryFilter.all": "所有媒體庫",
  "libraryFilter.selectedCount": "{{count}} 個媒體庫",
  "settings.librariesLabel": "媒體庫",
  "settings.libraryNameLabel": "媒體庫名稱",
  "settings.libraryNamePlaceholder": "兒童專區",
  "settings.libraryNewButton": "新增媒體庫",
  "settings.librarySaveAndScanButton": "儲存並掃描",
  "settings.librarySaveOnlyButton": "僅儲存",
  "settings.libraryDeleteButton": "刪除媒體庫",
  "settings.libraryDeleteConfirm":
    "確定要刪除 {{name}} 嗎？硬碟上的媒體檔案不會被移除。",
  "settings.libraryRemoveRootsTitle": "移除根目錄",
  "settings.libraryRemoveRootsConfirm":
    "移除 {{paths}} 也會從目錄中移除其下的所有作品。磁碟上的媒體檔案不會被移除。",
  "settings.libraryRemoveRootsEntry": "{{path}}（{{count}} 個作品）",
  "settings.libraryRemoveRootsEntry.one": "{{path}}（{{count}} 個作品）",
  "settings.libraryRootsRemovedTitles":
    "已儲存媒體庫。從目錄中移除的作品：{{count}}。",
  "settings.libraryEmpty": "無可用媒體庫。",
  "settings.libraryCreated": "已建立媒體庫。",
  "settings.librarySaved": "已儲存媒體庫。",
  "settings.libraryDeleted": "已刪除媒體庫。",
  "settings.librarySaveFailed": "儲存媒體庫失敗。",
  "settings.libraryDeleteFailed": "刪除媒體庫失敗。",
  "settings.libraryDeleteQueued":
    "正在刪除媒體庫。在其作品移除之前，它仍會列出。",
  "settings.libraryDeleteProgressClearing":
    "正在清除作品紀錄：{{processed}} / {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "正在移除作品：{{processed}} / {{total}}",
  "settings.librarySettingsLoadFailed": "無法載入媒體庫設定。",
  "settings.libraryRequiredAudioLabel": "必要的音訊",
  "settings.libraryEffectiveAudio": "實際生效：{{value}}",
  "settings.libraryEffectiveValue": "實際值：{{value}}",
  "settings.searchLanguages": "發行搜尋語言",
  "settings.searchLanguagesHelp":
    "也要依序搜尋的發行名稱語言。自動搜尋會依序退而使用它們；互動式搜尋會全部嘗試。",
  "settings.searchAliases": "自訂發行名稱",
  "settings.searchAliasesHelp": "以分號分隔名稱",
  "settings.libraryMetadataLanguageLabel": "中繼資料語言",
  "settings.libraryEffectiveMetadataLanguage": "實際生效：{{value}}",
  "settings.librarySeasonFoldersLabel": "季度資料夾",
  "settings.libraryEffectiveSeasonFolders": "實際生效：{{value}}",
  "settings.libraryInheritGlobal": "繼承全域預設值",
  "settings.useSeasonFoldersLabel": "使用季度資料夾",
  "settings.useSeasonFoldersHelp":
    "將分集檔案放置於其季資料夾或特別篇資料夾中。",
  "settings.libraryQualityProfileLabel": "品質設定檔",
  "settings.libraryRequestQualityProfilesLabel": "請求設定檔",
  "settings.libraryRequestQualityProfilesHelp":
    "留空以讓請求使用媒體庫的品質設定檔。",
  "settings.libraryInheritFacet": "繼承目錄預設值",
  "settings.libraryCustomRouting": "自訂媒體庫路由",
  "settings.libraryEffectiveProfile": "實際生效：{{value}}",
  "settings.libraryScoringPersonaLabel": "評分人物誌",
  "settings.libraryEffectivePersona": "實際生效：{{value}}",
  "settings.rootFoldersLabel": "根資料夾",
  "settings.rootFoldersEmpty": "未配置根資料夾。請至少新增一個路徑。",
  "settings.rootFoldersHelp":
    "根資料夾是儲存媒體的頂級目錄。標星的資料夾是新標題的預設資料夾。",
  "settings.rootFolderAdd": "新增根資料夾",
  "settings.rootFolderEdit": "編輯根資料夾",
  "settings.rootFolderConflict": "此根資料夾已被 {{libraries}} 使用。",
  "settings.rootFolderSetDefault": "設為預設",
  "settings.rootFolderInvalid": "無效",
  "settings.rootFolderInvalidTooltip": "Scryer 無法從主機瀏覽此根目錄資料夾。",
  "settings.rootFolderValidationUnavailable":
    "根目錄資料夾驗證暫時無法使用。已儲存的路徑尚未標記為無效。",
  "settings.unsavedLibraryChangesTitle": "未儲存的媒體庫變更",
  "settings.unsavedLibraryChangesConfirm":
    "放棄未儲存的媒體庫變更並離開此頁面？",
  "settings.libraryScanTitle": "媒體庫掃描",
  "settings.libraryScanButton": "掃描媒體庫",
  "settings.libraryScanRunning": "正在掃描媒體庫…",
  "settings.libraryScanSummary":
    "已匹配 {{matched}} 個，已匯入 {{imported}} 個，跳過 {{skipped}} 個，未匹配 {{unmatched}} 個。",
  "settings.libraryScanFailed": "媒體庫掃描失敗。",
  "settings.libraryScanCancel": "取消",
  "settings.libraryScanRunInBackground": "轉到後臺執行",
  "settings.libraryScanCancelFailed": "無法取消庫掃描。",
  "settings.libraryScanCanceledSummary":
    "圖書館掃描已取消。已匹配 {{matched}} 個，已匯入 {{imported}} 個，跳過 {{skipped}} 個，未匹配 {{unmatched}} 個。",
  "settings.libraryScanToastTitle": "{{facet}} 媒體庫掃描",
  "settings.libraryScanDiscovering": "正在發現標題…",
  "settings.libraryScanProgressPending": "等待發現中…",
  "settings.libraryScanProgressCalculatingTotal": "正在計算總數…",
  "settings.libraryScanProgressScannedCount": "已掃描 {{count}} 個",
  "settings.libraryScanTitleMatch": "標題匹配",
  "settings.libraryScanFilesScanned": "媒體分析",
  "settings.libraryScanNoTitleMatchNeeded": "無需標題匹配",
  "settings.libraryScanNoFilesToScan": "無需進行媒體分析",
  "settings.libraryScanAlreadyRunning": "{{facet}} 庫掃描已在執行。",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "settings.libraryScanScanningSubtitle":
    "已找到 {{count}} 部作品 · 正在分析媒體…",
  "settings.libraryScanDoneSubtitle": "掃描完成 · 共 {{count}} 部作品",
  "settings.libraryScanIssuesSubtitle": "已完成但有問題 · 共 {{count}} 部作品",
  "settings.libraryScanFailedSubtitle": "掃描失敗",
  "settings.libraryScanCanceledSubtitle": "掃描已取消",
  "settings.libraryScanBadgeDone": "完成",
  "settings.libraryScanBadgeReview": "審查",
  "settings.libraryScanBadgeFailed": "失敗",
  "settings.libraryScanBadgeCanceled": "已取消",
  "settings.libraryScanViewTitles": "檢視 {{count}} 部作品",
  "settings.libraryScanReviewUnmatched": "審查 {{count}} 個未符合項目",
  "jobs.title": "工作機會",
  "jobs.schedule": "計劃",
  "jobs.never": "永不",
  "jobs.runSummaryCompleted": "已完成",
  "jobs.runSummaryRunning": "執行中",
  "jobs.recentRuns": "最近執行",
  "jobs.loadingRecentRuns": "正在載入最近的執行...",
  "jobs.noRunsYet": "尚無執行記錄。",
  "jobs.healthCheckIssues": "健康檢查問題",
  "jobs.fullHashBackfillFailures": "無法計算雜湊的檔案",
  "jobs.fullHashBackfillFailuresMore": "…還有 {{count}} 個未列出",
  "jobs.nextRunPrefix": "下次執行：{{value}}",
  "jobs.nothingToDo": "沒有需要處理的項目，已檢查 {{value}}",
  "jobs.startedAt": "開始於 {{value}}",
  "activity.jobs.queuedAt": "加入佇列於 {{value}}",
  "jobs.completedAt": "完成於 {{value}}",
  "jobs.failedToTrigger": "觸發任務失敗",
  "jobs.column.name": "名稱",
  "jobs.column.schedule": "計劃",
  "jobs.column.nextRun": "下次執行",
  "jobs.column.lastRun": "上次執行",
  "jobs.column.status": "狀態",
  "jobs.action.run": "執行",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "此排程已不再有效，因此指令碼不會依此排程執行。請編輯指令碼以選擇新的排程。",
  "jobs.scheduleReason.unknown": "無法評估此排程，因此指令碼不會依此排程執行。",
  "jobs.action.runNow": "立即執行",
  "jobs.cancelSearchRequested":
    "已請求取消。目前的搜尋步驟完成後，其餘步驟將停止。",
  "jobs.cancelSearchNotRunning": "此搜尋已不在執行。",
  "jobs.cancelSearchFailed": "無法取消搜尋。",
  "jobs.action.runArtworkNow": "立即執行 (覆寫排程)",
  "jobs.status.idle": "空閒",
  "jobs.status.queued": "佇列中",
  "jobs.status.discovering": "發現中",
  "jobs.status.running": "執行中",
  "jobs.status.completed": "已完成",
  "jobs.status.warning": "警告",
  "jobs.status.failed": "失敗",
  "jobs.status.paused": "已暫停",
  "jobs.status.cancelling": "正在取消",
  "jobs.status.cancelled": "已取消",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "{{workspaces}} 個下載工作區保留了 {{bytes}} 位元組的已解壓縮內容",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "{{blocked}} 個下載每次嘗試都解壓縮失敗；請重試其匯入以再試一次",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "媒體庫根目錄的 .scry-ex 資料夾中有 {{unmarked}} 個項目不是由 Scryer 建立，已保留原處",
  "jobs.healthCheckReason.WEAVER_LINK_ENDED":
    "連線已被 Weaver 結束的 Weaver 下載用戶端：{{clients}} 個。",
  "jobs.healthCheckReason.WEAVER_LINK_CLIENT_REJECTED":
    "其 Weaver 不再識別 Scryer 的 Weaver 下載用戶端：{{clients}} 個。",
  "jobs.healthCheckReason.WEAVER_LINK_ADDRESS_CHANGED":
    "現在指向其他 Weaver 的 Weaver 下載用戶端：{{clients}} 個。",
  "jobs.healthCheckReason.CATALOG_FACET_UNREADABLE":
    "有 {{titles}} 個作品和 {{libraries}} 個媒體庫的媒體類型無法由此版本的 Scryer 讀取。Scryer 不會對其執行任何操作，其檔案保留原處。",
  "jobs.triggerSource.manual": "手動",
  "jobs.triggerSource.scheduledStartup": "計劃啟動",
  "jobs.triggerSource.scheduledInterval": "計劃間隔",
  "jobs.triggerSource.scheduledDaily": "每日排程",
  "jobs.triggerSource.systemInternal": "系統內部",
  "jobs.triggerSource.rule": "規則",
  "jobs.triggerSource.qualityProfile": "品質設定檔",
  "jobs.builtin.title": "工作排程",
  "jobs.custom.title": "您的工作",
  "jobs.custom.description": "依排程或隨需執行的指令碼。",
  "jobs.custom.add": "新增工作",
  "jobs.custom.addTitle": "新增工作",
  "jobs.custom.editTitle": "編輯工作",
  "jobs.custom.editorDescription":
    "撰寫指令碼或指向磁碟上的指令碼，然後選擇執行時間。",
  "jobs.custom.empty": "尚無工作。新增指令碼以依排程執行。",
  "jobs.custom.edit": "編輯工作",
  "jobs.custom.enable": "啟用工作",
  "jobs.custom.disable": "停用工作",
  "jobs.custom.disabled": "已停用",
  "jobs.custom.delete": "刪除工作",
  "jobs.custom.capturedOutput": "擷取的輸出",
  "jobs.custom.noOutput": "尚無擷取到輸出的執行。",
  "jobs.custom.started": "開始時間",
  "jobs.custom.duration": "時長",
  "jobs.custom.exitCode": "結束代碼",
  "deletePreview.counting": "正在計算要刪除的檔案...",
  "deletePreview.error": "無法準備刪除預覽。",
  "deletePreview.folderUnknown":
    "Scryer 無法確定哪個資料夾存放此作品的檔案，因此不會從硬碟刪除任何內容。",
  "deletePreview.removeFromCatalogOnly": "僅從目錄中移除",
  "deletePreview.files": "檔案",
  "deletePreview.media": "媒體",
  "deletePreview.subtitles": "字幕",
  "deletePreview.images": "影像",
  "deletePreview.other": "其他",
  "deletePreview.folders": "資料夾",
  "deletePreview.samplePaths": "示例路徑",
  "deletePreview.movedToRecycleBin": "移到資源回收筒：{{count}}",
  "deletePreview.missingOnDisk": "目錄中有但磁碟上遺失：{{count}}",
  "deletePreview.confirmPrompt": "鍵入 DELETE 以確認此刪除。",
  "settings.movieSettingsSaved": "電影設定已儲存。",
  "settings.seriesSettingsSaved": "影集設定已儲存。",
  "settings.qualityProfileSection": "品質配置",
  "settings.qualityProfileGlobalLabel": "預設品質配置（全域性）",
  "settings.qualityProfileNameRequired": "品質配置名稱為必填項。",
  "settings.qualityProfileNameDuplicate": "品質設定檔名稱不可重複。",
  "settings.qualityProfileGlobalHelp": "當分類未單獨指定時使用。",
  "settings.qualityProfileOverrideLabel": "{{category}} 品質覆蓋",
  "settings.qualityProfileOverridesLabel": "分類品質配置覆蓋",
  "settings.qualityProfileOverrideHelp":
    "使用繼承以回退到此內容類別的全域性預設值。",
  "settings.qualityProfileInheritLabel": "從全域性繼承",
  "settings.qualityProfileInheritNamed": "從全域性繼承（{{name}}）",
  "settings.qualityProfileCatalogInvalid": "品質配置目錄不是有效的 JSON。",
  "settings.qualityProfileUnknown": "未知的品質配置檔案 ID“{{id}}”。",
  "settings.qualitySettingsSaved": "品質設定已儲存。",
  "settings.audioLanguagePreferences": "音訊語言偏好",
  "settings.audioLanguagePreferencesInfo":
    "依音訊語言為釋出排序，但不會拒絕任何釋出。與必要語言不同，沒有這些語言的釋出在沒有更好選擇時仍會被取得，並在出現更好的釋出時被取代。",
  "settings.libraryAudioLanguagePreferencesHelp":
    "此媒體庫的個別設定。清單留空或選擇繼承時，會使用目錄預設值。",
  "settings.audioPreferredLanguages": "偏好語言",
  "settings.audioPreferredLanguagesHint":
    "依偏好順序排列。包含第一種語言的釋出排在只包含第二種語言的釋出之前，依此類推。不包含其中任何語言的檔案仍是升級目標。",
  "settings.audioPreferredMoveUp": "上移 {{language}}",
  "settings.audioPreferredMoveDown": "下移 {{language}}",
  "settings.audioOptionalLanguages": "選用語言",
  "settings.audioOptionalLanguagesHint":
    "有則更好。在品質相同的釋出中，包含較多這些語言的釋出勝出。",
  "settings.audioOptionalKeepSearching": "繼續搜尋選用語言",
  "settings.audioOptionalKeepSearchingHint":
    "開啟後，缺少選用語言的檔案仍是升級目標。關閉後，找到這類釋出時仍會取代，但不會主動搜尋。",
  "settings.downloadClientRoutingSaved": "下載使用者端路由已儲存。",
  "settings.downloadClientRoutingSavedFor":
    "下載為“{{name}}”儲存的使用者端路由。",
  "settings.delayProfiles": "延遲配置",
  "settings.acquisition": "獲取",
  "settings.acquisitionSaved": "獲取設定已儲存。",
  "settings.acquisitionEnabled": "自動獲取",
  "settings.acquisitionEnabledHelp":
    "在索引器中搜尋缺少和可升級的項目，追蹤 RSS 訂閱源，並處理失敗的下載。關閉後，Scryer 只在您要求時搜尋。",
  "qualityProfile.minUpgradeScoreDelta": "同級最小分數差",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "同一品質級別的資源必須比當前檔案的分數至少高出此值。",
  "qualityProfile.minMissingEpisodesForPack": "劇集包所需的最少缺失集數",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "只有當該季缺失至少這麼多集時才搜尋季包。預設 2。設為 1 時，針對單一缺失集的自動搜尋也可以選擇劇集包，這可能會下載你已有的劇集。",
  "qualityProfile.minMissingPercentForSeriesPack":
    "多季劇集包所需的最少缺失比例（%）",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "只有當劇集缺失的集數超過此百分比時才考慮多季劇集包。預設 30。設為 0 時任何缺失集都符合；設為 100 時從不選擇多季劇集包。",
  "settings.acquisitionConvergence": "搜尋排程",
  "settings.acquisitionPollIntervalSeconds": "下載檢查間隔",
  "settings.acquisitionPollIntervalSecondsHelp":
    "多久檢查一次下載用戶端中失敗的下載。變更會在 Scryer 重新啟動後生效。",
  "settings.acquisitionWalkIntervalSeconds": "媒體庫搜尋間隔",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Scryer 多久查看一次缺少和可升級的項目，並搜尋其中一部分。新增作品或變更品質配置會立即開始搜尋。",
  "settings.acquisitionWalkIntensity": "搜尋強度",
  "settings.acquisitionWalkIntensityHelp":
    "媒體庫搜尋可以使用多少機器資源。當需要的項目超過 10,000 個時，一般會自動降為安靜。積極永遠不會降級。",
  "settings.acquisitionWalkIntensity.QUIET":
    "安靜：約十分之一的時間，一次一個作品",
  "settings.acquisitionWalkIntensity.NORMAL":
    "一般：約五分之一的時間，一次兩個作品",
  "settings.acquisitionWalkIntensity.EAGER": "積極：約一半的時間，一次四個作品",
  "settings.acquisitionMaxScopesPerCycle": "每次搜尋檢查的項目數",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "一次媒體庫搜尋最多查看的需要項目數。實際送出多少次搜尋由索引器的速率限制決定。",
  "settings.stalledTorrentRecovery": "停滯種子復原",
  "settings.stalledTorrentRecoveryHelp":
    "當 Scryer 抓取的種子在下方設定的時間內沒有下載任何內容時，Scryer 會將其判定為失敗，把該發行加入封鎖清單，並尋找其他發行。下載用戶端的「移除失敗項」設定開啟時，會移除該種子及其未完成的資料；如果其做種設定檔設為永不移除，或用戶端回報該種子為私有種子，則會保留。",
  "settings.stalledTorrentTimeout": "多久後判定種子失敗",
  "settings.stalledTorrentTimeoutHelp":
    "完全沒有下載進度的時間，1 到 720 小時。",
  "settings.acquisitionReconvergeDays": "多久後再次搜尋",
  "settings.acquisitionReconvergeDaysHelp":
    "某個項目在所有索引器上搜尋過之後，由 RSS 訂閱源留意新的發行。設定天數，以便屆時仍然再次搜尋，以防訂閱源漏掉內容。設為 0 即關閉。",
  "settings.movieAvailability": "電影可用性",
  "settings.libraryMovieAvailabilityDescription":
    "為此媒體庫覆寫電影媒體類型的可用性設定。每部電影仍可設定自己的最低可用性。",
  "settings.movieAvailabilityFacetDescription":
    "自動搜尋何時開始尋找電影。每個電影媒體庫都可覆寫這些設定，每部電影也可設定自己的最低可用性。",
  "settings.movieDefaultAvailability": "預設最低可用性",
  "settings.movieDefaultAvailabilityHelp":
    "套用至每部未設定自己最低可用性的電影。",
  "settings.movieReleaseMarket": "上映市場",
  "settings.movieReleaseMarketHelp":
    "用於選擇院線、數位與實體發行日期的兩個字母 ISO-3166 國家代碼。",
  "settings.movieAvailabilityDelay": "可用性偏移（天）",
  "settings.movieAvailabilityDelayHelp":
    "負值允許提早取得；正值則延後。零表示從發行日開始。",
  "settings.movieAvailabilityStatus.available": "可用",
  "settings.movieAvailabilityStatus.waiting": "等待中",
  "settings.movieAvailabilityStatus.unknown": "不明",
  "settings.movieAvailability.known": "已知日期",
  "settings.movieAvailability.estimated": "預估日期",
  "settings.movieAvailability.reason.available": "已達到所選門檻。",
  "settings.movieAvailability.reason.release_dates_unknown": "發行日期尚未知。",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "正在重新整理所選市場的日期。",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "院線上映日期不明。",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "數位或實體發行日期不明。",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "無法讀取已知的家用發行日期。",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "依任一市場最早的數位或實體發行預估。",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "依任一市場最早院線上映後 90 天預估。",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "依任一市場最早的院線上映預估。",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "依任一市場最早的家用發行預估。",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "等待發行日期。",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "實際發行日期超出範圍。",
  "settings.delayProfileExisting": "現有延遲配置",
  "settings.delayProfileNone": "未配置延遲配置。版本將被立即抓取。",
  "settings.delayProfileCreate": "建立配置",
  "settings.delayProfileCreateNew": "建立新的延遲設定檔",
  "settings.delayProfileEdit": "編輯配置",
  "settings.delayProfileConfirmDiscardTitle": "放棄目前的延遲設定檔編輯？",
  "settings.delayProfileConfirmDiscardDescription":
    "您目前的延遲設定檔編輯內容將會遺失。",
  "settings.delayProfileDeleteConfirm": "確定要刪除此延遲設定檔嗎？",
  "settings.delayProfileNameLabel": "名稱",
  "settings.delayProfileNamePlaceholder": "例如：等待更好的品質",
  "settings.delayProfileNameRequired": "延遲配置名稱為必填項。",
  "settings.delayProfileUsenetDelay": "Usenet 延遲（分鐘）",
  "settings.delayProfileUsenetDelayHelp":
    "抓取前保留 Usenet 版本的時間。0 = 立即抓取。",
  "settings.delayProfileTorrentDelay": "Torrent 延遲（分鐘）",
  "settings.delayProfileTorrentDelayHelp":
    "抓取前保留 Torrent 版本的時間。0 = 立即抓取。",
  "settings.delayProfileProtocolModeLabel": "協議模式",
  "settings.delayProfileProtocolModeHelp":
    "延遲從索引器釋出版本的時間開始計算。首選協議會在其他條件相同的版本之間進行選擇，並控制跳過延遲的資格。",
  "settings.delayProfileProtocolMode.preferUsenet": "首選 Usenet",
  "settings.delayProfileProtocolMode.preferTorrent": "首選 Torrent",
  "settings.delayProfileProtocolMode.onlyUsenet": "僅 Usenet",
  "settings.delayProfileProtocolMode.onlyTorrent": "僅 Torrent",
  "settings.delayProfileMinAge": "最小時限（分鐘）",
  "settings.delayProfileMinAgeHelp":
    "僅限 Usenet。硬性門檻 — 比此更新的版本無論分數如何都將被保留。防止抓取不完整的 NZB。0 = 停用。",
  "settings.delayProfileBypassLabel": "跳過分數閾值",
  "settings.delayProfileBypassPlaceholder": "留空表示永不跳過",
  "settings.delayProfileBypassHelp":
    "如果首選協議的版本分數達到或超過此閾值，則無視延遲立即抓取。",
  "settings.delayProfileBypassHighestQualityLabel": "最高品質時跳過延遲",
  "settings.delayProfileBypassHighestQualityHelp":
    "如果使用首選協議，立即抓取符合條件的最高品質版本。",
  "settings.delayProfileFacetsLabel": "適用於",
  "settings.delayProfileFacetsHelp":
    "此配置適用的內容型別。全部取消選中則適用於所有型別。",
  "settings.delayProfileLibrariesLabel": "媒體庫",
  "settings.delayProfileLibrariesHelp":
    "此配置適用的媒體庫。保持全選則適用於所有媒體庫。刪除配置的最後一個媒體庫會停用該配置。",
  "settings.delayProfileUnknownLibrary": "未知媒體庫",
  "settings.delayProfileAllFacets": "全部",
  "settings.delayProfileTagsLabel": "標籤",
  "settings.delayProfileTagsPlaceholder": "逗號分隔的標籤（留空 = 預設通用）",
  "settings.delayProfileTagsHelp":
    "通過標籤匹配標題。留空表示此配置為預設通用配置。",
  "settings.delayProfilePriorityLabel": "優先順序",
  "settings.delayProfilePriorityHelp":
    "數字越小 = 優先順序越高。第一個匹配的配置生效。",
  "settings.delayProfileEnabledLabel": "啟用",
  "settings.delayProfilesSaved": "延遲配置已儲存。",
  "settings.delayProfileSaveError": "延遲配置儲存失敗。",
  "settings.seedingProfiles": "做種設定檔",
  "settings.seedingProfileExisting": "現有做種設定檔",
  "settings.seedingProfileNone":
    "未設定做種設定檔。抓取 Torrent 時不設定 Scryer 做種目標，並遵循您下載用戶端本身的限制。",
  "settings.seedingProfileCreate": "建立設定檔",
  "settings.seedingProfileCreateNew": "建立新的做種設定檔",
  "settings.seedingProfileEdit": "編輯設定檔",
  "settings.seedingProfileConfirmDiscardTitle": "放棄目前的做種設定檔編輯？",
  "settings.seedingProfileConfirmDiscardDescription":
    "您目前的做種設定檔編輯內容將會遺失。",
  "settings.seedingProfileDeleteConfirm": "確定要刪除此做種設定檔嗎？",
  "settings.seedingProfileNameLabel": "名稱",
  "settings.seedingProfileNamePlaceholder": "例如：私有 Tracker — 1.0 分享率",
  "settings.seedingProfileGoalPlaceholder": "留空以使用用戶端本身的限制",
  "settings.seedingProfileRatioLabel": "分享率",
  "settings.seedingProfileRatioHelp":
    "達到此分享率時停止做種。留空則遵循下載用戶端本身的限制。",
  "settings.seedingProfileNameRequired": "請為此設定檔輸入名稱。",
  "settings.seedingProfileRatioInvalid": "請輸入零或以上的數字，或留空。",
  "settings.seedingProfileDurationInvalid":
    "請輸入如 90m、36h、1d 12h 或 2w 的時長，或留空。",
  "settings.seedingProfileMinimumSeedersInvalid":
    "請輸入 0 或以上的整數，或留空。",
  "settings.seedingProfileSeedTimeFormatHint":
    "持續時間例如 90m、36h、1d 12h 或 2w。純數字代表分鐘。",
  "settings.seedingProfileSeedTimeLabel": "做種時間",
  "settings.seedingProfileMinimumSeedersLabel": "做種者數量下限",
  "settings.seedingProfileMinimumSeedersHelp":
    "來自使用此設定檔索引器的發行版本至少需要達到此數量的做種者才會被抓取。留空以使用系統預設值；輸入 0 關閉檢查。",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "未回報做種者數量的索引器一律符合資格。",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "僅透過下載用戶端路由項目指派的設定檔不會套用其下限：檢查在選取用戶端之前執行，因此會依序查看索引器的設定檔、從 Prowlarr 匯入的設定檔，最後是預設設定檔。",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "空白欄位繼承「預設做種者數量下限」設定，而非從 Prowlarr 匯入的值 — 將此設定檔指派給由 Prowlarr 管理的索引器將取代該匯入的下限。",
  "settings.seedingProfileMinimumSeedersPlaceholder": "留空以使用系統預設值",
  "settings.seedingProfileMinimumSeedersOffBadge": "做種者檢查已關閉",
  "settings.seedingProfileMinimumSeedersBadge": "≥ {{value}} 個做種者",
  "settings.seedingMinimumSeedersFloorLabel": "預設做種者數量下限",
  "settings.seedingMinimumSeedersFloorHelp":
    "當沒有做種設定檔涵蓋發行版本來源的索引器時套用。輸入 0 允許完全無做種者的發行版本。",
  "settings.seedingMinimumSeedersFloorSaved": "已儲存預設做種者數量下限。",
  "settings.seedingProfileSeedTimeHelp":
    "Torrent 做種達到此時長後停止做種。留空則遵循下載用戶端本身的限制。",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "Transmission 沒有總做種時間限制，因此在此處會對應至其閒置時間限制。",
  "settings.seedingProfileBehaviorColumn": "行為",
  "settings.seedingProfileSeasonPackSummary": "季度合集：{{value}}",
  "settings.seedingProfileIgnoresMinimums": "忽略 Tracker 下限",
  "settings.seedingProfileNoneAvailable":
    "尚無設定檔 — 請在「設定 → 做種設定檔」中建立一個",
  "settings.seedingProfileSeasonPackAdvanced": "季度合集進階設定",
  "settings.seedingProfileSeasonPackModeLabel": "季度合集模式",
  "settings.seedingProfileSeasonPackModeHelp":
    "選擇季度合集是繼承單集目標還是使用其專屬的做種目標。",
  "settings.seedingProfileSeasonPackInherit": "繼承單集目標",
  "settings.seedingProfileSeasonPackOverride": "覆寫季度合集目標",
  "settings.seedingProfileSeasonPackRatioLabel": "季度合集分享率",
  "settings.seedingProfileSeasonPackSeedTimeLabel": "季度合集做種時間",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "季度合集抓取的獨立做種目標。留空則遵循下載用戶端本身的限制。",
  "settings.seedingProfileHonorTrackerMinimumsLabel": "遵循 Tracker 下限",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "若 Tracker 指定了分享率或做種時間下限，至少做種至達到該下限，即使此設定檔的目標較低。",
  "settings.seedingProfilePostImportTrackingLabel": "匯入後追蹤",
  "settings.seedingProfilePostImportTrackingHelp":
    "當 Scryer 完成檔案匯入後如何處理下載項目的追蹤。",
  "settings.seedingProfilePostImportTrackingPark": "在下載用戶端中暫停/保留",
  "settings.seedingProfilePostImportTrackingHandOff": "移交給下載用戶端管理",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "已移交",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "匯入完成後立即停止由 Scryer 監控此 Torrent，將剩餘做種控制權交給下載用戶端。",
  "settings.seedingProfileGoalMetActionLabel": "達成目標時的操作",
  "settings.seedingProfileGoalMetActionHelp": "當做種目標達成後所採取的動作。",
  "settings.seedingProfileGoalMetRemoveEntry": "從用戶端移除任務（保留檔案）",
  "settings.seedingProfileGoalMetStopSeeding": "停止做種/暫停",
  "settings.seedingProfileGoalMetKeep": "保持做種",
  "settings.seedingProfileNeverRemoveLabel": "永不從用戶端移除",
  "settings.seedingProfileNeverRemoveHelp":
    "即使達成目標也絕不從下載用戶端中刪除 Torrent 項目。",
  "settings.seedingProfileNeverRemoveBadge": "永不移除",
  "settings.seedingProfileDefaultTitle": "預設做種設定檔",
  "settings.seedingProfileDefaultLabel": "預設做種設定檔",
  "settings.seedingProfileDefaultHelp":
    "當索引器未指派特定做種設定檔時套用此設定檔。",
  "settings.seedingProfileDefaultNone": "無預設（使用用戶端限制）",
  "settings.seedingProfileDefaultBadge": "預設",
  "settings.seedingProfileMissing": '遺失設定檔 "{{id}}"',
  "settings.seedingProfileSaved": "已儲存做種設定檔。",
  "settings.seedingProfileSaveError": "儲存做種設定檔失敗。",
  "settings.seedingProfileDeleted": "已刪除做種設定檔。",
  "settings.seedingProfileDeleteError": "刪除做種設定檔失敗。",
  "settings.seedingProfileDefaultSaved": "已儲存預設做種設定檔。",
  "settings.seedingProfileProwlarrManaged": "由 Prowlarr 管理",
  "settings.seedingProfileProwlarrManagedMinimum":
    "由 Prowlarr 管理 · 做種者下限 {{count}} 個",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "由 Prowlarr 管理 · 做種者下限 1 個",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "由 Prowlarr 管理 · 做種者檢查已關閉",
  "settings.seedingProfileInherit": "繼承預設",
  "settings.seedingProfileInheritProwlarrMinimum":
    "繼承預設 · Prowlarr 做種者下限 {{count}} 個",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "繼承預設 · Prowlarr 做種者下限 1 個",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "繼承預設 · Prowlarr 做種者檢查已關閉",
  "settings.seedingProfileRoutingInherit": "繼承路由設定",
  "settings.seedingProfileColumn": "做種設定檔",
  "settings.seedingProfileIndexerLabel": "{{name}} 的做種設定檔",
  "settings.seedingProfileRoutingLabel": "{{name}} 的做種設定檔",
  "settings.seedingProfileNotApplicable": "不適用",
  "status.indexerSeedingProfileSaving": "正在儲存做種設定檔…",
  "status.indexerSeedingProfileSaved": "已儲存「{{name}}」的做種設定檔。",
  "settings.mediaServersSection": "媒體伺服器",
  "settings.mediaServerCreate": "建立媒體伺服器",
  "settings.mediaServerCreateNew": "建立新的媒體伺服器",
  "settings.mediaServerUpdate": "更新媒體伺服器",
  "settings.mediaServerConfirmDiscardTitle": "放棄目前的媒體伺服器編輯？",
  "settings.mediaServerConfirmDiscardDescription":
    "您目前的媒體伺服器編輯內容將會遺失。",
  "settings.mediaServerAuthCapabilities": "驗證功能",
  "settings.mediaServerAutoAddEnabled": "自動新增已啟用",
  "settings.mediaServerRefreshOffer":
    "當 Scryer 匯入、重新命名、刪除或移動媒體時，重新整理此伺服器的媒體庫",
  "settings.mediaServerRefreshOfferHelp":
    "在「通知」中為此連線訂閱：{{events}}。你可以在那裡變更或移除。",
  "settings.mediaServerRefreshPluginMissing":
    "匯入後重新整理媒體庫需要此伺服器的通知外掛程式，但尚未安裝。如要安裝，請開啟",
  "settings.mediaServerPathMappings": "路徑對應",
  "settings.mediaServerPathMappingsHelp":
    "若媒體伺服器對媒體資料夾的檢視路徑與 Scryer 不同，請在此設定路徑對應。",
  "settings.mediaServerValidation": "媒體伺服器驗證",
  "settings.noMediaServersFound": "找不到已設定的媒體伺服器。",
  "settings.capabilities": "功能",
  "settings.credentials": "憑證",
  "settings.watchHistory": "觀看紀錄",
  "settings.watchHistoryNotRead": "尚未讀取",
  "settings.watchHistoryLastFullRead": "上次完整讀取 {{time}}",
  "settings.watchHistoryIncomplete": "上次讀取不完整",
  "settings.watchHistoryIncompleteHelp":
    "在每個已啟用的媒體伺服器都完整讀取之前，生命週期規則會將觀看紀錄視為未知。原因：{{reason}}",
  "settings.watchHistorySignalCount":
    "來自 {{accounts}} 個已連結帳號的 {{count}} 個已觀看項目",
  "settings.watchHistoryDisabled": "停用時不讀取",
  "settings.watchHistoryStale": "已過期",
  "settings.watchHistoryStaleHelp":
    "在每個已啟用的媒體伺服器近期都完整讀取之前，生命週期規則會將觀看紀錄視為未知。",
  "settings.watchSyncReason.credentialMissing": "此連線沒有儲存 API 金鑰。",
  "settings.watchSyncReason.providerUnsupported":
    "此類媒體伺服器不支援讀取觀看紀錄。",
  "settings.watchSyncReason.baseUrlInvalid":
    "此連線的基礎 URL 不是可用的位址。",
  "settings.watchSyncReason.plexServerNotSelected":
    "此連線沒有選擇 Plex 伺服器。",
  "settings.watchSyncReason.plexServerUnreachable":
    "所選的 Plex 伺服器不在帳號清單中，或沒有列出可連線的位址。",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "已連結的 Plex 帳號有伺服器無法查詢的 ID。",
  "settings.watchSyncReason.participantIdMissing":
    "已連結的帳號沒有媒體伺服器使用者 ID。",
  "settings.watchSyncReason.accessDenied": "媒體伺服器拒絕存取。",
  "settings.watchSyncReason.requestRejected": "媒體伺服器拒絕了請求。",
  "settings.watchSyncReason.requestFailed": "無法連線到媒體伺服器。",
  "settings.watchSyncReason.responseUnreadable":
    "媒體伺服器傳回了 Scryer 無法讀取的回應。",
  "settings.watchSyncReason.itemsUnreadable": "部分已觀看項目無法讀取。",
  "settings.watchSyncReason.pagingNotHonoured":
    "媒體伺服器沒有依要求分頁傳回觀看紀錄。",
  "settings.watchSyncReason.filterNotHonoured":
    "要求已觀看項目時，媒體伺服器傳回了未觀看的項目。",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "部分已觀看的電影無法對應到媒體庫中的作品。",
  "settings.watchSyncReason.unplacedFavorites":
    "部分最愛無法對應到媒體庫中的媒體，因此該帳號的最愛不視為已知。",
  "settings.watchSyncReason.storeFailed": "Scryer 無法儲存讀到的觀看紀錄。",
  "settings.watchSyncReason.sourceUnavailable": "此版本無法讀取觀看紀錄。",
  "settings.apiKeyConfigured": "API 金鑰已設定",
  "settings.apiKeyMissing": "缺少 API 金鑰",
  "settings.plexServerSelected": "已選取 Plex 伺服器",
  "settings.plexServerMissing": "缺少 Plex 伺服器",
  "settings.discoverPlexServers": "探索 Plex 伺服器",
  "settings.plexServer": "Plex 伺服器",
  "settings.plexServerDiscoveryEmpty": "找不到任何 Plex 伺服器。",
  "settings.plexServerDiscoveryRequired": "請先探索並選取 Plex 伺服器。",
  "settings.setupViaApiKey": "透過 API 金鑰設定",
  "settings.loginAsAdmin": "以管理員身分登入",
  "settings.clearSavedApiKey": "清除已儲存的 API 金鑰",
  "settings.adminUsername": "管理員使用者名稱",
  "settings.adminPassword": "管理員密碼",
  "settings.downloadClientCreate": "儲存下載使用者端",
  "settings.downloadClientCreateNew": "建立新的下載用戶端",
  "settings.downloadClientUpdate": "更新下載使用者端",
  "settings.downloadClientConfirmDiscardTitle": "放棄目前的下載用戶端編輯？",
  "settings.downloadClientConfirmDiscardDescription":
    "您目前的下載用戶端編輯內容將會遺失。",
  "settings.downloadClientUseSsl": "使用 SSL",
  "settings.downloadClientOptionalField": "{{label}}（選填）",
  "settings.downloadClientUrlBase": "URL 基礎路徑",
  "settings.downloadClientUrlPreview": "計算的基礎 URL",
  "settings.downloadClientCategory": "分類",
  "settings.downloadClientRecentPriority": "近期佇列優先順序",
  "settings.downloadClientOlderPriority": "較早佇列優先順序",
  "settings.downloadClientPriorityForce": "強制",
  "settings.downloadClientPriorityVeryHigh": "非常高",
  "settings.downloadClientPriorityHigh": "高",
  "settings.downloadClientPriorityNormal": "正常",
  "settings.downloadClientPriorityLow": "低",
  "settings.downloadClientPriorityVeryLow": "非常低",
  "settings.downloadClientPriority": "優先順序",
  "settings.downloadClientRemoveCompleted": "移除已完成",
  "settings.downloadClientRemoveFailed": "移除失敗項",
  "settings.downloadClientRemoveFailedTorrentHelp":
    "「移除失敗項」適用於在用戶端中失敗的下載。Scryer 拒絕匯入的種子一律比照已匯入的處理：做種至目標後由用戶端移除。",
  "settings.downloadClientUseSslInfo": "連線此下載使用者端時使用 SSL/TLS。",
  "settings.downloadClientFilesystemPathMapping": "檔案系統路徑對應（進階）",
  "settings.downloadClientFilesystemPathMappingHelp":
    "很少需要遠端路徑對應。只有在 Scryer 與此下載用戶端以不同的檔案系統路徑看到同一個下載資料夾時才使用。",
  "settings.downloadClientRemotePathMappings": "遠端路徑對映",
  "settings.downloadClientRemotePathMappingsHelp":
    "將下載使用者端在其容器或主機內報告的路徑對映到 Scryer 可讀取的本地路徑。每行輸入一條規則，格式為 REMOTE => LOCAL。",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "遠端路徑",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "下載用戶端回報的路徑。",
  "settings.downloadClientRemotePathMappingsLocalLabel": "本機路徑",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Scryer 在此機器上應使用的路徑。",
  "settings.downloadClientRemotePathMappingsAdd": "新增對應",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "尚未設定路徑對應。只有在 Scryer 無法讀取下載用戶端回報的路徑時才新增。",
  "settings.downloadClientRemotePathMappingsExampleLabel": "範例",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "有對應列時，遠端路徑為必填。",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "有對應列時，本機路徑為必填。",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "本機路徑必須是絕對路徑。",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "遠端路徑與此用戶端中的另一個對應重複。",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd 支援 API 金鑰或使用者名稱／密碼。若為 Decypharr，通常為主機 :8282、URL 基礎路徑 /sabnzbd、使用者名稱 = 您的 Arr URL、密碼 = 您的 Arr 權杖。",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "若為 NzbDav，請將 SAB 相容的已完成下載指向掛載的 completed-symlinks 路徑，確認 Scryer 可在本機讀取該掛載，若 NzbDav 回報不同的可見路徑，請新增遠端路徑對應。",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "For Decypharr-backed qBittorrent, use your Arr URL as the username and your Arr token as the password.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Completed-download import only works from paths Scryer can read locally. Mount Decypharr or NzbDav output paths into Scryer and add remote path mappings when the reported paths differ.",
  "settings.downloadClientNamePlaceholder": "我的下載使用者端",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "例如 api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "狀態",
  "settings.downloadClientLastError": "上次錯誤",
  "settings.downloadClientLastSeen": "上次上線於 {{time}}",
  "settings.downloadClientNoActivity": "無活動",
  "settings.downloadClientRoutingScope": "{{scope}} 的下載使用者端後設資料",
  "settings.downloadClientRoutingGloballyEnabled": "全域性啟用",
  "settings.downloadClientRoutingEnabled": "啟用",
  "settings.noDownloadClientsFound": "未找到下載使用者端。",
  "settings.indexerRoutingScope": "{{scope}} 的索引器路由",
  "settings.indexerRoutingCategories": "分類",
  "settings.indexerRoutingGloballyEnabled": "全域性啟用",
  "settings.indexerRoutingEnabled": "啟用",
  "settings.indexerRoutingCategoriesPlaceholder": "選擇分類",
  "settings.indexerRoutingNoIndexers": "未找到索引器。",
  "settings.indexerRoutingCustomCategories": "自定義程式碼",
  "settings.indexerRoutingCustomCategoryPlaceholder": "索引器 caps 中的數字 ID",
  "settings.indexerRoutingCustomCategoryAdd": "新增",
  "settings.indexerRoutingIndexerCategories": "此索引器還提供",
  "settings.indexerCategorySeries": "影集",
  "settings.indexerCategoryMovies": "電影",
  "settings.indexerCategoryOther": "其他",
  "settings.indexerCategoryForeign": "外語",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "體育",
  "settings.indexerCategoryAnime": "動漫",
  "settings.indexerCategoryDocumentary": "紀錄片",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "雜項",
  "indexerCategory.labelCategory": "分類",
  "settings.downloadClientValidation": "名稱和主機為必填項。",
  "settings.downloadClientBaseUrlRequired": "需要有效的主機和埠。",
  "settings.folderTemplateLabel": "資料夾範本",
  "settings.folderTemplatePlaceholder": "{Series Title} ({Series Year})",
  "settings.folderTemplateRequired": "資料夾範本為必填項。",
  "settings.seasonFolderTemplateLabel": "季度資料夾範本",
  "settings.seasonFolderTemplatePlaceholder": "Season {season:00}",
  "settings.seasonFolderTemplateRequired": "季度資料夾範本為必填項。",
  "settings.specialsFolderTemplateLabel": "特別篇資料夾範本",
  "settings.specialsFolderTemplatePlaceholder": "特別篇",
  "settings.specialsFolderTemplateRequired": "特別篇資料夾範本為必填項。",
  "settings.seasonFolderTemplateMustContainSeason":
    "季度資料夾範本必須包含季度標記。",
  "settings.seasonFolderValidationUnknownToken":
    "季度資料夾範本支援 {season}、作品標題、年份以及外部 ID 標記。無效的標記：{{token}}",
  "settings.folderRenameSectionTitle": "資料夾重新命名",
  "settings.folderValidationUnknownToken":
    "資料夾模板支援 {title}、{year} 和外部 ID 標記。無效標記：{{token}}",
  "settings.folderValidationEmpty": "資料夾名稱不可為空。",
  "settings.folderValidationLeafTitleToken":
    "範本中的最後一個資料夾必須包含標題或外部 ID 標記",
  "settings.folderValidationIllegalCharacter":
    "資料夾範本包含非法的檔案系統字元：{{character}}",
  "settings.renameTemplateLabel": "重新命名模板",
  "settings.renameTemplateNoExtensionTitle": "不含 {ext} 仍要儲存？",
  "settings.renameTemplateNoExtensionDescription":
    "此重新命名範本沒有 {ext} 標記。Scryer 會將每個檔案的副檔名加到名稱結尾。",
  "settings.renameTemplateNoExtensionConfirm": "仍要儲存",
  "settings.renameTemplatePlaceholder": "佔位符",
  "settings.renameTemplateRequired": "重新命名模板為必填項。",
  "settings.renameCollisionPolicyLabel": "衝突策略",
  "settings.renameCollisionPolicySkip": "跳過",
  "settings.renameCollisionPolicyError": "錯誤",
  "settings.renameCollisionPolicyReplaceIfBetter": "更好時替換",
  "settings.renameMissingMetadataPolicyLabel": "後設資料缺失策略",
  "settings.renameMissingMetadataPolicyFallbackTitle": "回退到標題",
  "settings.renameMissingMetadataPolicySkip": "跳過",
  "settings.renameSectionTitle": "檔案重新命名",
  "settings.renameReferenceTitle": "重新命名語法參考",
  "settings.renameReferenceTokens": "標記 (Tokens)",
  "settings.renameReferenceFunctions": "函式 (Functions)",
  "settings.renameReferenceFiles": "加入檔案格式",
  "settings.renameReferenceFolders": "加入資料夾格式",
  "settings.renameLiteralBracesLabel": "字面大括號",
  "settings.renameFunctionTruncateTitle": "截斷函式",
  "settings.renameFunctionOptionalGroupTitle": "選用分組",
  "settings.renameOptionalGroupDescription":
    "若分組內的標記未提供任何值，則整個選用分組將會被略過。",
  "settings.renameFunctionWhitespaceTitle": "空白處理",
  "settings.renameFunctionWhitespaceDescription":
    "控制標記與文字之間的空格替換規則。",
  "settings.renameFunctionPaddingTitle": "數字填補補零",
  "settings.renameFunctionChainTitle": "鏈結篩選條件",
  "settings.renameFunctionBracesTitle": "括號處理",
  "settings.renameTruncateFilterLabel": "截斷長度",
  "settings.renameNumberPaddingLabel": "補零位數",
  "settings.renameSpaceUnderscoreFilterLabel": "以底線替換空格",
  "settings.renameSpaceDotFilterLabel": "以點替換空格",
  "settings.renameSpaceDashFilterLabel": "以破折號替換空格",
  "settings.renameSpaceRemoveFilterLabel": "移除空格",
  "settings.renameFilterChainLabel": "篩選條件鏈",
  "settings.renameTokenTitle": "標題名稱",
  "settings.renameTokenYear": "發行年份",
  "settings.renameTokenTitleWithYear":
    "作品名稱後接年份，僅在名稱尚未以年份結尾時加上",
  "settings.renameTokenTitleWithoutYear": "移除結尾年份的作品名稱",
  "settings.renameTokenTitleWithArticle":
    "依中繼資料語言將開頭冠詞移到結尾的作品名稱",
  "settings.renameTokenTitleFirstCharacter":
    "依語言感知的冠詞排序後的第一個字母或數字；保留非拉丁字元，否則使用 _",
  "rename.namingLanguage": "命名語言：{{language}}",
  "rename.organizingFolderChanges": "變更整理用資料夾的作品：{{count}}",
  "settings.renameTokenQuality": "品質（例如 1080p）",
  "settings.renameTokenEdition": "版本（例如 導演剪輯版）",
  "settings.renameTokenImdbId": "IMDb ID",
  "settings.renameTokenTmdbId": "TMDb ID",
  "settings.renameTokenTvdbId": "TVDb ID",
  "settings.renameTokenAnidbId": "AniDB ID",
  "settings.renameTokenMalId": "MAL ID",
  "settings.renameTokenAnilistId": "AniList ID",
  "settings.renameTokenSource": "來源（例如 BluRay、WEB-DL）",
  "settings.renameTokenDynamicRange": "動態範圍（例如 HDR10、DV、HDR10+）",
  "settings.renameTokenRevision": "發行版本修訂（Proper/REPACK）",
  "settings.renameTokenIs3d": "3D 標記",
  "settings.renameTokenVideoCodec": "影片編碼器（例如 x265）",
  "settings.renameTokenAudioCodec": "音訊編碼器（例如 DTS）",
  "settings.renameTokenAudioChannels": "音訊聲道（例如 5.1）",
  "settings.renameTokenAudioLanguages": "音軌語言（例如 JPN+ENG）",
  "settings.renameTokenVideoBitDepth": "影片位元深度（例如 10）",
  "settings.renameTokenSeason": "季號",
  "settings.renameTokenSeasonOrder": "季序（敘事位置）",
  "settings.renameTokenSeasonName": "社群編號下的季名",
  "settings.renameTokenEpisode": "集號",
  "settings.renameTokenAbsoluteEpisode": "絕對集號",
  "settings.renameTokenEpisodeTitle": "集標題",
  "settings.renameTokenGroup": "釋出組",
  "settings.renameTokenExt": "副檔名",
  "settings.renameValidationUnmatchedOpen": "未匹配的左括號 '{'",
  "settings.renameValidationUnmatchedClose": "未匹配的右括號 '}'",
  "settings.renameValidationUnknownToken": "未知標記：{{token}}",
  "settings.renameValidationInvalidPadding":
    "數字填補補零必須為 0 到 240 之間的 ASCII 整數：{{padding}}",
  "settings.renameValidationInvalidFilter": "無效的標記篩選條件：{{filter}}",
  "settings.renameValidationEmpty": "重新命名模板不能為空",
  "settings.renameValidationInvalidOptionalGroup": "無效的選用分組語法。",
  "settings.renameValidationNestedOptionalGroup": "不支援巢狀選用分組。",
  "settings.renameValidationUnsupportedOptionalFallback":
    "選用後備回退語法不受支援。",
  "settings.mediaSettingsSaved": "媒體設定已儲存。",
  "rename.previewButton": "預覽重新命名",
  "rename.previewing": "預覽中…",
  "rename.applyButton": "應用重新命名",
  "rename.applying": "應用中…",
  "rename.currentPath": "當前的",
  "rename.proposedPath": "建議的",
  "rename.planSummary":
    "{{total}} 項，{{renamable}} 可重新命名，{{noop}} 無變化，{{conflicts}} 衝突，{{errors}} 錯誤",
  "rename.noRenamableFiles": "沒有檔案需要重新命名。",
  "rename.blockedFiles":
    "{{count}} 個檔案無法重新命名，將阻止此作品進行重新命名。",
  "rename.sampleNote":
    "顯示需重新命名的 {{renamable}} 個檔案中的前 {{shown}} 個。",
  "settings.sectionTitle": "設定 • {{section}}",
  "settings.generalPlaceholder": "配置語言和其他全域性偏好設定。",
  "settings.dateTimeFormatLabel": "日期與時間格式",
  "settings.dateTimeFormatLocale": "遵循瀏覽器語系",
  "settings.dateTimeFormatIso24h": "ISO 8601 (24 小時制)",
  "settings.dateTimeFormatHelp": "選擇介面中時間戳記與日期的顯示格式。",
  "settings.historyRetentionTitle": "歷史保留",
  "settings.historyRetentionHelp":
    "這會保留 Scryer 面向使用者的歷史記錄和審計軌跡。更改將在下一次清理執行時生效。",
  "settings.historyRetentionExternalHelp":
    "採集臨時資料的執行級清理仍會繼續執行，並且此設定不控制 SABnzbd、NZBGet 或 Weaver 保留的歷史記錄。",
  "settings.featuresHeader": "功能",
  "settings.languageAndFormatTitle": "語言與格式",
  "settings.apiExplorerLabel": "API 探索器",
  "settings.apiExplorerHelp": "在 Web UI 中啟用互動式 GraphQL API 探索器分頁。",
  "apiExplorer.accessMode": "存取身分",
  "apiExplorer.renameTab": "重新命名分頁",
  "apiExplorer.tabName": "分頁名稱",
  "apiExplorer.apiKey": "API 金鑰",
  "apiExplorer.oauth": "OAuth 應用程式",
  "apiExplorer.apiKeyHelp":
    "具備您的應用程式與媒體庫權限，但無互動式帳號存取權。無法使用訂閱。",
  "apiExplorer.oauthHelp":
    "僅具備您的媒體庫權限。無法存取應用程式設定與帳號操作。",
  "apiExplorer.sessionHelp": "使用您目前的登入階段。無需憑證或用戶端設定。",
  "settings.experimentalFeaturesLabel": "啟用實驗性功能",
  "settings.experimentalFeaturesHelp":
    "顯示仍在為此例項上的所有人完善的功能：在媒體庫和根目錄之間移動條目，以及生命週期規則。",
  "settings.discoveryCountryLabel": "發現所用國家/地區",
  "settings.discoveryCountryHelp":
    "用於取得發現清單與標題觀看平台的國家/地區。變更後會重新整理發現。",
  "settings.discoveryCountrySearch": "搜尋國家/地區...",
  "settings.discoveryCountryNoMatch": "找不到國家/地區",
  "settings.discoveryCountryLoadFailed":
    "無法載入發現所用的國家/地區。請重新載入頁面後再試。",
  "settings.discoveryCountrySaveFailed": "發現所用的國家/地區未儲存。",
  "settings.personalizedDiscoveryLabel": "個性化發現",
  "settings.personalizedDiscoveryHelp":
    "將你的媒體庫摘要傳送到後設資料閘道器，讓發現頁可以根據你擁有的內容推薦條目。觀看資料絕不會傳送到閘道器：你和你的使用者觀看的內容只保留在你的伺服器上。關閉後，發現頁僅使用公共資訊流。",
  "settings.hiddenSubsystemsLabel": "功能",
  "settings.hiddenSubsystemsHelp":
    "關閉這裡沒有人使用的功能，它會從所有人的選單和搜尋中移除。這只會改變顯示的內容：已設定的一切會繼續執行，不會刪除任何內容。轉碼是例外：關閉後，新的工作節點無法要求連線，Scryer 也不會在區域網路上公告自己。開啟轉碼會打開工作節點所連線的連接埠；關閉轉碼後，該連接埠要到 Scryer 重新啟動時才會關閉。",
  "settings.localNetworkAnnounceLabel": "在區域網路上公告 Scryer",
  "settings.localNetworkAnnounceHelp":
    "另一台電腦上的轉碼應用程式便可找到此 Scryer 並提供其 URL。僅在轉碼開啟時適用。Docker 中的 Scryer 通常無法以這種方式找到，請改為在應用程式中輸入其 URL。",
  "settings.adultContentAllowedLabel": "允許成人內容",
  "settings.adultContentAllowedHelp":
    "讓每位使用者自行選擇是否在探索與搜尋中顯示成人作品。使用者也必須在自己的個人檔案中開啟，否則不會向任何人顯示。已擁有的作品不受影響。",
  "settings.disabledFacetsLabel": "媒體類型",
  "settings.disabledFacetsHelp":
    "為所有人關閉某個媒體類型。它會從導覽、探索、搜尋與選擇器中消失，其搜尋、掃描與重新整理也會停止。已擁有的作品仍可存取。",
  "settings.disabledFacetsLastEnabled": "至少必須保持一種媒體類型開啟。",
  "settings.thediscdbLookupLabel": "向 TheDiscDB 查詢 Blu-ray 上哪個標題是正片",
  "settings.thediscdbLookupHelp":
    "當自動匯入的是 Blu-ray 光碟資料夾時，Scryer 會把根據光碟影片檔案大小產生的指紋傳送給第三方服務 TheDiscDB，以確定哪個標題是正片。不會傳送有關媒體庫或光碟的其他任何資訊。",
  "settings.srrdbFilenameRecoveryLabel": "通過 srrdb.com 恢復混淆的檔名",
  "settings.srrdbFilenameRecoveryHelp":
    "當來自 SABnzbd 或 NZBGet 的自動匯入包含名稱被混淆的影片檔案時，Scryer 會將每個檔案的 CRC-32 校驗和與大小發送到第三方服務 srrdb.com，以查詢原始檔名。不會發送有關你的媒體庫或該檔案的其他任何資訊。硬碟上的檔案永遠不會被重新命名。",
  "discovery.personalizedDisabled": "此例項已關閉個性化發現。",
  "discovery.browseBy.action": "動作",
  "discovery.browseBy.adventure": "冒險",
  "discovery.browseBy.comedy": "喜劇",
  "discovery.browseBy.crime": "犯罪",
  "discovery.browseBy.documentary": "紀錄片",
  "discovery.browseBy.drama": "劇情",
  "discovery.browseBy.family": "家庭",
  "discovery.browseBy.fantasy": "奇幻",
  "discovery.browseBy.history": "歷史",
  "discovery.browseBy.horror": "恐怖",
  "discovery.browseBy.mystery": "懸疑",
  "discovery.browseBy.romance": "愛情",
  "discovery.browseBy.science-fiction": "科幻",
  "discovery.browseBy.thriller": "驚悚",
  "discovery.browseBy.war": "戰爭",
  "discovery.browseBy.western": "西部",
  "discovery.browseBy.sports": "運動",
  "discovery.browseBy.supernatural": "超自然",
  "discovery.browseBy.coming-of-age": "成長",
  "discovery.browseBy.found-family": "羈絆家人",
  "discovery.browseBy.revenge": "復仇",
  "discovery.browseBy.heist": "搶案",
  "discovery.browseBy.time-travel": "時空旅行",
  "discovery.browseBy.dystopia": "反烏托邦",
  "discovery.browseBy.cyberpunk": "賽博龐克",
  "discovery.browseBy.superhero": "超級英雄",
  "discovery.browseBy.vampire": "吸血鬼",
  "discovery.browseBy.zombie": "殭屍",
  "discovery.browseBy.survival": "生存",
  "discovery.browseBy.space": "太空",
  "discovery.browseBy.detective": "偵探",
  "discovery.browseBy.organized-crime": "組織犯罪",
  "discovery.browseBy.period-drama": "古裝劇",
  "discovery.browseBy.psychological": "心理",
  "discovery.browseBy.mythology": "神話",
  "discovery.browseBy.isekai": "異世界",
  "discovery.browseBy.mecha": "機甲",
  "discovery.browseBy.martial-arts": "武術",
  "discovery.browseBy.music": "音樂",
  "discovery.browseBy.workplace": "職場",
  "discovery.browseBy.medical": "醫療",
  "discovery.browseBy.military": "軍事",
  "discovery.browseBy.spy": "間諜",
  "discovery.browseBy.royal-politics": "宮廷權謀",
  "discovery.browseBy.first-love": "初戀",
  "discovery.browseBy.forbidden-love": "禁忌之戀",
  "discovery.browseBy.lgbtq": "LGBTQ+",
  "discovery.browseBy.samurai": "武士",
  "discovery.browseBy.magical-girl": "魔法少女",
  "discovery.browseBy.genreHeading": "依類型瀏覽",
  "discovery.browseBy.themeHeading": "依主題瀏覽",
  "discovery.browseBy.titleCount": "{{count}} 個作品",
  "discovery.railScroll.right": "{{heading}}：向右捲動",
  "discovery.railScroll.left": "{{heading}}：向左捲動",
  "discovery.section.seeAll": "查看全部",
  "discovery.section.seeAllLabel": "查看全部：{{section}}",
  "discovery.section.backToDiscovery": "返回探索",
  "discovery.section.titleCount": "{{count}} 個作品",
  "discovery.section.sortLabel": "排序方式",
  "discovery.section.sort.relevance": "相關性",
  "discovery.section.sort.popularity": "熱門程度",
  "discovery.section.sort.rating": "評分",
  "discovery.section.sort.releaseDate": "發行日期",
  "discovery.section.sort.title": "標題",
  "discovery.section.hideOwned": "隱藏已擁有",
  "discovery.section.hideRequested": "隱藏已請求",
  "discovery.section.empty": "沒有符合這些篩選條件的作品。",
  "discovery.section.loadMore": "載入更多",
  "discovery.panel.inLibrary": "已在你的媒體庫中",
  "discovery.panel.watchTrailer": "觀看預告片",
  "discovery.panel.trailer": "預告片",
  "discovery.panel.playTrailer": "播放 {{title}} 的預告片",
  "discovery.panel.openTrailer": "在新分頁中開啟",
  "discovery.panel.noTrailer": "此標題尚無預告片資訊。",
  "discovery.panel.noWatchOffers":
    "你所在的國家或地區尚無串流、租借或購買資訊。",
  "discovery.panel.noCast": "此標題尚無演員資訊。",
  "discovery.panel.mediaFailed": "無法載入演員、預告片和觀看平台。",
  "discovery.panel.relatedFailed": "無法載入相似標題。",
  "discovery.panel.noRelated": "尚無已知的相似標題。",
  "discovery.panel.becauseOf": "因 {{titles}} 而推薦",
  "discovery.panel.partOfCollection": "屬於 {{collection}}",
  "discovery.panel.detailFailed": "無法載入此標題的更多資訊。",
  "discovery.panel.seasonCount": "{{count}} 季",
  "discovery.panel.titleUnavailable": "發現中尚無此標題的詳細資訊。",
  "discovery.panel.collectionFilms": "{{collection}} 的其他電影",
  "discovery.panel.collectionFilmsFailed": "無法載入其他電影。",
  "discovery.panel.whereToWatch": "觀看平台",
  "discovery.panel.watchStream": "串流",
  "discovery.panel.watchRent": "租借",
  "discovery.panel.watchBuy": "購買",
  "discovery.panel.watchAttribution": "上架平台資料來自 JustWatch。",
  "discovery.section.preferenceSaveFailed": "無法儲存格狀檢視偏好設定。",
  "discovery.rail.becauseYouLike.action": "因為您喜歡動作",
  "discovery.rail.becauseYouLike.adventure": "因為您喜歡冒險",
  "discovery.rail.becauseYouLike.comedy": "因為您喜歡喜劇",
  "discovery.rail.becauseYouLike.crime": "因為您喜歡犯罪",
  "discovery.rail.becauseYouLike.documentary": "因為您喜歡紀錄片",
  "discovery.rail.becauseYouLike.drama": "因為您喜歡劇情",
  "discovery.rail.becauseYouLike.family": "因為您喜歡家庭作品",
  "discovery.rail.becauseYouLike.fantasy": "因為您喜歡奇幻",
  "discovery.rail.becauseYouLike.history": "因為您喜歡歷史",
  "discovery.rail.becauseYouLike.horror": "因為您喜歡恐怖",
  "discovery.rail.becauseYouLike.mystery": "因為您喜歡懸疑",
  "discovery.rail.becauseYouLike.romance": "因為您喜歡愛情",
  "discovery.rail.becauseYouLike.science-fiction": "因為您喜歡科幻",
  "discovery.rail.becauseYouLike.thriller": "因為您喜歡驚悚",
  "discovery.rail.becauseYouLike.war": "因為您喜歡戰爭故事",
  "discovery.rail.becauseYouLike.western": "因為您喜歡西部片",
  "discovery.rail.becauseYouLike.sports": "因為您喜歡運動故事",
  "discovery.rail.becauseYouLike.supernatural": "因為您喜歡超自然",
  "discovery.rail.becauseYouLike.coming-of-age": "因為您喜歡成長故事",
  "discovery.rail.becauseYouLike.found-family": "因為您喜歡擬家庭故事",
  "discovery.rail.becauseYouLike.revenge": "因為您喜歡復仇故事",
  "discovery.rail.becauseYouLike.heist": "因為您喜歡劫案",
  "discovery.rail.becauseYouLike.time-travel": "因為您喜歡時間旅行",
  "discovery.rail.becauseYouLike.dystopia": "因為您喜歡反烏托邦",
  "discovery.rail.becauseYouLike.cyberpunk": "因為您喜歡賽博龐克",
  "discovery.rail.becauseYouLike.superhero": "因為您喜歡超級英雄",
  "discovery.rail.becauseYouLike.vampire": "因為您喜歡吸血鬼",
  "discovery.rail.becauseYouLike.zombie": "因為您喜歡殭屍",
  "discovery.rail.becauseYouLike.survival": "因為您喜歡生存故事",
  "discovery.rail.becauseYouLike.space": "因為您喜歡太空冒險",
  "discovery.rail.becauseYouLike.detective": "因為您喜歡偵探故事",
  "discovery.rail.becauseYouLike.organized-crime": "因為您喜歡組織犯罪",
  "discovery.rail.becauseYouLike.period-drama": "因為您喜歡古裝劇",
  "discovery.rail.becauseYouLike.psychological": "因為您喜歡心理故事",
  "discovery.rail.becauseYouLike.mythology": "因為您喜歡神話",
  "discovery.rail.becauseYouLike.isekai": "因為您喜歡異世界",
  "discovery.rail.becauseYouLike.mecha": "因為您喜歡機甲",
  "discovery.rail.becauseYouLike.martial-arts": "因為您喜歡武術",
  "discovery.rail.becauseYouLike.music": "因為您喜歡音樂故事",
  "discovery.rail.becauseYouLike.workplace": "因為您喜歡職場故事",
  "discovery.rail.becauseYouLike.medical": "因為您喜歡醫療劇",
  "discovery.rail.becauseYouLike.military": "因為您喜歡軍旅故事",
  "discovery.rail.becauseYouLike.spy": "因為您喜歡間諜故事",
  "discovery.rail.becauseYouLike.royal-politics": "因為您喜歡宮廷權謀",
  "discovery.rail.becauseYouLike.first-love": "因為您喜歡初戀故事",
  "discovery.rail.becauseYouLike.forbidden-love": "因為您喜歡禁忌之戀",
  "discovery.rail.becauseYouLike.lgbtq": "因為您喜歡 LGBTQ+ 故事",
  "discovery.rail.becauseYouLike.samurai": "因為您喜歡武士",
  "discovery.rail.becauseYouLike.magical-girl": "因為您喜歡魔法少女",
  "settings.keepHistoryForever": "永久保留歷史記錄",
  "settings.historyRetentionDaysHeader": "歷史記錄保留時長",
  "settings.historyRetentionDaysSuffix": "天",
  "settings.securitySessionDurationSuffix": "天",
  "settings.generalSaved": "已儲存一般設定。",
  "settings.verificationDepthHelp":
    "Scryer 在動原始檔之前，對複製出的檔案核對得有多嚴格。",
  "settings.verificationDepthLabel": "校驗深度",
  "settings.verificationDepthFull": "完整回讀",
  "settings.verificationDepthFullHelp":
    "完整回讀副本，並與複製過程中計算的校驗和比對。",
  "settings.verificationDepthQuick": "快速檢查（預設）",
  "settings.verificationDepthQuickHelp":
    "比對檔案大小以及首尾抽樣內容。更快，但保證更弱。",
  "settings.verificationDepthSaved": "校驗深度已儲存。",
  "settings.uiSaved": "已儲存介面設定。",
  "settings.historyRetentionValidation":
    "除非永久保留歷史記錄，否則歷史保留天數必須至少為 1。",
  "settings.imageCacheTitle": "圖片快取",
  "settings.imageCacheMaxSizeLabel": "快取大小上限",
  "settings.imageCacheMbSuffix": "MiB",
  "settings.imageCacheEnvOverride": "由環境變數覆寫",
  "settings.imageCacheMaxSizeValidation": "快取大小上限必須是正整數。",
  "settings.clearImageCache": "清除圖片快取",
  "settings.clearingImageCache": "正在清除圖片快取…",
  "settings.imageCacheClearQueued": "已排入清除圖片快取作業。",
  "settings.pluginHttpTrustTitle": "外掛程式 HTTP CA 憑證",
  "settings.pluginHttpTrustAdvancedLabel": "進階 TLS 設定",
  "settings.pluginHttpTrustStoredCount": "已儲存 {{count}} 個自訂憑證",
  "settings.pluginHttpTrustDescription":
    "上傳自訂 CA 憑證，以允許外掛程式透過 HTTPS 連線至具有自簽憑證的內部服務。",
  "settings.pluginHttpTrustWarningTitle": "憑證信任警告",
  "settings.pluginHttpTrustWarningBody":
    "信任未驗證的根憑證可能會使您的連線暴露於中間人攻擊之中。請僅新增受信任的 CA 憑證。",
  "settings.pluginHttpTrustUploadButton": "上傳憑證",
  "settings.pluginHttpTrustClearButton": "清除所有自訂憑證",
  "settings.pluginHttpTrustEmpty": "尚未設定任何自訂 CA 憑證。",
  "settings.pluginHttpTrustEntryLabel": "憑證項目",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "上傳內容中缺少有效的 PEM 憑證。",
  "settings.pluginHttpTrustUploadTrailingText":
    "憑證資料後方包含無法識別的文字。",
  "settings.pluginHttpTrustUploadInvalidCertificate": "無效的 X.509 憑證。",
  "settings.pluginHttpTrustUploadReadError": "讀取憑證檔案失敗。",
  "settings.languageChangeTitle": "更改語言",
  "settings.languageChangeWarning":
    "更改為 {{language}} 將以新語言重新下載庫中所有標題的後設資料（名稱、描述、排序標題）。這可能需要幾分鐘的時間，具體取決於您的庫大小。介面將立即改變。",
  "settings.languageChangeConfirm": "更改語言",
  "settings.metadataRehydrationStarted": "後設資料補充開始。標題將在後臺更新。",
  "settings.metadataLanguageMismatch":
    "標題和簡介目前以此語言取得：{{current}}",
  "settings.metadataLanguageApply": "將{{language}}用於後設資料",
  "theme.label": "主題",
  "theme.light": "淺色",
  "theme.dark": "深色",
  "theme.system": "系統",
  "search.globalPlaceholder": "搜尋電影、劇集、動漫和設定…",
  "search.globalPlaceholderNoLibrary": "搜尋電影、劇集、動漫、設定和操作…",
  "search.overlayPlaceholder": "搜尋電影、劇集、動漫、媒體庫和導航…",
  "search.overlayPlaceholderNoLibrary": "搜尋電影、劇集、動漫、設定和操作…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "全域性搜尋",
  "search.subtitle": "搜尋電影、劇集、動漫、媒體庫和導航。",
  "search.subtitleNoLibrary": "搜尋電影、劇集、動漫、設定和操作。",
  "search.subtitleWithQuery": "“{{query}}”的結果",
  "search.statusLoading": "正在搜尋“{{query}}”…",
  "search.statusResultOne": "“{{query}}”的 1 個結果",
  "search.statusResultOther": "“{{query}}”的 {{count}} 個結果",
  "search.statusNoResults": "沒有匹配“{{query}}”的結果",
  "search.tabAll": "全部",
  "search.tabLibrary": "媒體庫中",
  "search.inLibrary": "媒體庫中",
  "search.actionsAndSettings": "操作和設定",
  "search.alreadyInCollection": "已在你的收藏中",
  "search.resultCountOne": "1 個結果",
  "search.resultCountOther": "{{count}} 個結果",
  "search.monitored": "已監控",
  "search.unmonitored": "未監控",
  "search.view": "檢視",
  "search.viewAll": "檢視全部",
  "search.add": "新增",
  "search.addToAnotherLibrary": "新增到另一個媒體庫",
  "search.requestForAnotherLibrary": "為另一個媒體庫請求",
  "search.chooseLibraryToView": "選擇在哪個媒體庫中檢視 {{name}}",
  "search.footerTip": "找不到？試試其他關鍵詞或檢查你的索引器。",
  "search.searchTips": "搜尋提示",
  "search.tipTitles": "按電影、劇集、動漫標題、目錄、設定項或操作名稱搜尋。",
  "search.tipTitlesNoLibrary": "按電影、劇集、動漫標題、設定項或操作名稱搜尋。",
  "search.tipTabs": "使用標籤將結果縮小到媒體庫、導航或某個目錄型別。",
  "search.tipTabsNoLibrary": "使用標籤將結果縮小到導航或某個目錄型別。",
  "search.tipIndexers":
    "在索引器中查詢後設資料結果之外的標題前，先嚐試更寬泛的詞。",
  "search.noMatchesFor": "沒有匹配“{{query}}”的結果",
  "search.emptyHint": "試試其他電影、劇集、動漫、目錄名稱、設定項或操作。",
  "search.emptyHintNoLibrary": "試試其他電影、劇集、動漫、設定項或操作。",
  "search.minimumQueryTitle": "繼續輸入",
  "search.minimumQueryHint": "輸入至少 2 個字元以搜尋媒體庫和後設資料。",
  "search.minimumQueryHintNoLibrary": "輸入至少 2 個字元以搜尋後設資料。",
  "search.noCatalogMatches": "暫無已管理的目錄匹配。",
  "search.noMetadataMatches": "此部分暫無後設資料匹配。",
  "search.alreadyCataloged": "已在目錄中",
  "search.cataloged": "已入目錄",
  "search.unavailable": "不可用",
  "search.configureAdd": "配置新增選項",
  "search.addConfigLibrary": "媒體庫",
  "search.addConfigQualityProfile": "品質配置",
  "search.addConfigInheritLibrary": "繼承媒體庫設定",
  "search.addConfigRootFolder": "根資料夾",
  "search.addConfigSeasonFolder": "季資料夾",
  "search.addConfigMinAvailabilityNoReleaseDate":
    "尚不知道發行日期。自動搜尋會等到有日期時才開始。",
  "search.addConfigMonitorType": "監控型別",
  "search.addConfigNoQualityProfiles": "未配置品質配置。",
  "search.seasonFolder.enabled": "啟用",
  "search.seasonFolder.disabled": "停用",
  "search.monitorType.monitored": "已監控",
  "search.monitorType.unmonitored": "未監控",
  "search.monitorType.futureEpisodes": "未來集數",
  "search.monitorType.missingAndFutureEpisodes": "缺失 + 未來集數",
  "search.monitorType.allEpisodes": "所有集數",
  "search.monitorType.firstSeason": "第一季",
  "search.monitorType.pilot": "試播集",
  "search.monitorType.allSeasonPilots": "每季第一集",
  "search.monitorType.none": "無",
  "search.monitorType.advanced": "進階",
  "monitorSelection.seasons": "季度",
  "monitorSelection.seriesMovies": "影集關聯電影",
  "monitorSelection.specials": "特別篇",
  "monitorSelection.season": "第 {{number}} 季",
  "monitorSelection.seasonNamed": "第 {{number}} 季：{{name}}",
  "monitorSelection.selectAll": "全選",
  "monitorSelection.clear": "清除",
  "monitorSelection.retry": "重試",
  "monitorSelection.loading": "正在載入季度…",
  "monitorSelection.loadFailed": "無法載入此作品的季度。",
  "monitorSelection.noSeasons": "此作品未返回任何季度。",
  "monitorSelection.unavailable":
    "進階監控需要 TVDB 相符項目，但此結果中沒有。",
  "monitorSelection.emptyHint": "請至少選取一個季度或關聯電影。",
  "monitorSelection.summaryPrefix": "已請求：{{selection}}",
  "monitorSelection.summaryMovies": "電影：{{movies}}",
  "search.adding": "新增中…",
  "search.request": "請求",
  "search.requesterPrompt": "搜尋想看的內容…",
  "search.requesterHint": "輸入片名中的至少 2 個字元，然後請求你想看的內容。",
  "search.requesterNoMatches": "找不到？請檢查拼字或嘗試其他片名。",
  "search.requesting": "請求中…",
  "search.facetMovie": "電影",
  "search.facetSeries": "影集",
  "search.facetAnime": "動漫",
  "search.metadataSearch": "後設資料搜尋",
  "toast.catalogAdded": "已新增到目錄",
  "toast.catalogAddedAutoSearch": "已加入自動搜尋佇列。",
  "toast.releaseGrabbed": "已抓取發行版本",
  "toast.titleImported": "作品已匯入",
  "toast.viewInCatalog": "在目錄中檢視",
  "toast.viewInActivity": "在活動中檢視",
  "label.back": "返回",
  "label.close": "關閉",
  "label.copy": "複製",
  "label.copied": "已複製",
  "label.dismiss": "關閉",
  "pwa.offline": "您處於離線狀態。部分功能可能不可用。",
  "pwa.updateAvailable": "Scryer 新版本已就緒。重新載入頁面即可使用。",
  "pwa.reload": "重新載入",
  "pwa.installApp": "安裝 Scryer",
  "pwa.iosInstallHint": "點選共享按鈕並選擇“新增到主螢幕”進行安裝。",
  "smgUpgrade.deprecatedTitle": "建議更新 Scryer",
  "smgUpgrade.deprecatedBody":
    "此 Scryer 版本即將停止支援。請儘速升級以繼續使用 Scryer。",
  "smgUpgrade.blockedTitle": "需要更新 Scryer",
  "smgUpgrade.blockedBody":
    "此 Scryer 版本已不再受支援。請立即升級以繼續使用 Scryer。",
  "smgUpgrade.minimumVersion": "最低支援版本：{{version}}",
  "smgUpgrade.deadline": "支援截止日期：{{date}}",
  "smgUpdate.title": "有可用的 Scryer 更新",
  "smgUpdate.body": "您目前的版本為 {{current}}。最新版本為 {{latest}}。",
  "smgUpdate.releaseNotes": "版本說明",
  "title.addAndQueue": "新增標題並加入佇列",
  "title.addToCatalog": "新增到目錄",
  "title.name": "標題名稱",
  "title.namePlaceholder": "通過標題搜尋 TVDB",
  "title.facet": "型別",
  "title.manageMovies": "管理電影",
  "title.manageSeries": "管理影集",
  "title.manageAnime": "管理動漫",
  "title.monitored": "已監控",
  "title.unmonitored": "未監控",
  "title.ended": "已完結",
  "title.continuing": "仍在繼續",
  "title.upcoming": "即將播出",
  "title.backToFacet": "返回 {{facet}}",
  "title.notFound": "未找到該標題。",
  "title.noPoster": "無海報",
  "title.addedAt": "添加於 {{date}}",
  "title.monitorAction": "監控",
  "title.unmonitorAction": "取消監控",
  "title.renameAction": "重新命名",
  "title.moveAction": "移動",
  "title.filterPlaceholder": "過濾管理的標題",
  "title.loading": "未載入資料",
  "title.noManaged": "此部分沒有標題。",
  "title.statusTemplate": "已載入 {{count}} 個標題。",
  "title.contextPanelTitle": "標題詳情",
  "title.contextTitleList": "作品清單",
  "title.contextListDisclosure": "清單",
  "title.showTitleList": "顯示清單",
  "title.sortBy": "排序方式",
  "title.sortAscending": "遞增",
  "title.sortDescending": "遞減",
  "title.sameFilmAsSeriesMovie": "也作為影集 {{titles}} 的電影追蹤。",
  "title.sameFilmAsMovieTitle": "也作為電影追蹤：{{titles}}。",
  "title.sameFilmBeforeAdd": "已作為影集 {{titles}} 的電影追蹤。",
  "title.sameFilmMarker": "也作為電影追蹤",
  "title.hideTitleList": "隱藏清單",
  "title.contextForYouTitle": "從你的資料庫推薦",
  "title.contextForYouTop": "熱門",
  "title.contextPopular": "熱門",
  "title.contextForYouTopMoviesThisWeek": "本週熱門電影",
  "title.contextForYouTopSeriesThisWeek": "本週熱門影集",
  "title.contextForYouTopAnimeThisWeek": "本週熱門動畫",
  "title.contextForYouGenre": "因為你喜歡 {{genre}}",
  "title.contextForYouTag": "因為您喜歡 {{tag}}",
  "title.contextForYouAcclaimed": "好評佳作 - 不在您的媒體庫中",
  "title.contextForYouCompleteCollection": "補齊系列作品",
  "title.contextForYouReasonTop": "高契合度媒體庫配對",
  "title.contextForYouReasonWeekly": "每週媒體庫熱度推薦",
  "title.contextForYouReasonGenre": "符合您的 {{genre}} 偏好書架",
  "title.contextForYouReasonTag": "符合您的 {{tag}} 標籤架",
  "title.contextForYouReasonAcclaimed": "高評價且不在您的媒體庫中",
  "title.contextForYouReasonCollection": "您已擁有之合輯的一部分",
  "title.contextForYouEmptyTitle": "還沒有推薦",
  "title.contextForYouEmptyBody": "新增或掃描標題以構建此資料庫檢視。",
  "title.topBilledCast": "主要演員",
  "title.dubCast": "配音演員",
  "title.dubCastLanguage": "語言",
  "title.contextMoreLikeThis": "相似標題",
  "title.contextBlockedReleases": "已封鎖的發行版本",
  "title.clearBlockedRelease": "從封鎖名單中移除 {{releaseName}}",
  "title.clearBlockedReleaseHint": "從封鎖名單中移除此版本，以便再次抓取",
  "title.markedBadFile": "已標記為不良",
  "title.badFileEntry": "不良檔案（{{size}}）",
  "title.unmarkBadFile": "取消將 {{releaseName}} 標記為不良檔案",
  "title.unmarkBadFileAction": "取消不良標記",
  "title.unmarkBadFileHint": "取消此檔案的標記，讓相同內容可以再次匯入。",
  "title.contextAdded": "已新增",
  "title.columns": "直欄",
  "title.toggleColumns": "切換欄位顯示",
  "title.table.groupCore": "核心",
  "title.table.groupRatings": "評分",
  "title.table.groupMedia": "媒體",
  "title.table.groupOperational": "運作",
  "title.table.facet": "型別",
  "title.table.library": "媒體庫",
  "title.table.monitored": "已監控",
  "title.table.qualityTier": "品質",
  "title.table.profile": "配置",
  "title.table.episodes": "劇集",
  "title.table.year": "年份",
  "title.table.runtime": "片長",
  "title.table.avgRuntime": "平均片長",
  "title.table.episodeProgressTooltip": "{{owned}} / {{total}} 集",
  "title.table.episodeProgressExpectedTooltip":
    "{{onDisk}} / {{expected}} 集（共 {{total}} 集）",
  "title.table.status": "狀態",
  "title.table.root": "根目錄",
  "title.table.popularity": "熱門度",
  "title.table.resolution": "解析度",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "音訊編碼",
  "title.table.size": "大小",
  "title.viewModeToggle": "檢視模式",
  "title.viewModeCompact": "緊湊",
  "title.viewModePosterTable": "列表",
  "title.viewModePoster": "海報檢視",
  "title.viewModeGraph": "圖譜檢視",
  "libraryGraph.regionLabel": "媒體庫圖譜",
  "libraryGraph.resetView": "調整圖譜大小",
  "libraryGraph.clustersLabel": "群集",
  "libraryGraph.clusterAroundTitle": "{{title}} 周邊",
  "libraryGraph.unplaced": "未歸類的作品",
  "libraryGraph.collapsedCluster": "{{name}}（{{count}} 部作品）",
  "libraryGraph.linkedBy": "關聯原因",
  "libraryGraph.empty": "此檢視中的作品尚未納入媒體庫圖譜。",
  "libraryGraph.edgeKind.semantic": "相似",
  "libraryGraph.edgeKind.sequel": "續集",
  "libraryGraph.edgeKind.prequel": "前傳",
  "libraryGraph.edgeKind.coWatch": "常被一起觀看",
  "libraryGraph.edgeKind.relation": "相關",
  "libraryGraph.edgeKind.affinity": "共同興趣：{{label}}",
  "libraryGraph.edgeKind.sharedTaste": "共同興趣",
  "libraryGraph.edgeKind.other": "已關聯",
  "libraryGraph.edgeKind.recommendation": "推薦",
  "libraryGraph.notBuilt": "媒體庫圖譜尚未建立。",
  "libraryGraph.builtByDiscoverySync": "圖譜由「探索同步」工作建立。",
  "discovery.refusal.neighborTargetKeyUnsupported": "無法進一步探索此作品。",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "此作品與這個媒體庫的媒體類型不符，無法在此探索。",
  "libraryGraph.moreLikeThisEmpty": "目前沒有類似作品。",
  "libraryGraph.backToOverview": "返回總覽",
  "libraryGraph.findingMoreLikeThis": "正在尋找相似作品…",
  "libraryGraph.reason.recommendedBy": "{{sources}} 推薦",
  "libraryGraph.reason.similarOn": "{{sources}} 相似",
  "libraryGraph.reason.shares": "共同點：{{terms}}",
  "libraryGraph.recommendationGroupsLabel": "推薦分組",
  "libraryGraph.notInLibrary": "不在你的媒體庫",
  "libraryGraph.inLibrary": "在你的媒體庫",
  "libraryGraph.focusedOutsideLibrary": "{{title}}，不在你的媒體庫",
  "libraryGraph.trailLabel": "已探索",
  "libraryGraph.canvasLabel":
    "媒體庫圖譜。使用方向鍵在同一群組的作品間移動，按 Enter 開啟。",
  "title.bulkSelectionCount": "已選取 {{count}} 部",
  "title.bulkSelectionPanelTitle": "批次選取",
  "title.bulkEditTitle": "編輯選取的作品",
  "title.bulkEditDescription": "將變更套用至 {{count}} 部選取的作品。",
  "title.bulkDeleteTitle": "刪除選取的作品",
  "title.bulkDeleteDescription": "從目錄中移除 {{count}} 部選取的作品。",
  "title.bulkRenameTitle": "重新命名選取的作品",
  "title.bulkRenameDescription": "預覽並套用 {{count}} 部選取作品的重新命名。",
  "title.selectTitle": "選取 {{name}}",
  "title.menuOpen": "開啟",
  "title.menuSelect": "選取",
  "title.menuDeselect": "取消選擇",
  "title.menuActionsFor": "{{name}} 的操作",
  "title.selectAllTitles": "全選所有可見作品",
  "title.seasonMonitored": "季度監控中",
  "title.episodeMonitored": "集監控中",
  "title.seriesMovieMonitored": "系列電影監控中",
  "title.deleteFilesOnDisk": "刪除硬碟上的檔案",
  "title.seasonsAndEpisodes": "季與劇集",
  "title.noTrackedSeasons": "此作品尚未跟蹤任何季度。",
  "title.fetchingData": "正在獲取資料",
  "title.files": "檔案",
  "title.noFilesTracked": "沒有已跟蹤的檔案。",
  "title.noFilesTrackedHint": "執行一次資料庫掃描以檢測硬碟上的檔案。",
  "title.configureRootFoldersHint":
    "掃描此資料庫之前，請先在該分面設定中配置根資料資料夾。",
  "title.invalidRootFoldersTitle": "一個或多個根資料夾無效。",
  "title.invalidRootFoldersHint":
    "在執行媒體庫掃描之前，請先在分類設定中修正您設定的根資料夾。",
  "title.configureRootFoldersButton": "配置根資料資料夾",
  "title.descriptionUnavailable": "暫無簡介。",
  "title.canon": "正傳",
  "title.mixed": "混合",
  "title.specials": "特別篇",
  "title.seasonNumber": "第 {{number}} 季",
  "title.episodeRange": "第 {{start}} 集 - 第 {{end}} 集",
  "title.episodeCountOne": "{{count}} 集",
  "title.episodeCountOther": "{{count}} 集",
  "title.contextReleaseSearchSummary":
    "{{releaseCount}} 個發行版本 · 已搜尋 {{indexerCount}} 個索引器",
  "title.contextReleaseSearchProgress":
    "{{releaseCount}} 個發行版本 · {{done}}/{{total}} 個索引器",
  "title.contextReleaseSearchSummaryDetailed":
    "{{releaseCount}} 個發行版本 · 已搜尋 {{searched}}/{{total}} 個索引器",
  "title.contextReleaseSearchIndexerFailures":
    "{{count}} 個索引器失敗：{{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "{{count}} 個索引器已略過：{{names}}",
  "title.contextReleaseSearchIndexerPartlySearched":
    "{{count}} 個索引器只搜尋了部分，已超出查詢配額：{{names}}",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}：{{seconds}} 秒後可再次查詢",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "已隱藏 {{count}} 個 Usenet 發行，沒有已啟用的 Usenet 下載用戶端：{{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "已隱藏 {{count}} 個 Torrent 發行，沒有已啟用的 Torrent 下載用戶端：{{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "已隱藏 {{count}} 個直接下載發行，沒有已啟用的 HTTP 下載用戶端：{{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "已隱藏 {{count}} 個 Usenet 發行，某個已啟用下載用戶端的外掛未載入：{{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "已隱藏 {{count}} 個 Torrent 發行，某個已啟用下載用戶端的外掛未載入：{{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "已隱藏 {{count}} 個直接下載發行，某個已啟用下載用戶端的外掛未載入：{{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "已隱藏 {{count}} 個發行，沒有已啟用的下載用戶端接受它們：{{names}}",
  "title.noReleasesFound": "未找到 {{name}} 的釋出資源。",
  "title.searchNeedsDownloadClientTitle": "搜尋需要下載使用者端",
  "title.searchNeedsDownloadClientDescription":
    "在此標題頁面使用搜索或互動式搜尋之前，請先配置至少一個下載使用者端。",
  "title.searchNeedsDownloadClientAction": "開啟下載使用者端",
  "title.qualityProfile": "品質配置",
  "title.rootFolder": "根目錄",
  "title.catalogFilters.allRootFolders": "所有根資料夾",
  "title.catalogFilters.selectedCount": "已選取 {{count}} 個",
  "title.catalogFilters.minimumYear": "最低發行年份",
  "title.catalogFilters.maximumYear": "最高發行年份",
  "title.catalogFilters.loadError": "無法重新整理篩選選項。",
  "title.catalogFilters.retry": "重試篩選選項",
  "title.defaultRootFolder": "預設（{{path}}）",
  "title.inheritDefault": "繼承預設",
  "title.inheritQualityProfile": "繼承（{{name}}）",
  "title.monitoredSection": "監控中的 {{facet}}",
  "title.searchReleasesAction": "搜尋發行",
  "title.queueLatest": "加入最新佇列",
  "search.addConfigRequiredAudio": "必要音訊語言",
  "search.addConfigPreferredAudio": "偏好音訊語言",
  "search.addConfigAudioChoose": "選擇語言",
  "search.addConfigAudioRequireNone": "不要求任何語言",
  "title.preferredAudioLanguages": "偏好音訊語言",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN": "Scryer 無法辨識該音訊語言。",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "自動備份需要備份金鑰。",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "自動備份開啟時無法清除自動備份金鑰。請先關閉自動備份。",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "無法在同一個請求中取代並清除自動備份金鑰。",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "自動備份金鑰至少需要 8 個非空白字元。",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID": "備份路徑必須是目錄。",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE": "無法寫入備份路徑。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "無法移除此品質設定檔，因為它是全域預設值。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "無法移除此品質設定檔，因為有媒體庫允許將它用於請求。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "無法移除此品質設定檔，因為有媒體庫正在使用它。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "無法移除此品質設定檔，因為它是某個媒體類型已設定的設定檔。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "無法移除此品質設定檔，因為有待處理的媒體請求正在使用它。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "無法移除此品質設定檔，因為有作品正在使用它。",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "無法同時儲存並重設受信任的 Proxy。",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "目錄檢視欄位必須符合已儲存的裝置類別與媒體類型。",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "受信任的憑證組合中沒有可讀取的 X.509 憑證。",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "啟用表單登入前，請先變更預設管理員密碼。",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "啟用表單登入前，請先設定一個已啟用的完整管理員登入。",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "每個週期的收斂範圍上限至少必須為 1。",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "此媒體類型沒有預設媒體庫。",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "預設電影可用性必須是 announced、in_cinemas 或 released 之一。",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED": "延遲設定檔 ID 為必填。",
  "error.reason.SETTINGS_DELAY_PROFILE_FACETS_UNREADABLE":
    "無法讀取此延遲設定檔所限定的媒體類型。請先選擇其媒體類型，再啟用設定檔。",
  "error.reason.SETTINGS_DELAY_PROFILE_FACET_INVALID":
    "請僅為此延遲設定檔選擇 Scryer 支援的媒體類型。",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "某個延遲設定檔指定了不明的媒體庫。",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND": "找不到延遲設定檔。",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "每個下載用戶端路由項目都必須指定下載用戶端。",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "每個受信任的憑證項目都必須恰好包含一個 X.509 憑證。",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY": "無法建立備份目錄。",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "無法解析受信任憑證結尾的 PEM 內容。",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "無法解析受信任憑證的 PEM 區塊。",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "無法移除備份路徑探測檔。",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "SCRYER_DISABLE_DEFAULT_ADMIN 為 true 時無法關閉表單登入，因為免登入執行會使用預設的 admin 帳號；請先移除該設定並重新啟動。",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "紀錄保留天數至少必須為 1。",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "圖片快取大小上限至少必須為 1 MiB。",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "每個索引器路由項目都必須指定索引器。",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "語言必須是最多 16 個字母、數字或連字號組成的語言代碼。",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED": "您沒有此媒體庫的存取權。",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND": "找不到媒體庫。",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "上限為必填，且必須大於零。",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "至少需要變更一項媒體設定。",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "中繼資料語言必須是 eng、spa、fra、deu、ita、por、kor、zho、jpn、nld、ces 或 rus 其中之一。",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "「監控特別篇和 OVA」僅適用於動畫媒體庫。",
  "error.reason.SETTINGS_MONITOR_SPECIALS_NOT_VALID_FOR_MOVIES":
    "電影不支援監控特別篇。",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "電影表格設定不能包含集數欄。",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "電影可用性設定需要電影媒體庫。",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "電影可用性設定需要電影範圍。",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "電影上映市場必須是兩個字母的 ISO-3166 國家代碼。",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "直譯器必須是絕對路徑，或不含路徑分隔符號的指令名稱。",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "顏色必須是 #RRGGBB 十六進位色碼。",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "密碼最小長度至少必須為 8。",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "權限群組無效：其數字群組 ID 超出範圍。",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "此設定不從全域繼承時，請選擇人物誌。",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "「匯入時寫入 .plexmatch」僅適用於影集與動畫。",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "「匯入時寫入 .plexmatch」僅適用於影集與動畫媒體庫。",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED": "必須指定品質設定檔。",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "此設定不從全域繼承時，請選擇品質設定檔。",
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "有兩個品質設定檔 ID 只有大小寫不同。",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "此品質設定檔 ID 不明確，因為有設定檔 ID 只有大小寫不同。",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED": "品質設定檔 ID 為必填。",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND": "找不到品質設定檔。",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN": "品質設定檔不明。",
  "error.reason.SETTINGS_RECYCLE_BIN_FREE_SPACE_THRESHOLD_OUT_OF_RANGE":
    "資源回收筒的可用空間門檻超出範圍。",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "資源回收筒路徑不安全，或與受管理的媒體重疊。",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "資源回收筒保留期限必須介於 1 到 3650 天之間。",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "某個請求品質設定檔不明。",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "重新收斂的保底間隔不能為負數。",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED": "根目錄路徑為必填。",
  "error.reason.SETTINGS_ROOT_REQUIRED": "至少需要一個根目錄。",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "季資料夾僅適用於影集與動漫媒體庫。",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "季資料夾範本僅支援影集與動漫。",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "工作階段期限必須介於 1 到 365 天之間。",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "此設定值無效。權限遮罩需要 3 或 4 位數的八進位數字。",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "來源為必填。",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "字幕最低分數百分比必須介於 0 到 100 之間。",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "字幕搜尋間隔至少必須為 1 小時。",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "字幕同步最大偏移不能為負數。",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "字幕同步門檻百分比必須介於 0 到 100 之間。",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "表格欄位順序必須大於或等於 0。",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED": "不支援某個表格欄位。",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "作品圖片快取重新整理已在執行中。",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "受信任的憑證組合必須包含 PEM 編碼的 X.509 憑證。",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "受信任的憑證組合只能包含 X.509 憑證 PEM 區塊。",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "至少必須保持一種媒體類型可見。",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED": "至少必須保持一種媒體類型開啟。",
  "error.reason.SETTINGS_ADULT_CONTENT_NOT_ALLOWED":
    "此執行個體不允許成人內容。",
  "error.reason.SETTINGS_FACET_DISABLED": "此執行個體已關閉此媒體類型。",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "表格的欄位設定多次列出同一個欄位。",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "您沒有檢視品質設定檔的權限。",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "您沒有檢視資源回收筒設定的權限。",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "您沒有檢視驗證設定的權限。",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "壓縮檔外掛不支援此字幕壓縮檔格式。",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "壓縮檔外掛的輸出超出輸出根目錄。",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "字幕壓縮檔中沒有支援的字幕檔案。",
  "error.reason.SUBTITLES_EXISTING_SUBTITLE_NOT_DOWNLOADED":
    "該路徑已有一個並非 Scryer 下載的字幕。已保持原樣。",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "檔案太小，無法計算字幕檔案雜湊。",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND": "找不到媒體檔案。",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "沒有設定任何已啟用的字幕提供者。",
  "error.reason.SUBTITLES_PROFILE_CUTOFF_NOT_IN_PROFILE":
    "截止項必須是配置中的語言之一。",
  "error.reason.SUBTITLES_PROFILE_DEFAULT_NOT_DELETABLE":
    "無法刪除預設字幕配置。",
  "error.reason.SUBTITLES_PROFILE_IN_USE":
    "此字幕配置仍指派給某個媒體庫或作品。",
  "error.reason.SUBTITLES_PROFILE_NAME_REQUIRED": "字幕配置需要名稱。",
  "error.reason.SUBTITLES_PROFILE_NAME_TAKEN": "已有其他字幕配置使用此名稱。",
  "error.reason.SUBTITLES_PROFILE_NOT_FOUND": "找不到字幕配置。",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "字幕附屬檔案不得為符號連結。",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "字幕壓縮檔包含太多檔案。",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "字幕壓縮檔中有多個排名相同的字幕檔案。",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "字幕成品包含太多檔案。",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "字幕成品超過巢狀或輸入上限。",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "字幕成品展開後超過 128 MiB 上限。",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "不支援的字幕成品格式。",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED": "不支援的字幕格式。",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "無效的字幕語言代碼。",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "沒有已安裝的字幕外掛支援此提供者類型。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "必須提供至少一個字幕提供者設定欄位。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "字幕提供者設定必須是有效的 JSON 物件。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "字幕提供者設定名稱不得為空。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "找不到字幕提供者設定。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "此字幕提供者尚未設定。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "字幕提供者類型不得為空。",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "內容探測期間字幕附屬檔案已變更。",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "字幕附屬檔案超過內容探測大小上限。",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "字幕附屬檔案必須是一般檔案。",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "找不到作品。",
  "error.reason.TITLE_NOT_FOUND": "找不到作品。",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "生命週期搜尋需要其取得工作執行的已接受收據。",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "手動清理需要作品與媒體類型。",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "下載正在等待重試核對。",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "重試期間下載綁定已變更；需要核對。",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "此下載尚無穩定的身分；其來源將繼續保留。",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "下載重試已不再擁有此工作。",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND": "找不到下載提交。",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND": "找不到匯入。",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "請求釋放期間匯入已變更；請重新整理佇列。",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "找不到匯入重試的下載。",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "此下載仍在匯入中；完成後再釋放其來源。",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "此下載的另一個匯入保留了其來源；請重新整理佇列。",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND": "找不到作業。",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "密碼重試正在等待核對；已保留綁定。",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "重試回應屬於其他下載；需要核對。",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "重試回應與觀察到的進度衝突；需要核對。",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "來源清理已擁有此下載。",
  "error.ruleUnknownInputPath":
    "不明的規則輸入路徑：{{path}}。請選擇有文件說明的欄位。",
  "error.ruleDynamicInputPath":
    "無法靜態解析此規則輸入路徑：{{path}}。請直接指定欄位名稱。",
  "error.rulePackageRequired": "規則必須宣告其指派的套件。",
  "error.ruleInputImportUnsupported":
    "請直接參照規則輸入，而不是以其他名稱匯入。",
  "lists.refusal.routeAudioLanguageUnknown":
    "Scryer 無法辨識某條路由的音訊語言。",
  "lists.refusal.syncCapInvalid": "每次同步最多作品數必須至少為 1。",
  "lists.refusal.disabled": "此清單已關閉。請開啟後再同步。",
  "lists.refusal.exclusionIdsRequired": "排除項目至少需要一個 ID。",
  "lists.refusal.exclusionTitleRequired": "排除項目需要作品名稱。",
  "lists.refusal.accountRequired": "請選擇已連結的帳號。",
  "lists.refusal.accountReconnectRequired": "請重新連結此帳號以繼續使用。",
  "lists.refusal.accountProviderMismatch": "該帳號屬於其他提供者。",
  "lists.refusal.accountIdentityMissing":
    "提供者未說明這是誰的帳號。請重新連結。",
  "lists.refusal.accountIdentityUnverified": "無法驗證帳號。請重新連結。",
  "lists.refusal.accountLinkingUnsupported": "此提供者不支援連結帳號。",
  "lists.refusal.accountLinkOriginInvalid": "無法從此位址開始連結帳號。",
  "lists.refusal.accountLinksTooMany":
    "等待完成的帳號連結過多。請完成其中一個或等待其過期，然後再連結。",
  "lists.refusal.accountLinkResultInvalid":
    "提供者的回應無法使用。請重新開始連結。",
  "lists.refusal.accountLinkIssuerInvalid":
    "回應並非來自提供者。請重新開始連結。",
  "lists.refusal.accountKeyUnsupported": "此提供者的帳號不是以金鑰連結。",
  "lists.refusal.accountKeyRequired":
    "此提供者需使用您自己的金鑰連結，但已安裝的提供者外掛不會要求金鑰。需要管理員更新外掛。",
  "lists.refusal.accountKeyInvalid":
    "這看起來不像金鑰。請以單行、不含空格的方式貼上。",
  "lists.refusal.accountKeyRejected":
    "提供者不接受該金鑰。請確認已完整複製後再試一次。",
  "lists.refusal.accountAuthUnavailable": "此伺服器無法使用帳號連結。",
  "lists.refusal.accountAuthAccessDenied":
    "提供者未授予存取權。請重新連結並核准請求。",
  "lists.refusal.accountAuthAuthorizationFailed":
    "提供者不接受核准。請重新開始連結。",
  "lists.refusal.accountAuthBusy":
    "Scryer 目前正在處理過多的帳號連結。請稍後再試。",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "Scryer 的登入服務無法確認此伺服器。請幾分鐘後再試。若持續發生，管理員應檢查伺服器的時鐘是否正確以及是否能連上網際網路。",
  "lists.refusal.accountAuthInvalidProviderApp":
    "此伺服器在提供者處的自有應用程式，其回呼位址與開啟 Scryer 的位址不符。需要管理員在提供者設定中修正。",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "提供者的回應無法使用。請重新開始連結。",
  "lists.refusal.accountAuthInvalidRequest":
    "連結請求無法使用。請重新開始連結。",
  "lists.refusal.accountAuthProviderNotConfigured":
    "此提供者尚未設定帳號連結。需要管理員完成提供者的設定。",
  "lists.refusal.accountAuthProviderRejected":
    "提供者拒絕了連結。請重新開始連結。",
  "lists.refusal.accountAuthProviderUnavailable":
    "提供者目前沒有回應。請稍後再試。",
  "lists.refusal.accountAuthRateLimited":
    "提供者要求 Scryer 放慢速度。請等候一分鐘後再試。",
  "lists.refusal.accountAuthReconnectRequired":
    "提供者已不再接受此登入。請重新開始連結。",
  "lists.refusal.accountAuthRelayUnavailable":
    "Scryer 的登入服務目前沒有回應。請稍後再試。",
  "lists.refusal.accountAuthTransportUnavailable":
    "此伺服器無法連上提供者。請檢查其網際網路連線後再試一次。",
  "lists.refusal.accountAuthUnsupported": "此提供者的帳號無法以此方式連結。",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "此提供者不接受您自己的應用程式。需要管理員從提供者設定中移除它。",
  "lists.refusal.providerAppUnsupported": "此提供者不接受您自己的應用程式。",
  "lists.refusal.providerAppRedirectInvalid": "重新導向 URI 不是有效的 URL。",
  "lists.refusal.providerAppIncomplete":
    "提供者應用程式需要用戶端 ID、提供者要求時的密鑰，以及有效的帳號回呼 URI。",
  "lists.exclusions.addHeading": "排除作品",
  "lists.exclusions.titleLabel": "作品",
  "lists.exclusions.titlePlaceholder": "搜尋作品",
  "lists.exclusions.yearLabel": "年份",
  "lists.exclusions.kindLabel": "類型",
  "lists.exclusions.idsLabel": "外部 ID",
  "lists.exclusions.idsHelp": "以逗號分隔，格式為 source:id。",
  "lists.exclusions.scopeLabel": "套用於",
  "lists.exclusions.scopeAll": "所有清單",
  "lists.exclusions.scopeList": "僅 {{name}}",
  "lists.exclusions.add": "排除",
  "lists.exclusions.added": "{{name}} 已從清單中排除。",
  "lists.exclusions.removed": "{{name}} 可再次由清單新增。",
  "lists.exclusions.empty": "沒有排除任何作品。",
  "lists.exclusions.created": "新增時間",
  "lists.exclusions.remove": "移除 {{name}} 的排除",
  "lists.exclusions.removeTitle": "要移除 {{name}} 的排除嗎？",
  "lists.exclusions.removeDescription":
    "清單可能會在下次同步時再次新增此作品。",
  "lists.exclusions.deleteCheckbox": "同時從清單中排除",
  "lists.exclusions.deleteNoIds":
    "已移除 {{name}}，但它沒有可用於從清單中排除的外部 ID。",
  "lists.exclusions.deleteFailed":
    "已移除 {{name}}，但從清單中排除失敗。請在「清單」頁面新增排除。",
  "lists.exclusions.bulkDeleteNoIds":
    "已移除的作品中有 {{count}} 個沒有可用於從清單中排除的外部 ID。",
  "lists.exclusions.bulkDeleteFailed":
    "將已移除作品中的 {{count}} 個從清單中排除失敗。請在「清單」頁面新增這些排除。",
  "lists.policy.heading": "成員清單政策",
  "lists.policy.help": "控制成員的個人清單如何轉為請求。",
  "lists.policy.empty": "沒有可顯示的成員。",
  "lists.policy.member": "成員",
  "lists.policy.requests30d": "清單請求（30 天）",
  "lists.policy.policy": "政策",
  "lists.policy.policyFor": "{{name}} 的清單政策",
  "lists.policy.value.auto": "自動核准",
  "lists.policy.value.approval": "需要核准",
  "lists.policy.value.none": "不允許清單",
  "lists.providerSettings.heading": "提供者設定",
  "lists.providerSettings.copy": "由此伺服器上來自此提供者的所有清單共用。",
  "lists.providerSettings.required": "必填",
  "lists.providerSettings.secretStored": "已儲存",
  "lists.providerSettings.secretEmpty": "未設定",
  "lists.providerSettings.secretPlaceholder": "留空以保留已儲存的值",
  "lists.providerSettings.clearSecret": "清除",
  "lists.providerSettings.keepSecret": "保留",
  "lists.providerSettings.save": "儲存設定",
  "lists.providerSettings.saved": "已儲存提供者設定。",
  "lists.tab.personal": "個人",
  "lists.accounts.heading": "您的帳號",
  "lists.accounts.copy":
    "連結帳號以追蹤您的私人清單與待看清單。只有您能看到您的帳號與個人清單。",
  "lists.accounts.connect": "連結",
  "lists.accounts.installProviders":
    "請在下方安裝並啟用個人清單提供者，然後在此連結您的帳號。",
  "lists.plugins.heading": "清單提供者外掛",
  "lists.accounts.askForProviders":
    "請管理員安裝並啟用清單提供者外掛，以便您連結帳號並追蹤私人清單或待看清單。",
  "profile.listAccounts": "個人清單帳號",
  "profile.mediaServerAccounts": "媒體伺服器帳號",
  "lists.accounts.connected": "已連結",
  "lists.accounts.reconnect": "重新連結",
  "lists.accounts.connectAnother": "連結另一個帳號",
  "lists.accounts.connectAnotherHint":
    "提供者會連結目前在該處登入的帳號。若要新增其他帳號，請在提供者視窗中登入該帳號。",
  "lists.accounts.notConnected": "未連結",
  "lists.accounts.needsReconnect": "需要重新連結",
  "lists.accounts.waiting":
    "請在提供者視窗中完成授權。系統會自動檢查核准狀態。",
  "lists.accounts.key.checking": "正在向提供者檢查金鑰…",
  "lists.accounts.key.where": "在哪裡找到它",
  "lists.accounts.key.private":
    "您的金鑰會加密儲存在此伺服器上，只用於您自己的清單，且不會再次顯示。",
  "lists.accounts.key.replace": "儲存新金鑰會取代此帳號已儲存的金鑰。",
  "lists.accounts.key.approval": "金鑰被接受後，會開啟提供者視窗讓您核准連結。",
  "lists.accounts.key.missing": "請先輸入您的金鑰。",
  "lists.accounts.linkFailed": "帳號連結失敗。請重新開始以重新連結。",
  "lists.accounts.pollRetrying":
    "目前無法檢查核准狀態。將持續嘗試直到工作階段過期。",
  "lists.accounts.originNotAllowed":
    "無法從此位址連結帳號。若 Scryer 是透過公開的容器連接埠、反向 Proxy 或主機名稱存取，請管理員設定 Scryer 的公開 URL；否則請透過 localhost 或其監聽的位址開啟 Scryer。",
  "lists.accounts.linkExpired":
    "此帳號連結工作階段已過期。請從「清單」開始新的連結。",
  "lists.accounts.popupBlocked":
    "請允許彈出式視窗以核准此帳號，然後再連結一次。",
  "lists.accounts.finishing": "正在完成您的帳號連結…",
  "lists.accounts.linked": "帳號已連結。",
  "lists.accounts.returnToLists": "返回您的個人清單",
  "lists.accounts.unlink": "取消連結帳號",
  "lists.accounts.confirmUnlink": "確認取消連結",
  "lists.accounts.unlinkHelp":
    "取消連結會移除使用此帳號的訂閱。您媒體庫中的檔案會保留。",
  "lists.accounts.unlinked": "已取消連結帳號。",
  "lists.providerApps.heading": "自訂 OAuth",
  "lists.providerApps.copy":
    "預設專案應用程式無需註冊即可使用。您也可以註冊自己的 Trakt、AniList 或 MyAnimeList 應用程式，以便從此執行個體直接連結。",
  "lists.providerApps.simklDefault": "Simkl 使用預設專案應用程式。",
  "lists.providerApps.useOwn": "使用您自己的提供者應用程式",
  "lists.providerApps.clientId": "用戶端 ID",
  "lists.providerApps.clientSecret": "用戶端密鑰",
  "lists.providerApps.traktSecretHint":
    "Trakt 可選填。Trakt 以 PKCE 登入成員；只有舊版 Trakt 應用程式需要密鑰。",
  "lists.providerApps.redirectUri": "重新導向 URI",
  "lists.providerApps.redirectHelp":
    "向提供者註冊此執行個體的 /lists/oauth/callback URL。密鑰留空即保留已儲存的值。",
  "title.listProvenance.added": "由清單 {{name}} 新增",
  "title.listProvenance.left": "已離開清單 {{name}}",
  "script.editor.jobNamePlaceholder": "例如：每晚清理",
  "script.editor.inline": "內嵌",
  "script.editor.interpreter": "直譯器",
  "script.editor.interpreterHelp":
    "執行指令碼的直譯器。請在「設定 > 指令碼」中設定直譯器路徑。",
  "script.editor.interpreterNotFound":
    "在此主機上找不到 {{command}}，因此無法執行此指令碼。請安裝它，或在「設定 > 指令碼」中設定其路徑。",
  "script.editor.interpreterUnsupported":
    "{{language}} 指令碼無法在此作業系統上執行。",
  "script.editor.format": "格式化縮排",
  "script.editor.formatHelp": "使用所選語言重新縮排指令碼（Shift+Alt+F）。",
  "script.editor.assistanceHint":
    "Ctrl+Space：建議 · Tab：縮排 · Shift+Alt+F：格式化縮排",
  "script.editor.injectedVariable": "Scryer 環境變數",
  "script.editor.snippet": "語言程式碼片段",
  "script.editor.env.SCRYER_METADATA":
    "描述此匯入或排程工作的 JSON 中繼資料。請從環境中讀取並以 JSON 解析。",
  "script.editor.env.SCRYER_EVENT":
    "啟動指令碼的事件：post_import 或 scheduled_job。",
  "script.editor.env.SCRYER_FILE_PATH": "匯入媒體檔案的完整路徑。",
  "script.editor.env.SCRYER_FACET":
    "匯入作品的媒體類別：movie、series 或 anime。",
  "script.editor.env.SCRYER_TITLE_NAME": "匯入作品的名稱。",
  "script.editor.env.SCRYER_TITLE_ID": "匯入作品的 Scryer 識別碼。",
  "script.editor.env.SCRYER_JOB_ID": "排程工作的 Scryer 識別碼。",
  "script.editor.env.SCRYER_JOB_NAME": "排程工作的名稱。",
  "script.editor.env.SCRYER_RUN_ID": "此次排程工作執行的識別碼。",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "此次工作執行的啟動方式，例如 manual、startup 或 schedule。",
  "script.editor.inlineHelp": "指令碼會以上方選取的語言執行。",
  "script.editor.filePathHelp": "Scryer 主機上指令碼的絕對路徑。",
  "script.editor.selectFile": "選取指令碼檔案",
  "script.editor.fileRequired": "儲存前請選取指令碼檔案。",
  "script.editor.required": "名稱與指令碼為必填。",
  "script.editor.schedule": "排程",
  "script.language.shell": "Shell",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "輸出串流",
  "script.output.filter.combined": "合併",
  "script.output.filter.stdout": "Stdout",
  "script.output.filter.stderr": "Stderr",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "執行方式",
  "script.schedule.kind.manual": "手動",
  "script.schedule.kind.interval": "間隔",
  "script.schedule.kind.daily": "每天",
  "script.schedule.kind.weekly": "每週",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Scryer 啟動時也執行",
  "script.schedule.manualHelp": "只有在您選擇「立即執行」時才會執行工作。",
  "script.schedule.every": "每",
  "script.schedule.unit": "單位",
  "script.schedule.unit.minutes": "分鐘",
  "script.schedule.unit.hours": "小時",
  "script.schedule.unit.days": "天",
  "script.schedule.minimumInterval": "最短間隔為一分鐘。",
  "script.schedule.time": "時間",
  "script.schedule.days": "日期",
  "script.schedule.day.monday": "週一",
  "script.schedule.day.tuesday": "週二",
  "script.schedule.day.wednesday": "週三",
  "script.schedule.day.thursday": "週四",
  "script.schedule.day.friday": "週五",
  "script.schedule.day.saturday": "週六",
  "script.schedule.day.sunday": "週日",
  "script.schedule.cronExpression": "Cron 運算式",
  "script.schedule.cronHelp": "五個欄位：分、時、日、月、星期。",
  "script.schedule.cronUnreadable": "無法描述此運算式。",
  "script.schedule.invalid": "排程無效",
  "script.schedule.nextRuns": "接下來的執行",
  "script.schedule.describe.everySeconds": "每 {{count}} 秒",
  "script.schedule.describe.everyMinute": "每分鐘",
  "script.schedule.describe.everyMinutes": "每 {{count}} 分鐘",
  "script.schedule.describe.everyHour": "每小時",
  "script.schedule.describe.everyHours": "每 {{count}} 小時",
  "script.schedule.describe.everyDay": "每天",
  "script.schedule.describe.everyDays": "每 {{count}} 天",
  "script.schedule.describe.daily": "每天 {{time}}",
  "script.schedule.describe.weekly": "{{days}} {{time}}",
  "settings.scriptInterpreters.title": "指令碼直譯器",
  "settings.scriptInterpreters.description":
    "Scryer 用來執行各語言指令碼的程式。欄位留空則使用 PATH 中找到的程式。",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "Scryer 容器映像檔未附帶任何直譯器。請安裝您需要的直譯器，並將這些路徑指向它們。",
  "settings.scriptInterpreters.powershellHelp":
    "PowerShell 指令碼以 pwsh（即 PowerShell 7）執行。",
  "settings.scriptInterpreters.statusAvailable": "位於 {{path}}",
  "settings.scriptInterpreters.statusNotFound":
    "在此主機上找不到 {{command}}。無法執行此語言的指令碼。",
  "settings.scriptInterpreters.statusUnsupported": "此作業系統無法使用。",
  "settings.scriptInterpreters.containerPythonTitle": "將 Python 加入容器",
  "settings.scriptInterpreters.containerPythonSteps":
    "以 Scryer 映像檔為基礎，建置一個安裝了 Python 的映像檔，並用它取代原本的映像檔執行：",
  "settings.scriptInterpreters.containerPythonAfter":
    "之後不需在此設定路徑即可找到 Python。指令碼匯入的任何套件都必須安裝在同一個映像檔中。",
  "settings.scriptInterpreters.saved": "已儲存直譯器路徑",
  "requests.requestedAudioLanguages": "已請求的音訊語言",
  "requests.requestedRequiredAudio": "必要：{{languages}}",
  "requests.requestedPreferredAudio": "偏好：{{languages}}",
  "title.requiredAudioLanguages": "必需音訊語言",
  "title.originalAudioLanguagePerTitle": "原始語言（按標題）",
  "title.requiredAudioLanguagesFacetInfo":
    "這些語言是在該方面的釋出選擇和匯入驗證期間強制執行的。",
  "title.fixMatchHeading": "修復後設資料匹配",
  "title.fixMatchAction": "修復匹配",
  "title.fixMatchDescriptionMovie":
    "修復此電影的 TVDB 配對。本機作品與資料夾命名保持不變。",
  "title.fixMatchDescriptionSeries":
    "修復該標題的 TVDB 匹配。本地標題和資料夾命名保持不變。",
  "title.fixMatchDialogTitle": "修復匹配",
  "title.fixMatchDialogDescription":
    "修復 {{name}} 的 TVDB 匹配。本地標題和資料夾名稱保持不變。系列和動畫將在內部重建季節和劇集。",
  "title.fixMatchUnnamed": "這個標題",
  "title.fixMatchSearchPlaceholder": "搜尋 TVDB 節目",
  "title.fixMatchCurrentTvdbId": "當前 TVDB ID",
  "title.fixMatchCurrentTvdbNone": "沒有任何",
  "title.fixMatchSearching": "正在搜尋後設資料...",
  "title.fixMatchNoResults": "未找到後設資料匹配。",
  "title.fixMatchSelected": "已選擇",
  "title.fixMatchChoose": "選擇",
  "title.fixMatchApplying": "修復匹配...",
  "title.fixMatchApply": "應用匹配",
  "title.fixMatchSearchFailed": "無法搜尋後設資料。",
  "title.fixMatchApplyFailed": "無法修復標題匹配。",
  "title.changeFolderHeading": "更改資料夾",
  "title.changeFolderDescription":
    "更正該標題所擁有的現有資料夾。不會移動任何檔案。",
  "title.changeFolderAction": "更改資料夾",
  "title.changeFolderDialogTitle": "更改資料夾",
  "title.changeFolderDialogDescription":
    "選擇屬於 {{name}} 的資料夾。Scryer 會重新分配歸屬並重新掃描該資料夾；不會移動任何檔案。",
  "title.changeFolderLibrary": "庫",
  "title.changeFolderCurrentFolder": "當前資料夾",
  "title.changeFolderCurrentFolderUnknown": "選擇資料夾後顯示",
  "title.changeFolderCurrentRoot": "當前根目錄",
  "title.changeFolderCurrentRootUnknown": "未知",
  "title.changeFolderRootLabel": "根目錄",
  "title.changeFolderRootScopeHelp": "只能選擇該標題所屬庫的根目錄內的資料夾。",
  "title.changeFolderNoRoots": "該標題所屬的庫沒有可瀏覽的根目錄。",
  "title.changeFolderBrowseLoading": "正在載入資料夾…",
  "title.changeFolderBrowseEmpty": "此處沒有子資料夾。",
  "title.changeFolderBrowseFailed": "無法列出資料夾。",
  "title.changeFolderUp": "返回上一級",
  "title.changeFolderOpen": "開啟",
  "title.changeFolderSelectPrompt": "選擇一個資料夾以預覽此更改。",
  "title.changeFolderPreviewLoading": "正在檢查所選資料夾…",
  "title.changeFolderPreviewFailed": "無法預覽資料夾更改。",
  "title.changeFolderSelectedFolder": "所選資料夾",
  "title.changeFolderOwnershipUnowned": "沒有標題擁有此資料夾。",
  "title.changeFolderOwnershipThisTitle": "該標題已擁有此資料夾。",
  "title.changeFolderOwnershipAnother": "{{name}} 擁有此資料夾。",
  "title.changeFolderNoOpHelp":
    "不會提交任何內容。請選擇其他資料夾或關閉此對話方塊。",
  "title.changeFolderTrackedMediaCurrent": "當前資料夾中的受管媒體：{{count}}",
  "title.changeFolderTrackedMediaSelected": "所選資料夾中的受管媒體：{{count}}",
  "title.changeFolderNoFilesMoved":
    "不會移動任何檔案。僅更改資料夾匹配以及由此派生的媒體關聯。",
  "title.changeFolderConflictHeading": "此資料夾已屬於另一個標題",
  "title.changeFolderChooseResolution":
    "請選擇“交換資料夾”或“接管資料夾”以繼續。",
  "title.changeFolderSwapAction": "交換資料夾",
  "title.changeFolderSwapExplanation":
    "{{owner}} 取得該標題的當前資料夾，該標題取得 {{folder}}。兩個標題都會被重新掃描。",
  "title.changeFolderTakeOverAction": "接管資料夾",
  "title.changeFolderTakeOverExplanation":
    "該標題將取得 {{folder}}。{{owner}} 將失去資料夾、變為未匹配狀態，並需要在待處理的匯入中修復。",
  "title.changeFolderConfirm": "更改資料夾",
  "title.changeFolderApplying": "正在更改資料夾…",
  "title.changeFolderApplyFailed": "無法更改資料夾匹配。",
  "title.changeFolderOutcomeAssigned": "{{name}} 現在擁有 {{folder}}。",
  "title.changeFolderOutcomeSwapped": "{{name}} 與 {{other}} 已交換資料夾。",
  "title.changeFolderOutcomeAlreadyOwned":
    "{{name}} 已經擁有該資料夾，未做任何更改。",
  "title.changeFolderDetachedMedia": "已解除 {{count}} 項媒體關聯。",
  "title.changeFolderScanSummary":
    "掃描：已掃描 {{scanned}} • 已匹配 {{matched}} • 已匯入 {{imported}} • 未匹配 {{unmatched}}",
  "title.changeFolderDisplacedNote":
    "{{name}} 失去了 {{folder}}，現在處於未匹配狀態。請在待處理的匯入中修復，它會以“資料夾歸屬已由使用者更改”作為原因顯示。",
  "pendingImports.title": "待處理的進口",
  "pendingImports.description":
    "通過選擇正確的後設資料匹配來解決 {{facet}} 不匹配的硬碟專案。",
  "pendingImports.unresolvedCountOne": "1 個未解析",
  "pendingImports.unresolvedCountOther": "{{count}} 個未解析",
  "pendingImports.loading": "正在載入等待匯入...",
  "pendingImports.loadFailed": "無法載入待處理的匯入。",
  "pendingImports.empty": "此方面沒有待處理的匯入。",
  "pendingImports.path": "路徑",
  "pendingImports.searchPlaceholder": "搜尋後設資料標題",
  "pendingImports.searchYearLabel": "年份",
  "pendingImports.searchYearPlaceholder": "年份",
  "pendingImports.searchYearClear": "清除年份",
  "pendingImports.searchYearHint":
    "年份來自掃描。當檔案名稱中的年份有誤時，清除年份可擴大搜尋範圍。",
  "pendingImports.searching": "正在搜尋後設資料...",
  "pendingImports.searchFailed": "無法搜尋後設資料。",
  "pendingImports.searchRequestFailed": "中繼資料搜尋失敗：{{error}}",
  "pendingImports.noSearchResults": "未找到後設資料匹配。",
  "pendingImports.searchAction": "搜尋與匹配",
  "pendingImports.match": "匹配",
  "pendingImports.alreadyInLibrary": "已存在於此媒體庫",
  "pendingImports.attachToExistingTitle": "關聯至現有作品",
  "pendingImports.attachSuccess": "已將待處理匯入關聯至 {{name}}。",
  "pendingImports.ignoredSection": "已忽略的匯入",
  "pendingImports.ignore": "忽略",
  "pendingImports.ignoreConfirmTitle": "忽略匯入？",
  "pendingImports.selectItem": "選取 {{name}}",
  "pendingImports.selectAll": "選取所有匯入",
  "pendingImports.bulkIgnoreConfirmTitle": "要忽略選取的匯入嗎？",
  "pendingImports.bulkIgnoreConfirmDescription":
    "要將 {{count}} 個選取的匯入移至「已忽略的匯入」嗎？",
  "pendingImports.bulkIgnoreResult":
    "已忽略 {{ignored}} 個匯入；{{failed}} 個失敗。",
  "pendingImports.ignoreSuccess": "已忽略 {{name}} 的匯入。",
  "pendingImports.ignoreFailed": "忽略待處理匯入失敗。",
  "pendingImports.resolveSuccess": "解決了 {{name}} 的待匯入問題。",
  "pendingImports.resolveFailed": "無法解決待處理的匯入。",
  "pendingImports.prev": "以前的",
  "pendingImports.next": "下一個",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "媒體庫：",
  "pendingImports.knownTitle": "已知作品：",
  "pendingImports.reason.invalid_title_folder_ownership": "作品資料夾需要復原",
  "pendingImports.invalidOwnershipHelp":
    "此作品錯誤地宣告了媒體庫根目錄或其上層目錄。請在「活動」中檢查作品資料夾復原。原始檔案已保留；請勿將檔案移入記錄的根目錄。",
  "pendingImports.reason.no_acceptable_metadata_match":
    "沒有足夠相符的中繼資料結果",
  "pendingImports.reason.title_already_owns_another_folder":
    "作品已擁有另一個資料夾",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "中繼資料查詢無法解析此資料夾的外部 ID；下次掃描將重試",
  "pendingImports.reason.LIBRARY_SCAN_ANIME_PENDING":
    "此動漫的中繼資料仍在收集中；下次掃描將重新檢查此資料夾",
  "pendingImports.reason.LIBRARY_SCAN_GATEWAY_UNAVAILABLE":
    "中繼資料服務暫時無法查詢此資料夾的 ID；下次掃描將重試",
  "pendingImports.reason.LIBRARY_SCAN_ANIDB_RECORD_UNAVAILABLE":
    "AniDB 沒有與此資料夾的 AniDB ID 對應的可用紀錄",
  "pendingImports.reason.LIBRARY_SCAN_ANIDB_ID_UNKNOWN":
    "AniDB 沒有此資料夾的 AniDB ID",
  "pendingImports.reason.LIBRARY_SCAN_MAL_ID_UNKNOWN":
    "找不到與此資料夾的 MyAnimeList ID 對應的影集",
  "pendingImports.reason.LIBRARY_SCAN_ANIME_CREATE_DISABLED":
    "中繼資料服務目前不會依 AniDB 或 MyAnimeList ID 新增影集",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "資料夾歸屬已由使用者更改",
  "pendingImports.folderOwnershipChangedHelp":
    "此資料夾已分配給另一個標題，因此該標題不再擁有資料夾。請開啟該標題並使用“更改資料夾”指向正確的資料夾，或使用“忽略”隱藏此專案。",
  "pendingImports.ownershipConflictHelp":
    "此作品已分配給 {{folder}}。請將此資料夾的檔案移至該處，或刪除重複的資料夾後重新掃描。",
  "pendingImports.bindEpisodes": "繫結單集",
  "pendingImports.bindPreviewLoadFailed": "載入繫結預覽失敗",
  "pendingImports.bindFailed": "繫結待處理匯入失敗。",
  "pendingImports.selectAtLeastOneEpisode": "請至少選取一個單集。",
  "pendingImports.loadingEpisodeBindings": "正在載入單集繫結…",
  "pendingImports.parsedHints": "解析提示：",
  "pendingImports.parsedHintSeason": " 第 {{season}} 季",
  "pendingImports.parsedHintEpisodes": " • 單集 {{episodes}}",
  "pendingImports.parsedHintAbsolute": " • 絕對單集 {{absolute}}",
  "pendingImports.useSuggested": "使用建議",
  "pendingImports.specials": "特別篇",
  "pendingImports.seasonNumber": "第 {{number}} 季",
  "pendingImports.selectSeason": "選擇季度",
  "pendingImports.bindSelectedEpisodes": "繫結選取的單集",
  "pendingImports.episodeNumberLabel": "第 {{number}} 集",
  "tvdb.searchResults": "TVDB 搜尋結果",
  "tvdb.searchPrompt": "在上方輸入標題以搜尋 TVDB。",
  "tvdb.searchByTvdb": "搜尋 TVDB",
  "nzb.searchResultsFor": "{{name}} 的 NZB 結果",
  "nzb.audioLanguagePreferred": "偏好語言",
  "nzb.audioLanguagePreferredRank": "偏好語言 #{{rank}}",
  "nzb.audioLanguageNotPreferred": "沒有偏好語言",
  "nzb.audioLanguageOptionalHits": "選用 +{{count}}",
  "nzb.audioLanguageHint": "此釋出在音訊語言偏好中的排名",
  "nzb.noResultsYet": "暫無版本匹配。",
  "nzb.currentFile": "目前檔案",
  "nzb.searchFailed": "釋出資源搜尋失敗。",
  "nzb.queue": "佇列",
  "nzb.movieAvailabilityWarning": "自動搜尋正在等待：{{reason}}",
  "nzb.queueAdditionalFile": "作為附加檔案加入佇列",
  "nzb.noConsideredResults": "沒有版本通過品質配置。",
  "nzb.showScoringLog": "顯示評分日誌",
  "nzb.hideScoringLog": "隱藏評分日誌",
  "nzb.score": "分數",
  "nzb.recommended": "推薦",
  "nzb.size": "大小",
  "nzb.scoringLog": "評分日誌",
  "nzb.total": "總計",
  "media.posterAlt": "{{name}} 海報",
  "activity.filterBarLabel": "下載活動篩選條件",
  "activity.import": "匯入",
  "activity.activity": "活動",
  "activity.history": "歷史記錄",
  "activity.running.title": "正在 Scryer 中執行",
  "activity.running.waiting": "等待中的轉碼：{{count}}",
  "activity.running.showAllFailures": "顯示所有失敗（{{count}}）",
  "activity.running.dismissAll": "全部關閉",
  "activity.running.openRun": "在工作中檢視",
  "activity.jobs.runsInScryer": "在 Scryer 中執行",
  "activity.jobs.runsOnWorker": "在 {{worker}} 上執行",
  "activity.jobs.finishesAt": "預計完成 {{value}}",
  "activity.jobs.pause": "暫停",
  "activity.jobs.resume": "繼續",
  "activity.jobs.cancel": "取消",
  "activity.jobs.controlFailed": "無法變更此工作。",
  "activity.jobs.retryFailed": "無法重試該工作。",
  "activity.jobs.services.title": "背景服務",
  "activity.jobs.services.wantedWalk": "待尋巡檢",
  "activity.jobs.services.titleHydration": "標題中繼資料",
  "activity.jobs.services.posterOverlays": "海報疊加層",
  "activity.jobs.services.mediaServerPlayback": "媒體伺服器配對",
  "activity.jobs.services.downloadQueue": "下載佇列",
  "activity.jobs.services.weaverBridge": "Weaver 橋接",
  "activity.jobs.services.jobScheduler": "工作排程器",
  "activity.jobs.services.libraryRefresh": "媒體庫重新整理",
  "activity.jobs.services.artworkSchedule": "圖片編碼",
  "activity.jobs.services.fullHashBackfill": "完整雜湊補全",
  "activity.jobs.services.subtitleSchedule": "字幕搜尋",
  "activity.jobs.services.autoBackupSchedule": "自動備份",
  "activity.jobs.services.customJobSchedule": "排程指令碼",
  "activity.jobs.services.manualImports": "手動匯入",
  "activity.jobs.services.downloadDeletes": "下載移除",
  "activity.jobs.services.notifications": "通知",
  "activity.jobs.services.navigationBadges": "導覽徽章",
  "activity.jobs.services.storageCapacity": "儲存空間",
  "activity.jobs.services.lifecyclePlaybackWatch": "生命週期播放監看",
  "activity.jobs.services.runtimeHealth": "執行階段狀況",
  "activity.jobs.services.imageCache": "圖片快取",
  "activity.jobs.services.state.idle": "閒置",
  "activity.jobs.services.state.working": "運作中",
  "activity.jobs.services.state.waiting": "等待中",
  "activity.jobs.services.state.failing": "失敗中",
  "activity.jobs.services.lastActivity": "上次活動 {{value}}",
  "activity.jobs.services.nextWake": "下次喚醒 {{value}}",
  "activity.jobs.services.noActivity": "自 Scryer 啟動以來沒有活動",
  "activity.jobs.progress.items": "{{done}} / {{total}} 個項目",
  "activity.jobs.progress.files": "{{done}} / {{total}} 個檔案",
  "activity.jobs.progress.titles": "{{done}} / {{total}} 部影片",
  "activity.jobs.progress.bytes": "{{done}} / {{total}}",
  "activity.jobs.progress.frames": "{{done}} / {{total}} 格",
  "activity.jobs.progress.seconds": "已編碼 {{done}} / {{total}}",
  "activity.jobs.progressDone.items": "{{done}} 個項目",
  "activity.jobs.progressDone.files": "{{done}} 個檔案",
  "activity.jobs.progressDone.titles": "{{done}} 部影片",
  "activity.jobs.progressDone.bytes": "{{done}}",
  "activity.jobs.progressDone.frames": "{{done}} 格",
  "activity.jobs.progressDone.seconds": "已編碼 {{done}}",
  "activity.jobs.refusal.notActive": "此工作已經結束。",
  "activity.jobs.refusal.notCancellable": "此工作無法取消。",
  "activity.jobs.refusal.notPausable": "此工作無法暫停。",
  "activity.jobs.refusal.notPaused": "此工作未暫停。",
  "activity.jobs.refusal.cancelRequested": "此工作已在取消中。",
  "activity.jobs.refusal.controlDenied": "只有啟動此工作的人或管理員可以變更。",
  "activity.jobs.refusal.sharedCancelDenied":
    "此工作為所有使用者執行，因此只有管理員可以取消。",
  "activity.jobs.outcome.cancelled": "已取消",
  "activity.jobs.outcome.abandoned": "未回報結果即停止",
  "activity.jobs.imagePhase.waitingForScans": "等待媒體庫掃描",
  "activity.jobs.imagePhase.encoding": "圖片編碼中",
  "activity.jobs.imagePhase.refreshingUrls": "重新整理圖片連結中",
  "activity.jobs.imagePhase.clearingCache": "清除圖片快取中",
  "activity.jobs.imagePhase.rendering": "算繪海報中",
  "activity.jobs.imageOutcome.outsideWindow":
    "夜間時段結束，已停止；其餘部分會在下一個時段處理",
  "activity.jobs.imageOutcome.imagesFailed":
    "部分圖片失敗；會在之後的執行中重試",
  "activity.jobs.imageOutcome.collectionSyncFailed":
    "海報已更新，但與媒體伺服器同步合集失敗",
  "activity.jobs.queuePosition": "佇列第 {{position}} 位 · {{reason}}",
  "transcoding.job.reason.passFailed": "編碼多次失敗。",
  "transcoding.job.reason.passEnd.ffmpegFailed":
    "編碼多次失敗：ffmpeg 因錯誤而停止。",
  "transcoding.job.reason.passEnd.stalled":
    "編碼多次失敗：ffmpeg 長時間沒有進展。",
  "transcoding.job.reason.passEnd.uploadFailed":
    "編碼多次失敗：工作節點無法將輸出傳送到 Scryer。",
  "transcoding.job.reason.passEnd.workerError":
    "編碼多次失敗：工作節點無法啟動或監看 ffmpeg。",
  "transcoding.job.reason.passEnd.sourceFailed":
    "編碼多次失敗：編碼期間讀取來源失敗。",
  "transcoding.job.reason.passEnd.scratchLow":
    "編碼多次失敗：工作節點的暫存空間不足。",
  "transcoding.job.reason.passEnd.workerPanicked":
    "編碼多次失敗：工作節點本身在執行時發生錯誤。",
  "transcoding.job.reason.passRefused": "工作節點拒絕執行編碼。",
  "transcoding.job.reason.workerRefused": "工作節點未接受這項工作。",
  "transcoding.job.reason.sourceSizeOutOfRange":
    "來源檔案大於或小於工作節點可接受的大小。",
  "transcoding.job.reason.sourceUnreadable": "無法讀取來源檔案。",
  "transcoding.job.reason.sourceChanged":
    "工作加入佇列後，來源檔案的大小已變更。",
  "transcoding.job.reason.sourceMoved":
    "工作加入佇列後，來源檔案已被取代、移動或刪除。",
  "transcoding.job.reason.assemblyUnavailable":
    "所有分段皆已就緒，但此 Scryer 目前還無法將它們合併成一個檔案。",
  "transcoding.job.reason.assemblyFailed": "將分段合併成一個檔案失敗。",
  "transcoding.join.reason.inputUnreadable": "無法讀取某個區段。",
  "transcoding.join.reason.outputUnwritable": "無法寫入合併後的檔案。",
  "transcoding.join.reason.notMatroska": "某個區段不是 Matroska 檔案。",
  "transcoding.join.reason.malformed": "某個區段包含損毀的資料。",
  "transcoding.join.reason.truncated": "某個區段過早結束。",
  "transcoding.join.reason.elementTooLarge":
    "某個區段包含的元素超出合併所允許的大小。",
  "transcoding.join.reason.jobOutOfBounds":
    "該工作的區段或軌道超出合併所允許的數量，或者一個也沒有。",
  "transcoding.join.reason.timestampScaleMismatch":
    "各區段的時間戳記刻度不一致。",
  "transcoding.join.reason.timestampOutOfRange":
    "某個時間戳記無法放入合併後的檔案。",
  "transcoding.join.reason.unknownTrack": "某個區段包含其未宣告之軌道的封包。",
  "transcoding.join.reason.segmentNotVideoOnly":
    "某個編碼後的視訊區段並非恰好包含一條視訊軌道。",
  "transcoding.join.reason.segmentTrackMismatch":
    "某個編碼後的視訊區段的軌道與第一個區段的不同。",
  "transcoding.join.reason.segmentTurnMismatch":
    "某個編碼後的視訊區段宣告的畫面旋轉與來源不同。",
  "transcoding.join.reason.segmentEmpty": "某個編碼後的視訊區段沒有任何影格。",
  "transcoding.join.reason.segmentNotKeyStart":
    "某個編碼後的視訊區段不是從關鍵影格開始。",
  "transcoding.join.reason.segmentOverlap":
    "某個編碼後的視訊區段與前一個區段重疊。",
  "transcoding.join.reason.segmentGap": "兩個編碼後的視訊區段之間有空隙。",
  "transcoding.join.reason.segmentTooLong":
    "某個編碼後的視訊區段的影格數超出合併所允許的數量。",
  "transcoding.join.reason.sideLayoutMismatch":
    "音訊與字幕的某個區段的軌道與第一個區段不同。",
  "transcoding.join.reason.ledgerMismatch":
    "音訊與字幕的某個區段的紀錄沒有將其每條軌道恰好列出一次。",
  "transcoding.join.reason.sideResumeMismatch":
    "音訊與字幕的某個區段沒有從其紀錄指定的封包處接續。",
  "transcoding.join.reason.sideResumeNotKey":
    "音訊與字幕的某個區段從非關鍵封包處接續某條軌道。",
  "transcoding.join.reason.sideOverlap":
    "音訊與字幕的某個區段與前一個區段重疊。",
  "transcoding.join.reason.sidePieceShort":
    "音訊與字幕的某個區段在其紀錄保留的封包之前就結束了。",
  "transcoding.join.reason.metadataAttachmentsMissing":
    "來源的附件（例如字型）在應承載它們的區段中缺失。",
  "transcoding.join.reason.appendPlanInvalid": "合併正片各部分的計畫無效。",
  "transcoding.join.reason.appendTrackMismatch":
    "正片的某個部分缺少一條軌道，或在其位置上承載了另一條串流。",
  "transcoding.join.reason.appendSeamCheckFailed":
    "在正片兩個部分的銜接處，某條軌道的空隙或重疊超出限度。",
  "transcoding.join.reason.appendDurationMismatch":
    "某條軌道的長度與正片不符。",
  "transcoding.join.reason.appendFramesMissing":
    "正片的某個部分中，視訊或音訊軌道缺少影格。",
  "transcoding.join.reason.appendNotMonotonic": "某條音訊軌道的時間戳記倒退。",
  "transcoding.join.reason.appendRecordMismatch":
    "複製的進度紀錄屬於另一次複製，或無法讀取。",
  "transcoding.join.reason.appendRecordIo": "無法讀取或寫入複製的進度紀錄。",
  "transcoding.join.reason.appendOutputShort": "影片檔案比進度紀錄所示的短。",
  "transcoding.join.reason.appendIncomplete":
    "複製在正片所有部分加入之前就結束了。",
  "transcoding.join.reason.appendDvLayerMismatch":
    "在正片的某個部分中，Dolby Vision 基礎層與增強層無法配對。",
  "transcoding.join.reason.appendDvLayerMalformed":
    "無法依讀取的原樣合併某個 Dolby Vision 層。",
  "transcoding.job.reason.waitingForScratchSpace":
    "正在等待 Scryer 的轉碼暫存資料夾騰出可用空間。",
  "transcoding.job.reason.passEnd.stopTimedOut":
    "編碼多次失敗：已要求 ffmpeg 停止，但它沒有停止。在它結束之前，該工作節點不會接受其他編碼。",
  "transcoding.job.reason.passEnd.fieldScanTimedOut":
    "編碼一再失敗：用來判斷來源畫面是否為交錯掃描的取樣未能及時完成。",
  "transcoding.job.reason.sourceInterlaced":
    "來源影片為交錯掃描。使用專家設定檔的編碼，或時長不明的來源的編碼，不會進行去交錯處理，因此未啟動該工作。",
  "transcoding.job.reason.sourceInterlacedOrder":
    "來源影片為交錯掃描（{{order}}）。使用專家設定檔的編碼，或時長不明的來源的編碼，不會進行去交錯處理，因此未啟動該工作。",
  "transcoding.job.reason.sourceInterlacedCounted":
    "來源影片為交錯掃描：讀取的 {{pictures}} 個畫面中有 {{interlaced}} 個為交錯。使用專家設定檔的編碼，或時長不明的來源的編碼，不會進行去交錯處理，因此未啟動該工作。",
  "transcoding.job.reason.sourceScanUnknown":
    "分析未讀取來源影片的畫面，因此無法判斷它們是否為交錯掃描。重新分析該檔案即可確定。",
  "transcoding.job.reason.sourceScanUnknownCodec":
    "分析未讀取來源 {{codec}} 影片的畫面，因此無法判斷它們是否為交錯掃描。重新分析該檔案即可確定。",
  "transcoding.job.fieldOrder.topFirst": "上圖場優先",
  "transcoding.job.fieldOrder.bottomFirst": "下圖場優先",
  "transcoding.job.reason.waitingForScratchSpaceBytes":
    "正在等待 Scryer 的轉碼暫存資料夾騰出可用空間：可用 {{available}}，需要 {{required}}。",
  "transcoding.job.reason.notFound": "該轉碼工作已不存在。",
  "transcoding.job.reason.mediaFileNotFound": "該媒體檔案已不存在。",
  "transcoding.job.reason.profileNotFound": "該轉碼設定檔已不存在。",
  "transcoding.job.reason.alreadyQueued": "此檔案已有一個尚未結束的轉碼。",
  "transcoding.job.reason.queueFull": "轉碼佇列已滿。請等待佇列中的工作完成。",
  "transcoding.job.reason.queueFullMax":
    "轉碼佇列已滿：最多容納 {{max}} 個未結束的工作。",
  "transcoding.job.reason.sourceNotAnalyzed":
    "該檔案尚未分析，因此其串流資訊未知。請先分析。",
  "transcoding.job.reason.sourceAnalysisFailed":
    "該檔案的分析來自舊版本，重新分析失敗：檔案已損毀、提前結束或沒有視訊。",
  "transcoding.job.reason.waitingForSource":
    "正在等待讀取來源檔案。檔案可讀取後，工作就會開始。",
  "transcoding.job.reason.waitingToPlan":
    "Scryer 無法準備此工作。工作仍在佇列中。",
  "transcoding.job.sourceFolderAway":
    "無法列出其媒體庫資料夾的內容。其共用資料夾可能未掛載。",
  "transcoding.job.reason.sourceGiveUp":
    "如果到 {{time}} 仍無法讀取檔案，工作就會結束。",
  "transcoding.job.reason.queueFromTitle":
    "請從該檔案的作品頁面重新將其加入佇列。",
  "transcoding.job.sourceCause.readersBusy":
    "其他檔案仍在讀取，因此未嘗試讀取此檔案。",
  "transcoding.job.sourceCause.missing": "檔案不在其路徑上。",
  "transcoding.job.sourceCause.unreachable": "磁碟或共用資料夾沒有回應。",
  "transcoding.job.sourceCause.timedOut": "讀取檔案花費的時間過長。",
  "transcoding.job.sourceCause.permissionDenied":
    "Scryer 沒有讀取該檔案的權限。",
  "transcoding.job.sourceCause.io": "讀取檔案時磁碟或共用資料夾發生故障。",
  "transcoding.job.reason.sourceFormatUnsupported":
    "轉碼無法讀取此檔案的容器。",
  "transcoding.job.reason.nothingToChange":
    "這是重新封裝配置，只會複製藍光或 DVD 光碟，不會改動媒體檔案。",
  "transcoding.job.reason.expertEncoderUnknown":
    "專家視訊參數未指定轉碼可執行的編碼器。請用 -c:v 指定 AV1 或 HEVC 編碼器。",
  "transcoding.job.reason.expertEncoderUnknownNamed":
    "專家視訊參數指定的 {{encoder}} 並非轉碼可執行的編碼器。請用 -c:v 指定 AV1 或 HEVC 編碼器。",
  "transcoding.job.reason.expertDurationUnknown":
    "專家視訊編碼需要檔案長度，但分析未提供。請重新分析該檔案。",
  "transcoding.job.reason.expertOutputFormat":
    "專家編碼的結果並非 Matroska 中的 AV1 或 HEVC 視訊，因此未加入媒體庫。已保留原始檔案。",
  "transcoding.job.reason.resumeSettingsChanged":
    "目前已產生的部分使用了其他處理階段、其他 ffmpeg 或其他來源，因此本次執行從頭開始。",
  "transcoding.job.reason.resumeOpusNoGrid":
    "來源音訊沒有可供 Opus 編碼器接續的位置，因此該音軌已從頭重新產生。",
  "transcoding.job.reason.resumeOpusNoCues":
    "來源檔案沒有定位索引 (Cues)，因此其 Opus 音軌已從頭重新產生。",
  "transcoding.job.reason.resumeOpusPhaseBreak":
    "執行繼續處附近沒有與來源音訊對齊的位置，因此其 Opus 音軌已從頭重新產生。",
  "transcoding.job.reason.expertOutputFormatNamed":
    "專家編碼產生的是 {{container}} 中的 {{codec}}，而非 Matroska 中的 AV1 或 HEVC 視訊，因此未加入媒體庫。已保留原始檔案。",
  "transcoding.job.reason.attachmentsWithoutSideTrack":
    "該檔案含有附件，而轉碼無法從此容器帶出這些附件。",
  "transcoding.job.reason.settingUnsupported":
    "該設定檔要求的設定轉碼暫時無法執行。",
  "transcoding.job.reason.settingUnsupportedNamed":
    "該設定檔要求的設定轉碼暫時無法執行：{{setting}}。",
  "transcoding.job.reason.stateConflict": "該轉碼工作所處的狀態不允許此操作。",
  "transcoding.job.reason.scratchPathOutside":
    "記錄的暫存路徑位於 Scryer 的轉碼暫存資料夾之外，因此未刪除。",
  "transcoding.job.reason.retryUnsupportedSubject":
    "光碟匯入的副本由其匯入重新排入佇列，而非在此處。",
  "transcoding.job.reason.destinationTakenAt":
    "轉碼結果要放入的位置 {{destination}} 已有其他檔案。未覆寫任何內容。",
  "transcoding.job.reason.waitingForFfmpegFix":
    "有工作節點可以執行此工作，但其 ffmpeg 低於工作所需的版本。請更新該工作節點上的 ffmpeg。",
  "transcoding.job.reason.placementWaitingForSpace":
    "轉碼結果已通過驗證並保留，但媒體庫所在的磁碟區暫時沒有足夠空間。",
  "transcoding.job.reason.placementWaitingForSpaceBytes":
    "轉碼結果已通過驗證並保留，但媒體庫所在的磁碟區僅剩 {{available}}，而它需要 {{required}}。",
  "transcoding.job.reason.placementWaitingForSpaceNeeds":
    "轉碼結果已通過驗證並保留，但媒體庫所在的磁碟區暫時沒有所需的 {{required}}。",
  "transcoding.job.reason.placementWaiting":
    "轉碼結果已通過驗證並保留，但暫時無法放入媒體庫。原始檔案維持不變。",
  "transcoding.job.reason.placementRetryAt": "Scryer 最遲會於 {{time}} 重試。",
  "transcoding.job.reason.placementAttempts": "目前已嘗試：{{attempts}} 次。",
  "transcoding.job.reason.pausedByOperator": "已由管理員暫停。",
  "transcoding.job.reason.pausedBySchedule": "因不在轉碼排程時段內而暫停。",
  "transcoding.job.reason.pausedByPauseSwitch": "因轉碼已暫停而暫停。",
  "transcoding.job.reason.waitingForSchedule": "正在等待轉碼排程允許。",
  "transcoding.job.reason.waitingForPauseSwitch": "正在等待恢復轉碼。",
  "transcoding.job.reason.waitingForWorker": "正在等待工作節點連線。",
  "transcoding.job.reason.waitingForFreeWorker": "正在等待閒置的工作節點。",
  "transcoding.job.reason.waitingForCapableWorker":
    "正在等待具備該設定檔編碼器的工作節點。",
  "transcoding.job.reason.waitingForTenBitEncoder":
    "正在等待編碼器能寫入 10 位元視訊的工作節點。",
  "transcoding.job.reason.waitingForDolbyVisionEncoder":
    "正在等待 ffmpeg 能以該設定檔編碼器寫入 Dolby Vision 的工作節點。",
  "transcoding.job.reason.waitingForNewerWorker":
    "正在等待版本夠新、能執行此工作的工作節點。",
  "transcoding.job.reason.attachmentsLost":
    "編碼後的檔案缺少來源檔案中的附件。",
  "transcoding.job.reason.guardBitDepth":
    "編碼器無法為此來源寫入設定檔的位元深度。",
  "transcoding.job.reason.guardFilter":
    "工作節點的 ffmpeg 缺少編碼所需的濾鏡。",
  "transcoding.job.reason.guardSubtitle":
    "工作節點的 ffmpeg 無法轉換編碼所需的字幕軌。",
  "transcoding.job.reason.waitingInQueue": "正在等待較早的工作。",
  "transcoding.job.reason.waitingForWorkerReturn":
    "正在等待其工作節點重新連線。",
  "transcoding.job.reason.waitingForDisc": "正在等待將其光碟放回光碟機。",
  "transcoding.job.reason.waitingForDiscCopyWorker":
    "正在等待擁有其光碟副本的工作節點。",
  "transcoding.job.reason.waitingForWorkerScratch":
    "正在等待擁有其光碟副本的工作節點騰出可用空間。",
  "transcoding.job.reason.waitingToReadAgain":
    "嘗試失敗後，正在等待重新讀取其光碟。",
  "transcoding.job.reason.notWorthEncoding":
    "轉碼結果不小於原始檔案，因此未加入媒體庫。",
  "transcoding.job.reason.outputRejected":
    "轉碼結果未通過驗證，因此未加入媒體庫。",
  "transcoding.job.reason.outputTrackMismatch":
    "完成的檔案未通過與來源的檢查，因此未加入媒體庫。原始檔案已保留。",
  "transcoding.job.outputCheck.tracks":
    "完成的檔案有 {{output}} 條軌道，但來源有 {{source}} 條。",
  "transcoding.job.outputCheck.start":
    "來源的串流 {{stream}} 在完成的檔案中從 {{output}} 毫秒開始，而在來源中從 {{source}} 毫秒開始。",
  "transcoding.job.outputCheck.end":
    "來源的串流 {{stream}} 在完成的檔案中於 {{output}} 毫秒結束，而在來源中於 {{source}} 毫秒結束。",
  "transcoding.job.outputCheck.packets":
    "在完成的檔案中，來源的串流 {{stream}} 的視訊沒有任何影格。",
  "transcoding.job.outputCheck.segments":
    "完成的檔案缺少編碼後的視訊區段 {{source}}；共合併了 {{output}} 個區段。",
  "transcoding.job.outputCheck.content":
    "來源的串流 {{stream}} 已複製，但來源中從 {{source}} 毫秒起的封包與完成的檔案中 {{output}} 毫秒處的封包不同。",
  "transcoding.job.outputCheck.contentMissing":
    "來源的串流 {{stream}} 已複製，但來源中從 {{source}} 毫秒起的封包在完成的檔案中缺失。",
  "transcoding.job.outputCheck.turn":
    "來源的畫面旋轉了 {{source}}°，但完成的檔案的視訊旋轉了 {{output}}°。",
  "transcoding.job.outputCheck.turnLost":
    "來源的畫面旋轉了 {{source}}°，但完成的檔案的視訊遺失了該旋轉。",
  "transcoding.job.reason.placementFailed":
    "無法將轉碼結果放入媒體庫。原始檔案維持不變。",
  "transcoding.job.reason.destinationTaken":
    "轉碼結果的目標位置已有其他檔案。未覆寫任何檔案。",
  "transcoding.job.reason.originalNotChosen":
    "品質設定檔未選擇保留或刪除原始檔案，因此原始檔案維持不變。",
  "transcoding.job.reason.episodeUnlinked":
    "此檔案已不再連結任何單集，因此未放置轉碼檔案，原始檔案維持不變。",
  "transcoding.job.reason.diedWithScryer":
    "Scryer 在自行執行此轉碼時停止，因此未再次啟動該轉碼。",
  "transcoding.job.reason.waitingAfterLostRun":
    "其上一次執行因主機或連線而遺失，因此下一次執行會稍等一下。",
  "transcoding.job.reason.waitingAfterLostRunCounted":
    "其上一次執行因主機或連線而遺失（連續 {{count}} 次），因此下一次執行會稍等一下。",
  "transcoding.job.reason.runsKeptBeingLost":
    "其執行不斷因主機或連線而遺失，且沒有完成新的區段，因此轉碼已停止。",
  "transcoding.job.reason.runsKeptBeingLostCounted":
    "其執行因主機或連線連續遺失 {{count}} 次，且沒有完成新的區段，因此轉碼已停止。",
  "transcoding.job.reason.workerAwayTooLong":
    "其工作節點離開的時間超過 Scryer 的等待時間，因此轉碼已回到佇列，交給其他工作節點。",
  "transcoding.job.reason.workerAwayTooLongFor":
    "其工作節點離開超過 {{minutes}} 分鐘，因此轉碼已回到佇列，交給其他工作節點。",
  "transcoding.job.reason.diedWithScryerCounted":
    "Scryer 在其自行執行的這一步（{{phase}}）中停止了 {{count}} 次，因此未再啟動轉碼。",
  "transcoding.job.reason.runPanicked": "轉碼因 Scryer 內部錯誤而停止。",
  "transcoding.job.reason.ffmpegCrashed":
    "ffmpeg 在編碼期間當機，因此未重試該轉碼，原始檔案維持不變。",
  "transcoding.job.reason.discSeamCheckFailed":
    "光碟正片的兩個部分無法乾淨地銜接，因此沒有產生影片檔案。光碟維持不變。",
  "transcoding.job.reason.discTrackMismatch":
    "光碟正片的某個部分與其餘部分的軌道不同，因此沒有產生影片檔案。光碟維持不變。",
  "transcoding.job.reason.discSourceChanged":
    "工作加入佇列後，光碟的視訊檔案已變更，因此沒有產生影片檔案。匯入已暫停，等待檢查。",
  "transcoding.job.reason.discCopyGone":
    "工作節點已沒有光碟的副本，因此未產生檔案。請再次讀取光碟。",
  "transcoding.job.reason.discTitleChanged":
    "編碼期間，工作節點上的標題檔案發生變更，因此未產生檔案。請重試匯入。",
  "transcoding.job.reason.discCopyDamaged":
    "工作節點上的光碟副本已損毀，因此未產生檔案。請再次讀取光碟。",
  "transcoding.job.reason.discAppendFailed":
    "將光碟正片的一部分加入影片檔案失敗。光碟維持不變。",
  "transcoding.job.reason.discDolbyVisionNotCarried":
    "光碟正片的杜比視界無法帶入影片檔案：其圖層無法合併，或轉碼配置只轉換音訊。未產生影片檔案。光碟維持不變。",
  "transcoding.job.reason.discVideoNotCarried":
    "DVD 標題的某一部分沒有影片，因此未建立檔案。光碟保持原狀。",
  "transcoding.job.reason.discAudioNotCarried":
    "DVD 標題的音軌都不在其影片檔案中，因此未建立檔案。光碟保持原狀。",
  "transcoding.job.reason.dolbyVisionSourceUnsupported":
    "此檔案的杜比視界無法帶入此編碼。HEVC 中的杜比視界 Profile 7 和 8 可以帶入 AV1 或 HEVC，Profile 5 只能帶入 HEVC。請選擇保留 HDR 並捨棄杜比視界的轉碼配置。",
  "transcoding.job.reason.dolbyVisionSettingUnsupported":
    "此檔案帶有杜比視界，只有 10 位元軟體編碼才能保留（AV1 用 SVT-AV1 或 libaom，HEVC 用 x265），而轉碼配置的設定排除了這一點。",
  "transcoding.job.reason.dolbyVisionLost":
    "轉碼結果遺失了來源的杜比視界，因此未加入媒體庫。",
  "transcoding.job.reason.tonemapDolbyVisionIpt":
    "來源為 Dolby Vision 設定檔 5，沒有可轉換為 SDR 的 HDR10 畫面。",
  "transcoding.job.reason.tonemapSourceUnknown":
    "來源為 HDR，但其分析未說明是 PQ 還是 HLG，因此無法轉換為 SDR。",
  "transcoding.job.reason.dolbyVisionNeedsMasteringDisplay":
    "x265 只有在具備 HDR10 母版顯示器資訊時才能寫入此檔案的杜比視界，而來源沒有。已保留原始檔案。請為此標題選擇保留 HDR 並捨棄杜比視界的轉碼配置，或編碼 AV1 的轉碼配置。",
  "transcoding.job.reason.inputSeekFailed":
    "ffmpeg 無法在來源中跳轉到起點，輸出會從錯誤的時間開始。",
  "transcoding.job.reason.inputSeekLandedLate":
    "ffmpeg 在來源中的跳轉兩次都落在要求的時間之後，畫面不會是要求的畫面。",
  "transcoding.job.reason.guardDolbyVision":
    "編碼器無法寫入杜比視界：只有 SVT-AV1、libaom 和 x265 能寫入，且須為 10 位元。",
  "transcoding.job.phase.encoding": "編碼中",
  "transcoding.job.phase.assembling": "合併分段中",
  "transcoding.job.phase.placing": "正在驗證並放置",
  "transcoding.job.phase.appending": "正在加入光碟分段",
  "transcoding.job.source.mapped":
    "從工作節點主機上對應的儲存空間讀取來源檔案。",
  "transcoding.job.source.link": "透過連線讀取來源檔案。",
  "transcoding.job.source.linkFallback": "透過連線讀取來源檔案：{{reason}}",
  "transcoding.job.sourceFallback.invalid": "對應的路徑無法使用",
  "transcoding.job.sourceFallback.inScratch":
    "對應的路徑位於工作節點的暫存資料夾內",
  "transcoding.job.sourceFallback.notFound": "找不到對應的檔案",
  "transcoding.job.sourceFallback.notAFile": "對應的路徑不是檔案",
  "transcoding.job.sourceFallback.permissionDenied":
    "工作節點無權讀取對應的檔案",
  "transcoding.job.sourceFallback.sizeDiffers": "對應檔案的大小不一致",
  "transcoding.job.sourceFallback.sampleDiffers": "對應檔案的內容不一致",
  "transcoding.job.sourceFallback.ioError": "讀取對應的檔案失敗",
  "transcoding.job.sourceFallback.timedOut": "讀取對應的檔案耗時過長",
  "transcoding.job.sourceFallback.readFailed":
    "在某次處理期間對應的檔案無法繼續讀取",
  "transcoding.job.sourceFallback.failedEarlier":
    "對應的檔案在先前的處理中失敗",
  "transcoding.job.sourceFallback.sourceUnreadable":
    "Scryer 無法讀取來源檔案以進行驗證",
  "transcoding.job.sourceFallback.proofMalformed":
    "來源檔案已儲存的內容驗證資料格式錯誤",
  "activity.importFilter.pending": "待處理",
  "activity.importFilter.blocked": "已封鎖",
  "activity.importFilter.failed": "失敗",
  "activity.activityFilter.downloading": "下載中",
  "activity.activityFilter.queued": "已排入佇列",
  "activity.activityFilter.paused": "已暫停",
  "activity.activityFilter.postProcessing": "後續處理中",
  "activity.activityFilter.seeding": "做種中",
  "activity.activityFilter.warning": "警告",
  "activity.historyFilter.all": "全部",
  "activity.scryerSubmitted": "由 Scryer 提交",
  "activity.selectAllImportItems": "選取所有匯入項目",
  "activity.selectImportItem": "選取匯入項目",
  "activity.selectedImportCount": "已選取 {{count}} 個",
  "activity.importEmpty": "沒有匯入項目。",
  "activity.activeImport.cancelling": "正在取消",
  "activity.activeImport.phase.queued": "排隊等待匯入",
  "activity.activeImport.phase.extracting": "正在解壓縮",
  "activity.activeImport.phase.placing": "正在放置",
  "activity.activeImport.phase.copying": "正在複製",
  "activity.activeImport.phase.verifying": "校驗中",
  "activity.activeImport.phase.finalizing": "正在完成",
  "activity.activeImport.showFewer": "顯示較少進行中的匯入",
  "activity.activeImport.showMore": "顯示更多進行中的匯入（{{count}}）",
  "activity.seeding.showFewer": "顯示較少做種中的下載",
  "activity.seeding.showMore": "顯示更多做種中的下載（{{count}}）",
  "activity.activityEmpty": "沒有進行中的下載。",
  "activity.queueStale": "佇列資料已過期；顯示上次成功重新整理的結果。",
  "queue.title": "標題",
  "queue.client": "使用者端",
  "queue.status": "狀態",
  "queue.source": "來源",
  "queue.progress": "進度",
  "queue.size": "大小",
  "queue.state.queued": "排隊中",
  "queue.state.downloading": "下載中",
  "queue.state.verifying": "校驗中",
  "queue.state.repairing": "修復中",
  "queue.state.extracting": "解壓中",
  "queue.state.postProcessing": "後處理中",
  "queue.state.paused": "已暫停",
  "queue.state.completed": "已完成",
  "queue.state.importedSeeding": "已匯入 · 做種中",
  "queue.state.importing": "正在匯入",
  "queue.state.importPending": "待匯入",
  "queue.state.waitingForDiskSpace": "等待磁碟空間",
  "activity.refreshTimedOut": "重新整理逾時",
  "activity.refreshBehind": "佇列重新整理未取得最新更新。請重試。",
  "activity.retry": "重試",
  "activity.loadMore": "載入更多",
  "activity.staleData": "顯示上次成功的結果。重新整理失敗。",
  "activity.countUnknown": "匯入關注計數尚無法使用",
  "activity.runningJobs": "長時間執行的工作：{{count}}",
  "activity.countStale": "匯入關注計數可能已過期",
  "queue.state.importBlocked": "進口受阻",
  "queue.state.warning": "警告",
  "queue.state.failed": "失敗",
  "queue.state.ignored": "已忽略",
  "queue.state.unknown": "未知",
  "queue.retryImportNow": "立即重試匯入",
  "queue.retryImportNowSuccess": "匯入即將開始。",
  "queue.retryImportNowFailed": "無法重試匯入。",
  "queue.manualImport": "手動匯入",
  "queue.manualImporting": "正在加入佇列…",
  "queue.transfer.copying": "正在複製",
  "queue.transfer.extracting": "正在解壓縮",
  "queue.transfer.finalizing": "正在完成",
  "queue.manualImportQueued": "手動匯入已加入佇列。",
  "queue.manualImportFailed": "手動匯入失敗。",
  "queue.manualImportMultipleEpisodes": "此檔案包含多集",
  "queue.manualImportMultipleEpisodesLabel": "為此檔案分配多集",
  "queue.manualImportApplySuggestions": "全部應用建議",
  "queue.manualImportApplySuggestionsSelected": "對所選項目套用建議",
  "queue.manualImportSelectAll": "全選",
  "queue.manualImportSelectNone": "全不選",
  "queue.manualImportSelectInvert": "反向選取",
  "queue.manualImportSelectMatching": "選取相符項目",
  "queue.manualImportSelectMatchingLabel": "檔名包含…",
  "queue.manualImportSelectedCount": "已選取 {{count}} 項",
  "queue.manualImportQueueFiles": "將 {{count}} 個檔案加入佇列",
  "queue.manualImportQueueSelectedFiles": "將所選的 {{count}} 個檔案加入佇列",
  "queue.manualImportQueueFiles.one": "將 {{count}} 個檔案加入佇列",
  "queue.manualImportQueueSelectedFiles.one":
    "將所選的 {{count}} 個檔案加入佇列",
  "queue.manualImportSelectedOnlyHint": "只有所選的列會加入佇列",
  "queue.manualImportSkipSelected": "略過所選項目",
  "queue.manualImportAssignSelected": "為所選項目指定目標…",
  "queue.manualImportTargetFilterLabel": "篩選匯入目標",
  "queue.manualImportTargetListLabel": "匯入目標",
  "queue.manualImportTargetNoMatches": "沒有相符的目標。",
  "queue.manualImportTargetSelectPlaceholder": "選擇目標…",
  "queue.manualImportScanningFiles": "正在掃描檔案…",
  "queue.manualImportExtractingArchives":
    "正在解壓縮壓縮檔。這可能需要一些時間…",
  "queue.manualImportVerdict.UPGRADE": "升級",
  "queue.manualImportVerdict.EQUAL": "品質相同",
  "queue.manualImportVerdict.DOWNGRADE": "降級",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "新檔案",
  "queue.manualImportVerdictEstimated": "估計",
  "queue.removeFailed": "移除失敗",
  "queue.manualImportTooltip": "手動匯入可用於需要關注的佇列項。",
  "queue.releaseTitle": "釋出資源",
  "queue.blockReason": "阻止原因",
  "queue.blockReasonFallbackUnassigned":
    "自動匯入無法識別媒體庫標題。請指定標題後繼續。",
  "queue.blockReasonFallbackEpisodic":
    "自動匯入無法確定唯一的季和集對映。請開啟手動匯入並指定正確的季和集。",
  "queue.blockReasonFallbackReview":
    "自動匯入需要人工檢查。請開啟手動匯入並確認檔案對映後繼續。",
  "queue.seeding.stateSeeding": "做種中",
  "queue.seeding.stateGoalMet": "已達成做種目標",
  "queue.seeding.stateHeldPrivate": "做種中 · 私人",
  "queue.seeding.stateNeverRemove": "永久做種",
  "queue.seeding.ratio": "分享率 {{value}}",
  "queue.seeding.seedTime": "已做種 {{value}}",
  "queue.seeding.private": "私人 Tracker",
  "queue.seeding.privateTooltip":
    "私人 Tracker。除非達成做種設定檔目標，否則 Scryer 不會主動從用戶端移除此種子。",
  "queue.errorCode": "錯誤程式碼",
  "queue.showDetails": "顯示詳情",
  "queue.hideDetails": "隱藏詳情",
  "queue.assignTitle": "指定標題",
  "queue.reassignTitle": "更改標題",
  "queue.assignTitleTitle": "指定下載標題",
  "queue.assignTitleDescription":
    "選擇此被阻止的下載所屬的庫標題。 Scryer 將在分配後重新檢查匯入。",
  "queue.assignTitlePlaceholder": "搜尋標題…",
  "queue.assignTitleResults": "匹配的標題",
  "queue.assignTitleEmpty": "未找到匹配的標題。",
  "queue.assignTitleSearchHint": "輸入作品名稱以搜尋…",
  "queue.assignTitleQueued": "已分配標題。進口將被重新評估。",
  "queue.assignTitleFailed": "分配標題失敗。",
  "queue.assignTitleBeforeImport": "在開始手動匯入之前指定標題。",
  "queue.ignore": "忽略",
  "queue.dismissImportWarning": "關閉警告 — 繼續做種",
  "queue.resumeImportTracking": "恢復匯入追蹤",
  "queue.state.importDismissed": "已關閉匯入警告",
  "activity.importFilter.dismissed": "已關閉的警告",
  "queue.importTrackingFailed": "無法變更匯入追蹤。",
  "queue.importDismissedSuccess":
    "已關閉警告。下載用戶端項目、做種與檔案均未變更。可在「已關閉的警告」中找到它以恢復追蹤。",
  "queue.importTrackingResumed": "已恢復匯入追蹤。一般匯入檢查仍然適用。",
  "queue.importCancelRequested": "已請求取消匯入。",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "只能關閉被封鎖的匯入，也只能恢復已關閉的匯入。請重新整理佇列後再試一次。",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "此下載沒有經過驗證的 Scryer 抓取紀錄。它未被加入封鎖清單或刪除，也未要求替代搜尋。",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "此用戶端項目現在屬於另一個下載。請重新整理佇列後再試一次。",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "此下載已匯入、失敗或被忽略，因此其警告無法再變更。",
  "queue.ignoreSuccess": "下載被忽略。",
  "queue.ignoreFailed": "無法忽略下載。",
  "queue.releaseHeldSources": "釋放保留的來源檔案",
  "queue.releaseHeldSourcesConfirmTitle": "釋放保留的來源檔案？",
  "queue.releaseHeldSourcesConfirmDescription":
    "{{client}} 中的 {{download}} 已完成匯入，但其來源檔案仍被保留。釋放後將解除此下載所有匯入的保留。暫存解壓資料夾僅在其中所有影片均已匯入且沒有其他用途時才會刪除。",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}} 設定為移除已完成的下載。Scryer 確認匯入後，此下載及其檔案將從下載器中移除。",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}} 設定為保留已完成的下載，因此此下載將保留在下載器中。",
  "queue.releaseHeldSourcesSuccess": "已釋放保留的來源檔案。",
  "queue.releaseHeldSourcesFailed": "無法釋放保留的來源檔案。",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "由於字幕仍需處理，來源檔案被保留。釋放後將停止等待並清除警告。",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "由於刪除此匯入所取代的檔案未完成，來源檔案被保留。",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "此下載的壓縮檔解壓失敗，未解壓的壓縮檔從未被匯入。只有在證明每個預期檔案都已匯入時，釋放才會將此下載標記為已匯入，下載器才可能將其移除；從未匯入的內容會一併被移除。",
  "queue.releaseHeldSourcesReasonUnknown":
    "Scryer 沒有記錄這些來源檔案被保留的原因。只有在證明每個預期檔案都已匯入時，釋放才會將此下載標記為已匯入，下載器才可能將其移除；其中從未匯入的內容會一併被移除。",
  "queue.releaseHeldSourcesTitles": "此次釋放涉及：{{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}} 會在達到做種要求後移除已完成的下載。Scryer 確認匯入後，此下載及其檔案將在做種結束時移除。",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "Scryer 無法確定釋放後 {{client}} 將如何處理此下載。",
  "queue.releaseHeldSourcesAwaitingImport":
    "已釋放保留的來源檔案。下載尚未完全匯入，因此已返回匯入流程，未移除任何內容。",
  "queue.releaseHeldSourcesNotSettled":
    "已釋放保留的來源檔案，但無法更新該下載。請再次釋放以完成。",
  "queue.releaseHeldSourcesUnproven":
    "已釋放保留的來源檔案，但無法證明此下載的每個檔案都已匯入，因此未將其標記為已匯入，也未清理任何內容。請匯入其餘檔案或自行移除此下載。",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "已釋放保留的來源檔案，但該下載未完成結算，也未清理任何內容。",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "部分暫存解壓資料夾已保留：{{reasons}}。",
  "queue.releaseHeldSourcesPreservedNotOwned": "無法確認擁有權",
  "queue.releaseHeldSourcesPreservedUnsafe": "內容異常或無法讀取",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo": "包含從未匯入的影片",
  "queue.releaseHeldSourcesPreservedInUse": "其他匯入仍需要",
  "queue.releaseHeldSourcesPreservedUnverified": "無法確認已匯入的檔案",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "移除失敗",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "未能確認該下載已匯入",
  "queue.releaseHeldSourcesPreservedLookupIncomplete": "無法檢查所有資料夾",
  "queue.markFailedSearchAgain": "封鎖、刪除資料並重新搜尋",
  "queue.markFailedOnly": "封鎖並刪除資料",
  "queue.markFailedSearchSuccess": "已要求封鎖及刪除資料；已啟用重新搜尋。",
  "queue.markFailedOnlySuccess": "已要求封鎖及刪除資料，不重新搜尋。",
  "queue.markFailedFailed": "標記下載失敗時發生錯誤。",
  "queue.bulkIgnoreSuccess": "已忽略 {{count}} 個下載。",
  "queue.bulkIgnorePartial": "已忽略 {{count}} 個下載；{{failed}} 個失敗。",
  "queue.bulkIgnoreFailed": "忽略選取的下載失敗。",
  "queue.pause": "暫停",
  "queue.pauseSuccess": "下載已暫停。",
  "queue.pauseFailed": "暫停下載失敗。",
  "queue.resume": "恢復",
  "queue.resumeSuccess": "下載已恢復。",
  "queue.passwordRetryAccepted": "已更新密碼並接受重試。",
  "queue.passwordRetryRefused": "下載用戶端拒絕了重試。下載已保留。",
  "queue.passwordRetryUncertain":
    "重試結果不確定。下載在等待核對期間保留；尚未傳送另一次重試。",
  "queue.passwordRetryFailed":
    "無法開始密碼重試。請重新整理工作以檢查其目前狀態。",
  "queue.resumeFailed": "恢復下載失敗。",
  "queue.deleting": "刪除中…",
  "queue.deleteQueued": "移除已加入佇列。",
  "queue.deleteFailed": "刪除下載失敗。",
  "queue.removeFromDownloader": "從下載器中移除",
  "queue.deleteConfirmTitle": "移除下載",
  "queue.deleteConfirmDescription":
    "確定要從佇列中移除此下載嗎？此操作無法撤銷。",
  "queue.bulkDeleteQueued": "已將 {{count}} 個下載從下載器中移除排入佇列。",
  "queue.bulkDeletePartial": "已排入移除 {{count}} 個下載；{{failed}} 個失敗。",
  "queue.bulkDeleteFailed": "刪除選取的下載失敗。",
  "queue.bulkDeleteConfirmTitle": "從下載器中移除選取項目",
  "queue.bulkDeleteConfirmDescription":
    "確定要從下載器中移除選取的 {{count}} 個下載？它們的檔案會保留在磁碟上。移除成功後它們將被忽略。",
  "queue.removeDialog.deleteFiles": "刪除已下載的檔案",
  "queue.removeDialog.filesDeleted": "下載用戶端會連同此下載一併刪除其檔案。",
  "queue.removeDialog.filesKept":
    "下載的檔案會保留在磁碟上。只會移除下載器中的項目。",
  "queue.seedingWarning.unmet":
    "此種子尚未達到做種目標。移除後會立即停止做種。",
  "queue.seedingWarning.unknown":
    "Scryer 無法判斷此種子是否已達到做種目標。移除後會立即停止做種。",
  "queue.markFailedConfirmDescription":
    "該發行版會被加入封鎖清單，下載用戶端會刪除此下載及其檔案。",
  "queue.manualUnavailableForResult": "此結果不支援手動入隊。",
  "queue.belowMinimumSeeders": "做種數低於該索引器的最低要求。",
  "importHistory.retry": "重試匯入",
  "importHistory.retryHelp":
    "使用當前分配和品質配置重新評估已下載的檔案，不會重新下載。",
  "importHistory.retryWithPassword": "使用密碼重試匯入",
  "importHistory.passwordRequired": "需要密碼",
  "importHistory.passwordPlaceholder": "壓縮包密碼",
  "importHistory.showPassword": "顯示密碼",
  "importHistory.hidePassword": "隱藏密碼",
  "importHistory.retrySuccess": "已開始重新匯入",
  "system.title": "系統健康",
  "system.diagnosticsBundle.download": "下載診斷套件",
  "system.diagnosticsBundle.preparing": "正在準備診斷…",
  "system.diagnosticsBundle.helper":
    "將記錄、指標和設定摘要打包成一個檔案給維護者。診斷套件已盡力去識別化，可以安全地在 Discord 工單中分享，但不建議在 GitHub issue 或 Discord 公開頻道中分享。",
  "system.logLevel.all": "所有層級",
  "system.logLevel.warn": "警告",
  "system.logLevel.info": "資訊",
  "system.logLevel.debug": "除錯",
  "system.logLevel.trace": "追蹤",
  "system.copyEventJson": "複製事件 JSON",
  "system.diagnosticsBundle.failed": "無法下載診斷套件。",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "請重新登入後下載診斷。",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "下載診斷需要系統設定權限。",
  "system.diagnosticsBundle.refusal.failed":
    "無法建立診斷套件。詳情請查看伺服器記錄。",
  "system.jobsTitle": "工作機會",
  "system.auditTitle": "稽核",
  "system.auditLoaded": "已載入稽核記錄。",
  "system.auditEmpty": "未找到稽核事件。",
  "system.auditTarget": "目標",
  "system.auditStream": "串流",
  "system.loaded": "系統狀態已載入。",
  "system.notReady": "服務未就緒。",
  "system.serviceReady": "服務已就緒",
  "system.monitoredTitlesLabel": "監控中的標題",
  "system.dbPathLabel": "資料庫路徑",
  "system.totalTitlesLabel": "標題總數",
  "system.usersLabel": "使用者",
  "system.facetLabel": "媒體類型",
  "system.recentEventSample": "近期事件樣本",
  "system.sourcesTitle": "資料來源",
  "system.sourcesSupport":
    "如果這些服務為您的媒體庫提供了幫助，請考慮捐贈支援。",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "已知使用者",
  "settings.user": "使用者",
  "settings.createUser": "建立使用者",
  "settings.username": "使用者名稱",
  "settings.password": "密碼",
  "settings.passwordMinLengthError": "密碼長度必須至少為 {{min}} 個字元。",
  "settings.permissions": "許可權",
  "settings.noUsers": "沒有已載入的使用者。",
  "settings.temporaryPassword": "暫時密碼",
  "settings.resetPassword": "重設密碼",
  "settings.setTemporaryPassword": "設定暫時密碼",
  "settings.temporaryPasswordHelp": "使用者下次登入時必須變更此密碼。",
  "settings.passwordChangeRequired": "必須變更密碼",
  "settings.temporaryPasswordResetTitle": "重設使用者密碼",
  "settings.temporaryPasswordResetDescription":
    "這將撤銷 {{name}} 的使用中登入階段，並要求其在本機登入後選擇新密碼。",
  "settings.apiKey": "API 金鑰",
  "settings.existingIndexers": "現有索引器",
  "settings.indexerProvider": "提供者",
  "settings.indexerInteractiveSearch": "手動",
  "settings.indexerAutoSearch": "自動",
  "settings.indexerStatus": "狀態",
  "settings.indexerDisabledUntil": "退避 {{time}}",
  "settings.indexerCoolingDownUntil": "冷卻中 · {{time}} 恢復",
  "settings.indexerCoolingDownHelp":
    "索引器要求 Scryer 放慢速度。搜尋將自動恢復。",
  "settings.indexerLastError": "錯誤 {{time}}",
  "settings.indexerLastSearched": "搜尋於 {{time}}",
  "settings.indexerNoActivity": "無活動",
  "settings.indexerSyncNow": "立即同步索引器",
  "settings.indexerUpdate": "更新索引器",
  "settings.indexerCreate": "建立索引器",
  "settings.indexerCreateNew": "建立新的索引器",
  "settings.indexerManagedParentHint": "此索引器由上層提供者管理。",
  "settings.indexerConfirmDiscardTitle": "放棄目前的索引器編輯？",
  "settings.indexerConfirmDiscardDescription":
    "您目前的索引器編輯內容將會遺失。",
  "settings.indexerFilterPlaceholder": "按提供者型別過濾",
  "settings.noIndexersFound": "未找到索引器。",
  "settings.indexerConfig": "外掛配置",
  "settings.indexerDynamicFieldsLoading": "正在載入此選項的欄位…",
  "settings.indexerDynamicFieldsError": "無法載入此選項的欄位：{{error}}",
  "settings.indexerLoginChallengeLoading": "正在載入登入圖片…",
  "settings.indexerLoginChallengeImageAlt": "登入圖片",
  "settings.indexerLoginChallengeError": "無法載入登入圖片：{{error}}",
  "settings.indexerLoginChallengeRefresh": "換一張",
  "settings.indexerLoginChallengeRefusal.malformed":
    "無法讀取外掛程式的登入圖片。",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "此索引器要求一種 Scryer 無法顯示的登入驗證。",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "登入圖片的格式 Scryer 不顯示。",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "登入圖片太大，無法顯示。",
  "settings.advancedConfig": "進階設定",
  "settings.managedIndexerBadge": "受管理",
  "settings.managedByIndexer": "由 {{name}} 管理",
  "settings.managedByParent": "由上層提供者管理",
  "settings.managesIndexerCount": "管理 {{count}} 個索引器",
  "settings.managedIndexerReadOnly": "此索引器由外部提供者管理，在此處為唯讀。",
  "settings.indexerRateLimits": "速率限制",
  "settings.indexerDownloadClient": "下載用戶端",
  "settings.indexerDownloadClientLabel": "{{name}} 的下載用戶端",
  "settings.indexerDownloadClientAutomatic": "自動路由",
  "settings.indexerDownloadClientLoading": "正在載入下載用戶端…",
  "settings.indexerDownloadClientLoadRetry": "重試載入用戶端",
  "settings.indexerDownloadClientCatalogStale":
    "用戶端目錄可能已過期。請重新整理以檢視最新項目。",
  "settings.indexerDownloadClientSelectionInvalid": "選取的下載用戶端無效。",
  "settings.indexerDownloadClientNotApplicable": "不適用於此通訊協定",
  "settings.indexerDownloadClientDisabled": "下載用戶端已停用",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}} 已停用。在啟用之前抓取將會失敗。",
  "settings.indexerDownloadClientChooseAutomatic": "使用自動路由",
  "settings.indexerDownloadClientInvalidOption": "無效：{{name}}",
  "settings.indexerDownloadClientInvalidMissing": "選取的用戶端不存在。",
  "settings.indexerDownloadClientInvalidIncompatible":
    "選取的用戶端與此索引器通訊協定不相容。",
  "settings.indexerDownloadClientInvalidUnavailable":
    "選取的用戶端目前無法使用。",
  "settings.downloadClientDeleteConfirmDescription":
    "確定要刪除 {{name}} 嗎？任何對應至此用戶端的索引器將恢復為「自動」。",
  "settings.mfa": "多要素驗證 (MFA)",
  "settings.passkey": "通行密鑰",
  "settings.setUp": "已設定",
  "settings.notSetUp": "未設定",
  "settings.resetMfa": "重設 MFA",
  "settings.resetMfaConfirm":
    "確定要重設 {{name}} 的身分驗證要素嗎？所有使用中登入階段與已註冊的驗證要素都將被撤銷。他們將需要再次使用其主要憑證。若登入政策要求 MFA，他們將需要註冊新的通行密鑰或驗證器；否則下次密碼登入將無需註冊即可成功。",
  "settings.loginEnabled": "已啟用登入",
  "settings.loginDisabled": "已停用登入",
  "settings.accountOrigin.scryer": "Scryer 帳號",
  "settings.accountOrigin.mediaServerLogin": "由 {{provider}} 登入建立",
  "settings.accountOrigin.mediaServerLoginUnknown": "由媒體伺服器登入建立",
  "settings.linkedMediaServer": "已連結 {{provider}}",
  "settings.enableLogin": "啟用登入",
  "settings.disableLogin": "停用登入",
  "settings.disableLoginConfirm":
    "確定要停用 {{name}} 的登入功能嗎？其憑證與要素將會保留，但現有的登入階段將被撤銷。",
  "settings.rules": "自定義規則",
  "settings.noRulesFound": "未配置自定義規則。",
  "settings.trashPacksTitle": "TRaSH Guides 區域包",
  "settings.trashPacksHelp":
    "源自 TRaSH Guides 的純打分包。預設關閉。啟用後的包會應用於所有符合其條件的條目；設定標籤篩選可將其收窄到符合包的區域意圖或所列標籤的條目。",
  "settings.trashPackFrenchConflict":
    "“{{name}}”已啟用。啟用其他法語包前請先將其停用。",
  "settings.ruleCreate": "建立規則",
  "settings.ruleCreateNew": "建立新規則",
  "settings.ruleCopyAsCustom": "複製為自訂規則",
  "settings.ruleUpdate": "更新規則",
  "settings.ruleApplyTemplate": "套用範本",
  "settings.ruleConfirmDiscardTitle": "放棄目前的規則編輯？",
  "settings.ruleConfirmDiscardDescription": "您目前的規則編輯內容將會遺失。",
  "settings.ruleDisabledReason.RULE_INPUT_RETIRED":
    "使用了已淘汰的 input.release.guide_facts；啟用前請更新規則原始碼",
  "settings.ruleDisabledReason.UNRECOGNIZED":
    "Scryer 因此版本無法辨識的原因停用了此規則。",
  "settings.ruleDescription": "描述",
  "settings.ruleRegoSource": "Rego 原始碼",
  "settings.ruleAppliedFacets": "適用型別",
  "settings.ruleAppliedFacetsHelp": "留空則適用於所有媒體型別。",
  "settings.ruleValidating": "驗證中…",
  "settings.ruleValid": "規則有效。",
  "settings.ruleValidationRequired": "名稱和 Rego 原始碼為必填項。",
  "settings.ruleLibrary": "規則庫",
  "settings.ruleLibraryDescription":
    "預置規則，一鍵即可新增。選擇模板以填充編輯器。",
  "settings.ruleLibraryAll": "全部",
  "settings.scoringNavRules": "規則",
  "settings.scoringNavCommunity": "社群",
  "settings.communityRulePacks": "可用的規則包",
  "settings.communityRulePacksAllInstalled": "所有社群規則包均已安裝。",
  "settings.rulePackAuthor": "作者",
  "settings.rulePackInstall": "安裝",
  "settings.rulePackInstalling": "正在安裝…",
  "settings.rulePackTagFilter": "標籤過濾器",
  "settings.rulePackTagFilterAll": "所有條目",
  "settings.rulePackFacetScopeAll": "整個規則包適用於",
  "settings.rulePackFacetScopeLast":
    "規則必須至少保留一種媒體類型。若要完全停用規則，請將其關閉。",
  "settings.rulePackFacetScopeNowhere":
    "此規則不適用於任何內容：規則包不再涵蓋它所限定的媒體類型。請選擇一種以重新使用它。",
  "settings.rulePackFacetScopeRule": "{{name}} 的媒體類型",
  "settings.ruleLibraryCommunityEmpty":
    "沒有可用的社群規則包。重新整理外掛登入檔以檢查新包。",
  "settings.arrImportAction": "從 Arr 匯入",
  "settings.ruleAiPrompt": "AI 提示詞",
  "settings.ruleAiPromptTitle": "使用 AI 建立規則",
  "settings.ruleAiPromptDescription":
    "描述您想要的結果，然後將提示詞複製到 AI 助理中。",
  "settings.ruleAiPromptOutcome": "預期結果",
  "settings.ruleAiPromptOutcomePlaceholder":
    "例如：為具備日語音訊的發行版本給予 100 分。",
  "settings.ruleAiPromptCopy": "複製提示詞",
  "settings.ruleAiPromptCopied": "已複製",
  "settings.arrImportTitle": "匯入 Arr 自訂格式",
  "settings.arrImportSource": "來源應用程式",
  "settings.arrImportJson": "自訂格式 JSON",
  "settings.arrImportJsonPlaceholder": "貼上單一自訂格式或自訂格式陣列。",
  "settings.arrImportReviewAction": "審查格式",
  "settings.arrImportReview": "已準備好翻譯 {{count}} 個自訂格式",
  "settings.arrImportNoFormats": "在此 JSON 中找不到有效的自訂格式。",
  "settings.arrImportInvalidJson":
    "請貼上由 Sonarr 或 Radarr 匯出的有效 JSON。",
  "settings.arrImportRefusalTooLarge":
    "請貼上不超過 {{maxBytes}} 位元組的 JSON。",
  "settings.arrImportRefusalEmpty": "請至少貼上一個自訂格式。",
  "settings.arrImportRefusalTooMany":
    "每次最多貼上 {{maxFormats}} 個自訂格式。",
  "settings.arrImportReviewFailed": "無法審查這些自訂格式。",
  "settings.arrImportScore": "分數",
  "settings.arrImportScoreRequired": "在翻譯前請為 {{name}} 輸入整數分數。",
  "settings.arrImportSuggestedScore": "建議分數：{{score}}。",
  "settings.arrImportUseSuggestion": "使用建議",
  "settings.arrImportScoreReasonExported": "使用匯出內容中包含的分數。",
  "settings.arrImportScoreReasonDefault":
    "使用匯出內容的預設分數；下方有其他設定檔選擇可用。",
  "settings.arrImportScoreReasonPreference": "格式名稱表示一種偏好。",
  "settings.arrImportScoreReasonPenalty": "格式名稱識別了不想要的內容。",
  "settings.arrImportScoreReasonExtras": "該格式看似識別了額外附加內容或範例。",
  "settings.arrImportAmbiguousScore":
    "此格式有多個建議分數。請選擇您想套用的分數。",
  "settings.arrImportTranslate": "翻譯為 Rego",
  "settings.arrImportTranslationFailed":
    "翻譯失敗。您貼上的 JSON 仍可供檢視或重試。",
  "settings.arrImportResultSummary":
    "已翻譯 {{translated}} 個；{{disabled}} 個已停用以供手動修復。",
  "settings.arrImportDraftName": "已匯入的 Arr 自訂格式",
  "settings.arrImportDraftDescription": "從 Arr 自訂格式 JSON 匯入。",
  "settings.arrImportDiagnostics": "翻譯備註",
  "settings.arrImportApply": "使用匯入草稿",
  "settings.arrImportDialogDescription":
    "將 Sonarr 或 Radarr 的自訂格式匯入為評分規則。",
  "settings.arrImportTabConnect": "連線",
  "settings.arrImportTabPaste": "貼上 JSON",
  "settings.arrImportBaseUrl": "基礎 URL",
  "settings.arrImportApiKey": "API 金鑰",
  "settings.arrImportStart": "開始匯入",
  "settings.arrImportStartAnother": "再次匯入",
  "settings.arrImportRunning": "正在匯入自訂格式…",
  "settings.arrImportRunFailed": "匯入在儲存任何規則之前就已停止。",
  "settings.arrImportCounts":
    "{{total}} 個自訂格式：已儲存 {{saved}} 個，待檢閱 {{review}} 個，已略過 {{skipped}} 個，失敗 {{failed}} 個",
  "settings.arrImportStateSaved": "已儲存，已停用",
  "settings.arrImportStateNeedsReview": "已儲存，已停用，需要檢閱",
  "settings.arrImportStateSavedFailedTranslation": "已儲存但未轉換",
  "settings.arrImportStateSkipped": "已存在，已略過",
  "settings.arrImportStatePending": "待處理",
  "settings.arrImportStateFailed": "未匯入",
  "settings.arrImportUnmatchedProfiles":
    "沒有同名 Scryer 設定檔的品質設定檔：{{names}}",
  "settings.arrImportDuplicateProfiles":
    "來源中以不同分數重複出現的品質設定檔名稱：{{names}}",
  "settings.arrImportDiagnosticAt": "{{message}}（{{location}}）",
  "settings.maintainerrImportAction": "從 Maintainerr 移轉",
  "settings.maintainerrImportTitle": "從 Maintainerr 移轉",
  "settings.maintainerrImportDescription":
    "Scryer 會讀取執行中 Maintainerr 的規則群組，並將每個群組儲存為一條生命週期規則。",
  "settings.maintainerrImportBaseUrl": "Maintainerr URL",
  "settings.maintainerrImportStart": "開始匯入",
  "settings.maintainerrImportStartAnother": "再次匯入",
  "settings.maintainerrImportRunning": "正在匯入規則群組…",
  "settings.maintainerrImportRunningCount":
    "正在匯入規則群組… {{done}} / {{total}}",
  "settings.maintainerrImportRunFailed": "匯入在所有規則群組儲存之前就已停止。",
  "settings.maintainerrImportCounts":
    "{{total}} 個規則群組：已儲存 {{saved}} 個，未轉換即儲存 {{untranslated}} 個，已略過 {{skipped}} 個，未匯入 {{failed}} 個",
  "settings.maintainerrImportStateSaved": "已儲存，已停用",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "未轉換即儲存，已停用",
  "settings.maintainerrImportStateSkipped": "已存在，已略過",
  "settings.maintainerrImportStatePending": "待處理",
  "settings.maintainerrImportStateFailed": "未匯入",
  "settings.maintainerrImportSeverityError": "未轉換",
  "settings.maintainerrImportSeverityWarning": "請檢查",
  "settings.maintainerrImportDiagnostic": "{{severity}}：{{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}：{{message}}（規則 {{rule}}）",
  "settings.maintainerrImportCode.groupInvalid":
    "依 Maintainerr 的組合方式，此群組的規則永遠不會符合。",
  "settings.maintainerrImportCode.groupRulesDisabled": "此群組未使用規則。",
  "settings.maintainerrImportCode.groupRulesEmpty": "此群組沒有規則。",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "此群組的規則數超過一條生命週期規則可容納的數量。",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "此群組的媒體類型不是 Scryer 會處理的類型。",
  "settings.maintainerrImportCode.ruleInvalid": "有一條規則格式錯誤。",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "有一條規則與另一個屬性比較，但該屬性不存在。",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "有一條逐使用者規則未指定使用者。",
  "settings.maintainerrImportCode.applicationUnknown":
    "有一條規則讀取 Maintainerr 未列出的應用程式，通常是它未連線的應用程式。",
  "settings.maintainerrImportCode.propertyUnknown":
    "有一條規則讀取 Maintainerr 未列出的屬性。",
  "settings.maintainerrImportCode.propertyUnmapped":
    "有一條規則讀取 Scryer 沒有對應事實的屬性。",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "有一條規則讀取媒體伺服器的系列、播放清單或標籤。",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "有一條規則讀取 Scryer 只在另一種媒體類型上具有的屬性。",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "有一條規則的比較無法在 Scryer 中精確表達。",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "有一條規則比較日期是否相等，這取決於 Maintainerr 的時區。",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "有一條規則讀取 Scryer 僅持有部分內容的清單，可能符合 Maintainerr 不會符合的作品。",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "有一條規則符合值不存在的情況，而 Scryer 可能缺少 Maintainerr 具有的值。",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "有一條規則比較的日期，Scryer 的紀錄可能與 Maintainerr 不同，且方向上可能符合 Maintainerr 不會符合的作品。",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "有一條規則指定的使用者在 Scryer 中不存在，它會符合所有該使用者未播放過的作品。",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "在 Maintainerr 中此群組只套用於一個媒體伺服器媒體庫；匯入的規則會套用於所有 Scryer 媒體庫。",
  "settings.maintainerrImportCode.customValueInvalid":
    "有一條規則的值無法以 Maintainerr 的方式讀取。",
  "settings.maintainerrImportCode.actionMissing": "此群組沒有動作。",
  "settings.maintainerrImportCode.actionUnsupported":
    "此群組的動作在其媒體類型上沒有對應的 Scryer 動作。",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "此群組的品質設定檔不在 Sonarr 或 Radarr 的清單中。",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "沒有 Scryer 品質設定檔與此群組的品質設定檔同名。",
  "settings.maintainerrImportCode.sourceTooLarge":
    "轉換後的規則超過生命週期規則的大小上限。",
  "settings.maintainerrImportCode.sourceInvalid":
    "轉換後的規則未通過生命週期規則驗證。",
  "settings.maintainerrImportCode.usernameUnknown":
    "有一條規則指定的使用者在 Scryer 中不存在，因此對該使用者不會符合任何作品。",
  "settings.maintainerrImportCode.factApproximate":
    "有一條規則讀取的 Scryer 事實與 Maintainerr 的略有不同。",
  "settings.maintainerrImportCode.actionApproximate":
    "此群組的動作對應到與 Maintainerr 略有不同的 Scryer 動作。",
  "settings.arrImportDiagnosticAtCondition": "{{message}}（條件 {{number}}）",
  "settings.refTitle": "輸入情境參考",
  "settings.refSubtitle": "點擊以展開適用於您的 Rego 規則的所有欄位完整參考。",
  "settings.refIntro":
    "每條規則都會收到一個包含五個最上層文件的 input 物件。您的 Rego 程式碼可透過 input.release、input.profile、input.context、input.builtin_score 與 input.file 存取這些文件。為索引器結果評分時 input.file 為 null；只要檔案本身經過分析就會填入：在下載後的匯入檢查時，以及重新為媒體庫中已有的檔案評分時。",
  "settings.refColField": "欄位",
  "settings.refColType": "類型",
  "settings.refColDescription": "說明",
  "settings.refColFunction": "函式",
  "settings.refColReturns": "回傳值",
  "settings.refSectionRelease": "— 已解析的發行版本中繼資料",
  "settings.refReleaseRawTitle": "來自索引器的原始未解析發行版本標題",
  "settings.refReleaseQuality":
    "偵測到的品質層級，小寫（例如 2160p、1080p、720p）",
  "settings.refReleaseSource":
    "從名稱解析出的媒體來源（例如 WEB-DL、WEBRip、BluRay、HDTV）。scryer.normalize_source 會提供大寫形式（WEBDL、WEBRIP、BLURAY）",
  "settings.refReleaseVideoCodec": "視訊編解碼器（例如 H.265、H.264、AV1）",
  "settings.refReleaseAudio":
    "主要音訊編解碼器（例如 DDP、AAC、TRUEHD、DTSMA）",
  "settings.refReleaseAudioCodecs": "以陣列形式列出所有偵測到的音訊編解碼器",
  "settings.refReleaseNormalizedTokens": "發行版本解析器產生的已排序正規化標記",
  "settings.refReleaseAudioChannels": "聲道設定（例如 5.1、7.1、2.0）",
  "settings.refReleaseLangsAudio":
    "ISO 639-3 音訊語言代碼（例如 eng、jpn）。包含索引器清單回報、在抓取版本時凍結的語言，以及 Scryer 推斷的語言：dual-audio 或 MULTi 標記會加入作品的原始語言（未指明語言時另加 eng），未標示語言的版本在設定檔要求音訊語言時會加入原始語言。在保留清單快照之前掃描、採用或匯入的檔案，只提供名稱與檔案本身顯示的資訊",
  "settings.refReleaseIndexerLanguages":
    "索引器列表本身回報的 ISO 639-3 音訊語言代碼，於抓取發行時凍結；從不由名稱或作品推斷，索引器未回報時為空",
  "settings.refReleaseLangsSub": "ISO 639-3 字幕語言代碼",
  "settings.refReleaseIsDualAudio":
    "版本名稱帶有雙音軌（dual-audio）標記時為 true",
  "settings.refReleaseIsAtmos": "存在杜比全景聲 (Dolby Atmos) 音訊時為 true",
  "settings.refReleaseIsDV": "偵測到杜比視界 (Dolby Vision) 中繼資料時為 true",
  "settings.refReleaseHasHdrFallback":
    "發行版本解析器偵測到 HDR 後備回退層時為 true",
  "settings.refReleaseDetectedHdr": "偵測到 HDR（非杜比視界）時為 true",
  "settings.refReleaseIsRemux": "完全 Remux（無轉碼）時為 true",
  "settings.refReleaseIsBdDisk": "來源為藍光光碟時為 true",
  "settings.refReleaseStereoscopy":
    "發行版本名稱宣告的立體成像樣式；null 表示未知",
  "settings.refSectionStereoscopy": "— 立體成像樣式",
  "settings.refStereoPresentation":
    "two_d、three_d 或 mixed_2d_3d；這些為名稱聲明，非已驗證的串流屬性",
  "settings.refStereoLayout":
    "side_by_side、top_bottom、frame_sequential、row_interleaved、column_interleaved、checkerboard 或 anaglyph；未指定、衝突或混合時為 null",
  "settings.refStereoSampling": "左右或上下格式為 half 或 full；未知時為 null",
  "settings.refStereoEncoding": "由 3D 標記明確佐證時為 mvc；未知時為 null",
  "settings.refReleaseStereoscopyTokens":
    "標準立體標記：stereo:two_d、stereo:three_d、stereo:mixed_2d_3d、stereo:has_3d、stereo:layout:<layout>、stereo:sampling:half/full、stereo:encoding:mvc 與 stereo:<field>_conflict。為空表示未知。原始 normalized_tokens 保留其原意。",
  "settings.refReleaseRevision":
    "數字發行修訂版：原始版為 0，PROPER/REPACK/RERIP 為 1，REPACK2 為 2，以此類推",
  "settings.refReleaseIsProper": "發行版本標記為 Proper 時為 true",
  "settings.refReleaseIsRepack": "發行版本標記為 Repack 時為 true",
  "settings.refReleaseIsAiEnhanced": "解析器偵測到 AI 增強編碼標記時為 true",
  "settings.refReleaseIsHardcodedSubs":
    "在發行版本名稱中偵測到內嵌/硬字幕時為 true",
  "settings.refReleaseIsPasswordProtected":
    "索引器提供正規化的封存或壓縮包密碼提示時為 true",
  "settings.refReleaseIsHdr10Plus": "從發行版本中繼資料偵測到 HDR10+ 時為 true",
  "settings.refReleaseIsHlg": "從發行版本中繼資料偵測到 HLG 時為 true",
  "settings.refReleaseIs10Bit": "從發行版本中繼資料偵測到 10-bit 視訊時為 true",
  "settings.refReleaseIsUncensored": "發行版本標記為無修剪/無修正時為 true",
  "settings.refReleaseIsDubsOnly": "發行版本標記為僅配音時為 true",
  "settings.refReleaseHasReleaseGroup": "解析出非空的發行小組時為 true",
  "settings.refReleaseIsObfuscated": "發行版本名稱看似混淆時為 true",
  "settings.refReleaseIsRetagged": "發行版本名稱看似被重新標記或轉貼時為 true",
  "settings.refReleaseStreamingService": "偵測到的串流服務標籤（若存在）",
  "settings.refReleaseEdition": "版本標籤，例如 extended、IMAX 或 criterion",
  "settings.refReleaseAnimeVersion": "動漫版本號（例如 v2 或 v3，若存在）",
  "settings.refReleaseEpisodeReleaseType":
    "單集封裝類型，例如 single_episode、multi_episode、season_pack 或 unknown",
  "settings.refReleaseIsSeasonPack":
    "發行版本看似包含完整或部分季度合集時為 true",
  "settings.refReleaseIsMultiEpisode": "發行版本看似包含多集時為 true",
  "settings.refReleaseGroup": "發行小組或上傳者名稱",
  "settings.refReleaseYear": "發行年份",
  "settings.refReleaseParseConf": "解析的信心分數（0.0 至 1.0）",
  "settings.refReleaseSizeBytes":
    "檔案大小位元組數（使用 scryer.size_gib() 進行轉換）",
  "settings.refReleaseAgeDays": "發行版本發布至今的天數",
  "settings.refReleaseThumbsUp": "索引器好評 / 贊同票數",
  "settings.refReleaseThumbsDown": "索引器差評 / 反對票數",
  "settings.refReleaseInfoHash":
    "所列種子的 BitTorrent v1 資訊雜湊，為 40 位小寫十六進位數字。Usenet、僅 v2 的種子以及索引器未回報時為 null",
  "settings.refReleaseTracker":
    "清單項目所連結種子頁面的 Tracker：animebytes 或 nyaa。其他項目皆為 null",
  "settings.refReleaseTrackerTorrentId":
    "該種子在此 Tracker 上的編號（文字）。tracker 為 null 時一律為 null",
  "settings.refReleaseExtra":
    "外掛程式提供的中繼資料物件，可透過 input.release.extra.<key> 讀取",
  "settings.refReleaseProtocol":
    "下載協定：usenet、torrent 或 http；不明時為 null。在匯入及之後重新評分時沿用清單上的值。除非其清單保留了協定中繼資料，否則歷史檔案仍為不明。",
  "settings.ruleTestListingProtocol": "下載協定",
  "settings.ruleTestModeLabel": "要測試的內容",
  "settings.ruleTestModeRelease": "發行名稱",
  "settings.ruleTestModeStoredFile": "測試已儲存的檔案",
  "settings.ruleTestStoredFile": "已儲存的檔案",
  "settings.ruleTestStoredFileHelp":
    "以檔案本身的大小及抓取時保存的索引器清單事實評分。",
  "settings.ruleTestStoredFileSelectTitle": "請先選取媒體庫作品",
  "settings.ruleTestStoredFileLoading": "正在載入檔案…",
  "settings.ruleTestStoredFilePlaceholder": "選取檔案",
  "settings.ruleTestStoredFileNone": "此作品或此集沒有檔案",
  "settings.ruleTestStoredFileFilter": "篩選檔案",
  "settings.ruleTestStoredFileLoadFailed": "無法載入此作品的檔案。",
  "settings.ruleTestListingFacts": "清單事實",
  "settings.ruleTestListingFactsHelp":
    "選用的索引器清單事實。留空的項目對規則而言為不明（null）。發行的年齡從發布時間計算到現在。",
  "settings.ruleTestListingPublishedAt": "發布時間",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31、2024-01-31T12:00:00Z 或 Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "讚",
  "settings.ruleTestListingThumbsDown": "倒讚",
  "settings.ruleTestListingInfoHash": "資訊雜湊",
  "settings.ruleTestListingDetailsUrl": "詳細資訊連結（AnimeBytes 或 Nyaa）",
  "settings.ruleTestListingTrackerTorrent": "Tracker 上的種子",
  "settings.ruleTestListingPasswordProtected": "受密碼保護",
  "settings.ruleTestListingUnknown": "不明",
  "settings.ruleTestListingYes": "是",
  "settings.ruleTestListingNo": "否",
  "settings.ruleTestListingIndexerLanguages": "索引器語言（以逗號分隔）",
  "settings.ruleTestListingExtra": "額外屬性（JSON 物件）",
  "settings.ruleTestListingPublishedAtInvalid":
    "發布時間必須是日期（2024-01-31）、含秒數與時區的 RFC 3339 時間（2024-01-31T12:00:00Z），或 RFC 2822 日期（Wed, 31 Jan 2024 12:00:00 +0000）。",
  "settings.ruleTestListingVotesInvalid": "票數必須是零或以上的整數。",
  "settings.ruleTestListingInfoHashInvalid":
    "資訊雜湊必須是 40 位十六進位數字或 32 個 base32 字元。",
  "settings.ruleTestListingExtraInvalid": "額外屬性必須是 JSON 物件。",
  "settings.ruleTestResultRelease": "已評分的發行",
  "settings.ruleTestResultListingUnknown":
    "清單事實不明：此檔案是在開始保存清單快照之前掃描、採用或匯入的，因此對規則而言每項清單事實皆為 null。",
  "settings.ruleTestResultAgeDays": "年齡（天）",
  "settings.ruleTestResultAgeAtGrab": "抓取時 {{days}}",
  "settings.ruleTestResultCapturedAt": "擷取時間",
  "settings.refSectionProfile": "— 使用中的品質設定檔設定",
  "settings.refProfileId": "設定檔唯一識別碼",
  "settings.refProfileName": "設定檔顯示名稱",
  "settings.refProfileMain":
    "這是否為該作品的主要品質設定檔；額外新增的品質設定檔為 false",
  "settings.refProfileQualityTiers": "可接受品質層級的已排序清單",
  "settings.refProfileArchivalQuality": "視為封存標準的最高品質層級",
  "settings.refProfileAllowUnknown": "是否接受無法識別的品質",
  "settings.refProfileSourceAllow": "允許的來源（為空表示允許所有來源）",
  "settings.refProfileSourceBlock": "已封鎖的來源",
  "settings.refProfileVCodecAllow": "允許的視訊編解碼器（為空表示允許所有）",
  "settings.refProfileVCodecBlock": "已封鎖的視訊編解碼器",
  "settings.refProfileACodecAllow": "允許的音訊編解碼器（為空表示允許所有）",
  "settings.refProfileACodecBlock": "已封鎖的音訊編解碼器",
  "settings.refProfileAtmosPreferred":
    "設定檔在可用時優先選擇杜比全景聲 (Dolby Atmos)",
  "settings.refProfileDVAllowed": "接受杜比視界 (Dolby Vision) 發行版本",
  "settings.refProfileHdrAllowed": "接受 HDR 發行版本",
  "settings.refProfilePreferRemux": "設定檔優先選擇完整 Remux 發行版本",
  "settings.refProfileAllowBdDisk": "接受藍光光碟來源",
  "settings.refProfileAllowUpgrades": "允許升級現有檔案",
  "settings.refProfilePreferDualAudio": "設定檔優先選擇雙語音訊發行版本",
  "settings.refProfileRequiredLangs": "必要的音訊語言（ISO 639-3 代碼）",
  "settings.refProfileScoringPersona":
    "解析後的人物誌：balanced、audiophile、efficient 或 compatible",
  "settings.refProfileScoringOverrides":
    "明確的設定檔選擇；null 保持人物誌預設值不變",
  "settings.refSectionScoringOverrides": "— 評分覆寫",
  "settings.refOverrideX265": "允許非 4K HEVC；null 繼承人物誌預設值",
  "settings.refOverrideDolbyVision":
    "拒絕無後備回退層的杜比視界；null 繼承人物誌預設值",
  "settings.refOverrideCompact": "偏好精簡編碼；null 繼承人物誌預設值",
  "settings.refOverrideLossless": "偏好無損音訊；null 繼承人物誌預設值",
  "settings.refOverrideUpscaled":
    "對倍線/畫質提升的發行版本進行扣分；null 繼承人物誌預設值",
  "settings.refCtxCoverageTotalRuntime":
    "發行版本涵蓋範圍的總播放時間（分鐘，若已知）",
  "settings.refCtxCoverageMemberRuntime":
    "涵蓋成員的單一播放時間（分鐘，若已知）",
  "settings.refCtxCoverageMemberCount": "涵蓋成員的數量（若已知）",
  "settings.refSectionContext": "— 作品與搜尋情境",
  "settings.refCtxTitleId": "已知具體作品時的 Scryer 內部作品識別碼",
  "settings.refCtxLibraryName":
    "當評估範圍限定於特定媒體庫時的解析後媒體庫名稱",
  "settings.refCtxMediaType":
    "正在評估的媒體面向，通常為 movie、series 或 anime",
  "settings.refCtxCategory": "用於評分與規則評估的分類提示",
  "settings.refCtxOriginalLanguage": "正規化的原始作品語言（若中繼資料有提供）",
  "settings.refCtxOriginalCountry": "正規化的原始作品國家（若中繼資料有提供）",
  "settings.refCtxInferredOriginalAudioLanguage":
    "為未標記發行版本推斷的正規化原始音訊語言",
  "settings.refCtxTags":
    "作品上的使用者自訂標籤（小寫），來自管理員在「設定」中維護的標籤註冊表；排除保留的 scryer: 設定項目",
  "settings.refCtxHasExisting":
    "已有檔案佔用此槽位時為 true。僅在下載後的匯入檢查時設定；為索引器結果評分時一律為 false",
  "settings.refCtxExistingScore":
    "槽位中現有檔案的完整評分（包含規則）。僅在下載後的匯入檢查時設定；其他情況為 null",
  "settings.refCtxSearchMode":
    "評分的使用場合：canonical（搜尋、抓取與媒體庫評分）或 post_download（對已下載檔案的匯入檢查）",
  "settings.refCtxRuntimeMin":
    "受評內容的播放長度（分鐘）；多集或整季版本會將各集加總",
  "settings.refCtxIsAnime": "作品分類為動漫時為 true",
  "settings.refCtxIsFiller": "單集標記為過場/動畫原創時為 true",
  "settings.refSectionBuiltinScore": "— 內建評分引擎結果",
  "settings.refBuiltinTotal":
    "來自內建評分引擎的總分。存在基準規則（baseline）時，後續規則在此看到的是基準小計，而基準規則本身看到的是 0",
  "settings.refBuiltinBlocked": "內建規則封鎖此發行版本時為 true",
  "settings.refBuiltinCodes":
    "已套用的評分代碼清單（例如 quality_resolution_1080p）。存在基準規則（baseline）時，也包含其代碼",
  "settings.refSectionFile":
    "— 已分析的檔案中繼資料（為索引器結果評分時為 null）",
  "settings.refFileVideoCodec": "透過媒體分析驗證的視訊編解碼器",
  "settings.refFileVideoWidth": "以像素為單位的已驗證視訊寬度",
  "settings.refFileVideoHeight": "以像素為單位的已驗證視訊高度",
  "settings.refFileVideoBitrateKbps": "以 kbps 為單位的已驗證視訊位元速率",
  "settings.refFileVideoBitDepth": "已驗證的視訊位元深度",
  "settings.refFileVideoHdrFormat":
    "已驗證的 HDR 格式，例如 Dolby Vision、HDR10、HDR10+ 或 HLG",
  "settings.refFileDoviProfile": "杜比視界 Profile 設定檔編號（若存在）",
  "settings.refFileDoviBlCompatId": "杜比視界基礎層相容性 ID（若存在）",
  "settings.refFileVideoFrameRate": "來自媒體分析的已驗證幀率字串",
  "settings.refFileVideoProfile":
    "已驗證的編解碼器規格設定（例如 Main 10 或 High）",
  "settings.refFileAudioCodec": "主要已驗證音訊編解碼器",
  "settings.refFileAudioProfile":
    "主要已驗證音訊規格或延伸標籤，例如 LC、Dolby TrueHD + Dolby Atmos 或 DTS-HD MA + DTS:X IMAX",
  "settings.refFileAudioChannels": "主要已驗證聲道數",
  "settings.refFileAudioBitrateKbps": "以 kbps 為單位的已驗證音訊位元速率",
  "settings.refFileAudioLanguages": "來自實際檔案偵測到的所有音訊語言",
  "settings.refFileAudioStreams":
    "個別音訊串流詳細資訊；請參閱下方的 input.file.audio_streams[]",
  "settings.refFileSubtitleLanguages": "來自實際檔案偵測到的所有字幕語言",
  "settings.refFileSubtitleCodecs": "來自實際檔案偵測到的所有字幕編解碼器",
  "settings.refFileSubtitleStreams":
    "個別字幕串流詳細資訊；請參閱下方的 input.file.subtitle_streams[]",
  "settings.refFileHasMultiAudio": "實際檔案中存在多個音軌串流時為 true",
  "settings.refFileDurationSeconds": "以秒為單位的已驗證播放時間",
  "settings.refFileNumChapters": "容器提供章節時的已驗證章節數",
  "settings.refFileContainerFormat": "已驗證的容器格式，例如 matroska 或 mp4",
  "settings.refSectionAudioStreams": "— 巢狀音訊串流項目",
  "settings.refAudioStreamCodec": "個別串流的音訊編解碼器",
  "settings.refAudioStreamProfile": "個別串流的已驗證音訊規格或延伸標籤",
  "settings.refAudioStreamChannels": "個別串流的聲道數",
  "settings.refAudioStreamLanguage": "個別串流的語言代碼",
  "settings.refAudioStreamName": "個別音訊軌道標題（若可用）",
  "settings.refAudioStreamBitrateKbps": "以 kbps 為單位的個別串流位元速率",
  "settings.refSectionSubtitleStreams": "— 巢狀字幕串流項目",
  "settings.refSubtitleStreamCodec": "個別串流的字幕編解碼器",
  "settings.refSubtitleStreamLanguage": "個別串流的語言代碼",
  "settings.refSubtitleStreamName": "個別字幕軌道標題（若可用）",
  "settings.refSubtitleStreamForced": "字幕串流標記為強制 (Forced) 時為 true",
  "settings.refSubtitleStreamDefault": "字幕串流標記為預設 (Default) 時為 true",
  "settings.refSectionBuiltins": "自訂 Scryer 函式",
  "settings.refBuiltinsIntro":
    "除了核心 Rego 內建函式、regex 與 time 之外，您的 Rego 規則亦可使用這些輔助函式。其他 OPA 內建函式群組，例如 encoding、glob、semver、net 與 http，則無法使用。",
  "settings.refFnBlockScore": "返回可由其他加分抵消的 -10000 分懲罰",
  "settings.refFnSizeGib":
    "將位元組數轉換為 GiB（例如 scryer.size_gib(input.release.size_bytes) > 50）",
  "settings.refFnLangMatches":
    '比對包含別名的 ISO 639-3 代碼（例如 scryer.lang_matches("jpn", "ja") 為 true）',
  "settings.refFnNormalizeSource":
    '正規化來源名稱（例如 "webdl" 轉換為 "WEB-DL"）',
  "settings.refFnNormalizeCodec":
    '正規化編解碼器名稱（例如 "h264" 轉換為 "H.264"）',
  "settings.refSectionSandbox": "沙盒與限制",
  "settings.refSandboxIntro":
    "所有使用者規則皆在具備下列限制的沙盒 Rego 評估器內執行：",
  "settings.refSandboxNoIO":
    "無網路或檔案系統存取權限 — 規則無法發出 HTTP 請求、讀取檔案或執行任何 I/O。如 http.send 等標準 OPA 內建函式皆無法使用。",
  "settings.refSandboxPkgIsolation":
    "套件隔離 — 每條規則會自動命名空間隔離至其獨立的 package，且無法修改其他規則。非基準（baseline）規則可透過 data.scryer.rules.user.<id> 讀取其他規則的輸出。",
  "settings.refSandboxReadOnly":
    "唯讀輸入 — 規則僅能讀取輸入文件。規則無法修改應用程式狀態或在多次評估之間保留資料。",
  "settings.refSandboxOutputRestricted":
    "輸出僅限 score_entry — 每條規則僅會擷取 score_entry 對應表。任何其他定義或指派皆會被忽略。",
  "settings.refSandboxIntegerOnly":
    "分數增減僅限整數 — score_entry 中的值必須為 i32 範圍內的整數。驗證期間會拒絕浮點數（請使用 round() 或 ceil() 轉換）。",
  "settings.refSandboxValidation":
    "儲存前驗證 — 規則在儲存前會針對合成輸入進行編譯與模擬試行測試。無效的規則將被拒絕。",
  "settings.refSandboxErrorIsolation":
    "錯誤隔離 — 若單一規則在執行階段失敗，所有其他規則仍會繼續正常評估。評分時，失敗會記錄在日誌中，且該規則貢獻 0 分。在下載後的匯入檢查時，您的規則失敗會暫緩匯入以待審查。",
  "settings.refSectionOutput": "規則輸出格式",
  "settings.refOutputIntro":
    "規則必須定義一個 score_entry 規則，回傳一個將字串索引鍵（評分代碼）對應至整數值（分數增減）的 map。正值提升發行版本，負值懲罰發行版本，而 scryer.block_score() 則提供可復原的 -10000 懲罰分。資格是在計算所有貢獻後決定的；強制的品質設定檔要求仍具阻擋性。以檔案為基礎的規則在下載前自然會成為無操作 (no-op)，因為 input.file 在下載後評估之前皆為 null。",
  "settings.subtitles": "字幕",
  "settings.subtitlesDescription":
    "設定字幕語言、比對閾值、同步行為以及提供者連線。",
  "settings.existingSubtitleProviders": "已設定的字幕提供者",
  "settings.subtitleProviderType": "提供者",
  "settings.subtitleProviderStatus": "狀態",
  "settings.subtitleProviderFacets": "內容類型",
  "settings.subtitleProviderFacetsHelp":
    "Scryer 僅會針對所選的內容類型向此提供者搜尋字幕。外掛程式推薦會填入這些預設值，但不會限制您的選擇。",
  "settings.subtitleProviderEmpty": "尚未設定任何字幕提供者。",
  "settings.subtitleProviderCreate": "新增字幕提供者",
  "settings.subtitleProviderCreateNew": "建立新的字幕提供者",
  "settings.subtitleProviderEdit": "編輯字幕提供者",
  "settings.subtitleProviderConfirmDiscardTitle": "放棄目前的字幕提供者編輯？",
  "settings.subtitleProviderConfirmDiscardDescription":
    "您目前的字幕提供者編輯內容將會遺失。",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "已建立字幕提供者。",
  "settings.subtitleProviderUpdated": "已更新字幕提供者。",
  "settings.subtitleProviderDeleted": "已刪除 {{name}}。",
  "settings.subtitleProviderNoActivity": "尚無活動",
  "settings.subtitleProviderDisabledUntil": "已停用至 {{time}}",
  "settings.subtitleProviderLastError": "上次錯誤於 {{time}}",
  "settings.subtitleProviderUnknownType":
    "此提供者類型已安裝，但其欄位架構結構尚不可用。",
  "settings.subtitleProviderSecretStored": "保留已儲存的值，除非手動替換",
  "settings.sub.languages": "字幕語言",
  "settings.sub.languagePickerAriaLabel": "選擇字幕語言",
  "settings.sub.languagePickerSelect": "選擇語言...",
  "settings.sub.languagePickerSearch": "搜尋語言...",
  "settings.sub.languagePickerEmpty": "未找到語言",
  "settings.sub.languagePickerRemove": "刪除{{language}}",
  "settings.sub.hiPreference": "聽力障礙人士",
  "settings.sub.forcedOnly": "僅強制字幕",
  "settings.sub.minScoreSeries": "影集最低匹配分數",
  "settings.sub.minScoreMovie": "電影最低匹配分數",
  "settings.sub.minScoreHelp":
    "低於此分數的字幕將被跳過。劇集需要更高的閾值，因為劇集級別的匹配必須精確。",
  "settings.sub.searchInterval": "搜尋間隔（小時）",
  "settings.sub.autoDownload": "匯入時自動下載",
  "settings.sub.excludeAi": "排除 AI 翻譯的字幕",
  "settings.sub.excludeMachine": "排除機器翻譯的字幕",
  "settings.sub.hiExclude": "排除聽障字幕",
  "settings.sub.hiAccept": "接受聽障字幕",
  "settings.sub.hiRequire": "要求聽障字幕",
  "settings.sub.forcedRow": "強制",
  "settings.sub.addForcedRow": "也需要強制字幕",
  "settings.sub.addFullRow": "也需要完整字幕",
  "settings.sub.profilesTitle": "語言配置",
  "settings.sub.profilesDescription":
    "每個媒體庫需要的字幕語言。沒有配置的媒體庫會使用預設配置。",
  "settings.sub.profileNew": "新增配置",
  "settings.sub.profileEdit": "編輯配置",
  "settings.sub.profileDefaultBadge": "預設",
  "settings.sub.profileNoLanguages": "沒有語言",
  "settings.sub.profileNoLanguagesHelp": "沒有語言的配置不需要任何字幕。",
  "settings.sub.libraryProfiles": "媒體庫配置",
  "settings.sub.libraryProfileLabel": "{{library}} 的配置",
  "settings.sub.profileAudioCondition": "音訊條件",
  "settings.sub.profileAudioAny": "一律",
  "settings.sub.profileAudioSkip": "音訊為此語言時略過",
  "settings.sub.profileAudioOnly": "僅在音訊為此語言時",
  "settings.sub.profileCutoff": "截止",
  "settings.sub.profileCutoffHelp": "找到此項後停止搜尋。",
  "settings.sub.profileCutoffNone": "需要所有語言",
  "settings.sub.profileCutoffAny": "任一種語言",
  "settings.sub.profileSaved": "已儲存配置 {{name}}。",
  "settings.sub.profileDeleted": "已刪除配置 {{name}}。",
  "settings.sub.profileDeleteConfirm": "要刪除字幕配置 {{name}} 嗎?",
  "settings.sub.profileDeleteDescription":
    "仍被媒體庫或作品使用的配置無法刪除。",
  "settings.sub.profileInUseByLibrary":
    "媒體庫 {{library}} 正在使用此字幕配置。請先為它選擇其他配置。",
  "settings.sub.profileInUseByTitle":
    "作品 {{title}} 正在使用此字幕配置。請先為它選擇其他配置。",
  "settings.sub.libraryProfileSaved": "已更新 {{library}} 的字幕配置。",
  "settings.sub.removeLanguageRow": "移除此列",
  "settings.sub.countImageSubtitles": "計入內嵌圖像字幕",
  "settings.sub.countImageSubtitlesHelp":
    "影片內的 PGS 和 VobSub 音軌算作該語言。關閉後仍會下載文字字幕。評論音軌從不計入。",
  "settings.sub.syncEnabled": "自動校正字幕時間軸",
  "settings.sub.syncEnabledHelp": "使用音訊分析來修正已下載字幕的時間偏移。",
  "settings.sub.syncThresholdSeries": "自動更正低於此分數（影集）",
  "settings.sub.syncThresholdMovie": "自動更正低於此分數（電影）",
  "settings.sub.syncThresholdHelp":
    "低分字幕更有可能出現時間問題。高於此分數的字幕被認為是適時的。",
  "settings.sub.syncMaxOffset": "最大校正（秒）",
  "settings.sub.syncMaxOffsetHelp":
    "跳過大於此值的時間變化，以避免損壞可能已經足夠接近的字幕。",
  "settings.sub.syncPluginRequiredTitle": "需要增強字幕同步外掛程式",
  "settings.sub.syncPluginRequiredDescription":
    "安裝 {{plugin}} 以解除鎖定自動時間校準設定。",
  "settings.sub.syncPluginLoadingCatalog": "正在檢查外掛程式目錄…",
  "settings.sub.syncPluginInstall": "安裝外掛程式",
  "settings.sub.syncPluginInstalling": "正在安裝…",
  "settings.sub.syncPluginUnavailable":
    "外掛程式目錄中未提供增強字幕同步外掛程式。",
  "settings.sub.syncPluginBlocked": "無法安裝增強字幕同步外掛程式：{{reason}}",
  "settings.sub.syncPluginDisabled":
    "增強字幕同步已安裝但已停用。請在「外掛程式」中啟用它以使用時間校準。",
  "settings.sub.syncPluginInstalled": "已安裝 {{plugin}}",
  "settings.sub.syncPluginLoadFailed": "無法載入外掛程式目錄。",
  "settings.sub.syncPluginInstallFailed": "無法安裝 {{plugin}}：{{error}}",
  "settings.postProcessing": "後處理",
  "settings.pp.title": "後處理指令碼",
  "settings.pp.description":
    "匯入媒體後腳本會自動執行。阻塞指令碼按優先順序執行。即發即忘指令碼並行執行，不會延遲匯入管道。",
  "settings.pp.noScripts": "未配置後處理指令碼。",
  "settings.pp.name": "指令碼名稱",
  "settings.pp.namePlaceholder": "例如通知叢",
  "settings.pp.descriptionLabel": "描述",
  "settings.pp.descriptionPlaceholder": "這個指令碼有什麼作用？",
  "settings.pp.scriptType": "指令碼型別",
  "settings.pp.filePath": "檔案路徑",
  "settings.pp.filePathHelp": "伺服器上可執行指令碼的路徑。",
  "settings.pp.blocking": "阻塞",
  "settings.pp.fireAndForget": "發射即忘",
  "settings.pp.executionMode": "執行模式",
  "settings.pp.timeout": "超時（秒）",
  "settings.pp.timeoutLabel": "超時",
  "settings.pp.priority": "優先順序",
  "settings.pp.priorityHelp": "數字較小的先執行。",
  "settings.pp.facets": "適用於",
  "settings.pp.debug": "捕獲指令碼輸出",
  "settings.pp.runHistory": "執行歷史",
  "settings.pp.noRuns": "尚未執行死刑。",
  "settings.pp.outputNotCaptured":
    "未捕獲輸出。對此指令碼啟用除錯模式以檢視輸出。",
  "settings.pp.envHeading": "環境變數",
  "settings.pp.envDescription":
    "指令碼會在 SCRYER_METADATA 中接收 JSON 負載，以及下方顯示的便利變數。當 Scryer 沒有這些資料時，值可能為 null。",
  "settings.pp.created": "指令碼已建立。",
  "settings.pp.updated": "指令碼已更新。",
  "settings.pp.deleted": "指令碼已刪除。",
  "settings.pp.toggled": "指令碼{{state}}。",
  "settings.pp.createNewScript": "建立新指令碼",
  "settings.pp.confirmDiscardTitle": "放棄目前的後處理指令碼編輯？",
  "settings.pp.confirmDiscardDescription":
    "您目前的後處理指令碼編輯內容將會遺失。",
  "settings.pp.inlineShellConfirmTitle": "允許內嵌 Shell 指令碼？",
  "settings.pp.inlineShellConfirmDescription":
    "內嵌後處理指令碼會在匯入完成後透過伺服器 shell 執行。請僅儲存您已審查並信任的指令碼。",
  "settings.pp.inlineShellConfirm": "允許內嵌 Shell",
  "settings.plugins": "外掛",
  "settings.scripts": "指令碼",
  "settings.pluginRuntimeMemoryEstimate": "預估的外掛程式執行階段記憶體用量",
  "settings.pluginsRefresh": "重新整理登入檔",
  "settings.pluginAutoUpdateEnabled": "自動更新外掛補丁",
  "settings.pluginAutoUpdateEnabledHelp":
    "啟用後，計劃任務“Plugin Catalog Refresh”（或手動執行該任務）會將官方外掛更新到最新補丁版本，例如 1.0.1 → 1.0.2，並在有可用的最佳化構建時為已安裝版本安裝該構建。次版本和主版本仍由運維人員控制。",
  "settings.pluginsUpdateAll": "全部更新",
  "settings.pluginsUpdatingAll": "正在全部更新…",
  "settings.host": "主機",
  "settings.port": "埠",
  "settings.baseUrl": "基礎 URL",
  "settings.externalUrl": "外部 URL",
  "settings.externalUrlHint":
    "用於 Jellyfin 或 Emby 播放連結的瀏覽器公開 URL。",
  "label.watchIn": "觀看於",
  "settings.pluginsInstalled": "已安裝",
  "settings.pluginsAvailable": "可用",
  "settings.pluginsNoInstalled": "沒有已安裝的外掛。",
  "settings.pluginsNoAvailable": "沒有匹配當前過濾條件的外掛。",
  "settings.pluginsNoPlugins": "未找到外掛。重新整理登入檔以檢查可用外掛。",
  "settings.pluginAllCategories": "所有分類",
  "settings.pluginCategoryIndexer": "索引器",
  "settings.pluginCategoryUsenetIndexer": "Usenet 索引器",
  "settings.pluginCategoryTorrentIndexer": "Torrent 索引器",
  "settings.pluginCategoryDownloadClient": "下載使用者端",
  "settings.pluginCategoryArchiveExtractor": "壓縮包提取",
  "settings.pluginCategoryNotification": "通知",
  "settings.pluginCategorySubtitleProvider": "字幕提供程式",
  "settings.pluginOfficialOnly": "僅官方",
  "settings.pluginInstall": "安裝",
  "settings.pluginInstalling": "安裝中…",
  "settings.pluginInstallDownloading": "正在下載",
  "settings.pluginInstallVerifying": "正在驗證",
  "settings.pluginInstallInstalling": "正在安裝",
  "settings.pluginUninstall": "解除安裝",
  "settings.pluginRevertToBundled": "恢復為內建版本",
  "settings.pluginRevert": "恢復",
  "settings.pluginUninstallWarning":
    "解除安裝此外掛會永久刪除它的所有設定。若要保留設定，請改為停用外掛。",
  "settings.pluginRevertToBundledWarning":
    "這會移除 '{{name}}' 的已下載覆蓋版本，並恢復為內建外掛。",
  "settings.pluginBuiltin": "內建",
  "settings.pluginInstalled": "已安裝",
  "settings.pluginOfficial": "官方",
  "settings.pluginVerifiedCommunity": "已驗證社群",
  "settings.pluginUnverified": "未驗證",
  "settings.pluginBeta": "測試版",
  "settings.pluginDeprecated": "已棄用",
  "settings.pluginBlocked": "已封鎖",
  "settings.pluginBlockedNotRunning": "未執行",
  "settings.pluginSource": "來源",
  "settings.pluginDocs": "說明文件",
  "settings.pluginInstallManually": "手動安裝",
  "settings.pluginManualUploadTitle": "上傳本機檔案",
  "settings.pluginManualUploadHelp":
    "上傳本機外掛程式組建以進行快速迭代。Scryer 接受原始 .wasm 檔案與 .wasm.zst 套件。",
  "settings.pluginManualUploadSelect": "選取外掛程式檔案",
  "settings.pluginManualUploadInstall": "審查並安裝檔案",
  "settings.pluginManualUploadNoFile": "未選取外掛程式檔案。",
  "settings.pluginManualUploadFormats": "接受的格式：.wasm 與 .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "手動外掛程式上傳必須為 .wasm 或 .wasm.zst 檔案。",
  "settings.pluginManualUploadConfirmTitle": "安裝本機外掛程式檔案？",
  "settings.pluginManualUploadConfirmDescription":
    "您即將在 Scryer 內部執行未經驗證的本機外掛程式程式碼。請僅安裝您自行建置或明確信任的檔案。",
  "settings.pluginManualUploadConfirmCheckbox":
    "我了解此外掛程式將以其清單所宣告的權限執行自訂程式碼。",
  "settings.pluginManualUploadConfirmAction": "安裝本機外掛程式",
  "settings.pluginManualUploadReplaceTitle": "取代已安裝的外掛程式？",
  "settings.pluginManualUploadReplaceAction": "取代外掛程式",
  "settings.pluginManualRepoTitle": "從 GitHub 存放庫安裝",
  "settings.pluginManualRepoHelp":
    "直接從發布 Scryer 外掛程式目錄格式的 GitHub 外掛程式存放庫安裝未驗證的外掛程式。",
  "settings.pluginManualRepoUrl": "GitHub 外掛程式存放庫",
  "settings.pluginInspectManual": "檢查存放庫",
  "settings.pluginOverride": "覆蓋",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "更新：v{{version}}",
  "settings.pluginUpgrade": "升級到 v{{version}}",
  "settings.pluginOptimizedBuildAvailable": "最佳化構建可用",
  "settings.pluginInstallOptimizedBuild": "安裝最佳化構建",
  "status.pluginInstalled": "外掛'{{name}}'已安裝。",
  "status.pluginInstallAlreadyInProgress":
    "外掛程式「{{name}}」已在安裝或升級中。",
  "status.pluginInstallFailedWithReason":
    "無法安裝外掛「{{name}}」：{{reason}}",
  "status.pluginRevertedToBundled": "外掛'{{name}}'已恢復為內建版本。",
  "status.pluginUninstalled": "外掛'{{name}}'已解除安裝。",
  "status.pluginUpgraded": "外掛'{{name}}'已升級到 v{{version}}。",
  "status.pluginsUpgradeQueued": "已將 {{count}} 個外掛程式的升級加入佇列。",
  "status.pluginAutoUpdateSettingsSaved": "外掛自動更新設定已儲存。",
  "status.pluginToggled": "外掛'{{name}}'已{{state}}。",
  "status.catalogRefreshed": "外掛程式目錄已重新整理。",
  "form.indexerNamePlaceholder": "我的 Newznab 索引器",
  "form.indexerRateLimitSeconds": "查詢間的最少秒數",
  "form.indexerRateLimitSecondsPlaceholder": "無延遲",
  "form.indexerRateLimitSecondsInvalid":
    "查詢間的最少秒數必須是整數，留空表示無延遲。",
  "form.indexerMaxQueriesPerMinute": "每分鐘最多查詢次數",
  "form.indexerMaxQueriesPerMinutePlaceholder": "無限制",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "每分鐘最多查詢次數必須是至少 1 的整數，留空表示無限制。",
  "form.indexerMaxRequestsPerMonth": "每月最多請求次數",
  "form.indexerMaxGrabsPerMonth": "每月最多抓取次數",
  "form.indexerMonthlyLimitPlaceholder": "無限制",
  "form.indexerMonthlyLimitHelp":
    "只計算此 Scryer 執行個體觀察到的流量。抓取會在擷取發行前預留，若結果不確定則仍計入。限制於每月 1 日 00:00 UTC 重設。",
  "form.indexerMaxRequestsPerMonthInvalid":
    "每月最多請求次數必須是至少 1 的整數，留空表示無限制。",
  "form.indexerMaxGrabsPerMonthInvalid":
    "每月最多抓取次數必須是至少 1 的整數，留空表示無限制。",
  "form.indexerMaxRequestsPerDay": "每天最多請求次數",
  "form.indexerMaxGrabsPerDay": "每天最多抓取次數",
  "form.indexerDailyLimitHelp":
    "每日限制依 UTC 日曆日計算，每天 00:00 UTC 重設。",
  "form.indexerMaxRequestsPerDayInvalid":
    "每天最多請求次數必須是至少 1 的整數，留空表示無限制。",
  "form.indexerMaxGrabsPerDayInvalid":
    "每天最多抓取次數必須是至少 1 的整數，留空表示無限制。",
  "form.providerTypePlaceholder": "提供者型別",
  "form.subtitleProviderValidation": "名稱與提供者類型為必填。",
  "form.subtitleProviderFacetsRequired":
    "請至少選擇一種內容類型。Scryer 不會搜尋未設定任何類型的提供者。",
  "form.apiKeyInputPlaceholder": "API 金鑰",
  "form.apiKeyStoredPlaceholder": "已儲存（留空以保留）",
  "form.usernamePlaceholder": "使用者名稱",
  "form.passwordPlaceholder": "密碼",
  "form.newPasswordPlaceholder": "新密碼",
  "form.indexerValidation": "名稱、提供者型別和基礎 URL 為必填項。",
  "qualityProfile.noProfilesFound": "未找到配置。",
  "qualityProfile.createNewProfile": "建立新品質設定檔",
  "qualityProfile.editProfile": "編輯品質配置",
  "qualityProfile.confirmDiscardTitle": "放棄目前的品質設定檔編輯？",
  "qualityProfile.confirmDiscardDescription":
    "您目前對品質設定檔的編輯將會遺失。",
  "qualityProfile.profileNameLabel": "配置名稱",
  "qualityProfile.qualityTiersAndArchival": "品質級別與存檔品質",
  "qualityProfile.qualityPreference": "品質偏好",
  "qualityProfile.qualityPreferenceHelp":
    "最高偏好排在最前。發佈會在判定順序的品質等級步驟中依此順序比較。新層級會新增於最低偏好處。",
  "qualityProfile.moveQualityTierUp": "將 {{value}} 上移",
  "qualityProfile.moveQualityTierDown": "將 {{value}} 下移",
  "qualityProfile.dragQualityTier": "拖曳以重新排序 {{value}}",
  "qualityProfile.noQualityTiersSelected": "未選擇品質級別。",
  "qualityProfile.removeQualityTier": "移除 {{value}} 品質級別",
  "qualityProfile.addQualityTier": "將 {{value}} 新增到選擇",
  "qualityProfile.availableQualityTiers": "可用品質級別",
  "qualityProfile.allQualityTiersSelected": "已選擇所有已知品質級別。",
  "qualityProfile.archivalQuality": "存檔品質",
  "qualityProfile.archivalQualityInfo": "用於長期儲存的品質級別。",
  "qualityProfile.qualityTiers": "品質級別",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "允許 HDR",
  "qualityProfile.detectedHdrAllowedInfo":
    "允許檢測為 HDR 的版本（HDR10、HLG、Dolby Vision 等）。注意：許多版本名稱不明確包含 HDR，因此不保證能完全過濾 HDR 版本。",
  "qualityProfile.allowUnknownQuality": "允許未知品質",
  "qualityProfile.allowUnknownQualityInfo":
    "允許解析器規則無法識別品質的版本。這有助於處理不常見的編碼，但可能允許低置信度的匹配。",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "允許 Dolby Vision 版本。某些顯示器無法正確渲染 Dolby Vision 內容，因此可能並非所有人都需要。",
  "qualityProfile.preferRemux": "偏好 Remux",
  "qualityProfile.preferRemuxInfo":
    "Remux 是物理媒體的完整品質副本。主要適用於 Audiophile 人格。",
  "qualityProfile.allowBdDisk": "BD 光碟",
  "qualityProfile.allowBdDiskInfo":
    "允許 BD/光碟映像版本（ISO/藍光光碟樣式）通過配置。",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "允許升級",
  "qualityProfile.allowUpgradesInfo":
    "允許已管理的副本稍後被更好的匹配替換，但不會超過所選的存檔品質。",
  "qualityProfile.sourceAllowlist": "來源",
  "qualityProfile.videoCodecAllowlist": "影片編碼器",
  "qualityProfile.audioCodecAllowlist": "音訊編碼器",
  "qualityProfile.sourceAllowlistInfo":
    "僅允許匹配所選來源值的版本（例如 WEB-DL、HDTV）。",
  "qualityProfile.sourceBlocklistDefault": "預設不應用來源阻止。",
  "qualityProfile.videoCodecAllowlistInfo":
    "僅允許使用這些影片編碼器編碼的版本。",
  "qualityProfile.videoCodecBlocklistDefault": "預設沒有阻止的影片編碼器。",
  "qualityProfile.audioCodecAllowlistInfo": "僅允許匹配音訊編碼器的版本。",
  "qualityProfile.audioCodecBlocklistDefault": "預設沒有阻止的音訊編碼器。",
  "qualityProfile.noSelectedItems": "未選擇。",
  "qualityProfile.aboutSection": "關於 {{title}}",
  "qualityProfile.useDefaultQualityFallback": "使用預設品質回退",
  "qualityProfile.defaultCategoryProfiles": "預設分類配置",
  "qualityProfile.scoringAndPreferences": "評分與偏好",
  "qualityProfile.scoringAndPreferencesInfo":
    "控制版本的排名和過濾方式。設定評分人格、偏好和升級行為。",
  "qualityProfile.facetPersonaUseDefault": "使用預設",
  "qualityProfile.scoringPersona": "評分人格",
  "qualityProfile.scoringPersonaInfo":
    "優先考慮不同版本品質的預設評分權重。大多數使用者推薦使用 Balanced。",
  "qualityProfile.personaBalanced": "均衡",
  "qualityProfile.personaAudiophile": "發燒友",
  "qualityProfile.personaEfficient": "高效",
  "qualityProfile.personaCompatible": "相容",
  "qualityProfile.scoringOverrides": "評分覆蓋",
  "qualityProfile.scoringOverridesInfo":
    "無論選擇何種人格，都覆蓋特定評分行為。保留為「預設」以使用人格的設定。",
  "qualityProfile.overrideAllowX265Non4k": "非 4K 允許 x265",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "允許 4K 以下解析度的 x265/HEVC 編碼版本。某些裝置在較低解析度下難以處理 x265。",
  "qualityProfile.overrideBlockDvNoFallback": "阻止無回退的 DV",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "阻止缺少 HDR10 回退層的 Dolby Vision 版本，這些版本在非 DV 顯示器上可能顯示綠色/紫色。",
  "qualityProfile.overridePreferCompact": "偏好緊湊編碼",
  "qualityProfile.overridePreferCompactInfo":
    "獎勵較小的、頻寬效率高的編碼。適用於儲存有限或通過較慢連線串流。",
  "qualityProfile.overridePreferLossless": "偏好無損音訊",
  "qualityProfile.overridePreferLosslessInfo":
    "為無損音軌的版本加分（TrueHD、FLAC、DTS-HD MA）。",
  "qualityProfile.overrideBlockUpscaled": "阻止 AI 放大",
  "qualityProfile.overrideBlockUpscaledInfo":
    "阻止經過 AI 放大的版本。這些版本通常有瑕疵且非真正的原生解析度。",
  "qualityProfile.cutoffTier": "閾值級別",
  "qualityProfile.cutoffTierInfo":
    "達到此品質級別（或更高）後停止升級。防止不必要的重新下載。",
  "qualityProfile.cutoffNone": "無閾值",
  "qualityProfile.minScoreToGrab": "抓取最低分數",
  "qualityProfile.minScoreToGrabInfo":
    "僅抓取達到或超過此閾值分數的版本。留空表示無最低要求。",
  "qualityProfile.minScorePlaceholder": "無最低要求",
  "qualityProfile.confirmDeleteTitle": "刪除品質配置",
  "qualityProfile.confirmDeleteDescription":
    "您確定要刪除品質配置檔案“{{name}}”嗎？此操作無法撤消。",
  "qualityProfile.deleteDisabledInUse":
    "該配置檔案正在使用中。刪除之前，將其從所有標題和類別預設值中刪除。",
  "episode.details": "詳情",
  "episode.search": "搜尋",
  "episode.blocklist": "阻止列表",
  "episode.overview": "概覽",
  "episode.fileOnDisk": "硬碟檔案",
  "episode.airDate": "播出日期",
  "episode.numberLabel": "集數",
  "episode.quality": "品質",
  "episode.missing": "缺失",
  "episode.airingToday": "今日播出",
  "episode.notAired": "未播出",
  "episode.noBlockedReleases": "此劇集沒有記錄任何已阻止的釋出資源。",
  "episode.untitledRelease": "未命名釋出",
  "episode.filler": "填充集",
  "episode.recap": "回顧集",
  "episode.titleTba": "待定",
  "episode.special": "特別篇",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "替代",
  "seasonSection.seasonSearchResults": "{{season}} 搜尋結果",
  "seasonSection.noEpisodeRecords": "此季度沒有單集記錄。",
  "seriesOverview.selectColumn": "選取",
  "seriesOverview.layoutSeasonOther": "其他集數",
  "seriesOverview.officialEpisodeNumber": "官方集數：{{number}}",
  "seriesOverview.selectEpisodeForDelete": "選取 {{name}}",
  "seriesOverview.selectSeasonForDelete": "選取 {{name}} 中的所有單集",
  "seriesOverview.deleteSelectedEpisodeFiles": "刪除選取的 {{count}} 個檔案",
  "seriesOverview.deleteEpisodeFilesTitle": "刪除選取的單集檔案",
  "seriesOverview.deleteEpisodeFilesDescription":
    "這將永久刪除磁碟上選取單集的檔案。單集記錄將會保留。",
  "seriesOverview.deleteEpisodeFilesSummary":
    "橫跨 {{episodes}} 個單集的 {{files}} 個檔案",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "{{count}} 個檔案無法預覽，刪除時可能會失敗。",
  "mediaFile.pendingScan": "待掃描",
  "mediaFile.scanFailed": "掃描失敗",
  "mediaFile.reviewRequired": "需要審查",
  "mediaFile.discReviewInventory":
    "來自最新檢查的標題。在您儲存經過驗證的選擇前，已儲存的選取與單集對應將保持不變。",
  "scoring.current": "目前分數",
  "scoring.score": "分數",
  "scoring.previous": "先前分數",
  "scoring.change": "變化",
  "scoring.decision": "決定",
  "scoring.manualOverride": "手動選擇",
  "scoring.needsRefresh": "需要重新整理",
  "scoring.timeSensitive": "具時效性",
  "scoring.customRule": "自訂規則",
  "scoring.systemRule": "系統規則",
  "scoring.rejected": "已拒絕",
  "scoring.refreshOne": "重新整理分數",
  "scoring.refreshSelected": "重新整理分數",
  "scoring.refreshFailed": "無法重新整理分數。請檢查您的選取項目與權限。",
  "mediaFile.primary": "主要",
  "mediaFile.additional": "附加",
  "mediaFile.makePrimary": "設為主要",
  "mediaFile.audioCount": "{{count}} 個音訊",
  "mediaFile.commentary": "評論音軌",
  "mediaFile.audioDescription": "口述影像",
  "mediaFile.hearingImpaired": "聽障輔助字幕",
  "mediaFile.program": "節目 {{id}}",
  "mediaFile.discTitle": "光碟播放標題",
  "mediaFile.discReviewAction": "光碟需要關注",
  "mediaFile.discOutcomeAutomatic":
    "正在播放標題 {{id}} ({{duration}})，系統已自動選擇最長的完整標題。",
  "mediaFile.discOutcomeManual":
    "正在播放標題 {{id}} ({{duration}})，由您手動選擇。此光碟已關閉自動選取。",
  "mediaFile.discOutcomeUnselected": "無法選擇可播放的標題。請在下方選取一個。",
  "mediaFile.discOutcomeIncomplete":
    "選取的標題檢查未完成 ({{status}})。請選擇完整的標題或重新檢查檔案。",
  "mediaFile.discChooseTitle": "應播放哪個標題",
  "mediaFile.discAutomaticCurrent": "目前標題 {{id}}",
  "mediaFile.discTitleChapterCount": "{{count}} 個章節",
  "mediaFile.discTitleAudioCount": "{{count}} 條音訊軌",
  "mediaFile.discTitleNotSelectable": "檢查狀態：{{status}}",
  "mediaFile.discTitleMissing": "光碟上已不存在",
  "mediaFile.discPlaying": "播放中",
  "mediaFile.discUseTitle": "使用此標題",
  "mediaFile.discStreamsAndChapters": "串流與章節",
  "mediaFile.discTechnicalDetails": "技術詳細資料",
  "mediaFile.discTitleIdentity": "標題 {{id}}",
  "mediaFile.discInspectTitles": "檢查標題串流與章節",
  "mediaFile.discAngleInventory":
    "{{count}} 個視角。可用時媒體檢查將涵蓋第一視角。",
  "mediaFile.discTitleAliases": "等效標題 ID：{{ids}}",
  "mediaFile.discTitleBudgetExhausted": "此標題的檢查已達探測上限。",
  "mediaFile.discTitleStreams": "標題串流",
  "mediaFile.discTitleStreamsUnknown": "未復原此標題的串流中繼資料。",
  "mediaFile.discTitleChapters": "標題章節",
  "mediaFile.discTitleChaptersUnknown": "未復原此標題的章節中繼資料。",
  "mediaFile.discChapterIdentity": "章節 {{id}}",
  "mediaFile.discEpisodeMapping": "將光碟標題對應至單集",
  "mediaFile.discMappingScope":
    "為每個已編排的播放標題選擇一個單集。未對應的標題不會使該單集變為可用。ISO 映像檔保持為單一檔案。",
  "mediaFile.discMappingSave": "儲存單集對應",
  "mediaFile.discMappingFailed": "無法儲存單集對應",
  "mediaFile.discMappingLoading": "正在載入單集…",
  "mediaFile.discMappingNone": "無對應單集",
  "mediaFile.discAutomatic": "自動選擇最長有效標題",
  "mediaFile.discSaving": "正在檢查標題…",
  "mediaFile.discSelectionFailed": "無法儲存光碟標題選取",
  "mediaFile.analysisHeading": "媒體檢查狀態：{{status}}",
  "mediaFile.analysisLatestInspection": "最新檢查狀態：{{status}}，於 {{time}}",
  "mediaFile.analysisPreviousRetained": "保留先前的儲存檢查結果。",
  "mediaFile.analysisNoneSaved": "此檔案尚未儲存任何檢查記錄。",
  "mediaFile.analysisBudgetExhausted": "檢查預算額度已耗盡。",
  "mediaFile.analysisSummary":
    "片長 {{duration}} · 整體 {{overall}} · 視訊 {{video}}",
  "mediaFile.analysisBudgetStopped": "檢查達到探測上限後已停止。",
  "mediaFile.analysisProgram": "節目 {{id}}",
  "mediaFile.analysisProgramStreams": "串流 {{ids}}",
  "mediaFile.analysisSelected": "已選取",
  "mediaFile.analysisChapters": "章節",
  "mediaFile.analysisAttachments": "附件",
  "mediaFile.analysisUnknownType": "未知類型",
  "mediaFile.analysisBytes": "{{count}} 個位元組",
  "mediaFile.analysisCaptionService":
    "{{standard}} 隱藏字幕服務 {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "未知語言",
  "mediaFile.streamUnknownCodec": "未知編碼",
  "mediaFile.streamLanguage": "語言",
  "mediaFile.streamProfileLevel": "設定檔 / 等級",
  "mediaFile.streamBitrate": "位元率",
  "mediaFile.streamEstimatedBitrate": "估計位元率",
  "mediaFile.streamDimensions": "解析度尺寸",
  "mediaFile.streamPixelFormat": "像素格式 / 色深",
  "mediaFile.streamFieldOrder": "圖場順序",
  "mediaFile.streamAspectRotation": "寬高比 / 旋轉",
  "mediaFile.streamDeclaredFrameRate": "標稱影格率",
  "mediaFile.streamObservedFrameRate": "實測影格率",
  "mediaFile.streamVfrUnknown": "未知可變影格率",
  "mediaFile.streamVfrObserved": "偵測到可變影格率 (VFR)",
  "mediaFile.streamVfrNotObserved": "固定影格率 (CFR)",
  "mediaFile.streamHdr": "HDR 訊號",
  "mediaFile.streamNoHdr": "無",
  "mediaFile.streamColor": "色彩原色 / 傳輸特性 / 矩陣",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "母帶亮度",
  "mediaFile.streamDolbyVision": "Dolby Vision 設定檔 / 相容性",
  "mediaFile.streamChannels": "聲道 / 聲道配置",
  "mediaFile.streamSampleRate": "取樣率 / 格式",
  "mediaFile.streamSampleDepth": "取樣深度",
  "mediaFile.streamUnknownLayout": "未知配置",
  "mediaFile.diagnose": "檢查結構標頭",
  "mediaFile.diagnosing": "正在檢查標頭…",
  "mediaFile.diagnosticsFailed": "無法檢查此檔案",
  "mediaFile.diagnosticsScope":
    "局部標頭取樣不會驗證每個封包或解碼後的畫面及音訊內容。",
  "mediaFile.diagnosticsRead":
    "{{bytes}} 個位元組讀取於 {{milliseconds}} 毫秒內",
  "mediaFile.diagnosticsSamples":
    "已取樣 {{packets}} 個傳輸封包與 {{frames}} 個影格標頭",
  "mediaFile.diagnosticsCoverage": "已檢查來源位元組的 {{percent}}%",
  "mediaFile.diagnosticsRanges": "已檢查的位元組範圍",
  "mediaFile.diagnosticsTruncated": "由於達到報告上限，省略了部分範圍或警告。",
  "mediaFile.subtitleCount": "{{count}} 個字幕",
  "mediaFile.delete": "刪除檔案",
  "mediaFile.deletePermanently": "永久刪除",
  "mediaFile.deleteRecycleHint":
    "刪除會將檔案移到資源回收筒，可從中還原。其 .nfo 與字幕檔案保留在原處。",
  "mediaFile.markBad": "標記為不良",
  "mediaFile.markBadFile": "標記為不良：{{file}}",
  "mediaFile.numberedVersion": "檔案版本 {{number}}",
  "mediaFile.markBadDescription":
    "將 {{file}} 回報為不良。接下來的處理由回報規則或管理員決定。",
  "mediaFile.markBadOnly": "僅標記為不良",
  "mediaFile.markBadOnlyHint":
    "將檔案保留在磁碟上並標記為不良，使相同的檔案不會再次匯入此作品。",
  "mediaFile.markBadDeleteSearch": "標記為不良、刪除並搜尋",
  "mediaFile.markBadDeleteSearchHint": "同時請管理員刪除檔案並搜尋替代品。",
  "mediaFile.markBadReason": "此檔案有什麼問題？",
  "mediaIssue.reasonLabel": "原因",
  "mediaIssue.reason.corrupted": "無法播放，或播放時損壞",
  "mediaIssue.reason.wrongContent": "電影或集數錯誤",
  "mediaIssue.reason.wrongLanguage": "音訊語言錯誤",
  "mediaIssue.reason.audioOutOfSync": "音訊不同步",
  "mediaIssue.reason.poorQuality": "遠低於標示的品質",
  "mediaIssue.reason.other": "其他問題",
  "mediaFile.submitBadReport": "提交回報",
  "mediaFile.markBadSubmitted": "已提交不良媒體回報",
  "mediaFile.markBadApplied": "已將檔案標記為不良",
  "mediaFile.markBadDeleting": "已將檔案標記為不良。正在刪除並搜尋替代檔案。",
  "mediaFile.markBadSubmitFailed":
    "無法提交回報。請確認此版本仍可用後再試一次。",
  "mediaIssue.reviewTitle": "不良媒體審查",
  "mediaIssue.reviewHint": "標記為不良的檔案可從其作品的已封鎖發行中取消標記。",
  "mediaIssue.library": "媒體庫",
  "mediaIssue.reviewStatus": "審查狀態",
  "mediaIssue.pending": "待審查",
  "mediaIssue.approved": "已接受",
  "mediaIssue.rejected": "已拒絕",
  "mediaIssue.canceled": "已取消",
  "mediaIssue.allReports": "所有回報",
  "mediaIssue.noPending": "此媒體庫沒有等待審查的回報。",
  "mediaIssue.noReports": "此媒體庫沒有不良媒體回報。",
  "mediaIssue.reportsFailed": "無法載入回報。請重新整理後再試一次。",
  "mediaIssue.previousPage": "上一頁",
  "mediaIssue.nextPage": "下一頁",
  "mediaIssue.viewReport": "檢視回報",
  "mediaIssue.hideReport": "隱藏回報",
  "mediaIssue.episodes": "集數",
  "mediaIssue.requestedAction": "要求的動作",
  "mediaIssue.approvedAction": "已採取的動作",
  "mediaIssue.executionError": "執行錯誤",
  "mediaIssue.notStarted": "尚未開始任何動作",
  "mediaIssue.blocked": "已標記為不良",
  "mediaIssue.deleting": "正在刪除",
  "mediaIssue.deleteFailed": "刪除失敗",
  "mediaIssue.noEligibleRelease": "沒有符合條件的替代發行",
  "mediaIssue.downloadQueued": "已將替代下載加入佇列",
  "mediaIssue.replacementImported": "已匯入替代品",
  "mediaIssue.searching": "替代搜尋",
  "mediaIssue.delete": "刪除",
  "mediaIssue.deleteTitle": "要刪除此檔案並重新搜尋嗎？",
  "mediaIssue.deleteHint":
    "檔案會被標記為不良並刪除，連同留在其下載資料夾中的任何副本。接著 Scryer 會搜尋替代品。",
  "mediaIssue.deleteRecycleHint":
    "檔案會被標記為不良並移至資源回收筒，連同留在其下載資料夾中的任何副本。接著 Scryer 會搜尋替代品。",
  "mediaIssue.deletePermanentHint":
    "資源回收筒已關閉。檔案會被標記為不良並永久刪除，連同留在其下載資料夾中的任何副本。接著 Scryer 會搜尋替代品。",
  "mediaIssue.deleteAndSearch": "刪除並搜尋",
  "mediaIssue.markBadKeepFile": "標記為不良，保留檔案",
  "mediaIssue.markBadTitle": "要將此檔案標記為不良嗎？",
  "mediaIssue.markBadHint":
    "檔案會保留在磁碟上。相同的檔案不會再次匯入此作品。",
  "mediaIssue.rejectTitle": "要拒絕此回報嗎？",
  "mediaIssue.hardLinkedPair":
    "此檔案與下載資料夾中的副本為硬連結，兩個名稱指向相同的資料。只有兩個名稱都刪除時才會釋放空間。請刪除兩個名稱，或取消。",
  "mediaIssue.deleteBothNames": "刪除兩個名稱",
  "mediaIssue.unexpectedPreviewScope":
    "預覽未精確識別出單一媒體檔案，因此無法刪除此檔案。",
  "mediaIssue.reviewSaved": "已儲存審查。切換至「所有回報」以查看其執行狀態。",
  "mediaIssue.recycleBinUnavailable":
    "資源回收筒已開啟但無法使用，因此未刪除任何內容。請檢查其設定，或將檔案標記為不良並保留。",
  "mediaIssue.remediationUnavailable": "此回報不符合所選動作的條件。",
  "mediaIssue.reportedFileChanged":
    "回報的檔案已與回報不符。請針對目前的檔案提出新的回報。",
  "mediaIssue.reject": "拒絕",
  "mediaIssue.rejectHint": "檔案不會被標記為不良，磁碟上的內容也不會變更。",
  "subtitle.batchProgress": "正在搜尋字幕：已處理 {{completed}} / {{total}}。",
  "subtitle.batchCompleted":
    "字幕搜尋完成：已下載 {{downloaded}} 個，{{warnings}} 個項目有警告。",
  "subtitle.batchRunFailed": "字幕搜尋失敗。請檢查工作詳細資料後重試。",
  "subtitle.batchSearch": "搜尋字幕",
  "subtitle.batchQueued": "已在背景將字幕搜尋加入佇列。",
  "subtitle.batchFailed": "無法將字幕搜尋加入佇列。",
  "subtitle.batchSelectionInvalid": "請從同一部影集中選取 1 到 1000 集。",
  "subtitle.batchLanguagesRequired": "搜尋前請先設定想要的字幕語言。",
  "subtitle.batchAlreadyRunning": "已有一個逐集字幕批次正在執行。",
  "subtitle.search": "搜尋字幕",
  "subtitle.searching": "搜尋中...",
  "subtitle.download": "下載",
  "subtitle.downloading": "正在下載...",
  "subtitle.noResults": "沒有找到字幕",
  "subtitle.score": "得分",
  "subtitle.scoreWithValue": "得分：{{score}}",
  "subtitle.hearingImpaired": "聽障",
  "subtitle.forced": "強制",
  "subtitle.aiTranslated": "AI 翻譯",
  "subtitle.machineTranslated": "機器翻譯",
  "subtitle.external": "外部",
  "subtitle.manualSearch": "手動搜尋",
  "subtitle.providersRequiredTitle": "需要字幕提供者",
  "subtitle.providersRequiredBody":
    "搜尋字幕前，請先新增並啟用至少一個字幕提供者。",
  "subtitle.providersRequiredAction": "開啟字幕提供者設定",
  "subtitle.providerUnavailableTitle": "字幕服務不可用",
  "subtitle.providerUnavailableBody": "該檔案的字幕服務當前不可用。",
  "subtitle.subtitlesDisabledTitle": "字幕下載已關閉",
  "subtitle.subtitlesDisabledBody":
    "搜尋字幕前，請先在字幕設定中開啟字幕下載。",
  "subtitle.blocklist": "阻止列表",
  "subtitle.blocklisted": "字幕已新增到阻止列表",
  "subtitle.deleteTitle": "要刪除此字幕檔案嗎?",
  "subtitle.deletePermanentHint": "檔案會永久刪除，不會移到資源回收筒。",
  "subtitle.deleted": "字幕已刪除",
  "subtitle.onDisk": "硬碟上",
  "subtitle.adjusted": "已調整",
  "subtitle.releaseInfo": "釋出資源",
  "subtitle.provider": "提供商",
  "subtitle.flags": "標記",
  "subtitle.synced": "已同步",
  "settings.fillerPolicyLabel": "填充集策略",
  "settings.fillerPolicyDownloadAll": "下載所有集數",
  "settings.fillerPolicySkipFiller": "跳過填充集",
  "settings.recapPolicyLabel": "回顧集策略",
  "settings.recapPolicyDownloadAll": "下載所有集數",
  "settings.recapPolicySkipRecap": "跳過回顧集",
  "settings.releaseNumberingLabel": "發行版本編號順序",
  "settings.releaseNumberingAuto": "自動",
  "settings.releaseNumberingOfficial": "官方順序",
  "settings.releaseNumberingAlternate": "替換順序",
  "settings.releaseNumberingDvd": "DVD 順序",
  "settings.releaseNumberingHelper":
    "如何讀取發行名稱中的集數。選擇替換順序或 DVD 順序時，影集也會依該順序列出各集。",
  "settings.libraryNumberingLabel": "媒體庫編號",
  "settings.libraryNumberingOfficial": "官方季別",
  "settings.libraryNumberingCommunity": "社群季別",
  "settings.libraryNumberingSameAsOfficial": "此影集與官方相同",
  "settings.libraryNumberingSwitchTitle": "依新的媒體庫編號重新命名檔案",
  "settings.libraryNumberingSwitched": "媒體庫編號已變更",
  "settings.monitorSpecialsLabel": "監控特別篇和 OVA",
  "settings.monitorSpecialsDescription": "新增動漫時自動監控特別篇和 OVA",
  "settings.monitorSpecialsSeriesLabel": "監控特別篇",
  "settings.monitorSpecialsSeriesDescription": "新增影集時自動監控特別篇",
  "settings.interSeasonMoviesLabel": "季間劇場版",
  "settings.interSeasonMoviesDescription": "為季間的正典劇場版建立敘事條目",
  "settings.monitorFillerMoviesLabel": "監控填充電影",
  "settings.monitorFillerMoviesDescription":
    "將分類為填充內容的電影包含在下載佇列中",
  "settings.afterFileDelete": "刪除檔案後",
  "settings.afterFileDeleteStopMonitoring": "停止監控",
  "settings.afterFileDeleteKeepMonitoring": "繼續監控",
  "settings.importModeLabel": "匯入模式",
  "settings.importModeDescription":
    "選擇 Scryer 在完成驗證的媒體庫匯入後，是保留下載端的檔案還是將其移除。",
  "settings.importModeHardlinkCopy": "硬連結 / 複製",
  "settings.importModeMove": "移動",
  "settings.setPermissionsLinuxLabel": "設定 Unix 權限",
  "settings.setPermissionsLinuxDescription":
    "在 Unix 匯入時套用設定的檔案權限模式與群組。數字群組視為 GID。",
  "settings.fileChmodLabel": "檔案 chmod",
  "settings.folderChmodLabel": "資料夾 chmod",
  "settings.chownGroupLabel": "群組擁有者",
  "settings.fileChmodDeriveFromFolder": "衍生自資料夾 chmod",
  "settings.chmodPresetOwnerWriteEveryoneRead": "擁有者可寫入，其他人唯讀",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "擁有者與群組可寫入，其他人唯讀",
  "settings.chmodPresetOwnerGroupWrite": "擁有者與群組可寫入",
  "settings.chmodPresetOwnerWriteGroupRead": "擁有者可寫入，群組唯讀",
  "settings.chmodPresetEveryoneWrite": "所有人皆可寫入",
  "settings.chmodPresetCustom": "自訂",
  "settings.sidecarFilesTitle": "Sidecar 檔案",
  "settings.libraryFullHashBackfillTitle": "背景雜湊",
  "settings.libraryFullHashBackfillLabel": "每晚計算檔案雜湊",
  "settings.libraryFullHashBackfillDescription":
    "每晚讀取此媒體庫中的每個檔案一次，記錄其完整內容雜湊。對於磁碟保持休眠的媒體庫，請關閉此項；之後只會在移動、匯入或檢查需要時才讀取檔案雜湊。",
  "settings.libraryFullHashBackfillDisableTitle": "關閉夜間雜湊？",
  "settings.libraryFullHashBackfillDisableWarning":
    "停用此項會降低 Scryer 確保某些檔案移動 100% 安全的能力。",
  "settings.libraryFullHashBackfillDisableConfirm": "關閉",
  "settings.libraryFullHashBackfillEnabledStatus": "已為此媒體庫開啟夜間雜湊。",
  "settings.libraryFullHashBackfillDisabledStatus":
    "已為此媒體庫關閉夜間雜湊。",
  "settings.identityStorageTitle": "身分與儲存空間",
  "settings.mediaProfilesTitle": "媒體設定檔",
  "settings.mediaProfilesHelp":
    "保留為「繼承目錄預設值」以遵循目錄設定，或針對個別媒體庫進行覆寫。解析後的值顯示在各控制項下方。",
  "settings.importBehaviorTitle": "匯入行為",
  "settings.libraryUnsavedChanges": "未儲存的變更",
  "settings.nfoWriteOnImportLabel": "匯入時寫入 NFO",
  "settings.nfoWriteOnImportDescription":
    "在匯入的媒體旁寫入 Kodi/Jellyfin/Emby 相容的 .nfo 後設資料檔案；已存在的 .nfo 檔案絕不會被覆蓋",
  "settings.plexmatchWriteOnImportLabel": "匯入時寫入 .plexmatch",
  "settings.plexmatchWriteOnImportDescription":
    "寫入 Plex 提示檔案以實現精確的劇集匹配",
  "settings.minAvailabilityLabel": "最低可用性",
  "settings.minAvailability.default": "使用媒體庫預設值",
  "settings.minAvailability.announced": "已公佈",
  "settings.minAvailability.in_cinemas": "院線上映中",
  "settings.minAvailability.released": "已發行",
  "status.titleRequired": "標題為必填項。",
  "status.facetRequired": "型別為必填項。",
  "status.catalogAddSuccess": "已將 {{name}} 新增到目錄。",
  "status.catalogAddSuccessAutoSearch":
    "已將 {{name}} 新增到目錄。自動搜尋已加入佇列。",
  "status.requestSubmitted": "已提交 {{name}} 的請求。",
  "status.queueSuccess": "已將 {{name}} 加入佇列",
  "status.primaryMovieFileUpdated": "主要電影檔案已更新",
  "status.primaryEpisodeFileUpdated": "主要單集檔案已更新",
  "status.blocklistEntryCleared": "已移除被封鎖的發行版本",
  "status.episodeFilesDeleteQueued": "已將 {{count}} 個單集檔案的刪除加入佇列",
  "status.episodeFilesDeleted": "已刪除 {{count}} 個單集檔案",
  "status.mediaFileDeleteQueued": "已將媒體檔案的刪除加入佇列",
  "status.mediaFileDeleted": "已刪除媒體檔案",
  "libraryFiles.manage": "管理檔案",
  "libraryFiles.openTitle": "開啟作品",
  "libraryFiles.allSeasons": "所有季",
  "libraryFiles.unassignedOnly": "僅未分配",
  "libraryFiles.noMatches": "沒有符合這些篩選條件的檔案。",
  "libraryFiles.clearFilters": "清除篩選",
  "libraryFiles.selectPage": "選取此頁的所有檔案",
  "libraryFiles.deleteFiles": "刪除檔案",
  "libraryFiles.deleteRecycleHint":
    "刪除會將這些檔案移到資源回收筒，可從中還原。其 .nfo 與字幕檔案保留在原處。",
  "libraryFiles.excludedCount": "不會刪除：{{count}}",
  "libraryFiles.excluded.linkedFilm": "此檔案與另一部作品的連結電影共用。",
  "libraryFiles.excluded.preview": "無法檢查此檔案的刪除。",
  "libraryFiles.excluded.folderUnknown": "作品資料夾不明。",
  "libraryFiles.excluded.outsideFolder": "檔案或其字幕位於作品資料夾之外。",
  "libraryFiles.excluded.outsideRoots":
    "檔案或其作品資料夾不在媒體庫根目錄內。",
  "libraryFiles.excluded.rootUnavailable": "此檔案所在的媒體庫根目錄無法使用。",
  "libraryFiles.excluded.recycleBinDisabled":
    "此檔案的媒體庫根目錄已關閉資源回收筒。",
  "error.reason.MEDIA_FILES_SEASON_WITHOUT_TITLE": "請先選擇作品，再選擇季。",
  "error.reason.MEDIA_FILES_TOO_MANY_FILTER_VALUES": "篩選條件中選取的值過多。",
  "error.reason.MEDIA_FILES_NONE_CHOSEN": "請至少選取一個檔案。",
  "error.reason.MEDIA_FILES_TOO_MANY_CHOSEN": "一次刪除所選的檔案過多。",
  "error.reason.MEDIA_FILES_SPAN_FACETS": "所選檔案必須屬於同一媒體類型。",
  "error.reason.MEDIA_FILES_NONE_DELETABLE": "所選檔案均無法刪除。",
  "status.mediaFilesDeleteQueued": "已將 {{count}} 個檔案的刪除加入佇列",
  "status.mediaFilesDeleted": "已刪除 {{count}} 個檔案",
  "status.queuedLatest": "已將 {{name}} 的最新版本加入佇列",
  "status.nothingFound": "未找到結果。",
  "status.searchingTvdb": "正在 TVDB 後設資料中搜索“{{query}}”。",
  "status.foundTvdb": "找到 {{count}} 個 TVDB 結果。",
  "status.foundNzb": "找到 {{count}} 個 NZBGeek 結果。",
  "status.renamePreviewGenerated":
    "重新命名預覽就緒：{{total}} 個檔案中 {{renamable}} 個可重新命名。",
  "status.renameQueued": "正在背景重新命名；進度將顯示在活動中。",
  "status.releaseMissingCandidateToken": "所選釋出缺少已驗證的候選令牌。",
  "status.searchResultsExpired": "搜尋結果已過期，請重新搜尋",
  "status.deleteCatalogConfirm":
    "從目錄中移除 {{name}}？使用下方選項可同時刪除本地檔案。",
  "status.bulkMonitorSuccess": "已監控 {{count}} 部作品。",
  "status.bulkMonitorPartial": "已監控 {{count}} 部作品；{{failed}} 部失敗。",
  "status.bulkMonitorFailed": "監控選取的作品失敗。",
  "status.bulkUnmonitorSuccess": "已取消監控 {{count}} 部作品。",
  "status.bulkUnmonitorPartial":
    "已取消監控 {{count}} 部作品；{{failed}} 部失敗。",
  "status.bulkUnmonitorFailed": "取消監控選取的作品失敗。",
  "status.bulkTitleUpdateSuccess": "已更新 {{count}} 部作品。",
  "status.bulkTitleUpdatePartial":
    "已更新 {{count}} 部作品；{{failed}} 部失敗。",
  "status.bulkTitleUpdateFailed": "更新選取的作品失敗。",
  "status.bulkDeletePreviewFailed":
    "無法為 {{failed}} 部選取的作品準備刪除預覽。",
  "status.bulkTitleDeleteFailed": "刪除選取的作品失敗。",
  "status.bulkRenamePreviewFailed": "無法預覽 {{failed}} 部作品的重新命名。",
  "status.bulkRenameFailed": "重新命名選取的作品失敗。",
  "status.bulkRenameQueued":
    "正在背景重新命名 {{count}} 部作品；進度將顯示在活動中。",
  "status.bulkRenameForbidden": "您沒有在所有選取媒體庫中重新命名作品的權限。",
  "status.titleMatchUpdated": "更新了 {{name}} 的匹配。",
  "status.languageChanged": "介面語言已設定為 {{language}}。",
  "status.languageSaveFailed":
    "無法將語言儲存到您的個人檔案；其他瀏覽器會保留目前的語言。",
  "status.catalogViewSaveFailed":
    "無法將此配置儲存到您的個人檔案；它只套用於此瀏覽器。",
  "status.editingIndexer": "正在編輯索引器 {{name}}",
  "status.editingDownloadClient": "正在編輯下載使用者端 {{name}}",
  "status.editingSubtitleProvider": "正在編輯字幕提供者 {{name}}",
  "status.deletingUser": "刪除使用者 {{name}}？",
  "status.deletingUserListsWarning":
    "此使用者追蹤的清單及其同步紀錄也會一併刪除。",
  "status.userDeleted": "已刪除使用者 {{name}}。",
  "status.userLoginEnabled": "已啟用 {{name}} 的登入功能。",
  "status.userLoginDisabled": "已停用 {{name}} 的登入功能。",
  "status.deletingIndexer": "刪除索引器 {{name}}？",
  "status.deletingSubtitleProvider": "確定要刪除字幕提供者 {{name}}？",
  "status.userRequired": "使用者名稱和密碼為必填項。",
  "status.passwordRequired": "密碼為必填項。",
  "status.failedToCreate": "建立專案失敗。",
  "status.failedToDelete": "刪除專案失敗。",
  "status.failedToLoad": "載入資料失敗。",
  "status.failedToUpdate": "更新專案失敗。",
  "status.managePermissionsRequired": "需要「管理權限」才能編輯權限。",
  "status.indexerCreated": "索引器已儲存。",
  "status.indexerUpdated": "索引器已更新。",
  "status.indexerSynced": "已同步由 {{name}} 管理的索引器。",
  "status.mismatchRecoveryQueued": "已將 {{count}} 個不匹配恢復專案加入佇列。",
  "status.titleScanSuccess":
    "掃描完成。已匯入 {{imported}} 個，跳過 {{skipped}} 個，未匹配 {{unmatched}} 個。",
  "status.titleMonitoringEnabled": "標題監控已啟用。",
  "status.titleMonitoringDisabled": "標題監控已停用。",
  "status.indexerDeleted": "已刪除索引器 {{name}}。",
  "plugins.failure.invalidConfig":
    "外掛程式無法使用這些設定。請檢查後再試一次。",
  "plugins.failure.authFailed":
    "服務拒絕了登入資訊。請檢查 API 金鑰、使用者名稱或密碼。",
  "plugins.failure.rateLimited": "服務要求 Scryer 放慢請求速度。請稍後再試。",
  "plugins.failure.upstreamUnavailable":
    "無法連線到服務，或服務沒有回應。請檢查位址後再試一次。",
  "plugins.failure.unsupported": "外掛程式不支援此操作。",
  "plugins.failure.temporary": "外掛程式遇到暫時性問題。請稍後再試。",
  "plugins.failure.permanent":
    "外掛程式無法完成此請求。在情況改變之前，重試也沒有幫助。",
  "plugins.failure.hostFailure":
    "外掛程式意外停止。詳細資訊請查看 Scryer 記錄檔。",
  "plugins.failure.timedOut": "外掛程式回應時間過長。",
  "plugins.failure.resourceLimit": "外掛程式記憶體不足。",
  "plugins.failure.withDetail": "{{reason}} 詳細資訊：{{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "服務拒絕了使用者名稱或密碼。請檢查後再試。",
  "plugins.failure.invalidApiKey": "服務拒絕了 API 金鑰。請檢查金鑰後再試。",
  "plugins.failure.invalidPasskey":
    "服務拒絕了 Passkey。請檢查 Passkey 後再試。",
  "plugins.failure.invalidCookie":
    "服務拒絕了工作階段 Cookie。請從瀏覽器複製新的 Cookie 後再試。",
  "plugins.failure.captchaRequired":
    "服務要求完成驗證碼。請先在其網站上登入一次，然後再試。",
  "plugins.failure.twoFactorRequired":
    "這次登入需要雙重驗證碼。請改用 API 金鑰或應用程式密碼。",
  "plugins.failure.accountBanned": "服務已封鎖此帳號。請聯絡該服務解決。",
  "plugins.failure.accountDisabled":
    "服務已停用此帳號。請在該服務的網站上檢查帳號狀態。",
  "plugins.failure.endpointNotFound":
    "在此位址找不到該服務。請檢查網址與基本路徑。",
  "plugins.failure.tlsError": "無法與服務建立安全連線。請檢查位址及其憑證。",
  "plugins.failure.invalidResponse":
    "服務傳回了外掛程式無法讀取的回應。請確認位址指向正確的服務。",
  "plugins.failure.quotaExceeded":
    "此帳號在該服務的配額已用完。請等待配額重設或提高上限。",
  "plugins.failure.itemNotFound": "服務上已不再有此項目。",
  "plugins.failure.downloadRejected": "下載用戶端拒絕了此下載。",
  "plugins.failure.pathNotWritable": "外掛程式無法寫入設定的資料夾。",
  "plugins.failure.unknown": "外掛程式回報了一個問題：{{code}}",
  "status.testingIndexerConnection": "正在測試連線…",
  "status.indexerConnectionTestPassed": "索引器連線測試通過。",
  "status.indexerConnectionTestFailed": "索引器連線測試失敗。",
  "status.testingSubtitleProviderConnection": "正在測試字幕提供者連線…",
  "status.subtitleProviderConnectionTestPassed": "字幕提供者連線測試通過。",
  "status.subtitleProviderConnectionTestFailed": "字幕提供者連線測試失敗。",
  "status.ruleCreated": "規則已儲存。",
  "status.ruleUpdated": "規則已更新。",
  "status.ruleDeleted": "已刪除規則 {{name}}。",
  "status.ruleToggled": "規則 {{name}} 已{{state}}。",
  "status.editingRule": "正在編輯規則 {{name}}",
  "status.deletingRule": "刪除規則 {{name}}？",
  "status.mediaServerCreated": "媒體伺服器連線已儲存。",
  "status.mediaServerRefreshSubscriptionFailed":
    "媒體伺服器連線已儲存，但以下媒體庫重新整理訂閱未能建立：{{events}}。{{reason}}",
  "status.mediaServerUpdated": "媒體伺服器連線已更新。",
  "status.mediaServerDeleted": "已刪除媒體伺服器 {{name}}。",
  "status.plexServersDiscovered": "已載入 Plex 伺服器。",
  "status.editingMediaServer": "正在編輯媒體伺服器 {{name}}",
  "status.deletingMediaServer": "確定要刪除媒體伺服器 {{name}}？",
  "status.testingMediaServerConnection": "正在測試 {{server}} 連線…",
  "status.mediaServerConnectionTestPassed": "{{server}} 連線測試通過。",
  "status.mediaServerConnectionTestFailed": "{{server}} 連線測試失敗。",
  "status.downloadClientCreated": "下載使用者端已儲存。",
  "status.downloadClientUpdated": "下載使用者端已更新。",
  "status.downloadClientDeletedWithMappings":
    "已刪除下載用戶端 {{name}}。{{count}} 個索引器已還原為自動。",
  "status.indexerDownloadClientMappingSaving": "正在儲存下載用戶端路由…",
  "status.indexerDownloadClientMappingSaved":
    "已為 {{name}} 儲存下載用戶端路由。",
  "status.testingDownloadClient": "正在測試 {{client}} 連線…",
  "status.downloadClientConnectionTestPassed": "{{client}} 連線測試通過。",
  "status.downloadClientConnectionTestFailed": "{{client}} 連線測試失敗。",
  "status.autoSearchNoCandidates":
    "未找到 {{name}} 的釋出：沒有索引器返回候選。請檢查索引器路由分類和索引器狀態。",
  "status.autoSearchAllRejected":
    "未找到 {{name}} 的釋出：自動搜尋拒絕了全部 {{count}} 個候選。{{reasons}}",
  "status.queueFailed": "佇列操作失敗。",
  "status.grabFailed": "抓取失敗。",
  "status.grabResultUnavailable":
    "抓取已完成，但其結果已無法取得。請檢查下載佇列。",
  "status.grabOutcomeUnknown": "無法追蹤抓取至完成。請檢查下載佇列。",
  "status.apiError": "請求失敗",
  "status.permissionDenied": "您沒有執行此操作的權限。",
  "user.created": "已建立使用者 {{name}}。",
  "user.permissionsUpdated": "已更新 {{name}} 的許可權。",
  "user.passwordUpdated": "已更新 {{name}} 的密碼。",
  "user.mfaReset": "重設 {{name}} 的驗證要素。",
  "profile.accountInfo": "賬戶",
  "profile.appearance": "外觀",
  "profile.facetVisibility": "媒體類型",
  "profile.facetVisibilityDescription":
    "選擇哪些媒體類型會出現在導覽、探索、搜尋與選擇器中。您已擁有的作品仍可存取。",
  "profile.facetVisibilityLastVisible": "至少必須保持一種媒體類型可見。",
  "profile.facetVisibilityDisabledByAdmin": "管理員已為所有人關閉此媒體類型。",
  "profile.facetVisibilitySaved": "已儲存媒體類型偏好設定。",
  "profile.discoveryShowAdult": "在探索與搜尋中顯示成人作品",
  "profile.discoveryShowAdultDescription":
    "開啟此選項之前，探索、推薦與作品搜尋中不會出現成人作品。您已擁有的作品不受影響。",
  "profile.discoveryShowAdultNotAllowed":
    "管理員尚未在此執行個體上允許成人內容。",
  "profile.discoveryShowAdultSaved": "已儲存成人作品偏好設定。",
  "profile.appearanceDescription": "個人化您帳號的 Scryer 外觀樣式。",
  "profile.highlightColor": "強調色彩",
  "profile.highlightColorHelp": "用於選取項目、當前導覽、徽章及主要操作。",
  "profile.highlightColorCustom": "自訂色彩",
  "profile.highlightColorModel": "色彩模式",
  "profile.highlightColorApply": "套用色彩",
  "profile.highlightColorCancel": "取消",
  "profile.highlightColorSaved": "已更新強調色彩。",
  "profile.highlightColorSaveFailed": "更新強調色彩失敗。",
  "color.indigo": "靛藍",
  "color.violet": "紫羅蘭",
  "color.sky": "天藍",
  "color.teal": "藍綠",
  "color.emerald": "祖母綠",
  "color.green": "綠色",
  "color.cyan": "青色",
  "color.rose": "玫瑰紅",
  "color.red": "紅色",
  "color.fuchsia": "桃紅",
  "color.magenta": "洋紅色",
  "color.crab": "蟹紅",
  "profile.changePassword": "修改密碼",
  "profile.currentPassword": "當前密碼",
  "profile.newPassword": "新密碼",
  "profile.confirmPassword": "確認密碼",
  "profile.passwordMismatch": "密碼不一致",
  "profile.passwordUpdated": "密碼修改成功。",
  "profile.passkeys": "通行密鑰",
  "profile.passkeysDescription":
    "新增或移除通行密鑰，以便在您的裝置上更快速地登入。",
  "profile.passkeyAdd": "新增通行密鑰",
  "profile.passkeyAdding": "正在新增通行密鑰…",
  "profile.passkeyLabel": "通行密鑰",
  "profile.passkeyCreatedAt": "建立時間",
  "profile.passkeyLastUsedAt": "上次使用",
  "profile.passkeyNeverUsed": "從未使用",
  "profile.passkeyAdded": "已新增通行密鑰。",
  "profile.passkeyDeleted": "已刪除通行密鑰。",
  "profile.passkeyDeleteConfirmTitle": "刪除通行密鑰？",
  "profile.passkeyDeleteConfirmDescription":
    "此通行密鑰將無法再用於登入您的帳號。",
  "profile.passkeyDeleteFailed": "刪除通行密鑰失敗。",
  "profile.passkeyOperationFailed": "通行密鑰請求失敗。",
  "profile.totp": "驗證器應用程式",
  "profile.totpDescription":
    "使用 1Password 或其他驗證器的單次動態驗證碼進行二步驟驗證。",
  "profile.totpStartEnrollment": "設定驗證器",
  "profile.totpOpenSetupLink": "開啟設定連結",
  "profile.totpSecret": "設定金鑰",
  "profile.totpCode": "單次動態代碼",
  "profile.totpVerifyAndEnable": "驗證並啟用",
  "profile.totpEnabled": "已啟用驗證器應用程式。",
  "profile.totpDisabled": "已取消關聯驗證器應用程式。",
  "profile.totpEnabledAt": "啟用時間",
  "profile.totpLastUsedAt": "上次使用",
  "profile.totpRecoveryRemaining": "剩餘復原碼數量",
  "profile.totpRecoveryCodes": "復原碼",
  "profile.totpActionDescription": "輸入驗證器代碼以管理此驗證器。",
  "profile.totpDisable": "取消關聯驗證器",
  "profile.totpRegenerateRecoveryCodes": "重新產生復原碼",
  "profile.totpRecoveryCodesRegenerated": "已重新產生復原碼。",
  "profile.totpOperationFailed": "驗證器請求失敗。",
  "profile.linkedAccountsEmpty": "尚未連結任何外部帳號。",
  "profile.linkedAccountsLoadFailed": "無法載入已關聯的帳號。",
  "profile.linkAccountLoadFailed": "無法載入關聯選項。",
  "profile.linkedAccountConnection": "連線",
  "profile.linkedAccountUnknownConnection": "未知連線",
  "profile.linkedAccountStatus": "狀態",
  "profile.linkJellyfinAccount": "連結 Jellyfin / Silo",
  "profile.linkPlexAccount": "連結 Plex",
  "profile.linkAccountConnection": "連線",
  "profile.linkAccountUsername": "使用者名稱",
  "profile.linkAccountChooseAccount": "選擇帳戶",
  "profile.linkAccountAlreadyLinked": "{{username}}（已連結）",
  "profile.linkAccountPassword": "密碼",
  "profile.linkAccountPasswordlessHint":
    "若此 Jellyfin 帳號沒有密碼請留空。無密碼帳號可以關聯，但無法用於登入 Scryer。",
  "profile.linkAccountSubmit": "連結帳號",
  "profile.linkAccountCancel": "取消",
  "profile.linkAccountNoConnections": "無合適的連線可用。",
  "profile.linkAccountLinked": "外部帳號已關聯。",
  "profile.linkAccountFailed": "關聯外部帳號失敗。",
  "profile.signInWithPlexToLink": "使用 Plex 登入",
  "profile.unlinkAccount": "取消關聯",
  "profile.linkedAccountUnlinked": "已移除已關聯的帳號。",
  "profile.linkedAccountUnlinkFailed": "取消關聯帳號失敗。",
  "auth.signIn": "登入",
  "auth.signingIn": "正在登入…",
  "auth.username": "使用者名稱",
  "auth.password": "密碼",
  "auth.totpCode": "單次動態代碼",
  "auth.signInFailedGeneric": "登入失敗。請檢查您的登入資訊並重試。",
  "auth.signInRateLimited": "登入嘗試次數過多。請稍候再試。",
  "auth.signInWithScryerPassword": "使用 Scryer 密碼登入",
  "auth.signInWithJellyfin": "使用 Jellyfin / Silo 登入",
  "auth.jellyfinFailed": "Jellyfin 登入失敗。",
  "auth.signInWithPlex": "使用 Plex 登入",
  "auth.plexFailed": "Plex 登入失敗。",
  "auth.plexPinFlowPending": "請在 Plex 視窗中完成登入。",
  "auth.passkeySigningIn": "正在使用通行密鑰登入…",
  "auth.passkeyUnsupported": "此瀏覽器不支援通行密鑰。",
  "auth.passkeyCancelled": "通行密鑰請求已取消。",
  "auth.totpCodeRequired": "輸入您的 Scryer 單次動態代碼以完成登入。",
  "auth.mfaSetupTitle": "設定 Scryer 多要素驗證",
  "auth.mfaSetupDescription":
    "登入成功。立即設定 Scryer 動態驗證碼，以便未來登入時進行安全驗證。",
  "auth.mfaSetupStartFailed": "無法開始設定 MFA。",
  "auth.mfaSetupCompleteFailed": "無法完成設定 MFA。",
  "auth.mfaSetupCancel": "返回登入頁",
  "auth.mfaRecoveryCodesDescription":
    "請將這些復原碼妥善存放在安全處。若無法存取驗證器，每組復原碼可使用一次。",
  "auth.continue": "繼續",
  "auth.logoutButton": "退出登入",
  "nav.wanted": "待尋",
  "nav.requests": "請求",
  "requests.empty": "此篩選條件下沒有待處理的請求。",
  "requests.emptyMine": "此篩選條件下沒有您的請求。",
  "requests.requesterPreflightDeny": "此請求將被婉拒。",
  "requests.requesterEmpty": "你還沒有請求任何內容。找到想看的內容並送出請求。",
  "requests.mode.admin": "佇列",
  "requests.mode.mine": "我的請求",
  "requests.approve": "核准",
  "requests.approveTitle": "核准請求",
  "requests.approvedQualityProfile": "已核准的品質設定檔",
  "requests.approvedMonitorType": "已核准的監控設定",
  "requests.dismiss": "關閉",
  "requests.reopen": "重新開啟",
  "requests.requesterFilter.label": "請求者",
  "requests.requesterFilter.all": "所有請求者",
  "status.requestReopened": "已重新開啟 {{name}} 的請求。",
  "requests.modify": "修改",
  "requests.modifyTitle": "修改請求",
  "requests.saveChanges": "儲存變更",
  "requests.cancelRequest": "取消請求",
  "requests.cancelRequestConfirm":
    "你對 {{name}} 的請求將被撤回。你可以稍後再次請求。",
  "requests.keepRequest": "保留請求",
  "requests.requesters": "請求者",
  "requests.requestedQualityProfile": "請求的品質設定檔",
  "requests.requestedMonitorType": "請求的監控方式",
  "requests.libraryDefaultProfile": "媒體庫預設",
  "requests.updated": "已更新",
  "requests.status.pending": "待處理",
  "requests.status.approved": "已核准",
  "requests.status.canceled": "已取消",
  "requests.queueTitle": "請求佇列",
  "requests.type.label": "請求類型",
  "requests.type.all": "所有類型",
  "requests.type.title": "作品請求",
  "requests.type.reports": "檔案問題回報",
  "requests.type.report": "檔案問題回報",
  "requests.loadOlderReports": "載入較早的回報",
  "requests.noMatchingQueueItems": "佇列中沒有符合這些篩選條件的項目。",
  "requests.myTitle": "我的請求",
  "requests.myCopy": "追蹤你請 Scryer 取得的影片。可用時你會收到通知。",
  "requests.facetFilter.label": "媒體類型",
  "requests.status.dismissed": "已駁回",
  "label.movie": "電影",
  "label.all": "全部",
  "calendar.locale": "zh-TW",
  "calendar.today": "今天",
  "calendar.month": "月",
  "calendar.week": "週",
  "calendar.type.anime": "動漫",
  "calendar.type.movie": "電影",
  "calendar.type.series": "影集",
  "calendar.notReleased": "未上映",
  "calendar.seasonEpisode": "第 {{season}} 季，第 {{episode}} 集",
  "calendar.episode": "第 {{episode}} 集",
  "calendar.library": "媒體庫：{{library}}",
  "calendar.typeLabel": "類型：{{type}}",
  "calendar.notMonitored": "（未監控）",
  "calendar.watchOptionsFor": "{{title}} 的觀看選項",
  "calendar.dateAtTime": "{{date}} {{time}}",
  "oauth.ui.OAuth_application_updated": "已更新 OAuth 應用程式。",
  "oauth.ui.OAuth_application_created": "已建立 OAuth 應用程式。",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "請輸入有效的公開 HTTPS Jellyfin 基礎 URL。",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "有多個自訂 OAuth 用戶端使用完全相同的 Jellyfin 回呼。請先移除重複項目再繼續。",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "Jellyfin 外掛 OAuth 用戶端已設定。",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "建立結果不確定。正在重新載入 OAuth 應用程式，之後才允許再次建立。",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "已建立 Jellyfin 外掛 OAuth 用戶端。",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "已刪除 OAuth 應用程式並撤銷其授權。",
  "oauth.ui.reconciling_the_created_client": "正在核對已建立的用戶端",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "不明確：有多個自訂用戶端使用完全相同的回呼；請先移除重複項目再繼續",
  "oauth.ui.not_configured_for_this_callback": "未針對此回呼設定",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "不明確：有多個符合條件的 Jellyfin 連線符合此公開 URL",
  "oauth.ui.connection_status_unavailable": "無法取得連線狀態",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "請輸入公開 HTTPS URL 以檢查連線繫結",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "需要恰好一個已啟用連結、具有 API 金鑰且使用此公開 URL 的 Jellyfin 連線",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "請輸入公開 HTTPS URL 以推導出完整的回呼。",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "使用 Scryer 內建的原生回呼政策。",
  "oauth.ui.Register_an_application": "註冊應用程式",
  "oauth.ui.Save_application": "儲存應用程式",
  "oauth.ui.Create_application": "建立應用程式",
  "oauth.ui.Delete_application": "刪除應用程式",
  "rules.template.freeleech-bonus.title": "提高 freeleech 發行分數",
  "rules.template.freeleech-bonus.description":
    "為來自 Torznab 索引器的 freeleech 發行加 500 分",
  "rules.template.halfleech-bonus.title": "提高 half-leech 發行分數",
  "rules.template.halfleech-bonus.description":
    "為 half-leech（下載量計 50%）發行加 200 分",
  "rules.template.well-seeded-bonus.title": "偏好做種充足的 Torrent",
  "rules.template.well-seeded-bonus.description":
    "提高 10 個以上做種者的發行分數，降低少於 3 個者的分數。數量取自發現或抓取發行時索引器列出的數字",
  "rules.template.block-exe-torrents.title": "拒絕 .exe Torrent",
  "rules.template.block-exe-torrents.description":
    "大幅降低標題中含有可執行檔副檔名的 Torrent 分數",
  "rules.template.prefer-web-dl.title": "偏好 WEB-DL 勝過 WEBRip",
  "rules.template.prefer-web-dl.description": "將 WEB-DL 來源發行加 100 分",
  "rules.template.prefer-hevc.title": "偏好 HEVC",
  "rules.template.prefer-hevc.description":
    "將 HEVC 發行加 100 分，並將 4K 的 x264 扣 200 分",
  "rules.template.size-limits.title": "偏好精簡發行，降低過大發行分數",
  "rules.template.size-limits.description":
    "提高小於 5 GiB 的發行分數；超過 100 GiB 則套用 -10000",
  "rules.template.prefer-atmos-audio.title": "偏好 Atmos 音訊",
  "rules.template.prefer-atmos-audio.description":
    "為 Atmos 發行加少量分數，缺少 Atmos 時輕微扣分",
  "rules.template.release-group-scores.title": "偏好特定發行組",
  "rules.template.release-group-scores.description":
    "提高您列出之發行組的發行分數；使用負分則改為降低其分數",
  "rules.template.block-old-releases.title": "降低超過 1 年的發行分數",
  "rules.template.block-old-releases.description":
    "大幅降低在發現或抓取時已超過 365 天的發行分數。年齡在抓取時固定，因此檔案不會因放在媒體庫中而變舊。年齡不明的發行不會被扣分",
  "rules.template.block-obfuscated-retagged.title":
    "降低混淆或重新標記發行的分數",
  "rules.template.block-obfuscated-retagged.description":
    "大幅降低帶有正規化混淆或重新標記訊號的發行分數",
  "rules.template.block-hardcoded-subs.title": "降低內嵌字幕的分數",
  "rules.template.block-hardcoded-subs.description":
    "大幅降低帶有內嵌（燒錄）字幕的發行分數",
  "rules.category.All": "全部",
  "rules.category.Torrent": "Torrent",
  "rules.category.Quality": "品質",
  "rules.category.Size": "大小",
  "rules.category.Audio": "音訊",
  "rules.category.Groups": "發行組",
  "rules.category.Penalties": "扣分",
  "jobs.builtin.LibraryScanMovies.name": "媒體庫掃描：電影",
  "jobs.builtin.LibraryScanMovies.description":
    "掃描電影媒體庫並匯入缺少的電影檔案。",
  "jobs.builtin.LibraryScanSeries.name": "媒體庫掃描：影集",
  "jobs.builtin.LibraryScanSeries.description":
    "掃描影集媒體庫並核對集數檔案。",
  "jobs.builtin.LibraryScanAnime.name": "媒體庫掃描：動漫",
  "jobs.builtin.LibraryScanAnime.description": "掃描動漫媒體庫並核對集數檔案。",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "背景媒體庫重新整理：電影",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "針對新發現的資料夾或檔案進行輕量的電影媒體庫重新整理。",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "背景媒體庫重新整理：影集",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "輕量的影集重新整理，探索新資料夾與新增的檔案變更。",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name": "背景媒體庫重新整理：動漫",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "輕量的動漫重新整理，探索新資料夾與新增的檔案變更。",
  "jobs.builtin.ProwlarrSync.name": "Prowlarr 同步",
  "jobs.builtin.ProwlarrSync.description":
    "同步已啟用的受管理 Prowlarr 上層項目並核對子索引器。",
  "jobs.builtin.RssSync.name": "RSS 同步",
  "jobs.builtin.RssSync.description":
    "從已啟用的索引器擷取 RSS 摘要並評估新發行。",
  "jobs.builtin.SubtitleSearch.name": "字幕搜尋",
  "jobs.builtin.SubtitleSearch.description": "為受監控的媒體搜尋缺少的字幕。",
  "jobs.builtin.PluginRegistryRefresh.name": "外掛目錄重新整理",
  "jobs.builtin.PluginRegistryRefresh.description":
    "重新整理已安裝外掛的目錄中繼資料。",
  "jobs.builtin.Housekeeping.name": "內務整理",
  "jobs.builtin.Housekeeping.description": "清理過時的紀錄並清除過期的成品。",
  "jobs.builtin.HealthChecks.name": "健康檢查",
  "jobs.builtin.HealthChecks.description": "執行已設定的系統健康檢查。",
  "jobs.builtin.AutoBackup.name": "自動備份",
  "jobs.builtin.AutoBackup.description":
    "建立每日備份快照，並保留最新的成功自動備份。",
  "jobs.builtin.PendingReleaseProcessing.name": "待處理發行處理",
  "jobs.builtin.PendingReleaseProcessing.description":
    "相容性工作；待處理的發行會在 RSS 同步期間重新評估。",
  "jobs.builtin.StagedNzbPrune.name": "暫存 NZB 清理",
  "jobs.builtin.StagedNzbPrune.description": "清除過期的暫存 NZB 成品。",
  "jobs.builtin.FullHashBackfill.name": "完整雜湊回填",
  "jobs.builtin.FullHashBackfill.description":
    "緩慢計算缺少的完整檔案內容雜湊，讓重複偵測與移動驗證有可比較的依據。",
  "jobs.builtin.DiscoverySync.name": "探索同步",
  "jobs.builtin.DiscoverySync.description":
    "評估本機探索資料的新鮮度，並重新整理 SMG 探索快照。",
  "jobs.builtin.ArtworkEncoding.name": "圖片編碼",
  "jobs.builtin.ArtworkEncoding.description":
    "於夜間編碼待處理的圖片；「立即執行」會略過夜間時段限制。",
  "jobs.builtin.TitleImageCacheRefresh.name": "作品圖片快取重新整理",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "從 SMG 重新整理遠端圖片 URL，並重建本機處理的作品圖片。",
  "jobs.builtin.TitleDeletion.name": "作品刪除",
  "jobs.builtin.TitleDeletion.description": "從目錄中刪除選取的作品。",
  "jobs.builtin.LibraryDeletion.name": "媒體庫刪除",
  "jobs.builtin.LibraryDeletion.description":
    "刪除媒體庫並從目錄中移除其作品，磁碟上的檔案保留不動。",
  "jobs.builtin.TitleRename.name": "作品重新命名",
  "jobs.builtin.TitleRename.description": "為選取的作品重新命名檔案。",
  "jobs.builtin.MediaFileRescore.name": "重新整理檔案分數",
  "jobs.builtin.MediaFileRescore.description":
    "依目前的評分規則評估選取的檔案。",
  "jobs.builtin.MediaFileDeletion.name": "媒體檔案刪除",
  "jobs.builtin.MediaFileDeletion.description": "從磁碟與目錄中刪除媒體檔案。",
  "jobs.builtin.RecycleBinRestore.name": "資源回收筒還原",
  "jobs.builtin.RecycleBinRestore.description": "將回收的檔案還原到其媒體庫。",
  "jobs.builtin.RecycleBinPurge.name": "資源回收筒清除",
  "jobs.builtin.RecycleBinPurge.description": "永久刪除選取的回收檔案。",
  "jobs.builtin.AcquisitionSearch.name": "取得搜尋",
  "jobs.builtin.AcquisitionSearch.description":
    "在選取的待尋／升級範圍內進行互動式取得搜尋。",
  "jobs.builtin.ReleaseGrab.name": "發行抓取",
  "jobs.builtin.ReleaseGrab.description":
    "在背景將管理員選擇的單一發行交給下載用戶端。",
  "jobs.builtin.ApplicationUpgrade.name": "應用程式升級",
  "jobs.builtin.ApplicationUpgrade.description":
    "下載、驗證並套用已簽署的應用程式升級。",
  "status.requestApproved": "已核准 {{name}}。",
  "status.requestApprovedSearchFailed":
    "已核准 {{name}}，但未能將搜尋加入佇列：{{error}}",
  "status.requestDismissed": "已關閉 {{name}} 的請求。",
  "status.requestUpdated": "已更新 {{name}} 的請求。",
  "status.requestCanceled": "已取消 {{name}} 的請求。",
  "wanted.title": "想要的專案",
  "wanted.refreshing": "重新整理中…",
  "wanted.filterTitle": "作品標題篩選",
  "wanted.filterTitlePlaceholder": "篩選標題…",
  "wanted.totalCount": "{{count}} 項",
  "wanted.colTitle": "標題",
  "wanted.colType": "型別",
  "wanted.colStatus": "狀態",
  "wanted.colConvergence": "收斂狀態",
  "wanted.colLastSearch": "上次搜尋",
  "wanted.colIndexers": "索引器",
  "wanted.convergence.searching": "搜尋中 {{covered}}/{{routed}}",
  "wanted.convergence.converged": "RSS 監控中",
  "wanted.convergence.convergedHint":
    "已搜尋全部索引器 — 新資源將通過 RSS 到達。如需重新檢查請執行搜尋。",
  "wanted.convergence.deferred": "等待索引器配額",
  "wanted.convergence.deferredHint":
    "其餘索引器均在冷卻或配額耗盡；搜尋將自動恢復。",
  "wanted.convergence.queuedHot": "排隊中 · 近期",
  "wanted.convergence.queuedCold": "排隊中 · 長尾",
  "wanted.searchJobStarted": "搜尋已開始。",
  "wanted.searchJobProgress":
    "已完成 {{processed}}/{{total}} 個搜尋步驟。{{title}}",
  "wanted.searchNoEligibleWork": "沒有需要下載或升級的已監控項目。",
  "wanted.searchNoAcceptableReleases": "搜尋完成；未找到可接受的發行版本。",
  "wanted.searchSnapshotMissing":
    "搜尋回應不完整。請在再次嘗試前檢查活動記錄。",
  "wanted.searchInvalidSeason": "無法識別此季度。請重新整理該作品並重試。",
  "wanted.searchJobComplete":
    "搜尋完成：已搜尋 {{processed}} 項，抓取 {{grabbed}} 項，失敗 {{failed}} 項。",
  "wanted.searchJobCancelled":
    "已在處理 {{processed}} 項後取消搜尋；已抓取 {{grabbed}} 項。",
  "wanted.colPhase": "階段",
  "wanted.colLatestDecision": "最新決策",
  "wanted.colScore": "分數",
  "wanted.searchNow": "立即搜尋",
  "wanted.pause": "暫停",
  "wanted.resume": "恢復",
  "wanted.actionRecoverMismatch": "恢復不匹配",
  "wanted.status.wanted": "想要",
  "wanted.status.grabbed": "已抓取",
  "wanted.status.completed": "已完成",
  "wanted.status.paused": "已暫停",
  "wanted.type.movie": "電影",
  "wanted.type.episode": "劇集",
  "wanted.type.seriesMovie": "系列電影",
  "wanted.decision.eligible": "可接受",
  "wanted.decision.titleMismatch": "標題不匹配",
  "wanted.decision.titleYearMismatch": "年份不同",
  "wanted.decision.episodicReleaseForMovie": "是劇集，不是電影",
  "wanted.decision.episodeMismatch": "單集不相符",
  "wanted.decision.categoryMismatch": "分類不相符",
  "wanted.decision.ambiguousIdentity": "身分不明確",
  "wanted.decision.qualityBlocked": "被品質規則阻止",
  "wanted.decision.episodeAvailabilityBlocked": "等待播出日期",
  "wanted.decision.minimumSeeders": "做種數過少",
  "wanted.decision.packBelowMissingThreshold": "合集低於缺失門檻",
  "wanted.decision.packForSingleEpisode": "單集使用了合集",
  "wanted.decision.upgradeRejected": "升級被拒絕",
  "wanted.decision.pendingDelay": "等待延遲",
  "wanted.decision.alreadyActive": "已在活動中",
  "wanted.decision.parseAmbiguous": "版本名稱不明確",
  "wanted.decision.parseUnparseable": "無法辨識版本名稱",
  "wanted.decision.numberingPackUnresolved": "合集包含的單集不明確",
  "wanted.decision.episodeNotMonitored": "單集未監控",
  "wanted.decision.acquisitionPaused": "獲取已暫停",
  "wanted.decision.acquisitionStateUnavailable": "無法檢查獲取狀態",
  "wanted.decision.negativeScore": "評分為負",
  "wanted.decision.cutoffReached": "已達閾值",
  "wanted.decision.properForOldFile": "現有檔案過舊，不替換為 PROPER",
  "wanted.decision.queuedBetterOrEqual": "正在下載同等或更好的版本",
  "wanted.decision.protocolDisabled": "協議已被延遲配置停用",
  "wanted.decision.downloadSourceGone": "索引器已不再提供",
  "wanted.decision.repackGroupMismatch": "來自其他小組的 REPACK",
  "wanted.decision.movieAvailabilityBlocked": "等待電影可用",
  "wanted.decision.subtitlesOnly": "只有字幕，沒有影片",
  "wanted.decision.animeNumberingAmbiguous": "單集編號不明確",
  "wanted.decision.queuedItemBlocksUpgrade": "等待目前的下載",
  "wanted.decision.acceptInitial": "接受首次結果",
  "wanted.decision.acceptUpgrade": "接受升級",
  "wanted.decision.rejectInsufficientDelta": "分差不足",
  "wanted.decision.rejectCooldown": "冷卻中",
  "wanted.decision.rejectNotAllowed": "不允許",
  "wanted.loadingDecisions": "正在載入版本決定…",
  "wanted.noDecisions": "尚無版本決定記錄。",
  "wanted.standby": "候選 · {{count}}",
  "wanted.standbyTooltip":
    "若當前抓取失敗，將嘗試 {{count}} 個儲存的候選版本。",
  "wanted.standbyScopeNote":
    "計算鎖定在此範圍的資料列；季度合集計算在該季度的錨點單集上。",
  "wanted.loadingStandby": "正在載入儲存的候選版本…",
  "wanted.standbyCandidates": "候選版本 · {{count}}",
  "wanted.standbyRank": "排名 {{rank}}",
  "wanted.standbyIndexer": "索引器",
  "wanted.standbySize": "大小",
  "wanted.standbySeeders": "做種數",
  "wanted.standbyScore": "評分",
  "wanted.standbyAge": "發行時間",
  "wanted.seasonPack": "季度合集",
  "wanted.noStandbyCandidates": "無候選版本",
  "wanted.noItems": "未找到想要的專案。",
  "wanted.context.movie": "電影通緝物品",
  "wanted.context.episode": "劇集想要的物品",
  "wanted.context.seasonEpisode": "季 {{seasonNumber}} 劇集想要的物品",
  "wanted.context.seriesMovie": "系列電影想要的物品",
  "wanted.prev": "上一頁",
  "wanted.next": "下一頁",
  "wanted.timeNow": "現在",
  "wanted.timeHoursMinutes": "{{hours}} 小時 {{minutes}} 分",
  "wanted.timeMinutes": "{{minutes}} 分",
  "wanted.decRelease": "釋出資源",
  "wanted.decDecision": "決定",
  "wanted.decScore": "分數",
  "wanted.decDelta": "差值",
  "wanted.decSize": "大小",
  "wanted.decDate": "日期",
  "wanted.scoreBreakdown": "評分明細",
  "wanted.tabWanted": "想要的專案",
  "wanted.tabCutoff": "未達閾值",
  "wanted.tabWaiting": "等待可用",
  "waiting.title": "等待可用",
  "waiting.noItems": "沒有正在等待可用的監控電影。",
  "cutoff.searchAll": "全部搜尋",
  "cutoff.searchProgress": "正在搜尋 {{total}} 中的第 {{current}} 個…",
  "cutoff.colTitleEpisode": "標題 / 劇集",
  "cutoff.colCurrentQuality": "當前品質",
  "cutoff.colTargetQuality": "目標品質",
  "cutoff.noItems": "所有監控的電影和劇集均已滿足品質配置閾值。",
  "cutoff.totalCount": "{{count}} 項低於閾值",
  "cutoff.filterFacet": "型別",
  "cutoff.allFacets": "所有型別",
  "settings.notifications": "通知",
  "settings.notificationChannels": "渠道",
  "settings.notificationSubscriptions": "訂閱",
  "settings.notificationChannelCreate": "新增渠道",
  "settings.notificationChannelCreateNew": "建立新頻道",
  "settings.notificationChannelUpdate": "更新渠道",
  "settings.notificationSubscriptionCreate": "新增訂閱",
  "settings.notificationSubscriptionCreateNew": "建立新訂閱",
  "settings.notificationSubscriptionUpdate": "更新訂閱",
  "settings.notificationChannelConfirmDiscardTitle": "放棄目前的頻道編輯？",
  "settings.notificationChannelConfirmDiscardDescription":
    "您目前的通知頻道編輯內容將會遺失。",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "放棄目前的訂閱編輯？",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "您目前的通知訂閱編輯內容將會遺失。",
  "settings.notificationNoChannels": "未配置通知渠道。",
  "settings.notificationNoSubscriptions": "未配置通知訂閱。",
  "settings.notificationEventType": "事件型別",
  "settings.notificationScope": "範圍",
  "settings.notificationScope.global": "全域性",
  "settings.notificationScope.facet": "刻面",
  "settings.notificationScope.title": "標題",
  "settings.notificationScopeId": "範圍 ID",
  "settings.notificationScopeIdPlaceholderTitle": "標題 ID",
  "settings.notificationChannel": "渠道",
  "settings.notificationTest": "測試",
  "settings.notificationTestSuccess": "測試通知傳送成功。",
  "settings.notificationTestFailed": "測試通知傳送失敗。",
  "settings.notificationProviderType": "提供者型別",
  "settings.notificationNoProviders":
    "未安裝通知外掛。請先在外掛頁面安裝通知外掛。",
  "settings.notificationJellyfinSubscriptionHint":
    "「匯入完成」是匯入後觸發 Jellyfin / Silo 掃描的常用事件。此處只提供可重新整理媒體庫的 Jellyfin / Silo 事件。",
  "settings.notificationEvent.grab": "已抓取釋出",
  "settings.notificationEvent.download": "下載失敗",
  "settings.notificationEvent.upgrade": "升級進口",
  "settings.notificationEvent.importComplete": "匯入完成",
  "settings.notificationEvent.importRejected": "匯入遭拒",
  "settings.notificationEvent.rename": "檔案已重新命名",
  "settings.notificationEvent.titleAdded": "標題已新增",
  "settings.notificationEvent.titleDeleted": "標題已刪除",
  "settings.notificationEvent.titleMoved": "作品已移動",
  "settings.notificationEvent.fileDeleted": "檔案已刪除",
  "settings.notificationEvent.fileDeletedForUpgrade": "升級時刪除檔案",
  "settings.notificationEvent.fileRestored": "檔案已還原",
  "settings.notificationEvent.postProcessingCompleted": "後處理完成",
  "settings.notificationEvent.subtitleDownloaded": "字幕已下載",
  "settings.notificationEvent.subtitleSearchFailed": "字幕搜尋失敗",
  "settings.notificationEvent.mediaRequestSubmitted": "媒體請求已提交",
  "settings.notificationEvent.mediaRequestApproved": "媒體請求已批准",
  "settings.notificationEvent.mediaRequestRejected": "媒體請求已拒絕",
  "settings.notificationEvent.mediaRequestCanceled": "媒體請求已取消",
  "settings.notificationEvent.healthIssue": "健康問題",
  "settings.notificationEvent.healthRestored": "健康恢復",
  "settings.notificationEvent.applicationUpdate": "應用程式更新",
  "settings.notificationEvent.manualInteractionRequired": "需要手動互動",
  "settings.notificationEvent.test": "測試通知",
  "settings.notificationEvent.listTitleAdded": "清單已新增作品",
  "settings.notificationEvent.listRequestSubmitted": "已提交清單請求",
  "settings.notificationEvent.listItemHeld": "清單項目已保留",
  "settings.notificationEvent.listTitleLeft": "作品已離開清單",
  "settings.notificationEvent.listSyncFailed": "清單同步失敗",
  "settings.notificationEvent.listUnfollowed": "已取消追蹤清單",
  "status.notificationChannelCreated": "通知渠道已儲存。",
  "status.notificationChannelUpdated": "通知渠道已更新。",
  "status.notificationChannelDeleted": "已刪除通知渠道 {{name}}。",
  "status.notificationSubscriptionCreated": "通知訂閱已儲存。",
  "status.notificationSubscriptionUpdated": "通知訂閱已更新。",
  "status.notificationSubscriptionDeleted": "通知訂閱已刪除。",
  "status.editingNotificationChannel": "正在編輯渠道 {{name}}",
  "status.deletingNotificationChannel": "刪除通知渠道 {{name}}？",
  "status.editingNotificationSubscription": "正在編輯訂閱",
  "status.deletingNotificationSubscription": "刪除此通知訂閱？",
  "wanted.tabPending": "待處理",
  "pending.title": "待處理版本",
  "pending.noItems": "沒有待處理的版本。",
  "pending.colRelease": "釋出資源",
  "pending.colScore": "分數",
  "pending.colSize": "大小",
  "pending.colIndexer": "索引器",
  "pending.colAddedAt": "新增時間",
  "pending.colDelayUntil": "可用時間",
  "pending.colReason": "原因",
  "pending.colRole": "角色",
  "pending.reason.pendingDelay": "被延遲配置暫緩",
  "pending.reason.minimumAge": "未達到 Usenet 最短發佈時長",
  "pending.reason.releaseAgeUnknown": "版本發佈時長不明",
  "pending.reason.downloadClientUnavailable": "沒有可用的下載用戶端",
  "pending.reason.ambiguousIdentity": "比對不明確，需要檢查",
  "pending.role.primary": "主要",
  "pending.role.fallback": "備選",
  "pending.status.needsReview": "需要審查",
  "pending.phase.needsReview": "審查",
  "pending.forceGrab": "立即抓取",
  "pending.dismiss": "取消",
  "pending.grabbed": "版本已抓取。",
  "pending.grabRejected": "抓取被拒絕 — 此發行版本已被封鎖或無法使用。",
  "pending.dismissed": "版本已取消。",
  "setup.welcomeTitle": "歡迎使用 Scryer",
  "setup.welcomeDescription": "讓我們配置基本設定以開始使用。",
  "setup.freshSetup": "從頭開始設定",
  "setup.freshSetupDescription":
    "配置媒體路徑，安裝 qBittorrent 等提供者，逐步新增使用者端和索引器。",
  "setup.importSetup": "從 Sonarr / Radarr 匯入",
  "setup.importSetupDescription": "將現有配置匯入 Scryer。",
  "setup.restoreSetup": "從備份還原",
  "setup.restoreSetupDescription": "上傳 Scryer 備份套件並還原此全新執行個體。",
  "setup.stepAppearance": "外觀",
  "setup.appearanceTitle": "選擇外觀",
  "setup.appearanceDescription":
    "為您的帳號選擇樣式和顏色。您可以隨時在個人資料中變更。",
  "setup.stepVisibility": "顯示內容",
  "setup.visibilityTitle": "選擇要顯示的內容",
  "setup.visibilityNote": "在這裡關閉的項目，之後都可以在設定中重新開啟。",
  "setup.visibilitySubtitles": "尋找並下載你所選語言的字幕。",
  "setup.visibilityOverlays": "為媒體伺服器中的海報加上解析度、音訊等標記。",
  "setup.visibilityTranscoding": "將檔案轉換為你的裝置可以播放的格式和大小。",
  "setup.visibilityPostProcessing": "在下載內容匯入後執行你自己的指令碼。",
  "setup.visibilityLists": "追蹤公開清單與排行榜，並自動新增其中的作品。",
  "setup.visibilityProxies": "讓索引器和下載流量經由你設定的代理。",
  "setup.stepPrivacy": "隱私",
  "setup.privacyTitle": "您的隱私",
  "setup.privacyDescription":
    "您的媒體檔案始終保留在您的伺服器上。這些選項決定 Scryer 會向其他服務傳送什麼。三個選項之後都可以在設定中變更。",
  "setup.privacyPolicyLink": "閱讀 Scryer 隱私權政策",
  "setup.privacyDiscoveryIs":
    "僅將您媒體庫中條目的後設資料 ID（TMDB、TVDB、AniDB 等）傳送到 Scryer 後設資料閘道器，讓發現頁可以推薦與您擁有的內容相似的條目。",
  "setup.privacyDiscoveryIsNot":
    "觀看資料絕不會傳送到閘道器：你和你的使用者觀看的內容只保留在你的伺服器上。媒體庫資料以匿名方式處理，不會被保存。閘道器只在產生推薦期間保留資料，之後即刪除。資料絕不包含個人識別資訊。",
  "setup.privacySrrdbIs":
    "當來自 SABnzbd 或 NZBGet 的下載檔名被混淆時，Scryer 會將每個影片檔案的校驗和與大小傳送到 srrdb.com，以查詢其真實名稱。",
  "setup.privacySrrdbIsNot":
    "不會傳送檔名、路徑或有關您媒體庫的任何其他資訊，也絕不會重新命名您的檔案。",
  "setup.privacyDiscdbIs":
    "當自動匯入的是 Blu-ray 光碟資料夾時，Scryer 會把根據光碟影片檔案大小產生的指紋傳送給 TheDiscDB，以確定光碟中哪個標題是正片。",
  "setup.privacyDiscdbIsNot":
    "不會傳送檔案名稱、路徑或有關媒體庫或光碟的任何其他資訊。",
  "setup.stepMediaPaths": "媒體路徑",
  "setup.stepPlugins": "外掛",
  "setup.stepDownloadClient": "下載使用者端",
  "setup.stepIndexer": "索引器",
  "setup.stepSummary": "摘要",
  "setup.stepConnect": "連線",
  "setup.stepRestore": "還原",
  "setup.restoreTitle": "從備份套件還原",
  "setup.restoreDropTargetTitle": "將備份套件拖放至此處",
  "setup.restoreDropTargetFormats": "僅支援加密的 .enc 備份。",
  "setup.restoreSelectFile": "選取檔案",
  "setup.restoreClearFile": "清除選取",
  "setup.restoreNoFile": "請選取備份套件以繼續。",
  "setup.restorePasswordRequired": "請先輸入套件密碼再繼續。",
  "setup.restoreInspect": "檢查套件",
  "setup.restoreApply": "立即還原",
  "setup.restoreChooseAnother": "選取其他套件",
  "setup.restoreSummaryTitle": "套件內容",
  "setup.restoreConfirmDescription":
    "這將會取代全新安裝的資料庫、寫入已還原的執行個體密鑰，並將 Scryer 重新啟動至已還原的執行個體。",
  "setup.restoreRefusal.deadlineExceeded":
    "還原超過一小時的時間上限，已安全停止。請再試一次。",
  "setup.restoreCreatedAt": "建立時間",
  "setup.restoreSourceVersion": "來源版本",
  "setup.restoreSourceEngine": "來源引擎",
  "setup.restoreMigrationKey": "來源遷移金鑰",
  "setup.restoreTotalRows": "總列數",
  "setup.personaTitle": "品質偏好",
  "setup.personaDescription":
    "為每種內容類型選一個起點。這些只是基本設定：之後可以在 設定 → 品質配置 中詳細調整每個品質配置。",
  "setup.facetMovies": "電影",
  "setup.facetSeries": "影集",
  "setup.facetAnime": "動漫",
  "setup.qualityTarget": "品質",
  "setup.scoringFocus": "人格",
  "setup.personaBalancedDesc":
    "適合大多數配置的合理預設值。良好品質而不追求 Remux。",
  "setup.personaAudiophileDesc":
    "最高保真度。優先 BluRay、Remux、無損音訊、HDR 和大檔案。",
  "setup.personaEfficientDesc": "每 GB 最佳品質。偏好 x265、WEB-DL、緊湊編碼。",
  "setup.personaCompatibleDesc":
    "在所有裝置上播放。H.264 優於 H.265，避免 Dolby Vision，廣泛裝置支援。",
  "setup.pluginsTitle": "安裝您要使用的提供者",
  "setup.pluginsDescription":
    "某些服務（如 qBittorrent）需要先作為外掛新增，然後才能在 Scryer 中配置。",
  "setup.pluginsBuiltInTitle": "已內建",
  "setup.pluginsBuiltInDescription": "NZBGet 和 SABnzbd 無需額外安裝即可配置。",
  "setup.pluginsAvailableHint":
    "安裝您計劃在此主機上使用的官方外掛。稍後可在設定中更改。",
  "setup.pluginsNoneFound":
    "未找到外掛。請重新整理登入檔或使用內建提供者繼續。",
  "setup.recommendedHeading": "推薦",
  "setup.recommendedHint":
    "多數環境所需的推薦外掛程式。請安裝符合您使用 Scryer 方式的項目。",
  "setup.recommendedArchiveTitle": "封存解壓縮",
  "setup.recommendedArchiveReason":
    "若您使用 Torrent 或下載字幕，請安裝此項目。這兩者通常封裝在 RAR 或 ZIP 壓縮檔中。",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "字幕",
  "setup.recommendedSubtitlesReason":
    "若 Scryer 管理您的字幕，請安裝此外掛。增強同步可讓字幕與影片對齊，OpenSubtitles 涵蓋電影與影集，Jimaku 與 AnimeTosho 則涵蓋動漫。",
  "setup.recommendedAdvancedIndexersTitle": "進階索引器",
  "setup.recommendedAdvancedIndexersReason":
    "若您使用 Prowlarr 較複雜的索引器（建置於 Cardigann 引擎上的索引器），請安裝此項目。",
  "setup.recommendedMediaServerTitle": "媒體伺服器",
  "setup.recommendedMediaServerReason":
    "當 Scryer 匯入內容時重新整理您的媒體伺服器。請選取您使用的伺服器。",
  "setup.rulePacksHeading": "規則包",
  "setup.rulePacksHint":
    "社群評分規則可協助 Scryer 選取最佳發行版本。您稍後可在「設定 → 規則」中調整。",
  "setup.rulePackTrashTitle": "TRaSH 指南",
  "setup.rulePackTrashReason":
    "依據 TRaSH 指南針對發行小組、音訊、HDR、大小及不想要的版本之推薦進行發行版本評分。",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "若您收集動漫，請開啟此項。優先選取 SeaDex 列為最佳的發行版本。",
  "setup.rulePackUnavailable": "目前無法使用。請重新整理註冊表以重試。",
  "setup.otherPluginsHeading": "更多外掛程式",
  "setup.mediaPathsTitle": "您的媒體儲存在哪裡？",
  "setup.mediaPathsDescription": "設定 Scryer 整理媒體的根資料夾。",
  "setup.moviesPath": "電影路徑",
  "setup.seriesPath": "影集路徑",
  "setup.animePath": "動漫路徑",
  "setup.optional": "（可選）",
  "setup.browse": "瀏覽",
  "setup.addMediaFolder": "新增資料夾",
  "setup.removeMediaFolder": "移除資料夾",
  "setup.mediaPathsNoneChosen": "未選取資料夾，因此此媒體庫維持不變。",
  "setup.mediaPathNotReachable": "尚不可訪問",
  "setup.mediaPathsNotReachableWarning":
    "部分媒體路徑尚不可訪問。路徑已儲存，稍後可在設定中更改。",
  "setup.mediaPathsStoredRootsLoaded":
    "已載入您媒體庫所儲存的資料夾並取代清單。請檢查資料夾，然後再次按「下一步」。",
  "setup.mediaPathsVerificationUnavailable":
    "無法驗證這些路徑。您可以繼續，稍後在設定中更改。",
  "setup.downloadClientTitle": "新增下載使用者端",
  "setup.downloadClientDescription":
    "Scryer 將下載傳送到您首選的使用者端。上一步安裝的外掛將顯示在此處。",
  "setup.weaverHook":
    "還沒聽過 Weaver？它是目前最好的 Usenet 與種子下載器，專為搭配 Scryer 而打造。",
  "setup.weaverHookLink": "去看看",
  "setup.indexerTitle": "新增索引器",
  "setup.indexerDescription": "索引器提供 Scryer 搜尋的版本資料庫。",
  "setup.summaryTitle": "一切就緒",
  "setup.summaryDescription": "以下是您的配置。稍後可在設定中更改。",
  "setup.summaryPersona": "人格",
  "setup.summaryMediaPaths": "媒體路徑",
  "setup.summaryDownloadClient": "下載使用者端",
  "setup.summaryIndexer": "索引器",
  "setup.summarySkipped": "已略過",
  "setup.next": "下一步",
  "setup.back": "上一步",
  "setup.finish": "完成設定",
  "setup.importOnly": "僅匯入",
  "setup.importAndScan": "匯入並掃描",
  "setup.connectionSuccess": "連線成功",
  "setup.connectionFailed": "連線失敗",
  "setup.saved": "已儲存",
  "setup.required": "此欄位為必填項",
  "setup.skip": "跳過",
  "setup.skipSetup": "跳過全部設定",
  "setup.skipping": "跳過中…",
  "setup.findApiKey": "查詢您的 API 金鑰",
  "setup.connectAndScan": "連線並掃描",
  "setup.connectError": "連線失敗",
  "setup.connected": "已連線",
  "setup.notSupported": "不支援",
  "setup.importing": "匯入中…",
  "setup.summaryImportedClients": "已匯入下載使用者端",
  "setup.summaryImportedIndexers": "已匯入索引器",
  "setup.monitorWarmupTitle": "正在準備監控狀態匯入",
  "setup.monitorWarmupDescription":
    "Scryer 正在背景提取監控狀態，讓最終匯入步驟更快速。",
  "setup.monitorWarmupQueued": "正在等待進度詳細資訊…",
  "setup.monitorWarmupLoadingIndexers": "正在探索索引器",
  "setup.monitorWarmupLoadingMovies": "正在載入電影",
  "setup.monitorWarmupLoadingSeries": "正在載入影集",
  "setup.monitorWarmupLoadingEpisodes": "正在載入單集",
  "setup.monitorWarmupBuildingSnapshot": "正在建立快照",
  "setup.monitorWarmupReady": "就緒",
  "setup.monitorWarmupFailed":
    "背景準備遇到錯誤。當您開始匯入時，Scryer 將會重試。",
  "setup.monitorWarmupCanceled":
    "已取消背景準備。如有需要，Scryer 將會重新啟動。",
  "setup.importFinalizeFailed": "Scryer 無法完成準備此匯入的監控狀態。",
  "setup.apiKeyMasked":
    "Sonarr/Radarr 隱藏了此 API 金鑰。請手動輸入以繼續匯入：",
  "setup.stepLibraries": "媒體庫",
  "setup.stepQuality": "品質",
  "setup.stepSources": "來源",
  "setup.continue": "繼續",
  "setup.finishImport": "完成匯入",
  "setup.connectMultiTitle": "連線至 Sonarr、Radarr 與 Prowlarr",
  "setup.connectMultiDescription":
    "為 Scryer 應從中提取資料的每個執行個體新增 URL 與 API 金鑰。可連線多個執行個體 — 至少需要一個。",
  "setup.librariesTitle": "媒體庫與對應",
  "setup.librariesDescription":
    "為每種分類內容的方式建立媒體庫，然後將每個來源根目錄對應至其中。",
  "setup.qualityPersonaTitle": "品質與設定檔人物誌",
  "setup.qualityPersonaDescription":
    "為您對應的每個媒體庫選取品質設定檔與調整人物誌。",
  "setup.sourcesTitle": "用戶端與索引器",
  "setup.sourcesDescription": "選取要移轉過來的下載用戶端與索引器。",
  "setup.importReadyTitle": "準備匯入",
  "setup.importReadyDescription": "在 Scryer 提取資料之前，請先檢查所有項目。",
  "setup.addInstance": "新增 {{product}}",
  "setup.instanceName": "執行個體名稱",
  "setup.unnamedInstance": "未命名執行個體",
  "setup.removeInstance": "移除執行個體",
  "setup.prowlarrDiscoveryFailed": "探索 Prowlarr 索引器失敗。",
  "setup.importInstanceUrl": "URL",
  "setup.testing": "正在測試…",
  "setup.couldntConnect": "無法連線",
  "setup.enterUrlAndKey": "輸入 URL 與 API 金鑰以驗證",
  "setup.apiKeyHelpHint": "設定 → 一般",
  "setup.secretDraftOtherUserWarning":
    "另一位使用者已儲存匯入草稿。在此輸入您自己的金鑰將會取代他們已儲存的憑證。",
  "setup.sourceRoots": "來源根目錄",
  "setup.addSourceRoot": "新增來源根目錄",
  "setup.chooseFolder": "選擇資料夾…",
  "setup.unmappedCountOne": "1 個未對應",
  "setup.unmappedCountMany": "{{count}} 個未對應",
  "setup.allRootsMapped": "所有來源根目錄已對應 — 將其拖回此處以取消指派",
  "setup.dragRootIntoLibrary": "將每個根目錄拖曳至媒體庫",
  "setup.dropRootsHere": "將根目錄拖放到此處",
  "setup.removeSourceRoot": "移除來源根目錄",
  "setup.manualRootPathAria": "手動輸入來源根目錄路徑",
  "setup.renameLibraryAria": "重新命名 {{name}}",
  "setup.previewLoading": "正在從您的執行個體載入來源根目錄…",
  "setup.previewError": "無法載入來源根目錄。",
  "setup.retry": "重試",
  "setup.noCompatibleLibrary": "尚無相容的媒體庫。",
  "setup.createFacetLibrary": "建立 {{facet}} 媒體庫",
  "setup.addLibrary": "新增媒體庫",
  "setup.newLibraryFor": "新增媒體庫給…",
  "setup.cancel": "取消",
  "setup.renameLibrary": "重新命名",
  "setup.renameInstance": "重新命名",
  "setup.deleteLibrary": "刪除媒體庫",
  "setup.remap": "重新對應",
  "setup.assignToLibrary": "指派至媒體庫",
  "setup.moveToAnotherLibrary": "移至其他媒體庫",
  "setup.assignSheetTitle": "指派至媒體庫",
  "setup.moveToUnassigned": "移至未指派",
  "setup.noPathSet": "(未設定路徑)",
  "setup.remapTitle": "重新對應路徑",
  "setup.remapExplain":
    "Scryer 會保留 {{instance}} 回報的路徑作為來源記錄，以便正確重新套用監控狀態。若這些檔案位於 Scryer 主機上的不同路徑，請在下方設定。",
  "setup.remapAsReported": "依來源所回報",
  "setup.remapScryerHostPath": "Scryer 主機上的路徑",
  "setup.remapResetToSource": "重設為來源",
  "setup.remapSave": "儲存重新對應",
  "setup.mappedPathValidationChecking":
    "正在檢查 Scryer 是否可存取每個已對應的來源路徑…",
  "setup.invalidMappedPathTitle": "Scryer 無法存取此已對應的來源路徑",
  "setup.invalidMappedPathsTitle":
    "Scryer 無法存取 {{count}} 個已對應的來源路徑",
  "setup.invalidMappedPathsHelp":
    "這些根目錄已指派，但其路徑對 Scryer 不可見。在繼續之前，請將每個根目錄重新對應至 Scryer 主機上的相應資料夾。",
  "setup.remapInvalidRootAria": "重新對應來自 {{path}} 的 {{name}}",
  "setup.library": "媒體庫",
  "setup.qualityProfile": "品質設定檔",
  "setup.persona": "人物誌",
  "setup.qualityNoLibraries": "將至少一個來源根目錄對應至媒體庫以設定其品質。",
  "setup.persona.balanced.name": "平衡",
  "setup.persona.balanced.desc": "在合理的檔案大小下提供可靠品質",
  "setup.persona.audiophile.name": "發燒友",
  "setup.persona.audiophile.desc": "極致保真度，檔案較大",
  "setup.persona.efficient.name": "高效",
  "setup.persona.efficient.desc": "編碼檔案更小，節省硬碟空間",
  "setup.persona.compatible.name": "相容",
  "setup.persona.compatible.desc": "適合直接播放，相容性廣泛",
  "setup.downloadClients": "下載用戶端",
  "setup.indexers": "索引器",
  "setup.merged": "已合併",
  "setup.from": "來自",
  "setup.passwordRequired": "必須填寫密碼。",
  "setup.indexerApiKeyHelpLink": "尋找您的索引器 API 金鑰",
  "setup.provenanceSource": "來源",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "正在載入用戶端與索引器…",
  "setup.duplicatesMerged": "已跨執行個體合併重複項目",
  "setup.summaryLibraries": "媒體庫",
  "setup.summaryLibrariesDetail": "涵蓋電影、影集與動漫",
  "setup.summaryInstancesConnected": "已連線的執行個體",
  "setup.summaryInstancesConnectedDetail":
    "{{sonarr}} 個 Sonarr · {{radarr}} 個 Radarr",
  "setup.summaryRootsMapped": "已對應來源根目錄",
  "setup.summaryRootsMappedDetail": "已導向至 Scryer 媒體庫",
  "setup.summaryPathsRemapped": "已重新對應路徑",
  "setup.summaryPathsRemappedDetail": "已保留監控狀態的來源出處",
  "setup.summaryClientsMerged": "跨執行個體已合併",
  "setup.summaryIndexersEnabled": "已支援並已啟用",
  "setup.fetchingMonitoredStatus": "正在提取監控狀態…",
  "setup.fetchingMonitoredStatusDetail":
    "正在背景從您的執行個體提取各作品的監控狀態。",
  "setup.monitoredStatusSynced": "已同步監控狀態",
  "setup.monitoredStatusSyncedDetail": "已從您的執行個體提取各作品的監控狀態。",
  "setup.importGateHint": "在監控狀態同步完成之前無法結束匯入。",
  "setup.importGateDoneHint": "已完成 — 您現在可以完成匯入。",
  "setup.titlesFetched": "{{fetched}} / {{total}} 部作品",
  "setup.importWarmupFailedTitle": "監控狀態同步失敗",
  "setup.importWarmupFailedDetail":
    "Scryer 無法完成從您的執行個體提取監控狀態。請檢查連線並重試。",
  "setup.importWarmupRetrying": "正在重新啟動同步…",
  "setup.importWarmupSessionExpiredTitle": "匯入準備已逾時",
  "setup.importWarmupSessionExpired":
    "您的匯入準備已無法使用 — Scryer 可能已重新啟動，或閒置時間過長。請重新連線至您的執行個體以開始新的匯入。",
  "setup.importReconnect": "重新連線",
  "setup.applyingImport": "正在套用匯入…",
  "setup.applyingImportDetail":
    "正在將匯入的監控狀態寫入您的媒體庫中。若您離開此頁面，此作業仍會在背景繼續執行。",
  "setup.importApplied": "已套用匯入",
  "setup.importAppliedDetail": "所有已匯入作品的監控狀態已寫入您的媒體庫中。",
  "setup.importFinalizeFailedTitle": "完成匯入失敗",
  "setup.importFileEvidence":
    "{{source}} 直接提供了 {{direct}} 個檔案的發行詳細資料，另有 {{history}} 個透過下載紀錄取得。",
  "setup.importFileEvidencePartial":
    "部分檔案詳細資料或下載紀錄無法讀取。掃描將使用可取得的發行詳細資料。",
  "settings.libraryScanArrEvidence":
    "{{direct}} 個檔案的發行詳細資料來自 Arr 檔案，另有 {{history}} 個來自連結的紀錄。略過的衝突：{{conflicts}}。",
  "setup.titlesApplied": "{{applied}} / {{total}} 部作品",
  "setup.importUnmappedRootsNotice":
    "部分偵測到的來源資料夾仍需要媒體庫。請返回「媒體庫」步驟以在完成前對應它們。",
  "settings.runSetupWizard": "執行設定嚮導",
  "history.title": "歷史記錄",
  "history.empty": "暫無歷史事件",
  "history.loadError": "無法載入歷史記錄。",
  "history.retry": "重試",
  "history.event": "事件",
  "history.initial": "初始",
  "history.upgrade": "升級",
  "history.prospectiveEpisodes": "預期單集",
  "history.titleColumn": "標題",
  "history.date": "日期",
  "history.actor": "操作者",
  "history.allEvents": "所有事件",
  "history.eventTypes": "事件類型",
  "history.eventTypesSelected": "{{count}} 種事件類型",
  "history.grabbed": "已抓取",
  "history.downloadFailed": "下載失敗",
  "history.blocklisted": "已遮蔽",
  "history.scanned": "已掃描",
  "history.imported": "已匯入",
  "history.importFailed": "匯入失敗",
  "history.importSkipped": "匯入已跳過",
  "history.importRejectedByRule": "被規則拒絕",
  "history.downloadCompleted": "已下載",
  "history.fileUpgraded": "已升級",
  "history.fileRecycled": "已回收",
  "history.fileDeleted": "已刪除",
  "history.fileRestored": "已還原",
  "history.markedBad": "已標記為損壞",
  "history.fileRenamed": "已重新命名",
  "history.titleMoved": "已移動",
  "history.rematched": "重新匹配",
  "history.seedingStarted": "做種中",
  "history.seedingCompleted": "做種完成",
  "history.seedingOutcome.removed": "已從下載用戶端移除",
  "history.seedingOutcome.paused": "已在下載用戶端暫停",
  "history.seedingOutcome.kept": "已保留在下載用戶端",
  "history.seedingOutcome.vanished": "下載用戶端中已不存在",
  "history.seedingOutcome.handedOff": "留在下載用戶端，不再追蹤",
  "history.seedingReason.notTorrent": "不是種子",
  "history.seedingReason.notInClient": "下載用戶端已沒有該種子",
  "history.seedingReason.blackhole": "移除會刪除其檔案",
  "history.seedingReason.privateWithoutGoal": "沒有做種目標的私人種子",
  "history.seedingReason.goalUnmet": "尚未達成做種目標",
  "history.seedingReason.clientLimitMet": "下載用戶端回報已達到做種上限",
  "history.seedingReason.clientLimitUnmet": "下載用戶端回報未達到做種上限",
  "history.seedingReason.noVerdict": "沒有做種目標，下載用戶端也未說明是否完成",
  "history.seedingReason.handedOff": "匯入後已移交",
  "history.seedingReason.unfinishedPrivate": "未完成的私人種子",
  "history.seedingReason.unfinishedNoGoal": "未完成的種子，沒有可做種的內容",
  "history.seedingReason.stateUnavailable": "無法讀取做種狀態",
  "history.seedingReason.protocolUnavailable": "無法讀取下載用戶端的通訊協定",
  "history.seedingReason.goalsUnavailable": "無法讀取已儲存的做種目標",
  "history.seedingReason.removalOff": "已關閉移除已完成的下載",
  "history.subtitleDownloaded": "字幕已下載",
  "history.subtitleFailed": "字幕失敗",
  "history.subtitleDeleted": "字幕已刪除",
  "history.subtitleBlocklisted": "字幕已封鎖",
  "history.downloadIgnored": "已忽略",
  "history.downloadMissing": "用戶端中不可見",
  "history.actions": "操作",
  "history.expandDetails": "展開事件詳情",
  "history.collapseDetails": "收起事件詳情",
  "history.collectionId": "集合 ID",
  "history.episodeCountSingle": "1 集",
  "history.episodeCountMultiple": "{{count}} 集",
  "history.unknownEvent": "未知事件",
  "history.noMore": "沒有更多事件",
  "history.pageRange": "{{start}}–{{end}}",
  "history.loadMore": "載入更多",
  "history.placement": "放置方式",
  "history.placementHardLink": "已建立硬連結",
  "history.placementCopy": "已複製",
  "history.placementServerCopy": "由伺服器複製",
  "history.placementSymlink": "已建立符號連結",
  "history.placementRenamed": "已移至定位",
  "history.placementAlreadyPresent": "已在媒體庫中",
  "history.linkFallbackFailed": "因硬連結失敗而改為複製",
  "history.linkFallbackNotPossible": "因此處無法建立硬連結而改為複製",
  "history.linkFallbackUnverifiable": "因無法驗證硬連結而改為複製",
  "history.linkFallbackError": "錯誤 {{code}}",
  "indexerErrors.title": "索引器錯誤記錄",
  "indexerErrors.scopedTitle": "{{indexer}} — 錯誤記錄",
  "indexerErrors.history": "錯誤記錄",
  "indexerErrors.refresh": "重新整理",
  "indexerErrors.retry": "重試",
  "indexerErrors.loading": "正在載入索引器錯誤…",
  "indexerErrors.loadingResponse": "正在載入擷取的回應…",
  "indexerErrors.loadMore": "載入更多",
  "indexerErrors.noMore": "沒有更多擷取的回應",
  "indexerErrors.loadError": "無法載入索引器錯誤記錄。",
  "indexerErrors.detailLoadError": "無法載入擷取的回應。",
  "indexerErrors.detailMissing": "此擷取的回應已不再提供。",
  "indexerErrors.empty": "過去 30 天內未記錄任何索引器錯誤。",
  "indexerErrors.retentionNotice":
    "索引器錯誤保留 30 天。HTTP 回應包含擷取的標頭與內文；傳輸失敗僅保留診斷資訊。",
  "indexerErrors.occurred": "發生時間",
  "indexerErrors.indexer": "索引器",
  "indexerErrors.operation": "操作",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "分類",
  "indexerErrors.message": "訊息",
  "indexerErrors.contentType": "內容類型",
  "indexerErrors.providerCode": "提供者代碼 {{code}}",
  "indexerErrors.expand": "展開擷取的回應",
  "indexerErrors.collapse": "收合擷取的回應",
  "indexerErrors.response": "擷取的 HTTP 回應",
  "indexerErrors.noHttpResponse":
    "未收到 HTTP 回應；此傳輸失敗僅有診斷詳細資料。",
  "indexerErrors.headers": "回應標頭",
  "indexerErrors.noHeaders": "未擷取到回應標頭。",
  "indexerErrors.body": "回應內文",
  "indexerErrors.formatted": "已格式化",
  "indexerErrors.raw": "原始內容",
  "indexerErrors.redacted": "[儲存前已隱藏]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "預覽限制為 {{size}} 的前 1 MiB。下載完整內文以檢查所有擷取的位元組。",
  "indexerErrors.emptyBody": "回應內文為空。",
  "indexerErrors.binaryBody":
    "此 {{size}} 的回應不是有效的 UTF-8。下載以檢查擷取的位元組。",
  "indexerErrors.downloadFullBody": "下載完整內文",
  "settings.autoBackupsTitle": "自動備份",
  "settings.autoBackupsDisabledMissingKeyToastTitle": "自動備份已停用",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "自動備份現在需要已儲存的備份金鑰。請開啟「備份」以設定金鑰並重新啟用。",
  "settings.autoBackupsDisabledMissingKeyToastAction": "開啟備份",
  "settings.autoBackupsTime": "每日備份時間",
  "settings.autoBackupsHour": "時",
  "settings.autoBackupsMinute": "分",
  "settings.autoBackupsNextRun": "下次自動備份",
  "settings.autoBackupsNextRunNeedsKey": "已停用（請先儲存密碼）",
  "settings.autoBackupsKeyLabel": "自動備份金鑰",
  "settings.autoBackupsKeyHelpLabel": "關於自動備份金鑰",
  "settings.autoBackupsSetKey": "設定自動備份金鑰",
  "settings.autoBackupsKeyAlreadySetHint": "（備份金鑰已設定）",
  "settings.autoBackupsKeyCleared": "已清除備份金鑰。",
  "settings.autoBackupsClearKeyTitle": "要清除備份金鑰嗎？",
  "settings.autoBackupsClearKeyConfirm":
    "已儲存的自動備份金鑰將被移除。以它建立的現有備份仍需要它才能還原。",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "已儲存的自動備份金鑰將被移除，且在儲存新金鑰之前自動備份會關閉。以它建立的現有備份仍需要它才能還原。",
  "settings.autoBackupsKeyClearedBackupsOff":
    "已清除備份金鑰。在儲存新金鑰之前，自動備份為關閉狀態。",
  "settings.autoBackupsKeyHelp":
    "將欄位留空以保留現有已儲存的金鑰。輸入至少 {{count}} 個非空白字元的新值以進行替換。",
  "settings.autoBackupsKeyRequired":
    "自動備份需要至少 {{count}} 個非空白字元的已儲存備份金鑰。",
  "settings.autoBackupsKeyTooShort":
    "自動備份金鑰必須至少包含 {{count}} 個非空白字元。",
  "settings.autoBackupsShowKey": "顯示自動備份金鑰",
  "settings.autoBackupsHideKey": "隱藏自動備份金鑰",
  "settings.autoBackupsSaved": "已儲存自動備份設定。",
  "settings.backupLocationTitle": "備份存放位置",
  "settings.backupLocationCustomPath": "自訂備份路徑",
  "settings.backupLocationBrowse": "瀏覽",
  "settings.backupLocationEffectivePath": "使用中路徑",
  "settings.backupLocationReset": "使用預設值",
  "settings.backupLocationResetTitle": "要使用預設備份資料夾嗎？",
  "settings.backupLocationResetConfirm":
    "新備份將儲存到 {{path}}。現有備份會留在原處，並在您切換回來之前隱藏。",
  "settings.backupLocationPickerTitle": "選取備份資料夾",
  "settings.backupLocationSaved": "已儲存備份存放位置。",
  "settings.backupsSavedTitle": "已儲存的備份",
  "settings.backupsEmpty": "尚未建立任何備份。",
  "settings.backupsCreate": "建立備份",
  "settings.backupsCreateTitle": "建立備份套件",
  "settings.backupsCreateDescription":
    "使用密碼保護此備份。還原時亦需要相同的密碼。",
  "settings.backupsConfirmPassword": "確認密碼",
  "settings.backupsPasswordMismatch": "密碼不符",
  "settings.backupsQueued": "已在背景開始建立備份。",
  "settings.backupsDeletedCount": "已刪除 {{count}} 個備份。",
  "settings.backupsDeleteFailedCount": "刪除 {{count}} 個備份失敗。",
  "settings.backupsCreating": "正在建立",
  "settings.backupsReady": "就緒",
  "settings.backupsInvalid": "無效",
  "settings.backupsFailed": "失敗",
  "settings.backupsEncrypted": "已加密",
  "settings.backupsPlaintext": "明文",
  "settings.backupsManual": "手動",
  "settings.backupsAutomatic": "自動",
  "settings.backupsDownload": "下載",
  "settings.backupsDelete": "刪除",
  "settings.backupsDeleteConfirm":
    "確定要從伺服器刪除此備份套件嗎？任何已下載的複本不受影響。",
  "settings.backupsDeleteSelected": "刪除已選取項目",
  "settings.backupsDeleteSelectedConfirm":
    "確定要從伺服器刪除 {{count}} 個所選的備份套件嗎？任何已下載的複本不受影響。",
  "settings.backupsSelect": "選取 {{name}}",
  "settings.backupsSelectAll": "全選備份",
  "settings.unsavedBackupChangesTitle": "未儲存的備份設定",
  "settings.unsavedBackupChangesConfirm":
    "您有未儲存的備份設定變更。確定不儲存直接離開？",
  "settings.recycleBin": "資源回收筒",
  "settings.recycleBinEnabled": "啟用資源回收筒",
  "settings.recycleBinEnabledHelp":
    "已刪除和已替換的媒體檔案會先移入資源回收筒，再永久移除。",
  "settings.recycleBinEnabledReadonly":
    "資源回收筒狀態由可管理配置的使用者控制。",
  "settings.recycleBinPath": "資源回收筒資料夾",
  "settings.recycleBinPathPlaceholder": "各媒體庫根目錄中的 .scryer-recycle",
  "settings.recycleBinPathHelp":
    "留空則在各媒體庫根目錄內使用 .scryer-recycle 資料夾。自訂資料夾必須是位於所有媒體庫根目錄之外的絕對路徑。",
  "settings.recycleBinPathFilesystemWarning":
    "請將資料夾放在與媒體相同的檔案系統上。在不同的檔案系統上，回收會先複製每個檔案再刪除原始檔案，速度較慢，且會破壞與下載用戶端共用的硬連結。",
  "settings.recycleBinPathExistingItems":
    "變更資料夾會將已回收的項目移到新資料夾。無法移動的項目會留在先前的資料夾，並在儲存後列在此處。",
  "settings.recycleBinRetentionDays": "回收檔案保留天數",
  "settings.recycleBinRetentionDaysHelp": "回收的檔案會在這麼多天後永久刪除。",
  "settings.recycleBinRetentionDaysInvalid":
    "請輸入 {{min}} 到 {{max}} 之間的整數天數。",
  "settings.recycleBinFreeSpaceEnabled": "可用空間不足時清除最舊的檔案",
  "settings.recycleBinFreeSpaceHelp":
    "當資源回收筒所在磁碟的可用空間低於此數值時，資源回收筒中的檔案會從最舊的開始被永久刪除，直到空間再次足夠。被升級取代的檔案，只有在媒體庫仍保留其取代檔案時才會被刪除。",
  "settings.recycleBinFreeSpaceThreshold": "保留的可用空間",
  "settings.recycleBinFreeSpaceUnit": "單位",
  "settings.recycleBinFreeSpaceUnitPercent": "磁碟的 %",
  "settings.recycleBinFreeSpaceUnitGigabytes": "GB",
  "settings.recycleBinFreeSpaceThresholdInvalid":
    "請輸入 1 到 {{max}} 之間的整數。",
  "settings.recycleBinEffectivePaths": "刪除的檔案目前會移至：",
  "settings.recycleBinNoEffectivePaths": "尚未設定任何媒體庫根目錄。",
  "settings.recycleBinValidationError":
    "在修正此問題之前，自動清理已暫停：{{error}}",
  "settings.recycleBinSection": "管理回收的媒體檔案",
  "settings.recycleBinLibraryFilter": "媒體庫",
  "settings.recycleBinEmpty": "資源回收筒是空的。",
  "settings.recycleBinNoManageableLibraries":
    "沒有可用於管理資源回收筒專案的媒體庫。",
  "settings.recycleBinRestore": "恢復",
  "settings.recycleBinDelete": "刪除",
  "settings.recycleBinEmptyAll": "清空資源回收筒",
  "settings.recycleBinEmptyConfirm":
    "永久刪除當前資源回收筒檢視中的 {{count}} 個專案？此操作無法撤消。",
  "settings.recycleBinReason": "原因",
  "settings.recycleBinReasonUpgrade": "升級",
  "settings.recycleBinReasonReplaced": "已取代",
  "settings.recycleBinReasonDeleted": "已刪除",
  "settings.recycleBinReasonInvalid": "無效",
  "settings.recycleBinReasonLanguage": "語言",
  "settings.recycleBinReasonRuleBlocked": "被規則封鎖",
  "settings.recycleBinSize": "大小",
  "settings.recycleBinRecycled": "回收時間",
  "settings.recycleBinScheduledDeletion": "排程刪除",
  "settings.recycleBinFilterPlaceholder": "依檔案或作品名稱篩選",
  "settings.recycleBinFilterAria": "依檔案或作品名稱篩選資源回收筒檔案",
  "settings.recycleBinSelectedCount": "已選取 {{count}} 個",
  "settings.recycleBinRestoreSelected": "還原已選取項目",
  "settings.recycleBinDeleteSelected": "刪除已選取項目",
  "settings.recycleBinClearSelection": "清除選取",
  "settings.recycleBinNoFilterMatches": "沒有符合此篩選條件的資源回收筒檔案。",
  "settings.recycleBinSelectAllFiltered": "全選已篩選的資源回收筒檔案",
  "settings.recycleBinSelectTitle": "選取 {{title}}",
  "settings.recycleBinSelectFile": "選取 {{name}}",
  "settings.recycleBinUnassociatedFiles": "未關聯的檔案",
  "settings.recycleBinHistory": "相關作品紀錄",
  "settings.recycleBinHistoryFor": "顯示 {{name}} 的相關紀錄",
  "settings.recycleBinHistoryEmpty":
    "此執行個體中沒有可用的相關紀錄。作品或事件可能不存在，或此項目早於保留檔案與取得連結的時間。",
  "settings.recycleBinHistoryTruncated":
    "此摘要最多顯示該作品最近 5,000 筆取得與檔案事件中的 50 筆相關事件。較舊的相關紀錄可能未包含在內。",
  "settings.recycleBinFileCountOne": "{{count}} 個檔案",
  "settings.recycleBinFileCountOther": "{{count}} 個檔案",
  "settings.recycleBinBatchLimit": "一次最多選取 {{count}} 個資源回收筒檔案。",
  "settings.recycleBinRestoreQueuedOne":
    "已將 {{count}} 個資源回收筒檔案排入還原佇列。",
  "settings.recycleBinRestoreQueuedOther":
    "已將 {{count}} 個資源回收筒檔案排入還原佇列。",
  "settings.recycleBinDeleteQueuedOne":
    "已將 {{count}} 個資源回收筒檔案排入刪除佇列。",
  "settings.recycleBinDeleteQueuedOther":
    "已將 {{count}} 個資源回收筒檔案排入刪除佇列。",
  "settings.recycleBinRestoreSelectedTitle": "還原資源回收筒檔案",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} 個目標位置已被佔用。請選擇是要保留這兩個檔案，還是在還原前將現有檔案移至資源回收筒。",
  "settings.recycleBinRestoreOccupiedOther":
    "{{count}} 個目標位置已被佔用。請選擇是要保留這兩個檔案，還是在還原前將現有檔案移至資源回收筒。",
  "settings.recycleBinRestoreDescriptionOne":
    "將 {{count}} 個已選取的檔案還原至其原始路徑。",
  "settings.recycleBinRestoreDescriptionOther":
    "將 {{count}} 個已選取的檔案還原至其原始路徑。",
  "settings.recycleBinRestoreBadFileOne":
    "有 1 個項目是其作品已標記為不良的檔案。",
  "settings.recycleBinRestoreBadFileOther":
    "有 {{count}} 個項目是其作品已標記為不良的檔案。",
  "settings.recycleBinRestoreClearBadFiles":
    "仍然還原並取消其不良標記。這需要管理那些作品的權限。",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "永久刪除 {{count}} 個已選取的資源回收筒檔案。此操作無法復原。",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "永久刪除 {{count}} 個已選取的資源回收筒檔案。此操作無法復原。",
  "settings.recycleBinKeepBothAndRestore": "兩者皆保留並還原",
  "settings.recycleBinReplaceExistingAndRestore": "取代現有檔案並還原",
  "settings.recycleBinKeepBoth": "保留兩者",
  "settings.recycleBinKeepBothDescription":
    "以 -restored 後置字詞還原衝突的檔案。",
  "settings.recycleBinReplaceExisting": "取代現有檔案",
  "settings.recycleBinReplaceExistingDescription":
    "將各個現有檔案移至資源回收筒，然後就地還原選取的檔案。",
  "status.recycleBinSettingsSaved": "資源回收筒設定已儲存。",
  "settings.recycleBinRelocatedOne": "已將 {{count}} 個回收項目移至新資料夾。",
  "settings.recycleBinRelocatedOther":
    "已將 {{count}} 個回收項目移至新資料夾。",
  "settings.recycleBinRelocationFailedOne": "{{count}} 個回收項目無法移動：",
  "settings.recycleBinRelocationFailedOther": "{{count}} 個回收項目無法移動：",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "已儲存資源回收筒設定，但部分回收項目無法移動。",
  "appUpgrade.title": "應用升級",
  "appUpgrade.subtitle": "版本和升級管理",
  "appUpgrade.upgradeNow": "立即升級",
  "appUpgrade.confirmTitle": "要升級應用嗎？",
  "appUpgrade.confirmDescription": "要升級到 {{version}} 嗎？",
  "appUpgrade.confirmAction": "開始升級",
  "appUpgrade.restartNotice": "此升級期間 Scryer 將重新啟動。",
  "appUpgrade.uacNotice": "Windows 將顯示本地許可權提升提示。",
  "appUpgrade.startFailed": "無法開始升級。",
  "appUpgrade.targetChanged": "可用的更新已變更。請檢查後再試一次。",
  "appUpgrade.loading": "正在載入升級狀態…",
  "appUpgrade.currentVersion": "當前版本",
  "appUpgrade.availableVersion": "可用版本",
  "appUpgrade.noUpdate": "沒有可用升級",
  "appUpgrade.installationKind": "安裝型別",
  "appUpgrade.managementOwner": "升級管理者",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "運維人員",
  "appUpgrade.eligibility": "升級資格",
  "appUpgrade.eligibility.eligible": "此安裝可以在應用內升級。",
  "appUpgrade.eligibility.managed_by_docker": "此安裝由 Docker 管理。",
  "appUpgrade.eligibility.managed_by_homebrew": "此安裝由 Homebrew 管理。",
  "appUpgrade.eligibility.managed_by_winget": "此安裝由 winget 管理。",
  "appUpgrade.eligibility.windows_supervised": "此 Windows 安裝由外部管理。",
  "appUpgrade.eligibility.disabled_by_operator": "運維人員已停用應用內升級。",
  "appUpgrade.eligibility.unsupported_layout": "不支援此安裝佈局。",
  "appUpgrade.eligibility.install_dir_not_writable": "安裝目錄不可寫。",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS 正在從臨時副本執行 Scryer。請將 Scryer 移動到應用程式資料夾後再開啟。",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer 正在從只讀卷執行。請將 Scryer 拖到應用程式資料夾後再開啟。",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "此應用不是由 Scryer 應用啟動的，因此升級後無法重新啟動。",
  "appUpgrade.eligibility.unknown": "無法獲取升級資格。",
  "appUpgrade.rebootRequired": "請重新啟動 Windows 以完成此次升級。",
  "appUpgrade.activeRun": "正在升級",
  "appUpgrade.latestRun": "最近的升級",
  "appUpgrade.runStatusLabel": "狀態：{{status}}",
  "appUpgrade.runStatus.queued": "排隊中",
  "appUpgrade.runStatus.discovering": "正在準備",
  "appUpgrade.runStatus.running": "正在執行",
  "appUpgrade.runStatus.completed": "已完成",
  "appUpgrade.runStatus.warning": "已完成但有警告",
  "appUpgrade.runStatus.failed": "失敗",
  "appUpgrade.phase.checking": "正在檢查",
  "appUpgrade.phase.downloading": "正在下載",
  "appUpgrade.phase.verifying": "正在驗證",
  "appUpgrade.phase.staging": "正在準備",
  "appUpgrade.phase.applying": "正在應用",
  "appUpgrade.phase.awaiting_elevation": "正在等待許可權提升",
  "appUpgrade.phase.restarting": "正在重新啟動",
  "appUpgrade.phase.reboot_required": "需要重新啟動",
  "appUpgrade.phase.unknown": "正在處理",
  "appUpgrade.downloadProgress": "已下載 {{downloaded}} / {{total}}",
  "appUpgrade.downloadedBytes": "已下載 {{downloaded}}",
  "appUpgrade.operatorGuidance": "由運維人員管理的升級",
  "appUpgrade.guidance.winget": "請在提升許可權的終端中執行此命令。",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker": "拉取新映象，並使用您的部署配置重新建立容器。",
  "appUpgrade.guidance.homebrew": "請在終端中執行此命令。",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled": "應用內升級已被環境變數停用。",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other": "請使用此安裝的運維人員提供的升級方法。",
  "appUpgrade.installationKind.portable": "便攜版",
  "appUpgrade.installationKind.directMsi": "直接 MSI",
  "appUpgrade.installationKind.macosAppBundle": "macOS 應用",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "受管理的 Windows",
  "appUpgrade.installationKind.disabled": "已停用",
  "appUpgrade.installationKind.unsupported": "不受支援",
  "appUpgrade.success": "已升級到 {{version}}",
  "appUpgrade.failed": "升級失敗。",
  "settings.lifecycleRules": "生命週期規則",
  "nav.rules": "規則",
  "settings.rulesScoring": "評分規則",
  "settings.lifecycleNavRules": "規則",
  "settings.lifecycleNavTry": "試執行規則",
  "settings.lifecycleNavHistory": "歷史",
  "settings.lifecycleRuleAction": "操作",
  "settings.lifecycleActionSequence": "動作順序",
  "settings.lifecycleSequenceHistoryWaiting": "正在等待較早的步驟",
  "settings.lifecycleSequenceHistorySearchRequested": "已請求搜尋",
  "settings.lifecycleSequenceHistorySearchAccepted": "已接受",
  "settings.lifecycleSequenceHistoryJob": "任務 {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "取消監控",
  "settings.lifecycleSequenceStepDeleteFiles": "刪除檔案",
  "settings.lifecycleSequenceStepChangeQualityProfile": "變更品質設定檔",
  "settings.lifecycleSequenceStepSearch": "搜尋",
  "settings.lifecycleSequenceStepAddTags": "新增標籤",
  "settings.lifecycleSequenceStepRemoveTags": "移除標籤",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles": "刪除作品與檔案",
  "settings.lifecycleRuleGraceDays": "寬限天數",
  "settings.lifecycleRuleGraceDaysHelp":
    "規則首次匹配後、操作執行前的天數（目前不會執行任何操作）。",
  "settings.lifecycleRuleLibraries": "媒體庫範圍",
  "settings.lifecycleRuleLibrariesHelp":
    "不勾選任何媒體庫時，規則將作用於整個收藏。",
  "settings.lifecycleRuleLibrariesAll": "所有媒體庫",
  "settings.lifecycleRuleCreate": "建立生命週期規則",
  "settings.lifecycleRuleUpdate": "更新生命週期規則",
  "settings.lifecycleRuleCopy": "複製為新規則",
  "settings.lifecycleRuleCreateNew": "新建生命週期規則",
  "settings.lifecycleRuleValidationRequired":
    "名稱、匹配器原始碼和操作為必填項。",
  "settings.lifecycleRuleConfirmDiscardTitle": "放棄未儲存的更改？",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "生命週期規則編輯器中有未儲存的更改，將會丟失。",
  "settings.lifecycleRuleDeleting": "刪除生命週期規則 {{name}}？",
  "settings.noLifecycleRulesFound": "暫無生命週期規則。",
  "settings.lifecycleActionDoNothing": "不執行任何操作",
  "settings.lifecycleActionUnmonitorScopeKeepFiles": "取消監控該範圍，保留檔案",
  "settings.lifecycleActionDeleteTitleAndFiles": "刪除該標題及其檔案",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "取消監控該標題，刪除全部檔案",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "取消監控該單集，刪除現有檔案",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "取消監控該範圍，刪除其檔案",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "取消監控該季，刪除其檔案，若單集為空則刪除該單集",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "取消監控該季，若單集為空則取消監控該單集",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "更改品質配置，若發生變化則執行搜尋",
  "settings.lifecyclePreviewTitle": "預覽",
  "settings.lifecyclePreviewSubtitle":
    "針對真實標題執行匹配器。預覽為只讀：僅報告哪些內容會匹配，不做任何更改。",
  "settings.lifecyclePreviewLibrary": "媒體庫",
  "settings.lifecyclePreviewLibraryPlaceholder": "選擇媒體庫",
  "settings.lifecyclePreviewLimit": "標題數",
  "settings.lifecyclePreviewLimitHelp": "每次執行最多 {{max}} 個標題。",
  "settings.lifecyclePreviewRun": "執行預覽",
  "settings.lifecyclePreviewRunning": "正在執行預覽...",
  "settings.lifecyclePreviewNoTitles": "沒有評估任何標題。",
  "settings.lifecyclePreviewColOutcome": "結果",
  "settings.lifecyclePreviewColReasons": "原因程式碼",
  "settings.lifecyclePreviewOutcomeMatch": "匹配",
  "settings.lifecyclePreviewOutcomeNoMatch": "不匹配",
  "settings.lifecyclePreviewOutcomeUnknown": "未知",
  "settings.lifecyclePreviewOutcomeError": "錯誤",
  "settings.lifecyclePreviewMeta": "評估時間 {{time}} · 匹配器 {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "規則",
  "settings.lifecyclePreviewRuleSelectPlaceholder": "選擇已儲存的規則",
  "settings.lifecycleRuleUpdated": "生命週期規則已更新。",
  "settings.lifecycleRuleCreated": "生命週期規則已建立，並以停用狀態儲存。",
  "settings.lifecycleRuleDeleted": "生命週期規則 {{name}} 已刪除。",
  "settings.lifecycleArmDestructiveLoading": "正在統計該規則已持有的候選項…",
  "settings.lifecycleArmDestructiveCount": "有 {{count}} 個候選項可能被處理。",
  "settings.lifecycleArmDestructiveNoCandidates":
    "該規則目前沒有可被處理的候選項。",
  "settings.lifecycleArmDestructiveCountChanged":
    "你閱讀期間數量發生了變化：該規則現在持有 {{count}} 個。請核對數字並再次確認。",
  "settings.lifecycleArmDestructiveAcknowledge":
    "我明白該規則可能刪除 {{count}} 個標題的檔案。",
  "settings.lifecycleCandidatesFilterRule": "規則",
  "settings.lifecycleCandidatesFilterState": "狀態",
  "settings.lifecycleCandidatesFilterLibrary": "媒體庫",
  "settings.lifecycleCandidatesAllRules": "全部規則",
  "settings.lifecycleCandidatesAllStates": "全部狀態",
  "settings.lifecycleCandidatesAllLibraries": "全部媒體庫",
  "settings.lifecycleCandidatesColRule": "規則",
  "settings.lifecycleCandidatesColState": "狀態",
  "settings.lifecycleCandidatesColFirstMatched": "首次匹配",
  "settings.lifecycleCandidatesColDue": "到期",
  "settings.lifecycleCandidatesHeldSince": "自 {{time}} 起掛起",
  "settings.lifecycleCandidatesEmpty": "沒有符合這些篩選條件的候選項。",
  "settings.lifecycleCandidateExclude": "排除此標題",
  "settings.lifecycleCandidateStateObserving": "觀察中",
  "settings.lifecycleCandidateStatePendingAction": "待執行",
  "settings.lifecycleCandidateStateDue": "已到期",
  "settings.lifecycleCandidateStateExecuting": "執行中",
  "settings.lifecycleCandidateStateSucceeded": "成功",
  "settings.lifecycleCandidateStateFailed": "失敗",
  "settings.lifecycleCandidateStateCanceled": "已取消",
  "settings.lifecycleCandidateStateExcluded": "已排除",
  "settings.lifecycleCandidateStateBlocked": "已阻止",
  "settings.lifecycleCountdownDueNow": "現已到期",
  "settings.lifecycleCountdownInMinutes": "{{count}} 分鐘後",
  "settings.lifecycleCountdownInHours": "{{count}} 小時後",
  "settings.lifecycleCountdownInDays": "{{count}} 天后",
  "settings.lifecycleCountdownOverdueMinutes": "已逾期 {{count}} 分鐘",
  "settings.lifecycleCountdownOverdueHours": "已逾期 {{count}} 小時",
  "settings.lifecycleCountdownOverdueDays": "已逾期 {{count}} 天",
  "settings.lifecycleRunScope": "範圍",
  "settings.lifecycleRunScopeAll": "全部規則",
  "settings.lifecycleRunEvaluationNow": "立即評估",
  "settings.lifecycleRunEvaluationRunning": "評估中…",
  "settings.lifecycleRunActionsNow": "立即執行動作",
  "settings.lifecycleRunActionsRunning": "正在執行動作…",
  "settings.lifecycleRunActionsNeedsRule":
    "請在上方選擇一條規則以立即執行其動作。",
  "settings.lifecycleSequenceObserveOnly": "僅試執行",
  "settings.lifecycleRuleScheduleHelp":
    "每條規則依自己的排程執行。每次執行會評估規則，然後套用寬限期已結束的候選項目。變更排程會保留規則的狀態。每日、每週與 cron 時間使用伺服器的當地時間。",
  "settings.lifecycleRuleScheduleManualHelp":
    "此規則不會自行執行。請從「執行與紀錄」啟動。",
  "settings.lifecycleRuleState": "狀態",
  "settings.lifecycleRuleStateHelp":
    "停用的規則永遠不會被評估。試執行會記錄候選項目但不採取動作。啟用的規則會在各寬限期結束後對候選項目採取動作。",
  "settings.lifecycleRuleStateUpdated": "已更新 {{name}}。",
  "settings.lifecycleRuleStateDisabled": "停用",
  "settings.lifecycleRuleStateDisabledHelp": "永不評估。",
  "settings.lifecycleRuleStateDryRun": "試執行",
  "settings.lifecycleRuleStateDryRunHelp": "記錄候選項目；不採取動作。",
  "settings.lifecycleRuleStateEnabled": "啟用",
  "settings.lifecycleRuleStateEnabledHelp":
    "在候選項目的寬限期結束時採取動作。",
  "settings.lifecycleRuleEditedSinceEnabled":
    "啟用後已編輯。請檢查候選項目並再次啟用。",
  "settings.lifecycleRuleSystemOwned": "內建",
  "settings.lifecycleSwitchEnabled": "生命週期",
  "settings.lifecycleRuleView": "檢視",
  "settings.lifecycleRuleViewTitle": "檢視內建規則",
  "settings.lifecycleRuleSystemOwnedNote":
    "此規則隨 Scryer 提供，無法編輯。請在規則清單中變更其狀態。",
  "settings.lifecycleSwitchEnabledHelp":
    "在此執行個體上評估規則並顯示其候選項目。",
  "settings.lifecycleSwitchActionsPaused": "暫停所有動作",
  "settings.lifecycleSwitchActionsPausedHelp":
    "暫停期間，啟用的規則仍會記錄候選項目，但不會取消監控、變更或刪除任何東西。",
  "settings.lifecycleSwitchesLocked":
    "讀取生命週期開關需要系統設定權限。請向管理員詢問生命週期規則是否開啟，以及動作是否已暫停。",
  "settings.lifecycleSwitchesUpdated": "生命週期設定已更新。",
  "settings.lifecycleUnpauseConfirmTitle": "要恢復生命週期動作嗎？",
  "settings.lifecycleUnpauseConfirmBody":
    "啟用的規則會在各寬限期結束時對候選項目採取動作，包括會刪除檔案的規則。",
  "settings.lifecycleUnpauseConfirmAction": "恢復動作",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "此執行個體未開啟生命週期規則，因此不顯示候選項目。",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "所有規則都已停用，因此沒有任何評估。請先將一條規則設為試執行。",
  "settings.lifecycleArmDestructiveIntro":
    "{{name}} 會刪除檔案。啟用後，除非動作已暫停，它會在各寬限期結束時對下方的候選項目採取動作。",
  "settings.lifecycleArmDestructiveTitle": "要啟用會刪除檔案的規則嗎？",
  "settings.lifecycleArmDestructiveConfirm": "啟用",
  "settings.lifecycleCandidatesTitle": "即將移除",
  "settings.lifecycleCandidatesSubtitle":
    "規則已符合的作品，最早到期的排在最前。這裡的項目都尚未被處理。",
  "settings.lifecycleRuleTemplate": "範本",
  "settings.lifecycleRuleTemplatePlaceholder": "從範本開始",
  "settings.refLifecycleFactsListsAddedByList":
    "主體是否由清單而非人員加入媒體庫",
  "settings.refLifecycleFactsListsOnEnabledList":
    "是否仍有任何已啟用的清單（公開或個人）列有此主體",
  "settings.refLifecycleFactsListsNames": "仍列有此主體的已啟用公開清單名稱",
  "settings.refLifecycleFactsListsLeftAll":
    "曾列有此主體的每個清單是否都已將其移除",
  "settings.refLifecycleFactsListsLeftAt": "最後一個清單移除此主體的時間",
  "settings.refLifecycleFactsListsLastListName": "此主體最近離開的公開清單",
  "settings.refLifecycleFactsListsEnabledIds":
    "仍列有此主體的已啟用清單（公開或個人）識別碼",
  "settings.refLifecycleFactsListsPublicCount": "仍列有此主體的公開清單數量",
  "settings.refLifecycleFactsListsPersonalCount": "仍列有此主體的個人清單數量",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "仍持有此主體的清單首次列出它的時間",
  "settings.refLifecycleFactsListsLastSeenAt":
    "仍持有此主體的清單最後一次列出它的時間",
  "settings.refLifecycleFactsListsDaysOnList":
    "自仍持有此主體的清單首次列出它以來的完整天數",
  "settings.refLifecycleFactsListsBestRank":
    "仍持有此主體的清單給它的最佳（最低）排名",
  "settings.refLifecycleFactsListsOnLeave":
    "持有此主體的已啟用清單在移除它時會做什麼",
  "settings.refLifecycleFactsListsLeftHandled":
    "每次離開清單是否都已套用其離開時的動作",
  "settings.refLifecycleFactsListsMembershipStates":
    "此主體在仍持有它的清單上的狀態",
  "settings.refLifecycleFactsRequestOrigin": "建立此作品的請求來自何處",
  "settings.refLifecycleFactsRequestListName": "請求此作品的公開清單",
  "settings.refLifecycleFactsListsAddedByListValue":
    "清單同步建立此作品時為真；無法讀取清單儲存區時為未知，原因為 list_store_unreadable",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "至少有一個已啟用的清單持有此主體時為真",
  "settings.refLifecycleFactsListsNamesValue":
    "僅公開清單名稱，已排序；成員的個人清單從不顯示名稱",
  "settings.refLifecycleFactsListsLeftAllValue":
    "列過此主體的每個清單都已將其移除時為真；仍有清單持有它，或從未有清單列過它時為假",
  "settings.refLifecycleFactsListsLeftAtValue":
    "RFC3339 時間戳記；仍有清單持有此主體時不存在，原因為 not_left_every_list",
  "settings.refLifecycleFactsListsLastListNameValue":
    "該公開清單的名稱；此主體從未離開公開清單時不存在，原因為 no_public_list_left",
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "清單識別碼，已排序；絕不是清單名稱",
  "settings.refLifecycleFactsListsPublicCountValue":
    "公開清單數量，包括已啟用或已暫停",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "個人清單數量，包括已啟用或已暫停",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "RFC3339 時間戳記；沒有清單持有此主體時不存在，原因為 not_on_a_list",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "RFC3339 時間戳記；沒有清單持有此主體時不存在，原因為 not_on_a_list",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "到評估時間的完整天數；沒有清單持有此主體時不存在，原因為 not_on_a_list",
  "settings.refLifecycleFactsListsBestRankValue":
    "排名數字；持有此主體的清單都未排名時不存在，原因為 no_list_rank",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "已排序的值，取自 keep、log、unmonitor 與 tag",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "每次離開都已處理時為真；沒有清單移除過此主體時不存在，原因為 no_list_left",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "已排序的狀態，例如 in_library、added、requested 或 held",
  "settings.refLifecycleFactsRequestOriginValue":
    "manual、public_list 或 personal_list 之一；沒有請求建立此作品時不存在，原因為 title_not_requested",
  "settings.refLifecycleFactsRequestListNameValue":
    "該公開清單的名稱；手動請求與個人清單請求時不存在，原因為 no_public_request_list，因為個人清單從不顯示名稱",
  "settings.lifecycleTemplateLeftEveryListTitle": "已離開所有清單",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "所有清單（公開或個人）都已移除的作品，在每次離開都已處理且最後一次離開超過 30 天後。範圍內的項目會取消監控，檔案保留原位。",
  "settings.lifecycleTemplateListAddedUnwatchedTitle": "由清單加入且從未觀看",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "為清單在 90 天前加入且無人播放過的作品加上 needs-review 標籤。只要觀看資訊不完整就暫緩。不會刪除任何東西。",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "請求者看到 80% 時監控下一季",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "當請求者看完上一季已播出集數的 80%（例如 10 集中的第 8 集）時，監控下一季，這也會搜尋該季。這會在請求者開始播放該集後約 15 分鐘內發生。只需請求第一季，之後每一季會隨觀看進度跟進。請求者已看完的季不受影響。觀看資訊不完整時會保留。不會刪除任何內容。",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle": "Pulsarr：試播集滾動",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "適用於以「試播集」監控類型新增的節目。只要有觀看者開始播放試播集，第 1 季其餘集數就會被監控；之後當有觀看者看到前一季倒數第二集時，就會監控下一季。監控季也會搜尋該季。這會在該集開始播放後約 15 分鐘內發生。已有人看完的季不受影響。觀看資訊不完整時會保留。不會刪除任何內容。",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr：第一季滾動",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "適用於以「第一季」監控類型新增的節目。當有觀看者看到前一季倒數第二集時，就會監控下一季，這也會搜尋該季。這會在該集開始播放後約 15 分鐘內發生。已完整監控或已有人看完的季不受影響。觀看資訊不完整時會保留。不會刪除任何內容。",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr：每季首集滾動",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "適用於以「每季第一集」監控類型新增的節目。只要有觀看者開始播放某季的第一集，該季其餘集數就會被監控，這也會搜尋該季。這會在該集開始播放後約 15 分鐘內發生。已有人看完的季不受影響。觀看資訊不完整時會保留。不會刪除任何內容。",
  "settings.lifecycleRunActionsHeldHelp":
    "立即執行動作會先評估規則，與每次排程執行相同，因此會重新檢視被暫緩的作品。評估新加入且已到期的作品（例如沒有寬限期的規則）會在同一次執行中處理，包括刪除。",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "請選擇要執行動作的規則。規則只會為自己執行動作，因此立即執行需要指定一條規則。",
  "settings.lifecycleRunStarted": "執行已啟動。",
  "settings.lifecycleRunNotStarted": "未啟動任何內容：{{message}}",
  "settings.lifecycleEvaluationRunsTitle": "評估執行",
  "settings.lifecycleEvaluationRunsEmpty": "尚未記錄任何評估執行。",
  "settings.lifecycleActionRunsTitle": "動作執行",
  "settings.lifecycleActionRunsEmpty": "尚未記錄任何動作執行。",
  "settings.lifecycleRunColStarted": "開始時間",
  "settings.lifecycleRunColStatus": "狀態",
  "settings.lifecycleRunColCounts": "計數",
  "settings.lifecycleRunColDuration": "耗時",
  "settings.lifecycleRunCounts":
    "已評估 {{evaluated}} · 匹配 {{matched}} · 未匹配 {{noMatch}} · 未知 {{unknown}} · 錯誤 {{errors}}",
  "settings.lifecycleRunDuration": "{{seconds}} 秒",
  "settings.lifecycleRunRevision": "修訂 {{revision}}",
  "settings.lifecycleRunStatusRunning": "執行中",
  "settings.lifecycleRunStatusSucceeded": "成功",
  "settings.lifecycleRunStatusFailed": "失敗",
  "settings.lifecycleRunStatusHeld": "已掛起",
  "settings.lifecycleRunStatusAlreadySatisfied": "已滿足",
  "settings.lifecycleRunStatusSkipped": "已跳過",
  "settings.lifecycleActionRunColAttempt": "嘗試次數",
  "settings.lifecycleExclusionsTitle": "排除項",
  "settings.lifecycleExclusionsSubtitle":
    "生命週期規則絕不能處理的標題。全域性排除對所有規則生效。",
  "settings.lifecycleExclusionsEmpty": "沒有排除項。",
  "settings.lifecycleExclusionColScope": "範圍",
  "settings.lifecycleExclusionColReason": "原因",
  "settings.lifecycleExclusionColCreated": "新增時間",
  "settings.lifecycleExclusionScopeGlobal": "全部規則",
  "settings.lifecycleExclusionRemove": "移除排除",
  "settings.lifecycleExclusionRemoved": "已移除 {{title}} 的排除。",
  "settings.lifecycleExclusionRemoving": "要移除 {{title}} 的排除嗎？",
  "settings.lifecycleExcludeTitle": "從生命週期規則中排除",
  "settings.lifecycleExcludeBody":
    "{{title}} 將從下一次評估起被排除，其候選項會轉為已排除。",
  "settings.lifecycleExcludeScope": "範圍",
  "settings.lifecycleExcludeScopeGlobal": "全部規則",
  "settings.lifecycleExcludeReason": "原因",
  "settings.lifecycleExcludeReasonPlaceholder": "排除此標題的原因（可選）",
  "settings.lifecycleExcludeConfirm": "排除",
  "settings.lifecycleExcluded": "已將 {{title}} 從生命週期規則中排除。",
  "settings.refLifecycleTitle": "生命週期輸入參考",
  "settings.refLifecycleIntro":
    "每條生命週期規則每個主體會收到一個 input 物件：input.subject 識別正在評估的項目，input.library 指出其所屬媒體庫，input.facts 帶有事實快照，而評估外層環境則位於 input 本身。事實是普通的值，若沒有可回報的內容，該索引鍵就會直接缺失 — 因此請寫 input.facts.monitored，而非狀態檢查。若規則讀取了 Scryer 無法為該主體觀察到的事實，Scryer 會為您暫緩該主體；您永遠不需要自行編寫該保護機制。",
  "settings.refLifecycleOutputTitle": "規則輸出",
  "settings.refLifecycleOutputIntro":
    "規則透過定義操作，以及選用的 unknown 與 reasons，說明要做什麼。只要至少一項操作對某對象成立，該對象即為符合。若決策不完全符合此結構，將直接拒絕而非強制轉換型別。",
  "settings.refLifecycleOutputUnknown":
    "unknown — 布林值。當規則本身資訊不足無法決策時進行設定；unknown 永遠優先於 match。Scryer 無法觀察到的事實已為您自動處理，因此這僅用於您自己的判斷。",
  "settings.refLifecycleOutputReasons":
    "reasons — 由最多 32 個簡短機器代碼組成的清單或集合，每個最多 120 個字元，用於說明決策。它們會儲存在候選項目上並顯示在預覽中。",
  "settings.refLifecycleOutputNoPackage":
    "請勿撰寫 package 或 import 行。Scryer 在儲存規則時會自動新增這兩者，並在載入編輯器時將其去除。",
  "settings.refLifecycleSectionInput": "— 評估外層封裝",
  "settings.refLifecycleInputSchemaVersion":
    "此規則所依據撰寫的生命週期輸入文件版本",
  "settings.refLifecycleInputEvaluationTime":
    "每次執行擷取一次的 RFC3339 時間戳記，讓每個主體與相同的時鐘進行比較。請將其用於日期計算 — 雖然存在 time.now_ns()，但它會讓同一主體在重試時產生不同決策。",
  "settings.refLifecycleSectionSubject": "— 評估中的作品、季或單集",
  "settings.lifecycleFileSummary": "{{count}} 個檔案 · {{size}}",
  "settings.lifecycleTestTitle": "測試主體",
  "settings.lifecyclePreviewExcluded": "排除的主體",
  "settings.lifecyclePreviewEstimatedDue": "若現在符合條件：{{time}}",
  "settings.lifecyclePreviewDue": "寬限截止時間：{{time}}",
  "settings.lifecyclePreviewSubject": "測試主體",
  "settings.lifecyclePreviewSample": "媒體庫範例",
  "settings.lifecycleFileDeleted": "已刪除",
  "settings.lifecycleFilePending": "等待中",
  "settings.lifecycleFileColPath": "檔案",
  "settings.lifecycleFileResults": "檔案結果",
  "settings.lifecycleFileProgress":
    "已刪除 {{completed}} 個 · 剩餘 {{remaining}} 個",
  "settings.refLifecycleSubjectId": "所選範圍的 Scryer 作品、合集或單集識別碼",
  "settings.refLifecycleCollectionId":
    "季與單集主體所屬的季度合集 ID（若已知）",
  "settings.refLifecycleSubjectKind":
    "評估中的細微程度：title（作品）、season（季）或 episode（單集）",
  "settings.refLifecycleSubjectTitleId": "主體所屬作品的 Scryer 識別碼",
  "settings.refLifecycleSubjectSeasonNumber":
    "季與單集主體的季度編號（若已知）",
  "settings.refLifecycleSubjectEpisodeId": "單集識別碼；僅存在於單集主體",
  "settings.refLifecycleSubjectFacet":
    "作品的媒體面向（movie 電影、series 影集、anime 動漫）",
  "settings.refLifecycleSubjectName": "作品、季或單集的顯示標籤",
  "settings.refLifecycleSubjectYear": "作品的發行年份（若已知）",
  "settings.refLifecycleSectionLibrary": "— 主體所屬的媒體庫",
  "settings.refLifecycleLibraryId": "容納該主體的媒體庫識別碼",
  "settings.refLifecycleLibraryName": "該媒體庫的顯示名稱",
  "settings.refLifecycleSectionQualityProfile": "— 本次評估針對的品質設定檔",
  "settings.refLifecycleQualityProfileId": "品質設定檔的 ID（如已知）",
  "settings.refLifecycleQualityProfileName": "品質設定檔的名稱（如已知）",
  "settings.refLifecycleQualityProfileMain": "是否為該作品的主品質設定檔",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" 根據所有檔案決定整個作品的操作；"quality_profile" 僅針對此設定檔的檔案決定檔案、搜尋、品質設定檔和字幕操作',
  "settings.refLifecycleSectionSeason": "季（僅限季動作）",
  "settings.refLifecycleSeasonId": "正在判斷的季 ID。",
  "settings.refLifecycleSeasonFacts":
    "季本身的事實，由季動作（例如 delete_season_files）讀取。",
  "settings.refLifecycleSeasonObservations": "季事實的觀察封套。",
  "settings.refLifecycleSectionEpisode": "集數（僅限集數動作）",
  "settings.refLifecycleEpisodeId": "正在判斷的集 ID。",
  "settings.refLifecycleEpisodeNumber": "集數在該季內的編號（若已知）。",
  "settings.refLifecycleEpisodeFacts":
    "集數本身的事實，由集數動作（例如 delete_episode_files）讀取。",
  "settings.refLifecycleEpisodeObservations": "集數事實的觀察封套。",
  "settings.refLifecycleFactsStorageRoots":
    "主體檔案所在的每個已設定根目錄各一項，連同該根目錄的可用空間。任何一個根目錄無法讀取時為未知。",
  "settings.refLifecycleSectionStorageRoots": "儲存空間根目錄",
  "settings.refLifecycleStorageRootId": "已設定根目錄的 ID。",
  "settings.refLifecycleStorageRootPath": "已設定根目錄的路徑。",
  "settings.refLifecycleStorageRootAvailableBytes":
    "根目錄所在磁碟區的可用位元組。",
  "settings.refLifecycleStorageRootTotalBytes": "根目錄所在磁碟區的總位元組。",
  "settings.refLifecycleStorageRootAvailablePercent":
    "根目錄所在磁碟區的可用空間佔總量的百分比。",
  "settings.refLifecycleFactsStorageRootsValue":
    "主體檔案所在的根目錄（若已知）。",
  "settings.refLifecycleSectionFacts":
    "— 事實快照；每個事實為純值，當事實不存在或無法觀察到時，該欄位會缺失",
  "settings.refLifecycleFactsMonitored": "該主體是否受到監控",
  "settings.refLifecycleFactsTags":
    "繼承自主作品的使用者自訂標籤（小寫），來自管理員在「設定」中維護的標籤註冊表；排除保留的 scryer: 設定項目",
  "settings.refLifecycleFactsQualityProfileId": "繼承自主作品的品質設定檔",
  "settings.refLifecycleFactsAddedAt": "主體加入媒體庫的時間",
  "settings.refLifecycleFactsAddedByUserId":
    "新增該主體的使用者；若由掃描或探索建立則缺失",
  "settings.refLifecycleFactsAddedByUsername": "新增該主體的使用者名稱",
  "settings.refLifecycleFactsRequested": "媒體請求是否建立了該主體",
  "settings.refLifecycleFactsRequestedByUserIds":
    "請求該主體的使用者：提交者加上任何其他請求者",
  "settings.refLifecycleFactsRequestedByUsernames": "這些請求者的使用者名稱",
  "settings.refLifecycleFactsRequestedAt": "作品首次被請求的時間",
  "settings.refLifecycleFactsFirstImportedAt": "主體首次匯入檔案的時間",
  "settings.refLifecycleFactsLastUpgradedAt":
    "主體上次升級的時間。目前尚未收集，因此一律為 unknown。",
  "settings.refLifecycleFactsHasFile": "主體在硬碟上是否至少有一個檔案",
  "settings.refLifecycleFactsFileCount": "主體在硬碟上有多少個檔案",
  "settings.refLifecycleFactsTotalFileSizeBytes": "主體檔案在硬碟上的總大小",
  "settings.refLifecycleFactsFiles": "主體的檔案，包含各檔案媒體詳細資訊",
  "settings.refLifecycleFactsEpisodeCount": "主體涵蓋多少單集",
  "settings.refLifecycleFactsEpisodeFileCount": "這些單集中有多少個具備檔案",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "這些單集中有多少個受到監控",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "這些集數中，因填充集或回顧集政策略過而未監控的集數",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "單集在其節目中按播出日期的排名",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "依最新符合資格的已下載單集排名的季度順序",
  "settings.refLifecycleFactsActiveDownloads":
    "主體是否有正在進行中的下載。目前尚未收集，因此一律為 unknown。",
  "settings.refLifecycleFactsWatchedByUserIds":
    "觀看過此主體的使用者。對於一季或整部影集，僅計入看過其中每一集已播出單集的使用者，包括檔案遺失的單集。未來單集已排除；未確定的播出日期或不完整的信號為 unknown。沒有已播出單集的季或影集永遠不會算作完成。",
  "settings.refLifecycleFactsLastWatchedAt": "任何使用者上次播放該主體的時間",
  "settings.refLifecycleFactsWatchedByUsernames": "觀看過該對象的使用者名稱",
  "settings.refLifecycleFactsWatchedByUsers":
    "觀看過該對象的每位使用者，及其最近一次播放與播放次數",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "主體的請求者中是否至少有一人播放過它",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "主體的請求者是否每個人都播放過它",
  "settings.refLifecycleFactsRequestLeaseState":
    "主體請求租約的聚合狀態：none、dormant、active 或 expired",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "主體最後一筆有效租約到期的時間",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "仍鎖定該主體的請求租約數量",
  "settings.refLifecycleObsStatus":
    "known、absent 或 unknown。absent 表示來源已回應且無值；unknown 表示 Scryer 無法查明。在讀取 value 之前請先測試此項 — unknown 事實絕不會強制轉型為 false、0 或空字串。",
  "settings.refLifecycleSectionObservations":
    "— 作為完整封裝的相同事實，適用於需要區分 absent 與 unknown 或讀取原因的規則。在此讀取事實會使該事實退出自動暫緩：您必須為三值邏輯的結果承擔責任。",
  "settings.refLifecycleSectionObsFiles":
    "— input.observations.files.value 中每個檔案對應一項",
  "settings.refLifecycleObsObservedAt": "觀察到該值的時間（若來源有記錄時間）",
  "settings.refLifecycleObsReason":
    "穩定的機器代碼，說明事實為何為 unknown，或為何 absent 事實沒有值",
  "settings.refLifecycleFactsMonitoredValue": "主體受到監控時為 true",
  "settings.refLifecycleFactsTagsValue":
    "來自管理員標籤註冊表的小寫使用者自訂標籤名稱；絕非保留的 scryer: 設定項目",
  "settings.refLifecycleFactsQualityProfileIdValue": "指派的品質設定檔識別碼",
  "settings.refLifecycleFactsAddedAtValue": "主體加入時的 RFC3339 時間戳記",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "新增該主體的使用者識別碼；無人新增時原因為 title_added_by_system",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "該使用者的使用者名稱；若帳號已不存在則為 unknown，原因為 user_not_found",
  "settings.refLifecycleFactsRequestedValue":
    "至少有一個媒體請求建立了該主體時為 true；否則為確認的 false",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "去除重複後的請求者識別碼；若主體未被請求則為空清單",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "請求者使用者名稱；若其中任何帳號已不存在則為 unknown，原因為 user_not_found",
  "settings.refLifecycleFactsRequestedAtValue":
    "建立此作品的最早請求的 RFC 3339 時間；若沒有請求建立它，則為 absent，原因為 title_not_requested",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "首次匯入時的 RFC3339 時間戳記",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "一律為 unknown，原因為 not_yet_collected：Scryer 目前尚未記錄升級，因此讀取此值的規則會被暫緩",
  "settings.refLifecycleFactsHasFileValue": "硬碟上至少有一個檔案時為 true",
  "settings.refLifecycleFactsFileCountValue": "硬碟上的檔案數量",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "這些檔案的總大小（位元組）",
  "settings.refLifecycleFactsFilesValue":
    "每個檔案對應一項；請參閱下方的 input.observations.files.value[]",
  "settings.refLifecycleFactsEpisodeCountValue": "範圍內的單集數量",
  "settings.refLifecycleFactsEpisodeFileCountValue": "這些單集中具有檔案的數量",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "這些單集中受到監控的數量",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "這些集數中被填充集或回顧集政策保留為未監控的數量；非動漫作品永遠為 0",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "第 1 名是最新符合資格已下載且已播出的非特別篇單集。播出日期相同時依季與單集編號排序，然後使用穩定 ID。",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "第 1 名是具有最新符合資格已下載且已播出非特別篇單集的季度。受保護的檔案仍佔據排名。",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "一律為 unknown，原因為 not_yet_collected：目前尚未讀取下載狀態，因此讀取此值的規則會被暫緩",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "播放過它的所有人的識別碼，已排序並去重；空清單表示無人播放。對於季或影集，一個人必須看過其中每一集已播出的單集（包括遺失的檔案）才會被計入。未來單集已排除；缺少單集記錄或未確定的播出日期為 unknown。在以下情況下，觀看事實為 unknown：未連線媒體伺服器 (no_media_server_connection)、連線從未乾淨同步 (signal_sync_never_succeeded)、上次乾淨同步已超過 48 小時 (signals_stale)、無人擁有經過驗證的已關聯媒體伺服器帳號 (no_linked_participants)、已有關聯帳號但尚未有同步讀取它們 (participants_not_yet_swept)，以及播放無法歸屬於 Scryer 使用者 (signal_identity_missing)。",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "watched_by_user_ids 的使用者名稱，順序相同；只要這些 id 為 unknown 即為 unknown，若其中任何帳號已不存在則為 unknown，原因為 user_not_found",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "watched_by_user_ids 中每位使用者一筆項目，順序相同，彙整所有觀察到的媒體伺服器；只要 watched_by_usernames 為 unknown 即為 unknown",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "最近一次播放的 RFC3339 時間戳記；若無人播放過則 absent，原因為 never_watched；若有播放沒有記錄時間則 unknown，原因為 play_time_missing",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "至少有一位請求者播放過時為 true；對於沒有已播出單集的季或影集，已知為 false；若無人請求該主體則 absent，原因為 title_not_requested；若請求者沒有關聯的媒體伺服器帳號則 unknown，原因為 requester_not_linked；若請求者的關聯帳號尚未被同步讀取則 unknown，原因為 requester_not_yet_swept",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "每一位請求者皆播放過時為 true；對於沒有已播出單集的季或影集，已知為 false；若無人請求該主體則 absent，原因為 title_not_requested；若請求者沒有關聯的媒體伺服器帳號則 unknown，原因為 requester_not_linked；若請求者的關聯帳號尚未被同步讀取則 unknown，原因為 requester_not_yet_swept",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "從未為主體寫入請求租約時為 none，租約等待首次匯入時為 dormant，租約有效進行中時為 active，且所有租約皆已用盡時為 expired。已釋放或已轉換的租約視為撤回而非耗盡，因此不會使狀態變為 expired。過期是以評估時間為基準，因此租約在視窗關閉的瞬間即被視為過期。",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "有效租約中最新到期時間的 RFC3339 時間戳記；無任何租約保留該主體時為 absent，原因為 no_live_lease",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "仍保留該主體的租約數量，包含處於休眠 (dormant) 狀態的租約",
  "settings.refLifecycleSectionFiles": "— input.facts.files 中每個檔案對應一項",
  "settings.refLifecycleFileSizeBytes": "檔案大小位元組數",
  "settings.refLifecycleFileQuality": "偵測到的檔案品質（例如 2160P、1080P）",
  "settings.refLifecycleFileVideoCodec":
    "檔案的視訊編解碼器（例如 H.265、H.264）",
  "settings.refLifecycleFileIs3d":
    "媒體中繼資料宣告 3D 視訊時為 true。False 表示未偵測到，包含尚未分析的檔案。",
  "settings.refLifecycleFileVideoWidth": "以像素為單位的視訊寬度",
  "settings.refLifecycleFileVideoHeight": "以像素為單位的視訊高度",
  "settings.refLifecycleFactsRuntimeMinutes":
    "中繼資料提供者給出的片長（分鐘）",
  "settings.refLifecycleFactsOriginalLanguage": "作品的原始語言",
  "settings.refLifecycleFactsSeriesStatus":
    "中繼資料提供者給出的影集狀態，例如連載中或已完結",
  "settings.refLifecycleFactsFirstAired": "影集首播日期（YYYY-MM-DD）",
  "settings.refLifecycleFactsNetwork": "播出影集的電視網",
  "settings.refLifecycleFactsStudio": "製作作品的工作室",
  "settings.refLifecycleFactsCountry": "出品國家",
  "settings.refLifecycleFactsPopularity": "中繼資料提供者給出的熱門度分數",
  "settings.refLifecycleFactsReleaseDate": "電影的發行日期（YYYY-MM-DD）",
  "settings.refLifecycleFactsDaysSinceAdded": "主體加入後經過的完整天數",
  "settings.refLifecycleFactsMaxVideoHeight":
    "主體檔案中最高的視訊串流高度（像素）",
  "settings.refLifecycleFactsSeasonCount": "影集的季數，不含特別篇",
  "settings.refLifecycleFactsAiredEpisodeCount": "影集已播出的一般單集數",
  "settings.refLifecycleFactsUnairedEpisodeCount": "影集尚未播出的一般單集數",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "影集已播出、受監控但沒有檔案的單集數",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "有檔案的已播出單集佔已播出單集的百分比",
  "settings.refLifecycleFactsLatestSeasonNumber": "影集最新一季的季號",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "影集最近播出單集的播出日期（YYYY-MM-DD）",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "影集下一個排定單集的播出日期（YYYY-MM-DD）",
  "settings.refLifecycleFactsGenres": "來自作品已儲存中繼資料的類型名稱",
  "settings.refLifecycleFactsRating": "作品已儲存的綜合評分",
  "settings.refLifecycleFactsRatings": "綜合評分背後的每一項外部評分",
  "settings.refLifecycleFactsPlayCountTotal":
    "所有已啟用媒體伺服器上所有帳戶播放主體的次數總和；不指名任何人",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "待看清單中有此作品的使用者",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "待看清單中有此作品的使用者名稱",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "是否有任何使用者的待看清單中有此作品",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "作品的請求者中是否有人的待看清單中有此作品",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Scryer 首次在任何待看清單上看到此作品的時間",
  "settings.refLifecycleFactsWatchlistOrigins":
    "目前待看清單中有此作品的提供者",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "在 Jellyfin 或 Emby 上將主體標為最愛的使用者",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "在 Jellyfin 或 Emby 上將主體標為最愛的使用者名稱",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "是否有任何使用者在 Jellyfin 或 Emby 上將主體標為最愛",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "作品的請求者中是否有人在 Jellyfin 或 Emby 上將主體標為最愛",
  "settings.refLifecycleFactsSeasonProgress":
    "範圍內每季一筆項目，記錄其觀看者的進度，不含特別篇",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "作品的某位請求者已播放或正在播放的最遠集數所在的季",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "作品的某位請求者已播放或正在播放的最遠集數，在其季內的集數",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "請求者已播放該最遠季已播出集數的比例，介於 0 到 100；若該季有無法判斷播出狀態的集數則為 unknown",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "請求者最近播放或正在播放的集數所在的季",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "請求者最近播放或正在播放的集數，在其季內的集數",
  "settings.refLifecycleFactsWatchProgressByUser":
    "範圍內播放過集數的每位已連結使用者一筆項目，記錄其進度",
  "settings.refLifecycleFileAudioCodec": "檔案主要音訊串流的音訊編解碼器",
  "settings.refLifecycleFileAudioChannels": "音訊聲道數",
  "settings.refLifecycleFileAudioBitrateKbps": "音訊位元率（kbps）",
  "settings.refLifecycleFileVideoBitrateKbps": "視訊位元率（kbps）",
  "settings.refLifecycleFileVideoBitDepth": "視訊位元深度",
  "settings.refLifecycleFileVideoHdrFormat":
    "視訊的 HDR 格式，例如 HDR10 或 Dolby Vision",
  "settings.refLifecycleSectionRatings":
    "— input.facts.ratings 中每項外部評分一個項目",
  "settings.refLifecycleSectionObsRatings":
    "— input.observations.ratings.value 中每項外部評分一個項目",
  "settings.refLifecycleSectionWatchedByUsers":
    "— input.facts.watched_by_users 中每位觀看者一筆項目",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— input.observations.watched_by_users.value 中每位觀看者一筆項目",
  "settings.refLifecycleWatcherUserId": "Scryer 使用者的 ID。",
  "settings.refLifecycleWatcherUsername": "Scryer 使用者的使用者名稱",
  "settings.refLifecycleWatcherLastPlayedAt":
    "最近一次播放該對象的時間；若其某次播放沒有時間則為 null",
  "settings.refLifecycleWatcherPlayCount": "播放該對象的次數，跨媒體伺服器加總",
  "settings.refLifecycleSectionSeasonProgress":
    "— input.facts.season_progress 中每季一筆項目",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— input.observations.season_progress.value 中每季一筆項目",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— input.facts.watch_progress_by_user 中每位觀看者一筆項目",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— input.observations.watch_progress_by_user.value 中每位觀看者一筆項目",
  "settings.refLifecycleSeasonProgressSeasonNumber": "季數",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "該季已播出的集數；若其中有無法判斷播出狀態的集數則為 null",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "單一請求者播放過該季已播出集數的最大數量；若無人請求此作品或已播出數為 null 則為 null",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "單一請求者已播放或正在播放的該季最高集數，不論播出日期；若沒有則為 null",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "任何已連結使用者播放過的該季已播出集數；若已播出數為 null 則為 null",
  "settings.refLifecycleWatchProgressUserId": "Scryer 使用者的 ID。",
  "settings.refLifecycleWatchProgressUsername": "Scryer 使用者的使用者名稱",
  "settings.refLifecycleWatchProgressIsRequester": "該使用者是否請求了此作品",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "範圍內該使用者播放過的集數，不論是否已播出",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "該使用者已播放或正在播放的最遠集數所在的季",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "該使用者已播放或正在播放的最遠集數，在其季內的集數",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "該使用者最近一次播放所在的季，包含正在播放的集數；若其某次播放沒有時間則為 null",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "該使用者最近一次播放的集數，包含正在播放的集數；若其某次播放沒有時間則為 null",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "該使用者最近一次播放範圍內集數的時間，或最後一次被看到正在播放的時間；若其某次播放沒有時間則為 null",
  "settings.refLifecycleRatingSource": "評分來源",
  "settings.refLifecycleRatingValue": "來源自身尺度上的評分（來源有提供時）",
  "settings.refLifecycleRatingNormalized":
    "Scryer 共同尺度上的評分，可跨來源比較",
  "settings.refLifecycleRatingVotes": "評分背後的投票數（來源有提供時）",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "片長（分鐘）；中繼資料提供者未給出值時缺失",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "原始語言；中繼資料提供者未給出值時缺失",
  "settings.refLifecycleFactsSeriesStatusValue":
    "提供者給出的原始影集狀態；電影或提供者未給出值時缺失",
  "settings.refLifecycleFactsFirstAiredValue":
    "首播日期（YYYY-MM-DD），是日期而非時間戳記；電影或提供者未給出值時缺失",
  "settings.refLifecycleFactsNetworkValue": "電視網名稱；提供者未給出值時缺失",
  "settings.refLifecycleFactsStudioValue": "工作室名稱；提供者未給出值時缺失",
  "settings.refLifecycleFactsCountryValue": "出品國家；提供者未給出值時缺失",
  "settings.refLifecycleFactsPopularityValue":
    "熱門度分數；提供者未給出值時缺失",
  "settings.refLifecycleFactsReleaseDateValue":
    "發行日期（YYYY-MM-DD）：Scryer 所知該電影最早的發行日期，不限種類與市場。節目或擷取的發行日期中沒有日期時為 absent；在電影沒有日期且尚未擷取其發行日期時為 unknown，原因為 not_yet_collected",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "主體加入後經過的完整天數，依評估時鐘計算",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "檔案中最高視訊串流的高度（像素）；沒有檔案回報時缺失。在作品的每個檔案都完成掃描之前為未知，原因為 not_yet_collected，包括掃描失敗或需要審查的檔案",
  "settings.refLifecycleFactsSeasonCountValue":
    "節目完整集數清單中的季數，不含特別篇，與主體無關；電影則不存在，無法讀取集數儲存時為未知，原因為 episode_store_unreadable，節目尚未儲存任何一般集數時為未知，原因為 episode_list_empty",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "播出日期在評估當天或之前的一般集數；沒有播出日期的集數視為未播出。電影則不存在，無法讀取集數儲存時為未知，原因為 episode_store_unreadable，節目尚未儲存任何一般集數時為未知，原因為 episode_list_empty",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "沒有播出日期或播出日期在評估當天之後的一般集數；電影則不存在，無法讀取集數儲存時為未知，原因為 episode_store_unreadable，節目尚未儲存任何一般集數時為未知，原因為 episode_list_empty",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "已播出、受監控且沒有檔案的一般集數；電影則不存在，無法讀取集數儲存時為未知，原因為 episode_store_unreadable，節目尚未儲存任何一般集數時為未知，原因為 episode_list_empty",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "已播出集數中有檔案的百分比；尚無任何播出時不存在，原因為 no_aired_episode，無法讀取集數儲存時為未知，原因為 episode_store_unreadable，節目尚未儲存任何一般集數時為未知，原因為 episode_list_empty",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "最大的一般季數；電影或沒有季的節目則不存在，無法讀取集數儲存時為未知，原因為 episode_store_unreadable，節目尚未儲存任何一般集數時為未知，原因為 episode_list_empty",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "最近播出的一般集數的播出日期（YYYY-MM-DD）；尚無任何播出時不存在，原因為 no_aired_episode，無法讀取集數儲存時為未知，原因為 episode_store_unreadable，節目尚未儲存任何一般集數時為未知，原因為 episode_list_empty",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "評估當天之後最早的播出日期（YYYY-MM-DD）；沒有排定集數時不存在，原因為 no_scheduled_episode，無法讀取集數儲存時為未知，原因為 episode_store_unreadable，節目尚未儲存任何一般集數時為未知，原因為 episode_list_empty",
  "settings.refLifecycleFactsGenresValue":
    "類型名稱；無法讀取已儲存的中繼資料時以原因 metadata_unreadable 視為未知",
  "settings.refLifecycleFactsRatingValue":
    "綜合評分；沒有來源評分時缺失，無法讀取評分儲存時以原因 metadata_unreadable 視為未知",
  "settings.refLifecycleFactsRatingsValue":
    "每項外部評分一個項目；無法讀取評分儲存時以原因 metadata_unreadable 視為未知",
  "settings.refLifecycleFactsAgeRating": "作品已儲存內容分級中的最低年齡",
  "settings.refLifecycleFactsCertifications":
    "作品已儲存內容分級中的所有分級；請參閱下方的 input.facts.certifications[]",
  "settings.refLifecycleFactsCertificationLabel":
    "美國分級標籤（例如 G、PG、PG-13、R）",
  "settings.refLifecycleFactsCertificationRank":
    "將該標籤轉為數字，最低者在前，讓規則可以比較而非列舉標籤",
  "settings.refLifecycleFactsAwardCount":
    "作品獲得的獎項數，來自其已儲存的中繼資料",
  "settings.refLifecycleFactsAwards":
    "作品獲得的所有獎項；請參閱下方的 input.facts.awards[]",
  "settings.refLifecycleFactsAgeRatingValue":
    "已儲存內容分級給出的最低年齡，以美國分級優先；若沒有任何分級給出年齡則為 absent，原因為 no_age_rating；在作品的中繼資料自 Scryer 開始保存以來尚未儲存，或重新比對之後再次如此時為 unknown，原因為 metadata_not_stored；無法讀取儲存區時為 unknown，原因為 metadata_unreadable",
  "settings.refLifecycleFactsCertificationsValue":
    "每個分級一筆項目；沒有分級時為 absent，原因為 no_certifications；在作品的中繼資料自 Scryer 開始保存以來尚未儲存，或重新比對之後再次如此時為 unknown，原因為 metadata_not_stored；無法讀取儲存區時為 unknown，原因為 metadata_unreadable",
  "settings.refLifecycleFactsCertificationLabelValue":
    "美國分級標籤；沒有時為 absent，原因為 no_us_certification；在作品的中繼資料自 Scryer 開始保存以來尚未儲存，或重新比對之後再次如此時為 unknown，原因為 metadata_not_stored；無法讀取儲存區時為 unknown，原因為 metadata_unreadable",
  "settings.refLifecycleFactsCertificationRankValue":
    "將該標籤轉為數字，最低者在前；沒有美國標籤時為 absent，原因為 no_us_certification，Scryer 未為其排序時原因為 unrankable_certification；在作品的中繼資料自 Scryer 開始保存以來尚未儲存，或重新比對之後再次如此時為 unknown，原因為 metadata_not_stored；無法讀取儲存區時為 unknown，原因為 metadata_unreadable",
  "settings.refLifecycleFactsAwardCountValue":
    "獲獎數量；未獲獎時為已知的零；在作品的中繼資料自 Scryer 開始保存以來尚未儲存，或重新比對之後再次如此時為 unknown，原因為 metadata_not_stored；無法讀取儲存區時為 unknown，原因為 metadata_unreadable",
  "settings.refLifecycleFactsAwardsValue":
    "每個獲得的獎項一筆項目；未獲獎時為已知的空清單；在作品的中繼資料自 Scryer 開始保存以來尚未儲存，或重新比對之後再次如此時為 unknown，原因為 metadata_not_stored；無法讀取儲存區時為 unknown，原因為 metadata_unreadable",
  "settings.refLifecycleSectionCertifications":
    "— input.facts.certifications 中每個分級一筆項目",
  "settings.refLifecycleSectionObsCertifications":
    "— input.observations.certifications.value 中每個分級一筆項目",
  "settings.refLifecycleSectionAwards":
    "— input.facts.awards 中每個獲得的獎項一筆項目",
  "settings.refLifecycleSectionObsAwards":
    "— input.observations.awards.value 中每個獲得的獎項一筆項目",
  "settings.refLifecycleCertCountry": "核發分級的國家",
  "settings.refLifecycleCertValue": "分級本身（例如 PG-13）",
  "settings.refLifecycleCertSource": "分級的來源",
  "settings.refLifecycleAwardName": "獎項名稱",
  "settings.refLifecycleAwardId": "獎項的 Wikidata ID（例如 Q102427）",
  "settings.refLifecycleAwardYear": "獲獎年份（如已知）",
  "settings.refLifecycleAwardRecipient": "得獎者：作品本身，或為該作品獲獎的人",
  "settings.refLifecycleAwardRecipientId": "得獎者的 Wikidata ID",
  "settings.refLifecycleAwardGivenTo":
    "作品獲獎時為 work，有人為該作品獲獎時為 person",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "所有已啟用媒體伺服器上所有帳戶（無論是否連結到 Scryer 使用者）的播放次數總和。在所有帳戶最近被讀取之前以原因 audience_not_read 視為未知；觀看事實未知時，以一般原因視為未知。",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "待看清單包含此作品的使用者 ID。待看清單是使用者自己已啟用並登入的 Plex、Trakt、TMDb 或 MDBList 待看清單，Simkl 或 MyAnimeList 的 plan-to-watch 清單，或 AniList 的 planning 清單。任何清單從未同步、上次失敗、已關閉、設為不同步或已失去其帳號時為未知，原因為 watchlist_not_synced；任何清單近期未同步時為未知，原因為 watchlist_stale。",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "待看清單中有此作品的使用者名稱；其中有人已不存在時以原因 user_not_found 視為未知，任何待看清單近期未同步時以原因 watchlist_not_synced 或 watchlist_stale 視為未知",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "任何使用者的待看清單中有此作品時為 true；任何待看清單近期未同步時以原因 watchlist_not_synced 或 watchlist_stale 視為未知",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "請求者的待看清單中有此作品時為 true；沒有人請求時以原因 title_not_requested 缺失，任何待看清單近期未同步時以原因 watchlist_not_synced 或 watchlist_stale 視為未知",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "Scryer 首次在任何待看清單上看到此作品的 RFC3339 時間戳記；沒有待看清單包含它時以原因 not_on_a_watchlist 缺失，任何待看清單近期未同步時以原因 watchlist_not_synced 或 watchlist_stale 視為未知",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "目前待看清單中有此作品的提供者；任何待看清單近期未同步時以原因 watchlist_not_synced 或 watchlist_stale 視為未知",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "在已啟用的 Jellyfin 或 Emby 伺服器上將此主體標為最愛的使用者 ID。作品計入其所有最愛；影集或季的最愛計入該影集的每一季與每一集；單集的最愛計入該集、其所屬季與影集。Scryer 無法讀取 Plex 的最愛：所有已啟用伺服器皆為 Plex 時為未知，原因為 favorites_unsupported；已連結的使用者只能透過 Plex 看到時，原因為 favorite_member_unobservable。已連結使用者的最愛近期沒有完整讀取時為未知，原因為 favorites_member_not_read；無法讀取已儲存的最愛時，原因為 favorites_unreadable。升級後，最愛相關事實會維持未知，直到第一次同步讀取最愛為止。",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "將此主體標為最愛的使用者名稱，計算方式同 favorited_by_user_ids；其中有人已不存在時為未知，原因為 user_not_found，其他未知原因同 favorited_by_user_ids。",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "從 Jellyfin 或 Emby 讀到的最愛涵蓋此主體時為真，計算方式同 favorited_by_user_ids，不論帳號是否連結到 Scryer 使用者。每個已啟用的 Jellyfin 與 Emby 伺服器上每個帳號的最愛近期都已完整讀取，且沒有任何最愛涵蓋此主體時為假。這類伺服器上有帳號近期沒有完整讀取時為未知，原因為 audience_favorites_not_read；啟用了 Plex 伺服器時原因為 audience_favorites_unsupported，因為 Plex 帳號可能有 Scryer 無法讀取的最愛；另可能因 favorites_unsupported、favorite_member_unobservable 或 favorites_unreadable 而未知，同 favorited_by_user_ids。",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "有請求者將此主體標為最愛時為真，計算方式同 favorited_by_user_ids；沒有人請求此作品時不存在，原因為 title_not_requested；請求者沒有已連結的媒體伺服器帳號時為未知，原因為 requester_not_linked；請求者的最愛近期沒有完整讀取時原因為 favorites_member_not_read，另可能因 favorites_unsupported、favorite_member_unobservable 或 favorites_unreadable 而未知，同 favorited_by_user_ids。",
  "settings.refLifecycleFactsSeasonProgressValue":
    "範圍內每季一筆項目，依季數排列。已播放的集數會計入觀看者到達的進度，不論其播出日期為何；含有無法判斷播出狀態集數的季，其已播出與已觀看數為 null。請求者數值取自表現最好的單一請求者，若無人請求此作品則為 null。無法觀察請求者時為 unknown，原因為 requester_not_linked 或 requester_not_yet_swept。觀看訊號不完整或過時，或已播放項目沒有已連結使用者時為 unknown；電影為 absent，原因為 not_a_series。",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "任何請求者已播放或正在播放的最高季與集數；重看較早的集數永遠不會降低它。無人請求此作品時為 absent，原因為 title_not_requested；沒有請求者播放過或正在播放範圍內的集數時為 absent，原因為 never_watched；無法觀察請求者時為 unknown，原因為 requester_not_linked 或 requester_not_yet_swept。觀看訊號不完整或過時，或已播放項目沒有已連結使用者時為 unknown；電影為 absent，原因為 not_a_series。",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "requester_furthest_season_number 最遠集數在其季內的集數。無人請求此作品時為 absent，原因為 title_not_requested；沒有請求者播放過或正在播放範圍內的集數時為 absent，原因為 never_watched；無法觀察請求者時為 unknown，原因為 requester_not_linked 或 requester_not_yet_swept。觀看訊號不完整或過時，或已播放項目沒有已連結使用者時為 unknown；電影為 absent，原因為 not_a_series。",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "該處請求者已播放的最遠季已播出集數，佔該季已播出集數的百分比。正在播放的集數會推進最遠季，但只有在掃描記錄播放後才算已播放。該季有無法判斷播出狀態的集數時為 unknown，原因為 episode_air_date_unresolved。無人請求此作品時為 absent，原因為 title_not_requested；沒有請求者播放過或正在播放範圍內的集數時為 absent，原因為 never_watched；無法觀察請求者時為 unknown，原因為 requester_not_linked 或 requester_not_yet_swept。觀看訊號不完整或過時，或已播放項目沒有已連結使用者時為 unknown；電影為 absent，原因為 not_a_series。",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "請求者最近一次播放所在的季，包含正在播放的集數。其某次播放沒有時間時為 unknown，原因為 episode_play_time_missing。無人請求此作品時為 absent，原因為 title_not_requested；沒有請求者播放過或正在播放範圍內的集數時為 absent，原因為 never_watched；無法觀察請求者時為 unknown，原因為 requester_not_linked 或 requester_not_yet_swept。觀看訊號不完整或過時，或已播放項目沒有已連結使用者時為 unknown；電影為 absent，原因為 not_a_series。",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "請求者最近一次播放的集數在其季內的集數，包含正在播放的集數。其某次播放沒有時間時為 unknown，原因為 episode_play_time_missing。無人請求此作品時為 absent，原因為 title_not_requested；沒有請求者播放過或正在播放範圍內的集數時為 absent，原因為 never_watched；無法觀察請求者時為 unknown，原因為 requester_not_linked 或 requester_not_yet_swept。觀看訊號不完整或過時，或已播放項目沒有已連結使用者時為 unknown；電影為 absent，原因為 not_a_series。",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "範圍內播放過集數的每位已連結使用者一筆項目，依使用者 id 排列。其中有人已不存在時為 unknown，原因為 user_not_found。觀看訊號不完整或過時，或已播放項目沒有已連結使用者時為 unknown；電影為 absent，原因為 not_a_series。",
  "settings.refLifecycleFileAudioLanguages": "檔案中存在的音訊語言",
  "settings.refLifecycleFileSubtitleLanguages": "檔案中存在的字幕語言",
  "settings.refLifecycleFileAddedAt": "新增檔案時的 RFC3339 時間戳記",
  "settings.refLifecycleFactsSeriesMovies":
    "連結至此節目時間軸的電影，各自具有其專屬標籤。僅存在於節目：電影主體完全缺少此欄位，無連結電影的節目則確認為空。add_tags 與 remove_tags 絕不寫入這些項目；它們作用於主體作品。",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "每個連結電影對應一項；請參閱下方的 input.observations.series_movies.value[]",
  "settings.refLifecycleSectionSeriesMovies":
    "— input.facts.series_movies 中每個連結電影對應一項",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— input.observations.series_movies.value 中每個連結電影對應一項",
  "settings.refLifecycleSeriesMovieLinkId": "影集-電影連結的識別碼",
  "settings.refLifecycleSeriesMovieName": "連結電影的標題",
  "settings.refLifecycleSeriesMovieYear": "連結電影的發行年份（若已知）",
  "settings.refLifecycleSeriesMovieMonitored": "此連結電影是否已啟用獲取/抓取",
  "settings.refLifecycleSeriesMovieHasFile": "此連結電影在硬碟上是否有檔案",
  "settings.refLifecycleSeriesMovieTags":
    "此連結電影上的使用者自訂標籤，來自與作品標籤相同的註冊表。系列電影自帶標籤；它不會繼承節目的標籤。",
  "settings.ruleBuilderModeLabel": "編輯器",
  "settings.ruleBuilderModeSimple": "簡易",
  "settings.ruleBuilderUnavailable":
    "此規則的原始碼曾經手動編輯，或不是由簡易建構器產生，因此只能以 Rego 編輯。",
  "settings.ruleBuilderEditAsRego": "以 Rego 編輯",
  "settings.ruleBuilderEditAsRegoTitle": "要以 Rego 編輯此規則嗎？",
  "settings.ruleBuilderEditAsRegoIntro":
    "一旦修改程式碼，此規則就必須維持為進階規則，之後無法再以簡易模式開啟，儲存後也是如此。",
  "settings.ruleBuilderIncomplete":
    "部分選項尚未完成。請修正建構器中標示的項目後再儲存。",
  "settings.ruleBuilderConditions": "條件",
  "settings.ruleBuilderJoinAll": "符合所有條件",
  "settings.ruleBuilderJoinAny": "符合任一條件",
  "settings.ruleBuilderAddCondition": "新增條件",
  "settings.ruleBuilderActionSubject": "作用於",
  "settings.ruleBuilderAction": "動作",
  "settings.ruleBuilderActionPlaceholder": "選擇動作",
  "settings.ruleBuilderActionConditions": "僅限於",
  "settings.ruleBuilderActionConditionsHelp":
    "除了規則的條件外，還要符合這些條件，此動作才會執行。其他動作不受影響。",
  "settings.ruleBuilderAddActionCondition": "新增僅限此動作的條件",
  "settings.ruleBuilderAddAction": "新增動作",
  "settings.ruleBuilderProblemActionRequired": "請選擇動作。",
  "settings.ruleBuilderFact": "事實",
  "settings.ruleBuilderFactPlaceholder": "選擇事實",
  "settings.ruleBuilderOperator": "比較",
  "settings.ruleBuilderValue": "值",
  "settings.ruleBuilderDays": "天數",
  "settings.lifecycleBuilderActionsHelp":
    "動作會依列出的順序執行。選擇某個動作後，無法與其搭配的動作會停用。",
  "settings.ruleBuilderOutputConflict": "無法與{{outputs}}一起使用。",
  "settings.ruleBuilderQualityProfilePlaceholder": "選擇品質設定檔",
  "settings.ruleBuilderUserPlaceholder": "選擇使用者",
  "settings.ruleBuilderListPlaceholder": "選擇清單",
  "settings.lifecycleBuilderLibraryPlaceholder": "選擇媒體庫",
  "settings.lifecycleBuilderRootPlaceholder": "選擇根資料夾",
  "settings.ruleBuilderTagsPlaceholder": "選擇標籤",
  "settings.ruleBuilderNoTags": "尚未建立任何標籤。",
  "settings.ruleBuilderActionChoice": "選項",
  "settings.ruleBuilderActionChoicePlaceholder": "選擇選項",
  "settings.ruleBuilderProblemActionChoiceRequired": "請為此動作選擇一個選項。",
  "settings.ruleBuilderTranscodeProfilePlaceholder": "選擇轉碼配置",
  "settings.ruleBuilderNoTranscodeProfiles": "尚未建立任何轉碼配置。",
  "settings.lifecycleSequenceStepTranscodeKeep": "轉碼並保留原始檔案",
  "settings.lifecycleSequenceStepTranscodeReplace": "轉碼並取代原始檔案",
  "settings.lifecycleExecutionReason.transcodeProfileUnresolved":
    "已暫緩：沒有名稱與此規則所指定名稱相同的轉碼配置。",
  "settings.lifecycleExecutionReason.transcodeRefused":
    "已暫緩：有檔案無法加入轉碼佇列。檔案保持原樣，此步驟會重試。",
  "error.reason.LIFECYCLE_TRANSCODE_PROFILE_NOT_FOUND":
    "沒有名稱與此規則所指定名稱相同的轉碼配置。",
  "settings.refLifecycleFileTranscoded": "當此檔案由 Scryer 轉碼產生時為真",
  "settings.refLifecycleFileTranscodeProfile":
    "產生此檔案的轉碼配置名稱；檔案未經轉碼時不存在",
  "settings.refLifecycleFileSource":
    "產生此檔案的來源檔案資訊；未經轉碼的檔案即為檔案本身",
  "settings.refLifecycleSectionFileSource":
    "— input.facts.files 中每個檔案的來源",
  "settings.refLifecycleSectionObsFileSource":
    "— input.observations.files.value 中每個檔案的來源",
  "settings.ruleBuilderOpIsTrue": "為真",
  "settings.ruleBuilderOpIsFalse": "為假",
  "settings.ruleBuilderOpEquals": "等於",
  "settings.ruleBuilderOpNotEquals": "不等於",
  "settings.ruleBuilderOpGreaterThan": "大於",
  "settings.ruleBuilderOpGreaterOrEqual": "至少",
  "settings.ruleBuilderOpLessThan": "小於",
  "settings.ruleBuilderOpLessOrEqual": "至多",
  "settings.ruleBuilderOpContains": "包含",
  "settings.ruleBuilderOpNotContains": "不包含",
  "settings.ruleBuilderOpIsEmpty": "為空",
  "settings.ruleBuilderOpIsNotEmpty": "不為空",
  "settings.ruleBuilderOpMoreThanDaysAgo": "超過 N 天前",
  "settings.ruleBuilderOpLessThanDaysAgo": "不到 N 天前",
  "settings.ruleBuilderOpHasValue": "有值",
  "settings.ruleBuilderOpHasNoValue": "沒有值",
  "settings.ruleBuilderProblemNoConditions": "請至少新增一個條件。",
  "settings.ruleBuilderOpIsOneOf": "是以下其中之一",
  "settings.ruleBuilderOpIsNotOneOf": "不是以下任何一個",
  "settings.ruleBuilderOpContainsAny": "包含以下任何一個",
  "settings.ruleBuilderOpContainsNone": "不包含以下任何一個",
  "settings.ruleBuilderValues": "值",
  "settings.ruleBuilderValuesPerLine": "每行一個值",
  "settings.ruleBuilderProblemNoOutputs": "請至少選擇一個結果。",
  "settings.ruleBuilderProblemFactRequired": "請選擇事實。",
  "settings.ruleBuilderProblemFactUnknown": "此規則無法使用這項事實。",
  "settings.ruleBuilderProblemOperatorInvalid": "請為這項事實選擇比較方式。",
  "settings.ruleBuilderProblemValueRequired": "請輸入值。",
  "settings.ruleBuilderProblemValueNotNumber": "請輸入數字。",
  "settings.ruleBuilderProblemValueNotDays": "請輸入整數天數，最多 100000。",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "此值包含規則無法容納的字元。",
  "settings.ruleBuilderProblemValueDuplicate": "每個項目只能列出一次。",
  "settings.ruleBuilderProblemOutputNotInScope": "此規則無法使用這個選項。",
  "settings.ruleBuilderProblemOutputsConflict":
    "這個選項無法與另一個已選選項一起使用。",
  "settings.ruleBuilderProblemOutputRequired":
    "請從以下選擇一個：{{outputs}}。",
  "settings.ruleBuilderProblemValueNotWhole": "請輸入整數。",
  "settings.ruleBuilderProblemValueOutOfRange": "此數字超出允許範圍。",
  "settings.ruleBuilderProblemValueNotOffered": "請選擇其中一個提供的值。",
  "settings.ruleBuilderProblemValueInvalid": "此值包含此處不允許的字元。",
  "settings.ruleBuilderProblemValueTooLong": "此值太長。",
  "settings.ruleBuilderProblemValueTooMany": "此清單的項目太多。",
  "settings.ruleBuilderProblemOutputUnknown":
    "此規則包含此版本無法辨識的選項。",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "這個選項也需要：{{outputs}}。",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "已不再提供：{{values}}。在您選擇其他值之前，規則會保留這個值。",
  "settings.ruleBuilderSchemaLoading":
    "正在載入簡易編輯器，期間可使用 Rego 編輯器。",
  "settings.ruleBuilderSchemaFailed":
    "無法載入簡易編輯器。請以 Rego 編輯規則，或重新開啟頁面再試一次。",
  "settings.scoringBuilderOutputs": "分數",
  "settings.scoringBuilderOutputsHelp":
    "選擇一項：為發行版加分，或封鎖此發行版。代碼會在決策記錄中標示此分數項目。",
  "settings.scoringBuilderAdjustScore": "調整分數",
  "settings.scoringBuilderBlock": "封鎖發行版",
  "settings.scoringBuilderCode": "代碼",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "點數",
  "settings.requestBuilderOutputs": "決定與變更",
  "settings.requestBuilderOutputsHelp":
    "最多選擇一個投票：核准、拒絕，或保留審核。規則也可以變更核准時寫入的內容、新增標籤或傳送通知，有無投票皆可。原因代碼可搭配以上任何一項。",
  "settings.requestBuilderMonitorPlaceholder": "選擇監控方式",
  "settings.requestBuilderLanguagesPlaceholder": "選擇語言",
  "settings.requestDeclaredActionsTitle": "此規則能做什麼",
  "settings.requestDeclaredActionsNone": "未宣告任何內容",
  "settings.requestRuleWarningsTitle": "警告",
  "settings.requestRuleWarningLocation": "第 {{line}} 行，第 {{column}} 欄：",
  "settings.requestBuilderOriginManual": "手動請求",
  "settings.requestBuilderOriginPublicList": "來自公開清單",
  "settings.requestBuilderOriginPersonalList": "來自個人清單",
  "settings.lifecycleDeclaredActionsNone": "沒有操作",
  "settings.lifecycleDecidedActionsNone": "沒有操作",
  "settings.lifecycleRuleWarningsTitle": "警告",
  "settings.lifecycleRuleWarningLocation": "第 {{line}} 行，第 {{column}} 欄：",
  "settings.refLifecycleOutputFlagHeads":
    "不帶值的操作是布林值：以 if 定義，主體成立時即套用。作品層級：unmonitor、monitor、search、fetch_subtitles、delete_files 與 delete_title。影集的單一季：monitor_season、unmonitor_season、delete_season_files 與 fetch_season_subtitles。單一單集：monitor_episode、unmonitor_episode、delete_episode_files 與 fetch_episode_subtitles。",
  "settings.refLifecycleOutputValueHeads":
    "帶值的操作以 := 指派字面值。set_quality_profile、move_to_library、move_to_root、notify、notify_season 與 notify_episode 接受字串；add_tags 與 remove_tags 接受字串清單。else 鏈可在字面值之間選擇；計算出的值會被拒絕。",
  "settings.refLifecycleOutputHelpers":
    "其他任何規則名稱都是您自己的輔助規則，只有在操作、unknown 或 reasons 使用它時才有作用。",
  "settings.refLifecycleActionsTitle": "操作",
  "settings.refLifecycleActionsOrder":
    "無論原始碼中的順序為何，Scryer 都依此順序套用對象的操作：{{order}}。",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp) 回傳 RFC3339 時間戳記與評估時間之間的完整天數，因此 days_since(input.facts.added_at) > 180 表示加入已超過 180 天。",
  "settings.refLifecycleActionsNotify":
    "notify 會在規則的其他操作確實變更了某些內容後傳送一次訊息；若 notify 是規則唯一的操作，則立即傳送。若每個操作都已經就緒，則不會傳送任何訊息。預覽與試執行絕不會傳送。",
  "settings.refLifecycleActionsConflicts":
    "衝突的操作會附上原因暫緩，而不套用其中任何一項。這包括同一對象的衝突（例如同時 monitor 與 unmonitor，或同一標籤既加入又移除），也包括作品與其季或集之間、季與其集之間的衝突（例如監控一部影集的同時刪除其中一季的檔案）。",
  "settings.refLifecycleTagActionsTitle": "標籤操作",
  "settings.refLifecycleTagActionsNote":
    "add_tags 與 remove_tags 在符合條件的作品上寫入使用者標籤。每個標籤都必須存在於管理員在「設定」中維護的標籤註冊表中，且標籤以小寫形式儲存 — 引用了後續已刪除標籤的規則將暫緩並顯示 tag_not_defined，而不是寫入它。",
  "settings.refLifecycleTagOscillationNote":
    "對相同作品上的相同標籤寫入相反修補程式的兩條規則，會以 tag_patch_conflict 暫緩這兩個候選項目，而不是讓最後執行的規則勝出。新增標籤的規則與在稍後執行中移除標籤的另一條規則無法以這種方式被捕獲：這是一種撰寫錯誤，會使標籤永遠來回翻轉，因此請調整兩者的範圍使其無法同時符合條件。",
  "settings.lifecycleTemplateGallery": "初學者範本",
  "settings.lifecycleTemplateApply": "使用範本",
  "settings.lifecycleTemplateFacetMovie": "電影",
  "settings.lifecycleTemplateFacetShow": "影集",
  "settings.lifecycleTemplateGraceBadge": "{{count}} 天寬限期",
  "settings.lifecycleTemplateNoGraceBadge": "無寬限期",
  "settings.lifecycleTemplateNeedsProfileBadge": "指定目標設定檔",
  "settings.lifecycleTemplateDeadWantedTitle": "失效的徵求中項目",
  "settings.lifecycleTemplateDeadWantedDescription":
    "您仍在監控但從未取得任何檔案的作品。事實是純值，因此 Scryer 無法獲知其監控或檔案狀態的作品將會暫緩而非符合條件。在 30 天寬限期過後，該範圍會被取消監控，而硬碟上既有的任何內容將不受影響。",
  "settings.lifecycleTemplateLibraryAgingTitle": "媒體庫老化清理",
  "settings.lifecycleTemplateLibraryAgingDescription":
    '注意：此範本會刪除作品及其檔案。任何包含檔案的項目都會老化淘汰，除非其帶有 "keep" 標籤。首先會執行 180 天的寬限期，且執行個體門檻以及此規則本身的授權必須一致同意，然後才會移除任何內容。',
  "settings.lifecycleTemplateAddedLongAgoTitle": "加入已超過 180 天",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "符合加入超過 180 天的作品。範圍會取消監控，檔案保留。沒有記錄加入日期的作品不會符合。",
  "settings.lifecycleTemplateOversizedTitle": "超大體積發行版本",
  "settings.lifecycleTemplateOversizedDescription":
    "檔案總計超過 40 GB 的作品。將作品移至指定的品質設定檔並重新搜尋。儲存前，請將「Compact 1080p」預留名稱換成您的設定檔之一。",
  "settings.lifecycleTemplateFourKPurgeTitle": "4K 清理",
  "settings.lifecycleTemplateFourKPurgeDescription":
    "任何含有 2160p 檔案的作品。7 天寬限期後移至指定的品質設定檔並重新搜尋。儲存前，請將原始碼中的「Compact 1080p」預留名稱換成您的設定檔之一。",
  "settings.lifecycleTemplateRequestedExpiryTitle": "請求的媒體到期",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    '注意：此範本會刪除作品及其檔案。來自請求的作品會在 120 天後淘汰，除非帶有 "keep" 標籤。',
  "settings.lifecycleTemplateDepartedRequesterTitle": "已離職/離開的請求者",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    '注意：此範本會刪除作品及其檔案。它比對由指定使用者請求的作品 — 在儲存前請將 "departed-user" 預留位置改為您指定的使用者名稱，否則將不符合任何內容。',
  "settings.lifecycleTemplateSystemAddedTitle": "系統新增清理",
  "settings.lifecycleTemplateSystemAddedDescription":
    "由掃描發現而非由人員手動新增且包含檔案的作品。在 60 天過後，該範圍會被取消監控，檔案則保留在原處。",
  "settings.lifecycleTemplateWatchedRequestedTitle": "所有發起請求者皆已觀看",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "注意：此範本會刪除作品及其檔案。在 30 天寬限期過後，比對每位請求者皆已播放過的被請求電影。僅限電影：Scryer 針對每部電影與每一集單集記錄播放次數，從不按整部影集記錄，因此影集將暫緩而非符合條件。當請求者沒有關聯的媒體伺服器帳號，或上次信號同步超過 48 小時前時，它也會暫緩 — 不完整的觀看狀況不足以作為刪除的依據。",
  "settings.lifecycleTemplateExpiredLeasesTitle": "已過期的請求租約",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "注意：此範本會刪除作品及其檔案。在 7 天寬限期過後，它會比對請求租約皆已到期的作品。尚未開始的租約（作品尚未匯入）以及從未有租約的作品都將不受影響。",
  "settings.lifecycleTemplateNoProfileTitle": "無品質設定檔",
  "settings.lifecycleTemplateNoProfileDescription":
    "未指派品質設定檔的作品。加上 needs-review 標籤，讓人員選擇設定檔；其他不做任何變更。",
  "settings.lifecycleTemplateNewestEpisodesTitle": "保留最新下載的 3 集單集",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "注意：此單集範圍範本會取消監控並刪除依播出日期排名在最新三集之外的已下載單集。特別篇、未來單集、遺失的檔案與未確定的日期不會獲得排名，因此不會符合條件。受保護的單集仍會佔據前三名的名額。",
  "settings.lifecycleTemplateNewestSeasonsTitle": "保留最新下載的 2 季",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "注意：此季度範圍範本會依各季最新符合資格的已下載單集，取消監控並刪除排名在最新兩季之外的季度檔案。特別篇、未來單集、遺失的檔案與未確定的日期不會獲得排名；受保護的季度仍會佔據名額。",
  "settings.requestRules": "請求規則",
  "settings.noRequestRulesFound": "暫無請求規則。",
  "settings.requestRuleLibraries": "庫",
  "settings.requestRuleLibrariesAll": "所有庫",
  "settings.requestRuleLibrariesHelp":
    "全部不勾選，則此規則適用於所有庫中的請求。",
  "settings.requestRuleCopy": "複製規則",
  "settings.requestRuleCreate": "建立規則",
  "settings.requestRuleUpdate": "更新規則",
  "settings.requestRuleCreateNew": "新建請求規則",
  "settings.requestRuleCreated": "請求規則已建立。在您啟用之前它保持停用狀態。",
  "settings.requestRuleUpdated": "請求規則已更新。",
  "settings.requestRuleDeleted": "已刪除請求規則 {{name}}。",
  "settings.requestRuleDeleting": "刪除請求規則 {{name}}？它記錄的決策會保留。",
  "settings.requestRuleValidationRequired": "請求規則需要名稱和匹配器。",
  "settings.requestRuleConfirmDiscardTitle": "放棄未儲存的更改？",
  "settings.requestRuleConfirmDiscardDescription":
    "編輯器中的匹配器尚未儲存，繼續將會替換它。",
  "settings.requestPreviewTitle": "用一個請求試執行此規則",
  "settings.requestPreviewSubtitle":
    "針對您描述的請求執行一個匹配器。不會提交任何內容，也不會留下記錄。",
  "settings.requestPreviewRuleSelect": "規則",
  "settings.requestPreviewRuleSelectPlaceholder": "選擇規則",
  "settings.requestPreviewUser": "請求者",
  "settings.requestPreviewUserPlaceholder": "選擇賬戶",
  "settings.requestPreviewLibrary": "庫",
  "settings.requestPreviewLibraryPlaceholder": "選擇庫",
  "settings.requestPreviewProfile": "品質配置",
  "settings.requestPreviewProfilePlaceholder": "選擇配置",
  "settings.requestPreviewMonitor": "監控",
  "settings.requestPreviewLease": "保留時長",
  "settings.requestPreviewLeaseDays": "天數",
  "settings.requestPreviewMedia": "媒體",
  "settings.requestPreviewMediaPlaceholder": "搜尋標題",
  "settings.requestPreviewMediaSelected": "正在使用 {{title}}。",
  "settings.requestPreviewRun": "執行預覽",
  "settings.requestPreviewRunning": "正在執行…",
  "settings.requestPreviewMetadataPartial": "後設資料不完整",
  "settings.requestPreviewShowInput": "顯示匹配器看到的輸入",
  "settings.requestPreviewHideInput": "隱藏輸入",
  "settings.requestPreviewInputUnavailable": "無法回讀輸入檔案。",
  "settings.requestPreviewUndefinedTags":
    "在套用之前請先在「設定 › 標籤」中定義這些標籤。",
  "settings.requestDecisionsTitle": "近期決策",
  "settings.requestNavRules": "規則",
  "settings.requestNavTry": "試執行請求",
  "settings.requestNavDecisions": "決策",
  "settings.requestDecisionsOutcomeFilter": "結果",
  "settings.requestDecisionsOutcomeAll": "任意結果",
  "settings.requestDecisionsColTime": "評估時間",
  "settings.requestDecisionsColOutcome": "結果",
  "settings.requestDecisionsColVotes": "投票",
  "settings.requestDecisionsColReasons": "原因",
  "settings.requestDecisionsEmpty": "尚未記錄任何決策。",
  "settings.requestDecisionsPolicySaid": "規則的判斷是 {{outcome}}。",
  "settings.requestDecisionNoVotes": "沒有規則投票。",
  "settings.requestDecisionOtherRules": "已評估的其他規則：{{count}}",
  "settings.requestDecisionHeld": "已暫緩",
  "settings.requestTemplateGallery": "初學者規則",
  "settings.requestTemplateGalleryTagNote":
    "發出標籤的範本需要在「設定 › 標籤」中定義該標籤；決策請求時會捨棄未定義的標籤。",
  "settings.requestTemplateApply": "載入至編輯器",
  "settings.requestTemplatePersonTargetedBadge": "指定特定人員",
  "settings.requestTemplateNamedRequestersTitle":
    "指定請求者，闔家觀賞分級媒體",
  "settings.requestTemplateNamedRequestersDescription":
    "當分級為闔家觀賞級時，核准來自三位指定人員的請求，並為其中最適合家庭觀賞的作品加上標籤。這些姓名為預留位置：儲存前請使用帳號挑選器進行替換。",
  "settings.requestTemplateShortLeaseTitle": "來自單一使用者的短期租約",
  "settings.requestTemplateShortLeaseDescription":
    "當一位指定人員要求保留媒體兩週或更短時間時，核准其請求。要求永久保留的請求不包含天數，因此不會在此核准。",
  "settings.requestTemplateLowResolutionTitle": "低解析度請求",
  "settings.requestTemplateLowResolutionDescription":
    "當一位指定人員所選的品質設定檔最高僅達 720p 或更低時，核准其請求。",
  "settings.requestTemplateDenyAdultTitle": "拒絕成人內容",
  "settings.requestTemplateDenyAdultDescription":
    "拒絕中繼資料標記為成人內容的任何媒體請求，並記錄原因。未指定任何人，因此適用於每位請求者。",
  "settings.requestTemplateMonthlyQuotaTitle": "每月核准配額",
  "settings.requestTemplateMonthlyQuotaDescription":
    "一旦請求者在過去三十天內已有五次獲准，即將請求送交人員審核。此規則從不直接拒絕；它要求人員介入檢視。",
  "settings.requestTemplateHoldApprovalListsTitle":
    "保留採用核准政策成員的清單請求",
  "settings.requestTemplateHoldApprovalListsDescription":
    "當清單擁有者採用「核准」清單政策時，將清單請求送交審查。手動請求不受影響。",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "拒絕高於 1080p 的個人清單請求",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "當成員個人清單請求的品質設定檔高於 1080p 時拒絕該請求。公開清單與手動請求不受影響。",
  "settings.refReqTitle": "請求輸入參考",
  "settings.refReqIntro":
    "請求規則讀取一份說明該請求、發起請求者、目標媒體庫以及 Scryer 對該媒體了解程度的文件。事實是純值。Scryer 無法觀察到的事實會直接缺失，而讀取缺失事實的規則會將請求暫緩交由人員處理而非隨意猜測 — 您永遠不必自行撰寫該防護代碼。",
  "settings.refReqOutputTitle": "請求規則所定義的內容",
  "settings.refReqOutputIntro":
    "規則必須定義一個投票、一個調整核准內容的數值，或 add_tags；三者皆未定義的規則會在儲存時被拒絕。帶值的項目以 := 指派純字面值。",
  "settings.refReqOutputApprove":
    "approve — 該請求可以在無人員審核的情況下獲准。",
  "settings.refReqOutputDeny":
    "deny — 該請求被拒絕。跨規則而言，拒絕票優先於任何其他票；在同一條規則內，manual 優先於 deny。",
  "settings.refReqOutputManual":
    "manual — 除非其他規則拒絕，否則該請求會轉交由人員處理。發生錯誤或被暫緩的規則視為 manual。",
  "settings.refReqOutputTags":
    'add_tags := ["…"] — 作品的標籤，僅在獲准時套用。',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "設定檔名稱" — 以此品質設定檔核准，取代請求的設定檔。',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 — 以此保留期核准。0 表示永久保留；否則為 1 至 3650 天。",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" — 以此監控方式核准：電影用 MONITORED 或 UNMONITORED；影集與動畫用 FUTURE_EPISODES、MISSING_AND_FUTURE_EPISODES、ALL_EPISODES 或 NONE。',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] — 核准時只監控這些季，適用於影集與動畫。會取代所要求的監控方式，不能與 set_monitor 同時使用。",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] 與 set_preferred_audio_languages := ["jpn", "eng"] — 取代請求的音訊語言清單。',
  "settings.refReqOutputNotify": 'notify := "…" — 傳送此通知。',
  "settings.refReqOutputShapingOutcome":
    "自動核准的請求會取得這些數值。保留審核的請求會將其作為建議顯示給審核者，被拒絕的請求只會在追蹤紀錄中列出。兩條規則為同一項目設定不同數值時，請求會保留審核。",
  "settings.refReqOutputNoSchedule":
    "請求規則沒有排程：每個請求與請求者的預檢都會執行。",
  "settings.refReqOutputReasons": 'reasons 包含 "…" — 顯示給請求者的穩定代碼。',
  "settings.refReqOutputNoPackage":
    "請勿撰寫 package 或 import 行。Scryer 會產生這兩者，並在將比對器交給此編輯器時將其去除。",
  "search.keepFor": "保留時長",
  "search.keepForForever": "永久",
  "search.keepForDays": "{{count}} 天",
  "search.keepForCustom": "指定天數…",
  "search.keepForCustomLabel": "保留天數",
  "search.keepForHelp":
    "Scryer 為您保留此媒體的時長。到期後生命週期規則可能會將其刪除；永久保留不會到期。",
  "requests.preflightAutoApprove": "這將被自動核准",
  "requests.preflightManualReview": "這需要人工審核",
  "requests.preflightDeny": "這將被拒絕：{{reasons}}",
  "requests.preflightTags": "將標記為 {{tags}}。",
  "error.ruleVoteRequired":
    "為此請求規則定義一個投票（approve、deny 或 manual）、一個調整核准內容的數值，或 add_tags。",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "請選擇動作或動作序列，不能兩者都選。",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED": "請選擇動作或動作序列。",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "請使用動作序列輸入來建立序列。",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "動作序列結構描述版本不能為負數。",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "取消監控步驟只接受下層選項。",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "請選擇取消監控步驟是否包含下層項目。",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "品質設定檔步驟只接受目標設定檔。",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "請為此步驟選擇目標品質設定檔。",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "搜尋步驟只接受搜尋條件。",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "請為此步驟選擇搜尋條件。",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "標籤步驟只接受標籤。",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED": "請為此步驟選擇標籤。",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "此動作步驟不接受參數。",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "請選擇預覽租約期限或無限期租約，不能兩者都選。",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "請選擇已公布、院線上映或已發行的可用性。",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "最低可用性只能在電影上設定。",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "季資料夾只能為影集或動漫設定。",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "發行編號只能為影集或動漫設定。",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "媒體庫編號只能為影集或動漫設定。",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "進階監控只能為影集或動漫設定。",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "請為進階監控至少選擇一季或一部影集電影。",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "請使用進階監控來選擇季或影集電影。",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "請選擇支援的中繼資料語言。",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "最多選擇 32 個搜尋選項。",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "搜尋別名必須為 1 到 200 個字元，且不含控制字元。",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "請選擇已設定的媒體庫根目錄。",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "請選擇作品媒體庫上的根目錄。",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE": "作品媒體庫無法使用。",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "請選擇支援的搜尋語言。",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID": "設定必須是有效的 JSON。",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "通知設定必須是有效的 JSON。",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "啟用媒體伺服器登入前，請先啟用表單登入。",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "此作業請使用 OAuth 工作階段。",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING": "目錄不存在。",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE": "無法讀取目錄。",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE": "無法開啟目錄。",
  "error.reason.INTERFACE_RULE_ACTION_INVALID": "生命週期動作定義無效。",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID": "請求規則範例無效。",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "自動搜尋需要一個作品與選用的季，且不含待尋篩選條件。",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE": "請選擇絕對目錄路徑。",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY": "請選擇一個目錄。",
  "error.ruleActionValueNotLiteral":
    "為此項目指派純字面值：帶引號的字串、set_lease_days 用整數，或標籤與音訊語言項目用帶引號字串的清單。",
  "error.ruleActionValueInvalid":
    "此項目的數值無效：名稱不可為空，標籤必須是有效標籤，保留期為 0 至 3650 天，監控方式與語言必須是 Scryer 提供的選項。",
  "error.ruleActionUnknownQualityProfile":
    "沒有品質設定檔使用此名稱，因此規則無法套用。",
  "error.ruleActionUndefinedTag":
    "此標籤尚未在「設定 › 標籤」中定義，因此規則套用時會被略過。",
  "settings.regoSnippet.shapeRequest": "條件成立時設定核准寫入的保留期。",
  "settings.regoSnippet.tagRequest": "條件成立時為請求的作品加上標籤。",
  "error.ruleHostHelperRedefined":
    "days_since 由 Scryer 提供，無法重新定義。請為您自己的輔助函式取其他名稱。",
  "error.ruleUnreferencedRule":
    "此規則不是動作，原始碼中也沒有其他地方使用它。若它原本應為動作，請檢查拼寫。",
  "error.ruleMatchRequired": "請為此生命週期比對器定義布林值 match 規則。",
  "requests.shapingTitle": "核准時會變更為",
  "requests.shapingSetBy": "由 {{rule}} 設定",
  "requests.shapingConflict": "{{head}}：規則設定了不同數值，由人工決定",
  "requests.shapingSuggested": "由規則 {{rule}} 建議",
  "requests.shapingLeaseDays": "{{count}} 天",
  "requests.shapingSeasons": "第 {{seasons}} 季",
  "requests.fallbackShapingConflict":
    "規則為同一項目設定了不同數值，因此由人工決定。",
  "requests.fallbackShapingInvalid":
    "規則原本會核准，但其設定的數值無法套用到此請求，因此由人工決定。",
  "requests.fallbackReportConflict":
    "回報規則對此回報意見不一，因此交由人員決定。",
  "settings.refReqSectionReport":
    "— 由回報規則決定的不良檔案回報；媒體請求時為 absent",
  "settings.refReqReportReason":
    "corrupted、wrong_content、wrong_language、audio_out_of_sync、poor_quality 或 other",
  "settings.refReqReportRemediation":
    "回報者的要求：mark_bad 或 recycle_and_search",
  "settings.refReqReportProvenance":
    "檔案來自已知抓取時為 grabbed，否則為 unknown",
  "settings.refReqReportHasDetails": "回報者是否描述了問題",
  "settings.refReqReportTitleId": "被回報檔案的作品",
  "settings.refReqReportMediaFileId": "被回報的檔案；不會公開路徑",
  "settings.refReqReportAffectedEpisodeIds": "被回報檔案所包含的集數",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "被回報檔案所服務的影集與電影連結",
  "settings.refReqSectionReportFacts": "— Scryer 對回報者與媒體所知的資訊",
  "settings.refReqSectionReportObservations": "— 每項回報事實是否已知",
  "settings.refReqReportFactsReporterRequestedMedia":
    "當回報者的一個已核准請求建立了此作品並涵蓋被回報的媒體時為 true",
  "settings.refReqReportFactsReporterRequestedMediaValue": "已知時該事實的值",
  "settings.requestPreviewReportReview": "提交此範例回報會將其留待審查。",
  "settings.requestPreviewReportReject": "提交此範例回報會將其拒絕。",
  "settings.requestPreviewReportMarkBad":
    "提交此範例回報會將檔案標記為不良。要求的刪除與搜尋仍需等待管理員。",
  "requests.fallbackLibraryPermission": "由請求者的「自動核准請求」權限核准。",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED": "無法建立請求規則引擎。",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED": "必填欄位為空。",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "租期必須為 1 至 3650 天（十年），或為永久。",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "媒體庫類型與請求的媒體類型不符。",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND": "找不到媒體庫。",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "您無法讀取此請求的決策。",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "媒體請求必須包含 SMG 外部識別碼。",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "必須提供媒體請求 ID。",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND": "找不到媒體請求。",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "此規則會讀取特定人員的事實，因此儲存它需要管理權限的權限。請管理員儲存，或改寫規則不使用這些事實。",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "一個請求最多可帶 16 個標籤。",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED": "規則評估失敗。",
  "error.reason.REQUEST_RULE_COMPILE_FAILED": "規則編譯失敗。",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED": "規則驗證失敗。",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND": "找不到範例媒體庫。",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND": "找不到範例請求者。",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND": "找不到請求規則集。",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG": "標籤最多 64 個字元。",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "標籤含有不支援的字元；請使用字母、數字、'.'、'_'、'-' 或空格。",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "標籤不可為空。",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "標籤不可以保留前綴 'scryer:' 開頭。",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "自動規則包更新需要已安裝主要/次要版本上的穩定修補版本。",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "內建規則包的安裝與另一項變更衝突。",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "內建的 TRaSH 套件不含任何範本。",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID": "無效的內建 TRaSH 套件。",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "內建的 TRaSH 套件有不支援的身分或結構描述。",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "無法為此範本接管重複的舊版地區規則。",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "複製追蹤中的規則需要停用其來源。",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "要關閉原始規則，必須有要複製的來源規則。",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "已啟用的範本必須是所選套件中不重複的成員。",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "測試電影規則時不能選取集數。",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE": "該集不屬於此作品。",
  "error.reason.RULE_EPISODE_NOT_FOUND": "找不到該集。",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "測試影集或動漫規則時必須選取集數。",
  "error.reason.RULE_FACETS_UNREADABLE":
    "無法讀取此規則所限定的媒體類型。請先選擇其媒體類型，再啟用規則。",
  "error.reason.RULE_TAG_FILTER_UNREADABLE":
    "無法讀取此規則所限定的標籤。請先選擇其標籤，再啟用規則。",
  "error.reason.RULE_EVALUATION_PHASE_UNREADABLE":
    "此版本的 Scryer 不知道何時評估此規則，因此無法啟用。",
  "error.reason.RULE_FACET_INVALID": "請僅為此規則選擇 Scryer 支援的媒體類型。",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE": "無法建立規則引擎。",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "索引器語言過多，無法進行評分預覽。",
  "error.reason.RULE_INPUT_RETIRED": "此規則使用了已淘汰的輸入欄位。",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "此規則由便利設定管理。請變更該設定，而非直接編輯規則。",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "受管理的 TRaSH Guides 地區套件使用預先定義的地區原則，無法篩選。",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "受管理或追蹤中的規則必須先複製才能編輯。",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "此媒體檔案不涵蓋此集。",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND": "在此作品中找不到該媒體檔案。",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "只有一個已啟用的規則可以使用互斥群組。",
  "error.reason.RULE_PACK_ALREADY_INSTALLED": "此規則包已安裝。",
  "error.reason.RULE_PACK_FACET_INVALID": "規則包的媒體類型無效。",
  "error.reason.RULE_PACK_FACET_SCOPE_OUTSIDE_DECLARED":
    "規則只能限定於其規則包涵蓋的媒體類型。",
  "error.reason.RULE_PACK_FACET_SCOPE_TEMPLATE_ID_DUPLICATED":
    "同一次變更中對一條規則的媒體類型設定了兩次。",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "規則包的安裝與另一項變更衝突。",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "規則包優先順序範本 ID 重複。",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "規則包設定參照了不明或已移除的範本。",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED": "規則包範本 ID 重複。",
  "error.reason.RULE_PACK_UPDATE_INVALID": "規則包更新必須是較新的版本。",
  "error.reason.RULE_PACK_UP_TO_DATE": "此規則包已是最新版本。",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "規則包版本或摘要與已驗證的目錄發行不符。",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "預覽無法同時編輯並複製規則。",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "預覽需要草稿或已儲存的規則集。",
  "error.reason.RULE_PUBLISHED_INVALID":
    "發布時間必須是 RFC 2822 或 RFC 3339 時間戳記。",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "發行名稱過長，無法進行評分預覽。",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED": "無法複製此套件中的規則。",
  "error.reason.RULE_SET_FIELD_REQUIRED": "必須提供至少一個規則集欄位。",
  "error.reason.RULE_SET_NOT_FOUND": "找不到規則集。",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK": "此規則集未由規則包追蹤。",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE": "大小位元組數不能為負數。",
  "error.reason.RULE_SOURCE_INVALID": "規則原始碼無效。",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "規則原始碼使用了已淘汰的欄位。",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "已儲存的媒體檔案依其本身的大小與列表資訊評分；大小與列表輸入只適用於發行名稱。",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "標籤篩選僅適用於受管理的規則集。",
  "error.reason.RULE_TARGETS_PERSON": "請求規則不能以人物為目標。",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "測試已儲存的規則時不能包含草稿、編輯或複製內容。",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "請測試發行名稱或已儲存的媒體檔案其中之一，不能兩者都測。",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "需要作品，以及發行名稱或已儲存的媒體檔案其中之一。",
  "error.reason.RULE_TITLE_REQUIRED": "需要作品。",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "此規則由社群套件追蹤。請透過追蹤的套件變更其設定，以維持成員修訂的一致性；或將其複製後自訂內容。",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "追蹤中規則包的自動更新已停用。",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "追蹤中的規則包已變更；請重新載入後重試。",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND": "找不到追蹤中的規則包。",
  "error.reason.RULE_TRACKED_RULE_REQUIRED": "缺少追蹤中的規則。",
  "error.reason.RULE_VALIDATION_ERROR": "規則驗證錯誤。",
  "error.reason.RULE_VALIDATION_FAILED": "規則驗證失敗。",
  "error.reason.RULE_VERSION_INVALID": "此版本不是有效的語意化版本。",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE": "票數不能為負數。",
  "error.reason.RULE_TEST_DETAILS_URL_UNSUPPORTED":
    "詳細資訊連結必須是 AnimeBytes 或 Nyaa 上的種子頁面。",
  "error.reason.RULE_TEST_INFO_HASH_INVALID":
    "資訊雜湊必須是 40 位十六進位數字或 32 個 base32 字元。",
  "error.reason.SCRIPTS_FACET_INVALID":
    "請僅為此指令碼選擇 Scryer 支援的媒體類型。",
  "error.reason.SCRIPTS_FACETS_UNREADABLE":
    "無法讀取此指令碼所限定的媒體類型。請先選擇其媒體類型，再啟用指令碼。",
  "error.reason.SCRIPTS_SCHEDULE_INVALID": "指令碼排程無效。",
  "settings.requestRulesDefault":
    "沒有啟用任何規則時，擁有自動核准權限的成員所提出的請求會被核准，其他請求則等待審查。",
  "settings.requestRuleEnabledUpdated": "已更新 {{name}}。",
  "settings.requestRuleRequesterFieldsHint":
    "此規則會讀取請求者欄位，需要「管理權限」才能儲存。",
  "requests.preflightReason": "原因：{{reason}}",
  "requests.preflightMetadataPartial":
    "Scryer 無法讀取此作品的完整中繼資料，因此將由人工決定。",
  "requests.leaseForever": "永久保留",
  "requests.leaseRequested": "請求保留 {{count}} 天",
  "requests.leaseDormant": "首次匯入起 {{count}} 天",
  "requests.leaseActive": "保留至 {{date}}",
  "requests.leaseExpired": "保留期已過期",
  "requests.leaseReleased": "保留已釋放",
  "requests.decisionTitle": "決策依據",
  "requests.decisionPolicySaid":
    "規則結果為 {{outcome}}；由其他條件做出了請求決策。",
  "requests.decisionVotes": "規則投票",
  "requests.decisionNothingToShow": "沒有規則對此請求提出意見。",
  "requests.decisionOutcomeAutoApprove": "依規則核准",
  "requests.decisionOutcomeManualReview": "送交人工審核",
  "requests.decisionOutcomeDeny": "依規則拒絕",
  "requests.denyReason": "拒絕原因：{{reasons}}",
  "requests.heldReason.titleDetails": "作品詳細資料無法使用",
  "requests.heldReason.notCollected": "尚未收集此作品的資訊",
  "requests.heldReason.libraryRecords": "媒體庫記錄無法使用",
  "requests.heldReason.watchlist": "待看清單不是最新",
  "requests.heldReason.lists": "清單無法使用",
  "requests.heldReason.storage": "可用空間未知",
  "requests.policyTagsLabel": "將被標記為",
  "requests.voteApprove": "核准",
  "requests.voteDeny": "拒絕",
  "requests.voteManual": "審核",
  "requests.voteAbstain": "無意見",
  "requests.voteNone": "未投票",
  "requests.voteFailed": "執行失敗",
  "requests.fallbackRuleManual": "某條規則要求由人工審核此請求。",
  "requests.fallbackHeld": "某條規則無法判定，因其依賴的某些資訊未知。",
  "requests.fallbackError": "某條規則執行失敗，因此請求轉交人工審核。",
  "requests.fallbackErrorRules": "{{rules}} 執行失敗，因此請求交由人員處理。",
  "requests.fallbackNoRuleMatched": "沒有規則符合此請求。",
  "requests.approvedLease": "保留時間",
  "requests.approvedLeaseKeepForever": "依請求永久保留",
  "requests.approvedLeaseKeepRequested": "依請求保留 {{count}} 天",
  "requests.approvedAudioLanguages": "音訊語言",
  "requests.approvedTags": "標籤",
  "requests.approvedTagsHelp":
    "核准時套用於作品。已預先填入規則輸出的標籤；您可在「設定 > 標籤」中新增或移除管理員定義的任何標籤。",
  "requests.approvedTagsNone": "不會套用任何標籤。",
  "requests.claimsShow": "保留權",
  "requests.claimsHide": "隱藏保留權",
  "requests.claimsEmpty": "沒有任何項目持有此作品。",
  "requests.claimExpiresAt": "持有至 {{date}}",
  "requests.claimDurationDays": "自首次匯入起 {{count}} 天",
  "requests.claimReleasedReason": "釋放原因：{{reason}}",
  "requests.claimStateDormant": "等待匯入",
  "requests.claimStateActive": "持有中",
  "requests.claimStateExpired": "已過期",
  "requests.claimStateReleased": "已釋放",
  "requests.claimStateConverted": "已取代",
  "requests.claimExtend": "延長",
  "requests.claimExtendTitle": "延長此持有期",
  "requests.claimExtendUntil": "持有至",
  "requests.claimMakePermanent": "永久保留",
  "requests.claimRelease": "釋放",
  "requests.claimReleaseTitle": "釋放此持有",
  "requests.claimReleaseReason": "原因",
  "requests.claimReleaseReasonPlaceholder": "解除此持有的原因",
  "requests.claimReleaseReasonHelp": "原因為必填；將記錄於持有項目中。",
  "status.requestApprovedClaimFailed":
    "已核准 {{name}}，但沒有任何項目持有它：{{error}}",
  "status.claimExtended": "已延長持有期。",
  "status.claimMadePermanent": "此作品現已永久保留。",
  "status.claimReleased": "已釋放持有。",
  "settings.refReqSectionInput": "— 正在決策的請求",
  "settings.refReqInputSchemaVersion": "此文件結構的版本；僅在新增欄位時變更",
  "settings.refReqInputEvaluationTime": "評估請求時的 RFC3339 時間戳記",
  "settings.refReqSectionNow": "— 評估時的時鐘，適用於依賴請求送達時間的規則",
  "settings.refReqNowWeekday": "UTC 星期幾，小寫英文（monday … sunday）",
  "settings.refReqNowHourUtc": "UTC 一天中的小時，0 至 23",
  "settings.refReqSectionRequester":
    "— 發起請求的人。讀取這些內容的比對器需要權限管理授權才能儲存",
  "settings.refReqRequesterUserId": "發起請求的帳號識別碼",
  "settings.refReqRequesterUsername": "發起請求的帳號使用者名稱",
  "settings.refReqRequesterAccountKind":
    "帳號的建立方式：local，或 external_auto_provisioned（首次透過身分提供者登入時建立的帳號）",
  "settings.refReqRequesterAppPermissions": "該帳號所擁有的全應用程式權限",
  "settings.refReqRequesterLibraryPermissions":
    "該帳號在被請求媒體庫上所擁有的權限",
  "settings.refReqRequesterLinkedProviders":
    "該帳號已關聯的媒體伺服器與身分識別提供者",
  "settings.refReqRequesterCreatedAt":
    "帳號建立時間；在 Scryer 開始記錄之前建立的帳號則缺失",
  "settings.refReqRequesterLastLoginAt":
    "帳號最後一次登入的時間；若 Scryer 沒有登入紀錄則缺失",
  "settings.refReqRequesterAccountAgeDays":
    "帳號建立至今的完整天數；若建立時間缺失則缺失",
  "settings.refReqSectionLibrary": "— 請求所針對的媒體庫",
  "settings.refReqLibraryId": "媒體庫識別碼",
  "settings.refReqLibraryName": "媒體庫名稱",
  "settings.refReqLibraryFacet":
    "媒體庫收錄的媒體類型（movie 電影、series 影集或 anime 動漫）",
  "settings.refReqLibraryIsDefault":
    "此媒體庫為其所屬類型的預設媒體庫時為 true",
  "settings.refReqSectionRequest": "— 請求的內容",
  "settings.refReqRequestOrigin": "請求來源（例如搜尋對話方塊）",
  "settings.refReqRequestTitle": "請求時讀取的作品標題",
  "settings.refReqRequestYear": "發行年份（若提供者已知）",
  "settings.refReqRequestExternalIds":
    "提供者識別碼；請參閱下方的 input.request.external_ids",
  "settings.refReqRequestQualityProfileId": "請求者選取的品質設定檔識別碼",
  "settings.refReqRequestQualityProfileName": "該設定檔的名稱",
  "settings.refReqRequestMonitorType":
    "請求者要求的監控類型，小寫且移除空格、連字號與底線（例如 allepisodes）",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "進階監控選擇所指定的季度數",
  "settings.refReqRequestMonitorSelectionSeasons":
    "進階監看選擇所列的季數，由小到大；沒有選擇時為 null",
  "settings.refReqRequestListIsWatchlist":
    "當清單是擁有者在已連結帳號上的稍後觀看清單時為 true",
  "settings.refReqRequestListSourceType":
    "提供者端的清單類型，小寫（例如 watchlist、plantowatch 或 list）",
  "settings.refReqRequestLeaseForever": "請求者要求永久保留媒體時為 true",
  "settings.refReqRequestLeaseDays":
    "請求者要求保留的天數；若要求永久保留則為 null",
  "settings.refReqRequestRequiredAudioLanguages":
    "請求者要求作品必須具備的音訊語言。null 表示交由媒體庫決定；空清單表示不設要求",
  "settings.refReqRequestPreferredAudioLanguages":
    "請求者偏好的音訊語言（依順序）。null 表示交由媒體庫決定",
  "settings.refReqSectionExternalIds":
    "— input.request.external_ids 上的提供者識別碼",
  "settings.refReqExternalIdsTmdb": "TMDB 識別碼（若提供者有提供）",
  "settings.refReqExternalIdsImdb": "IMDb 識別碼（若提供者有提供）",
  "settings.refReqExternalIdsTvdb": "TVDB 識別碼（若提供者有提供）",
  "settings.refReqSectionFacts":
    "— Scryer 對媒體及此請求者歷史記錄的了解。Scryer 無法觀察到的事實將會缺失，讀取缺失的事實會將請求暫緩交由人員處理",
  "settings.refReqFactsAgeRating": "分級所隱含的最低年齡",
  "settings.refReqFactsCertifications":
    "中繼資料所攜帶的每一項分級認證；請參閱下方的 input.facts.certifications[]",
  "settings.refReqFactsCertificationLabel":
    "美國分級標籤（例如 G、PG、PG-13、R）",
  "settings.refReqFactsCertificationRank":
    "該標籤的數值表示（數值越低越寬鬆），便於規則進行大小比較而非逐一列舉標籤",
  "settings.refReqFactsCommonsenseRecommended":
    "Common Sense Media 是否推薦該作品適合其年齡層",
  "settings.refReqFactsGenres": "作品的類型名稱",
  "settings.refReqFactsCanonicalTagKeys": "Scryer 為該作品定義的規範標籤鍵",
  "settings.refReqFactsThemes": "作品的主題名稱",
  "settings.refReqFactsIsAdult": "中繼資料是否將該作品標記為成人內容",
  "settings.refReqFactsRating": "綜合中繼資料評分",
  "settings.refReqFactsRatingsBySource": "依給予評分的來源為索引鍵的相同評分",
  "settings.refReqFactsTmdbVoteAverage": "TMDB 平均評分",
  "settings.refReqFactsTmdbVoteCount": "構成該平均評分的總票數",
  "settings.refReqFactsPopularity": "提供者熱門度分數",
  "settings.refReqFactsRuntimeMinutes": "以分鐘為單位的播放長度",
  "settings.refReqFactsOriginalLanguage": "原始語言代碼",
  "settings.refReqFactsCountry": "出品國家/地區",
  "settings.refReqFactsNetwork": "播出此作品的電視網/串流網路",
  "settings.refReqFactsStudio": "製作此作品的片廠/工作室",
  "settings.refReqFactsContentStatus":
    "提供者的內容狀態（例如 Continuing 播出中、Ended 已完結）",
  "settings.refReqFactsReleaseDate": "電影的上映日期",
  "settings.refReqFactsFirstAired": "影集首播日期",
  "settings.refReqFactsReleaseAgeDays": "發行或首播至今的天數",
  "settings.refReqFactsAwardCount": "中繼資料記錄的得獎數量",
  "settings.refReqFactsQualityProfileTiers": "請求者所選品質設定檔中的層級名稱",
  "settings.refReqFactsQualityProfileMaxResolution":
    "該設定檔允許的最高垂直解析度（像素）",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "該設定檔在首次抓取後是否持續升級",
  "settings.refReqFactsExistsInLibraryIds": "已收錄此作品的媒體庫",
  "settings.refReqFactsPreviousRequestCount": "此前任何人請求此作品的次數",
  "settings.refReqFactsPreviouslyDenied": "先前的請求中是否有一次被拒絕",
  "settings.refReqFactsPreviouslyApproved": "先前的請求中是否有一次獲准",
  "settings.refReqFactsPendingRequestCount": "此請求者仍處於等待狀態的請求數量",
  "settings.refReqFactsApprovedLast30d": "此請求者在過去三十天內獲准的請求數量",
  "settings.refReqFactsDeniedLast30d": "過去三十天內被拒絕的數量",
  "settings.refReqFactsTotalApproved": "此請求者歷史上累計獲准的請求總數",
  "settings.refReqFactsActiveLeaseCount": "此請求者目前持有租約的作品數量",
  "settings.refReqFactsDaysSinceLastRequest":
    "距離此請求者上次發起任何請求的天數",
  "settings.refReqFactsLibraryTitleCount": "目標媒體庫包含的作品數量",
  "settings.refReqFactsSeasonCount": "影集的季數，適用於影集",
  "settings.refReqFactsEpisodeCount": "影集的一般集數，適用於影集",
  "settings.refReqFactsAiredEpisodeCount": "截至評估當天已播出的集數",
  "settings.refReqFactsUnairedEpisodeCount": "尚未播出的集數",
  "settings.refReqFactsNextEpisodeAirDate": "下一集的播出日期",
  "settings.refReqFactsTheatricalReleaseDate": "院線上映日期，適用於電影",
  "settings.refReqFactsDigitalReleaseDate": "數位發行日期，適用於電影",
  "settings.refReqFactsPhysicalReleaseDate": "實體（光碟）發行日期，適用於電影",
  "settings.refReqFactsHomeReleaseAvailable": "電影是否已推出數位版或光碟",
  "settings.refReqFactsDaysUntilRelease": "距離電影首次發行的天數",
  "settings.refReqFactsOtherRequesterCount": "有多少其他成員請求過這部作品",
  "settings.refReqFactsPendingByOtherRequester":
    "其他成員對這部作品的請求是否仍在等待",
  "settings.refReqFactsOnRequesterWatchlist":
    "作品是否在請求者自己的稍後觀看清單上",
  "settings.refReqFactsRequesterWatchlistDays":
    "作品在請求者稍後觀看清單上的時間",
  "settings.refReqFactsListExcluded": "此作品是否受清單排除規則涵蓋",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "此請求者的請求已加入目標媒體庫的作品數",
  "settings.refReqFactsStorageRootId": "作品將存放的根資料夾",
  "settings.refReqFactsStorageAvailableBytes": "該根目錄的可用空間，以位元組計",
  "settings.refReqFactsStorageTotalBytes":
    "該根目錄所在檔案系統的總大小，以位元組計",
  "settings.refReqFactsStorageAvailablePercent": "該根目錄的可用空間百分比",
  "settings.refReqSectionCertifications":
    "— input.facts.certifications 中每個分級認證對應一項",
  "settings.refReqCertCountry": "頒發分級認證的國家/地區",
  "settings.refReqCertValue": "分級認證本身（例如 PG-13）",
  "settings.refReqCertSource": "分級認證的來源",
  "settings.refReqSectionObservations":
    "— 作為完整封裝的相同事實，適用於需要區分 absent 與 unknown 或讀取原因的規則。在此讀取事實會使該事實退出自動暫緩：您必須為三值邏輯的結果承擔責任。",
  "settings.refReqObsStatus":
    "known、absent 或 unknown。absent 表示來源已回應且無值；unknown 表示 Scryer 無法查明。在讀取 value 之前請先測試此項 — unknown 事實絕不會強制轉型為 false、0 或空字串。",
  "settings.refReqObsObservedAt": "觀察到該值的時間（若來源有記錄時間）",
  "settings.refReqObsReason":
    "穩定的機器代碼，說明事實為何為 unknown，或為何 absent 事實沒有值",
  "settings.refReqSectionObsCertifications":
    "— input.observations.certifications.value 中每個分級認證對應一項",
  "settings.refReqFactsAgeRatingValue":
    "分級隱含的最低年齡；當中繼資料未提供任何分級時為 absent，原因為 no_certification",
  "settings.refReqFactsCertificationsValue":
    "每個分級認證對應一項；請參閱下方的 input.observations.certifications.value[]",
  "settings.refReqFactsCertificationLabelValue":
    "美國分級標籤；當中繼資料不包含美國分級時為 absent",
  "settings.refReqFactsCertificationRankValue":
    "該標籤的數字表示（最低優先）；若該標籤非 Scryer 排名的標籤則為 absent",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "Common Sense Media 推薦該作品適合其年齡層時為 true",
  "settings.refReqFactsGenresValue":
    "去重後的類型名稱；若中繼資料未指定任何類型則為空清單",
  "settings.refReqFactsCanonicalTagKeysValue": "去重後的規範標籤鍵",
  "settings.refReqFactsThemesValue": "去重後的主題名稱",
  "settings.refReqFactsIsAdultValue": "中繼資料將作品標記為成人內容時為 true",
  "settings.refReqFactsRatingValue": "以數值表示的綜合評分",
  "settings.refReqFactsRatingsBySourceValue":
    "以來源名稱為索引鍵的物件，每個值代表該來源的評分",
  "settings.refReqFactsTmdbVoteAverageValue": "以數值表示的 TMDB 平均評分",
  "settings.refReqFactsTmdbVoteCountValue": "構成該平均評分的總票數",
  "settings.refReqFactsPopularityValue": "以數值表示的熱門度分數",
  "settings.refReqFactsRuntimeMinutesValue": "以整數分鐘為單位的播放長度",
  "settings.refReqFactsOriginalLanguageValue": "原始語言代碼",
  "settings.refReqFactsCountryValue": "出品國家/地區",
  "settings.refReqFactsNetworkValue": "電視網/串流網路名稱",
  "settings.refReqFactsStudioValue": "片廠/工作室名稱",
  "settings.refReqFactsContentStatusValue": "提供者的內容狀態字串",
  "settings.refReqFactsReleaseDateValue":
    "來源回報的上映日期，格式為 RFC3339 或 YYYY-MM-DD",
  "settings.refReqFactsFirstAiredValue":
    "來源回報的首播日期，格式為 RFC3339 或 YYYY-MM-DD",
  "settings.refReqFactsReleaseAgeDaysValue": "上映或首播至今的完整天數",
  "settings.refReqFactsAwardCountValue": "記錄的得獎數量；若無則確認為零",
  "settings.refReqFactsAwards":
    "作品獲得的所有獎項；請參閱下方的 input.facts.awards[]",
  "settings.refReqFactsAwardsValue":
    "每個獲得的獎項一筆項目；未獲獎時為已知的空清單。請參閱下方的 input.observations.awards.value[]",
  "settings.refReqSectionAwards":
    "— input.facts.awards 中每個獲得的獎項一筆項目",
  "settings.refReqSectionObsAwards":
    "— input.observations.awards.value 中每個獲得的獎項一筆項目",
  "settings.refReqAwardName": "獎項名稱",
  "settings.refReqAwardId": "獎項的 Wikidata ID（例如 Q102427）",
  "settings.refReqAwardYear": "獲獎年份（如已知）",
  "settings.refReqAwardRecipient": "得獎者：作品本身，或為該作品獲獎的人",
  "settings.refReqAwardRecipientId": "得獎者的 Wikidata ID",
  "settings.refReqAwardGivenTo":
    "作品獲獎時為 work，有人為該作品獲獎時為 person",
  "settings.refReqFactsQualityProfileTiersValue":
    "所選設定檔中的層級名稱，依設定檔順序排列",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "設定檔允許的最高垂直解析度（像素）",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "設定檔在首次抓取後是否持續升級時為 true",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "已收錄此作品的媒體庫識別碼；若無則為空清單",
  "settings.refReqFactsPreviousRequestCountValue":
    "所有請求者先前對此作品發起請求的次數",
  "settings.refReqFactsPreviouslyDeniedValue":
    "先前請求中曾有一次被拒絕時為 true",
  "settings.refReqFactsPreviouslyApprovedValue":
    "先前請求中曾有一次獲准時為 true",
  "settings.refReqFactsPendingRequestCountValue":
    "此請求者仍在等待決定的請求數量",
  "settings.refReqFactsApprovedLast30dValue":
    "過去三十天內獲准的數量（以評估時間計算）",
  "settings.refReqFactsDeniedLast30dValue":
    "過去三十天內被拒絕的數量（以評估時間計算）",
  "settings.refReqFactsTotalApprovedValue": "此請求者累計獲准的請求數量",
  "settings.refReqFactsActiveLeaseCountValue":
    "此請求者目前持有租約的作品數量（包含休眠中租約）",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "自請求者前次請求以來的完整天數；若為首次請求則 absent，原因為 no_previous_request",
  "settings.refReqFactsLibraryTitleCountValue": "目標媒體庫中的作品數量",
  "settings.refReqFactsSeasonCountValue":
    "季數；電影為 absent，原因為 not_a_series；請求未帶影集結構時為 unknown，原因為 metadata_unavailable",
  "settings.refReqFactsEpisodeCountValue":
    "一般集數；absent 與 unknown 的情況同 season_count",
  "settings.refReqFactsAiredEpisodeCountValue":
    "提出請求時已播出的集數，加上排定在評估當天或之前播出的集數",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count 減去 aired_episode_count，不會小於零",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "評估當天之後第一集的 YYYY-MM-DD；沒有排定時為 absent，原因為 no_scheduled_episode",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "YYYY-MM-DD；沒有時為 absent，原因為 no_theatrical_release_date，影集則為 not_a_movie；日期未蒐集時為 unknown，原因為 not_yet_collected 或 metadata_unavailable",
  "settings.refReqFactsDigitalReleaseDateValue":
    "YYYY-MM-DD；沒有時為 absent，原因為 no_digital_release_date；其餘同 theatrical_release_date",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "YYYY-MM-DD；沒有時為 absent，原因為 no_physical_release_date；其餘同 theatrical_release_date",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "數位或實體日期在評估當天或之前時為 true",
  "settings.refReqFactsDaysUntilReleaseValue":
    "距離最早已知日期的完整天數；已發行時為 absent，原因為 already_released；沒有已知日期時原因為 no_release_date",
  "settings.refReqFactsOtherRequesterCountValue":
    "不同的其他請求者人數；Scryer 無法讀取請求時為 unknown，原因為 catalog_unavailable",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "其他成員的請求仍在等待決定時為 true；unknown 的情況同 other_requester_count",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "請求者連結且已同步的稍後觀看清單包含此作品時為 true；未連結時為 absent，原因為 no_watchlist_linked；清單不可信時為 unknown，原因為 watchlist_not_synced、watchlist_stale 或 list_store_unreadable",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "首次出現在清單上至今的完整天數；不在清單上時為 absent，原因為 not_on_a_watchlist；其餘同 on_requester_watchlist",
  "settings.refReqFactsListExcludedValue":
    "適用所有清單或此請求來源清單的排除規則列出此作品時為 true；無法讀取時為 unknown，原因為 list_exclusions_unavailable",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "目標媒體庫中由此請求者的請求建立的作品數；無法計算時為 unknown，原因為 requester_titles_unavailable",
  "settings.refReqFactsStorageRootIdValue":
    "媒體庫預設根目錄或第一個根目錄的識別碼；媒體庫沒有根目錄時為 unknown，原因為 storage_root_unavailable",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Scryer 最近一次量測根目錄時的可用位元組，最多十分鐘前；observed_at 標示時間。無法得知時為 unknown，絕不為零，原因為 storage_not_sampled、storage_sample_stale 或 storage_capacity_unavailable",
  "settings.refReqFactsStorageTotalBytesValue":
    "同一次量測的總位元組；unknown 的情況同 storage_available_bytes",
  "settings.refReqFactsStorageAvailablePercentValue":
    "同一次量測的可用位元組乘以 100 再除以總位元組；unknown 的情況同 storage_available_bytes",
  "settings.refReqRequestList":
    "提交此請求的清單；見下方 input.request.list。手動請求時不存在",
  "settings.refReqSectionRequestList":
    "— 清單請求背後的清單，位於 input.request.list。手動請求及無法讀取清單時不存在",
  "settings.refReqRequestListSubscriptionId": "清單的識別碼",
  "settings.refReqRequestListName": "清單名稱；個人清單從不命名，因此不存在",
  "settings.refReqRequestListScope": "public 或 personal",
  "settings.refReqRequestListMode":
    "清單如何處理其項目：add、hold、request 或 discover",
  "settings.refReqRequestListProvider": "清單提供者",
  "settings.refReqRequestListOwnerIsRequester": "清單擁有者就是請求者時為真",
  "settings.refReqRequestListOwnerListPolicy":
    "擁有者的清單政策：auto、approval 或 none；未儲存時為 approval",
  "settings.refReqRequestListRank": "項目在清單上的排名；清單未排名時不存在",
  "move.dialogTitle": "移動標題",
  "move.destinationLibrary": "目標庫",
  "move.destinationRoot": "目標根目錄",
  "move.destinationRootPlaceholder": "選擇根目錄",
  "move.actionHeading": "移動到…",
  "move.actionDescription":
    "將該標題的檔案移動到另一個根目錄，或移動到另一個庫。",
  "move.actionButton": "移動到…",
  "move.kindRootHeading": "移動到另一個根目錄",
  "move.kindLibraryHeading": "移動到另一個庫",
  "move.noOtherRoots":
    "當前庫沒有其他可作為目標的根目錄。請為該庫新增根目錄，或把該標題移動到另一個庫。",
  "move.noOtherLibraries": "你沒有管理其他可接收此標題的庫。",
  "move.back": "返回",
  "move.next": "下一步",
  "move.destinationNoSelection": "未選擇任何標題。",
  "move.destinationMixedSourceLibraries":
    "所選內容跨越多個庫；請一次移動一個庫。",
  "move.destinationCrossLibraryNotice":
    "這些標題將離開當前庫，成為 {{library}} 的一部分。",
  "move.transferIntoLibrary": "將轉移到 {{library}}。",
  "move.sameNameWarning":
    "{{library}} 中已有名為“{{title}}”的標題。Scryer 從不按名稱合併，因此本次轉移後會保留兩個同名標題。",
  "move.ambiguousDestinationHelp":
    "目標庫中有多個標題與此標題具有相同的標識，Scryer 不會替你猜測。請先在目標庫中理清標識，然後再移動此標題。",
  "move.ambiguousCandidateShared": "共享 {{identities}}",
  "move.mergeStatement":
    "將合併到“{{title}}”。兩者合為一個標題：此標題的標識被併入，並以“{{title}}”的設定為準。",
  "move.mergeSummaryHeading": "這次合併會做什麼",
  "move.mergeNoDetails": "這次合併不會帶走其他內容。",
  "move.mergeBlockedHeading": "此合併無法執行：以下記錄無法遷移。",
  "move.mergeCarried":
    "{{files}} 個媒體檔案和 {{history}} 條歷史記錄會一併帶過去。",
  "move.mergeDropped":
    "被合併標題的其他 {{count}} 條記錄不會被接管，將隨其一併退役。",
  "move.mergeRoleChangesHeading": "{{demotions}} 個檔案將成為附加副本",
  "move.mergeRoleChangesHeadingPlain": "檔案角色",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "“{{title}}”已有這些劇集的主檔案。傳入的檔案將作為附加副本保留，已有的檔案不會被替換。",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "“{{title}}”已有主檔案。傳入的檔案將作為附加副本保留，已有的檔案不會被替換。",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "本次移動中的另一個檔案已是這些劇集的主檔案，因此這些檔案將作為附加副本保留。",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "本次移動中的另一個檔案已是主檔案，因此該檔案將作為附加副本保留。",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "這些檔案在此處登記在兩個劇集下，而在目標處它們是同一劇集。在那裡每個檔案只登記一次。",
  "move.mergeRoleUnnamedFile": "檔案 {{id}}",
  "move.catalogOnlyFastPath":
    "這些標題在硬碟上沒有檔案，因此這只是目錄重新分配：不移動任何內容，也無需選擇模式。",
  "move.selectDestinationPrompt": "選擇一個目標根目錄以檢視計劃。",
  "move.previewLoading": "正在生成計劃…",
  "move.gatheringInfo": "正在收集所有資訊…",
  "move.methodManaged": "由 Scryer 移動檔案",
  "move.methodManual": "我會自行移動檔案",
  "move.manualLoading": "正在載入資料夾指引…",
  "move.manualInstructions": "移動檔案後，請返回此處並按「下一步」。",
  "move.changeDestination": "變更目的地",
  "move.manualMappingChanged":
    "目錄位置已變更。在再次按「下一步」之前，請先檢查更新後的資料夾。",
  "move.facetConversion":
    "此次移動會將媒體類型從{{from}}變更為{{to}}。檔案名稱維持不變。",
  "move.facetConversionSampled": "僅檢查了部分標題，其他設定也可能受影響。",
  "move.facetSettingsChange": "移動後作用會改變的設定：",
  "move.facetSettingsUnused": "保留但不再使用的設定：",
  "move.facetSettingsRemoved": "將被移除的值：",
  "move.facetSettingMalScore": "MyAnimeList 評分",
  "move.facetSettingAnimeType": "動漫類型",
  "move.facetSettingAnimeStatus": "動漫狀態",
  "move.manualStructure":
    "請使用下方的目的地資料夾，保留檔案名稱與相對目錄結構。「下一步」將更新目錄並確認您已移動檔案；Scryer 不會檢查或變更這些檔案。",
  "move.manualSource": "目前資料夾",
  "move.manualDestination": "移至資料夾",
  "move.retryInstructions": "重新載入指引",
  "move.previewFailed": "無法預覽此次移動。",
  "move.planChanged": "自你預覽以來計劃已經變化。確認前請檢視新的計劃。",
  "move.rePreview": "重新預覽",
  "move.summaryTitles": "標題",
  "move.summaryFiles": "檔案",
  "move.summarySize": "總大小",
  "move.sampledItems": "樣本",
  "move.blockedHeading": "{{count}} 個標題暫時無法移動",
  "move.blockedHelp": "取消選擇它們以移動其餘內容，或等待其任務完成。",
  "move.deselect": "取消選擇",
  "move.deselectedCount": "已從本次移動中移除 {{count}} 個標題。",
  "move.restoreSelection": "恢復選擇",
  "move.titleFileSummary": "{{files}} 個檔案 · {{size}}",
  "move.freeSpaceRequired": "目標需要 {{required}}；可用 {{available}}。",
  "move.freeSpaceUnknown": "未知",
  "move.freeSpaceInsufficient": "目標位置的可用空間不足。",
  "move.startRefusedNoSpace":
    "目標位置的可用空間不足以完成此次移動。請釋放空間或減少要移動的作品數量後重試。",
  "move.freeSpaceNotProbed": "無法測量目標卷。",
  "move.freeSpaceRecycleOtherVolume":
    "資源回收筒位於另一個捲上，需要 {{required}}。",
  "move.typedConfirmationPrompt": "輸入短語以確認",
  "move.confirm": "開始移動",
  "move.startFailed": "無法開始移動。",
  "move.operationLoading": "正在載入操作…",
  "move.operationLoadFailed": "無法載入該操作。",
  "move.operationMissing": "該操作已不存在。",
  "move.operationProgress": "標題 {{titles}} · 檔案 {{files}} · {{bytes}}",
  "move.transferShowMore": "顯示更多",
  "move.groupShowing": "顯示 {{shown}} / {{total}}",
  "move.groupShowMore": "再顯示 {{count}} 個",
  "move.transferFilesForTitle": "顯示 {{title}} 的檔案",
  "move.transferFilePath": "檔案",
  "move.transferCopyProgress": "放置進度",
  "move.transferPlacementAwaitingComparison": "等待比對",
  "move.transferVerifyProgress": "驗證進度",
  "move.transferNoFiles": "此作品沒有檔案傳輸。",
  "move.transferFileState.QUEUED": "已排入佇列",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "等待儲存空間 · 每 2 分鐘檢查一次",
  "move.transferFileState.DUPLICATE": "重複檔案 (未複製)",
  "move.transferFileState.MOVING": "移動中",
  "move.transferFileState.VERIFYING": "驗證中",
  "move.transferFileState.COMPARING": "正在比對檔案",
  "move.transferFileState.RECORDING": "正在記錄結果",
  "move.transferFileState.DONE": "完成",
  "move.transferFileState.FAILED": "錯誤",
  "move.transferFileState.BLOCKED": "已封鎖",
  "move.transferFileState.CANCELED": "已取消",
  "move.transferFileState.NOT_PROCESSED": "未處理",
  "move.transferShowLess": "顯示較少",
  "move.transferOverallProgress": "整體進度",
  "move.transferEstimating": "正在估算…",
  "move.transferDisconnected": "正在重新連線…",
  "move.transferEta": "剩餘約 {{minutes}} 分鐘",
  "move.transferColumnTitle": "標題",
  "move.transferColumnStatus": "狀態",
  "move.transferColumnFiles": "已完成/總計檔案",
  "move.transferColumnCurrentFile": "目前檔案",
  "move.transferColumnProgress": "進度",
  "move.transferRange": "第 {{from}}–{{to}} 項，共 {{total}} 項",
  "move.transferPrevious": "上一步",
  "move.transferNext": "下一步",
  "move.transferActive": "{{copying}} 個正在移動 · {{verifying}} 個正在驗證",
  "move.transferActiveRecording":
    "{{copying}} 個移動中 · {{verifying}} 個驗證中 · {{recording}} 個記錄中",
  "move.transferTitleRecording": "正在記錄結果",
  "move.transferDetailPending": "沒有更多詳細資訊。",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst": "{{from}} 與 {{to}} 重複，已去重",
  "move.cancelAction": "取消操作",
  "move.cancelRequested": "已請求取消；操作會在下一個標題處停止。",
  "move.cancelNotPossible": "該操作已經結束。",
  "move.cancelFailed": "無法請求取消。",
  "move.cancelDraining": "將在下一個標題處停止",
  "move.resumeAction": "繼續",
  "move.resumeRequested": "正在從最後一個已校驗檢查點繼續。",
  "move.resumeNotPossible": "該操作無法繼續。",
  "move.resumeFailed": "無法繼續該操作。",
  "move.retryAction": "重試",
  "move.retryRequested": "正在從上次驗證的檢查點重試。",
  "move.retryNotPossible": "此操作無法重試。",
  "move.retryFailed": "重試操作失敗。",
  "move.abandonAction": "放棄",
  "move.abandonRequested":
    "已放棄。其作品與根目錄已釋放；已完成的作品保持不變，當儲存裝置恢復後可點擊「重試」以移動其餘部分。",
  "move.abandonNotPossible": "此操作已停止。",
  "move.abandonFailed": "放棄操作失敗。",
  "move.stalledNoRunner": "無執行程序",
  "move.stalledGuidance":
    "目前沒有執行程序處理此操作。若儲存裝置已恢復，請按「繼續」。若無法恢復，請按「放棄」以釋放其作品與根目錄；之後即可重試。",
  "move.planAgainAction": "重新規劃",
  "move.planAgainTitleAction": "重新規劃此作品",
  "move.planAgainFailed": "無法開啟移動對話方塊。",
  "move.planAgainCatalogBlocked":
    "{{count}} 部作品未包含在「重新規劃」中，因為在驗證檔案後其目錄更新未完成；「重試」可完成這些更新。",
  "move.reason.ownership_conflict":
    "另一個操作仍佔用部分作品或根目錄。請等待其完成 (或取消該操作)，然後重試。",
  "move.reason.storage_error":
    "檔案無法讀取或寫入。未從來源端移除任何檔案。請解決儲存問題 (可用空間、權限、掛載)，然後重試；已通過驗證的檔案不會再次複製。",
  "move.reason.verification_mismatch":
    "複製的檔案與來源不符。來源檔案未受影響且未信任複製的檔案。請重試；若相同檔案再次失敗，請檢查目的地磁碟。",
  "move.reason.stale_plan":
    "取得預覽後，規劃底層的狀態已變更。已完成的作品狀態一致。請重新規劃移動以取得全新預覽。",
  "move.reason.merge_unavailable":
    "此作品無法再合併至其目的地。請修復目的地作品 (或取消選取)，然後再次規劃移動。",
  "move.reason.catalog_write_failed":
    "檔案已複製並通過驗證，但目錄更新失敗。未從來源端移除任何內容。請重試以完成目錄更新；在成功之前請勿為此作品規劃新的移動。",
  "move.reason.source_cleanup_failed":
    "移動已完成，但無法移除舊副本。請重試以將其移除，或確認作品能從新位置播放後自行刪除舊資料夾。",
  "move.reason.stranded": "此操作已接受但從未執行。請重試，或重新規劃移動。",
  "move.reason.canceled":
    "已在作品邊界處取消。已完成的作品保持不變；請重試以移動其餘部分。",
  "move.reason.abandoned":
    "已放棄。已完成的作品保持不變。待儲存裝置恢復後可重試。",
  "move.reason.root_unavailable":
    "此操作所需的根資料夾不可用。請在重新掛載後繼續，或放棄操作以釋放其作品。",
  "move.class.ROOT_MOVE": "移動到目標根目錄",
  "move.class.CROSS_LIBRARY_TRANSFER": "轉移到其他庫",
  "move.class.CATALOG_ONLY": "僅目錄（硬碟上無檔案）",
  "move.class.NO_OP": "已在目標位置",
  "move.class.NEEDS_RESOLUTION": "需要決定",
  "move.class.INCOMPATIBLE": "無法前往那裡",
  "move.planKind.MOVE": "移動",
  "move.planKind.RENAME": "重新命名",
  "move.planKind.MERGE": "合併",
  "move.planKind.DEDUP": "可能與相同檔案合併",
  "move.planKind.CATALOG_CHANGE": "目錄變更",
  "move.planKind.ROLE_CHANGE": "角色變更",
  "move.planKind.NO_OP": "無變化",
  "move.planKind.BLOCKED": "已阻止",
  "move.planKind.UNMANAGED_CONTENT": "未納管的內容",
  "move.planKind.WARNING": "警告",
  "move.operationState.QUEUED": "排隊中",
  "move.operationState.PREPARING": "準備中",
  "move.operationState.MOVING": "移動中",
  "move.operationState.VERIFYING": "校驗中",
  "move.transferDismiss": "關閉",
  "move.operationState.RECONCILING": "對賬中",
  "move.operationState.CLEANING_UP": "清理中",
  "move.operationState.COMPLETED": "已完成",
  "move.operationState.COMPLETED_WITH_WARNINGS": "已完成（有警告）",
  "move.operationState.CANCELED": "已取消",
  "move.operationState.FAILED": "已失敗",
  "move.checkpointState.PENDING": "待處理",
  "move.checkpointState.MOVING": "移動中",
  "move.checkpointState.VERIFYING": "校驗中",
  "move.checkpointState.RECONCILING": "對賬中",
  "move.checkpointState.CLEANING_UP": "清理中",
  "move.checkpointState.COMPLETED": "已完成",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "已完成（有警告）",
  "move.checkpointState.SKIPPED": "已跳過",
  "move.checkpointState.BLOCKED": "已阻止",
  "move.checkpointState.FAILED": "已失敗",
  "move.operationType.TITLE_FOLDER_RECOVERY": "作品資料夾復原（保留原始檔案）",
  "move.operationType.FOLDER_REASSIGNMENT": "資料夾重新分配",
  "move.operationType.ROOT_MOVE": "根目錄移動",
  "move.operationType.ROOT_CHANGE": "根目錄變更",
  "move.operationType.ROOT_CONSOLIDATION": "根目錄合併",
  "move.operationType.CROSS_LIBRARY_TRANSFER": "跨庫轉移",
  "move.toastPreparing": "正在準備…",
  "move.toastTitlesProgress": "{{current}} / {{total}} 個標題",
  "move.toastDoneSubtitle": "移動完成 · {{count}} 個標題",
  "move.toastWarningsSubtitle": "已完成（有警告）· {{count}} 個標題",
  "move.toastWarningsChip": "部分標題需要在活動中檢視。",
  "move.toastFailedSubtitle": "移動失敗",
  "move.toastCanceledSubtitle": "移動已取消",
  "move.startedHeading": "移動已開始。可在“活動”中跟蹤進度。",
  "move.viewInActivity": "在活動中檢視",
  "rootChange.rowAction": "更改根目錄",
  "rootChange.unavailableWhileUnsaved": "請先儲存或放棄未儲存的根目錄改動。",
  "rootChange.dialogTitle": "更改根目錄",
  "rootChange.dialogDescription":
    "{path} 上的所有內容都會移動。整根操作不能落下任何一個條目。",
  "rootChange.destinationHeading": "這個根目錄去往何處",
  "rootChange.destinationNewPath": "一個新路徑",
  "rootChange.destinationNewPathHelp":
    "根目錄保留其身份和條目歸屬，只有路徑會改變。",
  "rootChange.destinationExistingRoot": "本媒體庫的另一個根目錄",
  "rootChange.destinationExistingRootHelp":
    "這個根目錄會併入你選擇的根目錄，其配置隨後被停用。",
  "rootChange.destinationNoOtherRoots": "本媒體庫沒有可供併入的其他根目錄。",
  "rootChange.destinationPathPlaceholder": "/mnt/new-disk/movies",
  "rootChange.planChanged": "自你預覽以來計劃已發生變化。請在確認前重新預覽。",
  "rootChange.previewFailed": "無法預覽此次根目錄更改。",
  "rootChange.previewing": "正在讀取整個根目錄。",
  "rootChange.preview": "預覽",
  "rootChange.confirm": "開始",
  "rootChange.startFailed": "無法開始此次根目錄更改。",
  "rootChange.startedHeading": "根目錄更改已開始。可在活動中跟蹤。",
  "rootChange.viewInActivity": "在活動中檢視",
  "rootChange.identityKeepsRoot":
    "該根目錄保留其身份以及全部 {titles} 項條目歸屬。",
  "rootChange.identityKeepsDefault": "它仍然是本媒體庫的預設根目錄。",
  "rootChange.identityLosesDefault": "它不再是本媒體庫的預設根目錄。",
  "rootChange.consolidationStatement":
    "該根目錄上的全部 {titles} 個條目都會移動到你選擇的根目錄。",
  "rootChange.consolidationRetiresConfiguration":
    "源根目錄的配置會在所有內容落位、資源回收筒處理全部完成之後停用。",
  "rootChange.defaultTransfers":
    "目標根目錄將成為本媒體庫的預設根目錄，新內容會儲存到那裡。",
  "rootChange.defaultStays": "本媒體庫的預設根目錄不變。",
  "rootChange.accountingHeading": "該根目錄上的每一個條目",
  "rootChange.accountingAssigned": "已歸屬",
  "rootChange.accountingRelocating": "移動",
  "rootChange.accountingCatalogOnly": "僅目錄記錄",
  "rootChange.accountingBlocked": "受阻",
  "rootChange.accountingDoesNotClose": "各項數字與總數不符。請勿確認此計劃。",
  "rootChange.blockedTitlesHeading": "有 {count} 個條目無法進入本次操作。",
  "rootChange.blockedTitlesNoExclude":
    "請在開始前修復。整根操作不能落下任何一個條目。",
  "rootChange.groupsHeading": "這次合併會做什麼",
  "rootChange.group.movingIntoUnusedFolders": "移入空閒資料夾",
  "rootChange.group.mergingWithDestinationTitles": "合併",
  "rootChange.group.folderNameCollisions": "資料夾名已被佔用",
  "rootChange.group.mediaCollisions": "媒體檔名已被佔用",
  "rootChange.group.dedupEligibleFiles": "可能相同",
  "rootChange.group.companionCollisions": "附屬檔名已被佔用",
  "rootChange.group.untrackedSourceEntries": "源端未跟蹤項",
  "rootChange.renamedFoldersHeading": "會改名的資料夾",
  "rootChange.renamedFoldersSampled": "此處僅列出前若干個資料夾。",
  "rootChange.contentHeading": "該根目錄上有什麼",
  "rootChange.contentManaged": "已跟蹤的媒體",
  "rootChange.contentCompanions": "附屬檔案",
  "rootChange.contentUnknown": "無法解釋",
  "rootChange.contentSampled": "此處僅列出前若干條。",
  "rootChange.unknownContentHelp":
    "有 {bytes} 的內容不受任何跟蹤。它們不會被移動，也不會被刪除，因此舊位置會保留。",
  "rootChange.retirementHeading": "此後的舊位置",
  "rootChange.retirementEmptyDirectoriesOnly":
    "只會刪除空目錄：共 {count} 個。",
  "rootChange.retirementVerificationFirst":
    "在目標副本通過校驗之前，源端不會刪除任何內容。",
  "rootChange.retirementRetainedHeading": "連同內容一併保留：",
  "rootChange.retirementBlockedHeading": "在下列問題解決之前，舊位置會保留：",
  "rootChange.retirementPermitted": "沒有任何因素阻止停用舊位置。",
  "rootChange.verificationStatement":
    "在任何原始檔進入資源回收筒之前，會在目標端完整校驗 {files} 個檔案（{bytes}）。",
  "rootChange.insufficientSpace": "目標位置沒有本次所需的 {required} 空間。",
  "rootChange.typedConfirmationPrompt": "輸入該短語以確認",
  "rootChange.reason.root_identity_retained":
    "根目錄保留其身份，只有路徑改變。",
  "rootChange.reason.catalog_only_root_change":
    "沒有已跟蹤的檔案，因此這只是目錄記錄上的重新歸屬。",
  "rootChange.reason.title_blocked_for_root_change":
    "該條目暫時無法進入根目錄更改。",
  "rootChange.reason.unknown_root_content":
    "根目錄上沒有任何條目能解釋的內容。",
  "rootChange.reason.source_retirement_blocked": "舊位置暫時無法停用。",
  "rootChange.reason.file_outside_title_folder":
    "一個位於其條目資料夾之外的已跟蹤檔案。",
  "rootChange.reason.hardlinked_source":
    "原始檔還有其他硬連結，它們不會隨移動一起走。",
  "rootChange.reason.roots_consolidated":
    "該根目錄上的每個條目都會移動到目標根目錄。",
  "rootChange.reason.default_root_transferred":
    "目標根目錄將成為本媒體庫的預設根目錄。",
  "rootChange.reason.moves_into_unused_folder": "移入一個無人佔用的資料夾。",
  "rootChange.reason.merges_with_destination_title":
    "與共享同一身份的目標條目合併。",
  "rootChange.reason.folder_name_uniqued":
    "目標端的資料夾名已被佔用，因此此資料夾會改名。",
  "rootChange.reason.catalog_only_consolidation":
    "沒有已跟蹤的檔案，因此這只是目錄記錄上的重新歸屬。",
  "rootChange.reason.destination_folder_exists": "目標資料夾已存在。",
  "rootChange.retirementBlocker.blocked_titles": "有些條目無法進入本次操作。",
  "rootChange.retirementBlocker.unexplained_source_content":
    "源端有無法解釋的內容。",
  "rootChange.refusal.root_change_path_not_absolute": "請填寫絕對路徑。",
  "rootChange.refusal.root_change_paths_overlap":
    "新路徑位於舊路徑之內，或者反過來。",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "該根目錄是符號連結。請先將其指向真實目錄。",
  "rootChange.refusal.root_change_source_root_unavailable":
    "該根目錄當前不可讀，因此無法規劃其內容。",
  "rootChange.refusal.root_change_destination_not_empty":
    "新路徑中已有內容。請選擇一個空目錄或新目錄。",
  "rootChange.refusal.root_change_destination_parent_missing":
    "新路徑的上級目錄不存在。",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "該路徑已被配置為另一個媒體庫的根目錄。",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "該路徑與自訂資源回收筒重疊：它既不能包含資源回收筒，也不能位於其中。",
  "rootChange.refusal.root_holds_unreadable_titles":
    "這些根目錄之一中有作品的媒體類型無法由此版本的 Scryer 讀取，因此無法更改根目錄。",
  "rootChange.refusal.root_change_mode_not_supported":
    "更改根目錄總是移動檔案；此處不提供“檔案已就位”。",
  "rootChange.refusal.root_consolidation_path_not_absolute": "請填寫絕對路徑。",
  "rootChange.refusal.root_consolidation_same_root": "根目錄不能併入其自身。",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "這兩個根目錄中的一個位於另一個之內。",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "該根目錄是符號連結。請先將其指向真實目錄。",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "該根目錄當前不可讀，因此無法規劃其內容。",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "目標根目錄當前不可讀，因此無法針對其已有內容進行規劃。",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    "合併總是移動檔案；此處不提供“檔案已就位”。",
  "indexerSearch.queryPlaceholder": "在所有索引器中搜索釋出…",
  "indexerSearch.scope.indexers": "索引器",
  "indexerSearch.scope.indexersAll": "全部（{{count}}）",
  "indexerSearch.scope.indexersSome": "已選 {{count}} 個",
  "indexerSearch.scope.indexersAllOption": "所有索引器",
  "indexerSearch.scope.categories": "分類",
  "indexerSearch.advanced": "高階",
  "indexerSearch.advanced.minSize": "最小體積",
  "indexerSearch.advanced.maxSize": "最大體積",
  "indexerSearch.advanced.minSeeders": "最少做種數",
  "indexerSearch.advanced.maxAge": "最長時間",
  "indexerSearch.advanced.limit": "結果上限",
  "indexerSearch.page.next": "下一頁",
  "indexerSearch.page.localSort":
    "排序與篩選只套用於此頁。每個新頁面都依伺服器的最新優先順序。",
  "indexerSearch.page.pending": "部分索引器仍在搜尋。繼續以檢查更多結果。",
  "indexerSearch.error.capacity":
    "搜尋快取已滿。請在其他搜尋完成後開始新的搜尋。",
  "indexerSearch.error.cursor": "某個索引器重複了其分頁游標，無法繼續此搜尋。",
  "indexerSearch.error.offset": "此搜尋接續無效。請重新開始搜尋。",
  "indexerSearch.error.cancelled": "此搜尋已取消。",
  "indexerSearch.error.expired": "此頁面已過期。請重新開始搜尋。",
  "indexerSearch.error.limited": "所有選取的索引器都在冷卻中。請稍後再試。",
  "indexerSearch.error.unavailable": "沒有選取的索引器能回應此搜尋。",
  "indexerSearch.unit.gib": "GiB",
  "indexerSearch.unit.days": "天",
  "indexerSearch.unit.perIndexer": "每個索引器",
  "indexerSearch.saveSearch": "已儲存",
  "indexerSearch.saveCurrentSearch": "儲存當前搜尋",
  "indexerSearch.savedSearchesEmpty": "尚無儲存的搜尋。",
  "indexerSearch.health.releases": "{{count}} 個釋出",
  "indexerSearch.health.indexers": "索引器 {{answered}}/{{total}}",
  "indexerSearch.health.elapsed": "{{seconds}} 秒",
  "indexerSearch.health.stillSearching":
    "{{total}} 箇中有 {{count}} 個仍在搜尋",
  "indexerSearch.health.failed": "失敗",
  "indexerSearch.health.coolingDown": "冷卻中",
  "indexerSearch.health.partial": "{{count}} · 部分",
  "indexerSearch.health.skipped": "跳過",
  "indexerSearch.skipReason.indexerDisabled": "索引器已停用",
  "indexerSearch.skipReason.temporarilyDisabled": "暫時停用",
  "indexerSearch.skipReason.temporarilyDisabledUntil": "暫時停用至 {{time}}",
  "indexerSearch.skipReason.backedOff": "因近期失敗而暫停",
  "indexerSearch.skipReason.backedOffUntil": "暫停至 {{time}}",
  "indexerSearch.skipReason.noTextSearch": "不支援文字搜尋",
  "indexerSearch.skipReason.queryBudget": "已超出查詢配額",
  "indexerSearch.skipReason.queryBudgetUntil": "已超出查詢配額，至 {{time}}",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "已超出查詢配額，{{seconds}} 秒後可再次查詢",
  "indexerSearch.queryBudget.partlySearched":
    "只搜尋了部分：查詢配額停止了其餘請求。已送出請求的結果會保留。",
  "indexerSearch.caps.fresh": "功能來自快取快照",
  "indexerSearch.caps.managed": "功能來自受管理的索引器",
  "indexerSearch.caps.refreshed": "已重新整理功能",
  "indexerSearch.caps.stale": "使用先前的功能",
  "indexerSearch.caps.permissive": "功能不明；嘗試要求的搜尋",
  "indexerSearch.caps.provider": "由提供者宣告的功能",
  "indexerSearch.caps.unknown": "無法取得功能來源",
  "indexerSearch.caps.refreshFailed": "功能重新整理失敗",
  "indexerSearch.caps.refreshDeferred": "功能重新整理已延後",
  "indexerSearch.caps.refreshUnavailable": "無法重新整理功能",
  "indexerSearch.caps.retryAfter": "提供者重試延遲：{{seconds}} 秒",
  "indexerSearch.health.retryFailed": "重試失敗項",
  "indexerSearch.refine.title": "篩選",
  "indexerSearch.refine.reset": "重設",
  "indexerSearch.facet.protocol": "協議",
  "indexerSearch.facet.resolution": "解析度",
  "indexerSearch.facet.source": "來源",
  "indexerSearch.facet.videoCodec": "影片編碼",
  "indexerSearch.facet.audioCodec": "音訊編碼",
  "indexerSearch.facet.audioChannels": "音訊聲道",
  "indexerSearch.facet.audio": "音訊與 HDR",
  "indexerSearch.facet.flags": "標記",
  "indexerSearch.facet.indexer": "索引器",
  "indexerSearch.facet.size": "體積",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.uploadFactor": "{{factor}}× 上傳",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "顯示 {{count}} 個",
  "indexerSearch.sort.label": "排序",
  "indexerSearch.column.release": "釋出",
  "indexerSearch.column.indexer": "索引器",
  "indexerSearch.column.size": "體積",
  "indexerSearch.column.age": "時間",
  "indexerSearch.column.peers": "對端",
  "indexerSearch.row.select": "選擇釋出",
  "indexerSearch.row.grab": "抓取",
  "indexerSearch.row.download": "下載檔案",
  "indexerSearch.download.unavailable": "該釋出為磁力連結，沒有可下載的檔案",
  "indexerSearch.row.expand": "顯示詳情",
  "indexerSearch.row.collapse": "隱藏詳情",
  "indexerSearch.row.grabs": "抓取 {{count}} 次",
  "indexerSearch.row.swarm":
    "{{seeders}} 個做種者 · {{leechers}} 個下載者 · {{peers}} 個節點",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "釋出詳情",
  "indexerSearch.detail.publishDate": "釋出時間",
  "indexerSearch.detail.releaseGroup": "釋出組",
  "indexerSearch.detail.openOnIndexer": "在索引器中開啟",
  "indexerSearch.detail.notAvailable": "未提供",
  "indexerSearch.detail.leechers": "下載者",
  "indexerSearch.detail.volumeFactors": "下載 / 上傳係數",
  "indexerSearch.detail.minimumSeedRatio": "最低做種比率",
  "indexerSearch.detail.minimumSeedTime": "最短做種時間",
  "indexerSearch.age.hours": "{{count}} 小時",
  "indexerSearch.age.days": "{{count}} 天",
  "indexerSearch.age.months": "{{count}} 個月",
  "indexerSearch.age.years": "{{count}} 年",
  "indexerSearch.footer.selected": "已選 {{count}} 個",
  "indexerSearch.footer.grabSelected": "抓取所選",
  "indexerSearch.footer.downloadSelected": "下載 {{count}} 個",
  "indexerSearch.empty.prompt": "輸入關鍵詞以搜尋索引器。",
  "indexerSearch.empty.searching": "正在搜尋索引器…",
  "indexerSearch.empty.noResults": "沒有匹配的釋出。",
  "grabDialog.title.one": "抓取釋出",
  "grabDialog.title.many": "抓取 {{count}} 個釋出",
  "grabDialog.summary.mix": "混合",
  "grabDialog.summary.mixed": "已選擇 {{count}} 個釋出",
  "grabDialog.assign.label": "分配到標題",
  "grabDialog.assign.placeholder": "搜尋媒體庫標題…",
  "grabDialog.assign.count": "{{total}} 個標題中的 {{shown}} 個",
  "grabDialog.assign.loading": "正在搜尋標題…",
  "grabDialog.assign.empty": "沒有匹配的媒體庫標題。",
  "grabDialog.gap.missing": "缺少 {{count}} 集",
  "grabDialog.gap.complete": "已完整",
  "grabDialog.gap.wanted": "待獲取",
  "grabDialog.season": "季",
  "grabDialog.episode": "集",
  "grabDialog.episodic.help": "兩項都留空，Scryer 會從釋出名稱中讀取季和集。",
  "grabDialog.episodic.incomplete": "請同時填寫季和集，或者兩項都留空。",
  "grabDialog.assign.suggested": "建議作品",
  "grabDialog.routing.loading": "正在解析下載用戶端…",
  "grabDialog.routing.single": "1 個發行版本",
  "grabDialog.routing.group": "{{count}} 個發行版本",
  "grabDialog.category": "分類",
  "grabDialog.category.default": "用戶端預設",
  "grabDialog.footer.partial": "已提交 {{count}} 個",
  "grabDialog.cta.grab": "抓取",
  "grabDialog.client": "下載使用者端",
  "grabDialog.client.placeholder": "選擇下載使用者端",
  "grabDialog.client.none": "沒有啟用任何下載使用者端。",
  "grabDialog.option.replace": "用此釋出替換現有檔案",
  "grabDialog.option.acknowledge": "我瞭解此釋出被 {{codes}} 拒絕",
  "grabDialog.conflict": "{{name}} 已有正在進行的下載。",
  "grabDialog.status.unlinked": "已將 {{name}} 傳送到 {{client}}",
  "grabDialog.status.failed": "{{name}}：{{reason}}",
  "grabDialog.error.expired": "該釋出已不在進行中的搜尋裡，請重新搜尋。",
  "grabDialog.error.additionalScope":
    "{{name}} 涵蓋多於一集，因此無法作為額外檔案加入佇列。只有電影或單集可以。",
  "settings.titleTags": "標籤",
  "settings.titleTagsExisting": "已定義的標籤",
  "settings.titleTagsHelp":
    "只有在這裡定義的標籤才能應用到條目上。重新命名標籤會同時改寫帶有該標籤的所有條目和延遲配置；刪除標籤會將它從所有條目上移除。",
  "settings.titleTagsNone": "尚未定義任何標籤。",
  "settings.titleTagsLoadError": "無法載入標籤。",
  "settings.titleTagLabelLabel": "標籤名",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp": "以小寫儲存並去除多餘空格，最多 64 個字元。",
  "settings.titleTagDescriptionLabel": "說明",
  "settings.titleTagDescriptionPlaceholder": "這個標籤的用途（可選）",
  "settings.titleTagTitleCount": "條目數",
  "settings.titleTagCreate": "定義標籤",
  "settings.titleTagCreateNew": "定義新標籤",
  "settings.titleTagEdit": "編輯標籤",
  "settings.titleTagSaved": "標籤已儲存。",
  "settings.titleTagSaveError": "無法儲存該標籤。",
  "settings.titleTagDeleteError": "無法刪除該標籤。",
  "settings.titleTagDeleted": "已從 {{count}} 個條目上刪除 {{label}}。",
  "settings.titleTagDeleteConfirmTitle": "刪除標籤",
  "settings.titleTagDeleteConfirm":
    "{{label}} 位於 {{count}} 個條目上。刪除後會從這些條目以及以它篩選的延遲配置中移除。引用它的規則將不再匹配。",
  "settings.titleTagLabelRequired": "請輸入標籤名。",
  "settings.titleTagLabelReserved":
    "標籤名不能以 scryer: 開頭，該字首保留給 Scryer 自行寫入的設定。",
  "settings.titleTagLabelTooLong": "標籤名最多 64 個字元。",
  "settings.titleTagLabelInvalid": "標籤名不能包含控制字元。",
  "settings.titleTagRenameSummary":
    "已重新命名為 {{label}}。改寫了 {{titles}} 個條目、{{seriesMovies}} 部劇集電影和 {{delayProfiles}} 個延遲配置。",
  "settings.titleTagRenameWarning":
    "規則源永遠不會被改寫，因此仍有 {{count}} 處規則引用舊標籤 {{label}}，它們將不再匹配：{{references}}。",
  "settings.titleTagReferenceLifecycleRuleSets": "{{count}} 個生命週期規則集",
  "settings.titleTagReferenceReleaseRuleSets": "{{count}} 個釋出規則集",
  "settings.titleTagReferenceManagedTagFilters": "{{count}} 個託管標籤過濾器",
  "settings.titleTagReferenceRequestRuleSets": "{{count}} 個請求規則集",
  "title.tagsLabel": "標籤",
  "title.tagsNone": "無標籤",
  "title.tagsAdd": "新增標籤…",
  "title.tagsRemove": "移除 {{label}}",
  "title.tagsEmptyRegistry":
    "尚未定義任何標籤。管理員可在「設定 > 標籤」中定義。",
  "title.bulkAddTags": "新增標籤",
  "title.bulkAddedQualityProfiles": "已新增的品質設定檔",
  "title.bulkQualityProfileSkipped": "{{count}} 個作品未變更：{{reason}}",
  "title.bulkQualityProfileSkippedOther": "此變更不適用於這些作品。",
  "title.bulkRemoveTags": "移除標籤",
  "title.catalogFilters.themes": "主題",
  "title.catalogFilters.selectThemes": "選擇主題...",
  "title.catalogFilters.userTags": "標籤",
  "title.catalogFilters.selectUserTags": "選擇標籤...",
  "title.catalogFilters.incompleteFiles": "缺失或部分缺失",
  "title.catalogFilters.onDiskFiles": "完整或需要關注",
  "title.catalogFilters.presenceMissing": "缺失",
  "title.catalogFilters.presenceMissingHint": "磁碟上完全沒有檔案。",
  "title.catalogFilters.presencePartial": "部分缺失",
  "title.catalogFilters.presencePartialHint":
    "磁碟上有一些檔案，但部分已播出的監控單集缺少檔案。電影僅包含單一檔案，因此不會是部分缺失。",
  "title.catalogFilters.presenceComplete": "完整",
  "title.catalogFilters.presenceCompleteHint":
    "所有監控內容均在磁碟上：已播出的每個監控單集皆有檔案，或電影本身的檔案存在。",
  "title.catalogFilters.needsAttention": "需要關注",
  "title.catalogFilters.needsAttentionHint":
    "包含掃描失敗或需要審查的檔案，需人工處理後才可使用。",
  "settings.titleTagSeriesMovieCount": "影集電影",
  "settings.lifecycleActionAddTags": "新增標籤",
  "settings.lifecycleActionRemoveTags": "移除標籤",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "標記為待刪除",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    "注意：此範本會刪除作品及其檔案。它會在一週寬限期後符合任何帶有「remove」標籤的作品，因此手動為作品加上標籤就是全部的觸發條件，而在一週內移除標籤即可取消刪除。請先在「設定 > 標籤」中定義「remove」。",
  "settings.lifecycleTemplateFlagForReviewTitle": "標記待稽核",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "為匯入超過一年的任何作品加上 needs-review 標籤，讓人員決定如何處理。不會刪除任何內容。",
  "mediaFile.allInfo": "資訊",
  "mediaFile.noAnalysis": "此檔案尚未記錄原生分析結果。",
  "mediaInfo.sectionFile": "檔案",
  "mediaInfo.sectionVideo": "視訊",
  "mediaInfo.sectionAudio": "音軌",
  "mediaInfo.sectionSubtitles": "字幕軌",
  "mediaInfo.sectionCaptions": "隱藏式字幕服務",
  "mediaInfo.sectionRelease": "發行",
  "mediaInfo.sectionChapters": "章節",
  "mediaInfo.sectionAttachments": "附件",
  "mediaInfo.path": "路徑",
  "mediaInfo.size": "大小",
  "mediaInfo.container": "容器",
  "mediaInfo.duration": "時長",
  "mediaInfo.chapterCount": "章節",
  "mediaInfo.scanStatus": "掃描狀態",
  "mediaInfo.role": "角色",
  "mediaInfo.added": "新增時間",
  "mediaInfo.originalPath": "原始路徑",
  "mediaInfo.releaseHash": "發行雜湊",
  "mediaInfo.resolution": "解析度",
  "mediaInfo.videoCodec": "編碼",
  "mediaInfo.profile": "設定檔",
  "mediaInfo.bitDepth": "位元深度",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "影格率",
  "mediaInfo.videoBitrate": "視訊位元率",
  "mediaInfo.pixelFormat": "像素格式",
  "mediaInfo.fieldOrder": "圖場順序",
  "mediaInfo.aspectRatio": "長寬比",
  "mediaInfo.rotation": "旋轉",
  "mediaInfo.color": "色彩原色／轉換特性／矩陣",
  "mediaInfo.contentLight": "內容亮度 MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "母帶顯示器亮度",
  "mediaInfo.dolbyVision": "Dolby Vision 設定檔",
  "mediaInfo.sceneName": "Scene 名稱",
  "mediaInfo.releaseGroup": "發行組",
  "mediaInfo.sourceType": "來源",
  "mediaInfo.parsedResolution": "解析出的解析度",
  "mediaInfo.parsedVideoCodec": "解析出的視訊編碼",
  "mediaInfo.parsedAudioCodec": "解析出的音訊編碼",
  "mediaInfo.edition": "版本",
  "mediaInfo.indexer": "索引器",
  "mediaInfo.grabbedTitle": "抓取的發行",
  "mediaInfo.grabbedAt": "抓取時間",
  "mediaInfo.acquisitionScore": "取得分數",
  "mediaInfo.sectionReleaseListing": "發行清單",
  "mediaInfo.listingPublishedAt": "發布時間",
  "mediaInfo.listingAgeAtGrab": "抓取時的年齡",
  "mediaInfo.listingAgeDay": "{{count}} 天",
  "mediaInfo.listingAgeDays": "{{count}} 天",
  "mediaInfo.listingThumbsUp": "讚成票",
  "mediaInfo.listingThumbsDown": "反對票",
  "mediaInfo.listingPasswordProtected": "受密碼保護",
  "mediaInfo.listingIndexerLanguages": "索引器語言",
  "mediaInfo.listingCapturedAt": "擷取時間",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "語言",
  "mediaInfo.colCodec": "編碼",
  "mediaInfo.colProfile": "設定檔",
  "mediaInfo.colChannels": "聲道",
  "mediaInfo.colBitrate": "位元率",
  "mediaInfo.colSampleRate": "取樣率",
  "mediaInfo.colSampleDepth": "取樣深度",
  "mediaInfo.colRoles": "角色",
  "mediaInfo.colName": "名稱",
  "mediaInfo.inferredLanguageFootnote":
    "該音軌沒有語言欄位，因此根據音軌名稱推斷。",
  "mediaInfo.colForced": "強制",
  "mediaInfo.colDefault": "預設",
  "mediaInfo.colStart": "開始",
  "mediaInfo.colEnd": "結束",
  "mediaInfo.colTitle": "標題",
  "mediaInfo.colType": "類型",
  "mediaInfo.colSize": "大小",
  "mediaInfo.roleDefault": "預設",
  "mediaInfo.roleForced": "強制",
  "mediaInfo.roleOriginal": "原始",
  "nav.lists": "清單",
  "lists.commandDescription": "追蹤公開清單與排行榜，並自動新增其中的作品。",
  "lists.tab.public": "公開清單",
  "lists.tab.exclusions": "排除項目",
  "lists.exclusions.commandDescription": "任何清單都不得新增的作品。",
  "lists.action.retry": "再試一次",
  "lists.action.syncAll": "全部同步",
  "lists.action.syncNow": "立即同步",
  "lists.action.unfollow": "取消追蹤",
  "lists.url.label": "以 URL 追蹤清單",
  "lists.url.placeholder": "貼上清單或排行榜 URL",
  "lists.url.submit": "檢查清單",
  "lists.url.help": "貼上受支援提供者的清單網址。",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "此網址不是 Scryer 可追蹤的清單。請查看下方提供者目錄中受支援的清單。",
  "lists.followed.heading": "已追蹤的清單",
  "lists.followed.empty": "尚未追蹤任何公開清單。",
  "lists.followed.emptyManager":
    "尚無公開清單。請在下方的「瀏覽清單」中選擇，或在其中選擇「自訂」並貼上清單 URL。",
  "lists.followed.emptyPersonal": "尚無個人清單。請從下方您的帳號追蹤清單。",
  "lists.table.list": "清單",
  "lists.table.coverage": "涵蓋範圍",
  "lists.table.mode": "模式",
  "lists.table.lastSync": "上次同步",
  "lists.table.neverSynced": "尚未同步",
  "lists.catalog.heading": "瀏覽清單",
  "lists.catalog.providers": "清單提供者",
  "lists.catalog.empty": "未安裝任何清單提供者。",
  "lists.catalog.follow": "追蹤",
  "lists.catalog.followed": "已追蹤",
  "lists.catalog.every": "每 {{interval}} 同步一次",
  "lists.catalog.auth.memberAccount": "成員帳號",
  "lists.catalog.auth.serverKey": "伺服器 API 金鑰",
  "lists.interval.minutes": "{{count}} 分鐘",
  "lists.interval.hours": "{{count}} 小時",
  "lists.interval.days": "{{count}} 天",
  "lists.kind.movie": "電影",
  "lists.kind.series": "影集",
  "lists.kind.anime": "動漫",
  "lists.mode.add": "新增",
  "lists.mode.hold": "保留待核准",
  "lists.mode.request": "請求",
  "lists.mode.discover": "只在探索中顯示",
  "lists.modeHelp.add":
    "以每種類型選擇的監控方式新增作品。受監控的作品會被搜尋；未監控的則不會。",
  "lists.modeHelp.hold": "為每個新作品建立待處理的請求，讓人員核准。",
  "lists.modeHelp.request": "代成員請求新作品。",
  "lists.modeHelp.discover": "記錄清單中的作品而不新增任何內容。",
  "lists.mode.discoverUnavailable": "清單出現在探索中之後即可使用。",
  "lists.onLeave.keep": "保留作品",
  "lists.onLeave.log": "記錄下來",
  "lists.onLeave.unmonitor": "取消監控作品",
  "lists.onLeave.tag": "為作品加上標籤",
  "lists.syncState.ok": "已同步",
  "lists.syncState.new": "尚未同步",
  "lists.syncState.waiting": "等待同步",
  "lists.syncState.fail": "同步失敗",
  "lists.syncState.off": "已暫停",
  "lists.membershipState.inLibrary": "在媒體庫中",
  "lists.membershipState.added": "已新增",
  "lists.membershipState.requested": "已請求",
  "lists.membershipState.held": "保留待核准",
  "lists.membershipState.rejected": "已婉拒",
  "lists.membershipState.filtered": "已篩除",
  "lists.membershipState.excluded": "已排除",
  "lists.membershipState.unresolved": "無法比對",
  "lists.membershipState.blockedPermission": "不允許",
  "lists.membershipState.discover": "僅限探索",
  "lists.membershipState.pending": "等待中",
  "lists.reason.mediaTypeNotIncluded": "此清單未設定保留此類作品。",
  "lists.reason.noRoute": "沒有為此類作品選擇媒體庫。",
  "lists.reason.duplicateTarget": "此清單上的另一個項目是同一部作品。",
  "lists.reason.specials": "此清單不保留特別篇。",
  "lists.reason.filler": "因填充集設定而排除。",
  "lists.reason.recap": "因回顧集設定而排除。",
  "lists.reason.rating": "其評分低於最低值。",
  "lists.reason.missingRating": "沒有可與最低值比較的評分。",
  "lists.reason.genre": "它屬於此清單排除的類型或主題。",
  "lists.reason.missingGenre": "其類型尚未知，因此無法通過類型篩選。",
  "lists.reason.adult": "它是成人作品，此清單會排除。",
  "lists.reason.missingAdult":
    "尚不知道它是否為成人作品，因此無法通過成人篩選。",
  "lists.reason.releaseYear": "其發行年份不在範圍內。",
  "lists.reason.missingReleaseYear": "其發行年份不明。",
  "lists.reason.format": "其格式不是此清單保留的格式。",
  "lists.reason.language": "其原始語言不是此清單保留的語言。",
  "lists.reason.missingLanguage": "其原始語言不明。",
  "lists.reason.streamingService": "它在您的某個串流服務上。",
  "lists.reason.unreleased": "尚未發行。",
  "lists.reason.missingReleaseDate": "其發行日期不明。",
  "lists.reason.directorCredit": "這不是導演作品。",
  "lists.reason.sequelWithoutBase": "它是媒體庫中沒有的作品的續集。",
  "lists.reason.ambiguousSeriesMovie":
    "它可能是系列中的多部電影之一，因此未比對。",
  "lists.reason.notPermitted": "清單擁有者不被允許新增或請求它。",
  "lists.reason.refused": "新增被拒絕。",
  "lists.reason.notFound": "新增時找不到它。",
  "lists.reason.actionFailed": "新增失敗。下次同步時會再試一次。",
  "lists.reason.requestRejected": "對它的請求已被婉拒。",
  "lists.runOutcome.succeeded": "成功",
  "lists.runOutcome.failed": "失敗",
  "lists.runOutcome.skipped": "已略過",
  "lists.counts.inLibrary": "在媒體庫中",
  "lists.counts.added": "已新增",
  "lists.counts.requested": "已請求",
  "lists.counts.held": "已保留",
  "lists.counts.filtered": "已篩除",
  "lists.counts.excluded": "已排除",
  "lists.counts.unresolved": "無法比對",
  "lists.counts.empty": "尚未同步任何內容",
  "lists.follow.title": "追蹤清單",
  "lists.follow.editTitle": "編輯清單",
  "lists.follow.submit": "追蹤清單",
  "lists.follow.sourceHeading": "清單詳細資料",
  "lists.follow.order": "清單順序",
  "lists.follow.orderHint": "會依此順序讀取清單中的作品。",
  "lists.follow.orderUnset": "預設順序",
  "lists.follow.order.rank": "清單本身的排名",
  "lists.follow.order.added": "新增日期",
  "lists.follow.order.released": "發行日期",
  "lists.follow.name": "名稱",
  "lists.follow.kinds": "包含",
  "lists.follow.modeHeading": "出現新作品時",
  "lists.follow.routesHeading": "作品的去處",
  "lists.follow.filtersHeading": "篩選條件",
  "lists.follow.syncHeading": "同步",
  "lists.follow.maxPerSync": "每次同步最多作品數",
  "lists.follow.maxPerSyncPlaceholder": "無限制",
  "lists.follow.onLeave": "作品離開清單時",
  "lists.follow.problem.name": "請為清單命名。",
  "lists.follow.problem.kinds": "請至少包含一種作品類型。",
  "lists.follow.problem.mode": "請選擇新作品的處理方式。",
  "lists.follow.problem.route": "請為每個包含的類型選擇媒體庫。",
  "lists.follow.problem.maxPerSync": "上限必須至少為 1。",
  "lists.follow.problem.params": "請填寫必要的清單詳細資料。",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary": "您沒有管理此類作品的媒體庫。",
  "lists.filter.rating": "最低評分",
  "lists.filter.ratings": "評分",
  "lists.filter.all": "全部",
  "lists.filter.any": "至少一個",
  "lists.filter.match": "符合評分最低值",
  "lists.filter.canonical": "排除的類型／主題",
  "lists.filter.searchCanonical": "搜尋類型與主題…",
  "lists.filter.vocabularyError": "無法取得標準類型與主題。",
  "lists.filter.retry": "重試",
  "lists.filter.unavailable": "無法使用：{{label}}",
  "lists.filter.unresolved": "需要修正：{{label}}",
  "lists.filter.excludeAdult": "排除成人作品",
  "lists.filter.excludeAdultHelp":
    "排除標示為成人的作品。詳細資料尚未知的作品會在得知前被排除。",
  "title.tagsCreateSelect": "建立「{{label}}」並選取",
  "title.tagsSearch": "搜尋或建立標籤…",
  "lists.filter.ratingScale": "評分來源",
  "lists.filter.ratingPlaceholder": "任意",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "發行年份",
  "lists.filter.yearFrom": "從",
  "lists.filter.yearTo": "至",
  "lists.filter.excludeGenres": "略過類型",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
  "lists.filter.languages": "原始語言",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "僅限已發行作品",
  "lists.filter.releasedOnlyHelp": "略過尚未發行的作品。每次同步時會再次檢查。",
  "lists.preview.heading": "預覽",
  "lists.preview.nextSyncHeading": "下次同步將新增",
  "lists.preview.run": "預覽",
  "lists.preview.failed": "無法預覽此清單。",
  "lists.preview.total": "在清單上",
  "lists.preview.inLibrary": "在媒體庫中",
  "lists.preview.wouldAdd": "將新增",
  "lists.preview.filtered": "已篩除",
  "lists.preview.excluded": "已排除",
  "lists.preview.unresolved": "無相符項目",
  "lists.preview.unresolvedHelp":
    "{{count}} 個作品尚無法比對。每次同步時會重試。",
  "lists.preview.wouldAddHeading": "下次同步將新增的作品",
  "lists.preview.nothingToAdd": "目前沒有新的內容可新增。",
  "lists.detail.coverage": "涵蓋範圍",
  "lists.detail.settings": "設定",
  "lists.detail.interval": "排程",
  "lists.detail.nextSync": "下次同步",
  "lists.detail.noCap": "無限制",
  "lists.detail.openAtProvider": "在提供者處開啟",
  "lists.detail.pausedUntil":
    "提供者要求 Scryer 放慢速度。同步將在 {{time}} 之後恢復。",
  "lists.detail.titles": "作品（{{count}}）",
  "lists.detail.title": "作品",
  "lists.detail.state": "狀態",
  "lists.detail.noTitles": "尚未記錄任何作品。",
  "lists.detail.sourceRank": "來源排名",
  "lists.detail.pageRange": "第 {{from}}–{{to}} 項，共 {{total}} 項",
  "lists.detail.previousPage": "上一頁",
  "lists.detail.nextPage": "下一頁",
  "lists.detail.history": "同步紀錄",
  "lists.detail.noRuns": "尚未同步。",
  "lists.detail.olderRuns": "顯示較早的同步",
  "lists.detail.runCounts":
    "清單上 {{total}} 個 · 已新增 {{added}} 個 · 已保留 {{held}} 個",
  "lists.unfollow.title": "要取消追蹤 {{name}} 嗎？",
  "lists.unfollow.description":
    "Scryer 將停止同步此清單。作品會留在您的媒體庫中，待處理的請求會留在「請求」中。",
  "lists.status.followed": "正在追蹤 {{name}}。",
  "lists.status.updated": "已儲存 {{name}}。",
  "lists.status.unfollowed": "已停止追蹤 {{name}}。",
  "lists.status.syncQueued": "正在同步 {{name}}。",
  "lists.status.syncAllQueued": "正在同步所有清單。",
  "lists.refusal.alreadyFollowed": "此清單已在追蹤中。",
  "lists.refusal.sourceRequired": "請選擇提供者與清單，或貼上連結。",
  "lists.refusal.linkNotRecognized": "該連結不是 Scryer 可追蹤的清單。",
  "lists.refusal.providerNotInstalled": "未安裝該清單提供者。",
  "lists.refusal.providerUnavailable": "該清單提供者目前無法使用。",
  "lists.refusal.sourceNotOffered": "該提供者未提供此清單。",
  "lists.refusal.chartUnavailable": "該排行榜已無法取得。",
  "lists.refusal.memberAccountOnly":
    "該清單需要成員自己的帳號，無法為所有人追蹤。",
  "lists.refusal.modeNotAllowed": "此類清單無法使用該動作。",
  "lists.refusal.kindsRequired": "請至少選擇一種作品類型。",
  "lists.refusal.routeLibraryRequired": "請為每種作品類型選擇媒體庫。",
  "lists.refusal.routeLibraryNotFound": "某個選取的媒體庫已不存在。",
  "episodeAssign.action": "指派至劇集",
  "episodeAssign.dialogTitle": "指派至劇集",
  "episodeAssign.dialogDescription":
    "選擇 {{name}} 所屬的劇集。Scryer 會依該劇集重新命名檔案，並將其移至正確位置。",
  "episodeAssign.pendingDescription":
    "Scryer 無法判斷 {{name}} 是哪一集。選擇劇集後，Scryer 會將其匯入至該劇集。",
  "episodeAssign.unnamed": "此檔案",
  "episodeAssign.targetLabel": "劇集",
  "episodeAssign.loadingEpisodes": "正在載入劇集…",
  "episodeAssign.loadFailed": "無法載入劇集。",
  "episodeAssign.unchanged": "此檔案已指派至這一集。",
  "episodeAssign.suggested": "建議",
  "episodeAssign.apply": "指派",
  "episodeAssign.originalReleaseName": "原始發行名稱",
  "episodeAssign.applying": "正在指派…",
  "episodeAssign.replaceTitle": "這一集已有檔案",
  "episodeAssign.replaceDescription":
    "指派此檔案後，它會成為這一集的主要檔案。目前的檔案會作為額外檔案保留在磁碟上。",
  "episodeAssign.replaceApply": "取代並指派",
  "episodeAssign.success": "檔案已指派並重新命名。",
  "episodeAssign.failed": "無法指派檔案。",
  "episodeAssign.seasonGroup": "第 {{season}} 季",
  "episodeAssign.filterPlaceholder": "篩選劇集…",
  "episodeAssign.filterLabel": "篩選劇集",
  "episodeAssign.listLabel": "劇集",
  "episodeAssign.noMatches": "沒有相符的劇集。",
  "episodeAssign.selectPlaceholder": "選擇劇集…",
  "episodeAssign.refusal.noEpisodes": "請至少選擇一集。",
  "episodeAssign.refusal.outsideTitle": "這一集屬於其他作品。",
  "episodeAssign.refusal.primaryConflict": "這一集已有主要檔案。",
  "episodeAssign.refusal.notEpisodic": "只有影集和動畫檔案可以指派至劇集。",
  "episodeAssign.refusal.unsupportedFile":
    "此檔案無法在劇集之間移動。系列電影檔案和光碟映像檔會保留在原位。",
  "episodeAssign.refusal.destinationOccupied":
    "這一集產生的名稱已被另一個檔案使用。請移動或移除該檔案後再試一次。",
  "episodeAssign.refusal.renameRefused":
    "Scryer 無法為這一集命名檔案。請檢查該作品的媒體櫃資料夾和命名範本。",
  "episodeAssign.refusal.renameFailed":
    "將檔案移至新名稱失敗。檔案及其劇集維持原狀。",
  "pendingImports.reason.anime_numbering_ambiguous": "劇集編號不明確",
  "pendingImports.reason.library_layout_choice_required":
    "這些檔案可能依照官方季別或社群季別",
  "pendingImports.layoutChoice.official": "檔案使用官方季別",
  "pendingImports.layoutChoice.community": "檔案使用社群季別",
  "pendingImports.layoutChoice.failed": "無法儲存媒體庫編號。",
  "settings.lifecycleExecutionReason.playbackHold":
    "已暫緩：此作品正在媒體伺服器上播放。",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "已暫緩：無法向媒體伺服器確認是否正在播放。",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "已暫緩：媒體伺服器顯示有比已存觀看紀錄更新的播放。",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "已暫緩：媒體伺服器的歷史紀錄顯示有觀看紀錄未計入的帳戶播放。",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "已暫緩：執行前媒體伺服器無法確認觀看紀錄。",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "已暫緩：已連線的媒體伺服器沒有相符的項目，執行前無法確認觀看紀錄。",
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "此規則會刪除，但沒有設定每次執行的作品數上限，因此其動作不會執行。它仍會評估並可預覽；設定上限後即可執行動作。",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "派送生命週期搜尋需要已接受的回執意圖。",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "派送生命週期搜尋需要預先配置的工作執行 ID。",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "找不到比對到的作品。",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "相符的集數已暫停或正在下載。請恢復已暫停的取得，或等待下載完成。",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "路由未允許任何已啟用且相容的下載用戶端。",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID": "NZBGet 工作 ID 無效。",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "NZBGet 的 KeepHistory 設定為 0，因此完成的下載會在 Scryer 匯入前被移除。請在 NZBGet 中將 KeepHistory 設為至少 1。",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet 不支援此請求格式。",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID": "NZBGet 佇列 ID 無效。",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "此 NZBGet 版本過舊。Scryer 需要 NZBGet 12.0 或更新版本。",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "解析出的 NZB 成品超過大小上限。",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "NZB 下載內容是一個檔案；只能暫存未壓縮、gzip、zlib 或 zstd 的 NZB。",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "無法解壓縮壓縮的 NZB 內容。",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "NZB 下載內容看起來不像 XML。",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "NZB 下載內容的根元素必須是 <nzb>。",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED": "NZB XML 文字解碼失敗。",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "NZB 下載內容在根元素之外還有內容。",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "NZB 下載內容不是有效的 XML：檔案意外結束。",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "輸出名稱不是單純的檔案名稱。",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "需要工作 ID 與替換密碼。",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "此發行涵蓋的內容已暫停取得。搜尋前請先恢復。",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "此搜尋等待期間取得已被暫停。搜尋前請先恢復。",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr 拒絕了設定的認證資訊。",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID": "Prowlarr 設定無效。",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Prowlarr 上層設定僅供管理；請透過已同步的下層索引器搜尋。",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "生命週期動作步驟完成時必須附帶嘗試結果。",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "生命週期規則已有此作品的有效候選項目。",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "生命週期序列進度每頁最多接受 100 個候選項目。",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "一般生命週期工作派送必須從派送中狀態開始。",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "失敗的生命週期序列標記缺少失敗步驟 ID。",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "已接受的生命週期工作回執需要實際的工作執行 ID。",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "生命週期序列成員資格在確認不符合之前為終止狀態。",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "生命週期工作回執的狀態轉換必須指明預期狀態。",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "生命週期序列回執投影最多接受 700 個步驟。",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "重試的生命週期動作步驟必須推進其嘗試次數。",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "此生命週期規則有動作紀錄；請改為停用。",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "生命週期動作步驟與其已儲存的序列身分不符。",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "生命週期動作步驟的認領必須開始一個非負的執行中嘗試。",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "失敗的生命週期序列標記沒有保留其步驟前綴。",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "生命週期動作步驟的認領有無效的目標身分。",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "成功的生命週期序列標記缺少完整的步驟證據。",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "生命週期終止標記與已儲存的步驟證據不符。",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "生命週期序列終止標記與候選項目的終止狀態不一致。",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "生命週期序列終止標記的預期步驟 ID 無效。",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED": "外掛已不再安裝。",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "外掛設定需要已安裝的外掛。",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "取代品質設定檔需要範圍。",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "列出品質設定檔需要範圍。",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "複製的規則集必須是一般使用者規則。",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "規則集不屬於所要求的規則包。",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "刪除設定覆寫需要設定範圍與鍵。",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "此設定鍵存在於多個類別中。",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "讀取設定需要設定範圍與鍵。",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "更新設定需要設定範圍與鍵。",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY": "設定值不得為空。",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "找不到字幕提供者設定。",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "必須提供至少一個字幕提供者設定欄位。",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY": "未知的設定鍵。",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "備份 blob 內容不是有效的 base64。",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "備份 blob 內容缺少 base64 位元組。",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "備份資料列包含不支援的 PostgreSQL bytea 值。",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "還原的資料庫未通過外部索引鍵驗證。",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "備份資料列包含超出 SQLite i64 範圍的整數。",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "備份資料列包含不支援的數值。",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "備份資料列缺少必要欄位。",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "備份資料列的必要欄位為 null。",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED": "無法匯入備份資料列。",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID": "備份資料列無效。",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT": "備份資料列必須是物件。",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE": "無法讀取備份資料列。",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING": "缺少備份資料表內容。",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "備份的資料表集合與目前的還原目錄不符。",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "備份資料列包含空白的必要時間戳記。",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "資料庫遷移檢查失敗；有待執行的遷移。",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "僅 PostgreSQL 支援從已準備的備份目錄還原。",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE 未包含密碼。",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "無法讀取 SCRYER_DB_PASSWORD_FILE。",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "PostgreSQL 資料存放區 URL 必須包含資料庫名稱。",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "PostgreSQL 資料存放區 URL 必須包含主機。",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "無法在資料存放區 URL 上設定 PostgreSQL 密碼。",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "PostgreSQL 資料存放區需要 SCRYER_DB_PASSWORD、SCRYER_DB_PASSWORD_FILE 或 URL 中的密碼。",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "PostgreSQL 資料存放區 URL 必須明確指定 sslmode。",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "不支援此 PostgreSQL SSL 模式。",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "無法在資料存放區 URL 上設定 PostgreSQL 使用者名稱。",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "PostgreSQL 資料存放區需要 SCRYER_DB_USER 或 URL 中的使用者名稱。",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "無法編碼還原的領域事件內容。",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "無法壓縮還原的發行說明。",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "無法編碼還原的發行說明。",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "存在的還原發行說明被編碼為 null。",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID": "還原的值包含無效的 JSON。",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "某個必要的還原值為 null。",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "還原的資料表列數與備份不符。",
  "error.reason.DATASTORE_URL_INVALID": "SCRYER_DB_URL 無效。",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "資料存放區 URL 必須使用 SQLite 或 PostgreSQL。",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "不支援某個探索內容變更類型。",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND": "找不到探索首頁主打項目。",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "探索增量重新載入解析出超過 250 個變更對象，超過 SMG 上限。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "某個待處理的探索變更具有無效的先前對象 JSON。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "某個待處理的探索變更具有無效的原始對象 JSON。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "某個待處理的探索變更缺少原始對象 JSON。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "某個待處理的探索變更缺少對象鍵。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "某個待處理的探索重新比對缺少先前的對象鍵。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "某個待處理的探索移除缺少對象鍵。",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "下載用戶端設定 JSON 無效。",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "下載用戶端設定 JSON 無效。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "已儲存的遠端路徑對應無效。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "某行遠端路徑對應重複了已對應的遠端路徑。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "每行遠端路徑對應都必須使用 REMOTE => LOCAL 格式。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "遠端路徑對應的本機路徑必須是絕對路徑。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "遠端路徑對應的遠端路徑不能以空白結尾。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "遠端路徑對應的遠端路徑不能以空白開頭。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "某行遠端路徑對應缺少本機路徑。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "某行遠端路徑對應缺少遠端路徑。",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "此外掛目前沒有進行中的安裝。",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "找不到此集。",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED": "您沒有此媒體庫的存取權。",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "外部帳號已連結至其他提供者身分。",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "此帳號已連結至其他使用者。",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "不支援外部應用程式的 API 版本。",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "無法判斷外部應用程式的版本。",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "外部應用程式未回報 API 版本。",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST": "來源 URL 的主機無效。",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "匯入工作階段已不存在。請重新連線。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "來源 URL 屬於其他應用程式。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID": "來源 URL 無效。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "來源 URL 不得包含查詢字串或片段。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "無法連線到來源應用程式。請檢查 URL 並確認它正在執行。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "來源應用程式拒絕了 API 金鑰。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "對來源應用程式的請求過多。請稍後再試。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "來源應用程式未提供預期的 API。請檢查 URL 及其基礎路徑。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "來源應用程式傳回了 Scryer 無法讀取的回應。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "來源應用程式傳回的資料超過 Scryer 可接受的量。",
  "error.reason.RULE_IMPORT_INVALID_REQUEST": "此規則匯入請求無效。",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "此匯入已使用不同的來源開始。請開始新的匯入。",
  "error.reason.RULE_IMPORT_NOT_OWNED": "此規則匯入不存在或屬於其他使用者。",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "執行中的規則匯入過多。請等待其中一個完成。",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED": "此來源需要 API 金鑰。",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer 尚無法轉換此來源的規則。",
  "error.reason.RULE_IMPORT_FETCH_FAILED": "無法從來源應用程式讀取規則。",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "來源的規則數量超過單次匯入可接受的量。",
  "error.reason.RULE_IMPORT_INTERRUPTED": "規則匯入在完成前被中斷。",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS": "已有同名規則，因此已略過。",
  "error.reason.RULE_IMPORT_ITEM_FAILED": "無法匯入此規則。",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "無法從來源讀取部分品質設定檔。",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "來源參照的已連線應用程式數量超過單次匯入可讀取的量。",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "此自訂格式使用了 Scryer 無法轉換的條件，因此未儲存任何規則。",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "無法讀取此自訂格式，因此未儲存任何規則。",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "各品質設定檔對此格式的評分不同，且 Scryer 無法將其中部分對應到單一 Scryer 品質設定檔。在您審查前，此規則評分為 0。",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer 無法依自身設定準備匯入。未儲存任何規則。",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "分數沿用同名的 Scryer 品質設定檔。",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "所有品質設定檔對此格式的評分皆為 0，因此規則評分為 0。",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "無法轉換此規則群組，因此已儲存為待手動完成的起始規則。",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr 傳回的資料超過單次匯入可讀取的量。",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "無法讀取 Maintainerr 的規則群組。",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "無法讀取 Maintainerr 的規則目錄。",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "Maintainerr 的規則群組數量超過單次匯入可接受的量。",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "無法讀取 Maintainerr 傳回的 Sonarr 或 Radarr 品質設定檔。",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "不支援此版本的外部應用程式；需要更新的主要版本。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "無法將媒體庫根目錄認領為作品資料夾。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "無法將此資料夾與其他作品擁有的資料夾比較。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "無法檢查其他作品擁有的資料夾。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "無法檢查作品資料夾。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "無法解析作品資料夾。",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "此資料夾已屬於其他作品。",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "作品記錄的資料夾是媒體庫根目錄而非作品資料夾；請先修正作品的資料夾。",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "此資料夾與其他作品擁有的資料夾重疊。",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "無法認領位於其媒體庫根目錄之外的作品資料夾。",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "資源回收還原目的地與其他作品擁有的資料夾重疊；回收的檔案已保留。",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "資源回收還原路徑位於作品目前擁有的資料夾之外；還原前請先處理資料夾變更。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "此作品已擁有另一個資料夾。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "儲存期間作品的資料夾已變更。請重新載入後再試一次。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "作品資料夾必須是絕對路徑，且不得往上層目錄移動。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "作品資料夾所在的磁碟機或磁碟區不見了。",
  "error.missingDriveNamed":
    "無法存取作品資料夾 {{titleFolder}}：磁碟機或磁碟區 {{missingDrive}} 不見了。",
  "error.downloadClientFolderBehindLinkNamed":
    "下載用戶端設定中的一個資料夾是連結，或需要經過連結才能到達。請改為輸入此路徑：{{realPath}}",
  "error.downloadClientFolderUnreachableNamed":
    "無法使用下載用戶端設定中的資料夾 {{folder}}。請確認它是 Scryer 可以存取的現有資料夾的完整路徑。",
  "error.weaverVersionUnsupportedNamed":
    "Torrent 需要 Weaver {{requiredVersion}} 或更新版本；此 Weaver 回報的版本為 {{reportedVersion}}。",
  "error.downloadSubmitPayloadTooLargeForClientNamed":
    "下載用戶端 {{clientName}} 無法接收此發行：所需的請求大小為 {{requestBytes}}，而此用戶端的上限為 {{limitBytes}}。",
  "error.unprovenLinkLeftBehindNamed":
    "在目的地建立的連結無法證明是來源檔案，且無法移除，因此仍位於 {{leftBehindPath}}。來源已保留；再試之前請先檢查該路徑。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "作品資料夾路徑為必填。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "某個已設定的媒體根目錄是空的。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "某個已設定的媒體根目錄不是目錄。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "某個已設定的媒體根目錄是符號連結。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "某個已設定的媒體根目錄無法使用。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "某個已設定的媒體根目錄無法讀取。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_ACCESS_DENIED":
    "網路共用不允許存取此路徑。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_LINK_COUNT_UNKNOWN":
    "此檔案位於網路共用上，而網路共用不會說明檔案是否還有其他硬連結，因此已保留該檔案。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_NOT_CONNECTED": "網路共用未連線。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_UNREACHABLE": "網路共用沒有回應。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_UNREADABLE":
    "無法讀取網路共用上的此路徑。",
  "error.reason.HTTP_API_EXPLORER_DISABLED": "API 瀏覽器已停用。",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE": "API 瀏覽器存取模式重複。",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID": "API 瀏覽器存取模式無效。",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "API 瀏覽器工作階段已變更。",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "API 瀏覽器需要網頁工作階段。",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID": "授權標頭無效。",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND": "找不到備份套件。",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "備份下載授權無效。",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "需要備份下載授權。",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID": "備份檔案名稱無效。",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND": "找不到備份中繼資料。",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "不接受以查詢字串傳遞備份下載票證。",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID": "發行下載請求無效。",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "預設管理員種子在初始化期間已變更。",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "具有此查詢 ID 的 API 金鑰並非由環境變數管理。",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "驗證工作階段已失效。",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED": "Emby 帳號已停用。",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "Emby 管理員無法列出 API 金鑰。",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID": "Emby 頭像識別碼無效。",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID": "Emby 基礎 URL 無效。",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "Emby 基礎 URL 不能包含路徑。",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "Emby 基礎 URL 必須是不含認證資訊、查詢或片段的絕對 HTTP(S) URL。",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Emby Connect 認證資訊無效。",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "Emby Connect 帳號無法存取設定的伺服器。",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Emby Connect 登入失敗。",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID": "Emby 認證資訊無效。",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID": "Emby 認證無效。",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID": "Emby 端點 URL 無效。",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "Emby 帳號必須是本機管理員。",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "Emby 伺服器身分與已儲存的連線不符。",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "提供的 URL 不是 Emby 伺服器。",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "Emby API 金鑰無效或無法列出使用者。",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "Emby 使用者驗證失敗。",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "認領時必須提供外部帳號身分。",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND": "找不到外部帳號。",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "Jellyfin 帳號必須是管理員才能建立 Scryer API 金鑰。",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Jellyfin 管理員認證資訊無效。",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "Jellyfin 管理員權杖無法列出 API 金鑰。",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "Jellyfin API 金鑰無法使用。",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "Jellyfin API 金鑰 URL 無效。",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "Jellyfin API 金鑰無效或沒有列出使用者的權限。",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "Jellyfin 驗證 URL 無效。",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID": "Jellyfin 基礎 URL 無效。",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "Jellyfin 連線基礎 URL 不得包含查詢或片段。",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Jellyfin 認證資訊無效。",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "提供的 URL 未表明自己是 Jellyfin 伺服器。",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "Jellyfin 系統資訊 URL 無效。",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "Jellyfin 使用者清單 URL 無效。",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID": "Jellyfin 使用者 ID 無效。",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "Jellyfin API 金鑰無效或無法列出使用者。",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "Jellyfin 使用者 URL 無效。",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Jellyfin 使用者驗證失敗。",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "無法移除最後一個可用的登入方式。",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "找不到登入驗證挑戰。",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "媒體伺服器基礎 URL 無效。",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "媒體伺服器重新整理需要 API 金鑰。",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "媒體伺服器目錄掃描需要 API 金鑰。",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "讀取媒體伺服器訊號需要提供者使用者 ID。",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth 用戶端已停用或無法使用。",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND": "找不到 OAuth 授權。",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "通行金鑰刪除工作階段已過時。",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "通行金鑰註冊工作階段已過時。",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED": "已不需要變更密碼。",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID": "Plex 驗證權杖無效。",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED": "需要 Plex 驗證權杖。",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "Plex 重新整理需要選取伺服器。",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "Plex 目錄掃描需要選取伺服器。",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "Plex 帳號沒有設定伺服器的存取權。",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "Plex 權杖無效或無法列出使用者。",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "復原碼更換工作階段已過時。",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND": "找不到 TOTP 挑戰。",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND": "找不到 TOTP 認證。",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "TOTP 停用工作階段已過時。",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "TOTP 註冊工作階段已過時。",
  "error.reason.IDENTITY_USER_NOT_FOUND": "找不到使用者。",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND": "找不到使用者介面設定。",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "找不到 WebAuthn 挑戰。",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "找不到 WebAuthn 憑證。",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "找不到進行中的匯入串流。",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "壓縮檔探索超過目錄或深度上限。",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "壓縮檔探索超過項目上限。",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "壓縮檔項目跳脫了解壓縮目錄。",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "正在解壓縮下載的壓縮檔；匯入會等待完成。",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "下載的解壓縮資料夾中有非 Scryer 為其建立的內容；已保留原狀。請清空該資料夾，然後重試匯入。",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "先前解壓縮下載的壓縮檔失敗；尚未到下一次嘗試的時間。",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "下載的壓縮檔解壓縮失敗；匯入稍後會再試。",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "解壓縮下載的壓縮檔耗時過久；匯入稍後會再試。",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "下載的壓縮檔每次解壓縮都失敗；請重試匯入以再試一次。",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "下載的壓縮檔解壓縮先前已被封鎖；請重試匯入以再試一次。",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "已下載，但檔案並不比媒體庫中現有的好。已在所有索引器上封鎖，不會再次下載。",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "在暫存輸出之前，解壓縮需要已解析的匯入目的地。",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "此壓縮檔內含巢狀超過 2 層的壓縮檔。",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "此壓縮檔內含超過 16 個巢狀壓縮檔。",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "壓縮檔比對到作品，但解壓縮的檔案無法在不複製的情況下移到作品的目的地。",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "壓縮檔輸出目錄不在暫存工作區內。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "壓縮檔外掛不支援解壓縮此壓縮格式。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "壓縮檔外掛資訊清單的輸出不是一般檔案。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "壓縮檔外掛的資訊清單列出的解壓縮檔案大小不同。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "壓縮檔外掛的輸出包含符號連結。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "壓縮檔外掛的輸出包含過多目錄。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "壓縮檔外掛的輸出包含過多項目。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "壓縮檔外掛的輸出包含過多檔案。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "壓縮檔外掛的輸出超過 2 TiB 上限。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "壓縮檔外掛的輸出不是一般檔案。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "壓縮檔外掛的輸出過大。",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "壓縮檔比對到作品，但無法在作品的目的地下重新解壓縮。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "壓縮檔來源位於其自身的解壓縮輸出中。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "壓縮檔來源中繼資料跳脫了其來源目錄。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "壓縮檔來源中繼資料超過項目上限。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "壓縮檔來源中繼資料必須指向一般檔案。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "壓縮檔來源不是一般目錄。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_ON_NETWORK_SHARE":
    "無法解壓縮網路共用上的壓縮檔。下載必須位於本機資料夾。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "壓縮檔來源不得為符號連結。",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "壓縮檔暫存輸出目錄不是空的。",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Sonarr 或 Radarr 匯入檢查結果已無法取得。請重新開始檢查。",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "要求重試時匯入已變更；請重新整理其紀錄。",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "記錄的清理沒有有效的路由歸屬。",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "清理定位器被重複使用，或身分不明確。",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID": "記錄的清理狀態無效。",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "拒絕刪除下載用戶端的輸出根目錄。",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "拒絕刪除下載用戶端內容，因為它與已設定的媒體庫根目錄重疊。",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "用戶端未回報下載已完成；匯入重試無法重新開始失敗或進行中的下載。",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "此用戶端工作 ID 現在屬於其他下載；請對保留的檔案使用手動匯入。",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "用戶端回報的字幕不是一般檔案。",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "用戶端回報的字幕是重新分析點。",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "用戶端傳回了不同的下載身分；請重新整理後重試。",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "尚未偵測到已完成的下載；偵測到後請再次釋放。",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "已完成的來源沒有可信的下載身分；請使用手動匯入。",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "因為來源已不再保有該檔案，副本已保留在目的地。",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "無法判斷現有目的地是否就是來源檔案本身。未移除任何內容。若顯示了保留路徑，來源會在該處而非其原本名稱。",
  "error.reason.IMPORT_DESTINATION_CONTENT_DIFFERS":
    "目的地名稱已被一個並非由此匯入放置的檔案佔用，且其內容與來源不同。兩個檔案皆已保留。",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "現有目的地就是來源檔案本身，移除來源會移除唯一的副本。未移除任何內容。",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "目的地已有一個並非此次匯入放置的檔案。未取代該處任何內容。",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "光碟匯入目標必須與其明確的集數對應完全相符。",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "光碟選取不能包含另外的單集或影集電影目標。",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "光碟選取無效或超過對應上限。",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "光碟標題需要各自不同且明確的單集對應。",
  "error.reason.IMPORT_DISK_FULL": "磁碟空間不足，無法匯入檔案。",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED": "此下載已在匯入中。",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "此下載已處理完畢；請重新整理其紀錄。",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "此下載正在等待匯入重試核對。",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "下載忙碌中或匯入已變更；請重新整理後重試。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "下載用戶端已完成的下載無法用於內容清理。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "下載用戶端設定已不符合此來源；請使用手動匯入。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND": "找不到下載用戶端。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "下載用戶端路徑對應的本機根目錄無法使用。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "下載用戶端內容清理檢查點不是目錄。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "下載用戶端內容清理需要已設定的用戶端 ID。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "下載用戶端內容路徑必須是絕對路徑。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "下載用戶端內容路徑不是檔案、目錄或符號連結。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "下載用戶端內容路徑位於用戶端的輸出根目錄之外。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "下載用戶端內容路徑經過符號連結。",
  "error.reason.IMPORT_DOWNLOAD_FAILED": "下載失敗；匯入前請重試下載。",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "此下載包含超過 256 組壓縮檔。",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "此下載尚無穩定的身分；其來源將繼續保留。",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "此下載的匯入沒有可據以授權釋放的作品。",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "下載內容目錄已不再是實際目錄。",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "下載內容目錄的項目過多，無法安全清點。",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "某個下載內容清點項目不是安全的相對路徑。",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "無法確定用戶端目前的下載狀態；請在其紀錄可用時再試一次。",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "此下載仍在匯入中；完成後再釋放其來源。",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "您沒有任何媒體庫的存取權。",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED": "無法載入此集。",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "找不到此集。",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "分集光碟需要播放標題對應；電影光碟無法對應集數。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "外部匯入設定多次列出同一個項目。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "外部匯入設定的 instanceId 重複。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "外部匯入設定的密鑰草稿不能為空；請改為清除草稿。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "某個外部匯入設定密鑰過長。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "外部匯入設定密鑰不能為空。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "外部匯入設定每種類型最多支援 500 個覆寫。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "外部匯入設定最多支援 25 個執行個體 API 金鑰。",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "無法存取解壓縮的壓縮檔工作區。",
  "error.reason.IMPORT_FILE_NOT_FOUND": "找不到來源檔案。",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "檔案內容在匯入後已變更；保留來源與用戶端項目。",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "檔案內容清理需要持久的工作歸屬。",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "檔案內容歸屬未經驗證；保留來源與用戶端項目。",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "無法解析此下載來自的抓取；可以解析後請再次釋放。",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "匯入的影片沒有檔名主體。",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "匯入的影片沒有上層目錄。",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "Scene 字幕的磁碟配額不足；已保留工作區。",
  "error.reason.IMPORT_IO_FAILED": "檔案系統操作失敗。",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED": "您沒有此媒體庫的存取權。",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "手動匯入候選 ID 必須是唯一的。",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "手動匯入候選 ID 為必填。",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "至少需要一個手動匯入候選項目。",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "某個手動匯入集數目標不屬於此作品。",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "手動匯入集數目標無法使用。",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "手動匯入檔案必須有檔案名稱。",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "手動匯入檔案位於受信任的來源根目錄之外。",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "手動匯入檔案路徑位於受信任的來源根目錄之外。",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "無法存取手動匯入檔案。",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "手動匯入對應只能指向一集或一部連結的電影，不能同時指向兩者。",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "手動匯入對應必須指向一集或一部連結的電影。",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "無法存取手動匯入路徑。",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "手動匯入請求的執行者已不存在。",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "手動匯入請求缺少執行者。",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "某個手動匯入影集電影目標不屬於此作品。",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "手動匯入影集電影目標無法使用。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "手動匯入來源的標準下載身分有衝突。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE": "手動匯入來源不是檔案。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "手動匯入來源根目錄不是檔案或目錄。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "手動匯入來源根目錄為必填。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "無法存取手動匯入來源根目錄。",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "手動匯入的作品與抓取此下載的 Scryer 提交不符。",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "手動選擇的作品不是此下載當初提交時的作品。",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "某個已對應的光碟集數已不屬於匯入的作品。",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "媒體檔案在匯入中繼資料發布前已變更。",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND": "找不到媒體檔案。",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "無法安全升級此檔案，因為無法解析任何已設定的媒體根目錄。",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "多個 Scene 字幕對應到相同目的地；已保留來源。",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "較新的匯入嘗試擁有此下載；請重新整理其紀錄。",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES": "此匯入並未保留其來源。",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "沒有可重試的已完成匯入嘗試；請使用手動匯入。",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "NZBGet 清理身分已變更。",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "移除 NZBGet 紀錄會刪除保留或未驗證的資料。",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "NZBGet 原生刪除的上層目錄無法使用。",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "NZBGet 原生刪除路徑未經驗證。",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "此下載的 NZBGet 清理資訊已無法取得。",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "拒絕升級，因為舊檔案位於目前的媒體根目錄之外；在現有檔案被移動、取代或刪除之前，請保留舊的根目錄設定。",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "內容目錄的歸屬未經驗證；拒絕刪除共用目錄。",
  "error.reason.IMPORT_PAYLOAD_SHARE_LOCATION_UNRESOLVED":
    "匯入此下載時使用的網路共用資料夾不再指向已儲存的位置；其檔案已保留。",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "內容與資源回收根目錄重疊。",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "下載用戶端內容路徑不得為檔案系統根目錄，也不得往上層目錄移動。",
  "error.reason.IMPORT_PERMISSION_DENIED": "檔案系統拒絕了匯入的存取。",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Prowlarr 匯入檢查結果已無法取得。請重新開始檢查。",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "匯入紀錄與其已完成的來源身分衝突；請使用手動匯入。",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "拒絕升級，因為無法解析舊檔案根目錄的資源回收筒設定。",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "升級期間拒絕取代舊檔案，因為它不是一般檔案。",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "釋放這些來源也會釋放某個您無權處理匯入之作品的匯入。",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "找不到匯入。",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "此匯入重試已在執行中或正在等待核對。",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND": "找不到重試匯入紀錄。",
  "error.reason.IMPORT_DOWNLOAD_NO_LONGER_TRACKED":
    "此匯入一直未完成，Scryer 已不再追蹤其下載。",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "已停止自動匯入重試：多次嘗試都沒有進展。修正原因後請重試匯入。",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "已儲存的光碟選取在匯入中繼資料發布前已變更。",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "超過 Scene 字幕總大小上限；已保留工作區。",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "無法取得 Scene 字幕的傳遞內容。",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "Scene 字幕目的地已存在且內容不同；已保留來源。",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "超過 Scene 字幕目錄項目上限。",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "超過 Scene 字幕目錄巢狀上限。",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "超過 Scene 字幕檔案數量上限；已保留工作區。",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "Scene 字幕控制代碼位於其擁有的工作區之外，或是重新分析點。",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "Scene 字幕控制代碼路徑不是有效的 UTF-16。",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "Scene 字幕位於其擁有的工作區之外。",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "Scene 字幕不是大小受限的一般檔案。",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "Scene 字幕不是一般檔案。",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "Scene 字幕路徑元件無效。",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "Scene 字幕路徑包含符號連結。",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID": "Scene 字幕路徑無效。",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "Scene 字幕路徑沒有檔案名稱。",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "超過 Scene 字幕大小上限。",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "暫存 Scene 字幕需要自有的壓縮檔工作區。",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "Scene 字幕暫存工作區無法使用。",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "Scene 字幕工作區身分已變更。",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "排程指令碼需要排程。",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "找不到指令碼。",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "指令碼建立後無法變更其觸發條件。",
  "error.reason.IMPORT_SOURCE_JOB_FAILED": "來源下載失敗。",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE": "手動匯入來源無法使用。",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "只有失敗或略過的匯入可以重試。",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "升級期間拒絕取代舊檔案，因為它是符號連結。",
  "error.reason.IMPORT_UNAVAILABLE": "此匯入已無法取消。",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH": "壓縮檔項目路徑不安全。",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "由於準備替換檔案失敗，已保留現有檔案。",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "拒絕升級，因為資源回收筒路徑不安全。",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "您沒有執行此動作的權限。",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "API 金鑰看起來是遮罩後的預留位置－請輸入實際的金鑰。",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "請指派一個索引器，以透過其目的地測試 HTTP/3 CONNECT。",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "基礎 URL 不得包含內嵌的認證資訊。",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED": "基礎 URL 必須包含主機。",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "基礎 URL 必須使用 http 或 https。",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "挑戰解決器 Proxy 不接受使用者名稱或密碼。",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED": "用戶端 ID 為必填。",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED": "用戶端名稱不能為空。",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED": "用戶端類型為必填。",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "此下載已在處理中。",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "此下載已處理完畢；沒有可忽略的內容。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "下載用戶端設定無效。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "找不到下載用戶端設定。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "下載用戶端不支援索引器所需的所有協定類別。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "此下載用戶端不支援密碼重試。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "必須提供至少一個下載用戶端欄位。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "下載用戶端項目 ID 為必填。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "下載用戶端名稱為必填。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "不支援此下載用戶端類型。",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "此下載目前的狀態無法手動匯入。",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND": "找不到下載提交。",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE": "此下載已無法進行手動匯入。",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "測試對外路由前請先啟用此 Proxy。",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "某個必填欄位是空的。",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "無法處理保留的來源。",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "HTTP/3 CONNECT 端點必須是 https://host[:port]，不含路徑、查詢或片段。",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "HTTP/3 CONNECT 需要 https 端點。",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "HTTP Proxy 基礎 URL 必須使用 http 或 https。",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "索引器設定 ID 為必填。",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID": "索引器設定無效。",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "索引器設定必須是 JSON 物件。",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND": "找不到索引器設定。",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "索引器連線測試未傳回有效的 Newznab caps 文件。",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "索引器連線測試失敗。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "下載用戶端連線測試失敗。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FOLDER_UNREACHABLE":
    "無法使用下載用戶端設定中的資料夾。請確認它是 Scryer 可以存取的現有資料夾的完整路徑。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_READ_ONLY_FOLDER_INSIDE_WRITABLE":
    "下載用戶端設定中的一個唯讀資料夾位於用戶端可以修改的資料夾內。請選擇互不重疊的資料夾。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_WRITABLE_FOLDER_INSIDE_WRITABLE":
    "下載用戶端設定中的一個可寫入資料夾位於用戶端可以修改的另一個資料夾內。請選擇互不重疊的資料夾。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FOLDER_BEHIND_LINK":
    "下載用戶端設定中的一個資料夾是連結，或需要經過連結才能到達。請輸入連結指向的真實路徑。",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "無法連線到索引器。",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "索引器連線 URL 為必填。",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "此索引器不支援 torrent，因此無法指派做種設定檔。",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "必須提供至少一個索引器欄位。",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED": "索引器 ID 為必填。",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED": "索引器名稱不能為空。",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "索引器外掛宣告了多個連線 URL 欄位。",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "索引器提供者未宣告支援的協定類別。",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "不支援此索引器提供者類型。",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "索引器提供者無法使用。",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED": "索引器拒絕了請求。",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "驗證期間索引器設定已變更；請重新載入後再測試一次。",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED": "您沒有此媒體庫的存取權。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "受管理的下層索引器無法直接同步。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "受管理的下層索引器由其上層同步控制。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "受管理的下層索引器由其上層同步控制，無法直接編輯。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "受管理的下層索引器需要下層鍵。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "受管理的下層索引器需要上層。",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "受管理的下層計畫多次列出同一個下層鍵。",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "每個受管理的子索引器項目都需要子鍵。",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "受管理的下層項目需要名稱。",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "受管理的下層項目需要提供者類型。",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "受管理的下層路由多次列出同一個範圍。",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "不支援某個受管理的下層路由範圍。",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "受管理的索引器無法使用 Proxy；挑戰解決由管理應用程式負責。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "手動匯入候選項目無法使用。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "手動匯入檔案已無法使用。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_OTHER_PICK_QUEUED":
    "此下載的另一個手動匯入已在排隊或正在執行，且選擇不同。這次的選擇未被使用：請等待該匯入完成，然後重新匯入。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "手動匯入選取已變更；請重新開啟匯入對話框。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "手動匯入選取的作品無法使用。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "手動匯入選取無法使用；請重新開啟匯入對話框。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "手動匯入的作品與抓取此下載的 Scryer 提交不符。",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "某個已對應的下載用戶端已不存在。",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "每分鐘最大查詢數必須至少為 1，或留空表示不限制。",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "每分鐘最大查詢數是在每個受管理的索引器上設定，而不是在同步它們的索引器上。",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "此索引器在本機設定的每月請求上限已達到。",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "此索引器在本機設定的每月抓取上限已達到。",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "無法可靠地檢查每月索引器用量；已拒絕請求。",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "每月請求與抓取上限必須是正整數，或留空表示不限制。",
  "error.reason.INDEXER_DAILY_QUOTA_REQUEST_LIMIT_REACHED":
    "此索引器在本機設定的每日請求上限已達到。",
  "error.reason.INDEXER_DAILY_QUOTA_GRAB_LIMIT_REACHED":
    "此索引器在本機設定的每日抓取上限已達到。",
  "error.reason.INDEXER_DAILY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "無法可靠地檢查每日索引器用量；已拒絕請求。",
  "error.reason.INDEXER_DAILY_QUOTA_CONFIGURATION_INVALID":
    "每日請求與抓取上限必須是正整數，或留空表示不限制。",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "最少做種者下限不能為負數。",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "某個 DNS 項目不是 DNS 伺服器位址；`DNS` 行只接受 IP 位址。",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "此提供者類型沒有可用的索引器管理用戶端。",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "此提供者類型沒有可用的索引器提供者。",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "只有 SSH 通道使用私密金鑰複雜密碼。",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "只有 SSH 通道 Proxy 會固定主機金鑰。",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "只有通道使用私密金鑰。",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "密碼重試需要明確的下載用戶端。",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "外掛傳回了無效的設定欄位。",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "私密金鑰必須是以 -----BEGIN 開頭、以 ----- 結尾的 PEM 區塊。",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "此提供者類型不支援受管理的下層同步。",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED": "提供者類型不能為空。",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Prowlarr 索引器無法使用挑戰解決器；挑戰處理由 Prowlarr 負責。",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "無法為 Prowlarr 管理上層指派做種設定檔。",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "無法將 Prowlarr 管理上層對應到下載用戶端。",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "此類型的 Proxy 不使用挑戰解決器協定。",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "Proxy 基礎 URL 必須包含主機。",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "代理伺服器基礎 URL 無效。請輸入包含支援的協定、主機與連接埠的完整 URL。",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED": "Proxy 基礎 URL 為必填。",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "找不到 Proxy 設定。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "此 Proxy 已指派給已啟用的下載用戶端。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "此 Proxy 已指派給已啟用的索引器。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "此 Proxy 設定已指派給一或多個下載用戶端。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "此 Proxy 設定已指派給一或多個索引器。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED": "Proxy 設定 ID 為必填。",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND": "找不到 Proxy 設定。",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID": "Proxy 認證資訊無效。",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "此下載用戶端的 Proxy 已停用。",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "此索引器的 Proxy 已停用。",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "必須提供至少一個 Proxy 欄位。",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED": "Proxy 名稱為必填。",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "Proxy 密碼需要搭配使用者名稱。",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "Proxy 逾時必須介於 1 到 120 秒之間。",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "Proxy 基礎 URL 不得內嵌認證資訊；請使用使用者名稱與密碼欄位。",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "遠端 DNS 僅適用於 SOCKS Proxy。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "必須提供至少一個做種設定檔欄位。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "做種設定檔 ID 為必填。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND": "找不到做種設定檔。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "此做種設定檔仍指派給某個索引器或下載用戶端。",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "SOCKS4 Proxy 不攜帶認證資訊；需要驗證的 Proxy 請使用 SOCKS5。",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "SOCKS4 Proxy 基礎 URL 必須使用 socks4 或 socks4a。",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "socks5h:// 與 socks4a:// 協定會在代理伺服器端解析名稱。若要在本機解析，請使用 socks5:// 或 socks4://。",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "SOCKS5 Proxy 基礎 URL 必須使用 socks5 或 socks5h。",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID": "無法讀取 SSH 私密金鑰。",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "SSH 通道不接受密碼；請使用 Ed25519 或 ML-DSA 私密金鑰。",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "SSH 通道需要 Ed25519 或 ML-DSA 私密金鑰。",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "SSH 通道需要使用者名稱。",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "SSH 通道基礎 URL 必須使用 ssh。",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "已儲存的 Proxy 協定與其提供者不符。",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "測試 URL 必須使用 HTTP 或 HTTPS，且不得包含認證資訊。",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "此追蹤中的下載正在處理中。",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND": "找不到追蹤中的下載。",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "只有匯入被封鎖或失敗的下載可以忽略。",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_WAITING_FOR_IMPORT_RETRY":
    "只有等待重試的匯入才能立即重試。",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE": "通道 MTU 超出允許範圍。",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "WireGuard 介面位址無效。",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "WireGuard 通道至少需要一個介面位址；請從 WireGuard 設定複製 `Address` 行（例如 `10.6.0.2/32`）。",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "WireGuard 基礎 URL 必須使用 wireguard。",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "只有 WireGuard 通道使用對等端公開金鑰、預先共用金鑰、通道位址、DNS 伺服器、MTU 或 keepalive。",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID": "WireGuard 金鑰無效。",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "WireGuard 通道以金鑰驗證，而非使用者名稱或密碼。",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "WireGuard 通道沒有可重設的主機金鑰。",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "WireGuard 通道需要 `[Peer]` 區段中對等端的公開金鑰。",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "WireGuard 通道需要私密金鑰；WireGuard 金鑰是 32 位元組的 base64，與 `wg genkey` 輸出完全相同（44 個字元，以 `=` 結尾）。",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "發行抓取工作必須從抓取 mutation 開始。",
  "error.reason.JOB_TASK_FAILED": "要求的背景工作失敗。",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "取得搜尋工作必須從取得搜尋 mutation 開始。",
  "error.reason.JOB_ACTION_PERMISSION_DENIED": "您沒有執行此動作的權限。",
  "error.reason.JOB_ALREADY_RUNNING": "此工作已在執行中。",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "應用程式升級工作必須從應用程式升級 mutation 開始。",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN": "圖片編碼正在關閉。",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "背景媒體庫重新整理已暫時停用。",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "自訂工作執行未指定指令碼。",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "自訂工作執行需要要執行之排程指令碼的 ID。",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "探索增量更新需要有效的世代。",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "探索增量更新需要先前的指紋。",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "清空資源回收筒已在執行中。",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN": "完整雜湊補齊正在關閉。",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED": "您沒有此媒體庫的存取權。",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "媒體庫刪除工作必須透過刪除媒體庫開始。",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "位置作業必須從位置作業 mutation 開始。",
  "error.reason.JOB_IMPORT_JOBS_INVALID":
    "匯入會在下載完成或手動匯入加入佇列時開始。",
  "error.reason.JOB_SERVICE_PASS_JOBS_INVALID":
    "此輪處理由其背景服務執行時開始。",
  "error.reason.JOB_OWN_FLOW_JOBS_INVALID":
    "此工作需從其專屬畫面啟動，而非從工作清單啟動。",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "媒體檔案刪除工作必須從媒體檔案刪除 mutation 開始。",
  "error.reason.JOB_NO_LIBRARIES": "此工作沒有可執行的媒體庫。",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "此工作只能依其設定的排程執行。",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "拒絕還原此資源回收筒項目，因為其原始路徑位於媒體庫根目錄之外。",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "資源回收筒批次不能多次包含同一個項目。",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "資源回收筒批次最多 250 個項目。",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "請至少選取一個資源回收筒項目。",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND": "找不到資源回收項目。",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "此資源回收筒項目已有作業正在執行。",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "資源回收清除工作必須從資源回收筒 mutation 開始。",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "此資源回收筒項目已有還原正在執行。",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "所選目的地之一已有資源回收還原正在執行。",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "資源回收還原工作必須從資源回收還原 mutation 開始。",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "資源回收還原預覽已過時；請重新檢視衝突選擇。",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "拒絕取代還原目的地，因為它不是一般檔案。",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "拒絕取代檔案，因為資源回收筒無法使用。",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "確認後還原目的地已變更；請預覽後重試此項目。",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "此排程指令碼已在執行中。",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED": "此排程指令碼已停用。",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "此排程指令碼已不存在。",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "找不到指令碼。",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT": "此指令碼不是排程指令碼。",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "所選的資源回收項目不能共用同一個還原目的地。",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "請選取要重新整理分數的檔案、季或作品。",
  "error.reason.JOB_SYMLINK_REFUSED": "拒絕取代還原目的地，因為它是符號連結。",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "作品刪除工作必須從作品刪除 mutation 開始。",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "作品重新命名工作必須從重新命名 mutation 開始。",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "您沒有檢視資源回收筒的權限。",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "已達自動作品探索深度上限。",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE": "批次大小必須為正數。",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "此系列不屬於此作品。",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "某個已設定的根目錄無效。",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "無法刪除預設媒體庫。",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "此媒體類型沒有預設媒體庫。",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "請選擇此媒體庫支援的監控預設值。",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "拒絕以單一檔案刪除來刪除目錄。",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "拒絕刪除此路徑，因為它位於已設定的根目錄之外。",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "拒絕刪除此路徑，因為它沒有上層目錄。",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING": "此媒體庫正在刪除中。",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "目的地資料夾包含獨立或未解析的作品邊界。",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "拒絕還原此回收的檔案，因為其目的地已被佔用。",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "集數資料夾的選用群組無效。",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID": "集數資料夾樣式無效。",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED": "至少需要一個集數 ID。",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED": "至少必須選取一集。",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND": "找不到外部字幕。",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "無法將待匯入檔案附加到所選電影。",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "無法將待匯入檔案綁定到所選集數。",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "目的地資料夾已包含其他作品資料夾；它是整理用資料夾，而不是作品資料夾。",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "資料夾歸屬衝突無法綁定或接管。",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "已連結的資料夾在掃描前需要明確解決歸屬。",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_LIBRARY":
    "已連結的資料夾指向媒體庫資料夾內部，因此未轉換。",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_TITLE_FOLDER":
    "已連結的資料夾指向另一個作品的資料夾內部，因此未轉換。",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_UNAVAILABLE":
    "無法讀取已連結資料夾的目標，因此未轉換。",
  "error.reason.LIBRARY_LINKED_FOLDER_LINKS_NOT_SUPPORTED":
    "此媒體庫的儲存空間不支援連結，因此已連結的資料夾未轉換。",
  "error.reason.LIBRARY_LINKED_FOLDER_CONVERSION_FAILED":
    "無法將已連結的資料夾轉換為由連結組成的資料夾。",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "生命週期要刪除的檔案已變更；需要重新評估。",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "生命週期刪除的指紋已變更。",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "生命週期刪除的目標已變更；需要重新評估。",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND": "找不到媒體檔案。",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "媒體身分與建議的作品資料夾衝突。",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "拒絕刪除或還原此檔案，因為沒有可用的已設定媒體根目錄。",
  "error.reason.LIBRARY_NAME_REQUIRED": "媒體庫名稱為必填。",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "沒有可用於安全刪除的已設定根目錄。",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "此作品已有檔案，因此其媒體庫編號只會隨著移動這些檔案的重新命名一起變更。",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "此待匯入項目並未在等待媒體庫編號選擇。",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "部分檔案無法移到新的編號，因此未變更編號。",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "無法儲存此編號的劇集配置，因此編號與檔案都維持原狀。",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "編號已變更，但無法儲存其劇集配置，也無法還原先前的編號。未移動任何檔案。",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "一或多個所選集數不屬於目標作品。",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "只有由提供者下載的字幕可以加入封鎖清單。",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE": "擁有的資料夾無法使用。",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT": "路徑不能超出其根目錄。",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "路徑或命名範本包含無效的路徑元件；只能使用相對且非空的元件，且不得為 . 或 ..",
  "error.reason.LIBRARY_PATH_INVALID": "路徑必須是絕對路徑。",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY": "媒體庫路徑不是目錄。",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "拒絕刪除或還原此路徑，因為它位於已設定的媒體根目錄之外。",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "此待匯入項目正在處理中。",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "待匯入目錄中沒有可附加的檔案。",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "待匯入項目沒有已知的作品。",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "待匯入檔案無法使用。",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED": "待匯入 ID 為必填。",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "一次要忽略的待匯入項目過多。",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND": "找不到待匯入項目。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "待匯入路徑是資料夾而非檔案，因此無法綁定到集數；其過時的作品連結已清除，請重新載入待匯入項目，並再次將資料夾附加到作品。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID": "待匯入路徑遺失或無效。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE": "待匯入路徑不是檔案。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "待匯入路徑不是檔案或目錄。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "待匯入路徑沒有上層資料夾。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "待匯入路徑無法使用。",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "待匯入項目需要明確綁定集數。",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "已記錄的媒體路徑沒有資料夾。",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "已記錄的媒體路徑位於其作品擁有的資料夾之外。",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "已記錄的字幕路徑位於其作品擁有的資料夾之外。",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "拒絕回收此檔案，因為資源回收筒路徑不安全。",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "資源回收項目 ID 不是有效的不透明 ID。",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "拒絕刪除或還原此檔案，因為它不是一般檔案。",
  "error.reason.LIBRARY_RENAMER_DISABLED": "此媒體類型已關閉重新命名。",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING": "此作品已有重新命名正在執行。",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP": "所選的作品資料夾重疊。",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "建議的重新命名路徑位於其媒體庫根目錄之外。",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "預覽重新命名後檔案已變更。請重新預覽重新命名。",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "要求的媒體類型與作品的媒體類型不符。",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND": "找不到媒體庫。",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "此媒體類型尚未設定任何媒體庫根目錄。",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "此媒體庫根目錄已被另一個媒體庫使用。",
  "error.reason.LIBRARY_ROOT_CANNOT_USED": "無法使用此媒體庫根目錄。",
  "error.reason.LIBRARY_ROOT_DUPLICATED": "媒體庫中的根目錄必須唯一。",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "同一個根目錄列出了兩次。每個根目錄只保留一個項目。",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "確認要移除的根目錄已與儲存內容不符。請重新載入媒體庫後再試一次。",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "此次儲存會移除尚未確認的根目錄。請重新載入媒體庫，並在儲存前檢查根目錄。",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "該資料夾已是此媒體庫的根目錄。請保留現有的根目錄，不要再次新增。",
  "error.reason.LIBRARY_ROOT_REQUIRED": "媒體庫至少需要一個根目錄。",
  "error.reason.LIBRARY_HOLDS_UNREADABLE_TITLES":
    "此媒體庫或根目錄中有作品的媒體類型無法由此版本的 Scryer 讀取，因此無法移除。",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "要移除的根目錄下有作品正在移動或刪除。完成後請再試一次。",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING": "媒體庫掃描已在執行中。",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "無法取消此媒體庫掃描工作階段。",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "此資料夾不是可供掃描的有效作品邊界。",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND": "找不到媒體庫掃描工作階段。",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED": "此媒體類型不支援媒體庫掃描。",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "範圍限定的原則刪除無法移除目錄。",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "所選資料夾是整理用資料夾或混合作品配置；請選取包含其媒體的作品資料夾。",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "拒絕刪除或還原此檔案，因為它是符號連結。",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "命名範本包含不成對的大括號。",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "命名範本必須包含身分代碼。",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "範本的選用群組無效。",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED": "重新命名範本為必填。",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "命名範本使用了不支援的代碼。",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "此作品已存在於此媒體庫中。",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY": "作品目錄不是目錄。",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "作品資料夾與另一個作品重疊；拒絕刪除媒體。",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED": "需要作品身分。",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "重新命名請求中有重複的作品 ID。",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "作品媒體庫掃描僅支援分集作品。",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER": "作品沒有擁有的資料夾。",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA": "作品沒有已記錄的媒體。",
  "error.reason.LIBRARY_TITLE_REQUIRED": "重新命名至少需要一個作品。",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "集數資料夾代碼未關閉。",
  "error.reason.LIST_ACCOUNT_DISABLED": "帳號已停用。",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND": "找不到清單帳號連結。",
  "error.reason.LIST_ACCOUNT_NOT_FOUND": "找不到清單帳號。",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "新增與搜尋需要作品管理權限。",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK": "無法開始帳號連結。",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "變更離開處理需要作品管理權限。",
  "error.reason.LIST_EXCLUSION_NOT_FOUND": "找不到清單排除項目。",
  "error.reason.LIST_OWNER_DISABLED": "清單擁有者已停用。",
  "error.reason.LIST_OWNER_NOT_FOUND": "找不到清單擁有者。",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "此成員不允許使用個人清單。",
  "error.reason.LIST_PROVIDER_NOT_FOUND": "找不到清單提供者。",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "此清單的帳號在請求期間已變更。請重新整理頁面後再試一次。",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND": "找不到清單訂閱。",
  "error.reason.LIST_TITLE_NOT_FOUND": "找不到作品。",
  "error.reason.LIST_USER_NOT_FOUND": "找不到使用者。",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "目錄無法對應作品已記錄資料夾以外的檔案。請先修正其資料夾對應。",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "此作品的目錄路徑不明確。移動前請先修正其資料夾對應。",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "已確認的計畫中沒有此作品的指示。",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "無法比較檔案。請確認檔案可讀取後再試一次；已保留來源。",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "比較期間目的地已變更。已保留來源；請在檔案不再變動時再試一次。",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "目的地副本已不再保有此次移動證實與來源相同的內容。已保留來源；請重試以再次比較檔案。",
  "error.reason.LOCATION_DESTINATION_HOLDS_UNREADABLE_TITLES":
    "目的地中有作品的媒體類型無法由此版本的 Scryer 讀取，因此無法將作品移動到該處。",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "目的地沒有足夠的可用空間存放此檔案。已保留來源；請釋出空間後再試一次。",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "目的地暫存路徑被一個並非由此次移動寫入的檔案佔用。兩個檔案皆已保留；請移動或移除該檔案後再試一次。",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer 無權在目的地寫入此檔案。已保留來源；請檢查資料夾權限後再試一次。",
  "error.reason.LOCATION_DESTINATION_REQUIRED": "請選擇目的地媒體庫或根目錄。",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND": "找不到目的地作品。",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "某個現有路徑不是一般檔案。請解決衝突的路徑後再試一次；已保留來源。",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "來源清理前有檔案變更。已保留來源；請重試以再次比較。",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "比較期間有檔案變更。已保留來源；請在檔案不再變動時再試一次。",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING": "計算雜湊時檔案已變更。",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "此資料夾已歸另一個作品所有；請選擇交換或接管。",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "此資料夾不在此媒體庫的根目錄內。",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "此資料夾並非歸另一個作品所有，因此不適用此解決方式。",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "此資料夾是媒體庫根目錄，而不是作品資料夾。",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED": "資料夾路徑為必填。",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "完整雜湊補齊已在執行中。",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED": "完整雜湊補齊已取消。",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND": "找不到媒體庫。",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND": "找不到媒體庫根目錄。",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED": "已封鎖合併這些作品。",
  "error.reason.LOCATION_MERGE_UNAVAILABLE": "此合併沒有有效的身分對應。",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "會有多筆目錄紀錄指向同一路徑。請先解決該目錄衝突，再確認手動移動。",
  "error.reason.LOCATION_OPERATION_NOT_FOUND": "找不到位置作業。",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "位置作業的來源媒體庫無法使用。",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "此位置作業仍在執行中；請先取消或等待它停止。",
  "error.reason.LOCATION_OWNERSHIP_BUSY": "目前有位置作業擁有這些項目。",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "資料夾不得包含 . 或 .. 元件。",
  "error.reason.LOCATION_PATH_NOT_FOUND": "找不到路徑。",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "所選資料夾解析後位於其媒體庫根目錄之外。",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "此作品已記錄的資料夾是媒體庫根目錄，不是可交換的資料夾；請改為接管資料夾。",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING": "復原已在執行中。",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "復原已提交；遺失的收據無法授權再次複製。",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "已達內容探索上限。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "復原目的地的上層資料夾都不存在。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "復原目的地不是有效的作品資料夾。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "內容探索期間目的地已變更。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "無法取得目的地；已保留原始與暫存檔案。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "目的地內容不符；兩個檔案皆已保留。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "有多個目的地檔案符合遺失來源的雜湊。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "沒有任何目的地檔案符合遺失來源的完整內容雜湊。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "有多個目的地檔案與遺失來源的名稱和大小相同。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "沒有目的地檔案與遺失來源的名稱和大小相同。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "超過產生的目的地清查上限。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "復原計畫沒有目的地。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "目的地位於作品媒體庫之外。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "另一個作品擁有重疊的目的地資料夾。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "復原目的地的上層不是目錄。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "目的地沒有上層目錄。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "復原檔案的目的地互相衝突或超出作品資料夾。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "某個目的地已與另一筆媒體紀錄關聯。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "沒有已證實的目的地根目錄。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN": "沒有已證實的目的地。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "產生的目的地包含無關內容；歸屬仍未解決。",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "復原不會跟隨含點區段的路徑。",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "無法取得檔案系統身分。",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "不支援檔案系統身分。",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "復原檔案不在已保存的計畫中。",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "另一個作品追蹤了某個來源或目的地檔案。",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "已達資料夾探索上限；不會自動修復。",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "有多個資料夾識別為此作品。",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "確切的資料夾身分已變更；歸屬仍未解決。",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "沒有媒體或確切 ID 的資料夾能確立歸屬。",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "追蹤的資料夾身分與作品矛盾。",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED": "缺少完整雜湊。",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "產生的目的地不是此復原已記錄的資料夾。",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "產生的目的地不是目錄。",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "產生的目的地已存在，但沒有歸屬證據。",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "資料夾身分證據互相衝突。",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "身分附屬檔案不受支援或過大。",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "復原需要獨立的目的地副本，而非硬連結。",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "媒體並未散置於損毀的上層目錄中。",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "媒體沒有上層資料夾。",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "復原需要原生檔案系統的絕對路徑。",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "作品歸屬已變更；已保留原始檔案。",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE": "復原路徑無法使用。",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND": "找不到復原計畫。",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED": "不支援的復原計畫。",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "復原目的地與已設定的資源回收儲存空間重疊。",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED": "復原需要一般檔案。",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "復原不會跟隨重新分析點。",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "媒體庫根目錄已變更；復原需要新的計畫。",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "作品媒體庫沒有已設定的根目錄。",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "作品歸屬不屬於根目錄損毀的情況。",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "此復原所用的媒體庫根目錄已不再設定。",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "找不到所選的根目錄。",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "所選的根目錄不在損毀的上層目錄之下。",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "來源與目的地都不存在。",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED": "驗證期間來源已變更。",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "遺失的來源沒有完整內容證明。",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "無法取得來源檔案名稱。",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "遺失的來源沒有經證實的完整雜湊。",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "追蹤的來源既不在已證實的資料夾中，也未散置於損毀的上層目錄中。",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "來源的上層目錄無法使用。",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN": "復原不會跟隨符號連結。",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "復原期間作品已變更；已保留原始對應。",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND": "找不到作品。",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "追蹤的媒體已變更；已保留原始檔案。",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "無法傳輸相關的媒體檔案。已保留其附屬檔案。",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "相關媒體的傳輸已中斷。已保留來源。",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "根目錄移動僅限單一媒體庫；跨多個媒體庫的選取請選擇目的地媒體庫。",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED": "請為此根目錄選擇新路徑。",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "此根資料夾不是媒體庫已設定的根目錄。",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "所選資料夾與另一個作品的資料夾重疊；未變更任何歸屬。",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE": "此選取沒有可移動的內容。",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "清理時曾將來源移到一旁以區分其副本，但無法以原名稱放回。它保留在移置的位置，且未移除任何內容。",
  "error.setAsideSourceKeptNamed":
    "清理時曾將來源移到一旁以區分其副本，但無法以原名稱放回。它保留在 {{leftBehindPath}}，且未移除任何內容。",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "清理前來源已變更；已保留來源。",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "放置檔案期間來源已變更。",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "傳輸期間來源已變更。已保留來源；請在檔案不再變動時再試一次。",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "清理前來源或目的地已變更。",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "來源與目的地是相同的路徑。",
  "error.reason.LOCATION_STALE_PLAN": "計畫已變更。請再次預覽。",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "此作品沒有可交換的資料夾；請改為接管資料夾。",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "請至少選取一個要移動的作品。",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "傳輸的檔案需要再次驗證，才能更新其目錄項目。",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "傳輸的檔案尚未完成驗證。其目錄項目維持不變。",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "在目的地建立的連結無法證實為來源，也無法移除，因此仍然存在。已保留來源；重試前請檢查該路徑。",
  "error.reason.LOCATION_VERIFICATION_FAILED": "傳輸檔案的驗證失敗。",
  "error.reason.LOCATION_VERIFICATION_MISMATCH": "目的地未通過驗證。",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "此規則已在您的媒體庫執行過動作，刪除它會抹去其所做事項的紀錄。請改為設為停用：規則會立即停止，紀錄也會保留。",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "生命週期的檔案涵蓋範圍不明確。",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "候選項目數量已變更。啟用前請檢查目前的數量。",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "刪除子項目需要指定集或季。",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "此規則正在對一個作品執行操作。請先將其設為停用，待該操作完成後再刪除。",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles 的 Unmonitor 前置條件不相容。",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles 需要先前的 Unmonitor 步驟。",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND": "找不到生命週期排除項目。",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "必填欄位為空。",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "生命週期的檔案擁有權已變更。",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "生命週期的目標檔案已變更；需要再次評估。",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID": "寬限期必須為零天或以上。",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "寬限期最多為 3650 天（十年）。",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES": "電影作品沒有集數清單。",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "此規則會讀取特定人員的事實，因此儲存它需要管理權限的權限。請管理員儲存，或改寫規則不使用這些事實。",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "預覽最多接受 50 個作品。",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "預覽需要一至五十個主體。",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "預覽主體不存在、不在規則的媒體庫中，或不屬於所選的作品與範圍。",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "確認期間規則已變更；啟用刪除前請再次檢查。",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "啟用刪除前必須再次檢查規則設定；請重新開啟確認。",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED": "規則評估失敗。",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED": "生命週期規則編譯失敗。",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND": "找不到生命週期規則集。",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "此規則隨 Scryer 提供，無法編輯；可以檢視並變更其狀態。",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "此規則隨 Scryer 提供，無法刪除。請改為設為停用。",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "此規則隨 Scryer 提供，無法重新命名。",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID": "生命週期規則原始碼無效。",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "此規則的動作永遠不會變更任何東西，因此只能以試執行方式執行。",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED": "規則驗證失敗。",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "生命週期序列步驟參數無效。",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED": "必須提供生命週期主體 ID。",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID": "生命週期主體類型無效。",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "找不到生命週期主體，或它已不屬於此作品。",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "取消監控候選項目的身分與其作品不符。",
  "error.reason.MEDIA_ANALYSIS_INVALID": "媒體分析結果無效。",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "圖片工作者數量必須是 2 或 4。",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "快取的 JPEG 編碼器傳回了無效的 AVIF。",
  "error.reason.MEDIA_CACHED_WEBP_INVALID":
    "快取的 JPEG 編碼器傳回了無效的 WebP。",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG": "快取的圖片不是 JPEG。",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED": "無法解碼快取的 JPEG。",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "快取 JPEG 的尺寸或目標寬度無效。",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED": "不支援的快取 JPEG 類型。",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE": "快取的 JPEG 超過來源大小上限。",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE": "認領延長必須是未來的時間。",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "認領延長必須延長仍有效的有限租約。",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND": "找不到系列。",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY": "必須提供至少一個系列欄位。",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND": "找不到目的地媒體庫。",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "光碟分析需經檢閱，集數才能變為可用。",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "光碟集數對應需要 ISO 映像檔。",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE": "光碟集數對應重複。",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "光碟集數對應無效或不完整。",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "超過光碟集數對應上限。",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "光碟集數屬於其他作品或已不存在。",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_DISC":
    "只能為 ISO 映像檔或 Blu-ray 資料夾選擇光碟標題。",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "光碟選取需要 ISO 映像檔。",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "某個光碟標題的長度與其對應的集數不合理。",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "每一集與每個不同的播放標題都只能出現在一個對應中。",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "集數對應需要影集作品。",
  "error.reason.MEDIA_EPISODE_NOT_FOUND": "找不到該集。",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY": "必須提供至少一個集數欄位。",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS": "外部 ID 已對應到多個作品。",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND": "找不到此媒體類型的媒體庫。",
  "error.reason.MEDIA_FILE_NOT_FOUND": "找不到媒體檔案。",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED": "媒體檔案的歸屬已變更。",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED": "無法解碼圖片。",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY": "圖片尺寸不得為零。",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "此圖片的像素數超過圖片允許的上限。",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED": "無法偵測圖片格式。",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED": "不支援的圖片格式。",
  "error.reason.MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED":
    "此漸進式 JPEG 使用了 Scryer 無法解碼的色度子取樣方式。",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "映像檔中沒有可辨識的光碟標題。",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "圖片代理回應的位元組與其圖片內容類型不符。",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "不支援的圖片代理內容類型。",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE": "圖片代理回應過大。",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED": "未核准的圖片代理來源。",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "圖片來源未通過公開 HTTP URL 驗證。",
  "error.reason.MEDIA_IMAGE_TRUNCATED":
    "圖片檔案不完整：資料在最後一個像素之前就已結束。",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND": "找不到媒體庫。",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY": "媒體庫路徑必須是目錄。",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE": "媒體庫路徑錯誤。",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "此媒體庫根目錄已設定。",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND": "找不到媒體庫根目錄。",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "該資料夾已是此媒體庫的根目錄。請保留現有的根目錄，不要再次新增。",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY": "媒體庫根目錄路徑不能為空。",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "仍有作品參照此媒體庫根目錄時無法移除。",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE": "生命週期認領已不再有效。",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND": "找不到清單帳號。",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND": "找不到清單排除項目。",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING": "缺少清單電影選取。",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND": "找不到清單訂閱。",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND": "找不到位置作業。",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "某個已對應的光碟標題分析不完整或不受支援。",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "某個已對應的光碟標題沒有確定的長度。",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "某個已對應的光碟標題已不存在；請檢查對應。",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "已對應的集數不屬於此作品。",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "每個完整的光碟標題請對應到一集；合併的集數需要各自製作的播放標題。",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "最多允許 16 種搜尋語言。",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED": "所選電影沒有受支援的身分。",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "此目標未編譯原生診斷功能。",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "數字光碟標題身分無效。",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED": "無法為作品解決待匯入項目。",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "播放對應的連線 ID 與保存目標不符。",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "復原在目錄提交前已取消；已保留原始對應。",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "超過復原目錄證據上限；未進行任何變更。",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED": "復原身分已變更。",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED": "復原期間媒體已變更。",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE": "目前狀態下無法重新規劃復原。",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID": "無效的復原作業。",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND": "找不到復原作業。",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED": "復原計畫已變更或仍未解決。",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING": "缺少復原根目錄。",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "超過復原暫存證據上限。",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND": "找不到復原作品。",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "復原需要相符的完整驗證收據。",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "復原檔案沒有持久的驗證收據。",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "已登記的媒體路徑在檢查前已變更。",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "移動動作需要重新命名目標路徑。",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "無法確定要求的光碟標題；請檢查其檢查狀態。",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "要求的光碟標題不存在。",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "進階監控僅適用於影集與動漫作品。",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "核准期間請求作品已變更；請重試。",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "核准的品質設定檔名稱為必填。",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "核准的品質設定檔為必填。",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "認領延長必須將有限租約延長至未來。",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "您不是此媒體請求的擁有者。",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "外部 ID 對應到多個作品。",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED": "媒體請求 ID 為必填。",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "媒體庫的媒體類型與請求的媒體類型不符。",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND": "找不到媒體庫。",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "找不到生命週期認領。",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "清單電影的核准必須保留其所選電影。",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "清單電影的請求必須保留其所選電影。",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "媒體請求必須包含可搜尋的 SMG 識別碼。",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "進階監控至少需要一季或一部影集電影。",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG 沒有傳回此電影的中繼資料。",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "只有已關閉的媒體請求可以重新開啟。",
  "error.reason.MEDIA_REQUEST_NOT_FOUND": "找不到請求。",
  "error.reason.MEDIA_REQUEST_NOT_PENDING": "請求已不再等待處理。",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING": "媒體請求已不再等待處理。",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "只有已關閉的媒體請求可以重新開啟。",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "品質設定檔 ID 為必填。",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "所選的品質設定檔不明。",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED": "必須提供釋放原因。",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "此媒體庫不允許請求的品質設定檔。",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "不支援請求的監控類型。",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED": "請求作品為必填。",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND": "找不到媒體請求。",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING": "媒體請求已不再等待處理。",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "此作品已存在於目標媒體庫中。",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "作品正在修改中；請重試核准。",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "核准期間作品已變更；請重試。",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND": "找不到作品。",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID": "批次大小必須大於 0。",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "某個搜尋語言不明；請從搜尋語言選擇器提供的語言中選擇。",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED": "所選的根目錄已變更。",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND": "找不到影集電影連結。",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "只能從 Jellyfin 或 Emby 伺服器選擇帳號；Plex 帳號透過以 Plex 登入來連結。",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "媒體伺服器基礎 URL 必須是 HTTP 或 HTTPS URL。",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "媒體伺服器基礎 URL 不得包含查詢或片段。",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED": "媒體伺服器基礎 URL 為必填。",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Emby 管理員的使用者名稱與密碼皆為必填。",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Jellyfin 管理員的使用者名稱與密碼皆為必填。",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "有已連結帳號的連線無法變更提供者。",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "變更 Emby 伺服器 URL 需要已儲存的 API 金鑰。",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "請選擇 Emby API 金鑰或本機管理員認證資訊其中之一，不能兩者都用。",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "請選擇 Jellyfin API 金鑰或 Jellyfin 管理員登入認證資訊其中之一，不能兩者都用。",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "媒體伺服器連線 ID 為必填。",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND": "找不到伺服器連線。",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "媒體伺服器連線被已連結帳號參照；請改為停用它。",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "媒體伺服器連線被通知管道參照；請改為停用它。",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "啟用登入、連結或自動新增前，請先探索並選取 Plex 伺服器。",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED": "Emby API 金鑰為必填。",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND": "找不到 Emby 頭像。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby 連線沒有已驗證的伺服器身分。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "Emby 連線需要已驗證的整合 API 金鑰。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Emby 連線測試需要已儲存的整合 API 金鑰。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "Emby Connect 設定不接受貼上的 API 金鑰或本機管理員認證資訊。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "Emby Connect 登入需要已驗證的伺服器身分。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "Emby Connect 密碼為必填。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "此連線已停用 Emby Connect 登入。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "Emby Connect 測試需要 Emby 連線。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "Emby Connect 使用者名稱或電子郵件為必填。",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "Emby 伺服器身分與已儲存的連線不符。",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "列出 Emby 使用者需要 Emby 連線。",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "列出 Emby 使用者需要已儲存的整合 API 金鑰。",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "已啟用的 Emby 連線必須保留已驗證的 API 金鑰。",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND": "找不到該集。",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "媒體伺服器外部 URL 不得包含認證資訊。",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "媒體伺服器外部 URL 必須是 HTTP 或 HTTPS URL。",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "媒體伺服器外部 URL 不得包含查詢或片段。",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "列出 Jellyfin 使用者需要 Jellyfin 連線。",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "列出 Jellyfin 使用者需要已儲存的 API 金鑰；請儲存 API 金鑰以載入 Jellyfin 使用者。",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "本機 Emby 設定不接受 Emby Connect 認證資訊。",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "媒體伺服器路徑對應的來源路徑必須唯一。",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "Plex 帳號沒有所選伺服器的存取權。",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex 未傳回該帳號可存取的任何伺服器。",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "所選的 Emby Connect 伺服器身分與可連線的伺服器不符。",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "Plex 探索未傳回所選的 Plex 伺服器。",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "請選取一個 Emby Connect 伺服器。",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "儲存此連線前請先選取 Plex 伺服器。",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "選取 Plex 伺服器前請先以 Plex 登入。",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "請以 Plex 登入以測試此連線。",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "檢查期間媒體來源已變更。",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "檢查期間媒體來源或選取已變更；請重新整理後重試。",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "對應期間媒體來源或選取已變更；請重新整理後重試。",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "不支援變更作品的媒體類型，因為作品無法在媒體庫之間移動。",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "不支援的作品圖片內容類型。",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "作品圖片主機不是核准的圖片提供者。",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "不允許作品圖片重新導向。",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE": "作品圖片超過允許的大小上限。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "作品圖片 URL 不得包含認證資訊。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY": "作品圖片 URL 不得為空。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "作品圖片 URL 必須包含主機。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID": "無效的作品圖片 URL。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "作品圖片 URL 必須使用 http 或 https。",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED": "無法合併所選的作品。",
  "error.reason.MEDIA_TITLE_NAME_EMPTY": "作品名稱不能為空。",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS": "作品代稱對應到多個作品。",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED": "此作品已達標籤上限。",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND": "找不到作品標籤。",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY": "必須提供至少一個作品欄位。",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "轉移需要目的地媒體庫與目的地根目錄。",
  "error.reason.MEDIA_VIDEO_NOT_FOUND": "在所選媒體中找不到視訊串流。",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "通知管道不能參照媒體伺服器連線。",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED": "通知管道已停用。",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "通知管道的媒體伺服器連線提供者與管道類型不符。",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED": "管道名稱不得為空。",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND": "找不到管道。",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID": "無效的管道類型。",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "通知設定必須是 JSON 物件。",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "此通知事件類型無法訂閱。",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN": "不明的通知事件類型。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "媒體伺服器連線已停用。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "找不到媒體伺服器連線。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "媒體伺服器通知提供者必須透過媒體伺服器連線指定。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "媒體伺服器通知目標必須在「媒體伺服器」中管理。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "媒體伺服器提供者無效。",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "Plex 媒體伺服器基礎 URL 無效。",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "沒有已安裝的通知外掛支援此頻道類型。",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "此通知提供者不支援所選事件之一。",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "此通知提供者不支援測試通知。",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES": "此通知提供者缺少必要的設定。",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE": "此通知提供者無法使用。",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND": "找不到訂閱。",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "通知訂閱目標為必填。",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "此目標種類需要通知目標 ID。",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID": "無效的通知目標種類。",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "提供目標 ID 時，通知目標種類為必填。",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "已不再允許免驗證的授權碼。",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "已不再允許免驗證的重新整理授權。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH": "授權碼綁定不符。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "授權碼已過期或已使用。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID": "授權碼無效。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "授權碼工作階段已失效。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE": "授權碼已失效。",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth 用戶端已停用或無法使用。",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "OAuth 用戶端顯示名稱為必填。",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "OAuth 用戶端顯示名稱不得超過 120 個字元。",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "找不到 OAuth 用戶端。",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "不明的 OAuth 用戶端。",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "code_challenge 必須是有效的 S256 base64url 值。",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "code_challenge_method 必須是 S256。",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "code_verifier 必須是 43 到 128 個 RFC 7636 非保留字元。",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "自訂 OAuth 重新導向 URI 必須是不含認證資訊的絕對 HTTPS URL。",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "OAuth 授權已撤銷或無法使用。",
  "error.reason.OAUTH_INVALID_SCOPE": "不支援要求的授權範圍。",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "有多個 Jellyfin 連線相符。請選擇一個連線。",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED": "PKCE 驗證失敗。",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID": "OAuth 重新導向 URI 必須唯一。",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "redirect_uri 不得包含片段。",
  "error.reason.OAUTH_REDIRECT_URI_INVALID": "無效的 OAuth 重新導向 URI。",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "此 OAuth 用戶端不允許這個 redirect_uri。",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "至少需要一個 OAuth 重新導向 URI。",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "重新整理權杖的用戶端不符。",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID": "重新整理權杖無效。",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED": "重新整理權杖已被重複使用。",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED": "重新整理權杖已撤銷。",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "重新整理權杖的工作階段已失效。",
  "error.reason.OAUTH_TOKEN_MALFORMED": "OAuth 權杖格式錯誤。",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS": "OAuth 使用者已不存在。",
  "error.reason.PLUGIN_ALREADY_INSTALLED": "此外掛已安裝。",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "此外掛已是所選發行的版本。",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "有多個已啟用的壓縮檔解壓縮外掛支援此格式。請在「設定 → 外掛」中停用其中一個。",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "壓縮檔外掛路徑位於允許的根目錄之外。",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "壓縮檔外掛路徑不是安全的相對路徑。",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "外掛成品必須包含至少一個摘要。",
  "error.reason.PLUGIN_ARTIFACT_NOT_COMPONENT":
    "外掛檔案不是 WebAssembly 元件。",
  "error.reason.PLUGIN_WASI_FILES_UNSUPPORTED":
    "此外掛是為某個 WASI 版本建置的，而其外掛合約無法使用該 WASI 版本的檔案功能。",
  "error.reason.PLUGIN_WASI_VERSION_UNSUPPORTED":
    "此外掛是為這個 Scryer 版本不支援的 WASI 版本建置的。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "此外掛成品不允許重新導向。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "外掛成品的重新導向未包含 Location 標頭。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "外掛成品的重新導向包含無效的 Location 標頭。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "外掛成品的重新導向包含無效的 Location URL。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "外掛成品的下載被重新導向太多次。",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED": "無法信任此外掛成品。",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "此外掛在此版本的 Scryer 上已被封鎖，因此無法測試。",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "此目標未編譯外掛 brotli 解壓縮功能。",
  "error.reason.PLUGIN_BUILT_INTO_HOST":
    "此外掛內建於 Scryer，並隨 Scryer 一起更新。",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "這是內建的外掛；上傳本機建置前，請先解除安裝任何已下載的覆寫版本。",
  "error.reason.PLUGIN_PROVIDER_NAME_TAKEN":
    "另一個外掛程式或內建使用者端已在使用此外掛程式的提供者名稱。若要使用此外掛程式，請先解除安裝另一個。",
  "error.reason.PLUGIN_UPLOAD_REPLACES_OTHER_SOURCE":
    "具有此 ID 的外掛程式是從目錄或存放庫安裝的。上傳的檔案會取代它，並接管其已儲存的設定。",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "無法還原此內建外掛，因為沒有可用的內建定義。",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "無法解除安裝內建外掛；請改為停用。",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "外掛目錄重新導向未包含任何成品。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "外掛目錄重新導向的 catalog_version 必須大於零。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "外掛目錄重新導向未產生可用的目錄。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "無效的外掛目錄重新導向 JSON。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "外掛目錄重新導向必須包含至少一個成品。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "外掛目錄重新導向使用了不支援的結構描述。",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "外掛目錄使用了不支援的結構描述。",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID": "無效的外掛目錄 v3 JSON。",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID": "目錄版本無效。",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "外掛目錄版本必須大於零。",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "外掛在準備其執行環境時已變更。",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID": "下載用戶端設定無效。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "社群目錄來源的核准層級必須是 verified_community。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "社群目錄來源必須恰好發布一個外掛。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "社群目錄來源發布了與其核准外掛不同的外掛。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "社群目錄來源的簽署者儲存庫與其核准的儲存庫不符。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "社群目錄來源的原始碼儲存庫與其核准的儲存庫不符。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "社群目錄來源的支援層級與其核准的層級不符。",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "社群目錄來源不得發布規則包。",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "外掛目錄多次列出同一個社群來源 ID。",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "社群目錄來源不得發布巢狀的社群來源。",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "社群來源的支援層級必須是 verified_community。",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "元件描述元與其保存的中繼資料不同。",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "已初始化的元件描述元與內嵌的中繼資料不同。",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "元件取代變更了外掛身分。",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "外掛升級被已安裝的元件封鎖。",
  "error.reason.PLUGIN_HELD_PAYLOAD_NOT_IMPORTED":
    "外掛宣告了由 Scryer 保存的資料，但其元件未匯入用於存取這些資料的介面。",
  "error.reason.PLUGIN_HELD_PAYLOAD_NOT_DECLARED":
    "外掛的元件匯入了用於存取 Scryer 所保存資料的介面，但其描述未宣告這些資料。",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "解壓縮後的內容超過大小上限。",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "解壓縮大小上限超過此平台的最大緩衝區大小。",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "下載的外掛描述元 ID 與登錄 ID 不符。",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED": "缺少摘要演算法。",
  "error.reason.PLUGIN_DIGEST_MISMATCH": "外掛成品的 blake3 摘要不符。",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID": "摘要字串無效。",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID": "摘要值必須是十六進位。",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED": "缺少摘要值。",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "外掛成品未包含 blake3 摘要。",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "下載的外掛類型與登錄預期的不符。",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "下載的外掛提供者類型與登錄預期的不符。",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "下載的外掛 SDK 版本與所選發行不符。",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "下載的外掛版本與所選發行不符。",
  "error.reason.PLUGIN_FIELD_REQUIRED": "某個必填欄位是空的。",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED": "缺少 GitHub 擁有者。",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "GitHub 儲存庫必須包含擁有者與儲存庫名稱。",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "無效的 GitHub 儲存庫 URL。",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED": "缺少 GitHub 儲存庫名稱。",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "外掛目錄多次列出同一個外掛 ID。",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "此執行個體不允許此索引器主機。",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "無效的已安裝套件版本。",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "無法取得已安裝外掛的設定描述元。",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID": "已安裝的版本無效。",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "此外掛儲存的描述元無效。",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "清單提供者只會讀取成員自己的清單，且需要該成員已連結的帳號。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "手動外掛目錄不是 UTF-8。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "手動外掛目錄來源缺少其 GitHub 儲存庫。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "手動外掛缺少其原始碼儲存庫。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "手動外掛儲存庫必須託管於 github.com。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "手動外掛儲存庫必須恰好發布一個外掛項目。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "手動外掛儲存庫沒有與 SDK 相容的發行。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "手動外掛儲存庫發布了來自其他原始碼儲存庫的外掛。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "手動外掛上傳的檔案名稱為必填。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "手動外掛上傳必須是 .wasm 或 .wasm.zst 檔案。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "手動外掛上傳的內容不是有效的 base64。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "手動外掛上傳需要明確確認風險。",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "此外掛缺少已儲存的描述元。",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "此外掛缺少已儲存的 WASM 摘要演算法。",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "此外掛缺少已儲存的 WASM 摘要值。",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "此外掛缺少已儲存的 WASM 內容。",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "外掛成品缺少可用的 blake3 摘要。",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "摘要必須使用支援的 <algorithm>:<hex> 格式。",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "無法解析索引器設定的端點。",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "所選的 Newznab 提供者設定檔無效。",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "外掛目錄中沒有此外掛。",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "此外掛已沒有與此 Scryer 版本相容的發行。",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND": "此外掛已不再安裝。",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "官方 NZBgeek 外掛無法用於從內建索引器遷移。",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "內容超過大小上限。",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "內容過大，無法驗證其解壓縮後的大小。",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "此提供者類型保留給官方程式碼使用。",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND": "找不到 Proxy 設定。",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "此下載用戶端的 Proxy 已停用。",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "外掛發行成品的大小必須大於零。",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "外掛發行成品必須包含 wasm_digests。",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "外掛發行中有重複的成品變體與編碼列。",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "外掛發行的 max_scryer_version 無效。",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "外掛發行的 min_scryer_version 無效。",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "外掛發行的 min_scryer_version 大於其 max_scryer_version。",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE": "發行必須包含至少一個成品。",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID": "外掛發行版本無效。",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "某個外掛多次列出同一個發行版本。",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "此外掛要求主機處理程序功能，而該功能僅保留給官方外掛。",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "缺少必要的外掛設定。",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "此外掛尚未安裝。",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "下載期間規則包目錄已變更。",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "規則包包含重複的規則 ID。",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES": "規則包中沒有任何規則。",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "規則包中有規則缺少必填欄位。",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "規則包與目錄 ID 及版本不符。",
  "error.reason.PLUGIN_RULE_PACK_EMPTY": "規則包有必填欄位是空的。",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "外掛目錄多次列出同一個規則包 ID。",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "某個規則包的 min_scryer_version 無效。",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND": "找不到規則包。",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "規則包沒有相容的成品。",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "規則包發行必須包含 rule_pack_digests。",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "某個規則包多次列出同一個發行版本。",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "規則包所選成品的編碼不受支援。",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "規則包使用了不支援的結構描述版本。",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "某個外掛的 sdk_constraint 無效。",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "外掛所選成品的大小與目錄列出的不同。",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "外掛所選成品過大，無法驗證。",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "外掛所選成品的編碼不受支援。",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "不明的外掛設定。",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID": "無效的外掛設定值。",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "此目標未編譯外掛簽章驗證功能。",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "外掛的簽署者儲存庫與其原始碼儲存庫不符。",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "字幕提供者設定必須是 JSON 物件。",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "字幕提供者缺少必要的主機綁定。",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "字幕輸入路徑必須指定檔案。",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE": "字幕輸入超過大小上限。",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG": "字幕輸入超過時長上限。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "字幕同步路徑必須指定檔案。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "字幕同步外掛的輸出不是一般檔案。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "字幕同步外掛的輸出超出輸出目錄。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "字幕同步外掛傳回了非預期的輸出路徑。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "字幕同步輸出超過大小上限。",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "此用戶端類型不支援測試連線。",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "此外掛類型不支援內建準備。",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "此外掛類型不支援內建還原。",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "此外掛類型不支援執行階段移除。",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "此外掛類型不支援執行階段安裝或更新。",
  "error.reason.PLUGIN_URL_INVALID": "URL 無效；必須使用 http 或 https。",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "摘要使用了不支援的演算法。",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "外掛的 WASM 成品超過 128 MiB 上限。",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "此目標未編譯外掛 zstd 壓縮功能。",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "此目標未編譯外掛 zstd 解壓縮功能。",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "此用戶端不支援成品下載。",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "無法使用快取 JPEG 編碼。",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "分類最多 255 個位元組，且不得包含控制字元。",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "不支援用戶端路由探索。",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "此分析器不支援光碟標題選取。",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND": "找不到索引器設定。",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "驗證期間索引器設定已變更；請重新載入後再試一次。",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "依代稱查詢找到多個作品。",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT": "請選取一個下載用戶端。",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "此分析器不支援結構診斷。",
  "error.reason.QUALITY_FILE_NOT_FOUND": "找不到所選的檔案。",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "檔案分數評估失敗；已保留先前的評估。",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "檔案評分輸入已變更；請再次重新整理。",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND": "找不到媒體檔案。",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND": "找不到媒體作品。",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "此分數重新整理屬於其他使用者。",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL": "分數重新整理佇列已滿。",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "分數重新整理的使用者已不存在。",
  "error.reason.QUALITY_SEASON_NOT_FOUND": "找不到所選的季。",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "請選取 1 到 1000 個檔案、季或作品。",
  "error.reason.QUALITY_TITLE_NOT_FOUND": "找不到所選的作品。",
  "error.reason.RELEASE_TOKEN_EXPIRED": "搜尋結果已過期。請重新搜尋。",
  "error.reason.RELEASE_TOKEN_INVALID": "無法驗證發行選取。請重新搜尋。",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS": "維護作業進行中。",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG 沒有傳回此電影的中繼資料。",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED": "需要作品身分。",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE": "作品 ID 必須為正數。",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "取得輪詢間隔至少必須為 1 秒。",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "取得門檻不能為負數。",
  "error.reason.SETTINGS_STALLED_TORRENT_TIMEOUT_OUT_OF_RANGE":
    "停滯種子逾時必須介於 1 到 720 小時之間。",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "取得巡查間隔至少必須為 1 秒。",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "動漫專用設定需要動漫媒體庫。",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "動漫專用設定需要動漫範圍。",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND": "找不到生命週期規則。",
  "error.reason.INTERFACE_METADATA_DATE_INVALID": "請輸入有效的中繼資料日期。",
  "error.reason.INTERFACE_METADATA_ID_INVALID": "請輸入有效的中繼資料識別碼。",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND": "找不到通知管道。",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "請選擇支援的 Proxy 協定。",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "請選擇支援的 Proxy 提供者。",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID": "請求逾時必須為正數。",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "請輸入品質設定檔識別碼。",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "請輸入品質設定檔名稱。",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "套件的最少缺少集數請輸入至少 1。",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "多季套件請輸入 0 到 100 的百分比。",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "請至少新增一個品質等級。",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "請輸入有效的品質設定檔值。",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "發行額外資料必須是 JSON 物件。",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "請同時選擇季與集。",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "影集電影搜尋不能包含季或集。",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "此搜尋需要作品，而非自由文字。請改用互動式搜尋執行自由文字搜尋。",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "請選擇要搜尋發行的作品。",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "請選擇租約期限或無限期租約，不能兩者都選。",
  "error.reason.INTERFACE_RESERVED_TAG": "請使用作品選項變更保留標籤。",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED": "還原只能在設定完成前使用。",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE": "此安裝無法使用還原。",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "繼續前請再次檢查還原套件。",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID": "上傳的還原套件無效。",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "找不到還原上傳。請再次檢查套件。",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED": "請選擇根目錄。",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "請為集或季的排除項目選擇對象。",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "請選擇已儲存的規則或未儲存的比對器，不能兩者都選。",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "請選擇已儲存的規則，或提供含動作的草稿。",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "請選擇作品或媒體庫，不能兩者都選。",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED": "請選擇要預覽的作品或媒體庫。",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "請輸入規則原始碼以預覽此比對器。",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "選擇對象時請選取作品，且不要選取媒體庫。",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "請確認執行內嵌的 Shell 指令碼。",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND": "找不到指令碼。",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "指令碼路徑必須是絕對路徑。",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED": "請輸入指令碼檔案路徑。",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "請完成此排程所需的欄位。",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "若要使用不同的觸發條件，請建立新的指令碼。",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "請選擇支援的後處理指令碼類型。",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "刪除字幕檔案前請先預覽並確認。",
  "error.reason.INTERFACE_TAG_NOT_FOUND": "找不到作品標籤。",
  "error.reason.INTERFACE_TIMESTAMP_INVALID": "請輸入有效的時間戳記。",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE": "此安裝不符合要求的升級資格。",
  "error.libraryScanAlreadyRunning": "媒體庫掃描已在執行中。",
  "error.externalImportSessionGone": "此匯入工作階段已過期。請重新連線以繼續。",
  "error.tagAlreadyExists": "已有同名的標籤。",
  "error.ruleTargetsPerson": "在規則中使用請求者欄位需要權限管理權限。",
  "error.rulePackUpToDate": "此規則包已是最新版本。",
  "error.lifecycleArmCountMismatch":
    "候選項目數量已變更。請再次檢查並確認目前的數量。",
  "error.mfaStepUpRequired": "設定驗證已過期。請輸入驗證器代碼以繼續。",
  "error.reauthenticationRequired": "請驗證您的身分以繼續。",
  "error.rateLimited": "請求過多。請稍後再試。",
  "error.authenticationRequired": "請登入以繼續。",
  "error.internal": "內部伺服器錯誤",
  "error.internalReference": "內部伺服器錯誤。參考 ID：{{id}}",
  "error.disconnected": "已中斷連線",
  "setup.restoreRefusal.maintenanceActive":
    "還原或復原已在進行中。請等待其完成。",
  "setup.restoreRefusal.interrupted": "還原在完成前被中斷。請再試一次。",
  "setup.restoreRefusal.attemptNotFound":
    "此還原嘗試已不存在。請重新開始還原。",
  "setup.restoreRefusal.recoveryRequired":
    "無法確認還原是否安全。請先檢查伺服器記錄再重試。",
  "setup.restoreRefusal.operationInvalid":
    "還原請求必須單獨傳送。請重新載入頁面後再試一次。",
  "setup.restoreRefusal.restartFailed":
    "還原已準備好，但 Scryer 無法重新啟動以套用它。「重試還原」會再次執行重新啟動而不重複暫存備份，或重新啟動 Scryer 以完成。",
  "jobs.builtin.LifecycleRuleEvaluation.name": "生命週期規則評估",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "依排程開始與結束請求租期。每條生命週期規則依自己的排程評估；立即執行會評估所有已啟用的規則，且永遠不會執行動作。",
  "jobs.builtin.MediaServerSignalSync.name": "媒體伺服器訊號同步",
  "jobs.builtin.MediaServerSignalSync.description":
    "讀取已啟用媒體伺服器連線上經驗證連結帳號的播放狀態，並儲存為正規化的觀看訊號。",
  "jobs.builtin.ListSync.name": "清單同步",
  "jobs.builtin.ListSync.description":
    "讀取到期的清單訂閱，然後依各清單設定新增、請求或記錄其作品。",
  "jobs.builtin.LocationOperation.name": "位置作業",
  "jobs.builtin.LocationOperation.description":
    "在根目錄或媒體庫之間移動作品內容與目錄位置。",
  "jobs.builtin.ExternalRuleImport.name": "外部規則匯入",
  "jobs.builtin.ExternalRuleImport.description":
    "將 Sonarr 或 Radarr 自訂格式，或 Maintainerr 規則群組，匯入為已停用的規則。",
  "jobs.builtin.DownloadImport.name": "下載匯入",
  "jobs.builtin.DownloadImport.description": "將已完成的下載匯入其媒體庫。",
  "jobs.builtin.ManualImport.name": "手動匯入",
  "jobs.builtin.ManualImport.description": "匯入在手動匯入中選擇的檔案。",
  "jobs.builtin.WantedWalk.name": "待尋巡檢",
  "jobs.builtin.WantedWalk.description": "在索引器中搜尋已到期的待尋項目。",
  "jobs.builtin.PosterOverlayReconcile.name": "海報疊加層更新",
  "jobs.builtin.PosterOverlayReconcile.description":
    "保底檢查。讓每個海報疊加層與其標題和媒體庫保持一致。",
  "jobs.builtin.MediaServerPlaybackReconcile.name": "媒體伺服器播放對帳",
  "jobs.builtin.MediaServerPlaybackReconcile.description":
    "將媒體庫中的標題和劇集與各媒體伺服器上的項目配對。",
  "jobs.builtin.TitleHydration.name": "標題中繼資料重新整理",
  "jobs.builtin.TitleHydration.description":
    "為到期需要重新整理的標題取得中繼資料。",
  "jobs.builtin.BackupRestore.name": "備份還原",
  "jobs.builtin.BackupRestore.description":
    "檢查已上傳的備份，或將其準備好，在下次重新啟動時取代此執行個體的資料。",
  "jobs.builtin.InteractiveReleaseSearch.name": "互動式搜尋",
  "jobs.builtin.InteractiveReleaseSearch.description":
    "在索引器上搜尋某個標題或輸入查詢的發行版本。",
  "jobs.builtin.ExternalImportWarmup.name": "讀取匯入來源",
  "jobs.builtin.ExternalImportWarmup.description":
    "在匯入前從 Sonarr、Radarr 或 Prowlarr 讀取標題和設定。",
  "jobs.builtin.Transcode.name": "轉碼",
  "jobs.builtin.Transcode.description": "使用轉碼設定檔重新編碼一個媒體檔案。",
  "jobs.builtin.CustomJob.name": "自訂工作",
  "jobs.builtin.CustomJob.description": "依其自身排程執行使用者定義的指令碼。",
  "jobs.builtinText.Manual_only": "僅限手動",
  "jobs.builtinText.Daily_at_configured_local_time": "每天於設定的本機時間",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "動態探索評估，每日保底執行",
  "jobs.scheduleText.intervalInWindow":
    "{{interval}}，主機本機時間 {{start}}–{{end}}",
  "jobs.builtinText.Re_evaluated_during_RSS_sync": "於 RSS 同步期間重新評估",
  "jobs.scheduleText.indexerPaced":
    "由排程器依索引器調節（目標 {{minutes}} 分鐘）",
  "jobs.builtinText.Based_on_subtitle_settings_interval": "依字幕設定的間隔",
  "jobs.scheduleText.overlaySettings":
    "依疊加層同步設定，主機本機時間 {{start}}–{{end}}",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "編碼待處理的圖片。「立即執行」會略過夜間時段限制。正在等待待處理的圖片。",
  "providerConfig.Known_provider": "已知提供者",
  "providerConfig.Base_URL": "基礎 URL",
  "providerConfig.API_Key": "API 金鑰",
  "providerConfig.API_key": "API 金鑰",
  "providerConfig.API_Path": "API 路徑",
  "providerConfig.API_path": "API 路徑",
  "providerConfig.Host": "主機",
  "providerConfig.Hostname": "主機名稱",
  "providerConfig.Port": "連接埠",
  "providerConfig.Username": "使用者名稱",
  "providerConfig.Password": "密碼",
  "providerConfig.Category": "分類",
  "providerConfig.Categories": "分類",
  "providerConfig.Tags": "標籤",
  "providerConfig.Priority": "優先順序",
  "providerConfig.Default": "預設",
  "providerConfig.Custom": "自訂",
  "providerConfig.None": "無",
  "providerConfig.Timeout": "逾時",
  "providerConfig.Request_timeout": "請求逾時",
  "providerConfig.Use_SSL": "使用 SSL",
  "providerConfig.Verify_SSL": "驗證 SSL",
  "providerConfig.Verify_SSL_certificate": "驗證 SSL 憑證",
  "providerConfig.URL_Base": "URL 基礎路徑",
  "providerConfig.URL_base": "URL 基礎路徑",
  "providerConfig.URL_Path": "URL 路徑",
  "providerConfig.Download_directory": "下載目錄",
  "providerConfig.Completed_directory": "完成目錄",
  "providerConfig.Polling_interval": "輪詢間隔",
  "providerConfig.Rate_limit": "速率限制",
  "providerConfig.Search_limit": "搜尋上限",
  "providerConfig.Page_size": "每頁大小",
  "providerConfig.Proxy": "Proxy",
  "providerConfig.Enable_RSS": "啟用 RSS",
  "providerConfig.Enable_search": "啟用搜尋",
  "providerConfig.Seed_ratio": "做種比率",
  "providerConfig.Seed_time": "做種時間",
  "providerConfig.Minimum_seeders": "最少做種者",
  "providerConfig.about": "關於 {{label}}",
  "providerConfig.browse": "瀏覽 {{label}}",
  "providerConfig.select": "選取 {{label}}",
  "jobs.artworkWindow":
    "每天主機本機時間 {{start}}–{{end}}；主機目前時間 {{clock}}",
  "uiAttr.Replace_download": "取代下載",
  "uiAttr.Keep_current": "保留目前項目",
  "uiAttr.Revoke_key": "撤銷金鑰",
  "uiAttr.Cancel": "取消",
  "uiAttr.All": "全部",
  "uiAttr.Global": "全域",
  "uiAttr.Apply_update": "套用更新",
  "uiAttr.Uninstall": "解除安裝",
  "uiAttr.Back": "返回",
  "permissions.MANAGE_USERS": "管理使用者",
  "permissions.MANAGE_PERMISSIONS": "管理權限",
  "permissions.MANAGE_SYSTEM_SETTINGS": "管理系統設定",
  "permissions.MANAGE_CATALOG_SETTINGS": "管理目錄設定",
  "permissions.MANAGE_LISTS": "管理清單",
  "permissions.VIEW": "檢視",
  "permissions.MANAGE_TITLES": "管理作品",
  "permissions.RESOLVE_IMPORTS": "處理匯入",
  "permissions.MANAGE_LIBRARY": "管理媒體庫",
  "permissions.REQUEST": "請求",
  "permissions.AUTO_APPROVE_REQUESTS": "自動核准請求",
  "permissions.MANAGE_SUBTITLES": "管理字幕",
  "permissions.selectAll": "全選",
  "permissions.unselectAll": "取消全選",
  "permissions.includedBy": "已包含在「{{permission}}」中",
  "permissions.facet.MOVIE": "電影",
  "permissions.facet.SERIES": "影集",
  "permissions.facet.ANIME": "動漫",
  "apiKeys.ui.Revoked": "已撤銷",
  "apiKeys.ui.Expired": "已過期",
  "apiKeys.ui.Policy_disabled": "已由政策停用",
  "apiKeys.ui.Active": "有效",
  "apiKeys.ui.Enter_a_name_for_this_API_key": "請為此 API 金鑰輸入名稱。",
  "apiKeys.ui.API_key_copied": "已複製 API 金鑰",
  "apiKeys.ui.Copy_API_key": "複製 API 金鑰",
  "apiKeys.ui.30_days": "30 天",
  "apiKeys.ui.90_days": "90 天",
  "apiKeys.ui.1_year": "1 年",
  "apiKeys.ui.Never": "永不",
  "apiKeys.ui.Creating": "正在建立…",
  "apiKeys.ui.Create_API_key": "建立 API 金鑰",
  "apiKeys.ui.Revoking": "正在撤銷…",
  "apiKeys.ui.Revoke": "撤銷",
  "jobs.artworkWait.nightly":
    "編碼待處理的圖片。「立即執行」會略過夜間時段限制。正在等待夜間時段。",
  "jobs.artworkWait.scan":
    "編碼待處理的圖片。「立即執行」會略過夜間時段限制。正在等待媒體庫掃描。",
  "jobs.artworkWait.retry":
    "編碼待處理的圖片。「立即執行」會略過夜間時段限制。工作發生錯誤後，正在等待一分鐘以重試。",
  "jobs.artworkWait.repeatedErrors":
    "編碼待處理的圖片。「立即執行」會略過夜間時段限制。工作多次發生錯誤後，正在等待下一個時段或新的圖片。",
  "auth.mfaVerify": "驗證",
  "auth.mfaVerifying": "正在驗證",
  "oauth.authorizeClient": "授權 {{name}}",
  "oauth.authorizeIntegration": "授權整合",
  "oauth.authorize": "授權",
  "oauth.authorizeAsAnonymous": "以匿名身分授權",
  "oauth.ui.ready": "就緒",
  "oauth.ui.exactCallback": "完整回呼：{{url}}",
  "oauth.ui.editApplication": "編輯 {{name}}",
  "apiKeys.ui.Action": "動作",
  "apiKeys.ui.Managed": "受管理",
  "apiKeys.ui.Actor": "執行者",
  "apiKeys.ui.Created": "建立時間",
  "apiKeys.ui.Last_used": "上次使用",
  "apiKeys.ui.revokeDescription":
    "「{{label}}」將立即停止運作。此動作無法復原。",
  "routeError.serverStatusText":
    "伺服器傳回錯誤（{{status}} {{statusText}}）。",
  "routeError.technicalDetails": "技術詳細資料",
  "routeError.retry": "重試",
  "mediaFile.bitDepthValue": "{{depth}} 位元",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "已暫緩：自上次讀取最愛以來，媒體伺服器上有帳號將此項目，或所檢查集數的影集或季，標為最愛。",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "已暫緩：動作執行前，規則已停用、改為試執行或解除啟用，或其安全閘門已關閉。",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "未執行：動作前重新檢查時，作品已不再符合規則。",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "已暫緩：動作前重新檢查時，規則無法做出決定。下次執行時會再檢查。",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "已暫緩：此作品正在抓取、下載或匯入。",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "已暫緩：Scryer 無法確定此作品是否正在抓取、下載或匯入。",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "已暫緩：儲存空間清理正在刪除檔案。動作會等待其完成。",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "已暫緩：此動作無法用於此對象，例如對一季或一集執行整部作品的動作。",
  "settings.lifecycleExecutionReason.titleMissing":
    "此作品已不在媒體庫中，因此未執行任何動作。",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "已暫緩：此作品的檔案正在移動或重新命名。完成後才會執行動作。",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "由先前一次已用完動作步驟的執行暫緩。現在的執行已沒有此限制；動作會在下次執行時進行。",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "已暫緩：本次執行中刪除多次失敗，其餘刪除會等到下次執行。",
  "settings.lifecycleExecutionReason.actionSucceeded": "動作已完成。",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "無需變更：作品已是動作會使其成為的狀態。",
  "settings.lifecycleExecutionReason.retryPending":
    "動作因可能暫時的原因失敗，將會重試。",
  "settings.lifecycleExecutionReason.actionFailed":
    "動作失敗且不會重試。錯誤記錄在動作歷史中。",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "動作在完成前中斷，例如 Scryer 重新啟動時。它已釋出以便再次執行。",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "已暫緩：部分檔案無法對應到此季或此集的集數，因此刪除並不安全。",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "已暫緩：此規則設定的品質設定檔已不再對應唯一一個設定檔。它已被重新命名或移除，或有兩個設定檔同名。",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "已暫緩：為此對象決定的動作無法一起執行，例如加入又移除同一個標籤。",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "已暫緩：動作前重新檢查時，規則決定了不同的動作。下次評估會取代此候選項目。",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "已暫緩：此候選項目帶有規則目前原始碼已不再宣告的動作，因此永遠不會執行。",
  "settings.lifecycleRuleMaxTitlesPerRun": "每次執行的作品數",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "此規則在一次執行中最多處理的作品數。會刪除檔案或作品的規則必須設定此上限。",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "不限制",
  "settings.lifecycleRuleLoadRefused": "此規則以目前儲存的形式無法執行。",
  "settings.lifecycleSequenceStepMonitor": "監控",
  "settings.lifecycleSequenceStepFetchSubtitles": "取得字幕",
  "settings.lifecycleSequenceStepMoveToLibrary": "移至媒體庫",
  "settings.lifecycleSequenceStepMoveToRoot": "移至根資料夾",
  "settings.notificationEvent.lifecycleRuleNotified": "生命週期規則通知",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "已暫緩：此規則寫入的標籤已不在「設定 › 標籤」中定義。",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "已暫緩：另一條規則會加入此規則移除的標籤，或移除此規則加入的標籤。",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "已暫緩：另一條規則最近對此作品的監控做了相反的變更。",
  "settings.lifecycleExecutionReason.actionsConflict":
    "已暫緩：規則決定的動作無法一起執行，因此未套用任何變更。",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "已暫緩：此移動指定的媒體庫已無法對應到唯一一個媒體庫。",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "已暫緩：此移動指定的媒體庫存放的是另一種作品。",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "已暫緩：此移動指定的根資料夾不屬於作品的媒體庫。",
  "settings.lifecycleExecutionReason.moveRefused":
    "已暫緩：移動遭拒，或其計畫已過時。檔案保留在原處，移動會重試。",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "未執行：做出決定時針對的品質設定檔已不再屬於該作品。它已被移除或關閉。",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "無法為新增的品質設定檔刪除一季或一集的檔案。只能刪除該設定檔中整部作品的檔案。",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "移動計畫在開始前已變更。下一輪會重新規劃。",
  "settings.lifecycleExecutionCause.blockedItems":
    "部分檔案需要做出決定後才能移動。",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "目的地沒有足夠空間容納這些檔案。",
  "error.ruleActionRequired":
    "請至少定義一個動作，例如 unmonitor、delete_files 或 add_tags，讓此規則能有所作為。",
  "error.ruleActionHeadFunction": "動作不能寫成函式，請改寫成規則。",
  "error.ruleMixesReportAndRequestHeads":
    "一條規則只能決定媒體請求或不良檔案回報，不能兩者兼具。請將回報規則頭（mark_bad、reject_report）移到獨立的規則中。",
  "error.ruleForeignDataReference":
    "此規則讀取了自身套件以外的 data，請改用 input。",
  "error.ruleWithTargetNotAllowed":
    '此規則不能以 "with" 取代 {{path}}。其決定必須基於 Scryer 實際觀察到的內容。',
  "error.ruleHeadDefinedAsFunction":
    "{{path}} 對 Scryer 有特定意義，不能寫成函式。請改寫為規則。",
  "error.ruleQualityProfileUnknown":
    "沒有品質設定檔使用此名稱，因此規則無法套用。",
  "error.ruleQualityProfileAmbiguous":
    "有多個品質設定檔使用此名稱。請重新命名其中一個，讓規則只指向單一設定檔。",
  "error.ruleAddedQualityProfileUnknown":
    "此規則適用的媒體庫都沒有新增使用此名稱的品質設定檔，因此規則無法將其關閉。",
  "error.ruleAddedQualityProfileAmbiguous":
    "此規則適用的某個媒體庫新增了多個使用此名稱的品質設定檔。請重新命名其中一個，使規則只指向一個設定檔。",
  "error.ruleMonitorUnsupported": "此規則適用的媒體庫都不接受這種監看類型。",
  "error.ruleAudioLanguageUnknown": "Scryer 不認得此音訊語言。",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "請設定每次執行的作品數。此規則的以下動作需要它：{{actions}}。",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "規則未定義任何動作，因此永遠不會有作為。",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "此移動指定的媒體庫存放的作品種類與規則的媒體庫不同。",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND": "此移動指定的媒體庫不存在。",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "此移動指定的根資料夾不是已設定的媒體庫根目錄。",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "規則對此對象既未給出決定，也未回報錯誤。",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "此規則設定的品質設定檔不存在。",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "每次執行的作品數至少須為 1。",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "請設定每次執行的作品數：此規則可以刪除。",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "另一次儲存已先變更此規則。未儲存任何內容；請重新載入規則後再試。",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "此規則儲存於規則宣告自身動作之前，因此永遠不會執行。請取代其原始碼以再次執行。",
  "settings.refLifecycleFactsWatchedByAnyone":
    "已連線媒體伺服器上的任何帳號是否播放過該項目,無論是否連結 Scryer;不指明具體是誰",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "已連線媒體伺服器上的任何帳號最後一次播放該項目的時間",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "當已啟用媒體伺服器上的任何帳號播放過它時為 true,無論該帳號是否連結到 Scryer 使用者;對於季和影集,任何已播出的單集都算。在過去 48 小時內的同步讀取每個已啟用連線上的所有帳號之前,以原因 audience_not_read 視為未知;觀看事實未知時,以一般原因視為未知。",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "任何帳號最近一次播放的 RFC3339 時間戳記;無人播放時以原因 never_watched 缺失,播放沒有記錄時間時以原因 play_time_missing(季和影集為 episode_play_time_missing)未知,尚未讀取所有帳號時以 audience_not_read 未知",
  "settings.lifecyclePreviewFacts": "規則讀取的事實",
  "uiText.tables": "資料表",
  "uiText.table": "資料表",
  "uiText.rows": "列",
  "uiText.restoreWarnings": "還原警告",
  "uiText.libraryTitle": "媒體庫作品",
  "uiText.sizeGiBOptional": "大小（GiB，選填）",
  "uiText.inputsChangedResultIsStale": "輸入已變更；結果已過時。",
  "uiText.incompleteScoringPreview": "評分預覽不完整",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "此結果包含評估錯誤，因此無法判斷是否允許下載。",
  "uiText.profile": "設定檔：",
  "uiText.context": "情境：",
  "uiText.tags": "標籤：",
  "uiText.evaluationErrors": "評估錯誤",
  "uiText.createAnIntegrationAPIKeyInWeaver": "在 Weaver 中建立整合 API 金鑰：",
  "uiText.openWeaverSecuritySettings": "開啟 Weaver 安全性設定",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "請完成上方的 Weaver URL 以產生連結。",
  "settings.weaverLinkTitle": "與 Weaver 的連線",
  "settings.weaverLinkConnect": "連線至 Weaver",
  "settings.weaverLinkConnectAgain": "重新連線",
  "settings.weaverLinkDisconnect": "中斷連線",
  "settings.weaverLinkLinkedAt": "已於 {{date}} 連線",
  "settings.weaverLinkScopeRead": "唯讀",
  "settings.weaverLinkScopeControl": "管理下載",
  "settings.weaverLinkScopeAdmin": "完整存取權",
  "settings.weaverLinkSaveFirst": "連線前請先儲存用戶端。",
  "settings.weaverLinkConnected": "已連線至 Weaver。",
  "settings.weaverLinkDisconnected": "已中斷與 Weaver 的連線。",
  "settings.downloadClientWeaverBrowserUrl": "瀏覽器中的 Weaver 位址",
  "settings.downloadClientWeaverBrowserUrlHelp":
    "如果您的瀏覽器存取 Weaver 的位址與 Scryer 不同，請在此設定。留空則使用上方的位址。",
  "uiText.discoveringProwlarrIndexers": "正在探索 Prowlarr 索引器…",
  "uiText.sponsor": "贊助",
  "uiText.social": "社群",
  "uiText.kbps": "kbps",
  "uiText.forced": "[強制]",
  "uiText.default": "[預設]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "將檔案比對到集數或系列電影：",
  "uiText.openDownloadClientsSettings": "開啟下載用戶端設定",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "此下載包含壓縮檔。請先解壓縮再對應媒體檔案。",
  "uiText.extractArchivesPreview": "解壓縮並預覽",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "此下載中的影片檔案沒有可辨識的副檔名。",
  "uiText.queueing": "正在加入佇列...",
  "uiText.more": "更多",
  "uiText.noSubs": "無字幕",
  "uiText.mON": "監控",
  "uiText.oAuthApplications": "OAuth 應用程式",
  "uiText.jellyfinPluginOAuth": "Jellyfin 外掛 OAuth",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "為 Jellyfin 外掛建立獨立的 OAuth 用戶端。這不需要 Jellyfin 媒體伺服器連線或帳號連結。",
  "uiText.oAuthClient": "OAuth 用戶端：",
  "uiText.automaticAccountLinking": "自動帳號連結：",
  "uiText.accountLinkingCannotUseThisPublicURL": "帳號連結無法使用此公開 URL：",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "外掛仍可登入；在修正此問題前，它只會授予媒體庫存取權。",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "有多個 OAuth 用戶端註冊為 Jellyfin 外掛。在外掛登入前請只保留一個，刪除其餘的。",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "此用戶端沒有註冊回呼 URL。請編輯它以新增外掛回呼。",
  "uiText.publicJellyfinBaseURL": "公開的 Jellyfin 基礎 URL",
  "uiText.createJellyfinPluginClient": "建立 Jellyfin 外掛用戶端",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Jellyfin 外掛 OAuth 用戶端核對待處理",
  "uiText.retryClientList": "重試用戶端清單",
  "uiText.managedApplications": "受管理的應用程式",
  "uiText.managedByScryer": "由 Scryer 管理",
  "uiText.customApplications": "自訂應用程式",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "未註冊任何自訂 OAuth 應用程式。",
  "uiText.displayName": "顯示名稱",
  "uiText.hTTPSCallbackURLs": "HTTPS 回呼 URL",
  "uiText.oneExactHTTPSURLPerLine": "每行一個完整的 HTTPS URL。",
  "uiText.multiFactorAuthentication": "多重要素驗證",
  "uiText.local": "· 本機",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "選取的 Emby Connect 使用者必須是本機管理員才能進行設定。",
  "uiText.embyConnectUsernameOrEmail": "Emby Connect 使用者名稱或電子郵件",
  "uiText.embyServer": "Emby 伺服器",
  "uiText.remote": "· 遠端",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "允許使用者透過 Emby Connect 登入",
  "uiText.testConnect": "測試 Connect",
  "uiText.defaultPermissions": "預設權限",
  "uiText.allowed": "允許",
  "uiText.denied": "拒絕",
  "uiText.aPIKeys": "API 金鑰",
  "uiText.copyThisKeyNow": "請立即複製此金鑰",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "為了您的安全，Scryer 不會再次顯示它。",
  "uiText.copyKey": "複製金鑰",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "目前的安全性政策已停用 API 金鑰建立。",
  "uiText.loadingAPIKeys": "正在載入 API 金鑰…",
  "uiText.noAPIKeysYet": "尚無 API 金鑰。",
  "uiText.expires": "到期",
  "uiText.sponsorButton": "贊助按鈕",
  "uiText.showTheSponsorLinkInTheNavigationFooter": "在導覽頁尾顯示贊助連結。",
  "uiText.connectedApps": "已連結的應用程式",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "獲授權以您的身分存取 Scryer 的 OAuth 整合。",
  "uiText.noConnectedApps": "沒有已連結的應用程式。",
  "uiText.authorized": "授權時間：",
  "uiText.lastUsed": "上次使用：",
  "uiText.revoke": "撤銷",
  "uiText.linkEmbyAccount": "連結 Emby 帳號",
  "uiText.verifyAccountSecurity": "驗證帳號安全性",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "管理通行金鑰、TOTP 或復原代碼前，請先驗證目前的一項驗證要素。",
  "uiText.tOTPOrRecoveryCode": "TOTP 或復原代碼",
  "uiText.verifyPassword": "驗證密碼",
  "uiText.verifyWithPasskey": "以通行金鑰驗證",
  "uiText.verifyCode": "驗證代碼",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "此帳號沒有可用的重新驗證要素。請登出後重新登入，再重試帳號安全性變更。",
  "uiText.managedByThePackAuthor": "由規則包作者管理。",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "若要通知媒體伺服器（例如 Jellyfin），請先建立",
  "uiText.mediaServerConnection": "媒體伺服器連線",
  "uiText.enterDetailsManually": "手動輸入詳細資料",
  "uiText.bundle": "套件",
  "uiText.filesystem": "檔案系統",
  "uiText.serviceHealth": "服務健康狀態",
  "uiText.datastore": "資料存放區",
  "uiText.migration": "移轉",
  "uiText.indexerStatsLast24h": "索引器統計（過去 24 小時）",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "計數涵蓋 Scryer 傳送的請求。Prowlarr 子項計數不包含 Prowlarr 內部發出的請求。",
  "uiText.lastQuery": "上次查詢：",
  "uiText.observedCallsToday": "今日觀察到的呼叫：",
  "uiText.since": "(自",
  "uiText.observedSince": "觀察起始",
  "uiText.searchRuns": "搜尋執行：",
  "uiText.failed": "失敗)",
  "uiText.providerAPIUsage": "提供者 API 用量：",
  "uiText.providerGrabUsage": "提供者抓取用量：",
  "uiText.noIndexerActivityInTheLast24Hours": "過去 24 小時沒有索引器活動。",
  "uiText.eventsLoaded": "個事件已載入",
  "uiText.movie": "電影",
  "uiText.wantedItem": "待尋項目",
  "uiText.confirmItSYou": "確認是您本人",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "完成一項已註冊的驗證要素以完成登入。",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead": "改用驗證器或復原代碼",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "無法使用通行金鑰？請聯絡管理員以復原您的帳號。",
  "uiText.backToSignIn": "返回登入",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "使用通行金鑰或驗證器應用程式保護您的帳號。",
  "uiText.createAPasskey": "建立通行金鑰",
  "uiText.useAnAuthenticatorAppInstead": "改用驗證器應用程式",
  "uiText.keepMeSignedIn": "保持登入",
  "uiText.signInWithEmby": "以 Emby 登入",
  "uiText.completingAuthorization": "正在完成授權…",
  "uiText.scopes": "範圍",
  "uiText.libraryAccess": "媒體庫存取權",
  "uiText.jellyfinAccountLinking": "Jellyfin 帳號連結",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "未授予帳號連結：沒有符合條件的 Jellyfin 連線。",
  "uiText.retryValidation": "重試驗證",
  "uiText.deny": "拒絕",
  "uiText.isReadyToApply": "已可套用。",
  "uiText.installedRulePacks": "已安裝的規則包",
  "uiText.pack": "規則包",
  "uiText.lastUpdated": "上次更新",
  "uiText.autoUpdate": "自動更新",
  "uiText.available": "可用",
  "uiText.updateFailed": "更新失敗",
  "uiText.check": "檢查",
  "uiText.removedUpstream": "已從上游移除",
  "uiText.serviceIsRestarting": "服務正在重新啟動…",
  "uiText.noArt": "無圖片",
  "uiText.loadingView": "正在載入檢視…",
  "uiText.loadingLibrary": "正在載入媒體庫...",
  "uiText.checkingYourTitlesAndLibrarySetup": "正在檢查您的作品與媒體庫設定。",
  "uiText.currentDownload": "目前下載：",
  "uiText.state": "狀態：",
  "uiText.pageNotFound": "找不到頁面",
  "uiText.thePageYouRequestedDoesNotExist": "您要求的頁面不存在。",
  "uiText.goToHome": "前往首頁",
  "uiText.liveServiceOutput": "即時服務輸出",
  "uiText.buffered": "已緩衝",
  "uiText.line": "行",
  "uiText.streamLive": "即時",
  "uiText.streamDisconnected": "已中斷連線",
  "uiText.liveTailNotice":
    "即時模式正在顯示 {{buffered}} 筆已緩衝記錄中的最新 {{shown}} 行。暫停或篩選即可查看更多歷史記錄。",
  "uiText.shown": "已顯示 ·",
  "uiText.matching": "符合",
  "uiText.noLogsAvailableYet": "尚無可用的記錄。",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "此舊版文字記錄行沒有 JSON 事件內容。",
  "uiText.aPIExplorerIsUnavailable": "無法使用 API 瀏覽器。",
  "uiText.home": "首頁",
  "uiText.managedTRaSHGuides": "受管理的 TRaSH Guides",
  "uiText.scoreOnlyLocalePackFor": "僅評分的語系規則包，適用於",
  "routeError.notFoundDetail": "您要找的頁面不存在或已被移動。",
  "routeError.requestFailed": "請求失敗",
  "routeError.serverStatus": "伺服器傳回錯誤（{{status}}）。",
  "routeError.somethingWrong": "發生錯誤",
  "routeError.unexpected": "未預期的錯誤",
  "routeError.unknownDetail": "載入此頁面時發生不明錯誤。",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "僅為評分預覽。這不會儲存此規則、允許下載或建立紀錄。",
  "rules.previewDraftSafety":
    "僅為評分預覽。這不會儲存此草稿、允許下載或建立紀錄。",
  "uiAttr.18_and_over": "18 歲以上",
  "uiAttr.My_Indexer": "我的索引器",
  "uiAttr.Select_provider": "選取提供者",
  "uiAttr.My_Download_Client": "我的下載用戶端",
  "uiAttr.Social_links": "社群連結",
  "uiAttr.Cancel_import": "取消匯入",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "這會停止佇列中或進行中的匯入。來源檔案會保留，只會移除暫時的匯入輸出。",
  "uiAttr.Calendar_monitoring_filter": "行事曆監控篩選",
  "uiAttr.Calendar_media_types": "行事曆媒體類型",
  "uiAttr.Refresh_requests": "重新整理請求",
  "uiAttr.Request_filters": "請求篩選條件",
  "uiAttr.Level": "層級",
  "uiAttr.Filter_log_text": "篩選記錄文字...",
  "uiAttr.App": "應用程式",
  "uiAttr.Replace_in_progress_download": "要取代進行中的下載嗎？",
  "uiAttr.API_explorer": "API 瀏覽器",
  "uiAttr.Search_movies_shows_and_anime": "搜尋電影、節目與動漫",
  "uiAttr.Library_title": "媒體庫作品",
  "uiAttr.Episode": "集",
  "uiAttr.Unknown": "不明",
  "uiAttr.New_API_key": "新增 API 金鑰",
  "uiAttr.e_g_Home_automation": "例如：智慧家庭",
  "uiAttr.Expires": "到期",
  "uiAttr.Revoke_API_key": "要撤銷 API 金鑰嗎？",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL": "複製 Jellyfin 外掛回呼 URL",
  "uiAttr.Example_integration": "範例整合",
  "uiAttr.Enabled": "已啟用",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "停用會立即撤銷此應用程式所有現有的授權與權杖。",
  "uiAttr.Delete_OAuth_application": "要刪除 OAuth 應用程式嗎？",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "刪除此應用程式會立即撤銷其現有的 OAuth 授權與權杖。此動作無法復原。",
  "uiAttr.Copy_OAuth_client_ID": "複製 OAuth 用戶端 ID",
  "uiAttr.Current_password": "目前的密碼",
  "uiAttr.TOTP_or_recovery_code": "TOTP 或復原代碼",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "僅限具系統設定權限的使用者使用 API 金鑰",
  "uiAttr.Require_MFA_for_Emby_login": "Emby 登入需要 MFA",
  "uiAttr.Show_Sponsor_button": "顯示贊助按鈕",
  "uiAttr.Permissions": "權限",
  "uiAttr.Block_releases_over_100_GiB": "封鎖超過 100 GiB 的發行",
  "uiAttr.My_Webhook": "我的 Webhook",
  "uiAttr.Installed_rule_packs": "已安裝的規則包",
  "uiAttr.Apply_rule_pack_update": "套用規則包更新",
  "uiAttr.Uninstall_rule_pack": "解除安裝規則包",
  "uiAttr.Select_a_server": "選取伺服器",
  "uiAttr.Preparing_authorization": "正在準備授權",
  "uiAttr.Granted_scopes": "已授予的範圍",
  "uiAttr.Authenticator_or_recovery_code": "驗證器或復原代碼",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "請輸入驗證器應用程式中的代碼或復原代碼。",
  "catalog.summary.movie": "{{formattedCount}} 個作品",
  "catalog.summary.movies": "{{formattedCount}} 個作品",
  "catalog.summary.series": "{{formattedCount}} 部影集",
  "catalog.summary.anime": "{{formattedCount}} 部動漫",
  "setup.sourceImportProgress": "正在匯入來源",
  "setup.sourceImportInvalidRequest":
    "所選來源無法使用。請重新整理來源偵測後再選取。",
  "setup.sourceImportSelectionChanged":
    "已提交的來源選取無法變更。請在摘要中重試失敗的來源。",
  "setup.sourceImportNotOwned": "此來源匯入不適用於您的帳戶。",
  "setup.sourceImportQueueFull": "來源匯入容量已滿。請在其他匯入完成後重試。",
  "setup.sourceImportActive": "此來源匯入仍在進行中。",
  "setup.sourceImportNotRetryable": "只有失敗或中斷的來源才能重試或略過。",
  "setup.sourceImportUnresolved": "完成設定前，請重試或明確略過未解決的來源。",
  "setup.sourceImportCredentialRequired": "繼續之前請輸入來源憑證。",
  "setup.sourceImportConfigConflict": "保留的設定已變更。重試前請檢查該來源。",
  "setup.sourceImportSourceNotReady": "繼續之前請等待來源偵測完成。",
  "setup.sourceImportResume": "重新連線至進度",
  "setup.sourceImportLoading": "正在載入來源匯入進度",
  "setup.sourceImportCredential": "{{name}} 的更正憑證",
  "setup.sourceImportRetry": "重試失敗的來源",
  "setup.sourceImportSkip": "略過此來源",
  "setup.sourceImportItemFailed": "請檢查連線與憑證，然後重試或略過。",
  "setup.sourceImportState.queued": "排隊中",
  "setup.sourceImportState.installing": "正在安裝提供者",
  "setup.sourceImportState.checking": "正在檢查連線",
  "setup.sourceImportState.saving": "正在儲存設定",
  "setup.sourceImportState.succeeded": "已匯入",
  "setup.sourceImportState.failed": "失敗",
  "setup.sourceImportState.interrupted": "已中斷",
  "setup.sourceImportState.skipped": "已略過",
  "qualityProfile.decisionOrder": "判定順序",
  "qualityProfile.decisionOrderInfo":
    "當兩個發佈都符合此設定檔時，Scryer 會由上而下檢查這些步驟。第一個能區分它們的步驟做出決定。評分一律最後決定。",
  "qualityProfile.decisionGateQualityTier": "品質等級",
  "qualityProfile.decisionGateQualityTierDescription":
    "在此設定檔的品質偏好中排名較高之等級的發佈勝出。",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "在同一等級與同一發佈群組內，較新的 PROPER 或 REPACK 勝出。",
  "qualityProfile.decisionGatePreferredLanguage": "偏好語言",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "音訊在媒體庫偏好音訊語言中排名較高的發佈勝出。",
  "qualityProfile.decisionGateOptionalLanguages": "選用語言",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "包含較多媒體庫選用音訊語言的發佈勝出。",
  "qualityProfile.decisionGateUnknown": "無法辨識的步驟（{{value}}）",
  "qualityProfile.decisionGateUnknownDescription":
    "此版本的網頁應用程式無法辨識這個步驟，它會保留在原位。",
  "qualityProfile.decisionGateScore": "評分",
  "qualityProfile.decisionGateScoreDescription":
    "評分較高者勝出。評分一律是最後一個步驟。",
  "qualityProfile.decisionScoreLocked": "一律最後",
  "qualityProfile.decisionStepRemove": "從判定順序移除 {{value}}",
  "qualityProfile.decisionStepAdd": "將 {{value}} 加入判定順序",
  "qualityProfile.decisionAvailableSteps": "未使用的步驟",
  "qualityProfile.decisionAllStepsInUse": "所有步驟皆已使用。",
  "qualityProfile.decisionWarningTierAbsent":
    "沒有品質等級步驟時，較低等級的發佈可能取代較高等級的檔案，且截止等級不適用。只有截止評分會停止尋找升級；若也沒有截止評分，設定檔在有檔案後即視為滿足。",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "語言步驟位於品質等級之前，因此偏好語言的較低等級發佈可能取代較高等級的檔案。",
  "qualityProfile.decisionNoteRevisionAbsent":
    "沒有 PROPER/REPACK 步驟時，PROPER 與 REPACK 發佈不會自動獲得優先。評分規則仍可為其加分。",
  "qualityProfile.decisionNoteLanguageGates":
    "只有在媒體庫設定了偏好或選用音訊語言時，語言步驟才會生效。",
  "qualityProfile.cutoffTierNotApplicable":
    "判定順序中沒有品質等級步驟時不適用。",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "在品質設定檔的判定順序中，每個步驟只能出現一次。",
  "qualityProfile.decidedBy": "決定步驟：{{step}}",
  "qualityProfile.cutoffScore": "截止評分",
  "qualityProfile.cutoffScoreInfo":
    "磁碟上的檔案達到此評分後，設定檔便停止尋找升級。留空表示不使用截止評分。",
  "qualityProfile.cutoffScorePlaceholder": "無截止評分",
  "qualityProfile.decisionStepDrag": "拖曳以重新排序 {{value}}",
  "qualityProfile.decisionStepMoveUp": "將 {{value}} 上移",
  "qualityProfile.decisionStepMoveDown": "將 {{value}} 下移",
  "ruleOutput.lifecycle.add_tags": "新增標籤",
  "ruleOutput.lifecycle.remove_tags": "移除標籤",
  "ruleOutput.lifecycle.set_quality_profile": "變更品質設定檔",
  "ruleOutput.lifecycle.monitor": "監控",
  "ruleOutput.lifecycle.search": "搜尋",
  "ruleOutput.lifecycle.fetch_subtitles": "取得字幕",
  "ruleOutput.lifecycle.move_to_library": "移至媒體庫",
  "ruleOutput.lifecycle.move_to_root": "移至根目錄",
  "ruleOutput.lifecycle.unmonitor": "取消監控",
  "ruleOutput.lifecycle.delete_files": "刪除檔案",
  "ruleOutput.lifecycle.delete_title": "刪除作品與檔案",
  "ruleOutput.lifecycle.notify": "通知",
  "ruleOutput.lifecycle.monitor_season": "監控季",
  "ruleOutput.lifecycle.fetch_season_subtitles": "取得季字幕",
  "ruleOutput.lifecycle.unmonitor_season": "取消監控季",
  "ruleOutput.lifecycle.delete_season_files": "刪除季檔案",
  "ruleOutput.lifecycle.notify_season": "通知季",
  "ruleOutput.lifecycle.monitor_episode": "監控集數",
  "ruleOutput.lifecycle.fetch_episode_subtitles": "取得集數字幕",
  "ruleOutput.lifecycle.unmonitor_episode": "取消監控集數",
  "ruleOutput.lifecycle.delete_episode_files": "刪除集數檔案",
  "ruleOutput.lifecycle.notify_episode": "通知集數",
  "ruleOutput.lifecycle.transcode": "轉碼",
  "ruleOutput.lifecycle.transcode.keep": "保留原始檔案",
  "ruleOutput.lifecycle.transcode.replace": "取代原始檔案",
  "ruleOutput.lifecycle.transcode_keep": "轉碼並保留原始檔案",
  "ruleOutput.lifecycle.transcode_replace": "轉碼並取代原始檔案",
  "ruleOutput.lifecycle.transcode_season_keep": "轉碼整季並保留原始檔案",
  "ruleOutput.lifecycle.transcode_season_replace": "轉碼整季並取代原始檔案",
  "ruleOutput.lifecycle.transcode_episode_keep": "轉碼單集並保留原始檔案",
  "ruleOutput.lifecycle.transcode_episode_replace": "轉碼單集並取代原始檔案",
  "ruleSubject.lifecycle.title": "作品",
  "ruleSubject.lifecycle.season": "季",
  "ruleSubject.lifecycle.episode": "集數",
  "ruleOutput.lifecycle.notify.placeholder": "通知內容",
  "ruleOutput.request.approve": "核准",
  "ruleOutput.request.deny": "拒絕",
  "ruleOutput.request.mark_bad": "將檔案標記為損壞",
  "ruleOutput.request.reject_report": "駁回回報",
  "ruleOutput.request.manual": "保留審核",
  "ruleOutput.request.set_quality_profile": "品質設定檔",
  "ruleOutput.request.set_lease_days": "保留期",
  "ruleOutput.request.set_lease_days.placeholder": "天數，或 0 表示永久保留",
  "ruleOutput.request.set_monitor": "監控方式",
  "ruleOutput.request.set_monitor_seasons": "監控季數",
  "ruleOutput.request.set_monitor_seasons.placeholder": "季數，以逗號分隔",
  "ruleOutput.request.set_required_audio_languages": "必要音訊語言",
  "ruleOutput.request.set_preferred_audio_languages": "偏好音訊語言",
  "ruleOutput.request.disable_quality_profiles": "關閉品質設定檔",
  "ruleOutput.request.add_tags": "新增標籤",
  "ruleOutput.request.notify": "通知",
  "ruleOutput.request.notify.placeholder": "通知內容",
  "ruleOutput.request.reasons": "原因代碼",
  "ruleOutput.request.reasons.placeholder": "每行一個原因代碼",
  "settings.proxyReachThrough": "經由",
  "settings.proxyReachThroughHelp":
    "Scryer 透過所選的傳輸代理或通道向此求解器傳送請求。直連表示從 Scryer 自身的網路存取求解器。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "挑戰求解器不能經由另一個挑戰求解器存取。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "挑戰求解器不能經由自身存取。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "找不到用於存取求解器的代理或通道。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "用於存取求解器的代理或通道已停用。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "只有挑戰求解器可以經由其他代理存取。",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "有一個或多個挑戰求解器經由此代理存取。請先修改它們。",
  "tours.onboarding.welcome.title": "歡迎使用 Scryer",
  "tours.onboarding.welcome.body":
    "Scryer 會搜尋、下載並整理你的電影、影集和動畫。以下帶你快速認識一下，隨時都能略過。",
  "tours.onboarding.welcome.requesterBody":
    "找到想看的內容並送出請求。以下帶你快速了解一下，你可以隨時略過。",
  "tours.onboarding.search.title": "搜尋一切",
  "tours.onboarding.search.body":
    "在任何地方尋找影片、設定或操作。按 ⌘K 或 Ctrl+K 即可用鍵盤開啟搜尋。",
  "tours.onboarding.search.requesterBody":
    "隨時隨地尋找影片並送出請求。按 ⌘K 或 Ctrl+K 即可用鍵盤開啟搜尋。",
  "tours.onboarding.libraries.title": "你的媒體庫",
  "tours.onboarding.libraries.body":
    "電影、影集和動畫各有一個媒體庫：已有的、缺少的和正在取得的都在這裡。",
  "tours.onboarding.discover.title": "探索與請求",
  "tours.onboarding.discover.body":
    "瀏覽依你媒體庫推薦的內容，請求影片，並在「請求」中追蹤每個請求。",
  "tours.onboarding.discover.requesterBody":
    "瀏覽推薦、請求影片，並在「我的請求」中追蹤每個請求。",
  "tours.onboarding.lists.title": "清單",
  "tours.onboarding.lists.body":
    "追蹤 Trakt 或你的 Plex 待看清單等來源的清單。Scryer 會保持同步，並替你加入或請求其中的影片。",
  "tours.onboarding.activity.title": "活動",
  "tours.onboarding.activity.body":
    "即時顯示下載和匯入，以及需要你決定的事項。",
  "tours.onboarding.indexers.title": "索引器與下載使用者端",
  "tours.onboarding.indexers.body":
    "Scryer 至少需要一個索引器來尋找發行版本，還需要一個下載使用者端來下載。下載使用者端是選單中的下一項。",
  "tours.onboarding.qualityProfiles.title": "品質配置",
  "tours.onboarding.qualityProfiles.body":
    "品質配置決定影片可接受哪些品質，以及 Scryer 何時繼續尋找更好的發行版本。",
  "tours.onboarding.rules.title": "規則",
  "tours.onboarding.rules.body":
    "規則為發行版本評分，讓 Scryer 優先選擇你想要的，略過你不想要的。",
  "tours.onboarding.mediaServers.title": "媒體伺服器",
  "tours.onboarding.mediaServers.body":
    "連接 Jellyfin / Silo、Plex 或 Emby，Scryer 就能知道你看過什麼。若要在 Scryer 匯入後重新整理伺服器，還需在「外掛」中安裝該伺服器的外掛。",
  "tours.onboarding.notifications.title": "通知",
  "tours.onboarding.notifications.body":
    "隨時隨地掌握抓取、匯入以及任何需要注意的事。為每個服務新增一個渠道，再新增一個訂閱，決定它接收哪些內容。服務來自本頁旁邊的外掛面板。Jellyfin / Silo、Plex 和 Emby 也在那裡：即使伺服器已在媒體伺服器中連線，也要先安裝其外掛，匯入後伺服器才會重新整理。",
  "tours.onboarding.plugins.title": "外掛",
  "tours.onboarding.plugins.body":
    "外掛可加入索引器、下載使用者端和通知服務。在這裡安裝和更新它們。",
  "tours.release0240.welcome.title": "Scryer 0.24.0 新功能",
  "tours.release0240.welcome.body":
    "快速了解此版本的主要新增功能。您可以隨時略過。",
  "tours.release0240.qualityProfiles.title": "以多種品質保留同一作品",
  "tours.release0240.qualityProfiles.body":
    "媒體庫現在可以為多個品質設定檔各保留一個檔案，例如同一作品的 4K 和 1080p 版本。在這裡的「附加品質設定檔」中新增。",
  "tours.release0240.filters.title": "可儲存的篩選",
  "tours.release0240.filters.body":
    "用條件組合出篩選並儲存備用。已儲存的篩選可用於媒體目錄、探索、待尋、日曆和歷史記錄。",
  "tours.release0240.overlays.title": "海報疊加層",
  "tours.release0240.overlays.body":
    "Scryer 可以在海報和單集標題卡上繪製品質徽章，並推送到您的媒體伺服器。在這裡選擇媒體庫和範本。",
  "tours.release0240.jobs.title": "長時間工作顯示在活動中",
  "tours.release0240.jobs.body":
    "掃描、移動、轉碼等長時間工作執行時會顯示在下載上方。失敗的工作會一直保留，直到您將其關閉。",
  "tours.release0240.notifications.title": "通知集中在一處",
  "tours.release0240.notifications.body":
    "鈴鐺會保留您關閉的訊息，並顯示仍在背景執行的工作。",
  "tours.release0240.transcoding.title": "轉碼（測試版）",
  "tours.release0240.transcoding.body":
    "儲存轉碼配置並指派給某個品質配置後，Scryer 會在工作節點上重新編碼該品質配置的檔案：可以是本伺服器、執行工作節點的電腦或 SSH 主機。在這裡新增工作節點並設定執行時間。",
  "tours.release0240.appearance.title": "新的樣式和色彩配置",
  "tours.release0240.appearance.body":
    "為您的帳戶選擇標準、方正或玻璃樣式，並從新的色彩配置中挑選，包括終端機、高對比以及為玻璃樣式設計的霓虹色彩配置。",
  "tours.stepOf": "第 {{current}} 步，共 {{total}} 步",
  "tours.skip": "略過導覽",
  "tours.back": "上一步",
  "tours.next": "下一步",
  "tours.done": "完成",
  "tours.searchInvitation": "現在換你了，搜尋點什麼吧。",
  "tours.sampleNotification.title": "這是一則測試通知",
  "tours.sampleNotification.body": "您關閉的訊息會出現在這裡，方便稍後查看。",
  "tours.saveFailed": "無法儲存導覽進度，此導覽可能會再次出現。",
  "deletePreview.linkedFilm.heading": "此電影檔案與 {{names}} 共用。",
  "deletePreview.linkedFilm.anotherTitle": "另一個項目",
  "deletePreview.linkedFilm.thisNameOnly": "只移除此名稱",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} 會保留其名稱，檔案也會留在磁碟上。",
  "deletePreview.linkedFilm.bothNames": "移除兩個名稱",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "同時移除 {{names}} 的電影檔案，該項目會保留在媒體庫中。檔案會從磁碟移除。",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "同時刪除 {{names}} 的電影檔案。兩個項目都會保留。",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · 檔案數：{{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "你無法移除另一個項目的名稱，因此只能移除此項目的名稱。",
  "deletePreview.linkedFilm.outsideSelection":
    "此選取範圍以外的項目：{{count}}",
  "title.filmLink.linked": "兩個項目共用磁碟上的同一個檔案。",
  "title.filmLink.broken": "這些項目不再共用磁碟上的同一個檔案。",
  "title.filmLink.none": "每個項目在磁碟上都有自己的檔案。",
  "title.filmLink.link": "共用一個檔案",
  "title.filmLink.unlink": "停止共用",
  "title.filmLink.linkedStatus": "兩個項目現在共用一個檔案。",
  "title.filmLink.unlinkedStatus": "兩個項目不再共用檔案。兩個名稱都會保留。",
  "title.filmLink.addRefused": "電影已加入，但其檔案未共用：{{reason}}",
  "title.filmLink.addHeading": "共用磁碟上已有的檔案",
  "title.filmLink.addNone": "不共用檔案",
  "title.filmLink.addShareWith": "共用 {{name}} 已有的檔案",
  "title.filmLink.addShareHint": "磁碟上的一個檔案供兩個項目使用。",
  "error.reason.FILM_LINK_NOT_SAME_FILM": "此電影不是影集電影所指的那部電影。",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "其中一個項目已與此電影的另一個條目配對。",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES": "兩個項目都已有自己的檔案。",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "某項目有多個此電影的檔案，無法確定要共用哪一個。",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "兩個項目位於不同的磁碟區，無法共用一個檔案。",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "存放這些項目的磁碟不支援兩個名稱共用一個檔案。",
  "error.reason.FILM_LINK_UNVERIFIABLE": "無法確認共用的檔案，因此已再次移除。",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "共用檔案將使用的名稱已被另一個檔案占用。",
  "error.reason.FILM_LINK_PLACEMENT_FAILED": "無法共用檔案。",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "檔案已在磁碟上共用，但其紀錄無法儲存。新名稱已保留。",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "另一個項目的品質設定檔不接受此檔案，因此保留了自己的檔案。",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "另一個項目的類別已關閉，因此其檔案保持不變。",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "其中一個項目已移至另一個磁碟區，因此不再共用檔案。",
  "error.reason.FILM_LINK_NOT_SHARED": "兩個名稱已不再指向同一個檔案。",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "請選擇只移除此名稱，還是移除兩個名稱。",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "移除兩個名稱也需要管理另一個項目的權限。",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "第一個名稱已移除，但另一個項目的檔案已保留。",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "另一個標題正在進行其他變更。請在完成後再試。",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "無法判斷兩個名稱是否為同一檔案，因此未做任何變更。",
  "error.reason.FILM_LINK_PERMISSION_DENIED": "你沒有變更另一個標題的權限。",
  "error.reason.FILM_LINK_NOT_FOUND": "另一個標題或其檔案已不存在。",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "由於意外錯誤，無法處理共用的電影檔案。",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "這會取代該標題中已標記為損壞的檔案，因此需等待審核。",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE": "此回報不適用所選的動作。",
  "error.reason.MEDIA_RECYCLE_FAILED": "無法刪除檔案。",
  "error.reason.MEDIA_DETAILS_TOO_LONG": "詳細資料過長。最多 4096 個字元。",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "原因為「其他問題」時，請描述問題。",
  "error.reason.MEDIA_REASON_UNKNOWN": "無法辨識該回報原因。",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "此檔案還有其他硬連結，刪除它並不會釋放空間。請改為標記為不良。",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "此檔案與其下載副本互為硬連結。請刪除兩個名稱，或取消。",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "此平台不支援刪除被回報的檔案。請改為標記為不良。",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "此項目是已被標記為其作品不良檔案的檔案。確認後會還原並取消標記。",
  "settings.overlays.pushItemSeasons": "季海報：",
  "settings.overlays.pushItemEpisodes": "單集標題卡：",
  "settings.overlays.pushItemBadged": "顯示 Scryer 圖片：{{count}}",
  "settings.overlays.pushItemUnsupported": "伺服器不支援：{{count}}",
  "settings.overlays.pushItemSkipped": "已略過：{{count}}",
  "settings.overlays.showDeletionDates": "顯示生命週期刪除日期",
  "settings.overlays.showDeletionDatesHelp":
    "生命週期規則即將刪除的作品、季和集，會在已開啟海報推送的媒體伺服器上以及 Scryer 中顯示「N 天後離開」徽章。不需要開啟媒體庫的疊加層。",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "Silo API 位址必須是不含憑證、查詢參數和片段的 HTTP 或 HTTPS URL。",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "Silo API 位址沒有以 Silo 的身分回應。",
  "settings.mediaServerSiloApiUrl": "Silo API 位址",
  "settings.mediaServerSiloApiUrlHelp":
    "用於由 Silo 提供的 Jellyfin 連線：Silo 自己的 API 位址，Scryer 用它完成 Jellyfin API 做不到的事，例如推送疊加層。Jellyfin 請留空。",
  "settings.mediaServerSiloDetected": "已偵測到 Silo",
  "settings.overlays.title": "疊加層",
  "settings.overlays.navTemplates": "媒體庫範本",
  "settings.overlays.navCollections": "清單與合集",
  "settings.overlays.navSync": "同步",
  "settings.overlays.loadError": "無法載入疊加層設定。",
  "settings.overlays.saveError": "無法儲存變更。",
  "settings.overlays.revertError": "無法還原海報。",
  "settings.overlays.validateError": "無法檢查範本。",
  "settings.overlays.statusTitle": "狀態",
  "settings.overlays.counts":
    "已啟用媒體庫的 {{total}} 張海報中有 {{rendered}} 張帶有疊加層。",
  "settings.overlays.failedCount": "{{count}} 張無法繪製。",
  "settings.overlays.noArtworkCount": "{{count}} 張還沒有可供繪製的海報圖片。",
  "settings.overlays.rebuild": "立即重建",
  "settings.overlays.rebuildQueued": "已開始重建疊加層。未變更的海報會略過。",
  "settings.overlays.passRunning":
    "正在重建：已檢查 {{total}} 部作品中的 {{processed}} 部，重繪 {{rendered}} 部。",
  "settings.overlays.passQueued": "重建已排入佇列。",
  "settings.overlays.pushTitle": "媒體伺服器",
  "settings.overlays.pushHelp":
    "之後在伺服器上改過的海報將保持不動。關閉某個伺服器會把不帶疊加層的海報還給它。",
  "settings.overlays.pushFor": "向 {{server}} 推送海報",
  "settings.overlays.pushOn": "海報將推送到 {{server}}。",
  "settings.overlays.pushOff": "不帶疊加層的海報將還原到 {{server}}。",
  "settings.overlays.pushCounts": "已是最新：{{count}}",
  "settings.overlays.pushChangedCount": "已在伺服器上變更並保持不動：{{count}}",
  "settings.overlays.pushFailedCount": "失敗：{{count}}",
  "settings.overlays.pushUnavailable": "無法連線：連線已關閉或沒有憑證。",
  "settings.overlays.pushSilo": "Silo",
  "settings.overlays.pushNoServers":
    "還沒有媒體伺服器連線。請在媒體伺服器中新增。",
  "settings.overlays.pushLoadError": "無法載入媒體伺服器。",
  "settings.overlays.refusal.unavailable": "此伺服器上無法使用疊加層。",
  "settings.overlays.refusal.reconcileIntervalTooShort":
    "兩次完整檢查之間至少需要間隔 15 分鐘。",
  "settings.overlays.refusal.templateNameEmpty": "請為範本命名。",
  "settings.overlays.refusal.previewFacetUnknown":
    "預覽海報來自電影、影集或動畫媒體庫。",
  "settings.overlays.refusal.pushProviderUnsupported":
    "無法向此類伺服器推送海報。",
  "settings.overlays.refusal.pushFormatUnsupported":
    "伺服器不接受此圖片格式的海報。",
  "settings.overlays.refusal.pushImageTooLarge":
    "海報縮小後仍然太大，無法推送。",
  "settings.overlays.refusal.plexCollectionsUnavailable":
    "此伺服器上無法使用 Plex 合集。",
  "settings.overlays.refusal.collectionListNotPublic":
    "只有公開清單才能在 Plex 中顯示為合集。",
  "settings.overlays.refusal.collectionNotShown":
    "請先將此清單在 Plex 中顯示為合集。",
  "settings.overlays.refusal.collectionProviderNotShown":
    "此提供者沒有在 Plex 中顯示的清單。",
  "settings.overlays.refusal.collectionColourInvalid":
    "請使用 #rrggbb 格式的顏色。",
  "settings.overlays.refusal.collectionTextTooLong": "標籤最多 60 個字元。",
  "settings.overlays.refusal.collectionLogoTooLarge": "標誌最大為 2 MB。",
  "settings.overlays.refusal.collectionLogoUnsupported":
    "標誌可以是 PNG、JPEG 或 WebP 圖片。",
  "settings.overlays.refusal.collectionLogoSourceUnknown":
    "標誌必須來自提供者或上傳的圖片，或者不使用標誌。",
  "settings.overlays.refusal.episodeFacetUnsupported":
    "單集疊加層僅適用於影集和動畫媒體庫。",
  "settings.overlays.refusal.episodeStillFetchFailed":
    "無法擷取該集劇照。稍後會再次嘗試。",
  "settings.overlays.revertAll": "全部還原為原圖",
  "settings.overlays.revertConfirmTitle": "還原所有海報？",
  "settings.overlays.revertConfirm":
    "所有媒體庫都會關閉疊加層，每張海報重新從原圖提供。已繪製的疊加層會被刪除；原圖會保留。",
  "settings.overlays.reverted": "已將 {{count}} 張海報還原為原圖。",
  "settings.overlays.librariesTitle": "媒體庫",
  "settings.overlays.library": "媒體庫",
  "settings.overlays.template": "範本",
  "settings.overlays.enabled": "已啟用",
  "settings.overlays.enableFor": "{{library}} 的海報疊加層",
  "settings.overlays.episodes": "單集",
  "settings.overlays.episodesFor": "{{library}} 的單集疊加層",
  "settings.overlays.enablePostersTitle": "開啟海報疊加層？",
  "settings.overlays.enablePostersConfirm":
    "Scryer 會在資料夾中為 {{library}} 的每個影視項目儲存一張繪製好的海報。請確認有足夠空間。",
  "settings.overlays.enableEpisodesTitle": "開啟單集疊加層？",
  "settings.overlays.enableEpisodesConfirm":
    "Scryer 會在資料夾中為 {{library}} 中每個有檔案的單集儲存一張自己的圖片，這可能佔用大量磁碟空間。Scryer 會用自己複製的原始劇照替換媒體伺服器上的單集圖片。之後關閉此項時，恢復的是普通劇照，而不是之前存在的自訂標題卡。",
  "settings.overlays.diskEstimatePosters":
    "預估磁碟空間：{{size}}（{{count}} 個影視項目）",
  "settings.overlays.diskEstimateEpisodes":
    "預估磁碟空間：{{size}}（{{count}} 個有檔案的單集）",
  "settings.overlays.diskEstimateLoading": "正在估算磁碟空間…",
  "settings.overlays.diskEstimateError": "無法估算磁碟空間。",
  "settings.overlays.episodeStillsTitle": "單集劇照",
  "settings.overlays.episodeStillsFailed":
    "擷取失敗：{{count}}。最常見原因：{{reason}}",
  "settings.overlays.episodeStillsNoFailures": "沒有擷取失敗的劇照。",
  "settings.overlays.episodeStillsCount": "統計單集",
  "settings.overlays.episodeStillsCounting": "正在統計…",
  "settings.overlays.episodeStillsCounts":
    "有檔案的單集：{{withFile}}。已保留劇照：{{ready}}。等待中：{{pending}}。",
  "settings.overlays.episodeStillsLoadError": "無法載入單集劇照進度。",
  "settings.overlays.episodeStillsCountError": "無法統計單集。",
  "settings.overlays.turnOn": "開啟",
  "settings.overlays.countdownTitle": "刪除倒數",
  "settings.overlays.templateCountdownHelp":
    "顯示在生命週期規則即將刪除的作品上，除非範本本身已顯示生命週期欄位。",
  "settings.overlays.countdownStyle.cornerRibbon": "右上角緞帶",
  "settings.overlays.countdownStyle.cornerRibbonLeft": "左上角緞帶",
  "settings.overlays.countdownStyle.flag": "旗幟",
  "settings.overlays.countdownStyle.bookmark": "書籤",
  "settings.overlays.countdownStyle.badge": "徽章",
  "settings.overlays.episodeCountdownStyle.band": "底部橫條",
  "settings.overlays.episodeCountdownStyle.cornerRibbonLeft": "左下角緞帶",
  "settings.overlays.renderingTitle": "繪製",
  "settings.overlays.reconcileHours": "保底檢查（小時）",
  "settings.overlays.reconcileHelp":
    "檢查只會在夜間凌晨 3 點到上午 9 點之間進行。",
  "settings.overlays.settingsSaved": "疊加層設定已儲存。",
  "settings.overlays.settingsInvalid": "請為兩項設定都輸入數字。",
  "settings.overlays.templatesTitle": "範本",
  "settings.overlays.newTemplate": "新增範本",
  "settings.overlays.templateName": "名稱",
  "settings.overlays.templateNameRequired": "請為範本命名。",
  "settings.overlays.templateSvg": "SVG",
  "settings.overlays.templateFormatVersion": "範本格式版本 {{version}}",
  "settings.overlays.templateFieldsTitle": "欄位",
  "settings.overlays.validate": "檢查範本",
  "settings.overlays.addBadge": "新增徽章",
  "settings.overlays.badges": "徽章",
  "settings.overlays.noBadges": "還沒有徽章。請在上方新增。",
  "settings.overlays.removeBadge": "移除徽章",
  "settings.overlays.badgeKindResolution": "解析度",
  "settings.overlays.badgeKindHdr": "HDR",
  "settings.overlays.badgeKindAudio": "聲音",
  "settings.overlays.badgeKindEdition": "版本",
  "settings.overlays.badgeKindGenre": "類型",
  "settings.overlays.badgeKindStatus": "影集狀態",
  "settings.overlays.badgeKindRatings": "評分",
  "settings.overlays.ratingSources": "來源",
  "settings.overlays.ratingSourcesNone": "選擇來源",
  "settings.overlays.ratingsHelp":
    "作品沒有分數的來源，其圖塊會省略，其餘圖塊隨之靠攏。",
  "settings.overlays.ratingLayout": "標誌",
  "settings.overlays.ratingLayoutAbove": "分數上方",
  "settings.overlays.ratingLayoutBeside": "分數旁邊",
  "settings.overlays.stackDirection": "排列方向",
  "settings.overlays.stackDown": "向下",
  "settings.overlays.stackUp": "向上",
  "settings.overlays.stackRight": "向右",
  "settings.overlays.stackLeft": "向左",
  "settings.overlays.stackGap": "間距",
  "settings.overlays.textFit": "文字調整",
  "settings.overlays.textFitOff": "固定大小",
  "settings.overlays.textFitShrink": "縮小以容納",
  "settings.overlays.textFitWrap": "換行，最多 {{lines}} 行",
  "settings.overlays.formatLogos": "顯示格式標誌",
  "settings.overlays.badgeKindCodec": "視訊編解碼器",
  "settings.overlays.badgeKindSource": "來源",
  "settings.overlays.badgeKindCountdown": "刪除倒數",
  "settings.overlays.countdownToday": "今天刪除",
  "settings.overlays.countdownTomorrow": "明天刪除",
  "settings.overlays.countdownInDays": "{{count}} 天後刪除",
  "settings.overlays.previewOn": "預覽所用海報來自",
  "settings.overlays.previewOnEpisodes": "預覽所用單集來自",
  "settings.overlays.previewEpisodePlaceholder":
    "顯示在預留位置圖上。尚未儲存媒體庫中的單集圖片。",
  "settings.overlays.episodeTemplatesTitle": "單集範本",
  "settings.overlays.defaultTemplateBadge": "預設",
  "settings.overlays.newEpisodeTemplate": "新增單集範本",
  "settings.overlays.episodeTemplate": "單集範本",
  "settings.overlays.episodeTemplateFor": "{{library}} 的單集範本",
  "settings.overlays.duplicateTemplate": "複製",
  "settings.overlays.templateCopyName": "{{name}}（副本）",
  "settings.overlays.deleteEpisodeTemplateConfirm":
    "使用「{{name}}」的媒體庫會改用預設單集範本，其單集圖片將重新繪製。",
  "settings.overlays.refusal.templateShapeMismatch":
    "此範本適用於另一種圖片形狀。海報請使用海報範本，單集請使用單集範本。",
  "settings.overlays.refusal.templateDefaultUndeletable":
    "無法刪除預設範本。請改為編輯或重新開始。",
  "settings.overlays.refusal.libraryNotFound": "此媒體庫已不存在。",
  "settings.overlays.refusal.templateNotFound": "此範本已不存在。",
  "settings.overlays.refusal.pushConnectionNotFound":
    "此媒體伺服器連線已不存在。",
  "settings.overlays.refusal.collectionListNotFound": "此清單已不存在。",
  "settings.overlays.previewOnMovies": "電影",
  "settings.overlays.previewOnSeries": "影集",
  "settings.overlays.previewOnAnime": "動畫",
  "settings.overlays.previewShuffle": "隨機",
  "settings.overlays.previewLibraryPosterTitle":
    "顯示在您媒體庫中的 {{title}} 上。",
  "settings.overlays.previewCatalogPosterTitle":
    "疊加顯示在媒體庫中 {{title}} 的小尺寸海報上；實際繪製會使用原尺寸海報。",
  "settings.overlays.badgeKindCustom": "文字",
  "settings.overlays.badgeText": "文字",
  "settings.overlays.badgeTextHelp":
    "固定文字和欄位預留位置，例如 {{example}}。",
  "settings.overlays.showWhen": "顯示條件",
  "settings.overlays.hideWhen": "隱藏條件",
  "settings.overlays.conditionHelp":
    "徽章會在「顯示條件」中勾選的值上顯示，但「隱藏條件」中勾選的值除外。",
  "settings.overlays.conditionTextOnly":
    "這些條件使用了下拉選單無法顯示的語法，因此以文字形式編輯：欄位（有值）、欄位=a|b 或 欄位!=a|b，子句之間以 ; 分隔。",
  "settings.overlays.conditionField": "顯示於",
  "settings.overlays.conditionFieldNone": "一律（無條件）",
  "settings.overlays.conditionAll": "全部",
  "settings.overlays.conditionNever": "從不",
  "settings.overlays.editionValuesHelp":
    "以逗號分隔的版本名稱，例如 Director's Cut, Extended。將「顯示條件」留空即可在所有版本上顯示。隱藏優先。",
  "settings.overlays.genreValuesHelp":
    "依 Scryer 顯示的類型名稱，以逗號分隔，例如 Science Fiction, Comedy。將「顯示條件」留空即可在所有類型上顯示。隱藏優先。",
  "settings.overlays.badgeKindContentRating": "內容分級",
  "settings.overlays.badgeKindNetwork": "電視網",
  "settings.overlays.badgeKindStudio": "製作公司",
  "settings.overlays.badgeKindStreamingOriginal": "串流原創",
  "settings.overlays.badgeKindAspectRatio": "長寬比",
  "settings.overlays.badgeKindFrameRate": "影格率",
  "settings.overlays.badgeKindBitDepth": "位元深度",
  "settings.overlays.conditionFieldOriginalLanguage": "原始語言",
  "settings.overlays.conditionFieldCountry": "國家/地區",
  "settings.overlays.conditionFieldUserTag": "標籤",
  "settings.overlays.conditionFieldList": "清單",
  "settings.overlays.namesValuesHelp":
    "依 Scryer 顯示的名稱，以逗號分隔，例如 Example TV, Example Studios。將「顯示條件」留空即可對任何值顯示。隱藏優先。",
  "settings.overlays.codeValuesHelp":
    "兩個或三個字母的代碼，以逗號分隔，例如 en, ja。將「顯示條件」留空即可對任何值顯示。隱藏優先。",
  "settings.overlays.positionX": "X",
  "settings.overlays.positionY": "Y",
  "settings.overlays.width": "寬度",
  "settings.overlays.height": "高度",
  "settings.overlays.fontSize": "字型大小",
  "settings.overlays.letterSpacing": "字元間距",
  "settings.overlays.cornerRadius": "圓角半徑",
  "settings.overlays.backgroundOpacity": "背景不透明度（%）",
  "settings.overlays.textColor": "文字顏色",
  "settings.overlays.backgroundColor": "背景顏色",
  "settings.overlays.textAlign": "文字對齊",
  "settings.overlays.alignLeft": "靠左",
  "settings.overlays.alignCenter": "置中",
  "settings.overlays.alignRight": "靠右",
  "settings.overlays.editAsSvg": "以 SVG 編輯",
  "settings.overlays.unsupportedTemplate":
    "此範本使用了視覺化編輯器無法顯示的 SVG，因此只能在下方以 SVG 編輯。",
  "settings.overlays.resetToShipped": "從隨附的預設範本重新開始",
  "settings.overlays.preview": "預覽",
  "settings.overlays.previewRendering": "正在繪製預覽",
  "settings.overlays.previewLibraryPoster": "顯示在您媒體庫中的一張海報上。",
  "settings.overlays.previewPlaceholder":
    "顯示在預留圖片上：此類媒體庫還沒有已繪製的海報。",
  "settings.overlays.previewError": "無法繪製預覽。",
  "settings.overlays.sampleTitle": "預覽值",
  "settings.overlays.sampleChannels": "聲道",
  "settings.overlays.sampleNone": "無",
  "settings.overlays.sampleShowCountdown": "顯示刪除倒數",
  "settings.overlays.sampleEditionDefault": "導演剪輯版",
  "settings.overlays.templateValid": "範本有效。",
  "settings.overlays.deleteTemplateTitle": "刪除範本？",
  "settings.overlays.deleteTemplateConfirm":
    "使用「{{name}}」的媒體庫會改用預設海報範本，其海報將重建。",
  "lists.plexCollection.heading": "Plex 合集",
  "lists.plexCollection.toggle": "在 Plex 中將此清單顯示為合集",
  "lists.plexCollection.help":
    "合集以清單名稱命名。作品在清單中時會加入合集，離開清單時會被移出。您在 Plex 中自己建立的合集永遠不會被變更。",
  "lists.plexCollection.status":
    "合集中有 {{pushed}} 個 Plex 項目，來自清單中的 {{titles}} 部作品。",
  "lists.plexCollection.failed": "無法更新 {{count}} 個項目：{{error}}",
  "lists.plexCollection.syncNow": "立即同步 Plex 合集",
  "lists.plexCollection.syncQueued": "已開始同步 Plex 合集。",
  "lists.plexCollection.saveFailed": "無法變更 Plex 合集設定。",
  "lists.plexCollection.syncFailed": "無法開始同步 Plex 合集。",
  "lists.plexCollection.sortTitle": "在 Plex 中依 {{sortTitle}} 排序",
  "lists.plexCollection.order": "合集順序",
  "lists.plexCollection.orderTitle": "Plex 合集順序",
  "lists.plexCollection.orderHelp":
    "每個提供者都有一段編號區間，從 !1000_ 到 !9000_，其清單在區間內排序。移動清單時它會留在所屬提供者的區間內；移動提供者會移動其整個區間。在 Plex 中所做的變更會在下次此處順序改變時被取代。",
  "lists.plexCollection.orderEmpty": "還沒有清單在 Plex 中顯示為合集。",
  "lists.plexCollection.moveUp": "上移",
  "lists.plexCollection.moveDown": "下移",
  "lists.plexCollection.moveFailed": "無法變更合集順序。",
  "settings.collectionPosters.title": "合集海報",
  "settings.collectionPosters.list": "清單",
  "settings.collectionPosters.poster": "海報",
  "settings.collectionPosters.on": "開",
  "settings.collectionPosters.off": "關",
  "settings.collectionPosters.help":
    "只有在此處變更設計時，Scryer 才會重新上傳海報；在此之前，在 Plex 中改過的海報保持不動。",
  "settings.collectionPosters.empty": "還沒有清單在 Plex 中顯示為合集。",
  "settings.collectionPosters.enabled": "繪製此合集的海報",
  "settings.collectionPosters.background": "背景",
  "settings.collectionPosters.label": "標籤",
  "settings.collectionPosters.labelHelp": "留空則顯示清單名稱。",
  "settings.collectionPosters.logoSource": "標誌",
  "settings.collectionPosters.logoSource.provider": "提供者標誌",
  "settings.collectionPosters.logoSource.custom": "我的圖片",
  "settings.collectionPosters.logoSource.none": "無",
  "settings.collectionPosters.logoUpload": "上傳圖片",
  "settings.collectionPosters.logoReplace": "取代圖片",
  "settings.collectionPosters.logoHelp":
    "不超過 2 MB 的 PNG、JPEG 或 WebP，會縮放到標籤上方。透明背景效果最好。",
  "settings.collectionPosters.logoMissing":
    "尚未上傳圖片：不超過 2 MB 的 PNG、JPEG 或 WebP。在此之前不會繪製標誌。",
  "settings.collectionPosters.logoTooLarge": "該圖片超過 2 MB。",
  "settings.collectionPosters.logoUploaded": "圖片已上傳；儲存海報即可使用。",
  "settings.collectionPosters.logoUploadFailed": "無法上傳圖片。",
  "settings.collectionPosters.noLogo": "Scryer 沒有此提供者的標誌。",
  "settings.collectionPosters.resetColour": "提供者顏色",
  "settings.collectionPosters.save": "儲存海報",
  "settings.collectionPosters.saved":
    "海報已儲存；會在下次合集同步時送達 Plex。",
  "settings.collectionPosters.saveFailed": "無法儲存海報。",
  "settings.collectionPosters.previewAlt": "{{name}} 的海報預覽",
  "filterBuilder.matchAria": "評分條件的組合方式",
  "filterBuilder.matchAll": "全部",
  "filterBuilder.matchAny": "任一",
  "filterBuilder.exclude": "排除",
  "filterBuilder.not": "不含",
  "filterBuilder.search": "搜尋...",
  "filterBuilder.any": "不限",
  "filterBuilder.excludeAria": "排除{{label}}",
  "filterBuilder.nothingExcluded": "未排除任何項目",
  "filterBuilder.chipInclude": "點擊以包含",
  "filterBuilder.chipIncluded": "已包含；點擊以排除",
  "filterBuilder.chipExcluded": "已排除；點擊以清除",
  "filterBuilder.legendInclude": "包含",
  "filterBuilder.legendExclude": "排除",
  "filterBuilder.legendCycle": "再次點擊可切換",
  "filterBuilder.removeCondition": "移除條件",
  "filterBuilder.atLeast": "至少",
  "filterBuilder.atMost": "至多",
  "filterBuilder.exactly": "正好",
  "filterBuilder.between": "介於",
  "filterBuilder.inNext": "未來",
  "filterBuilder.inLast": "過去",
  "filterBuilder.notInNext": "不在未來",
  "filterBuilder.notInLast": "不在過去",
  "filterBuilder.before": "早於",
  "filterBuilder.after": "晚於",
  "filterBuilder.contains": "包含",
  "filterBuilder.doesNotContain": "不包含",
  "filterBuilder.startsWith": "開頭是",
  "filterBuilder.doesNotStartWith": "開頭不是",
  "filterBuilder.endsWith": "結尾是",
  "filterBuilder.doesNotEndWith": "結尾不是",
  "filterBuilder.is": "是",
  "filterBuilder.isNot": "不是",
  "filterBuilder.operatorAria": "比較方式",
  "filterBuilder.fieldAria": "欄位",
  "filterBuilder.value": "值",
  "filterBuilder.maximum": "上限",
  "filterBuilder.to": "至",
  "filterBuilder.and": "和",
  "filterBuilder.days": "天",
  "filterBuilder.dayCount": "天數",
  "filterBuilder.date": "日期",
  "filterBuilder.endDate": "結束日期",
  "filterBuilder.minimumVotes": "新增最低票數",
  "filterBuilder.minimumVotesAria": "最低票數",
  "filterBuilder.votesSuffix": "票以上",
  "filterBuilder.removeMinimumVotes": "移除最低票數",
  "filterBuilder.unitMinutes": "分鐘",
  "filterBuilder.yes": "是",
  "filterBuilder.no": "否",
  "title.catalogFilters.sectionRatings": "評分",
  "title.catalogFilters.ratingSource": "評分來源",
  "title.catalogFilters.addRating": "新增評分",
  "title.catalogFilters.hideUnrated": "隱藏沒有這些評分的作品",
  "title.catalogFilters.legacyMinimumRating": "最低評分 {{value}}",
  "title.catalogFilters.sectionAbout": "作品資訊",
  "title.catalogFilters.originalLanguage": "原始語言",
  "title.catalogFilters.country": "國家/地區",
  "title.catalogFilters.studio": "製片公司",
  "title.catalogFilters.network": "播出平台",
  "title.catalogFilters.ageRating": "分級",
  "title.catalogFilters.sectionDates": "日期",
  "title.catalogFilters.addDate": "新增日期",
  "title.catalogFilters.dateRelease": "發行",
  "title.catalogFilters.dateDigitalRelease": "數位發行",
  "title.catalogFilters.dateFirstAired": "首播",
  "title.catalogFilters.dateEpisodeAired": "劇集播出",
  "title.catalogFilters.dateAdded": "新增日期",
  "title.catalogFilters.sectionFiles": "檔案",
  "title.catalogFilters.resolution": "解析度",
  "title.catalogFilters.hdrFormat": "HDR 格式",
  "title.catalogFilters.audioCodec": "音訊編解碼器",
  "title.catalogFilters.sectionLibrary": "我的媒體庫",
  "title.catalogFilters.qualityProfile": "品質設定檔",
  "title.catalogFilters.minimumAvailability": "最低可用狀態",
  "title.catalogFilters.seasonsMonitored": "已監控的季",
  "title.catalogFilters.episodesMonitored": "已監控的劇集",
  "title.catalogFilters.monitoredAll": "全部",
  "title.catalogFilters.monitoredSome": "部分",
  "title.catalogFilters.monitoredNone": "無",
  "title.catalogFilters.hasMissingSeason": "缺少某季",
  "title.catalogFilters.releaseGroup": "發布組",
  "title.catalogFilters.sectionNumbers": "大小與數量",
  "title.catalogFilters.addNumber": "新增大小或數量",
  "title.catalogFilters.sizeOnDisk": "磁碟占用",
  "title.catalogFilters.averageEpisodeSize": "平均單集大小",
  "title.catalogFilters.seasonCount": "季數",
  "title.catalogFilters.episodeProgress": "磁碟上的劇集",
  "title.catalogFilters.runtime": "片長",
  "title.catalogFilters.sectionText": "文字",
  "title.catalogFilters.addText": "新增文字",
  "title.catalogFilters.textTitle": "標題",
  "title.catalogFilters.textPath": "路徑",
  "title.catalogFilters.textFileName": "檔案名稱",
  "savedFilters.mine": "我儲存的篩選",
  "savedFilters.manage": "管理",
  "savedFilters.loadFailed": "無法載入已儲存的篩選。",
  "savedFilters.none": "不使用已儲存的篩選",
  "savedFilters.defaultMarker": "預設",
  "savedFilters.save": "儲存篩選",
  "savedFilters.saveTitle": "儲存這些篩選",
  "savedFilters.saveHint":
    "已儲存的篩選只有你看得到，在你登入的任何裝置上都可使用。",
  "savedFilters.namePlaceholder": "篩選名稱",
  "savedFilters.openWithThis": "開啟此目錄時使用這些篩選",
  "savedFilters.keepView": "保留目前檢視和排序",
  "savedFilters.unsaved": "這些篩選有未儲存的變更。",
  "savedFilters.update": "更新",
  "savedFilters.saveAsNew": "另存為新篩選",
  "savedFilters.revert": "還原",
  "savedFilters.saveFailed": "無法儲存篩選。",
  "savedFilters.title": "已儲存的篩選",
  "savedFilters.description":
    "你在任何頁面儲存的篩選。每個篩選都可用於能使用其條件的所有頁面。只有你看得到。",
  "savedFilters.restoreLast": "目錄沒有預設篩選時，以我上次的篩選和排序開啟",
  "savedFilters.restoreFailed": "無法儲存此設定。",
  "savedFilters.conditionCount": "條件：{{count}}",
  "savedFilters.noConditions": "無條件",
  "savedFilters.needsCondition": "請先設定至少一個篩選條件，然後再儲存。",
  "savedFilters.keepsView": "保留檢視和排序",
  "savedFilters.rename": "重新命名",
  "savedFilters.renameAria": "已儲存篩選的名稱",
  "savedFilters.confirmDelete": "刪除篩選",
  "savedFilters.defaultFailed": "無法變更預設篩選。",
  "savedFilters.deleteFailed": "無法刪除篩選。",
  "savedFilters.empty": "你還沒有已儲存的篩選。可在任何頁面的篩選面板中儲存。",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "此篩選的條件或值超過單一篩選允許的數量。",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG": "篩選值過長。",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "請從清單中選擇評分來源。",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "請檢查此篩選中的數字：每項都需要填寫，不能是負數，範圍必須由小到大。",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "請檢查此篩選中的日期：每項都需要有效的日期或天數，範圍必須由早到晚。",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "請輸入已儲存篩選的名稱。",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG": "已儲存篩選的名稱過長。",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN": "此處已有同名的已儲存篩選。",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "此處已儲存的篩選已達上限。請先刪除一個再儲存。",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND": "該已儲存篩選已不存在。",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE": "此篩選過大，無法儲存。",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID": "此篩選內容無效，無法儲存。",
  "filterBuilder.listIncomplete": "此清單不完整：僅顯示前 2,000 個值。",
  "title.catalogFilters.unknownProfile": "未知設定檔",
  "savedFilters.unreadable": "由較新版本的 Scryer 儲存，無法在此套用。",
  "discovery.originalTitle": "原始標題",
  "savedFilters.openDiscoverWithThis": "開啟探索時使用這些篩選",
  "pageFilters.button": "過濾器",
  "pageFilters.clearAll": "全部清除",
  "pageFilters.sectionItem": "項目",
  "pageFilters.itemType": "項目類型",
  "pageFilters.itemMovie": "電影",
  "pageFilters.itemEpisode": "單集",
  "pageFilters.itemSpecial": "特別篇",
  "pageFilters.sectionEntry": "條目",
  "pageFilters.entryKind": "條目類型",
  "pageFilters.kindSeriesPremiere": "系列首播",
  "pageFilters.kindSeasonPremiere": "季首播",
  "pageFilters.kindSeasonFinale": "季完結篇",
  "pageFilters.kindSpecial": "特別篇",
  "pageFilters.episodeTitle": "集標題",
  "pageFilters.sectionEvent": "事件",
  "pageFilters.startedBy": "發起者",
  "pageFilters.actorUser": "使用者",
  "pageFilters.actorAnonymous": "匿名",
  "pageFilters.actorSystem": "系統",
  "pageFilters.eventTime": "事件時間",
  "pageFilters.addEventTime": "新增事件時間",
  "savedFilters.openPageWithThis": "開啟此頁面時使用這些篩選",
  "savedFilters.notApplicable": "此篩選只涵蓋你在這裡看不到的媒體類型。",
  "error.reason.INTERFACE_FILTER_BLANK": "篩選項目不能是空白。",
  "title.catalogFilters.minimumAge": "最低年齡",
  "title.catalogFilters.certificationLevel": "分級等級",
  "unit.years": "歲",
  "filterBuilder.choose": "選擇",
  "savedFilters.skippedHere": "此處不適用的條件：{{count}}",
  "savedFilters.savedOn": "儲存於{{page}}",
  "savedFilters.defaultFor": "預設用於：",
  "error.reason.IMPORT_DISC_TITLE_UNCLEAR":
    "光碟沒有說明哪個標題是正片。請在手動匯入中檢查。",
  "error.reason.IMPORT_DISC_STREAMS_UNCLEAR":
    "正片的音軌和字幕軌在光碟的各個部分並不相同，或者其中一條無法保留。請在手動匯入中檢查。",
  "error.reason.IMPORT_DISC_SCRAMBLED": "光碟仍受複製保護，因此無法讀取。",
  "error.reason.IMPORT_DISC_NAVIGATION_INCOMPLETE":
    "光碟的索引或其中一個播放清單遺失或無法讀取。",
  "error.reason.IMPORT_DISC_MULTI_ANGLE":
    "此光碟上的正片有多個攝影機角度。請在手動匯入中檢查。",
  "error.reason.IMPORT_DISC_BDJ_UNRESOLVED":
    "此光碟透過 Java 程式啟動標題，因此無法自動找到正片。請在手動匯入中檢查。",
  "error.reason.IMPORT_DISC_STILL_OR_INTERACTIVE":
    "此光碟上僅有的長標題會停在靜止畫面或等待輸入。",
  "error.reason.IMPORT_DISC_FORMAT_UNSUPPORTED":
    "此光碟不是 Blu-ray 或 DVD。只有 Blu-ray 和 DVD 光碟可以轉換為電影檔案。",
  "error.reason.IMPORT_DISC_REMUX_QUEUED":
    "正在將光碟轉換成影片檔案。完成後匯入會繼續。",
  "error.reason.IMPORT_DISC_REMUX_ENDED":
    "光碟未能轉換成影片檔案：複製在完成前就結束了。請在手動匯入中檢查，重新複製或選擇其他標題。",
  "error.reason.IMPORT_DISC_NO_REMUX_POLICY":
    "此標題的品質配置沒有轉碼配置，因此無法將光碟轉換成影片檔案。請在品質配置中選擇一個，或在手動匯入中檢查。",
  "error.reason.IMPORT_DISC_TRANSCODING_DISABLED":
    "此下載是光碟資料夾，而此伺服器已關閉轉碼，因此無法將其轉換成影片檔案。下載會保留以供檢查。",
  "error.reason.IMPORT_DISC_SEAM_UNALIGNED":
    "此光碟正片的某個部分無法從其片段中乾淨地切出。請在手動匯入中檢查。",
  "error.reason.IMPORT_DISC_LAYOUT_TOO_LARGE":
    "此光碟的正片分成的片段數量超過 Scryer 能作為一個來源讀取的上限。請在手動匯入中檢查。",
  "error.reason.IMPORT_DISC_DOLBY_VISION_UNCLEAR":
    "此光碟的正片帶有杜比視界，但 Scryer 無法判斷由哪個串流承載，因此未複製光碟。請在手動匯入中檢查。",
  "error.reason.IMPORT_DISC_DOLBY_VISION_NEEDS_REMUX":
    "此光碟的正片帶有杜比視界，而此標題的轉碼配置會導致其遺失：它只轉換音訊，或以無法保留杜比視界的設定編碼視訊。請選擇使用 SVT-AV1 或 libaom 編碼 10 位元 AV1、或使用 x265 編碼 10 位元 HEVC 的轉碼配置，或只複製的轉碼配置，或在手動匯入中檢查。",
  "error.reason.IMPORT_DISC_OTHER_TITLE_QUEUED":
    "此下載的另一個標題已在為本次匯入轉換成影片檔案。此選擇未被使用：請等待該轉換完成或將其取消，然後重新選擇。",
  "error.reason.IMPORT_DISC_TITLE_ALREADY_PLACED":
    "此下載的光碟已將一個電影檔案放入媒體庫，因此不會再從中複製其他標題。媒體庫中的檔案會保留。",
  "error.reason.IMPORT_INCUMBENT_PLACED_BY_THIS_DOWNLOAD":
    "此下載已將這部電影放入媒體庫，因此未再次匯入從其光碟複製的標題。媒體庫中的檔案已保留。",
  "error.reason.IMPORT_EPISODE_TITLE_NAMES_ANOTHER_EPISODE":
    "檔案編號指向一集，但檔案名稱帶有本劇另一集的標題。請在手動匯入中指定正確的集數。",
  "error.reason.IMPORT_DESTINATION_PARENT_CHANGED":
    "放置檔案時目標資料夾發生了變化，因此該檔案未加入媒體庫。匯入將會重試。",
  "error.reason.IMPORT_REPORTED_SOURCE_IS_LIBRARY_FILE":
    "下載用戶端回報的檔案已屬於媒體庫中的另一部作品。未匯入任何內容，檔案保留在原處。",
  "error.reason.IMPORT_REPORTED_SOURCE_IN_RECYCLE_FOLDER":
    "下載用戶端回報的檔案位於資源回收資料夾中。未匯入任何內容，檔案保留在原處。",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "此作品沒有該品質設定檔，或該品質設定檔已對此作品關閉。",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "該檔案的目標位置已為此作品的另一個品質設定檔保留，因此此下載將等待手動匯入。",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "將被取代的媒體庫檔案為此作品的另一個品質設定檔保留，因此維持原狀。",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "這屬於此作品的另一個品質設定檔。請重新載入頁面後再試。",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "該待尋項目屬於另一個作品。請重新載入頁面後再試。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "無法移除此品質設定檔，因為某個媒體庫在其主品質設定檔以外新增了它，或某個作品為它保留了檔案。",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "重新命名模板把 {quality_profile} 或包含它的選用分組緊接在點號之後。請改為在它前面加空格或短橫線。",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "此媒體庫新增了品質設定檔，因此其重新命名模板必須包含 {quality_profile}。請將該標記加入模板，然後再次儲存。",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "這些檔案屬於此作品的不同品質設定檔，因此無法在其中選出一個主要檔案。",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "此合併會帶入目標作品的媒體庫未新增的品質設定檔的檔案。請先將該品質設定檔新增到目標媒體庫。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "磁碟上已有另一個檔案使用了此檔案在該品質設定檔下會得到的名稱。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "移動期間檔案有所變更，因此沒有移動任何內容。請重試。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "此作品沒有該品質設定檔，或該品質設定檔已對此作品關閉。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "重新命名檔案失敗。檔案保持原狀。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "無法為該品質設定檔下的此檔案規劃名稱。請檢查媒體庫的重新命名模板。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "此檔案已屬於該品質設定檔。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "該品質設定檔將檔案存放在另一個根資料夾中，目前尚不支援將檔案移動到那裡。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "此檔案與另一部作品的連結電影共用，因此無法移動到另一個品質設定檔。",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "此媒體庫已新增該品質設定檔。",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "找不到該品質設定檔。請重新載入頁面後重試。",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND": "找不到媒體庫。",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED": "無法在此變更主品質設定檔。",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "替換檔案所屬的品質設定檔與它要替換的檔案不同。",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "這已經是媒體庫的主品質設定檔。請選擇其他設定檔。",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "每個品質設定檔的檔案都位於作品的資料夾中，因此重新命名模板必須包含 {quality_profile} 才能讓它們各有名稱。請將該標記加入模板，然後重試。",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "將品質設定檔的檔案存放在另一個根資料夾中的功能尚未提供。",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND": "找不到作品。",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "此作品的媒體庫未新增該品質設定檔。",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "此作品使用其他品質設定檔代替該品質設定檔。",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "一次選取的作品過多，無法同時變更。請減少所選作品後重試。",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "該品質設定檔未新增到此作品的媒體庫。請重新載入頁面後重試。",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE": "該品質設定檔已不存在。",
  "qualityProfiles.addedFallback": "附加品質設定檔",
  "qualityProfiles.mainFallback": "主品質設定檔",
  "qualityProfiles.wanted": "想要",
  "qualityProfiles.noFileYet": "尚無檔案。",
  "qualityProfiles.moveAction": "移動到另一個品質設定檔",
  "qualityProfiles.import.asDownloaded": "依下載內容",
  "qualityProfiles.import.fileLabel": "{{file}} 的品質設定檔",
  "qualityProfiles.library.addLabel": "新增品質設定檔",
  "qualityProfiles.library.empty":
    "沒有附加品質設定檔。作品只保留主品質設定檔的檔案。",
  "qualityProfiles.library.heading": "附加品質設定檔",
  "qualityProfiles.library.help":
    "此媒體庫中的作品也會為這裡新增的每個品質設定檔各保留一個檔案，與主檔案一起放在作品的資料夾中。重新命名模板必須包含 {quality_profile}。",
  "qualityProfiles.library.openRenaming": "開啟重新命名模板",
  "qualityProfiles.library.loadFailed": "無法載入附加品質設定檔。",
  "qualityProfiles.library.profileLabel": "品質設定檔",
  "qualityProfiles.library.remove": "移除 {{name}}",
  "qualityProfiles.library.removeDescription":
    "作品將停止搜尋 {{name}}。它的待尋項目和待處理版本會被取消，仍在進行的下載會等待手動匯入。已為它保留的檔案仍留在磁碟上；不會刪除任何內容。日後再次新增它時，這些檔案不會重新歸入它。",
  "qualityProfiles.library.removeTitle": "要移除此品質設定檔嗎？",
  "qualityProfiles.library.saveFailed": "無法儲存附加品質設定檔。",
  "qualityProfiles.merge.blockedHeading":
    "這些檔案屬於目標作品的媒體庫未新增的品質設定檔：",
  "qualityProfiles.merge.planItemBlocked":
    "屬於目標作品的媒體庫未新增的品質設定檔。",
  "qualityProfiles.merge.unnamedFile": "未命名檔案",
  "qualityProfiles.move.arrivedAsAdditional":
    "該品質設定檔已有主要檔案，因此此檔案作為附加檔案保留。",
  "qualityProfiles.move.confirm": "移動",
  "qualityProfiles.move.description":
    "選擇 {{file}} 所屬的品質設定檔。檔案會相應重新命名。",
  "qualityProfiles.move.destination": "品質設定檔",
  "qualityProfiles.move.done": "{{file}} 現在屬於 {{name}}。",
  "qualityProfiles.move.failed": "無法移動檔案。",
  "qualityProfiles.move.leftPrimary": "{{name}} 現在沒有主要檔案。",
  "qualityProfiles.move.nothingDeleted":
    "不會刪除任何內容。只會變更此檔案的品質設定檔和名稱。",
  "qualityProfiles.move.title": "移動到另一個品質設定檔",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "此作品沒有品質設定檔 {{name}}，或該品質設定檔已對此作品關閉。",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "此作品沒有品質設定檔 {{name}}，或該品質設定檔已對此作品關閉。",
  "qualityProfiles.title.help":
    "選擇此作品為哪些已新增的品質設定檔保留檔案。主品質設定檔一律適用。",
  "qualityProfiles.title.keepFiles": "為 {{name}} 保留檔案",
  "qualityProfiles.newTitle.mainAlwaysOn": "一律開啟",
  "qualityProfiles.newTitle.help":
    "作品會連同其主品質設定檔和媒體庫加入的每個設定檔一併加入，並為每個設定檔保留一個檔案。關閉不需要保留檔案的設定檔。",
  "qualityProfiles.newTitle.heading": "此作品保留檔案的品質設定檔",
  "qualityProfiles.title.fromLibrary": "來自媒體庫",
  "qualityProfiles.searchResults.filterLabel": "顯示結果",
  "qualityProfiles.mainBadge": "主",
  "qualityProfiles.autoSearch.forProfile": "搜尋 {{name}}",
  "qualityProfiles.autoSearch.menuLabel": "選擇要搜尋的品質設定檔",
  "qualityProfiles.title.offConfirm": "關閉",
  "qualityProfiles.title.offDescription":
    "此作品將停止搜尋 {{name}}。此作品針對它的待尋項目和待處理版本會被取消，仍在進行的下載會等待手動匯入。你可以隨時重新開啟。",
  "qualityProfiles.title.offTitle": "要為此作品關閉 {{name}} 嗎？",
  "qualityProfiles.title.ownChoice": "已為此作品設定",
  "qualityProfiles.title.saveFailed": "無法儲存品質設定檔選擇。",
  "qualityProfiles.title.useLibrary": "使用媒體庫設定",
  "rename.blocked.episodeOutsideOrder":
    "此檔案包含在該影集的集數順序中沒有編號的一集，因此保留目前名稱。",
  "rename.blocked.episodeTypeUnknown":
    "此檔案包含此版本的 Scryer 無法識別其類型的集數，因此保留目前名稱。",
  "rename.blocked.qualityProfileNamesUnavailable":
    "無法讀取此作品的品質設定檔名稱，因此其檔案保留目前名稱。",
  "settings.renameFunctionQualityProfileTitle": "品質設定檔",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile} 是檔案所屬的已新增品質設定檔的名稱，主設定檔則為空，因此該分組不會出現在主檔案名稱中。設有附加品質設定檔的媒體庫需要此標記。",
  "settings.renameTokenQualityProfile": "品質設定檔（僅限附加設定檔）",
  "wanted.decision.heldForOtherProfile": "為另一個品質設定檔保留",
  "notifications.title": "通知",
  "notifications.titleWithCount": "通知（{{count}}）",
  "notifications.empty": "目前沒有內容",
  "notifications.emptyHint": "已關閉的訊息和轉到後臺的工作會顯示在這裡。",
  "notifications.background": "後臺執行中",
  "notifications.recent": "最近",
  "notifications.clearAll": "全部清除",
  "transcoding.title": "轉碼",
  "transcoding.disabledByEnvironment":
    "此伺服器的託管方已透過 {{variable}} 關閉轉碼，無法在 Scryer 中開啟。",
  "transcoding.refusal.disabledByEnvironment": "此伺服器的託管方已關閉轉碼。",
  "transcoding.tab.settings": "設定",
  "transcoding.tab.profiles": "配置",
  "transcoding.localWorker.machineName": "本機",
  "transcoding.localWorker.heading": "本機的工作節點",
  "transcoding.localWorker.notStarted": "尚未啟動",
  "transcoding.localWorker.restartingAt": "將於 {{time}} 重新啟動。",
  "transcoding.localWorker.restart": "重新啟動工作節點",
  "transcoding.localWorker.restartStarted": "工作節點正在重新啟動。",
  "transcoding.localWorker.restartConfirmTitle": "重新啟動工作節點？",
  "transcoding.localWorker.restartConfirm":
    "它正在處理一個工作。該工作會回到佇列並從頭開始。",
  "transcoding.localWorker.exit.ended": "已停止。",
  "transcoding.localWorker.exit.usage":
    "已停止：它拒絕了 Scryer 啟動它時使用的參數。",
  "transcoding.localWorker.exit.stateUnusable":
    "已停止：無法使用其狀態資料夾。",
  "transcoding.localWorker.exit.scratchUnusable":
    "已停止：無法使用其暫存資料夾。",
  "transcoding.localWorker.exit.scratchLocked":
    "已停止：另一個工作節點程序正在使用其暫存資料夾。",
  "transcoding.localWorker.exit.notEnrolled": "已停止：它未在 Scryer 註冊。",
  "transcoding.localWorker.exit.refused": "已停止：Scryer 拒絕了它。",
  "transcoding.localWorker.exit.coreNotTrusted":
    "已停止：回應的 Scryer 不是它所註冊的那一個。",
  "transcoding.localWorker.exit.failed":
    "發生錯誤後已停止。詳細資訊請見 Scryer 日誌。",
  "transcoding.localWorker.exit.killed":
    "被強制停止。詳細資訊請見 Scryer 日誌。",
  "transcoding.localWorker.exit.linkTimeout":
    "Scryer 已將其停止：它未在時限內回應連線。",
  "transcoding.localWorker.exit.startFailed":
    "無法啟動。詳細資訊請見 Scryer 日誌。",
  "transcoding.local.enabledHelp":
    "在這台機器上執行轉碼工作。開啟後會安裝 Scryer 的轉碼工作程序和 ffmpeg，每個版本在使用前都會經過驗證。關閉後會將它們移除。",
  "transcoding.local.enableTitle": "在這台機器上轉碼？",
  "transcoding.local.enableDescription":
    "要在這台機器上轉碼，Scryer 需要安裝額外的軟體：它的轉碼工作程序和 ffmpeg。",
  "transcoding.local.enableConfirm": "安裝並開啟",
  "transcoding.local.disableTitle": "停止在這台機器上轉碼？",
  "transcoding.local.disableDescription":
    "關閉這台機器上的轉碼會移除已安裝的軟體。正在其上執行的工作會停止並回到佇列，等待其他工作節點後從頭開始。",
  "transcoding.local.disableConfirm": "關閉並移除",
  "transcoding.local.autoUpdateOffTitle": "關閉自動更新？",
  "transcoding.local.autoUpdateOffDescription":
    "關閉更新後，Scryer 將無法更新此軟體以修補漏洞。",
  "transcoding.local.autoUpdateOffConfirm": "關閉更新",
  "transcoding.local.autoUpdateHelp":
    "轉碼工作程序和 ffmpeg 發布新版本時自動安裝。新版本通過驗證前，會繼續使用已安裝的版本。",
  "transcoding.local.removing": "正在移除已安裝的軟體…",
  "transcoding.local.installNow": "立即安裝",
  "transcoding.managedFfmpeg.unavailable": "此平台沒有 Scryer 的 ffmpeg 組建。",
  "transcoding.managedFfmpeg.notInstalled": "未安裝。",
  "transcoding.managedFfmpeg.installed": "已安裝：{{version}}",
  "transcoding.managedFfmpeg.updateAvailable": "版本 {{version}} 可供使用。",
  "transcoding.managedFfmpeg.upToDate": "已是最新版本。",
  "transcoding.managedFfmpeg.notChecked": "尚未檢查更新。",
  "transcoding.managedFfmpeg.lastChecked": "上次檢查：{{time}}。",
  "transcoding.managedFfmpeg.check": "檢查更新",
  "transcoding.managedFfmpeg.outdated":
    "Scryer 的 ffmpeg {{installed}} 過舊，無法讀取光碟、顯示光碟選單或產生預覽。它仍會執行其他轉碼。如需處理光碟，請升級至 {{required}}。",
  "transcoding.managedFfmpeg.phase.verifying": "正在驗證版本 {{version}}…",
  "transcoding.managedFfmpeg.phase.downloading":
    "正在下載 {{version}}：{{downloaded}} / {{total}}",
  "transcoding.managedFfmpeg.phase.unpacking": "正在解壓縮 {{version}}…",
  "transcoding.managedFfmpeg.lastFailure":
    "上次嘗試失敗（{{time}}）：{{reason}}",
  "transcoding.managedFfmpeg.autoUpdate": "自動更新",
  "transcoding.managedFfmpeg.enabled": "在這台機器上轉碼",
  "transcoding.refusal.managedFfmpegHostTooSmall":
    "這台機器是小型主機，因此只在遠端工作節點和 SSH 主機上轉碼。",
  "transcoding.refusal.managedFfmpegNotInstalled":
    "尚未安裝 Scryer 的 ffmpeg。",
  "transcoding.refusal.managedFfmpegPlatformUnsupported":
    "此平台沒有 Scryer 的 ffmpeg 組建。",
  "transcoding.refusal.managedFfmpegInstallInProgress":
    "Scryer 的 ffmpeg 正在安裝或更新。",
  "transcoding.refusal.managedFfmpegAlreadyInstalled":
    "Scryer 的 ffmpeg 已安裝。請透過更新來更換。",
  "transcoding.refusal.managedFfmpegNoUpdate":
    "沒有已知的較新版 Scryer ffmpeg。",
  "transcoding.refusal.managedFfmpegReleaseUnreachable":
    "無法下載 ffmpeg 版本。請稍後再試。",
  "transcoding.refusal.managedFfmpegSignatureInvalid":
    "無法驗證 ffmpeg 版本的簽章，因此未安裝任何內容。",
  "transcoding.refusal.managedFfmpegManifestInvalid":
    "Scryer 無法讀取 ffmpeg 版本的清單，因此未安裝任何內容。",
  "transcoding.refusal.managedFfmpegArchiveMismatch":
    "下載的 ffmpeg 壓縮檔與其版本不符，因此未安裝任何內容。",
  "transcoding.refusal.managedFfmpegArchiveUnsafe":
    "ffmpeg 壓縮檔含有不安全的項目，因此未安裝任何內容。",
  "transcoding.refusal.managedFfmpegBinaryMismatch":
    "壓縮檔中的 ffmpeg 與其版本不符，因此未安裝任何內容。",
  "transcoding.refusal.managedFfmpegWriteFailed":
    "無法在這部電腦上儲存 Scryer 的 ffmpeg。",
  "transcoding.refusal.managedFfmpegVerificationNotCompiled":
    "此 Scryer 組建無法驗證 ffmpeg 版本，因此不會安裝任何版本。",
  "transcoding.managedFfmpeg.binaryMissing":
    "此版本的二進位檔遺失。重新安裝後即可再次使用 Scryer 的 ffmpeg。",
  "transcoding.refusal.managedFfmpegGlibcTooOld":
    "此 Scryer 的 ffmpeg 建置需要 glibc {{required}} 或更新版本，但這部電腦的 glibc 為 {{host}}，因此未安裝任何項目。",
  "transcoding.refusal.managedFfmpegNewBinaryDidNotRun":
    "Scryer 的 ffmpeg {{version}} 已下載，但無法執行，因此未安裝。",
  "transcoding.refusal.managedFfmpegNewBinaryDidNotRunKept":
    "Scryer 的 ffmpeg {{version}} 已下載，但無法執行，因此未啟用。繼續使用 {{kept}}。",
  "transcoding.refusal.managedFfmpegNewBinaryTooOld":
    "Scryer 的 ffmpeg {{version}} 已下載，但回報的版本低於 Scryer 所需，因此未安裝。",
  "transcoding.refusal.managedFfmpegNewBinaryTooOldKept":
    "Scryer 的 ffmpeg {{version}} 已下載，但回報的版本低於 Scryer 所需，因此未啟用。繼續使用 {{kept}}。",
  "transcoding.refusal.managedFfmpegInstallFailed":
    "無法安裝 Scryer 的 ffmpeg。詳細資訊請查看伺服器記錄檔。",
  "transcoding.refusal.managedFfmpegRemoveFailed":
    "無法移除 Scryer 的 ffmpeg。Scryer 稍後會重試。",
  "transcoding.managedWorker.heading": "轉碼工作程序",
  "transcoding.managedWorker.binaryMissing":
    "此版本的工作程序已遺失。請重新安裝，以便在這台電腦上再次轉碼。",
  "transcoding.managedWorker.unavailable": "此平台沒有轉碼工作程序的建置。",
  "transcoding.managedWorker.outdated":
    "工作程序 {{installed}} 比此版本 Scryer 所需的 {{required}} 舊，因此不會啟動。請安裝 {{required}} 以在本機轉碼。",
  "transcoding.refusal.managedWorkerNotInstalled": "轉碼工作程序尚未安裝。",
  "transcoding.refusal.localWorkerSwitchedOff":
    "本機轉碼已關閉，因此沒有可重新啟動的工作節點。",
  "transcoding.refusal.localWorkerNoScratch":
    "Scryer 沒有用於轉碼的暫存資料夾，因此本機的工作節點無法執行。",
  "transcoding.refusal.managedWorkerInstallInProgress":
    "轉碼工作程序的安裝或更新已在進行中。",
  "transcoding.refusal.managedWorkerAlreadyInstalled":
    "轉碼工作程序已安裝。請使用更新來變更它。",
  "transcoding.refusal.managedWorkerNoUpdate": "沒有已知的轉碼工作程序新版本。",
  "transcoding.refusal.managedWorkerReleaseUnreachable":
    "無法下載轉碼工作程序的版本。請稍後再試。",
  "transcoding.refusal.managedWorkerSignatureInvalid":
    "無法驗證轉碼工作程序版本的簽章，因此未安裝任何內容。",
  "transcoding.refusal.managedWorkerManifestInvalid":
    "Scryer 無法讀取轉碼工作程序版本的資訊清單，因此未安裝任何內容。",
  "transcoding.refusal.managedWorkerArchiveMismatch":
    "下載的轉碼工作程序封存檔與其版本不符，因此未安裝任何內容。",
  "transcoding.refusal.managedWorkerArchiveUnsafe":
    "轉碼工作程序封存檔包含不安全的項目，因此未安裝任何內容。",
  "transcoding.refusal.managedWorkerBinaryMismatch":
    "轉碼工作程序封存檔中的某個程式與其版本不符，因此未安裝任何內容。",
  "transcoding.refusal.managedWorkerWriteFailed":
    "無法在這台電腦上儲存轉碼工作程序。",
  "transcoding.refusal.managedWorkerVerificationNotCompiled":
    "此 Scryer 建置無法驗證轉碼工作程序的版本，因此不會安裝。",
  "transcoding.refusal.managedWorkerGlibcTooOld":
    "此轉碼工作程序建置需要 glibc {{required}} 或更新版本，而這台電腦為 glibc {{host}}，因此未安裝任何內容。",
  "transcoding.refusal.managedWorkerInstallFailed":
    "無法安裝轉碼工作程序。詳細資訊請查看伺服器記錄。",
  "transcoding.refusal.managedWorkerRemoveFailed":
    "無法移除轉碼工作程序。Scryer 稍後會重試。",
  "transcoding.refusal.managedWorkerNewBinaryDidNotRun":
    "已下載轉碼工作程序 {{version}}，但無法執行，因此未安裝。",
  "transcoding.refusal.managedWorkerNewBinaryDidNotRunKept":
    "已下載轉碼工作程序 {{version}}，但無法執行，因此未使用。繼續使用 {{kept}}。",
  "transcoding.refusal.managedWorkerNewBinaryWrongVersion":
    "已下載轉碼工作程序 {{version}}，但它回報了不同的版本，因此未安裝。",
  "transcoding.refusal.managedWorkerNewBinaryWrongVersionKept":
    "已下載轉碼工作程序 {{version}}，但它回報了不同的版本，因此未使用。繼續使用 {{kept}}。",
  "transcoding.settings.addWindow": "新增時段",
  "transcoding.settings.allowedAlways": "現在可以執行轉碼。",
  "transcoding.settings.allowedUntil": "現在可以執行轉碼，直到 {{time}}。",
  "transcoding.settings.blockedOutsideWindow": "現在不在轉碼排程內。",
  "transcoding.settings.blockedPaused": "轉碼已暫停。",
  "transcoding.settings.blockedUntil": "在 {{time}} 之前不在轉碼排程內。",
  "transcoding.settings.noWindows": "沒有時段：轉碼可以隨時執行。",
  "transcoding.settings.paused": "暫停轉碼",
  "transcoding.settings.pausedHelp":
    "正在進行的編碼會暫停，排隊的編碼會等待，直到你關閉此項。",
  "transcoding.settings.removeWindow": "移除時段",
  "transcoding.settings.saved": "轉碼設定已儲存。",
  "transcoding.settings.schedule": "排程",
  "transcoding.settings.scheduleHelp":
    "轉碼只在這些時段內執行，依此實例的本地時間計算。可以為工作節點另設排程。",
  "transcoding.settings.windowEnd": "結束",
  "transcoding.settings.windowHelp":
    "結束時間不晚於開始時間的時段會跨過午夜；開始和結束相同表示從開始起整整 24 小時。",
  "transcoding.settings.windowStart": "開始",
  "transcoding.settings.windowStartFor": "時段 {{number}} 的開始",
  "transcoding.settings.windowEndFor": "時段 {{number}} 的結束",
  "transcoding.detailsFor": "{{name}} 的詳細資料",
  "transcoding.profile.audio": "音訊",
  "transcoding.profile.audioCopied": "音軌會原樣複製。",
  "transcoding.profile.deleteHelp": "將刪除此轉碼配置。此操作無法復原。",
  "transcoding.profile.deleteTitle": "刪除 {{name}}？",
  "transcoding.profile.empty": "還沒有轉碼配置。",
  "transcoding.profile.reportedBy": "回報者：{{machines}}。",
  "transcoding.profile.noToneMappingMachine":
    "尚無機器回報能將 HDR 轉換為 SDR；HDR 來源會等待，直到有機器可以轉換。",
  "transcoding.profile.new": "新增配置",
  "transcoding.profile.saved": "轉碼配置已儲存。",
  "transcoding.profile.video": "視訊",
  "transcoding.profile.videoCopied": "影片會原樣複製。",
  "transcoding.profile.title": "轉碼配置",
  "transcoding.profile.editTitle": "編輯轉碼配置",
  "transcoding.profile.usedBy": "使用者",
  "transcoding.profile.rules": "規則：",
  "transcoding.profile.notUsed": "未使用",
  "transcoding.profile.copiedUnchanged": "原樣複製",
  "transcoding.profile.customArguments": "自訂參數",
  "transcoding.profile.qualityValue": "品質 {{value}}",
  "transcoding.profile.nothingEncoded":
    "視訊和音訊都已關閉，此配置不會做任何改變。若要原樣複製光碟，請選擇重新封裝。",
  "transcoding.profile.kind.ENCODE": "編碼",
  "transcoding.profile.kind.REMUX": "重新封裝",
  "transcoding.profile.kindHelp.ENCODE": "重新編碼視訊、音訊或兩者。",
  "transcoding.profile.kindHelp.REMUX":
    "將藍光或 DVD 光碟複製成一個 MKV 檔案。不會重新編碼，其他檔案保持不動。",
  "transcoding.profile.videoOffHelp": "關閉時視訊原樣複製。",
  "transcoding.profile.audioOffHelp": "關閉時每條音軌原樣複製。",
  "transcoding.profile.appliesTo": "適用於",
  "transcoding.profile.blurayDiscs": "藍光或 DVD 光碟",
  "transcoding.profile.remuxDiscs": "複製成一個 MKV",
  "transcoding.profile.otherFiles": "其他所有檔案",
  "transcoding.profile.otherFilesLeft": "保持原樣",
  "transcoding.profile.discFirst": "首先",
  "transcoding.profile.discFirstValue": "主標題複製成一個 MKV",
  "transcoding.profile.discThen": "接著",
  "transcoding.profile.discThenEncode": "依上方設定編碼",
  "transcoding.profile.discThenRemux": "保持複製時的樣子，使用原始編解碼器",
  "transcoding.profile.discLpcm": "LPCM 音訊",
  "transcoding.profile.discLpcmValue": "儲存為 FLAC",
  "transcoding.field.output": "輸出",
  "transcoding.hardware.setByArguments": "由視訊參數決定",
  "transcoding.help.hardware":
    "優先使用 GPU 會在 GPU 上編碼，沒有 GPU 能接手工作時改用 CPU。必須使用 GPU 只會在 GPU 上編碼。",
  "transcoding.expert.videoArguments": "視訊參數",
  "transcoding.expert.audioArguments": "音訊參數",
  "transcoding.expert.commandLine": "命令列",
  "transcoding.expert.test": "測試",
  "transcoding.expert.testMachine": "測試機器",
  "transcoding.expert.noTestMachine":
    "沒有可供測試的機器。請開啟在這台機器上轉碼、新增 SSH 主機或連接工作節點。",
  "transcoding.expert.testPassed":
    "在 {{machine}} 上通過：{{seconds}} 秒處理 {{frames}} 個影格",
  "transcoding.expert.testFailed": "在 {{machine}} 上失敗",
  "transcoding.refusal.testNothingToTest": "請新增要測試的影片或音訊參數。",
  "transcoding.refusal.testMachineNotFound": "該工作節點已不存在。",
  "transcoding.refusal.testMachineNotConnected": "該工作節點未連線。",
  "transcoding.refusal.testMachineTooOld":
    "該工作節點的版本無法執行測試。請更新後再測試參數。",
  "transcoding.refusal.testMachineBusy":
    "該機器正在執行轉碼工作。請在工作完成後重試。",
  "transcoding.refusal.testMachineTesting": "該機器已在執行另一項測試。",
  "transcoding.refusal.testConnectionLost": "測試完成前工作節點已中斷連線。",
  "transcoding.refusal.testNoAnswer": "工作節點未回報測試的結束情況。",
  "transcoding.refusal.testMachineUnable":
    "工作節點無法執行測試：其 ffmpeg 或暫存資料夾無法使用。",
  "transcoding.refusal.testTimedOut": "測試未在時限內完成。",
  "transcoding.compare.action": "測試並目視檢查",
  "transcoding.compare.title": "與來源檔案比較",
  "transcoding.compare.description":
    "機器會複製檔案影片中的 30 秒，並以此表單目前的設定（無論是否已儲存）編碼該副本。兩者會在此同時播放。",
  "transcoding.compare.caveat": "這僅適用於部分格式，不保證適用於所有格式。",
  "transcoding.compare.titleField": "作品",
  "transcoding.compare.file": "檔案",
  "transcoding.compare.noFiles": "此作品沒有檔案。",
  "transcoding.compare.start": "開始位置",
  "transcoding.compare.run": "比較",
  "transcoding.compare.running": "正在複製並編碼該片段…",
  "transcoding.compare.failed": "比較未完成。",
  "transcoding.compare.source": "來源檔案",
  "transcoding.compare.encode": "編碼結果",
  "transcoding.compare.halfSize": "{{half}} · {{size}}",
  "transcoding.compare.play": "播放",
  "transcoding.compare.pause": "暫停",
  "transcoding.compare.position": "播放位置",
  "transcoding.compare.sideBySide": "並排",
  "transcoding.compare.dividerMode": "分隔線",
  "transcoding.compare.fullScreen": "全螢幕",
  "transcoding.compare.exitFullScreen": "結束全螢幕",
  "transcoding.compare.cannotPlay": "您的瀏覽器無法播放此檔案。",
  "transcoding.compare.loadFailed": "無法載入此檔案。",
  "transcoding.refusal.testNoVideoEncode":
    "此設定檔不會編碼影片，因此沒有可比較的內容。",
  "transcoding.refusal.testSourceNotPlayable":
    "比較無法顯示 {{codec}} 格式的來源影片。",
  "transcoding.refusal.testSourceDolbyVision":
    "比較無法顯示 Dolby Vision 設定 {{profile}}。",
  "transcoding.refusal.testStartOutOfRange":
    "開始位置必須在檔案範圍內，此檔案長 {{seconds}} 秒。",
  "transcoding.refusal.testMachineCannotEncode":
    "該機器沒有適用於此設定檔影片的編碼器。",
  "transcoding.refusal.testSourceChanged": "機器讀取檔案時，檔案發生了變更。",
  "transcoding.qualityProfile.help": "用轉碼配置轉換此品質配置取得的檔案。",
  "transcoding.qualityProfile.noProfiles": "還沒有轉碼配置。",
  "transcoding.qualityProfile.createProfile": "建立轉碼配置",
  "transcoding.qualityProfile.noTranscode": "不轉碼",
  "transcoding.qualityProfile.original": "原始檔案",
  "transcoding.original.placeholder": "選擇保留或刪除",
  "transcoding.qualityProfile.profile": "轉碼配置",
  "transcoding.qualityProfile.saved": "轉碼選擇已儲存。",
  "transcoding.original.KEEP": "保留原始檔案",
  "transcoding.original.DELETE": "刪除原始檔案",
  "transcoding.originalHelp.KEEP": "編碼進入媒體庫後，原始檔案會保留。",
  "transcoding.originalHelp.DELETE":
    "編碼經過驗證並進入媒體庫後，原始檔案會被移除；資源回收筒開啟時移入資源回收筒。對於光碟，如果其下載用戶端開啟了「移除已完成」，整個下載（包括花絮）會被永久刪除。種子會先完成做種。",
  "transcoding.mediaInfo.sectionSource": "編碼來源",
  "transcoding.mediaInfo.kind": "生成方式",
  "transcoding.mediaInfo.kind.TRANSCODE": "Scryer 轉碼",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE": "在 Scryer 之外完成的編碼",
  "transcoding.queue.action": "轉碼",
  "transcoding.queue.title": "轉碼此檔案",
  "transcoding.queue.description":
    "Scryer 會以你選擇的設定檔編碼此檔案，並在旁保留原始檔案，除非你選擇取代。",
  "transcoding.queue.pickProfile": "選擇設定檔",
  "transcoding.queue.replace": "取代原始檔案",
  "transcoding.queue.replaceHelp":
    "編碼結果放入媒體庫後，將依資源回收筒設定移除原始檔案。",
  "transcoding.queue.queued": "已加入轉碼佇列。",
  "transcoding.queue.retried": "已按轉碼設定檔的目前內容重新加入佇列。",
  "transcoding.queue.failed": "無法將轉碼加入佇列。",
  "transcoding.mediaInfo.originalReplaced": "原始檔案已被取代",
  "transcoding.mediaInfo.originalReplacedHelp":
    "此編碼所依據的檔案之後已被升級、取代或刪除。",
  "transcoding.mediaInfo.sourceFile": "來源檔案",
  "transcoding.mediaInfo.quality": "品質",
  "transcoding.record.button": "轉碼資訊",
  "transcoding.record.title": "轉碼資訊",
  "transcoding.record.description": "Scryer 製作此檔案時所用的內容。",
  "transcoding.record.none": "此檔案沒有儲存轉碼記錄。",
  "transcoding.record.sectionProfile": "設定檔設定",
  "transcoding.record.sectionChoices": "自動選擇",
  "transcoding.record.sectionInput": "編碼器輸入",
  "transcoding.record.sectionTool": "轉碼器",
  "transcoding.record.profile": "設定檔",
  "transcoding.record.revision": "修訂版本",
  "transcoding.record.videoEncoder": "視訊編碼器",
  "transcoding.record.rate": "位元率控制",
  "transcoding.record.rate.CRF": "CRF {{value}}",
  "transcoding.record.rate.CQ": "CQ {{value}}",
  "transcoding.record.rate.QUALITY": "品質 {{value}}",
  "transcoding.record.rate.BITRATE": "{{value}} kbps",
  "transcoding.record.preset": "速度預設",
  "transcoding.record.presetSource.PROFILE": "{{preset}}，由設定檔設定",
  "transcoding.record.presetSource.EFFORT_DEFAULT":
    "{{preset}}，編碼器針對該強度的預設值",
  "transcoding.record.hdr.SDR": "非 HDR",
  "transcoding.record.hdr.KEPT": "保留 HDR",
  "transcoding.record.hdr.KEPT_WITHOUT_METADATA":
    "保留 HDR，但不含母片中繼資料",
  "transcoding.record.hdr.TONE_MAPPED": "HDR 已轉換為 SDR",
  "transcoding.record.fields": "交錯掃描",
  "transcoding.record.fields.PROGRESSIVE": "逐行，保持不變",
  "transcoding.record.fields.SOFT_TELECINE": "帶下拉標記的電影，保持不變",
  "transcoding.record.fields.HARD_TELECINE":
    "經電視電影轉換的電影，反向轉換為電影影格率",
  "transcoding.record.fields.INTERLACED": "交錯，依圖場速率去交錯",
  "transcoding.record.fields.MIXED": "混合或不確定，依圖場速率去交錯",
  "transcoding.record.fields.UNKNOWN": "此版本未知",
  "transcoding.record.filmRate.APPLIED": "帶下拉標記的電影，已設為電影影格率",
  "transcoding.record.filmRate.UNKNOWN": "帶下拉標記的電影，此版本未知其結果",
  "transcoding.record.filmRate.KEPT.NO_FIRST_FRAME":
    "帶下拉標記的電影，保留來源時間：第一個影格沒有時間戳記",
  "transcoding.record.filmRate.KEPT.NO_TIME":
    "帶下拉標記的電影，保留來源時間：有一個影格沒有時間戳記",
  "transcoding.record.filmRate.KEPT.UNEVEN_STEP":
    "帶下拉標記的電影，保留來源時間：有一個影格的顯示時間不是 2 或 3 個圖場",
  "transcoding.record.filmRate.KEPT.OFF_RATE":
    "帶下拉標記的電影，保留來源時間：有一個影格不符合電影影格率",
  "transcoding.record.filmRate.KEPT.UNREAD":
    "帶下拉標記的電影，保留來源時間：無法讀取影格的時間戳記",
  "transcoding.record.filmRate.KEPT.OUT_OF_TIME":
    "帶下拉標記的電影，保留來源時間：讀取所有影格耗時過長",
  "transcoding.record.filmRate.KEPT.COMPARISON":
    "帶下拉標記的電影，保留來源時間：比較會保留來源時間",
  "transcoding.record.filmRate.KEPT.UNKNOWN":
    "帶下拉標記的電影，保留來源時間：此版本未知其原因",
  "transcoding.record.filmRate.atFrame": "{{reason}}（影格 {{frame}}）",
  "transcoding.record.bitDepth.SOURCE": "與來源相同",
  "transcoding.record.sourceBitDepth": "來源位元深度",
  "transcoding.record.bits": "{{count}} 位元",
  "transcoding.record.bits.one": "{{count}} 位元",
  "transcoding.record.notices": "未保留的內容",
  "transcoding.record.contentType": "內容類型",
  "transcoding.record.contentType.ANIME": "動漫",
  "transcoding.record.contentType.ANIMATION": "動畫",
  "transcoding.record.contentType.ACTION": "動作",
  "transcoding.record.contentType.STANDARD": "標準",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_FACET_ANIME":
    "位於動漫分類",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_EXTERNAL_ID":
    "有動漫目錄的 ID",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_TAG":
    "標記為動漫",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIME":
    "類型：動漫",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIMATION":
    "類型：動畫",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ACTION":
    "類型：動作",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_NO_SIGNAL":
    "沒有指向其他類型的資訊",
  "transcoding.record.tuning": "針對內容類型的設定",
  "transcoding.record.tuningChange":
    "{{setting}} 設為 {{after}}（表 {{version}}）",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_EXPERT_PROFILE":
    "無：專家設定檔的設定按原樣使用",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_ENCODER":
    "無：此編碼器沒有依內容類型選擇的設定",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_CONTENT":
    "已偵測到內容類型；未為其變更任何設定",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_BY_CONTENT_OFF":
    "無：此設定檔不依內容類型選擇設定",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NO_VIDEO_ENCODE":
    "無：影片按原樣複製",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_CONTENT_UNKNOWN":
    "無：該作品的內容類型未知",
  "transcoding.record.tuningSkipped": "已省略 {{setting}}：{{reason}}",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_NOT_SCRYER_FFMPEG":
    "執行端的 ffmpeg 不是 Scryer 的建置版本",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_FIELD_NOT_READ":
    "執行端不讀取此設定",
  "transcoding.record.tuningSetting.x265Tune": "x265 調校（tune）",
  "transcoding.record.tuningSetting.svtAv1VarianceBoostStrength":
    "SVT-AV1 變異數增強強度",
  "transcoding.record.argumentsCutByWorker":
    "工作節點縮短了此指令以符合報告的上限。",
  "transcoding.record.argumentsCutByScryer":
    "Scryer 執行的是完整指令；此紀錄為符合上限保存了縮短的版本。",
  "transcoding.record.origin.RUN_BY_SCRYER": "Scryer 實際執行的參數",
  "transcoding.record.origin.AWAITING_REPORT": "工作節點尚未回報其執行的參數",
  "transcoding.record.notReportedYet": "尚未回報",
  "transcoding.record.origin.NOT_REPORTED": "工作節點未回報此次執行的參數",
  "transcoding.record.notReported": "未回報",
  "transcoding.record.origin.REPORTED_BY_WORKER": "工作節點實際執行的參數",
  "transcoding.record.commandLine": "命令列",
  "transcoding.record.noArguments": "尚未記錄參數。",
  "transcoding.record.refused": "Scryer 無法產生參數（{{code}}）。",
  "transcoding.record.executor": "執行於",
  "transcoding.record.executor.SCRYER_FFMPEG": "Scryer 的 ffmpeg",
  "transcoding.record.executor.SSH_HOST": "SSH 主機",
  "transcoding.record.executor.REMOTE_WORKER": "遠端工作節點",
  "transcoding.record.encoderLibrary": "編碼器程式庫",
  "transcoding.record.ffmpegVersion": "ffmpeg 版本",
  "transcoding.record.ffmpegRelease": "ffmpeg 發行版本",
  "transcoding.record.distribution": "ffmpeg 建置",
  "transcoding.record.distribution.SCRYER_MANAGED":
    "由 Scryer 管理的 scryer-ffmpeg",
  "transcoding.record.distribution.SCRYER_FORK": "scryer-ffmpeg",
  "transcoding.record.forkReleaseTag": "scryer-ffmpeg 發行版本",
  "transcoding.record.forkLevel": "分支層級",
  "transcoding.field.audioAction": "音軌",
  "transcoding.field.bitDepth": "位元深度",
  "transcoding.field.bitratePerChannel": "每聲道位元率",
  "transcoding.field.channels": "聲道",
  "transcoding.field.effort": "編碼強度",
  "transcoding.field.format": "格式",
  "transcoding.field.hardware": "硬體",
  "transcoding.field.byContent": "依內容類型選擇編碼器設定",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "語言",
  "transcoding.field.level": "級別",
  "transcoding.field.lossless": "無損音訊",
  "transcoding.field.quality": "品質",
  "transcoding.field.qualityScale": "品質（1 到 10）",
  "transcoding.field.resolution": "解析度",
  "transcoding.help.effort": "強度越高，同等品質下檔案越小，但耗時越長。",
  "transcoding.help.byContent":
    "Scryer 會區分動漫、動畫與真人內容，並加入編碼器為該類畫面提供的調校。畫質、位元率和速度維持你的設定不變。",
  "transcoding.help.qualityScale": "10 為最高品質，檔案也最大。",
  "transcoding.help.resolution": "「與來源相同」會保留原始畫面尺寸。",
  "transcoding.help.simpleVideo":
    "在簡單等級，位元深度和編碼強度由 Scryer 選擇。",
  "transcoding.help.hdr":
    "轉換為 SDR 會把 HDR 來源轉為 SDR，並捨棄其 Dolby Vision；SDR 來源按原樣編碼。H.264 一律是 8 位元 SDR。",
  "transcoding.level.SIMPLE": "簡單",
  "transcoding.level.INTERMEDIATE": "中級",
  "transcoding.level.EXPERT": "專家",
  "transcoding.levelHelp.SIMPLE": "選擇一個品質預設，其餘由 Scryer 決定。",
  "transcoding.levelHelp.INTERMEDIATE":
    "將品質設為 1 到 10，並選擇 HDR、位元深度和編碼強度。",
  "transcoding.levelHelp.EXPERT": "自行撰寫 ffmpeg 參數。",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.videoFormat.H264": "H.264",
  "transcoding.resolution.SAME_AS_SOURCE": "與來源相同",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "高品質",
  "transcoding.qualityPreset.BALANCED": "均衡",
  "transcoding.qualityPreset.SMALL_FILE": "較小檔案",
  "transcoding.hdr.AUTOMATIC": "自動",
  "transcoding.hdr.TO_SDR": "轉換為 SDR",
  "transcoding.hdr.KEEP": "保留 HDR",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION": "保留 HDR，移除 Dolby Vision",
  "transcoding.bitDepth.TEN": "10 位元",
  "transcoding.bitDepth.EIGHT": "8 位元",
  "transcoding.bitDepth.SAME_AS_SOURCE": "與來源相同",
  "transcoding.effort.SLOW": "慢（檔案較小）",
  "transcoding.effort.NORMAL": "普通",
  "transcoding.effort.FAST": "快（檔案較大）",
  "transcoding.hardware.PREFER_GPU": "優先使用 GPU",
  "transcoding.hardware.GPU_ONLY": "必須使用 GPU",
  "transcoding.hardware.CPU_ONLY": "僅限 CPU",
  "transcoding.help.audioAction.CONVERT_EVERY_TRACK": "音軌編碼為 {{format}}。",
  "transcoding.help.audioAction.ADD_STEREO_TRACK":
    "保留原始音軌，並新增一條 {{format}} 立體聲音軌。",
  "transcoding.expert.argumentsBlank":
    "已開啟但沒有參數。請輸入 ffmpeg 參數，或將其關閉。",
  "transcoding.expert.needsPermission": "專家模式需要「{{permission}}」權限。",
  "transcoding.expert.videoArgumentsHelp":
    "請用 -c:v 指定編碼器，用 -vf 指定濾鏡。其他寫法（例如 -vcodec 或 -filter:v）會被拒絕。",
  "transcoding.expert.audioArgumentsHelp":
    "請用 -c:a 指定編碼器，用 -af 指定濾鏡。其他寫法（例如 -acodec 或 -filter:a）會被拒絕。",
  "transcoding.profile.confirmDiscardTitle": "放棄對此配置的變更？",
  "transcoding.profile.confirmDiscardDescription":
    "您對此配置未儲存的變更將會遺失。",
  "transcoding.gpu.dolbyVisionRefusedAutomatic":
    "GPU 編碼器無法寫入 Dolby Vision，因此選擇「必須使用 GPU」時，含 Dolby Vision 的媒體檔案會遭到拒絕。",
  "transcoding.gpu.byContentOnCpu":
    "僅在使用 SVT-AV1 或 x265 於 CPU 上編碼時生效。",
  "transcoding.gpu.eightBitOnCpu":
    "只有 CPU 編碼能輸出 8 位元，因此高於 8 位元的來源會在 CPU 上編碼。",
  "transcoding.gpu.eightBitRefused":
    "只有 CPU 編碼能輸出 8 位元，因此選擇「必須使用 GPU」時，高於 8 位元的來源會遭到拒絕。",
  "transcoding.gpu.dolbyVisionOnCpu":
    "GPU 編碼器無法寫入 Dolby Vision，因此含 Dolby Vision 的媒體檔案會在 CPU 上編碼。",
  "transcoding.gpu.dolbyVisionRefused":
    "GPU 編碼器無法寫入 Dolby Vision，因此選擇「必須使用 GPU」時，含 Dolby Vision 的媒體檔案會遭到拒絕。選擇「保留 HDR，移除 Dolby Vision」即可在 GPU 上編碼。",
  "transcoding.gpu.effortNvencOnly":
    "在 GPU 上，只有 NVIDIA 編碼器會使用編碼強度。",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "轉換每條音軌",
  "transcoding.audioAction.ADD_STEREO_TRACK": "新增立體聲音軌",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "立體聲",
  "transcoding.audioChannels.SAME_AS_SOURCE": "與來源相同",
  "transcoding.audioChannels.SURROUND_51": "5.1 環繞音效",
  "transcoding.lossless.KEEP": "保留無損音軌",
  "transcoding.lossless.CONVERT": "轉換無損音軌",
  "transcoding.audioLanguages.ALL": "所有語言",
  "transcoding.audioLanguages.ORIGINAL_AND_USER": "原始語言和偏好語言",
  "transcoding.refusal.audioBitrateNotOffered": "不提供該音訊位元率。",
  "transcoding.refusal.expertArguments":
    "這些 ffmpeg 參數不適用於此設定檔。請確認它們指定了設定檔的編碼器。",
  "transcoding.refusal.expertArgumentsNamed":
    "參數指定的 {{argument}} 不是此設定檔的編碼器。請用 -c:v 指定設定檔的編碼器。",
  "transcoding.refusal.expertText":
    "無法讀取 ffmpeg 參數。請關閉所有引號，且不要以反斜線結尾。",
  "transcoding.refusal.expertTextNamed":
    "無法在 {{argument}} 處讀取 ffmpeg 參數。請關閉所有引號，且不要以反斜線結尾。",
  "transcoding.refusal.expertTooLong": "ffmpeg 參數過長。請縮短。",
  "transcoding.refusal.expertTooLongNamed":
    "以 {{argument}} 開頭的參數過長。請縮短。",
  "transcoding.refusal.expertWord":
    "請移除多餘的字詞。輸出由 Scryer 自行寫入，因此每個字詞都必須是選項或選項的值。",
  "transcoding.refusal.expertWordNamed":
    "請移除 {{argument}}。輸出由 Scryer 自行寫入，因此每個字詞都必須是選項或選項的值。",
  "transcoding.refusal.expertOption":
    "請移除由 Scryer 自行設定或超出編碼範圍的選項。",
  "transcoding.refusal.expertOptionNamed":
    "請移除 {{argument}}。它由 Scryer 自行設定，或超出了編碼範圍。",
  "transcoding.refusal.expertNoValue": "有選項缺少值。請為它指定值或將它移除。",
  "transcoding.refusal.expertNoValueNamed":
    "請為 {{argument}} 指定值，或將它移除。",
  "transcoding.refusal.expertSpelling":
    "請用 -c:v 或 -c:a 指定編碼器，用 -vf 或 -af 指定濾鏡。",
  "transcoding.refusal.expertSpellingNamed":
    "請依接受的形式撰寫 {{argument}}：視訊用 -c:v 和 -vf，音訊用 -c:a 和 -af。",
  "transcoding.refusal.expertSpellingAs": "請寫成 {{accepted}}。",
  "transcoding.refusal.expertSpellingNamedAs":
    "請將 {{argument}} 寫成 {{accepted}}。",
  "transcoding.refusal.expertFilters":
    "請只使用一條濾鏡鏈，濾鏡之間以逗號分隔。",
  "transcoding.refusal.expertFiltersNamed":
    "請移除第二個 {{argument}}。請只使用一條濾鏡鏈，濾鏡之間以逗號分隔。",
  "transcoding.refusal.expertStreams":
    "音訊參數中的中繼資料選項必須指定音訊串流，例如 -metadata:s:a。",
  "transcoding.refusal.expertStreamsNamed":
    "{{argument}} 必須指定音訊串流，例如 -metadata:s:a。",
  "transcoding.refusal.expertEncoder": "請用 -c:v 指定視訊編碼器。",
  "transcoding.refusal.expertEncoderNamed":
    "請將 {{argument}} 換成編碼器。若要保持串流不變，請將參數留空。",
  "transcoding.refusal.nameRequired": "請輸入名稱。",
  "transcoding.refusal.nameTooLong": "名稱過長。",
  "transcoding.refusal.profileInUse":
    "有品質配置正在使用此轉碼配置。請先清除該選擇。",
  "transcoding.refusal.profileNameTaken": "已存在同名的轉碼配置。",
  "transcoding.refusal.profileNotFound": "此轉碼配置已不存在。",
  "transcoding.refusal.qualityOutOfRange": "品質必須介於 1 到 10。",
  "transcoding.refusal.qualityProfileNotFound": "此品質配置已不存在。",
  "transcoding.refusal.qualityProfileNotSaved":
    "請先儲存此品質配置，再為它選擇轉碼配置。",
  "transcoding.refusal.originalNotChosen": "請選擇保留還是刪除原始檔案。",
  "transcoding.refusal.settingNotAtLevel": "{{field}} 在此級別不可用。",
  "transcoding.refusal.settingNotCarriedOut":
    "目前還沒有轉碼能執行 {{field}}。請選擇其他值或將其清除。",
  "transcoding.refusal.sdrOnlyFormat": "H.264 一律是 8 位元 SDR。",
  "transcoding.refusal.settingRequired": "{{field}} 為必填項。",
  "transcoding.refusal.settingNotForKind": "{{field}} 不適用於重新封裝配置。",
  "transcoding.refusal.nothingToEncode":
    "此配置不會轉換任何內容。請開啟視訊、音訊或兩者。",
  "transcoding.refusal.tooManyWindows": "排程最多可包含 {{max}} 個時段。",
  "transcoding.refusal.unnamedSetting": "某項設定",
  "transcoding.refusal.windowTimeInvalid":
    "時段 {{window}} 的開始或結束時間無效。",
  "transcoding.refusal.windowWithoutDays": "時段 {{window}} 未選擇任何日期。",
  "transcoding.refusal.workerScheduleWindowsNotTaken":
    "這裡只能設定工作節點自己的時段。",
  "transcoding.refusal.workerAlreadyRevoked": "此工作節點已被撤銷。",
  "transcoding.refusal.workerLimitReached": "最多可註冊 {{max}} 個工作節點。",
  "transcoding.refusal.workerNameReserved":
    "此名稱保留給 Scryer 自行啟動的工作節點。請選擇不含冒號且不是 local 的名稱。",
  "transcoding.refusal.workerStartedByScryer":
    "此工作節點由 Scryer 自行啟動。請透過其 SSH 主機或本機工作節點設定進行變更。",
  "transcoding.refusal.workerNameTaken": "已存在同名的工作節點。",
  "transcoding.refusal.pairingNotFound":
    "此工作節點已不再等待。請從其應用程式重新連線。",
  "transcoding.refusal.pairingAlreadyRegistered":
    "這台電腦已註冊為工作節點。若要重新連線，請先將它從清單中移除。",
  "transcoding.refusal.pairingDisabled":
    "轉碼已關閉或 Scryer 不接受工作節點連線時，工作節點無法以這種方式連線。",
  "transcoding.refusal.workerNotFound": "此工作節點已不存在。",
  "transcoding.health.scratchNotWritable": "暫存工作資料夾未通過寫入測試。",
  "transcoding.health.scratchBelowFloor":
    "暫存工作資料夾的可用空間低於工作節點所需。",
  "transcoding.health.ffmpegMissing": "找不到 ffmpeg。",
  "transcoding.health.noUsableEncoder":
    "工作節點的 ffmpeg 沒有 Scryer 可用的編碼器。",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder":
    "工作節點設為僅使用硬體，但沒有任何硬體編碼器通過測試。",
  "transcoding.health.clockSkew":
    "工作節點的時鐘與 Scryer 的時鐘相差超出連線允許的範圍。",
  "transcoding.health.scratchGroupWritable":
    "暫存工作資料夾所屬群組中的其他使用者可以變更其中的檔案。請移除該群組對此資料夾的寫入權限。",
  "transcoding.health.sourceGuardUnavailable":
    "工作節點無法保護 ffmpeg 讀取來源檔案的方式，因此不接受任務。",
  "transcoding.health.probing":
    "工作節點正在啟動，仍在測試暫存資料夾和 ffmpeg。測試結束後會分派工作。",
  "transcoding.health.paused":
    "工作節點已在其所在電腦上暫停。在該處繼續執行之前，不會分派新工作。",
  "transcoding.health.ffmpegTooOld":
    "工作節點的 ffmpeg {{release}} 早於 Scryer 使用的最低版本 {{minimum}}，因此不會分派工作。",
  "transcoding.health.ffmpegReleaseUnknown":
    "工作節點的 ffmpeg 未回報版本號碼。Scryer 需要 ffmpeg {{minimum}} 或更新版本，因此不會分派工作。",
  "transcoding.pairing.title": "等待連線",
  "transcoding.pairing.help":
    "在另一台電腦上開啟轉碼應用程式，並輸入此 Scryer 的 URL。應用程式會顯示一組代碼，並在此等待五分鐘。只有代碼相同時才核准。",
  "transcoding.pairing.empty": "沒有正在等待的工作節點。",
  "transcoding.pairing.loadFailed": "無法載入正在等待的工作節點。",
  "transcoding.pairing.code": "代碼",
  "transcoding.pairing.address": "位址",
  "transcoding.pairing.timeLeft": "剩餘時間",
  "transcoding.pairing.approveTitle": "核准此工作節點？",
  "transcoding.pairing.approveHelp":
    "只有應用程式顯示相同代碼時才核准。之後該工作節點即可連線，並為 Scryer 執行編碼。",
  "transcoding.pairing.approved": "{{name}} 已獲核准，可以連線。",
  "transcoding.workers.title": "工作節點",
  "transcoding.workers.help":
    "工作節點是為 Scryer 執行 ffmpeg 編碼的機器。請在此註冊，然後把權杖交給它。",
  "transcoding.workers.empty": "沒有已註冊的工作節點。",
  "transcoding.workers.register": "註冊工作節點",
  "transcoding.workers.registerHelp":
    "為工作節點命名。之後 Scryer 會顯示一次用於連線它的權杖。",
  "transcoding.workers.tokenTitle": "{{name}} 的權杖",
  "transcoding.workers.tokenHelp":
    "把此權杖交給工作節點以連線。權杖只在此時顯示，只能使用一次，未使用則會過期。",
  "transcoding.workers.enrolmentHelp":
    "把此註冊字串交給工作節點以連線。其中包含 Scryer 的網址、其金鑰指紋和權杖。它只在此時顯示，只能使用一次，未使用則會過期。",
  "transcoding.workers.noAddress":
    "Scryer 沒有可提供給此工作節點的位址，因此只顯示權杖。請在設定中填寫公開 URL，然後移除此工作節點並重新註冊，即可取得註冊字串。",
  "transcoding.link.failed":
    "工作節點無法連線：Scryer 無法為其載入金鑰。原因請查看 Scryer 的記錄檔。",
  "transcoding.workers.disconnected": "未連線",
  "transcoding.workers.holdsJob": "仍佔用一個工作",
  "transcoding.workers.tokenExpires": "權杖到期時間：{{time}}",
  "transcoding.workers.lastSeen": "最後在線：{{time}}",
  "transcoding.workers.lastSeenLabel": "最後在線",
  "transcoding.workers.linkProtocol": "連線協定",
  "transcoding.workers.health": "健康狀態",
  "transcoding.workers.healthOk": "未回報問題",
  "transcoding.workers.lastExit": "上次停止",
  "transcoding.workers.busy": "編碼中",
  "transcoding.workers.idle": "閒置",
  "transcoding.workers.startingUp": "正在啟動",
  "transcoding.workers.takesNoJobs": "不分派工作",
  "transcoding.workers.rename": "重新命名",
  "transcoding.workers.revoke": "撤銷",
  "transcoding.workers.revokeTitle": "撤銷 {{name}}？",
  "transcoding.workers.revokeHelp":
    "該工作節點將無法再連線。在你移除之前，它會保留在此清單中。",
  "transcoding.workers.removeTitle": "移除 {{name}}？",
  "transcoding.workers.removeHelp":
    "該工作節點會從此清單中移除，且無法再連線。",
  "transcoding.workers.runtime": "執行方式",
  "transcoding.workers.runtime.CONTAINER": "容器",
  "transcoding.workers.runtime.NATIVE": "原生",
  "transcoding.workers.runtime.UNKNOWN": "未知",
  "transcoding.workers.status.REVOKED": "已撤銷",
  "transcoding.workers.status.AWAITING_ENROLMENT": "等待連線",
  "transcoding.workers.approvedWaiting": "已核准，等待其連線",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "權杖已過期",
  "transcoding.workers.status.NEVER_CONNECTED": "已連線，尚未報到",
  "transcoding.workers.status.SEEN": "已報到",
  "transcoding.workers.system": "系統",
  "transcoding.workers.cpu": "CPU",
  "transcoding.workers.cpuWithThreads": "{{model}}（{{threads}} 執行緒）",
  "transcoding.workers.memory": "記憶體",
  "transcoding.workers.scratch": "暫存工作空間",
  "transcoding.workers.scratchFreeOfTotal": "{{total}} 中可用 {{free}}",
  "transcoding.workers.scratchKept": "保留了光碟讀取的 {{kept}}",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegNotFound": "找不到",
  "transcoding.workers.ffmpegNoRelease": "沒有版本號碼",
  "transcoding.workers.ffmpegSource.BUNDLED": "隨工作節點提供",
  "transcoding.workers.ffmpegSource.OPERATOR": "在工作節點設定中指定",
  "transcoding.workers.ffmpegSource.PATH": "在系統路徑中找到",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Jellyfin 建置版",
  "transcoding.workers.ffmpegSource.UNKNOWN": "來源不明",
  "transcoding.workers.ffmpegBuild.CURRENT": "Scryer 建置版",
  "transcoding.workers.ffmpegBuild.OUTDATED":
    "Scryer 建置版，過舊，無法處理光碟和選單",
  "transcoding.workers.ffmpegBuild.OUTSIDE": "外部建置版，不處理光碟和選單",
  "transcoding.workers.encoders": "編碼器",
  "transcoding.workers.hardwareEncoders": "硬體編碼器",
  "transcoding.workers.standing.behind": "有可用更新：{{version}}",
  "transcoding.workers.standing.behindUnknown": "有可用更新",
  "transcoding.workers.standing.refused": "版本過舊，無法連線；請更新",
  "transcoding.workers.standing.tooNew":
    "版本過新，此 Scryer 不支援；請更新 Scryer",
  "transcoding.workers.standing.latestUnknown": "最新版本未知",
  "transcoding.refusal.tooManyParkedJobs":
    "不分派工作：此工作節點擱置的工作過多。釋放它們後即可重新接收工作。",
  "transcoding.refusal.parkedAfterFailedPasses":
    "不分派工作：此工作節點在不同工作上連續多次處理失敗。下次簽到後將重新接收工作。",
  "transcoding.refusal.subtitleUnsupported":
    "此檔案包含轉碼無法保留的字幕軌：TTML、圖文電視或 Scryer 無法辨識的格式。",
  "transcoding.notice.losesHdr10Plus":
    "編碼會捨棄來源的 HDR10+ 動態中繼資料，只保留 HDR10。",
  "transcoding.notice.losesEmbeddedCaptions":
    "編碼會捨棄來源影片內嵌的隱藏式字幕（{{standards}}）。",
  "transcoding.notice.coverNotCarried": "來源的封面圖片不會帶入輸出檔案。",
  "transcoding.notice.scanUndecided":
    "分析無法判斷來源影片是否為交錯掃描；編碼不會進行去交錯處理。",
  "transcoding.notice.scanUndecidedCounted":
    "分析讀取的 {{pictures}} 個畫面中，{{progressive}} 個為漸進式、{{interlaced}} 個為交錯，因此無法判斷來源影片是否為交錯掃描；編碼不會進行去交錯處理。",
  "transcoding.notice.chromaSubsampledTo420":
    "來源的色度取樣為 {{chroma}}；編碼為 4:2:0。",
  "transcoding.notice.objectAudioCopied":
    "物件音訊音軌（{{objectAudio}}）將原樣複製，而不是轉換為 Opus。",
  "transcoding.notice.hdrColourIncomplete":
    "HDR 來源缺少部分色彩描述（{{missing}}）；編碼只寫入來源提供的資訊。",
  "transcoding.notice.hdrMasteringNotWritten":
    "對於此來源，編碼器 {{encoder}} 不會取得 HDR 母版或亮度等級中繼資料。",
  "transcoding.refusal.parkedJobNotFound": "此工作節點已不再持有這項擱置工作。",
  "transcoding.workers.parkedBadge": "擱置工作：{{count}}",
  "transcoding.workers.parkedJobs": "擱置工作",
  "transcoding.workers.parkedTitle": "{{name}} 上的擱置工作",
  "transcoding.workers.parkedHelp":
    "工作節點在這些工作上以相同方式反覆失敗，因此將其擱置。釋放工作後即可重新處理。",
  "transcoding.workers.parkedEmpty": "此工作節點沒有擱置工作。",
  "transcoding.workers.parkedJob": "工作",
  "transcoding.workers.parkedJobGone": "已不存在的工作",
  "transcoding.workers.parkedRun": "執行",
  "transcoding.workers.parkedReason": "原因",
  "transcoding.workers.parkedStrikes": "連續失敗次數",
  "transcoding.workers.parkedAt": "擱置時間",
  "transcoding.workers.parkedRelease": "釋放",
  "transcoding.workers.parkedReleaseTitle": "要釋放這項工作嗎？",
  "transcoding.workers.parkedReleaseHelp":
    "這項工作不再計入 {{name}}，工作節點可以重新處理它。",
  "transcoding.workers.parkedReason.panicLoop":
    "工作節點在這項工作上反覆發生 panic。",
  "transcoding.workers.parkedReason.crashLoop":
    "工作節點在這項工作上反覆當機。",
  "transcoding.workers.parkedReason.unknown": "此 Scryer 不認得的原因。",
  "transcoding.workers.capabilities": "功能",
  "transcoding.capabilities.title": "{{name}} 的功能",
  "transcoding.capabilities.help":
    "此工作節點的 ffmpeg 與硬體在上次報到時回報的內容。",
  "transcoding.capabilities.none": "此工作節點尚未回報其功能。",
  "transcoding.capabilities.unavailable":
    "工作節點無法讀取以下 ffmpeg 清單：{{listings}}",
  "transcoding.capabilities.build": "ffmpeg 組建",
  "transcoding.capabilities.licence": "授權",
  "transcoding.capabilities.compiler": "編譯器",
  "transcoding.capabilities.libraries": "函式庫",
  "transcoding.capabilities.libraryBuiltLinked":
    "組建時 {{built}}，執行時 {{linked}}",
  "transcoding.capabilities.configuration": "configure 參數（{{count}}）",
  "transcoding.capabilities.videoEncoders": "視訊編碼器",
  "transcoding.capabilities.videoEncodersEmpty":
    "此 ffmpeg 沒有 Scryer 使用的任何視訊編碼器。",
  "transcoding.capabilities.hardware": "硬體",
  "transcoding.capabilities.software": "軟體",
  "transcoding.capabilities.bitDepths": "位元深度",
  "transcoding.capabilities.pixelFormats": "像素格式",
  "transcoding.capabilities.profiles": "設定檔",
  "transcoding.capabilities.hardwareDevices": "裝置類型",
  "transcoding.capabilities.gpus": "GPU",
  "transcoding.capabilities.gpusEmpty": "找不到 GPU。",
  "transcoding.capabilities.driver": "驅動程式",
  "transcoding.capabilities.families": "系列",
  "transcoding.capabilities.encodersPassed": "通過測試的編碼器",
  "transcoding.capabilities.decodersPassed": "通過測試的解碼器",
  "transcoding.capabilities.probes": "硬體測試",
  "transcoding.capabilities.probesEmpty": "未執行任何硬體測試。",
  "transcoding.capabilities.probePassed": "通過",
  "transcoding.capabilities.probeFailed": "失敗",
  "transcoding.capabilities.probeKind.ENCODE": "編碼",
  "transcoding.capabilities.probeKind.DECODE": "解碼",
  "transcoding.capabilities.probeFailure.DEVICE_MISSING": "找不到裝置",
  "transcoding.capabilities.probeFailure.SPAWN_FAILED": "無法啟動 ffmpeg",
  "transcoding.capabilities.probeFailure.EXITED_NON_ZERO":
    "ffmpeg 發生錯誤而結束",
  "transcoding.capabilities.probeFailure.TIMEOUT": "逾時",
  "transcoding.capabilities.probeFailure.NO_OUTPUT": "ffmpeg 沒有產生任何輸出",
  "transcoding.capabilities.probeFailure.UNKNOWN": "未知原因",
  "transcoding.capabilities.hwaccels": "硬體解碼方式",
  "transcoding.capabilities.listings": "ffmpeg 清單",
  "transcoding.capabilities.decoders": "解碼器（{{count}}）",
  "transcoding.capabilities.encoders": "編碼器（{{count}}）",
  "transcoding.capabilities.demuxers": "解多工器（{{count}}）",
  "transcoding.capabilities.muxers": "多工器（{{count}}）",
  "transcoding.capabilities.filters": "濾鏡（{{count}}）",
  "transcoding.capabilities.bitstreamFilters": "位元流濾鏡（{{count}}）",
  "transcoding.capabilities.inputProtocols": "輸入協定（{{count}}）",
  "transcoding.capabilities.outputProtocols": "輸出協定（{{count}}）",
  "transcoding.capabilities.licence.LGPL21_OR_LATER": "LGPL 2.1 或更新版本",
  "transcoding.capabilities.licence.LGPL3_OR_LATER": "LGPL 3 或更新版本",
  "transcoding.capabilities.licence.GPL2_OR_LATER": "GPL 2 或更新版本",
  "transcoding.capabilities.licence.GPL3_OR_LATER": "GPL 3 或更新版本",
  "transcoding.capabilities.licence.NONFREE": "非自由：不得再散布",
  "transcoding.capabilities.listing.DECODERS": "解碼器",
  "transcoding.capabilities.listing.ENCODERS": "編碼器",
  "transcoding.capabilities.listing.ENCODER_HELP": "編碼器詳細資料",
  "transcoding.capabilities.listing.HWACCELS": "硬體解碼方式",
  "transcoding.capabilities.listing.DEMUXERS": "解多工器",
  "transcoding.capabilities.listing.MUXERS": "多工器",
  "transcoding.capabilities.listing.FILTERS": "濾鏡",
  "transcoding.capabilities.listing.BITSTREAM_FILTERS": "位元流濾鏡",
  "transcoding.capabilities.listing.PROTOCOLS": "協定",
  "transcoding.capabilities.listing.BUILD_CONF": "組建設定",
  "transcoding.capabilities.listing.UNKNOWN": "未知清單",
  "transcoding.capabilities.vendor.virtio": "虛擬 GPU",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS":
    "有 SSH 轉碼主機透過此代理連線。",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS":
    "有已啟用的 SSH 轉碼主機透過此代理連線。",
  "error.proxyUsedByTranscodeSshHostsNamed":
    "SSH 轉碼主機 {{name}} 透過此代理連線。請先為它選擇其他代理，或將其移除。",
  "error.proxyUsedByEnabledTranscodeSshHostsNamed":
    "已啟用的 SSH 轉碼主機 {{name}} 透過此代理連線。請先將其關閉，或為它選擇其他代理。",
  "transcoding.refusal.mappingTooMany":
    "每個工作節點或 SSH 主機最多可有 {{max}} 個儲存對應。",
  "transcoding.refusal.mappingPathRequired":
    "對應 {{row}}，{{side}}：請輸入路徑。",
  "transcoding.refusal.mappingPathTooLong":
    "對應 {{row}}，{{side}}：路徑超過 {{max}} 個字元。",
  "transcoding.refusal.mappingPathNotAbsolute":
    "對應 {{row}}，{{side}}：請輸入從磁碟機或共用資料夾根目錄開始的完整路徑。",
  "transcoding.refusal.mappingPathInvalid":
    "對應 {{row}}，{{side}}：此路徑無法對應。",
  "transcoding.refusal.mappingDuplicate":
    "對應 {{row}} 對應的 Scryer 路徑已被另一個對應使用。",
  "transcoding.refusal.sshHostNameTaken": "已有同名的 SSH 主機。",
  "transcoding.refusal.sshHostNotFound": "此 SSH 主機已不存在。",
  "transcoding.refusal.sshHostLimitReached":
    "最多可以新增 {{max}} 個 SSH 主機。",
  "transcoding.refusal.sshHostProxyRequired":
    "請選擇連線到此主機所用的 SSH 通道代理。",
  "transcoding.refusal.sshHostProxyNotFound": "該代理已不存在。",
  "transcoding.refusal.sshHostProxyNotSshTunnel":
    "SSH 主機透過 SSH 通道代理連線。請選擇一個。",
  "transcoding.refusal.sshHostProxyDisabled": "請先啟用代理，再啟用此主機。",
  "transcoding.refusal.sshHostFfmpegPathInvalid":
    "請輸入不超過 {{max}} 個字元的完整路徑，或留空以使用工作節點隨附的 ffmpeg。",
  "transcoding.refusal.sshHostScratchDirRequired":
    "請輸入主機上用於編碼輸出的資料夾。",
  "transcoding.refusal.sshHostScratchDirInvalid":
    "暫存資料夾必須是主機上的完整路徑，且不超過 {{max}} 個字元。",
  "transcoding.refusal.startedWorkerLinkDown":
    "Scryer 的工作節點連線未在運作，因此它啟動的工作節點無法連線。",
  "transcoding.refusal.startedWorkerRevoked":
    "此工作節點已被撤銷，因此不會啟動。",
  "transcoding.refusal.startedWorkerKeyMismatch":
    "工作節點出示的金鑰與 Scryer 為其儲存的金鑰不同。",
  "transcoding.refusal.startedWorkerProtocolMismatch":
    "工作節點使用的連線版本此 Scryer 不支援。請安裝相符的 scryer-transcode-worker。",
  "transcoding.refusal.startedWorkerHandshakeFailed":
    "與工作節點的連線交握失敗。",
  "transcoding.refusal.startedWorkerLinkTimeout":
    "工作節點未在時限內回應連線。",
  "transcoding.refusal.startedWorkerNotFound": "Scryer 沒有在執行此工作節點。",
  "transcoding.refusal.sshWorkerStreamsMissing":
    "主機啟動了工作節點，但沒有連接其輸入和輸出。",
  "transcoding.refusal.sshWorkerNotFound": "主機在該路徑上找不到工作節點。",
  "transcoding.refusal.sshWorkerNotExecutable":
    "該路徑上的工作節點無法在主機上執行：找不到它或它不可執行，或是為其他架構建置的。",
  "transcoding.refusal.sshWorkerUsage":
    "工作節點不接受 Scryer 的命令列。它可能太舊，無法透過 SSH 執行。",
  "transcoding.refusal.sshWorkerStateUnusable":
    "工作節點無法使用暫存資料夾中的狀態資料夾。",
  "transcoding.refusal.sshWorkerScratchUnusable":
    "工作節點無法使用暫存資料夾。",
  "transcoding.refusal.sshWorkerScratchLocked":
    "另一個工作節點正在使用暫存資料夾。",
  "transcoding.refusal.sshWorkerNotEnrolled": "此工作節點未在 Scryer 註冊。",
  "transcoding.refusal.sshWorkerRefused": "Scryer 拒絕了此工作節點。",
  "transcoding.refusal.sshWorkerCoreNotTrusted":
    "回應的 Scryer 不是此工作節點所註冊的那一個。",
  "transcoding.refusal.sshWorkerStreamNotClean":
    "工作節點啟動前，主機上的某些內容輸出了文字，通常是 shell 啟動檔。請讓它在沒有終端機時不輸出任何內容。",
  "transcoding.refusal.sshWorkerFailed": "工作節點因失敗而結束。",
  "transcoding.refusal.sshHostWorkerPathRequired":
    "請輸入主機上 scryer-transcode-worker 的完整路徑。",
  "transcoding.refusal.sshHostWorkerPathInvalid":
    "工作節點路徑必須是主機上的完整路徑，且不超過 {{max}} 個字元。",
  "transcoding.refusal.sshHostProxyUnusable":
    "此主機的代理缺少 Scryer 連線所需的設定。請檢查代理。",
  "transcoding.refusal.sshHostKeyMismatch":
    "主機的 SSH 金鑰與其代理中固定的金鑰不一致。",
  "transcoding.refusal.sshHostConnectFailed": "Scryer 無法連線到主機。",
  "transcoding.refusal.sshHostAuthFailed": "主機未接受代理的使用者與金鑰。",
  "transcoding.refusal.sshHostExecRefused": "主機拒絕執行該指令。",
  "transcoding.refusal.sshHostChannelClosed": "指令尚未完成，主機就關閉了它。",
  "transcoding.refusal.sshHostConnectionLost": "與主機的連線已中斷。",
  "transcoding.refusal.sshHostScratchDirUnsafe":
    "暫存資料夾不能包含 % 或控制字元。",
  "transcoding.mappings.open": "儲存對應",
  "transcoding.mappings.title": "{{name}} 的儲存對應",
  "transcoding.mappings.help":
    "如果這台機器掛載了 Scryer 的媒體儲存空間，請把 Scryer 看到的每個資料夾對應到這台機器看到的同一資料夾。這樣編碼會直接在那裡讀取檔案，而不是透過連線傳送。",
  "transcoding.mappings.checkHelp":
    "使用對應的檔案前，機器會檢查它與 Scryer 擁有的檔案是否相同。如果不同或無法讀取，檔案會改為透過連線傳送。",
  "transcoding.mappings.empty": "沒有儲存對應。檔案透過連線傳送。",
  "transcoding.mappings.add": "新增對應",
  "transcoding.mappings.removeRow": "移除對應 {{row}}",
  "transcoding.mappings.scryerPath": "Scryer 中的路徑",
  "transcoding.mappings.hostPath": "這台機器上的路徑",
  "transcoding.mappings.path": "路徑",
  "transcoding.workerSchedule.title": "{{name}} 的排程",
  "transcoding.workerSchedule.help":
    "此工作節點何時可以執行編碼。暫停轉碼仍會停止所有工作節點，光碟讀取則隨時執行。",
  "transcoding.workerSchedule.followInstance": "依照實例的排程",
  "transcoding.workerSchedule.ownWindows": "自己的時段",
  "transcoding.workerSchedule.always": "一律允許",
  "transcoding.workerSchedule.noWindows": "還沒有時段：請至少新增一個。",
  "transcoding.workerSchedule.outside": "現在不在其排程內",
  "transcoding.workerSchedule.outsideUntil": "在 {{time}} 之前不在其排程內",
  "transcoding.threads.open": "CPU 執行緒",
  "transcoding.threads.openCount": "CPU 執行緒：{{count}}",
  "transcoding.threads.title": "{{name}} 的 CPU 執行緒",
  "transcoding.threads.help":
    "這台機器為一次編碼的解碼、濾鏡和軟體編碼分配的 CPU 執行緒數。SVT-AV1 依層級而非依執行緒設定平行度，因此對它來說這個數字只是近似值。",
  "transcoding.threads.olderWorker":
    "版本太舊、無法讀取此設定的工作節點會在不使用它的情況下編碼。",
  "transcoding.threads.automatic": "自動：編碼的各個部分依這台機器自行選擇",
  "transcoding.threads.count": "指定執行緒數",
  "transcoding.threads.countLabel": "執行緒",
  "transcoding.refusal.threadsOutOfBounds":
    "請輸入 1 到 {{max}} 之間的執行緒數。",
  "transcoding.refusal.threadsCountMismatch":
    "請選擇自動，或輸入整數執行緒數。",
  "transcoding.sshHosts.title": "SSH 主機",
  "transcoding.sshHosts.help":
    "Scryer 透過 SSH 通道代理連線並在其上執行 ffmpeg 的機器。與工作節點一樣，每台主機一次只執行一個編碼工作。",
  "transcoding.sshHosts.add": "新增 SSH 主機",
  "transcoding.sshHosts.edit": "編輯 SSH 主機",
  "transcoding.sshHosts.confirmDiscardTitle": "要捨棄對此 SSH 主機的變更嗎？",
  "transcoding.sshHosts.confirmDiscardDescription":
    "對此 SSH 主機未儲存的變更將會遺失。",
  "transcoding.sshHosts.empty": "尚未新增 SSH 主機。",
  "transcoding.sshHosts.noProxies":
    "SSH 主機透過 SSH 通道代理連線，但尚未設定任何此類代理。",
  "transcoding.sshHosts.openProxies": "設定代理",
  "transcoding.sshHosts.enabledFor": "啟用 {{name}}",
  "transcoding.sshHosts.proxyRemoved": "代理已刪除",
  "transcoding.sshHosts.proxyMissingHelp":
    "此主機使用的代理已不存在。請編輯主機並選擇其他代理。",
  "transcoding.sshHosts.proxyOffHelp":
    "此主機的代理已關閉，因此不會使用此主機。",
  "transcoding.sshHosts.dialogHelp":
    "Scryer 使用該代理本身的使用者、金鑰和釘選的主機金鑰連線。",
  "transcoding.sshHosts.proxy": "SSH 通道代理",
  "transcoding.sshHosts.proxyPlaceholder": "選擇代理",
  "transcoding.sshHosts.proxyOffOption": "{{name}}（已關閉）",
  "transcoding.sshHosts.proxyHelp": "僅列出 SSH 通道代理。",
  "transcoding.sshHosts.ffmpegPath": "ffmpeg 路徑",
  "transcoding.sshHosts.ffmpegPathHelp":
    "留空則使用工作節點隨附的 ffmpeg。任何其他 ffmpeg 都需要完整路徑，不受支援，也不處理光碟或選單。",
  "transcoding.sshHosts.workerPath": "工作節點路徑",
  "transcoding.sshHosts.workerPathHelp":
    "主機上 scryer-transcode-worker 執行檔的完整路徑，例如 /opt/scryer-transcode/scryer-transcode-worker。請將發行壓縮檔的其餘內容（包括 ffmpeg 資料夾）與它放在一起。",
  "transcoding.sshHosts.scratchDir": "暫存資料夾",
  "transcoding.sshHosts.scratchDirHelp": "主機上供編碼寫入輸出的資料夾。",
  "transcoding.sshHosts.workerNotStarted": "尚未啟動",
  "transcoding.sshHosts.workerStartingAgainAt": "將於 {{time}} 再次啟動。",
  "transcoding.sshHosts.resetWorkerKey": "重設工作節點金鑰",
  "transcoding.sshHosts.resetWorkerKeyTitle":
    "要重設 {{name}} 的工作節點金鑰嗎？",
  "transcoding.sshHosts.resetWorkerKeyHelp":
    "Scryer 會忘記此主機的工作節點出示的金鑰，並儲存它下次啟動時出示的金鑰。請在工作節點的狀態資料夾遺失或主機重建後執行此操作。它的連線會中斷，正在執行的工作會回到佇列。",
  "transcoding.sshHosts.resetWorkerKeyDone": "工作節點金鑰已重設。",
  "transcoding.sshHosts.removeTitle": "移除 {{name}}？",
  "transcoding.sshHosts.removeHelp":
    "該主機及其儲存對應會從此清單中移除。主機上的內容不會改變。",
  "titleArtwork.rowLabel": "圖片",
  "titleArtwork.poster": "海報",
  "titleArtwork.background": "背景",
  "titleArtwork.automatic": "自動",
  "titleArtwork.chosenByYou": "由你選擇",
  "titleArtwork.change": "變更",
  "titleArtwork.changeArtwork": "變更圖片",
  "titleArtwork.dialogTitle": "選擇圖片",
  "titleArtwork.useAutomatic": "使用自動",
  "titleArtwork.usePoster": "使用此海報",
  "titleArtwork.useBackground": "使用此背景",
  "titleArtwork.noText": "無文字",
  "titleArtwork.unavailable": "無法使用",
  "titleArtwork.noLongerListed": "已不在清單中",
  "titleArtwork.resolution": "{{width}}×{{height}}",
  "titleArtwork.empty": "沒有可用的圖片",
  "titleArtwork.loadFailed": "無法載入圖片。",
  "titleArtwork.saveFailed": "無法變更圖片。",
  "titleArtwork.languageFilter": "依語言篩選",
  "titleArtwork.optionLabel": "{{source}} 圖片，{{language}}",
  "titleArtwork.optionLabelWithSize":
    "{{source}} 圖片，{{language}}，{{width}}×{{height}}",
  "titleArtwork.refusal.notFound":
    "此圖片已不再為此作品儲存。清單已重新載入，請重新選擇。",
  "titleArtwork.refusal.unavailable":
    "圖片伺服器已不再提供此圖片。請選擇其他圖片。",
  "titleArtwork.refusal.fetchFailed":
    "目前無法取得此圖片。未做任何變更，請稍後再試。",
  "wanted.tabSubtitles": "字幕",
  "subtitleMissing.noItems": "沒有受監控的檔案缺少所需字幕。",
  "subtitleMissing.loadFailed": "無法載入缺少字幕的檔案。",
  "subtitleMissing.totalCount": "缺少字幕的檔案：{{count}}",
  "subtitleMissing.searchSelected": "搜尋所選項目 ({{count}})",
  "subtitleMissing.searchAll": "全部搜尋",
  "subtitleMissing.searchAllHint": "在背景搜尋此清單的前 1000 個檔案。",
  "subtitleMissing.selectPage": "選取此頁上的所有檔案",
  "subtitleMissing.selectFile": "選取 {{name}}",
  "subtitleMissing.columnFile": "檔案",
  "subtitleMissing.columnMissing": "缺少的語言",
  "subtitleMissing.stateSearchDue": "待搜尋",
  "subtitleMissing.stateNothingFound": "尚未找到；下次搜尋 {{time}}",
  "subtitleMissing.selectionInvalid": "請從此清單中選取 1 到 1000 個檔案。",
  "subtitleMissing.alreadyRunning": "已有字幕搜尋批次正在執行。",
  "subtitle.titleProfileHeading": "字幕設定檔",
  "subtitle.titleProfileHelp": "為此作品搜尋的字幕語言。",
  "subtitle.titleProfileFromLibrary": "媒體庫的設定檔",
  "subtitle.titleProfileFromLibraryNamed": "媒體庫的設定檔 ({{name}})",
  "subtitle.titleProfileSaveFailed": "無法變更字幕設定檔。",
  "error.reason.SUBTITLES_MISSING_CURSOR_INVALID": "此清單已過時，請重新載入。",
  "settings.sub.upgradeEnabled": "升級不完全符合的字幕",
  "settings.sub.upgradeEnabledHelp":
    "每 12 小時為 Scryer 在不完全符合時選擇的字幕重新搜尋更好的字幕，只有找到明顯更好的字幕時才會取代。舊檔案會移至資源回收筒；資源回收筒關閉時不會取代任何內容。您手動選擇、匯入或編輯過的字幕永遠不會被更動。",
  "settings.sub.upgradeWindowDays": "搜尋升級的天數",
  "settings.recycleBinReasonSubtitleUpgrade": "字幕升級",
  "error.reason.SETTINGS_SUBTITLE_UPGRADE_WINDOW_OUT_OF_RANGE":
    "字幕升級期限必須介於 1 到 30 天之間。",
  "subtitle.tools.upload": "上傳字幕",
  "subtitle.tools.uploadHint":
    "字幕會以 Scryer 的字幕名稱儲存在影片旁邊。現有字幕永遠不會被取代。",
  "subtitle.tools.file": "字幕檔案",
  "subtitle.tools.language": "語言代碼",
  "subtitle.tools.uploaded": "字幕已上傳。",
  "subtitle.tools.open": "字幕工具",
  "subtitle.tools.view": "檢視",
  "subtitle.tools.shift": "平移",
  "subtitle.tools.resync": "重新同步",
  "subtitle.tools.offsetMs": "偏移（毫秒）",
  "subtitle.tools.previewOnly": "僅預覽。磁碟上的檔案不會變更。",
  "subtitle.tools.runPreview": "預覽",
  "subtitle.tools.truncated": "僅顯示字幕的開頭部分。",
  "subtitle.tools.shiftedCues": "已平移的字幕條：{{count}}",
  "subtitle.tools.audioTrack": "音軌",
  "subtitle.tools.defaultAudio": "預設音軌",
  "subtitle.tools.reference": "參考字幕",
  "subtitle.tools.noReference": "無",
  "subtitle.tools.embeddedTrack": "內嵌軌道 {{number}}",
  "subtitle.tools.aligned": "已依 {{offset}} 毫秒的偏移對齊。",
  "subtitle.tools.skip.alreadyInSync": "字幕已經同步。",
  "subtitle.tools.skip.offsetTooLarge": "找到的偏移超過允許的最大值。",
  "subtitle.tools.skip.audioUnreadable": "無法讀取音軌。",
  "subtitle.tools.skip.formatUnsupported": "同步引擎無法讀取此字幕格式。",
  "subtitle.tools.skip.pluginMissing": "字幕同步外掛程式未安裝或版本過舊。",
  "subtitle.tools.skip.noMatch": "找不到可靠的對齊結果。",
  "error.reason.SUBTITLES_SUBTITLE_NOT_FOUND": "找不到字幕。",
  "error.reason.SUBTITLES_UPLOAD_EMPTY": "上傳的檔案是空的。",
  "error.reason.SUBTITLES_UPLOAD_UNREADABLE": "無法讀取上傳的檔案。",
  "error.reason.SUBTITLES_UPLOAD_TOO_LARGE": "字幕大於 8 MiB。",
  "error.reason.SUBTITLES_UPLOAD_FORMAT_UNSUPPORTED":
    "請上傳 SRT、ASS、SSA 或 WebVTT 字幕。",
  "error.reason.SUBTITLES_UPLOAD_DESTINATION_TAKEN":
    "此檔案已有相同語言和標記的字幕。",
  "error.reason.SUBTITLES_TIMING_FORMAT_UNSUPPORTED":
    "只有 SRT、WebVTT、ASS 和 SSA 字幕可以平移。",
  "error.reason.SUBTITLES_SHIFT_OUT_OF_RANGE": "平移在任一方向上最多為十小時。",
  "error.reason.SUBTITLES_RESYNC_REFERENCE_INVALID": "此參考無法用於這個字幕。",
  "error.reason.SUBTITLES_RESYNC_AUDIO_TRACK_INVALID":
    "請選擇帶有語言資訊的音軌。",
  "settings.sub.cleanDownloaded": "清理下載和上傳的字幕",
  "settings.sub.cleanDownloadedHelp":
    "在儲存前，以已安裝的清理外掛程式針對該語言的規則處理下載或上傳的 SRT 字幕。已在磁碟上的字幕不會變更。",
  "subtitle.generated": "已產生",
  "subtitle.generate.title": "從圖像字幕產生字幕",
  "subtitle.generate.hint":
    "讀取 PGS 或 VobSub 字幕，並將辨識出的文字儲存在影片旁。絕不會取代現有檔案。",
  "subtitle.generate.none": "此檔案沒有圖像字幕。",
  "subtitle.generate.source": "圖像字幕",
  "subtitle.generate.start": "開始",
  "subtitle.generate.started": "已開始產生字幕。",
  "subtitle.generate.noPlugin": "無外掛程式",
  "subtitle.generate.kindEmbedded": "軌道",
  "subtitle.generate.kindSup": "SUP 檔案",
  "subtitle.generate.kindIdxSub": "IDX/SUB 檔案",
  "error.reason.SUBTITLES_GENERATE_SOURCE_INVALID":
    "該圖像字幕不適用於此檔案。",
  "error.reason.SUBTITLES_GENERATE_TRACK_UNSUPPORTED":
    "此圖像字幕軌道的儲存方式無法讀取。",
  "error.reason.SUBTITLES_GENERATE_INPUT_UNREADABLE": "無法讀取圖像字幕。",
  "error.reason.SUBTITLES_GENERATE_INPUT_EMPTY": "圖像字幕中沒有可辨識的文字。",
  "error.reason.SUBTITLES_GENERATE_INPUT_TOO_LARGE": "圖像字幕太大，無法處理。",
  "error.reason.SUBTITLES_GENERATE_READ_LIMIT":
    "讀取此軌道需要讀取的影片超出允許範圍。",
  "error.reason.SUBTITLES_GENERATE_GENERATOR_UNAVAILABLE":
    "沒有已安裝的外掛程式能從此圖像字幕產生該語言的字幕。",
  "error.reason.SUBTITLES_GENERATE_ALREADY_RUNNING": "此檔案的字幕已在產生中。",
  "error.reason.SUBTITLES_GENERATE_DESTINATION_TAKEN":
    "此檔案已有相同語言和標記的字幕。",
  "error.reason.SUBTITLES_GENERATE_NOT_RECORDED": "無法記錄產生的字幕。",
  "error.reason.SUBTITLES_GENERATE_LANGUAGE_REQUIRED": "請選擇字幕語言。",
  "error.reason.SUBTITLES_GENERATE_RESOURCE_UNAVAILABLE":
    "無法下載外掛程式的辨識資料。",
  "error.reason.PLUGIN_DESCRIPTOR_RESOURCES_INVALID":
    "外掛程式描述元宣告了無效的資源。",
  "error.reason.SUBTITLES_SYNC_PLUGIN_UNAVAILABLE":
    "請安裝字幕同步外掛程式以重新同步字幕。",
  "error.reason.SUBTITLES_RESYNC_EMBEDDED_READ_LIMIT":
    "內嵌軌道超出了重新同步讀取的影片範圍。請改選音軌或外部字幕。",
  "error.reason.SUBTITLES_UPLOAD_NOT_RECORDED": "無法儲存字幕。請再試一次。",
  "subtitle.tools.apply": "套用",
  "subtitle.tools.applyConfirm":
    "目前的字幕檔將移至資源回收筒，此版本以相同名稱取而代之。",
  "subtitle.tools.applied": "字幕已變更。舊檔案在資源回收筒中。",
  "settings.recycleBinReasonSubtitleAdjusted": "字幕平移或重新同步",
  "error.reason.SUBTITLES_APPLY_BUSY":
    "另一個字幕工作正在處理此檔案。請稍後再試。",
  "error.reason.SUBTITLES_APPLY_RECYCLE_BIN_UNAVAILABLE":
    "資源回收筒已關閉或無法接收檔案，因此無法保留舊字幕。未做任何變更。",
  "error.reason.SUBTITLES_APPLY_FILE_CHANGED":
    "套用變更時字幕檔發生了變化。未取代任何內容；請重新預覽。",
  "error.reason.SUBTITLES_APPLY_UNCHANGED": "字幕將保持完全不變。",
  "error.reason.SUBTITLES_APPLY_RESYNC_NOT_ALIGNED":
    "同步引擎找不到新的時間軸，因此沒有可套用的內容。",
  "error.reason.SUBTITLES_APPLY_PREVIEW_CHANGED":
    "結果已與預覽不同。請重新預覽後再套用。",
  "settings.groups.title": "群組",
  "settings.groups.description":
    "群組會在成員自己帳戶的權限之外再授予權限。群組只會增加存取權限。",
  "settings.groups.create": "建立群組",
  "settings.groups.edit": "編輯群組",
  "settings.groups.delete": "刪除群組",
  "settings.groups.empty": "尚無群組。",
  "settings.groups.descriptionLabel": "說明",
  "settings.groups.allLibraries": "所有媒體庫，包含新建立的媒體庫",
  "settings.groups.members": "成員",
  "settings.groups.membersTitle": "{{name}} 的成員",
  "settings.groups.noMembers": "沒有成員。",
  "settings.groups.membersMore": "正在顯示 {{total}} 位成員中的 {{shown}} 位。",
  "settings.groups.groupsMore": "正在顯示 {{total}} 個群組中的 {{shown}} 個。",
  "settings.groups.addMembers": "新增成員",
  "settings.groups.removeMember": "從群組移除",
  "settings.groups.ssoBadge": "單一登入",
  "settings.groups.ssoManaged": "由單一登入設定。請在登入提供者處變更。",
  "settings.groups.userGroups": "群組",
  "settings.groups.summaryApp": "應用程式：{{permissions}}",
  "settings.groups.summaryAllLibraries": "所有媒體庫：{{permissions}}",
  "settings.groups.summaryLibraries": "在已選媒體庫（{{count}}）中加入權限",
  "settings.groups.summaryNone": "沒有權限",
  "settings.groups.deleteConfirm":
    "要刪除 {{name}} 嗎？其成員（{{count}}）將失去此群組授予的權限。他們自己帳戶上的權限會保留。",
  "settings.groups.created": "已建立群組 {{name}}。",
  "settings.groups.updated": "已儲存群組 {{name}}。",
  "settings.groups.deleted": "已刪除群組 {{name}}。",
  "settings.groups.membersUpdated": "已更新 {{name}} 的成員。",
  "settings.groups.userGroupsUpdated": "已更新 {{name}} 的群組。",
  "settings.groups.sourcesTitle": "存取權限來源",
  "settings.groups.sourceOwn": "自己的帳戶",
  "settings.groups.sourcesEmpty": "沒有權限。",
  "error.reason.GROUP_NAME_TAKEN": "已有其他群組使用此名稱。",
  "error.reason.GROUP_NAME_INVALID": "群組名稱最多 100 個字元。",
  "error.reason.GROUP_DESCRIPTION_INVALID": "說明最多 500 個字元。",
  "error.reason.GROUP_LAST_ADMINISTRATOR":
    "此變更會導致沒有任何既能登入又擁有全部應用程式權限的管理員。未做任何變更。",
  "error.reason.GROUP_OWN_ACCESS_REQUIRED":
    "此變更會移除您自己管理使用者或權限的權限。未做任何變更。",
  "error.reason.GROUP_MEMBERSHIP_OWNED_BY_SSO":
    "此成員資格由單一登入管理。請在登入提供者處變更。",
  "error.reason.GROUP_TOO_MANY_ITEMS":
    "一次變更中的使用者或群組過多。請分成較小的步驟進行。",
  "error.reason.GROUP_NOT_FOUND": "此群組已不存在。",
  "error.reason.GROUP_MEMBER_NOT_FOUND": "其中一位使用者已不存在。",
  "error.reason.GROUP_LIBRARY_NOT_FOUND": "其中一個媒體庫已不存在。",
  "sso.title": "單一登入",
  "sso.description": "允許透過 OpenID Connect 提供者登入。",
  "sso.enabled": "在登入頁面顯示單一登入",
  "sso.displayName": "提供者名稱",
  "sso.issuer": "簽發者 URL",
  "sso.clientId": "用戶端 ID",
  "sso.clientSecret": "用戶端密鑰",
  "sso.clientSecretKept": "已儲存。留空即保留目前的值。",
  "sso.requiredGroup": "必要的提供者群組",
  "sso.requiredGroupHint": "留空時,提供者中的任何人都能登入。",
  "sso.callbackUrl": "提供者的重新導向 URL",
  "sso.callbackUrlMissing": "請先在 設定 → 安全與訪問 中設定公開 URL。",
  "sso.addNewUsers": "在首次登入時建立帳號",
  "sso.startingGroups": "新帳號的群組",
  "sso.requireSecondFactor": "同時要求 Scryer 的第二驗證因素",
  "sso.caCertificate": "提供者 CA 憑證(PEM,選用)",
  "sso.backChannelNote":
    "將提供者的反向通道登出 URL 設為 /auth/oidc/backchannel-logout,在提供者處登出時也會結束 Scryer 工作階段。API 金鑰不受影響。",
  "sso.test": "測試",
  "sso.testPassed": "已載入提供者的探索文件與金鑰。",
  "sso.testFailed": "無法檢查提供者。",
  "sso.saved": "已儲存單一登入。",
  "sso.delete": "移除提供者",
  "sso.deleteConfirm":
    "要移除單一登入提供者嗎?只透過它登入的使用者將需要其他登入方式。",
  "error.reason.OIDC_STEP_UP_NOT_ALLOWED":
    "請改用驗證器應用程式或通行密鑰確認。",
  "error.reason.OIDC_SIGN_IN_OTHER_BROWSER": "請在開始登入的瀏覽器中完成登入。",
  "error.reason.WEAVER_LINK_NOT_AVAILABLE": "此 Weaver 不支援連線。",
  "error.reason.WEAVER_LINK_UNREACHABLE": "無法連上 Weaver。",
  "error.reason.WEAVER_LINK_CLIENT_NOT_WEAVER":
    "只有 Weaver 下載用戶端可以這樣連線。",
  "error.reason.WEAVER_LINK_CLIENT_ADDRESS_INVALID": "下載用戶端的位址無效。",
  "error.reason.WEAVER_LINK_BROWSER_ADDRESS_INVALID":
    "瀏覽器使用的 Weaver 位址無效。",
  "error.reason.WEAVER_LINK_PUBLIC_ADDRESS_REQUIRED":
    "請透過公開 URL 開啟 Scryer 再連線，或在設定中更正公開 URL。",
  "error.reason.WEAVER_LINK_FLOW_EXPIRED":
    "連線已過期，或是在其他瀏覽器中開始的。",
  "error.reason.WEAVER_LINK_BUSY": "等待回應的連線過多。",
  "error.reason.WEAVER_LINK_DENIED": "已在 Weaver 拒絕存取。",
  "error.reason.WEAVER_LINK_AUTHORIZATION_REFUSED": "Weaver 拒絕了連線要求。",
  "error.reason.WEAVER_LINK_PERMISSION_LOST": "您已無權變更下載用戶端。",
  "error.reason.WEAVER_LINK_REGISTRATION_REFUSED":
    "Weaver 未接受 Scryer 的註冊。",
  "error.reason.WEAVER_LINK_ANSWER_INVALID":
    "Weaver 傳送了 Scryer 無法使用的回應。",
  "error.reason.WEAVER_LINK_ENDED": "Weaver 已結束此連線。",
  "error.reason.WEAVER_LINK_CLIENT_REJECTED": "Weaver 不再識別 Scryer。",
  "error.reason.WEAVER_LINK_ADDRESS_CHANGED":
    "該位址現在指向的 Weaver 與先前連線的不同。",
  "error.reason.WEAVER_LINK_ACCESS_INSUFFICIENT":
    "Weaver 不允許已連線的應用程式執行此操作。",
  "error.reason.WEAVER_LINK_FAILED": "Scryer 無法完成連線。",
  "sso.issuerChangeTitle": "要變更簽發者嗎?",
  "sso.issuerChangeConfirm":
    "新的簽發者代表另一群使用者。所有單一登入連結以及提供者授予的所有群組成員資格都會被移除。",
  "sso.linkedAccountCount": "將失去單一登入的使用者:{{count}}",
  "sso.mappings": "群組對應",
  "sso.mappingsHint":
    "每個提供者群組會授予一個 Scryer 群組。新對應會在每個人下次登入時生效。移除對應只會撤銷該對應授予的存取權;手動授予的存取權不會變更。",
  "sso.mappingProviderGroup": "提供者群組",
  "sso.mappingGroup": "Scryer 群組",
  "sso.signInWith": "使用 {{name}} 登入",
  "sso.signInFailed": "單一登入未完成。請再試一次。",
  "sso.claimTitle": "連結你的帳號",
  "sso.claimDescription":
    "使用 {{name}} 登入,將它連結到你現有的 Scryer 帳號。此連結只能使用一次。",
  "sso.confirmWith": "使用 {{name}} 確認",
  "sso.linkWith": "連結 {{name}}",
  "sso.linkFailed": "無法開始連結。",
  "sso.linked": "已連結單一登入帳號。",
  "sso.claimLinkCreate": "建立單一登入連結",
  "sso.claimLinkFailed": "無法建立連結。",
  "sso.claimLinkCopied": "已複製連結。",
  "sso.claimLinkHint":
    "將此一次性連結傳給對方。對方下次單一登入時會連結到此帳號。",
  "error.reason.OIDC_PROVIDER_NOT_CONFIGURED": "尚未設定單一登入。",
  "error.reason.OIDC_PUBLIC_URL_REQUIRED":
    "單一登入需要公開 URL。請在 設定 → 安全與訪問 中設定。",
  "error.reason.OIDC_DISPLAY_NAME_INVALID":
    "請輸入不超過 100 個字元的提供者名稱。",
  "error.reason.OIDC_CLIENT_SECRET_REQUIRED": "請輸入用戶端密鑰。",
  "error.reason.OIDC_REQUIRED_GROUP_INVALID": "必要群組的名稱無效。",
  "error.reason.OIDC_GROUP_MAPPING_INVALID": "此群組對應無效。",
  "error.reason.OIDC_SIGN_IN_EXPIRED":
    "登入花費太久,或是在另一個瀏覽器中開始的。請再試一次。",
  "error.reason.OIDC_SIGN_IN_BUSY": "進行中的登入太多。請稍後再試。",
  "error.reason.OIDC_RETURN_PATH_INVALID": "返回的頁面無效。",
  "error.reason.OIDC_ACCOUNT_NOT_LINKED":
    "此登入沒有連結任何 Scryer 帳號。請向管理員索取連結。",
  "error.reason.OIDC_ACCOUNT_DISABLED": "此 Scryer 帳號無法登入。",
  "error.reason.OIDC_REQUIRED_GROUP_MISSING":
    "你的提供者帳號不在允許登入 Scryer 的群組中。",
  "error.reason.OIDC_GROUPS_CLAIM_TOO_MANY":
    "你的提供者帳號所屬的群組太多,Scryer 無法讀取。",
  "error.reason.OIDC_CLAIM_LINK_INVALID":
    "此連結已過期或已使用。請索取新的連結。",
  "error.reason.OIDC_IDENTITY_ALREADY_LINKED":
    "此提供者帳號已連結到另一個 Scryer 帳號。",
  "error.reason.OIDC_USER_ALREADY_LINKED": "此 Scryer 帳號已連結到提供者帳號。",
  "error.reason.OIDC_STEP_UP_SUBJECT_MISMATCH":
    "請使用連結到此 Scryer 帳號的提供者帳號確認。",
  "error.reason.OIDC_AUTH_TIME_REQUIRED":
    "提供者未說明你的登入時間,因此無法確認你的身分。",
  "error.reason.OIDC_CODE_INVALID": "此登入已過期。請重新登入。",
  "error.reason.OIDC_NOT_LINKED_FOR_STEP_UP":
    "請先在個人檔案中連結提供者帳號,再用它確認。",
  "settings.sub.ocrTitle": "圖像字幕 OCR",
  "settings.sub.ocrEnabled": "從圖像字幕產生文字字幕",
  "settings.sub.ocrEnabledHelp":
    "當檔案帶有所需語言的 PGS 或 VobSub 字幕時，已安裝的 OCR 外掛程式會讀取它，並將文字儲存在影片旁，而不是向提供者搜尋。新檔案和升級的檔案會立即讀取；已在媒體櫃中的檔案會等待夜間執行。",
  "settings.sub.ocrLanguages": "可讀取的語言：{{languages}}",
  "settings.sub.ocrLanguagesAny":
    "已安裝的外掛程式可讀取其擁有模型的所有語言。",
  "settings.sub.ocrBacklogTime": "夜間開始時間",
  "settings.sub.ocrBacklogHours": "執行時長（小時）",
  "settings.sub.ocrBacklogHelp":
    "已在媒體櫃中的檔案會從開始時間起逐一讀取，直到執行時長結束。其餘檔案等待下一晚。",
  "settings.sub.ocrModelNote":
    "某種語言的第一個檔案會下載該語言的模型，這可能需要幾分鐘。",
  "settings.sub.ocrPluginRequiredTitle": "需要 OCR 外掛程式",
  "settings.sub.ocrPluginRequiredDescription":
    "安裝 {{plugin}} 以從圖像字幕產生文字字幕。",
  "settings.sub.ocrPluginUnavailable": "外掛程式目錄中沒有 OCR 外掛程式。",
  "settings.sub.ocrPluginDisabled":
    "OCR 外掛程式已安裝但已停用。請在「外掛程式」中啟用它，以從圖像字幕產生文字字幕。",
  "settings.sub.ocrPluginBlocked": "無法安裝 OCR 外掛程式：{{reason}}",
  "settings.sub.cleanupPluginRequiredTitle": "需要清理外掛程式",
  "settings.sub.cleanupPluginRequiredDescription":
    "安裝 {{plugin}} 以清理下載和上傳的字幕。",
  "settings.sub.cleanupPluginUnavailable": "外掛程式目錄中沒有清理外掛程式。",
  "settings.sub.cleanupPluginDisabled":
    "清理外掛程式已安裝但已停用。請在「外掛程式」中啟用它，以清理下載和上傳的字幕。",
  "settings.sub.cleanupPluginBlocked": "無法安裝清理外掛程式：{{reason}}",
  "subtitle.tools.cleanup": "修正 OCR 錯誤",
  "subtitle.tools.cleanupHelp":
    "以已安裝的清理外掛程式針對該語言的規則處理此字幕，並預覽結果。按「套用」即可保留。",
  "subtitle.tools.cleanupChanges": "已變更的行：{{count}}",
  "subtitleMissing.ocrImmediate": "等待 OCR",
  "subtitleMissing.ocrBacklog": "夜間 OCR",
  "subtitleMissing.ocrFailed": "OCR 失敗",
  "subtitleMissing.ocrFilter": "OCR 狀態",
  "subtitleMissing.ocrAll": "所有 OCR 狀態",
  "subtitleMissing.ocrNone": "無 OCR",
  "jobs.builtin.SubtitleOcrBacklog.name": "圖像字幕 OCR",
  "jobs.builtin.SubtitleOcrBacklog.description":
    "從等待 OCR 的檔案的圖像字幕軌逐一產生文字字幕，直到執行時長結束。",
  "jobs.builtinText.Daily_at_the_OCR_start_time_for_the_OCR_run_length":
    "每天於 OCR 開始時間執行，持續 OCR 執行時長",
  "activity.jobs.services.subtitleOcrSchedule": "圖像字幕 OCR",
  "activity.jobs.subtitleOcrOutcome.windowEnded":
    "執行時長結束時已停止；其餘檔案等待下次執行",
  "activity.jobs.subtitleOcrOutcome.filesFailed":
    "部分檔案失敗；改為向提供者搜尋這些檔案的字幕",
  "error.reason.SUBTITLES_GENERATE_DISABLED": "字幕設定中已關閉圖像字幕 OCR。",
  "error.reason.SUBTITLES_GENERATE_NO_TEXT": "未能在此圖像字幕中辨識出文字。",
  "error.reason.SUBTITLES_GENERATE_OUTPUT_TOO_LARGE":
    "辨識出的字幕超過允許的大小。",
  "error.reason.SUBTITLES_GENERATE_TIMED_OUT":
    "讀取此圖像字幕耗時過久，已停止。",
  "error.reason.SUBTITLES_GENERATE_FAILED":
    "OCR 外掛程式無法從此圖像字幕產生字幕。",
  "error.reason.SUBTITLES_CLEANUP_LANGUAGE_UNSUPPORTED":
    "沒有已安裝的清理外掛程式針對此字幕的語言提供規則。",
  "error.reason.SUBTITLES_CLEANUP_FORMAT_UNSUPPORTED": "只能清理 SRT 字幕。",
  "error.reason.SUBTITLES_CLEANUP_FAILED": "清理外掛程式無法清理此字幕。",
  "error.reason.SETTINGS_SUBTITLE_OCR_BACKLOG_TIME_INVALID":
    "OCR 開始時間必須是 HH:MM 格式的時間。",
  "error.reason.SETTINGS_SUBTITLE_OCR_BACKLOG_HOURS_OUT_OF_RANGE":
    "OCR 執行時長必須介於 1 到 24 小時之間。",
  "pairing.title": "其他裝置",
  "pairing.addDevice": "新增裝置",
  "pairing.instructions": "掃描 QR 碼，或開啟此位址並輸入下方的代碼。",
  "pairing.newCodeIn": "{{time}} 後更換新代碼",
  "pairing.paused":
    "錯誤代碼次數過多，配對已暫停。新代碼將於 {{time}} 後顯示。",
  "pairing.networkOff": "Scryer 目前只接受本裝置的連線。",
  "pairing.noDevices": "尚未配對其他裝置。",
  "pairing.deviceLabel": "{{platform}} 上的 {{browser}}",
  "pairing.unknownDevice": "未知的裝置",
  "pairing.added": "新增於 {{date}}",
  "pairing.qrLabel": "配對 QR 碼",
  "pairing.failed": "發生問題。",
  "pairing.enterTitle": "配對此裝置",
  "pairing.enterDescription":
    "請輸入執行 Scryer 的裝置上「設定」→「安全性」中顯示的代碼。",
  "pairing.codeLabel": "配對代碼",
  "pairing.pair": "配對",
  "pairing.pairing": "正在配對…",
  "error.reason.DEVICE_PAIRING_NOT_OFFERED": "目前沒有可用的配對代碼。",
  "error.reason.DEVICE_PAIRING_CODE_WRONG": "這不是螢幕上的代碼。",
  "error.reason.DEVICE_PAIRING_PAUSED": "錯誤代碼次數過多。",
  "error.reason.DEVICE_PAIRING_DEVICE_LIMIT": "已配對的裝置過多。",
  "error.reason.DEVICE_PAIRING_REMOVED": "此裝置已被移除。",
  "error.reason.DEVICE_PAIRING_OWN_SCREEN_ONLY":
    "只有執行 Scryer 的裝置才能新增或移除裝置。",
  "error.reason.DEVICE_PAIRING_SESSION_FIXED":
    "已配對的裝置無法開始其他工作階段。",
  "tvSetup.keyOk": "OK",
  "tvSetup.keyBack": "返回",
  "tvSetup.hintChoose": "選擇",
  "tvSetup.hintMove": "移動",
  "tvSetup.hintBack": "上一步",
  "tvSetup.hintToggle": "開啟或關閉",
  "tvSetup.hintItsFolders": "它的資料夾",
  "tvSetup.hintOpenFolder": "開啟資料夾",
  "tvSetup.progressCollect": "媒體庫",
  "tvSetup.progressStorage": "儲存空間",
  "tvSetup.progressQuality": "畫質",
  "tvSetup.progressDownloader": "下載器",
  "tvSetup.progressIndexer": "索引器",
  "tvSetup.welcomeTitle": "設定 Scryer",
  "tvSetup.fromPhoneShort": "用手機",
  "tvSetup.skip": "暫時略過",
  "tvSetup.recommended": "建議",
  "tvSetup.phoneWaiting": "正在等待手機或筆記型電腦",
  "tvSetup.phoneTitle": "在手機或筆記型電腦上完成",
  "tvSetup.phoneStep1": "連上與這台電視相同的網路",
  "tvSetup.phoneStep2": "掃描條碼",
  "tvSetup.phoneStep2Note": "或在瀏覽器開啟網址並輸入代碼。",
  "tvSetup.phoneStep3": "在那裡繼續",
  "tvSetup.phoneStep3Note": "手機會保持登入。隨時可在設定中移除。",
  "tvSetup.phoneHere": "還是在這裡設定",
  "tvSetup.pairOrOpen": "或開啟這個網址並輸入代碼",
  "tvSetup.pairNetworkOff":
    "目前 Scryer 只回應這台電視。讓它也回應家用網路後，手機或筆記型電腦才能加入。",
  "tvSetup.pairAllow": "允許其他裝置",
  "tvSetup.pairAllowNote":
    "Scryer 會重新啟動，需要幾秒鐘。裝置仍須輸入這個畫面上的代碼才能進入。",
  "tvSetup.collectTitle": "你收藏什麼？",
  "tvSetup.storageTitle": "媒體庫要放在哪裡？",
  "tvSetup.storageOwn": "Scryer 自己的資料夾",
  "tvSetup.storageInternal": "內部儲存空間",
  "tvSetup.storageRoom": "可用 {{available}}，共 {{total}}",
  "tvSetup.storageRoomUnknown": "可用空間不明",
  "tvSetup.storageSmall": "空間太小，不適合放媒體庫",
  "tvSetup.storageNone": "找不到儲存裝置。",
  "tvSetup.storagePlanTitle": "在 {{name}} 建立新的媒體庫",
  "tvSetup.storageFits": "以 1080p 可容納電影：約 {{count}} 部",
  "tvSetup.storageShared": "這台電視上的媒體伺服器可以立即讀取新檔案。",
  "tvSetup.storageOwnPrivate": "其他應用程式無法讀取這個資料夾。",
  "tvSetup.storageUse": "使用這顆硬碟",
  "tvSetup.chooseFolders": "選擇資料夾",
  "tvSetup.foldersTitle": "選擇資料夾",
  "tvSetup.foldersBody":
    "適用於已有的媒體庫。Scryer 會讀取裡面的內容，並把新內容整理在旁邊。",
  "tvSetup.foldersChoose": "選擇一個資料夾",
  "tvSetup.foldersChoosing": "選擇中",
  "tvSetup.foldersChosen": "已選擇",
  "tvSetup.foldersLeft": "請為每一項選擇資料夾後再繼續。",
  "tvSetup.foldersFor": "{{name}} 的資料夾",
  "tvSetup.foldersUp": "上一層資料夾",
  "tvSetup.foldersUse": "使用 {{name}}",
  "tvSetup.foldersNew": "新增資料夾：{{name}}",
  "tvSetup.foldersTooMany": "只顯示前 {{count}} 個資料夾。",
  "tvSetup.foldersAllChosen": "所有資料夾都已選好。",
  "tvSetup.qualityTitle": "畫質要多好？",
  "tvSetup.qualityBody":
    "Scryer 追求的畫質。它會取得不超過此等級的最佳版本，並在出現更好的版本時升級。",
  "tvSetup.qualityFilmSize": "一部電影約佔",
  "tvSetup.qualityFits": "可容納電影（部），約",
  "tvSetup.qualityCounted":
    "依 {{name}} 上的 {{available}} 可用空間計算。電影、單集和動漫之後可在設定中分別調整。",
  "tvSetup.qualityLater": "電影、單集和動漫之後可在設定中分別調整。",
  "tvSetup.scryerDoes": "尋找並整理",
  "tvSetup.weaverDoes": "下載",
  "tvSetup.weaverLooking": "正在這台電視上尋找 Weaver…",
  "tvSetup.weaverHere": "Weaver 就在這台電視上",
  "tvSetup.weaverHereBody":
    "Scryer 會向 Weaver 要求存取權。你只要在 Weaver 的畫面上同意一次，不必輸入任何內容。",
  "tvSetup.weaverConnect": "連接 Weaver",
  "tvSetup.weaverConnected": "Weaver 已連接",
  "tvSetup.weaverMay": "Scryer 可以",
  "tvSetup.weaverRuns": "Weaver 執行於",
  "tvSetup.weaverOnThisTv": "這台電視",
  "tvSetup.otherDownloader": "使用其他下載器",
  "tvSetup.otherDownloaderNote": "網路中的 SABnzbd、NZBGet、qBittorrent 等",
  "tvSetup.downloaderTitle": "由什麼替 Scryer 下載？",
  "tvSetup.weaverNotInstalled": "這台電視上還沒有 Weaver。",
  "tvSetup.weaverNotStarted": "Weaver 已在這台電視上，但沒有執行。",
  "tvSetup.weaverNotAnswering": "Weaver 沒有回應。",
  "tvSetup.weaverNotRecognised":
    "這台電視上的 Weaver 不接受來自這個 Scryer 的要求。",
  "tvSetup.weaverNoAddress": "Weaver 沒有說明它在哪裡執行。",
  "tvSetup.lookAgain": "再檢查一次",
  "tvSetup.lookAgainNote": "Weaver 現在已安裝並在執行",
  "tvSetup.skipDownloaderNote": "Scryer 可以搜尋，但暫時不會下載任何內容",
  "tvSetup.weaverWhat": "Usenet 和種子，就在這台電視上",
  "tvSetup.indexerTitle": "有一個步驟需要鍵盤",
  "tvSetup.indexerBody":
    "索引器是 Scryer 搜尋的地方。新增索引器需要網址和一長串金鑰，請用手機或筆記型電腦完成。",
  "tvSetup.indexerWaiting": "正在等待索引器",
  "tvSetup.indexerSaved": "已儲存一個索引器",
  "tvSetup.indexerPaired": "已配對一支手機或一台筆記型電腦",
  "tvSetup.indexerPairedNote": "請在那台裝置的設定中新增索引器",
  "tvSetup.readyTitle": "Scryer 已準備就緒",
  "tvSetup.readyCollecting": "收藏",
  "tvSetup.readyWeaverHere": "Weaver，在這台電視上",
  "tvSetup.readyAdded": "已新增",
  "tvSetup.readyDownloaderNone": "尚未新增，因此不會下載任何內容",
  "tvSetup.readyIndexerNone": "尚未新增，因此搜尋不到任何內容",
  "tvSetup.readyOpen": "開啟 Scryer",
  "tvSetup.readyAddIndexer": "新增索引器",
  "tvApp.rail": "主選單",
  "tvApp.newest": "媒體庫中最新",
  "tvApp.recentlyAdded": "最近新增",
  "tvApp.seeAll": "查看全部",
  "tvApp.downloading": "正在下載",
  "tvApp.watchIn": "在 {{server}} 中觀看",
  "tvApp.searchBetter": "尋找更好的釋出資源",
  "tvApp.searchTitle": "搜尋",
  "tvApp.searchEpisodes": "搜尋缺少的集數",
  "tvApp.searchStarted": "正在搜尋 {{title}}",
  "tvApp.searchSeasonStarted": "正在搜尋 {{title}} 第 {{number}} 季",
  "tvApp.searchFailed": "無法開始搜尋",
  "tvApp.saveFailed": "無法儲存",
  "tvApp.loadFailed": "無法載入",
  "tvApp.emptyHome": "你的媒體庫是空的",
  "tvApp.emptyLibrary": "這裡還沒有內容",
  "tvApp.titleGone": "此影片已不在媒體庫中",
  "tvApp.titlesCount": "影片：{{count}}",
  "tvApp.onDisk": "磁碟用量：{{size}}",
  "tvApp.noFile": "尚無檔案",
  "tvApp.noFileWatching": "Scryer 正在等待釋出資源。",
  "tvApp.noFileNotWatching": "此影片未被監控，因此 Scryer 不會尋找它。",
  "tvApp.factHdr": "HDR",
  "tvApp.specials": "特別篇",
  "tvApp.episodesHave": "集數：{{have}} / {{expected}}",
  "tvApp.activityEmpty": "目前沒有下載",
  "tvApp.timeLeft": "剩餘 {{time}}",
  "tvApp.searchPrompt": "在你的媒體庫尋找影片，或尋找要新增的新影片",
  "tvApp.searchNew": "尚未在你的媒體庫",
  "tvApp.addOptions": "選項",
  "tvApp.addTo": "新增至{{library}}",
  "tvApp.alreadyInLibrary": "{{name}}已在你的媒體庫",
  "tvApp.addFailed": "無法新增",
  "tvApp.tomorrow": "明天",
  "tvApp.calendarEmpty": "未來兩週沒有內容",
  "tvApp.storageEmpty": "尚未有媒體庫資料夾。",
  "tvApp.seasonEmpty": "這一季尚未有集數",
  "tvApp.searchNewFailed": "無法搜尋新影片",
  "tvApp.emptyHomeSearchNote": "搜尋電影或影集即可新增。",
  "label.scrollDownIn": "{{label}}：向下捲動",
  "title.metadataInactive": "中繼資料未啟用",
  "title.table.ratingScryer": "Scryer 評分",
  "label.notApplicable": "不適用",
  "rulePacks.changesAdded": "已新增（{{count}}）",
  "rulePacks.changesChanged": "已變更（{{count}}）",
  "rulePacks.changesRemoved": "已移除（{{count}}）",
  "rulePacks.reviewChanges": "套用前請檢查 {{name}} 的變更。",
  "rulePacks.removeConfirm": "移除 {{name}} 及其追蹤的規則？自訂副本會保留。",
  "manualImport.archivePluginRequired":
    "此匯入已被封鎖，因為下載內容包含壓縮檔。請安裝、更新或啟用壓縮檔解壓縮外掛，然後重新匯入。",
  "pending.status.waiting": "等待中",
  "pending.status.standby": "備用",
  "pending.status.processing": "處理中",
  "pending.status.superseded": "已被取代",
  "pending.status.expired": "已過期",
  "pending.status.dismissed": "已忽略",
  "pending.phase.closed": "已關閉",
  "pending.phase.scheduled": "已排程",
  "label.scrollRight": "向右捲動",
  "label.scrollLeft": "向左捲動",
  "transcoding.tab.optical": "光碟",
  "activity.optical": "光碟",
  "optical.settings.title": "光碟",
  "optical.settings.help":
    "從轉碼工作節點光碟機中的藍光與 DVD 光碟匯入電影和劇集。",
  "optical.settings.needsPermission":
    "只有管理系統設定的管理員才能變更光碟設定。",
  "optical.settings.enabled": "從光碟匯入",
  "optical.settings.enabledHelp":
    "關閉時不會列出任何光碟機，也無法讀取任何光碟。",
  "optical.settings.ejectAfterRead": "讀取後退出",
  "optical.settings.ejectAfterReadHelp": "光碟讀取成功後開啟托盤。",
  "optical.workerDrives": "光碟機",
  "optical.driveNumber": "光碟機 {{number}}",
  "optical.inspecting": "正在檢查…",
  "optical.noDrives": "沒有已連線的光碟機。",
  "optical.noDrivesHelp":
    "開啟從光碟匯入並有具備光碟機的工作節點上線後，光碟機會顯示在這裡。",
  "optical.driveState.EMPTY": "無光碟",
  "optical.driveState.LOADING": "正在載入光碟",
  "optical.driveState.READY": "光碟就緒",
  "optical.driveState.READING": "正在讀取",
  "optical.driveState.PERMISSION_DENIED": "無法存取光碟機",
  "optical.driveState.UNAVAILABLE": "沒有回應",
  "optical.driveState.FAULTED": "光碟機故障",
  "optical.driveState.UNKNOWN": "未知",
  "optical.discFormat.UNKNOWN": "其他格式",
  "optical.refusal.disabled": "從光碟匯入已關閉。",
  "optical.refusal.driveNotFound": "該光碟機已不再連線。",
  "optical.refusal.driveBusy": "光碟機正忙於讀取光碟。",
  "optical.refusal.drivePermissionDenied": "工作節點無法存取光碟機。",
  "optical.refusal.discChanged": "光碟機中的光碟已更換。請重新檢查。",
  "optical.refusal.discRemoved": "光碟機是空的。",
  "optical.refusal.anotherDisc":
    "光碟機中是另一張光碟。請放回此匯入正在讀取的光碟。",
  "optical.refusal.discUnreadable": "無法讀取此光碟。",
  "optical.refusal.discCopyProtected":
    "由於此光碟受複製保護，光碟機拒絕讀取其資訊檔案。",
  "optical.refusal.discFormatUnsupported": "不支援此光碟格式。",
  "optical.refusal.navigationTooLarge": "光碟的導覽檔案太大，無法讀取。",
  "optical.refusal.readerUnavailable":
    "用於本次讀取的讀取程式在工作節點上尚未就緒，或無法讀取此光碟。",
  "optical.refusal.readerKeysMissing":
    "FreeMKV 沒有此光碟的金鑰。請用已註冊的 MakeMKV 讀取；如果是 Blu-ray，也可以新增包含其金鑰的金鑰檔案。",
  "optical.refusal.readerRegistrationRequired":
    "MakeMKV 需要註冊金鑰才能讀取此光碟。",
  "optical.refusal.readerCannotOpen": "讀取器無法開啟光碟。",
  "optical.refusal.readerFailed": "讀取器因錯誤而停止。",
  "optical.refusal.workerScratchInsufficient":
    "工作節點沒有足夠的可用空間來讀取光碟。",
  "optical.refusal.scratchInsufficient":
    "Scryer 沒有足夠的可用空間來接收光碟。",
  "optical.refusal.workerDisconnected": "工作節點已中斷連線。",
  "optical.refusal.workerBusy":
    "工作節點正忙於其他工作，拒絕了此操作。請再試一次。",
  "optical.refusal.readIncomplete": "讀取在整張光碟讀完前就結束了。",
  "optical.refusal.uploadFailed": "從工作節點複製到 Scryer 失敗。請再試一次。",
  "optical.refusal.readerStalled":
    "光碟讀取程式不再有進展。如有需要請清潔光碟，然後再試一次。",
  "optical.refusal.workerFailed":
    "光碟機所在的工作節點發生內部錯誤。請再試一次。",
  "optical.refusal.workerRefused":
    "光碟機所在的工作節點因自身問題拒絕了操作。請檢查工作節點後再試一次。",
  "optical.refusal.uploadVerificationFailed":
    "從工作節點收到的副本未通過驗證。",
  "optical.refusal.selectionStale": "光碟的標題已變更。請重新檢查選取內容。",
  "optical.refusal.selectionTooLarge": "選取的標題過多。",
  "optical.refusal.copyExpired": "此光碟的副本已過期。",
  "optical.refusal.previewUnavailable":
    "已連線的工作節點都無法產生預覽。請連線一個使用 Scryer ffmpeg 的工作節點。",
  "optical.refusal.previewLimit": "正在執行的預覽過多。請稍後再試。",
  "optical.refusal.settingInvalid": "路徑過長或包含控制字元。",
  "optical.discFormat.BLU_RAY": "Blu-ray",
  "optical.discFormat.UHD": "UHD Blu-ray",
  "optical.discFormat.DVD": "DVD",
  "optical.refusal.navigationTimedOut": "工作節點未能及時讀完光碟的導覽檔案。",
  "optical.refusal.importNotFound": "此光碟匯入已不存在。",
  "optical.refusal.importNotReady": "光碟尚未檢查，或其讀取已經開始。",
  "optical.refusal.importEnded": "此光碟匯入已結束。",
  "optical.refusal.cursorInvalid": "清單已變更，請重新載入。",
  "optical.refusal.ejectFailed": "無法開啟光碟機托盤。",
  "optical.refusal.workerDisabled": "此工作節點已關閉光碟讀取。",
  "optical.refusal.workerFfmpegUnsupported":
    "此工作節點未使用夠新的 Scryer ffmpeg 建置版，因此無法讀取光碟、顯示選單或產生預覽。請更新該工作節點及其 ffmpeg，並且不要為它設定其他 ffmpeg。",
  "optical.refusal.workerPaused":
    "此光碟機的工作節點已在其所在電腦上暫停。請在該處繼續執行它，然後再試一次。",
  "optical.refusal.keyFileNameInvalid": "請為金鑰檔案使用一般檔案名稱。",
  "optical.refusal.makemkvKeyInvalid":
    "這不是 MakeMKV 註冊金鑰。請檢查是否已完整複製。",
  "optical.refusal.keyFileEmpty": "金鑰檔案是空的。",
  "optical.refusal.keyFileTooLarge": "金鑰檔案最大為 256 MiB。",
  "optical.refusal.keyFileLimit":
    "Scryer 最多保留 16 個金鑰檔案。請先移除一個。",
  "optical.refusal.keyFileNotFound": "該金鑰檔案已不再保留。",
  "optical.refusal.keyFileUploadBusy":
    "正在上傳另一個金鑰檔案。請在其完成後再試一次。",
  "optical.refusal.menuPictureNotFound": "光碟選單沒有這張圖片。",
  "optical.refusal.previewNotFound": "此匯入沒有這個預覽。",
  "optical.refusal.previewCannotBeRemade":
    "無法重新產生此預覽：光碟的副本已不再保留。",
  "optical.refusal.previewTimedOut": "預覽未能及時產生。",
  "optical.refusal.previewTicketInvalid": "此片段已無法開啟。請重新開啟。",
  "optical.refusal.previewTicketExpired": "此片段的存取權已過期。請重新開啟。",
  "optical.drive.import": "匯入",
  "optical.drive.continueImport": "繼續匯入",
  "optical.drive.eject": "退出",
  "optical.ejected": "光碟機托盤已開啟。",
  "optical.importCancelled": "光碟匯入已取消。",
  "optical.imports.title": "光碟匯入",
  "optical.imports.empty": "尚無光碟匯入。",
  "optical.importView.title": "光碟匯入",
  "optical.discImport.titleHeading": "匯入光碟",
  "optical.discImport.chooseTitle": "選擇要將此光碟匯入的媒體庫標題。",
  "optical.discImport.titlePlaceholder": "搜尋媒體庫",
  "optical.menu.pending": "光碟複製完成後，將顯示光碟選單。",
  "optical.menu.fetchingAhead":
    "正在取得並繪製光碟選單… 這可能需要較長時間；期間可以選擇標題。",
  "optical.import.runInBackground": "轉到後臺執行",
  "optical.menu.fetchingProtected":
    "正在從光碟讀取受保護的選單：{{read}} / {{total}}",
  "optical.menu.aheadNoRegistration":
    "選單會在複製之後顯示。如果工作節點上的 MakeMKV 已註冊，選單可在複製之前顯示。",
  "optical.menu.aheadLibraryMissing":
    "選單會在複製之後顯示：工作節點上未安裝 MakeMKV 的函式庫。",
  "optical.menu.aheadLibraryNotLoaded":
    "選單會在複製之後顯示：工作節點上有 MakeMKV 的函式庫，但其系統未能載入它。",
  "optical.menu.aheadNoRoom":
    "選單會在複製之後顯示：工作節點沒有足夠的可用空間來存放選單的檔案。",
  "optical.menu.aheadCopyProtected":
    "選單會在複製之後顯示：由於光碟的複製保護，工作節點無法提前讀取選單。",
  "optical.menu.aheadStalled":
    "選單會在複製之後顯示：工作節點讀取選單時，光碟不再提供資料。",
  "optical.menu.language": "選單語言：{{language}}",
  "optical.menu.java":
    "此光碟的選單是 Java 選單，無法得知其選單項目播放什麼。播放順序、章節畫面和片段仍可使用。",
  "optical.menu.partial":
    "無法完整顯示此光碟的選單，因此可能缺少一些頁面、項目或圖片。",
  "optical.menu.nothing": "此光碟的選單沒有任何可供選擇的頁面。",
  "optical.menu.cutShort": "此光碟的選單在任何頁面完成之前就已中止繪製。",
  "optical.menu.damaged": "無法顯示此光碟的選單：所需的檔案遺失或已損毀。",
  "optical.menu.scrambled": "無法顯示此光碟的選單：其檔案仍處於加密狀態。",
  "optical.menu.limit": "無法顯示此光碟的選單：它需要的記憶體或時間超出限額。",
  "optical.menu.none": "此光碟沒有選單。",
  "optical.menu.unreadable":
    "無法讀取光碟選單。播放順序、章節畫面和片段仍可使用。",
  "optical.menu.page": "第 {{number}} 頁，共 {{count}} 頁",
  "optical.menu.buttonLabel": "按鈕 {{number}}：{{action}}",
  "optical.menu.opensPage": "開啟選單第 {{number}} 頁",
  "optical.menu.heading": "光碟選單",
  "optical.menu.enlarge": "放大",
  "optical.menu.selectsTitle": "選取 {{title}}",
  "optical.menu.selectsTitleChapter": "選取 {{title}}，從第 {{chapter}} 章開始",
  "optical.menu.audioTrack": "音軌 {{number}}",
  "optical.menu.subtitleTrack": "字幕軌 {{number}}",
  "optical.menu.angle": "角度 {{number}}",
  "optical.menu.playAll": "依序播放 {{count}} 個標題，不選取任何內容",
  "optical.menu.playAllAs": "以 {{title}} 播放全部，不選取任何內容",
  "optical.menu.titleNotOffered": "播放一個未提供匯入的標題",
  "optical.menu.selectsNothing": "在此光碟上不選取任何內容",
  "optical.menu.dependsOn.resume": "繼續播放開啟選單時正在播放的標題",
  "optical.menu.dependsOn.before": "播放的內容取決於之前選擇或播放過什麼",
  "optical.menu.dependsOn.random": "隨機播放內容",
  "optical.menu.dependsOn.timer": "播放的內容取決於計時器",
  "optical.menu.dependsOn.selection":
    "播放的內容取決於在另一頁面上選取了哪個按鈕",
  "optical.menu.dependsOn.position": "播放的內容取決於標題播放到了哪裡",
  "optical.menu.dependsOn.unread": "不知道會播放什麼：選單的一部分無法讀取",
  "optical.menu.dependsOn.nowhere": "在此光碟上不通往任何內容",
  "optical.menu.dependsOn.limit": "不知道會播放什麼：它的指令過長，無法追蹤",
  "optical.menu.dependsOn.unknown": "播放的內容只有在光碟播放時才能確定",
  "activity.opticalWaiting": "等待匯入的光碟：{{count}}",
  "optical.discKind.audioCd": "音樂 CD",
  "optical.drive.notVideo": "不是影片光碟",
  "optical.drive.imported": "已匯入",
  "optical.status.starting": "正在列出標題",
  "optical.start.planTranscodeWith": "使用 {{profile}} 轉碼",
  "optical.refusal.startFailed": "無法開始匯入。請重新開始。",
  "optical.refusal.titleNotDecrypted":
    "此標題有一部分仍為加密狀態。請重新讀取。",
  "optical.refusal.titleSyncLost":
    "MakeMKV 為此標題傳回了非影片資料。請重新讀取。",
  "optical.refusal.titleLibraryEnded":
    "MakeMKV 在讀取此標題時停止。請重新讀取。",
  "optical.refusal.titleLibraryMissing": "工作節點上未安裝 MakeMKV 的函式庫。",
  "optical.refusal.titleLibraryNotLoaded":
    "工作節點上有 MakeMKV 的函式庫，但其系統未能載入它。",
  "optical.refusal.titleDiscNotOpened": "MakeMKV 無法開啟光碟。",
  "optical.refusal.titleNoRegistration": "工作節點上的 MakeMKV 未註冊。",
  "optical.refusal.titleNotOnDisc": "光碟不包含此標題的全部影片。",
  "optical.refusal.titleReadStopped": "此標題的讀取已停止。",
  "optical.refusal.titleReadTimedOut": "讀取此標題花費的時間過長。",
  "optical.refusal.titleNoRoom": "工作節點沒有足夠的可用空間存放此標題。",
  "optical.refusal.titleNotWritten": "工作節點無法儲存此標題。",
  "optical.refusal.titleHelperFailed": "工作節點讀取此標題失敗。",
  "optical.cause.rangesNotRead": "未能讀取所選標題的全部影片。",
  "optical.preview.none": "尚無預覽。",
  "optical.earlyPreview.scrambled": "此光碟的預覽會在讀取期間顯示。",
  "optical.earlyPreview.stopped": "預覽的產生已停止。",
  "optical.earlyPreview.notSupported": "此工作節點無法在讀取前產生預覽。",
  "optical.earlyPreview.noTitles": "光碟沒有可預覽的標題。",
  "optical.earlyPreview.titleLimit": "光碟的標題過多，無法全部預覽。",
  "optical.earlyPreview.noPicture": "無法從此標題取得畫面。",
  "optical.earlyPreview.clipUnreadable": "無法讀取此標題的影片來產生預覽。",
  "optical.earlyPreview.decryptFailed": "無法解密光碟的影片來產生預覽。",
  "optical.earlyPreview.noRoom": "工作節點沒有足夠的可用空間存放預覽。",
  "optical.earlyPreview.timedOut": "產生預覽花費的時間過長。",
  "optical.earlyPreview.uploadFailed": "預覽未能送達 Scryer。",
  "optical.preview.showFrames": "顯示章節畫面",
  "optical.preview.show": "預覽",
  "optical.preview.hide": "隱藏預覽",
  "optical.preview.titleNotCopiedYet": "此標題從光碟複製完成後即可預覽。",
  "optical.preview.readFailed": "無法讀取光碟，因此沒有可用來產生預覽的副本。",
  "optical.preview.selectedTitlesOnly":
    "預覽需要整張光碟的副本。此次匯入僅複製您選擇的標題。",
  "optical.preview.discOnWorker":
    "預覽需要 Scryer 上有光碟的副本。此光碟留在讀取它的工作節點上。",
  "optical.preview.waiting": "正在等待可產生預覽的工作節點…",
  "optical.preview.running": "正在產生預覽…",
  "optical.preview.failed": "無法產生預覽。",
  "optical.preview.remake": "重新產生",
  "optical.preview.gone": "此預覽已不再保留。",
  "optical.preview.readIncomplete":
    "無法產生此預覽：光碟副本中缺少所需的檔案。",
  "optical.preview.sheet": "畫面，第 {{number}} 張",
  "optical.status.inspecting": "正在檢查",
  "optical.status.inspectionFailed": "檢查失敗",
  "optical.status.inspected": "已檢查",
  "optical.status.queued": "佇列中",
  "optical.status.reading": "正在讀取",
  "optical.status.heldForDisc": "等待光碟",
  "optical.status.waitingForWorker": "等待工作節點",
  "optical.status.readFailed": "讀取失敗",
  "optical.status.readPaused": "已暫停",
  "optical.status.awaitingSelection": "選擇標題",
  "optical.status.importing": "正在匯入",
  "optical.status.titleFailed": "有一個標題失敗",
  "optical.status.completed": "已完成",
  "optical.status.cancelled": "已取消",
  "optical.status.expired": "已過期",
  "optical.status.failed": "失敗",
  "optical.status.attentionUnknown": "此匯入需要處理。",
  "optical.progress.needsYou": "需要您處理",
  "optical.progress.starting": "正在工作節點上開始讀取光碟",
  "optical.progress.workerReadOf":
    "正在工作節點上讀取光碟：{{read}} / {{total}}",
  "optical.progress.checkingOf":
    "正在工作節點上檢查已讀取的內容：{{checked}} / {{total}}",
  "optical.progress.copyOf": "正在複製到 Scryer：{{received}} / {{total}}",
  "optical.progress.copySoFar": "正在複製到 Scryer：已複製 {{received}}",
  "optical.progress.resuming":
    "正在繼續先前的讀取：已接收 {{received}} / {{total}}",
  "optical.action.view": "檢視",
  "optical.action.review": "審閱",
  "optical.reader.freemkv": "FreeMKV",
  "optical.reader.makemkv": "MakeMKV",
  "optical.reader.dvdcss": "libdvdcss（內建，用於 DVD）",
  "optical.reader.makemkvNetwork":
    "MakeMKV 執行時會透過網路聯絡其開發商，Scryer 無法關閉此行為。",
  "optical.place.worker":
    "從光碟讀取的內容會留在讀取它的工作節點上。該節點製作標題，並且只將標題傳送到 Scryer。",
  "optical.place.profileEncodes":
    "由於讀取光碟的工作節點既無法依品質設定檔將標題編碼，也無法製作標題供其他工作節點編碼，從光碟讀取的內容會傳送到 Scryer。",
  "optical.place.discFormat": "由於這是 DVD，整張光碟會傳送到 Scryer。",
  "optical.place.titlesNotChosen":
    "由於讀取前未選擇標題，整張光碟會傳送到 Scryer。",
  "optical.place.workerTooOld":
    "由於該工作節點的版本無法從自己的副本製作標題，從光碟讀取的內容會傳送到 Scryer。",
  "optical.place.workerCannotCopy":
    "由於該工作節點無法複製標題，從光碟讀取的內容會傳送到 Scryer。",
  "optical.place.workerGetsNoJobs":
    "由於讀取光碟的工作節點目前不會被指派轉碼工作，從光碟讀取的內容會傳送到 Scryer。",
  "optical.place.workerLacksRoom":
    "由於該工作節點沒有足夠的可用空間來製作標題，從光碟讀取的內容會傳送到 Scryer。",
  "optical.place.alreadyStarted":
    "由於先前的讀取已傳送部分內容，從光碟讀取的內容會傳送到 Scryer。",
  "optical.reader.ready": "{{reader}} 就緒",
  "optical.reader.missingExecutable": "{{reader}}：未安裝",
  "optical.reader.missingKeys": "{{reader}}：缺少金鑰檔案",
  "optical.reader.missingRegistration": "{{reader}}：缺少註冊",
  "optical.import.disc": "光碟",
  "optical.import.unlabelled": "無標籤光碟",
  "optical.import.noTitle": "尚未選擇標題",
  "optical.import.copyKeptUntil": "副本保留至 {{date}}",
  "optical.film.target": "匯入至",
  "optical.film.targetHidden": "您無權檢視為此光碟選擇的影片。",
  "optical.film.qualityProfile": "品質設定檔：{{profile}}",
  "optical.film.chooseTitle": "選擇此光碟中哪個標題是電影。只匯入該標題。",
  "optical.mapping.discTitle": "光碟標題",
  "optical.mapping.episodes": "集數",
  "optical.mapping.overlap": "此集也在另一個標題上",
  "optical.split.chaptersOf": "{{title}}，第 {{chapters}} 章",
  "optical.split.chapterOf": "{{title}}，第 {{chapters}} 章",
  "optical.split.open": "依章節分割",
  "optical.split.heading": "依章節分割{{title}}",
  "optical.split.intro": "勾選每個單集開始的章節。每個單集會成為獨立的檔案。",
  "optical.split.chapterAt": "第 {{chapter}} 章 · {{time}}",
  "optical.split.cutClean": "乾淨的起點",
  "optical.split.cutInside": "單集可以從這裡開始，但切點不夠乾淨。",
  "optical.split.cutNotPossible":
    "單集不能從這裡開始：光碟在此章節沒有安全的切點。",
  "optical.split.lastChapter": "使用的最後一章",
  "optical.split.useWhole": "使用整個標題",
  "optical.split.followMenu": "依光碟選單分割",
  "optical.split.unused": "未使用的章節：{{chapters}}",
  "optical.split.parentNotOffered":
    "已依章節分割。請將單集指派給下方的各部分。",
  "optical.split.cleared":
    "已取消連結，因為其標題的分割方式已變更或不再列出：{{episodes}}",
  "optical.split.noMenu": "未分割：光碟沒有可顯示單集起點的選單。",
  "optical.split.menuNotRead": "尚未分割：光碟選單尚未讀取。",
  "optical.split.noChapterButtons":
    "未分割：光碟選單中沒有按鈕通往此標題的章節。",
  "optical.split.startsUnclear":
    "未分割：光碟選單沒有清楚顯示每個單集從哪裡開始。",
  "optical.split.separateTitles": "未分割：光碟已將各單集列為獨立的標題。",
  "optical.split.notSplittable": "此標題無法依章節分割。",
  "optical.mapping.partOf": "{{title}} 的第 {{number}} 項",
  "optical.mapping.playsParts": "依序播放其 {{count}} 個項目",
  "optical.mapping.playAllNotOffered":
    "全部播放：依序播放光碟的其他標題，不會匯入。",
  "optical.mapping.possiblePlayAll":
    "依序播放清單中的兩個標題。請連結此標題，或連結那兩個標題。",
  "optical.mapping.menuButton": "{{title}} 的選單按鈕",
  "optical.mapping.chooseEpisodes": "{{title}} 的集數",
  "optical.mapping.chooseEpisodesPlaceholder": "選擇集數",
  "optical.mapping.playClip": "播放片段",
  "optical.makemkvKey.title": "MakeMKV 註冊金鑰",
  "optical.makemkvKey.help":
    "選用。會傳送給每個使用 MakeMKV 讀取光碟且沒有自己註冊的工作節點。工作節點自己的註冊優先。",
  "optical.makemkvKey.label": "註冊金鑰",
  "optical.makemkvKey.note": "以加密方式儲存。Scryer 不會再次顯示它。",
  "optical.makemkvKey.set": "已儲存註冊金鑰。",
  "optical.makemkvKey.replace": "取代",
  "optical.makemkvKey.savedStatus": "MakeMKV 註冊金鑰已儲存。",
  "optical.makemkvKey.removedStatus": "MakeMKV 註冊金鑰已移除。",
  "optical.registration.worker": "MakeMKV 註冊：工作節點自己的註冊",
  "optical.registration.scryer": "MakeMKV 註冊：來自 Scryer 的金鑰",
  "optical.registration.unregistered": "MakeMKV 註冊：無",
  "optical.registration.unsupported":
    "MakeMKV 註冊：只能在工作節點上設定，它不接受來自 Scryer 的金鑰",
  "optical.registration.unknown": "MakeMKV 註冊：來源不明",
  "optical.registration.keyUnused":
    "MakeMKV 使用工作節點主機上已有的註冊。工作節點持有的金鑰未被使用。",
  "optical.registration.enter": "輸入金鑰",
  "optical.keyFiles.title": "你的金鑰檔案",
  "optical.keyFiles.help":
    "選用。你新增的金鑰檔案會傳送給每個讀取光碟的工作節點，作為其既有金鑰的補充。",
  "optical.keyFiles.never": "Scryer 從不下載金鑰。只會傳送你在此新增的檔案。",
  "optical.keyFiles.add": "新增金鑰檔案",
  "optical.keyFiles.empty": "尚未新增金鑰檔案。工作節點會使用其既有的金鑰。",
  "optical.keyFiles.added": "新增於 {{date}}",
  "optical.keyFiles.heldBy": "持有的工作節點：{{count}}",
  "optical.keyFiles.unrecorded": "沒有記錄的金鑰檔案",
  "optical.keyFiles.unrecordedHelp":
    "它位於 Scryer 的金鑰資料夾中，但不在資料庫中，例如在還原較舊的備份之後。它不會傳送給工作節點。在您移除之前，Scryer 會一直保留它。",
  "optical.keyFiles.addedStatus": "已新增金鑰檔案。",
  "optical.keyFiles.removedStatus": "已移除金鑰檔案。",
  "optical.keyFiles.uploading": "正在上傳金鑰檔案… {{percent}}%",
  "optical.workers.startedWithout":
    "此工作節點啟動時未啟用光碟讀取，因此無法在此開啟。",
  "optical.workers.readDiscs": "讀取光碟",
  "optical.refusal.selectionLocked":
    "所選標題已在複製或已在媒體櫃中，因此無法再變更選擇。",
  "optical.refusal.selectionInvalid":
    "這些標題無法一起匯入。請選擇此光碟中的標題，每個只選一次。",
  "optical.refusal.episodesRequired":
    "請為每個選取的標題指定劇集，或將其排除。",
  "optical.refusal.episodeChosenTwice":
    "此標題包含的某一集也在另一個標題上。每一集只能指定給一個標題。",
  "optical.refusal.episodeNotInTitle":
    "此標題上有一集不屬於該影集的分集。請重新選擇它的劇集。",
  "optical.refusal.episodeSeasonsMixed":
    "此標題的劇集來自不同的季。一個標題只能包含同一季的劇集。",
  "optical.refusal.titlePlayAll":
    "此標題會依序播放其他選取的標題。請將其排除。",
  "optical.refusal.titleDuplicate":
    "此標題播放的內容與另一個選取的標題相同。請只選擇其中一個。",
  "optical.refusal.titleUnsupported":
    "Scryer 無法複製此標題：光碟讀取器無法辨識其內容。請不要選取它。",
  "optical.unsupportedCause.HOLDS_ON_STILL": "其中一部分會停在靜止畫面。",
  "optical.unsupportedCause.CLIP_TRACKS_DIFFER":
    "它的各個片段的影片、音訊和字幕軌不完全相同。",
  "optical.unsupportedCause.CLIP_DESCRIPTION_UNUSABLE":
    "光碟上對其中一個片段的描述無法使用。",
  "optical.unsupportedCause.CLIP_FORMATS_DIFFER":
    "它的各個片段的影片或音訊格式不完全相同。",
  "optical.unsupportedCause.CLIP_UNSUPPORTED":
    "其中一個片段的格式 Scryer 無法讀取。",
  "optical.refusal.titleNavigationUnsupported":
    "Scryer 無法追蹤光碟如何播放此標題，因此無法得知其內容。",
  "optical.refusal.titleStill": "此標題是靜止畫面。",
  "optical.refusal.titleRepeatsClip":
    "此標題會多次播放光碟的同一部分，就像選單背後的循環畫面。",
  "optical.refusal.titleDeleted": "在放置此標題之前，媒體櫃中的標題已被刪除。",
  "optical.refusal.importCancelled": "在放置此標題之前，匯入已被取消。",
  "optical.refusal.titleNotRetryable":
    "沒有標題在缺少檔案的情況下結束，因此無需重試。",
  "optical.refusal.readNotAcceptable":
    "沒有所選標題正在等待讀取未能完整讀取的檔案，因此沒有可接受的讀取。",
  "optical.refusal.profileNotFound":
    "該品質設定檔或其使用的轉碼配置已不存在。請選擇其他品質設定檔。",
  "optical.workers.title": "光碟讀取",
  "optical.workers.help":
    "Scryer 是否在各工作節點上讀取光碟，以及各工作節點擁有的讀取器。",
  "optical.workers.empty": "沒有已連線的工作節點讀取光碟。",
  "optical.workers.unnamed": "未命名的工作節點",
  "optical.workers.builtIn": "內建",
  "optical.title.running": "複製中",
  "optical.title.placed": "已在媒體櫃",
  "optical.title.held": "已暫緩",
  "optical.title.failed": "失敗",
  "optical.title.cancelled": "已取消",
  "optical.import.chosenTitles": "所選標題",
  "optical.import.titlesPlaced": "{{total}} 個中有 {{placed}} 個已在媒體櫃",
  "optical.import.confirm": "確認選擇",
  "optical.import.retry": "重試",
  "optical.import.retryAll": "全部重試",
  "optical.import.unreadableHeld":
    "此標題的部分內容可能未被讀取：{{files}}。依原樣使用這次讀取，或清潔光碟後重新讀取。",
  "optical.import.readsDisagreeHeld":
    "兩次讀取光碟時，下列檔案的資料不同：{{files}}。依原樣使用第一份副本，或清潔光碟後重新讀取。",
  "optical.import.acceptRead": "使用這次讀取",
  "optical.import.acceptReadAll": "全部使用這次讀取",
  "optical.import.unlistedTitle": "光碟已不再列出的標題",
  "optical.refusal.driveReadError":
    "光碟有部分無法讀取。原因可能是光碟本身（刮痕、汙漬或灰塵），也可能是光碟機。請由中心向外輕輕擦拭光碟，然後重新讀取。如果再次停止，請改用另一台光碟機。",
  "optical.refusal.readHashMismatch":
    "讀取的部分內容與光碟本身的校驗碼不符。再讀取一次通常即可解決。",
  "optical.refusal.readsDisagree": "兩次讀取光碟時，同一個檔案的資料不同。",
  "optical.refusal.readerAuthRefused":
    "光碟機不允許讀取器解鎖此光碟。請再讀取一次，或在下方選擇其他讀取器。",
  "optical.refusal.readerDriveUnresolved":
    "MakeMKV 無法確定此光碟在哪個光碟機中，因此未讀取任何內容。請再讀取一次，或在下方選擇其他讀取器。",
  "optical.refusal.titleNotMapped": "MakeMKV 不單獨提供此標題。",
  "optical.refusal.titleTooLarge":
    "此標題超出了為其預留的空間，因此未傳送。請重新讀取。",
  "optical.refusal.titlesModeUnavailable":
    "工作節點的 MakeMKV 無法讀取個別標題。Scryer 會改為讀取整張光碟。",
  "optical.refusal.titleScanRequired": "請先用 MakeMKV 列出光碟的標題。",
  "optical.refusal.titleScanTimedOut":
    "MakeMKV 列出光碟標題耗時過長。Scryer 會改為讀取整張光碟。",
  "optical.refusal.titleNotOffered":
    "所選標題中有無法單獨讀取的標題。請選擇其他標題。",
  "optical.refusal.titleNotListed": "MakeMKV 未列出此標題。",
  "optical.refusal.titleClipNotOffered":
    "MakeMKV 僅將其作為較長標題的一部分提供。",
  "optical.refusal.titleListedMoreThanOnce":
    "MakeMKV 列出了多個可能是此標題的標題。",
  "optical.refusal.titleClipsDiffer":
    "MakeMKV 中的此標題播放的是其他影片檔案。",
  "optical.refusal.titleUndescribed":
    "MakeMKV 提供的此標題資訊過少，無法單獨讀取。",
  "optical.refusal.pieceRangeInvalid": "此標題沒有這些章節。",
  "optical.refusal.piecesOverlap":
    "所選的兩個部分包含同一章節。每個章節只能屬於一個部分。",
  "optical.refusal.pieceMultiAngle": "此標題有多個攝影機角度，無法分割。",
  "optical.refusal.pieceCutInsideClip":
    "光碟在其中一個章節沒有安全的切點。請讓單集從其他章節開始。",
  "optical.refusal.pieceStartUnclear":
    "Scryer 無法判斷其中一個章節在光碟上的起點。請選擇其他章節。",
  "optical.refusal.titlePartOfClip":
    "此標題僅播放影片檔案的一部分，MakeMKV 無法單獨讀取該部分。",
  "optical.refusal.titleReadError":
    "無法為此標題讀取光碟。請清潔光碟，然後重新讀取。",
  "optical.refusal.titleHashMismatch":
    "收到的此標題與工作節點讀取的不一致。請重新讀取。",
  "optical.refusal.titleReadFailed":
    "MakeMKV 無法為此標題產生檔案。請重新讀取。",
  "optical.refusal.titleNotRead": "此標題未讀取。請重新放入光碟並再次讀取。",
  "optical.refusal.workerCopyGone":
    "工作節點已沒有此光碟的副本。請重新放入光碟並再次讀取。",
  "optical.refusal.workerCopyDamaged":
    "工作節點上此光碟的副本已損毀。請重新放入光碟並再次讀取。",
  "optical.read.stoppedTitle": "讀取在結束前停止了",
  "optical.read.stoppedUnknown": "讀取因 Scryer 無法確定的原因停止。",
  "optical.read.nothingLost":
    "沒有任何損失：光碟和你的選擇保持不變，可以重新開始讀取。",
  "optical.read.earlierKept":
    "上一次讀取及其所有檔案均已保留。你仍可將其用於下方的標題，或重新讀取光碟。",
  "optical.read.triedHeading": "已嘗試的讀取器",
  "optical.read.triedFinished": "已完成",
  "optical.read.triedSame": "因上述原因停止",
  "optical.read.workerSaid": "工作節點的說明",
  "optical.cause.driveCheck": "開始讀取前無法檢查光碟機。",
  "optical.cause.navigation": "無法讀取光碟的導覽檔案。",
  "optical.cause.menuClips": "工作節點無法取得用來繪製光碟選單的檔案。",
  "optical.cause.scratchRoom": "工作節點沒有足夠的可用空間來複製光碟。",
  "optical.cause.rereadRoom":
    "工作節點沒有足夠的可用空間在保留的檔案之外再次複製光碟。",
  "optical.cause.scratchFolder": "工作節點無法準備其工作資料夾。",
  "optical.cause.notStarted": "此讀取程式不能用於這張光碟，因此沒有啟動。",
  "optical.cause.output": "工作節點無法理解讀取程式的回報。",
  "optical.cause.message": "讀取程式給出自己的訊息後停止。",
  "optical.cause.error": "讀取程式回報了錯誤。",
  "optical.cause.exited": "讀取程式發生錯誤而結束。",
  "optical.cause.killed": "工作節點的系統終止了讀取程式。",
  "optical.cause.noEnd": "讀取程式停止時沒有說明結果。",
  "optical.cause.noTree": "讀取程式已結束，但沒有留下可用的光碟副本。",
  "optical.cause.imageNotUnpacked": "工作節點無法解開讀取程式製作的光碟副本。",
  "optical.cause.dvdNotOpened": "libdvdcss 無法開啟此光碟。",
  "optical.cause.dvdKeyNotFound": "libdvdcss 找不到此光碟影片的金鑰。",
  "optical.cause.dvdStillScrambled": "libdvdcss 讀取的部分影片仍處於加密狀態。",
  "optical.cause.dvdKeyWrong": "libdvdcss 找到的金鑰與此光碟的影片不符。",
  "optical.cause.dvdNotPlaced":
    "光碟沒有說明其全部影片所在的位置，因此 libdvdcss 無法讀取。",
  "optical.cause.dvdSectorNotRead": "libdvdcss 無法讀取此光碟的部分影片。",
  "optical.cause.dvdChecksFailed":
    "libdvdcss 已讀取光碟，但影片未通過檢查，因此沒有傳送任何內容。",
  "optical.cause.scanTimedOut": "列出光碟標題耗時過長。",
  "optical.cause.scanTooLarge": "MakeMKV 給出的光碟標題清單過大或不完整。",
  "optical.cause.fileNotReported": "讀取程式始終沒有回報光碟的某個檔案已複製。",
  "optical.cause.fileIncomplete": "讀取程式只複製了某個檔案的一部分。",
  "optical.cause.fileMissing": "讀取程式的副本中缺少一個檔案。",
  "optical.cause.fileAmbiguous": "工作節點無法判斷哪個已複製的檔案才是所需的。",
  "optical.cause.fileLength": "某個已複製的檔案大小不正確。",
  "optical.cause.fileUnopened": "工作節點無法開啟某個已複製的檔案。",
  "optical.cause.folder": "工作節點無法在讀取程式的副本中尋找檔案。",
  "optical.cause.upload": "無法將某個檔案從工作節點傳送到 Scryer。",
  "optical.cause.fileKept": "工作節點無法移除其已傳送檔案的副本。",
  "optical.cause.keptInUse": "工作節點仍在使用此次讀取先前嘗試所保留的檔案。",
  "optical.cause.damaged": "部分檔案包含讀取程式無法讀取的內容。",
  "optical.cause.unvouched":
    "所有檔案都已複製，但讀取程式無法確認它們是否正確。",
  "optical.cause.readsDisagree": "兩次讀取光碟時，部分檔案的資料不同。",
  "optical.cause.notHeld": "正在讀取的光碟已不在光碟機中。",
  "optical.cause.titleNotSent": "部分所選標題未複製。",
  "optical.cause.titleNotMapped": "MakeMKV 沒有提供與此標題相符的單一標題。",
  "optical.cause.titleTooLarge": "標題超出了為其預留的空間。",
  "optical.cause.titleNoFile": "MakeMKV 沒有為此標題產生檔案。",
  "optical.upload.refused": "Scryer 拒絕了該檔案。",
  "optical.upload.busy": "Scryer 過於忙碌，無法接收該檔案。",
  "optical.upload.timedOut": "Scryer 未及時回應。",
  "optical.upload.connection": "與 Scryer 的連線失敗。",
  "optical.upload.sourceUnreadable": "工作節點無法讀取正在傳送的檔案。",
  "optical.upload.sourceDamaged":
    "工作節點保留待傳送的檔案在從光碟讀取後已有變動。",
  "optical.upload.storeFull": "Scryer 的轉碼暫存資料夾已滿。",
  "optical.upload.storeFailed": "Scryer 無法寫入其轉碼暫存資料夾。",
  "optical.upload.chunkMismatch": "檔案的一部分送達時與傳送的內容不一致。",
  "optical.upload.incomplete": "檔案的部分內容未送達。",
  "optical.upload.stopped": "工作節點停止了傳送。",
  "optical.upload.workerFailed": "工作節點發生內部錯誤。",
  "optical.fact.file": "檔案：{{file}}",
  "optical.fact.affected": "受影響：{{count}}/{{total}}",
  "optical.fact.files": "受影響的檔案：{{count}}",
  "optical.fact.read": "已從光碟讀取：{{read}}/{{total}}",
  "optical.fact.expected": "預期：{{size}}",
  "optical.fact.found": "實際：{{size}}",
  "optical.fact.needed": "需要：{{size}}",
  "optical.fact.free": "可用：{{size}}",
  "optical.fact.code": "代碼：{{code}}",
  "optical.read.gotAsFar":
    "讀取停止時，{{total}} 中已有 {{received}} 到達 Scryer。",
  "optical.read.readerLabel": "下次讀取使用的讀取器",
  "optical.read.readerAutomatic": "自動",
  "optical.read.readerAutomaticHelp":
    "對於 DVD，先用 libdvdcss。然後在 MakeMKV 已註冊時用 MakeMKV，再用 FreeMKV。",
  "optical.read.readerAlone": "只使用此讀取器，不備援。",
  "optical.read.again": "重新讀取",
  "optical.attempt.of": "第 {{attempt}} 次嘗試，共 {{most}} 次",
  "optical.attempt.filesKept": "已完成並保留的檔案：{{finished}} / {{total}}",
  "optical.attempt.nextAt": "下次嘗試：{{time}}",
  "optical.attempt.paused":
    "所有嘗試都失敗了。已完成的檔案會保留：重試可從這些檔案繼續，或取消匯入。",
  "optical.attempt.lastFailure": "上次失敗：{{reason}}",
  "optical.read.hashesUnverified":
    "本次讀取無法驗證光碟的校驗碼，因此其檔案在未驗證的情況下讀取。",
  "optical.disc.removable": "可以取出光碟了。",
  "optical.disc.ejected": "光碟已退出，可以取出。",
  "optical.disc.ejectFailed": "光碟未退出：{{reason}} 可以手動取出。",
  "optical.import.cancelDescription":
    "此次匯入以及為其從光碟讀取的所有內容都會被捨棄。已放入媒體庫的標題保持不變。",
  "optical.import.keepImport": "保留匯入",
  "optical.refusal.readUnvouched":
    "讀取器結束時未回報問題，但無法確認已完整讀取此標題。",
  "optical.refusal.existingFilesUnanswered":
    "所選的某一集或電影已有檔案。請指明是否取代。",
  "optical.refusal.existingFileKept":
    "媒體庫中已有此標題的檔案，且回答是保留它。",
  "optical.refusal.dolbyVisionLost":
    "使用此品質設定檔會使某個所選標題失去 Dolby Vision。請選擇原樣複製影片的品質設定檔，或不選該標題。",
  "optical.refusal.profileNotEncodable":
    "沒有已連線的工作節點能使用此品質設定檔編碼。請連接能夠編碼的工作節點，或選擇其他設定檔。",
  "optical.refusal.titleFailed": "此標題失敗，且 Scryer 未記錄原因。請重試。",
  "optical.status.titleHeld": "有一個標題需要處理",
  "optical.refusal.readNotDescrambled":
    "從此光碟讀取的部分內容仍為加密狀態，無法播放。請清潔光碟後重新讀取。",
  "optical.refusal.readIncompleteTitle":
    "從此光碟讀取的內容在此標題結束之前就中斷了。請清潔光碟後重新讀取。",
  "optical.import.notDescrambledHeld":
    "此標題的一部分仍為加密狀態，無法播放：{{files}}。請清潔光碟後重新讀取，或直接使用這次讀取的結果。",
  "optical.import.incompleteHeld":
    "這次讀取在此標題結束之前就中斷了：{{files}}。請清潔光碟後重新讀取，或直接使用這次讀取的結果。",
  "optical.evidence.vouched": "已檢查：此標題已完整讀取。",
  "optical.evidence.damaged": "已檢查：此標題的一部分已損毀。",
  "optical.evidence.notDescrambled": "已檢查：此標題的一部分仍為加密狀態。",
  "optical.evidence.incomplete": "已檢查：此標題缺少結尾部分。",
  "optical.evidence.inconclusive": "已檢查，但無法確定此標題是否已完整讀取。",
  "optical.evidence.badAt":
    "{{size}} 已損毀，第一處位於 {{file}} 的磁區 {{sector}}。",
  "optical.import.unvouchedHeld":
    "讀取器未回報問題，但無法確認已完整讀取此標題：{{files}}。依原樣使用這次讀取，或重新讀取光碟。",
  "optical.start.series": "讀取光碟並匯入標題 ({{count}})",
  "optical.start.film": "讀取光碟並匯入電影",
  "optical.start.planTitles": "只讀取所選標題 ({{count}})",
  "optical.start.planDisc": "讀取整張光碟",
  "optical.start.planSize": "約 {{size}}",
  "optical.start.planRemux": "保留為 Remux",
  "optical.start.planRemuxSize": "保留為約 {{size}} 的 Remux",
  "optical.start.planTranscode": "轉碼",
  "optical.start.cannot": "這次匯入還不能開始。{{reason}}",
  "optical.start.profileNotEncodable":
    "轉碼設定檔「{{profile}}」編碼為 {{format}}，但沒有已連線的工作節點能做到。請連接能夠編碼的工作節點，或選擇其他品質設定檔。",
  "optical.start.paused": "轉碼已暫停。光碟可以讀取，但其標題會等到轉碼恢復。",
  "optical.start.scheduleOpens":
    "此工作節點的轉碼排程將於 {{time}} 開放。光碟現在可以讀取；其標題從那時起編碼。",
  "optical.start.scheduleNever":
    "此工作節點的轉碼排程從不允許編碼。光碟可以讀取，但其標題會等到排程變更。",
  "optical.answers.heading": "這次匯入的問題",
  "optical.answers.profileOfTitle": "作品自己的設定檔",
  "optical.answers.dolbyVision":
    "使用此品質設定檔會使以下標題失去 Dolby Vision：{{titles}}。請選擇原樣複製影片的設定檔，或不選這些標題。",
  "optical.answers.unvouched": "如果讀取器未回報問題，則使用這次讀取",
  "optical.answers.unvouchedHelp":
    "有些讀取器無法確認每個檔案都已完整讀取。已回報損壞的標題仍會等你處理。",
  "optical.answers.existing": "媒體庫中已有以下標題的檔案：{{titles}}",
  "optical.answers.replace": "取代現有檔案",
  "optical.answers.replaceHelp":
    "與任何升級一樣，只有新檔案就位後才會移除舊檔案。",
  "optical.answers.keep": "保留現有檔案",
  "optical.answers.keepHelp": "除非你變更此回答，否則不會匯入光碟中的該標題。",
  "optical.answers.given": "你的回答",
  "optical.answers.unvouchedHeld": "讀取器無法確認已完整讀取的標題會等你處理。",
  "optical.answers.unvouchedUsed": "如果讀取器未回報問題，則使用其讀取結果。",
  "optical.answers.unvouchedUsedBy":
    "如果讀取器未回報問題，則使用其讀取結果。由 {{name}} 於 {{time}} 接受。",
  "optical.answers.existingReplaced": "現有檔案會被取代。",
  "optical.answers.existingKept": "現有檔案會被保留。",
  "optical.answers.nothingAsked": "這次匯入無需回答任何問題。",
  "optical.answers.save": "儲存回答",
  "optical.mapping.change": "變更",
  "optical.mapping.details": "{{title}} 的詳細資訊",
  "optical.mapping.remove": "移除 {{title}}",
  "optical.mapping.removed": "已移除",
  "optical.mapping.restore": "重新加入 {{title}}",
  "optical.mapping.notImported": "不匯入",
  "optical.assign.playAll":
    "此按鈕會依序播放所有集數，因此無法連結到單一集數。請點擊該集本身的按鈕。",
  "optical.assign.listing": "正在將 {{title}} 加入清單…",
  "optical.assign.notImportable": "{{title}} 無法匯入，因此未連結任何內容。",
  "optical.assign.buttonHolds": "{{action}}；包含 {{episodes}}",
  "optical.suggestions.otherTitle":
    "TheDiscDB 收錄了此光碟，但不是此影集的光碟，因此沒有建議。",
  "optical.suggestions.filled": "由 Scryer 填寫",
  "networkShares.title": "網路共用",
  "networkShares.help": "Scryer 會自行連線到 NAS 或其他電腦上的共用資料夾。",
  "networkShares.empty": "尚無網路共用。",
  "networkShares.share": "共用資料夾",
  "networkShares.passwordKeep": "留空以保留目前的密碼",
  "networkShares.domain": "網域（選填）",
  "networkShares.requireEncryption": "要求加密連線",
  "networkShares.add": "新增共用資料夾",
  "networkShares.changeAccount": "變更帳戶",
  "networkShares.checking": "正在檢查…",
  "networkShares.space": "可用 {{available}}，共 {{total}}",
  "networkShares.protectionEncrypted": "加密連線",
  "networkShares.protectionSigned": "已簽署的連線，未加密",
  "networkShares.protectionUnprotected": "未受保護的連線",
  "networkShares.failed": "網路共用要求失敗。",
  "networkShares.noSharesFound": "伺服器未向此帳戶提供任何共用資料夾。",
  "error.reason.NETWORK_SHARE_HOST_INVALID": "伺服器必須是主機名稱或 IP 位址。",
  "error.reason.NETWORK_SHARE_NAME_INVALID":
    "請輸入一個共用資料夾名稱，不含斜線。",
  "error.reason.NETWORK_SHARE_PORT_INVALID": "連接埠必須介於 1 到 65535 之間。",
  "error.reason.NETWORK_SHARE_ACCOUNT_INVALID": "使用者名稱、密碼或網域過長。",
  "error.reason.NETWORK_SHARE_ALREADY_ADDED": "此共用資料夾已新增。",
  "error.reason.NETWORK_SHARE_LIMIT": "無法再新增網路共用。",
  "error.reason.NETWORK_SHARE_NOT_FOUND": "此網路共用已不存在。",
  "error.reason.NETWORK_SHARE_IN_USE":
    "媒體庫資料夾或資源回收筒位於此共用資料夾上。",
  "error.reason.NETWORK_SHARE_HOST_NOT_FOUND": "找不到伺服器名稱。",
  "error.reason.NETWORK_SHARE_UNREACHABLE": "無法連線到伺服器。",
  "error.reason.NETWORK_SHARE_CONNECTION_REFUSED": "伺服器拒絕了連線。",
  "error.reason.NETWORK_SHARE_TIMED_OUT": "伺服器未及時回應。",
  "error.reason.NETWORK_SHARE_CONNECTION_LOST": "與伺服器的連線已中斷。",
  "error.reason.NETWORK_SHARE_SIGN_IN_REFUSED":
    "伺服器拒絕了使用者名稱或密碼。",
  "error.reason.NETWORK_SHARE_GUEST_ONLY": "伺服器以訪客身分登入了此帳戶。",
  "error.reason.NETWORK_SHARE_SESSION_REFUSED":
    "伺服器拒絕為此帳戶開啟工作階段。",
  "error.reason.NETWORK_SHARE_ENCRYPTION_UNAVAILABLE": "伺服器無法加密連線。",
  "error.reason.NETWORK_SHARE_ENCRYPTION_REQUIRED":
    "伺服器要求加密，這需要使用者名稱和密碼。",
  "error.reason.NETWORK_SHARE_SHARE_NOT_FOUND":
    "伺服器上沒有該名稱的共用資料夾。",
  "error.reason.NETWORK_SHARE_ACCESS_DENIED": "此帳戶無權開啟該共用資料夾。",
  "error.reason.NETWORK_SHARE_BAD_ANSWER": "無法讀取或信任伺服器的回應。",
  "error.reason.NETWORK_SHARE_NOT_BUILT_IN":
    "此 Scryer 版本無法連線到網路共用。",
  "error.reason.NETWORK_SHARE_MEDIA_INSPECTION_UNSUPPORTED":
    "無法從網路共用讀取光碟映像檔與媒體診斷。",
  "error.reason.NETWORK_SHARE_FAILED": "無法使用該共用資料夾。",
  "networkShares.stepServer": "伺服器",
  "networkShares.stepAccount": "帳戶",
  "networkShares.chooseServer": "選擇伺服器",
  "networkShares.searchAgain": "重新搜尋",
  "networkShares.searching": "正在網路中尋找檔案伺服器…",
  "networkShares.searchFailed": "無法搜尋網路。",
  "networkShares.noServersFound": "沒有檔案伺服器回應。",
  "networkShares.unnamedServer": "未命名的伺服器",
  "networkShares.foundNote":
    "這些伺服器在您的網路中有回應。Scryer 只會連線到您選擇的那一台。",
  "networkShares.typeAddress": "輸入伺服器名稱或位址",
  "networkShares.connect": "連線",
  "networkShares.connecting": "正在連線…",
  "networkShares.addressUnreadable": "這不是有效的伺服器。",
  "networkShares.signInTo": "登入 {{server}}",
  "networkShares.guest": "訪客",
  "networkShares.chooseShare": "選擇 {{server}} 上的共用資料夾",
  "networkShares.connectedAsGuest": "已以訪客身分連線。",
  "networkShares.connectedAs": "已以 {{username}} 身分連線。",
  "networkShares.useAccount": "使用帳戶",
  "networkShares.typeShare": "輸入共用資料夾的名稱",
  "tvApp.comingUp": "即將播出",
  "tvApp.recentlyFinished": "最近完成",
  "tvApp.recentSearches": "最近搜尋",
  "tvApp.removeRecentSearch": "從最近搜尋中移除「{{text}}」",
  "tvApp.downloadNoTitle": "「{{name}}」未連結到媒體庫中的影片",
  "tvApp.moreOptions": "更多選項",
  "tvApp.phoneSetup": "在手機或電腦上設定",
  "tvApp.phoneSetupNote": "使用鍵盤操作 Scryer 的所有功能",
  "tvApp.phoneShareNote": "改在那裡輸入位址和密碼",
  "tvApp.serverNote": "位址、版本、檔案存取權限與停止伺服器",
  "tvApp.openFullAppHere": "在此開啟完整應用程式",
  "tvApp.openFullAppNote": "適合滑鼠或觸控，不適合遙控器",
  "tvApp.shareAdded": "已新增 {{share}}",
  "tvApp.shareRemoved": "已移除 {{share}}",
  "tvApp.shareRemoveNote":
    "移除後，Scryer 會停止使用此共用資料夾並清除其帳號資料。不會刪除任何檔案。",
  "tvApp.more": "更多",
  "tvApp.refreshTitle": "重新整理此影片",
  "tvApp.refreshStarted": "正在重新整理 {{title}}",
  "tvApp.searchEpisode": "搜尋此集",
  "tvApp.emptyHomeNote": "從手機或電腦新增影片。",
  "tvSetup.lookTitle": "選擇外觀",
  "tvSetup.lookBody": "按 OK 即可套用外觀並立即查看。隨時可在設定中變更。",
  "tvSetup.privacySrrdbShort": "還原檔案名稱",
  "tvSetup.privacyDiscdbShort": "藍光標題查詢",
  "tvApp.shareRemoveAsk": "要移除 {{share}} 嗎？",
  "validation.wholeNumberRange": "請輸入 {{min}} 到 {{max}} 之間的整數。",
  "validation.fieldRequired": "{{field}} 為必填欄位。",
  "error.reason.OIDC_ISSUER_INVALID":
    "請輸入完整的 https:// 簽發者網址，不要包含使用者名稱、查詢或片段。",
  "error.reason.OAUTH_CLIENT_ID_INVALID": "用戶端 ID 空白或過長。",
  "error.reason.OAUTH_CLIENT_SECRET_INVALID": "用戶端密鑰無效。",
  "error.reason.OAUTH_ENDPOINT_INVALID":
    "提供者給出的網址 Scryer 無法使用。其網址必須以 https:// 開頭。",
  "error.reason.OAUTH_CA_CERTIFICATE_INVALID": "無法讀取提供者的 CA 憑證。",
  "error.reason.OAUTH_PROVIDER_UNREACHABLE":
    "無法連線至提供者。請檢查其網址以及是否正在執行。",
  "error.reason.OAUTH_PROVIDER_TIMEOUT": "提供者未及時回應。",
  "error.reason.OAUTH_PROVIDER_TLS":
    "提供者的憑證遭拒絕。如果它使用私人 CA，請新增該憑證。",
  "error.reason.OAUTH_PROVIDER_ADDRESS_REFUSED":
    "提供者位於私人位址，此處不允許使用。",
  "error.reason.OAUTH_PROVIDER_UNAVAILABLE":
    "對提供者的上一次請求剛剛失敗。請稍候再試。",
  "error.reason.OAUTH_PROVIDER_HTTP_STATUS": "提供者傳回錯誤。請檢查其網址。",
  "error.reason.OAUTH_RESPONSE_TOO_LARGE": "提供者的回應過大。",
  "error.reason.OAUTH_RESPONSE_MALFORMED":
    "無法讀取提供者的回應。請檢查其網址。",
  "error.reason.OIDC_DISCOVERY_INVALID": "提供者的探索文件不完整或無效。",
  "error.reason.OIDC_DISCOVERY_ISSUER_MISMATCH":
    "提供者使用的簽發者 URL 不同。請完全依照提供者給出的內容輸入簽發者。",
  "error.reason.OIDC_DISCOVERY_UNSUPPORTED":
    "提供者不支援 Scryer 登入所需的某項功能。",
  "error.reason.OIDC_JWKS_INVALID": "提供者沒有 Scryer 可用的簽署金鑰。",
  "sso.issuerChangeAction": "變更簽發者",
  "networkShares.removeTitle": "移除 {{name}}？",
  "networkShares.removeDescription":
    "Scryer 會中斷與此共用資料夾的連線並忘記其帳戶。共用資料夾內的檔案保持不變。",
  "settings.overlays.contentRatingValuesHelp":
    "依該國家/地區的寫法原樣填寫分級，以逗號分隔，例如 PG-13, TV-14。將「顯示條件」留空即可對任何值顯示。隱藏優先。",
  "settings.weaverLinkAfterSaving":
    "可以將 API 金鑰留空，儲存後不需金鑰即可連線至 Weaver。",
};

export default zh_TW;

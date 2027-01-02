import type { LocaleDictionary } from "../types";

const zh_CN: LocaleDictionary = {
  "settings.defaultMonitorType": "新作品的默认监控方式",
  "settings.defaultMonitorTypeHelp":
    "添加或请求作品时的初始选项。现有作品与列表订阅不受影响。",
  "settings.libraryDefaultTitleTags": "新作品的标签",
  "settings.libraryDefaultTitleTagsHelp":
    "会加到每个添加至此媒体库的作品，无论是手动添加、从列表添加或批准请求添加。由媒体库扫描找到的作品及已在此处的作品不受影响。",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "不支持此 Prowlarr 版本。请将 Prowlarr 升级到 2.0 或更高版本。",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND": "找不到 Proxy 设置。",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "下载客户端已指派 Proxy，但 Proxy 保存库未连接。",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "找不到恢复搜索工作。",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "发布下载 URL 无效。",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED": "不支持的发布旗标。",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "发布名称与来源为必填，且长度必须有上限。",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "所选的客户端需要发布协议。",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE": "发布大小不得为负数。",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "发布 URL 或旗标列表超过输入上限。",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "发布 URL 必须使用 HTTP、HTTPS 或有效的 magnet。",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED": "需要替换密码。",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID": "解析出的 NZB 字节无效。",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "找不到路由指定的下载客户端。",
  "error.reason.ACQUISITION_INFINIDYSK_API_KEY_REQUIRED":
    "InfiniDysk 需要 API 密钥。",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd 需要 API 密钥或用户名／密码。",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND": "找不到此待寻项目。请刷新页面。",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED": "搜索执行者已禁用。",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "搜索执行者已不存在。",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE": "搜索执行者无法使用。",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID": "已保存的搜索媒体类型无效。",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED": "需要搜索媒体类型。",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED": "不支持的搜索媒体类型。",
  "error.reason.ACQUISITION_SEARCH_RUNNING": "已有取得搜索正在执行。",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "不支持的已保存搜索版本。",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID": "季与集必须包含数值。",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED": "季与集为必填。",
  "error.reason.ACQUISITION_SEASON_INVALID": "季必须是整数。",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "整季包搜索对象没有可搜索的作品名称或外部 ID。",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID": "季值无效。",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "已有同名的做种配置文件。",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND": "找不到做种配置文件。",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "所选的媒体库无法使用，或与此端点不相容。",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "所选的季已不符合此作品。请刷新作品后再试一次。",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "剧集电影搜索对象没有可搜索的名称。",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE": "内容超过暂存大小上限。",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "此作品正在移动中。移动完成后即可搜索。",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "找不到作品。",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "找不到所选的作品。",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "作品没有名称或外部 ID。",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "指派的传输 Proxy 设置无效。",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND": "找不到待寻项目。",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID": "已保存的待寻类型无效。",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Weaver 工作身分无效。",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID": "Weaver 工作 ID 无效。",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "此 Weaver 版本过旧，无法用于 Torrent。请更新 Weaver 以用于 Torrent。",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "API 密钥仅限可管理系统设置的用户使用。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "开发用 API 密钥宣告必须具有唯一的查询 ID。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "开发用 API 密钥宣告无效。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "开发用 API 密钥查询 ID 与用户管理的密钥冲突。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "开发用 API 密钥查询 ID 的密钥不同。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "开发用 API 密钥的拥有者不存在。",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "由环境变量创建的 API 密钥由 SCRYER_DEV_API_KEYS 管理。",
  "error.reason.API_KEY_EXPIRED_REVOKED": "API 密钥已过期或已撤销。",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "API 密钥标签不得包含控制字符。",
  "error.reason.API_KEY_LABEL_REQUIRED": "API 密钥标签为必填。",
  "error.reason.API_KEY_LABEL_TOO_LONG": "API 密钥标签不得超过 120 个字符。",
  "error.reason.API_KEY_OWNER_DISABLED": "API 密钥拥有者已禁用。",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS": "API 密钥拥有者已不存在。",
  "error.reason.API_KEY_VALUE_INVALID": "API 密钥无效。",
  "error.reason.API_KEY_PERMISSION_NOT_HELD":
    "只能为 API 密钥授予您拥有的权限。",
  "error.reason.API_KEY_PERMISSION_NOT_OFFERED": "API 密钥不能管理用户或权限。",
  "error.reason.API_KEY_LIBRARY_NOT_FOUND": "为此 API 密钥选择的媒体库不存在。",
  "error.reason.API_KEY_NOT_FOUND": "您没有使用此 ID 的有效 API 密钥。",
  "error.reason.API_KEY_OUTSIDE_KEY_PERMISSIONS":
    "此 API 密钥未获授权执行此操作。",
  "apiKeys.permissions.selectEverything": "全部授予",
  "apiKeys.permissions.description":
    "密钥只能执行此处授予且您本人也有权执行的操作。密钥永远不能管理用户或权限。",
  "apiKeys.permissions.mcpAccess": "允许 MCP",
  "apiKeys.permissions.mcpAccessDescription":
    "允许 AI 助手通过 Scryer 的 MCP 端点使用此密钥。",
  "apiKeys.permissions.chooseSome": "请为此 API 密钥至少选择一项权限。",
  "apiKeys.permissions.unableToSave": "无法保存此 API 密钥的访问权限。",
  "apiKeys.permissions.fullAccess": "完全访问",
  "apiKeys.permissions.limited": "受限",
  "apiKeys.permissions.mcp": "MCP",
  "apiKeys.permissions.editAccess": "编辑访问权限",
  "apiKeys.permissions.editTitle": "API 密钥访问权限",
  "apiKeys.permissions.editDescription": "选择“{{label}}”可以执行的操作。",
  "apiKeys.permissions.limitKey": "将此密钥限制为所选权限",
  "apiKeys.permissions.limitKeyDescription": "受限密钥无法再次获得完全访问。",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "无法取得应用程序更新通知。",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "拒绝覆写现有的应用程序备份。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag 与当前的应用程序更新通知不符。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag 不得为空。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion 与当前的应用程序更新通知不符。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion 必须比执行中的版本更新。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion 不得为空。",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "此安装不符合应用程序升级资格。",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "安装程序摘要无效。",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "可用空间不足以进行应用程序升级。",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "已有应用程序升级工作正在执行。",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "应用程序升级日志记录了不支持的阶段。",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "应用程序升级日志使用了不支持的结构。",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "没有可用的应用程序更新通知。",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "执行中的执行档没有上层目录。",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "找不到应用程序升级执行纪录。",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "升级信息列表的标记与 expectedTag 不符。",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "升级信息列表的版本与 expectedVersion 不符。",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "您没有执行此动作的权限。",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "您没有此媒体库的访问权。",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "额外文件排入队列无法取代现有媒体。",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "额外文件排入队列尚不支持合集范围。",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "额外文件排入队列需要作品或单集范围。",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "额外文件排入队列只支持作品与单一集数范围。",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "额外文件的作品排入队列只支持电影作品。",
  "error.reason.CATALOG_ANIME_SERIES_ANIDB_ID_UNKNOWN":
    "AniDB 中不存在此 AniDB ID。",
  "error.reason.CATALOG_ANIME_SERIES_ANIDB_RECORD_UNAVAILABLE":
    "AniDB 中没有此剧集的可用记录。",
  "error.reason.CATALOG_ANIME_SERIES_CREATE_DISABLED":
    "元数据服务目前不会根据 AniDB 或 MyAnimeList ID 添加剧集。",
  "error.reason.CATALOG_ANIME_SERIES_MAL_ID_UNKNOWN":
    "未找到与此 MyAnimeList ID 对应的剧集。",
  "error.reason.CATALOG_ANIME_SERIES_PENDING":
    "此动漫的元数据仍在收集中。请稍后重试。",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "合集范围不支持最佳发布搜索。",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND": "找不到黑名单项目。",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "不支持变更作品的媒体类型，因为作品无法在媒体库之间移动。",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "必须提供至少一个合集字段。",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED": "合集索引为必填。",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "找不到合集。",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED": "合集类型为必填。",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN": "未知的合集类型。",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "目录中缺少某个已设置的质量配置文件。",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "删除磁盘上的文件前，需要确认删除预览。",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "此作品已有下载在队列中。",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED": "所选的下载客户端已禁用。",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "所选的下载客户端不存在。",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "所选的下载客户端不符合资格。",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED": "必须提供至少一个集数字段。",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER": "此集缺少集数编号。",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER": "此集缺少季编号。",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "找不到此集。",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "单集搜索需要指定季。",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED": "集数类型为必填。",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "未知的集数类型。",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "现有的下载已无法安全取代。",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "此外部 ID 已指派给其他作品。",
  "error.reason.CATALOG_INDEXER_UNKNOWN": "所选的索引器中有一个未知。",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "找不到互动式发布搜索。",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "找不到媒体库。",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "某个标签同时列在添加与移除中；请择一。",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "此发布是 magnet 链接，没有可下载的文件。",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "此媒体文件已有删除作业正在执行。",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND": "找不到媒体文件。",
  "error.reason.CATALOG_MEDIA_FILE_NOT_LINKED_TO_EPISODE": "此文件不包含该集。",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "中继数据语言必须是 eng、spa、fra、deu、ita、por、kor、zho、jpn、nld、ces 或 rus 之一。",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "最低可用性必须是 announced、in_cinemas 或 released 之一。",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "最低可用性只适用于电影作品。",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "一次最多可下载 50 个发布。",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND": "找不到电影实体。",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG 没有返回此电影的元数据。",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "电影搜索不能包含季或集。",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "电影作品没有标准文件夹路径。",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "这不是已定义的标签；必须由管理员先在“设置”中添加才能套用。",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "尚未设置质量配置文件；请选择全域、分类、媒体库或作品的配置文件。",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "此发布没有可用的下载来源。",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "待处理的重新命名参照了已不存在的作品标签。",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "主要电影文件只能为电影作品、剧集电影文件或单集文件设置。",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "请只提供作品 ID 或查询其中之一。",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "请至少选择一个要下载的发布。",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "此发布已不在搜索结果中。请重新搜索。",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "此发布没有协议。",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "此发布没有可用的下载来源。",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "发布大小与签署的候选项目不符。",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId 必须参照作品所属媒体库的根目录。",
  "error.reason.CATALOG_ROOT_REQUIRED": "作品所属媒体库必须至少有一个根目录。",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED": "搜索查询为必填。",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "所选的文件位于作品的标准电影文件夹之外。",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "所选的发布文件超过 64 MiB 的下载套件上限。",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "剧集电影不属于此作品。",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND": "找不到剧集电影链接。",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND": "找不到剧集电影。",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED": "必须提供至少一部剧集电影。",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "剧集电影搜索不能包含季或集。",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE": "SMG ID 必须是正数。",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND": "SMG 没有此作品的剧集。",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID": "快照 JSON 无效。",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "快照作品遗失或不明确。",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS": "快照作品已不存在。",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "必须提供至少一个要添加或移除的标签。",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "此类型的作品没有剧集中继数据。",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "一部作品最多可有 50 个标签；此变更会超过上限。",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED": "不支持的作品媒体类型。",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED": "必须提供至少一个作品字段。",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED": "需要作品身分。",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "作品名称为必填。",
  "error.reason.CATALOG_TITLE_REQUIRED": "必须提供至少一部作品。",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "作品标签在重新命名待处理期间已变更。",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "同时进行的互动式搜索过多。",
  "error.reason.CATALOG_TVDB_ID_INVALID": "TVDB ID 必须是数字。",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "候选转换必须指明其预期的状态。",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "生命周期动作步骤完成时必须附带尝试结果。",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "生命周期规则已有此作品的有效候选项目。",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "生命周期序列进度每页最多接受 100 个候选项目。",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "一般生命周期工作派送必须从派送中状态开始。",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "失败的生命周期序列标记缺少失败步骤 ID。",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "已接受的生命周期工作回执需要实际的工作执行 ID。",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "生命周期序列成员资格在确认不符合之前为终止状态。",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "生命周期工作回执的状态转换必须指明预期状态。",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "生命周期序列回执投影最多接受 700 个步骤。",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "重试的生命周期动作步骤必须推进其尝试次数。",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "此生命周期规则有动作纪录；请改为禁用。",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "生命周期动作步骤与其已保存的序列身分不符。",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "生命周期动作步骤的认领必须开始一个非负的执行中尝试。",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "失败的生命周期序列标记没有保留其步骤前缀。",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "生命周期动作步骤的认领有无效的目标身分。",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "成功的生命周期序列标记缺少完整的步骤证据。",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "生命周期终止标记与已保存的步骤证据不符。",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "生命周期序列终止标记与候选项目的终止状态不一致。",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "生命周期序列终止标记的预期步骤 ID 无效。",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED": "插件已不再安装。",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "插件设置需要已安装的插件。",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "取代质量配置文件需要范围。",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "列出质量配置文件需要范围。",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "复制的规则集必须是一般用户规则。",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "规则集不属于所要求的规则包。",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "删除设置覆盖需要设置范围和键。",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "此设置键存在于多个类别中。",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "读取设置需要设置范围和键。",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "更新设置需要设置范围和键。",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY": "设置值不得为空。",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "找不到字幕提供方设置。",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "必须提供至少一个字幕提供方设置字段。",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY": "未知的设置键。",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "备份 blob 内容不是有效的 base64。",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "备份 blob 内容缺少 base64 字节。",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "备份数据列包含不支持的 PostgreSQL bytea 值。",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "还原的数据库未通过外部索引键验证。",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "备份数据列包含超出 SQLite i64 范围的整数。",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "备份数据列包含不支持的数值。",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "备份数据列缺少必要字段。",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "备份数据列的必要字段为 null。",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED": "无法导入备份数据列。",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID": "备份数据列无效。",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT": "备份数据列必须是对象。",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE": "无法读取备份数据列。",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING": "缺少备份数据表内容。",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "备份的数据表集合与当前的还原目录不符。",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "备份数据列包含空白的必要时间戳记。",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "数据库迁移检查失败；有待执行的迁移。",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "仅 PostgreSQL 支持从已准备的备份目录还原。",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE 未包含密码。",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "无法读取 SCRYER_DB_PASSWORD_FILE。",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "PostgreSQL 数据存储 URL 必须包含数据库名称。",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "PostgreSQL 数据存储 URL 必须包含主机。",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "无法在数据存储 URL 上设置 PostgreSQL 密码。",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "PostgreSQL 数据存储需要 SCRYER_DB_PASSWORD、SCRYER_DB_PASSWORD_FILE 或 URL 中的密码。",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "PostgreSQL 数据存储 URL 必须明确指定 sslmode。",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "不支持此 PostgreSQL SSL 模式。",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "无法在数据存储 URL 上设置 PostgreSQL 用户名。",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "PostgreSQL 数据存储需要 SCRYER_DB_USER 或 URL 中的用户名。",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "无法编码还原的领域事件内容。",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "无法压缩还原的发布说明。",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "无法编码还原的发布说明。",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "存在的还原发布说明被编码为 null。",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID": "还原的值包含无效的 JSON。",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "某个必要的还原值为 null。",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "还原的数据表列数与备份不符。",
  "error.reason.DATASTORE_URL_INVALID": "SCRYER_DB_URL 无效。",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "数据存储 URL 必须使用 SQLite 或 PostgreSQL。",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "不支持某个探索内容变更类型。",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND": "找不到探索首页主打项目。",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "探索增量重新加载解析出超过 250 个变更对象，超过 SMG 上限。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "某个待处理的探索变更具有无效的先前对象 JSON。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "某个待处理的探索变更具有无效的原始对象 JSON。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "某个待处理的探索变更缺少原始对象 JSON。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "某个待处理的探索变更缺少对象键。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "某个待处理的探索重新比对缺少先前的对象键。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "某个待处理的探索移除缺少对象键。",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "下载客户端设置 JSON 无效。",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "下载客户端设置 JSON 无效。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "已保存的远程路径映射无效。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "某行远程路径对应重复了已对应的远程路径。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "每行远程路径对应都必须使用 REMOTE => LOCAL 格式。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "远程路径对应的本地路径必须是绝对路径。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "远程路径对应的远程路径不能以空白结尾。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "远程路径对应的远程路径不能以空白开头。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "某行远程路径对应缺少本地路径。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "某行远程路径对应缺少远程路径。",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "此插件当前没有进行中的安装。",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "找不到此集。",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED": "您没有此媒体库的访问权。",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "外部账号已链接至其他提供方身分。",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE": "此账号已链接至其他用户。",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "不支持外部应用程序的 API 版本。",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "无法判断外部应用程序的版本。",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "外部应用程序未报告 API 版本。",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST": "来源 URL 的主机无效。",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE": "导入会话已不存在。请重新连接。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "来源 URL 属于其他应用程序。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID": "来源 URL 无效。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "来源 URL 不得包含查询字符串或片段。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "无法连接到来源应用程序。请检查 URL 并确认它正在执行。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "来源应用程序拒绝了 API 密钥。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "对来源应用程序的请求过多。请稍后再试。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "来源应用程序未提供预期的 API。请检查 URL 及其基础路径。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "来源应用程序返回了 Scryer 无法读取的回应。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "来源应用程序返回的数据超过 Scryer 可接受的量。",
  "error.reason.RULE_IMPORT_INVALID_REQUEST": "此规则导入请求无效。",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "此导入已使用不同的来源开始。请开始新的导入。",
  "error.reason.RULE_IMPORT_NOT_OWNED": "此规则导入不存在或属于其他用户。",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "执行中的规则导入过多。请等待其中一个完成。",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED": "此来源需要 API 密钥。",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer 尚无法转换此来源的规则。",
  "error.reason.RULE_IMPORT_FETCH_FAILED": "无法从来源应用程序读取规则。",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "来源的规则数量超过单次导入可接受的量。",
  "error.reason.RULE_IMPORT_INTERRUPTED": "规则导入在完成前被中断。",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS": "已有同名规则，因此已跳过。",
  "error.reason.RULE_IMPORT_ITEM_FAILED": "无法导入此规则。",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "无法从来源读取部分质量配置文件。",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "来源参照的已连接应用程序数量超过单次导入可读取的量。",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "此自订格式使用了 Scryer 无法转换的条件，因此未保存任何规则。",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "无法读取此自订格式，因此未保存任何规则。",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "各质量配置文件对此格式的评分不同，且 Scryer 无法将其中部分对应到单一 Scryer 质量配置文件。在您审查前，此规则评分为 0。",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer 无法依自身设置准备导入。未保存任何规则。",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "分数沿用同名的 Scryer 质量配置文件。",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "所有质量配置文件对此格式的评分皆为 0，因此规则评分为 0。",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "无法转换此规则群组，因此已保存为待手动完成的起始规则。",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr 返回的数据超过单次导入可读取的量。",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "无法读取 Maintainerr 的规则群组。",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "无法读取 Maintainerr 的规则目录。",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "Maintainerr 的规则群组数量超过单次导入可接受的量。",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "无法读取 Maintainerr 返回的 Sonarr 或 Radarr 质量配置文件。",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "不支持此版本的外部应用程序；需要更新的主要版本。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "无法将媒体库根目录认领为作品文件夹。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "无法将此文件夹与其他作品拥有的文件夹比较。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "无法检查其他作品拥有的文件夹。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "无法检查作品文件夹。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "无法解析作品文件夹。",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "此文件夹已属于其他作品。",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "作品记录的文件夹是媒体库根目录而非作品文件夹；请先修正作品的文件夹。",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "此文件夹与其他作品拥有的文件夹重叠。",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "无法认领位于其媒体库根目录之外的作品文件夹。",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "资源回收还原目的地与其他作品拥有的文件夹重叠；回收的文件已保留。",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "资源回收还原路径位于作品当前拥有的文件夹之外；还原前请先处理文件夹变更。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "此作品已拥有另一个文件夹。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "保存期间作品的文件夹已变更。请重新加载后再试一次。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "作品文件夹必须是绝对路径，且不得往上层目录移动。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "作品文件夹所在的磁盘机或磁盘区不见了。",
  "error.missingDriveNamed":
    "无法访问作品文件夹 {{titleFolder}}：磁盘机或磁盘区 {{missingDrive}} 不见了。",
  "error.downloadClientFolderBehindLinkNamed":
    "下载客户端设置中的一个文件夹是链接，或需要经过链接才能到达。请改为输入此路径：{{realPath}}",
  "error.downloadClientFolderUnreachableNamed":
    "无法使用下载客户端设置中的文件夹 {{folder}}。请确认它是 Scryer 可以访问的现有文件夹的完整路径。",
  "error.weaverVersionUnsupportedNamed":
    "Torrent 需要 Weaver {{requiredVersion}} 或更新版本；此 Weaver 报告的版本为 {{reportedVersion}}。",
  "error.downloadSubmitPayloadTooLargeForClientNamed":
    "下载客户端 {{clientName}} 无法接收此发布：所需的请求大小为 {{requestBytes}}，而此客户端的上限为 {{limitBytes}}。",
  "error.unprovenLinkLeftBehindNamed":
    "在目的地创建的链接无法证明是来源文件，且无法移除，因此仍位于 {{leftBehindPath}}。来源已保留；再试之前请先检查该路径。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "作品文件夹路径为必填。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "某个已设置的媒体根目录是空的。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "某个已设置的媒体根目录不是目录。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "某个已设置的媒体根目录是符号链接。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "某个已设置的媒体根目录无法使用。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "某个已设置的媒体根目录无法读取。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_ACCESS_DENIED":
    "网络共享不允许访问此路径。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_LINK_COUNT_UNKNOWN":
    "此文件位于网络共享上，而网络共享不会说明文件是否还有其他硬链接，因此已保留该文件。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_NOT_CONNECTED": "网络共享未连接。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_UNREACHABLE": "网络共享未响应。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_UNREADABLE":
    "无法读取网络共享上的此路径。",
  "error.reason.HTTP_API_EXPLORER_DISABLED": "API 浏览器已禁用。",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE": "API 浏览器访问模式重复。",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID": "API 浏览器访问模式无效。",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED": "API 浏览器会话已变更。",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "API 浏览器需要网页会话。",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID": "授权标头无效。",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND": "找不到备份套件。",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "备份下载授权无效。",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "需要备份下载授权。",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID": "备份文件名称无效。",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND": "找不到备份中继数据。",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "不接受以查询字符串传递备份下载票证。",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID": "发布下载请求无效。",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "默认管理员种子在初始化期间已变更。",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "具有此查询 ID 的 API 密钥并非由环境变量管理。",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "验证会话已失效。",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED": "Emby 账号已禁用。",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "Emby 管理员无法列出 API 密钥。",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID": "Emby 头像标识符无效。",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID": "Emby 基础 URL 无效。",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "Emby 基础 URL 不能包含路径。",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "Emby 基础 URL 必须是不含认证信息、查询或片段的绝对 HTTP(S) URL。",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Emby Connect 认证信息无效。",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "Emby Connect 账号无法访问设置的服务器。",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Emby Connect 登录失败。",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID": "Emby 认证信息无效。",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID": "Emby 认证无效。",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID": "Emby 端点 URL 无效。",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "Emby 账号必须是本地管理员。",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "Emby 服务器身分与已保存的连接不符。",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "提供的 URL 不是 Emby 服务器。",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "Emby API 密钥无效或无法列出用户。",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED": "Emby 用户验证失败。",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "认领时必须提供外部账号身分。",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND": "找不到外部账号。",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "Jellyfin 账号必须是管理员才能创建 Scryer API 密钥。",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Jellyfin 管理员认证信息无效。",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "Jellyfin 管理员令牌无法列出 API 密钥。",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "Jellyfin API 密钥无法使用。",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "Jellyfin API 密钥 URL 无效。",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "Jellyfin API 密钥无效或没有列出用户的权限。",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "Jellyfin 验证 URL 无效。",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID": "Jellyfin 基础 URL 无效。",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "Jellyfin 连接基础 URL 不得包含查询或片段。",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Jellyfin 认证信息无效。",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "提供的 URL 未表明自己是 Jellyfin 服务器。",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "Jellyfin 系统信息 URL 无效。",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "Jellyfin 用户列表 URL 无效。",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID": "Jellyfin 用户 ID 无效。",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "Jellyfin API 密钥无效或无法列出用户。",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID": "Jellyfin 用户 URL 无效。",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Jellyfin 用户验证失败。",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "无法移除最后一个可用的登录方式。",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "找不到登录验证挑战。",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "媒体服务器基础 URL 无效。",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "媒体服务器刷新需要 API 密钥。",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "媒体服务器目录扫描需要 API 密钥。",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "读取媒体服务器信号需要提供方用户 ID。",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth 客户端已禁用或无法使用。",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND": "找不到 OAuth 授权。",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "通行密钥删除会话已过时。",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "通行密钥注册会话已过时。",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED": "已不需要变更密码。",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID": "Plex 验证令牌无效。",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED": "需要 Plex 验证令牌。",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "Plex 刷新需要选择服务器。",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "Plex 目录扫描需要选择服务器。",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "Plex 账号没有设置服务器的访问权。",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "Plex 令牌无效或无法列出用户。",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE": "恢复码更换会话已过时。",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND": "找不到 TOTP 挑战。",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND": "找不到 TOTP 认证。",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "TOTP 禁用会话已过时。",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "TOTP 注册会话已过时。",
  "error.reason.IDENTITY_USER_NOT_FOUND": "找不到用户。",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND": "找不到用户界面设置。",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "找不到 WebAuthn 挑战。",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "找不到 WebAuthn 凭据。",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "找不到进行中的导入串流。",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "压缩包探索超过目录或深度上限。",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "压缩包探索超过项目上限。",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "压缩包项目跳脱了解压缩目录。",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "正在解压缩下载的压缩包；导入会等待完成。",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "下载的解压缩文件夹中有非 Scryer 为其创建的内容；已保留原状。请清空该文件夹，然后重试导入。",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "先前解压缩下载的压缩包失败；尚未到下一次尝试的时间。",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "下载的压缩包解压缩失败；导入稍后会再试。",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "解压缩下载的压缩包耗时过久；导入稍后会再试。",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "下载的压缩包每次解压缩都失败；请重试导入以再试一次。",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "下载的压缩包解压缩先前已被阻止；请重试导入以再试一次。",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "已下载，但文件并不比媒体库中现有的好。已在所有索引器上封锁，不会再次下载。",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "在暂存输出之前，解压缩需要已解析的导入目的地。",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "此压缩包内含巢状超过 2 层的压缩包。",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "此压缩包内含超过 16 个巢状压缩包。",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "压缩包比对到作品，但解压缩的文件无法在不复制的情况下移到作品的目的地。",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "压缩包输出目录不在暂存工作区内。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "压缩包插件不支持解压缩此压缩格式。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "压缩包插件信息列表的输出不是一般文件。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "压缩包插件的信息列表列出的解压缩包案大小不同。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "压缩包插件的输出包含符号链接。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "压缩包插件的输出包含过多目录。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "压缩包插件的输出包含过多项目。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "压缩包插件的输出包含过多文件。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "压缩包插件的输出超过 2 TiB 上限。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "压缩包插件的输出不是一般文件。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "压缩包插件的输出过大。",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "压缩包比对到作品，但无法在作品的目的地下重新解压缩。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "压缩包来源位于其自身的解压缩输出中。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "压缩包来源中继数据跳脱了其来源目录。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "压缩包来源中继数据超过项目上限。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "压缩包来源中继数据必须指向一般文件。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "压缩包来源不是一般目录。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_ON_NETWORK_SHARE":
    "无法解压网络共享上的压缩包。下载必须位于本地文件夹中。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "压缩包来源不得为符号链接。",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "压缩包暂存输出目录不是空的。",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Sonarr 或 Radarr 导入检查结果已无法获取。请重新开始检查。",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "要求重试时导入已变更；请刷新其纪录。",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "记录的清理没有有效的路由归属。",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "清理定位器被重复使用，或身分不明确。",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID": "记录的清理状态无效。",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "拒绝删除下载客户端的输出根目录。",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "拒绝删除下载客户端内容，因为它与已设置的媒体库根目录重叠。",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "客户端未报告下载已完成；导入重试无法重新开始失败或进行中的下载。",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "此客户端工作 ID 现在属于其他下载；请对保留的文件使用手动导入。",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "客户端报告的字幕不是一般文件。",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "客户端报告的字幕是重新分析点。",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "客户端返回了不同的下载身分；请刷新后重试。",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "尚未检测到已完成的下载；检测到后请再次释放。",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "已完成的来源没有可信的下载身分；请使用手动导入。",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "因为来源已不再保有该文件，副本已保留在目的地。",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "无法判断现有目的地是否就是来源文件本身。未移除任何内容。若显示了保留路径，来源会在该处而非其原本名称。",
  "error.reason.IMPORT_DESTINATION_CONTENT_DIFFERS":
    "目的地名称已被一个并非由此导入放置的文件占用，且其内容与来源不同。两个文件均已保留。",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "现有目的地就是来源文件本身，移除来源会移除唯一的副本。未移除任何内容。",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "目的地已有一个并非此次导入放置的文件。未取代该处任何内容。",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "光碟导入目标必须与其明确的集数对应完全相符。",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "光碟选择不能包含另外的单集或剧集电影目标。",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "光碟选择无效或超过对应上限。",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "光碟标题需要各自不同且明确的单集对应。",
  "error.reason.IMPORT_DISK_FULL": "磁盘空间不足，无法导入文件。",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED": "此下载已在导入中。",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "此下载已处理完毕；请刷新其纪录。",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "此下载正在等待导入重试核对。",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "下载忙碌中或导入已变更；请刷新后重试。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "下载客户端已完成的下载无法用于内容清理。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "下载客户端设置已不符合此来源；请使用手动导入。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND": "找不到下载客户端。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "下载客户端路径对应的本地根目录无法使用。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "下载客户端内容清理检查点不是目录。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "下载客户端内容清理需要已设置的客户端 ID。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "下载客户端内容路径必须是绝对路径。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "下载客户端内容路径不是文件、目录或符号链接。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "下载客户端内容路径位于客户端的输出根目录之外。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "下载客户端内容路径经过符号链接。",
  "error.reason.IMPORT_DOWNLOAD_FAILED": "下载失败；导入前请重试下载。",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "此下载包含超过 256 组压缩包。",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "此下载尚无稳定的身分；其来源将继续保留。",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "此下载的导入没有可据以授权释放的作品。",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "下载内容目录已不再是实际目录。",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "下载内容目录的项目过多，无法安全清点。",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "某个下载内容清点项目不是安全的相对路径。",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "无法确定客户端当前的下载状态；请在其纪录可用时再试一次。",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "此下载仍在导入中；完成后再释放其来源。",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "您没有任何媒体库的访问权。",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED": "无法加载此集。",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "找不到此集。",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "分集光碟需要播放标题对应；电影光碟无法对应集数。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "外部导入设置多次列出同一个项目。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "外部导入设置的 instanceId 重复。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "外部导入设置的密钥草稿不能为空；请改为清除草稿。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "某个外部导入设置密钥过长。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "外部导入设置密钥不能为空。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "外部导入设置每种类型最多支持 500 个覆写。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "外部导入设置最多支持 25 个实例 API 密钥。",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "无法访问解压缩的压缩包工作区。",
  "error.reason.IMPORT_FILE_NOT_FOUND": "找不到来源文件。",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "文件内容在导入后已变更；保留来源与客户端项目。",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "文件内容清理需要持久的工作归属。",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "文件内容归属未经验证；保留来源与客户端项目。",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "无法解析此下载来自的抓取；可以解析后请再次释放。",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "导入的视频没有档名主体。",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "导入的视频没有上层目录。",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "Scene 字幕的磁盘配额不足；已保留工作区。",
  "error.reason.IMPORT_IO_FAILED": "文件系统操作失败。",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED": "您没有此媒体库的访问权。",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "手动导入候选 ID 必须是唯一的。",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "手动导入候选 ID 为必填。",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "至少需要一个手动导入候选项目。",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "某个手动导入集数目标不属于此作品。",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "手动导入集数目标无法使用。",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "手动导入文件必须有文件名称。",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "手动导入文件位于受信任的来源根目录之外。",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "手动导入文件路径位于受信任的来源根目录之外。",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "无法访问手动导入文件。",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "手动导入映射只能指向一集或一部关联的电影，不能同时指向两者。",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "手动导入映射必须指向一集或一部关联的电影。",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "无法访问手动导入路径。",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "手动导入请求的执行者已不存在。",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "手动导入请求缺少执行者。",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "某个手动导入剧集电影目标不属于此作品。",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "手动导入剧集电影目标无法使用。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "手动导入来源的标准下载身分有冲突。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE": "手动导入来源不是文件。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "手动导入来源根目录不是文件或目录。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "手动导入来源根目录为必填。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "无法访问手动导入来源根目录。",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "手动导入的作品与抓取此下载的 Scryer 提交不符。",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "手动选择的作品不是此下载当初提交时的作品。",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "某个已对应的光碟集数已不属于导入的作品。",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "媒体文件在导入中继数据发布前已变更。",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND": "找不到媒体文件。",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "无法安全升级此文件，因为无法解析任何已设置的媒体根目录。",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "多个 Scene 字幕对应到相同目的地；已保留来源。",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "较新的导入尝试拥有此下载；请刷新其纪录。",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES": "此导入并未保留其来源。",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "没有可重试的已完成导入尝试；请使用手动导入。",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "NZBGet 清理身分已变更。",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "移除 NZBGet 纪录会删除保留或未验证的数据。",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "NZBGet 原生删除的上层目录无法使用。",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "NZBGet 原生删除路径未经验证。",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "此下载的 NZBGet 清理信息已无法获取。",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "拒绝升级，因为旧文件位于当前的媒体根目录之外；在现有文件被移动、取代或删除之前，请保留旧的根目录设置。",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "内容目录的归属未经验证；拒绝删除共享目录。",
  "error.reason.IMPORT_PAYLOAD_SHARE_LOCATION_UNRESOLVED":
    "导入此下载时使用的网络共享文件夹不再指向已保存的位置；其文件已保留。",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "内容与资源回收根目录重叠。",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "下载客户端内容路径不得为文件系统根目录，也不得往上层目录移动。",
  "error.reason.IMPORT_PERMISSION_DENIED": "文件系统拒绝了导入的访问。",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Prowlarr 导入检查结果已无法获取。请重新开始检查。",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "导入纪录与其已完成的来源身分冲突；请使用手动导入。",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "拒绝升级，因为无法解析旧文件根目录的回收站设置。",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "升级期间拒绝取代旧文件，因为它不是一般文件。",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "释放这些来源也会释放某个您无权处理导入之作品的导入。",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "找不到导入。",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "此导入重试已在执行中或正在等待核对。",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND": "找不到重试导入纪录。",
  "error.reason.IMPORT_DOWNLOAD_NO_LONGER_TRACKED":
    "此导入一直未完成，Scryer 已不再跟踪其下载。",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "已停止自动导入重试：多次尝试都没有进展。修正原因后请重试导入。",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "已保存的光碟选择在导入中继数据发布前已变更。",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "超过 Scene 字幕总大小上限；已保留工作区。",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "无法取得 Scene 字幕的传递内容。",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "Scene 字幕目的地已存在且内容不同；已保留来源。",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "超过 Scene 字幕目录项目上限。",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "超过 Scene 字幕目录巢状上限。",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "超过 Scene 字幕文件数量上限；已保留工作区。",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "Scene 字幕控制代码位于其拥有的工作区之外，或是重新分析点。",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "Scene 字幕控制代码路径不是有效的 UTF-16。",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "Scene 字幕位于其拥有的工作区之外。",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "Scene 字幕不是大小受限的一般文件。",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "Scene 字幕不是一般文件。",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "Scene 字幕路径元件无效。",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "Scene 字幕路径包含符号链接。",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID": "Scene 字幕路径无效。",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "Scene 字幕路径没有文件名称。",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "超过 Scene 字幕大小上限。",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "暂存 Scene 字幕需要自有的压缩包工作区。",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "Scene 字幕暂存工作区无法使用。",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "Scene 字幕工作区身分已变更。",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "计划脚本需要计划。",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "找不到脚本。",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "脚本创建后无法变更其触发条件。",
  "error.reason.IMPORT_SOURCE_JOB_FAILED": "来源下载失败。",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE": "手动导入来源无法使用。",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "只有失败或跳过的导入可以重试。",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "升级期间拒绝取代旧文件，因为它是符号链接。",
  "error.reason.IMPORT_UNAVAILABLE": "此导入已无法取消。",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH": "压缩包项目路径不安全。",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "由于准备替换文件失败，已保留现有文件。",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "拒绝升级，因为回收站路径不安全。",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "您没有执行此动作的权限。",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "API 密钥看起来是遮罩后的预留位置－请输入实际的密钥。",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "请指派一个索引器，以通过其目的地测试 HTTP/3 CONNECT。",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "基础 URL 不得包含内嵌的认证信息。",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED": "基础 URL 必须包含主机。",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "基础 URL 必须使用 http 或 https。",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "挑战解决器 Proxy 不接受用户名或密码。",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED": "客户端 ID 为必填。",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED": "客户端名称不能为空。",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED": "客户端类型为必填。",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "此下载已在处理中。",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "此下载已处理完毕；没有可忽略的内容。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "下载客户端设置无效。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "找不到下载客户端设置。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "下载客户端不支持索引器所需的所有协议类别。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "此下载客户端不支持密码重试。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "必须提供至少一个下载客户端字段。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "下载客户端项目 ID 为必填。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "下载客户端名称为必填。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "不支持此下载客户端类型。",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "此下载当前的状态无法手动导入。",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND": "找不到下载提交。",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE": "此下载已无法进行手动导入。",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "测试对外路由前请先启用此 Proxy。",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "某个必填字段是空的。",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "无法处理保留的来源。",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "HTTP/3 CONNECT 端点必须是 https://host[:port]，不含路径、查询或片段。",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "HTTP/3 CONNECT 需要 https 端点。",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "HTTP Proxy 基础 URL 必须使用 http 或 https。",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "索引器设置 ID 为必填。",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID": "索引器设置无效。",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "索引器设置必须是 JSON 对象。",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND": "找不到索引器设置。",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "索引器连接测试未返回有效的 Newznab caps 文件。",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "索引器连接测试失败。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "下载客户端连接测试失败。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FOLDER_UNREACHABLE":
    "无法使用下载客户端设置中的文件夹。请确认它是 Scryer 可以访问的现有文件夹的完整路径。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_READ_ONLY_FOLDER_INSIDE_WRITABLE":
    "下载客户端设置中的一个只读文件夹位于客户端可以修改的文件夹内。请选择互不重叠的文件夹。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_WRITABLE_FOLDER_INSIDE_WRITABLE":
    "下载客户端设置中的一个可写文件夹位于客户端可以修改的另一个文件夹内。请选择互不重叠的文件夹。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FOLDER_BEHIND_LINK":
    "下载客户端设置中的一个文件夹是链接，或需要经过链接才能到达。请输入链接指向的真实路径。",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "无法连接到索引器。",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "索引器连接 URL 为必填。",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "此索引器不支持 torrent，因此无法指派做种配置文件。",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "必须提供至少一个索引器字段。",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED": "索引器 ID 为必填。",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED": "索引器名称不能为空。",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "索引器插件声明了多个连接 URL 字段。",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "索引器提供方未宣告支持的协议类别。",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "不支持此索引器提供方类型。",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "索引器提供方无法使用。",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED": "索引器拒绝了请求。",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "验证期间索引器设置已变更；请重新加载后再测试一次。",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED": "您没有此媒体库的访问权。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "受管理的下层索引器无法直接同步。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "受管理的下层索引器由其上层同步控制。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "受管理的下层索引器由其上层同步控制，无法直接编辑。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "受管理的下层索引器需要下层键。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "受管理的下层索引器需要上层。",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "受管理的下层计画多次列出同一个下层键。",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "每个受管理的子索引器条目都需要子键。",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "受管理的下层项目需要名称。",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "受管理的下层项目需要提供方类型。",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "受管理的下层路由多次列出同一个范围。",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "不支持某个受管理的下层路由范围。",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "受管理的索引器无法使用 Proxy；挑战解决由管理应用程序负责。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "手动导入候选项目无法使用。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "手动导入文件已无法使用。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_OTHER_PICK_QUEUED":
    "此下载的另一个手动导入已在排队或正在运行，且选择不同。本次选择未被使用：请等待该导入完成，然后重新导入。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "手动导入选择已变更；请重新开启导入对话框。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "手动导入选择的作品无法使用。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "手动导入选择无法使用；请重新开启导入对话框。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "手动导入的作品与抓取此下载的 Scryer 提交不符。",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "某个已对应的下载客户端已不存在。",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "每分钟最大查询数必须至少为 1，或留空表示不限制。",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "每分钟最大查询数是在每个受管理的索引器上设置，而不是在同步它们的索引器上。",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "此索引器在本地设置的每月请求上限已达到。",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "此索引器在本地设置的每月抓取上限已达到。",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "无法可靠地检查每月索引器用量；已拒绝请求。",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "每月请求与抓取上限必须是正整数，或留空表示不限制。",
  "error.reason.INDEXER_DAILY_QUOTA_REQUEST_LIMIT_REACHED":
    "此索引器在本地设置的每日请求上限已达到。",
  "error.reason.INDEXER_DAILY_QUOTA_GRAB_LIMIT_REACHED":
    "此索引器在本地设置的每日抓取上限已达到。",
  "error.reason.INDEXER_DAILY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "无法可靠地检查每日索引器用量；已拒绝请求。",
  "error.reason.INDEXER_DAILY_QUOTA_CONFIGURATION_INVALID":
    "每日请求与抓取上限必须是正整数，或留空表示不限制。",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "最少做种者下限不能为负数。",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "某个 DNS 项目不是 DNS 服务器地址；`DNS` 行只接受 IP 地址。",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "此提供方类型没有可用的索引器管理客户端。",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "此提供方类型没有可用的索引器提供方。",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "只有 SSH 通道使用私密密钥复杂密码。",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "只有 SSH 通道 Proxy 会固定主机密钥。",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "只有通道使用私密密钥。",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "密码重试需要明确的下载客户端。",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "插件返回了无效的设置字段。",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "私密密钥必须是以 -----BEGIN 开头、以 ----- 结尾的 PEM 区块。",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "此提供方类型不支持受管理的下层同步。",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED": "提供方类型不能为空。",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Prowlarr 索引器无法使用挑战解决器；挑战处理由 Prowlarr 负责。",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "无法为 Prowlarr 管理上层指派做种配置文件。",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "无法将 Prowlarr 管理上层对应到下载客户端。",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "此类型的 Proxy 不使用挑战解决器协议。",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "Proxy 基础 URL 必须包含主机。",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "代理基础 URL 无效。请输入包含支持的协议、主机和端口的完整 URL。",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED": "Proxy 基础 URL 为必填。",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "找不到 Proxy 设置。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "此 Proxy 已指派给已启用的下载客户端。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "此 Proxy 已指派给已启用的索引器。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "此 Proxy 设置已指派给一或多个下载客户端。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "此 Proxy 设置已指派给一或多个索引器。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED": "Proxy 设置 ID 为必填。",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND": "找不到 Proxy 设置。",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID": "Proxy 认证信息无效。",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "此下载客户端的 Proxy 已禁用。",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "此索引器的 Proxy 已禁用。",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "必须提供至少一个 Proxy 字段。",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED": "Proxy 名称为必填。",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "Proxy 密码需要搭配用户名。",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "Proxy 超时必须介于 1 到 120 秒之间。",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "Proxy 基础 URL 不得内嵌认证信息；请使用用户名与密码字段。",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "远程 DNS 仅适用于 SOCKS Proxy。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "必须提供至少一个做种配置文件字段。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "做种配置文件 ID 为必填。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND": "找不到做种配置文件。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "此做种配置文件仍指派给某个索引器或下载客户端。",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "SOCKS4 Proxy 不携带认证信息；需要验证的 Proxy 请使用 SOCKS5。",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "SOCKS4 Proxy 基础 URL 必须使用 socks4 或 socks4a。",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "socks5h:// 和 socks4a:// 协议会在代理端解析名称。若要在本地解析，请使用 socks5:// 或 socks4://。",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "SOCKS5 Proxy 基础 URL 必须使用 socks5 或 socks5h。",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID": "无法读取 SSH 私密密钥。",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "SSH 通道不接受密码；请使用 Ed25519 或 ML-DSA 私密密钥。",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "SSH 通道需要 Ed25519 或 ML-DSA 私密密钥。",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "SSH 通道需要用户名。",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "SSH 通道基础 URL 必须使用 ssh。",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "已保存的 Proxy 协议与其提供方不符。",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "测试 URL 必须使用 HTTP 或 HTTPS，且不得包含认证信息。",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "此追踪中的下载正在处理中。",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND": "找不到追踪中的下载。",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "只有导入被封锁或失败的下载可以忽略。",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_WAITING_FOR_IMPORT_RETRY":
    "只有等待重试的导入才能立即重试。",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE": "通道 MTU 超出允许范围。",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "WireGuard 界面地址无效。",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "WireGuard 通道至少需要一个界面地址；请从 WireGuard 设置复制 `Address` 行（例如 `10.6.0.2/32`）。",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "WireGuard 基础 URL 必须使用 wireguard。",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "只有 WireGuard 通道使用对等端公开密钥、预先共享密钥、通道地址、DNS 服务器、MTU 或 keepalive。",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID": "WireGuard 密钥无效。",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "WireGuard 通道以密钥验证，而非用户名或密码。",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "WireGuard 通道没有可重设的主机密钥。",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "WireGuard 通道需要 `[Peer]` 区段中对等端的公开密钥。",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "WireGuard 通道需要私密密钥；WireGuard 密钥是 32 字节的 base64，与 `wg genkey` 输出完全相同（44 个字符，以 `=` 结尾）。",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "发布抓取工作必须从抓取 mutation 开始。",
  "error.reason.JOB_TASK_FAILED": "要求的背景工作失败。",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "取得搜索工作必须从取得搜索 mutation 开始。",
  "error.reason.JOB_ACTION_PERMISSION_DENIED": "您没有执行此动作的权限。",
  "error.reason.JOB_ALREADY_RUNNING": "此工作已在执行中。",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "应用程序升级工作必须从应用程序升级 mutation 开始。",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN": "图片编码正在关闭。",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "背景媒体库刷新已暂时禁用。",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "自订工作执行未指定脚本。",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "自订工作执行需要要执行之计划脚本的 ID。",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "探索增量更新需要有效的世代。",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "探索增量更新需要先前的指纹。",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "清空回收站已在执行中。",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN": "完整哈希补齐正在关闭。",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED": "您没有此媒体库的访问权。",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "媒体库删除工作必须通过删除媒体库开始。",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "位置作业必须从位置作业 mutation 开始。",
  "error.reason.JOB_IMPORT_JOBS_INVALID":
    "导入会在下载完成或手动导入加入队列时开始。",
  "error.reason.JOB_SERVICE_PASS_JOBS_INVALID":
    "此轮处理由其后台服务运行时开始。",
  "error.reason.JOB_OWN_FLOW_JOBS_INVALID":
    "此任务需从其专用页面启动，而不是从任务列表启动。",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "媒体文件删除工作必须从媒体文件删除 mutation 开始。",
  "error.reason.JOB_NO_LIBRARIES": "此工作没有可执行的媒体库。",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "此工作只能依其设置的计划执行。",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "拒绝还原此回收站项目，因为其原始路径位于媒体库根目录之外。",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "回收站批次不能多次包含同一个项目。",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "回收站批次最多 250 个项目。",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED": "请至少选择一个回收站项目。",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND": "找不到资源回收项目。",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "此回收站项目已有作业正在执行。",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "资源回收清除工作必须从回收站 mutation 开始。",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "此回收站项目已有还原正在执行。",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "所选目的地之一已有资源回收还原正在执行。",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "资源回收还原工作必须从资源回收还原 mutation 开始。",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "资源回收还原预览已过时；请重新检视冲突选择。",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "拒绝取代还原目的地，因为它不是一般文件。",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "拒绝取代文件，因为回收站无法使用。",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "确认后还原目的地已变更；请预览后重试此项目。",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING": "此计划脚本已在执行中。",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED": "此计划脚本已禁用。",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS": "此计划脚本已不存在。",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "找不到脚本。",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT": "此脚本不是计划脚本。",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "所选的资源回收项目不能共享同一个还原目的地。",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "请选择要刷新分数的文件、季或作品。",
  "error.reason.JOB_SYMLINK_REFUSED": "拒绝取代还原目的地，因为它是符号链接。",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "作品删除工作必须从作品删除 mutation 开始。",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "作品重新命名工作必须从重新命名 mutation 开始。",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "您没有检视回收站的权限。",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "已达自动作品探索深度上限。",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE": "批次大小必须为正数。",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "此系列不属于此作品。",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "某个已设置的根目录无效。",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "无法删除默认媒体库。",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "此媒体类型没有默认媒体库。",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "请选择此媒体库支持的监控默认值。",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "拒绝以单一文件删除来删除目录。",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "拒绝删除此路径，因为它位于已设置的根目录之外。",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "拒绝删除此路径，因为它没有上层目录。",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING": "此媒体库正在删除中。",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "目的地文件夹包含独立或未解析的作品边界。",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "拒绝还原此回收的文件，因为其目的地已被占用。",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "集数文件夹的选用群组无效。",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID": "集数文件夹样式无效。",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED": "至少需要一个集数 ID。",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED": "至少必须选择一集。",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND": "找不到外部字幕。",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "无法将待导入文件附加到所选电影。",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "无法将待导入文件绑定到所选集数。",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "目的地文件夹已包含其他作品文件夹；它是整理用文件夹，而不是作品文件夹。",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "文件夹归属冲突无法绑定或接管。",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "已链接的文件夹在扫描前需要明确解决归属。",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_LIBRARY":
    "已链接的文件夹指向媒体库文件夹内部，因此未转换。",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_TITLE_FOLDER":
    "已链接的文件夹指向另一个作品的文件夹内部，因此未转换。",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_UNAVAILABLE":
    "无法读取已链接文件夹的目标，因此未转换。",
  "error.reason.LIBRARY_LINKED_FOLDER_LINKS_NOT_SUPPORTED":
    "此媒体库的存储不支持链接，因此已链接的文件夹未转换。",
  "error.reason.LIBRARY_LINKED_FOLDER_CONVERSION_FAILED":
    "无法将已链接的文件夹转换为由链接组成的文件夹。",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "生命周期要删除的文件已变更；需要重新评估。",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "生命周期删除的指纹已变更。",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "生命周期删除的目标已变更；需要重新评估。",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND": "找不到媒体文件。",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "媒体身分与建议的作品文件夹冲突。",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "拒绝删除或还原此文件，因为没有可用的已设置媒体根目录。",
  "error.reason.LIBRARY_NAME_REQUIRED": "媒体库名称为必填。",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "没有可用于安全删除的已设置根目录。",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "此作品已有文件，因此其媒体库编号只会随着移动这些文件的重新命名一起变更。",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "此待导入项目并未在等待媒体库编号选择。",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "部分文件无法移到新的编号，因此未变更编号。",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "无法保存此编号的剧集布局，因此编号和文件都保持原状。",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "编号已变更，但无法保存其剧集布局，也无法恢复之前的编号。未移动任何文件。",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "一或多个所选集数不属于目标作品。",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "只有由提供方下载的字幕可以加入黑名单。",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE": "拥有的文件夹无法使用。",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT": "路径不能超出其根目录。",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "路径或命名模板包含无效的路径元件；只能使用相对且非空的元件，且不得为 . 或 ..",
  "error.reason.LIBRARY_PATH_INVALID": "路径必须是绝对路径。",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY": "媒体库路径不是目录。",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "拒绝删除或还原此路径，因为它位于已设置的媒体根目录之外。",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "此待导入项目正在处理中。",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "待导入目录中没有可附加的文件。",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "待导入项目没有已知的作品。",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "待导入文件无法使用。",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED": "待导入 ID 为必填。",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "一次要忽略的待导入项目过多。",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND": "找不到待导入项目。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "待导入路径是文件夹而非文件，因此无法绑定到集数；其过时的作品链接已清除，请重新加载待导入项目，并再次将文件夹附加到作品。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID": "待导入路径遗失或无效。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE": "待导入路径不是文件。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "待导入路径不是文件或目录。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "待导入路径没有上层文件夹。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "待导入路径无法使用。",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "待导入项目需要明确绑定集数。",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "已记录的媒体路径没有文件夹。",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "已记录的媒体路径位于其作品拥有的文件夹之外。",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "已记录的字幕路径位于其作品拥有的文件夹之外。",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "拒绝回收此文件，因为回收站路径不安全。",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "资源回收项目 ID 不是有效的不透明 ID。",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "拒绝删除或还原此文件，因为它不是一般文件。",
  "error.reason.LIBRARY_RENAMER_DISABLED": "此媒体类型已关闭重命名。",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING": "此作品已有重新命名正在执行。",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP": "所选的作品文件夹重叠。",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "建议的重新命名路径位于其媒体库根目录之外。",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "预览重命名后文件已更改。请重新预览重命名。",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "要求的媒体类型与作品的媒体类型不符。",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND": "找不到媒体库。",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "此媒体类型尚未设置任何媒体库根目录。",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "此媒体库根目录已被另一个媒体库使用。",
  "error.reason.LIBRARY_ROOT_CANNOT_USED": "无法使用此媒体库根目录。",
  "error.reason.LIBRARY_ROOT_DUPLICATED": "媒体库中的根目录必须唯一。",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "同一个根目录列出了两次。每个根目录只保留一个项目。",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "确认要移除的根目录已与保存内容不符。请重新加载媒体库后再试一次。",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "此次保存会移除尚未确认的根目录。请重新加载媒体库，并在保存前检查根目录。",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "该文件夹已是此媒体库的根目录。请保留现有的根目录，不要再次添加。",
  "error.reason.LIBRARY_ROOT_REQUIRED": "媒体库至少需要一个根目录。",
  "error.reason.LIBRARY_HOLDS_UNREADABLE_TITLES":
    "此媒体库或根目录中有作品的媒体类型无法被此版本的 Scryer 读取，因此无法移除。",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "要移除的根目录下有作品正在移动或删除。完成后请再试一次。",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING": "媒体库扫描已在执行中。",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE": "无法取消此媒体库扫描会话。",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "此文件夹不是可供扫描的有效作品边界。",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND": "找不到媒体库扫描会话。",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED": "此媒体类型不支持媒体库扫描。",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "范围限定的原则删除无法移除目录。",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "所选文件夹是整理用文件夹或混合作品配置；请选择包含其媒体的作品文件夹。",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "拒绝删除或还原此文件，因为它是符号链接。",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "命名模板包含不成对的大括号。",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "命名模板必须包含身分代码。",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "模板的选用群组无效。",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED": "重新命名模板为必填。",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "命名模板使用了不支持的代码。",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "此作品已存在于此媒体库中。",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY": "作品目录不是目录。",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "作品文件夹与另一个作品重叠；拒绝删除媒体。",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED": "需要作品身分。",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "重新命名请求中有重复的作品 ID。",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "作品媒体库扫描仅支持分集作品。",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER": "作品没有拥有的文件夹。",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA": "作品没有已记录的媒体。",
  "error.reason.LIBRARY_TITLE_REQUIRED": "重新命名至少需要一个作品。",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "集数文件夹代码未关闭。",
  "error.reason.LIST_ACCOUNT_DISABLED": "账号已禁用。",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND": "找不到列表账号链接。",
  "error.reason.LIST_ACCOUNT_NOT_FOUND": "找不到列表账号。",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "添加与搜索需要作品管理权限。",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK": "无法开始账号链接。",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "变更离开处理需要作品管理权限。",
  "error.reason.LIST_EXCLUSION_NOT_FOUND": "找不到列表排除项目。",
  "error.reason.LIST_OWNER_DISABLED": "列表拥有者已禁用。",
  "error.reason.LIST_OWNER_NOT_FOUND": "找不到列表拥有者。",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "此成员不允许使用个人列表。",
  "error.reason.LIST_PROVIDER_NOT_FOUND": "找不到列表提供方。",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "此列表的账号在请求期间已更改。请刷新页面后重试。",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND": "找不到列表订阅。",
  "error.reason.LIST_TITLE_NOT_FOUND": "找不到作品。",
  "error.reason.LIST_USER_NOT_FOUND": "找不到用户。",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "目录无法对应作品已记录文件夹以外的文件。请先修正其文件夹对应。",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "此作品的目录路径不明确。移动前请先修正其文件夹对应。",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "已确认的计画中没有此作品的指示。",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "无法比较文件。请确认文件可读取后再试一次；已保留来源。",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "比较期间目的地已变更。已保留来源；请在文件不再变动时再试一次。",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "目的地副本已不再保有此次移动证实与来源相同的内容。已保留来源；请重试以再次比较文件。",
  "error.reason.LOCATION_DESTINATION_HOLDS_UNREADABLE_TITLES":
    "目的地中有作品的媒体类型无法被此版本的 Scryer 读取，因此无法将作品移动到那里。",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "目的地没有足够的可用空间存放此文件。已保留来源；请释出空间后再试一次。",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "目的地暂存路径被一个并非由此次移动写入的文件占用。两个文件皆已保留；请移动或移除该文件后再试一次。",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer 无权在目的地写入此文件。已保留来源；请检查文件夹权限后再试一次。",
  "error.reason.LOCATION_DESTINATION_REQUIRED": "请选择目的地媒体库或根目录。",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND": "找不到目的地作品。",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "某个现有路径不是一般文件。请解决冲突的路径后再试一次；已保留来源。",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "来源清理前有文件变更。已保留来源；请重试以再次比较。",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "比较期间有文件变更。已保留来源；请在文件不再变动时再试一次。",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING": "计算哈希时文件已变更。",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "此文件夹已归另一个作品所有；请选择交换或接管。",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "此文件夹不在此媒体库的根目录内。",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "此文件夹并非归另一个作品所有，因此不适用此解决方式。",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "此文件夹是媒体库根目录，而不是作品文件夹。",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED": "文件夹路径为必填。",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "完整哈希补齐已在执行中。",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED": "完整哈希补齐已取消。",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND": "找不到媒体库。",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND": "找不到媒体库根目录。",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED": "已封锁合并这些作品。",
  "error.reason.LOCATION_MERGE_UNAVAILABLE": "此合并没有有效的身分对应。",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "会有多笔目录纪录指向同一路径。请先解决该目录冲突，再确认手动移动。",
  "error.reason.LOCATION_OPERATION_NOT_FOUND": "找不到位置作业。",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "位置作业的来源媒体库无法使用。",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "此位置作业仍在执行中；请先取消或等待它停止。",
  "error.reason.LOCATION_OWNERSHIP_BUSY": "当前有位置作业拥有这些项目。",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "文件夹不得包含 . 或 .. 元件。",
  "error.reason.LOCATION_PATH_NOT_FOUND": "找不到路径。",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "所选文件夹解析后位于其媒体库根目录之外。",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "此作品已记录的文件夹是媒体库根目录，不是可交换的文件夹；请改为接管文件夹。",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING": "恢复已在执行中。",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "恢复已提交；遗失的收据无法授权再次复制。",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "已达内容探索上限。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "恢复目标的上级文件夹都不存在。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "恢复目的地不是有效的作品文件夹。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "内容探索期间目的地已变更。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "无法取得目的地；已保留原始与暂存文件。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "目的地内容不符；两个文件皆已保留。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "有多个目的地文件符合遗失来源的哈希。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "没有任何目标文件与缺失来源的完整内容哈希匹配。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "有多个目的地文件与遗失来源的名称和大小相同。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "没有目的地文件与遗失来源的名称和大小相同。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "超过产生的目的地清查上限。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND": "恢复计划没有目标。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "目的地位于作品媒体库之外。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "另一个作品拥有重叠的目的地文件夹。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "恢复目的地的上层不是目录。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "目的地没有上层目录。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "恢复文件的目的地互相冲突或超出作品文件夹。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "某个目的地已与另一笔媒体纪录关联。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "没有已证实的目的地根目录。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN": "没有已证实的目的地。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "产生的目的地包含无关内容；归属仍未解决。",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "恢复不会跟随含点区段的路径。",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "无法取得文件系统身分。",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "不支持文件系统身分。",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "恢复文件不在已保存的计画中。",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "另一个作品追踪了某个来源或目的地文件。",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "已达文件夹探索上限；不会自动修复。",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "有多个文件夹识别为此作品。",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "确切的文件夹身分已变更；归属仍未解决。",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "没有媒体或确切 ID 的文件夹能确立归属。",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "追踪的文件夹身分与作品矛盾。",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED": "缺少完整哈希。",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "产生的目的地不是此恢复已记录的文件夹。",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "产生的目的地不是目录。",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "产生的目的地已存在，但没有归属证据。",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "文件夹身分证据互相冲突。",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "身分附属文件不受支持或过大。",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "恢复需要独立的目的地副本，而非硬链接。",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "媒体并未散置于损毁的上层目录中。",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "媒体没有上层文件夹。",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "恢复需要原生文件系统的绝对路径。",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "作品归属已变更；已保留原始文件。",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE": "恢复路径无法使用。",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND": "找不到恢复计画。",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED": "不支持的恢复计画。",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "恢复目的地与已设置的资源回收保存空间重叠。",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED": "恢复需要一般文件。",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "恢复不会跟随重新分析点。",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "媒体库根目录已变更；恢复需要新的计画。",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "作品媒体库没有已设置的根目录。",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "作品归属不属于根目录损毁的情况。",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "此恢复所用的媒体库根目录已不再设置。",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "找不到所选的根目录。",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "所选的根目录不在损毁的上层目录之下。",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "来源和目标都不存在。",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED": "验证期间来源已变更。",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "遗失的来源没有完整内容证明。",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "无法取得来源文件名称。",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "遗失的来源没有经证实的完整哈希。",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "追踪的来源既不在已证实的文件夹中，也未散置于损毁的上层目录中。",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "来源的上层目录无法使用。",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN": "恢复不会跟随符号链接。",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "恢复期间作品已变更；已保留原始对应。",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND": "找不到作品。",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "追踪的媒体已变更；已保留原始文件。",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "无法传输相关的媒体文件。已保留其附属文件。",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "相关媒体的传输已中断。已保留来源。",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "根目录移动仅限单一媒体库；跨多个媒体库的选择请选择目的地媒体库。",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED": "请为此根目录选择新路径。",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "此根文件夹不是媒体库已设置的根目录。",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "所选文件夹与另一个作品的文件夹重叠；未变更任何归属。",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE": "此选择没有可移动的内容。",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "清理时曾将来源移到一旁以区分其副本，但无法以原名称放回。它保留在移置的位置，且未移除任何内容。",
  "error.setAsideSourceKeptNamed":
    "清理时曾将来源移到一旁以区分其副本，但无法以原名称放回。它保留在 {{leftBehindPath}}，且未移除任何内容。",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "清理前来源已变更；已保留来源。",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "放置文件期间来源已变更。",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "传输期间来源已变更。已保留来源；请在文件不再变动时再试一次。",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "清理前来源或目的地已变更。",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "来源与目的地是相同的路径。",
  "error.reason.LOCATION_STALE_PLAN": "计画已变更。请再次预览。",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "此作品没有可交换的文件夹；请改为接管文件夹。",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "请至少选择一个要移动的作品。",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "传输的文件需要再次验证，才能更新其目录项目。",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "传输的文件尚未完成验证。其目录项目维持不变。",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "在目的地创建的链接无法证实为来源，也无法移除，因此仍然存在。已保留来源；重试前请检查该路径。",
  "error.reason.LOCATION_VERIFICATION_FAILED": "传输文件的验证失败。",
  "error.reason.LOCATION_VERIFICATION_MISMATCH": "目的地未通过验证。",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "此规则已在您的媒体库执行过动作，删除它会抹去其所做事项的纪录。请改为设为禁用：规则会立即停止，纪录也会保留。",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "生命周期的文件涵盖范围不明确。",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "候选项目数量已变更。启用前请检查当前的数量。",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "删除子项目需要指定集或季。",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "此规则正在对一个作品执行操作。请先将其设为停用，待该操作完成后再删除。",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles 的 Unmonitor 前置条件不相容。",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles 需要先前的 Unmonitor 步骤。",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND": "找不到生命周期排除项目。",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "必填字段为空。",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "生命周期的文件拥有权已变更。",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "生命周期的目标文件已变更；需要再次评估。",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID": "宽限期必须为零天或以上。",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "宽限期最多为 3650 天（十年）。",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES": "电影作品没有集数列表。",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "此规则会读取特定人员的事实，因此保存它需要管理权限的权限。请管理员保存，或改写规则不使用这些事实。",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "预览最多接受 50 个作品。",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "预览需要一至五十个主体。",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "预览主体不存在、不在规则的媒体库中，或不属于所选的作品与范围。",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "确认期间规则已变更；启用删除前请再次检查。",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "启用删除前必须再次检查规则设置；请重新开启确认。",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED": "规则评估失败。",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED": "生命周期规则编译失败。",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND": "找不到生命周期规则集。",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "此规则随 Scryer 提供，无法编辑；可以检视并变更其状态。",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "此规则随 Scryer 提供，无法删除。请改为设为禁用。",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "此规则随 Scryer 提供，无法重新命名。",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID": "生命周期规则源代码无效。",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "此规则的动作永远不会变更任何东西，因此只能以试执行方式执行。",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED": "规则验证失败。",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "生命周期序列步骤参数无效。",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED": "必须提供生命周期主体 ID。",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID": "生命周期主体类型无效。",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "找不到生命周期主体，或它已不属于此作品。",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "取消监控候选项目的身分与其作品不符。",
  "error.reason.MEDIA_ANALYSIS_INVALID": "媒体分析结果无效。",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "图片工作者数量必须是 2 或 4。",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "缓存的 JPEG 编码器返回了无效的 AVIF。",
  "error.reason.MEDIA_CACHED_WEBP_INVALID":
    "缓存的 JPEG 编码器返回了无效的 WebP。",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG": "缓存的图片不是 JPEG。",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED": "无法解码缓存的 JPEG。",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "缓存 JPEG 的尺寸或目标宽度无效。",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED": "不支持的缓存 JPEG 类型。",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE": "缓存的 JPEG 超过来源大小上限。",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE": "认领延长必须是未来的时间。",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "认领延长必须延长仍有效的有限租约。",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND": "找不到系列。",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY": "必须提供至少一个系列字段。",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND": "找不到目的地媒体库。",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "光碟分析需经审阅，集数才能变为可用。",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "光碟集数对应需要 ISO 镜像。",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE": "光碟集数对应重复。",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "光碟集数对应无效或不完整。",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "超过光碟集数对应上限。",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "光碟集数属于其他作品或已不存在。",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_DISC":
    "只能为 ISO 映像或 Blu-ray 文件夹选择光盘标题。",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "光碟选择需要 ISO 镜像。",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "某个光碟标题的长度与其对应的集数不合理。",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "每一集与每个不同的播放标题都只能出现在一个对应中。",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "集数对应需要剧集作品。",
  "error.reason.MEDIA_EPISODE_NOT_FOUND": "找不到该集。",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY": "必须提供至少一个集数字段。",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS": "外部 ID 已对应到多个作品。",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND": "找不到此媒体类型的媒体库。",
  "error.reason.MEDIA_FILE_NOT_FOUND": "找不到媒体文件。",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED": "媒体文件的归属已变更。",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED": "无法解码图片。",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY": "图片尺寸不得为零。",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "此图片的像素数超过图片允许的上限。",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED": "无法检测图片格式。",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED": "不支持的图片格式。",
  "error.reason.MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED":
    "此渐进式 JPEG 使用了 Scryer 无法解码的色度子采样方式。",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "镜像中没有可辨识的光碟标题。",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "图片代理回应的字节与其图片内容类型不符。",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "不支持的图片代理内容类型。",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE": "图片代理回应过大。",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED": "未批准的图片代理来源。",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "图片来源未通过公开 HTTP URL 验证。",
  "error.reason.MEDIA_IMAGE_TRUNCATED":
    "图片文件不完整：数据在最后一个像素之前就已结束。",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND": "找不到媒体库。",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY": "媒体库路径必须是目录。",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE": "媒体库路径错误。",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "此媒体库根目录已设置。",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND": "找不到媒体库根目录。",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "该文件夹已是此媒体库的根目录。请保留现有的根目录，不要再次添加。",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY": "媒体库根目录路径不能为空。",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "仍有作品参照此媒体库根目录时无法移除。",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE": "生命周期认领已不再有效。",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND": "找不到列表账号。",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND": "找不到列表排除项目。",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING": "缺少列表电影选择。",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND": "找不到列表订阅。",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND": "找不到位置作业。",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "某个已对应的光碟标题分析不完整或不受支持。",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "某个已对应的光碟标题没有确定的长度。",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "某个已对应的光碟标题已不存在；请检查对应。",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "已对应的集数不属于此作品。",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "每个完整的光碟标题请对应到一集；合并的集数需要各自制作的播放标题。",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "最多允许 16 种搜索语言。",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED": "所选电影没有受支持的身分。",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "此目标未编译原生诊断功能。",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "数字光碟标题身分无效。",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED": "无法为作品解决待导入项目。",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "播放对应的连接 ID 与保存目标不符。",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "恢复在目录提交前已取消；已保留原始对应。",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "超过恢复目录证据上限；未进行任何变更。",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED": "恢复身分已变更。",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED": "恢复期间媒体已变更。",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE": "当前状态下无法重新规划恢复。",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID": "无效的恢复作业。",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND": "找不到恢复作业。",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED": "恢复计画已变更或仍未解决。",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING": "缺少恢复根目录。",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "超过恢复暂存证据上限。",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND": "找不到恢复作品。",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "恢复需要相符的完整验证收据。",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "恢复文件没有持久的验证收据。",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "已登记的媒体路径在检查前已变更。",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "移动动作需要重新命名目标路径。",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "无法确定要求的光碟标题；请检查其检查状态。",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "要求的光碟标题不存在。",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "进阶监控仅适用于剧集与动漫作品。",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "批准期间请求作品已变更；请重试。",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "批准的质量配置文件名称为必填。",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "批准的质量配置文件为必填。",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "认领延长必须将有限租约延长至未来。",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "您不是此媒体请求的拥有者。",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "外部 ID 对应到多个作品。",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED": "媒体请求 ID 为必填。",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "媒体库的媒体类型与请求的媒体类型不符。",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND": "找不到媒体库。",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "找不到生命周期认领。",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "列表电影的批准必须保留其所选电影。",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "列表电影的请求必须保留其所选电影。",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "媒体请求必须包含可搜索的 SMG 标识符。",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "进阶监控至少需要一季或一部剧集电影。",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG 没有返回此电影的元数据。",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "只有已关闭的媒体请求可以重新开启。",
  "error.reason.MEDIA_REQUEST_NOT_FOUND": "找不到请求。",
  "error.reason.MEDIA_REQUEST_NOT_PENDING": "请求已不再等待处理。",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING": "媒体请求已不再等待处理。",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "只有已关闭的媒体请求可以重新开启。",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "质量配置文件 ID 为必填。",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "所选的质量配置文件不明。",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED": "必须提供释放原因。",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "此媒体库不允许请求的质量配置文件。",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "不支持请求的监控类型。",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED": "请求作品为必填。",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND": "找不到媒体请求。",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING": "媒体请求已不再等待处理。",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "此作品已存在于目标媒体库中。",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "作品正在修改中；请重试批准。",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "批准期间作品已变更；请重试。",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND": "找不到作品。",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID": "批次大小必须大于 0。",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "某个搜索语言不明；请从搜索语言选择器提供的语言中选择。",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED": "所选的根目录已变更。",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND": "找不到剧集电影链接。",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "只能从 Jellyfin 或 Emby 服务器选择账号；Plex 账号通过以 Plex 登录来链接。",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "媒体服务器基础 URL 必须是 HTTP 或 HTTPS URL。",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "媒体服务器基础 URL 不得包含查询或片段。",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED": "媒体服务器基础 URL 为必填。",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Emby 管理员的用户名与密码皆为必填。",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Jellyfin 管理员的用户名与密码皆为必填。",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "有已链接账号的连接无法变更提供方。",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "变更 Emby 服务器 URL 需要已保存的 API 密钥。",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "请选择 Emby API 密钥或本地管理员认证信息其中之一，不能两者都用。",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "请选择 Jellyfin API 密钥或 Jellyfin 管理员登录认证信息其中之一，不能两者都用。",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "媒体服务器连接 ID 为必填。",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND": "找不到服务器连接。",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "媒体服务器连接被已链接账号参照；请改为禁用它。",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "媒体服务器连接被通知管道参照；请改为禁用它。",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "启用登录、链接或自动添加前，请先探索并选择 Plex 服务器。",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED": "Emby API 密钥为必填。",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND": "找不到 Emby 头像。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby 连接没有已验证的服务器身分。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "Emby 连接需要已验证的集成 API 密钥。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Emby 连接测试需要已保存的集成 API 密钥。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "Emby Connect 设置不接受粘贴的 API 密钥或本地管理员认证信息。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "Emby Connect 登录需要已验证的服务器身分。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "Emby Connect 密码为必填。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "此连接已禁用 Emby Connect 登录。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "Emby Connect 测试需要 Emby 连接。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "Emby Connect 用户名或电子邮件为必填。",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "Emby 服务器身分与已保存的连接不符。",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "列出 Emby 用户需要 Emby 连接。",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "列出 Emby 用户需要已保存的集成 API 密钥。",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "已启用的 Emby 连接必须保留已验证的 API 密钥。",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND": "找不到该集。",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "媒体服务器外部 URL 不得包含认证信息。",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "媒体服务器外部 URL 必须是 HTTP 或 HTTPS URL。",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "媒体服务器外部 URL 不得包含查询或片段。",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "列出 Jellyfin 用户需要 Jellyfin 连接。",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "列出 Jellyfin 用户需要已保存的 API 密钥；请保存 API 密钥以加载 Jellyfin 用户。",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "本地 Emby 设置不接受 Emby Connect 认证信息。",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "媒体服务器路径对应的来源路径必须唯一。",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "Plex 账号没有所选服务器的访问权。",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex 未返回该账号可访问的任何服务器。",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "所选的 Emby Connect 服务器身分与可连接的服务器不符。",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "Plex 探索未返回所选的 Plex 服务器。",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "请选择一个 Emby Connect 服务器。",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "保存此连接前请先选择 Plex 服务器。",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "选择 Plex 服务器前请先以 Plex 登录。",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "请以 Plex 登录以测试此连接。",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "检查期间媒体来源已变更。",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "检查期间媒体来源或选择已变更；请刷新后重试。",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "对应期间媒体来源或选择已变更；请刷新后重试。",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "不支持变更作品的媒体类型，因为作品无法在媒体库之间移动。",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "不支持的作品图片内容类型。",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "作品图片主机不是批准的图片提供方。",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "不允许作品图片重新导向。",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE": "作品图片超过允许的大小上限。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "作品图片 URL 不得包含认证信息。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY": "作品图片 URL 不得为空。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "作品图片 URL 必须包含主机。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID": "无效的作品图片 URL。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "作品图片 URL 必须使用 http 或 https。",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED": "无法合并所选的作品。",
  "error.reason.MEDIA_TITLE_NAME_EMPTY": "作品名称不能为空。",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS": "作品代称对应到多个作品。",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED": "此作品已达标签上限。",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND": "找不到作品标签。",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY": "必须提供至少一个作品字段。",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "转移需要目的地媒体库与目的地根目录。",
  "error.reason.MEDIA_VIDEO_NOT_FOUND": "在所选媒体中找不到视频串流。",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "通知管道不能参照媒体服务器连接。",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED": "通知管道已禁用。",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "通知管道的媒体服务器连接提供方与管道类型不符。",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED": "管道名称不得为空。",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND": "找不到管道。",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID": "无效的管道类型。",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "通知设置必须是 JSON 对象。",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "此通知事件类型无法订阅。",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN": "不明的通知事件类型。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "媒体服务器连接已禁用。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "找不到媒体服务器连接。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "媒体服务器通知提供方必须通过媒体服务器连接指定。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "媒体服务器通知目标必须在“媒体服务器”中管理。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "媒体服务器提供方无效。",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "Plex 媒体服务器基础 URL 无效。",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "没有已安装的通知插件支持此渠道类型。",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "此通知提供方不支持所选事件之一。",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "此通知提供方不支持测试通知。",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES": "此通知提供方缺少必要的设置。",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE": "此通知提供方无法使用。",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND": "找不到订阅。",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "通知订阅目标为必填。",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "此目标种类需要通知目标 ID。",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID": "无效的通知目标种类。",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "提供目标 ID 时，通知目标种类为必填。",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "已不再允许免验证的授权码。",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "已不再允许免验证的刷新授权。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH": "授权码绑定不符。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "授权码已过期或已使用。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID": "授权码无效。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "授权码会话已失效。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE": "授权码已失效。",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth 客户端已禁用或无法使用。",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "OAuth 客户端显示名称为必填。",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "OAuth 客户端显示名称不得超过 120 个字符。",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "找不到 OAuth 客户端。",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "不明的 OAuth 客户端。",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "code_challenge 必须是有效的 S256 base64url 值。",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "code_challenge_method 必须是 S256。",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "code_verifier 必须是 43 到 128 个 RFC 7636 非保留字符。",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "自订 OAuth 重新导向 URI 必须是不含认证信息的绝对 HTTPS URL。",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "OAuth 授权已撤销或无法使用。",
  "error.reason.OAUTH_INVALID_SCOPE": "不支持要求的授权范围。",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "有多个 Jellyfin 连接相符。请选择一个连接。",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED": "PKCE 验证失败。",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID": "OAuth 重新导向 URI 必须唯一。",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "redirect_uri 不得包含片段。",
  "error.reason.OAUTH_REDIRECT_URI_INVALID": "无效的 OAuth 重新导向 URI。",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "此 OAuth 客户端不允许这个 redirect_uri。",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "至少需要一个 OAuth 重新导向 URI。",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH": "刷新令牌的客户端不符。",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID": "刷新令牌无效。",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED": "刷新令牌已被重复使用。",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED": "刷新令牌已撤销。",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "刷新令牌的会话已失效。",
  "error.reason.OAUTH_TOKEN_MALFORMED": "OAuth 令牌格式错误。",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS": "OAuth 用户已不存在。",
  "error.reason.PLUGIN_ALREADY_INSTALLED": "此插件已安装。",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "此插件已是所选发布的版本。",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "有多个已启用的压缩包解压缩插件支持此格式。请在“设置 → 插件”中禁用其中一个。",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "压缩包插件路径位于允许的根目录之外。",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "压缩包插件路径不是安全的相对路径。",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "插件成品必须包含至少一个摘要。",
  "error.reason.PLUGIN_ARTIFACT_NOT_COMPONENT":
    "插件文件不是 WebAssembly 元件。",
  "error.reason.PLUGIN_WASI_FILES_UNSUPPORTED":
    "该插件是为某个 WASI 版本构建的，而其插件契约无法使用该 WASI 版本的文件功能。",
  "error.reason.PLUGIN_WASI_VERSION_UNSUPPORTED":
    "该插件是为此版本 Scryer 不支持的 WASI 版本构建的。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "此插件成品不允许重新导向。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "插件成品的重新导向未包含 Location 标头。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "插件成品的重新导向包含无效的 Location 标头。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "插件成品的重新导向包含无效的 Location URL。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "插件成品的下载被重新导向太多次。",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED": "无法信任此插件成品。",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "此插件在此版本的 Scryer 上已被封锁，因此无法测试。",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "此目标未编译插件 brotli 解压缩功能。",
  "error.reason.PLUGIN_BUILT_INTO_HOST":
    "此插件内建于 Scryer，并随 Scryer 一起更新。",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "这是内建的插件；上传本地建置前，请先卸载任何已下载的覆写版本。",
  "error.reason.PLUGIN_PROVIDER_NAME_TAKEN":
    "另一个插件或内置客户端已在使用此插件的提供者名称。要使用此插件，请先卸载另一个插件。",
  "error.reason.PLUGIN_UPLOAD_REPLACES_OTHER_SOURCE":
    "具有此 ID 的插件是从目录或存放库安装的。上传的文件将取代它，并接管其已保存的设置。",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "无法还原此内建插件，因为没有可用的内建定义。",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "无法卸载内建插件；请改为禁用。",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "插件目录重新导向未包含任何成品。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "插件目录重定向的 catalog_version 必须大于零。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "插件目录重新导向未产生可用的目录。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "无效的插件目录重新导向 JSON。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "插件目录重新导向必须包含至少一个成品。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "插件目录重新导向使用了不支持的结构描述。",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "插件目录使用了不支持的结构描述。",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID": "无效的插件目录 v3 JSON。",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID": "目录版本无效。",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "插件目录版本必须大于零。",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "插件在准备其执行环境时已变更。",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID": "下载客户端设置无效。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "社区目录来源的批准层级必须是 verified_community。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "社区目录来源必须恰好发布一个插件。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "社区目录来源发布了与其批准插件不同的插件。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "社区目录来源的签署者保存库与其批准的保存库不符。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "社区目录来源的源代码保存库与其批准的保存库不符。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "社区目录来源的支持层级与其批准的层级不符。",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "社区目录来源不得发布规则包。",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "插件目录多次列出同一个社区来源 ID。",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "社区目录来源不得发布巢状的社区来源。",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "社区来源的支持层级必须是 verified_community。",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "元件描述元与其保存的中继数据不同。",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "已初始化的元件描述元与内嵌的中继数据不同。",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "元件取代变更了插件身分。",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "插件升级被已安装的元件封锁。",
  "error.reason.PLUGIN_HELD_PAYLOAD_NOT_IMPORTED":
    "插件声明了由 Scryer 保存的数据，但其元件未导入用于访问这些数据的接口。",
  "error.reason.PLUGIN_HELD_PAYLOAD_NOT_DECLARED":
    "插件的元件导入了用于访问 Scryer 所保存数据的接口，但其描述未声明这些数据。",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "解压缩后的内容超过大小上限。",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "解压缩大小上限超过此平台的最大缓冲区大小。",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "下载的插件描述元 ID 与登录 ID 不符。",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED": "缺少摘要算法。",
  "error.reason.PLUGIN_DIGEST_MISMATCH": "插件成品的 blake3 摘要不符。",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID": "摘要字符串无效。",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID": "摘要值必须是十六进位。",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED": "缺少摘要值。",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "插件成品未包含 blake3 摘要。",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "下载的插件类型与登录预期的不符。",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "下载的插件提供方类型与登录预期的不符。",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "下载的插件 SDK 版本与所选发布不符。",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "下载的插件版本与所选发布不符。",
  "error.reason.PLUGIN_FIELD_REQUIRED": "某个必填字段是空的。",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED": "缺少 GitHub 拥有者。",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "GitHub 保存库必须包含拥有者与保存库名称。",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "无效的 GitHub 保存库 URL。",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED": "缺少 GitHub 保存库名称。",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "插件目录多次列出同一个插件 ID。",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN": "此实例不允许此索引器主机。",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "无效的已安装套件版本。",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "无法取得已安装插件的设置描述元。",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID": "已安装的版本无效。",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "此插件保存的描述元无效。",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "列表提供方只会读取成员自己的列表，且需要该成员已链接的账号。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "手动插件目录不是 UTF-8。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "手动插件目录来源缺少其 GitHub 保存库。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "手动插件缺少其源代码保存库。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "手动插件保存库必须托管于 github.com。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "手动插件保存库必须恰好发布一个插件项目。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "手动插件保存库没有与 SDK 相容的发布。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "手动插件保存库发布了来自其他源代码保存库的插件。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "手动插件上传的文件名称为必填。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "手动插件上传必须是 .wasm 或 .wasm.zst 文件。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "手动插件上传的内容不是有效的 base64。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "手动插件上传需要明确确认风险。",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "此插件缺少已保存的描述元。",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "此插件缺少已保存的 WASM 摘要算法。",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "此插件缺少已保存的 WASM 摘要值。",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "此插件缺少已保存的 WASM 内容。",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "插件成品缺少可用的 blake3 摘要。",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "摘要必须使用支持的 <algorithm>:<hex> 格式。",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "无法解析索引器设置的端点。",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "所选的 Newznab 提供方配置文件无效。",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "插件目录中没有此插件。",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "此插件已没有与此 Scryer 版本相容的发布。",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND": "此插件已不再安装。",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "官方 NZBgeek 插件无法用于从内置索引器迁移。",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "内容超过大小上限。",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "内容过大，无法验证其解压缩后的大小。",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "此提供方类型保留给官方代码使用。",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND": "找不到 Proxy 设置。",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "此下载客户端的 Proxy 已禁用。",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "插件发布成品的大小必须大于零。",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "插件发布成品必须包含 wasm_digests。",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "插件发布中有重复的成品变体与编码列。",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "插件发布的 max_scryer_version 无效。",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "插件发布的 min_scryer_version 无效。",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "插件发布的 min_scryer_version 大于其 max_scryer_version。",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE": "发布必须包含至少一个成品。",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID": "插件发布版本无效。",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "某个插件多次列出同一个发布版本。",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "此插件要求主机处理程序功能，而该功能仅保留给官方插件。",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "缺少必要的插件设置。",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "此插件尚未安装。",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "下载期间规则包目录已变更。",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "规则包包含重复的规则 ID。",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES": "规则包中没有任何规则。",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "规则包中有规则缺少必填字段。",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "规则包与目录 ID 及版本不符。",
  "error.reason.PLUGIN_RULE_PACK_EMPTY": "规则包有必填字段是空的。",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "插件目录多次列出同一个规则包 ID。",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "某个规则包的 min_scryer_version 无效。",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND": "找不到规则包。",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "规则包没有相容的成品。",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "规则包发布必须包含 rule_pack_digests。",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "某个规则包多次列出同一个发布版本。",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "规则包所选成品的编码不受支持。",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "规则包使用了不支持的结构描述版本。",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "某个插件的 sdk_constraint 无效。",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "插件所选成品的大小与目录列出的不同。",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "插件所选成品过大，无法验证。",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "插件所选成品的编码不受支持。",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "不明的插件设置。",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID": "无效的插件设置值。",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "此目标未编译插件签章验证功能。",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "插件的签署者保存库与其源代码保存库不符。",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "字幕提供方设置必须是 JSON 对象。",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "字幕提供方缺少必要的主机绑定。",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "字幕输入路径必须指定文件。",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE": "字幕输入超过大小上限。",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG": "字幕输入超过时长上限。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "字幕同步路径必须指定文件。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "字幕同步插件的输出不是一般文件。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "字幕同步插件的输出超出输出目录。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "字幕同步插件返回了非预期的输出路径。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "字幕同步输出超过大小上限。",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "此客户端类型不支持测试连接。",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "此插件类型不支持内建准备。",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "此插件类型不支持内建还原。",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "此插件类型不支持执行阶段移除。",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "此插件类型不支持执行阶段安装或更新。",
  "error.reason.PLUGIN_URL_INVALID": "URL 无效；必须使用 http 或 https。",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "摘要使用了不支持的算法。",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "插件的 WASM 成品超过 128 MiB 上限。",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "此目标未编译插件 zstd 压缩功能。",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "此目标未编译插件 zstd 解压缩功能。",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "此客户端不支持成品下载。",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "无法使用缓存 JPEG 编码。",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "分类最多 255 个字节，且不得包含控制字符。",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "不支持客户端路由探索。",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "此分析器不支持光碟标题选择。",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND": "找不到索引器设置。",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "验证期间索引器设置已变更；请重新加载后再试一次。",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "依代称查询找到多个作品。",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT": "请选择一个下载客户端。",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "此分析器不支持结构诊断。",
  "error.reason.QUALITY_FILE_NOT_FOUND": "找不到所选的文件。",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "文件分数评估失败；已保留先前的评估。",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "文件评分输入已变更；请再次刷新。",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND": "找不到媒体文件。",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND": "找不到媒体作品。",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "此分数刷新属于其他用户。",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL": "分数刷新队列已满。",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "分数刷新的用户已不存在。",
  "error.reason.QUALITY_SEASON_NOT_FOUND": "找不到所选的季。",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "请选择 1 到 1000 个文件、季或作品。",
  "error.reason.QUALITY_TITLE_NOT_FOUND": "找不到所选的作品。",
  "error.reason.RELEASE_TOKEN_EXPIRED": "搜索结果已过期。请重新搜索。",
  "error.reason.RELEASE_TOKEN_INVALID": "无法验证发布选择。请重新搜索。",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED": "无法创建请求规则引擎。",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED": "必填字段为空。",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "租期必须为 1 至 3650 天（十年），或为永久。",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "媒体库类型与请求的媒体类型不符。",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND": "找不到媒体库。",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "您无法读取此请求的决策。",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "媒体请求必须包含 SMG 外部标识符。",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "必须提供媒体请求 ID。",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND": "找不到媒体请求。",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "此规则会读取特定人员的事实，因此保存它需要管理权限的权限。请管理员保存，或改写规则不使用这些事实。",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "一个请求最多可带 16 个标签。",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED": "规则评估失败。",
  "error.reason.REQUEST_RULE_COMPILE_FAILED": "规则编译失败。",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED": "规则验证失败。",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND": "找不到范例媒体库。",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND": "找不到范例请求者。",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND": "找不到请求规则集。",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG": "标签最多 64 个字符。",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "标签含有不支持的字符；请使用字母、数字、'.'、'_'、'-' 或空格。",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "标签不可为空。",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "标签不可以保留前缀 'scryer:' 开头。",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "自动规则包更新需要已安装主要/次要版本上的稳定修补版本。",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "内建规则包的安装与另一项变更冲突。",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "内建的 TRaSH 套件不含任何模板。",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID": "无效的内建 TRaSH 套件。",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "内建的 TRaSH 套件有不支持的身分或结构描述。",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "无法为此模板接管重复的旧版地区规则。",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "复制追踪中的规则需要禁用其来源。",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "要关闭原始规则，必须有要复制的来源规则。",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "已启用的模板必须是所选套件中不重复的成员。",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "测试电影规则时不能选择集数。",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE": "该集不属于此作品。",
  "error.reason.RULE_EPISODE_NOT_FOUND": "找不到该集。",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "测试剧集或动漫规则时必须选择集数。",
  "error.reason.RULE_FACETS_UNREADABLE":
    "无法读取此规则所限定的媒体类型。请先选择其媒体类型，再启用规则。",
  "error.reason.RULE_TAG_FILTER_UNREADABLE":
    "无法读取此规则所限定的标签。请先选择其标签，再启用规则。",
  "error.reason.RULE_EVALUATION_PHASE_UNREADABLE":
    "此版本的 Scryer 不知道何时评估此规则，因此无法启用。",
  "error.reason.RULE_FACET_INVALID": "请仅为此规则选择 Scryer 支持的媒体类型。",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE": "无法创建规则引擎。",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "索引器语言过多，无法进行评分预览。",
  "error.reason.RULE_INPUT_RETIRED": "此规则使用了已淘汰的输入字段。",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "此规则由便利设置管理。请变更该设置，而非直接编辑规则。",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "受管理的 TRaSH Guides 地区套件使用预先定义的地区原则，无法筛选。",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "受管理或追踪中的规则必须先复制才能编辑。",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "此媒体文件不涵盖此集。",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND": "在此作品中找不到该媒体文件。",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "只有一个已启用的规则可以使用互斥群组。",
  "error.reason.RULE_PACK_ALREADY_INSTALLED": "此规则包已安装。",
  "error.reason.RULE_PACK_FACET_INVALID": "规则包的媒体类型无效。",
  "error.reason.RULE_PACK_FACET_SCOPE_OUTSIDE_DECLARED":
    "规则只能限定于其规则包涵盖的媒体类型。",
  "error.reason.RULE_PACK_FACET_SCOPE_TEMPLATE_ID_DUPLICATED":
    "同一次更改中对一条规则的媒体类型设置了两次。",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "规则包的安装与另一项变更冲突。",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "规则包优先顺序模板 ID 重复。",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "规则包设置参照了不明或已移除的模板。",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED": "规则包模板 ID 重复。",
  "error.reason.RULE_PACK_UPDATE_INVALID": "规则包更新必须是较新的版本。",
  "error.reason.RULE_PACK_UP_TO_DATE": "此规则包已是最新版本。",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "规则包版本或摘要与已验证的目录发布不符。",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "预览无法同时编辑并复制规则。",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "预览需要草稿或已保存的规则集。",
  "error.reason.RULE_PUBLISHED_INVALID":
    "发布时间必须是 RFC 2822 或 RFC 3339 时间戳记。",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "发布名称过长，无法进行评分预览。",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED": "无法复制此套件中的规则。",
  "error.reason.RULE_SET_FIELD_REQUIRED": "必须提供至少一个规则集字段。",
  "error.reason.RULE_SET_NOT_FOUND": "找不到规则集。",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK": "此规则集未由规则包追踪。",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE": "大小字节数不能为负数。",
  "error.reason.RULE_SOURCE_INVALID": "规则源代码无效。",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "规则源代码使用了已淘汰的字段。",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "已保存的媒体文件依其本身的大小与列表信息评分；大小与列表输入只适用于发布名称。",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "标签筛选仅适用于受管理的规则集。",
  "error.reason.RULE_TARGETS_PERSON": "请求规则不能以人物为目标。",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "测试已保存的规则时不能包含草稿、编辑或复制内容。",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "请测试发布名称或已保存的媒体文件其中之一，不能两者都测。",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "需要作品，以及发布名称或已保存的媒体文件其中之一。",
  "error.reason.RULE_TITLE_REQUIRED": "需要作品。",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "此规则由社区套件追踪。请通过追踪的套件变更其设置，以维持成员修订的一致性；或将其复制后自订内容。",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "追踪中规则包的自动更新已禁用。",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "追踪中的规则包已变更；请重新加载后重试。",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND": "找不到追踪中的规则包。",
  "error.reason.RULE_TRACKED_RULE_REQUIRED": "缺少追踪中的规则。",
  "error.reason.RULE_VALIDATION_ERROR": "规则验证错误。",
  "error.reason.RULE_VALIDATION_FAILED": "规则验证失败。",
  "error.reason.RULE_VERSION_INVALID": "此版本不是有效的语意化版本。",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE": "票数不能为负数。",
  "error.reason.RULE_TEST_DETAILS_URL_UNSUPPORTED":
    "详情链接必须是 AnimeBytes 或 Nyaa 上的种子页面。",
  "error.reason.RULE_TEST_INFO_HASH_INVALID":
    "信息哈希必须是 40 位十六进制数字或 32 个 base32 字符。",
  "error.reason.SCRIPTS_FACET_INVALID":
    "请仅为此脚本选择 Scryer 支持的媒体类型。",
  "error.reason.SCRIPTS_FACETS_UNREADABLE":
    "无法读取此脚本所限定的媒体类型。请先选择其媒体类型，再启用脚本。",
  "error.reason.SCRIPTS_SCHEDULE_INVALID": "脚本计划无效。",
  "error.reason.STANDBY_NOT_FOUND": "此已保存的候选版本已不存在。",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "此已保存的候选版本已不可用。请刷新列表后重试。",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "已保存的版本无法加入队列。仍可稍后重试。",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "此版本在该标题的屏蔽列表中。请先从屏蔽列表移除再加入队列。",
  "error.reason.STANDBY_ALREADY_ACTIVE": "此版本已在下载队列中。",
  "error.reason.STANDBY_TITLE_BUSY":
    "该标题正在进行另一项搜索或队列操作。请等其完成后重试。",
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET": "此账号未设置密码。",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "不明的执行者功能宣告。",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "admin 已被 SCRYER_DISABLE_DEFAULT_ADMIN 禁用；请移除该设置并重新启动，才能使用默认管理员。",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED": "管理员密码为必填。",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET 需要 SCRYER_ADMIN_PASSWORD 或 SCRYER_ADMIN_PASSWORD_FILE。",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED": "管理员用户名为必填。",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN 需要另一个已启用、具有可用密码的本地完整管理员。",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Anonymous 保留给免验证稽核归属使用。",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "验证会话已失效。",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "此备份套件已加密，需要密码。",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "此备份包含文件与文件夹以外的内容，因此无法还原。",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID": "备份套件无效。",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND": "找不到备份套件。",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "没有足够的可用磁盘空间来解开此备份以进行还原。",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "备份套件仍在创建中。",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "备份的数据表与此版本 Scryer 可还原的内容不符。",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "此备份的项目数超过 Scryer 备份应有的数量，因此无法还原。",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "备份校验和列表不完整。",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH": "某个备份校验和不符。",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED": "无法创建备份。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "不明的备份下载主体。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "备份下载令牌的文件名称与请求不符。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID": "无效的备份下载令牌。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "无效的备份下载令牌种类。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "备份下载令牌的主体与执行者不符。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "备份下载令牌的主体是空的。",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "备份加密中继数据无效。",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "导出备份需要已设置的加密主密钥。",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "导出备份需要非空白的密码。",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID": "无效的备份文件名称。",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "不支持此备份格式版本。",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID": "备份列表无效。",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING": "缺少备份列表。",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND": "找不到备份中继数据。",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "备份部分的路径超出套件根目录。",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "备份部分的路径必须是一般文件。",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "无法读取备份部分的路径。",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "完整备份需要备份密码。",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID": "备份机密内容无效。",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING": "缺少备份机密内容。",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "初始管理员没有可用的认证信息。",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "新的初始管理员需要 SCRYER_ADMIN_PASSWORD 或 SCRYER_ADMIN_PASSWORD_FILE。",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "无法变更当前用户的登录状态。",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "SCRYER_DISABLE_DEFAULT_ADMIN 为 true 时无法创建 admin。",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER": "无法删除当前用户。",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "无法删除默认管理员；请改为禁用其登录。",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "无法删除最后一位完整管理员。",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "无法降级最后一位完整管理员。",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "没有其他可用的管理员时，无法禁用 admin。",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "无法禁用最后一位可用的完整管理员。",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "SCRYER_DISABLE_DEFAULT_ADMIN 为 true 时无法布建或选择 admin。",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "无法移除您自己的用户管理或权限管理访问权。",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "无法重设您自己的验证因素。",
  "error.reason.SECURITY_GRANT_EXCEEDS_ACTOR": "您只能授予自己拥有的权限。",
  "error.reason.SECURITY_TARGET_OUTRANKS_ACTOR":
    "该用户拥有您没有的权限，因此您无法管理其账号。",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "无法解析此用户的备份下载签署密钥。",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "无法解析此用户的发布候选签署密钥。",
  "error.reason.SECURITY_CONNECTION_DISABLED": "此登录连接已禁用。",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "此登录连接未设置外部登录。",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "无法为外部账号配置 Scryer 用户名。",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "认证信息无效。",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE": "无法使用认证信息。",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT": "当前的密码不正确。",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID": "当前的密码无效。",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED": "当前的密码为必填。",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "重新验证需要当前的密码。",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "验证期间可探索的通行密钥认证已变更。",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "可探索的通行密钥认证不属于解析出的用户。",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "找不到可探索的通行密钥认证。",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "Emby 账号已链接或已受邀。",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby 连接没有已验证的服务器身分。",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "此连接已禁用 Emby Connect 登录。",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Emby 邀请需要已保存的集成 API 密钥。",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Emby 邀请需要从选择器中选择 Emby 用户。",
  "error.reason.SECURITY_EMBY_SIGN_FAILED": "Emby 登录失败。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "加密备份标头不完整。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "加密备份中继数据标头不完整。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "加密备份中继数据不完整。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "加密备份内容长度无效。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "加密备份内容长度不完整。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "加密备份内容不完整或无效。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "不支持此加密备份版本。",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "外部管理的用户无法设置 Scryer 密码。",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED": "外部账号已禁用。",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "外部账号已禁用，必须由管理员修复。",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND": "找不到外部账号。",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED": "外部账号未受邀。",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "无法计算下一个备份日。",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "无法解密备份套件：密码错误或数据损毁。",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "无法从密码衍生备份加密密钥。",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "无法完成可探索通行密钥验证。",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "无法完成通行密钥验证。",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "无法完成通行密钥注册。",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "无法识别可探索通行密钥验证。",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "无法解析已设置的本地备份时间。",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "无法开始可探索通行密钥验证。",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "无法开始通行密钥验证。",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "无法开始通行密钥注册。",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "Jellyfin 账号已链接或已受邀。",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "Jellyfin 连接授权已变更。",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "Jellyfin 连接无法使用。",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Jellyfin 认证信息无效。",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Jellyfin 邀请需要从选择器中选择 Jellyfin 用户。",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Jellyfin 邀请需要已保存的 Jellyfin API 密钥，Scryer 才能解析不可变的用户 ID。",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "Jellyfin 链接授权已变更。",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID": "Jellyfin 用户 ID 无效。",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Jellyfin 用户验证失败。",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "没有本地密码或通行密钥时，无法取消链接最后一个外部登录。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "登录验证挑战已使用过。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "登录验证挑战已过期。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "登录验证挑战已失效。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "登录验证挑战无法使用。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "登录验证用户无法使用。",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "备份下载令牌格式错误。",
  "error.reason.SECURITY_MALFORMED_TOKEN": "令牌格式错误。",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING": "手动备份已在执行中。",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "新密码必须与暂时密码不同。",
  "error.reason.SECURITY_NOT_ENABLED": "此登录提供方未针对此用途启用。",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE": "OAuth 客户端无法使用。",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "此 OAuth 授权不符合 Jellyfin 链接的资格。",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "OAuth 令牌不能携带执行者功能。",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "OAuth 令牌不能携带应用程序权限。",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID": "无效的 OAuth 令牌宣告。",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "尚未设置通行密钥验证。",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "无效的通行密钥验证回应内容。",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "表单登录禁用时无法使用通行密钥验证。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "通行密钥挑战不属于当前用户。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "通行密钥挑战不属于此登录验证。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED": "通行密钥挑战已过期。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "通行密钥挑战未绑定执行者。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "通行密钥挑战不是验证程序。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND": "找不到通行密钥挑战。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "通行密钥挑战不是注册程序。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "通行密钥挑战会话已失效。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "通行密钥挑战保存的是验证程序。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "通行密钥挑战保存的是注册程序。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "通行密钥挑战的验证用途不符预期。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "通行密钥挑战的注册用途不符预期。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "验证期间通行密钥认证已变更。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "通行密钥认证不属于挑战的用户。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "通行密钥认证不属于此登录验证。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "已注册具有此认证 ID 的通行密钥。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND": "找不到通行密钥认证。",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "通行密钥因素已无法使用。",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "通行密钥重新验证挑战属于其他用户。",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "此账号无法使用通行密钥重新验证。",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "无效的通行密钥注册回应内容。",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "无效的密码变更注册令牌宣告。",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "不支持的密码哈希版本。",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "密码至少需要 {{minLength}} 个字符。",
  "error.passwordLengthRequirement": "密码不符合设置的长度要求。",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "此账号无法使用密码重新验证。",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "密码为必填。",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "Plex 账号已链接或已受邀。",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Plex 邀请需要从选择器中选择 Plex 用户。",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Plex 邀请需要已保存的 Plex 令牌，Scryer 才能解析不可变的用户 ID。",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "使用 Plex 验证前必须先探索 Plex 服务器。",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "准备好的备份目录包含不支持的项目。",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "recovery-admin 登录由环境管理。",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "恢复管理员用户由外部管理，无法修复为本地登录。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "发布候选已过期；请重新搜索。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "发布候选令牌的集数集合范围是空的。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "无效的发布候选令牌种类。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "发布候选令牌缺少系列范围 ID。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "发布候选令牌缺少集数范围 ID。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "发布候选令牌缺少集数集合范围 ID。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "发布候选令牌缺少剧集电影范围 ID。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "发布候选令牌需要来源提示。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "发布候选令牌需要来源标题。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "发布候选令牌的范围与请求不符。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "发布候选令牌的主体与执行者不符。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "发布候选令牌的作品与请求不符。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "发布候选令牌的范围不明。",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "此发布报告的做种者少于此索引器的最低要求。",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "要求的登录验证因素无法使用。",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "用户名 recovery-admin 保留给实例恢复使用。",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "受限的验证令牌不能携带执行者功能。",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME 与现有的用户名冲突；请使用其保存时的确切拼写。",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME 必须指定非保留的本地管理员。",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "所选的初始账号必须已是启用中的本地完整管理员；账号锁定请使用恢复。",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "在已设置的服务器上找不到所选的 Emby 用户。",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "在已设置的服务器上找不到所选的 Jellyfin 用户。",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "在已设置的账号中找不到所选的 Plex 用户。",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "会话期限必须介于 1 到 365 天之间。",
  "error.reason.SECURITY_TOKEN_INVALID": "无效的令牌。",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS": "令牌主体已不存在。",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN": "不明的令牌主体。",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED": "TOTP 已启用。",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "TOTP 验证已过期或不存在。请重新登录。",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "TOTP 注册挑战已过期。",
  "error.reason.SECURITY_USERNAME_REQUIRED": "用户名为必填。",
  "error.reason.SECURITY_USER_ALREADY_EXISTS": "此用户已存在。",
  "error.reason.SECURITY_USER_NOT_FOUND": "找不到用户。",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "请在个人资料中修改自己的密码，而不是在用户管理中。",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID": "无效的 v2 密码哈希。",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "已验证的外部身分连接与要求的连接不符。",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "已验证的外部身分提供方与要求的提供方不符。",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED": "您没有执行此动作的权限。",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND": "找不到已完成的下载。",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "此下载客户端被指派了已禁用的 Proxy。",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "下载客户端项目 ID 为必填。",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "此下载客户端使用的代理已不存在。请为它选择其他代理。",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED": "您没有此媒体库的访问权。",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS": "维护作业进行中。",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG 没有返回此电影的元数据。",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED": "需要作品身分。",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE": "作品 ID 必须为正数。",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "取得轮询间隔至少必须为 1 秒。",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "取得门槛不能为负数。",
  "error.reason.SETTINGS_STALLED_TORRENT_TIMEOUT_OUT_OF_RANGE":
    "停滞种子超时必须在 1 到 720 小时之间。",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "取得巡查间隔至少必须为 1 秒。",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "动漫专用设置需要动漫媒体库。",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "动漫专用设置需要动漫范围。",
  "wanted.standby": "候选 · {{count}}",
  "wanted.standbyTooltip":
    "如果当前抓取失败，将依次尝试 {{count}} 个已保存的候选版本。",
  "wanted.standbyScopeNote":
    "统计归属于此范围的行；季度合集计入该季的基准剧集。",
  "wanted.loadingStandby": "正在加载已保存的候选版本…",
  "wanted.standbyCandidates": "候选版本 · {{count}}",
  "wanted.downloadStandby": "下载",
  "wanted.downloadStandbyLabel": "下载 {{name}}",
  "wanted.standbyConflictTitle": "已有下载正在进行",
  "wanted.standbyConflictDescription":
    "将 {{name}} 与这些下载一同加入队列，或取消它们并改为加入此版本。",
  "wanted.standbyQueue": "加入队列",
  "wanted.standbyQueuedRefreshFailed":
    "该版本已加入队列，但列表无法刷新。请刷新页面以查看当前状态。",
  "wanted.standbyCancelAndQueue": "取消并加入队列",
  "wanted.standbyQueuedCancelFailed":
    "该版本已加入队列，但有 {{count}} 个冲突下载无法取消，仍在运行。",
  "wanted.standbyRank": "排名 {{rank}}",
  "wanted.standbyIndexer": "索引器",
  "wanted.standbySize": "大小",
  "wanted.standbySeeders": "做种数",
  "wanted.standbyScore": "评分",
  "wanted.standbyAge": "发布时间",
  "wanted.seasonPack": "季度合集",
  "wanted.noStandbyCandidates": "无候选版本",
  "settings.oauthJellyfinCallbackCopied": "已复制 Jellyfin 回调 URL。",
  "settings.oauthClientIdCopied": "已复制 OAuth 客户端 ID。",
  "status.copyFailedSelected": "无法复制。文本已选中，请按 Ctrl+C 或 ⌘C。",
  "status.copyFailed": "无法复制：浏览器拒绝了剪贴板访问。",
  "pendingImports.conflict.returnToConflicts": "返回文件夹冲突",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "此文件夹重新命名会让一个额外的电影文件留在作品文件夹之外。请保留文件夹名称，或在重新命名前将作品连同其额外文件一起移动。",
  "pendingImports.conflict.taskMissing":
    "此解决工作已不存在。请到“活动”查看其位置作业，或关闭此进度面板。",
  "pendingImports.conflict.hideProgress": "隐藏进度",
  "pendingImports.conflict.showFiles": "显示文件",
  "pendingImports.conflict.sampledFiles":
    "仅显示部分路径样本；数量包含所有文件。",
  "pendingImports.conflict.ownershipHelp":
    "此作品已拥有 {{folder}}。预览“全部接管”或“保留一个”来整理其文件夹；若此文件夹属于其他作品，请使用“修正比对”。",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "请选择要解决的待处理文件夹冲突。",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "所选的冲突已不存在。请刷新页面。",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED": "此冲突无法以此流程解决。",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "某个冲突文件或文件夹已不存在。请恢复访问或重新扫描媒体库。",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "某个冲突文件夹路径指向文件而非目录。",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "Scryer 没有权限读取某个冲突文件或文件夹。",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "无法读取某个冲突文件或文件夹。请检查保存空间访问并刷新预览。",
  "error.reason.LOCATION_CONFLICT_NETWORK_SHARE_UNSUPPORTED":
    "网络共享上的文件夹无法合并。",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "无法准备冲突预览。请刷新预览；若仍失败，请检查服务器记录。",
  "pendingImports.conflict.actionableCount":
    "{{failed}} 个无法解决，将会跳过。",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "某个文件夹位于允许的根目录之外，或无法安全访问。",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "文件夹归属已变更。请刷新预览。",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "解决此冲突所需的媒体已遗失。",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "文件或文件夹归属已变更。套用前请刷新预览。",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "继续前请确认列出的永久删除项目。",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "预览后有文件已变更。请刷新预览。",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "资源回收目的地无法使用。请恢复访问后再试一次。",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "某个冲突文件夹内有一部标示为其他作品的电影。请将每部电影移到各自的文件夹，然后刷新预览。",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "此作品分成多个部分，只保留一个文件会移除其他部分。请改用“全部接管”。",
  "pendingImports.conflict.select": "选择冲突",
  "pendingImports.conflict.adoptAll": "全部接管",
  "pendingImports.conflict.keepOne": "保留一个",
  "pendingImports.conflict.title": "解决文件夹冲突",
  "pendingImports.conflict.policy": "媒体原则",
  "pendingImports.conflict.leftovers": "剩余文件",
  "pendingImports.conflict.preserveAll": "保留所有文件",
  "pendingImports.conflict.mediaOnly": "只保留媒体文件",
  "pendingImports.conflict.preview": "刷新预览",
  "pendingImports.conflict.sampled": "这是样本。数量包含整个选择范围。",
  "pendingImports.conflict.titleColumn": "作品",
  "pendingImports.conflict.primary": "主要文件",
  "pendingImports.conflict.moveBytes": "待移动",
  "pendingImports.conflict.recycleBytes": "待回收",
  "pendingImports.conflict.leftoverFiles": "剩余文件",
  "pendingImports.conflict.renamedFiles": "已重新命名 {{count}} 个",
  "pendingImports.conflict.filesBytes": "{{count}} 个文件 · {{bytes}}",
  "pendingImports.conflict.filesBytes.one": "{{count}} 个文件 · {{bytes}}",
  "pendingImports.conflict.apply": "套用解决方式",
  "pendingImports.conflict.permanentTitle": "要永久删除文件吗？",
  "pendingImports.conflict.permanentDescription":
    "未设置回收站。预览中的 {{count}} 个文件（{{bytes}}）将被永久删除。此操作无法恢复。",
  "pendingImports.conflict.permanentConfirm": "永久删除",
  "pendingImports.conflict.previewFailed": "无法预览这些冲突。请再试一次。",
  "pendingImports.conflict.applyFailed":
    "无法开始解决冲突。请刷新预览后再试一次。",
  "pendingImports.conflict.progress":
    "已处理 {{total}} 个冲突中的 {{settled}} 个；{{failed}} 个失败。",
  "pendingImports.conflict.completed":
    "解决完成：{{total}} 个中已处理 {{settled}} 个；{{failed}} 个失败。",
  "pendingImports.conflict.progressUnavailable":
    "暂时无法取得进度。背景工作可以继续执行；请查看“活动”。",
  "pendingImports.conflict.operation": "检视作业 {{id}}",
  "pendingImports.conflict.selectPage": "选择此页的冲突",
  "pendingImports.conflict.selected": "已选择 {{count}} 个",
  "pendingImports.conflict.selectedConflicts": "{{count}} 个为文件夹冲突",
  "pendingImports.conflict.resolveSelected": "解决所选项目",
  "move.operationType.FOLDER_CONSOLIDATION": "文件夹合并",
  "move.operationType.FOLDER_KEEP_ONE": "保留一个文件夹",
  "settings.copyVerificationTitle": "复制验证",
  "settings.copyVerificationScope":
    "适用于下载客户端导入以及媒体库与根目录移动。默认为“快速”。",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "无法验证此媒体，因此不能替换媒体库中的现有文件。",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "此播放列表或附属文件可能依赖其他文件，需要检查。",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "无法读取媒体。请检查源文件的访问权限后重试。",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "媒体结构格式错误。请在导入前检查源文件。",
  "error.reason.MEDIA_PROBE_ENCRYPTED": "媒体已加密，无法验证。",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED":
    "文件比其容器声明的短，部分内容缺失。导入将等待审查。",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED_DETAIL":
    "容器（{{structure}}）声明了 {{declaredEnd}}，但文件只有 {{fileLength}}，缺少 {{missingBytes}}。导入将等待审查。",
  "media.extentStructure.matroskaSegment": "Matroska 段",
  "media.extentStructure.matroskaSeekEntry": "Matroska 寻址条目",
  "media.extentStructure.mp4TopLevelBox": "MP4 顶层盒",
  "media.extentStructure.mp4SampleTable": "MP4 样本表",
  "media.extentStructure.riffSize": "RIFF 头部大小",
  "media.extentStructure.aviMovi": "AVI movi 列表",
  "media.extentStructure.aviIndex": "AVI 索引",
  "media.extentStructure.unknown": "未知结构",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "此文件已被标记为此作品的不良文件，因此未导入。",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "无法检查此作品的不良文件，因此导入将等待审查。",
  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "系统时钟偏差超过 5 分钟，Scryer 无法连接到元数据网关。请同步系统时钟并重启 Scryer。",
  "initialAuth.title": "设置 Scryer 的访问方式",
  "initialAuth.description": "继续之前，请选择此实例是否需要登录。",
  "initialAuth.choose": "其他人应如何访问 Scryer？",
  "initialAuth.passwordMode": "需要管理员密码",
  "initialAuth.noAuthMode": "不验证直接继续",
  "initialAuth.environment": "您的启动环境限制了可用的验证模式。",
  "initialAuth.admin": "设置 admin 的密码。至少使用 {{minLength}} 个字符。",
  "initialAuth.password": "新密码",
  "initialAuth.confirm": "确认密码",
  "initialAuth.mismatch": "两次输入的密码不一致。",
  "initialAuth.acknowledge":
    "我了解任何能连到此未验证实例的人都可以以管理员身分操作。现有的网络限制仍然适用。",
  "initialAuth.networkHeading": "谁可以连到 Scryer？",
  "initialAuth.networkLocal": "只有这台电脑",
  "initialAuth.networkLocalBody": "可通过 localhost 连接。",
  "initialAuth.networkOther": "其他电脑可以连接到 Scryer",
  "initialAuth.networkOtherBody":
    "您网络上的其他装置可以连到 Scryer。重新启动后生效。",
  "initialAuth.networkContainer": "网络访问由您的容器所发布的端口决定。",
  "initialAuth.networkEnvironment":
    "此安装以 SCRYER_BIND 固定了 Scryer 的地址。",
  "initialAuth.noAuthNetworkWarning":
    "若不验证，您网络上任何能连到 Scryer 的人都会取得完整的管理员权限，而且从其他电脑进行未验证访问已不建议使用。若其他电脑需要使用 Scryer，请改选“需要管理员密码”。",
  "initialAuth.restartTitle": "重新启动 Scryer",
  "initialAuth.restartBody":
    "设置已保存。Scryer 重新启动后，其他电脑即可连接。",
  "initialAuth.restartNow": "立即重新启动",
  "initialAuth.restartLater": "稍后重新启动",
  "initialAuth.restarting": "正在重新启动 Scryer…",
  "initialAuth.restartUnreachable":
    "Scryer 已 45 秒没有回应。请检查服务器输出，然后重新加载此页面。",
  "initialAuth.code": "设置代码",
  "initialAuth.codeHelp":
    "一次性代码可在服务器主控台或容器／服务输出中找到。桌面版请开启 Scryer 数据文件夹中的 logs/console.log。重新启动 Scryer 会更换代码。",
  "initialAuth.continue": "保存密码并继续",
  "initialAuth.continueWithout": "确认不验证并继续",
  "initialAuth.saving": "正在保存…",
  "initialAuth.loadFailed": "无法加载验证设置状态。请重试以继续。",
  "initialAuth.retry": "重试",
  "initialAuth.saveFailed": "无法保存验证设置。",
  "initialAuth.required": "继续之前请完成验证设置。",
  "initialAuth.alreadyCompleted": "验证设置已完成。请刷新以继续。",
  "initialAuth.replaceRequired": "请以临时管理员密码登录并更换它。",
  "initialAuth.invalidCode":
    "请输入服务器主控台中的设置代码；桌面版请查看 Scryer 数据文件夹中的 logs/console.log。",
  "initialAuth.rateLimited": "错误的设置代码次数过多。请等待一分钟后再试一次。",
  "initialAuth.modeConflict": "此选择与启动环境或提供的密码冲突。",
  "initialAuth.acknowledgeRequired": "请确认您要在不验证的情况下继续。",
  "initialAuth.sessionExpired": "此临时会话已过期。请重新登录以继续。",
  "initialAuth.replacementTitle": "选择新密码",
  "initialAuth.replacementDescription":
    "此次登录使用的是临时管理员密码。请更换为只有您知道的其他密码。",
  "initialAuth.showPasswords": "显示密码",
  "initialAuth.signOut": "退出登录",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED": "无法链接外部账号。",
  "error.reason.CATALOG_TAG_INVALID": "作品标签无效。",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "请输入 IP 地址，例如 127.0.0.1 或 192.168.1.20，不含端口。",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "此安装以 SCRYER_BIND 设置 Scryer 的地址，因此无法在此变更。",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "请选择一个地址或默认值，不能两者都选。",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer 已在使用此网络设置，无须重新启动。",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "Scryer 无法在此自行重新启动。请以您启动它的方式重新启动。",
  "error.reason.SETTINGS_DISCOVERY_COUNTRY_INVALID":
    "请按两位字母代码选择国家/地区。",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "延迟配置文件目录无效。",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "受信任 Proxy 原则无效。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID": "做种配置文件无效。",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_DELETE_UNSUPPORTED":
    "此下载客户端无法删除下载的文件。",
  "error.reason.DOWNLOAD_SUBMIT_PAYLOAD_TOO_LARGE_FOR_CLIENT":
    "此下载客户端无法接收此发布：所需的请求超出 Scryer 向此客户端发送的大小上限。",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_IN_USE":
    "导入仍在使用此下载的文件。请在保留文件的情况下移除，或稍后再试。",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_MAY_BE_LIBRARY_FILES":
    "此下载的文件是或可能是媒体库文件，因此不能随下载一起删除。",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "插件描述与此 SDK 不相容。",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "插件描述要求了无效的主机权限。",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "WebSocket 连接不支持 API 密钥。",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "未验证的 WebSocket 访问需要 Scryer 网页客户端证明。",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "某个允许的主机名无效。请输入最多 64 个主机名，不含协议、端口或路径。",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "此列表未包含此页面正在使用的主机名，保存后会将此页面锁在外面。请先加入该名称。",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "在仅信任来自受信任 Proxy 的转送地址之前，请先添加一个受信任 Proxy。",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "连到 Scryer 所用的主机名不在其允许的主机名列表中。",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "成品 URL 解析到私人或其他被禁止的目的地。",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE": "无法解析成品主机。",
  "error.reason.INDEXER_CATEGORY_MISMATCH": "索引器分类与发布内容不符。",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING": "Scene 字幕仍在准备中",
  "importHistory.skipReason.ALREADY_IMPORTED": "已导入",
  "importHistory.skipReason.DUPLICATE_FILE": "重复的文件",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED": "被下载后规则封锁",
  "importHistory.skipReason.POLICY_MISMATCH": "不符合导入原则",
  "importHistory.skipReason.UNRESOLVED_IDENTITY": "无法确定作品身分",
  "importHistory.skipReason.UNPARSEABLE_EPISODE": "无法识别集数",
  "importHistory.skipReason.NO_VIDEO_FILES": "找不到视频文件",
  "importHistory.skipReason.UNWANTED_EXECUTABLES": "下载内容包含不需要的执行档",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS": "下载仍在进行中",
  "importHistory.skipReason.SOURCE_CHANGED": "检查后来源已变更",
  "importHistory.skipReason.SOURCE_UNAVAILABLE": "来源暂时无法使用",
  "importHistory.skipReason.DISK_FULL": "磁盘空间不足",
  "importHistory.skipReason.PERMISSION_DENIED": "权限遭拒",
  "importHistory.skipReason.PASSWORD_REQUIRED": "压缩包需要密码",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "需要解压缩工具",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT": "解压缩超时",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "解压缩已被阻止，需重试才能继续",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT": "作品文件夹需要处理",
  "importHistory.sourceFault.IMPORT_SOURCE_MISSING": "已完成的下载不在其位置。",
  "importHistory.sourceFault.IMPORT_SOURCE_ACCESS_DENIED":
    "对已完成下载的访问遭拒。",
  "importHistory.sourceFault.IMPORT_SOURCE_SHARE_NOT_CONNECTED":
    "已完成下载所在的网络共享未连接。",
  "importHistory.sourceFault.IMPORT_SOURCE_HOST_UNREACHABLE":
    "无法连接到已完成下载所在的服务器。",
  "importHistory.sourceFault.IMPORT_SOURCE_CONNECTION_REFUSED":
    "已完成下载所在的服务器拒绝了连接。",
  "importHistory.sourceFault.IMPORT_SOURCE_TIMED_OUT": "读取已完成的下载超时。",
  "importHistory.sourceFault.IMPORT_SOURCE_CONNECTION_LOST":
    "读取已完成的下载时，与服务器的连接已断开。",
  "importHistory.sourceFault.IMPORT_SOURCE_SIGN_IN_REFUSED":
    "服务器拒绝了网络共享的登录。",
  "importHistory.sourceFault.IMPORT_SOURCE_SHARE_NOT_FOUND":
    "服务器上没有该名称的网络共享。",
  "importHistory.sourceFault.IMPORT_SOURCE_FOLDER_SHARED":
    "已完成的下载位于可能与其他下载共用的文件夹中，下载客户端无法指明哪些文件属于它。",
  "importHistory.sourceFault.IMPORT_SOURCE_FILES_NOT_REPORTED":
    "下载客户端尚未报告哪些文件属于此下载。",
  "importHistory.sourceFault.IMPORT_SOURCE_UNREADABLE":
    "无法读取已完成的下载。",
  "error.reason.LIST_SOURCE_RATE_LIMITED": "列表提供方要求减少请求次数。",
  "error.reason.LIST_SOURCE_UNAVAILABLE": "无法连接到列表提供方。",
  "error.reason.LIST_SOURCE_FAILED": "提供方没有返回可读取的列表。",
  "error.fallback.accountSecurityVerificationFailed": "账号安全性验证失败。",
  "error.fallback.connectedAppCouldNotBeRevoked": "无法撤销已链接的应用程序。",
  "error.fallback.connectedAppsCouldNotBeLoaded": "无法加载已链接的应用程序。",
  "error.fallback.connectionFailed": "连接失败",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "连接成功，但无法开始 Prowlarr 探索",
  "error.fallback.connectionTestFailed": "连接测试失败",
  "error.fallback.embyConnectTestFailed": "Emby Connect 测试失败",
  "error.fallback.failedToCompleteSetup": "无法完成设置",
  "error.fallback.failedToCreateLibrary": "无法创建媒体库",
  "error.fallback.failedToFinalizeImport": "无法完成导入",
  "error.fallback.failedToLoadImportActivity": "无法加载导入活动。",
  "error.fallback.failedToLoadImportProgress": "无法加载导入进度",
  "error.fallback.failedToLoadPreview": "无法加载预览",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "无法加载 Prowlarr 探索状态",
  "error.fallback.failedToLoadQueue": "无法加载队列。",
  "error.fallback.failedToLoadWarmupProgress": "无法加载预热进度",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "无法重新开始 Prowlarr 探索",
  "error.fallback.failedToSave": "无法保存",
  "error.fallback.failedToUpdateFacetVisibility": "无法更新要显示的媒体类型。",
  "error.fallback.failedToUpdateDiscoveryShowAdult":
    "无法更新是否显示成人作品。",
  "error.fallback.failedToUpdateSponsorPreference": "无法更新赞助偏好设置。",
  "error.fallback.importFailed": "导入失败",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "创建结果不确定。请重新加载 OAuth 应用程序后再试一次。",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "此 OAuth 请求的客户端或重新导向 URI 无效。",
  "error.fallback.unableToAuthorizeThisIntegration": "无法授权此集成。",
  "error.fallback.unableToCancelImport": "无法取消导入。",
  "error.fallback.unableToCreateAPIKey": "无法创建 API 密钥。",
  "error.fallback.unableToDeleteOAuthApplication": "无法删除 OAuth 应用程序。",
  "error.fallback.unableToLoadAPIKeys": "无法加载 API 密钥。",
  "error.fallback.unableToLoadOAuthApplications": "无法加载 OAuth 应用程序。",
  "error.fallback.unableToRevokeAPIKey": "无法撤销 API 密钥。",
  "error.fallback.unableToSaveOAuthApplication": "无法保存 OAuth 应用程序。",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "另一个搜索正在执行。请等它完成或取消后再开始此搜索。",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "下载成品的重新导向次数已用尽。",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "下载成品超过重新导向上限。",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "下载成品的重新导向形成回圈。",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "下载成品的重新导向必须使用 HTTP(S) 或 magnet URL。",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "不支持成品下载：未连接索引器成品解析器。",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "自动搜索需要指定作品。",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "自动搜索需要指定作品，且无法选择待寻项目。",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "频宽限制必须大于或等于零。",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "标准下载提交需要下载 ID。",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED": "需要客户端 ID。",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "此下载客户端类型不支持连接测试。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "下载成品的重新导向位置无效。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "下载成品的重新导向缺少位置。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "此发布没有可获取的下载成品。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "已解析下载 URL，但结果不是 NZB、magnet URI 或 torrent 文件。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "下载成品 URL 无效。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "下载客户端没有有效的基础 URL。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "下载客户端设置 JSON 无效。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "找不到下载客户端设置。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd 需要 API 密钥，或用户名和密码。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED": "下载客户端已禁用。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "无法从设置计算基础 URL－需要主机。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "找不到下载客户端项目。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND": "找不到下载客户端。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "没有为此类型设置下载客户端。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "不支持此下载客户端类型。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "下载客户端不存在或已禁用。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "必须提供至少一个下载客户端设置字段。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "URL 不得包含内嵌的认证信息。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "URL 必须包含主机。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "URL 无效。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "URL 必须使用 http 或 https。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "HTTP 下载器需要绝对的下载目录路径。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "下载目录不是目录。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "下载目录无法写入。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "HTTP 下载器需要下载目录。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "无法访问下载目录。",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE": "某个下载无法暂停。",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE": "某个下载无法继续。",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "经 Proxy 的下载 URL 与指派的索引器来源不符。",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "指派的下载客户端 Proxy 已禁用。",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND": "找不到下载 Proxy。",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "所选的下载客户端已不符合资格。请刷新路由后重试。",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "下载来源必须是 NZB URL。",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "将下载加入队列需要来源提示。",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND": "找不到下载提交。",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID": "集数值无效。",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "下载成品的重新导向必须使用 HTTP(S) URL。",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "此下载已提交给 HTTP 下载器。",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND": "找不到 HTTP 下载。",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "HTTP 下载器队列无法写入。",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "无法检查 HTTP 下载器队列。",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "某个 HTTP 下载器设置超出允许范围。",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "不支持的 ID 搜索媒体类型。",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "需要索引器成品来源。",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "索引器基础 URL 无效。",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "刷新索引器功能需要其基础 URL。",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "刷新索引器功能时未取得其指派的 Proxy；拒绝直接发送。",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID": "索引器设置无效。",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND": "找不到索引器设置。",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "索引器错误游标无效。",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "索引器对应已变更；请刷新路由后重试。",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND": "找不到索引器。",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "不支持此索引器提供方。",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "此索引器的 Proxy 已禁用。",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND": "找不到索引器 Proxy。",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "索引器解析到不同的项目；拒绝提交。",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "索引器解析到不同的页面；拒绝提交。",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "索引器路由无法使用。",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "验证期间索引器设置已变更；请重新加载后再试一次。",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "必须提供至少一个索引器设置字段。",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "magnet 需要 torrent 协议。",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "派送生命周期搜索需要已接受的回执意图。",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "派送生命周期搜索需要预先配置的工作执行 ID。",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "找不到比对到的作品。",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "相符的集数已暂停或正在下载。请恢复已暂停的取得，或等待下载完成。",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "路由未允许任何已启用且相容的下载客户端。",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID": "NZBGet 任务 ID 无效。",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "NZBGet 的 KeepHistory 设置为 0，因此完成的下载会在 Scryer 导入前被移除。请在 NZBGet 中将 KeepHistory 设为至少 1。",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet 不支持此请求格式。",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID": "NZBGet 队列 ID 无效。",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "此 NZBGet 版本过旧。Scryer 需要 NZBGet 12.0 或更新版本。",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "解析出的 NZB 成品超过大小上限。",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "NZB 下载内容是一个文件；只能暂存未压缩、gzip、zlib 或 zstd 的 NZB。",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "无法解压缩压缩的 NZB 内容。",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "NZB 下载内容看起来不像 XML。",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "NZB 下载内容的根元素必须是 <nzb>。",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED": "NZB XML 文字解码失败。",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "NZB 下载内容在根元素之外还有内容。",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "NZB 下载内容不是有效的 XML：文件意外结束。",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "输出名称不是单纯的文件名称。",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "需要工作 ID 与替换密码。",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "此发布涵盖的内容已暂停取得。搜索前请先恢复。",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "此搜索等待期间取得已被暂停。搜索前请先恢复。",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr 拒绝了设置的认证信息。",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID": "Prowlarr 设置无效。",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Prowlarr 上层设置仅供管理；请通过已同步的下层索引器搜索。",
  "httpRelease.refusal.detailsUnavailable":
    "此发布的详细信息已不可用。请重新搜索以获取。",
  "httpRelease.refusal.live": "此发布是直播，无法下载。",
  "httpRelease.refusal.upcoming": "此发布尚未发布。",
  "httpRelease.refusal.removed": "此发布已被提供方移除。",
  "httpRelease.refusal.unsupportedTransport":
    "此发布未以 HTTP 下载器可获取的形式提供。",
  "httpRelease.refusal.separateTracks":
    "此发布仅以分离的音频和视频轨道提供，无法合并。",
  "httpRelease.refusal.noMediaResource": "此发布没有可下载的媒体文件。",
  "httpRelease.refusal.noSubtitleResource": "此发布未提供所需语言的字幕。",
  "httpRelease.refusal.noAudioResource": "没有媒体资源符合所需的音讯语言。",
  "httpRelease.refusal.unsupportedAuth":
    "此资源需要提供方登录，而 HTTP 下载器无法提供。",
  "httpRelease.refusal.unknownContainer":
    "无法将下载的内容辨识为支持的视频容器。已保留部分文件。",
  "httpRelease.refusal.destinationExists": "目的地已存在。现有文件未受影响。",
  "httpRelease.refusal.publicationFailed":
    "无法在此文件系统上安全地发布下载。已保留部分文件。",
  "httpRelease.refusal.recoveryUnverified":
    "无法根据此下载验证现有输出。已将其保留以供检查。",
  "palette.title": "色彩配置",
  "palette.description": "为您的账号选择在所有装置上的外观。",
  "palette.scryerDefault": "Scryer 默认",
  "palette.slate": "石板",
  "palette.ocean": "海洋",
  "palette.forest": "森林",
  "palette.plum": "梅紫",
  "palette.ember": "余烬",
  "palette.graphite": "石墨",
  "palette.papyrus": "莎草纸",
  "palette.terminal": "终端",
  "palette.arctic": "极地",
  "palette.highContrast": "高对比度",
  "palette.dune": "沙丘",
  "palette.sequoia": "红杉",
  "palette.dusk": "黄昏",
  "palette.lagoon": "泻湖",
  "palette.psychosis": "精神错乱",
  "palette.neon": "霓虹",
  "palette.reactor": "反应堆",
  "palette.acid": "酸性",
  "palette.synthwave": "合成器浪潮",
  "palette.style": "样式",
  "palette.styleStandard": "标准",
  "palette.styleSquare": "方正",
  "palette.styleGlass": "玻璃",
  "palette.choose": "选择色彩配置",
  "palette.saveFailed": "无法保存您的外观。已还原先前的选择。",
  "titleDelete.refusal.selection": "请选择不重复的标题。",
  "titleDelete.refusal.busy": "删除操作已在进行中。",
  "titleDelete.refusal.preview": "请刷新删除预览并确认。",
  "titleDelete.refusal.confirmation": "输入 DELETE 以确认删除。",
  "titleDelete.refusal.boundary":
    "标题文件夹必须位于媒体库根目录内，不能是根目录本身。",
  "titleDelete.refusal.ownership": "无法验证文件夹的归属。文件已保留。",
  "titleDelete.refusal.layout": "无法将此文件夹或其内容作为单个标题安全删除。",
  "titleDelete.refusal.unavailable":
    "媒体库根目录不可用。请恢复访问后重新预览。",
  "titleDelete.refusal.outsideRoots":
    "文件路径不在任何已配置的媒体库根目录内。请修正媒体库根目录或标题文件夹后重新预览。",
  "queue.attention.downloadPasswordRetry":
    "下载密码重试正在等待核对。如果客户端已不再有该任务，请移除此下载。",
  "queue.attention.importWaitsForOther":
    "同一客户端任务的另一个导入尚未完成。完成后，此导入会自动开始。",
  "titleDelete.refusal.recycle": "标题已删除，但部分回收站条目无法清除。",
  "titleDelete.refusal.retry": "目录清理失败。请获取新的预览后再重试。",
  "titleDelete.refusal.recycleBinChanged":
    "回收站已被开启或关闭。请重新预览并确认。",
  "titleDelete.refusal.recycleBinDisabled":
    "回收站已关闭，因此未删除任何内容。请重新预览。",
  "settings.downloadClientHttpDownloadDir": "下载文件夹",
  "settings.downloadClientHttpDownloadDirHelp":
    "完成的文件及其部分文件的写入位置（Scryer 看到的路径）。此下载器的队列保存在其中的 .scryer-http 文件夹里。",
  "settings.downloadClientHttpMaxConcurrentDownloads": "同时下载数",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "同时下载的发布数量（1 到 8）。",
  "settings.downloadClientHttpMaxConnectionsPerHost": "每个主机的连接数",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "可同时从同一服务器获取的下载数量（1 到 8）。",
  "settings.downloadClientHttpBandwidthLimit": "带宽限制（KiB/s）",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "限制下载到本机的速度，由此客户端的所有下载共享。留空或 0 表示不限制。",
  "settings.downloadClientTorboxApiKey": "API 令牌",
  "settings.downloadClientInfinidyskApiKeyHelp":
    "从 InfiniDysk 的“设置 → 下载客户端”复制主机、端口和 API 密钥。Scryer 必须能以相同路径（或通过路径映射）看到 InfiniDysk 的完成文件夹及其挂载。从 InfiniDysk 移除任务绝不会删除挂载中的文件。",
  "settings.downloadClientTorboxApiKeyHelp": "TorBox 账户的 API 令牌。",
  "settings.downloadClientTorboxCachedOnly": "仅限已缓存",
  "settings.downloadClientTorboxCachedOnlyHelp": "拒绝 TorBox 尚未缓存的下载。",
  "httpRelease.refusal.filePathInvalid":
    "此下载中有文件的路径无法保存到其下载文件夹内。",
  "httpRelease.refusal.tooManyFiles":
    "此下载的文件数量超过单个下载可容纳的数量。",
  "httpRelease.refusal.linkKeyInvalid": "此下载中有文件没有可用的链接引用。",
  "httpRelease.refusal.linkSourceUnavailable":
    "此下载中有文件需要此下载器无法获取的链接。",
  "httpRelease.refusal.linkRefused": "服务器一再拒绝某个文件的下载链接。",
  "httpRelease.refusal.linkUnavailable": "某个文件始终没有可用的下载链接。",
  "httpRelease.refusal.diskFull": "下载文件时磁盘空间不足。",
  "error.reason.TORBOX_TOKEN_REJECTED": "TorBox 拒绝了 API 令牌。",
  "error.reason.TORBOX_PLAN_RESTRICTED": "TorBox 套餐不包含此功能。",
  "error.reason.TORBOX_ACTIVE_LIMIT": "TorBox 账户已达到活动下载数量上限。",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "TorBox 账户处于冷却期，暂不接受新的下载。",
  "error.reason.TORBOX_MONTHLY_LIMIT": "TorBox 账户已达到每月下载上限。",
  "error.reason.TORBOX_HOURLY_LIMIT": "已达到每小时新增 TorBox 下载的上限。",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "此下载超过 TorBox 套餐允许的大小。",
  "error.reason.TORBOX_NOT_CACHED":
    "TorBox 没有缓存此下载，而此客户端只接受已缓存的下载。",
  "error.reason.TORBOX_INVALID_TORRENT": "TorBox 无法读取该种子。",
  "error.reason.TORBOX_INVALID_NZB": "无法读取 NZB。",
  "error.reason.TORBOX_DUPLICATE_ITEM": "此下载已在 TorBox 账户中。",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "TorBox 没有此项目。",
  "error.reason.TORBOX_LINK_OFFLINE": "TorBox 下载链接已离线。",
  "error.reason.TORBOX_RATE_LIMITED": "TorBox 正在限制接受请求的频率。",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox 不可用。",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox 将此下载中的一个文件标记为已感染。",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox 只以 zip 压缩包形式提供此下载中的一个文件。",
  "error.reason.TORBOX_NO_VIDEO_FILE": "此 TorBox 下载中没有视频文件。",
  "error.reason.TORBOX_REMOTE_FAILED": "TorBox 报告此下载失败。",
  "error.reason.TORBOX_ITEM_MISSING": "TorBox 中已不再有此下载。",
  "error.reason.DOWNLOAD_FAILURE_STALLED":
    "此种子已停滞：在设定的时间内没有下载进度。",
  "error.reason.DOWNLOAD_FAILURE_STALLED_ENTRY_KEPT":
    "此种子已停止下载，且从未完成。由于其做种配置文件设为永不移除，或客户端报告其为私有种子，它会连同未完成的数据保留在下载客户端中。如不再需要，请自行在客户端中移除。",
  "error.reason.TORBOX_STALLED": "此下载在 TorBox 上停滞。",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "此 TorBox 下载中的文件名无法在此系统上保存。",
  "error.reason.TORBOX_SOURCE_MISSING":
    "此发布没有可发送到 TorBox 的磁力链接、种子文件或 NZB。",
  "error.reason.TORBOX_ACTION_UNSUPPORTED": "TorBox 不支持对此下载执行此操作。",
  "error.reason.TORBOX_JOB_NOT_FOUND": "此 TorBox 客户端没有该下载。",
  "error.reason.TORBOX_TOKEN_REQUIRED": "TorBox 客户端没有 API 令牌。",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "TorBox 账户中的项目多于 Scryer 检查新下载时读取的数量。请在 TorBox 中删除一些项目。",
  "settings.publicUrlTitle": "公共 URL",
  "settings.publicUrlHelp":
    "用户和服务访问 Scryer 所用的地址，例如 https://scryer.example.com。账户关联和 OAuth 会立即使用更改；通行密钥在 Scryer 重启后才使用。",
  "settings.publicUrlLabel": "公共 URL",
  "settings.publicUrlEnvironmentLocked":
    "由 SCRYER_PUBLIC_URL 设置。请修改环境变量以更改它。",
  "settings.publicUrlInvalid": "配置的公共 URL 无效，未被使用：{{error}}",
  "settings.publicUrlError.invalid_url":
    "请输入绝对的 http 或 https URL，例如 https://scryer.example.com。",
  "settings.publicUrlError.wildcard_host":
    "公共 URL 必须指定单个主机，不能使用通配符。",
  "settings.publicUrlError.credentials": "公共 URL 不能包含用户名或密码。",
  "settings.publicUrlError.query_or_fragment":
    "公共 URL 不能包含查询字符串或片段。",
  "settings.publicUrlError.path_not_allowed":
    "Scryer 在根路径提供服务，因此公共 URL 不能包含路径。",
  "settings.publicUrlError.path_mismatch":
    "公共 URL 的路径必须为空或与 Scryer 的基础路径一致。",
  "settings.publicUrlError.environment_locked":
    "公共 URL 由 SCRYER_PUBLIC_URL 设置，无法在此更改。",
  "settings.publicUrlError.save_and_reset": "不能同时保存和清除公共 URL。",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "此更改会使已注册的通行密钥失效。请确认后再保存。",
  "settings.publicUrlPasskeyRestart":
    "通行密钥会在 Scryer 重启后采用更改后的公共 URL。",
  "settings.publicUrlClear": "清除公共 URL",
  "settings.publicUrlSaved": "公共 URL 已保存。",
  "settings.publicUrlLoadError": "无法加载公共 URL。",
  "settings.publicUrlSaveError": "无法保存公共 URL。",
  "settings.publicUrlEffectiveValues": "生效值",
  "settings.publicUrlColumnSetting": "设置",
  "settings.publicUrlColumnValue": "值",
  "settings.publicUrlColumnSource": "来源",
  "settings.publicUrlEffective": "公共 URL",
  "settings.publicUrlBasePath": "基础路径",
  "settings.publicUrlBindAddress": "绑定地址",
  "settings.publicUrlBindPending": "重新启动后的监听地址",
  "settings.networkGroupTitle": "网络",
  "settings.networkTitle": "谁可以连接到 Scryer",
  "settings.networkHelp":
    "选择只有这台电脑，或网络上的其他电脑也能开启 Scryer。变更会在 Scryer 重新启动后生效。",
  "settings.networkAdvanced": "进阶",
  "settings.networkCustom": "这台电脑上的特定地址",
  "settings.networkCustomLabel": "IP 地址",
  "settings.networkCustomHelp":
    "输入属于这台电脑的 IP 地址，例如它在网络上的地址。Scryer 会保留当前的端口。",
  "settings.networkPinnedEnvironment":
    "这些控制项已禁用，因为 Scryer 启动设置中的 SCRYER_BIND 覆写了此设置。以 cargo xtask serve 启动的开发执行会自动设置它。请在启动设置中变更地址并重新启动 Scryer，或移除覆写以在此管理。",
  "settings.networkPinnedContainer":
    "网络访问由您的容器发布的端口决定，因此无法在此变更。",
  "settings.networkClear": "使用默认值",
  "settings.networkSaved": "已保存网络访问设置。",
  "settings.networkLoadError": "无法加载网络访问设置。",
  "settings.networkSaveError": "无法保存网络访问设置。",
  "settings.networkPendingSource": "重新启动后",
  "settings.networkRestartPending": "Scryer 重新启动后将在 {{address}} 监听。",
  "settings.networkRestartNow": "立即重新启动",
  "settings.networkRestarting": "正在重新启动 Scryer…",
  "settings.networkRestartUnreachable":
    "Scryer 已 45 秒没有回应。若您变更了可连接的对象，请在新地址（{{address}}）开启它，或检查服务器输出。",
  "settings.networkRestartFailed": "无法重新启动 Scryer。",
  "settings.networkFallbackTitle":
    "Scryer 正在 {{address}} 监听，而非设置的地址。",
  "settings.networkFallback.unbindable":
    "Scryer 无法使用 {{address}}，因此维持只能从这台电脑连接。请确认该地址属于这台电脑，然后再选择一次。",
  "settings.networkFallback.storedInvalid":
    "已保存的网络地址无效，因此 Scryer 使用了默认值。请再选择一次以取代它。",
  "settings.networkFallback.storedUnreadable":
    "无法读取已保存的网络地址，因此 Scryer 使用了默认值。请再选择一次以取代它。",
  "settings.publicUrlTrustedProxies": "受信任的代理",
  "settings.publicUrlPasskeyRpId": "通行密钥依赖方 ID",
  "settings.publicUrlPasskeyRpOrigin": "通行密钥来源",
  "settings.publicUrlNotSet": "未设置",
  "settings.publicUrlSourceEnvironment": "环境变量",
  "settings.publicUrlSourceSettings": "已保存的设置",
  "settings.publicUrlSourceDefault": "默认",
  "settings.publicUrlSourcePublicUrl": "公共 URL",
  "settings.publicUrlPasskeyWarningTitle": "现有通行密钥将无法使用",
  "settings.publicUrlPasskeyWarningChanged":
    "已为 {{rpId}} 注册通行密钥。下次重启后，通行密钥将改用 {{nextRpId}}，所有现有通行密钥都将无法登录。",
  "settings.publicUrlPasskeyWarningDisabled":
    "已为 {{rpId}} 注册通行密钥。此公共 URL 无法使用通行密钥（需要 https 域名或 localhost），因此下次重启后通行密钥将被关闭，所有现有通行密钥都将无法登录。",
  "settings.publicUrlPasskeyWarningCounts":
    "{{users}} 位用户拥有通行密钥。其中 {{passkeyOnly}} 位没有身份验证器应用作为第二因素，将被锁定：在其验证因素被重置之前完全无法登录。",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryer 无法统计已注册的通行密钥；请假定部分用户会被锁定。",
  "settings.publicUrlPasskeyWarningRecovery":
    "要恢复访问，仍能登录的管理员可以打开“{{users}}”，对每位被锁定的用户使用“{{reset}}”；或者恢复原来的公共 URL 并重启 Scryer；或者使用 SCRYER_RECOVERY_ADMIN_PASSWORD 启动 Scryer，以恢复管理员身份登录。",
  "settings.publicUrlPasskeyWarningConfirm": "仍然保存",
  "settings.pluginSettings": "插件设置",
  "settings.pluginSettingsLoadFailed": "无法加载插件设置。",
  "settings.pluginSettingsLoading": "正在加载插件设置…",
  "settings.additionalArchivePasswords": "其他密码",
  "settings.additionalArchivePasswordsHelp":
    "每行一个密码。只在压缩包需要密码时尝试。",
  "settings.pluginSecretSaved": "已保存一个值。请输入新值或将其清除。",
  "settings.showEnteredPasswords": "显示输入的密码",
  "settings.hideEnteredPasswords": "隐藏输入的密码",
  "settings.pluginSettingsSaveFailed": "无法保存插件设置。",
  "settings.regoValidationUnavailable": "无法验证。请检查连接后再试着保存。",
  "settings.regoValidationFailed": "规则验证失败。显示错误。",
  "settings.regoFileAvailability":
    "只有在以媒体信息为导入文件评分时可用。发布搜索期间 input.file 为 null；读取字段前请先检查。",
  "settings.regoExtraAvailability":
    "索引器提供的属性。键值因索引器而异，不提供建议。",
  "settings.regoSnippetLabel": "代码片段",
  "settings.regoHelper.blockScore":
    "返回标准封锁扣分（-10000）。其他评分项目仍可抵销此扣分。",
  "settings.regoHelper.sizeGib": "将字节数转换为 GiB。",
  "settings.regoHelper.langMatches":
    "将语言代码与另一个代码或支持的语言别名比较。",
  "settings.regoHelper.normalizeSource":
    "规范化来源标签，例如将 webdl 转为 WEB-DL。",
  "settings.regoHelper.normalizeCodec":
    "规范化编解码器标签，例如将 x265 转为 H.265。",
  "settings.regoHelper.lower": "将字符串转为小写。",
  "settings.regoHelper.upper": "将字符串转为大写。",
  "settings.regoHelper.count":
    "计算数组、集合或对象中的项目数，或字符串中的字符数。",
  "settings.regoHelper.objectGet":
    "读取对象键，不存在时返回默认值。在请求与生命周期规则中请使用具名的输入事实。",
  "settings.regoHelper.startsWith": "返回字符串是否以某个前缀开头。",
  "settings.regoSnippet.scoreEntry": "当发布条件符合时，添加具名的评分调整。",
  "settings.regoSnippet.tagScore":
    "为作品标签添加评分调整。请替换标签与分数的预留位置。",
  "settings.regoSnippet.nullableField":
    "在比较发布群组的小写名称前，先检查是否有发布群组。",
  "settings.regoSnippet.denyRequest":
    "当请求的成人内容事实为 true 时拒绝请求。",
  "settings.regoSnippet.manualRequest":
    "当近期批准数达到门槛时，要求手动审查。",
  "settings.regoHelper.daysSince":
    "RFC3339 时间戳记与评估时间之间的完整天数。仅限生命周期规则。",
  "settings.regoSnippet.unmonitorTagged": "取消监控带有某个标签的对象。",
  "settings.regoSnippet.tagAfterDays": "为添加超过指定天数的对象加上标签。",
  "settings.regoSnippet.setProfile": "将大型作品移到指定的质量配置文件。",
  "settings.trustedProxiesTitle": "速率限制信任的 Proxy",
  "settings.trustedProxiesHelp":
    "仅在识别用于速率限制的客户端时信任来自这些 Proxy 地址的 X-Forwarded-For。这不会变更登录规则、本地访问或速率限制旁路。变更将立即生效。",
  "settings.trustedProxiesAddresses":
    "IPv4、IPv6 或 CIDR 地址（每行一个或以逗号分隔）",
  "settings.trustedProxiesEmptyHelp":
    "保存空列表表示不信任任何 Proxy。已保存的设置将覆写 SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS。",
  "settings.trustedProxiesSavedSource": "来源：已保存的设置",
  "settings.trustedProxiesEnvironmentSource":
    "来源：环境变量（默认为不信任任何 Proxy）",
  "settings.trustedProxiesReset": "使用环境变量/默认值",
  "settings.trustedProxiesSaved": "已套用受信任的 Proxy 政策。",
  "settings.trustedProxiesLoadError": "无法加载受信任的 Proxy 设置。",
  "settings.trustedProxiesSaveError": "无法保存受信任的 Proxy 设置。",
  "mediaInfo.discIntactImport":
    "光碟镜像将作为单一文件导入。若为剧集，请为各单集明确对应已制作的标题。",
  "mediaInfo.dvdNavigation.DYNAMIC_NAVIGATION":
    "此标题播放什么由光盘自身的命令决定，因此无法得知其内容。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAINS_NOT_LINKED":
    "此标题的各部分没有按光盘列出的顺序相连，因此无法得知播放顺序。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_REVISITED":
    "此标题会返回已经离开的部分，因此无法得知播放顺序。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_LOOP":
    "此标题的最后一部分又链接回标题内部，因此没有明确的结尾。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_ANGLES":
    "此标题有多个部分和多个摄像机角度，因此无法得知播放顺序。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_STREAMS_DIFFER":
    "此标题各部分的轨道或字幕颜色不同，因此无法作为一个标题读取。",
  "mediaInfo.dvdNavigation.INTERACTIVE_PROGRAM_CHAIN":
    "此标题会停在静止画面，或不按顺序播放。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_COMMANDS":
    "光盘自身的命令可能会改变此标题播放的内容。",
  "mediaInfo.dvdNavigation.INTERLEAVED_ANGLES":
    "此标题的摄像机角度交错存储，因此无法区分。",
  "mediaInfo.dvdNavigation.CELL_NAVIGATION":
    "此标题的一部分会停在静止画面，或执行光盘的命令。",
  "mediaInfo.discReviewRequired": "光碟分析需要审查",
  "mediaInfo.discImportMovie": "导入电影",
  "mediaInfo.discSkip": "跳过 (未分配)",
  "mediaInfo.discAutomaticChoice": "自动选择最长标题",
  "mediaInfo.discFolderImport":
    "请选择此 Blu-ray 文件夹中哪个标题是正片。只会导入该标题。",
  "mediaInfo.discFolderTranscodingOff":
    "此服务器无法使用转码，因此无法在这里选择光盘标题。",
  "mediaInfo.discFolderHeld": "自动导入暂缓了此光盘：{{reason}}",
  "mediaInfo.discFolderAutomatic": "自动选择",
  "mediaInfo.discFolderListedTitles":
    "光碟的 {{total}} 个标题中有 {{count}} 个长度足以成为正片；其余未列出。",
  "mediaInfo.discFolderListedTitles.one":
    "光碟的 {{total}} 个标题中有 {{count}} 个长度足以成为正片；其余未列出。",
  "mediaInfo.discFolderTitleFacts":
    "章节 {{chapters}} · 片段 {{clips}} · 视角 {{angles}}",
  "mediaInfo.discFolderAudio": "音频：{{tracks}}",
  "mediaInfo.discFolderSubtitles": "字幕：{{languages}}",
  "mediaInfo.discFolderDolbyVision": "Dolby Vision",
  "mediaInfo.discFolderSameClips": "与 {{titles}} 播放相同的片段",
  "mediaInfo.discFolderFullestStreams":
    "最完整的音视频轨列表，自动导入会复制它",
  "mediaInfo.discAudioOtherCodec": "其他编解码器",
  "mediaInfo.discAudioLayout.MONO": "单声道",
  "mediaInfo.discAudioLayout.STEREO": "立体声",
  "mediaInfo.discAudioLayout.MULTI_CHANNEL": "多声道",
  "mediaInfo.discAudioLayout.STEREO_AND_MULTI_CHANNEL": "立体声 + 多声道",
  "mediaInfo.discNoTitles": "未找到支持的光碟标题。原始文件将保留原位。",
  "scoring.mandatoryRejection": "未满足强制要求",
  "scoring.finalScoreRejection": "最终评分不合格",
  "settings.refFnBlockScore": "返回可由其他加分抵消的 -10000 分惩罚",
  "settings.refFnSizeGib":
    "将字节数转换为 GiB（例如 scryer.size_gib(input.release.size_bytes) > 50）",
  "settings.refFnLangMatches":
    '比对包含别名的 ISO 639-3 代码（例如 scryer.lang_matches("jpn", "ja") 为 true）',
  "settings.refFnNormalizeSource":
    '规范化来源名称（例如 "webdl" 转换为 "WEB-DL"）',
  "settings.refFnNormalizeCodec":
    '规范化编解码器名称（例如 "h264" 转换为 "H.264"）',
  "settings.refSectionSandbox": "沙盒与限制",
  "settings.refSandboxIntro":
    "所有用户规则皆在具备下列限制的沙盒 Rego 评估器内执行：",
  "settings.refSandboxNoIO":
    "无网络或文件系统访问权限 — 规则无法发出 HTTP 请求、读取文件或执行任何 I/O。如 http.send 等标准 OPA 内建函数皆无法使用。",
  "settings.refSandboxPkgIsolation":
    "套件隔离 — 每条规则会自动命名空间隔离至其独立的 package，且无法修改其他规则。非基准（baseline）规则可通过 data.scryer.rules.user.<id> 读取其他规则的输出。",
  "settings.refSandboxReadOnly":
    "唯读输入 — 规则仅能读取输入文件。规则无法修改应用程序状态或在多次评估之间保留数据。",
  "settings.refSandboxOutputRestricted":
    "输出仅限 score_entry — 每条规则仅会获取 score_entry 对应表。任何其他定义或指派皆会被忽略。",
  "settings.refSandboxIntegerOnly":
    "分数增减仅限整数 — score_entry 中的值必须为 i32 范围内的整数。验证期间会拒绝浮点数（请使用 round() 或 ceil() 转换）。",
  "settings.refSandboxValidation":
    "保存前验证 — 规则在保存前会针对合成输入进行编译与模拟试行测试。无效的规则将被拒绝。",
  "settings.refSandboxErrorIsolation":
    "错误隔离 — 若单一规则在执行阶段失败，所有其他规则仍会继续正常评估。评分时，失败会记录在日志中，且该规则贡献 0 分。在下载后的导入检查时，您的规则失败会暂缓导入以待审查。",
  "settings.refSectionOutput": "规则输出格式",
  "settings.refOutputIntro":
    "规则必须定义一个 score_entry 规则，回传一个将字符串索引键（评分代码）对应至整数值（分数增减）的 map。正值提升发布版本，负值惩罚发布版本，而 scryer.block_score() 则提供可恢复的 -10000 惩罚分。资格是在计算所有贡献后决定的；强制的质量配置文件要求仍具阻挡性。以文件为基础的规则在下载前自然会成为无操作 (no-op)，因为 input.file 在下载后评估之前皆为 null。",
  "settings.arrImportTranslate": "翻译为 Rego",
  "settings.arrImportTranslationFailed":
    "翻译失败。您粘贴的 JSON 仍可供检视或重试。",
  "settings.arrImportResultSummary":
    "已翻译 {{translated}} 个；{{disabled}} 个已禁用以供手动修复。",
  "settings.arrImportDraftName": "已导入的 Arr 自订格式",
  "settings.arrImportDraftDescription": "从 Arr 自订格式 JSON 导入。",
  "settings.arrImportDiagnostics": "翻译备注",
  "settings.arrImportApply": "使用导入草稿",
  "settings.arrImportDialogDescription":
    "将 Sonarr 或 Radarr 的自订格式导入为评分规则。",
  "settings.arrImportTabConnect": "连接",
  "settings.arrImportTabPaste": "粘贴 JSON",
  "settings.arrImportBaseUrl": "基础 URL",
  "settings.arrImportApiKey": "API 密钥",
  "settings.arrImportStart": "开始导入",
  "settings.arrImportStartAnother": "再次导入",
  "settings.arrImportRunning": "正在导入自订格式…",
  "settings.arrImportRunFailed": "导入在保存任何规则之前就已停止。",
  "settings.arrImportCounts":
    "{{total}} 个自订格式：已保存 {{saved}} 个，待审阅 {{review}} 个，已跳过 {{skipped}} 个，失败 {{failed}} 个",
  "settings.arrImportStateSaved": "已保存，已禁用",
  "settings.arrImportStateNeedsReview": "已保存，已禁用，需要审阅",
  "settings.arrImportStateSavedFailedTranslation": "已保存但未转换",
  "settings.arrImportStateSkipped": "已存在，已跳过",
  "settings.arrImportStatePending": "待处理",
  "settings.arrImportStateFailed": "未导入",
  "settings.arrImportUnmatchedProfiles":
    "没有同名 Scryer 配置文件的质量配置文件：{{names}}",
  "settings.arrImportDuplicateProfiles":
    "来源中以不同分数重复出现的质量配置文件名称：{{names}}",
  "settings.arrImportDiagnosticAt": "{{message}}（{{location}}）",
  "settings.maintainerrImportAction": "从 Maintainerr 移转",
  "settings.maintainerrImportTitle": "从 Maintainerr 移转",
  "settings.maintainerrImportDescription":
    "Scryer 会读取执行中 Maintainerr 的规则群组，并将每个群组保存为一条生命周期规则。",
  "settings.maintainerrImportBaseUrl": "Maintainerr URL",
  "settings.maintainerrImportStart": "开始导入",
  "settings.maintainerrImportStartAnother": "再次导入",
  "settings.maintainerrImportRunning": "正在导入规则群组…",
  "settings.maintainerrImportRunningCount":
    "正在导入规则群组… {{done}} / {{total}}",
  "settings.maintainerrImportRunFailed": "导入在所有规则群组保存之前就已停止。",
  "settings.maintainerrImportCounts":
    "{{total}} 个规则群组：已保存 {{saved}} 个，未转换即保存 {{untranslated}} 个，已跳过 {{skipped}} 个，未导入 {{failed}} 个",
  "settings.maintainerrImportStateSaved": "已保存，已禁用",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "未转换即保存，已禁用",
  "settings.maintainerrImportStateSkipped": "已存在，已跳过",
  "settings.maintainerrImportStatePending": "待处理",
  "settings.maintainerrImportStateFailed": "未导入",
  "settings.maintainerrImportSeverityError": "未转换",
  "settings.maintainerrImportSeverityWarning": "请检查",
  "settings.maintainerrImportDiagnostic": "{{severity}}：{{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}：{{message}}（规则 {{rule}}）",
  "settings.maintainerrImportCode.groupInvalid":
    "依 Maintainerr 的组合方式，此群组的规则永远不会符合。",
  "settings.maintainerrImportCode.groupRulesDisabled": "此群组未使用规则。",
  "settings.maintainerrImportCode.groupRulesEmpty": "此群组没有规则。",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "此群组的规则数超过一条生命周期规则可容纳的数量。",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "此群组的媒体类型不是 Scryer 会处理的类型。",
  "settings.maintainerrImportCode.ruleInvalid": "有一条规则格式错误。",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "有一条规则与另一个属性比较，但该属性不存在。",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "有一条逐用户规则未指定用户。",
  "settings.maintainerrImportCode.applicationUnknown":
    "有一条规则读取 Maintainerr 未列出的应用程序，通常是它未连接的应用程序。",
  "settings.maintainerrImportCode.propertyUnknown":
    "有一条规则读取 Maintainerr 未列出的属性。",
  "settings.maintainerrImportCode.propertyUnmapped":
    "有一条规则读取 Scryer 没有对应事实的属性。",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "有一条规则读取媒体服务器的系列、播放列表或标签。",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "有一条规则读取 Scryer 只在另一种媒体类型上具有的属性。",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "有一条规则的比较无法在 Scryer 中精确表达。",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "有一条规则比较日期是否相等，这取决于 Maintainerr 的时区。",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "有一条规则读取 Scryer 仅持有部分内容的列表，可能符合 Maintainerr 不会符合的作品。",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "有一条规则符合值不存在的情况，而 Scryer 可能缺少 Maintainerr 具有的值。",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "有一条规则比较的日期，Scryer 的纪录可能与 Maintainerr 不同，且方向上可能符合 Maintainerr 不会符合的作品。",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "有一条规则指定的用户在 Scryer 中不存在，它会符合所有该用户未播放过的作品。",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "在 Maintainerr 中此群组只套用于一个媒体服务器媒体库；导入的规则会套用于所有 Scryer 媒体库。",
  "settings.maintainerrImportCode.customValueInvalid":
    "有一条规则的值无法以 Maintainerr 的方式读取。",
  "settings.maintainerrImportCode.actionMissing": "此群组没有动作。",
  "settings.maintainerrImportCode.actionUnsupported":
    "此群组的动作在其媒体类型上没有对应的 Scryer 动作。",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "此群组的质量配置文件不在 Sonarr 或 Radarr 的列表中。",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "没有 Scryer 质量配置文件与此群组的质量配置文件同名。",
  "settings.maintainerrImportCode.sourceTooLarge":
    "转换后的规则超过生命周期规则的大小上限。",
  "settings.maintainerrImportCode.sourceInvalid":
    "转换后的规则未通过生命周期规则验证。",
  "settings.maintainerrImportCode.usernameUnknown":
    "有一条规则指定的用户在 Scryer 中不存在，因此对该用户不会符合任何作品。",
  "settings.maintainerrImportCode.factApproximate":
    "有一条规则读取的 Scryer 事实与 Maintainerr 的略有不同。",
  "settings.maintainerrImportCode.actionApproximate":
    "此群组的动作对应到与 Maintainerr 略有不同的 Scryer 动作。",
  "settings.arrImportDiagnosticAtCondition": "{{message}}（条件 {{number}}）",
  "settings.refTitle": "输入情境参考",
  "settings.refSubtitle": "点击以展开适用于您的 Rego 规则的所有字段完整参考。",
  "settings.refIntro":
    "每条规则都会收到一个包含五个最上层文件的 input 对象。您的 Rego 代码可通过 input.release、input.profile、input.context、input.builtin_score 与 input.file 访问这些文件。为索引器结果评分时 input.file 为 null；只要文件本身经过分析就会填入：在下载后的导入检查时，以及重新为媒体库中已有的文件评分时。",
  "settings.refColField": "字段",
  "settings.refColType": "类型",
  "settings.refColDescription": "说明",
  "settings.refColFunction": "函数",
  "settings.refColReturns": "回传值",
  "settings.refSectionRelease": "— 已解析的发布版本中继数据",
  "settings.refReleaseRawTitle": "来自索引器的原始未解析发布版本标题",
  "settings.refReleaseQuality":
    "检测到的质量层级，小写（例如 2160p、1080p、720p）",
  "settings.refReleaseSource":
    "从名称解析出的媒体来源（例如 WEB-DL、WEBRip、BluRay、HDTV）。scryer.normalize_source 会提供大写形式（WEBDL、WEBRIP、BLURAY）",
  "settings.refReleaseVideoCodec": "视频编解码器（例如 H.265、H.264、AV1）",
  "settings.refReleaseAudio":
    "主要音讯编解码器（例如 DDP、AAC、TRUEHD、DTSMA）",
  "settings.refReleaseAudioCodecs": "以数组形式列出所有检测到的音讯编解码器",
  "settings.refReleaseNormalizedTokens": "发布版本解析器产生的已排序规范化标记",
  "settings.refReleaseAudioChannels": "声道设置（例如 5.1、7.1、2.0）",
  "settings.refReleaseLangsAudio":
    "ISO 639-3 音讯语言代码（例如 eng、jpn）。包含索引器列表报告、在抓取版本时冻结的语言，以及 Scryer 推断的语言：dual-audio 或 MULTi 标记会加入作品的原始语言（未指明语言时另加 eng），未标示语言的版本在配置文件要求音讯语言时会加入原始语言。在保留列表快照之前扫描、采用或导入的文件，只提供名称与文件本身显示的信息",
  "settings.refReleaseIndexerLanguages":
    "索引器列表本身报告的 ISO 639-3 音讯语言代码，于抓取发布时冻结；从不由名称或作品推断，索引器未报告时为空",
  "settings.refReleaseLangsSub": "ISO 639-3 字幕语言代码",
  "settings.refReleaseIsDualAudio":
    "版本名称带有双音轨（dual-audio）标记时为 true",
  "settings.refReleaseIsAtmos": "存在杜比全景声 (Dolby Atmos) 音讯时为 true",
  "settings.refReleaseIsDV": "检测到杜比视界 (Dolby Vision) 中继数据时为 true",
  "settings.refReleaseHasHdrFallback":
    "发布版本解析器检测到 HDR 后备回退层时为 true",
  "settings.refReleaseDetectedHdr": "检测到 HDR（非杜比视界）时为 true",
  "settings.refReleaseIsRemux": "完全 Remux（无转码）时为 true",
  "settings.refReleaseIsBdDisk": "来源为蓝光光碟时为 true",
  "settings.refReleaseStereoscopy":
    "发布版本名称宣告的立体成像样式；null 表示未知",
  "settings.refSectionStereoscopy": "— 立体成像样式",
  "settings.refStereoPresentation":
    "two_d、three_d 或 mixed_2d_3d；这些为名称声明，非已验证的串流属性",
  "settings.refStereoLayout":
    "side_by_side、top_bottom、frame_sequential、row_interleaved、column_interleaved、checkerboard 或 anaglyph；未指定、冲突或混合时为 null",
  "settings.refStereoSampling": "左右或上下格式为 half 或 full；未知时为 null",
  "settings.refStereoEncoding": "由 3D 标记明确佐证时为 mvc；未知时为 null",
  "settings.refReleaseStereoscopyTokens":
    "标准立体标记：stereo:two_d、stereo:three_d、stereo:mixed_2d_3d、stereo:has_3d、stereo:layout:<layout>、stereo:sampling:half/full、stereo:encoding:mvc 与 stereo:<field>_conflict。为空表示未知。原始 normalized_tokens 保留其原意。",
  "settings.refReleaseRevision":
    "数字发布修订版：原始版为 0，PROPER/REPACK/RERIP 为 1，REPACK2 为 2，以此类推",
  "settings.refReleaseIsProper": "发布版本标记为 Proper 时为 true",
  "settings.refReleaseIsRepack": "发布版本标记为 Repack 时为 true",
  "settings.refReleaseIsAiEnhanced": "解析器检测到 AI 增强编码标记时为 true",
  "settings.refReleaseIsHardcodedSubs":
    "在发布版本名称中检测到内嵌/硬字幕时为 true",
  "settings.refReleaseIsPasswordProtected":
    "索引器提供规范化的封存或压缩包密码提示时为 true",
  "settings.refReleaseIsHdr10Plus": "从发布版本中继数据检测到 HDR10+ 时为 true",
  "settings.refReleaseIsHlg": "从发布版本中继数据检测到 HLG 时为 true",
  "settings.refReleaseIs10Bit": "从发布版本中继数据检测到 10-bit 视频时为 true",
  "settings.refReleaseIsUncensored": "发布版本标记为无修剪/无修正时为 true",
  "settings.refReleaseIsDubsOnly": "发布版本标记为仅配音时为 true",
  "settings.refReleaseHasReleaseGroup": "解析出非空的发布小组时为 true",
  "settings.refReleaseIsObfuscated": "发布版本名称看似混淆时为 true",
  "settings.refReleaseIsRetagged": "发布版本名称看似被重新标记或转贴时为 true",
  "settings.refReleaseStreamingService": "检测到的串流服务标签（若存在）",
  "settings.refReleaseEdition": "版本标签，例如 extended、IMAX 或 criterion",
  "settings.refReleaseAnimeVersion": "动漫版本号（例如 v2 或 v3，若存在）",
  "settings.refReleaseEpisodeReleaseType":
    "单集封装类型，例如 single_episode、multi_episode、season_pack 或 unknown",
  "settings.refReleaseIsSeasonPack":
    "发布版本看似包含完整或部分季度合集时为 true",
  "settings.refReleaseIsMultiEpisode": "发布版本看似包含多集时为 true",
  "settings.refReleaseGroup": "发布小组或上传者名称",
  "settings.refReleaseYear": "发布年份",
  "settings.refReleaseParseConf": "解析的信心分数（0.0 至 1.0）",
  "settings.refReleaseSizeBytes":
    "文件大小字节数（使用 scryer.size_gib() 进行转换）",
  "settings.refReleaseAgeDays": "发布版本发布至今的天数",
  "settings.refReleaseThumbsUp": "索引器好评 / 赞同票数",
  "settings.refReleaseThumbsDown": "索引器差评 / 反对票数",
  "settings.refReleaseInfoHash":
    "所列种子的 BitTorrent v1 信息哈希，为 40 位小写十六进制数字。Usenet、仅 v2 的种子以及索引器未报告时为 null",
  "settings.refReleaseTracker":
    "列表条目所链接种子页面的 Tracker：animebytes 或 nyaa。其他条目均为 null",
  "settings.refReleaseTrackerTorrentId":
    "该种子在此 Tracker 上的编号（文本）。tracker 为 null 时始终为 null",
  "settings.refReleaseExtra":
    "插件提供的中继数据对象，可通过 input.release.extra.<key> 读取",
  "settings.refReleaseProtocol":
    "下载协议：usenet、torrent 或 http；不明时为 null。在导入及之后重新评分时沿用列表上的值。除非其列表保留了协议中继数据，否则历史文件仍为不明。",
  "settings.ruleTestListingProtocol": "下载协议",
  "settings.ruleTestModeLabel": "要测试的内容",
  "settings.ruleTestModeRelease": "发布名称",
  "settings.ruleTestModeStoredFile": "测试已保存的文件",
  "settings.ruleTestStoredFile": "已保存的文件",
  "settings.ruleTestStoredFileHelp":
    "以文件本身的大小及抓取时保存的索引器列表事实评分。",
  "settings.ruleTestStoredFileSelectTitle": "请先选择媒体库作品",
  "settings.ruleTestStoredFileLoading": "正在加载文件…",
  "settings.ruleTestStoredFilePlaceholder": "选择文件",
  "settings.ruleTestStoredFileNone": "此作品或此集没有文件",
  "settings.ruleTestStoredFileFilter": "筛选文件",
  "settings.ruleTestStoredFileLoadFailed": "无法加载此作品的文件。",
  "settings.ruleTestListingFacts": "列表事实",
  "settings.ruleTestListingFactsHelp":
    "选用的索引器列表事实。留空的项目对规则而言为不明（null）。发布的年龄从发布时间计算到现在。",
  "settings.ruleTestListingPublishedAt": "发布时间",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31、2024-01-31T12:00:00Z 或 Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "赞",
  "settings.ruleTestListingThumbsDown": "倒赞",
  "settings.ruleTestListingInfoHash": "信息哈希",
  "settings.ruleTestListingDetailsUrl": "详情链接（AnimeBytes 或 Nyaa）",
  "settings.ruleTestListingTrackerTorrent": "Tracker 上的种子",
  "settings.ruleTestListingPasswordProtected": "受密码保护",
  "settings.ruleTestListingUnknown": "不明",
  "settings.ruleTestListingYes": "是",
  "settings.ruleTestListingNo": "否",
  "settings.ruleTestListingIndexerLanguages": "索引器语言（以逗号分隔）",
  "settings.ruleTestListingExtra": "额外属性（JSON 对象）",
  "settings.ruleTestListingPublishedAtInvalid":
    "发布时间必须是日期（2024-01-31）、含秒数与时区的 RFC 3339 时间（2024-01-31T12:00:00Z），或 RFC 2822 日期（Wed, 31 Jan 2024 12:00:00 +0000）。",
  "settings.ruleTestListingVotesInvalid": "票数必须是零或以上的整数。",
  "settings.ruleTestListingInfoHashInvalid":
    "信息哈希必须是 40 位十六进制数字或 32 个 base32 字符。",
  "settings.ruleTestListingExtraInvalid": "额外属性必须是 JSON 对象。",
  "settings.ruleTestResultRelease": "已评分的发布",
  "settings.ruleTestResultListingUnknown":
    "列表事实不明：此文件是在开始保存列表快照之前扫描、采用或导入的，因此对规则而言每项列表事实皆为 null。",
  "settings.ruleTestResultAgeDays": "年龄（天）",
  "settings.ruleTestResultAgeAtGrab": "抓取时 {{days}}",
  "settings.ruleTestResultCapturedAt": "获取时间",
  "settings.refSectionProfile": "— 使用中的质量配置文件设置",
  "settings.refProfileId": "配置文件唯一标识符",
  "settings.refProfileName": "配置文件显示名称",
  "settings.refProfileMain":
    "这是否为该作品的主要质量配置文件；附加的质量配置文件为 false",
  "settings.refProfileQualityTiers": "可接受质量层级的已排序列表",
  "settings.refProfileArchivalQuality": "视为封存标准的最高质量层级",
  "settings.refProfileAllowUnknown": "是否接受无法识别的质量",
  "settings.refProfileSourceAllow": "允许的来源（为空表示允许所有来源）",
  "settings.refProfileSourceBlock": "已封锁的来源",
  "settings.refProfileVCodecAllow": "允许的视频编解码器（为空表示允许所有）",
  "settings.refProfileVCodecBlock": "已封锁的视频编解码器",
  "settings.refProfileACodecAllow": "允许的音讯编解码器（为空表示允许所有）",
  "settings.refProfileACodecBlock": "已封锁的音讯编解码器",
  "settings.refProfileAtmosPreferred":
    "配置文件在可用时优先选择杜比全景声 (Dolby Atmos)",
  "settings.refProfileDVAllowed": "接受杜比视界 (Dolby Vision) 发布版本",
  "settings.refProfileHdrAllowed": "接受 HDR 发布版本",
  "settings.refProfilePreferRemux": "配置文件优先选择完整 Remux 发布版本",
  "settings.refProfileAllowBdDisk": "接受蓝光光碟来源",
  "settings.refProfileAllowUpgrades": "允许升级现有文件",
  "settings.refProfilePreferDualAudio": "配置文件优先选择双语音讯发布版本",
  "settings.refProfileRequiredLangs": "必要的音讯语言（ISO 639-3 代码）",
  "settings.refProfileScoringPersona":
    "解析后的人物志：balanced、audiophile、efficient 或 compatible",
  "settings.refProfileScoringOverrides":
    "明确的配置文件选择；null 保持人物志默认值不变",
  "settings.refSectionScoringOverrides": "— 评分覆写",
  "settings.refOverrideX265": "允许非 4K HEVC；null 继承人物志默认值",
  "settings.refOverrideDolbyVision":
    "拒绝无后备回退层的杜比视界；null 继承人物志默认值",
  "settings.refOverrideCompact": "偏好精简编码；null 继承人物志默认值",
  "settings.refOverrideLossless": "偏好无损音讯；null 继承人物志默认值",
  "settings.refOverrideUpscaled":
    "对倍线/画质提升的发布版本进行扣分；null 继承人物志默认值",
  "settings.refCtxCoverageTotalRuntime":
    "发布版本涵盖范围的总播放时间（分钟，若已知）",
  "settings.refCtxCoverageMemberRuntime":
    "涵盖成员的单一播放时间（分钟，若已知）",
  "settings.refCtxCoverageMemberCount": "涵盖成员的数量（若已知）",
  "settings.refSectionContext": "— 作品与搜索情境",
  "settings.refCtxTitleId": "已知具体作品时的 Scryer 内部作品标识符",
  "settings.refCtxLibraryName":
    "当评估范围限定于特定媒体库时的解析后媒体库名称",
  "settings.refCtxMediaType":
    "正在评估的媒体面向，通常为 movie、series 或 anime",
  "settings.refCtxCategory": "用于评分与规则评估的分类提示",
  "settings.refCtxOriginalLanguage": "规范化的原始作品语言（若中继数据有提供）",
  "settings.refCtxOriginalCountry": "规范化的原始作品国家（若中继数据有提供）",
  "settings.refCtxInferredOriginalAudioLanguage":
    "为未标记发布版本推断的规范化原始音讯语言",
  "settings.refCtxTags":
    "作品上的用户自订标签（小写），来自管理员在“设置”中维护的标签注册表；排除保留的 scryer: 设置项目",
  "settings.refCtxHasExisting":
    "已有文件占用此槽位时为 true。仅在下载后的导入检查时设置；为索引器结果评分时一律为 false",
  "settings.refCtxExistingScore":
    "槽位中现有文件的完整评分（包含规则）。仅在下载后的导入检查时设置；其他情况为 null",
  "settings.refCtxSearchMode":
    "评分的使用场合：canonical（搜索、抓取与媒体库评分）或 post_download（对已下载文件的导入检查）",
  "settings.refCtxRuntimeMin":
    "受评内容的播放长度（分钟）；多集或整季版本会将各集加总",
  "settings.refCtxIsAnime": "作品分类为动漫时为 true",
  "settings.refCtxIsFiller": "单集标记为过场/动画原创时为 true",
  "settings.refSectionBuiltinScore": "— 内建评分引擎结果",
  "settings.refBuiltinTotal":
    "来自内建评分引擎的总分。存在基准规则（baseline）时，后续规则在此看到的是基准小计，而基准规则本身看到的是 0",
  "settings.refBuiltinBlocked": "内建规则封锁此发布版本时为 true",
  "settings.refBuiltinCodes":
    "已套用的评分代码列表（例如 quality_resolution_1080p）。存在基准规则（baseline）时，也包含其代码",
  "settings.refSectionFile":
    "— 已分析的文件中继数据（为索引器结果评分时为 null）",
  "settings.refFileVideoCodec": "通过媒体分析验证的视频编解码器",
  "settings.refFileVideoWidth": "以像素为单位的已验证视频宽度",
  "settings.refFileVideoHeight": "以像素为单位的已验证视频高度",
  "settings.refFileVideoBitrateKbps": "以 kbps 为单位的已验证视频位速率",
  "settings.refFileVideoBitDepth": "已验证的视频位深度",
  "settings.refFileVideoHdrFormat":
    "已验证的 HDR 格式，例如 Dolby Vision、HDR10、HDR10+ 或 HLG",
  "settings.refFileDoviProfile": "杜比视界 Profile 配置文件编号（若存在）",
  "settings.refFileDoviBlCompatId": "杜比视界基础层相容性 ID（若存在）",
  "settings.refFileVideoFrameRate": "来自媒体分析的已验证帧率字符串",
  "settings.refFileVideoProfile":
    "已验证的编解码器规格设置（例如 Main 10 或 High）",
  "settings.refFileAudioCodec": "主要已验证音讯编解码器",
  "settings.refFileAudioProfile":
    "主要已验证音讯规格或延伸标签，例如 LC、Dolby TrueHD + Dolby Atmos 或 DTS-HD MA + DTS:X IMAX",
  "settings.refFileAudioChannels": "主要已验证声道数",
  "settings.refFileAudioBitrateKbps": "以 kbps 为单位的已验证音讯位速率",
  "settings.refFileAudioLanguages": "来自实际文件检测到的所有音讯语言",
  "settings.refFileAudioStreams":
    "个别音讯串流详细信息；请参阅下方的 input.file.audio_streams[]",
  "settings.refFileSubtitleLanguages": "来自实际文件检测到的所有字幕语言",
  "settings.refFileSubtitleCodecs": "来自实际文件检测到的所有字幕编解码器",
  "settings.refFileSubtitleStreams":
    "个别字幕串流详细信息；请参阅下方的 input.file.subtitle_streams[]",
  "settings.refFileHasMultiAudio": "实际文件中存在多个音轨串流时为 true",
  "settings.refFileDurationSeconds": "以秒为单位的已验证播放时间",
  "settings.refFileNumChapters": "容器提供章节时的已验证章节数",
  "settings.refFileContainerFormat": "已验证的容器格式，例如 matroska 或 mp4",
  "settings.refSectionAudioStreams": "— 巢状音讯串流项目",
  "settings.refAudioStreamCodec": "个别串流的音讯编解码器",
  "settings.refAudioStreamProfile": "个别串流的已验证音讯规格或延伸标签",
  "settings.refAudioStreamChannels": "个别串流的声道数",
  "settings.refAudioStreamLanguage": "个别串流的语言代码",
  "settings.refAudioStreamName": "个别音讯轨道标题（若可用）",
  "settings.refAudioStreamBitrateKbps": "以 kbps 为单位的个别串流位速率",
  "settings.refSectionSubtitleStreams": "— 巢状字幕串流项目",
  "settings.refSubtitleStreamCodec": "个别串流的字幕编解码器",
  "settings.refSubtitleStreamLanguage": "个别串流的语言代码",
  "settings.refSubtitleStreamName": "个别字幕轨道标题（若可用）",
  "settings.refSubtitleStreamForced": "字幕串流标记为强制 (Forced) 时为 true",
  "settings.refSubtitleStreamDefault": "字幕串流标记为默认 (Default) 时为 true",
  "settings.refSectionBuiltins": "自订 Scryer 函数",
  "settings.refBuiltinsIntro":
    "除了核心 Rego 内建函数、regex 与 time 之外，您的 Rego 规则亦可使用这些辅助函数。其他 OPA 内建函数群组，例如 encoding、glob、semver、net 与 http，则无法使用。",
  "label.ready": "就绪",
  "label.moreInfo": "更多信息",
  "label.search": "搜索",
  "label.autoSearch": "自动搜索",
  "label.interactiveSearch": "手动搜索",
  "label.interactive": "手动",
  "label.searching": "搜索中",
  "help.autoSearchTooltip": "自动搜索并将此项目的最新匹配版本加入队列。",
  "help.interactiveSearchTooltip":
    "立即搜索此项目并打开版本选择器来选择要加入队列的内容。",
  "series.searchSeason": "搜索季度合集",
  "help.seasonSearchTooltip": "在索引器中搜索此季度的合集版本。",
  "series.interactiveSearchSeason": "搜索本季",
  "help.seasonInteractiveSearchTooltip":
    "立即搜索整季，并选择要加入队列的发布。",
  "label.refresh": "刷新",
  "label.loadMore": "加载更多",
  "label.refreshing": "刷新中…",
  "label.retry": "重试",
  "label.save": "保存",
  "label.saving": "保存中…",
  "label.loading": "加载中…",
  "label.moveUp": "上移",
  "label.moveDown": "下移",
  "label.update": "更新",
  "label.name": "名称",
  "label.load": "加载",
  "label.edit": "编辑",
  "label.delete": "删除",
  "label.account": "账号",
  "label.actions": "操作",
  "label.advanced": "进阶",
  "label.custom": "自订",
  "label.create": "创建",
  "label.cancel": "取消",
  "folderBrowser.selectPath": "选择路径",
  "folderBrowser.go": "前往",
  "folderBrowser.descriptionFileOrFolder":
    "浏览 Scryer 主机上的路径并选择文件或文件夹。",
  "folderBrowser.descriptionFile": "浏览 Scryer 主机上的路径并选择文件。",
  "folderBrowser.descriptionFolder": "浏览 Scryer 主机上的路径并选择文件夹。",
  "folderBrowser.loading": "正在加载文件夹",
  "folderBrowser.emptyFilesAndFolders": "没有文件或子目录",
  "folderBrowser.emptyFolders": "没有子目录",
  "folderBrowser.error": "无法浏览该路径。",
  "folderBrowser.browseRoot": "浏览 /",
  "folderBrowser.selectFolder": "选择文件夹",
  "folderBrowser.newFolder": "新建文件夹",
  "folderBrowser.newFolderName": "文件夹名称",
  "folderBrowser.create": "创建",
  "folderBrowser.newFolderFailed": "无法创建文件夹。",
  "label.discard": "放弃变更",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED": "请输入文件夹名称。",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "该名称为保留名称，不能用作文件夹名称。",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    '文件夹名称不能包含 / \\ : * ? " < > | 或控制字符。',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT": "文件夹名称不能以点结尾。",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "文件夹名称不能以点开头，否则文件夹会被隐藏。",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG": "该名称对此驱动器来说太长。",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "此驱动器不接受该名称，请换一个更简单的名称。",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE": "请选择绝对文件夹路径。",
  "error.reason.FOLDER_CREATE_PARENT_MISSING": "当前文件夹已不存在或无法访问。",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "当前路径是文件，而不是文件夹。",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "此处已有同名的文件或文件夹。有些驱动器不区分大小写。",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "Scryer 无权在此创建文件夹。请检查运行 Scryer 的用户（Docker 中的 PUID 和 PGID）对该文件夹的权限。",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "此驱动器为只读。如果 Scryer 在 Docker 中运行，请检查卷是否以只读方式（:ro）挂载。",
  "error.reason.FOLDER_CREATE_DISK_FULL": "驱动器已满，或存储配额已用完。",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "此文件夹中的子文件夹数量已达到驱动器允许的上限。",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED": "此位置不支持创建文件夹。",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "驱动器或网络共享没有响应。请检查它是否已连接并挂载。",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer 无法创建文件夹。详细信息请查看服务器日志。",
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK": "目录筛选项目不能是空白。",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "请选择 0 到 10 之间的最低评分。",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID": "请选择有效的目录标签。",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID": "最小年份不能大于最大年份。",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED": "请输入设置键。",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID": "请输入有效的有限数字。",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS": "请恰好提供一个设置值。",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE": "设置值超出允许范围。",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED": "请选择要执行的自订工作。",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "自订工作标识符只能搭配自订工作使用。",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "请选择支持的媒体类型。",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK": "探索筛选项目不能是空白。",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "请选择有效的每区段结果数量。",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK": "请选择要开启的探索区段。",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "请选择 0 到 10 之间的最低评分。",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "请选择支持的探索页面。",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "最小年份不能大于最大年份。",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND": "找不到下载客户端。",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "所选的下载客户端使用不同的提供方类型。",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID": "下载标识符无效。",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "请选择支持的作品纪录事件类型。",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "每个请求都必须有唯一的幂等键。",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED": "需要幂等键。",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "所选媒体库的媒体类型不同。",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "每个来源根目录只能对应一次。",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "此对应的媒体类型不相容。",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "继续前请对应每个来源根目录。",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED": "请连接来源或添加对应。",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "请重新连接以探索来源根目录后再进行对应。",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "来源对应需要来源键与类型。",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "此对应与已连接的来源不符。",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "此对应参照了未选择的来源。",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "请选择一个 Prowlarr 来源。",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "请选择属于所选媒体库的根目录。",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "请等待来源探索完成后再继续。",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "请至少连接一个 Arr 或 Prowlarr 来源。",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED": "请输入 Arr 实例的基础 URL。",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "请选择 1 到 100 个索引器错误。",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "请以互动式会话登录以继续。",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "请为剧集或动漫列表选择一种集数原则。",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "请选择有效的标准排除项目。",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "请选择要排除的列表。",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED": "请为此列表筛选选择媒体类型。",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED": "请选择支持的原始语言。",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC": "这里只能追踪公开列表。",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "请减少最低评分筛选的数量。",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "请在来源的评分范围内选择最低评分。",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "请为评分筛选选择评分制。",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "请选择支持的评分来源。",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED": "请输入评分筛选的值。",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "请选择目的地路径或根目录，不能两者都选。",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "请选择作品或媒体库根目录其中之一。",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "请为此登录方式选择一致的 MFA 要求。",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "请为 Jellyfin 登录选择 MFA 要求。",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND": "找不到生命周期规则。",
  "error.reason.INTERFACE_METADATA_DATE_INVALID": "请输入有效的中继数据日期。",
  "error.reason.INTERFACE_METADATA_ID_INVALID": "请输入有效的中继数据标识符。",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND": "找不到通知管道。",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "请选择支持的 Proxy 协议。",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "请选择支持的 Proxy 提供方。",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID": "请求超时必须为正数。",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "请输入质量配置文件标识符。",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "请输入质量配置文件名称。",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "套件的最少缺少集数请输入至少 1。",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "多季套件请输入 0 到 100 的百分比。",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "请至少添加一个质量等级。",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "请输入有效的质量配置文件值。",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "发布额外数据必须是 JSON 对象。",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "请同时选择季与集。",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "剧集电影搜索不能包含季或集。",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "此搜索需要作品，而非自由文字。请改用互动式搜索执行自由文字搜索。",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "请选择要搜索发布的作品。",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "请选择租约期限或无限期租约，不能两者都选。",
  "error.reason.INTERFACE_RESERVED_TAG": "请使用作品选项变更保留标签。",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED": "还原只能在设置完成前使用。",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE": "此安装无法使用还原。",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "继续前请再次检查还原套件。",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID": "上传的还原套件无效。",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "找不到还原上传。请再次检查套件。",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED": "请选择根目录。",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "请为集或季的排除项目选择对象。",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "请选择已保存的规则或未保存的比对器，不能两者都选。",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "请选择已保存的规则，或提供含动作的草稿。",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "请选择作品或媒体库，不能两者都选。",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED": "请选择要预览的作品或媒体库。",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "请输入规则源代码以预览此比对器。",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "选择对象时请选择作品，且不要选择媒体库。",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "请确认执行内嵌的 Shell 脚本。",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND": "找不到脚本。",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE": "脚本路径必须是绝对路径。",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED": "请输入脚本文件路径。",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "请完成此计划所需的字段。",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "若要使用不同的触发条件，请创建新的脚本。",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID": "请选择支持的后处理脚本类型。",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "删除字幕文件前请先预览并确认。",
  "error.reason.INTERFACE_TAG_NOT_FOUND": "找不到作品标签。",
  "error.reason.INTERFACE_TIMESTAMP_INVALID": "请输入有效的时间戳记。",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE": "此安装不符合要求的升级资格。",
  "error.libraryScanAlreadyRunning": "媒体库扫描已在执行中。",
  "error.externalImportSessionGone": "此导入会话已过期。请重新连接以继续。",
  "error.tagAlreadyExists": "已有同名的标签。",
  "error.ruleTargetsPerson": "在规则中使用请求者字段需要权限管理权限。",
  "error.rulePackUpToDate": "此规则包已是最新版本。",
  "error.lifecycleArmCountMismatch":
    "候选项目数量已变更。请再次检查并确认当前的数量。",
  "error.mfaStepUpRequired": "设置验证已过期。请输入验证器代码以继续。",
  "error.reauthenticationRequired": "请验证您的身分以继续。",
  "error.rateLimited": "请求过多。请稍后再试。",
  "error.authenticationRequired": "请登录以继续。",
  "error.internal": "内部服务器错误",
  "error.internalReference": "内部服务器错误。参考 ID：{{id}}",
  "error.disconnected": "已中断连接",
  "label.clear": "清除",
  "label.add": "添加",
  "label.remove": "移除",
  "label.yes": "是",
  "label.no": "否",
  "label.filter": "过滤",
  "label.filterOptions": "筛选选项",
  "label.noMatchingOptions": "无相符选项",
  "label.filters": "过滤器",
  "label.enabled": "已启用",
  "label.disabled": "已禁用",
  "label.createEnabled": "创建并启用",
  "label.createDisabled": "创建但禁用",
  "unit.seconds": "秒",
  "unit.hours": "小时",
  "unit.days": "天",
  "label.enable": "启用",
  "label.disable": "禁用",
  "label.version": "版本",
  "label.type": "类型",
  "label.title": "标题",
  "label.status": "状态",
  "label.duration": "时长",
  "label.output": "输出",
  "label.testConnection": "测试连接",
  "external.openOn": "在 {{site}} 打开",
  "label.unknown": "未知",
  "label.multiEpisodePack": "多集集成包",
  "label.multiEpisodePackHint": "此版本涵盖的内容超过您搜索的单集。",
  "label.unchanged": "未变更",
  "label.deleting": "删除中…",
  "label.default": "默认",
  "label.language": "语言",
  "label.movies": "电影",
  "label.series": "剧集",
  "label.anime": "动画",
  "label.unknownType": "未知类型",
  "label.yearUnknown": "年份未知",
  "label.noArt": "无封面",
  "label.none": "无",
  "color.magenta": "洋红色",
  "color.crab": "蟹红",
  "nav.dashboard": "仪表板",
  "nav.movies": "电影",
  "nav.series": "剧集",
  "nav.anime": "动漫",
  "nav.discovery": "探索",
  "nav.activity": "活动",
  "nav.calendar": "日历",
  "nav.settings": "设置",
  "nav.library": "媒体库",
  "nav.catalog": "目录",
  "nav.import": "导入",
  "nav.requests": "请求",
  "requests.empty": "此筛选条件下没有待处理的请求。",
  "requests.emptyMine": "此筛选条件下没有您的请求。",
  "requests.requesterPreflightDeny": "此请求将被拒绝。",
  "requests.requesterEmpty": "你还没有请求任何内容。找到想看的内容并提交请求。",
  "requests.mode.admin": "队列",
  "requests.mode.mine": "我的请求",
  "requests.approve": "批准",
  "requests.approveTitle": "批准请求",
  "requests.approvedQualityProfile": "已批准的质量配置文件",
  "requests.approvedMonitorType": "已批准的监控设置",
  "requests.dismiss": "关闭",
  "requests.reopen": "重新开启",
  "requests.requesterFilter.label": "请求者",
  "requests.requesterFilter.all": "所有请求者",
  "status.requestReopened": "已重新开启 {{name}} 的请求。",
  "requests.modify": "修改",
  "requests.modifyTitle": "修改请求",
  "requests.saveChanges": "保存变更",
  "requests.cancelRequest": "取消请求",
  "requests.cancelRequestConfirm":
    "你对 {{name}} 的请求将被撤回。你可以稍后再次请求。",
  "requests.keepRequest": "保留请求",
  "requests.requesters": "请求者",
  "requests.requestedQualityProfile": "请求的质量配置文件",
  "nav.logs": "日志",
  "nav.serviceLogs": "服务日志",
  "nav.auditLogs": "审计日志",
  "nav.users": "用户",
  "nav.securityAccess": "安全与访问",
  "nav.mobileTitle": "Scryer 导航",
  "nav.mobileDescription": "Scryer 主导航",
  "nav.mobileTrigger": "打开导航",
  "nav.group.overview": "概览",
  "nav.group.catalogs": "目录",
  "nav.group.discover": "探索",
  "discovery.requesterEmpty":
    "这里还没有可浏览的内容。搜索想看的内容并提交请求。",
  "nav.group.requests": "请求",
  "nav.group.automation": "自动化",
  "nav.group.integrations": "集成",
  "nav.group.system": "系统",
  "nav.group.more": "更多",
  "dashboard.commandDescription": "运行概览",
  "dashboard.greetingMorning": "早上好，{{name}}",
  "dashboard.greetingAfternoon": "下午好，{{name}}",
  "dashboard.greetingEvening": "晚上好，{{name}}",
  "dashboard.attentionCount": "{{count}} 项需要处理",
  "dashboard.attentionCountOne": "1 项需要处理",
  "dashboard.allClear": "一切运行正常。",
  "dashboard.sourceRequests": "请求",
  "dashboard.sourceImports": "导入",
  "dashboard.sourcePlugins": "插件",
  "dashboard.sourceIndexers": "索引器",
  "dashboard.pluginUpdateCount": "{{count}} 个插件更新",
  "dashboard.pluginUpdateCountOne": "1 个插件更新",
  "dashboard.pluginBreaking": "不兼容",
  "dashboard.pluginUpdateAll": "全部更新",
  "dashboard.pluginManage": "管理",
  "dashboard.statLibrary": "媒体库",
  "dashboard.statWindow": "24 小时",
  "dashboard.metricMovies": "电影",
  "dashboard.metricSeries": "剧集",
  "dashboard.metricAnime": "动画",
  "dashboard.metricQueued": "已排队",
  "dashboard.metricUpgrades": "升级",
  "dashboard.metricImported": "已导入",
  "dashboard.metricFailed": "失败",
  "dashboard.deltaHint": "与前 24 小时相比的变化",
  "dashboard.manualImports": "手动导入",
  "dashboard.recentlyImported": "最近导入",
  "dashboard.storage": "存储",
  "dashboard.activeQueue": "活动队列",
  "dashboard.viewAll": "全部",
  "dashboard.approveRequest": "批准 {{name}}",
  "dashboard.dismissRequest": "忽略 {{name}}",
  "dashboard.upgradeBadge": "升级",
  "dashboard.newImportBadge": "新导入",
  "dashboard.emptyRequests": "没有待处理的请求。",
  "dashboard.emptyImports": "没有需要处理的导入。",
  "dashboard.emptyImported": "尚未导入任何内容。",
  "dashboard.emptyIndexers": "尚未配置索引器。",
  "dashboard.emptyClients": "尚未配置下载客户端。",
  "dashboard.emptyStorage": "尚未配置根目录。",
  "dashboard.emptyQueue": "当前没有下载任务。",
  "dashboard.columnIndexer": "索引器",
  "dashboard.columnSearch": "搜索",
  "dashboard.columnGrab": "抓取",
  "dashboard.columnFail": "失败",
  "dashboard.columnQuota": "配额",
  "dashboard.columnStatus": "状态",
  "dashboard.columnClient": "客户端",
  "dashboard.columnActive": "活动",
  "dashboard.columnQueue": "队列",
  "dashboard.healthCount": "{{healthy}}/{{total}} 正常",
  "dashboard.erroringCount": "{{count}} 个异常",
  "dashboard.erroringCountOne": "1 个异常",
  "dashboard.downCount": "{{count}} 个离线",
  "dashboard.downCountOne": "1 个离线",
  "dashboard.unmetered": "无配额限制",
  "dashboard.statusOk": "正常",
  "dashboard.statusError": "错误",
  "dashboard.rootCount": "{{count}} 个根目录",
  "dashboard.rootCountOne": "1 个根目录",
  "dashboard.storageFree": "剩余 {{size}}",
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop 对此文件夹报告的是 Mac 主磁盘的数据，实际可用空间可能不同。",
  "dashboard.storageUnavailable": "无法获取使用量",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.storageLibrarySize": "此媒体库占 {{size}}",
  "dashboard.storageRootSize": "此处 {{size}}",
  "dashboard.storageRingHint":
    "此文件夹占磁盘的 {{folder}}%，磁盘已用 {{disk}}%。",
  "dashboard.tagLow": "偏低",
  "dashboard.tagCrit": "紧急",
  "dashboard.queueCount": "{{count}} 个进行中",
  "dashboard.queueCountOne": "1 个进行中",
  "dashboard.columnType": "类型",
  "dashboard.requestedBy": "由 {{names}} 请求",
  "dashboard.panel.stats": "概览",
  "dashboard.panel.statsDescription":
    "媒体库大小，以及过去 24 小时的抓取与导入。",
  "dashboard.panel.requestsDescription": "等待批准的请求，最旧的在前。",
  "dashboard.panel.manualImportsDescription": "无法自行导入的下载。",
  "dashboard.panel.recentlyImportedDescription": "最近加入媒体库的作品与集数。",
  "dashboard.panel.indexersDescription":
    "索引器健康状态、搜索、抓取与 API 配额。",
  "dashboard.panel.downloadClientsDescription":
    "下载客户端健康状态与即时活动。",
  "dashboard.panel.storageDescription": "每个根目录已使用的空间。",
  "dashboard.panel.activeQueueDescription": "当前正在下载的内容与剩余时间。",
  "dashboard.recycleBin": "待删除",
  "dashboard.panel.recycleBinDescription":
    "将在未来 72 小时内永久删除的回收站文件，包括已逾期的项目。",
  "dashboard.recycleBinEmpty": "未来 72 小时内没有回收站项目要删除。",
  "dashboard.recycleBinWindow": "未来 72 小时",
  "dashboard.recycleBinDueNow": "现在到期",
  "dashboard.recycleBinDueIn": "{{hours}} 小时后",
  "dashboard.panel.transcodingDescription":
    "正在转码的文件、等待或失败的数量，以及在线的工作节点数量。",
  "dashboard.transcodingEmpty": "没有正在转码或等待的内容。",
  "dashboard.transcodingOff": "转码已关闭。",
  "dashboard.transcodingWorkers": "在线工作节点：{{online}} / {{total}}",
  "dashboard.moreRows": "还有 {{count}} 项",
  "dashboard.discReading": "光盘读取",
  "dashboard.panel.discReadingDescription":
    "正在读取和导入的光盘、需要你处理的光盘，以及等待检查的光盘。",
  "dashboard.discReadingEmpty": "没有正在读取或导入的光盘。",
  "dashboard.discReadingMore": "更多导入列在“光盘”中。",
  "dashboard.discReadingStart": "开始导入",
  "dashboard.discReadingInsert": "请放回光盘",
  "dashboard.lifecycleUpcoming": "即将执行的生命周期动作",
  "dashboard.panel.lifecycleUpcomingDescription":
    "已启用的生命周期规则即将执行的动作，最近的在前。可多次添加以追踪不同的动作。",
  "dashboard.lifecycleUpcomingEmpty":
    "没有已启用的生命周期规则有即将执行的动作。",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "没有已启用的生命周期规则即将执行这些动作。",
  "dashboard.lifecycleUpcomingOff":
    "此实例已关闭生命周期规则，因此没有即将执行的动作。",
  "dashboard.lifecycleUpcomingPaused": "动作已暂停",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "选择此面板追踪哪些动作以及其名称。",
  "dashboard.lifecycleUpcomingName": "面板名称",
  "dashboard.lifecycleUpcomingAllActions": "所有动作",
  "dashboard.layout.edit": "编辑仪表板",
  "dashboard.layout.editing": "正在编辑仪表板",
  "dashboard.layout.editHint": "拖曳面板以移动，拖曳边缘或角落以调整大小。",
  "dashboard.layout.editHintStacked": "拖曳面板以重新排序。",
  "dashboard.layout.panels": "面板",
  "dashboard.layout.reset": "重设为默认值",
  "dashboard.layout.resetConfirmTitle": "要重设仪表板吗？",
  "dashboard.layout.resetConfirmDescription":
    "所有屏幕尺寸都会回到默认配置。您已保存的排列会被移除。",
  "dashboard.layout.unsavedTitle": "仪表板变更尚未保存",
  "dashboard.layout.unsavedDescription":
    "您重新排列了仪表板但尚未保存。要离开并舍弃这些变更吗？",
  "dashboard.layout.trayTitle": "仪表板面板",
  "dashboard.layout.trayDescription": "将面板拖曳到仪表板上，或加到最后。",
  "dashboard.layout.placed": "已在仪表板上",
  "dashboard.layout.addPanel": "添加 {{name}}",
  "dashboard.layout.dragPanel": "将 {{name}} 拖曳到仪表板上",
  "dashboard.layout.movePanel": "移动 {{name}}",
  "dashboard.layout.removePanel": "移除 {{name}}",
  "dashboard.layout.configurePanel": "设置 {{name}}",
  "dashboard.layout.applyPanelSettings": "套用",
  "dashboard.layout.empty": "仪表板上没有面板。开启“面板”以添加。",
  "dashboard.layout.saved": "已保存仪表板配置。",
  "dashboard.layout.saveFailed": "无法保存仪表板配置。",
  "dashboard.layout.resetDone": "仪表板已重设为默认配置。",
  "dashboard.layout.resetFailed": "无法重设仪表板配置。",
  "dashboard.layout.refusal.columnsOutOfRange":
    "此配置使用了服务器不接受的栏数。",
  "dashboard.layout.refusal.tooManyPanels":
    "此配置的面板数超过服务器允许的上限。",
  "dashboard.layout.refusal.panelIdInvalid":
    "此配置指定了服务器无法辨识的面板。",
  "dashboard.layout.refusal.panelIdDuplicate": "此配置将同一个面板放置了两次。",
  "dashboard.layout.refusal.outsideGrid": "此配置中有面板位于格线之外。",
  "dashboard.layout.refusal.sizeInvalid": "此配置中有面板没有宽度或高度。",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "此配置中有面板的设置无法由服务器保存。",
  "discovery.failedToLoad": "加载探索失败",
  "discovery.featured": "精选",
  "discovery.add": "添加",
  "discovery.request": "请求",
  "discovery.requested": "已请求",
  "discovery.openFilters": "开启筛选",
  "discovery.closeFilters": "关闭筛选",
  "discovery.filters": "筛选条件",
  "discovery.contentType": "内容类型",
  "discovery.type.movies": "电影",
  "discovery.type.series": "剧集",
  "discovery.type.anime": "动画",
  "discovery.genres": "类型",
  "discovery.selectGenres": "选择类型…",
  "discovery.tags": "标签",
  "discovery.selectTags": "选择标签…",
  "discovery.emptyTitle": "尚无探索项目",
  "discovery.emptyDescription": "同步取得数据后，探索摘要将显示于此。",
  "discovery.clearAll": "全部清除",
  "discovery.releaseYear": "发布年份",
  "discovery.studio": "制片商",
  "discovery.section.newOnStreaming": "串流新上架",
  "discovery.section.newOnPhysical": "蓝光新发布",
  "discovery.section.streamingFavorites": "串流最爱",
  "discovery.section.rightNow": "当前热门",
  "discovery.section.fromYourTaste": "依您的喜好推荐",
  "settings.profile": "配置",
  "settings.general": "通用",
  "settings.backups": "备份",
  "settings.enableFormLogin": "启用登录",
  "settings.securityLoginSettings": "登录设置",
  "settings.securityPasswordMinLength": "密码长度下限",
  "settings.securitySessionDuration": "登录有效期限",
  "settings.securitySessionDurationInvalid":
    "登录有效期限必须是 1 到 365 天之间的整数。",
  "settings.securityPasswordMinLengthInvalid":
    "密码长度下限必须至少为 {{min}}。",
  "settings.openMediaServers": "开启媒体服务器",
  "settings.securitySkipLocalIps": "本地 IP 跳过登录",
  "settings.securitySkipLocalIpsHelp":
    "启用时，来自 10.0.0.0/8、172.16.0.0/12 或 192.168.0.0/16 的呼叫者无需登录即可访问 Scryer。",
  "settings.securityMcpEnabled": "允许 MCP 服务器",
  "settings.securityMcpEnabledHelp":
    "让程序设计代理程序通过 /mcp 以 API 密钥经由 MCP 使用 Scryer 的技能。关闭时，所有 MCP 请求都会被拒绝；API 密钥仍可用于 GraphQL API。",
  "settings.securityMcpEnvOverride":
    "已设置 SCRYER_MCP_ENABLED，由它决定 MCP 服务器是否回应。移除该变量后才会套用已保存的选择。",
  "settings.securityLocalTrust": "本地网络信任",
  "settings.securityLocalTrustHelp":
    "开放管理模式与“本地 IP 跳过登录”会依请求的来源地址信任请求。这些设置可缩小该信任范围。",
  "settings.securityLocalTrustProxyWarning":
    "位于未转送客户端地址的反向 Proxy 后方时并不安全。此时每个请求都会来自 Proxy 的本地地址并跳过登录。",
  "settings.securityAuthlessProxyWarning":
    "不登录时，Scryer 会接受任何来自本地地址的呼叫者。位于未转送客户端地址的反向 Proxy 后方时，每位访客都会来自 Proxy 的本地地址并取得完整访问权。",
  "settings.securityRestrictLocalTrustToProxies":
    "只信任来自受信任 Proxy 的转送地址",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "开启时，列出的受信任 Proxy 只有在转送本地客户端地址时才视为本地，且不信任来自其他呼叫者的转送标头。直接连接的本地呼叫者仍视为本地。至少需要一个受信任的 Proxy。",
  "settings.securityLocalTrustAllowedHosts": "允许的主机名",
  "settings.securityLocalTrustAllowedHostsHelp":
    "依地址信任的请求必须指定 IP 地址、localhost、公开 URL 主机或这些主机名之一。这可阻挡 DNS 重新系结。每行一个名称；留空则关闭此检查。",
  "settings.securityMfaConfigStepUp": "设置变更需要 MFA 提权验证",
  "settings.securityMfaConfigStepUpHelp":
    "启用后，变更系统与面向设置时需要最近通过 MFA 验证。",
  "settings.securityMfaPasswordLogin": "密码登录需要 MFA",
  "settings.securityMfaPasswordLoginHelp":
    "启用后，使用 Scryer 用户名与密码登录时需要单次动态验证码。通行密钥登录不受影响。",
  "settings.securityTotpJellyfinLogin": "Jellyfin 登录需要 MFA",
  "settings.securityTotpJellyfinLoginHelp":
    "启用后，Jellyfin 密码穿透登录需要用户已注册的 Scryer 通行密钥或验证器要素。",
  "settings.securityTotpEmbyLoginHelp":
    "启用后，通过本地 Emby 账户或 Emby Connect 登录 Emby 时，需要用户已注册的 Scryer 通行密钥或验证器要素。",
  "settings.securitySavedPreference": "已保存的偏好设置",
  "settings.securityEffectiveMode": "实际执行模式",
  "settings.securityOverrideTitle": "部署覆写生效中",
  "settings.securityOverrideDescription":
    "环境设置当前正在覆写已保存的偏好设置。若要使用不同的执行模式，请变更部署设置并重新启动 Scryer。",
  "settings.securityOverrideReason": "覆写来源：{{override}}",
  "settings.securityModeEnabled": "已启用表单登录",
  "settings.securityModeDisabled": "开放管理模式",
  "settings.securityConfirmTitle": "要启用表单登录吗？",
  "settings.securityConfirmDescription":
    "在 Scryer 开始要求登录前，请输入您的密码。",
  "settings.securityConfirmPassword": "密码",
  "settings.securityConfirmAction": "启用",
  "settings.securitySetAdminPasswordTitle": "设置管理员密码",
  "settings.securitySetAdminPasswordDescription":
    "您的账号尚未设置密码。立即选择一组密码，Scryer 将会以此密码启用登录功能。",
  "settings.securitySetAdminPasswordAction": "设置密码并启用",
  "settings.securitySetAdminPasswordMinLength": "至少 {{count}} 个字符。",
  "settings.securityPasswordTooShort": "密码必须至少为 {{count}} 个字符。",
  "settings.securityDisableConfirmTitle": "要禁用表单登录吗？",
  "settings.securityDisableConfirmDescription":
    "重新加载后，Scryer 将回到开放管理模式。",
  "settings.securityDisableConfirmAction": "禁用",
  "settings.securityCredentialsInvalid": "密码无效。",
  "settings.securityCredentialsInsufficient": "该账号无法管理设置。",
  "settings.mfaStepUpTitle": "验证以开启设置",
  "settings.securityAccessControl": "访问控制",
  "profile.apiKeyMfaTitle": "验证以创建 API 密钥",
  "profile.apiKeyMfaDescription": "输入验证器或恢复码以继续创建您的 API 密钥。",
  "profile.apiKeyMfaCode": "验证器或恢复码",
  "settings.mfaStepUpDescription":
    "在检视或变更组态设置之前，请先输入验证器代码。",
  "settings.mfaStepUpSubmit": "继续",
  "settings.mfaStepUpVerifying": "正在验证…",
  "settings.mfaStepUpVerified": "已验证设置访问权限。",
  "settings.mfaStepUpFailed": "无法验证该代码。请重试。",
  "settings.mfaStepUpRequiredAgain":
    "您的设置验证已过期。请输入新的验证器代码以继续。",
  "settings.mfaStepUpPolicyLoadFailed": "无法加载设置验证状态",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "在检视或变更组态设置之前请重试。",
  "settings.mfaStepUpPolicyRetry": "重试",
  "settings.securityEnabledSuccess": "已启用表单登录。",
  "settings.securityDisabledSuccess":
    "已禁用表单登录。正在重新加载为开放管理模式…",
  "settings.securityPreferenceSaved": "已保存安全性偏好设置。",
  "settings.securityLoadFailed": "无法加载安全性设置。",
  "settings.securitySaveFailed": "无法保存安全性设置。",
  "settings.externalAuthLoginEnabled": "已启用登录",
  "settings.mediaServerLoginRequiresFormLogin":
    "启用媒体服务器登录之前，请先启用表单登录。",
  "settings.openSecuritySettings": "开启安全性设置",
  "settings.externalAuthLinkingEnabled": "已启用关联",
  "settings.externalAccountInvites": "外部账号邀请",
  "settings.externalAccountInviteRequired": "请选择一位用户与媒体服务器账号。",
  "settings.externalAccountInviteCreated": "已创建外部账号邀请。",
  "settings.externalAccountInviteFailed": "创建外部账号邀请失败。",
  "settings.mediaServerUser": "媒体服务器用户",
  "settings.mediaServerUserSearchPlaceholder": "搜索媒体服务器用户",
  "settings.mediaServerUserSearchFailed": "搜索媒体服务器用户失败。",
  "settings.mediaServerUserPickerEmpty": "找不到媒体服务器用户。",
  "settings.mediaServerUserPickerServerEmpty": "在此服务器上找不到用户。",
  "settings.previousExternalAccountInvites": "过往邀请",
  "settings.noExternalAccountInvites": "尚无外部账号邀请。",
  "settings.externalAccountInviteStatusDisabled": "已禁用",
  "settings.externalAccountInviteStatusLoggedIn": "已登录",
  "settings.externalAccountInviteStatusPending": "等待中",
  "settings.externalAccountInviteStatusActive": "使用中",
  "settings.externalAccountInviteProviderUser": "提供方用户",
  "settings.externalAccountInviteCreatedAt": "创建时间",
  "settings.externalAccountInviteLastLogin": "上次登录",
  "settings.provider": "提供方",
  "settings.createInvite": "创建邀请",
  "settings.users": "用户",
  "settings.indexers": "索引器",
  "settings.indexerSearch": "索引器搜索",
  "settings.indexerClients": "客户端管理",
  "indexerClients.endpoints": "端点",
  "indexerClients.existing": "索引器客户端",
  "indexerClients.none": "尚无索引器客户端。",
  "indexerClients.key": "密钥",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "要轮替 {{name}} 的密钥吗？",
  "indexerClients.revokeConfirmTitle": "要撤销 {{name}} 的密钥吗？",
  "indexerClients.mfaTitle": "验证以变更索引器客户端",
  "indexerClients.mfaDescription":
    "请输入验证器或恢复代码，以继续变更索引器客户端。",
  "indexerClients.secretOnce": "请立即保存此密钥。它不会再次显示。",
  "indexerClients.apiKey": "API 密钥",
  "indexerClients.keyActive": "密钥有效",
  "indexerClients.keyRevoked": "密钥已撤销",
  "indexerClients.lastUsed": "上次使用",
  "indexerClients.never": "从未",
  "indexerClients.outcome.caps": "已准备功能回应",
  "indexerClients.outcome.search": "已准备搜索回应",
  "indexerClients.outcome.partial": "已准备部分搜索回应",
  "indexerClients.outcome.artifact": "已取得下载",
  "indexerClients.outcome.refused": "请求被拒绝",
  "indexerClients.outcome.unavailable": "请求暂时无法使用",
  "indexerClients.outcome.failed": "请求失败",
  "indexerClients.outcome.unknown": "无法取得结果",
  "indexerClients.edit": "编辑客户端",
  "indexerClients.rotate": "轮替密钥",
  "indexerClients.revoke": "撤销密钥",
  "indexerClients.create": "创建客户端",
  "indexerClients.name": "客户端名称",
  "indexerClients.protocols": "允许的协议",
  "indexerClients.grants": "已授权的索引器",
  "indexerClients.allCategories": "允许此索引器上的所有分类",
  "indexerClients.grantAll": "授权所有索引器",
  "indexerClients.grantIndexer": "索引器",
  "indexerClients.granted": "已授权",
  "indexerClients.grantAllCategories": "所有分类",
  "indexerClients.enableRequiresKey": "启用此客户端前请先轮替密钥。",
  "indexerClients.error.enableRequiresKey":
    "此客户端的密钥已撤销。启用前请先轮替密钥。",
  "indexerClients.categories": "允许的分类",
  "indexerClients.noCategories":
    "未选择任何分类：此索引器不会向客户端返回任何结果。",
  "indexerClients.save": "保存客户端",
  "indexerClients.keyChangeWarning":
    "当前的密钥及其获取链接会立即失效。请以新密钥更新工具以恢复访问。",
  "indexerClients.error.session":
    "请以您的账号登录以管理索引器客户端。本地 IP 跳过登录不涵盖客户端密钥。",
  "indexerClients.error.permissions": "管理索引器客户端需要所有应用程序权限。",
  "indexerClients.error.key": "客户端密钥无效、已撤销或已禁用。",
  "indexerClients.error.unavailable": "无法使用索引器客户端管理。",
  "indexerClients.error.missing": "此客户端已不存在。请刷新客户端列表。",
  "indexerClients.error.changed":
    "此客户端已变更。请刷新客户端列表，并在保存前重新开启它。",
  "indexerClients.error.name":
    "请输入 1 到 120 字节、不含控制字符的客户端名称。",
  "indexerClients.error.grant":
    "请各选择一次现有的个别索引器，并设置有效的分类限制。",
  "indexerClients.error.revision": "此客户端的修订容量已用尽。",
  "settings.pluginBeta": "测试版",
  "settings.pluginDeprecated": "已弃用",
  "settings.pluginBlocked": "已封锁",
  "settings.pluginBlockedNotRunning": "未执行",
  "settings.pluginSource": "来源",
  "settings.pluginDocs": "说明文件",
  "settings.pluginInstallManually": "手动安装",
  "settings.pluginManualUploadTitle": "上传本地文件",
  "settings.pluginManualUploadHelp":
    "上传本地插件组建以进行快速迭代。Scryer 接受原始 .wasm 文件与 .wasm.zst 套件。",
  "settings.pluginManualUploadSelect": "选择插件文件",
  "settings.pluginManualUploadInstall": "审查并安装文件",
  "settings.pluginManualUploadNoFile": "未选择插件文件。",
  "settings.pluginManualUploadFormats": "接受的格式：.wasm 与 .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "手动插件上传必须为 .wasm 或 .wasm.zst 文件。",
  "settings.pluginManualUploadConfirmTitle": "安装本地插件文件？",
  "settings.pluginManualUploadConfirmDescription":
    "您即将在 Scryer 内部执行未经验证的本地插件代码。请仅安装您自行建置或明确信任的文件。",
  "settings.pluginManualUploadConfirmCheckbox":
    "我了解此插件将以其列表所宣告的权限执行自订代码。",
  "settings.pluginManualUploadConfirmAction": "安装本地插件",
  "settings.pluginManualUploadReplaceTitle": "取代已安装的插件？",
  "settings.pluginManualUploadReplaceAction": "取代插件",
  "settings.pluginManualRepoTitle": "从 GitHub 存放库安装",
  "settings.pluginManualRepoHelp":
    "直接从发布 Scryer 插件目录格式的 GitHub 插件存放库安装未验证的插件。",
  "settings.pluginManualRepoUrl": "GitHub 插件存放库",
  "settings.pluginInspectManual": "检查存放库",
  "settings.proxies": "代理",
  "settings.proxyUsername": "用户名",
  "settings.proxyPassword": "密码",
  "settings.proxyCredentialsStored": "已设置凭据",
  "settings.proxyCredentialUnchanged": "保持不变",
  "settings.proxyClearCredentials": "清除已保存的凭据",
  "settings.proxyCredentialsHelp":
    "凭据以加密方式保存，不会再次显示。如果代理不需要凭据，请将两项留空。",
  "settings.proxyCredentialsStoredHelp":
    "该代理已保存凭据。留空以保留，或输入新值以替换。",
  "settings.proxyRemoteDns": "在代理端解析 DNS",
  "settings.proxyRemoteDnsHelp":
    "在代理端解析 DNS 即 socks5h 行为：由代理解析目标主机名，而不是本机。",
  "settings.proxiesHelp":
    "代理会为分配给它的索引器和下载客户端转发流量。求解器负责应答浏览器挑战，标准代理是 HTTP 或 SOCKS 中转，隧道则自行建立传输通道。",
  "settings.proxyFamilySolver": "求解器",
  "settings.proxyFamilyStandard": "标准",
  "settings.proxyFamilyTunnel": "隧道",
  "settings.proxyFamilyOther": "其他",
  "settings.proxyHealth": "健康状态",
  "settings.proxyLastError": "最近错误",
  "settings.proxyHealthHealthy": "正常",
  "settings.proxyHealthUnhealthy": "异常",
  "settings.proxyEmpty": "尚未配置代理。",
  "settings.proxyTest": "测试",
  "settings.proxyTestTitle": "测试 {{name}}",
  "settings.proxyTestUrl": "测试 URL",
  "settings.proxyTestDescription":
    "通过已保存的 Proxy 抓取此 URL，并显示端点报告的公开 IP。",
  "settings.proxyTestSolverDescription":
    "要求求解器抓取此 URL 并显示其传出 IP。此操作仅检查抓取功能，不会验证挑战求解或 Scryer 其他流量所使用的路由。",
  "settings.proxyTestRunning": "正在测试对外连接…",
  "settings.proxyTestExitIp": "Proxy 出口 IP",
  "settings.proxyTestSolverIp": "求解器出口 IP",
  "settings.proxyTestNoIp": "回应中不包含可识别的 IP。",
  "settings.proxyTimeout": "超时",
  "settings.proxyCreateNew": "连接代理",
  "settings.proxyCreate": "创建代理",
  "settings.proxyUpdate": "更新代理",
  "settings.proxyDeleteConfirmDescription": "删除代理 {{name}}？",
  "settings.proxyValidation": "名称和基础 URL 为必填项。",
  "settings.proxyEndpoint": "端点",
  "settings.proxyEndpointHelp": "ssh://主机:端口。省略端口时使用 22。",
  "settings.proxyAssignment": "代理",
  "settings.proxyDirect": "直连（不使用代理）",
  "settings.proxyMissing": "代理缺失",
  "settings.proxyMissingHelp": "未找到已分配的代理。",
  "settings.proxyDisabledHelp": "已分配的代理已停用。",
  "settings.proxyDisabledSuffix": "（已停用）",
  "settings.proxyClearPassword": "清除已保存的密码",
  "settings.proxyTunnelAuthHelp":
    "SSH 需要用户名和 Ed25519 或 ML-DSA 私钥，不支持密码认证。",
  "settings.proxyPrivateKey": "私钥",
  "settings.proxyPrivateKeyHelp":
    "支持 Ed25519 和 ML-DSA (ssh-mldsa44-ed25519) 私钥；请使用 `ssh-keygen -t mldsa44-ed25519`（OpenSSH 10.6 或更高版本）或 `ssh-keygen -t ed25519` 生成，并粘贴 OpenSSH 格式的私钥。",
  "settings.proxyPrivateKeyStored": "已设置私钥",
  "settings.proxyPrivateKeyUnchanged": "已保存私钥。粘贴新的私钥即可替换。",
  "settings.proxyClearPrivateKey": "清除已保存的私钥",
  "settings.proxyPrivateKeyPassphrase": "私钥口令",
  "settings.proxyPrivateKeyPassphraseHelp": "仅当私钥受口令保护时才需要填写。",
  "settings.proxyHostKey": "主机密钥",
  "settings.proxyHostKeyPinnedAt": "固定于 {{time}}。",
  "settings.proxyHostKeyUnpinned":
    "尚未固定。首次连接成功时会固定服务器的主机密钥。",
  "settings.proxyHostKeyReset": "重置主机密钥",
  "settings.proxyHostKeyResetDescription":
    "忘记已固定的主机密钥。下次连接会直接信任并固定服务器提供的密钥，因此只有在确认服务器密钥确实更换时才执行。",
  "settings.proxyValidationTunnelUsername": "隧道需要用户名。",
  "settings.proxyValidationTunnelAuth": "SSH 隧道需要 Ed25519 或 ML-DSA 私钥。",
  "settings.downloadClientProxyHelp":
    "可以分配任意类型的代理。原生客户端的请求并非由插件发出，因此挑战求解器对其无效。",
  "status.proxyCreated": "已创建代理。",
  "status.proxyUpdated": "已更新代理。",
  "status.proxyDeleted": "已删除代理 {{name}}。",
  "status.proxyTestPassed": "代理测试通过。",
  "status.proxyTestFailed": "代理测试失败。",
  "status.editingProxy": "正在编辑代理 {{name}}。",
  "status.proxyHostKeyReset":
    "已重置 {{name}} 的主机密钥。下次连接会重新固定。",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://主机:端口。省略端口时使用 51820。",
  "settings.proxyPrivateKeyHelpWireguard":
    "WireGuard 密钥是 32 字节的 base64，与 `wg genkey` 输出的完全一致（44 个字符，以 `=` 结尾）",
  "settings.proxyPeerPublicKey": "对端公钥",
  "settings.proxyPeerPublicKeyHelp":
    "服务器 `[Peer]` 段中的 `PublicKey` 行。公钥本就是公开的，因此完整显示。",
  "settings.proxyPresharedKey": "预共享密钥",
  "settings.proxyPresharedKeyHelp":
    "可选。服务器使用预共享密钥时，填入 `PresharedKey` 行。",
  "settings.proxyPresharedKeyStored": "已设置预共享密钥",
  "settings.proxyPresharedKeyUnchanged":
    "已保存预共享密钥。粘贴新的密钥可替换它。",
  "settings.proxyClearPresharedKey": "清除已保存的预共享密钥",
  "settings.proxyTunnelAddresses": "地址",
  "settings.proxyTunnelAddressesHelp":
    "`[Interface]` 段中的 `Address` 行，例如 10.6.0.2/32。每行一个，或用逗号分隔。",
  "settings.proxyTunnelDnsServers": "DNS 服务器",
  "settings.proxyTunnelDnsServersHelp":
    "通过隧道访问的可选解析器，每行一个或用逗号分隔。不填时只能用 IP 地址访问目标。",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "可选，取值在 {{min}} 到 {{max}} 之间。留空则使用默认值 {{default}}。",
  "settings.proxyTunnelKeepalive": "保活间隔",
  "settings.proxyTunnelKeepaliveHelp":
    "可选，单位为秒。留空则使用默认值 {{default}}，填 0 可关闭保活。",
  "settings.proxyTunnelPublicKey": "此隧道的公钥",
  "settings.proxyTunnelPublicKeyHelp":
    "把这一行粘贴到服务器 `[Peer]` 段的 `PublicKey` 中。",
  "settings.proxyTunnelPublicKeyPending": "保存私钥后生成。",
  "settings.proxyTunnelPublicKeyCopy": "复制",
  "settings.proxyImportConfig": "导入 WireGuard 配置",
  "settings.proxyImportConfigHelp":
    "粘贴 VPN 提供商给你的整份配置，或选择 .conf 文件，下面的字段会据此填充。每个字段同样接受单独粘贴的一行。",
  "settings.proxyImportConfigApply": "填充表单",
  "settings.proxyImportConfigFile": "选择文件",
  "status.proxyImportConfigFilled": "已根据 WireGuard 配置填充表单。",
  "status.proxyImportConfigUnreadable": "这看起来不是 WireGuard 配置。",
  "status.proxyImportConfigFirstPeer":
    "其中有 {{count}} 个对端；只导入了第一个。",
  "status.proxyImportConfigIgnored": "已忽略 {{keys}}，隧道代理不会使用它。",
  "settings.proxyValidationWireguardPrivateKey": "WireGuard 需要私钥。",
  "settings.proxyValidationWireguardPeerPublicKey": "WireGuard 需要对端公钥。",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard 至少需要一个接口地址，例如 10.6.0.2/32。",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}}看起来不是 WireGuard 密钥：密钥是 32 字节的 base64，与 `wg genkey` 输出的完全一致（44 个字符，以 `=` 结尾）。",
  "settings.proxyValidationWireguardMtu":
    "隧道 MTU 必须在 {{min}} 到 {{max}} 之间。",
  "settings.proxyValidationWireguardKeepalive":
    "保活间隔是以秒为单位的整数，填 0 可关闭。",
  "status.proxyTunnelPublicKeyCopied": "已复制公钥。",
  "settings.qualityProfiles": "质量配置",
  "settings.downloadClients": "下载客户端",
  "settings.mediaServers": "媒体服务器",
  "settings.downloadClientRouting": "下载客户端路由",
  "settings.indexerRouting": "索引器路由",
  "settings.moviesSettings": "电影设置",
  "settings.seriesSettings": "剧集设置",
  "settings.animeSettings": "动漫设置",
  "facetSettings.general": "通用",
  "facetSettings.quality": "质量",
  "facetSettings.renaming": "重命名",
  "facetSettings.routing": "路由",
  "facetSettings.scoringPersona": "评分人格",
  "facetSettings.scoringPersonaOverrideLabel": "人格覆盖",
  "facetSettings.scoringPersonaUseDefault": "使用配置默认值",
  "facetSettings.scoringBehavior": "评分行为",
  "facetSettings.scoringBehaviorHint":
    "搜索时版本的评分方式。由人格决定。编辑质量配置以进行精细控制。",
  "persona.trait.balanced.source": "来源：标准偏好（BluRay > WEB-DL > WeRip）",
  "persona.trait.balanced.audio": "音频：均衡编码器权重",
  "persona.trait.balanced.x265": "x265：4K 以下扣分",
  "persona.trait.balanced.size": "文件大小：过大的文件会被扣分",
  "persona.trait.balanced.remux": "Remux：默认不优先",
  "persona.trait.balanced.hdr": "HDR：Dolby Vision 和 HDR10 加分",
  "persona.trait.audiophile.source": "来源：强烈偏好 BluRay",
  "persona.trait.audiophile.audio":
    "音频：无损编码器高权重（TrueHD、DTS-X、FLAC）",
  "persona.trait.audiophile.x265": "x265：4K 以下强烈扣分",
  "persona.trait.audiophile.size": "文件大小：偏好较大文件",
  "persona.trait.audiophile.remux": "Remux：非常高的加分",
  "persona.trait.audiophile.hdr": "HDR：Dolby Vision 高度加分",
  "persona.trait.efficient.source": "来源：偏好 WEB-DL 和 WEB-Rip",
  "persona.trait.efficient.audio": "音频：有损编码器可接受（偏好 DDP）",
  "persona.trait.efficient.x265": "x265：所有分辨率加分",
  "persona.trait.efficient.size":
    "文件大小：偏好紧凑编码，过大的文件会被大幅扣分",
  "persona.trait.efficient.remux": "Remux：不优先",
  "persona.trait.efficient.hdr": "HDR：标准",
  "persona.trait.compatible.source": "来源：偏好 WEB-DL",
  "persona.trait.compatible.audio": "音频：DDP 和 AAC 优先，支持广泛设备",
  "persona.trait.compatible.x265": "x265：H.264 优于 H.265",
  "persona.trait.compatible.size": "文件大小：过大的文件会被扣分",
  "persona.trait.compatible.remux": "Remux：不优先",
  "persona.trait.compatible.hdr": "HDR：Dolby Vision 扣分（兼容性风险）",
  "settings.moviesLibrarySettings": "电影媒体设置",
  "settings.seriesLibrarySettings": "剧集媒体设置",
  "libraryFilter.all": "所有媒体库",
  "libraryFilter.selectedCount": "{{count}} 个媒体库",
  "settings.librariesLabel": "媒体库",
  "settings.libraryNameLabel": "媒体库名称",
  "settings.libraryNamePlaceholder": "儿童专区",
  "settings.libraryNewButton": "添加媒体库",
  "settings.librarySaveAndScanButton": "保存并扫描",
  "settings.librarySaveOnlyButton": "仅保存",
  "settings.libraryDeleteButton": "删除媒体库",
  "settings.libraryDeleteConfirm":
    "确定要删除 {{name}} 吗？硬盘上的媒体文件不会被移除。",
  "settings.libraryRemoveRootsTitle": "移除根目录",
  "settings.libraryRemoveRootsConfirm":
    "移除 {{paths}} 也会从目录中移除其下的所有作品。磁盘上的媒体文件不会被移除。",
  "settings.libraryRemoveRootsEntry": "{{path}}（{{count}} 个作品）",
  "settings.libraryRemoveRootsEntry.one": "{{path}}（{{count}} 个作品）",
  "settings.libraryRootsRemovedTitles":
    "已保存媒体库。从目录中移除的作品：{{count}}。",
  "settings.libraryEmpty": "无可用媒体库。",
  "settings.libraryCreated": "已创建媒体库。",
  "settings.librarySaved": "已保存媒体库。",
  "settings.libraryDeleted": "已删除媒体库。",
  "settings.librarySaveFailed": "保存媒体库失败。",
  "settings.libraryDeleteFailed": "删除媒体库失败。",
  "settings.libraryDeleteQueued":
    "正在删除媒体库。在其作品移除之前，它仍会列出。",
  "settings.libraryDeleteProgressClearing":
    "正在清除作品纪录：{{processed}} / {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "正在移除作品：{{processed}} / {{total}}",
  "settings.librarySettingsLoadFailed": "无法加载媒体库设置。",
  "settings.libraryRequiredAudioLabel": "必要的音讯",
  "settings.libraryEffectiveAudio": "实际生效：{{value}}",
  "settings.libraryEffectiveValue": "实际值：{{value}}",
  "settings.searchLanguages": "发布搜索语言",
  "settings.searchLanguagesHelp":
    "也要依序搜索的发布名称语言。自动搜索会依序退而使用它们；互动式搜索会全部尝试。",
  "settings.searchAliases": "自订发布名称",
  "settings.searchAliasesHelp": "以分号分隔名称",
  "settings.libraryMetadataLanguageLabel": "中继数据语言",
  "settings.libraryEffectiveMetadataLanguage": "实际生效：{{value}}",
  "settings.librarySeasonFoldersLabel": "季度文件夹",
  "settings.libraryEffectiveSeasonFolders": "实际生效：{{value}}",
  "settings.libraryInheritGlobal": "继承全域默认值",
  "settings.useSeasonFoldersLabel": "使用季度文件夹",
  "settings.useSeasonFoldersHelp":
    "将分集文件放置于其季文件夹或特别篇文件夹中。",
  "settings.libraryQualityProfileLabel": "质量配置文件",
  "settings.libraryRequestQualityProfilesLabel": "请求配置文件",
  "settings.libraryRequestQualityProfilesHelp":
    "留空以让请求使用媒体库的质量配置文件。",
  "settings.libraryInheritFacet": "继承目录默认值",
  "settings.libraryCustomRouting": "自订媒体库路由",
  "settings.libraryEffectiveProfile": "实际生效：{{value}}",
  "settings.libraryScoringPersonaLabel": "评分人物志",
  "settings.libraryEffectivePersona": "实际生效：{{value}}",
  "settings.rootFoldersLabel": "根文件夹",
  "settings.rootFoldersEmpty": "未配置根文件夹。请至少添加一个路径。",
  "settings.rootFoldersHelp":
    "根文件夹是存储媒体的顶级目录。标星的文件夹是新标题的默认文件夹。",
  "settings.rootFolderAdd": "添加根文件夹",
  "settings.rootFolderEdit": "编辑根文件夹",
  "settings.rootFolderConflict": "此根文件夹已被 {{libraries}} 使用。",
  "settings.rootFolderSetDefault": "设为默认",
  "settings.rootFolderInvalid": "无效",
  "settings.rootFolderInvalidTooltip": "Scryer 无法从主机浏览此根目录文件夹。",
  "settings.rootFolderValidationUnavailable":
    "根目录文件夹验证暂时无法使用。已保存的路径尚未标记为无效。",
  "settings.unsavedLibraryChangesTitle": "未保存的媒体库变更",
  "settings.unsavedLibraryChangesConfirm":
    "放弃未保存的媒体库变更并离开此页面？",
  "settings.libraryScanTitle": "媒体库扫描",
  "settings.libraryScanButton": "扫描媒体库",
  "settings.libraryScanRunning": "正在扫描媒体库…",
  "settings.libraryScanSummary":
    "已匹配 {{matched}} 个，已导入 {{imported}} 个，跳过 {{skipped}} 个，未匹配 {{unmatched}} 个。",
  "settings.libraryScanFailed": "媒体库扫描失败。",
  "settings.libraryScanCancel": "取消",
  "settings.libraryScanRunInBackground": "转到后台运行",
  "settings.libraryScanCancelFailed": "无法取消库扫描。",
  "settings.libraryScanCanceledSummary":
    "图书馆扫描已取消。已匹配 {{matched}} 个，已导入 {{imported}} 个，跳过 {{skipped}} 个，未匹配 {{unmatched}} 个。",
  "settings.libraryScanToastTitle": "{{facet}} 媒体库扫描",
  "settings.libraryScanDiscovering": "正在发现标题…",
  "settings.libraryScanProgressPending": "等待发现中…",
  "settings.libraryScanProgressCalculatingTotal": "正在计算总数…",
  "settings.libraryScanProgressScannedCount": "已扫描 {{count}} 个",
  "settings.libraryScanTitleMatch": "标题匹配",
  "settings.libraryScanFilesScanned": "媒体分析",
  "settings.libraryScanNoTitleMatchNeeded": "无需标题匹配",
  "settings.libraryScanNoFilesToScan": "无需进行媒体分析",
  "settings.libraryScanAlreadyRunning": "{{facet}} 库扫描已在运行。",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "settings.libraryScanScanningSubtitle":
    "已找到 {{count}} 部作品 · 正在分析媒体…",
  "settings.libraryScanDoneSubtitle": "扫描完成 · 共 {{count}} 部作品",
  "settings.libraryScanIssuesSubtitle": "已完成但有问题 · 共 {{count}} 部作品",
  "settings.libraryScanFailedSubtitle": "扫描失败",
  "settings.libraryScanCanceledSubtitle": "扫描已取消",
  "settings.libraryScanBadgeDone": "完成",
  "settings.libraryScanBadgeReview": "审查",
  "settings.libraryScanBadgeFailed": "失败",
  "settings.libraryScanBadgeCanceled": "已取消",
  "settings.libraryScanViewTitles": "检视 {{count}} 部作品",
  "settings.libraryScanReviewUnmatched": "审查 {{count}} 个未符合项目",
  "jobs.title": "工作机会",
  "jobs.schedule": "计划",
  "jobs.never": "永不",
  "jobs.runSummaryCompleted": "已完成",
  "jobs.runSummaryRunning": "运行中",
  "jobs.recentRuns": "最近执行",
  "jobs.loadingRecentRuns": "正在加载最近的运行...",
  "jobs.noRunsYet": "尚无运行记录。",
  "jobs.healthCheckIssues": "健康检查问题",
  "jobs.fullHashBackfillFailures": "无法计算哈希的文件",
  "jobs.fullHashBackfillFailuresMore": "…另有 {{count}} 个未列出",
  "jobs.nextRunPrefix": "下次运行：{{value}}",
  "jobs.nothingToDo": "没有需要处理的项目，已检查 {{value}}",
  "jobs.startedAt": "开始于 {{value}}",
  "activity.jobs.queuedAt": "加入队列于 {{value}}",
  "jobs.completedAt": "完成于 {{value}}",
  "jobs.failedToTrigger": "触发任务失败",
  "jobs.column.name": "名称",
  "jobs.column.schedule": "计划",
  "jobs.column.nextRun": "下次运行",
  "jobs.column.lastRun": "上次运行",
  "jobs.column.status": "状态",
  "jobs.action.run": "运行",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "此计划已不再有效，因此脚本不会按此计划运行。请编辑脚本以选择新的计划。",
  "jobs.scheduleReason.unknown": "无法评估此计划，因此脚本不会按此计划运行。",
  "jobs.action.runNow": "立即运行",
  "jobs.cancelSearchRequested":
    "已请求取消。当前搜索步骤完成后，其余步骤将停止。",
  "jobs.cancelSearchNotRunning": "此搜索已不在运行。",
  "jobs.cancelSearchFailed": "无法取消搜索。",
  "jobs.action.runArtworkNow": "立即执行 (覆写计划)",
  "jobs.status.idle": "空闲",
  "jobs.status.queued": "队列中",
  "jobs.status.discovering": "发现中",
  "jobs.status.running": "运行中",
  "jobs.status.completed": "已完成",
  "jobs.status.warning": "警告",
  "jobs.status.failed": "失败",
  "jobs.status.paused": "已暂停",
  "jobs.status.cancelling": "正在取消",
  "jobs.status.cancelled": "已取消",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "{{workspaces}} 个下载工作区保留了 {{bytes}} 字节的已解压缩内容",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "{{blocked}} 个下载每次尝试都解压缩失败；请重试其导入以再试一次",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "媒体库根目录的 .scry-ex 文件夹中有 {{unmarked}} 个项目不是由 Scryer 创建，已保留原处",
  "jobs.healthCheckReason.WEAVER_LINK_ENDED":
    "连接已被 Weaver 结束的 Weaver 下载客户端：{{clients}} 个。",
  "jobs.healthCheckReason.WEAVER_LINK_CLIENT_REJECTED":
    "其 Weaver 不再识别 Scryer 的 Weaver 下载客户端：{{clients}} 个。",
  "jobs.healthCheckReason.WEAVER_LINK_ADDRESS_CHANGED":
    "现在指向其他 Weaver 的 Weaver 下载客户端：{{clients}} 个。",
  "jobs.healthCheckReason.CATALOG_FACET_UNREADABLE":
    "有 {{titles}} 个作品和 {{libraries}} 个媒体库的媒体类型无法被此版本的 Scryer 读取。Scryer 不会对其执行任何操作，其文件保留原处。",
  "jobs.triggerSource.manual": "手动",
  "jobs.triggerSource.scheduledStartup": "计划启动",
  "jobs.triggerSource.scheduledInterval": "计划间隔",
  "jobs.triggerSource.scheduledDaily": "每日计划",
  "jobs.triggerSource.systemInternal": "系统内部",
  "jobs.triggerSource.rule": "规则",
  "jobs.triggerSource.qualityProfile": "质量配置文件",
  "jobs.builtin.title": "工作计划",
  "jobs.custom.title": "您的工作",
  "jobs.custom.description": "依计划或随需执行的脚本。",
  "jobs.custom.add": "添加工作",
  "jobs.custom.addTitle": "添加工作",
  "jobs.custom.editTitle": "编辑工作",
  "jobs.custom.editorDescription":
    "撰写脚本或指向磁盘上的脚本，然后选择执行时间。",
  "jobs.custom.empty": "尚无工作。添加脚本以依计划执行。",
  "jobs.custom.edit": "编辑工作",
  "jobs.custom.enable": "启用工作",
  "jobs.custom.disable": "禁用工作",
  "jobs.custom.disabled": "已禁用",
  "jobs.custom.delete": "删除工作",
  "jobs.custom.capturedOutput": "获取的输出",
  "jobs.custom.noOutput": "尚无获取到输出的执行。",
  "jobs.custom.started": "开始时间",
  "jobs.custom.duration": "时长",
  "jobs.custom.exitCode": "结束代码",
  "deletePreview.counting": "正在计算要删除的文件...",
  "deletePreview.error": "无法准备删除预览。",
  "deletePreview.folderUnknown":
    "Scryer 无法确定哪个文件夹存放此作品的文件，因此不会从磁盘删除任何内容。",
  "deletePreview.removeFromCatalogOnly": "仅从目录中移除",
  "deletePreview.files": "文件",
  "deletePreview.media": "媒体",
  "deletePreview.subtitles": "字幕",
  "deletePreview.images": "图像",
  "deletePreview.other": "其他",
  "deletePreview.folders": "文件夹",
  "deletePreview.samplePaths": "示例路径",
  "deletePreview.movedToRecycleBin": "移到回收站：{{count}}",
  "deletePreview.missingOnDisk": "目录中有但磁盘上缺失：{{count}}",
  "deletePreview.confirmPrompt": "键入 DELETE 以确认此删除。",
  "deletePreview.linkedFilm.heading": "此电影文件与 {{names}} 共享。",
  "deletePreview.linkedFilm.anotherTitle": "另一个标题",
  "deletePreview.linkedFilm.thisNameOnly": "仅移除此名称",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} 保留其名称，文件仍保留在磁盘上。",
  "deletePreview.linkedFilm.bothNames": "移除两个名称",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "同时移除 {{names}} 的电影文件，该项目会保留在媒体库中。文件将从磁盘移除。",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "同时删除 {{names}} 的电影文件。两个标题都会保留。",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · 文件数：{{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "你无法移除另一个标题的名称，因此只能移除此标题的名称。",
  "deletePreview.linkedFilm.outsideSelection": "此选择之外的 {{count}} 个标题",
  "title.filmLink.linked": "两个项目共享磁盘上的同一个文件。",
  "title.filmLink.broken": "这些项目不再共享磁盘上的同一个文件。",
  "title.filmLink.none": "每个项目在磁盘上都有自己的文件。",
  "title.filmLink.link": "共享一个文件",
  "title.filmLink.unlink": "停止共享",
  "title.filmLink.linkedStatus": "两个项目现在共享一个文件。",
  "title.filmLink.unlinkedStatus": "两个项目不再共享文件。两个名称都会保留。",
  "title.filmLink.addRefused": "电影已加入，但其文件未共享：{{reason}}",
  "title.filmLink.addHeading": "共享磁盘上已有的文件",
  "title.filmLink.addNone": "不共享文件",
  "title.filmLink.addShareWith": "共享 {{name}} 已有的文件",
  "title.filmLink.addShareHint": "磁盘上的一个文件供两个项目使用。",
  "error.reason.FILM_LINK_NOT_SAME_FILM": "此电影不是剧集电影所指的那部电影。",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "其中一个项目已与此电影的另一个条目配对。",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES": "两个项目都已有自己的文件。",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "某项目有多个此电影的文件，无法确定要共享哪一个。",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "两个项目位于不同的磁盘区，无法共享一个文件。",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "存放这些项目的磁盘不支持两个名称共享一个文件。",
  "error.reason.FILM_LINK_UNVERIFIABLE": "无法确认共享的文件，因此已再次移除。",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "共享文件将使用的名称已被另一个文件占用。",
  "error.reason.FILM_LINK_PLACEMENT_FAILED": "无法共享文件。",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "文件已在磁盘上共享，但其纪录无法保存。新名称已保留。",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "另一个项目的质量配置文件不接受此文件，因此保留了自己的文件。",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "另一个项目的类别已关闭，因此其文件保持不变。",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "其中一个项目已移至另一个磁盘区，因此不再共享文件。",
  "error.reason.FILM_LINK_NOT_SHARED": "两个名称已不再指向同一个文件。",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "请选择只移除此名称，还是移除两个名称。",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "移除两个名称也需要管理另一个项目的权限。",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "第一个名称已移除，但另一个项目的文件已保留。",
  "settings.movieSettingsSaved": "电影设置已保存。",
  "settings.seriesSettingsSaved": "剧集设置已保存。",
  "settings.qualityProfileSection": "质量配置",
  "settings.qualityProfileGlobalLabel": "默认质量配置（全局）",
  "settings.qualityProfileNameRequired": "质量配置名称为必填项。",
  "settings.qualityProfileNameDuplicate": "质量配置文件名称不可重复。",
  "settings.qualityProfileGlobalHelp": "当分类未单独指定时使用。",
  "settings.qualityProfileOverrideLabel": "{{category}} 质量覆盖",
  "settings.qualityProfileOverridesLabel": "分类质量配置覆盖",
  "settings.qualityProfileOverrideHelp":
    "使用继承以回退到此内容类别的全局默认值。",
  "settings.qualityProfileInheritLabel": "从全局继承",
  "settings.qualityProfileInheritNamed": "从全局继承（{{name}}）",
  "settings.qualityProfileCatalogInvalid": "质量配置目录不是有效的 JSON。",
  "settings.qualityProfileUnknown": "未知的质量配置文件 ID“{{id}}”。",
  "settings.qualitySettingsSaved": "质量设置已保存。",
  "settings.audioLanguagePreferences": "音频语言偏好",
  "settings.audioLanguagePreferencesInfo":
    "按音频语言对发布排序，但不拒绝任何发布。与必需语言不同，没有这些语言的发布在没有更好选择时仍会被获取，并在出现更好的发布时被替换。",
  "settings.libraryAudioLanguagePreferencesHelp":
    "此媒体库的单独设置。列表留空或选择继承时使用目录默认值。",
  "settings.audioPreferredLanguages": "首选语言",
  "settings.audioPreferredLanguagesHint":
    "按偏好顺序排列。包含第一种语言的发布排在只包含第二种语言的发布之前，依此类推。不包含其中任何语言的文件仍是升级目标。",
  "settings.audioPreferredMoveUp": "上移 {{language}}",
  "settings.audioPreferredMoveDown": "下移 {{language}}",
  "settings.audioOptionalLanguages": "可选语言",
  "settings.audioOptionalLanguagesHint":
    "有则更好。在质量相同的发布中，包含更多这些语言的发布胜出。",
  "settings.audioOptionalKeepSearching": "继续搜索可选语言",
  "settings.audioOptionalKeepSearchingHint":
    "开启后，缺少可选语言的文件仍是升级目标。关闭后，找到此类发布时仍会替换，但不会主动搜索。",
  "settings.downloadClientRoutingSaved": "下载客户端路由已保存。",
  "settings.downloadClientRoutingSavedFor":
    "下载为“{{name}}”保存的客户端路由。",
  "settings.delayProfiles": "延迟配置",
  "settings.acquisition": "获取",
  "settings.acquisitionSaved": "获取设置已保存。",
  "settings.acquisitionEnabled": "自动获取",
  "settings.acquisitionEnabledHelp":
    "在索引器中搜索缺失和可升级的项目，跟踪 RSS 订阅源，并处理失败的下载。关闭后，Scryer 只在您要求时搜索。",
  "qualityProfile.minUpgradeScoreDelta": "同级最小分数差",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "同一质量级别的资源必须比当前文件的分数至少高出此值。",
  "qualityProfile.minMissingEpisodesForPack": "剧集包所需的最少缺失集数",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "仅当该季缺失至少这么多集时才搜索季包。默认 2。设为 1 时，针对单个缺失集的自动搜索也可以选择剧集包，这可能会下载你已有的剧集。",
  "qualityProfile.minMissingPercentForSeriesPack":
    "多季剧集包所需的最少缺失比例（%）",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "仅当剧集缺失的集数超过此百分比时才考虑多季剧集包。默认 30。设为 0 时任意缺失集都符合；设为 100 时从不选择多季剧集包。",
  "settings.acquisitionConvergence": "搜索计划",
  "settings.acquisitionPollIntervalSeconds": "下载检查间隔",
  "settings.acquisitionPollIntervalSecondsHelp":
    "多久检查一次下载客户端中失败的下载。更改在 Scryer 重启后生效。",
  "settings.acquisitionWalkIntervalSeconds": "媒体库搜索间隔",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Scryer 多久查看一次缺失和可升级的项目，并搜索其中一部分。添加作品或更改质量配置会立即开始搜索。",
  "settings.acquisitionWalkIntensity": "搜索强度",
  "settings.acquisitionWalkIntensityHelp":
    "媒体库搜索可以占用多少机器资源。当需要的项目超过 10,000 个时，一般会自动降为安静。积极永远不会降级。",
  "settings.acquisitionWalkIntensity.QUIET":
    "安静：约十分之一的时间，一次一个作品",
  "settings.acquisitionWalkIntensity.NORMAL":
    "一般：约五分之一的时间，一次两个作品",
  "settings.acquisitionWalkIntensity.EAGER": "积极：约一半的时间，一次四个作品",
  "settings.acquisitionMaxScopesPerCycle": "每次搜索检查的项目数",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "一次媒体库搜索最多查看的需要项目数。实际发送多少次搜索由索引器的速率限制决定。",
  "settings.stalledTorrentRecovery": "停滞种子恢复",
  "settings.stalledTorrentRecoveryHelp":
    "当 Scryer 抓取的种子在下方设定的时间内没有下载任何内容时，Scryer 会将其判为失败，把该发布加入阻止列表，并寻找其他发布。下载客户端的“移除失败项”设置开启时，会移除该种子及其未完成的数据；如果其做种配置文件设为永不移除，或客户端报告该种子为私有种子，则会保留。",
  "settings.stalledTorrentTimeout": "多久后判定种子失败",
  "settings.stalledTorrentTimeoutHelp":
    "完全没有下载进度的时间，1 到 720 小时。",
  "settings.acquisitionReconvergeDays": "多久后再次搜索",
  "settings.acquisitionReconvergeDaysHelp":
    "某个项目在所有索引器上搜索过之后，由 RSS 订阅源关注新的发布。设置天数，以便到时仍然再次搜索，以防订阅源漏掉内容。设为 0 即关闭。",
  "settings.movieAvailability": "电影可用性",
  "settings.libraryMovieAvailabilityDescription":
    "为此媒体库覆写电影媒体类型的可用性设置。每部电影仍可设置自己的最低可用性。",
  "settings.movieAvailabilityFacetDescription":
    "自动搜索何时开始寻找电影。每个电影媒体库都可覆写这些设置，每部电影也可设置自己的最低可用性。",
  "settings.movieDefaultAvailability": "默认最低可用性",
  "settings.movieDefaultAvailabilityHelp":
    "套用至每部未设置自己最低可用性的电影。",
  "settings.movieReleaseMarket": "上映市场",
  "settings.movieReleaseMarketHelp":
    "用于选择院线、数字与实体发布日期的两个字母 ISO-3166 国家代码。",
  "settings.movieAvailabilityDelay": "可用性偏移（天）",
  "settings.movieAvailabilityDelayHelp":
    "负值允许提早取得；正值则延后。零表示从发布日开始。",
  "settings.movieAvailabilityStatus.available": "可用",
  "settings.movieAvailabilityStatus.waiting": "等待中",
  "settings.movieAvailabilityStatus.unknown": "不明",
  "settings.movieAvailability.known": "已知日期",
  "settings.movieAvailability.estimated": "预估日期",
  "settings.movieAvailability.reason.available": "已达到所选门槛。",
  "settings.movieAvailability.reason.release_dates_unknown": "发布日期尚未知。",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "正在刷新所选市场的日期。",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "院在线映日期不明。",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "数字或实体发布日期不明。",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "无法读取已知的家用发布日期。",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "依任一市场最早的数字或实体发布预估。",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "依任一市场最早院在线映后 90 天预估。",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "依任一市场最早的院在线映预估。",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "依任一市场最早的家用发布预估。",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "等待发布日期。",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "实际发布日期超出范围。",
  "settings.delayProfileExisting": "现有延迟配置",
  "settings.delayProfileNone": "未配置延迟配置。版本将被立即抓取。",
  "settings.delayProfileCreate": "创建配置",
  "settings.delayProfileCreateNew": "创建新的延迟配置文件",
  "settings.delayProfileEdit": "编辑配置",
  "settings.delayProfileConfirmDiscardTitle": "放弃当前的延迟配置文件编辑？",
  "settings.delayProfileConfirmDiscardDescription":
    "您当前的延迟配置文件编辑内容将会遗失。",
  "settings.delayProfileDeleteConfirm": "确定要删除此延迟配置文件吗？",
  "settings.delayProfileNameLabel": "名称",
  "settings.delayProfileNamePlaceholder": "例如：等待更好的质量",
  "settings.delayProfileNameRequired": "延迟配置名称为必填项。",
  "settings.delayProfileUsenetDelay": "Usenet 延迟（分钟）",
  "settings.delayProfileUsenetDelayHelp":
    "抓取前保留 Usenet 版本的时间。0 = 立即抓取。",
  "settings.delayProfileTorrentDelay": "Torrent 延迟（分钟）",
  "settings.delayProfileTorrentDelayHelp":
    "抓取前保留 Torrent 版本的时间。0 = 立即抓取。",
  "settings.delayProfileProtocolModeLabel": "协议模式",
  "settings.delayProfileProtocolModeHelp":
    "延迟从索引器发布版本的时间开始计算。首选协议会在其他条件相同的版本之间进行选择，并控制跳过延迟的资格。",
  "settings.delayProfileProtocolMode.preferUsenet": "首选 Usenet",
  "settings.delayProfileProtocolMode.preferTorrent": "首选 Torrent",
  "settings.delayProfileProtocolMode.onlyUsenet": "仅 Usenet",
  "settings.delayProfileProtocolMode.onlyTorrent": "仅 Torrent",
  "settings.delayProfileMinAge": "最小时限（分钟）",
  "settings.delayProfileMinAgeHelp":
    "仅限 Usenet。硬性门槛 — 比此更新的版本无论分数如何都将被保留。防止抓取不完整的 NZB。0 = 禁用。",
  "settings.delayProfileBypassLabel": "跳过分数阈值",
  "settings.delayProfileBypassPlaceholder": "留空表示永不跳过",
  "settings.delayProfileBypassHelp":
    "如果首选协议的版本分数达到或超过此阈值，则无视延迟立即抓取。",
  "settings.delayProfileBypassHighestQualityLabel": "最高质量时跳过延迟",
  "settings.delayProfileBypassHighestQualityHelp":
    "如果使用首选协议，立即抓取符合条件的最高质量版本。",
  "settings.delayProfileFacetsLabel": "适用于",
  "settings.delayProfileFacetsHelp":
    "此配置适用的内容类型。全部取消选中则适用于所有类型。",
  "settings.delayProfileLibrariesLabel": "媒体库",
  "settings.delayProfileLibrariesHelp":
    "此配置适用的媒体库。保持全选则适用于所有媒体库。删除配置的最后一个媒体库会停用该配置。",
  "settings.delayProfileUnknownLibrary": "未知媒体库",
  "settings.delayProfileAllFacets": "全部",
  "settings.delayProfileTagsLabel": "标签",
  "settings.delayProfileTagsPlaceholder": "逗号分隔的标签（留空 = 默认通用）",
  "settings.delayProfileTagsHelp":
    "通过标签匹配标题。留空表示此配置为默认通用配置。",
  "settings.delayProfilePriorityLabel": "优先级",
  "settings.delayProfilePriorityHelp":
    "数字越小 = 优先级越高。第一个匹配的配置生效。",
  "settings.delayProfileEnabledLabel": "启用",
  "settings.delayProfilesSaved": "延迟配置已保存。",
  "settings.delayProfileSaveError": "延迟配置保存失败。",
  "settings.seedingProfiles": "做种配置文件",
  "settings.seedingProfileExisting": "现有做种配置文件",
  "settings.seedingProfileNone":
    "未设置做种配置文件。抓取 Torrent 时不设置 Scryer 做种目标，并遵循您下载客户端本身的限制。",
  "settings.seedingProfileCreate": "创建配置文件",
  "settings.seedingProfileCreateNew": "创建新的做种配置文件",
  "settings.seedingProfileEdit": "编辑配置文件",
  "settings.seedingProfileConfirmDiscardTitle": "放弃当前的做种配置文件编辑？",
  "settings.seedingProfileConfirmDiscardDescription":
    "您当前的做种配置文件编辑内容将会遗失。",
  "settings.seedingProfileDeleteConfirm": "确定要删除此做种配置文件吗？",
  "settings.seedingProfileNameLabel": "名称",
  "settings.seedingProfileNamePlaceholder": "例如：私有 Tracker — 1.0 分享率",
  "settings.seedingProfileGoalPlaceholder": "留空以使用客户端本身的限制",
  "settings.seedingProfileRatioLabel": "分享率",
  "settings.seedingProfileRatioHelp":
    "达到此分享率时停止做种。留空则遵循下载客户端本身的限制。",
  "settings.seedingProfileNameRequired": "请为此配置文件输入名称。",
  "settings.seedingProfileRatioInvalid": "请输入零或以上的数字，或留空。",
  "settings.seedingProfileDurationInvalid":
    "请输入如 90m、36h、1d 12h 或 2w 的时长，或留空。",
  "settings.seedingProfileMinimumSeedersInvalid":
    "请输入 0 或以上的整数，或留空。",
  "settings.seedingProfileSeedTimeFormatHint":
    "持续时间例如 90m、36h、1d 12h 或 2w。纯数字代表分钟。",
  "settings.seedingProfileSeedTimeLabel": "做种时间",
  "settings.seedingProfileMinimumSeedersLabel": "做种者数量下限",
  "settings.seedingProfileMinimumSeedersHelp":
    "来自使用此配置文件索引器的发布版本至少需要达到此数量的做种者才会被抓取。留空以使用系统默认值；输入 0 关闭检查。",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "未报告做种者数量的索引器一律符合资格。",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "仅通过下载客户端路由项目指派的配置文件不会套用其下限：检查在选择客户端之前执行，因此会依序查看索引器的配置文件、从 Prowlarr 导入的配置文件，最后是默认配置文件。",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "空白字段继承“默认做种者数量下限”设置，而非从 Prowlarr 导入的值 — 将此配置文件指派给由 Prowlarr 管理的索引器将取代该导入的下限。",
  "settings.seedingProfileMinimumSeedersPlaceholder": "留空以使用系统默认值",
  "settings.seedingProfileMinimumSeedersOffBadge": "做种者检查已关闭",
  "settings.seedingProfileMinimumSeedersBadge": "≥ {{value}} 个做种者",
  "settings.seedingMinimumSeedersFloorLabel": "默认做种者数量下限",
  "settings.seedingMinimumSeedersFloorHelp":
    "当没有做种配置文件涵盖发布版本来源的索引器时套用。输入 0 允许完全无做种者的发布版本。",
  "settings.seedingMinimumSeedersFloorSaved": "已保存默认做种者数量下限。",
  "settings.seedingProfileSeedTimeHelp":
    "Torrent 做种达到此时长后停止做种。留空则遵循下载客户端本身的限制。",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "Transmission 没有总做种时间限制，因此在此处会对应至其闲置时间限制。",
  "settings.seedingProfileBehaviorColumn": "行为",
  "settings.seedingProfileSeasonPackSummary": "季度合集：{{value}}",
  "settings.seedingProfileIgnoresMinimums": "忽略 Tracker 下限",
  "settings.seedingProfileNoneAvailable":
    "尚无配置文件 — 请在“设置 → 做种配置文件”中创建一个",
  "settings.seedingProfileSeasonPackAdvanced": "季度合集进阶设置",
  "settings.seedingProfileSeasonPackModeLabel": "季度合集模式",
  "settings.seedingProfileSeasonPackModeHelp":
    "选择季度合集是继承单集目标还是使用其专属的做种目标。",
  "settings.seedingProfileSeasonPackInherit": "继承单集目标",
  "settings.seedingProfileSeasonPackOverride": "覆写季度合集目标",
  "settings.seedingProfileSeasonPackRatioLabel": "季度合集分享率",
  "settings.seedingProfileSeasonPackSeedTimeLabel": "季度合集做种时间",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "季度合集抓取的独立做种目标。留空则遵循下载客户端本身的限制。",
  "settings.seedingProfileHonorTrackerMinimumsLabel": "遵循 Tracker 下限",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "若 Tracker 指定了分享率或做种时间下限，至少做种至达到该下限，即使此配置文件的目标较低。",
  "settings.seedingProfilePostImportTrackingLabel": "导入后追踪",
  "settings.seedingProfilePostImportTrackingHelp":
    "当 Scryer 完成文件导入后如何处理下载项目的追踪。",
  "settings.seedingProfilePostImportTrackingPark": "在下载客户端中暂停/保留",
  "settings.seedingProfilePostImportTrackingHandOff": "移交给下载客户端管理",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "已移交",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "导入完成后立即停止由 Scryer 监控此 Torrent，将剩余做种控制权交给下载客户端。",
  "settings.seedingProfileGoalMetActionLabel": "达成目标时的操作",
  "settings.seedingProfileGoalMetActionHelp": "当做种目标达成后所采取的动作。",
  "settings.seedingProfileGoalMetRemoveEntry": "从客户端移除任务（保留文件）",
  "settings.seedingProfileGoalMetStopSeeding": "停止做种/暂停",
  "settings.seedingProfileGoalMetKeep": "保持做种",
  "settings.seedingProfileNeverRemoveLabel": "永不从客户端移除",
  "settings.seedingProfileNeverRemoveHelp":
    "即使达成目标也绝不从下载客户端中删除 Torrent 项目。",
  "settings.seedingProfileNeverRemoveBadge": "永不移除",
  "settings.seedingProfileDefaultTitle": "默认做种配置文件",
  "settings.seedingProfileDefaultLabel": "默认做种配置文件",
  "settings.seedingProfileDefaultHelp":
    "当索引器未指派特定做种配置文件时套用此配置文件。",
  "settings.seedingProfileDefaultNone": "无默认（使用客户端限制）",
  "settings.seedingProfileDefaultBadge": "默认",
  "settings.seedingProfileMissing": '遗失配置文件 "{{id}}"',
  "settings.seedingProfileSaved": "已保存做种配置文件。",
  "settings.seedingProfileSaveError": "保存做种配置文件失败。",
  "settings.seedingProfileDeleted": "已删除做种配置文件。",
  "settings.seedingProfileDeleteError": "删除做种配置文件失败。",
  "settings.seedingProfileDefaultSaved": "已保存默认做种配置文件。",
  "settings.seedingProfileProwlarrManaged": "由 Prowlarr 管理",
  "settings.seedingProfileProwlarrManagedMinimum":
    "由 Prowlarr 管理 · 做种者下限 {{count}} 个",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "由 Prowlarr 管理 · 做种者下限 1 个",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "由 Prowlarr 管理 · 做种者检查已关闭",
  "settings.seedingProfileInherit": "继承默认",
  "settings.seedingProfileInheritProwlarrMinimum":
    "继承默认 · Prowlarr 做种者下限 {{count}} 个",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "继承默认 · Prowlarr 做种者下限 1 个",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "继承默认 · Prowlarr 做种者检查已关闭",
  "settings.seedingProfileRoutingInherit": "继承路由设置",
  "settings.seedingProfileColumn": "做种配置文件",
  "settings.seedingProfileIndexerLabel": "{{name}} 的做种配置文件",
  "settings.seedingProfileRoutingLabel": "{{name}} 的做种配置文件",
  "settings.seedingProfileNotApplicable": "不适用",
  "status.indexerSeedingProfileSaving": "正在保存做种配置文件…",
  "status.indexerSeedingProfileSaved": "已保存“{{name}}”的做种配置文件。",
  "settings.mediaServersSection": "媒体服务器",
  "settings.mediaServerCreate": "创建媒体服务器",
  "settings.mediaServerCreateNew": "创建新的媒体服务器",
  "settings.mediaServerUpdate": "更新媒体服务器",
  "settings.mediaServerConfirmDiscardTitle": "放弃当前的媒体服务器编辑？",
  "settings.mediaServerConfirmDiscardDescription":
    "您当前的媒体服务器编辑内容将会遗失。",
  "settings.mediaServerAuthCapabilities": "验证功能",
  "settings.mediaServerAutoAddEnabled": "自动添加已启用",
  "settings.mediaServerRefreshOffer":
    "当 Scryer 导入、重新命名、删除或移动媒体时，刷新此服务器的媒体库",
  "settings.mediaServerRefreshOfferHelp":
    "在“通知”中为此连接订阅：{{events}}。你可以在那里变更或移除。",
  "settings.mediaServerRefreshPluginMissing":
    "导入后刷新媒体库需要此服务器的通知插件，但尚未安装。如要安装，请开启",
  "settings.mediaServerPathMappings": "路径对应",
  "settings.mediaServerPathMappingsHelp":
    "若媒体服务器对媒体文件夹的检视路径与 Scryer 不同，请在此设置路径对应。",
  "settings.mediaServerValidation": "媒体服务器验证",
  "settings.noMediaServersFound": "找不到已设置的媒体服务器。",
  "settings.capabilities": "功能",
  "settings.credentials": "证书",
  "settings.watchHistory": "观看纪录",
  "settings.watchHistoryNotRead": "尚未读取",
  "settings.watchHistoryLastFullRead": "上次完整读取 {{time}}",
  "settings.watchHistoryIncomplete": "上次读取不完整",
  "settings.watchHistoryIncompleteHelp":
    "在每个已启用的媒体服务器都完整读取之前，生命周期规则会将观看纪录视为未知。原因：{{reason}}",
  "settings.watchHistorySignalCount":
    "来自 {{accounts}} 个已链接账号的 {{count}} 个已观看项目",
  "settings.watchHistoryDisabled": "禁用时不读取",
  "settings.watchHistoryStale": "已过期",
  "settings.watchHistoryStaleHelp":
    "在每个已启用的媒体服务器近期都完整读取之前，生命周期规则会将观看纪录视为未知。",
  "settings.watchSyncReason.credentialMissing": "此连接没有保存 API 密钥。",
  "settings.watchSyncReason.providerUnsupported":
    "此类媒体服务器不支持读取观看纪录。",
  "settings.watchSyncReason.baseUrlInvalid":
    "此连接的基础 URL 不是可用的地址。",
  "settings.watchSyncReason.plexServerNotSelected":
    "此连接没有选择 Plex 服务器。",
  "settings.watchSyncReason.plexServerUnreachable":
    "所选的 Plex 服务器不在账号列表中，或没有列出可连接的地址。",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "已链接的 Plex 账号有服务器无法查询的 ID。",
  "settings.watchSyncReason.participantIdMissing":
    "已链接的账号没有媒体服务器用户 ID。",
  "settings.watchSyncReason.accessDenied": "媒体服务器拒绝访问。",
  "settings.watchSyncReason.requestRejected": "媒体服务器拒绝了请求。",
  "settings.watchSyncReason.requestFailed": "无法连接到媒体服务器。",
  "settings.watchSyncReason.responseUnreadable":
    "媒体服务器返回了 Scryer 无法读取的回应。",
  "settings.watchSyncReason.itemsUnreadable": "部分已观看项目无法读取。",
  "settings.watchSyncReason.pagingNotHonoured":
    "媒体服务器没有依要求分页返回观看纪录。",
  "settings.watchSyncReason.filterNotHonoured":
    "要求已观看项目时，媒体服务器返回了未观看的项目。",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "部分已观看的电影无法对应到媒体库中的作品。",
  "settings.watchSyncReason.unplacedFavorites":
    "部分最爱无法对应到媒体库中的媒体，因此该账号的最爱不视为已知。",
  "settings.watchSyncReason.storeFailed": "Scryer 无法保存读到的观看纪录。",
  "settings.watchSyncReason.sourceUnavailable": "此版本无法读取观看纪录。",
  "settings.apiKeyConfigured": "API 密钥已设置",
  "settings.apiKeyMissing": "缺少 API 密钥",
  "settings.plexServerSelected": "已选择 Plex 服务器",
  "settings.plexServerMissing": "缺少 Plex 服务器",
  "settings.discoverPlexServers": "探索 Plex 服务器",
  "settings.plexServer": "Plex 服务器",
  "settings.plexServerDiscoveryEmpty": "找不到任何 Plex 服务器。",
  "settings.plexServerDiscoveryRequired": "请先探索并选择 Plex 服务器。",
  "settings.setupViaApiKey": "通过 API 密钥设置",
  "settings.loginAsAdmin": "以管理员身分登录",
  "settings.clearSavedApiKey": "清除已保存的 API 密钥",
  "settings.adminUsername": "管理员用户名",
  "settings.adminPassword": "管理员密码",
  "settings.downloadClientCreate": "保存下载客户端",
  "settings.downloadClientCreateNew": "创建新的下载客户端",
  "settings.downloadClientUpdate": "更新下载客户端",
  "settings.downloadClientConfirmDiscardTitle": "放弃当前的下载客户端编辑？",
  "settings.downloadClientConfirmDiscardDescription":
    "您当前的下载客户端编辑内容将会遗失。",
  "settings.downloadClientUseSsl": "使用 SSL",
  "settings.downloadClientOptionalField": "{{label}}（可选）",
  "settings.downloadClientUrlBase": "URL 基础路径",
  "settings.downloadClientUrlPreview": "计算的基础 URL",
  "settings.downloadClientCategory": "分类",
  "settings.downloadClientRecentPriority": "近期队列优先级",
  "settings.downloadClientOlderPriority": "较早队列优先级",
  "settings.downloadClientPriorityForce": "强制",
  "settings.downloadClientPriorityVeryHigh": "非常高",
  "settings.downloadClientPriorityHigh": "高",
  "settings.downloadClientPriorityNormal": "正常",
  "settings.downloadClientPriorityLow": "低",
  "settings.downloadClientPriorityVeryLow": "非常低",
  "settings.downloadClientPriority": "优先级",
  "settings.downloadClientRemoveCompleted": "移除已完成",
  "settings.downloadClientRemoveFailed": "移除失败项",
  "settings.downloadClientRemoveFailedTorrentHelp":
    "“移除失败项”适用于在客户端中失败的下载。Scryer 拒绝导入的种子始终按已导入的方式处理：做种到目标后由客户端移除。",
  "settings.downloadClientUseSslInfo": "连接此下载客户端时使用 SSL/TLS。",
  "settings.downloadClientRemotePathMappings": "远程路径映射",
  "settings.downloadClientRemotePathMappingsHelp":
    "将下载客户端在其容器或主机内报告的路径映射到 Scryer 可读取的本地路径。每行输入一条规则，格式为 REMOTE => LOCAL。",
  "settings.downloadClientFilesystemPathMapping": "文件系统路径对应（进阶）",
  "settings.downloadClientFilesystemPathMappingHelp":
    "很少需要远程路径对应。只有在 Scryer 与此下载客户端以不同的文件系统路径看到同一个下载文件夹时才使用。",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "远程路径",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "下载客户端报告的路径。",
  "settings.downloadClientRemotePathMappingsLocalLabel": "本地路径",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Scryer 在此机器上应使用的路径。",
  "settings.downloadClientRemotePathMappingsAdd": "添加对应",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "尚未设置路径对应。只有在 Scryer 无法读取下载客户端报告的路径时才添加。",
  "settings.downloadClientRemotePathMappingsExampleLabel": "范例",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "有对应列时，远程路径为必填。",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "有对应列时，本地路径为必填。",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "本地路径必须是绝对路径。",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "远程路径与此客户端中的另一个对应重复。",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd 支持 API 密钥或用户名／密码。若为 Decypharr，通常为主机 :8282、URL 基础路径 /sabnzbd、用户名 = 您的 Arr URL、密码 = 您的 Arr 令牌。",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "若为 NzbDav，请将 SAB 相容的已完成下载指向挂载的 completed-symlinks 路径，确认 Scryer 可在本地读取该挂载，若 NzbDav 报告不同的可见路径，请添加远程路径对应。",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "For Decypharr-backed qBittorrent, use your Arr URL as the username and your Arr token as the password.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Completed-download import only works from paths Scryer can read locally. Mount Decypharr or NzbDav output paths into Scryer and add remote path mappings when the reported paths differ.",
  "settings.downloadClientNamePlaceholder": "我的下载客户端",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "例如 api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "状态",
  "settings.downloadClientLastError": "上次错误",
  "settings.downloadClientLastSeen": "上次上线于 {{time}}",
  "settings.downloadClientNoActivity": "无活动",
  "settings.downloadClientRoutingScope": "{{scope}} 的下载客户端元数据",
  "settings.downloadClientRoutingGloballyEnabled": "全局启用",
  "settings.downloadClientRoutingEnabled": "启用",
  "settings.noDownloadClientsFound": "未找到下载客户端。",
  "settings.indexerRoutingScope": "{{scope}} 的索引器路由",
  "settings.indexerRoutingCategories": "分类",
  "settings.indexerRoutingGloballyEnabled": "全局启用",
  "settings.indexerRoutingEnabled": "启用",
  "settings.indexerRoutingCategoriesPlaceholder": "选择分类",
  "settings.indexerRoutingNoIndexers": "未找到索引器。",
  "settings.indexerRoutingCustomCategories": "自定义代码",
  "settings.indexerRoutingCustomCategoryPlaceholder": "索引器 caps 中的数字 ID",
  "settings.indexerRoutingCustomCategoryAdd": "添加",
  "settings.indexerRoutingIndexerCategories": "此索引器还提供",
  "settings.indexerCategorySeries": "剧集",
  "settings.indexerCategoryMovies": "电影",
  "settings.indexerCategoryOther": "其他",
  "settings.indexerCategoryForeign": "外语",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "体育",
  "settings.indexerCategoryAnime": "动漫",
  "settings.indexerCategoryDocumentary": "纪录片",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "杂项",
  "indexerCategory.labelCategory": "分类",
  "settings.downloadClientValidation": "名称和主机为必填项。",
  "settings.downloadClientBaseUrlRequired": "需要有效的主机和端口。",
  "settings.folderTemplateLabel": "文件夹模板",
  "settings.folderTemplatePlaceholder": "{Series Title} ({Series Year})",
  "settings.folderTemplateRequired": "文件夹模板为必填项。",
  "settings.seasonFolderTemplateLabel": "季度文件夹模板",
  "settings.seasonFolderTemplatePlaceholder": "Season {season:00}",
  "settings.seasonFolderTemplateRequired": "季度文件夹模板为必填项。",
  "settings.specialsFolderTemplateLabel": "特别篇文件夹模板",
  "settings.specialsFolderTemplatePlaceholder": "特别篇",
  "settings.specialsFolderTemplateRequired": "特别篇文件夹模板为必填项。",
  "settings.seasonFolderTemplateMustContainSeason":
    "季度文件夹模板必须包含季度标记。",
  "settings.seasonFolderValidationUnknownToken":
    "季度文件夹模板支持 {season}、作品标题、年份以及外部 ID 标记。无效的标记：{{token}}",
  "settings.folderRenameSectionTitle": "文件夹重新命名",
  "settings.renameTemplateLabel": "重命名模板",
  "settings.renameTemplateNoExtensionTitle": "不含 {ext} 仍要保存？",
  "settings.renameTemplateNoExtensionDescription":
    "此重新命名模板没有 {ext} 标记。Scryer 会将每个文件的扩展名加到名称结尾。",
  "settings.renameTemplateNoExtensionConfirm": "仍要保存",
  "settings.renameTemplatePlaceholder": "占位符",
  "settings.renameTemplateRequired": "重命名模板为必填项。",
  "settings.renameCollisionPolicyLabel": "冲突策略",
  "settings.renameCollisionPolicySkip": "跳过",
  "settings.renameCollisionPolicyError": "错误",
  "settings.renameCollisionPolicyReplaceIfBetter": "更好时替换",
  "settings.renameMissingMetadataPolicyLabel": "元数据缺失策略",
  "settings.renameMissingMetadataPolicyFallbackTitle": "回退到标题",
  "settings.renameMissingMetadataPolicySkip": "跳过",
  "settings.renameSectionTitle": "文件重命名",
  "settings.renameReferenceTitle": "重新命名语法参考",
  "settings.renameReferenceTokens": "标记 (Tokens)",
  "settings.renameReferenceFunctions": "函数 (Functions)",
  "settings.renameReferenceFiles": "添加到文件格式",
  "settings.renameReferenceFolders": "添加到文件夹格式",
  "settings.renameLiteralBracesLabel": "字面大括号",
  "settings.renameFunctionTruncateTitle": "截断函数",
  "settings.renameFunctionOptionalGroupTitle": "选用分组",
  "settings.renameOptionalGroupDescription":
    "若分组内的标记未提供任何值，则整个选用分组将会被跳过。",
  "settings.renameFunctionWhitespaceTitle": "空白处理",
  "settings.renameFunctionWhitespaceDescription":
    "控制标记与文字之间的空格替换规则。",
  "settings.renameFunctionPaddingTitle": "数字填补补零",
  "settings.renameFunctionChainTitle": "链结筛选条件",
  "settings.renameFunctionBracesTitle": "括号处理",
  "settings.renameTruncateFilterLabel": "截断长度",
  "settings.renameNumberPaddingLabel": "补零位数",
  "settings.renameSpaceUnderscoreFilterLabel": "以底线替换空格",
  "settings.renameSpaceDotFilterLabel": "以点替换空格",
  "settings.renameSpaceDashFilterLabel": "以破折号替换空格",
  "settings.renameSpaceRemoveFilterLabel": "移除空格",
  "settings.renameFilterChainLabel": "筛选条件链",
  "settings.renameTokenTitle": "标题名称",
  "settings.renameTokenYear": "发行年份",
  "settings.renameTokenTitleWithYear":
    "标题名称加年份（仅当名称末尾尚无年份时添加）",
  "settings.renameTokenTitleWithoutYear": "去掉末尾年份的标题名称",
  "settings.renameTokenTitleWithArticle":
    "依中继数据语言将开头冠词移到结尾的作品名称",
  "settings.renameTokenTitleFirstCharacter":
    "依语言感知的冠词排序后的第一个字母或数字；保留非拉丁字符，否则使用 _",
  "rename.namingLanguage": "命名语言：{{language}}",
  "rename.organizingFolderChanges": "变更整理用文件夹的作品：{{count}}",
  "settings.renameTokenQuality": "质量（例如 1080p）",
  "settings.renameTokenEdition": "版本（例如 导演剪辑版）",
  "settings.renameTokenImdbId": "IMDb ID",
  "settings.renameTokenTmdbId": "TMDb ID",
  "settings.renameTokenTvdbId": "TVDb ID",
  "settings.renameTokenAnidbId": "AniDB ID",
  "settings.renameTokenMalId": "MAL ID",
  "settings.renameTokenAnilistId": "AniList ID",
  "settings.renameTokenSource": "来源（例如 BluRay、WEB-DL）",
  "settings.renameTokenDynamicRange": "动态范围（例如 HDR10、DV、HDR10+）",
  "settings.renameTokenRevision": "发行修订版（Proper/REPACK）",
  "settings.renameTokenIs3d": "3D 标记",
  "settings.renameTokenVideoCodec": "视频编码器（例如 x265）",
  "settings.renameTokenAudioCodec": "音频编码器（例如 DTS）",
  "settings.renameTokenAudioChannels": "音频声道（例如 5.1）",
  "settings.renameTokenAudioLanguages": "音轨语言（例如 JPN+ENG）",
  "settings.renameTokenVideoBitDepth": "视频位深（例如 10）",
  "settings.renameTokenSeason": "季号",
  "settings.renameTokenSeasonOrder": "季序（叙事位置）",
  "settings.renameTokenSeasonName": "社区编号下的季名",
  "settings.renameTokenEpisode": "集号",
  "settings.renameTokenAbsoluteEpisode": "绝对集号",
  "settings.renameTokenEpisodeTitle": "集标题",
  "settings.renameTokenGroup": "发布组",
  "settings.renameTokenExt": "文件扩展名",
  "settings.renameValidationUnmatchedOpen": "未匹配的左括号 '{'",
  "settings.renameValidationUnmatchedClose": "未匹配的右括号 '}'",
  "settings.renameValidationUnknownToken": "未知标记：{{token}}",
  "settings.renameValidationInvalidPadding":
    "数字填补补零必须为 0 到 240 之间的 ASCII 整数：{{padding}}",
  "settings.renameValidationInvalidFilter": "无效的标记筛选条件：{{filter}}",
  "settings.folderValidationUnknownToken":
    "文件夹模板支持 {title}、{year} 和外部 ID 标记。无效标记：{{token}}",
  "settings.folderValidationEmpty": "文件夹名称不可为空。",
  "settings.folderValidationLeafTitleToken":
    "模板中的最后一个文件夹必须包含标题或外部 ID 标记",
  "settings.folderValidationIllegalCharacter":
    "文件夹模板包含非法的文件系统字符：{{character}}",
  "settings.renameValidationEmpty": "重命名模板不能为空",
  "settings.renameValidationInvalidOptionalGroup": "无效的选用分组语法。",
  "settings.renameValidationNestedOptionalGroup": "不支持巢状选用分组。",
  "settings.renameValidationUnsupportedOptionalFallback":
    "选用后备回退语法不受支持。",
  "settings.mediaSettingsSaved": "媒体设置已保存。",
  "rename.previewButton": "预览重命名",
  "rename.previewing": "预览中…",
  "rename.applyButton": "应用重命名",
  "rename.applying": "应用中…",
  "rename.currentPath": "当前的",
  "rename.proposedPath": "建议的",
  "rename.planSummary":
    "{{total}} 项，{{renamable}} 可重命名，{{noop}} 无变化，{{conflicts}} 冲突，{{errors}} 错误",
  "rename.noRenamableFiles": "没有文件需要重新命名。",
  "rename.blockedFiles":
    "{{count}} 个文件无法重新命名，将阻止此作品进行重新命名。",
  "rename.sampleNote":
    "显示需重新命名的 {{renamable}} 个文件中的前 {{shown}} 个。",
  "settings.sectionTitle": "设置 • {{section}}",
  "settings.verificationDepthHelp":
    "Scryer 在动源文件之前，对复制出的文件核对得有多严格。",
  "settings.verificationDepthLabel": "校验深度",
  "settings.verificationDepthFull": "完整回读",
  "settings.verificationDepthFullHelp":
    "完整回读副本，并与复制过程中计算的校验和比对。",
  "settings.verificationDepthQuick": "快速检查（默认）",
  "settings.verificationDepthQuickHelp":
    "比对文件大小以及首尾抽样内容。更快，但保证更弱。",
  "settings.verificationDepthSaved": "校验深度已保存。",
  "settings.uiSaved": "已保存界面设置。",
  "settings.generalPlaceholder": "配置语言和其他全局偏好设置。",
  "settings.dateTimeFormatLabel": "日期与时间格式",
  "settings.dateTimeFormatLocale": "遵循浏览器语系",
  "settings.dateTimeFormatIso24h": "ISO 8601 (24 小时制)",
  "settings.dateTimeFormatHelp": "选择界面中时间戳记与日期的显示格式。",
  "settings.historyRetentionTitle": "历史保留",
  "settings.historyRetentionHelp":
    "这会保留 Scryer 面向用户的历史记录和审计轨迹。更改将在下一次清理运行时生效。",
  "settings.historyRetentionExternalHelp":
    "采集临时数据的运行级清理仍会继续执行，并且此设置不控制 SABnzbd、NZBGet 或 Weaver 保留的历史记录。",
  "settings.featuresHeader": "功能",
  "settings.languageAndFormatTitle": "语言和格式",
  "settings.apiExplorerLabel": "API 探索器",
  "settings.apiExplorerHelp": "在 Web UI 中启用互动式 GraphQL API 探索器分页。",
  "apiExplorer.accessMode": "访问身分",
  "apiExplorer.renameTab": "重新命名分页",
  "apiExplorer.tabName": "分页名称",
  "apiExplorer.apiKey": "API 密钥",
  "apiExplorer.oauth": "OAuth 应用程序",
  "apiExplorer.apiKeyHelp":
    "具备您的应用程序与媒体库权限，但无互动式账号访问权。无法使用订阅。",
  "apiExplorer.oauthHelp":
    "仅具备您的媒体库权限。无法访问应用程序设置与账号操作。",
  "apiExplorer.sessionHelp": "使用您当前的登录阶段。无需证书或客户端设置。",
  "settings.experimentalFeaturesLabel": "启用实验性功能",
  "settings.experimentalFeaturesHelp":
    "显示仍在为此实例上的所有人完善的功能：在媒体库和根目录之间移动条目，以及生命周期规则。",
  "settings.discoveryCountryLabel": "发现所用国家/地区",
  "settings.discoveryCountryHelp":
    "用于获取发现列表和标题观看渠道的国家/地区。更改后会刷新发现。",
  "settings.discoveryCountrySearch": "搜索国家/地区...",
  "settings.discoveryCountryNoMatch": "未找到国家/地区",
  "settings.discoveryCountryLoadFailed":
    "无法加载发现所用的国家/地区。请重新加载页面后重试。",
  "settings.discoveryCountrySaveFailed": "发现所用的国家/地区未保存。",
  "settings.personalizedDiscoveryLabel": "个性化发现",
  "settings.personalizedDiscoveryHelp":
    "将你的媒体库摘要发送到元数据网关，让发现页可以根据你拥有的内容推荐条目。观看数据绝不会发送到网关：你和你的用户观看的内容只保留在你的服务器上。关闭后，发现页仅使用公共信息流。",
  "settings.hiddenSubsystemsLabel": "功能",
  "settings.hiddenSubsystemsHelp":
    "关闭这里没人使用的功能，它会从所有人的菜单和搜索中移除。这只改变显示的内容：已设置的一切会继续运行，不会删除任何内容。转码是例外：关闭后，新的工作节点无法请求连接，Scryer 也不会在本地网络上广播自己。开启转码会打开工作节点所连接的端口；关闭转码后，该端口要到 Scryer 重启时才会关闭。",
  "settings.localNetworkAnnounceLabel": "在本地网络上广播 Scryer",
  "settings.localNetworkAnnounceHelp":
    "另一台电脑上的转码应用便可找到此 Scryer 并提供其 URL。仅在转码开启时生效。Docker 中的 Scryer 通常无法以这种方式找到，请改为在应用中输入其 URL。",
  "settings.adultContentAllowedLabel": "允许成人内容",
  "settings.adultContentAllowedHelp":
    "允许每位用户自行选择是否在探索和搜索中显示成人作品。在用户也于自己的个人资料中开启之前，不会向任何人显示。已拥有的作品不受影响。",
  "settings.disabledFacetsLabel": "媒体类型",
  "settings.disabledFacetsHelp":
    "为所有人关闭某个媒体类型。它会从导览、探索、搜索与选择器中消失，其搜索、扫描与刷新也会停止。已拥有的作品仍可访问。",
  "settings.disabledFacetsLastEnabled": "至少必须保持一种媒体类型开启。",
  "settings.thediscdbLookupLabel": "向 TheDiscDB 查询 Blu-ray 上哪个标题是正片",
  "settings.thediscdbLookupHelp":
    "当自动导入的是 Blu-ray 光盘文件夹时，Scryer 会把根据光盘视频文件大小生成的指纹发送给第三方服务 TheDiscDB，以确定哪个标题是正片。不会发送有关媒体库或光盘的其他任何信息。",
  "settings.srrdbFilenameRecoveryLabel": "通过 srrdb.com 恢复混淆的文件名",
  "settings.srrdbFilenameRecoveryHelp":
    "当来自 SABnzbd 或 NZBGet 的自动导入包含名称被混淆的视频文件时，Scryer 会将每个文件的 CRC-32 校验和与大小发送到第三方服务 srrdb.com，以查询原始文件名。不会发送有关你的媒体库或该文件的其他任何信息。磁盘上的文件永远不会被重命名。",
  "discovery.personalizedDisabled": "此实例已关闭个性化发现。",
  "discovery.browseBy.action": "动作",
  "discovery.browseBy.adventure": "冒险",
  "discovery.browseBy.comedy": "喜剧",
  "discovery.browseBy.crime": "犯罪",
  "discovery.browseBy.documentary": "纪录片",
  "discovery.browseBy.drama": "剧情",
  "discovery.browseBy.family": "家庭",
  "discovery.browseBy.fantasy": "奇幻",
  "discovery.browseBy.history": "历史",
  "discovery.browseBy.horror": "恐怖",
  "discovery.browseBy.mystery": "悬疑",
  "discovery.browseBy.romance": "爱情",
  "discovery.browseBy.science-fiction": "科幻",
  "discovery.browseBy.thriller": "惊悚",
  "discovery.browseBy.war": "战争",
  "discovery.browseBy.western": "西部",
  "discovery.browseBy.sports": "运动",
  "discovery.browseBy.supernatural": "超自然",
  "discovery.browseBy.coming-of-age": "成长",
  "discovery.browseBy.found-family": "羁绊家人",
  "discovery.browseBy.revenge": "复仇",
  "discovery.browseBy.heist": "抢案",
  "discovery.browseBy.time-travel": "时空旅行",
  "discovery.browseBy.dystopia": "反乌托邦",
  "discovery.browseBy.cyberpunk": "赛博庞克",
  "discovery.browseBy.superhero": "超级英雄",
  "discovery.browseBy.vampire": "吸血鬼",
  "discovery.browseBy.zombie": "僵尸",
  "discovery.browseBy.survival": "生存",
  "discovery.browseBy.space": "太空",
  "discovery.browseBy.detective": "侦探",
  "discovery.browseBy.organized-crime": "组织犯罪",
  "discovery.browseBy.period-drama": "古装剧",
  "discovery.browseBy.psychological": "心理",
  "discovery.browseBy.mythology": "神话",
  "discovery.browseBy.isekai": "异世界",
  "discovery.browseBy.mecha": "机甲",
  "discovery.browseBy.martial-arts": "武术",
  "discovery.browseBy.music": "音乐",
  "discovery.browseBy.workplace": "职场",
  "discovery.browseBy.medical": "医疗",
  "discovery.browseBy.military": "军事",
  "discovery.browseBy.spy": "间谍",
  "discovery.browseBy.royal-politics": "宫廷权谋",
  "discovery.browseBy.first-love": "初恋",
  "discovery.browseBy.forbidden-love": "禁忌之恋",
  "discovery.browseBy.lgbtq": "LGBTQ+",
  "discovery.browseBy.samurai": "武士",
  "discovery.browseBy.magical-girl": "魔法少女",
  "discovery.browseBy.genreHeading": "依类型浏览",
  "discovery.browseBy.themeHeading": "依主题浏览",
  "discovery.browseBy.titleCount": "{{count}} 个作品",
  "discovery.railScroll.right": "{{heading}}：向右卷动",
  "discovery.railScroll.left": "{{heading}}：向左卷动",
  "discovery.section.seeAll": "查看全部",
  "discovery.section.seeAllLabel": "查看全部：{{section}}",
  "discovery.section.backToDiscovery": "返回探索",
  "discovery.section.titleCount": "{{count}} 个作品",
  "discovery.section.sortLabel": "排序方式",
  "discovery.section.sort.relevance": "相关性",
  "discovery.section.sort.popularity": "热门程度",
  "discovery.section.sort.rating": "评分",
  "discovery.section.sort.releaseDate": "发布日期",
  "discovery.section.sort.title": "标题",
  "discovery.section.hideOwned": "隐藏已拥有",
  "discovery.section.hideRequested": "隐藏已请求",
  "discovery.section.empty": "没有符合这些筛选条件的作品。",
  "discovery.section.loadMore": "加载更多",
  "discovery.panel.inLibrary": "已在你的媒体库中",
  "discovery.panel.watchTrailer": "观看预告片",
  "discovery.panel.trailer": "预告片",
  "discovery.panel.playTrailer": "播放 {{title}} 的预告片",
  "discovery.panel.openTrailer": "在新标签页中打开",
  "discovery.panel.noTrailer": "此标题暂无预告片信息。",
  "discovery.panel.noWatchOffers":
    "您所在的国家/地区暂无流媒体、租借或购买信息。",
  "discovery.panel.noCast": "此标题暂无演员信息。",
  "discovery.panel.mediaFailed": "无法加载演员、预告片和观看渠道。",
  "discovery.panel.relatedFailed": "无法加载相似标题。",
  "discovery.panel.noRelated": "暂无已知的相似标题。",
  "discovery.panel.becauseOf": "因 {{titles}} 而推荐",
  "discovery.panel.partOfCollection": "属于 {{collection}}",
  "discovery.panel.detailFailed": "无法加载此标题的更多信息。",
  "discovery.panel.seasonCount": "{{count}} 季",
  "discovery.panel.titleUnavailable": "发现中暂无此标题的详细信息。",
  "discovery.panel.collectionFilms": "{{collection}} 的其他影片",
  "discovery.panel.collectionFilmsFailed": "无法加载其他影片。",
  "discovery.panel.whereToWatch": "观看渠道",
  "discovery.panel.watchStream": "流媒体",
  "discovery.panel.watchRent": "租赁",
  "discovery.panel.watchBuy": "购买",
  "discovery.panel.watchAttribution": "播放渠道数据来自 JustWatch。",
  "discovery.section.preferenceSaveFailed": "无法保存格状检视偏好设置。",
  "discovery.section.becauseYouWatched": "因为你看过《{{title}}》",
  "discovery.section.fromYourWatchlist": "来自你的待看清单",
  "discovery.section.almostComplete": "即将完整",
  "discovery.section.nextAnimeSeason": "下季新番",
  "discovery.section.mostAnticipatedAnime": "最受期待的动画",
  "discovery.section.popularInAnime": "热门动画",
  "discovery.section.thisSeasonInAnime": "本季新番",
  "discovery.section.comingSoonMovies": "即将上映电影",
  "discovery.section.comingSoonSeries": "即将播出剧集",
  "discovery.section.topRatedForYou": "为您推荐高分",
  "discovery.section.topRated": "最高评分",
  "discovery.section.recommended": "推荐",
  "discovery.notInterested": "不感兴趣",
  "discovery.topReason.directRelation": "与媒体库相关",
  "discovery.topReason.audienceOverlap": "粉丝也在看",
  "discovery.topReason.sameCollection": "同一合集",
  "discovery.topReason.sharedCollectionOrCreators": "相同创作者或合集",
  "discovery.topReason.similarTaste": "符合口味",
  "discovery.topReason.sharedGenresAndTags": "类型和标签相近",
  "discovery.topReason.similarStory": "剧情相似",
  "discovery.topReason.popular": "热门",
  "discovery.topReason.charting": "登上榜单",
  "discovery.topReason.newRelease": "新发行",
  "discovery.topReason.curated": "精选片单",
  "discovery.hiddenTitles": "已隐藏作品",
  "discovery.showHidden": "显示已隐藏",
  "discovery.dismissedToast": "不会再向你推荐“{{name}}”。",
  "discovery.undo": "撤销",
  "discovery.dismissFailed": "无法隐藏该作品。",
  "discovery.restore": "恢复",
  "discovery.restoreTitle": "恢复 {{name}}",
  "discovery.restoreAll": "全部恢复",
  "discovery.restoreFailed": "无法恢复该作品。",
  "discovery.hiddenTitlesDescription":
    "你标记为不感兴趣的作品。恢复后可能会再次推荐。",
  "discovery.hiddenTitlesEmpty": "你没有隐藏任何作品。",
  "discovery.hiddenTitlesFailed": "无法加载已隐藏的作品。",
  "discovery.hideWatched": "隐藏我看过的内容",
  "discovery.hideWatchedHelp":
    "在已关联的媒体服务器上看完的电影不会出现在你的个人推荐中。",
  "discovery.refusal.dismissalTargetUnknown": "该作品已不在探索中。",
  "discovery.refusal.dismissalBatchTooLarge":
    "一次选择的作品过多，请减少数量。",
  "discovery.updatePending": "等待更新",
  "discovery.updatePendingHint": "新的媒体库变更将在下次同步后显示。",
  "discovery.rail.becauseYouLike.action": "因为你喜欢动作",
  "discovery.rail.becauseYouLike.adventure": "因为你喜欢冒险",
  "discovery.rail.becauseYouLike.comedy": "因为你喜欢喜剧",
  "discovery.rail.becauseYouLike.crime": "因为你喜欢犯罪",
  "discovery.rail.becauseYouLike.documentary": "因为你喜欢纪录片",
  "discovery.rail.becauseYouLike.drama": "因为你喜欢剧情",
  "discovery.rail.becauseYouLike.family": "因为你喜欢家庭作品",
  "discovery.rail.becauseYouLike.fantasy": "因为你喜欢奇幻",
  "discovery.rail.becauseYouLike.history": "因为你喜欢历史",
  "discovery.rail.becauseYouLike.horror": "因为你喜欢恐怖",
  "discovery.rail.becauseYouLike.mystery": "因为你喜欢悬疑",
  "discovery.rail.becauseYouLike.romance": "因为你喜欢爱情",
  "discovery.rail.becauseYouLike.science-fiction": "因为你喜欢科幻",
  "discovery.rail.becauseYouLike.thriller": "因为你喜欢惊悚",
  "discovery.rail.becauseYouLike.war": "因为你喜欢战争故事",
  "discovery.rail.becauseYouLike.western": "因为你喜欢西部片",
  "discovery.rail.becauseYouLike.sports": "因为你喜欢体育故事",
  "discovery.rail.becauseYouLike.supernatural": "因为你喜欢超自然",
  "discovery.rail.becauseYouLike.coming-of-age": "因为你喜欢成长故事",
  "discovery.rail.becauseYouLike.found-family": "因为你喜欢拟家庭故事",
  "discovery.rail.becauseYouLike.revenge": "因为你喜欢复仇故事",
  "discovery.rail.becauseYouLike.heist": "因为你喜欢劫案",
  "discovery.rail.becauseYouLike.time-travel": "因为你喜欢时间旅行",
  "discovery.rail.becauseYouLike.dystopia": "因为你喜欢反乌托邦",
  "discovery.rail.becauseYouLike.cyberpunk": "因为你喜欢赛博朋克",
  "discovery.rail.becauseYouLike.superhero": "因为你喜欢超级英雄",
  "discovery.rail.becauseYouLike.vampire": "因为你喜欢吸血鬼",
  "discovery.rail.becauseYouLike.zombie": "因为你喜欢丧尸",
  "discovery.rail.becauseYouLike.survival": "因为你喜欢生存故事",
  "discovery.rail.becauseYouLike.space": "因为你喜欢太空冒险",
  "discovery.rail.becauseYouLike.detective": "因为你喜欢侦探故事",
  "discovery.rail.becauseYouLike.organized-crime": "因为你喜欢有组织犯罪",
  "discovery.rail.becauseYouLike.period-drama": "因为你喜欢古装剧",
  "discovery.rail.becauseYouLike.psychological": "因为你喜欢心理故事",
  "discovery.rail.becauseYouLike.mythology": "因为你喜欢神话",
  "discovery.rail.becauseYouLike.isekai": "因为你喜欢异世界",
  "discovery.rail.becauseYouLike.mecha": "因为你喜欢机甲",
  "discovery.rail.becauseYouLike.martial-arts": "因为你喜欢武术",
  "discovery.rail.becauseYouLike.music": "因为你喜欢音乐故事",
  "discovery.rail.becauseYouLike.workplace": "因为你喜欢职场故事",
  "discovery.rail.becauseYouLike.medical": "因为你喜欢医疗剧",
  "discovery.rail.becauseYouLike.military": "因为你喜欢军旅故事",
  "discovery.rail.becauseYouLike.spy": "因为你喜欢间谍故事",
  "discovery.rail.becauseYouLike.royal-politics": "因为你喜欢宫廷权谋",
  "discovery.rail.becauseYouLike.first-love": "因为你喜欢初恋故事",
  "discovery.rail.becauseYouLike.forbidden-love": "因为你喜欢禁忌之恋",
  "discovery.rail.becauseYouLike.lgbtq": "因为你喜欢 LGBTQ+ 故事",
  "discovery.rail.becauseYouLike.samurai": "因为你喜欢武士",
  "discovery.rail.becauseYouLike.magical-girl": "因为你喜欢魔法少女",
  "settings.keepHistoryForever": "永久保留历史记录",
  "settings.historyRetentionDaysHeader": "历史记录保留时长",
  "settings.historyRetentionDaysSuffix": "天",
  "settings.securitySessionDurationSuffix": "天",
  "settings.generalSaved": "已保存一般设置。",
  "settings.historyRetentionValidation":
    "除非永久保留历史记录，否则历史保留天数必须至少为 1。",
  "settings.imageCacheTitle": "图片缓存",
  "settings.imageCacheMaxSizeLabel": "缓存大小上限",
  "settings.imageCacheMbSuffix": "MiB",
  "settings.imageCacheEnvOverride": "由环境变量覆写",
  "settings.imageCacheMaxSizeValidation": "缓存大小上限必须是正整数。",
  "settings.clearImageCache": "清除图片缓存",
  "settings.clearingImageCache": "正在清除图片缓存…",
  "settings.imageCacheClearQueued": "已排入清除图片缓存作业。",
  "settings.pluginHttpTrustTitle": "插件 HTTP CA 证书",
  "settings.pluginHttpTrustAdvancedLabel": "进阶 TLS 设置",
  "settings.pluginHttpTrustStoredCount": "已保存 {{count}} 个自订证书",
  "settings.pluginHttpTrustDescription":
    "上传自订 CA 证书，以允许插件通过 HTTPS 连接至具有自签证书的内部服务。",
  "settings.pluginHttpTrustWarningTitle": "证书信任警告",
  "settings.pluginHttpTrustWarningBody":
    "信任未验证的根证书可能会使您的连接暴露于中间人攻击之中。请仅添加受信任的 CA 证书。",
  "settings.pluginHttpTrustUploadButton": "上传证书",
  "settings.pluginHttpTrustClearButton": "清除所有自订证书",
  "settings.pluginHttpTrustEmpty": "尚未设置任何自订 CA 证书。",
  "settings.pluginHttpTrustEntryLabel": "证书项目",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "上传内容中缺少有效的 PEM 证书。",
  "settings.pluginHttpTrustUploadTrailingText":
    "证书数据后方包含无法识别的文字。",
  "settings.pluginHttpTrustUploadInvalidCertificate": "无效的 X.509 证书。",
  "settings.pluginHttpTrustUploadReadError": "读取证书文件失败。",
  "settings.languageChangeTitle": "更改语言",
  "settings.languageChangeWarning":
    "更改为 {{language}} 将以新语言重新下载库中所有标题的元数据（名称、描述、排序标题）。这可能需要几分钟的时间，具体取决于您的库大小。界面将立即改变。",
  "settings.languageChangeConfirm": "更改语言",
  "settings.metadataRehydrationStarted": "元数据补充开始。标题将在后台更新。",
  "settings.metadataLanguageMismatch":
    "标题和简介当前以此语言获取：{{current}}",
  "settings.metadataLanguageApply": "将{{language}}用于元数据",
  "theme.label": "主题",
  "theme.light": "浅色",
  "theme.dark": "深色",
  "theme.system": "系统",
  "search.globalPlaceholder": "搜索电影、剧集、动漫和设置…",
  "search.globalPlaceholderNoLibrary": "搜索电影、剧集、动漫、设置和操作…",
  "search.overlayPlaceholder": "搜索电影、剧集、动漫、媒体库和导航…",
  "search.overlayPlaceholderNoLibrary": "搜索电影、剧集、动漫、设置和操作…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "全局搜索",
  "search.subtitle": "搜索电影、剧集、动漫、媒体库和导航。",
  "search.subtitleNoLibrary": "搜索电影、剧集、动漫、设置和操作。",
  "search.subtitleWithQuery": "“{{query}}”的结果",
  "search.statusLoading": "正在搜索“{{query}}”…",
  "search.statusResultOne": "“{{query}}”的 1 个结果",
  "search.statusResultOther": "“{{query}}”的 {{count}} 个结果",
  "search.statusNoResults": "没有匹配“{{query}}”的结果",
  "search.tabAll": "全部",
  "search.tabLibrary": "媒体库中",
  "search.inLibrary": "媒体库中",
  "search.actionsAndSettings": "操作和设置",
  "search.alreadyInCollection": "已在你的收藏中",
  "search.resultCountOne": "1 个结果",
  "search.resultCountOther": "{{count}} 个结果",
  "search.monitored": "已监控",
  "search.unmonitored": "未监控",
  "search.view": "查看",
  "search.viewAll": "查看全部",
  "search.add": "添加",
  "search.addToAnotherLibrary": "添加到另一个媒体库",
  "search.requestForAnotherLibrary": "为另一个媒体库请求",
  "search.chooseLibraryToView": "选择在哪个媒体库中查看 {{name}}",
  "search.footerTip": "找不到？试试其他关键词或检查你的索引器。",
  "search.searchTips": "搜索提示",
  "search.tipTitles": "按电影、剧集、动漫标题、目录、设置项或操作名称搜索。",
  "search.tipTitlesNoLibrary": "按电影、剧集、动漫标题、设置项或操作名称搜索。",
  "search.tipTabs": "使用标签将结果缩小到媒体库、导航或某个目录类型。",
  "search.tipTabsNoLibrary": "使用标签将结果缩小到导航或某个目录类型。",
  "search.tipIndexers":
    "在索引器中查找元数据结果之外的标题前，先尝试更宽泛的词。",
  "search.noMatchesFor": "没有匹配“{{query}}”的结果",
  "search.emptyHint": "试试其他电影、剧集、动漫、目录名称、设置项或操作。",
  "search.emptyHintNoLibrary": "试试其他电影、剧集、动漫、设置项或操作。",
  "search.minimumQueryTitle": "继续输入",
  "search.minimumQueryHint": "输入至少 2 个字符以搜索媒体库和元数据。",
  "search.minimumQueryHintNoLibrary": "输入至少 2 个字符以搜索元数据。",
  "search.noCatalogMatches": "暂无已管理的目录匹配。",
  "search.noMetadataMatches": "此部分暂无元数据匹配。",
  "search.alreadyCataloged": "已在目录中",
  "search.cataloged": "已入目录",
  "search.unavailable": "不可用",
  "search.configureAdd": "配置添加选项",
  "search.request": "请求",
  "search.requesterPrompt": "搜索想看的内容…",
  "search.requesterHint": "输入片名中的至少 2 个字符，然后请求你想看的内容。",
  "search.requesterNoMatches": "找不到？请检查拼写或尝试其他片名。",
  "search.requesting": "请求中…",
  "search.addConfigLibrary": "媒体库",
  "search.addConfigQualityProfile": "质量配置",
  "search.addConfigRootFolder": "根文件夹",
  "search.addConfigSeasonFolder": "季文件夹",
  "search.addConfigMinAvailabilityNoReleaseDate":
    "尚不知道发布日期。自动搜索会等到有日期时才开始。",
  "search.addConfigMonitorType": "监控类型",
  "search.addConfigNoQualityProfiles": "未配置质量配置。",
  "search.seasonFolder.enabled": "启用",
  "search.seasonFolder.disabled": "禁用",
  "search.monitorType.monitored": "已监控",
  "search.monitorType.unmonitored": "未监控",
  "search.monitorType.futureEpisodes": "未来集数",
  "search.monitorType.missingAndFutureEpisodes": "缺失 + 未来集数",
  "search.monitorType.allEpisodes": "所有集数",
  "search.monitorType.firstSeason": "第一季",
  "search.monitorType.pilot": "试播集",
  "search.monitorType.allSeasonPilots": "每季第一集",
  "search.monitorType.none": "无",
  "search.monitorType.advanced": "进阶",
  "monitorSelection.seasons": "季度",
  "monitorSelection.seriesMovies": "剧集关联电影",
  "monitorSelection.specials": "特别篇",
  "monitorSelection.season": "第 {{number}} 季",
  "monitorSelection.seasonNamed": "第 {{number}} 季：{{name}}",
  "monitorSelection.selectAll": "全选",
  "monitorSelection.clear": "清除",
  "monitorSelection.retry": "重试",
  "monitorSelection.loading": "正在加载季度…",
  "monitorSelection.loadFailed": "无法加载此作品的季度。",
  "monitorSelection.noSeasons": "此作品未返回任何季度。",
  "monitorSelection.unavailable":
    "进阶监控需要 TVDB 相符项目，但此结果中没有。",
  "monitorSelection.emptyHint": "请至少选择一个季度或关联电影。",
  "monitorSelection.summaryPrefix": "已请求：{{selection}}",
  "monitorSelection.summaryMovies": "电影：{{movies}}",
  "search.adding": "添加中…",
  "search.facetMovie": "电影",
  "search.facetSeries": "剧集",
  "search.facetAnime": "动漫",
  "search.metadataSearch": "元数据搜索",
  "toast.catalogAdded": "已添加到目录",
  "toast.catalogAddedAutoSearch": "已加入自动搜索队列。",
  "toast.releaseGrabbed": "已抓取发布版本",
  "toast.titleImported": "作品已导入",
  "toast.viewInCatalog": "在目录中查看",
  "toast.viewInActivity": "在活动中查看",
  "label.back": "返回",
  "label.close": "关闭",
  "label.copy": "复制",
  "label.copied": "已复制",
  "label.dismiss": "关闭",
  "pwa.offline": "您处于离线状态。部分功能可能不可用。",
  "pwa.updateAvailable": "Scryer 新版本已就绪。重新加载页面即可使用。",
  "pwa.reload": "重新加载",
  "pwa.installApp": "安装 Scryer",
  "pwa.iosInstallHint": "点击共享按钮并选择“添加到主屏幕”进行安装。",
  "smgUpgrade.deprecatedTitle": "建议更新 Scryer",
  "smgUpgrade.deprecatedBody":
    "此 Scryer 版本即将停止支持。请尽速升级以继续使用 Scryer。",
  "smgUpgrade.blockedTitle": "需要更新 Scryer",
  "smgUpgrade.blockedBody":
    "此 Scryer 版本已不再受支持。请立即升级以继续使用 Scryer。",
  "smgUpgrade.minimumVersion": "最低支持版本：{{version}}",
  "smgUpgrade.deadline": "支持截止日期：{{date}}",
  "smgUpdate.title": "有可用的 Scryer 更新",
  "smgUpdate.body": "您当前的版本为 {{current}}。最新版本为 {{latest}}。",
  "smgUpdate.releaseNotes": "版本说明",
  "title.addAndQueue": "添加标题并加入队列",
  "title.addToCatalog": "添加到目录",
  "title.name": "标题名称",
  "title.namePlaceholder": "通过标题搜索 TVDB",
  "title.facet": "类型",
  "title.manageMovies": "管理电影",
  "title.manageSeries": "管理剧集",
  "title.manageAnime": "管理动漫",
  "title.monitored": "已监控",
  "title.unmonitored": "未监控",
  "title.ended": "已完结",
  "title.continuing": "仍在继续",
  "title.upcoming": "即将播出",
  "title.backToFacet": "返回 {{facet}}",
  "title.notFound": "未找到该标题。",
  "title.noPoster": "无海报",
  "title.addedAt": "添加于 {{date}}",
  "title.monitorAction": "监控",
  "title.unmonitorAction": "取消监控",
  "title.renameAction": "重新命名",
  "title.moveAction": "移动",
  "title.filterPlaceholder": "过滤管理的标题",
  "title.loading": "未加载数据",
  "title.noManaged": "此部分没有标题。",
  "title.statusTemplate": "已加载 {{count}} 个标题。",
  "title.contextPanelTitle": "标题详情",
  "title.contextTitleList": "作品列表",
  "title.contextListDisclosure": "列表",
  "title.showTitleList": "显示列表",
  "title.sortBy": "排序方式",
  "title.sortAscending": "递增",
  "title.sortDescending": "递减",
  "title.sameFilmAsSeriesMovie": "也作为剧集 {{titles}} 的电影追踪。",
  "title.sameFilmAsMovieTitle": "也作为电影追踪：{{titles}}。",
  "title.sameFilmBeforeAdd": "已作为剧集 {{titles}} 的电影追踪。",
  "title.sameFilmMarker": "也作为电影追踪",
  "title.hideTitleList": "隐藏列表",
  "title.contextForYouTitle": "从你的资料库推荐",
  "title.contextForYouTop": "热门",
  "title.contextPopular": "热门",
  "title.contextForYouTopMoviesThisWeek": "本周热门电影",
  "title.contextForYouTopSeriesThisWeek": "本周热门剧集",
  "title.contextForYouTopAnimeThisWeek": "本周热门动画",
  "title.contextForYouGenre": "因为你喜欢 {{genre}}",
  "title.contextForYouTag": "因为您喜欢 {{tag}}",
  "title.contextForYouAcclaimed": "好评佳作 - 不在您的媒体库中",
  "title.contextForYouCompleteCollection": "补齐系列作品",
  "title.contextForYouReasonTop": "高契合度媒体库配对",
  "title.contextForYouReasonWeekly": "每周媒体库热度推荐",
  "title.contextForYouReasonGenre": "符合您的 {{genre}} 偏好书架",
  "title.contextForYouReasonTag": "符合您的 {{tag}} 标签架",
  "title.contextForYouReasonAcclaimed": "高评价且不在您的媒体库中",
  "title.contextForYouReasonCollection": "您已拥有之合辑的一部分",
  "title.contextForYouEmptyTitle": "还没有推荐",
  "title.contextForYouEmptyBody": "添加或扫描标题以构建此资料库视图。",
  "title.topBilledCast": "主要演员",
  "title.dubCast": "配音演员",
  "title.dubCastLanguage": "语言",
  "title.contextMoreLikeThis": "相似标题",
  "title.contextBlockedReleases": "已封锁的发布版本",
  "title.clearBlockedRelease": "从封锁名单中移除 {{releaseName}}",
  "title.clearBlockedReleaseHint": "从封锁名单中移除此版本，以便再次抓取",
  "title.markedBadFile": "已标记为不良",
  "title.badFileEntry": "不良文件（{{size}}）",
  "title.unmarkBadFile": "取消将 {{releaseName}} 标记为不良文件",
  "title.unmarkBadFileAction": "取消不良标记",
  "title.unmarkBadFileHint": "取消此文件的标记，让相同内容可以再次导入。",
  "title.contextAdded": "已添加",
  "title.columns": "直栏",
  "title.toggleColumns": "切换字段显示",
  "title.table.groupCore": "核心",
  "title.table.groupRatings": "评分",
  "title.table.groupMedia": "媒体",
  "title.table.groupOperational": "运作",
  "title.table.facet": "类型",
  "title.table.library": "媒体库",
  "title.table.monitored": "已监控",
  "title.table.qualityTier": "质量",
  "title.table.profile": "配置",
  "title.table.episodes": "剧集",
  "title.table.year": "年份",
  "title.table.runtime": "片长",
  "title.table.avgRuntime": "平均片长",
  "title.table.episodeProgressTooltip": "{{owned}} / {{total}} 集",
  "title.table.episodeProgressExpectedTooltip":
    "{{onDisk}} / {{expected}} 集（共 {{total}} 集）",
  "title.table.status": "状态",
  "title.table.root": "根目录",
  "title.table.popularity": "热门度",
  "title.table.resolution": "分辨率",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "音讯编码",
  "title.table.size": "大小",
  "title.viewModeToggle": "视图模式",
  "title.viewModeCompact": "紧凑",
  "title.viewModePosterTable": "列表",
  "title.viewModePoster": "海报视图",
  "title.viewModeGraph": "图谱视图",
  "libraryGraph.regionLabel": "媒体库图谱",
  "libraryGraph.resetView": "适配图谱",
  "libraryGraph.clustersLabel": "聚类",
  "libraryGraph.clusterAroundTitle": "{{title}} 周边",
  "libraryGraph.unplaced": "未归类的作品",
  "libraryGraph.collapsedCluster": "{{name}}（{{count}} 部作品）",
  "libraryGraph.linkedBy": "关联原因",
  "libraryGraph.empty": "此视图中的作品尚未进入媒体库图谱。",
  "libraryGraph.edgeKind.semantic": "相似",
  "libraryGraph.edgeKind.sequel": "续集",
  "libraryGraph.edgeKind.prequel": "前传",
  "libraryGraph.edgeKind.coWatch": "常被一起观看",
  "libraryGraph.edgeKind.relation": "相关",
  "libraryGraph.edgeKind.affinity": "共同兴趣：{{label}}",
  "libraryGraph.edgeKind.sharedTaste": "共同兴趣",
  "libraryGraph.edgeKind.other": "已关联",
  "libraryGraph.edgeKind.recommendation": "推荐",
  "libraryGraph.notBuilt": "媒体库图谱尚未生成。",
  "libraryGraph.builtByDiscoverySync": "图谱由“探索同步”任务生成。",
  "discovery.refusal.neighborTargetKeyUnsupported": "无法进一步探索此作品。",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "此作品与该媒体库的媒体类型不符，无法在此探索。",
  "libraryGraph.moreLikeThisEmpty": "暂无类似作品。",
  "libraryGraph.backToOverview": "返回概览",
  "libraryGraph.findingMoreLikeThis": "正在查找相似作品…",
  "libraryGraph.reason.recommendedBy": "{{sources}} 推荐",
  "libraryGraph.reason.similarOn": "{{sources}} 相似",
  "libraryGraph.reason.shares": "共同点：{{terms}}",
  "libraryGraph.recommendationGroupsLabel": "推荐分组",
  "libraryGraph.notInLibrary": "不在你的媒体库中",
  "libraryGraph.inLibrary": "在你的媒体库中",
  "libraryGraph.focusedOutsideLibrary": "{{title}}，不在你的媒体库中",
  "libraryGraph.trailLabel": "已探索",
  "libraryGraph.canvasLabel":
    "媒体库图谱。使用方向键在同一聚类的作品间移动，按 Enter 打开。",
  "title.bulkSelectionCount": "已选择 {{count}} 部",
  "title.bulkSelectionPanelTitle": "批次选择",
  "title.bulkEditTitle": "编辑选择的作品",
  "title.bulkEditDescription": "将变更套用至 {{count}} 部选择的作品。",
  "title.bulkDeleteTitle": "删除选择的作品",
  "title.bulkDeleteDescription": "从目录中移除 {{count}} 部选择的作品。",
  "title.bulkRenameTitle": "重新命名选择的作品",
  "title.bulkRenameDescription": "预览并套用 {{count}} 部选择作品的重新命名。",
  "title.selectTitle": "选择 {{name}}",
  "title.menuOpen": "打开",
  "title.menuSelect": "选择",
  "title.menuDeselect": "取消选择",
  "title.menuActionsFor": "{{name}} 的操作",
  "title.selectAllTitles": "全选所有可见作品",
  "title.seasonMonitored": "季度监控中",
  "title.episodeMonitored": "集监控中",
  "title.seriesMovieMonitored": "系列电影监控中",
  "title.deleteFilesOnDisk": "删除磁盘上的文件",
  "title.seasonsAndEpisodes": "季与剧集",
  "title.noTrackedSeasons": "此作品尚未跟踪任何季度。",
  "title.fetchingData": "正在获取数据",
  "title.files": "文件",
  "title.noFilesTracked": "没有已跟踪的文件。",
  "title.noFilesTrackedHint": "运行一次资料库扫描以检测磁盘上的文件。",
  "title.configureRootFoldersHint":
    "扫描此资料库之前，请先在该分面设置中配置根数据文件夹。",
  "title.invalidRootFoldersTitle": "一个或多个根文件夹无效。",
  "title.invalidRootFoldersHint":
    "在执行媒体库扫描之前，请先在分类设置中修正您设置的根文件夹。",
  "title.configureRootFoldersButton": "配置根数据文件夹",
  "title.descriptionUnavailable": "暂无简介。",
  "title.canon": "正传",
  "title.mixed": "混合",
  "title.specials": "特别篇",
  "title.seasonNumber": "第 {{number}} 季",
  "title.episodeRange": "第 {{start}} 集 - 第 {{end}} 集",
  "title.episodeCountOne": "{{count}} 集",
  "title.episodeCountOther": "{{count}} 集",
  "title.contextReleaseSearchSummary":
    "{{releaseCount}} 个发布版本 · 已搜索 {{indexerCount}} 个索引器",
  "title.contextReleaseSearchProgress":
    "{{releaseCount}} 个发布版本 · {{done}}/{{total}} 个索引器",
  "title.contextReleaseSearchSummaryDetailed":
    "{{releaseCount}} 个发布版本 · 已搜索 {{searched}}/{{total}} 个索引器",
  "title.contextReleaseSearchIndexerFailures":
    "{{count}} 个索引器失败：{{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "{{count}} 个索引器已跳过：{{names}}",
  "title.contextReleaseSearchIndexerPartlySearched":
    "{{count}} 个索引器只搜索了部分，已超出查询配额：{{names}}",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}：{{seconds}} 秒后可再次查询",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "已隐藏 {{count}} 个 Usenet 发布，没有已启用的 Usenet 下载客户端：{{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "已隐藏 {{count}} 个 Torrent 发布，没有已启用的 Torrent 下载客户端：{{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "已隐藏 {{count}} 个直接下载发布，没有已启用的 HTTP 下载客户端：{{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "已隐藏 {{count}} 个 Usenet 发布，某个已启用下载客户端的插件未加载：{{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "已隐藏 {{count}} 个 Torrent 发布，某个已启用下载客户端的插件未加载：{{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "已隐藏 {{count}} 个直接下载发布，某个已启用下载客户端的插件未加载：{{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "已隐藏 {{count}} 个发布，没有已启用的下载客户端接受它们：{{names}}",
  "title.noReleasesFound": "未找到 {{name}} 的发布资源。",
  "title.searchNeedsDownloadClientTitle": "搜索需要下载客户端",
  "title.searchNeedsDownloadClientDescription":
    "在此标题页面使用搜索或交互式搜索之前，请先配置至少一个下载客户端。",
  "title.searchNeedsDownloadClientAction": "打开下载客户端",
  "title.qualityProfile": "质量配置",
  "title.rootFolder": "根目录",
  "title.catalogFilters.allRootFolders": "所有根文件夹",
  "title.catalogFilters.selectedCount": "已选择 {{count}} 个",
  "title.catalogFilters.minimumYear": "最低发布年份",
  "title.catalogFilters.maximumYear": "最高发布年份",
  "title.catalogFilters.loadError": "无法刷新筛选选项。",
  "title.catalogFilters.retry": "重试筛选选项",
  "title.defaultRootFolder": "默认（{{path}}）",
  "title.inheritDefault": "继承默认",
  "title.inheritQualityProfile": "继承（{{name}}）",
  "title.monitoredSection": "监控中的 {{facet}}",
  "title.searchReleasesAction": "搜索发布",
  "title.queueLatest": "加入最新队列",
  "search.addConfigRequiredAudio": "必需音频语言",
  "search.addConfigPreferredAudio": "首选音频语言",
  "search.addConfigAudioChoose": "选择语言",
  "search.addConfigAudioRequireNone": "不要求任何语言",
  "search.addConfigInheritLibrary": "继承媒体库设置",
  "title.preferredAudioLanguages": "首选音频语言",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN": "Scryer 无法识别该音频语言。",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "自动备份需要备份密钥。",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "自动备份开启时无法清除自动备份密钥。请先关闭自动备份。",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "无法在同一个请求中取代并清除自动备份密钥。",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "自动备份密钥至少需要 8 个非空白字符。",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID": "备份路径必须是目录。",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE": "无法写入备份路径。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "无法移除此质量配置文件，因为它是全域默认值。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "无法移除此质量配置文件，因为有媒体库允许将它用于请求。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "无法移除此质量配置文件，因为有媒体库正在使用它。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "无法移除此质量配置文件，因为它是某个媒体类型已设置的配置文件。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "无法移除此质量配置文件，因为有待处理的媒体请求正在使用它。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "无法移除此质量配置文件，因为有作品正在使用它。",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "无法同时保存并重设受信任的 Proxy。",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "目录检视字段必须符合已保存的装置类别与媒体类型。",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "受信任的证书组合中没有可读取的 X.509 证书。",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "启用表单登录前，请先变更默认管理员密码。",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "启用表单登录前，请先设置一个已启用的完整管理员登录。",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "每个周期的收敛范围上限至少必须为 1。",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "此媒体类型没有默认媒体库。",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "默认电影可用性必须是 announced、in_cinemas 或 released 之一。",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED": "延迟配置文件 ID 为必填。",
  "error.reason.SETTINGS_DELAY_PROFILE_FACETS_UNREADABLE":
    "无法读取此延迟配置文件所限定的媒体类型。请先选择其媒体类型，再启用配置文件。",
  "error.reason.SETTINGS_DELAY_PROFILE_FACET_INVALID":
    "请仅为此延迟配置文件选择 Scryer 支持的媒体类型。",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "某个延迟配置文件指定了不明的媒体库。",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND": "找不到延迟配置文件。",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "每个下载客户端路由条目都必须指定下载客户端。",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "每个受信任的证书项目都必须恰好包含一个 X.509 证书。",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY": "无法创建备份目录。",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "无法解析受信任证书结尾的 PEM 内容。",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "无法解析受信任证书的 PEM 区块。",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "无法移除备份路径探测档。",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "SCRYER_DISABLE_DEFAULT_ADMIN 为 true 时无法关闭表单登录，因为免登录执行会使用默认的 admin 账号；请先移除该设置并重新启动。",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "纪录保留天数至少必须为 1。",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "图片缓存大小上限至少必须为 1 MiB。",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "每个索引器路由条目都必须指定索引器。",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "语言必须是最多 16 个字母、数字或连字号组成的语言代码。",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED": "您没有此媒体库的访问权。",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND": "找不到媒体库。",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "上限为必填，且必须大于零。",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "至少需要变更一项媒体设置。",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "中继数据语言必须是 eng、spa、fra、deu、ita、por、kor、zho、jpn、nld、ces 或 rus 其中之一。",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "“监控特别篇和 OVA”仅适用于动画媒体库。",
  "error.reason.SETTINGS_MONITOR_SPECIALS_NOT_VALID_FOR_MOVIES":
    "电影不支持监控特别篇。",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "电影表格设置不能包含集数栏。",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "电影可用性设置需要电影媒体库。",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "电影可用性设置需要电影范围。",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "电影上映市场必须是两个字母的 ISO-3166 国家代码。",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "解释器必须是绝对路径，或不含路径分隔符号的指令名称。",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "颜色必须是 #RRGGBB 十六进位色码。",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "密码最小长度至少必须为 8。",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "权限群组无效：其数字群组 ID 超出范围。",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "此设置不从全局继承时，请选择人物志。",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "“导入时写入 .plexmatch”仅适用于剧集和动画。",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "“导入时写入 .plexmatch”仅适用于剧集和动画媒体库。",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED": "必须指定质量配置文件。",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "此设置不从全局继承时，请选择质量配置文件。",
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "有两个质量配置文件 ID 只有大小写不同。",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "此质量配置文件 ID 不明确，因为有配置文件 ID 只有大小写不同。",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "质量配置文件 ID 为必填。",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND": "找不到质量配置文件。",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN": "质量配置文件不明。",
  "error.reason.SETTINGS_RECYCLE_BIN_FREE_SPACE_THRESHOLD_OUT_OF_RANGE":
    "回收站的可用空间阈值超出范围。",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "回收站路径不安全，或与受管理的媒体重叠。",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "回收站保留期限必须介于 1 到 3650 天之间。",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "某个请求质量配置文件不明。",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "重新收敛的保底间隔不能为负数。",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED": "根目录路径为必填。",
  "error.reason.SETTINGS_ROOT_REQUIRED": "至少需要一个根目录。",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "季文件夹仅适用于剧集与动漫媒体库。",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "季文件夹模板仅支持剧集与动漫。",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "会话期限必须介于 1 到 365 天之间。",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "此设置值无效。权限遮罩需要 3 或 4 位数的八进位数字。",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "来源为必填。",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "字幕最低分数百分比必须介于 0 到 100 之间。",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "字幕搜索间隔至少必须为 1 小时。",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "字幕同步最大偏移不能为负数。",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "字幕同步门槛百分比必须介于 0 到 100 之间。",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "表格字段顺序必须大于或等于 0。",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED": "不支持某个表格字段。",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "作品图片缓存刷新已在执行中。",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "受信任的证书组合必须包含 PEM 编码的 X.509 证书。",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "受信任的证书组合只能包含 X.509 证书 PEM 区块。",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "至少必须保持一种媒体类型可见。",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED": "至少必须保持一种媒体类型开启。",
  "error.reason.SETTINGS_ADULT_CONTENT_NOT_ALLOWED": "此实例不允许成人内容。",
  "error.reason.SETTINGS_FACET_DISABLED": "此实例已关闭此媒体类型。",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "表格的字段设置多次列出同一个字段。",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "您没有检视质量配置文件的权限。",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "您没有检视回收站设置的权限。",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "您没有检视验证设置的权限。",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "压缩包插件不支持此字幕压缩包格式。",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "压缩包插件的输出超出输出根目录。",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "字幕压缩包中没有支持的字幕文件。",
  "error.reason.SUBTITLES_EXISTING_SUBTITLE_NOT_DOWNLOADED":
    "该路径已有一个并非 Scryer 下载的字幕。已保持原样。",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "文件太小，无法计算字幕文件哈希。",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND": "找不到媒体文件。",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "没有设置任何已启用的字幕提供方。",
  "error.reason.SUBTITLES_PROFILE_CUTOFF_NOT_IN_PROFILE":
    "截止项必须是配置中的语言之一。",
  "error.reason.SUBTITLES_PROFILE_DEFAULT_NOT_DELETABLE":
    "无法删除默认字幕配置。",
  "error.reason.SUBTITLES_PROFILE_IN_USE":
    "此字幕配置仍分配给某个媒体库或作品。",
  "error.reason.SUBTITLES_PROFILE_NAME_REQUIRED": "字幕配置需要名称。",
  "error.reason.SUBTITLES_PROFILE_NAME_TAKEN": "已有其他字幕配置使用此名称。",
  "error.reason.SUBTITLES_PROFILE_NOT_FOUND": "未找到字幕配置。",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "字幕附属文件不得为符号链接。",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "字幕压缩包包含太多文件。",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "字幕压缩包中有多个排名相同的字幕文件。",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "字幕成品包含太多文件。",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "字幕成品超过巢状或输入上限。",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "字幕成品展开后超过 128 MiB 上限。",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "不支持的字幕成品格式。",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED": "不支持的字幕格式。",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "无效的字幕语言代码。",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "没有已安装的字幕插件支持此提供方类型。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "必须提供至少一个字幕提供方设置字段。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "字幕提供方设置必须是有效的 JSON 对象。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "字幕提供方设置名称不得为空。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "找不到字幕提供方设置。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "此字幕提供方尚未设置。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "字幕提供方类型不得为空。",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "内容探测期间字幕附属文件已变更。",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "字幕附属文件超过内容探测大小上限。",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "字幕附属文件必须是一般文件。",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "找不到作品。",
  "error.reason.TITLE_NOT_FOUND": "找不到作品。",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "生命周期搜索需要其取得工作执行的已接受收据。",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "手动清理需要作品与媒体类型。",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "下载正在等待重试核对。",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "重试期间下载绑定已变更；需要核对。",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "此下载尚无稳定的身分；其来源将继续保留。",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "下载重试已不再拥有此工作。",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND": "找不到下载提交。",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND": "找不到导入。",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "请求释放期间导入已变更；请刷新队列。",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "找不到导入重试的下载。",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "此下载仍在导入中；完成后再释放其来源。",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "此下载的另一个导入保留了其来源；请刷新队列。",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND": "找不到作业。",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "密码重试正在等待核对；已保留绑定。",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "重试回应属于其他下载；需要核对。",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "重试回应与观察到的进度冲突；需要核对。",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "来源清理已拥有此下载。",
  "error.ruleUnknownInputPath":
    "不明的规则输入路径：{{path}}。请选择有文件说明的字段。",
  "error.ruleDynamicInputPath":
    "无法静态解析此规则输入路径：{{path}}。请直接指定字段名称。",
  "error.rulePackageRequired": "规则必须宣告其指派的套件。",
  "error.ruleInputImportUnsupported":
    "请直接参照规则输入，而不是以其他名称导入。",
  "error.ruleActionValueNotLiteral":
    "为此项目指派纯字面值：带引号的字符串、set_lease_days 用整数，或标签与音讯语言项目用带引号字符串的列表。",
  "error.ruleActionValueInvalid":
    "此项目的数值无效：名称不可为空，标签必须是有效标签，保留期为 0 至 3650 天，监控方式与语言必须是 Scryer 提供的选项。",
  "error.ruleActionUnknownQualityProfile":
    "没有质量配置文件使用此名称，因此规则无法套用。",
  "error.ruleActionUndefinedTag":
    "此标签尚未在“设置 › 标签”中定义，因此规则套用时会被跳过。",
  "settings.regoSnippet.shapeRequest": "条件成立时设置批准写入的保留期。",
  "settings.regoSnippet.tagRequest": "条件成立时为请求的作品加上标签。",
  "error.ruleHostHelperRedefined":
    "days_since 由 Scryer 提供，无法重新定义。请为您自己的辅助函数取其他名称。",
  "error.ruleUnreferencedRule":
    "此规则不是动作，源代码中也没有其他地方使用它。若它原本应为动作，请检查拼写。",
  "error.ruleMatchRequired": "请为此生命周期比对器定义布尔值 match 规则。",
  "error.ruleVoteRequired":
    "为此请求规则定义一个投票（approve、deny 或 manual）、一个调整批准内容的数值，或 add_tags。",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "请选择动作或动作序列，不能两者都选。",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED": "请选择动作或动作序列。",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "请使用动作序列输入来创建序列。",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "动作序列结构描述版本不能为负数。",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "取消监控步骤只接受下层选项。",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "请选择取消监控步骤是否包含下层项目。",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "质量配置文件步骤只接受目标配置文件。",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "请为此步骤选择目标质量配置文件。",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "搜索步骤只接受搜索条件。",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "请为此步骤选择搜索条件。",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "标签步骤只接受标签。",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED": "请为此步骤选择标签。",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "此动作步骤不接受参数。",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "请选择预览租约期限或无限期租约，不能两者都选。",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "请选择已公布、院在线映或已发布的可用性。",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "最低可用性只能在电影上设置。",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "季文件夹只能为剧集或动漫设置。",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "发布编号只能为剧集或动漫设置。",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "媒体库编号只能为剧集或动漫设置。",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "进阶监控只能为剧集或动漫设置。",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "请为进阶监控至少选择一季或一部剧集电影。",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "请使用进阶监控来选择季或剧集电影。",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "请选择支持的中继数据语言。",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "最多选择 32 个搜索选项。",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "搜索别名必须为 1 到 200 个字符，且不含控制字符。",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "请选择已设置的媒体库根目录。",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "请选择作品媒体库上的根目录。",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE": "作品媒体库无法使用。",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "请选择支持的搜索语言。",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID": "设置必须是有效的 JSON。",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "通知设置必须是有效的 JSON。",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "启用媒体服务器登录前，请先启用表单登录。",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED": "此作业请使用 OAuth 会话。",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING": "目录不存在。",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE": "无法读取目录。",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE": "无法开启目录。",
  "error.reason.INTERFACE_RULE_ACTION_INVALID": "生命周期动作定义无效。",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID": "请求规则范例无效。",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "自动搜索需要一个作品与选用的季，且不含待寻筛选条件。",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE": "请选择绝对目录路径。",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY": "请选择一个目录。",
  "lists.refusal.routeAudioLanguageUnknown":
    "Scryer 无法识别某条路由的音频语言。",
  "lists.refusal.syncCapInvalid": "每次同步最多作品数必须至少为 1。",
  "lists.refusal.disabled": "此列表已关闭。请开启后再同步。",
  "lists.refusal.exclusionIdsRequired": "排除项目至少需要一个 ID。",
  "lists.refusal.exclusionTitleRequired": "排除项目需要作品名称。",
  "lists.refusal.accountRequired": "请选择已链接的账号。",
  "lists.refusal.accountReconnectRequired": "请重新链接此账号以继续使用。",
  "lists.refusal.accountProviderMismatch": "该账号属于其他提供方。",
  "lists.refusal.accountIdentityMissing":
    "提供方未说明这是谁的账号。请重新链接。",
  "lists.refusal.accountIdentityUnverified": "无法验证账号。请重新链接。",
  "lists.refusal.accountLinkingUnsupported": "此提供方不支持链接账号。",
  "lists.refusal.accountLinkOriginInvalid": "无法从此地址开始链接账号。",
  "lists.refusal.accountLinksTooMany":
    "等待完成的账号链接过多。请完成其中一个或等待其过期，然后再链接。",
  "lists.refusal.accountLinkResultInvalid":
    "提供方的回应无法使用。请重新开始链接。",
  "lists.refusal.accountLinkIssuerInvalid":
    "回应并非来自提供方。请重新开始链接。",
  "lists.refusal.accountKeyUnsupported": "此提供方的账号不是以密钥链接。",
  "lists.refusal.accountKeyRequired":
    "此提供方需使用您自己的密钥链接，但已安装的提供方插件不会要求密钥。需要管理员更新插件。",
  "lists.refusal.accountKeyInvalid":
    "这看起来不像密钥。请以单行、不含空格的方式粘贴。",
  "lists.refusal.accountKeyRejected":
    "提供方不接受该密钥。请确认已完整复制后再试一次。",
  "lists.refusal.accountAuthUnavailable": "此服务器无法使用账号链接。",
  "lists.refusal.accountAuthAccessDenied":
    "提供方未授予访问权。请重新链接并批准请求。",
  "lists.refusal.accountAuthAuthorizationFailed":
    "提供方不接受批准。请重新开始链接。",
  "lists.refusal.accountAuthBusy":
    "Scryer 当前正在处理过多的账号链接。请稍后再试。",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "Scryer 的登录服务无法确认此服务器。请几分钟后再试。若持续发生，管理员应检查服务器的时钟是否正确以及是否能连上互联网。",
  "lists.refusal.accountAuthInvalidProviderApp":
    "此服务器在提供方处的自有应用程序，其回调地址与开启 Scryer 的地址不符。需要管理员在提供方设置中修正。",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "提供方的回应无法使用。请重新开始链接。",
  "lists.refusal.accountAuthInvalidRequest":
    "链接请求无法使用。请重新开始链接。",
  "lists.refusal.accountAuthProviderNotConfigured":
    "此提供方尚未设置账号链接。需要管理员完成提供方的设置。",
  "lists.refusal.accountAuthProviderRejected":
    "提供方拒绝了链接。请重新开始链接。",
  "lists.refusal.accountAuthProviderUnavailable":
    "提供方当前没有回应。请稍后再试。",
  "lists.refusal.accountAuthRateLimited":
    "提供方要求 Scryer 放慢速度。请等候一分钟后再试。",
  "lists.refusal.accountAuthReconnectRequired":
    "提供方已不再接受此登录。请重新开始链接。",
  "lists.refusal.accountAuthRelayUnavailable":
    "Scryer 的登录服务当前没有回应。请稍后再试。",
  "lists.refusal.accountAuthTransportUnavailable":
    "此服务器无法连上提供方。请检查其互联网连接后再试一次。",
  "lists.refusal.accountAuthUnsupported": "此提供方的账号无法以此方式链接。",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "此提供方不接受您自己的应用程序。需要管理员从提供方设置中移除它。",
  "lists.refusal.providerAppUnsupported": "此提供方不接受您自己的应用程序。",
  "lists.refusal.providerAppRedirectInvalid": "重新导向 URI 不是有效的 URL。",
  "lists.refusal.providerAppIncomplete":
    "提供方应用程序需要客户端 ID、提供方要求时的密钥，以及有效的账号回调 URI。",
  "requests.requestedAudioLanguages": "请求的音频语言",
  "requests.requestedRequiredAudio": "必需：{{languages}}",
  "requests.requestedPreferredAudio": "首选：{{languages}}",
  "requests.requestedMonitorType": "请求的监控方式",
  "requests.libraryDefaultProfile": "媒体库默认",
  "requests.updated": "已更新",
  "requests.status.pending": "待处理",
  "requests.status.approved": "已批准",
  "requests.status.canceled": "已取消",
  "status.requestApproved": "已批准 {{name}}。",
  "status.requestApprovedSearchFailed":
    "已批准 {{name}}，但未能将搜索加入队列：{{error}}",
  "status.requestDismissed": "已关闭 {{name}} 的请求。",
  "status.requestUpdated": "已更新 {{name}} 的请求。",
  "status.requestCanceled": "已取消 {{name}} 的请求。",
  "title.requiredAudioLanguages": "必需音频语言",
  "title.originalAudioLanguagePerTitle": "原始语言（按标题）",
  "title.requiredAudioLanguagesFacetInfo":
    "这些语言是在该方面的发布选择和导入验证期间强制执行的。",
  "title.fixMatchHeading": "修复元数据匹配",
  "title.fixMatchAction": "修复匹配",
  "title.fixMatchDescriptionMovie":
    "修复此电影的 TVDB 配对。本地作品与文件夹命名保持不变。",
  "title.fixMatchDescriptionSeries":
    "修复该标题的 TVDB 匹配。本地标题和文件夹命名保持不变。",
  "title.fixMatchDialogTitle": "修复匹配",
  "title.fixMatchDialogDescription":
    "修复 {{name}} 的 TVDB 匹配。本地标题和文件夹名称保持不变。系列和动画将在内部重建季节和剧集。",
  "title.fixMatchUnnamed": "这个标题",
  "title.fixMatchSearchPlaceholder": "搜寻 TVDB 节目",
  "title.fixMatchCurrentTvdbId": "当前 TVDB ID",
  "title.fixMatchCurrentTvdbNone": "没有任何",
  "title.fixMatchSearching": "正在搜索元数据...",
  "title.fixMatchNoResults": "未找到元数据匹配。",
  "title.fixMatchSelected": "已选择",
  "title.fixMatchChoose": "选择",
  "title.fixMatchApplying": "修复匹配...",
  "title.fixMatchApply": "应用匹配",
  "title.fixMatchSearchFailed": "无法搜索元数据。",
  "title.fixMatchApplyFailed": "无法修复标题匹配。",
  "title.changeFolderHeading": "更改文件夹",
  "title.changeFolderDescription":
    "更正该标题所拥有的现有文件夹。不会移动任何文件。",
  "title.changeFolderAction": "更改文件夹",
  "title.changeFolderDialogTitle": "更改文件夹",
  "title.changeFolderDialogDescription":
    "选择属于 {{name}} 的文件夹。Scryer 会重新分配归属并重新扫描该文件夹；不会移动任何文件。",
  "title.changeFolderLibrary": "库",
  "title.changeFolderCurrentFolder": "当前文件夹",
  "title.changeFolderCurrentFolderUnknown": "选择文件夹后显示",
  "title.changeFolderCurrentRoot": "当前根目录",
  "title.changeFolderCurrentRootUnknown": "未知",
  "title.changeFolderRootLabel": "根目录",
  "title.changeFolderRootScopeHelp": "只能选择该标题所属库的根目录内的文件夹。",
  "title.changeFolderNoRoots": "该标题所属的库没有可浏览的根目录。",
  "title.changeFolderBrowseLoading": "正在加载文件夹…",
  "title.changeFolderBrowseEmpty": "此处没有子文件夹。",
  "title.changeFolderBrowseFailed": "无法列出文件夹。",
  "title.changeFolderUp": "返回上一级",
  "title.changeFolderOpen": "打开",
  "title.changeFolderSelectPrompt": "选择一个文件夹以预览此更改。",
  "title.changeFolderPreviewLoading": "正在检查所选文件夹…",
  "title.changeFolderPreviewFailed": "无法预览文件夹更改。",
  "title.changeFolderSelectedFolder": "所选文件夹",
  "title.changeFolderOwnershipUnowned": "没有标题拥有此文件夹。",
  "title.changeFolderOwnershipThisTitle": "该标题已拥有此文件夹。",
  "title.changeFolderOwnershipAnother": "{{name}} 拥有此文件夹。",
  "title.changeFolderNoOpHelp":
    "不会提交任何内容。请选择其他文件夹或关闭此对话框。",
  "title.changeFolderTrackedMediaCurrent": "当前文件夹中的受管媒体：{{count}}",
  "title.changeFolderTrackedMediaSelected": "所选文件夹中的受管媒体：{{count}}",
  "title.changeFolderNoFilesMoved":
    "不会移动任何文件。仅更改文件夹匹配以及由此派生的媒体关联。",
  "title.changeFolderConflictHeading": "此文件夹已属于另一个标题",
  "title.changeFolderChooseResolution":
    "请选择“交换文件夹”或“接管文件夹”以继续。",
  "title.changeFolderSwapAction": "交换文件夹",
  "title.changeFolderSwapExplanation":
    "{{owner}} 取得该标题的当前文件夹，该标题取得 {{folder}}。两个标题都会被重新扫描。",
  "title.changeFolderTakeOverAction": "接管文件夹",
  "title.changeFolderTakeOverExplanation":
    "该标题将取得 {{folder}}。{{owner}} 将失去文件夹、变为未匹配状态，并需要在待处理的导入中修复。",
  "title.changeFolderConfirm": "更改文件夹",
  "title.changeFolderApplying": "正在更改文件夹…",
  "title.changeFolderApplyFailed": "无法更改文件夹匹配。",
  "title.changeFolderOutcomeAssigned": "{{name}} 现在拥有 {{folder}}。",
  "title.changeFolderOutcomeSwapped": "{{name}} 与 {{other}} 已交换文件夹。",
  "title.changeFolderOutcomeAlreadyOwned":
    "{{name}} 已经拥有该文件夹，未做任何更改。",
  "title.changeFolderDetachedMedia": "已解除 {{count}} 项媒体关联。",
  "title.changeFolderScanSummary":
    "扫描：已扫描 {{scanned}} • 已匹配 {{matched}} • 已导入 {{imported}} • 未匹配 {{unmatched}}",
  "title.changeFolderDisplacedNote":
    "{{name}} 失去了 {{folder}}，现在处于未匹配状态。请在待处理的导入中修复，它会以“文件夹归属已由用户更改”作为原因显示。",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "文件夹归属已由用户更改",
  "pendingImports.folderOwnershipChangedHelp":
    "此文件夹已分配给另一个标题，因此该标题不再拥有文件夹。请打开该标题并使用“更改文件夹”指向正确的文件夹，或使用“忽略”隐藏此项目。",
  "pendingImports.ownershipConflictHelp":
    "此作品已分配给 {{folder}}。请将此文件夹的文件移至该处，或删除重复的文件夹后重新扫描。",
  "pendingImports.bindEpisodes": "系结单集",
  "pendingImports.bindPreviewLoadFailed": "加载系结预览失败",
  "pendingImports.bindFailed": "系结待处理导入失败。",
  "pendingImports.selectAtLeastOneEpisode": "请至少选择一个单集。",
  "pendingImports.loadingEpisodeBindings": "正在加载单集系结…",
  "pendingImports.parsedHints": "解析提示：",
  "pendingImports.parsedHintSeason": "第 {{season}} 季",
  "pendingImports.parsedHintEpisodes": "• 单集 {{episodes}}",
  "pendingImports.parsedHintAbsolute": "• 绝对单集 {{absolute}}",
  "pendingImports.useSuggested": "使用建议",
  "pendingImports.specials": "特别篇",
  "pendingImports.seasonNumber": "第 {{number}} 季",
  "pendingImports.selectSeason": "选择季度",
  "pendingImports.bindSelectedEpisodes": "系结选择的单集",
  "pendingImports.episodeNumberLabel": "第 {{number}} 集",
  "pendingImports.title": "待处理的进口",
  "pendingImports.description":
    "通过选择正确的元数据匹配来解决 {{facet}} 不匹配的磁盘项目。",
  "pendingImports.unresolvedCountOne": "1 个未解析",
  "pendingImports.unresolvedCountOther": "{{count}} 个未解析",
  "pendingImports.loading": "正在加载等待导入...",
  "pendingImports.loadFailed": "无法加载待处理的导入。",
  "pendingImports.empty": "此方面没有待处理的导入。",
  "pendingImports.path": "路径",
  "pendingImports.searchPlaceholder": "搜索元数据标题",
  "pendingImports.searchYearLabel": "年份",
  "pendingImports.searchYearPlaceholder": "年份",
  "pendingImports.searchYearClear": "清除年份",
  "pendingImports.searchYearHint":
    "年份来自扫描。当文件名称中的年份有误时，清除年份可扩大搜索范围。",
  "pendingImports.searching": "正在搜索元数据...",
  "pendingImports.searchFailed": "无法搜索元数据。",
  "pendingImports.searchRequestFailed": "中继数据搜索失败：{{error}}",
  "pendingImports.noSearchResults": "未找到元数据匹配。",
  "pendingImports.searchAction": "搜索与匹配",
  "pendingImports.match": "匹配",
  "pendingImports.alreadyInLibrary": "已存在于此媒体库",
  "pendingImports.attachToExistingTitle": "关联至现有作品",
  "pendingImports.attachSuccess": "已将待处理导入关联至 {{name}}。",
  "pendingImports.ignoredSection": "已忽略的导入",
  "pendingImports.ignore": "忽略",
  "pendingImports.ignoreConfirmTitle": "忽略导入？",
  "pendingImports.selectItem": "选择 {{name}}",
  "pendingImports.selectAll": "选择所有导入",
  "pendingImports.bulkIgnoreConfirmTitle": "要忽略选择的导入吗？",
  "pendingImports.bulkIgnoreConfirmDescription":
    "要将 {{count}} 个选择的导入移至“已忽略的导入”吗？",
  "pendingImports.bulkIgnoreResult":
    "已忽略 {{ignored}} 个导入；{{failed}} 个失败。",
  "pendingImports.ignoreSuccess": "已忽略 {{name}} 的导入。",
  "pendingImports.ignoreFailed": "忽略待处理导入失败。",
  "pendingImports.resolveSuccess": "解决了 {{name}} 的待导入问题。",
  "pendingImports.resolveFailed": "无法解决待处理的导入。",
  "pendingImports.prev": "以前的",
  "pendingImports.next": "下一个",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "媒体库：",
  "pendingImports.knownTitle": "已知作品：",
  "pendingImports.reason.invalid_title_folder_ownership": "作品文件夹需要恢复",
  "pendingImports.invalidOwnershipHelp":
    "此作品错误地宣告了媒体库根目录或其上层目录。请在“活动”中检查作品文件夹恢复。原始文件已保留；请勿将文件移入记录的根目录。",
  "pendingImports.reason.no_acceptable_metadata_match":
    "没有足够匹配的中继数据结果",
  "pendingImports.reason.title_already_owns_another_folder":
    "作品已拥有另一个文件夹",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "中继数据查询无法解析此文件夹的外部 ID；下次扫描将重试",
  "pendingImports.reason.LIBRARY_SCAN_ANIME_PENDING":
    "此动漫的元数据仍在收集中；下次扫描将重新检查此文件夹",
  "pendingImports.reason.LIBRARY_SCAN_GATEWAY_UNAVAILABLE":
    "元数据服务暂时无法查询此文件夹的 ID；下次扫描将重试",
  "pendingImports.reason.LIBRARY_SCAN_ANIDB_RECORD_UNAVAILABLE":
    "AniDB 中没有与此文件夹的 AniDB ID 对应的可用记录",
  "pendingImports.reason.LIBRARY_SCAN_ANIDB_ID_UNKNOWN":
    "AniDB 中不存在此文件夹的 AniDB ID",
  "pendingImports.reason.LIBRARY_SCAN_MAL_ID_UNKNOWN":
    "未找到与此文件夹的 MyAnimeList ID 对应的剧集",
  "pendingImports.reason.LIBRARY_SCAN_ANIME_CREATE_DISABLED":
    "元数据服务目前不会根据 AniDB 或 MyAnimeList ID 添加剧集",
  "tvdb.searchResults": "TVDB 搜索结果",
  "tvdb.searchPrompt": "在上方输入标题以搜索 TVDB。",
  "tvdb.searchByTvdb": "搜索 TVDB",
  "nzb.searchResultsFor": "{{name}} 的 NZB 结果",
  "nzb.audioLanguagePreferred": "首选语言",
  "nzb.audioLanguagePreferredRank": "首选语言 #{{rank}}",
  "nzb.audioLanguageNotPreferred": "无首选语言",
  "nzb.audioLanguageOptionalHits": "可选 +{{count}}",
  "nzb.audioLanguageHint": "此发布在音频语言偏好中的排名",
  "nzb.noResultsYet": "暂无版本匹配。",
  "nzb.currentFile": "当前文件",
  "nzb.searchFailed": "发布资源搜索失败。",
  "nzb.queue": "队列",
  "nzb.movieAvailabilityWarning": "自动搜索正在等待：{{reason}}",
  "nzb.queueAdditionalFile": "作为附加文件加入队列",
  "nzb.noConsideredResults": "没有版本通过质量配置。",
  "nzb.showScoringLog": "显示评分日志",
  "nzb.hideScoringLog": "隐藏评分日志",
  "nzb.score": "分数",
  "nzb.recommended": "推荐",
  "nzb.size": "大小",
  "nzb.scoringLog": "评分日志",
  "nzb.total": "总计",
  "media.posterAlt": "{{name}} 海报",
  "activity.filterBarLabel": "下载活动筛选条件",
  "activity.import": "导入",
  "activity.activity": "活动",
  "activity.history": "历史记录",
  "activity.running.title": "正在 Scryer 中运行",
  "activity.running.waiting": "等待中的转码：{{count}}",
  "activity.running.showAllFailures": "显示所有失败（{{count}}）",
  "activity.running.dismissAll": "全部关闭",
  "activity.running.openRun": "在任务中查看",
  "activity.jobs.runsInScryer": "在 Scryer 中运行",
  "activity.jobs.runsOnWorker": "在 {{worker}} 上运行",
  "activity.jobs.finishesAt": "预计完成 {{value}}",
  "activity.jobs.pause": "暂停",
  "activity.jobs.resume": "继续",
  "activity.jobs.cancel": "取消",
  "activity.jobs.controlFailed": "无法更改该任务。",
  "activity.jobs.retryFailed": "无法重试该任务。",
  "activity.jobs.services.title": "后台服务",
  "activity.jobs.services.wantedWalk": "待寻巡检",
  "activity.jobs.services.titleHydration": "标题元数据",
  "activity.jobs.services.posterOverlays": "海报叠加层",
  "activity.jobs.services.mediaServerPlayback": "媒体服务器匹配",
  "activity.jobs.services.downloadQueue": "下载队列",
  "activity.jobs.services.weaverBridge": "Weaver 桥接",
  "activity.jobs.services.jobScheduler": "任务调度器",
  "activity.jobs.services.libraryRefresh": "媒体库刷新",
  "activity.jobs.services.artworkSchedule": "图片编码",
  "activity.jobs.services.fullHashBackfill": "完整哈希补全",
  "activity.jobs.services.subtitleSchedule": "字幕搜索",
  "activity.jobs.services.autoBackupSchedule": "自动备份",
  "activity.jobs.services.customJobSchedule": "计划脚本",
  "activity.jobs.services.manualImports": "手动导入",
  "activity.jobs.services.downloadDeletes": "下载移除",
  "activity.jobs.services.notifications": "通知",
  "activity.jobs.services.navigationBadges": "导航徽章",
  "activity.jobs.services.storageCapacity": "存储空间",
  "activity.jobs.services.lifecyclePlaybackWatch": "生命周期播放监视",
  "activity.jobs.services.runtimeHealth": "运行时状况",
  "activity.jobs.services.imageCache": "图片缓存",
  "activity.jobs.services.state.idle": "空闲",
  "activity.jobs.services.state.working": "工作中",
  "activity.jobs.services.state.waiting": "等待中",
  "activity.jobs.services.state.failing": "失败中",
  "activity.jobs.services.lastActivity": "上次活动 {{value}}",
  "activity.jobs.services.nextWake": "下次唤醒 {{value}}",
  "activity.jobs.services.noActivity": "自 Scryer 启动以来没有活动",
  "activity.jobs.progress.items": "{{done}} / {{total}} 个项目",
  "activity.jobs.progress.files": "{{done}} / {{total}} 个文件",
  "activity.jobs.progress.titles": "{{done}} / {{total}} 个影片",
  "activity.jobs.progress.bytes": "{{done}} / {{total}}",
  "activity.jobs.progress.frames": "{{done}} / {{total}} 帧",
  "activity.jobs.progress.seconds": "已编码 {{done}} / {{total}}",
  "activity.jobs.progressDone.items": "{{done}} 个项目",
  "activity.jobs.progressDone.files": "{{done}} 个文件",
  "activity.jobs.progressDone.titles": "{{done}} 个影片",
  "activity.jobs.progressDone.bytes": "{{done}}",
  "activity.jobs.progressDone.frames": "{{done}} 帧",
  "activity.jobs.progressDone.seconds": "已编码 {{done}}",
  "activity.jobs.refusal.notActive": "该任务已经结束。",
  "activity.jobs.refusal.notCancellable": "该任务无法取消。",
  "activity.jobs.refusal.notPausable": "该任务无法暂停。",
  "activity.jobs.refusal.notPaused": "该任务未暂停。",
  "activity.jobs.refusal.cancelRequested": "该任务已在取消中。",
  "activity.jobs.refusal.controlDenied":
    "只有启动该任务的人或管理员可以更改它。",
  "activity.jobs.refusal.sharedCancelDenied":
    "该任务为所有用户运行，因此只有管理员可以取消它。",
  "activity.jobs.outcome.cancelled": "已取消",
  "activity.jobs.outcome.abandoned": "未报告结果即停止",
  "activity.jobs.imagePhase.waitingForScans": "等待媒体库扫描",
  "activity.jobs.imagePhase.encoding": "图片编码中",
  "activity.jobs.imagePhase.refreshingUrls": "刷新图片链接中",
  "activity.jobs.imagePhase.clearingCache": "清除图片缓存中",
  "activity.jobs.imagePhase.rendering": "渲染海报中",
  "activity.jobs.imageOutcome.outsideWindow":
    "夜间时段结束，已停止；其余部分将在下一个时段处理",
  "activity.jobs.imageOutcome.imagesFailed":
    "部分图片失败；将在之后的运行中重试",
  "activity.jobs.imageOutcome.collectionSyncFailed":
    "海报已更新，但与媒体服务器同步合集失败",
  "activity.jobs.queuePosition": "队列第 {{position}} 位 · {{reason}}",
  "transcoding.job.reason.passFailed": "编码多次失败。",
  "transcoding.job.reason.passEnd.ffmpegFailed":
    "编码多次失败：ffmpeg 因错误而停止。",
  "transcoding.job.reason.passEnd.stalled":
    "编码多次失败：ffmpeg 长时间没有进展。",
  "transcoding.job.reason.passEnd.uploadFailed":
    "编码多次失败：工作节点无法将输出发送到 Scryer。",
  "transcoding.job.reason.passEnd.workerError":
    "编码多次失败：工作节点无法启动或监视 ffmpeg。",
  "transcoding.job.reason.passEnd.sourceFailed":
    "编码多次失败：编码过程中读取源失败。",
  "transcoding.job.reason.passEnd.scratchLow":
    "编码多次失败：工作节点的临时空间不足。",
  "transcoding.job.reason.passEnd.workerPanicked":
    "编码多次失败：工作节点本身在运行时出错。",
  "transcoding.job.reason.passRefused": "工作节点拒绝运行编码。",
  "transcoding.job.reason.workerRefused": "工作节点未接受该任务。",
  "transcoding.job.reason.sourceSizeOutOfRange":
    "源文件大于或小于工作节点可接受的大小。",
  "transcoding.job.reason.sourceUnreadable": "无法读取源文件。",
  "transcoding.job.reason.sourceChanged":
    "任务加入队列后，源文件的大小发生了变化。",
  "transcoding.job.reason.sourceMoved":
    "任务加入队列后，源文件已被替换、移动或删除。",
  "transcoding.job.reason.assemblyUnavailable":
    "所有分段均已就绪，但此 Scryer 暂时无法将其合并为一个文件。",
  "transcoding.job.reason.assemblyFailed": "将分段合并为一个文件失败。",
  "transcoding.join.reason.inputUnreadable": "无法读取某个分段。",
  "transcoding.join.reason.outputUnwritable": "无法写入合并后的文件。",
  "transcoding.join.reason.notMatroska": "某个分段不是 Matroska 文件。",
  "transcoding.join.reason.malformed": "某个分段包含损坏的数据。",
  "transcoding.join.reason.truncated": "某个分段过早结束。",
  "transcoding.join.reason.elementTooLarge":
    "某个分段包含的元素超过了合并所允许的大小。",
  "transcoding.join.reason.jobOutOfBounds":
    "该任务的分段或轨道超过了合并所允许的数量，或者一个也没有。",
  "transcoding.join.reason.timestampScaleMismatch":
    "各分段的时间戳刻度不一致。",
  "transcoding.join.reason.timestampOutOfRange":
    "某个时间戳无法放入合并后的文件。",
  "transcoding.join.reason.unknownTrack":
    "某个分段包含其未声明的轨道的数据包。",
  "transcoding.join.reason.segmentNotVideoOnly":
    "某个编码后的视频分段并非恰好包含一条视频轨道。",
  "transcoding.join.reason.segmentTrackMismatch":
    "某个编码后的视频分段的轨道与第一个分段的不同。",
  "transcoding.join.reason.segmentTurnMismatch":
    "某个编码后的视频分段声明的画面旋转与源文件不同。",
  "transcoding.join.reason.segmentEmpty": "某个编码后的视频分段没有任何帧。",
  "transcoding.join.reason.segmentNotKeyStart":
    "某个编码后的视频分段不是从关键帧开始。",
  "transcoding.join.reason.segmentOverlap":
    "某个编码后的视频分段与前一个分段重叠。",
  "transcoding.join.reason.segmentGap": "两个编码后的视频分段之间有空隙。",
  "transcoding.join.reason.segmentTooLong":
    "某个编码后的视频分段的帧数超过了合并所允许的数量。",
  "transcoding.join.reason.sideLayoutMismatch":
    "音频和字幕的某个分段的轨道与第一个分段不同。",
  "transcoding.join.reason.ledgerMismatch":
    "音频和字幕的某个分段的记录没有将其每条轨道恰好列出一次。",
  "transcoding.join.reason.sideResumeMismatch":
    "音频和字幕的某个分段没有从其记录指定的数据包处接续。",
  "transcoding.join.reason.sideResumeNotKey":
    "音频和字幕的某个分段从非关键数据包处接续某条轨道。",
  "transcoding.join.reason.sideOverlap":
    "音频和字幕的某个分段与前一个分段重叠。",
  "transcoding.join.reason.sidePieceShort":
    "音频和字幕的某个分段在其记录保留的数据包之前就结束了。",
  "transcoding.join.reason.metadataAttachmentsMissing":
    "源文件的附件（例如字体）在应承载它们的分段中缺失。",
  "transcoding.join.reason.appendPlanInvalid": "合并正片各部分的计划无效。",
  "transcoding.join.reason.appendTrackMismatch":
    "正片的某个部分缺少一条轨道，或在其位置上承载了另一条流。",
  "transcoding.join.reason.appendSeamCheckFailed":
    "在正片两个部分的衔接处，某条轨道的空隙或重叠超出了限度。",
  "transcoding.join.reason.appendDurationMismatch":
    "某条轨道的时长与正片不符。",
  "transcoding.join.reason.appendFramesMissing":
    "正片的某个部分中，视频或音频轨道缺少帧。",
  "transcoding.join.reason.appendNotMonotonic": "某条音频轨道的时间戳倒退。",
  "transcoding.join.reason.appendRecordMismatch":
    "复制的进度记录属于另一次复制，或无法读取。",
  "transcoding.join.reason.appendRecordIo": "无法读取或写入复制的进度记录。",
  "transcoding.join.reason.appendOutputShort": "影片文件比进度记录所示的短。",
  "transcoding.join.reason.appendIncomplete":
    "复制在正片所有部分加入之前就结束了。",
  "transcoding.join.reason.appendDvLayerMismatch":
    "在正片的某个部分中，Dolby Vision 基础层与增强层无法配对。",
  "transcoding.join.reason.appendDvLayerMalformed":
    "无法按读取的原样合并某个 Dolby Vision 层。",
  "transcoding.job.reason.waitingForScratchSpace":
    "正在等待 Scryer 的转码临时文件夹腾出可用空间。",
  "transcoding.job.reason.passEnd.stopTimedOut":
    "编码多次失败：已要求 ffmpeg 停止，但它没有停止。在它结束之前，该工作节点不会接受其他编码。",
  "transcoding.job.reason.passEnd.fieldScanTimedOut":
    "编码反复失败：用于判断源画面是否为隔行扫描的采样未能及时完成。",
  "transcoding.job.reason.sourceInterlaced":
    "源视频为隔行扫描。使用专家配置文件的编码，或时长未知的源的编码，不进行去隔行处理，因此未启动该任务。",
  "transcoding.job.reason.sourceInterlacedOrder":
    "源视频为隔行扫描（{{order}}）。使用专家配置文件的编码，或时长未知的源的编码，不进行去隔行处理，因此未启动该任务。",
  "transcoding.job.reason.sourceInterlacedCounted":
    "源视频为隔行扫描：读取的 {{pictures}} 帧中有 {{interlaced}} 帧为隔行。使用专家配置文件的编码，或时长未知的源的编码，不进行去隔行处理，因此未启动该任务。",
  "transcoding.job.reason.sourceScanUnknown":
    "分析未读取源视频的帧，因此无法判断它们是否为隔行扫描。重新分析该文件即可确定。",
  "transcoding.job.reason.sourceScanUnknownCodec":
    "分析未读取源 {{codec}} 视频的帧，因此无法判断它们是否为隔行扫描。重新分析该文件即可确定。",
  "transcoding.job.fieldOrder.topFirst": "顶场优先",
  "transcoding.job.fieldOrder.bottomFirst": "底场优先",
  "transcoding.job.reason.waitingForScratchSpaceBytes":
    "正在等待 Scryer 的转码临时文件夹腾出可用空间：可用 {{available}}，需要 {{required}}。",
  "transcoding.job.reason.notFound": "该转码任务已不存在。",
  "transcoding.job.reason.mediaFileNotFound": "该媒体文件已不存在。",
  "transcoding.job.reason.profileNotFound": "该转码配置已不存在。",
  "transcoding.job.reason.alreadyQueued": "此文件已有一个尚未结束的转码。",
  "transcoding.job.reason.queueFull": "转码队列已满。请等待队列中的任务完成。",
  "transcoding.job.reason.queueFullMax":
    "转码队列已满：最多容纳 {{max}} 个未结束的任务。",
  "transcoding.job.reason.sourceNotAnalyzed":
    "该文件尚未分析，因此其流信息未知。请先分析。",
  "transcoding.job.reason.sourceAnalysisFailed":
    "该文件的分析来自旧版本，重新分析失败：文件已损坏、提前结束或没有视频。",
  "transcoding.job.reason.waitingForSource":
    "正在等待读取源文件。文件可读取后，任务即会开始。",
  "transcoding.job.reason.waitingToPlan":
    "Scryer 无法准备此任务。任务仍在队列中。",
  "transcoding.job.sourceFolderAway":
    "无法列出其媒体库文件夹的内容。其共享可能未挂载。",
  "transcoding.job.reason.sourceGiveUp":
    "如果到 {{time}} 仍无法读取文件，任务将结束。",
  "transcoding.job.reason.queueFromTitle":
    "请从该文件的作品页面重新将其加入队列。",
  "transcoding.job.sourceCause.readersBusy":
    "其他文件仍在读取，因此未尝试读取此文件。",
  "transcoding.job.sourceCause.missing": "文件不在其路径上。",
  "transcoding.job.sourceCause.unreachable": "磁盘或共享没有响应。",
  "transcoding.job.sourceCause.timedOut": "读取文件耗时过长。",
  "transcoding.job.sourceCause.permissionDenied":
    "Scryer 没有读取该文件的权限。",
  "transcoding.job.sourceCause.io": "读取文件时磁盘或共享发生故障。",
  "transcoding.job.reason.sourceFormatUnsupported":
    "转码无法读取此文件的容器。",
  "transcoding.job.reason.nothingToChange":
    "这是重新封装配置，只复制蓝光或 DVD 光盘，不会改动媒体文件。",
  "transcoding.job.reason.expertEncoderUnknown":
    "专家视频参数未指定转码可运行的编码器。请用 -c:v 指定 AV1 或 HEVC 编码器。",
  "transcoding.job.reason.expertEncoderUnknownNamed":
    "专家视频参数指定的 {{encoder}} 不是转码可运行的编码器。请用 -c:v 指定 AV1 或 HEVC 编码器。",
  "transcoding.job.reason.expertDurationUnknown":
    "专家视频编码需要文件时长，但分析未给出。请重新分析该文件。",
  "transcoding.job.reason.expertOutputFormat":
    "专家编码的结果不是 Matroska 中的 AV1 或 HEVC 视频，因此未加入媒体库。已保留原文件。",
  "transcoding.job.reason.resumeSettingsChanged":
    "目前已生成的部分使用了其他处理阶段、其他 ffmpeg 或其他来源，因此本次运行从头开始。",
  "transcoding.job.reason.resumeOpusNoGrid":
    "源音频没有可供 Opus 编码器接续的位置，因此该音轨已从头重新生成。",
  "transcoding.job.reason.resumeOpusNoCues":
    "源文件没有定位索引 (Cues)，因此其 Opus 音轨已从头重新生成。",
  "transcoding.job.reason.resumeOpusPhaseBreak":
    "运行继续处附近没有与源音频对齐的位置，因此其 Opus 音轨已从头重新生成。",
  "transcoding.job.reason.expertOutputFormatNamed":
    "专家编码生成的是 {{container}} 中的 {{codec}}，而不是 Matroska 中的 AV1 或 HEVC 视频，因此未加入媒体库。已保留原文件。",
  "transcoding.job.reason.attachmentsWithoutSideTrack":
    "该文件含有附件，而转码无法从此容器中带出这些附件。",
  "transcoding.job.reason.settingUnsupported":
    "该配置要求的设置转码暂时无法执行。",
  "transcoding.job.reason.settingUnsupportedNamed":
    "该配置要求的设置转码暂时无法执行：{{setting}}。",
  "transcoding.job.reason.stateConflict": "该转码任务所处的状态不允许此操作。",
  "transcoding.job.reason.scratchPathOutside":
    "记录的临时路径位于 Scryer 的转码临时文件夹之外，因此未删除。",
  "transcoding.job.reason.retryUnsupportedSubject":
    "光盘导入的副本由其导入重新排队，而非在此处。",
  "transcoding.job.reason.destinationTakenAt":
    "转码结果要放入的位置 {{destination}} 已有其他文件。未覆盖任何内容。",
  "transcoding.job.reason.waitingForFfmpegFix":
    "有工作节点可以运行此任务，但其 ffmpeg 低于任务所需的版本。请更新该工作节点上的 ffmpeg。",
  "transcoding.job.reason.placementWaitingForSpace":
    "转码结果已通过校验并保留，但媒体库所在卷暂时没有足够空间。",
  "transcoding.job.reason.placementWaitingForSpaceBytes":
    "转码结果已通过校验并保留，但媒体库所在卷仅剩 {{available}}，而它需要 {{required}}。",
  "transcoding.job.reason.placementWaitingForSpaceNeeds":
    "转码结果已通过校验并保留，但媒体库所在卷暂时没有所需的 {{required}}。",
  "transcoding.job.reason.placementWaiting":
    "转码结果已通过校验并保留，但暂时无法放入媒体库。原文件保持不变。",
  "transcoding.job.reason.placementRetryAt": "Scryer 最迟将于 {{time}} 重试。",
  "transcoding.job.reason.placementAttempts": "目前已尝试：{{attempts}} 次。",
  "transcoding.job.reason.pausedByOperator": "已被管理员暂停。",
  "transcoding.job.reason.pausedBySchedule": "因不在转码计划时段内而暂停。",
  "transcoding.job.reason.pausedByPauseSwitch": "因转码已暂停而暂停。",
  "transcoding.job.reason.waitingForSchedule": "正在等待转码计划允许。",
  "transcoding.job.reason.waitingForPauseSwitch": "正在等待恢复转码。",
  "transcoding.job.reason.waitingForWorker": "正在等待工作节点连接。",
  "transcoding.job.reason.waitingForFreeWorker": "正在等待空闲的工作节点。",
  "transcoding.job.reason.waitingForCapableWorker":
    "正在等待具备该配置文件编码器的工作节点。",
  "transcoding.job.reason.waitingForTenBitEncoder":
    "正在等待编码器能写入 10 位视频的工作节点。",
  "transcoding.job.reason.waitingForDolbyVisionEncoder":
    "正在等待 ffmpeg 能以该配置文件的编码器写入 Dolby Vision 的工作节点。",
  "transcoding.job.reason.waitingForNewerWorker":
    "正在等待版本足够新、能运行此任务的工作节点。",
  "transcoding.job.reason.attachmentsLost": "编码后的文件缺少源文件中的附件。",
  "transcoding.job.reason.guardBitDepth":
    "编码器无法为此源写入配置文件的位深。",
  "transcoding.job.reason.guardFilter":
    "工作节点的 ffmpeg 缺少编码所需的滤镜。",
  "transcoding.job.reason.guardSubtitle":
    "工作节点的 ffmpeg 无法转换编码所需的字幕轨道。",
  "transcoding.job.reason.waitingInQueue": "正在等待之前的任务。",
  "transcoding.job.reason.waitingForWorkerReturn":
    "正在等待其工作节点重新连接。",
  "transcoding.job.reason.waitingForDisc": "正在等待将其光盘放回驱动器。",
  "transcoding.job.reason.waitingForDiscCopyWorker":
    "正在等待拥有其光盘副本的工作节点。",
  "transcoding.job.reason.waitingForWorkerScratch":
    "正在等待拥有其光盘副本的工作节点腾出可用空间。",
  "transcoding.job.reason.waitingToReadAgain":
    "尝试失败后，正在等待重新读取其光盘。",
  "transcoding.job.reason.notWorthEncoding":
    "转码结果不小于原文件，因此未加入媒体库。",
  "transcoding.job.reason.outputRejected":
    "转码结果未通过校验，因此未加入媒体库。",
  "transcoding.job.reason.outputTrackMismatch":
    "完成的文件未通过与源文件的校验，因此未加入媒体库。原文件已保留。",
  "transcoding.job.outputCheck.tracks":
    "完成的文件有 {{output}} 条轨道，但源文件有 {{source}} 条。",
  "transcoding.job.outputCheck.start":
    "源文件的流 {{stream}} 在完成的文件中从 {{output}} 毫秒开始，而在源文件中从 {{source}} 毫秒开始。",
  "transcoding.job.outputCheck.end":
    "源文件的流 {{stream}} 在完成的文件中于 {{output}} 毫秒结束，而在源文件中于 {{source}} 毫秒结束。",
  "transcoding.job.outputCheck.packets":
    "在完成的文件中，源文件的流 {{stream}} 的视频没有任何帧。",
  "transcoding.job.outputCheck.segments":
    "完成的文件缺少编码后的视频分段 {{source}}；共合并了 {{output}} 个分段。",
  "transcoding.job.outputCheck.content":
    "源文件的流 {{stream}} 已复制，但源文件中从 {{source}} 毫秒起的数据包与完成的文件中 {{output}} 毫秒处的数据包不同。",
  "transcoding.job.outputCheck.contentMissing":
    "源文件的流 {{stream}} 已复制，但源文件中从 {{source}} 毫秒起的数据包在完成的文件中缺失。",
  "transcoding.job.outputCheck.turn":
    "源文件的画面旋转了 {{source}}°，但完成的文件的视频旋转了 {{output}}°。",
  "transcoding.job.outputCheck.turnLost":
    "源文件的画面旋转了 {{source}}°，但完成的文件的视频丢失了该旋转。",
  "transcoding.job.reason.placementFailed":
    "无法将转码结果放入媒体库。原文件保持不变。",
  "transcoding.job.reason.destinationTaken":
    "转码结果的目标位置已有其他文件。未覆盖任何文件。",
  "transcoding.job.reason.originalNotChosen":
    "质量配置文件未选择保留还是删除原文件，因此原文件保持不变。",
  "transcoding.job.reason.episodeUnlinked":
    "该文件已不再关联任何单集，因此未放置转码文件，原文件保持不变。",
  "transcoding.job.reason.diedWithScryer":
    "Scryer 在自行执行此转码时停止，因此未再次启动该转码。",
  "transcoding.job.reason.waitingAfterLostRun":
    "其上一次运行因主机或连接而丢失，因此下一次运行会稍等一会。",
  "transcoding.job.reason.waitingAfterLostRunCounted":
    "其上一次运行因主机或连接而丢失（连续 {{count}} 次），因此下一次运行会稍等一会。",
  "transcoding.job.reason.runsKeptBeingLost":
    "其运行不断因主机或连接而丢失，且没有完成新的分段，因此转码已停止。",
  "transcoding.job.reason.runsKeptBeingLostCounted":
    "其运行因主机或连接连续丢失 {{count}} 次，且没有完成新的分段，因此转码已停止。",
  "transcoding.job.reason.workerAwayTooLong":
    "其工作节点离开的时间超过 Scryer 的等待时间，因此转码已回到队列，交给其他工作节点。",
  "transcoding.job.reason.workerAwayTooLongFor":
    "其工作节点离开超过 {{minutes}} 分钟，因此转码已回到队列，交给其他工作节点。",
  "transcoding.job.reason.diedWithScryerCounted":
    "Scryer 在其自行运行的这一步（{{phase}}）中停止了 {{count}} 次，因此未再启动转码。",
  "transcoding.job.reason.runPanicked": "转码因 Scryer 内部错误而停止。",
  "transcoding.job.reason.ffmpegCrashed":
    "ffmpeg 在编码过程中崩溃，因此未重试该转码，原文件保持不变。",
  "transcoding.job.reason.discSeamCheckFailed":
    "光盘正片的两个部分无法干净地衔接，因此没有生成影片文件。光盘保持不变。",
  "transcoding.job.reason.discTrackMismatch":
    "光盘正片的某个部分与其余部分的轨道不同，因此没有生成影片文件。光盘保持不变。",
  "transcoding.job.reason.discSourceChanged":
    "任务加入队列后，光盘的视频文件发生了变化，因此没有生成影片文件。导入已暂停，等待检查。",
  "transcoding.job.reason.discCopyGone":
    "工作节点已没有光盘的副本，因此未生成文件。请再次读取光盘。",
  "transcoding.job.reason.discTitleChanged":
    "编码期间，工作节点上的标题文件发生了变化，因此未生成文件。请重试导入。",
  "transcoding.job.reason.discCopyDamaged":
    "工作节点上的光盘副本已损坏，因此未生成文件。请再次读取光盘。",
  "transcoding.job.reason.discAppendFailed":
    "将光盘正片的一部分添加到影片文件失败。光盘保持不变。",
  "transcoding.job.reason.discDolbyVisionNotCarried":
    "光盘正片的杜比视界无法带入影片文件：其图层无法合并，或转码配置只转换音频。未生成影片文件。光盘保持不变。",
  "transcoding.job.reason.discVideoNotCarried":
    "DVD 标题的某一部分没有视频，因此未生成文件。光盘保持原样。",
  "transcoding.job.reason.discAudioNotCarried":
    "DVD 标题的音轨都不在其视频文件中，因此未生成文件。光盘保持原样。",
  "transcoding.job.reason.dolbyVisionSourceUnsupported":
    "此文件的杜比视界无法带入此编码。HEVC 中的杜比视界 Profile 7 和 8 可以带入 AV1 或 HEVC，Profile 5 只能带入 HEVC。请选择保留 HDR 并舍弃杜比视界的转码配置。",
  "transcoding.job.reason.dolbyVisionSettingUnsupported":
    "此文件带有杜比视界，只有 10 位软件编码才能保留（AV1 用 SVT-AV1 或 libaom，HEVC 用 x265），而转码配置的设置排除了这一点。",
  "transcoding.job.reason.dolbyVisionLost":
    "转码结果丢失了源文件的杜比视界，因此未加入媒体库。",
  "transcoding.job.reason.tonemapDolbyVisionIpt":
    "源为 Dolby Vision 配置文件 5，没有可转换为 SDR 的 HDR10 画面。",
  "transcoding.job.reason.tonemapSourceUnknown":
    "源为 HDR，但其分析未说明是 PQ 还是 HLG，因此无法转换为 SDR。",
  "transcoding.job.reason.dolbyVisionNeedsMasteringDisplay":
    "x265 只有在具备 HDR10 母版显示器信息时才能写入此文件的杜比视界，而源文件没有。已保留原文件。请为此标题选择保留 HDR 并舍弃杜比视界的转码配置，或编码 AV1 的转码配置。",
  "transcoding.job.reason.inputSeekFailed":
    "ffmpeg 无法在源中跳转到起点，输出将从错误的时间开始。",
  "transcoding.job.reason.inputSeekLandedLate":
    "ffmpeg 在源中的跳转两次都落在所请求的时间之后，画面将不是所请求的画面。",
  "transcoding.job.reason.guardDolbyVision":
    "编码器无法写入杜比视界：只有 SVT-AV1、libaom 和 x265 能写入，且须为 10 位。",
  "transcoding.job.phase.encoding": "编码中",
  "transcoding.job.phase.assembling": "合并分段中",
  "transcoding.job.phase.placing": "正在验证并放置",
  "transcoding.job.phase.appending": "正在添加光盘分段",
  "transcoding.job.source.mapped": "从工作节点主机上映射的存储读取源文件。",
  "transcoding.job.source.link": "通过连接读取源文件。",
  "transcoding.job.source.linkFallback": "通过连接读取源文件：{{reason}}",
  "transcoding.job.sourceFallback.invalid": "映射的路径不可用",
  "transcoding.job.sourceFallback.inScratch":
    "映射的路径位于工作节点的临时文件夹内",
  "transcoding.job.sourceFallback.notFound": "找不到映射的文件",
  "transcoding.job.sourceFallback.notAFile": "映射的路径不是文件",
  "transcoding.job.sourceFallback.permissionDenied":
    "工作节点无权读取映射的文件",
  "transcoding.job.sourceFallback.sizeDiffers": "映射文件的大小不一致",
  "transcoding.job.sourceFallback.sampleDiffers": "映射文件的内容不一致",
  "transcoding.job.sourceFallback.ioError": "读取映射的文件失败",
  "transcoding.job.sourceFallback.timedOut": "读取映射的文件耗时过长",
  "transcoding.job.sourceFallback.readFailed":
    "在某次处理过程中映射的文件无法继续读取",
  "transcoding.job.sourceFallback.failedEarlier":
    "映射的文件在之前的处理中失败",
  "transcoding.job.sourceFallback.sourceUnreadable":
    "Scryer 无法读取源文件以进行校验",
  "transcoding.job.sourceFallback.proofMalformed":
    "源文件已存储的内容校验数据格式错误",
  "activity.importFilter.pending": "待处理",
  "activity.importFilter.blocked": "已封锁",
  "activity.importFilter.failed": "失败",
  "activity.activityFilter.downloading": "下载中",
  "activity.activityFilter.queued": "已排入队列",
  "activity.activityFilter.paused": "已暂停",
  "activity.activityFilter.postProcessing": "后续处理中",
  "activity.activityFilter.seeding": "做种中",
  "activity.activityFilter.warning": "警告",
  "activity.historyFilter.all": "全部",
  "activity.scryerSubmitted": "由 Scryer 提交",
  "activity.selectAllImportItems": "选择所有导入项目",
  "activity.selectImportItem": "选择导入项目",
  "activity.selectedImportCount": "已选择 {{count}} 个",
  "activity.importEmpty": "没有导入项目。",
  "activity.activeImport.cancelling": "正在取消",
  "activity.activeImport.phase.queued": "排队等待导入",
  "activity.activeImport.phase.extracting": "正在解压缩",
  "activity.activeImport.phase.placing": "正在放置",
  "activity.activeImport.phase.copying": "正在复制",
  "activity.activeImport.phase.verifying": "校验中",
  "activity.activeImport.phase.finalizing": "正在完成",
  "activity.activeImport.showFewer": "显示较少进行中的导入",
  "activity.activeImport.showMore": "显示更多进行中的导入（{{count}}）",
  "activity.seeding.showFewer": "显示较少做种中的下载",
  "activity.seeding.showMore": "显示更多做种中的下载（{{count}}）",
  "activity.activityEmpty": "没有进行中的下载。",
  "activity.queueStale": "队列数据已过期；显示上次成功刷新的结果。",
  "queue.title": "标题",
  "queue.client": "客户端",
  "queue.status": "状态",
  "queue.source": "来源",
  "queue.progress": "进度",
  "queue.size": "大小",
  "queue.state.queued": "排队中",
  "queue.state.downloading": "下载中",
  "queue.state.verifying": "校验中",
  "queue.state.repairing": "修复中",
  "queue.state.extracting": "解压中",
  "queue.state.postProcessing": "后处理中",
  "queue.state.paused": "已暂停",
  "queue.state.completed": "已完成",
  "queue.state.importedSeeding": "已导入 · 做种中",
  "queue.state.importing": "正在导入",
  "queue.state.importPending": "待导入",
  "queue.state.waitingForDiskSpace": "等待磁盘空间",
  "activity.refreshTimedOut": "刷新超时",
  "activity.refreshBehind": "队列刷新未取得最新更新。请重试。",
  "activity.retry": "重试",
  "activity.loadMore": "加载更多",
  "activity.staleData": "显示上次成功的结果。刷新失败。",
  "activity.countUnknown": "导入关注计数尚无法使用",
  "activity.runningJobs": "长时间执行的工作：{{count}}",
  "activity.countStale": "导入关注计数可能已过期",
  "queue.state.importBlocked": "进口受阻",
  "queue.state.warning": "警告",
  "queue.state.failed": "失败",
  "queue.state.ignored": "已忽略",
  "queue.state.unknown": "未知",
  "queue.retryImportNow": "立即重试导入",
  "queue.retryImportNowSuccess": "导入即将开始。",
  "queue.retryImportNowFailed": "无法重试导入。",
  "queue.manualImport": "手动导入",
  "queue.manualImporting": "正在加入队列…",
  "queue.transfer.copying": "正在复制",
  "queue.transfer.extracting": "正在解压缩",
  "queue.transfer.finalizing": "正在完成",
  "queue.manualImportQueued": "手动导入已加入队列。",
  "queue.manualImportFailed": "手动导入失败。",
  "queue.manualImportMultipleEpisodes": "此文件包含多集",
  "queue.manualImportMultipleEpisodesLabel": "为此文件分配多集",
  "queue.manualImportApplySuggestions": "全部应用建议",
  "queue.manualImportApplySuggestionsSelected": "对所选项应用建议",
  "queue.manualImportSelectAll": "全选",
  "queue.manualImportSelectNone": "全不选",
  "queue.manualImportSelectInvert": "反选",
  "queue.manualImportSelectMatching": "选择匹配项",
  "queue.manualImportSelectMatchingLabel": "文件名包含…",
  "queue.manualImportSelectedCount": "已选择 {{count}} 项",
  "queue.manualImportQueueFiles": "将 {{count}} 个文件加入队列",
  "queue.manualImportQueueSelectedFiles": "将所选的 {{count}} 个文件加入队列",
  "queue.manualImportQueueFiles.one": "将 {{count}} 个文件加入队列",
  "queue.manualImportQueueSelectedFiles.one":
    "将所选的 {{count}} 个文件加入队列",
  "queue.manualImportSelectedOnlyHint": "只有所选的行会加入队列",
  "queue.manualImportSkipSelected": "跳过所选项",
  "queue.manualImportAssignSelected": "为所选项指定目标…",
  "queue.manualImportTargetFilterLabel": "筛选导入目标",
  "queue.manualImportTargetListLabel": "导入目标",
  "queue.manualImportTargetNoMatches": "没有匹配的目标。",
  "queue.manualImportTargetSelectPlaceholder": "选择目标…",
  "queue.manualImportScanningFiles": "正在扫描文件…",
  "queue.manualImportExtractingArchives":
    "正在解压缩压缩包。这可能需要一些时间…",
  "queue.manualImportVerdict.UPGRADE": "升级",
  "queue.manualImportVerdict.EQUAL": "质量相同",
  "queue.manualImportVerdict.DOWNGRADE": "降级",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "新文件",
  "queue.manualImportVerdictEstimated": "估计",
  "queue.removeFailed": "移除失败",
  "queue.manualImportTooltip": "手动导入可用于需要关注的队列项。",
  "queue.releaseTitle": "发布资源",
  "queue.blockReason": "阻止原因",
  "queue.blockReasonFallbackUnassigned":
    "自动导入无法识别媒体库标题。请指定标题后继续。",
  "queue.blockReasonFallbackEpisodic":
    "自动导入无法确定唯一的季和集映射。请打开手动导入并指定正确的季和集。",
  "queue.blockReasonFallbackReview":
    "自动导入需要人工检查。请打开手动导入并确认文件映射后继续。",
  "queue.seeding.stateSeeding": "做种中",
  "queue.seeding.stateGoalMet": "已达成做种目标",
  "queue.seeding.stateHeldPrivate": "做种中 · 私人",
  "queue.seeding.stateNeverRemove": "永久做种",
  "queue.seeding.ratio": "分享率 {{value}}",
  "queue.seeding.seedTime": "已做种 {{value}}",
  "queue.seeding.private": "私人 Tracker",
  "queue.seeding.privateTooltip":
    "私人 Tracker。除非达成做种配置文件目标，否则 Scryer 不会主动从客户端移除此种子。",
  "queue.errorCode": "错误代码",
  "queue.showDetails": "显示详情",
  "queue.hideDetails": "隐藏详情",
  "queue.assignTitle": "指定标题",
  "queue.reassignTitle": "更改标题",
  "queue.assignTitleTitle": "指定下载标题",
  "queue.assignTitleDescription":
    "选择此被阻止的下载所属的库标题。 Scryer 将在分配后重新检查导入。",
  "queue.assignTitlePlaceholder": "搜索标题…",
  "queue.assignTitleResults": "匹配的标题",
  "queue.assignTitleEmpty": "未找到匹配的标题。",
  "queue.assignTitleSearchHint": "输入作品名称以搜索…",
  "queue.assignTitleQueued": "已分配标题。进口将被重新评估。",
  "queue.assignTitleFailed": "分配标题失败。",
  "queue.assignTitleBeforeImport": "在开始手动导入之前指定标题。",
  "queue.ignore": "忽略",
  "queue.dismissImportWarning": "关闭警告 — 继续做种",
  "queue.resumeImportTracking": "恢复导入追踪",
  "queue.state.importDismissed": "已关闭导入警告",
  "activity.importFilter.dismissed": "已关闭的警告",
  "queue.importTrackingFailed": "无法变更导入追踪。",
  "queue.importDismissedSuccess":
    "已关闭警告。下载客户端项目、做种与文件均未变更。可在“已关闭的警告”中找到它以恢复追踪。",
  "queue.importTrackingResumed": "已恢复导入追踪。一般导入检查仍然适用。",
  "queue.importCancelRequested": "已请求取消导入。",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "只能关闭被封锁的导入，也只能恢复已关闭的导入。请刷新队列后再试一次。",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "此下载没有经过验证的 Scryer 抓取纪录。它未被加入黑名单或删除，也未要求替代搜索。",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "此客户端项目现在属于另一个下载。请刷新队列后再试一次。",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "此下载已导入、失败或被忽略，因此其警告无法再变更。",
  "queue.ignoreSuccess": "下载被忽略。",
  "queue.ignoreFailed": "无法忽略下载。",
  "queue.releaseHeldSources": "释放保留的源文件",
  "queue.releaseHeldSourcesConfirmTitle": "释放保留的源文件？",
  "queue.releaseHeldSourcesConfirmDescription":
    "{{client}} 中的 {{download}} 已完成导入，但其源文件仍被保留。释放后将解除此下载所有导入的保留。临时解压文件夹仅在其中所有视频均已导入且没有其他用途时才会删除。",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}} 设置为移除已完成的下载。Scryer 确认导入后，此下载及其文件将从下载器中移除。",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}} 设置为保留已完成的下载，因此此下载将保留在下载器中。",
  "queue.releaseHeldSourcesSuccess": "已释放保留的源文件。",
  "queue.releaseHeldSourcesFailed": "无法释放保留的源文件。",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "由于字幕仍需处理，源文件被保留。释放后将停止等待并清除警告。",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "由于删除此导入所替换的文件未完成，源文件被保留。",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "此下载的压缩包解压失败，未解压的压缩包从未被导入。只有在证明每个预期文件都已导入时，释放才会将此下载标记为已导入，下载器才可能将其移除；从未导入的内容会一并被移除。",
  "queue.releaseHeldSourcesReasonUnknown":
    "Scryer 没有记录这些源文件被保留的原因。只有在证明每个预期文件都已导入时，释放才会将此下载标记为已导入，下载器才可能将其移除；其中从未导入的内容会一并被移除。",
  "queue.releaseHeldSourcesTitles": "此次释放涉及：{{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}} 会在满足做种要求后移除已完成的下载。Scryer 确认导入后，此下载及其文件将在做种结束时移除。",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "Scryer 无法确定释放后 {{client}} 将如何处理此下载。",
  "queue.releaseHeldSourcesAwaitingImport":
    "已释放保留的源文件。下载尚未完全导入，因此已返回导入流程，未移除任何内容。",
  "queue.releaseHeldSourcesNotSettled":
    "已释放保留的源文件，但无法更新该下载。请再次释放以完成。",
  "queue.releaseHeldSourcesUnproven":
    "已释放保留的源文件，但无法证明此下载的每个文件都已导入，因此未将其标记为已导入，也未清理任何内容。请导入其余文件或自行移除此下载。",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "已释放保留的源文件，但该下载未完成结算，也未清理任何内容。",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "部分临时解压文件夹已保留：{{reasons}}。",
  "queue.releaseHeldSourcesPreservedNotOwned": "无法确认所有权",
  "queue.releaseHeldSourcesPreservedUnsafe": "内容异常或无法读取",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo": "包含从未导入的视频",
  "queue.releaseHeldSourcesPreservedInUse": "其他导入仍需要",
  "queue.releaseHeldSourcesPreservedUnverified": "无法确认已导入的文件",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "移除失败",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "未能确认该下载已导入",
  "queue.releaseHeldSourcesPreservedLookupIncomplete": "无法检查所有文件夹",
  "queue.markFailedSearchAgain": "封锁、删除数据并重新搜索",
  "queue.markFailedOnly": "封锁并删除数据",
  "queue.markFailedSearchSuccess": "已要求封锁及删除数据；已启用重新搜索。",
  "queue.markFailedOnlySuccess": "已要求封锁及删除数据，不重新搜索。",
  "queue.markFailedFailed": "标记下载失败时发生错误。",
  "queue.bulkIgnoreSuccess": "已忽略 {{count}} 个下载。",
  "queue.bulkIgnorePartial": "已忽略 {{count}} 个下载；{{failed}} 个失败。",
  "queue.bulkIgnoreFailed": "忽略选择的下载失败。",
  "queue.pause": "暂停",
  "queue.pauseSuccess": "下载已暂停。",
  "queue.pauseFailed": "暂停下载失败。",
  "queue.resume": "恢复",
  "queue.resumeSuccess": "下载已恢复。",
  "queue.passwordRetryAccepted": "已更新密码并接受重试。",
  "queue.passwordRetryRefused": "下载客户端拒绝了重试。下载已保留。",
  "queue.passwordRetryUncertain":
    "重试结果不确定。下载在等待核对期间保留；尚未发送另一次重试。",
  "queue.passwordRetryFailed": "无法开始密码重试。请刷新工作以检查其当前状态。",
  "queue.resumeFailed": "恢复下载失败。",
  "queue.deleting": "删除中…",
  "queue.deleteQueued": "移除已加入队列。",
  "queue.deleteFailed": "删除下载失败。",
  "queue.removeFromDownloader": "从下载器中移除",
  "queue.deleteConfirmTitle": "移除下载",
  "queue.deleteConfirmDescription":
    "确定要从队列中移除此下载吗？此操作无法撤销。",
  "queue.bulkDeleteQueued": "已将 {{count}} 个下载从下载器中移除排入队列。",
  "queue.bulkDeletePartial": "已排入移除 {{count}} 个下载；{{failed}} 个失败。",
  "queue.bulkDeleteFailed": "删除选择的下载失败。",
  "queue.bulkDeleteConfirmTitle": "从下载器中移除选择项目",
  "queue.bulkDeleteConfirmDescription":
    "确定要从下载器中移除选择的 {{count}} 个下载？它们的文件会保留在磁盘上。移除成功后它们将被忽略。",
  "queue.removeDialog.deleteFiles": "删除已下载的文件",
  "queue.removeDialog.filesDeleted": "下载客户端会连同此下载一起删除其文件。",
  "queue.removeDialog.filesKept":
    "下载的文件会保留在磁盘上。只移除下载器中的条目。",
  "queue.seedingWarning.unmet":
    "此种子尚未达到做种目标。移除后会立即停止做种。",
  "queue.seedingWarning.unknown":
    "Scryer 无法判断此种子是否已达到做种目标。移除后会立即停止做种。",
  "queue.markFailedConfirmDescription":
    "该发布会被加入屏蔽列表，下载客户端会删除此下载及其文件。",
  "queue.manualUnavailableForResult": "此结果不支持手动入队。",
  "queue.belowMinimumSeeders": "做种数低于该索引器的最低要求。",
  "importHistory.retry": "重试导入",
  "importHistory.retryHelp":
    "使用当前分配和质量配置重新评估已下载的文件，不会重新下载。",
  "importHistory.retryWithPassword": "使用密码重试导入",
  "importHistory.passwordRequired": "需要密码",
  "importHistory.passwordPlaceholder": "压缩包密码",
  "importHistory.showPassword": "显示密码",
  "importHistory.hidePassword": "隐藏密码",
  "importHistory.retrySuccess": "已开始重新导入",
  "system.title": "系统健康",
  "system.diagnosticsBundle.download": "下载诊断包",
  "system.diagnosticsBundle.preparing": "正在准备诊断…",
  "system.diagnosticsBundle.helper":
    "将日志、指标和设置摘要打包成一个文件发给维护者。诊断包已尽力脱敏，可以安全地在 Discord 工单中分享，但不建议在 GitHub issue 或 Discord 公开频道中分享。",
  "system.logLevel.all": "所有层级",
  "system.logLevel.warn": "警告",
  "system.logLevel.info": "信息",
  "system.logLevel.debug": "调试",
  "system.logLevel.trace": "跟踪",
  "system.copyEventJson": "复制事件 JSON",
  "system.diagnosticsBundle.failed": "无法下载诊断包。",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "请重新登录后下载诊断。",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "下载诊断需要系统设置权限。",
  "system.diagnosticsBundle.refusal.failed":
    "无法生成诊断包。详情请查看服务器日志。",
  "system.jobsTitle": "工作机会",
  "system.auditTitle": "稽核",
  "system.auditLoaded": "已加载稽核记录。",
  "system.auditEmpty": "未找到稽核事件。",
  "system.auditTarget": "目标",
  "system.auditStream": "串流",
  "system.loaded": "系统状态已加载。",
  "system.notReady": "服务未就绪。",
  "system.serviceReady": "服务已就绪",
  "system.monitoredTitlesLabel": "监控中的标题",
  "system.dbPathLabel": "数据库路径",
  "system.totalTitlesLabel": "标题总数",
  "system.usersLabel": "用户",
  "system.facetLabel": "媒体类型",
  "system.recentEventSample": "近期事件样本",
  "system.sourcesTitle": "数据源",
  "system.sourcesSupport":
    "如果这些服务为您的媒体库提供了帮助，请考虑捐赠支持。",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "已知用户",
  "settings.user": "用户",
  "settings.createUser": "创建用户",
  "settings.username": "用户名",
  "settings.password": "密码",
  "settings.passwordMinLengthError": "密码长度必须至少为 {{min}} 个字符。",
  "settings.permissions": "权限",
  "settings.noUsers": "没有已加载的用户。",
  "settings.temporaryPassword": "暂时密码",
  "settings.resetPassword": "重设密码",
  "settings.setTemporaryPassword": "设置暂时密码",
  "settings.temporaryPasswordHelp": "用户下次登录时必须变更此密码。",
  "settings.passwordChangeRequired": "必须变更密码",
  "settings.temporaryPasswordResetTitle": "重设用户密码",
  "settings.temporaryPasswordResetDescription":
    "这将撤销 {{name}} 的使用中登录阶段，并要求其在本地登录后选择新密码。",
  "settings.apiKey": "API 密钥",
  "settings.existingIndexers": "现有索引器",
  "settings.indexerProvider": "提供者",
  "settings.indexerInteractiveSearch": "手动",
  "settings.indexerAutoSearch": "自动",
  "settings.indexerStatus": "状态",
  "settings.indexerDisabledUntil": "退避 {{time}}",
  "settings.indexerCoolingDownUntil": "冷却中 · {{time}} 恢复",
  "settings.indexerCoolingDownHelp":
    "索引器要求 Scryer 放慢速度。搜索将自动恢复。",
  "settings.indexerLastError": "错误 {{time}}",
  "settings.indexerLastSearched": "搜索于 {{time}}",
  "settings.indexerNoActivity": "无活动",
  "settings.indexerSyncNow": "立即同步索引器",
  "settings.indexerUpdate": "更新索引器",
  "settings.indexerCreate": "创建索引器",
  "settings.indexerCreateNew": "创建新的索引器",
  "settings.indexerManagedParentHint": "此索引器由上层提供方管理。",
  "settings.indexerConfirmDiscardTitle": "放弃当前的索引器编辑？",
  "settings.indexerConfirmDiscardDescription":
    "您当前的索引器编辑内容将会遗失。",
  "settings.indexerFilterPlaceholder": "按提供者类型过滤",
  "settings.noIndexersFound": "未找到索引器。",
  "settings.indexerConfig": "插件配置",
  "settings.indexerDynamicFieldsLoading": "正在加载此选项的字段…",
  "settings.indexerDynamicFieldsError": "无法加载此选项的字段：{{error}}",
  "settings.indexerLoginChallengeLoading": "正在加载登录图片…",
  "settings.indexerLoginChallengeImageAlt": "登录图片",
  "settings.indexerLoginChallengeError": "无法加载登录图片：{{error}}",
  "settings.indexerLoginChallengeRefresh": "换一张",
  "settings.indexerLoginChallengeRefusal.malformed": "无法读取插件的登录图片。",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "此索引器要求一种 Scryer 无法显示的登录验证。",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "登录图片的格式 Scryer 不显示。",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "登录图片太大，无法显示。",
  "settings.advancedConfig": "进阶设置",
  "settings.managedIndexerBadge": "受管理",
  "settings.managedByIndexer": "由 {{name}} 管理",
  "settings.managedByParent": "由上层提供方管理",
  "settings.managesIndexerCount": "管理 {{count}} 个索引器",
  "settings.managedIndexerReadOnly": "此索引器由外部提供方管理，在此处为唯读。",
  "settings.indexerRateLimits": "速率限制",
  "settings.indexerDownloadClient": "下载客户端",
  "settings.indexerDownloadClientLabel": "{{name}} 的下载客户端",
  "settings.indexerDownloadClientAutomatic": "自动路由",
  "settings.indexerDownloadClientLoading": "正在加载下载客户端…",
  "settings.indexerDownloadClientLoadRetry": "重试加载客户端",
  "settings.indexerDownloadClientCatalogStale":
    "客户端目录可能已过期。请刷新以检视最新项目。",
  "settings.indexerDownloadClientSelectionInvalid": "选择的下载客户端无效。",
  "settings.indexerDownloadClientNotApplicable": "不适用于此通讯协议",
  "settings.indexerDownloadClientDisabled": "下载客户端已禁用",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}} 已禁用。在启用之前抓取将会失败。",
  "settings.indexerDownloadClientChooseAutomatic": "使用自动路由",
  "settings.indexerDownloadClientInvalidOption": "无效：{{name}}",
  "settings.indexerDownloadClientInvalidMissing": "选择的客户端不存在。",
  "settings.indexerDownloadClientInvalidIncompatible":
    "选择的客户端与此索引器通讯协议不相容。",
  "settings.indexerDownloadClientInvalidUnavailable":
    "选择的客户端当前无法使用。",
  "settings.downloadClientDeleteConfirmDescription":
    "确定要删除 {{name}} 吗？任何对应至此客户端的索引器将恢复为“自动”。",
  "settings.mfa": "多要素验证 (MFA)",
  "settings.passkey": "通行密钥",
  "settings.setUp": "已设置",
  "settings.notSetUp": "未设置",
  "settings.resetMfa": "重设 MFA",
  "settings.resetMfaConfirm":
    "确定要重设 {{name}} 的身分验证要素吗？所有使用中登录阶段与已注册的验证要素都将被撤销。他们将需要再次使用其主要证书。若登录政策要求 MFA，他们将需要注册新的通行密钥或验证器；否则下次密码登录将无需注册即可成功。",
  "settings.loginEnabled": "已启用登录",
  "settings.loginDisabled": "已禁用登录",
  "settings.accountOrigin.scryer": "Scryer 账号",
  "settings.accountOrigin.mediaServerLogin": "由 {{provider}} 登录创建",
  "settings.accountOrigin.mediaServerLoginUnknown": "由媒体服务器登录创建",
  "settings.linkedMediaServer": "已链接 {{provider}}",
  "settings.enableLogin": "启用登录",
  "settings.disableLogin": "禁用登录",
  "settings.disableLoginConfirm":
    "确定要禁用 {{name}} 的登录功能吗？其证书与要素将会保留，但现有的登录阶段将被撤销。",
  "settings.rules": "自定义规则",
  "settings.noRulesFound": "未配置自定义规则。",
  "settings.trashPacksTitle": "TRaSH Guides 区域包",
  "settings.trashPacksHelp":
    "源自 TRaSH Guides 的纯打分包。默认关闭。启用后的包会应用于所有符合其条件的条目；设置标签筛选可将其收窄到符合包的区域意图或所列标签的条目。",
  "settings.trashPackFrenchConflict":
    "“{{name}}”已启用。启用其他法语包前请先将其停用。",
  "settings.ruleCreate": "创建规则",
  "settings.ruleCreateNew": "创建新规则",
  "settings.ruleCopyAsCustom": "复制为自订规则",
  "settings.ruleUpdate": "更新规则",
  "settings.ruleApplyTemplate": "套用模板",
  "settings.ruleConfirmDiscardTitle": "放弃当前的规则编辑？",
  "settings.ruleConfirmDiscardDescription": "您当前的规则编辑内容将会遗失。",
  "settings.ruleDisabledReason.RULE_INPUT_RETIRED":
    "使用了已淘汰的 input.release.guide_facts；启用前请更新规则源代码",
  "settings.ruleDisabledReason.UNRECOGNIZED":
    "Scryer 因此版本无法识别的原因停用了此规则。",
  "settings.ruleDescription": "描述",
  "settings.ruleRegoSource": "Rego 源码",
  "settings.ruleAppliedFacets": "适用类型",
  "settings.ruleAppliedFacetsHelp": "留空则适用于所有媒体类型。",
  "settings.ruleValidating": "验证中…",
  "settings.ruleValid": "规则有效。",
  "settings.ruleValidationRequired": "名称和 Rego 源码为必填项。",
  "settings.ruleLibrary": "规则库",
  "settings.ruleLibraryDescription":
    "预置规则，一键即可添加。选择模板以填充编辑器。",
  "settings.ruleLibraryAll": "全部",
  "settings.scoringNavRules": "规则",
  "settings.scoringNavCommunity": "社区",
  "settings.communityRulePacks": "可用的规则包",
  "settings.communityRulePacksAllInstalled": "所有社区规则包均已安装。",
  "settings.rulePackAuthor": "作者",
  "settings.rulePackInstall": "安装",
  "settings.rulePackInstalling": "正在安装…",
  "settings.rulePackTagFilter": "标签过滤器",
  "settings.rulePackTagFilterAll": "所有条目",
  "settings.rulePackFacetScopeAll": "整个规则包适用于",
  "settings.rulePackFacetScopeLast":
    "规则必须至少保留一种媒体类型。要完全停用规则，请将其关闭。",
  "settings.rulePackFacetScopeNowhere":
    "此规则不适用于任何内容：规则包不再涵盖它所限定的媒体类型。请选择一种以重新使用它。",
  "settings.rulePackFacetScopeRule": "{{name}} 的媒体类型",
  "settings.ruleLibraryCommunityEmpty":
    "没有可用的社区规则包。刷新插件注册表以检查新包。",
  "settings.arrImportAction": "从 Arr 导入",
  "settings.ruleAiPrompt": "AI 提示词",
  "settings.ruleAiPromptTitle": "使用 AI 创建规则",
  "settings.ruleAiPromptDescription":
    "描述您想要的结果，然后将提示词复制到 AI 助理中。",
  "settings.ruleAiPromptOutcome": "预期结果",
  "settings.ruleAiPromptOutcomePlaceholder":
    "例如：为具备日语音讯的发布版本给予 100 分。",
  "settings.ruleAiPromptCopy": "复制提示词",
  "settings.ruleAiPromptCopied": "已复制",
  "settings.arrImportTitle": "导入 Arr 自订格式",
  "settings.arrImportSource": "来源应用程序",
  "settings.arrImportJson": "自订格式 JSON",
  "settings.arrImportJsonPlaceholder": "粘贴单一自订格式或自订格式数组。",
  "settings.arrImportReviewAction": "审查格式",
  "settings.arrImportReview": "已准备好翻译 {{count}} 个自订格式",
  "settings.arrImportNoFormats": "在此 JSON 中找不到有效的自订格式。",
  "settings.arrImportInvalidJson":
    "请粘贴由 Sonarr 或 Radarr 导出的有效 JSON。",
  "settings.arrImportRefusalTooLarge":
    "请粘贴不超过 {{maxBytes}} 字节的 JSON。",
  "settings.arrImportRefusalEmpty": "请至少粘贴一个自订格式。",
  "settings.arrImportRefusalTooMany":
    "每次最多粘贴 {{maxFormats}} 个自订格式。",
  "settings.arrImportReviewFailed": "无法审查这些自订格式。",
  "settings.arrImportScore": "分数",
  "settings.arrImportScoreRequired": "在翻译前请为 {{name}} 输入整数分数。",
  "settings.arrImportSuggestedScore": "建议分数：{{score}}。",
  "settings.arrImportUseSuggestion": "使用建议",
  "settings.arrImportScoreReasonExported": "使用导出内容中包含的分数。",
  "settings.arrImportScoreReasonDefault":
    "使用导出内容的默认分数；下方有其他配置文件选择可用。",
  "settings.arrImportScoreReasonPreference": "格式名称表示一种偏好。",
  "settings.arrImportScoreReasonPenalty": "格式名称识别了不想要的内容。",
  "settings.arrImportScoreReasonExtras": "该格式看似识别了额外附加内容或范例。",
  "settings.arrImportAmbiguousScore":
    "此格式有多个建议分数。请选择您想套用的分数。",
  "settings.subtitles": "字幕",
  "settings.subtitlesDescription":
    "设置字幕语言、比对阈值、同步行为以及提供方连接。",
  "settings.existingSubtitleProviders": "已设置的字幕提供方",
  "settings.subtitleProviderType": "提供方",
  "settings.subtitleProviderStatus": "状态",
  "settings.subtitleProviderFacets": "内容类型",
  "settings.subtitleProviderFacetsHelp":
    "Scryer 仅会针对所选的内容类型向此提供方搜索字幕。插件推荐会填入这些默认值，但不会限制您的选择。",
  "settings.subtitleProviderEmpty": "尚未设置任何字幕提供方。",
  "settings.subtitleProviderCreate": "添加字幕提供方",
  "settings.subtitleProviderCreateNew": "创建新的字幕提供方",
  "settings.subtitleProviderEdit": "编辑字幕提供方",
  "settings.subtitleProviderConfirmDiscardTitle": "放弃当前的字幕提供方编辑？",
  "settings.subtitleProviderConfirmDiscardDescription":
    "您当前的字幕提供方编辑内容将会遗失。",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "已创建字幕提供方。",
  "settings.subtitleProviderUpdated": "已更新字幕提供方。",
  "settings.subtitleProviderDeleted": "已删除 {{name}}。",
  "settings.subtitleProviderNoActivity": "尚无活动",
  "settings.subtitleProviderDisabledUntil": "已禁用至 {{time}}",
  "settings.subtitleProviderLastError": "上次错误于 {{time}}",
  "settings.subtitleProviderUnknownType":
    "此提供方类型已安装，但其字段架构结构尚不可用。",
  "settings.subtitleProviderSecretStored": "保留已保存的值，除非手动替换",
  "settings.sub.languages": "字幕语言",
  "settings.sub.languagePickerAriaLabel": "选择字幕语言",
  "settings.sub.languagePickerSelect": "选择语言...",
  "settings.sub.languagePickerSearch": "搜索语言...",
  "settings.sub.languagePickerEmpty": "未找到语言",
  "settings.sub.languagePickerRemove": "删除{{language}}",
  "settings.sub.hiPreference": "听力障碍人士",
  "settings.sub.forcedOnly": "仅强制字幕",
  "settings.sub.minScoreSeries": "剧集最低匹配分数",
  "settings.sub.minScoreMovie": "电影最低匹配分数",
  "settings.sub.minScoreHelp":
    "低于此分数的字幕将被跳过。剧集需要更高的阈值，因为剧集级别的匹配必须精确。",
  "settings.sub.searchInterval": "搜索间隔（小时）",
  "settings.sub.autoDownload": "导入时自动下载",
  "settings.sub.excludeAi": "排除 AI 翻译的字幕",
  "settings.sub.excludeMachine": "排除机器翻译的字幕",
  "settings.sub.hiExclude": "排除听障字幕",
  "settings.sub.hiAccept": "接受听障字幕",
  "settings.sub.hiRequire": "要求听障字幕",
  "settings.sub.forcedRow": "强制",
  "settings.sub.addForcedRow": "也需要强制字幕",
  "settings.sub.addFullRow": "也需要完整字幕",
  "settings.sub.profilesTitle": "语言配置",
  "settings.sub.profilesDescription":
    "每个媒体库需要的字幕语言。没有配置的媒体库使用默认配置。",
  "settings.sub.profileNew": "新建配置",
  "settings.sub.profileEdit": "编辑配置",
  "settings.sub.profileDefaultBadge": "默认",
  "settings.sub.profileNoLanguages": "无语言",
  "settings.sub.profileNoLanguagesHelp": "没有语言的配置不需要任何字幕。",
  "settings.sub.libraryProfiles": "媒体库配置",
  "settings.sub.libraryProfileLabel": "{{library}} 的配置",
  "settings.sub.profileAudioCondition": "音频条件",
  "settings.sub.profileAudioAny": "始终",
  "settings.sub.profileAudioSkip": "音频为此语言时跳过",
  "settings.sub.profileAudioOnly": "仅当音频为此语言时",
  "settings.sub.profileCutoff": "截止",
  "settings.sub.profileCutoffHelp": "找到此项后停止搜索。",
  "settings.sub.profileCutoffNone": "需要所有语言",
  "settings.sub.profileCutoffAny": "任意一种语言",
  "settings.sub.profileSaved": "已保存配置 {{name}}。",
  "settings.sub.profileDeleted": "已删除配置 {{name}}。",
  "settings.sub.profileDeleteConfirm": "删除字幕配置 {{name}}?",
  "settings.sub.profileDeleteDescription":
    "仍被媒体库或作品使用的配置无法删除。",
  "settings.sub.profileInUseByLibrary":
    "媒体库 {{library}} 正在使用此字幕配置。请先为它选择其他配置。",
  "settings.sub.profileInUseByTitle":
    "作品 {{title}} 正在使用此字幕配置。请先为它选择其他配置。",
  "settings.sub.libraryProfileSaved": "已更新 {{library}} 的字幕配置。",
  "settings.sub.removeLanguageRow": "移除此行",
  "settings.sub.countImageSubtitles": "计入内嵌图形字幕",
  "settings.sub.countImageSubtitlesHelp":
    "视频内的 PGS 和 VobSub 轨道算作该语言。关闭后仍会下载文本字幕。评论轨道从不计入。",
  "settings.sub.syncEnabled": "自动校正字幕时间轴",
  "settings.sub.syncEnabledHelp": "使用音频分析来修正已下载字幕的时间偏移。",
  "settings.sub.syncThresholdSeries": "自动更正低于此分数（系列）",
  "settings.sub.syncThresholdMovie": "自动更正低于此分数（电影）",
  "settings.sub.syncThresholdHelp":
    "低分字幕更有可能出现时间问题。高于此分数的字幕被认为是适时的。",
  "settings.sub.syncMaxOffset": "最大校正（秒）",
  "settings.sub.syncMaxOffsetHelp":
    "跳过大于此值的时间变化，以避免损坏可能已经足够接近的字幕。",
  "settings.sub.syncPluginRequiredTitle": "需要增强字幕同步插件",
  "settings.sub.syncPluginRequiredDescription":
    "安装 {{plugin}} 以解除锁定自动时间校准设置。",
  "settings.sub.syncPluginLoadingCatalog": "正在检查插件目录…",
  "settings.sub.syncPluginInstall": "安装插件",
  "settings.sub.syncPluginInstalling": "正在安装…",
  "settings.sub.syncPluginUnavailable": "插件目录中未提供增强字幕同步插件。",
  "settings.sub.syncPluginBlocked": "无法安装增强字幕同步插件：{{reason}}",
  "settings.sub.syncPluginDisabled":
    "增强字幕同步已安装但已禁用。请在“插件”中启用它以使用时间校准。",
  "settings.sub.syncPluginInstalled": "已安装 {{plugin}}",
  "settings.sub.syncPluginLoadFailed": "无法加载插件目录。",
  "settings.sub.syncPluginInstallFailed": "无法安装 {{plugin}}：{{error}}",
  "settings.postProcessing": "后处理",
  "settings.pp.title": "后处理脚本",
  "settings.pp.description":
    "导入媒体后脚本会自动运行。阻塞脚本按优先顺序执行。即发即忘脚本并行运行，不会延迟导入管道。",
  "settings.pp.noScripts": "未配置后处理脚本。",
  "settings.pp.name": "脚本名称",
  "settings.pp.namePlaceholder": "例如通知丛",
  "settings.pp.descriptionLabel": "描述",
  "settings.pp.descriptionPlaceholder": "这个脚本有什么作用？",
  "settings.pp.scriptType": "脚本类型",
  "settings.pp.filePath": "文件路径",
  "settings.pp.filePathHelp": "服务器上可执行脚本的路径。",
  "settings.pp.blocking": "阻塞",
  "settings.pp.fireAndForget": "发射即忘",
  "settings.pp.executionMode": "执行模式",
  "settings.pp.timeout": "超时（秒）",
  "settings.pp.timeoutLabel": "超时",
  "settings.pp.priority": "优先级",
  "settings.pp.priorityHelp": "数字较小的先运行。",
  "settings.pp.facets": "适用于",
  "settings.pp.debug": "捕获脚本输出",
  "settings.pp.runHistory": "运行历史",
  "settings.pp.noRuns": "尚未执行死刑。",
  "settings.pp.outputNotCaptured":
    "未捕获输出。对此脚本启用调试模式以查看输出。",
  "settings.pp.envHeading": "环境变量",
  "settings.pp.envDescription":
    "脚本会在 SCRYER_METADATA 中接收 JSON 负载，以及下方显示的便利变量。当 Scryer 没有这些数据时，值可能为 null。",
  "settings.pp.created": "脚本已创建。",
  "settings.pp.updated": "脚本已更新。",
  "settings.pp.deleted": "脚本已删除。",
  "settings.pp.toggled": "脚本{{state}}。",
  "settings.pp.createNewScript": "创建新脚本",
  "settings.pp.confirmDiscardTitle": "放弃当前的后处理脚本编辑？",
  "settings.pp.confirmDiscardDescription":
    "您当前的后处理脚本编辑内容将会遗失。",
  "settings.pp.inlineShellConfirmTitle": "允许内嵌 Shell 脚本？",
  "settings.pp.inlineShellConfirmDescription":
    "内嵌后处理脚本会在导入完成后通过服务器 shell 执行。请仅保存您已审查并信任的脚本。",
  "settings.pp.inlineShellConfirm": "允许内嵌 Shell",
  "settings.plugins": "插件",
  "settings.scripts": "脚本",
  "settings.pluginRuntimeMemoryEstimate": "预估的插件执行阶段内存用量",
  "settings.pluginsRefresh": "刷新注册表",
  "settings.pluginAutoUpdateEnabled": "自动更新插件补丁",
  "settings.pluginAutoUpdateEnabledHelp":
    "启用后，计划任务“Plugin Catalog Refresh”（或手动运行该任务）会将官方插件更新到最新补丁版本，例如 1.0.1 → 1.0.2，并在有可用的优化构建时为已安装版本安装该构建。次版本和主版本仍由运维人员控制。",
  "settings.pluginsUpdateAll": "全部更新",
  "settings.pluginsUpdatingAll": "正在全部更新…",
  "settings.host": "主机",
  "settings.port": "端口",
  "settings.baseUrl": "基础 URL",
  "settings.externalUrl": "外部 URL",
  "settings.externalUrlHint":
    "用于 Jellyfin 或 Emby 播放链接的浏览器公开 URL。",
  "label.watchIn": "观看于",
  "settings.pluginsInstalled": "已安装",
  "settings.pluginsAvailable": "可用",
  "settings.pluginsNoInstalled": "没有已安装的插件。",
  "settings.pluginsNoAvailable": "没有匹配当前过滤条件的插件。",
  "settings.pluginsNoPlugins": "未找到插件。刷新注册表以检查可用插件。",
  "settings.pluginAllCategories": "所有分类",
  "settings.pluginCategoryIndexer": "索引器",
  "settings.pluginCategoryUsenetIndexer": "Usenet 索引器",
  "settings.pluginCategoryTorrentIndexer": "Torrent 索引器",
  "settings.pluginCategoryDownloadClient": "下载客户端",
  "settings.pluginCategoryArchiveExtractor": "压缩包提取",
  "settings.pluginCategoryNotification": "通知",
  "settings.pluginCategorySubtitleProvider": "字幕提供程序",
  "settings.pluginOfficialOnly": "仅官方",
  "settings.pluginInstall": "安装",
  "settings.pluginInstalling": "安装中…",
  "settings.pluginInstallDownloading": "正在下载",
  "settings.pluginInstallVerifying": "正在验证",
  "settings.pluginInstallInstalling": "正在安装",
  "settings.pluginUninstall": "卸载",
  "settings.pluginRevertToBundled": "恢复为内置版本",
  "settings.pluginRevert": "恢复",
  "settings.pluginUninstallWarning":
    "卸载此插件会永久删除它的所有设置。若要保留设置，请改为停用插件。",
  "settings.pluginRevertToBundledWarning":
    "这会移除 '{{name}}' 的已下载覆盖版本，并恢复为内置插件。",
  "settings.pluginBuiltin": "内置",
  "settings.pluginInstalled": "已安装",
  "settings.pluginOfficial": "官方",
  "settings.pluginVerifiedCommunity": "已验证社区",
  "settings.pluginUnverified": "未验证",
  "settings.pluginOverride": "覆盖",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "更新：v{{version}}",
  "settings.pluginUpgrade": "升级到 v{{version}}",
  "settings.pluginOptimizedBuildAvailable": "优化构建可用",
  "settings.pluginInstallOptimizedBuild": "安装优化构建",
  "status.pluginInstalled": "插件'{{name}}'已安装。",
  "status.pluginInstallAlreadyInProgress": "插件“{{name}}”已在安装或升级中。",
  "status.pluginInstallFailedWithReason": "无法安装插件“{{name}}”：{{reason}}",
  "status.pluginRevertedToBundled": "插件'{{name}}'已恢复为内置版本。",
  "status.pluginUninstalled": "插件'{{name}}'已卸载。",
  "status.pluginUpgraded": "插件'{{name}}'已升级到 v{{version}}。",
  "status.pluginsUpgradeQueued": "已将 {{count}} 个插件的升级加入队列。",
  "status.pluginAutoUpdateSettingsSaved": "插件自动更新设置已保存。",
  "status.pluginToggled": "插件'{{name}}'已{{state}}。",
  "status.catalogRefreshed": "插件目录已刷新。",
  "form.indexerNamePlaceholder": "我的 Newznab 索引器",
  "form.indexerRateLimitSeconds": "查询间的最少秒数",
  "form.indexerRateLimitSecondsPlaceholder": "无延迟",
  "form.indexerRateLimitSecondsInvalid":
    "查询间的最少秒数必须是整数，留空表示无延迟。",
  "form.indexerMaxQueriesPerMinute": "每分钟最多查询次数",
  "form.indexerMaxQueriesPerMinutePlaceholder": "无限制",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "每分钟最多查询次数必须是至少 1 的整数，留空表示无限制。",
  "form.indexerMaxRequestsPerMonth": "每月最多请求次数",
  "form.indexerMaxGrabsPerMonth": "每月最多抓取次数",
  "form.indexerMonthlyLimitPlaceholder": "无限制",
  "form.indexerMonthlyLimitHelp":
    "只计算此 Scryer 实例观察到的流量。抓取会在获取发布前预留，若结果不确定则仍计入。限制于每月 1 日 00:00 UTC 重设。",
  "form.indexerMaxRequestsPerMonthInvalid":
    "每月最多请求次数必须是至少 1 的整数，留空表示无限制。",
  "form.indexerMaxGrabsPerMonthInvalid":
    "每月最多抓取次数必须是至少 1 的整数，留空表示无限制。",
  "form.indexerMaxRequestsPerDay": "每天最多请求次数",
  "form.indexerMaxGrabsPerDay": "每天最多抓取次数",
  "form.indexerDailyLimitHelp":
    "每日限制按 UTC 日历日计算，每天 00:00 UTC 重置。",
  "form.indexerMaxRequestsPerDayInvalid":
    "每天最多请求次数必须是至少 1 的整数，留空表示无限制。",
  "form.indexerMaxGrabsPerDayInvalid":
    "每天最多抓取次数必须是至少 1 的整数，留空表示无限制。",
  "form.providerTypePlaceholder": "提供者类型",
  "form.subtitleProviderValidation": "名称与提供方类型为必填。",
  "form.subtitleProviderFacetsRequired":
    "请至少选择一种内容类型。Scryer 不会搜索未设置任何类型的提供方。",
  "form.apiKeyInputPlaceholder": "API 密钥",
  "form.apiKeyStoredPlaceholder": "已存储（留空以保留）",
  "form.usernamePlaceholder": "用户名",
  "form.passwordPlaceholder": "密码",
  "form.newPasswordPlaceholder": "新密码",
  "form.indexerValidation": "名称、提供者类型和基础 URL 为必填项。",
  "qualityProfile.noProfilesFound": "未找到配置。",
  "qualityProfile.createNewProfile": "创建新质量配置文件",
  "qualityProfile.editProfile": "编辑质量配置",
  "qualityProfile.confirmDiscardTitle": "放弃当前的质量配置文件编辑？",
  "qualityProfile.confirmDiscardDescription":
    "您当前对质量配置文件的编辑将会遗失。",
  "qualityProfile.profileNameLabel": "配置名称",
  "qualityProfile.qualityTiersAndArchival": "质量级别与存档质量",
  "qualityProfile.qualityPreference": "质量偏好",
  "qualityProfile.noQualityTiersSelected": "未选择质量级别。",
  "qualityProfile.removeQualityTier": "移除 {{value}} 质量级别",
  "qualityProfile.addQualityTier": "将 {{value}} 添加到选择",
  "qualityProfile.availableQualityTiers": "可用质量级别",
  "qualityProfile.allQualityTiersSelected": "已选择所有已知质量级别。",
  "qualityProfile.archivalQuality": "存档质量",
  "qualityProfile.archivalQualityInfo": "用于长期保存的质量级别。",
  "qualityProfile.qualityTiers": "质量级别",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "允许 HDR",
  "qualityProfile.detectedHdrAllowedInfo":
    "允许检测为 HDR 的版本（HDR10、HLG、Dolby Vision 等）。注意：许多版本名称不明确包含 HDR，因此不保证能完全过滤 HDR 版本。",
  "qualityProfile.allowUnknownQuality": "允许未知质量",
  "qualityProfile.allowUnknownQualityInfo":
    "允许解析器规则无法识别质量的版本。这有助于处理不常见的编码，但可能允许低置信度的匹配。",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "允许 Dolby Vision 版本。某些显示器无法正确渲染 Dolby Vision 内容，因此可能并非所有人都需要。",
  "qualityProfile.preferRemux": "偏好 Remux",
  "qualityProfile.preferRemuxInfo":
    "Remux 是物理媒体的完整质量副本。主要适用于 Audiophile 人格。",
  "qualityProfile.allowBdDisk": "BD 光盘",
  "qualityProfile.allowBdDiskInfo":
    "允许 BD/光盘映像版本（ISO/蓝光光盘样式）通过配置。",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "允许升级",
  "qualityProfile.allowUpgradesInfo":
    "允许已管理的副本稍后被更好的匹配替换，但不会超过所选的存档质量。",
  "qualityProfile.sourceAllowlist": "来源",
  "qualityProfile.videoCodecAllowlist": "视频编码器",
  "qualityProfile.audioCodecAllowlist": "音频编码器",
  "qualityProfile.sourceAllowlistInfo":
    "仅允许匹配所选来源值的版本（例如 WEB-DL、HDTV）。",
  "qualityProfile.sourceBlocklistDefault": "默认不应用来源阻止。",
  "qualityProfile.videoCodecAllowlistInfo":
    "仅允许使用这些视频编码器编码的版本。",
  "qualityProfile.videoCodecBlocklistDefault": "默认没有阻止的视频编码器。",
  "qualityProfile.audioCodecAllowlistInfo": "仅允许匹配音频编码器的版本。",
  "qualityProfile.audioCodecBlocklistDefault": "默认没有阻止的音频编码器。",
  "qualityProfile.noSelectedItems": "未选择。",
  "qualityProfile.aboutSection": "关于 {{title}}",
  "qualityProfile.useDefaultQualityFallback": "使用默认质量回退",
  "qualityProfile.defaultCategoryProfiles": "默认分类配置",
  "qualityProfile.scoringAndPreferences": "评分与偏好",
  "qualityProfile.scoringAndPreferencesInfo":
    "控制版本的排名和过滤方式。设置评分人格、偏好和升级行为。",
  "qualityProfile.facetPersonaUseDefault": "使用默认",
  "qualityProfile.scoringPersona": "评分人格",
  "qualityProfile.scoringPersonaInfo":
    "优先考虑不同版本质量的预设评分权重。大多数用户推荐使用 Balanced。",
  "qualityProfile.personaBalanced": "均衡",
  "qualityProfile.personaAudiophile": "发烧友",
  "qualityProfile.personaEfficient": "高效",
  "qualityProfile.personaCompatible": "兼容",
  "qualityProfile.scoringOverrides": "评分覆盖",
  "qualityProfile.scoringOverridesInfo":
    "无论选择何种人格，都覆盖特定评分行为。保留为「默认」以使用人格的设置。",
  "qualityProfile.overrideAllowX265Non4k": "非 4K 允许 x265",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "允许 4K 以下分辨率的 x265/HEVC 编码版本。某些设备在较低分辨率下难以处理 x265。",
  "qualityProfile.overrideBlockDvNoFallback": "阻止无回退的 DV",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "阻止缺少 HDR10 回退层的 Dolby Vision 版本，这些版本在非 DV 显示器上可能显示绿色/紫色。",
  "qualityProfile.overridePreferCompact": "偏好紧凑编码",
  "qualityProfile.overridePreferCompactInfo":
    "奖励较小的、带宽效率高的编码。适用于存储有限或通过较慢连接串流。",
  "qualityProfile.overridePreferLossless": "偏好无损音频",
  "qualityProfile.overridePreferLosslessInfo":
    "为无损音轨的版本加分（TrueHD、FLAC、DTS-HD MA）。",
  "qualityProfile.overrideBlockUpscaled": "阻止 AI 放大",
  "qualityProfile.overrideBlockUpscaledInfo":
    "阻止经过 AI 放大的版本。这些版本通常有瑕疵且非真正的原生分辨率。",
  "qualityProfile.cutoffTier": "阈值级别",
  "qualityProfile.cutoffTierInfo":
    "达到此质量级别（或更高）后停止升级。防止不必要的重新下载。",
  "qualityProfile.cutoffNone": "无阈值",
  "qualityProfile.minScoreToGrab": "抓取最低分数",
  "qualityProfile.minScoreToGrabInfo":
    "仅抓取达到或超过此阈值分数的版本。留空表示无最低要求。",
  "qualityProfile.minScorePlaceholder": "无最低要求",
  "qualityProfile.confirmDeleteTitle": "删除质量配置",
  "qualityProfile.confirmDeleteDescription":
    "您确定要删除质量配置文件“{{name}}”吗？此操作无法撤消。",
  "qualityProfile.deleteDisabledInUse":
    "该配置文件正在使用中。删除之前，将其从所有标题和类别默认值中删除。",
  "episode.details": "详情",
  "episode.search": "搜索",
  "episode.blocklist": "阻止列表",
  "episode.overview": "概览",
  "episode.fileOnDisk": "磁盘文件",
  "episode.airDate": "播出日期",
  "episode.numberLabel": "集数",
  "episode.quality": "质量",
  "episode.missing": "缺失",
  "episode.airingToday": "今日播出",
  "episode.notAired": "未播出",
  "episode.noBlockedReleases": "此剧集没有记录任何已阻止的发布资源。",
  "episode.untitledRelease": "未命名发布",
  "episode.filler": "填充集",
  "episode.recap": "回顾集",
  "episode.titleTba": "待定",
  "episode.special": "特别篇",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "替代",
  "seasonSection.seasonSearchResults": "{{season}} 搜索结果",
  "seasonSection.noEpisodeRecords": "此季度没有单集记录。",
  "seriesOverview.selectColumn": "选择",
  "seriesOverview.layoutSeasonOther": "其他集数",
  "seriesOverview.officialEpisodeNumber": "官方集数：{{number}}",
  "seriesOverview.selectEpisodeForDelete": "选择 {{name}}",
  "seriesOverview.selectSeasonForDelete": "选择 {{name}} 中的所有单集",
  "seriesOverview.deleteSelectedEpisodeFiles": "删除选择的 {{count}} 个文件",
  "seriesOverview.deleteEpisodeFilesTitle": "删除选择的单集文件",
  "seriesOverview.deleteEpisodeFilesDescription":
    "这将永久删除磁盘上选择单集的文件。单集记录将会保留。",
  "seriesOverview.deleteEpisodeFilesSummary":
    "横跨 {{episodes}} 个单集的 {{files}} 个文件",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "{{count}} 个文件无法预览，删除时可能会失败。",
  "mediaFile.pendingScan": "待扫描",
  "mediaFile.scanFailed": "扫描失败",
  "mediaFile.reviewRequired": "需要审查",
  "mediaFile.discReviewInventory":
    "来自最新检查的标题。在您保存经过验证的选择前，已保存的选择与单集对应将保持不变。",
  "scoring.current": "当前分数",
  "scoring.score": "分数",
  "scoring.previous": "先前分数",
  "scoring.change": "变化",
  "scoring.decision": "决定",
  "scoring.manualOverride": "手动选择",
  "scoring.needsRefresh": "需要刷新",
  "scoring.timeSensitive": "具时效性",
  "scoring.customRule": "自订规则",
  "scoring.systemRule": "系统规则",
  "scoring.rejected": "已拒绝",
  "scoring.refreshOne": "刷新分数",
  "scoring.refreshSelected": "刷新分数",
  "scoring.refreshFailed": "无法刷新分数。请检查您的选择项目与权限。",
  "mediaFile.primary": "主要",
  "mediaFile.additional": "附加",
  "mediaFile.makePrimary": "设为主要",
  "mediaFile.audioCount": "{{count}} 个音频",
  "mediaFile.commentary": "评论音轨",
  "mediaFile.audioDescription": "口述影像",
  "mediaFile.hearingImpaired": "听障辅助字幕",
  "mediaFile.program": "节目 {{id}}",
  "mediaFile.discTitle": "光碟播放标题",
  "mediaFile.discReviewAction": "光碟需要关注",
  "mediaFile.discOutcomeAutomatic":
    "正在播放标题 {{id}} ({{duration}})，系统已自动选择最长的完整标题。",
  "mediaFile.discOutcomeManual":
    "正在播放标题 {{id}} ({{duration}})，由您手动选择。此光碟已关闭自动选择。",
  "mediaFile.discOutcomeUnselected": "无法选择可播放的标题。请在下方选择一个。",
  "mediaFile.discOutcomeIncomplete":
    "选择的标题检查未完成 ({{status}})。请选择完整的标题或重新检查文件。",
  "mediaFile.discChooseTitle": "应播放哪个标题",
  "mediaFile.discAutomaticCurrent": "当前标题 {{id}}",
  "mediaFile.discTitleChapterCount": "{{count}} 个章节",
  "mediaFile.discTitleAudioCount": "{{count}} 条音讯轨",
  "mediaFile.discTitleNotSelectable": "检查状态：{{status}}",
  "mediaFile.discTitleMissing": "光碟上已不存在",
  "mediaFile.discPlaying": "播放中",
  "mediaFile.discUseTitle": "使用此标题",
  "mediaFile.discStreamsAndChapters": "串流与章节",
  "mediaFile.discTechnicalDetails": "技术详细数据",
  "mediaFile.discTitleIdentity": "标题 {{id}}",
  "mediaFile.discInspectTitles": "检查标题串流与章节",
  "mediaFile.discAngleInventory":
    "{{count}} 个视角。可用时媒体检查将涵盖第一视角。",
  "mediaFile.discTitleAliases": "等效标题 ID：{{ids}}",
  "mediaFile.discTitleBudgetExhausted": "此标题的检查已达探测上限。",
  "mediaFile.discTitleStreams": "标题串流",
  "mediaFile.discTitleStreamsUnknown": "未恢复此标题的串流中继数据。",
  "mediaFile.discTitleChapters": "标题章节",
  "mediaFile.discTitleChaptersUnknown": "未恢复此标题的章节中继数据。",
  "mediaFile.discChapterIdentity": "章节 {{id}}",
  "mediaFile.discEpisodeMapping": "将光碟标题对应至单集",
  "mediaFile.discMappingScope":
    "为每个已编排的播放标题选择一个单集。未对应的标题不会使该单集变为可用。ISO 镜像保持为单一文件。",
  "mediaFile.discMappingSave": "保存单集对应",
  "mediaFile.discMappingFailed": "无法保存单集对应",
  "mediaFile.discMappingLoading": "正在加载单集…",
  "mediaFile.discMappingNone": "无对应单集",
  "mediaFile.discAutomatic": "自动选择最长有效标题",
  "mediaFile.discSaving": "正在检查标题…",
  "mediaFile.discSelectionFailed": "无法保存光碟标题选择",
  "mediaFile.analysisHeading": "媒体检查状态：{{status}}",
  "mediaFile.analysisLatestInspection": "最新检查状态：{{status}}，于 {{time}}",
  "mediaFile.analysisPreviousRetained": "保留先前的保存检查结果。",
  "mediaFile.analysisNoneSaved": "此文件尚未保存任何检查记录。",
  "mediaFile.analysisBudgetExhausted": "检查预算额度已耗尽。",
  "mediaFile.analysisSummary":
    "片长 {{duration}} · 整体 {{overall}} · 视频 {{video}}",
  "mediaFile.analysisBudgetStopped": "检查达到探测上限后已停止。",
  "mediaFile.analysisProgram": "节目 {{id}}",
  "mediaFile.analysisProgramStreams": "串流 {{ids}}",
  "mediaFile.analysisSelected": "已选择",
  "mediaFile.analysisChapters": "章节",
  "mediaFile.analysisAttachments": "附件",
  "mediaFile.analysisUnknownType": "未知类型",
  "mediaFile.analysisBytes": "{{count}} 个字节",
  "mediaFile.analysisCaptionService":
    "{{standard}} 隐藏字幕服务 {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "未知语言",
  "mediaFile.streamUnknownCodec": "未知编码",
  "mediaFile.streamLanguage": "语言",
  "mediaFile.streamProfileLevel": "配置文件 / 等级",
  "mediaFile.streamBitrate": "比特率",
  "mediaFile.streamEstimatedBitrate": "估计比特率",
  "mediaFile.streamDimensions": "分辨率尺寸",
  "mediaFile.streamPixelFormat": "像素格式 / 色深",
  "mediaFile.streamFieldOrder": "图场顺序",
  "mediaFile.streamAspectRotation": "宽高比 / 旋转",
  "mediaFile.streamDeclaredFrameRate": "标称帧率",
  "mediaFile.streamObservedFrameRate": "实测帧率",
  "mediaFile.streamVfrUnknown": "未知可变帧率",
  "mediaFile.streamVfrObserved": "检测到可变帧率 (VFR)",
  "mediaFile.streamVfrNotObserved": "固定帧率 (CFR)",
  "mediaFile.streamHdr": "HDR 信号",
  "mediaFile.streamNoHdr": "无",
  "mediaFile.streamColor": "色彩原色 / 传输特性 / 矩阵",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "母带亮度",
  "mediaFile.streamDolbyVision": "Dolby Vision 配置文件 / 相容性",
  "mediaFile.streamChannels": "声道 / 声道配置",
  "mediaFile.streamSampleRate": "取样率 / 格式",
  "mediaFile.streamSampleDepth": "取样深度",
  "mediaFile.streamUnknownLayout": "未知配置",
  "mediaFile.diagnose": "检查结构标头",
  "mediaFile.diagnosing": "正在检查标头…",
  "mediaFile.diagnosticsFailed": "无法检查此文件",
  "mediaFile.diagnosticsScope":
    "局部标头取样不会验证每个封包或解码后的画面及音讯内容。",
  "mediaFile.diagnosticsRead": "{{bytes}} 个字节读取于 {{milliseconds}} 毫秒内",
  "mediaFile.diagnosticsSamples":
    "已取样 {{packets}} 个传输封包与 {{frames}} 个影格标头",
  "mediaFile.diagnosticsCoverage": "已检查来源字节的 {{percent}}%",
  "mediaFile.diagnosticsRanges": "已检查的字节范围",
  "mediaFile.diagnosticsTruncated": "由于达到报告上限，省略了部分范围或警告。",
  "mediaFile.subtitleCount": "{{count}} 个字幕",
  "mediaFile.delete": "删除文件",
  "mediaFile.deletePermanently": "永久删除",
  "mediaFile.deleteRecycleHint":
    "删除会将文件移到回收站，可从回收站恢复。其 .nfo 和字幕文件保留在原处。",
  "mediaFile.markBad": "标记为不良",
  "mediaFile.markBadFile": "标记为不良：{{file}}",
  "mediaFile.numberedVersion": "文件版本 {{number}}",
  "mediaFile.markBadDescription":
    "将 {{file}} 报告为不良。接下来的处理由报告规则或管理员决定。",
  "mediaFile.markBadOnly": "仅标记为不良",
  "mediaFile.markBadOnlyHint":
    "将文件保留在磁盘上并标记为不良，使相同的文件不会再次导入此作品。",
  "mediaFile.markBadDeleteSearch": "标记为不良、删除并搜索",
  "mediaFile.markBadDeleteSearchHint": "同时请管理员删除文件并搜索替代品。",
  "mediaFile.markBadReason": "此文件有什么问题？",
  "mediaIssue.reasonLabel": "原因",
  "mediaIssue.reason.corrupted": "无法播放，或播放时损坏",
  "mediaIssue.reason.wrongContent": "电影或集数错误",
  "mediaIssue.reason.wrongLanguage": "音讯语言错误",
  "mediaIssue.reason.audioOutOfSync": "音讯不同步",
  "mediaIssue.reason.poorQuality": "远低于标示的质量",
  "mediaIssue.reason.other": "其他问题",
  "mediaFile.submitBadReport": "提交报告",
  "mediaFile.markBadSubmitted": "已提交不良媒体报告",
  "mediaFile.markBadApplied": "已将文件标记为不良",
  "mediaFile.markBadDeleting": "已将文件标记为不良。正在删除并搜索替代文件。",
  "mediaFile.markBadSubmitFailed":
    "无法提交报告。请确认此版本仍可用后再试一次。",
  "mediaIssue.reviewTitle": "不良媒体审查",
  "mediaIssue.reviewHint": "标记为不良的文件可从其作品的已封锁发布中取消标记。",
  "mediaIssue.library": "媒体库",
  "mediaIssue.reviewStatus": "审查状态",
  "mediaIssue.pending": "待审查",
  "mediaIssue.approved": "已接受",
  "mediaIssue.rejected": "已拒绝",
  "mediaIssue.canceled": "已取消",
  "mediaIssue.allReports": "所有报告",
  "mediaIssue.noPending": "此媒体库没有等待审查的报告。",
  "mediaIssue.noReports": "此媒体库没有不良媒体报告。",
  "mediaIssue.reportsFailed": "无法加载报告。请刷新后再试一次。",
  "mediaIssue.previousPage": "上一页",
  "mediaIssue.nextPage": "下一页",
  "mediaIssue.viewReport": "检视报告",
  "mediaIssue.hideReport": "隐藏报告",
  "mediaIssue.episodes": "集数",
  "mediaIssue.requestedAction": "要求的动作",
  "mediaIssue.approvedAction": "已采取的动作",
  "mediaIssue.executionError": "执行错误",
  "mediaIssue.notStarted": "尚未开始任何动作",
  "mediaIssue.blocked": "已标记为不良",
  "mediaIssue.deleting": "正在删除",
  "mediaIssue.deleteFailed": "删除失败",
  "mediaIssue.noEligibleRelease": "没有符合条件的替代发布",
  "mediaIssue.downloadQueued": "已将替代下载加入队列",
  "mediaIssue.replacementImported": "已导入替代品",
  "mediaIssue.searching": "替代搜索",
  "mediaIssue.delete": "删除",
  "mediaIssue.deleteTitle": "要删除此文件并重新搜索吗？",
  "mediaIssue.deleteHint":
    "文件会被标记为不良并删除，连同留在其下载文件夹中的任何副本。接着 Scryer 会搜索替代品。",
  "mediaIssue.deleteRecycleHint":
    "文件会被标记为不良并移至回收站，连同留在其下载文件夹中的任何副本。接着 Scryer 会搜索替代品。",
  "mediaIssue.deletePermanentHint":
    "回收站已关闭。文件会被标记为不良并永久删除，连同留在其下载文件夹中的任何副本。接着 Scryer 会搜索替代品。",
  "mediaIssue.deleteAndSearch": "删除并搜索",
  "mediaIssue.markBadKeepFile": "标记为不良，保留文件",
  "mediaIssue.markBadTitle": "要将此文件标记为不良吗？",
  "mediaIssue.markBadHint":
    "文件会保留在磁盘上。相同的文件不会再次导入此作品。",
  "mediaIssue.rejectTitle": "要拒绝此报告吗？",
  "mediaIssue.hardLinkedPair":
    "此文件与下载文件夹中的副本为硬链接，两个名称指向相同的数据。只有两个名称都删除时才会释放空间。请删除两个名称，或取消。",
  "mediaIssue.deleteBothNames": "删除两个名称",
  "mediaIssue.unexpectedPreviewScope":
    "预览未精确识别出单一媒体文件，因此无法删除此文件。",
  "mediaIssue.reviewSaved": "已保存审查。切换至“所有报告”以查看其执行状态。",
  "mediaIssue.recycleBinUnavailable":
    "回收站已开启但无法使用，因此未删除任何内容。请检查其设置，或将文件标记为不良并保留。",
  "mediaIssue.remediationUnavailable": "此报告不符合所选动作的条件。",
  "mediaIssue.reportedFileChanged":
    "报告的文件已与报告不符。请针对当前的文件提出新的报告。",
  "mediaIssue.reject": "拒绝",
  "mediaIssue.rejectHint": "文件不会被标记为不良，磁盘上的内容也不会变更。",
  "subtitle.batchProgress": "正在搜索字幕：已处理 {{completed}} / {{total}}。",
  "subtitle.batchCompleted":
    "字幕搜索完成：已下载 {{downloaded}} 个，{{warnings}} 个项目有警告。",
  "subtitle.batchRunFailed": "字幕搜索失败。请检查工作详细数据后重试。",
  "subtitle.batchSearch": "搜索字幕",
  "subtitle.batchQueued": "已在背景将字幕搜索加入队列。",
  "subtitle.batchFailed": "无法将字幕搜索加入队列。",
  "subtitle.batchSelectionInvalid": "请从同一部剧集中选择 1 到 1000 集。",
  "subtitle.batchLanguagesRequired": "搜索前请先设置想要的字幕语言。",
  "subtitle.batchAlreadyRunning": "已有一个逐集字幕批次正在执行。",
  "subtitle.search": "搜索字幕",
  "subtitle.searching": "搜索中...",
  "subtitle.download": "下载",
  "subtitle.downloading": "正在下载...",
  "subtitle.noResults": "没有找到字幕",
  "subtitle.score": "得分",
  "subtitle.scoreWithValue": "得分：{{score}}",
  "subtitle.hearingImpaired": "听障",
  "subtitle.forced": "强制",
  "subtitle.aiTranslated": "AI 翻译",
  "subtitle.machineTranslated": "机器翻译",
  "subtitle.external": "外部",
  "subtitle.manualSearch": "手动搜索",
  "subtitle.providersRequiredTitle": "需要字幕提供方",
  "subtitle.providersRequiredBody":
    "搜索字幕前，请先添加并启用至少一个字幕提供方。",
  "subtitle.providersRequiredAction": "开启字幕提供方设置",
  "subtitle.providerUnavailableTitle": "字幕服务不可用",
  "subtitle.providerUnavailableBody": "该文件的字幕服务当前不可用。",
  "subtitle.subtitlesDisabledTitle": "字幕下载已关闭",
  "subtitle.subtitlesDisabledBody":
    "搜索字幕前，请先在字幕设置中开启字幕下载。",
  "subtitle.blocklist": "阻止列表",
  "subtitle.blocklisted": "字幕已添加到阻止列表",
  "subtitle.deleteTitle": "删除此字幕文件?",
  "subtitle.deletePermanentHint": "文件会被永久删除，不会移到回收站。",
  "subtitle.deleted": "字幕已删除",
  "subtitle.onDisk": "磁盘上",
  "subtitle.adjusted": "已调整",
  "subtitle.releaseInfo": "发布资源",
  "subtitle.provider": "提供商",
  "subtitle.flags": "标记",
  "subtitle.synced": "已同步",
  "settings.fillerPolicyLabel": "填充集策略",
  "settings.fillerPolicyDownloadAll": "下载所有集数",
  "settings.fillerPolicySkipFiller": "跳过填充集",
  "settings.recapPolicyLabel": "回顾集策略",
  "settings.recapPolicyDownloadAll": "下载所有集数",
  "settings.recapPolicySkipRecap": "跳过回顾集",
  "settings.releaseNumberingLabel": "发布版本编号顺序",
  "settings.releaseNumberingAuto": "自动",
  "settings.releaseNumberingOfficial": "官方顺序",
  "settings.releaseNumberingAlternate": "替换顺序",
  "settings.releaseNumberingDvd": "DVD 顺序",
  "settings.releaseNumberingHelper":
    "如何读取发布名称中的集数。选择替换顺序或 DVD 顺序时，剧集也会按该顺序列出各集。",
  "settings.libraryNumberingLabel": "媒体库编号",
  "settings.libraryNumberingOfficial": "官方季别",
  "settings.libraryNumberingCommunity": "社区季别",
  "settings.libraryNumberingSameAsOfficial": "此剧集与官方相同",
  "settings.libraryNumberingSwitchTitle": "依新的媒体库编号重新命名文件",
  "settings.libraryNumberingSwitched": "媒体库编号已变更",
  "settings.monitorSpecialsLabel": "监控特别篇和 OVA",
  "settings.monitorSpecialsDescription": "添加动漫时自动监控特别篇和 OVA",
  "settings.monitorSpecialsSeriesLabel": "监控特别篇",
  "settings.monitorSpecialsSeriesDescription": "添加剧集时自动监控特别篇",
  "settings.interSeasonMoviesLabel": "季间剧场版",
  "settings.interSeasonMoviesDescription": "为季间的正典剧场版创建叙事条目",
  "settings.monitorFillerMoviesLabel": "监控填充电影",
  "settings.monitorFillerMoviesDescription":
    "将分类为填充内容的电影包含在下载队列中",
  "settings.afterFileDelete": "删除文件后",
  "settings.afterFileDeleteStopMonitoring": "停止监控",
  "settings.afterFileDeleteKeepMonitoring": "继续监控",
  "settings.importModeLabel": "导入模式",
  "settings.importModeDescription":
    "选择 Scryer 在完成验证的媒体库导入后，是保留下载端的文件还是将其移除。",
  "settings.importModeHardlinkCopy": "硬链接 / 复制",
  "settings.importModeMove": "移动",
  "settings.setPermissionsLinuxLabel": "设置 Unix 权限",
  "settings.setPermissionsLinuxDescription":
    "在 Unix 导入时套用设置的文件权限模式与群组。数字群组视为 GID。",
  "settings.fileChmodLabel": "文件 chmod",
  "settings.folderChmodLabel": "文件夹 chmod",
  "settings.chownGroupLabel": "群组拥有者",
  "settings.fileChmodDeriveFromFolder": "衍生自文件夹 chmod",
  "settings.chmodPresetOwnerWriteEveryoneRead": "拥有者可写入，其他人唯读",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "拥有者与群组可写入，其他人唯读",
  "settings.chmodPresetOwnerGroupWrite": "拥有者与群组可写入",
  "settings.chmodPresetOwnerWriteGroupRead": "拥有者可写入，群组唯读",
  "settings.chmodPresetEveryoneWrite": "所有人皆可写入",
  "settings.chmodPresetCustom": "自订",
  "settings.sidecarFilesTitle": "Sidecar 文件",
  "settings.libraryFullHashBackfillTitle": "后台哈希",
  "settings.libraryFullHashBackfillLabel": "每晚计算文件哈希",
  "settings.libraryFullHashBackfillDescription":
    "每晚读取此媒体库中的每个文件一次，记录其完整内容哈希。对于磁盘保持休眠的媒体库，请关闭此项；此后仅在移动、导入或检查需要时才读取文件哈希。",
  "settings.libraryFullHashBackfillDisableTitle": "关闭夜间哈希？",
  "settings.libraryFullHashBackfillDisableWarning":
    "禁用此项会降低 Scryer 确保某些文件移动 100% 安全的能力。",
  "settings.libraryFullHashBackfillDisableConfirm": "关闭",
  "settings.libraryFullHashBackfillEnabledStatus": "已为此媒体库开启夜间哈希。",
  "settings.libraryFullHashBackfillDisabledStatus":
    "已为此媒体库关闭夜间哈希。",
  "settings.identityStorageTitle": "身分与保存空间",
  "settings.mediaProfilesTitle": "媒体配置文件",
  "settings.mediaProfilesHelp":
    "保留为“继承目录默认值”以遵循目录设置，或针对个别媒体库进行覆写。解析后的值显示在各控制项下方。",
  "settings.importBehaviorTitle": "导入行为",
  "settings.libraryUnsavedChanges": "未保存的变更",
  "settings.nfoWriteOnImportLabel": "导入时写入 NFO",
  "settings.nfoWriteOnImportDescription":
    "在导入的媒体旁写入 Kodi/Jellyfin/Emby 兼容的 .nfo 元数据文件；已存在的 .nfo 文件绝不会被覆盖",
  "settings.plexmatchWriteOnImportLabel": "导入时写入 .plexmatch",
  "settings.plexmatchWriteOnImportDescription":
    "写入 Plex 提示文件以实现精确的剧集匹配",
  "settings.minAvailabilityLabel": "最低可用性",
  "settings.minAvailability.default": "使用媒体库默认值",
  "settings.minAvailability.announced": "已公布",
  "settings.minAvailability.in_cinemas": "院线上映中",
  "settings.minAvailability.released": "已发行",
  "status.titleRequired": "标题为必填项。",
  "status.facetRequired": "类型为必填项。",
  "status.catalogAddSuccess": "已将 {{name}} 添加到目录。",
  "status.catalogAddSuccessAutoSearch":
    "已将 {{name}} 添加到目录。自动搜索已加入队列。",
  "status.requestSubmitted": "已提交 {{name}} 的请求。",
  "status.queueSuccess": "已将 {{name}} 加入队列",
  "status.primaryMovieFileUpdated": "主要电影文件已更新",
  "status.primaryEpisodeFileUpdated": "主要单集文件已更新",
  "status.blocklistEntryCleared": "已移除被封锁的发布版本",
  "status.episodeFilesDeleteQueued": "已将 {{count}} 个单集文件的删除加入队列",
  "status.episodeFilesDeleted": "已删除 {{count}} 个单集文件",
  "status.mediaFileDeleteQueued": "已将媒体文件的删除加入队列",
  "status.mediaFileDeleted": "已删除媒体文件",
  "libraryFiles.manage": "管理文件",
  "libraryFiles.openTitle": "打开作品",
  "libraryFiles.allSeasons": "所有季",
  "libraryFiles.unassignedOnly": "仅未分配",
  "libraryFiles.noMatches": "没有符合这些筛选条件的文件。",
  "libraryFiles.clearFilters": "清除筛选",
  "libraryFiles.selectPage": "选择此页的所有文件",
  "libraryFiles.deleteFiles": "删除文件",
  "libraryFiles.deleteRecycleHint":
    "删除会将这些文件移到回收站，可从回收站恢复。其 .nfo 和字幕文件保留在原处。",
  "libraryFiles.excludedCount": "不会删除：{{count}}",
  "libraryFiles.excluded.linkedFilm": "此文件与另一部作品的关联电影共用。",
  "libraryFiles.excluded.preview": "无法检查此文件的删除。",
  "libraryFiles.excluded.folderUnknown": "标题文件夹未知。",
  "libraryFiles.excluded.outsideFolder": "文件或其字幕位于标题文件夹之外。",
  "libraryFiles.excluded.outsideRoots":
    "文件或其标题文件夹不在媒体库根目录内。",
  "libraryFiles.excluded.rootUnavailable": "此文件所在的媒体库根目录不可用。",
  "libraryFiles.excluded.recycleBinDisabled":
    "此文件的媒体库根目录已关闭回收站。",
  "error.reason.MEDIA_FILES_SEASON_WITHOUT_TITLE": "请先选择作品，再选择季。",
  "error.reason.MEDIA_FILES_TOO_MANY_FILTER_VALUES": "筛选条件中选择的值过多。",
  "error.reason.MEDIA_FILES_NONE_CHOSEN": "请至少选择一个文件。",
  "error.reason.MEDIA_FILES_TOO_MANY_CHOSEN": "一次删除所选的文件过多。",
  "error.reason.MEDIA_FILES_SPAN_FACETS": "所选文件必须属于同一媒体类型。",
  "error.reason.MEDIA_FILES_NONE_DELETABLE": "所选文件均无法删除。",
  "status.mediaFilesDeleteQueued": "已将 {{count}} 个文件的删除加入队列",
  "status.mediaFilesDeleted": "已删除 {{count}} 个文件",
  "status.queuedLatest": "已将 {{name}} 的最新版本加入队列",
  "status.nothingFound": "未找到结果。",
  "status.searchingTvdb": "正在 TVDB 元数据中搜索“{{query}}”。",
  "status.foundTvdb": "找到 {{count}} 个 TVDB 结果。",
  "status.foundNzb": "找到 {{count}} 个 NZBGeek 结果。",
  "status.renamePreviewGenerated":
    "重命名预览就绪：{{total}} 个文件中 {{renamable}} 个可重命名。",
  "status.renameQueued": "正在背景重新命名；进度将显示在活动中。",
  "status.releaseMissingCandidateToken": "所选发布缺少已验证的候选令牌。",
  "status.searchResultsExpired": "搜索结果已过期，请重新搜索",
  "status.deleteCatalogConfirm":
    "从目录中移除 {{name}}？使用下方选项可同时删除本地文件。",
  "status.bulkMonitorSuccess": "已监控 {{count}} 部作品。",
  "status.bulkMonitorPartial": "已监控 {{count}} 部作品；{{failed}} 部失败。",
  "status.bulkMonitorFailed": "监控选择的作品失败。",
  "status.bulkUnmonitorSuccess": "已取消监控 {{count}} 部作品。",
  "status.bulkUnmonitorPartial":
    "已取消监控 {{count}} 部作品；{{failed}} 部失败。",
  "status.bulkUnmonitorFailed": "取消监控选择的作品失败。",
  "status.bulkTitleUpdateSuccess": "已更新 {{count}} 部作品。",
  "status.bulkTitleUpdatePartial":
    "已更新 {{count}} 部作品；{{failed}} 部失败。",
  "status.bulkTitleUpdateFailed": "更新选择的作品失败。",
  "status.bulkDeletePreviewFailed":
    "无法为 {{failed}} 部选择的作品准备删除预览。",
  "status.bulkTitleDeleteFailed": "删除选择的作品失败。",
  "status.bulkRenamePreviewFailed": "无法预览 {{failed}} 部作品的重新命名。",
  "status.bulkRenameFailed": "重新命名选择的作品失败。",
  "status.bulkRenameQueued":
    "正在背景重新命名 {{count}} 部作品；进度将显示在活动中。",
  "status.bulkRenameForbidden": "您没有在所有选择媒体库中重新命名作品的权限。",
  "status.titleMatchUpdated": "更新了 {{name}} 的匹配。",
  "status.languageChanged": "界面语言已设置为 {{language}}。",
  "status.languageSaveFailed":
    "无法将语言保存到您的个人文件；其他浏览器会保留当前的语言。",
  "status.catalogViewSaveFailed":
    "无法将此配置保存到您的个人文件；它只套用于此浏览器。",
  "status.editingIndexer": "正在编辑索引器 {{name}}",
  "status.editingDownloadClient": "正在编辑下载客户端 {{name}}",
  "status.editingSubtitleProvider": "正在编辑字幕提供方 {{name}}",
  "status.deletingUser": "删除用户 {{name}}？",
  "status.deletingUserListsWarning":
    "此用户关注的列表及其同步记录也会一并删除。",
  "status.userDeleted": "已删除用户 {{name}}。",
  "status.userLoginEnabled": "已启用 {{name}} 的登录功能。",
  "status.userLoginDisabled": "已禁用 {{name}} 的登录功能。",
  "status.deletingIndexer": "删除索引器 {{name}}？",
  "status.deletingSubtitleProvider": "确定要删除字幕提供方 {{name}}？",
  "status.userRequired": "用户名和密码为必填项。",
  "status.passwordRequired": "密码为必填项。",
  "status.failedToCreate": "创建项目失败。",
  "status.failedToDelete": "删除项目失败。",
  "status.failedToLoad": "加载数据失败。",
  "status.failedToUpdate": "更新项目失败。",
  "status.managePermissionsRequired": "需要“管理权限”才能编辑权限。",
  "status.indexerCreated": "索引器已保存。",
  "status.indexerUpdated": "索引器已更新。",
  "status.indexerSynced": "已同步由 {{name}} 管理的索引器。",
  "status.mismatchRecoveryQueued": "已将 {{count}} 个不匹配恢复项目加入队列。",
  "status.titleScanSuccess":
    "扫描完成。已导入 {{imported}} 个，跳过 {{skipped}} 个，未匹配 {{unmatched}} 个。",
  "status.titleMonitoringEnabled": "标题监控已启用。",
  "status.titleMonitoringDisabled": "标题监控已禁用。",
  "status.indexerDeleted": "已删除索引器 {{name}}。",
  "plugins.failure.invalidConfig": "插件无法使用这些设置。请检查后重试。",
  "plugins.failure.authFailed":
    "服务拒绝了登录信息。请检查 API 密钥、用户名或密码。",
  "plugins.failure.rateLimited": "服务要求 Scryer 放慢请求速度。请稍后重试。",
  "plugins.failure.upstreamUnavailable":
    "无法连接到服务，或服务没有响应。请检查地址后重试。",
  "plugins.failure.unsupported": "插件不支持此操作。",
  "plugins.failure.temporary": "插件遇到临时问题。请稍后重试。",
  "plugins.failure.permanent":
    "插件无法完成此请求。在情况发生变化之前，重试也无济于事。",
  "plugins.failure.hostFailure": "插件意外停止。详细信息请查看 Scryer 日志。",
  "plugins.failure.timedOut": "插件响应时间过长。",
  "plugins.failure.resourceLimit": "插件内存不足。",
  "plugins.failure.withDetail": "{{reason}} 详细信息：{{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "服务拒绝了用户名或密码。请检查后重试。",
  "plugins.failure.invalidApiKey": "服务拒绝了 API 密钥。请检查密钥后重试。",
  "plugins.failure.invalidPasskey":
    "服务拒绝了 Passkey。请检查 Passkey 后重试。",
  "plugins.failure.invalidCookie":
    "服务拒绝了会话 Cookie。请从浏览器复制新的 Cookie 后重试。",
  "plugins.failure.captchaRequired":
    "服务要求完成验证码。请先在其网站上登录一次，然后重试。",
  "plugins.failure.twoFactorRequired":
    "此次登录需要两步验证码。请改用 API 密钥或应用专用密码。",
  "plugins.failure.accountBanned": "服务已封禁此账号。请联系该服务解决。",
  "plugins.failure.accountDisabled":
    "服务已停用此账号。请在该服务的网站上检查账号状态。",
  "plugins.failure.endpointNotFound":
    "在此地址找不到该服务。请检查 URL 和基础路径。",
  "plugins.failure.tlsError": "无法与服务建立安全连接。请检查地址及其证书。",
  "plugins.failure.invalidResponse":
    "服务返回了插件无法读取的响应。请确认地址指向正确的服务。",
  "plugins.failure.quotaExceeded":
    "此账号在该服务的配额已用完。请等待配额重置或提高上限。",
  "plugins.failure.itemNotFound": "服务上已不再有此项目。",
  "plugins.failure.downloadRejected": "下载客户端拒绝了此下载。",
  "plugins.failure.pathNotWritable": "插件无法写入配置的文件夹。",
  "plugins.failure.unknown": "插件报告了一个问题：{{code}}",
  "status.testingIndexerConnection": "正在测试连接…",
  "status.indexerConnectionTestPassed": "索引器连接测试通过。",
  "status.indexerConnectionTestFailed": "索引器连接测试失败。",
  "status.testingSubtitleProviderConnection": "正在测试字幕提供方连接…",
  "status.subtitleProviderConnectionTestPassed": "字幕提供方连接测试通过。",
  "status.subtitleProviderConnectionTestFailed": "字幕提供方连接测试失败。",
  "status.ruleCreated": "规则已保存。",
  "status.ruleUpdated": "规则已更新。",
  "status.ruleDeleted": "已删除规则 {{name}}。",
  "status.ruleToggled": "规则 {{name}} 已{{state}}。",
  "status.editingRule": "正在编辑规则 {{name}}",
  "status.deletingRule": "删除规则 {{name}}？",
  "status.mediaServerCreated": "媒体服务器连接已保存。",
  "status.mediaServerRefreshSubscriptionFailed":
    "媒体服务器连接已保存，但以下媒体库刷新订阅未能创建：{{events}}。{{reason}}",
  "status.mediaServerUpdated": "媒体服务器连接已更新。",
  "status.mediaServerDeleted": "已删除媒体服务器 {{name}}。",
  "status.plexServersDiscovered": "已加载 Plex 服务器。",
  "status.editingMediaServer": "正在编辑媒体服务器 {{name}}",
  "status.deletingMediaServer": "确定要删除媒体服务器 {{name}}？",
  "status.testingMediaServerConnection": "正在测试 {{server}} 连接…",
  "status.mediaServerConnectionTestPassed": "{{server}} 连接测试通过。",
  "status.mediaServerConnectionTestFailed": "{{server}} 连接测试失败。",
  "status.downloadClientCreated": "下载客户端已保存。",
  "status.downloadClientUpdated": "下载客户端已更新。",
  "status.downloadClientDeletedWithMappings":
    "已删除下载客户端 {{name}}。{{count}} 个索引器已还原为自动。",
  "status.indexerDownloadClientMappingSaving": "正在保存下载客户端路由…",
  "status.indexerDownloadClientMappingSaved":
    "已为 {{name}} 保存下载客户端路由。",
  "status.testingDownloadClient": "正在测试 {{client}} 连接…",
  "status.downloadClientConnectionTestPassed": "{{client}} 连接测试通过。",
  "status.downloadClientConnectionTestFailed": "{{client}} 连接测试失败。",
  "status.autoSearchNoCandidates":
    "未找到 {{name}} 的发布：没有索引器返回候选。请检查索引器路由分类和索引器状态。",
  "status.autoSearchAllRejected":
    "未找到 {{name}} 的发布：自动搜索拒绝了全部 {{count}} 个候选。{{reasons}}",
  "status.queueFailed": "队列操作失败。",
  "status.grabFailed": "抓取失败。",
  "status.grabResultUnavailable":
    "抓取已完成，但其结果已无法取得。请检查下载队列。",
  "status.grabOutcomeUnknown": "无法追踪抓取至完成。请检查下载队列。",
  "status.apiError": "请求失败",
  "status.permissionDenied": "您没有执行此操作的权限。",
  "user.created": "已创建用户 {{name}}。",
  "user.permissionsUpdated": "已更新 {{name}} 的权限。",
  "user.passwordUpdated": "已更新 {{name}} 的密码。",
  "user.mfaReset": "重设 {{name}} 的验证要素。",
  "profile.accountInfo": "账户",
  "profile.appearance": "外观",
  "profile.facetVisibility": "媒体类型",
  "profile.facetVisibilityDescription":
    "选择哪些媒体类型会出现在导览、探索、搜索与选择器中。您已拥有的作品仍可访问。",
  "profile.facetVisibilityLastVisible": "至少必须保持一种媒体类型可见。",
  "profile.facetVisibilityDisabledByAdmin": "管理员已为所有人关闭此媒体类型。",
  "profile.facetVisibilitySaved": "已保存媒体类型偏好设置。",
  "profile.discoveryShowAdult": "在探索和搜索中显示成人作品",
  "profile.discoveryShowAdultDescription":
    "开启此项之前，探索、推荐和作品搜索中不会出现成人作品。您已拥有的作品不受影响。",
  "profile.discoveryShowAdultNotAllowed": "管理员尚未在此实例上允许成人内容。",
  "profile.discoveryShowAdultSaved": "已保存成人作品偏好设置。",
  "profile.appearanceDescription": "个人化您账号的 Scryer 外观样式。",
  "profile.highlightColor": "强调色彩",
  "profile.highlightColorHelp": "用于选择项目、当前导览、徽章及主要操作。",
  "profile.highlightColorCustom": "自订色彩",
  "profile.highlightColorModel": "色彩模式",
  "profile.highlightColorApply": "套用色彩",
  "profile.highlightColorCancel": "取消",
  "profile.highlightColorSaved": "已更新强调色彩。",
  "profile.highlightColorSaveFailed": "更新强调色彩失败。",
  "color.indigo": "靛蓝",
  "color.violet": "紫罗兰",
  "color.sky": "天蓝",
  "color.teal": "蓝绿",
  "color.emerald": "祖母绿",
  "color.green": "绿色",
  "color.cyan": "青色",
  "color.rose": "玫瑰红",
  "color.red": "红色",
  "color.fuchsia": "桃红",
  "profile.changePassword": "修改密码",
  "profile.currentPassword": "当前密码",
  "profile.newPassword": "新密码",
  "profile.confirmPassword": "确认密码",
  "profile.passwordMismatch": "密码不一致",
  "profile.passwordUpdated": "密码修改成功。",
  "profile.passkeys": "通行密钥",
  "profile.passkeysDescription":
    "添加或移除通行密钥，以便在您的装置上更快速地登录。",
  "profile.passkeyAdd": "添加通行密钥",
  "profile.passkeyAdding": "正在添加通行密钥…",
  "profile.passkeyLabel": "通行密钥",
  "profile.passkeyCreatedAt": "创建时间",
  "profile.passkeyLastUsedAt": "上次使用",
  "profile.passkeyNeverUsed": "从未使用",
  "profile.passkeyAdded": "已添加通行密钥。",
  "profile.passkeyDeleted": "已删除通行密钥。",
  "profile.passkeyDeleteConfirmTitle": "删除通行密钥？",
  "profile.passkeyDeleteConfirmDescription":
    "此通行密钥将无法再用于登录您的账号。",
  "profile.passkeyDeleteFailed": "删除通行密钥失败。",
  "profile.passkeyOperationFailed": "通行密钥请求失败。",
  "profile.totp": "验证器应用程序",
  "profile.totpDescription":
    "使用 1Password 或其他验证器的单次动态验证码进行二步骤验证。",
  "profile.totpStartEnrollment": "设置验证器",
  "profile.totpOpenSetupLink": "开启设置链接",
  "profile.totpSecret": "设置密钥",
  "profile.totpCode": "单次动态代码",
  "profile.totpVerifyAndEnable": "验证并启用",
  "profile.totpEnabled": "已启用验证器应用程序。",
  "profile.totpDisabled": "已取消关联验证器应用程序。",
  "profile.totpEnabledAt": "启用时间",
  "profile.totpLastUsedAt": "上次使用",
  "profile.totpRecoveryRemaining": "剩余恢复码数量",
  "profile.totpRecoveryCodes": "恢复码",
  "profile.totpActionDescription": "输入验证器代码以管理此验证器。",
  "profile.totpDisable": "取消关联验证器",
  "profile.totpRegenerateRecoveryCodes": "重新产生恢复码",
  "profile.totpRecoveryCodesRegenerated": "已重新产生恢复码。",
  "profile.totpOperationFailed": "验证器请求失败。",
  "profile.linkedAccountsEmpty": "尚未链接任何外部账号。",
  "profile.linkedAccountsLoadFailed": "无法加载已关联的账号。",
  "profile.linkAccountLoadFailed": "无法加载关联选项。",
  "profile.linkedAccountConnection": "连接",
  "profile.linkedAccountUnknownConnection": "未知连接",
  "profile.linkedAccountStatus": "状态",
  "profile.linkJellyfinAccount": "链接 Jellyfin / Silo",
  "profile.linkPlexAccount": "链接 Plex",
  "profile.linkAccountConnection": "连接",
  "profile.linkAccountUsername": "用户名",
  "profile.linkAccountChooseAccount": "选择账户",
  "profile.linkAccountAlreadyLinked": "{{username}}（已链接）",
  "profile.linkAccountPassword": "密码",
  "profile.linkAccountPasswordlessHint":
    "若此 Jellyfin 账号没有密码请留空。无密码账号可以关联，但无法用于登录 Scryer。",
  "profile.linkAccountSubmit": "链接账号",
  "profile.linkAccountCancel": "取消",
  "profile.linkAccountNoConnections": "无合适的连接可用。",
  "profile.linkAccountLinked": "外部账号已关联。",
  "profile.linkAccountFailed": "关联外部账号失败。",
  "profile.signInWithPlexToLink": "使用 Plex 登录",
  "profile.unlinkAccount": "取消关联",
  "profile.linkedAccountUnlinked": "已移除已关联的账号。",
  "profile.linkedAccountUnlinkFailed": "取消关联账号失败。",
  "auth.signIn": "登录",
  "auth.signingIn": "正在登录…",
  "auth.username": "用户名",
  "auth.password": "密码",
  "auth.totpCode": "单次动态代码",
  "auth.signInFailedGeneric": "登录失败。请检查您的登录信息并重试。",
  "auth.signInRateLimited": "登录尝试次数过多。请稍候再试。",
  "auth.signInWithScryerPassword": "使用 Scryer 密码登录",
  "auth.signInWithJellyfin": "使用 Jellyfin / Silo 登录",
  "auth.jellyfinFailed": "Jellyfin 登录失败。",
  "auth.signInWithPlex": "使用 Plex 登录",
  "auth.plexFailed": "Plex 登录失败。",
  "auth.plexPinFlowPending": "请在 Plex 窗口中完成登录。",
  "auth.passkeySigningIn": "正在使用通行密钥登录…",
  "auth.passkeyUnsupported": "此浏览器不支持通行密钥。",
  "auth.passkeyCancelled": "通行密钥请求已取消。",
  "auth.totpCodeRequired": "输入您的 Scryer 单次动态代码以完成登录。",
  "auth.mfaSetupTitle": "设置 Scryer 多要素验证",
  "auth.mfaSetupDescription":
    "登录成功。立即设置 Scryer 动态验证码，以便未来登录时进行安全验证。",
  "auth.mfaSetupStartFailed": "无法开始设置 MFA。",
  "auth.mfaSetupCompleteFailed": "无法完成设置 MFA。",
  "auth.mfaSetupCancel": "返回登录页",
  "auth.mfaRecoveryCodesDescription":
    "请将这些恢复码妥善存放在安全处。若无法访问验证器，每组恢复码可使用一次。",
  "auth.continue": "继续",
  "auth.logoutButton": "退出登录",
  "nav.wanted": "待寻",
  "wanted.title": "想要的项目",
  "wanted.refreshing": "刷新中…",
  "wanted.filterTitle": "作品标题筛选",
  "wanted.filterTitlePlaceholder": "筛选标题…",
  "wanted.colLatestDecision": "最新决策",
  "wanted.totalCount": "{{count}} 项",
  "wanted.colTitle": "标题",
  "wanted.colType": "类型",
  "wanted.colStatus": "状态",
  "wanted.colConvergence": "收敛状态",
  "wanted.colLastSearch": "上次搜索",
  "wanted.colIndexers": "索引器",
  "wanted.convergence.searching": "搜索中 {{covered}}/{{routed}}",
  "wanted.convergence.converged": "RSS 监控中",
  "wanted.convergence.convergedHint":
    "已搜索全部索引器 — 新资源将通过 RSS 到达。如需重新检查请运行搜索。",
  "wanted.convergence.deferred": "等待索引器配额",
  "wanted.convergence.deferredHint":
    "其余索引器均在冷却或配额耗尽；搜索将自动恢复。",
  "wanted.convergence.queuedHot": "排队中 · 近期",
  "wanted.convergence.queuedCold": "排队中 · 长尾",
  "wanted.searchJobStarted": "搜索已开始。",
  "wanted.searchJobProgress":
    "已完成 {{processed}}/{{total}} 个搜索步骤。{{title}}",
  "wanted.searchNoEligibleWork": "没有需要下载或升级的已监控项目。",
  "wanted.searchNoAcceptableReleases": "搜索完成；未找到可接受的发布版本。",
  "wanted.searchSnapshotMissing":
    "搜索回应不完整。请在再次尝试前检查活动记录。",
  "wanted.searchInvalidSeason": "无法识别此季度。请刷新该作品并重试。",
  "wanted.searchJobComplete":
    "搜索完成：已搜索 {{processed}} 项，抓取 {{grabbed}} 项，失败 {{failed}} 项。",
  "wanted.searchJobCancelled":
    "已在处理 {{processed}} 项后取消搜索；已抓取 {{grabbed}} 项。",
  "wanted.colPhase": "阶段",
  "wanted.colScore": "分数",
  "wanted.searchNow": "立即搜索",
  "wanted.pause": "暂停",
  "wanted.resume": "恢复",
  "wanted.actionRecoverMismatch": "恢复不匹配",
  "wanted.status.wanted": "想要",
  "wanted.status.grabbed": "已抓取",
  "wanted.status.completed": "已完成",
  "wanted.status.paused": "已暂停",
  "wanted.type.movie": "电影",
  "wanted.type.episode": "剧集",
  "wanted.type.seriesMovie": "系列电影",
  "wanted.decision.eligible": "可接受",
  "wanted.decision.titleMismatch": "标题不匹配",
  "wanted.decision.titleYearMismatch": "年份不同",
  "wanted.decision.episodicReleaseForMovie": "是剧集，不是电影",
  "wanted.decision.episodeMismatch": "单集不相符",
  "wanted.decision.categoryMismatch": "分类不相符",
  "wanted.decision.ambiguousIdentity": "身分不明确",
  "wanted.decision.qualityBlocked": "被质量规则阻止",
  "wanted.decision.episodeAvailabilityBlocked": "等待播出日期",
  "wanted.decision.minimumSeeders": "做种数过少",
  "wanted.decision.packBelowMissingThreshold": "合集低于缺失门槛",
  "wanted.decision.packForSingleEpisode": "单集使用了合集",
  "wanted.decision.upgradeRejected": "升级被拒绝",
  "wanted.decision.pendingDelay": "等待延迟",
  "wanted.decision.alreadyActive": "已在活动中",
  "wanted.decision.parseAmbiguous": "版本名称不明确",
  "wanted.decision.parseUnparseable": "无法识别版本名称",
  "wanted.decision.numberingPackUnresolved": "合集包含的单集不明确",
  "wanted.decision.episodeNotMonitored": "单集未监控",
  "wanted.decision.acquisitionPaused": "获取已暂停",
  "wanted.decision.acquisitionStateUnavailable": "无法检查获取状态",
  "wanted.decision.negativeScore": "评分为负",
  "wanted.decision.cutoffReached": "已达阈值",
  "wanted.decision.properForOldFile": "现有文件过旧，不替换为 PROPER",
  "wanted.decision.queuedBetterOrEqual": "正在下载同等或更好的版本",
  "wanted.decision.protocolDisabled": "协议已被延迟配置停用",
  "wanted.decision.downloadSourceGone": "索引器已不再提供",
  "wanted.decision.repackGroupMismatch": "来自其他小组的 REPACK",
  "wanted.decision.movieAvailabilityBlocked": "等待电影可用",
  "wanted.decision.subtitlesOnly": "仅有字幕，没有视频",
  "wanted.decision.animeNumberingAmbiguous": "单集编号不明确",
  "wanted.decision.queuedItemBlocksUpgrade": "等待当前的下载",
  "wanted.decision.acceptInitial": "接受首次结果",
  "wanted.decision.acceptUpgrade": "接受升级",
  "wanted.decision.rejectInsufficientDelta": "分差不足",
  "wanted.decision.rejectCooldown": "冷却中",
  "wanted.decision.rejectNotAllowed": "不允许",
  "wanted.loadingDecisions": "正在加载版本决定…",
  "wanted.noDecisions": "尚无版本决定记录。",
  "wanted.noItems": "未找到想要的项目。",
  "wanted.context.movie": "电影通缉物品",
  "wanted.context.episode": "剧集想要的物品",
  "wanted.context.seasonEpisode": "季 {{seasonNumber}} 剧集想要的物品",
  "wanted.context.seriesMovie": "系列电影想要的物品",
  "wanted.prev": "上一页",
  "wanted.next": "下一页",
  "wanted.timeNow": "现在",
  "wanted.timeHoursMinutes": "{{hours}} 小时 {{minutes}} 分",
  "wanted.timeMinutes": "{{minutes}} 分",
  "wanted.decRelease": "发布资源",
  "wanted.decDecision": "决定",
  "wanted.decScore": "分数",
  "wanted.decDelta": "差值",
  "wanted.decSize": "大小",
  "wanted.decDate": "日期",
  "wanted.scoreBreakdown": "评分明细",
  "wanted.tabWanted": "想要的项目",
  "wanted.tabCutoff": "未达阈值",
  "wanted.tabWaiting": "等待可用",
  "waiting.title": "等待可用",
  "waiting.noItems": "没有正在等待可用的监控电影。",
  "cutoff.searchAll": "全部搜索",
  "cutoff.searchProgress": "正在搜索 {{total}} 中的第 {{current}} 个…",
  "cutoff.colTitleEpisode": "标题 / 剧集",
  "cutoff.colCurrentQuality": "当前质量",
  "cutoff.colTargetQuality": "目标质量",
  "cutoff.noItems": "所有监控的电影和剧集均已满足质量配置阈值。",
  "cutoff.totalCount": "{{count}} 项低于阈值",
  "cutoff.filterFacet": "类型",
  "cutoff.allFacets": "所有类型",
  "settings.notifications": "通知",
  "settings.notificationChannels": "渠道",
  "settings.notificationSubscriptions": "订阅",
  "settings.notificationChannelCreate": "添加渠道",
  "settings.notificationChannelCreateNew": "创建新频道",
  "settings.notificationChannelUpdate": "更新渠道",
  "settings.notificationSubscriptionCreate": "添加订阅",
  "settings.notificationSubscriptionCreateNew": "创建新订阅",
  "settings.notificationSubscriptionUpdate": "更新订阅",
  "settings.notificationChannelConfirmDiscardTitle": "放弃当前的频道编辑？",
  "settings.notificationChannelConfirmDiscardDescription":
    "您当前的通知频道编辑内容将会遗失。",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "放弃当前的订阅编辑？",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "您当前的通知订阅编辑内容将会遗失。",
  "settings.notificationNoChannels": "未配置通知渠道。",
  "settings.notificationNoSubscriptions": "未配置通知订阅。",
  "settings.notificationEventType": "事件类型",
  "settings.notificationScope": "范围",
  "settings.notificationScope.global": "全局",
  "settings.notificationScope.facet": "刻面",
  "settings.notificationScope.title": "标题",
  "settings.notificationScopeId": "范围 ID",
  "settings.notificationScopeIdPlaceholderTitle": "标题 ID",
  "settings.notificationChannel": "渠道",
  "settings.notificationTest": "测试",
  "settings.notificationTestSuccess": "测试通知发送成功。",
  "settings.notificationTestFailed": "测试通知发送失败。",
  "settings.notificationProviderType": "提供者类型",
  "settings.notificationNoProviders":
    "未安装通知插件。请先在插件页面安装通知插件。",
  "settings.notificationJellyfinSubscriptionHint":
    "“导入完成”是导入后触发 Jellyfin / Silo 扫描的常用事件。此处只提供可刷新媒体库的 Jellyfin / Silo 事件。",
  "settings.notificationEvent.grab": "已抓取发布",
  "settings.notificationEvent.download": "下载失败",
  "settings.notificationEvent.upgrade": "升级进口",
  "settings.notificationEvent.importComplete": "导入完成",
  "settings.notificationEvent.importRejected": "导入被拒绝",
  "settings.notificationEvent.rename": "文件已重命名",
  "settings.notificationEvent.titleAdded": "标题已添加",
  "settings.notificationEvent.titleDeleted": "标题已删除",
  "settings.notificationEvent.titleMoved": "标题已移动",
  "settings.notificationEvent.fileDeleted": "文件已删除",
  "settings.notificationEvent.fileRestored": "文件已恢复",
  "settings.notificationEvent.fileDeletedForUpgrade": "升级时删除文件",
  "settings.notificationEvent.postProcessingCompleted": "后处理完成",
  "settings.notificationEvent.subtitleDownloaded": "字幕已下载",
  "settings.notificationEvent.subtitleSearchFailed": "字幕搜索失败",
  "settings.notificationEvent.mediaRequestSubmitted": "媒体请求已提交",
  "settings.notificationEvent.mediaRequestApproved": "媒体请求已批准",
  "settings.notificationEvent.mediaRequestRejected": "媒体请求已拒绝",
  "settings.notificationEvent.mediaRequestCanceled": "媒体请求已取消",
  "settings.notificationEvent.healthIssue": "健康问题",
  "settings.notificationEvent.healthRestored": "健康恢复",
  "settings.notificationEvent.applicationUpdate": "应用程序更新",
  "settings.notificationEvent.manualInteractionRequired": "需要手动交互",
  "settings.notificationEvent.test": "测试通知",
  "settings.notificationEvent.listTitleAdded": "列表添加了作品",
  "settings.notificationEvent.listRequestSubmitted": "已提交列表请求",
  "settings.notificationEvent.listItemHeld": "列表条目已暂缓",
  "settings.notificationEvent.listTitleLeft": "作品已离开列表",
  "settings.notificationEvent.listSyncFailed": "列表同步失败",
  "settings.notificationEvent.listUnfollowed": "已取消关注列表",
  "status.notificationChannelCreated": "通知渠道已保存。",
  "status.notificationChannelUpdated": "通知渠道已更新。",
  "status.notificationChannelDeleted": "已删除通知渠道 {{name}}。",
  "status.notificationSubscriptionCreated": "通知订阅已保存。",
  "status.notificationSubscriptionUpdated": "通知订阅已更新。",
  "status.notificationSubscriptionDeleted": "通知订阅已删除。",
  "status.editingNotificationChannel": "正在编辑渠道 {{name}}",
  "status.deletingNotificationChannel": "删除通知渠道 {{name}}？",
  "status.editingNotificationSubscription": "正在编辑订阅",
  "status.deletingNotificationSubscription": "删除此通知订阅？",
  "wanted.tabPending": "待处理",
  "pending.title": "待处理版本",
  "pending.noItems": "没有待处理的版本。",
  "pending.colRelease": "发布资源",
  "pending.colScore": "分数",
  "pending.colSize": "大小",
  "pending.colIndexer": "索引器",
  "pending.colAddedAt": "添加时间",
  "pending.colDelayUntil": "可用时间",
  "pending.colReason": "原因",
  "pending.colRole": "角色",
  "pending.reason.pendingDelay": "被延迟配置暂缓",
  "pending.reason.minimumAge": "未达到 Usenet 最小发布时长",
  "pending.reason.releaseAgeUnknown": "版本发布时长未知",
  "pending.reason.downloadClientUnavailable": "没有可用的下载客户端",
  "pending.reason.ambiguousIdentity": "匹配不明确，需要检查",
  "pending.role.primary": "主要",
  "pending.role.fallback": "备选",
  "pending.status.needsReview": "需要审查",
  "pending.phase.needsReview": "审查",
  "pending.forceGrab": "立即抓取",
  "pending.dismiss": "取消",
  "pending.grabbed": "版本已抓取。",
  "pending.grabRejected": "抓取被拒绝 — 此发布版本已被封锁或无法使用。",
  "pending.dismissed": "版本已取消。",
  "setup.welcomeTitle": "欢迎使用 Scryer",
  "setup.welcomeDescription": "让我们配置基本设置以开始使用。",
  "setup.freshSetup": "从头开始设置",
  "setup.freshSetupDescription":
    "配置媒体路径，安装 qBittorrent 等提供者，逐步添加客户端和索引器。",
  "setup.importSetup": "从 Sonarr / Radarr 导入",
  "setup.importSetupDescription": "将现有配置导入 Scryer。",
  "setup.restoreSetup": "从备份还原",
  "setup.restoreSetupDescription": "上传 Scryer 备份套件并还原此全新实例。",
  "setup.stepAppearance": "外观",
  "setup.appearanceTitle": "选择外观",
  "setup.appearanceDescription":
    "为您的账号选择样式和颜色。您可以随时在个人资料中更改。",
  "setup.stepVisibility": "显示内容",
  "setup.visibilityTitle": "选择要显示的内容",
  "setup.visibilityNote": "在这里关闭的内容，之后都可以在设置中重新开启。",
  "setup.visibilitySubtitles": "查找并下载你所选语言的字幕。",
  "setup.visibilityOverlays": "为媒体服务器中的海报添加分辨率、音频等标记。",
  "setup.visibilityTranscoding": "将文件转换为你的设备可以播放的格式和大小。",
  "setup.visibilityPostProcessing": "在下载内容导入后运行你自己的脚本。",
  "setup.visibilityLists": "关注公开列表和排行榜，并自动添加其中的作品。",
  "setup.visibilityProxies": "让索引器和下载流量经由你设置的代理。",
  "setup.stepPrivacy": "隐私",
  "setup.privacyTitle": "您的隐私",
  "setup.privacyDescription":
    "您的媒体文件始终保留在您的服务器上。这些选项决定 Scryer 会向其他服务发送什么。三个选项之后都可以在设置中更改。",
  "setup.privacyPolicyLink": "阅读 Scryer 隐私政策",
  "setup.privacyDiscoveryIs":
    "仅将您媒体库中条目的元数据 ID（TMDB、TVDB、AniDB 等）发送到 Scryer 元数据网关，让发现页可以推荐与您拥有的内容相似的条目。",
  "setup.privacyDiscoveryIsNot":
    "观看数据绝不会发送到网关：你和你的用户观看的内容只保留在你的服务器上。媒体库数据以匿名方式处理，不会被保存。网关只在生成推荐期间保留数据，之后即删除。数据绝不包含个人身份信息。",
  "setup.privacySrrdbIs":
    "当来自 SABnzbd 或 NZBGet 的下载文件名被混淆时，Scryer 会将每个视频文件的校验和与大小发送到 srrdb.com，以查找其真实名称。",
  "setup.privacySrrdbIsNot":
    "不会发送文件名、路径或有关您媒体库的任何其他信息，也绝不会重命名您的文件。",
  "setup.privacyDiscdbIs":
    "当自动导入的是 Blu-ray 光盘文件夹时，Scryer 会把根据光盘视频文件大小生成的指纹发送给 TheDiscDB，以确定光盘中哪个标题是正片。",
  "setup.privacyDiscdbIsNot":
    "不会发送文件名、路径或有关媒体库或光盘的任何其他信息。",
  "setup.stepMediaPaths": "媒体路径",
  "setup.stepPlugins": "插件",
  "setup.stepDownloadClient": "下载客户端",
  "setup.stepIndexer": "索引器",
  "setup.stepSummary": "摘要",
  "setup.stepConnect": "连接",
  "setup.stepRestore": "还原",
  "setup.restoreTitle": "从备份套件还原",
  "setup.restoreDropTargetTitle": "将备份套件拖放至此处",
  "setup.restoreDropTargetFormats": "仅支持加密的 .enc 备份。",
  "setup.restoreSelectFile": "选择文件",
  "setup.restoreClearFile": "清除选择",
  "setup.restoreNoFile": "请选择备份套件以继续。",
  "setup.restorePasswordRequired": "请先输入套件密码再继续。",
  "setup.restoreInspect": "检查套件",
  "setup.restoreApply": "立即还原",
  "setup.restoreChooseAnother": "选择其他套件",
  "setup.restoreSummaryTitle": "套件内容",
  "setup.restoreConfirmDescription":
    "这将会取代全新安装的数据库、写入已还原的实例密钥，并将 Scryer 重新启动至已还原的实例。",
  "setup.restoreRefusal.deadlineExceeded":
    "还原超过一小时的时间上限，已安全停止。请再试一次。",
  "setup.restoreRefusal.maintenanceActive":
    "还原或恢复已在进行中。请等待其完成。",
  "setup.restoreRefusal.interrupted": "还原在完成前被中断。请再试一次。",
  "setup.restoreRefusal.attemptNotFound":
    "此还原尝试已不存在。请重新开始还原。",
  "setup.restoreRefusal.recoveryRequired":
    "无法确认还原是否安全。请先检查服务器记录再重试。",
  "setup.restoreRefusal.operationInvalid":
    "还原请求必须单独发送。请重新加载页面后再试一次。",
  "setup.restoreRefusal.restartFailed":
    "还原已准备好，但 Scryer 无法重新启动以套用它。“重试还原”会再次执行重新启动而不重复暂存备份，或重新启动 Scryer 以完成。",
  "setup.restoreCreatedAt": "创建时间",
  "setup.restoreSourceVersion": "来源版本",
  "setup.restoreSourceEngine": "来源引擎",
  "setup.restoreMigrationKey": "来源迁移密钥",
  "setup.restoreTotalRows": "总列数",
  "setup.personaTitle": "质量偏好",
  "setup.personaDescription":
    "为每种内容类型选一个起点。这些只是基础设置：之后可以在 设置 → 质量配置 中详细调整每个质量配置。",
  "setup.facetMovies": "电影",
  "setup.facetSeries": "剧集",
  "setup.facetAnime": "动漫",
  "setup.qualityTarget": "质量",
  "setup.scoringFocus": "人格",
  "setup.personaBalancedDesc":
    "适合大多数配置的合理默认值。良好质量而不追求 Remux。",
  "setup.personaAudiophileDesc":
    "最高保真度。优先 BluRay、Remux、无损音频、HDR 和大文件。",
  "setup.personaEfficientDesc": "每 GB 最佳质量。偏好 x265、WEB-DL、紧凑编码。",
  "setup.personaCompatibleDesc":
    "在所有设备上播放。H.264 优于 H.265，避免 Dolby Vision，广泛设备支持。",
  "setup.pluginsTitle": "安装您要使用的提供者",
  "setup.pluginsDescription":
    "某些服务（如 qBittorrent）需要先作为插件添加，然后才能在 Scryer 中配置。",
  "setup.pluginsBuiltInTitle": "已内置",
  "setup.pluginsBuiltInDescription": "NZBGet 和 SABnzbd 无需额外安装即可配置。",
  "setup.pluginsAvailableHint":
    "安装您计划在此主机上使用的官方插件。稍后可在设置中更改。",
  "setup.pluginsNoneFound": "未找到插件。请刷新注册表或使用内置提供者继续。",
  "setup.recommendedHeading": "推荐",
  "setup.recommendedHint":
    "多数环境所需的推荐插件。请安装符合您使用 Scryer 方式的项目。",
  "setup.recommendedArchiveTitle": "封存解压缩",
  "setup.recommendedArchiveReason":
    "若您使用 Torrent 或下载字幕，请安装此项目。这两者通常封装在 RAR 或 ZIP 压缩包中。",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "字幕",
  "setup.recommendedSubtitlesReason":
    "若 Scryer 管理您的字幕，请安装此插件。增强同步可让字幕与视频对齐，OpenSubtitles 涵盖电影与剧集，Jimaku 与 AnimeTosho 则涵盖动漫。",
  "setup.recommendedAdvancedIndexersTitle": "进阶索引器",
  "setup.recommendedAdvancedIndexersReason":
    "若您使用 Prowlarr 较复杂的索引器（建置于 Cardigann 引擎上的索引器），请安装此项目。",
  "setup.recommendedMediaServerTitle": "媒体服务器",
  "setup.recommendedMediaServerReason":
    "当 Scryer 导入内容时刷新您的媒体服务器。请选择您使用的服务器。",
  "setup.rulePacksHeading": "规则包",
  "setup.rulePacksHint":
    "社区评分规则可协助 Scryer 选择最佳发布版本。您稍后可在“设置 → 规则”中调整。",
  "setup.rulePackTrashTitle": "TRaSH 指南",
  "setup.rulePackTrashReason":
    "依据 TRaSH 指南针对发布小组、音讯、HDR、大小及不想要的版本之推荐进行发布版本评分。",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "若您收集动漫，请开启此项。优先选择 SeaDex 列为最佳的发布版本。",
  "setup.rulePackUnavailable": "当前无法使用。请刷新注册表以重试。",
  "setup.otherPluginsHeading": "更多插件",
  "setup.mediaPathsTitle": "您的媒体存储在哪里？",
  "setup.mediaPathsDescription": "设置 Scryer 整理媒体的根文件夹。",
  "setup.moviesPath": "电影路径",
  "setup.seriesPath": "剧集路径",
  "setup.animePath": "动漫路径",
  "setup.optional": "（可选）",
  "setup.browse": "浏览",
  "setup.addMediaFolder": "添加文件夹",
  "setup.removeMediaFolder": "移除文件夹",
  "setup.mediaPathsNoneChosen": "未选择文件夹，因此此媒体库保持不变。",
  "setup.mediaPathNotReachable": "尚不可访问",
  "setup.mediaPathsNotReachableWarning":
    "部分媒体路径尚不可访问。路径已保存，稍后可在设置中更改。",
  "setup.mediaPathsStoredRootsLoaded":
    "已加载您媒体库所保存的文件夹并取代列表。请检查文件夹，然后再次按“下一步”。",
  "setup.mediaPathsVerificationUnavailable":
    "无法验证这些路径。您可以继续，稍后在设置中更改。",
  "setup.downloadClientTitle": "添加下载客户端",
  "setup.downloadClientDescription":
    "Scryer 将下载发送到您首选的客户端。上一步安装的插件将显示在此处。",
  "setup.weaverHook":
    "还没听说过 Weaver？它是目前最好的 Usenet 和种子下载器，专为配合 Scryer 而打造。",
  "setup.weaverHookLink": "去看看",
  "setup.indexerTitle": "添加索引器",
  "setup.indexerDescription": "索引器提供 Scryer 搜索的版本数据库。",
  "setup.summaryTitle": "一切就绪",
  "setup.summaryDescription": "以下是您的配置。稍后可在设置中更改。",
  "setup.summaryPersona": "人格",
  "setup.summaryMediaPaths": "媒体路径",
  "setup.summaryDownloadClient": "下载客户端",
  "setup.summaryIndexer": "索引器",
  "setup.summarySkipped": "已跳过",
  "setup.next": "下一步",
  "setup.back": "上一步",
  "setup.finish": "完成设置",
  "setup.importOnly": "仅导入",
  "setup.importAndScan": "导入并扫描",
  "setup.connectionSuccess": "连接成功",
  "setup.connectionFailed": "连接失败",
  "setup.saved": "已保存",
  "setup.required": "此字段为必填项",
  "setup.skip": "跳过",
  "setup.skipSetup": "跳过全部设置",
  "setup.skipping": "跳过中…",
  "setup.findApiKey": "查找您的 API 密钥",
  "setup.connectAndScan": "连接并扫描",
  "setup.connectError": "连接失败",
  "setup.connected": "已连接",
  "setup.notSupported": "不支持",
  "setup.importing": "导入中…",
  "setup.summaryImportedClients": "已导入下载客户端",
  "setup.summaryImportedIndexers": "已导入索引器",
  "setup.monitorWarmupTitle": "正在准备监控状态导入",
  "setup.monitorWarmupDescription":
    "Scryer 正在背景提取监控状态，让最终导入步骤更快速。",
  "setup.monitorWarmupQueued": "正在等待进度详细信息…",
  "setup.monitorWarmupLoadingIndexers": "正在探索索引器",
  "setup.monitorWarmupLoadingMovies": "正在加载电影",
  "setup.monitorWarmupLoadingSeries": "正在加载剧集",
  "setup.monitorWarmupLoadingEpisodes": "正在加载单集",
  "setup.monitorWarmupBuildingSnapshot": "正在创建快照",
  "setup.monitorWarmupReady": "就绪",
  "setup.monitorWarmupFailed":
    "背景准备遇到错误。当您开始导入时，Scryer 将会重试。",
  "setup.monitorWarmupCanceled":
    "已取消背景准备。如有需要，Scryer 将会重新启动。",
  "setup.importFinalizeFailed": "Scryer 无法完成准备此导入的监控状态。",
  "setup.apiKeyMasked":
    "Sonarr/Radarr 隐藏了此 API 密钥。请手动输入以继续导入：",
  "setup.stepLibraries": "媒体库",
  "setup.stepQuality": "质量",
  "setup.stepSources": "来源",
  "setup.continue": "继续",
  "setup.finishImport": "完成导入",
  "setup.connectMultiTitle": "连接至 Sonarr、Radarr 与 Prowlarr",
  "setup.connectMultiDescription":
    "为 Scryer 应从中提取数据的每个实例添加 URL 与 API 密钥。可连接多个实例 — 至少需要一个。",
  "setup.librariesTitle": "媒体库与对应",
  "setup.librariesDescription":
    "为每种分类内容的方式创建媒体库，然后将每个来源根目录对应至其中。",
  "setup.qualityPersonaTitle": "质量与配置文件人物志",
  "setup.qualityPersonaDescription":
    "为您对应的每个媒体库选择质量配置文件与调整人物志。",
  "setup.sourcesTitle": "客户端与索引器",
  "setup.sourcesDescription": "选择要移转过来的下载客户端与索引器。",
  "setup.importReadyTitle": "准备导入",
  "setup.importReadyDescription": "在 Scryer 提取数据之前，请先检查所有项目。",
  "setup.addInstance": "添加 {{product}}",
  "setup.instanceName": "实例名称",
  "setup.unnamedInstance": "未命名实例",
  "setup.removeInstance": "移除实例",
  "setup.prowlarrDiscoveryFailed": "探索 Prowlarr 索引器失败。",
  "setup.importInstanceUrl": "URL",
  "setup.testing": "正在测试…",
  "setup.couldntConnect": "无法连接",
  "setup.enterUrlAndKey": "输入 URL 与 API 密钥以验证",
  "setup.apiKeyHelpHint": "设置 → 一般",
  "setup.secretDraftOtherUserWarning":
    "另一位用户已保存导入草稿。在此输入您自己的密钥将会取代他们已保存的证书。",
  "setup.sourceRoots": "来源根目录",
  "setup.addSourceRoot": "添加来源根目录",
  "setup.chooseFolder": "选择文件夹…",
  "setup.unmappedCountOne": "1 个未对应",
  "setup.unmappedCountMany": "{{count}} 个未对应",
  "setup.allRootsMapped": "所有来源根目录已对应 — 将其拖回此处以取消指派",
  "setup.dragRootIntoLibrary": "将每个根目录拖曳至媒体库",
  "setup.dropRootsHere": "将根目录拖放到此处",
  "setup.removeSourceRoot": "移除来源根目录",
  "setup.manualRootPathAria": "手动输入来源根目录路径",
  "setup.renameLibraryAria": "重新命名 {{name}}",
  "setup.previewLoading": "正在从您的实例加载来源根目录…",
  "setup.previewError": "无法加载来源根目录。",
  "setup.retry": "重试",
  "setup.noCompatibleLibrary": "尚无相容的媒体库。",
  "setup.createFacetLibrary": "创建 {{facet}} 媒体库",
  "setup.addLibrary": "添加媒体库",
  "setup.newLibraryFor": "添加媒体库给…",
  "setup.cancel": "取消",
  "setup.renameLibrary": "重新命名",
  "setup.renameInstance": "重新命名",
  "setup.deleteLibrary": "删除媒体库",
  "setup.remap": "重新对应",
  "setup.assignToLibrary": "指派至媒体库",
  "setup.moveToAnotherLibrary": "移至其他媒体库",
  "setup.assignSheetTitle": "指派至媒体库",
  "setup.moveToUnassigned": "移至未指派",
  "setup.noPathSet": "(未设置路径)",
  "setup.remapTitle": "重新对应路径",
  "setup.remapExplain":
    "Scryer 会保留 {{instance}} 报告的路径作为来源记录，以便正确重新套用监控状态。若这些文件位于 Scryer 主机上的不同路径，请在下方设置。",
  "setup.remapAsReported": "依来源所报告",
  "setup.remapScryerHostPath": "Scryer 主机上的路径",
  "setup.remapResetToSource": "重设为来源",
  "setup.remapSave": "保存重新对应",
  "setup.mappedPathValidationChecking":
    "正在检查 Scryer 是否可访问每个已对应的来源路径…",
  "setup.invalidMappedPathTitle": "Scryer 无法访问此已对应的来源路径",
  "setup.invalidMappedPathsTitle":
    "Scryer 无法访问 {{count}} 个已对应的来源路径",
  "setup.invalidMappedPathsHelp":
    "这些根目录已指派，但其路径对 Scryer 不可见。在继续之前，请将每个根目录重新对应至 Scryer 主机上的相应文件夹。",
  "setup.remapInvalidRootAria": "重新对应来自 {{path}} 的 {{name}}",
  "setup.library": "媒体库",
  "setup.qualityProfile": "质量配置文件",
  "setup.persona": "人物志",
  "setup.qualityNoLibraries": "将至少一个来源根目录对应至媒体库以设置其质量。",
  "setup.persona.balanced.name": "平衡",
  "setup.persona.balanced.desc": "在合理的文件大小下提供可靠质量",
  "setup.persona.audiophile.name": "发烧友",
  "setup.persona.audiophile.desc": "极致保真度，文件较大",
  "setup.persona.efficient.name": "高效",
  "setup.persona.efficient.desc": "编码文件更小，节省硬盘空间",
  "setup.persona.compatible.name": "相容",
  "setup.persona.compatible.desc": "适合直接播放，相容性广泛",
  "setup.downloadClients": "下载客户端",
  "setup.indexers": "索引器",
  "setup.merged": "已合并",
  "setup.from": "来自",
  "setup.passwordRequired": "必须填写密码。",
  "setup.indexerApiKeyHelpLink": "寻找您的索引器 API 密钥",
  "setup.provenanceSource": "来源",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "正在加载客户端与索引器…",
  "setup.duplicatesMerged": "已跨实例合并重复项目",
  "setup.summaryLibraries": "媒体库",
  "setup.summaryLibrariesDetail": "涵盖电影、剧集与动漫",
  "setup.summaryInstancesConnected": "已连接的实例",
  "setup.summaryInstancesConnectedDetail":
    "{{sonarr}} 个 Sonarr · {{radarr}} 个 Radarr",
  "setup.summaryRootsMapped": "已对应来源根目录",
  "setup.summaryRootsMappedDetail": "已导向至 Scryer 媒体库",
  "setup.summaryPathsRemapped": "已重新对应路径",
  "setup.summaryPathsRemappedDetail": "已保留监控状态的来源出处",
  "setup.summaryClientsMerged": "跨实例已合并",
  "setup.summaryIndexersEnabled": "已支持并已启用",
  "settings.runSetupWizard": "运行设置向导",
  "history.title": "历史记录",
  "history.empty": "暂无历史事件",
  "history.loadError": "无法加载历史记录。",
  "history.retry": "重试",
  "history.event": "事件",
  "history.initial": "初始",
  "history.upgrade": "升级",
  "history.prospectiveEpisodes": "预期单集",
  "history.titleColumn": "标题",
  "history.date": "日期",
  "history.actor": "操作者",
  "history.allEvents": "所有事件",
  "history.eventTypes": "事件类型",
  "history.eventTypesSelected": "{{count}} 种事件类型",
  "history.grabbed": "已抓取",
  "history.downloadFailed": "下载失败",
  "history.blocklisted": "已屏蔽",
  "history.scanned": "已扫描",
  "history.imported": "已导入",
  "history.importFailed": "导入失败",
  "history.importSkipped": "导入已跳过",
  "history.importRejectedByRule": "被规则拒绝",
  "history.downloadCompleted": "已下载",
  "history.fileUpgraded": "已升级",
  "history.fileRecycled": "已回收",
  "history.fileDeleted": "已删除",
  "history.fileRestored": "已恢复",
  "history.markedBad": "已标记为损坏",
  "history.fileRenamed": "已重命名",
  "history.titleMoved": "已移动",
  "history.rematched": "重新匹配",
  "history.seedingStarted": "做种中",
  "history.seedingCompleted": "做种完成",
  "history.seedingOutcome.removed": "已从下载客户端移除",
  "history.seedingOutcome.paused": "已在下载客户端中暂停",
  "history.seedingOutcome.kept": "已保留在下载客户端中",
  "history.seedingOutcome.vanished": "下载客户端中已不存在",
  "history.seedingOutcome.handedOff": "留在下载客户端中，不再跟踪",
  "history.seedingReason.notTorrent": "不是种子",
  "history.seedingReason.notInClient": "下载客户端中已没有该种子",
  "history.seedingReason.blackhole": "移除会删除其文件",
  "history.seedingReason.privateWithoutGoal": "没有做种目标的私人种子",
  "history.seedingReason.goalUnmet": "尚未达成做种目标",
  "history.seedingReason.clientLimitMet": "下载客户端报告已达到做种上限",
  "history.seedingReason.clientLimitUnmet": "下载客户端报告未达到做种上限",
  "history.seedingReason.noVerdict": "没有做种目标，下载客户端也未说明是否完成",
  "history.seedingReason.handedOff": "导入后已移交",
  "history.seedingReason.unfinishedPrivate": "未完成的私人种子",
  "history.seedingReason.unfinishedNoGoal": "未完成的种子，没有可做种的内容",
  "history.seedingReason.stateUnavailable": "无法读取做种状态",
  "history.seedingReason.protocolUnavailable": "无法读取下载客户端的协议",
  "history.seedingReason.goalsUnavailable": "无法读取已保存的做种目标",
  "history.seedingReason.removalOff": "已关闭移除已完成的下载",
  "history.subtitleDownloaded": "字幕已下载",
  "history.subtitleFailed": "字幕失败",
  "history.subtitleDeleted": "字幕已删除",
  "history.subtitleBlocklisted": "字幕已屏蔽",
  "history.downloadIgnored": "已忽略",
  "history.downloadMissing": "客户端中不可见",
  "history.actions": "操作",
  "history.expandDetails": "展开事件详情",
  "history.collapseDetails": "收起事件详情",
  "history.collectionId": "集合 ID",
  "history.episodeCountSingle": "1 集",
  "history.episodeCountMultiple": "{{count}} 集",
  "history.unknownEvent": "未知事件",
  "history.noMore": "没有更多事件",
  "history.pageRange": "{{start}}–{{end}}",
  "history.loadMore": "加载更多",
  "history.placement": "放置方式",
  "history.placementHardLink": "已创建硬链接",
  "history.placementCopy": "已复制",
  "history.placementServerCopy": "由服务器复制",
  "history.placementSymlink": "已创建符号链接",
  "history.placementRenamed": "已移至定位",
  "history.placementAlreadyPresent": "已在媒体库中",
  "history.linkFallbackFailed": "因硬链接失败而改为复制",
  "history.linkFallbackNotPossible": "因此处无法创建硬链接而改为复制",
  "history.linkFallbackUnverifiable": "因无法验证硬链接而改为复制",
  "history.linkFallbackError": "错误 {{code}}",
  "indexerErrors.title": "索引器错误记录",
  "indexerErrors.scopedTitle": "{{indexer}} — 错误记录",
  "indexerErrors.history": "错误记录",
  "indexerErrors.refresh": "刷新",
  "indexerErrors.retry": "重试",
  "indexerErrors.loading": "正在加载索引器错误…",
  "indexerErrors.loadingResponse": "正在加载获取的回应…",
  "indexerErrors.loadMore": "加载更多",
  "indexerErrors.noMore": "没有更多获取的回应",
  "indexerErrors.loadError": "无法加载索引器错误记录。",
  "indexerErrors.detailLoadError": "无法加载获取的回应。",
  "indexerErrors.detailMissing": "此获取的回应已不再提供。",
  "indexerErrors.empty": "过去 30 天内未记录任何索引器错误。",
  "indexerErrors.retentionNotice":
    "索引器错误保留 30 天。HTTP 回应包含获取的标头与内文；传输失败仅保留诊断信息。",
  "indexerErrors.occurred": "发生时间",
  "indexerErrors.indexer": "索引器",
  "indexerErrors.operation": "操作",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "分类",
  "indexerErrors.message": "消息",
  "indexerErrors.contentType": "内容类型",
  "indexerErrors.providerCode": "提供方代码 {{code}}",
  "indexerErrors.expand": "展开获取的回应",
  "indexerErrors.collapse": "收合获取的回应",
  "indexerErrors.response": "获取的 HTTP 回应",
  "indexerErrors.noHttpResponse":
    "未收到 HTTP 回应；此传输失败仅有诊断详细数据。",
  "indexerErrors.headers": "回应标头",
  "indexerErrors.noHeaders": "未获取到回应标头。",
  "indexerErrors.body": "回应内文",
  "indexerErrors.formatted": "已格式化",
  "indexerErrors.raw": "原始内容",
  "indexerErrors.redacted": "[保存前已隐藏]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "预览限制为 {{size}} 的前 1 MiB。下载完整内文以检查所有获取的字节。",
  "indexerErrors.emptyBody": "回应内文为空。",
  "indexerErrors.binaryBody":
    "此 {{size}} 的回应不是有效的 UTF-8。下载以检查获取的字节。",
  "indexerErrors.downloadFullBody": "下载完整内文",
  "settings.autoBackupsTitle": "自动备份",
  "settings.autoBackupsDisabledMissingKeyToastTitle": "自动备份已禁用",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "自动备份现在需要已保存的备份密钥。请开启“备份”以设置密钥并重新启用。",
  "settings.autoBackupsDisabledMissingKeyToastAction": "开启备份",
  "settings.autoBackupsTime": "每日备份时间",
  "settings.autoBackupsHour": "时",
  "settings.autoBackupsMinute": "分",
  "settings.autoBackupsNextRun": "下次自动备份",
  "settings.autoBackupsNextRunNeedsKey": "已禁用（请先保存密码）",
  "settings.autoBackupsKeyLabel": "自动备份密钥",
  "settings.autoBackupsKeyHelpLabel": "关于自动备份密钥",
  "settings.autoBackupsSetKey": "设置自动备份密钥",
  "settings.autoBackupsKeyAlreadySetHint": "（备份密钥已设置）",
  "settings.autoBackupsKeyCleared": "已清除备份密钥。",
  "settings.autoBackupsClearKeyTitle": "要清除备份密钥吗？",
  "settings.autoBackupsClearKeyConfirm":
    "已保存的自动备份密钥将被移除。以它创建的现有备份仍需要它才能还原。",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "已保存的自动备份密钥将被移除，且在保存新密钥之前自动备份会关闭。以它创建的现有备份仍需要它才能还原。",
  "settings.autoBackupsKeyClearedBackupsOff":
    "已清除备份密钥。在保存新密钥之前，自动备份为关闭状态。",
  "settings.autoBackupsKeyHelp":
    "将字段留空以保留现有已保存的密钥。输入至少 {{count}} 个非空白字符的新值以进行替换。",
  "settings.autoBackupsKeyRequired":
    "自动备份需要至少 {{count}} 个非空白字符的已保存备份密钥。",
  "settings.autoBackupsKeyTooShort":
    "自动备份密钥必须至少包含 {{count}} 个非空白字符。",
  "settings.autoBackupsShowKey": "显示自动备份密钥",
  "settings.autoBackupsHideKey": "隐藏自动备份密钥",
  "settings.autoBackupsSaved": "已保存自动备份设置。",
  "settings.backupLocationTitle": "备份存放位置",
  "settings.backupLocationCustomPath": "自订备份路径",
  "settings.backupLocationBrowse": "浏览",
  "settings.backupLocationEffectivePath": "使用中路径",
  "settings.backupLocationReset": "使用默认值",
  "settings.backupLocationResetTitle": "要使用默认备份文件夹吗？",
  "settings.backupLocationResetConfirm":
    "新备份将保存到 {{path}}。现有备份会留在原处，并在您切换回来之前隐藏。",
  "settings.backupLocationPickerTitle": "选择备份文件夹",
  "settings.backupLocationSaved": "已保存备份存放位置。",
  "settings.backupsSavedTitle": "已保存的备份",
  "settings.backupsEmpty": "尚未创建任何备份。",
  "settings.backupsCreate": "创建备份",
  "settings.backupsCreateTitle": "创建备份套件",
  "settings.backupsCreateDescription":
    "使用密码保护此备份。还原时亦需要相同的密码。",
  "settings.backupsConfirmPassword": "确认密码",
  "settings.backupsPasswordMismatch": "密码不符",
  "settings.backupsQueued": "已在背景开始创建备份。",
  "settings.backupsDeletedCount": "已删除 {{count}} 个备份。",
  "settings.backupsDeleteFailedCount": "删除 {{count}} 个备份失败。",
  "settings.backupsCreating": "正在创建",
  "settings.backupsReady": "就绪",
  "settings.backupsInvalid": "无效",
  "settings.backupsFailed": "失败",
  "settings.backupsEncrypted": "已加密",
  "settings.backupsPlaintext": "明文",
  "settings.backupsManual": "手动",
  "settings.backupsAutomatic": "自动",
  "settings.backupsDownload": "下载",
  "settings.backupsDelete": "删除",
  "settings.backupsDeleteConfirm":
    "确定要从服务器删除此备份套件吗？任何已下载的复本不受影响。",
  "settings.backupsDeleteSelected": "删除已选择项目",
  "settings.backupsDeleteSelectedConfirm":
    "确定要从服务器删除 {{count}} 个所选的备份套件吗？任何已下载的复本不受影响。",
  "settings.backupsSelect": "选择 {{name}}",
  "settings.backupsSelectAll": "全选备份",
  "settings.unsavedBackupChangesTitle": "未保存的备份设置",
  "settings.unsavedBackupChangesConfirm":
    "您有未保存的备份设置变更。确定不保存直接离开？",
  "settings.recycleBin": "回收站",
  "settings.recycleBinEnabled": "启用回收站",
  "settings.recycleBinEnabledHelp":
    "已删除和已替换的媒体文件会先移入回收站，再永久移除。",
  "settings.recycleBinEnabledReadonly": "回收站状态由可管理配置的用户控制。",
  "settings.recycleBinPath": "回收站文件夹",
  "settings.recycleBinPathPlaceholder": "各媒体库根目录中的 .scryer-recycle",
  "settings.recycleBinPathHelp":
    "留空则在各媒体库根目录内使用 .scryer-recycle 文件夹。自订文件夹必须是位于所有媒体库根目录之外的绝对路径。",
  "settings.recycleBinPathFilesystemWarning":
    "请将文件夹放在与媒体相同的文件系统上。在不同的文件系统上，回收会先复制每个文件再删除原始文件，速度较慢，且会破坏与下载客户端共享的硬链接。",
  "settings.recycleBinSection": "管理回收的媒体文件",
  "settings.recycleBinLibraryFilter": "媒体库",
  "settings.recycleBinEmpty": "回收站是空的。",
  "settings.recycleBinNoManageableLibraries":
    "没有可用于管理回收站项目的媒体库。",
  "settings.recycleBinRestore": "恢复",
  "settings.recycleBinDelete": "删除",
  "settings.recycleBinEmptyAll": "清空回收站",
  "settings.recycleBinEmptyConfirm":
    "永久删除当前回收站视图中的 {{count}} 个项目？此操作无法撤消。",
  "settings.recycleBinReason": "原因",
  "settings.recycleBinReasonUpgrade": "升级",
  "settings.recycleBinReasonReplaced": "已替换",
  "settings.recycleBinReasonDeleted": "已删除",
  "settings.recycleBinReasonInvalid": "无效",
  "settings.recycleBinReasonLanguage": "语言",
  "settings.recycleBinReasonRuleBlocked": "被规则阻止",
  "settings.recycleBinSize": "大小",
  "settings.recycleBinRecycled": "回收时间",
  "settings.recycleBinScheduledDeletion": "计划删除",
  "settings.recycleBinFilterPlaceholder": "依文件或作品名称筛选",
  "settings.recycleBinFilterAria": "依文件或作品名称筛选回收站文件",
  "settings.recycleBinSelectedCount": "已选择 {{count}} 个",
  "settings.recycleBinRestoreSelected": "还原已选择项目",
  "settings.recycleBinDeleteSelected": "删除已选择项目",
  "settings.recycleBinClearSelection": "清除选择",
  "settings.recycleBinNoFilterMatches": "没有符合此筛选条件的回收站文件。",
  "settings.recycleBinSelectAllFiltered": "全选已筛选的回收站文件",
  "settings.recycleBinSelectTitle": "选择 {{title}}",
  "settings.recycleBinSelectFile": "选择 {{name}}",
  "settings.recycleBinUnassociatedFiles": "未关联的文件",
  "settings.recycleBinHistory": "相关作品纪录",
  "settings.recycleBinHistoryFor": "显示 {{name}} 的相关纪录",
  "settings.recycleBinHistoryEmpty":
    "此实例中没有可用的相关纪录。作品或事件可能不存在，或此项目早于保留文件与取得链接的时间。",
  "settings.recycleBinHistoryTruncated":
    "此摘要最多显示该作品最近 5,000 笔取得与文件事件中的 50 笔相关事件。较旧的相关纪录可能未包含在内。",
  "settings.recycleBinFileCountOne": "{{count}} 个文件",
  "settings.recycleBinFileCountOther": "{{count}} 个文件",
  "settings.recycleBinBatchLimit": "一次最多选择 {{count}} 个回收站文件。",
  "settings.recycleBinRestoreQueuedOne":
    "已将 {{count}} 个回收站文件排入还原队列。",
  "settings.recycleBinRestoreQueuedOther":
    "已将 {{count}} 个回收站文件排入还原队列。",
  "settings.recycleBinDeleteQueuedOne":
    "已将 {{count}} 个回收站文件排入删除队列。",
  "settings.recycleBinDeleteQueuedOther":
    "已将 {{count}} 个回收站文件排入删除队列。",
  "settings.recycleBinRestoreSelectedTitle": "还原回收站文件",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} 个目标位置已被占用。请选择是要保留这两个文件，还是在还原前将现有文件移至回收站。",
  "settings.recycleBinRestoreOccupiedOther":
    "{{count}} 个目标位置已被占用。请选择是要保留这两个文件，还是在还原前将现有文件移至回收站。",
  "settings.recycleBinRestoreDescriptionOne":
    "将 {{count}} 个已选择的文件还原至其原始路径。",
  "settings.recycleBinRestoreDescriptionOther":
    "将 {{count}} 个已选择的文件还原至其原始路径。",
  "settings.recycleBinRestoreBadFileOne":
    "有 1 个项目是其作品已标记为不良的文件。",
  "settings.recycleBinRestoreBadFileOther":
    "有 {{count}} 个项目是其作品已标记为不良的文件。",
  "settings.recycleBinRestoreClearBadFiles":
    "仍然还原并取消其不良标记。这需要管理那些作品的权限。",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "永久删除 {{count}} 个已选择的回收站文件。此操作无法恢复。",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "永久删除 {{count}} 个已选择的回收站文件。此操作无法恢复。",
  "settings.recycleBinKeepBothAndRestore": "两者皆保留并还原",
  "settings.recycleBinReplaceExistingAndRestore": "取代现有文件并还原",
  "settings.recycleBinKeepBoth": "保留两者",
  "settings.recycleBinKeepBothDescription":
    "以 -restored 后置字词还原冲突的文件。",
  "settings.recycleBinReplaceExisting": "取代现有文件",
  "settings.recycleBinReplaceExistingDescription":
    "将各个现有文件移至回收站，然后就地还原选择的文件。",
  "status.recycleBinSettingsSaved": "回收站设置已保存。",
  "settings.recycleBinPathExistingItems":
    "更改文件夹后，已在回收站中的项目会移动到新文件夹。无法移动的项目会留在原文件夹中，并在保存后显示在此处。",
  "settings.recycleBinRetentionDays": "回收文件保留天数",
  "settings.recycleBinRetentionDaysHelp": "回收的文件会在这么多天后永久删除。",
  "settings.recycleBinRetentionDaysInvalid":
    "请输入 {{min}} 到 {{max}} 之间的整数天数。",
  "settings.recycleBinFreeSpaceEnabled": "可用空间不足时清除最旧的文件",
  "settings.recycleBinFreeSpaceHelp":
    "当回收站所在磁盘的可用空间低于此值时，回收站中的文件会从最旧的开始被永久删除，直到空间再次充足。被升级替换的文件只有在媒体库仍保留其替换文件时才会被删除。",
  "settings.recycleBinFreeSpaceThreshold": "保留的可用空间",
  "settings.recycleBinFreeSpaceUnit": "单位",
  "settings.recycleBinFreeSpaceUnitPercent": "磁盘的 %",
  "settings.recycleBinFreeSpaceUnitGigabytes": "GB",
  "settings.recycleBinFreeSpaceThresholdInvalid":
    "请输入 1 到 {{max}} 之间的整数。",
  "settings.recycleBinEffectivePaths": "删除的文件当前会移至：",
  "settings.recycleBinNoEffectivePaths": "尚未设置任何媒体库根目录。",
  "settings.recycleBinValidationError":
    "在修正此问题之前，自动清理已暂停：{{error}}",
  "settings.recycleBinRelocatedOne":
    "已将 {{count}} 个回收站项目移动到新文件夹。",
  "settings.recycleBinRelocatedOther":
    "已将 {{count}} 个回收站项目移动到新文件夹。",
  "settings.recycleBinRelocationFailedOne":
    "有 {{count}} 个回收站项目无法移动：",
  "settings.recycleBinRelocationFailedOther":
    "有 {{count}} 个回收站项目无法移动：",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "回收站设置已保存，但部分项目无法移动。",
  "appUpgrade.title": "应用升级",
  "appUpgrade.subtitle": "版本和升级管理",
  "appUpgrade.upgradeNow": "立即升级",
  "appUpgrade.confirmTitle": "要升级应用吗？",
  "appUpgrade.confirmDescription": "要升级到 {{version}} 吗？",
  "appUpgrade.confirmAction": "开始升级",
  "appUpgrade.restartNotice": "此升级期间 Scryer 将重新启动。",
  "appUpgrade.uacNotice": "Windows 将显示本地权限提升提示。",
  "appUpgrade.startFailed": "无法开始升级。",
  "appUpgrade.targetChanged": "可用的更新已更改。请检查后重试。",
  "appUpgrade.loading": "正在加载升级状态…",
  "appUpgrade.currentVersion": "当前版本",
  "appUpgrade.availableVersion": "可用版本",
  "appUpgrade.noUpdate": "没有可用升级",
  "appUpgrade.installationKind": "安装类型",
  "appUpgrade.managementOwner": "升级管理者",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "运维人员",
  "appUpgrade.eligibility": "升级资格",
  "appUpgrade.eligibility.eligible": "此安装可以在应用内升级。",
  "appUpgrade.eligibility.managed_by_docker": "此安装由 Docker 管理。",
  "appUpgrade.eligibility.managed_by_homebrew": "此安装由 Homebrew 管理。",
  "appUpgrade.eligibility.managed_by_winget": "此安装由 winget 管理。",
  "appUpgrade.eligibility.windows_supervised": "此 Windows 安装由外部管理。",
  "appUpgrade.eligibility.disabled_by_operator": "运维人员已禁用应用内升级。",
  "appUpgrade.eligibility.unsupported_layout": "不支持此安装布局。",
  "appUpgrade.eligibility.install_dir_not_writable": "安装目录不可写。",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS 正在从临时副本运行 Scryer。请将 Scryer 移动到应用程序文件夹后再打开。",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer 正在从只读卷运行。请将 Scryer 拖到应用程序文件夹后再打开。",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "此应用不是由 Scryer 应用启动的，因此升级后无法重新启动。",
  "appUpgrade.eligibility.unknown": "无法获取升级资格。",
  "appUpgrade.rebootRequired": "请重新启动 Windows 以完成此次升级。",
  "appUpgrade.activeRun": "正在升级",
  "appUpgrade.latestRun": "最近的升级",
  "appUpgrade.runStatusLabel": "状态：{{status}}",
  "appUpgrade.runStatus.queued": "排队中",
  "appUpgrade.runStatus.discovering": "正在准备",
  "appUpgrade.runStatus.running": "正在运行",
  "appUpgrade.runStatus.completed": "已完成",
  "appUpgrade.runStatus.warning": "已完成但有警告",
  "appUpgrade.runStatus.failed": "失败",
  "appUpgrade.phase.checking": "正在检查",
  "appUpgrade.phase.downloading": "正在下载",
  "appUpgrade.phase.verifying": "正在验证",
  "appUpgrade.phase.staging": "正在准备",
  "appUpgrade.phase.applying": "正在应用",
  "appUpgrade.phase.awaiting_elevation": "正在等待权限提升",
  "appUpgrade.phase.restarting": "正在重新启动",
  "appUpgrade.phase.reboot_required": "需要重新启动",
  "appUpgrade.phase.unknown": "正在处理",
  "appUpgrade.downloadProgress": "已下载 {{downloaded}} / {{total}}",
  "appUpgrade.downloadedBytes": "已下载 {{downloaded}}",
  "appUpgrade.operatorGuidance": "由运维人员管理的升级",
  "appUpgrade.guidance.winget": "请在提升权限的终端中运行此命令。",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker": "拉取新镜像，并使用您的部署配置重新创建容器。",
  "appUpgrade.guidance.homebrew": "请在终端中运行此命令。",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled": "应用内升级已被环境变量禁用。",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other": "请使用此安装的运维人员提供的升级方法。",
  "appUpgrade.installationKind.portable": "便携版",
  "appUpgrade.installationKind.directMsi": "直接 MSI",
  "appUpgrade.installationKind.macosAppBundle": "macOS 应用",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "受管理的 Windows",
  "appUpgrade.installationKind.disabled": "已禁用",
  "appUpgrade.installationKind.unsupported": "不受支持",
  "appUpgrade.success": "已升级到 {{version}}",
  "appUpgrade.failed": "升级失败。",
  "settings.lifecycleRules": "生命周期规则",
  "nav.rules": "规则",
  "settings.rulesScoring": "评分规则",
  "settings.lifecycleNavRules": "规则",
  "settings.lifecycleNavTry": "试运行规则",
  "settings.lifecycleNavHistory": "历史",
  "settings.lifecycleRuleAction": "操作",
  "settings.lifecycleActionSequence": "动作顺序",
  "settings.lifecycleSequenceObserveOnly": "仅试执行",
  "settings.lifecycleSequenceHistoryWaiting": "正在等待较早的步骤",
  "settings.lifecycleSequenceHistorySearchRequested": "已请求搜索",
  "settings.lifecycleSequenceHistorySearchAccepted": "已接受",
  "settings.lifecycleSequenceHistoryJob": "任务 {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "取消监控",
  "settings.lifecycleSequenceStepDeleteFiles": "删除文件",
  "settings.lifecycleSequenceStepChangeQualityProfile": "变更质量配置文件",
  "settings.lifecycleSequenceStepSearch": "搜索",
  "settings.lifecycleSequenceStepAddTags": "添加标签",
  "settings.lifecycleSequenceStepRemoveTags": "移除标签",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles": "删除作品与文件",
  "settings.lifecycleRuleView": "查看",
  "settings.lifecycleRuleViewTitle": "查看内置规则",
  "settings.lifecycleRuleSystemOwnedNote":
    "此规则随 Scryer 提供，无法编辑。请在规则列表中更改其状态。",
  "settings.lifecycleSwitchEnabled": "生命周期",
  "settings.lifecycleSwitchEnabledHelp": "在此实例上评估规则并显示其候选项目。",
  "settings.lifecycleSwitchActionsPaused": "暂停所有动作",
  "settings.lifecycleSwitchActionsPausedHelp":
    "暂停期间，启用的规则仍会记录候选项目，但不会取消监控、变更或删除任何东西。",
  "settings.lifecycleSwitchesLocked":
    "读取生命周期开关需要系统设置权限。请向管理员询问生命周期规则是否开启，以及动作是否已暂停。",
  "settings.lifecycleSwitchesUpdated": "生命周期设置已更新。",
  "settings.lifecycleUnpauseConfirmTitle": "要恢复生命周期动作吗？",
  "settings.lifecycleUnpauseConfirmBody":
    "启用的规则会在各宽限期结束时对候选项目采取动作，包括会删除文件的规则。",
  "settings.lifecycleUnpauseConfirmAction": "恢复动作",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "此实例未开启生命周期规则，因此不显示候选项目。",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "所有规则都已禁用，因此没有任何评估。请先将一条规则设为试执行。",
  "settings.lifecycleArmDestructiveIntro":
    "{{name}} 会删除文件。启用后，除非动作已暂停，它会在各宽限期结束时对下方的候选项目采取动作。",
  "settings.lifecycleArmDestructiveTitle": "要启用会删除文件的规则吗？",
  "settings.lifecycleRuleGraceDays": "宽限天数",
  "settings.lifecycleRuleGraceDaysHelp":
    "规则首次匹配后、操作执行前的天数（目前不会执行任何操作）。",
  "settings.lifecycleRuleScheduleHelp":
    "每条规则依自己的计划执行。每次执行会评估规则，然后套用宽限期已结束的候选项目。变更计划会保留规则的状态。每日、每周与 cron 时间使用服务器的当地时间。",
  "settings.lifecycleRuleScheduleManualHelp":
    "此规则不会自行执行。请从“执行与纪录”启动。",
  "settings.lifecycleRuleLibraries": "媒体库范围",
  "settings.lifecycleRuleLibrariesHelp":
    "不勾选任何媒体库时，规则将作用于整个收藏。",
  "settings.lifecycleRuleLibrariesAll": "所有媒体库",
  "settings.lifecycleRuleCreate": "创建生命周期规则",
  "settings.lifecycleRuleUpdate": "更新生命周期规则",
  "settings.lifecycleRuleCopy": "复制为新规则",
  "settings.lifecycleRuleCreateNew": "新建生命周期规则",
  "settings.lifecycleRuleValidationRequired":
    "名称、匹配器源码和操作为必填项。",
  "settings.lifecycleRuleConfirmDiscardTitle": "放弃未保存的更改？",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "生命周期规则编辑器中有未保存的更改，将会丢失。",
  "settings.lifecycleRuleDeleting": "删除生命周期规则 {{name}}？",
  "settings.noLifecycleRulesFound": "暂无生命周期规则。",
  "settings.lifecycleActionDoNothing": "不执行任何操作",
  "settings.lifecycleActionUnmonitorScopeKeepFiles": "取消监控该范围，保留文件",
  "settings.lifecycleActionDeleteTitleAndFiles": "删除该标题及其文件",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "取消监控该标题，删除全部文件",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "取消监控该剧集，删除现有文件",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "取消监控该范围，删除其文件",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "取消监控该季，删除其文件，若剧集为空则删除该剧集",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "取消监控该季，若剧集为空则取消监控该剧集",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "更改质量配置，若发生变化则执行搜索",
  "settings.lifecyclePreviewTitle": "预览",
  "settings.lifecyclePreviewSubtitle":
    "针对真实标题运行匹配器。预览为只读：仅报告哪些内容会匹配，不做任何更改。",
  "settings.lifecyclePreviewLibrary": "媒体库",
  "settings.lifecyclePreviewLibraryPlaceholder": "选择媒体库",
  "settings.lifecyclePreviewLimit": "标题数",
  "settings.lifecyclePreviewLimitHelp": "每次运行最多 {{max}} 个标题。",
  "settings.lifecyclePreviewRun": "运行预览",
  "settings.lifecyclePreviewRunning": "正在运行预览...",
  "settings.lifecyclePreviewNoTitles": "没有评估任何标题。",
  "settings.lifecyclePreviewColOutcome": "结果",
  "settings.lifecyclePreviewColReasons": "原因代码",
  "settings.lifecyclePreviewOutcomeMatch": "匹配",
  "settings.lifecyclePreviewOutcomeNoMatch": "不匹配",
  "settings.lifecyclePreviewOutcomeUnknown": "未知",
  "settings.lifecyclePreviewOutcomeError": "错误",
  "settings.lifecyclePreviewMeta": "评估时间 {{time}} · 匹配器 {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "规则",
  "settings.lifecyclePreviewRuleSelectPlaceholder": "选择已保存的规则",
  "settings.lifecycleRuleUpdated": "生命周期规则已更新。",
  "settings.lifecycleRuleCreated": "生命周期规则已创建，并以禁用状态保存。",
  "settings.lifecycleRuleDeleted": "生命周期规则 {{name}} 已删除。",
  "settings.lifecycleRuleState": "状态",
  "settings.lifecycleRuleStateHelp":
    "禁用的规则永远不会被评估。试执行会记录候选项目但不采取动作。启用的规则会在各宽限期结束后对候选项目采取动作。",
  "settings.lifecycleRuleStateUpdated": "已更新 {{name}}。",
  "settings.lifecycleRuleStateDisabled": "禁用",
  "settings.lifecycleRuleStateDisabledHelp": "永不评估。",
  "settings.lifecycleRuleStateDryRun": "试执行",
  "settings.lifecycleRuleStateDryRunHelp": "记录候选项目；不采取动作。",
  "settings.lifecycleRuleStateEnabled": "启用",
  "settings.lifecycleRuleStateEnabledHelp":
    "在候选项目的宽限期结束时采取动作。",
  "settings.lifecycleRuleEditedSinceEnabled":
    "启用后已编辑。请检查候选项目并再次启用。",
  "settings.lifecycleRuleSystemOwned": "内建",
  "settings.lifecycleArmDestructiveLoading": "正在统计该规则已持有的候选项…",
  "settings.lifecycleArmDestructiveCount": "有 {{count}} 个候选项可能被处理。",
  "settings.lifecycleArmDestructiveNoCandidates":
    "该规则目前没有可被处理的候选项。",
  "settings.lifecycleArmDestructiveCountChanged":
    "你阅读期间数量发生了变化：该规则现在持有 {{count}} 个。请核对数字并再次确认。",
  "settings.lifecycleArmDestructiveAcknowledge":
    "我明白该规则可能删除 {{count}} 个标题的文件。",
  "settings.lifecycleArmDestructiveConfirm": "启用",
  "settings.lifecycleCandidatesTitle": "即将移除",
  "settings.lifecycleCandidatesSubtitle":
    "规则已符合的作品，最早到期的排在最前。这里的项目都尚未被处理。",
  "settings.lifecycleCandidatesFilterRule": "规则",
  "settings.lifecycleCandidatesFilterState": "状态",
  "settings.lifecycleCandidatesFilterLibrary": "媒体库",
  "settings.lifecycleCandidatesAllRules": "全部规则",
  "settings.lifecycleCandidatesAllStates": "全部状态",
  "settings.lifecycleCandidatesAllLibraries": "全部媒体库",
  "settings.lifecycleCandidatesColRule": "规则",
  "settings.lifecycleCandidatesColState": "状态",
  "settings.lifecycleCandidatesColFirstMatched": "首次匹配",
  "settings.lifecycleCandidatesColDue": "到期",
  "settings.lifecycleCandidatesHeldSince": "自 {{time}} 起挂起",
  "settings.lifecycleCandidatesEmpty": "没有符合这些筛选条件的候选项。",
  "settings.lifecycleCandidateExclude": "排除此标题",
  "settings.lifecycleCandidateStateObserving": "观察中",
  "settings.lifecycleCandidateStatePendingAction": "待执行",
  "settings.lifecycleCandidateStateDue": "已到期",
  "settings.lifecycleCandidateStateExecuting": "执行中",
  "settings.lifecycleCandidateStateSucceeded": "成功",
  "settings.lifecycleCandidateStateFailed": "失败",
  "settings.lifecycleCandidateStateCanceled": "已取消",
  "settings.lifecycleCandidateStateExcluded": "已排除",
  "settings.lifecycleCandidateStateBlocked": "已阻止",
  "settings.lifecycleCountdownDueNow": "现已到期",
  "settings.lifecycleCountdownInMinutes": "{{count}} 分钟后",
  "settings.lifecycleCountdownInHours": "{{count}} 小时后",
  "settings.lifecycleCountdownInDays": "{{count}} 天后",
  "settings.lifecycleCountdownOverdueMinutes": "已逾期 {{count}} 分钟",
  "settings.lifecycleCountdownOverdueHours": "已逾期 {{count}} 小时",
  "settings.lifecycleCountdownOverdueDays": "已逾期 {{count}} 天",
  "settings.lifecycleRunScope": "范围",
  "settings.lifecycleRunScopeAll": "全部规则",
  "settings.lifecycleRunEvaluationNow": "立即评估",
  "settings.lifecycleRunEvaluationRunning": "评估中…",
  "settings.lifecycleRunActionsNow": "立即执行动作",
  "settings.lifecycleRunActionsRunning": "正在执行动作…",
  "settings.lifecycleRunActionsNeedsRule":
    "请在上方选择一条规则以立即执行其动作。",
  "settings.lifecycleRunActionsHeldHelp":
    "立即执行动作会先评估规则，与每次计划执行相同，因此会重新检视被暂缓的作品。评估新加入且已到期的作品（例如没有宽限期的规则）会在同一次执行中处理，包括删除。",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "请选择要执行动作的规则。规则只会为自己执行动作，因此立即执行需要指定一条规则。",
  "settings.lifecycleRunStarted": "运行已启动。",
  "settings.lifecycleRunNotStarted": "未启动任何内容：{{message}}",
  "settings.lifecycleEvaluationRunsTitle": "评估运行",
  "settings.lifecycleEvaluationRunsEmpty": "尚未记录任何评估运行。",
  "settings.lifecycleActionRunsTitle": "动作运行",
  "settings.lifecycleActionRunsEmpty": "尚未记录任何动作运行。",
  "settings.lifecycleRunColStarted": "开始时间",
  "settings.lifecycleRunColStatus": "状态",
  "settings.lifecycleRunColCounts": "计数",
  "settings.lifecycleRunColDuration": "耗时",
  "settings.lifecycleRunCounts":
    "已评估 {{evaluated}} · 匹配 {{matched}} · 未匹配 {{noMatch}} · 未知 {{unknown}} · 错误 {{errors}}",
  "settings.lifecycleRunDuration": "{{seconds}} 秒",
  "settings.lifecycleRunRevision": "修订 {{revision}}",
  "settings.lifecycleRunStatusRunning": "运行中",
  "settings.lifecycleRunStatusSucceeded": "成功",
  "settings.lifecycleRunStatusFailed": "失败",
  "settings.lifecycleRunStatusHeld": "已挂起",
  "settings.lifecycleRunStatusAlreadySatisfied": "已满足",
  "settings.lifecycleRunStatusSkipped": "已跳过",
  "settings.lifecycleActionRunColAttempt": "尝试次数",
  "settings.lifecycleExclusionsTitle": "排除项",
  "settings.lifecycleExclusionsSubtitle":
    "生命周期规则绝不能处理的标题。全局排除对所有规则生效。",
  "settings.lifecycleExclusionsEmpty": "没有排除项。",
  "settings.lifecycleExclusionColScope": "范围",
  "settings.lifecycleExclusionColReason": "原因",
  "settings.lifecycleExclusionColCreated": "添加时间",
  "settings.lifecycleExclusionScopeGlobal": "全部规则",
  "settings.lifecycleExclusionRemove": "移除排除",
  "settings.lifecycleExclusionRemoved": "已移除 {{title}} 的排除。",
  "settings.lifecycleExclusionRemoving": "要移除 {{title}} 的排除吗？",
  "settings.lifecycleExcludeTitle": "从生命周期规则中排除",
  "settings.lifecycleExcludeBody":
    "{{title}} 将从下一次评估起被排除，其候选项会转为已排除。",
  "settings.lifecycleExcludeScope": "范围",
  "settings.lifecycleExcludeScopeGlobal": "全部规则",
  "settings.lifecycleExcludeReason": "原因",
  "settings.lifecycleExcludeReasonPlaceholder": "排除此标题的原因（可选）",
  "settings.lifecycleExcludeConfirm": "排除",
  "settings.lifecycleExcluded": "已将 {{title}} 从生命周期规则中排除。",
  "settings.refLifecycleTitle": "生命周期输入参考",
  "settings.refLifecycleIntro":
    "每条生命周期规则每个主体会收到一个 input 对象：input.subject 识别正在评估的项目，input.library 指出其所属媒体库，input.facts 带有事实快照，而评估外层环境则位于 input 本身。事实是普通的值，若没有可报告的内容，该索引键就会直接缺失 — 因此请写 input.facts.monitored，而非状态检查。若规则读取了 Scryer 无法为该主体观察到的事实，Scryer 会为您暂缓该主体；您永远不需要自行编写该保护机制。",
  "settings.refLifecycleOutputTitle": "规则输出",
  "settings.refLifecycleOutputIntro":
    "规则通过定义操作，以及选用的 unknown 与 reasons，说明要做什么。只要至少一项操作对某对象成立，该对象即为符合。若决策不完全符合此结构，将直接拒绝而非强制转换类型。",
  "settings.refLifecycleOutputUnknown":
    "unknown — 布尔值。当规则本身信息不足无法决策时进行设置；unknown 永远优先于 match。Scryer 无法观察到的事实已为您自动处理，因此这仅用于您自己的判断。",
  "settings.refLifecycleOutputReasons":
    "reasons — 由最多 32 个简短机器代码组成的列表或集合，每个最多 120 个字符，用于说明决策。它们会保存在候选项目上并显示在预览中。",
  "settings.refLifecycleOutputNoPackage":
    "请勿撰写 package 或 import 行。Scryer 在保存规则时会自动添加这两者，并在加载编辑器时将其去除。",
  "settings.refLifecycleSectionInput": "— 评估外层封装",
  "settings.refLifecycleInputSchemaVersion":
    "此规则所依据撰写的生命周期输入文件版本",
  "settings.refLifecycleInputEvaluationTime":
    "每次执行获取一次的 RFC3339 时间戳记，让每个主体与相同的时钟进行比较。请将其用于日期计算 — 虽然存在 time.now_ns()，但它会让同一主体在重试时产生不同决策。",
  "settings.refLifecycleSectionSubject": "— 评估中的作品、季或单集",
  "settings.lifecycleFileSummary": "{{count}} 个文件 · {{size}}",
  "settings.lifecycleTestTitle": "测试主体",
  "settings.lifecyclePreviewExcluded": "排除的主体",
  "settings.lifecyclePreviewEstimatedDue": "若现在符合条件：{{time}}",
  "settings.lifecyclePreviewDue": "宽限截止时间：{{time}}",
  "settings.lifecyclePreviewSubject": "测试主体",
  "settings.lifecyclePreviewSample": "媒体库范例",
  "settings.lifecycleRuleTemplate": "模板",
  "settings.lifecycleRuleTemplatePlaceholder": "从模板开始",
  "settings.lifecycleFileDeleted": "已删除",
  "settings.lifecycleFilePending": "等待中",
  "settings.lifecycleFileColPath": "文件",
  "settings.lifecycleFileResults": "文件结果",
  "settings.lifecycleFileProgress":
    "已删除 {{completed}} 个 · 剩余 {{remaining}} 个",
  "settings.refLifecycleSubjectId": "所选范围的 Scryer 作品、合集或单集标识符",
  "settings.refLifecycleCollectionId":
    "季与单集主体所属的季度合集 ID（若已知）",
  "settings.refLifecycleSubjectKind":
    "评估中的细微程度：title（作品）、season（季）或 episode（单集）",
  "settings.refLifecycleSubjectTitleId": "主体所属作品的 Scryer 标识符",
  "settings.refLifecycleSubjectSeasonNumber":
    "季与单集主体的季度编号（若已知）",
  "settings.refLifecycleSubjectEpisodeId": "单集标识符；仅存在于单集主体",
  "settings.refLifecycleSubjectFacet":
    "作品的媒体面向（movie 电影、series 剧集、anime 动漫）",
  "settings.refLifecycleSubjectName": "作品、季或单集的显示标签",
  "settings.refLifecycleSubjectYear": "作品的发布年份（若已知）",
  "settings.refLifecycleSectionLibrary": "— 主体所属的媒体库",
  "settings.refLifecycleLibraryId": "容纳该主体的媒体库标识符",
  "settings.refLifecycleLibraryName": "该媒体库的显示名称",
  "settings.refLifecycleSectionQualityProfile": "— 本次评估针对的质量配置文件",
  "settings.refLifecycleQualityProfileId": "质量配置文件的 ID（如已知）",
  "settings.refLifecycleQualityProfileName": "质量配置文件的名称（如已知）",
  "settings.refLifecycleQualityProfileMain": "是否为该作品的主质量配置文件",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" 基于所有文件决定整个作品的操作；"quality_profile" 仅针对此配置文件的文件决定文件、搜索、质量配置文件和字幕操作',
  "settings.refLifecycleSectionSeason": "季（仅限季动作）",
  "settings.refLifecycleSeasonId": "正在判断的季 ID。",
  "settings.refLifecycleSeasonFacts":
    "季本身的事实，由季动作（例如 delete_season_files）读取。",
  "settings.refLifecycleSeasonObservations": "季事实的观察封套。",
  "settings.refLifecycleSectionEpisode": "集数（仅限集数动作）",
  "settings.refLifecycleEpisodeId": "正在判断的集 ID。",
  "settings.refLifecycleEpisodeNumber": "集数在该季内的编号（若已知）。",
  "settings.refLifecycleEpisodeFacts":
    "集数本身的事实，由集数动作（例如 delete_episode_files）读取。",
  "settings.refLifecycleEpisodeObservations": "集数事实的观察封套。",
  "settings.refLifecycleFactsStorageRoots":
    "主体文件所在的每个已设置根目录各一项，连同该根目录的可用空间。任何一个根目录无法读取时为未知。",
  "settings.refLifecycleSectionStorageRoots": "保存空间根目录",
  "settings.refLifecycleStorageRootId": "已设置根目录的 ID。",
  "settings.refLifecycleStorageRootPath": "已设置根目录的路径。",
  "settings.refLifecycleStorageRootAvailableBytes":
    "根目录所在磁盘区的可用字节。",
  "settings.refLifecycleStorageRootTotalBytes": "根目录所在磁盘区的总字节。",
  "settings.refLifecycleStorageRootAvailablePercent":
    "根目录所在磁盘区的可用空间占总量的百分比。",
  "settings.refLifecycleFactsStorageRootsValue":
    "主体文件所在的根目录（若已知）。",
  "settings.refLifecycleSectionFacts":
    "— 事实快照；每个事实为纯值，当事实不存在或无法观察到时，该字段会缺失",
  "settings.refLifecycleFactsMonitored": "该主体是否受到监控",
  "settings.refLifecycleFactsTags":
    "继承自主作品的用户自订标签（小写），来自管理员在“设置”中维护的标签注册表；排除保留的 scryer: 设置项目",
  "settings.refLifecycleFactsQualityProfileId": "继承自主作品的质量配置文件",
  "settings.refLifecycleFactsAddedAt": "主体加入媒体库的时间",
  "settings.refLifecycleFactsAddedByUserId":
    "添加该主体的用户；若由扫描或探索创建则缺失",
  "settings.refLifecycleFactsAddedByUsername": "添加该主体的用户名",
  "settings.refLifecycleFactsRequested": "媒体请求是否创建了该主体",
  "settings.refLifecycleFactsRequestedByUserIds":
    "请求该主体的用户：提交者加上任何其他请求者",
  "settings.refLifecycleFactsRequestedByUsernames": "这些请求者的用户名",
  "settings.refLifecycleFactsRequestedAt": "作品首次被请求的时间",
  "settings.refLifecycleFactsFirstImportedAt": "主体首次导入文件的时间",
  "settings.refLifecycleFactsLastUpgradedAt":
    "主体上次升级的时间。当前尚未收集，因此一律为 unknown。",
  "settings.refLifecycleFactsHasFile": "主体在硬盘上是否至少有一个文件",
  "settings.refLifecycleFactsFileCount": "主体在硬盘上有多少个文件",
  "settings.refLifecycleFactsTotalFileSizeBytes": "主体文件在硬盘上的总大小",
  "settings.refLifecycleFactsFiles": "主体的文件，包含各文件媒体详细信息",
  "settings.refLifecycleFactsEpisodeCount": "主体涵盖多少单集",
  "settings.refLifecycleFactsEpisodeFileCount": "这些单集中有多少个具备文件",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "这些单集中有多少个受到监控",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "这些集数中，因填充集或回顾集政策跳过而未监控的集数",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "单集在其节目中按播出日期的排名",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "依最新符合资格的已下载单集排名的季度顺序",
  "settings.refLifecycleFactsActiveDownloads":
    "主体是否有正在进行中的下载。当前尚未收集，因此一律为 unknown。",
  "settings.refLifecycleFactsWatchedByUserIds":
    "观看过此主体的用户。对于一季或整部剧集，仅计入看过其中每一集已播出单集的用户，包括文件遗失的单集。未来单集已排除；未确定的播出日期或不完整的信号为 unknown。没有已播出单集的季或剧集永远不会算作完成。",
  "settings.refLifecycleFactsLastWatchedAt": "任何用户上次播放该主体的时间",
  "settings.refLifecycleFactsWatchedByUsernames": "观看过该对象的用户名",
  "settings.refLifecycleFactsWatchedByUsers":
    "观看过该对象的每位用户，及其最近一次播放与播放次数",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "主体的请求者中是否至少有一人播放过它",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "主体的请求者是否每个人都播放过它",
  "settings.refLifecycleFactsRequestLeaseState":
    "主体请求租约的聚合状态：none、dormant、active 或 expired",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "主体最后一笔有效租约到期的时间",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "仍锁定该主体的请求租约数量",
  "move.dialogTitle": "移动标题",
  "move.destinationLibrary": "目标库",
  "move.destinationRoot": "目标根目录",
  "move.destinationRootPlaceholder": "选择根目录",
  "move.actionHeading": "移动到…",
  "move.actionDescription":
    "将该标题的文件移动到另一个根目录，或移动到另一个库。",
  "move.actionButton": "移动到…",
  "move.kindRootHeading": "移动到另一个根目录",
  "move.kindLibraryHeading": "移动到另一个库",
  "move.noOtherRoots":
    "当前库没有其他可作为目标的根目录。请为该库添加根目录，或把该标题移动到另一个库。",
  "move.noOtherLibraries": "你没有管理其他可接收此标题的库。",
  "move.back": "返回",
  "move.next": "下一步",
  "move.destinationNoSelection": "未选择任何标题。",
  "move.destinationMixedSourceLibraries":
    "所选内容跨越多个库；请一次移动一个库。",
  "move.destinationCrossLibraryNotice":
    "这些标题将离开当前库，成为 {{library}} 的一部分。",
  "move.transferIntoLibrary": "将转移到 {{library}}。",
  "move.sameNameWarning":
    "{{library}} 中已有名为“{{title}}”的标题。Scryer 从不按名称合并，因此本次转移后会保留两个同名标题。",
  "move.ambiguousDestinationHelp":
    "目标库中有多个标题与此标题具有相同的标识，Scryer 不会替你猜测。请先在目标库中理清标识，然后再移动此标题。",
  "move.ambiguousCandidateShared": "共享 {{identities}}",
  "move.mergeStatement":
    "将合并到“{{title}}”。两者合为一个标题：此标题的标识被并入，并以“{{title}}”的设置为准。",
  "move.mergeSummaryHeading": "这次合并会做什么",
  "move.mergeNoDetails": "这次合并不会带走其他内容。",
  "move.mergeBlockedHeading": "此合并无法执行：以下记录无法迁移。",
  "move.mergeCarried":
    "{{files}} 个媒体文件和 {{history}} 条历史记录会一并带过去。",
  "move.mergeDropped":
    "被合并标题的其他 {{count}} 条记录不会被接管，将随其一并退役。",
  "move.mergeRoleChangesHeading": "{{demotions}} 个文件将成为附加副本",
  "move.mergeRoleChangesHeadingPlain": "文件角色",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "“{{title}}”已有这些剧集的主文件。传入的文件将作为附加副本保留，已有的文件不会被替换。",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "“{{title}}”已有主文件。传入的文件将作为附加副本保留，已有的文件不会被替换。",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "本次移动中的另一个文件已是这些剧集的主文件，因此这些文件将作为附加副本保留。",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "本次移动中的另一个文件已是主文件，因此该文件将作为附加副本保留。",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "这些文件在此处登记在两个剧集下，而在目标处它们是同一剧集。在那里每个文件只登记一次。",
  "move.mergeRoleUnnamedFile": "文件 {{id}}",
  "move.catalogOnlyFastPath":
    "这些标题在磁盘上没有文件，因此这只是目录重新分配：不移动任何内容，也无需选择模式。",
  "move.selectDestinationPrompt": "选择一个目标根目录以查看计划。",
  "move.previewLoading": "正在生成计划…",
  "move.gatheringInfo": "正在收集所有信息…",
  "move.methodManaged": "由 Scryer 移动文件",
  "move.methodManual": "我会自行移动文件",
  "move.manualLoading": "正在加载文件夹指引…",
  "move.manualInstructions": "移动文件后，请返回此处并按“下一步”。",
  "move.changeDestination": "变更目的地",
  "move.manualMappingChanged":
    "目录位置已变更。在再次按“下一步”之前，请先检查更新后的文件夹。",
  "move.facetConversion":
    "此次移动会将媒体类型从{{from}}更改为{{to}}。文件名保持不变。",
  "move.facetConversionSampled": "仅检查了部分标题，其他设置也可能受影响。",
  "move.facetSettingsChange": "移动后作用会改变的设置：",
  "move.facetSettingsUnused": "保留但不再使用的设置：",
  "move.facetSettingsRemoved": "将被移除的值：",
  "move.facetSettingMalScore": "MyAnimeList 评分",
  "move.facetSettingAnimeType": "动漫类型",
  "move.facetSettingAnimeStatus": "动漫状态",
  "move.manualStructure":
    "请使用下方的目的地文件夹，保留文件名称与相对目录结构。“下一步”将更新目录并确认您已移动文件；Scryer 不会检查或变更这些文件。",
  "move.manualSource": "当前文件夹",
  "move.manualDestination": "移至文件夹",
  "move.retryInstructions": "重新加载指引",
  "move.previewFailed": "无法预览此次移动。",
  "move.planChanged": "自你预览以来计划已经变化。确认前请查看新的计划。",
  "move.rePreview": "重新预览",
  "move.summaryTitles": "标题",
  "move.summaryFiles": "文件",
  "move.summarySize": "总大小",
  "move.sampledItems": "样本",
  "move.blockedHeading": "{{count}} 个标题暂时无法移动",
  "move.blockedHelp": "取消选择它们以移动其余内容，或等待其任务完成。",
  "move.deselect": "取消选择",
  "move.deselectedCount": "已从本次移动中移除 {{count}} 个标题。",
  "move.restoreSelection": "恢复选择",
  "move.titleFileSummary": "{{files}} 个文件 · {{size}}",
  "move.freeSpaceRequired": "目标需要 {{required}}；可用 {{available}}。",
  "move.freeSpaceUnknown": "未知",
  "move.freeSpaceInsufficient": "目标位置的可用空间不足。",
  "move.startRefusedNoSpace":
    "目标位置的可用空间不足以完成此次移动。请释放空间或减少要移动的作品数量后重试。",
  "move.freeSpaceNotProbed": "无法测量目标卷。",
  "move.freeSpaceRecycleOtherVolume":
    "回收站位于另一个卷上，需要 {{required}}。",
  "move.typedConfirmationPrompt": "输入短语以确认",
  "move.confirm": "开始移动",
  "move.startFailed": "无法开始移动。",
  "move.operationLoading": "正在加载操作…",
  "move.operationLoadFailed": "无法加载该操作。",
  "move.operationMissing": "该操作已不存在。",
  "move.operationProgress": "标题 {{titles}} · 文件 {{files}} · {{bytes}}",
  "move.transferShowMore": "显示更多",
  "move.groupShowing": "显示 {{shown}} / {{total}}",
  "move.groupShowMore": "再显示 {{count}} 个",
  "move.transferFilesForTitle": "显示 {{title}} 的文件",
  "move.transferFilePath": "文件",
  "move.transferCopyProgress": "放置进度",
  "move.transferPlacementAwaitingComparison": "等待比对",
  "move.transferVerifyProgress": "验证进度",
  "move.transferNoFiles": "此作品没有文件传输。",
  "move.transferFileState.QUEUED": "已排入队列",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "等待保存空间 · 每 2 分钟检查一次",
  "move.transferFileState.DUPLICATE": "重复文件 (未复制)",
  "move.transferFileState.MOVING": "移动中",
  "move.transferFileState.VERIFYING": "验证中",
  "move.transferFileState.COMPARING": "正在比对文件",
  "move.transferFileState.RECORDING": "正在记录结果",
  "move.transferFileState.DONE": "完成",
  "move.transferFileState.FAILED": "错误",
  "move.transferFileState.BLOCKED": "已封锁",
  "move.transferFileState.CANCELED": "已取消",
  "move.transferFileState.NOT_PROCESSED": "未处理",
  "move.transferShowLess": "显示较少",
  "move.transferOverallProgress": "整体进度",
  "move.transferEstimating": "正在估算…",
  "move.transferDisconnected": "正在重新连接…",
  "move.transferEta": "剩余约 {{minutes}} 分钟",
  "move.transferColumnTitle": "标题",
  "move.transferColumnStatus": "状态",
  "move.transferColumnFiles": "已完成/总计文件",
  "move.transferColumnCurrentFile": "当前文件",
  "move.transferColumnProgress": "进度",
  "move.transferRange": "第 {{from}}–{{to}} 项，共 {{total}} 项",
  "move.transferPrevious": "上一步",
  "move.transferNext": "下一步",
  "move.transferActive": "{{copying}} 个正在移动 · {{verifying}} 个正在验证",
  "move.transferActiveRecording":
    "{{copying}} 个移动中 · {{verifying}} 个验证中 · {{recording}} 个记录中",
  "move.transferTitleRecording": "正在记录结果",
  "move.transferDetailPending": "没有更多详细信息。",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst": "{{from}} 与 {{to}} 重复，已去重",
  "move.cancelAction": "取消操作",
  "move.cancelRequested": "已请求取消；操作会在下一个标题处停止。",
  "move.cancelNotPossible": "该操作已经结束。",
  "move.cancelFailed": "无法请求取消。",
  "move.cancelDraining": "将在下一个标题处停止",
  "move.resumeAction": "继续",
  "move.resumeRequested": "正在从最后一个已校验检查点继续。",
  "move.resumeNotPossible": "该操作无法继续。",
  "move.resumeFailed": "无法继续该操作。",
  "move.retryAction": "重试",
  "move.retryRequested": "正在从上次验证的检查点重试。",
  "move.retryNotPossible": "此操作无法重试。",
  "move.retryFailed": "重试操作失败。",
  "move.abandonAction": "放弃",
  "move.abandonRequested":
    "已放弃。其作品与根目录已释放；已完成的作品保持不变，当保存装置恢复后可点击“重试”以移动其余部分。",
  "move.abandonNotPossible": "此操作已停止。",
  "move.abandonFailed": "放弃操作失败。",
  "move.stalledNoRunner": "无执行程序",
  "move.stalledGuidance":
    "当前没有执行程序处理此操作。若保存装置已恢复，请按“继续”。若无法恢复，请按“放弃”以释放其作品与根目录；之后即可重试。",
  "move.planAgainAction": "重新规划",
  "move.planAgainTitleAction": "重新规划此作品",
  "move.planAgainFailed": "无法开启移动对话方块。",
  "move.planAgainCatalogBlocked":
    "{{count}} 部作品未包含在“重新规划”中，因为在验证文件后其目录更新未完成；“重试”可完成这些更新。",
  "move.reason.ownership_conflict":
    "另一个操作仍占用部分作品或根目录。请等待其完成 (或取消该操作)，然后重试。",
  "move.reason.storage_error":
    "文件无法读取或写入。未从来源端移除任何文件。请解决保存问题 (可用空间、权限、挂载)，然后重试；已通过验证的文件不会再次复制。",
  "move.reason.verification_mismatch":
    "复制的文件与来源不符。来源文件未受影响且未信任复制的文件。请重试；若相同文件再次失败，请检查目的地磁盘。",
  "move.reason.stale_plan":
    "取得预览后，规划底层的状态已变更。已完成的作品状态一致。请重新规划移动以取得全新预览。",
  "move.reason.merge_unavailable":
    "此作品无法再合并至其目的地。请修复目的地作品 (或取消选择)，然后再次规划移动。",
  "move.reason.catalog_write_failed":
    "文件已复制并通过验证，但目录更新失败。未从来源端移除任何内容。请重试以完成目录更新；在成功之前请勿为此作品规划新的移动。",
  "move.reason.source_cleanup_failed":
    "移动已完成，但无法移除旧副本。请重试以将其移除，或确认作品能从新位置播放后自行删除旧文件夹。",
  "move.reason.stranded": "此操作已接受但从未执行。请重试，或重新规划移动。",
  "move.reason.canceled":
    "已在作品边界处取消。已完成的作品保持不变；请重试以移动其余部分。",
  "move.reason.abandoned":
    "已放弃。已完成的作品保持不变。待保存装置恢复后可重试。",
  "move.reason.root_unavailable":
    "此操作所需的根文件夹不可用。请在重新挂载后继续，或放弃操作以释放其作品。",
  "move.class.ROOT_MOVE": "移动到目标根目录",
  "move.class.CROSS_LIBRARY_TRANSFER": "转移到其他库",
  "move.class.CATALOG_ONLY": "仅目录（磁盘上无文件）",
  "move.class.NO_OP": "已在目标位置",
  "move.class.NEEDS_RESOLUTION": "需要决定",
  "move.class.INCOMPATIBLE": "无法前往那里",
  "move.planKind.MOVE": "移动",
  "move.planKind.RENAME": "重命名",
  "move.planKind.MERGE": "合并",
  "move.planKind.DEDUP": "可能与相同文件合并",
  "move.planKind.CATALOG_CHANGE": "目录变更",
  "move.planKind.ROLE_CHANGE": "角色变更",
  "move.planKind.NO_OP": "无变化",
  "move.planKind.BLOCKED": "已阻止",
  "move.planKind.UNMANAGED_CONTENT": "未纳管的内容",
  "move.planKind.WARNING": "警告",
  "move.operationState.QUEUED": "排队中",
  "move.operationState.PREPARING": "准备中",
  "move.operationState.MOVING": "移动中",
  "move.operationState.VERIFYING": "校验中",
  "move.transferDismiss": "关闭",
  "move.operationState.RECONCILING": "对账中",
  "move.operationState.CLEANING_UP": "清理中",
  "move.operationState.COMPLETED": "已完成",
  "move.operationState.COMPLETED_WITH_WARNINGS": "已完成（有警告）",
  "move.operationState.CANCELED": "已取消",
  "move.operationState.FAILED": "已失败",
  "move.checkpointState.PENDING": "待处理",
  "move.checkpointState.MOVING": "移动中",
  "move.checkpointState.VERIFYING": "校验中",
  "move.checkpointState.RECONCILING": "对账中",
  "move.checkpointState.CLEANING_UP": "清理中",
  "move.checkpointState.COMPLETED": "已完成",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "已完成（有警告）",
  "move.checkpointState.SKIPPED": "已跳过",
  "move.checkpointState.BLOCKED": "已阻止",
  "move.checkpointState.FAILED": "已失败",
  "move.operationType.TITLE_FOLDER_RECOVERY": "作品文件夹恢复（保留原始文件）",
  "move.operationType.FOLDER_REASSIGNMENT": "文件夹重新分配",
  "move.operationType.ROOT_MOVE": "根目录移动",
  "move.operationType.ROOT_CHANGE": "根目录变更",
  "move.operationType.ROOT_CONSOLIDATION": "根目录合并",
  "move.operationType.CROSS_LIBRARY_TRANSFER": "跨库转移",
  "move.toastPreparing": "正在准备…",
  "move.toastTitlesProgress": "{{current}} / {{total}} 个标题",
  "move.toastDoneSubtitle": "移动完成 · {{count}} 个标题",
  "move.toastWarningsSubtitle": "已完成（有警告）· {{count}} 个标题",
  "move.toastWarningsChip": "部分标题需要在活动中查看。",
  "move.toastFailedSubtitle": "移动失败",
  "move.toastCanceledSubtitle": "移动已取消",
  "move.startedHeading": "移动已开始。可在“活动”中跟踪进度。",
  "move.viewInActivity": "在活动中查看",
  "rootChange.rowAction": "更改根目录",
  "rootChange.unavailableWhileUnsaved": "请先保存或放弃未保存的根目录改动。",
  "rootChange.dialogTitle": "更改根目录",
  "rootChange.dialogDescription":
    "{path} 上的所有内容都会移动。整根操作不能落下任何一个条目。",
  "rootChange.destinationHeading": "这个根目录去往何处",
  "rootChange.destinationNewPath": "一个新路径",
  "rootChange.destinationNewPathHelp":
    "根目录保留其身份和条目归属，只有路径会改变。",
  "rootChange.destinationExistingRoot": "本媒体库的另一个根目录",
  "rootChange.destinationExistingRootHelp":
    "这个根目录会并入你选择的根目录，其配置随后被停用。",
  "rootChange.destinationNoOtherRoots": "本媒体库没有可供并入的其他根目录。",
  "rootChange.destinationPathPlaceholder": "/mnt/new-disk/movies",
  "rootChange.planChanged": "自你预览以来计划已发生变化。请在确认前重新预览。",
  "rootChange.previewFailed": "无法预览此次根目录更改。",
  "rootChange.previewing": "正在读取整个根目录。",
  "rootChange.preview": "预览",
  "rootChange.confirm": "开始",
  "rootChange.startFailed": "无法开始此次根目录更改。",
  "rootChange.startedHeading": "根目录更改已开始。可在活动中跟踪。",
  "rootChange.viewInActivity": "在活动中查看",
  "rootChange.identityKeepsRoot":
    "该根目录保留其身份以及全部 {titles} 项条目归属。",
  "rootChange.identityKeepsDefault": "它仍然是本媒体库的默认根目录。",
  "rootChange.identityLosesDefault": "它不再是本媒体库的默认根目录。",
  "rootChange.consolidationStatement":
    "该根目录上的全部 {titles} 个条目都会移动到你选择的根目录。",
  "rootChange.consolidationRetiresConfiguration":
    "源根目录的配置会在所有内容落位、回收站处理全部完成之后停用。",
  "rootChange.defaultTransfers":
    "目标根目录将成为本媒体库的默认根目录，新内容会保存到那里。",
  "rootChange.defaultStays": "本媒体库的默认根目录不变。",
  "rootChange.accountingHeading": "该根目录上的每一个条目",
  "rootChange.accountingAssigned": "已归属",
  "rootChange.accountingRelocating": "移动",
  "rootChange.accountingCatalogOnly": "仅目录记录",
  "rootChange.accountingBlocked": "受阻",
  "rootChange.accountingDoesNotClose": "各项数字与总数不符。请勿确认此计划。",
  "rootChange.blockedTitlesHeading": "有 {count} 个条目无法进入本次操作。",
  "rootChange.blockedTitlesNoExclude":
    "请在开始前修复。整根操作不能落下任何一个条目。",
  "rootChange.groupsHeading": "这次合并会做什么",
  "rootChange.group.movingIntoUnusedFolders": "移入空闲文件夹",
  "rootChange.group.mergingWithDestinationTitles": "合并",
  "rootChange.group.folderNameCollisions": "文件夹名已被占用",
  "rootChange.group.mediaCollisions": "媒体文件名已被占用",
  "rootChange.group.dedupEligibleFiles": "可能相同",
  "rootChange.group.companionCollisions": "附属文件名已被占用",
  "rootChange.group.untrackedSourceEntries": "源端未跟踪项",
  "rootChange.renamedFoldersHeading": "会改名的文件夹",
  "rootChange.renamedFoldersSampled": "此处仅列出前若干个文件夹。",
  "rootChange.contentHeading": "该根目录上有什么",
  "rootChange.contentManaged": "已跟踪的媒体",
  "rootChange.contentCompanions": "附属文件",
  "rootChange.contentUnknown": "无法解释",
  "rootChange.contentSampled": "此处仅列出前若干条。",
  "rootChange.unknownContentHelp":
    "有 {bytes} 的内容不受任何跟踪。它们不会被移动，也不会被删除，因此旧位置会保留。",
  "rootChange.retirementHeading": "此后的旧位置",
  "rootChange.retirementEmptyDirectoriesOnly":
    "只会删除空目录：共 {count} 个。",
  "rootChange.retirementVerificationFirst":
    "在目标副本通过校验之前，源端不会删除任何内容。",
  "rootChange.retirementRetainedHeading": "连同内容一并保留：",
  "rootChange.retirementBlockedHeading": "在下列问题解决之前，旧位置会保留：",
  "rootChange.retirementPermitted": "没有任何因素阻止停用旧位置。",
  "rootChange.verificationStatement":
    "在任何源文件进入回收站之前，会在目标端完整校验 {files} 个文件（{bytes}）。",
  "rootChange.insufficientSpace": "目标位置没有本次所需的 {required} 空间。",
  "rootChange.typedConfirmationPrompt": "输入该短语以确认",
  "rootChange.reason.root_identity_retained":
    "根目录保留其身份，只有路径改变。",
  "rootChange.reason.catalog_only_root_change":
    "没有已跟踪的文件，因此这只是目录记录上的重新归属。",
  "rootChange.reason.title_blocked_for_root_change":
    "该条目暂时无法进入根目录更改。",
  "rootChange.reason.unknown_root_content":
    "根目录上没有任何条目能解释的内容。",
  "rootChange.reason.source_retirement_blocked": "旧位置暂时无法停用。",
  "rootChange.reason.file_outside_title_folder":
    "一个位于其条目文件夹之外的已跟踪文件。",
  "rootChange.reason.hardlinked_source":
    "源文件还有其他硬链接，它们不会随移动一起走。",
  "rootChange.reason.roots_consolidated":
    "该根目录上的每个条目都会移动到目标根目录。",
  "rootChange.reason.default_root_transferred":
    "目标根目录将成为本媒体库的默认根目录。",
  "rootChange.reason.moves_into_unused_folder": "移入一个无人占用的文件夹。",
  "rootChange.reason.merges_with_destination_title":
    "与共享同一身份的目标条目合并。",
  "rootChange.reason.folder_name_uniqued":
    "目标端的文件夹名已被占用，因此此文件夹会改名。",
  "rootChange.reason.catalog_only_consolidation":
    "没有已跟踪的文件，因此这只是目录记录上的重新归属。",
  "rootChange.reason.destination_folder_exists": "目标文件夹已存在。",
  "rootChange.retirementBlocker.blocked_titles": "有些条目无法进入本次操作。",
  "rootChange.retirementBlocker.unexplained_source_content":
    "源端有无法解释的内容。",
  "rootChange.refusal.root_change_path_not_absolute": "请填写绝对路径。",
  "rootChange.refusal.root_change_paths_overlap":
    "新路径位于旧路径之内，或者反过来。",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "该根目录是符号链接。请先将其指向真实目录。",
  "rootChange.refusal.root_change_source_root_unavailable":
    "该根目录当前不可读，因此无法规划其内容。",
  "rootChange.refusal.root_change_destination_not_empty":
    "新路径中已有内容。请选择一个空目录或新目录。",
  "rootChange.refusal.root_change_destination_parent_missing":
    "新路径的上级目录不存在。",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "该路径已被配置为另一个媒体库的根目录。",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "该路径与自定义回收站重叠：它既不能包含回收站，也不能位于回收站之内。",
  "rootChange.refusal.root_holds_unreadable_titles":
    "这些根目录之一中有作品的媒体类型无法被此版本的 Scryer 读取，因此无法更改根目录。",
  "rootChange.refusal.root_change_mode_not_supported":
    "更改根目录总是移动文件；此处不提供“文件已就位”。",
  "rootChange.refusal.root_consolidation_path_not_absolute": "请填写绝对路径。",
  "rootChange.refusal.root_consolidation_same_root": "根目录不能并入其自身。",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "这两个根目录中的一个位于另一个之内。",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "该根目录是符号链接。请先将其指向真实目录。",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "该根目录当前不可读，因此无法规划其内容。",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "目标根目录当前不可读，因此无法针对其已有内容进行规划。",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    "合并总是移动文件；此处不提供“文件已就位”。",
  "indexerSearch.queryPlaceholder": "在所有索引器中搜索发布…",
  "indexerSearch.scope.indexers": "索引器",
  "indexerSearch.scope.indexersAll": "全部（{{count}}）",
  "indexerSearch.scope.indexersSome": "已选 {{count}} 个",
  "indexerSearch.scope.indexersAllOption": "所有索引器",
  "indexerSearch.scope.categories": "分类",
  "indexerSearch.advanced": "高级",
  "indexerSearch.advanced.minSize": "最小体积",
  "indexerSearch.advanced.maxSize": "最大体积",
  "indexerSearch.advanced.minSeeders": "最少做种数",
  "indexerSearch.advanced.maxAge": "最长时间",
  "indexerSearch.advanced.limit": "结果上限",
  "indexerSearch.page.next": "下一页",
  "indexerSearch.page.localSort":
    "排序与筛选只套用于此页。每个新页面都依服务器的最新优先顺序。",
  "indexerSearch.page.pending": "部分索引器仍在搜索。继续以检查更多结果。",
  "indexerSearch.error.capacity":
    "搜索缓存已满。请在其他搜索完成后开始新的搜索。",
  "indexerSearch.error.cursor": "某个索引器重复了其分页游标，无法继续此搜索。",
  "indexerSearch.error.offset": "此搜索接续无效。请重新开始搜索。",
  "indexerSearch.error.cancelled": "此搜索已取消。",
  "indexerSearch.error.expired": "此页面已过期。请重新开始搜索。",
  "indexerSearch.error.limited": "所有选择的索引器都在冷却中。请稍后再试。",
  "indexerSearch.error.unavailable": "没有选择的索引器能回应此搜索。",
  "indexerSearch.unit.gib": "GiB",
  "indexerSearch.unit.days": "天",
  "indexerSearch.unit.perIndexer": "每个索引器",
  "indexerSearch.saveSearch": "已保存",
  "indexerSearch.saveCurrentSearch": "保存当前搜索",
  "indexerSearch.savedSearchesEmpty": "尚无保存的搜索。",
  "indexerSearch.health.releases": "{{count}} 个发布",
  "indexerSearch.health.indexers": "索引器 {{answered}}/{{total}}",
  "indexerSearch.health.elapsed": "{{seconds}} 秒",
  "indexerSearch.health.stillSearching":
    "{{total}} 个中有 {{count}} 个仍在搜索",
  "indexerSearch.health.failed": "失败",
  "indexerSearch.health.coolingDown": "冷却中",
  "indexerSearch.health.partial": "{{count}} · 部分",
  "indexerSearch.health.skipped": "跳过",
  "indexerSearch.skipReason.indexerDisabled": "索引器已禁用",
  "indexerSearch.skipReason.temporarilyDisabled": "暂时禁用",
  "indexerSearch.skipReason.temporarilyDisabledUntil": "暂时禁用至 {{time}}",
  "indexerSearch.skipReason.backedOff": "因近期失败而暂停",
  "indexerSearch.skipReason.backedOffUntil": "暂停至 {{time}}",
  "indexerSearch.skipReason.noTextSearch": "不支持文本搜索",
  "indexerSearch.skipReason.queryBudget": "已超出查询配额",
  "indexerSearch.skipReason.queryBudgetUntil": "已超出查询配额，至 {{time}}",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "已超出查询配额，{{seconds}} 秒后可再次查询",
  "indexerSearch.queryBudget.partlySearched":
    "只搜索了部分：查询配额停止了其余请求。已送出请求的结果会保留。",
  "indexerSearch.caps.fresh": "功能来自缓存快照",
  "indexerSearch.caps.managed": "功能来自受管理的索引器",
  "indexerSearch.caps.refreshed": "已刷新功能",
  "indexerSearch.caps.stale": "使用先前的功能",
  "indexerSearch.caps.permissive": "功能不明；尝试要求的搜索",
  "indexerSearch.caps.provider": "由提供方宣告的功能",
  "indexerSearch.caps.unknown": "无法取得功能来源",
  "indexerSearch.caps.refreshFailed": "功能刷新失败",
  "indexerSearch.caps.refreshDeferred": "功能刷新已延后",
  "indexerSearch.caps.refreshUnavailable": "无法刷新功能",
  "indexerSearch.caps.retryAfter": "提供方重试延迟：{{seconds}} 秒",
  "indexerSearch.health.retryFailed": "重试失败项",
  "indexerSearch.refine.title": "筛选",
  "indexerSearch.refine.reset": "重置",
  "indexerSearch.facet.protocol": "协议",
  "indexerSearch.facet.resolution": "分辨率",
  "indexerSearch.facet.source": "来源",
  "indexerSearch.facet.videoCodec": "视频编码",
  "indexerSearch.facet.audioCodec": "音频编码",
  "indexerSearch.facet.audioChannels": "音频声道",
  "indexerSearch.facet.audio": "音频与 HDR",
  "indexerSearch.facet.flags": "标记",
  "indexerSearch.facet.indexer": "索引器",
  "indexerSearch.facet.size": "体积",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.uploadFactor": "{{factor}}× 上传",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "显示 {{count}} 个",
  "indexerSearch.sort.label": "排序",
  "indexerSearch.column.release": "发布",
  "indexerSearch.column.indexer": "索引器",
  "indexerSearch.column.size": "体积",
  "indexerSearch.column.age": "时间",
  "indexerSearch.column.peers": "对端",
  "indexerSearch.row.select": "选择发布",
  "indexerSearch.row.grab": "抓取",
  "indexerSearch.row.download": "下载文件",
  "indexerSearch.download.unavailable": "该发布为磁力链接，没有可下载的文件",
  "indexerSearch.row.expand": "显示详情",
  "indexerSearch.row.collapse": "隐藏详情",
  "indexerSearch.row.grabs": "抓取 {{count}} 次",
  "indexerSearch.row.swarm":
    "{{seeders}} 个做种者 · {{leechers}} 个下载者 · {{peers}} 个节点",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "发布详情",
  "indexerSearch.detail.publishDate": "发布时间",
  "indexerSearch.detail.releaseGroup": "发布组",
  "indexerSearch.detail.openOnIndexer": "在索引器中打开",
  "indexerSearch.detail.notAvailable": "未提供",
  "indexerSearch.detail.leechers": "下载者",
  "indexerSearch.detail.volumeFactors": "下载 / 上传系数",
  "indexerSearch.detail.minimumSeedRatio": "最低做种比率",
  "indexerSearch.detail.minimumSeedTime": "最短做种时间",
  "indexerSearch.age.hours": "{{count}} 小时",
  "indexerSearch.age.days": "{{count}} 天",
  "indexerSearch.age.months": "{{count}} 个月",
  "indexerSearch.age.years": "{{count}} 年",
  "indexerSearch.footer.selected": "已选 {{count}} 个",
  "indexerSearch.footer.grabSelected": "抓取所选",
  "indexerSearch.footer.downloadSelected": "下载 {{count}} 个",
  "indexerSearch.empty.prompt": "输入关键词以搜索索引器。",
  "indexerSearch.empty.searching": "正在搜索索引器…",
  "indexerSearch.empty.noResults": "没有匹配的发布。",
  "grabDialog.title.one": "抓取发布",
  "grabDialog.title.many": "抓取 {{count}} 个发布",
  "grabDialog.summary.mix": "混合",
  "grabDialog.summary.mixed": "已选择 {{count}} 个发布",
  "grabDialog.assign.label": "分配到标题",
  "grabDialog.assign.placeholder": "搜索媒体库标题…",
  "grabDialog.assign.count": "{{total}} 个标题中的 {{shown}} 个",
  "grabDialog.assign.loading": "正在搜索标题…",
  "grabDialog.assign.empty": "没有匹配的媒体库标题。",
  "grabDialog.gap.missing": "缺少 {{count}} 集",
  "grabDialog.gap.complete": "已完整",
  "grabDialog.gap.wanted": "待获取",
  "grabDialog.season": "季",
  "grabDialog.episode": "集",
  "grabDialog.episodic.help": "两项都留空，Scryer 会从发布名称中读取季和集。",
  "grabDialog.episodic.incomplete": "请同时填写季和集，或者两项都留空。",
  "grabDialog.assign.suggested": "建议作品",
  "grabDialog.routing.loading": "正在解析下载客户端…",
  "grabDialog.routing.single": "1 个发布版本",
  "grabDialog.routing.group": "{{count}} 个发布版本",
  "grabDialog.category": "分类",
  "grabDialog.category.default": "客户端默认",
  "grabDialog.footer.partial": "已提交 {{count}} 个",
  "grabDialog.cta.grab": "抓取",
  "grabDialog.client": "下载客户端",
  "grabDialog.client.placeholder": "选择下载客户端",
  "grabDialog.client.none": "没有启用任何下载客户端。",
  "grabDialog.option.replace": "用此发布替换现有文件",
  "grabDialog.option.acknowledge": "我了解此发布被 {{codes}} 拒绝",
  "grabDialog.conflict": "{{name}} 已有正在进行的下载。",
  "grabDialog.status.unlinked": "已将 {{name}} 发送到 {{client}}",
  "grabDialog.status.failed": "{{name}}：{{reason}}",
  "grabDialog.error.expired": "该发布已不在进行中的搜索里，请重新搜索。",
  "grabDialog.error.additionalScope":
    "{{name}} 包含不止一集，因此不能作为附加文件加入队列。只有电影或单集可以。",
  "settings.requestRules": "请求规则",
  "settings.noRequestRulesFound": "暂无请求规则。",
  "settings.requestRulesDefault":
    "没有启用任何规则时，拥有自动批准权限的成员所提出的请求会被批准，其他请求则等待审查。",
  "settings.requestRuleEnabledUpdated": "已更新 {{name}}。",
  "settings.requestRuleRequesterFieldsHint":
    "此规则会读取请求者字段，需要“管理权限”才能保存。",
  "settings.requestRuleLibraries": "库",
  "settings.requestRuleLibrariesAll": "所有库",
  "settings.requestRuleLibrariesHelp":
    "全部不勾选，则此规则适用于所有库中的请求。",
  "settings.requestRuleCopy": "复制规则",
  "settings.requestRuleCreate": "创建规则",
  "settings.requestRuleUpdate": "更新规则",
  "settings.requestRuleCreateNew": "新建请求规则",
  "settings.requestRuleCreated": "请求规则已创建。在您启用之前它保持禁用状态。",
  "settings.requestRuleUpdated": "请求规则已更新。",
  "settings.requestRuleDeleted": "已删除请求规则 {{name}}。",
  "settings.requestRuleDeleting": "删除请求规则 {{name}}？它记录的决策会保留。",
  "settings.requestRuleValidationRequired": "请求规则需要名称和匹配器。",
  "settings.requestRuleConfirmDiscardTitle": "放弃未保存的更改？",
  "settings.requestRuleConfirmDiscardDescription":
    "编辑器中的匹配器尚未保存，继续将会替换它。",
  "settings.requestPreviewTitle": "用一个请求试运行此规则",
  "settings.requestPreviewSubtitle":
    "针对您描述的请求运行一个匹配器。不会提交任何内容，也不会留下记录。",
  "settings.requestPreviewRuleSelect": "规则",
  "settings.requestPreviewRuleSelectPlaceholder": "选择规则",
  "settings.requestPreviewUser": "请求者",
  "settings.requestPreviewUserPlaceholder": "选择账户",
  "settings.requestPreviewLibrary": "库",
  "settings.requestPreviewLibraryPlaceholder": "选择库",
  "settings.requestPreviewProfile": "质量配置",
  "settings.requestPreviewProfilePlaceholder": "选择配置",
  "settings.requestPreviewMonitor": "监控",
  "settings.requestPreviewLease": "保留时长",
  "settings.requestPreviewLeaseDays": "天数",
  "settings.requestPreviewMedia": "媒体",
  "settings.requestPreviewMediaPlaceholder": "搜索标题",
  "settings.requestPreviewMediaSelected": "正在使用 {{title}}。",
  "settings.requestPreviewRun": "运行预览",
  "settings.requestPreviewRunning": "正在运行…",
  "settings.requestPreviewMetadataPartial": "元数据不完整",
  "settings.requestPreviewShowInput": "显示匹配器看到的输入",
  "settings.requestPreviewHideInput": "隐藏输入",
  "settings.requestPreviewInputUnavailable": "无法回读输入文档。",
  "settings.requestPreviewUndefinedTags":
    "在套用之前请先在“设置 › 标签”中定义这些标签。",
  "settings.requestDecisionsTitle": "近期决策",
  "settings.requestNavRules": "规则",
  "settings.requestNavTry": "试运行请求",
  "settings.requestNavDecisions": "决策",
  "settings.requestDecisionsOutcomeFilter": "结果",
  "settings.requestDecisionsOutcomeAll": "任意结果",
  "settings.requestDecisionsColTime": "评估时间",
  "settings.requestDecisionsColOutcome": "结果",
  "settings.requestDecisionsColVotes": "投票",
  "settings.requestDecisionsColReasons": "原因",
  "settings.requestDecisionsEmpty": "尚未记录任何决策。",
  "settings.requestDecisionsPolicySaid": "规则的判断是 {{outcome}}。",
  "settings.requestDecisionNoVotes": "没有规则投票。",
  "settings.requestDecisionOtherRules": "已评估的其他规则：{{count}}",
  "settings.requestDecisionHeld": "已暂缓",
  "settings.requestTemplateGallery": "初学者规则",
  "settings.requestTemplateGalleryTagNote":
    "发出标签的模板需要在“设置 › 标签”中定义该标签；决策请求时会舍弃未定义的标签。",
  "settings.requestTemplateApply": "加载至编辑器",
  "settings.requestTemplatePersonTargetedBadge": "指定特定人员",
  "settings.requestTemplateNamedRequestersTitle":
    "指定请求者，阖家观赏分级媒体",
  "settings.requestTemplateNamedRequestersDescription":
    "当分级为阖家观赏级时，批准来自三位指定人员的请求，并为其中最适合家庭观赏的作品加上标签。这些姓名为预留位置：保存前请使用账号挑选器进行替换。",
  "settings.requestTemplateShortLeaseTitle": "来自单一用户的短期租约",
  "settings.requestTemplateShortLeaseDescription":
    "当一位指定人员要求保留媒体两周或更短时间时，批准其请求。要求永久保留的请求不包含天数，因此不会在此批准。",
  "settings.requestTemplateLowResolutionTitle": "低分辨率请求",
  "settings.requestTemplateLowResolutionDescription":
    "当一位指定人员所选的质量配置文件最高仅达 720p 或更低时，批准其请求。",
  "settings.requestTemplateDenyAdultTitle": "拒绝成人内容",
  "settings.requestTemplateDenyAdultDescription":
    "拒绝中继数据标记为成人内容的任何媒体请求，并记录原因。未指定任何人，因此适用于每位请求者。",
  "settings.requestTemplateMonthlyQuotaTitle": "每月批准配额",
  "settings.requestTemplateMonthlyQuotaDescription":
    "一旦请求者在过去三十天内已有五次获准，即将请求送交人员审核。此规则从不直接拒绝；它要求人员介入检视。",
  "settings.requestTemplateHoldApprovalListsTitle":
    "保留采用批准政策成员的列表请求",
  "settings.requestTemplateHoldApprovalListsDescription":
    "当列表拥有者采用“批准”列表政策时，将列表请求送交审查。手动请求不受影响。",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "拒绝高于 1080p 的个人列表请求",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "当成员个人列表请求的质量配置文件高于 1080p 时拒绝该请求。公开列表与手动请求不受影响。",
  "settings.refReqTitle": "请求输入参考",
  "settings.refReqIntro":
    "请求规则读取一份说明该请求、发起请求者、目标媒体库以及 Scryer 对该媒体了解程度的文件。事实是纯值。Scryer 无法观察到的事实会直接缺失，而读取缺失事实的规则会将请求暂缓交由人员处理而非随意猜测 — 您永远不必自行撰写该防护代码。",
  "settings.refReqOutputTitle": "请求规则所定义的内容",
  "settings.refReqOutputIntro":
    "规则必须定义一个投票、一个调整批准内容的数值，或 add_tags；三者皆未定义的规则会在保存时被拒绝。带值的项目以 := 指派纯字面值。",
  "settings.refReqOutputApprove":
    "approve — 该请求可以在无人员审核的情况下获准。",
  "settings.refReqOutputDeny":
    "deny — 该请求被拒绝。跨规则而言，拒绝票优先于任何其他票；在同一条规则内，manual 优先于 deny。",
  "settings.refReqOutputManual":
    "manual — 除非其他规则拒绝，否则该请求会转交由人员处理。发生错误或被暂缓的规则视为 manual。",
  "settings.refReqOutputTags":
    'add_tags := ["…"] — 作品的标签，仅在获准时套用。',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "配置文件名称" — 以此质量配置文件批准，取代请求的配置文件。',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 — 以此保留期批准。0 表示永久保留；否则为 1 至 3650 天。",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" — 以此监控方式批准：电影用 MONITORED 或 UNMONITORED；剧集与动画用 FUTURE_EPISODES、MISSING_AND_FUTURE_EPISODES、ALL_EPISODES 或 NONE。',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] — 批准时只监控这些季，适用于剧集与动画。会取代所要求的监控方式，不能与 set_monitor 同时使用。",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] 与 set_preferred_audio_languages := ["jpn", "eng"] — 取代请求的音讯语言列表。',
  "settings.refReqOutputNotify": 'notify := "…" — 发送此通知。',
  "settings.refReqOutputShapingOutcome":
    "自动批准的请求会取得这些数值。保留审核的请求会将其作为建议显示给审核者，被拒绝的请求只会在追踪纪录中列出。两条规则为同一项目设置不同数值时，请求会保留审核。",
  "settings.refReqOutputNoSchedule":
    "请求规则没有计划：每个请求与请求者的预检都会执行。",
  "settings.refReqOutputReasons": 'reasons 包含 "…" — 显示给请求者的稳定代码。',
  "settings.refReqOutputNoPackage":
    "请勿撰写 package 或 import 行。Scryer 会产生这两者，并在将比对器交给此编辑器时将其去除。",
  "search.keepFor": "保留时长",
  "search.keepForForever": "永久",
  "search.keepForDays": "{{count}} 天",
  "search.keepForCustom": "指定天数…",
  "search.keepForCustomLabel": "保留天数",
  "search.keepForHelp":
    "Scryer 为您保留此媒体的时长。到期后生命周期规则可能会将其删除；永久保留不会到期。",
  "requests.preflightAutoApprove": "这将被自动批准",
  "requests.preflightManualReview": "这需要人工审核",
  "requests.preflightDeny": "这将被拒绝：{{reasons}}",
  "requests.preflightTags": "将标记为 {{tags}}。",
  "requests.shapingTitle": "批准时会变更为",
  "requests.shapingSetBy": "由 {{rule}} 设置",
  "requests.shapingConflict": "{{head}}：规则设置了不同数值，由人工决定",
  "requests.shapingSuggested": "由规则 {{rule}} 建议",
  "requests.shapingLeaseDays": "{{count}} 天",
  "requests.shapingSeasons": "第 {{seasons}} 季",
  "requests.fallbackShapingConflict":
    "规则为同一项目设置了不同数值，因此由人工决定。",
  "requests.fallbackShapingInvalid":
    "规则原本会批准，但其设置的数值无法套用到此请求，因此由人工决定。",
  "requests.fallbackReportConflict":
    "报告规则对此报告意见不一，因此交由人员决定。",
  "settings.refReqSectionReport":
    "— 由报告规则决定的不良文件报告；媒体请求时为 absent",
  "settings.refReqReportReason":
    "corrupted、wrong_content、wrong_language、audio_out_of_sync、poor_quality 或 other",
  "settings.refReqReportRemediation":
    "报告者的要求：mark_bad 或 recycle_and_search",
  "settings.refReqReportProvenance":
    "文件来自已知抓取时为 grabbed，否则为 unknown",
  "settings.refReqReportHasDetails": "报告者是否描述了问题",
  "settings.refReqReportTitleId": "被报告文件的作品",
  "settings.refReqReportMediaFileId": "被报告的文件；不会公开路径",
  "settings.refReqReportAffectedEpisodeIds": "被报告文件所包含的集数",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "被报告文件所服务的剧集与电影链接",
  "settings.refReqSectionReportFacts": "— Scryer 对报告者与媒体所知的信息",
  "settings.refReqSectionReportObservations": "— 每项报告事实是否已知",
  "settings.refReqReportFactsReporterRequestedMedia":
    "当报告者的一个已批准请求创建了此作品并涵盖被报告的媒体时为 true",
  "settings.refReqReportFactsReporterRequestedMediaValue": "已知时该事实的值",
  "settings.requestPreviewReportReview": "提交此范例报告会将其留待审查。",
  "settings.requestPreviewReportReject": "提交此范例报告会将其拒绝。",
  "settings.requestPreviewReportMarkBad":
    "提交此范例报告会将文件标记为不良。要求的删除与搜索仍需等待管理员。",
  "requests.preflightReason": "原因：{{reason}}",
  "requests.preflightMetadataPartial":
    "Scryer 无法读取此作品的完整中继数据，因此将由人工决定。",
  "requests.leaseForever": "永久保留",
  "requests.leaseRequested": "请求保留 {{count}} 天",
  "requests.leaseDormant": "首次导入起 {{count}} 天",
  "requests.leaseActive": "保留至 {{date}}",
  "requests.leaseExpired": "保留期已过期",
  "requests.leaseReleased": "保留已释放",
  "requests.decisionTitle": "决策依据",
  "requests.decisionPolicySaid":
    "规则结果为 {{outcome}}；由其他条件做出了请求决策。",
  "requests.decisionVotes": "规则投票",
  "requests.decisionNothingToShow": "没有规则对此请求提出意见。",
  "requests.decisionOutcomeAutoApprove": "依规则批准",
  "requests.decisionOutcomeManualReview": "送交人工审核",
  "requests.decisionOutcomeDeny": "依规则拒绝",
  "requests.denyReason": "拒绝原因：{{reasons}}",
  "requests.heldReason.titleDetails": "作品详情不可用",
  "requests.heldReason.notCollected": "尚未收集此作品的信息",
  "requests.heldReason.libraryRecords": "媒体库记录不可用",
  "requests.heldReason.watchlist": "待看清单不是最新",
  "requests.heldReason.lists": "列表不可用",
  "requests.heldReason.storage": "可用空间未知",
  "requests.policyTagsLabel": "将被标记为",
  "requests.voteApprove": "批准",
  "requests.voteDeny": "拒绝",
  "requests.voteManual": "审核",
  "requests.voteAbstain": "无意见",
  "requests.voteNone": "未投票",
  "requests.voteFailed": "执行失败",
  "requests.fallbackRuleManual": "某条规则要求由人工审核此请求。",
  "requests.fallbackHeld": "某条规则无法判定，因其依赖的某些信息未知。",
  "requests.fallbackError": "某条规则执行失败，因此请求转交人工审核。",
  "requests.fallbackErrorRules": "{{rules}} 执行失败，因此请求交由人员处理。",
  "requests.fallbackNoRuleMatched": "没有规则符合此请求。",
  "requests.fallbackLibraryPermission": "由请求者的“自动批准请求”权限批准。",
  "requests.approvedLease": "保留时间",
  "requests.approvedLeaseKeepForever": "依请求永久保留",
  "requests.approvedLeaseKeepRequested": "依请求保留 {{count}} 天",
  "requests.approvedAudioLanguages": "音讯语言",
  "requests.approvedTags": "标签",
  "requests.approvedTagsHelp":
    "批准时套用于作品。已预先填入规则输出的标签；您可在“设置 > 标签”中添加或移除管理员定义的任何标签。",
  "requests.approvedTagsNone": "不会套用任何标签。",
  "requests.claimsShow": "保留权",
  "requests.claimsHide": "隐藏保留权",
  "requests.claimsEmpty": "没有任何项目持有此作品。",
  "requests.claimExpiresAt": "持有至 {{date}}",
  "requests.claimDurationDays": "自首次导入起 {{count}} 天",
  "requests.claimReleasedReason": "释放原因：{{reason}}",
  "requests.claimStateDormant": "等待导入",
  "requests.claimStateActive": "持有中",
  "requests.claimStateExpired": "已过期",
  "requests.claimStateReleased": "已释放",
  "requests.claimStateConverted": "已取代",
  "requests.claimExtend": "延长",
  "requests.claimExtendTitle": "延长此持有期",
  "requests.claimExtendUntil": "持有至",
  "requests.claimMakePermanent": "永久保留",
  "requests.claimRelease": "释放",
  "requests.claimReleaseTitle": "释放此持有",
  "requests.claimReleaseReason": "原因",
  "requests.claimReleaseReasonPlaceholder": "解除此持有的原因",
  "requests.claimReleaseReasonHelp": "原因为必填；将记录于持有项目中。",
  "status.requestApprovedClaimFailed":
    "已批准 {{name}}，但没有任何项目持有它：{{error}}",
  "status.claimExtended": "已延长持有期。",
  "status.claimMadePermanent": "此作品现已永久保留。",
  "status.claimReleased": "已释放持有。",
  "settings.refReqSectionInput": "— 正在决策的请求",
  "settings.refReqInputSchemaVersion": "此文件结构的版本；仅在添加字段时变更",
  "settings.refReqInputEvaluationTime": "评估请求时的 RFC3339 时间戳记",
  "settings.refReqSectionNow": "— 评估时的时钟，适用于依赖请求送达时间的规则",
  "settings.refReqNowWeekday": "UTC 星期几，小写英文（monday … sunday）",
  "settings.refReqNowHourUtc": "UTC 一天中的小时，0 至 23",
  "settings.refReqSectionRequester":
    "— 发起请求的人。读取这些内容的比对器需要权限管理授权才能保存",
  "settings.refReqRequesterUserId": "发起请求的账号标识符",
  "settings.refReqRequesterUsername": "发起请求的账号用户名",
  "settings.refReqRequesterAccountKind":
    "账号的创建方式：local，或 external_auto_provisioned（首次通过身分提供方登录时创建的账号）",
  "settings.refReqRequesterAppPermissions": "该账号所拥有的全应用程序权限",
  "settings.refReqRequesterLibraryPermissions":
    "该账号在被请求媒体库上所拥有的权限",
  "settings.refReqRequesterLinkedProviders":
    "该账号已关联的媒体服务器与身分识别提供方",
  "settings.refReqRequesterCreatedAt":
    "账号创建时间；在 Scryer 开始记录之前创建的账号则缺失",
  "settings.refReqRequesterLastLoginAt":
    "账号最后一次登录的时间；若 Scryer 没有登录纪录则缺失",
  "settings.refReqRequesterAccountAgeDays":
    "账号创建至今的完整天数；若创建时间缺失则缺失",
  "settings.refReqSectionLibrary": "— 请求所针对的媒体库",
  "settings.refReqLibraryId": "媒体库标识符",
  "settings.refReqLibraryName": "媒体库名称",
  "settings.refReqLibraryFacet":
    "媒体库收录的媒体类型（movie 电影、series 剧集或 anime 动漫）",
  "settings.refReqLibraryIsDefault":
    "此媒体库为其所属类型的默认媒体库时为 true",
  "settings.refReqSectionRequest": "— 请求的内容",
  "settings.refReqRequestOrigin": "请求来源（例如搜索对话方块）",
  "settings.refReqRequestTitle": "请求时读取的作品标题",
  "settings.refReqRequestYear": "发布年份（若提供方已知）",
  "settings.refReqRequestExternalIds":
    "提供方标识符；请参阅下方的 input.request.external_ids",
  "settings.refReqRequestQualityProfileId": "请求者选择的质量配置文件标识符",
  "settings.refReqRequestQualityProfileName": "该配置文件的名称",
  "settings.refReqRequestMonitorType":
    "请求者要求的监控类型，小写且移除空格、连字号与底线（例如 allepisodes）",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "进阶监控选择所指定的季度数",
  "settings.refReqRequestMonitorSelectionSeasons":
    "进阶监看选择所列的季数，由小到大；没有选择时为 null",
  "settings.refReqRequestLeaseForever": "请求者要求永久保留媒体时为 true",
  "settings.refReqRequestLeaseDays":
    "请求者要求保留的天数；若要求永久保留则为 null",
  "settings.refReqRequestRequiredAudioLanguages":
    "请求者要求作品必须具备的音讯语言。null 表示交由媒体库决定；空列表表示不设要求",
  "settings.refReqRequestPreferredAudioLanguages":
    "请求者偏好的音讯语言（依顺序）。null 表示交由媒体库决定",
  "settings.refReqRequestList":
    "提交此请求的列表；见下方 input.request.list。手动请求时不存在",
  "settings.refReqSectionExternalIds":
    "— input.request.external_ids 上的提供方标识符",
  "settings.refReqSectionRequestList":
    "— 列表请求背后的列表，位于 input.request.list。手动请求及无法读取列表时不存在",
  "settings.refReqRequestListSubscriptionId": "列表的标识符",
  "settings.refReqRequestListName": "列表名称；个人列表从不命名，因此不存在",
  "settings.refReqRequestListScope": "public 或 personal",
  "settings.refReqRequestListMode":
    "列表如何处理其项目：add、hold、request 或 discover",
  "settings.refReqRequestListProvider": "列表提供方",
  "settings.refReqRequestListOwnerIsRequester": "列表拥有者就是请求者时为真",
  "settings.refReqRequestListOwnerListPolicy":
    "拥有者的列表政策：auto、approval 或 none；未保存时为 approval",
  "settings.refReqRequestListRank": "项目在列表上的排名；列表未排名时不存在",
  "settings.refReqRequestListIsWatchlist":
    "当列表是拥有者在已链接账号上的稍后观看列表时为 true",
  "settings.refReqRequestListSourceType":
    "提供方端的列表类型，小写（例如 watchlist、plantowatch 或 list）",
  "settings.refReqExternalIdsTmdb": "TMDB 标识符（若提供方有提供）",
  "settings.refReqExternalIdsImdb": "IMDb 标识符（若提供方有提供）",
  "settings.refReqExternalIdsTvdb": "TVDB 标识符（若提供方有提供）",
  "settings.refReqSectionFacts":
    "— Scryer 对媒体及此请求者历史记录的了解。Scryer 无法观察到的事实将会缺失，读取缺失的事实会将请求暂缓交由人员处理",
  "settings.refReqFactsAgeRating": "分级所隐含的最低年龄",
  "settings.refReqFactsCertifications":
    "中继数据所携带的每一项分级认证；请参阅下方的 input.facts.certifications[]",
  "settings.refReqFactsCertificationLabel":
    "美国分级标签（例如 G、PG、PG-13、R）",
  "settings.refReqFactsCertificationRank":
    "该标签的数值表示（数值越低越宽松），便于规则进行大小比较而非逐一列举标签",
  "settings.refReqFactsCommonsenseRecommended":
    "Common Sense Media 是否推荐该作品适合其年龄层",
  "settings.refReqFactsGenres": "作品的类型名称",
  "settings.refReqFactsCanonicalTagKeys": "Scryer 为该作品定义的规范标签键",
  "settings.refReqFactsThemes": "作品的主题名称",
  "settings.refReqFactsIsAdult": "中继数据是否将该作品标记为成人内容",
  "settings.refReqFactsRating": "综合中继数据评分",
  "settings.refReqFactsRatingsBySource": "依给予评分的来源为索引键的相同评分",
  "settings.refReqFactsTmdbVoteAverage": "TMDB 平均评分",
  "settings.refReqFactsTmdbVoteCount": "构成该平均评分的总票数",
  "settings.refReqFactsPopularity": "提供方热门度分数",
  "settings.refReqFactsRuntimeMinutes": "以分钟为单位的播放长度",
  "settings.refReqFactsOriginalLanguage": "原始语言代码",
  "settings.refReqFactsCountry": "出品国家/地区",
  "settings.refReqFactsNetwork": "播出此作品的电视网/串流网络",
  "settings.refReqFactsStudio": "制作此作品的片厂/工作室",
  "settings.refReqFactsContentStatus":
    "提供方的内容状态（例如 Continuing 播出中、Ended 已完结）",
  "settings.refReqFactsReleaseDate": "电影的上映日期",
  "settings.refReqFactsFirstAired": "剧集首播日期",
  "settings.refReqFactsReleaseAgeDays": "发布或首播至今的天数",
  "settings.refReqFactsAwardCount": "中继数据记录的得奖数量",
  "settings.refReqFactsQualityProfileTiers":
    "请求者所选质量配置文件中的层级名称",
  "settings.refReqFactsQualityProfileMaxResolution":
    "该配置文件允许的最高垂直分辨率（像素）",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "该配置文件在首次抓取后是否持续升级",
  "settings.refReqFactsExistsInLibraryIds": "已收录此作品的媒体库",
  "settings.refReqFactsPreviousRequestCount": "此前任何人请求此作品的次数",
  "settings.refReqFactsPreviouslyDenied": "先前的请求中是否有一次被拒绝",
  "settings.refReqFactsPreviouslyApproved": "先前的请求中是否有一次获准",
  "settings.refReqFactsPendingRequestCount": "此请求者仍处于等待状态的请求数量",
  "settings.refReqFactsApprovedLast30d": "此请求者在过去三十天内获准的请求数量",
  "settings.refReqFactsDeniedLast30d": "过去三十天内被拒绝的数量",
  "settings.refReqFactsTotalApproved": "此请求者历史上累计获准的请求总数",
  "settings.refReqFactsActiveLeaseCount": "此请求者当前持有租约的作品数量",
  "settings.refReqFactsDaysSinceLastRequest":
    "距离此请求者上次发起任何请求的天数",
  "settings.refReqFactsLibraryTitleCount": "目标媒体库包含的作品数量",
  "settings.refReqFactsSeasonCount": "剧集的季数，适用于剧集",
  "settings.refReqFactsEpisodeCount": "剧集的一般集数，适用于剧集",
  "settings.refReqFactsAiredEpisodeCount": "截至评估当天已播出的集数",
  "settings.refReqFactsUnairedEpisodeCount": "尚未播出的集数",
  "settings.refReqFactsNextEpisodeAirDate": "下一集的播出日期",
  "settings.refReqFactsTheatricalReleaseDate": "院在线映日期，适用于电影",
  "settings.refReqFactsDigitalReleaseDate": "数字发布日期，适用于电影",
  "settings.refReqFactsPhysicalReleaseDate": "实体（光碟）发布日期，适用于电影",
  "settings.refReqFactsHomeReleaseAvailable": "电影是否已推出数字版或光碟",
  "settings.refReqFactsDaysUntilRelease": "距离电影首次发布的天数",
  "settings.refReqFactsOtherRequesterCount": "有多少其他成员请求过这部作品",
  "settings.refReqFactsPendingByOtherRequester":
    "其他成员对这部作品的请求是否仍在等待",
  "settings.refReqFactsOnRequesterWatchlist":
    "作品是否在请求者自己的稍后观看列表上",
  "settings.refReqFactsRequesterWatchlistDays":
    "作品在请求者稍后观看列表上的时间",
  "settings.refReqFactsListExcluded": "此作品是否受列表排除规则涵盖",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "此请求者的请求已加入目标媒体库的作品数",
  "settings.refReqFactsStorageRootId": "作品将存放的根文件夹",
  "settings.refReqFactsStorageAvailableBytes": "该根目录的可用空间，以字节计",
  "settings.refReqFactsStorageTotalBytes":
    "该根目录所在文件系统的总大小，以字节计",
  "settings.refReqFactsStorageAvailablePercent": "该根目录的可用空间百分比",
  "settings.refReqSectionCertifications":
    "— input.facts.certifications 中每个分级认证对应一项",
  "settings.refReqCertCountry": "颁发分级认证的国家/地区",
  "settings.refReqCertValue": "分级认证本身（例如 PG-13）",
  "settings.refReqCertSource": "分级认证的来源",
  "settings.refReqSectionObservations":
    "— 作为完整封装的相同事实，适用于需要区分 absent 与 unknown 或读取原因的规则。在此读取事实会使该事实退出自动暂缓：您必须为三值逻辑的结果承担责任。",
  "settings.refReqObsStatus":
    "known、absent 或 unknown。absent 表示来源已回应且无值；unknown 表示 Scryer 无法查明。在读取 value 之前请先测试此项 — unknown 事实绝不会强制转型为 false、0 或空字符串。",
  "settings.refReqObsObservedAt": "观察到该值的时间（若来源有记录时间）",
  "settings.refReqObsReason":
    "稳定的机器代码，说明事实为何为 unknown，或为何 absent 事实没有值",
  "settings.refReqSectionObsCertifications":
    "— input.observations.certifications.value 中每个分级认证对应一项",
  "settings.refReqFactsAgeRatingValue":
    "分级隐含的最低年龄；当中继数据未提供任何分级时为 absent，原因为 no_certification",
  "settings.refReqFactsCertificationsValue":
    "每个分级认证对应一项；请参阅下方的 input.observations.certifications.value[]",
  "settings.refReqFactsCertificationLabelValue":
    "美国分级标签；当中继数据不包含美国分级时为 absent",
  "settings.refReqFactsCertificationRankValue":
    "该标签的数字表示（最低优先）；若该标签非 Scryer 排名的标签则为 absent",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "Common Sense Media 推荐该作品适合其年龄层时为 true",
  "settings.refReqFactsGenresValue":
    "去重后的类型名称；若中继数据未指定任何类型则为空列表",
  "settings.refReqFactsCanonicalTagKeysValue": "去重后的规范标签键",
  "settings.refReqFactsThemesValue": "去重后的主题名称",
  "settings.refReqFactsIsAdultValue": "中继数据将作品标记为成人内容时为 true",
  "settings.refReqFactsRatingValue": "以数值表示的综合评分",
  "settings.refReqFactsRatingsBySourceValue":
    "以来源名称为索引键的对象，每个值代表该来源的评分",
  "settings.refReqFactsTmdbVoteAverageValue": "以数值表示的 TMDB 平均评分",
  "settings.refReqFactsTmdbVoteCountValue": "构成该平均评分的总票数",
  "settings.refReqFactsPopularityValue": "以数值表示的热门度分数",
  "settings.refReqFactsRuntimeMinutesValue": "以整数分钟为单位的播放长度",
  "settings.refReqFactsOriginalLanguageValue": "原始语言代码",
  "settings.refReqFactsCountryValue": "出品国家/地区",
  "settings.refReqFactsNetworkValue": "电视网/串流网络名称",
  "settings.refReqFactsStudioValue": "片厂/工作室名称",
  "settings.refReqFactsContentStatusValue": "提供方的内容状态字符串",
  "settings.refReqFactsReleaseDateValue":
    "来源报告的上映日期，格式为 RFC3339 或 YYYY-MM-DD",
  "settings.refReqFactsFirstAiredValue":
    "来源报告的首播日期，格式为 RFC3339 或 YYYY-MM-DD",
  "settings.refReqFactsReleaseAgeDaysValue": "上映或首播至今的完整天数",
  "settings.refReqFactsAwardCountValue": "记录的得奖数量；若无则确认为零",
  "settings.refReqFactsAwards":
    "作品获得的所有奖项；请参阅下方的 input.facts.awards[]",
  "settings.refReqFactsAwardsValue":
    "每个获得的奖项一笔项目；未获奖时为已知的空列表。请参阅下方的 input.observations.awards.value[]",
  "settings.refReqSectionAwards":
    "— input.facts.awards 中每个获得的奖项一笔项目",
  "settings.refReqSectionObsAwards":
    "— input.observations.awards.value 中每个获得的奖项一笔项目",
  "settings.refReqAwardName": "奖项名称",
  "settings.refReqAwardId": "奖项的 Wikidata ID（例如 Q102427）",
  "settings.refReqAwardYear": "获奖年份（如已知）",
  "settings.refReqAwardRecipient": "得奖者：作品本身，或为该作品获奖的人",
  "settings.refReqAwardRecipientId": "得奖者的 Wikidata ID",
  "settings.refReqAwardGivenTo":
    "作品获奖时为 work，有人为该作品获奖时为 person",
  "settings.refReqFactsQualityProfileTiersValue":
    "所选配置文件中的层级名称，依配置文件顺序排列",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "配置文件允许的最高垂直分辨率（像素）",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "配置文件在首次抓取后是否持续升级时为 true",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "已收录此作品的媒体库标识符；若无则为空列表",
  "settings.refReqFactsPreviousRequestCountValue":
    "所有请求者先前对此作品发起请求的次数",
  "settings.refReqFactsPreviouslyDeniedValue":
    "先前请求中曾有一次被拒绝时为 true",
  "settings.refReqFactsPreviouslyApprovedValue":
    "先前请求中曾有一次获准时为 true",
  "settings.refReqFactsPendingRequestCountValue":
    "此请求者仍在等待决定的请求数量",
  "settings.refReqFactsApprovedLast30dValue":
    "过去三十天内获准的数量（以评估时间计算）",
  "settings.refReqFactsDeniedLast30dValue":
    "过去三十天内被拒绝的数量（以评估时间计算）",
  "settings.refReqFactsTotalApprovedValue": "此请求者累计获准的请求数量",
  "settings.refReqFactsActiveLeaseCountValue":
    "此请求者当前持有租约的作品数量（包含休眠中租约）",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "自请求者前次请求以来的完整天数；若为首次请求则 absent，原因为 no_previous_request",
  "settings.refReqFactsLibraryTitleCountValue": "目标媒体库中的作品数量",
  "settings.refReqFactsSeasonCountValue":
    "季数；电影为 absent，原因为 not_a_series；请求未带剧集结构时为 unknown，原因为 metadata_unavailable",
  "settings.refReqFactsEpisodeCountValue":
    "一般集数；absent 与 unknown 的情况同 season_count",
  "settings.refReqFactsAiredEpisodeCountValue":
    "提出请求时已播出的集数，加上排定在评估当天或之前播出的集数",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count 减去 aired_episode_count，不会小于零",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "评估当天之后第一集的 YYYY-MM-DD；没有排定时为 absent，原因为 no_scheduled_episode",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "YYYY-MM-DD；没有时为 absent，原因为 no_theatrical_release_date，剧集则为 not_a_movie；日期未搜集时为 unknown，原因为 not_yet_collected 或 metadata_unavailable",
  "settings.refReqFactsDigitalReleaseDateValue":
    "YYYY-MM-DD；没有时为 absent，原因为 no_digital_release_date；其余同 theatrical_release_date",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "YYYY-MM-DD；没有时为 absent，原因为 no_physical_release_date；其余同 theatrical_release_date",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "数字或实体日期在评估当天或之前时为 true",
  "settings.refReqFactsDaysUntilReleaseValue":
    "距离最早已知日期的完整天数；已发布时为 absent，原因为 already_released；没有已知日期时原因为 no_release_date",
  "settings.refReqFactsOtherRequesterCountValue":
    "不同的其他请求者人数；Scryer 无法读取请求时为 unknown，原因为 catalog_unavailable",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "其他成员的请求仍在等待决定时为 true；unknown 的情况同 other_requester_count",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "请求者链接且已同步的稍后观看列表包含此作品时为 true；未链接时为 absent，原因为 no_watchlist_linked；列表不可信时为 unknown，原因为 watchlist_not_synced、watchlist_stale 或 list_store_unreadable",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "首次出现在列表上至今的完整天数；不在列表上时为 absent，原因为 not_on_a_watchlist；其余同 on_requester_watchlist",
  "settings.refReqFactsListExcludedValue":
    "适用所有列表或此请求来源列表的排除规则列出此作品时为 true；无法读取时为 unknown，原因为 list_exclusions_unavailable",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "目标媒体库中由此请求者的请求创建的作品数；无法计算时为 unknown，原因为 requester_titles_unavailable",
  "settings.refReqFactsStorageRootIdValue":
    "媒体库默认根目录或第一个根目录的标识符；媒体库没有根目录时为 unknown，原因为 storage_root_unavailable",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Scryer 最近一次量测根目录时的可用字节，最多十分钟前；observed_at 标示时间。无法得知时为 unknown，绝不为零，原因为 storage_not_sampled、storage_sample_stale 或 storage_capacity_unavailable",
  "settings.refReqFactsStorageTotalBytesValue":
    "同一次量测的总字节；unknown 的情况同 storage_available_bytes",
  "settings.refReqFactsStorageAvailablePercentValue":
    "同一次量测的可用字节乘以 100 再除以总字节；unknown 的情况同 storage_available_bytes",
  "settings.titleTags": "标签",
  "settings.titleTagsExisting": "已定义的标签",
  "settings.titleTagsHelp":
    "只有在这里定义的标签才能应用到条目上。重命名标签会同时改写带有该标签的所有条目和延迟配置；删除标签会将它从所有条目上移除。",
  "settings.titleTagsNone": "尚未定义任何标签。",
  "settings.titleTagsLoadError": "无法加载标签。",
  "settings.titleTagLabelLabel": "标签名",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp": "以小写保存并去除多余空格，最多 64 个字符。",
  "settings.titleTagDescriptionLabel": "说明",
  "settings.titleTagDescriptionPlaceholder": "这个标签的用途（可选）",
  "settings.titleTagTitleCount": "条目数",
  "settings.titleTagCreate": "定义标签",
  "settings.titleTagCreateNew": "定义新标签",
  "settings.titleTagEdit": "编辑标签",
  "settings.titleTagSaved": "标签已保存。",
  "settings.titleTagSaveError": "无法保存该标签。",
  "settings.titleTagDeleteError": "无法删除该标签。",
  "settings.titleTagDeleted": "已从 {{count}} 个条目上删除 {{label}}。",
  "settings.titleTagDeleteConfirmTitle": "删除标签",
  "settings.titleTagDeleteConfirm":
    "{{label}} 位于 {{count}} 个条目上。删除后会从这些条目以及以它筛选的延迟配置中移除。引用它的规则将不再匹配。",
  "settings.titleTagLabelRequired": "请输入标签名。",
  "settings.titleTagLabelReserved":
    "标签名不能以 scryer: 开头，该前缀保留给 Scryer 自行写入的设置。",
  "settings.titleTagLabelTooLong": "标签名最多 64 个字符。",
  "settings.titleTagLabelInvalid": "标签名不能包含控制字符。",
  "settings.titleTagRenameSummary":
    "已重命名为 {{label}}。改写了 {{titles}} 个条目、{{seriesMovies}} 部剧集电影和 {{delayProfiles}} 个延迟配置。",
  "settings.titleTagRenameWarning":
    "规则源永远不会被改写，因此仍有 {{count}} 处规则引用旧标签 {{label}}，它们将不再匹配：{{references}}。",
  "settings.titleTagReferenceLifecycleRuleSets": "{{count}} 个生命周期规则集",
  "settings.titleTagReferenceReleaseRuleSets": "{{count}} 个发布规则集",
  "settings.titleTagReferenceManagedTagFilters": "{{count}} 个托管标签过滤器",
  "settings.titleTagReferenceRequestRuleSets": "{{count}} 个请求规则集",
  "title.tagsLabel": "标签",
  "title.tagsNone": "无标签",
  "title.tagsAdd": "添加标签…",
  "title.tagsRemove": "移除 {{label}}",
  "title.tagsEmptyRegistry":
    "尚未定义任何标签。管理员可在“设置 > 标签”中定义。",
  "title.bulkAddTags": "添加标签",
  "title.bulkAddedQualityProfiles": "已添加的质量配置文件",
  "title.bulkQualityProfileSkipped": "{{count}} 个作品未更改：{{reason}}",
  "title.bulkQualityProfileSkippedOther": "此更改不适用于这些作品。",
  "title.bulkRemoveTags": "移除标签",
  "title.catalogFilters.themes": "主题",
  "title.catalogFilters.selectThemes": "选择主题...",
  "title.catalogFilters.userTags": "标签",
  "title.catalogFilters.selectUserTags": "选择标签...",
  "title.catalogFilters.incompleteFiles": "缺失或部分缺失",
  "title.catalogFilters.onDiskFiles": "完整或需要关注",
  "title.catalogFilters.presenceMissing": "缺失",
  "title.catalogFilters.presenceMissingHint": "磁盘上完全没有文件。",
  "title.catalogFilters.presencePartial": "部分缺失",
  "title.catalogFilters.presencePartialHint":
    "磁盘上有一些文件，但部分已播出的监控单集缺少文件。电影仅包含单一文件，因此不会是部分缺失。",
  "title.catalogFilters.presenceComplete": "完整",
  "title.catalogFilters.presenceCompleteHint":
    "所有监控内容均在磁盘上：已播出的每个监控单集皆有文件，或电影本身的文件存在。",
  "title.catalogFilters.needsAttention": "需要关注",
  "title.catalogFilters.needsAttentionHint":
    "包含扫描失败或需要审查的文件，需人工处理后才可使用。",
  "settings.titleTagSeriesMovieCount": "剧集电影",
  "settings.lifecycleActionAddTags": "添加标签",
  "settings.lifecycleActionRemoveTags": "移除标签",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "标记为待删除",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    "注意：此模板会删除作品及其文件。它会在一周宽限期后符合任何带有“remove”标签的作品，因此手动为作品加上标签就是全部的触发条件，而在一周内移除标签即可取消删除。请先在“设置 > 标签”中定义“remove”。",
  "settings.lifecycleTemplateFlagForReviewTitle": "标记待审核",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "为导入超过一年的任何作品加上 needs-review 标签，让人员决定如何处理。不会删除任何内容。",
  "mediaFile.allInfo": "信息",
  "mediaFile.noAnalysis": "此文件尚未记录原生分析结果。",
  "mediaInfo.sectionFile": "文件",
  "mediaInfo.sectionVideo": "视频",
  "mediaInfo.sectionAudio": "音轨",
  "mediaInfo.sectionSubtitles": "字幕轨",
  "mediaInfo.sectionCaptions": "隐藏字幕服务",
  "mediaInfo.sectionRelease": "发布",
  "mediaInfo.sectionChapters": "章节",
  "mediaInfo.sectionAttachments": "附件",
  "mediaInfo.path": "路径",
  "mediaInfo.size": "大小",
  "mediaInfo.container": "容器",
  "mediaInfo.duration": "时长",
  "mediaInfo.chapterCount": "章节",
  "mediaInfo.scanStatus": "扫描状态",
  "mediaInfo.role": "角色",
  "mediaInfo.added": "添加时间",
  "mediaInfo.originalPath": "原始路径",
  "mediaInfo.releaseHash": "发布哈希",
  "mediaInfo.resolution": "分辨率",
  "mediaInfo.videoCodec": "编码",
  "mediaInfo.profile": "配置文件",
  "mediaInfo.bitDepth": "位深度",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "帧率",
  "mediaInfo.videoBitrate": "视频比特率",
  "mediaInfo.pixelFormat": "像素格式",
  "mediaInfo.fieldOrder": "图场顺序",
  "mediaInfo.aspectRatio": "宽高比",
  "mediaInfo.rotation": "旋转",
  "mediaInfo.color": "色彩原色／转换特性／矩阵",
  "mediaInfo.contentLight": "内容亮度 MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "母带显示器亮度",
  "mediaInfo.dolbyVision": "Dolby Vision 配置文件",
  "mediaInfo.sceneName": "Scene 名称",
  "mediaInfo.releaseGroup": "发布组",
  "mediaInfo.sourceType": "来源",
  "mediaInfo.parsedResolution": "解析出的分辨率",
  "mediaInfo.parsedVideoCodec": "解析出的视频编码",
  "mediaInfo.parsedAudioCodec": "解析出的音讯编码",
  "mediaInfo.edition": "版本",
  "mediaInfo.indexer": "索引器",
  "mediaInfo.grabbedTitle": "抓取的发布",
  "mediaInfo.grabbedAt": "抓取时间",
  "mediaInfo.acquisitionScore": "取得分数",
  "mediaInfo.sectionReleaseListing": "发布列表",
  "mediaInfo.listingPublishedAt": "发布时间",
  "mediaInfo.listingAgeAtGrab": "抓取时的年龄",
  "mediaInfo.listingAgeDay": "{{count}} 天",
  "mediaInfo.listingAgeDays": "{{count}} 天",
  "mediaInfo.listingThumbsUp": "赞成票",
  "mediaInfo.listingThumbsDown": "反对票",
  "mediaInfo.listingPasswordProtected": "受密码保护",
  "mediaInfo.listingIndexerLanguages": "索引器语言",
  "mediaInfo.listingCapturedAt": "获取时间",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "语言",
  "mediaInfo.colCodec": "编码",
  "mediaInfo.colProfile": "配置文件",
  "mediaInfo.colChannels": "声道",
  "mediaInfo.colBitrate": "比特率",
  "mediaInfo.colSampleRate": "取样率",
  "mediaInfo.colSampleDepth": "取样深度",
  "mediaInfo.colRoles": "角色",
  "mediaInfo.colName": "名称",
  "mediaInfo.inferredLanguageFootnote":
    "该音轨没有语言字段，因此根据音轨名称推断。",
  "mediaInfo.colForced": "强制",
  "mediaInfo.colDefault": "默认",
  "mediaInfo.colStart": "开始",
  "mediaInfo.colEnd": "结束",
  "mediaInfo.colTitle": "标题",
  "mediaInfo.colType": "类型",
  "mediaInfo.colSize": "大小",
  "mediaInfo.roleDefault": "默认",
  "mediaInfo.roleForced": "强制",
  "mediaInfo.roleOriginal": "原始",
  "nav.lists": "列表",
  "lists.commandDescription": "关注公开列表和排行榜，并自动添加其中的作品。",
  "lists.tab.public": "公开列表",
  "lists.tab.exclusions": "排除项",
  "lists.exclusions.commandDescription": "任何列表都不能添加的作品。",
  "lists.action.retry": "重试",
  "lists.action.syncAll": "全部同步",
  "lists.action.syncNow": "立即同步",
  "lists.action.unfollow": "取消关注",
  "lists.url.label": "通过 URL 关注列表",
  "lists.url.placeholder": "粘贴列表或排行榜的 URL",
  "lists.url.submit": "检查列表",
  "lists.url.help": "粘贴受支持提供方的列表地址。",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "Scryer 无法关注此地址。请在下方的提供方目录中查看受支持的列表。",
  "lists.followed.heading": "已关注的列表",
  "lists.followed.empty": "尚未关注任何公开列表。",
  "lists.followed.emptyManager":
    "还没有公开列表。请在下方的“浏览列表”中选择，或在其中选择“自订”并粘贴列表 URL。",
  "lists.followed.emptyPersonal":
    "还没有个人列表。请从下方你的账户中关注列表。",
  "lists.table.list": "列表",
  "lists.table.coverage": "覆盖率",
  "lists.table.mode": "模式",
  "lists.table.lastSync": "上次同步",
  "lists.table.neverSynced": "尚未同步",
  "lists.catalog.heading": "浏览列表",
  "lists.catalog.providers": "列表提供方",
  "lists.catalog.empty": "未安装任何列表提供方。",
  "lists.catalog.follow": "关注",
  "lists.catalog.followed": "已追踪",
  "lists.catalog.every": "每 {{interval}} 同步一次",
  "lists.catalog.auth.memberAccount": "成员账号",
  "lists.catalog.auth.serverKey": "服务器 API 密钥",
  "lists.interval.minutes": "{{count}} 分钟",
  "lists.interval.hours": "{{count}} 小时",
  "lists.interval.days": "{{count}} 天",
  "lists.kind.movie": "电影",
  "lists.kind.series": "剧集",
  "lists.kind.anime": "动画",
  "lists.mode.add": "添加",
  "lists.mode.hold": "留待审批",
  "lists.mode.request": "请求",
  "lists.mode.discover": "仅在发现中显示",
  "lists.modeHelp.add":
    "按每种类型选择的监控设置添加新作品。受监控的作品会被搜索，未受监控的不会。",
  "lists.modeHelp.hold": "为每个新作品创建待处理请求，由他人审批。",
  "lists.modeHelp.request": "以成员身份请求新作品。",
  "lists.modeHelp.discover": "只记录列表中的作品，不添加任何内容。",
  "lists.mode.discoverUnavailable": "列表出现在发现页后即可使用。",
  "lists.onLeave.keep": "保留作品",
  "lists.onLeave.log": "记录日志",
  "lists.onLeave.unmonitor": "取消监控作品",
  "lists.onLeave.tag": "为作品添加标签",
  "lists.syncState.ok": "已同步",
  "lists.syncState.new": "尚未同步",
  "lists.syncState.waiting": "等待同步",
  "lists.syncState.fail": "同步失败",
  "lists.syncState.off": "已暂停",
  "lists.membershipState.inLibrary": "已在媒体库",
  "lists.membershipState.added": "已添加",
  "lists.membershipState.requested": "已请求",
  "lists.membershipState.held": "等待审批",
  "lists.membershipState.rejected": "已拒绝",
  "lists.membershipState.filtered": "已过滤",
  "lists.membershipState.excluded": "已排除",
  "lists.membershipState.unresolved": "无法匹配",
  "lists.membershipState.blockedPermission": "无权限",
  "lists.membershipState.discover": "仅发现",
  "lists.membershipState.pending": "等待中",
  "lists.reason.mediaTypeNotIncluded": "此列表未设置保留此类作品。",
  "lists.reason.noRoute": "没有为此类作品选择媒体库。",
  "lists.reason.duplicateTarget": "此列表上的另一个项目是同一部作品。",
  "lists.reason.specials": "此列表不保留特别篇。",
  "lists.reason.filler": "因填充集设置而排除。",
  "lists.reason.recap": "因回顾集设置而排除。",
  "lists.reason.rating": "其评分低于最低值。",
  "lists.reason.missingRating": "没有可与最低值比较的评分。",
  "lists.reason.genre": "它属于此列表排除的类型或主题。",
  "lists.reason.missingGenre": "其类型尚未知，因此无法通过类型筛选。",
  "lists.reason.adult": "它是成人作品，此列表会排除。",
  "lists.reason.missingAdult":
    "尚不知道它是否为成人作品，因此无法通过成人筛选。",
  "lists.reason.releaseYear": "其发布年份不在范围内。",
  "lists.reason.missingReleaseYear": "其发布年份不明。",
  "lists.reason.format": "其格式不是此列表保留的格式。",
  "lists.reason.language": "其原始语言不是此列表保留的语言。",
  "lists.reason.missingLanguage": "其原始语言不明。",
  "lists.reason.streamingService": "它在您的某个串流服务上。",
  "lists.reason.unreleased": "尚未发布。",
  "lists.reason.missingReleaseDate": "其发布日期不明。",
  "lists.reason.directorCredit": "这不是导演作品。",
  "lists.reason.sequelWithoutBase": "它是媒体库中没有的作品的续集。",
  "lists.reason.ambiguousSeriesMovie":
    "它可能是系列中的多部电影之一，因此未比对。",
  "lists.reason.notPermitted": "列表拥有者不被允许添加或请求它。",
  "lists.reason.refused": "添加被拒绝。",
  "lists.reason.notFound": "添加时找不到它。",
  "lists.reason.actionFailed": "添加失败。下次同步时会再试一次。",
  "lists.reason.requestRejected": "对它的请求已被婉拒。",
  "lists.runOutcome.succeeded": "成功",
  "lists.runOutcome.failed": "失败",
  "lists.runOutcome.skipped": "已跳过",
  "lists.counts.inLibrary": "已在媒体库",
  "lists.counts.added": "已添加",
  "lists.counts.requested": "已请求",
  "lists.counts.held": "已保留",
  "lists.counts.filtered": "已过滤",
  "lists.counts.excluded": "已排除",
  "lists.counts.unresolved": "无法匹配",
  "lists.counts.empty": "尚未同步任何内容",
  "lists.follow.title": "关注列表",
  "lists.follow.editTitle": "编辑列表",
  "lists.follow.submit": "关注列表",
  "lists.follow.sourceHeading": "列表详情",
  "lists.follow.order": "列表顺序",
  "lists.follow.orderHint": "按此顺序从列表读取影片。",
  "lists.follow.orderUnset": "默认顺序",
  "lists.follow.order.rank": "列表自身的排名",
  "lists.follow.order.added": "添加日期",
  "lists.follow.order.released": "上映日期",
  "lists.follow.name": "名称",
  "lists.follow.kinds": "包含",
  "lists.follow.modeHeading": "出现新作品时",
  "lists.follow.routesHeading": "作品去向",
  "lists.follow.filtersHeading": "过滤条件",
  "lists.follow.syncHeading": "同步",
  "lists.follow.maxPerSync": "每次同步最多作品数",
  "lists.follow.maxPerSyncPlaceholder": "不限",
  "lists.follow.onLeave": "作品离开列表时",
  "lists.follow.problem.name": "请为列表命名。",
  "lists.follow.problem.kinds": "请至少包含一种作品类型。",
  "lists.follow.problem.mode": "请选择新作品的处理方式。",
  "lists.follow.problem.route": "请为每个包含的类型选择媒体库。",
  "lists.follow.problem.maxPerSync": "上限至少为 1。",
  "lists.follow.problem.params": "请填写必填的列表详情。",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary": "你没有管理此类作品的媒体库。",
  "lists.filter.rating": "最低评分",
  "lists.filter.ratings": "评分",
  "lists.filter.all": "全部",
  "lists.filter.any": "至少一个",
  "lists.filter.match": "符合评分最低值",
  "lists.filter.canonical": "排除的类型／主题",
  "lists.filter.searchCanonical": "搜索类型与主题…",
  "lists.filter.vocabularyError": "无法取得标准类型与主题。",
  "lists.filter.retry": "重试",
  "lists.filter.unavailable": "无法使用：{{label}}",
  "lists.filter.unresolved": "需要修正：{{label}}",
  "lists.filter.excludeAdult": "排除成人作品",
  "lists.filter.excludeAdultHelp":
    "排除标示为成人的作品。详细数据尚未知的作品会在得知前被排除。",
  "title.tagsCreateSelect": "创建“{{label}}”并选择",
  "title.tagsSearch": "搜索或创建标签…",
  "lists.filter.ratingScale": "评分来源",
  "lists.filter.ratingPlaceholder": "不限",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "上映年份",
  "lists.filter.yearFrom": "起",
  "lists.filter.yearTo": "止",
  "lists.filter.excludeGenres": "跳过类型",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
  "lists.filter.languages": "原始语言",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "仅已上映的作品",
  "lists.filter.releasedOnlyHelp":
    "跳过尚未上映的作品。每次同步时都会重新检查。",
  "lists.preview.heading": "预览",
  "lists.preview.nextSyncHeading": "下次同步将添加",
  "lists.preview.run": "预览",
  "lists.preview.failed": "无法预览此列表。",
  "lists.preview.total": "列表中",
  "lists.preview.inLibrary": "已在媒体库",
  "lists.preview.wouldAdd": "将添加",
  "lists.preview.filtered": "已过滤",
  "lists.preview.excluded": "已排除",
  "lists.preview.unresolved": "无匹配",
  "lists.preview.unresolvedHelp":
    "有 {{count}} 个作品尚未匹配，每次同步时都会重试。",
  "lists.preview.wouldAddHeading": "下次同步将添加的作品",
  "lists.preview.nothingToAdd": "目前没有需要添加的新内容。",
  "lists.detail.coverage": "覆盖率",
  "lists.detail.settings": "设置",
  "lists.detail.interval": "同步计划",
  "lists.detail.nextSync": "下次同步",
  "lists.detail.noCap": "不限",
  "lists.detail.openAtProvider": "在提供方处打开",
  "lists.detail.pausedUntil":
    "提供方要求 Scryer 降低请求频率。同步将在 {{time}} 之后恢复。",
  "lists.detail.titles": "作品（{{count}}）",
  "lists.detail.title": "作品",
  "lists.detail.state": "状态",
  "lists.detail.noTitles": "尚未记录任何作品。",
  "lists.detail.sourceRank": "来源排名",
  "lists.detail.pageRange": "条目 {{from}}–{{to}}，共 {{total}} 条",
  "lists.detail.previousPage": "上一页",
  "lists.detail.nextPage": "下一页",
  "lists.detail.history": "同步历史",
  "lists.detail.noRuns": "尚未同步过。",
  "lists.detail.olderRuns": "显示较早的同步",
  "lists.detail.runCounts": "列表 {{total}} · 添加 {{added}} · 保留 {{held}}",
  "lists.unfollow.title": "取消关注 {{name}}？",
  "lists.unfollow.description":
    "Scryer 将停止同步此列表。作品会保留在媒体库中，待处理的请求也会保留在请求页中。",
  "lists.status.followed": "已关注 {{name}}。",
  "lists.status.updated": "已保存 {{name}}。",
  "lists.status.unfollowed": "已取消关注 {{name}}。",
  "lists.status.syncQueued": "正在同步 {{name}}。",
  "lists.status.syncAllQueued": "正在同步所有列表。",
  "lists.refusal.alreadyFollowed": "此列表已在追踪中。",
  "lists.refusal.sourceRequired": "请选择提供方与列表，或粘贴链接。",
  "lists.refusal.linkNotRecognized": "该链接不是 Scryer 可追踪的列表。",
  "lists.refusal.providerNotInstalled": "未安装该列表提供方。",
  "lists.refusal.providerUnavailable": "该列表提供方当前无法使用。",
  "lists.refusal.sourceNotOffered": "该提供方未提供此列表。",
  "lists.refusal.chartUnavailable": "该排行榜已无法取得。",
  "lists.refusal.memberAccountOnly":
    "该列表需要成员自己的账号，无法为所有人追踪。",
  "lists.refusal.modeNotAllowed": "此类列表无法使用该动作。",
  "lists.refusal.kindsRequired": "请至少选择一种作品类型。",
  "lists.refusal.routeLibraryRequired": "请为每种作品类型选择媒体库。",
  "lists.refusal.routeLibraryNotFound": "某个选择的媒体库已不存在。",
  "lists.exclusions.addHeading": "排除作品",
  "lists.exclusions.titleLabel": "作品",
  "lists.exclusions.titlePlaceholder": "搜索作品",
  "lists.exclusions.yearLabel": "年份",
  "lists.exclusions.kindLabel": "类型",
  "lists.exclusions.idsLabel": "外部 ID",
  "lists.exclusions.idsHelp": "以逗号分隔，格式为 来源:id。",
  "lists.exclusions.scopeLabel": "适用于",
  "lists.exclusions.scopeAll": "所有列表",
  "lists.exclusions.scopeList": "仅 {{name}}",
  "lists.exclusions.add": "排除",
  "lists.exclusions.added": "已将 {{name}} 从列表中排除。",
  "lists.exclusions.removed": "列表可以再次添加 {{name}}。",
  "lists.exclusions.empty": "没有被排除的作品。",
  "lists.exclusions.created": "添加时间",
  "lists.exclusions.remove": "取消排除 {{name}}",
  "lists.exclusions.removeTitle": "取消排除 {{name}}？",
  "lists.exclusions.removeDescription":
    "列表在下次同步时可能会再次添加此作品。",
  "lists.exclusions.deleteCheckbox": "同时从列表中排除",
  "lists.exclusions.deleteNoIds":
    "已删除 {{name}}，但它没有可用于从列表中排除的外部 ID。",
  "lists.exclusions.deleteFailed":
    "已删除 {{name}}，但从列表中排除失败。请在列表页面添加排除项。",
  "lists.exclusions.bulkDeleteNoIds":
    "已移除的作品中有 {{count}} 个没有可用于从列表中排除的外部 ID。",
  "lists.exclusions.bulkDeleteFailed":
    "将已移除作品中的 {{count}} 个从列表中排除失败。请在“列表”页面添加这些排除。",
  "lists.policy.heading": "成员列表策略",
  "lists.policy.help": "控制成员的个人列表如何转为请求。",
  "lists.policy.empty": "没有可显示的成员。",
  "lists.policy.member": "成员",
  "lists.policy.requests30d": "列表请求（30 天）",
  "lists.policy.policy": "策略",
  "lists.policy.policyFor": "{{name}} 的列表策略",
  "lists.policy.value.auto": "自动批准",
  "lists.policy.value.approval": "需要审批",
  "lists.policy.value.none": "不允许使用列表",
  "settings.refLifecycleFactsListsAddedByList":
    "是否由列表而非用户将该对象添加到媒体库",
  "settings.refLifecycleFactsListsOnEnabledList":
    "是否仍有已启用的列表（公开或个人）包含该对象",
  "settings.refLifecycleFactsListsNames": "仍包含该对象的已启用公开列表的名称",
  "settings.refLifecycleFactsListsLeftAll":
    "曾包含该对象的所有列表是否都已将其移除",
  "settings.refLifecycleFactsListsLeftAt": "最后一个列表移除该对象的时间",
  "settings.refLifecycleFactsListsLastListName": "该对象最近离开的公开列表",
  "settings.refLifecycleFactsListsEnabledIds":
    "仍列有此主体的已启用列表（公开或个人）标识符",
  "settings.refLifecycleFactsListsPublicCount": "仍列有此主体的公开列表数量",
  "settings.refLifecycleFactsListsPersonalCount": "仍列有此主体的个人列表数量",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "仍持有此主体的列表首次列出它的时间",
  "settings.refLifecycleFactsListsLastSeenAt":
    "仍持有此主体的列表最后一次列出它的时间",
  "settings.refLifecycleFactsListsDaysOnList":
    "自仍持有此主体的列表首次列出它以来的完整天数",
  "settings.refLifecycleFactsListsBestRank":
    "仍持有此主体的列表给它的最佳（最低）排名",
  "settings.refLifecycleFactsListsOnLeave":
    "持有此主体的已启用列表在移除它时会做什么",
  "settings.refLifecycleFactsListsLeftHandled":
    "每次离开列表是否都已套用其离开时的动作",
  "settings.refLifecycleFactsListsMembershipStates":
    "此主体在仍持有它的列表上的状态",
  "settings.refLifecycleFactsRequestOrigin": "创建此作品的请求来自何处",
  "settings.refLifecycleFactsRequestListName": "请求此作品的公开列表",
  "settings.refLifecycleObsStatus":
    "known、absent 或 unknown。absent 表示来源已回应且无值；unknown 表示 Scryer 无法查明。在读取 value 之前请先测试此项 — unknown 事实绝不会强制转型为 false、0 或空字符串。",
  "settings.refLifecycleSectionObservations":
    "— 作为完整封装的相同事实，适用于需要区分 absent 与 unknown 或读取原因的规则。在此读取事实会使该事实退出自动暂缓：您必须为三值逻辑的结果承担责任。",
  "settings.refLifecycleSectionObsFiles":
    "— input.observations.files.value 中每个文件对应一项",
  "settings.refLifecycleObsObservedAt": "观察到该值的时间（若来源有记录时间）",
  "settings.refLifecycleObsReason":
    "稳定的机器代码，说明事实为何为 unknown，或为何 absent 事实没有值",
  "settings.refLifecycleFactsMonitoredValue": "主体受到监控时为 true",
  "settings.refLifecycleFactsTagsValue":
    "来自管理员标签注册表的小写用户自订标签名称；绝非保留的 scryer: 设置项目",
  "settings.refLifecycleFactsQualityProfileIdValue": "指派的质量配置文件标识符",
  "settings.refLifecycleFactsAddedAtValue": "主体加入时的 RFC3339 时间戳记",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "添加该主体的用户标识符；无人添加时原因为 title_added_by_system",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "该用户的用户名；若账号已不存在则为 unknown，原因为 user_not_found",
  "settings.refLifecycleFactsRequestedValue":
    "至少有一个媒体请求创建了该主体时为 true；否则为确认的 false",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "去除重复后的请求者标识符；若主体未被请求则为空列表",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "请求者用户名；若其中任何账号已不存在则为 unknown，原因为 user_not_found",
  "settings.refLifecycleFactsRequestedAtValue":
    "创建此作品的最早请求的 RFC 3339 时间；若没有请求创建它，则为 absent，原因为 title_not_requested",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "首次导入时的 RFC3339 时间戳记",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "一律为 unknown，原因为 not_yet_collected：Scryer 当前尚未记录升级，因此读取此值的规则会被暂缓",
  "settings.refLifecycleFactsHasFileValue": "硬盘上至少有一个文件时为 true",
  "settings.refLifecycleFactsFileCountValue": "硬盘上的文件数量",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "这些文件的总大小（字节）",
  "settings.refLifecycleFactsFilesValue":
    "每个文件对应一项；请参阅下方的 input.observations.files.value[]",
  "settings.refLifecycleFactsEpisodeCountValue": "范围内的单集数量",
  "settings.refLifecycleFactsEpisodeFileCountValue": "这些单集中具有文件的数量",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "这些单集中受到监控的数量",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "这些集数中被填充集或回顾集政策保留为未监控的数量；非动漫作品永远为 0",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "第 1 名是最新符合资格已下载且已播出的非特别篇单集。播出日期相同时依季与单集编号排序，然后使用稳定 ID。",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "第 1 名是具有最新符合资格已下载且已播出非特别篇单集的季度。受保护的文件仍占据排名。",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "一律为 unknown，原因为 not_yet_collected：当前尚未读取下载状态，因此读取此值的规则会被暂缓",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "播放过它的所有人的标识符，已排序并去重；空列表表示无人播放。对于季或剧集，一个人必须看过其中每一集已播出的单集（包括遗失的文件）才会被计入。未来单集已排除；缺少单集记录或未确定的播出日期为 unknown。在以下情况下，观看事实为 unknown：未连接媒体服务器 (no_media_server_connection)、连接从未干净同步 (signal_sync_never_succeeded)、上次干净同步已超过 48 小时 (signals_stale)、无人拥有经过验证的已关联媒体服务器账号 (no_linked_participants)、已有关联账号但尚未有同步读取它们 (participants_not_yet_swept)，以及播放无法归属于 Scryer 用户 (signal_identity_missing)。",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "watched_by_user_ids 的用户名，顺序相同；只要这些 id 为 unknown 即为 unknown，若其中任何账号已不存在则为 unknown，原因为 user_not_found",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "watched_by_user_ids 中每位用户一笔项目，顺序相同，汇整所有观察到的媒体服务器；只要 watched_by_usernames 为 unknown 即为 unknown",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "最近一次播放的 RFC3339 时间戳记；若无人播放过则 absent，原因为 never_watched；若有播放没有记录时间则 unknown，原因为 play_time_missing",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "至少有一位请求者播放过时为 true；对于没有已播出单集的季或剧集，已知为 false；若无人请求该主体则 absent，原因为 title_not_requested；若请求者没有关联的媒体服务器账号则 unknown，原因为 requester_not_linked；若请求者的关联账号尚未被同步读取则 unknown，原因为 requester_not_yet_swept",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "每一位请求者皆播放过时为 true；对于没有已播出单集的季或剧集，已知为 false；若无人请求该主体则 absent，原因为 title_not_requested；若请求者没有关联的媒体服务器账号则 unknown，原因为 requester_not_linked；若请求者的关联账号尚未被同步读取则 unknown，原因为 requester_not_yet_swept",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "从未为主体写入请求租约时为 none，租约等待首次导入时为 dormant，租约有效进行中时为 active，且所有租约皆已用尽时为 expired。已释放或已转换的租约视为撤回而非耗尽，因此不会使状态变为 expired。过期是以评估时间为基准，因此租约在窗口关闭的瞬间即被视为过期。",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "有效租约中最新到期时间的 RFC3339 时间戳记；无任何租约保留该主体时为 absent，原因为 no_live_lease",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "仍保留该主体的租约数量，包含处于休眠 (dormant) 状态的租约",
  "settings.refLifecycleFactsListsAddedByListValue":
    "列表同步创建了该作品时为 true；无法读取列表存储时为未知，原因为 list_store_unreadable",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "至少有一个已启用列表包含该对象时为 true",
  "settings.refLifecycleFactsListsNamesValue":
    "仅包含公开列表名称并已排序；从不显示成员的个人列表名称",
  "settings.refLifecycleFactsListsLeftAllValue":
    "所有曾包含该对象的列表都已将其移除时为 true；仍有列表包含或从未进入任何列表时为 false",
  "settings.refLifecycleFactsListsLeftAtValue":
    "RFC3339 时间戳；仍有列表包含该对象时缺失，原因为 not_left_every_list",
  "settings.refLifecycleFactsListsLastListNameValue":
    "该公开列表的名称；对象从未离开公开列表时缺失，原因为 no_public_list_left",
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "列表标识符，已排序；绝不是列表名称",
  "settings.refLifecycleFactsListsPublicCountValue":
    "公开列表数量，包括已启用或已暂停",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "个人列表数量，包括已启用或已暂停",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "RFC3339 时间戳记；没有列表持有此主体时不存在，原因为 not_on_a_list",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "RFC3339 时间戳记；没有列表持有此主体时不存在，原因为 not_on_a_list",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "到评估时间的完整天数；没有列表持有此主体时不存在，原因为 not_on_a_list",
  "settings.refLifecycleFactsListsBestRankValue":
    "排名数字；持有此主体的列表都未排名时不存在，原因为 no_list_rank",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "已排序的值，取自 keep、log、unmonitor 与 tag",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "每次离开都已处理时为真；没有列表移除过此主体时不存在，原因为 no_list_left",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "已排序的状态，例如 in_library、added、requested 或 held",
  "settings.refLifecycleFactsRequestOriginValue":
    "manual、public_list 或 personal_list 之一；没有请求创建此作品时不存在，原因为 title_not_requested",
  "settings.refLifecycleFactsRequestListNameValue":
    "该公开列表的名称；手动请求与个人列表请求时不存在，原因为 no_public_request_list，因为个人列表从不显示名称",
  "settings.refLifecycleSectionFiles": "— input.facts.files 中每个文件对应一项",
  "settings.refLifecycleFileSizeBytes": "文件大小字节数",
  "settings.refLifecycleFileQuality": "检测到的文件质量（例如 2160P、1080P）",
  "settings.refLifecycleFileVideoCodec":
    "文件的视频编解码器（例如 H.265、H.264）",
  "settings.refLifecycleFileIs3d":
    "媒体中继数据宣告 3D 视频时为 true。False 表示未检测到，包含尚未分析的文件。",
  "settings.refLifecycleFileVideoWidth": "以像素为单位的视频宽度",
  "settings.refLifecycleFileVideoHeight": "以像素为单位的视频高度",
  "settings.refLifecycleFactsRuntimeMinutes":
    "中继数据提供方给出的片长（分钟）",
  "settings.refLifecycleFactsOriginalLanguage": "作品的原始语言",
  "settings.refLifecycleFactsSeriesStatus":
    "中继数据提供方给出的剧集状态，例如连载中或已完结",
  "settings.refLifecycleFactsFirstAired": "剧集首播日期（YYYY-MM-DD）",
  "settings.refLifecycleFactsNetwork": "播出剧集的电视网",
  "settings.refLifecycleFactsStudio": "制作作品的工作室",
  "settings.refLifecycleFactsCountry": "出品国家",
  "settings.refLifecycleFactsPopularity": "中继数据提供方给出的热门度分数",
  "settings.refLifecycleFactsReleaseDate": "电影的发布日期（YYYY-MM-DD）",
  "settings.refLifecycleFactsDaysSinceAdded": "主体加入后经过的完整天数",
  "settings.refLifecycleFactsMaxVideoHeight":
    "主体文件中最高的视频串流高度（像素）",
  "settings.refLifecycleFactsSeasonCount": "剧集的季数，不含特别篇",
  "settings.refLifecycleFactsAiredEpisodeCount": "剧集已播出的一般单集数",
  "settings.refLifecycleFactsUnairedEpisodeCount": "剧集尚未播出的一般单集数",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "剧集已播出、受监控但没有文件的单集数",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "有文件的已播出单集占已播出单集的百分比",
  "settings.refLifecycleFactsLatestSeasonNumber": "剧集最新一季的季号",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "剧集最近播出单集的播出日期（YYYY-MM-DD）",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "剧集下一个排定单集的播出日期（YYYY-MM-DD）",
  "settings.refLifecycleFactsGenres": "来自作品已保存中继数据的类型名称",
  "settings.refLifecycleFactsRating": "作品已保存的综合评分",
  "settings.refLifecycleFactsRatings": "综合评分背后的每一项外部评分",
  "settings.refLifecycleFactsPlayCountTotal":
    "所有已启用媒体服务器上所有账户播放主体的次数总和；不指名任何人",
  "settings.refLifecycleFactsWatchlistedByUserIds": "待看列表中有此作品的用户",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "待看列表中有此作品的用户名",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "是否有任何用户的待看列表中有此作品",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "作品的请求者中是否有人的待看列表中有此作品",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Scryer 首次在任何待看列表上看到此作品的时间",
  "settings.refLifecycleFactsWatchlistOrigins":
    "当前待看列表中有此作品的提供方",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "在 Jellyfin 或 Emby 上将主体标为最爱的用户",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "在 Jellyfin 或 Emby 上将主体标为最爱的用户名",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "是否有任何用户在 Jellyfin 或 Emby 上将主体标为最爱",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "作品的请求者中是否有人在 Jellyfin 或 Emby 上将主体标为最爱",
  "settings.refLifecycleFactsSeasonProgress":
    "范围内每季一笔项目，记录其观看者的进度，不含特别篇",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "作品的某位请求者已播放或正在播放的最远集数所在的季",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "作品的某位请求者已播放或正在播放的最远集数，在其季内的集数",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "请求者已播放该最远季已播出集数的比例，介于 0 到 100；若该季有无法判断播出状态的集数则为 unknown",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "请求者最近播放或正在播放的集数所在的季",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "请求者最近播放或正在播放的集数，在其季内的集数",
  "settings.refLifecycleFactsWatchProgressByUser":
    "范围内播放过集数的每位已链接用户一笔项目，记录其进度",
  "settings.refLifecycleFileAudioCodec": "文件主要音讯串流的音讯编解码器",
  "settings.refLifecycleFileAudioChannels": "音讯声道数",
  "settings.refLifecycleFileAudioBitrateKbps": "音讯比特率（kbps）",
  "settings.refLifecycleFileVideoBitrateKbps": "视频比特率（kbps）",
  "settings.refLifecycleFileVideoBitDepth": "视频位深度",
  "settings.refLifecycleFileVideoHdrFormat":
    "视频的 HDR 格式，例如 HDR10 或 Dolby Vision",
  "settings.refLifecycleSectionRatings":
    "— input.facts.ratings 中每项外部评分一个项目",
  "settings.refLifecycleSectionObsRatings":
    "— input.observations.ratings.value 中每项外部评分一个项目",
  "settings.refLifecycleSectionWatchedByUsers":
    "— input.facts.watched_by_users 中每位观看者一笔项目",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— input.observations.watched_by_users.value 中每位观看者一笔项目",
  "settings.refLifecycleWatcherUserId": "Scryer 用户的 ID。",
  "settings.refLifecycleWatcherUsername": "Scryer 用户的用户名",
  "settings.refLifecycleWatcherLastPlayedAt":
    "最近一次播放该对象的时间；若其某次播放没有时间则为 null",
  "settings.refLifecycleWatcherPlayCount": "播放该对象的次数，跨媒体服务器加总",
  "settings.refLifecycleSectionSeasonProgress":
    "— input.facts.season_progress 中每季一笔项目",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— input.observations.season_progress.value 中每季一笔项目",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— input.facts.watch_progress_by_user 中每位观看者一笔项目",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— input.observations.watch_progress_by_user.value 中每位观看者一笔项目",
  "settings.refLifecycleSeasonProgressSeasonNumber": "季数",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "该季已播出的集数；若其中有无法判断播出状态的集数则为 null",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "单一请求者播放过该季已播出集数的最大数量；若无人请求此作品或已播出数为 null 则为 null",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "单一请求者已播放或正在播放的该季最高集数，不论播出日期；若没有则为 null",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "任何已链接用户播放过的该季已播出集数；若已播出数为 null 则为 null",
  "settings.refLifecycleWatchProgressUserId": "Scryer 用户的 ID。",
  "settings.refLifecycleWatchProgressUsername": "Scryer 用户的用户名",
  "settings.refLifecycleWatchProgressIsRequester": "该用户是否请求了此作品",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "范围内该用户播放过的集数，不论是否已播出",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "该用户已播放或正在播放的最远集数所在的季",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "该用户已播放或正在播放的最远集数，在其季内的集数",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "该用户最近一次播放所在的季，包含正在播放的集数；若其某次播放没有时间则为 null",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "该用户最近一次播放的集数，包含正在播放的集数；若其某次播放没有时间则为 null",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "该用户最近一次播放范围内集数的时间，或最后一次被看到正在播放的时间；若其某次播放没有时间则为 null",
  "settings.refLifecycleRatingSource": "评分来源",
  "settings.refLifecycleRatingValue": "来源自身尺度上的评分（来源有提供时）",
  "settings.refLifecycleRatingNormalized":
    "Scryer 共同尺度上的评分，可跨来源比较",
  "settings.refLifecycleRatingVotes": "评分背后的投票数（来源有提供时）",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "片长（分钟）；中继数据提供方未给出值时缺失",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "原始语言；中继数据提供方未给出值时缺失",
  "settings.refLifecycleFactsSeriesStatusValue":
    "提供方给出的原始剧集状态；电影或提供方未给出值时缺失",
  "settings.refLifecycleFactsFirstAiredValue":
    "首播日期（YYYY-MM-DD），是日期而非时间戳记；电影或提供方未给出值时缺失",
  "settings.refLifecycleFactsNetworkValue": "电视网名称；提供方未给出值时缺失",
  "settings.refLifecycleFactsStudioValue": "工作室名称；提供方未给出值时缺失",
  "settings.refLifecycleFactsCountryValue": "出品国家；提供方未给出值时缺失",
  "settings.refLifecycleFactsPopularityValue":
    "热门度分数；提供方未给出值时缺失",
  "settings.refLifecycleFactsReleaseDateValue":
    "发布日期（YYYY-MM-DD）：Scryer 所知该电影最早的发布日期，不限种类与市场。节目或获取的发布日期中没有日期时为 absent；在电影没有日期且尚未获取其发布日期时为 unknown，原因为 not_yet_collected",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "主体加入后经过的完整天数，依评估时钟计算",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "文件中最高视频串流的高度（像素）；没有文件报告时缺失。在作品的每个文件都完成扫描之前为未知，原因为 not_yet_collected，包括扫描失败或需要审查的文件",
  "settings.refLifecycleFactsSeasonCountValue":
    "节目完整集数列表中的季数，不含特别篇，与主体无关；电影则不存在，无法读取集数保存时为未知，原因为 episode_store_unreadable，节目尚未保存任何一般集数时为未知，原因为 episode_list_empty",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "播出日期在评估当天或之前的一般集数；没有播出日期的集数视为未播出。电影则不存在，无法读取集数保存时为未知，原因为 episode_store_unreadable，节目尚未保存任何一般集数时为未知，原因为 episode_list_empty",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "没有播出日期或播出日期在评估当天之后的一般集数；电影则不存在，无法读取集数保存时为未知，原因为 episode_store_unreadable，节目尚未保存任何一般集数时为未知，原因为 episode_list_empty",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "已播出、受监控且没有文件的一般集数；电影则不存在，无法读取集数保存时为未知，原因为 episode_store_unreadable，节目尚未保存任何一般集数时为未知，原因为 episode_list_empty",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "已播出集数中有文件的百分比；尚无任何播出时不存在，原因为 no_aired_episode，无法读取集数保存时为未知，原因为 episode_store_unreadable，节目尚未保存任何一般集数时为未知，原因为 episode_list_empty",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "最大的一般季数；电影或没有季的节目则不存在，无法读取集数保存时为未知，原因为 episode_store_unreadable，节目尚未保存任何一般集数时为未知，原因为 episode_list_empty",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "最近播出的一般集数的播出日期（YYYY-MM-DD）；尚无任何播出时不存在，原因为 no_aired_episode，无法读取集数保存时为未知，原因为 episode_store_unreadable，节目尚未保存任何一般集数时为未知，原因为 episode_list_empty",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "评估当天之后最早的播出日期（YYYY-MM-DD）；没有排定集数时不存在，原因为 no_scheduled_episode，无法读取集数保存时为未知，原因为 episode_store_unreadable，节目尚未保存任何一般集数时为未知，原因为 episode_list_empty",
  "settings.refLifecycleFactsGenresValue":
    "类型名称；无法读取已保存的中继数据时以原因 metadata_unreadable 视为未知",
  "settings.refLifecycleFactsRatingValue":
    "综合评分；没有来源评分时缺失，无法读取评分保存时以原因 metadata_unreadable 视为未知",
  "settings.refLifecycleFactsRatingsValue":
    "每项外部评分一个项目；无法读取评分保存时以原因 metadata_unreadable 视为未知",
  "settings.refLifecycleFactsAgeRating": "作品已保存内容分级中的最低年龄",
  "settings.refLifecycleFactsCertifications":
    "作品已保存内容分级中的所有分级；请参阅下方的 input.facts.certifications[]",
  "settings.refLifecycleFactsCertificationLabel":
    "美国分级标签（例如 G、PG、PG-13、R）",
  "settings.refLifecycleFactsCertificationRank":
    "将该标签转为数字，最低者在前，让规则可以比较而非列举标签",
  "settings.refLifecycleFactsAwardCount":
    "作品获得的奖项数，来自其已保存的中继数据",
  "settings.refLifecycleFactsAwards":
    "作品获得的所有奖项；请参阅下方的 input.facts.awards[]",
  "settings.refLifecycleFactsAgeRatingValue":
    "已保存内容分级给出的最低年龄，以美国分级优先；若没有任何分级给出年龄则为 absent，原因为 no_age_rating；在作品的中继数据自 Scryer 开始保存以来尚未保存，或重新比对之后再次如此时为 unknown，原因为 metadata_not_stored；无法读取存储时为 unknown，原因为 metadata_unreadable",
  "settings.refLifecycleFactsCertificationsValue":
    "每个分级一笔项目；没有分级时为 absent，原因为 no_certifications；在作品的中继数据自 Scryer 开始保存以来尚未保存，或重新比对之后再次如此时为 unknown，原因为 metadata_not_stored；无法读取存储时为 unknown，原因为 metadata_unreadable",
  "settings.refLifecycleFactsCertificationLabelValue":
    "美国分级标签；没有时为 absent，原因为 no_us_certification；在作品的中继数据自 Scryer 开始保存以来尚未保存，或重新比对之后再次如此时为 unknown，原因为 metadata_not_stored；无法读取存储时为 unknown，原因为 metadata_unreadable",
  "settings.refLifecycleFactsCertificationRankValue":
    "将该标签转为数字，最低者在前；没有美国标签时为 absent，原因为 no_us_certification，Scryer 未为其排序时原因为 unrankable_certification；在作品的中继数据自 Scryer 开始保存以来尚未保存，或重新比对之后再次如此时为 unknown，原因为 metadata_not_stored；无法读取存储时为 unknown，原因为 metadata_unreadable",
  "settings.refLifecycleFactsAwardCountValue":
    "获奖数量；未获奖时为已知的零；在作品的中继数据自 Scryer 开始保存以来尚未保存，或重新比对之后再次如此时为 unknown，原因为 metadata_not_stored；无法读取存储时为 unknown，原因为 metadata_unreadable",
  "settings.refLifecycleFactsAwardsValue":
    "每个获得的奖项一笔项目；未获奖时为已知的空列表；在作品的中继数据自 Scryer 开始保存以来尚未保存，或重新比对之后再次如此时为 unknown，原因为 metadata_not_stored；无法读取存储时为 unknown，原因为 metadata_unreadable",
  "settings.refLifecycleSectionCertifications":
    "— input.facts.certifications 中每个分级一笔项目",
  "settings.refLifecycleSectionObsCertifications":
    "— input.observations.certifications.value 中每个分级一笔项目",
  "settings.refLifecycleSectionAwards":
    "— input.facts.awards 中每个获得的奖项一笔项目",
  "settings.refLifecycleSectionObsAwards":
    "— input.observations.awards.value 中每个获得的奖项一笔项目",
  "settings.refLifecycleCertCountry": "核发分级的国家",
  "settings.refLifecycleCertValue": "分级本身（例如 PG-13）",
  "settings.refLifecycleCertSource": "分级的来源",
  "settings.refLifecycleAwardName": "奖项名称",
  "settings.refLifecycleAwardId": "奖项的 Wikidata ID（例如 Q102427）",
  "settings.refLifecycleAwardYear": "获奖年份（如已知）",
  "settings.refLifecycleAwardRecipient": "得奖者：作品本身，或为该作品获奖的人",
  "settings.refLifecycleAwardRecipientId": "得奖者的 Wikidata ID",
  "settings.refLifecycleAwardGivenTo":
    "作品获奖时为 work，有人为该作品获奖时为 person",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "所有已启用媒体服务器上所有账户（无论是否链接到 Scryer 用户）的播放次数总和。在所有账户最近被读取之前以原因 audience_not_read 视为未知；观看事实未知时，以一般原因视为未知。",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "待看列表包含此作品的用户 ID。待看列表是用户自己已启用并登录的 Plex、Trakt、TMDb 或 MDBList 待看列表，Simkl 或 MyAnimeList 的 plan-to-watch 列表，或 AniList 的 planning 列表。任何列表从未同步、上次失败、已关闭、设为不同步或已失去其账号时为未知，原因为 watchlist_not_synced；任何列表近期未同步时为未知，原因为 watchlist_stale。",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "待看列表中有此作品的用户名；其中有人已不存在时以原因 user_not_found 视为未知，任何待看列表近期未同步时以原因 watchlist_not_synced 或 watchlist_stale 视为未知",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "任何用户的待看列表中有此作品时为 true；任何待看列表近期未同步时以原因 watchlist_not_synced 或 watchlist_stale 视为未知",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "请求者的待看列表中有此作品时为 true；没有人请求时以原因 title_not_requested 缺失，任何待看列表近期未同步时以原因 watchlist_not_synced 或 watchlist_stale 视为未知",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "Scryer 首次在任何待看列表上看到此作品的 RFC3339 时间戳记；没有待看列表包含它时以原因 not_on_a_watchlist 缺失，任何待看列表近期未同步时以原因 watchlist_not_synced 或 watchlist_stale 视为未知",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "当前待看列表中有此作品的提供方；任何待看列表近期未同步时以原因 watchlist_not_synced 或 watchlist_stale 视为未知",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "在已启用的 Jellyfin 或 Emby 服务器上将此主体标为最爱的用户 ID。作品计入其所有最爱；剧集或季的最爱计入该剧集的每一季与每一集；单集的最爱计入该集、其所属季与剧集。Scryer 无法读取 Plex 的最爱：所有已启用服务器皆为 Plex 时为未知，原因为 favorites_unsupported；已链接的用户只能通过 Plex 看到时，原因为 favorite_member_unobservable。已链接用户的最爱近期没有完整读取时为未知，原因为 favorites_member_not_read；无法读取已保存的最爱时，原因为 favorites_unreadable。升级后，最爱相关事实会维持未知，直到第一次同步读取最爱为止。",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "将此主体标为最爱的用户名，计算方式同 favorited_by_user_ids；其中有人已不存在时为未知，原因为 user_not_found，其他未知原因同 favorited_by_user_ids。",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "从 Jellyfin 或 Emby 读到的最爱涵盖此主体时为真，计算方式同 favorited_by_user_ids，不论账号是否链接到 Scryer 用户。每个已启用的 Jellyfin 与 Emby 服务器上每个账号的最爱近期都已完整读取，且没有任何最爱涵盖此主体时为假。这类服务器上有账号近期没有完整读取时为未知，原因为 audience_favorites_not_read；启用了 Plex 服务器时原因为 audience_favorites_unsupported，因为 Plex 账号可能有 Scryer 无法读取的最爱；另可能因 favorites_unsupported、favorite_member_unobservable 或 favorites_unreadable 而未知，同 favorited_by_user_ids。",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "有请求者将此主体标为最爱时为真，计算方式同 favorited_by_user_ids；没有人请求此作品时不存在，原因为 title_not_requested；请求者没有已链接的媒体服务器账号时为未知，原因为 requester_not_linked；请求者的最爱近期没有完整读取时原因为 favorites_member_not_read，另可能因 favorites_unsupported、favorite_member_unobservable 或 favorites_unreadable 而未知，同 favorited_by_user_ids。",
  "settings.refLifecycleFactsSeasonProgressValue":
    "范围内每季一笔项目，依季数排列。已播放的集数会计入观看者到达的进度，不论其播出日期为何；含有无法判断播出状态集数的季，其已播出与已观看数为 null。请求者数值取自表现最好的单一请求者，若无人请求此作品则为 null。无法观察请求者时为 unknown，原因为 requester_not_linked 或 requester_not_yet_swept。观看信号不完整或过时，或已播放项目没有已链接用户时为 unknown；电影为 absent，原因为 not_a_series。",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "任何请求者已播放或正在播放的最高季与集数；重看较早的集数永远不会降低它。无人请求此作品时为 absent，原因为 title_not_requested；没有请求者播放过或正在播放范围内的集数时为 absent，原因为 never_watched；无法观察请求者时为 unknown，原因为 requester_not_linked 或 requester_not_yet_swept。观看信号不完整或过时，或已播放项目没有已链接用户时为 unknown；电影为 absent，原因为 not_a_series。",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "requester_furthest_season_number 最远集数在其季内的集数。无人请求此作品时为 absent，原因为 title_not_requested；没有请求者播放过或正在播放范围内的集数时为 absent，原因为 never_watched；无法观察请求者时为 unknown，原因为 requester_not_linked 或 requester_not_yet_swept。观看信号不完整或过时，或已播放项目没有已链接用户时为 unknown；电影为 absent，原因为 not_a_series。",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "该处请求者已播放的最远季已播出集数，占该季已播出集数的百分比。正在播放的集数会推进最远季，但只有在扫描记录播放后才算已播放。该季有无法判断播出状态的集数时为 unknown，原因为 episode_air_date_unresolved。无人请求此作品时为 absent，原因为 title_not_requested；没有请求者播放过或正在播放范围内的集数时为 absent，原因为 never_watched；无法观察请求者时为 unknown，原因为 requester_not_linked 或 requester_not_yet_swept。观看信号不完整或过时，或已播放项目没有已链接用户时为 unknown；电影为 absent，原因为 not_a_series。",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "请求者最近一次播放所在的季，包含正在播放的集数。其某次播放没有时间时为 unknown，原因为 episode_play_time_missing。无人请求此作品时为 absent，原因为 title_not_requested；没有请求者播放过或正在播放范围内的集数时为 absent，原因为 never_watched；无法观察请求者时为 unknown，原因为 requester_not_linked 或 requester_not_yet_swept。观看信号不完整或过时，或已播放项目没有已链接用户时为 unknown；电影为 absent，原因为 not_a_series。",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "请求者最近一次播放的集数在其季内的集数，包含正在播放的集数。其某次播放没有时间时为 unknown，原因为 episode_play_time_missing。无人请求此作品时为 absent，原因为 title_not_requested；没有请求者播放过或正在播放范围内的集数时为 absent，原因为 never_watched；无法观察请求者时为 unknown，原因为 requester_not_linked 或 requester_not_yet_swept。观看信号不完整或过时，或已播放项目没有已链接用户时为 unknown；电影为 absent，原因为 not_a_series。",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "范围内播放过集数的每位已链接用户一笔项目，依用户 id 排列。其中有人已不存在时为 unknown，原因为 user_not_found。观看信号不完整或过时，或已播放项目没有已链接用户时为 unknown；电影为 absent，原因为 not_a_series。",
  "settings.refLifecycleFileAudioLanguages": "文件中存在的音讯语言",
  "settings.refLifecycleFileSubtitleLanguages": "文件中存在的字幕语言",
  "settings.refLifecycleFileAddedAt": "添加文件时的 RFC3339 时间戳记",
  "settings.refLifecycleFactsSeriesMovies":
    "链接至此节目时间轴的电影，各自具有其专属标签。仅存在于节目：电影主体完全缺少此字段，无链接电影的节目则确认为空。add_tags 与 remove_tags 绝不写入这些项目；它们作用于主体作品。",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "每个链接电影对应一项；请参阅下方的 input.observations.series_movies.value[]",
  "settings.refLifecycleSectionSeriesMovies":
    "— input.facts.series_movies 中每个链接电影对应一项",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— input.observations.series_movies.value 中每个链接电影对应一项",
  "settings.refLifecycleSeriesMovieLinkId": "剧集-电影链接的标识符",
  "settings.refLifecycleSeriesMovieName": "链接电影的标题",
  "settings.refLifecycleSeriesMovieYear": "链接电影的发布年份（若已知）",
  "settings.refLifecycleSeriesMovieMonitored": "此链接电影是否已启用获取/抓取",
  "settings.refLifecycleSeriesMovieHasFile": "此链接电影在硬盘上是否有文件",
  "settings.refLifecycleSeriesMovieTags":
    "此链接电影上的用户自订标签，来自与作品标签相同的注册表。系列电影自带标签；它不会继承节目的标签。",
  "settings.ruleBuilderModeLabel": "编辑器",
  "settings.ruleBuilderModeSimple": "简易",
  "settings.ruleBuilderUnavailable":
    "此规则的源代码曾经手动编辑，或不是由简易建构器产生，因此只能以 Rego 编辑。",
  "settings.ruleBuilderEditAsRego": "以 Rego 编辑",
  "settings.ruleBuilderEditAsRegoTitle": "要以 Rego 编辑此规则吗？",
  "settings.ruleBuilderEditAsRegoIntro":
    "一旦修改代码，此规则就必须维持为进阶规则，之后无法再以简易模式开启，保存后也是如此。",
  "settings.ruleBuilderIncomplete":
    "部分选项尚未完成。请修正建构器中标示的项目后再保存。",
  "settings.ruleBuilderConditions": "条件",
  "settings.ruleBuilderJoinAll": "符合所有条件",
  "settings.ruleBuilderJoinAny": "符合任一条件",
  "settings.ruleBuilderAddCondition": "添加条件",
  "settings.ruleBuilderActionSubject": "作用于",
  "settings.ruleBuilderAction": "动作",
  "settings.ruleBuilderActionPlaceholder": "选择动作",
  "settings.ruleBuilderActionConditions": "仅限于",
  "settings.ruleBuilderActionConditionsHelp":
    "除了规则的条件外，还要符合这些条件，此动作才会执行。其他动作不受影响。",
  "settings.ruleBuilderAddActionCondition": "添加仅限此动作的条件",
  "settings.ruleBuilderAddAction": "添加动作",
  "settings.ruleBuilderProblemActionRequired": "请选择动作。",
  "settings.ruleBuilderFact": "事实",
  "settings.ruleBuilderFactPlaceholder": "选择事实",
  "settings.ruleBuilderOperator": "比较",
  "settings.ruleBuilderValue": "值",
  "settings.ruleBuilderDays": "天数",
  "settings.lifecycleBuilderActionsHelp":
    "动作会依列出的顺序执行。选择某个动作后，无法与其搭配的动作会禁用。",
  "settings.ruleBuilderOutputConflict": "无法与{{outputs}}一起使用。",
  "settings.ruleBuilderQualityProfilePlaceholder": "选择质量配置文件",
  "settings.ruleBuilderUserPlaceholder": "选择用户",
  "settings.ruleBuilderListPlaceholder": "选择列表",
  "settings.lifecycleBuilderLibraryPlaceholder": "选择媒体库",
  "settings.lifecycleBuilderRootPlaceholder": "选择根文件夹",
  "settings.ruleBuilderTagsPlaceholder": "选择标签",
  "settings.ruleBuilderNoTags": "尚未创建任何标签。",
  "settings.ruleBuilderActionChoice": "选项",
  "settings.ruleBuilderActionChoicePlaceholder": "选择选项",
  "settings.ruleBuilderProblemActionChoiceRequired": "请为此动作选择一个选项。",
  "settings.ruleBuilderTranscodeProfilePlaceholder": "选择转码配置",
  "settings.ruleBuilderNoTranscodeProfiles": "尚未创建任何转码配置。",
  "settings.lifecycleSequenceStepTranscodeKeep": "转码并保留原始文件",
  "settings.lifecycleSequenceStepTranscodeReplace": "转码并替换原始文件",
  "settings.lifecycleExecutionReason.transcodeProfileUnresolved":
    "已暂缓：没有名称与此规则所给名称相同的转码配置。",
  "settings.lifecycleExecutionReason.transcodeRefused":
    "已暂缓：有文件无法加入转码队列。文件保持原样，此步骤会重试。",
  "error.reason.LIFECYCLE_TRANSCODE_PROFILE_NOT_FOUND":
    "没有名称与此规则所给名称相同的转码配置。",
  "settings.refLifecycleFileTranscoded": "当此文件由 Scryer 转码生成时为真",
  "settings.refLifecycleFileTranscodeProfile":
    "生成此文件的转码配置名称；文件未经转码时不存在",
  "settings.refLifecycleFileSource":
    "生成此文件的源文件信息；未经转码的文件即为文件本身",
  "settings.refLifecycleSectionFileSource":
    "— input.facts.files 中每个文件的来源",
  "settings.refLifecycleSectionObsFileSource":
    "— input.observations.files.value 中每个文件的来源",
  "settings.ruleBuilderOpIsTrue": "为真",
  "settings.ruleBuilderOpIsFalse": "为假",
  "settings.ruleBuilderOpEquals": "等于",
  "settings.ruleBuilderOpNotEquals": "不等于",
  "settings.ruleBuilderOpGreaterThan": "大于",
  "settings.ruleBuilderOpGreaterOrEqual": "至少",
  "settings.ruleBuilderOpLessThan": "小于",
  "settings.ruleBuilderOpLessOrEqual": "至多",
  "settings.ruleBuilderOpContains": "包含",
  "settings.ruleBuilderOpNotContains": "不包含",
  "settings.ruleBuilderOpIsEmpty": "为空",
  "settings.ruleBuilderOpIsNotEmpty": "不为空",
  "settings.ruleBuilderOpMoreThanDaysAgo": "超过 N 天前",
  "settings.ruleBuilderOpLessThanDaysAgo": "不到 N 天前",
  "settings.ruleBuilderOpHasValue": "有值",
  "settings.ruleBuilderOpHasNoValue": "没有值",
  "settings.ruleBuilderProblemNoConditions": "请至少添加一个条件。",
  "settings.ruleBuilderOpIsOneOf": "是以下其中之一",
  "settings.ruleBuilderOpIsNotOneOf": "不是以下任何一个",
  "settings.ruleBuilderOpContainsAny": "包含以下任何一个",
  "settings.ruleBuilderOpContainsNone": "不包含以下任何一个",
  "settings.ruleBuilderValues": "值",
  "settings.ruleBuilderValuesPerLine": "每行一个值",
  "settings.ruleBuilderProblemNoOutputs": "请至少选择一个结果。",
  "settings.ruleBuilderProblemFactRequired": "请选择事实。",
  "settings.ruleBuilderProblemFactUnknown": "此规则无法使用这项事实。",
  "settings.ruleBuilderProblemOperatorInvalid": "请为这项事实选择比较方式。",
  "settings.ruleBuilderProblemValueRequired": "请输入值。",
  "settings.ruleBuilderProblemValueNotNumber": "请输入数字。",
  "settings.ruleBuilderProblemValueNotDays": "请输入整数天数，最多 100000。",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "此值包含规则无法容纳的字符。",
  "settings.ruleBuilderProblemValueDuplicate": "每个项目只能列出一次。",
  "settings.ruleBuilderProblemOutputNotInScope": "此规则无法使用这个选项。",
  "settings.ruleBuilderProblemOutputsConflict":
    "这个选项无法与另一个已选选项一起使用。",
  "settings.ruleBuilderProblemOutputRequired":
    "请从以下选择一个：{{outputs}}。",
  "settings.ruleBuilderProblemValueNotWhole": "请输入整数。",
  "settings.ruleBuilderProblemValueOutOfRange": "此数字超出允许范围。",
  "settings.ruleBuilderProblemValueNotOffered": "请选择其中一个提供的值。",
  "settings.ruleBuilderProblemValueInvalid": "此值包含此处不允许的字符。",
  "settings.ruleBuilderProblemValueTooLong": "此值太长。",
  "settings.ruleBuilderProblemValueTooMany": "此列表的项目太多。",
  "settings.ruleBuilderProblemOutputUnknown":
    "此规则包含此版本无法辨识的选项。",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "这个选项也需要：{{outputs}}。",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "已不再提供：{{values}}。在您选择其他值之前，规则会保留这个值。",
  "settings.ruleBuilderSchemaLoading":
    "正在加载简易编辑器，期间可使用 Rego 编辑器。",
  "settings.ruleBuilderSchemaFailed":
    "无法加载简易编辑器。请以 Rego 编辑规则，或重新开启页面再试一次。",
  "settings.scoringBuilderOutputs": "分数",
  "settings.scoringBuilderOutputsHelp":
    "选择一项：为发布版加分，或封锁此发布版。代码会在决策记录中标示此分数项目。",
  "settings.scoringBuilderAdjustScore": "调整分数",
  "settings.scoringBuilderBlock": "封锁发布版",
  "settings.scoringBuilderCode": "代码",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "点数",
  "settings.requestBuilderOutputs": "决定与变更",
  "settings.requestBuilderOutputsHelp":
    "最多选择一个投票：批准、拒绝，或保留审核。规则也可以变更批准时写入的内容、添加标签或发送通知，有无投票皆可。原因代码可搭配以上任何一项。",
  "settings.requestBuilderMonitorPlaceholder": "选择监控方式",
  "settings.requestBuilderLanguagesPlaceholder": "选择语言",
  "settings.requestDeclaredActionsTitle": "此规则能做什么",
  "settings.requestDeclaredActionsNone": "未宣告任何内容",
  "settings.requestRuleWarningsTitle": "警告",
  "settings.requestRuleWarningLocation": "第 {{line}} 行，第 {{column}} 栏：",
  "settings.requestBuilderOriginManual": "手动请求",
  "settings.requestBuilderOriginPublicList": "来自公开列表",
  "settings.requestBuilderOriginPersonalList": "来自个人列表",
  "settings.lifecycleDeclaredActionsNone": "没有操作",
  "settings.lifecycleDecidedActionsNone": "没有操作",
  "settings.lifecycleRuleWarningsTitle": "警告",
  "settings.lifecycleRuleWarningLocation": "第 {{line}} 行，第 {{column}} 栏：",
  "settings.refLifecycleOutputFlagHeads":
    "不带值的操作是布尔值：以 if 定义，主体成立时即套用。作品层级：unmonitor、monitor、search、fetch_subtitles、delete_files 与 delete_title。剧集的单一季：monitor_season、unmonitor_season、delete_season_files 与 fetch_season_subtitles。单一单集：monitor_episode、unmonitor_episode、delete_episode_files 与 fetch_episode_subtitles。",
  "settings.refLifecycleOutputValueHeads":
    "带值的操作以 := 指派字面值。set_quality_profile、move_to_library、move_to_root、notify、notify_season 与 notify_episode 接受字符串；add_tags 与 remove_tags 接受字符串列表。else 链可在字面值之间选择；计算出的值会被拒绝。",
  "settings.refLifecycleOutputHelpers":
    "其他任何规则名称都是您自己的辅助规则，只有在操作、unknown 或 reasons 使用它时才有作用。",
  "settings.refLifecycleActionsTitle": "操作",
  "settings.refLifecycleActionsOrder":
    "无论源代码中的顺序为何，Scryer 都依此顺序套用对象的操作：{{order}}。",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp) 回传 RFC3339 时间戳记与评估时间之间的完整天数，因此 days_since(input.facts.added_at) > 180 表示加入已超过 180 天。",
  "settings.refLifecycleActionsNotify":
    "notify 会在规则的其他操作确实变更了某些内容后发送一次消息；若 notify 是规则唯一的操作，则立即发送。若每个操作都已经就绪，则不会发送任何消息。预览与试执行绝不会发送。",
  "settings.refLifecycleActionsConflicts":
    "冲突的操作会附上原因暂缓，而不套用其中任何一项。这包括同一对象的冲突（例如同时 monitor 与 unmonitor，或同一标签既加入又移除），也包括作品与其季或集之间、季与其集之间的冲突（例如监控一部剧集的同时删除其中一季的文件）。",
  "settings.refLifecycleTagActionsTitle": "标签操作",
  "settings.refLifecycleTagActionsNote":
    "add_tags 与 remove_tags 在符合条件的作品上写入用户标签。每个标签都必须存在于管理员在“设置”中维护的标签注册表中，且标签以小写形式保存 — 引用了后续已删除标签的规则将暂缓并显示 tag_not_defined，而不是写入它。",
  "settings.refLifecycleTagOscillationNote":
    "对相同作品上的相同标签写入相反修补程序的两条规则，会以 tag_patch_conflict 暂缓这两个候选项目，而不是让最后执行的规则胜出。添加标签的规则与在稍后执行中移除标签的另一条规则无法以这种方式被捕获：这是一种撰写错误，会使标签永远来回翻转，因此请调整两者的范围使其无法同时符合条件。",
  "settings.lifecycleTemplateGallery": "初学者模板",
  "settings.lifecycleTemplateApply": "使用模板",
  "settings.lifecycleTemplateFacetMovie": "电影",
  "settings.lifecycleTemplateFacetShow": "剧集",
  "settings.lifecycleTemplateGraceBadge": "{{count}} 天宽限期",
  "settings.lifecycleTemplateNoGraceBadge": "无宽限期",
  "settings.lifecycleTemplateNeedsProfileBadge": "指定目标配置文件",
  "settings.lifecycleTemplateDeadWantedTitle": "失效的征求中项目",
  "settings.lifecycleTemplateDeadWantedDescription":
    "您仍在监控但从未取得任何文件的作品。事实是纯值，因此 Scryer 无法获知其监控或文件状态的作品将会暂缓而非符合条件。在 30 天宽限期过后，该范围会被取消监控，而硬盘上既有的任何内容将不受影响。",
  "settings.lifecycleTemplateLibraryAgingTitle": "媒体库老化清理",
  "settings.lifecycleTemplateLibraryAgingDescription":
    '注意：此模板会删除作品及其文件。任何包含文件的项目都会老化淘汰，除非其带有 "keep" 标签。首先会执行 180 天的宽限期，且实例门槛以及此规则本身的授权必须一致同意，然后才会移除任何内容。',
  "settings.lifecycleTemplateAddedLongAgoTitle": "加入已超过 180 天",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "符合加入超过 180 天的作品。范围会取消监控，文件保留。没有记录加入日期的作品不会符合。",
  "settings.lifecycleTemplateOversizedTitle": "超大体积发布版本",
  "settings.lifecycleTemplateOversizedDescription":
    "文件总计超过 40 GB 的作品。将作品移至指定的质量配置文件并重新搜索。保存前，请将“Compact 1080p”预留名称换成您的配置文件之一。",
  "settings.lifecycleTemplateFourKPurgeTitle": "4K 清理",
  "settings.lifecycleTemplateFourKPurgeDescription":
    "任何含有 2160p 文件的作品。7 天宽限期后移至指定的质量配置文件并重新搜索。保存前，请将源代码中的“Compact 1080p”预留名称换成您的配置文件之一。",
  "settings.lifecycleTemplateRequestedExpiryTitle": "请求的媒体到期",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    '注意：此模板会删除作品及其文件。来自请求的作品会在 120 天后淘汰，除非带有 "keep" 标签。',
  "settings.lifecycleTemplateDepartedRequesterTitle": "已离职/离开的请求者",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    '注意：此模板会删除作品及其文件。它比对由指定用户请求的作品 — 在保存前请将 "departed-user" 预留位置改为您指定的用户名，否则将不符合任何内容。',
  "settings.lifecycleTemplateSystemAddedTitle": "系统添加清理",
  "settings.lifecycleTemplateSystemAddedDescription":
    "由扫描发现而非由人员手动添加且包含文件的作品。在 60 天过后，该范围会被取消监控，文件则保留在原处。",
  "settings.lifecycleTemplateWatchedRequestedTitle": "所有发起请求者皆已观看",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "注意：此模板会删除作品及其文件。在 30 天宽限期过后，比对每位请求者皆已播放过的被请求电影。仅限电影：Scryer 针对每部电影与每一集单集记录播放次数，从不按整部剧集记录，因此剧集将暂缓而非符合条件。当请求者没有关联的媒体服务器账号，或上次信号同步超过 48 小时前时，它也会暂缓 — 不完整的观看状况不足以作为删除的依据。",
  "settings.lifecycleTemplateExpiredLeasesTitle": "已过期的请求租约",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "注意：此模板会删除作品及其文件。在 7 天宽限期过后，它会比对请求租约皆已到期的作品。尚未开始的租约（作品尚未导入）以及从未有租约的作品都将不受影响。",
  "settings.lifecycleTemplateNoProfileTitle": "无质量配置文件",
  "settings.lifecycleTemplateNoProfileDescription":
    "未指派质量配置文件的作品。加上 needs-review 标签，让人员选择配置文件；其他不做任何变更。",
  "settings.lifecycleTemplateNewestEpisodesTitle": "保留最新下载的 3 集单集",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "注意：此单集范围模板会取消监控并删除依播出日期排名在最新三集之外的已下载单集。特别篇、未来单集、遗失的文件与未确定的日期不会获得排名，因此不会符合条件。受保护的单集仍会占据前三名的名额。",
  "settings.lifecycleTemplateNewestSeasonsTitle": "保留最新下载的 2 季",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "注意：此季度范围模板会依各季最新符合资格的已下载单集，取消监控并删除排名在最新两季之外的季度文件。特别篇、未来单集、遗失的文件与未确定的日期不会获得排名；受保护的季度仍会占据名额。",
  "settings.lifecycleTemplateLeftEveryListTitle": "已离开所有列表",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "所有列表（公开或个人）都已移除的作品，在每次离开都已处理且最后一次离开超过 30 天后。范围内的项目会取消监控，文件保留原位。",
  "settings.lifecycleTemplateListAddedUnwatchedTitle": "由列表加入且从未观看",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "为列表在 90 天前加入且无人播放过的作品加上 needs-review 标签。只要观看信息不完整就暂缓。不会删除任何东西。",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "请求者看到 80% 时监控下一季",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "当请求者看完上一季已播出集数的 80%（例如 10 集中的第 8 集）时，监控下一季，这也会搜索该季。这会在请求者开始播放该集后约 15 分钟内发生。只需请求第一季，之后每一季会随观看进度跟进。请求者已看完的季不受影响。观看信息不完整时会保留。不会删除任何内容。",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle": "Pulsarr：试播集滚动",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "适用于以“试播集”监控类型添加的节目。只要有观看者开始播放试播集，第 1 季其余集数就会被监控；之后当有观看者看到前一季倒数第二集时，就会监控下一季。监控季也会搜索该季。这会在该集开始播放后约 15 分钟内发生。已有人看完的季不受影响。观看信息不完整时会保留。不会删除任何内容。",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr：第一季滚动",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "适用于以“第一季”监控类型添加的节目。当有观看者看到前一季倒数第二集时，就会监控下一季，这也会搜索该季。这会在该集开始播放后约 15 分钟内发生。已完整监控或已有人看完的季不受影响。观看信息不完整时会保留。不会删除任何内容。",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr：每季首集滚动",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "适用于以“每季第一集”监控类型添加的节目。只要有观看者开始播放某季的第一集，该季其余集数就会被监控，这也会搜索该季。这会在该集开始播放后约 15 分钟内发生。已有人看完的季不受影响。观看信息不完整时会保留。不会删除任何内容。",
  "lists.providerSettings.heading": "提供方设置",
  "lists.providerSettings.copy": "此服务器上该提供方的所有列表共用这些设置。",
  "lists.providerSettings.required": "必填",
  "lists.providerSettings.secretStored": "已保存",
  "lists.providerSettings.secretEmpty": "未设置",
  "lists.providerSettings.secretPlaceholder": "留空以保留已保存的值",
  "lists.providerSettings.clearSecret": "清除",
  "lists.providerSettings.keepSecret": "保留",
  "lists.providerSettings.save": "保存设置",
  "lists.providerSettings.saved": "提供方设置已保存。",
  "title.listProvenance.added": "由列表 {{name}} 添加",
  "title.listProvenance.left": "已离开列表 {{name}}",
  "script.editor.jobNamePlaceholder": "例如：每晚清理",
  "script.editor.inline": "内嵌",
  "script.editor.interpreter": "解释器",
  "script.editor.interpreterHelp":
    "执行脚本的解释器。请在“设置 > 脚本”中设置解释器路径。",
  "script.editor.interpreterNotFound":
    "在此主机上未找到 {{command}}，因此此脚本无法运行。请安装它，或在“设置 > 脚本”中设置其路径。",
  "script.editor.interpreterUnsupported":
    "{{language}} 脚本无法在此操作系统上运行。",
  "script.editor.format": "格式化缩排",
  "script.editor.formatHelp": "使用所选语言重新缩排脚本（Shift+Alt+F）。",
  "script.editor.assistanceHint":
    "Ctrl+Space：建议 · Tab：缩排 · Shift+Alt+F：格式化缩排",
  "script.editor.injectedVariable": "Scryer 环境变量",
  "script.editor.snippet": "语言代码片段",
  "script.editor.env.SCRYER_METADATA":
    "描述此导入或计划工作的 JSON 中继数据。请从环境中读取并以 JSON 解析。",
  "script.editor.env.SCRYER_EVENT":
    "启动脚本的事件：post_import 或 scheduled_job。",
  "script.editor.env.SCRYER_FILE_PATH": "导入媒体文件的完整路径。",
  "script.editor.env.SCRYER_FACET":
    "导入作品的媒体类别：movie、series 或 anime。",
  "script.editor.env.SCRYER_TITLE_NAME": "导入作品的名称。",
  "script.editor.env.SCRYER_TITLE_ID": "导入作品的 Scryer 标识符。",
  "script.editor.env.SCRYER_JOB_ID": "计划工作的 Scryer 标识符。",
  "script.editor.env.SCRYER_JOB_NAME": "计划工作的名称。",
  "script.editor.env.SCRYER_RUN_ID": "此次计划工作执行的标识符。",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "此次工作执行的启动方式，例如 manual、startup 或 schedule。",
  "script.editor.inlineHelp": "脚本会以上方选择的语言执行。",
  "script.editor.filePathHelp": "Scryer 主机上脚本的绝对路径。",
  "script.editor.selectFile": "选择脚本文件",
  "script.editor.fileRequired": "保存前请选择脚本文件。",
  "script.editor.required": "名称与脚本为必填。",
  "script.editor.schedule": "计划",
  "script.language.shell": "Shell",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "输出串流",
  "script.output.filter.combined": "合并",
  "script.output.filter.stdout": "Stdout",
  "script.output.filter.stderr": "Stderr",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "执行方式",
  "script.schedule.kind.manual": "手动",
  "script.schedule.kind.interval": "间隔",
  "script.schedule.kind.daily": "每天",
  "script.schedule.kind.weekly": "每周",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Scryer 启动时也执行",
  "script.schedule.manualHelp": "只有在您选择“立即执行”时才会执行工作。",
  "script.schedule.every": "每",
  "script.schedule.unit": "单位",
  "script.schedule.unit.minutes": "分钟",
  "script.schedule.unit.hours": "小时",
  "script.schedule.unit.days": "天",
  "script.schedule.minimumInterval": "最短间隔为一分钟。",
  "script.schedule.time": "时间",
  "script.schedule.days": "日期",
  "script.schedule.day.monday": "周一",
  "script.schedule.day.tuesday": "周二",
  "script.schedule.day.wednesday": "周三",
  "script.schedule.day.thursday": "周四",
  "script.schedule.day.friday": "周五",
  "script.schedule.day.saturday": "周六",
  "script.schedule.day.sunday": "周日",
  "script.schedule.cronExpression": "Cron 表达式",
  "script.schedule.cronHelp": "五个字段：分、时、日、月、星期。",
  "script.schedule.cronUnreadable": "无法描述此表达式。",
  "script.schedule.invalid": "计划无效",
  "script.schedule.nextRuns": "接下来的执行",
  "script.schedule.describe.everySeconds": "每 {{count}} 秒",
  "script.schedule.describe.everyMinute": "每分钟",
  "script.schedule.describe.everyMinutes": "每 {{count}} 分钟",
  "script.schedule.describe.everyHour": "每小时",
  "script.schedule.describe.everyHours": "每 {{count}} 小时",
  "script.schedule.describe.everyDay": "每天",
  "script.schedule.describe.everyDays": "每 {{count}} 天",
  "script.schedule.describe.daily": "每天 {{time}}",
  "script.schedule.describe.weekly": "{{days}} {{time}}",
  "settings.scriptInterpreters.title": "脚本解释器",
  "settings.scriptInterpreters.description":
    "Scryer 用来执行各语言脚本的程序。字段留空则使用 PATH 中找到的程序。",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "Scryer 容器镜像未附带任何解释器。请安装您需要的解释器，并将这些路径指向它们。",
  "settings.scriptInterpreters.powershellHelp":
    "PowerShell 脚本以 pwsh（即 PowerShell 7）执行。",
  "settings.scriptInterpreters.statusAvailable": "位于 {{path}}",
  "settings.scriptInterpreters.statusNotFound":
    "在此主机上未找到 {{command}}。无法运行此语言的脚本。",
  "settings.scriptInterpreters.statusUnsupported": "在此操作系统上不可用。",
  "settings.scriptInterpreters.containerPythonTitle": "向容器添加 Python",
  "settings.scriptInterpreters.containerPythonSteps":
    "基于 Scryer 镜像构建一个安装了 Python 的镜像，并用它替代原始镜像运行：",
  "settings.scriptInterpreters.containerPythonAfter":
    "之后无需在此设置路径即可找到 Python。脚本导入的任何软件包都必须安装在同一镜像中。",
  "settings.scriptInterpreters.saved": "已保存解释器路径",
  "lists.tab.personal": "个人",
  "lists.accounts.heading": "你的账户",
  "lists.accounts.copy":
    "连接账户以关注你的私密列表和待看列表。只有你能查看你的账户和个人列表。",
  "lists.accounts.connect": "连接",
  "lists.accounts.installProviders":
    "请在下方安装并启用个人列表提供方，然后在此链接您的账号。",
  "lists.plugins.heading": "列表提供方插件",
  "lists.accounts.askForProviders":
    "请管理员安装并启用列表提供方插件，以便您链接账号并追踪私人列表或待看列表。",
  "profile.listAccounts": "个人列表账号",
  "profile.mediaServerAccounts": "媒体服务器账号",
  "lists.accounts.connected": "已连接",
  "lists.accounts.reconnect": "重新连接",
  "lists.accounts.connectAnother": "链接另一个账号",
  "lists.accounts.connectAnotherHint":
    "提供方会链接当前在该处登录的账号。若要添加其他账号，请在提供方窗口中登录该账号。",
  "lists.accounts.notConnected": "未链接",
  "lists.accounts.needsReconnect": "需要重新链接",
  "lists.accounts.waiting": "在提供方窗口中完成授权。系统会自动检查批准状态。",
  "lists.accounts.key.checking": "正在向提供方检查密钥…",
  "lists.accounts.key.where": "在哪里找到它",
  "lists.accounts.key.private":
    "您的密钥会加密保存在此服务器上，只用于您自己的列表，且不会再次显示。",
  "lists.accounts.key.replace": "保存新密钥会取代此账号已保存的密钥。",
  "lists.accounts.key.approval": "密钥被接受后，会开启提供方窗口让您批准链接。",
  "lists.accounts.key.missing": "请先输入您的密钥。",
  "lists.accounts.linkFailed": "账户连接失败。请重新开始连接。",
  "lists.accounts.pollRetrying":
    "暂时无法检查授权状态。将持续重试，直到会话过期。",
  "lists.accounts.originNotAllowed":
    "无法从此地址连接账户。如果通过已发布的容器端口、反向代理或主机名访问 Scryer，请管理员设置 Scryer 的公开 URL；否则请通过 localhost 或 Scryer 监听的地址打开。",
  "lists.accounts.linkExpired": "此账户连接会话已过期。请从列表页面重新连接。",
  "lists.accounts.popupBlocked": "请允许弹出窗口以批准此账户，然后重新连接。",
  "lists.accounts.finishing": "正在完成账户连接…",
  "lists.accounts.linked": "账户已连接。",
  "lists.accounts.returnToLists": "返回个人列表",
  "lists.accounts.unlink": "解除账户连接",
  "lists.accounts.confirmUnlink": "确认解除连接",
  "lists.accounts.unlinkHelp":
    "解除连接会移除使用此账户的订阅。你的媒体库文件将被保留。",
  "lists.accounts.unlinked": "账户连接已解除。",
  "lists.providerApps.heading": "自定义 OAuth",
  "lists.providerApps.copy":
    "默认项目应用无需注册即可使用。你也可以注册自己的 Trakt、AniList 或 MyAnimeList 应用，从此实例直接连接。",
  "lists.providerApps.simklDefault": "Simkl 使用默认项目应用。",
  "lists.providerApps.useOwn": "使用自己的提供方应用",
  "lists.providerApps.clientId": "客户端 ID",
  "lists.providerApps.clientSecret": "客户端密钥",
  "lists.providerApps.traktSecretHint":
    "Trakt 可不填。Trakt 使用 PKCE 让成员登录；只有旧版 Trakt 应用才需要密钥。",
  "lists.providerApps.redirectUri": "重定向 URI",
  "lists.providerApps.redirectHelp":
    "在提供方注册此实例的 /lists/oauth/callback URL。将密钥留空可保留已保存的值。",
  "episodeAssign.action": "重新分配",
  "episodeAssign.dialogTitle": "分配到剧集",
  "episodeAssign.dialogDescription":
    "选择 {{name}} 所属的剧集。Scryer 会按该剧集重命名文件，并将其移动到位。",
  "episodeAssign.pendingDescription":
    "Scryer 无法判断 {{name}} 是哪一集。选择剧集后，Scryer 会将其导入到该剧集。",
  "episodeAssign.unnamed": "此文件",
  "episodeAssign.targetLabel": "剧集",
  "episodeAssign.loadingEpisodes": "正在加载剧集…",
  "episodeAssign.loadFailed": "无法加载剧集。",
  "episodeAssign.unchanged": "该文件已分配到此剧集。",
  "episodeAssign.suggested": "建议",
  "episodeAssign.apply": "分配并重命名",
  "episodeAssign.originalReleaseName": "原始发布名称",
  "episodeAssign.applying": "正在分配…",
  "episodeAssign.replaceTitle": "此剧集已有文件",
  "episodeAssign.replaceDescription":
    "分配此文件后，它将成为该剧集的主文件。当前文件会作为附加文件保留在磁盘上。",
  "episodeAssign.replaceApply": "替换并分配",
  "episodeAssign.success": "文件已分配并重命名。",
  "episodeAssign.failed": "无法分配文件。",
  "episodeAssign.seasonGroup": "第 {{season}} 季",
  "episodeAssign.filterPlaceholder": "筛选剧集…",
  "episodeAssign.filterLabel": "筛选剧集",
  "episodeAssign.listLabel": "剧集",
  "episodeAssign.noMatches": "没有匹配的剧集。",
  "episodeAssign.selectPlaceholder": "选择剧集…",
  "episodeAssign.refusal.noEpisodes": "请至少选择一集。",
  "episodeAssign.refusal.outsideTitle": "该剧集属于其他作品。",
  "episodeAssign.refusal.primaryConflict": "此剧集已有主文件。",
  "episodeAssign.refusal.notEpisodic": "只有剧集和动漫文件可以分配到剧集。",
  "episodeAssign.refusal.unsupportedFile":
    "此文件无法在剧集之间移动。系列电影文件和光盘镜像会保留在原位。",
  "episodeAssign.refusal.destinationOccupied":
    "此剧集生成的名称已被另一个文件占用。请移动或移除该文件后重试。",
  "episodeAssign.refusal.renameRefused":
    "Scryer 无法为此剧集命名文件。请检查该作品的媒体库文件夹和命名模板。",
  "episodeAssign.refusal.renameFailed":
    "将文件移动到新名称失败。文件及其剧集保持原样。",
  "pendingImports.reason.anime_numbering_ambiguous": "剧集编号不明确",
  "pendingImports.reason.library_layout_choice_required":
    "这些文件可能依照官方季别或社区季别",
  "pendingImports.layoutChoice.official": "文件使用官方季别",
  "pendingImports.layoutChoice.community": "文件使用社区季别",
  "pendingImports.layoutChoice.failed": "无法保存媒体库编号。",
  "settings.lifecycleExecutionReason.playbackHold":
    "已暂缓：此作品正在媒体服务器上播放。",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "已暂缓：无法向媒体服务器确认是否正在播放。",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "已暂缓：媒体服务器显示有比已存观看记录更新的播放。",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "已暂缓：媒体服务器的历史记录显示有观看记录未计入的账户播放。",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "已暂缓：执行前媒体服务器无法确认观看记录。",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "已暂缓：已连接的媒体服务器没有匹配的项目，执行前无法确认观看记录。",
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "此规则会删除，但没有设置每次执行的作品数上限，因此其动作不会执行。它仍会评估并可预览；设置上限后即可执行动作。",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "已暂缓：自上次读取最爱以来，媒体服务器上有账号将此项目，或所检查集数的剧集或季，标为最爱。",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "已暂缓：动作执行前，规则已禁用、改为试执行或解除启用，或其安全闸门已关闭。",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "未执行：动作前重新检查时，作品已不再符合规则。",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "已暂缓：动作前重新检查时，规则无法做出决定。下次执行时会再检查。",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "已暂缓：此作品正在抓取、下载或导入。",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "已暂缓：Scryer 无法确定此作品是否正在抓取、下载或导入。",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "已暂缓：保存空间清理正在删除文件。动作会等待其完成。",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "已暂缓：此动作无法用于此对象，例如对一季或一集执行整部作品的动作。",
  "settings.lifecycleExecutionReason.titleMissing":
    "此作品已不在媒体库中，因此未执行任何动作。",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "已暂缓：此作品的文件正在移动或重新命名。完成后才会执行动作。",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "由先前一次已用完动作步骤的执行暂缓。现在的执行已没有此限制；动作会在下次执行时进行。",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "已暂缓：本次执行中删除多次失败，其余删除会等到下次执行。",
  "settings.lifecycleExecutionReason.actionSucceeded": "动作已完成。",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "无需变更：作品已是动作会使其成为的状态。",
  "settings.lifecycleExecutionReason.retryPending":
    "动作因可能暂时的原因失败，将会重试。",
  "settings.lifecycleExecutionReason.actionFailed":
    "动作失败且不会重试。错误记录在动作历史中。",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "动作在完成前中断，例如 Scryer 重新启动时。它已释出以便再次执行。",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "已暂缓：部分文件无法对应到此季或此集的集数，因此删除并不安全。",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "已暂缓：此规则设置的质量配置文件已不再对应唯一一个配置文件。它已被重新命名或移除，或有两个配置文件同名。",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "已暂缓：为此对象决定的动作无法一起执行，例如加入又移除同一个标签。",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "已暂缓：动作前重新检查时，规则决定了不同的动作。下次评估会取代此候选项目。",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "已暂缓：此候选项目带有规则当前源代码已不再宣告的动作，因此永远不会执行。",
  "settings.lifecycleRuleMaxTitlesPerRun": "每次执行的作品数",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "此规则在一次执行中最多处理的作品数。会删除文件或作品的规则必须设置此上限。",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "不限制",
  "settings.lifecycleRuleLoadRefused": "此规则以当前保存的形式无法执行。",
  "settings.lifecycleSequenceStepMonitor": "监控",
  "settings.lifecycleSequenceStepFetchSubtitles": "取得字幕",
  "settings.lifecycleSequenceStepMoveToLibrary": "移至媒体库",
  "settings.lifecycleSequenceStepMoveToRoot": "移至根文件夹",
  "settings.notificationEvent.lifecycleRuleNotified": "生命周期规则通知",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "已暂缓：此规则写入的标签已不在“设置 › 标签”中定义。",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "已暂缓：另一条规则会加入此规则移除的标签，或移除此规则加入的标签。",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "已暂缓：另一条规则最近对此作品的监控做了相反的变更。",
  "settings.lifecycleExecutionReason.actionsConflict":
    "已暂缓：规则决定的动作无法一起执行，因此未套用任何变更。",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "已暂缓：此移动指定的媒体库已无法对应到唯一一个媒体库。",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "已暂缓：此移动指定的媒体库存放的是另一种作品。",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "已暂缓：此移动指定的根文件夹不属于作品的媒体库。",
  "settings.lifecycleExecutionReason.moveRefused":
    "已暂缓：移动遭拒，或其计画已过时。文件保留在原处，移动会重试。",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "未执行：做出决定时针对的质量配置文件已不再属于该作品。它已被移除或关闭。",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "无法为添加的质量配置文件删除一季或一集的文件。只能删除该配置文件中整部作品的文件。",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "移动计画在开始前已变更。下一轮会重新规划。",
  "settings.lifecycleExecutionCause.blockedItems":
    "部分文件需要做出决定后才能移动。",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "目的地没有足够空间容纳这些文件。",
  "error.ruleActionRequired":
    "请至少定义一个动作，例如 unmonitor、delete_files 或 add_tags，让此规则能有所作为。",
  "error.ruleActionHeadFunction": "动作不能写成函数，请改写成规则。",
  "error.ruleMixesReportAndRequestHeads":
    "一条规则只能决定媒体请求或不良文件报告，不能两者兼具。请将报告规则头（mark_bad、reject_report）移到独立的规则中。",
  "error.ruleForeignDataReference":
    "此规则读取了自身套件以外的 data，请改用 input。",
  "error.ruleWithTargetNotAllowed":
    '此规则不能以 "with" 取代 {{path}}。其决定必须基于 Scryer 实际观察到的内容。',
  "error.ruleHeadDefinedAsFunction":
    "{{path}} 对 Scryer 有特定意义，不能写成函数。请改写为规则。",
  "error.ruleQualityProfileUnknown":
    "没有质量配置文件使用此名称，因此规则无法套用。",
  "error.ruleQualityProfileAmbiguous":
    "有多个质量配置文件使用此名称。请重新命名其中一个，让规则只指向单一配置文件。",
  "error.ruleAddedQualityProfileUnknown":
    "此规则适用的媒体库都没有添加使用此名称的质量配置文件，因此规则无法将其关闭。",
  "error.ruleAddedQualityProfileAmbiguous":
    "此规则适用的某个媒体库添加了多个使用此名称的质量配置文件。请重命名其中一个，使规则只指向一个配置文件。",
  "error.ruleMonitorUnsupported": "此规则适用的媒体库都不接受这种监看类型。",
  "error.ruleAudioLanguageUnknown": "Scryer 不认得此音讯语言。",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "请设置每次执行的作品数。此规则的以下动作需要它：{{actions}}。",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "规则未定义任何动作，因此永远不会有作为。",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "此移动指定的媒体库存放的作品种类与规则的媒体库不同。",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND": "此移动指定的媒体库不存在。",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "此移动指定的根文件夹不是已设置的媒体库根目录。",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "规则对此对象既未给出决定，也未报告错误。",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "此规则设置的质量配置文件不存在。",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "每次执行的作品数至少须为 1。",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "请设置每次执行的作品数：此规则可以删除。",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "另一次保存已先变更此规则。未保存任何内容；请重新加载规则后再试。",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "此规则保存于规则宣告自身动作之前，因此永远不会执行。请取代其源代码以再次执行。",
  "settings.refLifecycleFactsWatchedByAnyone":
    "已连接媒体服务器上的任何账户是否播放过该项目,无论是否关联 Scryer;不指明具体是谁",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "已连接媒体服务器上的任何账户最后一次播放该项目的时间",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "当已启用媒体服务器上的任何账户播放过它时为 true,无论该账户是否关联到 Scryer 用户;对于季和剧集,任何已播出的单集都算。在过去 48 小时内的同步读取每个已启用连接上的所有账户之前,以原因 audience_not_read 视为未知;观看事实未知时,以常规原因视为未知。",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "任何账户最近一次播放的 RFC3339 时间戳;无人播放时以原因 never_watched 缺失,播放没有记录时间时以原因 play_time_missing(季和剧集为 episode_play_time_missing)未知,尚未读取所有账户时以 audience_not_read 未知",
  "settings.lifecyclePreviewFacts": "规则读取的事实",
  "uiText.tables": "数据表",
  "uiText.table": "数据表",
  "uiText.rows": "列",
  "uiText.restoreWarnings": "还原警告",
  "uiText.libraryTitle": "媒体库作品",
  "uiText.sizeGiBOptional": "大小（GiB，选填）",
  "uiText.inputsChangedResultIsStale": "输入已变更；结果已过时。",
  "uiText.incompleteScoringPreview": "评分预览不完整",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "此结果包含评估错误，因此无法判断是否允许下载。",
  "uiText.profile": "配置文件：",
  "uiText.context": "情境：",
  "uiText.tags": "标签：",
  "uiText.evaluationErrors": "评估错误",
  "uiText.createAnIntegrationAPIKeyInWeaver": "在 Weaver 中创建集成 API 密钥：",
  "uiText.openWeaverSecuritySettings": "开启 Weaver 安全性设置",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "请完成上方的 Weaver URL 以产生链接。",
  "settings.weaverLinkTitle": "与 Weaver 的连接",
  "settings.weaverLinkConnect": "连接到 Weaver",
  "settings.weaverLinkConnectAgain": "重新连接",
  "settings.weaverLinkDisconnect": "断开连接",
  "settings.weaverLinkLinkedAt": "已于 {{date}} 连接",
  "settings.weaverLinkScopeRead": "只读",
  "settings.weaverLinkScopeControl": "管理下载",
  "settings.weaverLinkScopeAdmin": "完全访问",
  "settings.weaverLinkSaveFirst": "连接前请先保存客户端。",
  "settings.weaverLinkConnected": "已连接到 Weaver。",
  "settings.weaverLinkDisconnected": "已断开与 Weaver 的连接。",
  "settings.downloadClientWeaverBrowserUrl": "浏览器中的 Weaver 地址",
  "settings.downloadClientWeaverBrowserUrlHelp":
    "如果您的浏览器访问 Weaver 的地址与 Scryer 不同，请在此设置。留空则使用上面的地址。",
  "uiText.discoveringProwlarrIndexers": "正在探索 Prowlarr 索引器…",
  "uiText.sponsor": "赞助",
  "uiText.social": "社区",
  "uiText.kbps": "kbps",
  "uiText.forced": "[强制]",
  "uiText.default": "[默认]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "将文件比对到集数或系列电影：",
  "uiText.openDownloadClientsSettings": "开启下载客户端设置",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "此下载包含压缩包。请先解压缩再对应媒体文件。",
  "uiText.extractArchivesPreview": "解压缩并预览",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "此下载中的视频文件没有可辨识的扩展名。",
  "uiText.queueing": "正在加入队列...",
  "uiText.more": "更多",
  "uiText.noSubs": "无字幕",
  "uiText.mON": "监控",
  "uiText.oAuthApplications": "OAuth 应用程序",
  "uiText.jellyfinPluginOAuth": "Jellyfin 插件 OAuth",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "为 Jellyfin 插件创建独立的 OAuth 客户端。这不需要 Jellyfin 媒体服务器连接或账号链接。",
  "uiText.oAuthClient": "OAuth 客户端：",
  "uiText.automaticAccountLinking": "自动账号链接：",
  "uiText.accountLinkingCannotUseThisPublicURL": "账号链接无法使用此公开 URL：",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "插件仍可登录；在修正此问题前，它只会授予媒体库访问权。",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "有多个 OAuth 客户端注册为 Jellyfin 插件。在插件登录前请只保留一个，删除其余的。",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "此客户端没有注册回调 URL。请编辑它以添加插件回调。",
  "uiText.publicJellyfinBaseURL": "公开的 Jellyfin 基础 URL",
  "uiText.createJellyfinPluginClient": "创建 Jellyfin 插件客户端",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Jellyfin 插件 OAuth 客户端核对待处理",
  "uiText.retryClientList": "重试客户端列表",
  "uiText.managedApplications": "受管理的应用程序",
  "uiText.managedByScryer": "由 Scryer 管理",
  "uiText.customApplications": "自订应用程序",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "未注册任何自订 OAuth 应用程序。",
  "uiText.displayName": "显示名称",
  "uiText.hTTPSCallbackURLs": "HTTPS 回调 URL",
  "uiText.oneExactHTTPSURLPerLine": "每行一个完整的 HTTPS URL。",
  "uiText.multiFactorAuthentication": "多重要素验证",
  "uiText.local": "· 本地",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "选择的 Emby Connect 用户必须是本地管理员才能进行设置。",
  "uiText.embyConnectUsernameOrEmail": "Emby Connect 用户名或电子邮件",
  "uiText.embyServer": "Emby 服务器",
  "uiText.remote": "· 远程",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "允许用户通过 Emby Connect 登录",
  "uiText.testConnect": "测试 Connect",
  "uiText.defaultPermissions": "默认权限",
  "uiText.allowed": "允许",
  "uiText.denied": "拒绝",
  "uiText.aPIKeys": "API 密钥",
  "uiText.copyThisKeyNow": "请立即复制此密钥",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "为了您的安全，Scryer 不会再次显示它。",
  "uiText.copyKey": "复制密钥",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "当前的安全性政策已禁用 API 密钥创建。",
  "uiText.loadingAPIKeys": "正在加载 API 密钥…",
  "uiText.noAPIKeysYet": "尚无 API 密钥。",
  "uiText.expires": "到期",
  "uiText.sponsorButton": "赞助按钮",
  "uiText.showTheSponsorLinkInTheNavigationFooter": "在导览页脚显示赞助链接。",
  "uiText.connectedApps": "已链接的应用程序",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "获授权以您的身分访问 Scryer 的 OAuth 集成。",
  "uiText.noConnectedApps": "没有已链接的应用程序。",
  "uiText.authorized": "授权时间：",
  "uiText.lastUsed": "上次使用：",
  "uiText.revoke": "撤销",
  "uiText.linkEmbyAccount": "链接 Emby 账号",
  "uiText.verifyAccountSecurity": "验证账号安全性",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "管理通行密钥、TOTP 或恢复代码前，请先验证当前的一项验证要素。",
  "uiText.tOTPOrRecoveryCode": "TOTP 或恢复代码",
  "uiText.verifyPassword": "验证密码",
  "uiText.verifyWithPasskey": "以通行密钥验证",
  "uiText.verifyCode": "验证代码",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "此账号没有可用的重新验证要素。请退出登录后重新登录，再重试账号安全性变更。",
  "uiText.managedByThePackAuthor": "由规则包作者管理。",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "若要通知媒体服务器（例如 Jellyfin），请先创建",
  "uiText.mediaServerConnection": "媒体服务器连接",
  "uiText.enterDetailsManually": "手动输入详细数据",
  "uiText.bundle": "套件",
  "uiText.filesystem": "文件系统",
  "uiText.serviceHealth": "服务健康状态",
  "uiText.datastore": "数据存储",
  "uiText.migration": "移转",
  "uiText.indexerStatsLast24h": "索引器统计（过去 24 小时）",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "计数涵盖 Scryer 发送的请求。Prowlarr 子项计数不包含 Prowlarr 内部发出的请求。",
  "uiText.lastQuery": "上次查询：",
  "uiText.observedCallsToday": "今日观察到的呼叫：",
  "uiText.since": "(自",
  "uiText.observedSince": "观察起始",
  "uiText.searchRuns": "搜索执行：",
  "uiText.failed": "失败)",
  "uiText.providerAPIUsage": "提供方 API 用量：",
  "uiText.providerGrabUsage": "提供方抓取用量：",
  "uiText.noIndexerActivityInTheLast24Hours": "过去 24 小时没有索引器活动。",
  "uiText.eventsLoaded": "个事件已加载",
  "uiText.movie": "电影",
  "uiText.wantedItem": "待寻项目",
  "uiText.confirmItSYou": "确认是您本人",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "完成一项已注册的验证要素以完成登录。",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead": "改用验证器或恢复代码",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "无法使用通行密钥？请联络管理员以恢复您的账号。",
  "uiText.backToSignIn": "返回登录",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "使用通行密钥或验证器应用程序保护您的账号。",
  "uiText.createAPasskey": "创建通行密钥",
  "uiText.useAnAuthenticatorAppInstead": "改用验证器应用程序",
  "uiText.keepMeSignedIn": "保持登录",
  "uiText.signInWithEmby": "以 Emby 登录",
  "uiText.completingAuthorization": "正在完成授权…",
  "uiText.scopes": "范围",
  "uiText.libraryAccess": "媒体库访问权",
  "uiText.jellyfinAccountLinking": "Jellyfin 账号链接",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "未授予账号链接：没有符合条件的 Jellyfin 连接。",
  "uiText.retryValidation": "重试验证",
  "uiText.deny": "拒绝",
  "uiText.isReadyToApply": "已可套用。",
  "uiText.installedRulePacks": "已安装的规则包",
  "uiText.pack": "规则包",
  "uiText.lastUpdated": "上次更新",
  "uiText.autoUpdate": "自动更新",
  "uiText.available": "可用",
  "uiText.updateFailed": "更新失败",
  "uiText.check": "检查",
  "uiText.removedUpstream": "已从上游移除",
  "uiText.serviceIsRestarting": "服务正在重新启动…",
  "uiText.noArt": "无图片",
  "uiText.loadingView": "正在加载检视…",
  "uiText.loadingLibrary": "正在加载媒体库...",
  "uiText.checkingYourTitlesAndLibrarySetup": "正在检查您的作品与媒体库设置。",
  "uiText.currentDownload": "当前下载：",
  "uiText.state": "状态：",
  "uiText.pageNotFound": "找不到页面",
  "uiText.thePageYouRequestedDoesNotExist": "您要求的页面不存在。",
  "uiText.goToHome": "前往首页",
  "uiText.liveServiceOutput": "即时服务输出",
  "uiText.buffered": "已缓冲",
  "uiText.line": "行",
  "uiText.streamLive": "实时",
  "uiText.streamDisconnected": "已断开",
  "uiText.liveTailNotice":
    "实时模式正在显示 {{buffered}} 条已缓冲记录中的最新 {{shown}} 行。暂停或筛选即可查看更多历史记录。",
  "uiText.shown": "已显示 ·",
  "uiText.matching": "符合",
  "uiText.noLogsAvailableYet": "尚无可用的记录。",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "此旧版文字记录行没有 JSON 事件内容。",
  "uiText.aPIExplorerIsUnavailable": "无法使用 API 浏览器。",
  "uiText.home": "首页",
  "uiText.managedTRaSHGuides": "受管理的 TRaSH Guides",
  "uiText.scoreOnlyLocalePackFor": "仅评分的语系规则包，适用于",
  "routeError.notFoundDetail": "您要找的页面不存在或已被移动。",
  "routeError.requestFailed": "请求失败",
  "routeError.serverStatus": "服务器返回错误（{{status}}）。",
  "routeError.somethingWrong": "发生错误",
  "routeError.unexpected": "未预期的错误",
  "routeError.unknownDetail": "加载此页面时发生不明错误。",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "仅为评分预览。这不会保存此规则、允许下载或创建纪录。",
  "rules.previewDraftSafety":
    "仅为评分预览。这不会保存此草稿、允许下载或创建纪录。",
  "uiAttr.18_and_over": "18 岁以上",
  "uiAttr.My_Indexer": "我的索引器",
  "uiAttr.Select_provider": "选择提供方",
  "uiAttr.My_Download_Client": "我的下载客户端",
  "uiAttr.Social_links": "社区链接",
  "uiAttr.Cancel_import": "取消导入",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "这会停止队列中或进行中的导入。来源文件会保留，只会移除暂时的导入输出。",
  "uiAttr.Calendar_monitoring_filter": "日历监控筛选",
  "uiAttr.Calendar_media_types": "日历媒体类型",
  "uiAttr.Refresh_requests": "刷新请求",
  "uiAttr.Request_filters": "请求筛选条件",
  "uiAttr.Level": "层级",
  "uiAttr.Filter_log_text": "筛选记录文字...",
  "uiAttr.App": "应用程序",
  "uiAttr.Replace_in_progress_download": "要取代进行中的下载吗？",
  "uiAttr.API_explorer": "API 浏览器",
  "uiAttr.Search_movies_shows_and_anime": "搜索电影、节目与动漫",
  "uiAttr.Library_title": "媒体库作品",
  "uiAttr.Episode": "集",
  "uiAttr.Unknown": "不明",
  "uiAttr.New_API_key": "添加 API 密钥",
  "uiAttr.e_g_Home_automation": "例如：智慧家庭",
  "uiAttr.Expires": "到期",
  "uiAttr.Revoke_API_key": "要撤销 API 密钥吗？",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL": "复制 Jellyfin 插件回调 URL",
  "uiAttr.Example_integration": "范例集成",
  "uiAttr.Enabled": "已启用",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "禁用会立即撤销此应用程序所有现有的授权与令牌。",
  "uiAttr.Delete_OAuth_application": "要删除 OAuth 应用程序吗？",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "删除此应用程序会立即撤销其现有的 OAuth 授权与令牌。此动作无法恢复。",
  "uiAttr.Copy_OAuth_client_ID": "复制 OAuth 客户端 ID",
  "uiAttr.Current_password": "当前的密码",
  "uiAttr.TOTP_or_recovery_code": "TOTP 或恢复代码",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "仅限具系统设置权限的用户使用 API 密钥",
  "uiAttr.Require_MFA_for_Emby_login": "Emby 登录需要 MFA",
  "uiAttr.Show_Sponsor_button": "显示赞助按钮",
  "uiAttr.Permissions": "权限",
  "uiAttr.Block_releases_over_100_GiB": "封锁超过 100 GiB 的发布",
  "uiAttr.My_Webhook": "我的 Webhook",
  "uiAttr.Installed_rule_packs": "已安装的规则包",
  "uiAttr.Apply_rule_pack_update": "套用规则包更新",
  "uiAttr.Uninstall_rule_pack": "卸载规则包",
  "uiAttr.Select_a_server": "选择服务器",
  "uiAttr.Preparing_authorization": "正在准备授权",
  "uiAttr.Granted_scopes": "已授予的范围",
  "uiAttr.Authenticator_or_recovery_code": "验证器或恢复代码",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "请输入验证器应用程序中的代码或恢复代码。",
  "catalog.summary.movie": "{{formattedCount}} 个作品",
  "catalog.summary.movies": "{{formattedCount}} 个作品",
  "catalog.summary.series": "{{formattedCount}} 部剧集",
  "catalog.summary.anime": "{{formattedCount}} 部动漫",
  "requests.queueTitle": "请求队列",
  "requests.type.label": "请求类型",
  "requests.type.all": "所有类型",
  "requests.type.title": "影片请求",
  "requests.type.reports": "问题文件报告",
  "requests.type.report": "问题文件报告",
  "requests.loadOlderReports": "加载更早的报告",
  "requests.noMatchingQueueItems": "队列中没有符合这些筛选条件的项目。",
  "requests.myTitle": "我的请求",
  "requests.myCopy": "跟踪你请求 Scryer 获取的影片。可用时你会收到通知。",
  "requests.facetFilter.label": "媒体类型",
  "requests.status.dismissed": "已驳回",
  "label.movie": "电影",
  "label.all": "全部",
  "calendar.locale": "zh-CN",
  "calendar.today": "今天",
  "calendar.month": "月",
  "calendar.week": "周",
  "calendar.type.anime": "动漫",
  "calendar.type.movie": "电影",
  "calendar.type.series": "剧集",
  "calendar.notReleased": "未上映",
  "calendar.seasonEpisode": "第 {{season}} 季，第 {{episode}} 集",
  "calendar.episode": "第 {{episode}} 集",
  "calendar.library": "媒体库：{{library}}",
  "calendar.typeLabel": "类型：{{type}}",
  "calendar.notMonitored": "（未监控）",
  "calendar.watchOptionsFor": "{{title}} 的观看选项",
  "calendar.dateAtTime": "{{date}} {{time}}",
  "oauth.ui.OAuth_application_updated": "已更新 OAuth 应用程序。",
  "oauth.ui.OAuth_application_created": "已创建 OAuth 应用程序。",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "请输入有效的公开 HTTPS Jellyfin 基础 URL。",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "有多个自订 OAuth 客户端使用完全相同的 Jellyfin 回调。请先移除重复项目再继续。",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "Jellyfin 插件 OAuth 客户端已设置。",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "创建结果不确定。正在重新加载 OAuth 应用程序，之后才允许再次创建。",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "已创建 Jellyfin 插件 OAuth 客户端。",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "已删除 OAuth 应用程序并撤销其授权。",
  "oauth.ui.reconciling_the_created_client": "正在核对已创建的客户端",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "不明确：有多个自订客户端使用完全相同的回调；请先移除重复项目再继续",
  "oauth.ui.not_configured_for_this_callback": "未针对此回调设置",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "不明确：有多个符合条件的 Jellyfin 连接符合此公开 URL",
  "oauth.ui.connection_status_unavailable": "无法取得连接状态",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "请输入公开 HTTPS URL 以检查连接系结",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "需要恰好一个已启用链接、具有 API 密钥且使用此公开 URL 的 Jellyfin 连接",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "请输入公开 HTTPS URL 以推导出完整的回调。",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "使用 Scryer 内建的原生回调政策。",
  "oauth.ui.Register_an_application": "注册应用程序",
  "oauth.ui.Save_application": "保存应用程序",
  "oauth.ui.Create_application": "创建应用程序",
  "oauth.ui.Delete_application": "删除应用程序",
  "rules.template.freeleech-bonus.title": "提高 freeleech 发布分数",
  "rules.template.freeleech-bonus.description":
    "为来自 Torznab 索引器的 freeleech 发布加 500 分",
  "rules.template.halfleech-bonus.title": "提高 half-leech 发布分数",
  "rules.template.halfleech-bonus.description":
    "为 half-leech（下载量计 50%）发布加 200 分",
  "rules.template.well-seeded-bonus.title": "偏好做种充足的 Torrent",
  "rules.template.well-seeded-bonus.description":
    "提高 10 个以上做种者的发布分数，降低少于 3 个者的分数。数量取自发现或抓取发布时索引器列出的数字",
  "rules.template.block-exe-torrents.title": "拒绝 .exe Torrent",
  "rules.template.block-exe-torrents.description":
    "大幅降低标题中含有可执行档扩展名的 Torrent 分数",
  "rules.template.prefer-web-dl.title": "偏好 WEB-DL 胜过 WEBRip",
  "rules.template.prefer-web-dl.description": "将 WEB-DL 来源发布加 100 分",
  "rules.template.prefer-hevc.title": "偏好 HEVC",
  "rules.template.prefer-hevc.description":
    "将 HEVC 发布加 100 分，并将 4K 的 x264 扣 200 分",
  "rules.template.size-limits.title": "偏好精简发布，降低过大发布分数",
  "rules.template.size-limits.description":
    "提高小于 5 GiB 的发布分数；超过 100 GiB 则套用 -10000",
  "rules.template.prefer-atmos-audio.title": "偏好 Atmos 音讯",
  "rules.template.prefer-atmos-audio.description":
    "为 Atmos 发布加少量分数，缺少 Atmos 时轻微扣分",
  "rules.template.release-group-scores.title": "偏好特定发布组",
  "rules.template.release-group-scores.description":
    "提高您列出之发布组的发布分数；使用负分则改为降低其分数",
  "rules.template.block-old-releases.title": "降低超过 1 年的发布分数",
  "rules.template.block-old-releases.description":
    "大幅降低在发现或抓取时已超过 365 天的发布分数。年龄在抓取时固定，因此文件不会因放在媒体库中而变旧。年龄不明的发布不会被扣分",
  "rules.template.block-obfuscated-retagged.title":
    "降低混淆或重新标记发布的分数",
  "rules.template.block-obfuscated-retagged.description":
    "大幅降低带有规范化混淆或重新标记信号的发布分数",
  "rules.template.block-hardcoded-subs.title": "降低内嵌字幕的分数",
  "rules.template.block-hardcoded-subs.description":
    "大幅降低带有内嵌（烧录）字幕的发布分数",
  "rules.category.All": "全部",
  "rules.category.Torrent": "Torrent",
  "rules.category.Quality": "质量",
  "rules.category.Size": "大小",
  "rules.category.Audio": "音讯",
  "rules.category.Groups": "发布组",
  "rules.category.Penalties": "扣分",
  "jobs.builtin.LibraryScanMovies.name": "媒体库扫描：电影",
  "jobs.builtin.LibraryScanMovies.description":
    "扫描电影媒体库并导入缺少的电影文件。",
  "jobs.builtin.LibraryScanSeries.name": "媒体库扫描：剧集",
  "jobs.builtin.LibraryScanSeries.description":
    "扫描剧集媒体库并核对集数文件。",
  "jobs.builtin.LibraryScanAnime.name": "媒体库扫描：动漫",
  "jobs.builtin.LibraryScanAnime.description": "扫描动漫媒体库并核对集数文件。",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name": "背景媒体库刷新：电影",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "针对新发现的文件夹或文件进行轻量的电影媒体库刷新。",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name": "背景媒体库刷新：剧集",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "轻量的剧集刷新，探索新文件夹与添加的文件变更。",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name": "背景媒体库刷新：动漫",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "轻量的动漫刷新，探索新文件夹与添加的文件变更。",
  "jobs.builtin.ProwlarrSync.name": "Prowlarr 同步",
  "jobs.builtin.ProwlarrSync.description":
    "同步已启用的受管理 Prowlarr 上层项目并核对子索引器。",
  "jobs.builtin.RssSync.name": "RSS 同步",
  "jobs.builtin.RssSync.description":
    "从已启用的索引器获取 RSS 摘要并评估新发布。",
  "jobs.builtin.SubtitleSearch.name": "字幕搜索",
  "jobs.builtin.SubtitleSearch.description": "为受监控的媒体搜索缺少的字幕。",
  "jobs.builtin.PluginRegistryRefresh.name": "插件目录刷新",
  "jobs.builtin.PluginRegistryRefresh.description":
    "刷新已安装插件的目录中继数据。",
  "jobs.builtin.Housekeeping.name": "内务整理",
  "jobs.builtin.Housekeeping.description": "清理过时的纪录并清除过期的成品。",
  "jobs.builtin.HealthChecks.name": "健康检查",
  "jobs.builtin.HealthChecks.description": "执行已设置的系统健康检查。",
  "jobs.builtin.AutoBackup.name": "自动备份",
  "jobs.builtin.AutoBackup.description":
    "创建每日备份快照，并保留最新的成功自动备份。",
  "jobs.builtin.PendingReleaseProcessing.name": "待处理发布处理",
  "jobs.builtin.PendingReleaseProcessing.description":
    "相容性工作；待处理的发布会在 RSS 同步期间重新评估。",
  "jobs.builtin.StagedNzbPrune.name": "暂存 NZB 清理",
  "jobs.builtin.StagedNzbPrune.description": "清除过期的暂存 NZB 成品。",
  "jobs.builtin.FullHashBackfill.name": "完整哈希回填",
  "jobs.builtin.FullHashBackfill.description":
    "缓慢计算缺少的完整文件内容哈希，让重复检测与移动验证有可比较的依据。",
  "jobs.builtin.DiscoverySync.name": "探索同步",
  "jobs.builtin.DiscoverySync.description":
    "评估本地探索数据的新鲜度，并刷新 SMG 探索快照。",
  "jobs.builtin.ArtworkEncoding.name": "图片编码",
  "jobs.builtin.ArtworkEncoding.description":
    "于夜间编码待处理的图片；“立即执行”会跳过夜间时段限制。",
  "jobs.builtin.TitleImageCacheRefresh.name": "作品图片缓存刷新",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "从 SMG 刷新远程图片 URL，并重建本地处理的作品图片。",
  "jobs.builtin.TitleDeletion.name": "作品删除",
  "jobs.builtin.TitleDeletion.description": "从目录中删除选择的作品。",
  "jobs.builtin.LibraryDeletion.name": "媒体库删除",
  "jobs.builtin.LibraryDeletion.description":
    "删除媒体库并从目录中移除其作品，磁盘上的文件保留不动。",
  "jobs.builtin.TitleRename.name": "作品重新命名",
  "jobs.builtin.TitleRename.description": "为选择的作品重新命名文件。",
  "jobs.builtin.MediaFileRescore.name": "刷新文件分数",
  "jobs.builtin.MediaFileRescore.description":
    "依当前的评分规则评估选择的文件。",
  "jobs.builtin.MediaFileDeletion.name": "媒体文件删除",
  "jobs.builtin.MediaFileDeletion.description": "从磁盘与目录中删除媒体文件。",
  "jobs.builtin.RecycleBinRestore.name": "回收站还原",
  "jobs.builtin.RecycleBinRestore.description": "将回收的文件还原到其媒体库。",
  "jobs.builtin.RecycleBinPurge.name": "回收站清除",
  "jobs.builtin.RecycleBinPurge.description": "永久删除选择的回收文件。",
  "jobs.builtin.AcquisitionSearch.name": "取得搜索",
  "jobs.builtin.AcquisitionSearch.description":
    "在选择的待寻／升级范围内进行互动式取得搜索。",
  "jobs.builtin.ReleaseGrab.name": "发布抓取",
  "jobs.builtin.ReleaseGrab.description":
    "在背景将管理员选择的单一发布交给下载客户端。",
  "jobs.builtin.ApplicationUpgrade.name": "应用程序升级",
  "jobs.builtin.ApplicationUpgrade.description":
    "下载、验证并套用已签署的应用程序升级。",
  "jobs.builtin.LifecycleRuleEvaluation.name": "生命周期规则评估",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "依计划开始与结束请求租期。每条生命周期规则依自己的计划评估；立即执行会评估所有已启用的规则，且永远不会执行动作。",
  "jobs.builtin.MediaServerSignalSync.name": "媒体服务器信号同步",
  "jobs.builtin.MediaServerSignalSync.description":
    "读取已启用媒体服务器连接上经验证链接账号的播放状态，并保存为规范化的观看信号。",
  "jobs.builtin.ListSync.name": "列表同步",
  "jobs.builtin.ListSync.description":
    "读取到期的列表订阅，然后依各列表设置添加、请求或记录其作品。",
  "jobs.builtin.LocationOperation.name": "位置作业",
  "jobs.builtin.LocationOperation.description":
    "在根目录或媒体库之间移动作品内容与目录位置。",
  "jobs.builtin.ExternalRuleImport.name": "外部规则导入",
  "jobs.builtin.ExternalRuleImport.description":
    "将 Sonarr 或 Radarr 自订格式，或 Maintainerr 规则群组，导入为已禁用的规则。",
  "jobs.builtin.DownloadImport.name": "下载导入",
  "jobs.builtin.DownloadImport.description": "将已完成的下载导入其媒体库。",
  "jobs.builtin.ManualImport.name": "手动导入",
  "jobs.builtin.ManualImport.description": "导入在手动导入中选择的文件。",
  "jobs.builtin.WantedWalk.name": "待寻巡检",
  "jobs.builtin.WantedWalk.description": "在索引器中搜索已到期的待寻项目。",
  "jobs.builtin.PosterOverlayReconcile.name": "海报叠加层更新",
  "jobs.builtin.PosterOverlayReconcile.description":
    "兜底检查。让每个海报叠加层与其标题和媒体库保持一致。",
  "jobs.builtin.MediaServerPlaybackReconcile.name": "媒体服务器播放对账",
  "jobs.builtin.MediaServerPlaybackReconcile.description":
    "将媒体库中的标题和剧集与各媒体服务器上的条目匹配。",
  "jobs.builtin.TitleHydration.name": "标题元数据刷新",
  "jobs.builtin.TitleHydration.description": "为到期需要刷新的标题获取元数据。",
  "jobs.builtin.BackupRestore.name": "备份还原",
  "jobs.builtin.BackupRestore.description":
    "检查已上传的备份，或将其准备好，在下次重启时替换此实例的数据。",
  "jobs.builtin.InteractiveReleaseSearch.name": "交互式搜索",
  "jobs.builtin.InteractiveReleaseSearch.description":
    "在索引器上搜索某个标题或输入查询的发布。",
  "jobs.builtin.ExternalImportWarmup.name": "读取导入来源",
  "jobs.builtin.ExternalImportWarmup.description":
    "在导入前从 Sonarr、Radarr 或 Prowlarr 读取标题和设置。",
  "jobs.builtin.Transcode.name": "转码",
  "jobs.builtin.Transcode.description":
    "使用转码配置文件重新编码一个媒体文件。",
  "jobs.builtin.CustomJob.name": "自订工作",
  "jobs.builtin.CustomJob.description": "依其自身计划执行用户定义的脚本。",
  "jobs.builtinText.Manual_only": "仅限手动",
  "jobs.builtinText.Daily_at_configured_local_time": "每天于设置的本地时间",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "动态探索评估，每日保底执行",
  "jobs.scheduleText.intervalInWindow":
    "{{interval}}，主机本地时间 {{start}}–{{end}}",
  "jobs.builtinText.Re_evaluated_during_RSS_sync": "于 RSS 同步期间重新评估",
  "jobs.scheduleText.indexerPaced":
    "由计划器依索引器调节（目标 {{minutes}} 分钟）",
  "jobs.builtinText.Based_on_subtitle_settings_interval": "依字幕设置的间隔",
  "jobs.scheduleText.overlaySettings":
    "依叠加层同步设置，主机本地时间 {{start}}–{{end}}",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "编码待处理的图片。“立即执行”会跳过夜间时段限制。正在等待待处理的图片。",
  "providerConfig.Known_provider": "已知提供方",
  "providerConfig.Base_URL": "基础 URL",
  "providerConfig.API_Key": "API 密钥",
  "providerConfig.API_key": "API 密钥",
  "providerConfig.API_Path": "API 路径",
  "providerConfig.API_path": "API 路径",
  "providerConfig.Host": "主机",
  "providerConfig.Hostname": "主机名",
  "providerConfig.Port": "端口",
  "providerConfig.Username": "用户名",
  "providerConfig.Password": "密码",
  "providerConfig.Category": "分类",
  "providerConfig.Categories": "分类",
  "providerConfig.Tags": "标签",
  "providerConfig.Priority": "优先顺序",
  "providerConfig.Default": "默认",
  "providerConfig.Custom": "自订",
  "providerConfig.None": "无",
  "providerConfig.Timeout": "超时",
  "providerConfig.Request_timeout": "请求超时",
  "providerConfig.Use_SSL": "使用 SSL",
  "providerConfig.Verify_SSL": "验证 SSL",
  "providerConfig.Verify_SSL_certificate": "验证 SSL 证书",
  "providerConfig.URL_Base": "URL 基础路径",
  "providerConfig.URL_base": "URL 基础路径",
  "providerConfig.URL_Path": "URL 路径",
  "providerConfig.Download_directory": "下载目录",
  "providerConfig.Completed_directory": "完成目录",
  "providerConfig.Polling_interval": "轮询间隔",
  "providerConfig.Rate_limit": "速率限制",
  "providerConfig.Search_limit": "搜索上限",
  "providerConfig.Page_size": "每页大小",
  "providerConfig.Proxy": "Proxy",
  "providerConfig.Enable_RSS": "启用 RSS",
  "providerConfig.Enable_search": "启用搜索",
  "providerConfig.Seed_ratio": "做种比率",
  "providerConfig.Seed_time": "做种时间",
  "providerConfig.Minimum_seeders": "最少做种者",
  "providerConfig.about": "关于 {{label}}",
  "providerConfig.browse": "浏览 {{label}}",
  "providerConfig.select": "选择 {{label}}",
  "jobs.artworkWindow":
    "每天主机本地时间 {{start}}–{{end}}；主机当前时间 {{clock}}",
  "uiAttr.Replace_download": "取代下载",
  "uiAttr.Keep_current": "保留当前项目",
  "uiAttr.Revoke_key": "撤销密钥",
  "uiAttr.Cancel": "取消",
  "uiAttr.All": "全部",
  "uiAttr.Global": "全域",
  "uiAttr.Apply_update": "套用更新",
  "uiAttr.Uninstall": "卸载",
  "uiAttr.Back": "返回",
  "permissions.MANAGE_USERS": "管理用户",
  "permissions.MANAGE_PERMISSIONS": "管理权限",
  "permissions.MANAGE_SYSTEM_SETTINGS": "管理系统设置",
  "permissions.MANAGE_CATALOG_SETTINGS": "管理目录设置",
  "permissions.MANAGE_LISTS": "管理列表",
  "permissions.VIEW": "检视",
  "permissions.MANAGE_TITLES": "管理作品",
  "permissions.RESOLVE_IMPORTS": "处理导入",
  "permissions.MANAGE_LIBRARY": "管理媒体库",
  "permissions.REQUEST": "请求",
  "permissions.AUTO_APPROVE_REQUESTS": "自动批准请求",
  "permissions.MANAGE_SUBTITLES": "管理字幕",
  "permissions.selectAll": "全选",
  "permissions.unselectAll": "取消全选",
  "permissions.includedBy": "已包含在“{{permission}}”中",
  "permissions.facet.MOVIE": "电影",
  "permissions.facet.SERIES": "剧集",
  "permissions.facet.ANIME": "动漫",
  "apiKeys.ui.Revoked": "已撤销",
  "apiKeys.ui.Expired": "已过期",
  "apiKeys.ui.Policy_disabled": "已由政策禁用",
  "apiKeys.ui.Active": "有效",
  "apiKeys.ui.Enter_a_name_for_this_API_key": "请为此 API 密钥输入名称。",
  "apiKeys.ui.API_key_copied": "已复制 API 密钥",
  "apiKeys.ui.Copy_API_key": "复制 API 密钥",
  "apiKeys.ui.30_days": "30 天",
  "apiKeys.ui.90_days": "90 天",
  "apiKeys.ui.1_year": "1 年",
  "apiKeys.ui.Never": "永不",
  "apiKeys.ui.Creating": "正在创建…",
  "apiKeys.ui.Create_API_key": "创建 API 密钥",
  "apiKeys.ui.Revoking": "正在撤销…",
  "apiKeys.ui.Revoke": "撤销",
  "jobs.artworkWait.nightly":
    "编码待处理的图片。“立即执行”会跳过夜间时段限制。正在等待夜间时段。",
  "jobs.artworkWait.scan":
    "编码待处理的图片。“立即执行”会跳过夜间时段限制。正在等待媒体库扫描。",
  "jobs.artworkWait.retry":
    "编码待处理的图片。“立即执行”会跳过夜间时段限制。任务出错后，正在等待一分钟以重试。",
  "jobs.artworkWait.repeatedErrors":
    "编码待处理的图片。“立即执行”会跳过夜间时段限制。任务多次出错后，正在等待下一个时段或新的图片。",
  "auth.mfaVerify": "验证",
  "auth.mfaVerifying": "正在验证",
  "oauth.authorizeClient": "授权 {{name}}",
  "oauth.authorizeIntegration": "授权集成",
  "oauth.authorize": "授权",
  "oauth.authorizeAsAnonymous": "以匿名身份授权",
  "oauth.ui.ready": "就绪",
  "oauth.ui.exactCallback": "完整回调：{{url}}",
  "oauth.ui.editApplication": "编辑 {{name}}",
  "apiKeys.ui.Action": "动作",
  "apiKeys.ui.Managed": "受管理",
  "apiKeys.ui.Actor": "执行者",
  "apiKeys.ui.Created": "创建时间",
  "apiKeys.ui.Last_used": "上次使用",
  "apiKeys.ui.revokeDescription": "“{{label}}”将立即停止运作。此动作无法恢复。",
  "routeError.serverStatusText":
    "服务器返回错误（{{status}} {{statusText}}）。",
  "routeError.technicalDetails": "技术详细数据",
  "routeError.retry": "重试",
  "mediaFile.bitDepthValue": "{{depth}} 位",
  "setup.sourceImportProgress": "正在导入来源",
  "setup.sourceImportInvalidRequest":
    "所选来源不可用。请刷新来源发现后重新选择。",
  "setup.sourceImportSelectionChanged":
    "已提交的来源选择无法更改。请在摘要中重试失败的来源。",
  "setup.sourceImportNotOwned": "此来源导入对你的账户不可用。",
  "setup.sourceImportQueueFull": "来源导入容量已满。请在其他导入完成后重试。",
  "setup.sourceImportActive": "此来源导入仍在进行中。",
  "setup.sourceImportNotRetryable": "只有失败或中断的来源才能重试或跳过。",
  "setup.sourceImportUnresolved": "完成设置前，请重试或明确跳过未解决的来源。",
  "setup.sourceImportCredentialRequired": "继续之前请输入来源凭据。",
  "setup.sourceImportConfigConflict": "预留的配置已更改。重试前请检查该来源。",
  "setup.sourceImportSourceNotReady": "继续之前请等待来源发现完成。",
  "setup.sourceImportResume": "重新连接进度",
  "setup.sourceImportLoading": "正在加载来源导入进度",
  "setup.sourceImportCredential": "{{name}} 的更正凭据",
  "setup.sourceImportRetry": "重试失败的来源",
  "setup.sourceImportSkip": "跳过此来源",
  "setup.sourceImportItemFailed": "请检查连接和凭据，然后重试或跳过。",
  "setup.sourceImportState.queued": "排队中",
  "setup.sourceImportState.installing": "正在安装提供程序",
  "setup.sourceImportState.checking": "正在检查连接",
  "setup.sourceImportState.saving": "正在保存配置",
  "setup.sourceImportState.succeeded": "已导入",
  "setup.sourceImportState.failed": "失败",
  "setup.sourceImportState.interrupted": "已中断",
  "setup.sourceImportState.skipped": "已跳过",
  "setup.fetchingMonitoredStatus": "正在提取监控状态…",
  "setup.fetchingMonitoredStatusDetail":
    "正在背景从您的实例提取各作品的监控状态。",
  "setup.monitoredStatusSynced": "已同步监控状态",
  "setup.monitoredStatusSyncedDetail": "已从您的实例提取各作品的监控状态。",
  "setup.importGateHint": "在监控状态同步完成之前无法结束导入。",
  "setup.importGateDoneHint": "已完成 — 您现在可以完成导入。",
  "setup.titlesFetched": "{{fetched}} / {{total}} 部作品",
  "setup.importWarmupFailedTitle": "监控状态同步失败",
  "setup.importWarmupFailedDetail":
    "Scryer 无法完成从您的实例提取监控状态。请检查连接并重试。",
  "setup.importWarmupRetrying": "正在重新启动同步…",
  "setup.importWarmupSessionExpiredTitle": "导入准备已超时",
  "setup.importWarmupSessionExpired":
    "您的导入准备已无法使用 — Scryer 可能已重新启动，或闲置时间过长。请重新连接至您的实例以开始新的导入。",
  "setup.importReconnect": "重新连接",
  "setup.applyingImport": "正在套用导入…",
  "setup.applyingImportDetail":
    "正在将导入的监控状态写入您的媒体库中。若您离开此页面，此作业仍会在背景继续执行。",
  "setup.importApplied": "已套用导入",
  "setup.importAppliedDetail": "所有已导入作品的监控状态已写入您的媒体库中。",
  "setup.importFinalizeFailedTitle": "完成导入失败",
  "setup.importFileEvidence":
    "{{source}} 直接提供了 {{direct}} 个文件的发布详细数据，另有 {{history}} 个通过下载纪录取得。",
  "setup.importFileEvidencePartial":
    "部分文件详细数据或下载纪录无法读取。扫描将使用可取得的发布详细数据。",
  "settings.libraryScanArrEvidence":
    "{{direct}} 个文件的发布详细数据来自 Arr 文件，另有 {{history}} 个来自链接的纪录。跳过的冲突：{{conflicts}}。",
  "setup.titlesApplied": "{{applied}} / {{total}} 部作品",
  "setup.importUnmappedRootsNotice":
    "部分检测到的来源文件夹仍需要媒体库。请返回“媒体库”步骤以在完成前对应它们。",
  "qualityProfile.decisionOrder": "判定顺序",
  "qualityProfile.decisionOrderInfo":
    "当两个发布都符合此配置文件时，Scryer 会从上到下检查这些步骤。第一个能区分它们的步骤做出决定。评分始终最后决定。",
  "qualityProfile.decisionGateQualityTier": "质量等级",
  "qualityProfile.decisionGateQualityTierDescription":
    "在此配置文件的质量偏好中排名更高的等级的发布胜出。",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "在同一等级和同一发布组内，较新的 PROPER 或 REPACK 胜出。",
  "qualityProfile.decisionGatePreferredLanguage": "首选语言",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "音频在媒体库首选音频语言中排名更高的发布胜出。",
  "qualityProfile.decisionGateOptionalLanguages": "可选语言",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "包含更多媒体库可选音频语言的发布胜出。",
  "qualityProfile.decisionGateUnknown": "未知步骤（{{value}}）",
  "qualityProfile.decisionGateUnknownDescription":
    "此版本的网页应用无法识别该步骤，它会保留在原位。",
  "qualityProfile.decisionGateScore": "评分",
  "qualityProfile.decisionGateScoreDescription":
    "评分更高者胜出。评分始终是最后一步。",
  "qualityProfile.decisionScoreLocked": "始终最后",
  "qualityProfile.decisionStepRemove": "从判定顺序中移除 {{value}}",
  "qualityProfile.decisionStepAdd": "将 {{value}} 加入判定顺序",
  "qualityProfile.decisionAvailableSteps": "未使用的步骤",
  "qualityProfile.decisionAllStepsInUse": "所有步骤均已使用。",
  "qualityProfile.decisionWarningTierAbsent":
    "没有质量等级步骤时，较低等级的发布可能替换较高等级的文件，且截止等级不适用。只有截止评分会停止寻找升级；若也没有截止评分，配置文件在有文件后即视为满足。",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "语言步骤位于质量等级之前，因此首选语言的较低等级发布可能替换较高等级的文件。",
  "qualityProfile.decisionNoteRevisionAbsent":
    "没有 PROPER/REPACK 步骤时，PROPER 和 REPACK 发布不会被自动优先。评分规则仍可为其加分。",
  "qualityProfile.decisionNoteLanguageGates":
    "只有当媒体库设置了首选或可选音频语言时，语言步骤才会生效。",
  "qualityProfile.cutoffTierNotApplicable":
    "判定顺序中没有质量等级步骤时不适用。",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "在质量配置文件的判定顺序中，每个步骤只能出现一次。",
  "qualityProfile.qualityPreferenceHelp":
    "偏好最高的排在最前。发布会在判定顺序的质量等级步骤中按此顺序比较。新等级以最低偏好添加。",
  "qualityProfile.moveQualityTierUp": "将 {{value}} 上移",
  "qualityProfile.moveQualityTierDown": "将 {{value}} 下移",
  "qualityProfile.dragQualityTier": "拖曳以重新排序 {{value}}",
  "qualityProfile.decidedBy": "决定步骤：{{step}}",
  "qualityProfile.cutoffScore": "截止评分",
  "qualityProfile.cutoffScoreInfo":
    "磁盘上的文件达到此评分后，配置文件将停止寻找升级。留空表示不使用截止评分。",
  "qualityProfile.cutoffScorePlaceholder": "无截止评分",
  "qualityProfile.decisionStepDrag": "拖动以重新排序 {{value}}",
  "qualityProfile.decisionStepMoveUp": "上移 {{value}}",
  "qualityProfile.decisionStepMoveDown": "下移 {{value}}",
  "ruleOutput.lifecycle.add_tags": "添加标签",
  "ruleOutput.lifecycle.remove_tags": "移除标签",
  "ruleOutput.lifecycle.set_quality_profile": "变更质量配置文件",
  "ruleOutput.lifecycle.monitor": "监控",
  "ruleOutput.lifecycle.search": "搜索",
  "ruleOutput.lifecycle.fetch_subtitles": "取得字幕",
  "ruleOutput.lifecycle.move_to_library": "移至媒体库",
  "ruleOutput.lifecycle.move_to_root": "移至根目录",
  "ruleOutput.lifecycle.unmonitor": "取消监控",
  "ruleOutput.lifecycle.delete_files": "删除文件",
  "ruleOutput.lifecycle.delete_title": "删除作品与文件",
  "ruleOutput.lifecycle.notify": "通知",
  "ruleOutput.lifecycle.monitor_season": "监控季",
  "ruleOutput.lifecycle.fetch_season_subtitles": "取得季字幕",
  "ruleOutput.lifecycle.unmonitor_season": "取消监控季",
  "ruleOutput.lifecycle.delete_season_files": "删除季文件",
  "ruleOutput.lifecycle.notify_season": "通知季",
  "ruleOutput.lifecycle.monitor_episode": "监控集数",
  "ruleOutput.lifecycle.fetch_episode_subtitles": "取得集数字幕",
  "ruleOutput.lifecycle.unmonitor_episode": "取消监控集数",
  "ruleOutput.lifecycle.delete_episode_files": "删除集数文件",
  "ruleOutput.lifecycle.notify_episode": "通知集数",
  "ruleOutput.lifecycle.transcode": "转码",
  "ruleOutput.lifecycle.transcode.keep": "保留原始文件",
  "ruleOutput.lifecycle.transcode.replace": "替换原始文件",
  "ruleOutput.lifecycle.transcode_keep": "转码并保留原始文件",
  "ruleOutput.lifecycle.transcode_replace": "转码并替换原始文件",
  "ruleOutput.lifecycle.transcode_season_keep": "转码整季并保留原始文件",
  "ruleOutput.lifecycle.transcode_season_replace": "转码整季并替换原始文件",
  "ruleOutput.lifecycle.transcode_episode_keep": "转码单集并保留原始文件",
  "ruleOutput.lifecycle.transcode_episode_replace": "转码单集并替换原始文件",
  "ruleSubject.lifecycle.title": "作品",
  "ruleSubject.lifecycle.season": "季",
  "ruleSubject.lifecycle.episode": "集数",
  "ruleOutput.lifecycle.notify.placeholder": "通知内容",
  "ruleOutput.request.approve": "批准",
  "ruleOutput.request.deny": "拒绝",
  "ruleOutput.request.manual": "保留审核",
  "ruleOutput.request.set_quality_profile": "质量配置文件",
  "ruleOutput.request.set_lease_days": "保留期",
  "ruleOutput.request.set_lease_days.placeholder": "天数，或 0 表示永久保留",
  "ruleOutput.request.set_monitor": "监控方式",
  "ruleOutput.request.set_monitor_seasons": "监控季数",
  "ruleOutput.request.set_monitor_seasons.placeholder": "季数，以逗号分隔",
  "ruleOutput.request.set_required_audio_languages": "必要音讯语言",
  "ruleOutput.request.set_preferred_audio_languages": "偏好音讯语言",
  "ruleOutput.request.disable_quality_profiles": "关闭质量配置文件",
  "ruleOutput.request.add_tags": "添加标签",
  "ruleOutput.request.notify": "通知",
  "ruleOutput.request.mark_bad": "将文件标记为损坏",
  "ruleOutput.request.reject_report": "驳回报告",
  "ruleOutput.request.notify.placeholder": "通知内容",
  "ruleOutput.request.reasons": "原因代码",
  "ruleOutput.request.reasons.placeholder": "每行一个原因代码",
  "settings.proxyReachThrough": "经由",
  "settings.proxyReachThroughHelp":
    "Scryer 通过所选的传输代理或隧道向此求解器发送请求。直连表示从 Scryer 自身的网络访问求解器。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "挑战求解器不能经由另一个挑战求解器访问。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "挑战求解器不能经由自身访问。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "未找到用于访问求解器的代理或隧道。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "用于访问求解器的代理或隧道已禁用。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "只有挑战求解器可以经由其他代理访问。",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "有一个或多个挑战求解器经由此代理访问。请先修改它们。",
  "tours.onboarding.welcome.title": "欢迎使用 Scryer",
  "tours.onboarding.welcome.body":
    "Scryer 会查找、下载并整理你的电影、剧集和动画。下面带你快速了解一下，随时可以跳过。",
  "tours.onboarding.welcome.requesterBody":
    "找到想看的内容并提交请求。下面带你快速了解一下，你可以随时跳过。",
  "tours.onboarding.search.title": "搜索一切",
  "tours.onboarding.search.body":
    "在任何地方查找影视、设置或操作。按 ⌘K 或 Ctrl+K 可用键盘打开搜索。",
  "tours.onboarding.search.requesterBody":
    "随时随地查找影片并提交请求。按 ⌘K 或 Ctrl+K 即可用键盘打开搜索。",
  "tours.onboarding.libraries.title": "你的媒体库",
  "tours.onboarding.libraries.body":
    "电影、剧集和动画各有一个媒体库：已有的、缺少的和正在获取的都在这里。",
  "tours.onboarding.discover.title": "发现与请求",
  "tours.onboarding.discover.body":
    "浏览基于你媒体库的推荐，请求影视，并在“请求”中跟踪每个请求。",
  "tours.onboarding.discover.requesterBody":
    "浏览推荐、请求影片，并在“我的请求”中跟踪每个请求。",
  "tours.onboarding.lists.title": "列表",
  "tours.onboarding.lists.body":
    "关注 Trakt 或你的 Plex 待看列表等来源的列表。Scryer 会保持同步，并为你添加或请求其中的影视。",
  "tours.onboarding.activity.title": "活动",
  "tours.onboarding.activity.body":
    "实时显示下载和导入，以及需要你决定的事项。",
  "tours.onboarding.indexers.title": "索引器和下载客户端",
  "tours.onboarding.indexers.body":
    "Scryer 至少需要一个索引器来查找发布，还需要一个下载客户端来下载。下载客户端是菜单中的下一项。",
  "tours.onboarding.qualityProfiles.title": "质量配置",
  "tours.onboarding.qualityProfiles.body":
    "质量配置决定影视可以接受哪些质量，以及 Scryer 何时继续寻找更好的发布。",
  "tours.onboarding.rules.title": "规则",
  "tours.onboarding.rules.body":
    "规则为发布打分，让 Scryer 优先选择你想要的，跳过你不想要的。",
  "tours.onboarding.mediaServers.title": "媒体服务器",
  "tours.onboarding.mediaServers.body":
    "连接 Jellyfin / Silo、Plex 或 Emby，Scryer 就能知道你看过什么。若要在 Scryer 导入后刷新服务器，还需在“插件”中安装该服务器的插件。",
  "tours.onboarding.notifications.title": "通知",
  "tours.onboarding.notifications.body":
    "随时随地了解抓取、导入以及任何需要关注的事。为每个服务添加一个渠道，再添加一个订阅，决定它接收哪些内容。服务来自本页旁边的插件面板。Jellyfin / Silo、Plex 和 Emby 也在那里：即使服务器已在媒体服务器中连接，也要先安装其插件，导入后服务器才会刷新。",
  "tours.onboarding.plugins.title": "插件",
  "tours.onboarding.plugins.body":
    "插件可添加索引器、下载客户端和通知服务。在这里安装和更新它们。",
  "tours.release0240.welcome.title": "Scryer 0.24.0 新功能",
  "tours.release0240.welcome.body":
    "快速了解此版本的主要新增功能。您可以随时跳过。",
  "tours.release0240.qualityProfiles.title": "以多种质量保留同一作品",
  "tours.release0240.qualityProfiles.body":
    "媒体库现在可以为多个质量配置文件各保留一个文件，例如同一作品的 4K 和 1080p 版本。在此处的“附加质量配置文件”中添加。",
  "tours.release0240.filters.title": "可保存的筛选",
  "tours.release0240.filters.body":
    "用条件组合出筛选并保存备用。已保存的筛选可用于媒体目录、探索、待寻、日历和历史记录。",
  "tours.release0240.overlays.title": "海报叠加层",
  "tours.release0240.overlays.body":
    "Scryer 可以在海报和剧集标题卡上绘制质量徽章，并推送到您的媒体服务器。在此选择媒体库和模板。",
  "tours.release0240.jobs.title": "长时间任务显示在活动中",
  "tours.release0240.jobs.body":
    "扫描、移动、转码等长时间任务运行时会显示在下载上方。失败的任务会一直保留，直到您将其关闭。",
  "tours.release0240.notifications.title": "通知集中在一处",
  "tours.release0240.notifications.body":
    "铃铛会保留您关闭的消息，并显示仍在后台运行的任务。",
  "tours.release0240.transcoding.title": "转码（测试版）",
  "tours.release0240.transcoding.body":
    "保存转码配置并将其指定给某个质量配置后，Scryer 会在工作节点上重新编码该质量配置的文件：可以是本服务器、运行工作节点的机器或 SSH 主机。在此添加工作节点并设置运行时间。",
  "tours.release0240.appearance.title": "新的样式和色彩配置",
  "tours.release0240.appearance.body":
    "为您的账户选择标准、方正或玻璃样式，并从新的色彩配置中挑选，包括终端、高对比度以及为玻璃样式设计的霓虹色彩配置。",
  "tours.stepOf": "第 {{current}} 步，共 {{total}} 步",
  "tours.skip": "跳过导览",
  "tours.back": "上一步",
  "tours.next": "下一步",
  "tours.done": "完成",
  "tours.searchInvitation": "现在轮到你了，搜索点什么吧。",
  "tours.sampleNotification.title": "这是一条测试通知",
  "tours.sampleNotification.body": "您关闭的消息会出现在这里，方便稍后查看。",
  "tours.saveFailed": "无法保存导览进度，此导览可能会再次出现。",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "另一个标题正在进行其他更改。请在完成后重试。",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "无法判断两个名称是否为同一文件，因此未做任何更改。",
  "error.reason.FILM_LINK_PERMISSION_DENIED": "你没有更改另一个标题的权限。",
  "error.reason.FILM_LINK_NOT_FOUND": "另一个标题或其文件已不存在。",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "由于意外错误，无法处理共享的电影文件。",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "这会替换该标题中已标记为损坏的文件，因此需等待审核。",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE": "此报告不适用所选的动作。",
  "error.reason.MEDIA_RECYCLE_FAILED": "无法删除文件。",
  "error.reason.MEDIA_DETAILS_TOO_LONG": "详细数据过长。最多 4096 个字符。",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "原因为“其他问题”时，请描述问题。",
  "error.reason.MEDIA_REASON_UNKNOWN": "无法辨识该报告原因。",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "此文件还有其他硬链接，删除它并不会释放空间。请改为标记为不良。",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "此文件与其下载副本互为硬链接。请删除两个名称，或取消。",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "此平台不支持删除被报告的文件。请改为标记为不良。",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "此项目是已被标记为其作品不良文件的文件。确认后会还原并取消标记。",
  "settings.overlays.pushItemSeasons": "季海报：",
  "settings.overlays.pushItemEpisodes": "剧集标题卡：",
  "settings.overlays.pushItemBadged": "显示 Scryer 图片：{{count}}",
  "settings.overlays.pushItemUnsupported": "服务器不支持：{{count}}",
  "settings.overlays.pushItemSkipped": "已跳过：{{count}}",
  "settings.overlays.showDeletionDates": "显示生命周期删除日期",
  "settings.overlays.showDeletionDatesHelp":
    "生命周期规则即将删除的作品、季和集，会在已开启海报推送的媒体服务器上以及 Scryer 中显示“N 天后离开”徽章。无需开启媒体库的叠加层。",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "Silo API 地址必须是不含凭据、查询参数和片段的 HTTP 或 HTTPS URL。",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "Silo API 地址没有以 Silo 的身份响应。",
  "settings.mediaServerSiloApiUrl": "Silo API 地址",
  "settings.mediaServerSiloApiUrlHelp":
    "用于由 Silo 提供的 Jellyfin 连接：Silo 自己的 API 地址，Scryer 用它完成 Jellyfin API 做不到的事，例如推送叠加层。Jellyfin 请留空。",
  "settings.mediaServerSiloDetected": "已检测到 Silo",
  "settings.overlays.title": "叠加层",
  "settings.overlays.navTemplates": "媒体库模板",
  "settings.overlays.navCollections": "列表与合集",
  "settings.overlays.navSync": "同步",
  "settings.overlays.loadError": "无法加载叠加层设置。",
  "settings.overlays.saveError": "无法保存更改。",
  "settings.overlays.revertError": "无法还原海报。",
  "settings.overlays.validateError": "无法检查模板。",
  "settings.overlays.statusTitle": "状态",
  "settings.overlays.counts":
    "已启用媒体库的 {{total}} 张海报中有 {{rendered}} 张带有叠加层。",
  "settings.overlays.failedCount": "{{count}} 张无法绘制。",
  "settings.overlays.noArtworkCount": "{{count}} 张还没有可供绘制的海报图像。",
  "settings.overlays.rebuild": "立即重建",
  "settings.overlays.rebuildQueued": "已开始重建叠加层。未改变的海报会被跳过。",
  "settings.overlays.passRunning":
    "正在重建：已检查 {{total}} 部作品中的 {{processed}} 部，重绘 {{rendered}} 部。",
  "settings.overlays.passQueued": "重建已排队。",
  "settings.overlays.pushTitle": "媒体服务器",
  "settings.overlays.pushHelp":
    "之后在服务器上改过的海报将保持不动。关闭某个服务器会把不带叠加层的海报还给它。",
  "settings.overlays.pushFor": "向 {{server}} 推送海报",
  "settings.overlays.pushOn": "海报将推送到 {{server}}。",
  "settings.overlays.pushOff": "不带叠加层的海报将还原到 {{server}}。",
  "settings.overlays.pushCounts": "已是最新：{{count}}",
  "settings.overlays.pushChangedCount": "已在服务器上更改并保持不动：{{count}}",
  "settings.overlays.pushFailedCount": "失败：{{count}}",
  "settings.overlays.pushUnavailable": "无法访问：连接已关闭或没有凭据。",
  "settings.overlays.pushSilo": "Silo",
  "settings.overlays.pushNoServers":
    "还没有媒体服务器连接。请在媒体服务器中添加。",
  "settings.overlays.pushLoadError": "无法加载媒体服务器。",
  "settings.overlays.refusal.unavailable": "此服务器上无法使用叠加层。",
  "settings.overlays.refusal.reconcileIntervalTooShort":
    "两次完整检查之间至少需要间隔 15 分钟。",
  "settings.overlays.refusal.templateNameEmpty": "请为模板命名。",
  "settings.overlays.refusal.previewFacetUnknown":
    "预览海报来自电影、剧集或动画媒体库。",
  "settings.overlays.refusal.pushProviderUnsupported":
    "无法向此类服务器推送海报。",
  "settings.overlays.refusal.pushFormatUnsupported":
    "服务器不接受此图像格式的海报。",
  "settings.overlays.refusal.pushImageTooLarge":
    "海报缩小后仍然太大，无法推送。",
  "settings.overlays.refusal.plexCollectionsUnavailable":
    "此服务器上无法使用 Plex 合集。",
  "settings.overlays.refusal.collectionListNotPublic":
    "只有公开列表才能在 Plex 中显示为合集。",
  "settings.overlays.refusal.collectionNotShown":
    "请先将此列表在 Plex 中显示为合集。",
  "settings.overlays.refusal.collectionProviderNotShown":
    "此提供方没有在 Plex 中显示的列表。",
  "settings.overlays.refusal.collectionColourInvalid":
    "请使用 #rrggbb 格式的颜色。",
  "settings.overlays.refusal.collectionTextTooLong": "标签最多 60 个字符。",
  "settings.overlays.refusal.collectionLogoTooLarge": "徽标最大为 2 MB。",
  "settings.overlays.refusal.collectionLogoUnsupported":
    "徽标可以是 PNG、JPEG 或 WebP 图像。",
  "settings.overlays.refusal.collectionLogoSourceUnknown":
    "徽标必须来自提供方或上传的图像，或者不使用徽标。",
  "settings.overlays.refusal.episodeFacetUnsupported":
    "单集叠加层仅适用于剧集和动画媒体库。",
  "settings.overlays.refusal.episodeStillFetchFailed":
    "无法获取该集剧照。稍后会再次尝试。",
  "settings.overlays.revertAll": "全部还原为原图",
  "settings.overlays.revertConfirmTitle": "还原所有海报？",
  "settings.overlays.revertConfirm":
    "所有媒体库都会关闭叠加层，每张海报重新从原图提供。已绘制的叠加层会被删除；原图会保留。",
  "settings.overlays.reverted": "已将 {{count}} 张海报还原为原图。",
  "settings.overlays.librariesTitle": "媒体库",
  "settings.overlays.library": "媒体库",
  "settings.overlays.template": "模板",
  "settings.overlays.enabled": "已启用",
  "settings.overlays.enableFor": "{{library}} 的海报叠加层",
  "settings.overlays.episodes": "单集",
  "settings.overlays.episodesFor": "{{library}} 的单集叠加层",
  "settings.overlays.enablePostersTitle": "开启海报叠加层？",
  "settings.overlays.enablePostersConfirm":
    "Scryer 会在数据文件夹中为 {{library}} 的每个影视条目保存一张绘制好的海报。请确认有足够空间。",
  "settings.overlays.enableEpisodesTitle": "开启单集叠加层？",
  "settings.overlays.enableEpisodesConfirm":
    "Scryer 会在数据文件夹中为 {{library}} 中每个有文件的单集保存一张自己的图片，这可能占用大量磁盘空间。Scryer 会用自己复制的原始单集剧照替换媒体服务器上的单集图片。之后关闭此项时，恢复的是普通剧照，而不是之前存在的自定义标题卡。",
  "settings.overlays.diskEstimatePosters":
    "预计磁盘空间：{{size}}（{{count}} 个影视条目）",
  "settings.overlays.diskEstimateEpisodes":
    "预计磁盘空间：{{size}}（{{count}} 个有文件的单集）",
  "settings.overlays.diskEstimateLoading": "正在估算磁盘空间…",
  "settings.overlays.diskEstimateError": "无法估算磁盘空间。",
  "settings.overlays.episodeStillsTitle": "单集剧照",
  "settings.overlays.episodeStillsFailed":
    "获取失败：{{count}}。最常见原因：{{reason}}",
  "settings.overlays.episodeStillsNoFailures": "没有获取失败的剧照。",
  "settings.overlays.episodeStillsCount": "统计单集",
  "settings.overlays.episodeStillsCounting": "正在统计…",
  "settings.overlays.episodeStillsCounts":
    "有文件的单集：{{withFile}}。已保留剧照：{{ready}}。等待中：{{pending}}。",
  "settings.overlays.episodeStillsLoadError": "无法加载单集剧照进度。",
  "settings.overlays.episodeStillsCountError": "无法统计单集。",
  "settings.overlays.turnOn": "开启",
  "settings.overlays.countdownTitle": "删除倒计时",
  "settings.overlays.templateCountdownHelp":
    "显示在生命周期规则即将删除的作品上，除非模板本身已显示生命周期字段。",
  "settings.overlays.countdownStyle.cornerRibbon": "右上角丝带",
  "settings.overlays.countdownStyle.cornerRibbonLeft": "左上角丝带",
  "settings.overlays.countdownStyle.flag": "旗帜",
  "settings.overlays.countdownStyle.bookmark": "书签",
  "settings.overlays.countdownStyle.badge": "徽章",
  "settings.overlays.episodeCountdownStyle.band": "底部横条",
  "settings.overlays.episodeCountdownStyle.cornerRibbonLeft": "左下角丝带",
  "settings.overlays.renderingTitle": "绘制",
  "settings.overlays.reconcileHours": "兜底检查（小时）",
  "settings.overlays.reconcileHelp":
    "检查只在夜间凌晨 3 点到上午 9 点之间进行。",
  "settings.overlays.settingsSaved": "叠加层设置已保存。",
  "settings.overlays.settingsInvalid": "请为两项设置都输入数字。",
  "settings.overlays.templatesTitle": "模板",
  "settings.overlays.newTemplate": "新建模板",
  "settings.overlays.templateName": "名称",
  "settings.overlays.templateNameRequired": "请为模板命名。",
  "settings.overlays.templateSvg": "SVG",
  "settings.overlays.templateFormatVersion": "模板格式版本 {{version}}",
  "settings.overlays.templateFieldsTitle": "字段",
  "settings.overlays.validate": "检查模板",
  "settings.overlays.addBadge": "添加徽章",
  "settings.overlays.badges": "徽章",
  "settings.overlays.noBadges": "还没有徽章。请在上方添加。",
  "settings.overlays.removeBadge": "移除徽章",
  "settings.overlays.badgeKindResolution": "分辨率",
  "settings.overlays.badgeKindHdr": "HDR",
  "settings.overlays.badgeKindAudio": "声音",
  "settings.overlays.badgeKindEdition": "版本",
  "settings.overlays.badgeKindGenre": "类型",
  "settings.overlays.badgeKindStatus": "剧集状态",
  "settings.overlays.badgeKindRatings": "评分",
  "settings.overlays.ratingSources": "来源",
  "settings.overlays.ratingSourcesNone": "选择来源",
  "settings.overlays.ratingsHelp":
    "作品没有分数的来源，其图块会被省略，其余图块随之靠拢。",
  "settings.overlays.ratingLayout": "徽标",
  "settings.overlays.ratingLayoutAbove": "分数上方",
  "settings.overlays.ratingLayoutBeside": "分数旁边",
  "settings.overlays.stackDirection": "排列方向",
  "settings.overlays.stackDown": "向下",
  "settings.overlays.stackUp": "向上",
  "settings.overlays.stackRight": "向右",
  "settings.overlays.stackLeft": "向左",
  "settings.overlays.stackGap": "间距",
  "settings.overlays.textFit": "文字适配",
  "settings.overlays.textFitOff": "固定大小",
  "settings.overlays.textFitShrink": "缩小以适应",
  "settings.overlays.textFitWrap": "换行，最多 {{lines}} 行",
  "settings.overlays.formatLogos": "显示格式徽标",
  "settings.overlays.badgeKindCodec": "视频编解码器",
  "settings.overlays.badgeKindSource": "来源",
  "settings.overlays.badgeKindCountdown": "删除倒计时",
  "settings.overlays.countdownToday": "今天删除",
  "settings.overlays.countdownTomorrow": "明天删除",
  "settings.overlays.countdownInDays": "{{count}} 天后删除",
  "settings.overlays.previewOn": "预览所用海报来自",
  "settings.overlays.previewOnEpisodes": "预览所用单集来自",
  "settings.overlays.previewEpisodePlaceholder":
    "显示在占位图上。尚未存储媒体库中的单集图片。",
  "settings.overlays.episodeTemplatesTitle": "单集模板",
  "settings.overlays.defaultTemplateBadge": "默认",
  "settings.overlays.newEpisodeTemplate": "新建单集模板",
  "settings.overlays.episodeTemplate": "单集模板",
  "settings.overlays.episodeTemplateFor": "{{library}} 的单集模板",
  "settings.overlays.duplicateTemplate": "复制",
  "settings.overlays.templateCopyName": "{{name}}（副本）",
  "settings.overlays.deleteEpisodeTemplateConfirm":
    "使用“{{name}}”的媒体库会改用默认单集模板，其单集图片将重新绘制。",
  "settings.overlays.refusal.templateShapeMismatch":
    "此模板用于另一种图片形状。海报请使用海报模板，单集请使用单集模板。",
  "settings.overlays.refusal.templateDefaultUndeletable":
    "默认模板无法删除。请改为编辑它或重新开始。",
  "settings.overlays.refusal.libraryNotFound": "此媒体库已不存在。",
  "settings.overlays.refusal.templateNotFound": "此模板已不存在。",
  "settings.overlays.refusal.pushConnectionNotFound":
    "此媒体服务器连接已不存在。",
  "settings.overlays.refusal.collectionListNotFound": "此列表已不存在。",
  "settings.overlays.previewOnMovies": "电影",
  "settings.overlays.previewOnSeries": "剧集",
  "settings.overlays.previewOnAnime": "动画",
  "settings.overlays.previewShuffle": "随机",
  "settings.overlays.previewLibraryPosterTitle":
    "显示在您媒体库中的 {{title}} 上。",
  "settings.overlays.previewCatalogPosterTitle":
    "叠加显示在媒体库中 {{title}} 的小尺寸海报上；实际绘制会使用原尺寸海报。",
  "settings.overlays.badgeKindCustom": "文字",
  "settings.overlays.badgeText": "文字",
  "settings.overlays.badgeTextHelp": "固定文字和字段占位符，例如 {{example}}。",
  "settings.overlays.showWhen": "显示条件",
  "settings.overlays.hideWhen": "隐藏条件",
  "settings.overlays.conditionHelp":
    "徽章会在“显示条件”中勾选的值上显示，但“隐藏条件”中勾选的值除外。",
  "settings.overlays.conditionTextOnly":
    "这些条件使用了下拉菜单无法显示的语法，因此以文本形式编辑：字段（有值）、字段=a|b 或 字段!=a|b，子句之间用 ; 分隔。",
  "settings.overlays.conditionField": "显示于",
  "settings.overlays.conditionFieldNone": "始终（无条件）",
  "settings.overlays.conditionAll": "全部",
  "settings.overlays.conditionNever": "从不",
  "settings.overlays.editionValuesHelp":
    "以逗号分隔的版本名称，例如 Director's Cut, Extended。将“显示条件”留空即可在所有版本上显示。隐藏优先。",
  "settings.overlays.genreValuesHelp":
    "按 Scryer 显示的类型名称，以逗号分隔，例如 Science Fiction, Comedy。将“显示条件”留空即可在所有类型上显示。隐藏优先。",
  "settings.overlays.badgeKindContentRating": "内容分级",
  "settings.overlays.badgeKindNetwork": "电视网",
  "settings.overlays.badgeKindStudio": "制片公司",
  "settings.overlays.badgeKindStreamingOriginal": "流媒体原创",
  "settings.overlays.badgeKindAspectRatio": "宽高比",
  "settings.overlays.badgeKindFrameRate": "帧率",
  "settings.overlays.badgeKindBitDepth": "位深",
  "settings.overlays.conditionFieldOriginalLanguage": "原始语言",
  "settings.overlays.conditionFieldCountry": "国家/地区",
  "settings.overlays.conditionFieldUserTag": "标签",
  "settings.overlays.conditionFieldList": "列表",
  "settings.overlays.namesValuesHelp":
    "按 Scryer 显示的名称，以逗号分隔，例如 Example TV, Example Studios。将“显示条件”留空即可对任何值显示。隐藏优先。",
  "settings.overlays.codeValuesHelp":
    "两个或三个字母的代码，以逗号分隔，例如 en, ja。将“显示条件”留空即可对任何值显示。隐藏优先。",
  "settings.overlays.positionX": "X",
  "settings.overlays.positionY": "Y",
  "settings.overlays.width": "宽度",
  "settings.overlays.height": "高度",
  "settings.overlays.fontSize": "字号",
  "settings.overlays.letterSpacing": "字间距",
  "settings.overlays.cornerRadius": "圆角半径",
  "settings.overlays.backgroundOpacity": "背景不透明度（%）",
  "settings.overlays.textColor": "文字颜色",
  "settings.overlays.backgroundColor": "背景颜色",
  "settings.overlays.textAlign": "文字对齐",
  "settings.overlays.alignLeft": "左",
  "settings.overlays.alignCenter": "居中",
  "settings.overlays.alignRight": "右",
  "settings.overlays.editAsSvg": "以 SVG 编辑",
  "settings.overlays.unsupportedTemplate":
    "此模板使用了可视化编辑器无法显示的 SVG，因此只能在下方以 SVG 编辑。",
  "settings.overlays.resetToShipped": "从随附的默认模板重新开始",
  "settings.overlays.preview": "预览",
  "settings.overlays.previewRendering": "正在绘制预览",
  "settings.overlays.previewLibraryPoster": "显示在您媒体库中的一张海报上。",
  "settings.overlays.previewPlaceholder":
    "显示在占位图上：此类媒体库还没有已绘制的海报。",
  "settings.overlays.previewError": "无法绘制预览。",
  "settings.overlays.sampleTitle": "预览值",
  "settings.overlays.sampleChannels": "声道",
  "settings.overlays.sampleNone": "无",
  "settings.overlays.sampleShowCountdown": "显示删除倒计时",
  "settings.overlays.sampleEditionDefault": "导演剪辑版",
  "settings.overlays.templateValid": "模板有效。",
  "settings.overlays.deleteTemplateTitle": "删除模板？",
  "settings.overlays.deleteTemplateConfirm":
    "使用“{{name}}”的媒体库会改用默认海报模板，其海报将重建。",
  "lists.plexCollection.heading": "Plex 合集",
  "lists.plexCollection.toggle": "在 Plex 中将此列表显示为合集",
  "lists.plexCollection.help":
    "合集以列表名称命名。作品在列表中时会加入合集，离开列表时会被移出。您在 Plex 中自己创建的合集永远不会被更改。",
  "lists.plexCollection.status":
    "合集中有 {{pushed}} 个 Plex 条目，来自列表中的 {{titles}} 部作品。",
  "lists.plexCollection.failed": "无法更新 {{count}} 个条目：{{error}}",
  "lists.plexCollection.syncNow": "立即同步 Plex 合集",
  "lists.plexCollection.syncQueued": "已开始同步 Plex 合集。",
  "lists.plexCollection.saveFailed": "无法更改 Plex 合集设置。",
  "lists.plexCollection.syncFailed": "无法开始同步 Plex 合集。",
  "lists.plexCollection.sortTitle": "在 Plex 中按 {{sortTitle}} 排序",
  "lists.plexCollection.order": "合集顺序",
  "lists.plexCollection.orderTitle": "Plex 合集顺序",
  "lists.plexCollection.orderHelp":
    "每个提供方都有一段编号区间，从 !1000_ 到 !9000_，其列表在区间内排序。移动列表时它会留在所属提供方的区间内；移动提供方会移动其整个区间。在 Plex 中所做的更改会在下次此处顺序变化时被替换。",
  "lists.plexCollection.orderEmpty": "还没有列表在 Plex 中显示为合集。",
  "lists.plexCollection.moveUp": "上移",
  "lists.plexCollection.moveDown": "下移",
  "lists.plexCollection.moveFailed": "无法更改合集顺序。",
  "settings.collectionPosters.title": "合集海报",
  "settings.collectionPosters.list": "列表",
  "settings.collectionPosters.poster": "海报",
  "settings.collectionPosters.on": "开",
  "settings.collectionPosters.off": "关",
  "settings.collectionPosters.help":
    "只有在此处更改设计时，Scryer 才会重新上传海报；在此之前，在 Plex 中改过的海报保持不动。",
  "settings.collectionPosters.empty": "还没有列表在 Plex 中显示为合集。",
  "settings.collectionPosters.enabled": "绘制此合集的海报",
  "settings.collectionPosters.background": "背景",
  "settings.collectionPosters.label": "标签",
  "settings.collectionPosters.labelHelp": "留空则显示列表名称。",
  "settings.collectionPosters.logoSource": "徽标",
  "settings.collectionPosters.logoSource.provider": "提供方徽标",
  "settings.collectionPosters.logoSource.custom": "我的图像",
  "settings.collectionPosters.logoSource.none": "无",
  "settings.collectionPosters.logoUpload": "上传图像",
  "settings.collectionPosters.logoReplace": "替换图像",
  "settings.collectionPosters.logoHelp":
    "不超过 2 MB 的 PNG、JPEG 或 WebP，会缩放到标签上方。透明背景效果最好。",
  "settings.collectionPosters.logoMissing":
    "尚未上传图像：不超过 2 MB 的 PNG、JPEG 或 WebP。在此之前不会绘制徽标。",
  "settings.collectionPosters.logoTooLarge": "该图像超过 2 MB。",
  "settings.collectionPosters.logoUploaded": "图像已上传；保存海报即可使用。",
  "settings.collectionPosters.logoUploadFailed": "无法上传图像。",
  "settings.collectionPosters.noLogo": "Scryer 没有此提供方的徽标。",
  "settings.collectionPosters.resetColour": "提供方颜色",
  "settings.collectionPosters.save": "保存海报",
  "settings.collectionPosters.saved":
    "海报已保存；会在下次合集同步时到达 Plex。",
  "settings.collectionPosters.saveFailed": "无法保存海报。",
  "settings.collectionPosters.previewAlt": "{{name}} 的海报预览",
  "filterBuilder.matchAria": "评分条件的组合方式",
  "filterBuilder.matchAll": "全部",
  "filterBuilder.matchAny": "任一",
  "filterBuilder.exclude": "排除",
  "filterBuilder.not": "不含",
  "filterBuilder.search": "搜索...",
  "filterBuilder.any": "不限",
  "filterBuilder.excludeAria": "排除{{label}}",
  "filterBuilder.nothingExcluded": "未排除任何项",
  "filterBuilder.chipInclude": "点击以包含",
  "filterBuilder.chipIncluded": "已包含；点击以排除",
  "filterBuilder.chipExcluded": "已排除；点击以清除",
  "filterBuilder.legendInclude": "包含",
  "filterBuilder.legendExclude": "排除",
  "filterBuilder.legendCycle": "再次点击可切换",
  "filterBuilder.removeCondition": "移除条件",
  "filterBuilder.atLeast": "至少",
  "filterBuilder.atMost": "至多",
  "filterBuilder.exactly": "正好",
  "filterBuilder.between": "介于",
  "filterBuilder.inNext": "未来",
  "filterBuilder.inLast": "过去",
  "filterBuilder.notInNext": "不在未来",
  "filterBuilder.notInLast": "不在过去",
  "filterBuilder.before": "早于",
  "filterBuilder.after": "晚于",
  "filterBuilder.contains": "包含",
  "filterBuilder.doesNotContain": "不包含",
  "filterBuilder.startsWith": "开头是",
  "filterBuilder.doesNotStartWith": "开头不是",
  "filterBuilder.endsWith": "结尾是",
  "filterBuilder.doesNotEndWith": "结尾不是",
  "filterBuilder.is": "是",
  "filterBuilder.isNot": "不是",
  "filterBuilder.operatorAria": "比较方式",
  "filterBuilder.fieldAria": "字段",
  "filterBuilder.value": "值",
  "filterBuilder.maximum": "上限",
  "filterBuilder.to": "至",
  "filterBuilder.and": "和",
  "filterBuilder.days": "天",
  "filterBuilder.dayCount": "天数",
  "filterBuilder.date": "日期",
  "filterBuilder.endDate": "结束日期",
  "filterBuilder.minimumVotes": "添加最低票数",
  "filterBuilder.minimumVotesAria": "最低票数",
  "filterBuilder.votesSuffix": "票及以上",
  "filterBuilder.removeMinimumVotes": "移除最低票数",
  "filterBuilder.unitMinutes": "分钟",
  "filterBuilder.yes": "是",
  "filterBuilder.no": "否",
  "title.catalogFilters.sectionRatings": "评分",
  "title.catalogFilters.ratingSource": "评分来源",
  "title.catalogFilters.addRating": "添加评分",
  "title.catalogFilters.hideUnrated": "隐藏没有这些评分的作品",
  "title.catalogFilters.legacyMinimumRating": "最低评分 {{value}}",
  "title.catalogFilters.sectionAbout": "作品信息",
  "title.catalogFilters.originalLanguage": "原始语言",
  "title.catalogFilters.country": "国家/地区",
  "title.catalogFilters.studio": "制片公司",
  "title.catalogFilters.network": "播出平台",
  "title.catalogFilters.ageRating": "分级",
  "title.catalogFilters.sectionDates": "日期",
  "title.catalogFilters.addDate": "添加日期",
  "title.catalogFilters.dateRelease": "发行",
  "title.catalogFilters.dateDigitalRelease": "数字发行",
  "title.catalogFilters.dateFirstAired": "首播",
  "title.catalogFilters.dateEpisodeAired": "剧集播出",
  "title.catalogFilters.dateAdded": "添加时间",
  "title.catalogFilters.sectionFiles": "文件",
  "title.catalogFilters.resolution": "分辨率",
  "title.catalogFilters.hdrFormat": "HDR 格式",
  "title.catalogFilters.audioCodec": "音频编解码器",
  "title.catalogFilters.sectionLibrary": "我的媒体库",
  "title.catalogFilters.qualityProfile": "质量配置",
  "title.catalogFilters.minimumAvailability": "最低可用状态",
  "title.catalogFilters.seasonsMonitored": "已监控的季",
  "title.catalogFilters.episodesMonitored": "已监控的剧集",
  "title.catalogFilters.monitoredAll": "全部",
  "title.catalogFilters.monitoredSome": "部分",
  "title.catalogFilters.monitoredNone": "无",
  "title.catalogFilters.hasMissingSeason": "缺少某季",
  "title.catalogFilters.releaseGroup": "发布组",
  "title.catalogFilters.sectionNumbers": "大小与数量",
  "title.catalogFilters.addNumber": "添加大小或数量",
  "title.catalogFilters.sizeOnDisk": "磁盘占用",
  "title.catalogFilters.averageEpisodeSize": "平均单集大小",
  "title.catalogFilters.seasonCount": "季数",
  "title.catalogFilters.episodeProgress": "磁盘上的剧集",
  "title.catalogFilters.runtime": "时长",
  "title.catalogFilters.sectionText": "文本",
  "title.catalogFilters.addText": "添加文本",
  "title.catalogFilters.textTitle": "标题",
  "title.catalogFilters.textPath": "路径",
  "title.catalogFilters.textFileName": "文件名",
  "savedFilters.mine": "我保存的筛选",
  "savedFilters.manage": "管理",
  "savedFilters.loadFailed": "无法加载已保存的筛选。",
  "savedFilters.none": "不使用已保存的筛选",
  "savedFilters.defaultMarker": "默认",
  "savedFilters.save": "保存筛选",
  "savedFilters.saveTitle": "保存这些筛选",
  "savedFilters.saveHint":
    "已保存的筛选只有你能看到，在你登录的任何设备上都可使用。",
  "savedFilters.namePlaceholder": "筛选名称",
  "savedFilters.openWithThis": "打开此目录时使用这些筛选",
  "savedFilters.keepView": "保留当前视图和排序",
  "savedFilters.unsaved": "这些筛选有未保存的更改。",
  "savedFilters.update": "更新",
  "savedFilters.saveAsNew": "另存为新筛选",
  "savedFilters.revert": "还原",
  "savedFilters.saveFailed": "无法保存筛选。",
  "savedFilters.title": "已保存的筛选",
  "savedFilters.description":
    "你在任意页面保存的筛选。每个筛选都可用于能使用其条件的所有页面。只有你能看到。",
  "savedFilters.restoreLast": "目录没有默认筛选时，使用我上次的筛选和排序打开",
  "savedFilters.restoreFailed": "无法保存此设置。",
  "savedFilters.conditionCount": "条件：{{count}}",
  "savedFilters.noConditions": "无条件",
  "savedFilters.needsCondition": "请先设置至少一个筛选条件，然后再保存。",
  "savedFilters.keepsView": "保留视图和排序",
  "savedFilters.rename": "重命名",
  "savedFilters.renameAria": "已保存筛选的名称",
  "savedFilters.confirmDelete": "删除筛选",
  "savedFilters.defaultFailed": "无法更改默认筛选。",
  "savedFilters.deleteFailed": "无法删除筛选。",
  "savedFilters.empty": "你还没有保存的筛选。可在任意页面的筛选面板中保存。",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "此筛选的条件或值超过了单个筛选允许的数量。",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG": "筛选值过长。",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "请从列表中选择评分来源。",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "请检查此筛选中的数字：每项都需要填写，不能为负数，范围必须从小到大。",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "请检查此筛选中的日期：每项都需要有效的日期或天数，范围必须从早到晚。",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "请输入已保存筛选的名称。",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG": "已保存筛选的名称过长。",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN": "此处已有同名的已保存筛选。",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "此处已保存的筛选已达上限。请删除一个后再保存。",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND": "该已保存筛选已不存在。",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE": "此筛选过大，无法保存。",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID": "此筛选内容无效，无法保存。",
  "filterBuilder.listIncomplete": "此列表不完整：仅显示前 2,000 个值。",
  "title.catalogFilters.unknownProfile": "未知配置文件",
  "savedFilters.unreadable": "由较新版本的 Scryer 保存，无法在此应用。",
  "discovery.originalTitle": "原始标题",
  "savedFilters.openDiscoverWithThis": "打开探索时使用这些筛选",
  "pageFilters.button": "过滤器",
  "pageFilters.clearAll": "全部清除",
  "pageFilters.sectionItem": "项目",
  "pageFilters.itemType": "项目类型",
  "pageFilters.itemMovie": "电影",
  "pageFilters.itemEpisode": "单集",
  "pageFilters.itemSpecial": "特别篇",
  "pageFilters.sectionEntry": "条目",
  "pageFilters.entryKind": "条目类型",
  "pageFilters.kindSeriesPremiere": "系列首播",
  "pageFilters.kindSeasonPremiere": "季首播",
  "pageFilters.kindSeasonFinale": "季终集",
  "pageFilters.kindSpecial": "特别篇",
  "pageFilters.episodeTitle": "集标题",
  "pageFilters.sectionEvent": "事件",
  "pageFilters.startedBy": "发起者",
  "pageFilters.actorUser": "用户",
  "pageFilters.actorAnonymous": "匿名",
  "pageFilters.actorSystem": "系统",
  "pageFilters.eventTime": "事件时间",
  "pageFilters.addEventTime": "添加事件时间",
  "savedFilters.openPageWithThis": "打开此页面时使用这些筛选",
  "savedFilters.notApplicable": "此筛选只涵盖你在这里看不到的媒体类型。",
  "error.reason.INTERFACE_FILTER_BLANK": "筛选项目不能是空白。",
  "title.catalogFilters.minimumAge": "最低年龄",
  "title.catalogFilters.certificationLevel": "分级等级",
  "unit.years": "岁",
  "filterBuilder.choose": "选择",
  "savedFilters.skippedHere": "此处不适用的条件：{{count}}",
  "savedFilters.savedOn": "保存于{{page}}",
  "savedFilters.defaultFor": "默认用于：",
  "error.reason.IMPORT_DISC_TITLE_UNCLEAR":
    "光盘没有说明哪个标题是正片。请在手动导入中检查。",
  "error.reason.IMPORT_DISC_STREAMS_UNCLEAR":
    "正片的音轨和字幕轨在光盘的各个部分并不相同，或者其中一条无法保留。请在手动导入中检查。",
  "error.reason.IMPORT_DISC_SCRAMBLED": "光盘仍受复制保护，因此无法读取。",
  "error.reason.IMPORT_DISC_NAVIGATION_INCOMPLETE":
    "光盘的索引或其中一个播放列表缺失或无法读取。",
  "error.reason.IMPORT_DISC_MULTI_ANGLE":
    "此光盘上的正片有多个摄像机角度。请在手动导入中检查。",
  "error.reason.IMPORT_DISC_BDJ_UNRESOLVED":
    "此光盘通过 Java 程序启动标题，因此无法自动找到正片。请在手动导入中检查。",
  "error.reason.IMPORT_DISC_STILL_OR_INTERACTIVE":
    "此光盘上仅有的长标题会停在静止画面或等待输入。",
  "error.reason.IMPORT_DISC_FORMAT_UNSUPPORTED":
    "此光盘不是 Blu-ray 或 DVD。只有 Blu-ray 和 DVD 光盘可以转换为电影文件。",
  "error.reason.IMPORT_DISC_REMUX_QUEUED":
    "正在将光盘转换为影片文件。完成后导入将继续。",
  "error.reason.IMPORT_DISC_REMUX_ENDED":
    "光盘未能转换为影片文件：复制在完成前就结束了。请在手动导入中检查，重新复制或选择其他标题。",
  "error.reason.IMPORT_DISC_NO_REMUX_POLICY":
    "该标题的质量配置没有转码配置，因此无法将光盘转换为影片文件。请在质量配置中选择一个，或在手动导入中检查。",
  "error.reason.IMPORT_DISC_TRANSCODING_DISABLED":
    "此下载是光盘文件夹，而此服务器已关闭转码，因此无法将其转换为影片文件。下载会保留以供检查。",
  "error.reason.IMPORT_DISC_SEAM_UNALIGNED":
    "此光盘正片的某个部分无法从其片段中干净地切出。请在手动导入中检查。",
  "error.reason.IMPORT_DISC_LAYOUT_TOO_LARGE":
    "此光盘的正片分成的片段数量超过了 Scryer 能作为一个来源读取的上限。请在手动导入中检查。",
  "error.reason.IMPORT_DISC_DOLBY_VISION_UNCLEAR":
    "此光盘的正片带有杜比视界，但 Scryer 无法判断它由哪个流承载，因此未复制光盘。请在手动导入中检查。",
  "error.reason.IMPORT_DISC_DOLBY_VISION_NEEDS_REMUX":
    "此光盘的正片带有杜比视界，而此标题的转码配置会导致其丢失：它只转换音频，或以无法保留杜比视界的设置编码视频。请选择使用 SVT-AV1 或 libaom 编码 10 位 AV1、或使用 x265 编码 10 位 HEVC 的转码配置，或只复制的转码配置，或在手动导入中检查。",
  "error.reason.IMPORT_DISC_OTHER_TITLE_QUEUED":
    "此下载的另一个标题已在为本次导入转换为影片文件。此选择未被使用：请等待该转换完成或将其取消，然后重新选择。",
  "error.reason.IMPORT_DISC_TITLE_ALREADY_PLACED":
    "此下载的光盘已将一个电影文件放入媒体库，因此不会再从中复制其他标题。媒体库中的文件会保留。",
  "error.reason.IMPORT_INCUMBENT_PLACED_BY_THIS_DOWNLOAD":
    "此下载已将这部电影放入媒体库，因此未再次导入从其光盘复制的标题。媒体库中的文件已保留。",
  "error.reason.IMPORT_EPISODE_TITLE_NAMES_ANOTHER_EPISODE":
    "文件编号指向一集，但文件名中带有本剧另一集的标题。请在手动导入中指定正确的剧集。",
  "error.reason.IMPORT_DESTINATION_PARENT_CHANGED":
    "放置文件时目标文件夹发生了变化，因此该文件未加入媒体库。导入将重试。",
  "error.reason.IMPORT_REPORTED_SOURCE_IS_LIBRARY_FILE":
    "下载客户端报告的文件已属于媒体库中的另一部作品。未导入任何内容，文件保留在原处。",
  "error.reason.IMPORT_REPORTED_SOURCE_IN_RECYCLE_FOLDER":
    "下载客户端报告的文件位于资源回收文件夹中。未导入任何内容，文件保留在原处。",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "此作品没有该质量配置文件，或该质量配置文件已对此作品关闭。",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "该文件的目标位置已为此作品的另一个质量配置文件保留，因此此下载将等待手动导入。",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "将被替换的媒体库文件为此作品的另一个质量配置文件保留，因此保持原样。",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "这属于此作品的另一个质量配置文件。请重新加载页面后重试。",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "该待寻项目属于另一个作品。请重新加载页面后重试。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "无法移除此质量配置文件，因为某个媒体库在其主质量配置文件之外添加了它，或某个作品为它保留了文件。",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "重命名模板把 {quality_profile} 或包含它的选用分组紧接在点号之后。请改为在它前面加空格或短横线。",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "此媒体库添加了质量配置文件，因此其重命名模板必须包含 {quality_profile}。请将该标记加入模板，然后再次保存。",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "这些文件属于此作品的不同质量配置文件，因此无法在其中选出一个主要文件。",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "此合并会带入目标作品的媒体库未添加的质量配置文件的文件。请先将该质量配置文件添加到目标媒体库。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "磁盘上已有另一个文件使用了此文件在该质量配置文件下会得到的名称。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "移动过程中文件发生了变化，因此没有移动任何内容。请重试。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "此作品没有该质量配置文件，或该质量配置文件已对此作品关闭。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "重命名文件失败。文件保持原样。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "无法为该质量配置文件下的此文件规划名称。请检查媒体库的重命名模板。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "此文件已属于该质量配置文件。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "该质量配置文件将文件存放在另一个根文件夹中，目前尚不支持将文件移动到那里。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "此文件与另一部作品的关联电影共用，因此无法移动到另一个质量配置文件。",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "此媒体库已添加该质量配置文件。",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "找不到该质量配置文件。请刷新页面后重试。",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND": "找不到媒体库。",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "无法在此更改主质量配置文件。",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "替换文件所属的质量配置文件与它要替换的文件不同。",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "这已经是媒体库的主质量配置文件。请选择其他配置文件。",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "每个质量配置文件的文件都位于作品的文件夹中，因此重命名模板必须包含 {quality_profile} 才能让它们各有名称。请将该标记加入模板，然后重试。",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "将质量配置文件的文件存放在另一个根文件夹中的功能尚不可用。",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND": "找不到作品。",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "此作品的媒体库未添加该质量配置文件。",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "此作品使用其他质量配置文件代替该质量配置文件。",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "一次选择的作品过多，无法同时更改。请减少所选作品后重试。",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "该质量配置文件未添加到此作品的媒体库。请刷新页面后重试。",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE": "该质量配置文件已不存在。",
  "qualityProfiles.addedFallback": "附加质量配置文件",
  "qualityProfiles.mainFallback": "主质量配置文件",
  "qualityProfiles.wanted": "想要",
  "qualityProfiles.noFileYet": "尚无文件。",
  "qualityProfiles.moveAction": "移动到另一个质量配置文件",
  "qualityProfiles.import.asDownloaded": "按下载内容",
  "qualityProfiles.import.fileLabel": "{{file}} 的质量配置文件",
  "qualityProfiles.library.addLabel": "添加质量配置文件",
  "qualityProfiles.library.empty":
    "没有附加质量配置文件。作品只保留主质量配置文件的文件。",
  "qualityProfiles.library.heading": "附加质量配置文件",
  "qualityProfiles.library.help":
    "此媒体库中的作品还会为这里添加的每个质量配置文件各保留一个文件，与主文件一起放在作品的文件夹中。重命名模板必须包含 {quality_profile}。",
  "qualityProfiles.library.openRenaming": "打开重命名模板",
  "qualityProfiles.library.loadFailed": "无法加载附加质量配置文件。",
  "qualityProfiles.library.profileLabel": "质量配置文件",
  "qualityProfiles.library.remove": "移除 {{name}}",
  "qualityProfiles.library.removeDescription":
    "作品将停止搜索 {{name}}。它的待寻项目和待处理版本会被取消，仍在进行的下载会等待手动导入。已为它保留的文件仍留在磁盘上；不会删除任何内容。以后再次添加它时，这些文件不会重新归入它。",
  "qualityProfiles.library.removeTitle": "要移除此质量配置文件吗？",
  "qualityProfiles.library.saveFailed": "无法保存附加质量配置文件。",
  "qualityProfiles.merge.blockedHeading":
    "这些文件属于目标作品的媒体库未添加的质量配置文件：",
  "qualityProfiles.merge.planItemBlocked":
    "属于目标作品的媒体库未添加的质量配置文件。",
  "qualityProfiles.merge.unnamedFile": "未命名文件",
  "qualityProfiles.move.arrivedAsAdditional":
    "该质量配置文件已有主要文件，因此此文件作为附加文件保留。",
  "qualityProfiles.move.confirm": "移动",
  "qualityProfiles.move.description":
    "选择 {{file}} 所属的质量配置文件。文件会相应重命名。",
  "qualityProfiles.move.destination": "质量配置文件",
  "qualityProfiles.move.done": "{{file}} 现在属于 {{name}}。",
  "qualityProfiles.move.failed": "无法移动文件。",
  "qualityProfiles.move.leftPrimary": "{{name}} 现在没有主要文件。",
  "qualityProfiles.move.nothingDeleted":
    "不会删除任何内容。只会更改此文件的质量配置文件和名称。",
  "qualityProfiles.move.title": "移动到另一个质量配置文件",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "此作品没有质量配置文件 {{name}}，或该质量配置文件已对此作品关闭。",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "此作品没有质量配置文件 {{name}}，或该质量配置文件已对此作品关闭。",
  "qualityProfiles.title.help":
    "选择此作品为哪些已添加的质量配置文件保留文件。主质量配置文件始终适用。",
  "qualityProfiles.title.keepFiles": "为 {{name}} 保留文件",
  "qualityProfiles.newTitle.mainAlwaysOn": "始终开启",
  "qualityProfiles.newTitle.help":
    "作品会以其主质量配置文件和媒体库添加的每个配置文件一起添加，并为每个配置文件保留一个文件。关闭不需要保留文件的配置文件。",
  "qualityProfiles.newTitle.heading": "此作品保留文件的质量配置文件",
  "qualityProfiles.title.fromLibrary": "来自媒体库",
  "qualityProfiles.searchResults.filterLabel": "显示结果",
  "qualityProfiles.mainBadge": "主",
  "qualityProfiles.autoSearch.forProfile": "搜索 {{name}}",
  "qualityProfiles.autoSearch.menuLabel": "选择要搜索的质量配置文件",
  "qualityProfiles.title.offConfirm": "关闭",
  "qualityProfiles.title.offDescription":
    "此作品将停止搜索 {{name}}。此作品针对它的待寻项目和待处理版本会被取消，仍在进行的下载会等待手动导入。你可以随时重新开启。",
  "qualityProfiles.title.offTitle": "要为此作品关闭 {{name}} 吗？",
  "qualityProfiles.title.ownChoice": "已为此作品设置",
  "qualityProfiles.title.saveFailed": "无法保存质量配置文件选择。",
  "qualityProfiles.title.useLibrary": "使用媒体库设置",
  "rename.blocked.episodeOutsideOrder":
    "此文件包含在该剧集的剧集顺序中没有编号的一集，因此保留当前名称。",
  "rename.blocked.episodeTypeUnknown":
    "此文件包含此版本的 Scryer 无法识别其类型的剧集，因此保留当前名称。",
  "rename.blocked.qualityProfileNamesUnavailable":
    "无法读取此作品的质量配置文件名称，因此其文件保留当前名称。",
  "settings.renameFunctionQualityProfileTitle": "质量配置文件",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile} 是文件所属的已添加质量配置文件的名称，主配置文件为空，因此该分组不会出现在主文件名中。带有附加质量配置文件的媒体库需要此标记。",
  "settings.renameTokenQualityProfile": "质量配置文件（仅限附加配置文件）",
  "wanted.decision.heldForOtherProfile": "为另一个质量配置文件保留",
  "notifications.title": "通知",
  "notifications.titleWithCount": "通知（{{count}}）",
  "notifications.empty": "暂无内容",
  "notifications.emptyHint": "已关闭的消息和转到后台的任务会显示在这里。",
  "notifications.background": "后台运行中",
  "notifications.recent": "最近",
  "notifications.clearAll": "全部清除",
  "transcoding.title": "转码",
  "transcoding.disabledByEnvironment":
    "此服务器的托管方已通过 {{variable}} 关闭转码，无法在 Scryer 中开启。",
  "transcoding.refusal.disabledByEnvironment": "此服务器的托管方已关闭转码。",
  "transcoding.tab.settings": "设置",
  "transcoding.tab.profiles": "配置",
  "transcoding.localWorker.machineName": "本机",
  "transcoding.localWorker.heading": "本机的工作节点",
  "transcoding.localWorker.notStarted": "尚未启动",
  "transcoding.localWorker.restartingAt": "将于 {{time}} 重新启动。",
  "transcoding.localWorker.restart": "重启工作节点",
  "transcoding.localWorker.restartStarted": "工作节点正在重启。",
  "transcoding.localWorker.restartConfirmTitle": "重启工作节点？",
  "transcoding.localWorker.restartConfirm":
    "它正在处理一个任务。该任务会返回队列并从头开始。",
  "transcoding.localWorker.exit.ended": "已停止。",
  "transcoding.localWorker.exit.usage":
    "已停止：它拒绝了 Scryer 启动它时使用的参数。",
  "transcoding.localWorker.exit.stateUnusable":
    "已停止：无法使用其状态文件夹。",
  "transcoding.localWorker.exit.scratchUnusable":
    "已停止：无法使用其临时文件夹。",
  "transcoding.localWorker.exit.scratchLocked":
    "已停止：另一个工作节点进程正在使用其临时文件夹。",
  "transcoding.localWorker.exit.notEnrolled": "已停止：它未在 Scryer 注册。",
  "transcoding.localWorker.exit.refused": "已停止：Scryer 拒绝了它。",
  "transcoding.localWorker.exit.coreNotTrusted":
    "已停止：应答的 Scryer 不是它所注册的那一个。",
  "transcoding.localWorker.exit.failed": "出错后已停止。详情见 Scryer 日志。",
  "transcoding.localWorker.exit.killed": "被强行停止。详情见 Scryer 日志。",
  "transcoding.localWorker.exit.linkTimeout":
    "Scryer 已将其停止：它未在规定时间内响应连接。",
  "transcoding.localWorker.exit.startFailed": "无法启动。详情见 Scryer 日志。",
  "transcoding.local.enabledHelp":
    "在这台机器上执行转码任务。开启后会安装 Scryer 的转码工作进程和 ffmpeg，每个版本在使用前都会经过验证。关闭后会将其移除。",
  "transcoding.local.enableTitle": "在这台机器上转码？",
  "transcoding.local.enableDescription":
    "要在这台机器上转码，Scryer 需要安装额外的软件：它的转码工作进程和 ffmpeg。",
  "transcoding.local.enableConfirm": "安装并开启",
  "transcoding.local.disableTitle": "停止在这台机器上转码？",
  "transcoding.local.disableDescription":
    "关闭这台机器上的转码会移除已安装的软件。正在其上运行的任务会停止并返回队列，等待其他工作节点后从头开始。",
  "transcoding.local.disableConfirm": "关闭并移除",
  "transcoding.local.autoUpdateOffTitle": "关闭自动更新？",
  "transcoding.local.autoUpdateOffDescription":
    "关闭更新后，Scryer 将无法更新此软件来修补漏洞。",
  "transcoding.local.autoUpdateOffConfirm": "关闭更新",
  "transcoding.local.autoUpdateHelp":
    "转码工作进程和 ffmpeg 发布新版本时自动安装。新版本通过验证前，继续使用已安装的版本。",
  "transcoding.local.removing": "正在移除已安装的软件…",
  "transcoding.local.installNow": "立即安装",
  "transcoding.managedFfmpeg.unavailable": "此平台没有 Scryer 的 ffmpeg 构建。",
  "transcoding.managedFfmpeg.notInstalled": "未安装。",
  "transcoding.managedFfmpeg.installed": "已安装：{{version}}",
  "transcoding.managedFfmpeg.updateAvailable": "版本 {{version}} 可用。",
  "transcoding.managedFfmpeg.upToDate": "已是最新。",
  "transcoding.managedFfmpeg.notChecked": "尚未检查更新。",
  "transcoding.managedFfmpeg.lastChecked": "上次检查：{{time}}。",
  "transcoding.managedFfmpeg.check": "检查更新",
  "transcoding.managedFfmpeg.outdated":
    "Scryer 的 ffmpeg {{installed}} 过旧，无法读取光盘、显示光盘菜单或生成预览。它仍会执行其他转码。如需处理光盘，请升级到 {{required}}。",
  "transcoding.managedFfmpeg.phase.verifying": "正在验证版本 {{version}}…",
  "transcoding.managedFfmpeg.phase.downloading":
    "正在下载 {{version}}：{{downloaded}} / {{total}}",
  "transcoding.managedFfmpeg.phase.unpacking": "正在解压 {{version}}…",
  "transcoding.managedFfmpeg.lastFailure":
    "上次尝试失败（{{time}}）：{{reason}}",
  "transcoding.managedFfmpeg.autoUpdate": "自动更新",
  "transcoding.managedFfmpeg.enabled": "在这台机器上转码",
  "transcoding.refusal.managedFfmpegHostTooSmall":
    "这台机器是小型主机，因此只在远程工作节点和 SSH 主机上转码。",
  "transcoding.refusal.managedFfmpegNotInstalled": "未安装 Scryer 的 ffmpeg。",
  "transcoding.refusal.managedFfmpegPlatformUnsupported":
    "此平台没有 Scryer 的 ffmpeg 构建。",
  "transcoding.refusal.managedFfmpegInstallInProgress":
    "Scryer 的 ffmpeg 正在安装或更新。",
  "transcoding.refusal.managedFfmpegAlreadyInstalled":
    "Scryer 的 ffmpeg 已安装。请通过更新来更换。",
  "transcoding.refusal.managedFfmpegNoUpdate":
    "没有已知的更新版本的 Scryer ffmpeg。",
  "transcoding.refusal.managedFfmpegReleaseUnreachable":
    "无法下载 ffmpeg 版本。请稍后再试。",
  "transcoding.refusal.managedFfmpegSignatureInvalid":
    "无法验证 ffmpeg 版本的签名，因此未安装任何内容。",
  "transcoding.refusal.managedFfmpegManifestInvalid":
    "Scryer 无法读取 ffmpeg 版本的清单，因此未安装任何内容。",
  "transcoding.refusal.managedFfmpegArchiveMismatch":
    "下载的 ffmpeg 压缩包与其版本不符，因此未安装任何内容。",
  "transcoding.refusal.managedFfmpegArchiveUnsafe":
    "ffmpeg 压缩包含有不安全的条目，因此未安装任何内容。",
  "transcoding.refusal.managedFfmpegBinaryMismatch":
    "压缩包中的 ffmpeg 与其版本不符，因此未安装任何内容。",
  "transcoding.refusal.managedFfmpegWriteFailed":
    "无法在本机保存 Scryer 的 ffmpeg。",
  "transcoding.refusal.managedFfmpegVerificationNotCompiled":
    "此 Scryer 构建无法验证 ffmpeg 版本，因此不会安装任何版本。",
  "transcoding.managedFfmpeg.binaryMissing":
    "此版本的二进制文件缺失。重新安装后即可再次使用 Scryer 的 ffmpeg。",
  "transcoding.refusal.managedFfmpegGlibcTooOld":
    "此 Scryer 的 ffmpeg 构建需要 glibc {{required}} 或更高版本，而本机的 glibc 为 {{host}}，因此未安装任何内容。",
  "transcoding.refusal.managedFfmpegNewBinaryDidNotRun":
    "Scryer 的 ffmpeg {{version}} 已下载，但无法运行，因此未安装。",
  "transcoding.refusal.managedFfmpegNewBinaryDidNotRunKept":
    "Scryer 的 ffmpeg {{version}} 已下载，但无法运行，因此未启用。继续使用 {{kept}}。",
  "transcoding.refusal.managedFfmpegNewBinaryTooOld":
    "Scryer 的 ffmpeg {{version}} 已下载，但报告的版本低于 Scryer 所需，因此未安装。",
  "transcoding.refusal.managedFfmpegNewBinaryTooOldKept":
    "Scryer 的 ffmpeg {{version}} 已下载，但报告的版本低于 Scryer 所需，因此未启用。继续使用 {{kept}}。",
  "transcoding.refusal.managedFfmpegInstallFailed":
    "无法安装 Scryer 的 ffmpeg。详细信息请查看服务器日志。",
  "transcoding.refusal.managedFfmpegRemoveFailed":
    "无法移除 Scryer 的 ffmpeg。Scryer 稍后会重试。",
  "transcoding.managedWorker.heading": "转码工作进程",
  "transcoding.managedWorker.binaryMissing":
    "此版本的工作进程已丢失。请重新安装，以便在本机重新转码。",
  "transcoding.managedWorker.unavailable": "此平台没有转码工作进程的构建。",
  "transcoding.managedWorker.outdated":
    "工作进程 {{installed}} 早于此版本 Scryer 所需的 {{required}}，因此不会启动。请安装 {{required}} 以在本机转码。",
  "transcoding.refusal.managedWorkerNotInstalled": "转码工作进程未安装。",
  "transcoding.refusal.localWorkerSwitchedOff":
    "本机转码已关闭，因此没有可重启的工作节点。",
  "transcoding.refusal.localWorkerNoScratch":
    "Scryer 没有用于转码的临时文件夹，因此本机的工作节点无法运行。",
  "transcoding.refusal.managedWorkerInstallInProgress":
    "转码工作进程的安装或更新已在进行中。",
  "transcoding.refusal.managedWorkerAlreadyInstalled":
    "转码工作进程已安装。请使用更新来更改它。",
  "transcoding.refusal.managedWorkerNoUpdate": "没有已知的转码工作进程新版本。",
  "transcoding.refusal.managedWorkerReleaseUnreachable":
    "无法下载转码工作进程的版本。请稍后重试。",
  "transcoding.refusal.managedWorkerSignatureInvalid":
    "无法验证转码工作进程版本的签名，因此未安装任何内容。",
  "transcoding.refusal.managedWorkerManifestInvalid":
    "Scryer 无法读取转码工作进程版本的清单，因此未安装任何内容。",
  "transcoding.refusal.managedWorkerArchiveMismatch":
    "下载的转码工作进程归档与其版本不符，因此未安装任何内容。",
  "transcoding.refusal.managedWorkerArchiveUnsafe":
    "转码工作进程归档包含不安全的条目，因此未安装任何内容。",
  "transcoding.refusal.managedWorkerBinaryMismatch":
    "转码工作进程归档中的某个程序与其版本不符，因此未安装任何内容。",
  "transcoding.refusal.managedWorkerWriteFailed":
    "无法在本机保存转码工作进程。",
  "transcoding.refusal.managedWorkerVerificationNotCompiled":
    "此 Scryer 构建无法验证转码工作进程的版本，因此不会安装。",
  "transcoding.refusal.managedWorkerGlibcTooOld":
    "此转码工作进程构建需要 glibc {{required}} 或更高版本，而本机为 glibc {{host}}，因此未安装任何内容。",
  "transcoding.refusal.managedWorkerInstallFailed":
    "无法安装转码工作进程。详情请查看服务器日志。",
  "transcoding.refusal.managedWorkerRemoveFailed":
    "无法移除转码工作进程。Scryer 稍后会重试。",
  "transcoding.refusal.managedWorkerNewBinaryDidNotRun":
    "已下载转码工作进程 {{version}}，但无法运行，因此未安装。",
  "transcoding.refusal.managedWorkerNewBinaryDidNotRunKept":
    "已下载转码工作进程 {{version}}，但无法运行，因此未使用。继续使用 {{kept}}。",
  "transcoding.refusal.managedWorkerNewBinaryWrongVersion":
    "已下载转码工作进程 {{version}}，但它报告了不同的版本，因此未安装。",
  "transcoding.refusal.managedWorkerNewBinaryWrongVersionKept":
    "已下载转码工作进程 {{version}}，但它报告了不同的版本，因此未使用。继续使用 {{kept}}。",
  "transcoding.settings.addWindow": "添加时段",
  "transcoding.settings.allowedAlways": "现在可以运行转码。",
  "transcoding.settings.allowedUntil": "现在可以运行转码，直到 {{time}}。",
  "transcoding.settings.blockedOutsideWindow": "现在不在转码时间表内。",
  "transcoding.settings.blockedPaused": "转码已暂停。",
  "transcoding.settings.blockedUntil": "在 {{time}} 之前不在转码时间表内。",
  "transcoding.settings.noWindows": "没有时段：转码可以随时运行。",
  "transcoding.settings.paused": "暂停转码",
  "transcoding.settings.pausedHelp":
    "正在进行的编码会暂停，排队的编码会等待，直到你关闭此项。",
  "transcoding.settings.removeWindow": "移除时段",
  "transcoding.settings.saved": "转码设置已保存。",
  "transcoding.settings.schedule": "时间表",
  "transcoding.settings.scheduleHelp":
    "转码只在这些时段内运行，按此实例的本地时间计算。可以为工作节点单独设置时间表。",
  "transcoding.settings.windowEnd": "结束",
  "transcoding.settings.windowHelp":
    "结束时间不晚于开始时间的时段会跨过午夜；开始和结束相同表示从开始起整整 24 小时。",
  "transcoding.settings.windowStart": "开始",
  "transcoding.settings.windowStartFor": "时段 {{number}} 的开始",
  "transcoding.settings.windowEndFor": "时段 {{number}} 的结束",
  "transcoding.detailsFor": "{{name}} 的详细信息",
  "transcoding.profile.audio": "音频",
  "transcoding.profile.audioCopied": "音轨将原样复制。",
  "transcoding.profile.deleteHelp": "将删除此转码配置。此操作无法撤销。",
  "transcoding.profile.deleteTitle": "删除 {{name}}？",
  "transcoding.profile.empty": "还没有转码配置。",
  "transcoding.profile.reportedBy": "报告者：{{machines}}。",
  "transcoding.profile.noToneMappingMachine":
    "尚无机器报告能将 HDR 转换为 SDR；HDR 源会等待，直到有机器可以转换。",
  "transcoding.profile.new": "新建配置",
  "transcoding.profile.saved": "转码配置已保存。",
  "transcoding.profile.video": "视频",
  "transcoding.profile.videoCopied": "视频将原样复制。",
  "transcoding.profile.title": "转码配置",
  "transcoding.profile.editTitle": "编辑转码配置",
  "transcoding.profile.usedBy": "使用者",
  "transcoding.profile.rules": "规则：",
  "transcoding.profile.notUsed": "未使用",
  "transcoding.profile.copiedUnchanged": "原样复制",
  "transcoding.profile.customArguments": "自定义参数",
  "transcoding.profile.qualityValue": "质量 {{value}}",
  "transcoding.profile.nothingEncoded":
    "视频和音频都已关闭，此配置不会做任何改变。要原样复制光盘，请选择重新封装。",
  "transcoding.profile.kind.ENCODE": "编码",
  "transcoding.profile.kind.REMUX": "重新封装",
  "transcoding.profile.kindHelp.ENCODE": "重新编码视频、音频或两者。",
  "transcoding.profile.kindHelp.REMUX":
    "将蓝光或 DVD 光盘复制为一个 MKV 文件。不会重新编码，其他文件保持不动。",
  "transcoding.profile.videoOffHelp": "关闭时视频原样复制。",
  "transcoding.profile.audioOffHelp": "关闭时每条音轨原样复制。",
  "transcoding.profile.appliesTo": "适用于",
  "transcoding.profile.blurayDiscs": "蓝光或 DVD 光盘",
  "transcoding.profile.remuxDiscs": "复制为一个 MKV",
  "transcoding.profile.otherFiles": "其他所有文件",
  "transcoding.profile.otherFilesLeft": "保持原样",
  "transcoding.profile.discFirst": "首先",
  "transcoding.profile.discFirstValue": "主标题复制为一个 MKV",
  "transcoding.profile.discThen": "然后",
  "transcoding.profile.discThenEncode": "按上面的设置编码",
  "transcoding.profile.discThenRemux": "保持复制时的样子，使用原始编解码器",
  "transcoding.profile.discLpcm": "LPCM 音频",
  "transcoding.profile.discLpcmValue": "存储为 FLAC",
  "transcoding.field.output": "输出",
  "transcoding.hardware.setByArguments": "由视频参数决定",
  "transcoding.help.hardware":
    "优先使用 GPU 会在 GPU 上编码，没有 GPU 能接手任务时改用 CPU。必须使用 GPU 只在 GPU 上编码。",
  "transcoding.expert.videoArguments": "视频参数",
  "transcoding.expert.audioArguments": "音频参数",
  "transcoding.expert.commandLine": "命令行",
  "transcoding.expert.test": "测试",
  "transcoding.expert.testMachine": "测试机器",
  "transcoding.expert.noTestMachine":
    "没有可用于测试的机器。请开启在这台机器上转码、添加 SSH 主机或连接工作节点。",
  "transcoding.expert.testPassed":
    "在 {{machine}} 上通过：{{seconds}} 秒处理 {{frames}} 帧",
  "transcoding.expert.testFailed": "在 {{machine}} 上失败",
  "transcoding.refusal.testNothingToTest": "请添加要测试的视频或音频参数。",
  "transcoding.refusal.testMachineNotFound": "该工作节点已不存在。",
  "transcoding.refusal.testMachineNotConnected": "该工作节点未连接。",
  "transcoding.refusal.testMachineTooOld":
    "该工作节点的版本无法运行测试。请更新后再测试参数。",
  "transcoding.refusal.testMachineBusy":
    "该机器正在运行转码任务。请在任务完成后重试。",
  "transcoding.refusal.testMachineTesting": "该机器已在运行另一项测试。",
  "transcoding.refusal.testConnectionLost": "测试完成前工作节点已断开连接。",
  "transcoding.refusal.testNoAnswer": "工作节点未报告测试的结束情况。",
  "transcoding.refusal.testMachineUnable":
    "工作节点无法运行测试：其 ffmpeg 或临时文件夹不可用。",
  "transcoding.refusal.testTimedOut": "测试未在时间限制内完成。",
  "transcoding.compare.action": "测试并目视检查",
  "transcoding.compare.title": "与源文件比较",
  "transcoding.compare.description":
    "机器复制文件视频中的 30 秒，并用此表单当前的设置（无论是否已保存）编码该副本。两者在此同时播放。",
  "transcoding.compare.caveat": "这仅适用于部分格式，不保证适用于所有格式。",
  "transcoding.compare.titleField": "作品",
  "transcoding.compare.file": "文件",
  "transcoding.compare.noFiles": "此作品没有文件。",
  "transcoding.compare.start": "开始位置",
  "transcoding.compare.run": "比较",
  "transcoding.compare.running": "正在复制并编码该片段…",
  "transcoding.compare.failed": "比较未完成。",
  "transcoding.compare.source": "源文件",
  "transcoding.compare.encode": "编码结果",
  "transcoding.compare.halfSize": "{{half}} · {{size}}",
  "transcoding.compare.play": "播放",
  "transcoding.compare.pause": "暂停",
  "transcoding.compare.position": "播放位置",
  "transcoding.compare.sideBySide": "并排",
  "transcoding.compare.dividerMode": "分割线",
  "transcoding.compare.fullScreen": "全屏",
  "transcoding.compare.exitFullScreen": "退出全屏",
  "transcoding.compare.cannotPlay": "您的浏览器无法播放此文件。",
  "transcoding.compare.loadFailed": "无法加载此文件。",
  "transcoding.refusal.testNoVideoEncode":
    "此配置文件不编码视频，因此没有可比较的内容。",
  "transcoding.refusal.testSourceNotPlayable":
    "比较无法显示 {{codec}} 格式的源视频。",
  "transcoding.refusal.testSourceDolbyVision":
    "比较无法显示 Dolby Vision 配置 {{profile}}。",
  "transcoding.refusal.testStartOutOfRange":
    "开始位置必须在文件范围内，该文件时长 {{seconds}} 秒。",
  "transcoding.refusal.testMachineCannotEncode":
    "该机器没有适用于此配置文件视频的编码器。",
  "transcoding.refusal.testSourceChanged": "机器读取文件时文件发生了变化。",
  "transcoding.qualityProfile.help": "用转码配置转换此质量配置获取的文件。",
  "transcoding.qualityProfile.noProfiles": "还没有转码配置。",
  "transcoding.qualityProfile.createProfile": "创建转码配置",
  "transcoding.qualityProfile.noTranscode": "不转码",
  "transcoding.qualityProfile.original": "原始文件",
  "transcoding.original.placeholder": "选择保留或删除",
  "transcoding.qualityProfile.profile": "转码配置",
  "transcoding.qualityProfile.saved": "转码选择已保存。",
  "transcoding.original.KEEP": "保留原始文件",
  "transcoding.original.DELETE": "删除原始文件",
  "transcoding.originalHelp.KEEP": "编码进入媒体库后，原始文件会保留。",
  "transcoding.originalHelp.DELETE":
    "编码经过验证并进入媒体库后，原始文件会被移除；回收站开启时移入回收站。对于光盘，如果其下载客户端开启了“移除已完成”，整个下载（包括花絮）会被永久删除。种子会先完成做种。",
  "transcoding.mediaInfo.sectionSource": "编码来源",
  "transcoding.mediaInfo.kind": "生成方式",
  "transcoding.mediaInfo.kind.TRANSCODE": "Scryer 转码",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE": "在 Scryer 之外完成的编码",
  "transcoding.queue.action": "转码",
  "transcoding.queue.title": "转码此文件",
  "transcoding.queue.description":
    "Scryer 会用你选择的配置编码此文件，并在其旁保留原文件，除非你选择替换。",
  "transcoding.queue.pickProfile": "选择配置",
  "transcoding.queue.replace": "替换原文件",
  "transcoding.queue.replaceHelp":
    "编码结果进入媒体库后，将按回收站设置删除原文件。",
  "transcoding.queue.queued": "已加入转码队列。",
  "transcoding.queue.retried": "已按转码配置的当前内容重新加入队列。",
  "transcoding.queue.failed": "无法将转码加入队列。",
  "transcoding.mediaInfo.originalReplaced": "原文件已被替换",
  "transcoding.mediaInfo.originalReplacedHelp":
    "此编码所依据的文件此后已被升级、替换或删除。",
  "transcoding.mediaInfo.sourceFile": "源文件",
  "transcoding.mediaInfo.quality": "质量",
  "transcoding.record.button": "转码信息",
  "transcoding.record.title": "转码信息",
  "transcoding.record.description": "Scryer 制作此文件时所用的内容。",
  "transcoding.record.none": "此文件没有保存转码记录。",
  "transcoding.record.sectionProfile": "配置文件设置",
  "transcoding.record.sectionChoices": "自动选择",
  "transcoding.record.sectionInput": "编码器输入",
  "transcoding.record.sectionTool": "转码器",
  "transcoding.record.profile": "配置文件",
  "transcoding.record.revision": "修订版本",
  "transcoding.record.videoEncoder": "视频编码器",
  "transcoding.record.rate": "码率控制",
  "transcoding.record.rate.CRF": "CRF {{value}}",
  "transcoding.record.rate.CQ": "CQ {{value}}",
  "transcoding.record.rate.QUALITY": "质量 {{value}}",
  "transcoding.record.rate.BITRATE": "{{value}} kbps",
  "transcoding.record.preset": "速度预设",
  "transcoding.record.presetSource.PROFILE": "{{preset}}，由配置文件设定",
  "transcoding.record.presetSource.EFFORT_DEFAULT":
    "{{preset}}，编码器针对该强度的默认值",
  "transcoding.record.hdr.SDR": "非 HDR",
  "transcoding.record.hdr.KEPT": "保留 HDR",
  "transcoding.record.hdr.KEPT_WITHOUT_METADATA": "保留 HDR，但不含母版元数据",
  "transcoding.record.hdr.TONE_MAPPED": "HDR 已转换为 SDR",
  "transcoding.record.fields": "隔行扫描",
  "transcoding.record.fields.PROGRESSIVE": "逐行，保持不变",
  "transcoding.record.fields.SOFT_TELECINE": "带下拉标记的电影，保持不变",
  "transcoding.record.fields.HARD_TELECINE":
    "经电视电影转换的电影，反向转换为电影帧率",
  "transcoding.record.fields.INTERLACED": "隔行，按场速率去隔行",
  "transcoding.record.fields.MIXED": "混合或不确定，按场速率去隔行",
  "transcoding.record.fields.UNKNOWN": "此版本未知",
  "transcoding.record.filmRate.APPLIED": "带下拉标记的电影，已设为电影帧率",
  "transcoding.record.filmRate.UNKNOWN": "带下拉标记的电影，此版本未知其结果",
  "transcoding.record.filmRate.KEPT.NO_FIRST_FRAME":
    "带下拉标记的电影，保留源时间：首帧没有时间戳",
  "transcoding.record.filmRate.KEPT.NO_TIME":
    "带下拉标记的电影，保留源时间：有一帧没有时间戳",
  "transcoding.record.filmRate.KEPT.UNEVEN_STEP":
    "带下拉标记的电影，保留源时间：有一帧的显示时长不是 2 或 3 场",
  "transcoding.record.filmRate.KEPT.OFF_RATE":
    "带下拉标记的电影，保留源时间：有一帧不符合电影帧率",
  "transcoding.record.filmRate.KEPT.UNREAD":
    "带下拉标记的电影，保留源时间：无法读取各帧的时间戳",
  "transcoding.record.filmRate.KEPT.OUT_OF_TIME":
    "带下拉标记的电影，保留源时间：读取所有帧耗时过长",
  "transcoding.record.filmRate.KEPT.COMPARISON":
    "带下拉标记的电影，保留源时间：比较会保留源时间",
  "transcoding.record.filmRate.KEPT.UNKNOWN":
    "带下拉标记的电影，保留源时间：此版本未知其原因",
  "transcoding.record.filmRate.atFrame": "{{reason}}（第 {{frame}} 帧）",
  "transcoding.record.bitDepth.SOURCE": "与源相同",
  "transcoding.record.sourceBitDepth": "源位深",
  "transcoding.record.bits": "{{count}} 位",
  "transcoding.record.bits.one": "{{count}} 位",
  "transcoding.record.notices": "未保留的内容",
  "transcoding.record.contentType": "内容类型",
  "transcoding.record.contentType.ANIME": "动漫",
  "transcoding.record.contentType.ANIMATION": "动画",
  "transcoding.record.contentType.ACTION": "动作",
  "transcoding.record.contentType.STANDARD": "标准",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_FACET_ANIME":
    "位于动漫分类",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_EXTERNAL_ID":
    "有动漫目录的 ID",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_TAG":
    "标记为动漫",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIME":
    "类型：动漫",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIMATION":
    "类型：动画",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ACTION":
    "类型：动作",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_NO_SIGNAL":
    "没有指向其他类型的信息",
  "transcoding.record.tuning": "针对内容类型的设置",
  "transcoding.record.tuningChange":
    "{{setting}} 设为 {{after}}（表 {{version}}）",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_EXPERT_PROFILE":
    "无：专家配置文件的设置按原样使用",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_ENCODER":
    "无：此编码器没有按内容类型选择的设置",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_CONTENT":
    "已检测到内容类型；未为其更改任何设置",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_BY_CONTENT_OFF":
    "无：此配置文件不按内容类型选择设置",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NO_VIDEO_ENCODE":
    "无：视频按原样复制",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_CONTENT_UNKNOWN":
    "无：该作品的内容类型未知",
  "transcoding.record.tuningSkipped": "已省略 {{setting}}：{{reason}}",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_NOT_SCRYER_FFMPEG":
    "执行端的 ffmpeg 不是 Scryer 的构建",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_FIELD_NOT_READ":
    "执行端不读取此设置",
  "transcoding.record.tuningSetting.x265Tune": "x265 调校（tune）",
  "transcoding.record.tuningSetting.svtAv1VarianceBoostStrength":
    "SVT-AV1 方差增强强度",
  "transcoding.record.argumentsCutByWorker":
    "工作节点缩短了此命令以符合报告的上限。",
  "transcoding.record.argumentsCutByScryer":
    "Scryer 运行的是完整命令；此记录为符合上限保存了缩短的版本。",
  "transcoding.record.origin.RUN_BY_SCRYER": "Scryer 实际运行的参数",
  "transcoding.record.origin.AWAITING_REPORT": "工作节点尚未报告其运行的参数",
  "transcoding.record.notReportedYet": "尚未报告",
  "transcoding.record.origin.NOT_REPORTED": "工作节点未报告此次运行的参数",
  "transcoding.record.notReported": "未报告",
  "transcoding.record.origin.REPORTED_BY_WORKER": "工作节点实际运行的参数",
  "transcoding.record.commandLine": "命令行",
  "transcoding.record.noArguments": "尚未记录参数。",
  "transcoding.record.refused": "Scryer 无法生成参数（{{code}}）。",
  "transcoding.record.executor": "运行于",
  "transcoding.record.executor.SCRYER_FFMPEG": "Scryer 的 ffmpeg",
  "transcoding.record.executor.SSH_HOST": "SSH 主机",
  "transcoding.record.executor.REMOTE_WORKER": "远程工作节点",
  "transcoding.record.encoderLibrary": "编码器库",
  "transcoding.record.ffmpegVersion": "ffmpeg 版本",
  "transcoding.record.ffmpegRelease": "ffmpeg 发行版本",
  "transcoding.record.distribution": "ffmpeg 构建",
  "transcoding.record.distribution.SCRYER_MANAGED":
    "由 Scryer 管理的 scryer-ffmpeg",
  "transcoding.record.distribution.SCRYER_FORK": "scryer-ffmpeg",
  "transcoding.record.forkReleaseTag": "scryer-ffmpeg 发行版本",
  "transcoding.record.forkLevel": "分支级别",
  "transcoding.field.audioAction": "音轨",
  "transcoding.field.bitDepth": "位深",
  "transcoding.field.bitratePerChannel": "每声道码率",
  "transcoding.field.channels": "声道",
  "transcoding.field.effort": "编码强度",
  "transcoding.field.format": "格式",
  "transcoding.field.hardware": "硬件",
  "transcoding.field.byContent": "按内容类型选择编码器设置",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "语言",
  "transcoding.field.level": "级别",
  "transcoding.field.lossless": "无损音频",
  "transcoding.field.quality": "质量",
  "transcoding.field.qualityScale": "质量（1 到 10）",
  "transcoding.field.resolution": "分辨率",
  "transcoding.help.effort": "强度越高，同等质量下文件越小，但耗时越长。",
  "transcoding.help.byContent":
    "Scryer 会区分动漫、动画与真人内容，并加入编码器为该类画面提供的调校。质量、码率和速度保持你的设置不变。",
  "transcoding.help.qualityScale": "10 为最高质量，文件也最大。",
  "transcoding.help.resolution": "“与来源相同”会保留原始画面尺寸。",
  "transcoding.help.simpleVideo": "在简单级别，位深和编码强度由 Scryer 选择。",
  "transcoding.help.hdr":
    "转换为 SDR 会把 HDR 源转为 SDR，并丢弃其 Dolby Vision；SDR 源按原样编码。H.264 始终是 8 位 SDR。",
  "transcoding.level.SIMPLE": "简单",
  "transcoding.level.INTERMEDIATE": "中级",
  "transcoding.level.EXPERT": "专家",
  "transcoding.levelHelp.SIMPLE": "选择一个质量预设，其余由 Scryer 决定。",
  "transcoding.levelHelp.INTERMEDIATE":
    "将质量设为 1 到 10，并选择 HDR、位深和编码强度。",
  "transcoding.levelHelp.EXPERT": "自行编写 ffmpeg 参数。",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.videoFormat.H264": "H.264",
  "transcoding.resolution.SAME_AS_SOURCE": "与来源相同",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "高质量",
  "transcoding.qualityPreset.BALANCED": "均衡",
  "transcoding.qualityPreset.SMALL_FILE": "较小文件",
  "transcoding.hdr.AUTOMATIC": "自动",
  "transcoding.hdr.TO_SDR": "转换为 SDR",
  "transcoding.hdr.KEEP": "保留 HDR",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION": "保留 HDR，移除 Dolby Vision",
  "transcoding.bitDepth.TEN": "10 位",
  "transcoding.bitDepth.EIGHT": "8 位",
  "transcoding.bitDepth.SAME_AS_SOURCE": "与来源相同",
  "transcoding.effort.SLOW": "慢（文件较小）",
  "transcoding.effort.NORMAL": "普通",
  "transcoding.effort.FAST": "快（文件较大）",
  "transcoding.hardware.PREFER_GPU": "优先使用 GPU",
  "transcoding.hardware.GPU_ONLY": "必须使用 GPU",
  "transcoding.hardware.CPU_ONLY": "仅 CPU",
  "transcoding.help.audioAction.CONVERT_EVERY_TRACK": "音轨编码为 {{format}}。",
  "transcoding.help.audioAction.ADD_STEREO_TRACK":
    "保留原始音轨，并添加一条 {{format}} 立体声音轨。",
  "transcoding.expert.argumentsBlank":
    "已开启但没有参数。请输入 ffmpeg 参数，或将其关闭。",
  "transcoding.expert.needsPermission": "专家模式需要“{{permission}}”权限。",
  "transcoding.expert.videoArgumentsHelp":
    "请用 -c:v 指定编码器，用 -vf 指定滤镜。其他写法（如 -vcodec 或 -filter:v）会被拒绝。",
  "transcoding.expert.audioArgumentsHelp":
    "请用 -c:a 指定编码器，用 -af 指定滤镜。其他写法（如 -acodec 或 -filter:a）会被拒绝。",
  "transcoding.profile.confirmDiscardTitle": "放弃对此配置的更改？",
  "transcoding.profile.confirmDiscardDescription":
    "您对此配置未保存的更改将会遗失。",
  "transcoding.gpu.dolbyVisionRefusedAutomatic":
    "GPU 编码器无法写入 Dolby Vision，因此选择“必须使用 GPU”时，带 Dolby Vision 的媒体文件会被拒绝。",
  "transcoding.gpu.byContentOnCpu":
    "仅在使用 SVT-AV1 或 x265 于 CPU 上编码时生效。",
  "transcoding.gpu.eightBitOnCpu":
    "只有 CPU 编码能输出 8 位，因此高于 8 位的来源会在 CPU 上编码。",
  "transcoding.gpu.eightBitRefused":
    "只有 CPU 编码能输出 8 位，因此选择“必须使用 GPU”时，高于 8 位的来源会被拒绝。",
  "transcoding.gpu.dolbyVisionOnCpu":
    "GPU 编码器无法写入 Dolby Vision，因此带 Dolby Vision 的媒体文件会在 CPU 上编码。",
  "transcoding.gpu.dolbyVisionRefused":
    "GPU 编码器无法写入 Dolby Vision，因此选择“必须使用 GPU”时，带 Dolby Vision 的媒体文件会被拒绝。选择“保留 HDR，移除 Dolby Vision”即可在 GPU 上编码。",
  "transcoding.gpu.effortNvencOnly":
    "在 GPU 上，只有 NVIDIA 编码器会使用编码强度。",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "转换每条音轨",
  "transcoding.audioAction.ADD_STEREO_TRACK": "添加立体声音轨",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "立体声",
  "transcoding.audioChannels.SAME_AS_SOURCE": "与来源相同",
  "transcoding.audioChannels.SURROUND_51": "5.1 环绕声",
  "transcoding.lossless.KEEP": "保留无损音轨",
  "transcoding.lossless.CONVERT": "转换无损音轨",
  "transcoding.audioLanguages.ALL": "所有语言",
  "transcoding.audioLanguages.ORIGINAL_AND_USER": "原始语言和首选语言",
  "transcoding.refusal.audioBitrateNotOffered": "不提供该音频码率。",
  "transcoding.refusal.expertArguments":
    "这些 ffmpeg 参数不适合此配置文件。请确认它们指定了配置文件的编码器。",
  "transcoding.refusal.expertArgumentsNamed":
    "参数指定的 {{argument}} 不是此配置文件的编码器。请用 -c:v 指定配置文件的编码器。",
  "transcoding.refusal.expertText":
    "无法读取 ffmpeg 参数。请闭合所有引号，且不要以反斜杠结尾。",
  "transcoding.refusal.expertTextNamed":
    "无法在 {{argument}} 处读取 ffmpeg 参数。请闭合所有引号，且不要以反斜杠结尾。",
  "transcoding.refusal.expertTooLong": "ffmpeg 参数过长。请缩短。",
  "transcoding.refusal.expertTooLongNamed":
    "以 {{argument}} 开头的参数过长。请缩短。",
  "transcoding.refusal.expertWord":
    "请删除多余的词。输出由 Scryer 自行写入，因此每个词都必须是选项或选项的值。",
  "transcoding.refusal.expertWordNamed":
    "请删除 {{argument}}。输出由 Scryer 自行写入，因此每个词都必须是选项或选项的值。",
  "transcoding.refusal.expertOption":
    "请删除由 Scryer 自行设置或超出编码范围的选项。",
  "transcoding.refusal.expertOptionNamed":
    "请删除 {{argument}}。它由 Scryer 自行设置，或超出了编码范围。",
  "transcoding.refusal.expertNoValue": "有选项缺少值。请为其指定值或将其删除。",
  "transcoding.refusal.expertNoValueNamed":
    "请为 {{argument}} 指定值，或将其删除。",
  "transcoding.refusal.expertSpelling":
    "请用 -c:v 或 -c:a 指定编码器，用 -vf 或 -af 指定滤镜。",
  "transcoding.refusal.expertSpellingNamed":
    "请按接受的形式书写 {{argument}}：视频用 -c:v 和 -vf，音频用 -c:a 和 -af。",
  "transcoding.refusal.expertSpellingAs": "请写成 {{accepted}}。",
  "transcoding.refusal.expertSpellingNamedAs":
    "请将 {{argument}} 写成 {{accepted}}。",
  "transcoding.refusal.expertFilters":
    "请只使用一条滤镜链，滤镜之间用逗号分隔。",
  "transcoding.refusal.expertFiltersNamed":
    "请删除第二个 {{argument}}。请只使用一条滤镜链，滤镜之间用逗号分隔。",
  "transcoding.refusal.expertStreams":
    "音频参数中的元数据选项必须指定音频流，例如 -metadata:s:a。",
  "transcoding.refusal.expertStreamsNamed":
    "{{argument}} 必须指定音频流，例如 -metadata:s:a。",
  "transcoding.refusal.expertEncoder": "请用 -c:v 指定视频编码器。",
  "transcoding.refusal.expertEncoderNamed":
    "请将 {{argument}} 替换为编码器。要保持流不变，请将参数留空。",
  "transcoding.refusal.nameRequired": "请输入名称。",
  "transcoding.refusal.nameTooLong": "名称过长。",
  "transcoding.refusal.profileInUse":
    "有质量配置正在使用此转码配置。请先清除该选择。",
  "transcoding.refusal.profileNameTaken": "已存在同名的转码配置。",
  "transcoding.refusal.profileNotFound": "此转码配置已不存在。",
  "transcoding.refusal.qualityOutOfRange": "质量必须介于 1 到 10。",
  "transcoding.refusal.qualityProfileNotFound": "此质量配置已不存在。",
  "transcoding.refusal.qualityProfileNotSaved":
    "请先保存此质量配置，再为它选择转码配置。",
  "transcoding.refusal.originalNotChosen": "请选择保留还是删除原始文件。",
  "transcoding.refusal.settingNotAtLevel": "{{field}} 在此级别不可用。",
  "transcoding.refusal.settingNotCarriedOut":
    "目前还没有转码能执行 {{field}}。请选择其他值或将其清空。",
  "transcoding.refusal.sdrOnlyFormat": "H.264 始终是 8 位 SDR。",
  "transcoding.refusal.settingRequired": "{{field}} 为必填项。",
  "transcoding.refusal.settingNotForKind": "{{field}} 不适用于重新封装配置。",
  "transcoding.refusal.nothingToEncode":
    "此配置不转换任何内容。请开启视频、音频或两者。",
  "transcoding.refusal.tooManyWindows": "时间表最多可包含 {{max}} 个时段。",
  "transcoding.refusal.unnamedSetting": "某项设置",
  "transcoding.refusal.windowTimeInvalid":
    "时段 {{window}} 的开始或结束时间无效。",
  "transcoding.refusal.windowWithoutDays": "时段 {{window}} 未选择任何日期。",
  "transcoding.refusal.workerScheduleWindowsNotTaken":
    "这里只能设置工作节点自己的时段。",
  "transcoding.refusal.workerAlreadyRevoked": "此工作节点已被吊销。",
  "transcoding.refusal.workerLimitReached": "最多可注册 {{max}} 个工作节点。",
  "transcoding.refusal.workerNameReserved":
    "此名称保留给 Scryer 自行启动的工作节点。请选择不含冒号且不是 local 的名称。",
  "transcoding.refusal.workerStartedByScryer":
    "此工作节点由 Scryer 自行启动。请通过其 SSH 主机或本地工作节点设置进行更改。",
  "transcoding.refusal.workerNameTaken": "已存在同名的工作节点。",
  "transcoding.refusal.pairingNotFound":
    "此工作节点已不再等待。请从其应用中重新连接。",
  "transcoding.refusal.pairingAlreadyRegistered":
    "这台电脑已注册为工作节点。如需重新连接，请先将其从列表中移除。",
  "transcoding.refusal.pairingDisabled":
    "转码已关闭或 Scryer 不接受工作节点连接时，工作节点无法以这种方式连接。",
  "transcoding.refusal.workerNotFound": "此工作节点已不存在。",
  "transcoding.health.scratchNotWritable": "临时工作文件夹未通过写入测试。",
  "transcoding.health.scratchBelowFloor":
    "临时工作文件夹的可用空间低于工作节点所需。",
  "transcoding.health.ffmpegMissing": "未找到 ffmpeg。",
  "transcoding.health.noUsableEncoder":
    "工作节点的 ffmpeg 没有 Scryer 可用的编码器。",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder":
    "工作节点设为仅使用硬件，但没有任何硬件编码器通过测试。",
  "transcoding.health.clockSkew":
    "工作节点的时钟与 Scryer 的时钟相差超出连接允许的范围。",
  "transcoding.health.scratchGroupWritable":
    "临时工作文件夹所属组中的其他用户可以更改其中的文件。请移除该组对此文件夹的写入权限。",
  "transcoding.health.sourceGuardUnavailable":
    "工作节点无法保护 ffmpeg 读取源文件的方式，因此不接受任务。",
  "transcoding.health.probing":
    "工作节点正在启动，仍在测试临时文件夹和 ffmpeg。测试结束后会分配任务。",
  "transcoding.health.paused":
    "工作节点已在其所在机器上暂停。在那里恢复之前，不会分配新任务。",
  "transcoding.health.ffmpegTooOld":
    "工作节点的 ffmpeg {{release}} 早于 Scryer 使用的最低版本 {{minimum}}，因此不会分配任务。",
  "transcoding.health.ffmpegReleaseUnknown":
    "工作节点的 ffmpeg 未报告版本号。Scryer 需要 ffmpeg {{minimum}} 或更高版本，因此不会分配任务。",
  "transcoding.pairing.title": "等待连接",
  "transcoding.pairing.help":
    "在另一台电脑上打开转码应用，并输入此 Scryer 的 URL。应用会显示一个代码，并在此等待五分钟。仅当代码一致时才批准。",
  "transcoding.pairing.empty": "没有正在等待的工作节点。",
  "transcoding.pairing.loadFailed": "无法加载正在等待的工作节点。",
  "transcoding.pairing.code": "代码",
  "transcoding.pairing.address": "地址",
  "transcoding.pairing.timeLeft": "剩余时间",
  "transcoding.pairing.approveTitle": "批准此工作节点？",
  "transcoding.pairing.approveHelp":
    "仅当应用显示相同的代码时才批准。之后该工作节点即可连接并为 Scryer 运行编码。",
  "transcoding.pairing.approved": "{{name}} 已获批准，可以连接。",
  "transcoding.workers.title": "工作节点",
  "transcoding.workers.help":
    "工作节点是为 Scryer 运行 ffmpeg 编码的机器。请在此注册，然后把令牌交给它。",
  "transcoding.workers.empty": "没有已注册的工作节点。",
  "transcoding.workers.register": "注册工作节点",
  "transcoding.workers.registerHelp":
    "为工作节点命名。之后 Scryer 会显示一次用于连接它的令牌。",
  "transcoding.workers.tokenTitle": "{{name}} 的令牌",
  "transcoding.workers.tokenHelp":
    "把此令牌交给工作节点以连接它。令牌只在此时显示，只能使用一次，未使用则会过期。",
  "transcoding.workers.enrolmentHelp":
    "把此注册字符串交给工作节点以连接它。其中包含 Scryer 的网址、其密钥指纹和令牌。它只在此时显示，只能使用一次，未使用则会过期。",
  "transcoding.workers.noAddress":
    "Scryer 没有可提供给此工作节点的地址，因此只显示令牌。请在设置中填写公共 URL，然后移除此工作节点并重新注册，即可获得注册字符串。",
  "transcoding.link.failed":
    "工作节点无法连接：Scryer 无法为其加载密钥。原因请查看 Scryer 的日志。",
  "transcoding.workers.disconnected": "未连接",
  "transcoding.workers.holdsJob": "仍占用一个任务",
  "transcoding.workers.tokenExpires": "令牌过期时间：{{time}}",
  "transcoding.workers.lastSeen": "最后在线：{{time}}",
  "transcoding.workers.lastSeenLabel": "最后在线",
  "transcoding.workers.linkProtocol": "连接协议",
  "transcoding.workers.health": "健康状况",
  "transcoding.workers.healthOk": "未报告问题",
  "transcoding.workers.lastExit": "上次停止",
  "transcoding.workers.busy": "编码中",
  "transcoding.workers.idle": "空闲",
  "transcoding.workers.startingUp": "正在启动",
  "transcoding.workers.takesNoJobs": "不分配任务",
  "transcoding.workers.rename": "重命名",
  "transcoding.workers.revoke": "吊销",
  "transcoding.workers.revokeTitle": "吊销 {{name}}？",
  "transcoding.workers.revokeHelp":
    "该工作节点将无法再连接。在你移除之前，它会保留在此列表中。",
  "transcoding.workers.removeTitle": "移除 {{name}}？",
  "transcoding.workers.removeHelp":
    "该工作节点会从此列表中移除，且无法再连接。",
  "transcoding.workers.runtime": "运行方式",
  "transcoding.workers.runtime.CONTAINER": "容器",
  "transcoding.workers.runtime.NATIVE": "原生",
  "transcoding.workers.runtime.UNKNOWN": "未知",
  "transcoding.workers.status.REVOKED": "已吊销",
  "transcoding.workers.status.AWAITING_ENROLMENT": "等待连接",
  "transcoding.workers.approvedWaiting": "已批准，等待其连接",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "令牌已过期",
  "transcoding.workers.status.NEVER_CONNECTED": "已连接，尚未报到",
  "transcoding.workers.status.SEEN": "已报到",
  "transcoding.workers.system": "系统",
  "transcoding.workers.cpu": "CPU",
  "transcoding.workers.cpuWithThreads": "{{model}}（{{threads}} 线程）",
  "transcoding.workers.memory": "内存",
  "transcoding.workers.scratch": "临时工作空间",
  "transcoding.workers.scratchFreeOfTotal": "{{total}} 中可用 {{free}}",
  "transcoding.workers.scratchKept": "保留了光盘读取的 {{kept}}",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegNotFound": "未找到",
  "transcoding.workers.ffmpegNoRelease": "无版本号",
  "transcoding.workers.ffmpegSource.BUNDLED": "随工作节点提供",
  "transcoding.workers.ffmpegSource.OPERATOR": "在工作节点设置中指定",
  "transcoding.workers.ffmpegSource.PATH": "在系统路径中找到",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Jellyfin 构建版",
  "transcoding.workers.ffmpegSource.UNKNOWN": "来源未知",
  "transcoding.workers.ffmpegBuild.CURRENT": "Scryer 构建版",
  "transcoding.workers.ffmpegBuild.OUTDATED":
    "Scryer 构建版，过旧，无法处理光盘和菜单",
  "transcoding.workers.ffmpegBuild.OUTSIDE": "外部构建版，不处理光盘和菜单",
  "transcoding.workers.encoders": "编码器",
  "transcoding.workers.hardwareEncoders": "硬件编码器",
  "transcoding.workers.standing.behind": "有可用更新：{{version}}",
  "transcoding.workers.standing.behindUnknown": "有可用更新",
  "transcoding.workers.standing.refused": "版本过旧，无法连接；请更新",
  "transcoding.workers.standing.tooNew":
    "版本过新，此 Scryer 不支持；请更新 Scryer",
  "transcoding.workers.standing.latestUnknown": "最新版本未知",
  "transcoding.refusal.tooManyParkedJobs":
    "不分配任务：该工作节点搁置的任务过多。释放它们后即可重新接收任务。",
  "transcoding.refusal.parkedAfterFailedPasses":
    "不分配任务：该工作节点在不同任务上连续多次处理失败。下次签到后将重新接收任务。",
  "transcoding.refusal.subtitleUnsupported":
    "此文件包含转码无法保留的字幕轨道：TTML、图文电视或 Scryer 无法识别的格式。",
  "transcoding.notice.losesHdr10Plus":
    "编码会丢弃源文件的 HDR10+ 动态元数据，仅保留 HDR10。",
  "transcoding.notice.losesEmbeddedCaptions":
    "编码会丢弃源视频中内嵌的隐藏式字幕（{{standards}}）。",
  "transcoding.notice.coverNotCarried": "源文件的封面图片不会带入输出文件。",
  "transcoding.notice.scanUndecided":
    "分析无法判断源视频是否为隔行扫描；编码不会进行去隔行处理。",
  "transcoding.notice.scanUndecidedCounted":
    "分析读取的 {{pictures}} 帧中，{{progressive}} 帧为逐行、{{interlaced}} 帧为隔行，因此无法判断源视频是否为隔行扫描；编码不会进行去隔行处理。",
  "transcoding.notice.chromaSubsampledTo420":
    "源的色度采样为 {{chroma}}；编码为 4:2:0。",
  "transcoding.notice.objectAudioCopied":
    "对象音频音轨（{{objectAudio}}）将原样复制，而不是转换为 Opus。",
  "transcoding.notice.hdrColourIncomplete":
    "HDR 源文件缺少部分色彩描述（{{missing}}）；编码只写入源文件给出的信息。",
  "transcoding.notice.hdrMasteringNotWritten":
    "对于此源文件，编码器 {{encoder}} 不会获得 HDR 母版或亮度级别元数据。",
  "transcoding.refusal.parkedJobNotFound": "该工作节点已不再持有此搁置任务。",
  "transcoding.workers.parkedBadge": "搁置任务：{{count}}",
  "transcoding.workers.parkedJobs": "搁置任务",
  "transcoding.workers.parkedTitle": "{{name}} 上的搁置任务",
  "transcoding.workers.parkedHelp":
    "工作节点在这些任务上以同样的方式反复失败，因此将其搁置。释放任务后即可重新处理。",
  "transcoding.workers.parkedEmpty": "该工作节点没有搁置任务。",
  "transcoding.workers.parkedJob": "任务",
  "transcoding.workers.parkedJobGone": "已不存在的任务",
  "transcoding.workers.parkedRun": "运行",
  "transcoding.workers.parkedReason": "原因",
  "transcoding.workers.parkedStrikes": "连续失败次数",
  "transcoding.workers.parkedAt": "搁置时间",
  "transcoding.workers.parkedRelease": "释放",
  "transcoding.workers.parkedReleaseTitle": "释放此任务？",
  "transcoding.workers.parkedReleaseHelp":
    "该任务不再计入 {{name}}，工作节点可以重新处理它。",
  "transcoding.workers.parkedReason.panicLoop":
    "工作节点在此任务上反复发生 panic。",
  "transcoding.workers.parkedReason.crashLoop": "工作节点在此任务上反复崩溃。",
  "transcoding.workers.parkedReason.unknown": "此 Scryer 不认识的原因。",
  "transcoding.workers.capabilities": "能力",
  "transcoding.capabilities.title": "{{name}} 的能力",
  "transcoding.capabilities.help":
    "该工作节点的 ffmpeg 和硬件在上次签到时报告的内容。",
  "transcoding.capabilities.none": "该工作节点尚未报告其能力。",
  "transcoding.capabilities.unavailable":
    "工作节点无法读取以下 ffmpeg 列表：{{listings}}",
  "transcoding.capabilities.build": "ffmpeg 构建",
  "transcoding.capabilities.licence": "许可证",
  "transcoding.capabilities.compiler": "编译器",
  "transcoding.capabilities.libraries": "库",
  "transcoding.capabilities.libraryBuiltLinked":
    "构建时 {{built}}，运行时 {{linked}}",
  "transcoding.capabilities.configuration": "configure 参数（{{count}}）",
  "transcoding.capabilities.videoEncoders": "视频编码器",
  "transcoding.capabilities.videoEncodersEmpty":
    "此 ffmpeg 没有 Scryer 使用的任何视频编码器。",
  "transcoding.capabilities.hardware": "硬件",
  "transcoding.capabilities.software": "软件",
  "transcoding.capabilities.bitDepths": "位深",
  "transcoding.capabilities.pixelFormats": "像素格式",
  "transcoding.capabilities.profiles": "档次",
  "transcoding.capabilities.hardwareDevices": "设备类型",
  "transcoding.capabilities.gpus": "GPU",
  "transcoding.capabilities.gpusEmpty": "未找到 GPU。",
  "transcoding.capabilities.driver": "驱动程序",
  "transcoding.capabilities.families": "系列",
  "transcoding.capabilities.encodersPassed": "通过测试的编码器",
  "transcoding.capabilities.decodersPassed": "通过测试的解码器",
  "transcoding.capabilities.probes": "硬件测试",
  "transcoding.capabilities.probesEmpty": "未运行任何硬件测试。",
  "transcoding.capabilities.probePassed": "通过",
  "transcoding.capabilities.probeFailed": "失败",
  "transcoding.capabilities.probeKind.ENCODE": "编码",
  "transcoding.capabilities.probeKind.DECODE": "解码",
  "transcoding.capabilities.probeFailure.DEVICE_MISSING": "未找到设备",
  "transcoding.capabilities.probeFailure.SPAWN_FAILED": "无法启动 ffmpeg",
  "transcoding.capabilities.probeFailure.EXITED_NON_ZERO": "ffmpeg 出错退出",
  "transcoding.capabilities.probeFailure.TIMEOUT": "超时",
  "transcoding.capabilities.probeFailure.NO_OUTPUT": "ffmpeg 未产生任何输出",
  "transcoding.capabilities.probeFailure.UNKNOWN": "未知原因",
  "transcoding.capabilities.hwaccels": "硬件解码方式",
  "transcoding.capabilities.listings": "ffmpeg 列表",
  "transcoding.capabilities.decoders": "解码器（{{count}}）",
  "transcoding.capabilities.encoders": "编码器（{{count}}）",
  "transcoding.capabilities.demuxers": "解复用器（{{count}}）",
  "transcoding.capabilities.muxers": "复用器（{{count}}）",
  "transcoding.capabilities.filters": "滤镜（{{count}}）",
  "transcoding.capabilities.bitstreamFilters": "比特流滤镜（{{count}}）",
  "transcoding.capabilities.inputProtocols": "输入协议（{{count}}）",
  "transcoding.capabilities.outputProtocols": "输出协议（{{count}}）",
  "transcoding.capabilities.licence.LGPL21_OR_LATER": "LGPL 2.1 或更高版本",
  "transcoding.capabilities.licence.LGPL3_OR_LATER": "LGPL 3 或更高版本",
  "transcoding.capabilities.licence.GPL2_OR_LATER": "GPL 2 或更高版本",
  "transcoding.capabilities.licence.GPL3_OR_LATER": "GPL 3 或更高版本",
  "transcoding.capabilities.licence.NONFREE": "非自由：不得再分发",
  "transcoding.capabilities.listing.DECODERS": "解码器",
  "transcoding.capabilities.listing.ENCODERS": "编码器",
  "transcoding.capabilities.listing.ENCODER_HELP": "编码器详情",
  "transcoding.capabilities.listing.HWACCELS": "硬件解码方式",
  "transcoding.capabilities.listing.DEMUXERS": "解复用器",
  "transcoding.capabilities.listing.MUXERS": "复用器",
  "transcoding.capabilities.listing.FILTERS": "滤镜",
  "transcoding.capabilities.listing.BITSTREAM_FILTERS": "比特流滤镜",
  "transcoding.capabilities.listing.PROTOCOLS": "协议",
  "transcoding.capabilities.listing.BUILD_CONF": "构建配置",
  "transcoding.capabilities.listing.UNKNOWN": "未知列表",
  "transcoding.capabilities.vendor.virtio": "虚拟 GPU",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS":
    "有 SSH 转码主机通过此代理连接。",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS":
    "有已启用的 SSH 转码主机通过此代理连接。",
  "error.proxyUsedByTranscodeSshHostsNamed":
    "SSH 转码主机 {{name}} 通过此代理连接。请先为它选择其他代理，或将其移除。",
  "error.proxyUsedByEnabledTranscodeSshHostsNamed":
    "已启用的 SSH 转码主机 {{name}} 通过此代理连接。请先将其关闭，或为它选择其他代理。",
  "transcoding.refusal.mappingTooMany":
    "每个工作节点或 SSH 主机最多可有 {{max}} 个存储映射。",
  "transcoding.refusal.mappingPathRequired":
    "映射 {{row}}，{{side}}：请输入路径。",
  "transcoding.refusal.mappingPathTooLong":
    "映射 {{row}}，{{side}}：路径超过 {{max}} 个字符。",
  "transcoding.refusal.mappingPathNotAbsolute":
    "映射 {{row}}，{{side}}：请输入从驱动器或共享根目录开始的完整路径。",
  "transcoding.refusal.mappingPathInvalid":
    "映射 {{row}}，{{side}}：此路径无法映射。",
  "transcoding.refusal.mappingDuplicate":
    "映射 {{row}} 映射的 Scryer 路径已被另一个映射使用。",
  "transcoding.refusal.sshHostNameTaken": "已存在同名的 SSH 主机。",
  "transcoding.refusal.sshHostNotFound": "此 SSH 主机已不存在。",
  "transcoding.refusal.sshHostLimitReached":
    "最多可以添加 {{max}} 个 SSH 主机。",
  "transcoding.refusal.sshHostProxyRequired":
    "请选择连接此主机所用的 SSH 隧道代理。",
  "transcoding.refusal.sshHostProxyNotFound": "该代理已不存在。",
  "transcoding.refusal.sshHostProxyNotSshTunnel":
    "SSH 主机通过 SSH 隧道代理连接。请选择一个。",
  "transcoding.refusal.sshHostProxyDisabled": "请先启用代理，再启用此主机。",
  "transcoding.refusal.sshHostFfmpegPathInvalid":
    "请输入不超过 {{max}} 个字符的完整路径，或留空以使用工作节点自带的 ffmpeg。",
  "transcoding.refusal.sshHostScratchDirRequired":
    "请输入主机上用于编码输出的文件夹。",
  "transcoding.refusal.sshHostScratchDirInvalid":
    "临时文件夹必须是主机上的完整路径，且不超过 {{max}} 个字符。",
  "transcoding.refusal.startedWorkerLinkDown":
    "Scryer 的工作节点连接未在运行，因此它启动的工作节点无法连接。",
  "transcoding.refusal.startedWorkerRevoked":
    "此工作节点已被撤销，因此不会启动。",
  "transcoding.refusal.startedWorkerKeyMismatch":
    "工作节点出示的密钥与 Scryer 为其保存的密钥不同。",
  "transcoding.refusal.startedWorkerProtocolMismatch":
    "工作节点使用的连接版本此 Scryer 不支持。请安装匹配的 scryer-transcode-worker。",
  "transcoding.refusal.startedWorkerHandshakeFailed":
    "与工作节点的连接握手失败。",
  "transcoding.refusal.startedWorkerLinkTimeout":
    "工作节点未在规定时间内响应连接。",
  "transcoding.refusal.startedWorkerNotFound": "Scryer 没有在运行此工作节点。",
  "transcoding.refusal.sshWorkerStreamsMissing":
    "主机启动了工作节点，但没有连接其输入和输出。",
  "transcoding.refusal.sshWorkerNotFound": "主机在该路径上找不到工作节点。",
  "transcoding.refusal.sshWorkerNotExecutable":
    "该路径上的工作节点无法在主机上运行：找不到它或它不可执行，或是为其他架构构建的。",
  "transcoding.refusal.sshWorkerUsage":
    "工作节点不接受 Scryer 的命令行。它可能太旧，无法通过 SSH 运行。",
  "transcoding.refusal.sshWorkerStateUnusable":
    "工作节点无法使用临时文件夹中的状态文件夹。",
  "transcoding.refusal.sshWorkerScratchUnusable":
    "工作节点无法使用临时文件夹。",
  "transcoding.refusal.sshWorkerScratchLocked":
    "另一个工作节点正在使用临时文件夹。",
  "transcoding.refusal.sshWorkerNotEnrolled": "此工作节点未在 Scryer 注册。",
  "transcoding.refusal.sshWorkerRefused": "Scryer 拒绝了此工作节点。",
  "transcoding.refusal.sshWorkerCoreNotTrusted":
    "应答的 Scryer 不是此工作节点所注册的那一个。",
  "transcoding.refusal.sshWorkerStreamNotClean":
    "工作节点启动前，主机上的某些内容输出了文本，通常是 shell 启动文件。请让它在没有终端时不输出任何内容。",
  "transcoding.refusal.sshWorkerFailed": "工作节点因失败而结束。",
  "transcoding.refusal.sshHostWorkerPathRequired":
    "请输入主机上 scryer-transcode-worker 的完整路径。",
  "transcoding.refusal.sshHostWorkerPathInvalid":
    "工作节点路径必须是主机上的完整路径，且不超过 {{max}} 个字符。",
  "transcoding.refusal.sshHostProxyUnusable":
    "此主机的代理缺少 Scryer 连接所需的设置。请检查代理。",
  "transcoding.refusal.sshHostKeyMismatch":
    "主机的 SSH 密钥与其代理中固定的密钥不一致。",
  "transcoding.refusal.sshHostConnectFailed": "Scryer 无法连接到主机。",
  "transcoding.refusal.sshHostAuthFailed": "主机未接受代理的用户和密钥。",
  "transcoding.refusal.sshHostExecRefused": "主机拒绝运行该命令。",
  "transcoding.refusal.sshHostChannelClosed": "命令尚未结束，主机就关闭了它。",
  "transcoding.refusal.sshHostConnectionLost": "与主机的连接已断开。",
  "transcoding.refusal.sshHostScratchDirUnsafe":
    "临时文件夹不能包含 % 或控制字符。",
  "transcoding.mappings.open": "存储映射",
  "transcoding.mappings.title": "{{name}} 的存储映射",
  "transcoding.mappings.help":
    "如果这台机器挂载了 Scryer 的媒体存储，请把 Scryer 看到的每个文件夹映射到这台机器看到的同一文件夹。这样编码会直接在那里读取文件，而不是通过连接传输。",
  "transcoding.mappings.checkHelp":
    "使用映射的文件前，机器会检查它与 Scryer 拥有的文件是否相同。如果不同或无法读取，文件会改为通过连接传输。",
  "transcoding.mappings.empty": "没有存储映射。文件通过连接传输。",
  "transcoding.mappings.add": "添加映射",
  "transcoding.mappings.removeRow": "移除映射 {{row}}",
  "transcoding.mappings.scryerPath": "Scryer 中的路径",
  "transcoding.mappings.hostPath": "这台机器上的路径",
  "transcoding.mappings.path": "路径",
  "transcoding.workerSchedule.title": "{{name}} 的时间表",
  "transcoding.workerSchedule.help":
    "此工作节点何时可以运行编码。暂停转码仍会停止所有工作节点，光盘读取则随时运行。",
  "transcoding.workerSchedule.followInstance": "遵循实例的时间表",
  "transcoding.workerSchedule.ownWindows": "自己的时段",
  "transcoding.workerSchedule.always": "始终允许",
  "transcoding.workerSchedule.noWindows": "还没有时段：请至少添加一个。",
  "transcoding.workerSchedule.outside": "现在不在其时间表内",
  "transcoding.workerSchedule.outsideUntil": "在 {{time}} 之前不在其时间表内",
  "transcoding.threads.open": "CPU 线程",
  "transcoding.threads.openCount": "CPU 线程：{{count}}",
  "transcoding.threads.title": "{{name}} 的 CPU 线程",
  "transcoding.threads.help":
    "这台机器为一次编码的解码、滤镜和软件编码分配的 CPU 线程数。SVT-AV1 按级别而不是按线程设置并行度，因此对它来说这个数字只是近似值。",
  "transcoding.threads.olderWorker":
    "版本太旧、无法读取此设置的工作节点会在不使用它的情况下编码。",
  "transcoding.threads.automatic": "自动：编码的各个部分按这台机器自行选择",
  "transcoding.threads.count": "指定线程数",
  "transcoding.threads.countLabel": "线程",
  "transcoding.refusal.threadsOutOfBounds":
    "请输入 1 到 {{max}} 之间的线程数。",
  "transcoding.refusal.threadsCountMismatch": "请选择自动，或输入整数线程数。",
  "transcoding.sshHosts.title": "SSH 主机",
  "transcoding.sshHosts.help":
    "Scryer 通过 SSH 隧道代理连接并在其上运行 ffmpeg 的机器。与工作节点一样，每台主机一次只运行一个编码任务。",
  "transcoding.sshHosts.add": "添加 SSH 主机",
  "transcoding.sshHosts.edit": "编辑 SSH 主机",
  "transcoding.sshHosts.confirmDiscardTitle": "放弃对此 SSH 主机的更改？",
  "transcoding.sshHosts.confirmDiscardDescription":
    "对此 SSH 主机未保存的更改将会丢失。",
  "transcoding.sshHosts.empty": "尚未添加 SSH 主机。",
  "transcoding.sshHosts.noProxies":
    "SSH 主机通过 SSH 隧道代理连接，但尚未设置任何此类代理。",
  "transcoding.sshHosts.openProxies": "设置代理",
  "transcoding.sshHosts.enabledFor": "启用 {{name}}",
  "transcoding.sshHosts.proxyRemoved": "代理已删除",
  "transcoding.sshHosts.proxyMissingHelp":
    "此主机使用的代理已不存在。请编辑主机并选择其他代理。",
  "transcoding.sshHosts.proxyOffHelp":
    "此主机的代理已关闭，因此不会使用此主机。",
  "transcoding.sshHosts.dialogHelp":
    "Scryer 使用该代理自身的用户、密钥和固定的主机密钥进行连接。",
  "transcoding.sshHosts.proxy": "SSH 隧道代理",
  "transcoding.sshHosts.proxyPlaceholder": "选择代理",
  "transcoding.sshHosts.proxyOffOption": "{{name}}（已关闭）",
  "transcoding.sshHosts.proxyHelp": "仅列出 SSH 隧道代理。",
  "transcoding.sshHosts.ffmpegPath": "ffmpeg 路径",
  "transcoding.sshHosts.ffmpegPathHelp":
    "留空则使用工作节点自带的 ffmpeg。任何其他 ffmpeg 都需要完整路径，不受支持，也不处理光盘或菜单。",
  "transcoding.sshHosts.workerPath": "工作节点路径",
  "transcoding.sshHosts.workerPathHelp":
    "主机上 scryer-transcode-worker 可执行文件的完整路径，例如 /opt/scryer-transcode/scryer-transcode-worker。请将发布压缩包中的其余内容（包括 ffmpeg 文件夹）与它放在一起。",
  "transcoding.sshHosts.scratchDir": "临时文件夹",
  "transcoding.sshHosts.scratchDirHelp": "主机上供编码写入输出的文件夹。",
  "transcoding.sshHosts.workerNotStarted": "尚未启动",
  "transcoding.sshHosts.workerStartingAgainAt": "将于 {{time}} 再次启动。",
  "transcoding.sshHosts.resetWorkerKey": "重置工作节点密钥",
  "transcoding.sshHosts.resetWorkerKeyTitle":
    "要重置 {{name}} 的工作节点密钥吗？",
  "transcoding.sshHosts.resetWorkerKeyHelp":
    "Scryer 会忘记此主机的工作节点出示的密钥，并保存它下次启动时出示的密钥。请在工作节点的状态文件夹丢失或主机重建后执行此操作。它的连接会结束，正在运行的任务会回到队列。",
  "transcoding.sshHosts.resetWorkerKeyDone": "工作节点密钥已重置。",
  "transcoding.sshHosts.removeTitle": "移除 {{name}}？",
  "transcoding.sshHosts.removeHelp":
    "该主机及其存储映射会从此列表中移除。主机上的内容不会改变。",
  "titleArtwork.rowLabel": "图片",
  "titleArtwork.poster": "海报",
  "titleArtwork.background": "背景",
  "titleArtwork.automatic": "自动",
  "titleArtwork.chosenByYou": "由你选择",
  "titleArtwork.change": "更改",
  "titleArtwork.changeArtwork": "更改图片",
  "titleArtwork.dialogTitle": "选择图片",
  "titleArtwork.useAutomatic": "使用自动",
  "titleArtwork.usePoster": "使用此海报",
  "titleArtwork.useBackground": "使用此背景",
  "titleArtwork.noText": "无文字",
  "titleArtwork.unavailable": "不可用",
  "titleArtwork.noLongerListed": "已不在列表中",
  "titleArtwork.resolution": "{{width}}×{{height}}",
  "titleArtwork.empty": "没有可用的图片",
  "titleArtwork.loadFailed": "无法加载图片。",
  "titleArtwork.saveFailed": "无法更改图片。",
  "titleArtwork.languageFilter": "按语言筛选",
  "titleArtwork.optionLabel": "{{source}} 图片，{{language}}",
  "titleArtwork.optionLabelWithSize":
    "{{source}} 图片，{{language}}，{{width}}×{{height}}",
  "titleArtwork.refusal.notFound":
    "此图片已不再为此作品保存。列表已重新加载，请重新选择。",
  "titleArtwork.refusal.unavailable":
    "图片服务器已不再提供此图片。请选择其他图片。",
  "titleArtwork.refusal.fetchFailed":
    "暂时无法获取此图片。未做任何更改，请稍后重试。",
  "wanted.tabSubtitles": "字幕",
  "subtitleMissing.noItems": "没有受监控的文件缺少所需字幕。",
  "subtitleMissing.loadFailed": "无法加载缺少字幕的文件。",
  "subtitleMissing.totalCount": "缺少字幕的文件：{{count}}",
  "subtitleMissing.searchSelected": "搜索所选项 ({{count}})",
  "subtitleMissing.searchAll": "全部搜索",
  "subtitleMissing.searchAllHint": "在后台搜索此列表的前 1000 个文件。",
  "subtitleMissing.selectPage": "选择此页上的所有文件",
  "subtitleMissing.selectFile": "选择 {{name}}",
  "subtitleMissing.columnFile": "文件",
  "subtitleMissing.columnMissing": "缺少的语言",
  "subtitleMissing.stateSearchDue": "待搜索",
  "subtitleMissing.stateNothingFound": "尚未找到；下次搜索 {{time}}",
  "subtitleMissing.selectionInvalid": "请从此列表中选择 1 到 1000 个文件。",
  "subtitleMissing.alreadyRunning": "已有字幕搜索批次正在运行。",
  "subtitle.titleProfileHeading": "字幕配置",
  "subtitle.titleProfileHelp": "为此作品搜索的字幕语言。",
  "subtitle.titleProfileFromLibrary": "媒体库的配置",
  "subtitle.titleProfileFromLibraryNamed": "媒体库的配置 ({{name}})",
  "subtitle.titleProfileSaveFailed": "无法更改字幕配置。",
  "error.reason.SUBTITLES_MISSING_CURSOR_INVALID": "此列表已过期，请重新加载。",
  "settings.sub.upgradeEnabled": "升级不完全匹配的字幕",
  "settings.sub.upgradeEnabledHelp":
    "每 12 小时为 Scryer 在不完全匹配时选择的字幕重新搜索更好的字幕，只有找到明显更好的字幕时才替换。旧文件会移入回收站；回收站关闭时不会替换任何内容。您手动选择、导入或编辑过的字幕永远不会被改动。",
  "settings.sub.upgradeWindowDays": "搜索升级的天数",
  "settings.recycleBinReasonSubtitleUpgrade": "字幕升级",
  "error.reason.SETTINGS_SUBTITLE_UPGRADE_WINDOW_OUT_OF_RANGE":
    "字幕升级期限必须在 1 到 30 天之间。",
  "subtitle.tools.upload": "上传字幕",
  "subtitle.tools.uploadHint":
    "字幕会以 Scryer 的字幕名称保存在视频旁边。现有字幕永远不会被替换。",
  "subtitle.tools.file": "字幕文件",
  "subtitle.tools.language": "语言代码",
  "subtitle.tools.uploaded": "字幕已上传。",
  "subtitle.tools.open": "字幕工具",
  "subtitle.tools.view": "查看",
  "subtitle.tools.shift": "平移",
  "subtitle.tools.resync": "重新同步",
  "subtitle.tools.offsetMs": "偏移（毫秒）",
  "subtitle.tools.previewOnly": "仅预览。磁盘上的文件不会更改。",
  "subtitle.tools.runPreview": "预览",
  "subtitle.tools.truncated": "仅显示字幕的开头部分。",
  "subtitle.tools.shiftedCues": "已平移的字幕条：{{count}}",
  "subtitle.tools.audioTrack": "音轨",
  "subtitle.tools.defaultAudio": "默认音轨",
  "subtitle.tools.reference": "参考字幕",
  "subtitle.tools.noReference": "无",
  "subtitle.tools.embeddedTrack": "内嵌轨道 {{number}}",
  "subtitle.tools.aligned": "已按 {{offset}} 毫秒的偏移对齐。",
  "subtitle.tools.skip.alreadyInSync": "字幕已经同步。",
  "subtitle.tools.skip.offsetTooLarge": "找到的偏移超过允许的最大值。",
  "subtitle.tools.skip.audioUnreadable": "无法读取音轨。",
  "subtitle.tools.skip.formatUnsupported": "同步引擎无法读取此字幕格式。",
  "subtitle.tools.skip.pluginMissing": "字幕同步插件未安装或版本过旧。",
  "subtitle.tools.skip.noMatch": "未找到可靠的对齐结果。",
  "error.reason.SUBTITLES_SUBTITLE_NOT_FOUND": "找不到字幕。",
  "error.reason.SUBTITLES_UPLOAD_EMPTY": "上传的文件为空。",
  "error.reason.SUBTITLES_UPLOAD_UNREADABLE": "无法读取上传的文件。",
  "error.reason.SUBTITLES_UPLOAD_TOO_LARGE": "字幕大于 8 MiB。",
  "error.reason.SUBTITLES_UPLOAD_FORMAT_UNSUPPORTED":
    "请上传 SRT、ASS、SSA 或 WebVTT 字幕。",
  "error.reason.SUBTITLES_UPLOAD_DESTINATION_TAKEN":
    "此文件已有相同语言和标记的字幕。",
  "error.reason.SUBTITLES_TIMING_FORMAT_UNSUPPORTED":
    "只有 SRT、WebVTT、ASS 和 SSA 字幕可以平移。",
  "error.reason.SUBTITLES_SHIFT_OUT_OF_RANGE": "平移在任一方向上最多为十小时。",
  "error.reason.SUBTITLES_RESYNC_REFERENCE_INVALID": "该参考不能用于此字幕。",
  "error.reason.SUBTITLES_RESYNC_AUDIO_TRACK_INVALID":
    "请选择带有语言信息的音轨。",
  "settings.sub.cleanDownloaded": "清理下载和上传的字幕",
  "settings.sub.cleanDownloadedHelp":
    "在保存前，用已安装的清理插件针对该语言的规则处理下载或上传的 SRT 字幕。已在磁盘上的字幕不会被更改。",
  "subtitle.generated": "已生成",
  "subtitle.generate.title": "从图形字幕生成字幕",
  "subtitle.generate.hint":
    "读取 PGS 或 VobSub 字幕，并将识别出的文本保存在视频旁边。绝不会替换现有文件。",
  "subtitle.generate.none": "此文件没有图形字幕。",
  "subtitle.generate.source": "图形字幕",
  "subtitle.generate.start": "开始",
  "subtitle.generate.started": "已开始生成字幕。",
  "subtitle.generate.noPlugin": "无插件",
  "subtitle.generate.kindEmbedded": "轨道",
  "subtitle.generate.kindSup": "SUP 文件",
  "subtitle.generate.kindIdxSub": "IDX/SUB 文件",
  "error.reason.SUBTITLES_GENERATE_SOURCE_INVALID":
    "该图形字幕不适用于此文件。",
  "error.reason.SUBTITLES_GENERATE_TRACK_UNSUPPORTED":
    "此图形字幕轨道的存储方式无法读取。",
  "error.reason.SUBTITLES_GENERATE_INPUT_UNREADABLE": "无法读取图形字幕。",
  "error.reason.SUBTITLES_GENERATE_INPUT_EMPTY": "图形字幕中没有可识别的文本。",
  "error.reason.SUBTITLES_GENERATE_INPUT_TOO_LARGE": "图形字幕太大，无法处理。",
  "error.reason.SUBTITLES_GENERATE_READ_LIMIT":
    "读取此轨道需要读取的视频超出允许范围。",
  "error.reason.SUBTITLES_GENERATE_GENERATOR_UNAVAILABLE":
    "没有已安装的插件能从此图形字幕生成该语言的字幕。",
  "error.reason.SUBTITLES_GENERATE_ALREADY_RUNNING": "此文件的字幕已在生成中。",
  "error.reason.SUBTITLES_GENERATE_DESTINATION_TAKEN":
    "此文件已有相同语言和标记的字幕。",
  "error.reason.SUBTITLES_GENERATE_NOT_RECORDED": "无法记录生成的字幕。",
  "error.reason.SUBTITLES_GENERATE_LANGUAGE_REQUIRED": "请选择字幕语言。",
  "error.reason.SUBTITLES_GENERATE_RESOURCE_UNAVAILABLE":
    "无法下载插件的识别数据。",
  "error.reason.PLUGIN_DESCRIPTOR_RESOURCES_INVALID":
    "插件描述符声明了无效的资源。",
  "error.reason.SUBTITLES_SYNC_PLUGIN_UNAVAILABLE":
    "请安装字幕同步插件以重新同步字幕。",
  "error.reason.SUBTITLES_RESYNC_EMBEDDED_READ_LIMIT":
    "内嵌轨道超出了重新同步读取的视频范围。请改选音轨或外部字幕。",
  "error.reason.SUBTITLES_UPLOAD_NOT_RECORDED": "无法保存字幕。请重试。",
  "subtitle.tools.apply": "应用",
  "subtitle.tools.applyConfirm":
    "当前字幕文件将移入回收站，此版本以相同名称取而代之。",
  "subtitle.tools.applied": "字幕已更改。旧文件在回收站中。",
  "settings.recycleBinReasonSubtitleAdjusted": "字幕平移或重新同步",
  "error.reason.SUBTITLES_APPLY_BUSY":
    "另一个字幕任务正在处理此文件。请稍后再试。",
  "error.reason.SUBTITLES_APPLY_RECYCLE_BIN_UNAVAILABLE":
    "回收站已关闭或无法接收文件，因此无法保留旧字幕。未做任何更改。",
  "error.reason.SUBTITLES_APPLY_FILE_CHANGED":
    "应用更改时字幕文件发生了变化。未替换任何内容；请重新预览。",
  "error.reason.SUBTITLES_APPLY_UNCHANGED": "字幕将保持完全不变。",
  "error.reason.SUBTITLES_APPLY_RESYNC_NOT_ALIGNED":
    "同步引擎未找到新的时间轴，因此没有可应用的内容。",
  "error.reason.SUBTITLES_APPLY_PREVIEW_CHANGED":
    "结果已与预览不同。请重新预览后再应用。",
  "settings.groups.title": "用户组",
  "settings.groups.description":
    "用户组会在成员自己账户的权限之外再授予权限。用户组只会增加访问权限。",
  "settings.groups.create": "创建用户组",
  "settings.groups.edit": "编辑用户组",
  "settings.groups.delete": "删除用户组",
  "settings.groups.empty": "还没有用户组。",
  "settings.groups.descriptionLabel": "描述",
  "settings.groups.allLibraries": "所有媒体库，包括新建的媒体库",
  "settings.groups.members": "成员",
  "settings.groups.membersTitle": "{{name}} 的成员",
  "settings.groups.noMembers": "没有成员。",
  "settings.groups.membersMore": "正在显示 {{total}} 名成员中的 {{shown}} 名。",
  "settings.groups.groupsMore":
    "正在显示 {{total}} 个用户组中的 {{shown}} 个。",
  "settings.groups.addMembers": "添加成员",
  "settings.groups.removeMember": "从用户组移除",
  "settings.groups.ssoBadge": "单点登录",
  "settings.groups.ssoManaged": "由单点登录设置。请在登录提供方处更改。",
  "settings.groups.userGroups": "用户组",
  "settings.groups.summaryApp": "应用：{{permissions}}",
  "settings.groups.summaryAllLibraries": "所有媒体库：{{permissions}}",
  "settings.groups.summaryLibraries": "在所选媒体库（{{count}}）中添加权限",
  "settings.groups.summaryNone": "无权限",
  "settings.groups.deleteConfirm":
    "要删除 {{name}} 吗？其成员（{{count}}）将失去该用户组授予的权限。他们自己账户上的权限保持不变。",
  "settings.groups.created": "已创建用户组 {{name}}。",
  "settings.groups.updated": "已保存用户组 {{name}}。",
  "settings.groups.deleted": "已删除用户组 {{name}}。",
  "settings.groups.membersUpdated": "已更新 {{name}} 的成员。",
  "settings.groups.userGroupsUpdated": "已更新 {{name}} 的用户组。",
  "settings.groups.sourcesTitle": "访问权限来源",
  "settings.groups.sourceOwn": "自己的账户",
  "settings.groups.sourcesEmpty": "没有权限。",
  "error.reason.GROUP_NAME_TAKEN": "已有其他用户组使用该名称。",
  "error.reason.GROUP_NAME_INVALID": "用户组名称最多 100 个字符。",
  "error.reason.GROUP_DESCRIPTION_INVALID": "描述最多 500 个字符。",
  "error.reason.GROUP_LAST_ADMINISTRATOR":
    "此更改会导致没有任何既能登录又拥有全部应用权限的管理员。未做任何更改。",
  "error.reason.GROUP_OWN_ACCESS_REQUIRED":
    "此更改会移除你自己管理用户或权限的权限。未做任何更改。",
  "error.reason.GROUP_MEMBERSHIP_OWNED_BY_SSO":
    "此成员资格由单点登录管理。请在登录提供方处更改。",
  "error.reason.GROUP_TOO_MANY_ITEMS":
    "一次更改中的用户或用户组过多。请分成较小的步骤进行。",
  "error.reason.GROUP_NOT_FOUND": "该用户组已不存在。",
  "error.reason.GROUP_MEMBER_NOT_FOUND": "其中一个用户已不存在。",
  "error.reason.GROUP_LIBRARY_NOT_FOUND": "其中一个媒体库已不存在。",
  "sso.title": "单点登录",
  "sso.description": "允许通过 OpenID Connect 提供商登录。",
  "sso.enabled": "在登录页面显示单点登录",
  "sso.displayName": "提供商名称",
  "sso.issuer": "颁发者 URL",
  "sso.clientId": "客户端 ID",
  "sso.clientSecret": "客户端密钥",
  "sso.clientSecretKept": "已保存。留空则保留当前值。",
  "sso.requiredGroup": "必需的提供商组",
  "sso.requiredGroupHint": "留空时,提供商中的任何人都可以登录。",
  "sso.callbackUrl": "提供商的重定向 URL",
  "sso.callbackUrlMissing": "请先在 设置 → 安全与访问 中设置公开 URL。",
  "sso.addNewUsers": "在首次登录时创建账户",
  "sso.startingGroups": "新账户的组",
  "sso.requireSecondFactor": "同时要求 Scryer 的第二验证因素",
  "sso.caCertificate": "提供商 CA 证书(PEM,可选)",
  "sso.backChannelNote":
    "将提供商的反向通道注销 URL 设为 /auth/oidc/backchannel-logout,这样在提供商处注销时也会结束 Scryer 会话。API 密钥不受影响。",
  "sso.test": "测试",
  "sso.testPassed": "已加载提供商的发现文档和密钥。",
  "sso.testFailed": "无法检查提供商。",
  "sso.saved": "单点登录已保存。",
  "sso.delete": "移除提供商",
  "sso.deleteConfirm":
    "要移除单点登录提供商吗?仅通过它登录的用户将需要其他登录方式。",
  "error.reason.OIDC_STEP_UP_NOT_ALLOWED":
    "请改用身份验证器应用或通行密钥进行确认。",
  "error.reason.OIDC_SIGN_IN_OTHER_BROWSER": "请在开始登录的浏览器中完成登录。",
  "error.reason.WEAVER_LINK_NOT_AVAILABLE": "此 Weaver 不支持连接。",
  "error.reason.WEAVER_LINK_UNREACHABLE": "无法访问 Weaver。",
  "error.reason.WEAVER_LINK_CLIENT_NOT_WEAVER":
    "只有 Weaver 下载客户端可以这样连接。",
  "error.reason.WEAVER_LINK_CLIENT_ADDRESS_INVALID": "下载客户端的地址无效。",
  "error.reason.WEAVER_LINK_BROWSER_ADDRESS_INVALID":
    "浏览器使用的 Weaver 地址无效。",
  "error.reason.WEAVER_LINK_PUBLIC_ADDRESS_REQUIRED":
    "请通过公开 URL 打开 Scryer 再连接，或在设置中更正公开 URL。",
  "error.reason.WEAVER_LINK_FLOW_EXPIRED":
    "连接已过期，或是在其他浏览器中发起的。",
  "error.reason.WEAVER_LINK_BUSY": "等待响应的连接过多。",
  "error.reason.WEAVER_LINK_DENIED": "Weaver 上拒绝了访问。",
  "error.reason.WEAVER_LINK_AUTHORIZATION_REFUSED": "Weaver 拒绝了连接请求。",
  "error.reason.WEAVER_LINK_PERMISSION_LOST": "您已无权更改下载客户端。",
  "error.reason.WEAVER_LINK_REGISTRATION_REFUSED":
    "Weaver 未接受 Scryer 的注册。",
  "error.reason.WEAVER_LINK_ANSWER_INVALID":
    "Weaver 发送了 Scryer 无法使用的响应。",
  "error.reason.WEAVER_LINK_ENDED": "Weaver 已结束此连接。",
  "error.reason.WEAVER_LINK_CLIENT_REJECTED": "Weaver 不再识别 Scryer。",
  "error.reason.WEAVER_LINK_ADDRESS_CHANGED":
    "该地址现在指向的 Weaver 与之前连接的不同。",
  "error.reason.WEAVER_LINK_ACCESS_INSUFFICIENT":
    "Weaver 不允许已连接的应用执行此操作。",
  "error.reason.WEAVER_LINK_FAILED": "Scryer 无法完成连接。",
  "sso.issuerChangeTitle": "要更改颁发者吗?",
  "sso.issuerChangeConfirm":
    "新的颁发者对应另一批用户。所有单点登录关联以及提供商授予的所有组成员身份都将被移除。",
  "sso.linkedAccountCount": "将失去单点登录的用户:{{count}}",
  "sso.mappings": "组映射",
  "sso.mappingsHint":
    "每个提供商组授予一个 Scryer 组。新映射从每个人下次登录时生效。移除映射只会撤销该映射授予的访问权限;手动授予的访问权限不会改变。",
  "sso.mappingProviderGroup": "提供商组",
  "sso.mappingGroup": "Scryer 组",
  "sso.signInWith": "使用 {{name}} 登录",
  "sso.signInFailed": "单点登录未完成。请重试。",
  "sso.claimTitle": "关联你的账户",
  "sso.claimDescription":
    "使用 {{name}} 登录,将其关联到你现有的 Scryer 账户。此链接只能使用一次。",
  "sso.confirmWith": "使用 {{name}} 确认",
  "sso.linkWith": "关联 {{name}}",
  "sso.linkFailed": "无法开始关联。",
  "sso.linked": "单点登录账户已关联。",
  "sso.claimLinkCreate": "创建单点登录链接",
  "sso.claimLinkFailed": "无法创建链接。",
  "sso.claimLinkCopied": "链接已复制。",
  "sso.claimLinkHint":
    "将此一次性链接发送给对方。对方下次单点登录时会关联到此账户。",
  "error.reason.OIDC_PROVIDER_NOT_CONFIGURED": "尚未设置单点登录。",
  "error.reason.OIDC_PUBLIC_URL_REQUIRED":
    "单点登录需要公开 URL。请在 设置 → 安全与访问 中设置。",
  "error.reason.OIDC_DISPLAY_NAME_INVALID":
    "请输入不超过 100 个字符的提供商名称。",
  "error.reason.OIDC_CLIENT_SECRET_REQUIRED": "请输入客户端密钥。",
  "error.reason.OIDC_REQUIRED_GROUP_INVALID": "必需组的名称无效。",
  "error.reason.OIDC_GROUP_MAPPING_INVALID": "该组映射无效。",
  "error.reason.OIDC_SIGN_IN_EXPIRED":
    "登录耗时过长,或是在另一个浏览器中发起的。请重试。",
  "error.reason.OIDC_SIGN_IN_BUSY": "进行中的登录过多。请稍后重试。",
  "error.reason.OIDC_RETURN_PATH_INVALID": "返回的页面无效。",
  "error.reason.OIDC_ACCOUNT_NOT_LINKED":
    "此登录未关联任何 Scryer 账户。请向管理员索取链接。",
  "error.reason.OIDC_ACCOUNT_DISABLED": "此 Scryer 账户无法登录。",
  "error.reason.OIDC_REQUIRED_GROUP_MISSING":
    "你的提供商账户不在允许登录 Scryer 的组中。",
  "error.reason.OIDC_GROUPS_CLAIM_TOO_MANY":
    "你的提供商账户所属的组过多,Scryer 无法读取。",
  "error.reason.OIDC_CLAIM_LINK_INVALID":
    "此链接已过期或已被使用。请索取新链接。",
  "error.reason.OIDC_IDENTITY_ALREADY_LINKED":
    "该提供商账户已关联到另一个 Scryer 账户。",
  "error.reason.OIDC_USER_ALREADY_LINKED": "此 Scryer 账户已关联到提供商账户。",
  "error.reason.OIDC_STEP_UP_SUBJECT_MISMATCH":
    "请使用关联到此 Scryer 账户的提供商账户确认。",
  "error.reason.OIDC_AUTH_TIME_REQUIRED":
    "提供商未说明你的登录时间,因此无法确认你的身份。",
  "error.reason.OIDC_CODE_INVALID": "此登录已过期。请重新登录。",
  "error.reason.OIDC_NOT_LINKED_FOR_STEP_UP":
    "请先在个人资料中关联提供商账户,再用它确认。",
  "settings.sub.ocrTitle": "图形字幕 OCR",
  "settings.sub.ocrEnabled": "从图形字幕生成文本字幕",
  "settings.sub.ocrEnabledHelp":
    "当文件带有所需语言的 PGS 或 VobSub 字幕时，已安装的 OCR 插件会读取它，并将文本保存在视频旁边，而不是向提供商搜索。新文件和升级的文件会立即读取；已在媒体库中的文件等待夜间运行。",
  "settings.sub.ocrLanguages": "可读取的语言：{{languages}}",
  "settings.sub.ocrLanguagesAny": "已安装的插件可读取其拥有模型的所有语言。",
  "settings.sub.ocrBacklogTime": "夜间开始时间",
  "settings.sub.ocrBacklogHours": "运行时长（小时）",
  "settings.sub.ocrBacklogHelp":
    "已在媒体库中的文件会从开始时间起逐个读取，直到运行时长结束。其余文件等待下一晚。",
  "settings.sub.ocrModelNote":
    "某种语言的第一个文件会下载该语言的模型，这可能需要几分钟。",
  "settings.sub.ocrPluginRequiredTitle": "需要 OCR 插件",
  "settings.sub.ocrPluginRequiredDescription":
    "安装 {{plugin}} 以从图形字幕生成文本字幕。",
  "settings.sub.ocrPluginUnavailable": "插件目录中没有 OCR 插件。",
  "settings.sub.ocrPluginDisabled":
    "OCR 插件已安装但已禁用。请在“插件”中启用它，以从图形字幕生成文本字幕。",
  "settings.sub.ocrPluginBlocked": "无法安装 OCR 插件：{{reason}}",
  "settings.sub.cleanupPluginRequiredTitle": "需要清理插件",
  "settings.sub.cleanupPluginRequiredDescription":
    "安装 {{plugin}} 以清理下载和上传的字幕。",
  "settings.sub.cleanupPluginUnavailable": "插件目录中没有清理插件。",
  "settings.sub.cleanupPluginDisabled":
    "清理插件已安装但已禁用。请在“插件”中启用它，以清理下载和上传的字幕。",
  "settings.sub.cleanupPluginBlocked": "无法安装清理插件：{{reason}}",
  "subtitle.tools.cleanup": "修正 OCR 错误",
  "subtitle.tools.cleanupHelp":
    "用已安装的清理插件针对该语言的规则处理此字幕，并预览结果。点击“应用”即可保留。",
  "subtitle.tools.cleanupChanges": "已更改的行：{{count}}",
  "subtitleMissing.ocrImmediate": "等待 OCR",
  "subtitleMissing.ocrBacklog": "夜间 OCR",
  "subtitleMissing.ocrFailed": "OCR 失败",
  "subtitleMissing.ocrFilter": "OCR 状态",
  "subtitleMissing.ocrAll": "所有 OCR 状态",
  "subtitleMissing.ocrNone": "无 OCR",
  "jobs.builtin.SubtitleOcrBacklog.name": "图形字幕 OCR",
  "jobs.builtin.SubtitleOcrBacklog.description":
    "从等待 OCR 的文件的图形字幕轨道逐个生成文本字幕，直到运行时长结束。",
  "jobs.builtinText.Daily_at_the_OCR_start_time_for_the_OCR_run_length":
    "每天于 OCR 开始时间运行，持续 OCR 运行时长",
  "activity.jobs.services.subtitleOcrSchedule": "图形字幕 OCR",
  "activity.jobs.subtitleOcrOutcome.windowEnded":
    "运行时长结束时已停止；其余文件等待下次运行",
  "activity.jobs.subtitleOcrOutcome.filesFailed":
    "部分文件失败；改为向提供商搜索这些文件的字幕",
  "error.reason.SUBTITLES_GENERATE_DISABLED": "字幕设置中已关闭图形字幕 OCR。",
  "error.reason.SUBTITLES_GENERATE_NO_TEXT": "未在此图形字幕中识别出文本。",
  "error.reason.SUBTITLES_GENERATE_OUTPUT_TOO_LARGE":
    "识别出的字幕超过了允许的大小。",
  "error.reason.SUBTITLES_GENERATE_TIMED_OUT":
    "读取此图形字幕耗时过长，已停止。",
  "error.reason.SUBTITLES_GENERATE_FAILED":
    "OCR 插件无法从此图形字幕生成字幕。",
  "error.reason.SUBTITLES_CLEANUP_LANGUAGE_UNSUPPORTED":
    "没有已安装的清理插件针对此字幕的语言提供规则。",
  "error.reason.SUBTITLES_CLEANUP_FORMAT_UNSUPPORTED": "只能清理 SRT 字幕。",
  "error.reason.SUBTITLES_CLEANUP_FAILED": "清理插件无法清理此字幕。",
  "error.reason.SETTINGS_SUBTITLE_OCR_BACKLOG_TIME_INVALID":
    "OCR 开始时间必须是 HH:MM 格式的时间。",
  "error.reason.SETTINGS_SUBTITLE_OCR_BACKLOG_HOURS_OUT_OF_RANGE":
    "OCR 运行时长必须在 1 到 24 小时之间。",
  "pairing.title": "其他设备",
  "pairing.addDevice": "添加设备",
  "pairing.instructions": "扫描二维码，或打开此地址并输入下方的代码。",
  "pairing.newCodeIn": "{{time}} 后更换新代码",
  "pairing.paused":
    "错误代码次数过多，配对已暂停。新代码将在 {{time}} 后显示。",
  "pairing.networkOff": "Scryer 目前只接受本设备的连接。",
  "pairing.noDevices": "尚未配对其他设备。",
  "pairing.deviceLabel": "{{platform}} 上的 {{browser}}",
  "pairing.unknownDevice": "未知设备",
  "pairing.added": "添加于 {{date}}",
  "pairing.qrLabel": "配对二维码",
  "pairing.failed": "出了点问题。",
  "pairing.enterTitle": "配对此设备",
  "pairing.enterDescription":
    "请输入运行 Scryer 的设备上“设置”→“安全”中显示的代码。",
  "pairing.codeLabel": "配对代码",
  "pairing.pair": "配对",
  "pairing.pairing": "正在配对…",
  "error.reason.DEVICE_PAIRING_NOT_OFFERED": "当前没有可用的配对代码。",
  "error.reason.DEVICE_PAIRING_CODE_WRONG": "这不是屏幕上的代码。",
  "error.reason.DEVICE_PAIRING_PAUSED": "错误代码次数过多。",
  "error.reason.DEVICE_PAIRING_DEVICE_LIMIT": "已配对的设备过多。",
  "error.reason.DEVICE_PAIRING_REMOVED": "此设备已被移除。",
  "error.reason.DEVICE_PAIRING_OWN_SCREEN_ONLY":
    "只有运行 Scryer 的设备才能添加或移除设备。",
  "error.reason.DEVICE_PAIRING_SESSION_FIXED": "已配对的设备无法开始其他会话。",
  "tvSetup.keyOk": "OK",
  "tvSetup.keyBack": "返回",
  "tvSetup.hintChoose": "选择",
  "tvSetup.hintMove": "移动",
  "tvSetup.hintBack": "上一步",
  "tvSetup.hintToggle": "开启或关闭",
  "tvSetup.hintItsFolders": "它的文件夹",
  "tvSetup.hintOpenFolder": "打开文件夹",
  "tvSetup.progressCollect": "媒体库",
  "tvSetup.progressStorage": "存储",
  "tvSetup.progressQuality": "画质",
  "tvSetup.progressDownloader": "下载器",
  "tvSetup.progressIndexer": "索引器",
  "tvSetup.welcomeTitle": "设置 Scryer",
  "tvSetup.fromPhoneShort": "用手机",
  "tvSetup.skip": "暂时跳过",
  "tvSetup.recommended": "推荐",
  "tvSetup.phoneWaiting": "正在等待手机或笔记本电脑",
  "tvSetup.phoneTitle": "在手机或笔记本电脑上完成",
  "tvSetup.phoneStep1": "连接到与这台电视相同的网络",
  "tvSetup.phoneStep2": "扫描二维码",
  "tvSetup.phoneStep2Note": "或者在浏览器中打开地址并输入代码。",
  "tvSetup.phoneStep3": "在那里继续",
  "tvSetup.phoneStep3Note": "手机会保持登录状态。可随时在设置中移除。",
  "tvSetup.phoneHere": "还是在这里设置",
  "tvSetup.pairOrOpen": "或者打开此地址并输入代码",
  "tvSetup.pairNetworkOff":
    "目前 Scryer 只响应这台电视。让它也响应家庭网络后，手机或笔记本电脑才能加入。",
  "tvSetup.pairAllow": "允许其他设备",
  "tvSetup.pairAllowNote":
    "Scryer 将重新启动，需要几秒钟。设备仍需输入此屏幕上的代码才能进入。",
  "tvSetup.collectTitle": "你收藏什么？",
  "tvSetup.storageTitle": "媒体库放在哪里？",
  "tvSetup.storageOwn": "Scryer 自己的文件夹",
  "tvSetup.storageInternal": "内部存储",
  "tvSetup.storageRoom": "可用 {{available}}，共 {{total}}",
  "tvSetup.storageRoomUnknown": "可用空间未知",
  "tvSetup.storageSmall": "空间太小，不适合放媒体库",
  "tvSetup.storageNone": "未找到存储设备。",
  "tvSetup.storagePlanTitle": "在 {{name}} 上新建媒体库",
  "tvSetup.storageFits": "按 1080p 可容纳电影：约 {{count}} 部",
  "tvSetup.storageShared": "这台电视上的媒体服务器可以立即读取新文件。",
  "tvSetup.storageOwnPrivate": "其他应用无法读取此文件夹。",
  "tvSetup.storageUse": "使用这块磁盘",
  "tvSetup.chooseFolders": "选择文件夹",
  "tvSetup.foldersTitle": "选择文件夹",
  "tvSetup.foldersBody":
    "适用于已有的媒体库。Scryer 会读取其中的内容，并把新内容整理到旁边。",
  "tvSetup.foldersChoose": "选择一个文件夹",
  "tvSetup.foldersChoosing": "正在选择",
  "tvSetup.foldersChosen": "已选择",
  "tvSetup.foldersLeft": "请为每一项选择文件夹后再继续。",
  "tvSetup.foldersFor": "{{name}} 的文件夹",
  "tvSetup.foldersUp": "上一级文件夹",
  "tvSetup.foldersUse": "使用 {{name}}",
  "tvSetup.foldersNew": "新建文件夹：{{name}}",
  "tvSetup.foldersTooMany": "仅显示前 {{count}} 个文件夹。",
  "tvSetup.foldersAllChosen": "所有文件夹都已选好。",
  "tvSetup.qualityTitle": "画质要多好？",
  "tvSetup.qualityBody":
    "Scryer 追求的画质。它会获取不超过此级别的最佳发布版本，并在出现更好的版本时升级。",
  "tvSetup.qualityFilmSize": "一部电影约占",
  "tvSetup.qualityFits": "可容纳电影（部），约",
  "tvSetup.qualityCounted":
    "按 {{name}} 上的 {{available}} 可用空间计算。电影、剧集和动漫以后可在设置中分别调整。",
  "tvSetup.qualityLater": "电影、剧集和动漫以后可在设置中分别调整。",
  "tvSetup.scryerDoes": "查找并整理",
  "tvSetup.weaverDoes": "下载",
  "tvSetup.weaverLooking": "正在这台电视上查找 Weaver…",
  "tvSetup.weaverHere": "Weaver 就在这台电视上",
  "tvSetup.weaverHereBody":
    "Scryer 会向 Weaver 请求访问权限。你只需在 Weaver 的屏幕上同意一次，无需输入任何内容。",
  "tvSetup.weaverConnect": "连接 Weaver",
  "tvSetup.weaverConnected": "Weaver 已连接",
  "tvSetup.weaverMay": "Scryer 可以",
  "tvSetup.weaverRuns": "Weaver 运行于",
  "tvSetup.weaverOnThisTv": "这台电视",
  "tvSetup.otherDownloader": "使用其他下载器",
  "tvSetup.otherDownloaderNote": "网络中的 SABnzbd、NZBGet、qBittorrent 等",
  "tvSetup.downloaderTitle": "由什么为 Scryer 下载？",
  "tvSetup.weaverNotInstalled": "这台电视上还没有 Weaver。",
  "tvSetup.weaverNotStarted": "Weaver 已在这台电视上，但没有运行。",
  "tvSetup.weaverNotAnswering": "Weaver 没有响应。",
  "tvSetup.weaverNotRecognised":
    "这台电视上的 Weaver 不接受来自此 Scryer 的请求。",
  "tvSetup.weaverNoAddress": "Weaver 没有说明它在哪里运行。",
  "tvSetup.lookAgain": "再检查一次",
  "tvSetup.lookAgainNote": "Weaver 现已安装并在运行",
  "tvSetup.skipDownloaderNote": "Scryer 可以搜索，但暂时不会下载任何内容",
  "tvSetup.weaverWhat": "Usenet 和种子，就在这台电视上",
  "tvSetup.indexerTitle": "有一步需要键盘",
  "tvSetup.indexerBody":
    "索引器是 Scryer 搜索的地方。添加索引器需要地址和一长串密钥，请用手机或笔记本电脑完成。",
  "tvSetup.indexerWaiting": "正在等待索引器",
  "tvSetup.indexerSaved": "已保存一个索引器",
  "tvSetup.indexerPaired": "已配对一部手机或笔记本电脑",
  "tvSetup.indexerPairedNote": "请在那台设备的设置中添加索引器",
  "tvSetup.readyTitle": "Scryer 已准备就绪",
  "tvSetup.readyCollecting": "收藏",
  "tvSetup.readyWeaverHere": "Weaver，在这台电视上",
  "tvSetup.readyAdded": "已添加",
  "tvSetup.readyDownloaderNone": "尚未添加，因此不会下载任何内容",
  "tvSetup.readyIndexerNone": "尚未添加，因此搜索不到任何内容",
  "tvSetup.readyOpen": "打开 Scryer",
  "tvSetup.readyAddIndexer": "添加索引器",
  "tvApp.rail": "主菜单",
  "tvApp.newest": "媒体库中最新",
  "tvApp.recentlyAdded": "最近添加",
  "tvApp.seeAll": "查看全部",
  "tvApp.downloading": "正在下载",
  "tvApp.watchIn": "在 {{server}} 中观看",
  "tvApp.searchBetter": "查找更好的发布资源",
  "tvApp.searchTitle": "搜索",
  "tvApp.searchEpisodes": "搜索缺失的剧集",
  "tvApp.searchStarted": "正在搜索 {{title}}",
  "tvApp.searchSeasonStarted": "正在搜索 {{title}} 第 {{number}} 季",
  "tvApp.searchFailed": "无法开始搜索",
  "tvApp.saveFailed": "无法保存",
  "tvApp.loadFailed": "无法加载",
  "tvApp.emptyHome": "你的媒体库是空的",
  "tvApp.emptyLibrary": "这里还没有内容",
  "tvApp.titleGone": "此影片已不在媒体库中",
  "tvApp.titlesCount": "影片：{{count}}",
  "tvApp.onDisk": "磁盘占用：{{size}}",
  "tvApp.noFile": "尚无文件",
  "tvApp.noFileWatching": "Scryer 正在等待发布资源。",
  "tvApp.noFileNotWatching": "此影片未被监控，因此 Scryer 不会查找它。",
  "tvApp.factHdr": "HDR",
  "tvApp.specials": "特别篇",
  "tvApp.episodesHave": "剧集：{{have}} / {{expected}}",
  "tvApp.activityEmpty": "当前没有下载",
  "tvApp.timeLeft": "剩余 {{time}}",
  "tvApp.searchPrompt": "在你的媒体库中查找影片，或查找要添加的新影片",
  "tvApp.searchNew": "尚未在你的媒体库中",
  "tvApp.addOptions": "选项",
  "tvApp.addTo": "添加到{{library}}",
  "tvApp.alreadyInLibrary": "{{name}}已在你的媒体库中",
  "tvApp.addFailed": "无法添加",
  "tvApp.tomorrow": "明天",
  "tvApp.calendarEmpty": "未来两周没有内容",
  "tvApp.storageEmpty": "还没有媒体库文件夹。",
  "tvApp.seasonEmpty": "这一季还没有剧集",
  "tvApp.searchNewFailed": "无法搜索新影片",
  "tvApp.emptyHomeSearchNote": "搜索电影或剧集即可添加。",
  "label.scrollDownIn": "{{label}}：向下滚动",
  "title.metadataInactive": "元数据未启用",
  "title.table.ratingScryer": "Scryer 评分",
  "label.notApplicable": "不适用",
  "rulePacks.changesAdded": "已添加（{{count}}）",
  "rulePacks.changesChanged": "已更改（{{count}}）",
  "rulePacks.changesRemoved": "已移除（{{count}}）",
  "rulePacks.reviewChanges": "应用前请检查 {{name}} 的更改。",
  "rulePacks.removeConfirm": "移除 {{name}} 及其跟踪的规则？自定义副本会保留。",
  "manualImport.archivePluginRequired":
    "此导入已被阻止，因为下载内容包含压缩文件。请安装、更新或启用压缩包提取插件，然后重新导入。",
  "pending.status.waiting": "等待中",
  "pending.status.standby": "备用",
  "pending.status.processing": "处理中",
  "pending.status.superseded": "已被取代",
  "pending.status.expired": "已过期",
  "pending.status.dismissed": "已忽略",
  "pending.phase.closed": "已关闭",
  "pending.phase.scheduled": "已计划",
  "label.scrollRight": "向右卷动",
  "label.scrollLeft": "向左卷动",
  "transcoding.tab.optical": "光盘",
  "activity.optical": "光盘",
  "optical.settings.title": "光盘",
  "optical.settings.help":
    "从转码工作节点光驱中的蓝光和 DVD 光盘导入电影和剧集。",
  "optical.settings.needsPermission":
    "只有管理系统设置的管理员才能更改光盘设置。",
  "optical.settings.enabled": "从光盘导入",
  "optical.settings.enabledHelp": "关闭时不列出任何光驱，也无法读取任何光盘。",
  "optical.settings.ejectAfterRead": "读取后弹出",
  "optical.settings.ejectAfterReadHelp": "光盘读取成功后打开托盘。",
  "optical.workerDrives": "光驱",
  "optical.driveNumber": "光驱 {{number}}",
  "optical.inspecting": "正在检查…",
  "optical.noDrives": "没有已连接的光驱。",
  "optical.noDrivesHelp":
    "开启从光盘导入并有带光驱的工作节点上线后，光驱会显示在这里。",
  "optical.driveState.EMPTY": "无光盘",
  "optical.driveState.LOADING": "正在载入光盘",
  "optical.driveState.READY": "光盘就绪",
  "optical.driveState.READING": "正在读取",
  "optical.driveState.PERMISSION_DENIED": "无法访问光驱",
  "optical.driveState.UNAVAILABLE": "无响应",
  "optical.driveState.FAULTED": "光驱故障",
  "optical.driveState.UNKNOWN": "未知",
  "optical.discFormat.UNKNOWN": "其他格式",
  "optical.refusal.disabled": "从光盘导入已关闭。",
  "optical.refusal.driveNotFound": "该光驱已不再连接。",
  "optical.refusal.driveBusy": "光驱正忙于读取光盘。",
  "optical.refusal.drivePermissionDenied": "工作节点无法访问光驱。",
  "optical.refusal.discChanged": "光驱中的光盘已更换。请重新检查。",
  "optical.refusal.discRemoved": "光驱是空的。",
  "optical.refusal.anotherDisc":
    "驱动器中是另一张光盘。请放回此导入正在读取的光盘。",
  "optical.refusal.discUnreadable": "无法读取该光盘。",
  "optical.refusal.discCopyProtected":
    "由于此光盘受复制保护，光驱拒绝读取其信息文件。",
  "optical.refusal.discFormatUnsupported": "不支持此光盘格式。",
  "optical.refusal.navigationTooLarge": "光盘的导航文件太大，无法读取。",
  "optical.refusal.readerUnavailable":
    "用于本次读取的读取程序在工作节点上尚未就绪，或无法读取此光盘。",
  "optical.refusal.readerKeysMissing":
    "FreeMKV 没有此光盘的密钥。请用已注册的 MakeMKV 读取；如果是 Blu-ray，也可以添加包含其密钥的密钥文件。",
  "optical.refusal.readerRegistrationRequired":
    "MakeMKV 需要注册密钥才能读取此光盘。",
  "optical.refusal.readerCannotOpen": "读取器无法打开光盘。",
  "optical.refusal.readerFailed": "读取器因错误而停止。",
  "optical.refusal.workerScratchInsufficient":
    "工作节点没有足够的可用空间来读取光盘。",
  "optical.refusal.scratchInsufficient":
    "Scryer 没有足够的可用空间来接收光盘。",
  "optical.refusal.workerDisconnected": "工作节点已断开连接。",
  "optical.refusal.workerBusy":
    "工作节点正忙于其他任务，拒绝了此操作。请重试。",
  "optical.refusal.readIncomplete": "读取在整张光盘读完前就结束了。",
  "optical.refusal.uploadFailed": "从工作节点复制到 Scryer 失败。请重试。",
  "optical.refusal.readerStalled":
    "光盘读取程序不再有进展。如有需要请清洁光盘，然后重试。",
  "optical.refusal.workerFailed": "光驱所在的工作节点发生内部错误。请重试。",
  "optical.refusal.workerRefused":
    "光驱所在的工作节点因自身问题拒绝了操作。请检查工作节点后重试。",
  "optical.refusal.uploadVerificationFailed":
    "从工作节点收到的副本未通过校验。",
  "optical.refusal.selectionStale": "光盘的标题已变化。请重新检查所选内容。",
  "optical.refusal.selectionTooLarge": "选择的标题过多。",
  "optical.refusal.copyExpired": "此光盘的副本已过期。",
  "optical.refusal.previewUnavailable":
    "已连接的工作节点都无法生成预览。请连接一个使用 Scryer ffmpeg 的工作节点。",
  "optical.refusal.previewLimit": "正在运行的预览过多。请稍后重试。",
  "optical.refusal.settingInvalid": "路径过长或包含控制字符。",
  "optical.discFormat.BLU_RAY": "Blu-ray",
  "optical.discFormat.UHD": "UHD Blu-ray",
  "optical.discFormat.DVD": "DVD",
  "optical.refusal.navigationTimedOut": "工作节点未能及时读完光盘的导航文件。",
  "optical.refusal.importNotFound": "此光盘导入已不存在。",
  "optical.refusal.importNotReady": "光盘尚未检查，或其读取已经开始。",
  "optical.refusal.importEnded": "此光盘导入已结束。",
  "optical.refusal.cursorInvalid": "列表已更改，请重新加载。",
  "optical.refusal.ejectFailed": "无法打开光驱托盘。",
  "optical.refusal.workerDisabled": "此工作节点已关闭光盘读取。",
  "optical.refusal.workerFfmpegUnsupported":
    "此工作节点未使用足够新的 Scryer ffmpeg 构建，因此无法读取光盘、显示菜单或生成预览。请更新该工作节点及其 ffmpeg，并且不要为它设置其他 ffmpeg。",
  "optical.refusal.workerPaused":
    "此光驱的工作节点已在其所在机器上暂停。请在那里恢复它，然后重试。",
  "optical.refusal.keyFileNameInvalid": "请为密钥文件使用普通文件名。",
  "optical.refusal.makemkvKeyInvalid":
    "这不是 MakeMKV 注册密钥。请检查是否已完整复制。",
  "optical.refusal.keyFileEmpty": "密钥文件为空。",
  "optical.refusal.keyFileTooLarge": "密钥文件最大为 256 MiB。",
  "optical.refusal.keyFileLimit":
    "Scryer 最多保留 16 个密钥文件。请先移除一个。",
  "optical.refusal.keyFileNotFound": "该密钥文件已不再保留。",
  "optical.refusal.keyFileUploadBusy":
    "正在上传另一个密钥文件。请在其完成后重试。",
  "optical.refusal.menuPictureNotFound": "光盘菜单没有这张图片。",
  "optical.refusal.previewNotFound": "此导入没有这个预览。",
  "optical.refusal.previewCannotBeRemade":
    "无法重新生成此预览：光盘的副本已不再保留。",
  "optical.refusal.previewTimedOut": "预览未能及时生成。",
  "optical.refusal.previewTicketInvalid": "此片段已无法打开。请重新打开。",
  "optical.refusal.previewTicketExpired": "此片段的访问已过期。请重新打开。",
  "optical.drive.import": "导入",
  "optical.drive.continueImport": "继续导入",
  "optical.drive.eject": "弹出",
  "optical.ejected": "光驱托盘已打开。",
  "optical.importCancelled": "光盘导入已取消。",
  "optical.imports.title": "光盘导入",
  "optical.imports.empty": "尚无光盘导入。",
  "optical.importView.title": "光盘导入",
  "optical.discImport.titleHeading": "导入光盘",
  "optical.discImport.chooseTitle": "选择要将此光盘导入的媒体库标题。",
  "optical.discImport.titlePlaceholder": "搜索媒体库",
  "optical.menu.pending": "光盘复制完成后，将显示光盘菜单。",
  "optical.menu.fetchingAhead":
    "正在获取并绘制光盘菜单… 这可能需要较长时间；期间可以选择标题。",
  "optical.import.runInBackground": "转到后台运行",
  "optical.menu.fetchingProtected":
    "正在从光盘读取受保护的菜单：{{read}} / {{total}}",
  "optical.menu.aheadNoRegistration":
    "菜单将在复制之后显示。如果工作节点上的 MakeMKV 已注册，菜单可在复制之前显示。",
  "optical.menu.aheadLibraryMissing":
    "菜单将在复制之后显示：工作节点上未安装 MakeMKV 的库。",
  "optical.menu.aheadLibraryNotLoaded":
    "菜单将在复制之后显示：工作节点上有 MakeMKV 的库，但其系统未能加载它。",
  "optical.menu.aheadNoRoom":
    "菜单将在复制之后显示：工作节点没有足够的可用空间来存放菜单的文件。",
  "optical.menu.aheadCopyProtected":
    "菜单将在复制之后显示：由于光盘的复制保护，工作节点无法提前读取菜单。",
  "optical.menu.aheadStalled":
    "菜单将在复制之后显示：工作节点读取菜单时，光盘不再提供数据。",
  "optical.menu.language": "菜单语言：{{language}}",
  "optical.menu.java":
    "此光盘的菜单是 Java 菜单，无法得知其菜单项播放什么。播放顺序、章节画面和片段仍然可用。",
  "optical.menu.partial":
    "无法完整显示此光盘的菜单，因此可能缺少一些页面、菜单项或图片。",
  "optical.menu.nothing": "此光盘的菜单没有任何可供选择的页面。",
  "optical.menu.cutShort": "此光盘的菜单在任何页面完成之前就已中止绘制。",
  "optical.menu.damaged": "无法显示此光盘的菜单：所需的文件缺失或已损坏。",
  "optical.menu.scrambled": "无法显示此光盘的菜单：其文件仍处于加密状态。",
  "optical.menu.limit": "无法显示此光盘的菜单：它需要的内存或时间超出限额。",
  "optical.menu.none": "此光盘没有菜单。",
  "optical.menu.unreadable":
    "无法读取光盘菜单。播放顺序、章节画面和片段仍然可用。",
  "optical.menu.page": "第 {{number}} 页，共 {{count}} 页",
  "optical.menu.buttonLabel": "按钮 {{number}}：{{action}}",
  "optical.menu.opensPage": "打开菜单第 {{number}} 页",
  "optical.menu.heading": "光盘菜单",
  "optical.menu.enlarge": "放大",
  "optical.menu.selectsTitle": "选中 {{title}}",
  "optical.menu.selectsTitleChapter": "选中 {{title}}，从第 {{chapter}} 章开始",
  "optical.menu.audioTrack": "音轨 {{number}}",
  "optical.menu.subtitleTrack": "字幕轨 {{number}}",
  "optical.menu.angle": "角度 {{number}}",
  "optical.menu.playAll": "依次播放 {{count}} 个标题，不选中任何内容",
  "optical.menu.playAllAs": "以 {{title}} 播放全部，不选中任何内容",
  "optical.menu.titleNotOffered": "播放一个未提供导入的标题",
  "optical.menu.selectsNothing": "在此光盘上不选中任何内容",
  "optical.menu.dependsOn.resume": "继续播放打开菜单时正在播放的标题",
  "optical.menu.dependsOn.before": "播放的内容取决于之前选择或播放过什么",
  "optical.menu.dependsOn.random": "随机播放内容",
  "optical.menu.dependsOn.timer": "播放的内容取决于计时器",
  "optical.menu.dependsOn.selection":
    "播放的内容取决于在另一页面上选中了哪个按钮",
  "optical.menu.dependsOn.position": "播放的内容取决于标题播放到了哪里",
  "optical.menu.dependsOn.unread": "不知道会播放什么：菜单的一部分无法读取",
  "optical.menu.dependsOn.nowhere": "在此光盘上不通向任何内容",
  "optical.menu.dependsOn.limit": "不知道会播放什么：它的命令过长，无法跟踪",
  "optical.menu.dependsOn.unknown": "播放的内容只有在光盘播放时才能确定",
  "activity.opticalWaiting": "等待导入的光盘：{{count}}",
  "optical.discKind.audioCd": "音频 CD",
  "optical.drive.notVideo": "不是视频光盘",
  "optical.drive.imported": "已导入",
  "optical.status.starting": "正在列出标题",
  "optical.start.planTranscodeWith": "使用 {{profile}} 转码",
  "optical.refusal.startFailed": "无法开始导入。请重新开始。",
  "optical.refusal.titleNotDecrypted":
    "此标题有一部分仍处于加密状态。请重新读取。",
  "optical.refusal.titleSyncLost":
    "MakeMKV 为此标题返回了非视频数据。请重新读取。",
  "optical.refusal.titleLibraryEnded":
    "MakeMKV 在读取此标题时停止。请重新读取。",
  "optical.refusal.titleLibraryMissing": "工作节点上未安装 MakeMKV 的库。",
  "optical.refusal.titleLibraryNotLoaded":
    "工作节点上有 MakeMKV 的库，但其系统未能加载它。",
  "optical.refusal.titleDiscNotOpened": "MakeMKV 无法打开光盘。",
  "optical.refusal.titleNoRegistration": "工作节点上的 MakeMKV 未注册。",
  "optical.refusal.titleNotOnDisc": "光盘不包含此标题的全部视频。",
  "optical.refusal.titleReadStopped": "此标题的读取已停止。",
  "optical.refusal.titleReadTimedOut": "读取此标题耗时过长。",
  "optical.refusal.titleNoRoom": "工作节点没有足够的可用空间存放此标题。",
  "optical.refusal.titleNotWritten": "工作节点无法保存此标题。",
  "optical.refusal.titleHelperFailed": "工作节点读取此标题失败。",
  "optical.cause.rangesNotRead": "未能读取所选标题的全部视频。",
  "optical.preview.none": "暂无预览。",
  "optical.earlyPreview.scrambled": "此光盘的预览会在读取期间显示。",
  "optical.earlyPreview.stopped": "预览的生成已停止。",
  "optical.earlyPreview.notSupported": "此工作节点无法在读取前生成预览。",
  "optical.earlyPreview.noTitles": "光盘没有可预览的标题。",
  "optical.earlyPreview.titleLimit": "光盘的标题过多，无法全部预览。",
  "optical.earlyPreview.noPicture": "无法从此标题获取画面。",
  "optical.earlyPreview.clipUnreadable": "无法读取此标题的视频来生成预览。",
  "optical.earlyPreview.decryptFailed": "无法解密光盘的视频来生成预览。",
  "optical.earlyPreview.noRoom": "工作节点没有足够的可用空间存放预览。",
  "optical.earlyPreview.timedOut": "生成预览耗时过长。",
  "optical.earlyPreview.uploadFailed": "预览未能送达 Scryer。",
  "optical.preview.showFrames": "显示章节画面",
  "optical.preview.show": "预览",
  "optical.preview.hide": "隐藏预览",
  "optical.preview.titleNotCopiedYet": "此标题从光盘复制完成后即可预览。",
  "optical.preview.readFailed": "无法读取光盘，因此没有可用于生成预览的副本。",
  "optical.preview.selectedTitlesOnly":
    "预览需要整张光盘的副本。此次导入仅复制您选择的标题。",
  "optical.preview.discOnWorker":
    "预览需要 Scryer 上有光盘的副本。此光盘保留在读取它的工作节点上。",
  "optical.preview.waiting": "正在等待可生成预览的工作节点…",
  "optical.preview.running": "正在生成预览…",
  "optical.preview.failed": "无法生成预览。",
  "optical.preview.remake": "重新生成",
  "optical.preview.gone": "此预览已不再保留。",
  "optical.preview.readIncomplete":
    "无法生成此预览：光盘副本中缺少它所需的文件。",
  "optical.preview.sheet": "画面，第 {{number}} 张",
  "optical.status.inspecting": "正在检查",
  "optical.status.inspectionFailed": "检查失败",
  "optical.status.inspected": "已检查",
  "optical.status.queued": "排队中",
  "optical.status.reading": "正在读取",
  "optical.status.heldForDisc": "等待光盘",
  "optical.status.waitingForWorker": "等待工作节点",
  "optical.status.readFailed": "读取失败",
  "optical.status.readPaused": "已暂停",
  "optical.status.awaitingSelection": "选择标题",
  "optical.status.importing": "正在导入",
  "optical.status.titleFailed": "有一个标题失败",
  "optical.status.completed": "已完成",
  "optical.status.cancelled": "已取消",
  "optical.status.expired": "已过期",
  "optical.status.failed": "失败",
  "optical.status.attentionUnknown": "此导入需要处理。",
  "optical.progress.needsYou": "需要您处理",
  "optical.progress.starting": "正在工作节点上开始读取光盘",
  "optical.progress.workerReadOf":
    "正在工作节点上读取光碟：{{read}} / {{total}}",
  "optical.progress.checkingOf":
    "正在工作节点上检查已读取的内容：{{checked}} / {{total}}",
  "optical.progress.copyOf": "正在复制到 Scryer：{{received}} / {{total}}",
  "optical.progress.copySoFar": "正在复制到 Scryer：已复制 {{received}}",
  "optical.progress.resuming":
    "正在继续之前的读取：已接收 {{received}} / {{total}}",
  "optical.action.view": "查看",
  "optical.action.review": "审核",
  "optical.reader.freemkv": "FreeMKV",
  "optical.reader.makemkv": "MakeMKV",
  "optical.reader.dvdcss": "libdvdcss（内置，用于 DVD）",
  "optical.reader.makemkvNetwork":
    "MakeMKV 运行时会通过网络联系其开发商，Scryer 无法关闭此行为。",
  "optical.place.worker":
    "从光盘读取的内容保留在读取它的工作节点上。该节点制作标题，并且只将标题发送到 Scryer。",
  "optical.place.profileEncodes":
    "由于读取光盘的工作节点既无法按质量配置文件对标题进行编码，也无法制作标题供其他工作节点编码，从光盘读取的内容将发送到 Scryer。",
  "optical.place.discFormat": "由于这是 DVD，整张光盘将发送到 Scryer。",
  "optical.place.titlesNotChosen":
    "由于读取前未选择标题，整张光盘将发送到 Scryer。",
  "optical.place.workerTooOld":
    "由于该工作节点的版本无法从自己的副本制作标题，从光盘读取的内容将发送到 Scryer。",
  "optical.place.workerCannotCopy":
    "由于该工作节点无法复制标题，从光盘读取的内容将发送到 Scryer。",
  "optical.place.workerGetsNoJobs":
    "由于读取光盘的工作节点目前不会被分配转码任务，从光盘读取的内容将发送到 Scryer。",
  "optical.place.workerLacksRoom":
    "由于该工作节点没有足够的可用空间来制作标题，从光盘读取的内容将发送到 Scryer。",
  "optical.place.alreadyStarted":
    "由于先前的读取已发送部分内容，从光盘读取的内容将发送到 Scryer。",
  "optical.reader.ready": "{{reader}} 就绪",
  "optical.reader.missingExecutable": "{{reader}}：未安装",
  "optical.reader.missingKeys": "{{reader}}：缺少密钥文件",
  "optical.reader.missingRegistration": "{{reader}}：缺少注册",
  "optical.import.disc": "光盘",
  "optical.import.unlabelled": "无标签光盘",
  "optical.import.noTitle": "尚未选择标题",
  "optical.import.copyKeptUntil": "副本保留至 {{date}}",
  "optical.film.target": "导入到",
  "optical.film.targetHidden": "您无权查看为此光盘选择的影片。",
  "optical.film.qualityProfile": "质量配置：{{profile}}",
  "optical.film.chooseTitle": "选择此光盘中哪个标题是电影。只导入该标题。",
  "optical.mapping.discTitle": "光盘标题",
  "optical.mapping.episodes": "剧集",
  "optical.mapping.overlap": "该剧集也在另一个标题上",
  "optical.split.chaptersOf": "{{title}}，第 {{chapters}} 章",
  "optical.split.chapterOf": "{{title}}，第 {{chapters}} 章",
  "optical.split.open": "按章节拆分",
  "optical.split.heading": "按章节拆分{{title}}",
  "optical.split.intro": "勾选每个单集开始的章节。每个单集将成为单独的文件。",
  "optical.split.chapterAt": "第 {{chapter}} 章 · {{time}}",
  "optical.split.cutClean": "干净的起点",
  "optical.split.cutInside": "单集可以从这里开始，但切点不够干净。",
  "optical.split.cutNotPossible":
    "单集不能从这里开始：光盘在此章节没有安全的切点。",
  "optical.split.lastChapter": "使用的最后一章",
  "optical.split.useWhole": "使用整个标题",
  "optical.split.followMenu": "按光盘菜单拆分",
  "optical.split.unused": "未使用的章节：{{chapters}}",
  "optical.split.parentNotOffered":
    "已按章节拆分。请将单集分配给下面的各部分。",
  "optical.split.cleared":
    "已取消关联，因为其标题的拆分方式已更改或不再列出：{{episodes}}",
  "optical.split.noMenu": "未拆分：光盘没有可显示单集起点的菜单。",
  "optical.split.menuNotRead": "尚未拆分：光盘菜单还未读取。",
  "optical.split.noChapterButtons":
    "未拆分：光盘菜单中没有按钮指向此标题的章节。",
  "optical.split.startsUnclear":
    "未拆分：光盘菜单没有清楚显示每个单集从哪里开始。",
  "optical.split.separateTitles": "未拆分：光盘已将各单集列为单独的标题。",
  "optical.split.notSplittable": "此标题无法按章节拆分。",
  "optical.mapping.partOf": "{{title}} 的第 {{number}} 项",
  "optical.mapping.playsParts": "依次播放其 {{count}} 个项目",
  "optical.mapping.playAllNotOffered":
    "全部播放：依次播放光碟的其他标题，不会导入。",
  "optical.mapping.possiblePlayAll":
    "依次播放列表中的两个标题。请关联此标题，或关联那两个标题。",
  "optical.mapping.menuButton": "{{title}} 的菜单按钮",
  "optical.mapping.chooseEpisodes": "{{title}} 的剧集",
  "optical.mapping.chooseEpisodesPlaceholder": "选择剧集",
  "optical.mapping.playClip": "播放片段",
  "optical.makemkvKey.title": "MakeMKV 注册密钥",
  "optical.makemkvKey.help":
    "可选。会发送给每个使用 MakeMKV 读取光盘且没有自己注册的工作节点。工作节点自己的注册优先。",
  "optical.makemkvKey.label": "注册密钥",
  "optical.makemkvKey.note": "加密存储。Scryer 不会再次显示它。",
  "optical.makemkvKey.set": "已保存注册密钥。",
  "optical.makemkvKey.replace": "替换",
  "optical.makemkvKey.savedStatus": "MakeMKV 注册密钥已保存。",
  "optical.makemkvKey.removedStatus": "MakeMKV 注册密钥已移除。",
  "optical.registration.worker": "MakeMKV 注册：工作节点自己的注册",
  "optical.registration.scryer": "MakeMKV 注册：来自 Scryer 的密钥",
  "optical.registration.unregistered": "MakeMKV 注册：无",
  "optical.registration.unsupported":
    "MakeMKV 注册：只能在工作节点上设置，它不接受来自 Scryer 的密钥",
  "optical.registration.unknown": "MakeMKV 注册：来源未知",
  "optical.registration.keyUnused":
    "MakeMKV 使用工作节点主机上已有的注册。工作节点持有的密钥未被使用。",
  "optical.registration.enter": "输入密钥",
  "optical.keyFiles.title": "你的密钥文件",
  "optical.keyFiles.help":
    "可选。你添加的密钥文件会发送给每个读取光盘的工作节点，作为其已有密钥的补充。",
  "optical.keyFiles.never": "Scryer 从不下载密钥。只发送你在此添加的文件。",
  "optical.keyFiles.add": "添加密钥文件",
  "optical.keyFiles.empty": "尚未添加密钥文件。工作节点使用其已有的密钥。",
  "optical.keyFiles.added": "添加于 {{date}}",
  "optical.keyFiles.heldBy": "持有的工作节点：{{count}}",
  "optical.keyFiles.unrecorded": "没有记录的密钥文件",
  "optical.keyFiles.unrecordedHelp":
    "它位于 Scryer 的密钥文件夹中，但不在数据库中，例如在恢复较旧的备份之后。它不会发送给工作节点。在您移除之前，Scryer 会一直保留它。",
  "optical.keyFiles.addedStatus": "已添加密钥文件。",
  "optical.keyFiles.removedStatus": "已移除密钥文件。",
  "optical.keyFiles.uploading": "正在上传密钥文件… {{percent}}%",
  "optical.workers.startedWithout":
    "此工作节点启动时未启用光盘读取，因此无法在此开启。",
  "optical.workers.readDiscs": "读取光盘",
  "optical.refusal.selectionLocked":
    "所选标题已在复制或已在媒体库中，因此无法再更改选择。",
  "optical.refusal.selectionInvalid":
    "这些标题不能一起导入。请选择此光盘中的标题，每个只选一次。",
  "optical.refusal.episodesRequired":
    "请为每个选中的标题指定剧集，或将其排除。",
  "optical.refusal.episodeChosenTwice":
    "此标题包含的某一集也在另一个标题上。每一集只能指定给一个标题。",
  "optical.refusal.episodeNotInTitle":
    "此标题上有一集不属于该剧集的分集。请重新选择它的剧集。",
  "optical.refusal.episodeSeasonsMixed":
    "此标题的剧集来自不同的季。一个标题只能包含同一季的剧集。",
  "optical.refusal.titlePlayAll":
    "此标题会依次播放其他选中的标题。请将其排除。",
  "optical.refusal.titleDuplicate":
    "此标题播放的内容与另一个选中的标题相同。请只选择其中一个。",
  "optical.refusal.titleUnsupported":
    "Scryer 无法复制此标题：光盘读取器无法识别其内容。请不要选择它。",
  "optical.unsupportedCause.HOLDS_ON_STILL": "其中一部分会停在静止画面。",
  "optical.unsupportedCause.CLIP_TRACKS_DIFFER":
    "它的各个片段的视频、音频和字幕轨道不完全相同。",
  "optical.unsupportedCause.CLIP_DESCRIPTION_UNUSABLE":
    "光盘上对其中一个片段的描述无法使用。",
  "optical.unsupportedCause.CLIP_FORMATS_DIFFER":
    "它的各个片段的视频或音频格式不完全相同。",
  "optical.unsupportedCause.CLIP_UNSUPPORTED":
    "其中一个片段的格式 Scryer 无法读取。",
  "optical.refusal.titleNavigationUnsupported":
    "Scryer 无法跟踪光盘如何播放此标题，因此无法得知其内容。",
  "optical.refusal.titleStill": "此标题是静止画面。",
  "optical.refusal.titleRepeatsClip":
    "此标题会多次播放光盘的同一部分，就像菜单背后的循环画面。",
  "optical.refusal.titleDeleted": "在放置此标题之前，媒体库中的标题已被删除。",
  "optical.refusal.importCancelled": "在放置此标题之前，导入已被取消。",
  "optical.refusal.titleNotRetryable":
    "没有标题在缺少文件的情况下结束，因此无需重试。",
  "optical.refusal.readNotAcceptable":
    "没有所选标题在等待读取未能完整读取的文件，因此没有可接受的读取。",
  "optical.refusal.profileNotFound":
    "该质量配置文件或其使用的转码配置已不存在。请选择其他质量配置文件。",
  "optical.workers.title": "光盘读取",
  "optical.workers.help":
    "Scryer 是否在各工作节点上读取光盘，以及各工作节点拥有的读取器。",
  "optical.workers.empty": "没有已连接的工作节点读取光盘。",
  "optical.workers.unnamed": "未命名的工作节点",
  "optical.workers.builtIn": "内置",
  "optical.title.running": "复制中",
  "optical.title.placed": "已在媒体库",
  "optical.title.held": "已暂缓",
  "optical.title.failed": "失败",
  "optical.title.cancelled": "已取消",
  "optical.import.chosenTitles": "所选标题",
  "optical.import.titlesPlaced": "{{total}} 个中有 {{placed}} 个已在媒体库",
  "optical.import.confirm": "确认选择",
  "optical.import.retry": "重试",
  "optical.import.retryAll": "全部重试",
  "optical.import.unreadableHeld":
    "此标题的部分内容可能未被读取：{{files}}。按原样使用此次读取，或清洁光盘后重新读取。",
  "optical.import.readsDisagreeHeld":
    "两次读取光盘时，以下文件的数据不同：{{files}}。按原样使用第一份副本，或清洁光盘后重新读取。",
  "optical.import.acceptRead": "使用此次读取",
  "optical.import.acceptReadAll": "全部使用此次读取",
  "optical.import.unlistedTitle": "光盘已不再列出的标题",
  "optical.refusal.driveReadError":
    "光盘的一部分无法读取。原因可能是光盘本身（划痕、污迹或灰尘），也可能是光驱。请从中心向外轻轻擦拭光盘，然后重新读取。如果再次停止，请换一台光驱试试。",
  "optical.refusal.readHashMismatch":
    "读取的部分内容与光盘自身的校验和不符。再读取一次通常即可解决。",
  "optical.refusal.readsDisagree": "两次读取光盘时，同一文件的数据不同。",
  "optical.refusal.readerAuthRefused":
    "光驱不允许读取器解锁此光盘。请再读取一次，或在下方选择其他读取器。",
  "optical.refusal.readerDriveUnresolved":
    "MakeMKV 无法确定此光盘在哪个光驱中，因此未读取任何内容。请再读取一次，或在下方选择其他读取器。",
  "optical.refusal.titleNotMapped": "MakeMKV 不单独提供此标题。",
  "optical.refusal.titleTooLarge":
    "此标题超出了为其预留的空间，因此未发送。请重新读取。",
  "optical.refusal.titlesModeUnavailable":
    "工作节点的 MakeMKV 无法读取单个标题。Scryer 会改为读取整张光盘。",
  "optical.refusal.titleScanRequired": "请先用 MakeMKV 列出光盘的标题。",
  "optical.refusal.titleScanTimedOut":
    "MakeMKV 列出光盘标题耗时过长。Scryer 会改为读取整张光盘。",
  "optical.refusal.titleNotOffered":
    "所选标题中有无法单独读取的标题。请选择其他标题。",
  "optical.refusal.titleNotListed": "MakeMKV 未列出此标题。",
  "optical.refusal.titleClipNotOffered":
    "MakeMKV 仅将其作为更长标题的一部分提供。",
  "optical.refusal.titleListedMoreThanOnce":
    "MakeMKV 列出了多个可能是此标题的标题。",
  "optical.refusal.titleClipsDiffer":
    "MakeMKV 中的此标题播放的是其他视频文件。",
  "optical.refusal.titleUndescribed":
    "MakeMKV 提供的此标题信息过少，无法单独读取。",
  "optical.refusal.pieceRangeInvalid": "此标题中没有这些章节。",
  "optical.refusal.piecesOverlap":
    "所选的两个部分包含同一章节。每个章节只能属于一个部分。",
  "optical.refusal.pieceMultiAngle": "此标题有多个摄像机角度，无法拆分。",
  "optical.refusal.pieceCutInsideClip":
    "光盘在其中一个章节没有安全的切点。请让单集从其他章节开始。",
  "optical.refusal.pieceStartUnclear":
    "Scryer 无法确定其中一个章节在光盘上的起点。请选择其他章节。",
  "optical.refusal.titlePartOfClip":
    "此标题仅播放视频文件的一部分，MakeMKV 无法单独读取该部分。",
  "optical.refusal.titleReadError":
    "无法为此标题读取光盘。请清洁光盘，然后重新读取。",
  "optical.refusal.titleHashMismatch":
    "收到的此标题与工作节点读取的不一致。请重新读取。",
  "optical.refusal.titleReadFailed":
    "MakeMKV 无法为此标题生成文件。请重新读取。",
  "optical.refusal.titleNotRead": "此标题未读取。请重新放入光盘并再次读取。",
  "optical.refusal.workerCopyGone":
    "工作节点已没有此光盘的副本。请重新放入光盘并再次读取。",
  "optical.refusal.workerCopyDamaged":
    "工作节点上此光盘的副本已损坏。请重新放入光盘并再次读取。",
  "optical.read.stoppedTitle": "读取在结束前停止了",
  "optical.read.stoppedUnknown": "读取因 Scryer 无法确定的原因停止。",
  "optical.read.nothingLost":
    "没有任何损失：光盘和你的选择保持不变，可以重新开始读取。",
  "optical.read.earlierKept":
    "上一次读取及其所有文件均已保留。你仍可将其用于下面的标题，或重新读取光盘。",
  "optical.read.triedHeading": "已尝试的读取器",
  "optical.read.triedFinished": "已完成",
  "optical.read.triedSame": "因上述原因停止",
  "optical.read.workerSaid": "工作节点的说明",
  "optical.cause.driveCheck": "开始读取前无法检查光驱。",
  "optical.cause.navigation": "无法读取光盘的导航文件。",
  "optical.cause.menuClips": "工作节点无法获取用于绘制光盘菜单的文件。",
  "optical.cause.scratchRoom": "工作节点没有足够的可用空间来复制光盘。",
  "optical.cause.rereadRoom":
    "工作节点没有足够的可用空间在保留的文件之外再次复制光盘。",
  "optical.cause.scratchFolder": "工作节点无法准备其工作文件夹。",
  "optical.cause.notStarted": "此读取程序不能用于这张光盘，因此没有启动。",
  "optical.cause.output": "工作节点无法理解读取程序的报告。",
  "optical.cause.message": "读取程序给出自己的消息后停止。",
  "optical.cause.error": "读取程序报告了错误。",
  "optical.cause.exited": "读取程序出错退出。",
  "optical.cause.killed": "工作节点的系统终止了读取程序。",
  "optical.cause.noEnd": "读取程序停止时没有说明结果。",
  "optical.cause.noTree": "读取程序已结束，但没有留下可用的光盘副本。",
  "optical.cause.imageNotUnpacked": "工作节点无法解包读取程序生成的光盘副本。",
  "optical.cause.dvdNotOpened": "libdvdcss 无法打开此光盘。",
  "optical.cause.dvdKeyNotFound": "libdvdcss 找不到此光盘视频的密钥。",
  "optical.cause.dvdStillScrambled": "libdvdcss 读取的部分视频仍处于加密状态。",
  "optical.cause.dvdKeyWrong": "libdvdcss 找到的密钥与此光盘的视频不匹配。",
  "optical.cause.dvdNotPlaced":
    "光盘没有说明其全部视频所在的位置，因此 libdvdcss 无法读取。",
  "optical.cause.dvdSectorNotRead": "libdvdcss 无法读取此光盘的部分视频。",
  "optical.cause.dvdChecksFailed":
    "libdvdcss 已读取光盘，但视频未通过检查，因此没有发送任何内容。",
  "optical.cause.scanTimedOut": "列出光盘标题耗时过长。",
  "optical.cause.scanTooLarge": "MakeMKV 给出的光盘标题列表过大或不完整。",
  "optical.cause.fileNotReported": "读取程序始终没有报告光盘的某个文件已复制。",
  "optical.cause.fileIncomplete": "读取程序只复制了某个文件的一部分。",
  "optical.cause.fileMissing": "读取程序的副本中缺少一个文件。",
  "optical.cause.fileAmbiguous": "工作节点无法判断哪个已复制的文件才是所需的。",
  "optical.cause.fileLength": "某个已复制的文件大小不正确。",
  "optical.cause.fileUnopened": "工作节点无法打开某个已复制的文件。",
  "optical.cause.folder": "工作节点无法在读取程序的副本中查找文件。",
  "optical.cause.upload": "无法将某个文件从工作节点发送到 Scryer。",
  "optical.cause.fileKept": "工作节点无法删除其已发送文件的副本。",
  "optical.cause.keptInUse": "工作节点仍在使用此次读取先前尝试所保留的文件。",
  "optical.cause.damaged": "部分文件包含读取程序无法读取的内容。",
  "optical.cause.unvouched":
    "所有文件都已复制，但读取程序无法确认它们是否正确。",
  "optical.cause.readsDisagree": "两次读取光盘时，部分文件的数据不同。",
  "optical.cause.notHeld": "正在读取的光盘已不在光驱中。",
  "optical.cause.titleNotSent": "部分所选标题未复制。",
  "optical.cause.titleNotMapped": "MakeMKV 没有提供与此标题匹配的单个标题。",
  "optical.cause.titleTooLarge": "标题超出了为其预留的空间。",
  "optical.cause.titleNoFile": "MakeMKV 没有为此标题生成文件。",
  "optical.upload.refused": "Scryer 拒绝了该文件。",
  "optical.upload.busy": "Scryer 过于繁忙，无法接收该文件。",
  "optical.upload.timedOut": "Scryer 未及时响应。",
  "optical.upload.connection": "与 Scryer 的连接失败。",
  "optical.upload.sourceUnreadable": "工作节点无法读取正在发送的文件。",
  "optical.upload.sourceDamaged":
    "工作节点保留待发送的文件在从光盘读取后已发生变化。",
  "optical.upload.storeFull": "Scryer 的转码临时文件夹已满。",
  "optical.upload.storeFailed": "Scryer 无法写入其转码临时文件夹。",
  "optical.upload.chunkMismatch": "文件的一部分到达时与发送的内容不一致。",
  "optical.upload.incomplete": "文件的部分内容未送达。",
  "optical.upload.stopped": "工作节点停止了发送。",
  "optical.upload.workerFailed": "工作节点发生内部错误。",
  "optical.fact.file": "文件：{{file}}",
  "optical.fact.affected": "受影响：{{count}}/{{total}}",
  "optical.fact.files": "受影响的文件：{{count}}",
  "optical.fact.read": "已从光盘读取：{{read}}/{{total}}",
  "optical.fact.expected": "预期：{{size}}",
  "optical.fact.found": "实际：{{size}}",
  "optical.fact.needed": "需要：{{size}}",
  "optical.fact.free": "可用：{{size}}",
  "optical.fact.code": "代码：{{code}}",
  "optical.read.gotAsFar":
    "读取停止时，{{total}} 中已有 {{received}} 到达 Scryer。",
  "optical.read.readerLabel": "下次读取使用的读取器",
  "optical.read.readerAutomatic": "自动",
  "optical.read.readerAutomaticHelp":
    "对于 DVD，先用 libdvdcss。然后在 MakeMKV 已注册时用 MakeMKV，再用 FreeMKV。",
  "optical.read.readerAlone": "只使用此读取器，不回退。",
  "optical.read.again": "重新读取",
  "optical.attempt.of": "第 {{attempt}} 次尝试，共 {{most}} 次",
  "optical.attempt.filesKept": "已完成并保留的文件：{{finished}} / {{total}}",
  "optical.attempt.nextAt": "下次尝试：{{time}}",
  "optical.attempt.paused":
    "所有尝试均失败。已完成的文件会保留：重试可从这些文件继续，或取消导入。",
  "optical.attempt.lastFailure": "上次失败：{{reason}}",
  "optical.read.hashesUnverified":
    "本次读取无法校验光盘的校验和，因此其文件在未校验的情况下读取。",
  "optical.disc.removable": "可以取出光盘了。",
  "optical.disc.ejected": "光盘已弹出，可以取出。",
  "optical.disc.ejectFailed": "光盘未弹出：{{reason}} 可以手动取出。",
  "optical.import.cancelDescription":
    "此次导入以及为其从光盘读取的所有内容都会被丢弃。已放入媒体库的标题保持不变。",
  "optical.import.keepImport": "保留导入",
  "optical.refusal.readUnvouched":
    "读取器结束时未报告问题，但无法确认已完整读取此标题。",
  "optical.refusal.existingFilesUnanswered":
    "所选的某一集或电影已有文件。请指明是否替换。",
  "optical.refusal.existingFileKept":
    "媒体库中已有此标题的文件，且回答是保留它。",
  "optical.refusal.dolbyVisionLost":
    "使用此质量配置文件会使某个所选标题丢失 Dolby Vision。请选择原样复制视频的质量配置文件，或不选该标题。",
  "optical.refusal.profileNotEncodable":
    "没有已连接的工作节点能使用此质量配置文件编码。请连接能够编码的工作节点，或选择其他配置文件。",
  "optical.refusal.titleFailed": "此标题失败，且 Scryer 未记录原因。请重试。",
  "optical.status.titleHeld": "有一个标题需要处理",
  "optical.refusal.readNotDescrambled":
    "从此光盘读取的部分内容仍处于加密状态，无法播放。请清洁光盘后重新读取。",
  "optical.refusal.readIncompleteTitle":
    "从此光盘读取的内容在此标题结束之前就中断了。请清洁光盘后重新读取。",
  "optical.import.notDescrambledHeld":
    "此标题的一部分仍处于加密状态，无法播放：{{files}}。请清洁光盘后重新读取，或按现状使用本次读取。",
  "optical.import.incompleteHeld":
    "本次读取在此标题结束之前就中断了：{{files}}。请清洁光盘后重新读取，或按现状使用本次读取。",
  "optical.evidence.vouched": "已检查：此标题已完整读取。",
  "optical.evidence.damaged": "已检查：此标题的一部分已损坏。",
  "optical.evidence.notDescrambled": "已检查：此标题的一部分仍处于加密状态。",
  "optical.evidence.incomplete": "已检查：此标题缺少结尾部分。",
  "optical.evidence.inconclusive": "已检查，但无法确定此标题是否已完整读取。",
  "optical.evidence.badAt":
    "{{size}} 已损坏，首处位于 {{file}} 的扇区 {{sector}}。",
  "optical.import.unvouchedHeld":
    "读取器未报告问题，但无法确认已完整读取此标题：{{files}}。按原样使用此次读取，或重新读取光盘。",
  "optical.start.series": "读取光盘并导入标题 ({{count}})",
  "optical.start.film": "读取光盘并导入电影",
  "optical.start.planTitles": "仅读取所选标题 ({{count}})",
  "optical.start.planDisc": "读取整张光盘",
  "optical.start.planSize": "约 {{size}}",
  "optical.start.planRemux": "保留为 Remux",
  "optical.start.planRemuxSize": "保留为约 {{size}} 的 Remux",
  "optical.start.planTranscode": "转码",
  "optical.start.cannot": "此次导入还不能开始。{{reason}}",
  "optical.start.profileNotEncodable":
    "转码配置文件“{{profile}}”编码为 {{format}}，但没有已连接的工作节点能做到。请连接能够编码的工作节点，或选择其他质量配置文件。",
  "optical.start.paused": "转码已暂停。光盘可以读取，但其标题会等到转码恢复。",
  "optical.start.scheduleOpens":
    "此工作节点的转码计划将于 {{time}} 开放。光盘现在可以读取；其标题从那时起编码。",
  "optical.start.scheduleNever":
    "此工作节点的转码计划从不允许编码。光盘可以读取，但其标题会等到计划更改。",
  "optical.answers.heading": "此次导入的问题",
  "optical.answers.profileOfTitle": "作品自己的配置文件",
  "optical.answers.dolbyVision":
    "使用此质量配置文件会使以下标题丢失 Dolby Vision：{{titles}}。请选择原样复制视频的配置文件，或不选这些标题。",
  "optical.answers.unvouched": "如果读取器未报告问题，则使用此次读取",
  "optical.answers.unvouchedHelp":
    "有些读取器无法确认每个文件都已完整读取。已报告损坏的标题仍会等你处理。",
  "optical.answers.existing": "媒体库中已有以下标题的文件：{{titles}}",
  "optical.answers.replace": "替换现有文件",
  "optical.answers.replaceHelp":
    "与任何升级一样，只有新文件就位后才会移除旧文件。",
  "optical.answers.keep": "保留现有文件",
  "optical.answers.keepHelp": "除非你更改此回答，否则不会导入光盘中的该标题。",
  "optical.answers.given": "你的回答",
  "optical.answers.unvouchedHeld": "读取器无法确认已完整读取的标题会等你处理。",
  "optical.answers.unvouchedUsed": "如果读取器未报告问题，则使用其读取结果。",
  "optical.answers.unvouchedUsedBy":
    "如果读取器未报告问题，则使用其读取结果。由 {{name}} 于 {{time}} 接受。",
  "optical.answers.existingReplaced": "现有文件会被替换。",
  "optical.answers.existingKept": "现有文件会被保留。",
  "optical.answers.nothingAsked": "此次导入无需回答任何问题。",
  "optical.answers.save": "保存回答",
  "optical.mapping.change": "更改",
  "optical.mapping.details": "{{title}} 的详细信息",
  "optical.mapping.remove": "移除 {{title}}",
  "optical.mapping.removed": "已移除",
  "optical.mapping.restore": "重新添加 {{title}}",
  "optical.mapping.notImported": "不导入",
  "optical.assign.playAll":
    "此按钮会依次播放所有剧集，因此无法关联到单个剧集。请点击该剧集本身的按钮。",
  "optical.assign.listing": "正在将 {{title}} 加入列表…",
  "optical.assign.notImportable": "{{title}} 无法导入，因此未关联任何内容。",
  "optical.assign.buttonHolds": "{{action}}；包含 {{episodes}}",
  "optical.suggestions.otherTitle":
    "TheDiscDB 收录了此光盘，但不是此剧集的光盘，因此没有建议。",
  "optical.suggestions.filled": "由 Scryer 填写",
  "networkShares.title": "网络共享",
  "networkShares.help": "Scryer 会自行连接到 NAS 或其他计算机上的共享。",
  "networkShares.empty": "尚无网络共享。",
  "networkShares.share": "共享",
  "networkShares.passwordKeep": "留空以保留当前密码",
  "networkShares.domain": "域（可选）",
  "networkShares.requireEncryption": "要求加密连接",
  "networkShares.add": "添加共享",
  "networkShares.changeAccount": "更改账户",
  "networkShares.checking": "正在检查…",
  "networkShares.space": "可用 {{available}}，共 {{total}}",
  "networkShares.protectionEncrypted": "加密连接",
  "networkShares.protectionSigned": "已签名的连接，未加密",
  "networkShares.protectionUnprotected": "未受保护的连接",
  "networkShares.failed": "网络共享请求失败。",
  "networkShares.noSharesFound": "服务器未向此账户提供任何共享。",
  "error.reason.NETWORK_SHARE_HOST_INVALID": "服务器必须是主机名或 IP 地址。",
  "error.reason.NETWORK_SHARE_NAME_INVALID": "请输入一个共享名称，不含斜杠。",
  "error.reason.NETWORK_SHARE_PORT_INVALID": "端口必须在 1 到 65535 之间。",
  "error.reason.NETWORK_SHARE_ACCOUNT_INVALID": "用户名、密码或域过长。",
  "error.reason.NETWORK_SHARE_ALREADY_ADDED": "此共享已添加。",
  "error.reason.NETWORK_SHARE_LIMIT": "无法再添加网络共享。",
  "error.reason.NETWORK_SHARE_NOT_FOUND": "此网络共享已不存在。",
  "error.reason.NETWORK_SHARE_IN_USE": "媒体库文件夹或回收站位于此共享上。",
  "error.reason.NETWORK_SHARE_HOST_NOT_FOUND": "找不到服务器名称。",
  "error.reason.NETWORK_SHARE_UNREACHABLE": "无法连接到服务器。",
  "error.reason.NETWORK_SHARE_CONNECTION_REFUSED": "服务器拒绝了连接。",
  "error.reason.NETWORK_SHARE_TIMED_OUT": "服务器未及时响应。",
  "error.reason.NETWORK_SHARE_CONNECTION_LOST": "与服务器的连接已断开。",
  "error.reason.NETWORK_SHARE_SIGN_IN_REFUSED": "服务器拒绝了用户名或密码。",
  "error.reason.NETWORK_SHARE_GUEST_ONLY": "服务器以访客身份登录了此账户。",
  "error.reason.NETWORK_SHARE_SESSION_REFUSED": "服务器拒绝为此账户打开会话。",
  "error.reason.NETWORK_SHARE_ENCRYPTION_UNAVAILABLE": "服务器无法加密连接。",
  "error.reason.NETWORK_SHARE_ENCRYPTION_REQUIRED":
    "服务器要求加密，这需要用户名和密码。",
  "error.reason.NETWORK_SHARE_SHARE_NOT_FOUND": "服务器上没有该名称的共享。",
  "error.reason.NETWORK_SHARE_ACCESS_DENIED": "此账户无权打开该共享。",
  "error.reason.NETWORK_SHARE_BAD_ANSWER": "无法读取或信任服务器的响应。",
  "error.reason.NETWORK_SHARE_NOT_BUILT_IN": "此 Scryer 版本无法连接网络共享。",
  "error.reason.NETWORK_SHARE_MEDIA_INSPECTION_UNSUPPORTED":
    "无法从网络共享读取光盘映像和媒体诊断。",
  "error.reason.NETWORK_SHARE_FAILED": "无法使用该共享。",
  "networkShares.stepServer": "服务器",
  "networkShares.stepAccount": "账户",
  "networkShares.chooseServer": "选择服务器",
  "networkShares.searchAgain": "重新搜索",
  "networkShares.searching": "正在网络中查找文件服务器…",
  "networkShares.searchFailed": "无法搜索网络。",
  "networkShares.noServersFound": "没有文件服务器响应。",
  "networkShares.unnamedServer": "未命名的服务器",
  "networkShares.foundNote":
    "这些服务器在您的网络中作出了响应。Scryer 只会连接您选择的那一台。",
  "networkShares.typeAddress": "输入服务器名称或地址",
  "networkShares.connect": "连接",
  "networkShares.connecting": "正在连接…",
  "networkShares.addressUnreadable": "这不是有效的服务器。",
  "networkShares.signInTo": "登录 {{server}}",
  "networkShares.guest": "访客",
  "networkShares.chooseShare": "选择 {{server}} 上的共享",
  "networkShares.connectedAsGuest": "已以访客身份连接。",
  "networkShares.connectedAs": "已以 {{username}} 身份连接。",
  "networkShares.useAccount": "使用账户",
  "networkShares.typeShare": "输入共享的名称",
  "tvApp.comingUp": "即将播出",
  "tvApp.recentlyFinished": "最近完成",
  "tvApp.recentSearches": "最近搜索",
  "tvApp.removeRecentSearch": "从最近搜索中移除“{{text}}”",
  "tvApp.downloadNoTitle": "“{{name}}”未关联到媒体库中的影片",
  "tvApp.moreOptions": "更多选项",
  "tvApp.phoneSetup": "在手机或电脑上设置",
  "tvApp.phoneSetupNote": "使用键盘操作 Scryer 的全部功能",
  "tvApp.phoneShareNote": "改为在那里输入地址和密码",
  "tvApp.serverNote": "地址、版本、文件访问权限以及停止服务器",
  "tvApp.openFullAppHere": "在此打开完整应用",
  "tvApp.openFullAppNote": "适合鼠标或触控，不适合遥控器",
  "tvApp.shareAdded": "已添加 {{share}}",
  "tvApp.shareRemoved": "已移除 {{share}}",
  "tvApp.shareRemoveNote":
    "移除后，Scryer 将不再使用该共享，并清除其账户信息。不会删除任何文件。",
  "tvApp.more": "更多",
  "tvApp.refreshTitle": "刷新此影片",
  "tvApp.refreshStarted": "正在刷新 {{title}}",
  "tvApp.searchEpisode": "搜索此集",
  "tvApp.emptyHomeNote": "从手机或电脑添加影片。",
  "tvSetup.lookTitle": "选择外观",
  "tvSetup.lookBody": "按 OK 即可套用外观并立即查看。随时可在设置中更改。",
  "tvSetup.privacySrrdbShort": "恢复文件名",
  "tvSetup.privacyDiscdbShort": "蓝光标题查询",
  "tvApp.shareRemoveAsk": "要移除 {{share}} 吗？",
  "validation.wholeNumberRange": "请输入 {{min}} 到 {{max}} 之间的整数。",
  "validation.fieldRequired": "{{field}}为必填项。",
  "error.reason.OIDC_ISSUER_INVALID":
    "请输入完整的 https:// 颁发者地址，不要包含用户名、查询或片段。",
  "error.reason.OAUTH_CLIENT_ID_INVALID": "客户端 ID 为空或过长。",
  "error.reason.OAUTH_CLIENT_SECRET_INVALID": "客户端密钥无效。",
  "error.reason.OAUTH_ENDPOINT_INVALID":
    "提供商给出的地址 Scryer 无法使用。其地址必须以 https:// 开头。",
  "error.reason.OAUTH_CA_CERTIFICATE_INVALID": "无法读取提供商的 CA 证书。",
  "error.reason.OAUTH_PROVIDER_UNREACHABLE":
    "无法连接到提供商。请检查其地址以及是否正在运行。",
  "error.reason.OAUTH_PROVIDER_TIMEOUT": "提供商未及时响应。",
  "error.reason.OAUTH_PROVIDER_TLS":
    "提供商的证书被拒绝。如果它使用私有 CA，请添加该证书。",
  "error.reason.OAUTH_PROVIDER_ADDRESS_REFUSED":
    "提供商位于私有地址，此处不允许使用。",
  "error.reason.OAUTH_PROVIDER_UNAVAILABLE":
    "对提供商的上一次请求刚刚失败。请稍等片刻后重试。",
  "error.reason.OAUTH_PROVIDER_HTTP_STATUS": "提供商返回了错误。请检查其地址。",
  "error.reason.OAUTH_RESPONSE_TOO_LARGE": "提供商的响应过大。",
  "error.reason.OAUTH_RESPONSE_MALFORMED":
    "无法读取提供商的响应。请检查其地址。",
  "error.reason.OIDC_DISCOVERY_INVALID": "提供商的发现文档不完整或无效。",
  "error.reason.OIDC_DISCOVERY_ISSUER_MISMATCH":
    "提供商使用的颁发者 URL 不同。请完全按照提供商给出的内容输入颁发者。",
  "error.reason.OIDC_DISCOVERY_UNSUPPORTED":
    "提供商不支持 Scryer 登录所需的某项功能。",
  "error.reason.OIDC_JWKS_INVALID": "提供商没有 Scryer 可用的签名密钥。",
  "sso.issuerChangeAction": "更改颁发者",
  "networkShares.removeTitle": "移除 {{name}}？",
  "networkShares.removeDescription":
    "Scryer 会断开与此共享的连接并忘记其账户。共享上的文件保持不变。",
  "settings.overlays.contentRatingValuesHelp":
    "按该国家/地区的写法原样填写分级，以逗号分隔，例如 PG-13, TV-14。将“显示条件”留空即可对任何值显示。隐藏优先。",
  "settings.weaverLinkAfterSaving":
    "可以将 API 密钥留空，保存后无需密钥即可连接到 Weaver。",
};

export default zh_CN;

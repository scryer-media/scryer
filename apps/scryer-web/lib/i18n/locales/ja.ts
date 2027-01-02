import type { LocaleDictionary } from "../types";

const ja: LocaleDictionary = {
  "settings.defaultMonitorType": "新しいタイトルのデフォルトのモニタリング",
  "settings.defaultMonitorTypeHelp":
    "タイトルを追加またはリクエストするときの初期選択です。既存のタイトルとリストの購読は変わりません。",
  "settings.libraryDefaultTitleTags": "新しいタイトルのタグ",
  "settings.libraryDefaultTitleTagsHelp":
    "手動、リスト経由、またはリクエストの承認によってこのライブラリに追加されるすべてのタイトルに付与されます。ライブラリスキャンで見つかったタイトルと既存のタイトルは変わりません。",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "この Prowlarr のバージョンはサポートされていません。Prowlarr を 2.0 以降に更新してください。",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND":
    "プロキシの設定が見つかりませんでした。",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "ダウンロードクライアントにプロキシが割り当てられていますが、プロキシリポジトリが接続されていません。",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "復旧検索ジョブが見つかりませんでした。",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "リリースのダウンロード URL が無効です。",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED":
    "サポートされていないリリースフラグです。",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "リリース名とソースは必須で、長さの上限内である必要があります。",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "選択したクライアントにはリリースのプロトコルが必要です。",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE":
    "リリースのサイズを負の値にすることはできません。",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "リリースの URL またはフラグのリストが入力上限を超えています。",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "リリースの URL には HTTP、HTTPS、または有効な magnet を使用する必要があります。",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED":
    "新しいパスワードが必要です。",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID":
    "解決された NZB のバイト列が無効です。",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "ルーティング先のダウンロードクライアントが見つかりませんでした。",
  "error.reason.ACQUISITION_INFINIDYSK_API_KEY_REQUIRED":
    "InfiniDysk には API キーが必要です。",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd には API キー、またはユーザー名とパスワードが必要です。",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "この未取得アイテムが見つかりません。ページを再読み込みしてください。",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED":
    "検索を実行したユーザーは無効になっています。",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "検索を実行したユーザーはもう存在しません。",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE":
    "検索を実行したユーザーを利用できません。",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID":
    "保存された検索のメディアタイプが無効です。",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED":
    "検索のメディアタイプは必須です。",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED":
    "サポートされていない検索のメディアタイプです。",
  "error.reason.ACQUISITION_SEARCH_RUNNING": "取得の検索はすでに実行中です。",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "サポートされていない保存済み検索のバージョンです。",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID":
    "シーズンとエピソードには数値を含める必要があります。",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED":
    "シーズンとエピソードは必須です。",
  "error.reason.ACQUISITION_SEASON_INVALID":
    "シーズンは整数である必要があります。",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "シーズンパック検索の対象に、検索可能なタイトルまたは外部 ID がありません。",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID": "シーズンの値が無効です。",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "この名前のシードプロファイルはすでに存在します。",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND":
    "シードプロファイルが見つかりませんでした。",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "選択したライブラリは利用できないか、このエンドポイントと互換性がありません。",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "選択したシーズンはこのタイトルと一致しなくなりました。タイトルを更新して再試行してください。",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "シリーズ映画の検索対象に検索可能なタイトルがありません。",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE":
    "ペイロードがステージングのサイズ上限を超えています。",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "このタイトルは移動中です。移動が完了すると検索できるようになります。",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND":
    "タイトルが見つかりませんでした。",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "選択したタイトルが見つかりませんでした。",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "タイトルに名前も外部 ID もありません。",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "割り当てられたトランスポートプロキシの設定が無効です。",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND":
    "ウォンテッド項目が見つかりませんでした。",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID":
    "保存されたウォンテッドの種類が無効です。",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Weaver のジョブ識別情報が無効です。",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID":
    "Weaver のジョブ ID が無効です。",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "この Weaver はトレントに対応するには古すぎます。トレントに使用するには Weaver を更新してください。",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "API キーはシステム設定を管理するユーザーに限定されています。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "開発用 API キーの宣言には一意のルックアップ ID が必要です。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "開発用 API キーの宣言が無効です。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "開発用 API キーのルックアップ ID がユーザー管理のキーと衝突しています。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "開発用 API キーのルックアップ ID に別のシークレットが設定されています。",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "開発用 API キーの所有者が存在しません。",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "環境変数で設定された API キーは SCRYER_DEV_API_KEYS で管理されます。",
  "error.reason.API_KEY_EXPIRED_REVOKED":
    "API キーは期限切れか、取り消されています。",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "API キーのラベルに制御文字を含めることはできません。",
  "error.reason.API_KEY_LABEL_REQUIRED": "API キーのラベルは必須です。",
  "error.reason.API_KEY_LABEL_TOO_LONG":
    "API キーのラベルは 120 文字以内にしてください。",
  "error.reason.API_KEY_OWNER_DISABLED":
    "API キーの所有者は無効になっています。",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS":
    "API キーの所有者はもう存在しません。",
  "error.reason.API_KEY_VALUE_INVALID": "API キーが無効です。",
  "error.reason.API_KEY_PERMISSION_NOT_HELD":
    "API キーに付与できるのは、あなたが持つ権限だけです。",
  "error.reason.API_KEY_PERMISSION_NOT_OFFERED":
    "API キーはユーザーや権限を管理できません。",
  "error.reason.API_KEY_LIBRARY_NOT_FOUND":
    "この API キーに選択したライブラリが存在しません。",
  "error.reason.API_KEY_NOT_FOUND": "この ID の有効な API キーはありません。",
  "error.reason.API_KEY_OUTSIDE_KEY_PERMISSIONS":
    "この API キーにはこの操作の権限が付与されていません。",
  "apiKeys.permissions.selectEverything": "すべて付与",
  "apiKeys.permissions.description":
    "キーができるのは、ここで付与した操作のうち、あなた自身にも許可されているものだけです。キーがユーザーや権限を管理することはできません。",
  "apiKeys.permissions.mcpAccess": "MCP を許可",
  "apiKeys.permissions.mcpAccessDescription":
    "AI アシスタントが Scryer の MCP エンドポイント経由でこのキーを使えるようにします。",
  "apiKeys.permissions.chooseSome":
    "この API キーの権限を 1 つ以上選択してください。",
  "apiKeys.permissions.unableToSave":
    "この API キーのアクセスを保存できませんでした。",
  "apiKeys.permissions.fullAccess": "フルアクセス",
  "apiKeys.permissions.limited": "制限付き",
  "apiKeys.permissions.mcp": "MCP",
  "apiKeys.permissions.editAccess": "アクセスを編集",
  "apiKeys.permissions.editTitle": "API キーのアクセス",
  "apiKeys.permissions.editDescription":
    "「{{label}}」に許可する操作を選択してください。",
  "apiKeys.permissions.limitKey": "このキーを選択した権限に制限する",
  "apiKeys.permissions.limitKeyDescription":
    "制限付きのキーを再びフルアクセスにすることはできません。",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "アプリケーションの更新通知は利用できません。",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "既存のアプリケーションバックアップの上書きを拒否しました。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag が現在のアプリケーション更新通知と一致しません。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag を空にすることはできません。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion が現在のアプリケーション更新通知と一致しません。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion は実行中のバージョンより新しい必要があります。",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion を空にすることはできません。",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "このインストールはアプリケーションのアップグレードの対象外です。",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "インストーラーのダイジェストが無効です。",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "アプリケーションのアップグレードに必要な空き容量が不足しています。",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "アプリケーションのアップグレードジョブはすでに実行中です。",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "アプリケーションのアップグレードジャーナルに、サポートされていないフェーズが記録されています。",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "アプリケーションのアップグレードジャーナルは、サポートされていないスキーマを使用しています。",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "利用できるアプリケーションの更新通知はありません。",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "実行中の実行ファイルに親ディレクトリがありません。",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "アプリケーションのアップグレード実行が見つかりませんでした。",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "アップグレードマニフェストのタグが expectedTag と一致しません。",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "アップグレードマニフェストのバージョンが expectedVersion と一致しません。",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "この操作を実行する権限がありません。",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "このライブラリへのアクセス権がありません。",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "追加ファイルのキュー登録では既存のメディアを置き換えられません。",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "追加ファイルのキュー登録は、まだコレクション範囲に対応していません。",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "追加ファイルのキュー登録には、タイトルまたはエピソードの範囲が必要です。",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "追加ファイルのキュー登録は、タイトルと単一エピソードの範囲のみに対応しています。",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "タイトル単位の追加ファイルのキュー登録は、映画タイトルのみに対応しています。",
  "error.reason.CATALOG_ANIME_SERIES_ANIDB_ID_UNKNOWN":
    "この AniDB ID は AniDB に存在しません。",
  "error.reason.CATALOG_ANIME_SERIES_ANIDB_RECORD_UNAVAILABLE":
    "このシリーズの利用可能な情報が AniDB にありません。",
  "error.reason.CATALOG_ANIME_SERIES_CREATE_DISABLED":
    "メタデータサービスは現在、AniDB または MyAnimeList の ID からのシリーズ追加を行っていません。",
  "error.reason.CATALOG_ANIME_SERIES_MAL_ID_UNKNOWN":
    "この MyAnimeList ID に対応するシリーズが見つかりませんでした。",
  "error.reason.CATALOG_ANIME_SERIES_PENDING":
    "このアニメのメタデータはまだ収集中です。後でもう一度お試しください。",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "最適なリリースの検索は、コレクション範囲には対応していません。",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND":
    "ブロックリストの項目が見つかりませんでした。",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "タイトルはライブラリ間で移動できないため、タイトルのメディアタイプは変更できません。",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "コレクションのフィールドを少なくとも 1 つ指定する必要があります。",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED":
    "コレクションのインデックスは必須です。",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND":
    "コレクションが見つかりませんでした。",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED":
    "コレクションの種類は必須です。",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN":
    "不明なコレクションの種類です。",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "設定された品質プロファイルがカタログにありません。",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "ディスク上のファイルを削除する前に、削除プレビューの確認が必要です。",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "このタイトルのダウンロードはすでにキューにあります。",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED":
    "選択したダウンロードクライアントは無効になっています。",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "選択したダウンロードクライアントは存在しません。",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "選択したダウンロードクライアントは対象外です。",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED":
    "エピソードのフィールドを少なくとも 1 つ指定する必要があります。",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER":
    "エピソードにエピソード番号がありません。",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER":
    "エピソードにシーズン番号がありません。",
  "error.reason.CATALOG_EPISODE_NOT_FOUND":
    "エピソードが見つかりませんでした。",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "エピソードの検索にはシーズンが必要です。",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED": "エピソードの種類は必須です。",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "不明なエピソードの種類です。",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "既存のダウンロードを安全に置き換えることができなくなりました。",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "この外部 ID はすでに別のタイトルに割り当てられています。",
  "error.reason.CATALOG_INDEXER_UNKNOWN":
    "選択したインデクサーの 1 つが不明です。",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "インタラクティブなリリース検索が見つかりませんでした。",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND":
    "ライブラリが見つかりませんでした。",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "タグが追加と削除の両方に指定されています。どちらか一方を選択してください。",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "このリリースは magnet リンクのため、ダウンロードするファイルがありません。",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "このメディアファイルの削除はすでに実行中です。",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND":
    "メディアファイルが見つかりませんでした。",
  "error.reason.CATALOG_MEDIA_FILE_NOT_LINKED_TO_EPISODE":
    "このファイルにはそのエピソードが含まれていません。",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "メタデータの言語は eng、spa、fra、deu、ita、por、kor、zho、jpn、nld、ces、rus のいずれかである必要があります。",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "最低利用可能性は announced、in_cinemas、released のいずれかにする必要があります。",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "最低公開状況は映画タイトルでのみ有効です。",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "一度にダウンロードできるリリースは最大 50 件です。",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND":
    "映画のエンティティが見つかりませんでした。",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG はこの映画のメタデータを返しませんでした。",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "映画の検索にシーズンやエピソードを含めることはできません。",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "映画タイトルに正規のフォルダーパスがありません。",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "これは定義済みのタグではありません。適用する前に、管理者が設定で追加する必要があります。",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "品質プロファイルが設定されていません。グローバル、カテゴリ、ライブラリ、またはタイトルのプロファイルを選択してください。",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "このリリースには使用可能なダウンロード元がありません。",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "保留中の名前変更が、もう存在しないタイトルタグを参照しています。",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "プライマリ映画ファイルは、映画タイトル、シリーズ映画ファイル、エピソードファイルにのみ設定できます。",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "タイトル ID かクエリのどちらか一方だけを指定してください。",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "ダウンロードするリリースを少なくとも 1 つ選択してください。",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "このリリースは検索結果にもうありません。もう一度検索してください。",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL":
    "リリースにプロトコルがありません。",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "リリースに使用可能なダウンロード元がありません。",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "リリースのサイズが署名済みの候補と一致しません。",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId はタイトルのライブラリにあるルートを参照する必要があります。",
  "error.reason.CATALOG_ROOT_REQUIRED":
    "タイトルのライブラリには少なくとも 1 つのルートフォルダーが必要です。",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED": "検索クエリは必須です。",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "選択したファイルはタイトルの正規の映画フォルダーの外にあります。",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "選択したリリースファイルが、ダウンロードバンドルの上限 64 MiB を超えています。",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "シリーズ映画はこのタイトルに属していません。",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND":
    "シリーズ映画のリンクが見つかりませんでした。",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND":
    "シリーズ映画が見つかりませんでした。",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED":
    "シリーズ映画を少なくとも 1 つ指定する必要があります。",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "シリーズ映画の検索にシーズンやエピソードを含めることはできません。",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "SMG ID は正の数である必要があります。",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND":
    "SMG にこのタイトルのシリーズがありません。",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID":
    "スナップショットの JSON が無効です。",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "スナップショットのタイトルがないか、あいまいです。",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS":
    "スナップショットのタイトルはもう存在しません。",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "追加または削除するタグを少なくとも 1 つ指定する必要があります。",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "この種類のタイトルにはシリーズのメタデータがありません。",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "1 つのタイトルに付けられるタグは最大 50 個です。この変更を行うと上限を超えます。",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED":
    "サポートされていないタイトルのメディアタイプです。",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED":
    "タイトルのフィールドを少なくとも 1 つ指定する必要があります。",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED":
    "タイトルの識別情報が必要です。",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "タイトル名は必須です。",
  "error.reason.CATALOG_TITLE_REQUIRED":
    "タイトルを少なくとも 1 つ指定する必要があります。",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "名前変更の保留中にタイトルタグが変更されました。",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "同時に実行中のインタラクティブ検索が多すぎます。",
  "error.reason.CATALOG_TVDB_ID_INVALID":
    "TVDB ID は数値である必要があります。",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "候補の遷移では、想定する状態を指定する必要があります。",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "ライフサイクルのアクションステップの終了には試行結果が必要です。",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "ライフサイクルルールには、このタイトルのアクティブな候補がすでにあります。",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "ライフサイクルシーケンスの進行状況は、1 ページあたり最大 100 件の候補まで受け付けます。",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "汎用のライフサイクルジョブのディスパッチは、ディスパッチ中の状態から開始する必要があります。",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "失敗したライフサイクルシーケンスのマーカーに、失敗したステップの ID がありません。",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "受理されたライフサイクルジョブのレシートには、実際のジョブ実行 ID が必要です。",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "ライフサイクルシーケンスのメンバーシップは、不一致が確認されるまで終了状態です。",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "ライフサイクルジョブのレシートの遷移では、想定する状態を指定する必要があります。",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "ライフサイクルシーケンスのレシート投影は最大 700 ステップまで受け付けます。",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "再試行するライフサイクルのアクションステップは、試行回数を進める必要があります。",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "このライフサイクルルールにはアクション履歴があります。代わりに無効化してください。",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "ライフサイクルのアクションステップが、保存されたシーケンスの識別情報と一致しません。",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "ライフサイクルのアクションステップの取得では、0 以上の実行中の試行を開始する必要があります。",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "失敗したライフサイクルシーケンスのマーカーが、ステップのプレフィックスを保持していません。",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "ライフサイクルのアクションステップの取得に無効な対象の識別情報があります。",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "成功したライフサイクルシーケンスのマーカーに、ステップの証跡が揃っていません。",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "ライフサイクルの終了マーカーが、保存されたステップの証跡と一致しません。",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "ライフサイクルシーケンスの終了マーカーと候補の終了状態が一致しません。",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "ライフサイクルシーケンスの終了マーカーの想定ステップ ID が無効です。",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED":
    "プラグインはもうインストールされていません。",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "プラグインの設定にはインストール済みのプラグインが必要です。",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "品質プロファイルを置き換えるにはスコープが必要です。",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "品質プロファイルを一覧表示するにはスコープが必要です。",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "コピーするルールセットは通常のユーザールールである必要があります。",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "ルールセットは要求されたパックに属していません。",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "設定の上書きを削除するには、設定のスコープとキーが必要です。",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "この設定キーは複数のカテゴリーに存在します。",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "設定を読み取るには、設定のスコープとキーが必要です。",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "設定を更新するには、設定のスコープとキーが必要です。",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY":
    "設定値を空にすることはできません。",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "字幕プロバイダーの設定が見つかりませんでした。",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "字幕プロバイダーの設定フィールドを少なくとも 1 つ指定する必要があります。",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY": "不明な設定キーです。",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "バックアップの blob ペイロードが無効な base64 です。",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "バックアップの blob ペイロードに base64 のバイト列がありません。",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "バックアップの行にサポートされていない PostgreSQL の bytea 値が含まれています。",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "復元したデータベースが外部キーの検証に失敗しました。",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "バックアップの行に SQLite の i64 の範囲外の整数が含まれています。",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "バックアップの行にサポートされていない数値が含まれています。",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "バックアップの行に必須の列がありません。",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "バックアップの行の必須の列に null が含まれています。",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED":
    "テーブルのバックアップ行をインポートできませんでした。",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID":
    "テーブルのバックアップ行が無効です。",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT":
    "バックアップの行はオブジェクトである必要があります。",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE":
    "バックアップの行を読み取れませんでした。",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING":
    "テーブルのバックアップペイロードがありません。",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "バックアップのテーブル構成が現在の復元カタログと一致しません。",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "バックアップの行の必須のタイムスタンプが空です。",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "データベースのマイグレーションの確認に失敗しました。未適用のマイグレーションがあります。",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "準備済みバックアップディレクトリからの復元は PostgreSQL でのみサポートされています。",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE にパスワードが含まれていませんでした。",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "SCRYER_DB_PASSWORD_FILE を読み取れませんでした。",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "PostgreSQL データストアの URL にはデータベース名を含める必要があります。",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "PostgreSQL データストアの URL にはホストを含める必要があります。",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "データストアの URL に PostgreSQL のパスワードを設定できませんでした。",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "PostgreSQL データストアには SCRYER_DB_PASSWORD、SCRYER_DB_PASSWORD_FILE、または URL のパスワードが必要です。",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "PostgreSQL データストアの URL には明示的な sslmode を含める必要があります。",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "この PostgreSQL の SSL モードはサポートされていません。",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "データストアの URL に PostgreSQL のユーザー名を設定できませんでした。",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "PostgreSQL データストアには SCRYER_DB_USER または URL のユーザー名が必要です。",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "復元したドメインイベントのペイロードをエンコードできませんでした。",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "復元したリリースの説明を圧縮できませんでした。",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "復元したリリースの説明をエンコードできませんでした。",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "存在するはずの復元されたリリースの説明が null としてエンコードされています。",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID":
    "復元した値に無効な JSON が含まれています。",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "復元した必須の値が null です。",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "復元したテーブルの行数がバックアップと一致しません。",
  "error.reason.DATASTORE_URL_INVALID": "SCRYER_DB_URL が無効です。",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "データストアの URL には SQLite または PostgreSQL を使用する必要があります。",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "ディスカバリーのコンテキスト変更の種類がサポートされていません。",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND":
    "ディスカバリーのホームのヒーローが見つかりませんでした。",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "ディスカバリーの差分再読み込みで変更された対象が 250 件を超え、SMG の上限を上回っています。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "保留中のディスカバリーの変更に、無効な以前の対象 JSON があります。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "保留中のディスカバリーの変更に、無効な生の対象 JSON があります。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "保留中のディスカバリーの変更に、生の対象 JSON がありません。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "保留中のディスカバリーの変更に、対象キーがありません。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "保留中のディスカバリーの再照合に、以前の対象キーがありません。",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "保留中のディスカバリーの削除に、対象キーがありません。",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "ダウンロードクライアントの設定 JSON が無効です。",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "ダウンロードクライアントの設定 JSON が無効です。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "保存されているリモートパスマッピングが無効です。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "リモートパスマッピングの行が、すでにマッピングされているリモートパスを繰り返しています。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "リモートパスマッピングの各行は REMOTE => LOCAL 形式で記述する必要があります。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "リモートパスマッピングのローカルパスは絶対パスである必要があります。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "リモートパスマッピングのリモートパスは空白で終わることはできません。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "リモートパスマッピングのリモートパスは空白で始めることはできません。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "リモートパスマッピングの行にローカルパスがありません。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "リモートパスマッピングの行にリモートパスがありません。",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "このプラグインのインストールは実行されていません。",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "エピソードが見つかりませんでした。",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED":
    "このライブラリへのアクセス権がありません。",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "外部アカウントはすでに別のプロバイダー ID にリンクされています。",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "このアカウントはすでに別のユーザーにリンクされています。",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "外部アプリケーションの API バージョンはサポートされていません。",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "外部アプリケーションのバージョンを判別できませんでした。",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "外部アプリケーションが API バージョンを報告しませんでした。",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST":
    "ソース URL のホストが無効です。",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "インポートセッションはもう存在しません。もう一度接続してください。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "ソース URL は別のアプリケーションのものです。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID": "ソース URL が無効です。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "ソース URL にクエリ文字列やフラグメントを含めることはできません。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "ソースアプリケーションに接続できませんでした。URL と、アプリケーションが実行中であることを確認してください。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "ソースアプリケーションが API キーを拒否しました。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "ソースアプリケーションへのリクエストが多すぎます。しばらくしてから再試行してください。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "ソースアプリケーションは想定された API を提供していません。URL とベースパスを確認してください。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "ソースアプリケーションが Scryer で読み取れない応答を返しました。",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "ソースアプリケーションが Scryer の受け入れ上限を超えるデータを返しました。",
  "error.reason.RULE_IMPORT_INVALID_REQUEST":
    "このルールのインポートリクエストは無効です。",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "このインポートはすでに別のソースで開始されています。新しいインポートを開始してください。",
  "error.reason.RULE_IMPORT_NOT_OWNED":
    "このルールのインポートは存在しないか、別のユーザーのものです。",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "実行中のルールのインポートが多すぎます。いずれかが完了するまでお待ちください。",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED":
    "このソースには API キーが必要です。",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer はまだこのソースのルールを変換できません。",
  "error.reason.RULE_IMPORT_FETCH_FAILED":
    "ソースアプリケーションからルールを読み取れませんでした。",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "ソースのルール数が 1 回のインポートで受け付ける数を超えています。",
  "error.reason.RULE_IMPORT_INTERRUPTED":
    "ルールのインポートは完了前に中断されました。",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS":
    "この名前のルールはすでに存在するため、スキップされました。",
  "error.reason.RULE_IMPORT_ITEM_FAILED":
    "このルールはインポートできませんでした。",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "ソースから一部の品質プロファイルを読み取れませんでした。",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "ソースが参照する接続済みアプリケーションの数が、1 回のインポートで読み取る数を超えています。",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "このカスタムフォーマットには Scryer が変換できない条件が含まれているため、ルールは保存されませんでした。",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "このカスタムフォーマットを読み取れなかったため、ルールは保存されませんでした。",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "品質プロファイルごとにこのフォーマットのスコアが異なり、Scryer はその一部を 1 つの Scryer 品質プロファイルに対応付けできません。確認するまで、このルールのスコアは 0 になります。",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer は自身の設定からインポートを準備できませんでした。ルールは保存されていません。",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "スコアは同じ名前の Scryer 品質プロファイルに従います。",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "すべての品質プロファイルでこのフォーマットのスコアが 0 のため、ルールのスコアは 0 です。",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "このルールグループは変換できなかったため、手動で仕上げるためのスタータールールとして保存されました。",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr が 1 回のインポートで読み取れる量を超えるデータを返しました。",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "Maintainerr のルールグループを読み取れませんでした。",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "Maintainerr のルールカタログを読み取れませんでした。",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "Maintainerr のルールグループ数が 1 回のインポートで受け付ける数を超えています。",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "Maintainerr が返した Sonarr または Radarr の品質プロファイルを読み取れませんでした。",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "このバージョンの外部アプリケーションはサポートされていません。より新しいメジャーバージョンが必要です。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "ライブラリのルートをタイトルフォルダーとして登録することはできません。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "このフォルダーを別のタイトルが所有するフォルダーと比較できません。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "別のタイトルが所有するフォルダーは確認できません。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "タイトルフォルダーを確認できません。",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "タイトルフォルダーを解決できません。",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "このフォルダーはすでに別のタイトルが所有しています。",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "タイトルに記録されたフォルダーはタイトルフォルダーではなくライブラリのルートです。先にタイトルのフォルダーを修正してください。",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "このフォルダーは別のタイトルが所有するフォルダーと重なっています。",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "ライブラリのルート外にあるタイトルフォルダーは登録できません。",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "ごみ箱からの復元先が別のタイトルの所有フォルダーと重なっています。ごみ箱内のファイルは保持されました。",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "ごみ箱からの復元パスがタイトルの現在の所有フォルダーの外にあります。復元する前にフォルダーの変更を解決してください。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "このタイトルはすでに別のフォルダーを所有しています。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "保存中にタイトルのフォルダーが変更されました。再読み込みしてから再試行してください。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "タイトルフォルダーは、親ディレクトリへの移動を含まない絶対パスである必要があります。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "タイトルフォルダーのドライブまたはボリュームが見つかりません。",
  "error.missingDriveNamed":
    "タイトルフォルダー {{titleFolder}} にアクセスできません：ドライブまたはボリューム {{missingDrive}} が見つかりません。",
  "error.downloadClientFolderBehindLinkNamed":
    "ダウンロードクライアントの設定にあるフォルダーがリンクであるか、リンクを経由しています。代わりに次のパスを入力してください: {{realPath}}",
  "error.downloadClientFolderUnreachableNamed":
    "ダウンロードクライアントの設定にあるフォルダー {{folder}} を使用できません。Scryer がアクセスできる既存のフォルダーのフルパスであることを確認してください。",
  "error.weaverVersionUnsupportedNamed":
    "トレントには Weaver {{requiredVersion}} 以降が必要です。この Weaver のバージョンは {{reportedVersion}} です。",
  "error.downloadSubmitPayloadTooLargeForClientNamed":
    "ダウンロードクライアント {{clientName}} はこのリリースを受け取れません。必要なリクエストは {{requestBytes}} ですが、このクライアントの上限は {{limitBytes}} です。",
  "error.unprovenLinkLeftBehindNamed":
    "移動先に作成したリンクがソースであることを確認できず、削除もできなかったため、{{leftBehindPath}} に残っています。ソースは保持されています。再試行する前にそのパスを確認してください。",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "タイトルフォルダーのパスは必須です。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "設定されたメディアルートが空です。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "設定されたメディアルートがディレクトリではありません。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "設定されたメディアルートがシンボリックリンクです。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "設定されたメディアルートを利用できません。",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "設定されたメディアルートを読み取れません。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_ACCESS_DENIED":
    "ネットワーク共有がこのパスへのアクセスを許可していません。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_LINK_COUNT_UNKNOWN":
    "このファイルがあるネットワーク共有では、他のハードリンクの有無が分からないため、ファイルは残されました。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_NOT_CONNECTED":
    "ネットワーク共有が接続されていません。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_UNREACHABLE":
    "ネットワーク共有が応答しませんでした。",
  "error.reason.FS_SAFETY_NETWORK_SHARE_UNREADABLE":
    "ネットワーク共有のこのパスを読み取れませんでした。",
  "error.reason.HTTP_API_EXPLORER_DISABLED":
    "API エクスプローラーは無効になっています。",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE":
    "API エクスプローラーのアクセスモードが重複しています。",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID":
    "API エクスプローラーのアクセスモードが無効です。",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "API エクスプローラーのセッションが変更されました。",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "API エクスプローラーには Web セッションが必要です。",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID":
    "Authorization ヘッダーが無効です。",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND":
    "バックアップバンドルが見つかりませんでした。",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "バックアップのダウンロード認可が無効です。",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "バックアップのダウンロード認可が必要です。",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID":
    "バックアップのファイル名が無効です。",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND":
    "バックアップのメタデータが見つかりませんでした。",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "バックアップのダウンロードチケットをクエリで渡すことはできません。",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID":
    "リリースのダウンロードリクエストが無効です。",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "ブートストラップ中にデフォルト管理者のシードが変更されました。",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "このルックアップ ID の API キーは環境変数で管理されていません。",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "認証セッションが無効化されました。",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED":
    "Emby アカウントは無効になっています。",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "Emby の管理者は API キーを一覧表示できません。",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID":
    "Emby のアバター識別子が無効です。",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID":
    "Emby のベース URL が無効です。",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "Emby のベース URL にパスセグメントを含めることはできません。",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "Emby のベース URL は、認証情報、クエリ、フラグメントを含まない絶対 HTTP(S) URL である必要があります。",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Emby Connect の認証情報が無効です。",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "Emby Connect アカウントは設定されたサーバーにアクセスできません。",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Emby Connect へのサインインに失敗しました。",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID":
    "Emby の認証情報が無効です。",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID":
    "Emby の認証情報が無効です。",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID":
    "Emby のエンドポイント URL が無効です。",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "Emby アカウントはローカル管理者である必要があります。",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "Emby サーバーの識別情報が保存された接続と一致しません。",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "指定された URL は Emby サーバーではありません。",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "Emby の API キーが無効か、ユーザーを一覧表示できません。",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "Emby ユーザーの確認に失敗しました。",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "登録するには外部アカウントの識別情報が必要です。",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "外部アカウントが見つかりませんでした。",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "Scryer の API キーを作成するには、Jellyfin アカウントが管理者である必要があります。",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Jellyfin の管理者の認証情報が無効です。",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "Jellyfin の管理者トークンでは API キーを一覧表示できません。",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "Jellyfin の API キーを利用できません。",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "Jellyfin の API キーの URL が無効です。",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "Jellyfin の API キーが無効か、ユーザー一覧へのアクセス権がありません。",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "Jellyfin の認証 URL が無効です。",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID":
    "Jellyfin のベース URL が無効です。",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "Jellyfin 接続のベース URL にクエリやフラグメントを含めることはできません。",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Jellyfin の認証情報が無効です。",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "指定された URL は Jellyfin サーバーとして応答しませんでした。",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "Jellyfin のシステム情報 URL が無効です。",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "Jellyfin のユーザー URL が無効です。",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID":
    "Jellyfin のユーザー ID が無効です。",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "Jellyfin の API キーが無効か、ユーザーを一覧表示できません。",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "Jellyfin のユーザー URL が無効です。",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Jellyfin ユーザーの確認に失敗しました。",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "利用可能な最後のサインイン方法は削除できません。",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "ログイン確認のチャレンジが見つかりませんでした。",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "メディアサーバーのベース URL が無効です。",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "メディアサーバーの更新には API キーが必要です。",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "メディアサーバーのカタログスキャンには API キーが必要です。",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "メディアサーバーのシグナルの読み取りにはプロバイダーのユーザー ID が必要です。",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth クライアントは無効か、利用できません。",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND":
    "OAuth の許可が見つかりませんでした。",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "パスキーの削除セッションは最新ではありません。",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "パスキーの登録セッションは最新ではありません。",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED":
    "パスワードの変更は不要になりました。",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID":
    "Plex の認証トークンが無効です。",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED":
    "Plex の認証トークンは必須です。",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "Plex の更新にはサーバーの選択が必要です。",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "Plex のカタログスキャンにはサーバーの選択が必要です。",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "Plex アカウントは設定されたサーバーへのアクセス権がありません。",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "Plex のトークンが無効か、ユーザーを一覧表示できません。",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "リカバリーコードの再発行セッションは最新ではありません。",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND":
    "TOTP のチャレンジが見つかりませんでした。",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND":
    "TOTP の認証情報が見つかりませんでした。",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "TOTP の無効化セッションは最新ではありません。",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "TOTP の登録セッションは最新ではありません。",
  "error.reason.IDENTITY_USER_NOT_FOUND": "ユーザーが見つかりませんでした。",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND":
    "ユーザーの UI 設定が見つかりませんでした。",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "WebAuthn チャレンジが見つかりません。",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "WebAuthn 資格情報が見つかりません。",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "アクティブなインポートストリームが見つかりませんでした。",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "アーカイブ検出のディレクトリ数または階層の上限を超えました。",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "アーカイブ検出のエントリ数の上限を超えました。",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "アーカイブのエントリが展開先ディレクトリの外を指しています。",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "ダウンロードのアーカイブを展開中です。インポートは展開の完了を待っています。",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "ダウンロードの展開フォルダーに、Scryer が作成していないものがあります。そのまま残されています。フォルダーを空にしてから、インポートを再試行してください。",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "ダウンロードのアーカイブの以前の展開が失敗しました。次の試行時刻にはまだなっていません。",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "ダウンロードのアーカイブを展開できませんでした。インポートは後で再試行されます。",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "ダウンロードのアーカイブの展開に時間がかかりすぎました。インポートは後で再試行されます。",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "ダウンロードのアーカイブはすべての試行で展開に失敗しました。もう一度試すにはインポートを再試行してください。",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "ダウンロードのアーカイブの展開は以前にブロックされました。もう一度試すにはインポートを再試行してください。",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "ダウンロードしましたが、ファイルはライブラリにある既存のファイルより良くありませんでした。再びダウンロードされないよう、すべてのインデクサーでブロックしました。",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "アーカイブの展開では、出力をステージングする前にインポート先が解決されている必要があります。",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "アーカイブに 2 階層より深くネストされたアーカイブが含まれています。",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "アーカイブに 16 個を超えるネストされたアーカイブが含まれています。",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "アーカイブはタイトルに一致しましたが、展開されたファイルをコピーせずにタイトルの移動先へ移動できませんでした。",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "アーカイブの出力ディレクトリがステージングワークスペース内にありません。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "アーカイブプラグインはこのアーカイブ形式の展開に対応していません。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "アーカイブプラグインのマニフェスト出力が通常のファイルではありません。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "アーカイブプラグインのマニフェストに、展開されたファイルとは異なるサイズが記載されています。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "アーカイブプラグインの出力にシンボリックリンクが含まれています。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "アーカイブプラグインの出力に含まれるディレクトリが多すぎます。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "アーカイブプラグインの出力に含まれるエントリが多すぎます。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "アーカイブプラグインの出力に含まれるファイルが多すぎます。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "アーカイブプラグインの出力が上限の 2 TiB を超えています。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "アーカイブプラグインの出力が通常のファイルではありません。",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "アーカイブプラグインの出力が大きすぎます。",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "アーカイブはタイトルに一致しましたが、タイトルの移動先で再度展開できませんでした。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "アーカイブのソースが自身の展開出力の中にあります。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "アーカイブのソースのメタデータがソースディレクトリの外を指しています。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "アーカイブのソースのメタデータがエントリ数の上限を超えています。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "アーカイブのソースのメタデータは通常のファイルを示す必要があります。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "アーカイブのソースが通常のディレクトリではありません。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_ON_NETWORK_SHARE":
    "ネットワーク共有上のアーカイブは展開できません。ダウンロードはローカルフォルダーに置く必要があります。",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "アーカイブのソースにシンボリックリンクは使用できません。",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "アーカイブのステージング出力ディレクトリが空ではありません。",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Sonarr または Radarr のインポート確認結果は利用できなくなりました。確認をもう一度開始してください。",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "再試行を要求している間にインポートが変更されました。履歴を更新してください。",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "記録されたクリーンアップに有効なルーティングの帰属情報がありません。",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "クリーンアップのロケーターが再利用されているか、識別情報があいまいです。",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID":
    "記録されたクリーンアップの状態が無効です。",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "ダウンロードクライアントの出力ルートの削除を拒否しました。",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "設定されたライブラリのルートと重なっているため、ダウンロードクライアントのペイロードの削除を拒否しました。",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "クライアントが完了したダウンロードを報告していません。インポートの再試行では、失敗したダウンロードや進行中のダウンロードを再開できません。",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "クライアントのジョブ ID は現在別のダウンロードに属しています。保持されているファイルには手動インポートを使用してください。",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "クライアントが報告した字幕が通常のファイルではありません。",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "クライアントが報告した字幕がリパースポイントです。",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "クライアントが別のダウンロード識別情報を返しました。更新して再試行してください。",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "完了したダウンロードはまだ確認されていません。確認されてから再度解放してください。",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "完了したソースに信頼できるダウンロード識別情報がありません。手動インポートを使用してください。",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "ソースにファイルがなくなったため、コピーは移動先に保持されました。",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "既存の移動先がソースファイル自体かどうかを判断できませんでした。何も削除されていません。保持されたパスが表示されている場合、ソースは元の名前ではなくそのパスにあります。",
  "error.reason.IMPORT_DESTINATION_CONTENT_DIFFERS":
    "このインポートが配置していないファイルがすでに移動先の名前にあり、その内容がソースと異なります。両方のファイルを保持しました。",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "既存の移動先はソースファイル自体のため、ソースを削除すると唯一のコピーが失われます。何も削除されていません。",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "このインポートが配置していないファイルがすでに移動先にあります。そこにあるものは何も置き換えられていません。",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "ディスクのインポート対象は、明示的なエピソードのマッピングと完全に一致する必要があります。",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "ディスクの選択に、別のエピソードやシリーズ映画の対象を含めることはできません。",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "ディスクの選択が無効か、マッピング数の上限を超えています。",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "ディスクタイトルには、重複のない明示的な単一エピソードのマッピングが必要です。",
  "error.reason.IMPORT_DISK_FULL":
    "ファイルをインポートするためのディスク容量が不足しています。",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED":
    "このダウンロードはすでにインポート中です。",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "このダウンロードはすでに処理済みです。履歴を更新してください。",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "このダウンロードはインポート再試行の照合待ちです。",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "ダウンロードが処理中か、インポートが変更されました。更新して再試行してください。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "ダウンロードクライアントの完了したダウンロードは、ペイロードのクリーンアップに利用できません。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "ダウンロードクライアントの設定がこのソースと一致しなくなりました。手動インポートを使用してください。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND":
    "ダウンロードクライアントが見つかりませんでした。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "ダウンロードクライアントのパスマッピングに使用できないローカルルートがあります。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "ダウンロードクライアントのペイロードのクリーンアップのチェックポイントがディレクトリではありません。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "ダウンロードクライアントのペイロードのクリーンアップには、設定済みのクライアント ID が必要です。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "ダウンロードクライアントのペイロードのパスは絶対パスである必要があります。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "ダウンロードクライアントのペイロードのパスが、ファイル、ディレクトリ、シンボリックリンクのいずれでもありません。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "ダウンロードクライアントのペイロードのパスがクライアントの出力ルートの外にあります。",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "ダウンロードクライアントのペイロードのパスがシンボリックリンクを経由しています。",
  "error.reason.IMPORT_DOWNLOAD_FAILED":
    "ダウンロードに失敗しました。インポートする前にダウンロードを再試行してください。",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "ダウンロードに 256 を超えるアーカイブセットが含まれています。",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "このダウンロードにはまだ安定した識別情報がありません。ソースは保持されたままです。",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "このダウンロードのインポートには、解放を認可する対象のタイトルがありません。",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "ダウンロードのペイロードディレクトリは、もう実際のディレクトリではありません。",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "ダウンロードのペイロードディレクトリのエントリが多すぎて、安全に一覧化できません。",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "ダウンロードのペイロード一覧のエントリが安全な相対パスではありません。",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "クライアントの現在のダウンロード状態を確認できませんでした。履歴が利用可能になってから再試行してください。",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "このダウンロードはまだインポート中です。完了してからソースを解放してください。",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "どのライブラリへのアクセス権もありません。",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED":
    "エピソードを読み込めませんでした。",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "エピソードが見つかりませんでした。",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "エピソード形式のディスクには再生タイトルのマッピングが必要です。映画のディスクではエピソードをマッピングできません。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "外部インポートの設定に同じ項目が複数回含まれています。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "外部インポートの設定の instanceId が重複しています。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "外部インポートの設定のシークレットの下書きを空にすることはできません。代わりに下書きをクリアしてください。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "外部インポートの設定のシークレットが長すぎます。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "外部インポートの設定のシークレットを空にすることはできません。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "外部インポートの設定では、種類ごとに最大 500 件の上書きをサポートしています。",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "外部インポートの設定では、インスタンスの API キーを最大 25 件までサポートしています。",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "展開したアーカイブのワークスペースにアクセスできません。",
  "error.reason.IMPORT_FILE_NOT_FOUND":
    "ソースファイルが見つかりませんでした。",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "インポート後にファイルのペイロードが変更されました。ソースとクライアントの項目を保持します。",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "ファイルのペイロードのクリーンアップには、永続的なジョブの所有権が必要です。",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "ファイルのペイロードの所有権が確認されていません。ソースとクライアントの項目を保持します。",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "このダウンロードの元となった取得を解決できませんでした。解決できるようになってから再度解放してください。",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "インポートした動画にファイル名の語幹がありません。",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "インポートした動画に親ディレクトリがありません。",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "シーン字幕に割り当てられたディスク容量が不足しています。ワークスペースは保持されました。",
  "error.reason.IMPORT_IO_FAILED": "ファイルシステムの操作に失敗しました。",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED":
    "このライブラリへのアクセス権がありません。",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "手動インポートの候補 ID は一意である必要があります。",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "手動インポートの候補 ID は必須です。",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "手動インポートの候補が少なくとも 1 つ必要です。",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "手動インポートのエピソードの対象がこのタイトルに属していません。",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "手動インポートのエピソードの対象を利用できません。",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "手動インポートのファイルにはファイル名が必要です。",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "手動インポートのファイルが信頼済みのソースルートの外にあります。",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "手動インポートのファイルパスが信頼済みのソースルートの外にあります。",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "手動インポートのファイルにアクセスできません。",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "手動インポートの割り当て先は、エピソードかリンクされた映画のどちらか一方だけです。",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "手動インポートの割り当て先には、エピソードかリンクされた映画を指定する必要があります。",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "手動インポートのパスにアクセスできません。",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "手動インポートを要求したユーザーはもう存在しません。",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "手動インポートのリクエストに実行ユーザーがありません。",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "手動インポートのシリーズ映画の対象がこのタイトルに属していません。",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "手動インポートのシリーズ映画の対象を利用できません。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "手動インポートのソースに矛盾する正規のダウンロード識別情報があります。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE":
    "手動インポートのソースがファイルではありません。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "手動インポートのソースルートがファイルでもディレクトリでもありません。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "手動インポートのソースルートは必須です。",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "手動インポートのソースルートにアクセスできません。",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "手動インポートのタイトルが、このダウンロードを取得した Scryer の送信と一致しません。",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "手動で選択したタイトルは、このダウンロードの送信先のタイトルではありません。",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "マッピングしたディスクのエピソードがインポート対象のタイトルに属さなくなりました。",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "インポートのメタデータが公開される前にメディアファイルが変更されました。",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND":
    "メディアファイルが見つかりませんでした。",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "設定されたメディアルートを解決できなかったため、このファイルを安全にアップグレードできません。",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "複数のシーン字幕が同じ移動先に対応しています。ソースは保持されました。",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "より新しいインポートの試行がこのダウンロードを所有しています。履歴を更新してください。",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES":
    "このインポートはソースを保持していません。",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "再試行できる完了済みのインポート試行がありません。手動インポートを使用してください。",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "NZBGet のクリーンアップの識別情報が変更されました。",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "NZBGet の履歴を削除すると、保持中または未確認のデータが削除されます。",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "NZBGet のネイティブ削除の親を利用できません。",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "NZBGet のネイティブ削除のパスが確認されていません。",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "このダウンロードの NZBGet クリーンアップ情報は利用できなくなりました。",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "古いファイルが現在のメディアルートの外にあるため、アップグレードを拒否しました。既存のファイルを移動、置き換え、または削除するまで、古いルートを設定したままにしてください。",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "ペイロードディレクトリの所有権が確認されていないため、共有ディレクトリの削除を拒否しました。",
  "error.reason.IMPORT_PAYLOAD_SHARE_LOCATION_UNRESOLVED":
    "このダウンロードのインポート元だったネットワーク共有のフォルダーは、保存された場所を指さなくなっています。ファイルは残されました。",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "ペイロードがごみ箱のルートと重なっています。",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "ダウンロードクライアントのペイロードのパスは、ファイルシステムのルートであったり、親ディレクトリへの移動を含んだりしてはいけません。",
  "error.reason.IMPORT_PERMISSION_DENIED":
    "ファイルシステムがインポートへのアクセスを拒否しました。",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Prowlarr のインポート確認結果は利用できなくなりました。確認をもう一度開始してください。",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "インポートの記録が完了したソースの識別情報と矛盾しています。手動インポートを使用してください。",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "古いファイルのルートに対するごみ箱の設定を解決できなかったため、アップグレードを拒否しました。",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "古いファイルが通常のファイルではないため、アップグレード中の置き換えを拒否しました。",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "これらのソースを解放すると、インポートの解決権限がないタイトルのインポートも解放されます。",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND":
    "インポートが見つかりませんでした。",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "このインポートの再試行はすでに実行中か、照合待ちです。",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND":
    "再試行するインポートの記録が見つかりませんでした。",
  "error.reason.IMPORT_DOWNLOAD_NO_LONGER_TRACKED":
    "このインポートは完了しないまま、Scryer によるダウンロードの追跡が終了しました。",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "繰り返し試行しても進展がなかったため、インポートの自動再試行を停止しました。原因を解決してからインポートを再試行してください。",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "インポートのメタデータが公開される前に、保存したディスクの選択が変更されました。",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "シーン字幕の合計サイズの上限を超えました。ワークスペースは保持されました。",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "シーン字幕の配置コンテキストを利用できません。",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "シーン字幕の移動先に内容の異なるファイルがすでに存在します。ソースは保持されました。",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "シーン字幕のディレクトリのエントリ数の上限を超えました。",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "シーン字幕のディレクトリの階層の上限を超えました。",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "シーン字幕のファイル数の上限を超えました。ワークスペースは保持されました。",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "シーン字幕のハンドルが所有するワークスペースの外にあるか、リパースポイントです。",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "シーン字幕のハンドルのパスが無効な UTF-16 です。",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "シーン字幕が所有するワークスペースの外にあります。",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "シーン字幕がサイズ上限内の通常のファイルではありません。",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "シーン字幕が通常のファイルではありません。",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "シーン字幕のパスの構成要素が無効です。",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "シーン字幕のパスにシンボリックリンクが含まれています。",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID":
    "シーン字幕のパスが無効です。",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "シーン字幕のパスにファイル名がありません。",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "シーン字幕のサイズ上限を超えました。",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "シーン字幕のステージングには、所有するアーカイブのワークスペースが必要です。",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "シーン字幕のステージングワークスペースを利用できません。",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "シーン字幕のワークスペースの識別情報が変更されました。",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "スケジュールされたスクリプトにはスケジュールが必要です。",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "スクリプトが見つかりませんでした。",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "スクリプトのトリガーは作成後に変更できません。",
  "error.reason.IMPORT_SOURCE_JOB_FAILED":
    "ソースのダウンロードに失敗しました。",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE":
    "手動インポートのソースを利用できません。",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "再試行できるのは、失敗またはスキップされたインポートのみです。",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "古いファイルがシンボリックリンクのため、アップグレード中の置き換えを拒否しました。",
  "error.reason.IMPORT_UNAVAILABLE":
    "このインポートはもうキャンセルできません。",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH":
    "アーカイブのエントリのパスが安全ではありません。",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "置き換えの準備に失敗したため、既存のファイルは保持されました。",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "ごみ箱のパスが安全ではないため、アップグレードを拒否しました。",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "この操作を実行する権限がありません。",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "API キーがマスクされたプレースホルダーのようです。実際のキーを入力してください。",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "宛先経由で HTTP/3 CONNECT をテストするには、インデクサーを割り当ててください。",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "ベース URL に認証情報を埋め込むことはできません。",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED":
    "ベース URL にはホストを含める必要があります。",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "ベース URL には http または https を使用する必要があります。",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "チャレンジソルバーのプロキシではユーザー名やパスワードを使用できません。",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED": "クライアント ID は必須です。",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED":
    "クライアント名を空にすることはできません。",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED":
    "クライアントの種類は必須です。",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "このダウンロードはすでに処理中です。",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "このダウンロードはすでに解決済みです。無視する対象はありません。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "ダウンロードクライアントの設定が無効です。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "ダウンロードクライアントの設定が見つかりませんでした。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "ダウンロードクライアントは、インデクサーが必要とするすべてのプロトコルファミリーに対応していません。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "このダウンロードクライアントはパスワードの再試行に対応していません。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "ダウンロードクライアントのフィールドを少なくとも 1 つ指定する必要があります。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "ダウンロードクライアントの項目 ID は必須です。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "ダウンロードクライアント名は必須です。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "この種類のダウンロードクライアントはサポートされていません。",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "このダウンロードは現在、手動でインポートできる状態ではありません。",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "ダウンロードの送信が見つかりませんでした。",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE":
    "このダウンロードはもう手動インポートに使用できません。",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "送信経路をテストする前に、このプロキシを有効にしてください。",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "必須フィールドが空です。",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "保持中のソースを処理できませんでした。",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "HTTP/3 CONNECT のエンドポイントは、パス、クエリ、フラグメントを含まない https://host[:port] である必要があります。",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "HTTP/3 CONNECT には https のエンドポイントが必要です。",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "HTTP プロキシのベース URL には http または https を使用する必要があります。",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "インデクサーの設定 ID は必須です。",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID":
    "インデクサーの設定が無効です。",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "インデクサーの設定は JSON オブジェクトである必要があります。",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND":
    "インデクサーの設定が見つかりませんでした。",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "インデクサーの接続テストで有効な Newznab の caps ドキュメントが返されませんでした。",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "インデクサーの接続テストに失敗しました。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "ダウンロードクライアントの接続テストに失敗しました。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FOLDER_UNREACHABLE":
    "ダウンロードクライアントの設定にあるフォルダーを使用できません。Scryer がアクセスできる既存のフォルダーのフルパスであることを確認してください。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_READ_ONLY_FOLDER_INSIDE_WRITABLE":
    "ダウンロードクライアントの設定にある読み取り専用フォルダーが、クライアントが変更できるフォルダーの中にあります。重ならないフォルダーを選んでください。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_WRITABLE_FOLDER_INSIDE_WRITABLE":
    "ダウンロードクライアントの設定にある書き込み可能なフォルダーが、クライアントが変更できる別のフォルダーの中にあります。重ならないフォルダーを選んでください。",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FOLDER_BEHIND_LINK":
    "ダウンロードクライアントの設定にあるフォルダーがリンクであるか、リンクを経由しています。リンク先の実際のパスを入力してください。",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "インデクサーに接続できませんでした。",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "インデクサーの接続 URL は必須です。",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "このインデクサーはトレントに対応していないため、シードプロファイルを割り当てることはできません。",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "インデクサーのフィールドを少なくとも 1 つ指定する必要があります。",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED":
    "インデクサー ID は必須です。",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED":
    "インデクサー名を空にすることはできません。",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "インデクサープラグインが接続 URL フィールドを複数宣言しています。",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "インデクサープロバイダーが対応するプロトコルファミリーを宣言していません。",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "この種類のインデクサープロバイダーはサポートされていません。",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "インデクサープロバイダーを利用できません。",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED":
    "インデクサーがリクエストを拒否しました。",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "検証中にインデクサーの設定が変更されました。再読み込みしてから再度テストしてください。",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED":
    "このライブラリへのアクセス権がありません。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "管理された子インデクサーは直接同期できません。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "管理された子インデクサーは親の同期によって制御されます。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "管理された子インデクサーは親の同期によって制御されるため、直接編集できません。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "管理された子インデクサーには子キーが必要です。",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "管理された子インデクサーには親が必要です。",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "管理された子のプランに同じ子キーが複数回含まれています。",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "管理対象の子インデクサーの各エントリには子キーが必要です。",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "管理された子には名前が必要です。",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "管理された子にはプロバイダーの種類が必要です。",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "管理された子のルーティングに同じスコープが複数回含まれています。",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "管理された子のルーティングスコープがサポートされていません。",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "管理されたインデクサーはプロキシを使用できません。チャレンジの解決は管理元のアプリケーションが担当します。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "手動インポートの候補を利用できません。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "手動インポートのファイルはもう利用できません。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_OTHER_PICK_QUEUED":
    "このダウンロードの別の手動インポートが、異なる選択内容ですでにキューにあるか実行中です。今回の選択は使用されませんでした。そのインポートの完了を待ってから、もう一度インポートしてください。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "手動インポートの選択が変更されました。インポートダイアログを開き直してください。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "手動インポートで選択したタイトルを利用できません。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "手動インポートの選択を利用できません。インポートダイアログを開き直してください。",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "手動インポートのタイトルが、このダウンロードを取得した Scryer の送信と一致しません。",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "マッピングされたダウンロードクライアントはもう存在しません。",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "1 分あたりの最大クエリ数は 1 以上にするか、上限なしの場合は空にしてください。",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "1 分あたりの最大クエリ数は、同期元のインデクサーではなく、管理された各インデクサーで設定します。",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "このインデクサーにローカルで設定された月間リクエスト数の上限に達しました。",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "このインデクサーにローカルで設定された月間取得数の上限に達しました。",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "インデクサーの月間使用量を確実に確認できなかったため、リクエストは拒否されました。",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "月間のリクエスト数と取得数の上限は正の整数にするか、上限なしの場合は空にしてください。",
  "error.reason.INDEXER_DAILY_QUOTA_REQUEST_LIMIT_REACHED":
    "このインデクサーにローカルで設定された 1 日あたりのリクエスト数の上限に達しました。",
  "error.reason.INDEXER_DAILY_QUOTA_GRAB_LIMIT_REACHED":
    "このインデクサーにローカルで設定された 1 日あたりの取得数の上限に達しました。",
  "error.reason.INDEXER_DAILY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "インデクサーの 1 日あたりの使用量を確実に確認できなかったため、リクエストは拒否されました。",
  "error.reason.INDEXER_DAILY_QUOTA_CONFIGURATION_INVALID":
    "1 日あたりのリクエスト数と取得数の上限は正の整数にするか、上限なしの場合は空にしてください。",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "最小シーダー数を負の値にすることはできません。",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "DNS の項目が DNS サーバーのアドレスではありません。`DNS` 行には IP アドレスを指定します。",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "このプロバイダーの種類で利用できるインデクサー管理クライアントはありません。",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "このプロバイダーの種類で利用できるインデクサープロバイダーはありません。",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "秘密鍵のパスフレーズを使用するのは SSH トンネルのみです。",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "ホスト鍵を固定するのは SSH トンネルのプロキシのみです。",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "秘密鍵を使用するのはトンネルのみです。",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "パスワードの再試行には、特定のダウンロードクライアントが必要です。",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "プラグインが無効な設定フィールドを返しました。",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "秘密鍵は -----BEGIN で始まり ----- で終わる PEM ブロックである必要があります。",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "この種類のプロバイダーは管理された子の同期に対応していません。",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED":
    "プロバイダーの種類を空にすることはできません。",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Prowlarr のインデクサーはチャレンジソルバーを使用できません。チャレンジの処理は Prowlarr が担当します。",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "Prowlarr の管理用の親にはシードプロファイルを割り当てられません。",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "Prowlarr の管理用の親はダウンロードクライアントにマッピングできません。",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "この種類のプロキシはチャレンジソルバーのプロトコルを使用しません。",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "プロキシのベース URL にはホストを含める必要があります。",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "プロキシのベース URL が無効です。対応するスキーム、ホスト、ポートを含む完全な URL を入力してください。",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED":
    "プロキシのベース URL は必須です。",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "プロキシの設定が見つかりませんでした。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "このプロキシは有効なダウンロードクライアントに割り当てられています。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "このプロキシは有効なインデクサーに割り当てられています。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "プロキシの設定が 1 つ以上のダウンロードクライアントに割り当てられています。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "プロキシの設定が 1 つ以上のインデクサーに割り当てられています。",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED":
    "プロキシの設定 ID は必須です。",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND":
    "プロキシの設定が見つかりませんでした。",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID":
    "プロキシの認証情報が無効です。",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "このダウンロードクライアントのプロキシは無効になっています。",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "このインデクサーのプロキシは無効になっています。",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "プロキシのフィールドを少なくとも 1 つ指定する必要があります。",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED": "プロキシ名は必須です。",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "プロキシのパスワードにはユーザー名が必要です。",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "プロキシのタイムアウトは 1～120 秒の範囲で指定してください。",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "プロキシのベース URL に認証情報を埋め込むことはできません。ユーザー名とパスワードのフィールドを使用してください。",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "リモート DNS は SOCKS プロキシにのみ適用されます。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "シードプロファイルのフィールドを少なくとも 1 つ指定する必要があります。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "シードプロファイル ID は必須です。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND":
    "シードプロファイルが見つかりませんでした。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "シードプロファイルはまだインデクサーまたはダウンロードクライアントに割り当てられています。",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "SOCKS4 プロキシは認証情報を扱いません。認証付きのプロキシには SOCKS5 を使用してください。",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "SOCKS4 プロキシのベース URL には socks4 または socks4a を使用する必要があります。",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "socks5h:// と socks4a:// のスキームはプロキシ側で名前を解決します。ローカルで解決するには socks5:// または socks4:// を使用してください。",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "SOCKS5 プロキシのベース URL には socks5 または socks5h を使用する必要があります。",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID":
    "SSH の秘密鍵を読み取れませんでした。",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "SSH トンネルではパスワードを使用できません。Ed25519 または ML-DSA の秘密鍵を使用してください。",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "SSH トンネルには Ed25519 または ML-DSA の秘密鍵が必要です。",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "SSH トンネルにはユーザー名が必要です。",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "SSH トンネルのベース URL には ssh を使用する必要があります。",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "保存されたプロキシのプロトコルがプロバイダーと一致しません。",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "テスト URL には HTTP または HTTPS を使用し、認証情報を含めないでください。",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "この追跡中のダウンロードは処理中です。",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND":
    "追跡中のダウンロードが見つかりませんでした。",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "無視できるのは、インポートがブロックされたか失敗したダウンロードのみです。",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_WAITING_FOR_IMPORT_RETRY":
    "今すぐ再試行できるのは、再試行を待っているインポートのみです。",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE":
    "トンネルの MTU が許容範囲外です。",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "WireGuard のインターフェースアドレスが無効です。",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "WireGuard トンネルには少なくとも 1 つのインターフェースアドレスが必要です。WireGuard の設定から `Address` 行をコピーしてください（例：`10.6.0.2/32`）。",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "WireGuard のベース URL には wireguard を使用する必要があります。",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "ピアの公開鍵、事前共有鍵、トンネルアドレス、DNS サーバー、MTU、キープアライブを使用するのは WireGuard トンネルのみです。",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID":
    "WireGuard の鍵が無効です。",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "WireGuard トンネルはユーザー名やパスワードではなく、鍵で認証します。",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "WireGuard トンネルにはリセットするホスト鍵がありません。",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "WireGuard トンネルには `[Peer]` セクションにあるピアの公開鍵が必要です。",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "WireGuard トンネルには秘密鍵が必要です。WireGuard の鍵は `wg genkey` が出力するとおりの 32 バイトの base64（`=` で終わる 44 文字）です。",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "リリースの取得ジョブは取得のミューテーションから開始する必要があります。",
  "error.reason.JOB_TASK_FAILED":
    "要求されたバックグラウンドタスクが失敗しました。",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "取得の検索ジョブは取得検索のミューテーションから開始する必要があります。",
  "error.reason.JOB_ACTION_PERMISSION_DENIED":
    "この操作を実行する権限がありません。",
  "error.reason.JOB_ALREADY_RUNNING": "このジョブはすでに実行中です。",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "アプリケーションのアップグレードジョブは、アプリケーションのアップグレードのミューテーションから開始する必要があります。",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN":
    "アートワークのエンコードは終了処理中です。",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "バックグラウンドでのライブラリの更新は一時的に無効になっています。",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "カスタムジョブの実行でスクリプトが指定されていません。",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "カスタムジョブの実行には、実行するスケジュールされたスクリプトの ID が必要です。",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "ディスカバリーの差分処理にはアクティブな世代が必要です。",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "ディスカバリーの差分処理には以前のフィンガープリントが必要です。",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "ごみ箱を空にする処理はすでに実行中です。",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN":
    "完全ハッシュのバックフィルは終了処理中です。",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED":
    "このライブラリへのアクセス権がありません。",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "ライブラリの削除ジョブは、ライブラリを削除することで開始する必要があります。",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "場所の操作は、場所の操作のミューテーションから開始する必要があります。",
  "error.reason.JOB_IMPORT_JOBS_INVALID":
    "インポートは、ダウンロードの完了時または手動インポートのキュー登録時に開始されます。",
  "error.reason.JOB_SERVICE_PASS_JOBS_INVALID":
    "この処理は、対応するバックグラウンドサービスが実行したときに開始されます。",
  "error.reason.JOB_OWN_FLOW_JOBS_INVALID":
    "このジョブはジョブ一覧ではなく、専用の画面から開始します。",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "メディアファイルの削除ジョブは、メディアファイル削除のミューテーションから開始する必要があります。",
  "error.reason.JOB_NO_LIBRARIES":
    "このジョブには実行対象のライブラリがありません。",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "このジョブは設定されたスケジュールでのみ実行できます。",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "元のパスがライブラリのルートの外にあるため、このごみ箱の項目の復元を拒否しました。",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "ごみ箱の一括処理に同じ項目を複数回含めることはできません。",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "ごみ箱の一括処理は 250 項目までに制限されています。",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "ごみ箱の項目を少なくとも 1 つ選択してください。",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND":
    "ごみ箱の項目が見つかりませんでした。",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "このごみ箱の項目に対する操作はすでに実行中です。",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "ごみ箱の完全削除ジョブは、ごみ箱のミューテーションから開始する必要があります。",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "このごみ箱の項目の復元はすでに実行中です。",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "選択した復元先のいずれかで、ごみ箱からの復元がすでに実行中です。",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "ごみ箱からの復元ジョブは、ごみ箱からの復元のミューテーションから開始する必要があります。",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "ごみ箱からの復元のプレビューが古くなっています。競合の選択をもう一度確認してください。",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "復元先が通常のファイルではないため、置き換えを拒否しました。",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "ごみ箱を利用できないため、ファイルの置き換えを拒否しました。",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "確認後に復元先が変更されました。この項目をプレビューして再試行してください。",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "このスケジュールされたスクリプトはすでに実行中です。",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED":
    "このスケジュールされたスクリプトは無効になっています。",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "このスケジュールされたスクリプトはもう存在しません。",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "スクリプトが見つかりませんでした。",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT":
    "このスクリプトはスケジュールされたスクリプトではありません。",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "選択したごみ箱の項目で同じ復元先を共有することはできません。",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "スコアを更新するファイル、シーズン、またはタイトルを選択してください。",
  "error.reason.JOB_SYMLINK_REFUSED":
    "復元先がシンボリックリンクのため、置き換えを拒否しました。",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "タイトルの削除ジョブは、タイトル削除のミューテーションから開始する必要があります。",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "タイトルの名前変更ジョブは、名前変更のミューテーションから開始する必要があります。",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "ごみ箱を表示する権限がありません。",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "タイトルの自動検出の階層の上限に達しました。",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE":
    "バッチサイズは正の値である必要があります。",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "このコレクションはこのタイトルに属していません。",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "設定されたルートフォルダーが無効です。",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "デフォルトのライブラリは削除できません。",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "このメディアタイプには既定のライブラリがありません。",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "このライブラリで対応しているデフォルトのモニタリングを選択してください。",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "単一ファイルの削除でディレクトリを削除することは拒否しました。",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "設定されたルートフォルダーの外にあるため、このパスの削除を拒否しました。",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "親ディレクトリがないため、このパスの削除を拒否しました。",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING":
    "このライブラリはすでに削除中です。",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "移動先フォルダーに、独立した、または未解決のタイトル境界が含まれています。",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "復元先がすでに使用されているため、このごみ箱内のファイルの復元を拒否しました。",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "エピソードフォルダーのオプショングループが無効です。",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID":
    "エピソードフォルダーのパターンが無効です。",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED":
    "エピソード ID が少なくとも 1 つ必要です。",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED":
    "エピソードを少なくとも 1 つ選択する必要があります。",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND":
    "外部字幕が見つかりませんでした。",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "保留中のインポートファイルを選択した映画に関連付けられませんでした。",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "保留中のインポートファイルを選択したエピソードに割り当てられませんでした。",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "移動先フォルダーにはすでに他のタイトルフォルダーが含まれています。これはタイトルフォルダーではなく整理用のフォルダーです。",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "フォルダーの所有権の競合は、割り当ても採用もできません。",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "リンクされたフォルダーは、スキャンする前に所有権を明示的に解決する必要があります。",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_LIBRARY":
    "リンクされたフォルダーがライブラリフォルダー内を指しているため、変換されませんでした。",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_TITLE_FOLDER":
    "リンクされたフォルダーが別のタイトルのフォルダー内を指しているため、変換されませんでした。",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_UNAVAILABLE":
    "リンクされたフォルダーのリンク先を読み取れないため、変換されませんでした。",
  "error.reason.LIBRARY_LINKED_FOLDER_LINKS_NOT_SUPPORTED":
    "このライブラリのストレージはリンクに対応していないため、リンクされたフォルダーは変換されませんでした。",
  "error.reason.LIBRARY_LINKED_FOLDER_CONVERSION_FAILED":
    "リンクされたフォルダーを、リンクを収めたフォルダーに変換できませんでした。",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "ライフサイクルによる削除対象のファイルが変更されました。再評価が必要です。",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "ライフサイクルによる削除のフィンガープリントが変更されました。",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "ライフサイクルによる削除の対象が変更されました。再評価が必要です。",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND":
    "メディアファイルが見つかりませんでした。",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "メディアの識別情報が提案されたタイトルフォルダーと矛盾しています。",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "設定されたメディアルートが利用できないため、このファイルの削除または復元を拒否しました。",
  "error.reason.LIBRARY_NAME_REQUIRED": "ライブラリ名は必須です。",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "安全な削除に使用できる設定済みのルートフォルダーがありません。",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "このタイトルにはファイルがあるため、ライブラリの番号付けは、ファイルを移動する名前変更と一緒にのみ変更されます。",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "この保留中のインポートはライブラリの番号付けの選択を待っていません。",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "一部のファイルを新しい番号付けに移動できないため、番号付けは変更されませんでした。",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "この番号付けのエピソード構成を保存できなかったため、番号付けとファイルはそのままにしました。",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "番号付けは変更されましたが、エピソード構成を保存できず、以前の番号付けに戻すこともできませんでした。ファイルは移動されていません。",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "選択したエピソードの 1 つ以上が対象のタイトルに属していません。",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "ブロックリストに追加できるのは、プロバイダーからダウンロードした字幕のみです。",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE":
    "所有フォルダーを利用できません。",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT":
    "パスはルートの外に出ることはできません。",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "パスまたは命名テンプレートに無効なパスの構成要素が含まれています。. と .. 以外の、空でない相対的な構成要素のみを使用してください。",
  "error.reason.LIBRARY_PATH_INVALID": "パスは絶対パスである必要があります。",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY":
    "ライブラリのパスがディレクトリではありません。",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "設定されたメディアルートの外にあるため、このパスの削除または復元を拒否しました。",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "この保留中のインポートはすでに解決中です。",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "保留中のインポートのディレクトリに関連付けるファイルがありません。",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "保留中のインポートに既知のタイトルがありません。",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "保留中のインポートのファイルを利用できません。",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED":
    "保留中のインポート ID は必須です。",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "一度に無視する保留中のインポートが多すぎます。",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND":
    "保留中のインポートが見つかりませんでした。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "保留中のインポートのパスがファイルではなくフォルダーのため、エピソードに割り当てられません。古いタイトルへのリンクは解除されたので、保留中のインポートを再読み込みして、フォルダーをもう一度タイトルに関連付けてください。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID":
    "保留中のインポートのパスがないか、無効です。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE":
    "保留中のインポートのパスがファイルではありません。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "保留中のインポートのパスがファイルでもディレクトリでもありません。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "保留中のインポートのパスに親フォルダーがありません。",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "保留中のインポートのパスを利用できません。",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "保留中のインポートには、エピソードへの明示的な割り当てが必要です。",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "記録されたメディアのパスにフォルダーがありません。",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "記録されたメディアのパスがタイトルの所有フォルダーの外にあります。",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "記録された字幕のパスがタイトルの所有フォルダーの外にあります。",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "ごみ箱のパスが安全ではないため、このファイルをごみ箱に移動することを拒否しました。",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "ごみ箱の項目 ID が有効な不透明 ID ではありません。",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "通常のファイルではないため、このファイルの削除または復元を拒否しました。",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "このメディアタイプでは名前の変更がオフになっています。",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING":
    "このタイトルの名前変更はすでに実行中です。",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP":
    "選択したタイトルフォルダーが重なっています。",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "提案された名前変更のパスがライブラリのルートの外にあります。",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "名前変更のプレビュー後にファイルが変更されました。もう一度プレビューしてください。",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "要求されたメディアタイプがタイトルのメディアタイプと一致しません。",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND":
    "ライブラリが見つかりませんでした。",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "このメディアタイプにはライブラリのルートが設定されていません。",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "このライブラリのルートはすでに別のライブラリで使用されています。",
  "error.reason.LIBRARY_ROOT_CANNOT_USED":
    "このライブラリのルートは使用できません。",
  "error.reason.LIBRARY_ROOT_DUPLICATED":
    "ライブラリのルートはライブラリ内で一意である必要があります。",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "同じルートが 2 回指定されています。各ルートにつき 1 つの項目だけを残してください。",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "削除を確認したルートが保存内容と一致しなくなりました。ライブラリを再読み込みして再試行してください。",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "この保存を行うと、確認されていないルートが削除されます。ライブラリを再読み込みし、保存する前にルートを確認してください。",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "そのフォルダーはすでにこのライブラリのルートです。再度追加せず、既存のルートをそのまま使用してください。",
  "error.reason.LIBRARY_ROOT_REQUIRED":
    "ライブラリには少なくとも 1 つのルートフォルダーが必要です。",
  "error.reason.LIBRARY_HOLDS_UNREADABLE_TITLES":
    "このライブラリまたはルートには、このバージョンの Scryer では読み取れないメディアタイプのタイトルがあるため、削除できません。",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "削除するルートの下にあるタイトルが移動中または削除中です。完了してから再試行してください。",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING":
    "ライブラリスキャンはすでに実行中です。",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "このライブラリスキャンのセッションはキャンセルできません。",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "このフォルダーはスキャン対象として有効なタイトル境界ではありません。",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND":
    "ライブラリスキャンのセッションが見つかりませんでした。",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED":
    "このメディアタイプではライブラリスキャンはサポートされていません。",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "スコープ付きポリシーによる削除ではディレクトリを削除できません。",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "選択したフォルダーは整理用のフォルダーか、複数のタイトルが混在する構成です。メディアを含むタイトルフォルダーを選択してください。",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "シンボリックリンクのため、このファイルの削除または復元を拒否しました。",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "命名テンプレートに対応しない波かっこがあります。",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "命名テンプレートには識別トークンを含める必要があります。",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "テンプレートのオプショングループが無効です。",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED":
    "名前変更のテンプレートは必須です。",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "命名テンプレートでサポートされていないトークンが使用されています。",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "このタイトルはすでにこのライブラリに存在します。",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY":
    "タイトルのディレクトリがディレクトリではありません。",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "タイトルフォルダーが別のタイトルと重なっているため、メディアの削除を拒否しました。",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED":
    "タイトルの識別情報が必要です。",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "名前変更のリクエストでタイトル ID が重複しています。",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "タイトルのライブラリスキャンは、エピソード形式のタイトルでのみサポートされています。",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER":
    "タイトルに所有フォルダーがありません。",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA":
    "タイトルに記録されたメディアがありません。",
  "error.reason.LIBRARY_TITLE_REQUIRED":
    "名前変更には少なくとも 1 つのタイトルが必要です。",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "エピソードフォルダーのトークンが閉じられていません。",
  "error.reason.LIST_ACCOUNT_DISABLED": "アカウントは無効になっています。",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND":
    "リストのアカウントのリンクが見つかりませんでした。",
  "error.reason.LIST_ACCOUNT_NOT_FOUND":
    "リストのアカウントが見つかりませんでした。",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "追加と検索にはタイトル管理の権限が必要です。",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK":
    "アカウントのリンクを開始できませんでした。",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "リストから外れたときの変更にはタイトル管理の権限が必要です。",
  "error.reason.LIST_EXCLUSION_NOT_FOUND":
    "リストの除外が見つかりませんでした。",
  "error.reason.LIST_OWNER_DISABLED": "リストの所有者は無効になっています。",
  "error.reason.LIST_OWNER_NOT_FOUND": "リストの所有者が見つかりませんでした。",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "このメンバーには個人リストが許可されていません。",
  "error.reason.LIST_PROVIDER_NOT_FOUND":
    "リストプロバイダーが見つかりませんでした。",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "リクエストの処理中にこのリストのアカウントが変更されました。ページを再読み込みして、もう一度お試しください。",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND":
    "リストの購読が見つかりませんでした。",
  "error.reason.LIST_TITLE_NOT_FOUND": "タイトルが見つかりませんでした。",
  "error.reason.LIST_USER_NOT_FOUND": "ユーザーが見つかりませんでした。",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "カタログはタイトルの記録されたフォルダーの外にあるファイルをマッピングできません。先にフォルダーのマッピングを修正してください。",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "このタイトルのカタログパスがあいまいです。移動する前にフォルダーのマッピングを修正してください。",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "確認済みのプランにこのタイトルの指示がありません。",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "ファイルを比較できませんでした。読み取り可能であることを確認して再試行してください。ソースは保持されています。",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "比較中に移動先が変更されました。ソースは保持されています。ファイルが変更されなくなってから再試行してください。",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "移動先のコピーに、この移動でソースと同一であると確認した内容がなくなりました。ソースは保持されています。再試行してファイルを再度比較してください。",
  "error.reason.LOCATION_DESTINATION_HOLDS_UNREADABLE_TITLES":
    "移動先に、このバージョンの Scryer では読み取れないメディアタイプのタイトルがあるため、タイトルを移動できません。",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "移動先にこのファイルを保存する空き容量が不足しています。ソースは保持されています。移動先の空き容量を確保して再試行してください。",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "移動先のステージングパスに、この移動で書き込んでいないファイルがあります。両方のファイルは保持されています。そのファイルを移動または削除して再試行してください。",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer には移動先にこのファイルを書き込む権限がありません。ソースは保持されています。フォルダーの権限を確認して再試行してください。",
  "error.reason.LOCATION_DESTINATION_REQUIRED":
    "移動先のライブラリまたはルートを選択してください。",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND":
    "移動先のタイトルが見つかりませんでした。",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "既存のパスが通常のファイルではありません。競合しているパスを解決して再試行してください。ソースは保持されています。",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "ソースのクリーンアップ前にファイルが変更されました。ソースは保持されています。再試行して再度比較してください。",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "比較中にファイルが変更されました。ソースは保持されています。ファイルが変更されなくなってから再試行してください。",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING":
    "ハッシュの計算中にファイルが変更されました。",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "このフォルダーはすでに別のタイトルが所有しています。入れ替えるか引き継ぐかを選択してください。",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "このフォルダーはこのライブラリのルート内にありません。",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "このフォルダーは別のタイトルが所有していないため、この解決方法は適用されません。",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "このフォルダーはタイトルフォルダーではなくライブラリのルートです。",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED": "フォルダーのパスは必須です。",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "完全ハッシュのバックフィルはすでに実行中です。",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED":
    "完全ハッシュのバックフィルがキャンセルされました。",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND":
    "ライブラリが見つかりませんでした。",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND":
    "ライブラリのルートが見つかりませんでした。",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED":
    "これらのタイトルの統合はブロックされています。",
  "error.reason.LOCATION_MERGE_UNAVAILABLE":
    "この統合には有効な識別情報のマッピングがありません。",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "複数のカタログレコードが同じパスを指すことになります。手動での移動を確定する前に、そのカタログの競合を解決してください。",
  "error.reason.LOCATION_OPERATION_NOT_FOUND":
    "場所の操作が見つかりませんでした。",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "場所の操作の移動元ライブラリを利用できません。",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "この場所の操作はまだ実行中です。キャンセルするか、停止するまで待ってください。",
  "error.reason.LOCATION_OWNERSHIP_BUSY":
    "現在、場所の操作がこれらの項目を処理しています。",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "フォルダーに . や .. の構成要素を含めることはできません。",
  "error.reason.LOCATION_PATH_NOT_FOUND": "パスが見つかりませんでした。",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "選択したフォルダーはライブラリのルートの外に解決されます。",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "タイトルの記録されたフォルダーはライブラリのルートであり、入れ替えるフォルダーではありません。代わりにフォルダーを引き継いでください。",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING": "復旧はすでに実行中です。",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "復旧はすでに確定済みです。レシートがない状態で別のコピーを認可することはできません。",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "コンテンツ検出の上限に達しました。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "復旧先の親フォルダーがどれも存在しません。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "復旧先が有効なタイトルフォルダーではありません。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "コンテンツの検出中に移動先が変更されました。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "移動先を確保できませんでした。元のファイルとステージングしたファイルは保持されています。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "移動先の内容が一致しません。両方のファイルは保持されています。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "複数の移動先ファイルが、見つからないソースのハッシュと一致しています。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "欠落したソースの全内容ハッシュに一致する移動先ファイルがありません。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "見つからないソースと同じ名前とサイズの移動先ファイルが複数あります。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "見つからないソースと同じ名前とサイズの移動先ファイルがありません。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "生成された移動先の一覧の上限を超えました。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "復旧計画に移動先がありません。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "移動先がタイトルのライブラリの外にあります。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "別のタイトルが重なっている移動先フォルダーを所有しています。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "復旧先の親がディレクトリではありません。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "移動先に親がありません。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "復旧するファイルの移動先が衝突しているか、タイトルフォルダーの外を指しています。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "移動先はすでに別のメディアレコードに関連付けられています。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "確認済みの移動先ルートがありません。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN":
    "確認済みの移動先がありません。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "生成された移動先に無関係な内容が含まれています。所有権は未解決のままです。",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "復旧ではドットセグメントを含むパスをたどりません。",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "ファイルシステムの識別情報を利用できません。",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "ファイルシステムの識別情報はサポートされていません。",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "復旧するファイルが保存されたプランにありません。",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "別のタイトルがソースまたは移動先のファイルを追跡しています。",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "フォルダー検出の上限に達しました。自動修復は行われません。",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "複数のフォルダーがこのタイトルを示しています。",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "フォルダーの正確な識別情報が変更されました。所有権は未解決のままです。",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "所有権を示すメディアや ID が完全一致するフォルダーがありません。",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "追跡しているフォルダーの識別情報がタイトルと矛盾しています。",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED":
    "完全ハッシュがありません。",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "生成された移動先は、この復旧で記録されたフォルダーではありません。",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "生成された移動先がディレクトリではありません。",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "生成された移動先が所有権の証跡なしですでに存在しています。",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "フォルダーの識別情報の証跡が矛盾しています。",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "識別情報のサイドカーがサポートされていないか、大きすぎます。",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "復旧にはハードリンクではなく、独立した移動先のコピーが必要です。",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "メディアが破損した上位フォルダーの直下にありません。",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "メディアに親フォルダーがありません。",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "復旧にはネイティブのファイルシステムの絶対パスが必要です。",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "タイトルの所有権が変更されました。元のファイルは保持されています。",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE":
    "復旧のパスを利用できません。",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND":
    "復旧プランが見つかりませんでした。",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED":
    "サポートされていない復旧プランです。",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "復旧先が設定されたごみ箱のストレージと重なっています。",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED":
    "復旧には通常のファイルが必要です。",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "復旧ではリパースポイントをたどりません。",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "ライブラリのルートが変更されました。復旧には新しいプランが必要です。",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "タイトルのライブラリにルートが設定されていません。",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "タイトルの所有権はルート破損のケースではありません。",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "この復旧のライブラリルートはもう設定されていません。",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "選択したルートが見つかりませんでした。",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "選択したルートが破損した上位フォルダーの下にありません。",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "ソースと移動先の両方が見つかりません。",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED":
    "確認中にソースが変更されました。",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "見つからないソースに内容全体の証明がありません。",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "ソースのファイル名を利用できません。",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "見つからないソースに証明済みの完全ハッシュがありません。",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "追跡しているソースは、確認済みのフォルダーにも、破損した上位フォルダーの直下にもありません。",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "ソースの親を利用できません。",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN":
    "復旧ではシンボリックリンクをたどりません。",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "復旧中にタイトルが変更されました。元のマッピングは保持されています。",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND":
    "タイトルが見つかりませんでした。",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "追跡しているメディアが変更されました。元のファイルは保持されています。",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "関連するメディアファイルを転送できませんでした。付随するファイルは保持されています。",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "関連するメディアの転送が中断されました。ソースは保持されています。",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "ルートの移動は 1 つのライブラリが対象です。複数のライブラリにまたがる選択では、移動先のライブラリを選択してください。",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED":
    "このルートの新しいパスを選択してください。",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "このルートフォルダーはライブラリに設定されたルートではありません。",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "選択したフォルダーが別のタイトルのフォルダーと重なっています。所有権は変更されていません。",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE":
    "この選択には移動するものがありません。",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "クリーンアップ時にコピーと区別するためソースを退避しましたが、元の名前に戻せませんでした。退避した場所に保持されており、何も削除されていません。",
  "error.setAsideSourceKeptNamed":
    "クリーンアップ時にコピーと区別するためソースを退避しましたが、元の名前に戻せませんでした。{{leftBehindPath}} に保持されており、何も削除されていません。",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "クリーンアップ前にソースが変更されたため、保持しました。",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "ファイルの配置中にソースが変更されました。",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "転送中にソースが変更されました。ソースは保持されています。ファイルが変更されなくなってから再試行してください。",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "クリーンアップ前にソースまたは移動先が変更されました。",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "ソースと移動先が同じパスです。",
  "error.reason.LOCATION_STALE_PLAN":
    "プランが変更されました。もう一度プレビューしてください。",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "このタイトルには入れ替えるフォルダーがありません。代わりにフォルダーを引き継いでください。",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "移動するタイトルを少なくとも 1 つ選択してください。",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "カタログの項目を更新する前に、転送したファイルを再度検証する必要があります。",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "転送したファイルの検証が完了していません。カタログの項目は変更されていません。",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "移動先に作成したリンクがソースであることを確認できず、削除もできなかったため、そのまま残っています。ソースは保持されています。再試行する前にそのパスを確認してください。",
  "error.reason.LOCATION_VERIFICATION_FAILED":
    "転送したファイルの検証に失敗しました。",
  "error.reason.LOCATION_VERIFICATION_MISMATCH":
    "移動先が検証に合格しませんでした。",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "このルールはすでにライブラリに対してアクションを実行しており、削除するとその記録が消えます。代わりに「無効」に設定してください。ルールは直ちに停止し、履歴は保持されます。",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "ライフサイクルのファイルの対象範囲があいまいです。",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "候補の数が変わりました。有効化する前に現在の数を確認してください。",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "子項目の削除にはエピソードまたはシーズンが必要です。",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "このルールは現在タイトルに対して処理を実行中です。「無効」に設定し、その処理が終わってから削除してください。",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles に互換性のない Unmonitor の前提ステップがあります。",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles にはそれより前の Unmonitor ステップが必要です。",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND":
    "ライフサイクルの除外が見つかりませんでした。",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "必須フィールドが空です。",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "ライフサイクルのファイルの所有権が変更されました。",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "ライフサイクルのファイルの対象が変更されました。再評価が必要です。",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID":
    "猶予期間は 0 日以上である必要があります。",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "猶予期間は最大 3650 日（10 年）です。",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES":
    "映画タイトルにはエピソードの一覧がありません。",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "このルールは特定の人物に関する情報を読み取るため、保存には権限を管理する権限が必要です。管理者に保存を依頼するか、それらの情報を使わないようにルールを書き直してください。",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "プレビューで受け付けるタイトルは最大 50 件です。",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "プレビューには 1～50 件の対象が必要です。",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "プレビューの対象が存在しないか、ルールのライブラリ外にあるか、選択したタイトルと範囲に属していません。",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "確認中にルールが変更されました。削除を有効化する前にもう一度確認してください。",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "削除を有効化する前にルールの設定を再確認する必要があります。確認画面を開き直してください。",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED":
    "ルールの評価に失敗しました。",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED":
    "ライフサイクルルールのコンパイルに失敗しました。",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND":
    "ライフサイクルのルールセットが見つかりませんでした。",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "このルールは Scryer に付属しているため編集できません。表示と状態の変更は可能です。",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "このルールは Scryer に付属しているため削除できません。代わりに「無効」に設定してください。",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "このルールは Scryer に付属しているため名前を変更できません。",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID":
    "ライフサイクルルールのソースが無効です。",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "このルールのアクションは何も変更しないため、ドライランとしてのみ実行できます。",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED":
    "ルールの検証に失敗しました。",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "ライフサイクルシーケンスのステップのパラメーターが無効です。",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED":
    "ライフサイクルの対象 ID は必須です。",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID":
    "ライフサイクルの対象の種類が無効です。",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "ライフサイクルの対象が見つからないか、このタイトルに属さなくなりました。",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "ライフサイクルのモニタリング解除の候補の識別情報がタイトルと一致しません。",
  "error.reason.MEDIA_ANALYSIS_INVALID": "メディアの解析結果が無効です。",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "アートワークのワーカー数は 2 または 4 である必要があります。",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "キャッシュされた JPEG のエンコーダーが無効な AVIF を返しました。",
  "error.reason.MEDIA_CACHED_WEBP_INVALID":
    "キャッシュされた JPEG のエンコーダーが無効な WebP を返しました。",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG":
    "キャッシュされた画像が JPEG ではありません。",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED":
    "キャッシュされた JPEG をデコードできませんでした。",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "キャッシュされた JPEG のサイズまたは目標の幅が無効です。",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED":
    "サポートされていない種類のキャッシュされた JPEG です。",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE":
    "キャッシュされた JPEG がソースのサイズ上限を超えています。",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE":
    "確保の延長は将来の日時である必要があります。",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "確保の延長では、有効な有期リースを延ばす必要があります。",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND":
    "コレクションが見つかりませんでした。",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY":
    "コレクションのフィールドを少なくとも 1 つ指定する必要があります。",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND":
    "移動先のライブラリが見つかりませんでした。",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "エピソードを利用可能にする前に、ディスクの解析結果を確認する必要があります。",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "ディスクのエピソードのマッピングには ISO イメージが必要です。",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE":
    "ディスクのエピソードのマッピングが重複しています。",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "ディスクのエピソードのマッピングが無効か、不完全です。",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "ディスクのエピソードのマッピング数の上限を超えました。",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "ディスクのエピソードが別のタイトルに属しているか、もう存在しません。",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_DISC":
    "ディスクのタイトルは ISO イメージまたは Blu-ray フォルダーに対してのみ選択できます。",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "ディスクの選択には ISO イメージが必要です。",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "ディスクタイトルの再生時間が、マッピングされたエピソードとしては不自然です。",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "各エピソードと個別の再生タイトルは、1 つのマッピングにのみ含めることができます。",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "エピソードのマッピングにはシリーズのタイトルが必要です。",
  "error.reason.MEDIA_EPISODE_NOT_FOUND": "エピソードが見つかりませんでした。",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY":
    "エピソードのフィールドを少なくとも 1 つ指定する必要があります。",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS":
    "外部 ID はすでに複数のタイトルに対応しています。",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND":
    "メディアタイプのライブラリが見つかりませんでした。",
  "error.reason.MEDIA_FILE_NOT_FOUND":
    "メディアファイルが見つかりませんでした。",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED":
    "メディアファイルの所有権が変更されました。",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED": "画像をデコードできませんでした。",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY":
    "画像のサイズは 0 以外である必要があります。",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "この画像はアートワークの上限を超えるピクセル数です。",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED":
    "画像の形式を検出できませんでした。",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED":
    "サポートされていない画像形式です。",
  "error.reason.MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED":
    "このプログレッシブ JPEG は、Scryer がデコードできない色のサブサンプリング方式を使用しています。",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "イメージに認識できるディスクタイトルがありません。",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "画像プロキシの応答のバイト列が画像のコンテンツタイプと一致しません。",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "サポートされていない画像プロキシのコンテンツタイプです。",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE":
    "画像プロキシの応答が大きすぎます。",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED":
    "承認されていない画像プロキシのソースです。",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "画像のソースが公開 HTTP URL の検証に失敗しました。",
  "error.reason.MEDIA_IMAGE_TRUNCATED":
    "画像ファイルが不完全です。データが最後のピクセルより前で終わっています。",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND": "ライブラリが見つかりませんでした。",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY":
    "ライブラリのパスはディレクトリである必要があります。",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE":
    "ライブラリのパスのエラーです。",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "このライブラリのルートはすでに設定されています。",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND":
    "ライブラリのルートが見つかりませんでした。",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "そのフォルダーはすでにこのライブラリのルートです。再度追加せず、既存のルートをそのまま使用してください。",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY":
    "ライブラリのルートのパスを空にすることはできません。",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "タイトルが参照している間は、ライブラリのルートを削除できません。",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE":
    "ライフサイクルの確保はもう有効ではありません。",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND":
    "リストのアカウントが見つかりませんでした。",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND":
    "リストの除外が見つかりませんでした。",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING":
    "リストの映画の選択がありません。",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND":
    "リストの購読が見つかりませんでした。",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND":
    "場所の操作が見つかりませんでした。",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "マッピングされたディスクタイトルの解析が不完全か、サポートされていません。",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "マッピングされたディスクタイトルの再生時間が確定していません。",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "マッピングされたディスクタイトルはもう存在しません。マッピングを確認してください。",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "マッピングされたエピソードはこのタイトルに属していません。",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "完全なディスクタイトルはそれぞれ 1 つのエピソードにマッピングしてください。複数エピソードを結合したものには、個別に作成された再生タイトルが必要です。",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "検索言語は最大 16 個まで指定できます。",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED":
    "選択した映画にサポートされている識別情報がありません。",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "ネイティブ診断はこのターゲットに組み込まれていません。",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "数値のディスクタイトルの識別情報が無効です。",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED":
    "タイトルの保留中のインポートを解決できませんでした。",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "再生マッピングの接続 ID が保存先と一致しません。",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "カタログの確定前に復旧がキャンセルされました。元のマッピングは保持されています。",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "復旧のカタログ証跡の上限を超えました。変更は行われていません。",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED":
    "復旧の識別情報が変更されました。",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED":
    "復旧中にメディアが変更されました。",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE":
    "現在の状態では復旧を再計画できません。",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID": "復旧の操作が無効です。",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND":
    "復旧の操作が見つかりませんでした。",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED":
    "復旧プランが変更されたか、未解決のままです。",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING": "復旧のルートがありません。",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "復旧のステージング証跡の上限を超えました。",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND":
    "復旧対象のタイトルが見つかりませんでした。",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "復旧には一致する完全な検証レシートが必要です。",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "復旧するファイルに永続的な検証レシートがありません。",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "確認前に登録済みのメディアのパスが変更されました。",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "移動アクションには名前変更先のパスが必要です。",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "要求されたディスクタイトルを確定できませんでした。確認の状態を確認してください。",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "要求されたディスクタイトルは存在しません。",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "詳細なモニタリングはシリーズとアニメのタイトルでのみ有効です。",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "承認中にリクエストのタイトルが変更されました。再試行してください。",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "承認された品質プロファイルの名前は必須です。",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "承認された品質プロファイルは必須です。",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "確保の延長では、有期リースを将来に向けて延ばす必要があります。",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "このメディアリクエストの所有者ではありません。",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "外部 ID が複数のタイトルに対応しています。",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED":
    "メディアリクエスト ID は必須です。",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "ライブラリのメディアタイプが、リクエストされたメディアのタイプと一致しません。",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND":
    "ライブラリが見つかりませんでした。",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "ライフサイクルの確保が見つかりませんでした。",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "リストの映画の承認では、選択した映画を保持する必要があります。",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "リストの映画のリクエストでは、選択した映画を保持する必要があります。",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "メディアリクエストには検索可能な SMG の識別子を含める必要があります。",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "詳細なモニタリングには、少なくとも 1 つのシーズンまたはシリーズ映画が必要です。",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG はこの映画のメタデータを返しませんでした。",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "再開できるのは却下されたメディアリクエストのみです。",
  "error.reason.MEDIA_REQUEST_NOT_FOUND": "リクエストが見つかりませんでした。",
  "error.reason.MEDIA_REQUEST_NOT_PENDING":
    "リクエストはもう保留中ではありません。",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING":
    "メディアリクエストはもう保留中ではありません。",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "再開できるのは却下されたメディアリクエストのみです。",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "品質プロファイル ID は必須です。",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "選択した品質プロファイルは不明です。",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED":
    "解放の理由が必要です。",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "リクエストされた品質プロファイルはこのライブラリでは許可されていません。",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "リクエストのモニタータイプはサポートされていません。",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED":
    "リクエストのタイトルは必須です。",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND":
    "メディアリクエストが見つかりませんでした。",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING":
    "メディアリクエストはもう保留中ではありません。",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "このタイトルは対象のライブラリにすでに存在します。",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "タイトルは変更中です。承認を再試行してください。",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "承認中にタイトルが変更されました。再試行してください。",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND":
    "タイトルが見つかりませんでした。",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID":
    "バッチサイズは 0 より大きい必要があります。",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "不明な検索言語があります。検索言語の選択肢にある言語を選んでください。",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED":
    "選択したルートが変更されました。",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND":
    "シリーズ映画のリンクが見つかりませんでした。",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "アカウントを選択できるのは Jellyfin または Emby サーバーからのみです。Plex アカウントは Plex でサインインしてリンクします。",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "メディアサーバーのベース URL は HTTP または HTTPS の URL である必要があります。",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "メディアサーバーのベース URL にクエリやフラグメントを含めることはできません。",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED":
    "メディアサーバーのベース URL は必須です。",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Emby の管理者のユーザー名とパスワードの両方が必要です。",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Jellyfin の管理者のユーザー名とパスワードの両方が必要です。",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "リンクされたアカウントがある接続のプロバイダーは変更できません。",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "Emby サーバーの URL を変更するには、保存済みの API キーが必要です。",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "Emby の API キーとローカル管理者の認証情報のどちらか一方を選択してください。両方は指定できません。",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "Jellyfin の API キーと Jellyfin の管理者ログイン情報のどちらか一方を選択してください。両方は指定できません。",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "メディアサーバーの接続 ID は必須です。",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "サーバー接続が見つかりませんでした。",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "このメディアサーバー接続はリンクされたアカウントから参照されています。代わりに無効にしてください。",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "このメディアサーバー接続は通知チャンネルから参照されています。代わりに無効にしてください。",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "ログイン、リンク、自動追加を有効にする前に、Plex サーバーを検出して選択してください。",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED":
    "Emby の API キーは必須です。",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND":
    "Emby のアバターが見つかりませんでした。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby 接続に確認済みのサーバー識別情報がありません。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "Emby 接続には確認済みの連携用 API キーが必要です。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Emby の接続テストには保存済みの連携用 API キーが必要です。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "Emby Connect の設定では、貼り付けた API キーやローカル管理者の認証情報は使用できません。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "Emby Connect のログインには確認済みのサーバー識別情報が必要です。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "Emby Connect のパスワードは必須です。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "この接続では Emby Connect でのサインインが無効になっています。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "Emby Connect のテストには Emby 接続が必要です。",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "Emby Connect のユーザー名またはメールアドレスは必須です。",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "Emby サーバーの識別情報が保存された接続と一致しません。",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "Emby のユーザー一覧には Emby 接続が必要です。",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Emby のユーザー一覧には保存済みの連携用 API キーが必要です。",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "有効な Emby 接続は確認済みの API キーを保持している必要があります。",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND":
    "エピソードが見つかりませんでした。",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "メディアサーバーの外部 URL に認証情報を含めることはできません。",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "メディアサーバーの外部 URL は HTTP または HTTPS の URL である必要があります。",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "メディアサーバーの外部 URL にクエリやフラグメントを含めることはできません。",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "Jellyfin のユーザー一覧には Jellyfin 接続が必要です。",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "Jellyfin のユーザー一覧には保存済みの API キーが必要です。Jellyfin のユーザーを読み込むには API キーを保存してください。",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "ローカルの Emby の設定では Emby Connect の認証情報は使用できません。",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "メディアサーバーのパスマッピングのソースパスは一意である必要があります。",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "Plex アカウントは選択したサーバーへのアクセス権がありません。",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex はそのアカウントでアクセスできるサーバーを返しませんでした。",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "選択した Emby Connect サーバーの識別情報が、接続可能なサーバーと一致しません。",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "選択した Plex サーバーは Plex の検出結果に含まれていませんでした。",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "Emby Connect サーバーを選択してください。",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "この接続を保存する前に Plex サーバーを選択してください。",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "Plex サーバーを選択する前に Plex でサインインしてください。",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "この接続をテストするには Plex でサインインしてください。",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "確認中にメディアのソースが変更されました。",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "確認中にメディアのソースまたは選択が変更されました。更新して再試行してください。",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "マッピング中にメディアのソースまたは選択が変更されました。更新して再試行してください。",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "タイトルはライブラリ間で移動できないため、タイトルのメディアタイプは変更できません。",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "サポートされていないタイトル画像のコンテンツタイプです。",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "タイトル画像のホストは承認されたアートワークプロバイダーではありません。",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "タイトル画像のリダイレクトは許可されていません。",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "タイトル画像が許可されている最大サイズを超えています。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "タイトル画像の URL に認証情報を含めることはできません。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY":
    "タイトル画像の URL を空にすることはできません。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "タイトル画像の URL にはホストを含める必要があります。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID":
    "タイトル画像の URL が無効です。",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "タイトル画像の URL には http または https を使用する必要があります。",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED":
    "選択したタイトルは統合できません。",
  "error.reason.MEDIA_TITLE_NAME_EMPTY":
    "タイトル名を空にすることはできません。",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS":
    "タイトルのスラッグが複数のタイトルに対応しています。",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED":
    "タイトルのタグ数が上限に達しています。",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND":
    "タイトルタグが見つかりませんでした。",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY":
    "タイトルのフィールドを少なくとも 1 つ指定する必要があります。",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "転送には移動先のライブラリと移動先のルートの両方が必要です。",
  "error.reason.MEDIA_VIDEO_NOT_FOUND":
    "選択したメディアに動画ストリームが見つかりませんでした。",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "通知チャンネルはメディアサーバー接続を参照できません。",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED":
    "通知チャンネルは無効になっています。",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "通知チャンネルのメディアサーバー接続のプロバイダーがチャンネルの種類と一致しません。",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED":
    "チャンネル名を空にすることはできません。",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND":
    "チャンネルが見つかりませんでした。",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID":
    "チャンネルの種類が無効です。",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "通知の設定は JSON オブジェクトである必要があります。",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "この通知イベントの種類は購読できません。",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN":
    "不明な通知イベントの種類です。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "メディアサーバー接続は無効になっています。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "メディアサーバー接続が見つかりませんでした。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "メディアサーバーの通知プロバイダーは、メディアサーバー接続を通じて対象にする必要があります。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "メディアサーバーの通知対象は「メディアサーバー」で管理する必要があります。",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "メディアサーバーのプロバイダーが無効です。",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "Plex Media Server のベース URL が無効です。",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "この種類のチャネルに対応する通知プラグインがインストールされていません。",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "この通知プロバイダーは選択したイベントの一部に対応していません。",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "この通知プロバイダーはテスト通知に対応していません。",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES":
    "この通知プロバイダーに必須の設定がありません。",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE":
    "この通知プロバイダーは利用できません。",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND":
    "購読が見つかりませんでした。",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "通知の購読の対象は必須です。",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "この対象の種類には通知の対象 ID が必要です。",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID":
    "通知の対象の種類が無効です。",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "対象 ID を指定する場合は、通知の対象の種類が必須です。",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "認証なしの認可コードは許可されなくなりました。",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "認証なしのリフレッシュグラントは許可されなくなりました。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH":
    "認可コードのバインディングが一致しません。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "認可コードの有効期限が切れているか、すでに使用されています。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID": "認可コードが無効です。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "認可コードのセッションはもう有効ではありません。",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE":
    "認可コードはもう有効ではありません。",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth クライアントが無効になっているか、利用できません。",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "OAuth クライアントの表示名は必須です。",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "OAuth クライアントの表示名は 120 文字以内にしてください。",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "OAuth クライアントが見つかりません。",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "不明な OAuth クライアントです。",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "code_challenge は有効な S256 の base64url 値である必要があります。",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "code_challenge_method は S256 である必要があります。",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "code_verifier は RFC 7636 の非予約文字 43〜128 文字である必要があります。",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "カスタム OAuth リダイレクト URI は、認証情報を含まない絶対 HTTPS URL である必要があります。",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "OAuth の許可が取り消されたか、利用できません。",
  "error.reason.OAUTH_INVALID_SCOPE":
    "要求された認可スコープはサポートされていません。",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "複数の Jellyfin 接続が一致します。接続を選択してください。",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED": "PKCE の検証に失敗しました。",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID":
    "OAuth リダイレクト URI は一意である必要があります。",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "redirect_uri にフラグメントを含めることはできません。",
  "error.reason.OAUTH_REDIRECT_URI_INVALID":
    "OAuth リダイレクト URI が無効です。",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "この redirect_uri はこの OAuth クライアントでは許可されていません。",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "OAuth リダイレクト URI を少なくとも 1 つ指定する必要があります。",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "リフレッシュトークンのクライアントが一致しません。",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID":
    "リフレッシュトークンが無効です。",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED":
    "リフレッシュトークンが再使用されました。",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED":
    "リフレッシュトークンは取り消されています。",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "リフレッシュトークンのセッションはもう有効ではありません。",
  "error.reason.OAUTH_TOKEN_MALFORMED":
    "OAuth トークンの形式が正しくありません。",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS":
    "OAuth ユーザーはもう存在しません。",
  "error.reason.PLUGIN_ALREADY_INSTALLED":
    "このプラグインはすでにインストールされています。",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "プラグインはすでに選択したリリースのバージョンです。",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "この形式に対応するアーカイブ展開プラグインが複数有効になっています。「設定 → プラグイン」でいずれかを無効にしてください。",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "アーカイブプラグインのパスが許可されたルートの外にあります。",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "アーカイブプラグインのパスが安全な相対パスではありません。",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "プラグインのアーティファクトには少なくとも 1 つのダイジェストが必要です。",
  "error.reason.PLUGIN_ARTIFACT_NOT_COMPONENT":
    "プラグインファイルは WebAssembly コンポーネントではありません。",
  "error.reason.PLUGIN_WASI_FILES_UNSUPPORTED":
    "このプラグインは、そのプラグイン契約ではファイルを扱えない WASI バージョン向けにビルドされています。",
  "error.reason.PLUGIN_WASI_VERSION_UNSUPPORTED":
    "このプラグインは、このバージョンの Scryer が対応していない WASI バージョン向けにビルドされています。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "このプラグインのアーティファクトではリダイレクトは許可されていません。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "プラグインのアーティファクトのリダイレクトに Location ヘッダーが含まれていませんでした。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "プラグインのアーティファクトのリダイレクトに無効な Location ヘッダーが含まれていました。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "プラグインのアーティファクトのリダイレクトに無効な Location URL が含まれていました。",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "プラグインのアーティファクトのダウンロードでリダイレクトが多すぎました。",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED":
    "プラグインのアーティファクトを信頼できませんでした。",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "このプラグインはこのバージョンの Scryer ではブロックされているため、テストできません。",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "プラグインの brotli 展開はこのターゲットに組み込まれていません。",
  "error.reason.PLUGIN_BUILT_INTO_HOST":
    "このプラグインは Scryer に組み込まれており、Scryer と一緒に更新されます。",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "これは同梱プラグインです。ローカルビルドをアップロードする前に、ダウンロードした上書き版をアンインストールしてください。",
  "error.reason.PLUGIN_PROVIDER_NAME_TAKEN":
    "このプラグインのプロバイダー名は、別のプラグインまたは組み込みクライアントがすでに使用しています。このプラグインを使うには、先にもう一方をアンインストールしてください。",
  "error.reason.PLUGIN_UPLOAD_REPLACES_OTHER_SOURCE":
    "この ID のプラグインは、カタログまたはリポジトリからインストールされています。アップロードしたファイルがそれを置き換え、保存済みの設定を引き継ぎます。",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "同梱の定義がないため、この組み込みプラグインを元に戻せません。",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "組み込みプラグインはアンインストールできません。代わりに無効にしてください。",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "プラグインカタログのリダイレクトにアーティファクトが含まれていませんでした。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "プラグインカタログのリダイレクトの catalog_version は 0 より大きくする必要があります。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "プラグインカタログのリダイレクトから使用可能なカタログを得られませんでした。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "プラグインカタログのリダイレクトの JSON が無効です。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "プラグインカタログのリダイレクトには少なくとも 1 つのアーティファクトが必要です。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "プラグインカタログのリダイレクトはサポートされていないスキーマを使用しています。",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "プラグインカタログはサポートされていないスキーマを使用しています。",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID":
    "プラグインカタログ v3 の JSON が無効です。",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID":
    "カタログのバージョンが無効です。",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "プラグインカタログのバージョンは 0 より大きい必要があります。",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "ランタイムの準備中にプラグインが変更されました。",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "ダウンロードクライアントの設定が無効です。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "コミュニティカタログソースの承認済みティアは verified_community である必要があります。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "コミュニティカタログソースが公開するプラグインはちょうど 1 つである必要があります。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "コミュニティカタログソースが、承認されたもの以外のプラグインを公開しました。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "コミュニティカタログソースの署名者リポジトリが、承認されたリポジトリと一致しません。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "コミュニティカタログソースのソースリポジトリが、承認されたリポジトリと一致しません。",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "コミュニティカタログソースのサポートティアが、承認されたティアと一致しません。",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "コミュニティカタログソースはルールパックを公開できません。",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "プラグインカタログに同じコミュニティソース ID が複数回記載されています。",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "コミュニティカタログソースは入れ子のコミュニティソースを公開できません。",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "コミュニティソースのサポートティアは verified_community である必要があります。",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "コンポーネントの記述子が保存済みのメタデータと異なります。",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "初期化されたコンポーネントの記述子が埋め込みメタデータと異なります。",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "コンポーネントの置き換えによってプラグインの識別情報が変わりました。",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "インストール済みのコンポーネントにより、プラグインのアップグレードがブロックされています。",
  "error.reason.PLUGIN_HELD_PAYLOAD_NOT_IMPORTED":
    "プラグインは Scryer が保持するペイロードを宣言していますが、そのコンポーネントはアクセスに必要なインターフェースをインポートしていません。",
  "error.reason.PLUGIN_HELD_PAYLOAD_NOT_DECLARED":
    "プラグインのコンポーネントは Scryer が保持するペイロードのインターフェースをインポートしていますが、記述子で宣言されていません。",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "展開後のペイロードが最大サイズを超えています。",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "展開後のサイズ上限が、このプラットフォームの最大バッファーサイズを超えています。",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "ダウンロードしたプラグインの記述子 ID がレジストリの ID と一致しません。",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED":
    "ダイジェストのアルゴリズムがありません。",
  "error.reason.PLUGIN_DIGEST_MISMATCH":
    "プラグインのアーティファクトの blake3 ダイジェストが一致しません。",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID":
    "ダイジェストの文字列が無効です。",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID":
    "ダイジェストの値は 16 進数である必要があります。",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED": "ダイジェストの値がありません。",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "プラグインのアーティファクトに blake3 ダイジェストが含まれていません。",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "ダウンロードしたプラグインのプラグインタイプが、レジストリが想定するものと一致しません。",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "ダウンロードしたプラグインのプロバイダータイプが、レジストリが想定するものと一致しません。",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "ダウンロードしたプラグインの SDK バージョンが、選択したリリースと一致しません。",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "ダウンロードしたプラグインのバージョンが、選択したリリースと一致しません。",
  "error.reason.PLUGIN_FIELD_REQUIRED": "必須フィールドが空です。",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED":
    "GitHub のオーナーがありません。",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "GitHub リポジトリにはオーナーとリポジトリ名を含める必要があります。",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "GitHub リポジトリの URL が無効です。",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED":
    "GitHub のリポジトリ名がありません。",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "プラグインカタログに同じプラグイン ID が複数回記載されています。",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "このインデクサーのホストはこのインスタンスでは許可されていません。",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "インストール済みのパックのバージョンが無効です。",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "インストール済みのプラグインの設定記述子を利用できません。",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID":
    "インストール済みのバージョンが無効です。",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "保存されているプラグインの記述子が無効です。",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "リストプロバイダーはメンバー自身のリストのみを読み取るため、そのメンバーのリンク済みアカウントが必要です。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "手動プラグインのカタログが UTF-8 ではありません。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "手動プラグインのカタログソースに GitHub リポジトリがありません。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "手動プラグインにソースリポジトリがありません。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "手動プラグインのリポジトリは github.com でホストされている必要があります。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "手動プラグインのリポジトリが公開するプラグインエントリはちょうど 1 つである必要があります。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "手動プラグインのリポジトリに SDK 互換のリリースがありません。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "手動プラグインのリポジトリが、別のソースリポジトリのプラグインを公開しました。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "手動プラグインのアップロードにはファイル名が必要です。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "手動プラグインのアップロードは .wasm または .wasm.zst ファイルである必要があります。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "手動プラグインのアップロードのペイロードが有効な base64 ではありません。",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "手動プラグインのアップロードには、リスクの明示的な承認が必要です。",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "プラグインに保存された記述子がありません。",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "プラグインに保存された WASM ダイジェストのアルゴリズムがありません。",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "プラグインに保存された WASM ダイジェストの値がありません。",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "プラグインに保存された WASM ペイロードがありません。",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "プラグインのアーティファクトに使用可能な blake3 ダイジェストがありません。",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "ダイジェストはサポートされている <algorithm>:<hex> 形式である必要があります。",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "インデクサーに設定されたエンドポイントを解決できませんでした。",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "選択した Newznab プロバイダーのプロファイルが無効です。",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "このプラグインはプラグインカタログにありません。",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "このプラグインには、この Scryer バージョンと互換性のあるリリースがなくなりました。",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "このプラグインはもうインストールされていません。",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "公式の NZBgeek プラグインは、組み込みインデクサーからの移行に使用できません。",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "ペイロードが最大サイズを超えています。",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "ペイロードが大きすぎるため、展開後のサイズを検証できません。",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "このプロバイダータイプはファーストパーティのコード用に予約されています。",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND":
    "プロキシの設定が見つかりませんでした。",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "このダウンロードクライアントではプロキシが無効になっています。",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "プラグインのリリースのアーティファクトのサイズは 0 より大きい必要があります。",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "プラグインのリリースのアーティファクトには wasm_digests を含める必要があります。",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "プラグインのリリースにアーティファクトのバリアントとエンコーディングの行が重複しています。",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "プラグインのリリースの max_scryer_version が無効です。",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "プラグインのリリースの min_scryer_version が無効です。",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "プラグインのリリースの min_scryer_version が max_scryer_version より大きくなっています。",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE":
    "リリースには少なくとも 1 つのアーティファクトが必要です。",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID":
    "プラグインのリリースのバージョンが無効です。",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "プラグインに同じリリースバージョンが複数回記載されています。",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "このプラグインは、公式プラグイン用に予約されているホストプロセス機能を要求しています。",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "必須のプラグイン設定がありません。",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND":
    "このプラグインはインストールされていません。",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "ダウンロード中にルールパックのカタログが変更されました。",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "ルールパックに重複したルール ID が含まれています。",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES":
    "ルールパックにルールが含まれていません。",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "ルールパックに必須フィールドが欠けたルールが含まれています。",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "ルールパックがカタログの ID とバージョンに一致しません。",
  "error.reason.PLUGIN_RULE_PACK_EMPTY":
    "ルールパックに空の必須フィールドがあります。",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "プラグインカタログに同じルールパック ID が複数回記載されています。",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "ルールパックの min_scryer_version が無効です。",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND":
    "ルールパックが見つかりませんでした。",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "ルールパックに互換性のあるアーティファクトがありません。",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "ルールパックのリリースには rule_pack_digests を含める必要があります。",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "ルールパックに同じリリースバージョンが複数回記載されています。",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "ルールパックの選択したアーティファクトのエンコーディングはサポートされていません。",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "ルールパックはサポートされていないスキーマバージョンを使用しています。",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "プラグインの sdk_constraint が無効です。",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "プラグインの選択したアーティファクトのサイズがカタログの記載と異なります。",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "プラグインの選択したアーティファクトが大きすぎて検証できません。",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "プラグインの選択したアーティファクトのエンコーディングはサポートされていません。",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "不明なプラグイン設定です。",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID": "プラグイン設定の値が無効です。",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "プラグインの署名検証はこのターゲットに組み込まれていません。",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "プラグインの署名者リポジトリがソースリポジトリと一致しません。",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "字幕プロバイダーの設定は JSON オブジェクトである必要があります。",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "字幕プロバイダーに必要なホストバインディングがありません。",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "字幕の入力パスはファイルを指している必要があります。",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE":
    "字幕の入力がサイズの上限を超えています。",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG":
    "字幕の入力が長さの上限を超えています。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "字幕の同期パスはファイルを指している必要があります。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "字幕同期プラグインの出力が通常のファイルではありません。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "字幕同期プラグインの出力が出力ディレクトリの外に出ています。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "字幕同期プラグインが想定外の出力パスを返しました。",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "字幕同期の出力がサイズの上限を超えています。",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "このクライアントの種類では接続テストはサポートされていません。",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "このプラグインタイプは組み込みの準備に対応していません。",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "このプラグインタイプは組み込みの復元に対応していません。",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "このプラグインタイプは実行時の削除に対応していません。",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "このプラグインタイプは実行時のインストールや更新に対応していません。",
  "error.reason.PLUGIN_URL_INVALID":
    "URL が無効です。http または https を使用する必要があります。",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "ダイジェストはサポートされていないアルゴリズムを使用しています。",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "プラグインの WASM アーティファクトが 128 MiB の上限を超えています。",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "プラグインの zstd 圧縮はこのターゲットに組み込まれていません。",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "プラグインの zstd 展開はこのターゲットに組み込まれていません。",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "このクライアントはアーティファクトのダウンロードに対応していません。",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "キャッシュされた JPEG のエンコードは利用できません。",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "カテゴリは制御文字を含まない 255 バイト以内である必要があります。",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "クライアントのルーティング検出はサポートされていません。",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "このアナライザーはディスクタイトルの選択に対応していません。",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND":
    "インデクサーの設定が見つかりませんでした。",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "検証中にインデクサーの設定が変更されました。再読み込みしてもう一度お試しください。",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "スラッグの検索で複数のタイトルが見つかりました。",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT":
    "ダウンロードクライアントを選択してください。",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "このアナライザーは構造診断に対応していません。",
  "error.reason.QUALITY_FILE_NOT_FOUND":
    "選択したファイルが見つかりませんでした。",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "ファイルのスコア評価に失敗しました。以前の評価が保持されています。",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "ファイルのスコアリングの入力が変更されました。もう一度更新してください。",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND":
    "メディアファイルが見つかりませんでした。",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND":
    "メディアタイトルが見つかりませんでした。",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "このスコアの更新は別のユーザーのものです。",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL":
    "スコア更新のキューがいっぱいです。",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "スコアの更新を行ったユーザーはもう存在しません。",
  "error.reason.QUALITY_SEASON_NOT_FOUND":
    "選択したシーズンが見つかりませんでした。",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "ファイル、シーズン、またはタイトルを 1～1000 件選択してください。",
  "error.reason.QUALITY_TITLE_NOT_FOUND":
    "選択したタイトルが見つかりませんでした。",
  "error.reason.RELEASE_TOKEN_EXPIRED":
    "検索結果の有効期限が切れました。もう一度検索してください。",
  "error.reason.RELEASE_TOKEN_INVALID":
    "リリースの選択を確認できませんでした。もう一度検索してください。",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED":
    "リクエストルールエンジンの構築に失敗しました。",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED": "必須フィールドが空です。",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "リースは 1～3650 日（10 年）、または無期限である必要があります。",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "ライブラリのメディアタイプが、リクエストされたメディアのタイプと一致しません。",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND":
    "ライブラリが見つかりませんでした。",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "このリクエストの判定を閲覧する権限がありません。",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "メディアリクエストには SMG の外部識別子を含める必要があります。",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "メディアリクエスト ID は必須です。",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND":
    "メディアリクエストが見つかりませんでした。",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "このルールは特定の人物に関する情報を読み取るため、保存には権限を管理する権限が必要です。管理者に保存を依頼するか、それらの情報を使わないようにルールを書き直してください。",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "1 つのリクエストに付けられるタグは最大 16 個です。",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED":
    "ルールの評価に失敗しました。",
  "error.reason.REQUEST_RULE_COMPILE_FAILED":
    "ルールのコンパイルに失敗しました。",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED":
    "ルールの検証に失敗しました。",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND":
    "サンプルのライブラリが見つかりませんでした。",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND":
    "サンプルのリクエスト者が見つかりませんでした。",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND":
    "リクエストのルールセットが見つかりませんでした。",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG": "タグは最大 64 文字です。",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "タグにサポートされていない文字が含まれています。英字、数字、'.'、'_'、'-'、またはスペースを使用してください。",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "タグを空にすることはできません。",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "タグを予約済みのプレフィックス 'scryer:' で始めることはできません。",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "ルールパックの自動更新には、インストール済みのメジャー/マイナーバージョンの安定版パッチが必要です。",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "同梱のルールパックのインストールが別の変更と競合しました。",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "同梱の TRaSH パックにテンプレートが含まれていません。",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID":
    "同梱の TRaSH パックが無効です。",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "同梱の TRaSH パックの識別情報またはスキーマはサポートされていません。",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "このテンプレートについて、重複したレガシーのロケールルールは採用できません。",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "追跡中のルールをコピーするには、コピー元を無効にする必要があります。",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "元のルールをオフにするには、コピー元のルールが必要です。",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "有効なテンプレートは、選択したパックの重複しないメンバーである必要があります。",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "映画のルールをテストするときはエピソードを選択できません。",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE":
    "このエピソードはこのタイトルに属していません。",
  "error.reason.RULE_EPISODE_NOT_FOUND": "エピソードが見つかりませんでした。",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "シリーズまたはアニメのルールをテストするにはエピソードが必要です。",
  "error.reason.RULE_FACETS_UNREADABLE":
    "このルールの対象となるメディアタイプを読み取れません。有効にする前に、メディアタイプを選択してください。",
  "error.reason.RULE_TAG_FILTER_UNREADABLE":
    "このルールの対象となるタグを読み取れません。有効にする前に、タグを選択してください。",
  "error.reason.RULE_EVALUATION_PHASE_UNREADABLE":
    "このバージョンの Scryer では、このルールをいつ評価するかを判別できないため、有効にできません。",
  "error.reason.RULE_FACET_INVALID":
    "このルールには、Scryer が認識できるメディアタイプのみを選択してください。",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE":
    "ルールエンジンの構築に失敗しました。",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "インデクサーの言語が多すぎるため、スコアリングのプレビューができません。",
  "error.reason.RULE_INPUT_RETIRED":
    "このルールは廃止された入力フィールドを使用しています。",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "このルールは簡易設定で管理されています。ルールを直接編集せず、その設定を変更してください。",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "管理対象の TRaSH Guides ロケールパックは定義済みのロケールポリシーを使用するため、フィルターできません。",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "管理対象または追跡中のルールは、編集する前にコピーする必要があります。",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "このメディアファイルはこのエピソードを含んでいません。",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "このメディアファイルはタイトルに見つかりません。",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "排他グループを使用できる有効なルールは 1 つだけです。",
  "error.reason.RULE_PACK_ALREADY_INSTALLED":
    "このルールパックはすでにインストールされています。",
  "error.reason.RULE_PACK_FACET_INVALID":
    "ルールパックのメディアタイプが無効です。",
  "error.reason.RULE_PACK_FACET_SCOPE_OUTSIDE_DECLARED":
    "ルールは、そのパックが対象とするメディアタイプにのみ限定できます。",
  "error.reason.RULE_PACK_FACET_SCOPE_TEMPLATE_ID_DUPLICATED":
    "同じ変更の中で、1 つのルールのメディアタイプが 2 回設定されました。",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "ルールパックのインストールが別の変更と競合しました。",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "ルールパックの優先テンプレート ID が重複しています。",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "ルールパックの設定が、不明または削除されたテンプレートを参照しています。",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED":
    "ルールパックのテンプレート ID が重複しています。",
  "error.reason.RULE_PACK_UPDATE_INVALID":
    "ルールパックの更新は新しいバージョンである必要があります。",
  "error.reason.RULE_PACK_UP_TO_DATE": "ルールパックはすでに最新です。",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "ルールパックのバージョンまたはダイジェストが、検証済みのカタログのリリースと一致しませんでした。",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "プレビューでルールの編集とコピーを同時に行うことはできません。",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "プレビューには下書きまたは保存済みのルールセットが必要です。",
  "error.reason.RULE_PUBLISHED_INVALID":
    "公開日時は RFC 2822 または RFC 3339 のタイムスタンプである必要があります。",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "リリース名が長すぎるため、スコアリングのプレビューができません。",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED":
    "このパックのルールはコピーできません。",
  "error.reason.RULE_SET_FIELD_REQUIRED":
    "ルールセットのフィールドを少なくとも 1 つ指定する必要があります。",
  "error.reason.RULE_SET_NOT_FOUND": "ルールセットが見つかりませんでした。",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK":
    "このルールセットはルールパックで追跡されていません。",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE":
    "サイズ（バイト）は負の値にできません。",
  "error.reason.RULE_SOURCE_INVALID": "ルールのソースが無効です。",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "ルールのソースが廃止されたフィールドを使用しています。",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "保存済みのメディアファイルは、それ自体のサイズと一覧の情報でスコア付けされます。サイズと一覧の入力はリリース名にのみ適用されます。",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "タグフィルターは管理対象のルールセットにのみ適用されます。",
  "error.reason.RULE_TARGETS_PERSON":
    "リクエストルールで特定の人物を対象にすることはできません。",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "保存済みのルールのテストには、下書き、編集、コピーのコンテキストを含めることはできません。",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "リリース名と保存済みのメディアファイルのどちらか一方をテストしてください。両方は指定できません。",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "タイトルと、リリース名または保存済みのメディアファイルのいずれかが必要です。",
  "error.reason.RULE_TITLE_REQUIRED": "タイトルは必須です。",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "このルールはコミュニティパックで追跡されています。メンバーの改訂を一括で保つため、設定は追跡中のパックから変更するか、内容をカスタマイズするにはコピーしてください。",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "追跡中のルールパックの自動更新は無効になっています。",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "追跡中のルールパックが変更されました。再読み込みして再試行してください。",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND":
    "追跡中のルールパックが見つかりませんでした。",
  "error.reason.RULE_TRACKED_RULE_REQUIRED": "追跡中のルールがありません。",
  "error.reason.RULE_VALIDATION_ERROR": "ルールの検証エラーです。",
  "error.reason.RULE_VALIDATION_FAILED": "ルールの検証に失敗しました。",
  "error.reason.RULE_VERSION_INVALID":
    "バージョンが有効なセマンティックバージョンではありません。",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE": "投票数は負の値にできません。",
  "error.reason.RULE_TEST_DETAILS_URL_UNSUPPORTED":
    "詳細リンクは AnimeBytes または Nyaa のトレントページである必要があります。",
  "error.reason.RULE_TEST_INFO_HASH_INVALID":
    "infohash は 16 進数 40 桁または base32 で 32 文字である必要があります。",
  "error.reason.SCRIPTS_FACET_INVALID":
    "このスクリプトには、Scryer が認識できるメディアタイプのみを選択してください。",
  "error.reason.SCRIPTS_FACETS_UNREADABLE":
    "このスクリプトの対象となるメディアタイプを読み取れません。有効にする前に、メディアタイプを選択してください。",
  "error.reason.SCRIPTS_SCHEDULE_INVALID":
    "スクリプトのスケジュールが無効です。",
  "error.reason.STANDBY_NOT_FOUND": "この保存済み候補はもう存在しません。",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "この保存済み候補は利用できなくなりました。一覧を更新して再試行してください。",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "保存済みリリースをキューに追加できませんでした。再試行は引き続き可能です。",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "このリリースはタイトルのブロックリストに登録されています。キューに追加するにはブロックリストから削除してください。",
  "error.reason.STANDBY_ALREADY_ACTIVE":
    "このリリースはすでにダウンロードキューにあります。",
  "error.reason.STANDBY_TITLE_BUSY":
    "このタイトルで別の検索またはキュー操作が実行中です。完了後に再試行してください。",
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET":
    "アカウントにパスワードが設定されていません。",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "不明なアクター機能のクレームです。",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "SCRYER_DISABLE_DEFAULT_ADMIN により admin は無効になっています。既定の管理者を使用するには、その設定を削除して再起動してください。",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED":
    "管理者のパスワードは必須です。",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET には SCRYER_ADMIN_PASSWORD または SCRYER_ADMIN_PASSWORD_FILE が必要です。",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED":
    "管理者のユーザー名は必須です。",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN には、使用可能なパスワードを持つ有効なローカルの完全な管理者が別に必要です。",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Anonymous は認証なしの監査の帰属用に予約されています。",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "認証セッションが無効化されました。",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "このバックアップバンドルは暗号化されており、パスワードが必要です。",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "このバックアップにはファイルとフォルダー以外のものが含まれているため、復元できません。",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID":
    "バックアップバンドルが無効です。",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND":
    "バックアップバンドルが見つかりませんでした。",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "復元のためにこのバックアップを展開するのに十分な空きディスク容量がありません。",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "バックアップバンドルはまだ作成中です。",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "バックアップのテーブルが、このバージョンの Scryer で復元できるものと一致しません。",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "このバックアップには Scryer のバックアップより多くのエントリが含まれているため、復元できません。",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "バックアップのチェックサムマニフェストが不完全です。",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH":
    "バックアップのチェックサムが一致しません。",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED":
    "バックアップを作成できませんでした。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "不明なバックアップのダウンロード対象です。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "バックアップのダウンロードトークンのファイル名がリクエストと一致しません。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID":
    "バックアップのダウンロードトークンが無効です。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "バックアップのダウンロードトークンの種類が無効です。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "バックアップのダウンロードトークンの対象が操作者と一致しません。",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "バックアップのダウンロードトークンの対象が空です。",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "バックアップの暗号化メタデータが無効です。",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "バックアップのエクスポートには、設定済みの暗号化マスターキーが必要です。",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "バックアップのエクスポートには空でないパスワードが必要です。",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID":
    "バックアップのファイル名が無効です。",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "このバックアップ形式のバージョンはサポートされていません。",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID":
    "バックアップのマニフェストが無効です。",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING":
    "バックアップのマニフェストがありません。",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND":
    "バックアップのメタデータが見つかりませんでした。",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "バックアップのパーツのパスがバンドルのルートの外に出ています。",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "バックアップのパーツのパスは通常のファイルである必要があります。",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "バックアップのパーツのパスを読み取れません。",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "フルバックアップにはバックアップのパスワードが必要です。",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID":
    "バックアップのシークレットのペイロードが無効です。",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING":
    "バックアップのシークレットのペイロードがありません。",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "初期管理者に使用可能な認証情報がありません。",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "新しい初期管理者には SCRYER_ADMIN_PASSWORD または SCRYER_ADMIN_PASSWORD_FILE が必要です。",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "現在のユーザーのログイン状態は変更できません。",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "SCRYER_DISABLE_DEFAULT_ADMIN が true の間は admin を作成できません。",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER":
    "現在のユーザーは削除できません。",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "既定の admin は削除できません。代わりにログインを無効にしてください。",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "最後の完全な管理者は削除できません。",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "最後の完全な管理者を降格することはできません。",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "使用可能な管理者が他にいない状態で admin を無効にすることはできません。",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "使用可能な最後の完全な管理者は無効にできません。",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "SCRYER_DISABLE_DEFAULT_ADMIN が true の間は admin を作成または選択できません。",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "自分自身のユーザー管理または権限管理のアクセス権は削除できません。",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "自分自身の認証要素はリセットできません。",
  "error.reason.SECURITY_GRANT_EXCEEDS_ACTOR":
    "付与できるのは、あなた自身が持つ権限だけです。",
  "error.reason.SECURITY_TARGET_OUTRANKS_ACTOR":
    "このユーザーはあなたにない権限を持っているため、そのアカウントを管理できません。",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "このユーザーのバックアップダウンロード用の署名キーを解決できません。",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "このユーザーのリリース候補用の署名キーを解決できません。",
  "error.reason.SECURITY_CONNECTION_DISABLED":
    "このサインイン接続は無効になっています。",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "このサインイン接続は外部サインイン用に設定されていません。",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "外部アカウントに Scryer のユーザー名を割り当てられませんでした。",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "認証情報が無効です。",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE": "認証情報を利用できません。",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT":
    "現在のパスワードが正しくありません。",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID":
    "現在のパスワードが無効です。",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED":
    "現在のパスワードは必須です。",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "再認証には現在のパスワードが必要です。",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "認証中に検出可能なパスキーの資格情報が変更されました。",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "検出可能なパスキーの資格情報が、特定されたユーザーのものではありません。",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "検出可能なパスキーの資格情報が見つかりませんでした。",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "Emby アカウントはすでにリンクまたは招待されています。",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby 接続に確認済みのサーバー識別情報がありません。",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "この接続では Emby Connect でのサインインが無効になっています。",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Emby の招待には保存済みの連携用 API キーが必要です。",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Emby の招待では、選択リストから Emby ユーザーを選ぶ必要があります。",
  "error.reason.SECURITY_EMBY_SIGN_FAILED":
    "Emby でのサインインに失敗しました。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "暗号化されたバックアップのヘッダーが途中で切れています。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "暗号化されたバックアップのメタデータヘッダーが途中で切れています。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "暗号化されたバックアップのメタデータが途中で切れています。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "暗号化されたバックアップのペイロード長が無効です。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "暗号化されたバックアップのペイロード長が途中で切れています。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "暗号化されたバックアップのペイロードが途中で切れているか、無効です。",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "この暗号化バックアップのバージョンはサポートされていません。",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "外部で管理されているユーザーは Scryer のパスワードを設定できません。",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED":
    "外部アカウントは無効になっています。",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "外部アカウントは無効になっており、管理者による修復が必要です。",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "外部アカウントが見つかりませんでした。",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED":
    "外部アカウントは招待されていません。",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "次回のバックアップ日を計算できませんでした。",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "バックアップバンドルを復号できませんでした。パスワードが間違っているか、データが破損しています。",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "パスワードからバックアップの暗号化キーを導出できませんでした。",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "検出可能なパスキーによる認証を完了できませんでした。",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "パスキーによる認証を完了できませんでした。",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "パスキーの登録を完了できませんでした。",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "検出可能なパスキーによる認証を特定できませんでした。",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "設定されたローカルのバックアップ時刻を解決できませんでした。",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "検出可能なパスキーによる認証を開始できませんでした。",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "パスキーによる認証を開始できませんでした。",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "パスキーの登録を開始できませんでした。",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "Jellyfin アカウントはすでにリンクまたは招待されています。",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "Jellyfin 接続の認可が変更されました。",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "Jellyfin 接続を利用できません。",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Jellyfin の認証情報が無効です。",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Jellyfin の招待では、選択リストから Jellyfin ユーザーを選ぶ必要があります。",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Jellyfin の招待には、Scryer が不変のユーザー ID を解決できるよう、保存済みの Jellyfin API キーが必要です。",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "Jellyfin のリンクの認可が変更されました。",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID":
    "Jellyfin のユーザー ID が無効です。",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Jellyfin ユーザーの確認に失敗しました。",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "ローカルのパスワードまたはパスキーがない状態で、最後の外部ログインのリンクを解除することはできません。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "ログイン確認のチャレンジはすでに使用されています。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "ログイン確認のチャレンジの有効期限が切れました。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "ログイン確認のチャレンジが無効化されました。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "ログイン確認のチャレンジを利用できません。",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "ログイン確認のユーザーを利用できません。",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "バックアップのダウンロードトークンの形式が正しくありません。",
  "error.reason.SECURITY_MALFORMED_TOKEN": "トークンの形式が正しくありません。",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING":
    "手動バックアップはすでに実行中です。",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "新しいパスワードは一時パスワードと異なる必要があります。",
  "error.reason.SECURITY_NOT_ENABLED":
    "このサインインプロバイダーはこの用途では有効になっていません。",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE":
    "OAuth クライアントを利用できません。",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "この OAuth の許可は Jellyfin のリンクに使用できません。",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "OAuth トークンにアクターの機能を含めることはできません。",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "OAuth トークンにアプリの権限を含めることはできません。",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID":
    "OAuth トークンのクレームが無効です。",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "パスキー認証が設定されていません。",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "パスキー認証の応答ペイロードが無効です。",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "フォームログインが無効の間はパスキー認証を利用できません。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "パスキーのチャレンジが現在のユーザーのものではありません。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "パスキーのチャレンジがこのログイン確認のものではありません。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED":
    "パスキーのチャレンジの有効期限が切れました。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "パスキーのチャレンジがアクターに紐付いていません。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "パスキーのチャレンジが認証セレモニーではありません。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND":
    "パスキーのチャレンジが見つかりませんでした。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "パスキーのチャレンジが登録セレモニーではありません。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "パスキーのチャレンジのセッションが無効化されました。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "パスキーのチャレンジに認証セレモニーが保存されています。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "パスキーのチャレンジに登録セレモニーが保存されています。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "パスキーのチャレンジの認証目的が想定外です。",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "パスキーのチャレンジの登録目的が想定外です。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "認証中にパスキーの資格情報が変更されました。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "パスキーの資格情報がチャレンジのユーザーのものではありません。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "パスキーの資格情報がこのログイン確認のものではありません。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "この資格情報 ID のパスキーはすでに登録されています。",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND":
    "パスキーの資格情報が見つかりませんでした。",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "パスキーの認証要素はもう利用できません。",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "パスキーの再認証チャレンジは別のユーザーのものです。",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "このアカウントではパスキーによる再認証を利用できません。",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "パスキー登録の応答ペイロードが無効です。",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "パスワード変更の登録トークンのクレームが無効です。",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "サポートされていないパスワードハッシュのバージョンです。",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "パスワードは {{minLength}} 文字以上である必要があります。",
  "error.passwordLengthRequirement":
    "パスワードが設定された長さの要件を満たしていません。",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "このアカウントではパスワードによる再認証を利用できません。",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "パスワードは必須です。",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "Plex アカウントはすでにリンクまたは招待されています。",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Plex の招待では、選択リストから Plex ユーザーを選ぶ必要があります。",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Plex の招待には、Scryer が不変のユーザー ID を解決できるよう、保存済みの Plex トークンが必要です。",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "Plex を認証に使用する前に、Plex サーバーの検出が必要です。",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "準備したバックアップディレクトリにサポートされていないエントリが含まれています。",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "recovery-admin のログインは環境変数で管理されています。",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "recovery-admin ユーザーは外部で管理されているため、ローカルログイン用に修復できません。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "リリース候補の有効期限が切れました。もう一度検索してください。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "リリース候補トークンのエピソードセットのスコープが空です。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "リリース候補トークンの種類が無効です。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "リリース候補トークンにコレクションのスコープ ID がありません。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "リリース候補トークンにエピソードのスコープ ID がありません。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "リリース候補トークンにエピソードセットのスコープ ID がありません。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "リリース候補トークンにシリーズ映画のスコープ ID がありません。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "リリース候補トークンにはソースのヒントが必要です。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "リリース候補トークンにはソースのタイトルが必要です。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "リリース候補トークンのスコープがリクエストと一致しません。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "リリース候補トークンの対象が操作者と一致しません。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "リリース候補トークンのタイトルがリクエストと一致しません。",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "リリース候補トークンのスコープが不明です。",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "このリリースのシーダー数が、このインデクサーの最小値を下回っています。",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "要求されたログイン確認の認証要素を利用できません。",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "ユーザー名 recovery-admin はインスタンスの復旧用に予約されています。",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "制限付きの認証トークンにアクターの機能を含めることはできません。",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME が既存のユーザー名と競合しています。保存されている正確な表記を使用してください。",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME には予約されていないローカル管理者を指定する必要があります。",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "選択した初期アカウントは、すでに有効なローカルの完全な管理者である必要があります。ロックアウトには復旧を使用してください。",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "選択した Emby ユーザーが、設定されたサーバー上に見つかりませんでした。",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "選択した Jellyfin ユーザーが、設定されたサーバー上に見つかりませんでした。",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "選択した Plex ユーザーが、設定されたアカウントに見つかりませんでした。",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "セッションの期間は 1～365 日である必要があります。",
  "error.reason.SECURITY_TOKEN_INVALID": "トークンが無効です。",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS":
    "トークンの対象はもう存在しません。",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN": "不明なトークンの対象です。",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED":
    "TOTP はすでに有効になっています。",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "TOTP チャレンジの有効期限が切れたか、存在しません。もう一度サインインしてください。",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "TOTP の登録チャレンジの有効期限が切れました。",
  "error.reason.SECURITY_USERNAME_REQUIRED": "ユーザー名は必須です。",
  "error.reason.SECURITY_USER_ALREADY_EXISTS":
    "このユーザーはすでに存在します。",
  "error.reason.SECURITY_USER_NOT_FOUND": "ユーザーが見つかりませんでした。",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "自分のパスワードはユーザー管理ではなくプロフィールから変更してください。",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID":
    "v2 のパスワードハッシュが無効です。",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "確認済みの外部 ID の接続が、要求された接続と一致しませんでした。",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "確認済みの外部 ID のプロバイダーが、要求されたプロバイダーと一致しませんでした。",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED":
    "この操作を実行する権限がありません。",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND":
    "完了したダウンロードが見つかりませんでした。",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "このダウンロードクライアントには無効なプロキシが割り当てられています。",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "ダウンロードクライアントの項目 ID は必須です。",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "このダウンロードクライアントは存在しないプロキシを使用しています。別のプロキシを選択してください。",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED":
    "このライブラリへのアクセス権がありません。",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS":
    "メンテナンス操作を実行中です。",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG はこの映画のメタデータを返しませんでした。",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED":
    "タイトルの識別情報が必要です。",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE":
    "タイトル ID は正の値である必要があります。",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "取得のポーリング間隔は 1 秒以上である必要があります。",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "取得のしきい値は負の値にできません。",
  "error.reason.SETTINGS_STALLED_TORRENT_TIMEOUT_OUT_OF_RANGE":
    "停滞した torrent のタイムアウトは 1〜720 時間にしてください。",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "取得の巡回間隔は 1 秒以上である必要があります。",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "アニメ固有の設定にはアニメのライブラリが必要です。",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "アニメ固有の設定にはスコープ anime が必要です。",
  "wanted.standby": "スタンバイ · {{count}}",
  "wanted.standbyTooltip":
    "現在の取得が失敗した場合、保存済みの候補 {{count}} 件が順に試されます。",
  "wanted.standbyScopeNote":
    "この範囲に紐づく行を数えます。シーズンパックはシーズンの基準エピソードで数えます。",
  "wanted.loadingStandby": "保存済みの候補を読み込み中…",
  "wanted.standbyCandidates": "スタンバイ候補 · {{count}}",
  "wanted.downloadStandby": "ダウンロード",
  "wanted.downloadStandbyLabel": "{{name}} をダウンロード",
  "wanted.standbyConflictTitle": "進行中のダウンロードがあります",
  "wanted.standbyConflictDescription":
    "これらのダウンロードと並行して {{name}} をキューに追加するか、それらをキャンセルして代わりにキューに追加します。",
  "wanted.standbyQueue": "キューに追加",
  "wanted.standbyQueuedRefreshFailed":
    "リリースはキューに追加されましたが、一覧を更新できませんでした。ページを再読み込みして現在の状態を確認してください。",
  "wanted.standbyCancelAndQueue": "キャンセルしてキューに追加",
  "wanted.standbyQueuedCancelFailed":
    "リリースはキューに追加されましたが、競合するダウンロード {{count}} 件をキャンセルできず、まだ実行中です。",
  "wanted.standbyRank": "順位 {{rank}}",
  "wanted.standbyIndexer": "インデクサー",
  "wanted.standbySize": "サイズ",
  "wanted.standbySeeders": "シーダー",
  "wanted.standbyScore": "スコア",
  "wanted.standbyAge": "経過時間",
  "wanted.seasonPack": "シーズンパック",
  "wanted.noStandbyCandidates": "スタンバイ候補なし",
  "settings.oauthJellyfinCallbackCopied":
    "Jellyfin のコールバック URL をコピーしました。",
  "settings.oauthClientIdCopied": "OAuth クライアント ID をコピーしました。",
  "status.copyFailedSelected":
    "コピーできませんでした。テキストは選択済みです。Ctrl+C または ⌘C を押してください。",
  "status.copyFailed":
    "コピーできませんでした。ブラウザーがクリップボードへのアクセスを拒否しました。",
  "pendingImports.conflict.returnToConflicts": "フォルダーの競合に戻る",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "このフォルダー名の変更を行うと、追加の映画ファイルがタイトルフォルダーの外に残ります。フォルダー名をそのままにするか、名前を変更する前にタイトルを追加ファイルごと移動してください。",
  "pendingImports.conflict.taskMissing":
    "この解決タスクは利用できなくなりました。アクティビティで場所の操作を確認するか、この進行状況パネルを閉じてください。",
  "pendingImports.conflict.hideProgress": "進行状況を非表示",
  "pendingImports.conflict.showFiles": "ファイルを表示",
  "pendingImports.conflict.sampledFiles":
    "パスは一部のみ表示しています。件数にはすべてのファイルが含まれます。",
  "pendingImports.conflict.ownershipHelp":
    "このタイトルはすでに {{folder}} を所有しています。「すべて採用」または「1つを保持」をプレビューしてフォルダーを整理するか、このフォルダーが別のタイトルのものであれば「一致を修正」を使用してください。",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "解決する保留中のフォルダーの競合を選択してください。",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "選択した競合はもう存在しません。ページを再読み込みしてください。",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED":
    "この競合はこのワークフローでは解決できません。",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "競合しているファイルまたはフォルダーがもう存在しません。アクセスを復元するか、ライブラリを再スキャンしてください。",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "競合フォルダーのパスがディレクトリではなくファイルを指しています。",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "Scryer には競合しているファイルまたはフォルダーを読み取る権限がありません。",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "競合しているファイルまたはフォルダーを読み取れませんでした。ストレージへのアクセスを確認し、プレビューを更新してください。",
  "error.reason.LOCATION_CONFLICT_NETWORK_SHARE_UNSUPPORTED":
    "ネットワーク共有上のフォルダーは統合できません。",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "競合のプレビューを準備できませんでした。プレビューを更新し、それでも失敗する場合はサーバーログを確認してください。",
  "pendingImports.conflict.actionableCount":
    "{{failed}} 件は解決できないため、スキップされます。",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "フォルダーが許可されたルートの外にあるか、安全にアクセスできません。",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "フォルダーの所有権が変更されました。プレビューを更新してください。",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "この競合の解決に必要なメディアがありません。",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "ファイルまたはフォルダーの所有権が変更されました。適用する前にプレビューを更新してください。",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "続行する前に、一覧にある完全削除を確認してください。",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "プレビュー後にファイルが変更されました。プレビューを更新してください。",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "ごみ箱の移動先を利用できません。アクセスを復元してから再試行してください。",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "競合フォルダーに、別のタイトル名を持つ映画が含まれています。各映画をそれぞれのフォルダーに移動してから、プレビューを更新してください。",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "このタイトルは複数のパートに分かれているため、1つのファイルを保持すると他のファイルが削除されます。代わりに「すべて採用」を使用してください。",
  "pendingImports.conflict.select": "競合を選択",
  "pendingImports.conflict.adoptAll": "すべて採用",
  "pendingImports.conflict.keepOne": "1つを保持",
  "pendingImports.conflict.title": "フォルダーの競合を解決",
  "pendingImports.conflict.policy": "メディアポリシー",
  "pendingImports.conflict.leftovers": "残りのファイル",
  "pendingImports.conflict.preserveAll": "すべてのファイルを保持",
  "pendingImports.conflict.mediaOnly": "メディアファイルのみ保持",
  "pendingImports.conflict.preview": "プレビューを更新",
  "pendingImports.conflict.sampled":
    "これは一部のサンプルです。件数には選択範囲全体が含まれます。",
  "pendingImports.conflict.titleColumn": "タイトル",
  "pendingImports.conflict.primary": "プライマリファイル",
  "pendingImports.conflict.moveBytes": "移動予定",
  "pendingImports.conflict.recycleBytes": "ごみ箱へ移動予定",
  "pendingImports.conflict.leftoverFiles": "残りのファイル",
  "pendingImports.conflict.renamedFiles": "{{count}} 件の名前を変更",
  "pendingImports.conflict.filesBytes": "{{count}} ファイル · {{bytes}}",
  "pendingImports.conflict.filesBytes.one": "{{count}} ファイル · {{bytes}}",
  "pendingImports.conflict.apply": "解決を適用",
  "pendingImports.conflict.permanentTitle": "ファイルを完全に削除しますか？",
  "pendingImports.conflict.permanentDescription":
    "ごみ箱が設定されていません。プレビューした {{count}} 件のファイル（{{bytes}}）は完全に削除されます。この操作は元に戻せません。",
  "pendingImports.conflict.permanentConfirm": "完全に削除",
  "pendingImports.conflict.previewFailed":
    "これらの競合をプレビューできませんでした。もう一度お試しください。",
  "pendingImports.conflict.applyFailed":
    "競合の解決を開始できませんでした。プレビューを更新して再試行してください。",
  "pendingImports.conflict.progress":
    "{{total}} 件中 {{settled}} 件の競合を解決しました。{{failed}} 件が失敗しました。",
  "pendingImports.conflict.completed":
    "解決が完了しました：{{total}} 件中 {{settled}} 件を解決、{{failed}} 件が失敗。",
  "pendingImports.conflict.progressUnavailable":
    "進行状況は一時的に利用できません。バックグラウンドタスクは継続できます。アクティビティを確認してください。",
  "pendingImports.conflict.operation": "操作 {{id}} を表示",
  "pendingImports.conflict.selectPage": "このページの競合を選択",
  "pendingImports.conflict.selected": "{{count}} 件を選択中",
  "pendingImports.conflict.selectedConflicts":
    "{{count}} 件がフォルダーの競合です",
  "pendingImports.conflict.resolveSelected": "選択項目を解決",
  "move.operationType.FOLDER_CONSOLIDATION": "フォルダーの統合",
  "move.operationType.FOLDER_KEEP_ONE": "フォルダーを1つ保持",
  "settings.copyVerificationTitle": "コピーの検証",
  "settings.copyVerificationScope":
    "ダウンロードクライアントからのインポートと、ライブラリおよびルートの移動に適用されます。デフォルトはクイックです。",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "メディアを検証できないため、ライブラリの既存ファイルを置き換えることはできません。",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "このプレイリストまたは付随ファイルは他のファイルに依存する可能性があるため、確認が必要です。",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "メディアを読み取れませんでした。ソースへのアクセスを確認して再試行してください。",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "メディアの構造が不正です。インポートする前にソースファイルを確認してください。",
  "error.reason.MEDIA_PROBE_ENCRYPTED":
    "メディアは暗号化されているため、検証できませんでした。",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED":
    "ファイルがコンテナの宣言より短く、一部が欠けています。インポートはレビュー待ちになります。",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED_DETAIL":
    "コンテナ（{{structure}}）は {{declaredEnd}} を宣言していますが、ファイルは {{fileLength}} しかなく、{{missingBytes}} が欠けています。インポートはレビュー待ちになります。",
  "media.extentStructure.matroskaSegment": "Matroska セグメント",
  "media.extentStructure.matroskaSeekEntry": "Matroska シークエントリ",
  "media.extentStructure.mp4TopLevelBox": "MP4 トップレベルボックス",
  "media.extentStructure.mp4SampleTable": "MP4 サンプルテーブル",
  "media.extentStructure.riffSize": "RIFF ヘッダーのサイズ",
  "media.extentStructure.aviMovi": "AVI movi リスト",
  "media.extentStructure.aviIndex": "AVI インデックス",
  "media.extentStructure.unknown": "不明な構造",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "このファイルはタイトルの不良ファイルとしてマークされているため、インポートされませんでした。",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "タイトルの不良ファイルを確認できなかったため、インポートはレビュー待ちになります。",
  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "システム時計が5分以上ずれているため、Scryerはメタデータゲートウェイに接続できません。システム時計を同期してScryerを再起動してください。",
  "initialAuth.title": "Scryer へのアクセスを設定",
  "initialAuth.description":
    "続行する前に、このインスタンスでサインインを必須にするかどうかを選択してください。",
  "initialAuth.choose": "Scryer へのアクセス方法を選択してください",
  "initialAuth.passwordMode": "管理者パスワードを必須にする",
  "initialAuth.noAuthMode": "認証なしで続行",
  "initialAuth.environment":
    "起動環境によって、利用できる認証モードが制限されています。",
  "initialAuth.admin":
    "admin のパスワードを設定してください。{{minLength}} 文字以上を使用してください。",
  "initialAuth.password": "新しいパスワード",
  "initialAuth.confirm": "パスワードの確認",
  "initialAuth.mismatch": "パスワードが一致しません。",
  "initialAuth.acknowledge":
    "この認証なしのインスタンスにアクセスできる人は誰でも管理者として操作できることを理解しています。既存のネットワーク制限は引き続き適用されます。",
  "initialAuth.networkHeading": "誰が Scryer にアクセスできますか？",
  "initialAuth.networkLocal": "このコンピューターのみ",
  "initialAuth.networkLocalBody": "localhost でアクセスできます。",
  "initialAuth.networkOther": "他のコンピューターから Scryer に接続可能",
  "initialAuth.networkOtherBody":
    "ネットワーク上の他のデバイスから Scryer にアクセスできます。再起動後に有効になります。",
  "initialAuth.networkContainer":
    "ネットワークアクセスは、コンテナーが公開するポートによって決まります。",
  "initialAuth.networkEnvironment":
    "このインストールでは SCRYER_BIND によって Scryer のアドレスが固定されています。",
  "initialAuth.noAuthNetworkWarning":
    "認証がない場合、ネットワーク上で Scryer にアクセスできる人は誰でも完全な管理者権限を得ます。また、他のコンピューターからの認証なしのアクセスは非推奨です。他のコンピューターから Scryer を使用する場合は、代わりに「管理者パスワードを必須にする」を選択してください。",
  "initialAuth.restartTitle": "Scryer を再起動",
  "initialAuth.restartBody":
    "設定を保存しました。再起動後、他のコンピューターから Scryer にアクセスできるようになります。",
  "initialAuth.restartNow": "今すぐ再起動",
  "initialAuth.restartLater": "後で再起動",
  "initialAuth.restarting": "Scryer を再起動しています…",
  "initialAuth.restartUnreachable":
    "Scryer が 45 秒間応答していません。サーバーの出力を確認してから、このページを再読み込みしてください。",
  "initialAuth.code": "セットアップコード",
  "initialAuth.codeHelp":
    "ワンタイムコードはサーバーコンソール、またはコンテナー／サービスの出力に表示されます。デスクトップ版では、Scryer のデータフォルダー内の logs/console.log を開いてください。Scryer を再起動するとコードが変わります。",
  "initialAuth.continue": "パスワードを保存して続行",
  "initialAuth.continueWithout": "認証なしを確認して続行",
  "initialAuth.saving": "保存中…",
  "initialAuth.loadFailed":
    "認証設定の状態を読み込めませんでした。再試行して続行してください。",
  "initialAuth.retry": "再試行",
  "initialAuth.saveFailed": "認証設定を保存できませんでした。",
  "initialAuth.required": "続行する前に認証の設定を完了してください。",
  "initialAuth.alreadyCompleted":
    "認証の設定はすでに完了しています。再読み込みして続行してください。",
  "initialAuth.replaceRequired":
    "一時的な管理者パスワードでサインインし、パスワードを変更してください。",
  "initialAuth.invalidCode":
    "サーバーコンソール、またはデスクトップ版では Scryer のデータフォルダー内の logs/console.log にあるセットアップコードを入力してください。",
  "initialAuth.rateLimited":
    "誤ったセットアップコードが多すぎます。1 分待ってから再試行してください。",
  "initialAuth.modeConflict":
    "この選択は起動環境または指定されたパスワードと競合しています。",
  "initialAuth.acknowledgeRequired":
    "認証なしで続行することを確認してください。",
  "initialAuth.sessionExpired":
    "この一時セッションは期限切れです。続行するには再度サインインしてください。",
  "initialAuth.replacementTitle": "新しいパスワードを設定",
  "initialAuth.replacementDescription":
    "一時的な管理者パスワードでサインインしました。自分だけが知っている別のパスワードに変更してください。",
  "initialAuth.showPasswords": "パスワードを表示",
  "initialAuth.signOut": "サインアウト",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED":
    "外部アカウントをリンクできませんでした。",
  "error.reason.CATALOG_TAG_INVALID": "タイトルタグが無効です。",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "127.0.0.1 や 192.168.1.20 のような IP アドレスを、ポートなしで入力してください。",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "このインストールでは SCRYER_BIND が Scryer のアドレスを設定しているため、ここでは変更できません。",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "アドレスとデフォルトの両方ではなく、どちらか一方を選択してください。",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer はすでにこのネットワーク設定を使用しているため、再起動は不要です。",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "ここでは Scryer を自動的に再起動できません。起動したときと同じ方法で再起動してください。",
  "error.reason.SETTINGS_DISCOVERY_COUNTRY_INVALID":
    "2文字の国コードで国を選択してください。",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "遅延プロファイルのカタログが無効です。",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "信頼済みプロキシのポリシーが無効です。",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID":
    "シードプロファイルが無効です。",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_DELETE_UNSUPPORTED":
    "このダウンロードクライアントはダウンロードのファイルを削除できません。",
  "error.reason.DOWNLOAD_SUBMIT_PAYLOAD_TOO_LARGE_FOR_CLIENT":
    "このダウンロードクライアントはこのリリースを受け取れません。必要なリクエストが、Scryer がこのクライアントに送信できるサイズを超えています。",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_IN_USE":
    "インポートがまだこのダウンロードのファイルを使用しています。ファイルを残して削除するか、後でもう一度お試しください。",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_MAY_BE_LIBRARY_FILES":
    "このダウンロードのファイルはライブラリのファイルであるか、その可能性があるため、一緒に削除できません。",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "プラグイン記述子はこの SDK と互換性がありません。",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "プラグイン記述子が無効なホスト権限を要求しています。",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "WebSocket 接続では API キーはサポートされていません。",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "認証なしの WebSocket アクセスには Scryer Web クライアントの証明が必要です。",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "許可されたホスト名が無効です。スキーム、ポート、パスを含めずに、最大 64 件のホスト名を入力してください。",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "このリストには現在のページが使用しているホスト名が含まれていないため、保存するとこのページから締め出されます。先にその名前を追加してください。",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "信頼済みプロキシからの転送アドレスのみを信頼する前に、信頼済みプロキシを追加してください。",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "許可されたホスト名のリストにないホスト名経由で Scryer にアクセスされました。",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "アーティファクトの URL がプライベートまたはその他の禁止された宛先に解決されます。",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE":
    "アーティファクトのホストを解決できませんでした。",
  "error.reason.INDEXER_CATEGORY_MISMATCH":
    "インデクサーのカテゴリがリリースの対象と一致しません。",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING":
    "シーン字幕はまだ準備中です",
  "importHistory.skipReason.ALREADY_IMPORTED": "インポート済み",
  "importHistory.skipReason.DUPLICATE_FILE": "重複ファイル",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED":
    "ダウンロード後ルールによってブロックされました",
  "importHistory.skipReason.POLICY_MISMATCH":
    "インポートポリシーに一致しません",
  "importHistory.skipReason.UNRESOLVED_IDENTITY":
    "タイトルを特定できませんでした",
  "importHistory.skipReason.UNPARSEABLE_EPISODE":
    "エピソードを特定できませんでした",
  "importHistory.skipReason.NO_VIDEO_FILES": "動画ファイルが見つかりません",
  "importHistory.skipReason.UNWANTED_EXECUTABLES":
    "ダウンロードに不要な実行ファイルが含まれています",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS":
    "ダウンロードはまだ進行中です",
  "importHistory.skipReason.SOURCE_CHANGED": "確認後にソースが変更されました",
  "importHistory.skipReason.SOURCE_UNAVAILABLE":
    "ソースは一時的に利用できません",
  "importHistory.skipReason.DISK_FULL": "ディスク容量が不足しています",
  "importHistory.skipReason.PERMISSION_DENIED": "権限がありません",
  "importHistory.skipReason.PASSWORD_REQUIRED":
    "アーカイブのパスワードが必要です",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "アーカイブ展開プラグインが必要です",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "アーカイブの展開がタイムアウトしました",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "再試行するまでアーカイブの展開はブロックされます",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT":
    "タイトルフォルダーの確認が必要です",
  "importHistory.sourceFault.IMPORT_SOURCE_MISSING":
    "完了したダウンロードが所定の場所にありません。",
  "importHistory.sourceFault.IMPORT_SOURCE_ACCESS_DENIED":
    "完了したダウンロードへのアクセスが拒否されました。",
  "importHistory.sourceFault.IMPORT_SOURCE_SHARE_NOT_CONNECTED":
    "完了したダウンロードがあるネットワーク共有は接続されていません。",
  "importHistory.sourceFault.IMPORT_SOURCE_HOST_UNREACHABLE":
    "完了したダウンロードがあるサーバーに到達できません。",
  "importHistory.sourceFault.IMPORT_SOURCE_CONNECTION_REFUSED":
    "完了したダウンロードがあるサーバーが接続を拒否しました。",
  "importHistory.sourceFault.IMPORT_SOURCE_TIMED_OUT":
    "完了したダウンロードの読み取りがタイムアウトしました。",
  "importHistory.sourceFault.IMPORT_SOURCE_CONNECTION_LOST":
    "完了したダウンロードの読み取り中にサーバーとの接続が失われました。",
  "importHistory.sourceFault.IMPORT_SOURCE_SIGN_IN_REFUSED":
    "サーバーがネットワーク共有へのサインインを拒否しました。",
  "importHistory.sourceFault.IMPORT_SOURCE_SHARE_NOT_FOUND":
    "サーバーにその名前のネットワーク共有はありません。",
  "importHistory.sourceFault.IMPORT_SOURCE_FOLDER_SHARED":
    "完了したダウンロードは他のダウンロードと共有されている可能性のあるフォルダーにあり、ダウンロードクライアントはどのファイルがこのダウンロードのものかを示せません。",
  "importHistory.sourceFault.IMPORT_SOURCE_FILES_NOT_REPORTED":
    "ダウンロードクライアントは、このダウンロードに属するファイルをまだ報告していません。",
  "importHistory.sourceFault.IMPORT_SOURCE_UNREADABLE":
    "完了したダウンロードを読み取れませんでした。",
  "error.reason.LIST_SOURCE_RATE_LIMITED":
    "リストプロバイダーからリクエストを減らすよう求められました。",
  "error.reason.LIST_SOURCE_UNAVAILABLE":
    "リストプロバイダーに接続できませんでした。",
  "error.reason.LIST_SOURCE_FAILED":
    "プロバイダーが読み取り可能なリストを返しませんでした。",
  "error.fallback.accountSecurityVerificationFailed":
    "アカウントのセキュリティ確認に失敗しました。",
  "error.fallback.connectedAppCouldNotBeRevoked":
    "接続済みアプリを取り消せませんでした。",
  "error.fallback.connectedAppsCouldNotBeLoaded":
    "接続済みアプリを読み込めませんでした。",
  "error.fallback.connectionFailed": "接続に失敗しました",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "接続は成功しましたが、Prowlarr の検出を開始できませんでした",
  "error.fallback.connectionTestFailed": "接続テストに失敗しました",
  "error.fallback.embyConnectTestFailed": "Emby Connect のテストに失敗しました",
  "error.fallback.failedToCompleteSetup": "セットアップを完了できませんでした",
  "error.fallback.failedToCreateLibrary": "ライブラリを作成できませんでした",
  "error.fallback.failedToFinalizeImport": "インポートを完了できませんでした",
  "error.fallback.failedToLoadImportActivity":
    "インポートのアクティビティを読み込めませんでした。",
  "error.fallback.failedToLoadImportProgress":
    "インポートの進行状況を読み込めませんでした",
  "error.fallback.failedToLoadPreview": "プレビューを読み込めませんでした",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "Prowlarr の検出状況を読み込めませんでした",
  "error.fallback.failedToLoadQueue": "キューを読み込めませんでした。",
  "error.fallback.failedToLoadWarmupProgress":
    "ウォームアップの進行状況を読み込めませんでした",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "Prowlarr の検出を再開できませんでした",
  "error.fallback.failedToSave": "保存できませんでした",
  "error.fallback.failedToUpdateFacetVisibility":
    "表示するメディアタイプを更新できませんでした。",
  "error.fallback.failedToUpdateDiscoveryShowAdult":
    "成人向けタイトルの表示設定を更新できませんでした。",
  "error.fallback.failedToUpdateSponsorPreference":
    "スポンサー設定を更新できませんでした。",
  "error.fallback.importFailed": "インポートに失敗しました",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "作成されたかどうかが不明です。再試行する前に OAuth アプリケーションを再読み込みしてください。",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "この OAuth リクエストのクライアントまたはリダイレクト URI が無効です。",
  "error.fallback.unableToAuthorizeThisIntegration":
    "この連携を承認できません。",
  "error.fallback.unableToCancelImport": "インポートをキャンセルできません。",
  "error.fallback.unableToCreateAPIKey": "API キーを作成できません。",
  "error.fallback.unableToDeleteOAuthApplication":
    "OAuth アプリケーションを削除できません。",
  "error.fallback.unableToLoadAPIKeys": "API キーを読み込めません。",
  "error.fallback.unableToLoadOAuthApplications":
    "OAuth アプリケーションを読み込めません。",
  "error.fallback.unableToRevokeAPIKey": "API キーを取り消せません。",
  "error.fallback.unableToSaveOAuthApplication":
    "OAuth アプリケーションを保存できません。",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "別の検索が実行中です。この検索を開始する前に、完了を待つかキャンセルしてください。",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "ダウンロードアーティファクトのリダイレクト回数の上限に達しました。",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "ダウンロードアーティファクトがリダイレクトの上限を超えました。",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "ダウンロードアーティファクトのリダイレクトがループしました。",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "ダウンロードアーティファクトのリダイレクトには HTTP(S) または magnet URL を使用する必要があります。",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "アーティファクトのダウンロードはサポートされていません：インデクサーのアーティファクトリゾルバーが接続されていません。",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "自動検索にはタイトルが必要です。",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "自動検索にはタイトルが必要で、ウォンテッド項目を選択できません。",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "帯域幅の制限は 0 以上である必要があります。",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "正規のダウンロード送信にはダウンロード ID が必要です。",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED": "クライアント ID は必須です。",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "このダウンロードクライアントの種類では接続テストはサポートされていません。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "ダウンロードアーティファクトのリダイレクト先が無効でした。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "ダウンロードアーティファクトのリダイレクトにリダイレクト先がありませんでした。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "リリースに取得するダウンロードアーティファクトがありません。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "ダウンロード URL は解決されましたが、結果は NZB、magnet URI、torrent ファイルのいずれでもありませんでした。",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "ダウンロードアーティファクトの URL が無効です。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "ダウンロードクライアントに有効なベース URL がありません。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "ダウンロードクライアントの設定 JSON が無効です。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "ダウンロードクライアントの設定が見つかりませんでした。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd には API キー、またはユーザー名とパスワードが必要です。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED":
    "ダウンロードクライアントは無効になっています。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "設定からベース URL を計算できません。ホストは必須です。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "ダウンロードクライアントの項目が見つかりませんでした。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND":
    "ダウンロードクライアントが見つかりませんでした。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "この種類のダウンロードクライアントは設定されていません。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "この種類のダウンロードクライアントはサポートされていません。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "ダウンロードクライアントが存在しないか、無効になっています。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "ダウンロードクライアントの設定フィールドを少なくとも 1 つ指定する必要があります。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "URL に認証情報を埋め込むことはできません。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "URL にはホストを含める必要があります。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "URL が無効です。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "URL には http または https を使用する必要があります。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "HTTP ダウンローダーにはダウンロードディレクトリの絶対パスが必要です。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "ダウンロードディレクトリがディレクトリではありません。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "ダウンロードディレクトリに書き込めません。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "HTTP ダウンローダーにはダウンロードディレクトリが必要です。",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "ダウンロードディレクトリにアクセスできません。",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE":
    "ダウンロードを一時停止できません。",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE":
    "ダウンロードを再開できません。",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "プロキシ経由のダウンロード URL が、割り当てられたインデクサーのオリジンと一致しません。",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "割り当てられたダウンロードクライアントのプロキシは無効になっています。",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND":
    "ダウンロードプロキシが見つかりませんでした。",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "選択したダウンロードクライアントは対象外になりました。ルーティングを更新して再試行してください。",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "ダウンロード元は NZB の URL である必要があります。",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "ダウンロードをキューに追加するにはソースのヒントが必要です。",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "ダウンロードの送信が見つかりませんでした。",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID":
    "エピソードの値が無効です。",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "ダウンロードアーティファクトのリダイレクトには HTTP(S) URL を使用する必要があります。",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "このダウンロードはすでに HTTP ダウンローダーに送信されています。",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND":
    "HTTP ダウンロードが見つかりませんでした。",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "HTTP ダウンローダーのキューに書き込めません。",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "HTTP ダウンローダーのキューを確認できません。",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "HTTP ダウンローダーの設定が許容範囲外です。",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "サポートされていない ID 検索のメディアタイプです。",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "インデクサーのアーティファクトソースが必要です。",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "インデクサーのベース URL が無効です。",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "インデクサーの機能を更新するにはベース URL が必要です。",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "インデクサーの caps 更新に割り当てられたプロキシが渡されなかったため、直接送信を拒否しました。",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "インデクサーの設定が無効です。",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND":
    "インデクサーの設定が見つかりませんでした。",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "インデクサーのエラーカーソルが無効です。",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "インデクサーのマッピングが変更されました。ルーティングを更新して再試行してください。",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND":
    "インデクサーが見つかりませんでした。",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "このインデクサープロバイダーはサポートされていません。",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "このインデクサーのプロキシは無効になっています。",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND":
    "インデクサーのプロキシが見つかりませんでした。",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "インデクサーが別の項目を解決したため、送信を拒否しました。",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "インデクサーが別のページを解決したため、送信を拒否しました。",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "インデクサーのルーティングを利用できません。",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "検証中にインデクサーの設定が変更されました。再読み込みしてから再試行してください。",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "インデクサーの設定フィールドを少なくとも 1 つ指定する必要があります。",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "magnet にはトレントプロトコルが必要です。",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "ライフサイクル検索のディスパッチには、受理されたレシートインテントが必要です。",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "ライフサイクル検索のディスパッチには、事前に割り当てられたジョブ実行 ID が必要です。",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "一致したタイトルが見つかりませんでした。",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "該当するエピソードは一時停止中か、すでにダウンロード中です。一時停止中の取得を再開するか、ダウンロードの完了を待ってください。",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "ルーティングで許可された、有効かつ互換性のあるダウンロードクライアントがありません。",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "NZBGet のジョブ ID が無効です。",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "NZBGet の KeepHistory 設定が 0 のため、Scryer がインポートする前に完了したダウンロードが削除されます。NZBGet で KeepHistory を 1 以上に設定してください。",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet はこのリクエストシグネチャをサポートしていません。",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "NZBGet のキュー ID が無効です。",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "この NZBGet のバージョンは古すぎます。Scryer には NZBGet 12.0 以降が必要です。",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "解決された NZB アーティファクトがサイズ上限を超えています。",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "NZB ダウンロードのペイロードはサポートされていない形式で圧縮されています。ステージングできるのは、非圧縮、gzip、zlib、zstd の NZB のみです。",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "圧縮された NZB ペイロードを展開できませんでした。",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "NZB ダウンロードのペイロードが XML ではないようです。",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "NZB ダウンロードのペイロードのルート要素は <nzb> である必要があります。",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED":
    "NZB XML テキストのデコードに失敗しました。",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "NZB ダウンロードのペイロードのルート要素の外に内容があります。",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "NZB ダウンロードのペイロードが有効な XML ではありません：予期しないファイルの終わりです。",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "出力名が単純なファイル名ではありません。",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "ジョブ ID と新しいパスワードが必要です。",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "このリリースが対象とするコンテンツの取得は一時停止中です。検索する前に再開してください。",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "この検索の待機中に取得が一時停止されました。検索する前に再開してください。",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr が設定された認証情報を拒否しました。",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID":
    "Prowlarr の設定が無効です。",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Prowlarr の親設定は管理専用です。同期された子インデクサーを通じて検索してください。",
  "httpRelease.refusal.detailsUnavailable":
    "このリリースの詳細は利用できなくなりました。もう一度検索して取得してください。",
  "httpRelease.refusal.live":
    "このリリースはライブ配信のため、ダウンロードできません。",
  "httpRelease.refusal.upcoming": "このリリースはまだ公開されていません。",
  "httpRelease.refusal.removed": "このリリースは提供元によって削除されました。",
  "httpRelease.refusal.unsupportedTransport":
    "このリリースは HTTP ダウンローダーが取得できる形式で提供されていません。",
  "httpRelease.refusal.separateTracks":
    "このリリースは音声と映像が別々のトラックでのみ提供されており、結合できません。",
  "httpRelease.refusal.noMediaResource":
    "このリリースにはダウンロードできるメディアファイルがありません。",
  "httpRelease.refusal.noSubtitleResource":
    "このリリースには希望する言語の字幕が提供されていません。",
  "httpRelease.refusal.noAudioResource":
    "必要な音声言語を満たすメディアリソースがありません。",
  "httpRelease.refusal.unsupportedAuth":
    "このリソースにはプロバイダーへのサインインが必要ですが、HTTP ダウンローダーでは対応できません。",
  "httpRelease.refusal.unknownContainer":
    "ダウンロードしたデータを、サポートされている動画コンテナーとして識別できませんでした。途中までのファイルは保持されています。",
  "httpRelease.refusal.destinationExists":
    "保存先がすでに存在します。既存のファイルには手を加えていません。",
  "httpRelease.refusal.publicationFailed":
    "このファイルシステムでは、ダウンロードを安全に確定できませんでした。途中までのファイルは保持されています。",
  "httpRelease.refusal.recoveryUnverified":
    "既存の出力がこのダウンロードと一致するか確認できませんでした。調査用に保持されています。",
  "palette.title": "カラーパレット",
  "palette.description": "すべてのデバイスで使うアカウントの外観を選択します。",
  "palette.scryerDefault": "Scryer デフォルト",
  "palette.slate": "スレート",
  "palette.ocean": "オーシャン",
  "palette.forest": "フォレスト",
  "palette.plum": "プラム",
  "palette.ember": "エンバー",
  "palette.graphite": "グラファイト",
  "palette.papyrus": "パピルス",
  "palette.terminal": "ターミナル",
  "palette.arctic": "アークティック",
  "palette.highContrast": "ハイコントラスト",
  "palette.dune": "砂丘",
  "palette.sequoia": "セコイア",
  "palette.dusk": "夕暮れ",
  "palette.lagoon": "ラグーン",
  "palette.psychosis": "サイコシス",
  "palette.neon": "ネオン",
  "palette.reactor": "リアクター",
  "palette.acid": "アシッド",
  "palette.synthwave": "シンセウェイブ",
  "palette.style": "スタイル",
  "palette.styleStandard": "標準",
  "palette.styleSquare": "スクエア",
  "palette.styleGlass": "ガラス",
  "palette.choose": "カラーパレットを選択",
  "palette.saveFailed": "外観を保存できませんでした。以前の選択に戻しました。",
  "titleDelete.refusal.selection": "重複しないタイトルを選択してください。",
  "titleDelete.refusal.busy": "削除はすでに実行中です。",
  "titleDelete.refusal.preview": "削除プレビューを更新して確認してください。",
  "titleDelete.refusal.confirmation":
    "削除を確認するには DELETE と入力してください。",
  "titleDelete.refusal.boundary":
    "タイトルフォルダーはライブラリのルート内にある必要があり、ルート自体は指定できません。",
  "titleDelete.refusal.ownership":
    "フォルダーの所有関係を確認できませんでした。ファイルは保持されました。",
  "titleDelete.refusal.layout":
    "このフォルダーまたは内容を単一のタイトルとして安全に削除できません。",
  "titleDelete.refusal.unavailable":
    "ライブラリのルートにアクセスできません。アクセスを復旧して再度プレビューしてください。",
  "titleDelete.refusal.outsideRoots":
    "ファイルパスが設定済みのどのライブラリルートにも含まれていません。ライブラリルートまたはタイトルフォルダーを修正して、再度プレビューしてください。",
  "queue.attention.downloadPasswordRetry":
    "ダウンロードのパスワード再試行が照合待ちです。クライアントにジョブが残っていない場合は、このダウンロードを削除してください。",
  "queue.attention.importWaitsForOther":
    "同じクライアントジョブの別のインポートがまだ終わっていません。終わりしだい、このインポートは自動的に始まります。",
  "titleDelete.refusal.recycle":
    "タイトルは削除されましたが、一部のごみ箱項目を完全に削除できませんでした。",
  "titleDelete.refusal.retry":
    "カタログのクリーンアップに失敗しました。新しいプレビューを取得してから再試行してください。",
  "titleDelete.refusal.recycleBinChanged":
    "ごみ箱がオンまたはオフに切り替えられました。もう一度プレビューして確認してください。",
  "titleDelete.refusal.recycleBinDisabled":
    "ごみ箱がオフのため、何も削除されませんでした。もう一度プレビューしてください。",
  "settings.downloadClientHttpDownloadDir": "ダウンロードフォルダー",
  "settings.downloadClientHttpDownloadDirHelp":
    "完了したファイルと途中のファイルを書き込む場所（Scryer から見たパス）。このダウンローダーのキューは中の .scryer-http フォルダーに保存されます。",
  "settings.downloadClientHttpMaxConcurrentDownloads": "同時ダウンロード数",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "同時にダウンロードするリリース数（1〜8）。",
  "settings.downloadClientHttpMaxConnectionsPerHost": "ホストごとの接続数",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "同じサーバーから同時に取得できるダウンロード数（1〜8）。",
  "settings.downloadClientHttpBandwidthLimit": "帯域制限（KiB/s）",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "このマシンへのダウンロードを制限し、このクライアントのすべてのダウンロードで共有されます。空欄または 0 で無制限。",
  "settings.downloadClientTorboxApiKey": "API トークン",
  "settings.downloadClientInfinidyskApiKeyHelp":
    "InfiniDysk の「設定 → ダウンロードクライアント」からホスト、ポート、API キーをコピーしてください。Scryer からは、InfiniDysk の完了フォルダーとマウントが同じパスで、またはパスマッピング経由で見える必要があります。InfiniDysk からジョブを削除しても、マウント上のファイルは削除されません。",
  "settings.downloadClientTorboxApiKeyHelp":
    "TorBox アカウントの API トークンです。",
  "settings.downloadClientTorboxCachedOnly": "キャッシュ済みのみ",
  "settings.downloadClientTorboxCachedOnlyHelp":
    "TorBox にまだキャッシュされていないダウンロードを拒否します。",
  "httpRelease.refusal.filePathInvalid":
    "このダウンロードのファイルに、ダウンロードフォルダー内に保存できないパスがあります。",
  "httpRelease.refusal.tooManyFiles":
    "このダウンロードのファイル数が、1 つのダウンロードで扱える上限を超えています。",
  "httpRelease.refusal.linkKeyInvalid":
    "このダウンロードのファイルに、使用できるリンク参照がありません。",
  "httpRelease.refusal.linkSourceUnavailable":
    "このダウンロードのファイルには、このダウンローダーが取得できないリンクが必要です。",
  "httpRelease.refusal.linkRefused":
    "サーバーがファイルのダウンロードリンクを拒否し続けました。",
  "httpRelease.refusal.linkUnavailable":
    "ファイルのダウンロードリンクが利用可能になりませんでした。",
  "httpRelease.refusal.diskFull":
    "ファイルのダウンロード中にディスクの空き容量がなくなりました。",
  "error.reason.TORBOX_TOKEN_REJECTED":
    "TorBox が API トークンを拒否しました。",
  "error.reason.TORBOX_PLAN_RESTRICTED":
    "TorBox のプランにはこの機能が含まれていません。",
  "error.reason.TORBOX_ACTIVE_LIMIT":
    "TorBox アカウントがアクティブなダウンロード数の上限に達しました。",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "TorBox アカウントは待機期間中のため、まだ新しいダウンロードを受け付けません。",
  "error.reason.TORBOX_MONTHLY_LIMIT":
    "TorBox アカウントが月間ダウンロード上限に達しました。",
  "error.reason.TORBOX_HOURLY_LIMIT":
    "TorBox の新規ダウンロードの 1 時間あたりの上限に達しました。",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "このダウンロードは TorBox のプランで許可されたサイズを超えています。",
  "error.reason.TORBOX_NOT_CACHED":
    "TorBox にこのダウンロードのキャッシュがなく、このクライアントはキャッシュ済みのダウンロードのみ受け付けます。",
  "error.reason.TORBOX_INVALID_TORRENT":
    "TorBox が torrent を読み取れませんでした。",
  "error.reason.TORBOX_INVALID_NZB": "NZB を読み取れませんでした。",
  "error.reason.TORBOX_DUPLICATE_ITEM":
    "このダウンロードはすでに TorBox アカウントにあります。",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "TorBox にこの項目はありません。",
  "error.reason.TORBOX_LINK_OFFLINE":
    "TorBox のダウンロードリンクがオフラインです。",
  "error.reason.TORBOX_RATE_LIMITED":
    "TorBox がリクエストの受け付け頻度を制限しています。",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox を利用できません。",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox がこのダウンロードのファイルを感染ありと判定しました。",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox はこのダウンロードのファイルを zip アーカイブとしてのみ提供しています。",
  "error.reason.TORBOX_NO_VIDEO_FILE":
    "この TorBox ダウンロードには動画ファイルがありません。",
  "error.reason.TORBOX_REMOTE_FAILED":
    "TorBox はこのダウンロードが失敗したと報告しています。",
  "error.reason.TORBOX_ITEM_MISSING":
    "TorBox にこのダウンロードはもうありません。",
  "error.reason.DOWNLOAD_FAILURE_STALLED":
    "この torrent は停滞しています。設定された時間、ダウンロードが進みませんでした。",
  "error.reason.DOWNLOAD_FAILURE_STALLED_ENTRY_KEPT":
    "この torrent はダウンロードが止まり、完了しませんでした。シードプロファイルが削除しない設定であるか、クライアントがプライベートと報告しているため、途中までのデータとともにダウンロードクライアントに残ります。不要になった場合は、クライアントで手動で削除してください。",
  "error.reason.TORBOX_STALLED": "このダウンロードは TorBox で停滞しています。",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "この TorBox ダウンロードのファイル名は、このシステムに保存できません。",
  "error.reason.TORBOX_SOURCE_MISSING":
    "このリリースには、TorBox に送れる magnet リンク、torrent ファイル、NZB がありません。",
  "error.reason.TORBOX_ACTION_UNSUPPORTED":
    "TorBox はこのダウンロードに対するこの操作に対応していません。",
  "error.reason.TORBOX_JOB_NOT_FOUND":
    "この TorBox クライアントにそのダウンロードはありません。",
  "error.reason.TORBOX_TOKEN_REQUIRED":
    "TorBox クライアントに API トークンがありません。",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "TorBox アカウントの項目数が、Scryer が新しいダウンロードの確認で読み込む上限を超えています。TorBox で項目をいくつか削除してください。",
  "settings.publicUrlTitle": "公開 URL",
  "settings.publicUrlHelp":
    "ユーザーやサービスが Scryer にアクセスするアドレスです（例: https://scryer.example.com）。アカウント連携と OAuth には変更がすぐに反映され、パスキーには Scryer の再起動後に反映されます。",
  "settings.publicUrlLabel": "公開 URL",
  "settings.publicUrlEnvironmentLocked":
    "SCRYER_PUBLIC_URL で設定されています。変更するには環境変数を編集してください。",
  "settings.publicUrlInvalid":
    "設定された公開 URL は無効なため使用されません: {{error}}",
  "settings.publicUrlError.invalid_url":
    "https://scryer.example.com のような、http または https の絶対 URL を入力してください。",
  "settings.publicUrlError.wildcard_host":
    "公開 URL には、ワイルドカードではなく単一のホストを指定してください。",
  "settings.publicUrlError.credentials":
    "公開 URL にユーザー名やパスワードを含めることはできません。",
  "settings.publicUrlError.query_or_fragment":
    "公開 URL にクエリ文字列やフラグメントを含めることはできません。",
  "settings.publicUrlError.path_not_allowed":
    "Scryer はルートで提供されているため、公開 URL にパスを含めることはできません。",
  "settings.publicUrlError.path_mismatch":
    "公開 URL のパスは空にするか、Scryer のベースパスと一致させてください。",
  "settings.publicUrlError.environment_locked":
    "公開 URL は SCRYER_PUBLIC_URL で設定されているため、ここでは変更できません。",
  "settings.publicUrlError.save_and_reset":
    "公開 URL の保存とクリアを同時に行うことはできません。",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "この変更により、登録済みのパスキーが使えなくなります。保存するには確認してください。",
  "settings.publicUrlPasskeyRestart":
    "パスキーへの公開 URL の変更は Scryer の再起動後に反映されます。",
  "settings.publicUrlClear": "公開 URL を消去",
  "settings.publicUrlSaved": "公開 URL を保存しました。",
  "settings.publicUrlLoadError": "公開 URL を読み込めませんでした。",
  "settings.publicUrlSaveError": "公開 URL を保存できませんでした。",
  "settings.publicUrlEffectiveValues": "有効な値",
  "settings.publicUrlColumnSetting": "設定",
  "settings.publicUrlColumnValue": "値",
  "settings.publicUrlColumnSource": "ソース",
  "settings.publicUrlEffective": "公開 URL",
  "settings.publicUrlBasePath": "ベースパス",
  "settings.publicUrlBindAddress": "バインドアドレス",
  "settings.publicUrlBindPending": "再起動後の待ち受けアドレス",
  "settings.networkGroupTitle": "ネットワーク",
  "settings.networkTitle": "Scryer にアクセスできる範囲",
  "settings.networkHelp":
    "Scryer を開けるのをこのコンピューターだけにするか、ネットワーク上のほかのコンピューターにも許可するかを選択します。変更は Scryer の再起動後に反映されます。",
  "settings.networkAdvanced": "詳細",
  "settings.networkCustom": "このコンピューターの特定のアドレス",
  "settings.networkCustomLabel": "IP アドレス",
  "settings.networkCustomHelp":
    "このコンピューターに割り当てられている IP アドレス（ネットワーク上のアドレスなど）を入力してください。ポートは現在のまま維持されます。",
  "settings.networkPinnedEnvironment":
    "Scryer の起動設定にある SCRYER_BIND がこの設定より優先されるため、これらのコントロールは無効になっています。cargo xtask serve で開始した開発用の実行では自動的に設定されます。起動設定でアドレスを変更して Scryer を再起動するか、上書きを削除してここで管理してください。",
  "settings.networkPinnedContainer":
    "ネットワークへのアクセスはコンテナーが公開するポートで決まるため、ここでは変更できません。",
  "settings.networkClear": "デフォルトを使用",
  "settings.networkSaved": "ネットワークアクセスを保存しました。",
  "settings.networkLoadError": "ネットワークアクセスを読み込めません。",
  "settings.networkSaveError": "ネットワークアクセスを保存できません。",
  "settings.networkPendingSource": "再起動後",
  "settings.networkRestartPending":
    "再起動後、Scryer は {{address}} で待ち受けます。",
  "settings.networkRestartNow": "今すぐ再起動",
  "settings.networkRestarting": "Scryer を再起動しています…",
  "settings.networkRestartUnreachable":
    "Scryer から 45 秒間応答がありません。アクセスできる範囲を変更した場合は、新しいアドレス（{{address}}）で開くか、サーバーの出力を確認してください。",
  "settings.networkRestartFailed": "Scryer を再起動できません。",
  "settings.networkFallbackTitle":
    "Scryer は設定されたアドレスではなく {{address}} で待ち受けています。",
  "settings.networkFallback.unbindable":
    "Scryer は {{address}} を使用できなかったため、このコンピューターからのみアクセスできる状態のままです。アドレスがこのコンピューターのものか確認してから、もう一度選択してください。",
  "settings.networkFallback.storedInvalid":
    "保存されたネットワークアドレスが無効なため、Scryer はデフォルトを使用しました。置き換えるにはもう一度選択してください。",
  "settings.networkFallback.storedUnreadable":
    "保存されたネットワークアドレスを読み取れなかったため、Scryer はデフォルトを使用しました。置き換えるにはもう一度選択してください。",
  "settings.publicUrlTrustedProxies": "信頼するプロキシ",
  "settings.publicUrlPasskeyRpId": "パスキーのリライングパーティ ID",
  "settings.publicUrlPasskeyRpOrigin": "パスキーのオリジン",
  "settings.publicUrlNotSet": "未設定",
  "settings.publicUrlSourceEnvironment": "環境変数",
  "settings.publicUrlSourceSettings": "保存済みの設定",
  "settings.publicUrlSourceDefault": "既定",
  "settings.publicUrlSourcePublicUrl": "公開 URL",
  "settings.publicUrlPasskeyWarningTitle": "既存のパスキーは使えなくなります",
  "settings.publicUrlPasskeyWarningChanged":
    "{{rpId}} 用のパスキーが登録されています。次回の再起動後、パスキーは {{nextRpId}} に移り、既存のパスキーではいずれもサインインできなくなります。",
  "settings.publicUrlPasskeyWarningDisabled":
    "{{rpId}} 用のパスキーが登録されています。この公開 URL ではパスキーを使用できません（https のドメイン名または localhost が必要です）。次回の再起動後にパスキーは無効になり、既存のパスキーではいずれもサインインできなくなります。",
  "settings.publicUrlPasskeyWarningCounts":
    "{{users}} 人のユーザーがパスキーを持っています。そのうち {{passkeyOnly}} 人は二要素目として認証アプリを持っていないため締め出されます。要素がリセットされるまでサインインできません。",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryer は登録済みのパスキーを数えられませんでした。一部のユーザーが締め出されるものと考えてください。",
  "settings.publicUrlPasskeyWarningRecovery":
    "アクセスを回復するには、まだサインインできる管理者が {{users}} を開き、締め出された各ユーザーに {{reset}} を使用します。または公開 URL を元に戻して Scryer を再起動するか、SCRYER_RECOVERY_ADMIN_PASSWORD を指定して Scryer を起動し、復旧用管理者としてサインインします。",
  "settings.publicUrlPasskeyWarningConfirm": "それでも保存",
  "settings.pluginSettings": "プラグインの設定",
  "settings.pluginSettingsLoadFailed":
    "プラグインの設定を読み込めませんでした。",
  "settings.pluginSettingsLoading": "プラグインの設定を読み込んでいます…",
  "settings.additionalArchivePasswords": "追加のパスワード",
  "settings.additionalArchivePasswordsHelp":
    "1 行に 1 つのパスワードを入力します。アーカイブにパスワードが必要な場合にのみ試行されます。",
  "settings.pluginSecretSaved":
    "値が保存されています。置き換える値を入力するか、消去してください。",
  "settings.showEnteredPasswords": "入力したパスワードを表示",
  "settings.hideEnteredPasswords": "入力したパスワードを隠す",
  "settings.pluginSettingsSaveFailed":
    "プラグインの設定を保存できませんでした。",
  "settings.regoValidationUnavailable":
    "検証を利用できません。接続を確認して、もう一度保存してください。",
  "settings.regoValidationFailed":
    "ルールの検証に失敗しました。エラーを表示します。",
  "settings.regoFileAvailability":
    "メディア情報を持つインポート済みファイルをスコアリングするときにのみ利用できます。リリース検索中は input.file が null になるため、フィールドを読む前に確認してください。",
  "settings.regoExtraAvailability":
    "インデクサーが提供する属性です。キーはインデクサーごとに異なるため、候補には表示されません。",
  "settings.regoSnippetLabel": "スニペット",
  "settings.regoHelper.blockScore":
    "標準のブロック用ペナルティ（-10000）を返します。ほかのスコア項目でこのペナルティが相殺されることもあります。",
  "settings.regoHelper.sizeGib": "バイト数をギビバイト（GiB）に変換します。",
  "settings.regoHelper.langMatches":
    "言語コードを、別のコードまたはサポートされている言語の別名と比較します。",
  "settings.regoHelper.normalizeSource":
    "ソースのラベルを正規化します（例: webdl を WEB-DL に）。",
  "settings.regoHelper.normalizeCodec":
    "コーデックのラベルを正規化します（例: x265 を H.265 に）。",
  "settings.regoHelper.lower": "文字列を小文字に変換します。",
  "settings.regoHelper.upper": "文字列を大文字に変換します。",
  "settings.regoHelper.count":
    "配列、セット、オブジェクトの要素数、または文字列の文字数を数えます。",
  "settings.regoHelper.objectGet":
    "オブジェクトのキーを読み取り、存在しない場合はデフォルト値を返します。リクエストルールとライフサイクルルールでは、名前付きの入力ファクトを使用してください。",
  "settings.regoHelper.startsWith":
    "文字列が指定したプレフィックスで始まるかどうかを返します。",
  "settings.regoSnippet.scoreEntry":
    "リリースの条件に一致したときに、名前付きのスコア調整を追加します。",
  "settings.regoSnippet.tagScore":
    "タイトルのタグに対するスコア調整を追加します。タグとスコアのプレースホルダーを置き換えてください。",
  "settings.regoSnippet.nullableField":
    "リリースグループの小文字の名前を比較する前に、リリースグループがあるか確認します。",
  "settings.regoSnippet.denyRequest":
    "成人向けコンテンツのファクトが true のときにリクエストを拒否します。",
  "settings.regoSnippet.manualRequest":
    "最近の承認数がしきい値に達したときに、手動での確認を必須にします。",
  "settings.regoHelper.daysSince":
    "RFC3339 タイムスタンプから評価時刻までの日数（整数）です。ライフサイクルルール専用です。",
  "settings.regoSnippet.unmonitorTagged":
    "タグが付いた対象のモニタリングを解除します。",
  "settings.regoSnippet.tagAfterDays":
    "追加されてから指定した日数を超えた対象にタグを付けます。",
  "settings.regoSnippet.setProfile":
    "サイズの大きいタイトルを指定した品質プロファイルに移します。",
  "settings.trustedProxiesTitle": "レート制限用の信頼済みプロキシ",
  "settings.trustedProxiesHelp":
    "レート制限のためにクライアントを識別するとき、X-Forwarded-For はこれらのプロキシアドレスからのものだけを信頼します。ログインのルール、ローカルアクセス、レート制限の除外は変わりません。変更はすぐに適用されます。",
  "settings.trustedProxiesAddresses":
    "IPv4、IPv6、または CIDR アドレス（1 行に 1 つ、またはカンマ区切り）",
  "settings.trustedProxiesEmptyHelp":
    "空のリストを保存すると、どのプロキシも信頼しません。保存した設定は SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS より優先されます。",
  "settings.trustedProxiesSavedSource": "ソース: 保存済みの設定",
  "settings.trustedProxiesEnvironmentSource":
    "ソース: 環境変数（デフォルトでは信頼済みプロキシなし）",
  "settings.trustedProxiesReset": "環境変数／デフォルトを使用",
  "settings.trustedProxiesSaved": "信頼済みプロキシのポリシーを適用しました。",
  "settings.trustedProxiesLoadError":
    "信頼済みプロキシの設定を読み込めません。",
  "settings.trustedProxiesSaveError":
    "信頼済みプロキシの設定を保存できません。",
  "mediaInfo.discIntactImport":
    "ディスクイメージは 1 つのファイルとしてインポートされます。エピソードにする場合は、オーサリングされた各タイトルを明示的に割り当ててください。",
  "mediaInfo.dvdNavigation.DYNAMIC_NAVIGATION":
    "このタイトルの再生内容はディスクのコマンドが決めるため、内容を判別できません。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAINS_NOT_LINKED":
    "このタイトルの各パートはディスクの一覧の順序どおりにつながっていないため、再生順序がわかりません。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_REVISITED":
    "このタイトルは一度離れたパートに戻るため、再生順序がわかりません。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_LOOP":
    "このタイトルの最後のパートはタイトル内に戻るため、終わりがはっきりしません。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_ANGLES":
    "このタイトルには複数のパートと複数のカメラアングルがあるため、再生順序がわかりません。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_STREAMS_DIFFER":
    "このタイトルのパートはトラックまたは字幕の色が異なるため、1 つのタイトルとして読み取れません。",
  "mediaInfo.dvdNavigation.INTERACTIVE_PROGRAM_CHAIN":
    "このタイトルは静止画で停止するか、順番どおりに再生されません。",
  "mediaInfo.dvdNavigation.PROGRAM_CHAIN_COMMANDS":
    "ディスクのコマンドによって、このタイトルの再生内容が変わることがあります。",
  "mediaInfo.dvdNavigation.INTERLEAVED_ANGLES":
    "このタイトルのカメラアングルは交互に記録されているため、区別できません。",
  "mediaInfo.dvdNavigation.CELL_NAVIGATION":
    "このタイトルの一部は静止画で停止するか、ディスクのコマンドを実行します。",
  "mediaInfo.discReviewRequired": "ディスクの解析結果の確認が必要です",
  "mediaInfo.discImportMovie": "映画としてインポート",
  "mediaInfo.discSkip": "スキップ（割り当てなし）",
  "mediaInfo.discAutomaticChoice": "最も長いタイトルを自動選択",
  "mediaInfo.discFolderImport":
    "この Blu-ray フォルダーのどのタイトルが本編かを選んでください。そのタイトルだけがインポートされます。",
  "mediaInfo.discFolderTranscodingOff":
    "このサーバーではトランスコードを使用できないため、ここではディスクのタイトルを選べません。",
  "mediaInfo.discFolderHeld":
    "自動インポートはこのディスクを保留しています: {{reason}}",
  "mediaInfo.discFolderAutomatic": "自動選択",
  "mediaInfo.discFolderListedTitles":
    "ディスクの {{total}} 個のタイトルのうち、映画本編になり得る長さのものは {{count}} 個です。それ以外は表示されません。",
  "mediaInfo.discFolderListedTitles.one":
    "ディスクの {{total}} 個のタイトルのうち、映画本編になり得る長さのものは {{count}} 個です。それ以外は表示されません。",
  "mediaInfo.discFolderTitleFacts":
    "チャプター {{chapters}} · クリップ {{clips}} · アングル {{angles}}",
  "mediaInfo.discFolderAudio": "音声: {{tracks}}",
  "mediaInfo.discFolderSubtitles": "字幕: {{languages}}",
  "mediaInfo.discFolderDolbyVision": "Dolby Vision",
  "mediaInfo.discFolderSameClips": "{{titles}} と同じクリップを再生します",
  "mediaInfo.discFolderFullestStreams":
    "最も完全なストリーム一覧。自動インポートはこれをコピーします",
  "mediaInfo.discAudioOtherCodec": "その他のコーデック",
  "mediaInfo.discAudioLayout.MONO": "モノラル",
  "mediaInfo.discAudioLayout.STEREO": "ステレオ",
  "mediaInfo.discAudioLayout.MULTI_CHANNEL": "マルチチャンネル",
  "mediaInfo.discAudioLayout.STEREO_AND_MULTI_CHANNEL":
    "ステレオ + マルチチャンネル",
  "mediaInfo.discNoTitles":
    "サポートされているディスクのタイトルが見つかりませんでした。ソースはそのまま残ります。",
  "scoring.mandatoryRejection": "必須条件を満たしていません",
  "scoring.finalScoreRejection": "最終スコアが基準未満",
  "settings.refFnBlockScore": "他の加点で相殺できる -10000 点の減点を返します",
  "settings.refFnSizeGib":
    "バイトを GiB に変換します（例: scryer.size_gib(input.release.size_bytes) > 50）",
  "settings.refFnLangMatches":
    'ISO 639-3 コードを別名も含めて照合します（例: scryer.lang_matches("jpn", "ja") は true）',
  "settings.refFnNormalizeSource":
    'ソース名を正規化します（例: "webdl" は "WEB-DL" になります）',
  "settings.refFnNormalizeCodec":
    'コーデック名を正規化します（例: "h264" は "H.264" になります）',
  "settings.refSectionSandbox": "サンドボックスと制限",
  "settings.refSandboxIntro":
    "すべてのユーザールールは、次の制限があるサンドボックス化された Rego 評価器の中で実行されます:",
  "settings.refSandboxNoIO":
    "ネットワークとファイルシステムへのアクセス不可 — ルールは HTTP リクエスト、ファイルの読み取り、その他の I/O を一切行えません。http.send などの標準の OPA 組み込み関数は使用できません。",
  "settings.refSandboxPkgIsolation":
    "パッケージの分離 — 各ルールは自動的に独自のパッケージに名前空間化され、ほかのルールを変更できません。ベースラインルールでないルールは、data.scryer.rules.user.<id> を通じてほかのルールの出力を読み取れます。",
  "settings.refSandboxReadOnly":
    "読み取り専用の入力 — ルールが読み取れるのは input ドキュメントだけです。アプリケーションの状態を変更したり、評価間でデータを保持したりすることはできません。",
  "settings.refSandboxOutputRestricted":
    "出力は score_entry に限定 — 各ルールから取り出されるのは score_entry マップだけです。そのほかの定義や代入は無視されます。",
  "settings.refSandboxIntegerOnly":
    "スコアの差分は整数のみ — score_entry の値は i32 の範囲内の整数である必要があります。浮動小数点数は検証時に拒否されます（変換には round() または ceil() を使用してください）。",
  "settings.refSandboxValidation":
    "保存前の検証 — ルールは保存する前にコンパイルされ、合成した入力に対して試験実行されます。無効なルールは拒否されます。",
  "settings.refSandboxErrorIsolation":
    "エラーの分離 — 1 つのルールが実行時に失敗しても、ほかのルールは通常どおり評価されます。スコアリング中の失敗はログに記録され、そのルールの寄与は 0 になります。ダウンロード後のインポートチェックでルールが失敗した場合は、インポートが確認待ちで保留されます。",
  "settings.refSectionOutput": "ルールの出力形式",
  "settings.refOutputIntro":
    "ルールでは、文字列のキー（スコアコード）を整数値（ポイントの差分）に対応付けるマップを返す score_entry ルールを定義する必要があります。正の値はリリースを優遇し、負の値はペナルティを与えます。scryer.block_score() は回復可能な -10000 のペナルティを加えます。適格かどうかはすべての寄与の後に判定され、プロファイルの必須要件は引き続きブロック要因となります。ファイルベースのルールは、ダウンロード後の評価まで input.file が null のため、ダウンロード前には自然に何もしません。",
  "label.ready": "準備完了",
  "label.moreInfo": "詳細情報",
  "label.search": "検索",
  "label.autoSearch": "自動検索",
  "label.interactiveSearch": "インタラクティブ検索",
  "label.interactive": "手動",
  "label.searching": "検索中",
  "help.autoSearchTooltip":
    "このアイテムに最適なリリースを自動検索してキューに追加します。",
  "help.interactiveSearchTooltip":
    "このアイテムを今すぐ検索し、リリースピッカーを開いてキューに追加するものを選択します。",
  "series.searchSeason": "シーズンパックを検索",
  "help.seasonSearchTooltip":
    "このシーズンのシーズンパックリリースをインデクサーで検索します。",
  "series.interactiveSearchSeason": "シーズンを検索",
  "help.seasonInteractiveSearchTooltip":
    "このシーズン全体を今すぐ検索し、キューに追加するリリースを選択します。",
  "label.refresh": "更新",
  "label.loadMore": "さらに読み込む",
  "label.refreshing": "更新中…",
  "label.retry": "再試行",
  "label.save": "保存",
  "label.saving": "保存中…",
  "label.loading": "読み込み中…",
  "label.moveUp": "上へ移動",
  "label.moveDown": "下へ移動",
  "label.update": "更新",
  "label.name": "名前",
  "label.load": "読み込み",
  "label.edit": "編集",
  "label.delete": "削除",
  "label.account": "アカウント",
  "label.actions": "アクション",
  "label.advanced": "詳細",
  "label.custom": "カスタム",
  "label.create": "作成",
  "label.cancel": "キャンセル",
  "folderBrowser.selectPath": "パスを選択",
  "folderBrowser.go": "移動",
  "folderBrowser.descriptionFileOrFolder":
    "Scryer ホスト上のパスを参照して、ファイルまたはフォルダーを選択します。",
  "folderBrowser.descriptionFile":
    "Scryer ホスト上のパスを参照して、ファイルを選択します。",
  "folderBrowser.descriptionFolder":
    "Scryer ホスト上のパスを参照して、フォルダーを選択します。",
  "folderBrowser.loading": "フォルダーを読み込み中",
  "folderBrowser.emptyFilesAndFolders":
    "ファイルもサブディレクトリもありません",
  "folderBrowser.emptyFolders": "サブディレクトリがありません",
  "folderBrowser.error": "パスを参照できません。",
  "folderBrowser.browseRoot": "/ を参照",
  "folderBrowser.selectFolder": "フォルダーを選択",
  "folderBrowser.newFolder": "新しいフォルダー",
  "folderBrowser.newFolderName": "フォルダー名",
  "folderBrowser.create": "作成",
  "folderBrowser.newFolderFailed": "フォルダーを作成できませんでした。",
  "label.discard": "変更を破棄",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED":
    "フォルダー名を入力してください。",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "この名前は予約されているため、フォルダー名に使用できません。",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    'フォルダー名に / \\ : * ? " < > | や制御文字は使用できません。',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT":
    "フォルダー名の末尾にドットは使用できません。",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "フォルダー名をドットで始めることはできません。フォルダーが非表示になります。",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG":
    "この名前はこのドライブには長すぎます。",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "このドライブはこの名前を受け付けません。もっと簡単な名前にしてください。",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE":
    "絶対パスのフォルダーを選択してください。",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "現在のフォルダーは存在しないか、アクセスできません。",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "現在のパスはフォルダーではなくファイルです。",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "同じ名前のファイルまたはフォルダーがすでにあります。大文字と小文字を区別しないドライブもあります。",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "Scryer にはここにフォルダーを作成する権限がありません。Scryer を実行しているユーザー (Docker では PUID と PGID) に対するフォルダーの権限を確認してください。",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "このドライブは読み取り専用です。Scryer を Docker で実行している場合は、ボリュームが読み取り専用 (:ro) でマウントされていないか確認してください。",
  "error.reason.FOLDER_CREATE_DISK_FULL":
    "ドライブがいっぱいか、ストレージのクォータを使い切っています。",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "このフォルダーには、ドライブが許可する上限までサブフォルダーがあります。",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED":
    "この場所ではフォルダーを作成できません。",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "ドライブまたはネットワーク共有が応答しません。接続とマウントの状態を確認してください。",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer はフォルダーを作成できませんでした。詳細はサーバーログを確認してください。",
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK":
    "カタログのフィルター項目を空にすることはできません。",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "最低評価は 0～10 の範囲で選択してください。",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID":
    "有効なカタログのタグを選択してください。",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID":
    "最小の年は最大の年を超えることはできません。",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED": "設定キーを入力してください。",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID":
    "有効な有限の数値を入力してください。",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS":
    "設定値を 1 つだけ指定してください。",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE":
    "設定値が許容範囲外です。",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED":
    "実行するカスタムジョブを選択してください。",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "カスタムジョブの識別子はカスタムジョブでのみ使用できます。",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "サポートされているメディアタイプを選択してください。",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK":
    "ディスカバリーのフィルター項目を空にすることはできません。",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "セクションごとの結果数として有効な値を選択してください。",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK":
    "開くディスカバリーのセクションを選択してください。",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "最低評価は 0～10 の範囲で選択してください。",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "サポートされているディスカバリーの表示先を選択してください。",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "最小の年は最大の年を超えることはできません。",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND":
    "ダウンロードクライアントが見つかりませんでした。",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "選択したダウンロードクライアントは別の種類のプロバイダーを使用しています。",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID":
    "ダウンロードの識別子が無効です。",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "サポートされているタイトル履歴のイベントの種類を選択してください。",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "各リクエストには一意の冪等性キーが必要です。",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED": "冪等性キーは必須です。",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "選択したライブラリのメディアタイプが異なります。",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "各ソースのルートは 1 回しか割り当てられません。",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "割り当てのメディアタイプに互換性がありません。",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "続行する前に、すべてのソースのルートを割り当ててください。",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED":
    "ソースを接続するか、割り当てを追加してください。",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "割り当てる前に、再接続してソースのルートを検出してください。",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "ソースの割り当てには、ソースキーと種類が必要です。",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "割り当てが接続中のソースと一致しません。",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "割り当てが、選択されていないソースを参照しています。",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "Prowlarr のソースを 1 つ選択してください。",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "選択したライブラリに属するルートを選択してください。",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "ソースの検出が完了するまで待ってから続行してください。",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "Arr または Prowlarr のソースを少なくとも 1 つ接続してください。",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "Arr インスタンスのベース URL を入力してください。",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "インデクサーのエラー数は 1～100 の範囲で選択してください。",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "続行するには、対話型セッションでサインインしてください。",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "シリーズまたはアニメのリストには、エピソードポリシーを 1 つ選択してください。",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "有効な正規の除外対象を選択してください。",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "除外するリストを選択してください。",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED":
    "このリストフィルターのメディアタイプを選択してください。",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED":
    "サポートされている原語を選択してください。",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC":
    "ここでフォローできるのは公開リストだけです。",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "最低評価のフィルターの数を減らしてください。",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "ソースの尺度の範囲内で最低評価を選択してください。",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "評価フィルターの尺度を選択してください。",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "サポートされている評価ソースを選択してください。",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED":
    "評価フィルターの値を入力してください。",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "移動先のパスかルートのどちらか一方を選択してください。",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "タイトルかライブラリのルートのどちらかを選択してください。",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "このログイン方法に対して矛盾のない MFA の要件を選択してください。",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "Jellyfin ログインの MFA の要件を選択してください。",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND":
    "ライフサイクルルールが見つかりませんでした。",
  "error.reason.INTERFACE_METADATA_DATE_INVALID":
    "有効なメタデータの日付を入力してください。",
  "error.reason.INTERFACE_METADATA_ID_INVALID":
    "有効なメタデータの識別子を入力してください。",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND":
    "通知チャンネルが見つかりませんでした。",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "サポートされているプロキシのプロトコルを選択してください。",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "サポートされているプロキシのプロバイダーを選択してください。",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID":
    "リクエストのタイムアウトは正の値である必要があります。",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "品質プロファイルの識別子を入力してください。",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "品質プロファイルの名前を入力してください。",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "パックの最小欠落エピソード数には 1 以上を入力してください。",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "複数シーズンのパックには 0～100 の割合を入力してください。",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "品質の階層を少なくとも 1 つ追加してください。",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "有効な品質プロファイルの値を入力してください。",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "リリースの追加データは JSON オブジェクトである必要があります。",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "シーズンとエピソードの両方を選択してください。",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "シリーズ映画の検索にシーズンやエピソードを含めることはできません。",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "この検索はフリーテキストではなくタイトルを受け付けます。フリーテキストで検索するには、インタラクティブ検索を使用してください。",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "リリースを検索するタイトルを選択してください。",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "リース期間か無期限のリースのどちらか一方を選択してください。",
  "error.reason.INTERFACE_RESERVED_TAG":
    "予約済みのタグを変更するには、タイトルのオプションを使用してください。",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED":
    "復元はセットアップの完了前にのみ利用できます。",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE":
    "このインストールでは復元を利用できません。",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "続行する前に、復元バンドルをもう一度検査してください。",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID":
    "アップロードされた復元バンドルが無効です。",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "復元のアップロードが見つかりませんでした。バンドルをもう一度検査してください。",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED":
    "ルートフォルダーを選択してください。",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "エピソードまたはシーズンの除外対象を選択してください。",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "保存済みのルールか未保存のマッチャーのどちらか一方を選択してください。",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "保存済みのルールを選択するか、アクション付きの下書きを指定してください。",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "タイトルかライブラリのどちらか一方を選択してください。",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED":
    "プレビューするタイトルまたはライブラリを選択してください。",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "このマッチャーをプレビューするには、ルールのソースを入力してください。",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "対象を選択するときは、ライブラリを選択せずにタイトルを選択してください。",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "インラインのシェルスクリプトを実行することを確認してください。",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND":
    "スクリプトが見つかりませんでした。",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "スクリプトのパスは絶対パスである必要があります。",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED":
    "スクリプトファイルのパスを入力してください。",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "このスケジュールに必要な項目を入力してください。",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "別のトリガーを使うには、新しいスクリプトを作成してください。",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "サポートされている後処理スクリプトの種類を選択してください。",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "削除する前に、字幕ファイルをプレビューして確認してください。",
  "error.reason.INTERFACE_TAG_NOT_FOUND":
    "タイトルのタグが見つかりませんでした。",
  "error.reason.INTERFACE_TIMESTAMP_INVALID":
    "有効なタイムスタンプを入力してください。",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE":
    "このインストールは要求されたアップグレードの対象外です。",
  "error.libraryScanAlreadyRunning": "ライブラリのスキャンはすでに実行中です。",
  "error.externalImportSessionGone":
    "このインポートセッションは期限切れです。続行するには再接続してください。",
  "error.tagAlreadyExists": "この名前のタグはすでに存在します。",
  "error.ruleTargetsPerson":
    "ルールでリクエスト者のフィールドを使うには、権限の管理が必要です。",
  "error.rulePackUpToDate": "このルールパックはすでに最新です。",
  "error.lifecycleArmCountMismatch":
    "候補の件数が変わりました。現在の件数を確認して、もう一度承認してください。",
  "error.mfaStepUpRequired":
    "設定の確認の有効期限が切れました。続行するには認証アプリのコードを入力してください。",
  "error.reauthenticationRequired": "続行するには本人確認を行ってください。",
  "error.rateLimited":
    "リクエストが多すぎます。しばらくしてからもう一度お試しください。",
  "error.authenticationRequired": "続行するにはサインインしてください。",
  "error.internal": "内部サーバーエラー",
  "error.internalReference": "内部サーバーエラーです。参照 ID: {{id}}",
  "error.disconnected": "切断されました",
  "label.clear": "クリア",
  "label.add": "追加",
  "label.remove": "削除",
  "label.yes": "はい",
  "label.no": "いいえ",
  "label.filter": "フィルター",
  "label.filterOptions": "フィルターオプション",
  "label.noMatchingOptions": "一致するオプションはありません",
  "label.filters": "フィルター",
  "label.enabled": "有効",
  "label.disabled": "無効",
  "label.createEnabled": "有効で作成",
  "label.createDisabled": "無効で作成",
  "unit.seconds": "秒",
  "unit.hours": "時間",
  "unit.days": "日",
  "label.enable": "有効化",
  "label.disable": "無効化",
  "label.version": "バージョン",
  "label.type": "タイプ",
  "label.title": "タイトル",
  "label.status": "ステータス",
  "label.duration": "長さ",
  "label.output": "出力",
  "label.testConnection": "接続テスト",
  "external.openOn": "{{site}}で開く",
  "label.unknown": "不明",
  "label.multiEpisodePack": "複数エピソードのパック",
  "label.multiEpisodePackHint":
    "このリリースには、検索したエピソード以外も含まれています。",
  "label.unchanged": "変更なし",
  "label.deleting": "削除中…",
  "label.default": "デフォルト",
  "label.language": "言語",
  "label.movies": "映画",
  "label.series": "シリーズ",
  "label.anime": "アニメ",
  "label.unknownType": "不明なタイプ",
  "label.yearUnknown": "年不明",
  "label.noArt": "アートなし",
  "label.none": "なし",
  "color.magenta": "マゼンタ",
  "color.crab": "クラブ",
  "nav.dashboard": "ダッシュボード",
  "nav.movies": "映画",
  "nav.series": "シリーズ",
  "nav.anime": "アニメ",
  "nav.discovery": "ディスカバリー",
  "nav.activity": "アクティビティ",
  "nav.calendar": "カレンダー",
  "nav.settings": "設定",
  "nav.library": "ライブラリ",
  "nav.catalog": "カタログ",
  "nav.import": "輸入",
  "nav.requests": "リクエスト",
  "requests.empty": "このフィルターに該当する保留中のリクエストはありません。",
  "requests.emptyMine": "このフィルターに該当するリクエストはありません。",
  "requests.requesterPreflightDeny": "このリクエストは却下されます。",
  "requests.requesterEmpty":
    "まだ何もリクエストしていません。観たい作品を見つけてリクエストしてください。",
  "requests.mode.admin": "キュー",
  "requests.mode.mine": "自分",
  "requests.approve": "承認",
  "requests.approveTitle": "リクエストを承認",
  "requests.approvedQualityProfile": "承認した品質プロファイル",
  "requests.approvedMonitorType": "承認したモニタリング",
  "requests.dismiss": "却下",
  "requests.reopen": "再開",
  "requests.requesterFilter.label": "リクエストした人",
  "requests.requesterFilter.all": "すべてのリクエスト者",
  "status.requestReopened": "{{name}} のリクエストを再開しました。",
  "requests.modify": "変更",
  "requests.modifyTitle": "リクエストを変更",
  "requests.saveChanges": "変更を保存",
  "requests.cancelRequest": "リクエストをキャンセル",
  "requests.cancelRequestConfirm":
    "{{name}} のリクエストを取り下げます。後でもう一度リクエストできます。",
  "requests.keepRequest": "リクエストを残す",
  "requests.requesters": "リクエストした人",
  "requests.requestedQualityProfile": "リクエストされた品質プロファイル",
  "nav.logs": "ログ",
  "nav.serviceLogs": "サービスログ",
  "nav.auditLogs": "監査ログ",
  "nav.users": "ユーザー",
  "nav.securityAccess": "セキュリティとアクセス",
  "nav.mobileTitle": "Scryerナビゲーション",
  "nav.mobileDescription": "Scryerのメインナビゲーション",
  "nav.mobileTrigger": "ナビゲーションを開く",
  "nav.group.overview": "概要",
  "nav.group.catalogs": "カタログ",
  "nav.group.discover": "見つける",
  "discovery.requesterEmpty":
    "ここにはまだ表示する作品がありません。観たい作品を検索してリクエストしてください。",
  "nav.group.requests": "リクエスト",
  "nav.group.automation": "自動化",
  "nav.group.integrations": "連携",
  "nav.group.system": "システム",
  "nav.group.more": "その他",
  "dashboard.commandDescription": "運用状況の概要",
  "dashboard.greetingMorning": "おはようございます、{{name}}さん",
  "dashboard.greetingAfternoon": "こんにちは、{{name}}さん",
  "dashboard.greetingEvening": "こんばんは、{{name}}さん",
  "dashboard.attentionCount": "{{count}} 件の対応が必要です",
  "dashboard.attentionCountOne": "1 件の対応が必要です",
  "dashboard.allClear": "すべて正常に動作しています。",
  "dashboard.sourceRequests": "リクエスト",
  "dashboard.sourceImports": "インポート",
  "dashboard.sourcePlugins": "プラグイン",
  "dashboard.sourceIndexers": "インデクサー",
  "dashboard.pluginUpdateCount": "{{count}} 件のプラグイン更新",
  "dashboard.pluginUpdateCountOne": "1 件のプラグイン更新",
  "dashboard.pluginBreaking": "互換性なし",
  "dashboard.pluginUpdateAll": "すべて更新",
  "dashboard.pluginManage": "管理",
  "dashboard.statLibrary": "ライブラリ",
  "dashboard.statWindow": "24時間",
  "dashboard.metricMovies": "映画",
  "dashboard.metricSeries": "シリーズ",
  "dashboard.metricAnime": "アニメ",
  "dashboard.metricQueued": "キュー",
  "dashboard.metricUpgrades": "アップグレード",
  "dashboard.metricImported": "インポート済み",
  "dashboard.metricFailed": "失敗",
  "dashboard.deltaHint": "直前の24時間との比較",
  "dashboard.manualImports": "手動インポート",
  "dashboard.recentlyImported": "最近インポート",
  "dashboard.storage": "ストレージ",
  "dashboard.activeQueue": "実行中のキュー",
  "dashboard.viewAll": "すべて",
  "dashboard.approveRequest": "{{name}} を承認",
  "dashboard.dismissRequest": "{{name}} を却下",
  "dashboard.upgradeBadge": "アップグレード",
  "dashboard.newImportBadge": "新規インポート",
  "dashboard.emptyRequests": "保留中のリクエストはありません。",
  "dashboard.emptyImports": "対応が必要なインポートはありません。",
  "dashboard.emptyImported": "まだ何もインポートされていません。",
  "dashboard.emptyIndexers": "インデクサーが設定されていません。",
  "dashboard.emptyClients": "ダウンロードクライアントが設定されていません。",
  "dashboard.emptyStorage": "ルートフォルダーが設定されていません。",
  "dashboard.emptyQueue": "ダウンロード中の項目はありません。",
  "dashboard.columnIndexer": "インデクサー",
  "dashboard.columnSearch": "検索",
  "dashboard.columnGrab": "取得",
  "dashboard.columnFail": "失敗",
  "dashboard.columnQuota": "クォータ",
  "dashboard.columnStatus": "状態",
  "dashboard.columnClient": "クライアント",
  "dashboard.columnActive": "実行中",
  "dashboard.columnQueue": "キュー",
  "dashboard.healthCount": "{{healthy}}/{{total}} 正常",
  "dashboard.erroringCount": "{{count}} 件エラー",
  "dashboard.erroringCountOne": "1 件エラー",
  "dashboard.downCount": "{{count}} 件停止",
  "dashboard.downCountOne": "1 件停止",
  "dashboard.unmetered": "上限なし",
  "dashboard.statusOk": "正常",
  "dashboard.statusError": "エラー",
  "dashboard.rootCount": "ルート {{count}} 件",
  "dashboard.rootCountOne": "ルート 1 件",
  "dashboard.storageFree": "空き {{size}}",
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop はこのフォルダーについて Mac のメインディスクの値を報告します。実際の空き容量は異なる場合があります。",
  "dashboard.storageUnavailable": "使用量を取得できません",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.storageLibrarySize": "このライブラリで {{size}}",
  "dashboard.storageRootSize": "ここに {{size}}",
  "dashboard.storageRingHint":
    "このフォルダーはディスクの {{folder}}% を占めています。ディスクの使用率は {{disk}}% です。",
  "dashboard.tagLow": "残少",
  "dashboard.tagCrit": "危険",
  "dashboard.queueCount": "{{count}} 件実行中",
  "dashboard.queueCountOne": "1 件実行中",
  "dashboard.columnType": "種類",
  "dashboard.requestedBy": "リクエストした人: {{names}}",
  "dashboard.panel.stats": "概要",
  "dashboard.panel.statsDescription":
    "ライブラリのサイズと、過去 24 時間の取得とインポートです。",
  "dashboard.panel.requestsDescription":
    "承認待ちのリクエストです。古い順に表示します。",
  "dashboard.panel.manualImportsDescription":
    "自動でインポートできなかったダウンロードです。",
  "dashboard.panel.recentlyImportedDescription":
    "ライブラリに最近追加されたタイトルとエピソードです。",
  "dashboard.panel.indexersDescription":
    "インデクサーの状態、検索、取得、API の割り当て量です。",
  "dashboard.panel.downloadClientsDescription":
    "ダウンロードクライアントの状態とリアルタイムのアクティビティです。",
  "dashboard.panel.storageDescription": "各ルートフォルダーの使用容量です。",
  "dashboard.panel.activeQueueDescription":
    "現在ダウンロード中のものと残り時間です。",
  "dashboard.recycleBin": "削除待ち",
  "dashboard.panel.recycleBinDescription":
    "今後 72 時間以内に完全に削除される予定のごみ箱のファイルです。期限を過ぎた項目も含みます。",
  "dashboard.recycleBinEmpty":
    "今後 72 時間以内に削除予定のごみ箱の項目はありません。",
  "dashboard.recycleBinWindow": "今後 72 時間",
  "dashboard.recycleBinDueNow": "期限到来",
  "dashboard.recycleBinDueIn": "{{hours}} 時間後",
  "dashboard.panel.transcodingDescription":
    "トランスコード中のファイル、待機中や失敗の件数、オンラインのワーカー数を表示します。",
  "dashboard.transcodingEmpty":
    "トランスコード中または待機中のものはありません。",
  "dashboard.transcodingOff": "トランスコードはオフです。",
  "dashboard.transcodingWorkers":
    "オンラインのワーカー: {{online}} / {{total}}",
  "dashboard.moreRows": "ほか {{count}} 件",
  "dashboard.discReading": "ディスクの読み取り",
  "dashboard.panel.discReadingDescription":
    "読み取り中・インポート中のディスク、対応が必要なディスク、検査待ちのディスクを表示します。",
  "dashboard.discReadingEmpty":
    "読み取り中またはインポート中のディスクはありません。",
  "dashboard.discReadingMore":
    "ほかのインポートは「光ディスク」に表示されます。",
  "dashboard.discReadingStart": "インポートを開始",
  "dashboard.discReadingInsert": "ディスクを戻してください",
  "dashboard.lifecycleUpcoming": "予定されているライフサイクルアクション",
  "dashboard.panel.lifecycleUpcomingDescription":
    "有効なライフサイクルルールがまもなく実行するアクションです。近い順に表示します。別のアクションを追跡するには、このパネルを複数追加してください。",
  "dashboard.lifecycleUpcomingEmpty":
    "予定されているアクションのある有効なライフサイクルルールはありません。",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "これらのアクションが予定されている有効なライフサイクルルールはありません。",
  "dashboard.lifecycleUpcomingOff":
    "このインスタンスではライフサイクルルールがオフになっているため、予定されているアクションはありません。",
  "dashboard.lifecycleUpcomingPaused": "アクションは一時停止中",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "このパネルで追跡するアクションとパネルの名前を選択します。",
  "dashboard.lifecycleUpcomingName": "パネル名",
  "dashboard.lifecycleUpcomingAllActions": "すべてのアクション",
  "dashboard.layout.edit": "ダッシュボードを編集",
  "dashboard.layout.editing": "ダッシュボードを編集中",
  "dashboard.layout.editHint":
    "パネルをドラッグして移動し、端または角をドラッグしてサイズを変更します。",
  "dashboard.layout.editHintStacked": "パネルをドラッグして並べ替えます。",
  "dashboard.layout.panels": "パネル",
  "dashboard.layout.reset": "デフォルトに戻す",
  "dashboard.layout.resetConfirmTitle": "ダッシュボードをリセットしますか？",
  "dashboard.layout.resetConfirmDescription":
    "すべての画面サイズがデフォルトのレイアウトに戻ります。保存した配置は削除されます。",
  "dashboard.layout.unsavedTitle": "保存されていないダッシュボードの変更",
  "dashboard.layout.unsavedDescription":
    "ダッシュボードの配置を変更しましたが、保存していません。変更を破棄して移動しますか？",
  "dashboard.layout.trayTitle": "ダッシュボードのパネル",
  "dashboard.layout.trayDescription":
    "パネルをダッシュボードにドラッグするか、末尾に追加します。",
  "dashboard.layout.placed": "ダッシュボードに配置済み",
  "dashboard.layout.addPanel": "{{name}} を追加",
  "dashboard.layout.dragPanel": "{{name}} をダッシュボードにドラッグ",
  "dashboard.layout.movePanel": "{{name}} を移動",
  "dashboard.layout.removePanel": "{{name}} を削除",
  "dashboard.layout.configurePanel": "{{name}} を設定",
  "dashboard.layout.applyPanelSettings": "適用",
  "dashboard.layout.empty":
    "ダッシュボードにパネルがありません。「パネル」を開いて追加してください。",
  "dashboard.layout.saved": "ダッシュボードのレイアウトを保存しました。",
  "dashboard.layout.saveFailed":
    "ダッシュボードのレイアウトを保存できませんでした。",
  "dashboard.layout.resetDone":
    "ダッシュボードをデフォルトのレイアウトに戻しました。",
  "dashboard.layout.resetFailed":
    "ダッシュボードのレイアウトをリセットできませんでした。",
  "dashboard.layout.refusal.columnsOutOfRange":
    "このレイアウトは、サーバーが受け付けない列数を使用しています。",
  "dashboard.layout.refusal.tooManyPanels":
    "このレイアウトのパネル数がサーバーの上限を超えています。",
  "dashboard.layout.refusal.panelIdInvalid":
    "このレイアウトには、サーバーが認識できないパネルが含まれています。",
  "dashboard.layout.refusal.panelIdDuplicate":
    "このレイアウトには同じパネルが 2 回配置されています。",
  "dashboard.layout.refusal.outsideGrid":
    "このレイアウトのパネルがグリッドの外にあります。",
  "dashboard.layout.refusal.sizeInvalid":
    "このレイアウトに幅または高さのないパネルがあります。",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "このレイアウトに、サーバーが保存できない設定のパネルがあります。",
  "discovery.failedToLoad": "ディスカバリーを読み込めませんでした",
  "discovery.featured": "注目",
  "discovery.add": "追加",
  "discovery.request": "リクエスト",
  "discovery.requested": "リクエスト済み",
  "discovery.openFilters": "フィルターを開く",
  "discovery.closeFilters": "フィルターを閉じる",
  "discovery.filters": "フィルター",
  "discovery.contentType": "コンテンツの種類",
  "discovery.type.movies": "映画",
  "discovery.type.series": "シリーズ",
  "discovery.type.anime": "アニメ",
  "discovery.genres": "ジャンル",
  "discovery.selectGenres": "ジャンルを選択...",
  "discovery.tags": "タグ",
  "discovery.selectTags": "タグを選択...",
  "discovery.emptyTitle": "ディスカバリーの項目はまだありません",
  "discovery.emptyDescription":
    "同期でデータが取得されると、ここにディスカバリーのフィードが表示されます。",
  "discovery.clearAll": "すべてクリア",
  "discovery.releaseYear": "公開年",
  "discovery.studio": "スタジオ",
  "discovery.section.newOnStreaming": "配信開始",
  "discovery.section.newOnPhysical": "Blu-ray 新作",
  "discovery.section.streamingFavorites": "配信の人気作",
  "discovery.section.rightNow": "いま話題",
  "discovery.section.fromYourTaste": "あなたの好みから",
  "settings.profile": "プロファイル",
  "settings.general": "一般",
  "settings.backups": "バックアップ",
  "settings.enableFormLogin": "ログインを有効にする",
  "settings.securityLoginSettings": "ログイン設定",
  "settings.securityPasswordMinLength": "パスワードの最小文字数",
  "settings.securitySessionDuration": "ログインの有効期間",
  "settings.securitySessionDurationInvalid":
    "セッションの有効期間は 1～365 日の整数である必要があります。",
  "settings.securityPasswordMinLengthInvalid":
    "パスワードの最小文字数は {{min}} 以上である必要があります。",
  "settings.openMediaServers": "メディアサーバーを開く",
  "settings.securitySkipLocalIps": "ローカル IP はスキップ",
  "settings.securitySkipLocalIpsHelp":
    "有効にすると、10.0.0.0/8、172.16.0.0/12、192.168.0.0/16 からの呼び出し元はサインインせずに Scryer にアクセスできます。",
  "settings.securityMcpEnabled": "MCP サーバーを許可",
  "settings.securityMcpEnabledHelp":
    "コーディングエージェントが API キーを使い、/mcp の MCP 経由で Scryer のスキルを利用できるようにします。オフの場合、MCP リクエストはすべて拒否されますが、API キーは GraphQL API で引き続き使用できます。",
  "settings.securityMcpEnvOverride":
    "SCRYER_MCP_ENABLED が設定されており、MCP サーバーが応答するかどうかはこの変数で決まります。保存した選択は、変数を削除した後に適用されます。",
  "settings.securityLocalTrust": "ローカルネットワークの信頼",
  "settings.securityLocalTrustHelp":
    "「オープン管理者モード」と「ローカル IP はスキップ」は、送信元のアドレスに基づいてリクエストを信頼します。これらの設定でその信頼の範囲を狭めます。",
  "settings.securityLocalTrustProxyWarning":
    "クライアントのアドレスを転送しないリバースプロキシの背後では安全ではありません。すべてのリクエストがプロキシのローカルアドレスから届くため、ログインがスキップされます。",
  "settings.securityAuthlessProxyWarning":
    "ログインなしの場合、Scryer はローカルアドレスからのすべての呼び出しを受け入れます。クライアントのアドレスを転送しないリバースプロキシの背後では、すべての訪問者がプロキシのローカルアドレスから届き、フルアクセスを得ます。",
  "settings.securityRestrictLocalTrustToProxies":
    "転送されたアドレスは信頼済みプロキシからのものだけを信頼",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "オンにすると、リストにある信頼済みプロキシは、ローカルのクライアントアドレスを転送する場合にのみローカルとして扱われ、ほかの呼び出し元からの転送ヘッダーは信頼されません。直接接続するローカルの呼び出し元は引き続きローカルとして扱われます。信頼済みプロキシが少なくとも 1 つ必要です。",
  "settings.securityLocalTrustAllowedHosts": "許可するホスト名",
  "settings.securityLocalTrustAllowedHostsHelp":
    "アドレスに基づいて信頼されるリクエストは、IP アドレス、localhost、公開 URL のホスト、またはこれらのホスト名のいずれかを指定している必要があります。これにより DNS リバインディングを防ぎます。1 行に 1 つの名前を入力し、空のままにするとこのチェックはオフになります。",
  "settings.securityMfaConfigStepUp": "設定の変更に MFA の再認証を必須にする",
  "settings.securityMfaConfigStepUpHelp":
    "有効にすると、システムとメディアタイプの設定を変更するには、直近の MFA 認証が必要になります。",
  "settings.securityMfaPasswordLogin":
    "パスワードでのログインに MFA を必須にする",
  "settings.securityMfaPasswordLoginHelp":
    "有効にすると、Scryer のユーザー名とパスワードでのサインインにワンタイムコードが必要になります。パスキーは変わりません。",
  "settings.securityTotpJellyfinLogin": "Jellyfin ログインに MFA を必須にする",
  "settings.securityTotpJellyfinLoginHelp":
    "有効にすると、Jellyfin のパスワードをそのまま使うサインインに、ユーザーが登録した Scryer のパスキーまたは認証アプリが必要になります。",
  "settings.securityTotpEmbyLoginHelp":
    "有効にすると、Emby でのサインイン (ローカルの Emby アカウントまたは Emby Connect) に、ユーザーが登録した Scryer のパスキーまたは認証アプリが必要になります。",
  "settings.securitySavedPreference": "保存済みの設定",
  "settings.securityEffectiveMode": "実際の実行モード",
  "settings.securityOverrideTitle": "デプロイ設定による上書きが有効",
  "settings.securityOverrideDescription":
    "現在、環境設定が保存済みの設定を上書きしています。別の実行モードにするには、デプロイ設定を変更して Scryer を再起動してください。",
  "settings.securityOverrideReason": "上書き元: {{override}}",
  "settings.securityModeEnabled": "フォームログイン有効",
  "settings.securityModeDisabled": "オープン管理者モード",
  "settings.securityConfirmTitle": "フォームログインを有効にしますか？",
  "settings.securityConfirmDescription":
    "Scryer がログインを要求し始める前に、パスワードを入力してください。",
  "settings.securityConfirmPassword": "パスワード",
  "settings.securityConfirmAction": "有効にする",
  "settings.securitySetAdminPasswordTitle": "管理者パスワードを設定",
  "settings.securitySetAdminPasswordDescription":
    "お使いのアカウントにはまだパスワードがありません。今すぐ設定すると、Scryer はそのパスワードでのログインを有効にします。",
  "settings.securitySetAdminPasswordAction": "パスワードを設定して有効にする",
  "settings.securitySetAdminPasswordMinLength": "{{count}} 文字以上。",
  "settings.securityPasswordTooShort":
    "パスワードは {{count}} 文字以上である必要があります。",
  "settings.securityDisableConfirmTitle": "フォームログインを無効にしますか？",
  "settings.securityDisableConfirmDescription":
    "再読み込み後、Scryer はオープン管理者モードに戻ります。",
  "settings.securityDisableConfirmAction": "無効にする",
  "settings.securityCredentialsInvalid": "パスワードが無効です。",
  "settings.securityCredentialsInsufficient":
    "そのアカウントは設定を管理できません。",
  "settings.mfaStepUpTitle": "確認して設定を開く",
  "settings.securityAccessControl": "アクセス制御",
  "profile.apiKeyMfaTitle": "確認して API キーを作成",
  "profile.apiKeyMfaDescription":
    "API キーの作成を続けるには、認証アプリのコードまたはリカバリーコードを入力してください。",
  "profile.apiKeyMfaCode": "認証アプリのコードまたはリカバリーコード",
  "settings.mfaStepUpDescription":
    "設定を表示または変更する前に、認証アプリのコードを入力してください。",
  "settings.mfaStepUpSubmit": "続行",
  "settings.mfaStepUpVerifying": "確認しています...",
  "settings.mfaStepUpVerified": "設定へのアクセスを確認しました。",
  "settings.mfaStepUpFailed":
    "コードを確認できませんでした。もう一度お試しください。",
  "settings.mfaStepUpRequiredAgain":
    "設定の確認の有効期限が切れました。続行するには、新しい認証アプリのコードを入力してください。",
  "settings.mfaStepUpPolicyLoadFailed": "設定の確認状況を読み込めませんでした",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "設定を表示または変更する前に、再試行してください。",
  "settings.mfaStepUpPolicyRetry": "再試行",
  "settings.securityEnabledSuccess": "フォームログインを有効にしました。",
  "settings.securityDisabledSuccess":
    "フォームログインを無効にしました。オープン管理者モードで再読み込みしています…",
  "settings.securityPreferenceSaved": "セキュリティの設定を保存しました。",
  "settings.securityLoadFailed": "セキュリティ設定の読み込みに失敗しました。",
  "settings.securitySaveFailed": "セキュリティ設定の保存に失敗しました。",
  "settings.externalAuthLoginEnabled": "ログイン有効",
  "settings.mediaServerLoginRequiresFormLogin":
    "メディアサーバーでのログインを有効にする前に、フォームログインを有効にしてください。",
  "settings.openSecuritySettings": "セキュリティ設定を開く",
  "settings.externalAuthLinkingEnabled": "リンク有効",
  "settings.externalAccountInvites": "外部アカウントの招待",
  "settings.externalAccountInviteRequired":
    "ユーザーとメディアサーバーのアカウントを選択してください。",
  "settings.externalAccountInviteCreated":
    "外部アカウントの招待を作成しました。",
  "settings.externalAccountInviteFailed":
    "外部アカウントの招待を作成できませんでした。",
  "settings.mediaServerUser": "メディアサーバーのユーザー",
  "settings.mediaServerUserSearchPlaceholder":
    "メディアサーバーのユーザーを検索",
  "settings.mediaServerUserSearchFailed":
    "メディアサーバーのユーザーを検索できませんでした。",
  "settings.mediaServerUserPickerEmpty":
    "メディアサーバーのユーザーが見つかりません。",
  "settings.mediaServerUserPickerServerEmpty":
    "このサーバーにユーザーが見つかりません。",
  "settings.previousExternalAccountInvites": "これまでの招待",
  "settings.noExternalAccountInvites": "外部アカウントの招待はまだありません。",
  "settings.externalAccountInviteStatusDisabled": "無効",
  "settings.externalAccountInviteStatusLoggedIn": "ログイン済み",
  "settings.externalAccountInviteStatusPending": "保留中",
  "settings.externalAccountInviteStatusActive": "有効",
  "settings.externalAccountInviteProviderUser": "プロバイダーのユーザー",
  "settings.externalAccountInviteCreatedAt": "作成日時",
  "settings.externalAccountInviteLastLogin": "最終ログイン",
  "settings.provider": "プロバイダー",
  "settings.createInvite": "招待を作成",
  "settings.users": "ユーザー",
  "settings.indexers": "インデクサー",
  "settings.indexerSearch": "インデクサー検索",
  "settings.indexerClients": "クライアント管理",
  "indexerClients.endpoints": "エンドポイント",
  "indexerClients.existing": "インデクサークライアント",
  "indexerClients.none": "インデクサークライアントはまだありません。",
  "indexerClients.key": "キー",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle":
    "{{name}} のキーをローテーションしますか？",
  "indexerClients.revokeConfirmTitle": "{{name}} のキーを失効させますか？",
  "indexerClients.mfaTitle": "確認してインデクサークライアントを変更",
  "indexerClients.mfaDescription":
    "インデクサークライアントの変更を続けるには、認証アプリのコードまたはリカバリーコードを入力してください。",
  "indexerClients.secretOnce":
    "このキーを今すぐ保存してください。再表示されません。",
  "indexerClients.apiKey": "API キー",
  "indexerClients.keyActive": "キー有効",
  "indexerClients.keyRevoked": "キー失効済み",
  "indexerClients.lastUsed": "最終使用",
  "indexerClients.never": "なし",
  "indexerClients.outcome.caps": "機能情報の応答を準備しました",
  "indexerClients.outcome.search": "検索の応答を準備しました",
  "indexerClients.outcome.partial": "一部の検索の応答を準備しました",
  "indexerClients.outcome.artifact": "ダウンロードを取得しました",
  "indexerClients.outcome.refused": "リクエストが拒否されました",
  "indexerClients.outcome.unavailable": "リクエストは一時的に利用できません",
  "indexerClients.outcome.failed": "リクエストに失敗しました",
  "indexerClients.outcome.unknown": "結果を取得できません",
  "indexerClients.edit": "クライアントを編集",
  "indexerClients.rotate": "キーをローテーション",
  "indexerClients.revoke": "キーを失効",
  "indexerClients.create": "クライアントを作成",
  "indexerClients.name": "クライアント名",
  "indexerClients.protocols": "許可するプロトコル",
  "indexerClients.grants": "許可するインデクサー",
  "indexerClients.allCategories": "このインデクサーのすべてのカテゴリーを許可",
  "indexerClients.grantAll": "すべてのインデクサーを許可",
  "indexerClients.grantIndexer": "インデクサー",
  "indexerClients.granted": "許可済み",
  "indexerClients.grantAllCategories": "すべてのカテゴリー",
  "indexerClients.enableRequiresKey":
    "このクライアントを有効にする前に、キーをローテーションしてください。",
  "indexerClients.error.enableRequiresKey":
    "このクライアントのキーは失効しています。有効にする前にキーをローテーションしてください。",
  "indexerClients.categories": "許可するカテゴリー",
  "indexerClients.noCategories":
    "カテゴリーが選択されていません。このインデクサーはクライアントに結果を返しません。",
  "indexerClients.save": "クライアントを保存",
  "indexerClients.keyChangeWarning":
    "現在のキーとその取得リンクはすぐに使えなくなります。アクセスを復旧するには、ツールを新しいキーで更新してください。",
  "indexerClients.error.session":
    "インデクサークライアントを管理するには、アカウントでサインインしてください。ローカル IP のログインのスキップはクライアントキーには適用されません。",
  "indexerClients.error.permissions":
    "インデクサークライアントを管理するには、アプリケーションのすべての権限が必要です。",
  "indexerClients.error.key":
    "クライアントキーが無効、失効済み、または無効化されています。",
  "indexerClients.error.unavailable":
    "インデクサークライアントの管理は利用できません。",
  "indexerClients.error.missing":
    "このクライアントはもう存在しません。クライアントの一覧を更新してください。",
  "indexerClients.error.changed":
    "このクライアントは変更されました。保存する前に、クライアントの一覧を更新して開き直してください。",
  "indexerClients.error.name":
    "制御文字を含まない 1～120 バイトのクライアント名を入力してください。",
  "indexerClients.error.grant":
    "既存のインデクサーを個別に 1 回ずつ選択し、有効なカテゴリー制限を指定してください。",
  "indexerClients.error.revision":
    "このクライアントのリビジョンの上限に達しました。",
  "settings.pluginBeta": "ベータ",
  "settings.pluginDeprecated": "非推奨",
  "settings.pluginBlocked": "ブロック済み",
  "settings.pluginBlockedNotRunning": "実行されていません",
  "settings.pluginSource": "ソース",
  "settings.pluginDocs": "ドキュメント",
  "settings.pluginInstallManually": "手動でインストール",
  "settings.pluginManualUploadTitle": "ローカルファイルのアップロード",
  "settings.pluginManualUploadHelp":
    "すばやく試せるように、ローカルでビルドしたプラグインをアップロードします。Scryer は .wasm ファイルと .wasm.zst バンドルを受け付けます。",
  "settings.pluginManualUploadSelect": "プラグインファイルを選択",
  "settings.pluginManualUploadInstall": "ファイルを確認してインストール",
  "settings.pluginManualUploadNoFile":
    "プラグインファイルが選択されていません。",
  "settings.pluginManualUploadFormats": "使用できる形式: .wasm と .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "手動でアップロードするプラグインは .wasm または .wasm.zst ファイルである必要があります。",
  "settings.pluginManualUploadConfirmTitle":
    "ローカルのプラグインファイルをインストールしますか？",
  "settings.pluginManualUploadConfirmDescription":
    "未検証のローカルプラグインのコードを Scryer 内で実行しようとしています。自分でビルドしたファイル、または明示的に信頼できるファイルだけをインストールしてください。",
  "settings.pluginManualUploadConfirmCheckbox":
    "このプラグインが、マニフェストで宣言された権限でカスタムコードを実行することを理解しました。",
  "settings.pluginManualUploadConfirmAction":
    "ローカルプラグインをインストール",
  "settings.pluginManualUploadReplaceTitle":
    "インストール済みのプラグインを置き換えますか？",
  "settings.pluginManualUploadReplaceAction": "プラグインを置き換える",
  "settings.pluginManualRepoTitle": "GitHub リポジトリからインストール",
  "settings.pluginManualRepoHelp":
    "Scryer のプラグインカタログ形式を公開している GitHub のプラグインリポジトリから、未検証のプラグインを直接インストールします。",
  "settings.pluginManualRepoUrl": "GitHub のプラグインリポジトリ",
  "settings.pluginInspectManual": "リポジトリを検査",
  "settings.proxies": "プロキシ",
  "settings.proxyUsername": "ユーザー名",
  "settings.proxyPassword": "パスワード",
  "settings.proxyCredentialsStored": "認証情報あり",
  "settings.proxyCredentialUnchanged": "変更なし",
  "settings.proxyClearCredentials": "保存された認証情報を消去",
  "settings.proxyCredentialsHelp":
    "認証情報は暗号化して保存され、再表示されることはありません。プロキシに不要な場合は両方とも空のままにしてください。",
  "settings.proxyCredentialsStoredHelp":
    "このプロキシには認証情報が保存されています。そのまま残す場合は空欄にし、置き換える場合は新しい値を入力してください。",
  "settings.proxyRemoteDns": "DNS をプロキシで解決",
  "settings.proxyRemoteDnsHelp":
    "DNS をプロキシで解決するのは socks5h の動作です。接続先ホスト名をこのマシンではなくプロキシが解決します。",
  "settings.proxiesHelp":
    "プロキシは、割り当てたインデクサーやダウンロードクライアントの通信を中継します。ソルバーはブラウザーチャレンジに応答し、標準プロキシは HTTP または SOCKS の中継、トンネルは独自の経路を確立します。",
  "settings.proxyFamilySolver": "ソルバー",
  "settings.proxyFamilyStandard": "標準",
  "settings.proxyFamilyTunnel": "トンネル",
  "settings.proxyFamilyOther": "その他",
  "settings.proxyHealth": "状態",
  "settings.proxyLastError": "最後のエラー",
  "settings.proxyHealthHealthy": "正常",
  "settings.proxyHealthUnhealthy": "異常",
  "settings.proxyEmpty": "プロキシが設定されていません。",
  "settings.proxyTest": "テスト",
  "settings.proxyTestTitle": "{{name}} をテスト",
  "settings.proxyTestUrl": "テスト用 URL",
  "settings.proxyTestDescription":
    "保存したプロキシ経由でこの URL を取得し、エンドポイントが報告するパブリック IP を表示します。",
  "settings.proxyTestSolverDescription":
    "ソルバーにこの URL を取得させ、送信元の IP を表示します。取得できるかは確認できますが、チャレンジの解決や、Scryer のほかの通信が使う経路は確認しません。",
  "settings.proxyTestRunning": "外向きの接続をテストしています…",
  "settings.proxyTestExitIp": "プロキシの出口 IP",
  "settings.proxyTestSolverIp": "ソルバーの出口 IP",
  "settings.proxyTestNoIp": "応答に認識できる IP が含まれていませんでした。",
  "settings.proxyTimeout": "タイムアウト",
  "settings.proxyCreateNew": "プロキシを接続",
  "settings.proxyCreate": "プロキシを作成",
  "settings.proxyUpdate": "プロキシを更新",
  "settings.proxyDeleteConfirmDescription":
    "プロキシ {{name}} を削除しますか？",
  "settings.proxyValidation": "名前とベース URL は必須です。",
  "settings.proxyEndpoint": "エンドポイント",
  "settings.proxyEndpointHelp":
    "ssh://ホスト:ポート。省略した場合はポート 22 を使用します。",
  "settings.proxyAssignment": "プロキシ",
  "settings.proxyDirect": "直接接続（プロキシなし）",
  "settings.proxyMissing": "プロキシが見つかりません",
  "settings.proxyMissingHelp": "割り当てられたプロキシが見つかりませんでした。",
  "settings.proxyDisabledHelp": "割り当てられたプロキシは無効です。",
  "settings.proxyDisabledSuffix": "（無効）",
  "settings.proxyClearPassword": "保存済みのパスワードを削除",
  "settings.proxyTunnelAuthHelp":
    "SSH にはユーザー名と Ed25519 または ML-DSA 秘密鍵が必要です。パスワード認証には対応していません。",
  "settings.proxyPrivateKey": "秘密鍵",
  "settings.proxyPrivateKeyHelp":
    "対応している秘密鍵は Ed25519 と ML-DSA (ssh-mldsa44-ed25519) です。`ssh-keygen -t mldsa44-ed25519` (OpenSSH 10.6 以降) または `ssh-keygen -t ed25519` で生成し、OpenSSH 形式の秘密鍵を貼り付けてください。",
  "settings.proxyPrivateKeyStored": "秘密鍵設定済み",
  "settings.proxyPrivateKeyUnchanged":
    "秘密鍵が保存されています。置き換えるには新しい鍵を貼り付けてください。",
  "settings.proxyClearPrivateKey": "保存済みの秘密鍵を削除",
  "settings.proxyPrivateKeyPassphrase": "鍵のパスフレーズ",
  "settings.proxyPrivateKeyPassphraseHelp":
    "秘密鍵がパスフレーズで保護されている場合のみ必要です。",
  "settings.proxyHostKey": "ホスト鍵",
  "settings.proxyHostKeyPinnedAt": "{{time}} に固定しました。",
  "settings.proxyHostKeyUnpinned":
    "まだ固定されていません。最初に接続が成功した時点でサーバーのホスト鍵を固定します。",
  "settings.proxyHostKeyReset": "ホスト鍵をリセット",
  "settings.proxyHostKeyResetDescription":
    "固定済みのホスト鍵を破棄します。次回の接続ではサーバーが提示した鍵をそのまま信頼して固定するため、サーバーの鍵が実際に変わったと分かっている場合のみ実行してください。",
  "settings.proxyValidationTunnelUsername":
    "トンネルにはユーザー名が必要です。",
  "settings.proxyValidationTunnelAuth":
    "SSH トンネルには Ed25519 または ML-DSA 秘密鍵が必要です。",
  "settings.downloadClientProxyHelp":
    "どの種類のプロキシでも割り当てられます。ネイティブクライアントの通信はプラグインが行うものではないため、チャレンジソルバーは効果がありません。",
  "status.proxyCreated": "プロキシを作成しました。",
  "status.proxyUpdated": "プロキシを更新しました。",
  "status.proxyDeleted": "プロキシ {{name}} を削除しました。",
  "status.proxyTestPassed": "プロキシのテストに成功しました。",
  "status.proxyTestFailed": "プロキシのテストに失敗しました。",
  "status.editingProxy": "プロキシ {{name}} を編集しています。",
  "status.proxyHostKeyReset":
    "{{name}} のホスト鍵をリセットしました。次回の接続で再び固定されます。",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://ホスト:ポート。省略するとポート 51820 が使われます。",
  "settings.proxyPrivateKeyHelpWireguard":
    "WireGuard の鍵は 32 バイトの base64 で、`wg genkey` が出力するとおりの形式です（`=` で終わる 44 文字）",
  "settings.proxyPeerPublicKey": "ピアの公開鍵",
  "settings.proxyPeerPublicKeyHelp":
    "サーバーの `[Peer]` セクションにある `PublicKey` の行です。公開鍵は公開情報なので、そのまま全体を表示します。",
  "settings.proxyPresharedKey": "事前共有鍵",
  "settings.proxyPresharedKeyHelp":
    "任意です。サーバーが使用している場合は `PresharedKey` の行を入力します。",
  "settings.proxyPresharedKeyStored": "事前共有鍵あり",
  "settings.proxyPresharedKeyUnchanged":
    "事前共有鍵が保存されています。置き換えるには新しい鍵を貼り付けてください。",
  "settings.proxyClearPresharedKey": "保存された事前共有鍵を消去",
  "settings.proxyTunnelAddresses": "アドレス",
  "settings.proxyTunnelAddressesHelp":
    "`[Interface]` セクションの `Address` の行です（例: 10.6.0.2/32）。1 行に 1 つ、またはカンマ区切りで入力します。",
  "settings.proxyTunnelDnsServers": "DNS サーバー",
  "settings.proxyTunnelDnsServersHelp":
    "トンネル経由で使う任意のリゾルバーです。1 行に 1 つ、またはカンマ区切りで入力します。指定しない場合、宛先は IP アドレスで指定する必要があります。",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "任意です。{{min}} から {{max}} の範囲で指定します。空欄の場合は既定値 {{default}} を使います。",
  "settings.proxyTunnelKeepalive": "キープアライブ",
  "settings.proxyTunnelKeepaliveHelp":
    "任意です（秒）。空欄の場合は既定値 {{default}} を使い、0 を指定するとキープアライブを無効にします。",
  "settings.proxyTunnelPublicKey": "このトンネルの公開鍵",
  "settings.proxyTunnelPublicKeyHelp":
    "この値をサーバーの `[Peer]` セクションに `PublicKey` の行として貼り付けてください。",
  "settings.proxyTunnelPublicKeyPending": "秘密鍵を保存すると生成されます。",
  "settings.proxyTunnelPublicKeyCopy": "コピー",
  "settings.proxyImportConfig": "WireGuard 設定をインポート",
  "settings.proxyImportConfigHelp":
    "VPN プロバイダーから渡された設定全体を貼り付けるか、.conf ファイルを選択すると、下のフィールドが入力されます。各フィールドは 1 行だけの貼り付けにも対応します。",
  "settings.proxyImportConfigApply": "フォームに入力",
  "settings.proxyImportConfigFile": "ファイルを選択",
  "status.proxyImportConfigFilled":
    "WireGuard 設定からフォームに入力しました。",
  "status.proxyImportConfigUnreadable":
    "これは WireGuard の設定ではないようです。",
  "status.proxyImportConfigFirstPeer":
    "ピアが {{count}} 件あります。最初の 1 件だけをインポートしました。",
  "status.proxyImportConfigIgnored":
    "{{keys}} は無視しました。トンネルプロキシでは使用しません。",
  "settings.proxyValidationWireguardPrivateKey":
    "WireGuard には秘密鍵が必要です。",
  "settings.proxyValidationWireguardPeerPublicKey":
    "WireGuard にはピアの公開鍵が必要です。",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard には少なくとも 1 つのインターフェイスアドレスが必要です（例: 10.6.0.2/32）。",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}} は WireGuard の鍵の形式ではありません。鍵は 32 バイトの base64 で、`wg genkey` が出力するとおりの形式です（`=` で終わる 44 文字）。",
  "settings.proxyValidationWireguardMtu":
    "トンネルの MTU は {{min}} から {{max}} の範囲で指定してください。",
  "settings.proxyValidationWireguardKeepalive":
    "キープアライブは秒単位の整数で、0 を指定すると無効になります。",
  "status.proxyTunnelPublicKeyCopied": "公開鍵をコピーしました。",
  "settings.qualityProfiles": "品質プロファイル",
  "settings.downloadClients": "ダウンロードクライアント",
  "settings.mediaServers": "メディアサーバー",
  "settings.downloadClientRouting": "ダウンロードクライアントルーティング",
  "settings.indexerRouting": "インデクサールーティング",
  "settings.moviesSettings": "映画設定",
  "settings.seriesSettings": "シリーズ設定",
  "settings.animeSettings": "アニメ設定",
  "facetSettings.general": "一般",
  "facetSettings.quality": "品質",
  "facetSettings.renaming": "リネーム",
  "facetSettings.routing": "ルーティング",
  "facetSettings.scoringPersona": "スコアリングペルソナ",
  "facetSettings.scoringPersonaOverrideLabel": "ペルソナの上書き",
  "facetSettings.scoringPersonaUseDefault": "プロファイルのデフォルトを使用",
  "facetSettings.scoringBehavior": "スコアリング動作",
  "facetSettings.scoringBehaviorHint":
    "検索時のリリーススコアリング方法です。ペルソナにより決定されます。詳細な制御は品質プロファイルを編集してください。",
  "persona.trait.balanced.source":
    "ソース: 標準的な優先度 (BluRay > WEB-DL > WeRip)",
  "persona.trait.balanced.audio":
    "オーディオ: バランスの取れたコーデック重み付け",
  "persona.trait.balanced.x265": "x265: 4K未満では減点",
  "persona.trait.balanced.size": "ファイルサイズ: 大きすぎるファイルを減点",
  "persona.trait.balanced.remux": "Remux: デフォルトでは優先しない",
  "persona.trait.balanced.hdr": "HDR: Dolby VisionとHDR10に加点",
  "persona.trait.audiophile.source": "ソース: BluRayを強く優先",
  "persona.trait.audiophile.audio":
    "オーディオ: ロスレスコーデックを高く重み付け (TrueHD, DTS-X, FLAC)",
  "persona.trait.audiophile.x265": "x265: 4K未満で大きく減点",
  "persona.trait.audiophile.size": "ファイルサイズ: 大きいファイルを優先",
  "persona.trait.audiophile.remux": "Remux: 非常に高い加点",
  "persona.trait.audiophile.hdr": "HDR: Dolby Visionを高く加点",
  "persona.trait.efficient.source": "ソース: WEB-DLとWEB-Ripを優先",
  "persona.trait.efficient.audio":
    "オーディオ: ロッシーコーデック許容 (DDP優先)",
  "persona.trait.efficient.x265": "x265: 全解像度で加点",
  "persona.trait.efficient.size":
    "ファイルサイズ: コンパクトなエンコードを優先、大きすぎるファイルを大きく減点",
  "persona.trait.efficient.remux": "Remux: 優先しない",
  "persona.trait.efficient.hdr": "HDR: 標準",
  "persona.trait.compatible.source": "ソース: WEB-DLを優先",
  "persona.trait.compatible.audio":
    "オーディオ: 幅広いデバイスサポートのためDDPとAACを優先",
  "persona.trait.compatible.x265": "x265: H.264をH.265より優先",
  "persona.trait.compatible.size": "ファイルサイズ: 大きすぎるファイルを減点",
  "persona.trait.compatible.remux": "Remux: 優先しない",
  "persona.trait.compatible.hdr": "HDR: Dolby Vision減点 (互換性リスク)",
  "settings.moviesLibrarySettings": "映画メディア設定",
  "settings.seriesLibrarySettings": "シリーズメディア設定",
  "libraryFilter.all": "すべてのライブラリ",
  "libraryFilter.selectedCount": "{{count}}件のライブラリ",
  "settings.librariesLabel": "ライブラリ",
  "settings.libraryNameLabel": "ライブラリ名",
  "settings.libraryNamePlaceholder": "キッズ",
  "settings.libraryNewButton": "新しいライブラリ",
  "settings.librarySaveAndScanButton": "保存してスキャン",
  "settings.librarySaveOnlyButton": "保存のみ",
  "settings.libraryDeleteButton": "ライブラリを削除",
  "settings.libraryDeleteConfirm":
    "{{name}} を削除しますか？ディスク上のメディアファイルは削除されません。",
  "settings.libraryRemoveRootsTitle": "ルートフォルダーを削除",
  "settings.libraryRemoveRootsConfirm":
    "{{paths}} を削除すると、その配下のすべてのタイトルもカタログから削除されます。ディスク上のメディアファイルは削除されません。",
  "settings.libraryRemoveRootsEntry": "{{path}}（{{count}} 件のタイトル）",
  "settings.libraryRemoveRootsEntry.one": "{{path}}（{{count}} 件のタイトル）",
  "settings.libraryRootsRemovedTitles":
    "ライブラリを保存しました。カタログから削除されたタイトル: {{count}}。",
  "settings.libraryEmpty": "利用できるライブラリがありません。",
  "settings.libraryCreated": "ライブラリを作成しました。",
  "settings.librarySaved": "ライブラリを保存しました。",
  "settings.libraryDeleted": "ライブラリを削除しました。",
  "settings.librarySaveFailed": "ライブラリを保存できませんでした。",
  "settings.libraryDeleteFailed": "ライブラリを削除できませんでした。",
  "settings.libraryDeleteQueued":
    "ライブラリを削除しています。タイトルが削除されるまで一覧に表示されます。",
  "settings.libraryDeleteProgressClearing":
    "タイトルの記録を消去しています: {{processed}} / {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "タイトルを削除しています: {{processed}} / {{total}}",
  "settings.librarySettingsLoadFailed":
    "ライブラリの設定を読み込めませんでした。",
  "settings.libraryRequiredAudioLabel": "必須の音声",
  "settings.libraryEffectiveAudio": "適用値: {{value}}",
  "settings.libraryEffectiveValue": "適用値: {{value}}",
  "settings.searchLanguages": "リリース検索の言語",
  "settings.searchLanguagesHelp":
    "追加で検索するリリース名を順番に指定します。自動検索ではこれらに順に切り替え、インタラクティブ検索ではすべてを試します。",
  "settings.searchAliases": "カスタムのリリース名",
  "settings.searchAliasesHelp": "名前はセミコロンで区切ります",
  "settings.libraryMetadataLanguageLabel": "メタデータの言語",
  "settings.libraryEffectiveMetadataLanguage": "適用値: {{value}}",
  "settings.librarySeasonFoldersLabel": "シーズンフォルダー",
  "settings.libraryEffectiveSeasonFolders": "適用値: {{value}}",
  "settings.libraryInheritGlobal": "全体のデフォルトを継承",
  "settings.useSeasonFoldersLabel": "シーズンフォルダーを使用",
  "settings.useSeasonFoldersHelp":
    "エピソードのファイルを、シーズンまたはスペシャルのフォルダーに配置します。",
  "settings.libraryQualityProfileLabel": "品質プロファイル",
  "settings.libraryRequestQualityProfilesLabel": "リクエスト用プロファイル",
  "settings.libraryRequestQualityProfilesHelp":
    "空のままにすると、リクエストではライブラリの品質プロファイルを使用します。",
  "settings.libraryInheritFacet": "カタログのデフォルトを継承",
  "settings.libraryCustomRouting": "ライブラリのカスタムルーティング",
  "settings.libraryEffectiveProfile": "適用値: {{value}}",
  "settings.libraryScoringPersonaLabel": "スコアリングのペルソナ",
  "settings.libraryEffectivePersona": "適用値: {{value}}",
  "settings.rootFoldersLabel": "ルートフォルダ",
  "settings.rootFoldersEmpty":
    "ルートフォルダが設定されていません。少なくとも1つのパスを追加してください。",
  "settings.rootFoldersHelp":
    "ルートフォルダはメディアが保存される最上位ディレクトリです。スター付きのフォルダが新しいタイトルのデフォルトです。",
  "settings.rootFolderAdd": "ルートフォルダを追加",
  "settings.rootFolderEdit": "ルートフォルダを編集",
  "settings.rootFolderConflict":
    "このルートフォルダはすでに {{libraries}} で使われています。",
  "settings.rootFolderSetDefault": "デフォルトに設定",
  "settings.rootFolderInvalid": "無効",
  "settings.rootFolderInvalidTooltip":
    "Scryer はホストからこのルートフォルダーを参照できませんでした。",
  "settings.rootFolderValidationUnavailable":
    "ルートフォルダーの検証は一時的に利用できません。保存済みのパスは無効としてマークされていません。",
  "settings.unsavedLibraryChangesTitle": "保存されていないライブラリの変更",
  "settings.unsavedLibraryChangesConfirm":
    "保存されていないライブラリの変更を破棄して、このページを離れますか？",
  "settings.libraryScanTitle": "ライブラリスキャン",
  "settings.libraryScanButton": "ライブラリをスキャン",
  "settings.libraryScanRunning": "ライブラリスキャン中…",
  "settings.libraryScanSummary":
    "{{matched}}件一致、{{imported}}件インポート、{{skipped}}件スキップ、{{unmatched}}件未一致。",
  "settings.libraryScanFailed": "ライブラリスキャンに失敗しました。",
  "settings.libraryScanCancel": "キャンセル",
  "settings.libraryScanRunInBackground": "バックグラウンドで実行",
  "settings.libraryScanCancelFailed":
    "ライブラリスキャンのキャンセルに失敗しました。",
  "settings.libraryScanCanceledSummary":
    "ライブラリのスキャンがキャンセルされました。{{matched}}件一致、{{imported}}件インポート、{{skipped}}件スキップ、{{unmatched}}件未一致。",
  "settings.libraryScanToastTitle": "{{facet}} ライブラリスキャン",
  "settings.libraryScanDiscovering": "タイトルを検出中…",
  "settings.libraryScanProgressPending": "検出待機中…",
  "settings.libraryScanProgressCalculatingTotal": "合計を計算中…",
  "settings.libraryScanProgressScannedCount": "{{count}}件スキャン済み",
  "settings.libraryScanTitleMatch": "タイトル照合",
  "settings.libraryScanFilesScanned": "メディア解析",
  "settings.libraryScanNoTitleMatchNeeded": "タイトル照合は不要です",
  "settings.libraryScanNoFilesToScan": "メディア解析は不要です",
  "settings.libraryScanAlreadyRunning":
    "{{facet}} ライブラリ スキャンはすでに実行中です。",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "settings.libraryScanScanningSubtitle":
    "{{count}} 件のタイトルが見つかりました · メディアを解析しています…",
  "settings.libraryScanDoneSubtitle": "スキャン完了 · {{count}} 件のタイトル",
  "settings.libraryScanIssuesSubtitle":
    "問題ありで完了 · {{count}} 件のタイトル",
  "settings.libraryScanFailedSubtitle": "スキャンに失敗しました",
  "settings.libraryScanCanceledSubtitle": "スキャンをキャンセルしました",
  "settings.libraryScanBadgeDone": "完了",
  "settings.libraryScanBadgeReview": "要確認",
  "settings.libraryScanBadgeFailed": "失敗",
  "settings.libraryScanBadgeCanceled": "キャンセル",
  "settings.libraryScanViewTitles": "{{count}} 件のタイトルを表示",
  "settings.libraryScanReviewUnmatched": "未一致の {{count}} 件を確認",
  "jobs.title": "ジョブ",
  "jobs.schedule": "スケジュール",
  "jobs.never": "一度もない",
  "jobs.runSummaryCompleted": "完了",
  "jobs.runSummaryRunning": "実行中",
  "jobs.recentRuns": "最近の実行",
  "jobs.loadingRecentRuns": "最近のランを読み込み中…",
  "jobs.noRunsYet": "まだ実行履歴はありません。",
  "jobs.healthCheckIssues": "ヘルスチェックの問題",
  "jobs.fullHashBackfillFailures": "ハッシュを計算できなかったファイル",
  "jobs.fullHashBackfillFailuresMore": "…ほか {{count}} 件（非表示）",
  "jobs.nextRunPrefix": "次回実行: {{value}}",
  "jobs.nothingToDo": "処理対象なし（{{value}} を確認）",
  "jobs.startedAt": "開始 {{value}}",
  "activity.jobs.queuedAt": "キュー追加 {{value}}",
  "jobs.completedAt": "完了 {{value}}",
  "jobs.failedToTrigger": "ジョブを実行できませんでした",
  "jobs.column.name": "名前",
  "jobs.column.schedule": "スケジュール",
  "jobs.column.nextRun": "次回実行",
  "jobs.column.lastRun": "前回実行",
  "jobs.column.status": "状態",
  "jobs.action.run": "実行",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "このスケジュールは無効になったため、スクリプトはこのスケジュールでは実行されません。スクリプトを編集して新しいスケジュールを選択してください。",
  "jobs.scheduleReason.unknown":
    "このスケジュールを評価できないため、スクリプトはこのスケジュールでは実行されません。",
  "jobs.action.runNow": "今すぐ実行",
  "jobs.cancelSearchRequested":
    "キャンセルを要求しました。現在の検索ステップが終了すると、残りのステップは停止します。",
  "jobs.cancelSearchNotRunning": "この検索はすでに実行されていません。",
  "jobs.cancelSearchFailed": "検索をキャンセルできませんでした。",
  "jobs.action.runArtworkNow": "今すぐ実行（スケジュールを無視）",
  "jobs.status.idle": "待機中",
  "jobs.status.queued": "キュー済み",
  "jobs.status.discovering": "検出中",
  "jobs.status.running": "実行中",
  "jobs.status.completed": "完了",
  "jobs.status.warning": "警告",
  "jobs.status.failed": "失敗",
  "jobs.status.paused": "一時停止中",
  "jobs.status.cancelling": "キャンセル中",
  "jobs.status.cancelled": "キャンセル済み",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "{{workspaces}} 個のダウンロード作業領域に、展開済みアーカイブが {{bytes}} バイトあります",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "{{blocked}} 件のダウンロードは毎回展開に失敗しました。もう一度試すにはインポートを再試行してください",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "ライブラリのルートの .scry-ex フォルダーにある {{unmarked}} 個の項目は Scryer が作成したものではないため、そのまま残しています",
  "jobs.healthCheckReason.WEAVER_LINK_ENDED":
    "Weaver が接続を終了した Weaver ダウンロードクライアント: {{clients}}。",
  "jobs.healthCheckReason.WEAVER_LINK_CLIENT_REJECTED":
    "Weaver が Scryer を認識しなくなった Weaver ダウンロードクライアント: {{clients}}。",
  "jobs.healthCheckReason.WEAVER_LINK_ADDRESS_CHANGED":
    "接続したものとは別の Weaver を指している Weaver ダウンロードクライアント: {{clients}}。",
  "jobs.healthCheckReason.CATALOG_FACET_UNREADABLE":
    "このバージョンの Scryer では読み取れないメディアタイプのタイトルが {{titles}} 件、ライブラリが {{libraries}} 件あります。これらには何も処理を行わず、ファイルはそのまま残しています。",
  "jobs.triggerSource.manual": "手動",
  "jobs.triggerSource.scheduledStartup": "起動時スケジュール",
  "jobs.triggerSource.scheduledInterval": "定期実行",
  "jobs.triggerSource.scheduledDaily": "毎日のスケジュール",
  "jobs.triggerSource.systemInternal": "システム内部",
  "jobs.triggerSource.rule": "ルール",
  "jobs.triggerSource.qualityProfile": "品質プロファイル",
  "jobs.builtin.title": "ジョブのスケジュール",
  "jobs.custom.title": "あなたのジョブ",
  "jobs.custom.description":
    "スケジュールまたは必要に応じて実行するスクリプトです。",
  "jobs.custom.add": "ジョブを追加",
  "jobs.custom.addTitle": "ジョブを追加",
  "jobs.custom.editTitle": "ジョブを編集",
  "jobs.custom.editorDescription":
    "スクリプトを書くか、ディスク上のスクリプトを指定して、実行するタイミングを選択します。",
  "jobs.custom.empty":
    "ジョブはまだありません。スクリプトを追加すると、スケジュールに従って実行できます。",
  "jobs.custom.edit": "ジョブを編集",
  "jobs.custom.enable": "ジョブを有効にする",
  "jobs.custom.disable": "ジョブを無効にする",
  "jobs.custom.disabled": "無効",
  "jobs.custom.delete": "ジョブを削除",
  "jobs.custom.capturedOutput": "記録された出力",
  "jobs.custom.noOutput": "出力が記録された実行はまだありません。",
  "jobs.custom.started": "開始",
  "jobs.custom.duration": "所要時間",
  "jobs.custom.exitCode": "終了コード",
  "deletePreview.counting": "削除するファイルを数えています...",
  "deletePreview.error": "削除プレビューを準備できません。",
  "deletePreview.folderUnknown":
    "このタイトルのファイルがどのフォルダーにあるか判別できないため、ディスクからは何も削除しません。",
  "deletePreview.removeFromCatalogOnly": "カタログからのみ削除",
  "deletePreview.files": "ファイル",
  "deletePreview.media": "メディア",
  "deletePreview.subtitles": "字幕",
  "deletePreview.images": "画像",
  "deletePreview.other": "他の",
  "deletePreview.folders": "フォルダー",
  "deletePreview.samplePaths": "サンプルパス",
  "deletePreview.movedToRecycleBin": "ごみ箱に移動: {{count}}",
  "deletePreview.missingOnDisk":
    "カタログにあるがディスク上に存在しない: {{count}}",
  "deletePreview.confirmPrompt": "「DELETE」と入力して削除を確認します。",
  "deletePreview.linkedFilm.heading":
    "この映画ファイルは {{names}} と共有されています。",
  "deletePreview.linkedFilm.anotherTitle": "別のタイトル",
  "deletePreview.linkedFilm.thisNameOnly": "この名前だけを削除",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} は名前を保持し、ファイルはディスクに残ります。",
  "deletePreview.linkedFilm.bothNames": "両方の名前を削除",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "{{names}} の映画ファイルも削除します（タイトルはライブラリに残ります）。ファイルはディスクから削除されます。",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "{{names}} の映画ファイルも削除します。両方のタイトルは残ります。",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · ファイル数：{{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "もう一方のタイトルの名前は削除できないため、このタイトルの名前だけを削除できます。",
  "deletePreview.linkedFilm.outsideSelection":
    "この選択範囲外の {{count}} 件のタイトル",
  "title.filmLink.linked":
    "両方のタイトルがディスク上の 1 つのファイルを共有しています。",
  "title.filmLink.broken":
    "これらのタイトルはディスク上の 1 つのファイルを共有しなくなりました。",
  "title.filmLink.none":
    "各タイトルがディスク上に独自のファイルを持っています。",
  "title.filmLink.link": "1 つのファイルを共有",
  "title.filmLink.unlink": "共有を停止",
  "title.filmLink.linkedStatus":
    "2 つのタイトルが 1 つのファイルを共有するようになりました。",
  "title.filmLink.unlinkedStatus":
    "2 つのタイトルはファイルを共有しなくなりました。両方の名前は残ります。",
  "title.filmLink.addRefused":
    "映画は追加されましたが、ファイルは共有されませんでした: {{reason}}",
  "title.filmLink.addHeading": "ディスク上の既存のファイルを共有",
  "title.filmLink.addNone": "ファイルを共有しない",
  "title.filmLink.addShareWith": "{{name}} がすでに持っているファイルを共有",
  "title.filmLink.addShareHint":
    "ディスク上の 1 つのファイルで両方のタイトルに対応します。",
  "error.reason.FILM_LINK_NOT_SAME_FILM":
    "この映画は、シリーズの映画が指定する作品ではありません。",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "これらのタイトルのいずれかは、すでにこの作品の別の項目と組になっています。",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES":
    "両方のタイトルがすでに独自のファイルを持っています。",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "タイトルにこの作品のファイルが複数あるため、どれを共有するか判断できません。",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "2 つのタイトルは別のボリュームにあり、1 つのファイルを共有できません。",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "これらのタイトルを保持するディスクでは、1 つのファイルを 2 つの名前で共有できません。",
  "error.reason.FILM_LINK_UNVERIFIABLE":
    "共有したファイルを確認できなかったため、再び削除されました。",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "共有するファイルが使う名前を、別のファイルがすでに使っています。",
  "error.reason.FILM_LINK_PLACEMENT_FAILED": "ファイルを共有できませんでした。",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "ファイルはディスク上で共有されましたが、記録を保存できませんでした。新しい名前はそのまま残っています。",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "もう一方のタイトルの品質プロファイルがこのファイルを受け入れなかったため、そのタイトルは独自のファイルを維持しました。",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "もう一方のタイトルのメディアタイプがオフになっているため、そのファイルはそのまま残されました。",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "一方のタイトルが別のボリュームに移動したため、2 つはファイルを共有しなくなりました。",
  "error.reason.FILM_LINK_NOT_SHARED":
    "2 つの名前は同じファイルを保持しなくなりました。",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "この名前だけを削除するか、両方の名前を削除するかを選択してください。",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "両方の名前を削除するには、もう一方のタイトルを管理する権限も必要です。",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "最初の名前は削除されましたが、もう一方のタイトルのファイルは残されました。",
  "settings.movieSettingsSaved": "映画設定を保存しました。",
  "settings.seriesSettingsSaved": "シリーズ設定を保存しました。",
  "settings.qualityProfileSection": "品質プロファイル",
  "settings.qualityProfileGlobalLabel":
    "デフォルト品質プロファイル（グローバル）",
  "settings.qualityProfileNameRequired": "品質プロファイル名は必須です。",
  "settings.qualityProfileNameDuplicate":
    "品質プロファイルの名前は一意である必要があります。",
  "settings.qualityProfileGlobalHelp":
    "カテゴリで個別に指定されていない場合に使用されます。",
  "settings.qualityProfileOverrideLabel": "{{category}} 品質オーバーライド",
  "settings.qualityProfileOverridesLabel":
    "カテゴリ別品質プロファイルオーバーライド",
  "settings.qualityProfileOverrideHelp":
    "このコンテンツカテゴリのグローバルデフォルトに戻すには継承を使用してください。",
  "settings.qualityProfileInheritLabel": "グローバルから継承",
  "settings.qualityProfileInheritNamed": "グローバルから継承（{{name}}）",
  "settings.qualityProfileCatalogInvalid":
    "品質プロファイルカタログが有効なJSONではありません。",
  "settings.qualityProfileUnknown": "不明な品質プロファイル ID「{{id}}」。",
  "settings.qualitySettingsSaved": "品質設定を保存しました。",
  "settings.audioLanguagePreferences": "オーディオ言語の優先設定",
  "settings.audioLanguagePreferencesInfo":
    "リリースを除外せずにオーディオ言語で順位付けします。必須言語と異なり、これらの言語を含まないリリースも、より良いものがなければ取得され、より良いものが見つかった時点で置き換えられます。",
  "settings.libraryAudioLanguagePreferencesHelp":
    "このライブラリ独自の値です。リストを空にするか継承を選ぶと、カタログの既定値が使われます。",
  "settings.audioPreferredLanguages": "優先言語",
  "settings.audioPreferredLanguagesHint":
    "優先度の高い順に並べます。1番目の言語を含むリリースは、2番目の言語だけを含むリリースより上位になります。どれも含まないファイルはアップグレード対象のままです。",
  "settings.audioPreferredMoveUp": "{{language}} を上へ移動",
  "settings.audioPreferredMoveDown": "{{language}} を下へ移動",
  "settings.audioOptionalLanguages": "任意の言語",
  "settings.audioOptionalLanguagesHint":
    "あれば望ましい言語です。同じ品質のリリースの中では、これらの言語を多く含むものが優先されます。",
  "settings.audioOptionalKeepSearching": "任意の言語を探し続ける",
  "settings.audioOptionalKeepSearchingHint":
    "オンにすると、任意の言語が欠けているファイルはアップグレード対象のままになります。オフの場合、そのようなリリースが見つかれば置き換えますが、検索はしません。",
  "settings.downloadClientRoutingSaved":
    "ダウンロードクライアントルーティングを保存しました。",
  "settings.downloadClientRoutingSavedFor":
    "「{{name}}」に保存されたクライアント ルーティングをダウンロードします。",
  "settings.delayProfiles": "遅延プロファイル",
  "settings.acquisition": "取得",
  "settings.acquisitionSaved": "取得設定を保存しました。",
  "settings.acquisitionEnabled": "自動取得",
  "settings.acquisitionEnabledHelp":
    "インデクサーで不足しているアイテムやアップグレードできるアイテムを検索し、RSS フィードを追跡し、失敗したダウンロードを処理します。オフの場合、Scryer は指示されたときだけ検索します。",
  "qualityProfile.minUpgradeScoreDelta": "同一ティア内の最小スコア差",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "同じ品質ティアのリリースは、現在のファイルのスコアを少なくともこの値だけ上回る必要があります。",
  "qualityProfile.minMissingEpisodesForPack":
    "パックに必要な欠落エピソード数の最小値",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "シーズン内でこの数以上のエピソードが欠落している場合にのみ、シーズンパックを検索します。既定値は 2。1 にすると、欠落エピソード 1 件の自動検索でもパックを取得でき、既に所有しているエピソードがダウンロードされることがあります。",
  "qualityProfile.minMissingPercentForSeriesPack":
    "マルチシーズンパックに必要な欠落エピソードの最小割合（%）",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "シリーズのエピソードのうちこの割合を超えて欠落している場合にのみ、マルチシーズンパックを検討します。既定値は 30。0 では欠落エピソードが 1 件でもあれば対象となり、100 ではマルチシーズンパックは取得されません。",
  "settings.acquisitionConvergence": "検索スケジュール",
  "settings.acquisitionPollIntervalSeconds": "ダウンロード確認の間隔",
  "settings.acquisitionPollIntervalSecondsHelp":
    "失敗したダウンロードがないか、ダウンロードクライアントを確認する頻度です。変更は Scryer の再起動後に反映されます。",
  "settings.acquisitionWalkIntervalSeconds": "ライブラリ検索の間隔",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Scryer が不足しているアイテムやアップグレードできるアイテムを確認し、その一部を検索する頻度です。タイトルの追加や品質プロファイルの変更をすると、すぐに検索が始まります。",
  "settings.acquisitionWalkIntensity": "検索の強さ",
  "settings.acquisitionWalkIntensityHelp":
    "ライブラリ検索がマシンをどれだけ使ってよいかです。標準は、求めるアイテムが 10,000 件を超えると控えめに切り替わります。積極的は切り替わりません。",
  "settings.acquisitionWalkIntensity.QUIET":
    "控えめ: 時間の約 10 分の 1、一度に 1 タイトル",
  "settings.acquisitionWalkIntensity.NORMAL":
    "標準: 時間の約 5 分の 1、一度に 2 タイトル",
  "settings.acquisitionWalkIntensity.EAGER":
    "積極的: 時間の約半分、一度に 4 タイトル",
  "settings.acquisitionMaxScopesPerCycle": "1 回の検索で確認するアイテム数",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "1 回のライブラリ検索で確認する、求めるアイテムの最大数です。実際に送信される検索の数はインデクサーのレート制限で決まります。",
  "settings.stalledTorrentRecovery": "停滞した torrent の復旧",
  "settings.stalledTorrentRecoveryHelp":
    "Scryer が取得した torrent が下で設定した時間にわたって何もダウンロードしない場合、Scryer はそれを失敗として扱い、そのリリースをブロックリストに追加して別のリリースを探します。ダウンロードクライアントの「失敗時に削除」設定がオンの場合、torrent は途中までのデータとともに削除されます。ただし、シードプロファイルが削除しない設定の場合や、クライアントがその torrent をプライベートと報告している場合は削除されません。",
  "settings.stalledTorrentTimeout": "torrent を失敗とするまでの時間",
  "settings.stalledTorrentTimeoutHelp":
    "ダウンロードがまったく進まない時間です。1〜720 時間で指定します。",
  "settings.acquisitionReconvergeDays": "再検索までの日数",
  "settings.acquisitionReconvergeDaysHelp":
    "アイテムをすべてのインデクサーで検索した後は、RSS フィードが新しいリリースを監視します。フィードが何かを見逃した場合に備えて、それでも再検索するまでの日数を設定します。0 でオフになります。",
  "settings.movieAvailability": "映画の公開状況",
  "settings.libraryMovieAvailabilityDescription":
    "このライブラリについて、映画のメディアタイプの公開状況の設定を上書きします。各映画で独自の最低公開状況を設定することもできます。",
  "settings.movieAvailabilityFacetDescription":
    "自動検索が映画を探し始めるタイミングです。映画ライブラリごとにこれらの設定を上書きでき、各映画で独自の最低公開状況を設定することもできます。",
  "settings.movieDefaultAvailability": "デフォルトの最低公開状況",
  "settings.movieDefaultAvailabilityHelp":
    "独自の最低公開状況を設定していないすべての映画に適用されます。",
  "settings.movieReleaseMarket": "公開地域",
  "settings.movieReleaseMarketHelp":
    "劇場公開日、デジタル配信日、パッケージ発売日の選択に使う ISO-3166 の 2 文字の国コードです。",
  "settings.movieAvailabilityDelay": "公開状況のオフセット（日）",
  "settings.movieAvailabilityDelayHelp":
    "負の値にすると早めに取得し、正の値にすると遅らせます。0 の場合は公開日に開始します。",
  "settings.movieAvailabilityStatus.available": "公開済み",
  "settings.movieAvailabilityStatus.waiting": "待機中",
  "settings.movieAvailabilityStatus.unknown": "不明",
  "settings.movieAvailability.known": "確定日",
  "settings.movieAvailability.estimated": "推定日",
  "settings.movieAvailability.reason.available":
    "選択したしきい値に達しています。",
  "settings.movieAvailability.reason.release_dates_unknown":
    "公開日はまだわかっていません。",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "選択した地域の日付を更新しています。",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "劇場公開日は不明です。",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "デジタル配信日またはパッケージ発売日は不明です。",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "判明しているホームリリース日を読み取れませんでした。",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "いずれかの地域で最も早いデジタル配信またはパッケージ発売から推定しました。",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "いずれかの地域で最も早い劇場公開の 90 日後と推定しました。",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "いずれかの地域で最も早い劇場公開から推定しました。",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "いずれかの地域で最も早いホームリリースから推定しました。",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "公開日を待っています。",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "適用される公開日が範囲外です。",
  "settings.delayProfileExisting": "既存の遅延プロファイル",
  "settings.delayProfileNone":
    "遅延プロファイルが設定されていません。リリースは即座に取得されます。",
  "settings.delayProfileCreate": "プロファイル作成",
  "settings.delayProfileCreateNew": "新しい遅延プロファイルを作成",
  "settings.delayProfileEdit": "プロファイル編集",
  "settings.delayProfileConfirmDiscardTitle":
    "現在の遅延プロファイルの編集を破棄しますか？",
  "settings.delayProfileConfirmDiscardDescription":
    "現在の遅延プロファイルの編集内容は失われます。",
  "settings.delayProfileDeleteConfirm": "この遅延プロファイルを削除しますか？",
  "settings.delayProfileNameLabel": "名前",
  "settings.delayProfileNamePlaceholder": "例: より良い品質を待つ",
  "settings.delayProfileNameRequired": "遅延プロファイル名は必須です。",
  "settings.delayProfileUsenetDelay": "Usenet 遅延（分）",
  "settings.delayProfileUsenetDelayHelp":
    "Usenet リリースを取得前に保留する時間です。0 = 即座に取得。",
  "settings.delayProfileTorrentDelay": "Torrent 遅延（分）",
  "settings.delayProfileTorrentDelayHelp":
    "Torrent リリースを取得前に保留する時間です。0 = 即座に取得。",
  "settings.delayProfileProtocolModeLabel": "プロトコルモード",
  "settings.delayProfileProtocolModeHelp":
    "遅延はインデクサーがリリースを公開した時点から計測されます。優先プロトコルは同等のリリースから選択し、バイパスの適用可否を決定します。",
  "settings.delayProfileProtocolMode.preferUsenet": "Usenet を優先",
  "settings.delayProfileProtocolMode.preferTorrent": "Torrent を優先",
  "settings.delayProfileProtocolMode.onlyUsenet": "Usenet のみ",
  "settings.delayProfileProtocolMode.onlyTorrent": "Torrent のみ",
  "settings.delayProfileMinAge": "最小経過時間（分）",
  "settings.delayProfileMinAgeHelp":
    "Usenet のみ。ハードゲート — これより新しいリリースはスコアに関係なく保留されます。不完全な NZB の取得を防ぎます。0 = 無効。",
  "settings.delayProfileBypassLabel": "バイパススコア閾値",
  "settings.delayProfileBypassPlaceholder": "バイパスしない場合は空欄",
  "settings.delayProfileBypassHelp":
    "優先プロトコルのリリーススコアがこの閾値以上の場合、遅延に関係なく即座に取得します。",
  "settings.delayProfileBypassHighestQualityLabel":
    "最高品質では遅延をバイパス",
  "settings.delayProfileBypassHighestQualityHelp":
    "優先プロトコルの場合、対象の最高品質リリースを直ちに取得します。",
  "settings.delayProfileFacetsLabel": "適用対象",
  "settings.delayProfileFacetsHelp":
    "このプロファイルが適用されるコンテンツタイプです。すべてチェックを外すとすべてのタイプに適用されます。",
  "settings.delayProfileLibrariesLabel": "ライブラリ",
  "settings.delayProfileLibrariesHelp":
    "このプロファイルを適用するライブラリ。すべて選択したままにすると、すべてのライブラリに適用されます。プロファイルの最後のライブラリを削除すると、プロファイルは無効になります。",
  "settings.delayProfileUnknownLibrary": "不明なライブラリ",
  "settings.delayProfileAllFacets": "すべて",
  "settings.delayProfileTagsLabel": "タグ",
  "settings.delayProfileTagsPlaceholder":
    "カンマ区切りのタグ（空欄=デフォルト全体適用）",
  "settings.delayProfileTagsHelp":
    "タグでタイトルをマッチングします。空欄の場合、このプロファイルがデフォルトの全体適用になります。",
  "settings.delayProfilePriorityLabel": "優先度",
  "settings.delayProfilePriorityHelp":
    "小さい数字 = 高い優先度。最初にマッチしたプロファイルが適用されます。",
  "settings.delayProfileEnabledLabel": "有効",
  "settings.delayProfilesSaved": "遅延プロファイルを保存しました。",
  "settings.delayProfileSaveError": "遅延プロファイルの保存に失敗しました。",
  "settings.seedingProfiles": "シードプロファイル",
  "settings.seedingProfileExisting": "既存のシードプロファイル",
  "settings.seedingProfileNone":
    "シードプロファイルが設定されていません。トレントは Scryer のシード目標なしで取得され、ダウンロードクライアント自体の制限に従います。",
  "settings.seedingProfileCreate": "プロファイルを作成",
  "settings.seedingProfileCreateNew": "新しいシードプロファイルを作成",
  "settings.seedingProfileEdit": "プロファイルを編集",
  "settings.seedingProfileConfirmDiscardTitle":
    "現在のシードプロファイルの編集を破棄しますか？",
  "settings.seedingProfileConfirmDiscardDescription":
    "現在のシードプロファイルの編集内容は失われます。",
  "settings.seedingProfileDeleteConfirm":
    "このシードプロファイルを削除しますか？",
  "settings.seedingProfileNameLabel": "名前",
  "settings.seedingProfileNamePlaceholder":
    "例: プライベートトラッカー — 比率 1.0",
  "settings.seedingProfileGoalPlaceholder":
    "空のままにするとクライアント自体の制限を使用します",
  "settings.seedingProfileRatioLabel": "比率",
  "settings.seedingProfileRatioHelp":
    "この共有比率に達したらシードを停止します。シードの義務がない場合は 0.00 を入力してください。尊重するトラッカーの最低値によって引き上げられることがあります。空の場合はダウンロードクライアント自体の制限に従います。",
  "settings.seedingProfileNameRequired":
    "このプロファイルの名前を入力してください。",
  "settings.seedingProfileRatioInvalid":
    "0 以上の数値を入力するか、空のままにしてください。",
  "settings.seedingProfileDurationInvalid":
    "90m、36h、1d 12h、2w のような期間を入力するか、空のままにしてください。",
  "settings.seedingProfileMinimumSeedersInvalid":
    "0 以上の整数を入力するか、空のままにしてください。",
  "settings.seedingProfileSeedTimeFormatHint":
    "90m、36h、1d 12h、2w のような期間です。数値だけの場合は分として扱います。",
  "settings.seedingProfileSeedTimeLabel": "シード時間",
  "settings.seedingProfileMinimumSeedersLabel": "最小シーダー数",
  "settings.seedingProfileMinimumSeedersHelp":
    "このプロファイルを使うインデクサーのリリースを取得するには、少なくともこの数のシーダーが必要です。空のままにするとシステムのデフォルトを使用し、0 を入力するとチェックをオフにします。",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "シーダー数を報告しないインデクサーは常に対象になります。",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "ダウンロードクライアントのルーティング項目でのみ割り当てられたプロファイルでは、最小値は適用されません。このチェックはクライアントが選ばれる前に行われるため、インデクサーのプロファイル、Prowlarr からインポートしたプロファイル、デフォルトのプロファイルの順に参照します。",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "空の項目は、Prowlarr からインポートした値ではなく「デフォルトの最小シーダー数」の設定を継承します。Prowlarr で管理されているインデクサーにこのプロファイルを割り当てると、インポートした最小値は置き換えられます。",
  "settings.seedingProfileMinimumSeedersPlaceholder":
    "空のままにするとシステムのデフォルトを使用します",
  "settings.seedingProfileMinimumSeedersOffBadge": "シーダーのチェックはオフ",
  "settings.seedingProfileMinimumSeedersBadge": "シーダー ≥ {{value}}",
  "settings.seedingMinimumSeedersFloorLabel": "デフォルトの最小シーダー数",
  "settings.seedingMinimumSeedersFloorHelp":
    "リリースの取得元インデクサーに適用されるシードプロファイルがない場合に使用します。0 を入力すると、どこからでもシーダーのいないリリースを許可します。",
  "settings.seedingMinimumSeedersFloorSaved":
    "デフォルトの最小シーダー数を保存しました。",
  "settings.seedingProfileSeedTimeHelp":
    "トレントがこの時間シードしたらシードを停止します。空の場合はダウンロードクライアント自体の制限に従います。",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "Transmission には合計シード時間の制限がないため、Transmission ではアイドル制限に割り当てられます。",
  "settings.seedingProfileBehaviorColumn": "動作",
  "settings.seedingProfileSeasonPackSummary": "シーズンパック: {{value}}",
  "settings.seedingProfileIgnoresMinimums": "トラッカーの最低値を無視",
  "settings.seedingProfileNoneAvailable":
    "プロファイルはまだありません。設定 → シードプロファイル で作成してください",
  "settings.seedingProfileSeasonPackAdvanced": "シーズンパックの上書き（詳細）",
  "settings.seedingProfileSeasonPackModeLabel": "シーズンパックの目標",
  "settings.seedingProfileSeasonPackModeHelp":
    "「継承」では、シーズンパックにも上記の目標を使用します。「上書き」では、代わりにシーズンパック用の目標を適用します。",
  "settings.seedingProfileSeasonPackInherit": "継承",
  "settings.seedingProfileSeasonPackOverride": "上書き",
  "settings.seedingProfileSeasonPackRatioLabel": "シーズンパックの比率",
  "settings.seedingProfileSeasonPackSeedTimeLabel":
    "シーズンパックのシード時間",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "上書きモードでのみ使用します。比率 0.00 はシードの義務なしを意味し、尊重するトラッカーの最低値によって引き上げられることがあります。空の項目はその目標をダウンロードクライアントに任せます。",
  "settings.seedingProfileHonorTrackerMinimumsLabel":
    "トラッカーの最低値を尊重",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "解決された目標を、リリースが宣言する最低比率と最低シード時間まで引き上げ、プライベートトラッカーで Hit and Run として記録されないようにします。",
  "settings.seedingProfilePostImportTrackingLabel": "インポート後",
  "settings.seedingProfilePostImportTrackingHelp":
    "ファイルのインポート後も Scryer がトレントの管理を続けるかどうかです。",
  "settings.seedingProfilePostImportTrackingPark":
    "目標を達成するまで管理を続ける",
  "settings.seedingProfilePostImportTrackingHandOff":
    "ダウンロードクライアントに引き渡す",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "引き渡し済み",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "インポート後、Scryer はこのトレントの管理を終了します。項目はクライアントに残り、自動で削除されることはなく、キューから外れます。シード目標と目標達成時のアクションは適用されなくなり、クライアント自体の制限に従います。トレントのシード中も、ファイルはハードリンクまたはコピーでインポートされます。",
  "settings.seedingProfileGoalMetActionLabel": "目標達成時",
  "settings.seedingProfileGoalMetActionHelp":
    "シード目標に達したときのトレントの扱いです。",
  "settings.seedingProfileGoalMetRemoveEntry": "項目を削除",
  "settings.seedingProfileGoalMetStopSeeding": "シードを停止",
  "settings.seedingProfileGoalMetKeep": "シードを続ける",
  "settings.seedingProfileNeverRemoveLabel": "削除しない",
  "settings.seedingProfileNeverRemoveHelp":
    "このプロファイルで取得したトレントは、目標を達成した後も自動では一切削除されません。手動で削除する必要があります。",
  "settings.seedingProfileNeverRemoveBadge": "削除しない",
  "settings.seedingProfileDefaultTitle": "デフォルトのシードプロファイル",
  "settings.seedingProfileDefaultLabel":
    "より具体的な設定に一致しない場合に適用",
  "settings.seedingProfileDefaultHelp":
    "インデクサーにもダウンロードクライアントのルーティング項目にもプロファイルが指定されていない場合に、トレントの取得で使用します。",
  "settings.seedingProfileDefaultNone":
    "デフォルトなし — クライアント自体の制限を使用",
  "settings.seedingProfileDefaultBadge": "デフォルト",
  "settings.seedingProfileMissing": "プロファイル「{{id}}」が見つかりません",
  "settings.seedingProfileSaved": "シードプロファイルを保存しました。",
  "settings.seedingProfileSaveError":
    "シードプロファイルを保存できませんでした。",
  "settings.seedingProfileDeleted": "シードプロファイルを削除しました。",
  "settings.seedingProfileDeleteError":
    "シードプロファイルを削除できませんでした。",
  "settings.seedingProfileDefaultSaved":
    "デフォルトのシードプロファイルを保存しました。",
  "settings.seedingProfileProwlarrManaged": "Prowlarr で管理",
  "settings.seedingProfileProwlarrManagedMinimum":
    "Prowlarr で管理 · 最小シーダー数 {{count}}",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "Prowlarr で管理 · 最小シーダー数 1",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "Prowlarr で管理 · シーダーのチェックはオフ",
  "settings.seedingProfileInherit": "デフォルトを継承",
  "settings.seedingProfileInheritProwlarrMinimum":
    "デフォルトを継承 · Prowlarr の最小シーダー数 {{count}}",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "デフォルトを継承 · Prowlarr の最小シーダー数 1",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "デフォルトを継承 · Prowlarr のシーダーのチェックはオフ",
  "settings.seedingProfileRoutingInherit": "全体のデフォルトを継承",
  "settings.seedingProfileColumn": "シードプロファイル",
  "settings.seedingProfileIndexerLabel": "{{name}} のシードプロファイル",
  "settings.seedingProfileRoutingLabel": "{{name}} のシードプロファイル",
  "settings.seedingProfileNotApplicable": "トレントのインデクサーのみ",
  "status.indexerSeedingProfileSaving": "シードプロファイルを保存しています…",
  "status.indexerSeedingProfileSaved":
    "「{{name}}」のシードプロファイルを保存しました。",
  "settings.mediaServersSection": "メディアサーバーの接続",
  "settings.mediaServerCreate": "メディアサーバーを保存",
  "settings.mediaServerCreateNew": "新しいメディアサーバーを接続",
  "settings.mediaServerUpdate": "メディアサーバーを更新",
  "settings.mediaServerConfirmDiscardTitle":
    "現在のメディアサーバーの編集を破棄しますか？",
  "settings.mediaServerConfirmDiscardDescription":
    "現在のメディアサーバーの編集内容は失われます。",
  "settings.mediaServerAuthCapabilities": "権限",
  "settings.mediaServerAutoAddEnabled": "確認済みの新しいユーザーを自動で追加",
  "settings.mediaServerRefreshOffer":
    "Scryer がメディアをインポート、名前変更、削除、移動したときに、このサーバーのライブラリを更新する",
  "settings.mediaServerRefreshOfferHelp":
    "この接続を「通知」で次のイベントに登録します: {{events}}。変更や削除はそちらで行えます。",
  "settings.mediaServerRefreshPluginMissing":
    "インポート後にライブラリを更新するには、このサーバーの通知プラグインが必要ですが、インストールされていません。インストールするには、次を開いてください:",
  "settings.mediaServerPathMappings": "パスの対応付け",
  "settings.mediaServerPathMappingsHelp":
    "各ルールは「サーバーのパス => Scryer のパス」として保存されます。",
  "settings.mediaServerValidation": "名前とベース URL は必須です。",
  "settings.noMediaServersFound": "メディアサーバーの接続が見つかりません。",
  "settings.capabilities": "機能",
  "settings.credentials": "認証情報",
  "settings.watchHistory": "視聴履歴",
  "settings.watchHistoryNotRead": "未読み込み",
  "settings.watchHistoryLastFullRead": "前回の完全な読み込み: {{time}}",
  "settings.watchHistoryIncomplete": "前回の読み込みは不完全",
  "settings.watchHistoryIncompleteHelp":
    "有効なすべてのメディアサーバーを完全に読み込むまで、ライフサイクルルールは視聴履歴を不明として扱います。理由: {{reason}}",
  "settings.watchHistorySignalCount":
    "{{accounts}} 個のリンク済みアカウントから視聴済み項目 {{count}} 件",
  "settings.watchHistoryDisabled": "無効のため読み込みません",
  "settings.watchHistoryStale": "古い情報",
  "settings.watchHistoryStaleHelp":
    "有効なすべてのメディアサーバーを最近完全に読み込むまで、ライフサイクルルールは視聴履歴を不明として扱います。",
  "settings.watchSyncReason.credentialMissing":
    "この接続には API キーが保存されていません。",
  "settings.watchSyncReason.providerUnsupported":
    "この種類のメディアサーバーは視聴履歴の読み込みに対応していません。",
  "settings.watchSyncReason.baseUrlInvalid":
    "接続のベース URL が使用できるアドレスではありません。",
  "settings.watchSyncReason.plexServerNotSelected":
    "この接続で Plex サーバーが選択されていません。",
  "settings.watchSyncReason.plexServerUnreachable":
    "選択した Plex サーバーがアカウントに表示されていないか、接続先のアドレスがありません。",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "リンク済みの Plex アカウントに、サーバーで検索できない ID があります。",
  "settings.watchSyncReason.participantIdMissing":
    "リンク済みのアカウントにメディアサーバーのユーザー ID がありません。",
  "settings.watchSyncReason.accessDenied":
    "メディアサーバーがアクセスを拒否しました。",
  "settings.watchSyncReason.requestRejected":
    "メディアサーバーがリクエストを拒否しました。",
  "settings.watchSyncReason.requestFailed":
    "メディアサーバーに接続できませんでした。",
  "settings.watchSyncReason.responseUnreadable":
    "メディアサーバーから Scryer が読み取れない応答が返されました。",
  "settings.watchSyncReason.itemsUnreadable":
    "一部の視聴済み項目を読み取れませんでした。",
  "settings.watchSyncReason.pagingNotHonoured":
    "メディアサーバーが、要求どおりにページ単位で視聴履歴を返しませんでした。",
  "settings.watchSyncReason.filterNotHonoured":
    "視聴済みの項目を要求したのに、メディアサーバーが未視聴の項目を返しました。",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "一部の視聴済み映画をライブラリのタイトルと照合できませんでした。",
  "settings.watchSyncReason.unplacedFavorites":
    "一部のお気に入りをライブラリのメディアと照合できなかったため、そのアカウントのお気に入りは既知として扱われません。",
  "settings.watchSyncReason.storeFailed":
    "Scryer は読み込んだ視聴履歴を保存できませんでした。",
  "settings.watchSyncReason.sourceUnavailable":
    "このビルドでは視聴履歴の読み込みを利用できません。",
  "settings.apiKeyConfigured": "API キー保存済み",
  "settings.apiKeyMissing": "API キーなし",
  "settings.plexServerSelected": "Plex サーバー選択済み",
  "settings.plexServerMissing": "Plex サーバー未選択",
  "settings.discoverPlexServers": "Plex でサインインしてサーバーを探す",
  "settings.plexServer": "Plex サーバー",
  "settings.plexServerDiscoveryEmpty":
    "Plex からアクセス可能なサーバーが返されませんでした。",
  "settings.plexServerDiscoveryRequired":
    "Plex ログイン、リンク、自動追加を有効にする前に、Plex でサインインしてサーバーを選択してください。",
  "settings.setupViaApiKey": "API キーで設定",
  "settings.loginAsAdmin": "管理者としてログイン",
  "settings.clearSavedApiKey": "保存した API キーを消去",
  "settings.adminUsername": "管理者のユーザー名",
  "settings.adminPassword": "管理者のパスワード",
  "settings.downloadClientCreate": "ダウンロードクライアントを保存",
  "settings.downloadClientCreateNew": "ダウンロードクライアントを接続",
  "settings.downloadClientUpdate": "ダウンロードクライアントを更新",
  "settings.downloadClientConfirmDiscardTitle":
    "現在のダウンロードクライアントの編集を破棄しますか？",
  "settings.downloadClientConfirmDiscardDescription":
    "現在のダウンロードクライアントの編集内容は失われます。",
  "settings.downloadClientUseSsl": "SSL使用",
  "settings.downloadClientOptionalField": "{{label}} (任意)",
  "settings.downloadClientUrlBase": "URLベース",
  "settings.downloadClientUrlPreview": "計算されたベースURL",
  "settings.downloadClientCategory": "カテゴリ",
  "settings.downloadClientRecentPriority": "最近のキュー優先度",
  "settings.downloadClientOlderPriority": "古いキュー優先度",
  "settings.downloadClientPriorityForce": "強制",
  "settings.downloadClientPriorityVeryHigh": "非常に高い",
  "settings.downloadClientPriorityHigh": "高い",
  "settings.downloadClientPriorityNormal": "通常",
  "settings.downloadClientPriorityLow": "低い",
  "settings.downloadClientPriorityVeryLow": "非常に低い",
  "settings.downloadClientPriority": "優先度",
  "settings.downloadClientRemoveCompleted": "完了時に削除",
  "settings.downloadClientRemoveFailed": "失敗時に削除",
  "settings.downloadClientRemoveFailedTorrentHelp":
    "「失敗時に削除」はクライアント内で失敗したダウンロードに適用されます。Scryer がインポートを拒否したトレントは常にインポート済みと同様に扱われ、目標までシードした後にクライアントから削除されます。",
  "settings.downloadClientUseSslInfo":
    "このダウンロードクライアントへの接続時にSSL/TLSを使用します。",
  "settings.downloadClientRemotePathMappings": "リモートパスマッピング",
  "settings.downloadClientRemotePathMappingsHelp":
    "Map download-client paths reported inside its container or host to local paths Scryer can read. Enter one rule per line as REMOTE => LOCAL.",
  "settings.downloadClientFilesystemPathMapping":
    "ファイルシステムのパスマッピング（詳細）",
  "settings.downloadClientFilesystemPathMappingHelp":
    "リモートパスマッピングが必要になることはまれです。Scryer とこのダウンロードクライアントが同じダウンロードフォルダーを異なるファイルシステムのパスで認識している場合にのみ使用してください。",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "リモートパス",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "ダウンロードクライアントが報告するパス。",
  "settings.downloadClientRemotePathMappingsLocalLabel": "ローカルパス",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Scryer がこのマシンで使用するパス。",
  "settings.downloadClientRemotePathMappingsAdd": "マッピングを追加",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "パスマッピングはまだ設定されていません。ダウンロードクライアントが報告するパスを Scryer が読み取れない場合にのみ追加してください。",
  "settings.downloadClientRemotePathMappingsExampleLabel": "例",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "マッピングの行がある場合、リモートパスは必須です。",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "マッピングの行がある場合、ローカルパスは必須です。",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "ローカルパスは絶対パスである必要があります。",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "リモートパスがこのクライアントの別のマッピングと重複しています。",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd は API キーまたはユーザー名/パスワードのどちらにも対応しています。Decypharr の場合、通常はホスト :8282、URL ベース /sabnzbd、ユーザー名 = Arr の URL、パスワード = Arr のトークンです。",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "NzbDav の場合は、SAB 互換の完了済みダウンロードをマウントされた completed-symlinks のパスに向け、Scryer がそのマウントをローカルで読み取れることを確認し、NzbDav が異なるパスを報告する場合はリモートパスの対応付けを追加してください。",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "For Decypharr-backed qBittorrent, use your Arr URL as the username and your Arr token as the password.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Completed-download import only works from paths Scryer can read locally. Mount Decypharr output paths into Scryer and add remote path mappings when the reported paths differ.",
  "settings.downloadClientNamePlaceholder": "マイダウンロードクライアント",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "例: api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "ステータス",
  "settings.downloadClientLastError": "エラー",
  "settings.downloadClientLastSeen": "最終確認: {{time}}",
  "settings.downloadClientNoActivity": "アクティビティなし",
  "settings.downloadClientRoutingScope":
    "{{scope}}のダウンロードクライアントメタデータ",
  "settings.downloadClientRoutingGloballyEnabled": "グローバル有効",
  "settings.downloadClientRoutingEnabled": "有効",
  "settings.noDownloadClientsFound":
    "ダウンロードクライアントが見つかりません。",
  "settings.indexerRoutingScope": "{{scope}}のインデクサールーティング",
  "settings.indexerRoutingCategories": "カテゴリ",
  "settings.indexerRoutingGloballyEnabled": "グローバル有効",
  "settings.indexerRoutingEnabled": "有効",
  "settings.indexerRoutingCategoriesPlaceholder": "カテゴリを選択",
  "settings.indexerRoutingNoIndexers": "インデクサーが見つかりません。",
  "settings.indexerRoutingCustomCategories": "カスタムコード",
  "settings.indexerRoutingCustomCategoryPlaceholder":
    "インデクサーの caps にある数値 ID",
  "settings.indexerRoutingCustomCategoryAdd": "追加",
  "settings.indexerRoutingIndexerCategories": "このインデクサーにもあり",
  "settings.indexerCategorySeries": "シリーズ",
  "settings.indexerCategoryMovies": "映画",
  "settings.indexerCategoryOther": "その他",
  "settings.indexerCategoryForeign": "外国語",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "スポーツ",
  "settings.indexerCategoryAnime": "アニメ",
  "settings.indexerCategoryDocumentary": "ドキュメンタリー",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "その他",
  "indexerCategory.labelCategory": "カテゴリ",
  "settings.downloadClientValidation": "名前とホストは必須です。",
  "settings.downloadClientBaseUrlRequired": "有効なホストとポートが必要です。",
  "settings.folderTemplateLabel": "フォルダーのテンプレート",
  "settings.folderTemplatePlaceholder": "プレースホルダー",
  "settings.folderTemplateRequired": "フォルダーのテンプレートは必須です。",
  "settings.seasonFolderTemplateLabel": "シーズンフォルダーのテンプレート",
  "settings.seasonFolderTemplatePlaceholder": "Season {season}",
  "settings.seasonFolderTemplateRequired":
    "シーズンフォルダーのテンプレートは必須です。",
  "settings.specialsFolderTemplateLabel": "スペシャルフォルダーのテンプレート",
  "settings.specialsFolderTemplatePlaceholder": "Specials",
  "settings.specialsFolderTemplateRequired":
    "スペシャルフォルダーのテンプレートは必須です。",
  "settings.seasonFolderTemplateMustContainSeason":
    "シーズンフォルダーのテンプレートには {season} を含める必要があります。",
  "settings.seasonFolderValidationUnknownToken":
    "シーズンフォルダーのテンプレートで使えるのは、{season}、タイトル、年、外部 ID のトークンです。無効なトークン: {{token}}",
  "settings.folderRenameSectionTitle": "フォルダーの名前変更",
  "settings.renameTemplateLabel": "リネームテンプレート",
  "settings.renameTemplateNoExtensionTitle": "{ext} なしで保存しますか？",
  "settings.renameTemplateNoExtensionDescription":
    "この名前変更テンプレートには {ext} トークンがありません。Scryer は各ファイルの拡張子を名前の末尾に追加します。",
  "settings.renameTemplateNoExtensionConfirm": "このまま保存",
  "settings.renameTemplatePlaceholder": "プレースホルダー",
  "settings.renameTemplateRequired": "リネームテンプレートは必須です。",
  "settings.renameCollisionPolicyLabel": "衝突ポリシー",
  "settings.renameCollisionPolicySkip": "スキップ",
  "settings.renameCollisionPolicyError": "エラー",
  "settings.renameCollisionPolicyReplaceIfBetter": "より良い場合に置換",
  "settings.renameMissingMetadataPolicyLabel": "メタデータ欠落ポリシー",
  "settings.renameMissingMetadataPolicyFallbackTitle":
    "タイトルにフォールバック",
  "settings.renameMissingMetadataPolicySkip": "スキップ",
  "settings.renameSectionTitle": "ファイルリネーム",
  "settings.renameReferenceTitle": "リファレンス",
  "settings.renameReferenceTokens": "トークン",
  "settings.renameReferenceFunctions": "関数",
  "settings.renameReferenceFiles": "ファイルテンプレートに追加",
  "settings.renameReferenceFolders": "フォルダーテンプレートに追加",
  "settings.renameLiteralBracesLabel": "波かっこそのもの",
  "settings.renameFunctionTruncateTitle": "長さ",
  "settings.renameFunctionOptionalGroupTitle": "省略可能なグループ",
  "settings.renameOptionalGroupDescription":
    "ガードトークンに値がある場合にのみグループを出力します。省略可能なグループは入れ子にできません。",
  "settings.renameFunctionWhitespaceTitle": "空白",
  "settings.renameFunctionWhitespaceDescription":
    "空白フィルターを 1 つ使って、トークンのテキストの区切り文字を選択します。",
  "settings.renameFunctionPaddingTitle": "数値のゼロ埋め",
  "settings.renameFunctionChainTitle": "連結",
  "settings.renameFunctionBracesTitle": "波かっこ",
  "settings.renameTruncateFilterLabel":
    "トークンを先頭から N 文字までに制限します。",
  "settings.renameNumberPaddingLabel":
    "数値のトークンを N 桁にゼロ埋めします。",
  "settings.renameSpaceUnderscoreFilterLabel":
    "空白をアンダースコアに置き換えます。",
  "settings.renameSpaceDotFilterLabel": "空白をドットに置き換えます。",
  "settings.renameSpaceDashFilterLabel": "空白をダッシュに置き換えます。",
  "settings.renameSpaceRemoveFilterLabel": "トークンの値から空白を削除します。",
  "settings.renameFilterChainLabel": "フィルターを左から右に実行します。",
  "settings.renameTokenTitle": "タイトル名",
  "settings.renameTokenYear": "公開年",
  "settings.renameTokenTitleWithYear":
    "タイトル名と年（名前の末尾に年がない場合のみ追加）",
  "settings.renameTokenTitleWithoutYear": "末尾の年を除いたタイトル名",
  "settings.renameTokenTitleWithArticle":
    "メタデータの言語に基づき、先頭の冠詞を末尾に移したタイトル",
  "settings.renameTokenTitleFirstCharacter":
    "言語に応じて冠詞を除いた後の最初の英字または数字です。ラテン文字以外はそのまま残し、該当しない場合は _ になります",
  "rename.namingLanguage": "命名の言語: {{language}}",
  "rename.organizingFolderChanges":
    "整理用フォルダーが変わるタイトル: {{count}}",
  "settings.renameTokenQuality": "品質（例: 1080p）",
  "settings.renameTokenEdition": "エディション（例: ディレクターズカット）",
  "settings.renameTokenImdbId": "IMDb ID",
  "settings.renameTokenTmdbId": "TMDb ID",
  "settings.renameTokenTvdbId": "TVDb ID",
  "settings.renameTokenAnidbId": "AniDB ID",
  "settings.renameTokenMalId": "MAL ID",
  "settings.renameTokenAnilistId": "AniList ID",
  "settings.renameTokenSource": "ソース（例: BluRay, WEB-DL）",
  "settings.renameTokenDynamicRange":
    "ダイナミックレンジ（例: HDR10、DV、HDR10+）",
  "settings.renameTokenRevision": "リリースリビジョン（Proper/REPACK）",
  "settings.renameTokenIs3d": "3D 表示",
  "settings.renameTokenVideoCodec": "映像コーデック（例: x265）",
  "settings.renameTokenAudioCodec": "音声コーデック（例: DTS）",
  "settings.renameTokenAudioChannels": "音声チャンネル（例: 5.1）",
  "settings.renameTokenAudioLanguages": "音声トラックの言語（例: JPN+ENG）",
  "settings.renameTokenVideoBitDepth": "映像のビット深度（例: 10）",
  "settings.renameTokenSeason": "シーズン番号",
  "settings.renameTokenSeasonOrder": "シーズン順序（物語上の位置）",
  "settings.renameTokenSeasonName": "コミュニティ番号でのシーズン名",
  "settings.renameTokenEpisode": "エピソード番号",
  "settings.renameTokenAbsoluteEpisode": "絶対エピソード番号",
  "settings.renameTokenEpisodeTitle": "エピソードタイトル",
  "settings.renameTokenGroup": "リリースグループ",
  "settings.renameTokenExt": "ファイル拡張子",
  "settings.renameValidationUnmatchedOpen": "対応しない開き括弧 '{'",
  "settings.renameValidationUnmatchedClose": "対応しない閉じ括弧 '}'",
  "settings.renameValidationUnknownToken": "不明なトークン: {{token}}",
  "settings.renameValidationInvalidPadding":
    "数値のゼロ埋めは 0～240 の ASCII 整数である必要があります: {{padding}}",
  "settings.renameValidationInvalidFilter":
    "無効なトークンフィルター: {{filter}}",
  "settings.folderValidationUnknownToken":
    "フォルダテンプレートは {title}、{year}、外部 ID トークンをサポートします。不明なトークン: {{token}}",
  "settings.folderValidationEmpty":
    "フォルダーのテンプレートを空にすることはできません",
  "settings.folderValidationLeafTitleToken":
    "テンプレートの最後のフォルダーには、タイトルまたは外部 ID のトークンを含める必要があります",
  "settings.folderValidationIllegalCharacter":
    "フォルダーのテンプレートに、ファイルシステムで使えない文字が含まれています: {{character}}",
  "settings.renameValidationEmpty": "リネームテンプレートは空にできません",
  "settings.renameValidationInvalidOptionalGroup": "無効な省略可能グループ",
  "settings.renameValidationNestedOptionalGroup":
    "省略可能なグループは入れ子にできません",
  "settings.renameValidationUnsupportedOptionalFallback":
    "省略可能なグループはフォールバックの分岐をサポートしていません",
  "settings.mediaSettingsSaved": "メディア設定を保存しました。",
  "rename.previewButton": "リネームプレビュー",
  "rename.previewing": "プレビュー中…",
  "rename.applyButton": "リネーム適用",
  "rename.applying": "適用中…",
  "rename.currentPath": "現在",
  "rename.proposedPath": "提案された",
  "rename.planSummary":
    "{{total}}件、{{renamable}}件変更可能、{{noop}}件変更なし、{{conflicts}}件競合、{{errors}}件エラー",
  "rename.noRenamableFiles": "名前を変更する必要のあるファイルはありません。",
  "rename.blockedFiles":
    "{{count}} 個のファイルは名前を変更できないため、このタイトルの名前変更は中止されます。",
  "rename.sampleNote":
    "名前を変更する {{renamable}} 個のファイルのうち、最初の {{shown}} 個を表示しています。",
  "settings.sectionTitle": "設定 • {{section}}",
  "settings.verificationDepthHelp":
    "コピーしたファイルをどこまで厳密に検証してから元のファイルに手を付けるかを決めます。",
  "settings.verificationDepthLabel": "検証の深さ",
  "settings.verificationDepthFull": "完全な読み戻し",
  "settings.verificationDepthFullHelp":
    "コピーを全体まで読み戻し、コピー中に算出したチェックサムと比較します。",
  "settings.verificationDepthQuick": "簡易チェック（既定）",
  "settings.verificationDepthQuickHelp":
    "ファイルサイズと先頭・末尾のサンプルを比較します。高速ですが保証は弱くなります。",
  "settings.verificationDepthSaved": "検証の深さを保存しました。",
  "settings.uiSaved": "表示設定を保存しました。",
  "settings.generalPlaceholder": "言語やその他のグローバル設定を構成します。",
  "settings.dateTimeFormatLabel": "日付と時刻の形式",
  "settings.dateTimeFormatLocale": "地域のデフォルト",
  "settings.dateTimeFormatIso24h": "YYYY-MM-DD、24 時間表記",
  "settings.dateTimeFormatHelp":
    "インターフェースでの日付と時刻の表示方法を設定します。",
  "settings.historyRetentionTitle": "履歴の保持",
  "settings.historyRetentionHelp":
    "これは Scryer のユーザー向け履歴と監査証跡を保持します。変更は次回のハウスキーピング実行時に反映されます。",
  "settings.historyRetentionExternalHelp":
    "取得処理用の一時データに対する運用上のクリーンアップは引き続き実行され、この設定は SABnzbd、NZBGet、Weaver が保持する履歴には適用されません。",
  "settings.featuresHeader": "機能",
  "settings.languageAndFormatTitle": "言語と表示形式",
  "settings.apiExplorerLabel": "API エクスプローラーを有効にする",
  "settings.apiExplorerHelp":
    "「システム設定の管理」権限を持つユーザーの API ナビゲーション項目に GraphiQL を追加します。リクエストは API キーまたは OAuth のライブラリ権限で実行されます。",
  "apiExplorer.accessMode": "アクセス方法",
  "apiExplorer.renameTab": "タブの名前を変更",
  "apiExplorer.tabName": "タブ名",
  "apiExplorer.apiKey": "API キー",
  "apiExplorer.oauth": "OAuth アプリ",
  "apiExplorer.apiKeyHelp":
    "あなたのアプリとライブラリの権限で実行し、対話的なアカウント操作はできません。サブスクリプションは利用できません。",
  "apiExplorer.oauthHelp":
    "ライブラリの権限のみで実行します。アプリの設定とアカウントの操作は利用できません。",
  "apiExplorer.sessionHelp":
    "現在のセッションを使用します。認証情報やクライアントの設定は不要です。",
  "settings.experimentalFeaturesLabel": "実験的機能を有効にする",
  "settings.experimentalFeaturesHelp":
    "このインスタンスの全員に向けてまだ仕上げ中の機能を表示します。ライブラリやルート間でのタイトルの移動と、ライフサイクルルールです。",
  "settings.discoveryCountryLabel": "ディスカバリーの国",
  "settings.discoveryCountryHelp":
    "ディスカバリーのリストと、タイトルを視聴できるサービスの取得に使う国です。変更するとディスカバリーが更新されます。",
  "settings.discoveryCountrySearch": "国を検索...",
  "settings.discoveryCountryNoMatch": "国が見つかりません",
  "settings.discoveryCountryLoadFailed":
    "ディスカバリーの国を読み込めませんでした。ページを再読み込みしてもう一度お試しください。",
  "settings.discoveryCountrySaveFailed":
    "ディスカバリーの国は保存されませんでした。",
  "settings.personalizedDiscoveryLabel": "パーソナライズされたディスカバリー",
  "settings.personalizedDiscoveryHelp":
    "ライブラリの概要をメタデータゲートウェイに送信し、所有している作品に基づいてディスカバリーがタイトルを推薦できるようにします。視聴データがゲートウェイに送信されることは一切ありません。あなたとユーザーが視聴した内容は、あなたのサーバーに残ります。オフにすると、ディスカバリーは公開フィードのみを使用します。",
  "settings.hiddenSubsystemsLabel": "機能",
  "settings.hiddenSubsystemsHelp":
    "ここで誰も使わない機能をオフにすると、全員のメニューと検索から消えます。変わるのは表示だけです。設定済みのものは動き続け、何も削除されません。ただしトランスコードは例外です。オフの間は、新しいワーカーは接続を要求できず、Scryer はローカルネットワークで通知されません。トランスコードをオンにすると、ワーカーが接続するポートが開きます。オフにしても、Scryer を再起動するまでそのポートは閉じません。",
  "settings.localNetworkAnnounceLabel":
    "ローカルネットワークで Scryer を通知する",
  "settings.localNetworkAnnounceHelp":
    "別のコンピューターのトランスコードアプリがこの Scryer を見つけ、URL を候補として表示できるようになります。トランスコードがオンの間だけ有効です。Docker 内の Scryer は通常この方法では見つかりません。アプリに URL を入力してください。",
  "settings.adultContentAllowedLabel": "成人向けコンテンツを許可",
  "settings.adultContentAllowedHelp":
    "各ユーザーが、ディスカバリーと検索に成人向けタイトルを表示するかどうかを選べるようにします。本人が自分のプロフィールでもオンにするまで、誰にも表示されません。すでにあるタイトルには影響しません。",
  "settings.disabledFacetsLabel": "メディアタイプ",
  "settings.disabledFacetsHelp":
    "メディアタイプを全員に対してオフにします。ナビゲーション、ディスカバリー、検索、選択肢から外れ、その検索、スキャン、更新は停止します。すでにあるタイトルには引き続きアクセスできます。",
  "settings.disabledFacetsLastEnabled":
    "少なくとも 1 つのメディアタイプをオンのままにする必要があります。",
  "settings.thediscdbLookupLabel":
    "Blu-ray のどのタイトルが本編かを TheDiscDB に問い合わせる",
  "settings.thediscdbLookupHelp":
    "自動インポートが Blu-ray ディスクのフォルダーである場合、Scryer はディスクの動画ファイルのサイズから作ったフィンガープリントを第三者サービスの TheDiscDB に送信し、どのタイトルが本編かを調べます。ライブラリやディスクに関するそれ以外の情報は送信されません。",
  "settings.srrdbFilenameRecoveryLabel":
    "srrdb.com で難読化されたファイル名を復元",
  "settings.srrdbFilenameRecoveryHelp":
    "SABnzbd または NZBGet からの自動インポートに難読化された名前の動画ファイルが含まれる場合、Scryer は各ファイルの CRC-32 チェックサムとサイズをサードパーティのサービスである srrdb.com に送信し、元のファイル名を照会します。ライブラリやファイルに関するそれ以外の情報は送信されません。ディスク上のファイルの名前が変更されることはありません。",
  "discovery.personalizedDisabled":
    "このインスタンスではパーソナライズされたディスカバリーが無効になっています。",
  "discovery.browseBy.action": "アクション",
  "discovery.browseBy.adventure": "アドベンチャー",
  "discovery.browseBy.comedy": "コメディ",
  "discovery.browseBy.crime": "犯罪",
  "discovery.browseBy.documentary": "ドキュメンタリー",
  "discovery.browseBy.drama": "ドラマ",
  "discovery.browseBy.family": "ファミリー",
  "discovery.browseBy.fantasy": "ファンタジー",
  "discovery.browseBy.history": "歴史",
  "discovery.browseBy.horror": "ホラー",
  "discovery.browseBy.mystery": "ミステリー",
  "discovery.browseBy.romance": "ロマンス",
  "discovery.browseBy.science-fiction": "SF",
  "discovery.browseBy.thriller": "スリラー",
  "discovery.browseBy.war": "戦争",
  "discovery.browseBy.western": "西部劇",
  "discovery.browseBy.sports": "スポーツ",
  "discovery.browseBy.supernatural": "超常現象",
  "discovery.browseBy.coming-of-age": "青春",
  "discovery.browseBy.found-family": "血のつながらない家族",
  "discovery.browseBy.revenge": "復讐",
  "discovery.browseBy.heist": "強盗",
  "discovery.browseBy.time-travel": "タイムトラベル",
  "discovery.browseBy.dystopia": "ディストピア",
  "discovery.browseBy.cyberpunk": "サイバーパンク",
  "discovery.browseBy.superhero": "スーパーヒーロー",
  "discovery.browseBy.vampire": "ヴァンパイア",
  "discovery.browseBy.zombie": "ゾンビ",
  "discovery.browseBy.survival": "サバイバル",
  "discovery.browseBy.space": "宇宙",
  "discovery.browseBy.detective": "探偵",
  "discovery.browseBy.organized-crime": "組織犯罪",
  "discovery.browseBy.period-drama": "時代劇",
  "discovery.browseBy.psychological": "サイコ",
  "discovery.browseBy.mythology": "神話",
  "discovery.browseBy.isekai": "異世界",
  "discovery.browseBy.mecha": "メカ",
  "discovery.browseBy.martial-arts": "格闘技",
  "discovery.browseBy.music": "音楽",
  "discovery.browseBy.workplace": "職場",
  "discovery.browseBy.medical": "医療",
  "discovery.browseBy.military": "軍事",
  "discovery.browseBy.spy": "スパイ",
  "discovery.browseBy.royal-politics": "宮廷の陰謀",
  "discovery.browseBy.first-love": "初恋",
  "discovery.browseBy.forbidden-love": "禁断の恋",
  "discovery.browseBy.lgbtq": "LGBTQ+",
  "discovery.browseBy.samurai": "侍",
  "discovery.browseBy.magical-girl": "魔法少女",
  "discovery.browseBy.genreHeading": "ジャンルから探す",
  "discovery.browseBy.themeHeading": "テーマから探す",
  "discovery.browseBy.titleCount": "{{count}} 件のタイトル",
  "discovery.railScroll.right": "{{heading}}: 右にスクロール",
  "discovery.railScroll.left": "{{heading}}: 左にスクロール",
  "discovery.section.seeAll": "すべて表示",
  "discovery.section.seeAllLabel": "すべて表示: {{section}}",
  "discovery.section.backToDiscovery": "ディスカバリーに戻る",
  "discovery.section.titleCount": "{{count}} 件のタイトル",
  "discovery.section.sortLabel": "並べ替え",
  "discovery.section.sort.relevance": "関連度",
  "discovery.section.sort.popularity": "人気",
  "discovery.section.sort.rating": "評価",
  "discovery.section.sort.releaseDate": "公開日",
  "discovery.section.sort.title": "タイトル",
  "discovery.section.hideOwned": "所有済みを隠す",
  "discovery.section.hideRequested": "リクエスト済みを隠す",
  "discovery.section.empty":
    "これらのフィルターに一致するタイトルはありません。",
  "discovery.section.loadMore": "さらに読み込む",
  "discovery.panel.inLibrary": "ライブラリにあります",
  "discovery.panel.watchTrailer": "予告編を見る",
  "discovery.panel.trailer": "予告編",
  "discovery.panel.playTrailer": "{{title}} の予告編を再生",
  "discovery.panel.openTrailer": "新しいタブで開く",
  "discovery.panel.noTrailer": "このタイトルの予告編は登録されていません。",
  "discovery.panel.noWatchOffers":
    "お住まいの国での見放題・レンタル・購入の情報はありません。",
  "discovery.panel.noCast": "このタイトルのキャストは登録されていません。",
  "discovery.panel.mediaFailed":
    "キャスト、予告編、視聴できるサービスを読み込めませんでした。",
  "discovery.panel.relatedFailed": "似ているタイトルを読み込めませんでした。",
  "discovery.panel.noRelated": "似ているタイトルはまだ見つかっていません。",
  "discovery.panel.becauseOf": "{{titles}} に基づくおすすめ",
  "discovery.panel.partOfCollection": "{{collection}} の一部",
  "discovery.panel.detailFailed": "このタイトルの詳細を読み込めませんでした。",
  "discovery.panel.seasonCount": "{{count}} シーズン",
  "discovery.panel.titleUnavailable":
    "ディスカバリーにはこのタイトルの詳細がまだありません。",
  "discovery.panel.collectionFilms": "{{collection}}の他の作品",
  "discovery.panel.collectionFilmsFailed": "他の映画を読み込めませんでした。",
  "discovery.panel.whereToWatch": "視聴できるサービス",
  "discovery.panel.watchStream": "見放題",
  "discovery.panel.watchRent": "レンタル",
  "discovery.panel.watchBuy": "購入",
  "discovery.panel.watchAttribution": "配信情報の提供: JustWatch",
  "discovery.section.preferenceSaveFailed":
    "グリッドの設定を保存できませんでした。",
  "discovery.section.becauseYouWatched": "「{{title}}」を視聴したあなたへ",
  "discovery.section.fromYourWatchlist": "ウォッチリストから",
  "discovery.section.almostComplete": "あと少しでコンプリート",
  "discovery.section.nextAnimeSeason": "次のアニメシーズン",
  "discovery.section.mostAnticipatedAnime": "期待のアニメ",
  "discovery.section.popularInAnime": "人気のアニメ",
  "discovery.section.thisSeasonInAnime": "今期のアニメ",
  "discovery.section.comingSoonMovies": "近日公開: 映画",
  "discovery.section.comingSoonSeries": "近日公開: シリーズ",
  "discovery.section.topRatedForYou": "あなたへの高評価作品",
  "discovery.section.topRated": "高評価",
  "discovery.section.recommended": "おすすめ",
  "discovery.notInterested": "興味なし",
  "discovery.topReason.directRelation": "ライブラリに関連",
  "discovery.topReason.audienceOverlap": "ファンはこちらも視聴",
  "discovery.topReason.sameCollection": "同じコレクション",
  "discovery.topReason.sharedCollectionOrCreators":
    "同じ制作者またはコレクション",
  "discovery.topReason.similarTaste": "好みに合う",
  "discovery.topReason.sharedGenresAndTags": "似たジャンルとタグ",
  "discovery.topReason.similarStory": "似たストーリー",
  "discovery.topReason.popular": "人気",
  "discovery.topReason.charting": "ランキング入り",
  "discovery.topReason.newRelease": "新作",
  "discovery.topReason.curated": "厳選リスト",
  "discovery.hiddenTitles": "非表示のタイトル",
  "discovery.showHidden": "非表示を表示",
  "discovery.dismissedToast": "「{{name}}」は今後おすすめされません。",
  "discovery.undo": "元に戻す",
  "discovery.dismissFailed": "タイトルを非表示にできませんでした。",
  "discovery.restore": "復元",
  "discovery.restoreTitle": "{{name}} を復元",
  "discovery.restoreAll": "すべて復元",
  "discovery.restoreFailed": "タイトルを元に戻せませんでした。",
  "discovery.hiddenTitlesDescription":
    "興味なしにしたタイトルです。復元すると、またおすすめに表示されるようになります。",
  "discovery.hiddenTitlesEmpty": "非表示にしたタイトルはありません。",
  "discovery.hiddenTitlesFailed": "非表示のタイトルを読み込めませんでした。",
  "discovery.hideWatched": "視聴済みを非表示",
  "discovery.hideWatchedHelp":
    "リンクしたメディアサーバーで見終えた映画を、あなたへのおすすめから除きます。",
  "discovery.refusal.dismissalTargetUnknown":
    "このタイトルはディスカバリーにありません。",
  "discovery.refusal.dismissalBatchTooLarge":
    "一度に指定したタイトルが多すぎます。数を減らしてください。",
  "discovery.updatePending": "更新待ち",
  "discovery.updatePendingHint":
    "ライブラリの新しい変更は次回の同期後に表示されます。",
  "discovery.rail.becauseYouLike.action": "アクションが好きなあなたへ",
  "discovery.rail.becauseYouLike.adventure": "アドベンチャーが好きなあなたへ",
  "discovery.rail.becauseYouLike.comedy": "コメディが好きなあなたへ",
  "discovery.rail.becauseYouLike.crime": "クライムが好きなあなたへ",
  "discovery.rail.becauseYouLike.documentary":
    "ドキュメンタリーが好きなあなたへ",
  "discovery.rail.becauseYouLike.drama": "ドラマが好きなあなたへ",
  "discovery.rail.becauseYouLike.family": "ファミリー向け作品が好きなあなたへ",
  "discovery.rail.becauseYouLike.fantasy": "ファンタジーが好きなあなたへ",
  "discovery.rail.becauseYouLike.history": "歴史ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.horror": "ホラーが好きなあなたへ",
  "discovery.rail.becauseYouLike.mystery": "ミステリーが好きなあなたへ",
  "discovery.rail.becauseYouLike.romance": "ロマンスが好きなあなたへ",
  "discovery.rail.becauseYouLike.science-fiction": "SF が好きなあなたへ",
  "discovery.rail.becauseYouLike.thriller": "スリラーが好きなあなたへ",
  "discovery.rail.becauseYouLike.war": "戦争ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.western": "西部劇が好きなあなたへ",
  "discovery.rail.becauseYouLike.sports": "スポーツものが好きなあなたへ",
  "discovery.rail.becauseYouLike.supernatural": "超常現象ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.coming-of-age": "青春ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.found-family": "疑似家族ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.revenge": "復讐劇が好きなあなたへ",
  "discovery.rail.becauseYouLike.heist": "強盗ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.time-travel": "タイムトラベルが好きなあなたへ",
  "discovery.rail.becauseYouLike.dystopia": "ディストピアが好きなあなたへ",
  "discovery.rail.becauseYouLike.cyberpunk": "サイバーパンクが好きなあなたへ",
  "discovery.rail.becauseYouLike.superhero": "スーパーヒーローが好きなあなたへ",
  "discovery.rail.becauseYouLike.vampire": "ヴァンパイアが好きなあなたへ",
  "discovery.rail.becauseYouLike.zombie": "ゾンビが好きなあなたへ",
  "discovery.rail.becauseYouLike.survival": "サバイバルが好きなあなたへ",
  "discovery.rail.becauseYouLike.space": "宇宙ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.detective": "探偵ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.organized-crime":
    "組織犯罪ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.period-drama": "時代劇が好きなあなたへ",
  "discovery.rail.becauseYouLike.psychological": "心理劇が好きなあなたへ",
  "discovery.rail.becauseYouLike.mythology": "神話が好きなあなたへ",
  "discovery.rail.becauseYouLike.isekai": "異世界ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.mecha": "メカが好きなあなたへ",
  "discovery.rail.becauseYouLike.martial-arts": "武術ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.music": "音楽ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.workplace": "お仕事ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.medical": "医療ドラマが好きなあなたへ",
  "discovery.rail.becauseYouLike.military": "軍事ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.spy": "スパイものが好きなあなたへ",
  "discovery.rail.becauseYouLike.royal-politics": "宮廷劇が好きなあなたへ",
  "discovery.rail.becauseYouLike.first-love": "初恋ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.forbidden-love": "禁断の恋が好きなあなたへ",
  "discovery.rail.becauseYouLike.lgbtq": "LGBTQ+ 作品が好きなあなたへ",
  "discovery.rail.becauseYouLike.samurai": "侍ものが好きなあなたへ",
  "discovery.rail.becauseYouLike.magical-girl": "魔法少女ものが好きなあなたへ",
  "settings.keepHistoryForever": "履歴を無期限に保持",
  "settings.historyRetentionDaysHeader": "履歴を保持する期間",
  "settings.historyRetentionDaysSuffix": "日",
  "settings.securitySessionDurationSuffix": "日",
  "settings.generalSaved": "一般設定を保存しました。",
  "settings.historyRetentionValidation":
    "履歴保持日数は、履歴を無期限に保持する場合を除き、1 以上である必要があります。",
  "settings.imageCacheTitle": "画像キャッシュ",
  "settings.imageCacheMaxSizeLabel": "画像キャッシュのサイズ",
  "settings.imageCacheMbSuffix": "MiB",
  "settings.imageCacheEnvOverride":
    "SCRYER_IMAGE_CACHE_MAX_BYTES が有効です。その値が適用され、保存した上限は環境変数による上書きを削除した後に適用されます。",
  "settings.imageCacheMaxSizeValidation":
    "画像キャッシュの最大サイズは 1 MiB 以上である必要があります。",
  "settings.clearImageCache": "画像キャッシュを消去",
  "settings.clearingImageCache": "画像キャッシュを消去しています…",
  "settings.imageCacheClearQueued":
    "画像キャッシュのリセットをキューに追加しました。",
  "settings.pluginHttpTrustTitle": "プラグインの HTTPS で信頼する証明書",
  "settings.pluginHttpTrustAdvancedLabel": "高度な機能",
  "settings.pluginHttpTrustStoredCount": "{{count}} 件保存済み",
  "settings.pluginHttpTrustDescription":
    "WASM プラグインの外向き HTTPS 通信で、プライベートまたは自己管理の認証局を追加で信頼します。",
  "settings.pluginHttpTrustWarningTitle":
    "認証局を信頼できる場合にのみ使用してください",
  "settings.pluginHttpTrustWarningBody":
    "これらの証明書は、プラグインの外向きリクエストで HTTPS の信頼範囲を広げます。自分で管理している、または明示的に信頼している認証局のファイルだけをアップロードしてください。",
  "settings.pluginHttpTrustUploadButton": "信頼する証明書をアップロード",
  "settings.pluginHttpTrustClearButton": "すべて消去",
  "settings.pluginHttpTrustEmpty":
    "追加の信頼する証明書はアップロードされていません。",
  "settings.pluginHttpTrustEntryLabel": "信頼する証明書",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "アップロードしたファイルに PEM 証明書ブロックまたは DER 証明書が含まれていませんでした。",
  "settings.pluginHttpTrustUploadTrailingText":
    "アップロードした PEM ファイルに、証明書以外の予期しないテキストが含まれていました。",
  "settings.pluginHttpTrustUploadInvalidCertificate":
    "アップロードした証明書を解析できませんでした。",
  "settings.pluginHttpTrustUploadReadError":
    "アップロードした証明書ファイルを処理できませんでした。",
  "settings.languageChangeTitle": "言語を変更する",
  "settings.languageChangeWarning":
    "{{language}} に変更すると、ライブラリ内のすべてのタイトルのメタデータ (名前、説明、並べ替えタイトル) が新しい言語で再ダウンロードされます。ライブラリのサイズによっては、これには数分かかる場合があります。インターフェースはすぐに変わります。",
  "settings.languageChangeConfirm": "言語を変更する",
  "settings.metadataRehydrationStarted":
    "メタデータのリハイドレーションが開始されました。タイトルはバックグラウンドで更新されます。",
  "settings.metadataLanguageMismatch":
    "タイトルと説明は次の言語で取得されています: {{current}}",
  "settings.metadataLanguageApply": "メタデータに{{language}}を使用",
  "theme.label": "テーマ",
  "theme.light": "ライト",
  "theme.dark": "ダーク",
  "theme.system": "システム",
  "search.globalPlaceholder": "映画、シリーズ、アニメ、設定を検索…",
  "search.globalPlaceholderNoLibrary":
    "映画、シリーズ、アニメ、設定、アクションを検索…",
  "search.overlayPlaceholder":
    "映画、シリーズ、アニメ、ライブラリ、ナビゲーションを検索…",
  "search.overlayPlaceholderNoLibrary":
    "映画、シリーズ、アニメ、設定、アクションを検索…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "グローバル検索",
  "search.subtitle":
    "映画、シリーズ、アニメ、ライブラリ、ナビゲーションを検索します。",
  "search.subtitleNoLibrary":
    "映画、シリーズ、アニメ、設定、アクションを検索します。",
  "search.subtitleWithQuery": "「{{query}}」の結果",
  "search.statusLoading": "「{{query}}」を検索中…",
  "search.statusResultOne": "「{{query}}」の結果 1 件",
  "search.statusResultOther": "「{{query}}」の結果 {{count}} 件",
  "search.statusNoResults": "「{{query}}」に一致するものはありません",
  "search.tabAll": "すべて",
  "search.tabLibrary": "ライブラリ内",
  "search.inLibrary": "ライブラリ内",
  "search.actionsAndSettings": "アクションと設定",
  "search.alreadyInCollection": "すでにコレクション内",
  "search.resultCountOne": "1 件",
  "search.resultCountOther": "{{count}} 件",
  "search.monitored": "モニタリング中",
  "search.unmonitored": "モニタリングなし",
  "search.view": "表示",
  "search.viewAll": "すべて表示",
  "search.add": "追加",
  "search.addToAnotherLibrary": "別のライブラリに追加",
  "search.requestForAnotherLibrary": "別のライブラリにリクエスト",
  "search.chooseLibraryToView": "{{name}} を表示するライブラリを選択",
  "search.footerTip":
    "見つかりませんか？別の語句を試すか、インデクサーを確認してください。",
  "search.searchTips": "検索のヒント",
  "search.tipTitles":
    "映画、シリーズ、アニメ、カタログ、設定セクション、アクション名で検索します。",
  "search.tipTitlesNoLibrary":
    "映画、シリーズ、アニメ、設定セクション、アクション名で検索します。",
  "search.tipTabs":
    "タブでライブラリ、ナビゲーション、カタログ種別に絞り込めます。",
  "search.tipTabsNoLibrary":
    "タブでナビゲーションまたはカタログ種別に絞り込めます。",
  "search.tipIndexers":
    "メタデータ結果にないタイトルをインデクサーで探す前に、広めの語句を試してください。",
  "search.noMatchesFor": "「{{query}}」に一致するものはありません",
  "search.emptyHint":
    "別の映画、シリーズ、アニメ、カタログ名、設定セクション、アクションを試してください。",
  "search.emptyHintNoLibrary":
    "別の映画、シリーズ、アニメ、設定セクション、アクションを試してください。",
  "search.minimumQueryTitle": "続けて入力",
  "search.minimumQueryHint":
    "ライブラリとメタデータを検索するには2文字以上入力してください。",
  "search.minimumQueryHintNoLibrary":
    "メタデータを検索するには2文字以上入力してください。",
  "search.noCatalogMatches": "管理対象のカタログマッチはまだありません。",
  "search.noMetadataMatches":
    "このセクションにメタデータマッチはまだありません。",
  "search.alreadyCataloged": "カタログ登録済み",
  "search.cataloged": "カタログ済み",
  "search.unavailable": "利用不可",
  "search.configureAdd": "追加オプションを設定",
  "search.request": "リクエスト",
  "search.requesterPrompt": "観たい作品を検索…",
  "search.requesterHint":
    "タイトルを2文字以上入力して、観たい作品をリクエストしてください。",
  "search.requesterNoMatches":
    "見つかりませんか？表記を確認するか、別のタイトルをお試しください。",
  "search.requesting": "リクエスト中…",
  "search.addConfigLibrary": "ライブラリ",
  "search.addConfigQualityProfile": "品質プロファイル",
  "search.addConfigRootFolder": "ルートフォルダ",
  "search.addConfigSeasonFolder": "シーズンフォルダ",
  "search.addConfigMinAvailabilityNoReleaseDate":
    "公開日はまだわかっていません。自動検索は公開日が判明するまで待機します。",
  "search.addConfigMonitorType": "モニタータイプ",
  "search.addConfigNoQualityProfiles": "品質プロファイルが設定されていません。",
  "search.seasonFolder.enabled": "有効",
  "search.seasonFolder.disabled": "無効",
  "search.monitorType.monitored": "モニタリング",
  "search.monitorType.unmonitored": "モニタリングなし",
  "search.monitorType.futureEpisodes": "今後のエピソード",
  "search.monitorType.missingAndFutureEpisodes": "未取得 + 今後のエピソード",
  "search.monitorType.allEpisodes": "すべてのエピソード",
  "search.monitorType.firstSeason": "シーズン 1",
  "search.monitorType.pilot": "パイロットエピソード",
  "search.monitorType.allSeasonPilots": "各シーズンの第 1 話",
  "search.monitorType.none": "なし",
  "search.monitorType.advanced": "詳細",
  "monitorSelection.seasons": "シーズン",
  "monitorSelection.seriesMovies": "シリーズ映画",
  "monitorSelection.specials": "スペシャル",
  "monitorSelection.season": "シーズン {{number}}",
  "monitorSelection.seasonNamed": "シーズン {{number}}: {{name}}",
  "monitorSelection.selectAll": "すべて選択",
  "monitorSelection.clear": "クリア",
  "monitorSelection.retry": "再試行",
  "monitorSelection.loading": "シーズンを読み込んでいます…",
  "monitorSelection.loadFailed":
    "このタイトルのシーズンを読み込めませんでした。",
  "monitorSelection.noSeasons": "このタイトルのシーズンは返されませんでした。",
  "monitorSelection.unavailable":
    "詳細なモニタリングには TVDB の一致が必要ですが、この結果にはありません。",
  "monitorSelection.emptyHint":
    "シーズンまたはシリーズ映画を少なくとも 1 つ選択してください。",
  "monitorSelection.summaryPrefix": "リクエスト内容: {{selection}}",
  "monitorSelection.summaryMovies": "映画: {{movies}}",
  "search.adding": "追加中…",
  "search.facetMovie": "映画",
  "search.facetSeries": "シリーズ",
  "search.facetAnime": "アニメ",
  "search.metadataSearch": "メタデータ検索",
  "toast.catalogAdded": "カタログに追加しました",
  "toast.catalogAddedAutoSearch": "自動検索をキューに追加しました。",
  "toast.releaseGrabbed": "リリースを取得しました",
  "toast.titleImported": "タイトルをインポートしました",
  "toast.viewInCatalog": "カタログで表示",
  "toast.viewInActivity": "アクティビティで表示",
  "label.back": "戻る",
  "label.close": "閉じる",
  "label.copy": "コピー",
  "label.copied": "コピーしました",
  "label.dismiss": "閉じる",
  "pwa.offline": "オフラインです。一部の機能が利用できない場合があります。",
  "pwa.updateAvailable":
    "Scryerの新しいバージョンが利用できます。再読み込みすると適用されます。",
  "pwa.reload": "再読み込み",
  "pwa.installApp": "Scryerをインストール",
  "pwa.iosInstallHint":
    "共有ボタンをタップし、「ホーム画面に追加」を選択してインストールします。",
  "smgUpgrade.deprecatedTitle": "Scryer の更新をおすすめします",
  "smgUpgrade.deprecatedBody":
    "この Scryer のバージョンはまもなくサポートが終了します。Scryer を使い続けるには、早めにアップグレードしてください。",
  "smgUpgrade.blockedTitle": "Scryer の更新が必要です",
  "smgUpgrade.blockedBody":
    "この Scryer のバージョンはサポートされなくなりました。Scryer を使い続けるには、今すぐアップグレードしてください。",
  "smgUpgrade.minimumVersion": "サポートされる最低バージョン: {{version}}",
  "smgUpgrade.deadline": "サポート終了日: {{date}}",
  "smgUpdate.title": "Scryer の更新があります",
  "smgUpdate.body":
    "現在のバージョンは {{current}} です。最新バージョンは {{latest}} です。",
  "smgUpdate.releaseNotes": "リリースノート",
  "title.addAndQueue": "タイトルを追加してキューに入れる",
  "title.addToCatalog": "カタログに追加",
  "title.name": "タイトル名",
  "title.namePlaceholder": "TVDBでタイトル検索",
  "title.facet": "タイプ",
  "title.manageMovies": "映画を管理",
  "title.manageSeries": "シリーズを管理",
  "title.manageAnime": "アニメを管理",
  "title.monitored": "モニタリング中",
  "title.unmonitored": "モニタリング対象外",
  "title.ended": "終了しました",
  "title.continuing": "継続中",
  "title.upcoming": "今後の予定",
  "title.backToFacet": "{{facet}}に戻る",
  "title.notFound": "タイトルが見つかりません。",
  "title.noPoster": "ポスターなし",
  "title.addedAt": "追加日 {{date}}",
  "title.monitorAction": "モニター",
  "title.unmonitorAction": "モニター解除",
  "title.renameAction": "名前を変更",
  "title.moveAction": "移動",
  "title.filterPlaceholder": "管理タイトルをフィルター",
  "title.loading": "データ未読み込み",
  "title.noManaged": "このセクションにタイトルがありません。",
  "title.statusTemplate": "{{count}}件のタイトルを読み込みました。",
  "title.contextPanelTitle": "タイトル詳細",
  "title.contextTitleList": "タイトル一覧",
  "title.contextListDisclosure": "一覧",
  "title.showTitleList": "一覧を表示",
  "title.sortBy": "並べ替え",
  "title.sortAscending": "昇順",
  "title.sortDescending": "降順",
  "title.sameFilmAsSeriesMovie":
    "{{titles}} のシリーズ映画としても管理されています。",
  "title.sameFilmAsMovieTitle": "映画としても管理されています: {{titles}}。",
  "title.sameFilmBeforeAdd":
    "すでに {{titles}} のシリーズ映画として管理されています。",
  "title.sameFilmMarker": "映画としても管理中",
  "title.hideTitleList": "一覧を隠す",
  "title.contextForYouTitle": "ライブラリからのおすすめ",
  "title.contextForYouTop": "トップ",
  "title.contextPopular": "人気",
  "title.contextForYouTopMoviesThisWeek": "今週のトップ映画",
  "title.contextForYouTopSeriesThisWeek": "今週のトップシリーズ",
  "title.contextForYouTopAnimeThisWeek": "今週のトップアニメ",
  "title.contextForYouGenre": "{{genre}} が好きなあなたへ",
  "title.contextForYouTag": "{{tag}} が好きなあなたに",
  "title.contextForYouAcclaimed": "高評価 - ライブラリにないもの",
  "title.contextForYouCompleteCollection": "コレクションを完成させる",
  "title.contextForYouReasonTop": "ライブラリとの一致度が高い",
  "title.contextForYouReasonWeekly": "今週のライブラリの傾向",
  "title.contextForYouReasonGenre": "あなたの {{genre}} の棚に合う",
  "title.contextForYouReasonTag": "あなたの {{tag}} の棚に合う",
  "title.contextForYouReasonAcclaimed": "評価が高く、ライブラリにない",
  "title.contextForYouReasonCollection": "所有しているコレクションの一部",
  "title.contextForYouEmptyTitle": "まだおすすめはありません",
  "title.contextForYouEmptyBody":
    "タイトルを追加またはスキャンして、このライブラリ表示を作成してください。",
  "title.topBilledCast": "主なキャスト",
  "title.dubCast": "吹き替えキャスト",
  "title.dubCastLanguage": "言語",
  "title.contextMoreLikeThis": "似ているタイトル",
  "title.contextBlockedReleases": "ブロックされたリリース",
  "title.clearBlockedRelease": "{{releaseName}} をブロックリストから削除",
  "title.clearBlockedReleaseHint":
    "このリリースをブロックリストから削除して、再び取得できるようにします",
  "title.markedBadFile": "不良としてマーク済み",
  "title.badFileEntry": "不良ファイル（{{size}}）",
  "title.unmarkBadFile": "不良ファイル {{releaseName}} のマークを解除",
  "title.unmarkBadFileAction": "不良のマークを解除",
  "title.unmarkBadFileHint":
    "このファイルのマークを解除して、同じ内容を再びインポートできるようにします。",
  "title.contextAdded": "追加済み",
  "title.columns": "列",
  "title.toggleColumns": "列の表示を切り替え",
  "title.table.groupCore": "基本",
  "title.table.groupRatings": "評価",
  "title.table.groupMedia": "メディア",
  "title.table.groupOperational": "運用",
  "title.table.facet": "タイプ",
  "title.table.library": "ライブラリ",
  "title.table.monitored": "モニタリング",
  "title.table.qualityTier": "品質",
  "title.table.profile": "プロファイル",
  "title.table.episodes": "エピソード",
  "title.table.year": "年",
  "title.table.runtime": "上映時間",
  "title.table.avgRuntime": "平均再生時間",
  "title.table.episodeProgressTooltip": "{{owned}} / {{total}} エピソード",
  "title.table.episodeProgressExpectedTooltip":
    "{{onDisk}} / {{expected}} エピソード（合計: {{total}}）",
  "title.table.status": "状態",
  "title.table.root": "ルート",
  "title.table.popularity": "人気",
  "title.table.resolution": "解像度",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "音声コーデック",
  "title.table.size": "サイズ",
  "title.viewModeToggle": "表示モード",
  "title.viewModeCompact": "コンパクト",
  "title.viewModePosterTable": "リスト",
  "title.viewModePoster": "ポスター表示",
  "title.viewModeGraph": "グラフ表示",
  "libraryGraph.regionLabel": "ライブラリグラフ",
  "libraryGraph.resetView": "グラフ全体を表示",
  "libraryGraph.clustersLabel": "クラスター",
  "libraryGraph.clusterAroundTitle": "{{title}} の周辺",
  "libraryGraph.unplaced": "未分類のタイトル",
  "libraryGraph.collapsedCluster": "{{name}}（{{count}} タイトル）",
  "libraryGraph.linkedBy": "つながりの理由",
  "libraryGraph.empty":
    "この表示のタイトルはまだライブラリグラフに含まれていません。",
  "libraryGraph.edgeKind.semantic": "類似",
  "libraryGraph.edgeKind.sequel": "続編",
  "libraryGraph.edgeKind.prequel": "前日譚",
  "libraryGraph.edgeKind.coWatch": "一緒に視聴されることが多い",
  "libraryGraph.edgeKind.relation": "関連",
  "libraryGraph.edgeKind.affinity": "共通の関心: {{label}}",
  "libraryGraph.edgeKind.sharedTaste": "共通の関心",
  "libraryGraph.edgeKind.other": "つながり",
  "libraryGraph.edgeKind.recommendation": "おすすめ",
  "libraryGraph.notBuilt": "ライブラリグラフはまだ作成されていません。",
  "libraryGraph.builtByDiscoverySync":
    "グラフは「ディスカバリーの同期」ジョブが作成します。",
  "discovery.refusal.neighborTargetKeyUnsupported":
    "この作品はこれ以上探索できません。",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "この作品はこのライブラリのメディアの種類と一致しないため、ここでは探索できません。",
  "libraryGraph.moreLikeThisEmpty": "似た作品はまだありません。",
  "libraryGraph.backToOverview": "概要に戻る",
  "libraryGraph.findingMoreLikeThis": "似た作品を探しています…",
  "libraryGraph.reason.recommendedBy": "{{sources}} でおすすめ",
  "libraryGraph.reason.similarOn": "{{sources}} で類似",
  "libraryGraph.reason.shares": "共通点: {{terms}}",
  "libraryGraph.recommendationGroupsLabel": "おすすめのグループ",
  "libraryGraph.notInLibrary": "ライブラリにありません",
  "libraryGraph.inLibrary": "ライブラリにあります",
  "libraryGraph.focusedOutsideLibrary": "{{title}}、ライブラリにありません",
  "libraryGraph.trailLabel": "探索済み",
  "libraryGraph.canvasLabel":
    "ライブラリグラフ。矢印キーでクラスター内の作品を移動し、Enter で開きます。",
  "title.bulkSelectionCount": "{{count}} 件選択中",
  "title.bulkSelectionPanelTitle": "一括選択",
  "title.bulkEditTitle": "選択したタイトルを編集",
  "title.bulkEditDescription":
    "選択した {{count}} 件のタイトルに変更を適用します。",
  "title.bulkDeleteTitle": "選択したタイトルを削除",
  "title.bulkDeleteDescription":
    "選択した {{count}} 件のタイトルをカタログから削除します。",
  "title.bulkRenameTitle": "選択したタイトルの名前を変更",
  "title.bulkRenameDescription":
    "選択した {{count}} 件のタイトルの名前変更をプレビューして適用します。",
  "title.selectTitle": "{{name}} を選択",
  "title.menuOpen": "開く",
  "title.menuSelect": "選択",
  "title.menuDeselect": "選択解除",
  "title.menuActionsFor": "{{name}} の操作",
  "title.selectAllTitles": "表示中のタイトルをすべて選択",
  "title.seasonMonitored": "シーズンモニタリング中",
  "title.episodeMonitored": "エピソードモニタリング中",
  "title.seriesMovieMonitored": "シリーズ映画をモニタリング中",
  "title.deleteFilesOnDisk": "ディスク上のファイルを削除",
  "title.seasonsAndEpisodes": "シーズンとエピソード",
  "title.noTrackedSeasons": "この作品ではまだ追跡中のシーズンがありません。",
  "title.fetchingData": "データを取得中",
  "title.files": "ファイル",
  "title.noFilesTracked": "追跡中のファイルはありません。",
  "title.noFilesTrackedHint":
    "ディスク上のファイルを検出するにはライブラリスキャンを実行してください。",
  "title.configureRootFoldersHint":
    "このライブラリをスキャンする前に、作品区分の設定でルートデータフォルダーを設定してください。",
  "title.invalidRootFoldersTitle": "無効なルートフォルダーがあります。",
  "title.invalidRootFoldersHint":
    "ライブラリのスキャンを実行する前に、メディアタイプの設定で、設定済みのルートデータフォルダーを修正してください。",
  "title.configureRootFoldersButton": "ルートデータフォルダーを設定",
  "title.descriptionUnavailable": "説明はありません。",
  "title.canon": "正史",
  "title.mixed": "混在",
  "title.specials": "特別編",
  "title.seasonNumber": "シーズン {{number}}",
  "title.episodeRange": "第{{start}}話 - 第{{end}}話",
  "title.episodeCountOne": "{{count}}話",
  "title.episodeCountOther": "{{count}}話",
  "title.contextReleaseSearchSummary":
    "{{releaseCount}} 件のリリース · {{indexerCount}} 個のインデクサーを検索",
  "title.contextReleaseSearchProgress":
    "{{releaseCount}} 件のリリース · インデクサー {{done}}/{{total}}",
  "title.contextReleaseSearchSummaryDetailed":
    "{{releaseCount}} 件のリリース · {{searched}}/{{total}} 個のインデクサーを検索",
  "title.contextReleaseSearchIndexerFailures":
    "{{count}} 個のインデクサーが失敗しました: {{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "{{count}} 個のインデクサーをスキップしました: {{names}}",
  "title.contextReleaseSearchIndexerPartlySearched":
    "{{count}} 個のインデクサーはクエリの割り当てを超えたため、一部のみ検索しました: {{names}}",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}: {{seconds}} 秒後に再度問い合わせできます",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "有効な Usenet ダウンロードクライアントがないため、{{count}} 件の Usenet リリースを非表示にしました: {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "有効なトレントのダウンロードクライアントがないため、{{count}} 件のトレントリリースを非表示にしました: {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "有効な HTTP ダウンロードクライアントがないため、{{count}} 件の直接ダウンロードのリリースを非表示にしました: {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "有効なダウンロードクライアントのプラグインが読み込まれていないため、{{count}} 件の Usenet リリースを非表示にしました: {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "有効なダウンロードクライアントのプラグインが読み込まれていないため、{{count}} 件のトレントリリースを非表示にしました: {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "有効なダウンロードクライアントのプラグインが読み込まれていないため、{{count}} 件の直接ダウンロードのリリースを非表示にしました: {{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "受け付ける有効なダウンロードクライアントがないため、{{count}} 件のリリースを非表示にしました: {{names}}",
  "title.noReleasesFound": "{{name}} のリリースは見つかりませんでした。",
  "title.searchNeedsDownloadClientTitle":
    "検索にはダウンロードクライアントが必要です",
  "title.searchNeedsDownloadClientDescription":
    "このタイトルページで検索またはインタラクティブ検索を使う前に、少なくとも 1 つのダウンロードクライアントを設定してください。",
  "title.searchNeedsDownloadClientAction": "ダウンロードクライアントを開く",
  "title.qualityProfile": "品質プロファイル",
  "title.rootFolder": "ルートフォルダ",
  "title.catalogFilters.allRootFolders": "すべてのルートフォルダー",
  "title.catalogFilters.selectedCount": "{{count}} 件選択中",
  "title.catalogFilters.minimumYear": "最小の公開年",
  "title.catalogFilters.maximumYear": "最大の公開年",
  "title.catalogFilters.loadError":
    "フィルターオプションを更新できませんでした。",
  "title.catalogFilters.retry": "フィルターオプションを再試行",
  "title.defaultRootFolder": "デフォルト（{{path}}）",
  "title.inheritDefault": "デフォルトを継承",
  "title.inheritQualityProfile": "継承（{{name}}）",
  "title.monitoredSection": "モニタリング中の{{facet}}",
  "title.searchReleasesAction": "リリースを検索",
  "title.queueLatest": "最新をキューに追加",
  "search.addConfigRequiredAudio": "必須オーディオ言語",
  "search.addConfigPreferredAudio": "優先オーディオ言語",
  "search.addConfigAudioChoose": "言語を選択",
  "search.addConfigAudioRequireNone": "何も必須にしない",
  "search.addConfigInheritLibrary": "ライブラリを継承",
  "title.preferredAudioLanguages": "優先オーディオ言語",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "そのオーディオ言語は Scryer で認識できません。",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "自動バックアップにはバックアップキーが必要です。",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "自動バックアップがオンの間は自動バックアップキーを消去できません。先に自動バックアップをオフにしてください。",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "自動バックアップのキーを同じリクエストで置き換えとクリアの両方を行うことはできません。",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "自動バックアップのキーは空白以外の文字で 8 文字以上である必要があります。",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID":
    "バックアップのパスはディレクトリである必要があります。",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE":
    "バックアップのパスに書き込めません。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "この品質プロファイルはグローバルの既定値のため削除できません。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "ライブラリがリクエスト用にこの品質プロファイルを許可しているため削除できません。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "ライブラリがこの品質プロファイルを使用しているため削除できません。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "この品質プロファイルはメディアタイプに設定されたプロファイルのため削除できません。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "保留中のメディアリクエストがこの品質プロファイルを使用しているため削除できません。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "タイトルがこの品質プロファイルを使用しているため削除できません。",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "信頼済みプロキシの保存とリセットを同時に行うことはできません。",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "カタログビューの列は、保存されたデバイスクラスとメディアタイプに一致する必要があります。",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "信頼済み証明書バンドルに読み取り可能な X.509 証明書が含まれていませんでした。",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "フォームログインを有効にする前に、既定の admin のパスワードを変更してください。",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "フォームログインを有効にする前に、有効な完全な管理者のログインを設定してください。",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "収束のサイクルごとのスコープ上限は 1 以上である必要があります。",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "このメディアタイプには既定のライブラリがありません。",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "映画の既定の利用可能性は announced、in_cinemas、released のいずれかにする必要があります。",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED":
    "遅延プロファイル ID は必須です。",
  "error.reason.SETTINGS_DELAY_PROFILE_FACETS_UNREADABLE":
    "この遅延プロファイルの対象となるメディアタイプを読み取れません。有効にする前に、メディアタイプを選択してください。",
  "error.reason.SETTINGS_DELAY_PROFILE_FACET_INVALID":
    "この遅延プロファイルには、Scryer が認識できるメディアタイプのみを選択してください。",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "遅延プロファイルが不明なライブラリを指定しています。",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND":
    "遅延プロファイルが見つかりませんでした。",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "ダウンロードクライアントの各ルーティングエントリには、ダウンロードクライアントを指定する必要があります。",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "信頼済み証明書の各エントリには X.509 証明書がちょうど 1 つ含まれている必要があります。",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY":
    "バックアップディレクトリを作成できませんでした。",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "信頼済み証明書の末尾の PEM の内容を解析できませんでした。",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "信頼済み証明書の PEM ブロックを解析できませんでした。",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "バックアップパスの確認用ファイルを削除できませんでした。",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "ログインなしで実行すると既定の admin アカウントを使用するため、SCRYER_DISABLE_DEFAULT_ADMIN が true の間はフォームログインをオフにできません。先にその設定を削除して再起動してください。",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "履歴の保持日数は 1 以上である必要があります。",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "画像キャッシュの最大サイズは 1 MiB 以上である必要があります。",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "インデクサーの各ルーティングエントリには、インデクサーを指定する必要があります。",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "言語は、英字、数字、ハイフンからなる 16 文字以内の言語コードである必要があります。",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED":
    "このライブラリへのアクセス権がありません。",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND":
    "ライブラリが見つかりませんでした。",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "上限は必須で、0 より大きい値である必要があります。",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "メディア設定の変更が少なくとも 1 つ必要です。",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "メタデータの言語は eng、spa、fra、deu、ita、por、kor、zho、jpn、nld、ces、rus のいずれかである必要があります。",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "「特別編・OVAのモニタリング」はアニメライブラリでのみ使用できます。",
  "error.reason.SETTINGS_MONITOR_SPECIALS_NOT_VALID_FOR_MOVIES":
    "特別編のモニタリングは映画では使用できません。",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "映画のテーブル設定にエピソード列を含めることはできません。",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "映画の公開状況の設定には映画ライブラリが必要です。",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "映画の公開状況の設定には、スコープが movie である必要があります。",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "映画の公開地域は、ISO-3166 の 2 文字の国コードである必要があります。",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "インタープリターは、絶対パスか、パス区切り文字を含まないコマンド名である必要があります。",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "色は #RRGGBB 形式の 16 進カラーである必要があります。",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "パスワードの最小文字数は 8 以上である必要があります。",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "権限のグループが無効です。数値のグループ ID が範囲外です。",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "この設定がグローバルから継承しない場合は、ペルソナを選択してください。",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "「インポート時に.plexmatchを書き込み」はシリーズとアニメでのみ使用できます。",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "「インポート時に.plexmatchを書き込み」はシリーズとアニメのライブラリでのみ使用できます。",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED": "品質プロファイルが必要です。",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "この設定がグローバルから継承しない場合は、品質プロファイルを選択してください。",
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "大文字と小文字の違いしかない品質プロファイル ID が 2 つあります。",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "大文字と小文字の違いしかないプロファイル ID があるため、この品質プロファイル ID はあいまいです。",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "品質プロファイル ID は必須です。",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND":
    "品質プロファイルが見つかりませんでした。",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN":
    "不明な品質プロファイルです。",
  "error.reason.SETTINGS_RECYCLE_BIN_FREE_SPACE_THRESHOLD_OUT_OF_RANGE":
    "ごみ箱の空き容量のしきい値が範囲外です。",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "ごみ箱のパスが安全ではないか、管理対象のメディアと重なっています。",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "ごみ箱の保持期間は 1～3650 日である必要があります。",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "リクエストの品質プロファイルに不明なものがあります。",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "再収束のバックストップを負の値にすることはできません。",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED":
    "ルートフォルダーのパスは必須です。",
  "error.reason.SETTINGS_ROOT_REQUIRED":
    "ルートフォルダーが少なくとも 1 つ必要です。",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "シーズンフォルダーはシリーズとアニメのライブラリでのみ有効です。",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "シーズンフォルダーのテンプレートはシリーズとアニメでのみサポートされています。",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "セッションの有効期間は 1～365 日である必要があります。",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "この設定値は無効です。権限マスクには 3 桁または 4 桁の 8 進数を指定します。",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "ソースは必須です。",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "字幕の最小スコアの割合は 0～100 である必要があります。",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "字幕の検索間隔は 1 時間以上である必要があります。",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "字幕同期の最大オフセットを負の値にすることはできません。",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "字幕同期のしきい値の割合は 0～100 である必要があります。",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "テーブルの列の順序は 0 以上である必要があります。",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED":
    "サポートされていないテーブル列があります。",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "タイトル画像キャッシュの更新はすでに実行中です。",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "信頼する証明書バンドルには、PEM でエンコードされた X.509 証明書が含まれている必要があります。",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "信頼する証明書バンドルに含められるのは X.509 証明書の PEM ブロックだけです。",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "少なくとも 1 つのメディアタイプを表示したままにする必要があります。",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED":
    "少なくとも 1 つのメディアタイプをオンのままにする必要があります。",
  "error.reason.SETTINGS_ADULT_CONTENT_NOT_ALLOWED":
    "このインスタンスでは成人向けコンテンツが許可されていません。",
  "error.reason.SETTINGS_FACET_DISABLED":
    "このメディアタイプはこのインスタンスでオフになっています。",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "テーブルの列設定に同じ列が複数回含まれています。",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "品質プロファイルを表示する権限がありません。",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "ごみ箱の設定を表示する権限がありません。",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "検証の設定を表示する権限がありません。",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "アーカイブプラグインはこの字幕アーカイブ形式をサポートしていません。",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "アーカイブプラグインの出力が出力ルートの外に出ました。",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "字幕アーカイブにサポートされている字幕ファイルが含まれていませんでした。",
  "error.reason.SUBTITLES_EXISTING_SUBTITLE_NOT_DOWNLOADED":
    "Scryer がダウンロードしていない字幕がそのパスに既にあります。そのまま残しました。",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "ファイルが小さすぎるため、字幕用のファイルハッシュを計算できません。",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND":
    "メディアファイルが見つかりませんでした。",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "有効な字幕プロバイダーが設定されていません。",
  "error.reason.SUBTITLES_PROFILE_CUTOFF_NOT_IN_PROFILE":
    "カットオフはプロファイルの言語のいずれかである必要があります。",
  "error.reason.SUBTITLES_PROFILE_DEFAULT_NOT_DELETABLE":
    "既定の字幕プロファイルは削除できません。",
  "error.reason.SUBTITLES_PROFILE_IN_USE":
    "この字幕プロファイルはまだライブラリまたはタイトルに割り当てられています。",
  "error.reason.SUBTITLES_PROFILE_NAME_REQUIRED":
    "字幕プロファイルには名前が必要です。",
  "error.reason.SUBTITLES_PROFILE_NAME_TAKEN":
    "この名前は別の字幕プロファイルで使われています。",
  "error.reason.SUBTITLES_PROFILE_NOT_FOUND":
    "字幕プロファイルが見つかりませんでした。",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "字幕のサイドカーをシンボリックリンクにすることはできません。",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "字幕アーカイブに含まれるファイルが多すぎます。",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "字幕アーカイブに同じ順位の字幕ファイルが複数あります。",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "字幕のアーティファクトに含まれるファイルが多すぎます。",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "字幕のアーティファクトがネストまたは入力の上限を超えています。",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "字幕のアーティファクトを展開すると 128 MiB の上限を超えます。",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "サポートされていない字幕アーティファクトの形式です。",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED":
    "サポートされていない字幕形式です。",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "字幕の言語コードが無効です。",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "この種類のプロバイダーに対応する字幕プラグインがインストールされていません。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "字幕プロバイダーの設定項目を少なくとも 1 つ指定する必要があります。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "字幕プロバイダーの設定は有効な JSON オブジェクトである必要があります。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "字幕プロバイダーの設定名を空にすることはできません。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "字幕プロバイダーの設定が見つかりませんでした。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "この字幕プロバイダーは設定されていません。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "字幕プロバイダーの種類を空にすることはできません。",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "内容の確認中に字幕のサイドカーが変更されました。",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "字幕のサイドカーが内容確認のサイズ上限を超えています。",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "字幕のサイドカーは通常のファイルである必要があります。",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "タイトルが見つかりませんでした。",
  "error.reason.TITLE_NOT_FOUND": "タイトルが見つかりませんでした。",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "ライフサイクル検索には、取得ジョブの実行に対する受理済みのレシートが必要です。",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "手動のクリーンアップにはタイトルとメディアタイプが必要です。",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "ダウンロードは再試行の照合待ちです。",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "再試行中にダウンロードの紐付けが変更されました。照合が必要です。",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "このダウンロードにはまだ確定した識別情報がないため、ソースは保持されたままです。",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "ダウンロードの再試行はこのジョブを所有していません。",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "ダウンロードの送信が見つかりませんでした。",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND":
    "インポートが見つかりませんでした。",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "解放を要求している間にインポートが変更されました。キューを更新してください。",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "インポートを再試行するダウンロードが見つかりませんでした。",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "このダウンロードはまだインポート中です。完了してからソースを解放してください。",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "このダウンロードの別のインポートがソースを保持しています。キューを更新してください。",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND": "操作が見つかりませんでした。",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "パスワードの再試行は照合待ちです。紐付けは保持されています。",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "再試行の応答は別のダウンロードのものです。照合が必要です。",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "再試行の応答が確認済みの進行状況と矛盾しています。照合が必要です。",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "このダウンロードはすでにソースのクリーンアップが担当しています。",
  "error.ruleUnknownInputPath":
    "不明なルール入力パスです: {{path}}。ドキュメントに記載されたフィールドを選択してください。",
  "error.ruleDynamicInputPath":
    "このルール入力パスは静的に解決できません: {{path}}。フィールド名を直接指定してください。",
  "error.rulePackageRequired":
    "ルールでは、割り当てられたパッケージを宣言する必要があります。",
  "error.ruleInputImportUnsupported":
    "ルール入力を別名でインポートせず、input を直接参照してください。",
  "error.ruleActionValueNotLiteral":
    "このヘッドには単純なリテラルを代入してください。引用符で囲んだ文字列、set_lease_days には整数、タグと音声言語のヘッドには引用符で囲んだ文字列のリストです。",
  "error.ruleActionValueInvalid":
    "このヘッドの値は無効です。名前は空にできず、タグは有効なタグラベルである必要があり、リースは 0～3650 日で、モニタリングと言語の値は Scryer が提供するものである必要があります。",
  "error.ruleActionUnknownQualityProfile":
    "この名前の品質プロファイルがないため、ルールで適用できません。",
  "error.ruleActionUndefinedTag":
    "このタグは 設定 › タグ で定義されていないため、ルールの適用時に除外されます。",
  "settings.regoSnippet.shapeRequest":
    "条件が成り立つときに、承認で書き込むリースを設定します。",
  "settings.regoSnippet.tagRequest":
    "条件が成り立つときに、リクエストされたタイトルにタグを付けます。",
  "error.ruleHostHelperRedefined":
    "days_since は Scryer が提供するため、再定義できません。独自のヘルパーには別の名前を付けてください。",
  "error.ruleUnreferencedRule":
    "このルールはアクションではなく、ソース内のほかの箇所からも使われていません。アクションのつもりだった場合はスペルを確認してください。",
  "error.ruleMatchRequired":
    "このライフサイクルマッチャーにはブール値の match ルールを定義してください。",
  "error.ruleVoteRequired":
    "このリクエストルールには、投票（approve、deny、manual）、承認内容を調整する値、または add_tags を定義してください。",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "アクションかアクションシーケンスのどちらか一方を選択してください。",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED":
    "アクションまたはアクションシーケンスを選択してください。",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "シーケンスを作成するには、アクションシーケンスの入力を使用してください。",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "アクションシーケンスのスキーマバージョンを負の値にすることはできません。",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "モニタリング解除のステップで指定できるのは、子項目のオプションだけです。",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "モニタリング解除のステップに子項目を含めるかどうかを選択してください。",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "品質プロファイルのステップで指定できるのは、対象のプロファイルだけです。",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "このステップの対象の品質プロファイルを選択してください。",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "検索のステップで指定できるのは、検索条件だけです。",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "このステップの検索条件を選択してください。",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "タグのステップで指定できるのは、タグだけです。",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED":
    "このステップのタグを選択してください。",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "このアクションステップはパラメーターを受け付けません。",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "プレビューのリース期間か無期限のリースのどちらか一方を選択してください。",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "発表済み、劇場公開、リリース済みのいずれかの公開状況を選択してください。",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "最低公開状況は映画にのみ設定できます。",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "シーズンフォルダーはシリーズまたはアニメにのみ設定できます。",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "リリースの番号付けはシリーズまたはアニメにのみ設定できます。",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "ライブラリの番号付けはシリーズまたはアニメにのみ設定できます。",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "詳細なモニタリングはシリーズまたはアニメにのみ設定できます。",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "詳細なモニタリングの対象として、シーズンまたはシリーズ映画を少なくとも 1 つ選択してください。",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "シーズンやシリーズ映画を選ぶには、詳細なモニタリングを使用してください。",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "サポートされているメタデータ言語を選択してください。",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "検索オプションは 32 個までしか選択できません。",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "検索用の別名は、制御文字を含まない 1～200 文字である必要があります。",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "設定済みのライブラリのルートを選択してください。",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "タイトルのライブラリにあるルートを選択してください。",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE":
    "タイトルのライブラリを利用できません。",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "サポートされている検索言語を選択してください。",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID":
    "設定は有効な JSON である必要があります。",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "通知の設定は有効な JSON である必要があります。",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "メディアサーバーでのログインを有効にする前に、フォームログインを有効にしてください。",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "この操作には OAuth セッションを使用してください。",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING":
    "ディレクトリが存在しません。",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE":
    "ディレクトリを読み取れません。",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE":
    "ディレクトリを開けません。",
  "error.reason.INTERFACE_RULE_ACTION_INVALID":
    "ライフサイクルのアクション定義が無効です。",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID":
    "リクエストルールのサンプルが無効です。",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "自動検索には、タイトルと任意のシーズンが必要で、ウォンテッドのフィルターは指定できません。",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE":
    "ディレクトリの絶対パスを選択してください。",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY":
    "ディレクトリを選択してください。",
  "lists.refusal.routeAudioLanguageUnknown":
    "ルートのオーディオ言語は Scryer で認識できません。",
  "lists.refusal.syncCapInvalid":
    "同期ごとの最大タイトル数は 1 以上である必要があります。",
  "lists.refusal.disabled":
    "このリストはオフになっています。同期するにはオンにしてください。",
  "lists.refusal.exclusionIdsRequired": "除外には ID が 1 つ以上必要です。",
  "lists.refusal.exclusionTitleRequired": "除外にはタイトルが必要です。",
  "lists.refusal.accountRequired": "接続済みのアカウントを選択してください。",
  "lists.refusal.accountReconnectRequired":
    "このアカウントを引き続き使用するには、再接続してください。",
  "lists.refusal.accountProviderMismatch":
    "そのアカウントは別のプロバイダーのものです。",
  "lists.refusal.accountIdentityMissing":
    "プロバイダーがアカウントの所有者を示しませんでした。もう一度接続してください。",
  "lists.refusal.accountIdentityUnverified":
    "アカウントを確認できませんでした。再接続してください。",
  "lists.refusal.accountLinkingUnsupported":
    "このプロバイダーはアカウントの接続に対応していません。",
  "lists.refusal.accountLinkOriginInvalid":
    "このアドレスからはアカウントの紐付けを開始できません。",
  "lists.refusal.accountLinksTooMany":
    "完了待ちのアカウント接続が多すぎます。いずれかを完了するか期限切れになるのを待ってから、もう一度接続してください。",
  "lists.refusal.accountLinkResultInvalid":
    "プロバイダーの応答を使用できませんでした。接続をやり直してください。",
  "lists.refusal.accountLinkIssuerInvalid":
    "応答がプロバイダーから来たものではありませんでした。接続をやり直してください。",
  "lists.refusal.accountKeyUnsupported":
    "このプロバイダーのアカウントはキーでは接続しません。",
  "lists.refusal.accountKeyRequired":
    "このプロバイダーは自分のキーで接続しますが、インストールされているプロバイダープラグインはキーを求めません。管理者がプラグインを更新する必要があります。",
  "lists.refusal.accountKeyInvalid":
    "キーの形式ではないようです。スペースを含めず 1 行で貼り付けてください。",
  "lists.refusal.accountKeyRejected":
    "プロバイダーがそのキーを受け付けませんでした。すべてコピーしたか確認してから、もう一度お試しください。",
  "lists.refusal.accountAuthUnavailable":
    "このサーバーではアカウントの接続を利用できません。",
  "lists.refusal.accountAuthAccessDenied":
    "プロバイダーがアクセスを許可しませんでした。もう一度接続して、リクエストを承認してください。",
  "lists.refusal.accountAuthAuthorizationFailed":
    "プロバイダーが承認を受け付けませんでした。接続をやり直してください。",
  "lists.refusal.accountAuthBusy":
    "Scryer は現在、多数のアカウント接続を処理しています。しばらくしてからもう一度お試しください。",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "Scryer のサインインサービスがこのサーバーを確認できませんでした。数分後にもう一度お試しください。繰り返し発生する場合は、管理者がサーバーの時計が正しいことと、インターネットに接続できることを確認してください。",
  "lists.refusal.accountAuthInvalidProviderApp":
    "このサーバー独自のプロバイダー用アプリのコールバックアドレスが、Scryer を開いているアドレスと一致しません。管理者がプロバイダーの設定で修正する必要があります。",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "プロバイダーの応答を使用できませんでした。接続をやり直してください。",
  "lists.refusal.accountAuthInvalidRequest":
    "接続リクエストを使用できませんでした。接続をやり直してください。",
  "lists.refusal.accountAuthProviderNotConfigured":
    "このプロバイダーはまだアカウント接続用に設定されていません。管理者がプロバイダーの設定を完了する必要があります。",
  "lists.refusal.accountAuthProviderRejected":
    "プロバイダーが接続を拒否しました。接続をやり直してください。",
  "lists.refusal.accountAuthProviderUnavailable":
    "プロバイダーが現在応答していません。後でもう一度お試しください。",
  "lists.refusal.accountAuthRateLimited":
    "プロバイダーから Scryer にリクエストの頻度を下げるよう求められました。1 分待ってから、もう一度お試しください。",
  "lists.refusal.accountAuthReconnectRequired":
    "プロバイダーはこのサインインを受け付けなくなりました。接続をやり直してください。",
  "lists.refusal.accountAuthRelayUnavailable":
    "Scryer のサインインサービスが現在応答していません。後でもう一度お試しください。",
  "lists.refusal.accountAuthTransportUnavailable":
    "このサーバーからプロバイダーに接続できませんでした。インターネット接続を確認してから、もう一度お試しください。",
  "lists.refusal.accountAuthUnsupported":
    "このプロバイダーのアカウントは、この方法では接続できません。",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "このプロバイダーは独自のアプリを受け付けません。管理者がプロバイダーの設定から削除する必要があります。",
  "lists.refusal.providerAppUnsupported":
    "このプロバイダーは独自のアプリを受け付けません。",
  "lists.refusal.providerAppRedirectInvalid":
    "リダイレクト URI が有効な URL ではありません。",
  "lists.refusal.providerAppIncomplete":
    "プロバイダーアプリには、クライアント ID、プロバイダーが必要とする場合はシークレット、有効なアカウントのコールバック URI が必要です。",
  "requests.requestedAudioLanguages": "リクエストされたオーディオ言語",
  "requests.requestedRequiredAudio": "必須: {{languages}}",
  "requests.requestedPreferredAudio": "優先: {{languages}}",
  "requests.requestedMonitorType": "リクエストされたモニタリング",
  "requests.libraryDefaultProfile": "ライブラリのデフォルト",
  "requests.updated": "更新日時",
  "requests.status.pending": "保留中",
  "requests.status.approved": "承認済み",
  "requests.status.canceled": "キャンセル済み",
  "status.requestApproved": "{{name}} を承認しました。",
  "status.requestApprovedSearchFailed":
    "{{name}} を承認しましたが、ウォンテッドの検索はキューに追加されませんでした: {{error}}",
  "status.requestDismissed": "{{name}} のリクエストを却下しました。",
  "status.requestUpdated": "{{name}} のリクエストを更新しました。",
  "status.requestCanceled": "{{name}} のリクエストをキャンセルしました。",
  "title.requiredAudioLanguages": "必須オーディオ言語",
  "title.originalAudioLanguagePerTitle": "オリジナル言語（タイトルごと）",
  "title.requiredAudioLanguagesFacetInfo":
    "これらの言語は、このファセットのリリース選択およびインポート検証中に適用されます。",
  "title.fixMatchHeading": "メタデータの一致を修正",
  "title.fixMatchAction": "一致を修正",
  "title.fixMatchDescriptionMovie":
    "この映画の TVDB の一致を修正します。ローカルのタイトル名とフォルダー名は変わりません。",
  "title.fixMatchDescriptionSeries":
    "このタイトルの TVDB 一致を修復します。ローカルのタイトルとフォルダー名は変わりません。",
  "title.fixMatchDialogTitle": "一致を修正",
  "title.fixMatchDialogDescription":
    "{{name}} の TVDB の一致を修復します。ローカルのタイトルとフォルダー名は変わりません。シリーズとアニメはシーズンとエピソードを内部的に再構築します。",
  "title.fixMatchUnnamed": "このタイトル",
  "title.fixMatchSearchPlaceholder": "TVDB タイトルを検索",
  "title.fixMatchCurrentTvdbId": "現在の TVDB ID",
  "title.fixMatchCurrentTvdbNone": "なし",
  "title.fixMatchSearching": "メタデータを検索しています…",
  "title.fixMatchNoResults": "一致するメタデータが見つかりませんでした。",
  "title.fixMatchSelected": "選択済み",
  "title.fixMatchChoose": "選ぶ",
  "title.fixMatchApplying": "一致を修正しています…",
  "title.fixMatchApply": "一致を適用",
  "title.fixMatchSearchFailed": "メタデータの検索に失敗しました。",
  "title.fixMatchApplyFailed": "タイトルの一致の修正に失敗しました。",
  "title.changeFolderHeading": "フォルダーを変更",
  "title.changeFolderDescription":
    "このタイトルが所有する既存のフォルダーを修正します。ファイルは移動されません。",
  "title.changeFolderAction": "フォルダーを変更",
  "title.changeFolderDialogTitle": "フォルダーを変更",
  "title.changeFolderDialogDescription":
    "{{name}} に属するフォルダーを選択してください。Scryer は所有権を割り当て直してフォルダーを再スキャンします。ファイルは移動されません。",
  "title.changeFolderLibrary": "ライブラリ",
  "title.changeFolderCurrentFolder": "現在のフォルダー",
  "title.changeFolderCurrentFolderUnknown":
    "フォルダーを選択すると表示されます",
  "title.changeFolderCurrentRoot": "現在のルート",
  "title.changeFolderCurrentRootUnknown": "不明",
  "title.changeFolderRootLabel": "ルート",
  "title.changeFolderRootScopeHelp":
    "選択できるのは、このタイトルのライブラリのルート内にあるフォルダーだけです。",
  "title.changeFolderNoRoots":
    "このタイトルのライブラリには参照できるルートがありません。",
  "title.changeFolderBrowseLoading": "フォルダーを読み込んでいます…",
  "title.changeFolderBrowseEmpty": "ここにサブフォルダーはありません。",
  "title.changeFolderBrowseFailed": "フォルダーの一覧を取得できませんでした。",
  "title.changeFolderUp": "1つ上の階層へ",
  "title.changeFolderOpen": "開く",
  "title.changeFolderSelectPrompt":
    "変更をプレビューするフォルダーを選択してください。",
  "title.changeFolderPreviewLoading": "選択したフォルダーを確認しています…",
  "title.changeFolderPreviewFailed":
    "フォルダー変更のプレビューに失敗しました。",
  "title.changeFolderSelectedFolder": "選択したフォルダー",
  "title.changeFolderOwnershipUnowned":
    "このフォルダーを所有しているタイトルはありません。",
  "title.changeFolderOwnershipThisTitle":
    "このタイトルはすでにこのフォルダーを所有しています。",
  "title.changeFolderOwnershipAnother":
    "{{name}} がこのフォルダーを所有しています。",
  "title.changeFolderNoOpHelp":
    "何も送信されません。別のフォルダーを選ぶか、このダイアログを閉じてください。",
  "title.changeFolderTrackedMediaCurrent":
    "現在のフォルダー内の管理対象メディア: {{count}}",
  "title.changeFolderTrackedMediaSelected":
    "選択したフォルダー内の管理対象メディア: {{count}}",
  "title.changeFolderNoFilesMoved":
    "ファイルは移動されません。変更されるのはフォルダーの一致と、そこから導かれるメディアの関連付けだけです。",
  "title.changeFolderConflictHeading":
    "このフォルダーはすでに別のタイトルに属しています",
  "title.changeFolderChooseResolution":
    "続行するには「フォルダーを交換」または「フォルダーを引き継ぐ」を選択してください。",
  "title.changeFolderSwapAction": "フォルダーを交換",
  "title.changeFolderSwapExplanation":
    "{{owner}} がこのタイトルの現在のフォルダーを取得し、このタイトルが {{folder}} を取得します。両方のタイトルが再スキャンされます。",
  "title.changeFolderTakeOverAction": "フォルダーを引き継ぐ",
  "title.changeFolderTakeOverExplanation":
    "このタイトルが {{folder}} を取得します。{{owner}} はフォルダーを失って未一致となり、保留中のインポートでの修復が必要になります。",
  "title.changeFolderConfirm": "フォルダーを変更",
  "title.changeFolderApplying": "フォルダーを変更しています…",
  "title.changeFolderApplyFailed": "フォルダーの一致を変更できませんでした。",
  "title.changeFolderOutcomeAssigned":
    "{{name}} は現在 {{folder}} を所有しています。",
  "title.changeFolderOutcomeSwapped":
    "{{name}} と {{other}} がフォルダーを交換しました。",
  "title.changeFolderOutcomeAlreadyOwned":
    "{{name}} はすでにそのフォルダーを所有していたため、変更はありません。",
  "title.changeFolderDetachedMedia":
    "{{count}} 件のメディアの関連付けが解除されました。",
  "title.changeFolderScanSummary":
    "スキャン: {{scanned}} 件走査 • {{matched}} 件一致 • {{imported}} 件取り込み • {{unmatched}} 件未一致",
  "title.changeFolderDisplacedNote":
    "{{name}} は {{folder}} を失い、現在は未一致です。保留中のインポートで修復してください。理由は「フォルダーの所有権がユーザーによって変更されました」と表示されます。",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "フォルダーの所有権がユーザーによって変更されました",
  "pendingImports.folderOwnershipChangedHelp":
    "このフォルダーは別のタイトルに割り当てられたため、このタイトルにはフォルダーがありません。タイトルを開いて「フォルダーを変更」で正しいフォルダーを指定するか、「無視」でこの項目を非表示にしてください。",
  "pendingImports.ownershipConflictHelp":
    "このタイトルは {{folder}} に割り当てられています。このフォルダーのファイルをそこへ移動するか、重複したフォルダーを削除してから、再スキャンしてください。",
  "pendingImports.bindEpisodes": "エピソードを紐付け",
  "pendingImports.bindPreviewLoadFailed":
    "紐付けのプレビューを読み込めませんでした",
  "pendingImports.bindFailed": "保留中のインポートを紐付けできませんでした。",
  "pendingImports.selectAtLeastOneEpisode":
    "エピソードを少なくとも 1 つ選択してください。",
  "pendingImports.loadingEpisodeBindings":
    "エピソードの紐付けを読み込んでいます...",
  "pendingImports.parsedHints": "解析されたヒント:",
  "pendingImports.parsedHintSeason": " シーズン {{season}}",
  "pendingImports.parsedHintEpisodes": " • エピソード {{episodes}}",
  "pendingImports.parsedHintAbsolute": " • 通し番号 {{absolute}}",
  "pendingImports.useSuggested": "候補を使用",
  "pendingImports.specials": "スペシャル",
  "pendingImports.seasonNumber": "シーズン {{number}}",
  "pendingImports.selectSeason": "シーズンを選択",
  "pendingImports.bindSelectedEpisodes": "選択したエピソードを紐付け",
  "pendingImports.episodeNumberLabel": "エピソード {{number}}",
  "pendingImports.title": "保留中のインポート",
  "pendingImports.description":
    "正しいメタデータの一致を選択して、{{facet}} の不一致のディスク上の項目を解決します。",
  "pendingImports.unresolvedCountOne": "未解決 1 件",
  "pendingImports.unresolvedCountOther": "未解決 {{count}} 件",
  "pendingImports.loading": "保留中のインポートをロードしています…",
  "pendingImports.loadFailed": "保留中のインポートをロードできませんでした。",
  "pendingImports.empty": "このファセットには保留中のインポートはありません。",
  "pendingImports.path": "パス",
  "pendingImports.searchPlaceholder": "メタデータのタイトルを検索する",
  "pendingImports.searchYearLabel": "年",
  "pendingImports.searchYearPlaceholder": "年",
  "pendingImports.searchYearClear": "年をクリア",
  "pendingImports.searchYearHint":
    "年はスキャン結果から取得しています。ファイル名の年が間違っている場合は、クリアして検索範囲を広げてください。",
  "pendingImports.searching": "メタデータを検索しています…",
  "pendingImports.searchFailed": "メタデータの検索に失敗しました。",
  "pendingImports.searchRequestFailed":
    "メタデータの検索に失敗しました: {{error}}",
  "pendingImports.noSearchResults":
    "一致するメタデータが見つかりませんでした。",
  "pendingImports.searchAction": "検索と一致",
  "pendingImports.match": "一致",
  "pendingImports.alreadyInLibrary": "このライブラリに登録済み",
  "pendingImports.attachToExistingTitle": "既存のタイトルに関連付け",
  "pendingImports.attachSuccess":
    "保留中のインポートを {{name}} に関連付けました。",
  "pendingImports.ignoredSection": "無視したインポート",
  "pendingImports.ignore": "無視",
  "pendingImports.ignoreConfirmTitle": "インポートを無視しますか？",
  "pendingImports.selectItem": "{{name}} を選択",
  "pendingImports.selectAll": "すべてのインポートを選択",
  "pendingImports.bulkIgnoreConfirmTitle": "選択したインポートを無視しますか？",
  "pendingImports.bulkIgnoreConfirmDescription":
    "選択した {{count}} 件のインポートを「無視したインポート」に移動しますか？",
  "pendingImports.bulkIgnoreResult":
    "{{ignored}} 件のインポートを無視しました。{{failed}} 件は失敗しました。",
  "pendingImports.ignoreSuccess": "{{name}} のインポートを無視しました。",
  "pendingImports.ignoreFailed": "保留中のインポートを無視できませんでした。",
  "pendingImports.resolveSuccess":
    "{{name}} の保留中のインポートが解決されました。",
  "pendingImports.resolveFailed": "保留中のインポートを解決できませんでした。",
  "pendingImports.prev": "前の",
  "pendingImports.next": "次",
  "pendingImports.pageRange": "{{start}} – {{end}} / {{total}}",
  "pendingImports.library": "ライブラリ:",
  "pendingImports.knownTitle": "既知のタイトル:",
  "pendingImports.reason.invalid_title_folder_ownership":
    "タイトルフォルダーの復旧が必要です",
  "pendingImports.invalidOwnershipHelp":
    "このタイトルは、ライブラリのルートまたはその親を誤って自分のフォルダーとしています。アクティビティでタイトルフォルダーの復旧を確認してください。元のファイルは保持されています。記録されたルートにファイルを移動しないでください。",
  "pendingImports.reason.no_acceptable_metadata_match":
    "十分に一致するメタデータの検索結果がありませんでした",
  "pendingImports.reason.title_already_owns_another_folder":
    "タイトルはすでに別のフォルダーを所有しています",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "メタデータの検索でこのフォルダーの外部 ID を解決できませんでした。次回のスキャンで再試行します",
  "pendingImports.reason.LIBRARY_SCAN_ANIME_PENDING":
    "このアニメのメタデータはまだ収集中です。次回のスキャンでこのフォルダーを再確認します",
  "pendingImports.reason.LIBRARY_SCAN_GATEWAY_UNAVAILABLE":
    "メタデータサービスは現在このフォルダーの ID を検索できませんでした。次回のスキャンで再試行します",
  "pendingImports.reason.LIBRARY_SCAN_ANIDB_RECORD_UNAVAILABLE":
    "このフォルダーの AniDB ID に対応する利用可能な情報が AniDB にありません",
  "pendingImports.reason.LIBRARY_SCAN_ANIDB_ID_UNKNOWN":
    "このフォルダーの AniDB ID は AniDB に存在しません",
  "pendingImports.reason.LIBRARY_SCAN_MAL_ID_UNKNOWN":
    "このフォルダーの MyAnimeList ID に対応するシリーズが見つかりませんでした",
  "pendingImports.reason.LIBRARY_SCAN_ANIME_CREATE_DISABLED":
    "メタデータサービスは現在、AniDB または MyAnimeList の ID からのシリーズ追加を行っていません",
  "tvdb.searchResults": "TVDB検索結果",
  "tvdb.searchPrompt": "上にタイトルを入力してTVDBを検索してください。",
  "tvdb.searchByTvdb": "TVDB検索",
  "nzb.searchResultsFor": "{{name}}のNZB結果",
  "nzb.audioLanguagePreferred": "優先言語",
  "nzb.audioLanguagePreferredRank": "優先言語 #{{rank}}",
  "nzb.audioLanguageNotPreferred": "優先言語なし",
  "nzb.audioLanguageOptionalHits": "任意 +{{count}}",
  "nzb.audioLanguageHint": "オーディオ言語の優先設定に対するこのリリースの順位",
  "nzb.noResultsYet": "リリースマッチはまだありません。",
  "nzb.currentFile": "現在のファイル",
  "nzb.searchFailed": "リリース検索に失敗しました。",
  "nzb.queue": "キュー",
  "nzb.movieAvailabilityWarning": "自動検索は待機中です: {{reason}}",
  "nzb.queueAdditionalFile": "追加ファイルとしてキュー",
  "nzb.noConsideredResults": "品質プロファイルを通過したリリースがありません。",
  "nzb.showScoringLog": "スコアリングログを表示",
  "nzb.hideScoringLog": "スコアリングログを非表示",
  "nzb.score": "スコア",
  "nzb.recommended": "おすすめ",
  "nzb.size": "サイズ",
  "nzb.scoringLog": "スコアリングログ",
  "nzb.total": "合計",
  "media.posterAlt": "{{name}}のポスター",
  "activity.filterBarLabel": "ダウンロードアクティビティのフィルター",
  "activity.import": "インポート",
  "activity.activity": "アクティビティ",
  "activity.history": "履歴",
  "activity.running.title": "Scryer で実行中",
  "activity.running.waiting": "待機中のトランスコード: {{count}}",
  "activity.running.showAllFailures": "すべての失敗を表示 ({{count}})",
  "activity.running.dismissAll": "すべて閉じる",
  "activity.running.openRun": "ジョブで表示",
  "activity.jobs.runsInScryer": "Scryer で実行",
  "activity.jobs.runsOnWorker": "{{worker}} で実行",
  "activity.jobs.finishesAt": "終了予定 {{value}}",
  "activity.jobs.pause": "一時停止",
  "activity.jobs.resume": "再開",
  "activity.jobs.cancel": "キャンセル",
  "activity.jobs.controlFailed": "ジョブを変更できませんでした。",
  "activity.jobs.retryFailed": "ジョブを再試行できませんでした。",
  "activity.jobs.services.title": "バックグラウンドサービス",
  "activity.jobs.services.wantedWalk": "ウォンテッドの巡回",
  "activity.jobs.services.titleHydration": "タイトルのメタデータ",
  "activity.jobs.services.posterOverlays": "ポスターオーバーレイ",
  "activity.jobs.services.mediaServerPlayback": "メディアサーバーとの照合",
  "activity.jobs.services.downloadQueue": "ダウンロードキュー",
  "activity.jobs.services.weaverBridge": "Weaver ブリッジ",
  "activity.jobs.services.jobScheduler": "ジョブスケジューラー",
  "activity.jobs.services.libraryRefresh": "ライブラリの更新",
  "activity.jobs.services.artworkSchedule": "アートワークのエンコード",
  "activity.jobs.services.fullHashBackfill": "完全ハッシュの補完",
  "activity.jobs.services.subtitleSchedule": "字幕の検索",
  "activity.jobs.services.autoBackupSchedule": "自動バックアップ",
  "activity.jobs.services.customJobSchedule": "スケジュールされたスクリプト",
  "activity.jobs.services.manualImports": "手動インポート",
  "activity.jobs.services.downloadDeletes": "ダウンロードの削除",
  "activity.jobs.services.notifications": "通知",
  "activity.jobs.services.navigationBadges": "ナビゲーションのバッジ",
  "activity.jobs.services.storageCapacity": "ストレージ容量",
  "activity.jobs.services.lifecyclePlaybackWatch": "ライフサイクルの再生監視",
  "activity.jobs.services.runtimeHealth": "ランタイムの状態",
  "activity.jobs.services.imageCache": "画像キャッシュ",
  "activity.jobs.services.state.idle": "待機中",
  "activity.jobs.services.state.working": "処理中",
  "activity.jobs.services.state.waiting": "保留中",
  "activity.jobs.services.state.failing": "失敗中",
  "activity.jobs.services.lastActivity": "最終実行 {{value}}",
  "activity.jobs.services.nextWake": "次回起動 {{value}}",
  "activity.jobs.services.noActivity": "Scryer の起動以降、動作はありません",
  "activity.jobs.progress.items": "{{done}} / {{total}} 項目",
  "activity.jobs.progress.files": "{{done}} / {{total}} ファイル",
  "activity.jobs.progress.titles": "{{done}} / {{total}} タイトル",
  "activity.jobs.progress.bytes": "{{done}} / {{total}}",
  "activity.jobs.progress.frames": "{{done}} / {{total}} フレーム",
  "activity.jobs.progress.seconds": "{{done}} / {{total}} エンコード済み",
  "activity.jobs.progressDone.items": "{{done}} 項目",
  "activity.jobs.progressDone.files": "{{done}} ファイル",
  "activity.jobs.progressDone.titles": "{{done}} タイトル",
  "activity.jobs.progressDone.bytes": "{{done}}",
  "activity.jobs.progressDone.frames": "{{done}} フレーム",
  "activity.jobs.progressDone.seconds": "{{done}} エンコード済み",
  "activity.jobs.refusal.notActive": "このジョブはすでに終了しています。",
  "activity.jobs.refusal.notCancellable": "このジョブはキャンセルできません。",
  "activity.jobs.refusal.notPausable": "このジョブは一時停止できません。",
  "activity.jobs.refusal.notPaused": "このジョブは一時停止されていません。",
  "activity.jobs.refusal.cancelRequested":
    "このジョブはすでにキャンセル中です。",
  "activity.jobs.refusal.controlDenied":
    "このジョブを変更できるのは、開始したユーザーまたは管理者のみです。",
  "activity.jobs.refusal.sharedCancelDenied":
    "このジョブはすべてのユーザーのために実行されるため、キャンセルできるのは管理者のみです。",
  "activity.jobs.outcome.cancelled": "キャンセル済み",
  "activity.jobs.outcome.abandoned": "結果を報告せずに停止しました",
  "activity.jobs.imagePhase.waitingForScans":
    "ライブラリスキャンの完了を待機中",
  "activity.jobs.imagePhase.encoding": "アートワークをエンコード中",
  "activity.jobs.imagePhase.refreshingUrls": "アートワークのリンクを更新中",
  "activity.jobs.imagePhase.clearingCache": "画像キャッシュを消去中",
  "activity.jobs.imagePhase.rendering": "ポスターを描画中",
  "activity.jobs.imageOutcome.outsideWindow":
    "夜間の時間帯が終わったため停止しました。残りは次の時間帯に処理されます",
  "activity.jobs.imageOutcome.imagesFailed":
    "一部の画像が失敗しました。後の実行で再試行されます",
  "activity.jobs.imageOutcome.collectionSyncFailed":
    "ポスターは更新されましたが、メディアサーバーへのコレクションの同期に失敗しました",
  "activity.jobs.queuePosition": "待機列の {{position}} 番目 · {{reason}}",
  "transcoding.job.reason.passFailed": "エンコードが繰り返し失敗しました。",
  "transcoding.job.reason.passEnd.ffmpegFailed":
    "エンコードが繰り返し失敗しました: ffmpeg がエラーで終了しました。",
  "transcoding.job.reason.passEnd.stalled":
    "エンコードが繰り返し失敗しました: ffmpeg が長時間進みませんでした。",
  "transcoding.job.reason.passEnd.uploadFailed":
    "エンコードが繰り返し失敗しました: ワーカーが出力を Scryer に送れませんでした。",
  "transcoding.job.reason.passEnd.workerError":
    "エンコードが繰り返し失敗しました: ワーカーが ffmpeg を起動または監視できませんでした。",
  "transcoding.job.reason.passEnd.sourceFailed":
    "エンコードが繰り返し失敗しました: エンコード中にソースの読み取りに失敗しました。",
  "transcoding.job.reason.passEnd.scratchLow":
    "エンコードが繰り返し失敗しました: ワーカーの一時領域の空きが不足しました。",
  "transcoding.job.reason.passEnd.workerPanicked":
    "エンコードが繰り返し失敗しました: 実行中にワーカー自体が異常終了しました。",
  "transcoding.job.reason.passRefused":
    "ワーカーがエンコードの実行を拒否しました。",
  "transcoding.job.reason.workerRefused":
    "ワーカーがジョブを受け付けませんでした。",
  "transcoding.job.reason.sourceSizeOutOfRange":
    "ソースファイルがワーカーの受け付けるサイズより大きいか小さいです。",
  "transcoding.job.reason.sourceUnreadable":
    "ソースファイルを読み取れませんでした。",
  "transcoding.job.reason.sourceChanged":
    "ジョブを登録した後にソースファイルのサイズが変わりました。",
  "transcoding.job.reason.sourceMoved":
    "ジョブを登録した後にソースファイルが置き換えられたか、移動または削除されました。",
  "transcoding.job.reason.assemblyUnavailable":
    "すべての部分がそろいましたが、この Scryer はまだ 1 つのファイルに結合できません。",
  "transcoding.job.reason.assemblyFailed":
    "部分を 1 つのファイルに結合できませんでした。",
  "transcoding.join.reason.inputUnreadable": "部分を読み取れませんでした。",
  "transcoding.join.reason.outputUnwritable":
    "結合したファイルを書き込めませんでした。",
  "transcoding.join.reason.notMatroska":
    "部分が Matroska ファイルではありません。",
  "transcoding.join.reason.malformed": "部分に破損したデータがあります。",
  "transcoding.join.reason.truncated": "部分が途中で終わっています。",
  "transcoding.join.reason.elementTooLarge":
    "部分に、結合で扱える上限より大きい要素があります。",
  "transcoding.join.reason.jobOutOfBounds":
    "ジョブの部分またはトラックが、結合で扱える上限を超えているか、1 つもありません。",
  "transcoding.join.reason.timestampScaleMismatch":
    "部分のタイムスタンプの単位がそろっていません。",
  "transcoding.join.reason.timestampOutOfRange":
    "結合したファイルに収まらないタイムスタンプがあります。",
  "transcoding.join.reason.unknownTrack":
    "部分に、宣言していないトラックのパケットがあります。",
  "transcoding.join.reason.segmentNotVideoOnly":
    "エンコードした映像セグメントに、映像トラックがちょうど 1 本ではありません。",
  "transcoding.join.reason.segmentTrackMismatch":
    "エンコードした映像セグメントのトラックが、最初のセグメントのものと異なります。",
  "transcoding.join.reason.segmentTurnMismatch":
    "エンコードした映像セグメントの映像の回転が、ソースと異なります。",
  "transcoding.join.reason.segmentEmpty":
    "エンコードした映像セグメントにフレームがありません。",
  "transcoding.join.reason.segmentNotKeyStart":
    "エンコードした映像セグメントがキーフレームから始まっていません。",
  "transcoding.join.reason.segmentOverlap":
    "エンコードした映像セグメントが前のセグメントと重なっています。",
  "transcoding.join.reason.segmentGap":
    "エンコードした 2 つの映像セグメントの間に隙間があります。",
  "transcoding.join.reason.segmentTooLong":
    "エンコードした映像セグメントのフレーム数が、結合で扱える上限を超えています。",
  "transcoding.join.reason.sideLayoutMismatch":
    "音声と字幕の部分のトラックが、最初の部分と異なります。",
  "transcoding.join.reason.ledgerMismatch":
    "音声と字幕の部分の記録が、各トラックをちょうど 1 回ずつ挙げていません。",
  "transcoding.join.reason.sideResumeMismatch":
    "音声と字幕の部分が、記録にあるパケットから再開していません。",
  "transcoding.join.reason.sideResumeNotKey":
    "音声と字幕の部分が、キーパケットではないパケットからトラックを再開しています。",
  "transcoding.join.reason.sideOverlap":
    "音声と字幕の部分が前の部分と重なっています。",
  "transcoding.join.reason.sidePieceShort":
    "音声と字幕の部分が、記録上残すべきパケットより前で終わっています。",
  "transcoding.join.reason.metadataAttachmentsMissing":
    "フォントなどソースの添付ファイルが、それを運ぶはずの部分にありません。",
  "transcoding.join.reason.appendPlanInvalid":
    "本編の部分を結合する計画が正しくありません。",
  "transcoding.join.reason.appendTrackMismatch":
    "本編の部分にトラックがないか、代わりに別のストリームが入っています。",
  "transcoding.join.reason.appendSeamCheckFailed":
    "本編の 2 つの部分のつなぎ目で、トラックの隙間か重なりが上限を超えています。",
  "transcoding.join.reason.appendDurationMismatch":
    "トラックの長さが本編の長さと合いません。",
  "transcoding.join.reason.appendFramesMissing":
    "本編の部分で、映像または音声トラックのフレームが欠けています。",
  "transcoding.join.reason.appendNotMonotonic":
    "音声トラックのタイムスタンプが逆戻りしています。",
  "transcoding.join.reason.appendRecordMismatch":
    "コピーの進行記録が別のコピーのものか、読み取れません。",
  "transcoding.join.reason.appendRecordIo":
    "コピーの進行記録を読み書きできませんでした。",
  "transcoding.join.reason.appendOutputShort":
    "動画ファイルが進行記録の示す長さより短くなっています。",
  "transcoding.join.reason.appendIncomplete":
    "本編のすべての部分を追加する前にコピーが終わりました。",
  "transcoding.join.reason.appendDvLayerMismatch":
    "本編の部分で、Dolby Vision のベースレイヤーとエンハンスメントレイヤーが対になっていません。",
  "transcoding.join.reason.appendDvLayerMalformed":
    "Dolby Vision のレイヤーを読み取ったとおりに結合できませんでした。",
  "transcoding.job.reason.waitingForScratchSpace":
    "Scryer のトランスコード用一時フォルダーの空き容量を待っています。",
  "transcoding.job.reason.passEnd.stopTimedOut":
    "エンコードが繰り返し失敗しました: 停止を指示しても ffmpeg が終了しませんでした。終了するまで、ワーカーは別のエンコードを受け付けません。",
  "transcoding.job.reason.passEnd.fieldScanTimedOut":
    "エンコードが繰り返し失敗しました: ソースの映像がインターレースかどうかを調べるサンプリングが時間内に終わりませんでした。",
  "transcoding.job.reason.sourceInterlaced":
    "ソース映像はインターレースです。エキスパート プロファイルのエンコード、または長さが不明なソースのエンコードではインターレース解除を行わないため、ジョブを開始しませんでした。",
  "transcoding.job.reason.sourceInterlacedOrder":
    "ソース映像はインターレース ({{order}}) です。エキスパート プロファイルのエンコード、または長さが不明なソースのエンコードではインターレース解除を行わないため、ジョブを開始しませんでした。",
  "transcoding.job.reason.sourceInterlacedCounted":
    "ソース映像はインターレースです: 読み取った {{pictures}} 枚のうち {{interlaced}} 枚がインターレースでした。エキスパート プロファイルのエンコード、または長さが不明なソースのエンコードではインターレース解除を行わないため、ジョブを開始しませんでした。",
  "transcoding.job.reason.sourceScanUnknown":
    "解析でソース映像のピクチャを読み取っていないため、インターレースかどうか判断できません。ファイルを再解析すると判断できます。",
  "transcoding.job.reason.sourceScanUnknownCodec":
    "解析でソースの {{codec}} 映像のピクチャを読み取っていないため、インターレースかどうか判断できません。ファイルを再解析すると判断できます。",
  "transcoding.job.fieldOrder.topFirst": "トップフィールドファースト",
  "transcoding.job.fieldOrder.bottomFirst": "ボトムフィールドファースト",
  "transcoding.job.reason.waitingForScratchSpaceBytes":
    "Scryer のトランスコード用一時フォルダーの空き容量を待っています: 空き {{available}}、必要 {{required}}。",
  "transcoding.job.reason.notFound": "トランスコードジョブはもう存在しません。",
  "transcoding.job.reason.mediaFileNotFound":
    "メディアファイルはもう存在しません。",
  "transcoding.job.reason.profileNotFound":
    "トランスコードプロファイルはもう存在しません。",
  "transcoding.job.reason.alreadyQueued":
    "このファイルには、まだ終わっていないトランスコードがあります。",
  "transcoding.job.reason.queueFull":
    "トランスコードキューがいっぱいです。キュー内のジョブが終わるまでお待ちください。",
  "transcoding.job.reason.queueFullMax":
    "トランスコードキューがいっぱいです: 終わっていないジョブは最大 {{max}} 件までです。",
  "transcoding.job.reason.sourceNotAnalyzed":
    "ファイルがまだ解析されていないため、ストリームがわかりません。先に解析してください。",
  "transcoding.job.reason.sourceAnalysisFailed":
    "このファイルの解析結果は古いリリースのもので、再解析に失敗しました。ファイルが破損しているか、途中で終わっているか、映像がありません。",
  "transcoding.job.reason.waitingForSource":
    "ソースファイルの読み取りを待っています。ファイルを読み取れるようになるとジョブが開始します。",
  "transcoding.job.reason.waitingToPlan":
    "Scryer はこのジョブを準備できませんでした。ジョブはキューに残ります。",
  "transcoding.job.sourceFolderAway":
    "ライブラリフォルダーの内容を一覧できません。共有がマウントされていない可能性があります。",
  "transcoding.job.reason.sourceGiveUp":
    "{{time}} までにファイルを読み取れない場合、ジョブは終了します。",
  "transcoding.job.reason.queueFromTitle":
    "タイトルからファイルをもう一度キューに追加してください。",
  "transcoding.job.sourceCause.readersBusy":
    "ほかのファイルをまだ読み取り中のため、このファイルの読み取りは試行されませんでした。",
  "transcoding.job.sourceCause.missing": "ファイルがパスにありません。",
  "transcoding.job.sourceCause.unreachable":
    "ディスクまたは共有が応答しません。",
  "transcoding.job.sourceCause.timedOut":
    "ファイルの読み取りに時間がかかりすぎました。",
  "transcoding.job.sourceCause.permissionDenied":
    "Scryer にファイルを読み取る権限がありません。",
  "transcoding.job.sourceCause.io":
    "ファイルの読み取り中にディスクまたは共有で障害が発生しました。",
  "transcoding.job.reason.sourceFormatUnsupported":
    "トランスコードはこのファイルのコンテナーを読み取れません。",
  "transcoding.job.reason.nothingToChange":
    "これはリマックスプロファイルで、Blu-ray または DVD ディスクのみをコピーします。メディアファイルはそのままにします。",
  "transcoding.job.reason.expertEncoderUnknown":
    "エキスパートの映像引数に、トランスコードで実行するエンコーダーが指定されていません。AV1 または HEVC のエンコーダーを -c:v で指定してください。",
  "transcoding.job.reason.expertEncoderUnknownNamed":
    "エキスパートの映像引数に指定された {{encoder}} は、トランスコードでは実行しません。AV1 または HEVC のエンコーダーを -c:v で指定してください。",
  "transcoding.job.reason.expertDurationUnknown":
    "エキスパートの映像エンコードにはファイルの長さが必要ですが、解析で取得できませんでした。ファイルを再解析してください。",
  "transcoding.job.reason.expertOutputFormat":
    "エキスパートのエンコード結果が Matroska 内の AV1 または HEVC 映像ではなかったため、ライブラリに追加しませんでした。元のファイルは残しています。",
  "transcoding.job.reason.resumeSettingsChanged":
    "これまでに作られた部分は別のパス、別の ffmpeg、または別のソースを使っていたため、この実行は最初からやり直しました。",
  "transcoding.job.reason.resumeOpusNoGrid":
    "ソースの音声には Opus エンコーダーが再開できる位置がないため、そのトラックは最初から作り直されました。",
  "transcoding.job.reason.resumeOpusNoCues":
    "ソースにシーク用のインデックス (Cues) がないため、その Opus トラックは最初から作り直されました。",
  "transcoding.job.reason.resumeOpusPhaseBreak":
    "実行を再開した位置の近くに、ソースの音声と揃う位置がないため、その Opus トラックは最初から作り直されました。",
  "transcoding.job.reason.expertOutputFormatNamed":
    "エキスパートのエンコード結果は {{container}} 内の {{codec}} で、Matroska 内の AV1 または HEVC 映像ではなかったため、ライブラリに追加しませんでした。元のファイルは残しています。",
  "transcoding.job.reason.attachmentsWithoutSideTrack":
    "ファイルに添付ファイルがあり、このコンテナーからはトランスコードで引き継ぐ方法がありません。",
  "transcoding.job.reason.settingUnsupported":
    "プロファイルが、トランスコードではまだ実行できない設定を求めています。",
  "transcoding.job.reason.settingUnsupportedNamed":
    "プロファイルが、トランスコードではまだ実行できない設定を求めています: {{setting}}。",
  "transcoding.job.reason.stateConflict":
    "トランスコードジョブはこの操作を受け付けない状態です。",
  "transcoding.job.reason.scratchPathOutside":
    "記録された一時パスが Scryer のトランスコード用一時フォルダーの外にあるため、削除しませんでした。",
  "transcoding.job.reason.retryUnsupportedSubject":
    "ディスク取り込みのコピーは、ここではなくその取り込みから再度キューに入ります。",
  "transcoding.job.reason.destinationTakenAt":
    "トランスコード結果の配置先 {{destination}} には、すでに別のファイルがあります。何も上書きしていません。",
  "transcoding.job.reason.waitingForFfmpegFix":
    "このジョブを実行できるワーカーはありますが、その ffmpeg はジョブに必要なリリースより古いです。ワーカーの ffmpeg を更新してください。",
  "transcoding.job.reason.placementWaitingForSpace":
    "トランスコード結果は検証済みで保持されていますが、ライブラリのボリュームにまだ空きがありません。",
  "transcoding.job.reason.placementWaitingForSpaceBytes":
    "トランスコード結果は検証済みで保持されていますが、ライブラリのボリュームの空きは {{available}} で、{{required}} 必要です。",
  "transcoding.job.reason.placementWaitingForSpaceNeeds":
    "トランスコード結果は検証済みで保持されていますが、ライブラリのボリュームに必要な {{required}} の空きがまだありません。",
  "transcoding.job.reason.placementWaiting":
    "トランスコード結果は検証済みで保持されていますが、まだライブラリに配置できていません。元のファイルはそのままです。",
  "transcoding.job.reason.placementRetryAt":
    "Scryer は遅くとも {{time}} までに再試行します。",
  "transcoding.job.reason.placementAttempts":
    "これまでの試行回数: {{attempts}}。",
  "transcoding.job.reason.pausedByOperator": "管理者が一時停止しました。",
  "transcoding.job.reason.pausedBySchedule":
    "トランスコードのスケジュール外のため一時停止しました。",
  "transcoding.job.reason.pausedByPauseSwitch":
    "トランスコードが一時停止中のため一時停止しました。",
  "transcoding.job.reason.waitingForSchedule":
    "トランスコードのスケジュールで許可されるのを待っています。",
  "transcoding.job.reason.waitingForPauseSwitch":
    "トランスコードの再開を待っています。",
  "transcoding.job.reason.waitingForWorker": "ワーカーの接続を待っています。",
  "transcoding.job.reason.waitingForFreeWorker":
    "空いているワーカーを待っています。",
  "transcoding.job.reason.waitingForCapableWorker":
    "プロファイルのエンコーダーを持つワーカーを待っています。",
  "transcoding.job.reason.waitingForTenBitEncoder":
    "10 ビット映像を書き出せるエンコーダーを持つワーカーを待っています。",
  "transcoding.job.reason.waitingForDolbyVisionEncoder":
    "プロファイルのエンコーダーで Dolby Vision を書き出せる ffmpeg を持つワーカーを待っています。",
  "transcoding.job.reason.waitingForNewerWorker":
    "このジョブを実行できる新しいワーカーを待っています。",
  "transcoding.job.reason.attachmentsLost":
    "エンコードしたファイルに、ソースにある添付ファイルがありません。",
  "transcoding.job.reason.guardBitDepth":
    "エンコーダーはこのソースに対してプロファイルのビット深度を書き出せません。",
  "transcoding.job.reason.guardFilter":
    "ワーカーの ffmpeg に、エンコードに必要なフィルターがありません。",
  "transcoding.job.reason.guardSubtitle":
    "ワーカーの ffmpeg は、エンコードに必要な字幕トラックを変換できません。",
  "transcoding.job.reason.waitingInQueue": "先のジョブを待っています。",
  "transcoding.job.reason.waitingForWorkerReturn":
    "担当ワーカーの再接続を待っています。",
  "transcoding.job.reason.waitingForDisc":
    "ディスクがドライブに戻されるのを待っています。",
  "transcoding.job.reason.waitingForDiscCopyWorker":
    "ディスクのコピーを持つワーカーを待っています。",
  "transcoding.job.reason.waitingForWorkerScratch":
    "ディスクのコピーを持つワーカーの空き容量を待っています。",
  "transcoding.job.reason.waitingToReadAgain":
    "試行の失敗後、ディスクをもう一度読み取るのを待っています。",
  "transcoding.job.reason.notWorthEncoding":
    "トランスコード結果が元のファイルより小さくないため、ライブラリに追加しませんでした。",
  "transcoding.job.reason.outputRejected":
    "トランスコード結果が検証に失敗したため、ライブラリに追加しませんでした。",
  "transcoding.job.reason.outputTrackMismatch":
    "完成したファイルがソースとの照合チェックに失敗したため、ライブラリに追加しませんでした。元のファイルは残しています。",
  "transcoding.job.outputCheck.tracks":
    "完成したファイルのトラックは {{output}} 本ですが、ソースは {{source}} 本です。",
  "transcoding.job.outputCheck.start":
    "ソースのストリーム {{stream}} は、完成したファイルでは {{output}} ms から始まりますが、ソースでは {{source}} ms から始まります。",
  "transcoding.job.outputCheck.end":
    "ソースのストリーム {{stream}} は、完成したファイルでは {{output}} ms で終わりますが、ソースでは {{source}} ms で終わります。",
  "transcoding.job.outputCheck.packets":
    "完成したファイルでは、ソースのストリーム {{stream}} の映像にフレームがありません。",
  "transcoding.job.outputCheck.segments":
    "エンコードした映像セグメント {{source}} が完成したファイルにありません。結合されたセグメントは {{output}} 個です。",
  "transcoding.job.outputCheck.content":
    "ソースのストリーム {{stream}} はコピーされましたが、ソースの {{source}} ms 以降のパケットが、完成したファイルの {{output}} ms のパケットと異なります。",
  "transcoding.job.outputCheck.contentMissing":
    "ソースのストリーム {{stream}} はコピーされましたが、ソースの {{source}} ms 以降のパケットが完成したファイルにありません。",
  "transcoding.job.outputCheck.turn":
    "ソースの映像は {{source}}° 回転していますが、完成したファイルの映像は {{output}}° 回転しています。",
  "transcoding.job.outputCheck.turnLost":
    "ソースの映像は {{source}}° 回転していますが、完成したファイルの映像ではその回転が失われています。",
  "transcoding.job.reason.placementFailed":
    "トランスコード結果をライブラリに配置できませんでした。元のファイルはそのままです。",
  "transcoding.job.reason.destinationTaken":
    "トランスコード結果の配置先に別のファイルがあります。何も上書きしていません。",
  "transcoding.job.reason.originalNotChosen":
    "品質プロファイルで元のファイルを残すか削除するかが選ばれていないため、元のファイルはそのままです。",
  "transcoding.job.reason.episodeUnlinked":
    "ファイルがどのエピソードにもリンクされていないため、トランスコードは配置されず、元のファイルはそのままです。",
  "transcoding.job.reason.diedWithScryer":
    "Scryer がこのトランスコードを自身で実行中に停止したため、トランスコードは再開されませんでした。",
  "transcoding.job.reason.waitingAfterLostRun":
    "前回の実行がホストまたは接続のために失われたため、次の実行はしばらく待機します。",
  "transcoding.job.reason.waitingAfterLostRunCounted":
    "前回の実行がホストまたは接続のために失われたため ({{count}} 回連続)、次の実行はしばらく待機します。",
  "transcoding.job.reason.runsKeptBeingLost":
    "新しいセグメントを完了しないまま、実行がホストまたは接続のために失われ続けたため、トランスコードを停止しました。",
  "transcoding.job.reason.runsKeptBeingLostCounted":
    "新しいセグメントを完了しないまま、実行がホストまたは接続のために {{count}} 回連続で失われたため、トランスコードを停止しました。",
  "transcoding.job.reason.workerAwayTooLong":
    "ワーカーが Scryer の待機時間より長く離れていたため、トランスコードは別のワーカー用にキューへ戻りました。",
  "transcoding.job.reason.workerAwayTooLongFor":
    "ワーカーが {{minutes}} 分を超えて離れていたため、トランスコードは別のワーカー用にキューへ戻りました。",
  "transcoding.job.reason.diedWithScryerCounted":
    "Scryer 自身が実行するこの段階 ({{phase}}) の間に Scryer が {{count}} 回停止したため、トランスコードを再開しませんでした。",
  "transcoding.job.reason.runPanicked":
    "Scryer の内部エラーによりトランスコードが停止しました。",
  "transcoding.job.reason.ffmpegCrashed":
    "エンコード中に ffmpeg がクラッシュしたため、トランスコードは再試行されず、元のファイルはそのままです。",
  "transcoding.job.reason.discSeamCheckFailed":
    "ディスクの本編の 2 つの部分をきれいにつなげられなかったため、動画ファイルは作成されませんでした。ディスクはそのままです。",
  "transcoding.job.reason.discTrackMismatch":
    "ディスクの本編の一部に他の部分と同じトラックがないため、動画ファイルは作成されませんでした。ディスクはそのままです。",
  "transcoding.job.reason.discSourceChanged":
    "ジョブを登録した後にディスクの動画ファイルが変わったため、動画ファイルは作成されませんでした。インポートは確認待ちで保留されています。",
  "transcoding.job.reason.discCopyGone":
    "ワーカーにディスクのコピーがもうないため、ファイルは作成されませんでした。ディスクをもう一度読み取ってください。",
  "transcoding.job.reason.discTitleChanged":
    "エンコード中にワーカー上のタイトルのファイルが変わったため、ファイルは作成されませんでした。インポートを再試行してください。",
  "transcoding.job.reason.discCopyDamaged":
    "ワーカーにあるディスクのコピーが破損しているため、ファイルは作成されませんでした。ディスクをもう一度読み取ってください。",
  "transcoding.job.reason.discAppendFailed":
    "ディスクの本編の一部を動画ファイルに追加できませんでした。ディスクはそのままです。",
  "transcoding.job.reason.discDolbyVisionNotCarried":
    "ディスクの本編の Dolby Vision を動画ファイルに引き継げませんでした。レイヤーを結合できなかったか、トランスコードプロファイルが音声のみを変換します。動画ファイルは作成されませんでした。ディスクはそのままです。",
  "transcoding.job.reason.discVideoNotCarried":
    "DVD のタイトルの一部に映像がないため、ファイルは作成されませんでした。ディスクはそのままです。",
  "transcoding.job.reason.discAudioNotCarried":
    "DVD のタイトルの音声トラックがどれも映像ファイルに含まれていないため、ファイルは作成されませんでした。ディスクはそのままです。",
  "transcoding.job.reason.dolbyVisionSourceUnsupported":
    "このファイルの Dolby Vision はこのエンコードに引き継げません。HEVC の Dolby Vision プロファイル 7 と 8 は AV1 にも HEVC にも引き継げますが、プロファイル 5 は HEVC にのみ引き継げます。HDR を保持して Dolby Vision を破棄するトランスコードプロファイルを選んでください。",
  "transcoding.job.reason.dolbyVisionSettingUnsupported":
    "このファイルには Dolby Vision があり、引き継げるのは 10 ビットのソフトウェアエンコード (AV1 は SVT-AV1 または libaom、HEVC は x265) だけですが、トランスコードプロファイルの設定がそれを除外しています。",
  "transcoding.job.reason.dolbyVisionLost":
    "トランスコード結果でソースの Dolby Vision が失われたため、ライブラリに追加しませんでした。",
  "transcoding.job.reason.tonemapDolbyVisionIpt":
    "ソースは Dolby Vision プロファイル 5 で、SDR に変換できる HDR10 の映像がありません。",
  "transcoding.job.reason.tonemapSourceUnknown":
    "ソースは HDR ですが、解析結果から PQ か HLG かがわからないため、SDR に変換できません。",
  "transcoding.job.reason.dolbyVisionNeedsMasteringDisplay":
    "x265 はこのファイルの Dolby Vision を HDR10 のマスタリングディスプレイ情報がある場合にのみ書き出せますが、ソースにはありません。元のファイルは残しました。このタイトルには、HDR を保持して Dolby Vision を破棄するトランスコードプロファイルか、AV1 にエンコードするものを選んでください。",
  "transcoding.job.reason.inputSeekFailed":
    "ffmpeg がソースの開始位置へシークできなかったため、出力が誤った時刻から始まるところでした。",
  "transcoding.job.reason.inputSeekLandedLate":
    "ffmpeg のソース内シークが 2 回とも指定時刻より後に着地したため、フレームが指定されたものになりませんでした。",
  "transcoding.job.reason.guardDolbyVision":
    "エンコーダーは Dolby Vision を書き出せません。書き出せるのは SVT-AV1、libaom、x265 のみで、10 ビットに限ります。",
  "transcoding.job.phase.encoding": "エンコード中",
  "transcoding.job.phase.assembling": "部分を結合中",
  "transcoding.job.phase.placing": "検証して配置中",
  "transcoding.job.phase.appending": "ディスクの部分を追加中",
  "transcoding.job.source.mapped":
    "ワーカーのホストでマッピングされたストレージからソースを読み込みます。",
  "transcoding.job.source.link": "リンク経由でソースを読み込みます。",
  "transcoding.job.source.linkFallback":
    "リンク経由でソースを読み込みます: {{reason}}",
  "transcoding.job.sourceFallback.invalid":
    "マッピングされたパスを使用できません",
  "transcoding.job.sourceFallback.inScratch":
    "マッピングされたパスがワーカーの作業フォルダー内にあります",
  "transcoding.job.sourceFallback.notFound":
    "マッピングされたファイルが見つかりません",
  "transcoding.job.sourceFallback.notAFile":
    "マッピングされたパスはファイルではありません",
  "transcoding.job.sourceFallback.permissionDenied":
    "ワーカーにはマッピングされたファイルを読む権限がありません",
  "transcoding.job.sourceFallback.sizeDiffers":
    "マッピングされたファイルのサイズが異なります",
  "transcoding.job.sourceFallback.sampleDiffers":
    "マッピングされたファイルの内容が異なります",
  "transcoding.job.sourceFallback.ioError":
    "マッピングされたファイルの読み込みに失敗しました",
  "transcoding.job.sourceFallback.timedOut":
    "マッピングされたファイルの読み込みに時間がかかりすぎました",
  "transcoding.job.sourceFallback.readFailed":
    "パスの途中でマッピングされたファイルを読めなくなりました",
  "transcoding.job.sourceFallback.failedEarlier":
    "マッピングされたファイルは以前のパスで失敗しました",
  "transcoding.job.sourceFallback.sourceUnreadable":
    "Scryer は確認のためにソースを読めませんでした",
  "transcoding.job.sourceFallback.proofMalformed":
    "ソースの保存済み内容証明が不正です",
  "activity.importFilter.pending": "保留中",
  "activity.importFilter.blocked": "ブロック中",
  "activity.importFilter.failed": "失敗",
  "activity.activityFilter.downloading": "ダウンロード中",
  "activity.activityFilter.queued": "キュー待ち",
  "activity.activityFilter.paused": "一時停止中",
  "activity.activityFilter.postProcessing": "後処理中",
  "activity.activityFilter.seeding": "シード中",
  "activity.activityFilter.warning": "警告",
  "activity.historyFilter.all": "すべて",
  "activity.scryerSubmitted": "Scryer送信",
  "activity.selectAllImportItems": "すべてのインポート項目を選択",
  "activity.selectImportItem": "インポート項目を選択",
  "activity.selectedImportCount": "{{count}} 件選択中",
  "activity.importEmpty": "インポート項目はありません。",
  "activity.activeImport.cancelling": "キャンセル中",
  "activity.activeImport.phase.queued": "インポート待ち",
  "activity.activeImport.phase.extracting": "展開中",
  "activity.activeImport.phase.placing": "配置中",
  "activity.activeImport.phase.copying": "コピー中",
  "activity.activeImport.phase.verifying": "検証中",
  "activity.activeImport.phase.finalizing": "最終処理中",
  "activity.activeImport.showFewer": "実行中のインポートの表示を減らす",
  "activity.activeImport.showMore":
    "実行中のインポートをさらに表示 ({{count}})",
  "activity.seeding.showFewer": "シード中のダウンロードの表示を減らす",
  "activity.seeding.showMore": "シード中のダウンロードをさらに表示 ({{count}})",
  "activity.activityEmpty": "実行中のダウンロードはありません。",
  "activity.queueStale":
    "キューのデータが古くなっています。最後に成功した更新の内容を表示しています。",
  "queue.title": "タイトル",
  "queue.client": "クライアント",
  "queue.status": "ステータス",
  "queue.source": "ソース",
  "queue.progress": "進捗",
  "queue.size": "サイズ",
  "queue.state.queued": "キュー待ち",
  "queue.state.downloading": "ダウンロード中",
  "queue.state.verifying": "検証中",
  "queue.state.repairing": "修復中",
  "queue.state.extracting": "展開中",
  "queue.state.postProcessing": "後処理中",
  "queue.state.paused": "一時停止",
  "queue.state.completed": "完了",
  "queue.state.importedSeeding": "インポート済み · シード中",
  "queue.state.importing": "インポート中",
  "queue.state.importPending": "インポート待ち",
  "queue.state.waitingForDiskSpace": "ディスク容量の空き待ち",
  "activity.refreshTimedOut": "更新がタイムアウトしました",
  "activity.refreshBehind":
    "キューの更新が最新の状態に追いつきませんでした。再試行してください。",
  "activity.retry": "再試行",
  "activity.loadMore": "さらに読み込む",
  "activity.staleData":
    "最後に成功した結果を表示しています。更新に失敗しました。",
  "activity.countUnknown": "要対応のインポート数はまだ取得できません",
  "activity.runningJobs": "長時間実行中のジョブ: {{count}}",
  "activity.countStale": "要対応のインポート数が古い可能性があります",
  "queue.state.importBlocked": "輸入がブロックされました",
  "queue.state.warning": "警告",
  "queue.state.failed": "失敗",
  "queue.state.ignored": "無視",
  "queue.state.unknown": "不明",
  "queue.retryImportNow": "今すぐインポートを再試行",
  "queue.retryImportNowSuccess": "まもなくインポートが実行されます。",
  "queue.retryImportNowFailed": "インポートを再試行できませんでした。",
  "queue.manualImport": "手動インポート",
  "queue.manualImporting": "キューイング中…",
  "queue.transfer.copying": "コピー中",
  "queue.transfer.extracting": "展開中",
  "queue.transfer.finalizing": "最終処理中",
  "queue.manualImportQueued": "手動インポートがキューに追加されました。",
  "queue.manualImportFailed": "手動インポートに失敗しました。",
  "queue.manualImportMultipleEpisodes": "このファイルに複数のエピソード",
  "queue.manualImportMultipleEpisodesLabel":
    "このファイルに複数のエピソードを割り当てる",
  "queue.manualImportApplySuggestions": "すべてに候補を適用",
  "queue.manualImportApplySuggestionsSelected": "選択項目に候補を適用",
  "queue.manualImportSelectAll": "すべて選択",
  "queue.manualImportSelectNone": "選択を解除",
  "queue.manualImportSelectInvert": "選択を反転",
  "queue.manualImportSelectMatching": "一致する項目を選択",
  "queue.manualImportSelectMatchingLabel": "ファイル名に含む…",
  "queue.manualImportSelectedCount": "{{count}} 件選択中",
  "queue.manualImportQueueFiles": "{{count}} 件のファイルをキューに追加",
  "queue.manualImportQueueSelectedFiles":
    "選択した {{count}} 件のファイルをキューに追加",
  "queue.manualImportQueueFiles.one": "{{count}} 件のファイルをキューに追加",
  "queue.manualImportQueueSelectedFiles.one":
    "選択した {{count}} 件のファイルをキューに追加",
  "queue.manualImportSelectedOnlyHint": "選択した行だけがキューに追加されます",
  "queue.manualImportSkipSelected": "選択項目をスキップ",
  "queue.manualImportAssignSelected": "選択項目に対象を割り当て…",
  "queue.manualImportTargetFilterLabel": "インポート対象を絞り込む",
  "queue.manualImportTargetListLabel": "インポート対象",
  "queue.manualImportTargetNoMatches": "一致する対象はありません。",
  "queue.manualImportTargetSelectPlaceholder": "対象を選択…",
  "queue.manualImportScanningFiles": "ファイルをスキャン中…",
  "queue.manualImportExtractingArchives":
    "アーカイブを展開中です。しばらく時間がかかることがあります…",
  "queue.manualImportVerdict.UPGRADE": "アップグレード",
  "queue.manualImportVerdict.EQUAL": "同等の品質",
  "queue.manualImportVerdict.DOWNGRADE": "ダウングレード",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "新しいファイル",
  "queue.manualImportVerdictEstimated": "推定",
  "queue.removeFailed": "削除に失敗しました",
  "queue.manualImportTooltip":
    "手動インポートは対応が必要なキューアイテムで利用できます。",
  "queue.releaseTitle": "リリース",
  "queue.blockReason": "ブロック理由",
  "queue.blockReasonFallbackUnassigned":
    "自動インポートでライブラリのタイトルを特定できませんでした。続行するにはタイトルを割り当ててください。",
  "queue.blockReasonFallbackEpisodic":
    "自動インポートでシーズンとエピソードを一意に特定できませんでした。手動インポートを開き、正しいシーズンとエピソードを割り当ててください。",
  "queue.blockReasonFallbackReview":
    "自動インポートにはオペレーターの確認が必要です。手動インポートを開き、ファイルの割り当てを確認してください。",
  "queue.seeding.stateSeeding": "シード中",
  "queue.seeding.stateGoalMet": "シード目標達成",
  "queue.seeding.stateHeldPrivate": "シード中 · プライベート",
  "queue.seeding.stateNeverRemove": "無期限でシード中",
  "queue.seeding.ratio": "比率 {{value}}",
  "queue.seeding.seedTime": "シード時間 {{value}}",
  "queue.seeding.private": "プライベートトラッカー",
  "queue.seeding.privateTooltip":
    "プライベートトラッカーです。シードプロファイルの目標を達成しない限り、Scryer がこのトレントをクライアントから自動で削除することはありません。",
  "queue.errorCode": "エラーコード",
  "queue.showDetails": "詳細を表示",
  "queue.hideDetails": "詳細を隠す",
  "queue.assignTitle": "タイトルの割り当て",
  "queue.reassignTitle": "タイトルの変更",
  "queue.assignTitleTitle": "ダウンロードタイトルの割り当て",
  "queue.assignTitleDescription":
    "このブロックされたダウンロードが属するライブラリのタイトルを選択してください。 Scryer は割り当て後にインポートを再チェックします。",
  "queue.assignTitlePlaceholder": "タイトルを検索…",
  "queue.assignTitleResults": "一致するタイトル",
  "queue.assignTitleEmpty": "一致するタイトルが見つかりませんでした。",
  "queue.assignTitleSearchHint": "タイトル名を入力して検索…",
  "queue.assignTitleQueued":
    "タイトルが割り当てられました。輸入は再評価されるだろう。",
  "queue.assignTitleFailed": "タイトルの割り当てに失敗しました。",
  "queue.assignTitleBeforeImport":
    "手動インポートを開始する前にタイトルを割り当てます。",
  "queue.ignore": "無視する",
  "queue.dismissImportWarning": "警告を閉じる — シードを続ける",
  "queue.resumeImportTracking": "インポートの追跡を再開",
  "queue.state.importDismissed": "インポートの警告を閉じました",
  "activity.importFilter.dismissed": "閉じた警告",
  "queue.importTrackingFailed": "インポートの追跡を変更できませんでした。",
  "queue.importDismissedSuccess":
    "警告を閉じました。ダウンロードクライアントの項目、シード、ファイルは変更していません。追跡を再開するには「閉じた警告」から探してください。",
  "queue.importTrackingResumed":
    "インポートの追跡を再開しました。通常のインポートのチェックは引き続き適用されます。",
  "queue.importCancelRequested": "インポートのキャンセルを要求しました。",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "閉じられるのはブロックされたインポートだけで、再開できるのは閉じたインポートだけです。キューを更新して、もう一度お試しください。",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "このダウンロードには、確認済みの Scryer の取得履歴がありません。ブロックリストへの追加や削除は行わず、代わりの検索も要求していません。",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "このクライアントの項目は、現在は別のダウンロードのものです。キューを更新して、もう一度お試しください。",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "このダウンロードはすでにインポート、失敗、または無視されたため、警告は変更できません。",
  "queue.ignoreSuccess": "ダウンロードは無視されました。",
  "queue.ignoreFailed": "ダウンロードの無視に失敗しました。",
  "queue.releaseHeldSources": "保持中のソースを解放",
  "queue.releaseHeldSourcesConfirmTitle": "保持中のソースを解放しますか？",
  "queue.releaseHeldSourcesConfirmDescription":
    "{{client}} の {{download}} はインポートが完了しましたが、ソースはまだ保持されています。解放すると、このダウンロードのすべてのインポートの保持が解除されます。一時展開フォルダーは、中の動画がすべてインポート済みで、ほかに使用されていない場合にのみ削除されます。",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}} は完了したダウンロードを削除する設定です。Scryer がインポートを確認すると、このダウンロードとそのファイルはダウンロードクライアントから削除されます。",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}} は完了したダウンロードを保持する設定のため、このダウンロードはダウンロードクライアントに残ります。",
  "queue.releaseHeldSourcesSuccess": "保持中のソースを解放しました。",
  "queue.releaseHeldSourcesFailed": "保持中のソースを解放できませんでした。",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "対応が必要な字幕のためにソースを保持しています。解放すると待機を終了し、警告を消去します。",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "このインポートで置き換えたファイルの削除が完了しなかったため、ソースを保持しています。",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "このダウンロードのアーカイブ展開に失敗し、展開されていないアーカイブは一度もインポートされていません。解放によってダウンロードがインポート済みになり、ダウンロードクライアントが削除できるようになるのは、想定されるすべてのファイルのインポートが証明された場合だけです。一度もインポートされていないものはダウンロードと一緒に削除されます。",
  "queue.releaseHeldSourcesReasonUnknown":
    "これらのソースが保持されている理由の記録がありません。解放によってダウンロードがインポート済みになり、ダウンロードクライアントが削除できるようになるのは、想定されるすべてのファイルのインポートが証明された場合だけです。一度もインポートされていないものはダウンロードと一緒に削除されます。",
  "queue.releaseHeldSourcesTitles": "この解放の対象: {{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}} はシード要件を満たした完了済みダウンロードを削除します。Scryer がインポートを確認すると、このダウンロードとそのファイルはシード完了時に削除されます。",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "解放後に {{client}} がこのダウンロードをどう扱うか判断できませんでした。",
  "queue.releaseHeldSourcesAwaitingImport":
    "保持中のソースを解放しました。ダウンロードは完全にはインポートされていないため、インポートに戻され、何も削除されていません。",
  "queue.releaseHeldSourcesNotSettled":
    "保持中のソースを解放しましたが、ダウンロードを更新できませんでした。完了するにはもう一度解放してください。",
  "queue.releaseHeldSourcesUnproven":
    "保持中のソースを解放しましたが、ダウンロードのすべてのファイルがインポートされたことを証明できないため、インポート済みにはせず、何もクリーンアップしていません。残りをインポートするか、手動で削除してください。",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "保持中のソースを解放しましたが、ダウンロードは確定されず、何もクリーンアップされませんでした。",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "一部の一時展開フォルダーを残しました: {{reasons}}。",
  "queue.releaseHeldSourcesPreservedNotOwned": "所有者を確認できませんでした",
  "queue.releaseHeldSourcesPreservedUnsafe": "想定外または読み取れない内容",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo":
    "インポートされていない動画が含まれています",
  "queue.releaseHeldSourcesPreservedInUse": "別のインポートでまだ必要です",
  "queue.releaseHeldSourcesPreservedUnverified":
    "インポート済みのファイルを確認できませんでした",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "削除に失敗しました",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "ダウンロードのインポートが確認されませんでした",
  "queue.releaseHeldSourcesPreservedLookupIncomplete":
    "すべてのフォルダーを確認できませんでした",
  "queue.markFailedSearchAgain": "ブロックリストに追加、データを削除して再検索",
  "queue.markFailedOnly": "ブロックリストに追加してデータを削除",
  "queue.markFailedSearchSuccess":
    "ブロックリストへの追加とデータの削除を要求しました。再取得は有効です。",
  "queue.markFailedOnlySuccess":
    "再取得なしで、ブロックリストへの追加とデータの削除を要求しました。",
  "queue.markFailedFailed": "ダウンロードを失敗としてマークできませんでした。",
  "queue.bulkIgnoreSuccess": "{{count}} 件のダウンロードを無視しました。",
  "queue.bulkIgnorePartial":
    "{{count}} 件のダウンロードを無視しました。{{failed}} 件は失敗しました。",
  "queue.bulkIgnoreFailed": "選択したダウンロードを無視できませんでした。",
  "queue.pause": "一時停止",
  "queue.pauseSuccess": "ダウンロードを一時停止しました。",
  "queue.pauseFailed": "ダウンロードの一時停止に失敗しました。",
  "queue.resume": "再開",
  "queue.resumeSuccess": "ダウンロードを再開しました。",
  "queue.passwordRetryAccepted":
    "パスワードを更新し、再試行が受け付けられました。",
  "queue.passwordRetryRefused":
    "ダウンロードクライアントが再試行を拒否しました。ダウンロードは保持されています。",
  "queue.passwordRetryUncertain":
    "再試行の結果が不明です。照合を待つ間、ダウンロードは保持されています。再試行は再送信していません。",
  "queue.passwordRetryFailed":
    "パスワードの再試行を開始できませんでした。ジョブを更新して現在の状態を確認してください。",
  "queue.resumeFailed": "ダウンロードの再開に失敗しました。",
  "queue.deleting": "削除中…",
  "queue.deleteQueued": "削除をキューに追加しました。",
  "queue.deleteFailed": "ダウンロードの削除に失敗しました。",
  "queue.removeFromDownloader": "ダウンローダーから削除",
  "queue.deleteConfirmTitle": "ダウンロードを削除",
  "queue.deleteConfirmDescription":
    "このダウンロードをキューから削除しますか？この操作は元に戻せません。",
  "queue.bulkDeleteQueued":
    "{{count}} 件のダウンロードについて、ダウンローダーからの削除をキューに追加しました。",
  "queue.bulkDeletePartial":
    "{{count}} 件のダウンロードの削除をキューに追加しました。{{failed}} 件は失敗しました。",
  "queue.bulkDeleteFailed": "選択したダウンロードを削除できませんでした。",
  "queue.bulkDeleteConfirmTitle": "選択した項目をダウンローダーから削除",
  "queue.bulkDeleteConfirmDescription":
    "選択した {{count}} 件のダウンロードをダウンローダーから削除しますか？ファイルはディスクに残ります。削除に成功すると、それらは無視されます。",
  "queue.removeDialog.deleteFiles": "ダウンロードしたファイルを削除",
  "queue.removeDialog.filesDeleted":
    "ダウンロードクライアントはこのダウンロードと一緒にファイルも削除します。",
  "queue.removeDialog.filesKept":
    "ダウンロードのファイルはディスクに残ります。ダウンローダーの項目だけが削除されます。",
  "queue.seedingWarning.unmet":
    "このトレントはシード目標を達成していません。削除するとすぐにシードが止まります。",
  "queue.seedingWarning.unknown":
    "このトレントがシード目標を達成したかどうか Scryer には判断できません。削除するとすぐにシードが止まります。",
  "queue.markFailedConfirmDescription":
    "リリースはブロックリストに追加され、ダウンロードクライアントはこのダウンロードとそのファイルを削除します。",
  "queue.manualUnavailableForResult":
    "この結果では手動キューイングを利用できません。",
  "queue.belowMinimumSeeders": "このインデクサーの最小シーダー数に足りません。",
  "importHistory.retry": "インポートを再試行",
  "importHistory.retryHelp":
    "ダウンロード済みのファイルを現在の割り当てと品質プロファイルで再評価します。再ダウンロードは行いません。",
  "importHistory.retryWithPassword": "パスワードを指定してインポートを再試行",
  "importHistory.passwordRequired": "パスワードが必要です",
  "importHistory.passwordPlaceholder": "アーカイブのパスワード",
  "importHistory.showPassword": "パスワードを表示",
  "importHistory.hidePassword": "パスワードを隠す",
  "importHistory.retrySuccess": "インポートの再試行を開始しました",
  "system.title": "システムヘルス",
  "system.diagnosticsBundle.download": "診断バンドルをダウンロード",
  "system.diagnosticsBundle.preparing": "診断を準備しています…",
  "system.diagnosticsBundle.helper":
    "ログ、メトリクス、設定の概要をメンテナー向けに1つのファイルにまとめます。バンドルは可能な限りサニタイズされており、Discord のチケットでは安全に共有できますが、GitHub の Issue や Discord の公開チャンネルでの共有はおすすめしません。",
  "system.logLevel.all": "すべてのレベル",
  "system.logLevel.warn": "警告",
  "system.logLevel.info": "情報",
  "system.logLevel.debug": "デバッグ",
  "system.logLevel.trace": "トレース",
  "system.copyEventJson": "イベントの JSON をコピー",
  "system.diagnosticsBundle.failed":
    "診断バンドルをダウンロードできませんでした。",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "診断をダウンロードするには再度サインインしてください。",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "診断のダウンロードにはシステム設定の権限が必要です。",
  "system.diagnosticsBundle.refusal.failed":
    "診断バンドルを作成できませんでした。詳細はサーバーログを確認してください。",
  "system.jobsTitle": "ジョブ",
  "system.auditTitle": "監査",
  "system.auditLoaded": "監査ログを読み込みました。",
  "system.auditEmpty": "監査イベントは見つかりませんでした。",
  "system.auditTarget": "対象",
  "system.auditStream": "ストリーム",
  "system.loaded": "システム状態を読み込みました。",
  "system.notReady": "サービスが準備できていません。",
  "system.serviceReady": "サービス準備完了",
  "system.monitoredTitlesLabel": "モニタリング中のタイトル",
  "system.dbPathLabel": "DBパス",
  "system.totalTitlesLabel": "総タイトル数",
  "system.usersLabel": "ユーザー",
  "system.facetLabel": "メディアタイプ",
  "system.recentEventSample": "最近のイベントサンプル",
  "system.sourcesTitle": "データソース",
  "system.sourcesSupport":
    "これらのサービスがライブラリ運用に役立っている場合、可能であれば寄付によるサポートをご検討ください。",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "登録ユーザー",
  "settings.user": "ユーザー",
  "settings.createUser": "ユーザー作成",
  "settings.username": "ユーザー名",
  "settings.password": "パスワード",
  "settings.passwordMinLengthError":
    "パスワードは {{min}} 文字以上である必要があります。",
  "settings.permissions": "権限",
  "settings.noUsers": "読み込まれたユーザーがありません。",
  "settings.temporaryPassword": "一時パスワード",
  "settings.resetPassword": "パスワードをリセット",
  "settings.setTemporaryPassword": "一時パスワードを設定",
  "settings.temporaryPasswordHelp":
    "ユーザーはローカルでサインインした後、このパスワードを変更する必要があります。安全な別の経路で伝えてください。",
  "settings.passwordChangeRequired": "パスワードの変更が必要",
  "settings.temporaryPasswordResetTitle": "一時パスワードを設定しますか？",
  "settings.temporaryPasswordResetDescription":
    "{{name}} の有効なセッションを失効させ、ローカルでサインインした後に新しいパスワードの設定を求めます。",
  "settings.apiKey": "APIキー",
  "settings.existingIndexers": "既存のインデクサー",
  "settings.indexerProvider": "プロバイダー",
  "settings.indexerInteractiveSearch": "手動",
  "settings.indexerAutoSearch": "自動",
  "settings.indexerStatus": "ステータス",
  "settings.indexerDisabledUntil": "バックオフ {{time}}",
  "settings.indexerCoolingDownUntil": "待機中 · {{time}} に再開",
  "settings.indexerCoolingDownHelp":
    "インデクサーから速度を落とすよう要請されました。検索は自動的に再開されます。",
  "settings.indexerLastError": "エラー {{time}}",
  "settings.indexerLastSearched": "検索 {{time}}",
  "settings.indexerNoActivity": "アクティビティなし",
  "settings.indexerSyncNow": "今すぐ同期",
  "settings.indexerUpdate": "インデクサーを更新",
  "settings.indexerCreate": "インデクサーを作成",
  "settings.indexerCreateNew": "インデクサーを接続",
  "settings.indexerManagedParentHint":
    "Prowlarr の親設定は管理専用です。検索モードは同期された子インデクサーから取得されます。",
  "settings.indexerConfirmDiscardTitle":
    "現在のインデクサーの編集を破棄しますか？",
  "settings.indexerConfirmDiscardDescription":
    "現在のインデクサーの編集内容は失われます。",
  "settings.indexerFilterPlaceholder": "プロバイダータイプでフィルター",
  "settings.noIndexersFound": "インデクサーが見つかりません。",
  "settings.indexerConfig": "プラグイン設定",
  "settings.indexerDynamicFieldsLoading": "この選択の項目を読み込み中…",
  "settings.indexerDynamicFieldsError":
    "この選択の項目を読み込めませんでした: {{error}}",
  "settings.indexerLoginChallengeLoading": "サインイン画像を読み込み中…",
  "settings.indexerLoginChallengeImageAlt": "サインイン画像",
  "settings.indexerLoginChallengeError":
    "サインイン画像を読み込めませんでした: {{error}}",
  "settings.indexerLoginChallengeRefresh": "新しい画像",
  "settings.indexerLoginChallengeRefusal.malformed":
    "プラグインのサインイン画像を読み取れませんでした。",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "このインデクサーは Scryer が表示できない種類のサインイン確認を求めています。",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "サインイン画像は Scryer が表示しない形式です。",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "サインイン画像が大きすぎて表示できません。",
  "settings.advancedConfig": "詳細",
  "settings.managedIndexerBadge": "管理対象",
  "settings.managedByIndexer": "{{name}} で管理",
  "settings.managedByParent": "親で管理",
  "settings.managesIndexerCount": "{{count}} 個のインデクサーを管理",
  "settings.managedIndexerReadOnly":
    "管理対象のインデクサーは親の同期で制御されるため、直接編集できません。",
  "settings.indexerRateLimits": "レート制限",
  "settings.indexerDownloadClient": "ダウンロードクライアント",
  "settings.indexerDownloadClientLabel": "{{name}} のダウンロードクライアント",
  "settings.indexerDownloadClientAutomatic": "自動",
  "settings.indexerDownloadClientLoading":
    "ダウンロードクライアントを読み込んでいます…",
  "settings.indexerDownloadClientLoadRetry":
    "ダウンロードクライアントの読み込みを再試行",
  "settings.indexerDownloadClientCatalogStale":
    "ダウンロードクライアントの選択肢が古い可能性があります。",
  "settings.indexerDownloadClientSelectionInvalid":
    "「自動」か、このインデクサーと互換性のあるダウンロードクライアントを選択してください。",
  "settings.indexerDownloadClientNotApplicable": "該当なし",
  "settings.indexerDownloadClientDisabled": "無効",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}} は無効です。有効にするまで取得は失敗します。",
  "settings.indexerDownloadClientChooseAutomatic": "「自動」を選択",
  "settings.indexerDownloadClientInvalidOption": "無効: {{name}}",
  "settings.indexerDownloadClientInvalidMissing":
    "割り当てられたダウンロードクライアントが見つかりません。有効なクライアントか「自動」を選択してください。",
  "settings.indexerDownloadClientInvalidIncompatible":
    "割り当てられたダウンロードクライアントは、このインデクサーと互換性がありません。",
  "settings.indexerDownloadClientInvalidUnavailable":
    "割り当てられたダウンロードクライアントを利用できません。有効なクライアントか「自動」を選択してください。",
  "settings.downloadClientDeleteConfirmDescription":
    "{{name}} を削除しますか？このクライアントに割り当てられたインデクサーは「自動」に戻ります。",
  "settings.mfa": "MFA",
  "settings.passkey": "パスキー",
  "settings.setUp": "設定済み",
  "settings.notSetUp": "未設定",
  "settings.resetMfa": "認証要素をリセット",
  "settings.resetMfaConfirm":
    "{{name}} の認証要素をリセットしますか？有効なセッションと登録済みの認証要素はすべて失効します。ユーザーは主要な認証情報を再び使う必要があります。ログインポリシーで MFA が必須の場合は新しいパスキーまたは認証アプリの登録が必要になり、そうでない場合は次回のパスワードでのログインが登録なしで成功します。",
  "settings.loginEnabled": "ログイン有効",
  "settings.loginDisabled": "ログイン無効",
  "settings.accountOrigin.scryer": "Scryer アカウント",
  "settings.accountOrigin.mediaServerLogin": "{{provider}} のログインで作成",
  "settings.accountOrigin.mediaServerLoginUnknown":
    "メディアサーバーのログインで作成",
  "settings.linkedMediaServer": "{{provider}} にリンク済み",
  "settings.enableLogin": "ログインを有効にする",
  "settings.disableLogin": "ログインを無効にする",
  "settings.disableLoginConfirm":
    "{{name}} のログインを無効にしますか？認証情報と認証要素は保持されますが、既存のセッションは失効します。",
  "settings.rules": "カスタムルール",
  "settings.noRulesFound": "カスタムルールが設定されていません。",
  "settings.trashPacksTitle": "TRaSH Guides ロケールパック",
  "settings.trashPacksHelp":
    "TRaSH Guides 由来のスコア専用パック。初期状態では無効です。有効化したパックは条件に一致するすべての作品に適用されます。タグフィルターを設定すると、パックのロケール条件または指定タグに一致する作品に絞り込まれます。",
  "settings.trashPackFrenchConflict":
    "「{{name}}」は既に有効です。別のフランス語パックを有効にする前に無効化してください。",
  "settings.ruleCreate": "ルール作成",
  "settings.ruleCreateNew": "新しいルールを作成",
  "settings.ruleCopyAsCustom": "カスタムルールとしてコピー",
  "settings.ruleUpdate": "ルール更新",
  "settings.ruleApplyTemplate": "テンプレートを適用",
  "settings.ruleConfirmDiscardTitle": "現在のルールの編集を破棄しますか？",
  "settings.ruleConfirmDiscardDescription":
    "現在のルールの編集内容は失われます。",
  "settings.ruleDisabledReason.RULE_INPUT_RETIRED":
    "廃止された input.release.guide_facts を使用しています。有効にする前にルールのソースを更新してください",
  "settings.ruleDisabledReason.UNRECOGNIZED":
    "このバージョンでは認識できない理由により、Scryer がこのルールを無効にしました。",
  "settings.ruleDescription": "説明",
  "settings.ruleRegoSource": "Regoソース",
  "settings.ruleAppliedFacets": "適用タイプ",
  "settings.ruleAppliedFacetsHelp":
    "空欄にするとすべてのメディアタイプに適用されます。",
  "settings.ruleValidating": "検証中…",
  "settings.ruleValid": "ルールは有効です。",
  "settings.ruleValidationRequired": "名前とRegoソースは必須です。",
  "settings.ruleLibrary": "ルールライブラリ",
  "settings.ruleLibraryDescription":
    "ワンクリックで追加できるビルトインルール。テンプレートを選択してエディターに反映します。",
  "settings.ruleLibraryAll": "すべて",
  "settings.scoringNavRules": "ルール",
  "settings.scoringNavCommunity": "コミュニティ",
  "settings.communityRulePacks": "利用できるルールパック",
  "settings.communityRulePacksAllInstalled":
    "コミュニティのルールパックはすべてインストール済みです。",
  "settings.rulePackAuthor": "作成者",
  "settings.rulePackInstall": "インストール",
  "settings.rulePackInstalling": "インストールしています…",
  "settings.rulePackTagFilter": "タグフィルター",
  "settings.rulePackTagFilterAll": "すべてのタイトル",
  "settings.rulePackFacetScopeAll": "パック全体の適用先",
  "settings.rulePackFacetScopeLast":
    "ルールには少なくとも 1 つのメディアタイプが必要です。ルールを完全に止めるには、オフにしてください。",
  "settings.rulePackFacetScopeNowhere":
    "このルールはどこにも適用されません。限定先のメディアタイプがパックの対象外になりました。再び使うには 1 つ選択してください。",
  "settings.rulePackFacetScopeRule": "{{name}} のメディアタイプ",
  "settings.ruleLibraryCommunityEmpty":
    "利用可能なコミュニティ ルール パックはありません。プラグイン レジストリを更新して、新しいパックを確認します。",
  "settings.arrImportAction": "Arr からインポート",
  "settings.ruleAiPrompt": "AI プロンプト",
  "settings.ruleAiPromptTitle": "AI でルールを作成",
  "settings.ruleAiPromptDescription":
    "求める結果を説明してから、プロンプトを AI アシスタントにコピーしてください。",
  "settings.ruleAiPromptOutcome": "求める結果",
  "settings.ruleAiPromptOutcomePlaceholder":
    "例: 日本語音声のリリースに 100 ポイントを与える。",
  "settings.ruleAiPromptCopy": "プロンプトをコピー",
  "settings.ruleAiPromptCopied": "コピーしました",
  "settings.arrImportTitle": "Arr のカスタムフォーマットをインポート",
  "settings.arrImportSource": "ソースのアプリケーション",
  "settings.arrImportJson": "カスタムフォーマットの JSON",
  "settings.arrImportJsonPlaceholder":
    "カスタムフォーマットを 1 つ、またはカスタムフォーマットの配列を貼り付けてください。",
  "settings.arrImportReviewAction": "フォーマットを確認",
  "settings.arrImportReview":
    "変換の準備ができたカスタムフォーマット: {{count}} 件",
  "settings.arrImportNoFormats":
    "この JSON に有効なカスタムフォーマットが見つかりませんでした。",
  "settings.arrImportInvalidJson":
    "Sonarr または Radarr からエクスポートした有効な JSON を貼り付けてください。",
  "settings.arrImportRefusalTooLarge":
    "貼り付ける JSON は {{maxBytes}} バイト以下にしてください。",
  "settings.arrImportRefusalEmpty":
    "カスタムフォーマットを少なくとも 1 つ貼り付けてください。",
  "settings.arrImportRefusalTooMany":
    "一度に貼り付けられるカスタムフォーマットは {{maxFormats}} 件までです。",
  "settings.arrImportReviewFailed":
    "これらのカスタムフォーマットを確認できません。",
  "settings.arrImportScore": "スコア",
  "settings.arrImportScoreRequired":
    "変換する前に、{{name}} の整数のスコアを入力してください。",
  "settings.arrImportSuggestedScore": "推奨スコア: {{score}}。",
  "settings.arrImportUseSuggestion": "推奨を使用",
  "settings.arrImportScoreReasonExported":
    "エクスポートに含まれるスコアを使用します。",
  "settings.arrImportScoreReasonDefault":
    "エクスポートのデフォルトのスコアを使用します。ほかのプロファイルの選択肢は下にあります。",
  "settings.arrImportScoreReasonPreference":
    "フォーマット名が好みを表しています。",
  "settings.arrImportScoreReasonPenalty":
    "フォーマット名が望ましくないものを示しています。",
  "settings.arrImportScoreReasonExtras":
    "このフォーマットは特典映像やサンプルを識別するもののようです。",
  "settings.arrImportAmbiguousScore":
    "このフォーマットには推奨スコアが複数あります。適用するスコアを選択してください。",
  "settings.arrImportTranslate": "Rego に変換",
  "settings.arrImportTranslationFailed":
    "変換に失敗しました。貼り付けた JSON は、確認や再試行のためにそのまま残っています。",
  "settings.arrImportResultSummary":
    "{{translated}} 件を変換しました。{{disabled}} 件は手動で修正するため無効にしました。",
  "settings.arrImportDraftName": "インポートした Arr のカスタムフォーマット",
  "settings.arrImportDraftDescription":
    "Arr のカスタムフォーマットの JSON からインポートしました。",
  "settings.arrImportDiagnostics": "変換に関する注記",
  "settings.arrImportApply": "インポートした下書きを使用",
  "settings.arrImportDialogDescription":
    "Sonarr または Radarr のカスタムフォーマットをスコアリングルールとしてインポートします。",
  "settings.arrImportTabConnect": "接続",
  "settings.arrImportTabPaste": "JSON を貼り付け",
  "settings.arrImportBaseUrl": "ベース URL",
  "settings.arrImportApiKey": "API キー",
  "settings.arrImportStart": "インポートを開始",
  "settings.arrImportStartAnother": "もう一度インポート",
  "settings.arrImportRunning": "カスタムフォーマットをインポートしています…",
  "settings.arrImportRunFailed":
    "ルールを保存する前にインポートが停止しました。",
  "settings.arrImportCounts":
    "カスタムフォーマット {{total}} 件: 保存 {{saved}} 件、要確認 {{review}} 件、スキップ {{skipped}} 件、失敗 {{failed}} 件",
  "settings.arrImportStateSaved": "保存済み、無効",
  "settings.arrImportStateNeedsReview": "保存済み、無効、要確認",
  "settings.arrImportStateSavedFailedTranslation": "変換せずに保存",
  "settings.arrImportStateSkipped": "既存のためスキップ",
  "settings.arrImportStatePending": "保留中",
  "settings.arrImportStateFailed": "インポートされていません",
  "settings.arrImportUnmatchedProfiles":
    "同じ名前の Scryer プロファイルがない品質プロファイル: {{names}}",
  "settings.arrImportDuplicateProfiles":
    "ソース内で異なるスコアで重複している品質プロファイル名: {{names}}",
  "settings.arrImportDiagnosticAt": "{{message}}（{{location}}）",
  "settings.maintainerrImportAction": "Maintainerr から移行",
  "settings.maintainerrImportTitle": "Maintainerr から移行",
  "settings.maintainerrImportDescription":
    "Scryer は実行中の Maintainerr のルールグループを読み取り、それぞれをライフサイクルルールとして保存します。",
  "settings.maintainerrImportBaseUrl": "Maintainerr の URL",
  "settings.maintainerrImportStart": "インポートを開始",
  "settings.maintainerrImportStartAnother": "もう一度インポート",
  "settings.maintainerrImportRunning": "ルールグループをインポートしています…",
  "settings.maintainerrImportRunningCount":
    "ルールグループをインポートしています… {{done}} / {{total}}",
  "settings.maintainerrImportRunFailed":
    "すべてのルールグループを保存する前にインポートが停止しました。",
  "settings.maintainerrImportCounts":
    "ルールグループ {{total}} 件: 保存 {{saved}} 件、未変換で保存 {{untranslated}} 件、スキップ {{skipped}} 件、未インポート {{failed}} 件",
  "settings.maintainerrImportStateSaved": "保存済み、無効",
  "settings.maintainerrImportStateSavedFailedTranslation": "未変換で保存、無効",
  "settings.maintainerrImportStateSkipped": "既存のためスキップ",
  "settings.maintainerrImportStatePending": "保留中",
  "settings.maintainerrImportStateFailed": "インポートされていません",
  "settings.maintainerrImportSeverityError": "未変換",
  "settings.maintainerrImportSeverityWarning": "要確認",
  "settings.maintainerrImportDiagnostic": "{{severity}}: {{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}: {{message}}（ルール {{rule}}）",
  "settings.maintainerrImportCode.groupInvalid":
    "このグループのルールは、Maintainerr の組み合わせ方では一致することがありません。",
  "settings.maintainerrImportCode.groupRulesDisabled":
    "このグループはルールを使用していません。",
  "settings.maintainerrImportCode.groupRulesEmpty":
    "このグループにはルールがありません。",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "このグループには、1 つのライフサイクルルールに収まる数を超えるルールがあります。",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "このグループのメディアタイプは Scryer の処理対象ではありません。",
  "settings.maintainerrImportCode.ruleInvalid":
    "ルールの形式が正しくありません。",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "ルールが比較対象とする別のプロパティがありません。",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "ユーザーごとのルールにユーザーが指定されていません。",
  "settings.maintainerrImportCode.applicationUnknown":
    "ルールが Maintainerr の一覧にないアプリケーションを読み取っています。通常は接続されていないアプリケーションです。",
  "settings.maintainerrImportCode.propertyUnknown":
    "ルールが Maintainerr の一覧にないプロパティを読み取っています。",
  "settings.maintainerrImportCode.propertyUnmapped":
    "ルールが読み取るプロパティに対応するファクトが Scryer にありません。",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "ルールがメディアサーバーのコレクション、プレイリスト、ラベルを読み取っています。",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "ルールが読み取るプロパティは、Scryer では別のメディアタイプにしかありません。",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "ルールの比較を Scryer で正確に表現できません。",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "ルールが日付の一致を比較しており、結果が Maintainerr のタイムゾーンに依存します。",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "ルールが、Scryer では一部しか保持していないリストを読み取っており、Maintainerr では一致しないタイトルに一致する可能性があります。",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "ルールは値がないことに一致しますが、Maintainerr に値がある場合でも Scryer には値がないことがあります。",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "ルールが比較する日付は Scryer と Maintainerr で記録が異なることがあり、Maintainerr では一致しないタイトルに一致する方向にずれる可能性があります。",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "ルールが Scryer に存在しないユーザー名を指定しているため、そのユーザーの再生がないすべてのタイトルに一致します。",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "Maintainerr ではこのグループは 1 つのメディアサーバーライブラリに適用されますが、インポートしたルールはすべての Scryer ライブラリに適用されます。",
  "settings.maintainerrImportCode.customValueInvalid":
    "ルールの値を Maintainerr と同じ方法で読み取れません。",
  "settings.maintainerrImportCode.actionMissing":
    "このグループにはアクションがありません。",
  "settings.maintainerrImportCode.actionUnsupported":
    "このグループのアクションには、そのメディアタイプで対応する Scryer のアクションがありません。",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "このグループの品質プロファイルは Sonarr や Radarr の一覧にありません。",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "このグループの品質プロファイルと同じ名前の Scryer の品質プロファイルがありません。",
  "settings.maintainerrImportCode.sourceTooLarge":
    "変換したルールがライフサイクルルールの上限サイズを超えています。",
  "settings.maintainerrImportCode.sourceInvalid":
    "変換したルールがライフサイクルルールの検証に通りませんでした。",
  "settings.maintainerrImportCode.usernameUnknown":
    "ルールが Scryer に存在しないユーザー名を指定しているため、そのユーザーについては何にも一致しません。",
  "settings.maintainerrImportCode.factApproximate":
    "ルールが読み取る Scryer のファクトは、Maintainerr のものとわずかに異なります。",
  "settings.maintainerrImportCode.actionApproximate":
    "このグループのアクションは、Maintainerr とわずかに異なる Scryer のアクションに対応付けられます。",
  "settings.arrImportDiagnosticAtCondition": "{{message}}（条件 {{number}}）",
  "settings.refTitle": "入力コンテキストのリファレンス",
  "settings.refSubtitle":
    "クリックすると、Rego ルールで使えるすべてのフィールドのリファレンスを展開します。",
  "settings.refIntro":
    "すべてのルールは、5 つのトップレベルのドキュメントを持つ input オブジェクトを受け取ります。Rego のコードからは input.release、input.profile、input.context、input.builtin_score、input.file でアクセスします。インデクサーの結果をスコアリングするときは input.file が null になり、ファイル自体が解析されたとき（ダウンロード後のインポートチェック時と、ライブラリにあるファイルを再スコアリングするとき）は値が入ります。",
  "settings.refColField": "フィールド",
  "settings.refColType": "型",
  "settings.refColDescription": "説明",
  "settings.refColFunction": "関数",
  "settings.refColReturns": "戻り値",
  "settings.refSectionRelease": "— 解析されたリリースのメタデータ",
  "settings.refReleaseRawTitle":
    "インデクサーから取得した、解析前の元のリリースタイトル",
  "settings.refReleaseQuality":
    "検出された品質の階層（小文字。例: 2160p、1080p、720p）",
  "settings.refReleaseSource":
    "名前から解析したメディアのソース（例: WEB-DL、WEBRip、BluRay、HDTV）。scryer.normalize_source で大文字の形式（WEBDL、WEBRIP、BLURAY）が得られます",
  "settings.refReleaseVideoCodec": "動画コーデック（例: H.265、H.264、AV1）",
  "settings.refReleaseAudio":
    "主要な音声コーデック（例: DDP、AAC、TRUEHD、DTSMA）",
  "settings.refReleaseAudioCodecs": "検出されたすべての音声コーデックの配列",
  "settings.refReleaseNormalizedTokens":
    "リリースパーサーが生成した、順序付きの正規化済みトークン",
  "settings.refReleaseAudioChannels":
    "音声チャンネルの構成（例: 5.1、7.1、2.0）",
  "settings.refReleaseLangsAudio":
    "ISO 639-3 の音声言語コード（例: eng、jpn）。リリースの取得時に固定された、インデクサーの掲載情報が報告した言語と、Scryer が推定した言語を含みます。dual-audio や MULTi の表記があるとタイトルの原語（言語名がない場合は eng も）が加わり、表記のないリリースでは、プロファイルが音声言語を必須にしている場合に原語が加わります。掲載情報のスナップショットを保持する前にスキャン、取り込み、インポートされたファイルでは、名前とファイルからわかる情報のみが反映されます",
  "settings.refReleaseIndexerLanguages":
    "インデクサーの掲載情報自体が報告した ISO 639-3 の音声言語コードで、リリースの取得時に固定されます。名前やタイトルから推定されることはなく、インデクサーが何も報告しなかった場合は空です",
  "settings.refReleaseLangsSub": "ISO 639-3 の字幕言語コード",
  "settings.refReleaseIsDualAudio":
    "リリース名に dual-audio の表記がある場合に true",
  "settings.refReleaseIsAtmos": "Dolby Atmos の音声がある場合に true",
  "settings.refReleaseIsDV": "Dolby Vision のメタデータが検出された場合に true",
  "settings.refReleaseHasHdrFallback":
    "リリースパーサーが HDR のフォールバックレイヤーを検出した場合に true",
  "settings.refReleaseDetectedHdr": "HDR（DV 以外）が検出された場合に true",
  "settings.refReleaseIsRemux":
    "完全なリマックス（再エンコードなし）の場合に true",
  "settings.refReleaseIsBdDisk": "Blu-ray ディスクがソースの場合に true",
  "settings.refReleaseStereoscopy":
    "リリース名が示す表示方式。null は不明を意味します",
  "settings.refSectionStereoscopy": "— 立体視の表示方式",
  "settings.refStereoPresentation":
    "two_d、three_d、mixed_2d_3d のいずれか。名前による主張であり、ストリームの特性を検証したものではありません",
  "settings.refStereoLayout":
    "side_by_side、top_bottom、frame_sequential、row_interleaved、column_interleaved、checkerboard、anaglyph のいずれか。指定がない、矛盾する、または混在する場合は null",
  "settings.refStereoSampling":
    "サイドバイサイドまたはトップアンドボトムの場合は half または full。不明な場合は null",
  "settings.refStereoEncoding":
    "3D の表記で明示的に裏付けられた場合は mvc。不明な場合は null",
  "settings.refReleaseStereoscopyTokens":
    "正規の立体視トークン: stereo:two_d、stereo:three_d、stereo:mixed_2d_3d、stereo:has_3d、stereo:layout:<layout>、stereo:sampling:half/full、stereo:encoding:mvc、stereo:<field>_conflict。空の場合は不明を意味します。元の normalized_tokens は本来の意味のままです。",
  "settings.refReleaseRevision":
    "リリースの数値リビジョン: オリジナルは 0、PROPER/REPACK/RERIP は 1、REPACK2 は 2、以降同様",
  "settings.refReleaseIsProper": "リリースに Proper のタグがある場合に true",
  "settings.refReleaseIsRepack": "リリースに Repack のタグがある場合に true",
  "settings.refReleaseIsAiEnhanced":
    "パーサーが AI 補正エンコードの表記を検出した場合に true",
  "settings.refReleaseIsHardcodedSubs":
    "リリース名に焼き付け字幕が検出された場合に true",
  "settings.refReleaseIsPasswordProtected":
    "インデクサーの掲載情報でリリースがパスワード保護と示されている場合に true。リリースの取得時に固定されるインデクサーの掲載情報のファクトです。インデクサーが何も示さなかった場合、および掲載情報のスナップショットを保持する前にスキャン、取り込み、インポートされたファイルでは null",
  "settings.refReleaseIsHdr10Plus":
    "リリースのメタデータから HDR10+ が検出された場合に true",
  "settings.refReleaseIsHlg":
    "リリースのメタデータから HLG が検出された場合に true",
  "settings.refReleaseIs10Bit":
    "リリースのメタデータから 10 ビット映像が検出された場合に true",
  "settings.refReleaseIsUncensored": "リリースに無修正のタグがある場合に true",
  "settings.refReleaseIsDubsOnly":
    "リリースに吹き替えのみのタグがある場合に true",
  "settings.refReleaseHasReleaseGroup":
    "空でないリリースグループが解析された場合に true",
  "settings.refReleaseIsObfuscated":
    "リリース名が難読化されているように見える場合に true",
  "settings.refReleaseIsRetagged":
    "リリース名が再タグ付けまたは再投稿されたように見える場合に true",
  "settings.refReleaseStreamingService":
    "検出された配信サービスのタグ（ある場合）",
  "settings.refReleaseEdition":
    "extended、IMAX、criterion などのエディションのタグ",
  "settings.refReleaseAnimeVersion":
    "アニメのバージョン番号（v2、v3 など。ある場合）",
  "settings.refReleaseEpisodeReleaseType":
    "エピソードのパッケージの種類（single_episode、multi_episode、season_pack、unknown など）",
  "settings.refReleaseIsSeasonPack":
    "リリースにシーズンの全体または一部のパックが含まれているように見える場合に true",
  "settings.refReleaseIsMultiEpisode":
    "リリースに複数のエピソードが含まれているように見える場合に true",
  "settings.refReleaseGroup": "リリースグループまたはアップロード者の名前",
  "settings.refReleaseYear": "公開年",
  "settings.refReleaseParseConf": "解析の信頼度スコア（0.0～1.0）",
  "settings.refReleaseSizeBytes":
    "ファイルサイズ（バイト）。変換には scryer.size_gib() を使用します",
  "settings.refReleaseAgeDays":
    "インデクサーの公開時刻からリリースを取得した時点までの日数（整数）。取得時に固定されるインデクサーの掲載情報のファクトで、取得時の経過日数はその後変わりません。まだ取得していないリリースは現在までの日数です。公開時刻が不明な場合、および掲載情報のスナップショットを保持する前にスキャン、取り込み、インポートされたファイルでは null",
  "settings.refReleaseThumbsUp":
    "インデクサーの高評価の票数。リリースの取得時に固定されるインデクサーの掲載情報のファクトです。インデクサーが票数を報告しなかった場合、および掲載情報のスナップショットを保持する前にスキャン、取り込み、インポートされたファイルでは null",
  "settings.refReleaseThumbsDown":
    "インデクサーの低評価の票数。リリースの取得時に固定されるインデクサーの掲載情報のファクトです。インデクサーが票数を報告しなかった場合、および掲載情報のスナップショットを保持する前にスキャン、取り込み、インポートされたファイルでは null",
  "settings.refReleaseInfoHash":
    "掲載されたトレントの BitTorrent v1 infohash（小文字の 16 進数 40 桁）。Usenet、v2 専用トレント、インデクサーが報告しなかった場合は null",
  "settings.refReleaseTracker":
    "掲載情報のリンク先トレントページがあるトラッカー: animebytes または nyaa。その他の掲載情報では null",
  "settings.refReleaseTrackerTorrentId":
    "そのトラッカーでのトレント番号（文字列）。tracker が null の場合は常に null",
  "settings.refReleaseExtra":
    "インデクサー固有の掲載属性（単一の値と値のリスト）で、input.release.extra.<key> として読み取れます。リリースの取得時に固定されるインデクサーの掲載情報のファクトです。掲載情報のスナップショットを保持する前にスキャン、取り込み、インポートされたファイルでは空のオブジェクトになるため、input.release.extra.<key> の参照はすべて undefined（null ではない）となり、== null のような比較には一致しません",
  "settings.refReleaseProtocol":
    "ダウンロードのプロトコル: usenet、torrent、http のいずれか。不明な場合は null。インポートとその後の再スコアリングのために掲載情報から固定されます。過去のファイルは、掲載情報にプロトコルのメタデータが残っていない限り不明のままです。",
  "settings.ruleTestListingProtocol": "ダウンロードのプロトコル",
  "settings.ruleTestModeLabel": "テストする対象",
  "settings.ruleTestModeRelease": "リリース名",
  "settings.ruleTestModeStoredFile": "保存済みのファイルをテスト",
  "settings.ruleTestStoredFile": "保存済みのファイル",
  "settings.ruleTestStoredFileHelp":
    "ファイル自体のサイズと、取得時に固定されたインデクサーの掲載情報のファクトでスコアリングします。",
  "settings.ruleTestStoredFileSelectTitle":
    "先にライブラリのタイトルを選択してください",
  "settings.ruleTestStoredFileLoading": "ファイルを読み込んでいます…",
  "settings.ruleTestStoredFilePlaceholder": "ファイルを選択",
  "settings.ruleTestStoredFileNone":
    "このタイトルまたはエピソードのファイルはありません",
  "settings.ruleTestStoredFileFilter": "ファイルを絞り込む",
  "settings.ruleTestStoredFileLoadFailed":
    "このタイトルのファイルを読み込めません。",
  "settings.ruleTestListingFacts": "掲載情報のファクト",
  "settings.ruleTestListingFactsHelp":
    "任意のインデクサーの掲載情報のファクトです。空のままの項目は、ルールからは不明（null）として扱われます。リリースの経過日数は公開時刻から現在までで計算されます。",
  "settings.ruleTestListingPublishedAt": "公開日時",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31、2024-01-31T12:00:00Z、または Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "高評価",
  "settings.ruleTestListingThumbsDown": "低評価",
  "settings.ruleTestListingInfoHash": "infohash",
  "settings.ruleTestListingDetailsUrl": "詳細リンク（AnimeBytes または Nyaa）",
  "settings.ruleTestListingTrackerTorrent": "トラッカー上のトレント",
  "settings.ruleTestListingPasswordProtected": "パスワード保護",
  "settings.ruleTestListingUnknown": "不明",
  "settings.ruleTestListingYes": "はい",
  "settings.ruleTestListingNo": "いいえ",
  "settings.ruleTestListingIndexerLanguages":
    "インデクサーの言語（カンマ区切り）",
  "settings.ruleTestListingExtra": "追加の属性（JSON オブジェクト）",
  "settings.ruleTestListingPublishedAtInvalid":
    "公開日時は、日付（2024-01-31）、秒とタイムゾーンを含む RFC 3339 の時刻（2024-01-31T12:00:00Z）、または RFC 2822 の日付（Wed, 31 Jan 2024 12:00:00 +0000）である必要があります。",
  "settings.ruleTestListingVotesInvalid":
    "票数は 0 以上の整数である必要があります。",
  "settings.ruleTestListingInfoHashInvalid":
    "infohash は 16 進数 40 桁または base32 で 32 文字である必要があります。",
  "settings.ruleTestListingExtraInvalid":
    "追加の属性は JSON オブジェクトである必要があります。",
  "settings.ruleTestResultRelease": "スコアリングしたリリース",
  "settings.ruleTestResultListingUnknown":
    "掲載情報のファクトは不明です。このファイルは掲載情報のスナップショットを保持する前にスキャン、取り込み、インポートされたため、ルールからはすべての掲載情報のファクトが null になります。",
  "settings.ruleTestResultAgeDays": "経過日数",
  "settings.ruleTestResultAgeAtGrab": "取得時 {{days}}",
  "settings.ruleTestResultCapturedAt": "記録日時",
  "settings.refSectionProfile": "— 有効な品質プロファイルの設定",
  "settings.refProfileId": "プロファイルの一意の識別子",
  "settings.refProfileName": "プロファイルの表示名",
  "settings.refProfileMain":
    "タイトルのメイン品質プロファイルかどうか。追加された品質プロファイルでは false",
  "settings.refProfileQualityTiers": "許容する品質の階層の順序付きリスト",
  "settings.refProfileArchivalQuality":
    "アーカイブ品質とみなす最高の品質の階層",
  "settings.refProfileAllowUnknown": "認識できない品質を受け入れるかどうか",
  "settings.refProfileSourceAllow": "許可するソース（空の場合はすべて許可）",
  "settings.refProfileSourceBlock": "ブロックするソース",
  "settings.refProfileVCodecAllow":
    "許可する動画コーデック（空の場合はすべて許可）",
  "settings.refProfileVCodecBlock": "ブロックする動画コーデック",
  "settings.refProfileACodecAllow":
    "許可する音声コーデック（空の場合はすべて許可）",
  "settings.refProfileACodecBlock": "ブロックする音声コーデック",
  "settings.refProfileAtmosPreferred":
    "プロファイルが Dolby Atmos を利用可能な場合に優先する",
  "settings.refProfileDVAllowed": "Dolby Vision のリリースを受け入れる",
  "settings.refProfileHdrAllowed": "HDR のリリースを受け入れる",
  "settings.refProfilePreferRemux":
    "プロファイルが完全なリマックスのリリースを優先する",
  "settings.refProfileAllowBdDisk": "Blu-ray ディスクのソースを受け入れる",
  "settings.refProfileAllowUpgrades":
    "既存のファイルのアップグレードを許可する",
  "settings.refProfilePreferDualAudio":
    "プロファイルが dual-audio のリリースを優先する",
  "settings.refProfileRequiredLangs": "必須の音声言語（ISO 639-3 コード）",
  "settings.refProfileScoringPersona":
    "解決されたペルソナ: balanced、audiophile、efficient、compatible のいずれか",
  "settings.refProfileScoringOverrides":
    "プロファイルで明示的に選んだ項目。null の場合はペルソナのデフォルトのまま",
  "settings.refSectionScoringOverrides": "— スコアリングの上書き",
  "settings.refOverrideX265":
    "4K 以外の HEVC を許可する。null の場合はペルソナのデフォルトを継承",
  "settings.refOverrideDolbyVision":
    "フォールバックのない Dolby Vision を拒否する。null の場合はペルソナのデフォルトを継承",
  "settings.refOverrideCompact":
    "コンパクトなエンコードを優先する。null の場合はペルソナのデフォルトを継承",
  "settings.refOverrideLossless":
    "ロスレス音声を優先する。null の場合はペルソナのデフォルトを継承",
  "settings.refOverrideUpscaled":
    "アップスケールされたリリースにペナルティを与える。null の場合はペルソナのデフォルトを継承",
  "settings.refCtxCoverageTotalRuntime":
    "リリースがカバーする範囲の合計再生時間（分）。判明している場合",
  "settings.refCtxCoverageMemberRuntime":
    "カバーされる 1 つの要素の再生時間（分）。判明している場合",
  "settings.refCtxCoverageMemberCount":
    "カバーされる要素の数。判明している場合",
  "settings.refSectionContext": "— タイトルと検索のコンテキスト",
  "settings.refCtxTitleId":
    "具体的なタイトルがすでに判明している場合の、Scryer 内部のタイトル ID",
  "settings.refCtxLibraryName":
    "評価が特定のライブラリに限定されている場合の、解決されたライブラリ名",
  "settings.refCtxMediaType":
    "評価中のメディアタイプ。通常は movie、series、anime のいずれか",
  "settings.refCtxCategory": "スコアリングとルール評価に使うカテゴリーのヒント",
  "settings.refCtxOriginalLanguage":
    "正規化されたタイトルの原語（メタデータにある場合）",
  "settings.refCtxOriginalCountry":
    "正規化されたタイトルの製作国（メタデータにある場合）",
  "settings.refCtxInferredOriginalAudioLanguage":
    "表記のないリリースに対して推定した、正規化済みの元の音声言語",
  "settings.refCtxTags":
    "タイトルに付いたユーザー定義のタグ（小文字）。管理者が設定で管理するタグ登録簿から取得し、予約済みの scryer: 設定項目は除外されます",
  "settings.refCtxHasExisting":
    "この枠にすでにファイルがある場合に true。ダウンロード後のインポートチェック時にのみ設定され、インデクサーの結果をスコアリングするときは常に false",
  "settings.refCtxExistingScore":
    "枠にすでにあるファイルの、ルールを含む総合スコア。ダウンロード後のインポートチェック時にのみ設定され、それ以外は null",
  "settings.refCtxSearchMode":
    "スコアの用途: canonical（検索、取得、ライブラリのスコアリング）または post_download（ダウンロードしたファイルのインポートチェック）",
  "settings.refCtxRuntimeMin":
    "スコアリング対象の再生時間（分）。複数エピソードやシーズンのリリースでは、エピソードの合計です",
  "settings.refCtxIsAnime": "タイトルがアニメに分類されている場合に true",
  "settings.refCtxIsFiller":
    "エピソードがフィラーとしてマークされている場合に true",
  "settings.refSectionBuiltinScore": "— 組み込みスコアリングエンジンの結果",
  "settings.refBuiltinTotal":
    "組み込みスコアリングエンジンの合計スコア。ベースラインルールがある場合、後続のルールにはここでベースラインの小計が見え、ベースラインルール自体には 0 が見えます",
  "settings.refBuiltinBlocked":
    "組み込みルールがこのリリースをブロックした場合に true",
  "settings.refBuiltinCodes":
    "適用されたスコアコードのリスト（例: quality_resolution_1080p）。ベースラインルールがある場合は、そのコードも含まれます",
  "settings.refSectionFile":
    "— 解析済みファイルのメタデータ（インデクサーの結果をスコアリングするときは null）",
  "settings.refFileVideoCodec": "メディア解析で確認した動画コーデック",
  "settings.refFileVideoWidth": "確認済みの映像の幅（ピクセル）",
  "settings.refFileVideoHeight": "確認済みの映像の高さ（ピクセル）",
  "settings.refFileVideoBitrateKbps": "確認済みの映像のビットレート（kbps）",
  "settings.refFileVideoBitDepth": "確認済みの映像のビット深度",
  "settings.refFileVideoHdrFormat":
    "確認済みの HDR 形式（Dolby Vision、HDR10、HDR10+、HLG など）",
  "settings.refFileDoviProfile": "Dolby Vision のプロファイル番号（ある場合）",
  "settings.refFileDoviBlCompatId":
    "Dolby Vision のベースレイヤー互換 ID（ある場合）",
  "settings.refFileVideoFrameRate":
    "メディア解析で確認したフレームレートの文字列",
  "settings.refFileVideoProfile":
    "確認済みのコーデックプロファイル（Main 10、High など）",
  "settings.refFileAudioCodec": "確認済みの主要な音声コーデック",
  "settings.refFileAudioProfile":
    "確認済みの主要な音声プロファイルまたは拡張ラベル（LC、Dolby TrueHD + Dolby Atmos、DTS-HD MA + DTS:X IMAX など）",
  "settings.refFileAudioChannels": "確認済みの主要な音声のチャンネル数",
  "settings.refFileAudioBitrateKbps":
    "確認済みの主要な音声のビットレート（kbps）",
  "settings.refFileAudioLanguages":
    "実際のファイルから検出したすべての音声言語",
  "settings.refFileAudioStreams":
    "音声ストリームごとの詳細。下記の input.file.audio_streams[] を参照",
  "settings.refFileSubtitleLanguages":
    "実際のファイルから検出したすべての字幕言語",
  "settings.refFileSubtitleCodecs":
    "実際のファイルから検出したすべての字幕コーデック",
  "settings.refFileSubtitleStreams":
    "字幕ストリームごとの詳細。下記の input.file.subtitle_streams[] を参照",
  "settings.refFileHasMultiAudio":
    "実際のファイルに複数の音声ストリームがある場合に true",
  "settings.refFileDurationSeconds": "確認済みの再生時間（秒）",
  "settings.refFileNumChapters":
    "コンテナーがチャプターを提供する場合の、確認済みのチャプター数",
  "settings.refFileContainerFormat":
    "確認済みのコンテナー形式（matroska、mp4 など）",
  "settings.refSectionAudioStreams": "— 入れ子の音声ストリーム項目",
  "settings.refAudioStreamCodec": "ストリームごとの音声コーデック",
  "settings.refAudioStreamProfile":
    "ストリームごとの確認済みの音声プロファイルまたは拡張ラベル",
  "settings.refAudioStreamChannels": "ストリームごとのチャンネル数",
  "settings.refAudioStreamLanguage": "ストリームごとの言語コード",
  "settings.refAudioStreamName":
    "ストリームごとの音声トラックのタイトル（ある場合）",
  "settings.refAudioStreamBitrateKbps": "ストリームごとのビットレート（kbps）",
  "settings.refSectionSubtitleStreams": "— 入れ子の字幕ストリーム項目",
  "settings.refSubtitleStreamCodec": "ストリームごとの字幕コーデック",
  "settings.refSubtitleStreamLanguage": "ストリームごとの言語コード",
  "settings.refSubtitleStreamName":
    "ストリームごとの字幕トラックのタイトル（ある場合）",
  "settings.refSubtitleStreamForced":
    "字幕ストリームが強制としてマークされている場合に true",
  "settings.refSubtitleStreamDefault":
    "字幕ストリームがデフォルトとしてマークされている場合に true",
  "settings.refSectionBuiltins": "Scryer のカスタム関数",
  "settings.refBuiltinsIntro":
    "これらのヘルパー関数は、Rego のコア組み込み関数、regex、time に加えて Rego ルールで使用できます。encoding、glob、semver、net、http など、ほかの OPA 組み込み関数のグループは使用できません。",
  "settings.subtitles": "字幕",
  "settings.subtitlesDescription":
    "字幕の言語、一致のしきい値、同期の動作、プロバイダーの接続を設定します。",
  "settings.existingSubtitleProviders": "設定済みの字幕プロバイダー",
  "settings.subtitleProviderType": "プロバイダー",
  "settings.subtitleProviderStatus": "状態",
  "settings.subtitleProviderFacets": "コンテンツの種類",
  "settings.subtitleProviderFacetsHelp":
    "Scryer はこのプロバイダーを、選択したコンテンツの種類に対してのみ検索します。プラグインの推奨値がデフォルトとして入りますが、選択肢を制限するものではありません。",
  "settings.subtitleProviderEmpty":
    "字幕プロバイダーはまだ設定されていません。",
  "settings.subtitleProviderCreate": "字幕プロバイダーを追加",
  "settings.subtitleProviderCreateNew": "新しい字幕プロバイダーを作成",
  "settings.subtitleProviderEdit": "字幕プロバイダーを編集",
  "settings.subtitleProviderConfirmDiscardTitle":
    "現在の字幕プロバイダーの編集を破棄しますか？",
  "settings.subtitleProviderConfirmDiscardDescription":
    "現在の字幕プロバイダーの編集内容は失われます。",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "字幕プロバイダーを作成しました。",
  "settings.subtitleProviderUpdated": "字幕プロバイダーを更新しました。",
  "settings.subtitleProviderDeleted": "{{name}} を削除しました。",
  "settings.subtitleProviderNoActivity": "アクティビティはまだありません",
  "settings.subtitleProviderDisabledUntil": "{{time}} まで無効",
  "settings.subtitleProviderLastError": "最終エラー {{time}}",
  "settings.subtitleProviderUnknownType":
    "この種類のプロバイダーはインストールされていますが、項目のスキーマをまだ取得できません。",
  "settings.subtitleProviderSecretStored":
    "置き換えない限り、保存済みの値を維持します",
  "settings.sub.languages": "字幕言語",
  "settings.sub.languagePickerAriaLabel": "字幕言語を選択してください",
  "settings.sub.languagePickerSelect": "言語を選択...",
  "settings.sub.languagePickerSearch": "言語を検索...",
  "settings.sub.languagePickerEmpty": "言語が見つかりません",
  "settings.sub.languagePickerRemove": "{{language}} を削除します",
  "settings.sub.hiPreference": "聴覚障害者",
  "settings.sub.forcedOnly": "強制字幕のみ",
  "settings.sub.minScoreSeries": "シリーズの最低マッチスコア",
  "settings.sub.minScoreMovie": "映画の最低マッチスコア",
  "settings.sub.minScoreHelp":
    "このスコア未満の字幕はスキップされます。シリーズはエピソード単位の一致が正確である必要があるため、より高いしきい値が必要です。",
  "settings.sub.searchInterval": "検索間隔(時間)",
  "settings.sub.autoDownload": "インポート時に自動ダウンロード",
  "settings.sub.excludeAi": "AI翻訳された字幕を除外する",
  "settings.sub.excludeMachine": "機械翻訳された字幕を除外する",
  "settings.sub.hiExclude": "聴覚障害者向けを除外",
  "settings.sub.hiAccept": "聴覚障害者向けも可",
  "settings.sub.hiRequire": "聴覚障害者向けを必須",
  "settings.sub.forcedRow": "強制",
  "settings.sub.addForcedRow": "強制字幕も必要",
  "settings.sub.addFullRow": "通常字幕も必要",
  "settings.sub.profilesTitle": "言語プロファイル",
  "settings.sub.profilesDescription":
    "各ライブラリが必要とする字幕言語です。プロファイルのないライブラリは既定のプロファイルを使います。",
  "settings.sub.profileNew": "新しいプロファイル",
  "settings.sub.profileEdit": "プロファイルを編集",
  "settings.sub.profileDefaultBadge": "既定",
  "settings.sub.profileNoLanguages": "言語なし",
  "settings.sub.profileNoLanguagesHelp":
    "言語のないプロファイルでは字幕を取得しません。",
  "settings.sub.libraryProfiles": "ライブラリのプロファイル",
  "settings.sub.libraryProfileLabel": "{{library}} のプロファイル",
  "settings.sub.profileAudioCondition": "音声の条件",
  "settings.sub.profileAudioAny": "常に",
  "settings.sub.profileAudioSkip": "音声がこの言語の場合はスキップ",
  "settings.sub.profileAudioOnly": "音声がこの言語の場合のみ",
  "settings.sub.profileCutoff": "カットオフ",
  "settings.sub.profileCutoffHelp": "これが見つかったら検索を止めます。",
  "settings.sub.profileCutoffNone": "すべての言語",
  "settings.sub.profileCutoffAny": "いずれか 1 つの言語",
  "settings.sub.profileSaved": "プロファイル {{name}} を保存しました。",
  "settings.sub.profileDeleted": "プロファイル {{name}} を削除しました。",
  "settings.sub.profileDeleteConfirm":
    "字幕プロファイル {{name}} を削除しますか?",
  "settings.sub.profileDeleteDescription":
    "ライブラリまたはタイトルがまだ使用しているプロファイルは削除できません。",
  "settings.sub.profileInUseByLibrary":
    "ライブラリ {{library}} がこの字幕プロファイルを使用しています。先に別のプロファイルを選択してください。",
  "settings.sub.profileInUseByTitle":
    "タイトル {{title}} がこの字幕プロファイルを使用しています。先に別のプロファイルを選択してください。",
  "settings.sub.libraryProfileSaved":
    "{{library}} の字幕プロファイルを更新しました。",
  "settings.sub.removeLanguageRow": "この行を削除",
  "settings.sub.countImageSubtitles": "埋め込み画像字幕を数える",
  "settings.sub.countImageSubtitlesHelp":
    "動画内の PGS と VobSub トラックはその言語として数えます。オフにすると、それでもテキスト字幕をダウンロードします。コメンタリートラックは数えません。",
  "settings.sub.syncEnabled": "字幕タイミングを自動補正",
  "settings.sub.syncEnabledHelp":
    "音声解析を使用して、ダウンロードした字幕のタイミングのずれを修正します。",
  "settings.sub.syncThresholdSeries":
    "このスコアを下回ると自動修正されます (シリーズ)",
  "settings.sub.syncThresholdMovie":
    "このスコアを下回ると自動修正されます (映画)",
  "settings.sub.syncThresholdHelp":
    "スコアの低い字幕では、タイミングの問題が発生する可能性が高くなります。このスコアを超える字幕は、タイミングが適切であると見なされます。",
  "settings.sub.syncMaxOffset": "最大補正時間（秒）",
  "settings.sub.syncMaxOffsetHelp":
    "おそらくすでに十分に近づいている字幕の損傷を避けるために、この値より大きいタイミングの変更をスキップします。",
  "settings.sub.syncPluginRequiredTitle": "高度な字幕同期が必要です",
  "settings.sub.syncPluginRequiredDescription":
    "{{plugin}} をインストールすると、タイミングの自動補正の設定を利用できます。",
  "settings.sub.syncPluginLoadingCatalog":
    "プラグインカタログを確認しています...",
  "settings.sub.syncPluginInstall": "プラグインをインストール",
  "settings.sub.syncPluginInstalling": "インストールしています...",
  "settings.sub.syncPluginUnavailable":
    "Enhanced Subtitle Sync はプラグインカタログから入手できません。",
  "settings.sub.syncPluginBlocked":
    "Enhanced Subtitle Sync をインストールできません: {{reason}}",
  "settings.sub.syncPluginDisabled":
    "Enhanced Subtitle Sync はインストールされていますが無効です。タイミングの補正を使うには、「プラグイン」で有効にしてください。",
  "settings.sub.syncPluginInstalled": "{{plugin}} をインストールしました",
  "settings.sub.syncPluginLoadFailed":
    "プラグインカタログを読み込めませんでした。",
  "settings.sub.syncPluginInstallFailed":
    "{{plugin}} をインストールできませんでした: {{error}}",
  "settings.postProcessing": "ポストプロセス",
  "settings.pp.title": "後処理スクリプト",
  "settings.pp.description":
    "メディアがインポートされた後、スクリプトが自動的に実行されます。ブロック スクリプトは優先順位に従って実行されます。 Fire-and-Forget スクリプトは、インポート パイプラインを遅らせることなく並行して実行されます。",
  "settings.pp.noScripts": "後処理スクリプトが構成されていません。",
  "settings.pp.name": "スクリプト名",
  "settings.pp.namePlaceholder": "例えばプレックスに通知する",
  "settings.pp.descriptionLabel": "説明",
  "settings.pp.descriptionPlaceholder": "このスクリプトは何をするのでしょうか?",
  "settings.pp.scriptType": "スクリプトの種類",
  "settings.pp.filePath": "ファイルパス",
  "settings.pp.filePathHelp": "サーバー上の実行可能スクリプトへのパス。",
  "settings.pp.blocking": "ブロッキング",
  "settings.pp.fireAndForget": "ファイア＆フォーゲット",
  "settings.pp.executionMode": "実行モード",
  "settings.pp.timeout": "タイムアウト (秒)",
  "settings.pp.timeoutLabel": "タイムアウト",
  "settings.pp.priority": "優先度",
  "settings.pp.priorityHelp": "小さい番号が最初に実行されます。",
  "settings.pp.facets": "適用対象",
  "settings.pp.debug": "スクリプト出力のキャプチャ",
  "settings.pp.runHistory": "実行履歴",
  "settings.pp.noRuns": "まだ処刑はされていない。",
  "settings.pp.outputNotCaptured":
    "出力がキャプチャされませんでした。出力を確認するには、このスクリプトでデバッグ モードを有効にします。",
  "settings.pp.envHeading": "環境変数",
  "settings.pp.envDescription":
    "スクリプトは SCRYER_METADATA で JSON ペイロードを受け取り、下記の便利な変数も利用できます。Scryer が持っていない値は null になることがあります。",
  "settings.pp.created": "スクリプトが作成されました。",
  "settings.pp.updated": "スクリプトが更新されました。",
  "settings.pp.deleted": "スクリプトが削除されました。",
  "settings.pp.toggled": "スクリプト {{state}}。",
  "settings.pp.createNewScript": "新しいスクリプトを作成",
  "settings.pp.confirmDiscardTitle":
    "現在の後処理スクリプトの編集を破棄しますか？",
  "settings.pp.confirmDiscardDescription":
    "現在の後処理スクリプトの編集内容は失われます。",
  "settings.pp.inlineShellConfirmTitle":
    "インラインのシェルスクリプトを許可しますか？",
  "settings.pp.inlineShellConfirmDescription":
    "インラインの後処理スクリプトは、インポート後にサーバーのシェルで実行されます。確認済みで信頼できるスクリプトだけを保存してください。",
  "settings.pp.inlineShellConfirm": "インラインのシェルを許可",
  "settings.plugins": "プラグイン",
  "settings.scripts": "スクリプト",
  "settings.pluginRuntimeMemoryEstimate":
    "プラグインのランタイムの推定メモリ使用量",
  "settings.pluginsRefresh": "レジストリを更新",
  "settings.pluginAutoUpdateEnabled": "プラグインのパッチを自動更新",
  "settings.pluginAutoUpdateEnabledHelp":
    "有効にすると、スケジュールされたジョブ「Plugin Catalog Refresh」（手動実行も含む）が公式プラグインを最新のパッチ バージョンに更新し（例: 1.0.1 → 1.0.2）、インストール済みバージョンの最適化ビルドがある場合はそれをインストールします。マイナー バージョンとメジャー バージョンは運用者が管理します。",
  "settings.pluginsUpdateAll": "すべて更新",
  "settings.pluginsUpdatingAll": "すべて更新しています…",
  "settings.host": "ホスト",
  "settings.port": "ポート",
  "settings.baseUrl": "ベースURL",
  "settings.externalUrl": "外部 URL",
  "settings.externalUrlHint":
    "Jellyfin や Emby の再生リンクに使う、ブラウザーからアクセスする URL です。",
  "label.watchIn": "視聴先",
  "settings.pluginsInstalled": "インストール済み",
  "settings.pluginsAvailable": "利用可能",
  "settings.pluginsNoInstalled": "インストール済みのプラグインはありません。",
  "settings.pluginsNoAvailable":
    "現在のフィルターに一致するプラグインはありません。",
  "settings.pluginsNoPlugins":
    "プラグインが見つかりません。レジストリを更新して利用可能なプラグインを確認してください。",
  "settings.pluginAllCategories": "すべてのカテゴリ",
  "settings.pluginCategoryIndexer": "インデクサー",
  "settings.pluginCategoryUsenetIndexer": "Usenet インデクサー",
  "settings.pluginCategoryTorrentIndexer": "Torrent インデクサー",
  "settings.pluginCategoryDownloadClient": "ダウンロードクライアント",
  "settings.pluginCategoryArchiveExtractor": "アーカイブ展開",
  "settings.pluginCategoryNotification": "通知",
  "settings.pluginCategorySubtitleProvider": "字幕プロバイダー",
  "settings.pluginOfficialOnly": "公式のみ",
  "settings.pluginInstall": "インストール",
  "settings.pluginInstalling": "インストール中…",
  "settings.pluginInstallDownloading": "ダウンロード中",
  "settings.pluginInstallVerifying": "検証中",
  "settings.pluginInstallInstalling": "インストール中",
  "settings.pluginUninstall": "アンインストール",
  "settings.pluginRevertToBundled": "組み込み版に戻す",
  "settings.pluginRevert": "戻す",
  "settings.pluginUninstallWarning":
    "このプラグインをアンインストールすると、すべての設定が完全に削除されます。設定を残したい場合は、代わりにプラグインを無効にしてください。",
  "settings.pluginRevertToBundledWarning":
    "これにより '{{name}}' のダウンロード済みオーバーライドが削除され、組み込みプラグインに戻ります。",
  "settings.pluginBuiltin": "組み込み",
  "settings.pluginInstalled": "インストール済み",
  "settings.pluginOfficial": "公式",
  "settings.pluginVerifiedCommunity": "検証済みコミュニティ",
  "settings.pluginUnverified": "未検証",
  "settings.pluginOverride": "オーバーライド",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "更新あり: v{{version}}",
  "settings.pluginUpgrade": "v{{version}}にアップグレード",
  "settings.pluginOptimizedBuildAvailable": "最適化ビルドがあります",
  "settings.pluginInstallOptimizedBuild": "最適化ビルドをインストール",
  "status.pluginInstalled": "プラグイン'{{name}}'がインストールされました。",
  "status.pluginInstallAlreadyInProgress":
    "プラグイン'{{name}}'はすでにインストールまたはアップグレード中です。",
  "status.pluginInstallFailedWithReason":
    "プラグイン「{{name}}」のインストールに失敗しました: {{reason}}",
  "status.pluginRevertedToBundled":
    "プラグイン'{{name}}'は組み込み版に戻されました。",
  "status.pluginUninstalled":
    "プラグイン'{{name}}'がアンインストールされました。",
  "status.pluginUpgraded":
    "プラグイン'{{name}}'がv{{version}}にアップグレードされました。",
  "status.pluginsUpgradeQueued":
    "{{count}} 個のプラグインのアップグレードをキューに追加しました。",
  "status.pluginAutoUpdateSettingsSaved":
    "プラグインの自動更新設定を保存しました。",
  "status.pluginToggled": "プラグイン'{{name}}'が{{state}}されました。",
  "status.catalogRefreshed": "プラグインカタログを更新しました。",
  "form.indexerNamePlaceholder": "マイNewznabインデクサー",
  "form.indexerRateLimitSeconds": "クエリの最小間隔（秒）",
  "form.indexerRateLimitSecondsPlaceholder": "遅延なし",
  "form.indexerRateLimitSecondsInvalid":
    "クエリの最小間隔は整数で指定するか、遅延なしの場合は空にしてください。",
  "form.indexerMaxQueriesPerMinute": "1 分あたりの最大クエリ数",
  "form.indexerMaxQueriesPerMinutePlaceholder": "制限なし",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "1 分あたりの最大クエリ数は 1 以上の整数で指定するか、制限なしの場合は空にしてください。",
  "form.indexerMaxRequestsPerMonth": "1 か月あたりの最大リクエスト数",
  "form.indexerMaxGrabsPerMonth": "1 か月あたりの最大取得数",
  "form.indexerMonthlyLimitPlaceholder": "制限なし",
  "form.indexerMonthlyLimitHelp":
    "この Scryer インスタンスで確認した通信だけを数えます。取得はリリースを取り込む前に予約され、結果が不確かな場合も数えたままになります。制限は毎月 1 日の 00:00 UTC にリセットされます。",
  "form.indexerMaxRequestsPerMonthInvalid":
    "1 か月あたりの最大リクエスト数は 1 以上の整数で指定するか、制限なしの場合は空にしてください。",
  "form.indexerMaxGrabsPerMonthInvalid":
    "1 か月あたりの最大取得数は 1 以上の整数で指定するか、制限なしの場合は空にしてください。",
  "form.indexerMaxRequestsPerDay": "1 日あたりの最大リクエスト数",
  "form.indexerMaxGrabsPerDay": "1 日あたりの最大取得数",
  "form.indexerDailyLimitHelp":
    "1 日あたりの制限は UTC の暦日で数え、毎日 00:00 UTC にリセットされます。",
  "form.indexerMaxRequestsPerDayInvalid":
    "1 日あたりの最大リクエスト数は 1 以上の整数で指定するか、制限なしの場合は空にしてください。",
  "form.indexerMaxGrabsPerDayInvalid":
    "1 日あたりの最大取得数は 1 以上の整数で指定するか、制限なしの場合は空にしてください。",
  "form.providerTypePlaceholder": "プロバイダータイプ",
  "form.subtitleProviderValidation": "名前とプロバイダーの種類は必須です。",
  "form.subtitleProviderFacetsRequired":
    "コンテンツの種類を少なくとも 1 つ選択してください。何も選択していないプロバイダーを Scryer が検索することはありません。",
  "form.apiKeyInputPlaceholder": "APIキー",
  "form.apiKeyStoredPlaceholder": "保存済み（保持するには空欄）",
  "form.usernamePlaceholder": "ユーザー名",
  "form.passwordPlaceholder": "パスワード",
  "form.newPasswordPlaceholder": "新しいパスワード",
  "form.indexerValidation": "名前、プロバイダータイプ、ベースURLは必須です。",
  "qualityProfile.noProfilesFound": "プロファイルが見つかりません。",
  "qualityProfile.createNewProfile": "新しい品質プロファイルを作成",
  "qualityProfile.editProfile": "品質プロファイルを編集",
  "qualityProfile.confirmDiscardTitle":
    "現在の品質プロファイルの編集を破棄しますか？",
  "qualityProfile.confirmDiscardDescription":
    "現在の品質プロファイルの編集内容は失われます。",
  "qualityProfile.profileNameLabel": "プロファイル名",
  "qualityProfile.qualityTiersAndArchival": "品質ティアとアーカイブ品質",
  "qualityProfile.qualityPreference": "品質の優先順位",
  "qualityProfile.noQualityTiersSelected": "品質ティアが選択されていません。",
  "qualityProfile.removeQualityTier": "{{value}}品質ティアを削除",
  "qualityProfile.addQualityTier": "{{value}}を選択に追加",
  "qualityProfile.availableQualityTiers": "利用可能な品質ティア",
  "qualityProfile.allQualityTiersSelected":
    "すべての品質ティアが選択されています。",
  "qualityProfile.archivalQuality": "アーカイブ品質",
  "qualityProfile.archivalQualityInfo": "長期保存用の品質レベルです。",
  "qualityProfile.qualityTiers": "品質ティア",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "HDR許可",
  "qualityProfile.detectedHdrAllowedInfo":
    "HDRとして検出されたリリースを許可します（HDR10、HLG、Dolby Visionなど）。注意: 多くのリリース名にHDRが明示的に含まれていないため、HDRリリースを完全にフィルタリングすることは保証されません。",
  "qualityProfile.allowUnknownQuality": "不明な品質を許可",
  "qualityProfile.allowUnknownQualityInfo":
    "パーサールールで品質を識別できないリリースを許可します。非一般的なエンコードに役立ちますが、低信頼度のマッチを許可する可能性があります。",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "Dolby Visionリリースを許可します。一部のディスプレイはDolby Visionコンテンツを正しくレンダリングできないため、すべてのユーザーに適しているとは限りません。",
  "qualityProfile.preferRemux": "Remux優先",
  "qualityProfile.preferRemuxInfo":
    "Remuxは物理メディアの完全品質コピーです。主にAudiophileペルソナで有用です。",
  "qualityProfile.allowBdDisk": "BDディスク",
  "qualityProfile.allowBdDiskInfo":
    "BD/ディスクイメージリリース（ISO/ブルーレイディスクスタイル）がプロファイルを通過することを許可します。",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "アップグレード許可",
  "qualityProfile.allowUpgradesInfo":
    "管理されたコピーをより良いマッチで後から置き換えることを許可しますが、選択したアーカイブ品質を超えることはありません。",
  "qualityProfile.sourceAllowlist": "ソース",
  "qualityProfile.videoCodecAllowlist": "映像コーデック",
  "qualityProfile.audioCodecAllowlist": "音声コーデック",
  "qualityProfile.sourceAllowlistInfo":
    "選択したソース値に一致するリリースのみ許可します（例: WEB-DL, HDTV）。",
  "qualityProfile.sourceBlocklistDefault":
    "デフォルトでソースブロックは適用されません。",
  "qualityProfile.videoCodecAllowlistInfo":
    "これらの映像コーデックでエンコードされたリリースのみ許可します。",
  "qualityProfile.videoCodecBlocklistDefault":
    "デフォルトでブロックされた映像コーデックはありません。",
  "qualityProfile.audioCodecAllowlistInfo":
    "一致する音声コーデックのリリースのみ許可します。",
  "qualityProfile.audioCodecBlocklistDefault":
    "デフォルトでブロックされた音声コーデックはありません。",
  "qualityProfile.noSelectedItems": "選択なし。",
  "qualityProfile.aboutSection": "{{title}}について",
  "qualityProfile.useDefaultQualityFallback":
    "デフォルト品質フォールバックを使用",
  "qualityProfile.defaultCategoryProfiles": "デフォルトカテゴリプロファイル",
  "qualityProfile.scoringAndPreferences": "スコアリングと設定",
  "qualityProfile.scoringAndPreferencesInfo":
    "リリースのランキングとフィルタリング方法を制御します。スコアリングペルソナ、設定、アップグレード動作を設定します。",
  "qualityProfile.facetPersonaUseDefault": "デフォルトを使用",
  "qualityProfile.scoringPersona": "スコアリングペルソナ",
  "qualityProfile.scoringPersonaInfo":
    "異なるリリース品質を優先するプリセットスコアリング重み付けです。ほとんどのユーザーにはBalancedが推奨されます。",
  "qualityProfile.personaBalanced": "バランス",
  "qualityProfile.personaAudiophile": "オーディオファイル",
  "qualityProfile.personaEfficient": "エフィシェント",
  "qualityProfile.personaCompatible": "コンパチブル",
  "qualityProfile.scoringOverrides": "スコアリングオーバーライド",
  "qualityProfile.scoringOverridesInfo":
    "選択したペルソナに関係なく特定のスコアリング動作をオーバーライドします。ペルソナの設定を使用するには「デフォルト」のままにしてください。",
  "qualityProfile.overrideAllowX265Non4k": "非4Kでx265を許可",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "4K未満の解像度でx265/HEVCエンコードされたリリースを許可します。一部のデバイスは低解像度でx265を処理できません。",
  "qualityProfile.overrideBlockDvNoFallback":
    "フォールバックなしのDVをブロック",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "HDR10フォールバックレイヤーのないDolby Visionリリースをブロックします。非DVディスプレイで緑/紫に表示される可能性があります。",
  "qualityProfile.overridePreferCompact": "コンパクトエンコードを優先",
  "qualityProfile.overridePreferCompactInfo":
    "小さく帯域効率の良いエンコードに加点します。ストレージが限られている場合や遅い接続でのストリーミングに有用です。",
  "qualityProfile.overridePreferLossless": "ロスレスオーディオを優先",
  "qualityProfile.overridePreferLosslessInfo":
    "ロスレスオーディオトラックを含むリリースに加点します（TrueHD、FLAC、DTS-HD MA）。",
  "qualityProfile.overrideBlockUpscaled": "AIアップスケールをブロック",
  "qualityProfile.overrideBlockUpscaledInfo":
    "AIアップスケールされたリリースをブロックします。これらのリリースにはアーティファクトが多く、真のネイティブ解像度ではありません。",
  "qualityProfile.cutoffTier": "カットオフティア",
  "qualityProfile.cutoffTierInfo":
    "この品質ティア以上が取得されたらアップグレードを停止します。不要な再ダウンロードを防ぎます。",
  "qualityProfile.cutoffNone": "カットオフなし",
  "qualityProfile.minScoreToGrab": "取得最低スコア",
  "qualityProfile.minScoreToGrabInfo":
    "この閾値以上のスコアのリリースのみ取得します。最低値なしの場合は空欄にしてください。",
  "qualityProfile.minScorePlaceholder": "最低値なし",
  "qualityProfile.confirmDeleteTitle": "品質プロファイルの削除",
  "qualityProfile.confirmDeleteDescription":
    "品質プロファイル「{{name}}」を削除してもよろしいですか?これを元に戻すことはできません。",
  "qualityProfile.deleteDisabledInUse":
    "このプロファイルは使用中です。削除する前に、すべてのタイトルとカテゴリのデフォルトから削除してください。",
  "episode.details": "詳細",
  "episode.search": "検索",
  "episode.blocklist": "ブロックリスト",
  "episode.overview": "概要",
  "episode.fileOnDisk": "ディスク上のファイル",
  "episode.airDate": "放送日",
  "episode.numberLabel": "話数",
  "episode.quality": "品質",
  "episode.missing": "未取得",
  "episode.airingToday": "本日放送",
  "episode.notAired": "未放送",
  "episode.noBlockedReleases":
    "このエピソードに記録されたブロック済みリリースはありません。",
  "episode.untitledRelease": "無題のリリース",
  "episode.filler": "フィラー",
  "episode.recap": "総集編",
  "episode.titleTba": "未定",
  "episode.special": "特別編",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "代替",
  "seasonSection.seasonSearchResults": "{{season}} の検索結果",
  "seasonSection.noEpisodeRecords":
    "このシーズンのエピソードの記録はありません。",
  "seriesOverview.selectColumn": "選択",
  "seriesOverview.layoutSeasonOther": "その他のエピソード",
  "seriesOverview.officialEpisodeNumber": "公式の番号: {{number}}",
  "seriesOverview.selectEpisodeForDelete": "{{name}} を選択",
  "seriesOverview.selectSeasonForDelete": "{{name}} のすべてのエピソードを選択",
  "seriesOverview.deleteSelectedEpisodeFiles": "選択した {{count}} 件を削除",
  "seriesOverview.deleteEpisodeFilesTitle":
    "選択したエピソードのファイルを削除",
  "seriesOverview.deleteEpisodeFilesDescription":
    "選択したエピソードのディスク上のファイルを完全に削除します。エピソードの記録は残ります。",
  "seriesOverview.deleteEpisodeFilesSummary":
    "{{episodes}} 件のエピソードにわたる {{files}} 個のファイル",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "{{count}} 個のファイルはプレビューできなかったため、削除に失敗する可能性があります。",
  "mediaFile.pendingScan": "スキャン待ち",
  "mediaFile.scanFailed": "スキャン失敗",
  "mediaFile.reviewRequired": "要確認",
  "mediaFile.discReviewInventory":
    "最新の検査で見つかったタイトルです。保存済みの選択とエピソードの割り当ては、検証済みの選択を保存するまでそのまま残ります。",
  "scoring.current": "現在のスコア",
  "scoring.score": "スコア",
  "scoring.previous": "以前のスコア",
  "scoring.change": "変化",
  "scoring.decision": "判定",
  "scoring.manualOverride": "手動選択",
  "scoring.needsRefresh": "更新が必要",
  "scoring.timeSensitive": "時間依存",
  "scoring.customRule": "カスタムルール",
  "scoring.systemRule": "システムルール",
  "scoring.rejected": "却下",
  "scoring.refreshOne": "スコアを更新",
  "scoring.refreshSelected": "スコアを更新",
  "scoring.refreshFailed":
    "スコアを更新できませんでした。選択内容と権限を確認してください。",
  "mediaFile.primary": "プライマリ",
  "mediaFile.additional": "追加",
  "mediaFile.makePrimary": "プライマリにする",
  "mediaFile.audioCount": "{{count}}音声",
  "mediaFile.commentary": "コメンタリー",
  "mediaFile.audioDescription": "音声解説",
  "mediaFile.hearingImpaired": "聴覚障がい者向け",
  "mediaFile.program": "プログラム {{id}}",
  "mediaFile.discTitle": "ディスクの再生タイトル",
  "mediaFile.discReviewAction": "ディスクの確認が必要です",
  "mediaFile.discOutcomeAutomatic":
    "タイトル {{id}}（{{duration}}）を再生します。最も長い完全なタイトルとして自動で選択されました。",
  "mediaFile.discOutcomeManual":
    "タイトル {{id}}（{{duration}}）を再生します。手動で選択されたもので、このディスクの自動選択はオフです。",
  "mediaFile.discOutcomeUnselected":
    "再生可能なタイトルを選択できませんでした。下から 1 つ選んでください。",
  "mediaFile.discOutcomeIncomplete":
    "選択したタイトルの検査が完了しませんでした（{{status}}）。完全なタイトルを選ぶか、ファイルを再確認してください。",
  "mediaFile.discChooseTitle": "再生するタイトル",
  "mediaFile.discAutomaticCurrent": "現在はタイトル {{id}}",
  "mediaFile.discTitleChapterCount": "チャプター {{count}} 個",
  "mediaFile.discTitleAudioCount": "音声トラック {{count}} 個",
  "mediaFile.discTitleNotSelectable": "検査 {{status}}",
  "mediaFile.discTitleMissing": "ディスク上にもうありません",
  "mediaFile.discPlaying": "再生中",
  "mediaFile.discUseTitle": "このタイトルを使用",
  "mediaFile.discStreamsAndChapters": "ストリームとチャプター",
  "mediaFile.discTechnicalDetails": "技術的な詳細",
  "mediaFile.discTitleIdentity": "タイトル {{id}}",
  "mediaFile.discInspectTitles": "タイトルのストリームとチャプターを検査",
  "mediaFile.discAngleInventory":
    "アングル {{count}} 個。メディアの検査は、可能な場合は最初のアングルを対象にします。",
  "mediaFile.discTitleAliases": "同等のタイトル ID: {{ids}}",
  "mediaFile.discTitleBudgetExhausted":
    "このタイトルの検査は確認の上限に達しました。",
  "mediaFile.discTitleStreams": "タイトルのストリーム",
  "mediaFile.discTitleStreamsUnknown":
    "このタイトルのストリームのメタデータは取得できませんでした。",
  "mediaFile.discTitleChapters": "タイトルのチャプター",
  "mediaFile.discTitleChaptersUnknown":
    "このタイトルのチャプターのメタデータは取得できませんでした。",
  "mediaFile.discChapterIdentity": "チャプター {{id}}",
  "mediaFile.discEpisodeMapping": "ディスクのタイトルをエピソードに割り当て",
  "mediaFile.discMappingScope":
    "オーサリングされた各再生タイトルに 1 つのエピソードを選択します。割り当てていないタイトルでエピソードが利用可能になることはありません。ISO は 1 つのファイルのままです。",
  "mediaFile.discMappingSave": "エピソードの割り当てを保存",
  "mediaFile.discMappingFailed": "エピソードの割り当てを保存できませんでした",
  "mediaFile.discMappingLoading": "エピソードを読み込んでいます…",
  "mediaFile.discMappingNone": "エピソードなし",
  "mediaFile.discAutomatic": "有効な最長のタイトルを自動選択",
  "mediaFile.discSaving": "タイトルを検査しています…",
  "mediaFile.discSelectionFailed":
    "ディスクのタイトルの選択を保存できませんでした",
  "mediaFile.analysisHeading": "メディアの検査 {{status}}",
  "mediaFile.analysisLatestInspection": "最新の検査 {{status}}（{{time}}）",
  "mediaFile.analysisPreviousRetained":
    "以前に保存した検査結果は保持されています。",
  "mediaFile.analysisNoneSaved": "このファイルの検査結果は保存されていません。",
  "mediaFile.analysisBudgetExhausted": "検査の上限に達しました。",
  "mediaFile.analysisSummary":
    "長さ {{duration}} · 全体 {{overall}} · 映像 {{video}}",
  "mediaFile.analysisBudgetStopped":
    "確認の上限に達したため、検査を停止しました。",
  "mediaFile.analysisProgram": "プログラム {{id}}",
  "mediaFile.analysisProgramStreams": "ストリーム {{ids}}",
  "mediaFile.analysisSelected": "選択中",
  "mediaFile.analysisChapters": "チャプター",
  "mediaFile.analysisAttachments": "添付ファイル",
  "mediaFile.analysisUnknownType": "不明な種類",
  "mediaFile.analysisBytes": "{{count}} バイト",
  "mediaFile.analysisCaptionService":
    "{{standard}} 字幕サービス {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "不明な言語",
  "mediaFile.streamUnknownCodec": "不明なコーデック",
  "mediaFile.streamLanguage": "言語",
  "mediaFile.streamProfileLevel": "プロファイル / レベル",
  "mediaFile.streamBitrate": "ビットレート",
  "mediaFile.streamEstimatedBitrate": "推定ビットレート",
  "mediaFile.streamDimensions": "サイズ",
  "mediaFile.streamPixelFormat": "ピクセル形式 / 深度",
  "mediaFile.streamFieldOrder": "フィールドオーダー",
  "mediaFile.streamAspectRotation": "アスペクト比 / 回転",
  "mediaFile.streamDeclaredFrameRate": "宣言されたフレームレート",
  "mediaFile.streamObservedFrameRate": "観測されたフレームレート",
  "mediaFile.streamVfrUnknown": "可変フレームレートかどうかは不明",
  "mediaFile.streamVfrObserved": "可変フレームレートを観測",
  "mediaFile.streamVfrNotObserved": "固定フレームレート",
  "mediaFile.streamHdr": "HDR の信号",
  "mediaFile.streamNoHdr": "なし",
  "mediaFile.streamColor": "色域 / 伝達特性 / マトリックス",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "マスタリング輝度",
  "mediaFile.streamDolbyVision": "Dolby Vision のプロファイル / 互換性",
  "mediaFile.streamChannels": "チャンネル / レイアウト",
  "mediaFile.streamSampleRate": "サンプルレート / 形式",
  "mediaFile.streamSampleDepth": "サンプル深度",
  "mediaFile.streamUnknownLayout": "不明なレイアウト",
  "mediaFile.diagnose": "構造ヘッダーを検査",
  "mediaFile.diagnosing": "ヘッダーを検査しています…",
  "mediaFile.diagnosticsFailed": "このファイルを検査できませんでした",
  "mediaFile.diagnosticsScope":
    "範囲を限定したヘッダーのサンプリングでは、すべてのパケットや、デコードした映像と音声の内容は検証されません。",
  "mediaFile.diagnosticsRead":
    "{{milliseconds}} ms で {{bytes}} バイトを読み取りました",
  "mediaFile.diagnosticsSamples":
    "トランスポートパケット {{packets}} 個とフレームヘッダー {{frames}} 個をサンプリングしました",
  "mediaFile.diagnosticsCoverage":
    "ソースのバイトの {{percent}}% を検査しました",
  "mediaFile.diagnosticsRanges": "検査したバイト範囲",
  "mediaFile.diagnosticsTruncated":
    "レポートの上限に達したため、一部の範囲や警告は省略されました。",
  "mediaFile.subtitleCount": "{{count}}字幕",
  "mediaFile.delete": "ファイルを削除",
  "mediaFile.deletePermanently": "完全に削除",
  "mediaFile.deleteRecycleHint":
    "削除するとファイルはごみ箱に移動し、そこから復元できます。.nfo と字幕ファイルはそのまま残ります。",
  "mediaFile.markBad": "不良としてマーク",
  "mediaFile.markBadFile": "不良としてマーク: {{file}}",
  "mediaFile.numberedVersion": "ファイルのバージョン {{number}}",
  "mediaFile.markBadDescription":
    "{{file}} を不良として報告します。この後の対応は、報告ルールまたは運用者が決定します。",
  "mediaFile.markBadOnly": "不良としてマークのみ",
  "mediaFile.markBadOnlyHint":
    "ファイルはディスクに残したまま不良としてマークし、このタイトルに同じファイルが再びインポートされないようにします。",
  "mediaFile.markBadDeleteSearch": "不良としてマークし、削除して検索",
  "mediaFile.markBadDeleteSearchHint":
    "あわせて、ファイルの削除と代わりのリリースの検索を運用者に依頼します。",
  "mediaFile.markBadReason": "このファイルの問題は何ですか？",
  "mediaIssue.reasonLabel": "理由",
  "mediaIssue.reason.corrupted": "再生できない、または再生時に破損している",
  "mediaIssue.reason.wrongContent": "映画またはエピソードが違う",
  "mediaIssue.reason.wrongLanguage": "音声の言語が違う",
  "mediaIssue.reason.audioOutOfSync": "音声がずれている",
  "mediaIssue.reason.poorQuality": "品質の表示よりはるかに悪い",
  "mediaIssue.reason.other": "その他",
  "mediaFile.submitBadReport": "報告を送信",
  "mediaFile.markBadSubmitted": "不良メディアの報告を送信しました",
  "mediaFile.markBadApplied": "ファイルを不良としてマークしました",
  "mediaFile.markBadDeleting":
    "ファイルを不良としてマークしました。削除して代わりを検索しています。",
  "mediaFile.markBadSubmitFailed":
    "報告を送信できませんでした。このバージョンがまだ利用可能か確認して、もう一度お試しください。",
  "mediaIssue.reviewTitle": "不良メディアの確認",
  "mediaIssue.reviewHint":
    "不良としてマークしたファイルは、タイトルのブロックされたリリースからマークを解除できます。",
  "mediaIssue.library": "ライブラリ",
  "mediaIssue.reviewStatus": "確認の状態",
  "mediaIssue.pending": "確認待ち",
  "mediaIssue.approved": "承認済み",
  "mediaIssue.rejected": "却下",
  "mediaIssue.canceled": "キャンセル",
  "mediaIssue.allReports": "すべての報告",
  "mediaIssue.noPending": "このライブラリに確認待ちの報告はありません。",
  "mediaIssue.noReports": "このライブラリに不良メディアの報告はありません。",
  "mediaIssue.reportsFailed":
    "報告を読み込めませんでした。再読み込みしてもう一度お試しください。",
  "mediaIssue.previousPage": "前のページ",
  "mediaIssue.nextPage": "次のページ",
  "mediaIssue.viewReport": "報告を表示",
  "mediaIssue.hideReport": "報告を隠す",
  "mediaIssue.episodes": "エピソード",
  "mediaIssue.requestedAction": "要求されたアクション",
  "mediaIssue.approvedAction": "実行したアクション",
  "mediaIssue.executionError": "実行エラー",
  "mediaIssue.notStarted": "アクションは開始されていません",
  "mediaIssue.blocked": "不良としてマーク済み",
  "mediaIssue.deleting": "削除中",
  "mediaIssue.deleteFailed": "削除に失敗しました",
  "mediaIssue.noEligibleRelease": "代わりになる適格なリリースがありません",
  "mediaIssue.downloadQueued": "代わりのダウンロードをキューに追加しました",
  "mediaIssue.replacementImported": "代わりのファイルをインポートしました",
  "mediaIssue.searching": "代わりのリリースを検索中",
  "mediaIssue.delete": "削除",
  "mediaIssue.deleteTitle": "このファイルを削除して再検索しますか？",
  "mediaIssue.deleteHint":
    "ファイルは不良としてマークされ、ダウンロードフォルダーに残っているコピーとともに削除されます。その後、Scryer が代わりのリリースを検索します。",
  "mediaIssue.deleteRecycleHint":
    "ファイルは不良としてマークされ、ダウンロードフォルダーに残っているコピーとともにごみ箱に移動されます。その後、Scryer が代わりのリリースを検索します。",
  "mediaIssue.deletePermanentHint":
    "ごみ箱はオフになっています。ファイルは不良としてマークされ、ダウンロードフォルダーに残っているコピーとともに完全に削除されます。その後、Scryer が代わりのリリースを検索します。",
  "mediaIssue.deleteAndSearch": "削除して検索",
  "mediaIssue.markBadKeepFile": "不良としてマークし、ファイルは残す",
  "mediaIssue.markBadTitle": "このファイルを不良としてマークしますか？",
  "mediaIssue.markBadHint":
    "ファイルはディスクに残ります。このタイトルに同じファイルが再びインポートされることはありません。",
  "mediaIssue.rejectTitle": "この報告を却下しますか？",
  "mediaIssue.hardLinkedPair":
    "このファイルはダウンロードフォルダー内のコピーとハードリンクされているため、両方の名前が同じデータを指しています。両方の名前を削除しない限り、容量は解放されません。両方の名前を削除するか、キャンセルしてください。",
  "mediaIssue.deleteBothNames": "両方の名前を削除",
  "mediaIssue.unexpectedPreviewScope":
    "プレビューでメディアファイルが 1 つに特定されないため、このファイルは削除できません。",
  "mediaIssue.reviewSaved":
    "確認結果を保存しました。実行状況を見るには「すべての報告」に切り替えてください。",
  "mediaIssue.recycleBinUnavailable":
    "ごみ箱はオンになっていますが使用できないため、何も削除されませんでした。設定を確認するか、ファイルを不良としてマークして残してください。",
  "mediaIssue.remediationUnavailable":
    "この報告は、選択したアクションの対象外です。",
  "mediaIssue.reportedFileChanged":
    "報告されたファイルが報告内容と一致しなくなりました。現在のファイルについて新しく報告してもらってください。",
  "mediaIssue.reject": "却下",
  "mediaIssue.rejectHint":
    "ファイルは不良としてマークされず、ディスク上の内容も変更されません。",
  "subtitle.batchProgress":
    "字幕を検索しています: {{total}} 件中 {{completed}} 件を処理しました。",
  "subtitle.batchCompleted":
    "字幕の検索が完了しました: ダウンロード {{downloaded}} 件、警告のある項目 {{warnings}} 件。",
  "subtitle.batchRunFailed":
    "字幕の検索に失敗しました。ジョブの詳細を確認して再試行してください。",
  "subtitle.batchSearch": "字幕を検索",
  "subtitle.batchQueued":
    "字幕の検索をバックグラウンドのキューに追加しました。",
  "subtitle.batchFailed": "字幕の検索をキューに追加できませんでした。",
  "subtitle.batchSelectionInvalid":
    "同じシリーズから 1～1000 件のエピソードを選択してください。",
  "subtitle.batchLanguagesRequired":
    "検索する前に、取得する字幕の言語を設定してください。",
  "subtitle.batchAlreadyRunning":
    "エピソードの字幕の一括処理はすでに実行中です。",
  "subtitle.search": "字幕の検索",
  "subtitle.searching": "検索中…",
  "subtitle.download": "ダウンロード",
  "subtitle.downloading": "ダウンロード中...",
  "subtitle.noResults": "字幕が見つかりませんでした",
  "subtitle.score": "スコア",
  "subtitle.scoreWithValue": "スコア: {{score}}",
  "subtitle.hearingImpaired": "聴覚障害者向け",
  "subtitle.forced": "強制",
  "subtitle.aiTranslated": "AI翻訳",
  "subtitle.machineTranslated": "機械翻訳",
  "subtitle.external": "外部",
  "subtitle.manualSearch": "手動検索",
  "subtitle.providersRequiredTitle": "字幕プロバイダーが必要です",
  "subtitle.providersRequiredBody":
    "字幕を検索する前に、字幕プロバイダーを少なくとも 1 つ追加して有効にしてください。",
  "subtitle.providersRequiredAction": "字幕プロバイダーを開く",
  "subtitle.providerUnavailableTitle": "字幕サービスを利用できません",
  "subtitle.providerUnavailableBody":
    "このファイルでは現在字幕サービスを利用できません。",
  "subtitle.subtitlesDisabledTitle": "字幕のダウンロードはオフです",
  "subtitle.subtitlesDisabledBody":
    "字幕を検索する前に、字幕の設定で字幕のダウンロードをオンにしてください。",
  "subtitle.blocklist": "ブロックリスト",
  "subtitle.blocklisted": "字幕をブロックリストに追加しました",
  "subtitle.deleteTitle": "この字幕ファイルを削除しますか?",
  "subtitle.deletePermanentHint":
    "ファイルは完全に削除されます。ごみ箱には移動しません。",
  "subtitle.deleted": "字幕を削除しました",
  "subtitle.onDisk": "ディスク上",
  "subtitle.adjusted": "調整済み",
  "subtitle.releaseInfo": "リリース",
  "subtitle.provider": "プロバイダー",
  "subtitle.flags": "フラグ",
  "subtitle.synced": "同期済み",
  "settings.fillerPolicyLabel": "フィラーエピソードポリシー",
  "settings.fillerPolicyDownloadAll": "すべてのエピソードをダウンロード",
  "settings.fillerPolicySkipFiller": "フィラーエピソードをスキップ",
  "settings.recapPolicyLabel": "総集編エピソードポリシー",
  "settings.recapPolicyDownloadAll": "すべてのエピソードをダウンロード",
  "settings.recapPolicySkipRecap": "総集編エピソードをスキップ",
  "settings.releaseNumberingLabel": "リリースの番号付け",
  "settings.releaseNumberingAuto": "自動",
  "settings.releaseNumberingOfficial": "公式の順序",
  "settings.releaseNumberingAlternate": "代替の順序",
  "settings.releaseNumberingDvd": "DVD の順序",
  "settings.releaseNumberingHelper":
    "リリース名のエピソード番号の読み取り方です。代替の順序または DVD の順序では、シリーズのエピソード一覧もその順序になります。",
  "settings.libraryNumberingLabel": "ライブラリの番号付け",
  "settings.libraryNumberingOfficial": "公式のシーズン",
  "settings.libraryNumberingCommunity": "コミュニティのシーズン",
  "settings.libraryNumberingSameAsOfficial": "このシリーズでは公式と同じ",
  "settings.libraryNumberingSwitchTitle":
    "新しいライブラリの番号付けに合わせてファイル名を変更",
  "settings.libraryNumberingSwitched": "ライブラリの番号付けを変更しました",
  "settings.monitorSpecialsLabel": "特別編・OVAのモニタリング",
  "settings.monitorSpecialsDescription":
    "アニメ追加時に特別編とOVAを自動モニタリングします",
  "settings.monitorSpecialsSeriesLabel": "特別編のモニタリング",
  "settings.monitorSpecialsSeriesDescription":
    "シリーズの追加時に特別編を自動的にモニタリングする",
  "settings.interSeasonMoviesLabel": "シーズン間劇場版",
  "settings.interSeasonMoviesDescription":
    "シーズン間の正典劇場版のナラティブエントリを作成します",
  "settings.monitorFillerMoviesLabel": "モニターフィラームービー",
  "settings.monitorFillerMoviesDescription":
    "フィラーとして分類された映画をダウンロード キューに含める",
  "settings.afterFileDelete": "ファイル削除後",
  "settings.afterFileDeleteStopMonitoring": "モニタリングを停止",
  "settings.afterFileDeleteKeepMonitoring": "モニタリングを継続",
  "settings.importModeLabel": "インポートモード",
  "settings.importModeDescription":
    "検証済みのライブラリへのインポート後に、ダウンロード側のファイルを残すか削除するかを選択します。",
  "settings.importModeHardlinkCopy": "ハードリンク / コピー",
  "settings.importModeMove": "移動",
  "settings.setPermissionsLinuxLabel": "Unix のパーミッションを設定",
  "settings.setPermissionsLinuxDescription":
    "Unix でのインポート時に、設定したファイルモードとグループを適用します。数値のグループは GID として扱われます。",
  "settings.fileChmodLabel": "ファイルの chmod",
  "settings.folderChmodLabel": "フォルダーの chmod",
  "settings.chownGroupLabel": "所有グループ",
  "settings.fileChmodDeriveFromFolder": "フォルダーの chmod から決定",
  "settings.chmodPresetOwnerWriteEveryoneRead":
    "所有者は書き込み、その他は読み取り",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "所有者とグループは書き込み、その他は読み取り",
  "settings.chmodPresetOwnerGroupWrite": "所有者とグループは書き込み",
  "settings.chmodPresetOwnerWriteGroupRead":
    "所有者は書き込み、グループは読み取り",
  "settings.chmodPresetEveryoneWrite": "全員が書き込み",
  "settings.chmodPresetCustom": "カスタム",
  "settings.sidecarFilesTitle": "サイドカーファイル",
  "settings.libraryFullHashBackfillTitle": "バックグラウンドハッシュ",
  "settings.libraryFullHashBackfillLabel": "夜間にファイルをハッシュ",
  "settings.libraryFullHashBackfillDescription":
    "このライブラリの各ファイルを夜間に一度読み取り、内容全体のハッシュを記録します。スピンダウンさせているディスク上のライブラリではオフにしてください。その場合、ファイルのハッシュは移動・インポート・チェックで必要になったときだけ読み取られます。",
  "settings.libraryFullHashBackfillDisableTitle":
    "夜間ハッシュをオフにしますか？",
  "settings.libraryFullHashBackfillDisableWarning":
    "これを無効にすると、特定のファイル移動が100%安全であることをScryerが保証しにくくなります。",
  "settings.libraryFullHashBackfillDisableConfirm": "オフにする",
  "settings.libraryFullHashBackfillEnabledStatus":
    "このライブラリの夜間ハッシュをオンにしました。",
  "settings.libraryFullHashBackfillDisabledStatus":
    "このライブラリの夜間ハッシュをオフにしました。",
  "settings.identityStorageTitle": "識別とストレージ",
  "settings.mediaProfilesTitle": "メディアプロファイル",
  "settings.mediaProfilesHelp":
    "「カタログのデフォルトを継承」のままにするとカタログに従い、ライブラリごとに上書きすることもできます。解決された値は各コントロールの下に表示されます。",
  "settings.importBehaviorTitle": "インポートの動作",
  "settings.libraryUnsavedChanges": "保存されていない変更",
  "settings.nfoWriteOnImportLabel": "インポート時にNFOを書き込み",
  "settings.nfoWriteOnImportDescription":
    "インポートされたメディアと一緒にKodi/Jellyfin/Emby互換の.nfoメタデータファイルを書き込みます。既存の.nfoファイルが上書きされることはありません",
  "settings.plexmatchWriteOnImportLabel": "インポート時に.plexmatchを書き込み",
  "settings.plexmatchWriteOnImportDescription":
    "名前推測なしで正確なシリーズマッチングのためのPlexヒントファイルを書き込みます",
  "settings.minAvailabilityLabel": "最低利用可能性",
  "settings.minAvailability.default": "ライブラリのデフォルトを使用",
  "settings.minAvailability.announced": "告知済み",
  "settings.minAvailability.in_cinemas": "上映中",
  "settings.minAvailability.released": "リリース済み",
  "status.titleRequired": "タイトルは必須です。",
  "status.facetRequired": "タイプは必須です。",
  "status.catalogAddSuccess": "{{name}}をカタログに追加しました。",
  "status.catalogAddSuccessAutoSearch":
    "{{name}}をカタログに追加しました。自動検索がキューに追加されました。",
  "status.requestSubmitted": "{{name}} のリクエストを送信しました。",
  "status.queueSuccess": "{{name}}をキューに追加しました",
  "status.primaryMovieFileUpdated": "プライマリ映画ファイルを更新しました",
  "status.primaryEpisodeFileUpdated":
    "プライマリエピソードファイルを更新しました",
  "status.blocklistEntryCleared": "ブロックされたリリースを削除しました",
  "status.episodeFilesDeleteQueued":
    "{{count}} 個のエピソードファイルの削除をキューに追加しました",
  "status.episodeFilesDeleted":
    "{{count}} 個のエピソードファイルを削除しました",
  "status.mediaFileDeleteQueued":
    "メディアファイルの削除をキューに追加しました",
  "status.mediaFileDeleted": "メディアファイルを削除しました",
  "libraryFiles.manage": "ファイルを管理",
  "libraryFiles.openTitle": "タイトルを開く",
  "libraryFiles.allSeasons": "すべてのシーズン",
  "libraryFiles.unassignedOnly": "割り当てなしのみ",
  "libraryFiles.noMatches":
    "これらのフィルターに一致するファイルはありません。",
  "libraryFiles.clearFilters": "フィルターをクリア",
  "libraryFiles.selectPage": "このページのすべてのファイルを選択",
  "libraryFiles.deleteFiles": "ファイルを削除",
  "libraryFiles.deleteRecycleHint":
    "削除するとファイルはごみ箱に移動し、そこから復元できます。.nfo と字幕ファイルはそのまま残ります。",
  "libraryFiles.excludedCount": "削除されないファイル: {{count}}",
  "libraryFiles.excluded.linkedFilm":
    "このファイルは別のタイトルのリンクされた映画と共有されています。",
  "libraryFiles.excluded.preview": "このファイルの削除を確認できませんでした。",
  "libraryFiles.excluded.folderUnknown": "タイトルのフォルダーが不明です。",
  "libraryFiles.excluded.outsideFolder":
    "ファイルまたはその字幕がタイトルフォルダーの外にあります。",
  "libraryFiles.excluded.outsideRoots":
    "ファイルまたはそのタイトルフォルダーがライブラリのルート内にありません。",
  "libraryFiles.excluded.rootUnavailable":
    "このファイルを含むライブラリのルートにアクセスできません。",
  "libraryFiles.excluded.recycleBinDisabled":
    "このファイルのライブラリのルートでは、ごみ箱がオフになっています。",
  "error.reason.MEDIA_FILES_SEASON_WITHOUT_TITLE":
    "シーズンを選ぶ前にタイトルを選択してください。",
  "error.reason.MEDIA_FILES_TOO_MANY_FILTER_VALUES":
    "フィルターで選択されている値が多すぎます。",
  "error.reason.MEDIA_FILES_NONE_CHOSEN":
    "ファイルを 1 つ以上選択してください。",
  "error.reason.MEDIA_FILES_TOO_MANY_CHOSEN":
    "一度に削除するファイルの選択数が多すぎます。",
  "error.reason.MEDIA_FILES_SPAN_FACETS":
    "選択したファイルはすべて同じメディアの種類である必要があります。",
  "error.reason.MEDIA_FILES_NONE_DELETABLE":
    "選択したファイルはどれも削除できません。",
  "status.mediaFilesDeleteQueued":
    "{{count}} 個のファイルの削除をキューに追加しました",
  "status.mediaFilesDeleted": "{{count}} 個のファイルを削除しました",
  "status.queuedLatest": "{{name}}の最新リリースをキューに追加しました",
  "status.nothingFound": "結果が見つかりません。",
  "status.searchingTvdb": "TVDB メタデータ「{{query}}」を検索しています。",
  "status.foundTvdb": "{{count}}件のTVDB結果が見つかりました。",
  "status.foundNzb": "{{count}}件のNZBGeek結果が見つかりました。",
  "status.renamePreviewGenerated":
    "リネームプレビュー準備完了: {{total}}件中{{renamable}}件変更可能。",
  "status.renameQueued":
    "バックグラウンドで名前を変更しています。進行状況はアクティビティに表示されます。",
  "status.releaseMissingCandidateToken":
    "選択したリリースに検証済みの候補トークンがありません。",
  "status.searchResultsExpired":
    "検索結果の有効期限が切れました。もう一度検索してください",
  "status.deleteCatalogConfirm":
    "カタログから{{name}}を削除しますか？下のオプションでローカルファイルも削除できます。",
  "status.bulkMonitorSuccess":
    "{{count}} 件のタイトルをモニタリング対象にしました。",
  "status.bulkMonitorPartial":
    "{{count}} 件のタイトルをモニタリング対象にしました。{{failed}} 件は失敗しました。",
  "status.bulkMonitorFailed":
    "選択したタイトルをモニタリング対象にできませんでした。",
  "status.bulkUnmonitorSuccess":
    "{{count}} 件のタイトルのモニタリングを解除しました。",
  "status.bulkUnmonitorPartial":
    "{{count}} 件のタイトルのモニタリングを解除しました。{{failed}} 件は失敗しました。",
  "status.bulkUnmonitorFailed":
    "選択したタイトルのモニタリングを解除できませんでした。",
  "status.bulkTitleUpdateSuccess": "{{count}} 件のタイトルを更新しました。",
  "status.bulkTitleUpdatePartial":
    "{{count}} 件のタイトルを更新しました。{{failed}} 件は失敗しました。",
  "status.bulkTitleUpdateFailed": "選択したタイトルを更新できませんでした。",
  "status.bulkDeletePreviewFailed":
    "選択したタイトルのうち {{failed}} 件の削除プレビューを準備できませんでした。",
  "status.bulkTitleDeleteFailed": "選択したタイトルを削除できませんでした。",
  "status.bulkRenamePreviewFailed":
    "{{failed}} 件のタイトルの名前変更をプレビューできませんでした。",
  "status.bulkRenameFailed": "選択したタイトルの名前を変更できませんでした。",
  "status.bulkRenameQueued":
    "バックグラウンドで {{count}} 件のタイトルの名前を変更しています。進行状況はアクティビティに表示されます。",
  "status.bulkRenameForbidden":
    "選択したすべてのライブラリでタイトルの名前を変更する権限がありません。",
  "status.titleMatchUpdated": "{{name}} の一致を更新しました。",
  "status.languageChanged":
    "インターフェース言語を{{language}}に変更しました。",
  "status.languageSaveFailed":
    "言語をプロファイルに保存できませんでした。ほかのブラウザーでは現在の言語のままです。",
  "status.catalogViewSaveFailed":
    "このレイアウトをプロファイルに保存できませんでした。このブラウザーでのみ適用されます。",
  "status.editingIndexer": "インデクサー{{name}}を編集中",
  "status.editingDownloadClient": "ダウンロードクライアント{{name}}を編集中",
  "status.editingSubtitleProvider": "字幕プロバイダー {{name}} を編集中",
  "status.deletingUser": "ユーザー{{name}}を削除しますか？",
  "status.deletingUserListsWarning":
    "このユーザーがフォローしているリストとその同期履歴も削除されます。",
  "status.userDeleted": "ユーザー {{name}} を削除しました。",
  "status.userLoginEnabled": "{{name}} のログインを有効にしました。",
  "status.userLoginDisabled": "{{name}} のログインを無効にしました。",
  "status.deletingIndexer": "インデクサー{{name}}を削除しますか？",
  "status.deletingSubtitleProvider":
    "字幕プロバイダー {{name}} を削除しますか？",
  "status.userRequired": "ユーザー名とパスワードは必須です。",
  "status.passwordRequired": "パスワードは必須です。",
  "status.failedToCreate": "アイテムの作成に失敗しました。",
  "status.failedToDelete": "アイテムの削除に失敗しました。",
  "status.failedToLoad": "データの読み込みに失敗しました。",
  "status.failedToUpdate": "アイテムの更新に失敗しました。",
  "status.managePermissionsRequired":
    "権限を編集するには「権限の管理」が必要です。",
  "status.indexerCreated": "インデクサーを保存しました。",
  "status.indexerUpdated": "インデクサーを更新しました。",
  "status.indexerSynced": "{{name}} が管理するインデクサーを同期しました。",
  "status.mismatchRecoveryQueued":
    "不一致回復アイテムを {{count}} 件キューに追加しました。",
  "status.titleScanSuccess":
    "スキャン完了。{{imported}}件インポート、{{skipped}}件スキップ、{{unmatched}}件未一致。",
  "status.titleMonitoringEnabled": "タイトルモニタリングが有効になりました。",
  "status.titleMonitoringDisabled": "タイトルモニタリングが無効になりました。",
  "status.indexerDeleted": "インデクサー{{name}}を削除しました。",
  "plugins.failure.invalidConfig":
    "プラグインはこの設定を使用できませんでした。設定を確認して、もう一度お試しください。",
  "plugins.failure.authFailed":
    "サービスが認証情報を拒否しました。API キー、ユーザー名、またはパスワードを確認してください。",
  "plugins.failure.rateLimited":
    "サービスから Scryer にリクエストを減らすよう求められました。しばらくしてからもう一度お試しください。",
  "plugins.failure.upstreamUnavailable":
    "サービスに接続できないか、応答がありませんでした。アドレスを確認して、もう一度お試しください。",
  "plugins.failure.unsupported": "プラグインはこの操作に対応していません。",
  "plugins.failure.temporary":
    "プラグインで一時的な問題が発生しました。しばらくしてからもう一度お試しください。",
  "plugins.failure.permanent":
    "プラグインはこのリクエストを完了できませんでした。状況が変わるまで、再試行しても解決しません。",
  "plugins.failure.hostFailure":
    "プラグインが予期せず停止しました。詳細は Scryer のログを確認してください。",
  "plugins.failure.timedOut": "プラグインの応答に時間がかかりすぎました。",
  "plugins.failure.resourceLimit": "プラグインのメモリが不足しました。",
  "plugins.failure.withDetail": "{{reason}} 詳細: {{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "サービスがユーザー名またはパスワードを拒否しました。両方を確認して、もう一度お試しください。",
  "plugins.failure.invalidApiKey":
    "サービスが API キーを拒否しました。キーを確認して、もう一度お試しください。",
  "plugins.failure.invalidPasskey":
    "サービスがパスキーを拒否しました。パスキーを確認して、もう一度お試しください。",
  "plugins.failure.invalidCookie":
    "サービスがセッション Cookie を拒否しました。ブラウザーから新しい Cookie をコピーして、もう一度お試しください。",
  "plugins.failure.captchaRequired":
    "サービスが CAPTCHA を要求しています。サービスのウェブサイトで一度サインインしてから、もう一度お試しください。",
  "plugins.failure.twoFactorRequired":
    "このサインインには二要素認証コードが必要です。代わりに API キーまたはアプリパスワードを使用してください。",
  "plugins.failure.accountBanned":
    "サービスがこのアカウントを凍結しました。解決するにはサービスにお問い合わせください。",
  "plugins.failure.accountDisabled":
    "サービスがこのアカウントを無効にしました。サービスのウェブサイトでアカウントを確認してください。",
  "plugins.failure.endpointNotFound":
    "このアドレスでサービスが見つかりませんでした。URL とベースパスを確認してください。",
  "plugins.failure.tlsError":
    "サービスへの安全な接続に失敗しました。アドレスと証明書を確認してください。",
  "plugins.failure.invalidResponse":
    "サービスからの応答をプラグインが読み取れませんでした。アドレスが正しいサービスを指しているか確認してください。",
  "plugins.failure.quotaExceeded":
    "アカウントがサービスの利用上限に達しました。リセットされるまで待つか、上限を引き上げてください。",
  "plugins.failure.itemNotFound":
    "このアイテムはサービス上にもう存在しません。",
  "plugins.failure.downloadRejected":
    "ダウンロードクライアントがこのダウンロードを拒否しました。",
  "plugins.failure.pathNotWritable":
    "プラグインが設定されたフォルダーに書き込めませんでした。",
  "plugins.failure.unknown": "プラグインが問題を報告しました: {{code}}",
  "status.testingIndexerConnection": "接続をテスト中…",
  "status.indexerConnectionTestPassed":
    "インデクサー接続テストに成功しました。",
  "status.indexerConnectionTestFailed":
    "インデクサー接続テストに失敗しました。",
  "status.testingSubtitleProviderConnection":
    "字幕プロバイダーへの接続をテストしています…",
  "status.subtitleProviderConnectionTestPassed":
    "字幕プロバイダーへの接続テストに成功しました。",
  "status.subtitleProviderConnectionTestFailed":
    "字幕プロバイダーへの接続テストに失敗しました。",
  "status.ruleCreated": "ルールを保存しました。",
  "status.ruleUpdated": "ルールを更新しました。",
  "status.ruleDeleted": "ルール{{name}}を削除しました。",
  "status.ruleToggled": "ルール{{name}}が{{state}}されました。",
  "status.editingRule": "ルール{{name}}を編集中",
  "status.deletingRule": "ルール{{name}}を削除しますか？",
  "status.mediaServerCreated": "メディアサーバーの接続を保存しました。",
  "status.mediaServerRefreshSubscriptionFailed":
    "メディアサーバーの接続は保存しましたが、次のライブラリ更新の登録は作成されませんでした: {{events}}。{{reason}}",
  "status.mediaServerUpdated": "メディアサーバーの接続を更新しました。",
  "status.mediaServerDeleted": "メディアサーバー {{name}} を削除しました。",
  "status.plexServersDiscovered": "Plex サーバーを読み込みました。",
  "status.editingMediaServer": "メディアサーバー {{name}} を編集中",
  "status.deletingMediaServer": "メディアサーバー {{name}} を削除しますか？",
  "status.testingMediaServerConnection":
    "{{server}} への接続をテストしています…",
  "status.mediaServerConnectionTestPassed":
    "{{server}} への接続テストに成功しました。",
  "status.mediaServerConnectionTestFailed":
    "{{server}} への接続テストに失敗しました。",
  "status.downloadClientCreated": "ダウンロードクライアントを保存しました。",
  "status.downloadClientUpdated": "ダウンロードクライアントを更新しました。",
  "status.downloadClientDeletedWithMappings":
    "ダウンロードクライアント {{name}} を削除しました。{{count}} 個のインデクサーが「自動」に戻りました。",
  "status.indexerDownloadClientMappingSaving":
    "ダウンロードクライアントのルーティングを保存しています…",
  "status.indexerDownloadClientMappingSaved":
    "{{name}} のダウンロードクライアントのルーティングを保存しました。",
  "status.testingDownloadClient": "{{client}}の接続をテスト中…",
  "status.downloadClientConnectionTestPassed":
    "{{client}}の接続テストに成功しました。",
  "status.downloadClientConnectionTestFailed":
    "{{client}}の接続テストに失敗しました。",
  "status.autoSearchNoCandidates":
    "{{name}} のリリースが見つかりません: どのインデクサーも候補を返しませんでした。ルーティングカテゴリとインデクサーの状態を確認してください。",
  "status.autoSearchAllRejected":
    "{{name}} のリリースが見つかりません: 自動検索が {{count}} 件の候補をすべて却下しました。{{reasons}}",
  "status.queueFailed": "キュー操作に失敗しました。",
  "status.grabFailed": "取得に失敗しました。",
  "status.grabResultUnavailable":
    "取得は完了しましたが、その結果はもう参照できません。ダウンロードキューを確認してください。",
  "status.grabOutcomeUnknown":
    "取得の結果を最後まで追跡できませんでした。ダウンロードキューを確認してください。",
  "status.apiError": "リクエスト失敗",
  "status.permissionDenied": "この操作を行う権限がありません。",
  "user.created": "ユーザー{{name}}を作成しました。",
  "user.permissionsUpdated": "{{name}}の権限を更新しました。",
  "user.passwordUpdated": "{{name}}のパスワードを更新しました。",
  "user.mfaReset": "{{name}} の認証要素をリセットしました。",
  "profile.accountInfo": "アカウント",
  "profile.appearance": "外観",
  "profile.facetVisibility": "メディアタイプ",
  "profile.facetVisibilityDescription":
    "ナビゲーション、ディスカバリー、検索、選択肢に表示するメディアタイプを選択します。すでにあるタイトルには引き続きアクセスできます。",
  "profile.facetVisibilityLastVisible":
    "少なくとも 1 つのメディアタイプを表示したままにする必要があります。",
  "profile.facetVisibilityDisabledByAdmin":
    "管理者がこのメディアタイプを全員に対してオフにしています。",
  "profile.facetVisibilitySaved": "メディアタイプの設定を保存しました。",
  "profile.discoveryShowAdult": "ディスカバリーと検索に成人向けタイトルを表示",
  "profile.discoveryShowAdultDescription":
    "オンにするまで、成人向けタイトルはディスカバリー、おすすめ、タイトル検索に表示されません。すでにあるタイトルには影響しません。",
  "profile.discoveryShowAdultNotAllowed":
    "管理者がこのインスタンスで成人向けコンテンツを許可していません。",
  "profile.discoveryShowAdultSaved": "成人向けタイトルの設定を保存しました。",
  "profile.appearanceDescription":
    "アカウントでの Scryer の見た目をカスタマイズします。",
  "profile.highlightColor": "強調色",
  "profile.highlightColorHelp":
    "選択、アクティブなナビゲーション、バッジ、主要なアクションに使用します。",
  "profile.highlightColorCustom": "カスタムカラー",
  "profile.highlightColorModel": "カラーモデル",
  "profile.highlightColorApply": "色を適用",
  "profile.highlightColorCancel": "キャンセル",
  "profile.highlightColorSaved": "強調色を更新しました。",
  "profile.highlightColorSaveFailed": "強調色を更新できませんでした。",
  "color.indigo": "インディゴ",
  "color.violet": "バイオレット",
  "color.sky": "スカイ",
  "color.teal": "ティール",
  "color.emerald": "エメラルド",
  "color.green": "グリーン",
  "color.cyan": "シアン",
  "color.rose": "ローズ",
  "color.red": "レッド",
  "color.fuchsia": "フューシャ",
  "profile.changePassword": "パスワード変更",
  "profile.currentPassword": "現在のパスワード",
  "profile.newPassword": "新しいパスワード",
  "profile.confirmPassword": "パスワード確認",
  "profile.passwordMismatch": "パスワードが一致しません",
  "profile.passwordUpdated": "パスワードを変更しました。",
  "profile.passkeys": "パスキー",
  "profile.passkeysDescription":
    "デバイスでのサインインを速くするパスキーを追加または削除します。",
  "profile.passkeyAdd": "パスキーを追加",
  "profile.passkeyAdding": "パスキーを追加しています…",
  "profile.passkeyLabel": "パスキー",
  "profile.passkeyCreatedAt": "作成日時",
  "profile.passkeyLastUsedAt": "最終使用",
  "profile.passkeyNeverUsed": "未使用",
  "profile.passkeyAdded": "パスキーを追加しました。",
  "profile.passkeyDeleted": "パスキーを削除しました。",
  "profile.passkeyDeleteConfirmTitle": "パスキーを削除しますか？",
  "profile.passkeyDeleteConfirmDescription":
    "このパスキーではアカウントにサインインできなくなります。",
  "profile.passkeyDeleteFailed": "パスキーを削除できませんでした。",
  "profile.passkeyOperationFailed": "パスキーのリクエストに失敗しました。",
  "profile.totp": "認証アプリ",
  "profile.totpDescription":
    "再認証に、1Password などの認証アプリのワンタイムコードを使用します。",
  "profile.totpStartEnrollment": "認証アプリを設定",
  "profile.totpOpenSetupLink": "設定用リンクを開く",
  "profile.totpSecret": "セットアップキー",
  "profile.totpCode": "ワンタイムコード",
  "profile.totpVerifyAndEnable": "確認して有効にする",
  "profile.totpEnabled": "認証アプリを有効にしました。",
  "profile.totpDisabled": "認証アプリのリンクを解除しました。",
  "profile.totpEnabledAt": "有効化日時",
  "profile.totpLastUsedAt": "最終使用",
  "profile.totpRecoveryRemaining": "残りのリカバリーコード",
  "profile.totpRecoveryCodes": "リカバリーコード",
  "profile.totpActionDescription":
    "この認証アプリを管理するには、認証アプリのコードを入力してください。",
  "profile.totpDisable": "認証アプリのリンクを解除",
  "profile.totpRegenerateRecoveryCodes": "新しいリカバリーコード",
  "profile.totpRecoveryCodesRegenerated": "リカバリーコードを再生成しました。",
  "profile.totpOperationFailed": "認証アプリのリクエストに失敗しました。",
  "profile.linkedAccountsEmpty": "リンクされた外部アカウントはまだありません。",
  "profile.linkedAccountsLoadFailed":
    "リンク済みのアカウントを読み込めませんでした。",
  "profile.linkAccountLoadFailed": "リンクのオプションを読み込めませんでした。",
  "profile.linkedAccountConnection": "接続",
  "profile.linkedAccountUnknownConnection": "不明な接続",
  "profile.linkedAccountStatus": "状態",
  "profile.linkJellyfinAccount": "Jellyfin / Silo をリンク",
  "profile.linkPlexAccount": "Plex をリンク",
  "profile.linkAccountConnection": "接続",
  "profile.linkAccountUsername": "ユーザー名",
  "profile.linkAccountChooseAccount": "アカウントを選択",
  "profile.linkAccountAlreadyLinked": "{{username}}（リンク済み）",
  "profile.linkAccountPassword": "パスワード",
  "profile.linkAccountPasswordlessHint":
    "この Jellyfin アカウントにパスワードがない場合は空のままにしてください。パスワードのないアカウントはリンクできますが、Scryer へのサインインには使えません。",
  "profile.linkAccountSubmit": "アカウントをリンク",
  "profile.linkAccountCancel": "キャンセル",
  "profile.linkAccountNoConnections": "利用できる接続がありません。",
  "profile.linkAccountLinked": "外部アカウントをリンクしました。",
  "profile.linkAccountFailed": "外部アカウントをリンクできませんでした。",
  "profile.signInWithPlexToLink": "Plex でサインイン",
  "profile.unlinkAccount": "リンクを解除",
  "profile.linkedAccountUnlinked": "リンク済みのアカウントを削除しました。",
  "profile.linkedAccountUnlinkFailed":
    "アカウントのリンクを解除できませんでした。",
  "auth.signIn": "サインイン",
  "auth.signingIn": "サインインしています…",
  "auth.username": "ユーザー名",
  "auth.password": "パスワード",
  "auth.totpCode": "ワンタイムコード",
  "auth.signInFailedGeneric":
    "サインインに失敗しました。サインイン情報を確認して、もう一度お試しください。",
  "auth.signInRateLimited":
    "サインインの試行回数が多すぎます。しばらく待ってからもう一度お試しください。",
  "auth.signInWithScryerPassword": "Scryer のパスワードでサインイン",
  "auth.signInWithJellyfin": "Jellyfin / Silo でサインイン",
  "auth.jellyfinFailed": "Jellyfin でのサインインに失敗しました。",
  "auth.signInWithPlex": "Plex でサインイン",
  "auth.plexFailed": "Plex でのサインインに失敗しました。",
  "auth.plexPinFlowPending":
    "Plex のウィンドウでサインインを完了してください。",
  "auth.passkeySigningIn": "パスキーでサインインしています…",
  "auth.passkeyUnsupported": "このブラウザーはパスキーに対応していません。",
  "auth.passkeyCancelled": "パスキーのリクエストはキャンセルされました。",
  "auth.totpCodeRequired":
    "サインインを完了するには、Scryer のワンタイムコードを入力してください。",
  "auth.mfaSetupTitle": "Scryer の MFA を設定",
  "auth.mfaSetupDescription":
    "サインインに成功しました。今後のサインインを確認できるように、Scryer のワンタイムコードを今すぐ設定してください。",
  "auth.mfaSetupStartFailed": "MFA の設定を開始できませんでした。",
  "auth.mfaSetupCompleteFailed": "MFA の設定を完了できませんでした。",
  "auth.mfaSetupCancel": "サインインに戻る",
  "auth.mfaRecoveryCodesDescription":
    "これらのリカバリーコードを安全な場所に保存してください。認証アプリにアクセスできない場合、各コードを 1 回ずつ使用できます。",
  "auth.continue": "続行",
  "auth.logoutButton": "サインアウト",
  "nav.wanted": "ウォンテッド",
  "wanted.title": "ウォンテッド項目",
  "wanted.refreshing": "更新中…",
  "wanted.filterTitle": "タイトルのフィルター",
  "wanted.filterTitlePlaceholder": "タイトルを絞り込む…",
  "wanted.colLatestDecision": "最新の判断",
  "wanted.totalCount": "{{count}}件",
  "wanted.colTitle": "タイトル",
  "wanted.colType": "タイプ",
  "wanted.colStatus": "ステータス",
  "wanted.colConvergence": "収束状態",
  "wanted.colLastSearch": "最終検索",
  "wanted.colIndexers": "インデクサー",
  "wanted.convergence.searching": "検索中 {{covered}}/{{routed}}",
  "wanted.convergence.converged": "RSS監視中",
  "wanted.convergence.convergedHint":
    "すべてのインデクサーを検索済み — 新しいリリースはRSS経由で届きます。再確認するには検索を実行してください。",
  "wanted.convergence.deferred": "インデクサーのクォータ待ち",
  "wanted.convergence.deferredHint":
    "残りのインデクサーはクールダウン中またはクォータ切れです。検索は自動的に再開されます。",
  "wanted.convergence.queuedHot": "待機中 · 新着",
  "wanted.convergence.queuedCold": "待機中 · ロングテール",
  "wanted.searchJobStarted": "検索を開始しました。",
  "wanted.searchJobProgress":
    "{{processed}}/{{total}} 件の検索ステップが完了しました。{{title}}",
  "wanted.searchNoEligibleWork":
    "ダウンロードやアップグレードが必要なモニタリング中の項目はありません。",
  "wanted.searchNoAcceptableReleases":
    "検索が完了しました。条件を満たすリリースは見つかりませんでした。",
  "wanted.searchSnapshotMissing":
    "検索の応答が不完全でした。もう一度試す前にアクティビティを確認してください。",
  "wanted.searchInvalidSeason":
    "このシーズンを特定できませんでした。タイトルを更新して、もう一度お試しください。",
  "wanted.searchJobComplete":
    "検索完了: {{processed}}件検索、{{grabbed}}件取得、{{failed}}件失敗。",
  "wanted.searchJobCancelled":
    "{{processed}}件処理後に検索をキャンセルしました。{{grabbed}}件取得済み。",
  "wanted.colPhase": "フェーズ",
  "wanted.colScore": "スコア",
  "wanted.searchNow": "今すぐ検索",
  "wanted.pause": "一時停止",
  "wanted.resume": "再開",
  "wanted.actionRecoverMismatch": "不一致を回復",
  "wanted.status.wanted": "未取得",
  "wanted.status.grabbed": "取得済み",
  "wanted.status.completed": "完了",
  "wanted.status.paused": "一時停止",
  "wanted.type.movie": "映画",
  "wanted.type.episode": "エピソード",
  "wanted.type.seriesMovie": "シリーズ映画",
  "wanted.decision.eligible": "対象",
  "wanted.decision.titleMismatch": "タイトル不一致",
  "wanted.decision.titleYearMismatch": "年が異なる",
  "wanted.decision.episodicReleaseForMovie": "映画ではなくエピソード",
  "wanted.decision.episodeMismatch": "エピソードが一致しない",
  "wanted.decision.categoryMismatch": "カテゴリーが一致しない",
  "wanted.decision.ambiguousIdentity": "識別があいまい",
  "wanted.decision.qualityBlocked": "品質でブロック",
  "wanted.decision.episodeAvailabilityBlocked": "放送日待ち",
  "wanted.decision.minimumSeeders": "シーダーが少なすぎる",
  "wanted.decision.packBelowMissingThreshold":
    "パックが欠落のしきい値に満たない",
  "wanted.decision.packForSingleEpisode": "1 エピソードに対するパック",
  "wanted.decision.upgradeRejected": "アップグレード拒否",
  "wanted.decision.pendingDelay": "保留中の遅延",
  "wanted.decision.alreadyActive": "すでにアクティブ",
  "wanted.decision.parseAmbiguous": "リリース名があいまい",
  "wanted.decision.parseUnparseable": "リリース名を認識できない",
  "wanted.decision.numberingPackUnresolved":
    "パックに含まれるエピソードが不明確",
  "wanted.decision.episodeNotMonitored": "エピソードはモニタリング対象外",
  "wanted.decision.acquisitionPaused": "取得を一時停止中",
  "wanted.decision.acquisitionStateUnavailable": "取得の状態を確認できない",
  "wanted.decision.negativeScore": "マイナスのスコア",
  "wanted.decision.cutoffReached": "カットオフ到達済み",
  "wanted.decision.properForOldFile": "既存のファイルが古く PROPER の対象外",
  "wanted.decision.queuedBetterOrEqual": "同等以上のリリースをダウンロード中",
  "wanted.decision.protocolDisabled": "遅延プロファイルでプロトコルが無効",
  "wanted.decision.downloadSourceGone": "インデクサーで提供終了",
  "wanted.decision.repackGroupMismatch": "別グループの REPACK",
  "wanted.decision.movieAvailabilityBlocked": "映画の公開待ち",
  "wanted.decision.subtitlesOnly": "字幕のみで動画なし",
  "wanted.decision.animeNumberingAmbiguous": "エピソード番号があいまい",
  "wanted.decision.queuedItemBlocksUpgrade": "現在のダウンロードを待機中",
  "wanted.decision.acceptInitial": "初回受理",
  "wanted.decision.acceptUpgrade": "アップグレード受理",
  "wanted.decision.rejectInsufficientDelta": "差分不足",
  "wanted.decision.rejectCooldown": "クールダウン中",
  "wanted.decision.rejectNotAllowed": "許可されていません",
  "wanted.loadingDecisions": "リリース判定を読み込み中…",
  "wanted.noDecisions": "まだリリース判定の記録はありません。",
  "wanted.noItems": "ウォンテッド項目が見つかりません。",
  "wanted.context.movie": "映画の欲しいアイテム",
  "wanted.context.episode": "エピソードの欲しいアイテム",
  "wanted.context.seasonEpisode":
    "シーズン{{seasonNumber}}エピソードの欲しいアイテム",
  "wanted.context.seriesMovie": "シリーズ映画の欲しいアイテム",
  "wanted.prev": "前へ",
  "wanted.next": "次へ",
  "wanted.timeNow": "今",
  "wanted.timeHoursMinutes": "{{hours}} 時間 {{minutes}} 分",
  "wanted.timeMinutes": "{{minutes}} 分",
  "wanted.decRelease": "リリース",
  "wanted.decDecision": "判定",
  "wanted.decScore": "スコア",
  "wanted.decDelta": "デルタ",
  "wanted.decSize": "サイズ",
  "wanted.decDate": "日付",
  "wanted.scoreBreakdown": "スコアの内訳",
  "wanted.tabWanted": "ウォンテッド項目",
  "wanted.tabCutoff": "カットオフ未達",
  "wanted.tabWaiting": "公開待ち",
  "waiting.title": "公開待ち",
  "waiting.noItems": "公開を待っている監視中の映画はありません。",
  "cutoff.searchAll": "すべて検索",
  "cutoff.searchProgress": "{{total}}件中{{current}}件を検索中…",
  "cutoff.colTitleEpisode": "タイトル / エピソード",
  "cutoff.colCurrentQuality": "現在の品質",
  "cutoff.colTargetQuality": "目標品質",
  "cutoff.noItems":
    "監視中の映画とエピソードはすべて品質プロファイルのカットオフを満たしています。",
  "cutoff.totalCount": "カットオフ未達 {{count}}件",
  "cutoff.filterFacet": "タイプ",
  "cutoff.allFacets": "すべてのタイプ",
  "settings.notifications": "通知",
  "settings.notificationChannels": "チャンネル",
  "settings.notificationSubscriptions": "サブスクリプション",
  "settings.notificationChannelCreate": "チャンネル追加",
  "settings.notificationChannelCreateNew": "新しいチャンネルを作成",
  "settings.notificationChannelUpdate": "チャンネル更新",
  "settings.notificationSubscriptionCreate": "サブスクリプション追加",
  "settings.notificationSubscriptionCreateNew": "新しい登録を作成",
  "settings.notificationSubscriptionUpdate": "サブスクリプション更新",
  "settings.notificationChannelConfirmDiscardTitle":
    "現在のチャンネルの編集を破棄しますか？",
  "settings.notificationChannelConfirmDiscardDescription":
    "現在の通知チャンネルの編集内容は失われます。",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "現在の登録の編集を破棄しますか？",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "現在の通知の登録の編集内容は失われます。",
  "settings.notificationNoChannels": "通知チャンネルが設定されていません。",
  "settings.notificationNoSubscriptions":
    "通知サブスクリプションが設定されていません。",
  "settings.notificationEventType": "イベントタイプ",
  "settings.notificationScope": "スコープ",
  "settings.notificationScope.global": "グローバル",
  "settings.notificationScope.facet": "ファセット",
  "settings.notificationScope.title": "タイトル",
  "settings.notificationScopeId": "スコープID",
  "settings.notificationScopeIdPlaceholderTitle": "タイトルID",
  "settings.notificationChannel": "チャンネル",
  "settings.notificationTest": "テスト",
  "settings.notificationTestSuccess": "テスト通知を送信しました。",
  "settings.notificationTestFailed": "テスト通知の送信に失敗しました。",
  "settings.notificationProviderType": "プロバイダータイプ",
  "settings.notificationNoProviders":
    "通知プラグインがインストールされていません。先にプラグインページから通知プラグインをインストールしてください。",
  "settings.notificationJellyfinSubscriptionHint":
    "「インポート完了」は、インポート後に Jellyfin / Silo のスキャンを開始する一般的なトリガーです。ここでは、ライブラリを更新できる Jellyfin / Silo のイベントのみを使用できます。",
  "settings.notificationEvent.grab": "リリース取得",
  "settings.notificationEvent.download": "ダウンロードに失敗しました",
  "settings.notificationEvent.upgrade": "インポートされたアップグレード",
  "settings.notificationEvent.importComplete": "インポートが完了しました",
  "settings.notificationEvent.importRejected": "インポートが拒否されました",
  "settings.notificationEvent.rename": "ファイル名が変更されました",
  "settings.notificationEvent.titleAdded": "タイトル追加",
  "settings.notificationEvent.titleDeleted": "タイトルを削除しました",
  "settings.notificationEvent.titleMoved": "タイトルを移動しました",
  "settings.notificationEvent.fileDeleted": "ファイルが削除されました",
  "settings.notificationEvent.fileRestored": "ファイルが復元されました",
  "settings.notificationEvent.fileDeletedForUpgrade":
    "アップグレードのためにファイルが削除されました",
  "settings.notificationEvent.postProcessingCompleted": "後処理が完了しました",
  "settings.notificationEvent.subtitleDownloaded": "字幕をダウンロードしました",
  "settings.notificationEvent.subtitleSearchFailed": "字幕検索に失敗しました",
  "settings.notificationEvent.mediaRequestSubmitted":
    "メディアリクエストが送信されました",
  "settings.notificationEvent.mediaRequestApproved":
    "メディアリクエストが承認されました",
  "settings.notificationEvent.mediaRequestRejected":
    "メディアリクエストが拒否されました",
  "settings.notificationEvent.mediaRequestCanceled":
    "メディアリクエストがキャンセルされました",
  "settings.notificationEvent.healthIssue": "健康問題",
  "settings.notificationEvent.healthRestored": "健康が回復しました",
  "settings.notificationEvent.applicationUpdate":
    "アプリケーションのアップデート",
  "settings.notificationEvent.manualInteractionRequired":
    "手動による操作が必要です",
  "settings.notificationEvent.test": "テスト通知",
  "settings.notificationEvent.listTitleAdded": "リストがタイトルを追加",
  "settings.notificationEvent.listRequestSubmitted": "リストのリクエストを送信",
  "settings.notificationEvent.listItemHeld": "リスト項目を保留",
  "settings.notificationEvent.listTitleLeft": "タイトルがリストから外れた",
  "settings.notificationEvent.listSyncFailed": "リストの同期に失敗",
  "settings.notificationEvent.listUnfollowed": "リストのフォローを解除",
  "status.notificationChannelCreated": "通知チャンネルを保存しました。",
  "status.notificationChannelUpdated": "通知チャンネルを更新しました。",
  "status.notificationChannelDeleted": "通知チャンネル{{name}}を削除しました。",
  "status.notificationSubscriptionCreated":
    "通知サブスクリプションを保存しました。",
  "status.notificationSubscriptionUpdated":
    "通知サブスクリプションを更新しました。",
  "status.notificationSubscriptionDeleted":
    "通知サブスクリプションを削除しました。",
  "status.editingNotificationChannel": "チャンネル{{name}}を編集中",
  "status.deletingNotificationChannel":
    "通知チャンネル{{name}}を削除しますか？",
  "status.editingNotificationSubscription": "サブスクリプションを編集中",
  "status.deletingNotificationSubscription":
    "この通知サブスクリプションを削除しますか？",
  "wanted.tabPending": "保留中",
  "pending.title": "保留中のリリース",
  "pending.noItems": "保留中のリリースはありません。",
  "pending.colRelease": "リリース",
  "pending.colScore": "スコア",
  "pending.colSize": "サイズ",
  "pending.colIndexer": "インデクサー",
  "pending.colAddedAt": "追加日時",
  "pending.colDelayUntil": "利用可能",
  "pending.colReason": "理由",
  "pending.colRole": "役割",
  "pending.reason.pendingDelay": "遅延プロファイルにより保留中",
  "pending.reason.minimumAge": "Usenet の最小経過時間に達していません",
  "pending.reason.releaseAgeUnknown": "リリースの経過時間が不明",
  "pending.reason.downloadClientUnavailable":
    "利用できるダウンロードクライアントがありません",
  "pending.reason.ambiguousIdentity": "一致が不明確なため確認が必要",
  "pending.role.primary": "優先",
  "pending.role.fallback": "代替",
  "pending.status.needsReview": "要確認",
  "pending.phase.needsReview": "確認",
  "pending.forceGrab": "今すぐ取得",
  "pending.dismiss": "取り消し",
  "pending.grabbed": "リリースを取得しました。",
  "pending.grabRejected":
    "取得が拒否されました — リリースがブロックされているか、利用できません。",
  "pending.dismissed": "リリースを取り消しました。",
  "setup.welcomeTitle": "Scryerへようこそ",
  "setup.welcomeDescription": "使い始めるための基本設定を行いましょう。",
  "setup.freshSetup": "新規セットアップ",
  "setup.freshSetupDescription":
    "メディアパスを設定し、qBittorrentなどのプロバイダーをインストールし、クライアントとインデクサーをステップごとに追加します。",
  "setup.importSetup": "Sonarr / Radarrからインポート",
  "setup.importSetupDescription": "既存の設定をScryerに取り込みます。",
  "setup.restoreSetup": "バックアップから復元",
  "setup.restoreSetupDescription":
    "Scryer のバックアップバンドルをアップロードして、この新しいインスタンスに復元します。",
  "setup.stepAppearance": "外観",
  "setup.appearanceTitle": "外観を選択",
  "setup.appearanceDescription":
    "アカウントのスタイルと色を選択します。プロフィールからいつでも変更できます。",
  "setup.stepVisibility": "表示する内容",
  "setup.visibilityTitle": "表示する内容を選択",
  "setup.visibilityNote":
    "ここでオフにしたものは、後から設定でオンにできます。",
  "setup.visibilitySubtitles":
    "選択した言語の字幕を検索してダウンロードします。",
  "setup.visibilityOverlays":
    "メディアサーバーのポスターに、解像度や音声などのバッジを追加します。",
  "setup.visibilityTranscoding":
    "お使いのデバイスで再生できる形式とサイズにファイルを変換します。",
  "setup.visibilityPostProcessing":
    "ダウンロードのインポート後に、独自のスクリプトを実行します。",
  "setup.visibilityLists":
    "公開リストやランキングをフォローし、そのタイトルを自動で追加します。",
  "setup.visibilityProxies":
    "インデクサーとダウンロードの通信を、設定したプロキシ経由にします。",
  "setup.stepPrivacy": "プライバシー",
  "setup.privacyTitle": "プライバシー",
  "setup.privacyDescription":
    "メディアファイルはサーバー上に残ります。これらの設定で、Scryer が他のサービスに送信する内容が決まります。3 つとも後から設定で変更できます。",
  "setup.privacyPolicyLink": "Scryer のプライバシーポリシーを読む",
  "setup.privacyDiscoveryIs":
    "ライブラリ内のタイトルのメタデータ ID（TMDB、TVDB、AniDB など）のみを Scryer のメタデータゲートウェイに送信し、ディスカバリーが所有作品に似たタイトルを推薦できるようにします。",
  "setup.privacyDiscoveryIsNot":
    "視聴データがゲートウェイに送信されることは一切ありません。あなたとユーザーが視聴した内容は、あなたのサーバーに残ります。ライブラリのデータは匿名で処理され、保存されません。ゲートウェイは推薦を作成する間だけデータを保持し、その後削除します。個人を特定できる情報は一切含まれません。",
  "setup.privacySrrdbIs":
    "SABnzbd または NZBGet のダウンロードのファイル名が難読化されている場合、Scryer は各動画ファイルのチェックサムとサイズを srrdb.com に送信して本来の名前を調べます。",
  "setup.privacySrrdbIsNot":
    "ファイル名やパス、その他ライブラリに関する情報は送信されず、ファイル名が変更されることもありません。",
  "setup.privacyDiscdbIs":
    "自動インポートが Blu-ray ディスクのフォルダーである場合、Scryer はディスクの動画ファイルのサイズから作ったフィンガープリントを TheDiscDB に送信し、ディスク上のどのタイトルが本編かを調べます。",
  "setup.privacyDiscdbIsNot":
    "ファイル名、パス、ライブラリやディスクに関するその他の情報は送信しません。",
  "setup.stepMediaPaths": "メディアパス",
  "setup.stepPlugins": "プラグイン",
  "setup.stepDownloadClient": "ダウンロードクライアント",
  "setup.stepIndexer": "インデクサー",
  "setup.stepSummary": "まとめ",
  "setup.stepConnect": "接続",
  "setup.stepRestore": "復元",
  "setup.restoreTitle": "バックアップバンドルから復元",
  "setup.restoreDropTargetTitle":
    "ここにバックアップバンドルをドラッグ＆ドロップ",
  "setup.restoreDropTargetFormats":
    "暗号化された .enc バックアップのみ対応しています。",
  "setup.restoreSelectFile": "ファイルを選択",
  "setup.restoreClearFile": "選択をクリア",
  "setup.restoreNoFile": "続行するにはバックアップバンドルを選択してください。",
  "setup.restorePasswordRequired":
    "続行する前にバンドルのパスワードを入力してください。",
  "setup.restoreInspect": "バンドルを検査",
  "setup.restoreApply": "今すぐ復元",
  "setup.restoreChooseAnother": "別のバンドルを選択",
  "setup.restoreSummaryTitle": "バンドルの内容",
  "setup.restoreConfirmDescription":
    "新規セットアップ用のデータベースを置き換え、復元したインスタンスのシークレットを書き込み、Scryer を復元したインスタンスとして再起動します。",
  "setup.restoreRefusal.deadlineExceeded":
    "復元が 1 時間の制限を超えたため、安全に停止しました。もう一度お試しください。",
  "setup.restoreRefusal.maintenanceActive":
    "復元または回復がすでに進行中です。完了するまでお待ちください。",
  "setup.restoreRefusal.interrupted":
    "復元は完了する前に中断されました。もう一度お試しください。",
  "setup.restoreRefusal.attemptNotFound":
    "この復元の試行はもう存在しません。復元を最初からやり直してください。",
  "setup.restoreRefusal.recoveryRequired":
    "復元が安全であることを確認できませんでした。もう一度試す前にサーバーのログを確認してください。",
  "setup.restoreRefusal.operationInvalid":
    "復元のリクエストは単独で送信する必要があります。ページを再読み込みして、もう一度お試しください。",
  "setup.restoreRefusal.restartFailed":
    "復元の準備はできましたが、Scryer を復元した状態で再起動できませんでした。「復元を再試行」でバックアップを再度展開せずに再起動をやり直すか、Scryer を再起動して完了してください。",
  "setup.restoreCreatedAt": "作成日時",
  "setup.restoreSourceVersion": "元のバージョン",
  "setup.restoreSourceEngine": "元のエンジン",
  "setup.restoreMigrationKey": "元のマイグレーションキー",
  "setup.restoreTotalRows": "合計行数",
  "setup.personaTitle": "品質プリファレンス",
  "setup.personaDescription":
    "コンテンツの種類ごとに出発点を選んでください。これは基本設定にすぎません。品質プロファイルは後から 設定 → 品質プロファイル で細かく調整できます。",
  "setup.facetMovies": "映画",
  "setup.facetSeries": "シリーズ",
  "setup.facetAnime": "アニメ",
  "setup.qualityTarget": "品質",
  "setup.scoringFocus": "ペルソナ",
  "setup.personaBalancedDesc":
    "ほとんどのセットアップに適したデフォルトです。リマックスを追求せずに良い品質を提供します。",
  "setup.personaAudiophileDesc":
    "最高の忠実度。BluRay、リマックス、ロスレスオーディオ、HDR、大きなファイルを優先します。",
  "setup.personaEfficientDesc":
    "GBあたり最高品質。x265、WEB-DL、コンパクトなエンコードを優先します。",
  "setup.personaCompatibleDesc":
    "あらゆるデバイスで再生可能。H.264をH.265より優先し、Dolby Visionを避け、幅広い互換性を提供します。",
  "setup.pluginsTitle": "使用するプロバイダーをインストール",
  "setup.pluginsDescription":
    "qBittorrentなどのサービスは、Scryerで設定する前にプラグインとして追加する必要があります。",
  "setup.pluginsBuiltInTitle": "組み込み済み",
  "setup.pluginsBuiltInDescription":
    "NZBGetとSABnzbdは追加インストールなしで設定できます。",
  "setup.pluginsAvailableHint":
    "このホストで使用する公式プラグインをインストールしてください。後で設定から変更できます。",
  "setup.pluginsNoneFound":
    "プラグインが見つかりません。レジストリを更新するか、組み込みプロバイダーで続行してください。",
  "setup.recommendedHeading": "おすすめ",
  "setup.recommendedHint":
    "ほとんどの環境で必要なプラグインです。Scryer の使い方に合うものをインストールしてください。",
  "setup.recommendedArchiveTitle": "アーカイブの展開",
  "setup.recommendedArchiveReason":
    "トレントを使う場合や字幕をダウンロードする場合にインストールしてください。どちらも RAR や ZIP のアーカイブで届くことがよくあります。",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "字幕",
  "setup.recommendedSubtitlesReason":
    "Scryer で字幕を管理する場合にインストールしてください。Enhanced Sync は字幕を動画に合わせ、OpenSubtitles は映画とテレビ番組を、Jimaku と AnimeTosho はアニメをカバーします。",
  "setup.recommendedAdvancedIndexersTitle": "高度なインデクサー",
  "setup.recommendedAdvancedIndexersReason":
    "Prowlarr の複雑なインデクサー（Cardigann エンジンをベースにしたもの）を使う場合にインストールしてください。",
  "setup.recommendedMediaServerTitle": "メディアサーバー",
  "setup.recommendedMediaServerReason":
    "Scryer が何かをインポートしたときにメディアサーバーを更新します。使っているものを選んでください。",
  "setup.rulePacksHeading": "ルールパック",
  "setup.rulePacksHint":
    "Scryer が最適なリリースを選ぶのに役立つコミュニティのスコアリングルールです。後から 設定 → ルール で調整できます。",
  "setup.rulePackTrashTitle": "TRaSH Guides",
  "setup.rulePackTrashReason":
    "リリースグループ、音声、HDR、サイズ、望ましくないリリースについての TRaSH Guides の推奨に基づいてリリースをスコアリングします。",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "アニメを集めている場合はオンにしてください。SeaDex が入手可能な最良のものとして挙げるリリースを優先します。",
  "setup.rulePackUnavailable":
    "現在は利用できません。レジストリを更新してもう一度お試しください。",
  "setup.otherPluginsHeading": "その他のプラグイン",
  "setup.mediaPathsTitle": "メディアの保存場所は？",
  "setup.mediaPathsDescription":
    "Scryerがメディアを整理するルートフォルダを設定してください。",
  "setup.moviesPath": "映画パス",
  "setup.seriesPath": "シリーズパス",
  "setup.animePath": "アニメパス",
  "setup.optional": "（任意）",
  "setup.browse": "参照",
  "setup.addMediaFolder": "フォルダーを追加",
  "setup.removeMediaFolder": "フォルダーを削除",
  "setup.mediaPathsNoneChosen":
    "フォルダーが選択されていないため、このライブラリは変更されません。",
  "setup.mediaPathNotReachable": "まだアクセスできません",
  "setup.mediaPathsNotReachableWarning":
    "一部のメディアパスにはまだアクセスできません。保存済みのため、後で設定から変更できます。",
  "setup.mediaPathsStoredRootsLoaded":
    "ライブラリの保存済みフォルダーが読み込まれ、一覧が置き換えられました。フォルダーを確認してから、もう一度「次へ」を押してください。",
  "setup.mediaPathsVerificationUnavailable":
    "これらのパスを確認できませんでした。続行して、後で設定から変更できます。",
  "setup.downloadClientTitle": "ダウンロードクライアントを追加",
  "setup.downloadClientDescription":
    "Scryerは選択したクライアントにダウンロードを送信します。前のステップでインストールしたプラグインがここに表示されます。",
  "setup.weaverHook":
    "Weaver をご存じですか？Usenet とトレントに対応した最高のダウンローダーで、Scryer と連携するように作られています。",
  "setup.weaverHookLink": "詳しく見る",
  "setup.indexerTitle": "インデクサーを追加",
  "setup.indexerDescription":
    "インデクサーはScryerが検索するリリースデータベースを提供します。",
  "setup.summaryTitle": "準備完了",
  "setup.summaryDescription":
    "設定内容は以下の通りです。後で設定から変更できます。",
  "setup.summaryPersona": "ペルソナ",
  "setup.summaryMediaPaths": "メディアパス",
  "setup.summaryDownloadClient": "ダウンロードクライアント",
  "setup.summaryIndexer": "インデクサー",
  "setup.summarySkipped": "スキップ済み",
  "setup.next": "次へ",
  "setup.back": "戻る",
  "setup.finish": "セットアップを完了",
  "setup.importOnly": "インポートのみ",
  "setup.importAndScan": "インポートしてスキャン",
  "setup.connectionSuccess": "接続成功",
  "setup.connectionFailed": "接続失敗",
  "setup.saved": "保存済み",
  "setup.required": "この項目は必須です",
  "setup.skip": "スキップ",
  "setup.skipSetup": "セットアップをすべてスキップ",
  "setup.skipping": "スキップ中…",
  "setup.findApiKey": "APIキーを探す",
  "setup.connectAndScan": "接続してスキャン",
  "setup.connectError": "接続失敗",
  "setup.connected": "接続済み",
  "setup.notSupported": "サポート対象外",
  "setup.importing": "インポート中…",
  "setup.summaryImportedClients": "インポートされたダウンロードクライアント",
  "setup.summaryImportedIndexers": "インポートされたインデクサー",
  "setup.monitorWarmupTitle": "モニタリング状態のインポートを準備しています",
  "setup.monitorWarmupDescription":
    "最後のインポート手順を速くするため、Scryer がバックグラウンドでモニタリング状態を取得しています。",
  "setup.monitorWarmupQueued": "進行状況の詳細を待っています…",
  "setup.monitorWarmupLoadingIndexers": "インデクサーを検出しています",
  "setup.monitorWarmupLoadingMovies": "映画を読み込んでいます",
  "setup.monitorWarmupLoadingSeries": "シリーズを読み込んでいます",
  "setup.monitorWarmupLoadingEpisodes": "エピソードを読み込んでいます",
  "setup.monitorWarmupBuildingSnapshot": "スナップショットを作成しています",
  "setup.monitorWarmupReady": "準備完了",
  "setup.monitorWarmupFailed":
    "バックグラウンドの準備中にエラーが発生しました。インポートを開始すると Scryer が再試行します。",
  "setup.monitorWarmupCanceled":
    "バックグラウンドの準備はキャンセルされました。必要に応じて Scryer が再開します。",
  "setup.importFinalizeFailed":
    "Scryer はこのインポートのモニタリング状態の準備を完了できませんでした。",
  "setup.apiKeyMasked":
    "Sonarr/RadarrはこのAPIキーを非表示にしています。このクライアントをインポートするには手動で入力してください:",
  "setup.stepLibraries": "ライブラリ",
  "setup.stepQuality": "品質",
  "setup.stepSources": "ソース",
  "setup.continue": "続行",
  "setup.finishImport": "インポートを完了",
  "setup.connectMultiTitle": "Sonarr、Radarr、Prowlarr に接続",
  "setup.connectMultiDescription":
    "Scryer が取り込むすべてのインスタンスの URL と API キーを追加してください。それぞれ複数接続でき、少なくとも 1 つは必要です。",
  "setup.librariesTitle": "ライブラリと割り当て",
  "setup.librariesDescription":
    "コンテンツを分類したい方法ごとにライブラリを作成し、すべてのソースのルートをそこに割り当てます。",
  "setup.qualityPersonaTitle": "品質とペルソナ",
  "setup.qualityPersonaDescription":
    "割り当てた各ライブラリの品質プロファイルと調整用のペルソナを選択します。",
  "setup.sourcesTitle": "クライアントとインデクサー",
  "setup.sourcesDescription":
    "引き継ぐダウンロードクライアントとインデクサーを選択します。",
  "setup.importReadyTitle": "インポートの準備完了",
  "setup.importReadyDescription":
    "Scryer が取り込む前に、すべての内容を確認してください。",
  "setup.addInstance": "{{product}} を追加",
  "setup.instanceName": "インスタンス名",
  "setup.unnamedInstance": "名前のないインスタンス",
  "setup.removeInstance": "インスタンスを削除",
  "setup.prowlarrDiscoveryFailed":
    "Prowlarr のインデクサーを検出できませんでした。",
  "setup.importInstanceUrl": "URL",
  "setup.testing": "テストしています…",
  "setup.couldntConnect": "接続できませんでした",
  "setup.enterUrlAndKey": "確認するには URL と API キーを入力してください",
  "setup.apiKeyHelpHint": "Settings → General",
  "setup.secretDraftOtherUserWarning":
    "別のユーザーが保存したインポートの下書きがあります。ここで自分のキーを入力すると、そのユーザーが保存した認証情報が置き換えられます。",
  "setup.sourceRoots": "ソースのルート",
  "setup.addSourceRoot": "ソースのルートを追加",
  "setup.chooseFolder": "フォルダーを選択…",
  "setup.unmappedCountOne": "未割り当て 1 件",
  "setup.unmappedCountMany": "未割り当て {{count}} 件",
  "setup.allRootsMapped":
    "すべてのソースのルートを割り当てました — 割り当てを外すには、ここにドラッグして戻してください",
  "setup.dragRootIntoLibrary": "各ルートをライブラリにドラッグしてください",
  "setup.dropRootsHere": "ここにルートをドロップ",
  "setup.removeSourceRoot": "ソースのルートを削除",
  "setup.manualRootPathAria": "手動で指定するソースのルートのパス",
  "setup.renameLibraryAria": "{{name}} の名前を変更",
  "setup.previewLoading": "インスタンスからソースのルートを読み込んでいます…",
  "setup.previewError": "ソースのルートを読み込めませんでした。",
  "setup.retry": "再試行",
  "setup.noCompatibleLibrary": "互換性のあるライブラリはまだありません。",
  "setup.createFacetLibrary": "{{facet}} のライブラリを作成",
  "setup.addLibrary": "ライブラリを追加",
  "setup.newLibraryFor": "新しいライブラリの種類…",
  "setup.cancel": "キャンセル",
  "setup.renameLibrary": "名前を変更",
  "setup.renameInstance": "名前を変更",
  "setup.deleteLibrary": "ライブラリを削除",
  "setup.remap": "パスを再設定",
  "setup.assignToLibrary": "ライブラリに割り当て",
  "setup.moveToAnotherLibrary": "別のライブラリに移動",
  "setup.assignSheetTitle": "ライブラリに割り当て",
  "setup.moveToUnassigned": "未割り当てに移動",
  "setup.noPathSet": "（パス未設定）",
  "setup.remapTitle": "パスを再設定",
  "setup.remapExplain":
    "Scryer は、モニタリング状態を正しく再適用できるように、{{instance}} が報告したパスを出所として保持します。Scryer のホストではそのファイルが別のパスにある場合は、下で設定してください。",
  "setup.remapAsReported": "ソースが報告したパス",
  "setup.remapScryerHostPath": "Scryer ホスト上のパス",
  "setup.remapResetToSource": "ソースの値に戻す",
  "setup.remapSave": "再設定を保存",
  "setup.mappedPathValidationChecking":
    "割り当てたすべてのソースのパスに Scryer がアクセスできるか確認しています…",
  "setup.invalidMappedPathTitle":
    "Scryer はこの割り当て済みのソースのパスにアクセスできません",
  "setup.invalidMappedPathsTitle":
    "Scryer は割り当て済みのソースのパス {{count}} 件にアクセスできません",
  "setup.invalidMappedPathsHelp":
    "これらのルートは割り当て済みですが、そのパスが Scryer から見えません。続行する前に、それぞれを Scryer ホスト上の対応するフォルダーに再設定してください。",
  "setup.remapInvalidRootAria": "{{name}} のパスを {{path}} から再設定",
  "setup.library": "ライブラリ",
  "setup.qualityProfile": "品質プロファイル",
  "setup.persona": "ペルソナ",
  "setup.qualityNoLibraries":
    "品質を設定するには、少なくとも 1 つのソースのルートをライブラリに割り当ててください。",
  "setup.persona.balanced.name": "バランス",
  "setup.persona.balanced.desc": "妥当なサイズで十分な品質",
  "setup.persona.audiophile.name": "オーディオファイル",
  "setup.persona.audiophile.desc": "最高の忠実度、大きめのファイル",
  "setup.persona.efficient.name": "効率重視",
  "setup.persona.efficient.desc": "小さめのエンコードでディスクを節約",
  "setup.persona.compatible.name": "互換性重視",
  "setup.persona.compatible.desc": "ダイレクト再生しやすく、幅広く対応",
  "setup.downloadClients": "ダウンロードクライアント",
  "setup.indexers": "インデクサー",
  "setup.merged": "統合済み",
  "setup.from": "取得元",
  "setup.passwordRequired": "パスワードは必須です。",
  "setup.indexerApiKeyHelpLink": "インデクサーの API キーを確認する",
  "setup.provenanceSource": "ソース",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "クライアントとインデクサーを読み込んでいます…",
  "setup.duplicatesMerged": "インスタンス間の重複を統合しました",
  "setup.summaryLibraries": "ライブラリ",
  "setup.summaryLibrariesDetail": "映画、シリーズ、アニメ全体",
  "setup.summaryInstancesConnected": "接続済みのインスタンス",
  "setup.summaryInstancesConnectedDetail":
    "Sonarr {{sonarr}} · Radarr {{radarr}}",
  "setup.summaryRootsMapped": "割り当て済みのソースのルート",
  "setup.summaryRootsMappedDetail": "Scryer のライブラリに振り分け済み",
  "setup.summaryPathsRemapped": "再設定したパス",
  "setup.summaryPathsRemappedDetail": "モニタリング状態のために出所を保持",
  "setup.summaryClientsMerged": "インスタンス間で統合",
  "setup.summaryIndexersEnabled": "対応済みかつ有効",
  "settings.runSetupWizard": "セットアップウィザードを実行",
  "history.title": "履歴",
  "history.empty": "履歴イベントはありません",
  "history.loadError": "履歴を読み込めませんでした。",
  "history.retry": "再試行",
  "history.event": "イベント",
  "history.initial": "初回",
  "history.upgrade": "アップグレード",
  "history.prospectiveEpisodes": "見込みのエピソード",
  "history.titleColumn": "タイトル",
  "history.date": "日付",
  "history.actor": "実行者",
  "history.allEvents": "すべてのイベント",
  "history.eventTypes": "イベントの種類",
  "history.eventTypesSelected": "{{count}} 種類のイベント",
  "history.grabbed": "取得済み",
  "history.downloadFailed": "ダウンロード失敗",
  "history.blocklisted": "ブロック済み",
  "history.scanned": "スキャン済み",
  "history.imported": "インポート済み",
  "history.importFailed": "インポート失敗",
  "history.importSkipped": "インポートスキップ",
  "history.importRejectedByRule": "ルールにより拒否",
  "history.downloadCompleted": "ダウンロード完了",
  "history.fileUpgraded": "アップグレード済み",
  "history.fileRecycled": "ごみ箱に移動済み",
  "history.fileDeleted": "削除済み",
  "history.fileRestored": "復元済み",
  "history.markedBad": "不良としてマーク",
  "history.fileRenamed": "名前変更済み",
  "history.titleMoved": "移動済み",
  "history.rematched": "再マッチ",
  "history.seedingStarted": "シード中",
  "history.seedingCompleted": "シード完了",
  "history.seedingOutcome.removed": "ダウンロードクライアントから削除",
  "history.seedingOutcome.paused": "ダウンロードクライアントで一時停止",
  "history.seedingOutcome.kept": "ダウンロードクライアントに保持",
  "history.seedingOutcome.vanished":
    "ダウンロードクライアントにすでに存在しない",
  "history.seedingOutcome.handedOff":
    "ダウンロードクライアントに残し、追跡を終了",
  "history.seedingReason.notTorrent": "Torrentではない",
  "history.seedingReason.notInClient":
    "ダウンロードクライアントにTorrentがもう存在しない",
  "history.seedingReason.blackhole": "削除するとファイルも消える",
  "history.seedingReason.privateWithoutGoal":
    "シード目標のないプライベートTorrent",
  "history.seedingReason.goalUnmet": "シード目標は未達成",
  "history.seedingReason.clientLimitMet":
    "ダウンロードクライアントはシード上限に達したと報告",
  "history.seedingReason.clientLimitUnmet":
    "ダウンロードクライアントはシード上限に未達と報告",
  "history.seedingReason.noVerdict":
    "シード目標がなく、ダウンロードクライアントも完了を報告していない",
  "history.seedingReason.handedOff": "インポート後に引き渡し済み",
  "history.seedingReason.unfinishedPrivate": "未完了のプライベートTorrent",
  "history.seedingReason.unfinishedNoGoal":
    "シードするものがない未完了のTorrent",
  "history.seedingReason.stateUnavailable": "シード状態を読み取れなかった",
  "history.seedingReason.protocolUnavailable":
    "ダウンロードクライアントのプロトコルを読み取れなかった",
  "history.seedingReason.goalsUnavailable":
    "保存されたシード目標を読み取れなかった",
  "history.seedingReason.removalOff": "完了したダウンロードの削除はオフ",
  "history.subtitleDownloaded": "字幕をダウンロード",
  "history.subtitleFailed": "字幕の取得に失敗",
  "history.subtitleDeleted": "字幕を削除",
  "history.subtitleBlocklisted": "字幕をブロック",
  "history.downloadIgnored": "無視",
  "history.downloadMissing": "クライアントに表示されていません",
  "history.actions": "操作",
  "history.expandDetails": "イベント詳細を展開",
  "history.collapseDetails": "イベント詳細を折りたたむ",
  "history.collectionId": "コレクション ID",
  "history.episodeCountSingle": "1エピソード",
  "history.episodeCountMultiple": "{{count}}エピソード",
  "history.unknownEvent": "不明",
  "history.noMore": "これ以上のイベントはありません",
  "history.pageRange": "{{start}} – {{end}}",
  "history.loadMore": "もっと読み込む",
  "history.placement": "配置",
  "history.placementHardLink": "ハードリンク",
  "history.placementCopy": "コピー",
  "history.placementServerCopy": "サーバー側でコピー",
  "history.placementSymlink": "シンボリックリンク",
  "history.placementRenamed": "所定の場所に移動",
  "history.placementAlreadyPresent": "ライブラリに登録済み",
  "history.linkFallbackFailed": "ハードリンクに失敗したためコピーしました",
  "history.linkFallbackNotPossible":
    "ここではハードリンクができないためコピーしました",
  "history.linkFallbackUnverifiable":
    "ハードリンクを確認できなかったためコピーしました",
  "history.linkFallbackError": "エラー {{code}}",
  "indexerErrors.title": "インデクサーのエラー履歴",
  "indexerErrors.scopedTitle": "{{indexer}} — エラー履歴",
  "indexerErrors.history": "エラー履歴",
  "indexerErrors.refresh": "更新",
  "indexerErrors.retry": "再試行",
  "indexerErrors.loading": "インデクサーのエラーを読み込んでいます…",
  "indexerErrors.loadingResponse": "記録された応答を読み込んでいます…",
  "indexerErrors.loadMore": "さらに読み込む",
  "indexerErrors.noMore": "記録された応答はこれ以上ありません",
  "indexerErrors.loadError": "インデクサーのエラー履歴を読み込めませんでした。",
  "indexerErrors.detailLoadError": "記録された応答を読み込めませんでした。",
  "indexerErrors.detailMissing": "この記録された応答はもう利用できません。",
  "indexerErrors.empty":
    "過去 30 日間にインデクサーのエラーは記録されていません。",
  "indexerErrors.retentionNotice":
    "インデクサーのエラーは 30 日間保持されます。HTTP 応答には記録されたヘッダーと本文が含まれ、通信の失敗では診断情報のみが保持されます。",
  "indexerErrors.occurred": "発生日時",
  "indexerErrors.indexer": "インデクサー",
  "indexerErrors.operation": "操作",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "分類",
  "indexerErrors.message": "メッセージ",
  "indexerErrors.contentType": "コンテンツタイプ",
  "indexerErrors.providerCode": "プロバイダーのコード {{code}}",
  "indexerErrors.expand": "記録された応答を展開",
  "indexerErrors.collapse": "記録された応答を折りたたむ",
  "indexerErrors.response": "記録された HTTP 応答",
  "indexerErrors.noHttpResponse":
    "HTTP 応答を受信していません。この通信の失敗には診断情報のみがあります。",
  "indexerErrors.headers": "応答ヘッダー",
  "indexerErrors.noHeaders": "応答ヘッダーは記録されていません。",
  "indexerErrors.body": "応答本文",
  "indexerErrors.formatted": "整形済み",
  "indexerErrors.raw": "生データ",
  "indexerErrors.redacted": "[保存前に伏せ字化]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "プレビューは {{size}} のうち最初の 1 MiB に制限されています。記録されたすべてのバイトを確認するには、本文全体をダウンロードしてください。",
  "indexerErrors.emptyBody": "応答本文は空です。",
  "indexerErrors.binaryBody":
    "この {{size}} の応答は有効な UTF-8 ではありません。記録されたバイトを確認するにはダウンロードしてください。",
  "indexerErrors.downloadFullBody": "本文全体をダウンロード",
  "settings.autoBackupsTitle": "自動バックアップ",
  "settings.autoBackupsDisabledMissingKeyToastTitle":
    "自動バックアップが無効になりました",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "自動バックアップには、保存済みのバックアップキーが必要になりました。「バックアップ」を開いてキーを設定し、再び有効にしてください。",
  "settings.autoBackupsDisabledMissingKeyToastAction": "バックアップを開く",
  "settings.autoBackupsTime": "毎日のバックアップ時刻",
  "settings.autoBackupsHour": "時",
  "settings.autoBackupsMinute": "分",
  "settings.autoBackupsNextRun": "次回の自動バックアップ",
  "settings.autoBackupsNextRunNeedsKey":
    "無効（先にパスワードを保存してください）",
  "settings.autoBackupsKeyLabel": "自動バックアップのキー",
  "settings.autoBackupsKeyHelpLabel": "自動バックアップのキーについて",
  "settings.autoBackupsSetKey": "自動バックアップのキーを設定",
  "settings.autoBackupsKeyAlreadySetHint": "（バックアップキー設定済み）",
  "settings.autoBackupsKeyCleared": "バックアップキーを消去しました。",
  "settings.autoBackupsClearKeyTitle": "バックアップキーを消去しますか？",
  "settings.autoBackupsClearKeyConfirm":
    "保存済みの自動バックアップのキーが削除されます。そのキーで作成した既存のバックアップを復元するには、引き続きそのキーが必要です。",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "保存済みの自動バックアップのキーが削除され、新しいキーを保存するまで自動バックアップはオフになります。そのキーで作成した既存のバックアップを復元するには、引き続きそのキーが必要です。",
  "settings.autoBackupsKeyClearedBackupsOff":
    "バックアップキーを消去しました。新しいキーを保存するまで自動バックアップはオフです。",
  "settings.autoBackupsKeyHelp":
    "既存の保存済みキーを維持するには、空のままにしてください。置き換えるには、空白以外の文字を {{count}} 文字以上含む新しい値を入力してください。",
  "settings.autoBackupsKeyRequired":
    "自動バックアップには、空白以外の文字を {{count}} 文字以上含む保存済みのバックアップキーが必要です。",
  "settings.autoBackupsKeyTooShort":
    "自動バックアップのキーには、空白以外の文字が {{count}} 文字以上必要です。",
  "settings.autoBackupsShowKey": "自動バックアップのキーを表示",
  "settings.autoBackupsHideKey": "自動バックアップのキーを隠す",
  "settings.autoBackupsSaved": "自動バックアップの設定を保存しました。",
  "settings.backupLocationTitle": "バックアップの保存先",
  "settings.backupLocationCustomPath": "バックアップフォルダー",
  "settings.backupLocationBrowse": "参照",
  "settings.backupLocationEffectivePath": "バックアップの保存先",
  "settings.backupLocationReset": "デフォルトを使用",
  "settings.backupLocationResetTitle":
    "デフォルトのバックアップフォルダーを使用しますか？",
  "settings.backupLocationResetConfirm":
    "新しいバックアップは {{path}} に保存されます。既存のバックアップはその場所に残り、元に戻すまで表示されません。",
  "settings.backupLocationPickerTitle": "バックアップフォルダーを選択",
  "settings.backupLocationSaved": "バックアップの保存先を保存しました。",
  "settings.backupsSavedTitle": "保存済みのバックアップ",
  "settings.backupsEmpty": "バックアップはまだ作成されていません。",
  "settings.backupsCreate": "バックアップを作成",
  "settings.backupsCreateTitle": "バックアップバンドルを作成",
  "settings.backupsCreateDescription":
    "このバックアップをパスワードで保護します。復元時にも同じパスワードが必要です。",
  "settings.backupsConfirmPassword": "パスワードの確認",
  "settings.backupsPasswordMismatch": "パスワードが一致しません",
  "settings.backupsQueued":
    "バックグラウンドでバックアップの作成を開始しました。",
  "settings.backupsDeletedCount": "{{count}} 件のバックアップを削除しました。",
  "settings.backupsDeleteFailedCount":
    "{{count}} 件のバックアップを削除できませんでした。",
  "settings.backupsCreating": "作成中",
  "settings.backupsReady": "準備完了",
  "settings.backupsInvalid": "無効",
  "settings.backupsFailed": "失敗",
  "settings.backupsEncrypted": "暗号化",
  "settings.backupsPlaintext": "平文",
  "settings.backupsManual": "手動",
  "settings.backupsAutomatic": "自動",
  "settings.backupsDownload": "ダウンロード",
  "settings.backupsDelete": "削除",
  "settings.backupsDeleteConfirm":
    "このバックアップバンドルをサーバーから削除しますか？ダウンロード済みのコピーには影響しません。",
  "settings.backupsDeleteSelected": "選択した項目を削除",
  "settings.backupsDeleteSelectedConfirm":
    "選択した {{count}} 件のバックアップバンドルをサーバーから削除しますか？ダウンロード済みのコピーには影響しません。",
  "settings.backupsSelect": "{{name}} を選択",
  "settings.backupsSelectAll": "すべてのバックアップを選択",
  "settings.unsavedBackupChangesTitle": "保存されていないバックアップの設定",
  "settings.unsavedBackupChangesConfirm":
    "バックアップの設定に保存されていない変更があります。保存せずに離れますか？",
  "settings.recycleBin": "ごみ箱",
  "settings.recycleBinEnabled": "ごみ箱を有効にする",
  "settings.recycleBinEnabledHelp":
    "削除または置き換えられたメディア ファイルは、完全に削除される前にごみ箱へ移動されます。",
  "settings.recycleBinEnabledReadonly":
    "ごみ箱の状態は、構成を管理できるユーザーが制御します。",
  "settings.recycleBinPath": "ごみ箱のフォルダー",
  "settings.recycleBinPathPlaceholder":
    "各ライブラリのルート内の .scryer-recycle",
  "settings.recycleBinPathHelp":
    "空のままにすると、各ライブラリのルート内の .scryer-recycle フォルダーを使用します。カスタムのフォルダーは、どのライブラリのルートにも含まれない絶対パスである必要があります。",
  "settings.recycleBinPathFilesystemWarning":
    "フォルダーはメディアと同じファイルシステム上に置いてください。別のファイルシステムでは、ごみ箱への移動時に各ファイルをコピーしてから元のファイルを削除するため、時間がかかり、ダウンロードクライアントと共有しているハードリンクが切れます。",
  "settings.recycleBinSection": "リサイクルされたメディア ファイルを管理する",
  "settings.recycleBinLibraryFilter": "ライブラリ",
  "settings.recycleBinEmpty": "ごみ箱が空です。",
  "settings.recycleBinNoManageableLibraries":
    "ごみ箱アイテムを管理できるライブラリがありません。",
  "settings.recycleBinRestore": "復元する",
  "settings.recycleBinDelete": "消去",
  "settings.recycleBinEmptyAll": "ごみ箱を空にする",
  "settings.recycleBinEmptyConfirm":
    "現在のごみ箱ビューにある {{count}} アイテムを完全に削除しますか?これを元に戻すことはできません。",
  "settings.recycleBinReason": "理由",
  "settings.recycleBinReasonUpgrade": "アップグレード",
  "settings.recycleBinReasonReplaced": "置き換え済み",
  "settings.recycleBinReasonDeleted": "削除済み",
  "settings.recycleBinReasonInvalid": "無効",
  "settings.recycleBinReasonLanguage": "言語",
  "settings.recycleBinReasonRuleBlocked": "ルールでブロック",
  "settings.recycleBinSize": "サイズ",
  "settings.recycleBinRecycled": "リサイクル日時",
  "settings.recycleBinScheduledDeletion": "削除予定日時",
  "settings.recycleBinFilterPlaceholder":
    "ファイル名またはタイトル名で絞り込む",
  "settings.recycleBinFilterAria":
    "ファイル名またはタイトル名でごみ箱のファイルを絞り込む",
  "settings.recycleBinSelectedCount": "{{count}} 件選択中",
  "settings.recycleBinRestoreSelected": "選択した項目を復元",
  "settings.recycleBinDeleteSelected": "選択した項目を削除",
  "settings.recycleBinClearSelection": "選択をクリア",
  "settings.recycleBinNoFilterMatches":
    "このフィルターに一致するごみ箱のファイルはありません。",
  "settings.recycleBinSelectAllFiltered":
    "絞り込んだごみ箱のファイルをすべて選択",
  "settings.recycleBinSelectTitle": "{{title}} を選択",
  "settings.recycleBinSelectFile": "{{name}} を選択",
  "settings.recycleBinUnassociatedFiles": "関連付けのないファイル",
  "settings.recycleBinHistory": "関連するタイトルの履歴",
  "settings.recycleBinHistoryFor": "{{name}} の関連する履歴を表示",
  "settings.recycleBinHistoryEmpty":
    "このインスタンスにはリンクされた履歴がありません。タイトルやイベントが存在しないか、ファイルと取得のリンクを保持する前の項目である可能性があります。",
  "settings.recycleBinHistoryTruncated":
    "この概要には、タイトルの最新 5,000 件の取得とファイルのイベントのうち、関連するイベントを最大 50 件表示しています。それより古い関連履歴は含まれない場合があります。",
  "settings.recycleBinFileCountOne": "{{count}} 個のファイル",
  "settings.recycleBinFileCountOther": "{{count}} 個のファイル",
  "settings.recycleBinBatchLimit":
    "一度に選択できるごみ箱のファイルは {{count}} 個までです。",
  "settings.recycleBinRestoreQueuedOne":
    "ごみ箱の {{count}} 個のファイルの復元をキューに追加しました。",
  "settings.recycleBinRestoreQueuedOther":
    "ごみ箱の {{count}} 個のファイルの復元をキューに追加しました。",
  "settings.recycleBinDeleteQueuedOne":
    "ごみ箱の {{count}} 個のファイルの削除をキューに追加しました。",
  "settings.recycleBinDeleteQueuedOther":
    "ごみ箱の {{count}} 個のファイルの削除をキューに追加しました。",
  "settings.recycleBinRestoreSelectedTitle": "ごみ箱のファイルを復元",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} 件の復元先がすでに使われています。両方のファイルを残すか、現在のファイルをごみ箱に移動してから復元するかを選択してください。",
  "settings.recycleBinRestoreOccupiedOther":
    "{{count}} 件の復元先がすでに使われています。両方のファイルを残すか、現在のファイルをごみ箱に移動してから復元するかを選択してください。",
  "settings.recycleBinRestoreDescriptionOne":
    "選択した {{count}} 個のファイルを元のパスに復元します。",
  "settings.recycleBinRestoreDescriptionOther":
    "選択した {{count}} 個のファイルを元のパスに復元します。",
  "settings.recycleBinRestoreBadFileOne":
    "1 個の項目は、タイトルで不良としてマークされたファイルです。",
  "settings.recycleBinRestoreBadFileOther":
    "{{count}} 個の項目は、タイトルで不良としてマークされたファイルです。",
  "settings.recycleBinRestoreClearBadFiles":
    "それでも復元してマークを解除します。これらのタイトルを管理する権限が必要です。",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "選択したごみ箱の {{count}} 個のファイルを完全に削除します。この操作は元に戻せません。",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "選択したごみ箱の {{count}} 個のファイルを完全に削除します。この操作は元に戻せません。",
  "settings.recycleBinKeepBothAndRestore": "両方を残して復元",
  "settings.recycleBinReplaceExistingAndRestore":
    "既存のファイルを置き換えて復元",
  "settings.recycleBinKeepBoth": "両方を残す",
  "settings.recycleBinKeepBothDescription":
    "競合するファイルに -restored の接尾辞を付けて復元します。",
  "settings.recycleBinReplaceExisting": "既存のファイルを置き換える",
  "settings.recycleBinReplaceExistingDescription":
    "現在の各ファイルをごみ箱に移動してから、選択したファイルをその場所に復元します。",
  "status.recycleBinSettingsSaved": "ごみ箱設定を保存しました。",
  "settings.recycleBinPathExistingItems":
    "フォルダーを変更すると、すでにごみ箱にある項目は新しいフォルダーへ移動されます。移動できなかった項目は以前のフォルダーに残り、保存後にここに表示されます。",
  "settings.recycleBinRetentionDays": "ごみ箱のファイルの保持期間（日）",
  "settings.recycleBinRetentionDaysHelp":
    "ごみ箱のファイルはこの日数が過ぎると完全に削除されます。",
  "settings.recycleBinRetentionDaysInvalid":
    "{{min}}～{{max}} の整数の日数を入力してください。",
  "settings.recycleBinFreeSpaceEnabled":
    "空き容量が少なくなったら最も古いファイルを削除する",
  "settings.recycleBinFreeSpaceHelp":
    "ごみ箱のディスクの空き容量がこの値を下回っている間、ごみ箱のファイルは古いものから順に、十分な空きが戻るまで完全に削除されます。アップグレードで置き換えられたファイルは、ライブラリに置き換え後のファイルが残っている場合にのみ削除されます。",
  "settings.recycleBinFreeSpaceThreshold": "確保する空き容量",
  "settings.recycleBinFreeSpaceUnit": "単位",
  "settings.recycleBinFreeSpaceUnitPercent": "ディスクの %",
  "settings.recycleBinFreeSpaceUnitGigabytes": "GB",
  "settings.recycleBinFreeSpaceThresholdInvalid":
    "1 から {{max}} までの整数を入力してください。",
  "settings.recycleBinEffectivePaths": "削除したファイルの現在の移動先:",
  "settings.recycleBinNoEffectivePaths":
    "ライブラリのルートはまだ設定されていません。",
  "settings.recycleBinValidationError":
    "これを修正するまで自動クリーンアップは一時停止しています: {{error}}",
  "settings.recycleBinRelocatedOne":
    "ごみ箱の項目 {{count}} 件を新しいフォルダーへ移動しました。",
  "settings.recycleBinRelocatedOther":
    "ごみ箱の項目 {{count}} 件を新しいフォルダーへ移動しました。",
  "settings.recycleBinRelocationFailedOne":
    "ごみ箱の項目 {{count}} 件を移動できませんでした:",
  "settings.recycleBinRelocationFailedOther":
    "ごみ箱の項目 {{count}} 件を移動できませんでした:",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "ごみ箱設定を保存しましたが、一部の項目を移動できませんでした。",
  "appUpgrade.title": "アプリケーションのアップグレード",
  "appUpgrade.subtitle": "バージョンとアップグレードの管理",
  "appUpgrade.upgradeNow": "今すぐアップグレード",
  "appUpgrade.confirmTitle": "アプリケーションをアップグレードしますか？",
  "appUpgrade.confirmDescription": "{{version}} にアップグレードしますか？",
  "appUpgrade.confirmAction": "アップグレードを開始",
  "appUpgrade.restartNotice": "このアップグレード中に Scryer が再起動します。",
  "appUpgrade.uacNotice": "Windows にローカルの昇格確認が表示されます。",
  "appUpgrade.startFailed": "アップグレードを開始できませんでした。",
  "appUpgrade.targetChanged":
    "利用可能な更新が変更されました。内容を確認してからもう一度お試しください。",
  "appUpgrade.loading": "アップグレードの状態を読み込んでいます…",
  "appUpgrade.currentVersion": "現在のバージョン",
  "appUpgrade.availableVersion": "利用可能なバージョン",
  "appUpgrade.noUpdate": "利用可能なアップグレードはありません",
  "appUpgrade.installationKind": "インストール形式",
  "appUpgrade.managementOwner": "アップグレード管理者",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "運用者",
  "appUpgrade.eligibility": "アップグレードの可否",
  "appUpgrade.eligibility.eligible":
    "このインストールはアプリ内でアップグレードできます。",
  "appUpgrade.eligibility.managed_by_docker":
    "このインストールは Docker により管理されています。",
  "appUpgrade.eligibility.managed_by_homebrew":
    "このインストールは Homebrew により管理されています。",
  "appUpgrade.eligibility.managed_by_winget":
    "このインストールは winget により管理されています。",
  "appUpgrade.eligibility.windows_supervised":
    "この Windows インストールは外部で管理されています。",
  "appUpgrade.eligibility.disabled_by_operator":
    "アプリ内アップグレードは運用者により無効化されています。",
  "appUpgrade.eligibility.unsupported_layout":
    "このインストール構成はサポートされていません。",
  "appUpgrade.eligibility.install_dir_not_writable":
    "インストール先ディレクトリに書き込めません。",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS が Scryer を一時コピーから実行しています。Scryer をアプリケーションフォルダに移動してから開いてください。",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer は読み取り専用ボリュームから実行されています。Scryer をアプリケーションフォルダにドラッグしてから開いてください。",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "このアプリは Scryer アプリから起動されていないため、アップグレード後に再起動できません。",
  "appUpgrade.eligibility.unknown": "アップグレードの可否を取得できません。",
  "appUpgrade.rebootRequired":
    "このアップグレードを完了するには Windows を再起動してください。",
  "appUpgrade.activeRun": "アップグレード中",
  "appUpgrade.latestRun": "最後のアップグレード",
  "appUpgrade.runStatusLabel": "状態: {{status}}",
  "appUpgrade.runStatus.queued": "待機中",
  "appUpgrade.runStatus.discovering": "準備中",
  "appUpgrade.runStatus.running": "実行中",
  "appUpgrade.runStatus.completed": "完了",
  "appUpgrade.runStatus.warning": "警告付きで完了",
  "appUpgrade.runStatus.failed": "失敗",
  "appUpgrade.phase.checking": "確認中",
  "appUpgrade.phase.downloading": "ダウンロード中",
  "appUpgrade.phase.verifying": "検証中",
  "appUpgrade.phase.staging": "準備中",
  "appUpgrade.phase.applying": "適用中",
  "appUpgrade.phase.awaiting_elevation": "昇格を待機中",
  "appUpgrade.phase.restarting": "再起動中",
  "appUpgrade.phase.reboot_required": "再起動が必要",
  "appUpgrade.phase.unknown": "処理中",
  "appUpgrade.downloadProgress":
    "{{total}} 中 {{downloaded}} をダウンロード済み",
  "appUpgrade.downloadedBytes": "{{downloaded}} をダウンロード済み",
  "appUpgrade.operatorGuidance": "運用者が管理するアップグレード",
  "appUpgrade.guidance.winget":
    "管理者権限のターミナルでこのコマンドを実行してください。",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker":
    "新しいイメージを取得し、デプロイ設定でコンテナを再作成してください。",
  "appUpgrade.guidance.homebrew":
    "ターミナルでこのコマンドを実行してください。",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled":
    "アプリ内アップグレードは環境変数で無効化されています。",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other":
    "このインストールの運用者が提供するアップグレード方法を使用してください。",
  "appUpgrade.installationKind.portable": "ポータブル",
  "appUpgrade.installationKind.directMsi": "直接 MSI",
  "appUpgrade.installationKind.macosAppBundle": "macOS アプリ",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows 管理下",
  "appUpgrade.installationKind.disabled": "無効",
  "appUpgrade.installationKind.unsupported": "非対応",
  "appUpgrade.success": "{{version}} にアップグレードしました",
  "appUpgrade.failed": "アップグレードに失敗しました。",
  "settings.lifecycleRules": "ライフサイクルルール",
  "nav.rules": "ルール",
  "settings.rulesScoring": "スコアリングルール",
  "settings.lifecycleNavRules": "ルール",
  "settings.lifecycleNavTry": "ルールを試す",
  "settings.lifecycleNavHistory": "履歴",
  "settings.lifecycleRuleAction": "アクション",
  "settings.lifecycleActionSequence": "アクションシーケンス",
  "settings.lifecycleSequenceObserveOnly": "ドライランのみ",
  "settings.lifecycleSequenceHistoryWaiting": "前のステップを待機中",
  "settings.lifecycleSequenceHistorySearchRequested": "検索を要求済み",
  "settings.lifecycleSequenceHistorySearchAccepted": "受理済み",
  "settings.lifecycleSequenceHistoryJob": "ジョブ {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "モニタリング解除",
  "settings.lifecycleSequenceStepDeleteFiles": "ファイルを削除",
  "settings.lifecycleSequenceStepChangeQualityProfile":
    "品質プロファイルを変更",
  "settings.lifecycleSequenceStepSearch": "検索",
  "settings.lifecycleSequenceStepAddTags": "タグを追加",
  "settings.lifecycleSequenceStepRemoveTags": "タグを削除",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles":
    "タイトルとファイルを削除",
  "settings.lifecycleRuleView": "表示",
  "settings.lifecycleRuleViewTitle": "組み込みルールを表示",
  "settings.lifecycleRuleSystemOwnedNote":
    "このルールは Scryer に付属しており、編集できません。状態はルール一覧で変更します。",
  "settings.lifecycleSwitchEnabled": "ライフサイクル",
  "settings.lifecycleSwitchEnabledHelp":
    "このインスタンスでルールを評価し、その候補を表示します。",
  "settings.lifecycleSwitchActionsPaused": "すべてのアクションを一時停止",
  "settings.lifecycleSwitchActionsPausedHelp":
    "一時停止中も有効なルールは候補を記録し続けますが、モニタリング解除、変更、削除は一切行われません。",
  "settings.lifecycleSwitchesLocked":
    "ライフサイクルのスイッチを読み取るには、システム設定の権限が必要です。ライフサイクルルールがオンかどうか、アクションが一時停止中かどうかは管理者に確認してください。",
  "settings.lifecycleSwitchesUpdated": "ライフサイクルの設定を更新しました。",
  "settings.lifecycleUnpauseConfirmTitle":
    "ライフサイクルのアクションを再開しますか？",
  "settings.lifecycleUnpauseConfirmBody":
    "有効なルールは、猶予期間が過ぎるごとに候補を処理します。ファイルを削除するルールも含まれます。",
  "settings.lifecycleUnpauseConfirmAction": "アクションを再開",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "このインスタンスではライフサイクルルールがオンになっていないため、候補は表示されません。",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "すべてのルールが無効のため、何も評価されていません。まずルールをドライランに設定してください。",
  "settings.lifecycleArmDestructiveIntro":
    "{{name}} はファイルを削除します。有効にすると、アクションが一時停止されていない限り、猶予期間が過ぎるごとに下の候補を処理します。",
  "settings.lifecycleArmDestructiveTitle":
    "ファイルを削除するルールを有効にしますか？",
  "settings.lifecycleRuleGraceDays": "猶予日数",
  "settings.lifecycleRuleGraceDaysHelp":
    "ルールが最初に一致してからアクションが実行されるまでの日数です（現在アクションは実行されません）。",
  "settings.lifecycleRuleScheduleHelp":
    "各ルールは独自のスケジュールで実行されます。実行ではルールを評価し、猶予期間が終わった候補に適用します。スケジュールを変更してもルールの状態は維持されます。毎日、毎週、cron の時刻はサーバーのローカル時刻です。",
  "settings.lifecycleRuleScheduleManualHelp":
    "このルールが自動で実行されることはありません。「実行と履歴」から開始してください。",
  "settings.lifecycleRuleLibraries": "ライブラリの適用範囲",
  "settings.lifecycleRuleLibrariesHelp":
    "すべてのライブラリのチェックを外すと、ルールはコレクション全体に適用されます。",
  "settings.lifecycleRuleLibrariesAll": "すべてのライブラリ",
  "settings.lifecycleRuleCreate": "ライフサイクルルールを作成",
  "settings.lifecycleRuleUpdate": "ライフサイクルルールを更新",
  "settings.lifecycleRuleCopy": "新しいルールとしてコピー",
  "settings.lifecycleRuleCreateNew": "新しいライフサイクルルールを作成",
  "settings.lifecycleRuleValidationRequired":
    "名前、マッチャーのソース、アクションは必須です。",
  "settings.lifecycleRuleConfirmDiscardTitle":
    "保存していない変更を破棄しますか？",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "ライフサイクルルールエディターに未保存の変更があり、失われます。",
  "settings.lifecycleRuleDeleting":
    "ライフサイクルルール {{name}} を削除しますか？",
  "settings.noLifecycleRulesFound": "ライフサイクルルールはまだありません。",
  "settings.lifecycleActionDoNothing": "何もしない",
  "settings.lifecycleActionUnmonitorScopeKeepFiles":
    "対象のモニタリングを解除し、ファイルは保持",
  "settings.lifecycleActionDeleteTitleAndFiles": "タイトルとそのファイルを削除",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "タイトルのモニタリングを解除し、すべてのファイルを削除",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "シリーズのモニタリングを解除し、既存のファイルを削除",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "対象のモニタリングを解除し、そのファイルを削除",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "シーズンのモニタリングを解除してファイルを削除し、シリーズが空になれば削除",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "シーズンのモニタリングを解除し、シリーズが空になればシリーズも解除",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "品質プロファイルを変更し、変更された場合は検索",
  "settings.lifecyclePreviewTitle": "プレビュー",
  "settings.lifecyclePreviewSubtitle":
    "実際のタイトルに対してマッチャーを実行します。プレビューは読み取り専用で、一致する対象を報告するだけで何も変更しません。",
  "settings.lifecyclePreviewLibrary": "ライブラリ",
  "settings.lifecyclePreviewLibraryPlaceholder": "ライブラリを選択",
  "settings.lifecyclePreviewLimit": "タイトル数",
  "settings.lifecyclePreviewLimitHelp":
    "1 回の実行につき最大 {{max}} 件のタイトルです。",
  "settings.lifecyclePreviewRun": "プレビューを実行",
  "settings.lifecyclePreviewRunning": "プレビューを実行中...",
  "settings.lifecyclePreviewNoTitles": "評価されたタイトルはありません。",
  "settings.lifecyclePreviewColOutcome": "結果",
  "settings.lifecyclePreviewColReasons": "理由コード",
  "settings.lifecyclePreviewOutcomeMatch": "一致",
  "settings.lifecyclePreviewOutcomeNoMatch": "不一致",
  "settings.lifecyclePreviewOutcomeUnknown": "不明",
  "settings.lifecyclePreviewOutcomeError": "エラー",
  "settings.lifecyclePreviewMeta": "評価日時 {{time}} · マッチャー {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "ルール",
  "settings.lifecyclePreviewRuleSelectPlaceholder": "保存済みルールを選択",
  "settings.lifecycleRuleUpdated": "ライフサイクルルールを更新しました。",
  "settings.lifecycleRuleCreated":
    "ライフサイクルルールを作成し、無効の状態で保存しました。",
  "settings.lifecycleRuleDeleted":
    "ライフサイクルルール {{name}} を削除しました。",
  "settings.lifecycleRuleState": "状態",
  "settings.lifecycleRuleStateHelp":
    "無効なルールは評価されません。ドライランでは候補を記録するだけで、処理は行いません。有効なルールは、各候補の猶予期間が過ぎると処理を行います。",
  "settings.lifecycleRuleStateUpdated": "{{name}} を更新しました。",
  "settings.lifecycleRuleStateDisabled": "無効",
  "settings.lifecycleRuleStateDisabledHelp": "評価しません。",
  "settings.lifecycleRuleStateDryRun": "ドライラン",
  "settings.lifecycleRuleStateDryRunHelp": "候補を記録し、処理は行いません。",
  "settings.lifecycleRuleStateEnabled": "有効",
  "settings.lifecycleRuleStateEnabledHelp":
    "猶予期間が過ぎた候補を処理します。",
  "settings.lifecycleRuleEditedSinceEnabled":
    "有効にした後に編集されています。候補を確認して、もう一度有効にしてください。",
  "settings.lifecycleRuleSystemOwned": "組み込み",
  "settings.lifecycleArmDestructiveLoading":
    "このルールが保持している候補を数えています…",
  "settings.lifecycleArmDestructiveCount":
    "{{count}} 件の候補が対象になり得ます。",
  "settings.lifecycleArmDestructiveNoCandidates":
    "現在、このルールには対象になり得る候補がありません。",
  "settings.lifecycleArmDestructiveCountChanged":
    "読んでいる間に件数が変わりました。現在このルールは {{count}} 件を保持しています。数を確認して、もう一度承認してください。",
  "settings.lifecycleArmDestructiveAcknowledge":
    "このルールが {{count}} 件のタイトルのファイルを削除し得ることを理解しました。",
  "settings.lifecycleArmDestructiveConfirm": "有効にする",
  "settings.lifecycleCandidatesTitle": "まもなく削除",
  "settings.lifecycleCandidatesSubtitle":
    "ルールに一致したタイトルです。期限の近い順に表示します。ここにある項目はまだ処理されていません。",
  "settings.lifecycleCandidatesFilterRule": "ルール",
  "settings.lifecycleCandidatesFilterState": "状態",
  "settings.lifecycleCandidatesFilterLibrary": "ライブラリ",
  "settings.lifecycleCandidatesAllRules": "すべてのルール",
  "settings.lifecycleCandidatesAllStates": "すべての状態",
  "settings.lifecycleCandidatesAllLibraries": "すべてのライブラリ",
  "settings.lifecycleCandidatesColRule": "ルール",
  "settings.lifecycleCandidatesColState": "状態",
  "settings.lifecycleCandidatesColFirstMatched": "初回一致",
  "settings.lifecycleCandidatesColDue": "期限",
  "settings.lifecycleCandidatesHeldSince": "{{time}} から保留中",
  "settings.lifecycleCandidatesEmpty":
    "このフィルターに一致する候補はありません。",
  "settings.lifecycleCandidateExclude": "このタイトルを除外",
  "settings.lifecycleCandidateStateObserving": "観察中",
  "settings.lifecycleCandidateStatePendingAction": "アクション待ち",
  "settings.lifecycleCandidateStateDue": "期限到来",
  "settings.lifecycleCandidateStateExecuting": "実行中",
  "settings.lifecycleCandidateStateSucceeded": "成功",
  "settings.lifecycleCandidateStateFailed": "失敗",
  "settings.lifecycleCandidateStateCanceled": "取り消し",
  "settings.lifecycleCandidateStateExcluded": "除外",
  "settings.lifecycleCandidateStateBlocked": "ブロック",
  "settings.lifecycleCountdownDueNow": "期限到来",
  "settings.lifecycleCountdownInMinutes": "あと {{count}} 分",
  "settings.lifecycleCountdownInHours": "あと {{count}} 時間",
  "settings.lifecycleCountdownInDays": "あと {{count}} 日",
  "settings.lifecycleCountdownOverdueMinutes": "{{count}} 分超過",
  "settings.lifecycleCountdownOverdueHours": "{{count}} 時間超過",
  "settings.lifecycleCountdownOverdueDays": "{{count}} 日超過",
  "settings.lifecycleRunScope": "対象範囲",
  "settings.lifecycleRunScopeAll": "すべてのルール",
  "settings.lifecycleRunEvaluationNow": "今すぐ評価",
  "settings.lifecycleRunEvaluationRunning": "評価中…",
  "settings.lifecycleRunActionsNow": "今すぐアクションを実行",
  "settings.lifecycleRunActionsRunning": "アクション実行中…",
  "settings.lifecycleRunActionsNeedsRule":
    "今すぐ処理するには、上でルールを 1 つ選択してください。",
  "settings.lifecycleRunActionsHeldHelp":
    "今すぐ処理すると、スケジュールされた実行と同様にまずルールを評価するため、保留中のタイトルも再度確認されます。評価で追加されたタイトルのうち、すでに期限が来ているもの（猶予期間のないルールなど）は、削除も含めて同じ実行で処理されます。",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "処理するルールを選択してください。ルールは自身についてのみ処理するため、今すぐ処理するには 1 つのルールが必要です。",
  "settings.lifecycleRunStarted": "実行を開始しました。",
  "settings.lifecycleRunNotStarted": "何も開始されませんでした: {{message}}",
  "settings.lifecycleEvaluationRunsTitle": "評価の実行",
  "settings.lifecycleEvaluationRunsEmpty": "評価の実行記録はまだありません。",
  "settings.lifecycleActionRunsTitle": "アクションの実行",
  "settings.lifecycleActionRunsEmpty": "アクションの実行記録はまだありません。",
  "settings.lifecycleRunColStarted": "開始",
  "settings.lifecycleRunColStatus": "状態",
  "settings.lifecycleRunColCounts": "件数",
  "settings.lifecycleRunColDuration": "所要時間",
  "settings.lifecycleRunCounts":
    "評価 {{evaluated}} · 一致 {{matched}} · 不一致 {{noMatch}} · 不明 {{unknown}} · エラー {{errors}}",
  "settings.lifecycleRunDuration": "{{seconds}} 秒",
  "settings.lifecycleRunRevision": "リビジョン {{revision}}",
  "settings.lifecycleRunStatusRunning": "実行中",
  "settings.lifecycleRunStatusSucceeded": "成功",
  "settings.lifecycleRunStatusFailed": "失敗",
  "settings.lifecycleRunStatusHeld": "保留",
  "settings.lifecycleRunStatusAlreadySatisfied": "すでに条件を満たしています",
  "settings.lifecycleRunStatusSkipped": "スキップ",
  "settings.lifecycleActionRunColAttempt": "試行回数",
  "settings.lifecycleExclusionsTitle": "除外",
  "settings.lifecycleExclusionsSubtitle":
    "ライフサイクルルールが決して手を触れてはならないタイトルです。全体除外はすべてのルールに適用されます。",
  "settings.lifecycleExclusionsEmpty": "除外はありません。",
  "settings.lifecycleExclusionColScope": "対象範囲",
  "settings.lifecycleExclusionColReason": "理由",
  "settings.lifecycleExclusionColCreated": "追加日時",
  "settings.lifecycleExclusionScopeGlobal": "すべてのルール",
  "settings.lifecycleExclusionRemove": "除外を解除",
  "settings.lifecycleExclusionRemoved": "{{title}} の除外を解除しました。",
  "settings.lifecycleExclusionRemoving": "{{title}} の除外を解除しますか？",
  "settings.lifecycleExcludeTitle": "ライフサイクルルールから除外",
  "settings.lifecycleExcludeBody":
    "{{title}} は次回の評価から除外され、その候補は除外状態になります。",
  "settings.lifecycleExcludeScope": "対象範囲",
  "settings.lifecycleExcludeScopeGlobal": "すべてのルール",
  "settings.lifecycleExcludeReason": "理由",
  "settings.lifecycleExcludeReasonPlaceholder":
    "このタイトルを除外する理由（任意）",
  "settings.lifecycleExcludeConfirm": "除外する",
  "settings.lifecycleExcluded":
    "{{title}} をライフサイクルルールから除外しました。",
  "settings.refLifecycleTitle": "ライフサイクルの入力リファレンス",
  "settings.refLifecycleIntro":
    "すべてのライフサイクルルールは、対象ごとに 1 つの input オブジェクトを受け取ります。input.subject は評価対象を、input.library はその場所を示し、input.facts にはファクトのスナップショットが含まれ、評価の付帯情報は input 自体にあります。ファクトは単純な値で、報告することがない場合はキー自体が存在しません。そのため、状態の確認ではなく input.facts.monitored のように記述してください。Scryer がその対象について観測できなかったファクトをルールが読み取る場合、Scryer がその対象を保留にします。そのための確認を自分で書く必要はありません。",
  "settings.refLifecycleOutputTitle": "ルールの出力",
  "settings.refLifecycleOutputIntro":
    "ルールは actions を定義して何をするかを示し、任意で unknown と reasons も指定します。少なくとも 1 つのアクションが成り立つ場合に、対象が一致します。この形式に正確に従っていない判定は、変換されずに拒否されます。",
  "settings.refLifecycleOutputUnknown":
    "unknown — ブール値。ルール自体が判断に十分な情報を得られない場合に設定します。unknown は常に一致より優先されます。Scryer が観測できなかったファクトはすでに処理されているため、これは独自の判断のためだけに使います。",
  "settings.refLifecycleOutputReasons":
    "reasons — 判定を説明する短いマシンコードのリストまたはセット（最大 32 個、各 120 文字以内）。候補とともに保存され、プレビューに表示されます。",
  "settings.refLifecycleOutputNoPackage":
    "package や import の行は書かないでください。Scryer はルールの保存時に両方を追加し、エディターでは取り除いて表示します。",
  "settings.refLifecycleSectionInput": "— 評価の付帯情報",
  "settings.refLifecycleInputSchemaVersion":
    "このルールが前提とするライフサイクル入力ドキュメントのバージョン",
  "settings.refLifecycleInputEvaluationTime":
    "実行ごとに 1 回記録される RFC3339 の時刻で、すべての対象が同じ時刻と比較されます。日付の計算にはこれを使ってください。time.now_ns() もありますが、再試行時に同じ対象の判定が変わってしまいます。",
  "settings.refLifecycleSectionSubject":
    "— 評価中のタイトル、シーズン、エピソード",
  "settings.lifecycleFileSummary": "{{count}} 個のファイル · {{size}}",
  "settings.lifecycleTestTitle": "テストするタイトルを選択",
  "settings.lifecyclePreviewExcluded": "アクションから除外",
  "settings.lifecyclePreviewEstimatedDue": "今一致した場合: {{time}}",
  "settings.lifecyclePreviewDue": "猶予の期限: {{time}}",
  "settings.lifecyclePreviewSubject": "テスト対象",
  "settings.lifecyclePreviewSample": "ライブラリのサンプル",
  "settings.lifecycleRuleTemplate": "テンプレート",
  "settings.lifecycleRuleTemplatePlaceholder": "テンプレートから開始",
  "settings.lifecycleFileDeleted": "削除済み",
  "settings.lifecycleFilePending": "保留中",
  "settings.lifecycleFileColPath": "ファイル",
  "settings.lifecycleFileResults": "ファイルの結果",
  "settings.lifecycleFileProgress":
    "削除済み {{completed}} · 残り {{remaining}}",
  "settings.refLifecycleSubjectId":
    "選択した範囲の Scryer のタイトル、コレクション、またはエピソードの ID",
  "settings.refLifecycleCollectionId":
    "シーズンとエピソードの対象が属するシーズンコレクションの ID（判明している場合）",
  "settings.refLifecycleSubjectKind":
    "評価の粒度: title、season、episode のいずれか",
  "settings.refLifecycleSubjectTitleId": "対象が属するタイトルの Scryer 識別子",
  "settings.refLifecycleSubjectSeasonNumber":
    "シーズンとエピソードの対象のシーズン番号（判明している場合）",
  "settings.refLifecycleSubjectEpisodeId":
    "エピソードの識別子。エピソードの対象にのみ存在します",
  "settings.refLifecycleSubjectFacet":
    "タイトルのメディアタイプ（movie、series、anime）",
  "settings.refLifecycleSubjectName": "タイトル、シーズン、エピソードの表示名",
  "settings.refLifecycleSubjectYear": "タイトルの公開年（判明している場合）",
  "settings.refLifecycleSectionLibrary": "— 対象が属するライブラリ",
  "settings.refLifecycleLibraryId": "対象を保持しているライブラリの識別子",
  "settings.refLifecycleLibraryName": "そのライブラリの表示名",
  "settings.refLifecycleSectionQualityProfile":
    "— この評価の対象となる品質プロファイル",
  "settings.refLifecycleQualityProfileId":
    "品質プロファイルの ID（判明している場合）",
  "settings.refLifecycleQualityProfileName":
    "品質プロファイルの名前（判明している場合）",
  "settings.refLifecycleQualityProfileMain":
    "タイトルのメイン品質プロファイルかどうか",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" はすべてのファイルを対象にタイトル全体のアクションを決定し、"quality_profile" はこのプロファイルのファイルだけを対象にファイル、検索、品質プロファイル、字幕のアクションを決定します',
  "settings.refLifecycleSectionSeason": "シーズン（シーズンのヘッドのみ）",
  "settings.refLifecycleSeasonId": "判定中のシーズンの ID。",
  "settings.refLifecycleSeasonFacts":
    "シーズン自体のファクトで、delete_season_files などのシーズンのヘッドが読み取ります。",
  "settings.refLifecycleSeasonObservations": "シーズンのファクトの観測情報。",
  "settings.refLifecycleSectionEpisode": "エピソード（エピソードのヘッドのみ）",
  "settings.refLifecycleEpisodeId": "判定中のエピソードの ID。",
  "settings.refLifecycleEpisodeNumber":
    "シーズン内のエピソード番号（判明している場合）。",
  "settings.refLifecycleEpisodeFacts":
    "エピソード自体のファクトで、delete_episode_files などのエピソードのヘッドが読み取ります。",
  "settings.refLifecycleEpisodeObservations":
    "エピソードのファクトの観測情報。",
  "settings.refLifecycleFactsStorageRoots":
    "対象のファイルがある設定済みの各ルートの項目と、そのルートの空き容量。いずれかのルートを読み取れない場合は不明です。",
  "settings.refLifecycleSectionStorageRoots": "ストレージのルート",
  "settings.refLifecycleStorageRootId": "設定済みルートの ID。",
  "settings.refLifecycleStorageRootPath": "設定済みのルートのパス。",
  "settings.refLifecycleStorageRootAvailableBytes":
    "ルートのボリュームの空き容量（バイト）。",
  "settings.refLifecycleStorageRootTotalBytes":
    "ルートのボリュームの総容量（バイト）。",
  "settings.refLifecycleStorageRootAvailablePercent":
    "ルートのボリュームの空き容量（総容量に対する割合）。",
  "settings.refLifecycleFactsStorageRootsValue":
    "対象のファイルがあるルート（判明している場合）。",
  "settings.refLifecycleSectionFacts":
    "— ファクトのスナップショット。各ファクトは単純な値で、ファクトがないか観測できなかった場合はキーが存在しません",
  "settings.refLifecycleFactsMonitored": "対象がモニタリング中かどうか",
  "settings.refLifecycleFactsTags":
    "所属するタイトルから継承したユーザー定義のタグ（小文字）。管理者が設定で管理するタグ登録簿から取得し、予約済みの scryer: 設定項目は除外されます",
  "settings.refLifecycleFactsQualityProfileId":
    "所属するタイトルから継承した品質プロファイル",
  "settings.refLifecycleFactsAddedAt": "対象がライブラリに追加された日時",
  "settings.refLifecycleFactsAddedByUserId":
    "対象を追加したユーザー。スキャンやディスカバリーで作成された場合は存在しません",
  "settings.refLifecycleFactsAddedByUsername": "対象を追加したユーザーの名前",
  "settings.refLifecycleFactsRequested":
    "メディアのリクエストによって対象が作成されたかどうか",
  "settings.refLifecycleFactsRequestedByUserIds":
    "対象をリクエストしたユーザー: 送信者と追加のリクエスト者",
  "settings.refLifecycleFactsRequestedByUsernames":
    "それらのリクエスト者の名前",
  "settings.refLifecycleFactsRequestedAt":
    "タイトルが最初にリクエストされた日時",
  "settings.refLifecycleFactsFirstImportedAt":
    "対象のファイルが最初にインポートされた日時",
  "settings.refLifecycleFactsLastUpgradedAt":
    "対象が最後にアップグレードされた日時。まだ収集されていないため、常に不明です。",
  "settings.refLifecycleFactsHasFile":
    "対象のファイルがディスク上に少なくとも 1 つあるかどうか",
  "settings.refLifecycleFactsFileCount": "対象のディスク上のファイル数",
  "settings.refLifecycleFactsTotalFileSizeBytes":
    "対象のファイルのディスク上の合計サイズ",
  "settings.refLifecycleFactsFiles":
    "対象のファイルと、ファイルごとのメディアの詳細",
  "settings.refLifecycleFactsEpisodeCount": "対象に含まれるエピソードの数",
  "settings.refLifecycleFactsEpisodeFileCount":
    "それらのエピソードのうち、ファイルがあるものの数",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "それらのエピソードのうち、モニタリング中のものの数",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "それらのエピソードのうち、フィラーまたは総集編のポリシーでスキップされたためにモニタリング対象外になっているものの数",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "番組内での放送日によるエピソードの順位",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "対象となるダウンロード済みの最新エピソードによるシーズンの順位",
  "settings.refLifecycleFactsActiveDownloads":
    "対象にダウンロード中のものがあるかどうか。まだ収集されていないため、常に不明です。",
  "settings.refLifecycleFactsWatchedByUserIds":
    "対象を視聴したユーザー。シーズンや番組全体の場合は、ファイルがないエピソードも含め、放送済みのすべてのエピソードを視聴したユーザーのみです。未放送のエピソードは除外され、放送日が確定していない場合や信号が不完全な場合は不明になります。放送済みのエピソードがないシーズンや番組は、視聴完了になりません。",
  "settings.refLifecycleFactsLastWatchedAt": "対象が最後に誰かに再生された日時",
  "settings.refLifecycleFactsWatchedByUsernames":
    "対象を視聴したユーザーの名前",
  "settings.refLifecycleFactsWatchedByUsers":
    "対象を視聴した各ユーザーと、その最新の再生と再生回数",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "対象のリクエスト者の少なくとも 1 人が再生したかどうか",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "対象のリクエスト者の全員が再生したかどうか",
  "settings.refLifecycleFactsRequestLeaseState":
    "対象のリクエストのリースの集約状態: none、dormant、active、expired のいずれか",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "対象に対する最後の有効なリースが切れる日時",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "まだ対象を保持しているリクエストのリースの数",
  "move.dialogTitle": "タイトルを移動",
  "move.destinationLibrary": "移動先ライブラリ",
  "move.destinationRoot": "移動先ルート",
  "move.destinationRootPlaceholder": "ルートを選択",
  "move.actionHeading": "移動先…",
  "move.actionDescription":
    "このタイトルのファイルを別のルートフォルダ、または別のライブラリへ移動します。",
  "move.actionButton": "移動…",
  "move.kindRootHeading": "別のルートへ移動",
  "move.kindLibraryHeading": "別のライブラリへ移動",
  "move.noOtherRoots":
    "このライブラリには移動先となる別のルートフォルダがありません。ライブラリにルートを追加するか、別のライブラリへ移動してください。",
  "move.noOtherLibraries":
    "このタイトルを受け入れられる、管理できる別のライブラリがありません。",
  "move.back": "戻る",
  "move.next": "次へ",
  "move.destinationNoSelection": "タイトルが選択されていません。",
  "move.destinationMixedSourceLibraries":
    "選択が複数のライブラリにまたがっています。ライブラリごとに移動してください。",
  "move.destinationCrossLibraryNotice":
    "これらのタイトルは現在のライブラリを離れ、{{library}} に所属します。",
  "move.transferIntoLibrary": "{{library}} へ移管されます。",
  "move.sameNameWarning":
    "{{library}} には「{{title}}」という名前のタイトルがすでにあります。Scryer が名前で統合することはないため、この移管後は同じ名前のタイトルが 2 つ残ります。",
  "move.ambiguousDestinationHelp":
    "移動先ライブラリの複数のタイトルがこのタイトルと同じ識別情報を持っており、Scryer が推測して選ぶことはありません。先に移動先ライブラリで識別情報を整理してから、このタイトルを再度移動してください。",
  "move.ambiguousCandidateShared": "{{identities}} を共有",
  "move.mergeStatement":
    "「{{title}}」に統合されます。2 つが 1 つのタイトルになり、このタイトルの識別情報は吸収され、「{{title}}」の設定が優先されます。",
  "move.mergeSummaryHeading": "この統合で行われること",
  "move.mergeNoDetails": "この統合で引き継がれるものは他にありません。",
  "move.mergeBlockedHeading":
    "この統合は実行できません: 次のレコードを引き継げません。",
  "move.mergeCarried":
    "{{files}} 件のメディアファイルと {{history}} 件の履歴が一緒に移ります。",
  "move.mergeDropped":
    "統合されるタイトルの他の {{count}} 件のレコードは引き継がれず、タイトルとともに失われます。",
  "move.mergeRoleChangesHeading":
    "{{demotions}} 個のファイルは追加コピーになります",
  "move.mergeRoleChangesHeadingPlain": "ファイルの役割",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "「{{title}}」にはこれらのエピソードのプライマリファイルが既にあります。移動してくるファイルは追加コピーとして保持され、既存のものは置き換えられません。",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "「{{title}}」にはプライマリファイルが既にあります。移動してくるファイルは追加コピーとして保持され、既存のものは置き換えられません。",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "この移動に含まれる別のファイルが既にこれらのエピソードのプライマリなので、これらは追加コピーとして保持されます。",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "この移動に含まれる別のファイルが既にプライマリなので、このファイルは追加コピーとして保持されます。",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "これらのファイルはここでは 2 つのエピソードに登録されていますが、移動先では 1 つのエピソードです。移動先では各ファイルが 1 回だけ登録されます。",
  "move.mergeRoleUnnamedFile": "ファイル {{id}}",
  "move.catalogOnlyFastPath":
    "これらのタイトルにはディスク上のファイルがないため、カタログのみの再割り当てです。何も移動せず、モードの選択も不要です。",
  "move.selectDestinationPrompt":
    "計画を見るには移動先ルートを選択してください。",
  "move.previewLoading": "計画を作成中…",
  "move.gatheringInfo": "情報を収集しています…",
  "move.methodManaged": "Scryer がファイルを移動",
  "move.methodManual": "自分でファイルを移動",
  "move.manualLoading": "フォルダーの手順を読み込んでいます…",
  "move.manualInstructions":
    "ファイルを移動してから戻り、「次へ」をクリックしてください。",
  "move.changeDestination": "移動先を変更",
  "move.manualMappingChanged":
    "カタログの場所が変わりました。もう一度「次へ」をクリックする前に、更新されたフォルダーを確認してください。",
  "move.facetConversion":
    "この移動により、メディアの種類が{{from}}から{{to}}に変わります。ファイル名は変わりません。",
  "move.facetConversionSampled":
    "一部のタイトルだけを確認したため、ほかの設定にも影響する場合があります。",
  "move.facetSettingsChange": "移動後に動作が変わる設定:",
  "move.facetSettingsUnused": "保持されますが使用されなくなる設定:",
  "move.facetSettingsRemoved": "削除される値:",
  "move.facetSettingMalScore": "MyAnimeList スコア",
  "move.facetSettingAnimeType": "アニメの種類",
  "move.facetSettingAnimeStatus": "アニメの状態",
  "move.manualStructure":
    "ファイル名と相対ディレクトリを保ったまま、下の移動先フォルダーを使用してください。「次へ」でカタログが更新され、ファイルを移動したものとして扱われます。Scryer はファイルの確認や変更を行いません。",
  "move.manualSource": "現在のフォルダー",
  "move.manualDestination": "移動先のフォルダー",
  "move.retryInstructions": "手順を再読み込み",
  "move.previewFailed": "移動のプレビューに失敗しました。",
  "move.planChanged":
    "プレビュー後に計画が変わりました。確定する前に新しい計画を確認してください。",
  "move.rePreview": "もう一度プレビュー",
  "move.summaryTitles": "タイトル",
  "move.summaryFiles": "ファイル",
  "move.summarySize": "合計サイズ",
  "move.sampledItems": "サンプル",
  "move.blockedHeading": "{{count}} 件のタイトルはまだ移動できません",
  "move.blockedHelp":
    "選択を解除すれば残りを移動できます。または処理が終わるまでお待ちください。",
  "move.deselect": "選択解除",
  "move.deselectedCount": "{{count}} 件のタイトルをこの移動から除外しました。",
  "move.restoreSelection": "選択を元に戻す",
  "move.titleFileSummary": "{{files}} ファイル · {{size}}",
  "move.freeSpaceRequired":
    "移動先に {{required}} が必要です。空き {{available}}。",
  "move.freeSpaceUnknown": "不明",
  "move.freeSpaceInsufficient": "移動先の空き容量が足りません。",
  "move.startRefusedNoSpace":
    "移動先にこの移動を行うための空き容量が足りません。空き容量を増やすか、対象のタイトル数を減らしてからやり直してください。",
  "move.freeSpaceNotProbed": "移動先ボリュームを測定できませんでした。",
  "move.freeSpaceRecycleOtherVolume":
    "ごみ箱が別のボリュームにあり、{{required}} が必要です。",
  "move.typedConfirmationPrompt": "確認のためフレーズを入力してください",
  "move.confirm": "移動を開始",
  "move.startFailed": "移動を開始できませんでした。",
  "move.operationLoading": "操作を読み込み中…",
  "move.operationLoadFailed": "操作を読み込めませんでした。",
  "move.operationMissing": "その操作はもう存在しません。",
  "move.operationProgress":
    "タイトル {{titles}} · ファイル {{files}} · {{bytes}}",
  "move.transferShowMore": "さらに表示",
  "move.groupShowing": "{{total}} 件中 {{shown}} 件を表示",
  "move.groupShowMore": "さらに {{count}} 件を表示",
  "move.transferFilesForTitle": "{{title}} のファイルを表示",
  "move.transferFilePath": "ファイル",
  "move.transferCopyProgress": "配置",
  "move.transferPlacementAwaitingComparison": "比較待ち",
  "move.transferVerifyProgress": "検証",
  "move.transferNoFiles": "このタイトルのファイル転送はありません。",
  "move.transferFileState.QUEUED": "キュー登録済み",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "ストレージを待機中 · 2 分ごとに確認",
  "move.transferFileState.DUPLICATE": "重複（コピーなし）",
  "move.transferFileState.MOVING": "移動中",
  "move.transferFileState.VERIFYING": "検証中",
  "move.transferFileState.COMPARING": "ファイルを比較中",
  "move.transferFileState.RECORDING": "結果を記録中",
  "move.transferFileState.DONE": "完了",
  "move.transferFileState.FAILED": "エラー",
  "move.transferFileState.BLOCKED": "ブロック",
  "move.transferFileState.CANCELED": "キャンセル済み",
  "move.transferFileState.NOT_PROCESSED": "未処理",
  "move.transferShowLess": "表示を減らす",
  "move.transferOverallProgress": "全体の進捗",
  "move.transferEstimating": "見積もり中…",
  "move.transferDisconnected": "再接続しています…",
  "move.transferEta": "残り約 {{minutes}} 分",
  "move.transferColumnTitle": "タイトル",
  "move.transferColumnStatus": "状態",
  "move.transferColumnFiles": "完了/合計ファイル",
  "move.transferColumnCurrentFile": "現在のファイル",
  "move.transferColumnProgress": "進捗",
  "move.transferRange": "{{total}} 件中 {{from}}–{{to}} 件",
  "move.transferPrevious": "前へ",
  "move.transferNext": "次へ",
  "move.transferActive": "移動中 {{copying}} · 検証中 {{verifying}}",
  "move.transferActiveRecording":
    "移動中 {{copying}} · 検証中 {{verifying}} · 記録中 {{recording}}",
  "move.transferTitleRecording": "結果を記録中",
  "move.transferDetailPending": "詳細はありません。",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst": "{{from}} は {{to}} と重複するため重複排除",
  "move.cancelAction": "操作をキャンセル",
  "move.cancelRequested":
    "キャンセルを要求しました。次のタイトルで停止します。",
  "move.cancelNotPossible": "この操作はすでに終了しています。",
  "move.cancelFailed": "キャンセルを要求できませんでした。",
  "move.cancelDraining": "次のタイトルで停止します",
  "move.resumeAction": "再開",
  "move.resumeRequested": "最後に検証したチェックポイントから再開します。",
  "move.resumeNotPossible": "この操作は再開できません。",
  "move.resumeFailed": "操作を再開できませんでした。",
  "move.retryAction": "再試行",
  "move.retryRequested": "最後に検証したチェックポイントから再試行しています。",
  "move.retryNotPossible": "この操作は再試行できません。",
  "move.retryFailed": "操作の再試行に失敗しました。",
  "move.abandonAction": "破棄",
  "move.abandonRequested":
    "破棄しました。タイトルとルートは解放されました。完了したタイトルは変更されません。ストレージが戻れば、「再試行」で残りを移動します。",
  "move.abandonNotPossible": "この操作はすでに停止しています。",
  "move.abandonFailed": "操作の破棄に失敗しました。",
  "move.stalledNoRunner": "実行者なし",
  "move.stalledGuidance":
    "この操作を処理している実行者がいません。ストレージが戻っている場合は「再開」を押してください。戻らない場合は「破棄」を押してタイトルとルートを解放してください。その後「再試行」を使用できます。",
  "move.planAgainAction": "もう一度計画",
  "move.planAgainTitleAction": "このタイトルをもう一度計画",
  "move.planAgainFailed": "移動ダイアログを開けませんでした。",
  "move.planAgainCatalogBlocked":
    "{{count}} 件のタイトルは、ファイルの検証後にカタログの更新が完了しなかったため、「もう一度計画」から除外されています。「再試行」で完了させてください。",
  "move.reason.ownership_conflict":
    "これらのタイトルまたはルートの一部を、別の操作がまだ所有しています。その操作が完了するまで待つか、キャンセルしてから再試行してください。",
  "move.reason.storage_error":
    "ファイルの読み取りまたは書き込みができませんでした。移動元からは何も削除されていません。ストレージの問題（空き容量、権限、マウント）を解決してから再試行してください。検証済みのファイルは再度コピーされません。",
  "move.reason.verification_mismatch":
    "コピーしたファイルが移動元と一致しませんでした。移動元はそのままで、コピーは信頼されません。再試行してください。同じファイルが再度失敗する場合は、移動先のディスクを確認してください。",
  "move.reason.stale_plan":
    "プレビューを取得した後に、計画の前提が変わりました。完了したタイトルの整合性は保たれています。新しいプレビューで続行するには、移動をもう一度計画してください。",
  "move.reason.merge_unavailable":
    "このタイトルは移動先に統合できなくなりました。移動先のタイトルを修正するか選択を解除してから、移動をもう一度計画してください。",
  "move.reason.catalog_write_failed":
    "ファイルはコピーされ検証されましたが、カタログの更新に失敗しました。移動元からは何も削除されていません。再試行してカタログの更新を完了してください。成功するまで、このタイトルの新しい移動を計画しないでください。",
  "move.reason.source_cleanup_failed":
    "移動は完了しましたが、古いコピーを削除できませんでした。再試行して削除するか、タイトルが新しい場所から再生できることを確認してから、古いフォルダーを自分で削除してください。",
  "move.reason.stranded":
    "この操作は受け付けられましたが、実行されませんでした。再試行するか、移動をもう一度計画してください。",
  "move.reason.canceled":
    "タイトルの区切りでキャンセルされました。完了したタイトルは変更されません。再試行すると残りを移動します。",
  "move.reason.abandoned":
    "破棄されました。完了したタイトルは変更されません。ストレージが戻ったら再試行してください。",
  "move.reason.root_unavailable":
    "この操作に必要なルートを利用できません。再びマウントされたら再開するか、操作を破棄してタイトルを解放してください。",
  "move.class.ROOT_MOVE": "移動先ルートへ移動",
  "move.class.CROSS_LIBRARY_TRANSFER": "他のライブラリへ転送",
  "move.class.CATALOG_ONLY": "カタログのみ（ディスク上にファイルなし）",
  "move.class.NO_OP": "すでに移動先にあります",
  "move.class.NEEDS_RESOLUTION": "判断が必要",
  "move.class.INCOMPATIBLE": "そこへは移動できません",
  "move.planKind.MOVE": "移動",
  "move.planKind.RENAME": "名前変更",
  "move.planKind.MERGE": "統合",
  "move.planKind.DEDUP": "同一ファイルと統合される可能性",
  "move.planKind.CATALOG_CHANGE": "カタログ変更",
  "move.planKind.ROLE_CHANGE": "役割変更",
  "move.planKind.NO_OP": "変更なし",
  "move.planKind.BLOCKED": "ブロック",
  "move.planKind.UNMANAGED_CONTENT": "管理外のコンテンツ",
  "move.planKind.WARNING": "警告",
  "move.operationState.QUEUED": "待機中",
  "move.operationState.PREPARING": "準備中",
  "move.operationState.MOVING": "移動中",
  "move.operationState.VERIFYING": "検証中",
  "move.transferDismiss": "閉じる",
  "move.operationState.RECONCILING": "整合中",
  "move.operationState.CLEANING_UP": "後片付け中",
  "move.operationState.COMPLETED": "完了",
  "move.operationState.COMPLETED_WITH_WARNINGS": "警告付きで完了",
  "move.operationState.CANCELED": "キャンセル済み",
  "move.operationState.FAILED": "失敗",
  "move.checkpointState.PENDING": "保留中",
  "move.checkpointState.MOVING": "移動中",
  "move.checkpointState.VERIFYING": "検証中",
  "move.checkpointState.RECONCILING": "整合中",
  "move.checkpointState.CLEANING_UP": "後片付け中",
  "move.checkpointState.COMPLETED": "完了",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "警告付きで完了",
  "move.checkpointState.SKIPPED": "スキップ",
  "move.checkpointState.BLOCKED": "ブロック",
  "move.checkpointState.FAILED": "失敗",
  "move.operationType.TITLE_FOLDER_RECOVERY":
    "タイトルフォルダーの復旧（元のファイルは保持）",
  "move.operationType.FOLDER_REASSIGNMENT": "フォルダー再割り当て",
  "move.operationType.ROOT_MOVE": "ルート移動",
  "move.operationType.ROOT_CHANGE": "ルート変更",
  "move.operationType.ROOT_CONSOLIDATION": "ルート統合",
  "move.operationType.CROSS_LIBRARY_TRANSFER": "ライブラリ間転送",
  "move.toastPreparing": "準備中…",
  "move.toastTitlesProgress": "{{current}} / {{total}} 件のタイトル",
  "move.toastDoneSubtitle": "移動完了 · {{count}} 件のタイトル",
  "move.toastWarningsSubtitle": "警告付きで完了 · {{count}} 件のタイトル",
  "move.toastWarningsChip": "一部のタイトルはアクティビティで確認が必要です。",
  "move.toastFailedSubtitle": "移動に失敗しました",
  "move.toastCanceledSubtitle": "移動をキャンセルしました",
  "move.startedHeading":
    "移動を開始しました。アクティビティで進行状況を確認できます。",
  "move.viewInActivity": "アクティビティで表示",
  "rootChange.rowAction": "ルートを変更",
  "rootChange.unavailableWhileUnsaved":
    "先に未保存のルート編集を保存するか破棄してください。",
  "rootChange.dialogTitle": "ルートを変更",
  "rootChange.dialogDescription":
    "{path} 上のすべてが移動します。ルート全体の操作でタイトルを残すことはできません。",
  "rootChange.destinationHeading": "このルートの移動先",
  "rootChange.destinationNewPath": "新しいパス",
  "rootChange.destinationNewPathHelp":
    "ルートは同一性とタイトルの割り当てを保持し、変わるのはパスだけです。",
  "rootChange.destinationExistingRoot": "このライブラリの別のルート",
  "rootChange.destinationExistingRootHelp":
    "このルートは選んだルートに統合され、その設定は廃止されます。",
  "rootChange.destinationNoOtherRoots":
    "このライブラリには統合先となる別のルートがありません。",
  "rootChange.destinationPathPlaceholder": "/mnt/new-disk/movies",
  "rootChange.planChanged":
    "プレビュー後にプランが変わりました。確定する前にもう一度プレビューしてください。",
  "rootChange.previewFailed": "このルート変更をプレビューできませんでした。",
  "rootChange.previewing": "ルート全体を読み取っています。",
  "rootChange.preview": "プレビュー",
  "rootChange.confirm": "開始",
  "rootChange.startFailed": "このルート変更を開始できませんでした。",
  "rootChange.startedHeading":
    "ルート変更を開始しました。アクティビティで確認できます。",
  "rootChange.viewInActivity": "アクティビティで表示",
  "rootChange.identityKeepsRoot":
    "このルートは同一性と {titles} 件すべてのタイトル割り当てを保持します。",
  "rootChange.identityKeepsDefault": "このライブラリの既定ルートのままです。",
  "rootChange.identityLosesDefault":
    "このライブラリの既定ルートではなくなります。",
  "rootChange.consolidationStatement":
    "このルート上の {titles} 件のタイトルはすべて、選んだルートへ移動します。",
  "rootChange.consolidationRetiresConfiguration":
    "移動元ルートの設定は、すべてが到着し、ごみ箱処理がすべて終わった時点で廃止されます。",
  "rootChange.defaultTransfers":
    "移動先ルートがこのライブラリの既定になるため、新しいコンテンツはそこに保存されます。",
  "rootChange.defaultStays": "このライブラリの既定ルートは変わりません。",
  "rootChange.accountingHeading": "このルート上のすべてのタイトル",
  "rootChange.accountingAssigned": "割り当て済み",
  "rootChange.accountingRelocating": "移動",
  "rootChange.accountingCatalogOnly": "カタログのみ",
  "rootChange.accountingBlocked": "ブロック",
  "rootChange.accountingDoesNotClose":
    "内訳が合計と一致しません。このプランを確定しないでください。",
  "rootChange.blockedTitlesHeading":
    "{count} 件のタイトルはこの操作に入れません。",
  "rootChange.blockedTitlesNoExclude":
    "開始前に解消してください。ルート全体の操作でタイトルを残すことはできません。",
  "rootChange.groupsHeading": "この統合の内容",
  "rootChange.group.movingIntoUnusedFolders": "空きフォルダーへ",
  "rootChange.group.mergingWithDestinationTitles": "マージ",
  "rootChange.group.folderNameCollisions": "フォルダー名が使用済み",
  "rootChange.group.mediaCollisions": "メディア名が使用済み",
  "rootChange.group.dedupEligibleFiles": "同一の可能性あり",
  "rootChange.group.companionCollisions": "付随ファイル名が使用済み",
  "rootChange.group.untrackedSourceEntries": "移動元の未追跡ファイル",
  "rootChange.renamedFoldersHeading": "名前が変わるフォルダー",
  "rootChange.renamedFoldersSampled":
    "ここには先頭のフォルダーのみを表示しています。",
  "rootChange.contentHeading": "このルートにあるもの",
  "rootChange.contentManaged": "追跡中のメディア",
  "rootChange.contentCompanions": "付随ファイル",
  "rootChange.contentUnknown": "説明できないもの",
  "rootChange.contentSampled": "ここには先頭の項目のみを表示しています。",
  "rootChange.unknownContentHelp":
    "何も追跡していないコンテンツが {bytes} あります。移動も削除もされず、そのため古い場所は残ります。",
  "rootChange.retirementHeading": "その後の古い場所",
  "rootChange.retirementEmptyDirectoriesOnly":
    "削除されるのは空のディレクトリだけです（{count} 件）。",
  "rootChange.retirementVerificationFirst":
    "移動先のコピーが検証されるまで、移動元からは何も削除されません。",
  "rootChange.retirementRetainedHeading": "内容ごと残るもの:",
  "rootChange.retirementBlockedHeading":
    "次が解消されるまで古い場所は残ります:",
  "rootChange.retirementPermitted": "古い場所の廃止を妨げるものはありません。",
  "rootChange.verificationStatement":
    "移動元をごみ箱に入れる前に、{files} 件のファイル（{bytes}）を移動先で完全に検証します。",
  "rootChange.insufficientSpace":
    "移動先に必要な {required} の空きがありません。",
  "rootChange.typedConfirmationPrompt": "確認のためフレーズを入力してください",
  "rootChange.reason.root_identity_retained":
    "ルートは同一性を保持し、変わるのはパスだけです。",
  "rootChange.reason.catalog_only_root_change":
    "追跡ファイルがないため、カタログ上の再割り当てのみです。",
  "rootChange.reason.title_blocked_for_root_change":
    "このタイトルはまだルート変更に入れません。",
  "rootChange.reason.unknown_root_content":
    "どのタイトルも説明できないルート上のコンテンツです。",
  "rootChange.reason.source_retirement_blocked":
    "古い場所はまだ廃止できません。",
  "rootChange.reason.file_outside_title_folder":
    "タイトルのフォルダー外にある追跡ファイルです。",
  "rootChange.reason.hardlinked_source":
    "移動元ファイルには他のハードリンクがあり、移動には追従しません。",
  "rootChange.reason.roots_consolidated":
    "このルート上のすべてのタイトルが移動先ルートへ移ります。",
  "rootChange.reason.default_root_transferred":
    "移動先ルートがこのライブラリの既定になります。",
  "rootChange.reason.moves_into_unused_folder":
    "誰も使っていないフォルダーへ移動します。",
  "rootChange.reason.merges_with_destination_title":
    "同一性を共有する移動先タイトルにマージされます。",
  "rootChange.reason.folder_name_uniqued":
    "移動先でフォルダー名が使われているため、こちらの名前を変更します。",
  "rootChange.reason.catalog_only_consolidation":
    "追跡ファイルがないため、カタログ上の再割り当てのみです。",
  "rootChange.reason.destination_folder_exists":
    "移動先フォルダーはすでに存在します。",
  "rootChange.retirementBlocker.blocked_titles":
    "一部のタイトルはこの操作に入れません。",
  "rootChange.retirementBlocker.unexplained_source_content":
    "何も説明できない移動元のコンテンツです。",
  "rootChange.refusal.root_change_path_not_absolute":
    "絶対パスを指定してください。",
  "rootChange.refusal.root_change_paths_overlap":
    "新しいパスが古いパスの内側にある、またはその逆です。",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "このルートはシンボリックリンクです。先に実体のディレクトリを指すようにしてください。",
  "rootChange.refusal.root_change_source_root_unavailable":
    "このルートは現在読み取れないため、内容を計画できません。",
  "rootChange.refusal.root_change_destination_not_empty":
    "新しいパスにはすでにコンテンツがあります。空のディレクトリか新規のディレクトリを選んでください。",
  "rootChange.refusal.root_change_destination_parent_missing":
    "新しいパスの親ディレクトリが存在しません。",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "そのパスは既に別のライブラリのルートとして設定されています。",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "そのパスはカスタムのごみ箱と重なっています。ごみ箱を含むパスや、ごみ箱の内側にあるパスは使用できません。",
  "rootChange.refusal.root_holds_unreadable_titles":
    "これらのルートのいずれかに、このバージョンの Scryer では読み取れないメディアタイプのタイトルがあるため、ルートを変更できません。",
  "rootChange.refusal.root_change_mode_not_supported":
    "ルートの変更では常にファイルを移動します。「ファイルはすでにそこにある」はここでは選べません。",
  "rootChange.refusal.root_consolidation_path_not_absolute":
    "絶対パスを指定してください。",
  "rootChange.refusal.root_consolidation_same_root":
    "ルートを自分自身に統合することはできません。",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "これらのルートの一方がもう一方の内側にあります。",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "このルートはシンボリックリンクです。先に実体のディレクトリを指すようにしてください。",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "このルートは現在読み取れないため、内容を計画できません。",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "移動先ルートは現在読み取れないため、そこにある内容を踏まえた計画ができません。",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    "統合では常にファイルを移動します。「ファイルはすでにそこにある」はここでは選べません。",
  "indexerSearch.queryPlaceholder": "すべてのインデクサーからリリースを検索…",
  "indexerSearch.scope.indexers": "インデクサー",
  "indexerSearch.scope.indexersAll": "すべて ({{count}})",
  "indexerSearch.scope.indexersSome": "{{count}} 件選択",
  "indexerSearch.scope.indexersAllOption": "すべてのインデクサー",
  "indexerSearch.scope.categories": "カテゴリー",
  "indexerSearch.advanced": "詳細設定",
  "indexerSearch.advanced.minSize": "最小サイズ",
  "indexerSearch.advanced.maxSize": "最大サイズ",
  "indexerSearch.advanced.minSeeders": "最小シーダー数",
  "indexerSearch.advanced.maxAge": "最大経過日数",
  "indexerSearch.advanced.limit": "結果数の上限",
  "indexerSearch.page.next": "次のページ",
  "indexerSearch.page.localSort":
    "並べ替えとフィルターはこのページに適用されます。新しいページはサーバーの新しい順に従います。",
  "indexerSearch.page.pending":
    "一部のインデクサーはまだ検索中です。続行して追加の結果を確認してください。",
  "indexerSearch.error.capacity":
    "検索キャッシュがいっぱいです。他の検索が終わってから新しい検索を開始してください。",
  "indexerSearch.error.cursor":
    "インデクサーがページカーソルを繰り返したため、この検索を続行できません。",
  "indexerSearch.error.offset":
    "この検索の続きは無効です。検索をやり直してください。",
  "indexerSearch.error.cancelled": "この検索はキャンセルされました。",
  "indexerSearch.error.expired":
    "このページの有効期限が切れました。検索をやり直してください。",
  "indexerSearch.error.limited":
    "選択したすべてのインデクサーがクールダウン中です。後でもう一度お試しください。",
  "indexerSearch.error.unavailable":
    "選択したインデクサーのいずれもこの検索に応答できませんでした。",
  "indexerSearch.unit.gib": "GiB",
  "indexerSearch.unit.days": "日",
  "indexerSearch.unit.perIndexer": "インデクサーごと",
  "indexerSearch.saveSearch": "保存済み",
  "indexerSearch.saveCurrentSearch": "現在の検索を保存",
  "indexerSearch.savedSearchesEmpty": "保存された検索はまだありません。",
  "indexerSearch.health.releases": "{{count}} 件のリリース",
  "indexerSearch.health.indexers": "インデクサー {{answered}}/{{total}}",
  "indexerSearch.health.elapsed": "{{seconds}} 秒",
  "indexerSearch.health.stillSearching": "{{total}} 件中 {{count}} 件が検索中",
  "indexerSearch.health.failed": "失敗",
  "indexerSearch.health.coolingDown": "待機中",
  "indexerSearch.health.partial": "{{count}} · 一部",
  "indexerSearch.health.skipped": "スキップ",
  "indexerSearch.skipReason.indexerDisabled": "インデクサーは無効です",
  "indexerSearch.skipReason.temporarilyDisabled": "一時的に無効",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "{{time}} まで一時的に無効",
  "indexerSearch.skipReason.backedOff": "最近のエラーにより待機中",
  "indexerSearch.skipReason.backedOffUntil": "{{time}} まで待機中",
  "indexerSearch.skipReason.noTextSearch": "テキスト検索に対応していません",
  "indexerSearch.skipReason.queryBudget": "クエリ上限を超過",
  "indexerSearch.skipReason.queryBudgetUntil": "{{time}} までクエリ上限を超過",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "クエリ上限を超過、{{seconds}} 秒後に再度問い合わせ可能",
  "indexerSearch.queryBudget.partlySearched":
    "一部のみ検索: クエリ上限により残りのリクエストが停止されました。送信済みのリクエストの結果は保持されます。",
  "indexerSearch.caps.fresh": "キャッシュされたスナップショットの機能",
  "indexerSearch.caps.managed": "管理対象インデクサーの機能",
  "indexerSearch.caps.refreshed": "機能を更新しました",
  "indexerSearch.caps.stale": "以前の機能を使用中",
  "indexerSearch.caps.permissive":
    "機能が不明です。リクエストされた検索を試行します",
  "indexerSearch.caps.provider": "プロバイダーが宣言した機能",
  "indexerSearch.caps.unknown": "機能の情報源を利用できません",
  "indexerSearch.caps.refreshFailed": "機能の更新に失敗しました",
  "indexerSearch.caps.refreshDeferred": "機能の更新は延期されました",
  "indexerSearch.caps.refreshUnavailable": "機能の更新は利用できません",
  "indexerSearch.caps.retryAfter":
    "プロバイダーの再試行の待機時間: {{seconds}} 秒",
  "indexerSearch.health.retryFailed": "失敗分を再試行",
  "indexerSearch.refine.title": "絞り込み",
  "indexerSearch.refine.reset": "リセット",
  "indexerSearch.facet.protocol": "プロトコル",
  "indexerSearch.facet.resolution": "解像度",
  "indexerSearch.facet.source": "ソース",
  "indexerSearch.facet.videoCodec": "映像コーデック",
  "indexerSearch.facet.audioCodec": "音声コーデック",
  "indexerSearch.facet.audioChannels": "音声チャンネル",
  "indexerSearch.facet.audio": "音声・HDR",
  "indexerSearch.facet.flags": "フラグ",
  "indexerSearch.facet.indexer": "インデクサー",
  "indexerSearch.facet.size": "サイズ",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "トレント",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "フリーリーチ",
  "indexerSearch.facet.uploadFactor": "アップロード {{factor}}×",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "{{count}} 件表示",
  "indexerSearch.sort.label": "並び替え",
  "indexerSearch.column.release": "リリース",
  "indexerSearch.column.indexer": "インデクサー",
  "indexerSearch.column.size": "サイズ",
  "indexerSearch.column.age": "経過",
  "indexerSearch.column.peers": "ピア",
  "indexerSearch.row.select": "リリースを選択",
  "indexerSearch.row.grab": "取得",
  "indexerSearch.row.download": "ファイルをダウンロード",
  "indexerSearch.download.unavailable":
    "このリリースはマグネットリンクのため、ダウンロードできるファイルがありません",
  "indexerSearch.row.expand": "詳細を表示",
  "indexerSearch.row.collapse": "詳細を隠す",
  "indexerSearch.row.grabs": "{{count}} 回取得",
  "indexerSearch.row.swarm":
    "シーダー {{seeders}} · リーチャー {{leechers}} · ピア {{peers}}",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "トレント",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "リリースの詳細",
  "indexerSearch.detail.publishDate": "公開日",
  "indexerSearch.detail.releaseGroup": "リリースグループ",
  "indexerSearch.detail.openOnIndexer": "インデクサーで開く",
  "indexerSearch.detail.notAvailable": "情報なし",
  "indexerSearch.detail.leechers": "リーチャー",
  "indexerSearch.detail.volumeFactors": "ダウンロード / アップロード係数",
  "indexerSearch.detail.minimumSeedRatio": "最小シード比率",
  "indexerSearch.detail.minimumSeedTime": "最小シード時間",
  "indexerSearch.age.hours": "{{count}} 時間",
  "indexerSearch.age.days": "{{count}} 日",
  "indexerSearch.age.months": "{{count}} か月",
  "indexerSearch.age.years": "{{count}} 年",
  "indexerSearch.footer.selected": "{{count}} 件選択中",
  "indexerSearch.footer.grabSelected": "選択項目を取得",
  "indexerSearch.footer.downloadSelected": "{{count}} 件をダウンロード",
  "indexerSearch.empty.prompt":
    "キーワードを入力してインデクサーを検索してください。",
  "indexerSearch.empty.searching": "インデクサーを検索中…",
  "indexerSearch.empty.noResults": "一致するリリースはありません。",
  "grabDialog.title.one": "リリースを取得",
  "grabDialog.title.many": "{{count}} 件のリリースを取得",
  "grabDialog.summary.mix": "混在",
  "grabDialog.summary.mixed": "選択中のリリース {{count}} 件",
  "grabDialog.assign.label": "タイトルに割り当て",
  "grabDialog.assign.placeholder": "ライブラリのタイトルを検索…",
  "grabDialog.assign.count": "{{total}} 件中 {{shown}} 件のタイトル",
  "grabDialog.assign.loading": "タイトルを検索中…",
  "grabDialog.assign.empty": "一致するライブラリのタイトルはありません。",
  "grabDialog.gap.missing": "{{count}} 件不足",
  "grabDialog.gap.complete": "完了",
  "grabDialog.gap.wanted": "未取得",
  "grabDialog.season": "シーズン",
  "grabDialog.episode": "エピソード",
  "grabDialog.episodic.help":
    "両方とも空欄にすると、Scryer がリリース名からシーズンとエピソードを読み取ります。",
  "grabDialog.episodic.incomplete":
    "シーズンとエピソードは両方入力するか、両方空欄にしてください。",
  "grabDialog.assign.suggested": "候補のタイトル",
  "grabDialog.routing.loading": "ダウンロードクライアントを解決しています…",
  "grabDialog.routing.single": "1 件のリリース",
  "grabDialog.routing.group": "{{count}} 件のリリース",
  "grabDialog.category": "カテゴリ",
  "grabDialog.category.default": "クライアントのデフォルト",
  "grabDialog.footer.partial": "{{count}} 件を送信済み",
  "grabDialog.cta.grab": "取得",
  "grabDialog.client": "ダウンロードクライアント",
  "grabDialog.client.placeholder": "ダウンロードクライアントを選択",
  "grabDialog.client.none": "有効なダウンロードクライアントがありません。",
  "grabDialog.option.replace": "既存のファイルをこのリリースで置き換える",
  "grabDialog.option.acknowledge":
    "このリリースが {{codes}} により拒否されていることを理解しています",
  "grabDialog.conflict": "{{name}} には進行中のダウンロードがすでにあります。",
  "grabDialog.status.unlinked": "{{name}} を {{client}} に送信しました",
  "grabDialog.status.failed": "{{name}}: {{reason}}",
  "grabDialog.error.expired":
    "このリリースは実行中の検索に含まれていません。検索をやり直してください。",
  "grabDialog.error.additionalScope":
    "{{name}} は複数のエピソードを含むため、追加ファイルとしてキューに入れられません。追加ファイルにできるのは映画か単一のエピソードだけです。",
  "settings.requestRules": "リクエストルール",
  "settings.noRequestRulesFound": "リクエストルールはまだありません。",
  "settings.requestRulesDefault":
    "有効なルールがない場合、自動承認を持つメンバーのリクエストは承認され、それ以外のリクエストはすべて確認待ちになります。",
  "settings.requestRuleEnabledUpdated": "{{name}} を更新しました。",
  "settings.requestRuleRequesterFieldsHint":
    "このルールはリクエスト者のフィールドを読み取るため、保存するには管理権限が必要です。",
  "settings.requestRuleLibraries": "ライブラリ",
  "settings.requestRuleLibrariesAll": "すべてのライブラリ",
  "settings.requestRuleLibrariesHelp":
    "すべてのチェックを外すと、このルールはすべてのライブラリのリクエストに適用されます。",
  "settings.requestRuleCopy": "ルールをコピー",
  "settings.requestRuleCreate": "ルールを作成",
  "settings.requestRuleUpdate": "ルールを更新",
  "settings.requestRuleCreateNew": "新しいリクエストルール",
  "settings.requestRuleCreated":
    "リクエストルールを作成しました。有効にするまで無効のままです。",
  "settings.requestRuleUpdated": "リクエストルールを更新しました。",
  "settings.requestRuleDeleted": "リクエストルール {{name}} を削除しました。",
  "settings.requestRuleDeleting":
    "リクエストルール {{name}} を削除しますか？記録された判定は残ります。",
  "settings.requestRuleValidationRequired":
    "リクエストルールには名前とマッチャーが必要です。",
  "settings.requestRuleConfirmDiscardTitle":
    "保存していない変更を破棄しますか？",
  "settings.requestRuleConfirmDiscardDescription":
    "エディタのマッチャーは保存されていません。続行すると置き換えられます。",
  "settings.requestPreviewTitle": "このルールをリクエストで試す",
  "settings.requestPreviewSubtitle":
    "あなたが記述したリクエストに対してマッチャーを 1 つ実行します。送信も記録もされません。",
  "settings.requestPreviewRuleSelect": "ルール",
  "settings.requestPreviewRuleSelectPlaceholder": "ルールを選択",
  "settings.requestPreviewUser": "リクエストした人",
  "settings.requestPreviewUserPlaceholder": "アカウントを選択",
  "settings.requestPreviewLibrary": "ライブラリ",
  "settings.requestPreviewLibraryPlaceholder": "ライブラリを選択",
  "settings.requestPreviewProfile": "品質プロファイル",
  "settings.requestPreviewProfilePlaceholder": "プロファイルを選択",
  "settings.requestPreviewMonitor": "監視",
  "settings.requestPreviewLease": "保持期間",
  "settings.requestPreviewLeaseDays": "日数",
  "settings.requestPreviewMedia": "メディア",
  "settings.requestPreviewMediaPlaceholder": "タイトルを検索",
  "settings.requestPreviewMediaSelected": "{{title}} を使用します。",
  "settings.requestPreviewRun": "プレビューを実行",
  "settings.requestPreviewRunning": "実行中…",
  "settings.requestPreviewMetadataPartial": "メタデータが不完全",
  "settings.requestPreviewShowInput": "マッチャーが見た入力を表示",
  "settings.requestPreviewHideInput": "入力を隠す",
  "settings.requestPreviewInputUnavailable":
    "入力ドキュメントを読み戻せませんでした。",
  "settings.requestPreviewUndefinedTags":
    "適用する前に、設定 › タグでこれらを定義してください。",
  "settings.requestDecisionsTitle": "最近の判定",
  "settings.requestNavRules": "ルール",
  "settings.requestNavTry": "リクエストで試す",
  "settings.requestNavDecisions": "判定",
  "settings.requestDecisionsOutcomeFilter": "結果",
  "settings.requestDecisionsOutcomeAll": "すべての結果",
  "settings.requestDecisionsColTime": "評価日時",
  "settings.requestDecisionsColOutcome": "結果",
  "settings.requestDecisionsColVotes": "投票",
  "settings.requestDecisionsColReasons": "理由",
  "settings.requestDecisionsEmpty": "まだ判定は記録されていません。",
  "settings.requestDecisionsPolicySaid": "ルールの判断は {{outcome}} でした。",
  "settings.requestDecisionNoVotes": "投票したルールはありません。",
  "settings.requestDecisionOtherRules": "評価されたその他のルール: {{count}}",
  "settings.requestDecisionHeld": "保留",
  "settings.requestTemplateGallery": "スタータールール",
  "settings.requestTemplateGalleryTagNote":
    "タグを出力するテンプレートには、設定 › タグでそのタグが定義されている必要があります。未定義のタグは、リクエストの判定時に破棄されます。",
  "settings.requestTemplateApply": "エディターに読み込む",
  "settings.requestTemplatePersonTargetedBadge": "人を指定",
  "settings.requestTemplateNamedRequestersTitle":
    "指定したリクエスト者、ファミリー向けのメディア",
  "settings.requestTemplateNamedRequestersDescription":
    "レーティングがファミリー向けの場合に、指定した 3 人からのリクエストを承認し、その中で最もファミリー向けのものにタグを付けます。名前はプレースホルダーです。保存する前にアカウントピッカーで置き換えてください。",
  "settings.requestTemplateShortLeaseTitle": "1 人からの短期のリース",
  "settings.requestTemplateShortLeaseDescription":
    "指定した 1 人が 2 週間以内の保持を求めた場合に、そのリクエストを承認します。無期限の保持のリクエストには日数がないため、ここでは承認されません。",
  "settings.requestTemplateLowResolutionTitle": "低解像度のリクエスト",
  "settings.requestTemplateLowResolutionDescription":
    "指定した 1 人が選んだ品質プロファイルの上限が 720p 以下の場合に、そのリクエストを承認します。",
  "settings.requestTemplateDenyAdultTitle": "成人向けコンテンツを拒否",
  "settings.requestTemplateDenyAdultDescription":
    "メタデータで成人向けとされているメディアのリクエストをすべて拒否し、その理由を記録します。誰も指定しないため、すべてのリクエスト者に適用されます。",
  "settings.requestTemplateMonthlyQuotaTitle": "月間の承認上限",
  "settings.requestTemplateMonthlyQuotaDescription":
    "リクエスト者の直近 30 日間の承認が 5 件に達すると、リクエストを確認待ちに回します。拒否することはなく、人に確認を求めます。",
  "settings.requestTemplateHoldApprovalListsTitle":
    "ポリシーが「承認が必要」のメンバーのリストのリクエストを保留",
  "settings.requestTemplateHoldApprovalListsDescription":
    "リストの所有者のリストのポリシーが「承認が必要」の場合に、リストのリクエストを確認待ちに回します。手動のリクエストはそのままです。",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "1080p を超える個人リストのリクエストを拒否",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "メンバーの個人リストからのリクエストで、品質プロファイルが 1080p を超える場合に拒否します。公開リストと手動のリクエストはそのままです。",
  "settings.refReqTitle": "リクエストの入力リファレンス",
  "settings.refReqIntro":
    "リクエストルールは、リクエスト、リクエストした人、対象のライブラリ、メディアについて Scryer が把握している内容を記述した 1 つのドキュメントを読み取ります。ファクトは単純な値です。Scryer が観測できなかったファクトは存在せず、存在しないファクトを読み取るルールは、推測せずにリクエストを人の確認のために保留します。そのための確認を自分で書く必要はありません。",
  "settings.refReqOutputTitle": "リクエストルールで定義するもの",
  "settings.refReqOutputIntro":
    "ルールでは、投票、承認内容を決める値、または add_tags のいずれかを定義する必要があります。どれも定義しないルールは保存時に拒否されます。値のあるヘッドは := で単純なリテラルを受け取ります。",
  "settings.refReqOutputApprove":
    "approve — 人が確認せずにリクエストを承認できます。",
  "settings.refReqOutputDeny":
    "deny — リクエストは拒否されます。ルール間では拒否が他のすべての投票より優先され、1 つのルール内では manual が deny より優先されます。",
  "settings.refReqOutputManual":
    "manual — 他のルールが拒否しない限り、リクエストは人に回されます。エラーになったルールや保留になったルールは manual として扱われます。",
  "settings.refReqOutputTags":
    'add_tags := ["…"] — タイトルのタグ。承認時にのみ適用されます。',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "Profile name" — リクエストされたものの代わりにこの品質プロファイルで承認します。',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 — このリースで承認します。0 はタイトルを無期限に保持し、それ以外は 1〜3650 日です。",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" — このモニタリングで承認します: 映画は MONITORED または UNMONITORED、シリーズとアニメは FUTURE_EPISODES、MISSING_AND_FUTURE_EPISODES、ALL_EPISODES、PILOT、ALL_SEASON_PILOTS、NONE のいずれか。',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] — シリーズとアニメで、これらのシーズンのみをモニタリングして承認します。リクエストされたモニタリングを置き換え、set_monitor とは組み合わせられません。",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] と set_preferred_audio_languages := ["jpn", "eng"] — リクエストされた音声言語のリストを置き換えます。',
  "settings.refReqOutputNotify": 'notify := "…" — この通知を送信します。',
  "settings.refReqOutputShapingOutcome":
    "自動承認されたリクエストにはこれらの値が適用されます。確認待ちで保留されたリクエストでは承認者に提案として表示され、拒否されたリクエストではトレースにのみ記載されます。2 つのルールが同じ項目に異なる値を設定した場合、リクエストは確認待ちで保留されます。",
  "settings.refReqOutputNoSchedule":
    "リクエストルールにスケジュールはありません。すべてのリクエストと、リクエスト者の事前チェックで実行されます。",
  "settings.refReqOutputReasons":
    'reasons contains "…" — リクエスト者に表示される安定したコード。',
  "settings.refReqOutputNoPackage":
    "package や import の行は書かないでください。Scryer は両方を生成し、マッチャーをこのエディターに渡すときに取り除きます。",
  "search.keepFor": "保持期間",
  "search.keepForForever": "無期限",
  "search.keepForDays": "{{count}} 日",
  "search.keepForCustom": "日数を指定…",
  "search.keepForCustomLabel": "保持する日数",
  "search.keepForHelp":
    "Scryer がこのメディアを保持する期間です。期限が切れるとライフサイクルルールが削除することがあります。無期限は期限切れになりません。",
  "requests.preflightAutoApprove": "これは自動的に承認されます",
  "requests.preflightManualReview": "これには承認が必要です",
  "requests.preflightDeny": "これは拒否されます: {{reasons}}",
  "requests.preflightTags": "タグ {{tags}} が付けられます。",
  "requests.shapingTitle": "承認内容は次のように変更されます",
  "requests.shapingSetBy": "{{rule}} が設定",
  "requests.shapingConflict":
    "{{head}}: ルールが異なる値を設定しているため、人が判断します",
  "requests.shapingSuggested": "ルール {{rule}} による提案",
  "requests.shapingLeaseDays": "{{count}} 日",
  "requests.shapingSeasons": "シーズン {{seasons}}",
  "requests.fallbackShapingConflict":
    "ルールが同じ項目に異なる値を設定しているため、人が判断します。",
  "requests.fallbackShapingInvalid":
    "ルールは承認しますが、設定した値をこのリクエストに適用できないため、人が判断します。",
  "requests.fallbackReportConflict":
    "このレポートについてレポートルールの判断が分かれているため、人が判断します。",
  "settings.refReqSectionReport":
    "— レポートルールが判定する不良ファイルのレポート。メディアのリクエストでは absent",
  "settings.refReqReportReason":
    "corrupted、wrong_content、wrong_language、audio_out_of_sync、poor_quality、other のいずれか",
  "settings.refReqReportRemediation":
    "報告者が求めた対応: mark_bad または recycle_and_search",
  "settings.refReqReportProvenance":
    "ファイルが既知の取得によるものの場合は grabbed、それ以外は unknown",
  "settings.refReqReportHasDetails": "報告者が問題を説明したかどうか",
  "settings.refReqReportTitleId": "報告されたファイルのタイトル",
  "settings.refReqReportMediaFileId":
    "報告されたファイル。パスは公開されません",
  "settings.refReqReportAffectedEpisodeIds":
    "報告されたファイルに含まれるエピソード",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "報告されたファイルが対応するシリーズと映画のリンク",
  "settings.refReqSectionReportFacts":
    "— 報告者とメディアについて Scryer が把握している内容",
  "settings.refReqSectionReportObservations":
    "— 各レポートのファクトが判明しているかどうか",
  "settings.refReqReportFactsReporterRequestedMedia":
    "報告者の承認されたリクエストがタイトルを作成し、報告されたメディアを対象としていた場合に true",
  "settings.refReqReportFactsReporterRequestedMediaValue":
    "判明している場合のファクトの値",
  "settings.requestPreviewReportReview":
    "このサンプルのレポートを送信すると、確認待ちになります。",
  "settings.requestPreviewReportReject":
    "このサンプルのレポートを送信すると、却下されます。",
  "settings.requestPreviewReportMarkBad":
    "このサンプルのレポートを送信すると、ファイルが不良としてマークされます。リクエストされた削除と検索は、引き続きオペレーターを待ちます。",
  "requests.preflightReason": "理由: {{reason}}",
  "requests.preflightMetadataPartial":
    "Scryer がこのタイトルの情報をすべて読み取れなかったため、人が判断します。",
  "requests.leaseForever": "無期限に保持",
  "requests.leaseRequested": "{{count}} 日を希望",
  "requests.leaseDormant": "最初のインポートから {{count}} 日",
  "requests.leaseActive": "{{date}} まで保持",
  "requests.leaseExpired": "リースの期限切れ",
  "requests.leaseReleased": "リースの解放済み",
  "requests.decisionTitle": "判定の経緯",
  "requests.decisionPolicySaid":
    "ルールの判定は {{outcome}} でしたが、別の要因でリクエストが決まりました。",
  "requests.decisionVotes": "ルールの投票",
  "requests.decisionNothingToShow":
    "このリクエストについて判定したルールはありませんでした。",
  "requests.decisionOutcomeAutoApprove": "ルールにより承認",
  "requests.decisionOutcomeManualReview": "確認待ちに送付",
  "requests.decisionOutcomeDeny": "ルールにより拒否",
  "requests.denyReason": "拒否の理由: {{reasons}}",
  "requests.heldReason.titleDetails": "タイトルの詳細を取得できません",
  "requests.heldReason.notCollected": "このタイトルではまだ収集されていません",
  "requests.heldReason.libraryRecords": "ライブラリの記録を取得できません",
  "requests.heldReason.watchlist": "ウォッチリストが最新ではありません",
  "requests.heldReason.lists": "リストを取得できません",
  "requests.heldReason.storage": "空き容量が不明です",
  "requests.policyTagsLabel": "付けられるタグ",
  "requests.voteApprove": "承認",
  "requests.voteDeny": "拒否",
  "requests.voteManual": "確認",
  "requests.voteAbstain": "意見なし",
  "requests.voteNone": "投票なし",
  "requests.voteFailed": "実行に失敗",
  "requests.fallbackRuleManual": "ルールが人による確認を求めました。",
  "requests.fallbackHeld":
    "読み取る情報の一部が不明だったため、ルールが判定できませんでした。",
  "requests.fallbackError":
    "ルールの実行に失敗したため、リクエストは人に回されました。",
  "requests.fallbackErrorRules":
    "{{rules}} の実行に失敗したため、リクエストは人に回されました。",
  "requests.fallbackNoRuleMatched":
    "このリクエストに一致したルールはありません。",
  "requests.fallbackLibraryPermission":
    "リクエスト者の「リクエストの自動承認」権限により承認されました。",
  "requests.approvedLease": "保持期間",
  "requests.approvedLeaseKeepForever": "希望どおり無期限",
  "requests.approvedLeaseKeepRequested": "希望どおり {{count}} 日",
  "requests.approvedAudioLanguages": "音声言語",
  "requests.approvedTags": "タグ",
  "requests.approvedTagsHelp":
    "承認時にタイトルに適用されます。ルールが出力したものが入力済みです。管理者が設定 > タグで定義したタグを追加または削除できます。",
  "requests.approvedTagsNone": "タグは適用されません。",
  "requests.claimsShow": "保持",
  "requests.claimsHide": "保持を非表示",
  "requests.claimsEmpty": "このタイトルを保持しているものはありません。",
  "requests.claimExpiresAt": "{{date}} まで保持",
  "requests.claimDurationDays": "最初のインポートから {{count}} 日",
  "requests.claimReleasedReason": "解放済み: {{reason}}",
  "requests.claimStateDormant": "インポート待ち",
  "requests.claimStateActive": "保持中",
  "requests.claimStateExpired": "期限切れ",
  "requests.claimStateReleased": "解放済み",
  "requests.claimStateConverted": "置き換え済み",
  "requests.claimExtend": "延長",
  "requests.claimExtendTitle": "この保持を延長",
  "requests.claimExtendUntil": "保持の期限",
  "requests.claimMakePermanent": "恒久的に保持",
  "requests.claimRelease": "解放",
  "requests.claimReleaseTitle": "この保持を解放",
  "requests.claimReleaseReason": "理由",
  "requests.claimReleaseReasonPlaceholder": "この保持を解除する理由",
  "requests.claimReleaseReasonHelp":
    "理由は必須です。保持に対して記録されます。",
  "status.requestApprovedClaimFailed":
    "{{name}} を承認しましたが、保持されていません: {{error}}",
  "status.claimExtended": "保持を延長しました。",
  "status.claimMadePermanent": "タイトルを恒久的に保持するようになりました。",
  "status.claimReleased": "保持を解放しました。",
  "settings.refReqSectionInput": "— 判定中のリクエスト",
  "settings.refReqInputSchemaVersion":
    "このドキュメントの形式のバージョン。フィールドが追加されたときにのみ変わります",
  "settings.refReqInputEvaluationTime":
    "リクエストが評価された RFC3339 のタイムスタンプ",
  "settings.refReqSectionNow":
    "— 評価時点の時刻。リクエストの到着時刻に依存するルール向け",
  "settings.refReqNowWeekday": "UTC での曜日。英語の小文字（monday … sunday）",
  "settings.refReqNowHourUtc": "UTC での時刻（0〜23）",
  "settings.refReqSectionRequester":
    "— リクエストした人。これらのいずれかを読み取るマッチャーを保存するには、権限管理の権限が必要です",
  "settings.refReqRequesterUserId": "リクエストしたアカウントの識別子",
  "settings.refReqRequesterUsername": "リクエストしたアカウントのユーザー名",
  "settings.refReqRequesterAccountKind":
    "アカウントの作成方法: local、または ID プロバイダー経由の初回サインインで作成されたアカウントの場合は external_auto_provisioned",
  "settings.refReqRequesterAppPermissions":
    "アカウントが持つアプリケーション全体の権限",
  "settings.refReqRequesterLibraryPermissions":
    "リクエスト先のライブラリでアカウントが持つ権限",
  "settings.refReqRequesterLinkedProviders":
    "アカウントがリンクしているメディアサーバーと ID プロバイダー",
  "settings.refReqRequesterCreatedAt":
    "アカウントが作成された日時。Scryer が記録を始める前に作成されたアカウントでは absent",
  "settings.refReqRequesterLastLoginAt":
    "アカウントが最後にサインインした日時。Scryer にサインインの記録がない場合は absent",
  "settings.refReqRequesterAccountAgeDays":
    "アカウントが作成されてからの日数（整数）。作成日時が absent の場合は absent",
  "settings.refReqSectionLibrary": "— リクエストの対象のライブラリ",
  "settings.refReqLibraryId": "ライブラリの識別子",
  "settings.refReqLibraryName": "ライブラリの名前",
  "settings.refReqLibraryFacet":
    "ライブラリが保持するメディアの種類（movie、series、anime）",
  "settings.refReqLibraryIsDefault":
    "その種類のデフォルトのライブラリの場合に true",
  "settings.refReqSectionRequest": "— リクエストされた内容",
  "settings.refReqRequestOrigin":
    "リクエストの出所: manual、public_list、personal_list のいずれか",
  "settings.refReqRequestTitle": "リクエスト時点のタイトル",
  "settings.refReqRequestYear": "公開年（プロバイダーが把握している場合）",
  "settings.refReqRequestExternalIds":
    "プロバイダーの識別子。下記の input.request.external_ids を参照",
  "settings.refReqRequestQualityProfileId":
    "リクエスト者が選んだ品質プロファイルの識別子",
  "settings.refReqRequestQualityProfileName": "そのプロファイルの名前",
  "settings.refReqRequestMonitorType":
    "リクエスト者が求めたモニタリング。小文字で、スペース、ダッシュ、アンダースコアを除いたもの（allepisodes など）",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "詳細なモニタリングの選択で指定されたシーズン数",
  "settings.refReqRequestMonitorSelectionSeasons":
    "詳細なモニタリングの選択で指定されたシーズン番号（小さい順）。選択がない場合は null",
  "settings.refReqRequestLeaseForever":
    "リクエスト者がメディアの無期限の保持を求めた場合に true",
  "settings.refReqRequestLeaseDays":
    "リクエスト者が求めた保持日数。無期限を求めた場合は null",
  "settings.refReqRequestRequiredAudioLanguages":
    "リクエスト者がタイトルに必須とした音声言語。null はライブラリに従い、空のリストは要件なしを意味します",
  "settings.refReqRequestPreferredAudioLanguages":
    "リクエスト者が優先する音声言語（順序付き）。null はライブラリに従います",
  "settings.refReqRequestList":
    "リクエストを送信したリスト。下記の input.request.list を参照。手動のリクエストでは absent",
  "settings.refReqSectionExternalIds":
    "— input.request.external_ids のプロバイダー識別子",
  "settings.refReqSectionRequestList":
    "— リストのリクエストの元になったリスト（input.request.list）。手動のリクエストや、リストを読み取れなかった場合は absent",
  "settings.refReqRequestListSubscriptionId": "リストの識別子",
  "settings.refReqRequestListName":
    "リストの名前。名前が付くことのない個人リストでは absent",
  "settings.refReqRequestListScope": "public または personal",
  "settings.refReqRequestListMode":
    "リストが項目をどう扱うか: add、hold、request、discover のいずれか",
  "settings.refReqRequestListProvider": "リストのプロバイダー",
  "settings.refReqRequestListOwnerIsRequester":
    "リストの所有者がリクエスト者の場合に true",
  "settings.refReqRequestListOwnerListPolicy":
    "所有者のリストのポリシー: auto、approval、none のいずれか。保存されていない場合は approval",
  "settings.refReqRequestListRank":
    "リスト上での項目の順位。リストが順位を付けていない場合は absent",
  "settings.refReqRequestListIsWatchlist":
    "リストが、リンク済みアカウントの所有者自身の「後で見る」リストの場合に true",
  "settings.refReqRequestListSourceType":
    "プロバイダーでのリストの種類（小文字、watchlist、plantowatch、list など）",
  "settings.refReqExternalIdsTmdb":
    "TMDB の識別子（プロバイダーが持っている場合）",
  "settings.refReqExternalIdsImdb":
    "IMDb の識別子（プロバイダーが持っている場合）",
  "settings.refReqExternalIdsTvdb":
    "TVDB の識別子（プロバイダーが持っている場合）",
  "settings.refReqSectionFacts":
    "— メディアとこのリクエスト者の履歴について Scryer が把握している内容。Scryer が観測できなかったファクトは存在せず、存在しないファクトを読み取るとリクエストは人の確認のために保留されます",
  "settings.refReqFactsAgeRating": "レーティングが示す最低年齢",
  "settings.refReqFactsCertifications":
    "メタデータにあるすべてのレーティング。下記の input.facts.certifications[] を参照",
  "settings.refReqFactsCertificationLabel":
    "米国のレーティングのラベル（G、PG、PG-13、R など）",
  "settings.refReqFactsCertificationRank":
    "そのラベルを数値にしたもの（低い順）。ラベルを列挙する代わりに比較できます",
  "settings.refReqFactsCommonsenseRecommended":
    "Common Sense Media がその年齢層にタイトルを推奨しているかどうか",
  "settings.refReqFactsGenres": "タイトルのジャンル名",
  "settings.refReqFactsCanonicalTagKeys": "タイトルの Scryer の正規タグキー",
  "settings.refReqFactsThemes": "タイトルのテーマ名",
  "settings.refReqFactsIsAdult":
    "メタデータでタイトルが成人向けとされているかどうか",
  "settings.refReqFactsRating": "メタデータの総合評価",
  "settings.refReqFactsRatingsBySource":
    "同じ評価を、評価したソースごとにまとめたもの",
  "settings.refReqFactsTmdbVoteAverage": "TMDB の平均評価",
  "settings.refReqFactsTmdbVoteCount": "その平均の元になった投票数",
  "settings.refReqFactsPopularity": "プロバイダーの人気スコア",
  "settings.refReqFactsRuntimeMinutes": "再生時間（分）",
  "settings.refReqFactsOriginalLanguage": "原語のコード",
  "settings.refReqFactsCountry": "製作国",
  "settings.refReqFactsNetwork": "放送したネットワーク",
  "settings.refReqFactsStudio": "制作したスタジオ",
  "settings.refReqFactsContentStatus":
    "プロバイダーのコンテンツの状態（Continuing、Ended など）",
  "settings.refReqFactsReleaseDate": "公開日（映画）",
  "settings.refReqFactsFirstAired": "初回放送日（シリーズ）",
  "settings.refReqFactsReleaseAgeDays": "公開または初回放送からの日数",
  "settings.refReqFactsAwardCount": "メタデータに記録された受賞数",
  "settings.refReqFactsQualityProfileTiers":
    "リクエスト者が選んだ品質プロファイルのティア名",
  "settings.refReqFactsQualityProfileMaxResolution":
    "そのプロファイルが許可する最大の垂直解像度（ピクセル）",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "そのプロファイルが最初の取得後もアップグレードを続けるかどうか",
  "settings.refReqFactsExistsInLibraryIds":
    "すでにこのタイトルを保持しているライブラリ",
  "settings.refReqFactsPreviousRequestCount":
    "これまでにこのタイトルがリクエストされた回数",
  "settings.refReqFactsPreviouslyDenied":
    "それらの以前のリクエストのいずれかが拒否されたかどうか",
  "settings.refReqFactsPreviouslyApproved":
    "それらの以前のリクエストのいずれかが承認されたかどうか",
  "settings.refReqFactsPendingRequestCount":
    "このリクエスト者のリクエストのうち、まだ待機中の件数",
  "settings.refReqFactsApprovedLast30d":
    "このリクエスト者のリクエストのうち、直近 30 日間に承認された件数",
  "settings.refReqFactsDeniedLast30d": "直近 30 日間に拒否された件数",
  "settings.refReqFactsTotalApproved":
    "このリクエスト者のリクエストがこれまでに承認された件数",
  "settings.refReqFactsActiveLeaseCount":
    "このリクエスト者が現在リースを持っているタイトルの数",
  "settings.refReqFactsDaysSinceLastRequest":
    "このリクエスト者が最後に何かをリクエストしてからの日数",
  "settings.refReqFactsLibraryTitleCount":
    "対象のライブラリが保持しているタイトルの数",
  "settings.refReqFactsSeasonCount": "シリーズのシーズン数（シリーズの場合）",
  "settings.refReqFactsEpisodeCount":
    "シリーズの通常エピソード数（シリーズの場合）",
  "settings.refReqFactsAiredEpisodeCount":
    "それらのエピソードのうち、評価日までに放送されたものの数",
  "settings.refReqFactsUnairedEpisodeCount":
    "それらのエピソードのうち、まだ放送されていないものの数",
  "settings.refReqFactsNextEpisodeAirDate": "次のエピソードの放送日",
  "settings.refReqFactsTheatricalReleaseDate": "劇場公開日（映画の場合）",
  "settings.refReqFactsDigitalReleaseDate": "デジタル配信日（映画の場合）",
  "settings.refReqFactsPhysicalReleaseDate":
    "パッケージ（ディスク）発売日（映画の場合）",
  "settings.refReqFactsHomeReleaseAvailable":
    "映画がデジタルまたはディスクで出ているかどうか",
  "settings.refReqFactsDaysUntilRelease": "映画の最初の公開までの日数",
  "settings.refReqFactsOtherRequesterCount":
    "このタイトルをリクエストした他のメンバーの数",
  "settings.refReqFactsPendingByOtherRequester":
    "このタイトルに対する他のメンバーのリクエストが待機中かどうか",
  "settings.refReqFactsOnRequesterWatchlist":
    "タイトルがリクエスト者自身のウォッチリストにあるかどうか",
  "settings.refReqFactsRequesterWatchlistDays":
    "タイトルがリクエスト者のウォッチリストに入っている期間",
  "settings.refReqFactsListExcluded":
    "リストの除外設定がこのタイトルに該当するかどうか",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "このリクエスト者のリクエストによって対象のライブラリに追加されたタイトルの数",
  "settings.refReqFactsStorageRootId": "タイトルが保存されるルートフォルダー",
  "settings.refReqFactsStorageAvailableBytes": "そのルートの空き容量（バイト）",
  "settings.refReqFactsStorageTotalBytes":
    "そのルートのファイルシステムの総容量（バイト）",
  "settings.refReqFactsStorageAvailablePercent": "そのルートの空き容量（割合）",
  "settings.refReqSectionCertifications":
    "— input.facts.certifications のレーティングごとの項目",
  "settings.refReqCertCountry": "レーティングを発行した国",
  "settings.refReqCertValue": "レーティングそのもの（PG-13 など）",
  "settings.refReqCertSource": "レーティングの出所",
  "settings.refReqSectionObservations":
    "— 同じファクトの完全な観測情報。absent と unknown を区別したい場合や、理由を読みたいルール向けです。ここでファクトを読み取ると、そのファクトは自動保留の対象外になります。3 値の答えへの対応はルール側の責任になります。",
  "settings.refReqObsStatus":
    "known、absent、unknown のいずれか。absent はソースが応答し、値がないことを意味します。unknown は Scryer が確認できなかったことを意味します。value を読む前にこれを確認してください。不明なファクトが false、0、空文字列に変換されることはありません。",
  "settings.refReqObsObservedAt":
    "ソースが時刻を記録している場合の、値が観測された日時",
  "settings.refReqObsReason":
    "ファクトが不明な理由、または absent のファクトに値がない理由を説明する安定したマシンコード",
  "settings.refReqSectionObsCertifications":
    "— input.observations.certifications.value のレーティングごとの項目",
  "settings.refReqFactsAgeRatingValue":
    "レーティングが示す最低年齢。メタデータが示さない場合は理由 no_age_rating で absent",
  "settings.refReqFactsCertificationsValue":
    "レーティングごとに 1 項目。下記の input.observations.certifications.value[] を参照",
  "settings.refReqFactsCertificationLabelValue":
    "米国のレーティングのラベル。メタデータに米国のレーティングがない場合は absent",
  "settings.refReqFactsCertificationRankValue":
    "そのラベルを数値にしたもの（低い順）。Scryer が順位付けしないラベルの場合は absent",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "Common Sense Media がその年齢層にタイトルを推奨している場合に true",
  "settings.refReqFactsGenresValue":
    "ジャンル名（重複除去済み）。メタデータに何もない場合は空のリスト",
  "settings.refReqFactsCanonicalTagKeysValue": "正規タグキー（重複除去済み）",
  "settings.refReqFactsThemesValue": "テーマ名（重複除去済み）",
  "settings.refReqFactsIsAdultValue":
    "メタデータでタイトルが成人向けとされている場合に true",
  "settings.refReqFactsRatingValue": "総合評価（数値）",
  "settings.refReqFactsRatingsBySourceValue":
    "ソース名をキーとし、各値がそのソースの評価であるオブジェクト",
  "settings.refReqFactsTmdbVoteAverageValue": "TMDB の平均評価（数値）",
  "settings.refReqFactsTmdbVoteCountValue": "その平均の元になった投票数",
  "settings.refReqFactsPopularityValue": "人気スコア（数値）",
  "settings.refReqFactsRuntimeMinutesValue": "再生時間（分、整数）",
  "settings.refReqFactsOriginalLanguageValue": "原語（コード）",
  "settings.refReqFactsCountryValue": "製作国",
  "settings.refReqFactsNetworkValue": "ネットワークの名前",
  "settings.refReqFactsStudioValue": "スタジオの名前",
  "settings.refReqFactsContentStatusValue":
    "プロバイダーのコンテンツの状態の文字列",
  "settings.refReqFactsReleaseDateValue":
    "ソースが報告する公開日（RFC3339 または YYYY-MM-DD）",
  "settings.refReqFactsFirstAiredValue":
    "ソースが報告する初回放送日（RFC3339 または YYYY-MM-DD）",
  "settings.refReqFactsReleaseAgeDaysValue":
    "公開または初回放送からの日数（整数）",
  "settings.refReqFactsAwardCountValue":
    "記録されている受賞数。受賞がない場合は確定した 0",
  "settings.refReqFactsAwards":
    "タイトルが受賞したすべての賞。下記の input.facts.awards[] を参照",
  "settings.refReqFactsAwardsValue":
    "受賞ごとに 1 項目。受賞がない場合は確定した空のリスト。下記の input.observations.awards.value[] を参照",
  "settings.refReqSectionAwards": "— input.facts.awards の受賞ごとの項目",
  "settings.refReqSectionObsAwards":
    "— input.observations.awards.value の受賞ごとの項目",
  "settings.refReqAwardName": "賞の名前",
  "settings.refReqAwardId": "賞の Wikidata ID（Q102427 など）",
  "settings.refReqAwardYear": "受賞した年（判明している場合）",
  "settings.refReqAwardRecipient":
    "受賞者: タイトル自体、またはタイトルで受賞した人物",
  "settings.refReqAwardRecipientId": "受賞者の Wikidata ID",
  "settings.refReqAwardGivenTo":
    "タイトルが受賞した場合は work、人物がタイトルで受賞した場合は person",
  "settings.refReqFactsQualityProfileTiersValue":
    "選択したプロファイルのティア名（プロファイルの順序）",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "プロファイルが許可する最大の垂直解像度（ピクセル）",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "プロファイルが最初の取得後もアップグレードを続ける場合に true",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "すでにタイトルを保持しているライブラリの識別子。ない場合は空のリスト",
  "settings.refReqFactsPreviousRequestCountValue":
    "このタイトルに対する、すべてのリクエスト者による以前のリクエストの件数",
  "settings.refReqFactsPreviouslyDeniedValue":
    "それらの以前のリクエストのいずれかが拒否された場合に true",
  "settings.refReqFactsPreviouslyApprovedValue":
    "それらの以前のリクエストのいずれかが承認された場合に true",
  "settings.refReqFactsPendingRequestCountValue":
    "このリクエスト者のリクエストのうち、まだ判定を待っている件数",
  "settings.refReqFactsApprovedLast30dValue":
    "評価時刻を基準とした、直近 30 日間の承認件数",
  "settings.refReqFactsDeniedLast30dValue":
    "評価時刻を基準とした、直近 30 日間の拒否件数",
  "settings.refReqFactsTotalApprovedValue":
    "このリクエスト者のリクエストがこれまでに承認された件数",
  "settings.refReqFactsActiveLeaseCountValue":
    "このリクエスト者が現在リースを持っているタイトルの数（dormant のリースを含む）",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "リクエスト者の前回のリクエストからの日数（整数）。初めてのリクエストの場合は理由 no_previous_request で absent",
  "settings.refReqFactsLibraryTitleCountValue": "対象のライブラリのタイトル数",
  "settings.refReqFactsSeasonCountValue":
    "シーズン数。映画では理由 not_a_series で absent、リクエストにシリーズの構成情報がない場合は理由 metadata_unavailable で不明",
  "settings.refReqFactsEpisodeCountValue":
    "通常エピソード数。absent と不明の条件は season_count と同じ",
  "settings.refReqFactsAiredEpisodeCountValue":
    "リクエスト時点で放送済みのエピソードに、評価日以前に予定されているものを加えた数",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count から aired_episode_count を引いた数（0 未満にはなりません）",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "評価日より後の最初のエピソードの日付（YYYY-MM-DD）。予定がない場合は理由 no_scheduled_episode で absent",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "YYYY-MM-DD。ない場合は理由 no_theatrical_release_date、シリーズでは理由 not_a_movie で absent。日付が収集されていない場合は理由 not_yet_collected または metadata_unavailable で不明",
  "settings.refReqFactsDigitalReleaseDateValue":
    "YYYY-MM-DD。ない場合は理由 no_digital_release_date で absent。それ以外は theatrical_release_date と同じ",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "YYYY-MM-DD。ない場合は理由 no_physical_release_date で absent。それ以外は theatrical_release_date と同じ",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "デジタルまたはパッケージの日付が評価日以前の場合に true",
  "settings.refReqFactsDaysUntilReleaseValue":
    "判明している最も早い日付までの日数（整数）。公開済みの場合は理由 already_released、日付が判明していない場合は no_release_date で absent",
  "settings.refReqFactsOtherRequesterCountValue":
    "他のリクエスト者の数（重複除去済み）。Scryer がリクエストを読み取れなかった場合は理由 catalog_unavailable で不明",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "他のメンバーのリクエストがまだ判定を待っている場合に true。不明の条件は other_requester_count と同じ",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "リクエスト者がリンクした同期済みのウォッチリストにタイトルがある場合に true。何もリンクしていない場合は理由 no_watchlist_linked で absent。リストが信頼できない場合は理由 watchlist_not_synced、watchlist_stale、list_store_unreadable で不明",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "そこに最初に現れてからの日数（整数）。ウォッチリストにない場合は理由 not_on_a_watchlist で absent。それ以外は on_requester_watchlist と同じ",
  "settings.refReqFactsListExcludedValue":
    "すべてのリスト、またはこのリクエストの元になったリストに対する除外設定がタイトルを指定している場合に true。読み取れなかった場合は理由 list_exclusions_unavailable で不明",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "このリクエスト者のリクエストから作成された、対象のライブラリのタイトル数。数えられなかった場合は理由 requester_titles_unavailable で不明",
  "settings.refReqFactsStorageRootIdValue":
    "ライブラリのデフォルトのルート、または最初のルートの識別子。ライブラリにルートがない場合は理由 storage_root_unavailable で不明",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Scryer が最後にルートを測定した時点の空きバイト数で、最大 10 分前のものです。observed_at が日時を示します。0 にはならず、理由 storage_not_sampled、storage_sample_stale、storage_capacity_unavailable で不明になります",
  "settings.refReqFactsStorageTotalBytesValue":
    "同じ測定による総バイト数。不明の条件は storage_available_bytes と同じ",
  "settings.refReqFactsStorageAvailablePercentValue":
    "同じ測定による、空きバイト数に 100 を掛けて総バイト数で割った値。不明の条件は storage_available_bytes と同じ",
  "settings.titleTags": "タグ",
  "settings.titleTagsExisting": "定義済みのタグ",
  "settings.titleTagsHelp":
    "ここで定義したタグだけがタイトルに適用できます。名前を変更すると、そのタグを持つすべてのタイトルと遅延プロファイルが書き換えられ、削除するとすべてのタイトルから外れます。",
  "settings.titleTagsNone": "タグはまだ定義されていません。",
  "settings.titleTagsLoadError": "タグを読み込めませんでした。",
  "settings.titleTagLabelLabel": "ラベル",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp":
    "小文字にし、余分な空白を取り除いて保存します。最大64文字です。",
  "settings.titleTagDescriptionLabel": "説明",
  "settings.titleTagDescriptionPlaceholder": "このタグの用途（任意）",
  "settings.titleTagTitleCount": "タイトル数",
  "settings.titleTagCreate": "タグを定義",
  "settings.titleTagCreateNew": "新しいタグを定義",
  "settings.titleTagEdit": "タグを編集",
  "settings.titleTagSaved": "タグを保存しました。",
  "settings.titleTagSaveError": "タグを保存できませんでした。",
  "settings.titleTagDeleteError": "タグを削除できませんでした。",
  "settings.titleTagDeleted":
    "{{count}} 件のタイトルから {{label}} を削除しました。",
  "settings.titleTagDeleteConfirmTitle": "タグを削除",
  "settings.titleTagDeleteConfirm":
    "{{label}} は {{count}} 件のタイトルに付いています。削除するとそのすべてと、これで絞り込む遅延プロファイルからも外れます。このタグを指定したルールは一致しなくなります。",
  "settings.titleTagLabelRequired": "タグのラベルを入力してください。",
  "settings.titleTagLabelReserved":
    "ラベルを scryer: で始めることはできません。この接頭辞は Scryer 自身が書き込む設定用に予約されています。",
  "settings.titleTagLabelTooLong": "ラベルは64文字までです。",
  "settings.titleTagLabelInvalid": "ラベルに制御文字は使えません。",
  "settings.titleTagRenameSummary":
    "{{label}} に名前を変更しました。タイトル {{titles}} 件、シリーズ映画 {{seriesMovies}} 件、遅延プロファイル {{delayProfiles}} 件を書き換えました。",
  "settings.titleTagRenameWarning":
    "ルールのソースは書き換えられないため、{{count}} 件のルール参照が今も古いラベル {{label}} を指しており、一致しなくなります: {{references}}。",
  "settings.titleTagReferenceLifecycleRuleSets":
    "ライフサイクルルールセット {{count}} 件",
  "settings.titleTagReferenceReleaseRuleSets":
    "リリースルールセット {{count}} 件",
  "settings.titleTagReferenceManagedTagFilters":
    "管理対象タグフィルター {{count}} 件",
  "settings.titleTagReferenceRequestRuleSets":
    "リクエストルールセット {{count}} 件",
  "title.tagsLabel": "タグ",
  "title.tagsNone": "タグなし",
  "title.tagsAdd": "タグを追加…",
  "title.tagsRemove": "{{label}} を外す",
  "title.tagsEmptyRegistry":
    "タグはまだ定義されていません。管理者が設定 > タグで定義します。",
  "title.bulkAddTags": "タグを追加",
  "title.bulkAddedQualityProfiles": "追加の品質プロファイル",
  "title.bulkQualityProfileSkipped":
    "{{count}} 件のタイトルは変更されませんでした: {{reason}}",
  "title.bulkQualityProfileSkippedOther":
    "この変更はそれらには適用されません。",
  "title.bulkRemoveTags": "タグを外す",
  "title.catalogFilters.themes": "テーマ",
  "title.catalogFilters.selectThemes": "テーマを選択...",
  "title.catalogFilters.userTags": "タグ",
  "title.catalogFilters.selectUserTags": "タグを選択...",
  "title.catalogFilters.incompleteFiles": "欠落または一部のみ",
  "title.catalogFilters.onDiskFiles": "完了または要確認",
  "title.catalogFilters.presenceMissing": "欠落",
  "title.catalogFilters.presenceMissingHint": "ディスク上に何もありません。",
  "title.catalogFilters.presencePartial": "一部のみ",
  "title.catalogFilters.presencePartialHint":
    "ディスク上にファイルが一部あり、放送済みでファイルのないモニタリング中のエピソードもあります。映画は 1 つのファイルしか持たないため、一部のみになることはありません。",
  "title.catalogFilters.presenceComplete": "完了",
  "title.catalogFilters.presenceCompleteHint":
    "モニタリング中のものがすべてディスク上にあります。放送済みのモニタリング中のエピソードすべてにファイルがあるか、映画自体のファイルがあります。",
  "title.catalogFilters.needsAttention": "要確認",
  "title.catalogFilters.needsAttentionHint":
    "スキャンに失敗したか確認が必要なファイルがあるため、使用する前に確認が必要です。",
  "settings.titleTagSeriesMovieCount": "シリーズ映画",
  "settings.lifecycleActionAddTags": "タグを追加",
  "settings.lifecycleActionRemoveTags": "タグを削除",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "削除対象としてタグ付け",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    "注意: このテンプレートはタイトルとそのファイルを削除します。「remove」タグが付いたものに 1 週間の猶予の後に一致するため、タイトルに手動でタグを付けることだけがきっかけになり、1 週間以内にタグを外せば削除は取り消されます。まず設定 > タグで「remove」を定義してください。",
  "settings.lifecycleTemplateFlagForReviewTitle": "確認用にフラグ",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "1 年以上前にインポートされたものに needs-review タグを追加し、人が扱いを判断できるようにします。何も削除されません。",
  "mediaFile.allInfo": "情報",
  "mediaFile.noAnalysis":
    "このファイルのネイティブ解析はまだ記録されていません。",
  "mediaInfo.sectionFile": "ファイル",
  "mediaInfo.sectionVideo": "映像",
  "mediaInfo.sectionAudio": "音声トラック",
  "mediaInfo.sectionSubtitles": "字幕トラック",
  "mediaInfo.sectionCaptions": "クローズドキャプション",
  "mediaInfo.sectionRelease": "リリース",
  "mediaInfo.sectionChapters": "チャプター",
  "mediaInfo.sectionAttachments": "添付ファイル",
  "mediaInfo.path": "パス",
  "mediaInfo.size": "サイズ",
  "mediaInfo.container": "コンテナ",
  "mediaInfo.duration": "長さ",
  "mediaInfo.chapterCount": "チャプター",
  "mediaInfo.scanStatus": "スキャンの状態",
  "mediaInfo.role": "役割",
  "mediaInfo.added": "追加日時",
  "mediaInfo.originalPath": "元のパス",
  "mediaInfo.releaseHash": "リリースハッシュ",
  "mediaInfo.resolution": "解像度",
  "mediaInfo.videoCodec": "コーデック",
  "mediaInfo.profile": "プロファイル",
  "mediaInfo.bitDepth": "ビット深度",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "フレームレート",
  "mediaInfo.videoBitrate": "映像ビットレート",
  "mediaInfo.pixelFormat": "ピクセルフォーマット",
  "mediaInfo.fieldOrder": "フィールドオーダー",
  "mediaInfo.aspectRatio": "アスペクト比",
  "mediaInfo.rotation": "回転",
  "mediaInfo.color": "色域 / 伝達特性 / マトリックス",
  "mediaInfo.contentLight": "コンテンツ輝度 MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "マスタリングディスプレイの輝度",
  "mediaInfo.dolbyVision": "Dolby Vision プロファイル",
  "mediaInfo.sceneName": "シーン名",
  "mediaInfo.releaseGroup": "リリースグループ",
  "mediaInfo.sourceType": "ソース",
  "mediaInfo.parsedResolution": "解析した解像度",
  "mediaInfo.parsedVideoCodec": "解析した映像コーデック",
  "mediaInfo.parsedAudioCodec": "解析した音声コーデック",
  "mediaInfo.edition": "エディション",
  "mediaInfo.indexer": "インデクサー",
  "mediaInfo.grabbedTitle": "取得したリリース",
  "mediaInfo.grabbedAt": "取得日時",
  "mediaInfo.acquisitionScore": "取得スコア",
  "mediaInfo.sectionReleaseListing": "リリースの掲載情報",
  "mediaInfo.listingPublishedAt": "公開日時",
  "mediaInfo.listingAgeAtGrab": "取得時の経過日数",
  "mediaInfo.listingAgeDay": "{{count}} 日",
  "mediaInfo.listingAgeDays": "{{count}} 日",
  "mediaInfo.listingThumbsUp": "高評価",
  "mediaInfo.listingThumbsDown": "低評価",
  "mediaInfo.listingPasswordProtected": "パスワード保護",
  "mediaInfo.listingIndexerLanguages": "インデクサーの言語",
  "mediaInfo.listingCapturedAt": "記録日時",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "言語",
  "mediaInfo.colCodec": "コーデック",
  "mediaInfo.colProfile": "プロファイル",
  "mediaInfo.colChannels": "チャンネル",
  "mediaInfo.colBitrate": "ビットレート",
  "mediaInfo.colSampleRate": "サンプルレート",
  "mediaInfo.colSampleDepth": "サンプル深度",
  "mediaInfo.colRoles": "役割",
  "mediaInfo.colName": "名前",
  "mediaInfo.inferredLanguageFootnote":
    "トラックに言語フィールドがないため、トラック名から推定しました。",
  "mediaInfo.colForced": "強制",
  "mediaInfo.colDefault": "デフォルト",
  "mediaInfo.colStart": "開始",
  "mediaInfo.colEnd": "終了",
  "mediaInfo.colTitle": "タイトル",
  "mediaInfo.colType": "種類",
  "mediaInfo.colSize": "サイズ",
  "mediaInfo.roleDefault": "デフォルト",
  "mediaInfo.roleForced": "強制",
  "mediaInfo.roleOriginal": "オリジナル",
  "nav.lists": "リスト",
  "lists.commandDescription":
    "公開リストやチャートをフォローし、タイトルを自動で追加します。",
  "lists.tab.public": "公開リスト",
  "lists.tab.exclusions": "除外",
  "lists.exclusions.commandDescription":
    "どのリストからも追加されないタイトル。",
  "lists.action.retry": "再試行",
  "lists.action.syncAll": "すべて同期",
  "lists.action.syncNow": "今すぐ同期",
  "lists.action.unfollow": "フォロー解除",
  "lists.url.label": "URL でリストをフォロー",
  "lists.url.placeholder": "リストまたはチャートの URL を貼り付け",
  "lists.url.submit": "リストを確認",
  "lists.url.help": "対応プロバイダーのリストのアドレスを貼り付けてください。",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "このアドレスは Scryer でフォローできません。対応リストは下のプロバイダーカタログを確認してください。",
  "lists.followed.heading": "フォロー中のリスト",
  "lists.followed.empty": "フォロー中の公開リストはまだありません。",
  "lists.followed.emptyManager":
    "公開リストはまだありません。下の「リストを探す」から選ぶか、そこで「カスタム」を選んでリストの URL を貼り付けてください。",
  "lists.followed.emptyPersonal":
    "個人リストはまだありません。下の自分のアカウントからリストをフォローしてください。",
  "lists.table.list": "リスト",
  "lists.table.coverage": "カバー率",
  "lists.table.mode": "モード",
  "lists.table.lastSync": "最終同期",
  "lists.table.neverSynced": "未同期",
  "lists.catalog.heading": "リストを探す",
  "lists.catalog.providers": "リストプロバイダー",
  "lists.catalog.empty": "リストプロバイダーがインストールされていません。",
  "lists.catalog.follow": "フォロー",
  "lists.catalog.followed": "フォロー中",
  "lists.catalog.every": "{{interval}}ごとに同期",
  "lists.catalog.auth.memberAccount": "メンバーアカウント",
  "lists.catalog.auth.serverKey": "サーバー API キー",
  "lists.interval.minutes": "{{count}} 分",
  "lists.interval.hours": "{{count}} 時間",
  "lists.interval.days": "{{count}} 日",
  "lists.kind.movie": "映画",
  "lists.kind.series": "シリーズ",
  "lists.kind.anime": "アニメ",
  "lists.mode.add": "追加",
  "lists.mode.hold": "承認待ちにする",
  "lists.mode.request": "リクエスト",
  "lists.mode.discover": "ディスカバーにのみ表示",
  "lists.modeHelp.add":
    "新しいタイトルを種類ごとに選んだ監視設定で追加します。監視対象のタイトルは検索され、監視対象外のタイトルは検索されません。",
  "lists.modeHelp.hold":
    "新しいタイトルごとに保留中のリクエストを作成し、承認を待ちます。",
  "lists.modeHelp.request": "メンバーとして新しいタイトルをリクエストします。",
  "lists.modeHelp.discover":
    "リストのタイトルを記録するだけで、何も追加しません。",
  "lists.mode.discoverUnavailable":
    "リストがディスカバーに表示されるようになると利用できます。",
  "lists.onLeave.keep": "タイトルを残す",
  "lists.onLeave.log": "記録する",
  "lists.onLeave.unmonitor": "監視を解除する",
  "lists.onLeave.tag": "タグを付ける",
  "lists.syncState.ok": "同期済み",
  "lists.syncState.new": "未同期",
  "lists.syncState.waiting": "同期待ち",
  "lists.syncState.fail": "同期に失敗",
  "lists.syncState.off": "一時停止",
  "lists.membershipState.inLibrary": "ライブラリにあり",
  "lists.membershipState.added": "追加済み",
  "lists.membershipState.requested": "リクエスト済み",
  "lists.membershipState.held": "承認待ち",
  "lists.membershipState.rejected": "却下",
  "lists.membershipState.filtered": "フィルター済み",
  "lists.membershipState.excluded": "除外",
  "lists.membershipState.unresolved": "一致なし",
  "lists.membershipState.blockedPermission": "権限なし",
  "lists.membershipState.discover": "ディスカバーのみ",
  "lists.membershipState.pending": "待機中",
  "lists.reason.mediaTypeNotIncluded":
    "このリストは、この種類のタイトルを保持するように設定されていません。",
  "lists.reason.noRoute":
    "この種類のタイトル用のライブラリが選択されていません。",
  "lists.reason.duplicateTarget": "このリストの別の項目が同じタイトルです。",
  "lists.reason.specials": "このリストではスペシャルを保持しません。",
  "lists.reason.filler": "フィラーの設定により除外されました。",
  "lists.reason.recap": "総集編の設定により除外されました。",
  "lists.reason.rating": "評価が最低値を下回っています。",
  "lists.reason.missingRating": "最低値と比較する評価がありません。",
  "lists.reason.genre":
    "このリストが除外するジャンルまたはテーマを含んでいます。",
  "lists.reason.missingGenre":
    "ジャンルがまだ不明のため、ジャンルのフィルターを通過できません。",
  "lists.reason.adult": "このリストが除外する成人向けタイトルです。",
  "lists.reason.missingAdult":
    "成人向けタイトルかどうかがまだ不明のため、成人向けのフィルターを通過できません。",
  "lists.reason.releaseYear": "公開年が範囲外です。",
  "lists.reason.missingReleaseYear": "公開年が不明です。",
  "lists.reason.format": "このリストが保持する形式ではありません。",
  "lists.reason.language": "原語がこのリストの保持する言語ではありません。",
  "lists.reason.missingLanguage": "原語が不明です。",
  "lists.reason.streamingService":
    "利用中のストリーミングサービスのいずれかで配信されています。",
  "lists.reason.unreleased": "まだ公開されていません。",
  "lists.reason.missingReleaseDate": "公開日が不明です。",
  "lists.reason.directorCredit": "監督としてのクレジットではありません。",
  "lists.reason.sequelWithoutBase": "ライブラリにないタイトルの続編です。",
  "lists.reason.ambiguousSeriesMovie":
    "シリーズの複数の映画のいずれかである可能性があるため、照合されませんでした。",
  "lists.reason.notPermitted":
    "リストの所有者には、これを追加またはリクエストする権限がありません。",
  "lists.reason.refused": "追加が拒否されました。",
  "lists.reason.notFound": "追加時に見つかりませんでした。",
  "lists.reason.actionFailed": "追加に失敗しました。次回の同期で再試行します。",
  "lists.reason.requestRejected": "このリクエストは却下されました。",
  "lists.runOutcome.succeeded": "成功",
  "lists.runOutcome.failed": "失敗",
  "lists.runOutcome.skipped": "スキップ",
  "lists.counts.inLibrary": "ライブラリにあり",
  "lists.counts.added": "追加済み",
  "lists.counts.requested": "リクエスト済み",
  "lists.counts.held": "保留",
  "lists.counts.filtered": "フィルター済み",
  "lists.counts.excluded": "除外",
  "lists.counts.unresolved": "一致なし",
  "lists.counts.empty": "まだ何も同期されていません",
  "lists.follow.title": "リストをフォロー",
  "lists.follow.editTitle": "リストを編集",
  "lists.follow.submit": "リストをフォロー",
  "lists.follow.sourceHeading": "リストの詳細",
  "lists.follow.order": "リストの並び順",
  "lists.follow.orderHint": "タイトルはこの順序でリストから読み込まれます。",
  "lists.follow.orderUnset": "既定の順序",
  "lists.follow.order.rank": "リスト独自の順位",
  "lists.follow.order.added": "追加日",
  "lists.follow.order.released": "公開日",
  "lists.follow.name": "名前",
  "lists.follow.kinds": "対象",
  "lists.follow.modeHeading": "新しいタイトルが載ったとき",
  "lists.follow.routesHeading": "タイトルの追加先",
  "lists.follow.filtersHeading": "フィルター",
  "lists.follow.syncHeading": "同期",
  "lists.follow.maxPerSync": "1 回の同期での最大タイトル数",
  "lists.follow.maxPerSyncPlaceholder": "上限なし",
  "lists.follow.onLeave": "タイトルがリストから外れたとき",
  "lists.follow.problem.name": "リストに名前を付けてください。",
  "lists.follow.problem.kinds":
    "少なくとも 1 種類のタイトルを対象にしてください。",
  "lists.follow.problem.mode": "新しいタイトルの扱いを選んでください。",
  "lists.follow.problem.route": "対象の種類ごとにライブラリを選んでください。",
  "lists.follow.problem.maxPerSync": "上限は 1 以上にしてください。",
  "lists.follow.problem.params": "必須のリスト詳細を入力してください。",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary":
    "この種類のタイトルを管理できるライブラリがありません。",
  "lists.filter.rating": "最低評価",
  "lists.filter.ratings": "評価",
  "lists.filter.all": "すべて",
  "lists.filter.any": "少なくとも 1 つ",
  "lists.filter.match": "評価の最低値に一致",
  "lists.filter.canonical": "除外するジャンル/テーマ",
  "lists.filter.searchCanonical": "ジャンルとテーマを検索…",
  "lists.filter.vocabularyError": "正規のジャンルとテーマを利用できません。",
  "lists.filter.retry": "再試行",
  "lists.filter.unavailable": "利用不可: {{label}}",
  "lists.filter.unresolved": "修正が必要: {{label}}",
  "lists.filter.excludeAdult": "成人向けタイトルを除外",
  "lists.filter.excludeAdultHelp":
    "成人向けとされているタイトルを除外します。詳細がまだ不明なタイトルは、判明するまで除外されます。",
  "title.tagsCreateSelect": "「{{label}}」を作成して選択",
  "title.tagsSearch": "タグを検索または作成…",
  "lists.filter.ratingScale": "評価の出典",
  "lists.filter.ratingPlaceholder": "指定なし",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "公開年",
  "lists.filter.yearFrom": "開始",
  "lists.filter.yearTo": "終了",
  "lists.filter.excludeGenres": "除外するジャンル",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
  "lists.filter.languages": "原語",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "公開済みのタイトルのみ",
  "lists.filter.releasedOnlyHelp":
    "未公開のタイトルをスキップします。同期のたびに再確認されます。",
  "lists.preview.heading": "プレビュー",
  "lists.preview.nextSyncHeading": "次回の同期で追加されるもの",
  "lists.preview.run": "プレビュー",
  "lists.preview.failed": "このリストをプレビューできませんでした。",
  "lists.preview.total": "リスト内",
  "lists.preview.inLibrary": "ライブラリにあり",
  "lists.preview.wouldAdd": "追加予定",
  "lists.preview.filtered": "フィルター済み",
  "lists.preview.excluded": "除外",
  "lists.preview.unresolved": "一致なし",
  "lists.preview.unresolvedHelp":
    "{{count}} 件のタイトルはまだ一致していません。同期のたびに再試行されます。",
  "lists.preview.wouldAddHeading": "次回の同期で追加されるタイトル",
  "lists.preview.nothingToAdd": "今のところ追加するものはありません。",
  "lists.detail.coverage": "カバー率",
  "lists.detail.settings": "設定",
  "lists.detail.interval": "スケジュール",
  "lists.detail.nextSync": "次回の同期",
  "lists.detail.noCap": "上限なし",
  "lists.detail.openAtProvider": "プロバイダーで開く",
  "lists.detail.pausedUntil":
    "プロバイダーからリクエストを控えるよう求められました。{{time}} 以降に同期を再開します。",
  "lists.detail.titles": "タイトル ({{count}})",
  "lists.detail.title": "タイトル",
  "lists.detail.state": "状態",
  "lists.detail.noTitles": "記録されたタイトルはまだありません。",
  "lists.detail.sourceRank": "元の順位",
  "lists.detail.pageRange": "全 {{total}} 件中 {{from}}–{{to}} 件",
  "lists.detail.previousPage": "前へ",
  "lists.detail.nextPage": "次へ",
  "lists.detail.history": "同期履歴",
  "lists.detail.noRuns": "同期はまだありません。",
  "lists.detail.olderRuns": "以前の同期を表示",
  "lists.detail.runCounts":
    "リスト {{total}} 件 · 追加 {{added}} 件 · 保留 {{held}} 件",
  "lists.unfollow.title": "{{name}} のフォローを解除しますか?",
  "lists.unfollow.description":
    "Scryer はこのリストの同期を停止します。タイトルはライブラリに残り、保留中のリクエストはリクエスト画面に残ります。",
  "lists.status.followed": "{{name}} をフォローしました。",
  "lists.status.updated": "{{name}} を保存しました。",
  "lists.status.unfollowed": "{{name}} のフォローを解除しました。",
  "lists.status.syncQueued": "{{name}} を同期しています。",
  "lists.status.syncAllQueued": "すべてのリストを同期しています。",
  "lists.refusal.alreadyFollowed": "このリストはすでにフォローしています。",
  "lists.refusal.sourceRequired":
    "プロバイダーとリストを選択するか、リンクを貼り付けてください。",
  "lists.refusal.linkNotRecognized":
    "そのリンクは、Scryer がフォローできるリストではありません。",
  "lists.refusal.providerNotInstalled":
    "そのリストプロバイダーはインストールされていません。",
  "lists.refusal.providerUnavailable":
    "そのリストプロバイダーは現在利用できません。",
  "lists.refusal.sourceNotOffered":
    "そのプロバイダーはこのリストを提供していません。",
  "lists.refusal.chartUnavailable": "そのチャートは利用できなくなりました。",
  "lists.refusal.memberAccountOnly":
    "そのリストにはメンバー自身のアカウントが必要なため、全員向けにはフォローできません。",
  "lists.refusal.modeNotAllowed":
    "その操作は、この種類のリストでは利用できません。",
  "lists.refusal.kindsRequired": "タイトルの種類を 1 つ以上選択してください。",
  "lists.refusal.routeLibraryRequired":
    "タイトルの種類ごとにライブラリを選択してください。",
  "lists.refusal.routeLibraryNotFound":
    "選択したライブラリが存在しなくなりました。",
  "lists.exclusions.addHeading": "タイトルを除外",
  "lists.exclusions.titleLabel": "タイトル",
  "lists.exclusions.titlePlaceholder": "タイトルを検索",
  "lists.exclusions.yearLabel": "年",
  "lists.exclusions.kindLabel": "種類",
  "lists.exclusions.idsLabel": "外部 ID",
  "lists.exclusions.idsHelp": "source:id の形式でカンマ区切りで入力します。",
  "lists.exclusions.scopeLabel": "適用先",
  "lists.exclusions.scopeAll": "すべてのリスト",
  "lists.exclusions.scopeList": "{{name}} のみ",
  "lists.exclusions.add": "除外",
  "lists.exclusions.added": "{{name}} をリストから除外しました。",
  "lists.exclusions.removed": "{{name}} は再びリストから追加できます。",
  "lists.exclusions.empty": "除外されたタイトルはありません。",
  "lists.exclusions.created": "追加日",
  "lists.exclusions.remove": "{{name}} の除外を解除",
  "lists.exclusions.removeTitle": "{{name}} の除外を解除しますか?",
  "lists.exclusions.removeDescription":
    "次回の同期でリストがこのタイトルを再び追加する可能性があります。",
  "lists.exclusions.deleteCheckbox": "リストからも除外する",
  "lists.exclusions.deleteNoIds":
    "{{name}} を削除しましたが、リストから除外するための外部 ID がありません。",
  "lists.exclusions.deleteFailed":
    "{{name}} を削除しましたが、リストからの除外に失敗しました。リストページで除外を追加してください。",
  "lists.exclusions.bulkDeleteNoIds":
    "削除したタイトルのうち {{count}} 件には、リストから除外するための外部 ID がありません。",
  "lists.exclusions.bulkDeleteFailed":
    "削除したタイトルのうち {{count}} 件をリストから除外できませんでした。リストのページでそれらの除外を追加してください。",
  "lists.policy.heading": "メンバーのリストポリシー",
  "lists.policy.help":
    "メンバーの個人リストをどのようにリクエストにするかを設定します。",
  "lists.policy.empty": "表示するメンバーがいません。",
  "lists.policy.member": "メンバー",
  "lists.policy.requests30d": "リストからのリクエスト (30 日)",
  "lists.policy.policy": "ポリシー",
  "lists.policy.policyFor": "{{name}} のリストポリシー",
  "lists.policy.value.auto": "自動承認",
  "lists.policy.value.approval": "承認が必要",
  "lists.policy.value.none": "リストを許可しない",
  "settings.refLifecycleFactsListsAddedByList":
    "人ではなくリストが対象をライブラリに追加したかどうか",
  "settings.refLifecycleFactsListsOnEnabledList":
    "有効なリスト（公開・個人いずれか）が今も対象を含んでいるかどうか",
  "settings.refLifecycleFactsListsNames":
    "今も対象を含んでいる有効な公開リストの名前",
  "settings.refLifecycleFactsListsLeftAll":
    "対象を含んだことのあるすべてのリストが対象を外したかどうか",
  "settings.refLifecycleFactsListsLeftAt": "最後のリストが対象を外した日時",
  "settings.refLifecycleFactsListsLastListName":
    "対象が最も最近外れた公開リスト",
  "settings.refLifecycleFactsListsEnabledIds":
    "対象をまだ掲載している有効なリスト（公開または個人）の識別子",
  "settings.refLifecycleFactsListsPublicCount":
    "対象をまだ掲載している公開リストの数",
  "settings.refLifecycleFactsListsPersonalCount":
    "対象をまだ掲載している個人リストの数",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "対象をまだ保持しているリストが最初に掲載した日時",
  "settings.refLifecycleFactsListsLastSeenAt":
    "対象をまだ保持しているリストが最後に掲載した日時",
  "settings.refLifecycleFactsListsDaysOnList":
    "対象をまだ保持しているリストが最初に掲載してからの日数（整数）",
  "settings.refLifecycleFactsListsBestRank":
    "対象をまだ保持しているリストでの最高（最小）の順位",
  "settings.refLifecycleFactsListsOnLeave":
    "対象を保持している有効なリストが、対象を外したときに行うこと",
  "settings.refLifecycleFactsListsLeftHandled":
    "リストから外れたすべてのケースに、外れたときのアクションが適用されたかどうか",
  "settings.refLifecycleFactsListsMembershipStates":
    "対象をまだ保持しているリスト上での対象の状態",
  "settings.refLifecycleFactsRequestOrigin":
    "タイトルを作成したリクエストの出所",
  "settings.refLifecycleFactsRequestListName":
    "タイトルをリクエストした公開リスト",
  "settings.refLifecycleObsStatus":
    "known、absent、unknown のいずれか。absent はソースが応答し、値がないことを意味します。unknown は Scryer が確認できなかったことを意味します。value を読む前にこれを確認してください。不明なファクトが false、0、空文字列に変換されることはありません。",
  "settings.refLifecycleSectionObservations":
    "— 同じファクトの完全な観測情報。absent と unknown を区別したい場合や、理由を読みたいルール向けです。ここでファクトを読み取ると、そのファクトは自動保留の対象外になります。3 値の答えへの対応はルール側の責任になります。",
  "settings.refLifecycleSectionObsFiles":
    "— input.observations.files.value のファイルごとの項目",
  "settings.refLifecycleObsObservedAt":
    "ソースが時刻を記録している場合の、値が観測された日時",
  "settings.refLifecycleObsReason":
    "ファクトが不明な理由、または absent のファクトに値がない理由を説明する安定したマシンコード",
  "settings.refLifecycleFactsMonitoredValue":
    "対象がモニタリング中の場合に true",
  "settings.refLifecycleFactsTagsValue":
    "管理者のタグ登録簿にある、小文字のユーザー定義のタグ名。予約済みの scryer: 設定項目は含まれません",
  "settings.refLifecycleFactsQualityProfileIdValue":
    "割り当てられた品質プロファイルの識別子",
  "settings.refLifecycleFactsAddedAtValue":
    "対象が追加された RFC3339 のタイムスタンプ",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "対象を追加したユーザーの識別子。誰も追加していない場合、理由は title_added_by_system です",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "そのユーザーのユーザー名。アカウントが存在しない場合は、理由 user_not_found で不明になります",
  "settings.refLifecycleFactsRequestedValue":
    "少なくとも 1 つのメディアのリクエストが対象を作成した場合に true。それ以外は確定した false",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "重複を除いたリクエスト者の識別子。対象がリクエストされていない場合は空のリスト",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "リクエスト者のユーザー名。いずれかのアカウントが存在しない場合は、理由 user_not_found で不明になります",
  "settings.refLifecycleFactsRequestedAtValue":
    "タイトルを作成した最も古いリクエストの RFC 3339 の時刻。リクエストで作成されていない場合は、理由 title_not_requested で absent になります",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "最初のインポートの RFC3339 のタイムスタンプ",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "常に理由 not_yet_collected で不明です。Scryer はまだアップグレードを記録しないため、これを読み取るルールは保留されます",
  "settings.refLifecycleFactsHasFileValue":
    "ディスク上に少なくとも 1 つのファイルがある場合に true",
  "settings.refLifecycleFactsFileCountValue": "ディスク上のファイル数",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "それらのファイルの合計サイズ（バイト）",
  "settings.refLifecycleFactsFilesValue":
    "ファイルごとに 1 項目。下記の input.observations.files.value[] を参照",
  "settings.refLifecycleFactsEpisodeCountValue": "範囲内のエピソード数",
  "settings.refLifecycleFactsEpisodeFileCountValue":
    "それらのエピソードのうち、ファイルがあるものの数",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "それらのエピソードのうち、モニタリング中のものの数",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "それらのエピソードのうち、フィラーまたは総集編のポリシーでモニタリング対象外になっているものの数。アニメ以外のタイトルでは常に 0",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "順位 1 は、対象となるダウンロード済みで放送済みのスペシャル以外の最新エピソードです。放送日が同じ場合は、シーズン番号とエピソード番号、次に固定 ID で決まります。",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "順位 1 は、対象となるダウンロード済みで放送済みのスペシャル以外の最新エピソードを含むシーズンです。保護されたファイルも順位を占めます。",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "常に理由 not_yet_collected で不明です。ダウンロードの状態はまだ読み取られないため、これを読み取るルールは保留されます",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "再生したすべての人の識別子（並べ替え・重複除去済み）。空のリストは誰も再生していないことを意味します。シーズンや番組では、ファイルがないエピソードも含め、放送済みのすべてのエピソードを視聴した人だけが数えられます。未放送のエピソードは除外され、エピソードの履歴がない場合や放送日が確定していない場合は不明になります。視聴のファクトは次の場合に不明になります: メディアサーバーが接続されていない（no_media_server_connection）、接続が一度も正常に同期していない（signal_sync_never_succeeded）、最後の正常な同期から 48 時間以上経過している（signals_stale）、確認済みのリンクされたメディアサーバーのアカウントを持つ人がいない（no_linked_participants）、リンクされたアカウントはあるがまだ同期で読み取られていない（participants_not_yet_swept）、再生を Scryer のユーザーに結び付けられない（signal_identity_missing）。",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "watched_by_user_ids のユーザー名（同じ順序）。それらの ID が不明な場合は常に不明で、いずれかのアカウントが存在しない場合は理由 user_not_found で不明になります",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "watched_by_user_ids の各ユーザーにつき 1 項目（同じ順序）で、観測したすべてのメディアサーバーの情報をまとめたもの。watched_by_usernames が不明な場合は常に不明です",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "最新の再生の RFC3339 のタイムスタンプ。誰も再生していない場合は理由 never_watched で absent、再生に時刻が記録されていない場合は理由 play_time_missing で不明になります",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "少なくとも 1 人のリクエスト者が再生した場合に true。放送済みのエピソードがないシーズンや番組では確定した false。誰も対象をリクエストしていない場合は理由 title_not_requested で absent、リクエスト者にリンクされたメディアサーバーのアカウントがない場合は requester_not_linked、リクエスト者のリンク済みアカウントがまだ同期で読み取られていない場合は requester_not_yet_swept で不明になります",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "すべてのリクエスト者が再生した場合に true。放送済みのエピソードがないシーズンや番組では確定した false。誰も対象をリクエストしていない場合は理由 title_not_requested で absent、リクエスト者にリンクされたメディアサーバーのアカウントがない場合は requester_not_linked、リクエスト者のリンク済みアカウントがまだ同期で読み取られていない場合は requester_not_yet_swept で不明になります",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "対象にリクエストのリースが一度も書き込まれていない場合は none、リースが最初のインポートを待っている場合は dormant、リースが進行中の場合は active、すべてのリースが切れた場合は expired です。解放または変換されたリースは使い切ったのではなく取り下げられたものとして扱われるため、状態は expired になりません。期限切れは評価時刻を基準に判定されるため、期間が終了した時点でリースは expired として読み取られます。",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "有効なリースのうち最も遅い期限の RFC3339 のタイムスタンプ。何も対象を保持していない場合は理由 no_live_lease で absent",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "まだ対象を保持しているリースの数（dormant のものを含む）",
  "settings.refLifecycleFactsListsAddedByListValue":
    "リストの同期がタイトルを作成した場合は true。リストストアを読み取れなかった場合は理由 list_store_unreadable で不明",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "有効なリストが少なくとも 1 つ対象を含んでいる間は true",
  "settings.refLifecycleFactsListsNamesValue":
    "公開リストの名前のみ（並べ替え済み）。メンバーの個人リスト名は含まれません",
  "settings.refLifecycleFactsListsLeftAllValue":
    "対象を含んでいたすべてのリストが外した時点で true。まだ含むリストがある場合や、どのリストにも載ったことがない場合は false",
  "settings.refLifecycleFactsListsLeftAtValue":
    "RFC3339 形式のタイムスタンプ。まだ対象を含むリストがある間は理由 not_left_every_list で値なし",
  "settings.refLifecycleFactsListsLastListNameValue":
    "その公開リストの名前。対象が公開リストから外れたことがない場合は理由 no_public_list_left で値なし",
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "並べ替えたリストの識別子。リスト名になることはありません",
  "settings.refLifecycleFactsListsPublicCountValue":
    "公開リストの数（有効または一時停止中）",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "個人リストの数（有効または一時停止中）",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "RFC3339 のタイムスタンプ。対象を保持しているリストがない場合は理由 not_on_a_list で absent",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "RFC3339 のタイムスタンプ。対象を保持しているリストがない場合は理由 not_on_a_list で absent",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "評価時刻までの日数（整数）。対象を保持しているリストがない場合は理由 not_on_a_list で absent",
  "settings.refLifecycleFactsListsBestRankValue":
    "順位の数値。対象を保持しているリストのどれも順位を付けていない場合は理由 no_list_rank で absent",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "keep、log、unmonitor、tag から並べ替えた値",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "すべての離脱が処理されると true。どのリストも対象を外していない場合は理由 no_list_left で absent",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "in_library、added、requested、held などの並べ替えた状態",
  "settings.refLifecycleFactsRequestOriginValue":
    "manual、public_list、personal_list のいずれか。リクエストでタイトルが作成されていない場合は理由 title_not_requested で absent",
  "settings.refLifecycleFactsRequestListNameValue":
    "その公開リストの名前。手動のリクエストと個人リストのリクエストでは、個人リストに名前が付くことはないため、理由 no_public_request_list で absent",
  "settings.refLifecycleSectionFiles":
    "— input.facts.files のファイルごとの項目",
  "settings.refLifecycleFileSizeBytes": "ファイルのサイズ（バイト）",
  "settings.refLifecycleFileQuality":
    "検出されたファイルの品質（例: 2160P、1080P）",
  "settings.refLifecycleFileVideoCodec":
    "ファイルの動画コーデック（例: H.265、H.264）",
  "settings.refLifecycleFileIs3d":
    "メディアのメタデータで 3D 映像と宣言されている場合に true。false は検出されなかったことを意味し、まだ解析されていないファイルも含みます。",
  "settings.refLifecycleFileVideoWidth": "映像の幅（ピクセル）",
  "settings.refLifecycleFileVideoHeight": "映像の高さ（ピクセル）",
  "settings.refLifecycleFactsRuntimeMinutes":
    "メタデータプロバイダーが提供した再生時間（分）",
  "settings.refLifecycleFactsOriginalLanguage": "タイトルの原語",
  "settings.refLifecycleFactsSeriesStatus":
    "メタデータプロバイダーが提供した番組の状態（continuing、ended など）",
  "settings.refLifecycleFactsFirstAired": "番組の初回放送日（YYYY-MM-DD）",
  "settings.refLifecycleFactsNetwork": "番組を放送するネットワーク",
  "settings.refLifecycleFactsStudio": "タイトルを制作したスタジオ",
  "settings.refLifecycleFactsCountry": "製作国",
  "settings.refLifecycleFactsPopularity": "メタデータプロバイダーの人気スコア",
  "settings.refLifecycleFactsReleaseDate": "映画の公開日（YYYY-MM-DD）",
  "settings.refLifecycleFactsDaysSinceAdded":
    "対象が追加されてからの日数（整数）",
  "settings.refLifecycleFactsMaxVideoHeight":
    "対象のファイルの中で最も高さのある映像ストリーム（ピクセル）",
  "settings.refLifecycleFactsSeasonCount":
    "番組のシーズン数（スペシャルを除く）",
  "settings.refLifecycleFactsAiredEpisodeCount":
    "番組の放送済みの通常エピソードの数",
  "settings.refLifecycleFactsUnairedEpisodeCount":
    "番組の未放送の通常エピソードの数",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "番組の放送済みでモニタリング中のエピソードのうち、ファイルがないものの数",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "放送済みのエピソードのうち、ファイルがあるものの割合",
  "settings.refLifecycleFactsLatestSeasonNumber": "番組の最新シーズンの番号",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "番組の直近に放送されたエピソードの放送日（YYYY-MM-DD）",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "番組の次に予定されているエピソードの放送日（YYYY-MM-DD）",
  "settings.refLifecycleFactsGenres":
    "タイトルの保存済みメタデータにあるジャンル名",
  "settings.refLifecycleFactsRating": "タイトルの保存済みの評価の概要",
  "settings.refLifecycleFactsRatings":
    "評価の概要の元になっているすべての外部評価",
  "settings.refLifecycleFactsPlayCountTotal":
    "有効なすべてのメディアサーバーのすべてのアカウントによる対象の再生回数の合計。個人は特定しません",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "ウォッチリストにタイトルを入れているユーザー",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "ウォッチリストにタイトルを入れているユーザーのユーザー名",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "いずれかのユーザーのウォッチリストにタイトルがあるかどうか",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "タイトルのリクエスト者のいずれかのウォッチリストにタイトルがあるかどうか",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Scryer がいずれかのウォッチリストでタイトルを最初に確認した日時",
  "settings.refLifecycleFactsWatchlistOrigins":
    "現在タイトルをウォッチリストに入れているプロバイダー",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "Jellyfin または Emby で対象をお気に入りに登録したユーザー",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "Jellyfin または Emby で対象をお気に入りに登録したユーザーのユーザー名",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "Jellyfin または Emby で対象をお気に入りに登録したユーザーがいるかどうか",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "タイトルのリクエスト者のいずれかが Jellyfin または Emby で対象をお気に入りに登録したかどうか",
  "settings.refLifecycleFactsSeasonProgress":
    "範囲内のシーズンごとに 1 項目で、視聴者がどこまで進んだかを示します（スペシャルは除く）",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "タイトルのリクエスト者のいずれかが再生した、または現在再生中の最も先のエピソードのシーズン",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "タイトルのリクエスト者のいずれかが再生した、または現在再生中の最も先のエピソードの、シーズン内での番号",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "その最も先のシーズンの放送済みエピソードのうち、リクエスト者が再生した割合（0〜100）。放送状況を判断できないエピソードがシーズンにある場合は不明",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "リクエスト者が直近に再生した、または現在再生中のエピソードのシーズン",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "リクエスト者が直近に再生した、または現在再生中のエピソードの、シーズン内での番号",
  "settings.refLifecycleFactsWatchProgressByUser":
    "範囲内のエピソードを再生したリンク済みユーザーごとに 1 項目で、どこまで進んだかを示します",
  "settings.refLifecycleFileAudioCodec":
    "ファイルのメイン音声ストリームの音声コーデック",
  "settings.refLifecycleFileAudioChannels": "音声チャンネル数",
  "settings.refLifecycleFileAudioBitrateKbps": "音声ビットレート（kbps）",
  "settings.refLifecycleFileVideoBitrateKbps": "映像ビットレート（kbps）",
  "settings.refLifecycleFileVideoBitDepth": "映像のビット深度",
  "settings.refLifecycleFileVideoHdrFormat":
    "映像の HDR フォーマット（HDR10、Dolby Vision など）",
  "settings.refLifecycleSectionRatings":
    "— input.facts.ratings の外部評価ごとの項目",
  "settings.refLifecycleSectionObsRatings":
    "— input.observations.ratings.value の外部評価ごとの項目",
  "settings.refLifecycleSectionWatchedByUsers":
    "— input.facts.watched_by_users の視聴者ごとの項目",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— input.observations.watched_by_users.value の視聴者ごとの項目",
  "settings.refLifecycleWatcherUserId": "Scryer ユーザーの ID。",
  "settings.refLifecycleWatcherUsername": "Scryer ユーザーのユーザー名",
  "settings.refLifecycleWatcherLastPlayedAt":
    "そのユーザーが最後に対象を再生した日時。再生のいずれかに時刻がない場合は null",
  "settings.refLifecycleWatcherPlayCount":
    "そのユーザーが対象を再生した回数（メディアサーバー全体の合計）",
  "settings.refLifecycleSectionSeasonProgress":
    "— input.facts.season_progress のシーズンごとの項目",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— input.observations.season_progress.value のシーズンごとの項目",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— input.facts.watch_progress_by_user の視聴者ごとの項目",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— input.observations.watch_progress_by_user.value の視聴者ごとの項目",
  "settings.refLifecycleSeasonProgressSeasonNumber": "シーズン番号",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "シーズンの放送済みエピソード数。放送状況を判断できないエピソードがある場合は null",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "1 人のリクエスト者が再生したシーズンの放送済みエピソードの最大数。誰もタイトルをリクエストしていない場合や、放送済みの数が null の場合は null",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "1 人のリクエスト者が再生した、または現在再生中のシーズン内の最も大きいエピソード番号（放送日を問わない）。該当がない場合は null",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "いずれかのリンク済みユーザーが再生したシーズンの放送済みエピソード数。放送済みの数が null の場合は null",
  "settings.refLifecycleWatchProgressUserId": "Scryer ユーザーの ID。",
  "settings.refLifecycleWatchProgressUsername": "Scryer ユーザーのユーザー名",
  "settings.refLifecycleWatchProgressIsRequester":
    "ユーザーがタイトルをリクエストしたかどうか",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "ユーザーが再生した範囲内のエピソード数（放送済みかどうかを問わない）",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "ユーザーが再生した、または現在再生中の最も先のエピソードのシーズン",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "ユーザーが再生した、または現在再生中の最も先のエピソードの、シーズン内での番号",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "ユーザーの直近の再生（現在再生中のエピソードを含む）のシーズン。再生のいずれかに時刻がない場合は null",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "ユーザーの直近の再生（現在再生中のエピソードを含む）のエピソード番号。再生のいずれかに時刻がない場合は null",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "ユーザーが範囲内のエピソードを最後に再生した日時、または最後に再生中と確認された日時。再生のいずれかに時刻がない場合は null",
  "settings.refLifecycleRatingSource": "評価のソース",
  "settings.refLifecycleRatingValue":
    "ソース独自の尺度での評価（ソースが提供する場合）",
  "settings.refLifecycleRatingNormalized":
    "Scryer の共通尺度での評価。ソース間で比較できます",
  "settings.refLifecycleRatingVotes":
    "評価の元になった投票数（ソースが提供する場合）",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "再生時間（分）。メタデータプロバイダーが値を提供しなかった場合は absent",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "原語。メタデータプロバイダーが値を提供しなかった場合は absent",
  "settings.refLifecycleFactsSeriesStatusValue":
    "プロバイダーが提供した番組の状態。映画の場合やプロバイダーが値を提供しなかった場合は absent",
  "settings.refLifecycleFactsFirstAiredValue":
    "初回放送日（YYYY-MM-DD）。タイムスタンプではなく日付です。映画の場合やプロバイダーが値を提供しなかった場合は absent",
  "settings.refLifecycleFactsNetworkValue":
    "ネットワーク名。プロバイダーが値を提供しなかった場合は absent",
  "settings.refLifecycleFactsStudioValue":
    "スタジオ名。プロバイダーが値を提供しなかった場合は absent",
  "settings.refLifecycleFactsCountryValue":
    "製作国。プロバイダーが値を提供しなかった場合は absent",
  "settings.refLifecycleFactsPopularityValue":
    "人気スコア。プロバイダーが値を提供しなかった場合は absent",
  "settings.refLifecycleFactsReleaseDateValue":
    "公開日（YYYY-MM-DD）: Scryer が把握している映画の最も早い公開日で、種類や公開地域は問いません。番組の場合や、取得した公開日に該当がない場合は absent。映画に日付がなく、公開日がまだ取得されていない間は、理由 not_yet_collected で不明になります",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "対象が追加されてからの日数（整数）。評価時刻を基準に数えます",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "ファイルの中で最も高さのある映像ストリームの高さ（ピクセル）。どのファイルも報告しない場合は absent。タイトルのすべてのファイルのスキャンが完了するまでは、理由 not_yet_collected で不明になります（スキャンに失敗したファイルや確認が必要なファイルも含みます）",
  "settings.refLifecycleFactsSeasonCountValue":
    "番組のエピソード一覧全体のシーズン数（スペシャルを除く、対象を問わない）。映画では absent。エピソードストアを読み取れない場合は理由 episode_store_unreadable、番組に通常エピソードがまだ保存されていない場合は理由 episode_list_empty で不明になります",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "放送日が評価日以前の通常エピソード数。放送日のないエピソードは未放送として数えます。映画では absent。エピソードストアを読み取れない場合は理由 episode_store_unreadable、番組に通常エピソードがまだ保存されていない場合は理由 episode_list_empty で不明になります",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "放送日がない、または評価日より後の通常エピソード数。映画では absent。エピソードストアを読み取れない場合は理由 episode_store_unreadable、番組に通常エピソードがまだ保存されていない場合は理由 episode_list_empty で不明になります",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "放送済みでモニタリング中かつファイルのない通常エピソード数。映画では absent。エピソードストアを読み取れない場合は理由 episode_store_unreadable、番組に通常エピソードがまだ保存されていない場合は理由 episode_list_empty で不明になります",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "放送済みエピソードのうち、ファイルがあるものの割合。何も放送されていない場合は理由 no_aired_episode で absent。エピソードストアを読み取れない場合は理由 episode_store_unreadable、番組に通常エピソードがまだ保存されていない場合は理由 episode_list_empty で不明になります",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "通常シーズンの最大の番号。映画やシーズンのない番組では absent。エピソードストアを読み取れない場合は理由 episode_store_unreadable、番組に通常エピソードがまだ保存されていない場合は理由 episode_list_empty で不明になります",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "直近に放送された通常エピソードの放送日（YYYY-MM-DD）。何も放送されていない場合は理由 no_aired_episode で absent。エピソードストアを読み取れない場合は理由 episode_store_unreadable、番組に通常エピソードがまだ保存されていない場合は理由 episode_list_empty で不明になります",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "評価日より後の最も早い放送日（YYYY-MM-DD）。予定がない場合は理由 no_scheduled_episode で absent。エピソードストアを読み取れない場合は理由 episode_store_unreadable、番組に通常エピソードがまだ保存されていない場合は理由 episode_list_empty で不明になります",
  "settings.refLifecycleFactsGenresValue":
    "ジャンル名。保存済みのメタデータを読み取れない場合は理由 metadata_unreadable で不明",
  "settings.refLifecycleFactsRatingValue":
    "評価の概要。どのソースもタイトルを評価していない場合は absent。評価ストアを読み取れない場合は理由 metadata_unreadable で不明",
  "settings.refLifecycleFactsRatingsValue":
    "外部評価ごとに 1 項目。評価ストアを読み取れない場合は理由 metadata_unreadable で不明",
  "settings.refLifecycleFactsAgeRating":
    "タイトルの保存済みのコンテンツレーティングによる最低年齢",
  "settings.refLifecycleFactsCertifications":
    "タイトルの保存済みのコンテンツレーティングにあるすべてのレーティング。下記の input.facts.certifications[] を参照",
  "settings.refLifecycleFactsCertificationLabel":
    "米国のレーティングのラベル（G、PG、PG-13、R など）",
  "settings.refLifecycleFactsCertificationRank":
    "そのラベルを数値にしたもの（低い順）。ラベルを列挙する代わりに比較できます",
  "settings.refLifecycleFactsAwardCount":
    "保存済みのメタデータによる、タイトルの受賞数",
  "settings.refLifecycleFactsAwards":
    "タイトルが受賞したすべての賞。下記の input.facts.awards[] を参照",
  "settings.refLifecycleFactsAgeRatingValue":
    "保存済みのコンテンツレーティングによる最低年齢（米国のレーティングを優先）。どれも年齢を示さない場合は理由 no_age_rating で absent。Scryer が保存を始めてからタイトルのメタデータが保存されるまで、または再照合の後は理由 metadata_not_stored で不明、ストアを読み取れない場合は理由 metadata_unreadable で不明になります",
  "settings.refLifecycleFactsCertificationsValue":
    "レーティングごとに 1 項目。何もない場合は理由 no_certifications で absent。Scryer が保存を始めてからタイトルのメタデータが保存されるまで、または再照合の後は理由 metadata_not_stored で不明、ストアを読み取れない場合は理由 metadata_unreadable で不明になります",
  "settings.refLifecycleFactsCertificationLabelValue":
    "米国のレーティングのラベル。ない場合は理由 no_us_certification で absent。Scryer が保存を始めてからタイトルのメタデータが保存されるまで、または再照合の後は理由 metadata_not_stored で不明、ストアを読み取れない場合は理由 metadata_unreadable で不明になります",
  "settings.refLifecycleFactsCertificationRankValue":
    "そのラベルを数値にしたもの（低い順）。米国のラベルがない場合は理由 no_us_certification、Scryer が順位付けしないラベルの場合は unrankable_certification で absent。Scryer が保存を始めてからタイトルのメタデータが保存されるまで、または再照合の後は理由 metadata_not_stored で不明、ストアを読み取れない場合は理由 metadata_unreadable で不明になります",
  "settings.refLifecycleFactsAwardCountValue":
    "受賞数。受賞がない場合は確定した 0。Scryer が保存を始めてからタイトルのメタデータが保存されるまで、または再照合の後は理由 metadata_not_stored で不明、ストアを読み取れない場合は理由 metadata_unreadable で不明になります",
  "settings.refLifecycleFactsAwardsValue":
    "受賞ごとに 1 項目。受賞がない場合は確定した空のリスト。Scryer が保存を始めてからタイトルのメタデータが保存されるまで、または再照合の後は理由 metadata_not_stored で不明、ストアを読み取れない場合は理由 metadata_unreadable で不明になります",
  "settings.refLifecycleSectionCertifications":
    "— input.facts.certifications のレーティングごとの項目",
  "settings.refLifecycleSectionObsCertifications":
    "— input.observations.certifications.value のレーティングごとの項目",
  "settings.refLifecycleSectionAwards": "— input.facts.awards の受賞ごとの項目",
  "settings.refLifecycleSectionObsAwards":
    "— input.observations.awards.value の受賞ごとの項目",
  "settings.refLifecycleCertCountry": "レーティングを発行した国",
  "settings.refLifecycleCertValue": "レーティングそのもの（PG-13 など）",
  "settings.refLifecycleCertSource": "レーティングの出所",
  "settings.refLifecycleAwardName": "賞の名前",
  "settings.refLifecycleAwardId": "賞の Wikidata ID（Q102427 など）",
  "settings.refLifecycleAwardYear": "受賞した年（判明している場合）",
  "settings.refLifecycleAwardRecipient":
    "受賞者: タイトル自体、またはタイトルで受賞した人物",
  "settings.refLifecycleAwardRecipientId": "受賞者の Wikidata ID",
  "settings.refLifecycleAwardGivenTo":
    "タイトルが受賞した場合は work、人物がタイトルで受賞した場合は person",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "有効なすべてのメディアサーバーのすべてのアカウントによる再生回数の合計で、Scryer ユーザーにリンクされているかどうかを問いません。すべてのアカウントが最近読み取られるまでは理由 audience_not_read で不明になり、視聴のファクトが不明の場合は通常の視聴ファクトの理由で不明になります。",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "ウォッチリストにタイトルを入れているユーザーの ID。ウォッチリストとは、ユーザー自身の有効でサインイン済みの Plex、Trakt、TMDb、MDBList のウォッチリスト、Simkl または MyAnimeList の視聴予定リスト、AniList の Planning リストです。いずれかのウォッチリストが一度も同期していない、最後の同期に失敗した、オフになっている、同期しない設定になっている、またはアカウントを失っている間は理由 watchlist_not_synced で不明、最近同期していないものがある間は理由 watchlist_stale で不明になります。",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "ウォッチリストにタイトルを入れているユーザーのユーザー名。いずれかのユーザーが存在しなくなった場合は理由 user_not_found、いずれかのウォッチリストが最近同期していない間は理由 watchlist_not_synced または watchlist_stale で不明",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "いずれかのユーザーのウォッチリストにタイトルがある場合に true。いずれかのウォッチリストが最近同期していない間は理由 watchlist_not_synced または watchlist_stale で不明",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "リクエスト者のウォッチリストにタイトルがある場合に true。誰もリクエストしていない場合は理由 title_not_requested で absent、いずれかのウォッチリストが最近同期していない間は理由 watchlist_not_synced または watchlist_stale で不明",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "Scryer がいずれかのウォッチリストでタイトルを最初に確認した RFC3339 のタイムスタンプ。どのウォッチリストにもない場合は理由 not_on_a_watchlist で absent、いずれかのウォッチリストが最近同期していない間は理由 watchlist_not_synced または watchlist_stale で不明",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "現在タイトルをウォッチリストに入れているプロバイダー。いずれかのウォッチリストが最近同期していない間は理由 watchlist_not_synced または watchlist_stale で不明",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "有効な Jellyfin または Emby サーバーで対象をお気に入りに登録したユーザーの ID。タイトルは、そのタイトルのすべてのお気に入りを数えます。シリーズまたはシーズンのお気に入りはシリーズのすべてのシーズンとエピソードに数え、エピソードのお気に入りはそのエピソード、そのシーズン、シリーズに数えます。Scryer は Plex のお気に入りを読み取れません: 有効なサーバーがすべて Plex の場合は理由 favorites_unsupported、リンク済みユーザーが Plex 経由でしか確認できない間は理由 favorite_member_unobservable で不明になります。リンク済みユーザーのお気に入りが最近完全に読み取られていない間は理由 favorites_member_not_read、保存済みのお気に入りを読み取れない場合は理由 favorites_unreadable で不明になります。アップグレード後は、最初の同期でお気に入りが読み取られるまで、お気に入りのファクトは不明のままです。",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "対象をお気に入りに登録したユーザーのユーザー名（favorited_by_user_ids と同じ数え方）。いずれかのユーザーが存在しなくなった場合は理由 user_not_found で不明になり、favorited_by_user_ids と同じ理由でも不明になります。",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "Jellyfin または Emby から読み取ったお気に入りが対象に該当する場合に true（favorited_by_user_ids と同じ数え方で、アカウントが Scryer ユーザーにリンクされているかどうかを問いません）。有効なすべての Jellyfin と Emby サーバーのすべてのアカウントのお気に入りが最近完全に読み取られ、どれも対象に該当しない場合は false。そのようなサーバーのいずれかのアカウントが最近完全に読み取られていない間は理由 audience_favorites_not_read、Plex サーバーが有効な間は Plex のアカウントに Scryer が読み取れないお気に入りがある可能性があるため理由 audience_favorites_unsupported で不明になり、favorited_by_user_ids と同様に理由 favorites_unsupported、favorite_member_unobservable、favorites_unreadable でも不明になります。",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "リクエスト者が対象をお気に入りに登録した場合に true（favorited_by_user_ids と同じ数え方）。誰もリクエストしていない場合は理由 title_not_requested で absent。リクエスト者にリンクされたメディアサーバーのアカウントがない場合は理由 requester_not_linked、リクエスト者のお気に入りが最近完全に読み取られていない場合は理由 favorites_member_not_read で不明になり、favorited_by_user_ids と同様に理由 favorites_unsupported、favorite_member_unobservable、favorites_unreadable でも不明になります。",
  "settings.refLifecycleFactsSeasonProgressValue":
    "範囲内のシーズンごとに 1 項目（シーズン番号順）。再生したエピソードは、放送日にかかわらず視聴者の到達点に数えます。放送状況を判断できないエピソードがあるシーズンは、放送済みと視聴済みの数が null になります。リクエスト者の数値は最も進んだ 1 人のリクエスト者のもので、誰もタイトルをリクエストしていない場合は null です。リクエスト者を確認できない場合は理由 requester_not_linked または requester_not_yet_swept で不明。視聴の信号が不完全または古い間や、再生された項目にリンク済みユーザーがいない間は不明。映画では理由 not_a_series で absent。",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "いずれかのリクエスト者が再生した、または現在再生中の最も大きいシーズンとエピソード。前のエピソードを見直しても下がりません。誰もタイトルをリクエストしていない場合は理由 title_not_requested、範囲内のエピソードを再生した、または再生中のリクエスト者がいない場合は理由 never_watched で absent。リクエスト者を確認できない場合は理由 requester_not_linked または requester_not_yet_swept で不明。視聴の信号が不完全または古い間や、再生された項目にリンク済みユーザーがいない間は不明。映画では理由 not_a_series で absent。",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "requester_furthest_season_number の最も先のエピソードの、シーズン内でのエピソード番号。誰もタイトルをリクエストしていない場合は理由 title_not_requested、範囲内のエピソードを再生した、または再生中のリクエスト者がいない場合は理由 never_watched で absent。リクエスト者を確認できない場合は理由 requester_not_linked または requester_not_yet_swept で不明。視聴の信号が不完全または古い間や、再生された項目にリンク済みユーザーがいない間は不明。映画では理由 not_a_series で absent。",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "最も先のシーズンで、そのリクエスト者が再生した放送済みエピソードの、シーズンの放送済みエピソードに対する割合。再生中のエピソードは最も先のシーズンを進めますが、同期で再生が記録されて初めて再生済みとして数えます。そのシーズンに放送状況を判断できないエピソードがある場合は理由 episode_air_date_unresolved で不明。誰もタイトルをリクエストしていない場合は理由 title_not_requested、範囲内のエピソードを再生した、または再生中のリクエスト者がいない場合は理由 never_watched で absent。リクエスト者を確認できない場合は理由 requester_not_linked または requester_not_yet_swept で不明。視聴の信号が不完全または古い間や、再生された項目にリンク済みユーザーがいない間は不明。映画では理由 not_a_series で absent。",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "リクエスト者の直近の再生（現在再生中のエピソードを含む）のシーズン。再生のいずれかに時刻がない場合は理由 episode_play_time_missing で不明。誰もタイトルをリクエストしていない場合は理由 title_not_requested、範囲内のエピソードを再生した、または再生中のリクエスト者がいない場合は理由 never_watched で absent。リクエスト者を確認できない場合は理由 requester_not_linked または requester_not_yet_swept で不明。視聴の信号が不完全または古い間や、再生された項目にリンク済みユーザーがいない間は不明。映画では理由 not_a_series で absent。",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "リクエスト者の直近の再生（現在再生中のエピソードを含む）の、シーズン内でのエピソード番号。再生のいずれかに時刻がない場合は理由 episode_play_time_missing で不明。誰もタイトルをリクエストしていない場合は理由 title_not_requested、範囲内のエピソードを再生した、または再生中のリクエスト者がいない場合は理由 never_watched で absent。リクエスト者を確認できない場合は理由 requester_not_linked または requester_not_yet_swept で不明。視聴の信号が不完全または古い間や、再生された項目にリンク済みユーザーがいない間は不明。映画では理由 not_a_series で absent。",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "範囲内のエピソードを再生したリンク済みユーザーごとに 1 項目（ユーザー ID 順）。いずれかのユーザーが存在しなくなった場合は理由 user_not_found で不明。視聴の信号が不完全または古い間や、再生された項目にリンク済みユーザーがいない間は不明。映画では理由 not_a_series で absent。",
  "settings.refLifecycleFileAudioLanguages": "ファイルに含まれる音声言語",
  "settings.refLifecycleFileSubtitleLanguages": "ファイルに含まれる字幕言語",
  "settings.refLifecycleFileAddedAt":
    "ファイルが追加された RFC3339 のタイムスタンプ",
  "settings.refLifecycleFactsSeriesMovies":
    "この番組のタイムラインにリンクされた映画と、それぞれのタグ。番組の場合にのみ存在します。映画の対象ではキー自体が存在せず、リンクされた映画のない番組では確定した空になります。add_tags と remove_tags はこれらに書き込まず、対象のタイトルに作用します。",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "リンクされた映画ごとに 1 項目。下記の input.observations.series_movies.value[] を参照",
  "settings.refLifecycleSectionSeriesMovies":
    "— input.facts.series_movies のリンクされた映画ごとの項目",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— input.observations.series_movies.value のリンクされた映画ごとの項目",
  "settings.refLifecycleSeriesMovieLinkId": "シリーズと映画のリンクの識別子",
  "settings.refLifecycleSeriesMovieName": "リンクされた映画のタイトル",
  "settings.refLifecycleSeriesMovieYear":
    "リンクされた映画の公開年（判明している場合）",
  "settings.refLifecycleSeriesMovieMonitored":
    "このリンクされた映画の取得が有効かどうか",
  "settings.refLifecycleSeriesMovieHasFile":
    "このリンクされた映画のファイルがディスク上にあるかどうか",
  "settings.refLifecycleSeriesMovieTags":
    "このリンクされた映画のユーザー定義のタグで、タイトルのタグと同じ登録簿から取得します。シリーズの映画は独自のタグを持ち、番組のタグを継承しません。",
  "settings.ruleBuilderModeLabel": "エディター",
  "settings.ruleBuilderModeSimple": "シンプル",
  "settings.ruleBuilderUnavailable":
    "このルールのソースは手動で編集されたか、シンプルビルダーで作成されたものではないため、Rego としてのみ編集できます。",
  "settings.ruleBuilderEditAsRego": "Rego として編集",
  "settings.ruleBuilderEditAsRegoTitle":
    "このルールを Rego として編集しますか？",
  "settings.ruleBuilderEditAsRegoIntro":
    "コードを編集すると、そのルールは詳細ルールのままとなり、保存した後もシンプルでは開けなくなります。",
  "settings.ruleBuilderIncomplete":
    "未完了の選択があります。ビルダーでマークされた項目を修正してから保存してください。",
  "settings.ruleBuilderConditions": "条件",
  "settings.ruleBuilderJoinAll": "すべての条件に一致",
  "settings.ruleBuilderJoinAny": "いずれかの条件に一致",
  "settings.ruleBuilderAddCondition": "条件を追加",
  "settings.ruleBuilderActionSubject": "対象",
  "settings.ruleBuilderAction": "アクション",
  "settings.ruleBuilderActionPlaceholder": "アクションを選択",
  "settings.ruleBuilderActionConditions": "次の場合のみ",
  "settings.ruleBuilderActionConditionsHelp":
    "このアクションは、ルールの条件に加えてこれらにも一致する場合にのみ実行されます。他のアクションには影響しません。",
  "settings.ruleBuilderAddActionCondition": "このアクション専用の条件を追加",
  "settings.ruleBuilderAddAction": "アクションを追加",
  "settings.ruleBuilderProblemActionRequired": "アクションを選択してください。",
  "settings.ruleBuilderFact": "ファクト",
  "settings.ruleBuilderFactPlaceholder": "ファクトを選択",
  "settings.ruleBuilderOperator": "比較",
  "settings.ruleBuilderValue": "値",
  "settings.ruleBuilderDays": "日数",
  "settings.lifecycleBuilderActionsHelp":
    "アクションは表示順に実行されます。組み合わせられないアクションは、競合するものを選択すると無効になります。",
  "settings.ruleBuilderOutputConflict":
    "{{outputs}} とは組み合わせられません。",
  "settings.ruleBuilderQualityProfilePlaceholder": "品質プロファイルを選択",
  "settings.ruleBuilderUserPlaceholder": "ユーザーを選択",
  "settings.ruleBuilderListPlaceholder": "リストを選択",
  "settings.lifecycleBuilderLibraryPlaceholder": "ライブラリを選択",
  "settings.lifecycleBuilderRootPlaceholder": "ルートフォルダーを選択",
  "settings.ruleBuilderTagsPlaceholder": "タグを選択",
  "settings.ruleBuilderNoTags": "タグはまだ作成されていません。",
  "settings.ruleBuilderActionChoice": "オプション",
  "settings.ruleBuilderActionChoicePlaceholder": "オプションを選択",
  "settings.ruleBuilderProblemActionChoiceRequired":
    "このアクションのオプションを選択してください。",
  "settings.ruleBuilderTranscodeProfilePlaceholder":
    "トランスコードプロファイルを選択",
  "settings.ruleBuilderNoTranscodeProfiles":
    "トランスコードプロファイルはまだ作成されていません。",
  "settings.lifecycleSequenceStepTranscodeKeep":
    "トランスコードして元のファイルを残す",
  "settings.lifecycleSequenceStepTranscodeReplace":
    "トランスコードして元のファイルを置き換える",
  "settings.lifecycleExecutionReason.transcodeProfileUnresolved":
    "保留: このルールが指定した名前のトランスコードプロファイルがありません。",
  "settings.lifecycleExecutionReason.transcodeRefused":
    "保留: トランスコードのキューに追加できないファイルがあります。ファイルはそのまま残り、このステップは再試行されます。",
  "error.reason.LIFECYCLE_TRANSCODE_PROFILE_NOT_FOUND":
    "このルールが指定した名前のトランスコードプロファイルがありません。",
  "settings.refLifecycleFileTranscoded":
    "Scryer のトランスコードでこのファイルが作成された場合に true",
  "settings.refLifecycleFileTranscodeProfile":
    "このファイルを作成したトランスコードプロファイルの名前。トランスコードされていないファイルにはありません",
  "settings.refLifecycleFileSource":
    "このファイルの作成元ファイルの情報。トランスコードされていないファイルではそのファイル自体",
  "settings.refLifecycleSectionFileSource":
    "— input.facts.files の各ファイルの作成元",
  "settings.refLifecycleSectionObsFileSource":
    "— input.observations.files.value の各ファイルの作成元",
  "settings.ruleBuilderOpIsTrue": "true である",
  "settings.ruleBuilderOpIsFalse": "false である",
  "settings.ruleBuilderOpEquals": "等しい",
  "settings.ruleBuilderOpNotEquals": "等しくない",
  "settings.ruleBuilderOpGreaterThan": "より大きい",
  "settings.ruleBuilderOpGreaterOrEqual": "以上",
  "settings.ruleBuilderOpLessThan": "より小さい",
  "settings.ruleBuilderOpLessOrEqual": "以下",
  "settings.ruleBuilderOpContains": "含む",
  "settings.ruleBuilderOpNotContains": "含まない",
  "settings.ruleBuilderOpIsEmpty": "空である",
  "settings.ruleBuilderOpIsNotEmpty": "空でない",
  "settings.ruleBuilderOpMoreThanDaysAgo": "N 日より前",
  "settings.ruleBuilderOpLessThanDaysAgo": "N 日以内",
  "settings.ruleBuilderOpHasValue": "値がある",
  "settings.ruleBuilderOpHasNoValue": "値がない",
  "settings.ruleBuilderProblemNoConditions":
    "条件を 1 つ以上追加してください。",
  "settings.ruleBuilderOpIsOneOf": "次のいずれか",
  "settings.ruleBuilderOpIsNotOneOf": "次のいずれでもない",
  "settings.ruleBuilderOpContainsAny": "次のいずれかを含む",
  "settings.ruleBuilderOpContainsNone": "次のいずれも含まない",
  "settings.ruleBuilderValues": "値",
  "settings.ruleBuilderValuesPerLine": "1 行に 1 つの値",
  "settings.ruleBuilderProblemNoOutputs": "結果を 1 つ以上選択してください。",
  "settings.ruleBuilderProblemFactRequired": "ファクトを選択してください。",
  "settings.ruleBuilderProblemFactUnknown":
    "このファクトはこのルールでは使用できません。",
  "settings.ruleBuilderProblemOperatorInvalid":
    "このファクトの比較を選択してください。",
  "settings.ruleBuilderProblemValueRequired": "値を入力してください。",
  "settings.ruleBuilderProblemValueNotNumber": "数値を入力してください。",
  "settings.ruleBuilderProblemValueNotDays":
    "日数を 100000 以下の整数で入力してください。",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "この値には、ルールで扱えない文字が含まれています。",
  "settings.ruleBuilderProblemValueDuplicate":
    "各項目は 1 回だけ指定できます。",
  "settings.ruleBuilderProblemOutputNotInScope":
    "このオプションはこのルールでは使用できません。",
  "settings.ruleBuilderProblemOutputsConflict":
    "このオプションは、選択済みの別のオプションと組み合わせられません。",
  "settings.ruleBuilderProblemOutputRequired":
    "次のいずれかを選択してください: {{outputs}}。",
  "settings.ruleBuilderProblemValueNotWhole": "整数を入力してください。",
  "settings.ruleBuilderProblemValueOutOfRange": "この数値は許容範囲外です。",
  "settings.ruleBuilderProblemValueNotOffered":
    "提示された値のいずれかを選択してください。",
  "settings.ruleBuilderProblemValueInvalid":
    "この値には、ここで使用できない文字が含まれています。",
  "settings.ruleBuilderProblemValueTooLong": "この値は長すぎます。",
  "settings.ruleBuilderProblemValueTooMany": "このリストの項目が多すぎます。",
  "settings.ruleBuilderProblemOutputUnknown":
    "このルールは、このバージョンが認識しないオプションを指定しています。",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "このオプションには {{outputs}} も必要です。",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "提供されなくなりました: {{values}}。別の値を選択するまで、ルールはこの値を保持します。",
  "settings.ruleBuilderSchemaLoading":
    "シンプルエディターを読み込んでいます。その間も Rego エディターは使用できます。",
  "settings.ruleBuilderSchemaFailed":
    "シンプルエディターを読み込めませんでした。ルールを Rego として編集するか、ページを開き直して再試行してください。",
  "settings.scoringBuilderOutputs": "スコア",
  "settings.scoringBuilderOutputsHelp":
    "リリースのスコアにポイントを加えるか、リリースをブロックするかのいずれかを選択します。コードは判定トレースでのスコア項目の名前になります。",
  "settings.scoringBuilderAdjustScore": "スコアを調整",
  "settings.scoringBuilderBlock": "リリースをブロック",
  "settings.scoringBuilderCode": "コード",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "ポイント",
  "settings.requestBuilderOutputs": "判定と変更",
  "settings.requestBuilderOutputsHelp":
    "投票は承認、拒否、確認待ちの保留のうち 1 つまで選択できます。ルールは投票の有無にかかわらず、承認時に書き込む内容の変更、タグの追加、通知の送信もできます。理由コードはこれらのいずれにも付けられます。",
  "settings.requestBuilderMonitorPlaceholder": "モニタリングを選択",
  "settings.requestBuilderLanguagesPlaceholder": "言語を選択",
  "settings.requestDeclaredActionsTitle": "このルールでできること",
  "settings.requestDeclaredActionsNone": "宣言なし",
  "settings.requestRuleWarningsTitle": "警告",
  "settings.requestRuleWarningLocation": "{{line}} 行目、{{column}} 列目:",
  "settings.requestBuilderOriginManual": "手動でリクエスト",
  "settings.requestBuilderOriginPublicList": "公開リストから",
  "settings.requestBuilderOriginPersonalList": "個人リストから",
  "settings.lifecycleDeclaredActionsNone": "アクションなし",
  "settings.lifecycleDecidedActionsNone": "アクションなし",
  "settings.lifecycleRuleWarningsTitle": "警告",
  "settings.lifecycleRuleWarningLocation": "{{line}} 行目、{{column}} 列目:",
  "settings.refLifecycleOutputFlagHeads":
    "値のないアクションはブール値です。if で定義し、本体が成り立つとアクションが適用されます。タイトル用: unmonitor、monitor、search、fetch_subtitles、delete_files、delete_title。シリーズの 1 シーズン用: monitor_season、unmonitor_season、delete_season_files、fetch_season_subtitles。1 エピソード用: monitor_episode、unmonitor_episode、delete_episode_files、fetch_episode_subtitles。",
  "settings.refLifecycleOutputValueHeads":
    "値のあるアクションは := でリテラルを代入します。set_quality_profile、move_to_library、move_to_root、notify、notify_season、notify_episode は文字列を、add_tags と remove_tags は文字列のリストを受け取ります。else チェーンでリテラルを選択することはできますが、計算した値は拒否されます。",
  "settings.refLifecycleOutputHelpers":
    "その他のルール名はすべて独自のヘルパーです。アクション、unknown、reasons で使用された場合にのみ効果があります。",
  "settings.refLifecycleActionsTitle": "アクション",
  "settings.refLifecycleActionsOrder":
    "Scryer は、ソースでの記述順にかかわらず、対象のアクションを次の順序で適用します: {{order}}。",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp) は、RFC3339 のタイムスタンプと評価時刻の間の日数（整数）を返します。たとえば days_since(input.facts.added_at) > 180 は、180 日より前に追加されたことを意味します。",
  "settings.refLifecycleActionsNotify":
    "notify は、ルールの他のアクションが実際に何かを変更した後に 1 回、または notify がルールの唯一のアクションの場合はすぐにメッセージを送信します。すべてのアクションがすでに適用済みの場合は何も送信されません。プレビューやドライランでは送信されません。",
  "settings.refLifecycleActionsConflicts":
    "競合するアクションは、どちらも適用せず理由付きで保留になります。これには、monitor と unmonitor や、同じタグの追加と削除など 1 つの対象内での競合のほか、番組をモニタリングしながらそのシーズンの 1 つのファイルを削除するなど、タイトルとそのシーズンやエピソード、シーズンとそのエピソードの間の競合も含まれます。",
  "settings.refLifecycleTagActionsTitle": "タグのアクション",
  "settings.refLifecycleTagActionsNote":
    "add_tags と remove_tags は、一致したタイトルにユーザータグを書き込みます。すべてのラベルは、管理者が設定で管理するタグ登録簿に存在する必要があり、ラベルは小文字で保存されます。後で削除されたタグを指定するルールは、書き込まずに tag_not_defined で保留になります。",
  "settings.refLifecycleTagOscillationNote":
    "同じタイトルの同じラベルに逆のパッチを書き込む 2 つのルールは、最後に実行されたほうを優先せず、tag_patch_conflict で両方の候補を保留にします。ある実行でラベルを追加するルールと、後の実行でそれを削除する別のルールは、この方法では検出されません。これはタグを延々と切り替え続ける作成ミスなので、両方が一致しないように範囲を設定してください。",
  "settings.lifecycleTemplateGallery": "スターターテンプレート",
  "settings.lifecycleTemplateApply": "テンプレートを使用",
  "settings.lifecycleTemplateFacetMovie": "映画",
  "settings.lifecycleTemplateFacetShow": "番組",
  "settings.lifecycleTemplateGraceBadge": "猶予 {{count}} 日",
  "settings.lifecycleTemplateNoGraceBadge": "猶予期間なし",
  "settings.lifecycleTemplateNeedsProfileBadge": "対象のプロファイルを指定",
  "settings.lifecycleTemplateDeadWantedTitle": "見込みのない未取得項目",
  "settings.lifecycleTemplateDeadWantedDescription":
    "モニタリングを続けているのに、ファイルが一度も届かなかったタイトルです。ファクトは単純な値なので、Scryer がモニタリングやファイルの状態を確認できないタイトルは一致せずに保留になります。30 日の猶予期間の後、範囲がモニタリング解除され、すでにディスク上にあるものはそのまま残ります。",
  "settings.lifecycleTemplateLibraryAgingTitle": "ライブラリのエイジング",
  "settings.lifecycleTemplateLibraryAgingDescription":
    "注意: このテンプレートはタイトルとそのファイルを削除します。ファイルを持つものは、「keep」タグが付いていない限り期限切れになります。まず 180 日の猶予期間があり、さらにインスタンスのゲートとこのルール自体の有効化の両方が揃わない限り、何も削除されません。",
  "settings.lifecycleTemplateAddedLongAgoTitle": "180 日以上前に追加",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "180 日より前に追加されたタイトルに一致します。範囲はモニタリング解除され、ファイルは残ります。追加日が記録されていないタイトルは一致しません。",
  "settings.lifecycleTemplateOversizedTitle": "サイズの大きいリリース",
  "settings.lifecycleTemplateOversizedDescription":
    "ファイルの合計が 40 GB を超えるタイトルです。タイトルを指定した品質プロファイルに移し、再度検索します。保存する前に、プレースホルダーの「Compact 1080p」を自分のプロファイルのいずれかに置き換えてください。",
  "settings.lifecycleTemplateFourKPurgeTitle": "4K の整理",
  "settings.lifecycleTemplateFourKPurgeDescription":
    "2160p のファイルを持つすべてのタイトルです。7 日の猶予期間の後、指定した品質プロファイルに移し、再度検索します。保存する前に、ソース内のプレースホルダー「Compact 1080p」を自分のプロファイルのいずれかに置き換えてください。",
  "settings.lifecycleTemplateRequestedExpiryTitle":
    "リクエストされたメディアの期限",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    "注意: このテンプレートはタイトルとそのファイルを削除します。リクエストから追加されたタイトルは、「keep」タグが付いていない限り 120 日後に期限切れになります。",
  "settings.lifecycleTemplateDepartedRequesterTitle": "去ったリクエスト者",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    "注意: このテンプレートはタイトルとそのファイルを削除します。指定した 1 人のユーザーがリクエストしたタイトルに一致します。保存する前にプレースホルダーの「departed-user」を対象のユーザー名に変更してください。変更しないと何にも一致しません。",
  "settings.lifecycleTemplateSystemAddedTitle":
    "システムが追加したタイトルの整理",
  "settings.lifecycleTemplateSystemAddedDescription":
    "人が追加したのではなくスキャンで見つかったタイトルのうち、ファイルを持つものです。60 日後に範囲はモニタリング解除され、ファイルはそのまま残ります。",
  "settings.lifecycleTemplateWatchedRequestedTitle":
    "リクエストした全員が視聴済み",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "注意: このテンプレートはタイトルとそのファイルを削除します。リクエストされた映画のうち、すべてのリクエスト者が再生したものに、30 日の猶予期間の後に一致します。映画のみ: Scryer は再生を映画ごととエピソードごとに記録し、番組ごとには記録しないため、シリーズは一致せずに保留になります。リクエスト者にリンクされたメディアサーバーのアカウントがない場合や、最後の信号の同期から 48 時間以上経っている場合も保留になります。不完全な視聴状況は削除の根拠になりません。",
  "settings.lifecycleTemplateExpiredLeasesTitle":
    "期限切れのリクエストのリース",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "注意: このテンプレートはタイトルとそのファイルを削除します。リクエストのリースがすべて切れたタイトルに、7 日の猶予期間の後に一致します。まだ始まっていないリース（タイトルがまだインポートされていない）はそのまま残り、リースが一度もなかったタイトルも同様です。",
  "settings.lifecycleTemplateNoProfileTitle": "品質プロファイルなし",
  "settings.lifecycleTemplateNoProfileDescription":
    "品質プロファイルが割り当てられていないタイトルです。needs-review タグを追加して、人がプロファイルを選べるようにします。それ以外は何も変更しません。",
  "settings.lifecycleTemplateNewestEpisodesTitle":
    "ダウンロード済みの最新 3 エピソードを残す",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "注意: このエピソード単位のテンプレートは、放送日による順位が最新 3 つより古いダウンロード済みエピソードをモニタリング解除して削除します。スペシャル、今後のエピソード、ファイルのないもの、日付が確定していないものには順位が付かないため、一致しません。保護されたエピソードも最新 3 つの枠を占めます。",
  "settings.lifecycleTemplateNewestSeasonsTitle":
    "ダウンロード済みの最新 2 シーズンを残す",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "注意: このシーズン単位のテンプレートは、各シーズンの対象となるダウンロード済みの最新エピソードによる順位が最新 2 つより古いシーズンをモニタリング解除し、ファイルを削除します。スペシャル、今後のエピソード、ファイルのないもの、日付が確定していないものには順位が付きません。保護されたシーズンも枠を占めます。",
  "settings.lifecycleTemplateLeftEveryListTitle": "すべてのリストから外れた",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "公開・個人を問わずすべてのリストから外れたタイトルのうち、各離脱が処理され、最後の離脱から 30 日以上経ったものです。範囲はモニタリング解除され、ファイルはそのまま残ります。",
  "settings.lifecycleTemplateListAddedUnwatchedTitle":
    "リストで追加され一度も視聴されていない",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "リストが 90 日より前に追加し、誰も再生していないタイトルに needs-review タグを追加します。視聴状況が不完全な場合は保留になります。何も削除されません。",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "リクエスト者が 80% 進んだら次のシーズン",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "リクエスト者が前のシーズンの放送済みエピソードの 80%（10 話中第 8 話など）に到達すると、シーズンをモニタリングし、あわせて検索も行います。これはリクエスト者がそのエピソードを開始してから約 15 分以内に行われます。最初のシーズンだけをリクエストすれば、以降のシーズンは視聴に合わせて続きます。リクエスト者がすでに見終えたシーズンはそのまま残ります。視聴状況が不完全な場合は保留になります。何も削除されません。",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle":
    "Pulsarr: Pilot Rolling",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "モニタリングの種類「パイロットエピソード」で追加された番組向けです。視聴者の誰かがパイロットを開始すると、シーズン 1 の残りがモニタリングされ、以降の各シーズンは、視聴者の誰かが前のシーズンの最後から 2 話の位置に達するとモニタリングされます。シーズンをモニタリングすると、あわせて検索も行います。これはそのエピソードの開始から約 15 分以内に行われます。誰かがすでに見終えたシーズンはそのまま残ります。視聴状況が不完全な場合は保留になります。何も削除されません。",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr: First Season Rolling",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "モニタリングの種類「シーズン 1」で追加された番組向けです。以降の各シーズンは、視聴者の誰かが前のシーズンの最後から 2 話の位置に達するとモニタリングされ、あわせて検索も行います。これはそのエピソードの開始から約 15 分以内に行われます。すでに完全にモニタリングされているシーズンや、誰かがすでに見終えたシーズンはそのまま残ります。視聴状況が不完全な場合は保留になります。何も削除されません。",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr: All Season Pilot Rolling",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "モニタリングの種類「各シーズンの第 1 話」で追加された番組向けです。視聴者の誰かがシーズンの第 1 話を開始すると、そのシーズンの残りがモニタリングされ、あわせて検索も行います。これはそのエピソードの開始から約 15 分以内に行われます。誰かがすでに見終えたシーズンはそのまま残ります。視聴状況が不完全な場合は保留になります。何も削除されません。",
  "lists.providerSettings.heading": "プロバイダー設定",
  "lists.providerSettings.copy":
    "このサーバー上のこのプロバイダーのすべてのリストで共有されます。",
  "lists.providerSettings.required": "必須",
  "lists.providerSettings.secretStored": "保存済み",
  "lists.providerSettings.secretEmpty": "未設定",
  "lists.providerSettings.secretPlaceholder":
    "保存済みの値を保持するには空欄のままにします",
  "lists.providerSettings.clearSecret": "消去",
  "lists.providerSettings.keepSecret": "保持",
  "lists.providerSettings.save": "設定を保存",
  "lists.providerSettings.saved": "プロバイダー設定を保存しました。",
  "title.listProvenance.added": "リスト {{name}} により追加",
  "title.listProvenance.left": "リスト {{name}} から外れました",
  "script.editor.jobNamePlaceholder": "例: 夜間のクリーンアップ",
  "script.editor.inline": "インライン",
  "script.editor.interpreter": "インタープリター",
  "script.editor.interpreterHelp":
    "スクリプトを実行するインタープリターです。インタープリターのパスは設定 > スクリプトで設定します。",
  "script.editor.interpreterNotFound":
    "{{command}} がこのホストに見つからないため、このスクリプトは実行できません。インストールするか、設定 > スクリプトでパスを指定してください。",
  "script.editor.interpreterUnsupported":
    "{{language}} スクリプトはこのオペレーティングシステムでは実行できません。",
  "script.editor.format": "インデントを整形",
  "script.editor.formatHelp":
    "選択した言語でスクリプトのインデントを整え直します（Shift+Alt+F）。",
  "script.editor.assistanceHint":
    "Ctrl+Space: 候補 · Tab: インデント · Shift+Alt+F: インデントを整形",
  "script.editor.injectedVariable": "Scryer の環境変数",
  "script.editor.snippet": "言語のスニペット",
  "script.editor.env.SCRYER_METADATA":
    "このインポートまたはスケジュールされたジョブを記述する JSON メタデータ。環境変数から読み取り、JSON として解析してください。",
  "script.editor.env.SCRYER_EVENT":
    "スクリプトを開始したイベント: post_import または scheduled_job。",
  "script.editor.env.SCRYER_FILE_PATH":
    "インポートされたメディアファイルのフルパス。",
  "script.editor.env.SCRYER_FACET":
    "インポートされたタイトルのメディアカテゴリ: movie、series、anime のいずれか。",
  "script.editor.env.SCRYER_TITLE_NAME": "インポートされたタイトルの名前。",
  "script.editor.env.SCRYER_TITLE_ID":
    "インポートされたタイトルの Scryer 識別子。",
  "script.editor.env.SCRYER_JOB_ID":
    "スケジュールされたジョブの Scryer 識別子。",
  "script.editor.env.SCRYER_JOB_NAME": "スケジュールされたジョブの名前。",
  "script.editor.env.SCRYER_RUN_ID":
    "このスケジュールされたジョブの実行の識別子。",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "このジョブの実行の開始方法（manual、startup、schedule など）。",
  "script.editor.inlineHelp": "スクリプトは上で選択した言語で実行されます。",
  "script.editor.filePathHelp": "Scryer ホスト上のスクリプトの絶対パス。",
  "script.editor.selectFile": "スクリプトファイルを選択",
  "script.editor.fileRequired":
    "保存する前にスクリプトファイルを選択してください。",
  "script.editor.required": "名前とスクリプトは必須です。",
  "script.editor.schedule": "スケジュール",
  "script.language.shell": "シェル",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "バッチ",
  "script.language.go": "Go",
  "script.output.filter": "出力ストリーム",
  "script.output.filter.combined": "結合",
  "script.output.filter.stdout": "標準出力",
  "script.output.filter.stderr": "標準エラー",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "実行",
  "script.schedule.kind.manual": "手動",
  "script.schedule.kind.interval": "間隔",
  "script.schedule.kind.daily": "毎日",
  "script.schedule.kind.weekly": "毎週",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Scryer の起動時にも実行",
  "script.schedule.manualHelp":
    "ジョブは「今すぐ実行」を選択したときにのみ実行されます。",
  "script.schedule.every": "間隔",
  "script.schedule.unit": "単位",
  "script.schedule.unit.minutes": "分",
  "script.schedule.unit.hours": "時間",
  "script.schedule.unit.days": "日",
  "script.schedule.minimumInterval": "最短の間隔は 1 分です。",
  "script.schedule.time": "時刻",
  "script.schedule.days": "曜日",
  "script.schedule.day.monday": "月",
  "script.schedule.day.tuesday": "火",
  "script.schedule.day.wednesday": "水",
  "script.schedule.day.thursday": "木",
  "script.schedule.day.friday": "金",
  "script.schedule.day.saturday": "土",
  "script.schedule.day.sunday": "日",
  "script.schedule.cronExpression": "Cron 式",
  "script.schedule.cronHelp": "5 つのフィールド: 分、時、日、月、曜日。",
  "script.schedule.cronUnreadable": "この式は説明できません。",
  "script.schedule.invalid": "無効なスケジュール",
  "script.schedule.nextRuns": "次回の実行",
  "script.schedule.describe.everySeconds": "{{count}} 秒ごと",
  "script.schedule.describe.everyMinute": "毎分",
  "script.schedule.describe.everyMinutes": "{{count}} 分ごと",
  "script.schedule.describe.everyHour": "毎時",
  "script.schedule.describe.everyHours": "{{count}} 時間ごと",
  "script.schedule.describe.everyDay": "毎日",
  "script.schedule.describe.everyDays": "{{count}} 日ごと",
  "script.schedule.describe.daily": "毎日 {{time}}",
  "script.schedule.describe.weekly": "{{days}} {{time}}",
  "settings.scriptInterpreters.title": "スクリプトのインタープリター",
  "settings.scriptInterpreters.description":
    "Scryer が各言語で書かれたスクリプトを実行するために使用するプログラムです。PATH 上のプログラムを使用するには、フィールドを空のままにしてください。",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "バッチ",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "Scryer のコンテナイメージにはインタープリターが含まれていません。必要なものをインストールし、これらのパスで指定してください。",
  "settings.scriptInterpreters.powershellHelp":
    "PowerShell スクリプトは pwsh（PowerShell 7）で実行されます。",
  "settings.scriptInterpreters.statusAvailable": "{{path}} に見つかりました",
  "settings.scriptInterpreters.statusNotFound":
    "{{command}} はこのホストに見つかりません。この言語のスクリプトは実行できません。",
  "settings.scriptInterpreters.statusUnsupported":
    "このオペレーティングシステムでは利用できません。",
  "settings.scriptInterpreters.containerPythonTitle":
    "コンテナに Python を追加する",
  "settings.scriptInterpreters.containerPythonSteps":
    "Scryer のイメージをベースに Python をインストールするイメージをビルドし、標準のイメージの代わりに実行します:",
  "settings.scriptInterpreters.containerPythonAfter":
    "これで、ここでパスを設定しなくても Python が見つかります。スクリプトがインポートするパッケージは同じイメージにインストールする必要があります。",
  "settings.scriptInterpreters.saved": "インタープリターのパスを保存しました",
  "lists.tab.personal": "個人",
  "lists.accounts.heading": "自分のアカウント",
  "lists.accounts.copy":
    "アカウントを接続して非公開リストやウォッチリストをフォローします。アカウントと個人リストは自分だけが閲覧できます。",
  "lists.accounts.connect": "接続",
  "lists.accounts.installProviders":
    "下で個人リストのプロバイダーをインストールして有効にしてから、ここでアカウントを接続してください。",
  "lists.plugins.heading": "リストプロバイダーのプラグイン",
  "lists.accounts.askForProviders":
    "アカウントを接続して非公開リストやウォッチリストをフォローするには、管理者にリストプロバイダーのプラグインのインストールと有効化を依頼してください。",
  "profile.listAccounts": "個人リストのアカウント",
  "profile.mediaServerAccounts": "メディアサーバーのアカウント",
  "lists.accounts.connected": "接続済み",
  "lists.accounts.reconnect": "再接続",
  "lists.accounts.connectAnother": "別のアカウントを接続",
  "lists.accounts.connectAnotherHint":
    "プロバイダーは、そこでサインインしているアカウントを接続します。別のアカウントを追加するには、プロバイダーのウィンドウでそのアカウントにサインインしてください。",
  "lists.accounts.notConnected": "未接続",
  "lists.accounts.needsReconnect": "再接続が必要",
  "lists.accounts.waiting":
    "プロバイダーのウィンドウで認証を完了してください。承認は自動的に確認されます。",
  "lists.accounts.key.checking": "プロバイダーでキーを確認しています…",
  "lists.accounts.key.where": "キーの確認場所",
  "lists.accounts.key.private":
    "キーはこのサーバーに暗号化して保存され、自分のリストにのみ使用され、二度と表示されません。",
  "lists.accounts.key.replace":
    "新しいキーを保存すると、このアカウントに保存されているキーが置き換えられます。",
  "lists.accounts.key.approval":
    "キーが受け付けられると、接続を承認するためのプロバイダーのウィンドウが開きます。",
  "lists.accounts.key.missing": "先にキーを入力してください。",
  "lists.accounts.linkFailed":
    "アカウントの接続に失敗しました。接続をやり直してください。",
  "lists.accounts.pollRetrying":
    "現在、承認を確認できませんでした。セッションの期限が切れるまで再試行します。",
  "lists.accounts.originNotAllowed":
    "このアドレスからはアカウントを接続できません。公開されたコンテナーポート、リバースプロキシ、またはホスト名経由で Scryer にアクセスしている場合は、管理者に Scryer の公開 URL を設定するよう依頼してください。それ以外の場合は、localhost または Scryer が待ち受けているアドレスで開いてください。",
  "lists.accounts.linkExpired":
    "接続セッションの期限が切れました。リストから新しい接続を開始してください。",
  "lists.accounts.popupBlocked":
    "ポップアップを許可してアカウントを承認し、再接続してください。",
  "lists.accounts.finishing": "アカウントの接続を完了しています…",
  "lists.accounts.linked": "アカウントを接続しました。",
  "lists.accounts.returnToLists": "個人リストに戻る",
  "lists.accounts.unlink": "アカウントの接続を解除",
  "lists.accounts.confirmUnlink": "解除を確認",
  "lists.accounts.unlinkHelp":
    "解除すると、このアカウントを使用する購読は削除されます。ライブラリのファイルは保持されます。",
  "lists.accounts.unlinked": "アカウントの接続を解除しました。",
  "lists.providerApps.heading": "カスタム OAuth",
  "lists.providerApps.copy":
    "既定のプロジェクトアプリは登録不要で使えます。このインスタンスから直接接続するために、独自の Trakt、AniList、MyAnimeList アプリを登録することもできます。",
  "lists.providerApps.simklDefault":
    "Simkl は既定のプロジェクトアプリを使います。",
  "lists.providerApps.useOwn": "独自のプロバイダーアプリを使用",
  "lists.providerApps.clientId": "クライアント ID",
  "lists.providerApps.clientSecret": "クライアントシークレット",
  "lists.providerApps.traktSecretHint":
    "Trakt では任意です。Trakt は PKCE でメンバーをサインインさせるため、シークレットが必要なのは旧来の Trakt アプリだけです。",
  "lists.providerApps.redirectUri": "リダイレクト URI",
  "lists.providerApps.redirectHelp":
    "このインスタンスの /lists/oauth/callback URL をプロバイダーに登録してください。シークレットを空欄にすると保存済みの値を保持します。",
  "episodeAssign.action": "エピソードに割り当て",
  "episodeAssign.dialogTitle": "エピソードに割り当て",
  "episodeAssign.dialogDescription":
    "{{name}} が属するエピソードを選んでください。Scryer はそのエピソードに合わせてファイル名を変更して配置します。",
  "episodeAssign.pendingDescription":
    "Scryer は {{name}} がどのエピソードか判断できませんでした。エピソードを選ぶと、Scryer がそこへ取り込みます。",
  "episodeAssign.unnamed": "このファイル",
  "episodeAssign.targetLabel": "エピソード",
  "episodeAssign.loadingEpisodes": "エピソードを読み込み中…",
  "episodeAssign.loadFailed": "エピソードを読み込めませんでした。",
  "episodeAssign.unchanged":
    "このファイルはすでにこのエピソードに割り当てられています。",
  "episodeAssign.suggested": "候補",
  "episodeAssign.apply": "割り当て",
  "episodeAssign.originalReleaseName": "元のリリース名",
  "episodeAssign.applying": "割り当て中…",
  "episodeAssign.replaceTitle": "このエピソードにはすでにファイルがあります",
  "episodeAssign.replaceDescription":
    "このファイルを割り当てると、エピソードのプライマリファイルになります。現在のファイルは追加ファイルとしてディスクに残ります。",
  "episodeAssign.replaceApply": "置き換えて割り当て",
  "episodeAssign.success": "ファイルを割り当てて名前を変更しました。",
  "episodeAssign.failed": "ファイルを割り当てられませんでした。",
  "episodeAssign.seasonGroup": "シーズン {{season}}",
  "episodeAssign.filterPlaceholder": "エピソードを絞り込む…",
  "episodeAssign.filterLabel": "エピソードを絞り込む",
  "episodeAssign.listLabel": "エピソード",
  "episodeAssign.noMatches": "一致するエピソードはありません。",
  "episodeAssign.selectPlaceholder": "エピソードを選択…",
  "episodeAssign.refusal.noEpisodes": "エピソードを 1 つ以上選んでください。",
  "episodeAssign.refusal.outsideTitle":
    "そのエピソードは別のタイトルに属しています。",
  "episodeAssign.refusal.primaryConflict":
    "このエピソードにはすでにプライマリファイルがあります。",
  "episodeAssign.refusal.notEpisodic":
    "エピソードに割り当てられるのはシリーズとアニメのファイルのみです。",
  "episodeAssign.refusal.unsupportedFile":
    "このファイルはエピソード間で移動できません。シリーズ映画のファイルとディスクイメージは現在の場所に残ります。",
  "episodeAssign.refusal.destinationOccupied":
    "このエピソードで生成される名前は、すでに別のファイルが使用しています。そのファイルを移動または削除してから、もう一度お試しください。",
  "episodeAssign.refusal.renameRefused":
    "Scryer はこのエピソード用のファイル名を決められませんでした。タイトルのライブラリフォルダーと命名テンプレートを確認してください。",
  "episodeAssign.refusal.renameFailed":
    "ファイルを新しい名前へ移動できませんでした。ファイルとエピソードは元のままです。",
  "pendingImports.reason.anime_numbering_ambiguous":
    "エピソード番号があいまいです",
  "pendingImports.reason.library_layout_choice_required":
    "これらのファイルは、公式のシーズンとコミュニティのシーズンのどちらにも当てはまる可能性があります",
  "pendingImports.layoutChoice.official": "ファイルは公式のシーズンを使用",
  "pendingImports.layoutChoice.community":
    "ファイルはコミュニティのシーズンを使用",
  "pendingImports.layoutChoice.failed":
    "ライブラリの番号付けを保存できませんでした。",
  "settings.lifecycleExecutionReason.playbackHold":
    "保留: このタイトルはメディアサーバーで再生中です。",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "保留: メディアサーバーに再生状況を問い合わせられませんでした。",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "保留: メディアサーバーに保存済みの視聴履歴より新しい再生があります。",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "保留: メディアサーバーの履歴に、視聴履歴の対象外のアカウントによる再生があります。",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "保留: 実行前にメディアサーバーで視聴履歴を確認できませんでした。",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "保留: 接続されたメディアサーバーに一致する項目がないため、実行前に視聴履歴を確認できませんでした。",
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "このルールは削除を行いますが、実行ごとのタイトル数の上限がないため、アクションは実行されません。評価とプレビューは引き続き行われます。処理させるには上限を設定してください。",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "保留: お気に入りを最後に読み取った後に、メディアサーバーのアカウントがこの項目、または確認したエピソードのシリーズやシーズンをお気に入りに登録しました。",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "保留: アクションの実行前に、ルールが無効化、ドライランに設定、または有効化を解除されたか、安全ゲートが閉じました。",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "未処理: 処理の直前に再確認したところ、タイトルはルールに一致しなくなっていました。",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "保留: 処理の直前に再確認したところ、ルールが判断できませんでした。次回の実行で再確認されます。",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "保留: タイトルに進行中の取得、ダウンロード、またはインポートがあります。",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "保留: タイトルに進行中の取得、ダウンロード、またはインポートがあるかどうかを Scryer が判断できませんでした。",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "保留: ストレージ容量のクリーンアップがファイルを削除しています。アクションは完了するまで待機します。",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "保留: このアクションはこの対象では実行できません（シーズンやエピソードに対するタイトル全体のアクションなど）。",
  "settings.lifecycleExecutionReason.titleMissing":
    "タイトルがライブラリになくなったため、何も行われませんでした。",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "保留: タイトルのファイルが移動中または名前変更中です。完了後にアクションが実行されます。",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "アクションのステップを使い切った以前の実行により保留されました。実行にその上限はなくなったため、次回の実行でアクションが実行されます。",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "保留: この実行で削除が繰り返し失敗したため、残りの削除は次回の実行まで待機します。",
  "settings.lifecycleExecutionReason.actionSucceeded":
    "アクションが完了しました。",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "変更なし: タイトルはすでにアクション後の状態でした。",
  "settings.lifecycleExecutionReason.retryPending":
    "アクションは一時的な可能性のある理由で失敗しました。再試行されます。",
  "settings.lifecycleExecutionReason.actionFailed":
    "アクションは失敗し、再試行されません。エラーはアクションの履歴にあります。",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "Scryer の再起動などにより、アクションは完了前に停止しました。再度実行できるように解放されました。",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "保留: 一部のファイルをこのシーズンやエピソードのエピソードに割り当てられないため、削除は安全ではありません。",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "保留: このルールが設定する品質プロファイルが、1 つのプロファイルを特定しなくなりました。名前が変更または削除されたか、2 つのプロファイルが同じ名前を使っています。",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "保留: この対象に決定されたアクションは、同じタグの追加と削除など、同時に実行できません。",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "保留: 処理の直前に再確認したところ、ルールが別のアクションを決定しました。次回の評価でこの候補が置き換えられます。",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "保留: この候補には、ルールの現在のソースで宣言されなくなったアクションが含まれているため、実行されることはありません。",
  "settings.lifecycleRuleMaxTitlesPerRun": "実行ごとのタイトル数",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "このルールが 1 回の実行で処理するタイトルの最大数です。ファイルやタイトルを削除するルールには、この上限が必要です。",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "上限なし",
  "settings.lifecycleRuleLoadRefused":
    "このルールは保存されている状態のままでは実行できません。",
  "settings.lifecycleSequenceStepMonitor": "モニタリング",
  "settings.lifecycleSequenceStepFetchSubtitles": "字幕を取得",
  "settings.lifecycleSequenceStepMoveToLibrary": "ライブラリに移動",
  "settings.lifecycleSequenceStepMoveToRoot": "ルートフォルダーに移動",
  "settings.notificationEvent.lifecycleRuleNotified":
    "ライフサイクルルールの通知",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "保留: このルールが書き込むタグが、設定 › タグで定義されなくなりました。",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "保留: 別のルールが、このルールが削除するタグを追加するか、追加するタグを削除します。",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "保留: 別のルールが最近、このタイトルのモニタリングに逆の操作を行いました。",
  "settings.lifecycleExecutionReason.actionsConflict":
    "保留: ルールが同時に実行できないアクションを決定したため、何も適用されませんでした。",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "保留: この移動が指定するライブラリが、1 つのライブラリに一致しなくなりました。",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "保留: この移動が指定するライブラリは、別の種類のタイトルを保持しています。",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "保留: この移動が指定するルートフォルダーは、タイトルのライブラリのルートではありません。",
  "settings.lifecycleExecutionReason.moveRefused":
    "保留: 移動が拒否されたか、計画が古くなりました。ファイルはそのまま残り、移動は再試行されます。",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "未処理: 判断の対象だった品質プロファイルは、もうこのタイトルのものではありません。削除されたか、オフにされました。",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "追加の品質プロファイルでは、シーズンやエピソードのファイルを削除できません。削除できるのは、そのプロファイルのタイトル全体のファイルだけです。",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "移動の計画が開始前に変わりました。次回の処理で再度計画されます。",
  "settings.lifecycleExecutionCause.blockedItems":
    "一部のファイルは、移動する前に判断が必要です。",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "移動先にこれらのファイルを置く容量がありません。",
  "error.ruleActionRequired":
    "このルールが何かを行えるように、unmonitor、delete_files、add_tags などのアクションを 1 つ以上定義してください。",
  "error.ruleActionHeadFunction":
    "アクションは関数として記述できません。代わりにルールとして記述してください。",
  "error.ruleMixesReportAndRequestHeads":
    "ルールが判定するのはメディアのリクエストか不良ファイルのレポートのどちらか一方です。レポートのヘッド（mark_bad、reject_report）は別のルールに移してください。",
  "error.ruleForeignDataReference":
    "このルールは自身のパッケージ外のデータを読み取っています。代わりに input を使用してください。",
  "error.ruleWithTargetNotAllowed":
    'このルールでは "with" で {{path}} を置き換えることはできません。判定は Scryer が観測した内容に基づく必要があります。',
  "error.ruleHeadDefinedAsFunction":
    "{{path}} は Scryer にとって意味を持つため、関数にはできません。代わりにルールとして記述してください。",
  "error.ruleQualityProfileUnknown":
    "この名前の品質プロファイルがないため、ルールで適用できません。",
  "error.ruleQualityProfileAmbiguous":
    "この名前の品質プロファイルが複数あります。ルールが 1 つのプロファイルを指定するように、いずれかの名前を変更してください。",
  "error.ruleAddedQualityProfileUnknown":
    "このルールが適用されるライブラリには、この名前の品質プロファイルを追加しているものがないため、ルールはそれをオフにできません。",
  "error.ruleAddedQualityProfileAmbiguous":
    "このルールが適用されるライブラリに、この名前の品質プロファイルが複数追加されています。ルールが1つのプロファイルを指すように、いずれかの名前を変更してください。",
  "error.ruleMonitorUnsupported":
    "このルールが適用されるライブラリで、このモニタリングの種類を受け付けるものはありません。",
  "error.ruleAudioLanguageUnknown": "Scryer はこの音声言語を認識していません。",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "実行ごとのタイトル数を設定してください。ルールの次のアクションに必要です: {{actions}}。",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "ルールにアクションが定義されていないため、何も行えません。",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "この移動が指定するライブラリは、ルールのライブラリとは別の種類のタイトルを保持しています。",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND":
    "この移動が指定するライブラリは存在しません。",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "この移動が指定するルートフォルダーは、設定済みのライブラリのルートではありません。",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "ルールはこの対象に判定もエラーも返しませんでした。",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "このルールが設定する品質プロファイルは存在しません。",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "実行ごとのタイトル数は 1 以上である必要があります。",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "実行ごとのタイトル数を設定してください。このルールは削除を行えます。",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "別の保存によって先にこのルールが変更されました。何も保存されていません。ルールを再読み込みしてもう一度お試しください。",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "このルールは、ルールが自身のアクションを宣言するようになる前に保存されたため、実行されません。再度実行するにはソースを置き換えてください。",
  "settings.refLifecycleFactsWatchedByAnyone":
    "接続済みメディアサーバーにアカウントを持つ誰かが、Scryer とのリンクの有無にかかわらず再生したかどうか。個人は特定しません",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "接続済みメディアサーバーにアカウントを持つ誰かが最後に再生した日時",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "有効なメディアサーバー上のいずれかのアカウントが再生した場合に true。アカウントが Scryer ユーザーにリンクされているかは問いません。シーズンと番組では放送済みのいずれかのエピソードが対象です。過去 48 時間以内の同期がすべての有効な接続のすべてのアカウントを読み取るまでは理由 audience_not_read で不明となり、視聴ファクトが不明な場合は通常の理由で不明になります。",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "いずれかのアカウントによる最新の再生の RFC3339 タイムスタンプ。誰も再生していない場合は理由 never_watched で値なし、再生に記録時刻がない場合は理由 play_time_missing(シーズンと番組では episode_play_time_missing)、すべてのアカウントが読み取られていない場合は audience_not_read で不明になります",
  "settings.lifecyclePreviewFacts": "ルールが読み取ったファクト",
  "uiText.tables": "テーブル",
  "uiText.table": "テーブル",
  "uiText.rows": "行",
  "uiText.restoreWarnings": "復元の警告",
  "uiText.libraryTitle": "ライブラリのタイトル",
  "uiText.sizeGiBOptional": "サイズ（GiB、任意）",
  "uiText.inputsChangedResultIsStale":
    "入力が変更されました。結果は古くなっています。",
  "uiText.incompleteScoringPreview": "不完全なスコアリングのプレビュー",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "この結果には評価エラーが含まれているため、ダウンロードの受け入れを判断できません。",
  "uiText.profile": "プロファイル:",
  "uiText.context": "コンテキスト:",
  "uiText.tags": "タグ:",
  "uiText.evaluationErrors": "評価エラー",
  "uiText.createAnIntegrationAPIKeyInWeaver":
    "Weaver で連携用の API キーを作成してください:",
  "uiText.openWeaverSecuritySettings": "Weaver のセキュリティ設定を開く",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "リンクを生成するには、上の Weaver の URL を入力し終えてください。",
  "settings.weaverLinkTitle": "Weaver との接続",
  "settings.weaverLinkConnect": "Weaver に接続",
  "settings.weaverLinkConnectAgain": "再接続",
  "settings.weaverLinkDisconnect": "接続を解除",
  "settings.weaverLinkLinkedAt": "{{date}} に接続",
  "settings.weaverLinkScopeRead": "読み取りのみ",
  "settings.weaverLinkScopeControl": "ダウンロードの管理",
  "settings.weaverLinkScopeAdmin": "フルアクセス",
  "settings.weaverLinkSaveFirst":
    "接続する前にクライアントを保存してください。",
  "settings.weaverLinkConnected": "Weaver に接続しました。",
  "settings.weaverLinkDisconnected": "Weaver との接続を解除しました。",
  "settings.downloadClientWeaverBrowserUrl": "ブラウザーでの Weaver のアドレス",
  "settings.downloadClientWeaverBrowserUrlHelp":
    "ブラウザーが Scryer とは別のアドレスで Weaver を開く場合に設定します。空欄にすると上のアドレスを使用します。",
  "uiText.discoveringProwlarrIndexers":
    "Prowlarr のインデクサーを検出しています…",
  "uiText.sponsor": "スポンサー",
  "uiText.social": "ソーシャル",
  "uiText.kbps": "kbps",
  "uiText.forced": "[強制]",
  "uiText.default": "[デフォルト]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "ファイルをエピソードまたはシリーズの映画に照合:",
  "uiText.openDownloadClientsSettings": "ダウンロードクライアントの設定を開く",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "このダウンロードにはアーカイブが含まれています。メディアファイルを割り当てる前に展開してください。",
  "uiText.extractArchivesPreview": "アーカイブを展開してプレビュー",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "このダウンロードの動画ファイルには、認識できる拡張子がありません。",
  "uiText.queueing": "キューに追加しています…",
  "uiText.more": "件",
  "uiText.noSubs": "字幕なし",
  "uiText.mON": "監視",
  "uiText.oAuthApplications": "OAuth アプリケーション",
  "uiText.jellyfinPluginOAuth": "Jellyfin プラグインの OAuth",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "Jellyfin プラグイン用の独立した OAuth クライアントを作成します。Jellyfin のメディアサーバー接続やアカウントの紐付けは不要です。",
  "uiText.oAuthClient": "OAuth クライアント:",
  "uiText.automaticAccountLinking": "アカウントの自動紐付け:",
  "uiText.accountLinkingCannotUseThisPublicURL":
    "アカウントの紐付けにはこの公開 URL を使用できません:",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "プラグインはサインインできますが、これが修正されるまではライブラリへのアクセスのみを許可します。",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "Jellyfin プラグインとして複数の OAuth クライアントが登録されています。プラグインがサインインする前に、1 つを残してすべて削除してください。",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "このクライアントにはコールバック URL が登録されていません。編集してプラグインのコールバックを追加してください。",
  "uiText.publicJellyfinBaseURL": "Jellyfin の公開ベース URL",
  "uiText.createJellyfinPluginClient":
    "Jellyfin プラグインのクライアントを作成",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Jellyfin プラグインの OAuth クライアントの照合を保留中",
  "uiText.retryClientList": "クライアント一覧を再試行",
  "uiText.managedApplications": "管理対象のアプリケーション",
  "uiText.managedByScryer": "Scryer が管理",
  "uiText.customApplications": "カスタムアプリケーション",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "カスタム OAuth アプリケーションは登録されていません。",
  "uiText.displayName": "表示名",
  "uiText.hTTPSCallbackURLs": "HTTPS コールバック URL",
  "uiText.oneExactHTTPSURLPerLine": "1 行に 1 つの正確な HTTPS URL。",
  "uiText.multiFactorAuthentication": "多要素認証",
  "uiText.local": "· ローカル",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "セットアップには、選択した Emby Connect ユーザーがローカル管理者である必要があります。",
  "uiText.embyConnectUsernameOrEmail":
    "Emby Connect のユーザー名またはメールアドレス",
  "uiText.embyServer": "Emby サーバー",
  "uiText.remote": "· リモート",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "ユーザーに Emby Connect でのサインインを許可",
  "uiText.testConnect": "Connect をテスト",
  "uiText.defaultPermissions": "デフォルトの権限",
  "uiText.allowed": "許可",
  "uiText.denied": "拒否",
  "uiText.aPIKeys": "API キー",
  "uiText.copyThisKeyNow": "今すぐこのキーをコピーしてください",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "セキュリティのため、Scryer はこのキーを再表示しません。",
  "uiText.copyKey": "キーをコピー",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "現在のセキュリティポリシーにより、API キーの作成は無効になっています。",
  "uiText.loadingAPIKeys": "API キーを読み込んでいます…",
  "uiText.noAPIKeysYet": "API キーはまだありません。",
  "uiText.expires": "有効期限",
  "uiText.sponsorButton": "スポンサーボタン",
  "uiText.showTheSponsorLinkInTheNavigationFooter":
    "ナビゲーションのフッターにスポンサーリンクを表示します。",
  "uiText.connectedApps": "接続済みのアプリ",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "あなたとして Scryer にアクセスすることを承認した OAuth 連携。",
  "uiText.noConnectedApps": "接続済みのアプリはありません。",
  "uiText.authorized": "承認日時:",
  "uiText.lastUsed": "最終使用:",
  "uiText.revoke": "取り消し",
  "uiText.linkEmbyAccount": "Emby アカウントを紐付け",
  "uiText.verifyAccountSecurity": "アカウントのセキュリティを確認",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "パスキー、TOTP、リカバリーコードを管理する前に、現在の認証要素を確認してください。",
  "uiText.tOTPOrRecoveryCode": "TOTP またはリカバリーコード",
  "uiText.verifyPassword": "パスワードを確認",
  "uiText.verifyWithPasskey": "パスキーで確認",
  "uiText.verifyCode": "コードを確認",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "このアカウントには利用可能な再認証の要素がありません。サインアウトして再度サインインしてから、アカウントのセキュリティの変更を再試行してください。",
  "uiText.managedByThePackAuthor": "パックの作成者が管理しています。",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "メディアサーバー（Jellyfin など）に通知するには、まず次を作成してください:",
  "uiText.mediaServerConnection": "メディアサーバー接続",
  "uiText.enterDetailsManually": "詳細を手動で入力",
  "uiText.bundle": "バンドル",
  "uiText.filesystem": "ファイルシステム",
  "uiText.serviceHealth": "サービスの状態",
  "uiText.datastore": "データストア",
  "uiText.migration": "移行",
  "uiText.indexerStatsLast24h": "インデクサーの統計（過去 24 時間）",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "件数は Scryer が送信したリクエストを対象としています。Prowlarr の子インデクサーの件数には、Prowlarr が内部で行うリクエストは含まれません。",
  "uiText.lastQuery": "最後のクエリ:",
  "uiText.observedCallsToday": "本日の観測された呼び出し:",
  "uiText.since": "(開始:",
  "uiText.observedSince": "観測開始",
  "uiText.searchRuns": "検索の実行:",
  "uiText.failed": "件失敗)",
  "uiText.providerAPIUsage": "プロバイダーの API 使用量:",
  "uiText.providerGrabUsage": "プロバイダーの取得使用量:",
  "uiText.noIndexerActivityInTheLast24Hours":
    "過去 24 時間にインデクサーのアクティビティはありません。",
  "uiText.eventsLoaded": "件のイベントを読み込み済み",
  "uiText.movie": "映画",
  "uiText.wantedItem": "未取得の項目",
  "uiText.confirmItSYou": "本人確認",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "サインインを完了するには、登録済みの認証要素で確認してください。",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead":
    "代わりに認証アプリまたはリカバリーコードを使用",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "パスキーを使用できない場合は、管理者に連絡してアカウントを復旧してください。",
  "uiText.backToSignIn": "サインインに戻る",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "パスキーまたは認証アプリでアカウントを保護しましょう。",
  "uiText.createAPasskey": "パスキーを作成",
  "uiText.useAnAuthenticatorAppInstead": "代わりに認証アプリを使用",
  "uiText.keepMeSignedIn": "サインインしたままにする",
  "uiText.signInWithEmby": "Emby でサインイン",
  "uiText.completingAuthorization": "承認を完了しています…",
  "uiText.scopes": "スコープ",
  "uiText.libraryAccess": "ライブラリへのアクセス",
  "uiText.jellyfinAccountLinking": "Jellyfin アカウントの紐付け",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "アカウントの紐付けは許可されていません: 対象となる Jellyfin 接続がありません。",
  "uiText.retryValidation": "検証を再試行",
  "uiText.deny": "拒否",
  "uiText.isReadyToApply": "を適用する準備ができました。",
  "uiText.installedRulePacks": "インストール済みのルールパック",
  "uiText.pack": "パック",
  "uiText.lastUpdated": "最終更新",
  "uiText.autoUpdate": "自動更新",
  "uiText.available": "利用可能",
  "uiText.updateFailed": "更新に失敗しました",
  "uiText.check": "確認",
  "uiText.removedUpstream": "上流で削除済み",
  "uiText.serviceIsRestarting": "サービスを再起動しています…",
  "uiText.noArt": "アートなし",
  "uiText.loadingView": "ビューを読み込んでいます…",
  "uiText.loadingLibrary": "ライブラリを読み込んでいます…",
  "uiText.checkingYourTitlesAndLibrarySetup":
    "タイトルとライブラリの設定を確認しています。",
  "uiText.currentDownload": "現在のダウンロード:",
  "uiText.state": "状態:",
  "uiText.pageNotFound": "ページが見つかりません",
  "uiText.thePageYouRequestedDoesNotExist":
    "リクエストしたページは存在しません。",
  "uiText.goToHome": "ホームに移動",
  "uiText.liveServiceOutput": "サービスのライブ出力",
  "uiText.buffered": "件をバッファー済み",
  "uiText.line": "行",
  "uiText.streamLive": "ライブ",
  "uiText.streamDisconnected": "切断",
  "uiText.liveTailNotice":
    "ライブモードでは、バッファー済みの {{buffered}} 件のうち最新の {{shown}} 行を表示しています。さらに履歴を確認するには、一時停止するか絞り込んでください。",
  "uiText.shown": "件を表示 ·",
  "uiText.matching": "件が一致",
  "uiText.noLogsAvailableYet": "ログはまだありません。",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "この旧形式のテキストログ行には JSON イベントのペイロードがありません。",
  "uiText.aPIExplorerIsUnavailable": "API エクスプローラーは利用できません。",
  "uiText.home": "ホーム",
  "uiText.managedTRaSHGuides": "管理対象の TRaSH Guides",
  "uiText.scoreOnlyLocalePackFor": "スコアのみのロケールパック:",
  "routeError.notFoundDetail": "お探しのページは存在しないか、移動されました。",
  "routeError.requestFailed": "リクエストに失敗しました",
  "routeError.serverStatus": "サーバーがエラーを返しました（{{status}}）。",
  "routeError.somethingWrong": "問題が発生しました",
  "routeError.unexpected": "予期しないエラー",
  "routeError.unknownDetail":
    "このページの読み込み中に不明なエラーが発生しました。",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "スコアリングのプレビューのみです。このルールの保存、ダウンロードの受け入れ、履歴の作成は行いません。",
  "rules.previewDraftSafety":
    "スコアリングのプレビューのみです。この下書きの保存、ダウンロードの受け入れ、履歴の作成は行いません。",
  "uiAttr.18_and_over": "18 歳以上",
  "uiAttr.My_Indexer": "マイインデクサー",
  "uiAttr.Select_provider": "プロバイダーを選択",
  "uiAttr.My_Download_Client": "マイダウンロードクライアント",
  "uiAttr.Social_links": "ソーシャルリンク",
  "uiAttr.Cancel_import": "インポートをキャンセル",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "キュー内または実行中のインポートを停止します。元のファイルは保持され、インポートの一時的な出力のみが削除されます。",
  "uiAttr.Calendar_monitoring_filter": "カレンダーのモニタリングフィルター",
  "uiAttr.Calendar_media_types": "カレンダーのメディアタイプ",
  "uiAttr.Refresh_requests": "リクエストを更新",
  "uiAttr.Request_filters": "リクエストのフィルター",
  "uiAttr.Level": "レベル",
  "uiAttr.Filter_log_text": "ログのテキストを絞り込む…",
  "uiAttr.App": "アプリ",
  "uiAttr.Replace_in_progress_download":
    "進行中のダウンロードを置き換えますか？",
  "uiAttr.API_explorer": "API エクスプローラー",
  "uiAttr.Search_movies_shows_and_anime": "映画、番組、アニメを検索",
  "uiAttr.Library_title": "ライブラリのタイトル",
  "uiAttr.Episode": "エピソード",
  "uiAttr.Unknown": "不明",
  "uiAttr.New_API_key": "新しい API キー",
  "uiAttr.e_g_Home_automation": "例: ホームオートメーション",
  "uiAttr.Expires": "有効期限",
  "uiAttr.Revoke_API_key": "API キーを取り消しますか？",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL":
    "Jellyfin プラグインのコールバック URL をコピー",
  "uiAttr.Example_integration": "連携の例",
  "uiAttr.Enabled": "有効",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "無効にすると、このアプリケーションの既存の許可とトークンがすべて直ちに取り消されます。",
  "uiAttr.Delete_OAuth_application": "OAuth アプリケーションを削除しますか？",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "このアプリケーションを削除すると、既存の OAuth の許可とトークンが直ちに取り消されます。この操作は元に戻せません。",
  "uiAttr.Copy_OAuth_client_ID": "OAuth クライアント ID をコピー",
  "uiAttr.Current_password": "現在のパスワード",
  "uiAttr.TOTP_or_recovery_code": "TOTP またはリカバリーコード",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "API キーをシステム設定のユーザーに制限",
  "uiAttr.Require_MFA_for_Emby_login": "Emby ログインに MFA を必須にする",
  "uiAttr.Show_Sponsor_button": "スポンサーボタンを表示",
  "uiAttr.Permissions": "権限",
  "uiAttr.Block_releases_over_100_GiB": "100 GiB を超えるリリースをブロック",
  "uiAttr.My_Webhook": "マイ Webhook",
  "uiAttr.Installed_rule_packs": "インストール済みのルールパック",
  "uiAttr.Apply_rule_pack_update": "ルールパックの更新を適用",
  "uiAttr.Uninstall_rule_pack": "ルールパックをアンインストール",
  "uiAttr.Select_a_server": "サーバーを選択",
  "uiAttr.Preparing_authorization": "承認を準備中",
  "uiAttr.Granted_scopes": "許可されたスコープ",
  "uiAttr.Authenticator_or_recovery_code": "認証アプリまたはリカバリーコード",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "認証アプリのコードまたはリカバリーコードを入力してください。",
  "catalog.summary.movie": "{{formattedCount}} タイトル",
  "catalog.summary.movies": "{{formattedCount}} タイトル",
  "catalog.summary.series": "{{formattedCount}} シリーズ",
  "catalog.summary.anime": "{{formattedCount}} アニメ",
  "requests.queueTitle": "リクエストキュー",
  "requests.type.label": "リクエストの種類",
  "requests.type.all": "すべての種類",
  "requests.type.title": "作品リクエスト",
  "requests.type.reports": "ファイルの問題報告",
  "requests.type.report": "ファイルの問題報告",
  "requests.loadOlderReports": "以前の報告を読み込む",
  "requests.noMatchingQueueItems":
    "この絞り込み条件に一致する項目はありません。",
  "requests.myTitle": "自分のリクエスト",
  "requests.myCopy":
    "Scryer にリクエストしたタイトルを確認できます。利用可能になると通知されます。",
  "requests.facetFilter.label": "メディアの種類",
  "requests.status.dismissed": "却下済み",
  "label.movie": "映画",
  "label.all": "すべて",
  "calendar.locale": "ja",
  "calendar.today": "今日",
  "calendar.month": "月",
  "calendar.week": "週",
  "calendar.type.anime": "アニメ",
  "calendar.type.movie": "映画",
  "calendar.type.series": "シリーズ",
  "calendar.notReleased": "未公開",
  "calendar.seasonEpisode": "シーズン {{season}}、エピソード {{episode}}",
  "calendar.episode": "エピソード {{episode}}",
  "calendar.library": "ライブラリ: {{library}}",
  "calendar.typeLabel": "種類: {{type}}",
  "calendar.notMonitored": "（モニタリング対象外）",
  "calendar.watchOptionsFor": "{{title}}の視聴オプション",
  "calendar.dateAtTime": "{{date}} {{time}}",
  "oauth.ui.OAuth_application_updated":
    "OAuth アプリケーションを更新しました。",
  "oauth.ui.OAuth_application_created":
    "OAuth アプリケーションを作成しました。",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "有効な公開 HTTPS の Jellyfin ベース URL を入力してください。",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "複数のカスタム OAuth クライアントがこの Jellyfin コールバックを使用しています。続行する前に重複を削除してください。",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "Jellyfin プラグインの OAuth クライアントはすでに設定されています。",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "作成の結果が不明です。再度作成できるようにする前に、OAuth アプリケーションを再読み込みしています。",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "Jellyfin プラグインの OAuth クライアントを作成しました。",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "OAuth アプリケーションを削除し、その許可を取り消しました。",
  "oauth.ui.reconciling_the_created_client": "作成したクライアントを照合中",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "あいまい: 複数のカスタムクライアントがこのコールバックを使用しています。続行する前に重複を削除してください",
  "oauth.ui.not_configured_for_this_callback":
    "このコールバック用に設定されていません",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "あいまい: 対象となる複数の Jellyfin 接続がこの公開 URL に一致します",
  "oauth.ui.connection_status_unavailable": "接続の状態を取得できません",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "接続の紐付けを確認するには公開 HTTPS URL を入力してください",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "紐付けが有効で、API キーとこの公開 URL を持つ、有効な Jellyfin 接続がちょうど 1 つ必要です",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "正確なコールバックを導き出すには、公開 HTTPS URL を入力してください。",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "Scryer の組み込みのネイティブコールバックポリシーを使用します。",
  "oauth.ui.Register_an_application": "アプリケーションを登録",
  "oauth.ui.Save_application": "アプリケーションを保存",
  "oauth.ui.Create_application": "アプリケーションを作成",
  "oauth.ui.Delete_application": "アプリケーションを削除",
  "rules.template.freeleech-bonus.title": "フリーリーチのリリースを優遇",
  "rules.template.freeleech-bonus.description":
    "Torznab インデクサーのフリーリーチのリリースに 500 ポイントを加算します",
  "rules.template.halfleech-bonus.title": "ハーフリーチのリリースを優遇",
  "rules.template.halfleech-bonus.description":
    "ハーフリーチ（ダウンロード 50%）のリリースに 200 ポイントを加算します",
  "rules.template.well-seeded-bonus.title": "シーダーの多いトレントを優先",
  "rules.template.well-seeded-bonus.description":
    "シーダーが 10 以上のリリースを優遇し、3 未満のリリースにペナルティを与えます。数は、リリースが見つかったときまたは取得したときにインデクサーが掲載していたものです",
  "rules.template.block-exe-torrents.title": ".exe のトレントを除外",
  "rules.template.block-exe-torrents.description":
    "タイトルに実行ファイルの拡張子を含むトレントに強いペナルティを与えます",
  "rules.template.prefer-web-dl.title": "WEBRip より WEB-DL を優先",
  "rules.template.prefer-web-dl.description":
    "ソースが WEB-DL のリリースを 100 ポイント優遇します",
  "rules.template.prefer-hevc.title": "HEVC を優先",
  "rules.template.prefer-hevc.description":
    "HEVC のリリースを 100 ポイント優遇し、4K の x264 に 200 ポイントのペナルティを与えます",
  "rules.template.size-limits.title":
    "コンパクトなリリースを優先し、大きすぎるものにペナルティ",
  "rules.template.size-limits.description":
    "5 GiB 未満のリリースを優遇し、100 GiB を超えるものに -10000 を適用します",
  "rules.template.prefer-atmos-audio.title": "Atmos 音声を優先",
  "rules.template.prefer-atmos-audio.description":
    "Atmos のリリースに小さなボーナスを与え、Atmos がない場合は軽いペナルティを与えます",
  "rules.template.release-group-scores.title": "リリースグループを優先",
  "rules.template.release-group-scores.description":
    "指定したグループのリリースを優遇します。負のスコアを使うと、代わりにペナルティを与えます",
  "rules.template.block-old-releases.title": "1 年以上前のリリースにペナルティ",
  "rules.template.block-old-releases.description":
    "見つかったときまたは取得したときに 365 日を超えていたリリースに強いペナルティを与えます。経過日数は取得時点で固定されるため、ライブラリに置かれているだけでファイルが古くなることはありません。経過日数が不明なリリースにはペナルティを与えません",
  "rules.template.block-obfuscated-retagged.title":
    "難読化または再タグ付けされたリリースにペナルティ",
  "rules.template.block-obfuscated-retagged.description":
    "正規化された難読化または再タグ付けのシグナルがあるリリースに強いペナルティを与えます",
  "rules.template.block-hardcoded-subs.title": "ハードコード字幕にペナルティ",
  "rules.template.block-hardcoded-subs.description":
    "ハードコード（焼き込み）字幕のあるリリースに強いペナルティを与えます",
  "rules.category.All": "すべて",
  "rules.category.Torrent": "トレント",
  "rules.category.Quality": "品質",
  "rules.category.Size": "サイズ",
  "rules.category.Audio": "音声",
  "rules.category.Groups": "グループ",
  "rules.category.Penalties": "ペナルティ",
  "jobs.builtin.LibraryScanMovies.name": "ライブラリスキャン: 映画",
  "jobs.builtin.LibraryScanMovies.description":
    "映画ライブラリをスキャンし、不足している映画ファイルをインポートします。",
  "jobs.builtin.LibraryScanSeries.name": "ライブラリスキャン: シリーズ",
  "jobs.builtin.LibraryScanSeries.description":
    "シリーズライブラリをスキャンし、エピソードのファイルを照合します。",
  "jobs.builtin.LibraryScanAnime.name": "ライブラリスキャン: アニメ",
  "jobs.builtin.LibraryScanAnime.description":
    "アニメライブラリをスキャンし、エピソードのファイルを照合します。",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "バックグラウンドのライブラリ更新: 映画",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "新しく見つかったフォルダーやファイルを対象とする、軽量な映画ライブラリの更新です。",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "バックグラウンドのライブラリ更新: シリーズ",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "新しいフォルダーと追加されたファイルの変更を検出する、軽量なシリーズの更新です。",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name":
    "バックグラウンドのライブラリ更新: アニメ",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "新しいフォルダーと追加されたファイルの変更を検出する、軽量なアニメの更新です。",
  "jobs.builtin.ProwlarrSync.name": "Prowlarr 同期",
  "jobs.builtin.ProwlarrSync.description":
    "有効な管理対象の Prowlarr 親を同期し、子インデクサーを照合します。",
  "jobs.builtin.RssSync.name": "RSS 同期",
  "jobs.builtin.RssSync.description":
    "有効なインデクサーから RSS フィードを取得し、新しいリリースを評価します。",
  "jobs.builtin.SubtitleSearch.name": "字幕の検索",
  "jobs.builtin.SubtitleSearch.description":
    "モニタリング中のメディアの不足している字幕を検索します。",
  "jobs.builtin.PluginRegistryRefresh.name": "プラグインカタログの更新",
  "jobs.builtin.PluginRegistryRefresh.description":
    "インストール済みのプラグインカタログのメタデータを更新します。",
  "jobs.builtin.Housekeeping.name": "ハウスキーピング",
  "jobs.builtin.Housekeeping.description":
    "古いレコードを整理し、期限切れの成果物を削除します。",
  "jobs.builtin.HealthChecks.name": "ヘルスチェック",
  "jobs.builtin.HealthChecks.description":
    "設定済みのシステムのヘルスチェックを実行します。",
  "jobs.builtin.AutoBackup.name": "自動バックアップ",
  "jobs.builtin.AutoBackup.description":
    "毎日バックアップのスナップショットを作成し、成功した最新の自動バックアップを保持します。",
  "jobs.builtin.PendingReleaseProcessing.name": "保留中のリリースの処理",
  "jobs.builtin.PendingReleaseProcessing.description":
    "互換性のためのジョブです。保留中のリリースは RSS 同期の際に再評価されます。",
  "jobs.builtin.StagedNzbPrune.name": "ステージングされた NZB の整理",
  "jobs.builtin.StagedNzbPrune.description":
    "期限切れのステージングされた NZB の成果物を削除します。",
  "jobs.builtin.FullHashBackfill.name": "完全ハッシュのバックフィル",
  "jobs.builtin.FullHashBackfill.description":
    "重複検出と移動の検証で比較できるように、不足しているファイル全体のコンテンツハッシュをゆっくり計算します。",
  "jobs.builtin.DiscoverySync.name": "ディスカバリーの同期",
  "jobs.builtin.DiscoverySync.description":
    "ローカルのディスカバリーの鮮度を評価し、SMG のディスカバリーのスナップショットを更新します。",
  "jobs.builtin.ArtworkEncoding.name": "アートワークのエンコード",
  "jobs.builtin.ArtworkEncoding.description":
    "保留中のアートワークを夜間にエンコードします。「今すぐ実行」は夜間の時間帯より優先されます。",
  "jobs.builtin.TitleImageCacheRefresh.name": "タイトル画像キャッシュの更新",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "SMG からリモートのアートワーク URL を更新し、ローカルで処理したタイトル画像を再構築します。",
  "jobs.builtin.TitleDeletion.name": "タイトルの削除",
  "jobs.builtin.TitleDeletion.description":
    "選択したタイトルをカタログから削除します。",
  "jobs.builtin.LibraryDeletion.name": "ライブラリの削除",
  "jobs.builtin.LibraryDeletion.description":
    "ライブラリを削除し、そのタイトルをカタログから削除します。ディスク上のファイルは残ります。",
  "jobs.builtin.TitleRename.name": "タイトルの名前変更",
  "jobs.builtin.TitleRename.description":
    "選択したタイトルのファイル名を変更します。",
  "jobs.builtin.MediaFileRescore.name": "ファイルのスコアを更新",
  "jobs.builtin.MediaFileRescore.description":
    "選択したファイルを現在のスコアリングルールで評価します。",
  "jobs.builtin.MediaFileDeletion.name": "メディアファイルの削除",
  "jobs.builtin.MediaFileDeletion.description":
    "メディアファイルをディスクとカタログから削除します。",
  "jobs.builtin.RecycleBinRestore.name": "ごみ箱からの復元",
  "jobs.builtin.RecycleBinRestore.description":
    "ごみ箱のファイルをライブラリに復元します。",
  "jobs.builtin.RecycleBinPurge.name": "ごみ箱の完全削除",
  "jobs.builtin.RecycleBinPurge.description":
    "選択したごみ箱のファイルを完全に削除します。",
  "jobs.builtin.AcquisitionSearch.name": "取得の検索",
  "jobs.builtin.AcquisitionSearch.description":
    "選択した未取得/アップグレードの範囲を対象とするインタラクティブな取得検索です。",
  "jobs.builtin.ReleaseGrab.name": "リリースの取得",
  "jobs.builtin.ReleaseGrab.description":
    "オペレーターが選んだ 1 つのリリースを、バックグラウンドでダウンロードクライアントに渡します。",
  "jobs.builtin.ApplicationUpgrade.name": "アプリケーションのアップグレード",
  "jobs.builtin.ApplicationUpgrade.description":
    "署名済みのアプリケーションのアップグレードをダウンロードし、検証して適用します。",
  "jobs.builtin.LifecycleRuleEvaluation.name": "ライフサイクルルールの評価",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "スケジュールに従ってリクエストのリースを開始し、期限切れにします。各ライフサイクルルールは独自のスケジュールで評価されます。今すぐ実行すると有効なすべてのルールを評価しますが、アクションは実行しません。",
  "jobs.builtin.MediaServerSignalSync.name": "メディアサーバーの信号の同期",
  "jobs.builtin.MediaServerSignalSync.description":
    "有効なメディアサーバー接続で、確認済みのリンクされたアカウントの再生状態を読み取り、正規化された視聴の信号として保存します。",
  "jobs.builtin.ListSync.name": "リストの同期",
  "jobs.builtin.ListSync.description":
    "同期時期の来たリストの購読を読み取り、各リストの設定に従ってタイトルを追加、リクエスト、または記録します。",
  "jobs.builtin.LocationOperation.name": "場所の操作",
  "jobs.builtin.LocationOperation.description":
    "タイトルのコンテンツとカタログ上の配置を、ルートやライブラリの間で移動します。",
  "jobs.builtin.ExternalRuleImport.name": "外部ルールのインポート",
  "jobs.builtin.ExternalRuleImport.description":
    "Sonarr や Radarr のカスタムフォーマット、または Maintainerr のルールグループを、無効なルールとしてインポートします。",
  "jobs.builtin.DownloadImport.name": "ダウンロードのインポート",
  "jobs.builtin.DownloadImport.description":
    "完了したダウンロードをライブラリにインポートします。",
  "jobs.builtin.ManualImport.name": "手動インポート",
  "jobs.builtin.ManualImport.description":
    "手動インポートで選んだファイルをインポートします。",
  "jobs.builtin.WantedWalk.name": "ウォンテッドの巡回",
  "jobs.builtin.WantedWalk.description":
    "期限が来たウォンテッド項目をインデクサーで検索します。",
  "jobs.builtin.PosterOverlayReconcile.name": "ポスターオーバーレイの更新",
  "jobs.builtin.PosterOverlayReconcile.description":
    "定期確認。各ポスターオーバーレイをタイトルとライブラリに合わせて最新にします。",
  "jobs.builtin.MediaServerPlaybackReconcile.name":
    "メディアサーバーの再生照合",
  "jobs.builtin.MediaServerPlaybackReconcile.description":
    "ライブラリのタイトルとエピソードを各メディアサーバーの項目と照合します。",
  "jobs.builtin.TitleHydration.name": "タイトルのメタデータ更新",
  "jobs.builtin.TitleHydration.description":
    "更新時期になったタイトルのメタデータを取得します。",
  "jobs.builtin.BackupRestore.name": "バックアップの復元",
  "jobs.builtin.BackupRestore.description":
    "アップロードされたバックアップを確認するか、次回の再起動時にこのインスタンスのデータと置き換えるよう準備します。",
  "jobs.builtin.InteractiveReleaseSearch.name": "インタラクティブ検索",
  "jobs.builtin.InteractiveReleaseSearch.description":
    "1 つのタイトル、または入力したクエリのリリースをインデクサーで検索します。",
  "jobs.builtin.ExternalImportWarmup.name": "インポート元の読み込み",
  "jobs.builtin.ExternalImportWarmup.description":
    "インポートの前に Sonarr、Radarr、Prowlarr からタイトルと設定を読み込みます。",
  "jobs.builtin.Transcode.name": "トランスコード",
  "jobs.builtin.Transcode.description":
    "トランスコードプロファイルで 1 つのメディアファイルを再エンコードします。",
  "jobs.builtin.CustomJob.name": "カスタムジョブ",
  "jobs.builtin.CustomJob.description":
    "ユーザー定義のスクリプトを独自のスケジュールで実行します。",
  "jobs.builtinText.Manual_only": "手動のみ",
  "jobs.builtinText.Daily_at_configured_local_time":
    "毎日、設定したローカル時刻",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "動的なディスカバリー評価（毎日の補完実行あり）",
  "jobs.scheduleText.intervalInWindow":
    "{{interval}}、{{start}}–{{end}}（ホストのローカル時刻）",
  "jobs.builtinText.Re_evaluated_during_RSS_sync": "RSS 同期の際に再評価",
  "jobs.scheduleText.indexerPaced":
    "インデクサーごとにスケジューラーが調整（目標 {{minutes}} 分）",
  "jobs.builtinText.Based_on_subtitle_settings_interval":
    "字幕設定の間隔に基づく",
  "jobs.scheduleText.overlaySettings":
    "オーバーレイの同期設定に基づく、{{start}}–{{end}}（ホストのローカル時刻）",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "保留中のアートワークをエンコードします。「今すぐ実行」は夜間の時間帯より優先されます。保留中のアートワークを待機中です。",
  "providerConfig.Known_provider": "既知のプロバイダー",
  "providerConfig.Base_URL": "ベース URL",
  "providerConfig.API_Key": "API キー",
  "providerConfig.API_key": "API キー",
  "providerConfig.API_Path": "API パス",
  "providerConfig.API_path": "API パス",
  "providerConfig.Host": "ホスト",
  "providerConfig.Hostname": "ホスト名",
  "providerConfig.Port": "ポート",
  "providerConfig.Username": "ユーザー名",
  "providerConfig.Password": "パスワード",
  "providerConfig.Category": "カテゴリ",
  "providerConfig.Categories": "カテゴリ",
  "providerConfig.Tags": "タグ",
  "providerConfig.Priority": "優先度",
  "providerConfig.Default": "デフォルト",
  "providerConfig.Custom": "カスタム",
  "providerConfig.None": "なし",
  "providerConfig.Timeout": "タイムアウト",
  "providerConfig.Request_timeout": "リクエストのタイムアウト",
  "providerConfig.Use_SSL": "SSL を使用",
  "providerConfig.Verify_SSL": "SSL を検証",
  "providerConfig.Verify_SSL_certificate": "SSL 証明書を検証",
  "providerConfig.URL_Base": "URL ベース",
  "providerConfig.URL_base": "URL ベース",
  "providerConfig.URL_Path": "URL パス",
  "providerConfig.Download_directory": "ダウンロードディレクトリ",
  "providerConfig.Completed_directory": "完了ディレクトリ",
  "providerConfig.Polling_interval": "ポーリング間隔",
  "providerConfig.Rate_limit": "レート制限",
  "providerConfig.Search_limit": "検索の上限",
  "providerConfig.Page_size": "ページサイズ",
  "providerConfig.Proxy": "プロキシ",
  "providerConfig.Enable_RSS": "RSS を有効化",
  "providerConfig.Enable_search": "検索を有効化",
  "providerConfig.Seed_ratio": "シード比率",
  "providerConfig.Seed_time": "シード時間",
  "providerConfig.Minimum_seeders": "最小シーダー数",
  "providerConfig.about": "{{label}} について",
  "providerConfig.browse": "{{label}} を参照",
  "providerConfig.select": "{{label}} を選択",
  "jobs.artworkWindow":
    "毎日 {{start}}–{{end}}（ホストのローカル時刻）。ホストの現在時刻 {{clock}}",
  "uiAttr.Replace_download": "ダウンロードを置き換え",
  "uiAttr.Keep_current": "現在のものを維持",
  "uiAttr.Revoke_key": "キーを取り消し",
  "uiAttr.Cancel": "キャンセル",
  "uiAttr.All": "すべて",
  "uiAttr.Global": "グローバル",
  "uiAttr.Apply_update": "更新を適用",
  "uiAttr.Uninstall": "アンインストール",
  "uiAttr.Back": "戻る",
  "permissions.MANAGE_USERS": "ユーザーの管理",
  "permissions.MANAGE_PERMISSIONS": "権限の管理",
  "permissions.MANAGE_SYSTEM_SETTINGS": "システム設定の管理",
  "permissions.MANAGE_CATALOG_SETTINGS": "カタログ設定の管理",
  "permissions.MANAGE_LISTS": "リストの管理",
  "permissions.VIEW": "閲覧",
  "permissions.MANAGE_TITLES": "タイトルの管理",
  "permissions.RESOLVE_IMPORTS": "インポートの解決",
  "permissions.MANAGE_LIBRARY": "ライブラリの管理",
  "permissions.REQUEST": "リクエスト",
  "permissions.AUTO_APPROVE_REQUESTS": "リクエストの自動承認",
  "permissions.MANAGE_SUBTITLES": "字幕の管理",
  "permissions.selectAll": "すべて選択",
  "permissions.unselectAll": "すべて選択解除",
  "permissions.includedBy": "「{{permission}}」に含まれます",
  "permissions.facet.MOVIE": "映画",
  "permissions.facet.SERIES": "シリーズ",
  "permissions.facet.ANIME": "アニメ",
  "apiKeys.ui.Revoked": "取り消し済み",
  "apiKeys.ui.Expired": "期限切れ",
  "apiKeys.ui.Policy_disabled": "ポリシーにより無効",
  "apiKeys.ui.Active": "有効",
  "apiKeys.ui.Enter_a_name_for_this_API_key":
    "この API キーの名前を入力してください。",
  "apiKeys.ui.API_key_copied": "API キーをコピーしました",
  "apiKeys.ui.Copy_API_key": "API キーをコピー",
  "apiKeys.ui.30_days": "30 日",
  "apiKeys.ui.90_days": "90 日",
  "apiKeys.ui.1_year": "1 年",
  "apiKeys.ui.Never": "無期限",
  "apiKeys.ui.Creating": "作成中…",
  "apiKeys.ui.Create_API_key": "API キーを作成",
  "apiKeys.ui.Revoking": "取り消し中…",
  "apiKeys.ui.Revoke": "取り消し",
  "jobs.artworkWait.nightly":
    "保留中のアートワークをエンコードします。「今すぐ実行」は夜間の時間帯より優先されます。夜間の時間帯を待機中です。",
  "jobs.artworkWait.scan":
    "保留中のアートワークをエンコードします。「今すぐ実行」は夜間の時間帯より優先されます。ライブラリのスキャンを待機中です。",
  "jobs.artworkWait.retry":
    "保留中のアートワークをエンコードします。「今すぐ実行」は夜間の時間帯より優先されます。ジョブのエラー後、1 分待って再試行します。",
  "jobs.artworkWait.repeatedErrors":
    "保留中のアートワークをエンコードします。「今すぐ実行」は夜間の時間帯より優先されます。ジョブのエラーが続いたため、次の時間帯または新しいアートワークを待機中です。",
  "auth.mfaVerify": "確認",
  "auth.mfaVerifying": "確認中",
  "oauth.authorizeClient": "{{name}} を承認",
  "oauth.authorizeIntegration": "連携を承認",
  "oauth.authorize": "承認",
  "oauth.authorizeAsAnonymous": "匿名として承認",
  "oauth.ui.ready": "準備完了",
  "oauth.ui.exactCallback": "正確なコールバック: {{url}}",
  "oauth.ui.editApplication": "{{name}} を編集",
  "apiKeys.ui.Action": "操作",
  "apiKeys.ui.Managed": "管理対象",
  "apiKeys.ui.Actor": "実行者",
  "apiKeys.ui.Created": "作成日時",
  "apiKeys.ui.Last_used": "最終使用",
  "apiKeys.ui.revokeDescription":
    "「{{label}}」は直ちに使用できなくなります。この操作は元に戻せません。",
  "routeError.serverStatusText":
    "サーバーがエラーを返しました（{{status}} {{statusText}}）。",
  "routeError.technicalDetails": "技術的な詳細",
  "routeError.retry": "再試行",
  "mediaFile.bitDepthValue": "{{depth}} ビット",
  "setup.sourceImportProgress": "ソースをインポート中",
  "setup.sourceImportInvalidRequest":
    "選択したソースを利用できません。ソースの検出を更新して、もう一度選択してください。",
  "setup.sourceImportSelectionChanged":
    "送信したソースの選択は変更できません。失敗したソースは概要から再試行してください。",
  "setup.sourceImportNotOwned":
    "このソースのインポートはお使いのアカウントでは利用できません。",
  "setup.sourceImportQueueFull":
    "ソースのインポート容量がいっぱいです。他のインポートが完了してから再試行してください。",
  "setup.sourceImportActive": "このソースのインポートはまだ実行中です。",
  "setup.sourceImportNotRetryable":
    "再試行またはスキップできるのは、失敗または中断したソースのみです。",
  "setup.sourceImportUnresolved":
    "セットアップを完了する前に、未解決のソースを再試行するか明示的にスキップしてください。",
  "setup.sourceImportCredentialRequired":
    "続行する前にソースの認証情報を入力してください。",
  "setup.sourceImportConfigConflict":
    "予約された設定が変更されました。再試行する前にソースを確認してください。",
  "setup.sourceImportSourceNotReady":
    "続行する前にソースの検出が完了するまでお待ちください。",
  "setup.sourceImportResume": "進行状況に再接続",
  "setup.sourceImportLoading": "ソースのインポート進行状況を読み込み中",
  "setup.sourceImportCredential": "{{name}} の修正済み認証情報",
  "setup.sourceImportRetry": "失敗したソースを再試行",
  "setup.sourceImportSkip": "このソースをスキップ",
  "setup.sourceImportItemFailed":
    "接続と認証情報を確認してから、再試行またはスキップしてください。",
  "setup.sourceImportState.queued": "待機中",
  "setup.sourceImportState.installing": "プロバイダーをインストール中",
  "setup.sourceImportState.checking": "接続を確認中",
  "setup.sourceImportState.saving": "設定を保存中",
  "setup.sourceImportState.succeeded": "インポート済み",
  "setup.sourceImportState.failed": "失敗",
  "setup.sourceImportState.interrupted": "中断",
  "setup.sourceImportState.skipped": "スキップ済み",
  "setup.fetchingMonitoredStatus": "モニタリング状態を取得しています…",
  "setup.fetchingMonitoredStatusDetail":
    "各タイトルのモニタリング状態をバックグラウンドでインスタンスから取得しています。",
  "setup.monitoredStatusSynced": "モニタリング状態を同期しました",
  "setup.monitoredStatusSyncedDetail":
    "すべてのタイトルのモニタリング状態をインスタンスから取得しました。",
  "setup.importGateHint":
    "モニタリング状態の同期が完了するまで、インポートは完了できません。",
  "setup.importGateDoneHint": "完了しました — インポートを完了できます。",
  "setup.titlesFetched": "{{fetched}} / {{total}} タイトル",
  "setup.importWarmupFailedTitle": "モニタリング状態の同期に失敗しました",
  "setup.importWarmupFailedDetail":
    "Scryer はインスタンスからモニタリング状態を取得しきれませんでした。接続を確認して、もう一度お試しください。",
  "setup.importWarmupRetrying": "同期を再開しています…",
  "setup.importWarmupSessionExpiredTitle":
    "インポートの準備の有効期限が切れました",
  "setup.importWarmupSessionExpired":
    "インポートの準備はもう利用できません。Scryer が再起動したか、長時間操作がなかった可能性があります。新しくインポートを開始するには、インスタンスに再接続してください。",
  "setup.importReconnect": "再接続",
  "setup.applyingImport": "インポートを適用しています…",
  "setup.applyingImportDetail":
    "インポートしたモニタリング状態をライブラリに書き込んでいます。ページを離れても処理は続きます。",
  "setup.importApplied": "インポートを適用しました",
  "setup.importAppliedDetail":
    "インポートしたすべてのタイトルのモニタリング状態をライブラリに書き込みました。",
  "setup.importFinalizeFailedTitle": "インポートの完了に失敗しました",
  "setup.importFileEvidence":
    "{{source}} から、{{direct}} 個のファイルのリリース情報を直接、さらに {{history}} 個をダウンロード履歴から取得しました。",
  "setup.importFileEvidencePartial":
    "一部のファイルの詳細またはダウンロード履歴を読み取れませんでした。スキャンでは利用可能なリリース情報を使用します。",
  "settings.libraryScanArrEvidence":
    "リリース情報は、{{direct}} 個のファイルについて Arr のファイルから、さらに {{history}} 個についてリンクされた履歴から取得しました。スキップした競合: {{conflicts}}。",
  "setup.titlesApplied": "{{applied}} / {{total}} タイトル",
  "setup.importUnmappedRootsNotice":
    "検出されたソースのフォルダーの中に、まだライブラリが必要なものがあります。完了する前に「ライブラリ」の手順に戻って割り当ててください。",
  "qualityProfile.decisionOrder": "判定順序",
  "qualityProfile.decisionOrderInfo":
    "2つのリリースがどちらもこのプロファイルを満たす場合、Scryer は上からこれらのステップを確認します。最初に差がついたステップで決まります。スコアは常に最後に判定します。",
  "qualityProfile.decisionGateQualityTier": "品質ティア",
  "qualityProfile.decisionGateQualityTierDescription":
    "このプロファイルの品質の優先順位で上位にあるティアのリリースが勝ちます。",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "同じティアかつ同じリリースグループでは、新しい PROPER または REPACK が勝ちます。",
  "qualityProfile.decisionGatePreferredLanguage": "優先言語",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "ライブラリの優先音声言語で上位にある音声を持つリリースが勝ちます。",
  "qualityProfile.decisionGateOptionalLanguages": "任意の言語",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "ライブラリの任意の音声言語をより多く含むリリースが勝ちます。",
  "qualityProfile.decisionGateUnknown": "不明なステップ ({{value}})",
  "qualityProfile.decisionGateUnknownDescription":
    "このバージョンのウェブアプリはこのステップを認識できません。位置はそのまま保持されます。",
  "qualityProfile.decisionGateScore": "スコア",
  "qualityProfile.decisionGateScoreDescription":
    "スコアの高い方が勝ちます。スコアは常に最後のステップです。",
  "qualityProfile.decisionScoreLocked": "常に最後",
  "qualityProfile.decisionStepRemove": "{{value}} を判定順序から削除",
  "qualityProfile.decisionStepAdd": "{{value}} を判定順序に追加",
  "qualityProfile.decisionAvailableSteps": "未使用のステップ",
  "qualityProfile.decisionAllStepsInUse": "すべてのステップを使用中です。",
  "qualityProfile.decisionWarningTierAbsent":
    "品質ティアのステップがないと、下位ティアのリリースが上位ティアのファイルを置き換えることがあり、カットオフティアは適用されません。アップグレードの検索を止めるのはカットオフスコアだけです。カットオフスコアもない場合、ファイルがあればプロファイルは満たされます。",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "言語のステップが品質ティアより前にあるため、優先言語の下位ティアのリリースが上位ティアのファイルを置き換えることがあります。",
  "qualityProfile.decisionNoteRevisionAbsent":
    "PROPER/REPACK のステップがないと、PROPER や REPACK のリリースは自動的に優先されません。スコアリングルールで加点することは引き続きできます。",
  "qualityProfile.decisionNoteLanguageGates":
    "言語のステップは、ライブラリに優先または任意の音声言語が設定されている場合にのみ効果があります。",
  "qualityProfile.cutoffTierNotApplicable":
    "判定順序に品質ティアのステップがないため適用されません。",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "品質プロファイルの判定順序では、各ステップは1回しか使えません。",
  "qualityProfile.qualityPreferenceHelp":
    "優先度の高いものが先頭です。リリースは判定順序の品質ティアのステップでこの順序に従って比較されます。新しいティアは最も低い優先度で追加されます。",
  "qualityProfile.moveQualityTierUp": "{{value}} を上に移動",
  "qualityProfile.moveQualityTierDown": "{{value}} を下に移動",
  "qualityProfile.dragQualityTier": "ドラッグして {{value}} を並べ替え",
  "qualityProfile.decidedBy": "判定したステップ: {{step}}",
  "qualityProfile.cutoffScore": "カットオフスコア",
  "qualityProfile.cutoffScoreInfo":
    "ディスク上のファイルがこのスコアに達すると、プロファイルはアップグレードの検索を停止します。カットオフスコアを使わない場合は空欄にします。",
  "qualityProfile.cutoffScorePlaceholder": "カットオフスコアなし",
  "qualityProfile.decisionStepDrag": "ドラッグして {{value}} を並べ替え",
  "qualityProfile.decisionStepMoveUp": "{{value}} を上へ移動",
  "qualityProfile.decisionStepMoveDown": "{{value}} を下へ移動",
  "ruleOutput.lifecycle.add_tags": "タグを追加",
  "ruleOutput.lifecycle.remove_tags": "タグを削除",
  "ruleOutput.lifecycle.set_quality_profile": "品質プロファイルを変更",
  "ruleOutput.lifecycle.monitor": "モニタリング",
  "ruleOutput.lifecycle.search": "検索",
  "ruleOutput.lifecycle.fetch_subtitles": "字幕を取得",
  "ruleOutput.lifecycle.move_to_library": "ライブラリに移動",
  "ruleOutput.lifecycle.move_to_root": "ルートフォルダーに移動",
  "ruleOutput.lifecycle.unmonitor": "モニタリング解除",
  "ruleOutput.lifecycle.delete_files": "ファイルを削除",
  "ruleOutput.lifecycle.delete_title": "タイトルとファイルを削除",
  "ruleOutput.lifecycle.notify": "通知",
  "ruleOutput.lifecycle.monitor_season": "シーズンをモニタリング",
  "ruleOutput.lifecycle.fetch_season_subtitles": "シーズンの字幕を取得",
  "ruleOutput.lifecycle.unmonitor_season": "シーズンのモニタリングを解除",
  "ruleOutput.lifecycle.delete_season_files": "シーズンのファイルを削除",
  "ruleOutput.lifecycle.notify_season": "シーズンについて通知",
  "ruleOutput.lifecycle.monitor_episode": "エピソードをモニタリング",
  "ruleOutput.lifecycle.fetch_episode_subtitles": "エピソードの字幕を取得",
  "ruleOutput.lifecycle.unmonitor_episode": "エピソードのモニタリングを解除",
  "ruleOutput.lifecycle.delete_episode_files": "エピソードのファイルを削除",
  "ruleOutput.lifecycle.notify_episode": "エピソードについて通知",
  "ruleOutput.lifecycle.transcode": "トランスコード",
  "ruleOutput.lifecycle.transcode.keep": "元のファイルを残す",
  "ruleOutput.lifecycle.transcode.replace": "元のファイルを置き換える",
  "ruleOutput.lifecycle.transcode_keep": "トランスコードして元のファイルを残す",
  "ruleOutput.lifecycle.transcode_replace":
    "トランスコードして元のファイルを置き換える",
  "ruleOutput.lifecycle.transcode_season_keep":
    "シーズンをトランスコードして元のファイルを残す",
  "ruleOutput.lifecycle.transcode_season_replace":
    "シーズンをトランスコードして元のファイルを置き換える",
  "ruleOutput.lifecycle.transcode_episode_keep":
    "エピソードをトランスコードして元のファイルを残す",
  "ruleOutput.lifecycle.transcode_episode_replace":
    "エピソードをトランスコードして元のファイルを置き換える",
  "ruleSubject.lifecycle.title": "タイトル",
  "ruleSubject.lifecycle.season": "シーズン",
  "ruleSubject.lifecycle.episode": "エピソード",
  "ruleOutput.lifecycle.notify.placeholder": "通知のテキスト",
  "ruleOutput.request.approve": "承認",
  "ruleOutput.request.deny": "拒否",
  "ruleOutput.request.manual": "確認待ちで保留",
  "ruleOutput.request.set_quality_profile": "品質プロファイル",
  "ruleOutput.request.set_lease_days": "リース",
  "ruleOutput.request.set_lease_days.placeholder":
    "日数（無期限に保持する場合は 0）",
  "ruleOutput.request.set_monitor": "モニタリング",
  "ruleOutput.request.set_monitor_seasons": "モニタリングするシーズン",
  "ruleOutput.request.set_monitor_seasons.placeholder":
    "シーズン番号（カンマ区切り）",
  "ruleOutput.request.set_required_audio_languages": "必須の音声言語",
  "ruleOutput.request.set_preferred_audio_languages": "優先する音声言語",
  "ruleOutput.request.disable_quality_profiles": "品質プロファイルをオフにする",
  "ruleOutput.request.add_tags": "タグを追加",
  "ruleOutput.request.notify": "通知",
  "ruleOutput.request.mark_bad": "ファイルを不良としてマーク",
  "ruleOutput.request.reject_report": "レポートを却下",
  "ruleOutput.request.notify.placeholder": "通知のテキスト",
  "ruleOutput.request.reasons": "理由コード",
  "ruleOutput.request.reasons.placeholder": "1 行に 1 つの理由コード",
  "settings.proxyReachThrough": "経由先",
  "settings.proxyReachThroughHelp":
    "Scryer はこのソルバーへのリクエストを、選択したトランスポートプロキシまたはトンネル経由で送信します。直接接続では Scryer 自身のネットワークからソルバーに接続します。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "チャレンジソルバーを別のチャレンジソルバー経由で接続することはできません。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "チャレンジソルバーを自分自身経由で接続することはできません。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "ソルバーへの経由先プロキシまたはトンネルが見つかりません。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "ソルバーへの経由先プロキシまたはトンネルは無効です。",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "別のプロキシ経由で接続できるのはチャレンジソルバーだけです。",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "1 つ以上のチャレンジソルバーがこのプロキシ経由で接続されています。先にそれらを変更してください。",
  "tours.onboarding.welcome.title": "Scryer へようこそ",
  "tours.onboarding.welcome.body":
    "Scryer は映画、シリーズ、アニメを探してダウンロードし、整理します。簡単にご案内します。いつでもスキップできます。",
  "tours.onboarding.welcome.requesterBody":
    "観たい作品を見つけてリクエストしましょう。簡単にご案内します。いつでもスキップできます。",
  "tours.onboarding.search.title": "なんでも検索",
  "tours.onboarding.search.body":
    "タイトル、設定、操作をどこからでも探せます。⌘K または Ctrl+K でキーボードから検索を開けます。",
  "tours.onboarding.search.requesterBody":
    "どこからでもタイトルを探してリクエストできます。⌘K または Ctrl+K を押すと、キーボードから検索を開けます。",
  "tours.onboarding.libraries.title": "ライブラリ",
  "tours.onboarding.libraries.body":
    "映画、シリーズ、アニメにはそれぞれライブラリがあり、持っているもの、足りないもの、取得中のものが分かります。",
  "tours.onboarding.discover.title": "見つけてリクエスト",
  "tours.onboarding.discover.body":
    "ライブラリに基づくおすすめを眺めてタイトルをリクエストし、各リクエストは「リクエスト」で確認できます。",
  "tours.onboarding.discover.requesterBody":
    "おすすめを見て作品をリクエストし、「自分のリクエスト」で状況を確認できます。",
  "tours.onboarding.lists.title": "リスト",
  "tours.onboarding.lists.body":
    "Trakt や Plex のウォッチリストなどのリストをフォローできます。Scryer は同期を保ち、そのタイトルを追加またはリクエストします。",
  "tours.onboarding.activity.title": "アクティビティ",
  "tours.onboarding.activity.body":
    "ダウンロードとインポートの進行状況、そしてあなたの判断が必要なものが表示されます。",
  "tours.onboarding.indexers.title": "インデクサーとダウンロードクライアント",
  "tours.onboarding.indexers.body":
    "リリースを探すには少なくとも 1 つのインデクサーが、取得するにはダウンロードクライアントが必要です。ダウンロードクライアントはメニューの次の項目です。",
  "tours.onboarding.qualityProfiles.title": "品質プロファイル",
  "tours.onboarding.qualityProfiles.body":
    "品質プロファイルは、タイトルに許可する品質と、Scryer がより良いリリースを探し続ける条件を決めます。",
  "tours.onboarding.rules.title": "ルール",
  "tours.onboarding.rules.body":
    "ルールはリリースを採点し、Scryer が望むものを優先し、望まないものを見送れるようにします。",
  "tours.onboarding.mediaServers.title": "メディアサーバー",
  "tours.onboarding.mediaServers.body":
    "Jellyfin / Silo、Plex、Emby を接続すると、視聴済みのものが Scryer に伝わります。Scryer のインポート時にサーバーを更新するには、「プラグイン」からそのサーバーのプラグインもインストールしてください。",
  "tours.onboarding.notifications.title": "通知",
  "tours.onboarding.notifications.body":
    "取得、インポート、注意が必要なことを、好きな場所で受け取れます。サービスごとにチャンネルを追加し、次に何を通知するかのサブスクリプションを追加します。サービスはこのページの横にあるプラグインのトレイから追加します。Jellyfin / Silo、Plex、Emby もそこにあります。メディアサーバーで接続済みでも、インポート後にサーバーが更新されるのは、そのプラグインをインストールしてからです。",
  "tours.onboarding.plugins.title": "プラグイン",
  "tours.onboarding.plugins.body":
    "プラグインはインデクサー、ダウンロードクライアント、通知サービスを追加します。ここでインストールと更新ができます。",
  "tours.release0240.welcome.title": "Scryer 0.24.0 の新機能",
  "tours.release0240.welcome.body":
    "このリリースの主な追加機能を簡単に紹介します。いつでもスキップできます。",
  "tours.release0240.qualityProfiles.title": "1 つのタイトルを複数の品質で保持",
  "tours.release0240.qualityProfiles.body":
    "同じタイトルの 4K と 1080p のように、ライブラリは複数の品質プロファイルごとにファイルを保持できるようになりました。ここの「追加の品質プロファイル」で追加します。",
  "tours.release0240.filters.title": "保存できるフィルター",
  "tours.release0240.filters.body":
    "条件を組み合わせてフィルターを作り、保存できます。保存したフィルターは、カタログ、ディスカバリー、ウォンテッド、カレンダー、履歴で使えます。",
  "tours.release0240.overlays.title": "ポスターオーバーレイ",
  "tours.release0240.overlays.body":
    "Scryer はポスターとエピソードのタイトルカードに品質バッジを描画し、メディアサーバーに送信できます。対象のライブラリとテンプレートはここで選びます。",
  "tours.release0240.jobs.title": "長時間のジョブはアクティビティに表示",
  "tours.release0240.jobs.body":
    "スキャン、移動、トランスコードなどの長いジョブは、実行中にダウンロードの上に表示されます。失敗したジョブは、閉じるまでそこに残ります。",
  "tours.release0240.notifications.title": "通知を 1 か所に",
  "tours.release0240.notifications.body":
    "ベルには閉じたメッセージが残り、バックグラウンドで実行中のタスクも表示されます。",
  "tours.release0240.transcoding.title": "トランスコード（ベータ）",
  "tours.release0240.transcoding.body":
    "トランスコードプロファイルを保存して品質プロファイルに割り当てると、Scryer がそのファイルをワーカーで再エンコードします。ワーカーにはこのサーバー、ワーカーを実行するマシン、SSH ホストを使えます。ワーカーの追加と実行時間の設定はここで行います。",
  "tours.release0240.appearance.title": "新しいスタイルとパレット",
  "tours.release0240.appearance.body":
    "アカウントのスタイルを標準、スクエア、ガラスから選び、ターミナル、ハイコントラスト、ガラス向けのネオンパレットなど新しいパレットからも選べます。",
  "tours.stepOf": "ステップ {{current}} / {{total}}",
  "tours.skip": "ツアーをスキップ",
  "tours.back": "戻る",
  "tours.next": "次へ",
  "tours.done": "完了",
  "tours.searchInvitation": "次はあなたの番です。何か検索してみましょう。",
  "tours.sampleNotification.title": "これはテスト通知です",
  "tours.sampleNotification.body":
    "閉じたメッセージはここに届くので、あとから読むことができます。",
  "tours.saveFailed":
    "ツアーの進行状況を保存できなかったため、このツアーが再度表示される場合があります。",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "もう一方のタイトルは別の変更を処理中です。完了してから再試行してください。",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "2つの名前が同じファイルかどうか判断できなかったため、何も変更していません。",
  "error.reason.FILM_LINK_PERMISSION_DENIED":
    "もう一方のタイトルを変更する権限がありません。",
  "error.reason.FILM_LINK_NOT_FOUND":
    "もう一方のタイトルまたはそのファイルはもう存在しません。",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "予期しないエラーのため、共有された映画ファイルを処理できませんでした。",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "タイトルで不良とマークされたファイルを置き換えることになるため、確認待ちです。",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE":
    "このレポートは選択した操作の対象外です。",
  "error.reason.MEDIA_RECYCLE_FAILED": "ファイルを削除できませんでした。",
  "error.reason.MEDIA_DETAILS_TOO_LONG":
    "詳細が長すぎます。4096 文字以内にしてください。",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "理由が「その他」の場合は問題を説明してください。",
  "error.reason.MEDIA_REASON_UNKNOWN": "そのレポート理由は認識されません。",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "このファイルには他のハードリンクがあるため、削除しても容量は解放されません。代わりに不良としてマークしてください。",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "このファイルはダウンロードコピーとハードリンクされています。両方の名前を削除するか、キャンセルしてください。",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "このプラットフォームでは報告されたファイルの削除はサポートされていません。代わりに不良としてマークしてください。",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "この項目はタイトルの不良ファイルとしてマークされています。復元してマークを解除するには確認してください。",
  "settings.overlays.pushItemSeasons": "シーズンのポスター:",
  "settings.overlays.pushItemEpisodes": "エピソードのタイトルカード:",
  "settings.overlays.pushItemBadged": "Scryer の画像: {{count}}",
  "settings.overlays.pushItemUnsupported": "サーバー非対応: {{count}}",
  "settings.overlays.pushItemSkipped": "スキップ: {{count}}",
  "settings.overlays.showDeletionDates": "ライフサイクルの削除日を表示",
  "settings.overlays.showDeletionDatesHelp":
    "ライフサイクルルールがまもなく削除する作品・シーズン・エピソードに、ポスター送信がオンのメディアサーバーと Scryer で「残り N 日」バッジを表示します。ライブラリのオーバーレイをオンにする必要はありません。",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "Silo API のアドレスは、認証情報・クエリ・フラグメントを含まない HTTP または HTTPS の URL にしてください。",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "Silo API のアドレスが Silo として応答しませんでした。",
  "settings.mediaServerSiloApiUrl": "Silo API のアドレス",
  "settings.mediaServerSiloApiUrlHelp":
    "Silo 経由で提供される Jellyfin 接続用: Silo 独自の API アドレスです。オーバーレイの送信など、Jellyfin の API でできない処理に Scryer が使います。Jellyfin の場合は空欄のままにしてください。",
  "settings.mediaServerSiloDetected": "Silo を検出しました",
  "settings.overlays.title": "オーバーレイ",
  "settings.overlays.navTemplates": "ライブラリのテンプレート",
  "settings.overlays.navCollections": "リストとコレクション",
  "settings.overlays.navSync": "同期",
  "settings.overlays.loadError": "オーバーレイの設定を読み込めませんでした。",
  "settings.overlays.saveError": "変更を保存できませんでした。",
  "settings.overlays.revertError": "ポスターを元に戻せませんでした。",
  "settings.overlays.validateError": "テンプレートを確認できませんでした。",
  "settings.overlays.statusTitle": "状態",
  "settings.overlays.counts":
    "有効なライブラリのポスター {{total}} 件のうち {{rendered}} 件にオーバーレイがあります。",
  "settings.overlays.failedCount": "{{count}} 件は描画できませんでした。",
  "settings.overlays.noArtworkCount":
    "{{count}} 件には描画先のポスター画像がまだありません。",
  "settings.overlays.rebuild": "今すぐ再構築",
  "settings.overlays.rebuildQueued":
    "オーバーレイの再構築を開始しました。変更のないポスターはスキップされます。",
  "settings.overlays.passRunning":
    "再構築中: {{total}} 件中 {{processed}} 件のタイトルを確認、{{rendered}} 件を再描画しました。",
  "settings.overlays.passQueued": "再構築を待機中です。",
  "settings.overlays.pushTitle": "メディアサーバー",
  "settings.overlays.pushHelp":
    "その後サーバー側で変更したポスターには手を加えません。サーバーをオフにすると、オーバーレイなしの各ポスターがそのサーバーに戻されます。",
  "settings.overlays.pushFor": "{{server}} にポスターを送信",
  "settings.overlays.pushOn": "ポスターは {{server}} に送信されます。",
  "settings.overlays.pushOff":
    "オーバーレイなしのポスターが {{server}} に戻されます。",
  "settings.overlays.pushCounts": "最新: {{count}} 件",
  "settings.overlays.pushChangedCount":
    "サーバー側で変更済みのためそのまま: {{count}} 件",
  "settings.overlays.pushFailedCount": "失敗: {{count}} 件",
  "settings.overlays.pushUnavailable":
    "接続できません: 接続がオフになっているか、認証情報がありません。",
  "settings.overlays.pushSilo": "Silo",
  "settings.overlays.pushNoServers":
    "メディアサーバーへの接続はまだありません。メディアサーバーで追加してください。",
  "settings.overlays.pushLoadError": "メディアサーバーを読み込めませんでした。",
  "settings.overlays.refusal.unavailable":
    "このサーバーではオーバーレイを利用できません。",
  "settings.overlays.refusal.reconcileIntervalTooShort":
    "完全な確認の間隔は 15 分以上にしてください。",
  "settings.overlays.refusal.templateNameEmpty":
    "テンプレートに名前を付けてください。",
  "settings.overlays.refusal.previewFacetUnknown":
    "プレビュー用のポスターは映画、シリーズ、アニメのライブラリから取得されます。",
  "settings.overlays.refusal.pushProviderUnsupported":
    "この種類のサーバーにはポスターを送信できません。",
  "settings.overlays.refusal.pushFormatUnsupported":
    "サーバーはこの画像形式のポスターを受け付けません。",
  "settings.overlays.refusal.pushImageTooLarge":
    "縮小してもポスターが大きすぎて送信できませんでした。",
  "settings.overlays.refusal.plexCollectionsUnavailable":
    "このサーバーでは Plex コレクションを利用できません。",
  "settings.overlays.refusal.collectionListNotPublic":
    "Plex でコレクションとして表示できるのは公開リストだけです。",
  "settings.overlays.refusal.collectionNotShown":
    "まずこのリストを Plex でコレクションとして表示してください。",
  "settings.overlays.refusal.collectionProviderNotShown":
    "このプロバイダーのリストは Plex に表示されていません。",
  "settings.overlays.refusal.collectionColourInvalid":
    "色は #rrggbb の形式で指定してください。",
  "settings.overlays.refusal.collectionTextTooLong":
    "ラベルは 60 文字以内にしてください。",
  "settings.overlays.refusal.collectionLogoTooLarge":
    "ロゴは 2 MB 以内にしてください。",
  "settings.overlays.refusal.collectionLogoUnsupported":
    "ロゴには PNG、JPEG、WebP の画像を使えます。",
  "settings.overlays.refusal.collectionLogoSourceUnknown":
    "ロゴはプロバイダーのものかアップロードしたものを使うか、ロゴなしにしてください。",
  "settings.overlays.refusal.episodeFacetUnsupported":
    "エピソードオーバーレイはシリーズとアニメのライブラリでのみ使えます。",
  "settings.overlays.refusal.episodeStillFetchFailed":
    "エピソード画像を取得できませんでした。後で再試行されます。",
  "settings.overlays.revertAll": "すべて元に戻す",
  "settings.overlays.revertConfirmTitle": "すべてのポスターを元に戻しますか？",
  "settings.overlays.revertConfirm":
    "すべてのライブラリでオーバーレイがオフになり、各ポスターは再び元の画像から提供されます。描画済みのオーバーレイは削除され、元の画像は保持されます。",
  "settings.overlays.reverted": "{{count}} 件のポスターを元に戻しました。",
  "settings.overlays.librariesTitle": "ライブラリ",
  "settings.overlays.library": "ライブラリ",
  "settings.overlays.template": "テンプレート",
  "settings.overlays.enabled": "有効",
  "settings.overlays.enableFor": "{{library}} のポスターオーバーレイ",
  "settings.overlays.episodes": "エピソード",
  "settings.overlays.episodesFor": "{{library}} のエピソードオーバーレイ",
  "settings.overlays.enablePostersTitle":
    "ポスターオーバーレイをオンにしますか？",
  "settings.overlays.enablePostersConfirm":
    "Scryer は {{library}} のすべてのタイトルについて、描画したポスターをデータフォルダーに保存します。十分な空き容量があることを確認してください。",
  "settings.overlays.enableEpisodesTitle":
    "エピソードオーバーレイをオンにしますか？",
  "settings.overlays.enableEpisodesConfirm":
    "Scryer は {{library}} のファイルがあるすべてのエピソードについて、独自の画像をデータフォルダーに保存します。多くのディスク容量を使うことがあります。Scryer はメディアサーバーのエピソード画像を、元のエピソードスチルを Scryer がコピーした画像に置き換えます。あとでオフにすると、元のスチルだけが戻り、以前あったカスタムのタイトルカードは戻りません。",
  "settings.overlays.diskEstimatePosters":
    "推定ディスク容量: {{size}}（タイトル {{count}} 件）",
  "settings.overlays.diskEstimateEpisodes":
    "推定ディスク容量: {{size}}（ファイルがあるエピソード {{count}} 件）",
  "settings.overlays.diskEstimateLoading": "ディスク容量を推定しています…",
  "settings.overlays.diskEstimateError": "ディスク容量を推定できませんでした。",
  "settings.overlays.episodeStillsTitle": "エピソード画像",
  "settings.overlays.episodeStillsFailed":
    "取得失敗: {{count}}。主な理由: {{reason}}",
  "settings.overlays.episodeStillsNoFailures":
    "取得に失敗したものはありません。",
  "settings.overlays.episodeStillsCount": "エピソードを集計",
  "settings.overlays.episodeStillsCounting": "集計中…",
  "settings.overlays.episodeStillsCounts":
    "ファイルのあるエピソード: {{withFile}}。保持済みの画像: {{ready}}。待機中: {{pending}}。",
  "settings.overlays.episodeStillsLoadError":
    "エピソード画像の状況を読み込めませんでした。",
  "settings.overlays.episodeStillsCountError":
    "エピソードを集計できませんでした。",
  "settings.overlays.turnOn": "オンにする",
  "settings.overlays.countdownTitle": "削除カウントダウン",
  "settings.overlays.templateCountdownHelp":
    "ライフサイクルルールがまもなく削除する作品に表示されます。テンプレート自体がライフサイクルの項目を表示する場合は除きます。",
  "settings.overlays.countdownStyle.cornerRibbon": "右上のコーナーリボン",
  "settings.overlays.countdownStyle.cornerRibbonLeft": "左上のコーナーリボン",
  "settings.overlays.countdownStyle.flag": "フラッグ",
  "settings.overlays.countdownStyle.bookmark": "しおり",
  "settings.overlays.countdownStyle.badge": "バッジ",
  "settings.overlays.episodeCountdownStyle.band": "下端の帯",
  "settings.overlays.episodeCountdownStyle.cornerRibbonLeft":
    "左下のコーナーリボン",
  "settings.overlays.renderingTitle": "描画",
  "settings.overlays.reconcileHours": "定期確認（時間）",
  "settings.overlays.reconcileHelp":
    "確認は夜間の午前3時から9時の間にのみ行われます。",
  "settings.overlays.settingsSaved": "オーバーレイの設定を保存しました。",
  "settings.overlays.settingsInvalid": "両方の設定に数値を入力してください。",
  "settings.overlays.templatesTitle": "テンプレート",
  "settings.overlays.newTemplate": "新しいテンプレート",
  "settings.overlays.templateName": "名前",
  "settings.overlays.templateNameRequired":
    "テンプレートに名前を付けてください。",
  "settings.overlays.templateSvg": "SVG",
  "settings.overlays.templateFormatVersion":
    "テンプレート形式バージョン {{version}}",
  "settings.overlays.templateFieldsTitle": "フィールド",
  "settings.overlays.validate": "テンプレートを確認",
  "settings.overlays.addBadge": "バッジを追加",
  "settings.overlays.badges": "バッジ",
  "settings.overlays.noBadges":
    "バッジはまだありません。上で追加してください。",
  "settings.overlays.removeBadge": "バッジを削除",
  "settings.overlays.badgeKindResolution": "解像度",
  "settings.overlays.badgeKindHdr": "HDR",
  "settings.overlays.badgeKindAudio": "音声",
  "settings.overlays.badgeKindEdition": "エディション",
  "settings.overlays.badgeKindGenre": "ジャンル",
  "settings.overlays.badgeKindStatus": "シリーズの状態",
  "settings.overlays.badgeKindRatings": "評価",
  "settings.overlays.ratingSources": "ソース",
  "settings.overlays.ratingSourcesNone": "ソースを選択",
  "settings.overlays.ratingsHelp":
    "タイトルにスコアがないソースのタイルは省かれ、残りが詰めて表示されます。",
  "settings.overlays.ratingLayout": "ロゴ",
  "settings.overlays.ratingLayoutAbove": "スコアの上",
  "settings.overlays.ratingLayoutBeside": "スコアの横",
  "settings.overlays.stackDirection": "並べる方向",
  "settings.overlays.stackDown": "下へ",
  "settings.overlays.stackUp": "上へ",
  "settings.overlays.stackRight": "右へ",
  "settings.overlays.stackLeft": "左へ",
  "settings.overlays.stackGap": "間隔",
  "settings.overlays.textFit": "テキストの収め方",
  "settings.overlays.textFitOff": "固定サイズ",
  "settings.overlays.textFitShrink": "縮小して収める",
  "settings.overlays.textFitWrap": "最大 {{lines}} 行で折り返す",
  "settings.overlays.formatLogos": "フォーマットのロゴを表示",
  "settings.overlays.badgeKindCodec": "映像コーデック",
  "settings.overlays.badgeKindSource": "ソース",
  "settings.overlays.badgeKindCountdown": "削除までのカウントダウン",
  "settings.overlays.countdownToday": "本日削除",
  "settings.overlays.countdownTomorrow": "明日削除",
  "settings.overlays.countdownInDays": "{{count}}日後に削除",
  "settings.overlays.previewOn": "プレビューに使うポスター",
  "settings.overlays.previewOnEpisodes": "プレビューに使うエピソード",
  "settings.overlays.previewEpisodePlaceholder":
    "プレースホルダーに表示しています。ライブラリのエピソード画像はまだ保存されていません。",
  "settings.overlays.episodeTemplatesTitle": "エピソードテンプレート",
  "settings.overlays.defaultTemplateBadge": "デフォルト",
  "settings.overlays.newEpisodeTemplate": "新しいエピソードテンプレート",
  "settings.overlays.episodeTemplate": "エピソードテンプレート",
  "settings.overlays.episodeTemplateFor":
    "{{library}} のエピソードテンプレート",
  "settings.overlays.duplicateTemplate": "複製",
  "settings.overlays.templateCopyName": "{{name}}（コピー）",
  "settings.overlays.deleteEpisodeTemplateConfirm":
    "「{{name}}」を使っているライブラリはデフォルトのエピソードテンプレートに切り替わり、エピソード画像が描き直されます。",
  "settings.overlays.refusal.templateShapeMismatch":
    "このテンプレートは別の画像の形に対応しています。ポスターにはポスターテンプレートを、エピソードにはエピソードテンプレートを使ってください。",
  "settings.overlays.refusal.templateDefaultUndeletable":
    "デフォルトのテンプレートは削除できません。編集するか、やり直してください。",
  "settings.overlays.refusal.libraryNotFound":
    "このライブラリはもう存在しません。",
  "settings.overlays.refusal.templateNotFound":
    "このテンプレートはもう存在しません。",
  "settings.overlays.refusal.pushConnectionNotFound":
    "このメディアサーバー接続はもう存在しません。",
  "settings.overlays.refusal.collectionListNotFound":
    "このリストはもう存在しません。",
  "settings.overlays.previewOnMovies": "映画",
  "settings.overlays.previewOnSeries": "シリーズ",
  "settings.overlays.previewOnAnime": "アニメ",
  "settings.overlays.previewShuffle": "シャッフル",
  "settings.overlays.previewLibraryPosterTitle":
    "ライブラリの {{title}} に表示しています。",
  "settings.overlays.previewCatalogPosterTitle":
    "ライブラリの {{title}} の小さいポスターに重ねて表示しています。実際の描画では原寸のポスターを使います。",
  "settings.overlays.badgeKindCustom": "テキスト",
  "settings.overlays.badgeText": "テキスト",
  "settings.overlays.badgeTextHelp":
    "固定テキストとフィールドのプレースホルダー。例: {{example}}。",
  "settings.overlays.showWhen": "表示する条件",
  "settings.overlays.hideWhen": "非表示にする条件",
  "settings.overlays.conditionHelp":
    "バッジは「表示する条件」でチェックした値のうち、「非表示にする条件」でチェックしたもの以外で表示されます。",
  "settings.overlays.conditionTextOnly":
    "これらの条件にはドロップダウンで表示できない構文が使われているため、テキストとして編集します: フィールド（値がある）、フィールド=a|b、フィールド!=a|b。句の間は ; で区切ります。",
  "settings.overlays.conditionField": "表示する対象",
  "settings.overlays.conditionFieldNone": "常に表示（条件なし）",
  "settings.overlays.conditionAll": "すべて",
  "settings.overlays.conditionNever": "表示しない",
  "settings.overlays.editionValuesHelp":
    "エディション名をカンマ区切りで入力します（例: Director's Cut, Extended）。すべてのエディションで表示するには「表示する条件」を空欄にします。非表示が優先されます。",
  "settings.overlays.genreValuesHelp":
    "Scryer に表示されるジャンル名をカンマ区切りで入力します（例: Science Fiction, Comedy）。すべてのジャンルで表示するには「表示する条件」を空欄にします。非表示が優先されます。",
  "settings.overlays.badgeKindContentRating": "年齢区分",
  "settings.overlays.badgeKindNetwork": "放送局",
  "settings.overlays.badgeKindStudio": "スタジオ",
  "settings.overlays.badgeKindStreamingOriginal": "配信オリジナル",
  "settings.overlays.badgeKindAspectRatio": "アスペクト比",
  "settings.overlays.badgeKindFrameRate": "フレームレート",
  "settings.overlays.badgeKindBitDepth": "ビット深度",
  "settings.overlays.conditionFieldOriginalLanguage": "原語",
  "settings.overlays.conditionFieldCountry": "国",
  "settings.overlays.conditionFieldUserTag": "タグ",
  "settings.overlays.conditionFieldList": "リスト",
  "settings.overlays.namesValuesHelp":
    "Scryer に表示される名前をカンマ区切りで入力します（例: Example TV, Example Studios）。すべての値で表示するには「表示する条件」を空欄にします。非表示が優先されます。",
  "settings.overlays.codeValuesHelp":
    "2 文字または 3 文字のコードをカンマ区切りで入力します（例: en, ja）。すべての値で表示するには「表示する条件」を空欄にします。非表示が優先されます。",
  "settings.overlays.positionX": "X",
  "settings.overlays.positionY": "Y",
  "settings.overlays.width": "幅",
  "settings.overlays.height": "高さ",
  "settings.overlays.fontSize": "フォントサイズ",
  "settings.overlays.letterSpacing": "文字間隔",
  "settings.overlays.cornerRadius": "角の丸み",
  "settings.overlays.backgroundOpacity": "背景の不透明度（%）",
  "settings.overlays.textColor": "文字の色",
  "settings.overlays.backgroundColor": "背景色",
  "settings.overlays.textAlign": "文字の配置",
  "settings.overlays.alignLeft": "左",
  "settings.overlays.alignCenter": "中央",
  "settings.overlays.alignRight": "右",
  "settings.overlays.editAsSvg": "SVG として編集",
  "settings.overlays.unsupportedTemplate":
    "このテンプレートはビジュアルエディターで表示できない SVG を使っているため、下で SVG として編集するしかありません。",
  "settings.overlays.resetToShipped": "出荷時のデフォルトからやり直す",
  "settings.overlays.preview": "プレビュー",
  "settings.overlays.previewRendering": "プレビューを描画中",
  "settings.overlays.previewLibraryPoster":
    "ライブラリのポスターに表示しています。",
  "settings.overlays.previewPlaceholder":
    "仮の画像に表示しています: この種類のライブラリには描画済みのポスターがまだありません。",
  "settings.overlays.previewError": "プレビューを描画できませんでした。",
  "settings.overlays.sampleTitle": "プレビュー用の値",
  "settings.overlays.sampleChannels": "チャンネル",
  "settings.overlays.sampleNone": "なし",
  "settings.overlays.sampleShowCountdown": "削除カウントダウンを表示",
  "settings.overlays.sampleEditionDefault": "ディレクターズカット",
  "settings.overlays.templateValid": "テンプレートは有効です。",
  "settings.overlays.deleteTemplateTitle": "テンプレートを削除しますか？",
  "settings.overlays.deleteTemplateConfirm":
    "「{{name}}」を使っているライブラリはデフォルトのポスターテンプレートに切り替わり、ポスターが再構築されます。",
  "lists.plexCollection.heading": "Plex コレクション",
  "lists.plexCollection.toggle": "このリストを Plex でコレクションとして表示",
  "lists.plexCollection.help":
    "コレクションの名前はリスト名になります。タイトルはリストにある間はコレクションに入り、リストから外れると除かれます。Plex で自分で作ったコレクションは変更されません。",
  "lists.plexCollection.status":
    "リストの {{titles}} 件のタイトルから、{{pushed}} 件の Plex アイテムがコレクションに入っています。",
  "lists.plexCollection.failed":
    "{{count}} 件のアイテムを更新できませんでした: {{error}}",
  "lists.plexCollection.syncNow": "Plex コレクションを今すぐ同期",
  "lists.plexCollection.syncQueued": "Plex コレクションの同期を開始しました。",
  "lists.plexCollection.saveFailed":
    "Plex コレクションの設定を変更できませんでした。",
  "lists.plexCollection.syncFailed":
    "Plex コレクションの同期を開始できませんでした。",
  "lists.plexCollection.sortTitle":
    "Plex では {{sortTitle}} として並べ替えられます",
  "lists.plexCollection.order": "コレクションの順序",
  "lists.plexCollection.orderTitle": "Plex コレクションの順序",
  "lists.plexCollection.orderHelp":
    "各プロバイダーには !1000_ から !9000_ までの番号ブロックがあり、そのリストはブロック内で並べ替えられます。リストを移動してもプロバイダーのブロック内にとどまり、プロバイダーを移動するとブロック全体が移動します。Plex で行った変更は、次にここで順序を変えたときに置き換えられます。",
  "lists.plexCollection.orderEmpty":
    "Plex でコレクションとして表示されているリストはまだありません。",
  "lists.plexCollection.moveUp": "上へ移動",
  "lists.plexCollection.moveDown": "下へ移動",
  "lists.plexCollection.moveFailed":
    "コレクションの順序を変更できませんでした。",
  "settings.collectionPosters.title": "コレクションのポスター",
  "settings.collectionPosters.list": "リスト",
  "settings.collectionPosters.poster": "ポスター",
  "settings.collectionPosters.on": "オン",
  "settings.collectionPosters.off": "オフ",
  "settings.collectionPosters.help":
    "Scryer がポスターを再アップロードするのは、ここでデザインを変更したときだけです。Plex で変更したポスターはそれまでそのままです。",
  "settings.collectionPosters.empty":
    "Plex でコレクションとして表示されているリストはまだありません。",
  "settings.collectionPosters.enabled": "このコレクションのポスターを描画",
  "settings.collectionPosters.background": "背景",
  "settings.collectionPosters.label": "ラベル",
  "settings.collectionPosters.labelHelp":
    "空欄にするとリスト名が表示されます。",
  "settings.collectionPosters.logoSource": "ロゴ",
  "settings.collectionPosters.logoSource.provider": "プロバイダーのロゴ",
  "settings.collectionPosters.logoSource.custom": "自分の画像",
  "settings.collectionPosters.logoSource.none": "なし",
  "settings.collectionPosters.logoUpload": "画像をアップロード",
  "settings.collectionPosters.logoReplace": "画像を差し替え",
  "settings.collectionPosters.logoHelp":
    "2 MB までの PNG、JPEG、WebP。ラベルの上に収まるよう縮小されます。背景が透明だときれいに仕上がります。",
  "settings.collectionPosters.logoMissing":
    "画像はまだアップロードされていません（2 MB までの PNG、JPEG、WebP）。それまでロゴは描画されません。",
  "settings.collectionPosters.logoTooLarge": "その画像は 2 MB を超えています。",
  "settings.collectionPosters.logoUploaded":
    "画像をアップロードしました。使うにはポスターを保存してください。",
  "settings.collectionPosters.logoUploadFailed":
    "画像をアップロードできませんでした。",
  "settings.collectionPosters.noLogo":
    "Scryer にはこのプロバイダーのロゴがありません。",
  "settings.collectionPosters.resetColour": "プロバイダーの色",
  "settings.collectionPosters.save": "ポスターを保存",
  "settings.collectionPosters.saved":
    "ポスターを保存しました。次のコレクション同期で Plex に反映されます。",
  "settings.collectionPosters.saveFailed": "ポスターを保存できませんでした。",
  "settings.collectionPosters.previewAlt": "{{name}} のポスターのプレビュー",
  "filterBuilder.matchAria": "評価条件の組み合わせ方",
  "filterBuilder.matchAll": "すべて",
  "filterBuilder.matchAny": "いずれか",
  "filterBuilder.exclude": "除外",
  "filterBuilder.not": "除外",
  "filterBuilder.search": "検索...",
  "filterBuilder.any": "指定なし",
  "filterBuilder.excludeAria": "{{label}} を除外",
  "filterBuilder.nothingExcluded": "除外なし",
  "filterBuilder.chipInclude": "クリックで含める",
  "filterBuilder.chipIncluded": "含めています。クリックで除外",
  "filterBuilder.chipExcluded": "除外しています。クリックで解除",
  "filterBuilder.legendInclude": "含める",
  "filterBuilder.legendExclude": "除外",
  "filterBuilder.legendCycle": "もう一度クリックで切り替え",
  "filterBuilder.removeCondition": "条件を削除",
  "filterBuilder.atLeast": "以上",
  "filterBuilder.atMost": "以下",
  "filterBuilder.exactly": "ちょうど",
  "filterBuilder.between": "範囲",
  "filterBuilder.inNext": "今後",
  "filterBuilder.inLast": "過去",
  "filterBuilder.notInNext": "今後以外",
  "filterBuilder.notInLast": "過去以外",
  "filterBuilder.before": "より前",
  "filterBuilder.after": "より後",
  "filterBuilder.contains": "を含む",
  "filterBuilder.doesNotContain": "を含まない",
  "filterBuilder.startsWith": "で始まる",
  "filterBuilder.doesNotStartWith": "で始まらない",
  "filterBuilder.endsWith": "で終わる",
  "filterBuilder.doesNotEndWith": "で終わらない",
  "filterBuilder.is": "が一致",
  "filterBuilder.isNot": "が一致しない",
  "filterBuilder.operatorAria": "比較方法",
  "filterBuilder.fieldAria": "項目",
  "filterBuilder.value": "値",
  "filterBuilder.maximum": "上限",
  "filterBuilder.to": "〜",
  "filterBuilder.and": "から",
  "filterBuilder.days": "日",
  "filterBuilder.dayCount": "日数",
  "filterBuilder.date": "日付",
  "filterBuilder.endDate": "終了日",
  "filterBuilder.minimumVotes": "最低投票数を追加",
  "filterBuilder.minimumVotesAria": "最低投票数",
  "filterBuilder.votesSuffix": "票以上",
  "filterBuilder.removeMinimumVotes": "最低投票数を削除",
  "filterBuilder.unitMinutes": "分",
  "filterBuilder.yes": "はい",
  "filterBuilder.no": "いいえ",
  "title.catalogFilters.sectionRatings": "評価",
  "title.catalogFilters.ratingSource": "評価の提供元",
  "title.catalogFilters.addRating": "評価を追加",
  "title.catalogFilters.hideUnrated": "これらの評価がないタイトルを非表示",
  "title.catalogFilters.legacyMinimumRating": "最低評価 {{value}}",
  "title.catalogFilters.sectionAbout": "作品情報",
  "title.catalogFilters.originalLanguage": "原語",
  "title.catalogFilters.country": "国",
  "title.catalogFilters.studio": "スタジオ",
  "title.catalogFilters.network": "放送局",
  "title.catalogFilters.ageRating": "レーティング",
  "title.catalogFilters.sectionDates": "日付",
  "title.catalogFilters.addDate": "日付を追加",
  "title.catalogFilters.dateRelease": "公開日",
  "title.catalogFilters.dateDigitalRelease": "デジタル配信日",
  "title.catalogFilters.dateFirstAired": "初回放送",
  "title.catalogFilters.dateEpisodeAired": "エピソード放送日",
  "title.catalogFilters.dateAdded": "追加日",
  "title.catalogFilters.sectionFiles": "ファイル",
  "title.catalogFilters.resolution": "解像度",
  "title.catalogFilters.hdrFormat": "HDR 形式",
  "title.catalogFilters.audioCodec": "音声コーデック",
  "title.catalogFilters.sectionLibrary": "マイライブラリ",
  "title.catalogFilters.qualityProfile": "品質プロファイル",
  "title.catalogFilters.minimumAvailability": "最低公開状況",
  "title.catalogFilters.seasonsMonitored": "監視中のシーズン",
  "title.catalogFilters.episodesMonitored": "監視中のエピソード",
  "title.catalogFilters.monitoredAll": "すべて",
  "title.catalogFilters.monitoredSome": "一部",
  "title.catalogFilters.monitoredNone": "なし",
  "title.catalogFilters.hasMissingSeason": "欠落シーズンあり",
  "title.catalogFilters.releaseGroup": "リリースグループ",
  "title.catalogFilters.sectionNumbers": "サイズと数",
  "title.catalogFilters.addNumber": "サイズまたは数を追加",
  "title.catalogFilters.sizeOnDisk": "ディスク上のサイズ",
  "title.catalogFilters.averageEpisodeSize": "エピソードの平均サイズ",
  "title.catalogFilters.seasonCount": "シーズン数",
  "title.catalogFilters.episodeProgress": "ディスク上のエピソード",
  "title.catalogFilters.runtime": "上映時間",
  "title.catalogFilters.sectionText": "テキスト",
  "title.catalogFilters.addText": "テキストを追加",
  "title.catalogFilters.textTitle": "タイトル",
  "title.catalogFilters.textPath": "パス",
  "title.catalogFilters.textFileName": "ファイル名",
  "savedFilters.mine": "保存したフィルター",
  "savedFilters.manage": "管理",
  "savedFilters.loadFailed": "保存したフィルターを読み込めませんでした。",
  "savedFilters.none": "保存したフィルターなし",
  "savedFilters.defaultMarker": "既定",
  "savedFilters.save": "フィルターを保存",
  "savedFilters.saveTitle": "このフィルターを保存",
  "savedFilters.saveHint":
    "保存したフィルターはあなただけに表示され、サインインしたどのデバイスでも使えます。",
  "savedFilters.namePlaceholder": "フィルター名",
  "savedFilters.openWithThis": "このカタログをこのフィルターで開く",
  "savedFilters.keepView": "現在の表示と並び順を保持",
  "savedFilters.unsaved": "このフィルターには未保存の変更があります。",
  "savedFilters.update": "更新",
  "savedFilters.saveAsNew": "新規として保存",
  "savedFilters.revert": "元に戻す",
  "savedFilters.saveFailed": "フィルターを保存できませんでした。",
  "savedFilters.title": "保存したフィルター",
  "savedFilters.description":
    "どのページからでも保存したフィルターです。条件を使えるすべてのページで機能します。あなただけに表示されます。",
  "savedFilters.restoreLast":
    "既定のフィルターがないカタログは、前回使ったフィルターと並び順で開く",
  "savedFilters.restoreFailed": "設定を保存できませんでした。",
  "savedFilters.conditionCount": "条件: {{count}}",
  "savedFilters.noConditions": "条件なし",
  "savedFilters.needsCondition":
    "まずフィルターを1つ以上設定してから保存してください。",
  "savedFilters.keepsView": "表示と並び順を保持",
  "savedFilters.rename": "名前を変更",
  "savedFilters.renameAria": "保存したフィルターの名前",
  "savedFilters.confirmDelete": "フィルターを削除",
  "savedFilters.defaultFailed": "既定のフィルターを変更できませんでした。",
  "savedFilters.deleteFailed": "フィルターを削除できませんでした。",
  "savedFilters.empty":
    "保存したフィルターはまだありません。各ページのフィルターパネルから保存できます。",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "このフィルターの条件または値が、1 つのフィルターで使える数を超えています。",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG":
    "フィルターの値が長すぎます。",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "一覧から評価の提供元を選んでください。",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "このフィルターの数値を確認してください。各値の入力が必要で、負の値は使えず、範囲は小さい値から大きい値の順にする必要があります。",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "このフィルターの日付を確認してください。各項目に有効な日付または日数が必要で、範囲は古い日付から新しい日付の順にする必要があります。",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "保存するフィルターの名前を入力してください。",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG":
    "保存するフィルターの名前が長すぎます。",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN":
    "ここには同じ名前の保存済みフィルターがすでにあります。",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "ここで保存できるフィルターの上限に達しました。別のフィルターを保存するには 1 つ削除してください。",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND":
    "その保存済みフィルターはもう存在しません。",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE":
    "このフィルターは大きすぎて保存できません。",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID":
    "内容が無効なため、このフィルターを保存できませんでした。",
  "filterBuilder.listIncomplete":
    "このリストは不完全です。最初の 2,000 件の値のみ表示されています。",
  "title.catalogFilters.unknownProfile": "不明なプロファイル",
  "savedFilters.unreadable":
    "新しいバージョンの Scryer で保存されたため、ここでは適用できません。",
  "discovery.originalTitle": "原題",
  "savedFilters.openDiscoverWithThis": "ディスカバリーをこのフィルターで開く",
  "pageFilters.button": "フィルター",
  "pageFilters.clearAll": "すべてクリア",
  "pageFilters.sectionItem": "項目",
  "pageFilters.itemType": "項目の種類",
  "pageFilters.itemMovie": "映画",
  "pageFilters.itemEpisode": "エピソード",
  "pageFilters.itemSpecial": "特別編",
  "pageFilters.sectionEntry": "エントリー",
  "pageFilters.entryKind": "エントリーの種類",
  "pageFilters.kindSeriesPremiere": "シリーズ初回",
  "pageFilters.kindSeasonPremiere": "シーズン初回",
  "pageFilters.kindSeasonFinale": "シーズン最終回",
  "pageFilters.kindSpecial": "特別編",
  "pageFilters.episodeTitle": "エピソードタイトル",
  "pageFilters.sectionEvent": "イベント",
  "pageFilters.startedBy": "実行者",
  "pageFilters.actorUser": "ユーザー",
  "pageFilters.actorAnonymous": "匿名",
  "pageFilters.actorSystem": "システム",
  "pageFilters.eventTime": "イベント日時",
  "pageFilters.addEventTime": "イベント日時を追加",
  "savedFilters.openPageWithThis": "このページをこのフィルターで開く",
  "savedFilters.notApplicable":
    "このフィルターは、ここで表示できないメディアの種類だけを対象にしています。",
  "error.reason.INTERFACE_FILTER_BLANK":
    "フィルター項目を空にすることはできません。",
  "title.catalogFilters.minimumAge": "対象年齢",
  "title.catalogFilters.certificationLevel": "レーティング段階",
  "unit.years": "歳",
  "filterBuilder.choose": "選択",
  "savedFilters.skippedHere": "ここでは適用されない条件: {{count}}",
  "savedFilters.savedOn": "{{page}} で保存",
  "savedFilters.defaultFor": "既定にするページ:",
  "error.reason.IMPORT_DISC_TITLE_UNCLEAR":
    "このディスクは、どのタイトルが本編かを示していません。手動インポートで確認してください。",
  "error.reason.IMPORT_DISC_STREAMS_UNCLEAR":
    "本編の音声トラックと字幕トラックがディスクのすべての部分で同じではないか、引き継げないトラックがあります。手動インポートで確認してください。",
  "error.reason.IMPORT_DISC_SCRAMBLED":
    "このディスクはまだコピー保護されているため、読み取れません。",
  "error.reason.IMPORT_DISC_NAVIGATION_INCOMPLETE":
    "ディスクのインデックスまたはプレイリストのいずれかがないか、読み取れません。",
  "error.reason.IMPORT_DISC_MULTI_ANGLE":
    "このディスクの本編には複数のカメラアングルがあります。手動インポートで確認してください。",
  "error.reason.IMPORT_DISC_BDJ_UNRESOLVED":
    "このディスクは Java プログラムからタイトルを開始するため、本編を自動で特定できません。手動インポートで確認してください。",
  "error.reason.IMPORT_DISC_STILL_OR_INTERACTIVE":
    "このディスクの長いタイトルは、どれも静止画で停止するか入力を待ちます。",
  "error.reason.IMPORT_DISC_FORMAT_UNSUPPORTED":
    "このディスクは Blu-ray でも DVD でもありません。映画ファイルに変換できるのは Blu-ray と DVD のディスクだけです。",
  "error.reason.IMPORT_DISC_REMUX_QUEUED":
    "ディスクを動画ファイルに変換しています。完了するとインポートが続行されます。",
  "error.reason.IMPORT_DISC_REMUX_ENDED":
    "ディスクは動画ファイルに変換されませんでした。コピーが完了する前に終了しました。手動インポートで確認して、もう一度コピーするか別のタイトルを選んでください。",
  "error.reason.IMPORT_DISC_NO_REMUX_POLICY":
    "タイトルの品質プロファイルにトランスコードプロファイルがないため、ディスクを動画ファイルに変換できません。品質プロファイルで選ぶか、手動インポートで確認してください。",
  "error.reason.IMPORT_DISC_TRANSCODING_DISABLED":
    "このダウンロードはディスクフォルダーで、このサーバーではトランスコードが無効なため、動画ファイルに変換できません。ダウンロードは確認用に保持されます。",
  "error.reason.IMPORT_DISC_SEAM_UNALIGNED":
    "このディスクの本編の一部は、クリップからきれいに切り出せません。手動インポートで確認してください。",
  "error.reason.IMPORT_DISC_LAYOUT_TOO_LARGE":
    "このディスクの本編は、Scryer が 1 つのソースとして読み取れる数より多くの断片に分かれています。手動インポートで確認してください。",
  "error.reason.IMPORT_DISC_DOLBY_VISION_UNCLEAR":
    "このディスクの本編は Dolby Vision ですが、どのストリームがそれを運んでいるか Scryer が判断できないため、ディスクはコピーされませんでした。手動インポートで確認してください。",
  "error.reason.IMPORT_DISC_DOLBY_VISION_NEEDS_REMUX":
    "このディスクの本編は Dolby Vision ですが、タイトルのトランスコードプロファイルでは失われます。音声のみを変換するか、Dolby Vision を引き継げない設定で映像をエンコードするためです。SVT-AV1 または libaom で 10 ビット AV1 に、または x265 で 10 ビット HEVC にエンコードするトランスコードプロファイルか、コピーのみのものを選ぶか、手動インポートで確認してください。",
  "error.reason.IMPORT_DISC_OTHER_TITLE_QUEUED":
    "このダウンロードの別のタイトルが、このインポート用にすでに動画ファイルへ変換されています。この選択は使用されませんでした。その変換が終わるのを待つか取り消してから、もう一度選択してください。",
  "error.reason.IMPORT_DISC_TITLE_ALREADY_PLACED":
    "このダウンロードのディスクはすでに映画ファイルをライブラリに配置しているため、ほかのタイトルはコピーされません。ライブラリのファイルはそのまま残されます。",
  "error.reason.IMPORT_INCUMBENT_PLACED_BY_THIS_DOWNLOAD":
    "このダウンロードはすでにこの映画をライブラリに配置しているため、ディスクからコピーしたタイトルは再度インポートされませんでした。ライブラリのファイルはそのまま残されています。",
  "error.reason.IMPORT_EPISODE_TITLE_NAMES_ANOTHER_EPISODE":
    "ファイルの番号はあるエピソードを示していますが、ファイル名にはこのシリーズの別のエピソードのタイトルが含まれています。手動インポートで正しいエピソードを割り当ててください。",
  "error.reason.IMPORT_DESTINATION_PARENT_CHANGED":
    "ファイルの配置中に保存先フォルダーが変わったため、ファイルはライブラリに追加されませんでした。インポートは再試行されます。",
  "error.reason.IMPORT_REPORTED_SOURCE_IS_LIBRARY_FILE":
    "ダウンロードクライアントが報告したファイルは、すでにライブラリの別のタイトルのものです。何もインポートせず、ファイルは元の場所に残しました。",
  "error.reason.IMPORT_REPORTED_SOURCE_IN_RECYCLE_FOLDER":
    "ダウンロードクライアントが報告したファイルは、ごみ箱のフォルダー内にあります。何もインポートせず、ファイルは元の場所に残しました。",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "このタイトルにはその品質プロファイルがないか、このタイトルではオフになっています。",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "ファイルの保存先はすでにこのタイトルの別の品質プロファイル用に保持されているため、このダウンロードは手動インポートを待ちます。",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "置き換え対象のライブラリファイルはこのタイトルの別の品質プロファイル用に保持されているため、そのまま残されました。",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "これはこのタイトルの別の品質プロファイルのものです。ページを再読み込みして、もう一度お試しください。",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "このウォンテッド項目は別のタイトルのものです。ページを再読み込みして、もう一度お試しください。",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "ライブラリがメインの品質プロファイルに加えてこの品質プロファイルを追加しているか、タイトルがこれのファイルを保持しているため、削除できません。",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "リネームテンプレートで {quality_profile}、またはそれを含む省略可能なグループがドットの直後に置かれています。代わりに前にスペースかダッシュを入れてください。",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "このライブラリは品質プロファイルを追加しているため、リネームテンプレートに {quality_profile} が必要です。テンプレートにトークンを追加してから、もう一度保存してください。",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "これらのファイルはタイトルの異なる品質プロファイルに属しているため、その中からプライマリファイルを1つ選ぶことはできません。",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "この統合では、移動先タイトルのライブラリが追加していない品質プロファイルのファイルが持ち込まれます。先にその品質プロファイルを移動先のライブラリに追加してください。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "その品質プロファイルでこのファイルが付くはずの名前は、ディスク上の別のファイルがすでに使っています。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "移動中にファイルが変更されたため、何も移動されませんでした。もう一度お試しください。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "このタイトルにはその品質プロファイルがないか、このタイトルではオフになっています。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "ファイルの名前変更に失敗しました。ファイルは元のままです。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "その品質プロファイルでのファイル名を決められませんでした。ライブラリのリネームテンプレートを確認してください。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "このファイルはすでにその品質プロファイルに属しています。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "その品質プロファイルは別のルートフォルダにファイルを置くため、そこへのファイル移動はまだサポートされていません。",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "このファイルは別のタイトルのリンクされた映画と共有されているため、別の品質プロファイルに移動できません。",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "このライブラリはすでにその品質プロファイルを追加しています。",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "その品質プロファイルが見つかりませんでした。ページを再読み込みしてもう一度お試しください。",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND":
    "ライブラリが見つかりませんでした。",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "メインの品質プロファイルはここでは変更できません。",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "置き換え用のファイルは、置き換え対象のファイルとは別の品質プロファイルに属しています。",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "それはすでにライブラリのメインの品質プロファイルです。別のものを選んでください。",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "各品質プロファイルのファイルはタイトルのフォルダに置かれるため、それぞれに固有の名前を付けるにはリネームテンプレートに {quality_profile} が必要です。テンプレートにトークンを追加してから、もう一度お試しください。",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "品質プロファイルのファイルを別のルートフォルダに置く機能はまだ利用できません。",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND":
    "タイトルが見つかりませんでした。",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "このタイトルのライブラリはこの品質プロファイルを追加していません。",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "このタイトルはこの品質プロファイルの代わりに別の品質プロファイルを使用しています。",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "一度に変更するには選択したタイトルが多すぎます。タイトルを減らしてもう一度お試しください。",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "その品質プロファイルはこのタイトルのライブラリに追加されていません。ページを再読み込みしてもう一度お試しください。",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE":
    "その品質プロファイルはもう存在しません。",
  "qualityProfiles.addedFallback": "追加の品質プロファイル",
  "qualityProfiles.mainFallback": "メインの品質プロファイル",
  "qualityProfiles.wanted": "未取得",
  "qualityProfiles.noFileYet": "まだファイルはありません。",
  "qualityProfiles.moveAction": "別の品質プロファイルに移動",
  "qualityProfiles.import.asDownloaded": "ダウンロード時のまま",
  "qualityProfiles.import.fileLabel": "{{file}} の品質プロファイル",
  "qualityProfiles.library.addLabel": "品質プロファイルを追加",
  "qualityProfiles.library.empty":
    "追加の品質プロファイルはありません。タイトルはメインの品質プロファイルのファイルだけを保持します。",
  "qualityProfiles.library.heading": "追加の品質プロファイル",
  "qualityProfiles.library.help":
    "このライブラリのタイトルは、ここで追加した品質プロファイルごとにもファイルを1つ保持し、タイトルのフォルダでメインのファイルの隣に置きます。リネームテンプレートに {quality_profile} が必要です。",
  "qualityProfiles.library.openRenaming": "リネームテンプレートを開く",
  "qualityProfiles.library.loadFailed":
    "追加の品質プロファイルを読み込めませんでした。",
  "qualityProfiles.library.profileLabel": "品質プロファイル",
  "qualityProfiles.library.remove": "{{name}} を削除",
  "qualityProfiles.library.removeDescription":
    "タイトルは {{name}} の検索をやめます。そのウォンテッド項目と保留中のリリースは破棄され、まだ進行中のダウンロードは手動インポートを待ちます。すでに保持しているファイルはディスクに残り、何も削除されません。後で再び追加しても、それらのファイルは再び割り当てられません。",
  "qualityProfiles.library.removeTitle": "この品質プロファイルを外しますか？",
  "qualityProfiles.library.saveFailed":
    "追加の品質プロファイルを保存できませんでした。",
  "qualityProfiles.merge.blockedHeading":
    "これらのファイルは、移動先タイトルのライブラリが追加していない品質プロファイルに属しています:",
  "qualityProfiles.merge.planItemBlocked":
    "移動先タイトルのライブラリが追加していない品質プロファイルに属しています。",
  "qualityProfiles.merge.unnamedFile": "名前のないファイル",
  "qualityProfiles.move.arrivedAsAdditional":
    "その品質プロファイルにはすでにプライマリファイルがあったため、このファイルは追加として保持されます。",
  "qualityProfiles.move.confirm": "移動",
  "qualityProfiles.move.description":
    "{{file}} が属する品質プロファイルを選んでください。ファイル名はそれに合わせて変更されます。",
  "qualityProfiles.move.destination": "品質プロファイル",
  "qualityProfiles.move.done":
    "{{file}} は {{name}} に属するようになりました。",
  "qualityProfiles.move.failed": "ファイルを移動できませんでした。",
  "qualityProfiles.move.leftPrimary":
    "{{name}} には現在プライマリファイルがありません。",
  "qualityProfiles.move.nothingDeleted":
    "何も削除されません。変わるのはこのファイルの品質プロファイルと名前だけです。",
  "qualityProfiles.move.title": "別の品質プロファイルに移動",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "このタイトルには品質プロファイル {{name}} がないか、このタイトルではオフになっています。",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "このタイトルには品質プロファイル {{name}} がないか、このタイトルではオフになっています。",
  "qualityProfiles.title.help":
    "このタイトルがファイルを保持する追加の品質プロファイルを選んでください。メインの品質プロファイルは常に適用されます。",
  "qualityProfiles.title.keepFiles": "{{name}} のファイルを保持",
  "qualityProfiles.newTitle.mainAlwaysOn": "常にオン",
  "qualityProfiles.newTitle.help":
    "タイトルはメインの品質プロファイルと、ライブラリが追加する各プロファイル付きで追加され、それぞれのファイルを保持します。ファイルを保持しないものはオフにしてください。",
  "qualityProfiles.newTitle.heading":
    "このタイトルがファイルを保持する品質プロファイル",
  "qualityProfiles.title.fromLibrary": "ライブラリから",
  "qualityProfiles.searchResults.filterLabel": "表示する結果",
  "qualityProfiles.mainBadge": "メイン",
  "qualityProfiles.autoSearch.forProfile": "{{name}} で検索",
  "qualityProfiles.autoSearch.menuLabel": "検索する品質プロファイルを選択",
  "qualityProfiles.title.offConfirm": "オフにする",
  "qualityProfiles.title.offDescription":
    "このタイトルは {{name}} の検索をやめます。このタイトルのそのウォンテッド項目と保留中のリリースは破棄され、まだ進行中のダウンロードは手動インポートを待ちます。いつでも再びオンにできます。",
  "qualityProfiles.title.offTitle":
    "このタイトルで {{name}} をオフにしますか？",
  "qualityProfiles.title.ownChoice": "このタイトルで設定済み",
  "qualityProfiles.title.saveFailed":
    "品質プロファイルの選択を保存できませんでした。",
  "qualityProfiles.title.useLibrary": "ライブラリの設定を使用",
  "rename.blocked.episodeOutsideOrder":
    "このファイルには、シリーズのエピソード順に番号がないエピソードが含まれているため、現在の名前のままです。",
  "rename.blocked.episodeTypeUnknown":
    "このファイルには、このバージョンの Scryer が認識できない種類のエピソードが含まれているため、現在の名前のままです。",
  "rename.blocked.qualityProfileNamesUnavailable":
    "このタイトルの品質プロファイル名を読み取れなかったため、ファイルは現在の名前のままです。",
  "settings.renameFunctionQualityProfileTitle": "品質プロファイル",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile} はファイルが属する追加の品質プロファイルの名前で、メインでは空になるため、メインのファイル名からはグループが消えます。追加の品質プロファイルがあるライブラリにはこのトークンが必要です。",
  "settings.renameTokenQualityProfile":
    "品質プロファイル（追加プロファイルのみ）",
  "wanted.decision.heldForOtherProfile": "別の品質プロファイルのために保留中",
  "notifications.title": "通知",
  "notifications.titleWithCount": "通知 ({{count}})",
  "notifications.empty": "まだ何もありません",
  "notifications.emptyHint":
    "閉じたメッセージとバックグラウンドに移したタスクがここに表示されます。",
  "notifications.background": "バックグラウンドで実行中",
  "notifications.recent": "最近",
  "notifications.clearAll": "すべてクリア",
  "transcoding.title": "トランスコード",
  "transcoding.disabledByEnvironment":
    "このサーバーのホストが {{variable}} でトランスコードを無効にしています。Scryer から有効にすることはできません。",
  "transcoding.refusal.disabledByEnvironment":
    "このサーバーのホストがトランスコードを無効にしています。",
  "transcoding.tab.settings": "設定",
  "transcoding.tab.profiles": "プロファイル",
  "transcoding.localWorker.machineName": "このマシン",
  "transcoding.localWorker.heading": "このマシンのワーカー",
  "transcoding.localWorker.notStarted": "まだ起動していません",
  "transcoding.localWorker.restartingAt": "{{time}} に再起動します。",
  "transcoding.localWorker.restart": "ワーカーを再起動",
  "transcoding.localWorker.restartStarted": "ワーカーを再起動しています。",
  "transcoding.localWorker.restartConfirmTitle": "ワーカーを再起動しますか？",
  "transcoding.localWorker.restartConfirm":
    "ジョブを処理中です。ジョブはキューに戻り、最初からやり直されます。",
  "transcoding.localWorker.exit.ended": "停止しました。",
  "transcoding.localWorker.exit.usage":
    "停止しました: Scryer が起動時に渡した引数を拒否しました。",
  "transcoding.localWorker.exit.stateUnusable":
    "停止しました: 状態フォルダーを使用できませんでした。",
  "transcoding.localWorker.exit.scratchUnusable":
    "停止しました: 作業フォルダーを使用できませんでした。",
  "transcoding.localWorker.exit.scratchLocked":
    "停止しました: 別のワーカープロセスが作業フォルダーを使用しています。",
  "transcoding.localWorker.exit.notEnrolled":
    "停止しました: Scryer に登録されていません。",
  "transcoding.localWorker.exit.refused":
    "停止しました: Scryer に拒否されました。",
  "transcoding.localWorker.exit.coreNotTrusted":
    "停止しました: 応答した Scryer は、登録先の Scryer ではありません。",
  "transcoding.localWorker.exit.failed":
    "エラーの後に停止しました。詳細は Scryer のログにあります。",
  "transcoding.localWorker.exit.killed":
    "強制終了されました。詳細は Scryer のログにあります。",
  "transcoding.localWorker.exit.linkTimeout":
    "接続で時間内に応答がなかったため、Scryer が停止しました。",
  "transcoding.localWorker.exit.startFailed":
    "起動できませんでした。詳細は Scryer のログにあります。",
  "transcoding.local.enabledHelp":
    "このマシンでトランスコードジョブを実行します。オンにすると Scryer のトランスコードワーカーと ffmpeg がインストールされ、各リリースは使用前に検証されます。オフにすると削除されます。",
  "transcoding.local.enableTitle": "このマシンでトランスコードしますか？",
  "transcoding.local.enableDescription":
    "このマシンでトランスコードするには、Scryer が追加のソフトウェア（トランスコードワーカーと ffmpeg）をインストールする必要があります。",
  "transcoding.local.enableConfirm": "インストールしてオンにする",
  "transcoding.local.disableTitle":
    "このマシンでのトランスコードを停止しますか？",
  "transcoding.local.disableDescription":
    "このマシンでのトランスコードをオフにすると、インストール済みのソフトウェアが削除されます。このマシンで実行中のジョブは停止してキューに戻り、別のワーカーを待って最初からやり直されます。",
  "transcoding.local.disableConfirm": "オフにして削除",
  "transcoding.local.autoUpdateOffTitle": "自動アップデートをオフにしますか？",
  "transcoding.local.autoUpdateOffDescription":
    "アップデートをオフにすると、Scryer は脆弱性を修正するためにこのソフトウェアを更新できなくなります。",
  "transcoding.local.autoUpdateOffConfirm": "アップデートをオフにする",
  "transcoding.local.autoUpdateHelp":
    "トランスコードワーカーと ffmpeg の新しいリリースが公開されたらインストールします。新しいリリースが検証されるまで、インストール済みのリリースを使い続けます。",
  "transcoding.local.removing":
    "インストール済みのソフトウェアを削除しています…",
  "transcoding.local.installNow": "今すぐインストール",
  "transcoding.managedFfmpeg.unavailable":
    "このプラットフォーム向けの Scryer の ffmpeg ビルドはありません。",
  "transcoding.managedFfmpeg.notInstalled": "未インストールです。",
  "transcoding.managedFfmpeg.installed": "インストール済み: {{version}}",
  "transcoding.managedFfmpeg.updateAvailable":
    "バージョン {{version}} が利用できます。",
  "transcoding.managedFfmpeg.upToDate": "最新です。",
  "transcoding.managedFfmpeg.notChecked": "更新はまだ確認されていません。",
  "transcoding.managedFfmpeg.lastChecked": "最終確認: {{time}}。",
  "transcoding.managedFfmpeg.check": "アップデートを確認",
  "transcoding.managedFfmpeg.outdated":
    "Scryer の ffmpeg {{installed}} は古すぎるため、ディスクの読み取り、メニューの表示、プレビューの作成ができません。ほかのトランスコードは引き続き実行します。ディスクを扱うには {{required}} にアップグレードしてください。",
  "transcoding.managedFfmpeg.phase.verifying": "リリース {{version}} を検証中…",
  "transcoding.managedFfmpeg.phase.downloading":
    "{{version}} をダウンロード中: {{total}} 中 {{downloaded}}",
  "transcoding.managedFfmpeg.phase.unpacking": "{{version}} を展開中…",
  "transcoding.managedFfmpeg.lastFailure":
    "前回の試行は失敗しました ({{time}}): {{reason}}",
  "transcoding.managedFfmpeg.autoUpdate": "自動でアップデート",
  "transcoding.managedFfmpeg.enabled": "このマシンでトランスコード",
  "transcoding.refusal.managedFfmpegHostTooSmall":
    "このマシンは小規模ホストのため、トランスコードはリモートワーカーと SSH ホストでのみ行います。",
  "transcoding.refusal.managedFfmpegNotInstalled":
    "Scryer の ffmpeg はインストールされていません。",
  "transcoding.refusal.managedFfmpegPlatformUnsupported":
    "このプラットフォーム向けの Scryer の ffmpeg ビルドはありません。",
  "transcoding.refusal.managedFfmpegInstallInProgress":
    "Scryer の ffmpeg のインストールまたはアップデートがすでに実行中です。",
  "transcoding.refusal.managedFfmpegAlreadyInstalled":
    "Scryer の ffmpeg はすでにインストールされています。変更するにはアップデートを使ってください。",
  "transcoding.refusal.managedFfmpegNoUpdate":
    "Scryer の ffmpeg の新しいリリースは見つかっていません。",
  "transcoding.refusal.managedFfmpegReleaseUnreachable":
    "ffmpeg のリリースをダウンロードできませんでした。後でもう一度お試しください。",
  "transcoding.refusal.managedFfmpegSignatureInvalid":
    "ffmpeg リリースの署名を検証できなかったため、何もインストールしていません。",
  "transcoding.refusal.managedFfmpegManifestInvalid":
    "Scryer が ffmpeg リリースのマニフェストを読み取れないため、何もインストールしていません。",
  "transcoding.refusal.managedFfmpegArchiveMismatch":
    "ダウンロードした ffmpeg アーカイブがリリースと一致しないため、何もインストールしていません。",
  "transcoding.refusal.managedFfmpegArchiveUnsafe":
    "ffmpeg アーカイブに安全でない項目が含まれているため、何もインストールしていません。",
  "transcoding.refusal.managedFfmpegBinaryMismatch":
    "アーカイブ内の ffmpeg がリリースと一致しないため、何もインストールしていません。",
  "transcoding.refusal.managedFfmpegWriteFailed":
    "Scryer の ffmpeg をこのマシンに保存できませんでした。",
  "transcoding.refusal.managedFfmpegVerificationNotCompiled":
    "この Scryer ビルドは ffmpeg リリースを検証できないため、何もインストールしません。",
  "transcoding.managedFfmpeg.binaryMissing":
    "このリリースのバイナリが見つかりません。Scryer の ffmpeg を再び使うには再インストールしてください。",
  "transcoding.refusal.managedFfmpegGlibcTooOld":
    "この Scryer の ffmpeg ビルドには glibc {{required}} 以降が必要ですが、このマシンの glibc は {{host}} のため、何もインストールされませんでした。",
  "transcoding.refusal.managedFfmpegNewBinaryDidNotRun":
    "Scryer の ffmpeg {{version}} はダウンロードされましたが起動しなかったため、インストールされませんでした。",
  "transcoding.refusal.managedFfmpegNewBinaryDidNotRunKept":
    "Scryer の ffmpeg {{version}} はダウンロードされましたが起動しなかったため、使用されていません。引き続き {{kept}} を使用します。",
  "transcoding.refusal.managedFfmpegNewBinaryTooOld":
    "Scryer の ffmpeg {{version}} はダウンロードされましたが、Scryer が必要とするより古いバージョンを報告したため、インストールされませんでした。",
  "transcoding.refusal.managedFfmpegNewBinaryTooOldKept":
    "Scryer の ffmpeg {{version}} はダウンロードされましたが、Scryer が必要とするより古いバージョンを報告したため、使用されていません。引き続き {{kept}} を使用します。",
  "transcoding.refusal.managedFfmpegInstallFailed":
    "Scryer の ffmpeg をインストールできませんでした。詳細はサーバーログを確認してください。",
  "transcoding.refusal.managedFfmpegRemoveFailed":
    "Scryer の ffmpeg を削除できませんでした。Scryer がまもなく再試行します。",
  "transcoding.managedWorker.heading": "トランスコードワーカー",
  "transcoding.managedWorker.binaryMissing":
    "このリリースのワーカーが見つかりません。このマシンで再びトランスコードするには再インストールしてください。",
  "transcoding.managedWorker.unavailable":
    "このプラットフォーム向けのトランスコードワーカーは作られていません。",
  "transcoding.managedWorker.outdated":
    "ワーカー {{installed}} は、このバージョンの Scryer が必要とする {{required}} より古いため、起動されません。このマシンでトランスコードするには {{required}} をインストールしてください。",
  "transcoding.refusal.managedWorkerNotInstalled":
    "トランスコードワーカーはインストールされていません。",
  "transcoding.refusal.localWorkerSwitchedOff":
    "このマシンでのトランスコードがオフのため、再起動するワーカーはありません。",
  "transcoding.refusal.localWorkerNoScratch":
    "Scryer にトランスコード用の作業フォルダーがないため、このマシンのワーカーは実行できません。",
  "transcoding.refusal.managedWorkerInstallInProgress":
    "トランスコードワーカーのインストールまたは更新がすでに実行中です。",
  "transcoding.refusal.managedWorkerAlreadyInstalled":
    "トランスコードワーカーはすでにインストールされています。変更するには更新を使ってください。",
  "transcoding.refusal.managedWorkerNoUpdate":
    "トランスコードワーカーの新しいリリースは見つかっていません。",
  "transcoding.refusal.managedWorkerReleaseUnreachable":
    "トランスコードワーカーのリリースをダウンロードできませんでした。後でもう一度お試しください。",
  "transcoding.refusal.managedWorkerSignatureInvalid":
    "トランスコードワーカーのリリースの署名を検証できなかったため、何もインストールしていません。",
  "transcoding.refusal.managedWorkerManifestInvalid":
    "トランスコードワーカーのリリースのマニフェストを Scryer が読めないため、何もインストールしていません。",
  "transcoding.refusal.managedWorkerArchiveMismatch":
    "ダウンロードしたトランスコードワーカーのアーカイブがリリースと一致しないため、何もインストールしていません。",
  "transcoding.refusal.managedWorkerArchiveUnsafe":
    "トランスコードワーカーのアーカイブに安全でない項目が含まれているため、何もインストールしていません。",
  "transcoding.refusal.managedWorkerBinaryMismatch":
    "トランスコードワーカーのアーカイブ内のプログラムがリリースと一致しないため、何もインストールしていません。",
  "transcoding.refusal.managedWorkerWriteFailed":
    "トランスコードワーカーをこのマシンに保存できませんでした。",
  "transcoding.refusal.managedWorkerVerificationNotCompiled":
    "この Scryer のビルドはトランスコードワーカーのリリースを検証できないため、インストールしません。",
  "transcoding.refusal.managedWorkerGlibcTooOld":
    "このトランスコードワーカーのビルドには glibc {{required}} 以降が必要ですが、このマシンは glibc {{host}} のため、何もインストールしていません。",
  "transcoding.refusal.managedWorkerInstallFailed":
    "トランスコードワーカーをインストールできませんでした。詳細はサーバーログを確認してください。",
  "transcoding.refusal.managedWorkerRemoveFailed":
    "トランスコードワーカーを削除できませんでした。Scryer がまもなく再試行します。",
  "transcoding.refusal.managedWorkerNewBinaryDidNotRun":
    "トランスコードワーカー {{version}} をダウンロードしましたが実行できなかったため、インストールしていません。",
  "transcoding.refusal.managedWorkerNewBinaryDidNotRunKept":
    "トランスコードワーカー {{version}} をダウンロードしましたが実行できなかったため、使用していません。{{kept}} を使い続けます。",
  "transcoding.refusal.managedWorkerNewBinaryWrongVersion":
    "トランスコードワーカー {{version}} をダウンロードしましたが別のバージョンを報告したため、インストールしていません。",
  "transcoding.refusal.managedWorkerNewBinaryWrongVersionKept":
    "トランスコードワーカー {{version}} をダウンロードしましたが別のバージョンを報告したため、使用していません。{{kept}} を使い続けます。",
  "transcoding.settings.addWindow": "時間帯を追加",
  "transcoding.settings.allowedAlways": "現在トランスコードを実行できます。",
  "transcoding.settings.allowedUntil":
    "{{time}} まではトランスコードを実行できます。",
  "transcoding.settings.blockedOutsideWindow":
    "現在はトランスコードのスケジュール外です。",
  "transcoding.settings.blockedPaused": "トランスコードは一時停止中です。",
  "transcoding.settings.blockedUntil":
    "{{time}} まではトランスコードのスケジュール外です。",
  "transcoding.settings.noWindows":
    "時間帯なし: トランスコードはいつでも実行できます。",
  "transcoding.settings.paused": "トランスコードを一時停止",
  "transcoding.settings.pausedHelp":
    "オフにするまで、実行中のエンコードは一時停止し、待機中のエンコードは待ちます。",
  "transcoding.settings.removeWindow": "時間帯を削除",
  "transcoding.settings.saved": "トランスコード設定を保存しました。",
  "transcoding.settings.schedule": "スケジュール",
  "transcoding.settings.scheduleHelp":
    "トランスコードは、このインスタンスの現地時間で、これらの時間帯の中でのみ実行されます。ワーカーごとに独自のスケジュールを設定できます。",
  "transcoding.settings.windowEnd": "終了",
  "transcoding.settings.windowHelp":
    "終了が開始より後でない時間帯は深夜 0 時をまたぎます。開始と終了が同じ場合は、開始から丸 24 時間です。",
  "transcoding.settings.windowStart": "開始",
  "transcoding.settings.windowStartFor": "時間帯 {{number}} の開始",
  "transcoding.settings.windowEndFor": "時間帯 {{number}} の終了",
  "transcoding.detailsFor": "{{name}} の詳細",
  "transcoding.profile.audio": "音声",
  "transcoding.profile.audioCopied": "音声トラックはそのままコピーされます。",
  "transcoding.profile.deleteHelp":
    "トランスコードプロファイルを削除します。元に戻すことはできません。",
  "transcoding.profile.deleteTitle": "{{name}} を削除しますか？",
  "transcoding.profile.empty": "トランスコードプロファイルはまだありません。",
  "transcoding.profile.reportedBy": "報告元: {{machines}}。",
  "transcoding.profile.noToneMappingMachine":
    "HDR を SDR に変換できると報告したマシンはまだありません。HDR のソースは、変換できるマシンが現れるまで待機します。",
  "transcoding.profile.new": "新しいプロファイル",
  "transcoding.profile.saved": "トランスコードプロファイルを保存しました。",
  "transcoding.profile.video": "映像",
  "transcoding.profile.videoCopied": "映像はそのままコピーされます。",
  "transcoding.profile.title": "トランスコードプロファイル",
  "transcoding.profile.editTitle": "トランスコードプロファイルを編集",
  "transcoding.profile.usedBy": "使用元",
  "transcoding.profile.rules": "ルール:",
  "transcoding.profile.notUsed": "未使用",
  "transcoding.profile.copiedUnchanged": "そのままコピー",
  "transcoding.profile.customArguments": "カスタム引数",
  "transcoding.profile.qualityValue": "品質 {{value}}",
  "transcoding.profile.nothingEncoded":
    "映像と音声がどちらもオフのため、このプロファイルでは何も変わりません。ディスクをそのままコピーするにはリマックスを選んでください。",
  "transcoding.profile.kind.ENCODE": "エンコード",
  "transcoding.profile.kind.REMUX": "リマックス",
  "transcoding.profile.kindHelp.ENCODE":
    "映像、音声、またはその両方を再エンコードします。",
  "transcoding.profile.kindHelp.REMUX":
    "Blu-ray または DVD ディスクを 1 つの MKV ファイルにコピーします。再エンコードは行わず、ほかのファイルには手を加えません。",
  "transcoding.profile.videoOffHelp":
    "オフにすると映像はそのままコピーされます。",
  "transcoding.profile.audioOffHelp":
    "オフにするとすべての音声トラックがそのままコピーされます。",
  "transcoding.profile.appliesTo": "対象",
  "transcoding.profile.blurayDiscs": "Blu-ray または DVD ディスク",
  "transcoding.profile.remuxDiscs": "1 つの MKV にコピー",
  "transcoding.profile.otherFiles": "その他のファイル",
  "transcoding.profile.otherFilesLeft": "そのまま",
  "transcoding.profile.discFirst": "最初に",
  "transcoding.profile.discFirstValue": "メインタイトルを 1 つの MKV にコピー",
  "transcoding.profile.discThen": "次に",
  "transcoding.profile.discThenEncode": "上の設定でエンコード",
  "transcoding.profile.discThenRemux": "コピーしたまま、元のコーデックで保持",
  "transcoding.profile.discLpcm": "LPCM 音声",
  "transcoding.profile.discLpcmValue": "FLAC として保存",
  "transcoding.field.output": "出力",
  "transcoding.hardware.setByArguments": "映像の引数で決まります",
  "transcoding.help.hardware":
    "GPU を優先では GPU でエンコードし、どの GPU もジョブを受けられないときは CPU でエンコードします。GPU 必須では GPU でのみエンコードします。",
  "transcoding.expert.videoArguments": "映像の引数",
  "transcoding.expert.audioArguments": "音声の引数",
  "transcoding.expert.commandLine": "コマンドライン",
  "transcoding.expert.test": "テスト",
  "transcoding.expert.testMachine": "テスト先",
  "transcoding.expert.noTestMachine":
    "テストできるマシンがありません。このマシンでのトランスコードをオンにするか、SSH ホストを追加するか、ワーカーを接続してください。",
  "transcoding.expert.testPassed":
    "{{machine}} で成功: {{frames}} フレームを {{seconds}} 秒で処理",
  "transcoding.expert.testFailed": "{{machine}} で失敗",
  "transcoding.refusal.testNothingToTest":
    "テストする映像または音声の引数を追加してください。",
  "transcoding.refusal.testMachineNotFound": "そのワーカーは存在しません。",
  "transcoding.refusal.testMachineNotConnected":
    "そのワーカーは接続されていません。",
  "transcoding.refusal.testMachineTooOld":
    "そのワーカーのバージョンではテストを実行できません。引数をテストするには更新してください。",
  "transcoding.refusal.testMachineBusy":
    "そのマシンはトランスコードジョブを実行中です。完了してから再試行してください。",
  "transcoding.refusal.testMachineTesting":
    "そのマシンは別のテストを実行中です。",
  "transcoding.refusal.testConnectionLost":
    "テストが終わる前にワーカーの接続が切れました。",
  "transcoding.refusal.testNoAnswer":
    "ワーカーはテストの終わり方を報告しませんでした。",
  "transcoding.refusal.testMachineUnable":
    "ワーカーはテストを実行できませんでした: ffmpeg または作業フォルダーが使用できません。",
  "transcoding.refusal.testTimedOut":
    "テストは制限時間内に終わりませんでした。",
  "transcoding.compare.action": "テストして目視で確認",
  "transcoding.compare.title": "ソースとの比較",
  "transcoding.compare.description":
    "マシンがファイルの映像を30秒コピーし、そのコピーを保存の有無にかかわらず、このフォームの現在の設定でエンコードします。両方をここで同時に再生します。",
  "transcoding.compare.caveat":
    "一部の形式でのみ動作し、すべての形式での動作は保証されません。",
  "transcoding.compare.titleField": "タイトル",
  "transcoding.compare.file": "ファイル",
  "transcoding.compare.noFiles": "このタイトルにはファイルがありません。",
  "transcoding.compare.start": "開始位置",
  "transcoding.compare.run": "比較",
  "transcoding.compare.running": "区間をコピーしてエンコードしています…",
  "transcoding.compare.failed": "比較は完了しませんでした。",
  "transcoding.compare.source": "ソース",
  "transcoding.compare.encode": "エンコード",
  "transcoding.compare.halfSize": "{{half}} · {{size}}",
  "transcoding.compare.play": "再生",
  "transcoding.compare.pause": "一時停止",
  "transcoding.compare.position": "再生位置",
  "transcoding.compare.sideBySide": "左右に並べる",
  "transcoding.compare.dividerMode": "分割線",
  "transcoding.compare.fullScreen": "全画面表示",
  "transcoding.compare.exitFullScreen": "全画面表示を終了",
  "transcoding.compare.cannotPlay":
    "お使いのブラウザーはこのファイルを再生できません。",
  "transcoding.compare.loadFailed": "このファイルを読み込めませんでした。",
  "transcoding.refusal.testNoVideoEncode":
    "このプロファイルは映像をエンコードしないため、比較するものがありません。",
  "transcoding.refusal.testSourceNotPlayable":
    "比較では {{codec}} のソース映像を表示できません。",
  "transcoding.refusal.testSourceDolbyVision":
    "比較では Dolby Vision プロファイル {{profile}} を表示できません。",
  "transcoding.refusal.testStartOutOfRange":
    "開始位置はファイルの範囲内にする必要があります（長さ {{seconds}} 秒）。",
  "transcoding.refusal.testMachineCannotEncode":
    "そのマシンにはこのプロファイルの映像用エンコーダーがありません。",
  "transcoding.refusal.testSourceChanged":
    "マシンが読み込んでいる間にファイルが変更されました。",
  "transcoding.qualityProfile.help":
    "この品質プロファイルで取得したファイルを、トランスコードプロファイルで変換します。",
  "transcoding.qualityProfile.noProfiles":
    "トランスコードプロファイルはまだありません。",
  "transcoding.qualityProfile.createProfile":
    "トランスコードプロファイルを作成",
  "transcoding.qualityProfile.noTranscode": "トランスコードしない",
  "transcoding.qualityProfile.original": "元のファイル",
  "transcoding.original.placeholder": "残すか削除するかを選択",
  "transcoding.qualityProfile.profile": "トランスコードプロファイル",
  "transcoding.qualityProfile.saved": "トランスコードの選択を保存しました。",
  "transcoding.original.KEEP": "元のファイルを残す",
  "transcoding.original.DELETE": "元のファイルを削除",
  "transcoding.originalHelp.KEEP":
    "エンコードがライブラリに入った後も元のファイルは残ります。",
  "transcoding.originalHelp.DELETE":
    "エンコードが検証されてライブラリに入ると、元のファイルは削除されます。ごみ箱が有効な場合はごみ箱に移動します。ディスクの場合、ダウンロードクライアントで「完了時に削除」が有効なら、特典を含むダウンロード全体が完全に削除されます。トレントは先にシードを完了します。",
  "transcoding.mediaInfo.sectionSource": "エンコード元",
  "transcoding.mediaInfo.kind": "作成元",
  "transcoding.mediaInfo.kind.TRANSCODE": "Scryer のトランスコード",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE": "Scryer 外で作成したエンコード",
  "transcoding.queue.action": "トランスコード",
  "transcoding.queue.title": "このファイルをトランスコード",
  "transcoding.queue.description":
    "Scryer は選んだプロファイルでこのファイルをエンコードし、置き換えを選ばない限り元のファイルを横に残します。",
  "transcoding.queue.pickProfile": "プロファイルを選択",
  "transcoding.queue.replace": "元のファイルを置き換える",
  "transcoding.queue.replaceHelp":
    "エンコード結果がライブラリに入った時点で、ごみ箱の設定に従って元のファイルを削除します。",
  "transcoding.queue.queued": "トランスコードのキューに入れました。",
  "transcoding.queue.retried":
    "トランスコードプロファイルの現在の内容で、もう一度キューに入れました。",
  "transcoding.queue.failed": "トランスコードをキューに入れられませんでした。",
  "transcoding.mediaInfo.originalReplaced": "元のファイルは置き換え済み",
  "transcoding.mediaInfo.originalReplacedHelp":
    "このエンコードの元になったファイルは、その後アップグレード、置き換え、または削除されました。",
  "transcoding.mediaInfo.sourceFile": "元のファイル",
  "transcoding.mediaInfo.quality": "品質",
  "transcoding.record.button": "トランスコード情報",
  "transcoding.record.title": "トランスコード情報",
  "transcoding.record.description": "Scryer がこのファイルの作成に使ったもの。",
  "transcoding.record.none":
    "このファイルにはトランスコードの記録が保存されていません。",
  "transcoding.record.sectionProfile": "プロファイル設定",
  "transcoding.record.sectionChoices": "自動の選択",
  "transcoding.record.sectionInput": "エンコーダーへの入力",
  "transcoding.record.sectionTool": "トランスコーダー",
  "transcoding.record.profile": "プロファイル",
  "transcoding.record.revision": "リビジョン",
  "transcoding.record.videoEncoder": "映像エンコーダー",
  "transcoding.record.rate": "レート制御",
  "transcoding.record.rate.CRF": "CRF {{value}}",
  "transcoding.record.rate.CQ": "CQ {{value}}",
  "transcoding.record.rate.QUALITY": "品質 {{value}}",
  "transcoding.record.rate.BITRATE": "{{value}} kbps",
  "transcoding.record.preset": "速度プリセット",
  "transcoding.record.presetSource.PROFILE": "{{preset}}（プロファイルで指定）",
  "transcoding.record.presetSource.EFFORT_DEFAULT":
    "{{preset}}（労力に対するエンコーダーの既定値）",
  "transcoding.record.hdr.SDR": "HDR ではない",
  "transcoding.record.hdr.KEPT": "HDR を維持",
  "transcoding.record.hdr.KEPT_WITHOUT_METADATA":
    "HDR を維持（マスタリングメタデータなし）",
  "transcoding.record.hdr.TONE_MAPPED": "HDR を SDR に変換",
  "transcoding.record.fields": "インターレース",
  "transcoding.record.fields.PROGRESSIVE": "プログレッシブ、変更なし",
  "transcoding.record.fields.SOFT_TELECINE":
    "プルダウンフラグ付きのフィルム、変更なし",
  "transcoding.record.fields.HARD_TELECINE":
    "テレシネされたフィルム、フィルムのフレームレートへ逆テレシネ",
  "transcoding.record.fields.INTERLACED":
    "インターレース、フィールドレートでインターレース解除",
  "transcoding.record.fields.MIXED":
    "混在または不明、フィールドレートでインターレース解除",
  "transcoding.record.fields.UNKNOWN": "このバージョンでは不明",
  "transcoding.record.filmRate.APPLIED":
    "プルダウンフラグ付きのフィルム、フィルムのフレームレートに設定",
  "transcoding.record.filmRate.UNKNOWN":
    "プルダウンフラグ付きのフィルム、結果はこのバージョンでは不明",
  "transcoding.record.filmRate.KEPT.NO_FIRST_FRAME":
    "プルダウンフラグ付きのフィルム、ソースのタイミングを維持: 最初のフレームにタイムスタンプがありません",
  "transcoding.record.filmRate.KEPT.NO_TIME":
    "プルダウンフラグ付きのフィルム、ソースのタイミングを維持: タイムスタンプのないフレームがあります",
  "transcoding.record.filmRate.KEPT.UNEVEN_STEP":
    "プルダウンフラグ付きのフィルム、ソースのタイミングを維持: 2 または 3 フィールド分表示されないフレームがあります",
  "transcoding.record.filmRate.KEPT.OFF_RATE":
    "プルダウンフラグ付きのフィルム、ソースのタイミングを維持: フィルムのフレームレートに合わないフレームがあります",
  "transcoding.record.filmRate.KEPT.UNREAD":
    "プルダウンフラグ付きのフィルム、ソースのタイミングを維持: フレームのタイムスタンプを読み取れませんでした",
  "transcoding.record.filmRate.KEPT.OUT_OF_TIME":
    "プルダウンフラグ付きのフィルム、ソースのタイミングを維持: 全フレームの読み取りに時間がかかりすぎました",
  "transcoding.record.filmRate.KEPT.COMPARISON":
    "プルダウンフラグ付きのフィルム、ソースのタイミングを維持: 比較ではソースのタイミングを維持します",
  "transcoding.record.filmRate.KEPT.UNKNOWN":
    "プルダウンフラグ付きのフィルム、ソースのタイミングを維持: 理由はこのバージョンでは不明です",
  "transcoding.record.filmRate.atFrame": "{{reason}} (フレーム {{frame}})",
  "transcoding.record.bitDepth.SOURCE": "ソースと同じ",
  "transcoding.record.sourceBitDepth": "ソースのビット深度",
  "transcoding.record.bits": "{{count}} ビット",
  "transcoding.record.bits.one": "{{count}} ビット",
  "transcoding.record.notices": "引き継がれないもの",
  "transcoding.record.contentType": "コンテンツの種類",
  "transcoding.record.contentType.ANIME": "アニメ",
  "transcoding.record.contentType.ANIMATION": "アニメーション",
  "transcoding.record.contentType.ACTION": "アクション",
  "transcoding.record.contentType.STANDARD": "標準",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_FACET_ANIME":
    "アニメのカテゴリにある",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_EXTERNAL_ID":
    "アニメカタログの ID がある",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_TAG":
    "アニメのタグ付き",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIME":
    "ジャンル: アニメ",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIMATION":
    "ジャンル: アニメーション",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ACTION":
    "ジャンル: アクション",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_NO_SIGNAL":
    "ほかの種類を示すものはない",
  "transcoding.record.tuning": "コンテンツの種類向けの設定",
  "transcoding.record.tuningChange":
    "{{setting}} を {{after}} に設定 (テーブル {{version}})",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_EXPERT_PROFILE":
    "なし: エキスパートプロファイルの設定をそのまま使います",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_ENCODER":
    "なし: このエンコーダーではコンテンツの種類による設定はありません",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_CONTENT":
    "コンテンツの種類を検出しました。この種類では設定を変更しません",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_BY_CONTENT_OFF":
    "なし: このプロファイルはコンテンツの種類で設定を選びません",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NO_VIDEO_ENCODE":
    "なし: 映像はそのままコピーされます",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_CONTENT_UNKNOWN":
    "なし: タイトルのコンテンツの種類が不明です",
  "transcoding.record.tuningSkipped": "{{setting}} は省略: {{reason}}",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_NOT_SCRYER_FFMPEG":
    "実行先の ffmpeg が Scryer のビルドではありません",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_FIELD_NOT_READ":
    "実行先がこの設定を読みません",
  "transcoding.record.tuningSetting.x265Tune": "x265 の tune",
  "transcoding.record.tuningSetting.svtAv1VarianceBoostStrength":
    "SVT-AV1 の variance boost 強度",
  "transcoding.record.argumentsCutByWorker":
    "ワーカーはレポートの上限に収めるため、このコマンドを短くしました。",
  "transcoding.record.argumentsCutByScryer":
    "Scryer は完全なコマンドを実行しました。この記録は上限に収めるため短くして保存しています。",
  "transcoding.record.origin.RUN_BY_SCRYER": "Scryer が実行したとおり",
  "transcoding.record.origin.AWAITING_REPORT":
    "ワーカーは実行した引数をまだ報告していません",
  "transcoding.record.notReportedYet": "未報告",
  "transcoding.record.origin.NOT_REPORTED":
    "ワーカーはこの実行の引数を報告しませんでした",
  "transcoding.record.notReported": "報告なし",
  "transcoding.record.origin.REPORTED_BY_WORKER": "ワーカーが実行したとおり",
  "transcoding.record.commandLine": "コマンドライン",
  "transcoding.record.noArguments": "引数はまだ記録されていません。",
  "transcoding.record.refused":
    "Scryer は引数を組み立てられませんでした（{{code}}）。",
  "transcoding.record.executor": "実行場所",
  "transcoding.record.executor.SCRYER_FFMPEG": "Scryer の ffmpeg",
  "transcoding.record.executor.SSH_HOST": "SSH ホスト",
  "transcoding.record.executor.REMOTE_WORKER": "リモートワーカー",
  "transcoding.record.encoderLibrary": "エンコーダーライブラリ",
  "transcoding.record.ffmpegVersion": "ffmpeg のバージョン",
  "transcoding.record.ffmpegRelease": "ffmpeg のリリース",
  "transcoding.record.distribution": "ffmpeg のビルド",
  "transcoding.record.distribution.SCRYER_MANAGED":
    "scryer-ffmpeg（Scryer が管理）",
  "transcoding.record.distribution.SCRYER_FORK": "scryer-ffmpeg",
  "transcoding.record.forkReleaseTag": "scryer-ffmpeg のリリース",
  "transcoding.record.forkLevel": "フォークレベル",
  "transcoding.field.audioAction": "音声トラック",
  "transcoding.field.bitDepth": "ビット深度",
  "transcoding.field.bitratePerChannel": "チャンネルあたりのビットレート",
  "transcoding.field.channels": "チャンネル",
  "transcoding.field.effort": "処理負荷",
  "transcoding.field.format": "形式",
  "transcoding.field.hardware": "ハードウェア",
  "transcoding.field.byContent":
    "コンテンツの種類に応じてエンコーダー設定を選ぶ",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "言語",
  "transcoding.field.level": "レベル",
  "transcoding.field.lossless": "ロスレス音声",
  "transcoding.field.quality": "品質",
  "transcoding.field.qualityScale": "品質（1～10）",
  "transcoding.field.resolution": "解像度",
  "transcoding.help.effort":
    "処理負荷を上げると、同じ品質でファイルが小さくなりますが、時間がかかります。",
  "transcoding.help.byContent":
    "Scryer はアニメやアニメーションを実写と見分け、その種類の映像向けにエンコーダーが用意しているチューニングを加えます。品質、レート、速度は設定どおりのままです。",
  "transcoding.help.qualityScale":
    "10 が最高品質で、ファイルも最大になります。",
  "transcoding.help.resolution":
    "「元と同じ」を選ぶと元のフレームサイズを保ちます。",
  "transcoding.help.simpleVideo":
    "シンプルでは、ビット深度と処理負荷は Scryer が選びます。",
  "transcoding.help.hdr":
    "SDR に変換は HDR のソースを SDR にし、Dolby Vision を破棄します。SDR のソースはそのままエンコードされます。H.264 は常に 8 ビットの SDR です。",
  "transcoding.level.SIMPLE": "シンプル",
  "transcoding.level.INTERMEDIATE": "中級",
  "transcoding.level.EXPERT": "エキスパート",
  "transcoding.levelHelp.SIMPLE":
    "品質のプリセットを選ぶと、残りは Scryer が決めます。",
  "transcoding.levelHelp.INTERMEDIATE":
    "品質を 1～10 で設定し、HDR、ビット深度、処理負荷を選びます。",
  "transcoding.levelHelp.EXPERT": "ffmpeg の引数を自分で書きます。",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.videoFormat.H264": "H.264",
  "transcoding.resolution.SAME_AS_SOURCE": "元と同じ",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "高品質",
  "transcoding.qualityPreset.BALANCED": "バランス",
  "transcoding.qualityPreset.SMALL_FILE": "小さいファイル",
  "transcoding.hdr.AUTOMATIC": "自動",
  "transcoding.hdr.TO_SDR": "SDR に変換",
  "transcoding.hdr.KEEP": "HDR を維持",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION": "HDR を維持し、Dolby Vision を除去",
  "transcoding.bitDepth.TEN": "10 ビット",
  "transcoding.bitDepth.EIGHT": "8 ビット",
  "transcoding.bitDepth.SAME_AS_SOURCE": "元と同じ",
  "transcoding.effort.SLOW": "遅い（小さいファイル）",
  "transcoding.effort.NORMAL": "標準",
  "transcoding.effort.FAST": "速い（大きいファイル）",
  "transcoding.hardware.PREFER_GPU": "GPU を優先",
  "transcoding.hardware.GPU_ONLY": "GPU 必須",
  "transcoding.hardware.CPU_ONLY": "CPU のみ",
  "transcoding.help.audioAction.CONVERT_EVERY_TRACK":
    "音声トラックは {{format}} でエンコードされます。",
  "transcoding.help.audioAction.ADD_STEREO_TRACK":
    "元の音声トラックはそのまま残り、{{format}} のステレオトラックが追加されます。",
  "transcoding.expert.argumentsBlank":
    "オンになっていますが引数がありません。ffmpeg の引数を入力するか、オフにしてください。",
  "transcoding.expert.needsPermission":
    "エキスパートには {{permission}} 権限が必要です。",
  "transcoding.expert.videoArgumentsHelp":
    "エンコーダーは -c:v で、フィルターは -vf で指定してください。-vcodec や -filter:v などのほかの書き方は拒否されます。",
  "transcoding.expert.audioArgumentsHelp":
    "エンコーダーは -c:a で、フィルターは -af で指定してください。-acodec や -filter:a などのほかの書き方は拒否されます。",
  "transcoding.profile.confirmDiscardTitle":
    "このプロファイルの変更を破棄しますか？",
  "transcoding.profile.confirmDiscardDescription":
    "このプロファイルの保存されていない変更は失われます。",
  "transcoding.gpu.dolbyVisionRefusedAutomatic":
    "GPU エンコーダーは Dolby Vision を書き込めないため、GPU 必須では Dolby Vision を含むメディアファイルは拒否されます。",
  "transcoding.gpu.byContentOnCpu":
    "SVT-AV1 または x265 による CPU でのエンコードにのみ適用されます。",
  "transcoding.gpu.eightBitOnCpu":
    "8 ビット出力は CPU でのエンコードでしか作れないため、8 ビットを超えるソースは CPU でエンコードされます。",
  "transcoding.gpu.eightBitRefused":
    "8 ビット出力は CPU でのエンコードでしか作れないため、GPU 必須では 8 ビットを超えるソースは拒否されます。",
  "transcoding.gpu.dolbyVisionOnCpu":
    "GPU エンコーダーは Dolby Vision を書き込めないため、Dolby Vision を含むメディアファイルは CPU でエンコードされます。",
  "transcoding.gpu.dolbyVisionRefused":
    "GPU エンコーダーは Dolby Vision を書き込めないため、GPU 必須では Dolby Vision を含むメディアファイルは拒否されます。「HDR を維持し、Dolby Vision を除去」なら GPU でエンコードされます。",
  "transcoding.gpu.effortNvencOnly":
    "GPU では、処理負荷を使うのは NVIDIA のエンコーダーだけです。",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "すべてのトラックを変換",
  "transcoding.audioAction.ADD_STEREO_TRACK": "ステレオトラックを追加",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "ステレオ",
  "transcoding.audioChannels.SAME_AS_SOURCE": "元と同じ",
  "transcoding.audioChannels.SURROUND_51": "5.1 サラウンド",
  "transcoding.lossless.KEEP": "ロスレストラックを維持",
  "transcoding.lossless.CONVERT": "ロスレストラックを変換",
  "transcoding.audioLanguages.ALL": "すべての言語",
  "transcoding.audioLanguages.ORIGINAL_AND_USER": "オリジナルと優先言語",
  "transcoding.refusal.audioBitrateNotOffered":
    "その音声ビットレートは選べません。",
  "transcoding.refusal.expertArguments":
    "この ffmpeg 引数はこのプロファイルに合いません。プロファイルのエンコーダーを指定しているか確認してください。",
  "transcoding.refusal.expertArgumentsNamed":
    "引数が指定している {{argument}} はこのプロファイルのエンコーダーではありません。-c:v でプロファイルのエンコーダーを指定してください。",
  "transcoding.refusal.expertText":
    "ffmpeg 引数を読み取れません。引用符をすべて閉じ、末尾をバックスラッシュにしないでください。",
  "transcoding.refusal.expertTextNamed":
    "ffmpeg 引数を {{argument}} の位置で読み取れません。引用符をすべて閉じ、末尾をバックスラッシュにしないでください。",
  "transcoding.refusal.expertTooLong":
    "ffmpeg 引数が長すぎます。短くしてください。",
  "transcoding.refusal.expertTooLongNamed":
    "{{argument}} で始まる引数が長すぎます。短くしてください。",
  "transcoding.refusal.expertWord":
    "余分な語を削除してください。出力は Scryer が書き込むため、各語はオプションかその値である必要があります。",
  "transcoding.refusal.expertWordNamed":
    "{{argument}} を削除してください。出力は Scryer が書き込むため、各語はオプションかその値である必要があります。",
  "transcoding.refusal.expertOption":
    "Scryer が自分で設定するオプション、またはエンコードの範囲を超えるオプションを削除してください。",
  "transcoding.refusal.expertOptionNamed":
    "{{argument}} を削除してください。Scryer が自分で設定するか、エンコードの範囲を超えるオプションです。",
  "transcoding.refusal.expertNoValue":
    "値のないオプションがあります。値を指定するか、削除してください。",
  "transcoding.refusal.expertNoValueNamed":
    "{{argument}} に値を指定するか、削除してください。",
  "transcoding.refusal.expertSpelling":
    "エンコーダーは -c:v または -c:a で、フィルターは -vf または -af で指定してください。",
  "transcoding.refusal.expertSpellingNamed":
    "{{argument}} は使用できる形式で書いてください。映像は -c:v と -vf、音声は -c:a と -af です。",
  "transcoding.refusal.expertSpellingAs": "{{accepted}} と書いてください。",
  "transcoding.refusal.expertSpellingNamedAs":
    "{{argument}} は {{accepted}} と書いてください。",
  "transcoding.refusal.expertFilters":
    "フィルターチェーンは 1 つにし、フィルターはカンマで区切ってください。",
  "transcoding.refusal.expertFiltersNamed":
    "2 つ目の {{argument}} を削除してください。フィルターチェーンは 1 つにし、フィルターはカンマで区切ってください。",
  "transcoding.refusal.expertStreams":
    "音声引数のメタデータオプションは、-metadata:s:a のように音声ストリームを指定する必要があります。",
  "transcoding.refusal.expertStreamsNamed":
    "{{argument}} は、-metadata:s:a のように音声ストリームを指定する必要があります。",
  "transcoding.refusal.expertEncoder":
    "映像エンコーダーを -c:v で指定してください。",
  "transcoding.refusal.expertEncoderNamed":
    "{{argument}} をエンコーダーに置き換えてください。ストリームをそのまま残すには、引数を空にしてください。",
  "transcoding.refusal.nameRequired": "名前を入力してください。",
  "transcoding.refusal.nameTooLong": "名前が長すぎます。",
  "transcoding.refusal.profileInUse":
    "品質プロファイルがこのトランスコードプロファイルを使用しています。先にその選択を解除してください。",
  "transcoding.refusal.profileNameTaken":
    "この名前のトランスコードプロファイルは既にあります。",
  "transcoding.refusal.profileNotFound":
    "このトランスコードプロファイルはもう存在しません。",
  "transcoding.refusal.qualityOutOfRange": "品質は 1～10 で指定してください。",
  "transcoding.refusal.qualityProfileNotFound":
    "この品質プロファイルはもう存在しません。",
  "transcoding.refusal.qualityProfileNotSaved":
    "トランスコードプロファイルを選ぶ前に、この品質プロファイルを保存してください。",
  "transcoding.refusal.originalNotChosen":
    "元のファイルを残すか削除するかを選択してください。",
  "transcoding.refusal.settingNotAtLevel":
    "{{field}} はこのレベルでは使用できません。",
  "transcoding.refusal.settingNotCarriedOut":
    "{{field}} はまだどのトランスコードでも実行できません。別の値を選ぶか、空にしてください。",
  "transcoding.refusal.sdrOnlyFormat": "H.264 は常に 8 ビットの SDR です。",
  "transcoding.refusal.settingRequired": "{{field}} は必須です。",
  "transcoding.refusal.settingNotForKind":
    "{{field}} はリマックスプロファイルには適用されません。",
  "transcoding.refusal.nothingToEncode":
    "このプロファイルは何も変換しません。映像、音声、またはその両方をオンにしてください。",
  "transcoding.refusal.tooManyWindows":
    "スケジュールに設定できる時間帯は最大 {{max}} 個です。",
  "transcoding.refusal.unnamedSetting": "ある設定",
  "transcoding.refusal.windowTimeInvalid":
    "時間帯 {{window}} の開始または終了時刻が正しくありません。",
  "transcoding.refusal.windowWithoutDays":
    "時間帯 {{window}} に曜日が選ばれていません。",
  "transcoding.refusal.workerScheduleWindowsNotTaken":
    "ここで設定できるのはワーカー独自の時間帯だけです。",
  "transcoding.refusal.workerAlreadyRevoked":
    "このワーカーは既に失効しています。",
  "transcoding.refusal.workerLimitReached":
    "登録できるワーカーは最大 {{max}} 台です。",
  "transcoding.refusal.workerNameReserved":
    "この名前は Scryer が自分で起動するワーカー用に予約されています。コロンを含まず、local 以外の名前を選んでください。",
  "transcoding.refusal.workerStartedByScryer":
    "このワーカーは Scryer が自動で起動します。SSH ホストまたはローカルワーカーの設定から変更してください。",
  "transcoding.refusal.workerNameTaken": "この名前のワーカーは既にあります。",
  "transcoding.refusal.pairingNotFound":
    "このワーカーはもう待機していません。アプリからもう一度接続してください。",
  "transcoding.refusal.pairingAlreadyRegistered":
    "このコンピューターはすでにワーカーとして登録されています。もう一度接続するには、一覧から削除してください。",
  "transcoding.refusal.pairingDisabled":
    "トランスコードがオフの間、または Scryer がワーカーを受け付けていない間は、この方法でワーカーを接続できません。",
  "transcoding.refusal.workerNotFound": "このワーカーはもう存在しません。",
  "transcoding.health.scratchNotWritable":
    "作業フォルダーが書き込みテストに失敗しました。",
  "transcoding.health.scratchBelowFloor":
    "作業フォルダーの空き容量がワーカーに必要な量を下回っています。",
  "transcoding.health.ffmpegMissing": "ffmpeg が見つかりません。",
  "transcoding.health.noUsableEncoder":
    "ワーカーの ffmpeg には Scryer が使えるエンコーダーがありません。",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder":
    "ワーカーはハードウェアのみを使う設定ですが、どのハードウェアエンコーダーもテストに合格しませんでした。",
  "transcoding.health.clockSkew":
    "ワーカーの時計と Scryer の時計の差が、接続で許される範囲を超えています。",
  "transcoding.health.scratchGroupWritable":
    "作業フォルダーのグループに属する他のユーザーが、中のファイルを変更できます。このフォルダーに対するグループの書き込み権限を外してください。",
  "transcoding.health.sourceGuardUnavailable":
    "ワーカーは ffmpeg によるソースファイルの読み取りを保護できなかったため、ジョブを受け付けません。",
  "transcoding.health.probing":
    "ワーカーは起動中で、作業フォルダーと ffmpeg をテストしています。テストが終わるとジョブが割り当てられます。",
  "transcoding.health.paused":
    "ワーカーはそのマシン上で一時停止されています。そこで再開されるまで新しいジョブは割り当てられません。",
  "transcoding.health.ffmpegTooOld":
    "ワーカーの ffmpeg {{release}} は、Scryer が使う最も古いバージョン {{minimum}} より古いため、ジョブは割り当てられません。",
  "transcoding.health.ffmpegReleaseUnknown":
    "ワーカーの ffmpeg はバージョン番号を報告していません。Scryer には ffmpeg {{minimum}} 以降が必要なため、ジョブは割り当てられません。",
  "transcoding.pairing.title": "接続待ち",
  "transcoding.pairing.help":
    "別のコンピューターでトランスコードアプリを開き、この Scryer の URL を入力してください。アプリにコードが表示され、ここで 5 分間待機します。コードが一致する場合にのみ承認してください。",
  "transcoding.pairing.empty": "待機中のワーカーはありません。",
  "transcoding.pairing.loadFailed": "待機中のワーカーを読み込めませんでした。",
  "transcoding.pairing.code": "コード",
  "transcoding.pairing.address": "アドレス",
  "transcoding.pairing.timeLeft": "残り時間",
  "transcoding.pairing.approveTitle": "このワーカーを承認しますか？",
  "transcoding.pairing.approveHelp":
    "アプリに同じコードが表示されている場合にのみ承認してください。承認すると、ワーカーは接続して Scryer のためにエンコードを行えるようになります。",
  "transcoding.pairing.approved": "{{name}} を承認しました。接続できます。",
  "transcoding.workers.title": "ワーカー",
  "transcoding.workers.help":
    "ワーカーは Scryer のために ffmpeg でエンコードを行うマシンです。ここで登録してから、トークンを渡してください。",
  "transcoding.workers.empty": "登録されたワーカーはありません。",
  "transcoding.workers.register": "ワーカーを登録",
  "transcoding.workers.registerHelp":
    "ワーカーに名前を付けてください。その後、接続用のトークンが一度だけ表示されます。",
  "transcoding.workers.tokenTitle": "{{name}} のトークン",
  "transcoding.workers.tokenHelp":
    "このトークンをワーカーに渡して接続してください。表示されるのは今だけで、1 回だけ使え、使われないと期限切れになります。",
  "transcoding.workers.enrolmentHelp":
    "この登録文字列をワーカーに渡して接続してください。Scryer のウェブアドレス、その鍵のフィンガープリント、トークンが含まれます。表示されるのは今だけで、1 回だけ使え、使われないと期限切れになります。",
  "transcoding.workers.noAddress":
    "このワーカーに渡せるアドレスがないため、トークンのみを表示しています。設定で公開 URL を指定し、このワーカーを削除してからもう一度登録すると、登録文字列を取得できます。",
  "transcoding.link.failed":
    "ワーカーは接続できません。Scryer がワーカー用の鍵を読み込めませんでした。理由は Scryer のログに記録されています。",
  "transcoding.workers.disconnected": "未接続",
  "transcoding.workers.holdsJob": "ジョブを保持中",
  "transcoding.workers.tokenExpires": "トークンの期限: {{time}}",
  "transcoding.workers.lastSeen": "最終確認: {{time}}",
  "transcoding.workers.lastSeenLabel": "最終確認",
  "transcoding.workers.linkProtocol": "接続プロトコル",
  "transcoding.workers.health": "状態",
  "transcoding.workers.healthOk": "報告された問題はありません",
  "transcoding.workers.lastExit": "前回の停止",
  "transcoding.workers.busy": "エンコード中",
  "transcoding.workers.idle": "待機中",
  "transcoding.workers.startingUp": "起動中",
  "transcoding.workers.takesNoJobs": "ジョブは割り当てられません",
  "transcoding.workers.rename": "名前を変更",
  "transcoding.workers.revoke": "失効",
  "transcoding.workers.revokeTitle": "{{name}} を失効させますか？",
  "transcoding.workers.revokeHelp":
    "ワーカーは接続できなくなります。削除するまでこの一覧に残ります。",
  "transcoding.workers.removeTitle": "{{name}} を削除しますか？",
  "transcoding.workers.removeHelp":
    "ワーカーはこの一覧から消え、接続できなくなります。",
  "transcoding.workers.runtime": "実行形態",
  "transcoding.workers.runtime.CONTAINER": "コンテナー",
  "transcoding.workers.runtime.NATIVE": "ネイティブ",
  "transcoding.workers.runtime.UNKNOWN": "不明",
  "transcoding.workers.status.REVOKED": "失効済み",
  "transcoding.workers.status.AWAITING_ENROLMENT": "接続待ち",
  "transcoding.workers.approvedWaiting": "承認済み、接続待ち",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "トークン期限切れ",
  "transcoding.workers.status.NEVER_CONNECTED": "接続済み、まだ応答なし",
  "transcoding.workers.status.SEEN": "応答あり",
  "transcoding.workers.system": "システム",
  "transcoding.workers.cpu": "CPU",
  "transcoding.workers.cpuWithThreads": "{{model}}（{{threads}} スレッド）",
  "transcoding.workers.memory": "メモリ",
  "transcoding.workers.scratch": "作業領域",
  "transcoding.workers.scratchFreeOfTotal": "{{total}} 中 {{free}} 空き",
  "transcoding.workers.scratchKept":
    "ディスクの読み取り分として {{kept}} を保持",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegNotFound": "見つかりません",
  "transcoding.workers.ffmpegNoRelease": "バージョン番号なし",
  "transcoding.workers.ffmpegSource.BUNDLED": "ワーカーに同梱",
  "transcoding.workers.ffmpegSource.OPERATOR": "ワーカーの設定で指定",
  "transcoding.workers.ffmpegSource.PATH": "システムパスで検出",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Jellyfin ビルド",
  "transcoding.workers.ffmpegSource.UNKNOWN": "入手元不明",
  "transcoding.workers.ffmpegBuild.CURRENT": "Scryer のビルド",
  "transcoding.workers.ffmpegBuild.OUTDATED":
    "Scryer のビルド（ディスクとメニューには古すぎます）",
  "transcoding.workers.ffmpegBuild.OUTSIDE":
    "外部のビルド（ディスクとメニューは不可）",
  "transcoding.workers.encoders": "エンコーダー",
  "transcoding.workers.hardwareEncoders": "ハードウェアエンコーダー",
  "transcoding.workers.standing.behind": "アップデートあり: {{version}}",
  "transcoding.workers.standing.behindUnknown": "アップデートあり",
  "transcoding.workers.standing.refused":
    "古すぎて接続できません。更新してください",
  "transcoding.workers.standing.tooNew":
    "この Scryer には新しすぎます。Scryer を更新してください",
  "transcoding.workers.standing.latestUnknown": "最新バージョン不明",
  "transcoding.refusal.tooManyParkedJobs":
    "ジョブは割り当てられません: このワーカーは保留ジョブを多く抱えすぎています。解放すると再びジョブを受け取れます。",
  "transcoding.refusal.parkedAfterFailedPasses":
    "ジョブは割り当てられません: このワーカーは別々のジョブでパスを続けて何度も失敗しました。次のチェックイン後に再びジョブを受け取れます。",
  "transcoding.refusal.subtitleUnsupported":
    "このファイルには、トランスコードで引き継げない字幕トラックがあります: TTML、テレテキスト、または Scryer が認識できない形式です。",
  "transcoding.notice.losesHdr10Plus":
    "エンコードではソースの HDR10+ 動的メタデータが失われ、HDR10 のみが残ります。",
  "transcoding.notice.losesEmbeddedCaptions":
    "エンコードではソース映像に埋め込まれたクローズドキャプション ({{standards}}) が失われます。",
  "transcoding.notice.coverNotCarried":
    "ソースのカバー画像は出力に引き継がれません。",
  "transcoding.notice.scanUndecided":
    "解析ではソース映像がインターレースかどうか判断できませんでした。エンコードではインターレース解除を行いません。",
  "transcoding.notice.scanUndecidedCounted":
    "解析で読み取った {{pictures}} 枚のうち、プログレッシブが {{progressive}} 枚、インターレースが {{interlaced}} 枚で、ソース映像がインターレースかどうか判断できませんでした。エンコードではインターレース解除を行いません。",
  "transcoding.notice.chromaSubsampledTo420":
    "ソースのクロマは {{chroma}} です。エンコードは 4:2:0 になります。",
  "transcoding.notice.objectAudioCopied":
    "オブジェクトオーディオのトラック ({{objectAudio}}) は Opus に変換せず、そのままコピーします。",
  "transcoding.notice.hdrColourIncomplete":
    "HDR ソースは色情報の一部 ({{missing}}) を省いています。エンコードではソースが示す内容のみを書き込みます。",
  "transcoding.notice.hdrMasteringNotWritten":
    "このソースでは、エンコーダー {{encoder}} に HDR のマスタリング情報や輝度レベル情報が渡されません。",
  "transcoding.refusal.parkedJobNotFound":
    "ワーカーはこの保留ジョブをもう保持していません。",
  "transcoding.workers.parkedBadge": "保留ジョブ: {{count}}",
  "transcoding.workers.parkedJobs": "保留ジョブ",
  "transcoding.workers.parkedTitle": "{{name}} の保留ジョブ",
  "transcoding.workers.parkedHelp":
    "ワーカーは同じ失敗を繰り返したため、これらのジョブを保留にしました。ジョブを解放すると、再び処理できるようになります。",
  "transcoding.workers.parkedEmpty": "このワーカーに保留ジョブはありません。",
  "transcoding.workers.parkedJob": "ジョブ",
  "transcoding.workers.parkedJobGone": "存在しなくなったジョブ",
  "transcoding.workers.parkedRun": "実行",
  "transcoding.workers.parkedReason": "理由",
  "transcoding.workers.parkedStrikes": "連続失敗回数",
  "transcoding.workers.parkedAt": "保留日時",
  "transcoding.workers.parkedRelease": "解放",
  "transcoding.workers.parkedReleaseTitle": "このジョブを解放しますか？",
  "transcoding.workers.parkedReleaseHelp":
    "このジョブは {{name}} の保留数に数えられなくなり、ワーカーは再び処理できます。",
  "transcoding.workers.parkedReason.panicLoop":
    "ワーカーがこのジョブで繰り返しパニックしました。",
  "transcoding.workers.parkedReason.crashLoop":
    "ワーカーがこのジョブで繰り返しクラッシュしました。",
  "transcoding.workers.parkedReason.unknown":
    "この Scryer が認識しない理由です。",
  "transcoding.workers.capabilities": "機能",
  "transcoding.capabilities.title": "{{name}} の機能",
  "transcoding.capabilities.help":
    "このワーカーの ffmpeg とハードウェアが前回のチェックインで報告した内容です。",
  "transcoding.capabilities.none": "このワーカーはまだ機能を報告していません。",
  "transcoding.capabilities.unavailable":
    "ワーカーは次の ffmpeg 一覧を読み取れませんでした: {{listings}}",
  "transcoding.capabilities.build": "ffmpeg ビルド",
  "transcoding.capabilities.licence": "ライセンス",
  "transcoding.capabilities.compiler": "コンパイラー",
  "transcoding.capabilities.libraries": "ライブラリ",
  "transcoding.capabilities.libraryBuiltLinked":
    "ビルド時 {{built}}、実行時 {{linked}}",
  "transcoding.capabilities.configuration": "configure フラグ ({{count}})",
  "transcoding.capabilities.videoEncoders": "ビデオエンコーダー",
  "transcoding.capabilities.videoEncodersEmpty":
    "この ffmpeg には Scryer が使うビデオエンコーダーがありません。",
  "transcoding.capabilities.hardware": "ハードウェア",
  "transcoding.capabilities.software": "ソフトウェア",
  "transcoding.capabilities.bitDepths": "ビット深度",
  "transcoding.capabilities.pixelFormats": "ピクセルフォーマット",
  "transcoding.capabilities.profiles": "プロファイル",
  "transcoding.capabilities.hardwareDevices": "デバイスの種類",
  "transcoding.capabilities.gpus": "GPU",
  "transcoding.capabilities.gpusEmpty": "GPU が見つかりません。",
  "transcoding.capabilities.driver": "ドライバー",
  "transcoding.capabilities.families": "ファミリー",
  "transcoding.capabilities.encodersPassed": "合格したエンコーダー",
  "transcoding.capabilities.decodersPassed": "合格したデコーダー",
  "transcoding.capabilities.probes": "ハードウェアテスト",
  "transcoding.capabilities.probesEmpty":
    "ハードウェアテストは実行されていません。",
  "transcoding.capabilities.probePassed": "合格",
  "transcoding.capabilities.probeFailed": "失敗",
  "transcoding.capabilities.probeKind.ENCODE": "エンコード",
  "transcoding.capabilities.probeKind.DECODE": "デコード",
  "transcoding.capabilities.probeFailure.DEVICE_MISSING":
    "デバイスが見つかりません",
  "transcoding.capabilities.probeFailure.SPAWN_FAILED":
    "ffmpeg を起動できませんでした",
  "transcoding.capabilities.probeFailure.EXITED_NON_ZERO":
    "ffmpeg がエラーで終了しました",
  "transcoding.capabilities.probeFailure.TIMEOUT": "タイムアウト",
  "transcoding.capabilities.probeFailure.NO_OUTPUT":
    "ffmpeg が何も出力しませんでした",
  "transcoding.capabilities.probeFailure.UNKNOWN": "不明な理由",
  "transcoding.capabilities.hwaccels": "ハードウェアデコード方式",
  "transcoding.capabilities.listings": "ffmpeg の一覧",
  "transcoding.capabilities.decoders": "デコーダー ({{count}})",
  "transcoding.capabilities.encoders": "エンコーダー ({{count}})",
  "transcoding.capabilities.demuxers": "デマルチプレクサー ({{count}})",
  "transcoding.capabilities.muxers": "マルチプレクサー ({{count}})",
  "transcoding.capabilities.filters": "フィルター ({{count}})",
  "transcoding.capabilities.bitstreamFilters":
    "ビットストリームフィルター ({{count}})",
  "transcoding.capabilities.inputProtocols": "入力プロトコル ({{count}})",
  "transcoding.capabilities.outputProtocols": "出力プロトコル ({{count}})",
  "transcoding.capabilities.licence.LGPL21_OR_LATER": "LGPL 2.1 以降",
  "transcoding.capabilities.licence.LGPL3_OR_LATER": "LGPL 3 以降",
  "transcoding.capabilities.licence.GPL2_OR_LATER": "GPL 2 以降",
  "transcoding.capabilities.licence.GPL3_OR_LATER": "GPL 3 以降",
  "transcoding.capabilities.licence.NONFREE": "非フリー: 再配布できません",
  "transcoding.capabilities.listing.DECODERS": "デコーダー",
  "transcoding.capabilities.listing.ENCODERS": "エンコーダー",
  "transcoding.capabilities.listing.ENCODER_HELP": "エンコーダーの詳細",
  "transcoding.capabilities.listing.HWACCELS": "ハードウェアデコード方式",
  "transcoding.capabilities.listing.DEMUXERS": "デマルチプレクサー",
  "transcoding.capabilities.listing.MUXERS": "マルチプレクサー",
  "transcoding.capabilities.listing.FILTERS": "フィルター",
  "transcoding.capabilities.listing.BITSTREAM_FILTERS":
    "ビットストリームフィルター",
  "transcoding.capabilities.listing.PROTOCOLS": "プロトコル",
  "transcoding.capabilities.listing.BUILD_CONF": "ビルド構成",
  "transcoding.capabilities.listing.UNKNOWN": "不明な一覧",
  "transcoding.capabilities.vendor.virtio": "仮想 GPU",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS":
    "このプロキシは SSH トランスコードホストへの接続に使われています。",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS":
    "このプロキシは有効な SSH トランスコードホストへの接続に使われています。",
  "error.proxyUsedByTranscodeSshHostsNamed":
    "SSH トランスコードホスト {{name}} はこのプロキシ経由で接続されています。先に別のプロキシを選ぶか、ホストを削除してください。",
  "error.proxyUsedByEnabledTranscodeSshHostsNamed":
    "有効な SSH トランスコードホスト {{name}} はこのプロキシ経由で接続されています。先にホストを無効にするか、別のプロキシを選んでください。",
  "transcoding.refusal.mappingTooMany":
    "ワーカーまたは SSH ホストのストレージマッピングは最大 {{max}} 件です。",
  "transcoding.refusal.mappingPathRequired":
    "マッピング {{row}}、{{side}}: パスを入力してください。",
  "transcoding.refusal.mappingPathTooLong":
    "マッピング {{row}}、{{side}}: パスが {{max}} 文字を超えています。",
  "transcoding.refusal.mappingPathNotAbsolute":
    "マッピング {{row}}、{{side}}: ドライブまたは共有のルートから始まる完全なパスを入力してください。",
  "transcoding.refusal.mappingPathInvalid":
    "マッピング {{row}}、{{side}}: このパスはマッピングできません。",
  "transcoding.refusal.mappingDuplicate":
    "マッピング {{row}} は、別のマッピングがすでに対応付けている Scryer のパスを対応付けています。",
  "transcoding.refusal.sshHostNameTaken":
    "この名前の SSH ホストはすでに存在します。",
  "transcoding.refusal.sshHostNotFound": "この SSH ホストはもう存在しません。",
  "transcoding.refusal.sshHostLimitReached":
    "追加できる SSH ホストは最大 {{max}} 件です。",
  "transcoding.refusal.sshHostProxyRequired":
    "このホストへの接続に使う SSH トンネルプロキシを選んでください。",
  "transcoding.refusal.sshHostProxyNotFound":
    "そのプロキシはもう存在しません。",
  "transcoding.refusal.sshHostProxyNotSshTunnel":
    "SSH ホストには SSH トンネルプロキシ経由で接続します。プロキシを選んでください。",
  "transcoding.refusal.sshHostProxyDisabled":
    "このホストを有効にする前に、プロキシを有効にしてください。",
  "transcoding.refusal.sshHostFfmpegPathInvalid":
    "{{max}} 文字以内の完全なパスを入力するか、ワーカーに付属の ffmpeg を使う場合は空のままにしてください。",
  "transcoding.refusal.sshHostScratchDirRequired":
    "エンコード出力用のホスト上のフォルダーを入力してください。",
  "transcoding.refusal.sshHostScratchDirInvalid":
    "作業フォルダーはホスト上の完全なパスで、{{max}} 文字以内にしてください。",
  "transcoding.refusal.startedWorkerLinkDown":
    "Scryer のワーカー接続が動いていないため、起動したワーカーは接続できません。",
  "transcoding.refusal.startedWorkerRevoked":
    "このワーカーは取り消されているため、起動しません。",
  "transcoding.refusal.startedWorkerKeyMismatch":
    "ワーカーが、Scryer が保存しているものとは別の鍵を提示しました。",
  "transcoding.refusal.startedWorkerProtocolMismatch":
    "ワーカーは、この Scryer が対応していない接続バージョンを使っています。対応する scryer-transcode-worker をインストールしてください。",
  "transcoding.refusal.startedWorkerHandshakeFailed":
    "ワーカーとの接続のハンドシェイクに失敗しました。",
  "transcoding.refusal.startedWorkerLinkTimeout":
    "ワーカーが接続で時間内に応答しませんでした。",
  "transcoding.refusal.startedWorkerNotFound":
    "Scryer はこのワーカーを実行していません。",
  "transcoding.refusal.sshWorkerStreamsMissing":
    "ホストは入力と出力をつながずにワーカーを起動しました。",
  "transcoding.refusal.sshWorkerNotFound":
    "ホストはそのパスにワーカーを見つけられませんでした。",
  "transcoding.refusal.sshWorkerNotExecutable":
    "そのパスのワーカーはホストで実行できません。見つからないか実行可能ではないか、別のアーキテクチャ向けにビルドされています。",
  "transcoding.refusal.sshWorkerUsage":
    "ワーカーは Scryer のコマンドラインを受け付けませんでした。SSH 経由で動かすには古すぎる可能性があります。",
  "transcoding.refusal.sshWorkerStateUnusable":
    "ワーカーは作業フォルダー内の状態フォルダーを使えませんでした。",
  "transcoding.refusal.sshWorkerScratchUnusable":
    "ワーカーは作業フォルダーを使えませんでした。",
  "transcoding.refusal.sshWorkerScratchLocked":
    "別のワーカーが作業フォルダーを使っています。",
  "transcoding.refusal.sshWorkerNotEnrolled":
    "ワーカーは Scryer に登録されていません。",
  "transcoding.refusal.sshWorkerRefused": "Scryer がワーカーを拒否しました。",
  "transcoding.refusal.sshWorkerCoreNotTrusted":
    "応答した Scryer は、ワーカーの登録先の Scryer ではありません。",
  "transcoding.refusal.sshWorkerStreamNotClean":
    "ワーカーの起動前にホスト上の何かがテキストを出力しました。通常はシェルの起動ファイルです。端末がないときは何も出力しないようにしてください。",
  "transcoding.refusal.sshWorkerFailed": "ワーカーは失敗して終了しました。",
  "transcoding.refusal.sshHostWorkerPathRequired":
    "ホスト上の scryer-transcode-worker の完全なパスを入力してください。",
  "transcoding.refusal.sshHostWorkerPathInvalid":
    "ワーカーのパスはホスト上の完全なパスで、{{max}} 文字以内にしてください。",
  "transcoding.refusal.sshHostProxyUnusable":
    "このホストのプロキシに、Scryer が接続に必要な設定がありません。プロキシを確認してください。",
  "transcoding.refusal.sshHostKeyMismatch":
    "ホストの SSH 鍵が、プロキシに固定された鍵と一致しません。",
  "transcoding.refusal.sshHostConnectFailed":
    "Scryer はホストに接続できませんでした。",
  "transcoding.refusal.sshHostAuthFailed":
    "ホストはプロキシのユーザーと鍵を受け付けませんでした。",
  "transcoding.refusal.sshHostExecRefused":
    "ホストがコマンドの実行を拒否しました。",
  "transcoding.refusal.sshHostChannelClosed":
    "コマンドが終わる前にホストが閉じました。",
  "transcoding.refusal.sshHostConnectionLost": "ホストとの接続が切れました。",
  "transcoding.refusal.sshHostScratchDirUnsafe":
    "作業フォルダーに % や制御文字を含めることはできません。",
  "transcoding.mappings.open": "ストレージマッピング",
  "transcoding.mappings.title": "{{name}} のストレージマッピング",
  "transcoding.mappings.help":
    "このマシンに Scryer のメディアストレージがマウントされている場合、Scryer から見た各フォルダーを、このマシンから見た同じフォルダーに対応付けます。エンコードは接続経由で受け取る代わりに、そこからファイルを読み込みます。",
  "transcoding.mappings.checkHelp":
    "マッピングしたファイルを使う前に、マシンは Scryer と同じファイルであることを確認します。異なる場合や読み込めない場合は、ファイルが接続経由で送られます。",
  "transcoding.mappings.empty":
    "ストレージマッピングはありません。ファイルは接続経由で送られます。",
  "transcoding.mappings.add": "マッピングを追加",
  "transcoding.mappings.removeRow": "マッピング {{row}} を削除",
  "transcoding.mappings.scryerPath": "Scryer でのパス",
  "transcoding.mappings.hostPath": "このマシンでのパス",
  "transcoding.mappings.path": "パス",
  "transcoding.workerSchedule.title": "{{name}} のスケジュール",
  "transcoding.workerSchedule.help":
    "このワーカーがエンコードを実行できる時間です。トランスコードを一時停止すると、これまでどおりすべてのワーカーが止まります。ディスクの読み取りはいつでも実行されます。",
  "transcoding.workerSchedule.followInstance":
    "インスタンスのスケジュールに従う",
  "transcoding.workerSchedule.ownWindows": "独自の時間帯",
  "transcoding.workerSchedule.always": "常に許可",
  "transcoding.workerSchedule.noWindows":
    "時間帯がまだありません。1 つ以上追加してください。",
  "transcoding.workerSchedule.outside": "現在はスケジュール外です",
  "transcoding.workerSchedule.outsideUntil":
    "{{time}} まではスケジュール外です",
  "transcoding.threads.open": "CPU スレッド",
  "transcoding.threads.openCount": "CPU スレッド: {{count}}",
  "transcoding.threads.title": "{{name}} の CPU スレッド",
  "transcoding.threads.help":
    "このマシンがエンコードのデコード、フィルター、ソフトウェアエンコードに割り当てる CPU スレッド数です。SVT-AV1 は並列度をスレッド数ではなくレベルで設定するため、SVT-AV1 では目安の数になります。",
  "transcoding.threads.olderWorker":
    "この設定を読めない古いワーカーは、この設定なしでエンコードします。",
  "transcoding.threads.automatic":
    "自動: エンコードの各部分がこのマシンに合わせて選びます",
  "transcoding.threads.count": "スレッド数を指定",
  "transcoding.threads.countLabel": "スレッド",
  "transcoding.refusal.threadsOutOfBounds":
    "スレッド数は 1 から {{max}} の範囲で入力してください。",
  "transcoding.refusal.threadsCountMismatch":
    "自動を選ぶか、スレッド数を整数で入力してください。",
  "transcoding.sshHosts.title": "SSH ホスト",
  "transcoding.sshHosts.help":
    "Scryer が SSH トンネルプロキシ経由で接続し、ffmpeg を実行するマシンです。各ホストはワーカーと同じく一度に 1 件のエンコードを実行します。",
  "transcoding.sshHosts.add": "SSH ホストを追加",
  "transcoding.sshHosts.edit": "SSH ホストを編集",
  "transcoding.sshHosts.confirmDiscardTitle":
    "この SSH ホストの変更を破棄しますか？",
  "transcoding.sshHosts.confirmDiscardDescription":
    "この SSH ホストの保存されていない変更は失われます。",
  "transcoding.sshHosts.empty": "SSH ホストは追加されていません。",
  "transcoding.sshHosts.noProxies":
    "SSH ホストには SSH トンネルプロキシ経由で接続しますが、まだ設定されていません。",
  "transcoding.sshHosts.openProxies": "プロキシを設定",
  "transcoding.sshHosts.enabledFor": "{{name}} を有効化",
  "transcoding.sshHosts.proxyRemoved": "プロキシは削除済み",
  "transcoding.sshHosts.proxyMissingHelp":
    "このホストが使っていたプロキシはもう存在しません。ホストを編集して別のプロキシを選んでください。",
  "transcoding.sshHosts.proxyOffHelp":
    "このホストのプロキシが無効なため、ホストは使われません。",
  "transcoding.sshHosts.dialogHelp":
    "Scryer はプロキシ自身のユーザー、鍵、固定されたホスト鍵で接続します。",
  "transcoding.sshHosts.proxy": "SSH トンネルプロキシ",
  "transcoding.sshHosts.proxyPlaceholder": "プロキシを選択",
  "transcoding.sshHosts.proxyOffOption": "{{name}}（無効）",
  "transcoding.sshHosts.proxyHelp": "SSH トンネルプロキシだけが表示されます。",
  "transcoding.sshHosts.ffmpegPath": "ffmpeg のパス",
  "transcoding.sshHosts.ffmpegPathHelp":
    "ワーカーに付属の ffmpeg を使う場合は空のままにします。それ以外の ffmpeg は完全なパスが必要で、サポート対象外であり、ディスクやメニューを処理できません。",
  "transcoding.sshHosts.workerPath": "ワーカーのパス",
  "transcoding.sshHosts.workerPathHelp":
    "ホスト上の実行ファイル scryer-transcode-worker の完全なパス。例: /opt/scryer-transcode/scryer-transcode-worker。リリースのアーカイブの残りも、ffmpeg フォルダーを含めて同じ場所に置いてください。",
  "transcoding.sshHosts.scratchDir": "作業フォルダー",
  "transcoding.sshHosts.scratchDirHelp":
    "エンコードが出力を書き込むホスト上のフォルダー。",
  "transcoding.sshHosts.workerNotStarted": "まだ起動していません",
  "transcoding.sshHosts.workerStartingAgainAt": "{{time}} に再び起動します。",
  "transcoding.sshHosts.resetWorkerKey": "ワーカーの鍵をリセット",
  "transcoding.sshHosts.resetWorkerKeyTitle":
    "{{name}} のワーカーの鍵をリセットしますか？",
  "transcoding.sshHosts.resetWorkerKeyHelp":
    "Scryer はこのホストのワーカーが提示した鍵を破棄し、次回の起動時に提示される鍵を保存します。ワーカーの状態フォルダーが失われたときや、ホストを再構築したときに行ってください。接続は切断され、実行中のジョブはキューに戻ります。",
  "transcoding.sshHosts.resetWorkerKeyDone": "ワーカーの鍵をリセットしました。",
  "transcoding.sshHosts.removeTitle": "{{name}} を削除しますか？",
  "transcoding.sshHosts.removeHelp":
    "ホストとそのストレージマッピングがこの一覧から外れます。ホスト上では何も変更されません。",
  "titleArtwork.rowLabel": "アートワーク",
  "titleArtwork.poster": "ポスター",
  "titleArtwork.background": "背景",
  "titleArtwork.automatic": "自動",
  "titleArtwork.chosenByYou": "手動で選択",
  "titleArtwork.change": "変更",
  "titleArtwork.changeArtwork": "アートワークを変更",
  "titleArtwork.dialogTitle": "アートワークを選択",
  "titleArtwork.useAutomatic": "自動に戻す",
  "titleArtwork.usePoster": "このポスターを使用",
  "titleArtwork.useBackground": "この背景を使用",
  "titleArtwork.noText": "テキストなし",
  "titleArtwork.unavailable": "利用不可",
  "titleArtwork.noLongerListed": "一覧に表示されなくなりました",
  "titleArtwork.resolution": "{{width}}×{{height}}",
  "titleArtwork.empty": "利用できるアートワークはありません",
  "titleArtwork.loadFailed": "アートワークを読み込めませんでした。",
  "titleArtwork.saveFailed": "アートワークを変更できませんでした。",
  "titleArtwork.languageFilter": "言語で絞り込む",
  "titleArtwork.optionLabel": "{{source}} のアートワーク、{{language}}",
  "titleArtwork.optionLabelWithSize":
    "{{source}} のアートワーク、{{language}}、{{width}}×{{height}}",
  "titleArtwork.refusal.notFound":
    "このアートワークはこのタイトルに保存されていません。一覧を再読み込みしたので、もう一度選択してください。",
  "titleArtwork.refusal.unavailable":
    "画像ホストはこのアートワークを提供しなくなりました。別のものを選択してください。",
  "titleArtwork.refusal.fetchFailed":
    "現在このアートワークを取得できません。何も変更されていません。しばらくしてからもう一度お試しください。",
  "wanted.tabSubtitles": "字幕",
  "subtitleMissing.noItems":
    "監視中のファイルで、必要な字幕が欠けているものはありません。",
  "subtitleMissing.loadFailed": "字幕のないファイルを読み込めませんでした。",
  "subtitleMissing.totalCount": "字幕のないファイル: {{count}}",
  "subtitleMissing.searchSelected": "選択項目を検索 ({{count}})",
  "subtitleMissing.searchAll": "すべて検索",
  "subtitleMissing.searchAllHint":
    "このリストの先頭 1000 ファイルをバックグラウンドで検索します。",
  "subtitleMissing.selectPage": "このページのファイルをすべて選択",
  "subtitleMissing.selectFile": "{{name}} を選択",
  "subtitleMissing.columnFile": "ファイル",
  "subtitleMissing.columnMissing": "不足している言語",
  "subtitleMissing.stateSearchDue": "検索予定",
  "subtitleMissing.stateNothingFound":
    "まだ見つかっていません。次回の検索: {{time}}",
  "subtitleMissing.selectionInvalid":
    "このリストから 1～1000 個のファイルを選択してください。",
  "subtitleMissing.alreadyRunning": "字幕検索のバッチがすでに実行中です。",
  "subtitle.titleProfileHeading": "字幕プロファイル",
  "subtitle.titleProfileHelp": "このタイトルで検索する字幕の言語です。",
  "subtitle.titleProfileFromLibrary": "ライブラリのプロファイル",
  "subtitle.titleProfileFromLibraryNamed":
    "ライブラリのプロファイル ({{name}})",
  "subtitle.titleProfileSaveFailed": "字幕プロファイルを変更できませんでした。",
  "error.reason.SUBTITLES_MISSING_CURSOR_INVALID":
    "このリストは古くなっています。再読み込みしてください。",
  "settings.sub.upgradeEnabled": "完全一致でない字幕をアップグレード",
  "settings.sub.upgradeEnabledHelp":
    "Scryer が完全一致でないまま選んだ字幕について、12 時間ごとにより良い字幕を再検索し、明らかに良いものが見つかった場合にのみ置き換えます。古いファイルはごみ箱に移動します。ごみ箱が無効の場合は何も置き換えません。手動で選んだ字幕、インポートした字幕、編集した字幕には一切触れません。",
  "settings.sub.upgradeWindowDays": "アップグレードを検索する期間 (日)",
  "settings.recycleBinReasonSubtitleUpgrade": "字幕のアップグレード",
  "error.reason.SETTINGS_SUBTITLE_UPGRADE_WINDOW_OUT_OF_RANGE":
    "字幕のアップグレード期間は 1〜30 日の範囲で指定してください。",
  "subtitle.tools.upload": "字幕をアップロード",
  "subtitle.tools.uploadHint":
    "字幕は Scryer の字幕名で動画の横に保存されます。既存の字幕が置き換えられることはありません。",
  "subtitle.tools.file": "字幕ファイル",
  "subtitle.tools.language": "言語コード",
  "subtitle.tools.uploaded": "字幕をアップロードしました。",
  "subtitle.tools.open": "字幕ツール",
  "subtitle.tools.view": "表示",
  "subtitle.tools.shift": "シフト",
  "subtitle.tools.resync": "再同期",
  "subtitle.tools.offsetMs": "オフセット（ミリ秒）",
  "subtitle.tools.previewOnly":
    "プレビューのみです。ディスク上のファイルは変更されません。",
  "subtitle.tools.runPreview": "プレビュー",
  "subtitle.tools.truncated": "字幕の冒頭のみ表示しています。",
  "subtitle.tools.shiftedCues": "移動したキュー: {{count}}",
  "subtitle.tools.audioTrack": "音声トラック",
  "subtitle.tools.defaultAudio": "既定の音声トラック",
  "subtitle.tools.reference": "参照字幕",
  "subtitle.tools.noReference": "なし",
  "subtitle.tools.embeddedTrack": "埋め込みトラック {{number}}",
  "subtitle.tools.aligned": "{{offset}} ms のオフセットで同期しました。",
  "subtitle.tools.skip.alreadyInSync": "字幕はすでに同期しています。",
  "subtitle.tools.skip.offsetTooLarge":
    "検出したオフセットが許容最大値を超えています。",
  "subtitle.tools.skip.audioUnreadable": "音声トラックを読み取れませんでした。",
  "subtitle.tools.skip.formatUnsupported":
    "同期エンジンはこの字幕形式を読み取れません。",
  "subtitle.tools.skip.pluginMissing":
    "字幕同期プラグインがインストールされていないか、古すぎます。",
  "subtitle.tools.skip.noMatch": "信頼できる同期位置が見つかりませんでした。",
  "error.reason.SUBTITLES_SUBTITLE_NOT_FOUND": "字幕が見つかりません。",
  "error.reason.SUBTITLES_UPLOAD_EMPTY": "アップロードされたファイルが空です。",
  "error.reason.SUBTITLES_UPLOAD_UNREADABLE":
    "アップロードされたファイルを読み取れませんでした。",
  "error.reason.SUBTITLES_UPLOAD_TOO_LARGE": "字幕が 8 MiB を超えています。",
  "error.reason.SUBTITLES_UPLOAD_FORMAT_UNSUPPORTED":
    "SRT、ASS、SSA、WebVTT のいずれかの字幕をアップロードしてください。",
  "error.reason.SUBTITLES_UPLOAD_DESTINATION_TAKEN":
    "このファイルには、この言語とフラグの字幕がすでにあります。",
  "error.reason.SUBTITLES_TIMING_FORMAT_UNSUPPORTED":
    "シフトできるのは SRT、WebVTT、ASS、SSA の字幕のみです。",
  "error.reason.SUBTITLES_SHIFT_OUT_OF_RANGE":
    "シフトはどちらの方向にも最大 10 時間までです。",
  "error.reason.SUBTITLES_RESYNC_REFERENCE_INVALID":
    "その参照はこの字幕には使用できません。",
  "error.reason.SUBTITLES_RESYNC_AUDIO_TRACK_INVALID":
    "言語が設定された音声トラックを選択してください。",
  "settings.sub.cleanDownloaded":
    "ダウンロードおよびアップロードした字幕をクリーンアップする",
  "settings.sub.cleanDownloadedHelp":
    "ダウンロードまたはアップロードした SRT 字幕を、保存する前にその言語用のインストール済みクリーンアッププラグインのルールで処理します。既にディスク上にある字幕は変更されません。",
  "subtitle.generated": "生成",
  "subtitle.generate.title": "画像字幕から字幕を作成",
  "subtitle.generate.hint":
    "PGS または VobSub 字幕を読み取り、認識したテキストを動画の横に保存します。既存のファイルが置き換えられることはありません。",
  "subtitle.generate.none": "このファイルには画像字幕がありません。",
  "subtitle.generate.source": "画像字幕",
  "subtitle.generate.start": "開始",
  "subtitle.generate.started": "字幕の作成を開始しました。",
  "subtitle.generate.noPlugin": "プラグインなし",
  "subtitle.generate.kindEmbedded": "トラック",
  "subtitle.generate.kindSup": "SUP ファイル",
  "subtitle.generate.kindIdxSub": "IDX/SUB ファイル",
  "error.reason.SUBTITLES_GENERATE_SOURCE_INVALID":
    "その画像字幕はこのファイルでは利用できません。",
  "error.reason.SUBTITLES_GENERATE_TRACK_UNSUPPORTED":
    "この画像字幕トラックは読み取れない形式で保存されています。",
  "error.reason.SUBTITLES_GENERATE_INPUT_UNREADABLE":
    "画像字幕を読み取れませんでした。",
  "error.reason.SUBTITLES_GENERATE_INPUT_EMPTY":
    "画像字幕に認識するテキストがありません。",
  "error.reason.SUBTITLES_GENERATE_INPUT_TOO_LARGE":
    "画像字幕が大きすぎて処理できません。",
  "error.reason.SUBTITLES_GENERATE_READ_LIMIT":
    "このトラックを読み取るには、許可されているよりも多くの動画を読む必要があります。",
  "error.reason.SUBTITLES_GENERATE_GENERATOR_UNAVAILABLE":
    "この画像字幕からこの言語の字幕を作成できるプラグインがインストールされていません。",
  "error.reason.SUBTITLES_GENERATE_ALREADY_RUNNING":
    "このファイルの字幕は既に作成中です。",
  "error.reason.SUBTITLES_GENERATE_DESTINATION_TAKEN":
    "このファイルには、この言語とフラグの字幕がすでにあります。",
  "error.reason.SUBTITLES_GENERATE_NOT_RECORDED":
    "生成した字幕を記録できませんでした。",
  "error.reason.SUBTITLES_GENERATE_LANGUAGE_REQUIRED":
    "字幕の言語を選択してください。",
  "error.reason.SUBTITLES_GENERATE_RESOURCE_UNAVAILABLE":
    "プラグインの認識データをダウンロードできませんでした。",
  "error.reason.PLUGIN_DESCRIPTOR_RESOURCES_INVALID":
    "プラグイン記述子に無効なリソースが宣言されています。",
  "error.reason.SUBTITLES_SYNC_PLUGIN_UNAVAILABLE":
    "字幕を再同期するには、字幕同期プラグインをインストールしてください。",
  "error.reason.SUBTITLES_RESYNC_EMBEDDED_READ_LIMIT":
    "埋め込みトラックが、再同期で読み取る動画の範囲を超えています。代わりに音声トラックか外部字幕を選択してください。",
  "error.reason.SUBTITLES_UPLOAD_NOT_RECORDED":
    "字幕を保存できませんでした。もう一度お試しください。",
  "subtitle.tools.apply": "適用",
  "subtitle.tools.applyConfirm":
    "現在の字幕ファイルはごみ箱に移動し、このバージョンが同じ名前で置き換わります。",
  "subtitle.tools.applied":
    "字幕を変更しました。古いファイルはごみ箱にあります。",
  "settings.recycleBinReasonSubtitleAdjusted": "字幕のシフトまたは再同期",
  "error.reason.SUBTITLES_APPLY_BUSY":
    "別の字幕タスクがこのファイルを処理中です。しばらくしてからもう一度お試しください。",
  "error.reason.SUBTITLES_APPLY_RECYCLE_BIN_UNAVAILABLE":
    "ごみ箱がオフか、ファイルを受け入れられないため、古い字幕を保持できません。何も変更されていません。",
  "error.reason.SUBTITLES_APPLY_FILE_CHANGED":
    "変更の適用中に字幕ファイルが変わりました。何も置き換えていません。もう一度プレビューしてください。",
  "error.reason.SUBTITLES_APPLY_UNCHANGED": "字幕はまったく変わりません。",
  "error.reason.SUBTITLES_APPLY_RESYNC_NOT_ALIGNED":
    "同期エンジンが新しいタイミングを見つけられなかったため、適用するものがありません。",
  "error.reason.SUBTITLES_APPLY_PREVIEW_CHANGED":
    "結果がプレビューと一致しなくなりました。適用する前にもう一度プレビューしてください。",
  "settings.groups.title": "グループ",
  "settings.groups.description":
    "グループは、メンバー自身のアカウントの権限に加えて権限を与えます。グループはアクセスを追加するだけです。",
  "settings.groups.create": "グループを作成",
  "settings.groups.edit": "グループを編集",
  "settings.groups.delete": "グループを削除",
  "settings.groups.empty": "グループはまだありません。",
  "settings.groups.descriptionLabel": "説明",
  "settings.groups.allLibraries":
    "すべてのライブラリ（新しいライブラリを含む）",
  "settings.groups.members": "メンバー",
  "settings.groups.membersTitle": "{{name}} のメンバー",
  "settings.groups.noMembers": "メンバーはいません。",
  "settings.groups.membersMore":
    "{{total}} 人中 {{shown}} 人のメンバーを表示しています。",
  "settings.groups.groupsMore":
    "{{total}} 件中 {{shown}} 件のグループを表示しています。",
  "settings.groups.addMembers": "メンバーを追加",
  "settings.groups.removeMember": "グループから削除",
  "settings.groups.ssoBadge": "シングルサインオン",
  "settings.groups.ssoManaged":
    "シングルサインオンで設定されています。サインインプロバイダーで変更してください。",
  "settings.groups.userGroups": "グループ",
  "settings.groups.summaryApp": "アプリ: {{permissions}}",
  "settings.groups.summaryAllLibraries": "すべてのライブラリ: {{permissions}}",
  "settings.groups.summaryLibraries":
    "選択したライブラリ ({{count}}) に権限を追加します",
  "settings.groups.summaryNone": "権限なし",
  "settings.groups.deleteConfirm":
    "{{name}} を削除しますか？メンバー（{{count}} 人）はこのグループが与える権限を失います。各自のアカウントの権限はそのまま残ります。",
  "settings.groups.created": "グループ {{name}} を作成しました。",
  "settings.groups.updated": "グループ {{name}} を保存しました。",
  "settings.groups.deleted": "グループ {{name}} を削除しました。",
  "settings.groups.membersUpdated": "{{name}} のメンバーを更新しました。",
  "settings.groups.userGroupsUpdated": "{{name}} のグループを更新しました。",
  "settings.groups.sourcesTitle": "アクセスの付与元",
  "settings.groups.sourceOwn": "自身のアカウント",
  "settings.groups.sourcesEmpty": "権限はありません。",
  "error.reason.GROUP_NAME_TAKEN": "同じ名前のグループがすでにあります。",
  "error.reason.GROUP_NAME_INVALID":
    "グループ名は 100 文字以内にしてください。",
  "error.reason.GROUP_DESCRIPTION_INVALID":
    "説明は 500 文字以内にしてください。",
  "error.reason.GROUP_LAST_ADMINISTRATOR":
    "この変更を行うと、サインインできてすべてのアプリ権限を持つ管理者がいなくなります。何も変更されていません。",
  "error.reason.GROUP_OWN_ACCESS_REQUIRED":
    "この変更を行うと、ユーザーまたは権限を管理するあなた自身の権限がなくなります。何も変更されていません。",
  "error.reason.GROUP_MEMBERSHIP_OWNED_BY_SSO":
    "このメンバーシップはシングルサインオンで管理されています。サインインプロバイダーで変更してください。",
  "error.reason.GROUP_TOO_MANY_ITEMS":
    "1 回の変更に含まれるユーザーまたはグループが多すぎます。小さく分けて変更してください。",
  "error.reason.GROUP_NOT_FOUND": "このグループはもう存在しません。",
  "error.reason.GROUP_MEMBER_NOT_FOUND":
    "いずれかのユーザーがもう存在しません。",
  "error.reason.GROUP_LIBRARY_NOT_FOUND":
    "いずれかのライブラリがもう存在しません。",
  "sso.title": "シングルサインオン",
  "sso.description": "OpenID Connect プロバイダーでのサインインを許可します。",
  "sso.enabled": "サインインページにシングルサインオンを表示する",
  "sso.displayName": "プロバイダー名",
  "sso.issuer": "発行者 URL",
  "sso.clientId": "クライアント ID",
  "sso.clientSecret": "クライアントシークレット",
  "sso.clientSecretKept": "保存済み。空欄のままにすると現在の値を維持します。",
  "sso.requiredGroup": "必須のプロバイダーグループ",
  "sso.requiredGroupHint":
    "空欄の場合、プロバイダーの誰でもサインインできます。",
  "sso.callbackUrl": "プロバイダー用のリダイレクト URL",
  "sso.callbackUrlMissing":
    "先に 設定 → セキュリティとアクセス で公開 URL を設定してください。",
  "sso.addNewUsers": "初回サインイン時にアカウントを作成する",
  "sso.startingGroups": "新しいアカウントのグループ",
  "sso.requireSecondFactor": "Scryer の 2 要素認証も必須にする",
  "sso.caCertificate": "プロバイダーの CA 証明書(PEM、任意)",
  "sso.backChannelNote":
    "プロバイダーのバックチャネルログアウト URL を /auth/oidc/backchannel-logout に設定すると、そこでのサインアウトで Scryer のセッションも終了します。API キーには影響しません。",
  "sso.test": "テスト",
  "sso.testPassed":
    "プロバイダーのディスカバリードキュメントと鍵を読み込みました。",
  "sso.testFailed": "プロバイダーを確認できませんでした。",
  "sso.saved": "シングルサインオンを保存しました。",
  "sso.delete": "プロバイダーを削除",
  "sso.deleteConfirm":
    "シングルサインオンのプロバイダーを削除しますか?これだけでサインインしているユーザーは、別のサインイン方法が必要になります。",
  "error.reason.OIDC_STEP_UP_NOT_ALLOWED":
    "代わりに認証アプリまたはパスキーで確認してください。",
  "error.reason.OIDC_SIGN_IN_OTHER_BROWSER":
    "サインインを始めたブラウザーで完了してください。",
  "error.reason.WEAVER_LINK_NOT_AVAILABLE":
    "この Weaver は接続に対応していません。",
  "error.reason.WEAVER_LINK_UNREACHABLE": "Weaver にアクセスできませんでした。",
  "error.reason.WEAVER_LINK_CLIENT_NOT_WEAVER":
    "この方法で接続できるのは Weaver のダウンロードクライアントだけです。",
  "error.reason.WEAVER_LINK_CLIENT_ADDRESS_INVALID":
    "ダウンロードクライアントのアドレスが無効です。",
  "error.reason.WEAVER_LINK_BROWSER_ADDRESS_INVALID":
    "ブラウザー用の Weaver のアドレスが無効です。",
  "error.reason.WEAVER_LINK_PUBLIC_ADDRESS_REQUIRED":
    "接続するには Scryer を公開 URL で開くか、設定で公開 URL を修正してください。",
  "error.reason.WEAVER_LINK_FLOW_EXPIRED":
    "接続の期限が切れたか、別のブラウザーで開始されました。",
  "error.reason.WEAVER_LINK_BUSY": "応答待ちの接続が多すぎます。",
  "error.reason.WEAVER_LINK_DENIED": "Weaver でアクセスが拒否されました。",
  "error.reason.WEAVER_LINK_AUTHORIZATION_REFUSED":
    "Weaver が接続要求を受け付けませんでした。",
  "error.reason.WEAVER_LINK_PERMISSION_LOST":
    "ダウンロードクライアントを変更する権限がなくなりました。",
  "error.reason.WEAVER_LINK_REGISTRATION_REFUSED":
    "Weaver が Scryer の登録を受け付けませんでした。",
  "error.reason.WEAVER_LINK_ANSWER_INVALID":
    "Weaver から Scryer が使用できない応答が返されました。",
  "error.reason.WEAVER_LINK_ENDED": "Weaver がこの接続を終了しました。",
  "error.reason.WEAVER_LINK_CLIENT_REJECTED":
    "Weaver が Scryer を認識しなくなりました。",
  "error.reason.WEAVER_LINK_ADDRESS_CHANGED":
    "アドレスが、接続したものとは別の Weaver を指しています。",
  "error.reason.WEAVER_LINK_ACCESS_INSUFFICIENT":
    "Weaver は接続済みアプリにこの操作を許可していません。",
  "error.reason.WEAVER_LINK_FAILED": "Scryer は接続を完了できませんでした。",
  "sso.issuerChangeTitle": "発行者を変更しますか?",
  "sso.issuerChangeConfirm":
    "新しい発行者は別のユーザーの集まりです。シングルサインオンのリンクと、プロバイダーが付与したグループのメンバーシップはすべて削除されます。",
  "sso.linkedAccountCount": "シングルサインオンを失うユーザー: {{count}}",
  "sso.mappings": "グループの対応付け",
  "sso.mappingsHint":
    "各プロバイダーグループは Scryer のグループを付与します。新しい対応付けは各ユーザーの次回サインインから適用されます。対応付けを削除すると、その対応付けが付与したアクセスだけが外れます。手動で付与したアクセスは変わりません。",
  "sso.mappingProviderGroup": "プロバイダーグループ",
  "sso.mappingGroup": "Scryer グループ",
  "sso.signInWith": "{{name}} でサインイン",
  "sso.signInFailed":
    "シングルサインオンが完了しませんでした。もう一度お試しください。",
  "sso.claimTitle": "アカウントを接続",
  "sso.claimDescription":
    "{{name}} でサインインして、既存の Scryer アカウントに接続します。このリンクは 1 回だけ使えます。",
  "sso.confirmWith": "{{name}} で確認",
  "sso.linkWith": "{{name}} を連携",
  "sso.linkFailed": "連携を開始できませんでした。",
  "sso.linked": "シングルサインオンのアカウントを連携しました。",
  "sso.claimLinkCreate": "シングルサインオン用リンクを作成",
  "sso.claimLinkFailed": "リンクを作成できませんでした。",
  "sso.claimLinkCopied": "リンクをコピーしました。",
  "sso.claimLinkHint":
    "この 1 回限りのリンクを本人に送ってください。次回のシングルサインオンがこのアカウントに接続されます。",
  "error.reason.OIDC_PROVIDER_NOT_CONFIGURED":
    "シングルサインオンは設定されていません。",
  "error.reason.OIDC_PUBLIC_URL_REQUIRED":
    "シングルサインオンには公開 URL が必要です。設定 → セキュリティとアクセス で設定してください。",
  "error.reason.OIDC_DISPLAY_NAME_INVALID":
    "プロバイダー名は 100 文字以内で入力してください。",
  "error.reason.OIDC_CLIENT_SECRET_REQUIRED":
    "クライアントシークレットを入力してください。",
  "error.reason.OIDC_REQUIRED_GROUP_INVALID": "必須グループの名前が無効です。",
  "error.reason.OIDC_GROUP_MAPPING_INVALID":
    "このグループの対応付けは無効です。",
  "error.reason.OIDC_SIGN_IN_EXPIRED":
    "サインインに時間がかかりすぎたか、別のブラウザーで開始されました。もう一度お試しください。",
  "error.reason.OIDC_SIGN_IN_BUSY":
    "進行中のサインインが多すぎます。しばらくしてからもう一度お試しください。",
  "error.reason.OIDC_RETURN_PATH_INVALID": "戻り先のページが無効です。",
  "error.reason.OIDC_ACCOUNT_NOT_LINKED":
    "このサインインに連携された Scryer アカウントはありません。管理者にリンクを依頼してください。",
  "error.reason.OIDC_ACCOUNT_DISABLED":
    "この Scryer アカウントはサインインできません。",
  "error.reason.OIDC_REQUIRED_GROUP_MISSING":
    "プロバイダーのアカウントが、Scryer へのサインインを許可されたグループに入っていません。",
  "error.reason.OIDC_GROUPS_CLAIM_TOO_MANY":
    "プロバイダーのアカウントが所属するグループが多すぎて、Scryer が読み取れません。",
  "error.reason.OIDC_CLAIM_LINK_INVALID":
    "このリンクは期限切れか、すでに使用されています。新しいリンクを依頼してください。",
  "error.reason.OIDC_IDENTITY_ALREADY_LINKED":
    "このプロバイダーアカウントはすでに別の Scryer アカウントに連携されています。",
  "error.reason.OIDC_USER_ALREADY_LINKED":
    "この Scryer アカウントはすでにプロバイダーアカウントに連携されています。",
  "error.reason.OIDC_STEP_UP_SUBJECT_MISMATCH":
    "この Scryer アカウントに連携されたプロバイダーアカウントで確認してください。",
  "error.reason.OIDC_AUTH_TIME_REQUIRED":
    "プロバイダーがサインイン時刻を示さなかったため、確認できません。",
  "error.reason.OIDC_CODE_INVALID":
    "このサインインは期限切れです。もう一度サインインしてください。",
  "error.reason.OIDC_NOT_LINKED_FOR_STEP_UP":
    "確認に使う前に、プロフィールでプロバイダーアカウントを連携してください。",
  "settings.sub.ocrTitle": "画像字幕の OCR",
  "settings.sub.ocrEnabled": "画像字幕からテキスト字幕を作成する",
  "settings.sub.ocrEnabledHelp":
    "ファイルに必要な言語の PGS または VobSub 字幕がある場合、プロバイダーを検索する代わりに、インストール済みの OCR プラグインがそれを読み取り、テキストを動画の横に保存します。新規およびアップグレードされたファイルはすぐに読み取られ、既にライブラリにあるファイルは夜間の実行を待ちます。",
  "settings.sub.ocrLanguages": "読み取れる言語: {{languages}}",
  "settings.sub.ocrLanguagesAny":
    "インストール済みのプラグインは、モデルがあるすべての言語を読み取ります。",
  "settings.sub.ocrBacklogTime": "夜間の開始時刻",
  "settings.sub.ocrBacklogHours": "実行時間（時間）",
  "settings.sub.ocrBacklogHelp":
    "既にライブラリにあるファイルは、開始時刻から実行時間が終わるまで 1 つずつ読み取られます。残りは次の夜を待ちます。",
  "settings.sub.ocrModelNote":
    "ある言語の最初のファイルでその言語のモデルがダウンロードされるため、数分かかることがあります。",
  "settings.sub.ocrPluginRequiredTitle": "OCR プラグインが必要です",
  "settings.sub.ocrPluginRequiredDescription":
    "画像字幕からテキスト字幕を作成するには、{{plugin}} をインストールしてください。",
  "settings.sub.ocrPluginUnavailable":
    "OCR プラグインはプラグインカタログにありません。",
  "settings.sub.ocrPluginDisabled":
    "OCR プラグインはインストールされていますが無効です。画像字幕からテキスト字幕を作成するには、「プラグイン」で有効にしてください。",
  "settings.sub.ocrPluginBlocked":
    "OCR プラグインをインストールできません: {{reason}}",
  "settings.sub.cleanupPluginRequiredTitle":
    "クリーンアッププラグインが必要です",
  "settings.sub.cleanupPluginRequiredDescription":
    "ダウンロードおよびアップロードした字幕をクリーンアップするには、{{plugin}} をインストールしてください。",
  "settings.sub.cleanupPluginUnavailable":
    "クリーンアッププラグインはプラグインカタログにありません。",
  "settings.sub.cleanupPluginDisabled":
    "クリーンアッププラグインはインストールされていますが無効です。ダウンロードおよびアップロードした字幕をクリーンアップするには、「プラグイン」で有効にしてください。",
  "settings.sub.cleanupPluginBlocked":
    "クリーンアッププラグインをインストールできません: {{reason}}",
  "subtitle.tools.cleanup": "OCR の誤りを修正",
  "subtitle.tools.cleanupHelp":
    "この字幕をその言語用のインストール済みクリーンアッププラグインのルールで処理し、結果をプレビューします。「適用」で保持されます。",
  "subtitle.tools.cleanupChanges": "変更された行: {{count}}",
  "subtitleMissing.ocrImmediate": "OCR 待ち",
  "subtitleMissing.ocrBacklog": "夜間 OCR",
  "subtitleMissing.ocrFailed": "OCR 失敗",
  "subtitleMissing.ocrFilter": "OCR の状態",
  "subtitleMissing.ocrAll": "すべての OCR 状態",
  "subtitleMissing.ocrNone": "OCR なし",
  "jobs.builtin.SubtitleOcrBacklog.name": "画像字幕の OCR",
  "jobs.builtin.SubtitleOcrBacklog.description":
    "OCR を待っているファイルの画像字幕トラックから、実行時間が終わるまで 1 つずつテキスト字幕を作成します。",
  "jobs.builtinText.Daily_at_the_OCR_start_time_for_the_OCR_run_length":
    "毎日、OCR の開始時刻から OCR の実行時間のあいだ",
  "activity.jobs.services.subtitleOcrSchedule": "画像字幕の OCR",
  "activity.jobs.subtitleOcrOutcome.windowEnded":
    "実行時間が終わったため停止しました。残りは次の実行を待ちます",
  "activity.jobs.subtitleOcrOutcome.filesFailed":
    "一部のファイルが失敗しました。それらについては代わりにプロバイダーを検索します",
  "error.reason.SUBTITLES_GENERATE_DISABLED":
    "画像字幕の OCR は字幕設定でオフになっています。",
  "error.reason.SUBTITLES_GENERATE_NO_TEXT":
    "この画像字幕からテキストを認識できませんでした。",
  "error.reason.SUBTITLES_GENERATE_OUTPUT_TOO_LARGE":
    "認識した字幕が許可されたサイズを超えています。",
  "error.reason.SUBTITLES_GENERATE_TIMED_OUT":
    "この画像字幕の読み取りに時間がかかりすぎたため、停止しました。",
  "error.reason.SUBTITLES_GENERATE_FAILED":
    "OCR プラグインはこの画像字幕から字幕を作成できませんでした。",
  "error.reason.SUBTITLES_CLEANUP_LANGUAGE_UNSUPPORTED":
    "この字幕の言語のルールを持つクリーンアッププラグインがインストールされていません。",
  "error.reason.SUBTITLES_CLEANUP_FORMAT_UNSUPPORTED":
    "クリーンアップできるのは SRT 字幕のみです。",
  "error.reason.SUBTITLES_CLEANUP_FAILED":
    "クリーンアッププラグインはこの字幕をクリーンアップできませんでした。",
  "error.reason.SETTINGS_SUBTITLE_OCR_BACKLOG_TIME_INVALID":
    "OCR の開始時刻は HH:MM 形式の時刻にしてください。",
  "error.reason.SETTINGS_SUBTITLE_OCR_BACKLOG_HOURS_OUT_OF_RANGE":
    "OCR の実行時間は 1〜24 時間にしてください。",
  "pairing.title": "ほかのデバイス",
  "pairing.addDevice": "デバイスを追加",
  "pairing.instructions":
    "コードをスキャンするか、このアドレスを開いて下のコードを入力してください。",
  "pairing.newCodeIn": "新しいコードまで {{time}}",
  "pairing.paused":
    "間違ったコードが多すぎたため、ペアリングを一時停止しました。新しいコードは {{time}} 後に表示されます。",
  "pairing.networkOff": "Scryer はこのデバイスからの接続のみ受け付けています。",
  "pairing.noDevices": "ペアリングされたほかのデバイスはありません。",
  "pairing.deviceLabel": "{{platform}} の {{browser}}",
  "pairing.unknownDevice": "不明なデバイス",
  "pairing.added": "{{date}} に追加",
  "pairing.qrLabel": "ペアリング用 QR コード",
  "pairing.failed": "問題が発生しました。",
  "pairing.enterTitle": "このデバイスをペアリング",
  "pairing.enterDescription":
    "Scryer を実行しているデバイスの「設定」→「セキュリティ」に表示されているコードを入力してください。",
  "pairing.codeLabel": "ペアリングコード",
  "pairing.pair": "ペアリング",
  "pairing.pairing": "ペアリング中…",
  "error.reason.DEVICE_PAIRING_NOT_OFFERED":
    "ペアリングコードが表示されていません。",
  "error.reason.DEVICE_PAIRING_CODE_WRONG": "画面のコードと一致しません。",
  "error.reason.DEVICE_PAIRING_PAUSED": "間違ったコードが多すぎます。",
  "error.reason.DEVICE_PAIRING_DEVICE_LIMIT":
    "ペアリングされたデバイスが多すぎます。",
  "error.reason.DEVICE_PAIRING_REMOVED": "このデバイスは削除されました。",
  "error.reason.DEVICE_PAIRING_OWN_SCREEN_ONLY":
    "デバイスの追加と削除は、Scryer を実行しているデバイスでのみ行えます。",
  "error.reason.DEVICE_PAIRING_SESSION_FIXED":
    "ペアリングされたデバイスは別のセッションを開始できません。",
  "tvSetup.keyOk": "OK",
  "tvSetup.keyBack": "戻る",
  "tvSetup.hintChoose": "選択",
  "tvSetup.hintMove": "移動",
  "tvSetup.hintBack": "前のステップ",
  "tvSetup.hintToggle": "オン／オフ",
  "tvSetup.hintItsFolders": "そのフォルダー",
  "tvSetup.hintOpenFolder": "フォルダーを開く",
  "tvSetup.progressCollect": "ライブラリ",
  "tvSetup.progressStorage": "ストレージ",
  "tvSetup.progressQuality": "画質",
  "tvSetup.progressDownloader": "ダウンローダー",
  "tvSetup.progressIndexer": "インデクサー",
  "tvSetup.welcomeTitle": "Scryer をセットアップ",
  "tvSetup.fromPhoneShort": "スマートフォンから",
  "tvSetup.skip": "今はスキップ",
  "tvSetup.recommended": "おすすめ",
  "tvSetup.phoneWaiting": "スマートフォンまたはパソコンを待っています",
  "tvSetup.phoneTitle": "スマートフォンまたはパソコンで仕上げる",
  "tvSetup.phoneStep1": "このテレビと同じネットワークに接続",
  "tvSetup.phoneStep2": "コードをスキャン",
  "tvSetup.phoneStep2Note":
    "または、ブラウザーでアドレスを開いてコードを入力します。",
  "tvSetup.phoneStep3": "そちらで続ける",
  "tvSetup.phoneStep3Note":
    "スマートフォンはサインインしたままになります。設定からいつでも削除できます。",
  "tvSetup.phoneHere": "やはりここでセットアップ",
  "tvSetup.pairOrOpen": "または、このアドレスを開いてコードを入力",
  "tvSetup.pairNetworkOff":
    "今のところ Scryer はこのテレビにだけ応答します。家庭内ネットワークにも応答するようにすると、スマートフォンやパソコンから参加できます。",
  "tvSetup.pairAllow": "他の機器を許可",
  "tvSetup.pairAllowNote":
    "Scryer が再起動します。数秒かかります。機器が入るには、引き続きこの画面のコードが必要です。",
  "tvSetup.collectTitle": "何を集めますか？",
  "tvSetup.storageTitle": "ライブラリをどこに置きますか？",
  "tvSetup.storageOwn": "Scryer 専用フォルダー",
  "tvSetup.storageInternal": "内部ストレージ",
  "tvSetup.storageRoom": "{{total}} 中 {{available}} 空き",
  "tvSetup.storageRoomUnknown": "空き容量は不明",
  "tvSetup.storageSmall": "ライブラリには小さすぎます",
  "tvSetup.storageNone": "ストレージが見つかりません。",
  "tvSetup.storagePlanTitle": "{{name}} に新しいライブラリ",
  "tvSetup.storageFits": "1080p で入る映画：約 {{count}} 本",
  "tvSetup.storageShared":
    "このテレビのメディアサーバーが、新しいファイルをすぐに読み取れます。",
  "tvSetup.storageOwnPrivate": "他のアプリはこのフォルダーを読み取れません。",
  "tvSetup.storageUse": "このドライブを使う",
  "tvSetup.chooseFolders": "フォルダーを選ぶ",
  "tvSetup.foldersTitle": "フォルダーを選ぶ",
  "tvSetup.foldersBody":
    "すでにあるライブラリ向けです。Scryer は今あるものを読み取り、新しいものをその横に整理します。",
  "tvSetup.foldersChoose": "フォルダーを選択",
  "tvSetup.foldersChoosing": "選択中",
  "tvSetup.foldersChosen": "選択済み",
  "tvSetup.foldersLeft": "続けるには、それぞれにフォルダーを選んでください。",
  "tvSetup.foldersFor": "{{name}} のフォルダー",
  "tvSetup.foldersUp": "1 つ上のフォルダー",
  "tvSetup.foldersUse": "{{name}} を使う",
  "tvSetup.foldersNew": "新しいフォルダー：{{name}}",
  "tvSetup.foldersTooMany": "最初の {{count}} 個のフォルダーを表示しています。",
  "tvSetup.foldersAllChosen": "すべてのフォルダーが選ばれています。",
  "tvSetup.qualityTitle": "どのくらいの画質にしますか？",
  "tvSetup.qualityBody":
    "Scryer が目指す画質です。この水準までで見つかる最良のリリースを取得し、より良いものが出たら入れ替えます。",
  "tvSetup.qualityFilmSize": "映画 1 本あたり約",
  "tvSetup.qualityFits": "入る映画の本数（約）",
  "tvSetup.qualityCounted":
    "{{name}} の空き {{available}} をもとに計算しています。映画、シリーズ、アニメは、あとで設定から別々に変えられます。",
  "tvSetup.qualityLater":
    "映画、シリーズ、アニメは、あとで設定から別々に変えられます。",
  "tvSetup.scryerDoes": "探して整理",
  "tvSetup.weaverDoes": "ダウンロード",
  "tvSetup.weaverLooking": "このテレビで Weaver を探しています…",
  "tvSetup.weaverHere": "Weaver はこのテレビにあります",
  "tvSetup.weaverHereBody":
    "Scryer が Weaver にアクセスを求めます。Weaver の画面で一度許可するだけで、入力は何もいりません。",
  "tvSetup.weaverConnect": "Weaver を接続",
  "tvSetup.weaverConnected": "Weaver は接続済みです",
  "tvSetup.weaverMay": "Scryer にできること",
  "tvSetup.weaverRuns": "Weaver の動作場所",
  "tvSetup.weaverOnThisTv": "このテレビ",
  "tvSetup.otherDownloader": "別のダウンローダーを使う",
  "tvSetup.otherDownloaderNote":
    "ネットワーク上の SABnzbd、NZBGet、qBittorrent など",
  "tvSetup.downloaderTitle": "Scryer のために何がダウンロードしますか？",
  "tvSetup.weaverNotInstalled": "Weaver はまだこのテレビにありません。",
  "tvSetup.weaverNotStarted":
    "Weaver はこのテレビにありますが、動いていません。",
  "tvSetup.weaverNotAnswering": "Weaver が応答しません。",
  "tvSetup.weaverNotRecognised":
    "このテレビの Weaver は、この Scryer からのリクエストを受け付けません。",
  "tvSetup.weaverNoAddress": "Weaver が動作場所を伝えてきませんでした。",
  "tvSetup.lookAgain": "もう一度確認",
  "tvSetup.lookAgainNote": "Weaver をインストールして起動しました",
  "tvSetup.skipDownloaderNote":
    "Scryer は検索できますが、まだ何もダウンロードされません",
  "tvSetup.weaverWhat": "Usenet とトレント。このテレビで",
  "tvSetup.indexerTitle": "キーボードが必要なステップが 1 つあります",
  "tvSetup.indexerBody":
    "インデクサーは Scryer が検索する場所です。追加にはアドレスと長いキーが必要なので、スマートフォンかパソコンから行ってください。",
  "tvSetup.indexerWaiting": "インデクサーを待っています",
  "tvSetup.indexerSaved": "インデクサーが保存されました",
  "tvSetup.indexerPaired": "スマートフォンまたはパソコンがペアリングされました",
  "tvSetup.indexerPairedNote": "そちらの設定からインデクサーを追加してください",
  "tvSetup.readyTitle": "Scryer の準備ができました",
  "tvSetup.readyCollecting": "集めるもの",
  "tvSetup.readyWeaverHere": "Weaver（このテレビ）",
  "tvSetup.readyAdded": "追加済み",
  "tvSetup.readyDownloaderNone": "まだありません。何もダウンロードされません",
  "tvSetup.readyIndexerNone": "まだありません。何も見つかりません",
  "tvSetup.readyOpen": "Scryer を開く",
  "tvSetup.readyAddIndexer": "インデクサーを追加",
  "tvApp.rail": "メインメニュー",
  "tvApp.newest": "ライブラリの最新",
  "tvApp.recentlyAdded": "最近追加",
  "tvApp.seeAll": "すべて表示",
  "tvApp.downloading": "ダウンロード中",
  "tvApp.watchIn": "{{server}} で見る",
  "tvApp.searchBetter": "より良いリリースを探す",
  "tvApp.searchTitle": "検索する",
  "tvApp.searchEpisodes": "未取得のエピソードを検索",
  "tvApp.searchStarted": "{{title}} を検索しています",
  "tvApp.searchSeasonStarted":
    "{{title}} のシーズン {{number}} を検索しています",
  "tvApp.searchFailed": "検索を開始できませんでした",
  "tvApp.saveFailed": "保存できませんでした",
  "tvApp.loadFailed": "読み込めませんでした",
  "tvApp.emptyHome": "ライブラリは空です",
  "tvApp.emptyLibrary": "まだ何もありません",
  "tvApp.titleGone": "このタイトルはライブラリにありません",
  "tvApp.titlesCount": "タイトル: {{count}}",
  "tvApp.onDisk": "ディスク上: {{size}}",
  "tvApp.noFile": "ファイルはまだありません",
  "tvApp.noFileWatching": "Scryer がリリースを待っています。",
  "tvApp.noFileNotWatching":
    "このタイトルはモニタリングされていないため、Scryer は探していません。",
  "tvApp.factHdr": "HDR",
  "tvApp.specials": "スペシャル",
  "tvApp.episodesHave": "エピソード: {{have}} / {{expected}}",
  "tvApp.activityEmpty": "ダウンロード中のものはありません",
  "tvApp.timeLeft": "残り {{time}}",
  "tvApp.searchPrompt":
    "ライブラリのタイトル、または追加する新しいタイトルを検索",
  "tvApp.searchNew": "まだライブラリにありません",
  "tvApp.addOptions": "オプション",
  "tvApp.addTo": "{{library}}に追加",
  "tvApp.alreadyInLibrary": "{{name}}はすでにライブラリにあります",
  "tvApp.addFailed": "追加できませんでした",
  "tvApp.tomorrow": "明日",
  "tvApp.calendarEmpty": "今後2週間の予定はありません",
  "tvApp.storageEmpty": "ライブラリフォルダーはまだありません。",
  "tvApp.seasonEmpty": "このシーズンにはまだエピソードがありません",
  "tvApp.searchNewFailed": "新しいタイトルを検索できませんでした",
  "tvApp.emptyHomeSearchNote": "映画や番組を検索して追加できます。",
  "label.scrollDownIn": "{{label}}: 下にスクロール",
  "title.metadataInactive": "メタデータ無効",
  "title.table.ratingScryer": "Scryer 評価",
  "label.notApplicable": "該当なし",
  "rulePacks.changesAdded": "追加 ({{count}})",
  "rulePacks.changesChanged": "変更 ({{count}})",
  "rulePacks.changesRemoved": "削除 ({{count}})",
  "rulePacks.reviewChanges":
    "適用する前に {{name}} の変更内容を確認してください。",
  "rulePacks.removeConfirm":
    "{{name}} と追跡中のルールを削除しますか？カスタムコピーは残ります。",
  "manualImport.archivePluginRequired":
    "ダウンロードにアーカイブファイルが含まれているため、このインポートはブロックされています。アーカイブ展開プラグインをインストール、更新、または有効にしてから、もう一度インポートしてください。",
  "pending.status.waiting": "待機中",
  "pending.status.standby": "予備",
  "pending.status.processing": "処理中",
  "pending.status.superseded": "置き換え済み",
  "pending.status.expired": "期限切れ",
  "pending.status.dismissed": "却下済み",
  "pending.phase.closed": "終了",
  "pending.phase.scheduled": "予定済み",
  "label.scrollRight": "右にスクロール",
  "label.scrollLeft": "左にスクロール",
  "transcoding.tab.optical": "光ディスク",
  "activity.optical": "光ディスク",
  "optical.settings.title": "光ディスク",
  "optical.settings.help":
    "トランスコードワーカーのドライブにある Blu-ray や DVD から映画とエピソードをインポートします。",
  "optical.settings.needsPermission":
    "光ディスクの設定を変更できるのは、システム設定を管理する管理者だけです。",
  "optical.settings.enabled": "光ディスクからインポート",
  "optical.settings.enabledHelp":
    "オフの間はドライブが表示されず、ディスクも読み取れません。",
  "optical.settings.ejectAfterRead": "読み取り後に取り出す",
  "optical.settings.ejectAfterReadHelp":
    "ディスクを正常に読み取ったらトレイを開きます。",
  "optical.workerDrives": "光学ドライブ",
  "optical.driveNumber": "ドライブ {{number}}",
  "optical.inspecting": "検査中…",
  "optical.noDrives": "接続されている光学ドライブはありません。",
  "optical.noDrivesHelp":
    "光ディスクからのインポートをオンにし、ドライブのあるワーカーが接続すると、ここにドライブが表示されます。",
  "optical.driveState.EMPTY": "ディスクなし",
  "optical.driveState.LOADING": "ディスクを読み込み中",
  "optical.driveState.READY": "ディスク準備完了",
  "optical.driveState.READING": "読み取り中",
  "optical.driveState.PERMISSION_DENIED": "ドライブにアクセスできません",
  "optical.driveState.UNAVAILABLE": "応答なし",
  "optical.driveState.FAULTED": "ドライブの故障",
  "optical.driveState.UNKNOWN": "不明",
  "optical.discFormat.UNKNOWN": "その他の形式",
  "optical.refusal.disabled": "光ディスクからのインポートはオフです。",
  "optical.refusal.driveNotFound": "そのドライブはもう接続されていません。",
  "optical.refusal.driveBusy": "ドライブは別のディスクを読み取り中です。",
  "optical.refusal.drivePermissionDenied":
    "ワーカーが光学ドライブにアクセスできません。",
  "optical.refusal.discChanged":
    "ドライブ内のディスクが変わりました。もう一度検査してください。",
  "optical.refusal.discRemoved": "ドライブは空です。",
  "optical.refusal.anotherDisc":
    "ドライブに別のディスクが入っています。このインポートが読み取っていたディスクを戻してください。",
  "optical.refusal.discUnreadable": "ディスクを読み取れません。",
  "optical.refusal.discCopyProtected":
    "コピー保護のため、ドライブがこのディスクの情報ファイルの読み取りを拒否しました。",
  "optical.refusal.discFormatUnsupported":
    "このディスク形式には対応していません。",
  "optical.refusal.navigationTooLarge":
    "ディスクのナビゲーションファイルが大きすぎて読み取れません。",
  "optical.refusal.readerUnavailable":
    "この読み取りに使うリーダーがワーカーで準備できていないか、このディスクを読み取れません。",
  "optical.refusal.readerKeysMissing":
    "FreeMKV にはこのディスクのキーがありません。登録済みの MakeMKV で読み取るか、Blu-ray の場合はこのディスクのキーを含むキーファイルを追加してください。",
  "optical.refusal.readerRegistrationRequired":
    "このディスクを読み取るには、MakeMKV に登録キーが必要です。",
  "optical.refusal.readerCannotOpen":
    "読み取りツールがディスクを開けませんでした。",
  "optical.refusal.readerFailed": "読み取りツールがエラーで停止しました。",
  "optical.refusal.workerScratchInsufficient":
    "ワーカーにディスクを読み取るための空き容量が足りません。",
  "optical.refusal.scratchInsufficient":
    "Scryer にディスクを受け取るための空き容量が足りません。",
  "optical.refusal.workerDisconnected": "ワーカーの接続が切れました。",
  "optical.refusal.workerBusy":
    "ワーカーが別のジョブを処理中のため、拒否されました。もう一度お試しください。",
  "optical.refusal.readIncomplete":
    "ディスク全体を読み取る前に読み取りが終了しました。",
  "optical.refusal.uploadFailed":
    "ワーカーから Scryer へのコピーに失敗しました。もう一度お試しください。",
  "optical.refusal.readerStalled":
    "ディスクの読み取りが進まなくなりました。必要に応じてディスクを拭いてから、もう一度お試しください。",
  "optical.refusal.workerFailed":
    "ドライブのワーカーで内部エラーが発生しました。もう一度お試しください。",
  "optical.refusal.workerRefused":
    "ドライブのワーカーが自身の問題のため拒否しました。ワーカーを確認してから、もう一度お試しください。",
  "optical.refusal.uploadVerificationFailed":
    "ワーカーから受け取ったコピーが検証に失敗しました。",
  "optical.refusal.selectionStale":
    "ディスクのタイトルが変わりました。選択をもう一度確認してください。",
  "optical.refusal.selectionTooLarge": "選択したタイトルが多すぎます。",
  "optical.refusal.copyExpired": "このディスクのコピーは期限切れです。",
  "optical.refusal.previewUnavailable":
    "接続中のワーカーに、プレビューを作成できるものがありません。Scryer の ffmpeg を使うワーカーを接続してください。",
  "optical.refusal.previewLimit":
    "実行中のプレビューが多すぎます。しばらくしてからもう一度お試しください。",
  "optical.refusal.settingInvalid":
    "パスが長すぎるか、制御文字が含まれています。",
  "optical.discFormat.BLU_RAY": "Blu-ray",
  "optical.discFormat.UHD": "UHD Blu-ray",
  "optical.discFormat.DVD": "DVD",
  "optical.refusal.navigationTimedOut":
    "ワーカーがディスクのナビゲーションファイルを時間内に読み終えませんでした。",
  "optical.refusal.importNotFound": "このディスクのインポートは存在しません。",
  "optical.refusal.importNotReady":
    "ディスクがまだ検査されていないか、読み取りがすでに始まっています。",
  "optical.refusal.importEnded":
    "このディスクのインポートはすでに終了しています。",
  "optical.refusal.cursorInvalid":
    "リストが変わりました。もう一度読み込んでください。",
  "optical.refusal.ejectFailed": "ドライブのトレイを開けませんでした。",
  "optical.refusal.workerDisabled":
    "このワーカーではディスクの読み取りがオフになっています。",
  "optical.refusal.workerFfmpegUnsupported":
    "このワーカーは、Scryer の十分に新しい ffmpeg ビルドを使っていないため、ディスクの読み取り、メニューの表示、プレビューの作成ができません。ワーカーとその ffmpeg を更新し、別の ffmpeg を設定しないでください。",
  "optical.refusal.workerPaused":
    "このドライブのワーカーは、そのマシン上で一時停止されています。そこで再開してから、もう一度お試しください。",
  "optical.refusal.keyFileNameInvalid":
    "キーファイルには通常のファイル名を付けてください。",
  "optical.refusal.makemkvKeyInvalid":
    "これは MakeMKV の登録キーではありません。全体がコピーされているか確認してください。",
  "optical.refusal.keyFileEmpty": "キーファイルが空です。",
  "optical.refusal.keyFileTooLarge": "キーファイルは最大 256 MiB までです。",
  "optical.refusal.keyFileLimit":
    "Scryer が保持できるキーファイルは最大 16 個です。先に 1 つ削除してください。",
  "optical.refusal.keyFileNotFound":
    "そのキーファイルはもう保持されていません。",
  "optical.refusal.keyFileUploadBusy":
    "別のキーファイルをアップロード中です。完了してからもう一度お試しください。",
  "optical.refusal.menuPictureNotFound":
    "ディスクメニューにその画像はありません。",
  "optical.refusal.previewNotFound":
    "このインポートにそのプレビューはありません。",
  "optical.refusal.previewCannotBeRemade":
    "このプレビューは作り直せません。ディスクのコピーがすでに保存されていません。",
  "optical.refusal.previewTimedOut":
    "プレビューが時間内に作成されませんでした。",
  "optical.refusal.previewTicketInvalid":
    "このクリップは開けなくなりました。もう一度開いてください。",
  "optical.refusal.previewTicketExpired":
    "このクリップへのアクセスの有効期限が切れました。もう一度開いてください。",
  "optical.drive.import": "インポート",
  "optical.drive.continueImport": "インポートを続ける",
  "optical.drive.eject": "取り出し",
  "optical.ejected": "ドライブのトレイを開きました。",
  "optical.importCancelled": "ディスクのインポートをキャンセルしました。",
  "optical.imports.title": "ディスクのインポート",
  "optical.imports.empty": "ディスクのインポートはまだありません。",
  "optical.importView.title": "ディスクのインポート",
  "optical.discImport.titleHeading": "ディスクをインポート",
  "optical.discImport.chooseTitle":
    "このディスクのインポート先となるライブラリのタイトルを選んでください。",
  "optical.discImport.titlePlaceholder": "ライブラリを検索",
  "optical.menu.pending":
    "ディスクのメニューは、ディスクのコピーが終わると表示されます。",
  "optical.menu.fetchingAhead":
    "ディスクのメニューを取得して描画しています… 何分もかかることがあります。その間もタイトルを選択できます。",
  "optical.import.runInBackground": "バックグラウンドで実行",
  "optical.menu.fetchingProtected":
    "ディスクから保護されたメニューを読み取り中: {{total}} 中 {{read}}",
  "optical.menu.aheadNoRegistration":
    "メニューはコピー後に表示されます。ワーカーの MakeMKV が登録済みであれば、コピーの前に表示できます。",
  "optical.menu.aheadLibraryMissing":
    "メニューはコピー後に表示されます。ワーカーに MakeMKV のライブラリがインストールされていません。",
  "optical.menu.aheadLibraryNotLoaded":
    "メニューはコピー後に表示されます。ワーカーに MakeMKV のライブラリはありますが、システムが読み込めませんでした。",
  "optical.menu.aheadNoRoom":
    "メニューはコピー後に表示されます。ワーカーにメニューのファイルを置くための空き容量が足りません。",
  "optical.menu.aheadCopyProtected":
    "メニューはコピー後に表示されます。ディスクのコピー保護のため、ワーカーは事前にメニューを読み取れませんでした。",
  "optical.menu.aheadStalled":
    "メニューはコピー後に表示されます。ワーカーがメニューを読み取っている間に、ディスクからデータが届かなくなりました。",
  "optical.menu.language": "メニューの言語: {{language}}",
  "optical.menu.java":
    "このディスクのメニューは Java メニューで、各項目が何を再生するかは不明です。再生順、チャプターのフレーム、クリップは引き続き利用できます。",
  "optical.menu.partial":
    "このディスクのメニューをすべては表示できなかったため、足りないページや項目、画像があるかもしれません。",
  "optical.menu.nothing":
    "このディスクのメニューには、選択できるもののあるページがありません。",
  "optical.menu.cutShort":
    "このディスクのメニューの描画は、ページができる前に打ち切られました。",
  "optical.menu.damaged":
    "このディスクのメニューを表示できませんでした。必要なファイルがないか、壊れています。",
  "optical.menu.scrambled":
    "このディスクのメニューを表示できませんでした。ファイルがまだ暗号化されています。",
  "optical.menu.limit":
    "このディスクのメニューを表示できませんでした。割り当てを超えるメモリまたは時間が必要です。",
  "optical.menu.none": "このディスクにはメニューがありません。",
  "optical.menu.unreadable":
    "ディスクのメニューを読み取れませんでした。再生順、チャプターのフレーム、クリップは引き続き利用できます。",
  "optical.menu.page": "{{count}} ページ中 {{number}} ページ",
  "optical.menu.buttonLabel": "ボタン {{number}}: {{action}}",
  "optical.menu.opensPage": "メニューページ {{number}} を開く",
  "optical.menu.heading": "ディスクメニュー",
  "optical.menu.enlarge": "大きく表示",
  "optical.menu.selectsTitle": "{{title}} を選択",
  "optical.menu.selectsTitleChapter":
    "{{title}} をチャプター {{chapter}} から選択",
  "optical.menu.audioTrack": "音声トラック {{number}}",
  "optical.menu.subtitleTrack": "字幕トラック {{number}}",
  "optical.menu.angle": "アングル {{number}}",
  "optical.menu.playAll":
    "{{count}} 個のタイトルを順に再生し、何も選択しません",
  "optical.menu.playAllAs": "{{title}} としてすべてを再生し、何も選択しません",
  "optical.menu.titleNotOffered": "インポート対象ではないタイトルを再生します",
  "optical.menu.selectsNothing": "このディスクでは何も選択しません",
  "optical.menu.dependsOn.resume":
    "メニューを開いたときに再生していたタイトルの続きを再生します",
  "optical.menu.dependsOn.before":
    "再生する内容は、前に選択または再生したものによって変わります",
  "optical.menu.dependsOn.random": "ランダムに何かを再生します",
  "optical.menu.dependsOn.timer": "再生する内容はタイマーによって変わります",
  "optical.menu.dependsOn.selection":
    "再生する内容は、別のページで選択されていたボタンによって変わります",
  "optical.menu.dependsOn.position":
    "再生する内容は、タイトルをどこまで再生したかによって変わります",
  "optical.menu.dependsOn.unread":
    "再生する内容は不明です。メニューの一部を読み取れませんでした",
  "optical.menu.dependsOn.nowhere": "このディスクではどこにもつながりません",
  "optical.menu.dependsOn.limit":
    "再生する内容は不明です。コマンドが長すぎて追跡できません",
  "optical.menu.dependsOn.unknown":
    "再生する内容は、ディスクの再生中に初めて決まります",
  "activity.opticalWaiting": "インポート待ちのディスク: {{count}}",
  "optical.discKind.audioCd": "音楽 CD",
  "optical.drive.notVideo": "映像ディスクではありません",
  "optical.drive.imported": "インポート済み",
  "optical.status.starting": "タイトルを取得中",
  "optical.start.planTranscodeWith": "{{profile}} でトランスコード",
  "optical.refusal.startFailed":
    "インポートを開始できませんでした。もう一度開始してください。",
  "optical.refusal.titleNotDecrypted":
    "このタイトルの一部が暗号化されたままです。もう一度読み取ってください。",
  "optical.refusal.titleSyncLost":
    "MakeMKV がこのタイトルについて動画ではないデータを返しました。もう一度読み取ってください。",
  "optical.refusal.titleLibraryEnded":
    "このタイトルの読み取り中に MakeMKV が停止しました。もう一度読み取ってください。",
  "optical.refusal.titleLibraryMissing":
    "ワーカーに MakeMKV のライブラリがインストールされていません。",
  "optical.refusal.titleLibraryNotLoaded":
    "ワーカーに MakeMKV のライブラリはありますが、システムが読み込めませんでした。",
  "optical.refusal.titleDiscNotOpened":
    "MakeMKV はディスクを開けませんでした。",
  "optical.refusal.titleNoRegistration":
    "ワーカーの MakeMKV が登録されていません。",
  "optical.refusal.titleNotOnDisc":
    "ディスクにこのタイトルの動画がすべて含まれていません。",
  "optical.refusal.titleReadStopped":
    "このタイトルの読み取りは停止されました。",
  "optical.refusal.titleReadTimedOut":
    "このタイトルの読み取りに時間がかかりすぎました。",
  "optical.refusal.titleNoRoom":
    "ワーカーにこのタイトル用の空き容量が足りません。",
  "optical.refusal.titleNotWritten":
    "ワーカーはこのタイトルを保存できませんでした。",
  "optical.refusal.titleHelperFailed":
    "ワーカーでこのタイトルの読み取りに失敗しました。",
  "optical.cause.rangesNotRead":
    "選択したタイトルの動画をすべて読み取れませんでした。",
  "optical.preview.none": "プレビューはまだありません。",
  "optical.earlyPreview.scrambled":
    "このディスクのプレビューは読み取り中に表示されます。",
  "optical.earlyPreview.stopped": "プレビューの作成は停止されました。",
  "optical.earlyPreview.notSupported":
    "このワーカーは読み取り前にプレビューを作成できません。",
  "optical.earlyPreview.noTitles":
    "ディスクにプレビューできるタイトルがありません。",
  "optical.earlyPreview.titleLimit":
    "ディスクのタイトルが多すぎるため、すべてはプレビューできません。",
  "optical.earlyPreview.noPicture":
    "このタイトルから画像を取得できませんでした。",
  "optical.earlyPreview.clipUnreadable":
    "プレビュー用にこのタイトルの動画を読み取れませんでした。",
  "optical.earlyPreview.decryptFailed":
    "プレビュー用にディスクの動画を復号できませんでした。",
  "optical.earlyPreview.noRoom":
    "ワーカーにプレビュー用の空き容量が足りません。",
  "optical.earlyPreview.timedOut": "プレビューの作成に時間がかかりすぎました。",
  "optical.earlyPreview.uploadFailed":
    "プレビューが Scryer に届きませんでした。",
  "optical.preview.showFrames": "チャプターのフレームを表示",
  "optical.preview.show": "プレビュー",
  "optical.preview.hide": "プレビューを隠す",
  "optical.preview.titleNotCopiedYet":
    "プレビューは、このタイトルがディスクからコピーされると利用できます。",
  "optical.preview.readFailed":
    "ディスクを読み取れなかったため、プレビューの作成に使うコピーがありません。",
  "optical.preview.selectedTitlesOnly":
    "プレビューにはディスク全体のコピーが必要です。このインポートでは、選択したタイトルだけがコピーされます。",
  "optical.preview.discOnWorker":
    "プレビューには Scryer 上のディスクのコピーが必要です。このディスクは読み取ったワーカーに残ります。",
  "optical.preview.waiting": "プレビューを作成するワーカーを待っています…",
  "optical.preview.running": "プレビューを作成しています…",
  "optical.preview.failed": "プレビューを作成できませんでした。",
  "optical.preview.remake": "もう一度作成",
  "optical.preview.gone": "このプレビューは保存されていません。",
  "optical.preview.readIncomplete":
    "このプレビューを作成できませんでした。ディスクのコピーに必要なファイルがありません。",
  "optical.preview.sheet": "フレーム、シート {{number}}",
  "optical.status.inspecting": "検査中",
  "optical.status.inspectionFailed": "検査に失敗しました",
  "optical.status.inspected": "検査済み",
  "optical.status.queued": "待機中",
  "optical.status.reading": "読み取り中",
  "optical.status.heldForDisc": "ディスク待ち",
  "optical.status.waitingForWorker": "ワーカー待ち",
  "optical.status.readFailed": "読み取りに失敗しました",
  "optical.status.readPaused": "一時停止中",
  "optical.status.awaitingSelection": "タイトルを選択",
  "optical.status.importing": "インポート中",
  "optical.status.titleFailed": "タイトルの 1 つが失敗しました",
  "optical.status.completed": "完了",
  "optical.status.cancelled": "キャンセル済み",
  "optical.status.expired": "期限切れ",
  "optical.status.failed": "失敗",
  "optical.status.attentionUnknown": "このインポートには対応が必要です。",
  "optical.progress.needsYou": "対応が必要",
  "optical.progress.starting": "ワーカーでディスクの読み取りを開始しています",
  "optical.progress.workerReadOf":
    "ワーカーでディスクを読み取り中: {{total}} 中 {{read}}",
  "optical.progress.checkingOf":
    "ワーカーで読み取った内容を確認中: {{total}} 中 {{checked}}",
  "optical.progress.copyOf": "Scryer へコピー中: {{total}} 中 {{received}}",
  "optical.progress.copySoFar": "Scryer へコピー中: これまでに {{received}}",
  "optical.progress.resuming":
    "前回の読み取りを再開しています: {{total}} 中 {{received}} を受信済み",
  "optical.action.view": "表示",
  "optical.action.review": "確認",
  "optical.reader.freemkv": "FreeMKV",
  "optical.reader.makemkv": "MakeMKV",
  "optical.reader.dvdcss": "libdvdcss（内蔵、DVD 用）",
  "optical.reader.makemkvNetwork":
    "MakeMKV は実行時にネットワーク経由で提供元に接続します。Scryer はこれを無効にできません。",
  "optical.place.worker":
    "ディスクから読み取った内容は、読み取ったワーカーに残ります。そのワーカーがタイトルを作成し、タイトルだけを Scryer に送ります。",
  "optical.place.profileEncodes":
    "ディスクを読み取るワーカーが品質プロファイルでタイトルをエンコードすることも、別のワーカーがエンコードするためのタイトルを作成することもできないため、ディスクから読み取った内容を Scryer に送ります。",
  "optical.place.discFormat": "DVD のため、ディスク全体を Scryer に送ります。",
  "optical.place.titlesNotChosen":
    "読み取り前にタイトルが選択されていないため、ディスク全体を Scryer に送ります。",
  "optical.place.workerTooOld":
    "このワーカーのバージョンでは自身のコピーからタイトルを作成できないため、ディスクから読み取った内容を Scryer に送ります。",
  "optical.place.workerCannotCopy":
    "ワーカーがタイトルをコピーできないため、ディスクから読み取った内容を Scryer に送ります。",
  "optical.place.workerGetsNoJobs":
    "ディスクを読み取るワーカーに現在トランスコードジョブが割り当てられないため、ディスクから読み取った内容を Scryer に送ります。",
  "optical.place.workerLacksRoom":
    "ワーカーにタイトルを作成するための空き容量が足りないため、ディスクから読み取った内容を Scryer に送ります。",
  "optical.place.alreadyStarted":
    "以前の読み取りですでに一部が送られているため、ディスクから読み取った内容を Scryer に送ります。",
  "optical.reader.ready": "{{reader}} 準備完了",
  "optical.reader.missingExecutable": "{{reader}}: 未インストール",
  "optical.reader.missingKeys": "{{reader}}: キーファイルがありません",
  "optical.reader.missingRegistration": "{{reader}}: 登録がありません",
  "optical.import.disc": "ディスク",
  "optical.import.unlabelled": "ラベルのないディスク",
  "optical.import.noTitle": "タイトルはまだ選択されていません",
  "optical.import.copyKeptUntil": "コピーの保持期限: {{date}}",
  "optical.film.target": "インポート先",
  "optical.film.targetHidden":
    "このディスクに選択されているタイトルを表示する権限がありません。",
  "optical.film.qualityProfile": "品質プロファイル: {{profile}}",
  "optical.film.chooseTitle":
    "このディスクのどのタイトルが映画かを選択してください。そのタイトルだけがインポートされます。",
  "optical.mapping.discTitle": "ディスクのタイトル",
  "optical.mapping.episodes": "エピソード",
  "optical.mapping.overlap": "エピソードが別のタイトルにもあります",
  "optical.split.chaptersOf": "{{title}}、チャプター{{chapters}}",
  "optical.split.chapterOf": "{{title}}、チャプター{{chapters}}",
  "optical.split.open": "チャプターで分割",
  "optical.split.heading": "{{title}}をチャプターで分割",
  "optical.split.intro":
    "エピソードが始まるチャプターにチェックを入れてください。エピソードごとに1つのファイルになります。",
  "optical.split.chapterAt": "チャプター{{chapter}} · {{time}}",
  "optical.split.cutClean": "きれいに始められます",
  "optical.split.cutInside":
    "ここからエピソードを始められますが、切れ目はあまりきれいではありません。",
  "optical.split.cutNotPossible":
    "ここからエピソードは始められません。このチャプターにはディスク上に安全な切れ目がありません。",
  "optical.split.lastChapter": "使用する最後のチャプター",
  "optical.split.useWhole": "タイトル全体を使用",
  "optical.split.followMenu": "ディスクのメニューどおりに分割",
  "optical.split.unused": "使用しないチャプター: {{chapters}}",
  "optical.split.parentNotOffered":
    "チャプターで分割済みです。エピソードは下の各部分に割り当ててください。",
  "optical.split.cleared":
    "タイトルの分割が変わったか一覧からなくなったため、関連付けが解除されました: {{episodes}}",
  "optical.split.noMenu":
    "未分割: エピソードの開始位置を示すメニューがディスクにありません。",
  "optical.split.menuNotRead":
    "まだ分割していません: ディスクのメニューが読み取られていません。",
  "optical.split.noChapterButtons":
    "未分割: ディスクのメニューに、このタイトルのチャプターへ進むボタンがありません。",
  "optical.split.startsUnclear":
    "未分割: ディスクのメニューからは各エピソードの開始位置がはっきりわかりません。",
  "optical.split.separateTitles":
    "未分割: ディスクではエピソードがそれぞれ独立したタイトルになっています。",
  "optical.split.notSplittable": "このタイトルはチャプターで分割できません。",
  "optical.mapping.partOf": "{{title}} の項目 {{number}}",
  "optical.mapping.playsParts": "{{count}} 個の項目を順に再生します",
  "optical.mapping.playAllNotOffered":
    "すべて再生: ディスクの他のタイトルを順に再生するもので、インポートされません。",
  "optical.mapping.possiblePlayAll":
    "一覧のタイトルのうち 2 つを続けて再生します。このタイトルか、その 2 つのどちらかをリンクしてください。",
  "optical.mapping.menuButton": "{{title}} のメニューボタン",
  "optical.mapping.chooseEpisodes": "{{title}} のエピソード",
  "optical.mapping.chooseEpisodesPlaceholder": "エピソードを選択",
  "optical.mapping.playClip": "クリップを再生",
  "optical.makemkvKey.title": "MakeMKV 登録キー",
  "optical.makemkvKey.help":
    "任意。MakeMKV でディスクを読み取り、独自の登録を持たないすべてのワーカーに送られます。ワーカー自身の登録が優先されます。",
  "optical.makemkvKey.label": "登録キー",
  "optical.makemkvKey.note":
    "暗号化して保存されます。Scryer が再び表示することはありません。",
  "optical.makemkvKey.set": "登録キーが保存されています。",
  "optical.makemkvKey.replace": "置き換え",
  "optical.makemkvKey.savedStatus": "MakeMKV 登録キーを保存しました。",
  "optical.makemkvKey.removedStatus": "MakeMKV 登録キーを削除しました。",
  "optical.registration.worker": "MakeMKV の登録: ワーカー自身の登録",
  "optical.registration.scryer": "MakeMKV の登録: Scryer のキー",
  "optical.registration.unregistered": "MakeMKV の登録: なし",
  "optical.registration.unsupported":
    "MakeMKV の登録: ワーカー本体でのみ設定可能（Scryer からのキーは受け取りません）",
  "optical.registration.unknown": "MakeMKV の登録: 出所不明",
  "optical.registration.keyUnused":
    "MakeMKV はワーカーのホストにすでにある登録を使っています。ワーカーが持つキーは使われていません。",
  "optical.registration.enter": "キーを入力",
  "optical.keyFiles.title": "自分のキーファイル",
  "optical.keyFiles.help":
    "任意。追加したキーファイルは、ディスクを読み取るすべてのワーカーに、ワーカーが既に持つキーに加えて送られます。",
  "optical.keyFiles.never":
    "Scryer がキーをダウンロードすることはありません。送られるのはここで追加したファイルだけです。",
  "optical.keyFiles.add": "キーファイルを追加",
  "optical.keyFiles.empty":
    "キーファイルは追加されていません。ワーカーは既に持っているキーを使います。",
  "optical.keyFiles.added": "追加日: {{date}}",
  "optical.keyFiles.heldBy": "保持しているワーカー: {{count}}",
  "optical.keyFiles.unrecorded": "記録のないキーファイル",
  "optical.keyFiles.unrecordedHelp":
    "Scryer のキーフォルダーにはありますが、データベースにはありません。古いバックアップを復元した後などに起こります。ワーカーには送られません。削除するまで Scryer が保持します。",
  "optical.keyFiles.addedStatus": "キーファイルを追加しました。",
  "optical.keyFiles.removedStatus": "キーファイルを削除しました。",
  "optical.keyFiles.uploading": "キーファイルをアップロード中… {{percent}}%",
  "optical.workers.startedWithout":
    "このワーカーはディスク読み取りなしで起動されているため、ここでオンにできません。",
  "optical.workers.readDiscs": "ディスクを読み取る",
  "optical.refusal.selectionLocked":
    "選択したタイトルはすでにコピー中かライブラリにあるため、選択を変更できません。",
  "optical.refusal.selectionInvalid":
    "これらのタイトルはまとめてインポートできません。このディスクにあるタイトルをそれぞれ一度ずつ選択してください。",
  "optical.refusal.episodesRequired":
    "選択した各タイトルにエピソードを割り当てるか、そのタイトルを外してください。",
  "optical.refusal.episodeChosenTwice":
    "このタイトルには、別のタイトルにもあるエピソードが含まれています。各エピソードは1つのタイトルに割り当ててください。",
  "optical.refusal.episodeNotInTitle":
    "このタイトルのエピソードに、シリーズのエピソードではないものがあります。エピソードを選び直してください。",
  "optical.refusal.episodeSeasonsMixed":
    "このタイトルのエピソードは異なるシーズンにまたがっています。1つのタイトルには1つのシーズンのエピソードを割り当てます。",
  "optical.refusal.titlePlayAll":
    "このタイトルは、選択した他のタイトルを順に再生します。このタイトルを外してください。",
  "optical.refusal.titleDuplicate":
    "このタイトルは、選択した別のタイトルと同じ内容を再生します。どちらか一方を選んでください。",
  "optical.refusal.titleUnsupported":
    "Scryer はこのタイトルをコピーできません。ディスクリーダーがその内容を判別できませんでした。このタイトルを外してください。",
  "optical.unsupportedCause.HOLDS_ON_STILL": "一部が静止画で停止します。",
  "optical.unsupportedCause.CLIP_TRACKS_DIFFER":
    "クリップによって映像、音声、字幕のトラックが異なります。",
  "optical.unsupportedCause.CLIP_DESCRIPTION_UNUSABLE":
    "ディスクに記録されたクリップの情報の 1 つを使用できませんでした。",
  "optical.unsupportedCause.CLIP_FORMATS_DIFFER":
    "クリップによって映像または音声の形式が異なります。",
  "optical.unsupportedCause.CLIP_UNSUPPORTED":
    "クリップの 1 つが、Scryer で読み取れない形式です。",
  "optical.refusal.titleNavigationUnsupported":
    "ディスクがこのタイトルをどう再生するかを Scryer がたどれなかったため、内容は不明です。",
  "optical.refusal.titleStill": "このタイトルは静止画です。",
  "optical.refusal.titleRepeatsClip":
    "このタイトルは、メニューの背景のループのように、ディスクの同じ部分を複数回再生します。",
  "optical.refusal.titleDeleted":
    "このタイトルが配置される前に、ライブラリのタイトルが削除されました。",
  "optical.refusal.importCancelled":
    "このタイトルが配置される前に、インポートがキャンセルされました。",
  "optical.refusal.titleNotRetryable":
    "ファイルなしで終了したタイトルがないため、再試行するものはありません。",
  "optical.refusal.readNotAcceptable":
    "読み取りで完全に読めなかったファイルを待っている選択済みタイトルがないため、承認する読み取りはありません。",
  "optical.refusal.profileNotFound":
    "品質プロファイル、またはそれが使うトランスコードプロファイルがもうありません。別の品質プロファイルを選択してください。",
  "optical.workers.title": "ディスク読み取り",
  "optical.workers.help":
    "各ワーカーで Scryer がディスクを読み取るかどうかと、各ワーカーにあるリーダー。",
  "optical.workers.empty": "ディスクを読み取る接続済みワーカーはありません。",
  "optical.workers.unnamed": "名前のないワーカー",
  "optical.workers.builtIn": "内蔵",
  "optical.title.running": "コピー中",
  "optical.title.placed": "ライブラリ内",
  "optical.title.held": "保留",
  "optical.title.failed": "失敗",
  "optical.title.cancelled": "キャンセル済み",
  "optical.import.chosenTitles": "選択したタイトル",
  "optical.import.titlesPlaced":
    "{{total}} 件中 {{placed}} 件がライブラリにあります",
  "optical.import.confirm": "選択を確定",
  "optical.import.retry": "再試行",
  "optical.import.retryAll": "すべて再試行",
  "optical.import.unreadableHeld":
    "このタイトルの一部が読み取れていない可能性があります: {{files}}。この読み取りをそのまま使うか、ディスクを清掃して再度読み取ってください。",
  "optical.import.readsDisagreeHeld":
    "ディスクを 2 回読み取った結果、データが異なりました: {{files}}。最初のコピーをそのまま使うか、ディスクを清掃して再度読み取ってください。",
  "optical.import.acceptRead": "この読み取りを使う",
  "optical.import.acceptReadAll": "すべてにこの読み取りを使う",
  "optical.import.unlistedTitle": "ディスクに表示されなくなったタイトル",
  "optical.refusal.driveReadError":
    "ディスクの一部を読み取れませんでした。原因はディスク（傷、汚れ、ほこり）の場合も、ドライブ自体の場合もあります。ディスクを中心から外側へ向かってやさしく拭き、もう一度読み取ってください。再び止まる場合は、別のドライブを試してください。",
  "optical.refusal.readHashMismatch":
    "読み取った内容の一部がディスクのチェックサムと一致しませんでした。通常はもう一度読み取ると解決します。",
  "optical.refusal.readsDisagree":
    "ディスクを 2 回読み取った結果、同じファイルのデータが異なりました。",
  "optical.refusal.readerAuthRefused":
    "ドライブがリーダーにこのディスクのロック解除を許可しませんでした。もう一度読み取るか、下で別のリーダーを選択してください。",
  "optical.refusal.readerDriveUnresolved":
    "MakeMKV はこのディスクが入っているドライブを特定できなかったため、何も読み取られませんでした。もう一度読み取るか、下で別のリーダーを選んでください。",
  "optical.refusal.titleNotMapped":
    "MakeMKV はこのタイトルを単独では提供していません。",
  "optical.refusal.titleTooLarge":
    "このタイトルは確保した容量より大きくなったため、送信されませんでした。もう一度読み取ってください。",
  "optical.refusal.titlesModeUnavailable":
    "ワーカーの MakeMKV は個別のタイトルを読み取れません。代わりに Scryer がディスク全体を読み取ります。",
  "optical.refusal.titleScanRequired":
    "先に MakeMKV でディスクのタイトルを一覧にしてください。",
  "optical.refusal.titleScanTimedOut":
    "MakeMKV によるディスクのタイトル一覧の作成に時間がかかりすぎました。代わりに Scryer がディスク全体を読み取ります。",
  "optical.refusal.titleNotOffered":
    "選択したタイトルに単独で読み取れないものがあります。別のタイトルを選択してください。",
  "optical.refusal.titleNotListed":
    "MakeMKV の一覧にこのタイトルはありません。",
  "optical.refusal.titleClipNotOffered":
    "MakeMKV では、より長いタイトルの一部としてのみ提供されています。",
  "optical.refusal.titleListedMoreThanOnce":
    "MakeMKV の一覧に、このタイトルに該当しうるものが複数あります。",
  "optical.refusal.titleClipsDiffer":
    "MakeMKV 側のこのタイトルは、別の動画ファイルを再生します。",
  "optical.refusal.titleUndescribed":
    "MakeMKV から得られるこのタイトルの情報が少なすぎるため、単独では読み取れません。",
  "optical.refusal.pieceRangeInvalid":
    "これらのチャプターはこのタイトルにありません。",
  "optical.refusal.piecesOverlap":
    "選択したタイトルの2つの部分に同じチャプターが含まれています。各チャプターは1つの部分にしか入れられません。",
  "optical.refusal.pieceMultiAngle":
    "このタイトルには複数のカメラアングルがあるため、分割できません。",
  "optical.refusal.pieceCutInsideClip":
    "これらのチャプターのいずれかには、ディスク上に安全な切れ目がありません。別のチャプターからエピソードを始めてください。",
  "optical.refusal.pieceStartUnclear":
    "これらのチャプターのいずれかがディスクのどこから始まるのか、Scryerには判断できません。別のチャプターを選んでください。",
  "optical.refusal.titlePartOfClip":
    "このタイトルは動画ファイルの一部だけを再生するため、MakeMKV では単独で読み取れません。",
  "optical.refusal.titleReadError":
    "このタイトルのディスク読み取りに失敗しました。ディスクを清掃してから、もう一度読み取ってください。",
  "optical.refusal.titleHashMismatch":
    "このタイトルは、ワーカーが読み取ったとおりに届きませんでした。もう一度読み取ってください。",
  "optical.refusal.titleReadFailed":
    "MakeMKV はこのタイトルのファイルを作成できませんでした。もう一度読み取ってください。",
  "optical.refusal.titleNotRead":
    "このタイトルは読み取られていません。ディスクを入れ直して、もう一度読み取ってください。",
  "optical.refusal.workerCopyGone":
    "ワーカーにこのディスクのコピーがもうありません。ディスクを入れ直して、もう一度読み取ってください。",
  "optical.refusal.workerCopyDamaged":
    "ワーカーにあるこのディスクのコピーが破損しています。ディスクを入れ直して、もう一度読み取ってください。",
  "optical.read.stoppedTitle": "読み取りが最後まで終わる前に止まりました",
  "optical.read.stoppedUnknown":
    "Scryer が特定できない理由で読み取りが止まりました。",
  "optical.read.nothingLost":
    "失われたものはありません。ディスクと選択内容はそのままで、読み取りはもう一度始められます。",
  "optical.read.earlierKept":
    "前回の読み取りは、すべてのファイルとともに残っています。下のタイトルに引き続き使うことも、ディスクをもう一度読み取ることもできます。",
  "optical.read.triedHeading": "試したリーダー",
  "optical.read.triedFinished": "完了",
  "optical.read.triedSame": "上記の理由で停止しました",
  "optical.read.workerSaid": "ワーカーからのメッセージ",
  "optical.cause.driveCheck":
    "読み取りを始める前にドライブを確認できませんでした。",
  "optical.cause.navigation":
    "ディスクのナビゲーションファイルを読み取れませんでした。",
  "optical.cause.menuClips":
    "ワーカーは、ディスクのメニューの描画に使うファイルを取得できませんでした。",
  "optical.cause.scratchRoom":
    "ワーカーにディスクをコピーするための空き容量が足りませんでした。",
  "optical.cause.rereadRoom":
    "ワーカーに、保持しているファイルとは別にディスクをもう一度コピーする空き容量が足りませんでした。",
  "optical.cause.scratchFolder":
    "ワーカーが作業フォルダーを準備できませんでした。",
  "optical.cause.notStarted":
    "このリーダーはこのディスクに使用できないため、起動されませんでした。",
  "optical.cause.output":
    "リーダーの報告内容をワーカーが解釈できませんでした。",
  "optical.cause.message": "リーダーが独自のメッセージを出して停止しました。",
  "optical.cause.error": "リーダーがエラーを報告しました。",
  "optical.cause.exited": "リーダーがエラーで終了しました。",
  "optical.cause.killed": "ワーカーのシステムがリーダーを終了させました。",
  "optical.cause.noEnd": "リーダーが結果を報告せずに停止しました。",
  "optical.cause.noTree":
    "リーダーは終了しましたが、使用できるディスクのコピーがありません。",
  "optical.cause.imageNotUnpacked":
    "ワーカーが、リーダーの作成したディスクのコピーを展開できませんでした。",
  "optical.cause.dvdNotOpened": "libdvdcss はこのディスクを開けませんでした。",
  "optical.cause.dvdKeyNotFound":
    "libdvdcss はこのディスクの映像のキーを見つけられませんでした。",
  "optical.cause.dvdStillScrambled":
    "libdvdcss が読み取った映像の一部が、まだ暗号化されたままでした。",
  "optical.cause.dvdKeyWrong":
    "libdvdcss が見つけたキーは、このディスクの映像に合いません。",
  "optical.cause.dvdNotPlaced":
    "映像がすべてどこにあるかがディスクに示されていないため、libdvdcss は読み取れませんでした。",
  "optical.cause.dvdSectorNotRead":
    "libdvdcss はこのディスクの映像の一部を読み取れませんでした。",
  "optical.cause.dvdChecksFailed":
    "libdvdcss はディスクを読み取りましたが、映像が検査に合格しなかったため、何も送信されませんでした。",
  "optical.cause.scanTimedOut":
    "ディスクのタイトル一覧の取得に時間がかかりすぎました。",
  "optical.cause.scanTooLarge":
    "MakeMKV が出力したディスクのタイトル一覧が大きすぎるか、不完全でした。",
  "optical.cause.fileNotReported":
    "ディスクのファイルの 1 つについて、リーダーからコピー完了の報告がありませんでした。",
  "optical.cause.fileIncomplete":
    "リーダーはファイルの一部しかコピーできませんでした。",
  "optical.cause.fileMissing": "リーダーのコピーにファイルが不足しています。",
  "optical.cause.fileAmbiguous":
    "コピーされたどのファイルが必要なものか、ワーカーが判別できませんでした。",
  "optical.cause.fileLength":
    "コピーされたファイルのサイズが正しくありません。",
  "optical.cause.fileUnopened":
    "ワーカーがコピーされたファイルを開けませんでした。",
  "optical.cause.folder":
    "ワーカーがリーダーのコピー内でファイルを検索できませんでした。",
  "optical.cause.upload":
    "ワーカーから Scryer にファイルを送信できませんでした。",
  "optical.cause.fileKept":
    "ワーカーが送信済みファイルの手元のコピーを削除できませんでした。",
  "optical.cause.keptInUse":
    "ワーカーが、この読み取りの以前の試行から残していたファイルをまだ使用していました。",
  "optical.cause.damaged":
    "一部のファイルに、リーダーが読み取れなかった部分があります。",
  "optical.cause.unvouched":
    "すべてのファイルがコピーされましたが、リーダーは内容が正しいことを確認できません。",
  "optical.cause.readsDisagree":
    "ディスクを 2 回読み取った結果、一部のファイルのデータが異なりました。",
  "optical.cause.notHeld":
    "読み取り中のディスクがドライブからなくなっていました。",
  "optical.cause.titleNotSent":
    "選択したタイトルの一部がコピーされませんでした。",
  "optical.cause.titleNotMapped":
    "MakeMKV には、このタイトルに一致する単独のタイトルがありません。",
  "optical.cause.titleTooLarge":
    "タイトルが確保した容量より大きくなっています。",
  "optical.cause.titleNoFile":
    "MakeMKV はこのタイトルのファイルを出力しませんでした。",
  "optical.upload.refused": "Scryer がファイルを拒否しました。",
  "optical.upload.busy":
    "Scryer が混み合っていてファイルを受け取れませんでした。",
  "optical.upload.timedOut": "Scryer が時間内に応答しませんでした。",
  "optical.upload.connection": "Scryer への接続に失敗しました。",
  "optical.upload.sourceUnreadable":
    "ワーカーが送信中のファイルを読み取れませんでした。",
  "optical.upload.sourceDamaged":
    "ワーカーが送信用に残していたファイルが、ディスクから読み取った時点から変わっていました。",
  "optical.upload.storeFull":
    "Scryer のトランスコード用一時フォルダーがいっぱいです。",
  "optical.upload.storeFailed":
    "Scryer がトランスコード用一時フォルダーに書き込めませんでした。",
  "optical.upload.chunkMismatch":
    "ファイルの一部が送信時と異なる内容で届きました。",
  "optical.upload.incomplete": "ファイルの一部が届きませんでした。",
  "optical.upload.stopped": "ワーカーが送信を停止しました。",
  "optical.upload.workerFailed": "ワーカーで内部エラーが発生しました。",
  "optical.fact.file": "ファイル: {{file}}",
  "optical.fact.affected": "該当: {{total}} 件中 {{count}} 件",
  "optical.fact.files": "該当ファイル数: {{count}}",
  "optical.fact.read": "ディスクから読み取り済み: {{total}} 中 {{read}}",
  "optical.fact.expected": "想定: {{size}}",
  "optical.fact.found": "実際: {{size}}",
  "optical.fact.needed": "必要: {{size}}",
  "optical.fact.free": "空き: {{size}}",
  "optical.fact.code": "コード: {{code}}",
  "optical.read.gotAsFar":
    "読み取りが止まった時点で、{{total}} 中 {{received}} が Scryer に届いていました。",
  "optical.read.readerLabel": "次の読み取りに使うリーダー",
  "optical.read.readerAutomatic": "自動",
  "optical.read.readerAutomaticHelp":
    "DVD では、最初に libdvdcss を使います。次に、登録済みなら MakeMKV、その次に FreeMKV。",
  "optical.read.readerAlone": "このリーダーだけを使い、切り替えません。",
  "optical.read.again": "もう一度読み取る",
  "optical.attempt.of": "試行 {{attempt}} / {{most}}",
  "optical.attempt.filesKept":
    "完了して保持しているファイル: {{finished}} / {{total}}",
  "optical.attempt.nextAt": "次の試行: {{time}}",
  "optical.attempt.paused":
    "すべての試行が失敗しました。完了したファイルは保持されています。再試行して続きから読み取るか、インポートをキャンセルしてください。",
  "optical.attempt.lastFailure": "前回の失敗: {{reason}}",
  "optical.read.hashesUnverified":
    "今回の読み取りではディスクのチェックサムを確認できなかったため、ファイルは確認なしで読み取られました。",
  "optical.disc.removable": "ディスクを取り出せます。",
  "optical.disc.ejected": "ディスクを排出しました。取り出せます。",
  "optical.disc.ejectFailed":
    "ディスクを排出できませんでした: {{reason}} 手動で取り出せます。",
  "optical.import.cancelDescription":
    "インポートと、そのためにディスクから読み取ったものはすべて破棄されます。すでにライブラリに配置されたタイトルはそのまま残ります。",
  "optical.import.keepImport": "インポートを続ける",
  "optical.refusal.readUnvouched":
    "読み取りツールは問題を報告せずに終了しましたが、このタイトル全体を読み取れたことを確認できません。",
  "optical.refusal.existingFilesUnanswered":
    "選択したエピソードまたは映画には既にファイルがあります。置き換えるかどうかを指定してください。",
  "optical.refusal.existingFileKept":
    "ライブラリにはこのタイトルのファイルが既にあり、残すと回答されています。",
  "optical.refusal.dolbyVisionLost":
    "この品質プロファイルでは、選択したタイトルの Dolby Vision が失われます。映像をそのままコピーする品質プロファイルを選ぶか、このタイトルを外してください。",
  "optical.refusal.profileNotEncodable":
    "この品質プロファイルでエンコードできる接続済みワーカーがありません。対応するワーカーを接続するか、別のプロファイルを選んでください。",
  "optical.refusal.titleFailed":
    "このタイトルは失敗しましたが、Scryer は原因を記録していません。もう一度お試しください。",
  "optical.status.titleHeld": "対応が必要なタイトルがあります",
  "optical.refusal.readNotDescrambled":
    "このディスクから読み取った内容の一部は暗号化されたままで、再生できません。ディスクをきれいにして、もう一度読み取ってください。",
  "optical.refusal.readIncompleteTitle":
    "このディスクから読み取った内容は、このタイトルの終わりより前で途切れています。ディスクをきれいにして、もう一度読み取ってください。",
  "optical.import.notDescrambledHeld":
    "このタイトルの一部は暗号化されたままで、再生できません: {{files}}。ディスクをきれいにしてもう一度読み取るか、この読み取りをそのまま使ってください。",
  "optical.import.incompleteHeld":
    "この読み取りは、このタイトルの終わりより前で途切れています: {{files}}。ディスクをきれいにしてもう一度読み取るか、この読み取りをそのまま使ってください。",
  "optical.evidence.vouched":
    "確認済み: このタイトルは最後まで読み取られています。",
  "optical.evidence.damaged": "確認済み: このタイトルの一部が破損しています。",
  "optical.evidence.notDescrambled":
    "確認済み: このタイトルの一部は暗号化されたままです。",
  "optical.evidence.incomplete":
    "確認済み: このタイトルの終わりの部分がありません。",
  "optical.evidence.inconclusive":
    "確認しましたが、このタイトルがすべて読み取られたかどうかは確かではありません。",
  "optical.evidence.badAt":
    "{{size}} が不良です。最初の箇所は {{file}} のセクター {{sector}} です。",
  "optical.import.unvouchedHeld":
    "読み取りツールは問題を報告していませんが、このタイトル全体を読み取れたことを確認できません: {{files}}。この読み取りをそのまま使うか、ディスクを再度読み取ってください。",
  "optical.start.series":
    "ディスクを読み取ってタイトルをインポート ({{count}})",
  "optical.start.film": "ディスクを読み取って映画をインポート",
  "optical.start.planTitles": "選択したタイトルのみ読み取り ({{count}})",
  "optical.start.planDisc": "ディスク全体を読み取り",
  "optical.start.planSize": "約 {{size}}",
  "optical.start.planRemux": "Remux のまま保持",
  "optical.start.planRemuxSize": "約 {{size}} の Remux として保持",
  "optical.start.planTranscode": "トランスコード",
  "optical.start.cannot": "このインポートはまだ開始できません。{{reason}}",
  "optical.start.profileNotEncodable":
    "トランスコードプロファイル「{{profile}}」は {{format}} にエンコードしますが、対応できる接続済みワーカーがありません。対応するワーカーを接続するか、別の品質プロファイルを選んでください。",
  "optical.start.paused":
    "トランスコードは一時停止中です。ディスクは読み取れますが、タイトルはトランスコードが再開されるまで待機します。",
  "optical.start.scheduleOpens":
    "このワーカーのトランスコードのスケジュールは {{time}} に始まります。ディスクは今読み取れますが、タイトルのエンコードはそれ以降になります。",
  "optical.start.scheduleNever":
    "このワーカーのトランスコードのスケジュールではエンコードが許可される時間がありません。ディスクは読み取れますが、タイトルはスケジュールが変更されるまで待機します。",
  "optical.answers.heading": "このインポートに関する質問",
  "optical.answers.profileOfTitle": "タイトル自身のプロファイル",
  "optical.answers.dolbyVision":
    "この品質プロファイルでは次のタイトルの Dolby Vision が失われます: {{titles}}。映像をそのままコピーするものを選ぶか、これらのタイトルを外してください。",
  "optical.answers.unvouched":
    "読み取りツールが問題を報告しなければ読み取りを使う",
  "optical.answers.unvouchedHelp":
    "読み取りツールによっては、すべてのファイルを完全に読み取れたことを確認できません。損傷が報告されたタイトルは、引き続き確認を待ちます。",
  "optical.answers.existing": "ライブラリに既にファイルがあります: {{titles}}",
  "optical.answers.replace": "既存のファイルを置き換える",
  "optical.answers.replaceHelp":
    "古いファイルは、通常のアップグレードと同じく、新しいファイルが配置された後にのみ取り除かれます。",
  "optical.answers.keep": "既存のファイルを残す",
  "optical.answers.keepHelp":
    "この回答を変更しない限り、ディスクのタイトルはインポートされません。",
  "optical.answers.given": "回答",
  "optical.answers.unvouchedHeld":
    "読み取りツールが完全に読み取れたことを確認できないタイトルは、あなたの確認を待ちます。",
  "optical.answers.unvouchedUsed":
    "読み取りツールが問題を報告しなければ、その読み取りを使います。",
  "optical.answers.unvouchedUsedBy":
    "読み取りツールが問題を報告しなければ、その読み取りを使います。承認: {{name}}、{{time}}。",
  "optical.answers.existingReplaced": "既存のファイルは置き換えられます。",
  "optical.answers.existingKept": "既存のファイルは残されます。",
  "optical.answers.nothingAsked":
    "このインポートには回答は必要ありませんでした。",
  "optical.answers.save": "回答を保存",
  "optical.mapping.change": "変更",
  "optical.mapping.details": "{{title}} の詳細",
  "optical.mapping.remove": "{{title}} を外す",
  "optical.mapping.removed": "外したタイトル",
  "optical.mapping.restore": "{{title}} を戻す",
  "optical.mapping.notImported": "インポートしない",
  "optical.assign.playAll":
    "このボタンはすべてのエピソードを順に再生するため、1 つのエピソードにはリンクできません。エピソード自体のボタンをクリックしてください。",
  "optical.assign.listing": "{{title}} を一覧に追加しています…",
  "optical.assign.notImportable":
    "{{title}} はインポートできないため、何もリンクしていません。",
  "optical.assign.buttonHolds": "{{action}}、{{episodes}} を含む",
  "optical.suggestions.otherTitle":
    "TheDiscDB はこのディスクを知っていますが、このシリーズのものではないため、候補はありません。",
  "optical.suggestions.filled": "Scryer が入力",
  "networkShares.title": "ネットワーク共有",
  "networkShares.help":
    "Scryer は NAS やほかのコンピューターの共有に自分で接続します。",
  "networkShares.empty": "ネットワーク共有はまだありません。",
  "networkShares.share": "共有",
  "networkShares.passwordKeep":
    "現在のパスワードを維持するには空のままにします",
  "networkShares.domain": "ドメイン (任意)",
  "networkShares.requireEncryption": "暗号化された接続を必須にする",
  "networkShares.add": "共有を追加",
  "networkShares.changeAccount": "アカウントを変更",
  "networkShares.checking": "確認中…",
  "networkShares.space": "空き {{available}} / {{total}}",
  "networkShares.protectionEncrypted": "暗号化された接続",
  "networkShares.protectionSigned": "署名付きの接続（暗号化なし）",
  "networkShares.protectionUnprotected": "保護されていない接続",
  "networkShares.failed": "ネットワーク共有のリクエストに失敗しました。",
  "networkShares.noSharesFound":
    "サーバーはこのアカウントに共有を提供していません。",
  "error.reason.NETWORK_SHARE_HOST_INVALID":
    "サーバーにはホスト名または IP アドレスを指定してください。",
  "error.reason.NETWORK_SHARE_NAME_INVALID":
    "スラッシュを含まない共有名を 1 つ入力してください。",
  "error.reason.NETWORK_SHARE_PORT_INVALID":
    "ポートは 1 から 65535 の範囲で指定してください。",
  "error.reason.NETWORK_SHARE_ACCOUNT_INVALID":
    "ユーザー名、パスワード、またはドメインが長すぎます。",
  "error.reason.NETWORK_SHARE_ALREADY_ADDED":
    "この共有はすでに追加されています。",
  "error.reason.NETWORK_SHARE_LIMIT":
    "これ以上ネットワーク共有を追加できません。",
  "error.reason.NETWORK_SHARE_NOT_FOUND":
    "このネットワーク共有はもう存在しません。",
  "error.reason.NETWORK_SHARE_IN_USE":
    "ライブラリのフォルダーまたはごみ箱がこの共有上にあります。",
  "error.reason.NETWORK_SHARE_HOST_NOT_FOUND":
    "サーバーの名前が見つかりませんでした。",
  "error.reason.NETWORK_SHARE_UNREACHABLE": "サーバーに到達できません。",
  "error.reason.NETWORK_SHARE_CONNECTION_REFUSED":
    "サーバーが接続を拒否しました。",
  "error.reason.NETWORK_SHARE_TIMED_OUT":
    "サーバーが時間内に応答しませんでした。",
  "error.reason.NETWORK_SHARE_CONNECTION_LOST":
    "サーバーとの接続が失われました。",
  "error.reason.NETWORK_SHARE_SIGN_IN_REFUSED":
    "サーバーがユーザー名またはパスワードを拒否しました。",
  "error.reason.NETWORK_SHARE_GUEST_ONLY":
    "サーバーはこのアカウントをゲストとしてサインインさせました。",
  "error.reason.NETWORK_SHARE_SESSION_REFUSED":
    "サーバーがこのアカウントのセッションを拒否しました。",
  "error.reason.NETWORK_SHARE_ENCRYPTION_UNAVAILABLE":
    "サーバーは接続を暗号化できません。",
  "error.reason.NETWORK_SHARE_ENCRYPTION_REQUIRED":
    "サーバーは暗号化を必須としており、ユーザー名とパスワードが必要です。",
  "error.reason.NETWORK_SHARE_SHARE_NOT_FOUND":
    "サーバーにその名前の共有はありません。",
  "error.reason.NETWORK_SHARE_ACCESS_DENIED":
    "このアカウントは共有を開くことができません。",
  "error.reason.NETWORK_SHARE_BAD_ANSWER":
    "サーバーの応答を読み取れないか、信頼できませんでした。",
  "error.reason.NETWORK_SHARE_NOT_BUILT_IN":
    "この Scryer のビルドはネットワーク共有に接続できません。",
  "error.reason.NETWORK_SHARE_MEDIA_INSPECTION_UNSUPPORTED":
    "ディスクイメージとメディア診断はネットワーク共有から読み取れません。",
  "error.reason.NETWORK_SHARE_FAILED": "共有を使用できませんでした。",
  "networkShares.stepServer": "サーバー",
  "networkShares.stepAccount": "アカウント",
  "networkShares.chooseServer": "サーバーを選択",
  "networkShares.searchAgain": "再検索",
  "networkShares.searching": "ネットワーク上のファイルサーバーを検索中…",
  "networkShares.searchFailed": "ネットワークを検索できませんでした。",
  "networkShares.noServersFound": "応答したファイルサーバーはありません。",
  "networkShares.unnamedServer": "名前のないサーバー",
  "networkShares.foundNote":
    "これらのサーバーがネットワーク上で応答しました。Scryer は選択したサーバーにのみ接続します。",
  "networkShares.typeAddress": "サーバーの名前またはアドレスを入力",
  "networkShares.connect": "接続",
  "networkShares.connecting": "接続中…",
  "networkShares.addressUnreadable": "サーバーを指定していません。",
  "networkShares.signInTo": "{{server}} にサインイン",
  "networkShares.guest": "ゲスト",
  "networkShares.chooseShare": "{{server}} の共有を選択",
  "networkShares.connectedAsGuest": "ゲストとして接続しました。",
  "networkShares.connectedAs": "{{username}} として接続しました。",
  "networkShares.useAccount": "アカウントを使用",
  "networkShares.typeShare": "共有の名前を入力",
  "tvApp.comingUp": "まもなく公開",
  "tvApp.recentlyFinished": "最近終了したもの",
  "tvApp.recentSearches": "最近の検索",
  "tvApp.removeRecentSearch": "「{{text}}」を最近の検索から削除",
  "tvApp.downloadNoTitle":
    "「{{name}}」はライブラリのタイトルに関連付けられていません",
  "tvApp.moreOptions": "その他のオプション",
  "tvApp.phoneSetup": "スマートフォンまたはパソコンで設定する",
  "tvApp.phoneSetupNote": "キーボードを使って Scryer のすべてを操作できます",
  "tvApp.phoneShareNote": "アドレスとパスワードはそちらで入力できます",
  "tvApp.serverNote":
    "アドレス、バージョン、ファイルへのアクセス、サーバーの停止",
  "tvApp.openFullAppHere": "ここでフルアプリを開く",
  "tvApp.openFullAppNote":
    "マウスまたはタッチ向けで、リモコン向けではありません",
  "tvApp.shareAdded": "{{share}} を追加しました",
  "tvApp.shareRemoved": "{{share}} を削除しました",
  "tvApp.shareRemoveNote":
    "削除すると、Scryer はこの共有を使わなくなり、アカウント情報も破棄します。ファイルは削除されません。",
  "tvApp.more": "その他",
  "tvApp.refreshTitle": "このタイトルを更新",
  "tvApp.refreshStarted": "{{title}} を更新しています",
  "tvApp.searchEpisode": "このエピソードを検索",
  "tvApp.emptyHomeNote":
    "スマートフォンやパソコンからタイトルを追加してください。",
  "tvSetup.lookTitle": "外観を選ぶ",
  "tvSetup.lookBody":
    "OK を押すと外観が切り替わり、その場で確認できます。設定でいつでも変更できます。",
  "tvSetup.privacySrrdbShort": "ファイル名の復元",
  "tvSetup.privacyDiscdbShort": "Blu-ray タイトルの照会",
  "tvApp.shareRemoveAsk": "{{share}} を削除しますか？",
  "validation.wholeNumberRange":
    "{{min}} から {{max}} までの整数を入力してください。",
  "validation.fieldRequired": "{{field}}は必須です。",
  "error.reason.OIDC_ISSUER_INVALID":
    "発行者は、ユーザー名、クエリ、フラグメントを含まない完全な https:// アドレスで入力してください。",
  "error.reason.OAUTH_CLIENT_ID_INVALID":
    "クライアント ID が空か、長すぎます。",
  "error.reason.OAUTH_CLIENT_SECRET_INVALID":
    "クライアントシークレットが無効です。",
  "error.reason.OAUTH_ENDPOINT_INVALID":
    "プロバイダーが示すアドレスを Scryer は使用できません。アドレスは https:// で始まる必要があります。",
  "error.reason.OAUTH_CA_CERTIFICATE_INVALID":
    "プロバイダーの CA 証明書を読み取れませんでした。",
  "error.reason.OAUTH_PROVIDER_UNREACHABLE":
    "プロバイダーに接続できませんでした。アドレスと、稼働しているかを確認してください。",
  "error.reason.OAUTH_PROVIDER_TIMEOUT":
    "プロバイダーが時間内に応答しませんでした。",
  "error.reason.OAUTH_PROVIDER_TLS":
    "プロバイダーの証明書が拒否されました。プライベート CA を使用している場合は、その証明書を追加してください。",
  "error.reason.OAUTH_PROVIDER_ADDRESS_REFUSED":
    "プロバイダーがプライベートアドレスにあり、ここでは許可されていません。",
  "error.reason.OAUTH_PROVIDER_UNAVAILABLE":
    "プロバイダーへの直前のリクエストが失敗しました。しばらく待ってからもう一度お試しください。",
  "error.reason.OAUTH_PROVIDER_HTTP_STATUS":
    "プロバイダーがエラーを返しました。アドレスを確認してください。",
  "error.reason.OAUTH_RESPONSE_TOO_LARGE": "プロバイダーの応答が大きすぎます。",
  "error.reason.OAUTH_RESPONSE_MALFORMED":
    "プロバイダーの応答を読み取れませんでした。アドレスを確認してください。",
  "error.reason.OIDC_DISCOVERY_INVALID":
    "プロバイダーのディスカバリードキュメントが不完全か無効です。",
  "error.reason.OIDC_DISCOVERY_ISSUER_MISMATCH":
    "プロバイダーが示す発行者 URL が異なります。プロバイダーが示すとおりに発行者を入力してください。",
  "error.reason.OIDC_DISCOVERY_UNSUPPORTED":
    "Scryer のサインインに必要な機能をプロバイダーが提供していません。",
  "error.reason.OIDC_JWKS_INVALID":
    "Scryer が使用できる署名鍵がプロバイダーにありません。",
  "sso.issuerChangeAction": "発行者を変更",
  "networkShares.removeTitle": "{{name}} を削除しますか？",
  "networkShares.removeDescription":
    "Scryer はこの共有から切断し、アカウント情報を破棄します。共有内のファイルはそのまま残ります。",
  "settings.overlays.contentRatingValuesHelp":
    "その国の表記どおりの年齢区分をカンマ区切りで入力します（例: PG-13, TV-14）。すべての値で表示するには「表示する条件」を空欄にします。非表示が優先されます。",
  "settings.weaverLinkAfterSaving":
    "API キーを空欄のままにして、保存後にキーなしで Weaver に接続できます。",
};

export default ja;

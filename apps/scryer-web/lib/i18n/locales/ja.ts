import type { LocaleDictionary } from "../types";

const ja: LocaleDictionary = {
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "この Prowlarr のバージョンはサポートされていません。Prowlarr を 2.0 以降に更新してください。",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "この未取得アイテムが見つかりません。ページを再読み込みしてください。",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "最低利用可能性は announced、in_cinemas、released のいずれかにする必要があります。",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG はこの映画のメタデータを返しませんでした。",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "このリリースは検索結果にもうありません。もう一度検索してください。",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "SMG ID は正の数である必要があります。",
  "error.reason.CATALOG_TVDB_ID_INVALID":
    "TVDB ID は数値である必要があります。",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "設定の上書きを削除するには、設定のスコープとキーが必要です。",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "この設定キーは複数のカテゴリーに存在します。",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "設定を読み取るには、設定のスコープとキーが必要です。",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "設定を更新するには、設定のスコープとキーが必要です。",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "保存されているリモートパスマッピングが無効です。",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "このプラグインのインストールは実行されていません。",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "WebAuthn チャレンジが見つかりません。",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "WebAuthn 資格情報が見つかりません。",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Sonarr または Radarr のインポート確認結果は利用できなくなりました。確認をもう一度開始してください。",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "手動インポートの割り当て先は、エピソードかリンクされた映画のどちらか一方だけです。",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "手動インポートの割り当て先には、エピソードかリンクされた映画を指定する必要があります。",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "このダウンロードの NZBGet クリーンアップ情報は利用できなくなりました。",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Prowlarr のインポート確認結果は利用できなくなりました。確認をもう一度開始してください。",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "インデクサーの設定は JSON オブジェクトである必要があります。",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "インデクサープラグインが接続 URL フィールドを複数宣言しています。",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "管理対象の子インデクサーの各エントリには子キーが必要です。",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "プロキシのベース URL が無効です。対応するスキーム、ホスト、ポートを含む完全な URL を入力してください。",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "socks5h:// と socks4a:// のスキームはプロキシ側で名前を解決します。ローカルで解決するには socks5:// または socks4:// を使用してください。",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "このメディアタイプには既定のライブラリがありません。",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "このメディアタイプでは名前の変更がオフになっています。",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "名前変更のプレビュー後にファイルが変更されました。もう一度プレビューしてください。",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "リクエストの処理中にこのリストのアカウントが変更されました。ページを再読み込みして、もう一度お試しください。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "復旧先の親フォルダーがどれも存在しません。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "欠落したソースの全内容ハッシュに一致する移動先ファイルがありません。",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "復旧計画に移動先がありません。",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "この復旧のライブラリルートはもう設定されていません。",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "ソースと移動先の両方が見つかりません。",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "このルートフォルダーはライブラリに設定されたルートではありません。",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG はこの映画のメタデータを返しませんでした。",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "タイトル画像が許可されている最大サイズを超えています。",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "この種類のチャネルに対応する通知プラグインがインストールされていません。",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "OAuth クライアントが見つかりません。",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "code_challenge は有効な S256 の base64url 値である必要があります。",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "code_challenge_method は S256 である必要があります。",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "code_verifier は RFC 7636 の非予約文字 43〜128 文字である必要があります。",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "redirect_uri にフラグメントを含めることはできません。",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "この redirect_uri はこの OAuth クライアントでは許可されていません。",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "プラグインカタログのリダイレクトの catalog_version は 0 より大きくする必要があります。",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "ダウンロードクライアントの設定が無効です。",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "このプラグインはプラグインカタログにありません。",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "このプラグインはもうインストールされていません。",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "公式の NZBgeek プラグインは、組み込みインデクサーからの移行に使用できません。",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND":
    "このプラグインはインストールされていません。",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "字幕プロバイダーの設定は JSON オブジェクトである必要があります。",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "元のルールをオフにするには、コピー元のルールが必要です。",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "このメディアファイルはタイトルに見つかりません。",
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
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "TOTP チャレンジの有効期限が切れたか、存在しません。もう一度サインインしてください。",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "自分のパスワードはユーザー管理ではなくプロフィールから変更してください。",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "このダウンロードクライアントは存在しないプロキシを使用しています。別のプロキシを選択してください。",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG はこの映画のメタデータを返しませんでした。",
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

  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "システム時計が5分以上ずれているため、Scryerはメタデータゲートウェイに接続できません。システム時計を同期してScryerを再起動してください。",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd には API キー、またはユーザー名とパスワードが必要です。",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "インデクサーのベース URL が無効です。",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "インデクサーの機能を更新するにはベース URL が必要です。",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "インデクサーの設定が無効です。",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "NZBGet のジョブ ID が無効です。",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "NZBGet のキュー ID が無効です。",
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
  "titleDelete.refusal.recycle":
    "タイトルは削除されましたが、一部のごみ箱項目を完全に削除できませんでした。",
  "titleDelete.refusal.retry":
    "カタログのクリーンアップに失敗しました。新しいプレビューを取得してから再試行してください。",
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
  "scoring.mandatoryRejection": "必須条件を満たしていません",
  "scoring.finalScoreRejection": "最終スコアが基準未満",
  "settings.refFnBlockScore": "他の加点で相殺できる -10000 点の減点を返します",
  "label.ready": "準備完了",
  "label.moreInfo": "詳細情報",
  "label.search": "検索",
  "label.autoSearch": "自動検索",
  "label.interactiveSearch": "手動検索",
  "label.interactive": "手動",
  "label.searching": "検索中",
  "help.autoSearchTooltip":
    "このアイテムに最適なリリースを自動検索してキューに追加します。",
  "help.interactiveSearchTooltip":
    "このアイテムを今すぐ検索し、リリースピッカーを開いてキューに追加するものを選択します。",
  "series.searchSeason": "シーズンパックを検索",
  "help.seasonSearchTooltip":
    "このシーズンのシーズンパックリリースをインデクサーで検索します。",
  "label.refresh": "更新",
  "label.refreshing": "更新中…",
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
  "label.actions": "アクション",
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
  "label.clear": "クリア",
  "label.add": "追加",
  "label.remove": "削除",
  "label.yes": "はい",
  "label.no": "いいえ",
  "label.filter": "フィルター",
  "label.filters": "フィルター",
  "label.enabled": "有効",
  "label.disabled": "無効",
  "label.createEnabled": "有効で作成",
  "label.createDisabled": "無効で作成",
  "unit.seconds": "秒",
  "label.enable": "有効化",
  "label.disable": "無効化",
  "label.version": "バージョン",
  "label.type": "タイプ",
  "label.title": "タイトル",
  "label.status": "ステータス",
  "label.testConnection": "接続テスト",
  "external.openOn": "{{site}}で開く",
  "label.unknown": "不明",
  "label.deleting": "削除中…",
  "label.default": "デフォルト",
  "label.language": "言語",
  "label.unknownType": "不明なタイプ",
  "label.yearUnknown": "年不明",
  "label.noArt": "アートなし",
  "color.magenta": "マゼンタ",
  "nav.dashboard": "ダッシュボード",
  "nav.movies": "映画",
  "nav.series": "シリーズ",
  "nav.anime": "アニメ",
  "nav.activity": "アクティビティ",
  "nav.calendar": "カレンダー",
  "nav.settings": "設定",
  "nav.library": "ライブラリ",
  "nav.import": "輸入",
  "nav.requests": "リクエスト",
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
  "dashboard.storageUnavailable": "使用量を取得できません",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.tagLow": "残少",
  "dashboard.tagCrit": "危険",
  "dashboard.queueCount": "{{count}} 件実行中",
  "dashboard.queueCountOne": "1 件実行中",
  "settings.profile": "プロファイル",
  "settings.general": "一般",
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
  "settings.users": "ユーザー",
  "settings.indexers": "インデクサー",
  "settings.indexerSearch": "インデクサー検索",
  "settings.pluginBeta": "ベータ",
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
    "SSH にはユーザー名と Ed25519 秘密鍵が必要です。パスワード認証には対応していません。",
  "settings.proxyPrivateKey": "秘密鍵",
  "settings.proxyPrivateKeyHelp":
    "対応している秘密鍵は Ed25519 のみです。`ssh-keygen -t ed25519` で生成し、OpenSSH 形式の秘密鍵を貼り付けてください。",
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
    "SSH トンネルには Ed25519 秘密鍵が必要です。",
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
  "settings.downloadClientRouting": "ダウンロードクライアントルーティング",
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
  "settings.libraryScanTitle": "ライブラリスキャン",
  "settings.libraryScanButton": "ライブラリをスキャン",
  "settings.libraryScanRunning": "ライブラリスキャン中…",
  "settings.libraryScanSummary":
    "{{imported}}件インポート、{{skipped}}件スキップ、{{unmatched}}件未一致。",
  "settings.libraryScanFailed": "ライブラリスキャンに失敗しました。",
  "settings.libraryScanCancel": "キャンセル",
  "settings.libraryScanRunInBackground": "バックグラウンドで実行",
  "settings.libraryScanCancelFailed":
    "ライブラリスキャンのキャンセルに失敗しました。",
  "settings.libraryScanCanceledSummary":
    "ライブラリのスキャンがキャンセルされました。{{imported}}件インポート、{{skipped}}件スキップ、{{unmatched}}件未一致。",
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
  "jobs.title": "求人",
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
  "jobs.startedAt": "開始 {{value}}",
  "jobs.completedAt": "完了 {{value}}",
  "jobs.failedToTrigger": "ジョブを実行できませんでした",
  "jobs.column.name": "名前",
  "jobs.column.schedule": "スケジュール",
  "jobs.column.nextRun": "次回実行",
  "jobs.column.lastRun": "前回実行",
  "jobs.column.status": "状態",
  "jobs.action.run": "実行",
  "jobs.action.runNow": "今すぐ実行",
  "jobs.cancelSearchRequested":
    "キャンセルを要求しました。現在の検索ステップが終了すると、残りのステップは停止します。",
  "jobs.cancelSearchNotRunning": "この検索はすでに実行されていません。",
  "jobs.cancelSearchFailed": "検索をキャンセルできませんでした。",
  "jobs.status.idle": "待機中",
  "jobs.status.queued": "キュー済み",
  "jobs.status.discovering": "検出中",
  "jobs.status.running": "実行中",
  "jobs.status.completed": "完了",
  "jobs.status.warning": "警告",
  "jobs.status.failed": "失敗",
  "jobs.triggerSource.manual": "手動",
  "jobs.triggerSource.scheduledStartup": "起動時スケジュール",
  "jobs.triggerSource.scheduledInterval": "定期実行",
  "jobs.triggerSource.systemInternal": "システム内部",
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
  "deletePreview.confirmPrompt": "「DELETE」と入力して削除を確認します。",
  "deletePreview.linkedFilm.heading":
    "この映画ファイルは {{names}} と共有されています。",
  "deletePreview.linkedFilm.anotherTitle": "別のタイトル",
  "deletePreview.linkedFilm.thisNameOnly": "この名前だけを削除",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} は名前を保持し、ファイルはディスクに残ります。",
  "deletePreview.linkedFilm.bothNames": "両方の名前を削除",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "{{names}} の映画ファイルも削除します。{{names}} はライブラリに残ります。ファイルはディスクから削除されます。",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "{{names}} の映画ファイルも削除します。両方のタイトルは残ります。",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · ファイル数：{{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "もう一方のタイトルの名前は削除できないため、このタイトルの名前だけを削除できます。",
  "deletePreview.linkedFilm.outsideSelection":
    "この選択範囲外の {{count}} 件のタイトル",
  "settings.movieSettingsSaved": "映画設定を保存しました。",
  "settings.seriesSettingsSaved": "シリーズ設定を保存しました。",
  "settings.qualityProfileSection": "品質プロファイル",
  "settings.qualityProfileGlobalLabel":
    "デフォルト品質プロファイル（グローバル）",
  "settings.qualityProfileNameRequired": "品質プロファイル名は必須です。",
  "settings.qualityProfileGlobalHelp":
    "カテゴリで個別に指定されていない場合に使用されます。",
  "settings.qualityProfileOverrideLabel": "{{category}} 品質オーバーライド",
  "settings.qualityProfileOverridesLabel":
    "カテゴリ別品質プロファイルオーバーライド",
  "settings.qualityProfileOverrideHelp":
    "このコンテンツカテゴリのグローバルデフォルトに戻すには継承を使用してください。",
  "settings.qualityProfileInheritLabel": "グローバルから継承",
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
  "settings.acquisitionIntro":
    "RSSは定常状態の取得経路です。各アイテムはインデクサーごとに一度だけ能動的に検索され、その後はRSSで監視されます。バックフィルは一定のペースで有限に実行されます。",
  "settings.acquisitionEnabled": "自動取得を有効にする",
  "settings.acquisitionEnabledHelp":
    "バックグラウンドの取得ループ（収束検索とRSSマッチング）を実行します。",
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
  "settings.acquisitionConvergence": "収束とペース",
  "settings.acquisitionPollIntervalSeconds": "ポーリング間隔（秒）",
  "settings.acquisitionPollIntervalSecondsHelp":
    "ダウンロードクライアントで失敗したダウンロードを確認する頻度。",
  "settings.acquisitionWalkIntervalSeconds": "検索ウォーク間隔（秒）",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "ライブラリで不足しているメディアやアップグレード可能なメディアを確認し、タイトルのバッチを検索する頻度。タイトルの追加や品質プロファイルの編集などの変更では、すぐにウォークが開始されます。ウォークがポーリング間隔より頻繁に実行されることはありません。",
  "settings.acquisitionMaxScopesPerCycle": "1サイクルあたりの最大評価数",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "1回のバックフィルサイクルで評価する上限。実際のリクエストレートはこの値ではなくインデクサーのレート制限で決まります。",
  "settings.acquisitionReconvergeDays": "再収束までの日数",
  "settings.acquisitionReconvergeDaysHelp":
    "0で無効（推奨）。収束済みアイテムはRSSで監視されます。フィードの欠落が判明した場合の非常用の再確認としてのみ有効化してください。",
  "settings.delayProfileExisting": "既存の遅延プロファイル",
  "settings.delayProfileNone":
    "遅延プロファイルが設定されていません。リリースは即座に取得されます。",
  "settings.delayProfileCreate": "プロファイル作成",
  "settings.delayProfileEdit": "プロファイル編集",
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
  "settings.downloadClientCreate": "ダウンロードクライアントを保存",
  "settings.downloadClientUpdate": "ダウンロードクライアントを更新",
  "settings.downloadClientUseSsl": "SSL使用",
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
  "settings.downloadClientNamePlaceholder": "マイダウンロードクライアント",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "例: api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "ステータス",
  "settings.downloadClientRoutingScope":
    "{{scope}}のダウンロードクライアントメタデータ",
  "settings.downloadClientRoutingGloballyEnabled": "グローバル有効",
  "settings.downloadClientRoutingEnabled": "有効",
  "settings.noDownloadClientsFound":
    "ダウンロードクライアントが見つかりません。",
  "settings.indexerRoutingScope": "{{scope}}のインデクサーメタデータ",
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
  "settings.indexerCategorySeries": "Series",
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
  "settings.renameTemplateLabel": "リネームテンプレート",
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
  "settings.renameTokenTitle": "タイトル名",
  "settings.renameTokenYear": "公開年",
  "settings.renameTokenTitleWithYear":
    "タイトル名と年（名前の末尾に年がない場合のみ追加）",
  "settings.renameTokenTitleWithoutYear": "末尾の年を除いたタイトル名",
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
  "settings.folderValidationUnknownToken":
    "フォルダテンプレートは {title}、{year}、外部 ID トークンをサポートします。不明なトークン: {{token}}",
  "settings.renameValidationEmpty": "リネームテンプレートは空にできません",
  "settings.mediaSettingsSaved": "メディア設定を保存しました。",
  "rename.previewButton": "リネームプレビュー",
  "rename.previewing": "プレビュー中…",
  "rename.applyButton": "リネーム適用",
  "rename.applying": "適用中…",
  "rename.currentPath": "現在",
  "rename.proposedPath": "提案された",
  "rename.planSummary":
    "{{total}}件、{{renamable}}件変更可能、{{noop}}件変更なし、{{conflicts}}件競合、{{errors}}件エラー",
  "settings.sectionTitle": "設定 • {{section}}",
  "settings.generalText": "一般アプリケーション設定。",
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
  "settings.generalPlaceholder": "言語やその他のグローバル設定を構成します。",
  "settings.historyRetentionTitle": "履歴の保持",
  "settings.historyRetentionHelp":
    "これは Scryer のユーザー向け履歴と監査証跡を保持します。変更は次回のハウスキーピング実行時に反映されます。",
  "settings.historyRetentionExternalHelp":
    "取得処理用の一時データに対する運用上のクリーンアップは引き続き実行され、この設定は SABnzbd、NZBGet、Weaver が保持する履歴には適用されません。",
  "settings.featuresHeader": "機能",
  "settings.experimentalFeaturesLabel": "実験的機能を有効にする",
  "settings.experimentalFeaturesHelp":
    "このインスタンスの全員に向けてまだ仕上げ中の機能を表示します。ライブラリやルート間でのタイトルの移動と、ライフサイクルルールです。",
  "settings.personalizedDiscoveryLabel": "パーソナライズされたディスカバリー",
  "settings.personalizedDiscoveryHelp":
    "ライブラリの概要をメタデータゲートウェイに送信し、所有している作品に基づいてディスカバリーがタイトルを推薦できるようにします。オフにすると、ディスカバリーは公開フィードのみを使用します。",
  "settings.srrdbFilenameRecoveryLabel":
    "srrdb.com で難読化されたファイル名を復元",
  "settings.srrdbFilenameRecoveryHelp":
    "SABnzbd または NZBGet からの自動インポートに難読化された名前の動画ファイルが含まれる場合、Scryer は各ファイルの CRC-32 チェックサムとサイズをサードパーティのサービスである srrdb.com に送信し、元のファイル名を照会します。ライブラリやファイルに関するそれ以外の情報は送信されません。ディスク上のファイルの名前が変更されることはありません。",
  "discovery.personalizedDisabled":
    "このインスタンスではパーソナライズされたディスカバリーが無効になっています。",
  "discovery.section.fromYourWatchlist": "ウォッチリストから",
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
  "settings.historyRetentionValidation":
    "履歴保持日数は、履歴を無期限に保持する場合を除き、1 以上である必要があります。",
  "settings.languageChangeTitle": "言語を変更する",
  "settings.languageChangeWarning":
    "{{language}} に変更すると、ライブラリ内のすべてのタイトルのメタデータ (名前、説明、並べ替えタイトル) が新しい言語で再ダウンロードされます。ライブラリのサイズによっては、これには数分かかる場合があります。インターフェースはすぐに変わります。",
  "settings.languageChangeConfirm": "言語を変更する",
  "settings.metadataRehydrationStarted":
    "メタデータのリハイドレーションが開始されました。タイトルはバックグラウンドで更新されます。",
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
  "search.requesting": "リクエスト中…",
  "search.addConfigLibrary": "ライブラリ",
  "search.addConfigQualityProfile": "品質プロファイル",
  "search.addConfigRootFolder": "ルートフォルダ",
  "search.addConfigSeasonFolder": "シーズンフォルダ",
  "search.addConfigMonitorType": "モニタータイプ",
  "search.addConfigNoQualityProfiles": "品質プロファイルが設定されていません。",
  "search.seasonFolder.enabled": "有効",
  "search.seasonFolder.disabled": "無効",
  "search.monitorType.monitored": "モニタリング",
  "search.monitorType.unmonitored": "モニタリングなし",
  "search.monitorType.futureEpisodes": "今後のエピソード",
  "search.monitorType.missingAndFutureEpisodes": "未取得 + 今後のエピソード",
  "search.monitorType.allEpisodes": "すべてのエピソード",
  "search.monitorType.none": "なし",
  "search.adding": "追加中…",
  "search.facetMovie": "映画",
  "search.facetSeries": "Series",
  "search.facetAnime": "アニメ",
  "search.metadataSearch": "メタデータ検索",

  "toast.catalogAdded": "カタログに追加しました",
  "toast.catalogAddedAutoSearch": "自動検索をキューに追加しました。",
  "toast.viewInCatalog": "カタログで表示",

  "label.back": "戻る",
  "label.copy": "コピー",
  "label.copied": "コピーしました",
  "label.dismiss": "閉じる",
  "pwa.offline": "オフラインです。一部の機能が利用できない場合があります。",
  "pwa.installApp": "Scryerをインストール",
  "pwa.iosInstallHint":
    "共有ボタンをタップし、「ホーム画面に追加」を選択してインストールします。",
  "title.addAndQueue": "タイトルを追加してキューに入れる",
  "title.addToCatalog": "カタログに追加",
  "title.name": "タイトル名",
  "title.namePlaceholder": "TVDBでタイトル検索",
  "title.facet": "タイプ",
  "title.manageMovies": "映画を管理",
  "title.manageSeries": "シリーズを管理",
  "title.manageAnime": "アニメを管理",
  "title.monitored": "モニタリング中",
  "title.ended": "終了しました",
  "title.continuing": "継続中",
  "title.upcoming": "今後の予定",
  "title.backToFacet": "{{facet}}に戻る",
  "title.notFound": "タイトルが見つかりません。",
  "title.noPoster": "ポスターなし",
  "title.addedAt": "追加日 {{date}}",
  "title.monitorAction": "モニター",
  "title.unmonitorAction": "モニター解除",
  "title.filterPlaceholder": "管理タイトルをフィルター",
  "title.loading": "データ未読み込み",
  "title.noManaged": "このセクションにタイトルがありません。",
  "title.statusTemplate": "{{count}}件のタイトルを読み込みました。",
  "title.contextPanelTitle": "タイトル詳細",
  "title.contextForYouTitle": "ライブラリからのおすすめ",
  "title.contextForYouTop": "トップ",
  "title.contextForYouGenre": "{{genre}} が好きなあなたへ",
  "title.contextForYouEmptyTitle": "まだおすすめはありません",
  "title.contextForYouEmptyBody":
    "タイトルを追加またはスキャンして、このライブラリ表示を作成してください。",
  "title.topBilledCast": "主なキャスト",
  "title.dubCast": "吹き替えキャスト",
  "title.dubCastLanguage": "言語",
  "title.contextMoreLikeThis": "似ているタイトル",
  "title.contextAdded": "追加済み",
  "title.table.facet": "タイプ",
  "title.table.monitored": "モニタリング",
  "title.table.qualityTier": "品質",
  "title.table.profile": "プロファイル",
  "title.table.episodes": "エピソード",
  "title.table.status": "状態",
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
  "title.seasonMonitored": "シーズンモニタリング中",
  "title.episodeMonitored": "エピソードモニタリング中",
  "title.deleteFilesOnDisk": "ディスク上のファイルを削除",
  "title.seasonsAndEpisodes": "シーズンとエピソード",
  "title.noTrackedSeasons": "この作品ではまだ追跡中のシーズンがありません。",
  "title.fetchingData": "データを取得中",
  "title.noFilesTracked": "追跡中のファイルはありません。",
  "title.noFilesTrackedHint":
    "ディスク上のファイルを検出するにはライブラリスキャンを実行してください。",
  "title.configureRootFoldersHint":
    "このライブラリをスキャンする前に、作品区分の設定でルートデータフォルダーを設定してください。",
  "title.configureRootFoldersButton": "ルートデータフォルダーを設定",
  "title.descriptionUnavailable": "説明はありません。",
  "title.canon": "正史",
  "title.mixed": "混在",
  "title.specials": "特別編",
  "title.seasonNumber": "シーズン {{number}}",
  "title.episodeRange": "第{{start}}話 - 第{{end}}話",
  "title.episodeCountOne": "{{count}}話",
  "title.episodeCountOther": "{{count}}話",
  "title.noReleasesFound": "{{name}} のリリースは見つかりませんでした。",
  "title.searchNeedsDownloadClientTitle":
    "検索にはダウンロードクライアントが必要です",
  "title.searchNeedsDownloadClientDescription":
    "このタイトルページで検索またはインタラクティブ検索を使う前に、少なくとも 1 つのダウンロードクライアントを設定してください。",
  "title.searchNeedsDownloadClientAction": "ダウンロードクライアントを開く",
  "title.qualityProfile": "品質プロファイル",
  "title.rootFolder": "ルートフォルダ",
  "title.defaultRootFolder": "デフォルト（{{path}}）",
  "title.inheritDefault": "デフォルトを継承",
  "title.monitoredSection": "モニタリング中の{{facet}}",
  "title.searchReleasesAction": "Search Releases",
  "title.queueLatest": "最新をキューに追加",
  "search.addConfigRequiredAudio": "必須オーディオ言語",
  "search.addConfigPreferredAudio": "優先オーディオ言語",
  "search.addConfigAudioChoose": "言語を選択",
  "search.addConfigAudioRequireNone": "何も必須にしない",
  "title.preferredAudioLanguages": "優先オーディオ言語",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "そのオーディオ言語は Scryer で認識できません。",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "自動バックアップがオンの間は自動バックアップキーを消去できません。先に自動バックアップをオフにしてください。",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "このメディアタイプには既定のライブラリがありません。",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "映画の既定の利用可能性は announced、in_cinemas、released のいずれかにする必要があります。",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "ダウンロードクライアントの各ルーティングエントリには、ダウンロードクライアントを指定する必要があります。",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "インデクサーの各ルーティングエントリには、インデクサーを指定する必要があります。",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "「特別編・OVAのモニタリング」はアニメライブラリでのみ使用できます。",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "この設定がグローバルから継承しない場合は、ペルソナを選択してください。",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "「インポート時に.plexmatchを書き込み」はシリーズとアニメでのみ使用できます。",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "「インポート時に.plexmatchを書き込み」はシリーズとアニメのライブラリでのみ使用できます。",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED": "品質プロファイルが必要です。",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "この設定がグローバルから継承しない場合は、品質プロファイルを選択してください。",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "この種類のプロバイダーに対応する字幕プラグインがインストールされていません。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "字幕プロバイダーの設定は有効な JSON オブジェクトである必要があります。",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "この字幕プロバイダーは設定されていません。",
  "lists.refusal.routeAudioLanguageUnknown":
    "ルートのオーディオ言語は Scryer で認識できません。",
  "requests.requestedAudioLanguages": "リクエストされたオーディオ言語",
  "requests.requestedRequiredAudio": "必須: {{languages}}",
  "requests.requestedPreferredAudio": "優先: {{languages}}",
  "title.requiredAudioLanguages": "必須オーディオ言語",
  "title.originalAudioLanguagePerTitle": "オリジナル言語（タイトルごと）",
  "title.requiredAudioLanguagesFacetInfo":
    "これらの言語は、このファセットのリリース選択およびインポート検証中に適用されます。",
  "title.fixMatchHeading": "メタデータの一致を修正",
  "title.fixMatchAction": "フィックスマッチ",
  "title.fixMatchDescriptionSeries":
    "このタイトルの TVDB 一致を修復します。ローカルのタイトルとフォルダー名は変わりません。",
  "title.fixMatchDialogTitle": "フィックスマッチ",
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
  "title.fixMatchApplying": "八百長試合…",
  "title.fixMatchApply": "一致を適用",
  "title.fixMatchSearchFailed": "メタデータの検索に失敗しました。",
  "title.fixMatchApplyFailed": "タイトルマッチの修正に失敗しました。",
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
  "pendingImports.title": "保留中のインポート",
  "pendingImports.description":
    "正しいメタデータの一致を選択して、{{facet}} の不一致のディスク上の項目を解決します。",
  "pendingImports.loading": "保留中のインポートをロードしています…",
  "pendingImports.loadFailed": "保留中のインポートをロードできませんでした。",
  "pendingImports.empty": "このファセットには保留中のインポートはありません。",
  "pendingImports.path": "パス",
  "pendingImports.searchPlaceholder": "メタデータのタイトルを検索する",
  "pendingImports.searching": "メタデータを検索しています…",
  "pendingImports.searchFailed": "メタデータの検索に失敗しました。",
  "pendingImports.noSearchResults":
    "一致するメタデータが見つかりませんでした。",
  "pendingImports.searchAction": "検索と一致",
  "pendingImports.match": "一致",
  "pendingImports.resolveSuccess":
    "{{name}} の保留中のインポートが解決されました。",
  "pendingImports.resolveFailed": "保留中のインポートを解決できませんでした。",
  "pendingImports.prev": "前の",
  "pendingImports.next": "次",
  "pendingImports.pageRange": "{{start}} – {{end}} / {{total}}",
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
  "nzb.searchFailed": "リリース検索に失敗しました。",
  "nzb.queue": "キュー",
  "nzb.queueAdditionalFile": "追加ファイルとしてキュー",
  "nzb.noConsideredResults": "品質プロファイルを通過したリリースがありません。",
  "nzb.showScoringLog": "スコアリングログを表示",
  "nzb.hideScoringLog": "スコアリングログを非表示",
  "nzb.score": "スコア",
  "nzb.size": "サイズ",
  "nzb.scoringLog": "スコアリングログ",
  "nzb.total": "合計",
  "media.posterAlt": "{{name}}のポスター",
  "activity.history": "履歴",
  "activity.scryerSubmitted": "Scryer送信",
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
  "queue.state.importing": "Importing",
  "queue.state.importPending": "インポート待ち",
  "queue.state.importBlocked": "輸入がブロックされました",
  "queue.state.failed": "失敗",
  "queue.state.unknown": "不明",
  "queue.manualImport": "手動インポート",
  "queue.manualImporting": "キューイング中…",
  "queue.transfer.copying": "Copying",
  "queue.transfer.extracting": "Extracting",
  "queue.transfer.finalizing": "Finalizing",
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
  "queue.manualImportSkipSelected": "選択項目をスキップ",
  "queue.manualImportAssignSelected": "選択項目に対象を割り当て…",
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
  "queue.assignTitleQueued":
    "タイトルが割り当てられました。輸入は再評価されるだろう。",
  "queue.assignTitleFailed": "タイトルの割り当てに失敗しました。",
  "queue.assignTitleBeforeImport":
    "手動インポートを開始する前にタイトルを割り当てます。",
  "queue.ignore": "無視する",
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
  "queue.pause": "一時停止",
  "queue.pauseSuccess": "ダウンロードを一時停止しました。",
  "queue.pauseFailed": "ダウンロードの一時停止に失敗しました。",
  "queue.resume": "再開",
  "queue.resumeSuccess": "ダウンロードを再開しました。",
  "queue.resumeFailed": "ダウンロードの再開に失敗しました。",
  "queue.deleting": "削除中…",
  "queue.deleteQueued": "削除をキューに追加しました。",
  "queue.deleteFailed": "ダウンロードの削除に失敗しました。",
  "queue.deleteConfirmTitle": "ダウンロードを削除",
  "queue.deleteConfirmDescription":
    "このダウンロードをキューから削除しますか？この操作は元に戻せません。",
  "queue.manualUnavailableForResult":
    "この結果では手動キューイングを利用できません。",
  "importHistory.retry": "インポートを再試行",
  "importHistory.retryHelp":
    "ダウンロード済みのファイルを現在の割り当てと品質プロファイルで再評価します。再ダウンロードは行いません。",
  "importHistory.retryWithPassword": "パスワードを指定してインポートを再試行",
  "importHistory.passwordRequired": "パスワードが必要です",
  "importHistory.passwordPlaceholder": "アーカイブのパスワード",
  "importHistory.retrySuccess": "インポートの再試行を開始しました",
  "system.title": "システムヘルス",
  "system.diagnosticsBundle.download": "診断バンドルをダウンロード",
  "system.diagnosticsBundle.preparing": "診断を準備しています…",
  "system.diagnosticsBundle.helper":
    "ログ、メトリクス、設定の概要をメンテナー向けに1つのファイルにまとめます。バンドルは可能な限りサニタイズされており、Discord のチケットでは安全に共有できますが、GitHub の Issue や Discord の公開チャンネルでの共有はおすすめしません。",
  "system.diagnosticsBundle.failed":
    "診断バンドルをダウンロードできませんでした。",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "診断をダウンロードするには再度サインインしてください。",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "診断のダウンロードにはシステム設定の権限が必要です。",
  "system.diagnosticsBundle.refusal.failed":
    "診断バンドルを作成できませんでした。詳細はサーバーログを確認してください。",
  "system.jobsTitle": "求人",
  "system.loaded": "システム状態を読み込みました。",
  "system.notReady": "サービスが準備できていません。",
  "system.serviceReady": "サービス準備完了",
  "system.monitoredTitlesLabel": "モニタリング中のタイトル",
  "system.dbPathLabel": "DBパス",
  "system.totalTitlesLabel": "総タイトル数",
  "system.usersLabel": "ユーザー",
  "system.facetLabel": "タイプ",
  "system.recentEventSample": "最近のイベントサンプル",
  "system.sourcesTitle": "データソース",
  "system.sourcesSupport":
    "これらのサービスがライブラリ運用に役立っている場合、可能であれば寄付によるサポートをご検討ください。",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "登録ユーザー",
  "settings.createUser": "ユーザー作成",
  "settings.username": "ユーザー名",
  "settings.password": "パスワード",
  "settings.permissions": "権限",
  "settings.noUsers": "読み込まれたユーザーがありません。",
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
  "settings.indexerUpdate": "インデクサーを更新",
  "settings.indexerCreate": "インデクサーを作成",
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
  "settings.rules": "カスタムルール",
  "settings.noRulesFound": "カスタムルールが設定されていません。",
  "settings.trashPacksTitle": "TRaSH Guides ロケールパック",
  "settings.trashPacksHelp":
    "TRaSH Guides 由来のスコア専用パック。初期状態では無効です。有効化したパックは条件に一致するすべての作品に適用されます。タグフィルターを設定すると、パックのロケール条件または指定タグに一致する作品に絞り込まれます。",
  "settings.trashPackFrenchConflict":
    "「{{name}}」は既に有効です。別のフランス語パックを有効にする前に無効化してください。",
  "settings.ruleCreate": "ルール作成",
  "settings.ruleUpdate": "ルール更新",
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
  "settings.ruleLibraryCommunityEmpty":
    "利用可能なコミュニティ ルール パックはありません。プラグイン レジストリを更新して、新しいパックを確認します。",
  "settings.subtitles": "字幕",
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
  "settings.pp.created": "スクリプトが作成されました。",
  "settings.pp.updated": "スクリプトが更新されました。",
  "settings.pp.deleted": "スクリプトが削除されました。",
  "settings.pp.toggled": "スクリプト {{state}}。",
  "settings.plugins": "プラグイン",
  "settings.scripts": "スクリプト",
  "settings.pluginsRefresh": "レジストリを更新",
  "settings.pluginAutoUpdateEnabled": "プラグインのパッチを自動更新",
  "settings.pluginAutoUpdateEnabledHelp":
    "有効にすると、スケジュールされたジョブ「Plugin Catalog Refresh」（手動実行も含む）が公式プラグインを最新のパッチ バージョンに更新し（例: 1.0.1 → 1.0.2）、インストール済みバージョンの最適化ビルドがある場合はそれをインストールします。マイナー バージョンとメジャー バージョンは運用者が管理します。",
  "settings.host": "ホスト",
  "settings.port": "ポート",
  "settings.baseUrl": "ベースURL",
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
    "Failed to install plugin '{{name}}': {{reason}}",
  "status.pluginRevertedToBundled":
    "プラグイン'{{name}}'は組み込み版に戻されました。",
  "status.pluginUninstalled":
    "プラグイン'{{name}}'がアンインストールされました。",
  "status.pluginUpgraded":
    "プラグイン'{{name}}'がv{{version}}にアップグレードされました。",
  "status.pluginAutoUpdateSettingsSaved":
    "プラグインの自動更新設定を保存しました。",
  "status.pluginToggled": "プラグイン'{{name}}'が{{state}}されました。",
  "form.indexerNamePlaceholder": "マイNewznabインデクサー",
  "form.providerTypePlaceholder": "プロバイダータイプ",
  "form.apiKeyInputPlaceholder": "APIキー",
  "form.apiKeyStoredPlaceholder": "保存済み（保持するには空欄）",
  "form.usernamePlaceholder": "ユーザー名",
  "form.passwordPlaceholder": "パスワード",
  "form.newPasswordPlaceholder": "新しいパスワード",
  "form.indexerValidation": "名前、プロバイダータイプ、ベースURLは必須です。",
  "qualityProfile.noProfilesFound": "プロファイルが見つかりません。",
  "qualityProfile.editProfile": "品質プロファイルを編集",
  "qualityProfile.profileNameLabel": "プロファイル名",
  "qualityProfile.qualityTiersAndArchival": "品質ティアとアーカイブ品質",
  "qualityProfile.noQualityTiersSelected": "品質ティアが選択されていません。",
  "qualityProfile.removeQualityTier": "{{value}}品質ティアを削除",
  "qualityProfile.addQualityTier": "{{value}}を選択に追加",
  "qualityProfile.availableQualityTiers": "利用可能な品質ティア",
  "qualityProfile.allQualityTiersSelected":
    "すべての品質ティアが選択されています。",
  "qualityProfile.archivalQuality": "アーカイブ品質",
  "qualityProfile.archivalQualityInfo":
    "長期保存用の品質レベルです。Scryerはアーカイブ品質がまだない場合、先により高い品質をダウンロードし、アーカイブ品質のリリースが見つかったら後で置き換える場合があります。",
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
  "mediaFile.pendingScan": "スキャン待ち",
  "mediaFile.scanFailed": "スキャン失敗",
  "mediaFile.primary": "プライマリ",
  "mediaFile.additional": "追加",
  "mediaFile.makePrimary": "プライマリにする",
  "mediaFile.audioCount": "{{count}}音声",
  "mediaFile.subtitleCount": "{{count}}字幕",
  "mediaFile.delete": "ファイルを削除",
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
  "subtitle.providerUnavailableTitle": "字幕サービスを利用できません",
  "subtitle.providerUnavailableBody":
    "このファイルでは現在字幕サービスを利用できません。",
  "subtitle.blocklist": "ブロックリスト",
  "subtitle.blocklisted": "字幕をブロックリストに追加しました",
  "subtitle.deleted": "字幕を削除しました",
  "subtitle.onDisk": "ディスク上",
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
  "settings.monitorSpecialsLabel": "特別編・OVAのモニタリング",
  "settings.monitorSpecialsDescription":
    "アニメ追加時に特別編とOVAを自動モニタリングします",
  "settings.interSeasonMoviesLabel": "シーズン間劇場版",
  "settings.interSeasonMoviesDescription":
    "シーズン間の正典劇場版のナラティブエントリを作成します",
  "settings.monitorFillerMoviesLabel": "モニターフィラームービー",
  "settings.monitorFillerMoviesDescription":
    "フィラーとして分類された映画をダウンロード キューに含める",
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
  "settings.nfoWriteOnImportLabel": "インポート時にNFOを書き込み",
  "settings.nfoWriteOnImportDescription":
    "インポートされたメディアと一緒にKodi/Jellyfin/Emby互換の.nfoメタデータファイルを書き込みます。既存の.nfoファイルが上書きされることはありません",
  "settings.plexmatchWriteOnImportLabel": "インポート時に.plexmatchを書き込み",
  "settings.plexmatchWriteOnImportDescription":
    "名前推測なしで正確なシリーズマッチングのためのPlexヒントファイルを書き込みます",
  "settings.minAvailabilityLabel": "最低利用可能性",
  "settings.minAvailability.announced": "告知済み",
  "settings.minAvailability.in_cinemas": "上映中",
  "settings.minAvailability.released": "リリース済み",
  "status.titleRequired": "タイトルは必須です。",
  "status.facetRequired": "タイプは必須です。",
  "status.catalogAddSuccess": "{{name}}をカタログに追加しました。",
  "status.catalogAddSuccessAutoSearch":
    "{{name}}をカタログに追加しました。自動検索がキューに追加されました。",
  "status.queueSuccess": "{{name}}をキューに追加しました",
  "status.primaryMovieFileUpdated": "プライマリ映画ファイルを更新しました",
  "status.queuedLatest": "{{name}}の最新リリースをキューに追加しました",
  "status.nothingFound": "結果が見つかりません。",
  "status.searchingTvdb": "TVDB メタデータ「{{query}}」を検索しています。",
  "status.foundTvdb": "{{count}}件のTVDB結果が見つかりました。",
  "status.foundNzb": "{{count}}件のNZBGeek結果が見つかりました。",
  "status.renamePreviewGenerated":
    "リネームプレビュー準備完了: {{total}}件中{{renamable}}件変更可能。",
  "status.releaseMissingCandidateToken":
    "選択したリリースに検証済みの候補トークンがありません。",
  "status.deleteCatalogConfirm":
    "カタログから{{name}}を削除しますか？下のオプションでローカルファイルも削除できます。",
  "status.titleMatchUpdated": "{{name}} の一致を更新しました。",
  "status.languageChanged":
    "インターフェース言語を{{language}}に変更しました。",
  "status.editingIndexer": "インデクサー{{name}}を編集中",
  "status.editingDownloadClient": "ダウンロードクライアント{{name}}を編集中",
  "status.deletingUser": "ユーザー{{name}}を削除しますか？",
  "status.deletingUserListsWarning":
    "このユーザーがフォローしているリストとその同期履歴も削除されます。",
  "status.deletingIndexer": "インデクサー{{name}}を削除しますか？",
  "status.userRequired": "ユーザー名とパスワードは必須です。",
  "status.passwordRequired": "パスワードは必須です。",
  "status.failedToCreate": "アイテムの作成に失敗しました。",
  "status.failedToDelete": "アイテムの削除に失敗しました。",
  "status.failedToLoad": "データの読み込みに失敗しました。",
  "status.failedToUpdate": "アイテムの更新に失敗しました。",
  "status.indexerCreated": "インデクサーを保存しました。",
  "status.indexerUpdated": "インデクサーを更新しました。",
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
    "プラグインが設定されたフォルダーに書き込めませんでした。フォルダーが存在し、書き込み可能か確認してください。",
  "plugins.failure.unknown": "プラグインが問題を報告しました: {{code}}",
  "status.testingIndexerConnection": "接続をテスト中…",
  "status.indexerConnectionTestPassed":
    "インデクサー接続テストに成功しました。",
  "status.indexerConnectionTestFailed":
    "インデクサー接続テストに失敗しました。",
  "status.ruleCreated": "ルールを保存しました。",
  "status.ruleUpdated": "ルールを更新しました。",
  "status.ruleDeleted": "ルール{{name}}を削除しました。",
  "status.ruleToggled": "ルール{{name}}が{{state}}されました。",
  "status.editingRule": "ルール{{name}}を編集中",
  "status.deletingRule": "ルール{{name}}を削除しますか？",
  "status.downloadClientCreated": "ダウンロードクライアントを保存しました。",
  "status.downloadClientUpdated": "ダウンロードクライアントを更新しました。",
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
  "status.apiError": "リクエスト失敗",
  "user.created": "ユーザー{{name}}を作成しました。",
  "user.permissionsUpdated": "{{name}}の権限を更新しました。",
  "user.passwordUpdated": "{{name}}のパスワードを更新しました。",
  "profile.accountInfo": "アカウント",
  "profile.changePassword": "パスワード変更",
  "profile.currentPassword": "現在のパスワード",
  "profile.newPassword": "新しいパスワード",
  "profile.confirmPassword": "パスワード確認",
  "profile.passwordMismatch": "パスワードが一致しません",
  "profile.passwordUpdated": "パスワードを変更しました。",
  "auth.logoutButton": "サインアウト",
  "nav.wanted": "ウォンテッド",
  "wanted.title": "ウォンテッドアイテム",
  "wanted.refreshing": "更新中…",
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
  "wanted.decision.qualityBlocked": "品質でブロック",
  "wanted.decision.episodeAvailabilityBlocked": "放送日待ち",
  "wanted.decision.upgradeRejected": "アップグレード拒否",
  "wanted.decision.pendingDelay": "保留中の遅延",
  "wanted.decision.alreadyActive": "すでにアクティブ",
  "wanted.decision.acceptInitial": "初回受理",
  "wanted.decision.acceptUpgrade": "アップグレード受理",
  "wanted.decision.rejectInsufficientDelta": "差分不足",
  "wanted.decision.rejectCooldown": "クールダウン中",
  "wanted.decision.rejectNotAllowed": "許可されていません",
  "wanted.loadingDecisions": "リリース判定を読み込み中…",
  "wanted.noDecisions": "まだリリース判定の記録はありません。",
  "wanted.noItems": "ウォンテッドアイテムが見つかりません。",
  "wanted.context.movie": "映画の欲しいアイテム",
  "wanted.context.episode": "エピソードの欲しいアイテム",
  "wanted.context.seasonEpisode":
    "シーズン{{seasonNumber}}エピソードの欲しいアイテム",
  "wanted.context.seriesMovie": "シリーズ映画の欲しいアイテム",
  "wanted.prev": "前へ",
  "wanted.next": "次へ",
  "wanted.timeNow": "今",
  "wanted.timeHoursMinutes": "{{hours}}h {{minutes}}m",
  "wanted.timeMinutes": "{{minutes}}m",
  "wanted.decRelease": "リリース",
  "wanted.decDecision": "判定",
  "wanted.decScore": "スコア",
  "wanted.decDelta": "デルタ",
  "wanted.decSize": "サイズ",
  "wanted.decDate": "日付",
  "wanted.tabWanted": "ウォンテッドアイテム",
  "wanted.tabCutoff": "カットオフ未達",
  "cutoff.title": "アップグレード",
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
  "settings.notificationChannelUpdate": "チャンネル更新",
  "settings.notificationSubscriptionCreate": "サブスクリプション追加",
  "settings.notificationSubscriptionUpdate": "サブスクリプション更新",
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
    "Import Complete is the usual post-import Jellyfin / Silo scan trigger. Only Jellyfin / Silo events that can refresh the library are available here.",
  "settings.notificationEvent.grab": "リリース取得",
  "settings.notificationEvent.download": "ダウンロードに失敗しました",
  "settings.notificationEvent.upgrade": "インポートされたアップグレード",
  "settings.notificationEvent.importComplete": "インポートが完了しました",
  "settings.notificationEvent.importRejected": "輸入がブロックされました",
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
  "pending.role.primary": "優先",
  "pending.role.fallback": "代替",
  "pending.forceGrab": "今すぐ取得",
  "pending.dismiss": "取り消し",
  "pending.grabbed": "リリースを取得しました。",
  "pending.dismissed": "リリースを取り消しました。",
  "setup.welcomeTitle": "Scryerへようこそ",
  "setup.welcomeDescription": "使い始めるための基本設定を行いましょう。",
  "setup.freshSetup": "新規セットアップ",
  "setup.freshSetupDescription":
    "メディアパスを設定し、qBittorrentなどのプロバイダーをインストールし、クライアントとインデクサーをステップごとに追加します。",
  "setup.importSetup": "Sonarr / Radarrからインポート",
  "setup.importSetupDescription": "既存の設定をScryerに取り込みます。",
  "setup.stepPersona": "ペルソナ",
  "setup.stepMediaPaths": "メディアパス",
  "setup.stepPlugins": "プラグイン",
  "setup.stepDownloadClient": "ダウンロードクライアント",
  "setup.stepIndexer": "インデクサー",
  "setup.stepSummary": "まとめ",
  "setup.stepConnect": "接続",
  "setup.personaTitle": "品質プリファレンス",
  "setup.personaDescription":
    "各コンテンツタイプの品質目標とスコアリングの焦点を選択してください。",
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
  "setup.mediaPathsTitle": "メディアの保存場所は？",
  "setup.mediaPathsDescription":
    "Scryerが映画とシリーズを整理するルートフォルダを設定してください。",
  "setup.moviesPath": "映画パス",
  "setup.seriesPath": "シリーズパス",
  "setup.animePath": "アニメパス",
  "setup.optional": "（任意）",
  "setup.browse": "参照",
  "setup.mediaPathNotReachable": "まだアクセスできません",
  "setup.mediaPathsNotReachableWarning":
    "一部のメディアパスにはまだアクセスできません。保存済みのため、後で設定から変更できます。",
  "setup.mediaPathsVerificationUnavailable":
    "これらのパスを確認できませんでした。続行して、後で設定から変更できます。",
  "setup.downloadClientTitle": "ダウンロードクライアントを追加",
  "setup.downloadClientDescription":
    "Scryerは選択したクライアントにダウンロードを送信します。前のステップでインストールしたプラグインがここに表示されます。",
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
  "setup.apiKeyMasked":
    "Sonarr/RadarrはこのAPIキーを非表示にしています。このクライアントをインポートするには手動で入力してください:",
  "settings.runSetupWizard": "セットアップウィザードを実行",
  "history.title": "履歴",
  "history.empty": "履歴イベントはありません",
  "history.event": "イベント",
  "history.titleColumn": "タイトル",
  "history.date": "日付",
  "history.allEvents": "すべてのイベント",
  "history.grabbed": "取得済み",
  "history.downloadFailed": "ダウンロード失敗",
  "history.blocklisted": "ブロック済み",
  "history.imported": "インポート済み",
  "history.importFailed": "インポート失敗",
  "history.importSkipped": "インポートスキップ",
  "history.importRejectedByRule": "ルールにより拒否",
  "history.downloadCompleted": "ダウンロード完了",
  "history.fileDeleted": "削除済み",
  "history.fileRestored": "復元済み",
  "history.fileRenamed": "名前変更済み",
  "history.rematched": "再マッチ",
  "history.seedingStarted": "シード中",
  "history.seedingCompleted": "シード完了",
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
  "settings.recycleBin": "ごみ箱",
  "settings.recycleBinEnabled": "ごみ箱を有効にする",
  "settings.recycleBinEnabledHelp":
    "削除または置き換えられたメディア ファイルは、完全に削除される前にごみ箱へ移動されます。",
  "settings.recycleBinEnabledReadonly":
    "ごみ箱の状態は、構成を管理できるユーザーが制御します。",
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
  "settings.recycleBinSize": "サイズ",
  "settings.recycleBinRecycled": "リサイクル日時",
  "status.recycleBinSettingsSaved": "ごみ箱設定を保存しました。",
  "settings.recycleBinPathExistingItems":
    "フォルダーを変更すると、すでにごみ箱にある項目は新しいフォルダーへ移動されます。移動できなかった項目は以前のフォルダーに残り、保存後にここに表示されます。",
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
  // ── Lifecycle rules ──
  "settings.lifecycleRules": "ライフサイクルルール",
  "nav.rules": "ルール",
  "settings.rulesScoring": "スコアリングルール",
  "settings.lifecycleNavRules": "ルール",
  "settings.lifecycleNavTry": "ルールを試す",
  "settings.lifecycleNavHistory": "履歴",
  "settings.lifecycleRuleAction": "アクション",
  "settings.lifecycleRuleView": "表示",
  "settings.lifecycleRuleViewTitle": "組み込みルールを表示",
  "settings.lifecycleRuleSystemOwnedNote":
    "このルールは Scryer に付属しており、編集できません。状態はルール一覧で変更します。",
  "settings.lifecycleRuleGraceDays": "猶予日数",
  "settings.lifecycleRuleGraceDaysHelp":
    "ルールが最初に一致してからアクションが実行されるまでの日数です（現在アクションは実行されません）。",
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

  // ── ライフサイクルルール — インスタンスの状態 ──

  // ── ライフサイクルルール — インスタンスゲート ──

  // ── ライフサイクルルール — モードと有効化 ──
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

  // ── ライフサイクルルール — 候補 ──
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

  // ── ライフサイクルルール — 実行と履歴 ──
  "settings.lifecycleRunScope": "対象範囲",
  "settings.lifecycleRunScopeAll": "すべてのルール",
  "settings.lifecycleRunEvaluationNow": "今すぐ評価",
  "settings.lifecycleRunEvaluationRunning": "評価中…",
  "settings.lifecycleRunActionsNow": "今すぐアクションを実行",
  "settings.lifecycleRunActionsRunning": "アクション実行中…",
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

  // ── ライフサイクルルール — 除外 ──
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
  "settings.refLifecycleSeasonId": "判定中のシーズンの ID。",
  "settings.refLifecycleEpisodeId": "判定中のエピソードの ID。",
  "settings.refLifecycleStorageRootId": "設定済みルートの ID。",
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
  "move.back": "戻る",
  "move.next": "次へ",
  "move.destinationRootHelp":
    "移動先を変更すると、タイトルを保存する代わりに移動ワークフローが開きます。",
  "move.destinationNoSelection": "タイトルが選択されていません。",
  "move.destinationMixedSourceLibraries":
    "選択が複数のライブラリにまたがっています。ライブラリごとに移動してください。",
  "move.destinationCrossLibraryNotice":
    "これらのタイトルは現在のライブラリを離れ、{{library}} に所属します。",
  "move.destinationLibraryInMoveWorkflow":
    "移動先のルートを選んだあと、移動ワークフローで別のライブラリを選択してください。",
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
  "indexerSearch.health.skipped": "スキップ",
  "indexerSearch.skipReason.indexerDisabled": "インデクサーは無効です",
  "indexerSearch.skipReason.temporarilyDisabled": "一時的に無効",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "{{time}} まで一時的に無効",
  "indexerSearch.skipReason.backedOff": "最近のエラーにより待機中",
  "indexerSearch.skipReason.backedOffUntil": "{{time}} まで待機中",
  "indexerSearch.skipReason.noTextSearch": "テキスト検索に対応していません",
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
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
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
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "リリースの詳細",
  "indexerSearch.detail.publishDate": "公開日",
  "indexerSearch.detail.releaseGroup": "リリースグループ",
  "indexerSearch.detail.openOnIndexer": "インデクサーで開く",
  "indexerSearch.detail.notAvailable": "情報なし",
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
  "grabDialog.client": "ダウンロードクライアント",
  "grabDialog.client.placeholder": "ダウンロードクライアントを選択",
  "grabDialog.client.none": "有効なダウンロードクライアントがありません。",
  "grabDialog.importPath": "インポート先パス",
  "grabDialog.importPath.clientDefault": "ダウンロードクライアントの既定値",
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

  // ── リクエストルール ──────────────────────────────────────────────
  "settings.requestRules": "リクエストルール",
  "settings.noRequestRulesFound": "リクエストルールはまだありません。",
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
  "settings.requestDecisionHeld": "保留",
  "search.keepFor": "保持期間",
  "search.keepForForever": "無期限",
  "search.keepForDays": "{{count}} 日",
  "search.keepForCustom": "日数を指定…",
  "search.keepForCustomLabel": "保持する日数",
  "search.keepForHelp":
    "Scryer がこのメディアを保持する期間です。期限が切れるとライフサイクルルールが削除することがあります。無期限は期限切れになりません。",
  // Title tags: the administrator-defined registry in Settings, the per-title
  // picker, the bulk pickers, and the catalog filter.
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
    "No tags are defined yet. An administrator defines them in Settings > Tags.",
  "title.bulkAddTags": "タグを追加",
  "title.bulkRemoveTags": "タグを外す",
  "title.catalogFilters.themes": "テーマ",
  "title.catalogFilters.selectThemes": "テーマを選択...",
  "title.catalogFilters.userTags": "タグ",
  "title.catalogFilters.selectUserTags": "タグを選択...",

  // Series-movie tags and the lifecycle tag actions (WP4). The long-form
  // sentences carry the English string where no translation is available yet,
  // the same way the WP3 block above does.
  "settings.titleTagSeriesMovieCount": "シリーズ映画",
  "settings.lifecycleActionAddTags": "タグを追加",
  "settings.lifecycleActionRemoveTags": "タグを削除",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "削除対象としてタグ付け",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    'Caution: this template deletes the title and its files. It matches anything carrying the "remove" tag, after a week\'s grace, so tagging a title by hand is the whole trigger and untagging it inside the week calls the deletion off. Define "remove" in Settings > Tags first.',
  "settings.lifecycleTemplateFlagForReviewTitle": "確認用にフラグ",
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
    "トラックに言語フィールドがないため、トラック名から推定しました。",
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
    "公開リストはまだありません。上に URL を貼り付けるか、下のカタログから選んでください。",
  "lists.table.list": "リスト",
  "lists.table.coverage": "カバー率",
  "lists.table.mode": "モード",
  "lists.table.lastSync": "最終同期",
  "lists.table.neverSynced": "未同期",
  "lists.catalog.heading": "リストを探す",
  "lists.catalog.providers": "リストプロバイダー",
  "lists.catalog.empty": "リストプロバイダーがインストールされていません。",
  "lists.catalog.follow": "フォロー",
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
  "lists.exclusions.addHeading": "タイトルを除外",
  "lists.exclusions.titleLabel": "タイトル",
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
  "settings.refLifecycleWatcherUserId": "Scryer ユーザーの ID。",
  "settings.refLifecycleWatchProgressUserId": "Scryer ユーザーの ID。",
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
  "lists.tab.personal": "個人",
  "lists.accounts.heading": "自分のアカウント",
  "lists.accounts.copy":
    "アカウントを接続して非公開リストやウォッチリストをフォローします。アカウントと個人リストは自分だけが閲覧できます。",
  "lists.accounts.connect": "接続",
  "lists.accounts.connected": "接続済み",
  "lists.accounts.reconnect": "再接続",
  "lists.accounts.waiting":
    "プロバイダーのウィンドウで認証を完了してください。承認は自動的に確認されます。",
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
  "episodeAssign.apply": "割り当て",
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
  "settings.refLifecycleFactsWatchedByAnyone":
    "接続済みメディアサーバーにアカウントを持つ誰かが、Scryer とのリンクの有無にかかわらず再生したかどうか。個人は特定しません",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "接続済みメディアサーバーにアカウントを持つ誰かが最後に再生した日時",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "有効なメディアサーバー上のいずれかのアカウントが再生した場合に true。アカウントが Scryer ユーザーにリンクされているかは問いません。シーズンと番組では放送済みのいずれかのエピソードが対象です。過去 48 時間以内の同期がすべての有効な接続のすべてのアカウントを読み取るまでは理由 audience_not_read で不明となり、視聴ファクトが不明な場合は通常の理由で不明になります。",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "いずれかのアカウントによる最新の再生の RFC3339 タイムスタンプ。誰も再生していない場合は理由 never_watched で値なし、再生に記録時刻がない場合は理由 play_time_missing(シーズンと番組では episode_play_time_missing)、すべてのアカウントが読み取られていない場合は audience_not_read で不明になります",
  "settings.lifecyclePreviewFacts": "ルールが読み取ったファクト",
  "uiText.mON": "監視",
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
  "qualityProfile.decidedBy": "判定したステップ: {{step}}",
  "qualityProfile.cutoffScore": "カットオフスコア",
  "qualityProfile.cutoffScoreInfo":
    "ディスク上のファイルがこのスコアに達すると、プロファイルはアップグレードの検索を停止します。カットオフスコアを使わない場合は空欄にします。",
  "qualityProfile.cutoffScorePlaceholder": "カットオフスコアなし",
  "qualityProfile.decisionStepDrag": "ドラッグして {{value}} を並べ替え",
  "qualityProfile.decisionStepMoveUp": "{{value}} を上へ移動",
  "qualityProfile.decisionStepMoveDown": "{{value}} を下へ移動",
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
  "tours.onboarding.search.title": "なんでも検索",
  "tours.onboarding.search.body":
    "タイトル、設定、操作をどこからでも探せます。⌘K または Ctrl+K でキーボードから検索を開けます。",
  "tours.onboarding.libraries.title": "ライブラリ",
  "tours.onboarding.libraries.body":
    "映画、シリーズ、アニメにはそれぞれライブラリがあり、持っているもの、足りないもの、取得中のものが分かります。",
  "tours.onboarding.discover.title": "見つけてリクエスト",
  "tours.onboarding.discover.body":
    "ライブラリに基づくおすすめを眺めてタイトルをリクエストし、各リクエストは「リクエスト」で確認できます。",
  "tours.onboarding.lists.title": "リスト",
  "tours.onboarding.lists.body":
    "Trakt や Plex のウォッチリストなどのリストをフォローできます。Scryer は同期を保ち、そのタイトルを追加またはリクエストします。",
  "tours.onboarding.activity.title": "アクティビティ",
  "tours.onboarding.activity.body":
    "ダウンロードとインポートの進行状況、そしてあなたの判断が必要なものが表示されます。",
  "tours.onboarding.indexers.title": "インデクサーとダウンロードクライアント",
  "tours.onboarding.indexers.body":
    "リリースを探すには少なくとも 1 つのインデクサーが、取得するにはダウンロードクライアントが必要です。ダウンロードクライアントはすぐ下にあります。",
  "tours.onboarding.indexers.action": "インデクサーを追加",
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
    "取得、インポート、対応が必要なことを、好きな場所で受け取れます。サービスはこの「プラグイン」パネルから追加します。Jellyfin / Silo、Plex、Emby もここにあります。「メディアサーバー」で接続済みでも、このパネルからそのサーバーのプラグインをインストールするまで、インポート後にサーバーは更新されません。",
  "tours.onboarding.plugins.title": "プラグイン",
  "tours.onboarding.plugins.body":
    "プラグインはインデクサー、ダウンロードクライアント、通知サービスを追加します。ここでインストールと更新ができます。",
  "tours.stepOf": "ステップ {{current}} / {{total}}",
  "tours.skip": "ツアーをスキップ",
  "tours.back": "戻る",
  "tours.next": "次へ",
  "tours.done": "完了",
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
};

export default ja;

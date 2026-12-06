import type { LocaleDictionary } from "../types";

const ru: LocaleDictionary = {
  "settings.defaultMonitorType": "Отслеживание новых тайтлов по умолчанию",
  "settings.defaultMonitorTypeHelp":
    "Начальный выбор при добавлении или запросе тайтла. Существующие тайтлы и подписки на списки не меняются.",
  "settings.libraryDefaultTitleTags": "Теги для новых тайтлов",
  "settings.libraryDefaultTitleTagsHelp":
    "Добавляются к каждому тайтлу, добавленному в эту библиотеку вручную, из списка или при одобрении запроса. Тайтлы, найденные сканированием библиотеки, и уже добавленные тайтлы не меняются.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Эта версия Prowlarr не поддерживается. Обновите Prowlarr до версии 2.0 или новее.",
  "error.reason.STANDBY_NOT_FOUND":
    "Этот сохранённый кандидат больше не существует.",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "Этот сохранённый кандидат больше недоступен. Обновите список и повторите попытку.",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "Сохранённый релиз не удалось поставить в очередь. Его можно попробовать снова.",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "Этот релиз находится в списке блокировки тайтла. Удалите его из списка блокировки, чтобы поставить в очередь.",
  "error.reason.STANDBY_ALREADY_ACTIVE":
    "Этот релиз уже находится в очереди загрузок.",
  "error.reason.STANDBY_TITLE_BUSY":
    "Для этого тайтла уже выполняется другой поиск или постановка в очередь. Повторите попытку после завершения.",
  "wanted.standby": "Резерв · {{count}}",
  "wanted.standbyTooltip":
    "Сохранённые кандидаты ({{count}}) будут опробованы, если текущая загрузка завершится неудачно.",
  "wanted.standbyScopeNote":
    "Считаются строки, привязанные к этой области; пакеты сезонов учитываются у опорного эпизода сезона.",
  "wanted.loadingStandby": "Загрузка сохранённых кандидатов…",
  "wanted.standbyCandidates": "Резервные кандидаты · {{count}}",
  "wanted.downloadStandby": "Скачать",
  "wanted.downloadStandbyLabel": "Скачать {{name}}",
  "wanted.standbyConflictTitle": "Загрузки уже выполняются",
  "wanted.standbyConflictDescription":
    "Поставить {{name}} в очередь рядом с этими загрузками или отменить их и поставить в очередь вместо них.",
  "wanted.standbyQueue": "В очередь",
  "wanted.standbyQueuedRefreshFailed":
    "Релиз поставлен в очередь, но список не удалось обновить. Обновите страницу, чтобы увидеть текущее состояние.",
  "wanted.standbyCancelAndQueue": "Отменить и поставить в очередь",
  "wanted.standbyQueuedCancelFailed":
    "Релиз поставлен в очередь, но конфликтующие загрузки ({{count}}) не удалось отменить, и они продолжают выполняться.",
  "wanted.standbyRank": "Место {{rank}}",
  "wanted.standbyIndexer": "Индексатор",
  "wanted.standbySize": "Размер",
  "wanted.standbySeeders": "Сиды",
  "wanted.standbyScore": "Баллы",
  "wanted.standbyAge": "Возраст",
  "wanted.seasonPack": "Пакет сезона",
  "wanted.noStandbyCandidates": "нет резервных кандидатов",
  "settings.oauthJellyfinCallbackCopied":
    "URL обратного вызова Jellyfin скопирован.",
  "settings.oauthClientIdCopied": "ID клиента OAuth скопирован.",
  "status.copyFailedSelected":
    "Не удалось скопировать. Текст выделен; нажмите Ctrl+C или ⌘C.",
  "status.copyFailed":
    "Не удалось скопировать: браузер запретил доступ к буферу обмена.",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "Не удалось проверить медиафайл, поэтому он не может заменить существующий файл библиотеки.",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "Этот плейлист или сопутствующий файл требует проверки, так как может зависеть от других файлов.",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "Не удалось прочитать медиафайл. Проверьте доступ к источнику и повторите попытку.",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "Структура медиафайла повреждена. Проверьте исходный файл перед импортом.",
  "error.reason.MEDIA_PROBE_ENCRYPTED":
    "Медиафайл зашифрован, и его не удалось проверить.",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "Этот файл помечен плохим для тайтла, поэтому он не импортирован.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "Не удалось проверить плохие файлы тайтла, поэтому импорт ждёт проверки.",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "Это заменило бы файл, помеченный плохим для тайтла, поэтому действие ждёт проверки.",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE":
    "Этот отчёт не подходит для выбранного действия.",
  "error.reason.MEDIA_RECYCLE_FAILED": "Не удалось удалить файл.",
  "error.reason.MEDIA_DETAILS_TOO_LONG":
    "Описание слишком длинное. Не более 4096 символов.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "Опишите проблему, если выбрана причина «Другое».",
  "error.reason.MEDIA_REASON_UNKNOWN": "Эта причина отчёта не распознана.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "У файла есть другие жёсткие ссылки, поэтому удаление его не освободит. Пометьте его плохим.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "Этот файл связан жёсткой ссылкой со своей копией в папке загрузки. Удалите оба имени или отмените.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "Удаление файла по отчёту не поддерживается на этой платформе. Пометьте его плохим.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "Этот элемент — файл, помеченный плохим для своего тайтла. Подтвердите, чтобы восстановить его и снять пометку.",

  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "Scryer не может подключиться к шлюзу метаданных, поскольку системные часы расходятся более чем на 5 минут. Синхронизируйте системные часы и перезапустите Scryer.",
  "httpRelease.refusal.detailsUnavailable":
    "Сведения об этом релизе больше недоступны. Повторите поиск, чтобы скачать его.",
  "httpRelease.refusal.live":
    "Этот релиз — прямая трансляция, её нельзя скачать.",
  "httpRelease.refusal.upcoming": "Этот релиз ещё не опубликован.",
  "httpRelease.refusal.removed": "Этот релиз удалён поставщиком.",
  "httpRelease.refusal.unsupportedTransport":
    "Этот релиз не предлагается в виде, который может получить HTTP-загрузчик.",
  "httpRelease.refusal.separateTracks":
    "Этот релиз предлагается только отдельными аудио- и видеодорожками, которые нельзя объединить.",
  "httpRelease.refusal.noMediaResource":
    "В этом релизе нет медиафайла для скачивания.",
  "httpRelease.refusal.noSubtitleResource":
    "Для этого релиза нет субтитров на нужном языке.",
  "titleDelete.refusal.selection": "Выберите названия без повторов.",
  "titleDelete.refusal.busy": "Удаление уже выполняется.",
  "titleDelete.refusal.preview":
    "Обновите и подтвердите предварительный просмотр удаления.",
  "titleDelete.refusal.confirmation":
    "Введите DELETE для подтверждения удаления.",
  "titleDelete.refusal.boundary":
    "Папка названия должна находиться внутри корня библиотеки, а не быть самим корнем.",
  "titleDelete.refusal.ownership":
    "Не удалось проверить принадлежность папки. Файлы сохранены.",
  "titleDelete.refusal.layout":
    "Папку или её содержимое нельзя безопасно удалить как одно название.",
  "titleDelete.refusal.unavailable":
    "Корень библиотеки недоступен. Восстановите доступ и обновите предварительный просмотр.",
  "titleDelete.refusal.outsideRoots":
    "Путь к файлу находится вне всех настроенных корней библиотеки. Исправьте корни библиотеки или папку тайтла и обновите предварительный просмотр.",
  "queue.attention.downloadPasswordRetry":
    "Повторная попытка ввода пароля для загрузки ожидает сверки. Удалите эту загрузку, если в клиенте больше нет задания.",
  "titleDelete.refusal.recycle":
    "Название удалено, но некоторые записи корзины не удалось очистить.",
  "titleDelete.refusal.retry":
    "Очистка каталога не удалась. Получите новый предварительный просмотр перед повтором.",
  "settings.downloadClientHttpDownloadDir": "Папка загрузок",
  "settings.downloadClientHttpDownloadDirHelp":
    "Куда записываются готовые файлы и их части (путь, как его видит Scryer). Очередь этого загрузчика хранится во вложенной папке .scryer-http.",
  "settings.downloadClientHttpMaxConcurrentDownloads": "Одновременные загрузки",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "Сколько релизов загружается одновременно (от 1 до 8).",
  "settings.downloadClientHttpMaxConnectionsPerHost": "Соединений на хост",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "Сколько загрузок могут одновременно получать данные с одного сервера (от 1 до 8).",
  "settings.downloadClientHttpBandwidthLimit": "Ограничение скорости (КиБ/с)",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "Ограничивает загрузку на этот компьютер; общее для всех загрузок этого клиента. Пусто или 0 — без ограничения.",
  "settings.downloadClientTorboxApiKey": "API-токен",
  "settings.downloadClientTorboxApiKeyHelp": "API-токен учётной записи TorBox.",
  "settings.downloadClientTorboxCachedOnly": "Только из кэша",
  "settings.downloadClientTorboxCachedOnlyHelp":
    "Отклонять загрузки, которых ещё нет в кэше TorBox.",
  "httpRelease.refusal.filePathInvalid":
    "У файла этой загрузки путь, который нельзя сохранить в её папке загрузки.",
  "httpRelease.refusal.tooManyFiles":
    "В этой загрузке больше файлов, чем может содержать одна загрузка.",
  "httpRelease.refusal.linkKeyInvalid":
    "У файла этой загрузки нет пригодной ссылки.",
  "httpRelease.refusal.linkSourceUnavailable":
    "Файлу этой загрузки нужна ссылка, которую этот загрузчик не может получить.",
  "httpRelease.refusal.linkRefused":
    "Сервер раз за разом отклонял ссылки на загрузку файла.",
  "httpRelease.refusal.linkUnavailable":
    "Для файла так и не появилась ссылка на загрузку.",
  "httpRelease.refusal.diskFull":
    "Во время загрузки файла на диске закончилось место.",
  "error.reason.TORBOX_TOKEN_REJECTED": "TorBox отклонил API-токен.",
  "error.reason.TORBOX_PLAN_RESTRICTED":
    "Тариф TorBox не включает эту функцию.",
  "error.reason.TORBOX_ACTIVE_LIMIT":
    "Учётная запись TorBox достигла предела активных загрузок.",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "Учётная запись TorBox находится в периоде ожидания и пока не принимает новые загрузки.",
  "error.reason.TORBOX_MONTHLY_LIMIT":
    "Учётная запись TorBox достигла месячного предела загрузок.",
  "error.reason.TORBOX_HOURLY_LIMIT":
    "Достигнут почасовой предел новых загрузок TorBox.",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "Эта загрузка больше, чем позволяет тариф TorBox.",
  "error.reason.TORBOX_NOT_CACHED":
    "Этой загрузки нет в кэше TorBox, а этот клиент принимает только загрузки из кэша.",
  "error.reason.TORBOX_INVALID_TORRENT": "TorBox не смог прочитать торрент.",
  "error.reason.TORBOX_INVALID_NZB": "Не удалось прочитать NZB.",
  "error.reason.TORBOX_DUPLICATE_ITEM":
    "Эта загрузка уже есть в учётной записи TorBox.",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "У TorBox нет этого элемента.",
  "error.reason.TORBOX_LINK_OFFLINE": "Ссылка на загрузку TorBox недоступна.",
  "error.reason.TORBOX_RATE_LIMITED":
    "TorBox ограничивает частоту приёма запросов.",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox недоступен.",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox пометил файл этой загрузки как заражённый.",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox предлагает файл этой загрузки только в виде zip-архива.",
  "error.reason.TORBOX_NO_VIDEO_FILE": "В этой загрузке TorBox нет видеофайла.",
  "error.reason.TORBOX_REMOTE_FAILED":
    "TorBox сообщает, что эта загрузка завершилась ошибкой.",
  "error.reason.TORBOX_ITEM_MISSING": "У TorBox больше нет этой загрузки.",
  "error.reason.TORBOX_STALLED": "Эта загрузка остановилась на TorBox.",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "Имена файлов этой загрузки TorBox нельзя сохранить в этой системе.",
  "error.reason.TORBOX_SOURCE_MISSING":
    "У этого релиза нет magnet-ссылки, торрент-файла или NZB для отправки в TorBox.",
  "error.reason.TORBOX_ACTION_UNSUPPORTED":
    "TorBox не поддерживает это действие для этой загрузки.",
  "error.reason.TORBOX_JOB_NOT_FOUND":
    "У этого клиента TorBox нет такой загрузки.",
  "error.reason.TORBOX_TOKEN_REQUIRED": "У клиента TorBox нет API-токена.",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "В аккаунте TorBox больше элементов, чем Scryer проверяет для новой загрузки. Удалите часть элементов в TorBox.",
  "settings.publicUrlTitle": "Публичный URL",
  "settings.publicUrlHelp":
    "Адрес, по которому люди и сервисы обращаются к Scryer, например https://scryer.example.com. Привязка аккаунтов и OAuth применяют изменение сразу, а ключи доступа — после перезапуска Scryer.",
  "settings.publicUrlLabel": "Публичный URL",
  "settings.publicUrlEnvironmentLocked":
    "Задан через SCRYER_PUBLIC_URL. Чтобы изменить его, измените переменную окружения.",
  "settings.publicUrlInvalid":
    "Настроенный публичный URL недействителен и не используется: {{error}}",
  "settings.publicUrlError.invalid_url":
    "Введите абсолютный URL с http или https, например https://scryer.example.com.",
  "settings.publicUrlError.wildcard_host":
    "Публичный URL должен указывать один хост, а не шаблон.",
  "settings.publicUrlError.credentials":
    "Публичный URL не должен содержать имя пользователя или пароль.",
  "settings.publicUrlError.query_or_fragment":
    "Публичный URL не должен содержать строку запроса или фрагмент.",
  "settings.publicUrlError.path_not_allowed":
    "Scryer обслуживается из корня, поэтому публичный URL не должен содержать путь.",
  "settings.publicUrlError.path_mismatch":
    "Путь публичного URL должен быть пустым или совпадать с базовым путём Scryer.",
  "settings.publicUrlError.environment_locked":
    "Публичный URL задан через SCRYER_PUBLIC_URL и не может быть изменён здесь.",
  "settings.publicUrlError.save_and_reset":
    "Сохраните публичный URL или очистите его, но не одновременно.",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "После этого изменения зарегистрированные ключи доступа перестанут работать. Подтвердите, чтобы сохранить.",
  "settings.publicUrlPasskeyRestart":
    "Ключи доступа учитывают изменение публичного URL после перезапуска Scryer.",
  "settings.publicUrlClear": "Очистить публичный URL",
  "settings.publicUrlSaved": "Публичный URL сохранён.",
  "settings.publicUrlLoadError": "Не удалось загрузить публичный URL.",
  "settings.publicUrlSaveError": "Не удалось сохранить публичный URL.",
  "settings.publicUrlEffectiveValues": "Действующие значения",
  "settings.publicUrlColumnSetting": "Параметр",
  "settings.publicUrlColumnValue": "Значение",
  "settings.publicUrlColumnSource": "Источник",
  "settings.publicUrlEffective": "Публичный URL",
  "settings.publicUrlBasePath": "Базовый путь",
  "settings.publicUrlBindAddress": "Адрес привязки",
  "settings.publicUrlTrustedProxies": "Доверенные прокси",
  "settings.publicUrlPasskeyRpId": "ID проверяющей стороны ключей доступа",
  "settings.publicUrlPasskeyRpOrigin": "Источник ключей доступа",
  "settings.publicUrlNotSet": "Не задано",
  "settings.publicUrlSourceEnvironment": "Окружение",
  "settings.publicUrlSourceSettings": "Сохранённые настройки",
  "settings.publicUrlSourceDefault": "По умолчанию",
  "settings.publicUrlSourcePublicUrl": "Публичный URL",
  "settings.publicUrlPasskeyWarningTitle":
    "Существующие ключи доступа перестанут работать",
  "settings.publicUrlPasskeyWarningChanged":
    "Ключи доступа зарегистрированы для {{rpId}}. После следующего перезапуска ключи доступа перейдут на {{nextRpId}}, и ни один существующий ключ больше не позволит войти.",
  "settings.publicUrlPasskeyWarningDisabled":
    "Ключи доступа зарегистрированы для {{rpId}}. Этот публичный URL не поддерживает ключи доступа (нужно доменное имя с https или localhost), поэтому после следующего перезапуска ключи доступа отключатся, и ни один существующий ключ больше не позволит войти.",
  "settings.publicUrlPasskeyWarningCounts":
    "Ключи доступа есть у {{users}} пользователей. У {{passkeyOnly}} из них нет приложения-аутентификатора в качестве второго фактора, и они потеряют доступ: войти не получится, пока их факторы не будут сброшены.",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryer не удалось подсчитать зарегистрированные ключи доступа; считайте, что часть пользователей потеряет доступ.",
  "settings.publicUrlPasskeyWarningRecovery":
    "Чтобы восстановить доступ, администратор, который ещё может войти, может открыть «{{users}}» и выполнить «{{reset}}» для каждого заблокированного пользователя; либо верните прежний публичный URL и перезапустите Scryer; либо запустите Scryer с SCRYER_RECOVERY_ADMIN_PASSWORD, чтобы войти как администратор восстановления.",
  "settings.publicUrlPasskeyWarningConfirm": "Всё равно сохранить",
  "scoring.mandatoryRejection": "Обязательное требование не выполнено",
  "scoring.finalScoreRejection": "Итоговая оценка отклонена",
  "label.ready": "Готово",
  "label.search": "Поиск",
  "label.autoSearch": "Автопоиск",
  "label.interactiveSearch": "Интерактивный поиск",
  "label.interactive": "Интерактивный",
  "label.searching": "Поиск...",
  "help.autoSearchTooltip":
    "Автоматически выполнить поиск и добавить в очередь последний подходящий релиз для этого элемента.",
  "help.interactiveSearchTooltip":
    "Выполнить поиск для этого элемента и открыть окно выбора релиза, чтобы добавить его в очередь.",
  "series.searchSeason": "Искать сезонный пакет",
  "help.seasonSearchTooltip":
    "Искать сезонный пакет для этого сезона в индексаторах.",
  "label.refresh": "Обновить",
  "label.loadMore": "Загрузить ещё",
  "label.refreshing": "Обновление…",
  "label.save": "Сохранить",
  "label.saving": "Сохранение…",
  "label.loading": "Загрузка…",
  "label.moveUp": "Переместить вверх",
  "label.moveDown": "Переместить вниз",
  "label.update": "Обновить",
  "label.name": "Имя",
  "label.load": "Загрузить",
  "label.edit": "Редактировать",
  "label.delete": "Удалить",
  "label.actions": "Действия",
  "label.create": "Создать",
  "label.cancel": "Отмена",
  "folderBrowser.selectPath": "Выбрать путь",
  "folderBrowser.go": "Перейти",
  "folderBrowser.descriptionFileOrFolder":
    "Просмотрите пути на хосте Scryer и выберите файл или папку.",
  "folderBrowser.descriptionFile":
    "Просмотрите пути на хосте Scryer и выберите файл.",
  "folderBrowser.descriptionFolder":
    "Просмотрите пути на хосте Scryer и выберите папку.",
  "folderBrowser.loading": "Загрузка папок",
  "folderBrowser.emptyFilesAndFolders": "Нет файлов или вложенных каталогов",
  "folderBrowser.emptyFolders": "Нет вложенных каталогов",
  "folderBrowser.error": "Не удалось открыть путь.",
  "folderBrowser.browseRoot": "Просмотреть /",
  "folderBrowser.selectFolder": "Выбрать папку",
  "folderBrowser.newFolder": "Новая папка",
  "folderBrowser.newFolderName": "Имя папки",
  "folderBrowser.create": "Создать",
  "folderBrowser.newFolderFailed": "Не удалось создать папку.",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED": "Введите имя папки.",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "Это имя зарезервировано и не может использоваться для папки.",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    'Имя папки не может содержать / \\ : * ? " < > | или управляющие символы.',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT":
    "Имя папки не может заканчиваться точкой.",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "Имя папки не может начинаться с точки, иначе папка будет скрытой.",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG":
    "Это имя слишком длинное для этого диска.",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "Этот диск не принимает такое имя. Попробуйте более простое.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE":
    "Выберите абсолютный путь к папке.",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "Текущая папка больше не существует или недоступна.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "Текущий путь указывает на файл, а не на папку.",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "Здесь уже есть файл или папка с таким именем. Некоторые диски не различают заглавные и строчные буквы.",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "У Scryer нет прав на создание папок здесь. Проверьте права на папку для пользователя, от имени которого работает Scryer (PUID и PGID в Docker).",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "Этот диск доступен только для чтения. Если Scryer работает в Docker, проверьте, что том не смонтирован только для чтения (:ro).",
  "error.reason.FOLDER_CREATE_DISK_FULL":
    "Диск заполнен или исчерпана квота хранилища.",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "В этой папке уже столько подпапок, сколько допускает её диск.",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED":
    "В этом месте нельзя создавать папки.",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "Диск или сетевая папка не отвечает. Проверьте, что они подключены и смонтированы.",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer не удалось создать папку. Подробности в журнале сервера.",
  "label.discard": "Отменить изменения",
  "label.clear": "Очистить",
  "label.add": "Добавить",
  "label.remove": "Удалить",
  "label.yes": "Да",
  "label.no": "Нет",
  "label.filter": "Фильтр",
  "label.filters": "Фильтры",
  "label.enabled": "Включено",
  "label.disabled": "Отключено",
  "label.createEnabled": "Создать включённым",
  "label.createDisabled": "Создать отключённым",
  "unit.seconds": "секунды",
  "label.enable": "Включить",
  "label.disable": "Отключить",
  "label.version": "Версия",
  "label.type": "Тип",
  "label.title": "Название",
  "label.status": "Статус",
  "label.testConnection": "Проверить соединение",
  "external.openOn": "Открыть на {{site}}",
  "label.unknown": "Неизвестно",
  "label.unchanged": "Без изменений",
  "label.deleting": "Удаление…",
  "label.default": "по умолчанию",
  "label.language": "Язык",
  "label.movies": "Фильмы",
  "label.series": "Сериалы",
  "label.anime": "Аниме",
  "label.unknownType": "неизвестный тип",
  "label.yearUnknown": "год неизвестен",
  "label.noArt": "нет изображения",
  "label.none": "Нет",
  "nav.movies": "Фильмы",
  "nav.series": "Сериалы",
  "nav.anime": "Аниме",
  "nav.discovery": "Обзор",
  "nav.activity": "Активность",
  "nav.calendar": "Календарь",
  "nav.settings": "Настройки",
  "nav.library": "Библиотека",
  "nav.catalog": "Каталог",
  "nav.import": "Импорт",
  "nav.logs": "Журналы",
  "nav.serviceLogs": "Журналы служб",
  "nav.auditLogs": "Журналы аудита",
  "nav.users": "Пользователи",
  "nav.securityAccess": "Безопасность и доступ",
  "nav.mobileTitle": "Навигация Scryer",
  "nav.mobileDescription": "Основная навигация Scryer",
  "nav.mobileTrigger": "Открыть навигацию",
  "nav.group.catalogs": "Каталоги",
  "nav.group.discover": "Обзор",
  "nav.group.requests": "Запросы",
  "nav.group.automation": "Автоматизация",
  "nav.group.integrations": "Интеграции",
  "nav.group.system": "Система",
  "nav.group.more": "Дополнительно",
  "discovery.failedToLoad": "Не удалось загрузить раздел рекомендаций",
  "discovery.featured": "Рекомендуемое",
  "discovery.add": "Добавить",
  "discovery.request": "Запросить",
  "discovery.requested": "Запрошено",
  "discovery.openFilters": "Открыть фильтры",
  "discovery.closeFilters": "Закрыть фильтры",
  "discovery.filters": "Фильтры",
  "discovery.contentType": "Тип контента",
  "discovery.type.movies": "Фильмы",
  "discovery.type.series": "Сериалы",
  "discovery.type.anime": "Аниме",
  "discovery.genres": "Жанры",
  "discovery.selectGenres": "Выберите жанры...",
  "discovery.tags": "Теги",
  "discovery.selectTags": "Выберите теги...",
  "discovery.emptyTitle": "Пока нет рекомендаций",
  "discovery.emptyDescription":
    "После синхронизации здесь появятся рекомендации.",
  "discovery.clearAll": "Очистить всё",
  "discovery.releaseYear": "Год выпуска",
  "discovery.studio": "Студия",
  "discovery.section.newOnStreaming": "Новинки стриминговых сервисов",
  "discovery.section.newOnPhysical": "Новинки на Blu-ray",
  "discovery.section.allTimeFavorites": "Любимые за всё время",
  "discovery.section.rightNow": "Прямо сейчас",
  "discovery.section.fromYourTaste": "На основе ваших предпочтений",
  "discovery.section.fromYourWatchlist": "Из вашего списка «Буду смотреть»",
  "discovery.section.almostComplete": "Почти завершено",
  "discovery.section.nextAnimeSeason": "Следующий сезон аниме",
  "discovery.section.popularInAnime": "Популярное в аниме",
  "discovery.section.thisSeasonInAnime": "Аниме текущего сезона",
  "discovery.section.comingSoonMovies": "Скоро выйдут: фильмы",
  "discovery.section.comingSoonSeries": "Скоро выйдут: сериалы",
  "discovery.section.topRatedForYou": "Лучшее для вас",
  "discovery.section.topRated": "С высоким рейтингом",
  "discovery.section.recommended": "Рекомендуемое",
  "discovery.notInterested": "Не интересует",
  "discovery.hiddenTitles": "Скрытые произведения",
  "discovery.showHidden": "Показать скрытые",
  "discovery.updatePending": "Ожидается обновление",
  "discovery.updatePendingHint":
    "Изменения в библиотеке появятся после следующей синхронизации.",
  "settings.profile": "Профиль",
  "settings.general": "Общие",
  "settings.backups": "Резервные копии",
  "settings.securityLoginSettings": "Настройки входа",
  "settings.securityMcpEnabled": "Разрешить MCP-сервер",
  "settings.securityMcpEnabledHelp":
    "Позволяет агентам для программирования использовать навыки Scryer через MCP по адресу /mcp с ключом API. Если выключено, каждый запрос MCP отклоняется; ключи API продолжают работать с GraphQL API.",
  "settings.securityMcpEnvOverride":
    "Задана переменная SCRYER_MCP_ENABLED, и она определяет, отвечает ли MCP-сервер. Сохранённый выбор применится после удаления переменной.",
  "settings.securityLocalTrust": "Доверие к локальной сети",
  "settings.securityLocalTrustHelp":
    "Открытый режим администратора и пропуск входа для локальных IP-адресов доверяют запросу по адресу, с которого он пришёл. Эти параметры сужают это доверие.",
  "settings.securityLocalTrustProxyWarning":
    "Небезопасно за обратным прокси, который не передаёт адреса клиентов. Тогда каждый запрос приходит с локального адреса прокси и обходит вход.",
  "settings.securityAuthlessProxyWarning":
    "Без входа Scryer пускает любого, кто обращается с локального адреса. За обратным прокси, который не передаёт адреса клиентов, каждый посетитель приходит с локального адреса прокси и получает полный доступ.",
  "settings.securityRestrictLocalTrustToProxies":
    "Доверять переданным адресам только от доверенных прокси",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "Если включено, доверенный прокси из списка считается локальным, только когда передаёт локальный адрес клиента, а заголовкам переадресации от других отправителей не доверяют. Локальные клиенты, подключающиеся напрямую, по-прежнему считаются локальными. Нужен хотя бы один доверенный прокси.",
  "settings.securityLocalTrustAllowedHosts": "Разрешённые имена хостов",
  "settings.securityLocalTrustAllowedHostsHelp":
    "Запросы, которым доверяют по адресу, должны указывать IP-адрес, localhost, хост публичного URL или одно из этих имён. Это блокирует DNS rebinding. По одному имени на строку; оставьте пустым, чтобы отключить проверку.",
  "settings.securityPasswordMinLength": "Минимальная длина пароля",
  "settings.securitySessionDuration": "Вход действителен",
  "settings.securitySessionDurationInvalid":
    "Длительность сеанса должна быть целым числом от 1 до 365 дней.",
  "settings.securityPasswordMinLengthInvalid":
    "Минимальная длина пароля должна быть не менее {{min}}.",
  "settings.openMediaServers": "Открыть медиасерверы",
  "settings.securitySkipLocalIps": "Пропускать локальные IP-адреса",
  "settings.securitySkipLocalIpsHelp":
    "Если параметр включён, пользователи из диапазонов 10.0.0.0/8, 172.16.0.0/12 и 192.168.0.0/16 смогут получать доступ к Scryer без входа в систему.",
  "settings.securityMfaConfigStepUp":
    "Требовать MFA для изменения конфигурации",
  "settings.securityMfaConfigStepUpHelp":
    "Если параметр включён, изменение системных настроек и конфигурации компонентов потребует недавнего подтверждения MFA.",
  "settings.securityMfaPasswordLogin": "Требовать MFA при входе по паролю",
  "settings.securityMfaPasswordLoginHelp":
    "Если параметр включён, для входа в Scryer по имени пользователя и паролю потребуется одноразовый код. Использование ключей доступа не изменится.",
  "settings.securityTotpJellyfinLogin":
    "Требовать MFA для входа через Jellyfin",
  "settings.securityTotpJellyfinLoginHelp":
    "Если параметр включён, вход через передачу пароля Jellyfin потребует MFA-код пользователя Scryer.",
  "settings.securitySavedPreference": "Сохранённый параметр",
  "settings.securityEffectiveMode": "Текущий режим работы",
  "settings.securityOverrideTitle": "Переопределение конфигурации активно",
  "settings.securityOverrideDescription":
    "Конфигурация окружения в настоящее время переопределяет сохранённый параметр. Измените конфигурацию развёртывания и перезапустите Scryer, чтобы применить другой режим работы.",
  "settings.securityOverrideReason": "Источник переопределения: {{override}}",
  "settings.securityModeEnabled": "Вход через форму включён",
  "settings.securityModeDisabled": "Открытый режим администратора",
  "settings.securityConfirmTitle": "Включить вход через форму?",
  "settings.securityConfirmDescription":
    "Введите пароль, прежде чем Scryer начнёт требовать вход в систему.",
  "settings.securityConfirmPassword": "Пароль",
  "settings.securityConfirmAction": "Включить",
  "settings.securityDisableConfirmTitle": "Отключить вход через форму?",
  "settings.securityDisableConfirmDescription":
    "После перезагрузки Scryer вернётся в открытый режим администратора.",
  "settings.securityDisableConfirmAction": "Отключить",
  "settings.securityCredentialsInvalid": "Неверный пароль.",
  "settings.securityCredentialsInsufficient":
    "У этой учётной записи нет прав на управление настройками.",
  "settings.mfaStepUpTitle": "Подтвердите доступ к настройкам",
  "settings.mfaStepUpDescription":
    "Введите код из приложения-аутентификатора перед просмотром или изменением настроек конфигурации.",
  "settings.mfaStepUpSubmit": "Продолжить",
  "settings.mfaStepUpVerifying": "Проверка...",
  "settings.mfaStepUpVerified": "Доступ к настройкам подтверждён.",
  "settings.mfaStepUpFailed": "Не удалось проверить код. Попробуйте ещё раз.",
  "settings.mfaStepUpRequiredAgain":
    "Срок действия подтверждения доступа к настройкам истёк. Введите новый код из приложения-аутентификатора, чтобы продолжить.",
  "settings.mfaStepUpPolicyLoadFailed":
    "Не удалось загрузить статус проверки доступа к настройкам.",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "Повторите попытку перед просмотром или изменением настроек конфигурации.",
  "settings.mfaStepUpPolicyRetry": "Повторить",
  "settings.securityEnabledSuccess": "Вход через форму включён.",
  "settings.securityDisabledSuccess":
    "Вход через форму отключён. Выполняется переход в открытый режим администратора…",
  "settings.securityPreferenceSaved": "Параметры безопасности сохранены.",
  "settings.securityLoadFailed": "Не удалось загрузить настройки безопасности.",
  "settings.securitySaveFailed": "Не удалось сохранить настройки безопасности.",
  "settings.externalAuthLoginEnabled": "Вход включён",
  "settings.mediaServerLoginRequiresFormLogin":
    "Включите вход через форму перед активацией входа через медиасервер.",
  "settings.openSecuritySettings": "Открыть настройки безопасности",
  "settings.externalAuthLinkingEnabled": "Связывание включено",
  "settings.externalAccountInvites": "Приглашения для внешних учётных записей",
  "settings.externalAccountInviteRequired":
    "Выберите пользователя и учётную запись медиасервера.",
  "settings.externalAccountInviteCreated":
    "Приглашение для внешней учётной записи создано.",
  "settings.externalAccountInviteFailed":
    "Не удалось создать приглашение для внешней учётной записи.",
  "settings.mediaServerUser": "Пользователь медиасервера",
  "settings.mediaServerUserSearchPlaceholder":
    "Поиск пользователей медиасервера",
  "settings.mediaServerUserSearchFailed":
    "Ошибка поиска пользователей медиасервера.",
  "settings.mediaServerUserPickerEmpty":
    "Пользователи медиасервера не найдены.",
  "settings.mediaServerUserPickerServerEmpty":
    "На этом сервере пользователи не найдены.",
  "settings.previousExternalAccountInvites": "Предыдущие приглашения",
  "settings.noExternalAccountInvites":
    "Приглашений для внешних учётных записей пока нет.",
  "settings.externalAccountInviteStatusDisabled": "Отключено",
  "settings.externalAccountInviteStatusLoggedIn": "Выполнен вход",
  "settings.externalAccountInviteStatusPending": "Ожидание",
  "settings.externalAccountInviteStatusActive": "Активно",
  "settings.externalAccountInviteProviderUser": "Пользователь поставщика",
  "settings.externalAccountInviteCreatedAt": "Создано",
  "settings.externalAccountInviteLastLogin": "Последний вход",
  "settings.provider": "Поставщик",
  "settings.createInvite": "Создать приглашение",
  "settings.users": "Пользователи",
  "settings.indexers": "Индексаторы",
  "settings.indexerSearch": "Поиск по индексаторам",
  "settings.proxyUsername": "Имя пользователя",
  "settings.proxyPassword": "Пароль",
  "settings.proxyCredentialsStored": "Учётные данные заданы",
  "settings.proxyCredentialUnchanged": "Без изменений",
  "settings.proxyClearCredentials": "Удалить сохранённые учётные данные",
  "settings.proxyCredentialsHelp":
    "Учётные данные хранятся в зашифрованном виде и больше не показываются. Оставьте оба поля пустыми, если прокси их не требует.",
  "settings.proxyCredentialsStoredHelp":
    "Для этого прокси сохранены учётные данные. Оставьте поля пустыми, чтобы сохранить их, или введите новые значения для замены.",
  "settings.proxyRemoteDns": "Разрешать DNS на прокси",
  "settings.proxyRemoteDnsHelp":
    "Разрешение DNS на прокси — это поведение socks5h: имена узлов назначения разрешает прокси, а не эта машина.",
  "settings.proxies": "Прокси",
  "settings.proxiesHelp":
    "Прокси передают трафик тех индексаторов и клиентов загрузки, которым они назначены. Решатель отвечает на браузерные проверки, обычный прокси — это узел HTTP или SOCKS, а туннель поднимает собственный транспорт.",
  "settings.proxyFamilySolver": "Решатель",
  "settings.proxyFamilyStandard": "Обычные",
  "settings.proxyFamilyTunnel": "Туннель",
  "settings.proxyFamilyOther": "Прочее",
  "settings.proxyHealth": "Состояние",
  "settings.proxyLastError": "Последняя ошибка",
  "settings.proxyHealthHealthy": "Исправен",
  "settings.proxyHealthUnhealthy": "Неисправен",
  "settings.proxyEmpty": "Прокси не настроены.",
  "settings.proxyTest": "Проверить",
  "settings.proxyTimeout": "Тайм-аут",
  "settings.proxyCreateNew": "Подключить прокси",
  "settings.proxyCreate": "Создать прокси",
  "settings.proxyUpdate": "Обновить прокси",
  "settings.proxyDeleteConfirmDescription": "Удалить прокси {{name}}?",
  "settings.proxyValidation": "Требуются имя и базовый URL.",
  "settings.proxyEndpoint": "Конечная точка",
  "settings.proxyEndpointHelp":
    "ssh://хост:порт. Если порт не указан, используется 22.",
  "settings.proxyAssignment": "Прокси",
  "settings.proxyDirect": "Напрямую (без прокси)",
  "settings.proxyMissing": "Прокси не найден",
  "settings.proxyMissingHelp": "Назначенный прокси не найден.",
  "settings.proxyDisabledHelp": "Назначенный прокси отключён.",
  "settings.proxyDisabledSuffix": "(отключён)",
  "settings.proxyClearPassword": "Удалить сохранённый пароль",
  "settings.proxyTunnelAuthHelp":
    "Для SSH нужны имя пользователя и закрытый ключ Ed25519 или ML-DSA. Аутентификация по паролю не поддерживается.",
  "settings.proxyPrivateKey": "Закрытый ключ",
  "settings.proxyPrivateKeyHelp":
    "поддерживаются закрытые ключи Ed25519 и ML-DSA (ssh-mldsa44-ed25519); создайте ключ командой `ssh-keygen -t mldsa44-ed25519` (OpenSSH 10.6 или новее) или `ssh-keygen -t ed25519` и вставьте закрытый ключ в формате OpenSSH",
  "settings.proxyPrivateKeyStored": "Закрытый ключ задан",
  "settings.proxyPrivateKeyUnchanged":
    "Закрытый ключ сохранён. Вставьте новый, чтобы заменить его.",
  "settings.proxyClearPrivateKey": "Удалить сохранённый закрытый ключ",
  "settings.proxyPrivateKeyPassphrase": "Пароль ключа",
  "settings.proxyPrivateKeyPassphraseHelp":
    "Нужен, только если закрытый ключ защищён паролем.",
  "settings.proxyHostKey": "Ключ хоста",
  "settings.proxyHostKeyPinnedAt": "Закреплён {{time}}.",
  "settings.proxyHostKeyUnpinned":
    "Ещё не закреплён. Первое успешное подключение закрепит ключ хоста сервера.",
  "settings.proxyHostKeyReset": "Сбросить ключ хоста",
  "settings.proxyHostKeyResetDescription":
    "Забыть закреплённый ключ хоста. Следующее подключение доверится ключу, который предложит сервер, и закрепит его, поэтому делайте это, только если знаете, что ключ сервера действительно изменился.",
  "settings.proxyValidationTunnelUsername": "Туннелю нужно имя пользователя.",
  "settings.proxyValidationTunnelAuth":
    "Для SSH-туннеля нужен закрытый ключ Ed25519 или ML-DSA.",
  "settings.downloadClientProxyHelp":
    "Назначить можно прокси любого вида. Решатель проверок не влияет на встроенный клиент, запросы которого отправляет не плагин.",
  "status.proxyCreated": "Прокси создан.",
  "status.proxyUpdated": "Прокси обновлён.",
  "status.proxyDeleted": "Прокси {{name}} удалён.",
  "status.proxyTestPassed": "Проверка прокси пройдена.",
  "status.proxyTestFailed": "Проверка прокси не пройдена.",
  "status.editingProxy": "Редактирование прокси {{name}}.",
  "status.proxyHostKeyReset":
    "Ключ хоста для {{name}} сброшен. Следующее подключение закрепит его заново.",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://хост:порт. Если порт не указан, используется 51820.",
  "settings.proxyPrivateKeyHelpWireguard":
    "Ключи WireGuard — это 32 байта в base64, ровно в том виде, в каком их печатает `wg genkey` (44 символа, оканчивающиеся на `=`)",
  "settings.proxyPeerPublicKey": "Открытый ключ узла",
  "settings.proxyPeerPublicKeyHelp":
    "Строка `PublicKey` из раздела `[Peer]` на сервере. Открытый ключ не является секретом, поэтому показывается целиком.",
  "settings.proxyPresharedKey": "Общий ключ",
  "settings.proxyPresharedKeyHelp":
    "Необязательно. Строка `PresharedKey`, если сервер её использует.",
  "settings.proxyPresharedKeyStored": "Общий ключ задан",
  "settings.proxyPresharedKeyUnchanged":
    "Общий ключ сохранён. Вставьте новый, чтобы заменить его.",
  "settings.proxyClearPresharedKey": "Удалить сохранённый общий ключ",
  "settings.proxyTunnelAddresses": "Адреса",
  "settings.proxyTunnelAddressesHelp":
    "Строка `Address` из раздела `[Interface]`, например 10.6.0.2/32. По одному в строке или через запятую.",
  "settings.proxyTunnelDnsServers": "DNS-серверы",
  "settings.proxyTunnelDnsServersHelp":
    "Необязательные резолверы, доступные через туннель: по одному в строке или через запятую. Без них к назначению придётся обращаться по IP.",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "Необязательно, от {{min}} до {{max}}. Оставьте пустым, чтобы использовать значение по умолчанию {{default}}.",
  "settings.proxyTunnelKeepalive": "Поддержание соединения (Keepalive)",
  "settings.proxyTunnelKeepaliveHelp":
    "Необязательно, в секундах. Оставьте пустым, чтобы использовать значение по умолчанию {{default}}, или укажите 0, чтобы отключить keepalive.",
  "settings.proxyTunnelPublicKey": "Открытый ключ этого туннеля",
  "settings.proxyTunnelPublicKeyHelp":
    "Вставьте это в раздел `[Peer]` на сервере как строку `PublicKey`.",
  "settings.proxyTunnelPublicKeyPending":
    "Появится после сохранения закрытого ключа.",
  "settings.proxyTunnelPublicKeyCopy": "Копировать",
  "settings.proxyImportConfig": "Импорт конфигурации WireGuard",
  "settings.proxyImportConfigHelp":
    "Вставьте всю конфигурацию, которую дал вам VPN-провайдер, или выберите файл .conf — поля ниже будут заполнены из неё. Каждое поле также принимает одну вставленную строку.",
  "settings.proxyImportConfigApply": "Заполнить форму",
  "settings.proxyImportConfigFile": "Выбрать файл",
  "status.proxyImportConfigFilled":
    "Форма заполнена из конфигурации WireGuard.",
  "status.proxyImportConfigUnreadable":
    "Это не похоже на конфигурацию WireGuard.",
  "status.proxyImportConfigFirstPeer":
    "В ней {{count}} пиров; импортирован только первый.",
  "status.proxyImportConfigIgnored":
    "{{keys}} проигнорировано: туннельный прокси это не использует.",
  "settings.proxyValidationWireguardPrivateKey":
    "WireGuard требует закрытый ключ.",
  "settings.proxyValidationWireguardPeerPublicKey":
    "WireGuard требует открытый ключ узла.",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard требует хотя бы один адрес интерфейса, например 10.6.0.2/32.",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}} не похож на ключ WireGuard: это 32 байта в base64, ровно в том виде, в каком их печатает `wg genkey` (44 символа, оканчивающиеся на `=`).",
  "settings.proxyValidationWireguardMtu":
    "MTU туннеля должен быть от {{min}} до {{max}}.",
  "settings.proxyValidationWireguardKeepalive":
    "Keepalive — целое число секунд; 0 отключает его.",
  "status.proxyTunnelPublicKeyCopied": "Открытый ключ скопирован.",
  "settings.qualityProfiles": "Профили качества",
  "settings.downloadClients": "Клиенты загрузки",
  "settings.mediaServers": "Медиасерверы",
  "settings.downloadClientRouting": "Маршрутизация клиентов загрузки",
  "settings.moviesSettings": "Настройки фильмов",
  "settings.seriesSettings": "Настройки сериалов",
  "settings.animeSettings": "Настройки аниме",
  "facetSettings.general": "Общие",
  "facetSettings.quality": "Качество",
  "facetSettings.renaming": "Переименование",
  "facetSettings.routing": "Маршрутизация",
  "facetSettings.scoringPersona": "Профиль оценки",
  "facetSettings.scoringPersonaOverrideLabel": "Переопределение профиля",
  "facetSettings.scoringPersonaUseDefault": "Использовать профиль по умолчанию",
  "facetSettings.scoringBehavior": "Поведение оценки",
  "facetSettings.scoringBehaviorHint":
    "Определяет способ оценки релизов во время поиска. Зависит от выбранного профиля. Для более точной настройки измените профиль качества.",
  "persona.trait.balanced.source":
    "Источник: стандартные предпочтения (BluRay > WEB-DL > WEBRip)",
  "persona.trait.balanced.audio": "Аудио: сбалансированная оценка кодеков",
  "persona.trait.balanced.x265":
    "x265: пониженный приоритет для разрешений ниже 4K",
  "persona.trait.balanced.size":
    "Размер файла: слишком большие файлы получают штраф",
  "persona.trait.balanced.remux": "Remux: по умолчанию не является приоритетом",
  "persona.trait.balanced.hdr":
    "HDR: Dolby Vision и HDR10 получают преимущество",
  "persona.trait.audiophile.source": "Источник: BluRay имеет высокий приоритет",
  "persona.trait.audiophile.audio":
    "Аудио: кодеки без потерь имеют высокий приоритет (TrueHD, DTS-X, FLAC)",
  "persona.trait.audiophile.x265":
    "x265: значительно снижает оценку для разрешений ниже 4K",
  "persona.trait.audiophile.size":
    "Размер файла: предпочтение отдаётся более крупным файлам",
  "persona.trait.audiophile.remux": "Remux: очень высокий приоритет",
  "persona.trait.audiophile.hdr":
    "HDR: Dolby Vision получает максимальный приоритет",
  "persona.trait.efficient.source":
    "Источник: предпочтение отдаётся WEB-DL и WEB-Rip",
  "persona.trait.efficient.audio":
    "Аудио: допускаются кодеки с потерями (предпочтение отдаётся DDP)",
  "persona.trait.efficient.x265":
    "x265: получает преимущество при любом разрешении",
  "persona.trait.efficient.size":
    "Размер файла: предпочтение компактным версиям, слишком большие файлы получают сильный штраф",
  "persona.trait.efficient.remux": "Remux: не является приоритетом",
  "persona.trait.efficient.hdr": "HDR: стандартные настройки",
  "persona.trait.compatible.source": "Источник: предпочтение отдаётся WEB-DL",
  "persona.trait.compatible.audio":
    "Аудио: DDP и AAC имеют приоритет для максимальной совместимости устройств",
  "persona.trait.compatible.x265": "x265: H.264 предпочтительнее H.265",
  "persona.trait.compatible.size":
    "Размер файла: слишком большие файлы получают штраф",
  "persona.trait.compatible.remux": "Remux: не является приоритетом",
  "persona.trait.compatible.hdr":
    "HDR: Dolby Vision получает штраф (риск несовместимости)",
  "settings.moviesLibrarySettings": "Настройки медиатеки фильмов",
  "settings.seriesLibrarySettings": "Настройки медиатеки сериалов",
  "libraryFilter.all": "Все библиотеки",
  "libraryFilter.selectedCount": "{{count}} библиотек",
  "settings.librariesLabel": "Библиотеки",
  "settings.libraryNameLabel": "Название библиотеки",
  "settings.libraryNamePlaceholder": "Детские",
  "settings.libraryNewButton": "Новая библиотека",
  "settings.librarySaveAndScanButton": "Сохранить и сканировать",
  "settings.librarySaveOnlyButton": "Только сохранить",
  "settings.libraryDeleteButton": "Удалить библиотеку",
  "settings.libraryDeleteConfirm":
    "Удалить библиотеку {{name}}? Медиафайлы на диске удалены не будут.",
  "settings.libraryRemoveRootsTitle": "Удаление корневых папок",
  "settings.libraryRemoveRootsConfirm":
    "Удаление {{paths}} также удалит из каталога все тайтлы в этой папке. Медиафайлы на диске удалены не будут.",
  "settings.libraryRemoveRootsEntry": "{{path}} (тайтлов: {{count}})",
  "settings.libraryRemoveRootsEntry.one": "{{path}} ({{count}} тайтл)",
  "settings.libraryRemoveRootsEntry.few": "{{path}} ({{count}} тайтла)",
  "settings.libraryRemoveRootsEntry.many": "{{path}} ({{count}} тайтлов)",
  "settings.libraryRemoveRootsEntry.other": "{{path}} ({{count}} тайтла)",
  "settings.libraryRootsRemovedTitles":
    "Библиотека сохранена. Тайтлов удалено из каталога: {{count}}.",
  "settings.libraryEmpty": "Нет доступных библиотек.",
  "settings.libraryCreated": "Библиотека создана.",
  "settings.librarySaved": "Библиотека сохранена.",
  "settings.libraryDeleted": "Библиотека удалена.",
  "settings.librarySaveFailed": "Не удалось сохранить библиотеку.",
  "settings.libraryDeleteFailed": "Не удалось удалить библиотеку.",
  "settings.libraryDeleteQueued":
    "Библиотека удаляется. Она останется в списке, пока не будут удалены её материалы.",
  "settings.libraryDeleteProgressClearing":
    "Очистка записей материалов: {{processed}} из {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "Удаление материалов: {{processed}} из {{total}}",
  "settings.librarySettingsLoadFailed":
    "Не удалось загрузить настройки библиотеки.",
  "settings.libraryRequiredAudioLabel": "Требуемый аудиоформат",
  "settings.libraryEffectiveAudio": "Используется: {{value}}",
  "settings.libraryQualityProfileLabel": "Профиль качества",
  "settings.libraryRequestQualityProfilesLabel": "Профили запросов",
  "settings.libraryRequestQualityProfilesHelp":
    "Оставьте поле пустым, чтобы использовать профиль качества библиотеки для запросов.",
  "settings.libraryInheritFacet": "Наследовать настройки каталога по умолчанию",
  "settings.libraryCustomRouting": "Пользовательская маршрутизация библиотеки",
  "settings.libraryEffectiveProfile": "Используется: {{value}}",
  "settings.libraryScoringPersonaLabel": "Профиль оценки",
  "settings.libraryEffectivePersona": "Используется: {{value}}",
  "settings.rootFoldersLabel": "Корневые папки",
  "settings.rootFoldersEmpty":
    "Корневые папки не настроены. Добавьте хотя бы один путь.",
  "settings.rootFoldersHelp":
    "Корневые папки — это каталоги верхнего уровня, в которых хранятся медиафайлы. Папка по умолчанию используется для новых материалов.",
  "settings.rootFolderAdd": "Добавить корневую папку",
  "settings.rootFolderEdit": "Изменить корневую папку",
  "settings.rootFolderConflict":
    "Эта корневая папка уже используется в {{libraries}}.",
  "settings.rootFolderSetDefault": "Использовать по умолчанию",
  "settings.rootFolderInvalid": "Недействительна",
  "settings.rootFolderInvalidTooltip":
    "Scryer не удалось получить доступ к этой корневой папке на хосте.",
  "settings.rootFolderValidationUnavailable":
    "Проверка корневых папок временно недоступна. Сохранённые пути не были помечены как недействительные.",
  "settings.unsavedLibraryChangesTitle": "Несохранённые изменения библиотеки",
  "settings.unsavedLibraryChangesConfirm":
    "Отменить несохранённые изменения библиотеки и покинуть эту страницу?",
  "settings.libraryScanTitle": "Сканирование библиотеки",
  "settings.libraryScanButton": "Сканировать библиотеку",
  "settings.libraryScanRunning": "Сканирование библиотеки…",
  "settings.libraryScanSummary":
    "{{imported}} импортировано, {{skipped}} пропущено, {{unmatched}} не сопоставлено.",
  "settings.libraryScanFailed": "Ошибка сканирования библиотеки.",
  "settings.libraryScanCancel": "Отмена",
  "settings.libraryScanRunInBackground": "Выполнить в фоновом режиме",
  "settings.libraryScanCancelFailed":
    "Не удалось отменить сканирование библиотеки.",
  "settings.libraryScanCanceledSummary":
    "Сканирование библиотеки отменено. Импортировано: {{imported}}, пропущено: {{skipped}}, не сопоставлено: {{unmatched}}.",
  "settings.libraryScanToastTitle": "Сканирование библиотеки {{facet}}",
  "settings.libraryScanDiscovering": "Поиск материалов…",
  "settings.libraryScanProgressPending": "Ожидание обнаружения…",
  "settings.libraryScanProgressCalculatingTotal": "Подсчёт общего количества…",
  "settings.libraryScanProgressScannedCount": "Просканировано: {{count}}",
  "settings.libraryScanTitleMatch": "Сопоставление названий",
  "settings.libraryScanFilesScanned": "Анализ медиафайлов",
  "settings.libraryScanNoTitleMatchNeeded":
    "Сопоставление названий не требуется",
  "settings.libraryScanNoFilesToScan": "Анализ медиафайлов не требуется",
  "settings.libraryScanAlreadyRunning":
    "Сканирование библиотеки {{facet}} уже выполняется.",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "settings.libraryScanScanningSubtitle":
    "Найдено материалов: {{count}} · выполняется анализ…",
  "settings.libraryScanDoneSubtitle":
    "Сканирование завершено · {{count}} материалов",
  "settings.libraryScanIssuesSubtitle":
    "Завершено с ошибками · {{count}} материалов",
  "settings.libraryScanFailedSubtitle": "Сканирование завершилось ошибкой",
  "settings.libraryScanCanceledSubtitle": "Сканирование отменено",
  "settings.libraryScanBadgeDone": "Завершено",
  "settings.libraryScanBadgeReview": "Проверить",
  "settings.libraryScanBadgeFailed": "Ошибка",
  "settings.libraryScanBadgeCanceled": "Отменено",
  "settings.libraryScanViewTitles": "Показать материалы: {{count}}",
  "settings.libraryScanReviewUnmatched":
    "Проверить несопоставленные: {{count}}",
  "jobs.title": "Задания",
  "jobs.schedule": "Расписание",
  "jobs.never": "Никогда",
  "jobs.runSummaryCompleted": "Завершено",
  "jobs.runSummaryRunning": "Выполняется",
  "jobs.recentRuns": "Недавние запуски",
  "jobs.loadingRecentRuns": "Загрузка недавних запусков…",
  "jobs.noRunsYet": "Запуски пока не зарегистрированы.",
  "jobs.healthCheckIssues": "Проблемы проверки состояния",
  "jobs.fullHashBackfillFailures":
    "Файлы, для которых не удалось вычислить хеш",
  "jobs.fullHashBackfillFailuresMore": "…и ещё {{count}} не показано",
  "jobs.nextRunPrefix": "Следующий запуск: {{value}}",
  "jobs.nothingToDo": "Нечего делать, проверено {{value}}",
  "jobs.startedAt": "Запущено {{value}}",
  "jobs.completedAt": "Завершено {{value}}",
  "jobs.failedToTrigger": "Не удалось запустить задание",
  "jobs.column.name": "Название",
  "jobs.column.schedule": "Расписание",
  "jobs.column.nextRun": "Следующий запуск",
  "jobs.column.lastRun": "Последний запуск",
  "jobs.column.status": "Статус",
  "jobs.action.run": "Запустить",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "Это расписание больше недействительно, поэтому скрипт не будет по нему запускаться. Измените скрипт и выберите новое расписание.",
  "jobs.scheduleReason.unknown":
    "Это расписание невозможно вычислить, поэтому скрипт не будет по нему запускаться.",
  "jobs.action.runNow": "Запустить сейчас",
  "jobs.cancelSearchRequested":
    "Запрошена отмена. Текущий шаг поиска завершится, после чего остальные шаги остановятся.",
  "jobs.cancelSearchNotRunning": "Этот поиск уже не выполняется.",
  "jobs.cancelSearchFailed": "Не удалось отменить поиск.",
  "jobs.status.idle": "Ожидание",
  "jobs.status.queued": "В очереди",
  "jobs.status.discovering": "Поиск",
  "jobs.status.running": "Выполняется",
  "jobs.status.completed": "Завершено",
  "jobs.status.warning": "Предупреждение",
  "jobs.status.failed": "Ошибка",
  "jobs.status.paused": "Приостановлено",
  "jobs.status.cancelling": "Отменяется",
  "jobs.status.cancelled": "Отменено",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "Рабочие папки загрузок: {{workspaces}}, распакованные архивы занимают {{bytes}} байт",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "Загрузок, архивы которых не удалось распаковать ни с одной попытки: {{blocked}}; повторите их импорт",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "Объектов в папках .scry-ex корней библиотек, созданных не Scryer и оставленных на месте: {{unmarked}}",
  "jobs.triggerSource.manual": "Вручную",
  "jobs.triggerSource.scheduledStartup": "Запуск по расписанию при старте",
  "jobs.triggerSource.scheduledInterval": "Запуск по интервалу",
  "jobs.triggerSource.scheduledDaily": "Ежедневный запуск",
  "jobs.triggerSource.systemInternal": "Внутренний системный процесс",
  "jobs.triggerSource.rule": "Правило",
  "jobs.triggerSource.qualityProfile": "Профиль качества",
  "deletePreview.counting": "Подсчёт файлов для удаления...",
  "deletePreview.error":
    "Не удалось подготовить предварительный просмотр удаления.",
  "deletePreview.folderUnknown":
    "Scryer не может определить, в какой папке лежат файлы этого тайтла, поэтому ничего не удалит с диска.",
  "deletePreview.removeFromCatalogOnly": "Убрать только из каталога",
  "deletePreview.files": "Файлы",
  "deletePreview.media": "Медиафайлы",
  "deletePreview.subtitles": "Субтитры",
  "deletePreview.images": "Изображения",
  "deletePreview.other": "Другое",
  "deletePreview.folders": "Папки",
  "deletePreview.samplePaths": "Примеры путей",
  "deletePreview.confirmPrompt": "Введите DELETE для подтверждения удаления.",
  "settings.movieSettingsSaved": "Настройки фильмов сохранены.",
  "settings.seriesSettingsSaved": "Настройки сериалов сохранены.",
  "settings.qualityProfileSection": "Профиль качества",
  "settings.qualityProfileGlobalLabel":
    "Профиль качества по умолчанию (глобальный)",
  "settings.qualityProfileNameRequired":
    "Необходимо указать название профиля качества.",
  "settings.qualityProfileNameDuplicate":
    "Названия профилей качества должны быть уникальными.",
  "settings.qualityProfileGlobalHelp":
    "Используется, если для категории не задано собственное значение.",
  "settings.qualityProfileOverrideLabel":
    "Переопределение качества для категории {{category}}",
  "settings.qualityProfileOverridesLabel":
    "Переопределение профилей качества по категориям",
  "settings.qualityProfileOverrideHelp":
    "Используйте наследование, чтобы применять глобальный профиль по умолчанию для этой категории контента.",
  "settings.qualityProfileInheritLabel": "Наследовать глобальный профиль",
  "settings.qualityProfileInheritNamed": "Наследовать глобальный профиль ({{name}})",
  "settings.qualityProfileCatalogInvalid":
    "Каталог профилей качества содержит некорректный JSON.",
  "settings.qualityProfileUnknown":
    'Неизвестный идентификатор профиля качества: "{{id}}".',
  "settings.qualitySettingsSaved": "Настройки качества сохранены.",
  "settings.audioLanguagePreferences": "Предпочтения языка аудио",
  "settings.audioLanguagePreferencesInfo":
    "Ранжирует релизы по языку аудио, ничего не отклоняя. В отличие от обязательных языков, релиз без этих языков всё равно берётся, если лучшего нет, и заменяется, как только появляется лучший.",
  "settings.libraryAudioLanguagePreferencesHelp":
    "Собственные значения этой библиотеки. Пустой список или выбор наследования использует значение каталога по умолчанию.",
  "settings.audioPreferredLanguages": "Предпочтительные языки",
  "settings.audioPreferredLanguagesHint":
    "В порядке предпочтения. Релиз с первым языком ставится выше релиза только со вторым, и так далее. Файл без любого из них остаётся целью для улучшения.",
  "settings.audioPreferredMoveUp": "Переместить {{language}} выше",
  "settings.audioPreferredMoveDown": "Переместить {{language}} ниже",
  "settings.audioOptionalLanguages": "Дополнительные языки",
  "settings.audioOptionalLanguagesHint":
    "Желательны, но не обязательны. Среди релизов одного качества побеждает тот, в котором больше этих языков.",
  "settings.audioOptionalKeepSearching":
    "Продолжать искать дополнительные языки",
  "settings.audioOptionalKeepSearchingHint":
    "Если включено, файл без дополнительных языков остаётся целью для улучшения. Если выключено, такие релизы всё равно заменяют его при обнаружении, но специально не ищутся.",
  "settings.downloadClientRoutingSaved":
    "Маршрутизация клиентов загрузки сохранена.",
  "settings.downloadClientRoutingSavedFor":
    'Маршрутизация клиентов загрузки сохранена для "{{name}}".',
  "settings.delayProfiles": "Профили задержки",
  "settings.acquisition": "Получение контента",
  "settings.acquisitionSaved": "Настройки получения контента сохранены.",
  "settings.acquisitionIntro":
    "RSS используется как основной механизм получения контента: для каждого требуемого элемента активный поиск выполняется один раз для каждого индексатора, после чего отслеживание продолжается через RSS. Активное пополнение выполняется постепенно и имеет ограниченный объём.",
  "settings.acquisitionEnabled": "Включить автоматическое получение контента",
  "settings.acquisitionEnabledHelp":
    "Запускает фоновый цикл получения контента: поиск для достижения актуального состояния и сопоставление через RSS.",
  "qualityProfile.minUpgradeScoreDelta":
    "Минимальная разница оценки в одном уровне качества",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "Релиз того же уровня качества должен превзойти оценку текущего файла как минимум на указанное значение.",
  "qualityProfile.minMissingEpisodesForPack":
    "Минимум недостающих серий для пакета",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "Пакет сезона ищется, только если в сезоне не хватает как минимум столько серий. По умолчанию 2. При значении 1 автоматический поиск одной недостающей серии может взять и пакет, из-за чего могут скачиваться уже имеющиеся серии.",
  "qualityProfile.minMissingPercentForSeriesPack":
    "Минимум недостающих серий для многосезонного пакета (%)",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "Многосезонный пакет рассматривается, только если не хватает более указанного процента серий сериала. По умолчанию 30. При 0 подходит любая недостающая серия; при 100 многосезонные пакеты не берутся.",
  "settings.acquisitionConvergence": "Сходимость и распределение нагрузки",
  "settings.acquisitionPollIntervalSeconds": "Интервал опроса (секунды)",
  "settings.acquisitionPollIntervalSecondsHelp":
    "Как часто клиенты загрузки проверяются на наличие неудачных загрузок.",
  "settings.acquisitionWalkIntervalSeconds":
    "Интервал поискового обхода (секунды)",
  "settings.acquisitionWalkIntensity": "Интенсивность поискового обхода",
  "settings.acquisitionWalkIntensityHelp":
    "Какую долю ресурсов машины может занимать поисковый обход. «Обычный» сам переходит в «Тихий», когда отсутствующих элементов или элементов ниже порога качества становится больше 10 000, чтобы большая библиотека оставалась в фоне. «Активный» никогда не переключается.",
  "settings.acquisitionWalkIntensity.QUIET":
    "Тихий: примерно десятая часть времени, по одному названию",
  "settings.acquisitionWalkIntensity.NORMAL":
    "Обычный: примерно пятая часть времени, по два названия",
  "settings.acquisitionWalkIntensity.EAGER":
    "Активный: примерно половина времени, по четыре названия",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Как часто библиотека проверяется на отсутствующие и улучшаемые медиафайлы и выполняется поиск для группы тайтлов. Добавление тайтла, изменение профиля качества и подобные изменения запускают обход сразу. Обход никогда не выполняется чаще интервала опроса.",
  "settings.acquisitionMaxScopesPerCycle": "Максимум элементов за цикл",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Максимальное количество элементов, проверяемых за один цикл. Фактическая частота запросов определяется ограничениями индексаторов, а не этим параметром.",
  "settings.acquisitionReconvergeDays": "Повторная проверка через (дней)",
  "settings.acquisitionReconvergeDaysHelp":
    "Значение 0 отключает функцию (рекомендуется): обработанные элементы продолжают отслеживаться через RSS. Включайте только в случае неполных RSS-лент.",
  "settings.delayProfileExisting": "Существующие профили задержки",
  "settings.delayProfileNone":
    "Профили задержки не настроены. Релизы будут загружаться немедленно.",
  "settings.delayProfileCreate": "Создать профиль",
  "settings.delayProfileCreateNew": "Создать новый профиль задержки",
  "settings.delayProfileEdit": "Изменить профиль",
  "settings.delayProfileConfirmDiscardTitle":
    "Отменить изменения текущего профиля задержки?",
  "settings.delayProfileConfirmDiscardDescription":
    "Все изменения текущего профиля задержки будут потеряны.",
  "settings.delayProfileDeleteConfirm": "Удалить этот профиль задержки?",
  "settings.delayProfileNameLabel": "Название",
  "settings.delayProfileNamePlaceholder":
    "Например: ожидание более качественного релиза",
  "settings.delayProfileNameRequired":
    "Необходимо указать название профиля задержки.",
  "settings.delayProfileUsenetDelay": "Задержка Usenet (минуты)",
  "settings.delayProfileUsenetDelayHelp":
    "Как долго удерживать релизы Usenet перед загрузкой. 0 — загрузка выполняется немедленно.",
  "settings.delayProfileTorrentDelay": "Задержка торрентов (минуты)",
  "settings.delayProfileTorrentDelayHelp":
    "Как долго удерживать торрент-релизы перед загрузкой. 0 — загрузка выполняется немедленно.",
  "settings.delayProfileProtocolModeLabel": "Режим протокола",
  "settings.delayProfileProtocolModeHelp":
    "Задержки отсчитываются с момента публикации релиза индексатором. Предпочтительный протокол выбирает между равнозначными релизами и определяет возможность обхода задержки.",
  "settings.delayProfileProtocolMode.preferUsenet": "Предпочитать Usenet",
  "settings.delayProfileProtocolMode.preferTorrent": "Предпочитать торрент",
  "settings.delayProfileProtocolMode.onlyUsenet": "Только Usenet",
  "settings.delayProfileProtocolMode.onlyTorrent": "Только торрент",
  "settings.delayProfileMinAge": "Минимальный возраст (минуты)",
  "settings.delayProfileMinAgeHelp":
    "Только для Usenet. Жёсткое ограничение: релизы моложе указанного значения будут удерживаться независимо от оценки. Это предотвращает загрузку незавершённых NZB-файлов. 0 — функция отключена.",
  "settings.delayProfileBypassLabel": "Порог оценки для обхода задержки",
  "settings.delayProfileBypassPlaceholder":
    "Оставьте пустым, чтобы не обходить задержку",
  "settings.delayProfileBypassHelp":
    "Если оценка релиза с предпочтительным протоколом равна или превышает этот порог, он будет загружен немедленно независимо от установленной задержки.",
  "settings.delayProfileBypassHighestQualityLabel":
    "Обходить задержку для наивысшего качества",
  "settings.delayProfileBypassHighestQualityHelp":
    "Немедленно загружать подходящий релиз наивысшего качества, если он использует предпочтительный протокол.",
  "settings.delayProfileFacetsLabel": "Применяется к",
  "settings.delayProfileFacetsHelp":
    "Типы контента, к которым применяется этот профиль. Оставьте все флажки снятыми, чтобы применять ко всем типам.",
  "settings.delayProfileLibrariesLabel": "Библиотеки",
  "settings.delayProfileLibrariesHelp":
    "Библиотеки, к которым применяется этот профиль. Оставьте выбранными все, чтобы применять его ко всем библиотекам. При удалении последней библиотеки профиля профиль отключается.",
  "settings.delayProfileUnknownLibrary": "Неизвестная библиотека",
  "settings.delayProfileAllFacets": "Все",
  "settings.delayProfileTagsLabel": "Теги",
  "settings.delayProfileTagsPlaceholder":
    "Теги через запятую (пусто = профиль по умолчанию для всех)",
  "settings.delayProfileTagsHelp":
    "Сопоставляет материалы по тегам. Если поле пустое, этот профиль используется по умолчанию для всех подходящих материалов.",
  "settings.delayProfilePriorityLabel": "Приоритет",
  "settings.delayProfilePriorityHelp":
    "Меньшее число = более высокий приоритет. Используется первый подходящий профиль.",
  "settings.delayProfileEnabledLabel": "Включено",
  "settings.delayProfilesSaved": "Профили задержки сохранены.",
  "settings.delayProfileSaveError": "Не удалось сохранить профили задержки.",
  "settings.mediaServersSection": "Подключения к медиасерверам",
  "settings.mediaServerCreate": "Сохранить медиасервер",
  "settings.mediaServerCreateNew": "Подключить новый медиасервер",
  "settings.mediaServerUpdate": "Обновить медиасервер",
  "settings.mediaServerConfirmDiscardTitle":
    "Отменить текущие изменения медиасервера?",
  "settings.mediaServerConfirmDiscardDescription":
    "Текущие изменения настроек медиасервера будут потеряны.",
  "settings.mediaServerAuthCapabilities": "Разрешения",
  "settings.mediaServerAutoAddEnabled":
    "Автоматически добавлять новых подтверждённых пользователей",
  "settings.mediaServerRefreshOffer":
    "Обновлять библиотеку этого сервера, когда Scryer импортирует, переименовывает, удаляет или перемещает медиа",
  "settings.mediaServerRefreshOfferHelp":
    "Подписывает это подключение в разделе «Уведомления» на: {{events}}. Изменить или удалить подписку можно там.",
  "settings.mediaServerRefreshPluginMissing":
    "Для обновления библиотеки после импорта нужен плагин уведомлений этого сервера, но он не установлен. Чтобы установить его, откройте",
  "settings.mediaServerPathMappings": "Сопоставление путей",
  "settings.mediaServerPathMappingsHelp":
    "Каждое правило сохраняется в формате: путь сервера => путь Scryer.",
  "settings.mediaServerValidation":
    "Необходимо указать название и базовый URL.",
  "settings.noMediaServersFound": "Подключения к медиасерверам не найдены.",
  "settings.capabilities": "Возможности",
  "settings.credentials": "Учётные данные",
  "settings.apiKeyConfigured": "API-ключ сохранён",
  "settings.apiKeyMissing": "API-ключ отсутствует",
  "settings.plexServerSelected": "Сервер Plex выбран",
  "settings.plexServerMissing": "Сервер Plex не выбран",
  "settings.discoverPlexServers": "Войдите в Plex для поиска серверов",
  "settings.plexServer": "Сервер Plex",
  "settings.plexServerDiscoveryEmpty":
    "Plex не вернул ни одного доступного сервера.",
  "settings.plexServerDiscoveryRequired":
    "Войдите в Plex и выберите сервер, прежде чем включать вход через Plex, привязку учётных записей или автоматическое добавление.",
  "settings.setupViaApiKey": "Настроить с помощью API-ключа",
  "settings.loginAsAdmin": "Войти как администратор",
  "settings.clearSavedApiKey": "Удалить сохранённый API-ключ",
  "settings.adminUsername": "Имя пользователя администратора",
  "settings.adminPassword": "Пароль администратора",
  "settings.downloadClientCreate": "Подключить клиент загрузки",
  "settings.downloadClientCreateNew": "Подключить клиент загрузки",
  "settings.downloadClientUpdate": "Обновить клиент загрузки",
  "settings.downloadClientConfirmDiscardTitle":
    "Отменить текущие изменения клиента загрузки?",
  "settings.downloadClientConfirmDiscardDescription":
    "Текущие изменения настроек клиента загрузки будут потеряны.",
  "settings.downloadClientUseSsl": "Использовать SSL",
  "settings.downloadClientUrlBase": "Базовый URL",
  "settings.downloadClientUrlPreview": "Рассчитанный базовый URL",
  "settings.downloadClientCategory": "Категория",
  "settings.downloadClientRecentPriority": "Приоритет новых загрузок в очереди",
  "settings.downloadClientOlderPriority": "Приоритет старых загрузок в очереди",
  "settings.downloadClientPriorityForce": "Принудительный",
  "settings.downloadClientPriorityVeryHigh": "Очень высокий",
  "settings.downloadClientPriorityHigh": "Высокий",
  "settings.downloadClientPriorityNormal": "Обычный",
  "settings.downloadClientPriorityLow": "Низкий",
  "settings.downloadClientPriorityVeryLow": "Очень низкий",
  "settings.downloadClientPriority": "Приоритет",
  "settings.downloadClientRemoveCompleted": "Удалять завершённые",
  "settings.downloadClientRemoveFailed": "Удалять неудачные",
  "settings.downloadClientRemoveFailedTorrentHelp":
    "«Удалять неудачные» относится к загрузкам, завершившимся ошибкой в клиенте. Торрент, импорт которого Scryer отклонил, всегда обрабатывается как импортированный: он раздаётся до цели, после чего клиент его удаляет.",
  "settings.downloadClientUseSslInfo":
    "Использовать SSL/TLS при подключении к этому клиенту загрузки.",
  "settings.downloadClientFilesystemPathMapping":
    "Сопоставление путей файловой системы (расширенные настройки)",
  "settings.downloadClientFilesystemPathMappingHelp":
    "Сопоставление удалённых путей требуется редко. Используйте его только в том случае, если Scryer и этот клиент загрузки используют одну и ту же папку загрузок, но видят её по разным путям файловой системы.",
  "settings.downloadClientRemotePathMappings": "Сопоставление удалённых путей",
  "settings.downloadClientRemotePathMappingsHelp":
    "Каждое правило сохраняется в формате УДАЛЁННЫЙ ПУТЬ => ЛОКАЛЬНЫЙ ПУТЬ.",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "Удалённый путь",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "Путь, сообщаемый клиентом загрузки.",
  "settings.downloadClientRemotePathMappingsLocalLabel": "Локальный путь",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Путь, который Scryer должен использовать на этом компьютере.",
  "settings.downloadClientRemotePathMappingsAdd": "Добавить сопоставление",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "Сопоставления путей ещё не настроены. Добавьте их только в том случае, если Scryer не может получить доступ к пути, сообщаемому клиентом загрузки.",
  "settings.downloadClientRemotePathMappingsExampleLabel": "Пример",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "При наличии строки сопоставления необходимо указать удалённый путь.",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "При наличии строки сопоставления необходимо указать локальный путь.",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "Локальный путь должен быть абсолютным.",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "Удалённый путь уже используется в другом сопоставлении этого клиента.",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd поддерживает аутентификацию как по API-ключу, так и по имени пользователя и паролю. Для Decypharr обычно используются следующие параметры: хост — :8282, базовый URL — /sabnzbd, имя пользователя — ваш URL Arr, пароль — токен Arr.",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "Для NzbDav направьте завершённые загрузки, совместимые с SAB, в подключённую папку completed-symlinks, убедитесь, что Scryer имеет к ней локальный доступ, и добавьте сопоставления удалённых путей, если NzbDav сообщает другой путь.",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "Для qBittorrent с поддержкой Decypharr используйте URL вашего Arr в качестве имени пользователя, а токен Arr — в качестве пароля. Затем укажите соответствующее имя Arr (например, radarr или sonarr) в разделе маршрутизации клиентов загрузки.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Импорт завершённых загрузок работает только с путями, к которым Scryer имеет локальный доступ. В случае Decypharr и NzbDav Scryer импортирует данные из папки завершённых символических ссылок, указанной клиентом. Поэтому подключите этот путь к Scryer и настройте сопоставление удалённых путей, если указанные пути отличаются.",
  "settings.downloadClientNamePlaceholder": "Мой клиент загрузки",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "например, api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "Статус",
  "settings.downloadClientLastError": "Ошибка",
  "settings.downloadClientLastSeen": "Последняя активность: {{time}}",
  "settings.downloadClientNoActivity": "Нет активности",
  "settings.downloadClientRoutingScope":
    "Метаданные клиента загрузки для {{scope}}",
  "settings.downloadClientRoutingGloballyEnabled": "Глобально включено",
  "settings.downloadClientRoutingEnabled": "Включено",
  "settings.noDownloadClientsFound": "Клиенты загрузки не найдены.",
  "settings.indexerRoutingScope": "Метаданные индексатора для {{scope}}",
  "settings.indexerRoutingCategories": "Категории",
  "settings.indexerRoutingGloballyEnabled": "Глобально включено",
  "settings.indexerRoutingEnabled": "Включено",
  "settings.indexerRoutingCategoriesPlaceholder": "Выберите категории",
  "settings.indexerRoutingNoIndexers": "Индексаторы не найдены.",
  "settings.indexerRoutingCustomCategories": "Свои коды",
  "settings.indexerRoutingCustomCategoryPlaceholder":
    "Числовой id из caps индексатора",
  "settings.indexerRoutingCustomCategoryAdd": "Добавить",
  "settings.indexerRoutingIndexerCategories": "Также на этом индексаторе",
  "settings.indexerCategorySeries": "Сериалы",
  "settings.indexerCategoryMovies": "Фильмы",
  "settings.indexerCategoryOther": "Прочее",
  "settings.indexerCategoryForeign": "Иностранные",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "Спорт",
  "settings.indexerCategoryAnime": "Аниме",
  "settings.indexerCategoryDocumentary": "Документальные",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "Разное",
  "indexerCategory.labelCategory": "Категория",
  "settings.downloadClientValidation":
    "Необходимо указать название и адрес хоста.",
  "settings.downloadClientBaseUrlRequired":
    "Необходимо указать корректные адрес хоста и порт.",
  "settings.folderTemplateLabel": "Шаблон папки",
  "settings.folderTemplatePlaceholder": "Заполнитель",
  "settings.folderTemplateRequired": "Необходимо указать шаблон папки.",
  "settings.seasonFolderTemplateLabel": "Шаблон папки сезона",
  "settings.seasonFolderTemplatePlaceholder": "Сезон {season}",
  "settings.seasonFolderTemplateRequired":
    "Необходимо указать шаблон папки сезона.",
  "settings.specialsFolderTemplateLabel": "Шаблон папки спецвыпусков",
  "settings.specialsFolderTemplatePlaceholder": "Спецвыпуски",
  "settings.specialsFolderTemplateRequired":
    "Необходимо указать шаблон папки спецвыпусков.",
  "settings.seasonFolderTemplateMustContainSeason":
    "Шаблон папки сезона должен содержать {season}.",
  "settings.seasonFolderValidationUnknownToken":
    "Шаблоны папок сезонов поддерживают токены {season}, {title}, {year} и идентификаторы внешних сервисов. Недопустимый токен: {{token}}",
  "settings.folderRenameSectionTitle": "Переименование папок",
  "settings.folderValidationUnknownToken":
    "Шаблоны папок поддерживают токены {title}, {year} и идентификаторы внешних сервисов. Недопустимый токен: {{token}}",
  "settings.folderValidationEmpty": "Шаблон папки не может быть пустым.",
  "settings.folderValidationLeafTitleToken":
    "Последняя папка в шаблоне должна содержать токен названия или внешнего идентификатора",
  "settings.folderValidationIllegalCharacter":
    "Шаблон папки содержит недопустимый символ файловой системы: {{character}}",
  "settings.renameTemplateLabel": "Шаблон переименования",
  "settings.renameTemplateNoExtensionTitle": "Сохранить без {ext}?",
  "settings.renameTemplateNoExtensionDescription":
    "В этом шаблоне переименования нет токена {ext}. Scryer добавит расширение каждого файла в конец имени.",
  "settings.renameTemplateNoExtensionConfirm": "Всё равно сохранить",
  "settings.renameTemplatePlaceholder": "Заполнитель",
  "settings.renameTemplateRequired":
    "Необходимо указать шаблон переименования.",
  "settings.renameCollisionPolicyLabel": "Политика обработки конфликтов",
  "settings.renameCollisionPolicySkip": "Пропустить",
  "settings.renameCollisionPolicyError": "Ошибка",
  "settings.renameCollisionPolicyReplaceIfBetter":
    "Заменить, если версия лучше",
  "settings.renameMissingMetadataPolicyLabel":
    "Политика отсутствующих метаданных",
  "settings.renameMissingMetadataPolicyFallbackTitle": "Использовать название",
  "settings.renameMissingMetadataPolicySkip": "Пропустить",
  "settings.renameSectionTitle": "Переименование файлов",
  "settings.renameReferenceTitle": "Справка",
  "settings.renameReferenceTokens": "Токены",
  "settings.renameReferenceFunctions": "Функции",
  "settings.renameReferenceFiles": "Файлы",
  "settings.renameReferenceFolders": "Папки",
  "settings.renameLiteralBracesLabel": "Литеральные фигурные скобки",
  "settings.renameFunctionTruncateTitle": "Длина",
  "settings.renameFunctionWhitespaceTitle": "Пробелы",
  "settings.renameFunctionWhitespaceDescription":
    "Используйте один фильтр пробелов, чтобы выбрать разделитель для текста токена.",
  "settings.renameFunctionPaddingTitle": "Дополнение числами",
  "settings.renameFunctionChainTitle": "Цепочки",
  "settings.renameFunctionBracesTitle": "Фигурные скобки",
  "settings.renameTruncateFilterLabel": "Ограничить токен первыми N символами.",
  "settings.renameNumberPaddingLabel": "Дополнить числовые токены до N цифр.",
  "settings.renameSpaceUnderscoreFilterLabel":
    "Заменить пробелы символами подчёркивания.",
  "settings.renameSpaceDotFilterLabel": "Заменить пробелы точками.",
  "settings.renameSpaceDashFilterLabel": "Заменить пробелы дефисами.",
  "settings.renameSpaceRemoveFilterLabel":
    "Удалить пробелы из значения токена.",
  "settings.renameFilterChainLabel": "Применять фильтры слева направо.",
  "settings.renameTokenTitle": "Название",
  "settings.renameTokenYear": "Год выпуска",
  "settings.renameTokenTitleWithYear":
    "Название с годом; год добавляется, только если название ещё не заканчивается им",
  "settings.renameTokenTitleWithoutYear": "Название без года в конце",
  "settings.renameTokenQuality": "Качество (например, 1080p)",
  "settings.renameTokenEdition": "Издание (например, режиссёрская версия)",
  "settings.renameTokenImdbId": "Идентификатор IMDb",
  "settings.renameTokenTmdbId": "Идентификатор TMDb",
  "settings.renameTokenTvdbId": "Идентификатор TVDb",
  "settings.renameTokenAnidbId": "Идентификатор AniDB",
  "settings.renameTokenMalId": "Идентификатор MAL",
  "settings.renameTokenAnilistId": "Идентификатор AniList",
  "settings.renameTokenSource": "Источник (например, BluRay, WEB-DL)",
  "settings.renameTokenDynamicRange":
    "Динамический диапазон (например, HDR10, DV, HDR10+)",
  "settings.renameTokenRevision": "Ревизия релиза (Proper/REPACK)",
  "settings.renameTokenIs3d": "Обозначение 3D",
  "settings.renameTokenVideoCodec": "Видеокодек (например, x265)",
  "settings.renameTokenAudioCodec": "Аудиокодек (например, DTS)",
  "settings.renameTokenAudioChannels": "Аудиоканалы (например, 5.1)",
  "settings.renameTokenAudioLanguages":
    "Языки звуковых дорожек (например, JPN+ENG)",
  "settings.renameTokenVideoBitDepth":
    "Глубина цвета видео в битах (например, 10)",
  "settings.renameTokenSeason": "Номер сезона",
  "settings.renameTokenSeasonOrder": "Порядок сезона (позиция в сюжете)",
  "settings.renameTokenSeasonName": "Название сезона при нумерации сообщества",
  "settings.renameTokenEpisode": "Номер эпизода",
  "settings.renameTokenAbsoluteEpisode": "Абсолютный номер эпизода",
  "settings.renameTokenEpisodeTitle": "Название эпизода",
  "settings.renameTokenGroup": "Группа релиза",
  "settings.renameTokenExt": "Расширение файла",
  "settings.renameValidationUnmatchedOpen": "Незакрытая фигурная скобка '{'",
  "settings.renameValidationUnmatchedClose":
    "Лишняя закрывающая фигурная скобка '}'",
  "settings.renameValidationUnknownToken": "Неизвестный токен: {{token}}",
  "settings.renameValidationInvalidPadding":
    "Числовое дополнение должно быть целым числом ASCII в диапазоне от 0 до 240: {{padding}}",
  "settings.renameValidationInvalidFilter":
    "Недопустимый фильтр токена: {{filter}}",
  "settings.renameValidationEmpty":
    "Шаблон переименования не может быть пустым.",
  "settings.mediaSettingsSaved": "Настройки медиаконтента сохранены.",
  "rename.previewButton": "Предварительный просмотр",
  "rename.previewing": "Подготовка предпросмотра…",
  "rename.applyButton": "Применить переименование",
  "rename.applying": "Применение…",
  "rename.currentPath": "Текущий",
  "rename.proposedPath": "Предлагаемый",
  "rename.planSummary":
    "{{total}} элементов, {{renamable}} можно переименовать, {{noop}} без изменений, {{conflicts}} конфликтов, {{errors}} ошибок",
  "settings.sectionTitle": "Настройки • {{section}}",
  "settings.generalText": "Общие настройки приложения.",
  "settings.verificationDepthHelp":
    "Насколько тщательно Scryer проверяет скопированный файл, прежде чем трогать оригинал.",
  "settings.verificationDepthLabel": "Глубина проверки",
  "settings.verificationDepthFull": "Полное перечитывание",
  "settings.verificationDepthFullHelp":
    "Полностью перечитывает копию и сравнивает её с контрольной суммой, вычисленной во время копирования.",
  "settings.verificationDepthQuick": "Быстрая проверка (по умолчанию)",
  "settings.verificationDepthQuickHelp":
    "Сравнивает размер файла и выборку начала и конца. Быстрее, но гарантия слабее.",
  "settings.verificationDepthSaved": "Глубина проверки сохранена.",
  "settings.generalPlaceholder":
    "Настройка языка и других глобальных параметров.",
  "settings.dateTimeFormatLabel": "Формат даты и времени",
  "settings.dateTimeFormatLocale": "Региональный формат по умолчанию",
  "settings.dateTimeFormatIso24h": "ГГГГ-ММ-ДД, 24-часовой формат",
  "settings.dateTimeFormatHelp":
    "Определяет формат отображения даты и времени в интерфейсе.",
  "settings.historyRetentionTitle": "Хранение истории",
  "settings.historyRetentionHelp":
    "Этот параметр определяет срок хранения истории пользователей и журнала аудита Scryer. Изменения вступят в силу при следующем запуске процедуры очистки.",
  "settings.historyRetentionExternalHelp":
    "Очистка временных данных, связанных с получением контента, всё равно будет выполняться. Этот параметр не влияет на историю, сохраняемую SABnzbd, NZBGet или Weaver.",
  "settings.featuresHeader": "Функции",
  "settings.experimentalFeaturesLabel": "Включить экспериментальные функции",
  "settings.experimentalFeaturesHelp":
    "Показывает функции, которые ещё дорабатываются для всех на этом экземпляре: перемещение тайтлов между библиотеками и корневыми каталогами, а также правила жизненного цикла.",
  "settings.personalizedDiscoveryLabel": "Персонализированные рекомендации",
  "settings.personalizedDiscoveryHelp":
    "Отправляет сводку вашей библиотеки в шлюз метаданных, чтобы рекомендации могли предлагать тайтлы на основе того, что у вас есть. Отключите, чтобы ограничить рекомендации только публичными лентами.",
  "settings.disabledFacetsLabel": "Типы медиа",
  "settings.disabledFacetsHelp":
    "Отключите тип медиа для всех. Он пропадёт из навигации, подборок, поиска и списков выбора, а его поиски, сканирования и обновления остановятся. Уже добавленные тайтлы остаются доступны.",
  "settings.disabledFacetsLastEnabled":
    "Хотя бы один тип медиа должен оставаться включённым.",
  "settings.srrdbFilenameRecoveryLabel":
    "Восстанавливать запутанные имена файлов через srrdb.com",
  "settings.srrdbFilenameRecoveryHelp":
    "Когда автоматический импорт из SABnzbd или NZBGet содержит видеофайлы с запутанными именами, Scryer отправляет контрольную сумму CRC-32 и размер каждого файла в стороннюю службу srrdb.com, чтобы найти исходное имя файла. Больше ничего о вашей библиотеке или файле не отправляется. Файлы на диске никогда не переименовываются.",
  "discovery.personalizedDisabled":
    "Персонализированные рекомендации отключены для этого экземпляра.",
  "discovery.rail.becauseYouLike.action": "Потому что вам нравятся боевики",
  "discovery.rail.becauseYouLike.adventure":
    "Потому что вам нравятся приключения",
  "discovery.rail.becauseYouLike.comedy": "Потому что вам нравятся комедии",
  "discovery.rail.becauseYouLike.crime": "Потому что вам нравится криминал",
  "discovery.rail.becauseYouLike.documentary":
    "Потому что вам нравится документалистика",
  "discovery.rail.becauseYouLike.drama": "Потому что вам нравятся драмы",
  "discovery.rail.becauseYouLike.family":
    "Потому что вам нравится семейное кино",
  "discovery.rail.becauseYouLike.fantasy": "Потому что вам нравится фэнтези",
  "discovery.rail.becauseYouLike.history": "Потому что вам нравится история",
  "discovery.rail.becauseYouLike.horror": "Потому что вам нравятся ужасы",
  "discovery.rail.becauseYouLike.mystery": "Потому что вам нравятся загадки",
  "discovery.rail.becauseYouLike.romance": "Потому что вам нравится романтика",
  "discovery.rail.becauseYouLike.science-fiction":
    "Потому что вам нравится научная фантастика",
  "discovery.rail.becauseYouLike.thriller": "Потому что вам нравятся триллеры",
  "discovery.rail.becauseYouLike.war":
    "Потому что вам нравятся военные истории",
  "discovery.rail.becauseYouLike.western": "Потому что вам нравятся вестерны",
  "discovery.rail.becauseYouLike.sports":
    "Потому что вам нравятся спортивные истории",
  "discovery.rail.becauseYouLike.supernatural":
    "Потому что вам нравится сверхъестественное",
  "discovery.rail.becauseYouLike.coming-of-age":
    "Потому что вам нравятся истории взросления",
  "discovery.rail.becauseYouLike.found-family":
    "Потому что вам нравятся обретённые семьи",
  "discovery.rail.becauseYouLike.revenge":
    "Потому что вам нравятся истории мести",
  "discovery.rail.becauseYouLike.heist": "Потому что вам нравятся ограбления",
  "discovery.rail.becauseYouLike.time-travel":
    "Потому что вам нравятся путешествия во времени",
  "discovery.rail.becauseYouLike.dystopia":
    "Потому что вам нравятся антиутопии",
  "discovery.rail.becauseYouLike.cyberpunk":
    "Потому что вам нравится киберпанк",
  "discovery.rail.becauseYouLike.superhero":
    "Потому что вам нравятся супергерои",
  "discovery.rail.becauseYouLike.vampire": "Потому что вам нравятся вампиры",
  "discovery.rail.becauseYouLike.zombie": "Потому что вам нравятся зомби",
  "discovery.rail.becauseYouLike.survival":
    "Потому что вам нравятся истории о выживании",
  "discovery.rail.becauseYouLike.space":
    "Потому что вам нравятся космические приключения",
  "discovery.rail.becauseYouLike.detective":
    "Потому что вам нравятся детективы",
  "discovery.rail.becauseYouLike.organized-crime":
    "Потому что вам нравится организованная преступность",
  "discovery.rail.becauseYouLike.period-drama":
    "Потому что вам нравятся исторические драмы",
  "discovery.rail.becauseYouLike.psychological":
    "Потому что вам нравятся психологические истории",
  "discovery.rail.becauseYouLike.mythology":
    "Потому что вам нравится мифология",
  "discovery.rail.becauseYouLike.isekai": "Потому что вам нравится исекай",
  "discovery.rail.becauseYouLike.mecha": "Потому что вам нравится меха",
  "discovery.rail.becauseYouLike.martial-arts":
    "Потому что вам нравятся боевые искусства",
  "discovery.rail.becauseYouLike.music":
    "Потому что вам нравятся музыкальные истории",
  "discovery.rail.becauseYouLike.workplace":
    "Потому что вам нравятся истории о работе",
  "discovery.rail.becauseYouLike.medical":
    "Потому что вам нравятся медицинские драмы",
  "discovery.rail.becauseYouLike.military":
    "Потому что вам нравятся армейские истории",
  "discovery.rail.becauseYouLike.spy":
    "Потому что вам нравятся шпионские истории",
  "discovery.rail.becauseYouLike.royal-politics":
    "Потому что вам нравятся королевские интриги",
  "discovery.rail.becauseYouLike.first-love":
    "Потому что вам нравятся истории о первой любви",
  "discovery.rail.becauseYouLike.forbidden-love":
    "Потому что вам нравится запретная любовь",
  "discovery.rail.becauseYouLike.lgbtq":
    "Потому что вам нравятся ЛГБТК+-истории",
  "discovery.rail.becauseYouLike.samurai": "Потому что вам нравятся самураи",
  "discovery.rail.becauseYouLike.magical-girl":
    "Потому что вам нравятся девочки-волшебницы",
  "settings.keepHistoryForever": "Хранить историю бессрочно",
  "settings.historyRetentionDaysHeader": "Хранить историю",
  "settings.historyRetentionDaysSuffix": "дней",
  "settings.securitySessionDurationSuffix": "дней",
  "settings.generalSaved": "Общие настройки сохранены.",
  "settings.uiSaved": "Настройки отображения сохранены.",
  "settings.historyRetentionValidation":
    "Срок хранения истории должен составлять не менее 1 дня, если не выбрано бессрочное хранение.",
  "settings.imageCacheTitle": "Кэш изображений",
  "settings.imageCacheMaxSizeLabel": "Размер кэша изображений",
  "settings.imageCacheMbSuffix": "МиБ",
  "settings.imageCacheEnvOverride":
    "Параметр SCRYER_IMAGE_CACHE_MAX_BYTES активен. Сейчас используется его значение; сохранённое ограничение начнёт действовать после удаления переопределения из переменных окружения.",
  "settings.imageCacheMaxSizeValidation":
    "Максимальный размер кэша изображений должен составлять не менее 1 МиБ.",
  "settings.clearImageCache": "Очистить кэш изображений",
  "settings.clearingImageCache": "Очистка кэша изображений…",
  "settings.imageCacheClearQueued":
    "Очистка кэша изображений поставлена в очередь.",
  "settings.pluginHttpTrustTitle": "Доверенные HTTPS-сертификаты плагинов",
  "settings.pluginHttpTrustAdvancedLabel": "Дополнительная функция",
  "settings.pluginHttpTrustStoredCount": "Сохранено: {{count}}",
  "settings.pluginHttpTrustDescription":
    "Расширяет список доверенных HTTPS-сертификатов для исходящих запросов WASM-плагинов за счёт дополнительных частных или самостоятельно управляемых центров сертификации.",
  "settings.pluginHttpTrustWarningTitle":
    "Используйте эту функцию только в том случае, если вы доверяете центру сертификации.",
  "settings.pluginHttpTrustWarningBody":
    "Эти сертификаты расширяют доверие к HTTPS-соединениям для исходящих запросов плагинов. Загружайте только сертификаты центров сертификации, которыми вы управляете или которым полностью доверяете.",
  "settings.pluginHttpTrustUploadButton": "Загрузить доверенные сертификаты",
  "settings.pluginHttpTrustClearButton": "Удалить все",
  "settings.pluginHttpTrustEmpty":
    "Дополнительные доверенные сертификаты не загружены.",
  "settings.pluginHttpTrustEntryLabel": "Доверенный сертификат",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "Загруженный файл не содержит сертификат в формате PEM или DER.",
  "settings.pluginHttpTrustUploadTrailingText":
    "Загруженный PEM-файл содержит неожиданный текст, не относящийся к сертификату.",
  "settings.pluginHttpTrustUploadInvalidCertificate":
    "Не удалось обработать загруженный сертификат.",
  "settings.pluginHttpTrustUploadReadError":
    "Не удалось обработать загруженный файл сертификата.",
  "settings.languageChangeTitle": "Изменение языка",
  "settings.languageChangeWarning":
    "После переключения на язык {{language}} будут повторно загружены метаданные для всех материалов в вашей библиотеке (названия, описания и заголовки для сортировки). Интерфейс изменится сразу, но обновление всего содержимого может занять до 24 часов.",
  "settings.languageChangeConfirm": "Изменить язык",
  "settings.metadataRehydrationStarted":
    "Обновление метаданных запущено. Материалы будут обновляться в фоновом режиме.",
  "settings.metadataLanguageMismatch":
    "Названия и описания загружаются на языке: {{current}}.",
  "settings.metadataLanguageApply": "Использовать {{language}} для метаданных",
  "theme.light": "Светлая",
  "theme.dark": "Тёмная",
  "theme.system": "Системная",
  "search.globalPlaceholder":
    "Поиск фильмов, сериалов, аниме, действий и настроек…",
  "search.globalPlaceholderNoLibrary":
    "Поиск фильмов, сериалов, аниме, действий и настроек…",
  "search.overlayPlaceholder":
    "Поиск по библиотекам, действиям, настройкам и другим разделам…",
  "search.overlayPlaceholderNoLibrary":
    "Поиск фильмов, сериалов, аниме, действий и настроек…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "Глобальный поиск",
  "search.subtitle":
    "Поиск фильмов, сериалов, аниме, элементов библиотеки, действий и настроек.",
  "search.subtitleNoLibrary":
    "Поиск фильмов, сериалов, аниме, действий и настроек.",
  "search.subtitleWithQuery": "Результаты поиска по запросу «{{query}}»",
  "search.statusLoading": "Поиск по запросу «{{query}}»…",
  "search.statusResultOne": "1 результат по запросу «{{query}}»",
  "search.statusResultOther":
    "Найдено результатов: {{count}} по запросу «{{query}}»",
  "search.statusNoResults": "По запросу «{{query}}» ничего не найдено",
  "search.tabAll": "Все",
  "search.tabLibrary": "В библиотеке",
  "search.inLibrary": "В библиотеке",
  "search.actionsAndSettings": "Действия и настройки",
  "search.alreadyInCollection": "уже находится в вашей коллекции",
  "search.resultCountOne": "1 результат",
  "search.resultCountOther": "{{count}} результатов",
  "search.monitored": "Отслеживается",
  "search.unmonitored": "Не отслеживается",
  "search.view": "Открыть",
  "search.viewAll": "Показать всё",
  "search.add": "Добавить",
  "search.addToAnotherLibrary": "Добавить в другую библиотеку",
  "search.requestForAnotherLibrary": "Запросить для другой библиотеки",
  "search.chooseLibraryToView":
    "Выберите библиотеку, в которой открыть {{name}}",
  "search.footerTip":
    "Не удалось найти нужный результат? Попробуйте другой запрос или проверьте настройки индексаторов.",
  "search.searchTips": "Советы по поиску",
  "search.tipTitles":
    "Выполняйте поиск по названию фильма, сериала, аниме, каталога, действия или настройки.",
  "search.tipTitlesNoLibrary":
    "Выполняйте поиск по названию фильма, сериала, аниме, действия или настройки.",
  "search.tipTabs":
    "Используйте вкладки, чтобы ограничить результаты библиотекой или определённым типом каталога.",
  "search.tipTabsNoLibrary":
    "Используйте вкладки, чтобы ограничить результаты определённым типом каталога.",
  "search.tipIndexers":
    "Используйте более общий запрос, прежде чем проверять индексаторы для материалов, отсутствующих в результатах поиска по метаданным.",
  "search.noMatchesFor": "По запросу «{{query}}» ничего не найдено",
  "search.emptyHint":
    "Попробуйте выполнить поиск по другому названию фильма, сериала, аниме, каталога, действия или настройки.",
  "search.emptyHintNoLibrary":
    "Попробуйте выполнить поиск по другому названию фильма, сериала, аниме, действия или настройки.",
  "search.minimumQueryTitle": "Продолжайте ввод",
  "search.minimumQueryHint":
    "Введите не менее 2 символов для поиска по библиотеке и метаданным.",
  "search.minimumQueryHintNoLibrary":
    "Введите не менее 2 символов для поиска по метаданным.",
  "search.noCatalogMatches": "Совпадений в управляемых каталогах пока нет.",
  "search.noMetadataMatches":
    "В этом разделе совпадений по метаданным пока нет.",
  "search.alreadyCataloged": "Уже добавлено в каталог",
  "search.cataloged": "Добавлено в каталог",
  "search.unavailable": "Недоступно",
  "search.configureAdd": "Настроить параметры добавления",
  "search.addConfigLibrary": "Библиотека",
  "search.addConfigQualityProfile": "Профиль качества",
  "search.addConfigInheritLibrary": "Наследовать настройки библиотеки",
  "search.addConfigRootFolder": "Корневая папка",
  "search.addConfigSeasonFolder": "Папка сезона",
  "search.addConfigMonitorType": "Тип отслеживания",
  "search.addConfigNoQualityProfiles": "Профили качества не настроены.",
  "search.seasonFolder.enabled": "Включено",
  "search.seasonFolder.disabled": "Отключено",
  "search.monitorType.monitored": "Отслеживается",
  "search.monitorType.unmonitored": "Не отслеживается",
  "search.monitorType.futureEpisodes": "Будущие эпизоды",
  "search.monitorType.missingAndFutureEpisodes":
    "Отсутствующие и будущие эпизоды",
  "search.monitorType.allEpisodes": "Все эпизоды",
  "search.monitorType.firstSeason": "Первый сезон",
  "search.monitorType.pilot": "Пилотный эпизод",
  "search.monitorType.allSeasonPilots": "Первый эпизод каждого сезона",
  "search.monitorType.none": "Нет",
  "search.adding": "Добавление…",
  "search.request": "Запрос",
  "search.requesting": "Выполнение запроса…",
  "search.facetMovie": "Фильм",
  "search.facetSeries": "Сериал",
  "search.facetAnime": "Аниме",
  "search.metadataSearch": "Поиск по метаданным",
  "label.back": "Назад",
  "label.close": "Закрыть",
  "label.copy": "Копировать",
  "label.copied": "Скопировано",
  "label.dismiss": "Скрыть",
  "pwa.offline": "Вы не в сети. Некоторые функции могут быть недоступны.",
  "pwa.installApp": "Установить Scryer",
  "pwa.iosInstallHint":
    "Нажмите кнопку «Поделиться» и выберите «Добавить на экран «Домой»», чтобы установить приложение.",
  "smgUpgrade.deprecatedTitle": "Рекомендуется обновить Scryer",
  "smgUpgrade.deprecatedBody":
    "Поддержка этой версии Scryer скоро завершится. Обновите приложение, чтобы продолжить работу.",
  "smgUpgrade.blockedTitle": "Требуется обновление Scryer",
  "smgUpgrade.blockedBody":
    "Эта версия Scryer больше не поддерживается. Обновите приложение, чтобы продолжить работу.",
  "smgUpgrade.minimumVersion": "Минимальная поддерживаемая версия: {{version}}",
  "smgUpgrade.deadline": "Окончание поддержки: {{date}}",
  "smgUpdate.title": "Доступно обновление Scryer",
  "smgUpdate.body":
    "Вы используете версию {{current}}. Последняя версия: {{latest}}.",
  "smgUpdate.releaseNotes": "Примечания к выпуску",
  "title.addAndQueue": "Добавить и поставить в очередь",
  "title.addToCatalog": "Добавить в каталог",
  "title.name": "Название",
  "title.namePlaceholder": "Поиск в TVDB по названию",
  "title.facet": "Категория",
  "title.manageMovies": "Управление фильмами",
  "title.manageSeries": "Управление сериалами",
  "title.manageAnime": "Управление аниме",
  "title.monitored": "Отслеживается",
  "title.unmonitored": "Не отслеживается",
  "title.ended": "Завершено",
  "title.continuing": "Продолжается",
  "title.upcoming": "Скоро",
  "title.backToFacet": "Назад к разделу «{{facet}}»",
  "title.notFound": "Материал не найден.",
  "title.noPoster": "Нет постера",
  "title.addedAt": "Добавлено {{date}}",
  "title.monitorAction": "Отслеживать",
  "title.unmonitorAction": "Прекратить отслеживание",
  "title.filterPlaceholder": "Фильтр управляемых материалов",
  "title.loading": "Данные не загружены",
  "title.noManaged": "В этом разделе материалы не найдены.",
  "title.statusTemplate": "Загружено материалов: {{count}}.",
  "title.contextPanelTitle": "Сведения о материале",
  "title.contextTitleList": "Список материалов",
  "title.contextListDisclosure": "Список",
  "title.showTitleList": "Показать список",
  "title.sortBy": "Сортировка",
  "title.sortAscending": "По возрастанию",
  "title.sortDescending": "По убыванию",
  "title.sameFilmAsSeriesMovie":
    "Также отслеживается как фильм сериала {{titles}}.",
  "title.sameFilmAsMovieTitle": "Также отслеживается как фильм: {{titles}}.",
  "title.sameFilmBeforeAdd": "Уже отслеживается как фильм сериала {{titles}}.",
  "title.sameFilmMarker": "Также отслеживается как фильм",
  "title.hideTitleList": "Скрыть список",
  "title.contextForYouTitle": "Рекомендации",
  "title.contextForYouTop": "Лучшее",
  "title.contextPopular": "Популярное",
  "title.contextForYouTopMoviesThisWeek": "Лучшие фильмы недели",
  "title.contextForYouTopSeriesThisWeek": "Лучшие сериалы недели",
  "title.contextForYouTopAnimeThisWeek": "Лучшее аниме недели",
  "title.contextForYouGenre": "Потому что вам нравится жанр {{genre}}",
  "title.contextForYouTag": "Потому что вам нравится тег {{tag}}",
  "title.contextForYouAcclaimed": "Высоко оценённые — отсутствуют в библиотеке",
  "title.contextForYouCompleteCollection": "Дополните коллекцию",
  "title.contextForYouReasonTop": "Максимальное соответствие вашей библиотеке",
  "title.contextForYouReasonWeekly":
    "Популярно на этой неделе в вашей библиотеке",
  "title.contextForYouReasonGenre": "Соответствует вашей подборке «{{genre}}»",
  "title.contextForYouReasonTag": "Соответствует вашей подборке «{{tag}}»",
  "title.contextForYouReasonAcclaimed":
    "Высокий рейтинг и отсутствует в вашей библиотеке",
  "title.contextForYouReasonCollection":
    "Входит в коллекцию, которая у вас уже есть",
  "title.contextForYouEmptyTitle": "Рекомендаций пока нет",
  "title.contextForYouEmptyBody":
    "Добавьте материалы или просканируйте библиотеку, чтобы сформировать рекомендации.",
  "title.contextMoreLikeThis": "Похожие материалы",
  "title.contextBlockedReleases": "Заблокированные релизы",
  "title.contextAdded": "Добавлено",
  "title.columns": "Столбцы",
  "title.toggleColumns": "Настроить столбцы",
  "title.table.groupCore": "Основное",
  "title.table.groupRatings": "Рейтинги",
  "title.table.groupMedia": "Медиа",
  "title.table.groupOperational": "Система",
  "title.table.facet": "Категория",
  "title.table.library": "Библиотека",
  "title.table.monitored": "Отслеживается",
  "title.table.qualityTier": "Качество",
  "title.table.profile": "Профиль",
  "title.table.episodes": "Эпизоды",
  "title.table.year": "Год",
  "title.table.runtime": "Продолжительность",
  "title.table.avgRuntime": "Средняя продолжительность",
  "title.table.episodeProgressTooltip": "{{owned}} / {{total}} эпизодов",
  "title.table.episodeProgressExpectedTooltip":
    "{{onDisk}} / {{expected}} эпизодов (всего: {{total}})",
  "title.table.status": "Статус",
  "title.table.root": "Корневая папка",
  "title.table.popularity": "Популярность",
  "title.table.resolution": "Разрешение",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "Аудиокодек",
  "title.table.size": "Размер",
  "title.viewModeToggle": "Режим отображения",
  "title.viewModeCompact": "Компактный",
  "title.viewModePosterTable": "Список",
  "title.viewModePoster": "Постеры",
  "title.viewModeGraph": "Граф",
  "libraryGraph.regionLabel": "Граф библиотеки",
  "libraryGraph.resetView": "Вместить граф",
  "libraryGraph.clustersLabel": "Кластеры",
  "libraryGraph.clusterAroundTitle": "Вокруг «{{title}}»",
  "libraryGraph.unplaced": "Без кластера",
  "libraryGraph.collapsedCluster": "{{name}} (тайтлов: {{count}})",
  "libraryGraph.linkedBy": "Связь",
  "libraryGraph.empty":
    "Ни один тайтл в этом представлении пока не входит в граф библиотеки.",
  "libraryGraph.edgeKind.semantic": "Похожее",
  "libraryGraph.edgeKind.sequel": "Продолжение",
  "libraryGraph.edgeKind.prequel": "Приквел",
  "libraryGraph.edgeKind.coWatch": "Часто смотрят вместе",
  "libraryGraph.edgeKind.relation": "Связано",
  "libraryGraph.edgeKind.affinity": "Общий интерес: {{label}}",
  "libraryGraph.edgeKind.sharedTaste": "Общий интерес",
  "libraryGraph.edgeKind.other": "Связано",
  "libraryGraph.edgeKind.recommendation": "Рекомендовано",
  "libraryGraph.notBuilt": "Граф библиотеки ещё не построен.",
  "discovery.refusal.neighborTargetKeyUnsupported":
    "Это произведение нельзя исследовать дальше.",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "Это произведение не соответствует типу медиа этой библиотеки, поэтому его нельзя исследовать здесь.",
  "libraryGraph.moreLikeThisEmpty": "Похожих пока нет.",
  "libraryGraph.backToOverview": "Назад к обзору",
  "libraryGraph.findingMoreLikeThis": "Ищем похожие тайтлы…",
  "libraryGraph.reason.recommendedBy": "Рекомендуют: {{sources}}",
  "libraryGraph.reason.similarOn": "Похожее: {{sources}}",
  "libraryGraph.reason.shares": "Общее: {{terms}}",
  "libraryGraph.recommendationGroupsLabel": "Группы рекомендаций",
  "libraryGraph.notInLibrary": "Нет в вашей библиотеке",
  "libraryGraph.inLibrary": "В вашей библиотеке",
  "libraryGraph.focusedOutsideLibrary": "{{title}}, нет в вашей библиотеке",
  "libraryGraph.trailLabel": "Исследовано",
  "libraryGraph.canvasLabel":
    "Граф библиотеки. Стрелками переходите между тайтлами кластера, Enter открывает тайтл.",
  "title.bulkSelectionCount": "Выбрано: {{count}}",
  "title.bulkSelectionPanelTitle": "Множественный выбор",
  "title.bulkEditTitle": "Изменить выбранные материалы",
  "title.bulkEditDescription":
    "Применить изменения к {{count}} выбранным материалам.",
  "title.bulkDeleteTitle": "Удалить выбранные материалы",
  "title.bulkDeleteDescription":
    "Удалить из каталога {{count}} выбранных материалов.",
  "title.selectTitle": "Выбрать {{name}}",
  "title.selectAllTitles": "Выбрать все отображаемые материалы",
  "title.seasonMonitored": "Сезон отслеживается",
  "title.episodeMonitored": "Эпизод отслеживается",
  "title.seriesMovieMonitored": "Фильм из сериала отслеживается",
  "title.deleteFilesOnDisk": "Безвозвратно удалить файлы с диска",
  "title.seasonsAndEpisodes": "Сезоны и эпизоды",
  "title.noTrackedSeasons":
    "Для этого сериала пока не отслеживается ни один сезон.",
  "title.fetchingData": "Получение данных",
  "title.noFilesTracked": "Файлы не отслеживаются.",
  "title.noFilesTrackedHint":
    "Запустите сканирование библиотеки, чтобы обнаружить файлы на диске.",
  "title.configureRootFoldersHint":
    "Настройте корневые папки данных в параметрах категории перед сканированием этой библиотеки.",
  "title.invalidRootFoldersTitle":
    "Одна или несколько корневых папок недействительны.",
  "title.invalidRootFoldersHint":
    "Исправьте настроенные корневые папки данных в параметрах категории перед запуском сканирования библиотеки.",
  "title.configureRootFoldersButton": "Настроить корневые папки данных",
  "title.descriptionUnavailable": "Описание отсутствует.",
  "title.canon": "Канон",
  "title.mixed": "Смешанный",
  "title.specials": "Спецвыпуски",
  "title.seasonNumber": "Сезон {{number}}",
  "title.episodeRange": "Эпизоды {{start}}–{{end}}",
  "title.episodeCountOne": "{{count}} эпизод",
  "title.episodeCountOther": "{{count}} эпизодов",
  "title.contextReleaseSearchSummary":
    "{{releaseCount}} релизов · выполнен поиск по {{indexerCount}} индексаторам",
  "title.contextReleaseSearchProgress":
    "{{releaseCount}} релизов · {{done}}/{{total}} индексаторов",
  "title.contextReleaseSearchSummaryDetailed":
    "{{releaseCount}} релизов · поиск выполнен по {{searched}} из {{total}} индексаторов",
  "title.contextReleaseSearchIndexerFailures":
    "Ошибка в {{count}} индексаторах: {{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "Пропущено индексаторов: {{count}} ({{names}})",
  "title.contextReleaseSearchIndexerPartlySearched":
    "Индексаторов, опрошенных частично из-за лимита запросов: {{count}} ({{names}})",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}: следующий запрос возможен через {{seconds}} с",
  "title.noReleasesFound": "Для {{name}} релизы не найдены.",
  "title.searchNeedsDownloadClientTitle":
    "Для поиска требуется клиент загрузки",
  "title.searchNeedsDownloadClientDescription":
    "Настройте хотя бы один клиент загрузки, прежде чем использовать поиск или интерактивный поиск на этой странице.",
  "title.searchNeedsDownloadClientAction": "Открыть раздел «Клиенты загрузки»",
  "title.qualityProfile": "Профиль качества",
  "title.rootFolder": "Корневая папка",
  "title.catalogFilters.allRootFolders": "Все корневые папки",
  "title.catalogFilters.selectedCount": "Выбрано: {{count}}",
  "title.catalogFilters.minimumYear": "Минимальный год выпуска",
  "title.catalogFilters.maximumYear": "Максимальный год выпуска",
  "title.catalogFilters.loadError": "Не удалось обновить параметры фильтра.",
  "title.catalogFilters.retry": "Повторить загрузку параметров фильтра",
  "title.defaultRootFolder": "По умолчанию ({{path}})",
  "title.inheritDefault": "Наследовать значение по умолчанию",
  "title.inheritQualityProfile": "Наследовать ({{name}})",
  "title.monitoredSection": "Отслеживаемые материалы: {{facet}}",
  "title.searchReleasesAction": "Искать релизы",
  "title.queueLatest": "Добавить последний релиз в очередь",
  "search.addConfigRequiredAudio": "Обязательный язык аудио",
  "search.addConfigPreferredAudio": "Предпочитаемый язык аудио",
  "search.addConfigAudioChoose": "Выбрать языки",
  "search.addConfigAudioRequireNone": "Не требовать",
  "title.preferredAudioLanguages": "Предпочитаемые языки аудио",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Scryer не знает этот язык аудио.",
  "lists.refusal.routeAudioLanguageUnknown":
    "Scryer не знает язык аудио маршрута.",
  "requests.requestedAudioLanguages": "Запрошенные языки аудио",
  "requests.requestedRequiredAudio": "Обязательные: {{languages}}",
  "requests.requestedPreferredAudio": "Предпочитаемые: {{languages}}",
  "title.requiredAudioLanguages": "Требуемые языки аудио",
  "title.originalAudioLanguagePerTitle":
    "Язык оригинала (для каждого произведения)",
  "title.requiredAudioLanguagesFacetInfo":
    "Эти языки учитываются при выборе релиза и проверке импортируемых файлов для данной категории.",
  "title.fixMatchHeading": "Исправить соответствие метаданных",
  "title.fixMatchAction": "Исправить соответствие",
  "title.fixMatchDescriptionMovie":
    "Исправить соответствие фильма в TVDB, сохранив локальное название и имя папки без изменений.",
  "title.fixMatchDescriptionSeries":
    "Исправить соответствие в TVDB для этого материала. Локальное название и имя папки останутся без изменений.",
  "title.fixMatchDialogTitle": "Исправление соответствия",
  "title.fixMatchDialogDescription":
    "Исправить соответствие в TVDB для {{name}}. Локальное название и имя папки останутся без изменений. Для сериалов и аниме сезоны и эпизоды будут перестроены автоматически.",
  "title.fixMatchUnnamed": "этого материала",
  "title.fixMatchSearchPlaceholder": "Поиск материалов в TVDB",
  "title.fixMatchCurrentTvdbId": "Текущий идентификатор TVDB",
  "title.fixMatchCurrentTvdbNone": "отсутствует",
  "title.fixMatchSearching": "Поиск метаданных…",
  "title.fixMatchNoResults": "Совпадений по метаданным не найдено.",
  "title.fixMatchSelected": "Выбрано",
  "title.fixMatchChoose": "Выбрать",
  "title.fixMatchApplying": "Исправление соответствия…",
  "title.fixMatchApply": "Применить соответствие",
  "title.fixMatchSearchFailed": "Не удалось выполнить поиск метаданных.",
  "title.fixMatchApplyFailed": "Не удалось исправить соответствие материала.",
  "title.changeFolderHeading": "Изменить папку",
  "title.changeFolderDescription":
    "Исправьте, какой существующей папкой владеет этот материал. Файлы не перемещаются.",
  "title.changeFolderAction": "Изменить папку",
  "title.changeFolderDialogTitle": "Изменить папку",
  "title.changeFolderDialogDescription":
    "Выберите папку, которая относится к «{{name}}». Scryer переназначит владение и повторно просканирует папку; файлы не перемещаются.",
  "title.changeFolderLibrary": "Библиотека",
  "title.changeFolderCurrentFolder": "Текущая папка",
  "title.changeFolderCurrentFolderUnknown": "Отобразится после выбора папки",
  "title.changeFolderCurrentRoot": "Текущий корневой каталог",
  "title.changeFolderCurrentRootUnknown": "Неизвестно",
  "title.changeFolderRootLabel": "Корневой каталог",
  "title.changeFolderRootScopeHelp":
    "Выбрать можно только папки внутри корневых каталогов библиотеки этого материала.",
  "title.changeFolderNoRoots":
    "В библиотеке этого материала нет корневых каталогов для просмотра.",
  "title.changeFolderBrowseLoading": "Загрузка папок…",
  "title.changeFolderBrowseEmpty": "Здесь нет вложенных папок.",
  "title.changeFolderBrowseFailed": "Не удалось получить список папок.",
  "title.changeFolderUp": "На уровень выше",
  "title.changeFolderOpen": "Открыть",
  "title.changeFolderSelectPrompt":
    "Выберите папку, чтобы увидеть предварительный просмотр изменения.",
  "title.changeFolderPreviewLoading": "Проверка выбранной папки…",
  "title.changeFolderPreviewFailed":
    "Не удалось выполнить предварительный просмотр смены папки.",
  "title.changeFolderSelectedFolder": "Выбранная папка",
  "title.changeFolderOwnershipUnowned":
    "Эта папка не принадлежит ни одному материалу.",
  "title.changeFolderOwnershipThisTitle":
    "Этот материал уже владеет данной папкой.",
  "title.changeFolderOwnershipAnother": "Этой папкой владеет «{{name}}».",
  "title.changeFolderNoOpHelp":
    "Ничего не будет отправлено. Выберите другую папку или закройте это окно.",
  "title.changeFolderTrackedMediaCurrent":
    "Отслеживаемых медиафайлов в текущей папке: {{count}}",
  "title.changeFolderTrackedMediaSelected":
    "Отслеживаемых медиафайлов в выбранной папке: {{count}}",
  "title.changeFolderNoFilesMoved":
    "Файлы не будут перемещены. Изменятся только соответствие папки и производные от него связи медиафайлов.",
  "title.changeFolderConflictHeading":
    "Эта папка уже принадлежит другому материалу",
  "title.changeFolderChooseResolution":
    "Выберите «Обменять папки» или «Забрать папку», чтобы продолжить.",
  "title.changeFolderSwapAction": "Обменять папки",
  "title.changeFolderSwapExplanation":
    "«{{owner}}» получает текущую папку этого материала, а этот материал получает {{folder}}. Оба материала будут просканированы повторно.",
  "title.changeFolderTakeOverAction": "Забрать папку",
  "title.changeFolderTakeOverExplanation":
    "Этот материал получает {{folder}}. «{{owner}}» останется без папки, станет несопоставленным и потребует восстановления в разделе «Ожидающие импорта».",
  "title.changeFolderConfirm": "Изменить папку",
  "title.changeFolderApplying": "Изменение папки…",
  "title.changeFolderApplyFailed": "Не удалось изменить соответствие папки.",
  "title.changeFolderOutcomeAssigned": "«{{name}}» теперь владеет {{folder}}.",
  "title.changeFolderOutcomeSwapped":
    "«{{name}}» и «{{other}}» обменялись папками.",
  "title.changeFolderOutcomeAlreadyOwned":
    "«{{name}}» уже владел этой папкой; ничего не изменилось.",
  "title.changeFolderDetachedMedia":
    "Отсоединено связей медиафайлов: {{count}}.",
  "title.changeFolderScanSummary":
    "Сканирование: просмотрено {{scanned}} • сопоставлено {{matched}} • импортировано {{imported}} • без соответствия {{unmatched}}",
  "title.changeFolderDisplacedNote":
    "«{{name}}» потерял папку {{folder}} и теперь не сопоставлен. Восстановите его в разделе «Ожидающие импорта», где он отображается с причиной «Владение папкой изменено пользователем».",
  "pendingImports.title": "Ожидающие импорта",
  "pendingImports.description":
    "Устраните несопоставленные элементы на диске для категории {{facet}}, выбрав правильное соответствие в метаданных.",
  "pendingImports.unresolvedCountOne": "1 неразрешённый элемент",
  "pendingImports.unresolvedCountOther": "{{count}} неразрешённых элементов",
  "pendingImports.loading": "Загрузка ожидающих импорта…",
  "pendingImports.loadFailed": "Не удалось загрузить ожидающие импорты.",
  "pendingImports.empty": "Для этой категории нет ожидающих импортов.",
  "pendingImports.path": "Путь",
  "pendingImports.searchPlaceholder": "Поиск материалов в метаданных",
  "pendingImports.searching": "Поиск метаданных…",
  "pendingImports.searchFailed": "Не удалось выполнить поиск по метаданным.",
  "pendingImports.noSearchResults": "Совпадений в метаданных не найдено.",
  "pendingImports.searchAction": "Найти и сопоставить",
  "pendingImports.match": "Сопоставить",
  "pendingImports.ignoredSection": "Игнорируемые импорты",
  "pendingImports.ignore": "Игнорировать",
  "pendingImports.ignoreConfirmTitle": "Игнорировать импорт?",
  "pendingImports.selectItem": "Выбрать {{name}}",
  "pendingImports.selectAll": "Выбрать все импорты",
  "pendingImports.bulkIgnoreConfirmTitle": "Игнорировать выбранные импорты?",
  "pendingImports.bulkIgnoreConfirmDescription":
    "Переместить выбранные импорты ({{count}}) в игнорируемые?",
  "pendingImports.bulkIgnoreResult":
    "Проигнорировано: {{ignored}}; ошибок: {{failed}}.",
  "pendingImports.ignoreSuccess": "Импорт для {{name}} был проигнорирован.",
  "pendingImports.ignoreFailed": "Не удалось проигнорировать ожидающий импорт.",
  "pendingImports.resolveSuccess":
    "Ожидающий импорт для {{name}} успешно обработан.",
  "pendingImports.resolveFailed": "Не удалось обработать ожидающий импорт.",
  "pendingImports.prev": "Предыдущая",
  "pendingImports.next": "Следующая",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "Библиотека:",
  "pendingImports.knownTitle": "Известное название:",
  "pendingImports.reason.title_already_owns_another_folder":
    "Материал уже связан с другой папкой",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "Владение папкой изменено пользователем",
  "pendingImports.folderOwnershipChangedHelp":
    "Эта папка была передана другому материалу, поэтому у текущего материала папки больше нет. Откройте материал и укажите правильную папку через «Изменить папку» либо скройте этот элемент с помощью «Игнорировать».",
  "pendingImports.ownershipConflictHelp":
    "Этот тайтл связан с папкой {{folder}}. Переместите файлы из этой папки туда или удалите дублирующую папку, затем повторите сканирование.",
  "pendingImports.bindEpisodes": "Связать эпизоды",
  "pendingImports.bindPreviewLoadFailed":
    "Не удалось загрузить предварительный просмотр связывания",
  "pendingImports.bindFailed": "Не удалось связать ожидающий импорт.",
  "pendingImports.selectAtLeastOneEpisode": "Выберите хотя бы один эпизод.",
  "pendingImports.loadingEpisodeBindings": "Загрузка связей эпизодов...",
  "pendingImports.parsedHints": "Распознанные данные:",
  "pendingImports.parsedHintSeason": " сезон {{season}}",
  "pendingImports.parsedHintEpisodes": " • эпизоды {{episodes}}",
  "pendingImports.parsedHintAbsolute": " • абсолютная нумерация {{absolute}}",
  "pendingImports.useSuggested": "Использовать предложенное",
  "pendingImports.specials": "Спецвыпуски",
  "pendingImports.seasonNumber": "Сезон {{number}}",
  "pendingImports.selectSeason": "Выбрать сезон",
  "pendingImports.bindSelectedEpisodes": "Связать выбранные эпизоды",
  "pendingImports.episodeNumberLabel": "Эпизод {{number}}",
  "tvdb.searchResults": "Результаты поиска TVDB",
  "tvdb.searchPrompt": "Введите название выше, чтобы выполнить поиск в TVDB.",
  "tvdb.searchByTvdb": "Поиск в TVDB",
  "nzb.searchResultsFor": "Результаты NZB для {{name}}",
  "nzb.audioLanguagePreferred": "Предпочтительный язык",
  "nzb.audioLanguagePreferredRank": "Предпочтительный язык №{{rank}}",
  "nzb.audioLanguageNotPreferred": "Нет предпочтительного языка",
  "nzb.audioLanguageOptionalHits": "+{{count}} доп.",
  "nzb.audioLanguageHint":
    "Положение этого релиза относительно предпочтений языка аудио",
  "nzb.noResultsYet": "Совпадений среди релизов пока нет.",
  "nzb.searchFailed": "Ошибка поиска релизов.",
  "nzb.queue": "Добавить в очередь",
  "nzb.queueAdditionalFile": "Добавить в очередь как дополнительный файл",
  "nzb.noConsideredResults": "Ни один релиз не соответствует профилю качества.",
  "nzb.showScoringLog": "Показать журнал оценки",
  "nzb.hideScoringLog": "Скрыть журнал оценки",
  "nzb.score": "Оценка",
  "nzb.size": "Размер",
  "nzb.scoringLog": "Журнал оценки",
  "nzb.total": "Итого",
  "media.posterAlt": "Постер: {{name}}",
  "media.posterCountdown.leavingToday": "Удаление сегодня",
  "media.posterCountdown.leavingTomorrow": "Удаление завтра",
  "media.posterCountdown.leavingInDays": "Удаление через {{count}} дней",
  "media.posterCountdown.leavingInDays.one": "Удаление через {{count}} день",
  "media.posterCountdown.leavingInDays.few": "Удаление через {{count}} дня",
  "media.posterCountdown.leavingInDays.many": "Удаление через {{count}} дней",
  "activity.filterBarLabel": "Фильтр активности загрузок",
  "activity.import": "Импорт",
  "activity.activity": "Активность",
  "activity.history": "История",
  "activity.jobs": "Задания",
  "activity.jobs.running": "Выполняются сейчас",
  "activity.jobs.noRunning": "Нет выполняющихся заданий.",
  "activity.jobs.noHistory": "Нет завершённых запусков, подходящих под эти фильтры.",
  "activity.jobs.runsInScryer": "Выполняется в Scryer",
  "activity.jobs.runsOnWorker": "Выполняется на {{worker}}",
  "activity.jobs.finishesAt": "Ожидаемое завершение {{value}}",
  "activity.jobs.pause": "Приостановить",
  "activity.jobs.resume": "Возобновить",
  "activity.jobs.cancel": "Отменить",
  "activity.jobs.controlFailed": "Не удалось изменить задание.",
  "activity.jobs.services.title": "Фоновые службы",
  "activity.jobs.services.wantedWalk": "Обход разыскиваемого",
  "activity.jobs.services.titleHydration": "Метаданные тайтлов",
  "activity.jobs.services.posterOverlays": "Наложения на постеры",
  "activity.jobs.services.mediaServerPlayback":
    "Сопоставление с медиасерверами",
  "activity.jobs.services.downloadQueue": "Очередь загрузок",
  "activity.jobs.services.weaverBridge": "Мост Weaver",
  "activity.jobs.services.jobScheduler": "Планировщик заданий",
  "activity.jobs.services.libraryRefresh": "Обновление библиотек",
  "activity.jobs.services.artworkSchedule": "Кодирование обложек",
  "activity.jobs.services.fullHashBackfill": "Досчёт полных хешей",
  "activity.jobs.services.subtitleSchedule": "Поиск субтитров",
  "activity.jobs.services.autoBackupSchedule":
    "Автоматическое резервное копирование",
  "activity.jobs.services.customJobSchedule": "Запланированные скрипты",
  "activity.jobs.services.manualImports": "Ручной импорт",
  "activity.jobs.services.downloadDeletes": "Удаление загрузок",
  "activity.jobs.services.notifications": "Уведомления",
  "activity.jobs.services.navigationBadges": "Значки навигации",
  "activity.jobs.services.storageCapacity": "Место на дисках",
  "activity.jobs.services.lifecyclePlaybackWatch":
    "Отслеживание воспроизведения для жизненного цикла",
  "activity.jobs.services.runtimeHealth": "Состояние среды выполнения",
  "activity.jobs.services.imageCache": "Кэш изображений",
  "activity.jobs.services.state.idle": "Простаивает",
  "activity.jobs.services.state.working": "Работает",
  "activity.jobs.services.state.waiting": "Ожидает",
  "activity.jobs.services.state.failing": "Сбоит",
  "activity.jobs.services.lastActivity": "Последняя активность {{value}}",
  "activity.jobs.services.nextWake": "Следующий запуск {{value}}",
  "activity.jobs.services.noActivity": "Нет активности с запуска Scryer",
  "activity.jobs.filter.kind": "Задание",
  "activity.jobs.filter.allKinds": "Все задания",
  "activity.jobs.filter.state": "Состояние",
  "activity.jobs.filter.allStates": "Все состояния",
  "activity.jobs.filter.starter": "Кем запущено",
  "activity.jobs.filter.allStarters": "Кем угодно",
  "activity.jobs.filter.servicePasses": "Показывать проходы служб",
  "activity.jobs.starter.user": "Пользователем",
  "activity.jobs.starter.schedule": "По расписанию",
  "activity.jobs.starter.system": "Scryer",
  "activity.jobs.progress.items": "Элементы: {{done}} из {{total}}",
  "activity.jobs.progress.files": "Файлы: {{done}} из {{total}}",
  "activity.jobs.progress.titles": "Тайтлы: {{done}} из {{total}}",
  "activity.jobs.progress.bytes": "{{done}} из {{total}}",
  "activity.jobs.progress.frames": "Кадры: {{done}} из {{total}}",
  "activity.jobs.progressDone.items": "Элементы: {{done}}",
  "activity.jobs.progressDone.files": "Файлы: {{done}}",
  "activity.jobs.progressDone.titles": "Тайтлы: {{done}}",
  "activity.jobs.progressDone.bytes": "{{done}}",
  "activity.jobs.progressDone.frames": "Кадры: {{done}}",
  "activity.jobs.refusal.notActive": "Это задание уже завершилось.",
  "activity.jobs.refusal.notCancellable": "Это задание нельзя отменить.",
  "activity.jobs.refusal.notPausable": "Это задание нельзя приостановить.",
  "activity.jobs.refusal.notPaused": "Это задание не приостановлено.",
  "activity.jobs.refusal.cancelRequested": "Это задание уже отменяется.",
  "activity.jobs.refusal.controlDenied": "Изменить это задание может только тот, кто его запустил, или администратор.",
  "activity.jobs.refusal.sharedCancelDenied": "Это задание выполняется для всех пользователей, поэтому отменить его может только администратор.",
  "activity.jobs.outcome.cancelled": "Отменено",
  "activity.jobs.outcome.abandoned": "Остановлено без сообщения о результате",
  "activity.jobs.queuePosition": "№ {{position}} в очереди · {{reason}}",
  "transcoding.job.reason.passFailed":
    "Кодирование раз за разом завершалось ошибкой.",
  "transcoding.job.reason.passRefused":
    "Обработчик отказался выполнять кодирование.",
  "transcoding.job.reason.workerRefused": "Обработчик не принял задание.",
  "transcoding.job.reason.sourceSizeOutOfRange":
    "Исходный файл больше или меньше, чем принимает обработчик.",
  "transcoding.job.reason.sourceUnreadable":
    "Не удалось прочитать исходный файл.",
  "transcoding.job.reason.sourceChanged":
    "Размер исходного файла изменился после постановки задания в очередь.",
  "transcoding.job.reason.sourceMoved":
    "Исходный файл был заменён, перемещён или удалён после постановки задания в очередь.",
  "transcoding.job.reason.assemblyUnavailable":
    "Все части получены, но этот Scryer пока не умеет объединять их в один файл.",
  "transcoding.job.reason.assemblyFailed":
    "Не удалось объединить части в один файл.",
  "transcoding.job.reason.scratchUnavailable":
    "Не удалось использовать временную папку Scryer для перекодирования.",
  "transcoding.job.reason.waitingForScratchSpace":
    "Ожидание свободного места во временной папке Scryer для перекодирования.",
  "transcoding.job.reason.pausedByOperator": "Приостановлено администратором.",
  "transcoding.job.reason.pausedBySchedule":
    "Приостановлено вне расписания перекодирования.",
  "transcoding.job.reason.pausedByPauseSwitch":
    "Приостановлено, так как перекодирование приостановлено.",
  "transcoding.job.reason.waitingForSchedule":
    "Ожидает, пока это разрешит расписание перекодирования.",
  "transcoding.job.reason.waitingForPauseSwitch":
    "Ожидает возобновления перекодирования.",
  "transcoding.job.reason.waitingForWorker": "Ожидает подключения обработчика.",
  "transcoding.job.reason.waitingForFreeWorker":
    "Ожидает свободного обработчика.",
  "transcoding.job.reason.waitingForCapableWorker":
    "Ожидает обработчик с кодировщиком профиля.",
  "transcoding.job.reason.waitingForTenBitEncoder": "Ожидает обработчик, чей кодировщик записывает 10-битное видео.",
  "transcoding.job.reason.waitingForNewerWorker": "Ожидает обработчик, достаточно новый для этой задачи.",
  "transcoding.job.reason.attachmentsLost": "В закодированном файле нет вложений, которые есть в источнике.",
  "transcoding.job.reason.guardBitDepth": "Кодировщик не может записать битовую глубину профиля для этого источника.",
  "transcoding.job.reason.guardFilter": "В ffmpeg обработчика нет фильтра, нужного для кодирования.",
  "transcoding.job.reason.guardSubtitle": "ffmpeg рабочего узла не может преобразовать дорожку субтитров, нужную для кодирования.",
  "transcoding.job.reason.waitingInQueue":
    "Ожидает завершения предыдущих заданий.",
  "transcoding.job.reason.waitingForWorkerReturn":
    "Ожидает повторного подключения своего обработчика.",
  "transcoding.job.phase.encoding": "Кодирование",
  "transcoding.job.phase.assembling": "Объединение частей",
  "transcoding.job.source.mapped":
    "Читает источник из хранилища, подключённого на хосте воркера.",
  "transcoding.job.source.link": "Читает источник через соединение.",
  "transcoding.job.source.linkFallback":
    "Читает источник через соединение: {{reason}}",
  "transcoding.job.sourceFallback.invalid": "сопоставленный путь непригоден",
  "transcoding.job.sourceFallback.inScratch":
    "сопоставленный путь находится в рабочей папке воркера",
  "transcoding.job.sourceFallback.notFound": "сопоставленный файл не найден",
  "transcoding.job.sourceFallback.notAFile":
    "сопоставленный путь не является файлом",
  "transcoding.job.sourceFallback.permissionDenied":
    "воркеру запрещено читать сопоставленный файл",
  "transcoding.job.sourceFallback.sizeDiffers":
    "размер сопоставленного файла отличается",
  "transcoding.job.sourceFallback.sampleDiffers":
    "содержимое сопоставленного файла отличается",
  "transcoding.job.sourceFallback.ioError":
    "не удалось прочитать сопоставленный файл",
  "transcoding.job.sourceFallback.timedOut":
    "чтение сопоставленного файла заняло слишком много времени",
  "transcoding.job.sourceFallback.readFailed":
    "сопоставленный файл перестал читаться во время прохода",
  "transcoding.job.sourceFallback.failedEarlier":
    "сопоставленный файл дал сбой на одном из прошлых проходов",
  "transcoding.job.sourceFallback.sourceUnreadable":
    "Scryer не смог прочитать источник, чтобы проверить его",
  "transcoding.job.sourceFallback.proofMalformed":
    "сохранённое доказательство содержимого источника повреждено",
  "activity.importFilter.pending": "Ожидание",
  "activity.importFilter.blocked": "Заблокировано",
  "activity.importFilter.failed": "Ошибка",
  "activity.activityFilter.downloading": "Загружается",
  "activity.activityFilter.queued": "В очереди",
  "activity.activityFilter.paused": "Приостановлено",
  "activity.activityFilter.postProcessing": "Постобработка",
  "activity.activityFilter.seeding": "Раздаётся",
  "activity.historyFilter.all": "Все",
  "activity.scryerSubmitted": "Отправлено Scryer",
  "activity.selectAllImportItems": "Выбрать все элементы импорта",
  "activity.selectImportItem": "Выбрать элемент импорта",
  "activity.selectedImportCount": "Выбрано: {{count}}",
  "activity.importEmpty": "Нет элементов для импорта.",
  "activity.activityEmpty": "Нет активных загрузок.",
  "activity.queueStale":
    "Данные очереди устарели. Отображаются результаты последнего успешного обновления.",
  "queue.title": "Название",
  "queue.client": "Клиент",
  "queue.status": "Статус",
  "queue.source": "Источник",
  "queue.progress": "Прогресс",
  "queue.size": "Размер",
  "queue.state.queued": "В очереди",
  "queue.state.downloading": "Загружается",
  "queue.state.verifying": "Проверка",
  "queue.state.repairing": "Восстановление",
  "queue.state.extracting": "Распаковка",
  "queue.state.postProcessing": "Постобработка",
  "queue.state.paused": "Приостановлено",
  "queue.state.completed": "Завершено",
  "queue.state.importing": "Импортируется",
  "queue.state.importPending": "Ожидает импорта",
  "queue.state.importBlocked": "Импорт заблокирован",
  "queue.state.failed": "Ошибка",
  "queue.state.ignored": "Игнорируется",
  "queue.state.unknown": "Неизвестно",
  "queue.manualImport": "Ручной импорт",
  "queue.manualImporting": "Постановка в очередь…",
  "queue.transfer.copying": "Копирование",
  "queue.transfer.extracting": "Извлечение",
  "queue.transfer.finalizing": "Завершение",
  "queue.manualImportQueued": "Ручной импорт добавлен в очередь.",
  "queue.manualImportFailed": "Ошибка ручного импорта.",
  "queue.manualImportMultipleEpisodes": "Несколько эпизодов в этом файле",
  "queue.manualImportMultipleEpisodesLabel":
    "Назначить этому файлу несколько эпизодов",
  "queue.manualImportApplySuggestions": "Применить предложения ко всем",
  "queue.manualImportApplySuggestionsSelected":
    "Применить предложения к выбранным",
  "queue.manualImportSelectAll": "Выбрать все",
  "queue.manualImportSelectNone": "Снять выбор",
  "queue.manualImportSelectInvert": "Инвертировать выбор",
  "queue.manualImportSelectMatching": "Выбрать совпадающие",
  "queue.manualImportSelectMatchingLabel": "Имя файла содержит…",
  "queue.manualImportSelectedCount": "Выбрано: {{count}}",
  "queue.manualImportSkipSelected": "Пропустить выбранные",
  "queue.manualImportAssignSelected": "Назначить цель выбранным…",
  "queue.manualImportVerdict.UPGRADE": "Улучшение",
  "queue.manualImportVerdict.EQUAL": "То же качество",
  "queue.manualImportVerdict.DOWNGRADE": "Ухудшение",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "Новый файл",
  "queue.manualImportVerdictEstimated": "оценка",
  "queue.removeFailed": "Удалить ошибочные",
  "queue.manualImportTooltip":
    "Ручной импорт доступен для элементов очереди, требующих внимания.",
  "queue.releaseTitle": "Релиз",
  "queue.blockReason": "Причина блокировки",
  "queue.blockReasonFallbackUnassigned":
    "Автоматический импорт не смог определить материал в библиотеке. Назначьте материал, чтобы продолжить.",
  "queue.blockReasonFallbackEpisodic":
    "Автоматический импорт не смог определить уникальное соответствие сезона и эпизода. Откройте ручной импорт и укажите правильные сезон и эпизод.",
  "queue.blockReasonFallbackReview":
    "Автоматический импорт требует проверки. Откройте ручной импорт и подтвердите сопоставление файлов, чтобы продолжить.",
  "queue.errorCode": "Код ошибки",
  "queue.showDetails": "Показать подробности",
  "queue.hideDetails": "Скрыть подробности",
  "queue.assignTitle": "Назначить материал",
  "queue.reassignTitle": "Изменить материал",
  "queue.assignTitleTitle": "Назначение материала для загрузки",
  "queue.assignTitleDescription":
    "Выберите материал из библиотеки, которому принадлежит эта заблокированная загрузка. После назначения Scryer повторно проверит импорт.",
  "queue.assignTitlePlaceholder": "Поиск материалов...",
  "queue.assignTitleResults": "Подходящие материалы",
  "queue.assignTitleEmpty": "Подходящие материалы не найдены.",
  "queue.assignTitleQueued":
    "Материал назначен. Импорт будет повторно проверен.",
  "queue.assignTitleFailed": "Не удалось назначить материал.",
  "queue.assignTitleBeforeImport":
    "Назначьте материал перед запуском ручного импорта.",
  "queue.ignore": "Игнорировать",
  "queue.dismissImportWarning": "Скрыть предупреждение — сохранить раздачу",
  "queue.resumeImportTracking": "Возобновить отслеживание импорта",
  "queue.state.importDismissed": "Предупреждение импорта скрыто",
  "activity.importFilter.dismissed": "Скрытые предупреждения",
  "queue.importTrackingFailed": "Не удалось изменить отслеживание импорта.",
  "queue.importDismissedSuccess":
    "Предупреждение скрыто. Торрент, раздача и файлы не изменены. Возобновить отслеживание можно в разделе «Скрытые предупреждения».",
  "queue.importTrackingResumed":
    "Отслеживание импорта возобновлено. Обычные проверки импорта сохраняются.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "Скрыть можно только заблокированный импорт, возобновить — только скрытый. Обновите очередь и повторите действие.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "У загрузки нет подтверждённой истории добавления Scryer. Релиз не заблокирован, данные не удалены, повторный поиск не запрошен.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "Этот элемент клиента теперь относится к другой загрузке. Обновите очередь и повторите действие.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "Эта загрузка уже импортирована, завершилась ошибкой или проигнорирована, поэтому её предупреждение больше нельзя изменить.",
  "queue.ignoreSuccess": "Загрузка проигнорирована.",
  "queue.ignoreFailed": "Не удалось проигнорировать загрузку.",
  "queue.releaseHeldSources": "Освободить удерживаемые источники",
  "queue.releaseHeldSourcesConfirmTitle": "Освободить удерживаемые источники?",
  "queue.releaseHeldSourcesConfirmDescription":
    "{{download}} в {{client}} импортирован, но источники всё ещё удерживаются. Освобождение снимает удержание со всех импортов этой загрузки. Временные папки распаковки удаляются, только если все видео в них импортированы и они больше нигде не используются.",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}} настроен удалять завершённые загрузки. Как только Scryer подтвердит импорт, эта загрузка и её файлы будут удалены из клиента загрузок.",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}} настроен сохранять завершённые загрузки, поэтому эта загрузка останется в клиенте загрузок.",
  "queue.releaseHeldSourcesSuccess": "Удерживаемые источники освобождены.",
  "queue.releaseHeldSourcesFailed":
    "Не удалось освободить удерживаемые источники.",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "Источники сохраняются из-за субтитров, которые ещё требуют внимания. Освобождение прекращает ожидание и снимает предупреждение.",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "Источники сохраняются, потому что удаление файлов, заменённых этим импортом, не завершилось.",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "Не удалось распаковать архивы этой загрузки, и нераспакованные архивы так и не были импортированы. Освобождение отмечает загрузку импортированной, позволяя клиенту загрузок удалить её, только если доказано, что импортирован каждый ожидаемый файл; всё, что не было импортировано, удаляется вместе с ней.",
  "queue.releaseHeldSourcesReasonUnknown":
    "У Scryer нет записи о том, почему эти источники удерживаются. Освобождение отмечает загрузку импортированной, позволяя клиенту загрузок удалить её, только если доказано, что импортирован каждый ожидаемый файл; всё, что не было импортировано, удаляется вместе с ней.",
  "queue.releaseHeldSourcesTitles": "Освобождение затрагивает: {{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}} удаляет завершённые загрузки после выполнения требований раздачи. Как только Scryer подтвердит импорт, эта загрузка и её файлы будут удалены по окончании раздачи.",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "Scryer не удалось определить, что {{client}} сделает с этой загрузкой после освобождения.",
  "queue.releaseHeldSourcesAwaitingImport":
    "Удерживаемые источники освобождены. Загрузка импортирована не полностью, поэтому она возвращена к импорту и ничего не удалено.",
  "queue.releaseHeldSourcesNotSettled":
    "Удерживаемые источники освобождены, но загрузку не удалось обновить. Освободите ещё раз, чтобы завершить.",
  "queue.releaseHeldSourcesUnproven":
    "Удерживаемые источники освобождены, но ничто не доказывает, что импортирован каждый файл загрузки, поэтому она не отмечена импортированной и ничего не очищено. Импортируйте остальное или удалите её сами.",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "Удерживаемые источники освобождены, но загрузка не была завершена, и ничего не было очищено.",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "Некоторые временные папки распаковки сохранены: {{reasons}}.",
  "queue.releaseHeldSourcesPreservedNotOwned":
    "не удалось подтвердить владельца",
  "queue.releaseHeldSourcesPreservedUnsafe":
    "неожиданное или нечитаемое содержимое",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo":
    "содержит видео, которое не было импортировано",
  "queue.releaseHeldSourcesPreservedInUse": "ещё нужна другому импорту",
  "queue.releaseHeldSourcesPreservedUnverified":
    "не удалось подтвердить импортированные файлы",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "не удалось удалить",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "импорт загрузки не подтверждён",
  "queue.releaseHeldSourcesPreservedLookupIncomplete":
    "не все папки удалось проверить",
  "queue.markFailedSearchAgain": "Заблокировать, удалить данные и искать снова",
  "queue.markFailedOnly": "Заблокировать и удалить данные",
  "queue.markFailedSearchSuccess":
    "Запрошены блокировка и удаление данных; повторный поиск включён.",
  "queue.markFailedOnlySuccess":
    "Запрошены блокировка и удаление данных без повторного поиска.",
  "queue.markFailedFailed": "Не удалось пометить загрузку как ошибочную.",
  "queue.bulkIgnoreSuccess": "Проигнорировано загрузок: {{count}}.",
  "queue.bulkIgnorePartial":
    "Проигнорировано загрузок: {{count}}, ошибок: {{failed}}.",
  "queue.bulkIgnoreFailed": "Не удалось проигнорировать выбранные загрузки.",
  "queue.pause": "Приостановить",
  "queue.pauseSuccess": "Загрузка приостановлена.",
  "queue.pauseFailed": "Не удалось приостановить загрузку.",
  "queue.resume": "Продолжить",
  "queue.resumeSuccess": "Загрузка возобновлена.",
  "queue.resumeFailed": "Не удалось возобновить загрузку.",
  "queue.deleting": "Удаление…",
  "queue.deleteQueued": "Удаление из клиента загрузки поставлено в очередь.",
  "queue.deleteFailed": "Не удалось удалить загрузку из клиента загрузки.",
  "queue.removeFromDownloader": "Удалить из клиента загрузки",
  "queue.deleteConfirmTitle": "Удаление из клиента загрузки",
  "queue.deleteConfirmDescription":
    "Удалить эту загрузку из клиента? После подтверждения удаления она будет проигнорирована.",
  "queue.bulkDeleteQueued":
    "Удаление из клиента поставлено в очередь для {{count}} загрузок.",
  "queue.bulkDeletePartial":
    "Удаление поставлено в очередь для {{count}} загрузок; ошибок: {{failed}}.",
  "queue.bulkDeleteFailed": "Не удалось удалить выбранные загрузки.",
  "queue.bulkDeleteConfirmTitle": "Удалить выбранные загрузки из клиента",
  "queue.bulkDeleteConfirmDescription":
    "Удалить {{count}} выбранных загрузок из клиента? После успешного удаления они будут проигнорированы.",
  "queue.manualUnavailableForResult":
    "Ручная обработка недоступна для этого результата.",
  "importHistory.retry": "Повторить импорт",
  "importHistory.retryHelp":
    "Повторно проверяет уже загруженные файлы с текущим назначением и профилем качества. Не запускает повторную загрузку.",
  "importHistory.retryWithPassword": "Повторить импорт с паролем",
  "importHistory.passwordRequired": "Требуется пароль",
  "importHistory.passwordPlaceholder": "Пароль архива",
  "importHistory.retrySuccess": "Повторный импорт запущен",
  "system.title": "Состояние системы",
  "system.diagnosticsBundle.download": "Скачать диагностический пакет",
  "system.diagnosticsBundle.preparing": "Подготовка диагностики…",
  "system.diagnosticsBundle.helper":
    "Журналы, метрики и сводка настроек в одном файле для разработчика. Пакет очищается по мере возможности, и его можно безопасно отправить в тикете Discord, но публиковать его в issues на GitHub или в публичных каналах Discord не рекомендуется.",
  "system.diagnosticsBundle.failed":
    "Не удалось скачать диагностический пакет.",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "Войдите снова, чтобы скачать диагностику.",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "Для скачивания диагностики нужно разрешение на системные настройки.",
  "system.diagnosticsBundle.refusal.failed":
    "Не удалось собрать диагностический пакет. Подробности в журнале сервера.",
  "system.jobsTitle": "Задания",
  "system.auditTitle": "Аудит",
  "system.auditLoaded": "Журнал аудита загружен.",
  "system.auditEmpty": "События аудита не найдены.",
  "system.auditTarget": "Объект",
  "system.auditStream": "Поток",
  "system.loaded": "Состояние системы загружено.",
  "system.notReady": "Служба не готова.",
  "system.serviceReady": "Служба готова",
  "system.monitoredTitlesLabel": "Отслеживаемые материалы",
  "system.dbPathLabel": "Путь к базе данных",
  "system.totalTitlesLabel": "Всего материалов",
  "system.usersLabel": "Пользователи",
  "system.facetLabel": "Категории",
  "system.recentEventSample": "Примеры последних событий",
  "system.sourcesTitle": "Источники данных",
  "system.sourcesSupport":
    "Если эти сервисы помогают поддерживать работу вашей библиотеки, рассмотрите возможность поддержать их пожертвованием.",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "Известные пользователи",
  "settings.user": "Пользователь",
  "settings.createUser": "Создать пользователя",
  "settings.username": "Имя пользователя",
  "settings.password": "Пароль",
  "settings.permissions": "Разрешения",
  "settings.noUsers": "Пользователи не загружены.",
  "settings.apiKey": "API-ключ",
  "settings.existingIndexers": "Существующие индексаторы",
  "settings.indexerProvider": "Провайдер",
  "settings.indexerInteractiveSearch": "Интерактивный",
  "settings.indexerAutoSearch": "Автоматический",
  "settings.indexerStatus": "Статус",
  "settings.indexerDisabledUntil": "Отключено до {{time}}",
  "settings.indexerCoolingDownUntil": "Пауза · возобновится {{time}}",
  "settings.indexerCoolingDownHelp":
    "Индексер попросил Scryer снизить темп. Поиск возобновится автоматически.",
  "settings.indexerLastError": "Ошибка: {{time}}",
  "settings.indexerLastSearched": "Последний поиск: {{time}}",
  "settings.indexerNoActivity": "Нет активности",
  "settings.indexerSyncNow": "Синхронизировать",
  "settings.indexerUpdate": "Обновить индексатор",
  "settings.indexerCreate": "Подключить индексатор",
  "settings.indexerCreateNew": "Подключить индексатор",
  "settings.indexerManagedParentHint":
    "Родительские конфигурации Prowlarr используются только для управления. Режимы поиска наследуются от синхронизированных дочерних индексаторов.",
  "settings.indexerConfirmDiscardTitle":
    "Отменить текущие изменения индексатора?",
  "settings.indexerConfirmDiscardDescription":
    "Все внесённые изменения будут потеряны.",
  "settings.indexerFilterPlaceholder": "Фильтр по типу провайдера",
  "settings.noIndexersFound": "Индексаторы не найдены.",
  "settings.indexerConfig": "Настройки провайдера",
  "settings.indexerDynamicFieldsLoading": "Загрузка полей для этого выбора…",
  "settings.indexerDynamicFieldsError":
    "Не удалось загрузить поля для этого выбора: {{error}}",
  "settings.indexerLoginChallengeLoading": "Загрузка изображения для входа…",
  "settings.indexerLoginChallengeImageAlt": "Изображение для входа",
  "settings.indexerLoginChallengeError":
    "Не удалось загрузить изображение для входа: {{error}}",
  "settings.indexerLoginChallengeRefresh": "Новое изображение",
  "settings.indexerLoginChallengeRefusal.malformed":
    "Не удалось прочитать изображение для входа от плагина.",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "Этот индексатор требует проверку входа, которую Scryer не может показать.",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "Изображение для входа в формате, который Scryer не показывает.",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "Изображение для входа слишком большое для показа.",
  "settings.managedIndexerBadge": "Управляемый",
  "settings.managedByIndexer": "Управляется: {{name}}",
  "settings.managedByParent": "Управляется родительским элементом",
  "settings.managesIndexerCount": "Управляет {{count}} индексаторами",
  "settings.managedIndexerReadOnly":
    "Управляемые индексаторы контролируются родительской синхронизацией и не могут быть изменены напрямую.",
  "settings.indexerDownloadClient": "Клиент загрузки",
  "settings.indexerDownloadClientLabel": "Клиент загрузки для {{name}}",
  "settings.indexerDownloadClientAutomatic": "Автоматически",
  "settings.indexerDownloadClientLoading": "Загрузка клиентов...",
  "settings.indexerDownloadClientLoadRetry": "Повторить загрузку клиентов",
  "settings.indexerDownloadClientCatalogStale":
    "Список клиентов загрузки может быть устаревшим.",
  "settings.indexerDownloadClientSelectionInvalid":
    "Выберите режим «Автоматически» или совместимый клиент загрузки.",
  "settings.indexerDownloadClientNotApplicable": "Неприменимо",
  "settings.indexerDownloadClientDisabled": "Отключено",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}} отключён. Захват релизов будет недоступен, пока он не будет включён.",
  "settings.indexerDownloadClientChooseAutomatic":
    "Выбрать автоматический режим",
  "settings.indexerDownloadClientInvalidOption":
    "Недопустимый вариант: {{name}}",
  "settings.indexerDownloadClientInvalidMissing":
    "Связанный клиент загрузки отсутствует. Выберите действительный клиент или автоматический режим.",
  "settings.indexerDownloadClientInvalidIncompatible":
    "Связанный клиент загрузки несовместим с этим индексатором.",
  "settings.indexerDownloadClientInvalidUnavailable":
    "Связанный клиент загрузки недоступен. Выберите действительный клиент или автоматический режим.",
  "settings.downloadClientDeleteConfirmDescription":
    "Удалить {{name}}? Все связанные с ним индексаторы будут переведены в автоматический режим.",
  "settings.mfa": "MFA",
  "settings.passkey": "Ключ доступа",
  "settings.setUp": "Настроить",
  "settings.notSetUp": "Не настроено",
  "settings.resetMfa": "Сбросить MFA",
  "settings.resetMfaConfirm":
    "Сбросить MFA для пользователя {{name}}? При следующем входе ему потребуется повторно настроить MFA.",
  "settings.loginEnabled": "Вход разрешён",
  "settings.loginDisabled": "Вход запрещён",
  "settings.accountOrigin.scryer": "Учётная запись Scryer",
  "settings.accountOrigin.mediaServerLogin":
    "Создана при входе через {{provider}}",
  "settings.accountOrigin.mediaServerLoginUnknown":
    "Создана при входе через медиасервер",
  "settings.linkedMediaServer": "Связана с {{provider}}",
  "settings.enableLogin": "Разрешить вход",
  "settings.disableLogin": "Запретить вход",
  "settings.disableLoginConfirm":
    "Отключить вход для пользователя {{name}}? Его учётные данные и методы аутентификации будут сохранены, но все активные сеансы будут завершены.",
  "settings.rules": "Пользовательские правила",
  "settings.noRulesFound": "Пользовательские правила не настроены.",
  "settings.trashPacksTitle": "Языковые пакеты TRaSH Guides",
  "settings.trashPacksHelp":
    "Пакеты оценки, основанные на рекомендациях TRaSH Guides. Выберите пакет, чтобы применить заранее настроенную языковую политику.",
  "settings.trashPackFrenchConflict":
    "Пакет «{{name}}» уже включён. Отключите его перед включением другого французского пакета.",
  "settings.ruleCreate": "Создать правило",
  "settings.ruleCreateNew": "Создать новое правило",
  "settings.ruleCopyAsCustom": "Копировать как пользовательское правило",
  "settings.ruleUpdate": "Обновить правило",
  "settings.ruleApplyTemplate": "Применить шаблон",
  "settings.ruleConfirmDiscardTitle": "Отменить текущие изменения правила?",
  "settings.ruleConfirmDiscardDescription":
    "Все внесённые изменения будут потеряны.",
  "settings.ruleDescription": "Описание",
  "settings.ruleRegoSource": "Исходный код Rego",
  "settings.ruleAppliedFacets": "Применяемые категории",
  "settings.ruleAppliedFacetsHelp":
    "Оставьте поле пустым, чтобы применять правило ко всем типам медиаконтента.",

  "settings.ruleValidating": "Проверка…",
  "settings.ruleValid": "Правило корректно.",
  "settings.ruleValidationRequired":
    "Необходимо указать название и исходный код Rego.",
  "settings.ruleLibrary": "Библиотека правил",
  "settings.ruleLibraryDescription":
    "Готовые правила, которые можно добавить одним нажатием. Выберите шаблон, чтобы автоматически заполнить редактор.",
  "settings.ruleLibraryAll": "Все",
  "settings.scoringNavRules": "Правила",
  "settings.scoringNavCommunity": "Сообщество",
  "settings.communityRulePacks": "Доступные пакеты правил",
  "settings.communityRulePacksAllInstalled":
    "Все пакеты правил сообщества уже установлены.",
  "settings.rulePackAuthor": "Автор",
  "settings.rulePackInstall": "Установить",
  "settings.rulePackInstalling": "Установка…",
  "settings.rulePackTagFilter": "Фильтр по тегам",
  "settings.rulePackTagFilterAll": "Все тайтлы",
  "settings.ruleLibraryCommunityEmpty":
    "Пакеты правил сообщества отсутствуют. Обновите реестр плагинов, чтобы проверить наличие новых пакетов.",
  "settings.refTitle": "Справочник входного контекста",
  "settings.refSubtitle":
    "Нажмите, чтобы развернуть полный справочник всех полей, доступных в правилах Rego.",
  "settings.refIntro":
    "Каждое правило получает объект input, содержащий пять документов верхнего уровня. Код Rego обращается к ним через input.release, input.profile, input.context, input.builtin_score и input.file. input.file имеет значение null, когда оценивается результат индексатора, и заполняется всякий раз, когда был проанализирован сам файл: при проверке импорта после загрузки и при повторной оценке файла, уже находящегося в библиотеке.",
  "settings.refColField": "Поле",
  "settings.refColType": "Тип",
  "settings.refColDescription": "Описание",
  "settings.refColFunction": "Функция",
  "settings.refColReturns": "Возвращаемое значение",
  "settings.refSectionRelease": "— Анализ метаданных релиза",
  "settings.refReleaseRawTitle":
    "Исходное необработанное название релиза, полученное от индексатора",
  "settings.refReleaseQuality":
    "Определённый уровень качества, в нижнем регистре (например, 2160p, 1080p, 720p)",
  "settings.refReleaseSource":
    "Источник медиаконтента, разобранный из имени (например, WEB-DL, WEBRip, BluRay, HDTV). scryer.normalize_source возвращает форму в верхнем регистре (WEBDL, WEBRIP, BLURAY)",
  "settings.refReleaseVideoCodec": "Видеокодек (например, H.265, H.264, AV1)",
  "settings.refReleaseAudio":
    "Основной аудиокодек (например, DDP, AAC, TRUEHD, DTSMA)",
  "settings.refReleaseAudioCodecs":
    "Все обнаруженные аудиокодеки в виде массива",
  "settings.refReleaseAudioChannels":
    "Конфигурация аудиоканалов (например, 5.1, 7.1, 2.0)",
  "settings.refReleaseLangsAudio":
    "Коды языков аудио ISO 639-3 (например, eng, jpn). Включают языки из листинга индексатора, зафиксированные при захвате релиза, и языки, которые выводит Scryer: метка dual-audio или MULTi добавляет язык оригинала тайтла (и eng, если язык не указан), а релиз без метки добавляет язык оригинала, когда профиль требует языки аудио. Файлы, найденные сканированием, принятые или импортированные до того, как начали сохраняться снимки листинга, дают только то, что видно по имени и самому файлу",
  "settings.refReleaseIndexerLanguages":
    "Коды языков аудио ISO 639-3, которые сообщил сам листинг индексатора, зафиксированные при захвате релиза. Никогда не выводятся из имени или тайтла; пусто, если индексатор ничего не сообщил",
  "settings.refReleaseLangsSub": "Коды языков субтитров ISO 639-3",
  "settings.refReleaseIsDualAudio":
    "Истинно, если имя релиза содержит метку dual-audio",
  "settings.refReleaseIsAtmos": "Истинно, если присутствует звук Dolby Atmos",
  "settings.refReleaseIsDV": "Истинно, если обнаружены метаданные Dolby Vision",
  "settings.refReleaseDetectedHdr":
    "Истинно, если обнаружен HDR (без Dolby Vision)",
  "settings.refReleaseIsRemux":
    "Истинно для полного Remux (без перекодирования)",
  "settings.refReleaseIsBdDisk": "Истинно для источника в виде диска Blu-ray",
  "settings.refReleaseIsProper": "Истинно, если релиз помечен как Proper",
  "settings.refReleaseIsRepack": "Истинно, если релиз помечен как Repack",
  "settings.refReleaseIsAiEnhanced":
    "Истинно, если анализатор обнаружил признак улучшения с помощью ИИ",
  "settings.refReleaseIsHardcodedSubs":
    "Истинно, если в названии релиза обнаружены встроенные субтитры",
  "settings.refReleaseIsPasswordProtected":
    "Истинно, если листинг индексатора пометил релиз как защищённый паролем. Факт листинга индексатора, зафиксированный при захвате релиза; null, если индексатор этого не сообщил, и null для файлов, которые были найдены сканированием, приняты или импортированы до того, как начали сохраняться снимки листинга",
  "settings.refReleaseIsHdr10Plus":
    "Истинно, если в метаданных релиза обнаружен HDR10+",
  "settings.refReleaseIsHlg": "Истинно, если в метаданных релиза обнаружен HLG",
  "settings.refReleaseIs10Bit":
    "Истинно, если в метаданных релиза обнаружено 10-битное видео",
  "settings.refReleaseIsUncensored":
    "Истинно, если релиз помечен как версия без цензуры",
  "settings.refReleaseIsDubsOnly":
    "Истинно, если релиз помечен как содержащий только дубляж",
  "settings.refReleaseHasReleaseGroup":
    "Истинно, если была определена непустая группа релиза",
  "settings.refReleaseIsObfuscated":
    "Истинно, если название релиза выглядит намеренно скрытым или зашифрованным",
  "settings.refReleaseIsRetagged":
    "Истинно, если название релиза выглядит как повторно опубликованное или изменённое",
  "settings.refReleaseStreamingService":
    "Обнаруженная метка потокового сервиса, если она присутствует",
  "settings.refReleaseEdition":
    "Метка издания, например Extended, IMAX или Criterion",
  "settings.refReleaseAnimeVersion":
    "Номер версии аниме, например v2 или v3, если он присутствует",
  "settings.refReleaseEpisodeReleaseType":
    "Тип упаковки эпизодов, например single_episode, multi_episode, season_pack или unknown",
  "settings.refReleaseIsSeasonPack":
    "Истинно, если релиз содержит полный или частичный пакет сезона",
  "settings.refReleaseIsMultiEpisode":
    "Истинно, если релиз содержит несколько эпизодов",
  "settings.refReleaseGroup": "Группа релиза или имя загрузившего пользователя",
  "settings.refReleaseYear": "Год выпуска",
  "settings.refReleaseParseConf":
    "Оценка достоверности анализа (от 0.0 до 1.0)",
  "settings.refReleaseSizeBytes":
    "Размер файла в байтах (для преобразования используйте scryer.size_gib())",
  "settings.refReleaseAgeDays":
    "Полные дни от времени публикации у индексатора до захвата релиза. Факт листинга индексатора, зафиксированный при захвате: возраст на момент захвата, который потом не меняется. Для ещё не захваченного релиза возраст считается на текущий момент. Null, если время публикации неизвестно, и null для файлов, которые были найдены сканированием, приняты или импортированы до того, как начали сохраняться снимки листинга",
  "settings.refReleaseThumbsUp":
    "Положительные голоса индексатора. Факт листинга индексатора, зафиксированный при захвате релиза; null, если индексатор не сообщил голоса, и null для файлов, которые были найдены сканированием, приняты или импортированы до того, как начали сохраняться снимки листинга",
  "settings.refReleaseThumbsDown":
    "Отрицательные голоса индексатора. Факт листинга индексатора, зафиксированный при захвате релиза; null, если индексатор не сообщил голоса, и null для файлов, которые были найдены сканированием, приняты или импортированы до того, как начали сохраняться снимки листинга",
  "settings.refReleaseExtra":
    "Атрибуты листинга, специфичные для индексатора (простые значения и списки значений), доступны через input.release.extra.<key>. Факты листинга индексатора, зафиксированные при захвате релиза; пустой объект для файлов, найденных сканированием, принятых или импортированных до того, как начали сохраняться снимки листинга, поэтому любое обращение к input.release.extra.<key> даёт undefined (а не null), и сравнение вида == null не срабатывает",
  "settings.refSectionProfile": "— Конфигурация активного профиля качества",
  "settings.refProfileId": "Уникальный идентификатор профиля",
  "settings.refProfileName": "Отображаемое имя профиля",
  "settings.refProfileMain":
    "Является ли это основным профилем качества тайтла; false для добавленного профиля качества",
  "settings.refProfileQualityTiers":
    "Упорядоченный список допустимых уровней качества",
  "settings.refProfileArchivalQuality":
    "Наивысший уровень качества, считающийся архивным",
  "settings.refProfileAllowUnknown":
    "Определяет, разрешены ли нераспознанные уровни качества",
  "settings.refProfileSourceAllow":
    "Разрешённые источники (пустое значение означает, что разрешены все)",
  "settings.refProfileSourceBlock": "Заблокированные источники",
  "settings.refProfileVCodecAllow":
    "Разрешённые видеокодеки (пустое значение означает, что разрешены все)",
  "settings.refProfileVCodecBlock": "Заблокированные видеокодеки",
  "settings.refProfileACodecAllow":
    "Разрешённые аудиокодеки (пустое значение означает, что разрешены все)",
  "settings.refProfileACodecBlock": "Заблокированные аудиокодеки",
  "settings.refProfileAtmosPreferred":
    "Профиль отдаёт предпочтение Dolby Atmos, если он доступен",
  "settings.refProfileDVAllowed": "Релизы с Dolby Vision допускаются",
  "settings.refProfileHdrAllowed": "Релизы с HDR допускаются",
  "settings.refProfilePreferRemux":
    "Профиль отдаёт предпочтение полноценным релизам Remux",
  "settings.refProfileAllowBdDisk":
    "Допускаются источники в виде дисков Blu-ray",
  "settings.refProfileAllowUpgrades":
    "Разрешено обновление существующих файлов",
  "settings.refProfilePreferDualAudio":
    "Профиль отдаёт предпочтение релизам с двумя аудиодорожками",
  "settings.refProfileRequiredLangs":
    "Обязательные языки аудио (коды ISO 639-3)",
  "settings.refSectionContext": "— Контекст материала и поиска",
  "settings.refCtxTitleId":
    "Внутренний идентификатор материала в Scryer, если конкретный материал уже известен",
  "settings.refCtxLibraryName":
    "Определённое имя библиотеки, если оценка выполняется в рамках конкретной библиотеки",
  "settings.refCtxMediaType":
    "Оцениваемая категория медиаконтента, обычно movie, series или anime",
  "settings.refCtxCategory":
    "Подсказка категории, используемая при оценке и обработке правил",
  "settings.refCtxOriginalLanguage":
    "Нормализованный язык оригинального названия, если он присутствует в метаданных",
  "settings.refCtxOriginalCountry":
    "Нормализованная страна происхождения, если она присутствует в метаданных",
  "settings.refCtxInferredOriginalAudioLanguage":
    "Нормализованный язык оригинальной звуковой дорожки, определённый для релизов без явной маркировки",
  "settings.refCtxTags":
    "Пользовательские теги материала в нижнем регистре из реестра тегов, который администратор ведёт в настройках; служебные записи с префиксом scryer: исключены",
  "settings.refCtxHasExisting":
    "Истинно, если этот слот уже занят файлом. Задаётся только при проверке импорта после загрузки; при оценке результата индексатора всегда false",
  "settings.refCtxExistingScore":
    "Полная оценка файла, уже находящегося в слоте, с учётом правил. Задаётся только при проверке импорта после загрузки; в остальных случаях null",
  "settings.refCtxSearchMode":
    "Где используется оценка: canonical (поиск, захват и оценка библиотеки) или post_download (проверка импорта загруженного файла)",
  "settings.refCtxRuntimeMin":
    "Продолжительность оцениваемого контента в минутах; для релиза из нескольких серий или целого сезона суммируется по сериям",
  "settings.refCtxIsAnime":
    "Истинно, если материал относится к категории аниме",
  "settings.refCtxIsFiller": "Истинно, если эпизод помечен как филлер",
  "settings.refSectionBuiltinScore":
    "— Результаты встроенного механизма оценки",
  "settings.refBuiltinTotal":
    "Общая оценка, рассчитанная встроенным механизмом. Если есть базовые правила (baseline), последующие правила видят здесь вместо этого промежуточный итог базовых правил, а само базовое правило видит 0",
  "settings.refBuiltinBlocked":
    "Истинно, если встроенные правила заблокировали этот релиз",
  "settings.refBuiltinCodes":
    "Список применённых кодов оценки (например, quality_resolution_1080p). Если есть базовые правила (baseline), их коды тоже включены",
  "settings.refSectionFile":
    "— Метаданные проанализированного файла (null, когда оценивается результат индексатора)",
  "settings.refFileVideoCodec":
    "Подтверждённый видеокодек, полученный в результате анализа файла",
  "settings.refFileVideoWidth": "Подтверждённая ширина видео в пикселях",
  "settings.refFileVideoHeight": "Подтверждённая высота видео в пикселях",
  "settings.refFileVideoBitrateKbps": "Подтверждённый видеобитрейт в кбит/с",
  "settings.refFileVideoBitDepth": "Подтверждённая глубина цвета видео",
  "settings.refFileVideoHdrFormat":
    "Подтверждённый формат HDR, например Dolby Vision, HDR10, HDR10+ или HLG",
  "settings.refFileDoviProfile":
    "Номер профиля Dolby Vision, если он присутствует",
  "settings.refFileDoviBlCompatId":
    "Идентификатор совместимости базового слоя Dolby Vision, если он присутствует",
  "settings.refFileVideoFrameRate":
    "Подтверждённая частота кадров, определённая при анализе файла",
  "settings.refFileVideoProfile":
    "Подтверждённый профиль кодека, например Main 10 или High",
  "settings.refFileAudioCodec": "Основной подтверждённый аудиокодек",
  "settings.refFileAudioProfile":
    "Основной подтверждённый профиль или расширение аудио, например LC, Dolby TrueHD + Dolby Atmos или DTS-HD MA + DTS:X IMAX",
  "settings.refFileAudioChannels":
    "Основное подтверждённое количество аудиоканалов",
  "settings.refFileAudioBitrateKbps":
    "Основной подтверждённый аудиобитрейт в кбит/с",
  "settings.refFileAudioLanguages":
    "Все обнаруженные языки аудиодорожек в фактическом файле",
  "settings.refFileAudioStreams":
    "Подробные сведения о каждой аудиодорожке; см. input.file.audio_streams[] ниже",
  "settings.refFileSubtitleLanguages":
    "Все обнаруженные языки субтитров в фактическом файле",
  "settings.refFileSubtitleCodecs":
    "Все обнаруженные кодеки субтитров в фактическом файле",
  "settings.refFileSubtitleStreams":
    "Подробные сведения о каждой дорожке субтитров; см. input.file.subtitle_streams[] ниже",
  "settings.refFileHasMultiAudio":
    "Истинно, если в файле присутствует несколько аудиодорожек",
  "settings.refFileDurationSeconds":
    "Подтверждённая продолжительность в секундах",
  "settings.refFileNumChapters":
    "Подтверждённое количество глав, если контейнер поддерживает главы",
  "settings.refFileContainerFormat":
    "Подтверждённый формат контейнера, например matroska или mp4",
  "settings.refSectionAudioStreams": "— Вложенные записи аудиопотоков",
  "settings.refAudioStreamCodec": "Аудиокодек отдельного потока",
  "settings.refAudioStreamProfile":
    "Подтверждённый профиль или метка расширения для отдельного аудиопотока",
  "settings.refAudioStreamChannels":
    "Количество каналов отдельного аудиопотока",
  "settings.refAudioStreamLanguage": "Код языка отдельного аудиопотока",
  "settings.refAudioStreamName":
    "Название отдельной звуковой дорожки, если доступно",
  "settings.refAudioStreamBitrateKbps":
    "Битрейт отдельного аудиопотока в кбит/с",
  "settings.refSectionSubtitleStreams": "— Вложенные записи потоков субтитров",
  "settings.refSubtitleStreamCodec": "Кодек отдельного потока субтитров",
  "settings.refSubtitleStreamLanguage": "Код языка отдельного потока субтитров",
  "settings.refSubtitleStreamName":
    "Название отдельной дорожки субтитров, если доступно",
  "settings.refSubtitleStreamForced":
    "Истинно, если поток субтитров помечен как принудительный",
  "settings.refSubtitleStreamDefault":
    "Истинно, если поток субтитров помечен как используемый по умолчанию",
  "settings.refSectionBuiltins": "Пользовательские функции Scryer",
  "settings.refBuiltinsIntro":
    "Эти вспомогательные функции доступны в ваших правилах Rego в дополнение к основным встроенным функциям Rego, regex и time. Другие группы встроенных функций OPA, например encoding, glob, semver, net и http, недоступны.",
  "settings.refFnBlockScore":
    "Возвращает штраф -10000, который можно компенсировать другими баллами",
  "settings.refFnSizeGib":
    "Преобразует байты в ГиБ (например, scryer.size_gib(input.release.size_bytes) > 50)",
  "settings.refFnLangMatches":
    'Сопоставляет коды ISO 639-3 с их псевдонимами (например, scryer.lang_matches("jpn", "ja") возвращает true)',
  "settings.refFnNormalizeSource":
    'Нормализует названия источников (например, "webdl" преобразуется в "WEB-DL")',
  "settings.refFnNormalizeCodec":
    'Нормализует названия кодеков (например, "h264" преобразуется в "H.264")',
  "settings.refSectionSandbox": "Песочница и ограничения",
  "settings.refSandboxIntro":
    "Все пользовательские правила выполняются в изолированной среде Rego со следующими ограничениями:",
  "settings.refSandboxNoIO":
    "Нет доступа к сети или файловой системе — правила не могут выполнять HTTP-запросы, читать файлы или выполнять другие операции ввода-вывода. Стандартные встроенные функции OPA, такие как http.send, недоступны.",
  "settings.refSandboxPkgIsolation":
    "Изоляция пакетов — каждое правило автоматически помещается в собственное пространство имён и не может изменять другое правило. Правило, не являющееся базовым (baseline), может читать вывод другого правила через data.scryer.rules.user.<id>.",
  "settings.refSandboxReadOnly":
    "Входные данные доступны только для чтения — правила могут только читать документ input. Они не могут изменять состояние приложения или сохранять данные между выполнениями.",
  "settings.refSandboxOutputRestricted":
    "Вывод ограничен score_entry — из каждого правила извлекается только карта score_entry. Все остальные определения и присваивания игнорируются.",
  "settings.refSandboxIntegerOnly":
    "Изменения оценки только целыми числами — значения в score_entry должны быть целыми числами в диапазоне i32. Числа с плавающей точкой отклоняются при проверке (для преобразования используйте round() или ceil()).",
  "settings.refSandboxValidation":
    "Проверка перед сохранением — правила компилируются и тестируются на синтетических входных данных перед сохранением. Некорректные правила отклоняются.",
  "settings.refSandboxErrorIsolation":
    "Изоляция ошибок — если одно правило завершается с ошибкой во время выполнения, все остальные правила продолжают оцениваться в обычном режиме. При оценке ошибка записывается в журнал, а правило даёт 0. При проверке импорта после загрузки ошибка в вашем правиле откладывает импорт для проверки.",
  "settings.refSectionOutput": "Формат вывода правила",
  "settings.refOutputIntro":
    "Правила должны определять правило score_entry, которое возвращает карту со строковыми ключами (кодами оценки) и целочисленными значениями (изменениями баллов). Положительные значения повышают оценку релиза, отрицательные — снижают её, а scryer.block_score() добавляет штраф -10000, который можно компенсировать. Решение принимается после суммирования всех баллов; обязательные требования профиля остаются в силе. Правила, основанные на файлах, до загрузки автоматически ничего не делают, поскольку input.file имеет значение null до этапа оценки после загрузки.",
  "settings.subtitles": "Субтитры",
  "settings.subtitlesDescription":
    "Настройка языков субтитров, порогов сопоставления, поведения синхронизации и подключений к провайдерам.",
  "settings.existingSubtitleProviders": "Настроенные провайдеры субтитров",
  "settings.subtitleProviderType": "Провайдер",
  "settings.subtitleProviderStatus": "Статус",
  "settings.subtitleProviderFacets": "Типы контента",
  "settings.subtitleProviderFacetsHelp":
    "Scryer выполняет поиск у этого провайдера только для выбранных типов контента. Рекомендации плагина задают начальные значения по умолчанию, но не ограничивают ваш выбор.",
  "settings.subtitleProviderEmpty": "Провайдеры субтитров пока не настроены.",
  "settings.subtitleProviderCreate": "Добавить провайдера субтитров",
  "settings.subtitleProviderCreateNew": "Создать нового провайдера субтитров",
  "settings.subtitleProviderEdit": "Изменить провайдера субтитров",
  "settings.subtitleProviderConfirmDiscardTitle":
    "Отменить текущие изменения провайдера субтитров?",
  "settings.subtitleProviderConfirmDiscardDescription":
    "Текущие изменения провайдера субтитров будут потеряны.",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "Провайдер субтитров создан.",
  "settings.subtitleProviderUpdated": "Провайдер субтитров обновлён.",
  "settings.subtitleProviderDeleted": "{{name}} удалён.",
  "settings.subtitleProviderNoActivity": "Активности пока нет",
  "settings.subtitleProviderDisabledUntil": "Отключён до {{time}}",
  "settings.subtitleProviderLastError": "Последняя ошибка: {{time}}",
  "settings.subtitleProviderUnknownType":
    "Этот тип провайдера установлен, но схема его полей пока недоступна.",
  "settings.subtitleProviderSecretStored":
    "Сохранённое значение останется без изменений, если его не заменить",
  "settings.sub.languages": "Языки субтитров",
  "settings.sub.languagePickerAriaLabel": "Выбрать языки субтитров",
  "settings.sub.languagePickerSelect": "Выберите языки...",
  "settings.sub.languagePickerSearch": "Поиск языков...",
  "settings.sub.languagePickerEmpty": "Языки не найдены",
  "settings.sub.languagePickerRemove": "Удалить {{language}}",
  "settings.sub.hiPreference": "Для слабослышащих",
  "settings.sub.forcedOnly": "Только принудительные субтитры",
  "settings.sub.minScoreSeries": "Минимальный процент совпадения для сериалов",
  "settings.sub.minScoreMovie": "Минимальный процент совпадения для фильмов",
  "settings.sub.minScoreHelp":
    "Субтитры с меньшим процентом совпадения будут пропущены. Для сериалов требуется более высокий порог, поскольку совпадение на уровне эпизодов должно быть точным.",
  "settings.sub.searchInterval": "Интервал поиска (часы)",
  "settings.sub.autoDownload": "Автоматически загружать при импорте",
  "settings.sub.excludeAi": "Исключать субтитры, переведённые ИИ",
  "settings.sub.excludeMachine": "Исключать субтитры с машинным переводом",
  "settings.sub.syncEnabled":
    "Автоматически исправлять синхронизацию субтитров",
  "settings.sub.syncEnabledHelp":
    "Использует анализ аудио для исправления смещения времени в загруженных субтитрах.",
  "settings.sub.syncThresholdSeries":
    "Автокоррекция при этом проценте или ниже (сериалы)",
  "settings.sub.syncThresholdMovie":
    "Автокоррекция при этом проценте или ниже (фильмы)",
  "settings.sub.syncThresholdHelp":
    "Субтитры с низким процентом совпадения чаще имеют проблемы с синхронизацией. Субтитры с более высоким процентом совпадения считаются хорошо синхронизированными.",
  "settings.sub.syncMaxOffset": "Максимальная коррекция (секунды)",
  "settings.sub.syncMaxOffsetHelp":
    "Пропускать изменения синхронизации, превышающие это значение, чтобы не испортить субтитры, которые уже достаточно хорошо синхронизированы.",
  "settings.sub.syncPluginRequiredTitle":
    "Требуется расширенная синхронизация субтитров",
  "settings.sub.syncPluginRequiredDescription":
    "Установите {{plugin}}, чтобы разблокировать настройки автоматической коррекции синхронизации.",
  "settings.sub.syncPluginLoadingCatalog": "Проверка каталога плагинов...",
  "settings.sub.syncPluginInstall": "Установить плагин",
  "settings.sub.syncPluginInstalling": "Установка...",
  "settings.sub.syncPluginUnavailable":
    "Расширенная синхронизация субтитров недоступна в каталоге плагинов.",
  "settings.sub.syncPluginBlocked":
    "Не удалось установить расширенную синхронизацию субтитров: {{reason}}",
  "settings.sub.syncPluginDisabled":
    "Расширенная синхронизация субтитров установлена, но отключена. Включите её в разделе «Плагины», чтобы использовать коррекцию синхронизации.",
  "settings.sub.syncPluginInstalled": "{{plugin}} установлен",
  "settings.sub.syncPluginLoadFailed": "Не удалось загрузить каталог плагинов.",
  "settings.sub.syncPluginInstallFailed":
    "Не удалось установить {{plugin}}: {{error}}",
  "settings.postProcessing": "Постобработка",
  "settings.pp.title": "Скрипты постобработки",
  "settings.pp.description":
    "Скрипты запускаются автоматически после импорта медиафайлов. Блокирующие скрипты выполняются по порядку приоритета. Скрипты без ожидания завершения запускаются параллельно и не задерживают процесс импорта.",
  "settings.pp.noScripts": "Скрипты постобработки не настроены.",
  "settings.pp.name": "Название скрипта",
  "settings.pp.namePlaceholder": "например, уведомить Plex",
  "settings.pp.descriptionLabel": "Описание",
  "settings.pp.descriptionPlaceholder": "Что делает этот скрипт?",
  "settings.pp.scriptType": "Тип скрипта",
  "settings.pp.filePath": "Путь к файлу",
  "settings.pp.filePathHelp":
    "Абсолютный путь к исполняемому скрипту на сервере. Аргументы, перенаправление и подстановка командной оболочки не применяются.",
  "settings.pp.blocking": "Блокирующий",
  "settings.pp.fireAndForget": "Запустить без ожидания",
  "settings.pp.executionMode": "Режим выполнения",
  "settings.pp.timeout": "Тайм-аут (секунды)",
  "settings.pp.timeoutLabel": "Тайм-аут",
  "settings.pp.priority": "Приоритет",
  "settings.pp.priorityHelp": "Меньшее число выполняется раньше.",
  "settings.pp.facets": "Применяется к",
  "settings.pp.debug": "Сохранять вывод скрипта",
  "settings.pp.runHistory": "История запусков",
  "settings.pp.noRuns": "Запусков пока не было.",
  "settings.pp.outputNotCaptured":
    "Вывод не сохранён. Включите режим отладки для этого скрипта, чтобы увидеть вывод.",
  "settings.pp.envHeading": "Переменные окружения",
  "settings.pp.envDescription":
    "Скрипты получают JSON-данные в SCRYER_METADATA, а также показанные ниже вспомогательные переменные. Значения могут быть null, если Scryer не располагает соответствующими данными.",
  "settings.pp.created": "Скрипт создан.",
  "settings.pp.updated": "Скрипт обновлён.",
  "settings.pp.deleted": "Скрипт удалён.",
  "settings.pp.toggled": "Скрипт {{state}}.",
  "settings.pp.createNewScript": "Создать новый скрипт",
  "settings.pp.confirmDiscardTitle":
    "Отменить текущие изменения скрипта постобработки?",
  "settings.pp.confirmDiscardDescription":
    "Текущие изменения скрипта постобработки будут потеряны.",
  "settings.pp.inlineShellConfirmTitle": "Разрешить встроенный shell-скрипт?",
  "settings.pp.inlineShellConfirmDescription":
    "Встроенные скрипты постобработки выполняются через командную оболочку сервера после импорта. Сохраняйте только те скрипты, которые вы проверили и которым доверяете.",
  "settings.pp.inlineShellConfirm": "Разрешить встроенный shell-скрипт",
  "settings.plugins": "Плагины",
  "settings.scripts": "Скрипты",
  "settings.pluginRuntimeMemoryEstimate":
    "Оценочное использование памяти плагинами во время выполнения",
  "settings.pluginsRefresh": "Обновить каталог",
  "settings.pluginsUpdateAll": "Обновить все",
  "settings.pluginsUpdatingAll": "Обновление всех…",
  "settings.host": "Хост",
  "settings.port": "Порт",
  "settings.baseUrl": "Базовый URL",
  "settings.pluginsInstalled": "Установленные",
  "settings.pluginsAvailable": "Доступные",
  "settings.pluginsNoInstalled": "Установленные плагины отсутствуют.",
  "settings.pluginsNoAvailable":
    "Нет плагинов, соответствующих текущему фильтру.",
  "settings.pluginsNoPlugins":
    "Плагины не найдены. Обновите каталог, чтобы проверить наличие доступных плагинов.",
  "settings.pluginAllCategories": "Все категории",
  "settings.pluginCategoryIndexer": "Индексатор",
  "settings.pluginCategoryUsenetIndexer": "Индексатор Usenet",
  "settings.pluginCategoryTorrentIndexer": "Торрент-индексатор",
  "settings.pluginCategoryDownloadClient": "Клиент загрузки",
  "settings.pluginCategoryArchiveExtractor": "Распаковка архивов",
  "settings.pluginCategoryNotification": "Уведомления",
  "settings.pluginCategorySubtitleProvider": "Провайдер субтитров",
  "settings.pluginOfficialOnly": "Только официальные",
  "settings.pluginInstall": "Установить",
  "settings.pluginInstalling": "Установка…",
  "settings.pluginInstallDownloading": "Загрузка",
  "settings.pluginInstallVerifying": "Проверка",
  "settings.pluginInstallInstalling": "Установка",
  "settings.pluginUninstall": "Удалить",
  "settings.pluginRevertToBundled": "Вернуться к встроенной версии",
  "settings.pluginRevert": "Вернуть",
  "settings.pluginUninstallWarning":
    "Удаление этого плагина безвозвратно удалит все его настройки. Чтобы сохранить настройки, лучше отключите плагин.",
  "settings.pluginRevertToBundledWarning":
    "Загруженное переопределение для «{{name}}» будет удалено, после чего будет восстановлена встроенная версия плагина.",
  "settings.pluginBuiltin": "Встроенный",
  "settings.pluginInstalled": "Установлен",
  "settings.pluginOfficial": "Официальный",
  "settings.pluginVerifiedCommunity": "Проверенный сообществом",
  "settings.pluginUnverified": "Непроверенный",
  "settings.pluginBeta": "Бета",
  "settings.pluginDeprecated": "Устаревший",
  "settings.pluginSource": "Источник",
  "settings.pluginDocs": "Документация",
  "settings.pluginInstallManually": "Установить вручную",
  "settings.pluginManualUploadTitle": "Загрузка локального файла",
  "settings.pluginManualUploadHelp":
    "Загрузите локальную сборку плагина для быстрого тестирования. Scryer принимает необработанные файлы .wasm и пакеты .wasm.zst.",
  "settings.pluginManualUploadSelect": "Выбрать файл плагина",
  "settings.pluginManualUploadInstall": "Проверить и установить файл",
  "settings.pluginManualUploadNoFile": "Файл плагина не выбран.",
  "settings.pluginManualUploadFormats":
    "Поддерживаемые форматы: .wasm и .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "Для ручной загрузки плагина необходимо выбрать файл .wasm или .wasm.zst.",
  "settings.pluginManualUploadConfirmTitle":
    "Установить локальный файл плагина?",
  "settings.pluginManualUploadConfirmDescription":
    "Вы собираетесь запустить непроверенный локальный код плагина внутри Scryer. Устанавливайте только файлы, которые вы создали самостоятельно или которым явно доверяете.",
  "settings.pluginManualUploadConfirmCheckbox":
    "Я понимаю, что этот плагин будет выполнять пользовательский код с разрешениями, указанными в его манифесте.",
  "settings.pluginManualUploadConfirmAction": "Установить локальный плагин",
  "settings.pluginManualRepoTitle": "Установка из репозитория GitHub",
  "settings.pluginManualRepoHelp":
    "Установите непроверенный плагин напрямую из репозитория GitHub, публикующего каталог плагинов в формате Scryer.",
  "settings.pluginManualRepoUrl": "Репозиторий плагина на GitHub",
  "settings.pluginInspectManual": "Проверить репозиторий",
  "settings.pluginOverride": "Переопределение",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "Обновление: v{{version}}",
  "settings.pluginUpgrade": "Обновить до v{{version}}",
  "settings.pluginOptimizedBuildAvailable": "Доступна оптимизированная сборка",
  "settings.pluginInstallOptimizedBuild": "Установить оптимизированную сборку",
  "status.pluginInstalled": "Плагин «{{name}}» установлен.",
  "status.pluginInstallAlreadyInProgress":
    "Плагин «{{name}}» уже устанавливается или обновляется.",
  "status.pluginInstallFailedWithReason":
    "Не удалось установить плагин «{{name}}»: {{reason}}",
  "status.pluginRevertedToBundled":
    "Плагин «{{name}}» возвращён к встроенной версии.",
  "status.pluginUninstalled": "Плагин «{{name}}» удалён.",
  "status.pluginUpgraded": "Плагин «{{name}}» обновлён до версии v{{version}}.",
  "status.pluginsUpgradeQueued":
    "Обновление поставлено в очередь для {{count}} плагинов.",
  "status.pluginToggled": "Плагин «{{name}}» {{state}}.",
  "status.catalogRefreshed": "Каталог плагинов обновлён.",
  "form.indexerNamePlaceholder": "Мой индексатор Newznab",
  "form.providerTypePlaceholder": "Тип провайдера",
  "form.subtitleProviderValidation":
    "Необходимо указать название и тип провайдера.",
  "form.apiKeyInputPlaceholder": "api-ключ",
  "form.usernamePlaceholder": "имя пользователя",
  "form.passwordPlaceholder": "пароль",
  "form.newPasswordPlaceholder": "новый пароль",
  "form.indexerValidation":
    "Необходимо указать название, тип провайдера и базовый URL.",
  "qualityProfile.noProfilesFound": "Профили не найдены.",
  "qualityProfile.createNewProfile": "Создать новый профиль качества",
  "qualityProfile.editProfile": "Редактировать профиль качества",
  "qualityProfile.confirmDiscardTitle":
    "Отменить текущие изменения профиля качества?",
  "qualityProfile.confirmDiscardDescription":
    "Текущие изменения профиля качества будут потеряны.",
  "qualityProfile.profileNameLabel": "Название профиля",
  "qualityProfile.qualityTiersAndArchival":
    "Уровни качества и архивное качество",
  "qualityProfile.noQualityTiersSelected": "Уровни качества не выбраны.",
  "qualityProfile.removeQualityTier": "Удалить уровень качества {{value}}",
  "qualityProfile.addQualityTier": "Добавить {{value}} в выбранные",
  "qualityProfile.availableQualityTiers": "Доступные уровни качества",
  "qualityProfile.allQualityTiersSelected":
    "Выбраны все известные уровни качества.",
  "qualityProfile.archivalQuality": "Архивное качество",
  "qualityProfile.archivalQualityInfo":
    "Уровень качества, который будет сохраняться для долгосрочного хранения. Scryer может сначала загрузить версию более высокого качества, если архивная версия ещё недоступна, а затем заменить её, когда будет найден архивный релиз.",
  "qualityProfile.qualityTiers": "Уровни качества",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "Разрешить HDR",
  "qualityProfile.detectedHdrAllowedInfo":
    "Разрешить релизы, определённые как HDR (HDR10, HLG, Dolby Vision и т. д.). Обратите внимание: многие названия релизов не содержат явного указания HDR, поэтому это не гарантирует фильтрацию всех HDR-релизов.",
  "qualityProfile.allowUnknownQuality": "Разрешить неизвестное качество",
  "qualityProfile.allowUnknownQualityInfo":
    "Разрешить релизы, качество которых не удалось определить с помощью правил анализа. Это может помочь с нестандартными кодировками, но может привести к появлению совпадений с более низкой степенью достоверности.",
  "qualityProfile.dolbyVisionAllowed": "Разрешить Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "Разрешить релизы с Dolby Vision. Некоторые дисплеи не могут корректно воспроизводить контент Dolby Vision, поэтому этот параметр подходит не всем.",
  "qualityProfile.preferRemux": "Предпочитать Remux",
  "qualityProfile.preferRemuxInfo":
    "Remux — это полноразмерные копии физических носителей без потери качества. Эта функция особенно полезна при использовании профиля Audiophile.",
  "qualityProfile.allowBdDisk": "Разрешить BD-диски",
  "qualityProfile.allowBdDiskInfo":
    "Разрешить релизы в формате BD/образов дисков (ISO и релизы в формате Blu-ray Disc).",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "Разрешить обновления",
  "qualityProfile.allowUpgradesInfo":
    "Разрешить замену существующих копий более качественными версиями, но не выше выбранного архивного качества.",
  "qualityProfile.sourceAllowlist": "Источники",
  "qualityProfile.videoCodecAllowlist": "Видеокодеки",
  "qualityProfile.audioCodecAllowlist": "Аудиокодеки",
  "qualityProfile.sourceAllowlistInfo":
    "Разрешать только релизы, соответствующие одному из выбранных источников (например, WEB-DL или HDTV).",
  "qualityProfile.sourceBlocklistDefault":
    "По умолчанию источники не блокируются.",
  "qualityProfile.videoCodecAllowlistInfo":
    "Разрешать только релизы, закодированные с использованием одного из выбранных видеокодеков.",
  "qualityProfile.videoCodecBlocklistDefault":
    "По умолчанию видеокодеки не блокируются.",
  "qualityProfile.audioCodecAllowlistInfo":
    "Разрешать только релизы с соответствующими аудиокодеками.",
  "qualityProfile.audioCodecBlocklistDefault":
    "По умолчанию аудиокодеки не блокируются.",
  "qualityProfile.noSelectedItems": "Ничего не выбрано.",
  "qualityProfile.aboutSection": "О профиле {{title}}",
  "qualityProfile.useDefaultQualityFallback":
    "Использовать качество по умолчанию",
  "qualityProfile.defaultCategoryProfiles": "Профили категорий по умолчанию",
  "qualityProfile.scoringAndPreferences": "Оценка и предпочтения",
  "qualityProfile.scoringAndPreferencesInfo":
    "Управляйте ранжированием и фильтрацией релизов. Настройте профиль оценки, предпочтения и правила обновления.",
  "qualityProfile.facetPersonaUseDefault": "Использовать значение по умолчанию",
  "qualityProfile.scoringPersona": "Профиль оценки",
  "qualityProfile.scoringPersonaInfo":
    "Готовые наборы весов оценки, отдающие приоритет различным характеристикам релизов. Для большинства пользователей рекомендуется профиль Balanced.",
  "qualityProfile.personaBalanced": "Сбалансированный",
  "qualityProfile.personaAudiophile": "Аудиофил",
  "qualityProfile.personaEfficient": "Эффективный",
  "qualityProfile.personaCompatible": "Совместимый",
  "qualityProfile.scoringOverrides": "Переопределение параметров оценки",
  "qualityProfile.scoringOverridesInfo":
    "Переопределите отдельные параметры оценки независимо от выбранного профиля. Оставьте значение «По умолчанию», чтобы использовать настройки профиля.",
  "qualityProfile.overrideAllowX265Non4k": "Разрешить x265 ниже 4K",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "Разрешить релизы, закодированные с использованием x265/HEVC, при разрешении ниже 4K. Некоторые устройства плохо работают с x265 при более низких разрешениях.",
  "qualityProfile.overrideBlockDvNoFallback":
    "Блокировать DV без резервного слоя",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "Блокировать релизы Dolby Vision без резервного слоя HDR10, которые на дисплеях без поддержки DV могут отображаться в зелёных или фиолетовых оттенках.",
  "qualityProfile.overridePreferCompact": "Предпочитать компактные кодировки",
  "qualityProfile.overridePreferCompactInfo":
    "Отдавать предпочтение меньшим по размеру и более эффективным с точки зрения пропускной способности кодировкам. Полезно при ограниченном объёме хранилища или потоковой передаче через медленное соединение.",
  "qualityProfile.overridePreferLossless": "Предпочитать аудио без потерь",
  "qualityProfile.overridePreferLosslessInfo":
    "Начислять дополнительные баллы релизам с аудиодорожками без потерь (TrueHD, FLAC, DTS-HD MA).",
  "qualityProfile.overrideBlockUpscaled": "Блокировать ИИ-апскейл",
  "qualityProfile.overrideBlockUpscaledInfo":
    "Блокировать релизы, масштабированные с помощью ИИ. Такие релизы часто содержат артефакты и не являются материалом с исходным разрешением.",
  "qualityProfile.cutoffTier": "Пороговый уровень",
  "qualityProfile.cutoffTierInfo":
    "Прекратить обновление после получения этого уровня качества или выше. Это предотвращает ненужные повторные загрузки.",
  "qualityProfile.cutoffNone": "Без ограничений",
  "qualityProfile.minScoreToGrab": "Минимальный балл для загрузки",
  "qualityProfile.minScoreToGrabInfo":
    "Загружать только релизы, оценка которых равна или превышает этот порог. Оставьте поле пустым, чтобы отключить ограничение.",
  "qualityProfile.minScorePlaceholder": "Без ограничений",
  "qualityProfile.confirmDeleteTitle": "Удаление профиля качества",
  "qualityProfile.confirmDeleteDescription":
    "Вы уверены, что хотите удалить профиль качества «{{name}}»? Это действие нельзя отменить.",
  "qualityProfile.deleteDisabledInUse":
    "Этот профиль используется. Перед удалением удалите его из всех заголовков и настроек категорий по умолчанию.",
  "episode.details": "Подробности",
  "episode.search": "Поиск",
  "episode.blocklist": "Список блокировок",
  "episode.overview": "Обзор",
  "episode.fileOnDisk": "Файл на диске",
  "episode.airDate": "Дата выхода",
  "episode.numberLabel": "Эпизод",
  "episode.quality": "Качество",
  "episode.missing": "Отсутствует",
  "episode.noBlockedReleases": "Для этого эпизода нет заблокированных релизов.",
  "episode.untitledRelease": "Релиз без названия",
  "episode.filler": "Филлер",
  "episode.recap": "Рекап",
  "episode.titleTba": "Будет объявлено",
  "episode.special": "Спецвыпуск",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Альтернативный",
  "seasonSection.noEpisodeRecords": "Для этого сезона нет записей об эпизодах.",
  "mediaFile.pendingScan": "Ожидает сканирования",
  "mediaFile.scanFailed": "Ошибка сканирования",
  "mediaFile.primary": "Основной",
  "mediaFile.additional": "Дополнительный",
  "mediaFile.makePrimary": "Сделать основным",
  "mediaFile.audioCount": "{{count}} аудиодорожек",
  "mediaFile.subtitleCount": "{{count}} субтитров",
  "mediaFile.delete": "Удалить файл",
  "mediaFile.markBad": "Пометить как плохое",
  "mediaFile.markBadFile": "Пометить файл {{file}}",
  "mediaFile.numberedVersion": "Версия {{number}}",
  "mediaFile.markBadDescription":
    "Сообщить, что {{file}} плохой. Дальше решают правила отчётов или оператор.",
  "mediaFile.markBadOnly": "Только пометить",
  "mediaFile.markBadOnlyHint":
    "Оставить файл на диске и пометить его как плохой, чтобы тот же файл больше не импортировался для этого тайтла.",
  "mediaFile.markBadDeleteSearch": "Пометить, удалить и искать замену",
  "mediaFile.markBadDeleteSearchHint":
    "Также попросить оператора удалить файл и найти замену.",
  "mediaFile.markBadReason": "Что не так с этим файлом?",
  "mediaIssue.reasonLabel": "Причина",
  "mediaIssue.reason.corrupted":
    "Не воспроизводится или воспроизводится с повреждениями",
  "mediaIssue.reason.wrongContent": "Не тот фильм или эпизод",
  "mediaIssue.reason.wrongLanguage": "Не тот язык аудио",
  "mediaIssue.reason.audioOutOfSync": "Звук не синхронизирован",
  "mediaIssue.reason.poorQuality": "Намного хуже заявленного качества",
  "mediaIssue.reason.other": "Другое",
  "mediaFile.submitBadReport": "Отправить жалобу",
  "mediaFile.markBadSubmitted": "Сообщение о плохом медиа отправлено",
  "mediaFile.markBadSubmitFailed": "Не удалось отправить сообщение",
  "mediaIssue.reviewTitle": "Проверка проблем с медиа",
  "mediaIssue.reviewHint":
    "Снять пометку с плохого файла можно в заблокированных релизах его тайтла.",
  "mediaIssue.library": "Библиотека",
  "mediaIssue.reviewStatus": "Состояние проверки",
  "mediaIssue.pending": "Ожидает",
  "mediaIssue.approved": "Принято",
  "mediaIssue.rejected": "Отклонено",
  "mediaIssue.canceled": "Отменено",
  "mediaIssue.allReports": "Все сообщения",
  "mediaIssue.noPending": "Нет ожидающих сообщений",
  "mediaIssue.noReports": "Сообщения отсутствуют",
  "mediaIssue.reportsFailed": "Не удалось загрузить сообщения",
  "mediaIssue.previousPage": "Предыдущая",
  "mediaIssue.nextPage": "Следующая",
  "mediaIssue.viewReport": "Просмотреть сообщение",
  "mediaIssue.hideReport": "Скрыть сообщение",
  "mediaIssue.episodes": "Эпизоды",
  "mediaIssue.requestedAction": "Запрошенное действие",
  "mediaIssue.approvedAction": "Выполненное действие",
  "mediaIssue.executionError": "Ошибка выполнения",
  "mediaIssue.notStarted": "Не начато",
  "mediaIssue.blocked": "Помечен плохим",
  "mediaIssue.deleting": "Удаление",
  "mediaIssue.deleteFailed": "Удаление не выполнено",
  "mediaIssue.noEligibleRelease": "Нет подходящего релиза",
  "mediaIssue.downloadQueued": "Загрузка поставлена в очередь",
  "mediaIssue.replacementImported": "Замена импортирована",
  "mediaIssue.searching": "Поиск замены",
  "mediaIssue.delete": "Удалить",
  "mediaIssue.deleteTitle": "Удалить файл и искать замену?",
  "mediaIssue.deleteHint":
    "Файл помечается плохим и удаляется вместе с копией, оставшейся в папке загрузки. Затем Scryer ищет замену.",
  "mediaIssue.deleteRecycleHint":
    "Файл помечается плохим и перемещается в корзину вместе с копией, оставшейся в папке загрузки. Затем Scryer ищет замену.",
  "mediaIssue.deletePermanentHint":
    "Корзина отключена. Файл помечается плохим и удаляется безвозвратно вместе с копией, оставшейся в папке загрузки. Затем Scryer ищет замену.",
  "mediaIssue.deleteAndSearch": "Удалить и искать",
  "mediaIssue.markBadKeepFile": "Пометить и оставить файл",
  "mediaIssue.markBadTitle": "Пометить этот файл плохим?",
  "mediaIssue.markBadHint":
    "Файл остаётся на диске. Тот же файл больше не импортируется для этого тайтла.",
  "mediaIssue.rejectTitle": "Отклонить этот отчёт?",
  "mediaIssue.hardLinkedPair":
    "Этот файл связан жёсткой ссылкой со своей копией в папке загрузки: оба имени указывают на одни и те же данные. Место освободится, только если удалить оба имени. Удалите оба имени или отмените.",
  "mediaIssue.deleteBothNames": "Удалить оба имени",
  "mediaIssue.unexpectedPreviewScope":
    "Предварительный просмотр затрагивает неожидаемый набор файлов.",
  "mediaIssue.reviewSaved": "Проверка сохранена",
  "mediaIssue.recycleBinUnavailable":
    "Корзина включена, но недоступна, поэтому ничего не удалено. Проверьте её настройки или пометьте файл плохим и оставьте.",
  "mediaIssue.remediationUnavailable":
    "Этот отчёт не подходит для выбранного действия.",
  "mediaIssue.reportedFileChanged":
    "Заявленный файл изменился; повторите проверку",
  "mediaIssue.reject": "Отклонить",
  "mediaIssue.rejectHint":
    "Файл не помечается плохим, на диске ничего не меняется.",
  "subtitle.batchProgress":
    "Поиск субтитров: обработано {{completed}} из {{total}}.",
  "subtitle.batchCompleted":
    "Поиск субтитров завершён: загружено {{downloaded}}, элементов с предупреждениями: {{warnings}}.",
  "subtitle.batchRunFailed":
    "Не удалось выполнить поиск субтитров. Проверьте сведения о задаче и повторите попытку.",
  "subtitle.batchSearch": "Найти субтитры",
  "subtitle.batchQueued":
    "Поиск субтитров поставлен в очередь в фоновом режиме.",
  "subtitle.batchFailed": "Не удалось поставить поиск субтитров в очередь.",
  "subtitle.batchSelectionInvalid":
    "Выберите от одного до 1000 эпизодов одного сериала.",
  "subtitle.batchLanguagesRequired":
    "Перед поиском настройте нужные языки субтитров.",
  "subtitle.batchAlreadyRunning":
    "Пакетный поиск субтитров для эпизодов уже выполняется.",
  "subtitle.search": "Поиск субтитров",
  "subtitle.searching": "Поиск...",
  "subtitle.download": "Скачать",
  "subtitle.downloading": "Загрузка...",
  "subtitle.noResults": "Субтитры не найдены",
  "subtitle.score": "Оценка",
  "subtitle.scoreWithValue": "Оценка: {{score}}",
  "subtitle.hearingImpaired": "Для слабослышащих",
  "subtitle.forced": "Принудительные",
  "subtitle.aiTranslated": "ИИ",
  "subtitle.machineTranslated": "Машинный перевод",
  "subtitle.external": "Внешние",
  "subtitle.manualSearch": "Ручной поиск",
  "subtitle.providersRequiredTitle": "Требуется провайдер субтитров",
  "subtitle.providersRequiredBody":
    "Добавьте и включите хотя бы одного провайдера субтитров перед поиском.",
  "subtitle.providersRequiredAction": "Открыть настройки провайдеров субтитров",
  "subtitle.providerUnavailableTitle": "Сервис субтитров недоступен",
  "subtitle.providerUnavailableBody":
    "Сервис субтитров в данный момент недоступен для этого файла.",
  "subtitle.blocklist": "Список блокировок",
  "subtitle.blocklisted": "Субтитры добавлены в список блокировок",
  "subtitle.deleted": "Субтитры удалены",
  "subtitle.onDisk": "На диске",
  "subtitle.releaseInfo": "Релиз",
  "subtitle.provider": "Провайдер",
  "subtitle.flags": "Метки",
  "subtitle.synced": "Синхронизированы",
  "settings.fillerPolicyLabel": "Политика обработки филлерных эпизодов",
  "settings.fillerPolicyDownloadAll": "Загружать все эпизоды",
  "settings.fillerPolicySkipFiller": "Пропускать филлерные эпизоды",
  "settings.recapPolicyLabel": "Политика обработки эпизодов-рекапов",
  "settings.recapPolicyDownloadAll": "Загружать все эпизоды",
  "settings.recapPolicySkipRecap": "Пропускать эпизоды-рекапы",
  "settings.monitorSpecialsLabel": "Отслеживать спецвыпуски и OVA",
  "settings.monitorSpecialsDescription":
    "Автоматически отслеживать специальные эпизоды и OVA при добавлении аниме",
  "settings.interSeasonMoviesLabel": "Межсезонные фильмы",
  "settings.interSeasonMoviesDescription":
    "Создавать сюжетные записи для канонических фильмов между сезонами",
  "settings.monitorFillerMoviesLabel": "Отслеживать фильмы-филлеры",
  "settings.monitorFillerMoviesDescription":
    "Включать фильмы, классифицированные как филлеры, в очередь загрузки",
  "settings.importModeLabel": "Режим импорта",
  "settings.importModeDescription":
    "Выберите, должен ли Scryer сохранять исходный файл после импорта в библиотеку или удалять его.",
  "settings.importModeHardlinkCopy": "Жёсткая ссылка / Копирование",
  "settings.importModeMove": "Перемещение",
  "settings.setPermissionsLinuxLabel": "Устанавливать права Unix",
  "settings.setPermissionsLinuxDescription":
    "Применять настроенные права доступа и группу при импорте в Unix. Числовые значения групп интерпретируются как GID.",
  "settings.fileChmodLabel": "Права доступа для файлов",
  "settings.folderChmodLabel": "Права доступа для папок",
  "settings.chownGroupLabel": "Группа-владелец",
  "settings.fileChmodDeriveFromFolder": "Наследовать права доступа от папки",
  "settings.chmodPresetOwnerWriteEveryoneRead":
    "Владелец - запись, остальные - чтение",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "Владелец и группа - запись, остальные - чтение",
  "settings.chmodPresetOwnerGroupWrite": "Владелец и группа - запись",
  "settings.chmodPresetOwnerWriteGroupRead":
    "Владелец - запись, группа - чтение",
  "settings.chmodPresetEveryoneWrite": "Запись для всех",
  "settings.chmodPresetCustom": "Пользовательские настройки",
  "settings.sidecarFilesTitle": "Дополнительные файлы",
  "settings.libraryFullHashBackfillTitle": "Фоновое хеширование",
  "settings.libraryFullHashBackfillLabel": "Хешировать файлы ночью",
  "settings.libraryFullHashBackfillDescription":
    "Ночью один раз читает каждый файл этой библиотеки, чтобы записать полный хеш его содержимого. Отключите для библиотек на дисках, которые вы держите остановленными; тогда хеш файла читается, только когда он нужен для перемещения, импорта или проверки.",
  "settings.libraryFullHashBackfillDisableTitle":
    "Отключить ночное хеширование?",
  "settings.libraryFullHashBackfillDisableWarning":
    "Отключение снижает способность Scryer гарантировать, что некоторые перемещения файлов на 100 % безопасны.",
  "settings.libraryFullHashBackfillDisableConfirm": "Отключить",
  "settings.libraryFullHashBackfillEnabledStatus":
    "Ночное хеширование для этой библиотеки включено.",
  "settings.libraryFullHashBackfillDisabledStatus":
    "Ночное хеширование для этой библиотеки отключено.",
  "settings.identityStorageTitle": "Идентификация и хранилище",
  "settings.mediaProfilesTitle": "Профили медиа",
  "settings.mediaProfilesHelp":
    "Оставьте значение «Наследовать настройки каталога», чтобы использовать параметры каталога, или задайте собственные параметры для каждой библиотеки. Итоговое значение отображается под каждым параметром.",
  "settings.importBehaviorTitle": "Поведение при импорте",
  "settings.libraryUnsavedChanges": "Несохранённые изменения",
  "settings.nfoWriteOnImportLabel": "Создавать NFO-файлы при импорте",
  "settings.nfoWriteOnImportDescription":
    "Создавать файлы метаданных .nfo, совместимые с Kodi, Jellyfin и Emby, рядом с импортированными медиафайлами; существующий файл .nfo никогда не перезаписывается",
  "settings.plexmatchWriteOnImportLabel": "Создавать .plexmatch при импорте",
  "settings.plexmatchWriteOnImportDescription":
    "Создавать файлы-подсказки Plex для точного сопоставления сериалов без определения по имени",
  "settings.minAvailabilityLabel": "Минимальная доступность",
  "settings.minAvailability.announced": "Анонсировано",
  "settings.minAvailability.in_cinemas": "В кинотеатрах",
  "settings.minAvailability.released": "Выпущено",
  "status.titleRequired": "Необходимо указать название.",
  "status.facetRequired": "Необходимо указать категорию.",
  "status.catalogAddSuccess": "{{name}} добавлено в каталог.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}} добавлено в каталог. Автоматический поиск поставлен в очередь.",
  "status.requestSubmitted": "Запрос для {{name}} отправлен.",
  "status.queueSuccess": "{{name}} добавлено в очередь",
  "status.primaryMovieFileUpdated": "Основной файл фильма обновлён",
  "status.queuedLatest": "Последний релиз для {{name}} добавлен в очередь",
  "status.nothingFound": "Результаты не найдены.",
  "status.searchingTvdb": "Поиск метаданных TVDB для «{{query}}».",
  "status.foundTvdb": "Найдено результатов TVDB: {{count}}.",
  "status.foundNzb": "Найдено результатов NZBGeek: {{count}}.",
  "status.renamePreviewGenerated":
    "Предварительный просмотр готов: можно переименовать {{renamable}} из {{total}} файлов.",
  "status.releaseMissingCandidateToken":
    "В выбранном релизе отсутствует подтверждённый токен кандидата.",
  "status.deleteCatalogConfirm":
    "Удалить {{name}} из каталога? Используйте параметр ниже, чтобы также удалить локальные файлы.",
  "status.bulkMonitorSuccess":
    "Включено отслеживание для {{count}} материалов.",
  "status.bulkMonitorPartial":
    "Включено отслеживание для {{count}} материалов; ошибок: {{failed}}.",
  "status.bulkMonitorFailed":
    "Не удалось включить отслеживание для выбранных материалов.",
  "status.bulkUnmonitorSuccess":
    "Отключено отслеживание для {{count}} материалов.",
  "status.bulkUnmonitorPartial":
    "Отключено отслеживание для {{count}} материалов; ошибок: {{failed}}.",
  "status.bulkUnmonitorFailed":
    "Не удалось отключить отслеживание для выбранных материалов.",
  "status.bulkTitleUpdateSuccess": "Обновлено материалов: {{count}}.",
  "status.bulkTitleUpdatePartial":
    "Обновлено материалов: {{count}}; ошибок: {{failed}}.",
  "status.bulkTitleUpdateFailed": "Не удалось обновить выбранные материалы.",
  "status.bulkDeletePreviewFailed":
    "Не удалось подготовить предварительный просмотр удаления для {{failed}} выбранных материалов.",
  "status.bulkTitleDeleteFailed": "Не удалось удалить выбранные материалы.",
  "status.titleMatchUpdated": "Соответствие для {{name}} обновлено.",
  "status.languageChanged": "Язык интерфейса изменён на {{language}}.",
  "status.editingIndexer": "Редактирование индексатора {{name}}",
  "status.editingDownloadClient": "Редактирование клиента загрузки {{name}}",
  "status.editingSubtitleProvider":
    "Редактирование провайдера субтитров {{name}}",
  "status.deletingUser": "Удалить пользователя {{name}}?",
  "status.deletingUserListsWarning":
    "Списки, на которые подписан этот пользователь, и история их синхронизации тоже будут удалены.",
  "status.userLoginEnabled": "Вход для пользователя {{name}} включён.",
  "status.userLoginDisabled": "Вход для пользователя {{name}} отключён.",
  "status.deletingIndexer": "Удалить индексатор {{name}}?",
  "status.deletingSubtitleProvider": "Удалить провайдера субтитров {{name}}?",
  "status.userRequired": "Необходимо указать имя пользователя и пароль.",
  "status.passwordRequired": "Необходимо указать пароль.",
  "status.failedToCreate": "Не удалось создать элемент.",
  "status.failedToDelete": "Не удалось удалить элемент.",
  "status.failedToLoad": "Не удалось загрузить данные.",
  "status.failedToUpdate": "Не удалось обновить элемент.",
  "status.managePermissionsRequired":
    "Для редактирования разрешений требуется право «Управление разрешениями».",
  "status.indexerCreated": "Индексатор сохранён.",
  "status.indexerUpdated": "Индексатор обновлён.",
  "status.indexerSynced": "Синхронизированы индексаторы, управляемые {{name}}.",
  "status.mismatchRecoveryQueued":
    "В очередь добавлено элементов восстановления несоответствий: {{count}}.",
  "status.titleScanSuccess":
    "Сканирование завершено. Импортировано: {{imported}}, пропущено: {{skipped}}, не сопоставлено: {{unmatched}}.",
  "status.titleMonitoringEnabled": "Мониторинг материала включён.",
  "status.titleMonitoringDisabled": "Мониторинг материала отключён.",
  "status.indexerDeleted": "Индексатор {{name}} удалён.",
  "plugins.failure.invalidConfig":
    "Плагин не может использовать эти настройки. Проверьте их и повторите попытку.",
  "plugins.failure.authFailed":
    "Сервис отклонил данные для входа. Проверьте API-ключ, имя пользователя или пароль.",
  "plugins.failure.rateLimited":
    "Сервис попросил Scryer снизить частоту запросов. Повторите попытку немного позже.",
  "plugins.failure.upstreamUnavailable":
    "Не удалось связаться с сервисом, или он не ответил. Проверьте адрес и повторите попытку.",
  "plugins.failure.unsupported": "Плагин не поддерживает эту операцию.",
  "plugins.failure.temporary":
    "У плагина возникла временная проблема. Повторите попытку немного позже.",
  "plugins.failure.permanent":
    "Плагину не удалось выполнить этот запрос. Повторная попытка не поможет, пока что-то не изменится.",
  "plugins.failure.hostFailure":
    "Плагин неожиданно остановился. Подробности есть в журнале Scryer.",
  "plugins.failure.timedOut": "Плагин слишком долго не отвечал.",
  "plugins.failure.resourceLimit": "Плагину не хватило памяти.",
  "plugins.failure.withDetail": "{{reason}} Подробности: {{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "Сервис отклонил имя пользователя или пароль. Проверьте их и повторите попытку.",
  "plugins.failure.invalidApiKey":
    "Сервис отклонил API-ключ. Проверьте ключ и повторите попытку.",
  "plugins.failure.invalidPasskey":
    "Сервис отклонил passkey. Проверьте passkey и повторите попытку.",
  "plugins.failure.invalidCookie":
    "Сервис отклонил cookie сеанса. Скопируйте свежий cookie из браузера и повторите попытку.",
  "plugins.failure.captchaRequired":
    "Сервис запрашивает CAPTCHA. Войдите один раз на его сайте, затем повторите попытку.",
  "plugins.failure.twoFactorRequired":
    "Для этого входа сервис требует код двухфакторной аутентификации. Используйте вместо этого API-ключ или пароль приложения.",
  "plugins.failure.accountBanned":
    "Сервис заблокировал эту учётную запись. Обратитесь в сервис, чтобы решить проблему.",
  "plugins.failure.accountDisabled":
    "Сервис отключил эту учётную запись. Проверьте учётную запись на сайте сервиса.",
  "plugins.failure.endpointNotFound":
    "Сервис не найден по этому адресу. Проверьте URL и базовый путь.",
  "plugins.failure.tlsError":
    "Не удалось установить защищённое соединение с сервисом. Проверьте адрес и его сертификат.",
  "plugins.failure.invalidResponse":
    "Сервис прислал ответ, который плагин не смог прочитать. Убедитесь, что адрес указывает на нужный сервис.",
  "plugins.failure.quotaExceeded":
    "Учётная запись исчерпала квоту сервиса. Дождитесь её сброса или увеличьте лимит.",
  "plugins.failure.itemNotFound": "Этого элемента в сервисе больше нет.",
  "plugins.failure.downloadRejected": "Клиент загрузки отклонил эту загрузку.",
  "plugins.failure.pathNotWritable":
    "Плагин не смог записать данные в указанную папку. Убедитесь, что она существует и доступна для записи.",
  "plugins.failure.unknown": "Плагин сообщил о проблеме: {{code}}.",
  "status.testingIndexerConnection": "Проверка подключения...",
  "status.indexerConnectionTestPassed":
    "Подключение к индексатору успешно проверено.",
  "status.indexerConnectionTestFailed":
    "Не удалось проверить подключение к индексатору.",
  "status.testingSubtitleProviderConnection":
    "Проверка подключения к провайдеру субтитров...",
  "status.subtitleProviderConnectionTestPassed":
    "Подключение к провайдеру субтитров успешно проверено.",
  "status.subtitleProviderConnectionTestFailed":
    "Не удалось проверить подключение к провайдеру субтитров.",
  "status.ruleCreated": "Правило сохранено.",
  "status.ruleUpdated": "Правило обновлено.",
  "status.ruleDeleted": "Правило {{name}} удалено.",
  "status.ruleToggled": "Правило {{name}}: {{state}}.",
  "status.editingRule": "Редактирование правила {{name}}",
  "status.deletingRule": "Удалить правило {{name}}?",
  "status.mediaServerCreated": "Подключение к медиасерверу сохранено.",
  "status.mediaServerRefreshSubscriptionFailed":
    "Подключение к медиасерверу сохранено, но эти подписки на обновление библиотеки не созданы: {{events}}. {{reason}}",
  "status.mediaServerUpdated": "Подключение к медиасерверу обновлено.",
  "status.mediaServerDeleted": "Медиасервер {{name}} удалён.",
  "status.plexServersDiscovered": "Серверы Plex загружены.",
  "status.editingMediaServer": "Редактирование медиасервера {{name}}",
  "status.deletingMediaServer": "Удалить медиасервер {{name}}?",
  "status.testingMediaServerConnection": "Проверка подключения к {{server}}...",
  "status.mediaServerConnectionTestPassed":
    "Подключение к {{server}} успешно проверено.",
  "status.mediaServerConnectionTestFailed":
    "Не удалось проверить подключение к {{server}}.",
  "status.downloadClientCreated": "Клиент загрузки сохранён.",
  "status.downloadClientUpdated": "Клиент загрузки обновлён.",
  "status.downloadClientDeletedWithMappings":
    "Клиент загрузки {{name}} удалён. {{count}} индексаторов переключены в режим «Автоматически».",
  "status.indexerDownloadClientMappingSaving":
    "Сохранение маршрутизации клиента загрузки...",
  "status.indexerDownloadClientMappingSaved":
    "Маршрутизация клиента загрузки для {{name}} сохранена.",
  "status.testingDownloadClient": "Проверка подключения к {{client}}...",
  "status.downloadClientConnectionTestPassed":
    "Подключение к {{client}} успешно проверено.",
  "status.downloadClientConnectionTestFailed":
    "Не удалось проверить подключение к {{client}}.",
  "status.autoSearchNoCandidates":
    "Релиз для {{name}} не найден: ни один индексатор не вернул кандидатов. Проверьте категории маршрутизации и состояние индексаторов.",
  "status.autoSearchAllRejected":
    "Релиз для {{name}} не найден: автоматический поиск отклонил все {{count}} кандидатов. {{reasons}}",
  "status.queueFailed": "Операция с очередью завершилась ошибкой.",
  "status.grabFailed": "Не удалось отправить релиз на загрузку.",
  "status.grabResultUnavailable":
    "Отправка релиза на загрузку завершена, но её результат больше недоступен. Проверьте очередь загрузок.",
  "status.grabOutcomeUnknown":
    "Не удалось дождаться окончания отправки релиза на загрузку. Проверьте очередь загрузок.",
  "status.apiError": "Ошибка запроса.",
  "status.permissionDenied": "У вас нет прав для выполнения этого действия.",
  "user.created": "Пользователь {{name}} создан.",
  "user.permissionsUpdated": "Разрешения для пользователя {{name}} обновлены.",
  "user.passwordUpdated": "Пароль пользователя {{name}} обновлён.",
  "user.mfaReset": "MFA для пользователя {{name}} сброшена.",
  "profile.accountInfo": "Учётная запись",
  "profile.appearance": "Внешний вид",
  "profile.facetVisibility": "Типы медиа",
  "profile.facetVisibilityDescription":
    "Выберите, какие типы медиа показывать в навигации, подборках, поиске и списках выбора. Уже добавленные тайтлы остаются доступны.",
  "profile.facetVisibilityLastVisible":
    "Хотя бы один тип медиа должен оставаться видимым.",
  "profile.facetVisibilityDisabledByAdmin":
    "Администратор отключил этот тип медиа для всех.",
  "profile.facetVisibilitySaved": "Настройка типов медиа сохранена.",
  "profile.appearanceDescription":
    "Настройте внешний вид Scryer для своей учётной записи.",
  "profile.highlightColor": "Цвет выделения",
  "profile.highlightColorHelp":
    "Используется для выделения выбранных элементов, активной навигации, значков и основных действий.",
  "profile.highlightColorCustom": "Пользовательский цвет",
  "profile.highlightColorModel": "Цветовая модель",
  "profile.highlightColorApply": "Применить цвет",
  "profile.highlightColorCancel": "Отмена",
  "profile.highlightColorSaved": "Цвет выделения обновлён.",
  "profile.highlightColorSaveFailed": "Не удалось обновить цвет выделения.",
  "color.indigo": "Индиго",
  "color.violet": "Фиолетовый",
  "color.sky": "Небесный",
  "color.teal": "Бирюзовый",
  "color.emerald": "Изумрудный",
  "color.green": "Зелёный",
  "color.cyan": "Циан",
  "color.rose": "Розовый",
  "color.red": "Красный",
  "color.fuchsia": "Фуксия",
  "color.magenta": "Маджента",
  "color.crab": "Крабовый",
  "profile.changePassword": "Изменить пароль",
  "profile.currentPassword": "Текущий пароль",
  "profile.newPassword": "Новый пароль",
  "profile.confirmPassword": "Подтвердите пароль",
  "profile.passwordMismatch": "Пароли не совпадают",
  "profile.passwordUpdated": "Пароль успешно обновлён.",
  "profile.passkeys": "Ключи доступа",
  "profile.passkeysDescription":
    "Добавляйте и удаляйте ключи доступа для более быстрого входа на ваших устройствах.",
  "profile.passkeyAdd": "Добавить ключ доступа",
  "profile.passkeyAdding": "Добавление ключа доступа…",
  "profile.passkeyLabel": "Ключ доступа",
  "profile.passkeyCreatedAt": "Создан",
  "profile.passkeyLastUsedAt": "Последнее использование",
  "profile.passkeyNeverUsed": "Никогда не использовался",
  "profile.passkeyAdded": "Ключ доступа добавлен.",
  "profile.passkeyDeleted": "Ключ доступа удалён.",
  "profile.passkeyDeleteFailed": "Не удалось удалить ключ доступа.",
  "profile.passkeyOperationFailed": "Ошибка запроса ключа доступа.",
  "profile.totp": "Приложение-аутентификатор",
  "profile.totpDescription":
    "Используйте одноразовые коды из 1Password или другого приложения-аутентификатора для дополнительной проверки.",
  "profile.totpStartEnrollment": "Настроить аутентификатор",
  "profile.totpOpenSetupLink": "Открыть ссылку для настройки",
  "profile.totpSecret": "Ключ настройки",
  "profile.totpCode": "Одноразовый код",
  "profile.totpVerifyAndEnable": "Проверить и включить",
  "profile.totpEnabled": "Приложение-аутентификатор включено.",
  "profile.totpDisabled": "Приложение-аутентификатор отключено.",
  "profile.totpEnabledAt": "Включено",
  "profile.totpLastUsedAt": "Последнее использование",
  "profile.totpRecoveryRemaining": "Осталось кодов восстановления",
  "profile.totpRecoveryCodes": "Коды восстановления",
  "profile.totpActionDescription":
    "Введите код аутентификатора для управления этим приложением.",
  "profile.totpDisable": "Отключить аутентификатор",
  "profile.totpRegenerateRecoveryCodes": "Создать новые коды восстановления",
  "profile.totpRecoveryCodesRegenerated": "Коды восстановления обновлены.",
  "profile.totpOperationFailed": "Ошибка запроса аутентификатора.",
  "profile.linkedAccountsEmpty": "Внешние учётные записи ещё не связаны.",
  "profile.linkedAccountsLoadFailed":
    "Не удалось загрузить связанные учётные записи.",
  "profile.linkAccountLoadFailed":
    "Не удалось загрузить параметры подключения.",
  "profile.linkedAccountConnection": "Подключение",
  "profile.linkedAccountUnknownConnection": "Неизвестное подключение",
  "profile.linkedAccountStatus": "Статус",
  "profile.linkJellyfinAccount": "Подключить Jellyfin / Silo",
  "profile.linkPlexAccount": "Подключить Plex",
  "profile.linkAccountConnection": "Подключение",
  "profile.linkAccountUsername": "Имя пользователя",
  "profile.linkAccountChooseAccount": "Выберите учётную запись",
  "profile.linkAccountAlreadyLinked": "{{username}} (уже привязана)",
  "profile.linkAccountPassword": "Пароль",
  "profile.linkAccountPasswordlessHint":
    "Оставьте поле пустым, если для этой учётной записи Jellyfin пароль не используется. Учётные записи без пароля можно привязать, но их нельзя использовать для входа в Scryer.",
  "profile.linkAccountSubmit": "Подключить учётную запись",
  "profile.linkAccountCancel": "Отмена",
  "profile.linkAccountNoConnections": "Нет доступных подключений.",
  "profile.linkAccountLinked": "Внешняя учётная запись подключена.",
  "profile.linkAccountFailed": "Не удалось подключить внешнюю учётную запись.",
  "profile.signInWithPlexToLink": "Войти через Plex",
  "profile.unlinkAccount": "Отвязать",
  "profile.linkedAccountUnlinked": "Связанная учётная запись удалена.",
  "profile.linkedAccountUnlinkFailed": "Не удалось отвязать учётную запись.",
  "auth.signIn": "Войти",
  "auth.signingIn": "Выполняется вход…",
  "auth.username": "Имя пользователя",
  "auth.password": "Пароль",
  "auth.totpCode": "Одноразовый код",
  "auth.signInFailedGeneric":
    "Не удалось выполнить вход. Проверьте введённые данные и попробуйте снова.",
  "auth.signInRateLimited":
    "Слишком много попыток входа. Подождите немного и повторите попытку.",
  "auth.signInWithScryerPassword": "Войти с помощью пароля Scryer",
  "auth.signInWithJellyfin": "Войти через Jellyfin / Silo",
  "auth.jellyfinFailed": "Не удалось выполнить вход через Jellyfin.",
  "auth.signInWithPlex": "Войти через Plex",
  "auth.plexFailed": "Не удалось выполнить вход через Plex.",
  "auth.plexPinFlowPending": "Завершите вход в открывшемся окне Plex.",
  "auth.passkeySigningIn": "Выполняется вход с помощью ключа доступа…",
  "auth.passkeyUnsupported": "Этот браузер не поддерживает ключи доступа.",
  "auth.passkeyCancelled": "Запрос ключа доступа был отменён.",
  "auth.totpCodeRequired":
    "Введите одноразовый код Scryer, чтобы завершить вход.",
  "auth.mfaSetupTitle": "Настройка MFA в Scryer",
  "auth.mfaSetupDescription":
    "Вход выполнен успешно. Настройте одноразовые коды Scryer сейчас, чтобы в будущем можно было подтверждать вход.",
  "auth.mfaSetupStartFailed": "Не удалось начать настройку MFA.",
  "auth.mfaSetupCompleteFailed": "Не удалось завершить настройку MFA.",
  "auth.mfaSetupCancel": "Вернуться к входу",
  "auth.mfaRecoveryCodesDescription":
    "Сохраните эти коды восстановления в безопасном месте. Каждый код можно использовать один раз, если у вас не будет доступа к приложению-аутентификатору.",
  "auth.continue": "Продолжить",
  "auth.logoutButton": "Выйти",
  "nav.wanted": "Разыскиваемое",
  "nav.requests": "Запросы",
  "requests.empty": "Для этого фильтра нет ожидающих запросов.",
  "requests.emptyMine": "Для этого фильтра нет запросов.",
  "requests.mode.admin": "Очередь",
  "requests.mode.mine": "Мои",
  "requests.approve": "Одобрить",
  "requests.approveTitle": "Одобрить запрос",
  "requests.approvedQualityProfile": "Одобренный профиль качества",
  "requests.approvedMonitorType": "Одобренный режим отслеживания",
  "requests.dismiss": "Отклонить",
  "requests.reopen": "Открыть снова",
  "requests.requesterFilter.label": "Автор запроса",
  "requests.requesterFilter.all": "Все авторы запросов",
  "status.requestReopened": "Запрос на {{name}} снова открыт.",
  "requests.modify": "Изменить",
  "requests.modifyTitle": "Изменить запрос",
  "requests.saveChanges": "Сохранить изменения",
  "requests.cancelRequest": "Отменить запрос",
  "requests.requesters": "Пользователи",
  "requests.requestedQualityProfile": "Запрошенный профиль качества",
  "requests.requestedMonitorType": "Запрошенный режим отслеживания",
  "requests.libraryDefaultProfile": "Профиль библиотеки по умолчанию",
  "requests.updated": "Обновлено",
  "requests.status.pending": "Ожидает",
  "requests.status.approved": "Одобрено",
  "requests.status.canceled": "Отменено",
  "status.requestApproved": "{{name}} одобрено.",
  "status.requestApprovedSearchFailed":
    "{{name}} одобрено, но поиск не был добавлен в очередь: {{error}}",
  "status.requestDismissed": "Запрос для {{name}} отклонён.",
  "status.requestUpdated": "Запрос для {{name}} обновлён.",
  "status.requestCanceled": "Запрос для {{name}} отменён.",
  "wanted.title": "Разыскиваемые элементы",
  "wanted.refreshing": "Обновление…",
  "wanted.filterTitle": "Фильтр по названию",
  "wanted.filterTitlePlaceholder": "Фильтр по названиям…",
  "wanted.totalCount": "{{count}} элементов",
  "wanted.colTitle": "Название",
  "wanted.colType": "Тип",
  "wanted.colStatus": "Статус",
  "wanted.colConvergence": "Состояние",
  "wanted.colLastSearch": "Последний поиск",
  "wanted.colIndexers": "Индексаторы",
  "wanted.convergence.searching": "Поиск {{covered}}/{{routed}}",
  "wanted.convergence.converged": "Отслеживание через RSS",
  "wanted.convergence.convergedHint":
    "Поиск выполнен по всем индексаторам — новые релизы будут поступать через RSS. Запустите поиск повторно, чтобы проверить ещё раз.",
  "wanted.convergence.deferred": "Ожидание квоты индексатора",
  "wanted.convergence.deferredHint":
    "Все оставшиеся индексаторы находятся в режиме ожидания или исчерпали квоту. Поиск автоматически возобновится позже.",
  "wanted.convergence.queuedHot": "В очереди · недавно",
  "wanted.convergence.queuedCold": "В очереди · длительный поиск",
  "wanted.searchJobStarted": "Поиск запущен.",
  "wanted.searchJobComplete":
    "Поиск завершён: проверено — {{processed}}, загружено — {{grabbed}}, ошибок — {{failed}}.",
  "wanted.searchJobCancelled":
    "Поиск отменён после обработки {{processed}} элементов; загружено — {{grabbed}}.",
  "wanted.colPhase": "Этап",
  "wanted.colLatestDecision": "Последнее решение",
  "wanted.colScore": "Оценка",
  "wanted.searchNow": "Искать сейчас",
  "wanted.pause": "Приостановить",
  "wanted.resume": "Продолжить",
  "wanted.actionRecoverMismatch": "Исправить несоответствие",
  "wanted.status.wanted": "Требуется",
  "wanted.status.grabbed": "Загружено",
  "wanted.status.completed": "Завершено",
  "wanted.status.paused": "Приостановлено",
  "wanted.type.movie": "Фильм",
  "wanted.type.episode": "Эпизод",
  "wanted.type.seriesMovie": "Фильм сериала",
  "wanted.decision.eligible": "Подходит",
  "wanted.decision.titleMismatch": "Несоответствие названия",
  "wanted.decision.episodeMismatch": "Несоответствие эпизода",
  "wanted.decision.categoryMismatch": "Несоответствие категории",
  "wanted.decision.ambiguousIdentity": "Неоднозначное совпадение",
  "wanted.decision.qualityBlocked": "Заблокировано профилем качества",
  "wanted.decision.episodeAvailabilityBlocked": "Ожидает даты выхода",
  "wanted.decision.upgradeRejected": "Обновление отклонено",
  "wanted.decision.pendingDelay": "Отложено",
  "wanted.decision.alreadyActive": "Уже активно",
  "wanted.decision.queuedItemBlocksUpgrade": "Ожидает текущую загрузку",
  "wanted.decision.acceptInitial": "Первичное принятие",
  "wanted.decision.acceptUpgrade": "Обновление принято",
  "wanted.decision.rejectInsufficientDelta": "Недостаточная разница",
  "wanted.decision.rejectCooldown": "Период ожидания",
  "wanted.decision.rejectNotAllowed": "Не разрешено",
  "wanted.loadingDecisions": "Загрузка решений по релизам…",
  "wanted.noDecisions": "Решения по релизам ещё не зарегистрированы.",
  "wanted.noItems": "Разыскиваемые элементы не найдены.",
  "wanted.context.movie": "Разыскиваемый фильм",
  "wanted.context.episode": "Разыскиваемый эпизод",
  "wanted.context.seasonEpisode":
    "Разыскиваемый эпизод сезона {{seasonNumber}}",
  "wanted.context.seriesMovie": "Разыскиваемый фильм сериала",
  "wanted.prev": "Предыдущий",
  "wanted.next": "Следующий",
  "wanted.timeNow": "сейчас",
  "wanted.timeHoursMinutes": "{{hours}} ч {{minutes}} мин",
  "wanted.timeMinutes": "{{minutes}} мин",
  "wanted.decRelease": "Релиз",
  "wanted.decDecision": "Решение",
  "wanted.decScore": "Оценка",
  "wanted.decDelta": "Разница",
  "wanted.decSize": "Размер",
  "wanted.decDate": "Дата",
  "wanted.scoreBreakdown": "Подробности оценки",
  "wanted.tabWanted": "Разыскиваемые элементы",
  "wanted.tabCutoff": "Порог качества не достигнут",
  "wanted.tabWaiting": "Ожидают доступности",
  "waiting.title": "Ожидают доступности",
  "waiting.noItems": "Нет отслеживаемых фильмов, ожидающих доступности.",
  "cutoff.title": "Обновления",
  "cutoff.searchAll": "Искать всё",
  "cutoff.searchProgress": "Поиск {{current}} из {{total}}…",
  "cutoff.colTitleEpisode": "Название / Эпизод",
  "cutoff.colCurrentQuality": "Текущее качество",
  "cutoff.colTargetQuality": "Целевое качество",
  "cutoff.noItems":
    "Все отслеживаемые фильмы и эпизоды соответствуют пороговому уровню профиля качества.",
  "cutoff.totalCount": "{{count}} элементов ниже порогового уровня",
  "cutoff.filterFacet": "Тип",
  "cutoff.allFacets": "Все типы",
  "settings.notifications": "Уведомления",
  "settings.notificationChannels": "Каналы",
  "settings.notificationSubscriptions": "Подписки",
  "settings.notificationChannelCreate": "Добавить канал",
  "settings.notificationChannelCreateNew": "Создать новый канал",
  "settings.notificationChannelUpdate": "Обновить канал",
  "settings.notificationSubscriptionCreate": "Добавить подписку",
  "settings.notificationSubscriptionCreateNew": "Создать новую подписку",
  "settings.notificationSubscriptionUpdate": "Обновить подписку",
  "settings.notificationChannelConfirmDiscardTitle":
    "Отменить текущие изменения канала?",
  "settings.notificationChannelConfirmDiscardDescription":
    "Все внесённые изменения канала будут потеряны.",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "Отменить текущие изменения подписки?",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "Все внесённые изменения подписки будут потеряны.",
  "settings.notificationNoChannels": "Каналы уведомлений не настроены.",
  "settings.notificationNoSubscriptions":
    "Подписки на уведомления не настроены.",
  "settings.notificationEventType": "Тип события",
  "settings.notificationScope": "Область действия",
  "settings.notificationScope.global": "Глобальная",
  "settings.notificationScope.facet": "Категория",
  "settings.notificationScope.title": "Название",
  "settings.notificationScopeId": "Идентификатор области",
  "settings.notificationScopeIdPlaceholderTitle": "Идентификатор названия",
  "settings.notificationChannel": "Канал",
  "settings.notificationTest": "Проверить",
  "settings.notificationTestSuccess":
    "Тестовое уведомление успешно отправлено.",
  "settings.notificationTestFailed":
    "Не удалось отправить тестовое уведомление.",
  "settings.notificationProviderType": "Тип провайдера",
  "settings.notificationNoProviders":
    "Плагины уведомлений не установлены. Сначала установите плагин уведомлений на странице «Плагины».",
  "settings.notificationJellyfinSubscriptionHint":
    "Завершение импорта — стандартный триггер для запуска сканирования Jellyfin / Silo после импорта. Здесь доступны только события Jellyfin / Silo, способные обновить библиотеку.",
  "settings.notificationEvent.grab": "Релиз получен",
  "settings.notificationEvent.download": "Ошибка загрузки",
  "settings.notificationEvent.upgrade": "Обновление импортировано",
  "settings.notificationEvent.importComplete": "Импорт завершён",
  "settings.notificationEvent.importRejected": "Импорт заблокирован",
  "settings.notificationEvent.rename": "Файл переименован",
  "settings.notificationEvent.titleAdded": "Название добавлено",
  "settings.notificationEvent.titleDeleted": "Название удалено",
  "settings.notificationEvent.titleMoved": "Название перемещено",
  "settings.notificationEvent.fileDeleted": "Файл удалён",
  "settings.notificationEvent.fileRestored": "Файл восстановлен",
  "settings.notificationEvent.fileDeletedForUpgrade":
    "Файл удалён для обновления",
  "settings.notificationEvent.postProcessingCompleted":
    "Постобработка завершена",
  "settings.notificationEvent.subtitleDownloaded": "Субтитры загружены",
  "settings.notificationEvent.subtitleSearchFailed":
    "Не удалось найти субтитры",
  "settings.notificationEvent.mediaRequestSubmitted":
    "Запрос на медиаконтент отправлен",
  "settings.notificationEvent.mediaRequestApproved":
    "Запрос на медиаконтент одобрен",
  "settings.notificationEvent.mediaRequestRejected":
    "Запрос на медиаконтент отклонён",
  "settings.notificationEvent.mediaRequestCanceled":
    "Запрос на медиаконтент отменён",
  "settings.notificationEvent.healthIssue": "Обнаружена проблема",
  "settings.notificationEvent.healthRestored":
    "Работоспособность восстановлена",
  "settings.notificationEvent.applicationUpdate": "Обновление приложения",
  "settings.notificationEvent.manualInteractionRequired":
    "Требуется вмешательство пользователя",
  "settings.notificationEvent.test": "Тестовое уведомление",
  "status.notificationChannelCreated": "Канал уведомлений сохранён.",
  "status.notificationChannelUpdated": "Канал уведомлений обновлён.",
  "status.notificationChannelDeleted": "Канал уведомлений {{name}} удалён.",
  "status.notificationSubscriptionCreated":
    "Подписка на уведомления сохранена.",
  "status.notificationSubscriptionUpdated":
    "Подписка на уведомления обновлена.",
  "status.notificationSubscriptionDeleted": "Подписка на уведомления удалена.",
  "status.editingNotificationChannel": "Редактирование канала {{name}}",
  "status.deletingNotificationChannel": "Удалить канал уведомлений {{name}}?",
  "status.editingNotificationSubscription": "Редактирование подписки",
  "status.deletingNotificationSubscription":
    "Удалить эту подписку на уведомления?",
  "wanted.tabPending": "Ожидающие",
  "pending.title": "Ожидающие релизы",
  "pending.noItems": "Нет ожидающих релизов.",
  "pending.colRelease": "Релиз",
  "pending.colScore": "Оценка",
  "pending.colSize": "Размер",
  "pending.colIndexer": "Индексатор",
  "pending.colAddedAt": "Добавлен",
  "pending.colDelayUntil": "Доступен",
  "pending.colReason": "Причина",
  "pending.colRole": "Роль",
  "pending.role.primary": "Основной",
  "pending.role.fallback": "Резервный",
  "pending.status.needsReview": "Требует проверки",
  "pending.phase.needsReview": "Проверка",
  "pending.forceGrab": "Загрузить сейчас",
  "pending.dismiss": "Отклонить",
  "pending.grabbed": "Релиз загружен.",
  "pending.grabRejected":
    "Загрузка отклонена — релиз заблокирован или недоступен.",
  "pending.dismissed": "Релиз отклонён.",
  "setup.welcomeTitle": "Добро пожаловать в Scryer",
  "setup.welcomeDescription":
    "Давайте настроим основные параметры, чтобы начать работу.",
  "setup.freshSetup": "Настроить с нуля",
  "setup.freshSetupDescription":
    "Настройте пути к медиафайлам, установите провайдеров, например qBittorrent, и поэтапно добавьте клиентов и индексаторы.",
  "setup.importSetup": "Импорт из Sonarr / Radarr",
  "setup.importSetupDescription":
    "Перенесите существующую конфигурацию в Scryer.",
  "setup.restoreSetup": "Восстановить из резервной копии",
  "setup.restoreSetupDescription":
    "Загрузите резервную копию Scryer и восстановите этот новый экземпляр.",
  "setup.stepPersona": "Профиль",
  "setup.stepMediaPaths": "Пути к медиафайлам",
  "setup.stepPlugins": "Плагины",
  "setup.stepDownloadClient": "Клиент загрузки",
  "setup.stepIndexer": "Индексатор",
  "setup.stepSummary": "Сводка",
  "setup.stepConnect": "Подключение",
  "setup.stepRestore": "Восстановление",
  "setup.restoreTitle": "Восстановление из резервной копии",
  "setup.restoreDropTargetTitle": "Перетащите файл резервной копии сюда",
  "setup.restoreDropTargetFormats":
    "Поддерживаются только зашифрованные резервные копии .enc.",
  "setup.restoreSelectFile": "Выбрать файл",
  "setup.restoreClearFile": "Очистить выбор",
  "setup.restoreNoFile": "Выберите файл резервной копии, чтобы продолжить.",
  "setup.restorePasswordRequired":
    "Введите пароль от архива, чтобы продолжить.",
  "setup.restoreInspect": "Проверить архив",
  "setup.restoreApply": "Восстановить",
  "setup.restoreChooseAnother": "Выбрать другой архив",
  "setup.restoreSummaryTitle": "Содержимое резервной копии",
  "setup.restoreConfirmDescription":
    "Будет заменена база данных нового экземпляра, восстановлены секретные данные и выполнен перезапуск Scryer.",
  "setup.restoreCreatedAt": "Создан",
  "setup.restoreSourceVersion": "Версия источника",
  "setup.restoreSourceEngine": "Движок источника",
  "setup.restoreMigrationKey": "Ключ миграции",
  "setup.restoreTotalRows": "Всего записей",
  "setup.personaTitle": "Предпочтения качества",
  "setup.personaDescription":
    "Выберите целевое качество и профиль оценки для каждого типа контента.",
  "setup.facetMovies": "Фильмы",
  "setup.facetSeries": "Сериалы",
  "setup.facetAnime": "Аниме",
  "setup.qualityTarget": "Качество",
  "setup.scoringFocus": "Профиль",
  "setup.personaBalancedDesc":
    "Оптимальные настройки для большинства пользователей. Хорошее качество без приоритета ремуксов.",
  "setup.personaAudiophileDesc":
    "Максимальное качество. Приоритет отдаётся BluRay, ремуксам, аудио без потерь, HDR и файлам большого размера.",
  "setup.personaEfficientDesc":
    "Лучшее качество при минимальном размере. Предпочтение отдаётся x265, WEB-DL и компактным кодировкам.",
  "setup.personaCompatibleDesc":
    "Максимальная совместимость. Предпочтение H.264 перед H.265, отказ от Dolby Vision и поддержка большинства устройств.",
  "setup.pluginsTitle": "Установите провайдеров, которых хотите использовать",
  "setup.pluginsDescription":
    "Некоторые сервисы, например qBittorrent, необходимо установить как плагины, прежде чем их можно будет настроить в Scryer.",
  "setup.pluginsBuiltInTitle": "Уже включено",
  "setup.pluginsBuiltInDescription":
    "NZBGet и SABnzbd уже доступны и не требуют дополнительной установки.",
  "setup.pluginsAvailableHint":
    "Установите официальные плагины, которые планируете использовать на этом сервере. Позже их можно изменить в настройках.",
  "setup.pluginsNoneFound":
    "Плагины не найдены. Обновите реестр или продолжайте использовать встроенные провайдеры.",
  "setup.mediaPathsTitle": "Где хранятся ваши медиафайлы?",
  "setup.mediaPathsDescription":
    "Укажите корневые папки, в которых Scryer будет организовывать ваши фильмы и сериалы.",
  "setup.moviesPath": "Путь к фильмам",
  "setup.seriesPath": "Путь к сериалам",
  "setup.animePath": "Путь к аниме",
  "setup.optional": "(необязательно)",
  "setup.browse": "Обзор",
  "setup.mediaPathNotReachable": "Путь пока недоступен",
  "setup.mediaPathsNotReachableWarning":
    "Некоторые пути к медиафайлам пока недоступны. Они были сохранены, и их можно изменить позже в настройках.",
  "setup.mediaPathsStoredRootsLoaded":
    "Сохранённые папки ваших библиотек загружены и заменили список. Проверьте папки и снова нажмите «Далее».",
  "setup.mediaPathsVerificationUnavailable":
    "Не удалось проверить указанные пути. Вы можете продолжить настройку и изменить их позже в настройках.",
  "setup.downloadClientTitle": "Добавьте клиент загрузки",
  "setup.downloadClientDescription":
    "Scryer отправляет загрузки в выбранный вами клиент. Плагины, установленные на предыдущем этапе, появятся здесь.",
  "setup.indexerTitle": "Добавьте индексатор",
  "setup.indexerDescription":
    "Индексаторы предоставляют базу данных релизов, в которой выполняет поиск Scryer.",
  "setup.summaryTitle": "Всё готово",
  "setup.summaryDescription":
    "Ниже приведены выбранные вами параметры. Вы сможете изменить их позже в настройках.",
  "setup.summaryPersona": "Профиль",
  "setup.summaryMediaPaths": "Пути к медиафайлам",
  "setup.summaryDownloadClient": "Клиент загрузки",
  "setup.summaryIndexer": "Индексатор",
  "setup.next": "Далее",
  "setup.back": "Назад",
  "setup.finish": "Завершить настройку",
  "setup.importOnly": "Только импорт",
  "setup.importAndScan": "Импортировать и просканировать",
  "setup.connectionSuccess": "Подключение успешно установлено",
  "setup.connectionFailed": "Не удалось установить подключение",
  "setup.saved": "Сохранено",
  "setup.required": "Это поле обязательно",
  "setup.skip": "Пропустить",
  "setup.skipSetup": "Полностью пропустить настройку",
  "setup.skipping": "Пропуск…",
  "setup.findApiKey": "Найти API-ключ",
  "setup.connectAndScan": "Подключить и просканировать",
  "setup.connectError": "Ошибка подключения",
  "setup.connected": "подключено",
  "setup.notSupported": "Не поддерживается",
  "setup.importing": "Импорт…",
  "setup.summaryImportedClients": "Импортировано клиентов загрузки",
  "setup.summaryImportedIndexers": "Импортировано индексаторов",
  "setup.monitorWarmupTitle": "Подготовка импорта состояния отслеживания",
  "setup.monitorWarmupDescription":
    "Scryer в фоновом режиме получает состояние отслеживания, чтобы ускорить заключительный этап импорта.",
  "setup.monitorWarmupQueued": "Ожидание данных о ходе выполнения…",
  "setup.monitorWarmupLoadingIndexers": "Обнаружение индексаторов",
  "setup.monitorWarmupLoadingMovies": "Загрузка фильмов",
  "setup.monitorWarmupLoadingSeries": "Загрузка сериалов",
  "setup.monitorWarmupLoadingEpisodes": "Загрузка эпизодов",
  "setup.monitorWarmupBuildingSnapshot": "Создание снимка состояния",
  "setup.monitorWarmupReady": "Готово",
  "setup.monitorWarmupFailed":
    "Во время фоновой подготовки произошла ошибка. Scryer повторит попытку при запуске импорта.",
  "setup.monitorWarmupCanceled":
    "Фоновая подготовка была отменена. При необходимости Scryer запустит её снова.",
  "setup.importFinalizeFailed":
    "Scryer не удалось завершить подготовку состояния отслеживания для этого импорта.",
  "setup.apiKeyMasked":
    "Sonarr/Radarr скрывает этот API-ключ. Введите его вручную, чтобы продолжить импорт:",
  "setup.stepLibraries": "Библиотеки",
  "setup.stepQuality": "Качество",
  "setup.stepSources": "Источники",
  "setup.continue": "Продолжить",
  "setup.finishImport": "Завершить импорт",
  "setup.connectMultiTitle": "Подключение к Sonarr, Radarr и Prowlarr",
  "setup.connectMultiDescription":
    "Добавьте URL-адрес и API-ключ для каждого экземпляра, из которого Scryer должен импортировать данные. Можно подключить несколько экземпляров каждого сервиса, но требуется как минимум один.",
  "setup.librariesTitle": "Библиотеки и сопоставление",
  "setup.librariesDescription":
    "Создайте отдельную библиотеку для каждого способа организации контента, а затем сопоставьте с ней все корневые каталоги источников.",
  "setup.qualityPersonaTitle": "Качество и профиль",
  "setup.qualityPersonaDescription":
    "Выберите профиль качества и профиль оценки для каждой сопоставленной библиотеки.",
  "setup.sourcesTitle": "Клиенты и индексаторы",
  "setup.sourcesDescription":
    "Выберите, какие клиенты загрузки и индексаторы необходимо импортировать.",
  "setup.importReadyTitle": "Всё готово к импорту",
  "setup.importReadyDescription":
    "Проверьте настройки перед тем, как Scryer выполнит импорт.",
  "setup.addInstance": "Добавить {{product}}",
  "setup.instanceName": "Имя экземпляра",
  "setup.unnamedInstance": "Безымянный экземпляр",
  "setup.removeInstance": "Удалить экземпляр",
  "setup.testing": "Проверка…",
  "setup.couldntConnect": "Не удалось подключиться",
  "setup.enterUrlAndKey": "Введите URL-адрес и API-ключ для проверки",
  "setup.apiKeyHelpHint": "Настройки → Основные",
  "setup.secretDraftOtherUserWarning":
    "У другого пользователя сохранён черновик импорта. Ввод собственных ключей заменит сохранённые учётные данные.",
  "setup.sourceRoots": "Корневые каталоги источников",
  "setup.addSourceRoot": "Добавить корневой каталог",
  "setup.chooseFolder": "Выбрать папку…",
  "setup.unmappedCountOne": "1 несопоставленный каталог",
  "setup.unmappedCountMany": "{{count}} несопоставленных каталогов",
  "setup.allRootsMapped":
    "Все корневые каталоги сопоставлены. Перетащите каталог обратно сюда, чтобы отменить сопоставление.",
  "setup.dragRootIntoLibrary":
    "Перетащите каждый корневой каталог в соответствующую библиотеку",
  "setup.dropRootsHere": "Перетащите каталоги сюда",
  "setup.removeSourceRoot": "Удалить корневой каталог",
  "setup.manualRootPathAria": "Путь к корневому каталогу, указанный вручную",
  "setup.renameLibraryAria": "Переименовать библиотеку {{name}}",
  "setup.previewLoading":
    "Загрузка корневых каталогов из подключённых экземпляров…",
  "setup.previewError": "Не удалось загрузить корневые каталоги.",
  "setup.retry": "Повторить",
  "setup.noCompatibleLibrary": "Подходящая библиотека пока не создана.",
  "setup.createFacetLibrary": "Создать библиотеку {{facet}}",
  "setup.addLibrary": "Добавить библиотеку",
  "setup.newLibraryFor": "Новая библиотека для…",
  "setup.cancel": "Отмена",
  "setup.renameLibrary": "Переименовать",
  "setup.renameInstance": "Переименовать",
  "setup.deleteLibrary": "Удалить библиотеку",
  "setup.remap": "Переназначить",
  "setup.assignToLibrary": "Назначить библиотеке",
  "setup.moveToAnotherLibrary": "Переместить в другую библиотеку",
  "setup.assignSheetTitle": "Назначить библиотеке",
  "setup.moveToUnassigned": "Переместить в неназначенные",
  "setup.noPathSet": "(путь не указан)",
  "setup.remapTitle": "Переназначение пути",
  "setup.remapExplain":
    "Scryer сохраняет путь, сообщаемый {{instance}}, в качестве исходного, чтобы корректно восстанавливать состояние отслеживания. Если на сервере Scryer эти файлы находятся по другому пути, укажите его ниже.",
  "setup.remapAsReported": "Как указано источником",
  "setup.remapScryerHostPath": "Путь на сервере Scryer",
  "setup.remapResetToSource": "Сбросить к исходному пути",
  "setup.remapSave": "Сохранить",
  "setup.mappedPathValidationChecking":
    "Проверка доступа Scryer ко всем сопоставленным путям источников…",
  "setup.invalidMappedPathTitle":
    "Scryer не может получить доступ к этому сопоставленному пути",
  "setup.invalidMappedPathsTitle":
    "Scryer не может получить доступ к {{count}} сопоставленным путям",
  "setup.invalidMappedPathsHelp":
    "Эти каталоги назначены, но их пути недоступны для Scryer. Перед продолжением переназначьте каждый каталог на соответствующую папку на сервере Scryer.",
  "setup.remapInvalidRootAria": "Переназначить {{name}} из {{path}}",
  "setup.library": "Библиотека",
  "setup.qualityProfile": "Профиль качества",
  "setup.persona": "Персона",
  "setup.qualityNoLibraries":
    "Сопоставьте хотя бы один корневой каталог с библиотекой, чтобы настроить качество.",
  "setup.persona.balanced.name": "Сбалансированный",
  "setup.persona.balanced.desc": "Хорошее качество при разумном размере файлов",
  "setup.persona.audiophile.name": "Аудиофил",
  "setup.persona.audiophile.desc":
    "Максимальное качество и более крупные файлы",
  "setup.persona.efficient.name": "Эффективный",
  "setup.persona.efficient.desc":
    "Компактные кодировки и меньший размер файлов",
  "setup.persona.compatible.name": "Совместимый",
  "setup.persona.compatible.desc":
    "Максимальная совместимость и поддержка прямого воспроизведения",
  "setup.downloadClients": "Клиенты загрузки",
  "setup.indexers": "Индексаторы",
  "setup.merged": "ОБЪЕДИНЕНО",
  "setup.from": "ИЗ",
  "setup.passwordRequired": "Требуется пароль.",
  "setup.indexerApiKeyHelpLink": "Найти API-ключ индексатора",
  "setup.provenanceSource": "Источник",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "Загрузка клиентов и индексаторов…",
  "setup.duplicatesMerged": "Дубликаты из разных экземпляров объединены",
  "setup.summaryLibraries": "Библиотеки",
  "setup.summaryLibrariesDetail": "Фильмы, сериалы и аниме",
  "setup.summaryInstancesConnected": "Подключённые экземпляры",
  "setup.summaryInstancesConnectedDetail":
    "{{sonarr}} Sonarr · {{radarr}} Radarr",
  "setup.summaryRootsMapped": "Сопоставленные каталоги источников",
  "setup.summaryRootsMappedDetail": "Направлены в библиотеки Scryer",
  "setup.summaryPathsRemapped": "Переназначенные пути",
  "setup.summaryPathsRemappedDetail":
    "Исходные пути сохранены для корректного переноса состояния отслеживания",
  "setup.summaryClientsMerged": "Объединено между экземплярами",
  "setup.summaryIndexersEnabled": "Поддерживаются и включены",
  "setup.fetchingMonitoredStatus": "Получение состояния отслеживания…",
  "setup.fetchingMonitoredStatusDetail":
    "Scryer в фоновом режиме получает состояние отслеживания для каждого объекта из подключённых экземпляров.",
  "setup.monitoredStatusSynced": "Состояние отслеживания синхронизировано",
  "setup.monitoredStatusSyncedDetail":
    "Состояние отслеживания для всех объектов было получено из подключённых экземпляров.",
  "setup.importGateHint":
    "Импорт нельзя завершить, пока не завершится синхронизация состояния отслеживания.",
  "setup.importGateDoneHint": "Готово — теперь можно завершить импорт.",
  "setup.titlesFetched": "{{fetched}} / {{total}} объектов",
  "setup.importWarmupFailedTitle":
    "Не удалось синхронизировать состояние отслеживания",
  "setup.importWarmupFailedDetail":
    "Scryer не удалось получить состояние отслеживания из подключённых экземпляров. Проверьте соединения и повторите попытку.",
  "setup.importWarmupRetrying": "Перезапуск синхронизации…",
  "setup.importWarmupSessionExpiredTitle": "Подготовка к импорту истекла",
  "setup.importWarmupSessionExpired":
    "Подготовленные данные для импорта больше недоступны. Возможно, Scryer был перезапущен или процесс слишком долго оставался бездействующим. Повторно подключитесь к своим экземплярам, чтобы начать новый импорт.",
  "setup.importReconnect": "Подключиться снова",
  "setup.importUnmappedRootsNotice":
    "Некоторые обнаруженные каталоги источников ещё не привязаны к библиотеке. Вернитесь к шагу «Библиотеки» и сопоставьте их перед завершением импорта.",
  "settings.runSetupWizard": "Запустить мастер настройки",
  "history.title": "История",
  "history.empty": "История событий пуста",
  "history.loadError": "Не удалось загрузить историю.",
  "history.retry": "Повторить",
  "history.event": "Событие",
  "history.titleColumn": "Название",
  "history.date": "Дата",
  "history.actor": "Пользователь",
  "history.allEvents": "Все события",
  "history.grabbed": "Захвачено",
  "history.downloadFailed": "Ошибка загрузки",
  "history.blocklisted": "Заблокировано",
  "history.scanned": "Просканировано",
  "history.imported": "Импортировано",
  "history.importFailed": "Ошибка импорта",
  "history.importSkipped": "Импорт пропущен",
  "history.importRejectedByRule": "Отклонено правилом",
  "history.downloadCompleted": "Загружено",
  "history.fileUpgraded": "Обновлено",
  "history.fileRecycled": "Перемещено в корзину",
  "history.fileDeleted": "Удалено",
  "history.fileRestored": "Восстановлено",
  "history.fileRenamed": "Переименовано",
  "history.rematched": "Повторно сопоставлено",
  "history.downloadIgnored": "Проигнорировано",
  "history.downloadMissing": "Не видна в клиенте",
  "history.actions": "Действия",
  "history.expandDetails": "Показать подробности события",
  "history.collapseDetails": "Скрыть подробности события",
  "history.collectionId": "Идентификатор коллекции",
  "history.episodeCountSingle": "1 эпизод",
  "history.episodeCountMultiple": "{{count}} эпизодов",
  "history.unknownEvent": "Неизвестно",
  "history.noMore": "Больше событий нет",
  "history.pageRange": "{{start}}–{{end}}",
  "history.loadMore": "Загрузить ещё",
  "history.placement": "Размещение",
  "history.placementHardLink": "Жёсткая ссылка",
  "history.placementCopy": "Скопирован",
  "history.placementSymlink": "Символическая ссылка",
  "history.placementRenamed": "Перемещён на место",
  "history.placementAlreadyPresent": "Уже в библиотеке",
  "history.linkFallbackFailed": "Скопирован, так как жёсткая ссылка не удалась",
  "history.linkFallbackNotPossible":
    "Скопирован, так как жёсткая ссылка здесь невозможна",
  "history.linkFallbackUnverifiable":
    "Скопирован, так как жёсткую ссылку не удалось проверить",
  "history.linkFallbackError": "ошибка {{code}}",
  "settings.autoBackupsTitle": "Автоматические резервные копии",
  "settings.autoBackupsDisabledMissingKeyToastTitle":
    "Автоматическое резервное копирование отключено",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "Теперь для автоматического резервного копирования требуется сохранённый ключ. Откройте раздел «Резервные копии», задайте ключ и снова включите эту функцию.",
  "settings.autoBackupsDisabledMissingKeyToastAction":
    "Открыть резервные копии",
  "settings.autoBackupsTime": "Время ежедневного резервного копирования",
  "settings.autoBackupsHour": "Часы",
  "settings.autoBackupsMinute": "Минуты",
  "settings.autoBackupsNextRun":
    "Следующее автоматическое резервное копирование",
  "settings.autoBackupsKeyLabel": "Ключ автоматического резервного копирования",
  "settings.autoBackupsKeyHelpLabel":
    "О ключе автоматического резервного копирования",
  "settings.autoBackupsSetKey":
    "Установить ключ автоматического резервного копирования",
  "settings.autoBackupsKeyAlreadySetHint":
    "(ключ резервного копирования уже задан)",
  "settings.autoBackupsKeyHelp":
    "Оставьте поле пустым, чтобы сохранить текущий ключ. Введите новое значение длиной не менее {{count}} непробельных символов, чтобы заменить существующий ключ.",
  "settings.autoBackupsKeyRequired":
    "Для автоматического резервного копирования требуется сохранённый ключ длиной не менее {{count}} непробельных символов.",
  "settings.autoBackupsKeyTooShort":
    "Ключ автоматического резервного копирования должен содержать не менее {{count}} непробельных символов.",
  "settings.autoBackupsShowKey":
    "Показать ключ автоматического резервного копирования",
  "settings.autoBackupsHideKey":
    "Скрыть ключ автоматического резервного копирования",
  "settings.autoBackupsSaved":
    "Настройки автоматического резервного копирования сохранены.",
  "settings.backupLocationTitle": "Расположение резервных копий",
  "settings.backupLocationCustomPath": "Пользовательский путь",
  "settings.backupLocationBrowse": "Обзор",
  "settings.backupLocationEffectivePath": "Активный путь",
  "settings.backupLocationReset": "Использовать значение по умолчанию",
  "settings.backupLocationPickerTitle": "Выберите папку для резервных копий",
  "settings.backupLocationSaved": "Расположение резервных копий сохранено.",
  "settings.backupsEmpty": "Резервные копии ещё не созданы.",
  "settings.backupsCreate": "Создать резервную копию",
  "settings.backupsCreateTitle": "Создать архив резервной копии",
  "settings.backupsCreateDescription":
    "Защитите эту резервную копию паролем. Этот же пароль потребуется при восстановлении.",
  "settings.backupsConfirmPassword": "Подтвердите пароль",
  "settings.backupsPasswordMismatch": "Пароли не совпадают",
  "settings.backupsQueued":
    "Создание резервной копии запущено в фоновом режиме.",
  "settings.backupsCreating": "Создание",
  "settings.backupsReady": "Готово",
  "settings.backupsInvalid": "Недействительно",
  "settings.backupsFailed": "Ошибка",
  "settings.backupsEncrypted": "Зашифровано",
  "settings.backupsPlaintext": "Без шифрования",
  "settings.backupsManual": "Вручную",
  "settings.backupsAutomatic": "Автоматически",
  "settings.backupsDownload": "Скачать",
  "settings.backupsDelete": "Удалить",
  "settings.backupsDeleteConfirm":
    "Удалить эту резервную копию с сервера? Загруженные копии затронуты не будут.",
  "settings.unsavedBackupChangesTitle":
    "Несохранённые настройки резервного копирования",
  "settings.unsavedBackupChangesConfirm":
    "У вас есть несохранённые изменения в настройках резервного копирования. Выйти без сохранения?",
  "settings.recycleBin": "Корзина",
  "settings.recycleBinEnabled": "Включить корзину",
  "settings.recycleBinEnabledHelp":
    "Удалённые и заменённые медиафайлы сначала перемещаются в корзину, а затем окончательно удаляются.",
  "settings.recycleBinEnabledReadonly":
    "Состояние корзины может изменяться только пользователями с правами управления конфигурацией.",
  "settings.recycleBinSection": "Управление удалёнными медиафайлами",
  "settings.recycleBinLibraryFilter": "Библиотеки",
  "settings.recycleBinEmpty": "Корзина пуста.",
  "settings.recycleBinNoManageableLibraries":
    "Нет доступных библиотек для управления содержимым корзины.",
  "settings.recycleBinRestore": "Восстановить",
  "settings.recycleBinDelete": "Удалить",
  "settings.recycleBinEmptyAll": "Очистить корзину",
  "settings.recycleBinEmptyConfirm":
    "Безвозвратно удалить {{count}} элементов из текущего представления корзины? Это действие нельзя отменить.",
  "settings.recycleBinReason": "Причина",
  "settings.recycleBinSize": "Размер",
  "settings.recycleBinRecycled": "Перемещено в корзину",
  "settings.recycleBinFilterPlaceholder": "Фильтр по имени файла или названию",
  "settings.recycleBinFilterAria":
    "Фильтровать файлы в корзине по имени файла или названию",
  "settings.recycleBinSelectedCount": "Выбрано: {{count}}",
  "settings.recycleBinRestoreSelected": "Восстановить выбранные",
  "settings.recycleBinDeleteSelected": "Удалить выбранные",
  "settings.recycleBinClearSelection": "Снять выделение",
  "settings.recycleBinNoFilterMatches":
    "Файлы в корзине, соответствующие этому фильтру, не найдены.",
  "settings.recycleBinSelectAllFiltered":
    "Выбрать все отфильтрованные файлы в корзине",
  "settings.recycleBinSelectTitle": "Выбрать {{title}}",
  "settings.recycleBinSelectFile": "Выбрать {{name}}",
  "settings.recycleBinUnassociatedFiles": "Несвязанные файлы",
  "settings.recycleBinFileCountOne": "{{count}} файл",
  "settings.recycleBinFileCountOther": "{{count}} файлов",
  "settings.recycleBinBatchLimit":
    "Можно выбрать не более {{count}} файлов из корзины одновременно.",
  "settings.recycleBinRestoreQueuedOne":
    "Восстановление {{count}} файла из корзины поставлено в очередь.",
  "settings.recycleBinRestoreQueuedOther":
    "Восстановление {{count}} файлов из корзины поставлено в очередь.",
  "settings.recycleBinDeleteQueuedOne":
    "Удаление {{count}} файла из корзины поставлено в очередь.",
  "settings.recycleBinDeleteQueuedOther":
    "Удаление {{count}} файлов из корзины поставлено в очередь.",
  "settings.recycleBinRestoreSelectedTitle": "Восстановить файлы из корзины",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} место назначения уже занято. Выберите, сохранить ли оба файла или переместить текущий файл в корзину перед восстановлением.",
  "settings.recycleBinRestoreOccupiedOther":
    "{{count}} мест назначения уже заняты. Выберите, сохранить ли оба файла или переместить текущие файлы в корзину перед восстановлением.",
  "settings.recycleBinRestoreDescriptionOne":
    "Восстановить {{count}} выбранный файл в исходное расположение.",
  "settings.recycleBinRestoreDescriptionOther":
    "Восстановить {{count}} выбранных файлов в исходные расположения.",
  "settings.recycleBinRestoreBadFileOne":
    "1 элемент — файл, помеченный плохим для своего тайтла.",
  "settings.recycleBinRestoreBadFileOther":
    "Элементов, помеченных плохими для своих тайтлов: {{count}}.",
  "settings.recycleBinRestoreClearBadFiles":
    "Всё равно восстановить и снять пометку. Нужно право управлять этими тайтлами.",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "Безвозвратно удалить {{count}} выбранный файл из корзины? Это действие нельзя отменить.",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "Безвозвратно удалить {{count}} выбранных файлов из корзины? Это действие нельзя отменить.",
  "settings.recycleBinKeepBothAndRestore": "Сохранить оба и восстановить",
  "settings.recycleBinReplaceExistingAndRestore":
    "Заменить существующий и восстановить",
  "settings.recycleBinKeepBoth": "Сохранить оба",
  "settings.recycleBinKeepBothDescription":
    "Конфликтующие файлы будут восстановлены с суффиксом -restored.",
  "settings.recycleBinReplaceExisting": "Заменить существующий",
  "settings.recycleBinReplaceExistingDescription":
    "Переместить текущий файл в корзину, а затем восстановить выбранный файл на его место.",
  "status.recycleBinSettingsSaved": "Настройки корзины сохранены.",
  "settings.recycleBinPathExistingItems":
    "При смене папки элементы, уже находящиеся в корзине, перемещаются в новую папку. Элемент, который не удалось переместить, остаётся в прежней папке и будет показан здесь после сохранения.",
  "settings.recycleBinRelocatedOne":
    "Элементов корзины перемещено в новую папку: {{count}}.",
  "settings.recycleBinRelocatedOther":
    "Элементов корзины перемещено в новую папку: {{count}}.",
  "settings.recycleBinRelocationFailedOne":
    "Не удалось переместить элементы корзины ({{count}}):",
  "settings.recycleBinRelocationFailedOther":
    "Не удалось переместить элементы корзины ({{count}}):",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "Настройки корзины сохранены, но некоторые элементы не удалось переместить.",
  "form.apiKeyStoredPlaceholder": "Ключ API сохранён",
  "appUpgrade.title": "Обновление приложения",
  "appUpgrade.subtitle": "Версия и управление обновлениями",
  "appUpgrade.upgradeNow": "Обновить сейчас",
  "appUpgrade.confirmTitle": "Обновить приложение?",
  "appUpgrade.confirmDescription": "Обновить до {{version}}?",
  "appUpgrade.confirmAction": "Начать обновление",
  "appUpgrade.restartNotice": "Scryer будет перезапущен во время обновления.",
  "appUpgrade.uacNotice": "Windows покажет локальный запрос повышения прав.",
  "appUpgrade.startFailed": "Не удалось начать обновление.",
  "appUpgrade.targetChanged":
    "Доступное обновление изменилось. Проверьте его и повторите попытку.",
  "appUpgrade.loading": "Загрузка статуса обновления…",
  "appUpgrade.currentVersion": "Текущая версия",
  "appUpgrade.availableVersion": "Доступная версия",
  "appUpgrade.noUpdate": "Нет доступных обновлений",
  "appUpgrade.installationKind": "Тип установки",
  "appUpgrade.managementOwner": "Управление обновлением",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "Оператор",
  "appUpgrade.eligibility": "Возможность обновления",
  "appUpgrade.eligibility.eligible":
    "Эту установку можно обновить в приложении.",
  "appUpgrade.eligibility.managed_by_docker":
    "Эта установка управляется Docker.",
  "appUpgrade.eligibility.managed_by_homebrew":
    "Эта установка управляется Homebrew.",
  "appUpgrade.eligibility.managed_by_winget":
    "Эта установка управляется winget.",
  "appUpgrade.eligibility.windows_supervised":
    "Эта установка Windows управляется извне.",
  "appUpgrade.eligibility.disabled_by_operator":
    "Обновления в приложении отключены оператором.",
  "appUpgrade.eligibility.unsupported_layout":
    "Этот тип установки не поддерживается.",
  "appUpgrade.eligibility.install_dir_not_writable":
    "Каталог установки недоступен для записи.",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS запускает Scryer из временной копии. Переместите Scryer в папку «Программы» и откройте его оттуда.",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer запущен с тома, доступного только для чтения. Перетащите Scryer в папку «Программы» и откройте его оттуда.",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "Это приложение запущено не приложением Scryer, поэтому его нельзя перезапустить после обновления.",
  "appUpgrade.eligibility.unknown":
    "Сведения о возможности обновления недоступны.",
  "appUpgrade.rebootRequired":
    "Перезапустите Windows, чтобы завершить обновление.",
  "appUpgrade.activeRun": "Идёт обновление",
  "appUpgrade.latestRun": "Последнее обновление",
  "appUpgrade.runStatusLabel": "Статус: {{status}}",
  "appUpgrade.runStatus.queued": "В очереди",
  "appUpgrade.runStatus.discovering": "Подготовка",
  "appUpgrade.runStatus.running": "Выполняется",
  "appUpgrade.runStatus.completed": "Завершено",
  "appUpgrade.runStatus.warning": "Завершено с предупреждениями",
  "appUpgrade.runStatus.failed": "Не удалось",
  "appUpgrade.phase.checking": "Проверка",
  "appUpgrade.phase.downloading": "Загрузка",
  "appUpgrade.phase.verifying": "Проверка",
  "appUpgrade.phase.staging": "Подготовка",
  "appUpgrade.phase.applying": "Применение",
  "appUpgrade.phase.awaiting_elevation": "Ожидание повышения прав",
  "appUpgrade.phase.restarting": "Перезапуск",
  "appUpgrade.phase.reboot_required": "Требуется перезапуск",
  "appUpgrade.phase.unknown": "Выполняется",
  "appUpgrade.downloadProgress": "Загружено {{downloaded}} из {{total}}",
  "appUpgrade.downloadedBytes": "Загружено {{downloaded}}",
  "appUpgrade.operatorGuidance": "Обновление управляется оператором",
  "appUpgrade.guidance.winget":
    "Выполните эту команду в терминале с повышенными правами.",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker":
    "Загрузите новый образ и пересоздайте контейнер с вашей конфигурацией развёртывания.",
  "appUpgrade.guidance.homebrew": "Выполните эту команду в терминале.",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled":
    "Обновления в приложении отключены переменной окружения.",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other":
    "Используйте способ обновления, предоставленный оператором этой установки.",
  "appUpgrade.installationKind.portable": "Портативная",
  "appUpgrade.installationKind.directMsi": "Прямой MSI",
  "appUpgrade.installationKind.macosAppBundle": "Приложение macOS",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows под управлением",
  "appUpgrade.installationKind.disabled": "Отключено",
  "appUpgrade.installationKind.unsupported": "Не поддерживается",
  "appUpgrade.success": "Обновлено до {{version}}",
  "appUpgrade.failed": "Не удалось обновить приложение.",
  "settings.lifecycleRules": "Правила жизненного цикла",
  "nav.rules": "Правила",
  "settings.rulesScoring": "Правила оценки",
  "settings.lifecycleNavRules": "Правила",
  "settings.lifecycleNavTry": "Проверить правило",
  "settings.lifecycleNavHistory": "История",
  "settings.lifecycleRuleAction": "Действия",
  "settings.lifecycleRuleGraceDays": "Дни отсрочки",
  "settings.lifecycleRuleGraceDaysHelp":
    "Дни после первого совпадения правила до момента, когда выполнилось бы действие (действия пока не выполняются).",
  "settings.lifecycleRuleScheduleHelp":
    "Каждое правило выполняется по собственному расписанию. При запуске правило проверяется, а затем выполняются действия над кандидатами, у которых закончился период отсрочки. Изменение расписания не меняет состояние правила. Для ежедневного, еженедельного и cron-расписания используется местное время сервера.",
  "settings.lifecycleRuleScheduleManualHelp":
    "Это правило никогда не запускается само. Запустите его в разделе «Запуски и история».",
  "settings.lifecycleRuleLibraries": "Область библиотек",
  "settings.lifecycleRuleLibrariesHelp":
    "Не отмечайте ни одной библиотеки, чтобы правило действовало на всю коллекцию.",
  "settings.lifecycleRuleLibrariesAll": "Все библиотеки",
  "settings.lifecycleRuleCreate": "Создать правило жизненного цикла",
  "settings.lifecycleRuleUpdate": "Обновить правило жизненного цикла",
  "settings.lifecycleRuleCopy": "Скопировать как новое правило",
  "settings.lifecycleRuleCreateNew": "Создать новое правило жизненного цикла",
  "settings.lifecycleRuleValidationRequired":
    "Имя, исходный код правила и действие обязательны.",
  "settings.lifecycleRuleConfirmDiscardTitle":
    "Отменить несохранённые изменения?",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "В редакторе правил жизненного цикла есть несохранённые изменения, которые будут потеряны.",
  "settings.lifecycleRuleDeleting":
    "Удалить правило жизненного цикла {{name}}?",
  "settings.noLifecycleRulesFound": "Правил жизненного цикла пока нет.",
  "settings.lifecycleActionDoNothing": "Ничего не делать",
  "settings.lifecycleActionUnmonitorScopeKeepFiles":
    "Снять отслеживание области, сохранить файлы",
  "settings.lifecycleActionDeleteTitleAndFiles": "Удалить тайтл и его файлы",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "Снять отслеживание тайтла, удалить все файлы",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "Снять отслеживание сериала, удалить существующие файлы",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "Снять отслеживание области, удалить её файлы",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "Снять отслеживание сезона, удалить его файлы, затем удалить сериал, если он пуст",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "Снять отслеживание сезона, затем снять отслеживание сериала, если он пуст",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "Изменить профиль качества и выполнить поиск, если он изменился",
  "settings.lifecyclePreviewTitle": "Предпросмотр",
  "settings.lifecyclePreviewSubtitle":
    "Запустите правило на реальных тайтлах. Предпросмотр только читает: он сообщает, что совпало бы, и ничего не меняет.",
  "settings.lifecyclePreviewLibrary": "Библиотека",
  "settings.lifecyclePreviewLibraryPlaceholder": "Выберите библиотеку",
  "settings.lifecyclePreviewLimit": "Тайтлы",
  "settings.lifecyclePreviewLimitHelp": "До {{max}} тайтлов за прогон.",
  "settings.lifecyclePreviewRun": "Запустить предпросмотр",
  "settings.lifecyclePreviewRunning": "Выполняется предпросмотр...",
  "settings.lifecyclePreviewNoTitles": "Ни один тайтл не был оценён.",
  "settings.lifecyclePreviewColOutcome": "Результат",
  "settings.lifecyclePreviewColReasons": "Коды причин",
  "settings.lifecyclePreviewOutcomeMatch": "СОВПАЛО",
  "settings.lifecyclePreviewOutcomeNoMatch": "НЕ СОВПАЛО",
  "settings.lifecyclePreviewOutcomeUnknown": "НЕИЗВЕСТНО",
  "settings.lifecyclePreviewOutcomeError": "ОШИБКА",
  "settings.lifecyclePreviewMeta": "Оценено {{time}} · правило {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "Правило",
  "settings.lifecyclePreviewRuleSelectPlaceholder":
    "Выберите сохранённое правило",
  "settings.lifecycleRuleUpdated": "Правило жизненного цикла обновлено.",
  "settings.lifecycleRuleCreated":
    "Правило жизненного цикла создано и сохранено отключённым.",
  "settings.lifecycleRuleDeleted": "Правило жизненного цикла {{name}} удалено.",
  "settings.lifecycleArmDestructiveLoading":
    "Подсчёт кандидатов, которые уже удерживает это правило…",
  "settings.lifecycleArmDestructiveCount":
    "Действие может затронуть {{count}} кандидатов.",
  "settings.lifecycleArmDestructiveNoCandidates":
    "Сейчас у этого правила нет кандидатов, которых могло бы затронуть действие.",
  "settings.lifecycleArmDestructiveCountChanged":
    "Пока вы читали, число изменилось: теперь правило удерживает {{count}}. Проверьте число и подтвердите ещё раз.",
  "settings.lifecycleArmDestructiveAcknowledge":
    "Я понимаю, что это правило может удалить файлы {{count}} тайтлов.",
  "settings.lifecycleCandidatesFilterRule": "Правило",
  "settings.lifecycleCandidatesFilterState": "Состояние",
  "settings.lifecycleCandidatesFilterLibrary": "Библиотека",
  "settings.lifecycleCandidatesAllRules": "Все правила",
  "settings.lifecycleCandidatesAllStates": "Все состояния",
  "settings.lifecycleCandidatesAllLibraries": "Все библиотеки",
  "settings.lifecycleCandidatesColRule": "Правило",
  "settings.lifecycleCandidatesColState": "Состояние",
  "settings.lifecycleCandidatesColFirstMatched": "Первое совпадение",
  "settings.lifecycleCandidatesColDue": "Срок",
  "settings.lifecycleCandidatesHeldSince": "Удерживается с {{time}}",
  "settings.lifecycleCandidatesEmpty":
    "Ни один кандидат не подходит под эти фильтры.",
  "settings.lifecycleCandidateExclude": "Исключить этот тайтл",
  "settings.lifecycleCandidateStateObserving": "Наблюдение",
  "settings.lifecycleCandidateStatePendingAction": "Ожидает действия",
  "settings.lifecycleCandidateStateDue": "Срок наступил",
  "settings.lifecycleCandidateStateExecuting": "Выполняется",
  "settings.lifecycleCandidateStateSucceeded": "Успешно",
  "settings.lifecycleCandidateStateFailed": "Не удалось",
  "settings.lifecycleCandidateStateCanceled": "Отменено",
  "settings.lifecycleCandidateStateExcluded": "Исключено",
  "settings.lifecycleCandidateStateBlocked": "Заблокировано",
  "settings.lifecycleCountdownDueNow": "Срок наступил",
  "settings.lifecycleCountdownInMinutes": "через {{count}} мин",
  "settings.lifecycleCountdownInHours": "через {{count}} ч",
  "settings.lifecycleCountdownInDays": "через {{count}} дн.",
  "settings.lifecycleCountdownOverdueMinutes": "просрочено на {{count}} мин",
  "settings.lifecycleCountdownOverdueHours": "просрочено на {{count}} ч",
  "settings.lifecycleCountdownOverdueDays": "просрочено на {{count}} дн.",
  "settings.lifecycleRunScope": "Охват",
  "settings.lifecycleRunScopeAll": "Все правила",
  "settings.lifecycleRunEvaluationNow": "Оценить сейчас",
  "settings.lifecycleRunEvaluationRunning": "Идёт оценка…",
  "settings.lifecycleRunActionsNow": "Выполнить действия сейчас",
  "settings.lifecycleRunActionsRunning": "Выполняются действия…",
  "settings.lifecycleRunActionsNeedsRule":
    "Выберите выше одно правило, чтобы выполнить его действия сейчас.",
  "settings.lifecycleRunActionsHeldHelp":
    "Немедленный запуск сначала оценивает правило, как и каждый плановый запуск, и поэтому снова рассматривает отложенные тайтлы. Тайтл, добавленный оценкой, срок которого уже наступил, например у правила без льготного периода, обрабатывается в том же запуске, включая удаление.",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "Выберите правило для выполнения действий. Правила действуют только за себя, поэтому для запуска сейчас нужно одно правило.",
  "settings.lifecycleRunStarted": "Запуск начат.",
  "settings.lifecycleRunNotStarted": "Ничего не запущено: {{message}}",
  "settings.lifecycleEvaluationRunsTitle": "Запуски оценки",
  "settings.lifecycleEvaluationRunsEmpty": "Запусков оценки пока не записано.",
  "settings.lifecycleActionRunsTitle": "Запуски действий",
  "settings.lifecycleActionRunsEmpty": "Запусков действий пока не записано.",
  "settings.lifecycleRunColStarted": "Начат",
  "settings.lifecycleRunColStatus": "Статус",
  "settings.lifecycleRunColCounts": "Счётчики",
  "settings.lifecycleRunColDuration": "Длительность",
  "settings.lifecycleRunCounts":
    "оценено {{evaluated}} · совпало {{matched}} · без совпадения {{noMatch}} · неизвестно {{unknown}} · ошибок {{errors}}",
  "settings.lifecycleRunDuration": "{{seconds}} с",
  "settings.lifecycleRunRevision": "рев. {{revision}}",
  "settings.lifecycleRunStatusRunning": "Выполняется",
  "settings.lifecycleRunStatusSucceeded": "Успешно",
  "settings.lifecycleRunStatusFailed": "Не удалось",
  "settings.lifecycleRunStatusHeld": "Удержано",
  "settings.lifecycleRunStatusAlreadySatisfied": "Уже выполнено",
  "settings.lifecycleRunStatusSkipped": "Пропущено",
  "settings.lifecycleActionRunColAttempt": "Попытка",
  "settings.lifecycleExclusionsTitle": "Исключения",
  "settings.lifecycleExclusionsSubtitle":
    "Тайтлы, которых правило жизненного цикла не должно касаться. Глобальное исключение действует для всех правил.",
  "settings.lifecycleExclusionsEmpty": "Исключений нет.",
  "settings.lifecycleExclusionColScope": "Охват",
  "settings.lifecycleExclusionColReason": "Причина",
  "settings.lifecycleExclusionColCreated": "Добавлено",
  "settings.lifecycleExclusionScopeGlobal": "Все правила",
  "settings.lifecycleExclusionRemove": "Удалить исключение",
  "settings.lifecycleExclusionRemoved": "Исключение для {{title}} удалено.",
  "settings.lifecycleExclusionRemoving": "Удалить исключение для {{title}}?",
  "settings.lifecycleExcludeTitle": "Исключить из правил жизненного цикла",
  "settings.lifecycleExcludeBody":
    "{{title}} будет исключён начиная со следующей оценки, а его кандидат перейдёт в состояние «Исключено».",
  "settings.lifecycleExcludeScope": "Охват",
  "settings.lifecycleExcludeScopeGlobal": "Все правила",
  "settings.lifecycleExcludeReason": "Причина",
  "settings.lifecycleExcludeReasonPlaceholder":
    "Почему этот тайтл исключается (необязательно)",
  "settings.lifecycleExcludeConfirm": "Исключить",
  "settings.lifecycleExcluded":
    "{{title}} исключён из правил жизненного цикла.",
  "settings.refLifecycleTitle": "Справочник входных данных жизненного цикла",
  "settings.refLifecycleIntro":
    "Каждое правило жизненного цикла получает один объект input на субъект: input.subject определяет, что оценивается, input.library — где он находится, input.facts содержит снимок фактов, а сам input несёт конверт оценки. Факт — это обычное значение, а ключ просто отсутствует, когда сообщать нечего, поэтому пишите input.facts.monitored, а не проверку статуса. Если правило читает факт, который Scryer не смог наблюдать для этого субъекта, Scryer сам удержит субъект — писать такую защиту вручную не нужно.",
  "settings.refLifecycleOutputTitle": "Результат правила",
  "settings.refLifecycleOutputIntro":
    "Правило указывает, что делать, определяя действия и необязательные unknown и reasons. Объект подходит, когда для него выполняется хотя бы одно действие. Решение, не соответствующее в точности этой форме, отклоняется, а не приводится к типу.",
  "settings.refLifecycleOutputUnknown":
    "unknown — логическое значение. Устанавливайте его, когда само правило не может принять решение; unknown всегда имеет приоритет над совпадением. Факты, которые Scryer не смог наблюдать, уже обрабатываются автоматически.",
  "settings.refLifecycleOutputReasons":
    "reasons — список или набор не более чем из 32 коротких машинных кодов длиной до 120 символов каждый, объясняющих решение. Они сохраняются у кандидата и показываются в предпросмотре.",
  "settings.refLifecycleOutputNoPackage":
    "Не пишите строки package или import. Scryer добавляет их при сохранении правила и удаляет обратно для редактора.",
  "settings.refLifecycleSectionInput": "— Конверт оценки",
  "settings.refLifecycleInputSchemaVersion":
    "Версия документа входных данных жизненного цикла, под которую написано правило",
  "settings.refLifecycleInputEvaluationTime":
    "Момент времени в формате RFC3339, фиксируемый один раз за прогон, чтобы все субъекты сравнивались с одними и теми же часами. Используйте его для вычислений с датами: time.now_ns() существует, но тогда один и тот же субъект при повторе решался бы иначе.",
  "settings.refLifecycleSectionSubject":
    "— Оцениваемый тайтл, сезон или эпизод",
  "settings.refLifecycleSubjectKind": "Уровень оценки: тайтл, сезон или эпизод",
  "settings.refLifecycleSubjectTitleId":
    "Идентификатор Scryer для тайтла, к которому относится субъект",
  "settings.refLifecycleSubjectSeasonNumber":
    "Номер сезона; присутствует только для субъектов-сезонов",
  "settings.refLifecycleSubjectEpisodeId":
    "Идентификатор эпизода; присутствует только для субъектов-эпизодов",
  "settings.refLifecycleSubjectFacet":
    "Медиа-фасет тайтла (фильм, сериал, аниме)",
  "settings.refLifecycleSubjectName": "Отображаемое название тайтла",
  "settings.refLifecycleSubjectYear": "Год выпуска тайтла, если он известен",
  "settings.refLifecycleSectionLibrary":
    "— Библиотека, в которой находится субъект",
  "settings.refLifecycleLibraryId":
    "Идентификатор библиотеки, содержащей субъект",
  "settings.refLifecycleLibraryName": "Отображаемое имя этой библиотеки",
  "settings.refLifecycleSectionQualityProfile":
    "— Профиль качества, для которого выполняется эта оценка",
  "settings.refLifecycleQualityProfileId": "ID профиля качества, если известен",
  "settings.refLifecycleQualityProfileName":
    "Название профиля качества, если известно",
  "settings.refLifecycleQualityProfileMain":
    "Является ли он основным профилем качества тайтла",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" решает действия для всего тайтла по всем файлам; "quality_profile" решает действия с файлами, поиском, профилем качества и субтитрами только для файлов этого профиля',
  "settings.refLifecycleSectionSeason": "Сезон (только действия для сезона)",
  "settings.refLifecycleSeasonId": "ID рассматриваемого сезона.",
  "settings.refLifecycleSeasonFacts":
    "Собственные факты сезона, которые читают действия для сезона, например delete_season_files.",
  "settings.refLifecycleSeasonObservations":
    "Конверты наблюдений для фактов сезона.",
  "settings.refLifecycleSectionEpisode": "Эпизод (только действия для эпизода)",
  "settings.refLifecycleEpisodeId": "ID рассматриваемого эпизода.",
  "settings.refLifecycleEpisodeNumber":
    "Номер эпизода в сезоне, если известен.",
  "settings.refLifecycleEpisodeFacts":
    "Собственные факты эпизода, которые читают действия для эпизода, например delete_episode_files.",
  "settings.refLifecycleEpisodeObservations":
    "Конверты наблюдений для фактов эпизода.",
  "settings.refLifecycleFactsStorageRoots":
    "По одной записи на каждую настроенную корневую папку, где лежат файлы субъекта, со свободным местом этой папки. Неизвестно, если хотя бы одну из этих папок не удалось прочитать.",
  "settings.refLifecycleSectionStorageRoots": "Корневая папка хранилища",
  "settings.refLifecycleStorageRootId": "ID настроенной корневой папки.",
  "settings.refLifecycleStorageRootPath": "Путь настроенной корневой папки.",
  "settings.refLifecycleStorageRootAvailableBytes":
    "Свободные байты на томе корневой папки.",
  "settings.refLifecycleStorageRootTotalBytes":
    "Всего байтов на томе корневой папки.",
  "settings.refLifecycleStorageRootAvailablePercent":
    "Свободное место на томе корневой папки в процентах от общего объёма.",
  "settings.refLifecycleFactsStorageRootsValue":
    "Корневые папки, где лежат файлы субъекта, если известны.",
  "settings.refLifecycleSectionFacts":
    "— Снимок фактов; каждый факт — обычное значение, а ключ отсутствует, если факт отсутствует или его не удалось наблюдать",
  "settings.refLifecycleFactsMonitored": "Отслеживается ли субъект",
  "settings.refLifecycleFactsTags":
    "Пользовательские теги субъекта в нижнем регистре из реестра тегов, который администратор ведёт в настройках; служебные записи с префиксом scryer: исключены",
  "settings.refLifecycleFactsQualityProfileId":
    "Профиль качества, назначенный субъекту",
  "settings.refLifecycleFactsAddedAt":
    "Когда субъект был добавлен в библиотеку",
  "settings.refLifecycleFactsAddedByUserId":
    "Какой пользователь добавил субъект; отсутствует, если его создало сканирование или обнаружение",
  "settings.refLifecycleFactsAddedByUsername":
    "Имя пользователя, добавившего субъект",
  "settings.refLifecycleFactsRequested":
    "Был ли субъект создан по медиа-запросу",
  "settings.refLifecycleFactsRequestedByUserIds":
    "Пользователи, запросившие субъект: автор запроса и все дополнительные запросившие",
  "settings.refLifecycleFactsRequestedByUsernames":
    "Имена этих запросивших пользователей",
  "settings.refLifecycleFactsRequestedAt": "Когда тайтл был впервые запрошен",
  "settings.refLifecycleFactsFirstImportedAt":
    "Когда для субъекта был впервые импортирован файл",
  "settings.refLifecycleFactsLastUpgradedAt":
    "Когда субъект в последний раз получал улучшение. Пока не собирается, поэтому всегда неизвестно.",
  "settings.refLifecycleFactsHasFile":
    "Есть ли у субъекта хотя бы один файл на диске",
  "settings.refLifecycleFactsFileCount":
    "Сколько файлов субъекта находится на диске",
  "settings.refLifecycleFactsTotalFileSizeBytes":
    "Суммарный размер файлов субъекта на диске",
  "settings.refLifecycleFactsFiles":
    "Файлы субъекта с подробностями по каждому файлу",
  "settings.refLifecycleFactsEpisodeCount":
    "Сколько эпизодов охватывает субъект",
  "settings.refLifecycleFactsEpisodeFileCount":
    "Сколько из этих эпизодов имеют файл",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "Сколько из этих эпизодов отслеживается",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "Сколько из этих эпизодов не отслеживается, потому что их пропускает политика филлеров или рекапов",
  "settings.refLifecycleFactsActiveDownloads":
    "Есть ли у субъекта активная загрузка. Пока не собирается, поэтому всегда неизвестно.",
  "settings.refLifecycleFactsWatchedByUserIds":
    "Пользователи, которые смотрели субъект. Для сезона или всего сериала — только пользователи, посмотревшие каждую вышедшую в нём серию, включая серии с отсутствующими файлами. Будущие серии исключаются; неустановленные даты выхода или неполные сигналы дают unknown. Сезон или сериал без вышедших серий никогда не считается завершённым.",
  "settings.refLifecycleFactsSeasonProgress":
    "По одной записи на каждый сезон в области с тем, насколько далеко продвинулись зрители; спецвыпуски не учитываются",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "Сезон самой дальней серии, которую посмотрел или смотрит сейчас один из запросивших тайтл",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "Номер самой дальней серии, которую посмотрел или смотрит сейчас один из запросивших тайтл, в пределах её сезона",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "Доля вышедших серий этого самого дальнего сезона, которые посмотрел запросивший, от 0 до 100; неизвестна, если у сезона есть серия, выход которой нельзя установить",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "Сезон серии, которую запросивший смотрел или смотрит последней",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "Номер серии, которую запросивший смотрел или смотрит последней, в пределах её сезона",
  "settings.refLifecycleFactsWatchProgressByUser":
    "По одной записи на каждого привязанного пользователя, смотревшего серию в области, с тем, насколько далеко он продвинулся",
  "settings.refLifecycleSectionSeasonProgress":
    "— По одной записи на сезон в input.facts.season_progress",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— По одной записи на сезон в input.observations.season_progress.value",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— По одной записи на зрителя в input.facts.watch_progress_by_user",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— По одной записи на зрителя в input.observations.watch_progress_by_user.value",
  "settings.refLifecycleSeasonProgressSeasonNumber": "Номер сезона",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "Вышедшие серии сезона; null, если у одной из его серий нельзя установить выход",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "Наибольшее число вышедших серий сезона, которые посмотрел один запросивший; null, если тайтл никто не запрашивал или число вышедших серий равно null",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "Самая дальняя серия сезона, которую посмотрел или смотрит сейчас один запросивший, независимо от даты выхода; null, если таких нет",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "Вышедшие серии сезона, которые посмотрел любой привязанный пользователь; null, если число вышедших серий равно null",
  "settings.refLifecycleWatchProgressUserId": "ID пользователя Scryer.",
  "settings.refLifecycleWatchProgressUsername": "Имя пользователя Scryer",
  "settings.refLifecycleWatchProgressIsRequester":
    "Запрашивал ли пользователь тайтл",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "Серии в области, которые посмотрел пользователь, вышедшие или нет",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "Сезон самой дальней серии, которую посмотрел или смотрит сейчас пользователь",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "Номер самой дальней серии, которую посмотрел или смотрит сейчас пользователь, в пределах её сезона",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "Сезон последнего просмотра пользователя, включая серию, которую он смотрит сейчас; null, если у одного из его просмотров нет времени",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "Номер серии последнего просмотра пользователя, включая серию, которую он смотрит сейчас; null, если у одного из его просмотров нет времени",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "Когда пользователь в последний раз смотрел серию в области или был замечен за её просмотром; null, если у одного из его просмотров нет времени",
  "settings.refLifecycleFactsLastWatchedAt":
    "Когда субъект в последний раз кто-либо смотрел",
  "settings.refLifecycleFactsWatchedByUsernames":
    "Имена пользователей, которые смотрели субъект",
  "settings.refLifecycleFactsWatchedByUsers":
    "Каждый пользователь, который смотрел субъект, с его последним просмотром и числом просмотров",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "Смотрел ли субъект хотя бы один из запросивших его пользователей",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "Смотрели ли субъект все запросившие его пользователи",
  "settings.refLifecycleFactsRequestLeaseState":
    "Сводное состояние сроков хранения по запросам: none, dormant, active или expired",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "Когда истекает последний действующий срок хранения субъекта",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "Сколько сроков хранения по запросам всё ещё удерживают субъект",
  "settings.refLifecycleObsStatus":
    "known, absent или unknown. absent означает, что источник ответил и значения нет; unknown означает, что Scryer не смог выяснить. Проверяйте это перед чтением value — неизвестный факт никогда не приводится к false, 0 или пустой строке.",
  "settings.refLifecycleSectionObservations":
    "— Те же факты в виде полных конвертов, для правил, которым нужно отличать absent от unknown или читать причину. Чтение факта здесь отключает для него автоматическое удержание: ответственность за трёхзначный ответ берёте на себя вы.",
  "settings.refLifecycleSectionObsFiles":
    "— По одной записи на файл в input.observations.files.value",
  "settings.refLifecycleObsObservedAt":
    "Когда значение было получено, если источник записал время",
  "settings.refLifecycleObsReason":
    "Устойчивый машинный код, объясняющий, почему факт неизвестен или почему у отсутствующего факта нет значения",
  "settings.refLifecycleFactsMonitoredValue":
    "True, когда субъект отслеживается",
  "settings.refLifecycleFactsTagsValue":
    "Имена пользовательских тегов в нижнем регистре из реестра тегов администратора; никогда не служебные записи с префиксом scryer:",
  "settings.refLifecycleFactsQualityProfileIdValue":
    "Идентификатор назначенного профиля качества",
  "settings.refLifecycleFactsAddedAtValue":
    "Метка времени RFC3339 добавления субъекта",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "Идентификатор пользователя, добавившего субъект; причина title_added_by_system, если этого не сделал никто",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "Имя этого пользователя; unknown с причиной user_not_found, если учётной записи больше нет",
  "settings.refLifecycleFactsRequestedValue":
    "True, когда субъект создан хотя бы одним медиа-запросом; в противном случае — подтверждённое false",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "Идентификаторы запросивших без повторов; пустой список, если субъект не запрашивали",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "Имена запросивших; unknown с причиной user_not_found, если хотя бы одной из этих учётных записей больше нет",
  "settings.refLifecycleFactsRequestedAtValue":
    "Время RFC 3339 самого раннего запроса, создавшего тайтл; absent с причиной title_not_requested, если тайтл не создан запросом",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "Метка времени RFC3339 первого импорта",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "Всегда unknown с причиной not_yet_collected: Scryer пока не записывает улучшения, поэтому правило, которое читает это значение, откладывается",
  "settings.refLifecycleFactsHasFileValue":
    "True, когда на диске есть хотя бы один файл",
  "settings.refLifecycleFactsFileCountValue": "Количество файлов на диске",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "Суммарный размер этих файлов в байтах",
  "settings.refLifecycleFactsFilesValue":
    "По одной записи на файл; см. input.observations.files.value[] ниже",
  "settings.refLifecycleFactsEpisodeCountValue":
    "Количество эпизодов в области действия",
  "settings.refLifecycleFactsEpisodeFileCountValue":
    "Количество этих эпизодов, у которых есть файл",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "Количество этих эпизодов, которые отслеживаются",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "Количество этих эпизодов, оставленных без отслеживания политикой филлеров или рекапов; для тайтла, который не является аниме, всегда 0",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "Всегда unknown с причиной not_yet_collected: состояние загрузок пока не считывается, поэтому правило, которое читает это значение, откладывается",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "Идентификаторы всех, кто смотрел субъект, отсортированные и без повторов; пустой список означает, что не смотрел никто. Для сезона или сериала человек учитывается только после просмотра каждой вышедшей в нём серии, включая отсутствующие файлы. Будущие серии исключаются; отсутствующая история серий или неустановленные даты выхода дают unknown. Факты о просмотрах неизвестны, когда не подключён ни один медиасервер (no_media_server_connection), когда подключение ни разу не синхронизировалось начисто (signal_sync_never_succeeded), когда последняя чистая синхронизация старше 48 часов (signals_stale), когда ни у кого нет подтверждённой привязанной учётной записи медиасервера (no_linked_participants), когда привязанные учётные записи есть, но ни одна синхронизация их ещё не прочитала (participants_not_yet_swept), и когда просмотр невозможно связать с пользователем Scryer (signal_identity_missing).",
  "settings.refLifecycleFactsSeasonProgressValue":
    "По одной записи на каждый сезон в области, по номеру сезона. Просмотренная серия учитывается в том, насколько далеко продвинулся зритель, независимо от даты выхода; у сезона с серией, выход которой нельзя установить, число вышедших и просмотренных серий равно null. Показатели запросивших берутся по лучшему отдельному запросившему и равны null, если тайтл никто не запрашивал. Unknown с причиной requester_not_linked или requester_not_yet_swept, когда запросившего невозможно наблюдать. Unknown, пока сигналы просмотров неполные или устарели или пока у просмотренного элемента нет привязанного пользователя; absent с причиной not_a_series для фильма.",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "Самые дальние сезон и серия, которые посмотрел или смотрит сейчас любой запросивший; повторный просмотр более ранней серии никогда их не понижает. Absent с причиной title_not_requested, если тайтл никто не запрашивал, и с причиной never_watched, если ни один запросивший не смотрел и не смотрит ни одной серии в области; unknown с причиной requester_not_linked или requester_not_yet_swept, когда запросившего невозможно наблюдать. Unknown, пока сигналы просмотров неполные или устарели или пока у просмотренного элемента нет привязанного пользователя; absent с причиной not_a_series для фильма.",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "Номер самой дальней серии в сезоне requester_furthest_season_number, в пределах этого сезона. Absent с причиной title_not_requested, если тайтл никто не запрашивал, и с причиной never_watched, если ни один запросивший не смотрел и не смотрит ни одной серии в области; unknown с причиной requester_not_linked или requester_not_yet_swept, когда запросившего невозможно наблюдать. Unknown, пока сигналы просмотров неполные или устарели или пока у просмотренного элемента нет привязанного пользователя; absent с причиной not_a_series для фильма.",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "Вышедшие серии самого дальнего сезона, которые посмотрел дошедший до него запросивший, в процентах от вышедших серий сезона. Серия, которая идёт сейчас, сдвигает самый дальний сезон, но считается просмотренной, только когда синхронизация запишет просмотр. Unknown с причиной episode_air_date_unresolved, если у этого сезона есть серия, выход которой нельзя установить. Absent с причиной title_not_requested, если тайтл никто не запрашивал, и с причиной never_watched, если ни один запросивший не смотрел и не смотрит ни одной серии в области; unknown с причиной requester_not_linked или requester_not_yet_swept, когда запросившего невозможно наблюдать. Unknown, пока сигналы просмотров неполные или устарели или пока у просмотренного элемента нет привязанного пользователя; absent с причиной not_a_series для фильма.",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "Сезон последнего просмотра запросившего, включая серию, которая идёт сейчас. Unknown с причиной episode_play_time_missing, если у одного из его просмотров нет времени. Absent с причиной title_not_requested, если тайтл никто не запрашивал, и с причиной never_watched, если ни один запросивший не смотрел и не смотрит ни одной серии в области; unknown с причиной requester_not_linked или requester_not_yet_swept, когда запросившего невозможно наблюдать. Unknown, пока сигналы просмотров неполные или устарели или пока у просмотренного элемента нет привязанного пользователя; absent с причиной not_a_series для фильма.",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "Номер серии последнего просмотра запросившего, включая серию, которая идёт сейчас, в пределах её сезона. Unknown с причиной episode_play_time_missing, если у одного из его просмотров нет времени. Absent с причиной title_not_requested, если тайтл никто не запрашивал, и с причиной never_watched, если ни один запросивший не смотрел и не смотрит ни одной серии в области; unknown с причиной requester_not_linked или requester_not_yet_swept, когда запросившего невозможно наблюдать. Unknown, пока сигналы просмотров неполные или устарели или пока у просмотренного элемента нет привязанного пользователя; absent с причиной not_a_series для фильма.",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "По одной записи на каждого привязанного пользователя, смотревшего серию в области, по идентификатору пользователя. Unknown с причиной user_not_found, если кого-то из них больше нет. Unknown, пока сигналы просмотров неполные или устарели или пока у просмотренного элемента нет привязанного пользователя; absent с причиной not_a_series для фильма.",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "Имена пользователей из watched_by_user_ids в том же порядке; unknown, когда неизвестны эти идентификаторы, и unknown с причиной user_not_found, если хотя бы одной из этих учётных записей больше нет",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "Одна запись на каждого пользователя из watched_by_user_ids в том же порядке, сведённая по всем наблюдаемым медиасерверам; unknown, когда неизвестно watched_by_usernames",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "Метка времени RFC3339 последнего просмотра; absent с причиной never_watched, если субъект никто не смотрел, и unknown с причиной play_time_missing, если у просмотра нет записанного времени",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "True, когда субъект смотрел хотя бы один запросивший; известное false для сезона или сериала без вышедших серий; absent с причиной title_not_requested, если субъект никто не запрашивал, и unknown с причиной requester_not_linked, если у запросившего нет привязанной учётной записи медиасервера, или requester_not_yet_swept, если привязанную учётную запись запросившего ещё не прочитала ни одна синхронизация",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "True, когда субъект смотрели все запросившие; известное false для сезона или сериала без вышедших серий; absent с причиной title_not_requested, если субъект никто не запрашивал, и unknown с причиной requester_not_linked, если у запросившего нет привязанной учётной записи медиасервера, или requester_not_yet_swept, если привязанную учётную запись запросившего ещё не прочитала ни одна синхронизация",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "none, когда для субъекта никогда не записывалось хранение по запросу; dormant, когда хранение ждёт первого импорта; active, пока хранение действует; expired, когда все сроки истекли. Снятое или заменённое хранение считается отозванным, а не истёкшим, поэтому оно не делает состояние expired. Истечение измеряется относительно времени оценки, поэтому хранение читается как expired в тот же момент, когда закрывается его окно.",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "Отметка времени RFC3339 самого позднего истечения среди действующих сроков; absent с причиной no_live_lease, когда субъект ничем не удерживается",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "Количество сроков хранения, всё ещё удерживающих субъект, включая ожидающие импорта",
  "settings.refLifecycleSectionFiles":
    "— По одной записи на файл в input.facts.files",
  "settings.refLifecycleFileSizeBytes": "Размер файла в байтах",
  "settings.refLifecycleFileQuality":
    "Определённое качество файла (например, 2160P, 1080P)",
  "settings.refLifecycleFileVideoCodec":
    "Видеокодек файла (например, H.265, H.264)",
  "settings.refLifecycleFileVideoWidth": "Ширина видео в пикселях",
  "settings.refLifecycleFileVideoHeight": "Высота видео в пикселях",
  "settings.refLifecycleFactsRuntimeMinutes":
    "Продолжительность в минутах по данным поставщика метаданных",
  "settings.refLifecycleFactsOriginalLanguage": "Язык оригинала",
  "settings.refLifecycleFactsSeriesStatus":
    "Статус сериала по данным поставщика метаданных, например продолжается или завершён",
  "settings.refLifecycleFactsFirstAired": "Дата премьеры сериала (YYYY-MM-DD)",
  "settings.refLifecycleFactsNetwork": "Телеканал, показывающий сериал",
  "settings.refLifecycleFactsStudio": "Студия, снявшая тайтл",
  "settings.refLifecycleFactsCountry": "Страна производства",
  "settings.refLifecycleFactsPopularity":
    "Оценка популярности от поставщика метаданных",
  "settings.refLifecycleFactsReleaseDate": "Дата выхода фильма (YYYY-MM-DD)",
  "settings.refLifecycleFactsDaysSinceAdded":
    "Полных дней с момента добавления субъекта",
  "settings.refLifecycleFactsMaxVideoHeight":
    "Наибольшая высота видеопотока среди файлов субъекта, в пикселях",
  "settings.refLifecycleFactsSeasonCount":
    "Количество сезонов сериала без спецвыпусков",
  "settings.refLifecycleFactsAiredEpisodeCount":
    "Количество вышедших обычных эпизодов сериала",
  "settings.refLifecycleFactsUnairedEpisodeCount":
    "Количество ещё не вышедших обычных эпизодов сериала",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "Количество вышедших отслеживаемых эпизодов сериала без файла",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "Доля вышедших эпизодов с файлом, в процентах от вышедших эпизодов",
  "settings.refLifecycleFactsLatestSeasonNumber":
    "Номер последнего сезона сериала",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "Дата выхода последнего вышедшего эпизода сериала (YYYY-MM-DD)",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "Дата выхода следующего запланированного эпизода сериала (YYYY-MM-DD)",
  "settings.refLifecycleFactsGenres":
    "Названия жанров из сохранённых метаданных тайтла",
  "settings.refLifecycleFactsRating": "Сохранённый сводный рейтинг тайтла",
  "settings.refLifecycleFactsRatings":
    "Все внешние рейтинги, на которых основан сводный рейтинг",
  "settings.refLifecycleFactsPlayCountTotal":
    "Сумма воспроизведений субъекта всеми учётными записями на всех включённых медиасерверах; никого не называет",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "Пользователи, в чьих списках к просмотру есть тайтл",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "Имена пользователей, в чьих списках к просмотру есть тайтл",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "Есть ли тайтл в списке к просмотру какого-либо пользователя",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "Есть ли тайтл в списке к просмотру одного из его запросивших",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Когда Scryer впервые увидел тайтл в каком-либо списке к просмотру",
  "settings.refLifecycleFactsWatchlistOrigins":
    "Поставщики, в чьих списках к просмотру тайтл есть сейчас",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "Пользователи, отметившие субъект как избранное в Jellyfin или Emby",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "Имена пользователей, отметивших субъект как избранное в Jellyfin или Emby",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "Отметил ли какой-либо пользователь субъект как избранное в Jellyfin или Emby",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "Отметил ли один из запросивших тайтл субъект как избранное в Jellyfin или Emby",
  "settings.refLifecycleFileAudioCodec":
    "Аудиокодек основной звуковой дорожки файла",
  "settings.refLifecycleFileAudioChannels": "Количество аудиоканалов",
  "settings.refLifecycleFileAudioBitrateKbps": "Битрейт аудио в кбит/с",
  "settings.refLifecycleFileVideoBitrateKbps": "Битрейт видео в кбит/с",
  "settings.refLifecycleFileVideoBitDepth": "Глубина цвета видео в битах",
  "settings.refLifecycleFileVideoHdrFormat":
    "Формат HDR видео, например HDR10 или Dolby Vision",
  "settings.refLifecycleSectionRatings":
    "— Одна запись на каждый внешний рейтинг в input.facts.ratings",
  "settings.refLifecycleSectionObsRatings":
    "— Одна запись на каждый внешний рейтинг в input.observations.ratings.value",
  "settings.refLifecycleSectionWatchedByUsers":
    "— Одна запись на каждого зрителя в input.facts.watched_by_users",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— Одна запись на каждого зрителя в input.observations.watched_by_users.value",
  "settings.refLifecycleWatcherUserId": "ID пользователя Scryer.",
  "settings.refLifecycleWatcherUsername": "Имя пользователя Scryer",
  "settings.refLifecycleWatcherLastPlayedAt":
    "Когда пользователь в последний раз смотрел субъект; null, если у одного из его просмотров нет времени",
  "settings.refLifecycleWatcherPlayCount":
    "Сколько раз пользователь смотрел субъект, суммарно по всем медиасерверам",
  "settings.refLifecycleRatingSource": "Источник рейтинга",
  "settings.refLifecycleRatingValue":
    "Рейтинг по собственной шкале источника, если источник её даёт",
  "settings.refLifecycleRatingNormalized":
    "Рейтинг по общей шкале Scryer, сопоставимый между источниками",
  "settings.refLifecycleRatingVotes":
    "Количество голосов за рейтингом, если источник его даёт",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "Продолжительность в минутах; отсутствует, если поставщик метаданных не дал значения",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "Язык оригинала; отсутствует, если поставщик метаданных не дал значения",
  "settings.refLifecycleFactsSeriesStatusValue":
    "Статус сериала в том виде, в каком его дал поставщик; отсутствует для фильма или если поставщик не дал значения",
  "settings.refLifecycleFactsFirstAiredValue":
    "Дата премьеры (YYYY-MM-DD) — дата, а не метка времени; отсутствует для фильма или если поставщик не дал значения",
  "settings.refLifecycleFactsNetworkValue":
    "Название телеканала; отсутствует, если поставщик не дал значения",
  "settings.refLifecycleFactsStudioValue":
    "Название студии; отсутствует, если поставщик не дал значения",
  "settings.refLifecycleFactsCountryValue":
    "Страна производства; отсутствует, если поставщик не дал значения",
  "settings.refLifecycleFactsPopularityValue":
    "Оценка популярности; отсутствует, если поставщик не дал значения",
  "settings.refLifecycleFactsReleaseDateValue":
    "Дата выхода (YYYY-MM-DD): самая ранняя известная Scryer дата выхода фильма любого типа и в любой стране. absent для сериала или если в полученных датах выхода нет ни одной; unknown с причиной not_yet_collected, пока у фильма нет даты и его даты выхода не получены",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "Полных дней с момента добавления субъекта по часам оценки",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "Высота в пикселях самого высокого видеопотока среди файлов; отсутствует, если ни один файл её не сообщает. Неизвестно с причиной not_yet_collected, пока каждый файл тайтла не прошёл сканирование до конца, включая файлы, сканирование которых не удалось или требует проверки",
  "settings.refLifecycleFactsSeasonCountValue":
    "Сезоны во всём списке эпизодов шоу без спецвыпусков, независимо от объекта; отсутствует для фильмов, неизвестно с причиной episode_store_unreadable, если хранилище эпизодов не удалось прочитать, и с причиной episode_list_empty, если у шоу ещё не сохранено ни одного обычного эпизода",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "Обычные эпизоды с датой выхода не позже дня оценки; эпизод без даты выхода считается не вышедшим. Отсутствует для фильмов, неизвестно с причиной episode_store_unreadable, если хранилище эпизодов не удалось прочитать, и с причиной episode_list_empty, если у шоу ещё не сохранено ни одного обычного эпизода",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "Обычные эпизоды без даты выхода или с датой после дня оценки; отсутствует для фильмов, неизвестно с причиной episode_store_unreadable, если хранилище эпизодов не удалось прочитать, и с причиной episode_list_empty, если у шоу ещё не сохранено ни одного обычного эпизода",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "Обычные эпизоды, которые вышли, отслеживаются и не имеют файла; отсутствует для фильмов, неизвестно с причиной episode_store_unreadable, если хранилище эпизодов не удалось прочитать, и с причиной episode_list_empty, если у шоу ещё не сохранено ни одного обычного эпизода",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "Доля вышедших эпизодов с файлом в процентах; отсутствует с причиной no_aired_episode, если ничего не вышло, неизвестно с причиной episode_store_unreadable, если хранилище эпизодов не удалось прочитать, и с причиной episode_list_empty, если у шоу ещё не сохранено ни одного обычного эпизода",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "Наибольший номер обычного сезона; отсутствует для фильмов или шоу без сезонов, неизвестно с причиной episode_store_unreadable, если хранилище эпизодов не удалось прочитать, и с причиной episode_list_empty, если у шоу ещё не сохранено ни одного обычного эпизода",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "Дата выхода (YYYY-MM-DD) последнего вышедшего обычного эпизода; отсутствует с причиной no_aired_episode, если ничего не вышло, неизвестно с причиной episode_store_unreadable, если хранилище эпизодов не удалось прочитать, и с причиной episode_list_empty, если у шоу ещё не сохранено ни одного обычного эпизода",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "Ближайшая дата выхода (YYYY-MM-DD) после дня оценки; отсутствует с причиной no_scheduled_episode, если ничего не запланировано, неизвестно с причиной episode_store_unreadable, если хранилище эпизодов не удалось прочитать, и с причиной episode_list_empty, если у шоу ещё не сохранено ни одного обычного эпизода",
  "settings.refLifecycleFactsGenresValue":
    "Названия жанров; неизвестно с причиной metadata_unreadable, если сохранённые метаданные не удалось прочитать",
  "settings.refLifecycleFactsRatingValue":
    "Сводный рейтинг; отсутствует, если ни один источник не оценил тайтл, неизвестно с причиной metadata_unreadable, если хранилище рейтингов не удалось прочитать",
  "settings.refLifecycleFactsRatingsValue":
    "Одна запись на каждый внешний рейтинг; неизвестно с причиной metadata_unreadable, если хранилище рейтингов не удалось прочитать",
  "settings.refLifecycleFactsAgeRating":
    "Минимальный возраст по сохранённым возрастным рейтингам тайтла",
  "settings.refLifecycleFactsCertifications":
    "Все сертификаты из сохранённых возрастных рейтингов тайтла; см. input.facts.certifications[] ниже",
  "settings.refLifecycleFactsCertificationLabel":
    "Метка сертификата США (например, G, PG, PG-13, R)",
  "settings.refLifecycleFactsCertificationRank":
    "Эта метка в виде числа, от младшей к старшей, чтобы правила сравнивали, а не перечисляли метки",
  "settings.refLifecycleFactsAwardCount":
    "Сколько наград получил тайтл, по сохранённым метаданным",
  "settings.refLifecycleFactsAwards":
    "Все награды, полученные тайтлом; см. input.facts.awards[] ниже",
  "settings.refLifecycleFactsAgeRatingValue":
    "Минимальный возраст по сохранённым возрастным рейтингам, в первую очередь по рейтингу США; отсутствует с причиной no_age_rating, если ни один его не указывает, неизвестно с причиной metadata_not_stored, пока метаданные тайтла не сохранены с тех пор, как Scryer начал их хранить, или снова после повторного сопоставления, и с причиной metadata_unreadable, если хранилище не удалось прочитать",
  "settings.refLifecycleFactsCertificationsValue":
    "По одной записи на сертификат; отсутствует с причиной no_certifications, если их нет, неизвестно с причиной metadata_not_stored, пока метаданные тайтла не сохранены с тех пор, как Scryer начал их хранить, или снова после повторного сопоставления, и с причиной metadata_unreadable, если хранилище не удалось прочитать",
  "settings.refLifecycleFactsCertificationLabelValue":
    "Метка сертификата США; отсутствует с причиной no_us_certification, если её нет, неизвестно с причиной metadata_not_stored, пока метаданные тайтла не сохранены с тех пор, как Scryer начал их хранить, или снова после повторного сопоставления, и с причиной metadata_unreadable, если хранилище не удалось прочитать",
  "settings.refLifecycleFactsCertificationRankValue":
    "Эта метка в виде числа, от младшей к старшей; отсутствует с причиной no_us_certification, если метки США нет, и unrankable_certification, если Scryer её не ранжирует, неизвестно с причиной metadata_not_stored, пока метаданные тайтла не сохранены с тех пор, как Scryer начал их хранить, или снова после повторного сопоставления, и с причиной metadata_unreadable, если хранилище не удалось прочитать",
  "settings.refLifecycleFactsAwardCountValue":
    "Число полученных наград; известный ноль, если наград нет, неизвестно с причиной metadata_not_stored, пока метаданные тайтла не сохранены с тех пор, как Scryer начал их хранить, или снова после повторного сопоставления, и с причиной metadata_unreadable, если хранилище не удалось прочитать",
  "settings.refLifecycleFactsAwardsValue":
    "По одной записи на каждую полученную награду; известный пустой список, если наград нет, неизвестно с причиной metadata_not_stored, пока метаданные тайтла не сохранены с тех пор, как Scryer начал их хранить, или снова после повторного сопоставления, и с причиной metadata_unreadable, если хранилище не удалось прочитать",
  "settings.refLifecycleSectionCertifications":
    "— По одной записи на сертификат в input.facts.certifications",
  "settings.refLifecycleSectionObsCertifications":
    "— По одной записи на сертификат в input.observations.certifications.value",
  "settings.refLifecycleSectionAwards":
    "— По одной записи на каждую награду в input.facts.awards",
  "settings.refLifecycleSectionObsAwards":
    "— По одной записи на каждую награду в input.observations.awards.value",
  "settings.refLifecycleCertCountry": "Страна, выдавшая сертификат",
  "settings.refLifecycleCertValue": "Сам сертификат (например, PG-13)",
  "settings.refLifecycleCertSource": "Откуда взят сертификат",
  "settings.refLifecycleAwardName": "Название награды",
  "settings.refLifecycleAwardId":
    "Идентификатор награды в Wikidata (например, Q102427)",
  "settings.refLifecycleAwardYear": "Год получения награды, если известен",
  "settings.refLifecycleAwardRecipient":
    "Кто получил награду: сам тайтл или человек, получивший её за этот тайтл",
  "settings.refLifecycleAwardRecipientId":
    "Идентификатор получателя в Wikidata",
  "settings.refLifecycleAwardGivenTo":
    "work, если награду получил тайтл, person, если её получил человек за этот тайтл",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "Сумма воспроизведений всеми учётными записями на всех включённых медиасерверах, связанными с пользователем Scryer или нет. Неизвестно с причиной audience_not_read, пока все учётные записи не прочитаны недавно, и с обычными причинами, когда факты просмотра неизвестны.",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "ID пользователей, в чьих списках к просмотру есть тайтл. Список к просмотру — это собственный включённый и авторизованный watchlist пользователя в Plex, Trakt, TMDb или MDBList, список plan-to-watch в Simkl или MyAnimeList или список planning в AniList. Неизвестно с причиной watchlist_not_synced, пока какой-либо список ни разу не синхронизировался, завершился ошибкой в последний раз, выключен, настроен не синхронизироваться или потерял свою учётную запись, и с причиной watchlist_stale, пока какой-либо давно не синхронизировался.",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "Имена пользователей, в чьих списках к просмотру есть тайтл; неизвестно с причиной user_not_found, если кого-то из них больше нет, и с причиной watchlist_not_synced или watchlist_stale, пока какой-либо список давно не синхронизировался",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "True, если тайтл есть в списке к просмотру какого-либо пользователя; неизвестно с причиной watchlist_not_synced или watchlist_stale, пока какой-либо список давно не синхронизировался",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "True, если тайтл есть в списке к просмотру запросившего; отсутствует с причиной title_not_requested, если его никто не запрашивал, неизвестно с причиной watchlist_not_synced или watchlist_stale, пока какой-либо список давно не синхронизировался",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "Метка времени RFC3339, когда Scryer впервые увидел тайтл в каком-либо списке к просмотру; отсутствует с причиной not_on_a_watchlist, если его нет ни в одном списке, неизвестно с причиной watchlist_not_synced или watchlist_stale, пока какой-либо список давно не синхронизировался",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "Поставщики, в чьих списках к просмотру тайтл есть сейчас; неизвестно с причиной watchlist_not_synced или watchlist_stale, пока какой-либо список давно не синхронизировался",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "ID пользователей, отметивших объект как избранное на включённом сервере Jellyfin или Emby. Тайтл учитывает каждое своё избранное; избранное сериала или сезона учитывается для каждого сезона и эпизода сериала; избранное эпизода — для этого эпизода, его сезона и сериала. Scryer не умеет читать избранное Plex: неизвестно с причиной favorites_unsupported, если все включённые серверы — Plex, и с причиной favorite_member_unobservable, пока связанного пользователя видно только через Plex. Неизвестно с причиной favorites_member_not_read, пока избранное связанного пользователя давно не читалось полностью, и с причиной favorites_unreadable, если сохранённое избранное не удалось прочитать. После обновления факты избранного остаются неизвестными, пока первый обход не прочитает избранное.",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "Имена пользователей, отметивших объект как избранное, с подсчётом как для favorited_by_user_ids; неизвестно с причиной user_not_found, если кого-то из них больше нет, и по тем же причинам, что и favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "Истина, когда объект покрывает избранное, прочитанное из Jellyfin или Emby, с подсчётом как для favorited_by_user_ids, независимо от того, связана ли учётная запись с пользователем Scryer. Ложь, когда избранное каждой учётной записи на каждом включённом сервере Jellyfin и Emby недавно прочитано полностью и ничто не покрывает объект. Неизвестно с причиной audience_favorites_not_read, пока у какой-либо учётной записи на таком сервере нет недавнего полного чтения, с причиной audience_favorites_unsupported, пока включён сервер Plex, ведь у учётных записей Plex может быть избранное, которое Scryer не читает, и с причиной favorites_unsupported, favorite_member_unobservable или favorites_unreadable, как для favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "Истина, когда объект отметил как избранное кто-то из запросивших, с подсчётом как для favorited_by_user_ids; отсутствует с причиной title_not_requested, если тайтл никто не запрашивал, неизвестно с причиной requester_not_linked, если у запросившего нет связанной учётной записи медиасервера, с причиной favorites_member_not_read, если избранное запросившего давно не читалось полностью, и с причиной favorites_unsupported, favorite_member_unobservable или favorites_unreadable, как для favorited_by_user_ids.",
  "settings.refLifecycleFileAudioLanguages": "Языки аудиодорожек в файле",
  "settings.refLifecycleFileSubtitleLanguages": "Языки субтитров в файле",
  "settings.refLifecycleFileAddedAt": "Метка времени RFC3339 добавления файла",
  "settings.refLifecycleFactsSeriesMovies":
    "Фильмы, привязанные к таймлайну сериала, каждый со своими тегами. Только для сериалов: у фильма этот ключ отсутствует, а у сериала без привязанных фильмов он известен и пуст. add_tags и remove_tags никогда не пишут сюда — они действуют на сам тайтл.",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "По одной записи на привязанный фильм; см. input.observations.series_movies.value[] ниже",
  "settings.refLifecycleSectionSeriesMovies":
    "— По одной записи на привязанный фильм в input.facts.series_movies",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— По одной записи на привязанный фильм в input.observations.series_movies.value",
  "settings.refLifecycleSeriesMovieLinkId":
    "Идентификатор связи сериала и фильма",
  "settings.refLifecycleSeriesMovieName": "Название привязанного фильма",
  "settings.refLifecycleSeriesMovieYear":
    "Год выпуска привязанного фильма, если известен",
  "settings.refLifecycleSeriesMovieMonitored":
    "Включено ли получение для этого привязанного фильма",
  "settings.refLifecycleSeriesMovieHasFile":
    "Есть ли у этого привязанного фильма файл на диске",
  "settings.refLifecycleSeriesMovieTags":
    "Пользовательские теги этого привязанного фильма из того же реестра, что и теги тайтлов. Фильм сериала несёт свои теги и не наследует теги сериала.",
  "settings.ruleBuilderModeLabel": "Редактор",
  "settings.ruleBuilderModeSimple": "Простой",
  "settings.ruleBuilderUnavailable":
    "Код этого правила был изменён вручную или создан не простым конструктором, поэтому его можно редактировать только как Rego.",
  "settings.ruleBuilderEditAsRego": "Редактировать как Rego",
  "settings.ruleBuilderEditAsRegoTitle": "Редактировать это правило как Rego?",
  "settings.ruleBuilderEditAsRegoIntro":
    "После изменения кода правило останется расширенным и больше не откроется в простом режиме, даже после сохранения.",
  "settings.ruleBuilderIncomplete":
    "Некоторые параметры не заполнены. Исправьте отмеченные в конструкторе пункты и сохраните.",
  "settings.ruleBuilderConditions": "Условия",
  "settings.ruleBuilderJoinAll": "Выполняются все условия",
  "settings.ruleBuilderJoinAny": "Выполняется любое условие",
  "settings.ruleBuilderAddCondition": "Добавить условие",
  "settings.ruleBuilderActionSubject": "Применяется к",
  "settings.ruleBuilderAction": "Действие",
  "settings.ruleBuilderActionPlaceholder": "Выберите действие",
  "settings.ruleBuilderActionConditions": "Только если",
  "settings.ruleBuilderActionConditionsHelp":
    "Это действие выполняется, только если выполнены и эти условия, помимо условий правила. На другие действия это не влияет.",
  "settings.ruleBuilderAddActionCondition":
    "Добавить условие только для этого действия",
  "settings.ruleBuilderAddAction": "Добавить действие",
  "settings.ruleBuilderProblemActionRequired": "Выберите действие.",
  "settings.ruleBuilderFact": "Факт",
  "settings.ruleBuilderFactPlaceholder": "Выберите факт",
  "settings.ruleBuilderOperator": "Сравнение",
  "settings.ruleBuilderValue": "Значение",
  "settings.ruleBuilderDays": "Дней",
  "settings.lifecycleBuilderActionsHelp":
    "Действия выполняются в указанном порядке. Несовместимые действия становятся недоступны, когда выбрано конфликтующее.",
  "settings.ruleBuilderOutputConflict": "Нельзя сочетать с: {{outputs}}.",
  "settings.ruleBuilderQualityProfilePlaceholder": "Выберите профиль качества",
  "settings.ruleBuilderUserPlaceholder": "Выберите пользователя",
  "settings.ruleBuilderListPlaceholder": "Выберите список",
  "settings.lifecycleBuilderLibraryPlaceholder": "Выберите библиотеку",
  "settings.lifecycleBuilderRootPlaceholder": "Выберите корневую папку",
  "settings.ruleBuilderTagsPlaceholder": "Выберите теги",
  "settings.ruleBuilderNoTags": "Теги ещё не созданы.",
  "settings.ruleBuilderOpIsTrue": "истинно",
  "settings.ruleBuilderOpIsFalse": "ложно",
  "settings.ruleBuilderOpEquals": "равно",
  "settings.ruleBuilderOpNotEquals": "не равно",
  "settings.ruleBuilderOpGreaterThan": "больше",
  "settings.ruleBuilderOpGreaterOrEqual": "не меньше",
  "settings.ruleBuilderOpLessThan": "меньше",
  "settings.ruleBuilderOpLessOrEqual": "не больше",
  "settings.ruleBuilderOpContains": "содержит",
  "settings.ruleBuilderOpNotContains": "не содержит",
  "settings.ruleBuilderOpIsEmpty": "пусто",
  "settings.ruleBuilderOpIsNotEmpty": "не пусто",
  "settings.ruleBuilderOpMoreThanDaysAgo": "более N дней назад",
  "settings.ruleBuilderOpLessThanDaysAgo": "менее N дней назад",
  "settings.ruleBuilderOpHasValue": "задано",
  "settings.ruleBuilderOpHasNoValue": "не задано",
  "settings.ruleBuilderProblemNoConditions": "Добавьте хотя бы одно условие.",
  "settings.ruleBuilderOpIsOneOf": "одно из",
  "settings.ruleBuilderOpIsNotOneOf": "ни одно из",
  "settings.ruleBuilderOpContainsAny": "содержит любое из",
  "settings.ruleBuilderOpContainsNone": "не содержит ни одного из",
  "settings.ruleBuilderValues": "Значения",
  "settings.ruleBuilderValuesPerLine": "По одному значению в строке",
  "settings.ruleBuilderProblemNoOutputs": "Выберите хотя бы один результат.",
  "settings.ruleBuilderProblemFactRequired": "Выберите факт.",
  "settings.ruleBuilderProblemFactUnknown":
    "Этот факт недоступен для этого правила.",
  "settings.ruleBuilderProblemOperatorInvalid":
    "Выберите сравнение для этого факта.",
  "settings.ruleBuilderProblemValueRequired": "Введите значение.",
  "settings.ruleBuilderProblemValueNotNumber": "Введите число.",
  "settings.ruleBuilderProblemValueNotDays":
    "Введите целое число дней, не больше 100000.",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "Это значение содержит символы, которые нельзя записать в правило.",
  "settings.ruleBuilderProblemValueDuplicate":
    "Каждый элемент можно указать только один раз.",
  "settings.ruleBuilderProblemOutputNotInScope":
    "Этот вариант недоступен для этого правила.",
  "settings.ruleBuilderProblemOutputsConflict":
    "Этот вариант нельзя сочетать с другим выбранным вариантом.",
  "settings.ruleBuilderProblemOutputRequired":
    "Выберите один из вариантов: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotWhole": "Введите целое число.",
  "settings.ruleBuilderProblemValueOutOfRange":
    "Это число вне допустимого диапазона.",
  "settings.ruleBuilderProblemValueNotOffered":
    "Выберите одно из предложенных значений.",
  "settings.ruleBuilderProblemValueInvalid":
    "Это значение содержит недопустимые здесь символы.",
  "settings.ruleBuilderProblemValueTooLong": "Это значение слишком длинное.",
  "settings.ruleBuilderProblemValueTooMany":
    "В этом списке слишком много элементов.",
  "settings.ruleBuilderProblemOutputUnknown":
    "Правило содержит вариант, неизвестный этой версии.",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "Для этого варианта также нужно: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "Больше не предлагается: {{values}}. Правило сохранит значение, пока вы не выберете другое.",
  "settings.ruleBuilderSchemaLoading":
    "Загружается простой редактор. Редактор Rego тем временем работает.",
  "settings.ruleBuilderSchemaFailed":
    "Не удалось загрузить простой редактор. Измените правило в Rego или откройте страницу заново.",
  "settings.scoringBuilderOutputs": "Оценка",
  "settings.scoringBuilderOutputsHelp":
    "Выберите одно: добавить баллы к оценке релиза или заблокировать релиз. Код называет запись оценки в трассировке решений.",
  "settings.scoringBuilderAdjustScore": "Изменить оценку",
  "settings.scoringBuilderBlock": "Заблокировать релиз",
  "settings.scoringBuilderCode": "Код",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "Баллы",
  "settings.requestBuilderOutputs": "Решение и изменения",
  "settings.requestBuilderOutputsHelp":
    "Выберите не более одного голоса: одобрить, отклонить или оставить на рассмотрение. Правило также может изменить то, что запишет одобрение, добавить теги или отправить уведомление — с голосом или без него. Коды причин можно добавить к любому из этих вариантов.",
  "settings.requestBuilderMonitorPlaceholder": "Выберите отслеживание",
  "settings.requestBuilderLanguagesPlaceholder": "Выберите языки",
  "settings.requestDeclaredActionsTitle": "Что может это правило",
  "settings.requestDeclaredActionsNone": "Ничего не объявлено",
  "settings.requestRuleWarningsTitle": "Предупреждения",
  "settings.requestRuleWarningLocation": "Строка {{line}}, столбец {{column}}:",
  "settings.requestBuilderOriginManual": "Запрошено вручную",
  "settings.requestBuilderOriginPublicList": "Из публичного списка",
  "settings.requestBuilderOriginPersonalList": "Из личного списка",
  "settings.lifecycleDeclaredActionsNone": "Нет действий",
  "settings.lifecycleDecidedActionsNone": "Нет действий",
  "settings.lifecycleRuleWarningsTitle": "Предупреждения",
  "settings.lifecycleRuleWarningLocation":
    "Строка {{line}}, столбец {{column}}:",
  "settings.refLifecycleOutputFlagHeads":
    "Действия без значения логические: определите их через if, и действие применяется, когда тело выполняется. Для тайтла: unmonitor, monitor, search, fetch_subtitles, delete_files и delete_title. Для одного сезона сериала: monitor_season, unmonitor_season, delete_season_files и fetch_season_subtitles. Для одной серии: monitor_episode, unmonitor_episode, delete_episode_files и fetch_episode_subtitles.",
  "settings.refLifecycleOutputValueHeads":
    "Действия со значением присваивают литерал через :=. set_quality_profile, move_to_library, move_to_root, notify, notify_season и notify_episode принимают строку; add_tags и remove_tags принимают список строк. Цепочка else может выбирать между литералами; вычисляемое значение отклоняется.",
  "settings.refLifecycleOutputHelpers":
    "Любое другое имя правила — ваш собственный помощник. Он влияет на результат, только если его использует действие, unknown или reasons.",
  "settings.refLifecycleActionsTitle": "Действия",
  "settings.refLifecycleActionsOrder":
    "Scryer применяет действия объекта в таком порядке, независимо от порядка в исходном коде: {{order}}.",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp) возвращает число полных дней между меткой времени RFC3339 и временем вычисления, поэтому days_since(input.facts.added_at) > 180 означает «добавлено более 180 дней назад».",
  "settings.refLifecycleActionsNotify":
    "notify отправляет сообщение один раз — после того как остальные действия правила действительно что-то изменили, или сразу, если notify — единственное действие правила. Если все действия уже были выполнены, ничего не отправляется. Предпросмотр и пробные запуски его не отправляют.",
  "settings.refLifecycleActionsConflicts":
    "Противоречащие действия удерживаются с указанием причины вместо применения любого из них. Это касается одного объекта, например monitor вместе с unmonitor или одного и того же тега, который и добавляется, и удаляется, а также тайтла против его сезонов или эпизодов и сезона против его эпизодов, например когда сериал ставится на мониторинг, а файлы одного из его сезонов удаляются.",
  "settings.refLifecycleTagActionsTitle": "Действия с тегами",
  "settings.refLifecycleTagActionsNote":
    "add_tags и remove_tags записывают пользовательские теги на совпавший тайтл. Каждая метка должна существовать в реестре тегов, который администратор ведёт в настройках, и хранится в нижнем регистре: правило, называющее удалённый тег, удерживается с причиной tag_not_defined вместо записи.",
  "settings.refLifecycleTagOscillationNote":
    "Два правила, записывающие противоположные изменения одной метки на одном тайтле, удерживают обоих кандидатов с причиной tag_patch_conflict, а не отдают победу тому, кто отработал последним. Правило, которое добавляет метку, и другое, которое снимает её на следующем прогоне, так не ловится: это ошибка автора, из-за которой тег переключается бесконечно, поэтому ограничьте их так, чтобы они не совпадали одновременно.",
  "settings.lifecycleTemplateGallery": "Готовые шаблоны",
  "settings.lifecycleTemplateApply": "Использовать шаблон",
  "settings.lifecycleTemplateFacetMovie": "Фильмы",
  "settings.lifecycleTemplateFacetShow": "Сериалы",
  "settings.lifecycleTemplateGraceBadge": "Отсрочка {{count}} дн.",
  "settings.lifecycleTemplateNoGraceBadge": "Без отсрочки",
  "settings.lifecycleTemplateNeedsProfileBadge": "Укажите целевой профиль",
  "settings.lifecycleTemplateDeadWantedTitle": "Мёртвые запрошенные записи",
  "settings.lifecycleTemplateDeadWantedDescription":
    "Отслеживаемые тайтлы, для которых так и не появился ни один файл. Факты — это обычные значения, поэтому тайтл, у которого Scryer не видит состояние отслеживания или наличия файла, удерживается, а не совпадает. После отсрочки в 30 дней область снимается с отслеживания, а всё, что уже есть на диске, остаётся нетронутым.",
  "settings.lifecycleTemplateLibraryAgingTitle": "Устаревание библиотеки",
  "settings.lifecycleTemplateLibraryAgingDescription":
    "Внимание: этот шаблон удаляет тайтл вместе с файлами. Всё, у чего есть файл, устаревает, если на нём нет тега «keep». Сначала идёт отсрочка в 180 дней, и прежде чем что-либо будет удалено, должны совпасть общие ограничители экземпляра и собственное вооружение правила.",
  "settings.lifecycleTemplateAddedLongAgoTitle":
    "Добавлено более 180 дней назад",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "Срабатывает для тайтлов, добавленных более 180 дней назад. Отслеживание отключается, файлы остаются. Тайтл без записанной даты добавления не подходит.",
  "settings.lifecycleTemplateOversizedTitle": "Слишком большие релизы",
  "settings.lifecycleTemplateOversizedDescription":
    "Тайтлы, файлы которых в сумме занимают более 40 ГБ. Переводит тайтл на указанный профиль качества и снова запускает поиск. Перед сохранением замените заполнитель «Compact 1080p» одним из своих профилей.",
  "settings.lifecycleTemplateFourKPurgeTitle": "Очистка 4K",
  "settings.lifecycleTemplateFourKPurgeDescription":
    "Любой тайтл с файлом 2160p. После 7-дневной отсрочки он переводится на указанный профиль качества, и поиск запускается снова. Перед сохранением замените заполнитель «Compact 1080p» в исходном коде одним из своих профилей.",
  "settings.lifecycleTemplateRequestedExpiryTitle":
    "Истечение срока запрошенного",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    "Внимание: этот шаблон удаляет тайтл вместе с файлами. Тайтлы, пришедшие по запросу, устаревают через 120 дней, если на них нет тега «keep».",
  "settings.lifecycleTemplateDepartedRequesterTitle": "Ушедший заказчик",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    "Внимание: этот шаблон удаляет тайтл вместе с файлами. Он совпадает с тайтлами, запрошенными одним указанным пользователем — замените заполнитель «departed-user» на нужное имя пользователя до сохранения, иначе правило не совпадёт ни с чем.",
  "settings.lifecycleTemplateSystemAddedTitle": "Очистка добавленного системой",
  "settings.lifecycleTemplateSystemAddedDescription":
    "Тайтлы, которые обнаружило сканирование, а не добавил человек, и у которых есть файл. Через 60 дней область снимается с отслеживания, а файлы остаются на месте.",
  "settings.lifecycleTemplateWatchedRequestedTitle":
    "Посмотрели все, кто запрашивал",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "Внимание: этот шаблон удаляет тайтл вместе с файлами. Он совпадает с запрошенными фильмами, которые посмотрели все запросившие их пользователи, после отсрочки в 30 дней. Только фильмы: Scryer записывает просмотры по фильмам и эпизодам, но не по сериалам, поэтому сериал удерживается, а не совпадает. Правило также удерживается, если у запросившего нет привязанной учётной записи медиасервера или последняя синхронизация сигналов старше 48 часов — неполная картина просмотров не является основанием для удаления.",
  "settings.lifecycleTemplateExpiredLeasesTitle": "Истёкшее хранение запросов",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "Внимание: этот шаблон удаляет тайтл вместе с файлами. Он совпадает с тайтлами, у которых истекли все сроки хранения по запросам, после отсрочки в 7 дней. Хранение, которое ещё не началось — тайтл не импортирован, — остаётся нетронутым, как и тайтл, у которого срока хранения никогда не было.",
  "settings.lifecycleTemplateNoProfileTitle": "Без профиля качества",
  "settings.lifecycleTemplateNoProfileDescription":
    "Тайтлы без назначенного профиля качества. Добавляет тег needs-review, чтобы человек выбрал профиль; больше ничего не меняется.",
  "settings.lifecycleTemplateNewestEpisodesTitle":
    "Оставить 3 новейших загруженных эпизода",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "Внимание: этот шаблон для серий отключает мониторинг и удаляет скачанные серии, которые по дате выхода старше трёх самых новых. Спецвыпуски, будущие серии, отсутствующие файлы и серии с неизвестной датой не участвуют в ранжировании и не подпадают под правило. Защищённые серии всё равно занимают места среди трёх самых новых.",
  "settings.lifecycleTemplateNewestSeasonsTitle":
    "Оставить 2 новейших загруженных сезона",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "Внимание: этот шаблон для сезонов отключает мониторинг и удаляет файлы сезонов, которые старше двух самых новых. Сезоны ранжируются по самой новой подходящей скачанной серии каждого сезона. Спецвыпуски, будущие серии, отсутствующие файлы и серии с неизвестной датой не участвуют в ранжировании; защищённые сезоны всё равно занимают места в этом списке.",
  "settings.lifecycleTemplateLeftEveryListTitle": "Выбыло из всех списков",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "Тайтлы, из которых выбыли все списки, публичные и личные, когда каждое выбытие обработано и последнее произошло более 30 дней назад. Область снимается с отслеживания, а файлы остаются на месте.",
  "settings.lifecycleTemplateListAddedUnwatchedTitle":
    "Добавлено списком и ни разу не просмотрено",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "Добавляет тег needs-review к тайтлам, которые список добавил более 90 дней назад и которые никто не смотрел. Удерживается, пока картина просмотров неполная. Ничего не удаляется.",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "Следующий сезон, когда запросивший досмотрел 80%",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "Включает мониторинг сезона, когда запросивший дошёл до 80% вышедших серий предыдущего сезона, например до 8-й серии из 10; это же запускает поиск. Это происходит примерно в течение 15 минут после того, как запросивший начал эту серию. Запросите только первый сезон, и каждый следующий добавится по мере просмотра. Сезон, который запросивший уже досмотрел, не трогается. Удерживается, пока картина просмотров неполная. Ничего не удаляется.",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle":
    "Pulsarr: Pilot Rolling",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "Для сериалов, добавленных с типом мониторинга «Пилотный эпизод». Когда кто-либо из зрителей начинает пилот, включается мониторинг остальных серий 1-го сезона, а каждый следующий сезон добавляется, когда кто-либо из зрителей находится в двух сериях от конца предыдущего сезона. Мониторинг сезона также запускает поиск. Это происходит примерно в течение 15 минут после начала этой серии. Сезон, который кто-то уже досмотрел, не трогается. Удерживается, пока картина просмотров неполная. Ничего не удаляется.",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr: First Season Rolling",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "Для сериалов, добавленных с типом мониторинга «Первый сезон». Каждый следующий сезон добавляется, когда кто-либо из зрителей находится в двух сериях от конца предыдущего сезона; это же запускает поиск. Это происходит примерно в течение 15 минут после начала этой серии. Сезон, который уже полностью отслеживается или который кто-то уже досмотрел, не трогается. Удерживается, пока картина просмотров неполная. Ничего не удаляется.",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr: All Season Pilot Rolling",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "Для сериалов, добавленных с типом мониторинга «Первый эпизод каждого сезона». Когда кто-либо из зрителей начинает первую серию сезона, включается мониторинг остальных серий этого сезона; это же запускает поиск. Это происходит примерно в течение 15 минут после начала этой серии. Сезон, который кто-то уже досмотрел, не трогается. Удерживается, пока картина просмотров неполная. Ничего не удаляется.",
  "settings.requestRules": "Правила запросов",
  "settings.noRequestRulesFound": "Правил запросов пока нет.",
  "settings.requestRuleLibraries": "Библиотеки",
  "settings.requestRuleLibrariesAll": "Все библиотеки",
  "settings.requestRuleLibrariesHelp":
    "Оставьте все флажки снятыми, чтобы правило применялось к запросам во всех библиотеках.",
  "settings.requestRuleCopy": "Копировать правило",
  "settings.requestRuleCreate": "Создать правило",
  "settings.requestRuleUpdate": "Обновить правило",
  "settings.requestRuleCreateNew": "Новое правило запросов",
  "settings.requestRuleCreated":
    "Правило запросов создано. Оно отключено, пока вы его не включите.",
  "settings.requestRuleUpdated": "Правило запросов обновлено.",
  "settings.requestRuleDeleted": "Правило запросов {{name}} удалено.",
  "settings.requestRuleDeleting":
    "Удалить правило запросов {{name}}? Записанные им решения сохранятся.",
  "settings.requestRuleValidationRequired":
    "Правилу запросов нужны имя и сопоставитель.",
  "settings.requestRuleConfirmDiscardTitle":
    "Отменить несохранённые изменения?",
  "settings.requestRuleConfirmDiscardDescription":
    "Сопоставитель в редакторе не сохранён. Продолжение заменит его.",
  "settings.requestPreviewTitle": "Проверить правило на запросе",
  "settings.requestPreviewSubtitle":
    "Выполняет один сопоставитель на запросе, который вы опишете. Ничего не отправляется и не записывается.",
  "settings.requestPreviewRuleSelect": "Правило",
  "settings.requestPreviewRuleSelectPlaceholder": "Выберите правило",
  "settings.requestPreviewUser": "Запросивший",
  "settings.requestPreviewUserPlaceholder": "Выберите учётную запись",
  "settings.requestPreviewLibrary": "Библиотека",
  "settings.requestPreviewLibraryPlaceholder": "Выберите библиотеку",
  "settings.requestPreviewProfile": "Профиль качества",
  "settings.requestPreviewProfilePlaceholder": "Выберите профиль",
  "settings.requestPreviewMonitor": "Отслеживание",
  "settings.requestPreviewLease": "Хранить",
  "settings.requestPreviewLeaseDays": "Дней",
  "settings.requestPreviewMedia": "Медиа",
  "settings.requestPreviewMediaPlaceholder": "Найдите тайтл",
  "settings.requestPreviewMediaSelected": "Используется {{title}}.",
  "settings.requestPreviewRun": "Выполнить проверку",
  "settings.requestPreviewRunning": "Выполняется…",
  "settings.requestPreviewMetadataPartial": "Метаданные неполные",
  "settings.requestPreviewShowInput": "Показать входные данные сопоставителя",
  "settings.requestPreviewHideInput": "Скрыть входные данные",
  "settings.requestPreviewInputUnavailable":
    "Не удалось прочитать входной документ.",
  "settings.requestPreviewUndefinedTags":
    "Определите их в «Настройки › Теги», прежде чем их можно будет применить.",
  "settings.requestDecisionsTitle": "Недавние решения",
  "settings.requestNavRules": "Правила",
  "settings.requestNavTry": "Проверить запрос",
  "settings.requestNavDecisions": "Решения",
  "settings.requestDecisionsOutcomeFilter": "Итог",
  "settings.requestDecisionsOutcomeAll": "Любой итог",
  "settings.requestDecisionsColTime": "Оценено",
  "settings.requestDecisionsColOutcome": "Итог",
  "settings.requestDecisionsColVotes": "Голоса",
  "settings.requestDecisionsColReasons": "Причины",
  "settings.requestDecisionsEmpty": "Решений пока не записано.",
  "settings.requestDecisionsPolicySaid": "Правила сказали {{outcome}}.",
  "settings.requestDecisionNoVotes": "Ни одно правило не проголосовало.",
  "settings.requestDecisionOtherRules": "Другие проверенные правила: {{count}}",
  "settings.requestDecisionHeld": "удержано",
  "settings.requestTemplateGallery": "Готовые правила",
  "settings.requestTemplateGalleryTagNote":
    "Шаблону, который выдаёт тег, нужен этот тег в «Настройки › Теги»; неопределённые теги отбрасываются при решении по запросу.",
  "settings.requestTemplateApply": "Загрузить в редактор",
  "settings.requestTemplatePersonTargetedBadge": "Называет людей",
  "settings.requestTemplateNamedRequestersTitle":
    "Названные пользователи, семейный рейтинг",
  "settings.requestTemplateNamedRequestersDescription":
    "Одобряет запросы трёх названных людей, когда возрастной рейтинг семейный, и помечает самые семейные из них. Имена — заглушки: замените их через выбор учётных записей перед сохранением.",
  "settings.requestTemplateShortLeaseTitle":
    "Короткое хранение для одного человека",
  "settings.requestTemplateShortLeaseDescription":
    "Одобряет запросы одного названного человека, когда он просит хранить медиа не больше двух недель. Запрос «хранить вечно» не содержит числа дней, поэтому здесь не одобряется.",
  "settings.requestTemplateLowResolutionTitle": "Запросы с низким разрешением",
  "settings.requestTemplateLowResolutionDescription":
    "Одобряет запросы одного названного человека, когда выбранный им профиль качества ограничен 720p или ниже.",
  "settings.requestTemplateDenyAdultTitle": "Отклонять контент для взрослых",
  "settings.requestTemplateDenyAdultDescription":
    "Отклоняет любой запрос на медиа, помеченное в метаданных как контент для взрослых, и записывает причину. Никого не называет, поэтому применяется ко всем.",
  "settings.requestTemplateMonthlyQuotaTitle": "Месячная квота одобрений",
  "settings.requestTemplateMonthlyQuotaDescription":
    "Отправляет запрос на рассмотрение, когда у запросившего уже пять одобрений за последние тридцать дней. Никогда не отклоняет — просит человека посмотреть.",
  "settings.requestTemplateHoldApprovalListsTitle":
    "Удерживать запросы из списков участников с политикой «Одобрение»",
  "settings.requestTemplateHoldApprovalListsDescription":
    "Отправляет запрос из списка на рассмотрение, когда у владельца списка политика списков «Одобрение». Ручные запросы не затрагиваются.",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "Отклонять запросы из личных списков выше 1080p",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "Отклоняет запрос из личного списка участника, когда его профиль качества выше 1080p. Публичные списки и ручные запросы не затрагиваются.",
  "settings.refReqTitle": "Справочник входных данных запросов",
  "settings.refReqIntro":
    "Правило запроса читает один документ, описывающий запрос, того, кто его сделал, целевую библиотеку и то, что Scryer знает о медиа. Факты — это обычные значения. Факт, который Scryer не смог наблюдать, просто отсутствует, и правило, читающее отсутствующий факт, удерживает запрос для человека, а не гадает — эту защиту вы никогда не пишете сами.",
  "settings.refReqOutputTitle": "Что определяет правило запроса",
  "settings.refReqOutputIntro":
    "Правило должно определять голос, значение, меняющее одобрение, или add_tags; правило без всего этого отклоняется при сохранении. Головы со значением присваивают простой литерал через :=.",
  "settings.refReqOutputApprove":
    "approve — запрос можно удовлетворить без участия человека.",
  "settings.refReqOutputDeny":
    "deny — запрос отклоняется. Между правилами отказ перевешивает любой другой голос; внутри одного правила manual имеет приоритет над deny.",
  "settings.refReqOutputManual":
    "manual — запрос уходит к человеку, если другое правило его не отклонит. Правило, завершившееся ошибкой или отложенное, считается как manual.",
  "settings.refReqOutputTags":
    'add_tags := ["…"] — теги для тайтла, применяются только при одобрении.',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "Имя профиля" — одобрить с этим профилем качества вместо запрошенного.',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 — одобрить с этим сроком хранения. 0 — хранить вечно; иначе от 1 до 3650 дней.",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" — одобрить с этим отслеживанием: MONITORED или UNMONITORED для фильмов; FUTURE_EPISODES, MISSING_AND_FUTURE_EPISODES, ALL_EPISODES, PILOT, ALL_SEASON_PILOTS или NONE для сериалов и аниме.',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] — одобрить с отслеживанием только этих сезонов, для сериалов и аниме. Заменяет запрошенное отслеживание и не сочетается с set_monitor.",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] и set_preferred_audio_languages := ["jpn", "eng"] — заменяют запрошенные списки языков аудио.',
  "settings.refReqOutputNotify": 'notify := "…" — отправить это уведомление.',
  "settings.refReqOutputShapingOutcome":
    "Автоматически одобренный запрос получает эти значения. Для запроса на рассмотрении они показываются одобряющему как предложения, а у отклонённого остаются только в трассировке. Если два правила задают разные значения одного и того же, запрос уходит на рассмотрение.",
  "settings.refReqOutputNoSchedule":
    "У правил запросов нет расписания: они выполняются для каждого запроса и при предварительной проверке запрашивающего.",
  "settings.refReqOutputReasons":
    'reasons contains "…" — устойчивые коды, которые видит запросивший.',
  "settings.refReqOutputNoPackage":
    "Не пишите строки package и import. Scryer добавляет их сам и убирает обратно, когда передаёт сопоставитель в этот редактор.",
  "search.keepFor": "Хранить",
  "search.keepForForever": "Вечно",
  "search.keepForDays": "{{count}} дней",
  "search.keepForCustom": "Указать число дней…",
  "search.keepForCustomLabel": "Дней хранения",
  "search.keepForHelp":
    "Сколько Scryer будет хранить это медиа для вас. Когда срок истечёт, правило жизненного цикла может его удалить; вечное хранение не истекает.",
  "requests.preflightAutoApprove": "Это будет одобрено автоматически",
  "requests.preflightManualReview": "Это требует одобрения",
  "requests.preflightDeny": "Это было бы отклонено: {{reasons}}",
  "requests.preflightTags": "Будут добавлены метки: {{tags}}.",
  "requests.shapingTitle": "Одобрение было бы изменено на",
  "requests.shapingSetBy": "задано правилом {{rule}}",
  "requests.shapingConflict":
    "{{head}}: правила задали разные значения, решает человек",
  "requests.shapingSuggested": "Предложено правилом {{rule}}",
  "requests.shapingLeaseDays": "Дней: {{count}}",
  "requests.shapingSeasons": "Сезоны {{seasons}}",
  "requests.fallbackShapingConflict":
    "Правила задали разные значения одного и того же, поэтому решает человек.",
  "requests.fallbackShapingInvalid":
    "Правила одобрили бы запрос, но заданное ими значение к нему неприменимо, поэтому решает человек.",
  "requests.fallbackReportConflict":
    "Правила отчётов расходятся во мнении, поэтому решает человек.",
  "settings.refReqSectionReport":
    "— Отчёт о плохом файле, который решает правило отчётов; отсутствует для запроса медиа",
  "settings.refReqReportReason":
    "corrupted, wrong_content, wrong_language, audio_out_of_sync, poor_quality или other",
  "settings.refReqReportRemediation":
    "Что просил автор отчёта: mark_bad или recycle_and_search",
  "settings.refReqReportProvenance":
    "grabbed, если файл получен из известного захвата, иначе unknown",
  "settings.refReqReportHasDetails": "Описал ли автор отчёта проблему",
  "settings.refReqReportTitleId": "Тайтл файла из отчёта",
  "settings.refReqReportMediaFileId": "Файл из отчёта; пути не раскрываются",
  "settings.refReqReportAffectedEpisodeIds": "Эпизоды, которые содержит файл",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "Связи сериала с фильмом, которые обслуживает файл",
  "settings.refReqSectionReportFacts":
    "— Что Scryer знает об авторе отчёта и медиа",
  "settings.refReqSectionReportObservations":
    "— Известен ли каждый факт отчёта",
  "settings.refReqReportFactsReporterRequestedMedia":
    "Истина, если одобренный запрос автора отчёта создал тайтл и охватил медиа из отчёта",
  "settings.refReqReportFactsReporterRequestedMediaValue":
    "Значение факта, когда оно известно",
  "settings.requestPreviewReportReview":
    "Этот пример отчёта ушёл бы на проверку.",
  "settings.requestPreviewReportReject": "Этот пример отчёта был бы отклонён.",
  "settings.requestPreviewReportMarkBad":
    "Этот пример отчёта пометил бы файл плохим. Запрошенные удаление и поиск всё равно ждали бы оператора.",
  "requests.preflightReason": "Причина: {{reason}}.",
  "requests.preflightMetadataPartial":
    "Scryer не смог прочитать всё об этом тайтле, поэтому решение примет человек.",
  "requests.leaseForever": "Хранится вечно",
  "requests.leaseRequested": "Запрошено {{count}} дней",
  "requests.leaseDormant": "{{count}} дней с первого импорта",
  "requests.leaseActive": "Хранится до {{date}}",
  "requests.leaseExpired": "Срок хранения истёк",
  "requests.leaseReleased": "Хранение снято",
  "requests.decisionTitle": "Как это было решено",
  "requests.decisionPolicySaid":
    "Правила сказали {{outcome}}; запрос решило что-то другое.",
  "requests.decisionVotes": "Голоса правил",
  "requests.decisionNothingToShow":
    "Ни одно правило ничего не сказало об этом запросе.",
  "requests.decisionOutcomeAutoApprove": "Одобрено правилом",
  "requests.decisionOutcomeManualReview": "Отправлено на рассмотрение",
  "requests.decisionOutcomeDeny": "Отклонено правилом",
  "requests.denyReason": "Отклонено, потому что: {{reasons}}",
  "requests.policyTagsLabel": "Будут метки",
  "requests.voteApprove": "одобрить",
  "requests.voteDeny": "отклонить",
  "requests.voteManual": "рассмотреть",
  "requests.voteAbstain": "воздержался",
  "requests.voteNone": "нет голоса",
  "requests.voteFailed": "не выполнилось",
  "requests.fallbackRuleManual":
    "Правило попросило человека посмотреть на это.",
  "requests.fallbackHeld":
    "Правило не смогло решить, потому что что-то из читаемого им неизвестно.",
  "requests.fallbackError":
    "Правило не выполнилось, поэтому запрос ушёл к человеку.",
  "requests.fallbackErrorRules":
    "Не выполнились правила: {{rules}}. Запрос ушёл к человеку.",
  "requests.fallbackNoRuleMatched":
    "Ни одно правило не подошло к этому запросу.",
  "requests.approvedLease": "Хранить",
  "requests.approvedLeaseKeepForever": "Вечно, как и просили",
  "requests.approvedLeaseKeepRequested": "{{count}} дней, как и просили",
  "requests.approvedAudioLanguages": "Языки аудио",
  "requests.approvedTags": "Метки",
  "requests.approvedTagsHelp":
    "Применяются к тайтлу при одобрении. Заполнены тем, что выдали правила; добавляйте и убирайте любой тег, определённый администратором в «Настройки › Теги».",
  "requests.approvedTagsNone": "Теги не будут применены.",
  "requests.claimsShow": "Хранение",
  "requests.claimsHide": "Скрыть хранение",
  "requests.claimsEmpty": "Этот тайтл ничем не удерживается.",
  "requests.claimExpiresAt": "Удерживается до {{date}}",
  "requests.claimDurationDays": "{{count}} дней, начиная с первого импорта",
  "requests.claimReleasedReason": "Снято: {{reason}}",
  "requests.claimStateDormant": "Ожидает импорта",
  "requests.claimStateActive": "Удерживает",
  "requests.claimStateExpired": "Истекло",
  "requests.claimStateReleased": "Снято",
  "requests.claimStateConverted": "Заменено",
  "requests.claimExtend": "Продлить",
  "requests.claimExtendTitle": "Продлить это удержание",
  "requests.claimExtendUntil": "Удерживать до",
  "requests.claimMakePermanent": "Хранить постоянно",
  "requests.claimRelease": "Снять",
  "requests.claimReleaseTitle": "Снять это удержание",
  "requests.claimReleaseReason": "Причина",
  "requests.claimReleaseReasonPlaceholder": "Почему это удержание снимается",
  "requests.claimReleaseReasonHelp":
    "Причина обязательна; она записывается вместе с удержанием.",
  "status.requestApprovedClaimFailed":
    "{{name}} одобрено, но ничем не удерживается: {{error}}",
  "status.claimExtended": "Удержание продлено.",
  "status.claimMadePermanent": "Тайтл теперь удерживается постоянно.",
  "status.claimReleased": "Удержание снято.",
  "settings.refReqSectionInput": "— Запрос, по которому принимается решение",
  "settings.refReqInputSchemaVersion":
    "Версия формы этого документа; меняется только при добавлении полей",
  "settings.refReqInputEvaluationTime":
    "Отметка времени RFC3339, когда запрос был оценён",
  "settings.refReqSectionNow":
    "— Часы на момент оценки, для правил, зависящих от времени поступления запроса",
  "settings.refReqNowWeekday":
    "День недели по UTC, строчными буквами и по-английски (monday … sunday)",
  "settings.refReqNowHourUtc": "Час суток по UTC, от 0 до 23",
  "settings.refReqSectionRequester":
    "— Человек, сделавший запрос. Сопоставителю, читающему любое из этих полей, для сохранения нужны права управления разрешениями",
  "settings.refReqRequesterUserId": "Идентификатор запросившей учётной записи",
  "settings.refReqRequesterUsername":
    "Имя пользователя запросившей учётной записи",
  "settings.refReqRequesterAccountKind":
    "Как была создана учётная запись: local или external_auto_provisioned для учётной записи, созданной при первом входе через поставщика удостоверений",
  "settings.refReqRequesterAppPermissions":
    "Общие права приложения, которыми обладает учётная запись",
  "settings.refReqRequesterLibraryPermissions":
    "Права учётной записи в библиотеке, из которой делается запрос",
  "settings.refReqRequesterLinkedProviders":
    "Медиасерверы и поставщики учётных данных, привязанные к учётной записи",
  "settings.refReqRequesterCreatedAt":
    "Когда создана учётная запись; отсутствует у записей, созданных до того, как Scryer начал это записывать",
  "settings.refReqRequesterLastLoginAt":
    "Когда учётная запись входила в последний раз; отсутствует, если у Scryer нет записи о входе",
  "settings.refReqRequesterAccountAgeDays":
    "Целых дней с создания учётной записи; отсутствует, если неизвестно время создания",
  "settings.refReqSectionLibrary": "— Библиотека, в которую направлен запрос",
  "settings.refReqLibraryId": "Идентификатор библиотеки",
  "settings.refReqLibraryName": "Название библиотеки",
  "settings.refReqLibraryFacet":
    "Вид медиа в библиотеке (movie, series или anime)",
  "settings.refReqLibraryIsDefault":
    "Истина, когда это библиотека по умолчанию для своего вида",
  "settings.refReqSectionRequest": "— Что было запрошено",
  "settings.refReqRequestOrigin":
    "Откуда пришёл запрос (например, из диалога поиска)",
  "settings.refReqRequestTitle": "Название на момент запроса",
  "settings.refReqRequestYear": "Год выпуска, если поставщик его знал",
  "settings.refReqRequestExternalIds":
    "Идентификаторы поставщиков; см. input.request.external_ids ниже",
  "settings.refReqRequestQualityProfileId":
    "Идентификатор профиля качества, выбранного запросившим",
  "settings.refReqRequestQualityProfileName": "Название этого профиля",
  "settings.refReqRequestMonitorType":
    "Отслеживание, которое запросил пользователь, в нижнем регистре, без пробелов, дефисов и подчёркиваний (например, allepisodes)",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "Сколько сезонов названо в расширенном выборе отслеживания",
  "settings.refReqRequestMonitorSelectionSeasons":
    "Номера сезонов из расширенного выбора отслеживания, по возрастанию; null, если выбора нет",
  "settings.refReqRequestLeaseForever":
    "Истина, когда запросивший попросил хранить медиа вечно",
  "settings.refReqRequestLeaseDays":
    "Сколько дней запросивший просил хранить медиа; null, когда он попросил хранить вечно",
  "settings.refReqRequestRequiredAudioLanguages":
    "Языки аудио, которые, по словам запросившего, должны быть у тайтла. null оставляет выбор библиотеке; пустой список означает отсутствие требования",
  "settings.refReqRequestPreferredAudioLanguages":
    "Предпочитаемые запросившим языки аудио по порядку. null оставляет выбор библиотеке",
  "settings.refReqSectionExternalIds":
    "— Идентификаторы поставщиков в input.request.external_ids",
  "settings.refReqExternalIdsTmdb":
    "Идентификатор TMDB, если он был у поставщика",
  "settings.refReqExternalIdsImdb":
    "Идентификатор IMDb, если он был у поставщика",
  "settings.refReqExternalIdsTvdb":
    "Идентификатор TVDB, если он был у поставщика",
  "settings.refReqSectionFacts":
    "— Что Scryer знает о медиа и об истории этого пользователя. Факт, который Scryer не смог наблюдать, отсутствует, и чтение отсутствующего факта удерживает запрос для человека",
  "settings.refReqFactsAgeRating":
    "Минимальный возраст, подразумеваемый возрастным рейтингом",
  "settings.refReqFactsCertifications":
    "Все возрастные рейтинги из метаданных; см. input.facts.certifications[] ниже",
  "settings.refReqFactsCertificationLabel":
    "Американский возрастной рейтинг (например, G, PG, PG-13, R)",
  "settings.refReqFactsCertificationRank":
    "Этот рейтинг числом, от меньшего к большему, чтобы правила могли сравнивать, а не перечислять метки",
  "settings.refReqFactsCommonsenseRecommended":
    "Рекомендует ли Common Sense Media тайтл для его возрастной категории",
  "settings.refReqFactsGenres": "Названия жанров тайтла",
  "settings.refReqFactsCanonicalTagKeys":
    "Канонические ключи меток Scryer для тайтла",
  "settings.refReqFactsThemes": "Названия тем тайтла",
  "settings.refReqFactsIsAdult":
    "Помечен ли тайтл в метаданных как контент для взрослых",
  "settings.refReqFactsRating": "Сводная оценка из метаданных",
  "settings.refReqFactsRatingsBySource":
    "Те же оценки по источникам, которые их выставили",
  "settings.refReqFactsTmdbVoteAverage": "Средняя оценка TMDB",
  "settings.refReqFactsTmdbVoteCount":
    "Из скольких голосов складывается эта средняя оценка",
  "settings.refReqFactsPopularity": "Показатель популярности у поставщика",
  "settings.refReqFactsRuntimeMinutes": "Длительность в минутах",
  "settings.refReqFactsOriginalLanguage": "Код языка оригинала",
  "settings.refReqFactsCountry": "Страна производства",
  "settings.refReqFactsNetwork": "Телесеть, которая его показывала",
  "settings.refReqFactsStudio": "Студия, которая его сняла",
  "settings.refReqFactsContentStatus":
    "Статус контента у поставщика (например, Continuing, Ended)",
  "settings.refReqFactsReleaseDate": "Дата выхода, для фильмов",
  "settings.refReqFactsFirstAired": "Дата первого показа, для сериалов",
  "settings.refReqFactsReleaseAgeDays":
    "Сколько дней назад состоялся выход или первый показ",
  "settings.refReqFactsAwardCount": "Сколько наград записано в метаданных",
  "settings.refReqFactsQualityProfileTiers":
    "Названия уровней в профиле качества, выбранном запросившим",
  "settings.refReqFactsQualityProfileMaxResolution":
    "Наибольшее вертикальное разрешение, разрешённое профилем, в пикселях",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "Продолжает ли профиль улучшать релиз после первой загрузки",
  "settings.refReqFactsExistsInLibraryIds":
    "Библиотеки, в которых этот тайтл уже есть",
  "settings.refReqFactsPreviousRequestCount":
    "Сколько раз кто-либо уже запрашивал этот тайтл",
  "settings.refReqFactsPreviouslyDenied":
    "Был ли один из тех прежних запросов отклонён",
  "settings.refReqFactsPreviouslyApproved":
    "Был ли один из тех прежних запросов одобрен",
  "settings.refReqFactsPendingRequestCount":
    "Сколько запросов этого пользователя всё ещё ждут решения",
  "settings.refReqFactsApprovedLast30d":
    "Сколько запросов этого пользователя одобрено за последние тридцать дней",
  "settings.refReqFactsDeniedLast30d":
    "Сколько отклонено за последние тридцать дней",
  "settings.refReqFactsTotalApproved":
    "Сколько запросов этого пользователя было одобрено за всё время",
  "settings.refReqFactsActiveLeaseCount":
    "На сколько тайтлов у этого пользователя сейчас действует хранение",
  "settings.refReqFactsDaysSinceLastRequest":
    "Сколько дней прошло с прошлого запроса этого пользователя",
  "settings.refReqFactsLibraryTitleCount":
    "Сколько тайтлов в целевой библиотеке",
  "settings.refReqFactsSeasonCount": "Сколько сезонов у сериала, для сериалов",
  "settings.refReqFactsEpisodeCount":
    "Сколько обычных эпизодов у сериала, для сериалов",
  "settings.refReqFactsAiredEpisodeCount":
    "Сколько из этих эпизодов вышло к дню оценки",
  "settings.refReqFactsUnairedEpisodeCount":
    "Сколько из этих эпизодов ещё не вышло",
  "settings.refReqFactsNextEpisodeAirDate": "Когда выходит следующий эпизод",
  "settings.refReqFactsTheatricalReleaseDate":
    "Дата выхода в кинотеатрах, для фильмов",
  "settings.refReqFactsDigitalReleaseDate":
    "Дата цифрового выпуска, для фильмов",
  "settings.refReqFactsPhysicalReleaseDate":
    "Дата выпуска на носителе, для фильмов",
  "settings.refReqFactsHomeReleaseAvailable":
    "Вышел ли фильм в цифре или на носителе",
  "settings.refReqFactsDaysUntilRelease": "Дней до первого выхода фильма",
  "settings.refReqFactsOtherRequesterCount":
    "Сколько других участников запрашивали этот тайтл",
  "settings.refReqFactsPendingByOtherRequester":
    "Ждёт ли запрос другого участника на этот тайтл",
  "settings.refReqFactsOnRequesterWatchlist":
    "Есть ли тайтл в собственном списке «смотреть позже» пользователя",
  "settings.refReqFactsRequesterWatchlistDays":
    "Как давно тайтл в списке «смотреть позже» пользователя",
  "settings.refReqFactsListExcluded": "Попадает ли тайтл под исключение списка",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "Сколько тайтлов запросы этого пользователя добавили в целевую библиотеку",
  "settings.refReqFactsStorageRootId":
    "Корневая папка, в которую попадёт тайтл",
  "settings.refReqFactsStorageAvailableBytes":
    "Свободное место в этом корне, в байтах",
  "settings.refReqFactsStorageTotalBytes":
    "Полный размер файловой системы корня, в байтах",
  "settings.refReqFactsStorageAvailablePercent":
    "Свободное место в этом корне, в процентах",
  "settings.refReqSectionCertifications":
    "— По одной записи на каждый рейтинг в input.facts.certifications",
  "settings.refReqCertCountry": "Страна, в которой выдан рейтинг",
  "settings.refReqCertValue": "Сам рейтинг (например, PG-13)",
  "settings.refReqCertSource": "Откуда получен рейтинг",
  "settings.refReqSectionObservations":
    "— Те же факты в виде полных конвертов, для правил, которым нужно отличать «отсутствует» от «неизвестно» или прочитать причину. Чтение факта здесь отключает для него автоматическое удержание: вы берёте на себя ответственность за трёхзначный ответ.",
  "settings.refReqObsStatus":
    "known, absent или unknown. absent означает, что источник ответил и значения нет; unknown — что Scryer не смог выяснить. Проверяйте это перед чтением value: неизвестный факт никогда не превращается в false, 0 или пустую строку.",
  "settings.refReqObsObservedAt":
    "Когда значение было получено, если источник записал время",
  "settings.refReqObsReason":
    "Устойчивый машинный код, объясняющий, почему факт неизвестен или почему у отсутствующего факта нет значения",
  "settings.refReqSectionObsCertifications":
    "— По одной записи на каждый рейтинг в input.observations.certifications.value",
  "settings.refReqFactsAgeRatingValue":
    "Минимальный возраст по рейтингу; absent с причиной no_age_rating, когда метаданные его не указывают",
  "settings.refReqFactsCertificationsValue":
    "По одной записи на рейтинг; см. input.observations.certifications.value[] ниже",
  "settings.refReqFactsCertificationLabelValue":
    "Американский возрастной рейтинг; absent, когда американского рейтинга в метаданных нет",
  "settings.refReqFactsCertificationRankValue":
    "Этот рейтинг числом, от меньшего к большему; absent, когда Scryer не ранжирует такую метку",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "Истина, когда Common Sense Media рекомендует тайтл для его возрастной категории",
  "settings.refReqFactsGenresValue":
    "Названия жанров без повторов; пустой список, когда метаданные их не называют",
  "settings.refReqFactsCanonicalTagKeysValue":
    "Канонические ключи меток без повторов",
  "settings.refReqFactsThemesValue": "Названия тем без повторов",
  "settings.refReqFactsIsAdultValue":
    "Истина, когда метаданные помечают тайтл как контент для взрослых",
  "settings.refReqFactsRatingValue": "Сводная оценка числом",
  "settings.refReqFactsRatingsBySourceValue":
    "Объект с ключами по названию источника, значение — оценка этого источника",
  "settings.refReqFactsTmdbVoteAverageValue": "Средняя оценка TMDB числом",
  "settings.refReqFactsTmdbVoteCountValue":
    "Из скольких голосов складывается эта средняя оценка",
  "settings.refReqFactsPopularityValue": "Показатель популярности числом",
  "settings.refReqFactsRuntimeMinutesValue": "Длительность в целых минутах",
  "settings.refReqFactsOriginalLanguageValue": "Язык оригинала в виде кода",
  "settings.refReqFactsCountryValue": "Страна производства",
  "settings.refReqFactsNetworkValue": "Название телесети",
  "settings.refReqFactsStudioValue": "Название студии",
  "settings.refReqFactsContentStatusValue":
    "Строка статуса контента у поставщика",
  "settings.refReqFactsReleaseDateValue":
    "Дата выхода в том виде, в каком её сообщает источник, в формате RFC3339 или YYYY-MM-DD",
  "settings.refReqFactsFirstAiredValue":
    "Дата первого показа в том виде, в каком её сообщает источник, в формате RFC3339 или YYYY-MM-DD",
  "settings.refReqFactsReleaseAgeDaysValue":
    "Целых дней с выхода или первого показа",
  "settings.refReqFactsAwardCountValue":
    "Число записанных наград; подтверждённый ноль, когда наград нет",
  "settings.refReqFactsAwards":
    "Все награды, полученные тайтлом; см. input.facts.awards[] ниже",
  "settings.refReqFactsAwardsValue":
    "По одной записи на каждую полученную награду; известный пустой список, если наград нет. См. input.observations.awards.value[] ниже",
  "settings.refReqSectionAwards":
    "— По одной записи на каждую награду в input.facts.awards",
  "settings.refReqSectionObsAwards":
    "— По одной записи на каждую награду в input.observations.awards.value",
  "settings.refReqAwardName": "Название награды",
  "settings.refReqAwardId":
    "Идентификатор награды в Wikidata (например, Q102427)",
  "settings.refReqAwardYear": "Год получения награды, если известен",
  "settings.refReqAwardRecipient":
    "Кто получил награду: сам тайтл или человек, получивший её за этот тайтл",
  "settings.refReqAwardRecipientId": "Идентификатор получателя в Wikidata",
  "settings.refReqAwardGivenTo":
    "work, если награду получил тайтл, person, если её получил человек за этот тайтл",
  "settings.refReqFactsQualityProfileTiersValue":
    "Названия уровней выбранного профиля в порядке профиля",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "Наибольшее вертикальное разрешение профиля в пикселях",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "Истина, когда профиль продолжает улучшать релиз после первой загрузки",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "Идентификаторы библиотек, в которых тайтл уже есть; пустой список, когда таких нет",
  "settings.refReqFactsPreviousRequestCountValue":
    "Число прежних запросов любых пользователей на этот тайтл",
  "settings.refReqFactsPreviouslyDeniedValue":
    "Истина, когда один из тех прежних запросов был отклонён",
  "settings.refReqFactsPreviouslyApprovedValue":
    "Истина, когда один из тех прежних запросов был одобрен",
  "settings.refReqFactsPendingRequestCountValue":
    "Число запросов этого пользователя, всё ещё ожидающих решения",
  "settings.refReqFactsApprovedLast30dValue":
    "Число одобренных за последние тридцать дней, отсчитывая от времени оценки",
  "settings.refReqFactsDeniedLast30dValue":
    "Число отклонённых за последние тридцать дней, отсчитывая от времени оценки",
  "settings.refReqFactsTotalApprovedValue":
    "Число когда-либо одобренных запросов этого пользователя",
  "settings.refReqFactsActiveLeaseCountValue":
    "Число тайтлов, на которые у пользователя сейчас есть хранение, включая ожидающие импорта",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "Целых дней с прошлого запроса пользователя; absent с причиной no_previous_request, когда это его первый запрос",
  "settings.refReqFactsLibraryTitleCountValue":
    "Число тайтлов в целевой библиотеке",
  "settings.refReqFactsSeasonCountValue":
    "Число сезонов; для фильма absent с причиной not_a_series, unknown с причиной metadata_unavailable, если в запросе нет структуры сериала",
  "settings.refReqFactsEpisodeCountValue":
    "Число обычных эпизодов; absent и unknown так же, как у season_count",
  "settings.refReqFactsAiredEpisodeCountValue":
    "Эпизоды, вышедшие к моменту запроса, плюс запланированные на день оценки или раньше",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count минус aired_episode_count, не меньше нуля",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "YYYY-MM-DD первого эпизода после дня оценки; absent с причиной no_scheduled_episode, если ничего не запланировано",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "YYYY-MM-DD; absent с причиной no_theatrical_release_date, если даты нет, с причиной not_a_movie для сериала; unknown с причиной not_yet_collected или metadata_unavailable, если даты не собраны",
  "settings.refReqFactsDigitalReleaseDateValue":
    "YYYY-MM-DD; absent с причиной no_digital_release_date, если даты нет; в остальном как theatrical_release_date",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "YYYY-MM-DD; absent с причиной no_physical_release_date, если даты нет; в остальном как theatrical_release_date",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "True, если цифровая или физическая дата не позже дня оценки",
  "settings.refReqFactsDaysUntilReleaseValue":
    "Целых дней до самой ранней известной даты; absent с причиной already_released после выхода или no_release_date, если дата неизвестна",
  "settings.refReqFactsOtherRequesterCountValue":
    "Число разных других пользователей; unknown с причиной catalog_unavailable, если Scryer не смог прочитать запросы",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "True, если запрос другого участника ещё ждёт решения; unknown как у other_requester_count",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "True, если тайтл есть в синхронизированном списке, привязанном пользователем; absent с причиной no_watchlist_linked, если списка нет; unknown с причиной watchlist_not_synced, watchlist_stale или list_store_unreadable, если спискам нельзя доверять",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "Целых дней с первого появления там; absent с причиной not_on_a_watchlist, если его там нет; в остальном как on_requester_watchlist",
  "settings.refReqFactsListExcludedValue":
    "True, если тайтл назван в исключении для всех списков или для списка этого запроса; unknown с причиной list_exclusions_unavailable, если их не удалось прочитать",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "Число тайтлов в целевой библиотеке, созданных по запросам пользователя; unknown с причиной requester_titles_unavailable, если их не удалось посчитать",
  "settings.refReqFactsStorageRootIdValue":
    "Идентификатор корня по умолчанию или первого корня библиотеки; unknown с причиной storage_root_unavailable, если корней нет",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Свободные байты при последнем замере корня, не старше десяти минут; observed_at указывает время. Unknown, никогда не ноль, с причиной storage_not_sampled, storage_sample_stale или storage_capacity_unavailable",
  "settings.refReqFactsStorageTotalBytesValue":
    "Всего байт из того же замера; unknown как у storage_available_bytes",
  "settings.refReqFactsStorageAvailablePercentValue":
    "Свободные байты, умноженные на 100 и делённые на общий размер, из того же замера; unknown как у storage_available_bytes",
  "move.dialogTitle": "Переместить тайтлы",
  "move.destinationLibrary": "Целевая библиотека",
  "move.destinationRoot": "Целевой корневой каталог",
  "move.destinationRootPlaceholder": "Выберите корневой каталог",
  "move.actionHeading": "Переместить в…",
  "move.actionDescription":
    "Переместить файлы этого тайтла в другой корневой каталог или в другую библиотеку.",
  "move.actionButton": "Переместить…",
  "move.kindRootHeading": "Переместить в другой корневой каталог",
  "move.kindLibraryHeading": "Переместить в другую библиотеку",
  "move.noOtherRoots":
    "В этой библиотеке нет другого корневого каталога для перемещения. Добавьте его в библиотеку или переместите тайтл в другую библиотеку.",
  "move.back": "Назад",
  "move.next": "Далее",
  "move.destinationNoSelection": "Тайтлы не выбраны.",
  "move.destinationMixedSourceLibraries":
    "Выбор охватывает несколько библиотек; перемещайте по одной библиотеке за раз.",
  "move.destinationCrossLibraryNotice":
    "Эти тайтлы покинут текущую библиотеку и станут частью библиотеки {{library}}.",
  "move.transferIntoLibrary": "Переносится в библиотеку {{library}}.",
  "move.sameNameWarning":
    "В библиотеке {{library}} уже есть тайтл с названием «{{title}}». Scryer никогда не объединяет по названию, поэтому после переноса останутся два тайтла с этим названием.",
  "move.ambiguousDestinationHelp":
    "Несколько тайтлов в библиотеке назначения имеют ту же идентификацию, что и этот, и Scryer не будет угадывать между ними. Сначала разберитесь с идентификацией в библиотеке назначения, затем переместите этот тайтл снова.",
  "move.ambiguousCandidateShared": "Общее: {{identities}}",
  "move.mergeStatement":
    "Объединяется с «{{title}}». Два тайтла становятся одним: идентификация этого тайтла поглощается, а настройки «{{title}}» имеют приоритет.",
  "move.mergeSummaryHeading": "Что делает это объединение",
  "move.mergeNoDetails": "Это объединение больше ничего не переносит.",
  "move.mergeBlockedHeading":
    "Объединение невозможно: эти записи нельзя перенести.",
  "move.mergeCarried":
    "Вместе с ним переходят медиафайлы ({{files}}) и записи истории ({{history}}).",
  "move.mergeDropped":
    "{{count}} прочая(-ие) запись(-и) объединяемого названия не переносятся и удаляются вместе с ним.",
  "move.mergeRoleChangesHeading":
    "Файлов, которые станут дополнительными копиями: {{demotions}}",
  "move.mergeRoleChangesHeadingPlain": "Роли файлов",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "У «{{title}}» уже есть основной файл для этих серий. Поступающие файлы сохраняются как дополнительные копии; ничего из имеющегося не заменяется.",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "У «{{title}}» уже есть основной файл. Поступающий файл сохраняется как дополнительная копия; ничего из имеющегося не заменяется.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "Другой файл из этого перемещения уже является основным для этих серий, поэтому эти сохраняются как дополнительные копии.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "Другой файл из этого перемещения уже является основным, поэтому этот сохраняется как дополнительная копия.",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "Эти файлы числятся здесь под двумя сериями, которые в месте назначения являются одной. Там каждый из них числится один раз.",
  "move.mergeRoleUnnamedFile": "файл {{id}}",
  "move.catalogOnlyFastPath":
    "У этих тайтлов нет файлов на диске, поэтому это переназначение только в каталоге: ничего не перемещается и режим выбирать не нужно.",
  "move.selectDestinationPrompt":
    "Выберите целевой корневой каталог, чтобы увидеть план.",
  "move.previewLoading": "Строим план…",
  "move.previewFailed": "Не удалось предпросмотреть перемещение.",
  "move.planChanged":
    "План изменился с момента предпросмотра. Проверьте новый план перед подтверждением.",
  "move.rePreview": "Предпросмотреть снова",
  "move.summaryTitles": "Тайтлы",
  "move.summaryFiles": "Файлы",
  "move.summarySize": "Общий размер",
  "move.sampledItems": "выборка",
  "move.blockedHeading": "{{count}} тайтлов пока нельзя переместить",
  "move.blockedHelp":
    "Снимите с них выбор, чтобы переместить остальные, или дождитесь завершения их работы.",
  "move.deselect": "Снять выбор",
  "move.deselectedCount": "{{count}} тайтлов исключено из этого перемещения.",
  "move.restoreSelection": "Восстановить выбор",
  "move.titleFileSummary": "{{files}} файлов · {{size}}",
  "move.freeSpaceRequired":
    "Требуется {{required}} в назначении; свободно {{available}}.",
  "move.freeSpaceUnknown": "неизвестно",
  "move.freeSpaceInsufficient": "В назначении недостаточно свободного места.",
  "move.startRefusedNoSpace":
    "В назначении недостаточно свободного места для этого перемещения. Освободите место или переместите меньше тайтлов и повторите попытку.",
  "move.freeSpaceNotProbed": "Не удалось измерить целевой том.",
  "move.freeSpaceRecycleOtherVolume":
    "Корзина находится на другом томе и требует {{required}}.",
  "move.typedConfirmationPrompt": "Введите фразу для подтверждения",
  "move.confirm": "Начать перемещение",
  "move.startFailed": "Не удалось начать перемещение.",
  "move.operationLoading": "Загрузка операции…",
  "move.operationLoadFailed": "Не удалось загрузить операцию.",
  "move.operationMissing": "Такой операции больше нет.",
  "move.operationProgress": "Тайтлы {{titles}} · Файлы {{files}} · {{bytes}}",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst":
    "{{from}} дедуплицирован по отношению к {{to}}",
  "move.cancelAction": "Отменить операцию",
  "move.cancelRequested":
    "Отмена запрошена; операция остановится на следующем тайтле.",
  "move.cancelNotPossible": "Эта операция уже завершена.",
  "move.cancelFailed": "Не удалось запросить отмену.",
  "move.cancelDraining": "Остановка на следующем тайтле",
  "move.resumeAction": "Возобновить",
  "move.resumeRequested":
    "Возобновление с последней проверенной контрольной точки.",
  "move.resumeNotPossible": "Эту операцию нельзя возобновить.",
  "move.resumeFailed": "Не удалось возобновить операцию.",
  "move.class.ROOT_MOVE": "Перемещение в целевой корневой каталог",
  "move.class.CROSS_LIBRARY_TRANSFER": "Перенос в другую библиотеку",
  "move.class.CATALOG_ONLY": "Только каталог (файлов на диске нет)",
  "move.class.NO_OP": "Уже в назначении",
  "move.class.NEEDS_RESOLUTION": "Требуется решение",
  "move.class.INCOMPATIBLE": "Туда переместить нельзя",
  "move.planKind.MOVE": "Перемещения",
  "move.planKind.RENAME": "Переименования",
  "move.planKind.MERGE": "Слияния",
  "move.planKind.DEDUP": "Возможно слияние с идентичными файлами",
  "move.planKind.CATALOG_CHANGE": "Изменения каталога",
  "move.planKind.ROLE_CHANGE": "Изменения роли",
  "move.planKind.NO_OP": "Без изменений",
  "move.planKind.BLOCKED": "Заблокировано",
  "move.planKind.UNMANAGED_CONTENT": "Неуправляемое содержимое",
  "move.planKind.WARNING": "Предупреждения",
  "move.operationState.QUEUED": "В очереди",
  "move.operationState.PREPARING": "Подготовка",
  "move.operationState.MOVING": "Перемещение",
  "move.operationState.VERIFYING": "Проверка",
  "move.operationState.RECONCILING": "Сверка",
  "move.operationState.CLEANING_UP": "Очистка",
  "move.operationState.COMPLETED": "Завершено",
  "move.operationState.COMPLETED_WITH_WARNINGS": "Завершено с предупреждениями",
  "move.operationState.CANCELED": "Отменено",
  "move.operationState.FAILED": "Не удалось",
  "move.checkpointState.PENDING": "Ожидание",
  "move.checkpointState.MOVING": "Перемещение",
  "move.checkpointState.VERIFYING": "Проверка",
  "move.checkpointState.RECONCILING": "Сверка",
  "move.checkpointState.CLEANING_UP": "Очистка",
  "move.checkpointState.COMPLETED": "Завершено",
  "move.checkpointState.COMPLETED_WITH_WARNINGS":
    "Завершено с предупреждениями",
  "move.checkpointState.SKIPPED": "Пропущено",
  "move.checkpointState.BLOCKED": "Заблокировано",
  "move.checkpointState.FAILED": "Не удалось",
  "move.operationType.FOLDER_REASSIGNMENT": "Переназначение папки",
  "move.operationType.ROOT_MOVE": "Перемещение корневого каталога",
  "move.operationType.ROOT_CHANGE": "Смена корневого каталога",
  "move.operationType.ROOT_CONSOLIDATION": "Объединение корневых каталогов",
  "move.operationType.CROSS_LIBRARY_TRANSFER": "Перенос между библиотеками",
  "move.toastPreparing": "Подготовка…",
  "move.toastTitlesProgress": "{{current}} / {{total}} тайтлов",
  "move.toastDoneSubtitle": "Перемещение завершено · {{count}} тайтлов",
  "move.toastWarningsSubtitle":
    "Завершено с предупреждениями · {{count}} тайтлов",
  "move.toastWarningsChip":
    "Некоторые тайтлы требуют проверки в разделе «Активность».",
  "move.toastFailedSubtitle": "Перемещение не удалось",
  "move.toastCanceledSubtitle": "Перемещение отменено",
  "move.startedHeading":
    "Перемещение началось. Следите за ним в разделе «Активность».",
  "move.viewInActivity": "Открыть в разделе «Активность»",
  "rootChange.rowAction": "Изменить корень",
  "rootChange.unavailableWhileUnsaved":
    "Сначала сохраните или отмените несохранённые изменения корней.",
  "rootChange.dialogTitle": "Изменить корень",
  "rootChange.dialogDescription":
    "Всё, что лежит в {path}, будет перемещено. Операция над всем корнем не может оставить ни одного тайтла.",
  "rootChange.destinationHeading": "Куда переезжает этот корень",
  "rootChange.destinationNewPath": "Новый путь",
  "rootChange.destinationNewPathHelp":
    "Корень сохраняет свою идентичность и привязки тайтлов; меняется только путь.",
  "rootChange.destinationExistingRoot": "Другой корень этой библиотеки",
  "rootChange.destinationExistingRootHelp":
    "Этот корень будет влит в выбранный, а его настройка выведена из обращения.",
  "rootChange.destinationNoOtherRoots":
    "В этой библиотеке нет другого корня, в который можно влить.",
  "rootChange.destinationPathPlaceholder": "/mnt/new-disk/movies",
  "rootChange.planChanged":
    "План изменился после предпросмотра. Постройте предпросмотр заново перед подтверждением.",
  "rootChange.previewFailed":
    "Не удалось построить предпросмотр этого изменения корня.",
  "rootChange.previewing": "Читаем весь корень.",
  "rootChange.preview": "Предпросмотр",
  "rootChange.confirm": "Запустить",
  "rootChange.startFailed": "Не удалось запустить это изменение корня.",
  "rootChange.startedHeading":
    "Изменение корня запущено. Следите за ним в разделе «Активность».",
  "rootChange.viewInActivity": "Открыть в разделе «Активность»",
  "rootChange.identityKeepsRoot":
    "Этот корень сохраняет свою идентичность и все {titles} привязок тайтлов.",
  "rootChange.identityKeepsDefault":
    "Он остаётся корнем по умолчанию для этой библиотеки.",
  "rootChange.identityLosesDefault":
    "Он больше не является корнем по умолчанию для этой библиотеки.",
  "rootChange.consolidationStatement":
    "Все {titles} тайтлов этого корня переезжают на выбранный вами корень.",
  "rootChange.consolidationRetiresConfiguration":
    "Настройка исходного корня выводится из обращения после того, как всё переехало и завершилась вся работа с корзиной.",
  "rootChange.defaultTransfers":
    "Корень назначения становится корнем по умолчанию для этой библиотеки, поэтому новый контент будет попадать туда.",
  "rootChange.defaultStays":
    "Корень по умолчанию для этой библиотеки не меняется.",
  "rootChange.accountingHeading": "Все тайтлы этого корня",
  "rootChange.accountingAssigned": "Привязано",
  "rootChange.accountingRelocating": "Переезжают",
  "rootChange.accountingCatalogOnly": "Только каталог",
  "rootChange.accountingBlocked": "Заблокировано",
  "rootChange.accountingDoesNotClose":
    "Значения не сходятся с итогом. Не подтверждайте этот план.",
  "rootChange.blockedTitlesHeading":
    "{count} тайтлов не могут войти в эту операцию.",
  "rootChange.blockedTitlesNoExclude":
    "Исправьте это перед запуском. Операция над всем корнем не может оставить ни одного тайтла.",
  "rootChange.groupsHeading": "Что делает это объединение",
  "rootChange.group.movingIntoUnusedFolders": "В свободные папки",
  "rootChange.group.mergingWithDestinationTitles": "Слияние",
  "rootChange.group.folderNameCollisions": "Имя папки занято",
  "rootChange.group.mediaCollisions": "Имя медиафайла занято",
  "rootChange.group.dedupEligibleFiles": "Возможно идентичны",
  "rootChange.group.companionCollisions": "Имя сопутствующего файла занято",
  "rootChange.group.untrackedSourceEntries": "Не отслеживается в источнике",
  "rootChange.renamedFoldersHeading": "Папки, которые меняют имя",
  "rootChange.renamedFoldersSampled": "Здесь показаны только первые папки.",
  "rootChange.contentHeading": "Что лежит на этом корне",
  "rootChange.contentManaged": "Отслеживаемые медиафайлы",
  "rootChange.contentCompanions": "Сопутствующие файлы",
  "rootChange.contentUnknown": "Необъяснённое",
  "rootChange.contentSampled": "Здесь показаны только первые записи.",
  "rootChange.unknownContentHelp":
    "{bytes} содержимого, которое ничем не отслеживается. Оно никогда не перемещается и не удаляется, поэтому старое расположение остаётся.",
  "rootChange.retirementHeading": "Старое расположение после операции",
  "rootChange.retirementEmptyDirectoriesOnly":
    "Удаляются только пустые каталоги: {count} шт.",
  "rootChange.retirementVerificationFirst":
    "Ничего не удаляется в источнике, пока копия в назначении не проверена.",
  "rootChange.retirementRetainedHeading":
    "Остаются вместе со своим содержимым:",
  "rootChange.retirementBlockedHeading":
    "Старое расположение сохраняется, пока не решено следующее:",
  "rootChange.retirementPermitted":
    "Ничто не мешает вывести старое расположение из обращения.",
  "rootChange.verificationStatement":
    "{files} файлов ({bytes}) полностью проверяются в назначении, прежде чем какой-либо источник попадёт в корзину.",
  "rootChange.insufficientSpace":
    "В назначении нет нужных для этого {required}.",
  "rootChange.typedConfirmationPrompt": "Введите фразу для подтверждения",
  "rootChange.reason.root_identity_retained":
    "Корень сохраняет свою идентичность; меняется только путь.",
  "rootChange.reason.catalog_only_root_change":
    "Отслеживаемых файлов нет, поэтому это переназначение только в каталоге.",
  "rootChange.reason.title_blocked_for_root_change":
    "Этот тайтл пока не может войти в изменение корня.",
  "rootChange.reason.unknown_root_content":
    "Содержимое на корне, которое не объясняется ни одним тайтлом.",
  "rootChange.reason.source_retirement_blocked":
    "Старое расположение пока нельзя вывести из обращения.",
  "rootChange.reason.file_outside_title_folder":
    "Отслеживаемый файл, лежащий вне папки своего тайтла.",
  "rootChange.reason.hardlinked_source":
    "У исходного файла есть другие жёсткие ссылки, которые не следуют за перемещением.",
  "rootChange.reason.roots_consolidated":
    "Все тайтлы этого корня переезжают на корень назначения.",
  "rootChange.reason.default_root_transferred":
    "Корень назначения становится корнем по умолчанию для этой библиотеки.",
  "rootChange.reason.moves_into_unused_folder":
    "Переезжает в папку, которую ничто не занимает.",
  "rootChange.reason.merges_with_destination_title":
    "Сливается с тайтлом назначения, с которым разделяет идентичность.",
  "rootChange.reason.folder_name_uniqued":
    "Имя папки занято в назначении, поэтому эта папка переименована.",
  "rootChange.reason.catalog_only_consolidation":
    "Отслеживаемых файлов нет, поэтому это переназначение только в каталоге.",
  "rootChange.reason.destination_folder_exists":
    "Папка назначения уже существует.",
  "rootChange.retirementBlocker.blocked_titles":
    "Некоторые тайтлы не могут войти в операцию.",
  "rootChange.retirementBlocker.unexplained_source_content":
    "Содержимое в источнике, которое ничем не объясняется.",
  "rootChange.refusal.root_change_path_not_absolute":
    "Укажите абсолютный путь.",
  "rootChange.refusal.root_change_paths_overlap":
    "Новый путь находится внутри старого или наоборот.",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "Этот корень является символической ссылкой. Сначала укажите на реальный каталог.",
  "rootChange.refusal.root_change_source_root_unavailable":
    "Этот корень сейчас недоступен для чтения, поэтому его содержимое нельзя спланировать.",
  "rootChange.refusal.root_change_destination_not_empty":
    "По новому пути уже есть содержимое. Выберите пустой или новый каталог.",
  "rootChange.refusal.root_change_destination_parent_missing":
    "Родительский каталог нового пути не существует.",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "Этот путь уже настроен как корень другой библиотеки.",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "Этот путь пересекается с пользовательской корзиной: он не должен содержать корзину или находиться внутри неё.",
  "rootChange.refusal.root_change_mode_not_supported":
    "Смена корня всегда перемещает файлы; вариант «файлы уже на месте» здесь не предлагается.",
  "rootChange.refusal.root_consolidation_path_not_absolute":
    "Укажите абсолютный путь.",
  "rootChange.refusal.root_consolidation_same_root":
    "Корень нельзя влить в самого себя.",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "Один из этих корней находится внутри другого.",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "Этот корень является символической ссылкой. Сначала укажите на реальный каталог.",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "Этот корень сейчас недоступен для чтения, поэтому его содержимое нельзя спланировать.",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "Корень назначения сейчас недоступен для чтения, поэтому нельзя учесть то, что в нём уже лежит.",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    "Объединение всегда перемещает файлы; вариант «файлы уже на месте» здесь не предлагается.",
  "indexerSearch.queryPlaceholder": "Искать релиз по всем индексаторам…",
  "indexerSearch.scope.indexers": "Индексаторы",
  "indexerSearch.scope.indexersAll": "Все ({{count}})",
  "indexerSearch.scope.indexersSome": "Выбрано: {{count}}",
  "indexerSearch.scope.indexersAllOption": "Все индексаторы",
  "indexerSearch.scope.categories": "Категории",
  "indexerSearch.advanced": "Дополнительно",
  "indexerSearch.advanced.minSize": "Мин. размер",
  "indexerSearch.advanced.maxSize": "Макс. размер",
  "indexerSearch.advanced.minSeeders": "Мин. сидов",
  "indexerSearch.advanced.maxAge": "Макс. возраст",
  "indexerSearch.advanced.limit": "Лимит результатов",
  "indexerSearch.unit.gib": "ГиБ",
  "indexerSearch.unit.days": "дней",
  "indexerSearch.unit.perIndexer": "на индексатор",
  "indexerSearch.saveSearch": "Сохранённые",
  "indexerSearch.saveCurrentSearch": "Сохранить текущий поиск",
  "indexerSearch.savedSearchesEmpty": "Сохранённых поисков пока нет.",
  "indexerSearch.health.releases": "Релизов: {{count}}",
  "indexerSearch.health.indexers": "Индексаторов: {{answered}}/{{total}}",
  "indexerSearch.health.elapsed": "{{seconds}} с",
  "indexerSearch.health.stillSearching": "Ещё ищут: {{count}} из {{total}}",
  "indexerSearch.health.failed": "ошибка",
  "indexerSearch.health.coolingDown": "пауза",
  "indexerSearch.health.skipped": "пропущен",
  "indexerSearch.skipReason.indexerDisabled": "Индексатор отключён",
  "indexerSearch.skipReason.temporarilyDisabled": "Временно отключён",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Временно отключён до {{time}}",
  "indexerSearch.skipReason.backedOff": "Пауза после недавних ошибок",
  "indexerSearch.skipReason.backedOffUntil": "Пауза до {{time}}",
  "indexerSearch.skipReason.noTextSearch": "Не поддерживает текстовый поиск",
  "indexerSearch.skipReason.queryBudget": "Превышен лимит запросов",
  "indexerSearch.skipReason.queryBudgetUntil":
    "Превышен лимит запросов до {{time}}",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "Превышен лимит запросов, повторный запрос через {{seconds}} с",
  "indexerSearch.queryBudget.partlySearched":
    "Опрошен частично: лимит запросов остановил оставшиеся запросы. Результаты отправленных запросов сохранены.",
  "indexerSearch.health.retryFailed": "Повторить неудачные",
  "indexerSearch.refine.title": "Уточнить",
  "indexerSearch.refine.reset": "Сбросить",
  "indexerSearch.facet.protocol": "Протокол",
  "indexerSearch.facet.resolution": "Разрешение",
  "indexerSearch.facet.source": "Источник",
  "indexerSearch.facet.videoCodec": "Видеокодек",
  "indexerSearch.facet.audioCodec": "Аудиокодек",
  "indexerSearch.facet.audioChannels": "Аудиоканалы",
  "indexerSearch.facet.audio": "Звук и HDR",
  "indexerSearch.facet.flags": "Метки",
  "indexerSearch.facet.indexer": "Индексатор",
  "indexerSearch.facet.size": "Размер",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} ГиБ",
  "indexerSearch.results.matched": "Показано: {{count}}",
  "indexerSearch.sort.label": "Сортировка",
  "indexerSearch.column.release": "Релиз",
  "indexerSearch.column.indexer": "Индексатор",
  "indexerSearch.column.size": "Размер",
  "indexerSearch.column.age": "Возраст",
  "indexerSearch.column.peers": "Пиры",
  "indexerSearch.row.select": "Выбрать релиз",
  "indexerSearch.row.grab": "Забрать",
  "indexerSearch.row.download": "Скачать файл",
  "indexerSearch.download.unavailable":
    "Этот релиз — магнет-ссылка, скачиваемого файла нет",
  "indexerSearch.row.expand": "Показать подробности",
  "indexerSearch.row.collapse": "Скрыть подробности",
  "indexerSearch.row.grabs": "Загрузок: {{count}}",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Подробности релиза",
  "indexerSearch.detail.publishDate": "Опубликовано",
  "indexerSearch.detail.releaseGroup": "Релиз-группа",
  "indexerSearch.detail.openOnIndexer": "Открыть в индексаторе",
  "indexerSearch.detail.notAvailable": "Не указано",
  "indexerSearch.age.hours": "{{count}} ч",
  "indexerSearch.age.days": "{{count}} дн",
  "indexerSearch.age.months": "{{count}} мес",
  "indexerSearch.age.years": "{{count}} г",
  "indexerSearch.footer.selected": "Выбрано: {{count}}",
  "indexerSearch.footer.grabSelected": "Забрать выбранные",
  "indexerSearch.footer.downloadSelected": "Скачать {{count}}",
  "indexerSearch.empty.prompt":
    "Введите запрос и выполните поиск по индексаторам.",
  "indexerSearch.empty.searching": "Идёт поиск по индексаторам…",
  "indexerSearch.empty.noResults": "Подходящих релизов нет.",
  "grabDialog.title.one": "Забрать релиз",
  "grabDialog.title.many": "Забрать релизов: {{count}}",
  "grabDialog.summary.mix": "МИКС",
  "grabDialog.summary.mixed": "Выбрано релизов: {{count}}",
  "grabDialog.assign.label": "Привязать к названию",
  "grabDialog.assign.placeholder": "Поиск по названиям библиотеки…",
  "grabDialog.assign.count": "{{shown}} из {{total}} названий",
  "grabDialog.assign.loading": "Поиск названий…",
  "grabDialog.assign.empty": "Подходящих названий в библиотеке нет.",
  "grabDialog.gap.missing": "не хватает: {{count}}",
  "grabDialog.gap.complete": "Полностью",
  "grabDialog.gap.wanted": "Требуется",
  "grabDialog.season": "Сезон",
  "grabDialog.episode": "Эпизод",
  "grabDialog.episodic.help":
    "Оставьте оба поля пустыми, и Scryer определит сезон и эпизод по имени релиза.",
  "grabDialog.episodic.incomplete":
    "Укажите сезон и эпизод вместе либо оставьте оба поля пустыми.",
  "grabDialog.client": "Клиент загрузки",
  "grabDialog.client.placeholder": "Выберите клиент загрузки",
  "grabDialog.client.none": "Нет ни одного включённого клиента загрузки.",
  "grabDialog.option.replace": "Заменить существующий файл этим релизом",
  "grabDialog.option.acknowledge":
    "Я понимаю, что этот релиз отклонён по причине {{codes}}",
  "grabDialog.conflict": "Для «{{name}}» уже идёт загрузка.",
  "grabDialog.status.unlinked": "«{{name}}» отправлен в {{client}}",
  "grabDialog.status.failed": "{{name}}: {{reason}}",
  "grabDialog.error.expired":
    "Этого релиза больше нет в активном поиске. Запустите поиск снова.",
  "grabDialog.error.additionalScope":
    "{{name}} охватывает больше одного эпизода, поэтому его нельзя поставить в очередь как дополнительный файл. Это возможно только для фильма или одного эпизода.",
  "settings.titleTags": "Теги",
  "settings.titleTagsExisting": "Заданные теги",
  "settings.titleTagsHelp":
    "Применить к тайтлу можно только теги, заданные здесь. Переименование переписывает каждый тайтл и профиль задержки, где он стоит; удаление убирает его со всех тайтлов.",
  "settings.titleTagsNone": "Теги ещё не заданы.",
  "settings.titleTagsLoadError": "Не удалось загрузить теги.",
  "settings.titleTagLabelLabel": "Метка",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp":
    "Сохраняется в нижнем регистре, лишние пробелы убираются. Не более 64 символов.",
  "settings.titleTagDescriptionLabel": "Описание",
  "settings.titleTagDescriptionPlaceholder":
    "Для чего нужен этот тег (необязательно)",
  "settings.titleTagTitleCount": "Тайтлы",
  "settings.titleTagCreate": "Задать тег",
  "settings.titleTagCreateNew": "Задать новый тег",
  "settings.titleTagEdit": "Изменить тег",
  "settings.titleTagSaved": "Тег сохранён.",
  "settings.titleTagSaveError": "Не удалось сохранить тег.",
  "settings.titleTagDeleteError": "Не удалось удалить тег.",
  "settings.titleTagDeleted": "{{label}} удалён с {{count}} тайтлов.",
  "settings.titleTagDeleteConfirmTitle": "Удалить тег",
  "settings.titleTagDeleteConfirm":
    "{{label}} стоит на {{count}} тайтлах. Удаление уберёт его со всех них и из любого профиля задержки, который по нему фильтрует. Правила, которые его называют, перестанут срабатывать.",
  "settings.titleTagLabelRequired": "Введите метку для тега.",
  "settings.titleTagLabelReserved":
    "Метка не может начинаться с scryer: — этот префикс зарезервирован для настроек, которые Scryer пишет сам.",
  "settings.titleTagLabelTooLong": "Метка не может быть длиннее 64 символов.",
  "settings.titleTagLabelInvalid":
    "Метка не может содержать управляющие символы.",
  "settings.titleTagRenameSummary":
    "Переименован в {{label}}. Переписано тайтлов: {{titles}}, фильмов сериала: {{seriesMovies}}, профилей задержки: {{delayProfiles}}.",
  "settings.titleTagRenameWarning":
    "Исходники правил никогда не переписываются, поэтому {{count}} ссылок в правилах всё ещё называют старую метку {{label}} и перестанут срабатывать: {{references}}.",
  "settings.titleTagReferenceLifecycleRuleSets":
    "наборы правил жизненного цикла: {{count}}",
  "settings.titleTagReferenceReleaseRuleSets":
    "наборы правил релизов: {{count}}",
  "settings.titleTagReferenceManagedTagFilters":
    "управляемые фильтры тегов: {{count}}",
  "settings.titleTagReferenceRequestRuleSets":
    "наборы правил запросов: {{count}}",
  "title.tagsLabel": "Теги",
  "title.tagsNone": "Тегов нет",
  "title.tagsAdd": "Добавить тег…",
  "title.tagsRemove": "Убрать {{label}}",
  "title.tagsEmptyRegistry":
    "Теги ещё не определены. Их задаёт администратор в «Настройки › Теги».",
  "title.bulkAddTags": "Добавить теги",
  "title.bulkAddedQualityProfiles":
    "Добавленные профили качества",
  "title.bulkQualityProfileSkipped":
    "Тайтлов без изменений: {{count}}. {{reason}}",
  "title.bulkQualityProfileSkippedOther":
    "Изменение к ним не относится.",
  "title.bulkRemoveTags": "Убрать теги",
  "title.catalogFilters.themes": "Темы",
  "title.catalogFilters.selectThemes": "Выберите темы...",
  "title.catalogFilters.userTags": "Теги",
  "title.catalogFilters.selectUserTags": "Выберите теги...",
  "settings.titleTagSeriesMovieCount": "Фильмы сериала",
  "settings.lifecycleActionAddTags": "Добавить теги",
  "settings.lifecycleActionRemoveTags": "Удалить теги",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "Помечено к удалению",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    "Внимание: этот шаблон удаляет тайтл и его файлы. Он применяется ко всем тайтлам с тегом «remove» после недели ожидания. Достаточно назначить тег вручную, чтобы запустить отсчёт; снятие тега в течение недели отменяет удаление. Сначала создайте тег «remove» в разделе «Настройки → Теги».",
  "settings.lifecycleTemplateFlagForReviewTitle": "Пометить для проверки",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "Назначает тег needs-review тайтлам, импортированным более года назад, чтобы человек решил, что с ними делать. Ничего не удаляется.",
  "mediaFile.allInfo": "Сведения",
  "mediaFile.noAnalysis":
    "Для этого файла ещё нет результатов встроенного анализа.",
  "mediaInfo.sectionFile": "Файл",
  "mediaInfo.sectionVideo": "Видео",
  "mediaInfo.sectionAudio": "Аудиодорожки",
  "mediaInfo.sectionSubtitles": "Дорожки субтитров",
  "mediaInfo.sectionCaptions": "Службы скрытых субтитров",
  "mediaInfo.sectionRelease": "Релиз",
  "mediaInfo.sectionChapters": "Главы",
  "mediaInfo.sectionAttachments": "Вложения",
  "mediaInfo.path": "Путь",
  "mediaInfo.size": "Размер",
  "mediaInfo.container": "Контейнер",
  "mediaInfo.duration": "Длительность",
  "mediaInfo.chapterCount": "Главы",
  "mediaInfo.scanStatus": "Состояние сканирования",
  "mediaInfo.role": "Назначение",
  "mediaInfo.added": "Добавлен",
  "mediaInfo.originalPath": "Исходный путь",
  "mediaInfo.releaseHash": "Хеш релиза",
  "mediaInfo.resolution": "Разрешение",
  "mediaInfo.videoCodec": "Кодек",
  "mediaInfo.profile": "Профиль",
  "mediaInfo.bitDepth": "Разрядность",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "Частота кадров",
  "mediaInfo.videoBitrate": "Битрейт видео",
  "mediaInfo.pixelFormat": "Формат пикселей",
  "mediaInfo.fieldOrder": "Порядок полей",
  "mediaInfo.aspectRatio": "Соотношение сторон",
  "mediaInfo.rotation": "Поворот",
  "mediaInfo.color": "Основные цвета / передаточная функция / матрица",
  "mediaInfo.contentLight": "Уровни яркости MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "Яркость мастеринг-дисплея",
  "mediaInfo.dolbyVision": "Профиль Dolby Vision",
  "mediaInfo.sceneName": "Имя релиза сцены",
  "mediaInfo.releaseGroup": "Релиз-группа",
  "mediaInfo.sourceType": "Источник",
  "mediaInfo.parsedResolution": "Определённое разрешение",
  "mediaInfo.parsedVideoCodec": "Определённый видеокодек",
  "mediaInfo.parsedAudioCodec": "Определённый аудиокодек",
  "mediaInfo.edition": "Издание",
  "mediaInfo.indexer": "Индексатор",
  "mediaInfo.grabbedTitle": "Выбранный для загрузки релиз",
  "mediaInfo.grabbedAt": "Добавлен на загрузку",
  "mediaInfo.acquisitionScore": "Оценка при выборе релиза",
  "mediaInfo.sectionReleaseListing": "Публикация релиза",
  "mediaInfo.listingPublishedAt": "Опубликован",
  "mediaInfo.listingAgeAtGrab": "Возраст при выборе релиза",
  "mediaInfo.listingAgeDays": "{{count}} дней",
  "mediaInfo.listingThumbsUp": "Голосов за",
  "mediaInfo.listingThumbsDown": "Голосов против",
  "mediaInfo.listingPasswordProtected": "Защищён паролем",
  "mediaInfo.listingIndexerLanguages": "Языки по данным индексатора",
  "mediaInfo.listingCapturedAt": "Сведения получены",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "Язык",
  "mediaInfo.colCodec": "Кодек",
  "mediaInfo.colProfile": "Профиль",
  "mediaInfo.colChannels": "Каналы",
  "mediaInfo.colBitrate": "Битрейт",
  "mediaInfo.colSampleRate": "Частота дискретизации",
  "mediaInfo.colSampleDepth": "Разрядность звука",
  "mediaInfo.colRoles": "Назначение",
  "mediaInfo.colName": "Имя",
  "mediaInfo.inferredLanguageFootnote":
    "Определено по названию дорожки, так как у дорожки нет поля языка.",
  "mediaInfo.colForced": "Принудительно",
  "mediaInfo.colDefault": "По умолчанию",
  "mediaInfo.colStart": "Начало",
  "mediaInfo.colEnd": "Конец",
  "mediaInfo.colTitle": "Название",
  "mediaInfo.colType": "Тип",
  "mediaInfo.colSize": "Размер",
  "mediaInfo.roleDefault": "По умолчанию",
  "mediaInfo.roleForced": "Принудительно",
  "mediaInfo.roleOriginal": "Оригинал",
  "nav.lists": "Списки",
  "lists.commandDescription":
    "Отслеживайте публичные списки и чарты и автоматически добавляйте их тайтлы.",
  "lists.tab.public": "Публичные списки",
  "lists.tab.exclusions": "Исключения",
  "lists.exclusions.commandDescription":
    "Тайтлы, которые не может добавить ни один список.",
  "lists.action.retry": "Повторить",
  "lists.action.syncAll": "Синхронизировать все",
  "lists.action.syncNow": "Синхронизировать сейчас",
  "lists.action.unfollow": "Перестать отслеживать",
  "lists.url.label": "Отслеживать список по URL",
  "lists.url.placeholder": "Вставьте URL списка или чарта",
  "lists.url.submit": "Проверить список",
  "lists.url.help": "Вставьте адрес списка от поддерживаемого провайдера.",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "Scryer не может отслеживать этот адрес. Поддерживаемые списки есть в каталоге провайдеров ниже.",
  "lists.followed.heading": "Отслеживаемые списки",
  "lists.followed.empty": "Публичные списки пока не отслеживаются.",
  "lists.followed.emptyManager":
    "Публичных списков пока нет. Вставьте URL выше или выберите список в каталоге ниже.",
  "lists.table.list": "Список",
  "lists.table.coverage": "Покрытие",
  "lists.table.mode": "Режим",
  "lists.table.lastSync": "Последняя синхронизация",
  "lists.table.neverSynced": "Ещё не синхронизирован",
  "lists.catalog.heading": "Обзор списков",
  "lists.catalog.providers": "Провайдеры списков",
  "lists.catalog.empty": "Провайдеры списков не установлены.",
  "lists.catalog.follow": "Отслеживать",
  "lists.catalog.every": "Синхронизация каждые {{interval}}",
  "lists.catalog.auth.memberAccount": "Аккаунт участника",
  "lists.catalog.auth.serverKey": "API-ключ сервера",
  "lists.interval.minutes": "{{count}} мин",
  "lists.interval.hours": "{{count}} ч",
  "lists.interval.days": "{{count}} дн.",
  "lists.kind.movie": "Фильмы",
  "lists.kind.series": "Сериалы",
  "lists.kind.anime": "Аниме",
  "lists.mode.add": "Добавить",
  "lists.mode.hold": "Отложить до одобрения",
  "lists.mode.request": "Запросить",
  "lists.mode.discover": "Показывать только в «Обзоре»",
  "lists.modeHelp.add":
    "Добавляет новые тайтлы с отслеживанием, выбранным для каждого типа. Отслеживаемые тайтлы ищутся, неотслеживаемые — нет.",
  "lists.modeHelp.hold":
    "Создаёт ожидающий запрос для каждого нового тайтла, чтобы его кто-то одобрил.",
  "lists.modeHelp.request": "Запрашивает новые тайтлы от имени участника.",
  "lists.modeHelp.discover": "Записывает тайтлы списка, ничего не добавляя.",
  "lists.mode.discoverUnavailable":
    "Станет доступно, когда списки появятся в «Обзоре».",
  "lists.onLeave.keep": "Оставить тайтл",
  "lists.onLeave.log": "Записать в журнал",
  "lists.onLeave.unmonitor": "Снять тайтл с отслеживания",
  "lists.onLeave.tag": "Пометить тайтл тегом",
  "lists.syncState.ok": "Синхронизирован",
  "lists.syncState.new": "Ещё не синхронизирован",
  "lists.syncState.fail": "Ошибка синхронизации",
  "lists.syncState.off": "Приостановлен",
  "lists.membershipState.inLibrary": "В библиотеке",
  "lists.membershipState.added": "Добавлен",
  "lists.membershipState.requested": "Запрошен",
  "lists.membershipState.held": "Ждёт одобрения",
  "lists.membershipState.rejected": "Отклонён",
  "lists.membershipState.filtered": "Отфильтрован",
  "lists.membershipState.excluded": "Исключён",
  "lists.membershipState.unresolved": "Нет совпадения",
  "lists.membershipState.blockedPermission": "Не разрешено",
  "lists.membershipState.discover": "Только «Обзор»",
  "lists.membershipState.pending": "Ожидает",
  "lists.runOutcome.succeeded": "Успешно",
  "lists.runOutcome.failed": "Ошибка",
  "lists.runOutcome.skipped": "Пропущено",
  "lists.counts.inLibrary": "В библиотеке",
  "lists.counts.added": "Добавлено",
  "lists.counts.requested": "Запрошено",
  "lists.counts.held": "Отложено",
  "lists.counts.filtered": "Отфильтровано",
  "lists.counts.excluded": "Исключено",
  "lists.counts.unresolved": "Нет совпадения",
  "lists.counts.empty": "Ещё ничего не синхронизировано",
  "lists.follow.title": "Отслеживать список",
  "lists.follow.editTitle": "Изменить список",
  "lists.follow.submit": "Отслеживать список",
  "lists.follow.sourceHeading": "Параметры списка",
  "lists.follow.order": "Порядок списка",
  "lists.follow.orderHint": "Названия читаются из списка в этом порядке.",
  "lists.follow.orderUnset": "Порядок по умолчанию",
  "lists.follow.order.rank": "Собственный рейтинг списка",
  "lists.follow.order.added": "Дата добавления",
  "lists.follow.order.released": "Дата выхода",
  "lists.follow.name": "Название",
  "lists.follow.kinds": "Включать",
  "lists.follow.modeHeading": "Когда появляется новый тайтл",
  "lists.follow.routesHeading": "Куда попадают тайтлы",
  "lists.follow.filtersHeading": "Фильтры",
  "lists.follow.syncHeading": "Синхронизация",
  "lists.follow.maxPerSync": "Не больше тайтлов за синхронизацию",
  "lists.follow.maxPerSyncPlaceholder": "Без ограничения",
  "lists.follow.onLeave": "Когда тайтл покидает список",
  "lists.follow.problem.name": "Укажите название списка.",
  "lists.follow.problem.kinds": "Включите хотя бы один тип тайтлов.",
  "lists.follow.problem.mode": "Выберите, что делать с новыми тайтлами.",
  "lists.follow.problem.route":
    "Выберите библиотеку для каждого включённого типа.",
  "lists.follow.problem.maxPerSync": "Лимит должен быть не меньше 1.",
  "lists.follow.problem.params": "Заполните обязательные параметры списка.",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary":
    "Вы не управляете ни одной библиотекой для этого типа тайтлов.",
  "lists.filter.rating": "Минимальный рейтинг",
  "lists.filter.ratingScale": "Источник рейтинга",
  "lists.filter.ratingPlaceholder": "Любой",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Год выхода",
  "lists.filter.yearFrom": "С",
  "lists.filter.yearTo": "По",
  "lists.filter.excludeGenres": "Пропускать жанры",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
  "lists.filter.languages": "Языки оригинала",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "Только вышедшие тайтлы",
  "lists.filter.releasedOnlyHelp":
    "Пропускает ещё не вышедшие тайтлы. Они проверяются снова при каждой синхронизации.",
  "lists.preview.heading": "Предпросмотр",
  "lists.preview.nextSyncHeading": "Следующая синхронизация добавит",
  "lists.preview.run": "Предпросмотр",
  "lists.preview.failed": "Не удалось построить предпросмотр списка.",
  "lists.preview.total": "В списке",
  "lists.preview.inLibrary": "В библиотеке",
  "lists.preview.wouldAdd": "Будет добавлено",
  "lists.preview.filtered": "Отфильтровано",
  "lists.preview.excluded": "Исключено",
  "lists.preview.unresolved": "Нет совпадения",
  "lists.preview.unresolvedHelp":
    "Для {{count}} тайтлов пока нет совпадения. Попытки повторяются при каждой синхронизации.",
  "lists.preview.wouldAddHeading":
    "Тайтлы, которые добавит следующая синхронизация",
  "lists.preview.nothingToAdd": "Сейчас добавлять нечего.",
  "lists.detail.coverage": "Покрытие",
  "lists.detail.settings": "Настройки",
  "lists.detail.interval": "Расписание",
  "lists.detail.nextSync": "Следующая синхронизация",
  "lists.detail.noCap": "Без ограничения",
  "lists.detail.openAtProvider": "Открыть у провайдера",
  "lists.detail.pausedUntil":
    "Провайдер попросил Scryer снизить частоту запросов. Синхронизация возобновится после {{time}}.",
  "lists.detail.titles": "Тайтлы ({{count}})",
  "lists.detail.title": "Тайтл",
  "lists.detail.state": "Состояние",
  "lists.detail.noTitles": "Тайтлы ещё не записаны.",
  "lists.detail.sourceRank": "Место в источнике",
  "lists.detail.pageRange": "Записи {{from}}–{{to}} из {{total}}",
  "lists.detail.previousPage": "Назад",
  "lists.detail.nextPage": "Далее",
  "lists.detail.history": "История синхронизаций",
  "lists.detail.noRuns": "Синхронизаций пока не было.",
  "lists.detail.runCounts":
    "{{total}} в списке · {{added}} добавлено · {{held}} отложено",
  "lists.unfollow.title": "Перестать отслеживать {{name}}?",
  "lists.unfollow.description":
    "Scryer перестанет синхронизировать этот список. Тайтлы останутся в библиотеке, а ожидающие запросы — в разделе «Запросы».",
  "lists.status.followed": "Список {{name}} отслеживается.",
  "lists.status.updated": "{{name}} сохранён.",
  "lists.status.unfollowed": "Список {{name}} больше не отслеживается.",
  "lists.status.syncQueued": "Синхронизация {{name}}.",
  "lists.status.syncAllQueued": "Синхронизация всех списков.",
  "lists.exclusions.addHeading": "Исключить тайтл",
  "lists.exclusions.titleLabel": "Тайтл",
  "lists.exclusions.yearLabel": "Год",
  "lists.exclusions.kindLabel": "Тип",
  "lists.exclusions.idsLabel": "Внешние ID",
  "lists.exclusions.idsHelp": "Через запятую, в формате источник:id.",
  "lists.exclusions.scopeLabel": "Применяется к",
  "lists.exclusions.scopeAll": "Все списки",
  "lists.exclusions.scopeList": "Только {{name}}",
  "lists.exclusions.add": "Исключить",
  "lists.exclusions.added": "{{name}} исключён из списков.",
  "lists.exclusions.removed": "Списки снова могут добавлять {{name}}.",
  "lists.exclusions.empty": "Исключённых тайтлов нет.",
  "lists.exclusions.created": "Добавлено",
  "lists.exclusions.remove": "Снять исключение для {{name}}",
  "lists.exclusions.removeTitle": "Снять исключение для {{name}}?",
  "lists.exclusions.removeDescription":
    "Списки смогут снова добавить этот тайтл при следующей синхронизации.",
  "lists.exclusions.deleteCheckbox": "Также исключить из списков",
  "lists.exclusions.deleteNoIds":
    "{{name}} удалён, но у него нет внешних ID для исключения из списков.",
  "lists.exclusions.deleteFailed":
    "{{name}} удалён, но исключить его из списков не удалось. Добавьте исключение на странице «Списки».",
  "lists.policy.heading": "Политика списков участников",
  "lists.policy.help":
    "Определяет, как личные списки участников превращаются в запросы.",
  "lists.policy.empty": "Нет участников.",
  "lists.policy.member": "Участник",
  "lists.policy.requests30d": "Запросы из списков (30 дней)",
  "lists.policy.policy": "Политика",
  "lists.policy.policyFor": "Политика списков для {{name}}",
  "lists.policy.value.auto": "Одобрять автоматически",
  "lists.policy.value.approval": "Требуется одобрение",
  "lists.policy.value.none": "Списки запрещены",
  "settings.notificationEvent.listTitleAdded": "Список добавил тайтл",
  "settings.notificationEvent.listRequestSubmitted":
    "Запрос из списка отправлен",
  "settings.notificationEvent.listItemHeld": "Элемент списка задержан",
  "settings.notificationEvent.listTitleLeft": "Тайтл выбыл из списка",
  "settings.notificationEvent.listSyncFailed": "Сбой синхронизации списка",
  "settings.notificationEvent.listUnfollowed": "Подписка на список отменена",
  "settings.refLifecycleFactsListsAddedByList":
    "Добавил ли объект в библиотеку список, а не человек",
  "settings.refLifecycleFactsListsOnEnabledList":
    "Содержит ли объект ещё хотя бы один включённый список, публичный или личный",
  "settings.refLifecycleFactsListsNames":
    "Названия включённых публичных списков, которые ещё содержат объект",
  "settings.refLifecycleFactsListsLeftAll":
    "Убрали ли объект все списки, которые когда-либо его содержали",
  "settings.refLifecycleFactsListsLeftAt":
    "Когда последний список убрал объект",
  "settings.refLifecycleFactsListsLastListName":
    "Публичный список, из которого объект выбыл последним",
  "settings.refLifecycleFactsListsAddedByListValue":
    "Истина, если тайтл создан синхронизацией списка; неизвестно с причиной list_store_unreadable, если хранилище списков не удалось прочитать",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "Истина, пока хотя бы один включённый список содержит объект",
  "settings.refLifecycleFactsListsNamesValue":
    "Только названия публичных списков, по алфавиту; личный список участника никогда не называется",
  "settings.refLifecycleFactsListsLeftAllValue":
    "Истина, когда все списки, содержавшие объект, его убрали; ложь, пока он есть хотя бы в одном списке или если его никогда не было в списках",
  "settings.refLifecycleFactsListsLeftAtValue":
    "Метка времени RFC3339; отсутствует с причиной not_left_every_list, пока объект есть хотя бы в одном списке",
  "settings.refLifecycleFactsListsLastListNameValue":
    "Название этого публичного списка; отсутствует с причиной no_public_list_left, если объект никогда не выбывал из публичного списка",
  "lists.providerSettings.heading": "Настройки провайдера",
  "lists.providerSettings.copy":
    "Общие для всех списков этого провайдера на этом сервере.",
  "lists.providerSettings.required": "Обязательно",
  "lists.providerSettings.secretStored": "Сохранено",
  "lists.providerSettings.secretEmpty": "Не задано",
  "lists.providerSettings.secretPlaceholder":
    "Оставьте пустым, чтобы сохранить текущее значение",
  "lists.providerSettings.clearSecret": "Очистить",
  "lists.providerSettings.keepSecret": "Оставить",
  "lists.providerSettings.save": "Сохранить настройки",
  "lists.providerSettings.saved": "Настройки провайдера сохранены.",
  "title.listProvenance.added": "Добавлено списком {{name}}",
  "title.listProvenance.left": "Выбыло из списка {{name}}",
  "lists.tab.personal": "Личные",
  "lists.accounts.heading": "Ваши аккаунты",
  "lists.accounts.copy":
    "Подключите аккаунт, чтобы следить за личными списками и списками к просмотру. Только вы видите свои аккаунты и личные списки.",
  "lists.accounts.connect": "Подключить",
  "lists.accounts.connected": "Подключён",
  "lists.accounts.reconnect": "Переподключить",
  "lists.accounts.waiting":
    "Завершите авторизацию в окне провайдера. Подтверждение проверяется автоматически.",
  "lists.accounts.linkFailed":
    "Не удалось подключить аккаунт. Начните подключение заново.",
  "lists.accounts.pollRetrying":
    "Не удалось проверить подтверждение. Повторяем попытки, пока сессия не истечёт.",
  "lists.accounts.originNotAllowed":
    "По этому адресу нельзя подключать аккаунты. Если Scryer доступен через опубликованный порт контейнера, обратный прокси или имя хоста, попросите администратора задать публичный URL Scryer; иначе откройте Scryer через localhost или адрес, на котором он слушает.",
  "lists.accounts.linkExpired":
    "Срок этой сессии истёк. Начните новое подключение на странице списков.",
  "lists.accounts.popupBlocked":
    "Разрешите всплывающие окна для подтверждения аккаунта, затем подключите его снова.",
  "lists.accounts.finishing": "Завершение подключения аккаунта…",
  "lists.accounts.linked": "Аккаунт подключён.",
  "lists.accounts.returnToLists": "Вернуться к личным спискам",
  "lists.accounts.unlink": "Отключить аккаунт",
  "lists.accounts.confirmUnlink": "Подтвердить отключение",
  "lists.accounts.unlinkHelp":
    "Отключение удаляет подписки этого аккаунта. Файлы медиатеки сохраняются.",
  "lists.accounts.unlinked": "Аккаунт отключён.",
  "lists.providerApps.heading": "Свой OAuth",
  "lists.providerApps.copy":
    "Приложения проекта работают без регистрации. При желании зарегистрируйте собственное приложение Trakt, AniList или MyAnimeList для прямого подключения этого экземпляра.",
  "lists.providerApps.simklDefault": "Simkl использует приложение проекта.",
  "lists.providerApps.useOwn": "Использовать своё приложение",
  "lists.providerApps.clientId": "ID клиента",
  "lists.providerApps.clientSecret": "Секрет клиента",
  "lists.providerApps.traktSecretHint":
    "Для Trakt необязательно. Trakt выполняет вход участников через PKCE; секрет нужен только старым приложениям Trakt.",
  "lists.providerApps.redirectUri": "URI перенаправления",
  "lists.providerApps.redirectHelp":
    "Зарегистрируйте URL /lists/oauth/callback этого экземпляра у провайдера. Оставьте секрет пустым, чтобы сохранить прежнее значение.",
  "episodeAssign.action": "Переназначить",
  "episodeAssign.dialogTitle": "Назначить эпизоду",
  "episodeAssign.dialogDescription":
    "Выберите эпизод, к которому относится {{name}}. Scryer переименует файл для этого эпизода и переместит его на место.",
  "episodeAssign.pendingDescription":
    "Scryer не смог определить, какой это эпизод: {{name}}. Выберите эпизод, и Scryer импортирует файл туда.",
  "episodeAssign.unnamed": "этот файл",
  "episodeAssign.targetLabel": "Эпизод",
  "episodeAssign.loadingEpisodes": "Загрузка эпизодов…",
  "episodeAssign.loadFailed": "Не удалось загрузить эпизоды.",
  "episodeAssign.unchanged": "Файл уже назначен этому эпизоду.",
  "episodeAssign.apply": "Назначить и переименовать",
  "episodeAssign.originalReleaseName": "Исходное название релиза",
  "episodeAssign.applying": "Назначение…",
  "episodeAssign.replaceTitle": "У этого эпизода уже есть файл",
  "episodeAssign.replaceDescription":
    "После назначения этот файл станет основным файлом эпизода. Текущий файл останется на диске как дополнительный.",
  "episodeAssign.replaceApply": "Заменить и назначить",
  "episodeAssign.success": "Файл назначен и переименован.",
  "episodeAssign.failed": "Не удалось назначить файл.",
  "episodeAssign.seasonGroup": "Сезон {{season}}",
  "episodeAssign.filterPlaceholder": "Фильтр эпизодов…",
  "episodeAssign.filterLabel": "Фильтр эпизодов",
  "episodeAssign.listLabel": "Эпизоды",
  "episodeAssign.noMatches": "Подходящих эпизодов нет.",
  "episodeAssign.selectPlaceholder": "Выберите эпизод…",
  "episodeAssign.refusal.noEpisodes": "Выберите хотя бы один эпизод.",
  "episodeAssign.refusal.outsideTitle":
    "Этот эпизод относится к другому тайтлу.",
  "episodeAssign.refusal.primaryConflict":
    "У этого эпизода уже есть основной файл.",
  "episodeAssign.refusal.notEpisodic":
    "Эпизодам можно назначать только файлы сериалов и аниме.",
  "episodeAssign.refusal.unsupportedFile":
    "Этот файл нельзя перемещать между эпизодами. Файлы фильмов сериала и образы дисков остаются на месте.",
  "episodeAssign.refusal.destinationOccupied":
    "Имя, которое получается для этого эпизода, уже занято другим файлом. Переместите или удалите его и повторите попытку.",
  "episodeAssign.refusal.renameRefused":
    "Scryer не смог задать имя файла для этого эпизода. Проверьте папку библиотеки и шаблон именования тайтла.",
  "episodeAssign.refusal.renameFailed":
    "Не удалось переместить файл под новое имя. Файл и его эпизоды остались без изменений.",
  "pendingImports.reason.anime_numbering_ambiguous":
    "Нумерация эпизодов неоднозначна",
  "pendingImports.reason.library_layout_choice_required":
    "Эти файлы могут следовать либо официальным сезонам, либо сезонам сообщества",
  "pendingImports.layoutChoice.official": "Файлы используют официальные сезоны",
  "pendingImports.layoutChoice.community": "Файлы используют сезоны сообщества",
  "pendingImports.layoutChoice.failed":
    "Не удалось сохранить нумерацию библиотеки.",
  "settings.lifecycleExecutionReason.playbackHold":
    "Отложено: этот тайтл воспроизводится на медиасервере.",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "План перемещения изменился до запуска. Он будет составлен заново при следующем проходе.",
  "settings.lifecycleExecutionCause.blockedItems":
    "Для некоторых файлов нужно принять решение, прежде чем их можно переместить.",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "В месте назначения нет места для этих файлов.",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "Отложено: не удалось узнать у медиасервера, идёт ли воспроизведение.",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "Отложено: медиасервер показывает просмотр новее сохранённой истории просмотров.",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "Отложено: в истории медиасервера есть просмотр учётной записью, которую история просмотров не учитывает.",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "Отложено: медиасервер не смог подтвердить историю просмотров перед действием.",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "Отложено: на подключённом медиасервере нет соответствующего элемента, поэтому историю просмотров не удалось проверить перед действием.",
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "Это правило удаляет, но у него нет лимита тайтлов за запуск, поэтому его действия не выполняются. Оно по-прежнему оценивается и доступно для предпросмотра; задайте лимит, чтобы оно могло действовать.",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "Отложено: после последнего чтения избранного учётная запись на медиасервере добавила в избранное этот элемент либо сериал или сезон проверенных эпизодов.",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "Отложено: до выполнения действия правило отключили, перевели в пробный режим или сняли с боевого режима, либо закрылся его защитный шлюз.",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "Не выполнено: при повторной проверке перед действием тайтл больше не подходит под правило.",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "Отложено: при повторной проверке перед действием правило не смогло принять решение. Проверка повторится при следующем запуске.",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "Отложено: для тайтла идёт захват, загрузка или импорт.",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "Отложено: Scryer не смог определить, идёт ли для тайтла захват, загрузка или импорт.",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "Отложено: очистка хранилища сейчас удаляет файлы. Действие подождёт её завершения.",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "Отложено: это действие нельзя применить к этому объекту, например действие для всего тайтла к сезону или эпизоду.",
  "settings.lifecycleExecutionReason.titleMissing":
    "Тайтла больше нет в библиотеке, поэтому ничего не сделано.",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "Отложено: файлы тайтла перемещаются или переименовываются. Действие выполнится после завершения.",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "Отложено одним из прошлых запусков, исчерпавшим свои шаги действий. У запусков больше нет такого лимита; действие выполнится при следующем запуске.",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "Отложено: удаление в этом запуске несколько раз завершилось ошибкой, поэтому оставшиеся удаления ждут следующего запуска.",
  "settings.lifecycleExecutionReason.actionSucceeded": "Действие выполнено.",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "Менять нечего: тайтл уже был в том состоянии, в которое его привело бы действие.",
  "settings.lifecycleExecutionReason.retryPending":
    "Действие завершилось ошибкой, которая может пройти. Оно будет повторено.",
  "settings.lifecycleExecutionReason.actionFailed":
    "Действие завершилось ошибкой и повторяться не будет. Ошибка указана в истории действий.",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "Действие прервалось до завершения, например при перезапуске Scryer. Оно освобождено для повторного запуска.",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "Отложено: часть файлов нельзя сопоставить с эпизодами этого сезона или эпизода, поэтому удалять их небезопасно.",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "Отложено: профиль качества, который задаёт правило, больше не соответствует ровно одному профилю. Его переименовали или удалили, либо два профиля названы одинаково.",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "Отложено: действия, выбранные для этого объекта, нельзя выполнить вместе, например добавление и удаление одного и того же тега.",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "Отложено: при повторной проверке перед действием правило выбрало другие действия. Следующая оценка заменит этого кандидата.",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "Отложено: у кандидата есть действие, которое текущий исходный код правила больше не объявляет, поэтому оно никогда не выполнится.",
  "settings.lifecycleRuleMaxTitlesPerRun": "Тайтлов за запуск",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "Наибольшее число тайтлов, с которыми правило работает за один запуск. Правилу, удаляющему файлы или тайтлы, этот лимит обязателен.",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "Без ограничения",
  "settings.lifecycleRuleLoadRefused":
    "Это правило нельзя запустить в сохранённом виде.",
  "settings.lifecycleSequenceStepMonitor": "Включить отслеживание",
  "settings.lifecycleSequenceStepFetchSubtitles": "Загрузить субтитры",
  "settings.lifecycleSequenceStepMoveToLibrary": "Переместить в библиотеку",
  "settings.lifecycleSequenceStepMoveToRoot": "Переместить в корневую папку",
  "settings.notificationEvent.lifecycleRuleNotified":
    "Уведомление правила жизненного цикла",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "Отложено: тег, который записывает правило, больше не определён в Настройки › Теги.",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "Отложено: другое правило добавило бы тег, который это правило удаляет, или удалило бы добавляемый им тег.",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "Отложено: другое правило недавно сделало обратное с отслеживанием этого тайтла.",
  "settings.lifecycleExecutionReason.actionsConflict":
    "Отложено: правило выбрало действия, которые нельзя выполнить вместе, поэтому ничего не применено.",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "Отложено: библиотека, указанная для перемещения, больше не соответствует ровно одной библиотеке.",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "Отложено: библиотека, указанная для перемещения, содержит другой вид тайтлов.",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "Отложено: корневая папка, указанная для перемещения, не принадлежит библиотеке тайтла.",
  "settings.lifecycleExecutionReason.moveRefused":
    "Отложено: перемещение отклонено или его план устарел. Файлы остаются на месте, перемещение будет повторено.",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "Не выполнено: профиль качества, для которого принято решение, больше не относится к тайтлу. Он удалён или выключен.",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "Файлы сезона или эпизода нельзя удалить для добавленного профиля качества. Удалить можно только файлы всего тайтла в этом профиле.",
  "error.ruleActionRequired":
    "Определите хотя бы одно действие, например unmonitor, delete_files или add_tags, чтобы правило могло что-то делать.",
  "error.ruleActionHeadFunction":
    "Действие нельзя записать как функцию. Запишите его как правило.",
  "error.ruleMixesReportAndRequestHeads":
    "Правило решает либо запросы, либо отчёты о плохих файлах, но не то и другое. Перенесите заголовки отчётов (mark_bad, reject_report) в отдельное правило.",
  "error.ruleForeignDataReference":
    "Это правило читает data вне своего пакета. Используйте input.",
  "error.ruleWithTargetNotAllowed":
    'Это правило не может заменить {{path}} через "with". Его решение должно опираться на то, что наблюдал Scryer.',
  "error.ruleHeadDefinedAsFunction":
    "{{path}} имеет значение для Scryer и не может быть функцией. Запишите его как правило.",
  "error.ruleQualityProfileUnknown":
    "Профиля качества с таким именем нет, поэтому правило не может его применить.",
  "error.ruleQualityProfileAmbiguous":
    "Это имя носят несколько профилей качества. Переименуйте один, чтобы правило указывало на единственный профиль.",
  "error.ruleAddedQualityProfileUnknown":
    "Ни одна библиотека, к которой применяется это правило, не добавляет профиль качества с таким именем, поэтому правило не может его отключить.",
  "error.ruleAddedQualityProfileAmbiguous":
    "Библиотека, к которой применяется это правило, добавляет несколько профилей качества с таким именем. Переименуйте один, чтобы правило называло единственный профиль.",
  "error.ruleMonitorUnsupported":
    "Ни одна библиотека, к которой относится правило, не принимает этот тип отслеживания.",
  "error.ruleAudioLanguageUnknown": "Scryer не знает этот язык аудио.",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "Задайте число тайтлов за запуск. Оно нужно этим действиям правила: {{actions}}.",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "Правило не определяет ни одного действия, поэтому никогда ничего не сделает.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "Библиотека, указанная для перемещения, содержит другой вид тайтлов, чем библиотеки правила.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND":
    "Библиотека, указанная для перемещения, не существует.",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "Корневая папка, указанная для перемещения, не является настроенным корнем библиотеки.",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "Правило не дало этому объекту ни решения, ни ошибки.",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "Профиль качества, который задаёт правило, не существует.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "Число тайтлов за запуск должно быть не меньше 1.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "Задайте число тайтлов за запуск: это правило может удалять.",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "Правило уже изменено другим сохранением. Ничего не сохранено; перезагрузите правило и повторите.",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "Это правило сохранено до того, как правила стали объявлять свои действия, поэтому оно никогда не запускается. Замените его исходный код, чтобы оно снова работало.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "Воспроизводил ли субъект кто-либо с учётной записью на подключённом медиасервере, связанной со Scryer или нет; никого не называет",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Когда кто-либо с учётной записью на подключённом медиасервере в последний раз воспроизводил субъект",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "True, если субъект воспроизвела любая учётная запись на включённом медиасервере, независимо от того, связана ли она с пользователем Scryer; для сезонов и сериалов учитывается любой вышедший эпизод. Неизвестно с причиной audience_not_read, пока синхронизация за последние 48 часов не прочитает все учётные записи на всех включённых подключениях, и с обычными причинами, когда факты просмотра неизвестны.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "Метка времени RFC3339 последнего воспроизведения любой учётной записью; отсутствует с причиной never_watched, если никто не воспроизводил, и неизвестна с причиной play_time_missing (episode_play_time_missing для сезонов и сериалов), если у воспроизведения нет записанного времени, или audience_not_read, если прочитаны не все учётные записи",
  "settings.lifecyclePreviewFacts": "Факты, прочитанные правилом",
  "setup.sourceImportProgress": "Импорт источников",
  "setup.sourceImportInvalidRequest":
    "Выбранный источник недоступен. Обновите обнаружение источников и выберите его снова.",
  "setup.sourceImportSelectionChanged":
    "Отправленный выбор источников изменить нельзя. Повторите неудачные источники в разделе «Сводка».",
  "setup.sourceImportNotOwned":
    "Этот импорт источников недоступен для вашей учётной записи.",
  "setup.sourceImportQueueFull":
    "Достигнут предел импорта источников. Повторите попытку после завершения другого импорта.",
  "setup.sourceImportActive": "Этот импорт источников ещё выполняется.",
  "setup.sourceImportNotRetryable":
    "Повторить или пропустить можно только неудачные или прерванные источники.",
  "setup.sourceImportUnresolved":
    "Перед завершением настройки повторите или явно пропустите нерешённые источники.",
  "setup.sourceImportCredentialRequired":
    "Перед продолжением введите учётные данные источника.",
  "setup.sourceImportConfigConflict":
    "Зарезервированная конфигурация изменилась. Проверьте источник перед повтором.",
  "setup.sourceImportSourceNotReady":
    "Перед продолжением дождитесь завершения обнаружения источников.",
  "setup.sourceImportResume": "Переподключиться к ходу выполнения",
  "setup.sourceImportLoading": "Загрузка хода импорта источников",
  "setup.sourceImportCredential": "Исправленные учётные данные для {{name}}",
  "setup.sourceImportRetry": "Повторить неудачные источники",
  "setup.sourceImportSkip": "Пропустить этот источник",
  "setup.sourceImportItemFailed":
    "Проверьте подключение и учётные данные, затем повторите или пропустите.",
  "setup.sourceImportState.queued": "В очереди",
  "setup.sourceImportState.installing": "Установка провайдера",
  "setup.sourceImportState.checking": "Проверка подключения",
  "setup.sourceImportState.saving": "Сохранение конфигурации",
  "setup.sourceImportState.succeeded": "Импортировано",
  "setup.sourceImportState.failed": "Ошибка",
  "setup.sourceImportState.interrupted": "Прервано",
  "setup.sourceImportState.skipped": "Пропущено",
  "initialAuth.title": "Настройте доступ к Scryer",
  "initialAuth.description":
    "Прежде чем продолжить, выберите, нужен ли вход в систему для этого экземпляра.",
  "initialAuth.choose": "Как пользователи должны получать доступ к Scryer?",
  "initialAuth.passwordMode": "Требовать пароль администратора",
  "initialAuth.noAuthMode": "Продолжить без аутентификации",
  "initialAuth.environment":
    "Среда запуска ограничивает выбор режима аутентификации.",
  "initialAuth.admin":
    "Задайте пароль для admin. Используйте не менее {{minLength}} символов.",
  "initialAuth.password": "Новый пароль",
  "initialAuth.confirm": "Подтвердите пароль",
  "initialAuth.mismatch": "Пароли не совпадают.",
  "initialAuth.acknowledge":
    "Я понимаю, что любой, кто имеет доступ к этому экземпляру без аутентификации, может действовать как администратор. Существующие сетевые ограничения по-прежнему действуют.",
  "initialAuth.code": "Код настройки",
  "initialAuth.codeHelp":
    "Найдите одноразовый код в консоли сервера или в выводе контейнера/службы. В настольной версии откройте logs/console.log в папке данных Scryer. При перезапуске Scryer код заменяется.",
  "initialAuth.continue": "Сохранить пароль и продолжить",
  "initialAuth.continueWithout":
    "Подтвердить отключение аутентификации и продолжить",
  "initialAuth.saving": "Сохранение…",
  "initialAuth.loadFailed":
    "Не удалось загрузить состояние настройки аутентификации. Повторите попытку, чтобы продолжить.",
  "initialAuth.retry": "Повторить",
  "initialAuth.saveFailed": "Не удалось сохранить настройки аутентификации.",
  "initialAuth.required":
    "Завершите настройку аутентификации, прежде чем продолжить.",
  "initialAuth.alreadyCompleted":
    "Настройка аутентификации уже завершена. Обновите страницу, чтобы продолжить.",
  "initialAuth.replaceRequired":
    "Войдите с временным паролем администратора и замените его.",
  "initialAuth.invalidCode":
    "Введите код настройки из консоли сервера или, в настольной версии, из logs/console.log в папке данных Scryer.",
  "initialAuth.rateLimited":
    "Слишком много неверных кодов настройки. Подождите минуту и повторите попытку.",
  "initialAuth.modeConflict":
    "Этот выбор противоречит среде запуска или указанному паролю.",
  "initialAuth.acknowledgeRequired":
    "Подтвердите, что хотите продолжить без аутентификации.",
  "initialAuth.sessionExpired":
    "Срок действия этого временного сеанса истёк. Войдите снова, чтобы продолжить.",
  "initialAuth.replacementTitle": "Выберите новый пароль",
  "initialAuth.replacementDescription":
    "Для входа использован временный пароль администратора. Замените его другим паролем, известным только вам.",
  "initialAuth.showPasswords": "Показать пароли",
  "initialAuth.signOut": "Выйти",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED":
    "Не удалось привязать внешнюю учётную запись.",
  "error.reason.CATALOG_TAG_INVALID": "Недопустимый тег тайтла.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "Недопустимый каталог профилей задержки.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "Недопустимая политика доверенных прокси.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID":
    "Недопустимый профиль сидирования.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "Дескриптор плагина несовместим с этим SDK.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "Дескриптор плагина запрашивает недопустимые разрешения для хостов.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "Ключи API не поддерживаются для подключений WebSocket.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "Для доступа к WebSocket без аутентификации требуется подтверждение от веб-клиента Scryer.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "Недопустимое разрешённое имя хоста. Укажите до 64 имён хостов без схемы, порта и пути.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "В списке нет имени хоста, через которое открыта эта страница, поэтому сохранение закроет к ней доступ. Сначала добавьте это имя.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "Добавьте доверенный прокси, прежде чем доверять переданным адресам только от доверенных прокси.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "К Scryer обратились по имени хоста, которого нет в списке разрешённых имён хостов.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "URL артефакта указывает на частный или иной запрещённый адрес назначения.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE":
    "Не удалось определить адрес хоста артефакта.",
  "error.reason.INDEXER_CATEGORY_MISMATCH":
    "Категория индексатора не соответствует содержимому релиза.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING":
    "Субтитры Scene ещё подготавливаются",
  "importHistory.skipReason.ALREADY_IMPORTED": "Уже импортировано",
  "importHistory.skipReason.DUPLICATE_FILE": "Дубликат файла",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED":
    "Заблокировано правилом обработки после загрузки",
  "importHistory.skipReason.POLICY_MISMATCH":
    "Не соответствует политике импорта",
  "importHistory.skipReason.UNRESOLVED_IDENTITY":
    "Не удалось однозначно определить тайтл",
  "importHistory.skipReason.UNPARSEABLE_EPISODE":
    "Не удалось определить эпизод",
  "importHistory.skipReason.NO_VIDEO_FILES": "Видеофайлы не найдены",
  "importHistory.skipReason.UNWANTED_EXECUTABLES":
    "Загрузка содержит нежелательные исполняемые файлы",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS": "Загрузка ещё не завершена",
  "importHistory.skipReason.SOURCE_CHANGED":
    "Источник изменился после проверки",
  "importHistory.skipReason.SOURCE_UNAVAILABLE": "Источник временно недоступен",
  "importHistory.skipReason.DISK_FULL": "Недостаточно места на диске",
  "importHistory.skipReason.PERMISSION_DENIED": "Доступ запрещён",
  "importHistory.skipReason.PASSWORD_REQUIRED": "Требуется пароль архива",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "Требуется средство распаковки архивов",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Истекло время ожидания распаковки архива",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "Распаковка архива заблокирована до повтора",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT":
    "Папка тайтла требует внимания",
  "error.reason.LIST_SOURCE_RATE_LIMITED":
    "Поставщик списков запросил снижение частоты запросов.",
  "error.reason.LIST_SOURCE_UNAVAILABLE":
    "Не удалось связаться с поставщиком списков.",
  "error.reason.LIST_SOURCE_FAILED":
    "Поставщик не вернул список в читаемом формате.",
  "error.fallback.accountSecurityVerificationFailed":
    "Проверка безопасности учётной записи не пройдена.",
  "error.fallback.connectedAppCouldNotBeRevoked":
    "Не удалось отозвать доступ подключённого приложения.",
  "error.fallback.connectedAppsCouldNotBeLoaded":
    "Не удалось загрузить подключённые приложения.",
  "error.fallback.connectionFailed": "Не удалось подключиться",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "Подключение установлено, но не удалось запустить обнаружение Prowlarr",
  "error.fallback.connectionTestFailed": "Проверка подключения не пройдена",
  "error.fallback.embyConnectTestFailed": "Проверка Emby Connect не пройдена",
  "error.fallback.failedToCompleteSetup": "Не удалось завершить настройку",
  "error.fallback.failedToCreateLibrary": "Не удалось создать библиотеку",
  "error.fallback.failedToFinalizeImport": "Не удалось завершить импорт",
  "error.fallback.failedToLoadImportActivity":
    "Не удалось загрузить сведения об активности импорта.",
  "error.fallback.failedToLoadImportProgress":
    "Не удалось загрузить ход импорта",
  "error.fallback.failedToLoadPreview":
    "Не удалось загрузить предварительный просмотр",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "Не удалось загрузить состояние обнаружения Prowlarr",
  "error.fallback.failedToLoadQueue": "Не удалось загрузить очередь.",
  "error.fallback.failedToLoadWarmupProgress":
    "Не удалось загрузить ход предварительной подготовки",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "Не удалось перезапустить обнаружение Prowlarr",
  "error.fallback.failedToSave": "Не удалось сохранить",
  "error.fallback.failedToUpdateFacetVisibility":
    "Не удалось обновить показываемые типы медиа.",
  "error.fallback.failedToUpdateSponsorPreference":
    "Не удалось обновить настройку Sponsor.",
  "error.fallback.importFailed": "Не удалось выполнить импорт",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "Результат создания неизвестен. Перед повторной попыткой обновите список приложений OAuth.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "В этом запросе OAuth указан недопустимый клиент или URI перенаправления.",
  "error.fallback.unableToAuthorizeThisIntegration":
    "Не удалось авторизовать эту интеграцию.",
  "error.fallback.unableToCancelImport": "Не удалось отменить импорт.",
  "error.fallback.unableToCreateAPIKey": "Не удалось создать ключ API.",
  "error.fallback.unableToDeleteOAuthApplication":
    "Не удалось удалить приложение OAuth.",
  "error.fallback.unableToLoadAPIKeys": "Не удалось загрузить ключи API.",
  "error.fallback.unableToLoadOAuthApplications":
    "Не удалось загрузить приложения OAuth.",
  "error.fallback.unableToRevokeAPIKey": "Не удалось отозвать ключ API.",
  "error.fallback.unableToSaveOAuthApplication":
    "Не удалось сохранить приложение OAuth.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "Уже выполняется другой поиск. Дождитесь его завершения или отмените его, прежде чем запускать этот поиск.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "Исчерпан лимит обработки цикла перенаправлений артефакта загрузки.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "Артефакт загрузки превысил лимит перенаправлений.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "Обнаружен цикл перенаправлений артефакта загрузки.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Для перенаправлений артефакта загрузки допустимы только URL HTTP(S) или magnet.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "Загрузка артефактов не поддерживается: обработчик получения артефактов индексатора не подключён.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "Для автоматического поиска требуется тайтл.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "Для автоматического поиска требуется тайтл; выбрать элемент из списка «Разыскиваемое» нельзя.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "Ограничение пропускной способности должно быть не меньше нуля.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "Для канонической отправки загрузки требуется идентификатор загрузки.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED":
    "Требуется идентификатор клиента.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "Проверка подключения не поддерживается для этого типа клиента загрузки.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "Недопустимый адрес перенаправления артефакта загрузки.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "В перенаправлении артефакта загрузки отсутствует адрес назначения.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "У релиза нет артефакта для загрузки.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "URL загрузки определён, но результат не является NZB, URI magnet или torrent-файлом.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "Недопустимый URL артефакта загрузки.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "У клиента загрузки нет корректного базового URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "Недопустимый JSON конфигурации клиента загрузки.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "Не удалось найти конфигурацию клиента загрузки.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "Для SABnzbd нужен API-ключ или имя пользователя и пароль.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED":
    "Клиент загрузки отключён.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "Невозможно определить базовый URL из конфигурации — требуется хост.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "Не удалось найти элемент клиента загрузки.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND":
    "Не удалось найти клиент загрузки.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "Для этого типа не настроен ни один клиент загрузки.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Этот тип клиента загрузки не поддерживается.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Клиент загрузки отсутствует или отключён.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "Необходимо указать хотя бы одно поле конфигурации клиента загрузки.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "URL не должен содержать встроенные учётные данные.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "URL должен содержать хост.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "Недопустимый URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "URL должен использовать http или https.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "HTTP-загрузчику требуется абсолютный путь к каталогу загрузки.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "Путь к каталогу загрузки не является каталогом.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "Каталог загрузки недоступен для записи.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "HTTP-загрузчику требуется каталог загрузки.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "Каталог загрузки недоступен.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE":
    "Эту загрузку нельзя приостановить.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE":
    "Эту загрузку нельзя возобновить.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "Проксируемый URL загрузки не соответствует источнику назначенного индексатора.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "Прокси, назначенный клиенту загрузки, отключён.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND":
    "Не удалось найти прокси загрузки.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "Выбранный клиент загрузки больше не подходит. Обновите маршрутизацию и повторите попытку.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "Источник загрузки должен быть URL NZB.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "Для добавления загрузки в очередь требуется указание источника.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Запись об отправке загрузки не найдена.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID":
    "Недопустимое значение эпизода.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Для перенаправлений артефакта загрузки допустимы только URL HTTP(S).",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "Эта загрузка уже отправлена в HTTP-загрузчик.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND":
    "Не удалось найти HTTP-загрузку.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "Очередь HTTP-загрузчика недоступна для записи.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "Невозможно проверить очередь HTTP-загрузчика.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "Значение настройки HTTP-загрузчика выходит за допустимые пределы.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "Неподдерживаемый аспект поиска по ID.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "Требуется источник артефакта индексатора.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "Базовый URL индексатора недействителен.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "Для обновления возможностей индексатора нужен его базовый URL.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "Для обновления возможностей индексатора не передан назначенный ему прокси; отправка запроса напрямую запрещена.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "Настройки индексатора недействительны.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND":
    "Не удалось найти конфигурацию индексатора.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "Недопустимый курсор ошибок индексатора.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "Сопоставление индексатора изменилось; обновите маршрутизацию и повторите попытку.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND": "Не удалось найти индексатор.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "Этот поставщик индексатора не поддерживается.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "Для этого индексатора прокси отключён.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND":
    "Не удалось найти прокси индексатора.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "Индексатор определил другой элемент; отправка отменена.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "Индексатор определил другую страницу; отправка отменена.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "Маршрутизация индексатора недоступна.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "Настройки индексатора изменились во время проверки; обновите страницу и повторите попытку.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "Необходимо указать хотя бы одно поле конфигурации индексатора.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "Для magnet требуется протокол torrent.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "Для отправки поискового задания жизненного цикла требуется принятое намерение регистрации подтверждения.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "Для отправки поискового задания жизненного цикла требуется заранее выделенный идентификатор запуска задания.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Сопоставленный тайтл не найден.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "Соответствующие эпизоды приостановлены или уже загружаются. Возобновите приостановленное получение или дождитесь завершения загрузки.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "Маршрутизация не допускает ни одного включённого совместимого клиента загрузки.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "Идентификатор задания NZBGet недействителен.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet не поддерживает эту сигнатуру запроса.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "Идентификатор очереди NZBGet недействителен.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "Полученный артефакт NZB превышает ограничение размера.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "Загруженные данные NZB являются файлом; в промежуточное хранилище можно поместить только несжатые NZB или NZB со сжатием gzip, zlib или zstd.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "Не удалось распаковать сжатые данные NZB.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "Загруженные данные NZB не похожи на xml.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "Корневой элемент загруженных данных NZB должен быть <nzb>.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED":
    "Не удалось декодировать текст XML NZB.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "Загруженные данные NZB содержат содержимое за пределами корневого элемента.",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "Загруженные данные NZB не являются корректным xml: неожиданный конец файла.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "Имя выходного файла должно быть простым именем файла без пути.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "Требуются ID задания и новый пароль.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "Получение содержимого, входящего в этот релиз, приостановлено. Возобновите его перед поиском.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "Получение было приостановлено, пока этот поиск ожидал выполнения. Возобновите его перед поиском.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr отклонил настроенные учётные данные.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID":
    "Недопустимая конфигурация Prowlarr.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Родительские конфигурации Prowlarr предназначены только для управления; выполняйте поиск через синхронизированные дочерние индексаторы.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND":
    "Не удалось найти конфигурацию прокси.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "Клиенту загрузки назначен прокси, но репозиторий прокси не подключён.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "Задание восстановительного поиска не найдено.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "Недопустимый URL загрузки релиза.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED":
    "Неподдерживаемый флаг релиза.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "Требуются имя и источник релиза; их размер должен быть ограничен.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "Для выбранного клиента требуется протокол релиза.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE":
    "Размер релиза не должен быть отрицательным.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "URL релиза или список флагов превышает ограничение входных данных.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "URL релиза должен использовать HTTP, HTTPS или корректный magnet.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED":
    "Требуется новый пароль.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID":
    "Получены некорректные байты NZB.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "Не удалось найти клиент загрузки, выбранный маршрутизацией.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd требует ключ API или имя пользователя и пароль.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Этот элемент списка «Разыскиваемое» не найден. Обновите страницу.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED":
    "Исполнитель поиска отключён.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "Исполнитель поиска больше не существует.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE":
    "Исполнитель поиска недоступен.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID":
    "Недопустимый сохранённый аспект поиска.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED": "Требуется аспект поиска.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED":
    "Неподдерживаемый аспект поиска.",
  "error.reason.ACQUISITION_SEARCH_RUNNING":
    "Поиск для получения уже выполняется.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "Неподдерживаемая версия сохранённого поиска.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID":
    "Сезон и эпизод должны содержать числовые значения.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED":
    "Требуются сезон и эпизод.",
  "error.reason.ACQUISITION_SEASON_INVALID": "Сезон должен быть целым числом.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "У объекта поиска пакета сезона нет названия или внешних ID, пригодных для поиска.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID":
    "Недопустимое значение сезона.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "Профиль сидирования с таким именем уже существует.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND":
    "Не удалось найти профиль сидирования.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "Выбранная библиотека недоступна или несовместима с этой конечной точкой.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "Выбранный сезон больше не соответствует этому тайтлу. Обновите данные тайтла и повторите попытку.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "У объекта поиска фильма сериала нет названия, пригодного для поиска.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE":
    "Объём данных превышает ограничение размера промежуточного хранилища.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "Этот тайтл перемещается. Поиск станет доступен после завершения перемещения.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "Тайтл не найден.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Выбранный тайтл не найден.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "У тайтла нет названия или внешних ID.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "Недопустимая конфигурация назначенного транспортного прокси.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND":
    "Элемент списка «Разыскиваемое» не найден.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID":
    "Недопустимый сохранённый тип разыскиваемого элемента.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Недопустимые идентификационные данные задания Weaver.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID":
    "Недопустимый идентификатор задания Weaver.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "Эта версия Weaver слишком старая для торрентов. Обновите Weaver, чтобы использовать его для торрентов.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "Ключи API доступны только пользователям, управляющим системными настройками.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "Объявления ключей API для разработки должны иметь уникальные идентификаторы поиска.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "Недопустимое объявление ключа API для разработки.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "Идентификатор поиска ключа API для разработки совпадает с идентификатором ключа, управляемого пользователем.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "Идентификатору поиска ключа API для разработки соответствует другой секрет.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "Владелец ключа API для разработки не существует.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "Ключи API, заданные через окружение, управляются параметром SCRYER_DEV_API_KEYS.",
  "error.reason.API_KEY_EXPIRED_REVOKED":
    "Срок действия ключа API истёк или ключ отозван.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "Метка ключа API не должна содержать управляющие символы.",
  "error.reason.API_KEY_LABEL_REQUIRED": "Требуется метка ключа API.",
  "error.reason.API_KEY_LABEL_TOO_LONG":
    "Длина метки ключа API не должна превышать 120 символов.",
  "error.reason.API_KEY_OWNER_DISABLED": "Владелец ключа API отключён.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS":
    "Владелец ключа API больше не существует.",
  "error.reason.API_KEY_VALUE_INVALID": "Недопустимый ключ API.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Уведомление об обновлении приложения недоступно.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "Перезапись существующей резервной копии приложения запрещена.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag не соответствует текущему уведомлению об обновлении приложения.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag не должен быть пустым.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion не соответствует текущему уведомлению об обновлении приложения.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion должен быть строго новее запущенной версии.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion не должен быть пустым.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "Эта установка приложения не подходит для обновления.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "Недопустимая контрольная сумма установщика.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "Недостаточно свободного места для обновления приложения.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "Задание обновления приложения уже выполняется.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "В журнале обновления приложения записан неподдерживаемый этап.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "Журнал обновления приложения использует неподдерживаемую схему.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Нет доступного уведомления об обновлении приложения.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "У запущенного исполняемого файла нет родительского каталога.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "Запуск обновления приложения не найден.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "Тег манифеста обновления не соответствует expectedTag.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "Версия манифеста обновления не соответствует expectedVersion.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "У вас нет разрешения на выполнение этого действия.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "У вас нет доступа к этой библиотеке.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "Добавление дополнительных файлов в очередь не позволяет заменять существующие медиафайлы.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "Добавление дополнительных файлов в очередь пока не поддерживает область коллекции.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "Для добавления дополнительных файлов в очередь требуется область тайтла или эпизода.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "Добавление дополнительных файлов в очередь поддерживает только область тайтла или отдельного эпизода.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "Добавление дополнительных файлов тайтла в очередь поддерживается только для тайтлов фильмов.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "Поиск лучшего релиза не поддерживается для области коллекции.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND":
    "Запись списка блокировки не найдена.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "Изменение аспекта тайтла не поддерживается, поскольку тайтлы нельзя перемещать между библиотеками.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "Необходимо указать хотя бы одно поле коллекции.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED":
    "Требуется индекс коллекции.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "Коллекция не найдена.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED": "Требуется тип коллекции.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN": "Неизвестный тип коллекции.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "Настроенный профиль качества отсутствует в каталоге.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "Перед удалением файлов с диска необходимо подтвердить предварительный просмотр удаления.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "Загрузка этого тайтла уже добавлена в очередь.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED":
    "Выбранный клиент загрузки отключён.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "Выбранный клиент загрузки не существует.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Выбранный клиент загрузки не подходит.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED":
    "Необходимо указать хотя бы одно поле эпизода.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER":
    "У эпизода отсутствует номер эпизода.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER":
    "У эпизода отсутствует номер сезона.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "Эпизод не найден.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "Для поиска эпизодов требуется сезон.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED": "Требуется тип эпизода.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Неизвестный тип эпизода.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "Существующую загрузку больше нельзя безопасно заменить.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "Этот внешний идентификатор уже назначен другому тайтлу.",
  "error.reason.CATALOG_INDEXER_UNKNOWN":
    "Один из выбранных индексаторов неизвестен.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "Интерактивный поиск релизов не найден.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "Библиотека не найдена.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "Тег указан и для добавления, и для удаления; выберите одно действие.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "Этот релиз является magnet-ссылкой и не содержит файла для загрузки.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "Для этого медиафайла уже выполняется удаление.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND": "Медиафайл не найден.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "Язык метаданных должен быть одним из следующих: eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces или rus.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "Минимальная доступность должна быть одним из значений: announced, in_cinemas или released.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "Минимальная доступность применима только к тайтлам фильмов.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "Одновременно можно загрузить не более 50 релизов.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND": "Сущность фильма не найдена.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG не вернул метаданные для этого фильма.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Поиск фильмов не может включать сезон или эпизод.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "У тайтла фильма нет канонического пути к папке.",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "Это не заданный тег; прежде чем его можно будет применить, администратор должен добавить его в настройках.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "Профиль качества не настроен; выберите глобальный профиль либо профиль категории, библиотеки или тайтла.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "У этого релиза нет пригодного источника загрузки.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "Ожидающее переименование ссылается на тег тайтла, которого больше нет.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "Основной файл фильма можно задать только для тайтлов фильмов, файлов фильмов сериала или файлов эпизодов.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "Укажите ровно один параметр: идентификатор тайтла или поисковый запрос.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "Выберите хотя бы один релиз для загрузки.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Этого релиза больше нет в результатах поиска. Запустите поиск ещё раз.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "У релиза не указан протокол.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "У релиза нет пригодного источника загрузки.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "Размер релиза не соответствует подписанному кандидату.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId должен ссылаться на корневую папку библиотеки тайтла.",
  "error.reason.CATALOG_ROOT_REQUIRED":
    "В библиотеке тайтла должна быть хотя бы одна корневая папка.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED": "Требуется поисковый запрос.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "Выбранный файл находится за пределами канонической папки фильма этого тайтла.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "Выбранные файлы релиза превышают ограничение пакета загрузки в 64 MiB.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "Фильм сериала не относится к тайтлу.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND":
    "Связь с фильмом сериала не найдена.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND": "Фильм сериала не найден.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED":
    "Необходимо указать хотя бы один фильм сериала.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Поиск фильмов сериала не может включать сезон или эпизод.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "SMG ID должен быть положительным числом.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND":
    "В SMG нет сериала для этого тайтла.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID":
    "Недопустимый JSON снимка.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "Тайтл в снимке отсутствует или определён неоднозначно.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS":
    "Тайтл из снимка больше не существует.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "Необходимо указать хотя бы один тег для добавления или удаления.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "У тайтлов этого типа нет метаданных сериала.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "У тайтла может быть не более 50 тегов; после этого изменения их стало бы больше.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED":
    "Неподдерживаемый аспект тайтла.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED":
    "Необходимо указать хотя бы одно поле тайтла.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED":
    "Требуются идентификационные данные тайтла.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "Требуется название тайтла.",
  "error.reason.CATALOG_TITLE_REQUIRED":
    "Необходимо указать хотя бы один тайтл.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "Тег тайтла изменился, пока ожидалось его переименование.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "Слишком много одновременных интерактивных поисков.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "TVDB ID должен быть числом.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "При переходе кандидата необходимо указать ожидаемые состояния.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "При завершении шага действия жизненного цикла необходимо передать результат попытки.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "У правила жизненного цикла уже есть активный кандидат для этого тайтла.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "Для хода последовательности жизненного цикла допускается не более 100 кандидатов на страницу.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "Отправка универсального задания жизненного цикла должна начинаться в состоянии dispatching.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "В маркере сбоя последовательности жизненного цикла отсутствует идентификатор неудавшегося шага.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "Для принятых подтверждений заданий жизненного цикла требуется действительный идентификатор запуска задания.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "Участие в последовательности жизненного цикла остаётся в конечном состоянии до подтверждённого отсутствия совпадения.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "При переходе подтверждения задания жизненного цикла необходимо указать ожидаемые состояния.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "Проекция подтверждений последовательности жизненного цикла допускает не более 700 шагов.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "При повторном выполнении шага действия жизненного цикла необходимо увеличить номер попытки.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "У этого правила жизненного цикла есть активные кандидаты или история действий; вместо удаления отключите его.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "Шаг действия жизненного цикла не соответствует сохранённому идентификатору своей последовательности.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "При захвате шага действия жизненного цикла должна запускаться выполняемая попытка с неотрицательным номером.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "Маркер сбоя последовательности жизненного цикла не сохраняет префикс своих шагов.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "Захват шага действия жизненного цикла содержит недопустимые идентификационные данные цели.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "В маркере успешного завершения последовательности жизненного цикла отсутствует полный набор подтверждений шагов.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "Конечный маркер жизненного цикла не соответствует сохранённым подтверждениям шагов.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "Конечный маркер последовательности жизненного цикла не согласуется с конечным состоянием кандидата.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "Конечный маркер последовательности жизненного цикла содержит недопустимые ожидаемые идентификаторы шагов.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED":
    "Плагин больше не установлен.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "Для настроек плагина требуется установленный плагин.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "Для замены профилей качества требуется область действия.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "Для получения списка профилей качества требуется область действия.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "Копируемые наборы правил должны быть обычными пользовательскими правилами.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "Набор правил не принадлежит запрошенному пакету.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "Для удаления переопределения настройки нужны область и ключ настройки.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Этот ключ настройки есть более чем в одной категории.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "Для чтения настройки нужны её область и ключ.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "Для изменения настройки нужны её область и ключ.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY":
    "Значение настройки не может быть пустым.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Не удалось найти конфигурацию поставщика субтитров.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "Необходимо указать хотя бы одно поле конфигурации поставщика субтитров.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY":
    "Неизвестный ключ настройки.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "Данные двоичного объекта резервной копии содержат некорректный base64.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "В данных двоичного объекта резервной копии отсутствуют байты в base64.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "Строка резервной копии содержит неподдерживаемое значение PostgreSQL bytea.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "Восстановленная база данных не прошла проверку внешних ключей.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "Строка резервной копии содержит целое число вне диапазона SQLite i64.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "Строка резервной копии содержит неподдерживаемое числовое значение.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "В строке резервной копии отсутствует обязательный столбец.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "Строка резервной копии содержит null в обязательном столбце.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED":
    "Не удалось импортировать строку резервной копии.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID":
    "Недопустимая строка резервной копии.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT":
    "Строка резервной копии должна быть объектом.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE":
    "Не удалось прочитать строку резервной копии.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING":
    "В резервной копии отсутствуют данные таблицы.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "Набор таблиц резервной копии не соответствует текущему каталогу восстановления.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "Строка резервной копии содержит пустую обязательную метку времени.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "Проверка миграций базы данных не пройдена; есть ожидающие миграции.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "Восстановление из подготовленного каталога резервной копии поддерживается только для PostgreSQL.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE не содержит пароля.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "Не удалось прочитать SCRYER_DB_PASSWORD_FILE.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "URL хранилища PostgreSQL должен содержать имя базы данных.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "URL хранилища PostgreSQL должен содержать хост.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "Не удалось задать пароль PostgreSQL в URL хранилища.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "Для хранилища PostgreSQL требуется SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE или пароль в URL.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "В URL хранилища PostgreSQL необходимо явно указать sslmode.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "Этот режим SSL PostgreSQL не поддерживается.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "Не удалось задать имя пользователя PostgreSQL в URL хранилища.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "Для хранилища PostgreSQL требуется SCRYER_DB_USER или имя пользователя в URL.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "Не удалось закодировать данные восстановленного события предметной области.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "Не удалось уплотнить восстановленное объяснение релиза.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "Не удалось закодировать восстановленное объяснение релиза.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "Имеющееся восстановленное объяснение релиза закодировано как null.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID":
    "Восстановленное значение содержит некорректный JSON.",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "Обязательное восстановленное значение равно null.",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "Число строк восстановленной таблицы не соответствует резервной копии.",
  "error.reason.DATASTORE_URL_INVALID": "Недопустимый SCRYER_DB_URL.",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "URL хранилища должен использовать SQLite или PostgreSQL.",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "Тип изменения контекста обнаружения не поддерживается.",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND":
    "Главный баннер на главной странице рекомендаций не найден.",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "Инкрементальное обновление обнаружения затрагивает более 250 изменённых объектов, что превышает лимит SMG.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "Ожидающее изменение обнаружения содержит некорректный JSON предыдущего объекта.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "Ожидающее изменение обнаружения содержит некорректный JSON исходного объекта.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "В ожидающем изменении обнаружения отсутствует JSON исходного объекта.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "В ожидающем изменении обнаружения отсутствует ключ объекта.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "В ожидающем повторном сопоставлении обнаружения отсутствует ключ предыдущего объекта.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "В ожидающем удалении из обнаружения отсутствует ключ объекта.",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Недопустимый JSON конфигурации клиента загрузки.",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Недопустимый JSON конфигурации клиента загрузки.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "Сохранённые сопоставления удалённых путей недействительны.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "Строка сопоставления удалённых путей повторяет уже сопоставленный удалённый путь.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "Каждая строка сопоставления удалённых путей должна иметь формат REMOTE => LOCAL.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "Локальный путь в сопоставлении удалённых путей должен быть абсолютным.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "Удалённый путь в сопоставлении не может заканчиваться пробельным символом.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "Удалённый путь в сопоставлении не может начинаться с пробельного символа.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "В строке сопоставления удалённых путей отсутствует локальный путь.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "В строке сопоставления удалённых путей отсутствует удалённый путь.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "Для этого плагина нет выполняющейся установки.",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "Эпизод не найден.",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED":
    "У вас нет доступа к этой библиотеке.",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "Внешняя учётная запись уже связана с другой идентичностью у поставщика.",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "Эта учётная запись уже привязана к другому пользователю.",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "Версия API внешнего приложения не поддерживается.",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "Не удалось определить версию внешнего приложения.",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "Внешнее приложение не сообщило версию API.",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST":
    "У URL источника недопустимый хост.",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "Сеанс импорта больше не существует. Подключитесь снова.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "URL источника принадлежит другому приложению.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID":
    "Недопустимый URL источника.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "URL источника не должен содержать строку запроса или фрагмент.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "Не удалось подключиться к приложению-источнику. Проверьте URL и что оно запущено.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "Приложение-источник отклонило ключ API.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "Слишком много запросов к приложению-источнику. Повторите попытку чуть позже.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "Приложение-источник не предоставляет ожидаемый API. Проверьте URL и его базовый путь.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "Приложение-источник вернуло ответ, который Scryer не смог прочитать.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "Приложение-источник вернуло больше данных, чем принимает Scryer.",
  "error.reason.RULE_IMPORT_INVALID_REQUEST":
    "Этот запрос на импорт правил недопустим.",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "Этот импорт уже запущен с другим источником. Начните новый импорт.",
  "error.reason.RULE_IMPORT_NOT_OWNED":
    "Этот импорт правил не существует или принадлежит другому пользователю.",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "Выполняется слишком много импортов правил. Дождитесь завершения одного из них.",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED":
    "Для этого источника требуется ключ API.",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer пока не может преобразовать правила из этого источника.",
  "error.reason.RULE_IMPORT_FETCH_FAILED":
    "Не удалось прочитать правила из приложения-источника.",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "В источнике больше правил, чем принимает один импорт.",
  "error.reason.RULE_IMPORT_INTERRUPTED":
    "Импорт правил был прерван до завершения.",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS":
    "Правило с таким именем уже существует, поэтому оно пропущено.",
  "error.reason.RULE_IMPORT_ITEM_FAILED":
    "Не удалось импортировать это правило.",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "Не удалось прочитать некоторые профили качества из источника.",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "Источник ссылается на больше подключённых приложений, чем читает один импорт.",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "Этот пользовательский формат использует условия, которые Scryer не может преобразовать, поэтому правило не сохранено.",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "Не удалось прочитать этот пользовательский формат, поэтому правило не сохранено.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "Профили качества оценивают этот формат по-разному, и Scryer не может сопоставить некоторые из них с одним профилем качества Scryer. Правило даёт 0, пока вы его не проверите.",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer не удалось подготовить импорт по собственным настройкам. Правила не сохранены.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "Оценка зависит от профиля качества Scryer с тем же именем.",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "Все профили качества оценивают этот формат в 0, поэтому правило даёт 0.",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "Эту группу правил не удалось перевести, поэтому она сохранена как заготовка, которую нужно доработать вручную.",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr вернул больше данных, чем читает один импорт.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "Не удалось прочитать группы правил Maintainerr.",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "Не удалось прочитать каталог правил Maintainerr.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "В Maintainerr больше групп правил, чем принимает один импорт.",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "Не удалось прочитать профили качества Sonarr или Radarr, которые вернул Maintainerr.",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "Эта версия внешнего приложения не поддерживается; требуется более новая основная версия.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "Нельзя назначить корневую папку библиотеки папкой тайтла.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "Невозможно сравнить папку с папкой, принадлежащей другому тайтлу.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "Невозможно проверить папку, принадлежащую другому тайтлу.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "Невозможно проверить папку тайтла.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "Невозможно определить путь к папке тайтла.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "Папка уже принадлежит другому тайтлу.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "Записанная папка тайтла является корнем библиотеки, а не папкой тайтла; сначала исправьте папку тайтла.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "Папка пересекается с папкой, принадлежащей другому тайтлу.",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "Нельзя назначить тайтлу папку за пределами корней его библиотеки.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "Путь восстановления из корзины пересекается с папкой другого тайтла; файлы в корзине сохранены.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "Путь восстановления из корзины находится за пределами текущей папки тайтла; разрешите изменение папки перед восстановлением.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "Этому тайтлу уже принадлежит другая папка.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "Папка тайтла изменилась во время сохранения. Обновите страницу и попробуйте снова.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "Путь к папке тайтла должен быть абсолютным и не содержать переходов к родительским каталогам.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "Диск или том, на котором находится папка тайтла, отсутствует.",
  "error.missingDriveNamed":
    "Папка тайтла {{titleFolder}} недоступна: диск или том {{missingDrive}} отсутствует.",
  "error.weaverVersionUnsupportedNamed":
    "Для торрентов требуется Weaver {{requiredVersion}} или новее; этот Weaver сообщает версию {{reportedVersion}}.",
  "error.unprovenLinkLeftBehindNamed":
    "Ссылку, созданную в месте назначения, не удалось подтвердить как источник и не удалось удалить, поэтому она осталась по пути {{leftBehindPath}}. Источник сохранён; проверьте этот путь перед повторной попыткой.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "Требуется путь к папке тайтла.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "Один из настроенных медиакорней пуст.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "Один из настроенных медиакорней не является каталогом.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "Один из настроенных медиакорней является символической ссылкой.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "Один из настроенных медиакорней недоступен.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "Один из настроенных медиакорней недоступен для чтения.",
  "error.reason.HTTP_API_EXPLORER_DISABLED": "Обозреватель API отключён.",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE":
    "Повторяющийся режим доступа к обозревателю API.",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID":
    "Недопустимый режим доступа к обозревателю API.",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "Сеанс обозревателя API изменился.",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "Для обозревателя API требуется веб-сеанс.",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID":
    "Недопустимый заголовок авторизации.",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND":
    "Не удалось найти пакет резервной копии.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "Недопустимая авторизация загрузки резервной копии.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "Требуется авторизация загрузки резервной копии.",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID":
    "Недопустимое имя файла резервной копии.",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND":
    "Не удалось найти метаданные резервной копии.",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "Передача билета загрузки резервной копии в строке запроса не допускается.",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID":
    "Недопустимый запрос загрузки релиза.",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "Исходные данные администратора по умолчанию изменились во время начальной настройки.",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "Ключ API с этим идентификатором поиска не управляется через окружение.",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Сеанс аутентификации аннулирован.",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED":
    "Учётная запись Emby отключена.",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "Администратор Emby не может получить список ключей API.",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID":
    "Недопустимый идентификатор аватара Emby.",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID":
    "Недопустимый базовый URL Emby.",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "Базовый URL Emby не может содержать сегменты пути.",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "Базовый URL Emby должен быть абсолютным URL HTTP(S) без учётных данных, строки запроса или фрагмента.",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Недопустимые учётные данные Emby Connect.",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "Учётная запись Emby Connect не имеет доступа к настроенному серверу.",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Не удалось войти через Emby Connect.",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID":
    "Недопустимые учётные данные Emby.",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID":
    "Недопустимые данные для аутентификации Emby.",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID":
    "Недопустимый URL конечной точки Emby.",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "Учётная запись Emby должна быть локальным администратором.",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "Идентификатор сервера Emby не соответствует сохранённому подключению.",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "Указанный URL не является сервером Emby.",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "Ключ API Emby недопустим или не позволяет получать список пользователей.",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "Не удалось проверить пользователя Emby.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "При привязке должны быть указаны идентификационные данные внешней учётной записи.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Не удалось найти внешнюю учётную запись.",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "Для создания ключа API Scryer учётная запись Jellyfin должна иметь права администратора.",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Недопустимые учётные данные администратора Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "Токен администратора Jellyfin не позволяет получать список ключей API.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "Ключ API Jellyfin недоступен.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "Недопустимый URL ключа API Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "Ключ API Jellyfin недопустим или не даёт доступа к списку пользователей.",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "Недопустимый URL аутентификации Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID":
    "Недопустимый базовый URL Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "Базовый URL подключения Jellyfin не должен содержать строку запроса или фрагмент.",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Недопустимые учётные данные Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "Сервер по указанному URL не представился сервером Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "Недопустимый URL системной информации Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "Недопустимый URL списка пользователей Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID":
    "Недопустимый ID пользователя Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "Ключ API Jellyfin недопустим или не позволяет получать список пользователей.",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "Недопустимый URL пользователя Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Не удалось проверить пользователя Jellyfin.",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "Нельзя удалить последний доступный способ входа.",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "Не удалось найти запрос проверки входа.",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "Недопустимый базовый URL медиасервера.",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "Для обновления медиасервера требуется ключ API.",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "Для сканирования каталога медиасервера требуется ключ API.",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "Для чтения сигнала медиасервера требуется идентификатор пользователя у поставщика.",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "Клиент OAuth отключён или недоступен.",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND":
    "Не удалось найти разрешение OAuth.",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "Сеанс удаления ключа доступа больше не актуален.",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "Сеанс регистрации ключа доступа больше не актуален.",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED":
    "Смена пароля больше не требуется.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID":
    "Недопустимый токен аутентификации Plex.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED":
    "Требуется токен аутентификации Plex.",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "Для обновления Plex необходимо выбрать сервер.",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "Для сканирования каталога Plex необходимо выбрать сервер.",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "Учётная запись Plex не имеет доступа к настроенному серверу.",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "Токен Plex недопустим или не позволяет получать список пользователей.",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "Сеанс замены кодов восстановления больше не актуален.",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND":
    "Не удалось найти запрос TOTP.",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND":
    "Не удалось найти данные для аутентификации TOTP.",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "Сеанс отключения TOTP больше не актуален.",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "Сеанс настройки TOTP больше не актуален.",
  "error.reason.IDENTITY_USER_NOT_FOUND": "Не удалось найти пользователя.",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND":
    "Не удалось найти настройки интерфейса пользователя.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "Не удалось найти запрос WebAuthn.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "Не удалось найти учётные данные WebAuthn.",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "Активный поток импорта не найден.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "При поиске архивов превышено ограничение числа каталогов или глубины вложенности.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "При поиске архивов превышено ограничение числа элементов.",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "Элемент архива выходит за пределы каталога распаковки.",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "Архивы загрузки распаковываются; импорт ждёт их.",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "Папка распаковки загрузки содержит то, что Scryer для неё не создавал; она оставлена как есть. Освободите её и повторите импорт.",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "Предыдущая распаковка архивов загрузки не удалась; следующая попытка ещё не наступила.",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "Не удалось распаковать архивы загрузки; импорт повторит попытку позже.",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Распаковка архивов загрузки заняла слишком много времени; импорт повторит попытку позже.",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "Архивы загрузки не удалось распаковать ни с одной попытки; повторите импорт, чтобы попробовать снова.",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "Распаковка архивов загрузки была заблокирована ранее; повторите импорт, чтобы попробовать снова.",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "Загружено, но файл оказался не лучше того, что уже есть в библиотеке. Заблокировано на всех индексаторах, чтобы не загружать его снова.",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "Для извлечения архива нужно определить место назначения импорта до подготовки результата.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "Архив содержит архивы с вложенностью более 2 уровней.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "Архив содержит более 16 вложенных архивов.",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "Архив сопоставлен с тайтлом, но извлечённые файлы не удалось переместить в место назначения тайтла без копирования.",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "Каталог вывода архива находится вне промежуточной рабочей области.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "Плагин архивов не поддерживает извлечение этого формата архива.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "Выходной файл манифеста плагина архивов не является обычным файлом.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "Манифест плагина архивов указывает другой размер для извлечённого файла.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "Результат работы плагина архивов содержит символическую ссылку.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "Результат работы плагина архивов содержит слишком много каталогов.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "Результат работы плагина архивов содержит слишком много элементов.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "Результат работы плагина архивов содержит слишком много файлов.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "Вывод плагина архивов превышает ограничение в 2 ТиБ.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "Результат работы плагина архивов не является обычным файлом.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "Результат работы плагина архивов слишком велик.",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "Архив сопоставлен с тайтлом, но его не удалось повторно извлечь в место назначения тайтла.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "Источник архива находится внутри собственного каталога извлечения.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "Метаданные источника архива указывают за пределы каталога источника.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "Метаданные источника архива превышают ограничение числа элементов.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "Метаданные источника архива должны указывать на обычный файл.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "Источник архива не является обычным каталогом.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "Источник архива не должен быть символической ссылкой.",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "Промежуточный каталог вывода архива не пуст.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Результаты проверки импорта из Sonarr или Radarr больше недоступны. Запустите проверку ещё раз.",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "Импорт изменился во время запроса повторной попытки; обновите его историю.",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "У записанной операции очистки нет корректной привязки к маршрутизации.",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "Указатель объекта очистки используется повторно или его идентичность неоднозначна.",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID":
    "Записанное состояние очистки недопустимо.",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "Удаление корня вывода клиента загрузки запрещено.",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "Удаление данных клиента загрузки запрещено: они пересекаются с настроенным корнем библиотеки.",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "Клиент не сообщает о завершённой загрузке; повторная попытка импорта не может перезапустить неудавшуюся или активную загрузку.",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "ID задания клиента теперь относится к другой загрузке; используйте ручной импорт для сохранённых файлов.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "Указанный клиентом файл субтитров не является обычным файлом.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "Указанный клиентом файл субтитров является точкой повторной обработки.",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "Клиент вернул другие идентификационные данные загрузки; обновите данные и повторите попытку.",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "Завершённая загрузка ещё не обнаружена; повторно освободите её после обнаружения.",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "У завершённого источника нет достоверных идентификационных данных загрузки; используйте ручной импорт.",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "Копия оставлена в месте назначения: исходный файл больше не содержит этих данных.",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "Не удалось определить, не является ли существующее место назначения самим исходным файлом. Ничего не удалено. Если указан путь сохранения, исходный файл находится там, а не на своём месте.",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "Существующее место назначения — это сам исходный файл, поэтому удаление источника удалило бы единственную копию. Ничего не удалено.",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "В месте назначения уже есть файл, который не был помещён этим импортом. Ничего не заменено.",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "Цели импорта диска должны в точности соответствовать явно заданным сопоставлениям эпизодов.",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "Выбор содержимого диска не может включать отдельную цель эпизода или фильма сериала.",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "Недопустимый выбор содержимого диска или превышено ограничение числа сопоставлений.",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "Тайтлы диска требуют отдельных явно заданных сопоставлений с одиночными эпизодами.",
  "error.reason.IMPORT_DISK_FULL":
    "Недостаточно места на диске для импорта файла.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED":
    "Эта загрузка уже импортируется.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "Обработка загрузки уже завершена; обновите её историю.",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "Эта загрузка ожидает сверки состояния повторного импорта.",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "Загрузка занята или импорт изменился; обновите данные и повторите попытку.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Завершённая загрузка клиента недоступна для очистки данных.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "Настройки клиента загрузки больше не соответствуют этому источнику; используйте ручной импорт.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND": "Клиент загрузки не найден.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "В сопоставлении путей клиента загрузки указан непригодный локальный корневой каталог.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "Контрольная точка очистки данных клиента загрузки не является каталогом.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "Для очистки данных клиента загрузки требуется настроенный идентификатор клиента.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "Путь к данным клиента загрузки должен быть абсолютным.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "Путь к данным клиента загрузки не является файлом, каталогом или символической ссылкой.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "Путь к данным клиента загрузки находится вне корня вывода клиента.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "Путь к данным клиента загрузки проходит через символическую ссылку.",
  "error.reason.IMPORT_DOWNLOAD_FAILED":
    "Загрузка завершилась с ошибкой; повторите загрузку перед импортом.",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "Загрузка содержит более 256 наборов архивов.",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "У этой загрузки пока нет устойчивых идентификационных данных; её источники остаются удержанными.",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "У импорта этой загрузки нет тайтла, по которому можно разрешить освобождение её источников.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "Каталог данных загрузки больше не является настоящим каталогом.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "В каталоге данных загрузки слишком много элементов для безопасной инвентаризации.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "Элемент инвентаризации данных загрузки не является безопасным относительным путём.",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "Не удалось определить текущее состояние загрузки в клиенте; повторите попытку, когда его история станет доступна.",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "Эта загрузка ещё импортируется; освободите её источники после завершения импорта.",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "У вас нет доступа ни к одной библиотеке.",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED": "Не удалось загрузить эпизод.",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "Эпизод не найден.",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "Для дисков с эпизодами требуется сопоставление воспроизводимых тайтлов; диски с фильмами нельзя сопоставлять с эпизодами.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "В настройке внешнего импорта одна и та же запись указана несколько раз.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "Повторяется instanceId настройки внешнего импорта.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "Черновик секретных данных настройки внешнего импорта не может быть пустым; вместо этого удалите черновик.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "Секрет в настройке внешнего импорта слишком длинный.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "Секрет в настройке внешнего импорта не может быть пустым.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "Настройка внешнего импорта поддерживает не более 500 переопределений каждого вида.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "Настройка внешнего импорта поддерживает не более 25 ключей API экземпляров.",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "Рабочий каталог распакованного архива недоступен.",
  "error.reason.IMPORT_FILE_NOT_FOUND": "Исходный файл не найден.",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "Данные файла изменились после импорта; источник и запись в клиенте сохранены.",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "Для очистки данных файла требуется подтверждённое сохранённое владение со стороны задания.",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "Принадлежность данных файла не подтверждена; источник и запись в клиенте сохранены.",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "Не удалось определить запрос на скачивание, из которого появилась эта загрузка; повторите освобождение, когда он станет доступен.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "У импортированного видео нет имени файла без расширения.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "У импортированного видео нет родительского каталога.",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "Недостаточно выделенного дискового пространства для субтитров сцены; рабочий каталог сохранён.",
  "error.reason.IMPORT_IO_FAILED":
    "Операция с файловой системой завершилась с ошибкой.",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED":
    "У вас нет доступа к этой библиотеке.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "Идентификаторы кандидатов для ручного импорта должны быть уникальными.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "Требуется идентификатор кандидата для ручного импорта.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "Требуется хотя бы один кандидат для ручного импорта.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "Эпизод, выбранный для ручного импорта, не принадлежит этому тайтлу.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "Целевой эпизод ручного импорта недоступен.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "У файла ручного импорта должно быть имя.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Файл ручного импорта находится за пределами доверенного корневого каталога источника.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Путь к файлу ручного импорта находится за пределами доверенного корневого каталога источника.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "Файл ручного импорта недоступен.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Сопоставление ручного импорта может указывать на эпизод или на связанный фильм, но не на оба сразу.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Сопоставление ручного импорта должно указывать на эпизод или связанный фильм.",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "Путь ручного импорта недоступен.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "Инициатор запроса ручного импорта больше не существует.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "В запросе ручного импорта не указан инициатор.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "Фильм сериала, выбранный для ручного импорта, не принадлежит этому тайтлу.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "Целевой фильм сериала для ручного импорта недоступен.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "Канонические идентификационные данные загрузки источника ручного импорта конфликтуют с существующими.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE":
    "Источник ручного импорта не является файлом.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "Корень источника ручного импорта не является файлом или каталогом.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "Требуется корень источника ручного импорта.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "Корень источника ручного импорта недоступен.",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Тайтл ручного импорта не соответствует запросу Scryer, по которому была получена эта загрузка.",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "Выбранный вручную тайтл не совпадает с тайтлом, для которого была отправлена эта загрузка.",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "Сопоставленный эпизод диска больше не принадлежит тайтлу импорта.",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Медиафайл изменился до публикации метаданных импорта.",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND": "Медиафайл не найден.",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "Невозможно безопасно обновить этот файл: не удалось определить ни одного настроенного медиакорня.",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "Несколько субтитров сцены сопоставлены с одним путём назначения; источники сохранены.",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "Этой загрузкой владеет более новая попытка импорта; обновите её историю.",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES":
    "Этот импорт не удерживает свои источники.",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "Нет завершённой попытки импорта для повтора; используйте ручной импорт.",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "Идентификационные данные очистки NZBGet изменились.",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "Удаление истории NZBGet приведёт к удалению сохранённых или непроверенных данных.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "Родительский каталог для встроенного удаления NZBGet недоступен.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "Путь для встроенного удаления NZBGet не подтверждён.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "Данные NZBGet для очистки этой загрузки больше недоступны.",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "Обновление запрещено: старый файл находится вне текущих медиакорней; оставьте старый корень в настройках, пока существующие файлы не будут перемещены, заменены или удалены.",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "Принадлежность каталога данных не подтверждена; удаление общего каталога запрещено.",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "Данные пересекаются с корневым каталогом корзины.",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "Путь к данным клиента загрузки не должен быть корнем файловой системы или содержать переходы за пределы каталога.",
  "error.reason.IMPORT_PERMISSION_DENIED":
    "Файловая система отказала в доступе при импорте.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Результаты проверки импорта из Prowlarr больше недоступны. Запустите проверку ещё раз.",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "Запись импорта конфликтует с идентификационными данными завершённого источника; используйте ручной импорт.",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "Обновление запрещено: не удалось определить настройки корзины для корня старого файла.",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "Замена старого файла при обновлении запрещена: это не обычный файл.",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "Освобождение этих источников также освободит импорт тайтла, для которого у вас может не быть права разрешать проблемы импорта.",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "Импорт не найден.",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "Эта повторная попытка импорта уже выполняется или ожидает сверки состояния.",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND":
    "Запись повторного импорта не найдена.",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "Автоматические повторы импорта остановлены: повторные попытки не дали результата. Повторите импорт после устранения причины.",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Сохранённый выбор содержимого диска изменился до публикации метаданных импорта.",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "Превышен предельный суммарный размер субтитров сцены; рабочий каталог сохранён.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "Контекст доставки субтитров сцены недоступен.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "По пути назначения субтитров сцены уже есть файл с другим содержимым; источник сохранён.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "Превышен лимит элементов каталога субтитров сцены.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "Превышен лимит вложенности каталогов субтитров сцены.",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "Превышен лимит числа файлов субтитров сцены; рабочий каталог сохранён.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "Дескриптор субтитров сцены указывает за пределы принадлежащего им рабочего каталога или является точкой повторной обработки.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "Путь дескриптора субтитров сцены содержит недопустимую последовательность UTF-16.",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "Субтитры сцены находятся за пределами принадлежащего им рабочего каталога.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "Субтитры сцены не являются обычным файлом с ограниченным размером.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "Субтитры сцены не являются обычным файлом.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "Недопустимый компонент пути к субтитрам сцены.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "Путь к субтитрам сцены содержит символическую ссылку.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID":
    "Недопустимый путь к субтитрам сцены.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "В пути к субтитрам сцены нет имени файла.",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "Превышен предельный размер субтитров сцены.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "Для подготовки субтитров сцены требуется принадлежащий заданию рабочий каталог архива.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "Рабочий каталог подготовки субтитров сцены недоступен.",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "Идентификационные данные рабочего каталога субтитров сцены изменились.",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "Для скриптов, запускаемых по расписанию, требуется расписание.",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "Скрипт не найден.",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "Триггер скрипта нельзя изменить после его создания.",
  "error.reason.IMPORT_SOURCE_JOB_FAILED":
    "Загрузка источника завершилась с ошибкой.",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE":
    "Источник ручного импорта недоступен.",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "Повторить можно только неудавшиеся или пропущенные импорты.",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "Замена старого файла при обновлении запрещена: это символическая ссылка.",
  "error.reason.IMPORT_UNAVAILABLE": "Этот импорт больше нельзя отменить.",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH":
    "Небезопасный путь элемента архива.",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "Существующий файл сохранён: подготовка его замены не удалась.",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "Замена улучшенной версией запрещена: путь к корзине небезопасен.",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "У вас нет разрешения на это действие.",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "Похоже, вместо API-ключа указана замаскированная заглушка — введите настоящий ключ.",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "Назначьте индексатор для проверки HTTP/3 CONNECT через его адрес назначения.",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "Базовый URL не должен содержать встроенные учётные данные.",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED":
    "Базовый URL должен содержать хост.",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "Базовый URL должен использовать http или https.",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "Прокси для решения проверок не принимают имя пользователя или пароль.",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED":
    "Требуется идентификатор клиента.",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED":
    "Имя клиента не может быть пустым.",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED": "Требуется тип клиента.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "Эта загрузка уже обрабатывается.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "Загрузка уже разрешена; игнорировать нечего.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "Недопустимые настройки клиента загрузки.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "Настройки клиента загрузки не найдены.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "Клиент загрузки поддерживает не все семейства протоколов, которые требуются индексатору.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "Этот клиент загрузки не поддерживает повторные попытки с паролем.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "Нужно указать хотя бы одно поле клиента загрузки.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "Требуется идентификатор элемента клиента загрузки.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "Требуется имя клиента загрузки.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Этот тип клиента загрузки не поддерживается.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "Текущее состояние этой загрузки не позволяет импортировать её вручную.",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Запрос на загрузку не найден.",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE":
    "Загрузка больше недоступна для ручного импорта.",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "Включите этот прокси перед проверкой исходящего маршрута.",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "Обязательное поле не заполнено.",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "Не удалось завершить обработку удерживаемых источников.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "Адрес HTTP/3 CONNECT должен иметь вид https://host[:port] без пути, строки запроса и фрагмента.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "Для HTTP/3 CONNECT требуется адрес с протоколом https.",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "Базовый URL HTTP-прокси должен использовать http или https.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "Требуется идентификатор настроек индексатора.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID":
    "Недопустимые настройки индексатора.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "Настройки индексатора должны быть объектом JSON.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND":
    "Настройки индексатора не найдены.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "Проверка подключения к индексатору не вернула корректный документ Newznab caps.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "Проверка подключения к индексатору завершилась с ошибкой.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "Не удалось связаться с индексатором.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "Требуется URL подключения к индексатору.",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "Этот индексатор не поддерживает торренты, поэтому ему нельзя назначить профиль раздачи.",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "Нужно указать хотя бы одно поле индексатора.",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED":
    "Требуется идентификатор индексатора.",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED":
    "Имя индексатора не может быть пустым.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "Плагин индексатора объявляет больше одного поля URL подключения.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "Поставщик индексатора не объявляет поддерживаемое семейство протоколов.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "Этот тип поставщика индексатора не поддерживается.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "Провайдер индексатора недоступен.",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED":
    "Индексатор отклонил запрос.",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Настройки индексатора изменились во время проверки; обновите данные и повторите проверку.",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED":
    "У вас нет доступа к этой библиотеке.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "Управляемые дочерние индексаторы нельзя синхронизировать напрямую.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "Управляемые дочерние индексаторы контролируются синхронизацией родительского индексатора.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "Управляемые дочерние индексаторы контролируются синхронизацией родительского индексатора и не могут редактироваться напрямую.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "Для управляемого дочернего индексатора требуется дочерний ключ.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "Для управляемого дочернего индексатора требуется родительский индексатор.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "В плане управляемых дочерних индексаторов один и тот же ключ указан несколько раз.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Каждой записи управляемого дочернего индексатора нужен дочерний ключ.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "Управляемому дочернему индексатору требуется имя.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "Управляемому дочернему индексатору требуется тип поставщика.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "В маршрутизации управляемых дочерних индексаторов одна и та же область указана несколько раз.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "Область маршрутизации управляемого дочернего индексатора не поддерживается.",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "Управляемые индексаторы не могут использовать прокси; решением проверок занимается управляющее приложение.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "Кандидат для ручного импорта недоступен.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "Файлы ручного импорта больше недоступны.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "Выбор для ручного импорта изменился; откройте окно импорта заново.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "Тайтл, выбранный для ручного импорта, недоступен.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "Выбор для ручного импорта недоступен; откройте окно импорта заново.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Тайтл ручного импорта не соответствует запросу Scryer, по которому была получена эта загрузка.",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "Сопоставленный клиент загрузки больше не существует.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "Максимальное число запросов в минуту должно быть не меньше 1; оставьте поле пустым, чтобы не ограничивать число запросов.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "Максимальное число запросов в минуту задаётся для каждого управляемого индексатора, а не для индексатора, который их синхронизирует.",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "Достигнут заданный для этого индексатора месячный лимит запросов.",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "Достигнут заданный для этого индексатора месячный лимит загрузок.",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "Не удалось надёжно проверить месячный расход индексатора; запрос отклонён.",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "Месячные лимиты запросов и загрузок должны быть положительными целыми числами или пустыми.",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "Нижний предел минимального числа сидов не может быть отрицательным.",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "Запись DNS не является адресом DNS-сервера; строка `DNS` принимает IP-адреса.",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "Для этого типа поставщика нет клиента управления индексаторами.",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "Для этого типа поставщика нет поставщика индексаторов.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "Парольная фраза закрытого ключа используется только в SSH-туннелях.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "Закрепление ключа хоста доступно только для прокси через SSH-туннель.",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "Закрытый ключ используется только в туннелях.",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "Для повторной попытки с паролем требуется точно указанный клиент загрузки.",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "Плагин вернул недопустимые поля настроек.",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "Закрытый ключ должен быть блоком PEM, начинающимся с -----BEGIN и заканчивающимся на -----.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "Этот тип поставщика не поддерживает синхронизацию управляемых дочерних индексаторов.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED":
    "Тип провайдера не может быть пустым.",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Индексаторы Prowlarr не могут использовать средства решения проверок; обработкой проверок занимается Prowlarr.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "Родительским элементам управления Prowlarr нельзя назначить профиль сидирования.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "Родительские элементы управления Prowlarr нельзя сопоставить с клиентом загрузки.",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "Прокси этого типа не используют протокол средства решения проверок.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "Базовый URL прокси должен содержать хост.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "Базовый URL прокси недействителен. Введите полный URL с поддерживаемой схемой, хостом и портом.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED":
    "Требуется базовый URL прокси.",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "Настройки прокси не найдены.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "Прокси назначен включённым клиентам загрузки.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "Прокси назначен включённым индексаторам.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "Настройки прокси назначены одному или нескольким клиентам загрузки.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "Настройки прокси назначены одному или нескольким индексаторам.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED":
    "Требуется идентификатор настроек прокси.",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND":
    "Настройки прокси не найдены.",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID":
    "Недопустимые учётные данные прокси.",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Прокси отключён для этого клиента загрузки.",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "Прокси отключён для этого индексатора.",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "Нужно указать хотя бы одно поле прокси.",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED": "Требуется имя прокси.",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "Для указания пароля прокси требуется имя пользователя.",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "Тайм-аут прокси должен быть от 1 до 120 секунд.",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "Базовый URL прокси не должен содержать учётные данные; используйте поля имени пользователя и пароля.",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "Удалённое разрешение DNS-имён применимо только к SOCKS-прокси.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "Нужно указать хотя бы одно поле профиля сидирования.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "Требуется идентификатор профиля сидирования.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND":
    "Профиль сидирования не найден.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "Профиль раздачи всё ещё назначен индексатору или клиенту загрузки.",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "Прокси SOCKS4 не передают учётные данные; для прокси с аутентификацией используйте SOCKS5.",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "Базовый URL прокси SOCKS4 должен использовать socks4 или socks4a.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "Схемы socks5h:// и socks4a:// разрешают имена на прокси. Чтобы разрешать их локально, используйте socks5:// или socks4://.",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "Базовый URL прокси SOCKS5 должен использовать socks5 или socks5h.",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID":
    "Не удалось прочитать закрытый ключ SSH.",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "SSH-туннели не принимают пароли; используйте закрытый ключ Ed25519 или ML-DSA.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "Для SSH-туннелей требуется закрытый ключ Ed25519 или ML-DSA.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "Для SSH-туннелей требуется имя пользователя.",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "Базовый URL SSH-туннеля должен использовать ssh.",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "Сохранённый протокол прокси не соответствует его провайдеру.",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "Тестовый URL должен использовать HTTP или HTTPS и не содержать учётных данных.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "Эта отслеживаемая загрузка сейчас обрабатывается.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND":
    "Отслеживаемая загрузка не найдена.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "Игнорировать можно только загрузку, импорт которой заблокирован или завершился ошибкой.",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE":
    "MTU туннеля вне допустимого диапазона.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "Недопустимый адрес интерфейса WireGuard.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "Для туннелей WireGuard требуется хотя бы один адрес интерфейса; скопируйте строку `Address` из конфигурации WireGuard (например, `10.6.0.2/32`).",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "Базовый URL WireGuard должен использовать wireguard.",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "Открытый ключ узла, предварительно согласованный ключ, адреса туннеля, DNS-серверы, MTU и keepalive используются только в туннелях WireGuard.",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID":
    "Недопустимые ключи WireGuard.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "Туннели WireGuard проходят аутентификацию по ключам, а не по имени пользователя и паролю.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "У туннелей WireGuard нет ключа хоста, который можно сбросить.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "Для туннелей WireGuard требуется открытый ключ узла из раздела `[Peer]`.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "Для туннелей WireGuard требуется закрытый ключ; ключи WireGuard — это 32 байта в base64, в точности как их выводит `wg genkey` (44 символа, оканчивающиеся на `=`).",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "Задания захвата релиза необходимо запускать через мутацию захвата.",
  "error.reason.JOB_TASK_FAILED":
    "Запрошенная фоновая задача завершилась с ошибкой.",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "Задания поиска для получения релизов необходимо запускать через мутацию поиска для получения релизов.",
  "error.reason.JOB_ACTION_PERMISSION_DENIED":
    "У вас нет разрешения на это действие.",
  "error.reason.JOB_ALREADY_RUNNING": "Это задание уже выполняется.",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "Задания обновления приложения необходимо запускать через мутацию обновления приложения.",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN":
    "Кодирование изображений завершает работу.",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "Фоновое обновление библиотеки временно отключено.",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "В запуске пользовательского задания не указан скрипт.",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "Для запуска пользовательского задания требуется идентификатор запускаемого скрипта с расписанием.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "Для инкрементального обнаружения требуется активное поколение.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "Для инкрементального обнаружения требуется предыдущий отпечаток.",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "Очистка корзины уже выполняется.",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN":
    "Фоновое заполнение полных хешей завершает работу.",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED":
    "У вас нет доступа к этой библиотеке.",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "Задания удаления библиотек запускаются удалением библиотеки.",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "Операции с расположением необходимо запускать через мутацию операции с расположением.",
  "error.reason.JOB_IMPORT_JOBS_INVALID":
    "Импорт начинается, когда загрузка завершена или ручной импорт поставлен в очередь.",
  "error.reason.JOB_SERVICE_PASS_JOBS_INVALID":
    "Этот проход запускается, когда его выполняет соответствующая фоновая служба.",
  "error.reason.JOB_OWN_FLOW_JOBS_INVALID":
    "Это задание запускается со своего экрана, а не из списка заданий.",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "Задания удаления медиафайлов необходимо запускать через мутацию удаления медиафайлов.",
  "error.reason.JOB_NO_LIBRARIES": "У этого задания нет библиотек для запуска.",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "Это задание может запускаться только по настроенному расписанию.",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "Восстановление этого элемента корзины запрещено: его исходный путь находится вне корней библиотеки.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "Пакет операций с корзиной не может включать один элемент более одного раза.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "Пакеты операций с корзиной ограничены 250 элементами.",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "Выберите хотя бы один элемент корзины.",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND": "Элемент корзины не найден.",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "Для этого элемента корзины уже выполняется операция.",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "Задания окончательного удаления из корзины необходимо запускать через мутацию корзины.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "Для этого элемента корзины уже выполняется восстановление.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "Для одного из выбранных путей назначения уже выполняется восстановление из корзины.",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "Задания восстановления из корзины необходимо запускать через мутацию восстановления из корзины.",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "Предварительный просмотр восстановления из корзины устарел; заново проверьте выбранный способ разрешения конфликта.",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "Замена места восстановления запрещена: это не обычный файл.",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "Замена файла запрещена: корзина недоступна.",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "Путь назначения восстановления изменился после подтверждения; просмотрите этот элемент и повторите попытку.",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "Этот скрипт по расписанию уже выполняется.",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED":
    "Этот запланированный скрипт отключён.",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "Этот запланированный скрипт больше не существует.",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "Скрипт не найден.",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT":
    "Этот скрипт не является запланированным скриптом.",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "Выбранные элементы корзины не могут иметь один и тот же путь назначения восстановления.",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "Выберите файлы, сезоны или тайтлы для обновления оценок.",
  "error.reason.JOB_SYMLINK_REFUSED":
    "Замена места восстановления запрещена: это символическая ссылка.",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "Задания удаления тайтлов необходимо запускать через мутацию удаления тайтлов.",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "Задания переименования тайтлов необходимо запускать через мутацию переименования.",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "У вас нет разрешения на просмотр корзины.",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "Достигнут предел глубины автоматического обнаружения тайтлов.",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE":
    "Размер пакета должен быть положительным.",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "Коллекция не принадлежит этому тайтлу.",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "Одна из настроенных корневых папок некорректна.",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "Библиотеки по умолчанию нельзя удалить.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Для этого типа медиа нет библиотеки по умолчанию.",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "Выберите тип мониторинга по умолчанию, который поддерживает эта библиотека.",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "Удаление каталога при удалении одного файла запрещено.",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "Удаление этого пути запрещено: он находится вне настроенных корневых папок.",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "Удаление этого пути запрещено: у него нет родительского каталога.",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING":
    "Эта библиотека уже удаляется.",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "Папка назначения содержит границу другого тайтла или тайтла с неустановленной принадлежностью.",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "Восстановление этого файла из корзины запрещено: место назначения занято.",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "Недопустимая необязательная группа в шаблоне папки эпизода.",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID":
    "Недопустимый шаблон папки эпизода.",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED":
    "Требуется хотя бы один идентификатор эпизода.",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED":
    "Необходимо выбрать хотя бы один эпизод.",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND":
    "Внешние субтитры не найдены.",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "Не удалось прикрепить файл ожидающего импорта к выбранному фильму.",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "Не удалось привязать файл ожидающего импорта к выбранным эпизодам.",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "В папке назначения уже есть папки других тайтлов; это группирующая папка, а не папка тайтла.",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "Папки с конфликтами принадлежности нельзя привязать или присвоить.",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "Перед сканированием связанной папки требуется явно разрешить вопрос её принадлежности.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "Файл для удаления по правилам жизненного цикла изменился; требуется повторная оценка.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "Отпечаток удаления по правилам жизненного цикла изменился.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "Объекты удаления по правилам жизненного цикла изменились; требуется повторная оценка.",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND": "Медиафайл не найден.",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "Идентификационные данные медиа конфликтуют с предложенной папкой тайтла.",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "Удаление или восстановление этого файла запрещено: нет доступных настроенных медиакорней.",
  "error.reason.LIBRARY_NAME_REQUIRED": "Требуется имя библиотеки.",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "Нет настроенных корневых папок, доступных для безопасного удаления.",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "У этого тайтла есть файлы, поэтому его нумерация в библиотеке меняется только вместе с переименованием, которое их перемещает.",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "Этот ожидающий импорт не ждёт выбора нумерации библиотеки.",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "Некоторые файлы нельзя переместить под новую нумерацию, поэтому она не изменена.",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "Не удалось сохранить раскладку эпизодов для этой нумерации, поэтому нумерация и файлы оставлены как есть.",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "Нумерация изменена, но раскладку эпизодов сохранить не удалось, а прежнюю нумерацию вернуть не получилось. Файлы не перемещены.",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "Один или несколько выбранных эпизодов не принадлежат целевому тайтлу.",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "В список блокировки можно добавить только загруженные субтитры, связанные с провайдером.",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE":
    "Принадлежащая тайтлу папка недоступна.",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT":
    "Путь не может выходить за пределы своего корня.",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "Путь или шаблон именования содержит недопустимый компонент пути; используйте только относительные непустые компоненты без «.» и «..».",
  "error.reason.LIBRARY_PATH_INVALID": "Путь должен быть абсолютным.",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY":
    "Путь библиотеки не является каталогом.",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "Удаление или восстановление этого пути запрещено: он находится вне настроенных медиакорней.",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "Этот ожидающий импорт уже разрешается.",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "В каталоге ожидающего импорта нет файлов для прикрепления.",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "Для ожидающего импорта не определён тайтл.",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "Файл ожидающего импорта недоступен.",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED":
    "Требуется идентификатор ожидающего импорта.",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "Слишком много ожидающих импортов для игнорирования за один раз.",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND":
    "Ожидающий импорт не найден.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "Путь ожидающего импорта указывает на папку, а не на файл, поэтому его нельзя привязать к эпизодам; устаревшая связь с тайтлом удалена. Обновите список ожидающих импортов и снова прикрепите папку к тайтлу.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID":
    "Путь ожидающего импорта отсутствует или недопустим.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE":
    "Путь ожидающего импорта не является файлом.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "Путь ожидающего импорта не является файлом или каталогом.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "У пути ожидающего импорта нет родительской папки.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "Путь ожидающего импорта недоступен.",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "Для ожидающего импорта требуется явная привязка к эпизодам.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "В сохранённом пути к медиа не указана папка.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Сохранённый путь к медиа находится за пределами папки, принадлежащей его тайтлу.",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Сохранённый путь к субтитрам находится за пределами папки, принадлежащей их тайтлу.",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "Перемещение этого файла в корзину запрещено: путь корзины небезопасен.",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "Идентификатор элемента корзины не является допустимым непрозрачным идентификатором.",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "Удаление или восстановление этого файла запрещено: это не обычный файл.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "Для этого типа медиа переименование отключено.",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING":
    "Для этого тайтла уже выполняется переименование.",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP":
    "Папки выбранных тайтлов пересекаются.",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "Предлагаемый путь переименования находится за пределами корневого каталога библиотеки.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "Файлы изменились после предпросмотра переименования. Откройте предпросмотр ещё раз.",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "Запрошенная категория не соответствует категории тайтла.",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND": "Библиотека не найдена.",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "Для этого типа медиа не настроены корни библиотеки.",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "Этот корень библиотеки уже используется другой библиотекой.",
  "error.reason.LIBRARY_ROOT_CANNOT_USED":
    "Этот корень библиотеки нельзя использовать.",
  "error.reason.LIBRARY_ROOT_DUPLICATED":
    "Корневые каталоги внутри библиотеки должны быть уникальными.",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "Одна и та же корневая папка указана дважды. Оставьте по одной записи для каждой папки.",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "Корневые папки, подтверждённые к удалению, больше не совпадают с сохранением. Перезагрузите библиотеку и повторите попытку.",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "Это сохранение удалит неподтверждённые корневые папки. Перезагрузите библиотеку и проверьте папки перед сохранением.",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "Эта папка уже является корневой папкой библиотеки. Оставьте существующую корневую папку вместо повторного добавления.",
  "error.reason.LIBRARY_ROOT_REQUIRED":
    "Для библиотеки требуется хотя бы одна корневая папка.",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "Тайтл в удаляемой корневой папке занят перемещением или удалением. Повторите попытку после его завершения.",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING":
    "Сканирование библиотеки уже выполняется.",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "Сеанс сканирования библиотеки нельзя отменить.",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "Эта папка не является допустимой границей тайтла для сканирования.",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND":
    "Сеанс сканирования библиотеки не найден.",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED":
    "Сканирование библиотеки для этой категории не поддерживается.",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "Удаление по правилу с ограниченной областью действия не может удалять каталоги.",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "Выбранная папка является группирующей или содержит смешанную структуру тайтлов; выберите папку тайтла с его медиафайлами.",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "Удаление или восстановление этого файла запрещено: это символическая ссылка.",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "Шаблон именования содержит непарную фигурную скобку.",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "Шаблон именования должен содержать токен идентификации.",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "Необязательная группа шаблона недопустима.",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED": "Требуется шаблон переименования.",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "В шаблоне именования используется неподдерживаемый токен.",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "Тайтл уже существует в этой библиотеке.",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY":
    "Каталог тайтла не является каталогом.",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "Папка тайтла пересекается с другим тайтлом; удаление медиа запрещено.",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED":
    "Требуются идентификационные данные тайтла.",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "В запросе переименования повторяется идентификатор тайтла.",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "Сканирование библиотеки тайтла поддерживается только для тайтлов с эпизодами.",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER":
    "У тайтла нет принадлежащей ему папки.",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA":
    "У тайтла нет зарегистрированных медиафайлов.",
  "error.reason.LIBRARY_TITLE_REQUIRED":
    "Для переименования требуется хотя бы один тайтл.",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "Незакрытый токен папки эпизода.",
  "error.reason.LIST_ACCOUNT_DISABLED": "Учётная запись отключена.",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND":
    "Связь с учётной записью списков не найдена.",
  "error.reason.LIST_ACCOUNT_NOT_FOUND": "Учётная запись списков не найдена.",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Для добавления и поиска требуется разрешение на управление тайтлами.",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK":
    "Не удалось начать привязку учётной записи.",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Для изменения действий при выходе из списка требуется разрешение на управление тайтлами.",
  "error.reason.LIST_EXCLUSION_NOT_FOUND": "Исключение из списка не найдено.",
  "error.reason.LIST_OWNER_DISABLED": "Владелец списка отключён.",
  "error.reason.LIST_OWNER_NOT_FOUND": "Владелец списка не найден.",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "Личные списки не разрешены для этого участника.",
  "error.reason.LIST_PROVIDER_NOT_FOUND": "Провайдер списков не найден.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "Учётная запись этого списка изменилась во время запроса. Обновите страницу и повторите попытку.",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND": "Подписка на список не найдена.",
  "error.reason.LIST_TITLE_NOT_FOUND": "Тайтл не найден.",
  "error.reason.LIST_USER_NOT_FOUND": "Пользователь не найден.",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "Каталог не может сопоставить файл вне записанной папки тайтла. Сначала исправьте сопоставление папки.",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "Путь в каталоге для этого тайтла неоднозначен. Исправьте сопоставление папки, прежде чем перемещать его.",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "В подтверждённом плане нет инструкций для этого тайтла.",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "Не удалось сравнить файлы. Убедитесь, что они доступны для чтения, и повторите попытку; источник сохранён.",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "Файл назначения изменился во время сравнения. Источник сохранён; повторите попытку, когда файлы перестанут изменяться.",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "Копия в месте назначения больше не содержит данные, тождественность которых источнику была подтверждена при этом перемещении. Источник сохранён; повторите попытку, чтобы сравнить файлы заново.",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "В месте назначения недостаточно свободного места для этого файла. Источник сохранён; освободите место и повторите попытку.",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "Промежуточный путь назначения занят файлом, который это перемещение не записывало. Оба файла сохранены; переместите или удалите этот файл и повторите попытку.",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer не может записать этот файл в место назначения. Источник сохранён; проверьте права доступа к папке и повторите попытку.",
  "error.reason.LOCATION_DESTINATION_REQUIRED":
    "Выберите библиотеку или корневой каталог назначения.",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND":
    "Целевой тайтл не найден.",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "Существующий путь не является обычным файлом. Устраните конфликт пути и повторите попытку; источник сохранён.",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "Файл изменился до очистки источника. Источник сохранён; повторите попытку, чтобы сравнить его заново.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "Файл изменился во время сравнения. Источник сохранён; повторите попытку, когда файлы перестанут изменяться.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING":
    "Файл изменился во время вычисления хеша.",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "Папка уже принадлежит другому тайтлу; выберите обмен или перехват.",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "Папка не находится внутри корня этой библиотеки.",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "Папка не принадлежит другому тайтлу, поэтому это решение неприменимо.",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "Папка является корнем библиотеки, а не папкой тайтла.",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED": "Требуется путь к папке.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "Фоновое заполнение полных хешей уже выполняется.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED":
    "Фоновое заполнение полных хешей отменено.",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND": "Библиотека не найдена.",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND":
    "Корневой каталог библиотеки не найден.",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED":
    "Объединение этих тайтлов заблокировано.",
  "error.reason.LOCATION_MERGE_UNAVAILABLE":
    "Для объединения нет допустимого сопоставления идентификационных данных.",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "На один и тот же путь указывало бы больше одной записи каталога. Устраните этот конфликт в каталоге, прежде чем подтверждать ручное перемещение.",
  "error.reason.LOCATION_OPERATION_NOT_FOUND":
    "Операция с расположением не найдена.",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "Исходные библиотеки операции с расположением недоступны.",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "Эта операция с расположением ещё выполняется; сначала отмените её или дождитесь её остановки.",
  "error.reason.LOCATION_OWNERSHIP_BUSY":
    "Эти элементы сейчас заняты операцией с расположением.",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "Папка не должна содержать компоненты «.» или «..».",
  "error.reason.LOCATION_PATH_NOT_FOUND": "Путь не найден.",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "После разрешения выбранного пути папка оказывается за пределами корневого каталога своей библиотеки.",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "Записанная папка тайтла является корнем библиотеки, а не папкой для обмена; вместо этого перехватите папку.",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING":
    "Восстановление уже выполняется.",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "Восстановление уже зафиксировано; отсутствие квитанции не даёт права создавать ещё одну копию.",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "Достигнут лимит обнаружения содержимого.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Ни одна из родительских папок места восстановления не существует.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "Путь назначения восстановления не является допустимой папкой тайтла.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "Путь назначения изменился во время обнаружения содержимого.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "Не удалось закрепить путь назначения; исходные и промежуточные файлы сохранены.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "Содержимое файла назначения не совпадает; оба файла сохранены.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "Несколько файлов назначения соответствуют хешу отсутствующего источника.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Ни один файл в месте назначения не совпадает с хешем полного содержимого отсутствующего источника.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "В папке назначения несколько файлов с именем и размером отсутствующего источника.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "В папке назначения нет файла с именем и размером отсутствующего источника.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "Превышен лимит создаваемой описи места назначения.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "В плане восстановления нет места назначения.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "Путь назначения находится за пределами библиотеки тайтла.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "Пересекающаяся папка назначения принадлежит другому тайтлу.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "Родительский путь назначения восстановления не является каталогом.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "У пути назначения нет родительского каталога.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "Пути назначения восстанавливаемых файлов конфликтуют или выходят за пределы папки тайтла.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "Путь назначения уже связан с другой записью медиа.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "Нет подтверждённого корневого каталога назначения.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN":
    "Нет подтверждённого пути назначения.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "Созданное место назначения содержит посторонние данные; принадлежность остаётся неустановленной.",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "Восстановление не следует по путям с компонентами . или ...",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "Идентификационные данные объекта файловой системы недоступны.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "Идентификационные данные объекта файловой системы не поддерживаются.",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "Восстанавливаемого файла нет в сохранённом плане.",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "Другой тайтл отслеживает исходный файл или файл назначения.",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "Достигнут лимит обнаружения папок; автоматическое исправление не выполняется.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "Несколько папок идентифицируют этот тайтл.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "Точные идентификационные данные папки изменились; принадлежность остаётся неустановленной.",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "Принадлежность не подтверждена ни медиафайлами, ни папкой с точным идентификатором.",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "Идентификационные данные отслеживаемой папки противоречат тайтлу.",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED":
    "Отсутствует полный хеш.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "Созданное место назначения не является папкой, записанной для этого восстановления.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "Созданное место назначения не является каталогом.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "Созданное место назначения уже существует, но подтверждения его принадлежности нет.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "Свидетельства идентификации папки противоречат друг другу.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "Сопутствующий файл идентификации не поддерживается или слишком велик.",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "Для восстановления требуется независимая копия в месте назначения, а не жёсткая ссылка.",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "Медиафайлы не лежат непосредственно в повреждённом родительском каталоге.",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "У медиафайла нет родительской папки.",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "Для восстановления требуется абсолютный путь в собственном формате файловой системы.",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "Принадлежность тайтлу изменилась; оригиналы сохранены.",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE":
    "Путь восстановления недоступен.",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND":
    "План восстановления не найден.",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED":
    "Неподдерживаемый план восстановления.",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "Путь назначения восстановления пересекается с настроенным хранилищем корзины.",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED":
    "Для восстановления требуется обычный файл.",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "Восстановление не следует через точки повторной обработки.",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "Корневые каталоги библиотеки изменились; для восстановления нужен новый план.",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "В библиотеке тайтла не настроены корневые каталоги.",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "Проблема принадлежности тайтла не связана с повреждением корневого каталога.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "Корневая папка библиотеки для этого восстановления больше не настроена.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "Выбранный корневой каталог не найден.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "Выбранный корневой каталог не находится ниже повреждённого родительского каталога.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Отсутствуют и источник, и место назначения.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED":
    "Источник изменился во время проверки.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "Для отсутствующего источника нет подтверждения полного содержимого.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "Имя исходного файла недоступно.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "Для отсутствующего источника нет подтверждённого полного хеша.",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "Отслеживаемый источник не находится ни в подтверждённой папке, ни непосредственно в повреждённом родительском каталоге.",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "Родительский каталог источника недоступен.",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN":
    "Восстановление не следует по символическим ссылкам.",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "Тайтл изменился во время восстановления; исходные сопоставления сохранены.",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND": "Тайтл не найден.",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "Отслеживаемые медиафайлы изменились; оригиналы сохранены.",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "Не удалось перенести связанный медиафайл. Его сопутствующие файлы сохранены.",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "Перенос связанного медиафайла прерван. Источник сохранён.",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "Перенос корня выполняется в пределах одной библиотеки; для выбранных тайтлов из нескольких библиотек укажите целевую библиотеку.",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED":
    "Выберите новый путь для этого корня.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Эта корневая папка не настроена как корень библиотеки.",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "Выбранная папка пересекается с папкой другого тайтла; принадлежность файлов не изменена.",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE":
    "В выбранных элементах нечего переносить.",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "При очистке источник был отложен в сторону, чтобы отличить его от копии, и его не удалось вернуть под собственное имя. Он сохранён там, куда был отложен; ничего не удалено.",
  "error.setAsideSourceKeptNamed":
    "При очистке источник был отложен в сторону, чтобы отличить его от копии, и его не удалось вернуть под собственное имя. Он сохранён по пути {{leftBehindPath}}; ничего не удалено.",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "Источник изменился перед очисткой и был сохранён.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "Источник изменился во время размещения файла.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "Источник изменился во время переноса и был сохранён. Повторите попытку, когда файл перестанет изменяться.",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "Источник или место назначения изменились перед очисткой.",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "Пути источника и места назначения совпадают.",
  "error.reason.LOCATION_STALE_PLAN":
    "План изменился. Повторите предварительный просмотр.",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "У этого тайтла нет папки для обмена; вместо этого перехватите папку.",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "Выберите хотя бы один тайтл для переноса.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "Перенесённый файл нужно проверить ещё раз, прежде чем можно будет обновить его запись в каталоге.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "Проверка перенесённого файла не завершена. Его запись в каталоге оставлена без изменений.",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "Ссылку, созданную в месте назначения, не удалось подтвердить как источник и не удалось удалить, поэтому она осталась там. Источник сохранён; проверьте этот путь перед повторной попыткой.",
  "error.reason.LOCATION_VERIFICATION_FAILED":
    "Проверка перенесённого файла не пройдена.",
  "error.reason.LOCATION_VERIFICATION_MISMATCH":
    "Файл в месте назначения не прошёл проверку.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "Это правило уже выполняло действия в библиотеке, и его удаление сотрёт историю этих действий. Вместо этого отключите его: правило немедленно остановится, а история сохранится.",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "Неоднозначно определены файлы, охватываемые правилами жизненного цикла.",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "Количество кандидатов изменилось. Проверьте текущее количество перед разрешением удаления.",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "Для удаления дочернего элемента требуется серия или сезон.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "Это правило сейчас отслеживает тайтлы, и его удаление бесследно их отбросит. Вместо этого отключите его или сначала очистите список кандидатов.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "У действия DeleteFiles несовместимое предварительное условие Unmonitor.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "Перед действием DeleteFiles требуется шаг Unmonitor.",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND":
    "Исключение жизненного цикла не найдено.",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "Обязательное поле не заполнено.",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "Принадлежность файла жизненного цикла изменилась.",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "Набор файлов для жизненного цикла изменился; требуется повторная оценка.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID":
    "Период ожидания должен составлять ноль или более дней.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "Период ожидания не должен превышать 3650 дней (десять лет).",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES": "У фильмов нет списка серий.",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Это правило использует сведения о конкретных людях, поэтому для его сохранения требуется право управления разрешениями. Попросите администратора сохранить правило или перепишите его без этих сведений.",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "Предварительный просмотр принимает не более 50 тайтлов.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "Для предварительного просмотра требуется от одного до пятидесяти объектов.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "Объект предварительного просмотра отсутствует, находится вне библиотек правила или не относится к выбранным тайтлам и области действия.",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "Правило изменилось во время подтверждения; проверьте его ещё раз перед разрешением удаления.",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "Перед разрешением удаления необходимо повторно проверить конфигурацию правила; откройте подтверждение заново.",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED":
    "Не удалось выполнить оценку правила.",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED":
    "Не удалось скомпилировать правило жизненного цикла.",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND":
    "Набор правил жизненного цикла не найден.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "Это правило входит в состав Scryer и не редактируется. Его можно просмотреть и изменить его состояние.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "Это правило входит в состав Scryer и не может быть удалено. Вместо этого отключите его.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "Это правило входит в состав Scryer и не может быть переименовано.",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID":
    "Недопустимый исходный код правила жизненного цикла.",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "Действие этого правила ничего не изменяет, поэтому оно доступно только в режиме проверки без применения.",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED":
    "Проверка правила не удалась.",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "Недопустимые параметры шага последовательности жизненного цикла.",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED":
    "Требуется идентификатор объекта жизненного цикла.",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID":
    "Недопустимый тип объекта жизненного цикла.",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "Объект жизненного цикла не найден или больше не относится к этому тайтлу.",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "Идентификатор кандидата на отключение мониторинга не соответствует его тайтлу.",
  "error.reason.MEDIA_ANALYSIS_INVALID":
    "Недопустимый результат анализа медиафайла.",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "Количество обработчиков изображений должно равняться двум или четырём.",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "Кодировщик кешированных JPEG вернул недопустимый AVIF.",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG":
    "Кешированное изображение не является JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED":
    "Не удалось декодировать кешированный JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "Недопустимый размер кешированного JPEG или целевая ширина.",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED":
    "Неподдерживаемый тип кешированного JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE":
    "Кешированный JPEG превышает ограничение размера источника.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE":
    "Продление срока должно указывать время в будущем.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "Продление должно увеличивать действующий ограниченный срок хранения.",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND": "Коллекция не найдена.",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY":
    "Необходимо указать хотя бы одно поле коллекции.",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND":
    "Целевая библиотека не найдена.",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "Прежде чем серии станут доступны, необходимо проверить результаты анализа диска.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "Для сопоставления серий диска требуется ISO-образ.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE":
    "Повторяющееся сопоставление серии диска.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "Недопустимое или неполное сопоставление серии диска.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "Превышено ограничение количества сопоставлений серий диска.",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "Серия диска относится к другому тайтлу или больше не существует.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "Для выбора содержимого диска требуется ISO-образ.",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "Продолжительность тайтла диска неправдоподобна для эпизода, с которым он сопоставлен.",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "Каждая серия и каждая отдельная воспроизводимая программа могут присутствовать только в одном сопоставлении.",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "Для сопоставления серий требуется тайтл сериала.",
  "error.reason.MEDIA_EPISODE_NOT_FOUND": "Серия не найдена.",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY":
    "Необходимо указать хотя бы одно поле серии.",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS":
    "Внешние идентификаторы уже соответствуют нескольким тайтлам.",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND":
    "Библиотека этой категории медиа не найдена.",
  "error.reason.MEDIA_FILE_NOT_FOUND": "Медиафайл не найден.",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED":
    "Принадлежность медиафайла изменилась.",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED":
    "Не удалось декодировать изображение.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY":
    "Размеры изображения должны быть ненулевыми.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "В изображении больше пикселей, чем допускается для обложки.",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED":
    "Не удалось определить формат изображения.",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED":
    "Неподдерживаемый формат изображения.",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "В образе нет распознанных программ диска.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "Данные ответа прокси изображений не соответствуют заявленному типу изображения.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "Неподдерживаемый тип содержимого прокси изображений.",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE":
    "Ответ прокси изображений слишком большой.",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED":
    "Неодобренный источник прокси изображений.",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "Источник изображения не прошёл проверку общедоступного HTTP URL.",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND": "Библиотека не найдена.",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY":
    "Путь к библиотеке должен указывать на каталог.",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE": "Ошибка пути к библиотеке.",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "Этот корневой каталог библиотеки уже настроен.",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND":
    "Корневой каталог библиотеки не найден.",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "Эта папка уже является корневой папкой библиотеки. Оставьте существующую корневую папку вместо повторного добавления.",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY":
    "Путь к корневому каталогу библиотеки не может быть пустым.",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "Нельзя удалить корневой каталог библиотеки, пока на него ссылаются тайтлы.",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE":
    "Заявка жизненного цикла больше не активна.",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND":
    "Учётная запись списка не найдена.",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND":
    "Исключение списка не найдено.",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING":
    "Не выбран фильм из списка.",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND":
    "Подписка на список не найдена.",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND":
    "Операция с расположением не найдена.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "Анализ сопоставленного тайтла диска неполон или не поддерживается.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "Для сопоставленного тайтла диска не установлена продолжительность.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "Сопоставленный тайтл диска больше не существует; проверьте сопоставление.",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "Сопоставленный эпизод не относится к этому тайтлу.",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "Сопоставьте каждый полный тайтл диска с одним эпизодом; для объединённых эпизодов нужны отдельные тайтлы воспроизведения, созданные при авторинге.",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "Допускается не более 16 языков поиска.",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED":
    "У выбранного фильма нет поддерживаемого идентификатора.",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "Нативная диагностика не включена в эту сборку.",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "Недопустимый числовой идентификатор тайтла диска.",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED":
    "Не удалось разрешить ожидающий импорт для тайтла.",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "ID подключения в сопоставлении воспроизведения не совпадает с целевым подключением для сохранения.",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "Восстановление отменено до фиксации каталога; исходные сопоставления сохранены.",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "Превышен лимит подтверждающих данных каталога восстановления; изменения не внесены.",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED":
    "Идентификатор объекта восстановления изменился.",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED":
    "Медиа изменились во время восстановления.",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE":
    "В текущем состоянии нельзя повторно составить план восстановления.",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID":
    "Недопустимая операция восстановления.",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND":
    "Операция восстановления не найдена.",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED":
    "План восстановления изменился или по-прежнему не согласован.",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING":
    "Не указан корневой каталог восстановления.",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "Превышен лимит подтверждающих данных промежуточного этапа восстановления.",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND":
    "Тайтл для восстановления не найден.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "Для восстановления необходимы совпадающие подтверждения полной проверки.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "У файла восстановления нет надёжно сохранённого подтверждения проверки.",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "Зарегистрированный путь к медиа изменился до проверки.",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "Для действий перемещения требуется целевой путь переименования.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "Не удалось определить запрошенный тайтл диска; проверьте статус его анализа.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "Запрошенный тайтл диска не существует.",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "Расширенное отслеживание доступно только для сериалов и аниме.",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "Тайтл запроса изменился во время одобрения; повторите попытку.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "Необходимо указать название одобренного профиля качества.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "Необходимо указать одобренный профиль качества.",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "Продление заявки должно увеличивать конечный срок действия, устанавливая его в будущем.",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "Этот запрос медиа принадлежит не вам.",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "Внешние идентификаторы соответствуют нескольким тайтлам.",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED":
    "Необходимо указать ID запроса медиа.",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "Тип библиотеки не соответствует типу запрошенных медиа.",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND": "Библиотека не найдена.",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "Заявка жизненного цикла не найдена.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "При одобрении фильма из списка необходимо сохранить выбранный фильм.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "Запрос фильма из списка должен сохранять выбранный фильм.",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "Запросы медиа должны содержать идентификатор SMG, пригодный для поиска.",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "Для расширенного отслеживания требуется хотя бы один сезон или фильм сериала.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG не вернул метаданные для этого фильма.",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "Повторно открыть можно только отклонённый запрос медиа.",
  "error.reason.MEDIA_REQUEST_NOT_FOUND": "Запрос не найден.",
  "error.reason.MEDIA_REQUEST_NOT_PENDING":
    "Запрос больше не ожидает рассмотрения.",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING":
    "Запрос медиа больше не ожидает рассмотрения.",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "Повторно открыть можно только отклонённый запрос медиа.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "Необходимо указать ID профиля качества.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Выбранный профиль качества неизвестен.",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED":
    "Необходимо указать причину освобождения.",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "Запрошенный профиль качества не разрешён для этой библиотеки.",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "Этот тип отслеживания запроса не поддерживается.",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED":
    "Необходимо указать тайтл запроса.",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND": "Запрос медиа не найден.",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING":
    "Запрос медиа больше не ожидает рассмотрения.",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "Тайтл уже существует в целевой библиотеке.",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "Тайтл изменяется; повторите одобрение.",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "Тайтл изменился во время одобрения; повторите попытку.",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND": "Тайтл не найден.",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID":
    "Размер пакета должен быть больше 0.",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "Язык поиска неизвестен; выберите язык, предложенный в списке языков поиска.",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED":
    "Выбранный корневой каталог изменился.",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND":
    "Связь с фильмом сериала не найдена.",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "Выбрать учётную запись из списка можно только на сервере Jellyfin или Emby; учётные записи Plex привязываются через вход в Plex.",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "Базовый URL медиасервера должен использовать HTTP или HTTPS.",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "Базовый URL медиасервера не должен содержать параметры запроса или фрагмент.",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED":
    "Необходимо указать базовый URL медиасервера.",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Необходимо указать и имя пользователя, и пароль администратора Emby.",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Необходимо указать и имя пользователя, и пароль администратора Jellyfin.",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "Нельзя изменить провайдера подключения с привязанными учётными записями.",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "Для изменения URL сервера Emby необходим сохранённый ключ API.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "Выберите либо ключ API Emby, либо учётные данные локального администратора, но не оба варианта.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "Выберите либо ключ API Jellyfin, либо учётные данные администратора Jellyfin, но не оба варианта.",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "Необходимо указать ID подключения к медиасерверу.",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Подключение к серверу не найдено.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "На подключение к медиасерверу ссылаются привязанные учётные записи; вместо удаления отключите его.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "На подключение к медиасерверу ссылаются каналы уведомлений; вместо удаления отключите его.",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "Найдите и выберите сервер Plex, прежде чем включать вход, привязку или автоматическое добавление.",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED":
    "Необходимо указать ключ API Emby.",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND": "Аватар Emby не найден.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "У подключения Emby нет подтверждённого идентификатора сервера.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "Для подключения Emby необходим проверенный ключ API интеграции.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Для проверки подключения Emby необходим сохранённый ключ API интеграции.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "При настройке Emby Connect нельзя использовать вставленный ключ API или учётные данные локального администратора.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "Для входа через Emby Connect необходим подтверждённый идентификатор сервера.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "Необходимо указать пароль Emby Connect.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Вход через Emby Connect отключён для этого подключения.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "Для проверки Emby Connect необходимо подключение Emby.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "Необходимо указать имя пользователя или адрес электронной почты Emby Connect.",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "Идентификатор сервера Emby не совпадает с сохранённым подключением.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "Для получения списка пользователей Emby необходимо подключение Emby.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Для получения списка пользователей Emby необходим сохранённый ключ API интеграции.",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "Во включённом подключении Emby должен сохраняться проверенный ключ API.",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND": "Эпизод не найден.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "Внешний URL медиасервера не должен содержать учётные данные.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "Внешний URL медиасервера должен использовать HTTP или HTTPS.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "Внешний URL медиасервера не должен содержать параметры запроса или фрагмент.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "Для получения списка пользователей Jellyfin необходимо подключение Jellyfin.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "Для получения списка пользователей Jellyfin необходим сохранённый ключ API; сохраните ключ API, чтобы загрузить пользователей Jellyfin.",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "При локальной настройке Emby нельзя использовать учётные данные Emby Connect.",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "Исходные пути в сопоставлениях путей медиасервера должны быть уникальными.",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "Учётная запись Plex не имеет доступа к выбранному серверу.",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex не вернул ни одного доступного сервера для этой учётной записи.",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "Идентификатор выбранного сервера Emby Connect не совпадает с доступным сервером.",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "Выбранный сервер Plex отсутствует в результатах обнаружения Plex.",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "Выберите сервер Emby Connect.",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "Выберите сервер Plex, прежде чем сохранять это подключение.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "Войдите через Plex, прежде чем выбирать сервер Plex.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "Войдите через Plex, чтобы проверить это подключение.",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "Источник медиа изменился во время проверки.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "Источник медиа или выбранный элемент изменился во время проверки; обновите данные и повторите попытку.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "Источник медиа или выбранный элемент изменился во время сопоставления; обновите данные и повторите попытку.",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "Изменение типа тайтла не поддерживается, поскольку тайтлы нельзя перемещать между библиотеками.",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "Неподдерживаемый тип содержимого изображения тайтла.",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "Хост изображения тайтла не входит в список одобренных поставщиков изображений.",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "Перенаправления для изображений тайтлов запрещены.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "Изображение тайтла больше максимально допустимого размера.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "URL изображения тайтла не должен содержать учётные данные.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY":
    "URL изображения тайтла не должен быть пустым.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "URL изображения тайтла должен содержать хост.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID":
    "Недопустимый URL изображения тайтла.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "URL изображения тайтла должен использовать http или https.",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED":
    "Выбранные тайтлы нельзя объединить.",
  "error.reason.MEDIA_TITLE_NAME_EMPTY":
    "Название тайтла не может быть пустым.",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS":
    "Слаг тайтла соответствует нескольким тайтлам.",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED":
    "Достигнут лимит тегов тайтла.",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND": "Тег тайтла не найден.",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY":
    "Необходимо указать хотя бы одно поле тайтла.",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "Для переноса необходимы и целевая библиотека, и целевой корневой каталог.",
  "error.reason.MEDIA_VIDEO_NOT_FOUND":
    "В выбранных медиа не найден видеопоток.",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "Каналы уведомлений не могут ссылаться на подключения к медиасерверам.",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED": "Канал уведомлений отключён.",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "Провайдер подключения к медиасерверу в канале уведомлений не соответствует типу канала.",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED":
    "Название канала не должно быть пустым.",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND": "Канал не найден.",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID": "Недопустимый тип канала.",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "Конфигурация уведомлений должна быть объектом JSON.",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "На этот тип событий уведомлений нельзя подписаться.",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN":
    "Неизвестный тип события уведомления.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "Подключение к медиасерверу отключено.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Подключение к медиасерверу не найдено.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "Провайдеры уведомлений медиасерверов должны адресоваться через подключения к медиасерверам.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "Получателями уведомлений медиасерверов необходимо управлять в разделе «Медиасерверы».",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "Некорректный поставщик медиасервера.",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "Некорректный базовый URL медиасервера Plex.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Ни один установленный плагин уведомлений не поддерживает этот тип канала.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "Этот поставщик уведомлений не поддерживает одно из выбранных событий.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "Этот поставщик уведомлений не поддерживает тестовые уведомления.",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES":
    "У этого поставщика уведомлений не заполнена обязательная настройка.",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE":
    "Этот поставщик уведомлений недоступен.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND": "Подписка не найдена.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "Необходимо указать получателя подписки на уведомления.",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "Для этого вида цели уведомления требуется идентификатор цели.",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID":
    "Недопустимый вид получателя уведомлений.",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "При указании ID получателя необходимо указать вид получателя уведомлений.",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "Код авторизации без аутентификации больше не разрешён.",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "Предоставление доступа по токену обновления без аутентификации больше не разрешено.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH":
    "Привязка кода авторизации не совпадает.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "Срок действия кода авторизации истёк или он уже использован.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID":
    "Недопустимый код авторизации.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "Сеанс кода авторизации больше недействителен.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE":
    "Код авторизации больше недействителен.",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "Клиент OAuth отключён или недоступен.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "Необходимо указать отображаемое имя клиента OAuth.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "Отображаемое имя клиента OAuth не должно превышать 120 символов.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "Не удалось найти клиент OAuth.",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "Неизвестный клиент OAuth.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "Параметр code_challenge должен быть допустимым значением S256 в base64url.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "Параметр code_challenge_method должен быть S256.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "Параметр code_verifier должен содержать от 43 до 128 незарезервированных символов RFC 7636.",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "Пользовательские URI перенаправления OAuth должны быть абсолютными HTTPS URL без учётных данных.",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "Разрешение OAuth отозвано или недоступно.",
  "error.reason.OAUTH_INVALID_SCOPE":
    "Запрошенная область авторизации не поддерживается.",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "Найдено более одного подходящего подключения Jellyfin. Выберите подключение.",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED": "Проверка PKCE не пройдена.",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID":
    "URI перенаправления OAuth должны быть уникальными.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "Параметр redirect_uri не должен содержать фрагмент.",
  "error.reason.OAUTH_REDIRECT_URI_INVALID":
    "Недопустимый URI перенаправления OAuth.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "Этот redirect_uri не разрешён для данного клиента OAuth.",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "Необходимо указать хотя бы один URI перенаправления OAuth.",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "Клиент токена обновления не совпадает.",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID": "Недопустимый токен обновления.",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED":
    "Токен обновления использован повторно.",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED": "Токен обновления отозван.",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "Сеанс токена обновления больше недействителен.",
  "error.reason.OAUTH_TOKEN_MALFORMED": "Неверный формат токена OAuth.",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS":
    "Пользователь OAuth больше не существует.",
  "error.reason.PLUGIN_ALREADY_INSTALLED": "Этот плагин уже установлен.",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "Плагин уже имеет версию выбранного релиза.",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "Этот формат поддерживают несколько включённых плагинов распаковки архивов. Отключите один из них в разделе «Настройки → Плагины».",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "Путь плагина в архиве находится за пределами разрешённого корневого каталога.",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "Путь плагина в архиве не является безопасным относительным путём.",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "Артефакт плагина должен содержать хотя бы один хеш.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "Перенаправления для этого артефакта плагина не разрешены.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "Перенаправление артефакта плагина не содержало заголовка Location.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "Перенаправление артефакта плагина содержало некорректный заголовок Location.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "Перенаправление артефакта плагина содержало некорректный URL в Location.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "Загрузка артефакта плагина перенаправлялась слишком много раз.",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED":
    "Не удалось подтвердить доверие к артефакту плагина.",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "Этот плагин заблокирован в этой версии Scryer, поэтому его нельзя протестировать.",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Распаковка плагинов brotli не включена в эту сборку.",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "Это встроенный плагин; удалите загруженную замену, прежде чем загружать локальную сборку.",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "Невозможно вернуть этот встроенный плагин: встроенное определение недоступно.",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "Встроенные плагины нельзя удалить; вместо этого отключите их.",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "Перенаправление каталога плагинов не содержит артефактов.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "Значение catalog_version в перенаправлении каталога плагинов должно быть больше нуля.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "Перенаправление каталога плагинов не привело к получению пригодного каталога.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "Недопустимый JSON перенаправления каталога плагинов.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "Перенаправление каталога плагинов должно содержать хотя бы один артефакт.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "Перенаправление каталога плагинов использует неподдерживаемую схему.",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "Каталог плагинов использует неподдерживаемую схему.",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID":
    "Недопустимый JSON каталога плагинов v3.",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID":
    "Версия в каталоге некорректна.",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "Версия каталога плагинов должна быть больше нуля.",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "Плагин изменился во время подготовки его среды выполнения.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "Настройки клиента загрузки недействительны.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "Одобренный уровень источника каталога сообщества должен быть verified_community.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "Источник каталога сообщества должен публиковать ровно один плагин.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "Источник каталога сообщества опубликовал не тот плагин, для которого он был одобрен.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Репозиторий подписи источника каталога сообщества не совпадает с одобренным репозиторием.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Исходный репозиторий источника каталога сообщества не совпадает с одобренным репозиторием.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "Уровень поддержки источника каталога сообщества не совпадает с одобренным уровнем.",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "Источник каталога сообщества не должен публиковать пакеты правил.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "В каталоге плагинов один и тот же идентификатор источника сообщества указан несколько раз.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "Источник каталога сообщества не должен публиковать вложенные источники сообщества.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "Уровень поддержки источника сообщества должен быть verified_community.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "Дескриптор компонента отличается от сохранённых метаданных.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "Дескриптор инициализированного компонента отличается от встроенных метаданных.",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "Замена компонента изменила идентификатор плагина.",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "Обновление плагина заблокировано установленными компонентами.",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Распакованные данные превышают максимальный размер.",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "Ограничение размера после распаковки превышает максимальный размер буфера на этой платформе.",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "Идентификатор в дескрипторе загруженного плагина не совпадает с идентификатором в реестре.",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED":
    "Не указан алгоритм хеширования.",
  "error.reason.PLUGIN_DIGEST_MISMATCH":
    "Хеш blake3 артефакта плагина не совпадает.",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID": "Строка дайджеста некорректна.",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID":
    "Значение дайджеста должно быть шестнадцатеричным.",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED": "Не указано значение хеша.",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "Артефакт плагина не содержит хеш blake3.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "Тип загруженного плагина не совпадает с ожидаемым реестром.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "Тип поставщика загруженного плагина не совпадает с ожидаемым реестром.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "Версия SDK загруженного плагина не совпадает с выбранным релизом.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "Версия загруженного плагина не совпадает с выбранным релизом.",
  "error.reason.PLUGIN_FIELD_REQUIRED": "Обязательное поле не заполнено.",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED": "Не указан владелец GitHub.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "Репозиторий GitHub должен включать владельца и имя репозитория.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "Недопустимый URL репозитория GitHub.",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED":
    "Не указано имя репозитория GitHub.",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "В каталоге плагинов один и тот же идентификатор плагина указан несколько раз.",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "Хост индексатора не разрешён для этого экземпляра.",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "Недопустимая версия установленного пакета.",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "Дескриптор настроек установленного плагина недоступен.",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID":
    "Установленная версия некорректна.",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "Сохранённый дескриптор плагина некорректен.",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "Провайдер списков читает только собственные списки участника и требует привязанную учётную запись этого участника.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "Каталог плагинов для ручной установки имеет кодировку, отличную от UTF-8.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "У источника каталога для плагина, добавленного вручную, отсутствует репозиторий GitHub.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "У плагина, добавленного вручную, отсутствует исходный репозиторий.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "Репозитории плагинов для ручной установки должны размещаться на github.com.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "Репозиторий плагина, добавленного вручную, должен публиковать ровно одну запись плагина.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "В репозитории плагина, добавленного вручную, нет релиза, совместимого с SDK.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "Репозиторий плагина, добавленного вручную, опубликовал плагин из другого исходного репозитория.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "Необходимо указать имя загружаемого файла плагина для ручной установки.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "Для ручной установки плагина необходимо загрузить файл .wasm или .wasm.zst.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "Данные загружаемого плагина для ручной установки имеют недопустимый формат base64.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "Ручная загрузка плагина требует явного подтверждения рисков.",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "У плагина отсутствует сохранённый дескриптор.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "У плагина отсутствует сохранённый алгоритм дайджеста WASM.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "У плагина отсутствует сохранённое значение дайджеста WASM.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "У плагина отсутствуют сохранённые данные WASM.",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "У артефакта плагина отсутствует пригодный хеш blake3.",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "Хеш должен использовать поддерживаемый формат <algorithm>:<hex>.",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "Не удалось разрешить адреса настроенных конечных точек индексатора.",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "Выбранный профиль провайдера Newznab недопустим.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Этот плагин недоступен в каталоге плагинов.",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "У плагина больше нет релиза, совместимого с этой версией Scryer.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Этот плагин больше не установлен.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "Официальный плагин NZBgeek недоступен для перехода со встроенного индексатора.",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Данные превышают максимальный размер.",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "Данные слишком велики для проверки размера после распаковки.",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "Этот тип поставщика зарезервирован для собственного кода Scryer.",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND":
    "Конфигурация прокси не найдена.",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Прокси отключён для этого клиента загрузки.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "Размер артефакта релиза плагина должен быть больше нуля.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "Артефакт релиза плагина должен содержать wasm_digests.",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "В релизе плагина повторяются строки артефактов с одинаковым вариантом и кодировкой.",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "У релиза плагина некорректное значение max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "У релиза плагина некорректное значение min_scryer_version.",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "У релиза плагина min_scryer_version больше, чем max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE":
    "Релиз должен содержать хотя бы один артефакт.",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID":
    "Версия релиза плагина некорректна.",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "У плагина одна и та же версия релиза указана несколько раз.",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "Плагин запрашивает возможность host-process, которая зарезервирована для официальных плагинов.",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "Отсутствует обязательная настройка плагина.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "Этот плагин не установлен.",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "Каталог пакетов правил изменился во время загрузки.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "Пакет правил содержит повторяющийся идентификатор правила.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES":
    "Пакет правил не содержит правил.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "Пакет правил содержит правило без обязательных полей.",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "Пакет правил не совпадает с идентификатором и версией в каталоге.",
  "error.reason.PLUGIN_RULE_PACK_EMPTY":
    "В пакете правил пусто обязательное поле.",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "В каталоге плагинов один и тот же идентификатор пакета правил указан несколько раз.",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "У пакета правил некорректное значение min_scryer_version.",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND": "Пакет правил не найден.",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "У пакета правил нет совместимого артефакта.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "Релиз пакета правил должен содержать rule_pack_digests.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "В пакете правил одна и та же версия релиза указана несколько раз.",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "Выбранный артефакт пакета правил имеет неподдерживаемую кодировку.",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "Пакет правил использует неподдерживаемую версию схемы.",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "У плагина некорректное значение sdk_constraint.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "Размер выбранного артефакта плагина не совпадает с указанным в каталоге.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "Выбранный артефакт плагина слишком велик для проверки.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "Выбранный артефакт плагина имеет неподдерживаемую кодировку.",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "Неизвестная настройка плагина.",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID":
    "Недопустимое значение настройки плагина.",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "Проверка подписей плагинов не включена в эту сборку.",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "Репозиторий подписи плагина не совпадает с его исходным репозиторием.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "Настройки провайдера субтитров должны быть объектом JSON.",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "У провайдера субтитров отсутствует обязательная привязка к хосту.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "Входной путь для субтитров должен указывать на файл.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE":
    "Входные данные для субтитров превышают ограничение размера.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG":
    "Входные данные для субтитров превышают ограничение продолжительности.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "Путь для синхронизации субтитров должен указывать на файл.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "Результат работы плагина синхронизации субтитров не является обычным файлом.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "Результат работы плагина синхронизации субтитров находится за пределами выходного каталога.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "Плагин синхронизации субтитров вернул неожиданный выходной путь.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "Результат синхронизации субтитров превышает ограничение размера.",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "Проверка подключения не поддерживается для этого типа клиента.",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "Этот тип плагина не поддерживается для подготовки встроенных плагинов.",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "Этот тип плагина не поддерживается для восстановления встроенных плагинов.",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "Этот тип плагина не поддерживается для удаления во время работы.",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "Этот тип плагина не поддерживается для установки или обновления во время работы.",
  "error.reason.PLUGIN_URL_INVALID":
    "URL некорректен; он должен использовать http или https.",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "Дайджест использует неподдерживаемый алгоритм.",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "Артефакт WASM плагина превышает ограничение в 128 МиБ.",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Сжатие плагинов zstd не включено в эту сборку.",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Распаковка плагинов zstd не включена в эту сборку.",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "Этот клиент не поддерживает загрузку артефактов.",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "Кодирование кешированных изображений JPEG недоступно.",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "Категория должна занимать не более 255 байт и не содержать управляющих символов.",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "Обнаружение маршрутизации клиента не поддерживается.",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "Этот анализатор не поддерживает выбор тайтла диска.",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND":
    "Конфигурация индексатора не найдена.",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Настройки индексатора изменились во время проверки; перезагрузите данные и повторите попытку.",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "При поиске по слагу найдено несколько тайтлов.",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT": "Выберите клиент загрузки.",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "Этот анализатор не поддерживает структурную диагностику.",
  "error.reason.QUALITY_FILE_NOT_FOUND": "Выбранный файл не найден.",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "Не удалось вычислить оценку файла; предыдущая оценка сохранена.",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "Входные данные для оценки файла изменились; обновите ещё раз.",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND": "Медиафайл не найден.",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND": "Медиатайтл не найден.",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "Обновление оценки принадлежит другому пользователю.",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL":
    "Очередь обновления оценок заполнена.",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "Пользователь, запустивший обновление оценки, больше не существует.",
  "error.reason.QUALITY_SEASON_NOT_FOUND": "Выбранный сезон не найден.",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "Выберите от 1 до 1000 файлов, сезонов или тайтлов.",
  "error.reason.QUALITY_TITLE_NOT_FOUND": "Выбранный тайтл не найден.",
  "error.reason.RELEASE_TOKEN_EXPIRED":
    "Срок действия результатов поиска истёк. Выполните поиск снова.",
  "error.reason.RELEASE_TOKEN_INVALID":
    "Не удалось проверить выбор релиза. Выполните поиск снова.",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED":
    "Не удалось создать движок правил запросов.",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED": "Обязательное поле не заполнено.",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "Срок действия должен быть от 1 до 3650 дней (десять лет) либо бессрочным.",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "Тип библиотеки не соответствует типу запрошенных медиа.",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND": "Библиотека не найдена.",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "У вас нет права просматривать решение по этому запросу.",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "Запросы медиа должны содержать внешние идентификаторы SMG.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "Необходимо указать ID запроса медиа.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND":
    "Запрос медиа не найден.",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Это правило использует сведения о конкретных людях, поэтому для его сохранения нужно право управления разрешениями. Попросите администратора сохранить его или перепишите правило без этих сведений.",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "Запрос может содержать не более 16 тегов.",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED":
    "Не удалось выполнить правило.",
  "error.reason.REQUEST_RULE_COMPILE_FAILED":
    "Не удалось скомпилировать правило.",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED":
    "Проверка правила не пройдена.",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND":
    "Библиотека для примера не найдена.",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND":
    "Автор запроса для примера не найден.",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND": "Набор правил запросов не найден.",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG":
    "Тег может быть длиной не более 64 символов.",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "Тег содержит неподдерживаемый символ; используйте буквы, цифры, '.', '_', '-' или пробелы.",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "Тег не должен быть пустым.",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "Тег не может начинаться с зарезервированного префикса 'scryer:'.",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "Для автоматического обновления пакетов правил требуется стабильное исправление в рамках установленной основной и дополнительной версии.",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "Установка пакета правил из комплекта поставки вступила в конфликт с другим изменением.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "Пакет TRaSH из комплекта поставки не содержит шаблонов.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID":
    "Недопустимый пакет TRaSH из комплекта поставки.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "Пакет TRaSH из комплекта поставки имеет неподдерживаемый идентификатор или схему.",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "Невозможно принять повторяющиеся устаревшие правила локали для этого шаблона.",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "Для копирования отслеживаемого правила необходимо отключить его источник.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "Чтобы отключить исходное правило, нужно правило, из которого делается копия.",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "Включённые шаблоны должны быть уникальными элементами выбранного пакета.",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "При проверке правила для фильма нельзя выбирать эпизод.",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE":
    "Эпизод не принадлежит этому тайтлу.",
  "error.reason.RULE_EPISODE_NOT_FOUND": "Эпизод не найден.",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "Для проверки правила сериала или аниме необходимо указать эпизод.",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE":
    "Не удалось создать движок правил.",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "Данные языков индексатора слишком велики для предварительного расчёта оценки.",
  "error.reason.RULE_INPUT_RETIRED":
    "Правило использует выведенное из эксплуатации поле входных данных.",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "Это правило управляется упрощающей настройкой. Измените настройку вместо редактирования самого правила.",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "Управляемые пакеты локалей TRaSH Guides используют предопределённую политику локали и не допускают фильтрации.",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "Управляемые или отслеживаемые правила необходимо скопировать перед редактированием.",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "Медиафайл не охватывает этот эпизод.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Этот медиафайл не найден у тайтла.",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "Эксклюзивную группу может использовать только одно включённое правило.",
  "error.reason.RULE_PACK_ALREADY_INSTALLED":
    "Этот пакет правил уже установлен.",
  "error.reason.RULE_PACK_FACET_INVALID":
    "Некорректный тип медиа пакета правил.",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "Установка пакета правил вступила в конфликт с другим изменением.",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "Повторяющийся ID шаблона приоритета пакета правил.",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "Настройки пакета правил ссылаются на неизвестный или удалённый шаблон.",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED":
    "Повторяющийся ID шаблона пакета правил.",
  "error.reason.RULE_PACK_UPDATE_INVALID":
    "Обновление пакета правил должно иметь более новую версию.",
  "error.reason.RULE_PACK_UP_TO_DATE":
    "Пакет правил уже обновлён до актуальной версии.",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "Версия или хеш пакета правил не совпадает с проверенным релизом каталога.",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "В режиме предварительного просмотра нельзя одновременно редактировать и копировать правило.",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "Для предварительного просмотра необходим либо черновик, либо сохранённый набор правил.",
  "error.reason.RULE_PUBLISHED_INVALID":
    "Дата публикации должна быть меткой времени в формате RFC 2822 или RFC 3339.",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "Название релиза слишком велико для предварительного расчёта оценки.",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED":
    "Правила из этого пакета нельзя копировать.",
  "error.reason.RULE_SET_FIELD_REQUIRED":
    "Необходимо указать хотя бы одно поле набора правил.",
  "error.reason.RULE_SET_NOT_FOUND": "Набор правил не найден.",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK":
    "Набор правил не отслеживается пакетом правил.",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE":
    "Размер в байтах не может быть отрицательным.",
  "error.reason.RULE_SOURCE_INVALID": "Недопустимый исходный код правила.",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "Исходный код правила использует выведенные из эксплуатации поля.",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "Оценка сохранённого медиафайла рассчитывается по его собственному размеру и данным выдачи; входные данные размера и выдачи применяются только к названию релиза.",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "Фильтр тегов применяется только к управляемым наборам правил.",
  "error.reason.RULE_TARGETS_PERSON":
    "Правила запросов не могут быть нацелены на конкретного человека.",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "При проверке сохранённого правила нельзя передавать черновик или контекст редактирования либо копирования.",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "Проверяйте либо название релиза, либо сохранённый медиафайл, но не оба сразу.",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "Необходимо указать тайтл и либо название релиза, либо сохранённый медиафайл.",
  "error.reason.RULE_TITLE_REQUIRED": "Необходимо указать тайтл.",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "Это правило отслеживается пакетом сообщества. Изменяйте его настройки через отслеживаемый пакет, чтобы изменения состава оставались атомарными, или скопируйте правило для изменения его содержимого.",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "Автоматическое обновление отслеживаемого пакета правил отключено.",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "Отслеживаемый пакет правил изменился; перезагрузите данные и повторите попытку.",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND":
    "Отслеживаемый пакет правил не найден.",
  "error.reason.RULE_TRACKED_RULE_REQUIRED":
    "Отслеживаемое правило отсутствует.",
  "error.reason.RULE_VALIDATION_ERROR": "Ошибка проверки правила.",
  "error.reason.RULE_VALIDATION_FAILED": "Проверка правила не пройдена.",
  "error.reason.RULE_VERSION_INVALID":
    "Версия не соответствует формату семантического версионирования.",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE":
    "Количество голосов не может быть отрицательным.",
  "error.reason.SCRIPTS_SCHEDULE_INVALID": "Недопустимое расписание скрипта.",
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET":
    "Для учётной записи не установлен пароль.",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "Неизвестное утверждение о возможностях субъекта.",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "Администратор отключён параметром SCRYER_DISABLE_DEFAULT_ADMIN; удалите этот параметр и перезапустите приложение, прежде чем использовать администратора по умолчанию.",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED":
    "Необходимо указать пароль администратора.",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "Для SCRYER_ADMIN_PASSWORD_RESET требуется SCRYER_ADMIN_PASSWORD или SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED":
    "Необходимо указать имя пользователя администратора.",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "Для SCRYER_DISABLE_DEFAULT_ADMIN необходим другой включённый локальный администратор с полными правами и пригодным для входа паролем.",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Имя Anonymous зарезервировано для указания субъекта аудита при работе без аутентификации.",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Сеанс аутентификации аннулирован.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "Этот пакет резервной копии зашифрован и требует пароля.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "Резервная копия содержит что-то кроме файлов и папок, поэтому её нельзя восстановить.",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID":
    "Недопустимый пакет резервной копии.",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND":
    "Пакет резервной копии не найден.",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "Недостаточно свободного места на диске, чтобы распаковать эту резервную копию для восстановления.",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "Пакет резервной копии ещё создаётся.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "Таблицы резервной копии не совпадают с тем, что может восстановить эта версия Scryer.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "Резервная копия содержит больше записей, чем бывает в резервной копии Scryer, поэтому её нельзя восстановить.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "Манифест контрольных сумм резервной копии неполон.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH":
    "Контрольная сумма резервной копии не совпадает.",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED":
    "Не удалось создать резервную копию.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "Неизвестный субъект загрузки резервной копии.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "Имя файла в токене загрузки резервной копии не совпадает с запросом.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID":
    "Недопустимый токен загрузки резервной копии.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "Недопустимый вид токена загрузки резервной копии.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Субъект токена загрузки резервной копии не совпадает с действующим субъектом.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "Субъект токена загрузки резервной копии пуст.",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "Недопустимые метаданные шифрования резервной копии.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "Для экспорта резервной копии необходим настроенный мастер-ключ шифрования.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "Для экспорта резервной копии необходим непустой пароль.",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID":
    "Недопустимое имя файла резервной копии.",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "Эта версия формата резервной копии не поддерживается.",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID":
    "Недопустимый манифест резервной копии.",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING":
    "Отсутствует манифест резервной копии.",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND":
    "Метаданные резервной копии не найдены.",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "Путь части резервной копии выходит за пределы корневого каталога пакета.",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "Путь части резервной копии должен указывать на обычный файл.",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "Путь части резервной копии недоступен для чтения.",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "Для полных резервных копий необходимо указать пароль резервной копии.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID":
    "Недопустимые данные секретов резервной копии.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING":
    "Отсутствуют данные секретов резервной копии.",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "У администратора начальной настройки нет пригодных для входа учётных данных.",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "Для нового администратора начальной настройки требуется SCRYER_ADMIN_PASSWORD или SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "Нельзя изменить статус разрешения входа для текущего пользователя.",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Нельзя создать admin, пока SCRYER_DISABLE_DEFAULT_ADMIN имеет значение true.",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER":
    "Нельзя удалить текущего пользователя.",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "Нельзя удалить администратора по умолчанию; вместо этого отключите ему вход.",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "Нельзя удалить последнего администратора с полными правами.",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "Нельзя понизить права последнего администратора с полными правами.",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "Нельзя отключить admin, если нет другого администратора, способного войти в систему.",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "Нельзя отключить последнего администратора с полными правами, способного войти в систему.",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Нельзя создать или выбрать admin, пока SCRYER_DISABLE_DEFAULT_ADMIN имеет значение true.",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "Нельзя лишить себя доступа к управлению пользователями или разрешениями.",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "Нельзя сбросить собственные факторы аутентификации.",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "Не удалось получить ключ подписи загрузки резервной копии для этого пользователя.",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "Не удалось получить ключ подписи кандидата релиза для этого пользователя.",
  "error.reason.SECURITY_CONNECTION_DISABLED":
    "Это подключение для входа отключено.",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "Это подключение для входа не настроено для внешнего входа.",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "Не удалось выделить имя пользователя Scryer для внешней учётной записи.",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "Недопустимые учётные данные.",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE": "Учётные данные недоступны.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT": "Текущий пароль неверен.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID":
    "Недопустимый текущий пароль.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED":
    "Необходимо указать текущий пароль.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "Для повторной аутентификации необходимо указать текущий пароль.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "Учётные данные обнаруживаемого ключа доступа изменились во время аутентификации.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "Учётные данные обнаруживаемого ключа доступа не принадлежат определённому пользователю.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Учётные данные обнаруживаемого ключа доступа не найдены.",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "Учётная запись Emby уже привязана или приглашена.",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "У подключения Emby нет подтверждённого идентификатора сервера.",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Вход через Emby Connect отключён для этого подключения.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Для приглашений Emby необходим сохранённый ключ API интеграции.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Для приглашения Emby необходимо выбрать пользователя Emby из списка.",
  "error.reason.SECURITY_EMBY_SIGN_FAILED": "Не удалось войти через Emby.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "Заголовок зашифрованной резервной копии усечён.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "Заголовок метаданных зашифрованной резервной копии усечён.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "Метаданные зашифрованной резервной копии усечены.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "Недопустимая длина данных зашифрованной резервной копии.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "Поле длины данных зашифрованной резервной копии усечено.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "Данные зашифрованной резервной копии усечены или недопустимы.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "Эта версия зашифрованной резервной копии не поддерживается.",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "Пользователи под внешним управлением не могут установить пароль Scryer.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED":
    "Внешняя учётная запись отключена.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "Внешняя учётная запись отключена; администратор должен восстановить её работоспособность.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Внешняя учётная запись не найдена.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED":
    "Внешняя учётная запись не приглашена.",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "Не удалось вычислить следующий день резервного копирования.",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "Не удалось расшифровать пакет резервной копии: неверный пароль или повреждённые данные.",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "Не удалось получить ключ шифрования резервной копии из пароля.",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Не удалось завершить аутентификацию с обнаруживаемым ключом доступа.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "Не удалось завершить аутентификацию с ключом доступа.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "Не удалось завершить регистрацию ключа доступа.",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Не удалось идентифицировать аутентификацию с обнаруживаемым ключом доступа.",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "Не удалось определить настроенное местное время резервного копирования.",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Не удалось начать аутентификацию с обнаруживаемым ключом доступа.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "Не удалось начать аутентификацию с ключом доступа.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "Не удалось начать регистрацию ключа доступа.",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "Учётная запись Jellyfin уже привязана или приглашена.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "Авторизация подключения Jellyfin изменилась.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "Подключение Jellyfin недоступно.",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Недопустимые учётные данные Jellyfin.",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Для приглашения Jellyfin необходимо выбрать пользователя Jellyfin из списка.",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Для приглашений Jellyfin необходим сохранённый ключ API Jellyfin, чтобы Scryer мог определить неизменяемый ID пользователя.",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "Авторизация привязки Jellyfin изменилась.",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID":
    "Недопустимый ID пользователя Jellyfin.",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Проверка пользователя Jellyfin не пройдена.",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "Нельзя отвязать последний внешний способ входа без локального пароля или ключа доступа.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "Проверочный запрос подтверждения входа уже использован.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "Срок действия проверочного запроса подтверждения входа истёк.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "Проверочный запрос подтверждения входа аннулирован.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "Проверочный запрос подтверждения входа недоступен.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "Пользователь для подтверждения входа недоступен.",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "Неверный формат токена загрузки резервной копии.",
  "error.reason.SECURITY_MALFORMED_TOKEN": "Неверный формат токена.",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING":
    "Ручное резервное копирование уже выполняется.",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "Новый пароль должен отличаться от временного.",
  "error.reason.SECURITY_NOT_ENABLED":
    "Этот поставщик входа не включён для этого использования.",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE": "Клиент OAuth недоступен.",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "Разрешение OAuth не подходит для привязки Jellyfin.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Токены OAuth не могут содержать возможности субъекта.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "Токены OAuth не могут содержать разрешения приложения.",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID":
    "Недопустимые утверждения токена OAuth.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "Аутентификация с ключом доступа не настроена.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "Недопустимые данные ответа аутентификации с ключом доступа.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "Аутентификация с ключом доступа недоступна, пока вход через форму отключён.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "Проверочный запрос ключа доступа не принадлежит текущему пользователю.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Проверочный запрос ключа доступа не относится к этому подтверждению входа.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED":
    "Срок действия проверочного запроса ключа доступа истёк.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "Проверочный запрос ключа доступа не привязан к субъекту.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "Проверочный запрос ключа доступа не относится к процедуре аутентификации.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND":
    "Проверочный запрос ключа доступа не найден.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "Проверочный запрос ключа доступа не относится к процедуре регистрации.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "Сеанс проверочного запроса ключа доступа аннулирован.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "В проверочном запросе ключа доступа сохранена процедура аутентификации.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "В проверочном запросе ключа доступа сохранена процедура регистрации.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "У проверочного запроса ключа доступа неожиданная цель аутентификации.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "У проверочного запроса ключа доступа неожиданная цель регистрации.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "Учётные данные ключа доступа изменились во время аутентификации.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "Учётные данные ключа доступа не принадлежат пользователю проверочного запроса.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Учётные данные ключа доступа не относятся к этому подтверждению входа.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "Ключ доступа с этим ID учётных данных уже зарегистрирован.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Учётные данные ключа доступа не найдены.",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "Фактор аутентификации с ключом доступа больше недоступен.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "Проверочный запрос повторной аутентификации с ключом доступа принадлежит другому пользователю.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Повторная аутентификация с ключом доступа недоступна для этой учётной записи.",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "Недопустимые данные ответа регистрации ключа доступа.",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "Недопустимые утверждения токена регистрации для смены пароля.",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "Неподдерживаемая версия хеша пароля.",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "Пароль должен содержать не менее {{minLength}} символов.",
  "error.passwordLengthRequirement":
    "Пароль не соответствует настроенным требованиям к длине.",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Повторная аутентификация по паролю недоступна для этой учётной записи.",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "Необходимо указать пароль.",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "Учётная запись Plex уже привязана или приглашена.",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Для приглашения в Plex выберите пользователя Plex из списка.",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Для приглашений в Plex нужен сохранённый токен Plex, чтобы Scryer мог определить неизменяемый идентификатор пользователя.",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "Перед использованием Plex для аутентификации необходимо обнаружить сервер Plex.",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "Подготовленный каталог резервной копии содержит неподдерживаемый элемент.",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "Вход администратора восстановления управляется окружением.",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "Учётная запись администратора восстановления управляется извне; восстановить для неё локальный вход невозможно.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "Срок действия кандидата на загрузку релиза истёк; повторите поиск.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "Область действия токена кандидата на загрузку релиза содержит пустой набор эпизодов.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "Недопустимый тип токена кандидата на загрузку релиза.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "В токене кандидата на загрузку релиза отсутствует идентификатор коллекции для области действия.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "В токене кандидата на загрузку релиза отсутствует идентификатор эпизода для области действия.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "В токене кандидата на загрузку релиза отсутствует идентификатор набора эпизодов для области действия.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "В токене кандидата на загрузку релиза отсутствует идентификатор фильма сериала для области действия.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "Для токена кандидата на загрузку релиза требуется указание источника.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "Для токена кандидата на загрузку релиза требуется название источника.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "Область действия токена кандидата на загрузку релиза не соответствует запросу.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Субъект токена кандидата на загрузку релиза не соответствует исполнителю.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "Тайтл в токене кандидата на загрузку релиза не соответствует запросу.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "Неизвестная область действия токена кандидата на загрузку релиза.",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "У релиза меньше сидов, чем минимум для этого индексатора.",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "Запрошенный фактор проверки входа недоступен.",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "Имя пользователя recovery-admin зарезервировано для восстановления экземпляра.",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Токены аутентификации с ограничениями не могут содержать полномочия исполнителя.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME конфликтует с существующим именем пользователя; используйте точное написание сохранённого имени.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME должен указывать на локального администратора, имя которого не зарезервировано.",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "Выбранная учётная запись начальной настройки уже должна быть включённым локальным администратором с полными правами; при потере доступа используйте восстановление.",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "Выбранный пользователь Emby не найден на настроенном сервере.",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "Выбранный пользователь Jellyfin не найден на настроенном сервере.",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "Выбранный пользователь Plex не найден в настроенной учётной записи.",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "Продолжительность сеанса должна составлять от 1 до 365 дней.",
  "error.reason.SECURITY_TOKEN_INVALID": "Недопустимый токен.",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS":
    "Субъект токена больше не существует.",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN": "Неизвестный субъект токена.",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED": "TOTP уже включён.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "Запрос TOTP истёк или не существует. Войдите снова.",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "Срок действия запроса настройки TOTP истёк.",
  "error.reason.SECURITY_USERNAME_REQUIRED":
    "Необходимо указать имя пользователя.",
  "error.reason.SECURITY_USER_ALREADY_EXISTS":
    "Этот пользователь уже существует.",
  "error.reason.SECURITY_USER_NOT_FOUND": "Пользователь не найден.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Меняйте свой пароль в профиле, а не в управлении пользователями.",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID":
    "Недопустимый хеш пароля v2.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "Подключение проверенной внешней учётной записи не соответствует запрошенному подключению.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "Провайдер проверенной внешней учётной записи не соответствует запрошенному провайдеру.",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED":
    "У вас нет разрешения на это действие.",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Завершённая загрузка не найдена.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "Клиенту загрузки назначен отключённый прокси.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "Необходим идентификатор элемента клиента загрузки.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Этот клиент загрузки использует прокси, который больше не существует. Выберите для него другой прокси.",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED":
    "У вас нет доступа к этой библиотеке.",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS":
    "Выполняется операция обслуживания.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG не вернул метаданные для этого фильма.",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED":
    "Необходим идентификатор тайтла.",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE":
    "Идентификаторы тайтлов должны быть положительными.",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "Интервал опроса для получения контента должен составлять не менее 1 секунды.",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "Пороговые значения получения контента не могут быть отрицательными.",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "Интервал обхода для получения контента должен составлять не менее 1 секунды.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "Настройки аниме требуют библиотеки аниме.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "Настройки аниме требуют области действия anime.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "Для автоматического резервного копирования необходим ключ резервной копии.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "Ключ автоматических резервных копий нельзя удалить, пока они включены. Сначала отключите автоматические резервные копии.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "Нельзя одновременно заменить и удалить ключ автоматического резервного копирования в одном запросе.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "Ключ автоматического резервного копирования должен содержать не менее 8 непробельных символов.",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID":
    "Путь резервного копирования должен указывать на каталог.",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE":
    "Путь резервного копирования недоступен для записи.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "Невозможно удалить этот профиль качества: он используется глобально по умолчанию.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "Невозможно удалить этот профиль качества: библиотека разрешает его для запросов.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "Невозможно удалить этот профиль качества: его использует библиотека.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "Невозможно удалить этот профиль качества: он настроен для типа медиа.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "Невозможно удалить этот профиль качества: его используют ожидающие запросы медиа.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "Невозможно удалить этот профиль качества: его используют тайтлы.",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "Нельзя одновременно сохранить и сбросить доверенные прокси.",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "Столбцы представления каталога должны соответствовать сохранённому классу устройства и типу медиаконтента.",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "Набор доверенных сертификатов не содержит читаемого сертификата X.509.",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "Измените пароль администратора по умолчанию, прежде чем включать вход через форму.",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "Настройте включённую учётную запись администратора с полными правами, прежде чем включать вход через форму.",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "Максимальное число объектов согласования за цикл должно быть не меньше 1.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Для этого типа медиа нет библиотеки по умолчанию.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "Доступность фильмов по умолчанию должна быть одним из значений: announced, in_cinemas или released.",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED":
    "Необходим идентификатор профиля задержки.",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "Профиль задержки ссылается на неизвестную библиотеку.",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND":
    "Профиль задержки не найден.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "В каждой записи маршрутизации клиентов загрузки должен быть указан клиент загрузки.",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "Каждая запись доверенного сертификата должна содержать ровно один сертификат X.509.",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY":
    "Не удалось создать каталог резервных копий.",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "Не удалось разобрать завершающие данные PEM доверенного сертификата.",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "Не удалось разобрать блок PEM доверенного сертификата.",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "Не удалось удалить проверочный файл пути резервного копирования.",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "Нельзя отключить вход через форму, пока SCRYER_DISABLE_DEFAULT_ADMIN имеет значение true: при работе без входа используется учётная запись администратора по умолчанию. Сначала удалите эту настройку и перезапустите приложение.",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "Срок хранения истории должен составлять не менее 1 дня.",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "Максимальный размер кеша изображений должен составлять не менее 1 MiB.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "В каждой записи маршрутизации индексаторов должен быть указан индексатор.",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "Язык должен быть кодом языка длиной не более 16 букв, цифр или дефисов.",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED":
    "У вас нет доступа к этой библиотеке.",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND": "Библиотека не найдена.",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "Необходимо указать лимит больше нуля.",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "Необходимо изменить хотя бы одну настройку медиаконтента.",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "Язык метаданных должен иметь одно из значений: eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces или rus.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "Параметр «Отслеживать спецвыпуски и OVA» доступен только для библиотек аниме.",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "Настройки таблицы фильмов не могут включать столбец эпизодов.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "Настройки доступности фильмов требуют библиотеки фильмов.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "Настройки доступности фильмов требуют области действия movie.",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "Рынок выпуска фильма должен быть задан двухбуквенным кодом страны ISO-3166.",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "Интерпретатор должен быть абсолютным путём или именем команды без разделителей пути.",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "Цвет должен быть шестнадцатеричным в формате #RRGGBB.",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "Минимальная длина пароля должна быть не меньше 8.",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "Некорректная группа для прав доступа: числовой идентификатор группы вне допустимого диапазона.",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Выберите персону, если эта настройка не наследует глобальную.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "Параметр «Создавать .plexmatch при импорте» доступен только для сериалов и аниме.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Параметр «Создавать .plexmatch при импорте» доступен только для библиотек сериалов и аниме.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED": "Требуется профиль качества.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Выберите профиль качества, если эта настройка не наследует глобальную.",
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Два идентификатора профилей качества отличаются только регистром букв.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Этот идентификатор профиля качества неоднозначен: идентификаторы профилей отличаются только регистром букв.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "Необходим идентификатор профиля качества.",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND":
    "Профиль качества не найден.",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN":
    "Профиль качества неизвестен.",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "Путь корзины небезопасен или пересекается с управляемыми медиафайлами.",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "Срок хранения в корзине должен быть от 1 до 3650 дней.",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Профиль качества для запросов неизвестен.",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "Предельный интервал повторного согласования не может быть отрицательным.",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED":
    "Необходимо указать путь корневой папки.",
  "error.reason.SETTINGS_ROOT_REQUIRED":
    "Необходима хотя бы одна корневая папка.",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Папки сезонов допустимы только для библиотек сериалов и аниме.",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "Шаблоны папок сезонов поддерживаются только для сериалов и аниме.",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "Продолжительность сеанса должна составлять от 1 до 365 дней.",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "Некорректное значение настройки. Маска прав доступа задаётся восьмеричным числом из 3 или 4 цифр.",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "Необходимо указать источник.",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "Минимальная оценка субтитров в процентах должна быть от 0 до 100.",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "Интервал поиска субтитров должен составлять не менее 1 часа.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "Максимальное смещение синхронизации субтитров не может быть отрицательным.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "Пороговые значения синхронизации субтитров в процентах должны быть от 0 до 100.",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "Порядковый номер столбца таблицы должен быть не меньше 0.",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED":
    "Столбец таблицы не поддерживается.",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "Обновление кеша изображений тайтлов уже выполняется.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "Набор доверенных сертификатов должен содержать сертификаты X.509 в кодировке PEM.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "Набор доверенных сертификатов может содержать только блоки PEM сертификатов X.509.",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "Хотя бы один тип медиа должен оставаться видимым.",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED":
    "Хотя бы один тип медиа должен оставаться включённым.",
  "error.reason.SETTINGS_FACET_DISABLED":
    "Этот тип медиа отключён на этом сервере.",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "В настройках столбцов таблицы один и тот же столбец указан несколько раз.",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "У вас нет разрешения на просмотр профилей качества.",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "У вас нет разрешения на просмотр настроек корзины.",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "У вас нет разрешения на просмотр настроек проверки.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "Плагин архивов не поддерживает этот формат архива субтитров.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "Результат работы плагина архивов вышел за пределы корневого каталога вывода.",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "Архив субтитров не содержит файла субтитров поддерживаемого формата.",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "Файл слишком мал для вычисления хеша файла субтитров.",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND": "Медиафайл не найден.",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "Не настроено ни одного включённого провайдера субтитров.",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "Сопутствующий файл субтитров не должен быть символической ссылкой.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "Архив субтитров содержит слишком много файлов.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "В архиве субтитров несколько файлов с одинаковым приоритетом.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "Материалы субтитров содержат слишком много файлов.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "Материал субтитров превышает ограничения вложенности или входных данных.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "Артефакт субтитров после распаковки превышает ограничение в 128 МиБ.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "Неподдерживаемый формат материала субтитров.",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED":
    "Неподдерживаемый формат субтитров.",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "Недопустимый код языка субтитров.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Ни один установленный плагин субтитров не поддерживает этот тип провайдера.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "Необходимо указать хотя бы одно поле конфигурации провайдера субтитров.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "Настройки провайдера субтитров должны быть допустимым объектом JSON.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "Имя конфигурации провайдера субтитров не должно быть пустым.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Конфигурация провайдера субтитров не найдена.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Этот провайдер субтитров не настроен.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "Тип провайдера субтитров не должен быть пустым.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "Сопутствующий файл субтитров изменился во время проверки содержимого.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "Сопутствующий файл субтитров превышает ограничение размера для проверки содержимого.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "Сопутствующий файл субтитров должен быть обычным файлом.",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "Тайтл не найден.",
  "error.reason.TITLE_NOT_FOUND": "Не удалось найти тайтл.",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "Для поиска в рамках жизненного цикла необходимо принятое подтверждение запуска соответствующего задания получения контента.",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "Для ручной очистки необходимо указать тайтл и тип медиаконтента.",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "Загрузка ожидает согласования повторной попытки.",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "Привязка загрузки изменилась во время повторной попытки; необходимо согласование.",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "У этой загрузки ещё нет устойчивого идентификатора; её исходные файлы остаются удерживаемыми.",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "Повторная попытка загрузки больше не владеет этим заданием.",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Не удалось найти отправленную загрузку.",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND": "Не удалось найти импорт.",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "Импорт изменился во время запроса на его освобождение; обновите очередь.",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "Не удалось найти загрузку повторной попытки импорта.",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "Эта загрузка ещё импортируется; освободите её исходные файлы после завершения импорта.",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "Другой импорт этой загрузки удерживает её исходные файлы; обновите очередь.",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND": "Не удалось найти операцию.",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "Повторная попытка с паролем ожидает согласования; привязка сохранена.",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "Ответ повторной попытки относится к другой загрузке; необходимо согласование.",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "Ответ повторной попытки противоречит наблюдаемому ходу выполнения; необходимо согласование.",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "Очистка исходных файлов уже владеет этой загрузкой.",
  "error.ruleUnknownInputPath":
    "Неизвестный путь входных данных правила: {{path}}. Выберите документированное поле.",
  "error.ruleDynamicInputPath":
    "Этот путь входных данных правила нельзя определить статически: {{path}}. Укажите поле напрямую.",
  "error.rulePackageRequired":
    "Правило должно объявлять назначенный ему пакет.",
  "error.ruleInputImportUnsupported":
    "Обращайтесь к входным данным правила напрямую, а не импортируйте их под другим именем.",
  "error.ruleActionValueNotLiteral":
    "Присвойте этой голове простой литерал: строку в кавычках, целое число для set_lease_days или список строк в кавычках для голов тегов и языков аудио.",
  "error.ruleActionValueInvalid":
    "Значение этой головы недопустимо: имя не может быть пустым, теги должны быть допустимыми метками, срок хранения — от 0 до 3650 дней, а значения отслеживания и языков — из тех, что предлагает Scryer.",
  "error.ruleActionUnknownQualityProfile":
    "Профиля качества с таким именем нет, поэтому правило не может его применить.",
  "error.ruleActionUndefinedTag":
    "Этот тег не определён в Настройки › Теги, поэтому при применении правила он отбрасывается.",
  "settings.regoSnippet.shapeRequest":
    "Задать срок хранения, который запишет одобрение, если факт выполняется.",
  "settings.regoSnippet.tagRequest":
    "Пометить запрошенный тайтл тегом, если факт выполняется.",
  "error.ruleHostHelperRedefined":
    "days_since предоставляется Scryer и не может быть переопределён. Дайте своему помощнику другое имя.",
  "error.ruleUnreferencedRule":
    "Это правило не является действием, и ничто в исходном коде его не использует. Проверьте написание, если оно задумывалось как действие.",
  "error.ruleMatchRequired":
    "Определите логическое правило match для этого условия жизненного цикла.",
  "error.ruleVoteRequired":
    "Определите для этого правила запросов голос (approve, deny или manual), значение, меняющее одобрение, или add_tags.",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "Выберите действие или последовательность действий, но не оба варианта.",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED":
    "Выберите действие или последовательность действий.",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "Для создания последовательности используйте входные данные последовательности действий.",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "Версия схемы последовательности действий не может быть отрицательной.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "Шаг отключения отслеживания принимает только параметр включения дочерних объектов.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "Укажите, распространяется ли шаг отключения отслеживания на дочерние объекты.",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "Шаг изменения профиля качества принимает только целевой профиль.",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "Выберите целевой профиль качества для шага.",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "Шаг поиска принимает только условие поиска.",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "Выберите условие поиска для шага.",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "Шаг изменения тегов принимает только теги.",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED": "Выберите теги для шага.",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "Этот шаг действия не принимает параметры.",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "Выберите срок предоставления доступа для предпросмотра или бессрочный доступ, но не оба варианта.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "Выберите доступность: анонсирован, в кинотеатрах или выпущен.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "Минимальную доступность можно задать только для фильма.",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "Папки сезонов можно задать только для сериалов или аниме.",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "Нумерацию релизов можно задать только для сериалов или аниме.",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "Нумерацию в библиотеке можно задать только для сериалов или аниме.",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "Расширенное отслеживание можно настроить только для сериалов или аниме.",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "Выберите хотя бы один сезон или фильм сериала для расширенного отслеживания.",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "Чтобы выбрать сезоны или фильмы сериала, используйте расширенное отслеживание.",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "Выберите поддерживаемый язык метаданных.",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "Выберите не более 32 параметров поиска.",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "Поисковые псевдонимы должны содержать от 1 до 200 символов без управляющих символов.",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "Выберите настроенную корневую папку библиотеки.",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "Выберите корневую папку в библиотеке тайтла.",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE":
    "Библиотека тайтла недоступна.",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "Выберите поддерживаемый язык поиска.",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID":
    "Конфигурация должна быть корректным JSON.",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "Конфигурация уведомлений должна быть корректным JSON.",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "Включите вход через форму, прежде чем включать вход через медиасервер.",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "Для этой операции используйте сеанс OAuth.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING": "Каталог не существует.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE":
    "Не удаётся прочитать каталог.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE":
    "Не удаётся открыть каталог.",
  "error.reason.INTERFACE_RULE_ACTION_INVALID":
    "Недопустимое определение действия жизненного цикла.",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID":
    "Недопустимый пример для правила запросов.",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "Для автоматического поиска необходим тайтл и, при необходимости, сезон без фильтров раздела «Требуется».",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE":
    "Выберите абсолютный путь к каталогу.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY": "Выберите каталог.",
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK":
    "Элементы фильтра каталога не могут быть пустыми.",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "Выберите минимальную оценку от 0 до 10.",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID":
    "Выберите допустимые теги каталога.",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID":
    "Минимальный год не может превышать максимальный.",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED": "Введите ключ конфигурации.",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID":
    "Введите допустимое конечное число.",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS":
    "Укажите ровно одно значение конфигурации.",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE":
    "Значение конфигурации выходит за допустимый диапазон.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED":
    "Выберите пользовательское задание для запуска.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "Идентификатор пользовательского задания можно использовать только с пользовательским заданием.",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "Выберите поддерживаемый тип медиаконтента.",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK":
    "Элементы фильтра рекомендаций не могут быть пустыми.",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "Выберите допустимое число результатов в разделе.",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "Выберите минимальную оценку от 0 до 10.",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "Выберите поддерживаемый раздел рекомендаций.",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "Минимальный год не может превышать максимальный.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND":
    "Не удалось найти клиент загрузки.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "Выбранный клиент загрузки использует другой тип провайдера.",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID":
    "Недопустимый идентификатор загрузки.",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "Выберите поддерживаемый тип события истории тайтла.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "У каждого запроса должен быть уникальный ключ идемпотентности.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED":
    "Необходим ключ идемпотентности.",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "Выбранная библиотека содержит другой тип медиаконтента.",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "Каждую исходную корневую папку можно сопоставить только один раз.",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "Тип медиаконтента в сопоставлении несовместим.",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "Сопоставьте все исходные корневые папки, прежде чем продолжать.",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED":
    "Подключите источник или добавьте сопоставление.",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "Подключитесь заново, чтобы обнаружить исходную корневую папку перед сопоставлением.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "Для сопоставления источника необходимы ключ и тип источника.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "Сопоставление не соответствует подключённому источнику.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "Сопоставление ссылается на невыбранный источник.",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "Выберите один источник Prowlarr.",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "Выберите корневую папку, принадлежащую выбранной библиотеке.",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "Дождитесь завершения обнаружения источника, прежде чем продолжать.",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "Подключите хотя бы один источник Arr или Prowlarr.",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "Введите базовый URL экземпляра Arr.",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "Выберите число ошибок индексатора от 1 до 100.",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "Для продолжения войдите в интерактивном сеансе.",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "Выберите одну политику эпизодов для списка сериалов или аниме.",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "Выберите допустимые канонические исключения.",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "Выберите список для исключения.",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED":
    "Выберите тип медиаконтента для этого фильтра списка.",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED":
    "Выберите поддерживаемый язык оригинала.",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC":
    "Здесь можно подписываться только на общедоступные списки.",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "Уменьшите число фильтров минимальной оценки.",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "Выберите минимальную оценку в пределах шкалы источника.",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "Выберите шкалу для фильтра оценки.",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "Выберите поддерживаемый источник оценок.",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED":
    "Введите значение для фильтра оценки.",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "Выберите путь назначения или корневую папку, но не оба варианта.",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "Выберите тайтлы или корневую папку библиотеки.",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "Задайте непротиворечивые требования MFA для этого способа входа.",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "Выберите требование MFA для входа через Jellyfin.",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND":
    "Не удалось найти правило жизненного цикла.",
  "error.reason.INTERFACE_METADATA_DATE_INVALID":
    "Введите допустимую дату метаданных.",
  "error.reason.INTERFACE_METADATA_ID_INVALID":
    "Введите допустимый идентификатор метаданных.",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND":
    "Не удалось найти канал уведомлений.",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "Выберите поддерживаемый протокол прокси.",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "Выберите поддерживаемого провайдера прокси.",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID":
    "Время ожидания запроса должно быть положительным.",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "Введите идентификатор профиля качества.",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "Введите имя профиля качества.",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "Минимум недостающих серий для пакета должен быть не меньше 1.",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "Укажите процент от 0 до 100 для многосезонных пакетов.",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "Добавьте хотя бы один уровень качества.",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "Введите допустимое значение профиля качества.",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "Дополнительные данные релиза должны быть объектом JSON.",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "Выберите и сезон, и эпизод.",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "Поиск фильма сериала не может включать сезон или эпизод.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "Этот поиск принимает тайтл, а не произвольный текст. Для поиска по тексту запустите интерактивный поиск.",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "Выберите тайтл для поиска релизов.",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "Выберите срок предоставления доступа или бессрочный доступ, но не оба варианта.",
  "error.reason.INTERFACE_RESERVED_TAG":
    "Для изменения зарезервированных тегов используйте параметры тайтла.",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED":
    "Восстановление доступно только до завершения настройки.",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE":
    "Восстановление недоступно для этой установки.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "Повторно проверьте пакет восстановления, прежде чем продолжать.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID":
    "Загруженный пакет восстановления недопустим.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "Не удалось найти загруженный пакет восстановления. Проверьте пакет ещё раз.",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED": "Выберите корневую папку.",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "Выберите объект для исключений эпизодов или сезонов.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "Выберите сохранённое правило или несохранённое условие, но не оба варианта.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "Выберите сохранённое правило или укажите черновик с его действием.",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "Выберите тайтлы или библиотеку, но не оба варианта.",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED":
    "Выберите тайтлы или библиотеку для предпросмотра.",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "Введите исходный код правила для предпросмотра этого условия.",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "При выборе объектов выбирайте тайтлы, не выбирая библиотеку.",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "Подтвердите запуск встроенного скрипта оболочки.",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND": "Не удалось найти скрипт.",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "Путь к скрипту должен быть абсолютным.",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED":
    "Введите путь к файлу скрипта.",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "Заполните поля, необходимые для этого расписания.",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "Чтобы использовать другой триггер, создайте новый скрипт.",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "Выберите поддерживаемый тип скрипта постобработки.",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "Просмотрите и подтвердите файлы субтитров перед их удалением.",
  "error.reason.INTERFACE_TAG_NOT_FOUND": "Не удалось найти тег тайтла.",
  "error.reason.INTERFACE_TIMESTAMP_INVALID":
    "Введите допустимую временную метку.",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE":
    "Эта установка не соответствует условиям запрошенного обновления.",
  "error.libraryScanAlreadyRunning": "Сканирование библиотеки уже выполняется.",
  "error.externalImportSessionGone":
    "Срок действия этого сеанса импорта истёк. Подключитесь заново, чтобы продолжить.",
  "error.tagAlreadyExists": "Тег с таким именем уже существует.",
  "error.ruleTargetsPerson":
    "Для использования полей автора запроса в правиле необходимы права управления разрешениями.",
  "error.rulePackUpToDate": "Этот набор правил уже обновлён.",
  "error.lifecycleArmCountMismatch":
    "Число кандидатов изменилось. Ещё раз проверьте и подтвердите текущее число.",
  "error.mfaStepUpRequired":
    "Срок действия проверки настроек истёк. Введите код из приложения-аутентификатора, чтобы продолжить.",
  "error.reauthenticationRequired":
    "Подтвердите свою личность, чтобы продолжить.",
  "error.rateLimited": "Слишком много запросов. Повторите попытку чуть позже.",
  "error.authenticationRequired": "Войдите, чтобы продолжить.",
  "error.internal": "Внутренняя ошибка сервера",
  "error.internalReference": "Внутренняя ошибка сервера. Идентификатор: {{id}}",
  "error.disconnected": "Соединение разорвано",
  "httpRelease.refusal.noAudioResource":
    "Ни один медиаресурс не соответствует требуемым языкам аудио.",
  "httpRelease.refusal.unsupportedAuth":
    "Для этого ресурса необходим вход у провайдера, который загрузчик HTTP выполнить не может.",
  "httpRelease.refusal.unknownContainer":
    "Не удалось определить загруженные данные как поддерживаемый видеоконтейнер. Частично загруженный файл сохранён.",
  "httpRelease.refusal.destinationExists":
    "Объект назначения уже существует. Существующие файлы не изменены.",
  "httpRelease.refusal.publicationFailed":
    "Не удалось безопасно разместить завершённую загрузку в этой файловой системе. Частично загруженный файл сохранён.",
  "httpRelease.refusal.recoveryUnverified":
    "Не удалось проверить соответствие существующего результата этой загрузке. Он сохранён для проверки.",
  "palette.title": "Цветовая палитра",
  "palette.description":
    "Выберите оформление своей учётной записи для всех устройств.",
  "palette.scryerDefault": "Scryer по умолчанию",
  "palette.slate": "Сланец",
  "palette.ocean": "Океан",
  "palette.forest": "Лес",
  "palette.plum": "Слива",
  "palette.ember": "Угли",
  "palette.graphite": "Графит",
  "palette.papyrus": "Папирус",
  "palette.choose": "Выбрать цветовую палитру",
  "palette.saveFailed":
    "Не удалось сохранить оформление. Восстановлен предыдущий вариант.",
  "settings.pluginSettings": "Настройки плагинов",
  "settings.pluginSettingsLoadFailed":
    "Не удалось загрузить настройки плагинов.",
  "settings.pluginSettingsLoading": "Загрузка настроек плагинов…",
  "settings.additionalArchivePasswords": "Дополнительные пароли",
  "settings.additionalArchivePasswordsHelp":
    "Один пароль на строку. Используются только тогда, когда архив требует пароль.",
  "settings.pluginSecretSaved":
    "Значение сохранено. Введите новое или удалите сохранённое.",
  "settings.showEnteredPasswords": "Показать введённые пароли",
  "settings.hideEnteredPasswords": "Скрыть введённые пароли",
  "settings.pluginSettingsSaveFailed":
    "Не удалось сохранить настройки плагинов.",
  "settings.regoValidationUnavailable":
    "Проверка недоступна. Проверьте соединение и снова нажмите «Проверить».",
  "settings.regoValidationFailed":
    "Проверка правила не пройдена. Показать ошибки.",
  "settings.regoFileAvailability":
    "Доступно только при оценке импортированного файла с данными о медиаконтенте. При поиске релизов input.file имеет значение null; проверяйте это перед чтением полей.",
  "settings.regoExtraAvailability":
    "Атрибуты, предоставленные индексатором. Ключи зависят от индексатора и не предлагаются в подсказках.",
  "settings.regoSnippetLabel": "Фрагмент кода",
  "settings.regoHelper.blockScore":
    "Вернуть стандартный блокирующий штраф (-10000). Другие составляющие оценки всё ещё могут компенсировать этот штраф.",
  "settings.regoHelper.sizeGib":
    "Преобразовать число байтов в гибибайты (GiB).",
  "settings.regoHelper.langMatches":
    "Сравнить код языка с другим кодом или поддерживаемым псевдонимом языка.",
  "settings.regoHelper.normalizeSource":
    "Нормализовать обозначение источника, например webdl в WEB-DL.",
  "settings.regoHelper.normalizeCodec":
    "Нормализовать обозначение кодека, например x265 в H.265.",
  "settings.regoHelper.lower": "Преобразовать строку в нижний регистр.",
  "settings.regoHelper.upper": "Преобразовать строку в верхний регистр.",
  "settings.regoHelper.count":
    "Подсчитать элементы массива, множества или объекта либо символы строки.",
  "settings.regoHelper.objectGet":
    "Прочитать значение по ключу объекта, возвращая значение по умолчанию при отсутствии ключа. В правилах запросов и жизненного цикла используйте именованный факт входных данных.",
  "settings.regoHelper.startsWith":
    "Вернуть признак того, что строка начинается с префикса.",
  "settings.regoSnippet.scoreEntry":
    "Добавить именованную корректировку оценки при выполнении условия для релиза.",
  "settings.regoSnippet.tagScore":
    "Добавить корректировку оценки для тега тайтла. Замените заполнители тега и оценки.",
  "settings.regoSnippet.nullableField":
    "Проверить наличие группы релиза перед сравнением её имени в нижнем регистре.",
  "settings.regoSnippet.denyRequest":
    "Отклонить запрос, если его признак контента для взрослых имеет значение true.",
  "settings.regoSnippet.manualRequest":
    "Потребовать ручной проверки, когда число недавних одобрений достигает порога.",
  "settings.regoHelper.daysSince":
    "Полные дни между меткой времени RFC3339 и временем вычисления. Только для правил жизненного цикла.",
  "settings.regoSnippet.unmonitorTagged":
    "Отключить отслеживание объекта с тегом.",
  "settings.regoSnippet.tagAfterDays":
    "Пометить тегом объект, добавленный больше заданного числа дней назад.",
  "settings.regoSnippet.setProfile":
    "Перевести крупные тайтлы на указанный профиль качества.",
  "settings.trustedProxiesTitle":
    "Доверенные прокси для ограничения частоты запросов",
  "settings.trustedProxiesHelp":
    "При определении клиентов для ограничения частоты запросов доверять X-Forwarded-For только от этих адресов прокси. Это не меняет правила входа, локальный доступ или исключения из ограничения частоты. Изменения применяются сразу.",
  "settings.trustedProxiesAddresses":
    "Адреса IPv4, IPv6 или CIDR (по одному на строку или через запятую)",
  "settings.trustedProxiesEmptyHelp":
    "Если сохранить пустой список, ни один прокси не будет доверенным. Сохранённые настройки имеют приоритет над SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS.",
  "settings.trustedProxiesSavedSource": "Источник: сохранённые настройки",
  "settings.trustedProxiesEnvironmentSource":
    "Источник: окружение (по умолчанию доверенных прокси нет)",
  "settings.trustedProxiesReset":
    "Использовать окружение / значение по умолчанию",
  "settings.trustedProxiesSaved": "Политика доверенных прокси применена.",
  "settings.trustedProxiesLoadError":
    "Не удалось загрузить настройки доверенных прокси.",
  "settings.trustedProxiesSaveError":
    "Не удалось сохранить настройки доверенных прокси.",
  "mediaInfo.discIntactImport":
    "Образ диска импортируется одним файлом. Явно сопоставьте каждый записанный на диске тайтл с эпизодами.",
  "mediaInfo.discReviewRequired": "Результаты анализа диска требуют проверки",
  "mediaInfo.discImportMovie": "Импортировать фильм",
  "mediaInfo.discSkip": "Пропустить (не назначено)",
  "mediaInfo.discAutomaticChoice": "Автоматически выбрать самый длинный тайтл",
  "mediaInfo.discNoTitles":
    "Поддерживаемые тайтлы на диске не найдены. Исходный файл останется на месте.",
  "label.moreInfo": "Подробнее",
  "series.interactiveSearchSeason": "Поиск сезона",
  "help.seasonInteractiveSearchTooltip":
    "Выполнить поиск по всему этому сезону сейчас и выбрать релиз для добавления в очередь.",
  "label.retry": "Повторить",
  "label.account": "Учётная запись",
  "label.advanced": "Расширенные",
  "label.custom": "Пользовательский",
  "label.filterOptions": "Параметры фильтра",
  "label.noMatchingOptions": "Нет подходящих вариантов",
  "label.duration": "Длительность",
  "label.output": "Вывод",
  "label.multiEpisodePack": "Пакет из нескольких эпизодов",
  "label.multiEpisodePackHint":
    "Этот релиз содержит не только эпизод, который вы искали.",
  "nav.dashboard": "Панель управления",
  "nav.group.overview": "Обзор",
  "dashboard.commandDescription": "Обзор операций",
  "dashboard.greetingMorning": "Доброе утро, {{name}}",
  "dashboard.greetingAfternoon": "Добрый день, {{name}}",
  "dashboard.greetingEvening": "Добрый вечер, {{name}}",
  "dashboard.attentionCount": "Требуют внимания: {{count}}",
  "dashboard.attentionCountOne": "1 элемент требует внимания",
  "dashboard.allClear": "Всё работает без проблем.",
  "dashboard.sourceRequests": "запросы",
  "dashboard.sourceImports": "импорт",
  "dashboard.sourcePlugins": "плагины",
  "dashboard.sourceIndexers": "индексаторы",
  "dashboard.pluginUpdateCount": "Обновления плагинов: {{count}}",
  "dashboard.pluginUpdateCountOne": "1 обновление плагина",
  "dashboard.pluginBreaking": "Несовместимые изменения",
  "dashboard.pluginUpdateAll": "Обновить все",
  "dashboard.pluginManage": "Управление",
  "dashboard.statLibrary": "Библиотека",
  "dashboard.statWindow": "24 ч",
  "dashboard.metricMovies": "фильмы",
  "dashboard.metricSeries": "сериалы",
  "dashboard.metricAnime": "аниме",
  "dashboard.metricQueued": "в очереди",
  "dashboard.metricUpgrades": "улучшено",
  "dashboard.metricImported": "импортировано",
  "dashboard.metricFailed": "с ошибкой",
  "dashboard.deltaHint": "Изменение по сравнению с предыдущими 24 часами",
  "dashboard.manualImports": "Ручной импорт",
  "dashboard.recentlyImported": "Недавно импортировано",
  "dashboard.storage": "Хранилище",
  "dashboard.activeQueue": "Активная очередь",
  "dashboard.viewAll": "Все",
  "dashboard.approveRequest": "Одобрить {{name}}",
  "dashboard.dismissRequest": "Отклонить {{name}}",
  "dashboard.upgradeBadge": "Улучшение",
  "dashboard.newImportBadge": "Новый импорт",
  "dashboard.emptyRequests": "Нет ожидающих запросов.",
  "dashboard.emptyImports": "Нет импортов, требующих внимания.",
  "dashboard.emptyImported": "Пока ничего не импортировано.",
  "dashboard.emptyIndexers": "Индексаторы не настроены.",
  "dashboard.emptyClients": "Клиенты загрузки не настроены.",
  "dashboard.emptyStorage": "Корневые папки не настроены.",
  "dashboard.emptyQueue": "Ничего не загружается.",
  "dashboard.columnIndexer": "Индексатор",
  "dashboard.columnSearch": "Поиск",
  "dashboard.columnGrab": "Получение",
  "dashboard.columnFail": "Сбой",
  "dashboard.columnQuota": "Квота",
  "dashboard.columnStatus": "Статус",
  "dashboard.columnClient": "Клиент",
  "dashboard.columnActive": "Активные",
  "dashboard.columnQueue": "Очередь",
  "dashboard.healthCount": "Исправны: {{healthy}}/{{total}}",
  "dashboard.erroringCount": "С ошибками: {{count}}",
  "dashboard.erroringCountOne": "1 с ошибкой",
  "dashboard.downCount": "Недоступны: {{count}}",
  "dashboard.downCountOne": "1 недоступен",
  "dashboard.unmetered": "Без ограничений",
  "dashboard.statusOk": "В норме",
  "dashboard.statusError": "Ошибка",
  "dashboard.rootCount": "Корневые папки: {{count}}",
  "dashboard.rootCountOne": "1 корневая папка",
  "dashboard.storageFree": "Свободно: {{size}}",
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop сообщает для этой папки данные основного диска Mac. Реальное свободное место может отличаться.",
  "dashboard.storageUnavailable": "Данные об использовании недоступны",
  "dashboard.storageUsage": "{{used}}/{{total}} ТиБ",
  "dashboard.storageLibrarySize": "{{size}} в этой библиотеке",
  "dashboard.storageRootSize": "здесь {{size}}",
  "dashboard.storageRingHint":
    "Эта папка занимает {{folder}} % диска. Диск заполнен на {{disk}} %.",
  "dashboard.tagLow": "МАЛО",
  "dashboard.tagCrit": "КРИТ",
  "dashboard.queueCount": "Активны: {{count}}",
  "dashboard.queueCountOne": "1 активная",
  "dashboard.columnType": "Тип",
  "dashboard.requestedBy": "Запросили: {{names}}",
  "dashboard.panel.stats": "Краткая сводка",
  "dashboard.panel.statsDescription":
    "Размер библиотеки, получение релизов и импорт за последние 24 часа.",
  "dashboard.panel.requestsDescription":
    "Запросы, ожидающие одобрения, начиная с самых старых.",
  "dashboard.panel.manualImportsDescription":
    "Загрузки, которые не удалось импортировать автоматически.",
  "dashboard.panel.recentlyImportedDescription":
    "Последние тайтлы и эпизоды, добавленные в библиотеку.",
  "dashboard.panel.indexersDescription":
    "Состояние индексаторов, поиск, получение релизов и квота API.",
  "dashboard.panel.downloadClientsDescription":
    "Состояние клиентов загрузки и текущая активность.",
  "dashboard.panel.storageDescription":
    "Используемое место в каждой корневой папке.",
  "dashboard.panel.activeQueueDescription":
    "Текущие загрузки и оставшееся время.",
  "dashboard.layout.edit": "Редактировать панель управления",
  "dashboard.layout.editing": "Редактирование панели управления",
  "dashboard.layout.editHint":
    "Перетаскивайте блоки для перемещения, а их края или углы — для изменения размера.",
  "dashboard.layout.editHintStacked":
    "Перетаскивайте блоки, чтобы изменить их порядок.",
  "dashboard.layout.panels": "Блоки",
  "dashboard.layout.reset": "Восстановить по умолчанию",
  "dashboard.layout.resetConfirmTitle": "Сбросить панель управления?",
  "dashboard.layout.resetConfirmDescription":
    "Для всех размеров экрана будет восстановлена стандартная компоновка. Ваша сохранённая компоновка будет удалена.",
  "dashboard.layout.unsavedTitle": "Несохранённые изменения панели управления",
  "dashboard.layout.unsavedDescription":
    "Вы изменили расположение блоков панели управления, но не сохранили его. Выйти и отменить эти изменения?",
  "dashboard.layout.trayTitle": "Блоки панели управления",
  "dashboard.layout.trayDescription":
    "Перетащите блок на панель управления или добавьте его в конец.",
  "dashboard.layout.placed": "На панели управления",
  "dashboard.layout.addPanel": "Добавить {{name}}",
  "dashboard.layout.dragPanel": "Перетащить {{name}} на панель управления",
  "dashboard.layout.movePanel": "Переместить {{name}}",
  "dashboard.layout.removePanel": "Убрать {{name}}",
  "dashboard.layout.configurePanel": "Настроить {{name}}",
  "dashboard.layout.applyPanelSettings": "Применить",
  "dashboard.layout.empty":
    "На панели управления нет блоков. Откройте раздел «Блоки», чтобы добавить их.",
  "dashboard.layout.saved": "Компоновка панели управления сохранена.",
  "dashboard.layout.saveFailed":
    "Не удалось сохранить компоновку панели управления.",
  "dashboard.layout.resetDone":
    "Восстановлена стандартная компоновка панели управления.",
  "dashboard.layout.resetFailed":
    "Не удалось сбросить компоновку панели управления.",
  "dashboard.layout.refusal.columnsOutOfRange":
    "В этой компоновке используется число столбцов, которое сервер не принимает.",
  "dashboard.layout.refusal.tooManyPanels":
    "В этой компоновке больше блоков, чем допускает сервер.",
  "dashboard.layout.refusal.panelIdInvalid":
    "В этой компоновке указан блок, который сервер не распознаёт.",
  "dashboard.layout.refusal.panelIdDuplicate":
    "В этой компоновке один и тот же блок размещён дважды.",
  "dashboard.layout.refusal.outsideGrid":
    "Один из блоков этой компоновки находится за пределами сетки.",
  "dashboard.layout.refusal.sizeInvalid":
    "У одного из блоков этой компоновки не задана ширина или высота.",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "У одного из блоков этой компоновки настройки, которые сервер не может сохранить.",
  "settings.enableFormLogin": "Включить вход",
  "settings.securitySetAdminPasswordTitle": "Задайте пароль администратора",
  "settings.securitySetAdminPasswordDescription":
    "У вашей учётной записи ещё нет пароля. Задайте его сейчас, и Scryer включит вход с этим паролем.",
  "settings.securitySetAdminPasswordAction": "Задать пароль и включить",
  "settings.securitySetAdminPasswordMinLength": "Не менее {{count}} символов.",
  "settings.securityPasswordTooShort":
    "Пароль должен содержать не менее {{count}} символов.",
  "settings.securityAccessControl": "Управление доступом",
  "profile.apiKeyMfaTitle": "Подтвердите личность для создания ключа API",
  "profile.apiKeyMfaDescription":
    "Введите код из приложения-аутентификатора или код восстановления, чтобы продолжить создание ключа API.",
  "profile.apiKeyMfaCode":
    "Код из приложения-аутентификатора или код восстановления",
  "settings.indexerClients": "Управление клиентами",
  "indexerClients.endpoints": "Конечные точки",
  "indexerClients.existing": "Клиенты индексаторов",
  "indexerClients.none": "Клиентов индексаторов пока нет.",
  "indexerClients.key": "Ключ",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "Заменить ключ для {{name}}?",
  "indexerClients.revokeConfirmTitle": "Отозвать ключ для {{name}}?",
  "indexerClients.mfaTitle":
    "Подтвердите личность для изменения клиентов индексаторов",
  "indexerClients.mfaDescription":
    "Введите код из приложения-аутентификатора или код восстановления, чтобы продолжить изменение клиентов индексаторов.",
  "indexerClients.secretOnce":
    "Сохраните этот ключ сейчас. Он больше не будет показан.",
  "indexerClients.apiKey": "Ключ API",
  "indexerClients.keyActive": "Ключ активен",
  "indexerClients.keyRevoked": "Ключ отозван",
  "indexerClients.lastUsed": "Последнее использование",
  "indexerClients.never": "Никогда",
  "indexerClients.outcome.caps": "Ответ о возможностях подготовлен",
  "indexerClients.outcome.search": "Ответ на поиск подготовлен",
  "indexerClients.outcome.partial": "Частичный ответ на поиск подготовлен",
  "indexerClients.outcome.artifact": "Загрузка получена",
  "indexerClients.outcome.refused": "Запрос отклонён",
  "indexerClients.outcome.unavailable": "Запрос временно недоступен",
  "indexerClients.outcome.failed": "Ошибка запроса",
  "indexerClients.outcome.unknown": "Результат недоступен",
  "indexerClients.edit": "Редактировать клиент",
  "indexerClients.rotate": "Заменить ключ",
  "indexerClients.revoke": "Отозвать ключ",
  "indexerClients.create": "Создать клиент",
  "indexerClients.name": "Имя клиента",
  "indexerClients.protocols": "Разрешённые протоколы",
  "indexerClients.grants": "Доступные индексаторы",
  "indexerClients.allCategories": "Разрешить все категории этого индексатора",
  "indexerClients.grantAll": "Предоставить доступ ко всем индексаторам",
  "indexerClients.grantIndexer": "Индексатор",
  "indexerClients.granted": "Доступ предоставлен",
  "indexerClients.grantAllCategories": "Все категории",
  "indexerClients.enableRequiresKey":
    "Замените ключ перед включением этого клиента.",
  "indexerClients.error.enableRequiresKey":
    "Ключ этого клиента отозван. Замените ключ перед его включением.",
  "indexerClients.categories": "Разрешённые категории",
  "indexerClients.noCategories":
    "Категории не выбраны: этот индексатор не вернёт клиенту никаких результатов.",
  "indexerClients.save": "Сохранить клиент",
  "indexerClients.keyChangeWarning":
    "Текущий ключ и ссылки получения с ним немедленно перестанут работать. Укажите новый ключ в используемом инструменте, чтобы восстановить доступ.",
  "indexerClients.error.session":
    "Войдите в свою учётную запись для управления клиентами индексаторов. Пропуск входа для локальных IP не распространяется на ключи клиентов.",
  "indexerClients.error.permissions":
    "Для управления клиентами индексаторов необходимы все разрешения приложения.",
  "indexerClients.error.key":
    "Ключ клиента недействителен, отозван или отключён.",
  "indexerClients.error.unavailable":
    "Управление клиентами индексаторов недоступно.",
  "indexerClients.error.missing":
    "Этот клиент больше не существует. Обновите список клиентов.",
  "indexerClients.error.changed":
    "Этот клиент изменился. Обновите список клиентов и откройте его заново перед сохранением.",
  "indexerClients.error.name":
    "Введите имя клиента длиной от 1 до 120 байт без управляющих символов.",
  "indexerClients.error.grant":
    "Выберите существующие отдельные индексаторы, каждый не более одного раза, с допустимыми ограничениями категорий.",
  "indexerClients.error.revision": "Лимит ревизий этого клиента исчерпан.",
  "settings.proxyTestTitle": "Проверить {{name}}",
  "settings.proxyTestUrl": "URL для проверки",
  "settings.proxyTestDescription":
    "Получить этот URL через сохранённый прокси и показать публичный IP, сообщённый конечной точкой.",
  "settings.proxyTestSolverDescription":
    "Попросить сервис решения проверок получить этот URL и показать его исходящий IP. Это проверяет получение данных, но не подтверждает решение проверок или маршрут остального трафика Scryer.",
  "settings.proxyTestRunning": "Проверка исходящего соединения…",
  "settings.proxyTestExitIp": "Выходной IP-адрес прокси",
  "settings.proxyTestSolverIp": "Выходной IP-адрес сервиса обхода защиты",
  "settings.proxyTestNoIp": "Ответ не содержит распознаваемого IP-адреса.",
  "settings.libraryEffectiveValue": "Действующее значение: {{value}}",
  "settings.searchLanguages": "Языки поиска релизов",
  "settings.searchLanguagesHelp":
    "Названия релизов для дополнительного поиска, по порядку. Автоматический поиск использует их как запасной вариант; интерактивный пробует все.",
  "settings.searchAliases": "Собственные названия для поиска релизов",
  "settings.searchAliasesHelp": "Разделяйте названия точками с запятой",
  "settings.libraryMetadataLanguageLabel": "Язык метаданных",
  "settings.libraryEffectiveMetadataLanguage":
    "Действующее значение: {{value}}",
  "settings.librarySeasonFoldersLabel": "Папки сезонов",
  "settings.libraryEffectiveSeasonFolders": "Действующее значение: {{value}}",
  "settings.libraryInheritGlobal":
    "Наследовать глобальное значение по умолчанию",
  "settings.useSeasonFoldersLabel": "Использовать папки сезонов",
  "settings.useSeasonFoldersHelp":
    "Размещать файлы эпизодов в папке соответствующего сезона или спецвыпусков.",
  "jobs.action.runArtworkNow": "Запустить сейчас (вне расписания)",
  "jobs.builtin.title": "Расписание заданий",
  "jobs.custom.title": "Ваши задания",
  "jobs.custom.description":
    "Скрипты, которые вы запускаете по расписанию или по запросу.",
  "jobs.custom.add": "Добавить задание",
  "jobs.custom.addTitle": "Добавить задание",
  "jobs.custom.editTitle": "Изменить задание",
  "jobs.custom.editorDescription":
    "Напишите скрипт или укажите путь к нему на диске, затем выберите время запуска.",
  "jobs.custom.empty":
    "Заданий пока нет. Добавьте скрипт для запуска по расписанию.",
  "jobs.custom.edit": "Изменить задание",
  "jobs.custom.enable": "Включить задание",
  "jobs.custom.disable": "Отключить задание",
  "jobs.custom.disabled": "Отключено",
  "jobs.custom.delete": "Удалить задание",
  "jobs.custom.capturedOutput": "Сохранённый вывод",
  "jobs.custom.noOutput": "Запусков с сохранённым выводом пока нет.",
  "jobs.custom.started": "Начало",
  "jobs.custom.duration": "Длительность",
  "jobs.custom.exitCode": "Код завершения",
  "settings.movieAvailability": "Доступность фильмов",
  "settings.libraryMovieAvailabilityDescription":
    "Переопределите настройки доступности раздела «Фильмы» для этой библиотеки. Каждый фильм по-прежнему может иметь собственный минимальный порог доступности.",
  "settings.movieAvailabilityFacetDescription":
    "Когда автоматический поиск начинает искать фильм. Каждая библиотека фильмов может переопределить эти настройки, а каждый фильм — задать собственный минимальный порог доступности.",
  "settings.movieDefaultAvailability":
    "Минимальный порог доступности по умолчанию",
  "settings.movieDefaultAvailabilityHelp":
    "Применяется ко всем фильмам, для которых не задан собственный минимальный порог доступности.",
  "settings.movieReleaseMarket": "Рынок выпуска",
  "settings.movieReleaseMarketHelp":
    "Двухбуквенный код страны ISO-3166 для выбора дат выхода в кинотеатрах, в цифровом виде и на физических носителях.",
  "settings.movieAvailabilityDelay": "Смещение даты доступности (дни)",
  "settings.movieAvailabilityDelayHelp":
    "Отрицательные значения разрешают получение заранее, положительные откладывают его. При нуле поиск начинается в дату выхода.",
  "settings.movieAvailabilityStatus.available": "Доступен",
  "settings.movieAvailabilityStatus.waiting": "Ожидание",
  "settings.movieAvailabilityStatus.unknown": "Неизвестно",
  "settings.movieAvailability.known": "Известная дата",
  "settings.movieAvailability.estimated": "Расчётная дата",
  "settings.movieAvailability.reason.available": "Выбранный порог достигнут.",
  "settings.movieAvailability.reason.release_dates_unknown":
    "Даты выхода пока неизвестны.",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "Обновляются даты для выбранного рынка.",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "Дата выхода в кинотеатрах неизвестна.",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "Дата выхода в цифровом виде или на физических носителях неизвестна.",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "Не удалось прочитать известную дату выхода для домашнего просмотра.",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "Рассчитано по самой ранней дате выхода в цифровом виде или на физических носителях на любом рынке.",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "Рассчитано как 90 дней после самой ранней даты выхода в кинотеатрах на любом рынке.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "Рассчитано по самой ранней дате выхода в кинотеатрах на любом рынке.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "Рассчитано по самой ранней дате выхода для домашнего просмотра на любом рынке.",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "Ожидание даты выхода.",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "Итоговая дата выхода вне допустимого диапазона.",
  "settings.seedingProfiles": "Профили сидирования",
  "settings.seedingProfileExisting": "Существующие профили сидирования",
  "settings.seedingProfileNone":
    "Профили сидирования не настроены. Торренты добавляются в загрузку без целей сидирования Scryer и подчиняются собственным ограничениям клиента загрузки.",
  "settings.seedingProfileCreate": "Создать профиль",
  "settings.seedingProfileCreateNew": "Создать профиль сидирования",
  "settings.seedingProfileEdit": "Изменить профиль",
  "settings.seedingProfileConfirmDiscardTitle":
    "Отменить текущие изменения профиля сидирования?",
  "settings.seedingProfileConfirmDiscardDescription":
    "Текущие изменения профиля сидирования будут потеряны.",
  "settings.seedingProfileDeleteConfirm": "Удалить этот профиль сидирования?",
  "settings.seedingProfileNameLabel": "Название",
  "settings.seedingProfileNamePlaceholder":
    "Например: приватный трекер — коэффициент 1.0",
  "settings.seedingProfileGoalPlaceholder":
    "Оставьте пустым для использования собственного ограничения клиента",
  "settings.seedingProfileRatioLabel": "Коэффициент отдачи",
  "settings.seedingProfileRatioHelp":
    "Прекратить сидирование при достижении этого коэффициента отдачи. Если поле пустое, используется собственное ограничение клиента загрузки.",
  "settings.seedingProfileSeedTimeFormatHint":
    "Длительность, например 90m, 36h, 1d 12h или 2w. Число без единиц означает минуты.",
  "settings.seedingProfileSeedTimeLabel": "Время сидирования",
  "settings.seedingProfileMinimumSeedersLabel": "Минимум сидов",
  "settings.seedingProfileMinimumSeedersHelp":
    "Для добавления в загрузку релизов из индексатора с этим профилем требуется не меньше указанного числа сидов. Оставьте пустым для системного значения по умолчанию; введите 0 для отключения проверки.",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "Индексаторы, не сообщающие число сидов, всегда допускаются.",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "Минимум из профиля, назначенного только через правило маршрутизации клиента загрузки, не применяется: проверка выполняется до выбора клиента, поэтому используется профиль индексатора, затем профиль, импортированный из Prowlarr, затем профиль по умолчанию.",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "Пустое поле наследует настройку «Минимум сидов по умолчанию», а не значение, импортированное из Prowlarr: назначение этого профиля индексатору под управлением Prowlarr заменяет импортированный минимум.",
  "settings.seedingProfileMinimumSeedersPlaceholder":
    "Оставьте пустым для системного значения по умолчанию",
  "settings.seedingProfileMinimumSeedersOffBadge": "Проверка сидов отключена",
  "settings.seedingProfileMinimumSeedersBadge": "Сидов: ≥ {{value}}",
  "settings.seedingMinimumSeedersFloorLabel": "Минимум сидов по умолчанию",
  "settings.seedingMinimumSeedersFloorHelp":
    "Применяется, если индексатор, из которого получен релиз, не охвачен профилем сидирования. Введите 0, чтобы повсеместно разрешить релизы без сидов.",
  "settings.seedingMinimumSeedersFloorSaved":
    "Минимум сидов по умолчанию сохранён.",
  "settings.seedingProfileSeedTimeHelp":
    "Прекратить сидирование, когда торрент раздаётся указанное время. Если поле пустое, используется собственное ограничение клиента загрузки.",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "В Transmission нет ограничения общего времени сидирования, поэтому там используется ограничение времени простоя.",
  "settings.seedingProfileBehaviorColumn": "Поведение",
  "settings.seedingProfileSeasonPackSummary": "Пакеты сезонов: {{value}}",
  "settings.seedingProfileIgnoresMinimums": "Игнорирует минимумы трекера",
  "settings.seedingProfileNoneAvailable":
    "Профилей пока нет — создайте профиль в разделе «Настройки → Профили сидирования»",
  "settings.seedingProfileSeasonPackAdvanced":
    "Переопределения для пакетов сезонов (расширенные)",
  "settings.seedingProfileSeasonPackModeLabel": "Цели для пакетов сезонов",
  "settings.seedingProfileSeasonPackModeHelp":
    "При наследовании указанные выше цели используются и для пакетов сезонов. При переопределении вместо них применяются цели для пакетов сезонов.",
  "settings.seedingProfileSeasonPackInherit": "Наследовать",
  "settings.seedingProfileSeasonPackOverride": "Переопределить",
  "settings.seedingProfileSeasonPackRatioLabel":
    "Коэффициент отдачи для пакетов сезонов",
  "settings.seedingProfileSeasonPackSeedTimeLabel":
    "Время сидирования для пакетов сезонов",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "Используется только в режиме переопределения. Пустое поле передаёт соответствующую цель под управление клиента загрузки.",
  "settings.seedingProfileHonorTrackerMinimumsLabel":
    "Учитывать минимумы трекера",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "Повышать итоговые цели до минимального коэффициента отдачи и времени сидирования, указанных релизом, чтобы приватные трекеры не фиксировали нарушение hit and run.",
  "settings.seedingProfilePostImportTrackingLabel": "После импорта",
  "settings.seedingProfilePostImportTrackingHelp":
    "Продолжает ли Scryer управлять торрентом после импорта файлов.",
  "settings.seedingProfilePostImportTrackingPark":
    "Продолжать управление до достижения целей",
  "settings.seedingProfilePostImportTrackingHandOff":
    "Передать управление клиенту загрузки",
  "settings.seedingProfilePostImportTrackingHandOffBadge":
    "Управление передано",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "После импорта Scryer прекращает управление этим торрентом: запись остаётся в клиенте, никогда не удаляется автоматически и исчезает из очереди. Цели сидирования и действие при их достижении больше не применяются — действуют собственные ограничения клиента. Во время сидирования файлы по-прежнему импортируются через жёсткие ссылки или копирование.",
  "settings.seedingProfileGoalMetActionLabel": "При достижении цели",
  "settings.seedingProfileGoalMetActionHelp":
    "Что происходит с торрентом после достижения цели сидирования.",
  "settings.seedingProfileGoalMetRemoveEntry": "Удалить запись",
  "settings.seedingProfileGoalMetStopSeeding": "Прекратить сидирование",
  "settings.seedingProfileGoalMetKeep": "Продолжить сидирование",
  "settings.seedingProfileNeverRemoveLabel": "Никогда не удалять",
  "settings.seedingProfileNeverRemoveHelp":
    "Запрещает любое автоматическое удаление торрентов, добавленных в загрузку с этим профилем, даже после достижения цели. Их придётся удалять вручную.",
  "settings.seedingProfileNeverRemoveBadge": "Никогда не удаляется",
  "settings.seedingProfileDefaultTitle": "Профиль сидирования по умолчанию",
  "settings.seedingProfileDefaultLabel":
    "Применяется, если нет более конкретного соответствия",
  "settings.seedingProfileDefaultHelp":
    "Используется при добавлении торрентов в загрузку, если профиль не указан ни у индексатора, ни в правиле маршрутизации клиента загрузки.",
  "settings.seedingProfileDefaultNone":
    "Без профиля по умолчанию — использовать собственные ограничения клиента",
  "settings.seedingProfileDefaultBadge": "По умолчанию",
  "settings.seedingProfileMissing": "Профиль «{{id}}» отсутствует",
  "settings.seedingProfileSaved": "Профиль сидирования сохранён.",
  "settings.seedingProfileSaveError":
    "Не удалось сохранить профиль сидирования.",
  "settings.seedingProfileDeleted": "Профиль сидирования удалён.",
  "settings.seedingProfileDeleteError":
    "Не удалось удалить профиль сидирования.",
  "settings.seedingProfileDefaultSaved":
    "Профиль сидирования по умолчанию сохранён.",
  "settings.seedingProfileProwlarrManaged": "Под управлением Prowlarr",
  "settings.seedingProfileProwlarrManagedMinimum":
    "Под управлением Prowlarr · минимум сидов: {{count}}",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "Под управлением Prowlarr · минимум 1 сид",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "Под управлением Prowlarr · проверка сидов отключена",
  "settings.seedingProfileInherit": "Наследовать значение по умолчанию",
  "settings.seedingProfileInheritProwlarrMinimum":
    "Наследовать значение по умолчанию · минимум сидов Prowlarr: {{count}}",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "Наследовать значение по умолчанию · минимум 1 сид Prowlarr",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "Наследовать значение по умолчанию · проверка сидов Prowlarr отключена",
  "settings.seedingProfileRoutingInherit":
    "Наследовать глобальное значение по умолчанию",
  "settings.seedingProfileColumn": "Профиль сидирования",
  "settings.seedingProfileIndexerLabel": "Профиль сидирования для {{name}}",
  "settings.seedingProfileRoutingLabel": "Профиль сидирования для {{name}}",
  "settings.seedingProfileNotApplicable": "Только для торрент-индексаторов",
  "status.indexerSeedingProfileSaving": "Сохранение профиля сидирования…",
  "status.indexerSeedingProfileSaved":
    "Профиль сидирования для «{{name}}» сохранён.",
  "settings.renameFunctionOptionalGroupTitle": "Необязательная группа",
  "settings.renameOptionalGroupDescription":
    "Выводить группу, только если её условный токен имеет значение. Необязательные группы нельзя вкладывать друг в друга.",
  "settings.renameTokenTitleWithArticle":
    "Название с переносом начального артикля в конец с учётом языка метаданных",
  "settings.renameTokenTitleFirstCharacter":
    "Первая буква или цифра после сортировки артиклей с учётом языка; сохраняет нелатинские символы, при отсутствии подходящего символа используется _",
  "rename.namingLanguage": "Язык именования: {{language}}",
  "rename.organizingFolderChanges":
    "Тайтлов со сменой папки организации: {{count}}",
  "settings.renameValidationInvalidOptionalGroup":
    "Недопустимая необязательная группа",
  "settings.renameValidationNestedOptionalGroup":
    "Необязательные группы нельзя вкладывать друг в друга",
  "settings.renameValidationUnsupportedOptionalFallback":
    "Необязательные группы не поддерживают запасные ветви",
  "rename.noRenamableFiles": "Нет файлов, требующих переименования.",
  "rename.blockedFiles":
    "Не удастся переименовать файлов: {{count}}. Из-за них переименование этого тайтла будет остановлено.",
  "rename.sampleNote":
    "Показаны первые {{shown}} из {{renamable}} файлов для переименования.",
  "settings.apiExplorerLabel": "Включить обозреватель API",
  "settings.apiExplorerHelp":
    "Добавляет GraphiQL в пункт навигации «API» для пользователей с правом управления системными настройками. Запросы выполняются с правами доступа к библиотекам, предоставленными ключом API или OAuth.",
  "apiExplorer.accessMode": "Режим доступа",
  "apiExplorer.renameTab": "Переименовать вкладку",
  "apiExplorer.tabName": "Название вкладки",
  "apiExplorer.apiKey": "Ключ API",
  "apiExplorer.oauth": "Приложение OAuth",
  "apiExplorer.apiKeyHelp":
    "Ваши права доступа к приложению и библиотекам без интерактивного доступа к учётной записи. Подписки недоступны.",
  "apiExplorer.oauthHelp":
    "Только ваши права доступа к библиотекам. Настройки приложения и операции с учётными записями недоступны.",
  "apiExplorer.sessionHelp":
    "Используется текущий сеанс. Учётные данные и настройка клиента не требуются.",
  "theme.label": "Тема",
  "search.addConfigMinAvailabilityNoReleaseDate":
    "Дата выхода пока неизвестна. Автоматический поиск начнётся, когда она станет известна.",
  "search.monitorType.advanced": "Расширенный",
  "monitorSelection.seasons": "Сезоны",
  "monitorSelection.seriesMovies": "Фильмы сериала",
  "monitorSelection.specials": "Спецвыпуски",
  "monitorSelection.season": "Сезон {{number}}",
  "monitorSelection.seasonNamed": "Сезон {{number}}: {{name}}",
  "monitorSelection.selectAll": "Выбрать всё",
  "monitorSelection.clear": "Очистить",
  "monitorSelection.retry": "Повторить",
  "monitorSelection.loading": "Загрузка сезонов…",
  "monitorSelection.loadFailed": "Не удалось загрузить сезоны этого тайтла.",
  "monitorSelection.noSeasons":
    "Для этого тайтла не получено ни одного сезона.",
  "monitorSelection.unavailable":
    "Для расширенного отслеживания требуется соответствие в TVDB, которого у этого результата нет.",
  "monitorSelection.emptyHint":
    "Выберите хотя бы один сезон или фильм сериала.",
  "monitorSelection.summaryPrefix": "Запрошено: {{selection}}",
  "monitorSelection.summaryMovies": "Фильмы: {{movies}}",
  "toast.catalogAdded": "Добавлено в каталог",
  "toast.catalogAddedAutoSearch": "Автоматический поиск поставлен в очередь.",
  "toast.releaseGrabbed": "Релиз добавлен в загрузку",
  "toast.titleImported": "Тайтл импортирован",
  "toast.viewInCatalog": "Открыть в каталоге",
  "toast.viewInActivity": "Открыть в активности",
  "title.renameAction": "Переименовать",
  "title.moveAction": "Переместить",
  "title.topBilledCast": "В главных ролях",
  "title.dubCast": "Актёры дубляжа",
  "title.dubCastLanguage": "Язык",
  "title.clearBlockedRelease": "Убрать {{releaseName}} из списка блокировки",
  "title.clearBlockedReleaseHint":
    "Убрать этот релиз из списка блокировки, чтобы его снова можно было добавить в загрузку",
  "title.markedBadFile": "Помечен плохим",
  "title.badFileEntry": "Плохой файл ({{size}})",
  "title.unmarkBadFile": "Снять пометку с плохого файла {{releaseName}}",
  "title.unmarkBadFileAction": "Снять пометку",
  "title.unmarkBadFileHint":
    "Снять пометку, чтобы тот же файл снова можно было импортировать.",
  "title.bulkRenameTitle": "Переименовать выбранные тайтлы",
  "title.bulkRenameDescription":
    "Просмотрите и примените переименования для выбранных тайтлов ({{count}}).",
  "title.files": "Файлы",
  "pendingImports.searchYearLabel": "Год",
  "pendingImports.searchYearPlaceholder": "Год",
  "pendingImports.searchYearClear": "Очистить год",
  "pendingImports.searchYearHint":
    "Год получен при сканировании. Очистите его, чтобы расширить поиск, если в имени файла указан неверный год.",
  "pendingImports.searchRequestFailed":
    "Не удалось выполнить поиск метаданных: {{error}}",
  "pendingImports.alreadyInLibrary": "Уже в этой библиотеке",
  "pendingImports.attachToExistingTitle": "Привязать к существующему тайтлу",
  "pendingImports.attachSuccess": "Ожидающий импорт привязан к {{name}}.",
  "pendingImports.reason.invalid_title_folder_ownership":
    "Папка тайтла требует восстановления",
  "pendingImports.invalidOwnershipHelp":
    "За этим тайтлом ошибочно закреплена корневая папка библиотеки или её родительская папка. Проверьте восстановление папки тайтла в разделе «Активность». Исходные файлы сохранены; не перемещайте файлы в записанную корневую папку.",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "Поиск метаданных не смог определить внешний идентификатор этой папки; попытка повторится при следующем сканировании",
  "nzb.currentFile": "Текущий файл",
  "nzb.movieAvailabilityWarning": "Автоматический поиск ожидает: {{reason}}",
  "nzb.recommended": "Рекомендуется",
  "activity.activityFilter.warning": "Предупреждение",
  "queue.state.importedSeeding": "Импортирован · Сидирование",
  "queue.state.waitingForDiskSpace": "Ожидание места на диске",
  "activity.refreshTimedOut": "Время ожидания обновления истекло",
  "activity.refreshBehind":
    "Обновление очереди не отразило последние изменения. Повторите попытку.",
  "activity.retry": "Повторить",
  "activity.loadMore": "Загрузить ещё",
  "activity.staleData":
    "Показан результат последнего успешного запроса. Обновить данные не удалось.",
  "activity.countUnknown":
    "Число импортов, требующих внимания, пока недоступно",
  "activity.runningJobs": "Выполняется длительных задач: {{count}}",
  "activity.countStale":
    "Число импортов, требующих внимания, может быть устаревшим",
  "queue.state.warning": "Предупреждение",
  "queue.seeding.stateSeeding": "Сидирование",
  "queue.seeding.stateGoalMet": "Цель сидирования достигнута",
  "queue.seeding.stateHeldPrivate": "Сидирование · приватный",
  "queue.seeding.stateNeverRemove": "Бессрочное сидирование",
  "queue.seeding.ratio": "Коэффициент отдачи: {{value}}",
  "queue.seeding.seedTime": "Время сидирования: {{value}}",
  "queue.seeding.private": "Приватный трекер",
  "queue.seeding.privateTooltip":
    "Приватный трекер. Scryer никогда не удаляет этот торрент из клиента самостоятельно, если не достигнута цель профиля сидирования.",
  "queue.assignTitleSearchHint": "Введите название тайтла для поиска…",
  "queue.passwordRetryAccepted": "Пароль обновлён, повторная попытка принята.",
  "queue.passwordRetryRefused":
    "Клиент загрузки отклонил повторную попытку. Загрузка сохранена.",
  "queue.passwordRetryUncertain":
    "Результат повторной попытки неизвестен. Загрузка сохранена до согласования состояния; ещё одна повторная попытка не отправлена.",
  "queue.passwordRetryFailed":
    "Не удалось запустить повторную попытку с паролем. Обновите задание, чтобы проверить его текущее состояние.",
  "queue.belowMinimumSeeders":
    "Сидов меньше минимума, заданного для этого индексатора.",
  "importHistory.showPassword": "Показать пароль",
  "importHistory.hidePassword": "Скрыть пароль",
  "settings.passwordMinLengthError":
    "Пароль должен содержать не менее {{min}} символов.",
  "settings.temporaryPassword": "Временный пароль",
  "settings.resetPassword": "Сбросить пароль",
  "settings.setTemporaryPassword": "Задать временный пароль",
  "settings.temporaryPasswordHelp":
    "После локального входа пользователь должен заменить этот пароль. Передайте его по отдельному безопасному каналу.",
  "settings.passwordChangeRequired": "Требуется смена пароля",
  "settings.temporaryPasswordResetTitle": "Задать временный пароль?",
  "settings.temporaryPasswordResetDescription":
    "Это отзовёт активные сеансы пользователя {{name}} и потребует выбрать новый пароль после локального входа.",
  "settings.advancedConfig": "Расширенные настройки",
  "settings.indexerRateLimits": "Ограничения частоты запросов",
  "settings.arrImportAction": "Импорт из Arr",
  "settings.ruleAiPrompt": "Запрос для ИИ",
  "settings.ruleAiPromptTitle": "Создать правило с помощью ИИ",
  "settings.ruleAiPromptDescription":
    "Опишите желаемый результат, затем скопируйте запрос в ИИ-помощник.",
  "settings.ruleAiPromptOutcome": "Желаемый результат",
  "settings.ruleAiPromptOutcomePlaceholder":
    "Например: начислять 100 баллов релизам с японской аудиодорожкой.",
  "settings.ruleAiPromptCopy": "Копировать запрос",
  "settings.ruleAiPromptCopied": "Скопировано",
  "settings.arrImportTitle": "Импортировать пользовательские форматы Arr",
  "settings.arrImportSource": "Исходное приложение",
  "settings.arrImportJson": "JSON пользовательских форматов",
  "settings.arrImportJsonPlaceholder":
    "Вставьте один пользовательский формат или массив пользовательских форматов.",
  "settings.arrImportReviewAction": "Проверить форматы",
  "settings.arrImportReview":
    "Готово к преобразованию пользовательских форматов: {{count}}",
  "settings.arrImportNoFormats":
    "В этом JSON не найдено допустимых пользовательских форматов.",
  "settings.arrImportInvalidJson":
    "Вставьте корректный JSON, экспортированный из Sonarr или Radarr.",
  "settings.arrImportRefusalTooLarge":
    "Вставьте не более {{maxBytes}} байт JSON.",
  "settings.arrImportRefusalEmpty":
    "Вставьте хотя бы один пользовательский формат.",
  "settings.arrImportRefusalTooMany":
    "Вставьте не более {{maxFormats}} пользовательских форматов за раз.",
  "settings.arrImportReviewFailed":
    "Не удалось проверить эти пользовательские форматы.",
  "settings.arrImportScore": "Баллы",
  "settings.arrImportScoreRequired":
    "Перед преобразованием введите целое число баллов для {{name}}.",
  "settings.arrImportSuggestedScore": "Предлагаемые баллы: {{score}}.",
  "settings.arrImportUseSuggestion": "Использовать предложение",
  "settings.arrImportScoreReasonExported": "Используются баллы из экспорта.",
  "settings.arrImportScoreReasonDefault":
    "Используются баллы по умолчанию из экспорта; ниже доступны другие варианты из профилей.",
  "settings.arrImportScoreReasonPreference":
    "Название формата выражает предпочтение.",
  "settings.arrImportScoreReasonPenalty":
    "Название формата обозначает нечто нежелательное.",
  "settings.arrImportScoreReasonExtras":
    "Судя по всему, формат выявляет дополнительные материалы или образцы.",
  "settings.arrImportAmbiguousScore":
    "Для этого формата предложено несколько значений баллов. Выберите нужное.",
  "settings.arrImportTranslate": "Преобразовать в Rego",
  "settings.arrImportTranslationFailed":
    "Преобразование не удалось. Вставленный JSON по-прежнему доступен для проверки или повторной попытки.",
  "settings.arrImportResultSummary":
    "Преобразовано: {{translated}}; отключено для исправления вручную: {{disabled}}.",
  "settings.arrImportDraftName": "Импортированные пользовательские форматы Arr",
  "settings.arrImportDraftDescription":
    "Импортировано из JSON пользовательских форматов Arr.",
  "settings.arrImportDiagnostics": "Примечания к преобразованию",
  "settings.arrImportApply": "Использовать импортированный черновик",
  "settings.arrImportDialogDescription":
    "Импорт пользовательских форматов Sonarr или Radarr как правил оценки.",
  "settings.arrImportTabConnect": "Подключение",
  "settings.arrImportTabPaste": "Вставить JSON",
  "settings.arrImportBaseUrl": "Базовый URL",
  "settings.arrImportApiKey": "Ключ API",
  "settings.arrImportStart": "Начать импорт",
  "settings.arrImportStartAnother": "Импортировать снова",
  "settings.arrImportRunning": "Импорт пользовательских форматов…",
  "settings.arrImportRunFailed":
    "Импорт остановился, не сохранив ни одного правила.",
  "settings.arrImportCounts":
    "Пользовательских форматов: {{total}}; сохранено: {{saved}}, на проверку: {{review}}, пропущено: {{skipped}}, с ошибкой: {{failed}}",
  "settings.arrImportStateSaved": "Сохранено, отключено",
  "settings.arrImportStateNeedsReview":
    "Сохранено, отключено, требует проверки",
  "settings.arrImportStateSavedFailedTranslation": "Сохранено без перевода",
  "settings.arrImportStateSkipped": "Уже существует, пропущено",
  "settings.arrImportStatePending": "Ожидает",
  "settings.arrImportStateFailed": "Не импортировано",
  "settings.arrImportUnmatchedProfiles":
    "Профили качества без профиля Scryer с тем же именем: {{names}}",
  "settings.arrImportDuplicateProfiles":
    "Имена профилей качества, которые источник повторяет с разными оценками: {{names}}",
  "settings.arrImportDiagnosticAt": "{{message}} ({{location}})",
  "settings.maintainerrImportAction": "Перенести из Maintainerr",
  "settings.maintainerrImportTitle": "Перенос из Maintainerr",
  "settings.maintainerrImportDescription":
    "Scryer читает группы правил работающего Maintainerr и сохраняет каждую как правило жизненного цикла.",
  "settings.maintainerrImportBaseUrl": "URL Maintainerr",
  "settings.maintainerrImportStart": "Начать импорт",
  "settings.maintainerrImportStartAnother": "Импортировать снова",
  "settings.maintainerrImportRunning": "Импорт групп правил…",
  "settings.maintainerrImportRunningCount":
    "Импорт групп правил… {{done}} из {{total}}",
  "settings.maintainerrImportRunFailed":
    "Импорт остановился до того, как были сохранены все группы правил.",
  "settings.maintainerrImportCounts":
    "Групп правил: {{total}}; сохранено: {{saved}}, сохранено без перевода: {{untranslated}}, пропущено: {{skipped}}, не импортировано: {{failed}}",
  "settings.maintainerrImportStateSaved": "Сохранено, отключено",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "Сохранено без перевода, отключено",
  "settings.maintainerrImportStateSkipped": "Уже существует, пропущено",
  "settings.maintainerrImportStatePending": "Ожидает",
  "settings.maintainerrImportStateFailed": "Не импортировано",
  "settings.maintainerrImportSeverityError": "Не переведено",
  "settings.maintainerrImportSeverityWarning": "Проверьте",
  "settings.maintainerrImportDiagnostic": "{{severity}}: {{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}: {{message}} (правило {{rule}})",
  "settings.maintainerrImportCode.groupInvalid":
    "Правила группы в том виде, как их объединяет Maintainerr, никогда не совпадут.",
  "settings.maintainerrImportCode.groupRulesDisabled":
    "Группа не использует правила.",
  "settings.maintainerrImportCode.groupRulesEmpty": "В группе нет правил.",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "В группе больше правил, чем вмещает одно правило жизненного цикла.",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "Тип медиа группы не тот, с которым работает Scryer.",
  "settings.maintainerrImportCode.ruleInvalid": "Правило составлено неверно.",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "Правило сравнивает с другим свойством, которого нет.",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "Правило для пользователя не называет пользователя.",
  "settings.maintainerrImportCode.applicationUnknown":
    "Правило читает приложение, которого нет в списке Maintainerr, обычно не подключённое к нему.",
  "settings.maintainerrImportCode.propertyUnknown":
    "Правило читает свойство, которого нет в списке Maintainerr.",
  "settings.maintainerrImportCode.propertyUnmapped":
    "Правило читает свойство, для которого у Scryer нет соответствующего факта.",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "Правило читает коллекции, плейлисты или метки медиасервера.",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "Правило читает свойство, которое у Scryer есть только для другого типа медиа.",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "Сравнение в правиле нельзя точно выразить в Scryer.",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "Правило сравнивает даты на равенство, а это зависит от часового пояса Maintainerr.",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "Правило читает список, который в Scryer хранится лишь частично, так что оно могло бы совпасть с тайтлами, с которыми не совпало бы в Maintainerr.",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "Правило срабатывает при отсутствии значения, а в Scryer его может не быть там, где в Maintainerr оно есть.",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "Правило сравнивает дату, которую Scryer может записать иначе, чем Maintainerr, в направлении, при котором оно могло бы совпасть с лишними тайтлами.",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "Правило называет пользователя, которого нет в Scryer, и совпало бы с каждым тайтлом без его просмотров.",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "В Maintainerr группа относится к одной библиотеке медиасервера; импортированное правило относится ко всем библиотекам Scryer.",
  "settings.maintainerrImportCode.customValueInvalid":
    "Значение правила нельзя прочитать так, как его читает Maintainerr.",
  "settings.maintainerrImportCode.actionMissing": "У группы нет действия.",
  "settings.maintainerrImportCode.actionUnsupported":
    "У действия группы нет аналога в Scryer для её типа медиа.",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "Профиля качества группы нет в списке Sonarr или Radarr.",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "Ни один профиль качества Scryer не называется как профиль качества группы.",
  "settings.maintainerrImportCode.sourceTooLarge":
    "Переведённое правило больше, чем допускается для правила жизненного цикла.",
  "settings.maintainerrImportCode.sourceInvalid":
    "Переведённое правило не прошло проверку правил жизненного цикла.",
  "settings.maintainerrImportCode.usernameUnknown":
    "Правило называет пользователя, которого нет в Scryer, поэтому для этого пользователя оно ни с чем не совпадает.",
  "settings.maintainerrImportCode.factApproximate":
    "Правило читает факт Scryer, который немного отличается от факта Maintainerr.",
  "settings.maintainerrImportCode.actionApproximate":
    "Действие группы соответствует действиям Scryer, которые немного отличаются от действий Maintainerr.",
  "settings.arrImportDiagnosticAtCondition": "{{message}} (условие {{number}})",
  "settings.refReleaseNormalizedTokens":
    "Упорядоченные нормализованные токены, полученные парсером релиза",
  "settings.refReleaseHasHdrFallback":
    "Истина, если парсер релиза обнаруживает резервный слой HDR",
  "settings.refReleaseStereoscopy":
    "Формат представления, заявленный в названии релиза; null означает, что он неизвестен",
  "settings.refSectionStereoscopy": "— Стереоскопическое представление",
  "settings.refStereoPresentation":
    "Значения two_d, three_d или mixed_2d_3d; это сведения из названия, а не проверенные свойства потоков",
  "settings.refStereoLayout":
    "Значения side_by_side, top_bottom, frame_sequential, row_interleaved, column_interleaved, checkerboard или anaglyph; null, если значение не указано, противоречиво или смешано",
  "settings.refStereoSampling":
    "Значения half или full для расположения рядом или сверху/снизу; null, если неизвестно",
  "settings.refStereoEncoding":
    "Значение mvc при явном подтверждении маркером 3D; null, если неизвестно",
  "settings.refReleaseStereoscopyTokens":
    "Канонические стереотокены: stereo:two_d, stereo:three_d, stereo:mixed_2d_3d, stereo:has_3d, stereo:layout:<layout>, stereo:sampling:half/full, stereo:encoding:mvc и stereo:<field>_conflict. Пустое значение означает отсутствие сведений. Исходные normalized_tokens сохраняют первоначальный смысл.",
  "settings.refReleaseRevision":
    "Числовая ревизия релиза: 0 для оригинала, 1 для PROPER/REPACK/RERIP, 2 для REPACK2 и так далее",
  "settings.refReleaseProtocol":
    "Протокол загрузки: usenet, torrent или http; null, если неизвестен. Фиксируется из записи индексатора для импорта и последующего пересчёта баллов. Для старых файлов остаётся неизвестным, если в записи индексатора не сохранились метаданные протокола.",
  "settings.ruleTestListingProtocol": "Протокол загрузки",
  "settings.ruleTestModeLabel": "Что проверить",
  "settings.ruleTestModeRelease": "Название релиза",
  "settings.ruleTestModeStoredFile": "Проверить сохранённый файл",
  "settings.ruleTestStoredFile": "Сохранённый файл",
  "settings.ruleTestStoredFileHelp":
    "Баллы рассчитываются по размеру самого файла и данным записи индексатора, зафиксированным при добавлении в загрузку.",
  "settings.ruleTestStoredFileSelectTitle":
    "Сначала выберите тайтл из библиотеки",
  "settings.ruleTestStoredFileLoading": "Загрузка файлов…",
  "settings.ruleTestStoredFilePlaceholder": "Выберите файл",
  "settings.ruleTestStoredFileNone": "У этого тайтла или эпизода нет файлов",
  "settings.ruleTestStoredFileFilter": "Фильтровать файлы",
  "settings.ruleTestStoredFileLoadFailed":
    "Не удалось загрузить файлы этого тайтла.",
  "settings.ruleTestListingFacts": "Данные записи индексатора",
  "settings.ruleTestListingFactsHelp":
    "Необязательные данные записи индексатора. Для правил все пустые поля считаются неизвестными (null). Возраст релиза рассчитывается от времени публикации до текущего момента.",
  "settings.ruleTestListingPublishedAt": "Дата публикации",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31, 2024-01-31T12:00:00Z или Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "Положительные голоса",
  "settings.ruleTestListingThumbsDown": "Отрицательные голоса",
  "settings.ruleTestListingPasswordProtected": "Защищён паролем",
  "settings.ruleTestListingUnknown": "Неизвестно",
  "settings.ruleTestListingYes": "Да",
  "settings.ruleTestListingNo": "Нет",
  "settings.ruleTestListingIndexerLanguages":
    "Языки индексатора (через запятую)",
  "settings.ruleTestListingExtra": "Дополнительные атрибуты (объект JSON)",
  "settings.ruleTestListingPublishedAtInvalid":
    "Дата публикации должна быть датой (2024-01-31), временем RFC 3339 с секундами и часовым поясом (2024-01-31T12:00:00Z) или датой RFC 2822 (Wed, 31 Jan 2024 12:00:00 +0000).",
  "settings.ruleTestListingVotesInvalid":
    "Число голосов должно быть целым неотрицательным числом.",
  "settings.ruleTestListingExtraInvalid":
    "Дополнительные атрибуты должны быть объектом JSON.",
  "settings.ruleTestResultRelease": "Оценённый релиз",
  "settings.ruleTestResultListingUnknown":
    "Данные записи индексатора неизвестны: файл найден сканированием, принят под управление или импортирован до начала сохранения снимков записей, поэтому для правил все эти данные имеют значение null.",
  "settings.ruleTestResultAgeDays": "Возраст (дни)",
  "settings.ruleTestResultAgeAtGrab":
    "{{days}} на момент добавления в загрузку",
  "settings.ruleTestResultCapturedAt": "Зафиксировано",
  "settings.refProfileScoringPersona":
    "Итоговый стиль оценки: balanced, audiophile, efficient или compatible",
  "settings.refProfileScoringOverrides":
    "Явно заданные параметры профиля; null оставляет значение стиля оценки по умолчанию без изменений",
  "settings.refSectionScoringOverrides": "— Переопределения оценки",
  "settings.refOverrideX265":
    "Разрешать HEVC не в 4K; null наследует значение стиля оценки по умолчанию",
  "settings.refOverrideDolbyVision":
    "Отклонять Dolby Vision без резервного варианта; null наследует значение стиля оценки по умолчанию",
  "settings.refOverrideCompact":
    "Предпочитать компактные кодировки; null наследует значение стиля оценки по умолчанию",
  "settings.refOverrideLossless":
    "Предпочитать звук без потерь; null наследует значение стиля оценки по умолчанию",
  "settings.refOverrideUpscaled":
    "Штрафовать релизы с повышенным разрешением исходного видео; null наследует значение стиля оценки по умолчанию",
  "settings.refCtxCoverageTotalRuntime":
    "Суммарная длительность в минутах всех элементов, охваченных релизом, если известна",
  "settings.refCtxCoverageMemberRuntime":
    "Длительность в минутах одного из охваченных элементов, если известна",
  "settings.refCtxCoverageMemberCount":
    "Число охваченных элементов, если известно",
  "settings.pluginAutoUpdateEnabled":
    "Автоматически устанавливать патч-обновления плагинов",
  "settings.pluginAutoUpdateEnabledHelp":
    "Если включено, задание обновления каталога плагинов по расписанию (или его ручной запуск) обновляет официальные плагины до последней патч-версии, например 1.0.1 → 1.0.2, и устанавливает оптимизированные сборки установленной версии при их наличии. Минорные и мажорные обновления остаются под управлением администратора.",
  "settings.externalUrl": "Внешний URL",
  "settings.externalUrlHint":
    "URL для доступа из браузера, используемый в ссылках воспроизведения Jellyfin или Emby.",
  "label.watchIn": "Смотреть в",
  "settings.pluginBlocked": "Заблокирован",
  "settings.pluginBlockedNotRunning": "Не запущен",
  "status.pluginAutoUpdateSettingsSaved":
    "Настройка автоматического обновления плагинов сохранена.",
  "form.indexerRateLimitSeconds": "Минимум секунд между запросами",
  "form.indexerRateLimitSecondsPlaceholder": "Без задержки",
  "form.indexerRateLimitSecondsInvalid":
    "Минимум секунд между запросами должен быть целым числом; оставьте поле пустым для отключения задержки.",
  "form.indexerMaxQueriesPerMinute": "Максимум запросов в минуту",
  "form.indexerMaxQueriesPerMinutePlaceholder": "Без ограничений",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "Максимум запросов в минуту должен быть целым числом не меньше 1; оставьте поле пустым для отключения ограничения.",
  "form.indexerMaxRequestsPerMonth": "Максимум запросов в месяц",
  "form.indexerMaxGrabsPerMonth": "Максимум загрузок в месяц",
  "form.indexerMonthlyLimitPlaceholder": "Без ограничений",
  "form.indexerMonthlyLimitHelp":
    "Учитывается только трафик этого экземпляра Scryer. Загрузка резервируется до получения файла и остаётся учтённой, если результат неизвестен. Лимиты сбрасываются в 00:00 UTC в первый день месяца.",
  "form.indexerMaxRequestsPerMonthInvalid":
    "Максимум запросов в месяц должен быть целым числом не меньше 1 или пустым.",
  "form.indexerMaxGrabsPerMonthInvalid":
    "Максимум загрузок в месяц должен быть целым числом не меньше 1 или пустым.",
  "form.subtitleProviderFacetsRequired":
    "Выберите хотя бы один тип содержимого. Scryer никогда не выполняет поиск через провайдера, у которого не выбран ни один тип.",
  "qualityProfile.qualityPreference": "Приоритет качества",
  "qualityProfile.qualityPreferenceHelp":
    "Наиболее предпочтительное — вверху. По этому порядку релизы сравниваются на шаге «Уровень качества» в порядке решения. Новые уровни добавляются с самым низким приоритетом.",
  "qualityProfile.moveQualityTierUp": "Переместить {{value}} вверх",
  "qualityProfile.moveQualityTierDown": "Переместить {{value}} вниз",
  "qualityProfile.dragQualityTier":
    "Перетащите, чтобы изменить порядок {{value}}",
  "seasonSection.seasonSearchResults": "Результаты поиска: {{season}}",
  "seriesOverview.selectColumn": "Выбрать",
  "seriesOverview.layoutSeasonOther": "Другие эпизоды",
  "seriesOverview.officialEpisodeNumber": "Официальный номер: {{number}}",
  "seriesOverview.selectEpisodeForDelete": "Выбрать {{name}}",
  "seriesOverview.selectSeasonForDelete": "Выбрать все эпизоды в {{name}}",
  "seriesOverview.deleteSelectedEpisodeFiles": "Удалить выбранные: {{count}}",
  "seriesOverview.deleteEpisodeFilesTitle": "Удалить файлы выбранных эпизодов",
  "seriesOverview.deleteEpisodeFilesDescription":
    "Файлы выбранных эпизодов будут безвозвратно удалены с диска. Записи эпизодов сохранятся.",
  "seriesOverview.deleteEpisodeFilesSummary":
    "Файлов: {{files}}; эпизодов: {{episodes}}",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "Не удалось предварительно проверить файлов: {{count}}. Их удаление может завершиться ошибкой.",
  "mediaFile.reviewRequired": "Требуется проверка",
  "mediaFile.discReviewInventory":
    "Тайтлы из последней проверки. Сохранённый выбор и привязки эпизодов останутся без изменений, пока вы не сохраните проверенный вариант.",
  "scoring.current": "Текущие баллы",
  "scoring.score": "Баллы",
  "scoring.previous": "Предыдущие баллы",
  "scoring.change": "Изменение",
  "scoring.decision": "Решение",
  "scoring.manualOverride": "Ручной выбор",
  "scoring.needsRefresh": "Требуется обновление",
  "scoring.timeSensitive": "Зависит от времени",
  "scoring.customRule": "Пользовательское правило",
  "scoring.systemRule": "Системное правило",
  "scoring.rejected": "Отклонён",
  "scoring.refreshOne": "Пересчитать баллы",
  "scoring.refreshSelected": "Пересчитать баллы",
  "scoring.refreshFailed":
    "Не удалось пересчитать баллы. Проверьте выбранные элементы и права доступа.",
  "mediaFile.commentary": "Комментарии",
  "mediaFile.audioDescription": "Тифлокомментарий",
  "mediaFile.hearingImpaired": "Для слабослышащих",
  "mediaFile.program": "Программа {{id}}",
  "mediaFile.discTitle": "Тайтл диска для воспроизведения",
  "mediaFile.discReviewAction": "Диск требует внимания",
  "mediaFile.discOutcomeAutomatic":
    "Воспроизводится тайтл {{id}} ({{duration}}), автоматически выбранный как самый длинный тайтл с завершённой проверкой.",
  "mediaFile.discOutcomeManual":
    "Воспроизводится тайтл {{id}} ({{duration}}), выбранный вами. Автоматический выбор для этого диска отключён.",
  "mediaFile.discOutcomeUnselected":
    "Не удалось выбрать тайтл для воспроизведения. Выберите его ниже.",
  "mediaFile.discOutcomeIncomplete":
    "Проверка выбранного тайтла не завершена ({{status}}). Выберите тайтл с завершённой проверкой или проверьте файл повторно.",
  "mediaFile.discChooseTitle": "Какой тайтл воспроизводить",
  "mediaFile.discAutomaticCurrent": "Сейчас выбран тайтл {{id}}",
  "mediaFile.discTitleChapterCount": "Глав: {{count}}",
  "mediaFile.discTitleAudioCount": "Аудиодорожек: {{count}}",
  "mediaFile.discTitleNotSelectable": "Проверка: {{status}}",
  "mediaFile.discTitleMissing": "Больше нет на диске",
  "mediaFile.discPlaying": "Воспроизводится",
  "mediaFile.discUseTitle": "Использовать этот тайтл",
  "mediaFile.discStreamsAndChapters": "Потоки и главы",
  "mediaFile.discTechnicalDetails": "Технические сведения",
  "mediaFile.discTitleIdentity": "Тайтл {{id}}",
  "mediaFile.discInspectTitles": "Проверить потоки и главы тайтла",
  "mediaFile.discAngleInventory":
    "Ракурсов: {{count}}. При проверке медиа анализируется первый ракурс, если он доступен.",
  "mediaFile.discTitleAliases": "Эквивалентные идентификаторы тайтлов: {{ids}}",
  "mediaFile.discTitleBudgetExhausted":
    "При проверке этого тайтла достигнут лимит анализа.",
  "mediaFile.discTitleStreams": "Потоки тайтла",
  "mediaFile.discTitleStreamsUnknown":
    "Не удалось получить метаданные потоков этого тайтла.",
  "mediaFile.discTitleChapters": "Главы тайтла",
  "mediaFile.discTitleChaptersUnknown":
    "Не удалось получить метаданные глав этого тайтла.",
  "mediaFile.discChapterIdentity": "Глава {{id}}",
  "mediaFile.discEpisodeMapping": "Привязать тайтлы диска к эпизодам",
  "mediaFile.discMappingScope":
    "Выберите один эпизод для каждого тайтла воспроизведения, созданного на диске. Тайтлы без привязки не делают эпизоды доступными. ISO остаётся одним файлом.",
  "mediaFile.discMappingSave": "Сохранить привязки эпизодов",
  "mediaFile.discMappingFailed": "Не удалось сохранить привязки эпизодов",
  "mediaFile.discMappingLoading": "Загрузка эпизодов…",
  "mediaFile.discMappingNone": "Без эпизода",
  "mediaFile.discAutomatic": "Автоматически: самый длинный допустимый тайтл",
  "mediaFile.discSaving": "Проверка тайтла…",
  "mediaFile.discSelectionFailed": "Не удалось сохранить выбор тайтла диска",
  "mediaFile.analysisHeading": "Проверка медиа: {{status}}",
  "mediaFile.analysisLatestInspection":
    "Последняя проверка: {{status}}, {{time}}",
  "mediaFile.analysisPreviousRetained":
    "Предыдущая сохранённая проверка оставлена без изменений.",
  "mediaFile.analysisNoneSaved": "Для этого файла нет сохранённой проверки.",
  "mediaFile.analysisBudgetExhausted": "Лимит проверки исчерпан.",
  "mediaFile.analysisSummary":
    "Длительность: {{duration}} · общий: {{overall}} · видео: {{video}}",
  "mediaFile.analysisBudgetStopped":
    "Проверка остановлена по достижении лимита анализа.",
  "mediaFile.analysisProgram": "Программа {{id}}",
  "mediaFile.analysisProgramStreams": "потоки {{ids}}",
  "mediaFile.analysisSelected": "выбрано",
  "mediaFile.analysisChapters": "Главы",
  "mediaFile.analysisAttachments": "Вложения",
  "mediaFile.analysisUnknownType": "неизвестный тип",
  "mediaFile.analysisBytes": "{{count}} байт",
  "mediaFile.analysisCaptionService":
    "Служба субтитров {{standard}} № {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "неизвестный язык",
  "mediaFile.streamUnknownCodec": "неизвестный кодек",
  "mediaFile.streamLanguage": "Язык",
  "mediaFile.streamProfileLevel": "Профиль / уровень",
  "mediaFile.streamBitrate": "Битрейт",
  "mediaFile.streamEstimatedBitrate": "Расчётный битрейт",
  "mediaFile.streamDimensions": "Размеры кадра",
  "mediaFile.streamPixelFormat": "Формат пикселей / глубина",
  "mediaFile.streamFieldOrder": "Порядок полей",
  "mediaFile.streamAspectRotation": "Соотношение сторон / поворот",
  "mediaFile.streamDeclaredFrameRate": "Заявленная частота кадров",
  "mediaFile.streamObservedFrameRate": "Наблюдаемая частота кадров",
  "mediaFile.streamVfrUnknown": "наличие переменной частоты кадров неизвестно",
  "mediaFile.streamVfrObserved": "обнаружена переменная частота кадров",
  "mediaFile.streamVfrNotObserved": "постоянная частота кадров",
  "mediaFile.streamHdr": "Признаки HDR",
  "mediaFile.streamNoHdr": "нет",
  "mediaFile.streamColor": "Основные цвета / передаточная функция / матрица",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "Яркость мастеринга",
  "mediaFile.streamDolbyVision": "Профиль / совместимость Dolby Vision",
  "mediaFile.streamChannels": "Каналы / схема расположения",
  "mediaFile.streamSampleRate": "Частота дискретизации / формат",
  "mediaFile.streamSampleDepth": "Разрядность",
  "mediaFile.streamUnknownLayout": "неизвестная схема расположения",
  "mediaFile.diagnose": "Проверить структурные заголовки",
  "mediaFile.diagnosing": "Проверка заголовков…",
  "mediaFile.diagnosticsFailed": "Не удалось проверить этот файл",
  "mediaFile.diagnosticsScope":
    "Выборочный анализ заголовков с ограниченным объёмом не проверяет каждый пакет, декодированное изображение или звуковое содержимое.",
  "mediaFile.diagnosticsRead":
    "Прочитано {{bytes}} байт за {{milliseconds}} мс",
  "mediaFile.diagnosticsSamples":
    "Проверено выборочно: транспортных пакетов — {{packets}}, заголовков кадров — {{frames}}",
  "mediaFile.diagnosticsCoverage":
    "Проверено {{percent}}% байтов исходного файла",
  "mediaFile.diagnosticsRanges": "Проверенные диапазоны байтов",
  "mediaFile.diagnosticsTruncated":
    "Некоторые диапазоны или предупреждения пропущены из-за достижения лимита отчёта.",
  "subtitle.subtitlesDisabledTitle": "Загрузка субтитров отключена",
  "subtitle.subtitlesDisabledBody":
    "Перед поиском субтитров включите их загрузку в настройках субтитров.",
  "settings.releaseNumberingLabel": "Нумерация релизов",
  "settings.releaseNumberingAuto": "Автоматически",
  "settings.releaseNumberingOfficial": "Официальный порядок",
  "settings.releaseNumberingAlternate": "Альтернативный порядок",
  "settings.releaseNumberingDvd": "Порядок DVD",
  "settings.releaseNumberingHelper":
    "Как читаются номера эпизодов в названиях релизов.",
  "settings.libraryNumberingLabel": "Нумерация в библиотеке",
  "settings.libraryNumberingOfficial": "Официальные сезоны",
  "settings.libraryNumberingCommunity": "Сезоны сообщества",
  "settings.libraryNumberingSameAsOfficial":
    "Совпадает с официальной для этого сериала",
  "settings.libraryNumberingSwitchTitle":
    "Переименование файлов под новую нумерацию в библиотеке",
  "settings.libraryNumberingSwitched": "Нумерация в библиотеке изменена",
  "settings.minAvailability.default":
    "Использовать значение библиотеки по умолчанию",
  "status.blocklistEntryCleared": "Релиз убран из списка блокировки",
  "status.episodeFilesDeleteQueued":
    "Удаление файлов эпизодов ({{count}}) поставлено в очередь",
  "status.episodeFilesDeleted": "Удалено файлов эпизодов: {{count}}",
  "status.mediaFileDeleteQueued": "Удаление медиафайла поставлено в очередь",
  "status.mediaFileDeleted": "Медиафайл удалён",
  "status.renameQueued":
    "Переименование выполняется в фоновом режиме; ход выполнения отображается в разделе «Активность».",
  "status.searchResultsExpired":
    "Срок действия результатов поиска истёк, выполните поиск заново",
  "status.bulkRenamePreviewFailed":
    "Не удалось подготовить просмотр переименований для тайтлов: {{failed}}.",
  "status.bulkRenameFailed": "Не удалось переименовать выбранные тайтлы.",
  "status.bulkRenameQueued":
    "Тайтлы ({{count}}) переименовываются в фоновом режиме; ход выполнения отображается в разделе «Активность».",
  "status.bulkRenameForbidden":
    "У вас нет права переименовывать тайтлы во всех выбранных библиотеках.",
  "status.languageSaveFailed":
    "Не удалось сохранить язык в вашем профиле; в других браузерах останется текущий язык.",
  "status.catalogViewSaveFailed":
    "Не удалось сохранить этот макет в вашем профиле; он применяется только в этом браузере.",
  "status.userDeleted": "Пользователь {{name}} удалён.",
  "profile.passkeyDeleteConfirmTitle": "Удалить ключ доступа?",
  "profile.passkeyDeleteConfirmDescription":
    "С помощью этого ключа доступа больше нельзя будет войти в вашу учётную запись.",
  "wanted.searchJobProgress":
    "Выполнено шагов поиска: {{processed}}/{{total}}. {{title}}",
  "wanted.searchNoEligibleWork":
    "Нет отслеживаемых элементов, требующих загрузки или улучшения качества.",
  "wanted.searchNoAcceptableReleases":
    "Поиск завершён; подходящих релизов не найдено.",
  "wanted.searchSnapshotMissing":
    "Ответ поиска получен не полностью. Перед повторной попыткой проверьте раздел «Активность».",
  "wanted.searchInvalidSeason":
    "Не удалось определить этот сезон. Обновите тайтл и повторите попытку.",
  "wanted.decision.titleYearMismatch": "Другой год",
  "wanted.decision.episodicReleaseForMovie": "Эпизоды, а не фильм",
  "wanted.decision.minimumSeeders": "Слишком мало сидов",
  "wanted.decision.packBelowMissingThreshold":
    "Пакет не достигает порога недостающих эпизодов",
  "wanted.decision.packForSingleEpisode": "Пакет ради одного эпизода",
  "setup.restoreRefusal.deadlineExceeded":
    "Восстановление превысило лимит в один час и было безопасно остановлено. Повторите попытку.",
  "setup.restoreRefusal.maintenanceActive":
    "Восстановление из копии или аварийное восстановление уже выполняется. Дождитесь завершения.",
  "setup.restoreRefusal.interrupted":
    "Восстановление прервано до завершения. Повторите попытку.",
  "setup.restoreRefusal.attemptNotFound":
    "Этой попытки восстановления больше не существует. Запустите восстановление заново.",
  "setup.restoreRefusal.recoveryRequired":
    "Не удалось подтвердить безопасность восстановления. Перед повторной попыткой проверьте журналы сервера.",
  "setup.restoreRefusal.operationInvalid":
    "Запросы восстановления должны отправляться отдельно. Перезагрузите страницу и повторите попытку.",
  "setup.restoreRefusal.restartFailed":
    "Восстановление подготовлено, но Scryer не удалось перезапуститься для его применения. Повторная попытка восстановления снова запустит перезапуск без повторной подготовки резервной копии; также можно перезапустить Scryer для завершения.",
  "setup.recommendedHeading": "Рекомендуется",
  "setup.recommendedHint":
    "Плагины, нужные большинству установок. Установите те, которые соответствуют вашему использованию Scryer.",
  "setup.recommendedArchiveTitle": "Распаковка архивов",
  "setup.recommendedArchiveReason":
    "Установите, если используете торренты или загружаете субтитры. И те и другие часто поставляются в архивах RAR или ZIP.",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "Субтитры",
  "setup.recommendedSubtitlesReason":
    "Установите, если Scryer управляет вашими субтитрами. Enhanced Sync синхронизирует субтитры с видео, OpenSubtitles поддерживает фильмы и сериалы, а Jimaku и AnimeTosho — аниме.",
  "setup.recommendedAdvancedIndexersTitle":
    "Расширенная поддержка индексаторов",
  "setup.recommendedAdvancedIndexersReason":
    "Установите, если используете более сложные индексаторы Prowlarr, построенные на движке Cardigann.",
  "setup.recommendedMediaServerTitle": "Медиасервер",
  "setup.recommendedMediaServerReason":
    "Обновляет медиасервер после импорта в Scryer. Выберите тот, которым пользуетесь.",
  "setup.rulePacksHeading": "Наборы правил",
  "setup.rulePacksHint":
    "Правила оценки от сообщества, помогающие Scryer выбирать лучший релиз. Их можно изменить позже в разделе «Настройки → Правила».",
  "setup.rulePackTrashTitle": "TRaSH Guides",
  "setup.rulePackTrashReason":
    "Оценивает релизы по рекомендациям TRaSH Guides для релиз-групп, звука, HDR, размера и нежелательных релизов.",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "Включите, если собираете аниме. Отдаёт предпочтение релизам, которые SeaDex считает лучшими из доступных.",
  "setup.rulePackUnavailable":
    "Сейчас недоступно. Обновите реестр, чтобы повторить попытку.",
  "setup.otherPluginsHeading": "Другие плагины",
  "setup.addMediaFolder": "Добавить папку",
  "setup.removeMediaFolder": "Убрать папку",
  "setup.mediaPathsNoneChosen":
    "Папки не выбраны, поэтому в этой библиотеке останутся прежние папки.",
  "setup.applyingImport": "Применение импорта…",
  "setup.applyingImportDetail":
    "Импортированное состояние отслеживания записывается в ваши библиотеки. Процесс продолжится, даже если вы покинете страницу.",
  "setup.importApplied": "Импорт применён",
  "setup.importAppliedDetail":
    "Состояние отслеживания каждого импортированного тайтла записано в ваши библиотеки.",
  "setup.importFinalizeFailedTitle": "Не удалось завершить импорт",
  "setup.importFileEvidence":
    "{{source}}: сведения о релизах получены напрямую для {{direct}} файлов и ещё для {{history}} — из истории загрузок.",
  "setup.importFileEvidencePartial":
    "Часть сведений о файлах или истории загрузок прочитать не удалось. Сканирование использует доступные сведения о релизах.",
  "settings.libraryScanArrEvidence":
    "Сведения о релизах получены из файлов Arr для {{direct}} файлов и из связанной истории ещё для {{history}}. Пропущено конфликтов: {{conflicts}}.",
  "setup.titlesApplied": "Тайтлов: {{applied}} / {{total}}",
  "history.initial": "Первоначальный",
  "history.upgrade": "Улучшение качества",
  "history.prospectiveEpisodes": "Предполагаемые эпизоды",
  "history.eventTypes": "Типы событий",
  "history.eventTypesSelected": "Типов событий: {{count}}",
  "history.titleMoved": "Перемещён",
  "history.seedingStarted": "Сидирование",
  "history.seedingCompleted": "Сидирование завершено",
  "history.subtitleDownloaded": "Субтитры загружены",
  "history.subtitleFailed": "Ошибка субтитров",
  "history.subtitleDeleted": "Субтитры удалены",
  "history.subtitleBlocklisted": "Субтитры заблокированы",
  "indexerErrors.title": "История ошибок индексаторов",
  "indexerErrors.scopedTitle": "{{indexer}} — история ошибок",
  "indexerErrors.history": "История ошибок",
  "indexerErrors.refresh": "Обновить",
  "indexerErrors.retry": "Повторить",
  "indexerErrors.loading": "Загрузка ошибок индексаторов…",
  "indexerErrors.loadingResponse": "Загрузка сохранённого ответа…",
  "indexerErrors.loadMore": "Загрузить ещё",
  "indexerErrors.noMore": "Больше нет сохранённых ответов",
  "indexerErrors.loadError":
    "Не удалось загрузить историю ошибок индексаторов.",
  "indexerErrors.detailLoadError": "Не удалось загрузить сохранённый ответ.",
  "indexerErrors.detailMissing": "Этот сохранённый ответ больше недоступен.",
  "indexerErrors.empty":
    "За последние 30 дней ошибки индексаторов не зафиксированы.",
  "indexerErrors.retentionNotice":
    "Ошибки индексаторов хранятся 30 дней. Для HTTP-ответов сохраняются заголовки и тело; при транспортных сбоях сохраняется только диагностика.",
  "indexerErrors.occurred": "Время возникновения",
  "indexerErrors.indexer": "Индексатор",
  "indexerErrors.operation": "Операция",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "Классификация",
  "indexerErrors.message": "Сообщение",
  "indexerErrors.contentType": "Тип содержимого",
  "indexerErrors.providerCode": "Код провайдера: {{code}}",
  "indexerErrors.expand": "Развернуть сохранённый ответ",
  "indexerErrors.collapse": "Свернуть сохранённый ответ",
  "indexerErrors.response": "Сохранённый HTTP-ответ",
  "indexerErrors.noHttpResponse":
    "HTTP-ответ не получен; для этого транспортного сбоя доступны только диагностические сведения.",
  "indexerErrors.headers": "Заголовки ответа",
  "indexerErrors.noHeaders": "Заголовки ответа не сохранены.",
  "indexerErrors.body": "Тело ответа",
  "indexerErrors.formatted": "С форматированием",
  "indexerErrors.raw": "Исходный вид",
  "indexerErrors.redacted": "[удалено перед сохранением]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "Предпросмотр ограничен первым 1 MiB из {{size}}. Скачайте полное тело ответа, чтобы изучить все сохранённые байты.",
  "indexerErrors.emptyBody": "Тело ответа пустое.",
  "indexerErrors.binaryBody":
    "Этот ответ размером {{size}} не является корректным UTF-8. Скачайте его, чтобы изучить сохранённые байты.",
  "indexerErrors.downloadFullBody": "Скачать полное тело ответа",
  "settings.autoBackupsNextRunNeedsKey": "Отключено (сначала сохраните пароль)",
  "settings.autoBackupsKeyCleared": "Ключ резервного копирования удалён.",
  "settings.autoBackupsClearKeyTitle": "Удалить ключ резервного копирования?",
  "settings.autoBackupsClearKeyConfirm":
    "Сохранённый ключ автоматического резервного копирования будет удалён. Для восстановления существующих резервных копий, созданных с его помощью, он по-прежнему потребуется.",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "Сохранённый ключ автоматического резервного копирования будет удалён, а автоматическое резервное копирование отключится до сохранения нового ключа. Для восстановления существующих резервных копий, созданных с его помощью, он по-прежнему потребуется.",
  "settings.autoBackupsKeyClearedBackupsOff":
    "Ключ резервного копирования удалён. Автоматическое резервное копирование отключено до сохранения нового ключа.",
  "settings.backupLocationResetTitle":
    "Использовать папку резервных копий по умолчанию?",
  "settings.backupLocationResetConfirm":
    "Новые резервные копии будут сохраняться в {{path}}. Существующие копии останутся на своих местах и будут скрыты, пока вы не вернётесь к прежней папке.",
  "settings.backupsDeletedCount": "Удалено резервных копий: {{count}}.",
  "settings.backupsDeleteFailedCount":
    "Не удалось удалить резервные копии: {{count}}.",
  "settings.backupsDeleteSelected": "Удалить выбранные",
  "settings.backupsDeleteSelectedConfirm":
    "Удалить с сервера выбранные наборы резервных копий ({{count}})? Скачанные копии не будут затронуты.",
  "settings.backupsSelect": "Выбрать {{name}}",
  "settings.backupsSelectAll": "Выбрать все резервные копии",
  "settings.recycleBinPath": "Папка корзины",
  "settings.recycleBinPathPlaceholder":
    ".scryer-recycle в каждой корневой папке медиатеки",
  "settings.recycleBinPathHelp":
    "Оставьте поле пустым, чтобы использовать папку .scryer-recycle внутри каждой корневой папки медиатеки. Для другой папки необходимо указать абсолютный путь вне всех корневых папок медиатеки.",
  "settings.recycleBinPathFilesystemWarning":
    "Разместите папку в той же файловой системе, что и медиафайлы. Если файловые системы различаются, при перемещении в корзину каждый файл сначала копируется, а затем исходный файл удаляется. Это медленнее и разрывает жёсткие ссылки, общие с клиентом загрузки.",
  "settings.recycleBinRetentionDays": "Хранить файлы в корзине (дней)",
  "settings.recycleBinRetentionDaysHelp":
    "По истечении этого количества дней файлы из корзины удаляются безвозвратно.",
  "settings.recycleBinRetentionDaysInvalid":
    "Введите целое количество дней от {{min}} до {{max}}.",
  "settings.recycleBinEffectivePaths": "Сейчас удаляемые файлы попадают в:",
  "settings.recycleBinNoEffectivePaths":
    "Корневые папки медиатеки ещё не настроены.",
  "settings.recycleBinValidationError":
    "Автоматическая очистка приостановлена до устранения проблемы: {{error}}",
  "settings.recycleBinScheduledDeletion": "Удаление по расписанию",
  "settings.lifecycleActionSequence": "Последовательность действий",
  "settings.lifecycleSequenceObserveOnly": "Только пробный запуск",
  "settings.lifecycleSequenceHistoryWaiting": "ожидание предыдущего шага",
  "settings.lifecycleSequenceHistorySearchRequested": "поиск запрошен",
  "settings.lifecycleSequenceHistorySearchAccepted": "принято",
  "settings.lifecycleSequenceHistoryJob": "задание {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "Отключить отслеживание",
  "settings.lifecycleSequenceStepDeleteFiles": "Удалить файлы",
  "settings.lifecycleSequenceStepChangeQualityProfile":
    "Изменить профиль качества",
  "settings.lifecycleSequenceStepSearch": "Поиск",
  "settings.lifecycleSequenceStepAddTags": "Добавить теги",
  "settings.lifecycleSequenceStepRemoveTags": "Удалить теги",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles": "Удалить тайтл и файлы",
  "settings.lifecycleRuleState": "Состояние",
  "settings.lifecycleRuleStateHelp":
    "Отключённые правила никогда не проверяются. Пробный запуск фиксирует кандидатов без выполнения действий. Включённые правила выполняют действия над кандидатами по окончании периода отсрочки для каждого из них.",
  "settings.lifecycleRuleStateUpdated": "Правило «{{name}}» обновлено.",
  "settings.lifecycleRuleStateDisabled": "Отключено",
  "settings.lifecycleRuleStateDisabledHelp": "Никогда не проверяется.",
  "settings.lifecycleRuleStateDryRun": "Пробный запуск",
  "settings.lifecycleRuleStateDryRunHelp":
    "Фиксирует кандидатов; не выполняет действий.",
  "settings.lifecycleRuleStateEnabled": "Включено",
  "settings.lifecycleRuleStateEnabledHelp":
    "Выполняет действия над кандидатами по окончании их периода отсрочки.",
  "settings.lifecycleRuleEditedSinceEnabled":
    "Правило изменено после включения. Проверьте кандидатов и включите его снова.",
  "settings.lifecycleRuleSystemOwned": "Встроенное",
  "settings.lifecycleRuleView": "Просмотр",
  "settings.lifecycleRuleViewTitle": "Просмотр встроенного правила",
  "settings.lifecycleRuleSystemOwnedNote":
    "Это правило входит в состав Scryer и не редактируется. Его состояние меняется в списке правил.",
  "settings.lifecycleSwitchEnabled": "Жизненный цикл",
  "settings.lifecycleSwitchEnabledHelp":
    "Проверять правила и показывать их кандидатов на этом экземпляре.",
  "settings.lifecycleSwitchActionsPaused": "Приостановить все действия",
  "settings.lifecycleSwitchActionsPausedHelp":
    "Во время приостановки включённые правила продолжают фиксировать кандидатов, но отслеживание не отключается, ничего не изменяется и не удаляется.",
  "settings.lifecycleSwitchesLocked":
    "Для просмотра переключателей жизненного цикла требуется разрешение на доступ к системным настройкам. Уточните у администратора, включены ли правила жизненного цикла и приостановлены ли действия.",
  "settings.lifecycleSwitchesUpdated": "Настройки жизненного цикла обновлены.",
  "settings.lifecycleUnpauseConfirmTitle":
    "Возобновить действия жизненного цикла?",
  "settings.lifecycleUnpauseConfirmBody":
    "Включённые правила будут выполнять действия над кандидатами по окончании периода отсрочки для каждого из них, в том числе правила, удаляющие файлы.",
  "settings.lifecycleUnpauseConfirmAction": "Возобновить действия",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "Правила жизненного цикла на этом экземпляре не включены, поэтому кандидаты не отображаются.",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "Все правила отключены, поэтому проверка не выполняется. Сначала переведите правило в режим пробного запуска.",
  "settings.lifecycleArmDestructiveIntro":
    "Правило «{{name}}» удаляет файлы. После включения оно будет выполнять действия над указанными ниже кандидатами по окончании периода отсрочки для каждого из них, если действия не приостановлены.",
  "settings.lifecycleArmDestructiveTitle": "Включить правило, удаляющее файлы?",
  "settings.lifecycleArmDestructiveConfirm": "Включить",
  "settings.lifecycleCandidatesTitle": "Скоро будут удалены",
  "settings.lifecycleCandidatesSubtitle":
    "Тайтлы, соответствующие правилу, начиная с ближайшего срока. Действия ни над одним из них ещё не выполнялись.",
  "settings.lifecycleFileSummary": "Файлов: {{count}} · {{size}}",
  "settings.lifecycleTestTitle": "Выберите тайтл для проверки",
  "settings.lifecyclePreviewExcluded": "Исключено из действий",
  "settings.lifecyclePreviewEstimatedDue": "При совпадении сейчас: {{time}}",
  "settings.lifecyclePreviewDue": "Окончание отсрочки: {{time}}",
  "settings.lifecyclePreviewSubject": "Проверяемый объект",
  "settings.lifecyclePreviewSample": "Выборка из медиатеки",
  "settings.lifecycleRuleTemplate": "Шаблон",
  "settings.lifecycleRuleTemplatePlaceholder": "Начать с шаблона",
  "settings.lifecycleFileDeleted": "Удалён",
  "settings.lifecycleFilePending": "Ожидает",
  "settings.lifecycleFileColPath": "Файл",
  "settings.lifecycleFileResults": "Результаты обработки файлов",
  "settings.lifecycleFileProgress":
    "Удалено: {{completed}} · осталось: {{remaining}}",
  "settings.refLifecycleSubjectId":
    "ID тайтла, коллекции или эпизода Scryer для выбранной области действия",
  "settings.refLifecycleCollectionId":
    "ID коллекции сезона, которой принадлежит сезон или эпизод, если известен",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "Позиция эпизода по дате выхода в рамках сериала",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "Позиция сезона по самому новому подходящему загруженному эпизоду",
  "settings.refLifecycleFactsListsEnabledIds":
    "Идентификаторы включённых списков, общедоступных или личных, в которых объект ещё присутствует",
  "settings.refLifecycleFactsListsPublicCount":
    "Количество общедоступных списков, в которых объект ещё присутствует",
  "settings.refLifecycleFactsListsPersonalCount":
    "Количество личных списков, в которых объект ещё присутствует",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "Когда объект впервые появился в списке, в котором он всё ещё присутствует",
  "settings.refLifecycleFactsListsLastSeenAt":
    "Когда объект последний раз отмечался в списке, в котором он всё ещё присутствует",
  "settings.refLifecycleFactsListsDaysOnList":
    "Количество полных дней с первого появления объекта в списке, в котором он всё ещё присутствует",
  "settings.refLifecycleFactsListsBestRank":
    "Наилучшая (наименьшая) позиция объекта среди списков, в которых он всё ещё присутствует",
  "settings.refLifecycleFactsListsOnLeave":
    "Что делают включённые списки, содержащие объект, при его исключении",
  "settings.refLifecycleFactsListsLeftHandled":
    "Применено ли действие при исключении для каждого случая исключения из списка",
  "settings.refLifecycleFactsListsMembershipStates":
    "Состояния объекта в списках, в которых он всё ещё присутствует",
  "settings.refLifecycleFactsRequestOrigin":
    "Источник запроса, по которому был создан тайтл",
  "settings.refLifecycleFactsRequestListName":
    "Общедоступный список, из которого был запрошен тайтл",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "Позиция 1 — самый новый подходящий загруженный эпизод, уже вышедший в эфир и не являющийся специальным. При одинаковых датах выхода порядок определяется номерами сезона и эпизода, затем стабильными ID.",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "Позиция 1 — сезон с самым новым подходящим загруженным эпизодом, уже вышедшим в эфир и не являющимся специальным. Защищённые файлы также занимают позиции.",
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "Отсортированные идентификаторы списков; никогда не название списка",
  "settings.refLifecycleFactsListsPublicCountValue":
    "Количество общедоступных списков, включённых или приостановленных",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "Количество личных списков, включённых или приостановленных",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "Метка времени RFC3339; отсутствует с причиной not_on_a_list, если объект не содержится ни в одном списке",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "Метка времени RFC3339; отсутствует с причиной not_on_a_list, если объект не содержится ни в одном списке",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "Полные дни до момента проверки; отсутствует с причиной not_on_a_list, если объект не содержится ни в одном списке",
  "settings.refLifecycleFactsListsBestRankValue":
    "Номер позиции; отсутствует с причиной no_list_rank, если ни один список, содержащий объект, не присваивает ему позицию",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "Отсортированные значения из keep, log, unmonitor и tag",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "True после обработки всех случаев исключения; отсутствует с причиной no_list_left, если объект не был исключён ни из одного списка",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "Отсортированные состояния, например in_library, added, requested или held",
  "settings.refLifecycleFactsRequestOriginValue":
    "Одно из значений manual, public_list или personal_list; отсутствует с причиной title_not_requested, если тайтл создан не по запросу",
  "settings.refLifecycleFactsRequestListNameValue":
    "Название этого общедоступного списка; отсутствует с причиной no_public_request_list для ручных запросов и запросов из личных списков, поскольку название личного списка никогда не раскрывается",
  "settings.refLifecycleFileIs3d":
    "True, если метаданные медиафайла указывают на 3D-видео. False означает, что оно не обнаружено, в том числе для ещё не проанализированных файлов.",
  "settings.requestRulesDefault":
    "Если нет включённых правил, запросы участников с разрешением на автоодобрение одобряются, а все остальные ожидают проверки.",
  "settings.requestRuleEnabledUpdated": "Правило «{{name}}» обновлено.",
  "settings.requestRuleRequesterFieldsHint":
    "Это правило использует поля автора запроса; для сохранения требуется разрешение на управление.",
  "requests.fallbackLibraryPermission":
    "Одобрено на основании разрешения автора запроса «Автоодобрение запросов».",
  "settings.refReqRequestList":
    "Список, отправивший запрос; см. input.request.list ниже. Отсутствует для ручного запроса",
  "settings.refReqSectionRequestList":
    "— Список, из которого поступил запрос, в input.request.list. Отсутствует для ручного запроса и если список не удалось прочитать",
  "settings.refReqRequestListSubscriptionId": "Идентификатор списка",
  "settings.refReqRequestListName":
    "Название списка; отсутствует для личного списка, название которого никогда не раскрывается",
  "settings.refReqRequestListScope": "public или personal",
  "settings.refReqRequestListMode":
    "Действие списка с его элементами: add, hold, request или discover",
  "settings.refReqRequestListProvider": "Провайдер списка",
  "settings.refReqRequestListOwnerIsRequester":
    "True, если владелец списка является автором запроса",
  "settings.refReqRequestListOwnerListPolicy":
    "Политика списков владельца: auto, approval или none; approval, если значение не сохранено",
  "settings.refReqRequestListRank":
    "Позиция элемента в списке; отсутствует, если список не присваивает ему позицию",
  "settings.refReqRequestListIsWatchlist":
    "True, если это собственный список «смотреть позже» владельца в привязанной учётной записи",
  "settings.refReqRequestListSourceType":
    "Тип списка у провайдера, в нижнем регистре (например watchlist, plantowatch или list)",
  "move.gatheringInfo": "Сбор всех сведений...",
  "move.methodManaged": "Scryer переместит файлы",
  "move.methodManual": "Я перемещу файлы сам",
  "move.manualLoading": "Загрузка инструкций по папкам...",
  "move.manualInstructions":
    "Переместите файлы, затем вернитесь и нажмите «Далее».",
  "move.changeDestination": "Изменить место назначения",
  "move.manualMappingChanged":
    "Расположение файлов в каталоге изменилось. Проверьте обновлённые папки, прежде чем снова нажать «Далее».",
  "move.manualStructure":
    "Используйте указанные ниже папки назначения, сохраняя имена файлов и относительную структуру папок. Кнопка «Далее» обновит каталог, исходя из того, что вы переместили файлы; Scryer не будет их проверять или изменять.",
  "move.manualSource": "Текущая папка",
  "move.manualDestination": "Переместить в папку",
  "move.retryInstructions": "Загрузить инструкции заново",
  "move.transferShowMore": "Показать ещё",
  "move.transferFilesForTitle": "Показать файлы тайтла «{{title}}»",
  "move.transferFilePath": "Файл",
  "move.transferCopyProgress": "Размещение",
  "move.transferPlacementAwaitingComparison": "Ожидание сравнения",
  "move.transferVerifyProgress": "Проверка",
  "move.transferNoFiles": "Для этого тайтла нет перемещений файлов.",
  "move.transferFileState.QUEUED": "В очереди",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "Ожидание хранилища · проверка каждые 2 мин",
  "move.transferFileState.DUPLICATE": "Дубликат (без копирования)",
  "move.transferFileState.MOVING": "Перемещение",
  "move.transferFileState.VERIFYING": "Проверка",
  "move.transferFileState.COMPARING": "Сравнение файлов",
  "move.transferFileState.RECORDING": "Запись результата",
  "move.transferFileState.DONE": "Готово",
  "move.transferFileState.FAILED": "Ошибка",
  "move.transferFileState.BLOCKED": "Заблокировано",
  "move.transferFileState.CANCELED": "Отменено",
  "move.transferFileState.NOT_PROCESSED": "Не обработано",
  "move.transferShowLess": "Показать меньше",
  "move.transferOverallProgress": "Общий прогресс",
  "move.transferEstimating": "Оценка…",
  "move.transferDisconnected": "Повторное подключение…",
  "move.transferEta": "Осталось около {{minutes}} мин",
  "move.transferColumnTitle": "Тайтл",
  "move.transferColumnStatus": "Статус",
  "move.transferColumnFiles": "Файлы: готово/всего",
  "move.transferColumnCurrentFile": "Текущий файл",
  "move.transferColumnProgress": "Прогресс",
  "move.transferRange": "{{from}}–{{to}} из {{total}}",
  "move.transferPrevious": "Назад",
  "move.transferNext": "Далее",
  "move.transferActive":
    "Перемещается: {{copying}} · проверяется: {{verifying}}",
  "move.transferActiveRecording":
    "Перемещается: {{copying}} · проверяется: {{verifying}} · записывается: {{recording}}",
  "move.transferTitleRecording": "Запись результатов",
  "move.groupShowing": "Показано {{shown}} из {{total}}",
  "move.groupShowMore": "Показать ещё {{count}}",
  "move.transferDetailPending": "Дополнительных сведений нет.",
  "move.retryAction": "Повторить",
  "move.retryRequested": "Повтор с последней проверенной контрольной точки.",
  "move.retryNotPossible": "Эту операцию нельзя повторить.",
  "move.retryFailed": "Не удалось повторить операцию.",
  "move.abandonAction": "Прекратить",
  "move.abandonRequested":
    "Операция прекращена. Её тайтлы и корневые папки освобождены; завершённые тайтлы не изменены. После восстановления хранилища кнопка «Повторить» переместит оставшиеся.",
  "move.abandonNotPossible": "Эта операция уже остановлена.",
  "move.abandonFailed": "Не удалось прекратить операцию.",
  "move.stalledNoRunner": "Нет исполнителя",
  "move.stalledGuidance":
    "Ни один исполнитель не работает над этой операцией. Если хранилище снова доступно, нажмите «Возобновить». Если оно не будет восстановлено, нажмите «Прекратить», чтобы освободить тайтлы и корневые папки; после этого будет доступен повтор.",
  "move.planAgainAction": "Спланировать заново",
  "move.planAgainTitleAction": "Спланировать этот тайтл заново",
  "move.planAgainFailed": "Не удалось открыть диалог перемещения.",
  "move.planAgainCatalogBlocked":
    "Тайтлы ({{count}}) исключены из повторного планирования, поскольку после проверки файлов обновление их записей в каталоге не завершилось; кнопка «Повторить» завершит его.",
  "move.reason.ownership_conflict":
    "Некоторые из этих тайтлов или корневых папок ещё заняты другой операцией. Дождитесь её завершения (или отмените её), затем повторите попытку.",
  "move.reason.storage_error":
    "Не удалось прочитать или записать файл. В источнике ничего не удалено. Устраните проблему с хранилищем (свободное место, права доступа, монтирование), затем повторите попытку; уже проверенные файлы не копируются повторно.",
  "move.reason.verification_mismatch":
    "Скопированный файл не совпал с исходным. Исходный файл не изменён, а копия не считается надёжной. Повторите попытку; если тот же файл снова не пройдёт проверку, проверьте диск назначения.",
  "move.reason.stale_plan":
    "После предпросмотра изменились данные, на которых основан план. Завершённые тайтлы находятся в согласованном состоянии. Спланируйте перемещение заново, чтобы продолжить с новым предпросмотром.",
  "move.reason.merge_unavailable":
    "Этот тайтл больше нельзя объединить с тайтлом в месте назначения. Исправьте тайтл назначения (или снимите с него выбор), затем спланируйте перемещение заново.",
  "move.reason.catalog_write_failed":
    "Файлы скопированы и проверены, но обновить каталог не удалось. В источнике ничего не удалено. Повторите попытку, чтобы завершить обновление каталога; не планируйте новое перемещение этого тайтла до успешного завершения.",
  "move.reason.source_cleanup_failed":
    "Перемещение завершено, но удалить старую копию не удалось. Повторите попытку, чтобы удалить её, либо убедитесь, что тайтл воспроизводится из нового места, и удалите старую папку самостоятельно.",
  "move.reason.stranded":
    "Операция была принята, но так и не запустилась. Повторите её или спланируйте перемещение заново.",
  "move.reason.canceled":
    "Операция отменена между тайтлами. Завершённые тайтлы не изменены; повторите попытку, чтобы переместить оставшиеся.",
  "move.reason.abandoned":
    "Операция прекращена. Завершённые тайтлы не изменены. Повторите попытку после восстановления хранилища.",
  "move.reason.root_unavailable":
    "Одна из необходимых этой операции корневых папок недоступна. Возобновите операцию после её повторного монтирования или прекратите операцию, чтобы освободить её тайтлы.",
  "move.transferDismiss": "Скрыть",
  "move.operationType.TITLE_FOLDER_RECOVERY":
    "Восстановление папки тайтла (оригиналы сохранены)",
  "indexerSearch.page.next": "Следующая страница",
  "indexerSearch.page.localSort":
    "Сортировка и фильтры применяются к этой странице. Каждая новая страница следует порядку сервера: сначала самые новые.",
  "indexerSearch.page.pending":
    "Некоторые индексаторы ещё выполняют поиск. Продолжайте проверять наличие новых результатов.",
  "indexerSearch.error.capacity":
    "Кэш поиска заполнен. Начните новый поиск после завершения других поисков.",
  "indexerSearch.error.cursor":
    "Индексатор повторил курсор страницы и не может продолжить этот поиск.",
  "indexerSearch.error.offset":
    "Недопустимые данные продолжения поиска. Начните поиск заново.",
  "indexerSearch.error.cancelled": "Этот поиск отменён.",
  "indexerSearch.error.expired":
    "Срок действия этой страницы истёк. Начните поиск заново.",
  "indexerSearch.error.limited":
    "Все выбранные индексаторы временно ограничили частоту запросов. Повторите попытку позже.",
  "indexerSearch.error.unavailable":
    "Ни один из выбранных индексаторов не смог ответить на этот поисковый запрос.",
  "indexerSearch.health.partial": "{{count}} · частично",
  "indexerSearch.caps.fresh": "Возможности из кэшированного снимка",
  "indexerSearch.caps.managed": "Возможности управляемого индексатора",
  "indexerSearch.caps.refreshed": "Возможности обновлены",
  "indexerSearch.caps.stale": "Используются прежние сведения о возможностях",
  "indexerSearch.caps.permissive":
    "Возможности неизвестны; выполняется попытка запрошенного поиска",
  "indexerSearch.caps.provider": "Возможности, заявленные провайдером",
  "indexerSearch.caps.unknown": "Источник сведений о возможностях недоступен",
  "indexerSearch.caps.refreshFailed":
    "Не удалось обновить сведения о возможностях",
  "indexerSearch.caps.refreshDeferred":
    "Обновление сведений о возможностях отложено",
  "indexerSearch.caps.refreshUnavailable":
    "Обновление сведений о возможностях недоступно",
  "indexerSearch.caps.retryAfter":
    "Задержка повтора, заданная провайдером: {{seconds}} с",
  "indexerSearch.facet.uploadFactor": "{{factor}}× отдача",
  "indexerSearch.row.swarm":
    "Сиды: {{seeders}} · личи: {{leechers}} · пиры: {{peers}}",
  "indexerSearch.detail.leechers": "Личи",
  "indexerSearch.detail.volumeFactors": "Коэффициент учёта загрузки / отдачи",
  "indexerSearch.detail.minimumSeedRatio":
    "Минимальный коэффициент сидирования",
  "indexerSearch.detail.minimumSeedTime": "Минимальное время сидирования",
  "grabDialog.assign.suggested": "Предлагаемые тайтлы",
  "grabDialog.routing.loading": "Определение клиентов загрузки…",
  "grabDialog.routing.single": "1 релиз",
  "grabDialog.routing.group": "Релизов: {{count}}",
  "grabDialog.category": "Категория",
  "grabDialog.category.default": "По умолчанию в клиенте",
  "grabDialog.footer.partial": "Отправлено: {{count}}",
  "grabDialog.cta.grab": "Загрузить",
  "title.catalogFilters.incompleteFiles": "Отсутствуют или частично доступны",
  "title.catalogFilters.onDiskFiles": "Полностью доступны или требуют внимания",
  "title.catalogFilters.presenceMissing": "Отсутствуют",
  "title.catalogFilters.presenceMissingHint": "На диске совсем нет файлов.",
  "title.catalogFilters.presencePartial": "Частично доступны",
  "title.catalogFilters.presencePartialHint":
    "Часть файлов есть на диске, но у некоторых отслеживаемых эпизодов, уже вышедших в эфир, файлов нет. Фильм хранится в одном файле, поэтому частичная доступность для него невозможна.",
  "title.catalogFilters.presenceComplete": "Полностью доступны",
  "title.catalogFilters.presenceCompleteHint":
    "Всё отслеживаемое есть на диске: у каждого отслеживаемого эпизода, уже вышедшего в эфир, есть файл либо присутствует файл самого фильма.",
  "title.catalogFilters.needsAttention": "Требует внимания",
  "title.catalogFilters.needsAttentionHint":
    "Есть файл, сканирование которого завершилось ошибкой или который требует проверки, поэтому перед использованием нужно разобраться с проблемой.",
  "mediaInfo.listingAgeDay": "{{count}} день",
  "lists.catalog.followed": "С подпиской",
  "lists.syncState.waiting": "Ожидание синхронизации",
  "lists.reason.mediaTypeNotIncluded":
    "Этот список не настроен на сохранение тайтлов такого типа.",
  "lists.reason.noRoute": "Для тайтлов такого типа не выбрана медиатека.",
  "lists.reason.duplicateTarget":
    "Другая запись в этом списке относится к тому же тайтлу.",
  "lists.reason.specials":
    "Специальные эпизоды из этого списка не сохраняются.",
  "lists.reason.filler": "Исключено настройкой филлеров.",
  "lists.reason.recap": "Исключено настройкой эпизодов-пересказов.",
  "lists.reason.rating": "Рейтинг ниже минимального.",
  "lists.reason.missingRating":
    "Нет рейтинга для сравнения с минимальным значением.",
  "lists.reason.genre": "Есть жанр или тема, которые этот список исключает.",
  "lists.reason.missingGenre":
    "Жанры пока неизвестны, поэтому фильтр жанров не может пропустить этот тайтл.",
  "lists.reason.adult":
    "Это тайтл для взрослых, а такие тайтлы исключены из этого списка.",
  "lists.reason.missingAdult":
    "Пока неизвестно, предназначен ли тайтл для взрослых, поэтому фильтр контента для взрослых не может его пропустить.",
  "lists.reason.releaseYear": "Год выхода за пределами диапазона.",
  "lists.reason.missingReleaseYear": "Год выхода неизвестен.",
  "lists.reason.format": "Формат не входит в число сохраняемых этим списком.",
  "lists.reason.language":
    "Язык оригинала не входит в число сохраняемых этим списком.",
  "lists.reason.missingLanguage": "Язык оригинала неизвестен.",
  "lists.reason.streamingService":
    "Доступно в одном из ваших стриминговых сервисов.",
  "lists.reason.unreleased": "Ещё не вышло.",
  "lists.reason.missingReleaseDate": "Дата выхода неизвестна.",
  "lists.reason.directorCredit": "Это не режиссёрская работа.",
  "lists.reason.sequelWithoutBase":
    "Это продолжение тайтла, которого нет в медиатеке.",
  "lists.reason.ambiguousSeriesMovie":
    "Запись может соответствовать нескольким фильмам серии, поэтому сопоставление не выполнено.",
  "lists.reason.notPermitted":
    "Владельцу списка не разрешено добавлять или запрашивать этот тайтл.",
  "lists.reason.refused": "В добавлении отказано.",
  "lists.reason.notFound": "При добавлении найти тайтл не удалось.",
  "lists.reason.actionFailed":
    "Не удалось добавить. При следующей синхронизации попытка повторится.",
  "lists.reason.requestRejected": "Запрос этого тайтла отклонён.",
  "lists.filter.ratings": "Рейтинги",
  "lists.filter.all": "Все",
  "lists.filter.any": "Хотя бы один",
  "lists.filter.match": "Соответствие минимальным рейтингам",
  "lists.filter.canonical": "Исключённые жанры/темы",
  "lists.filter.searchCanonical": "Поиск жанров и тем…",
  "lists.filter.vocabularyError":
    "Нормализованный справочник жанров и тем недоступен.",
  "lists.filter.retry": "Повторить",
  "lists.filter.unavailable": "Недоступно: {{label}}",
  "lists.filter.unresolved": "Требует исправления: {{label}}",
  "lists.filter.excludeAdult": "Исключить тайтлы для взрослых",
  "lists.filter.excludeAdultHelp":
    "Исключает тайтлы, отмеченные как предназначенные для взрослых. Тайтл с ещё неизвестными сведениями исключается до их получения.",
  "title.tagsCreateSelect": "Создать «{{label}}» и выбрать",
  "title.tagsSearch": "Найти или создать тег…",
  "lists.detail.olderRuns": "Показать более ранние синхронизации",
  "lists.refusal.alreadyFollowed": "На этот список уже есть подписка.",
  "lists.refusal.sourceRequired":
    "Выберите провайдера и список или вставьте ссылку.",
  "lists.refusal.linkNotRecognized":
    "Эта ссылка не ведёт на список, на который Scryer может подписаться.",
  "lists.refusal.providerNotInstalled": "Провайдер этого списка не установлен.",
  "lists.refusal.providerUnavailable":
    "Провайдер этого списка сейчас недоступен.",
  "lists.refusal.sourceNotOffered":
    "Этот провайдер не предоставляет такой список.",
  "lists.refusal.chartUnavailable": "Этот чарт больше недоступен.",
  "lists.refusal.memberAccountOnly":
    "Для этого списка нужна собственная учётная запись участника; подписаться на него для всех нельзя.",
  "lists.refusal.modeNotAllowed":
    "Это действие недоступно для списков такого типа.",
  "lists.refusal.kindsRequired": "Выберите хотя бы один тип тайтлов.",
  "lists.refusal.routeLibraryRequired":
    "Выберите медиатеку для каждого типа тайтлов.",
  "lists.refusal.routeLibraryNotFound":
    "Одна из выбранных медиатек больше не существует.",
  "lists.refusal.syncCapInvalid":
    "Максимальное количество тайтлов за синхронизацию должно быть не меньше 1.",
  "lists.refusal.disabled":
    "Этот список отключён. Включите его для синхронизации.",
  "lists.refusal.exclusionIdsRequired": "Для исключения нужен хотя бы один ID.",
  "lists.refusal.exclusionTitleRequired": "Для исключения нужен тайтл.",
  "lists.refusal.accountRequired": "Выберите подключённую учётную запись.",
  "lists.refusal.accountReconnectRequired":
    "Подключите эту учётную запись заново, чтобы продолжить её использование.",
  "lists.refusal.accountProviderMismatch":
    "Эта учётная запись относится к другому провайдеру.",
  "lists.refusal.accountIdentityMissing":
    "Провайдер не сообщил, кому принадлежит эта учётная запись. Подключитесь заново.",
  "lists.refusal.accountIdentityUnverified":
    "Не удалось подтвердить учётную запись. Подключите её заново.",
  "lists.refusal.accountLinkingUnsupported":
    "Этот провайдер не поддерживает подключение учётной записи.",
  "lists.refusal.accountLinkOriginInvalid":
    "Нельзя начать привязку учётной записи с этого адреса.",
  "lists.refusal.accountLinksTooMany":
    "Слишком много подключений учётных записей ожидают завершения. Завершите одно из них или дождитесь истечения его срока действия, затем подключитесь снова.",
  "lists.refusal.accountLinkResultInvalid":
    "Ответ провайдера непригоден для использования. Начните подключение заново.",
  "lists.refusal.accountLinkIssuerInvalid":
    "Ответ пришёл не от провайдера. Начните подключение заново.",
  "lists.refusal.accountKeyUnsupported":
    "Учётные записи этого провайдера подключаются не с помощью ключа.",
  "lists.refusal.accountKeyRequired":
    "Для подключения к этому провайдеру нужен ваш собственный ключ, но установленный плагин провайдера его не запрашивает. Администратору необходимо обновить плагин.",
  "lists.refusal.accountKeyInvalid":
    "Это не похоже на ключ. Вставьте его одной строкой без пробелов.",
  "lists.refusal.accountKeyRejected":
    "Провайдер не принял этот ключ. Убедитесь, что вы скопировали его целиком, и повторите попытку.",
  "lists.refusal.accountAuthUnavailable":
    "На этом сервере подключение учётных записей недоступно.",
  "lists.refusal.accountAuthAccessDenied":
    "Провайдер не предоставил доступ. Подключитесь заново и одобрите запрос.",
  "lists.refusal.accountAuthAuthorizationFailed":
    "Провайдер не принял подтверждение доступа. Начните подключение заново.",
  "lists.refusal.accountAuthBusy":
    "Сейчас Scryer обрабатывает слишком много подключений учётных записей. Повторите попытку чуть позже.",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "Службе входа Scryer не удалось подтвердить этот сервер. Повторите попытку через несколько минут. Если проблема сохраняется, администратору следует проверить правильность часов сервера и доступ к интернету.",
  "lists.refusal.accountAuthInvalidProviderApp":
    "У собственного приложения этого сервера для провайдера указан адрес обратного вызова, не совпадающий с адресом, по которому открыт Scryer. Администратору необходимо исправить его в настройках провайдера.",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "Ответ провайдера непригоден для использования. Начните подключение заново.",
  "lists.refusal.accountAuthInvalidRequest":
    "Запрос подключения непригоден для использования. Начните подключение заново.",
  "lists.refusal.accountAuthProviderNotConfigured":
    "Этот провайдер ещё не настроен для подключения учётных записей. Администратору необходимо завершить его настройку.",
  "lists.refusal.accountAuthProviderRejected":
    "Провайдер отказал в подключении. Начните подключение заново.",
  "lists.refusal.accountAuthProviderUnavailable":
    "Провайдер сейчас не отвечает. Повторите попытку позже.",
  "lists.refusal.accountAuthRateLimited":
    "Провайдер попросил Scryer снизить частоту запросов. Подождите минуту и повторите попытку.",
  "lists.refusal.accountAuthReconnectRequired":
    "Провайдер больше не принимает эти данные входа. Начните подключение заново.",
  "lists.refusal.accountAuthRelayUnavailable":
    "Служба входа Scryer сейчас не отвечает. Повторите попытку позже.",
  "lists.refusal.accountAuthTransportUnavailable":
    "Этому серверу не удалось связаться с провайдером. Проверьте его подключение к интернету и повторите попытку.",
  "lists.refusal.accountAuthUnsupported":
    "Учётные записи этого провайдера нельзя подключить таким способом.",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "Этот провайдер не поддерживает использование собственного приложения. Администратору необходимо удалить его из настроек провайдера.",
  "lists.refusal.providerAppUnsupported":
    "Этот провайдер не поддерживает использование собственного приложения.",
  "lists.refusal.providerAppRedirectInvalid":
    "URI перенаправления не является корректным URL.",
  "lists.refusal.providerAppIncomplete":
    "Для приложения провайдера нужны ID клиента, секрет, если провайдер его требует, и корректный URI обратного вызова для учётной записи.",
  "lists.exclusions.titlePlaceholder": "Найти тайтл",
  "lists.exclusions.bulkDeleteNoIds":
    "У некоторых удалённых тайтлов ({{count}}) нет внешних ID для исключения из списков.",
  "lists.exclusions.bulkDeleteFailed":
    "Не удалось исключить из списков некоторые удалённые тайтлы ({{count}}). Добавьте эти исключения на странице «Списки».",
  "lists.accounts.installProviders":
    "Установите и включите ниже провайдера личных списков, затем подключите здесь свою учётную запись.",
  "lists.plugins.heading": "Плагины провайдеров списков",
  "lists.accounts.askForProviders":
    "Попросите администратора установить и включить плагин провайдера списков, чтобы вы могли подключить свою учётную запись и подписываться на закрытые списки или списки для просмотра.",
  "profile.listAccounts": "Учётные записи личных списков",
  "profile.mediaServerAccounts": "Учётные записи медиасерверов",
  "lists.accounts.connectAnother": "Подключить другую учётную запись",
  "lists.accounts.connectAnotherHint":
    "Провайдер подключает ту учётную запись, в которую выполнен вход у него. Чтобы добавить другую, войдите в неё в окне провайдера.",
  "lists.accounts.notConnected": "Не подключена",
  "lists.accounts.needsReconnect": "Требуется повторное подключение",
  "lists.accounts.key.checking": "Проверка ключа у провайдера…",
  "lists.accounts.key.where": "Где его найти",
  "lists.accounts.key.private":
    "Ваш ключ хранится на этом сервере в зашифрованном виде, используется только для ваших личных списков и больше не отображается.",
  "lists.accounts.key.replace":
    "Сохранение нового ключа заменяет ключ, хранящийся для этой учётной записи.",
  "lists.accounts.key.approval":
    "После принятия ключа откроется окно провайдера, в котором нужно подтвердить подключение.",
  "lists.accounts.key.missing": "Сначала введите свой ключ.",
  "script.editor.jobNamePlaceholder": "Например, ночная очистка",
  "script.editor.inline": "Встроенный",
  "script.editor.interpreter": "Интерпретатор",
  "script.editor.interpreterHelp":
    "Интерпретатор для запуска скрипта. Укажите пути к интерпретаторам в разделе «Настройки > Скрипты».",
  "script.editor.format": "Форматировать отступы",
  "script.editor.formatHelp":
    "Переформатировать отступы скрипта с учётом выбранного языка (Shift+Alt+F).",
  "script.editor.assistanceHint":
    "Ctrl+Space: подсказки · Tab: отступ · Shift+Alt+F: форматирование отступов",
  "script.editor.injectedVariable": "Переменная окружения Scryer",
  "script.editor.snippet": "Фрагмент кода на выбранном языке",
  "script.editor.env.SCRYER_METADATA":
    "Метаданные JSON, описывающие этот импорт или задание по расписанию. Прочитайте их из окружения и разберите как JSON.",
  "script.editor.env.SCRYER_EVENT":
    "Событие, запустившее скрипт: post_import или scheduled_job.",
  "script.editor.env.SCRYER_FILE_PATH":
    "Полный путь к импортированному медиафайлу.",
  "script.editor.env.SCRYER_FACET":
    "Категория импортированного тайтла: movie, series или anime.",
  "script.editor.env.SCRYER_TITLE_NAME": "Название импортированного тайтла.",
  "script.editor.env.SCRYER_TITLE_ID":
    "Идентификатор импортированного тайтла в Scryer.",
  "script.editor.env.SCRYER_JOB_ID":
    "Идентификатор задания по расписанию в Scryer.",
  "script.editor.env.SCRYER_JOB_NAME": "Название задания по расписанию.",
  "script.editor.env.SCRYER_RUN_ID":
    "Идентификатор этого запуска задания по расписанию.",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "Способ запуска этого задания, например manual, startup или schedule.",
  "script.editor.inlineHelp": "Скрипт выполняется на выбранном выше языке.",
  "script.editor.filePathHelp": "Абсолютный путь к скрипту на хосте Scryer.",
  "script.editor.selectFile": "Выбрать файл скрипта",
  "script.editor.fileRequired": "Выберите файл скрипта перед сохранением.",
  "script.editor.required": "Необходимо указать название и скрипт.",
  "script.editor.schedule": "Расписание",
  "script.language.shell": "Shell",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "Поток вывода",
  "script.output.filter.combined": "Объединённый",
  "script.output.filter.stdout": "Stdout",
  "script.output.filter.stderr": "Stderr",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "Запуск",
  "script.schedule.kind.manual": "Вручную",
  "script.schedule.kind.interval": "С интервалом",
  "script.schedule.kind.daily": "Ежедневно",
  "script.schedule.kind.weekly": "Еженедельно",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Также запускать при старте Scryer",
  "script.schedule.manualHelp":
    "Задание выполняется только при нажатии «Запустить сейчас».",
  "script.schedule.every": "Каждые",
  "script.schedule.unit": "Единица",
  "script.schedule.unit.minutes": "Минуты",
  "script.schedule.unit.hours": "Часы",
  "script.schedule.unit.days": "Дни",
  "script.schedule.minimumInterval": "Минимальный интервал — одна минута.",
  "script.schedule.time": "Время",
  "script.schedule.days": "Дни",
  "script.schedule.day.monday": "Пн",
  "script.schedule.day.tuesday": "Вт",
  "script.schedule.day.wednesday": "Ср",
  "script.schedule.day.thursday": "Чт",
  "script.schedule.day.friday": "Пт",
  "script.schedule.day.saturday": "Сб",
  "script.schedule.day.sunday": "Вс",
  "script.schedule.cronExpression": "Выражение Cron",
  "script.schedule.cronHelp":
    "Пять полей: минута, час, день месяца, месяц, день недели.",
  "script.schedule.cronUnreadable": "Не удалось описать это выражение.",
  "script.schedule.invalid": "Некорректное расписание",
  "script.schedule.nextRuns": "Ближайшие запуски",
  "script.schedule.describe.everySeconds": "Каждые {{count}} секунды",
  "script.schedule.describe.everySeconds.one": "Каждую {{count}} секунду",
  "script.schedule.describe.everySeconds.few": "Каждые {{count}} секунды",
  "script.schedule.describe.everySeconds.many": "Каждые {{count}} секунд",
  "script.schedule.describe.everyMinute": "Каждую минуту",
  "script.schedule.describe.everyMinutes": "Каждые {{count}} минуты",
  "script.schedule.describe.everyMinutes.one": "Каждую {{count}} минуту",
  "script.schedule.describe.everyMinutes.few": "Каждые {{count}} минуты",
  "script.schedule.describe.everyMinutes.many": "Каждые {{count}} минут",
  "script.schedule.describe.everyHour": "Каждый час",
  "script.schedule.describe.everyHours": "Каждые {{count}} часа",
  "script.schedule.describe.everyHours.one": "Каждый {{count}} час",
  "script.schedule.describe.everyHours.few": "Каждые {{count}} часа",
  "script.schedule.describe.everyHours.many": "Каждые {{count}} часов",
  "script.schedule.describe.everyDay": "Каждый день",
  "script.schedule.describe.everyDays": "Каждые {{count}} дня",
  "script.schedule.describe.everyDays.one": "Каждый {{count}} день",
  "script.schedule.describe.everyDays.few": "Каждые {{count}} дня",
  "script.schedule.describe.everyDays.many": "Каждые {{count}} дней",
  "script.schedule.describe.daily": "Каждый день в {{time}}",
  "script.schedule.describe.weekly": "{{days}} в {{time}}",
  "settings.scriptInterpreters.title": "Интерпретаторы скриптов",
  "settings.scriptInterpreters.description":
    "Программы, которые Scryer использует для запуска скриптов на каждом языке. Оставьте поле пустым, чтобы использовать программу, найденную в PATH.",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "В образе контейнера Scryer нет интерпретаторов. Установите нужные и укажите здесь пути к ним.",
  "settings.scriptInterpreters.powershellHelp":
    "Скрипты PowerShell запускаются через pwsh — это PowerShell 7.",
  "settings.scriptInterpreters.saved": "Пути к интерпретаторам сохранены",
  "title.episodeCountOne.one": "{{count}} серия",
  "title.episodeCountOne.few": "{{count}} серии",
  "title.episodeCountOne.many": "{{count}} серий",
  "title.episodeCountOne.other": "{{count}} серии",
  "title.episodeCountOther.one": "{{count}} серия",
  "title.episodeCountOther.few": "{{count}} серии",
  "title.episodeCountOther.many": "{{count}} серий",
  "title.episodeCountOther.other": "{{count}} серии",
  "history.episodeCountMultiple.one": "{{count}} серия",
  "history.episodeCountMultiple.few": "{{count}} серии",
  "history.episodeCountMultiple.many": "{{count}} серий",
  "history.episodeCountMultiple.other": "{{count}} серии",
  "mediaInfo.listingAgeDay.one": "{{count}} день",
  "mediaInfo.listingAgeDay.few": "{{count}} дня",
  "mediaInfo.listingAgeDay.many": "{{count}} дней",
  "mediaInfo.listingAgeDay.other": "{{count}} дня",
  "mediaInfo.listingAgeDays.one": "{{count}} день",
  "mediaInfo.listingAgeDays.few": "{{count}} дня",
  "mediaInfo.listingAgeDays.many": "{{count}} дней",
  "mediaInfo.listingAgeDays.other": "{{count}} дня",
  "search.keepForDays.one": "{{count}} день",
  "search.keepForDays.few": "{{count}} дня",
  "search.keepForDays.many": "{{count}} дней",
  "search.keepForDays.other": "{{count}} дня",
  "dashboard.attentionCount.one": "{{count}} элемент требует внимания",
  "dashboard.attentionCount.few": "{{count}} элемента требуют внимания",
  "dashboard.attentionCount.many": "{{count}} элементов требуют внимания",
  "dashboard.attentionCount.other": "{{count}} элемента требуют внимания",
  "dashboard.pluginUpdateCount.one": "{{count}} обновление плагина",
  "dashboard.pluginUpdateCount.few": "{{count}} обновления плагинов",
  "dashboard.pluginUpdateCount.many": "{{count}} обновлений плагинов",
  "dashboard.pluginUpdateCount.other": "{{count}} обновления плагинов",
  "dashboard.rootCount.one": "{{count}} корневая папка",
  "dashboard.rootCount.few": "{{count}} корневые папки",
  "dashboard.rootCount.many": "{{count}} корневых папок",
  "dashboard.rootCount.other": "{{count}} корневой папки",
  "settings.recycleBinFileCountOne.one": "{{count}} файл",
  "settings.recycleBinFileCountOne.few": "{{count}} файла",
  "settings.recycleBinFileCountOne.many": "{{count}} файлов",
  "settings.recycleBinFileCountOne.other": "{{count}} файла",
  "settings.recycleBinFileCountOther.one": "{{count}} файл",
  "settings.recycleBinFileCountOther.few": "{{count}} файла",
  "settings.recycleBinFileCountOther.many": "{{count}} файлов",
  "settings.recycleBinFileCountOther.other": "{{count}} файла",
  "wanted.totalCount.one": "{{count}} элемент",
  "wanted.totalCount.few": "{{count}} элемента",
  "wanted.totalCount.many": "{{count}} элементов",
  "wanted.totalCount.other": "{{count}} элемента",
  "uiText.tables": "Таблицы",
  "uiText.table": "Таблица",
  "uiText.rows": "Строки",
  "uiText.restoreWarnings": "Предупреждения восстановления",
  "uiText.libraryTitle": "Тайтл библиотеки",
  "uiText.sizeGiBOptional": "Размер (ГиБ, необязательно)",
  "uiText.inputsChangedResultIsStale":
    "Входные данные изменились; результат устарел.",
  "uiText.incompleteScoringPreview": "Неполный предварительный просмотр оценки",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "Результат содержит ошибки оценки, поэтому по нему нельзя определить, разрешена ли загрузка.",
  "uiText.profile": "Профиль:",
  "uiText.context": "Контекст:",
  "uiText.tags": "Теги:",
  "uiText.evaluationErrors": "Ошибки оценки",
  "uiText.createAnIntegrationAPIKeyInWeaver":
    "Создайте ключ API интеграции в Weaver:",
  "uiText.openWeaverSecuritySettings": "откройте настройки безопасности Weaver",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "заполните URL Weaver выше, чтобы создать ссылку.",
  "uiText.discoveringProwlarrIndexers": "Обнаружение индексаторов Prowlarr…",
  "uiText.sponsor": "Поддержать проект",
  "uiText.social": "Сообщество",
  "uiText.kbps": "Кбит/с",
  "uiText.forced": "[Принудительно]",
  "uiText.default": "[По умолчанию]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "Сопоставьте файлы с сериями или фильмами сериала для",
  "uiText.openDownloadClientsSettings": "Открыть настройки клиентов загрузки",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "Эта загрузка содержит архивы. Распакуйте их перед сопоставлением медиафайлов.",
  "uiText.extractArchivesPreview": "Распаковать архивы и просмотреть",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "У видеофайлов в этой загрузке нет распознаваемого расширения.",
  "uiText.queueing": "Добавление в очередь…",
  "uiText.more": "ещё",
  "uiText.noSubs": "Нет субтитров",
  "uiText.mON": "МОНИТ.",
  "uiText.oAuthApplications": "Приложения OAuth",
  "uiText.jellyfinPluginOAuth": "OAuth плагина Jellyfin",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "Создайте отдельный клиент OAuth для плагина Jellyfin. Подключение медиасервера Jellyfin или привязка аккаунтов для этого не требуются.",
  "uiText.oAuthClient": "Клиент OAuth:",
  "uiText.automaticAccountLinking": "Автоматическая привязка аккаунтов:",
  "uiText.accountLinkingCannotUseThisPublicURL":
    "Этот публичный URL нельзя использовать для привязки аккаунтов:",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "Вход через плагин по-прежнему работает; до устранения проблемы он предоставляет только доступ к библиотеке.",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "Для плагина Jellyfin зарегистрировано несколько клиентов OAuth. Перед входом через плагин оставьте только один, удалив остальные.",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "Для этого клиента не зарегистрирован URL обратного вызова. Добавьте адрес обратного вызова плагина в настройках клиента.",
  "uiText.publicJellyfinBaseURL": "Публичный базовый URL Jellyfin",
  "uiText.createJellyfinPluginClient": "Создать клиент плагина Jellyfin",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Ожидается сверка клиента OAuth плагина Jellyfin",
  "uiText.retryClientList": "Повторить загрузку списка клиентов",
  "uiText.managedApplications": "Управляемые приложения",
  "uiText.managedByScryer": "Управляется Scryer",
  "uiText.customApplications": "Пользовательские приложения",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "Пользовательские приложения OAuth не зарегистрированы.",
  "uiText.displayName": "Отображаемое имя",
  "uiText.hTTPSCallbackURLs": "URL обратного вызова HTTPS",
  "uiText.oneExactHTTPSURLPerLine": "По одному точному URL HTTPS в строке.",
  "uiText.multiFactorAuthentication": "Многофакторная аутентификация",
  "uiText.local": "· локальный",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "Для настройки выбранный пользователь Emby Connect должен быть локальным администратором.",
  "uiText.embyConnectUsernameOrEmail":
    "Имя пользователя или электронная почта Emby Connect",
  "uiText.embyServer": "Сервер Emby",
  "uiText.remote": "· удалённый",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "Разрешить вход через Emby Connect",
  "uiText.testConnect": "Проверить Connect",
  "uiText.defaultPermissions": "Разрешения по умолчанию",
  "uiText.allowed": "Разрешено",
  "uiText.denied": "Запрещено",
  "uiText.aPIKeys": "Ключи API",
  "uiText.copyThisKeyNow": "Скопируйте этот ключ сейчас",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "В целях безопасности Scryer больше не покажет этот ключ.",
  "uiText.copyKey": "Скопировать ключ",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "Создание ключей API запрещено текущей политикой безопасности.",
  "uiText.loadingAPIKeys": "Загрузка ключей API…",
  "uiText.noAPIKeysYet": "Ключей API пока нет.",
  "uiText.expires": "Истекает",
  "uiText.sponsorButton": "Кнопка поддержки проекта",
  "uiText.showTheSponsorLinkInTheNavigationFooter":
    "Показывать ссылку поддержки проекта внизу панели навигации.",
  "uiText.connectedApps": "Подключённые приложения",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "Интеграции OAuth, которым разрешён доступ к Scryer от вашего имени.",
  "uiText.noConnectedApps": "Нет подключённых приложений.",
  "uiText.authorized": "Доступ разрешён:",
  "uiText.lastUsed": "Последнее использование:",
  "uiText.revoke": "Отозвать доступ",
  "uiText.linkEmbyAccount": "Привязать аккаунт Emby",
  "uiText.verifyAccountSecurity": "Подтверждение безопасности аккаунта",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "Перед управлением ключами доступа, TOTP или кодами восстановления подтвердите личность действующим фактором аутентификации.",
  "uiText.tOTPOrRecoveryCode": "TOTP или код восстановления",
  "uiText.verifyPassword": "Подтвердить паролем",
  "uiText.verifyWithPasskey": "Подтвердить ключом доступа",
  "uiText.verifyCode": "Проверить код",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "У этого аккаунта нет доступного фактора повторной аутентификации. Выйдите и войдите снова, затем повторите изменение параметров безопасности аккаунта.",
  "uiText.managedByThePackAuthor": "Управляется автором пакета.",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "Чтобы отправлять уведомления медиасерверу (например, Jellyfin), сначала создайте",
  "uiText.mediaServerConnection": "подключение медиасервера",
  "uiText.enterDetailsManually": "Ввести сведения вручную",
  "uiText.bundle": "Архив",
  "uiText.filesystem": "Файловая система",
  "uiText.serviceHealth": "Состояние сервисов",
  "uiText.datastore": "Хранилище данных",
  "uiText.migration": "Миграция",
  "uiText.indexerStatsLast24h": "Статистика индексаторов за 24 часа",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "Счётчики учитывают запросы, отправленные Scryer. Счётчики дочерних индексаторов Prowlarr не включают внутренние запросы Prowlarr.",
  "uiText.lastQuery": "Последний запрос:",
  "uiText.observedCallsToday": "Зафиксировано вызовов сегодня:",
  "uiText.since": "(с",
  "uiText.observedSince": "Наблюдение с",
  "uiText.searchRuns": "Запуски поиска:",
  "uiText.failed": "с ошибкой)",
  "uiText.providerAPIUsage": "Использование API провайдера:",
  "uiText.providerGrabUsage": "Использование загрузок провайдера:",
  "uiText.noIndexerActivityInTheLast24Hours":
    "За последние 24 часа активности индексаторов не было.",
  "uiText.eventsLoaded": "событий загружено",
  "uiText.movie": "фильм",
  "uiText.wantedItem": "Искомый элемент",
  "uiText.confirmItSYou": "Подтвердите свою личность",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "Для завершения входа используйте настроенный фактор аутентификации.",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead":
    "Использовать приложение-аутентификатор или код восстановления",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "Не удаётся использовать ключ доступа? Обратитесь к администратору для восстановления аккаунта.",
  "uiText.backToSignIn": "Вернуться ко входу",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "Защитите аккаунт ключом доступа или приложением-аутентификатором.",
  "uiText.createAPasskey": "Создать ключ доступа",
  "uiText.useAnAuthenticatorAppInstead":
    "Использовать приложение-аутентификатор",
  "uiText.keepMeSignedIn": "Не выходить из аккаунта",
  "uiText.signInWithEmby": "Войти через Emby",
  "uiText.completingAuthorization": "Завершение авторизации…",
  "uiText.scopes": "Области доступа",
  "uiText.libraryAccess": "Доступ к библиотеке",
  "uiText.jellyfinAccountLinking": "Привязка аккаунта Jellyfin",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "Привязка аккаунта не разрешена: нет подходящего подключения Jellyfin.",
  "uiText.retryValidation": "Повторить проверку",
  "uiText.deny": "Запретить",
  "uiText.isReadyToApply": "готово к применению.",
  "uiText.installedRulePacks": "Установленные пакеты правил",
  "uiText.pack": "Пакет",
  "uiText.lastUpdated": "Последнее обновление",
  "uiText.autoUpdate": "Автообновление",
  "uiText.available": "доступно",
  "uiText.updateFailed": "Обновление не удалось",
  "uiText.check": "Проверить",
  "uiText.removedUpstream": "Удалено из источника",
  "uiText.serviceIsRestarting": "Сервис перезапускается…",
  "uiText.noArt": "Нет изображения",
  "uiText.loadingView": "Загрузка раздела…",
  "uiText.loadingLibrary": "Загрузка библиотеки…",
  "uiText.checkingYourTitlesAndLibrarySetup":
    "Проверка тайтлов и настроек библиотеки.",
  "uiText.currentDownload": "Текущая загрузка:",
  "uiText.state": "Состояние:",
  "uiText.pageNotFound": "Страница не найдена",
  "uiText.thePageYouRequestedDoesNotExist":
    "Запрошенная страница не существует.",
  "uiText.goToHome": "На главную",
  "uiText.liveServiceOutput": "Вывод сервиса в реальном времени",
  "uiText.buffered": "в буфере",
  "uiText.line": "Строка",
  "uiText.shown": "показано ·",
  "uiText.matching": "соответствует фильтру",
  "uiText.noLogsAvailableYet": "Журналы пока недоступны.",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "Эта строка старого текстового журнала не содержит события JSON.",
  "uiText.aPIExplorerIsUnavailable": "Обозреватель API недоступен.",
  "uiText.home": "Главная",
  "uiText.managedTRaSHGuides": "Управляемые TRaSH Guides",
  "uiText.scoreOnlyLocalePackFor": "языковой пакет только для оценки для",
  "routeError.notFoundDetail": "Страница не существует или была перемещена.",
  "routeError.requestFailed": "Запрос не выполнен",
  "routeError.serverStatus": "Сервер вернул ошибку ({{status}}).",
  "routeError.somethingWrong": "Что-то пошло не так",
  "routeError.unexpected": "Непредвиденная ошибка",
  "routeError.unknownDetail":
    "При загрузке этой страницы произошла неизвестная ошибка.",
  "dashboard.metricMovies.one": "фильм",
  "dashboard.metricMovies.few": "фильма",
  "dashboard.metricMovies.many": "фильмов",
  "dashboard.metricMovies.other": "фильма",
  "dashboard.metricSeries.one": "сериал",
  "dashboard.metricSeries.few": "сериала",
  "dashboard.metricSeries.many": "сериалов",
  "dashboard.metricSeries.other": "сериала",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "Только предварительная оценка. Она не сохраняет это правило, не разрешает загрузку и не создаёт историю.",
  "rules.previewDraftSafety":
    "Только предварительная оценка. Она не сохраняет этот черновик, не разрешает загрузку и не создаёт историю.",
  "uiAttr.18_and_over": "Только для совершеннолетних",
  "uiAttr.My_Indexer": "Мой индексатор",
  "uiAttr.Select_provider": "Выберите провайдера",
  "uiAttr.My_Download_Client": "Мой клиент загрузки",
  "uiAttr.Social_links": "Сообщество",
  "uiAttr.Cancel_import": "Отменить импорт",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "Импорт в очереди или выполняющийся импорт будет остановлен. Исходные файлы сохранятся; удалены будут только временные результаты импорта.",
  "uiAttr.Calendar_monitoring_filter": "Фильтр отслеживания в календаре",
  "uiAttr.Calendar_media_types": "Типы контента в календаре",
  "uiAttr.Refresh_requests": "Обновить запросы",
  "uiAttr.Request_filters": "Фильтры запросов",
  "uiAttr.Level": "Уровень",
  "uiAttr.Filter_log_text": "Фильтр текста журнала…",
  "uiAttr.App": "Приложение",
  "uiAttr.Replace_in_progress_download": "Заменить выполняющуюся загрузку?",
  "uiAttr.API_explorer": "Обозреватель API",
  "uiAttr.Search_movies_shows_and_anime": "Поиск фильмов, сериалов и аниме",
  "uiAttr.Library_title": "Материал в библиотеке",
  "uiAttr.Episode": "Эпизод",
  "uiAttr.Unknown": "Неизвестно",
  "uiAttr.New_API_key": "Новый API-ключ",
  "uiAttr.e_g_Home_automation": "Например, домашняя автоматизация",
  "uiAttr.Expires": "Срок действия",
  "uiAttr.Revoke_API_key": "Отозвать API-ключ?",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL":
    "Скопировать URL обратного вызова плагина Jellyfin",
  "uiAttr.Example_integration": "Пример интеграции",
  "uiAttr.Enabled": "Включено",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "При отключении немедленно отзываются все существующие разрешения и токены этого приложения.",
  "uiAttr.Delete_OAuth_application": "Удалить приложение OAuth?",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "При удалении приложения немедленно отзываются все выданные ему разрешения и токены OAuth. Это действие нельзя отменить.",
  "uiAttr.Copy_OAuth_client_ID": "Скопировать ID клиента OAuth",
  "uiAttr.Current_password": "Текущий пароль",
  "uiAttr.TOTP_or_recovery_code": "TOTP или код восстановления",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "Разрешать API-ключи только пользователям с доступом к системным настройкам",
  "uiAttr.Require_MFA_for_Emby_login": "Требовать MFA при входе через Emby",
  "uiAttr.Show_Sponsor_button": "Показывать кнопку поддержки проекта",
  "uiAttr.Permissions": "Разрешения",
  "uiAttr.Block_releases_over_100_GiB":
    "Блокировать релизы размером более 100 ГиБ",
  "uiAttr.My_Webhook": "Мой вебхук",
  "uiAttr.Installed_rule_packs": "Установленные наборы правил",
  "uiAttr.Apply_rule_pack_update": "Применить обновление набора правил",
  "uiAttr.Uninstall_rule_pack": "Удалить набор правил",
  "uiAttr.Select_a_server": "Выберите сервер",
  "uiAttr.Preparing_authorization": "Подготовка авторизации",
  "uiAttr.Granted_scopes": "Предоставленные права доступа",
  "uiAttr.Authenticator_or_recovery_code":
    "Код приложения-аутентификатора или код восстановления",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "Введите код из приложения-аутентификатора или код восстановления.",
  "catalog.summary.movie": "{{formattedCount}} фильм",
  "catalog.summary.movies": "{{formattedCount}} фильмов",
  "catalog.summary.series": "{{formattedCount}} сериалов",
  "catalog.summary.anime": "{{formattedCount}} аниме",
  "catalog.summary.movies.one": "{{formattedCount}} фильм",
  "catalog.summary.movies.few": "{{formattedCount}} фильма",
  "catalog.summary.movies.many": "{{formattedCount}} фильмов",
  "catalog.summary.movies.other": "{{formattedCount}} фильма",
  "catalog.summary.series.one": "{{formattedCount}} сериал",
  "catalog.summary.series.few": "{{formattedCount}} сериала",
  "catalog.summary.series.many": "{{formattedCount}} сериалов",
  "catalog.summary.series.other": "{{formattedCount}} сериала",
  "requests.queueTitle": "Очередь запросов",
  "requests.myTitle": "Мои запросы",
  "requests.status.dismissed": "Отклонено",
  "label.movie": "Фильм",
  "label.all": "Все",
  "calendar.locale": "ru",
  "calendar.today": "Сегодня",
  "calendar.month": "Месяц",
  "calendar.week": "Неделя",
  "calendar.type.anime": "Аниме",
  "calendar.type.movie": "Фильм",
  "calendar.type.series": "Сериал",
  "calendar.seasonEpisode": "Сезон {{season}}, эпизод {{episode}}",
  "calendar.episode": "Эпизод {{episode}}",
  "calendar.library": "Библиотека: {{library}}",
  "calendar.typeLabel": "Тип: {{type}}",
  "calendar.notMonitored": "(Не отслеживается)",
  "calendar.dateAtTime": "{{date}} в {{time}}",
  "oauth.ui.OAuth_application_updated": "Приложение OAuth обновлено.",
  "oauth.ui.OAuth_application_created": "Приложение OAuth создано.",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "Введите корректный публичный базовый URL Jellyfin с HTTPS.",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "Несколько пользовательских клиентов OAuth используют этот URL обратного вызова Jellyfin. Прежде чем продолжить, удалите дубликаты.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "Клиент OAuth для плагина Jellyfin уже настроен.",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "Результат создания неизвестен. Перед повторным созданием необходимо заново загрузить список приложений OAuth.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "Клиент OAuth для плагина Jellyfin создан.",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "Приложение OAuth удалено; выданные ему разрешения отозваны.",
  "oauth.ui.reconciling_the_created_client": "сверка созданного клиента",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "неоднозначность: несколько пользовательских клиентов используют этот URL обратного вызова; удалите дубликаты, прежде чем продолжить",
  "oauth.ui.not_configured_for_this_callback":
    "не настроен для этого URL обратного вызова",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "неоднозначность: этому публичному URL соответствует несколько подходящих подключений Jellyfin",
  "oauth.ui.connection_status_unavailable": "состояние подключения недоступно",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "введите публичный URL с HTTPS для проверки привязки подключения",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "требуется ровно одно включённое подключение Jellyfin с привязкой учётных записей, API-ключом и в точности этим публичным URL",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "Введите публичный URL с HTTPS, чтобы определить точный URL обратного вызова.",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "Используется встроенная политика URL обратного вызова Scryer.",
  "oauth.ui.Register_an_application": "Зарегистрировать приложение",
  "oauth.ui.Save_application": "Сохранить приложение",
  "oauth.ui.Create_application": "Создать приложение",
  "oauth.ui.Delete_application": "Удалить приложение",
  "rules.template.freeleech-bonus.title": "Предпочитать freeleech-релизы",
  "rules.template.freeleech-bonus.description":
    "Добавляет 500 баллов freeleech-релизам с индексаторов Torznab.",
  "rules.template.halfleech-bonus.title": "Предпочитать half-leech-релизы",
  "rules.template.halfleech-bonus.description":
    "Добавляет 200 баллов релизам half-leech, у которых учитывается 50% скачанного объёма.",
  "rules.template.well-seeded-bonus.title":
    "Предпочитать торренты с большим числом сидов",
  "rules.template.well-seeded-bonus.description":
    "Повышает оценку релизов с 10 и более сидами и понижает её при числе сидов менее 3. Используются сведения индексатора на момент обнаружения или захвата релиза.",
  "rules.template.block-exe-torrents.title": "Не допускать торренты с .exe",
  "rules.template.block-exe-torrents.description":
    "Резко понижает оценку торрентов, в названии которых указано расширение исполняемого файла.",
  "rules.template.prefer-web-dl.title": "Предпочитать WEB-DL вместо WEBRip",
  "rules.template.prefer-web-dl.description":
    "Добавляет 100 баллов релизам с источником WEB-DL.",
  "rules.template.prefer-hevc.title": "Предпочитать HEVC",
  "rules.template.prefer-hevc.description":
    "Добавляет 100 баллов релизам HEVC и вычитает 200 баллов у релизов x264 в 4K.",
  "rules.template.size-limits.title":
    "Предпочитать компактные релизы, понижать оценку слишком больших",
  "rules.template.size-limits.description":
    "Повышает оценку релизов менее 5 ГиБ; вычитает 10 000 баллов при размере более 100 ГиБ.",
  "rules.template.prefer-atmos-audio.title": "Предпочитать звук Atmos",
  "rules.template.prefer-atmos-audio.description":
    "Даёт небольшой бонус релизам с Atmos и небольшой штраф при отсутствии Atmos.",
  "rules.template.release-group-scores.title":
    "Предпочитать определённые релиз-группы",
  "rules.template.release-group-scores.description":
    "Повышает оценку релизов указанных групп. Чтобы понижать её, задайте отрицательные баллы.",
  "rules.template.block-old-releases.title":
    "Понижать оценку релизов старше года",
  "rules.template.block-old-releases.description":
    "Резко понижает оценку релизов, которым было более 365 дней на момент обнаружения или захвата. Возраст фиксируется при захвате: хранение файла в библиотеке не делает его старым. Оценка релизов, возраст которых неизвестен, не понижается.",
  "rules.template.block-obfuscated-retagged.title":
    "Понижать оценку релизов с запутанными или изменёнными именами",
  "rules.template.block-obfuscated-retagged.description":
    "Резко понижает оценку релизов с нормализованными признаками запутывания имён или изменения тегов.",
  "rules.template.block-hardcoded-subs.title":
    "Понижать оценку релизов с вшитыми субтитрами",
  "rules.template.block-hardcoded-subs.description":
    "Резко понижает оценку релизов с вшитыми в изображение субтитрами.",
  "rules.category.All": "Все",
  "rules.category.Torrent": "Торренты",
  "rules.category.Quality": "Качество",
  "rules.category.Size": "Размер",
  "rules.category.Audio": "Звук",
  "rules.category.Groups": "Группы",
  "rules.category.Penalties": "Штрафы",
  "jobs.builtin.LibraryScanMovies.name": "Сканирование библиотеки фильмов",
  "jobs.builtin.LibraryScanMovies.description":
    "Сканирование библиотеки фильмов и импорт отсутствующих файлов фильмов.",
  "jobs.builtin.LibraryScanSeries.name": "Сканирование библиотеки сериалов",
  "jobs.builtin.LibraryScanSeries.description":
    "Сканирование библиотеки сериалов и сверка файлов эпизодов.",
  "jobs.builtin.LibraryScanAnime.name": "Сканирование библиотеки аниме",
  "jobs.builtin.LibraryScanAnime.description":
    "Сканирование библиотеки аниме и сверка файлов эпизодов.",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "Фоновое обновление библиотеки фильмов",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "Облегчённое обновление библиотеки фильмов для обнаружения новых папок и файлов.",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "Фоновое обновление библиотеки сериалов",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "Облегчённое обновление библиотеки сериалов для обнаружения новых папок и добавленных файлов.",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name":
    "Фоновое обновление библиотеки аниме",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "Облегчённое обновление библиотеки аниме для обнаружения новых папок и добавленных файлов.",
  "jobs.builtin.ProwlarrSync.name": "Синхронизация Prowlarr",
  "jobs.builtin.ProwlarrSync.description":
    "Синхронизация включённых управляемых подключений Prowlarr и сверка дочерних индексаторов.",
  "jobs.builtin.RssSync.name": "Синхронизация RSS",
  "jobs.builtin.RssSync.description":
    "Получение RSS-лент включённых индексаторов и оценка новых релизов.",
  "jobs.builtin.SubtitleSearch.name": "Поиск субтитров",
  "jobs.builtin.SubtitleSearch.description":
    "Поиск отсутствующих субтитров для отслеживаемых медиафайлов.",
  "jobs.builtin.PluginRegistryRefresh.name": "Обновление каталога плагинов",
  "jobs.builtin.PluginRegistryRefresh.description":
    "Обновление метаданных каталога установленных плагинов.",
  "jobs.builtin.Housekeeping.name": "Очистка",
  "jobs.builtin.Housekeeping.description":
    "Очистка устаревших записей и удаление артефактов с истёкшим сроком хранения.",
  "jobs.builtin.HealthChecks.name": "Проверки состояния системы",
  "jobs.builtin.HealthChecks.description":
    "Выполнение настроенных проверок состояния системы.",
  "jobs.builtin.AutoBackup.name": "Автоматическое резервное копирование",
  "jobs.builtin.AutoBackup.description":
    "Создание ежедневной резервной копии с сохранением последних успешных автоматических копий.",
  "jobs.builtin.PendingReleaseProcessing.name": "Обработка ожидающих релизов",
  "jobs.builtin.PendingReleaseProcessing.description":
    "Задание совместимости: ожидающие релизы повторно оцениваются при синхронизации RSS.",
  "jobs.builtin.StagedNzbPrune.name": "Очистка временных NZB",
  "jobs.builtin.StagedNzbPrune.description":
    "Удаление временных NZB-артефактов с истёкшим сроком хранения.",
  "jobs.builtin.FullHashBackfill.name": "Вычисление полных хешей файлов",
  "jobs.builtin.FullHashBackfill.description":
    "Постепенное вычисление отсутствующих полных хешей файлов для обнаружения дубликатов и проверки перемещений.",
  "jobs.builtin.DiscoverySync.name": "Синхронизация рекомендаций",
  "jobs.builtin.DiscoverySync.description":
    "Проверка актуальности локальных рекомендаций и обновление снимков рекомендаций SMG.",
  "jobs.builtin.ArtworkEncoding.name": "Кодирование изображений",
  "jobs.builtin.ArtworkEncoding.description":
    "Ночное кодирование ожидающих изображений. Ручной запуск не ограничен ночным окном.",
  "jobs.builtin.TitleImageCacheRefresh.name":
    "Обновление кэша изображений материалов",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "Обновление удалённых URL изображений из SMG и повторная обработка локальных изображений материалов.",
  "jobs.builtin.TitleDeletion.name": "Удаление материалов",
  "jobs.builtin.TitleDeletion.description":
    "Удаление выбранных материалов из каталога.",
  "jobs.builtin.LibraryDeletion.name": "Удаление библиотеки",
  "jobs.builtin.LibraryDeletion.description":
    "Удаление библиотеки и её материалов из каталога; файлы на диске остаются.",
  "jobs.builtin.TitleRename.name": "Переименование материалов",
  "jobs.builtin.TitleRename.description":
    "Переименование файлов выбранных материалов.",
  "jobs.builtin.MediaFileRescore.name": "Пересчёт оценок файлов",
  "jobs.builtin.MediaFileRescore.description":
    "Оценка выбранных файлов по действующим правилам.",
  "jobs.builtin.MediaFileDeletion.name": "Удаление медиафайла",
  "jobs.builtin.MediaFileDeletion.description":
    "Удаление медиафайла с диска и из каталога.",
  "jobs.builtin.RecycleBinRestore.name": "Восстановление из корзины",
  "jobs.builtin.RecycleBinRestore.description":
    "Восстановление файла из корзины в библиотеку.",
  "jobs.builtin.RecycleBinPurge.name": "Очистка корзины",
  "jobs.builtin.RecycleBinPurge.description":
    "Безвозвратное удаление выбранных файлов из корзины.",
  "jobs.builtin.AcquisitionSearch.name": "Поиск для загрузки",
  "jobs.builtin.AcquisitionSearch.description":
    "Интерактивный поиск загрузок для выбранных отсутствующих материалов или улучшений качества.",
  "jobs.builtin.ReleaseGrab.name": "Загрузка релиза",
  "jobs.builtin.ReleaseGrab.description":
    "Передача одного выбранного оператором релиза клиенту загрузки в фоновом режиме.",
  "jobs.builtin.ApplicationUpgrade.name": "Обновление приложения",
  "jobs.builtin.ApplicationUpgrade.description":
    "Загрузка, проверка и применение подписанного обновления приложения.",
  "jobs.builtin.LifecycleRuleEvaluation.name": "Оценка правил жизненного цикла",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "Запуск и истечение аренд запросов по расписанию. Каждое правило жизненного цикла оценивается по собственному расписанию; запуск вручную оценивает все включённые правила и никогда не выполняет действия.",
  "jobs.builtin.MediaServerSignalSync.name":
    "Синхронизация просмотров медиасерверов",
  "jobs.builtin.MediaServerSignalSync.description":
    "Чтение статуса просмотра для подтверждённых связанных учётных записей включённых медиасерверов и сохранение нормализованных сигналов просмотра.",
  "jobs.builtin.ListSync.name": "Синхронизация списков",
  "jobs.builtin.ListSync.description":
    "Чтение подписок на списки по расписанию, затем добавление материалов, создание запросов или запись материалов согласно настройкам каждого списка.",
  "jobs.builtin.LocationOperation.name": "Перемещение контента",
  "jobs.builtin.LocationOperation.description":
    "Перемещение контента и записей каталога между корневыми папками или библиотеками.",
  "jobs.builtin.ExternalRuleImport.name": "Импорт внешних правил",
  "jobs.builtin.ExternalRuleImport.description":
    "Импорт пользовательских форматов Sonarr или Radarr либо групп правил Maintainerr в виде отключённых правил.",
  "jobs.builtin.DownloadImport.name": "Импорт загрузки",
  "jobs.builtin.DownloadImport.description":
    "Импорт завершённой загрузки в её библиотеку.",
  "jobs.builtin.ManualImport.name": "Ручной импорт",
  "jobs.builtin.ManualImport.description":
    "Импорт файлов, выбранных в ручном импорте.",
  "jobs.builtin.WantedWalk.name": "Обход разыскиваемого",
  "jobs.builtin.WantedWalk.description":
    "Искать в индексаторах разыскиваемые элементы, до которых дошла очередь.",
  "jobs.builtin.PosterOverlayReconcile.name": "Обновление наложений на постеры",
  "jobs.builtin.PosterOverlayReconcile.description":
    "Привести каждое наложение на постер в соответствие с его тайтлом и библиотекой.",
  "jobs.builtin.MediaServerPlaybackReconcile.name":
    "Сверка воспроизведения с медиасерверами",
  "jobs.builtin.MediaServerPlaybackReconcile.description":
    "Сопоставить тайтлы и эпизоды библиотеки с их элементами на каждом медиасервере.",
  "jobs.builtin.TitleHydration.name": "Обновление метаданных тайтлов",
  "jobs.builtin.TitleHydration.description":
    "Получает метаданные для тайтлов, которым пора их обновить.",
  "jobs.builtin.BackupRestore.name": "Восстановление из резервной копии",
  "jobs.builtin.BackupRestore.description":
    "Проверяет загруженную резервную копию или готовит её, чтобы при следующем перезапуске она заменила данные этого экземпляра.",
  "jobs.builtin.InteractiveReleaseSearch.name": "Интерактивный поиск",
  "jobs.builtin.InteractiveReleaseSearch.description":
    "Ищет на индексаторах релизы одного тайтла или введённого запроса.",
  "jobs.builtin.ExternalImportWarmup.name": "Чтение источника импорта",
  "jobs.builtin.ExternalImportWarmup.description":
    "Перед импортом считывает тайтлы и настройки из Sonarr, Radarr или Prowlarr.",
  "jobs.builtin.Transcode.name": "Перекодирование",
  "jobs.builtin.Transcode.description":
    "Перекодирует один медиафайл по профилю перекодирования.",
  "jobs.builtin.CustomJob.name": "Пользовательское задание",
  "jobs.builtin.CustomJob.description":
    "Запуск пользовательского скрипта по его собственному расписанию.",
  "jobs.builtinText.Manual_only": "Только вручную",
  "jobs.builtinText.Every_2_hours": "Каждые 2 часа",
  "jobs.builtinText.Every_6_hours": "Каждые 6 часов",
  "jobs.builtinText.Every_8_hours": "Каждые 8 часов",
  "jobs.builtinText.Every_12_hours": "Каждые 12 часов",
  "jobs.builtinText.Every_24_hours": "Каждые 24 часа",
  "jobs.builtinText.Every_15_minutes": "Каждые 15 минут",
  "jobs.builtinText.Every_hour": "Каждый час",
  "jobs.builtinText.Daily_at_configured_local_time":
    "Ежедневно в настроенное местное время",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "Динамическая проверка рекомендаций с обязательным ежедневным запуском",
  "jobs.builtinText.Every_30_minutes_02_00_06_00_host_local_time":
    "Каждые 30 минут, с 02:00 до 06:00 по местному времени сервера",
  "jobs.builtinText.Re_evaluated_during_RSS_sync":
    "Повторная оценка при синхронизации RSS",
  "jobs.builtinText.Scheduler_paced_per_indexer_15_minute_target":
    "По расписанию каждого индексатора, целевой интервал — 15 минут",
  "jobs.builtinText.Based_on_subtitle_settings_interval":
    "С интервалом из настроек субтитров",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "Кодирование ожидающих изображений. Ручной запуск не ограничен ночным окном. Ожидание изображений для обработки.",
  "providerConfig.Known_provider": "Известный провайдер",
  "providerConfig.Base_URL": "Базовый URL",
  "providerConfig.API_Key": "API-ключ",
  "providerConfig.API_key": "API-ключ",
  "providerConfig.API_Path": "Путь API",
  "providerConfig.API_path": "Путь API",
  "providerConfig.Host": "Хост",
  "providerConfig.Hostname": "Имя хоста",
  "providerConfig.Port": "Порт",
  "providerConfig.Username": "Имя пользователя",
  "providerConfig.Password": "Пароль",
  "providerConfig.Category": "Категория",
  "providerConfig.Categories": "Категории",
  "providerConfig.Tags": "Теги",
  "providerConfig.Priority": "Приоритет",
  "providerConfig.Default": "По умолчанию",
  "providerConfig.Custom": "Другой",
  "providerConfig.None": "Нет",
  "providerConfig.Timeout": "Тайм-аут",
  "providerConfig.Request_timeout": "Тайм-аут запроса",
  "providerConfig.Use_SSL": "Использовать SSL",
  "providerConfig.Verify_SSL": "Проверять SSL",
  "providerConfig.Verify_SSL_certificate": "Проверять SSL-сертификат",
  "providerConfig.URL_Base": "Базовый путь URL",
  "providerConfig.URL_base": "Базовый путь URL",
  "providerConfig.URL_Path": "Путь URL",
  "providerConfig.Download_directory": "Каталог загрузок",
  "providerConfig.Completed_directory": "Каталог завершённых загрузок",
  "providerConfig.Polling_interval": "Интервал опроса",
  "providerConfig.Rate_limit": "Ограничение частоты запросов",
  "providerConfig.Search_limit": "Ограничение поиска",
  "providerConfig.Page_size": "Размер страницы",
  "providerConfig.Proxy": "Прокси",
  "providerConfig.Enable_RSS": "Включить RSS",
  "providerConfig.Enable_search": "Включить поиск",
  "providerConfig.Seed_ratio": "Коэффициент раздачи",
  "providerConfig.Seed_time": "Время раздачи",
  "providerConfig.Minimum_seeders": "Минимальное число сидов",
  "providerConfig.about": "О поле «{{label}}»",
  "providerConfig.browse": "Обзор: {{label}}",
  "providerConfig.select": "Выберите: {{label}}",
  "jobs.artworkWindow":
    "Ежедневно с {{start}} до {{end}} по местному времени сервера; сейчас на сервере {{clock}}",
  "uiAttr.Replace_download": "Заменить загрузку",
  "uiAttr.Keep_current": "Оставить текущую",
  "uiAttr.Revoke_key": "Отозвать ключ",
  "uiAttr.Cancel": "Отмена",
  "uiAttr.All": "Все",
  "uiAttr.Global": "Глобально",
  "uiAttr.Apply_update": "Применить обновление",
  "uiAttr.Uninstall": "Удалить",
  "uiAttr.Back": "Назад",
  "permissions.MANAGE_USERS": "Управление пользователями",
  "permissions.MANAGE_PERMISSIONS": "Управление разрешениями",
  "permissions.MANAGE_SYSTEM_SETTINGS": "Управление системными настройками",
  "permissions.MANAGE_CATALOG_SETTINGS": "Управление настройками каталогов",
  "permissions.MANAGE_LISTS": "Управление списками",
  "permissions.VIEW": "Просмотр",
  "permissions.MANAGE_TITLES": "Управление материалами",
  "permissions.RESOLVE_IMPORTS": "Разрешение проблем импорта",
  "permissions.MANAGE_LIBRARY": "Управление библиотекой",
  "permissions.REQUEST": "Запрос материалов",
  "permissions.AUTO_APPROVE_REQUESTS": "Автоматическое одобрение запросов",
  "permissions.MANAGE_SUBTITLES": "Управление субтитрами",
  "permissions.selectAll": "Выбрать всё",
  "permissions.unselectAll": "Снять всё",
  "permissions.facet.MOVIE": "Фильмы",
  "permissions.facet.SERIES": "Сериалы",
  "permissions.facet.ANIME": "Аниме",
  "apiKeys.ui.Revoked": "Отозван",
  "apiKeys.ui.Expired": "Срок действия истёк",
  "apiKeys.ui.Policy_disabled": "Запрещён политикой",
  "apiKeys.ui.Active": "Активен",
  "apiKeys.ui.Enter_a_name_for_this_API_key":
    "Введите имя для этого API-ключа.",
  "apiKeys.ui.API_key_copied": "API-ключ скопирован",
  "apiKeys.ui.Copy_API_key": "Скопировать API-ключ",
  "apiKeys.ui.30_days": "30 дней",
  "apiKeys.ui.90_days": "90 дней",
  "apiKeys.ui.1_year": "1 год",
  "apiKeys.ui.Never": "Никогда",
  "apiKeys.ui.Creating": "Создание…",
  "apiKeys.ui.Create_API_key": "Создать API-ключ",
  "apiKeys.ui.Revoking": "Отзыв…",
  "apiKeys.ui.Revoke": "Отозвать",
  "jobs.artworkWait.nightly":
    "Кодирование ожидающих изображений. Ручной запуск не ограничен ночным окном. Ожидание ночного окна.",
  "jobs.artworkWait.scan":
    "Кодирование ожидающих изображений. Ручной запуск не ограничен ночным окном. Ожидание завершения сканирования библиотек.",
  "auth.mfaVerify": "Подтвердить",
  "auth.mfaVerifying": "Проверка",
  "oauth.authorizeClient": "Разрешить доступ для «{{name}}»",
  "oauth.authorizeIntegration": "Разрешить доступ интеграции",
  "oauth.ui.ready": "готово",
  "oauth.ui.exactCallback": "Точный URL обратного вызова: {{url}}",
  "oauth.ui.editApplication": "Изменить «{{name}}»",
  "apiKeys.ui.Action": "Действие",
  "apiKeys.ui.Managed": "Управляемый",
  "apiKeys.ui.Actor": "Пользователь",
  "apiKeys.ui.Created": "Создан",
  "apiKeys.ui.Last_used": "Последнее использование",
  "apiKeys.ui.revokeDescription":
    "«{{label}}» немедленно перестанет работать. Это действие нельзя отменить.",
  "routeError.serverStatusText":
    "Сервер вернул ошибку ({{status}} {{statusText}}).",
  "routeError.technicalDetails": "Технические сведения",
  "routeError.retry": "Повторить",
  "mediaFile.bitDepthValue": "{{depth}} бит",
  "pendingImports.conflict.returnToConflicts": "Вернуться к конфликтам папок",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "После переименования этой папки дополнительный файл фильма окажется вне папки тайтла. Оставьте прежнее имя папки или перед переименованием переместите тайтл вместе с его дополнительными файлами.",
  "pendingImports.conflict.taskMissing":
    "Эта задача разрешения больше недоступна. Проверьте её операции с расположением в разделе «Активность» или закройте эту панель хода выполнения.",
  "pendingImports.conflict.hideProgress": "Скрыть ход выполнения",
  "pendingImports.conflict.showFiles": "Показать файлы",
  "pendingImports.conflict.sampledFiles":
    "Показана только выборка путей; счётчики учитывают все файлы.",
  "pendingImports.conflict.ownershipHelp":
    "Этому тайтлу уже принадлежит {{folder}}. Просмотрите варианты «Принять все» или «Оставить одну», чтобы упорядочить его папки, или нажмите «Исправить соответствие», если эта папка относится к другому тайтлу.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "Выберите ожидающие конфликты папок для разрешения.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "Выбранный конфликт больше не существует. Обновите страницу.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED":
    "Этот конфликт нельзя разрешить таким способом.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "Файл или папка конфликта больше не существует. Восстановите доступ или повторите сканирование библиотеки.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "Путь папки конфликта указывает на файл, а не на каталог.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "У Scryer нет разрешения на чтение файла или папки конфликта.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "Не удалось прочитать файл или папку конфликта. Проверьте доступ к хранилищу и обновите предпросмотр.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "Не удалось подготовить предпросмотр конфликта. Обновите предпросмотр; если ошибка повторится, проверьте журнал сервера.",
  "pendingImports.conflict.actionableCount":
    "Не могут быть разрешены и будут пропущены: {{failed}}.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "Папка находится вне разрешённых корневых папок или к ней нельзя безопасно обратиться.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "Принадлежность папок изменилась. Обновите предпросмотр.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "Медиафайлы, нужные для разрешения этого конфликта, отсутствуют.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "Файлы или принадлежность папок изменились. Обновите предпросмотр перед применением.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "Подтвердите перечисленные безвозвратные удаления, чтобы продолжить.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "Файл изменился после предпросмотра. Обновите предпросмотр.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "Корзина недоступна. Восстановите доступ и повторите попытку.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "В папке конфликта лежит фильм, относящийся к другому названию. Переместите каждый фильм в отдельную папку и обновите предпросмотр.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "Это название разделено на части, поэтому сохранение одного файла удалит остальные. Используйте «Принять все».",
  "pendingImports.conflict.select": "Выбрать конфликт",
  "pendingImports.conflict.adoptAll": "Принять все",
  "pendingImports.conflict.keepOne": "Оставить одну",
  "pendingImports.conflict.title": "Разрешение конфликтов папок",
  "pendingImports.conflict.policy": "Политика для медиафайлов",
  "pendingImports.conflict.leftovers": "Остальные файлы",
  "pendingImports.conflict.preserveAll": "Сохранить все файлы",
  "pendingImports.conflict.mediaOnly": "Сохранить только медиафайлы",
  "pendingImports.conflict.preview": "Обновить предпросмотр",
  "pendingImports.conflict.sampled":
    "Это выборка. Счётчики учитывают весь выбор.",
  "pendingImports.conflict.titleColumn": "Тайтл",
  "pendingImports.conflict.primary": "Основной файл",
  "pendingImports.conflict.moveBytes": "К перемещению",
  "pendingImports.conflict.recycleBytes": "В корзину",
  "pendingImports.conflict.leftoverFiles": "Остальные файлы",
  "pendingImports.conflict.renamedFiles": "Переименовано: {{count}}",
  "pendingImports.conflict.filesBytes": "Файлов: {{count}} · {{bytes}}",
  "pendingImports.conflict.apply": "Применить разрешение",
  "pendingImports.conflict.permanentTitle": "Удалить файлы безвозвратно?",
  "pendingImports.conflict.permanentDescription":
    "Корзина не настроена. Показанные в предпросмотре файлы ({{count}}, {{bytes}}) будут удалены безвозвратно. Это действие нельзя отменить.",
  "pendingImports.conflict.permanentConfirm": "Удалить безвозвратно",
  "pendingImports.conflict.previewFailed":
    "Не удалось построить предпросмотр этих конфликтов. Повторите попытку.",
  "pendingImports.conflict.applyFailed":
    "Не удалось запустить разрешение конфликтов. Обновите предпросмотр и повторите попытку.",
  "pendingImports.conflict.progress":
    "Разрешено конфликтов: {{settled}} из {{total}}; с ошибкой: {{failed}}.",
  "pendingImports.conflict.completed":
    "Разрешение завершено: {{settled}} из {{total}}; с ошибкой: {{failed}}.",
  "pendingImports.conflict.progressUnavailable":
    "Ход выполнения временно недоступен. Фоновая задача может продолжаться; проверьте раздел «Активность».",
  "pendingImports.conflict.operation": "Открыть операцию {{id}}",
  "pendingImports.conflict.selectPage": "Выбрать конфликты на этой странице",
  "pendingImports.conflict.selected": "Выбрано: {{count}}",
  "pendingImports.conflict.selectedConflicts": "Конфликтов папок: {{count}}",
  "pendingImports.conflict.resolveSelected": "Разрешить выбранные",
  "move.operationType.FOLDER_CONSOLIDATION": "Объединение папок",
  "move.operationType.FOLDER_KEEP_ONE": "Сохранение одной папки",
  "settings.copyVerificationTitle": "Проверка копирования",
  "settings.copyVerificationScope":
    "Применяется к импорту из клиентов загрузки и к перемещению библиотек и корневых папок. По умолчанию используется быстрая проверка. Выберите полную, если переносите данные с диска, который собираетесь очистить.",
  "initialAuth.networkHeading": "Кто может подключаться к Scryer?",
  "initialAuth.networkLocal": "Только этот компьютер",
  "initialAuth.networkLocalBody": "Доступен по адресу localhost.",
  "initialAuth.networkOther": "Другие компьютеры могут подключаться к Scryer",
  "initialAuth.networkOtherBody":
    "Другие устройства в вашей сети смогут подключаться к Scryer. Изменение вступит в силу после перезапуска.",
  "initialAuth.networkContainer":
    "Сетевой доступ определяется портами, которые публикует ваш контейнер.",
  "initialAuth.networkEnvironment":
    "В этой установке адрес Scryer задан переменной SCRYER_BIND.",
  "initialAuth.noAuthNetworkWarning":
    "Без аутентификации любой в вашей сети, кто может подключиться к Scryer, получает полные права администратора, а доступ без аутентификации с других компьютеров считается устаревшим. Если Scryer будут пользоваться с других компьютеров, выберите вместо этого «Требовать пароль администратора».",
  "initialAuth.restartTitle": "Перезапуск Scryer",
  "initialAuth.restartBody":
    "Настройки сохранены. Другие компьютеры смогут подключиться к Scryer после его перезапуска.",
  "initialAuth.restartNow": "Перезапустить сейчас",
  "initialAuth.restartLater": "Перезапустить позже",
  "initialAuth.restarting": "Перезапуск Scryer…",
  "initialAuth.restartUnreachable":
    "Scryer не отвечает уже 45 секунд. Проверьте вывод сервера, затем перезагрузите эту страницу.",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "Введите IP-адрес без порта, например 127.0.0.1 или 192.168.1.20.",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "В этой установке адрес Scryer задан переменной SCRYER_BIND, поэтому здесь его изменить нельзя.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "Выберите адрес или значение по умолчанию, но не то и другое одновременно.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer уже использует эту сетевую настройку, перезапуск не нужен.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "Scryer не может перезапустить себя в этой среде. Перезапустите его тем же способом, каким запускали.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "В NZBGet параметр KeepHistory равен 0, поэтому завершённые загрузки удаляются раньше, чем Scryer успевает их импортировать. Установите KeepHistory в NZBGet не меньше 1.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "Эта версия NZBGet слишком старая. Scryer требуется NZBGet 12.0 или новее.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "Проверка подключения к клиенту загрузки не пройдена.",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK":
    "Выберите раздел обзора, который нужно открыть.",
  "settings.publicUrlBindPending": "Адрес прослушивания после перезапуска",
  "settings.networkGroupTitle": "Сеть",
  "settings.networkTitle": "Кто может подключаться к Scryer",
  "settings.networkHelp":
    "Выберите, кто может открывать Scryer: только этот компьютер или и другие компьютеры в вашей сети. Изменения вступят в силу после перезапуска Scryer.",
  "settings.networkAdvanced": "Дополнительно",
  "settings.networkCustom": "Определённый адрес этого компьютера",
  "settings.networkCustomLabel": "IP-адрес",
  "settings.networkCustomHelp":
    "Введите IP-адрес, принадлежащий этому компьютеру, например его адрес в вашей сети. Scryer сохранит текущий порт.",
  "settings.networkPinnedEnvironment":
    "В этой установке адрес Scryer задан переменной SCRYER_BIND, поэтому здесь его изменить нельзя.",
  "settings.networkPinnedContainer":
    "Сетевой доступ определяется портами, которые публикует ваш контейнер, поэтому здесь его изменить нельзя.",
  "settings.networkClear": "Использовать значение по умолчанию",
  "settings.networkSaved": "Настройки сетевого доступа сохранены.",
  "settings.networkLoadError":
    "Не удалось загрузить настройки сетевого доступа.",
  "settings.networkSaveError":
    "Не удалось сохранить настройки сетевого доступа.",
  "settings.networkPendingSource": "После перезапуска",
  "settings.networkRestartPending":
    "После перезапуска Scryer будет прослушивать адрес {{address}}.",
  "settings.networkRestartNow": "Перезапустить сейчас",
  "settings.networkRestarting": "Перезапуск Scryer…",
  "settings.networkRestartUnreachable":
    "Scryer не отвечает уже 45 секунд. Если вы изменили, кто может к нему подключаться, откройте его по новому адресу ({{address}}) или проверьте вывод сервера.",
  "settings.networkRestartFailed": "Не удалось перезапустить Scryer.",
  "settings.networkFallbackTitle":
    "Scryer прослушивает адрес {{address}} вместо настроенного.",
  "settings.networkFallback.unbindable":
    "Scryer не смог использовать адрес {{address}}, поэтому остался доступен только с этого компьютера. Убедитесь, что адрес принадлежит этому компьютеру, и выберите его снова.",
  "settings.networkFallback.storedInvalid":
    "Сохранённый сетевой адрес недействителен, поэтому Scryer использовал адрес по умолчанию. Выберите адрес снова, чтобы заменить его.",
  "settings.networkFallback.storedUnreadable":
    "Не удалось прочитать сохранённый сетевой адрес, поэтому Scryer использовал адрес по умолчанию. Выберите адрес снова, чтобы заменить его.",
  "dashboard.recycleBin": "Ожидают удаления",
  "dashboard.panel.recycleBinDescription":
    "Файлы в корзине, которые будут безвозвратно удалены в ближайшие 72 часа, включая просроченные.",
  "dashboard.recycleBinEmpty": "В ближайшие 72 часа удалять из корзины нечего.",
  "dashboard.recycleBinWindow": "Ближайшие 72 часа",
  "dashboard.recycleBinDueNow": "Уже пора",
  "dashboard.recycleBinDueIn": "Через {{hours}} ч",
  "dashboard.lifecycleUpcoming": "Предстоящие действия жизненного цикла",
  "dashboard.panel.lifecycleUpcomingDescription":
    "Действия, которые включённые правила жизненного цикла скоро выполнят, начиная с ближайших. Добавьте блок несколько раз, чтобы следить за разными действиями.",
  "dashboard.lifecycleUpcomingEmpty":
    "Ни у одного включённого правила жизненного цикла нет предстоящих действий.",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "Ни у одного включённого правила жизненного цикла нет предстоящих действий из выбранных.",
  "dashboard.lifecycleUpcomingOff":
    "Правила жизненного цикла выключены для этого экземпляра, поэтому предстоящих действий нет.",
  "dashboard.lifecycleUpcomingPaused": "Действия приостановлены",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "Выберите, за какими действиями следит этот блок и как он называется.",
  "dashboard.lifecycleUpcomingName": "Название блока",
  "dashboard.lifecycleUpcomingAllActions": "Все действия",
  "settings.seedingProfileNameRequired": "Введите название профиля.",
  "settings.seedingProfileRatioInvalid":
    "Введите число не меньше нуля или оставьте поле пустым.",
  "settings.seedingProfileDurationInvalid":
    "Введите длительность, например 90m, 36h, 1d 12h или 2w, или оставьте поле пустым.",
  "settings.seedingProfileMinimumSeedersInvalid":
    "Введите целое число не меньше 0 или оставьте поле пустым.",
  "settings.watchHistory": "История просмотров",
  "settings.watchHistoryNotRead": "Ещё не прочитана",
  "settings.watchHistoryLastFullRead": "Последнее полное чтение: {{time}}",
  "settings.watchHistoryIncomplete": "Последнее чтение неполное",
  "settings.watchHistoryIncompleteHelp":
    "Правила жизненного цикла считают историю просмотров неизвестной, пока все включённые медиасерверы не будут прочитаны полностью. Причина: {{reason}}",
  "settings.watchHistorySignalCount":
    "Просмотренных элементов: {{count}}, связанных аккаунтов: {{accounts}}",
  "settings.watchHistoryDisabled": "Не читается, пока подключение отключено",
  "settings.watchHistoryStale": "Устарела",
  "settings.watchHistoryStaleHelp":
    "Правила жизненного цикла считают историю просмотров неизвестной, пока все включённые медиасерверы не будут недавно прочитаны полностью.",
  "settings.watchSyncReason.credentialMissing":
    "Для этого подключения не сохранён API-ключ.",
  "settings.watchSyncReason.providerUnsupported":
    "Этот тип медиасервера не поддерживает чтение истории просмотров.",
  "settings.watchSyncReason.baseUrlInvalid":
    "Базовый URL подключения не является пригодным адресом.",
  "settings.watchSyncReason.plexServerNotSelected":
    "Для этого подключения не выбран сервер Plex.",
  "settings.watchSyncReason.plexServerUnreachable":
    "Выбранного сервера Plex нет в аккаунте, или для него не указан адрес подключения.",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "У связанного аккаунта Plex идентификатор, который сервер не может найти.",
  "settings.watchSyncReason.participantIdMissing":
    "У связанного аккаунта нет идентификатора пользователя медиасервера.",
  "settings.watchSyncReason.accessDenied": "Медиасервер отказал в доступе.",
  "settings.watchSyncReason.requestRejected": "Медиасервер отклонил запрос.",
  "settings.watchSyncReason.requestFailed":
    "Не удалось связаться с медиасервером.",
  "settings.watchSyncReason.responseUnreadable":
    "Медиасервер прислал ответ, который Scryer не смог прочитать.",
  "settings.watchSyncReason.itemsUnreadable":
    "Некоторые просмотренные элементы не удалось прочитать.",
  "settings.watchSyncReason.pagingNotHonoured":
    "Медиасервер не вернул историю просмотров постранично, как было запрошено.",
  "settings.watchSyncReason.filterNotHonoured":
    "Медиасервер вернул непросмотренные элементы в ответ на запрос просмотренных.",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "Некоторые просмотренные фильмы не удалось сопоставить с тайтлами библиотеки.",
  "settings.watchSyncReason.unplacedFavorites":
    "Часть избранного не удалось сопоставить с медиа библиотеки, поэтому избранное этой учётной записи не считается известным.",
  "settings.watchSyncReason.storeFailed":
    "Scryer не смог сохранить прочитанную историю просмотров.",
  "settings.watchSyncReason.sourceUnavailable":
    "Чтение истории просмотров недоступно в этой сборке.",
  "discovery.browseBy.action": "Боевики",
  "discovery.browseBy.adventure": "Приключения",
  "discovery.browseBy.comedy": "Комедии",
  "discovery.browseBy.crime": "Криминал",
  "discovery.browseBy.documentary": "Документальные",
  "discovery.browseBy.drama": "Драмы",
  "discovery.browseBy.family": "Семейные",
  "discovery.browseBy.fantasy": "Фэнтези",
  "discovery.browseBy.history": "Исторические",
  "discovery.browseBy.horror": "Ужасы",
  "discovery.browseBy.mystery": "Детективы и тайны",
  "discovery.browseBy.romance": "Мелодрамы",
  "discovery.browseBy.science-fiction": "Научная фантастика",
  "discovery.browseBy.thriller": "Триллеры",
  "discovery.browseBy.war": "Военные",
  "discovery.browseBy.western": "Вестерны",
  "discovery.browseBy.sports": "Спорт",
  "discovery.browseBy.supernatural": "Сверхъестественное",
  "discovery.browseBy.coming-of-age": "Взросление",
  "discovery.browseBy.found-family": "Обретённая семья",
  "discovery.browseBy.revenge": "Месть",
  "discovery.browseBy.heist": "Ограбления",
  "discovery.browseBy.time-travel": "Путешествия во времени",
  "discovery.browseBy.dystopia": "Антиутопия",
  "discovery.browseBy.cyberpunk": "Киберпанк",
  "discovery.browseBy.superhero": "Супергерои",
  "discovery.browseBy.vampire": "Вампиры",
  "discovery.browseBy.zombie": "Зомби",
  "discovery.browseBy.survival": "Выживание",
  "discovery.browseBy.space": "Космос",
  "discovery.browseBy.detective": "Сыщики",
  "discovery.browseBy.organized-crime": "Организованная преступность",
  "discovery.browseBy.period-drama": "Костюмные драмы",
  "discovery.browseBy.psychological": "Психологические",
  "discovery.browseBy.mythology": "Мифология",
  "discovery.browseBy.isekai": "Исэкай",
  "discovery.browseBy.mecha": "Меха",
  "discovery.browseBy.martial-arts": "Боевые искусства",
  "discovery.browseBy.music": "Музыка",
  "discovery.browseBy.workplace": "Работа",
  "discovery.browseBy.medical": "Медицина",
  "discovery.browseBy.military": "Армия",
  "discovery.browseBy.spy": "Шпионы",
  "discovery.browseBy.royal-politics": "Дворцовые интриги",
  "discovery.browseBy.first-love": "Первая любовь",
  "discovery.browseBy.forbidden-love": "Запретная любовь",
  "discovery.browseBy.lgbtq": "ЛГБТК+",
  "discovery.browseBy.samurai": "Самураи",
  "discovery.browseBy.magical-girl": "Девочки-волшебницы",
  "discovery.browseBy.genreHeading": "Жанры",
  "discovery.browseBy.themeHeading": "Темы",
  "discovery.browseBy.titleCount": "Тайтлов: {{count}}",
  "discovery.railScroll.right": "{{heading}}: прокрутить вправо",
  "discovery.railScroll.left": "{{heading}}: прокрутить влево",
  "discovery.section.seeAll": "Показать все",
  "discovery.section.seeAllLabel": "Показать все: {{section}}",
  "discovery.section.backToDiscovery": "Назад к обзору",
  "discovery.section.titleCount": "Тайтлов: {{count}}",
  "discovery.section.sortLabel": "Сортировка",
  "discovery.section.sort.relevance": "По релевантности",
  "discovery.section.sort.popularity": "По популярности",
  "discovery.section.sort.rating": "По рейтингу",
  "discovery.section.sort.releaseDate": "По дате выхода",
  "discovery.section.sort.title": "По названию",
  "discovery.section.hideOwned": "Скрыть имеющиеся",
  "discovery.section.hideRequested": "Скрыть запрошенные",
  "discovery.section.empty": "Нет тайтлов, подходящих под эти фильтры.",
  "discovery.section.loadMore": "Загрузить ещё",
  "discovery.section.preferenceSaveFailed":
    "Не удалось сохранить настройку сетки.",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "Скрыто релизов Usenet: {{count}}, нет включённого клиента загрузки Usenet: {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "Скрыто торрент-релизов: {{count}}, нет включённого торрент-клиента: {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "Скрыто релизов для прямой загрузки: {{count}}, нет включённого HTTP-клиента загрузки: {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "Скрыто релизов Usenet: {{count}}, плагин включённого клиента загрузки не загружен: {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "Скрыто торрент-релизов: {{count}}, плагин включённого клиента загрузки не загружен: {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "Скрыто релизов для прямой загрузки: {{count}}, плагин включённого клиента загрузки не загружен: {{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "Скрыто релизов: {{count}}, их не принимает ни один включённый клиент загрузки: {{names}}",
  "settings.recycleBinHistory": "История связанного тайтла",
  "settings.recycleBinHistoryFor": "Показать связанную историю для {{name}}",
  "settings.recycleBinHistoryEmpty":
    "В этом экземпляре нет связанной истории. Тайтл или события могут отсутствовать, либо запись может быть старше сохранённых связей файлов и загрузок.",
  "settings.recycleBinHistoryTruncated":
    "В этой сводке показано до 50 связанных событий из последних 5000 событий загрузок и файлов тайтла. Более старая связанная история может быть не включена.",
  "qualityProfile.decisionOrder": "Порядок решения",
  "qualityProfile.decisionOrderInfo":
    "Когда два релиза подходят под этот профиль, Scryer проверяет эти шаги сверху вниз. Решает первый шаг, который их различает. Оценка всегда решает последней.",
  "qualityProfile.decisionGateQualityTier": "Уровень качества",
  "qualityProfile.decisionGateQualityTierDescription":
    "Побеждает релиз из уровня, который стоит выше в предпочтениях качества этого профиля.",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "В пределах одного уровня и одной релиз-группы побеждает более новый PROPER или REPACK.",
  "qualityProfile.decisionGatePreferredLanguage": "Предпочитаемый язык",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "Побеждает релиз, аудио которого стоит выше в списке предпочитаемых языков аудио библиотеки.",
  "qualityProfile.decisionGateOptionalLanguages": "Дополнительные языки",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "Побеждает релиз, в котором больше дополнительных языков аудио библиотеки.",
  "qualityProfile.decisionGateUnknown": "Неизвестный шаг ({{value}})",
  "qualityProfile.decisionGateUnknownDescription":
    "Эта версия веб-приложения не знает этот шаг. Он остаётся на своём месте.",
  "qualityProfile.decisionGateScore": "Оценка",
  "qualityProfile.decisionGateScoreDescription":
    "Побеждает более высокая оценка. Оценка всегда идёт последним шагом.",
  "qualityProfile.decisionScoreLocked": "Всегда последний",
  "qualityProfile.decisionStepRemove": "Убрать {{value}} из порядка решения",
  "qualityProfile.decisionStepAdd": "Добавить {{value}} в порядок решения",
  "qualityProfile.decisionAvailableSteps": "Неиспользуемые шаги",
  "qualityProfile.decisionAllStepsInUse": "Все шаги используются.",
  "qualityProfile.decisionWarningTierAbsent":
    "Без шага «Уровень качества» релиз более низкого уровня может заменить файл более высокого уровня, а пороговый уровень не действует. Поиск обновлений останавливает только пороговая оценка; без неё профиль считается выполненным, как только есть файл.",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "Языковой шаг стоит перед уровнем качества, поэтому релиз более низкого уровня на предпочитаемом языке может заменить файл более высокого уровня.",
  "qualityProfile.decisionNoteRevisionAbsent":
    "Без шага PROPER/REPACK релизы PROPER и REPACK не получают автоматического предпочтения. Правила оценки по-прежнему могут их поощрять.",
  "qualityProfile.decisionNoteLanguageGates":
    "Языковые шаги действуют, только если в библиотеке заданы предпочитаемые или дополнительные языки аудио.",
  "qualityProfile.cutoffTierNotApplicable":
    "Не применяется, пока в порядке решения нет шага «Уровень качества».",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "Каждый шаг может встречаться в порядке решения профиля качества только один раз.",
  "qualityProfile.decidedBy": "Решил шаг: {{step}}",
  "qualityProfile.cutoffScore": "Пороговая оценка",
  "qualityProfile.cutoffScoreInfo":
    "Когда файл на диске достигает этой оценки, профиль перестаёт искать обновления. Оставьте пустым, чтобы не использовать пороговую оценку.",
  "qualityProfile.cutoffScorePlaceholder": "Без пороговой оценки",
  "qualityProfile.decisionStepDrag":
    "Перетащите, чтобы изменить порядок {{value}}",
  "qualityProfile.decisionStepMoveUp": "Переместить {{value}} вверх",
  "qualityProfile.decisionStepMoveDown": "Переместить {{value}} вниз",
  "ruleOutput.lifecycle.add_tags": "Добавить теги",
  "ruleOutput.lifecycle.remove_tags": "Удалить теги",
  "ruleOutput.lifecycle.set_quality_profile": "Изменить профиль качества",
  "ruleOutput.lifecycle.monitor": "Отслеживать",
  "ruleOutput.lifecycle.search": "Поиск",
  "ruleOutput.lifecycle.fetch_subtitles": "Загрузить субтитры",
  "ruleOutput.lifecycle.move_to_library": "Переместить в библиотеку",
  "ruleOutput.lifecycle.move_to_root": "Переместить в корневую папку",
  "ruleOutput.lifecycle.unmonitor": "Отключить отслеживание",
  "ruleOutput.lifecycle.delete_files": "Удалить файлы",
  "ruleOutput.lifecycle.delete_title": "Удалить тайтл и файлы",
  "ruleOutput.lifecycle.notify": "Уведомить",
  "ruleOutput.lifecycle.monitor_season": "Отслеживать сезон",
  "ruleOutput.lifecycle.fetch_season_subtitles": "Загрузить субтитры сезона",
  "ruleOutput.lifecycle.unmonitor_season": "Отключить отслеживание сезона",
  "ruleOutput.lifecycle.delete_season_files": "Удалить файлы сезона",
  "ruleOutput.lifecycle.notify_season": "Уведомить о сезоне",
  "ruleOutput.lifecycle.monitor_episode": "Отслеживать эпизод",
  "ruleOutput.lifecycle.fetch_episode_subtitles": "Загрузить субтитры эпизода",
  "ruleOutput.lifecycle.unmonitor_episode": "Отключить отслеживание эпизода",
  "ruleOutput.lifecycle.delete_episode_files": "Удалить файлы эпизода",
  "ruleOutput.lifecycle.notify_episode": "Уведомить об эпизоде",
  "ruleSubject.lifecycle.title": "Тайтл",
  "ruleSubject.lifecycle.season": "Сезон",
  "ruleSubject.lifecycle.episode": "Эпизод",
  "ruleOutput.lifecycle.notify.placeholder": "Текст уведомления",
  "ruleOutput.request.approve": "Одобрить",
  "ruleOutput.request.deny": "Отклонить",
  "ruleOutput.request.manual": "Оставить на рассмотрение",
  "ruleOutput.request.set_quality_profile": "Профиль качества",
  "ruleOutput.request.set_lease_days": "Срок хранения",
  "ruleOutput.request.set_lease_days.placeholder":
    "Дни, или 0, чтобы хранить вечно",
  "ruleOutput.request.set_monitor": "Отслеживание",
  "ruleOutput.request.set_monitor_seasons": "Отслеживаемые сезоны",
  "ruleOutput.request.set_monitor_seasons.placeholder":
    "Номера сезонов через запятую",
  "ruleOutput.request.set_required_audio_languages": "Обязательные языки аудио",
  "ruleOutput.request.set_preferred_audio_languages":
    "Предпочитаемые языки аудио",
  "ruleOutput.request.disable_quality_profiles": "Отключить профили качества",
  "ruleOutput.request.add_tags": "Добавить теги",
  "ruleOutput.request.notify": "Уведомить",
  "ruleOutput.request.mark_bad": "Пометить файл плохим",
  "ruleOutput.request.reject_report": "Отклонить отчёт",
  "ruleOutput.request.notify.placeholder": "Текст уведомления",
  "ruleOutput.request.reasons": "Коды причин",
  "ruleOutput.request.reasons.placeholder": "По одному коду причины в строке",
  "settings.proxyReachThrough": "Подключаться через",
  "settings.proxyReachThroughHelp":
    "Scryer отправляет запросы к этому решателю через выбранный транспортный прокси или туннель. «Напрямую» — подключение из собственной сети Scryer.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "К решателю проверок нельзя подключаться через другой решатель проверок.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "К решателю проверок нельзя подключаться через него самого.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "Прокси или туннель для подключения к решателю не найден.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "Прокси или туннель для подключения к решателю отключён.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "Через другой прокси можно подключаться только к решателю проверок.",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "Через этот прокси подключаются один или несколько решателей проверок. Сначала измените их.",
  "tours.onboarding.welcome.title": "Добро пожаловать в Scryer",
  "tours.onboarding.welcome.body":
    "Scryer находит, скачивает и упорядочивает ваши фильмы, сериалы и аниме. Вот короткая экскурсия; её можно пропустить в любой момент.",
  "tours.onboarding.search.title": "Ищите что угодно",
  "tours.onboarding.search.body":
    "Находите тайтл, настройку или действие откуда угодно. Нажмите ⌘K или Ctrl+K, чтобы открыть поиск с клавиатуры.",
  "tours.onboarding.libraries.title": "Ваши библиотеки",
  "tours.onboarding.libraries.body":
    "У фильмов, сериалов и аниме своя библиотека: что у вас есть, чего не хватает и что уже в пути.",
  "tours.onboarding.discover.title": "Находите и запрашивайте",
  "tours.onboarding.discover.body":
    "Смотрите рекомендации на основе ваших библиотек, запрашивайте тайтлы и следите за каждым запросом в разделе «Запросы».",
  "tours.onboarding.lists.title": "Списки",
  "tours.onboarding.lists.body":
    "Подписывайтесь на списки из таких источников, как Trakt или ваш список Plex Watchlist. Scryer синхронизирует их и добавляет или запрашивает их тайтлы за вас.",
  "tours.onboarding.activity.title": "Активность",
  "tours.onboarding.activity.body":
    "Загрузки и импорт в реальном времени, а также всё, что ждёт вашего решения.",
  "tours.onboarding.indexers.title": "Индексаторы и клиенты загрузки",
  "tours.onboarding.indexers.body":
    "Scryer нужен хотя бы один индексатор, чтобы находить релизы, и клиент загрузки, чтобы их скачивать. Клиенты загрузки находятся чуть ниже.",
  "tours.onboarding.indexers.action": "Добавить индексатор",
  "tours.onboarding.qualityProfiles.title": "Профили качества",
  "tours.onboarding.qualityProfiles.body":
    "Профиль качества задаёт, какое качество допустимо для тайтла и когда Scryer продолжает искать релиз лучше.",
  "tours.onboarding.rules.title": "Правила",
  "tours.onboarding.rules.body":
    "Правила оценивают релизы, чтобы Scryer выбирал нужные вам и пропускал ненужные.",
  "tours.onboarding.mediaServers.title": "Медиасерверы",
  "tours.onboarding.mediaServers.body":
    "Подключите Jellyfin / Silo, Plex или Emby, чтобы Scryer знал, что вы уже посмотрели. Чтобы сервер обновлялся после импорта в Scryer, установите также плагин этого сервера в разделе «Плагины».",
  "tours.onboarding.notifications.title": "Уведомления",
  "tours.onboarding.notifications.body":
    "Узнавайте о захватах, импорте и всём, что требует внимания, там, где вам удобно. Сервисы добавляются из этой панели «Плагины». Здесь же Jellyfin / Silo, Plex и Emby: сервер обновляется после импорта, только когда его плагин установлен из этой панели, даже если сервер уже подключён в разделе «Медиасерверы».",
  "tours.onboarding.plugins.title": "Плагины",
  "tours.onboarding.plugins.body":
    "Плагины добавляют индексаторы, клиенты загрузки и службы уведомлений. Устанавливайте и обновляйте их здесь.",
  "tours.stepOf": "Шаг {{current}} из {{total}}",
  "tours.skip": "Пропустить обзор",
  "tours.back": "Назад",
  "tours.next": "Далее",
  "tours.done": "Готово",
  "tours.saveFailed":
    "Не удалось сохранить прогресс обзора, поэтому он может появиться снова.",
  "deletePreview.linkedFilm.heading": "Этот файл фильма общий с {{names}}.",
  "deletePreview.linkedFilm.anotherTitle": "другим тайтлом",
  "deletePreview.linkedFilm.thisNameOnly": "Удалить только это имя",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} сохранит своё имя, а файл останется на диске.",
  "deletePreview.linkedFilm.bothNames": "Удалить оба имени",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "Также удалит файл фильма у {{names}}; сам тайтл останется в библиотеке. Файл будет удалён с диска.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Также удалит файл фильма у {{names}}. Оба тайтла останутся.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · файлы: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "Вы не можете удалить имя другого тайтла, поэтому можно удалить только имя этого тайтла.",
  "deletePreview.linkedFilm.outsideSelection":
    "Тайтлы вне этого выбора: {{count}}",
  "title.filmLink.linked": "Оба тайтла используют один файл на диске.",
  "title.filmLink.broken": "У этих тайтлов больше нет общего файла на диске.",
  "title.filmLink.none": "У каждого тайтла свой файл на диске.",
  "title.filmLink.link": "Использовать один файл",
  "title.filmLink.unlink": "Перестать делить файл",
  "title.filmLink.linkedStatus": "Теперь у двух тайтлов один общий файл.",
  "title.filmLink.unlinkedStatus":
    "У двух тайтлов больше нет общего файла. Оба имени остаются.",
  "title.filmLink.addRefused":
    "Фильм добавлен, но его файл не стал общим: {{reason}}",
  "title.filmLink.addHeading": "Использовать файл, который уже есть на диске",
  "title.filmLink.addNone": "Не делить файл",
  "title.filmLink.addShareWith":
    "Использовать файл, который уже есть у {{name}}",
  "title.filmLink.addShareHint": "Один файл на диске служит обоим тайтлам.",
  "error.reason.FILM_LINK_NOT_SAME_FILM":
    "Этот фильм не тот, который указан в фильме сериала.",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "Один из этих тайтлов уже связан с другой записью этого фильма.",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES":
    "У обоих тайтлов уже есть собственные файлы.",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "У тайтла несколько файлов этого фильма, поэтому непонятно, какой сделать общим.",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "Тайтлы находятся на разных томах, где общий файл невозможен.",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "Диск с этими тайтлами не поддерживает один файл под двумя именами.",
  "error.reason.FILM_LINK_UNVERIFIABLE":
    "Общий файл не удалось подтвердить, поэтому он снова удалён.",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "Имя, которое получил бы общий файл, уже занято другим файлом.",
  "error.reason.FILM_LINK_PLACEMENT_FAILED": "Не удалось сделать файл общим.",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "Файл стал общим на диске, но его запись не удалось сохранить. Новое имя осталось на месте.",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "Профиль качества другого тайтла не принял этот файл, поэтому у него остался свой.",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "Фасет другого тайтла отключён, поэтому его файл оставлен как есть.",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "Один тайтл перемещён на другой том, поэтому у них больше нет общего файла.",
  "error.reason.FILM_LINK_NOT_SHARED":
    "Два имени больше не указывают на один и тот же файл.",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "Выберите, удалить только это имя или оба имени.",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "Для удаления обоих имён нужно право управлять и другим тайтлом.",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "Первое имя удалено, но файл другого тайтла сохранён.",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "Другой тайтл сейчас занят другим изменением. Повторите попытку, когда оно завершится.",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "Не удалось определить, один ли это файл под двумя именами, поэтому ничего не изменено.",
  "error.reason.FILM_LINK_PERMISSION_DENIED":
    "У вас нет прав на изменение другого тайтла.",
  "error.reason.FILM_LINK_NOT_FOUND":
    "Другой тайтл или его файл больше не существует.",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "Общий файл фильма не удалось обработать из-за непредвиденной ошибки.",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "Адрес API Silo должен быть URL-адресом HTTP или HTTPS без учётных данных, параметров запроса и фрагмента.",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "По адресу API Silo ответил не Silo.",
  "settings.mediaServerSiloApiUrl": "Адрес API Silo",
  "settings.mediaServerSiloApiUrlHelp":
    "Для подключения Jellyfin, которое обслуживает Silo: собственный адрес API Silo, через который Scryer делает то, что не умеет API Jellyfin, например отправляет постеры с наложениями. Для Jellyfin оставьте пустым.",
  "settings.mediaServerSiloDetected": "Обнаружен Silo",
  "settings.posterOverlays.title": "Наложения на постеры",
  "settings.posterOverlays.navTemplates": "Шаблоны библиотек",
  "settings.posterOverlays.navCollections": "Списки и коллекции",
  "settings.posterOverlays.navSync": "Настройки синхронизации",
  "settings.posterOverlays.collectionsDescription":
    "Постеры для списков, которые показываются в Plex как коллекции. Какие списки становятся коллекциями и в каком порядке, выбирается на странице «Списки».",
  "settings.posterOverlays.description":
    "Значки качества (разрешение, HDR, звук, издание) поверх постеров, по собственным медиафайлам каждого тайтла. Оригиналы сохраняются, а постеры перестраиваются автоматически после импорта и улучшений.",
  "settings.posterOverlays.loadError":
    "Не удалось загрузить настройки наложений на постеры.",
  "settings.posterOverlays.saveError": "Не удалось сохранить изменение.",
  "settings.posterOverlays.revertError": "Не удалось вернуть постеры.",
  "settings.posterOverlays.validateError": "Не удалось проверить шаблон.",
  "settings.posterOverlays.statusTitle": "Состояние",
  "settings.posterOverlays.counts":
    "Наложения есть на {{rendered}} из {{total}} постеров во включённых библиотеках.",
  "settings.posterOverlays.failedCount": "Не удалось отрисовать: {{count}}.",
  "settings.posterOverlays.noArtworkCount":
    "Без постера, на котором можно рисовать: {{count}}; они отрисуются, когда метаданные дадут постер.",
  "settings.posterOverlays.rebuild": "Перестроить сейчас",
  "settings.posterOverlays.rebuildQueued":
    "Перестроение наложений запущено. Неизменённые постеры пропускаются.",
  "settings.posterOverlays.passRunning":
    "Перестроение: проверено {{processed}} из {{total}} тайтлов, перерисовано {{rendered}}.",
  "settings.posterOverlays.passQueued": "Перестроение поставлено в очередь.",
  "settings.posterOverlays.pushTitle": "Медиасерверы",
  "settings.posterOverlays.pushHelp":
    "Каждый постер с наложением загружается в элемент, с которым сопоставлен его тайтл на сервере. Постеры в Plex блокируются, и во время запланированного обслуживания Plex не трогается. В подключение Jellyfin, определённое как Silo, постеры отправляются через собственный API Silo. Постер, который вы потом измените на сервере, остаётся как есть. При отключении сервера на нём восстанавливается каждый постер без наложения.",
  "settings.posterOverlays.pushFor": "Отправлять постеры в {{server}}",
  "settings.posterOverlays.pushOn": "Постеры будут отправляться в {{server}}.",
  "settings.posterOverlays.pushOff":
    "В {{server}} будут восстановлены постеры без наложения.",
  "settings.posterOverlays.pushCounts": "Актуальных: {{count}}",
  "settings.posterOverlays.pushChangedCount":
    "Изменено на сервере и оставлено как есть: {{count}}",
  "settings.posterOverlays.pushFailedCount": "С ошибкой: {{count}}",
  "settings.posterOverlays.pushItemSeasons": "Постеры сезонов:",
  "settings.posterOverlays.pushItemEpisodes": "Обложки эпизодов:",
  "settings.posterOverlays.pushItemBadged": "с отсчётом: {{count}}",
  "settings.posterOverlays.pushItemUnsupported":
    "не поддерживается сервером: {{count}}",
  "settings.posterOverlays.pushItemSkipped": "пропущено: {{count}}",
  "settings.posterOverlays.pushUnavailable":
    "Недоступно: подключение выключено или у него нет учётных данных.",
  "settings.posterOverlays.pushSilo": "Silo",
  "settings.posterOverlays.pushNoServers":
    "Подключений к медиасерверам пока нет. Добавьте их в разделе «Медиасерверы».",
  "settings.posterOverlays.pushLoadError": "Не удалось загрузить медиасерверы.",
  "settings.posterOverlays.refusal.unavailable":
    "Наложения на постеры недоступны на этом сервере.",
  "settings.posterOverlays.refusal.reconcileIntervalTooShort":
    "Полная проверка должна выполняться не чаще раза в 15 минут.",
  "settings.posterOverlays.refusal.templateNameEmpty":
    "Дайте шаблону название.",
  "settings.posterOverlays.refusal.previewFacetUnknown":
    "Постеры для предпросмотра берутся из библиотек фильмов, сериалов или аниме.",
  "settings.posterOverlays.refusal.pushProviderUnsupported":
    "На сервер такого типа нельзя отправлять постеры.",
  "settings.posterOverlays.refusal.pushFormatUnsupported":
    "Сервер не принимает постеры в этом формате изображения.",
  "settings.posterOverlays.refusal.pushImageTooLarge":
    "Постер остался слишком большим для отправки даже после уменьшения.",
  "settings.posterOverlays.refusal.plexCollectionsUnavailable":
    "Коллекции Plex недоступны на этом сервере.",
  "settings.posterOverlays.refusal.collectionListNotPublic":
    "Показывать в Plex как коллекции можно только публичные списки.",
  "settings.posterOverlays.refusal.collectionNotShown":
    "Сначала включите показ этого списка в Plex как коллекции.",
  "settings.posterOverlays.refusal.collectionProviderNotShown":
    "Ни один список этого поставщика не показывается в Plex.",
  "settings.posterOverlays.refusal.collectionColourInvalid":
    "Укажите цвет в виде #rrggbb.",
  "settings.posterOverlays.refusal.collectionTextTooLong":
    "Подпись может содержать не более 60 символов.",
  "settings.posterOverlays.refusal.collectionLogoTooLarge":
    "Логотип может весить не более 2 МБ.",
  "settings.posterOverlays.refusal.collectionLogoUnsupported":
    "Логотип может быть изображением PNG, JPEG или WebP.",
  "settings.posterOverlays.refusal.collectionLogoSourceUnknown":
    "Логотип должен быть от поставщика, загруженным или отсутствовать.",
  "settings.posterOverlays.revertAll": "Вернуть все оригиналы",
  "settings.posterOverlays.revertConfirmTitle": "Вернуть все постеры?",
  "settings.posterOverlays.revertConfirm":
    "Наложения выключаются во всех библиотеках, и все постеры снова отдаются из оригиналов. Отрисованные наложения удаляются; оригиналы сохраняются.",
  "settings.posterOverlays.reverted":
    "Возвращено к оригиналам постеров: {{count}}.",
  "settings.posterOverlays.librariesTitle": "Библиотеки",
  "settings.posterOverlays.library": "Библиотека",
  "settings.posterOverlays.template": "Шаблон",
  "settings.posterOverlays.enabled": "Включено",
  "settings.posterOverlays.enableFor": "Наложения на постеры для {{library}}",
  "settings.posterOverlays.builtinTemplate": "Встроенный",
  "settings.posterOverlays.countdownTitle": "Обратный отсчёт до удаления",
  "settings.posterOverlays.countdownTemplate": "Шаблон обратного отсчёта",
  "settings.posterOverlays.countdownTemplateHelp": "Рисует значок, показывающий, когда тайтл будет удалён, на постерах в Scryer и на медиасерверах. Карточки эпизодов сохраняют встроенный однострочный значок.",
  "settings.posterOverlays.countdownStyle.cornerRibbon": "Угловая лента справа вверху",
  "settings.posterOverlays.countdownStyle.cornerRibbonLeft": "Угловая лента слева вверху",
  "settings.posterOverlays.countdownStyle.flag": "Флажок",
  "settings.posterOverlays.countdownStyle.bookmark": "Закладка",
  "settings.posterOverlays.countdownStyle.badge": "Значок",
  "settings.posterOverlays.newCountdownTemplate": "Новый шаблон обратного отсчёта",
  "settings.posterOverlays.refusal.countdownTemplateUnknown": "Этого шаблона обратного отсчёта больше нет. Выберите другой.",
  "settings.posterOverlays.renderingTitle": "Отрисовка",
  "settings.posterOverlays.reconcileHours": "Контрольная проверка (часы)",
  "settings.posterOverlays.reconcileHelp":
    "Как часто все постеры перепроверяются на пропущенные изменения и новые изображения. Проверки идут только ночью, с 3 до 9 часов утра.",
  "settings.posterOverlays.settingsSaved": "Настройки наложений сохранены.",
  "settings.posterOverlays.settingsInvalid":
    "Введите число для обеих настроек.",
  "settings.posterOverlays.templatesTitle": "Шаблоны",
  "settings.posterOverlays.newTemplate": "Новый шаблон",
  "settings.posterOverlays.noTemplates":
    "Своих шаблонов нет. Библиотеки используют встроенный шаблон.",
  "settings.posterOverlays.templateName": "Название",
  "settings.posterOverlays.templateNameRequired": "Дайте шаблону название.",
  "settings.posterOverlays.templateSvg": "SVG",
  "settings.posterOverlays.templateHelp":
    "Версия формата шаблона {{version}}. Поля: {{fields}}.",
  "settings.posterOverlays.validate": "Проверить шаблон",
  "settings.posterOverlays.addBadge": "Добавить значок",
  "settings.posterOverlays.badges": "Значки",
  "settings.posterOverlays.noBadges": "Значков пока нет. Добавьте значок выше.",
  "settings.posterOverlays.removeBadge": "Удалить значок",
  "settings.posterOverlays.badgeKindResolution": "Разрешение",
  "settings.posterOverlays.badgeKindHdr": "HDR",
  "settings.posterOverlays.badgeKindAudio": "Звук",
  "settings.posterOverlays.badgeKindEdition": "Издание",
  "settings.posterOverlays.badgeKindStatus": "Статус сериала",
  "settings.posterOverlays.badgeKindRatings": "Рейтинги",
  "settings.posterOverlays.ratingSources": "Источники",
  "settings.posterOverlays.ratingSourcesNone": "Выберите источники",
  "settings.posterOverlays.ratingsHelp":
    "Для каждого источника рисуется плитка с его логотипом и оценкой. Плитки источников, от которых у тайтла нет оценки, пропускаются, а остальные сдвигаются. В предпросмотре показаны оценки тайтла для предпросмотра.",
  "settings.posterOverlays.ratingLayout": "Логотип",
  "settings.posterOverlays.ratingLayoutAbove": "Над оценкой",
  "settings.posterOverlays.ratingLayoutBeside": "Рядом с оценкой",
  "settings.posterOverlays.stackDirection": "Укладка",
  "settings.posterOverlays.stackDown": "Вниз",
  "settings.posterOverlays.stackUp": "Вверх",
  "settings.posterOverlays.stackRight": "Вправо",
  "settings.posterOverlays.stackLeft": "Влево",
  "settings.posterOverlays.stackGap": "Промежуток",
  "settings.posterOverlays.textFit": "Подгонка текста",
  "settings.posterOverlays.textFitOff": "Фиксированный размер",
  "settings.posterOverlays.textFitShrink": "Уменьшать по размеру",
  "settings.posterOverlays.textFitWrap": "Переносить, до {{lines}} строк",
  "settings.posterOverlays.formatLogos": "Показывать логотипы форматов",
  "settings.posterOverlays.formatLogosHelp":
    "Dolby Vision, HDR10+, HDR, Dolby Atmos, TrueHD, Digital Plus, DTS-HD и IMAX рисуются логотипами по размеру текста. Остальные значения остаются текстом.",
  "settings.posterOverlays.badgeKindCodec": "Видеокодек",
  "settings.posterOverlays.badgeKindSource": "Источник",
  "settings.posterOverlays.badgeKindCountdown": "Отсчёт до удаления",
  "settings.posterOverlays.countdownToday": "Удаление сегодня",
  "settings.posterOverlays.countdownTomorrow": "Удаление завтра",
  "settings.posterOverlays.countdownInDays": "Удаление через {{count}} дней",
  "settings.posterOverlays.countdownInDays.one":
    "Удаление через {{count}} день",
  "settings.posterOverlays.countdownInDays.few": "Удаление через {{count}} дня",
  "settings.posterOverlays.countdownInDays.many":
    "Удаление через {{count}} дней",
  "settings.posterOverlays.previewOn": "Предпросмотр на постере из",
  "settings.posterOverlays.previewOnMovies": "Фильмы",
  "settings.posterOverlays.previewOnSeries": "Сериалы",
  "settings.posterOverlays.previewOnAnime": "Аниме",
  "settings.posterOverlays.previewShuffle": "Другой",
  "settings.posterOverlays.previewLibraryPosterTitle":
    "Показано на постере {{title}} из вашей библиотеки.",
  "settings.posterOverlays.previewCatalogPosterTitle":
    "Показано поверх маленького постера {{title}} из библиотеки; при настоящей отрисовке используется постер в полном размере.",
  "settings.posterOverlays.badgeKindCustom": "Текст",
  "settings.posterOverlays.badgeText": "Текст",
  "settings.posterOverlays.badgeTextHelp":
    "Постоянный текст и подстановки полей, например {{example}}.",
  "settings.posterOverlays.showWhen": "Показывать, когда",
  "settings.posterOverlays.hideWhen": "Скрывать, когда",
  "settings.posterOverlays.conditionHelp":
    "Значок показывается для значений, отмеченных в «Показывать, когда», кроме отмеченных в «Скрывать, когда». Скрытие важнее.",
  "settings.posterOverlays.conditionTextOnly":
    "Эти условия используют синтаксис, который не показать в списках, поэтому они правятся как текст: поле (у него есть значение), поле=a|b или поле!=a|b, с ; между частями.",
  "settings.posterOverlays.conditionField": "Показывать для",
  "settings.posterOverlays.conditionFieldNone": "Всегда (без условия)",
  "settings.posterOverlays.conditionAll": "Все",
  "settings.posterOverlays.conditionNever": "Никогда",
  "settings.posterOverlays.editionValuesHelp":
    "Названия изданий через запятую, например Director's Cut, Extended. Оставьте «Показывать, когда» пустым, чтобы показывать для любого издания. Скрытие важнее.",
  "settings.posterOverlays.positionX": "X",
  "settings.posterOverlays.positionY": "Y",
  "settings.posterOverlays.width": "Ширина",
  "settings.posterOverlays.height": "Высота",
  "settings.posterOverlays.fontSize": "Размер шрифта",
  "settings.posterOverlays.letterSpacing": "Межбуквенный интервал",
  "settings.posterOverlays.cornerRadius": "Радиус скругления",
  "settings.posterOverlays.backgroundOpacity": "Непрозрачность фона (%)",
  "settings.posterOverlays.textColor": "Цвет текста",
  "settings.posterOverlays.backgroundColor": "Цвет фона",
  "settings.posterOverlays.textAlign": "Выравнивание текста",
  "settings.posterOverlays.alignLeft": "По левому краю",
  "settings.posterOverlays.alignCenter": "По центру",
  "settings.posterOverlays.alignRight": "По правому краю",
  "settings.posterOverlays.coordinatesHelp":
    "Положения и размеры задаются на сетке {{width}} x {{height}}, которая масштабируется под каждый постер. Перетащите значок в предпросмотре, чтобы переместить его.",
  "settings.posterOverlays.editAsSvg": "Править как SVG",
  "settings.posterOverlays.unsupportedTemplate":
    "В этом шаблоне есть SVG, который визуальный редактор не может показать, поэтому его можно править только как SVG ниже.",
  "settings.posterOverlays.resetToBuiltin":
    "Начать заново со встроенного шаблона",
  "settings.posterOverlays.preview": "Предпросмотр",
  "settings.posterOverlays.previewRendering": "Отрисовка предпросмотра",
  "settings.posterOverlays.previewLibraryPoster":
    "Показано на постере из вашей библиотеки.",
  "settings.posterOverlays.previewPlaceholder":
    "Показано на заглушке: из библиотек такого типа ещё нет отрисованных постеров.",
  "settings.posterOverlays.previewError": "Не удалось отрисовать предпросмотр.",
  "settings.posterOverlays.sampleTitle": "Значения для предпросмотра",
  "settings.posterOverlays.sampleChannels": "Каналы",
  "settings.posterOverlays.sampleNone": "Нет",
  "settings.posterOverlays.sampleEditionDefault": "Director's Cut",
  "settings.posterOverlays.templateValid": "Шаблон корректен.",
  "settings.posterOverlays.deleteTemplateTitle": "Удалить шаблон?",
  "settings.posterOverlays.deleteTemplateConfirm":
    "Библиотеки с шаблоном «{{name}}» переходят на встроенный шаблон, и их постеры перестраиваются.",
  "lists.plexCollection.heading": "Коллекция Plex",
  "lists.plexCollection.toggle": "Показывать этот список в Plex как коллекцию",
  "lists.plexCollection.help":
    "Коллекция называется по списку. Тайтлы входят в неё, пока они в списке, и выходят, когда выпадают из него. Коллекции, созданные вами в Plex, никогда не меняются.",
  "lists.plexCollection.status":
    "В коллекции элементов Plex: {{pushed}}, из {{titles}} тайтлов списка.",
  "lists.plexCollection.failed":
    "Не удалось обновить элементов: {{count}}: {{error}}",
  "lists.plexCollection.syncNow": "Синхронизировать коллекции Plex сейчас",
  "lists.plexCollection.syncQueued": "Синхронизация коллекций Plex запущена.",
  "lists.plexCollection.saveFailed":
    "Не удалось изменить настройку коллекции Plex.",
  "lists.plexCollection.syncFailed":
    "Не удалось запустить синхронизацию коллекций Plex.",
  "lists.plexCollection.sortTitle": "Сортируется в Plex как {{sortTitle}}",
  "lists.plexCollection.order": "Порядок коллекций",
  "lists.plexCollection.orderTitle": "Порядок коллекций Plex",
  "lists.plexCollection.orderHelp":
    "У каждого поставщика свой блок номеров, от !1000_ до !9000_, и его списки сортируются внутри него. Перемещённый список остаётся в блоке своего поставщика; перемещение поставщика сдвигает весь его блок. Изменения, сделанные в Plex, заменяются при следующем изменении порядка здесь.",
  "lists.plexCollection.orderEmpty":
    "Ни один список пока не показывается в Plex как коллекция.",
  "lists.plexCollection.moveUp": "Переместить выше",
  "lists.plexCollection.moveDown": "Переместить ниже",
  "lists.plexCollection.moveFailed": "Не удалось изменить порядок коллекций.",
  "settings.collectionPosters.title": "Постеры коллекций",
  "settings.collectionPosters.list": "Список",
  "settings.collectionPosters.poster": "Постер",
  "settings.collectionPosters.on": "Вкл.",
  "settings.collectionPosters.off": "Выкл.",
  "settings.collectionPosters.help":
    "Постеры, которые Scryer рисует для списков, показываемых в Plex как коллекции: логотип поставщика на выбранном вами цвете, с названием списка или более короткой подписью. Scryer загружает постер заново, только когда вы меняете его оформление здесь; постер, изменённый в Plex, до тех пор остаётся как есть.",
  "settings.collectionPosters.empty":
    "Ни один список пока не показывается в Plex как коллекция. Включите показ на странице списка в разделе «Списки».",
  "settings.collectionPosters.enabled": "Рисовать постер этой коллекции",
  "settings.collectionPosters.background": "Фон",
  "settings.collectionPosters.label": "Подпись",
  "settings.collectionPosters.labelHelp":
    "Оставьте пустым, чтобы показывать название списка.",
  "settings.collectionPosters.logoSource": "Логотип",
  "settings.collectionPosters.logoSource.provider": "Логотип поставщика",
  "settings.collectionPosters.logoSource.custom": "Моё изображение",
  "settings.collectionPosters.logoSource.none": "Нет",
  "settings.collectionPosters.logoUpload": "Загрузить изображение",
  "settings.collectionPosters.logoReplace": "Заменить изображение",
  "settings.collectionPosters.logoHelp":
    "PNG, JPEG или WebP до 2 МБ, масштабируется над подписью. Лучше всего выглядит прозрачный фон.",
  "settings.collectionPosters.logoMissing":
    "Изображение ещё не загружено: PNG, JPEG или WebP до 2 МБ. До тех пор логотип не рисуется.",
  "settings.collectionPosters.logoTooLarge": "Это изображение больше 2 МБ.",
  "settings.collectionPosters.logoUploaded":
    "Изображение загружено; сохраните постер, чтобы использовать его.",
  "settings.collectionPosters.logoUploadFailed":
    "Не удалось загрузить изображение.",
  "settings.collectionPosters.noLogo":
    "У Scryer нет логотипа этого поставщика.",
  "settings.collectionPosters.resetColour": "Цвет поставщика",
  "settings.collectionPosters.save": "Сохранить постер",
  "settings.collectionPosters.saved":
    "Постер сохранён; он попадёт в Plex при следующей синхронизации коллекций.",
  "settings.collectionPosters.saveFailed": "Не удалось сохранить постер.",
  "settings.collectionPosters.previewAlt": "Предпросмотр постера для {{name}}",
  "settings.posterOverlays.showDeletionDates":
    "Показывать даты удаления по жизненному циклу",
  "settings.posterOverlays.showDeletionDatesHelp":
    "Тайтлы, сезоны и эпизоды, которые правило жизненного цикла скоро удалит, получают значок «уйдёт через N дней» на медиасерверах с включённой отправкой постеров и в Scryer. Включать наложения библиотеки для этого не нужно.",
  "filterBuilder.matchAria": "Как объединяются условия рейтинга",
  "filterBuilder.matchAll": "Все",
  "filterBuilder.matchAny": "Любое",
  "filterBuilder.exclude": "Исключить",
  "filterBuilder.not": "Кроме",
  "filterBuilder.search": "Поиск...",
  "filterBuilder.any": "Любые",
  "filterBuilder.excludeAria": "Исключить: {{label}}",
  "filterBuilder.nothingExcluded": "Ничего не исключено",
  "filterBuilder.chipInclude": "Нажмите, чтобы включить",
  "filterBuilder.chipIncluded": "Включено; нажмите, чтобы исключить",
  "filterBuilder.chipExcluded": "Исключено; нажмите, чтобы сбросить",
  "filterBuilder.legendInclude": "Включить",
  "filterBuilder.legendExclude": "Исключить",
  "filterBuilder.legendCycle": "Нажмите ещё раз для переключения",
  "filterBuilder.removeCondition": "Удалить условие",
  "filterBuilder.atLeast": "не менее",
  "filterBuilder.atMost": "не более",
  "filterBuilder.exactly": "ровно",
  "filterBuilder.between": "между",
  "filterBuilder.inNext": "в ближайшие",
  "filterBuilder.inLast": "за последние",
  "filterBuilder.notInNext": "не в ближайшие",
  "filterBuilder.notInLast": "не за последние",
  "filterBuilder.before": "до",
  "filterBuilder.after": "после",
  "filterBuilder.contains": "содержит",
  "filterBuilder.doesNotContain": "не содержит",
  "filterBuilder.startsWith": "начинается с",
  "filterBuilder.doesNotStartWith": "не начинается с",
  "filterBuilder.endsWith": "заканчивается на",
  "filterBuilder.doesNotEndWith": "не заканчивается на",
  "filterBuilder.is": "равно",
  "filterBuilder.isNot": "не равно",
  "filterBuilder.operatorAria": "Сравнение",
  "filterBuilder.fieldAria": "Поле",
  "filterBuilder.value": "Значение",
  "filterBuilder.maximum": "Верхняя граница",
  "filterBuilder.to": "до",
  "filterBuilder.and": "и",
  "filterBuilder.days": "дн.",
  "filterBuilder.dayCount": "Количество дней",
  "filterBuilder.date": "Дата",
  "filterBuilder.endDate": "Дата окончания",
  "filterBuilder.minimumVotes": "Добавить минимум голосов",
  "filterBuilder.minimumVotesAria": "Минимум голосов",
  "filterBuilder.votesSuffix": "голосов и более",
  "filterBuilder.removeMinimumVotes": "Убрать минимум голосов",
  "filterBuilder.unitMinutes": "мин",
  "filterBuilder.yes": "Да",
  "filterBuilder.no": "Нет",
  "title.catalogFilters.sectionRatings": "Рейтинги",
  "title.catalogFilters.ratingSource": "Источник рейтинга",
  "title.catalogFilters.addRating": "Добавить рейтинг",
  "title.catalogFilters.hideUnrated": "Скрыть тайтлы без этих рейтингов",
  "title.catalogFilters.legacyMinimumRating": "Минимальный рейтинг {{value}}",
  "title.catalogFilters.sectionAbout": "О тайтле",
  "title.catalogFilters.originalLanguage": "Язык оригинала",
  "title.catalogFilters.country": "Страна",
  "title.catalogFilters.studio": "Студия",
  "title.catalogFilters.network": "Телеканал",
  "title.catalogFilters.ageRating": "Рейтинг",
  "title.catalogFilters.sectionDates": "Даты",
  "title.catalogFilters.addDate": "Добавить дату",
  "title.catalogFilters.dateRelease": "Выход",
  "title.catalogFilters.dateDigitalRelease": "Цифровой выход",
  "title.catalogFilters.dateFirstAired": "Первый показ",
  "title.catalogFilters.dateEpisodeAired": "Показ эпизода",
  "title.catalogFilters.dateAdded": "Добавлено",
  "title.catalogFilters.sectionFiles": "Файлы",
  "title.catalogFilters.resolution": "Разрешение",
  "title.catalogFilters.hdrFormat": "Формат HDR",
  "title.catalogFilters.audioCodec": "Аудиокодек",
  "title.catalogFilters.sectionLibrary": "В моей библиотеке",
  "title.catalogFilters.qualityProfile": "Профиль качества",
  "title.catalogFilters.minimumAvailability": "Минимальная доступность",
  "title.catalogFilters.seasonsMonitored": "Отслеживаемые сезоны",
  "title.catalogFilters.episodesMonitored": "Отслеживаемые эпизоды",
  "title.catalogFilters.monitoredAll": "Все",
  "title.catalogFilters.monitoredSome": "Некоторые",
  "title.catalogFilters.monitoredNone": "Никакие",
  "title.catalogFilters.hasMissingSeason": "Не хватает сезона",
  "title.catalogFilters.releaseGroup": "Релиз-группа",
  "title.catalogFilters.sectionNumbers": "Размеры и количество",
  "title.catalogFilters.addNumber": "Добавить размер или количество",
  "title.catalogFilters.sizeOnDisk": "Размер на диске",
  "title.catalogFilters.averageEpisodeSize": "Средний размер эпизода",
  "title.catalogFilters.seasonCount": "Количество сезонов",
  "title.catalogFilters.episodeProgress": "Эпизоды на диске",
  "title.catalogFilters.runtime": "Продолжительность",
  "title.catalogFilters.sectionText": "Текст",
  "title.catalogFilters.addText": "Добавить текст",
  "title.catalogFilters.textTitle": "Название",
  "title.catalogFilters.textPath": "Путь",
  "title.catalogFilters.textFileName": "Имя файла",
  "savedFilters.mine": "Мои сохранённые фильтры",
  "savedFilters.manage": "Управлять",
  "savedFilters.loadFailed": "Не удалось загрузить сохранённые фильтры.",
  "savedFilters.none": "Без сохранённого фильтра",
  "savedFilters.defaultMarker": "По умолчанию",
  "savedFilters.save": "Сохранить фильтр",
  "savedFilters.saveTitle": "Сохранить эти фильтры",
  "savedFilters.saveHint":
    "Сохранённые фильтры видите только вы — на любом устройстве, где вы вошли в систему.",
  "savedFilters.namePlaceholder": "Название фильтра",
  "savedFilters.openWithThis": "Открывать этот каталог с этими фильтрами",
  "savedFilters.keepView": "Сохранить текущий вид и сортировку",
  "savedFilters.unsaved": "В этих фильтрах есть несохранённые изменения.",
  "savedFilters.update": "Обновить",
  "savedFilters.saveAsNew": "Сохранить как новый",
  "savedFilters.revert": "Вернуть",
  "savedFilters.saveFailed": "Не удалось сохранить фильтр.",
  "savedFilters.title": "Сохранённые фильтры",
  "savedFilters.description":
    "Фильтры, сохранённые на любой странице. Каждый работает на всех страницах, где применимы его условия. Их видите только вы.",
  "savedFilters.restoreLast":
    "Если у каталога нет фильтра по умолчанию, открывать его с последними фильтрами и сортировкой",
  "savedFilters.restoreFailed": "Не удалось сохранить настройку.",
  "savedFilters.conditionCount": "Условий: {{count}}",
  "savedFilters.noConditions": "Нет условий",
  "savedFilters.keepsView": "Сохраняет вид и сортировку",
  "savedFilters.rename": "Переименовать",
  "savedFilters.renameAria": "Название сохранённого фильтра",
  "savedFilters.confirmDelete": "Удалить фильтр",
  "savedFilters.defaultFailed": "Не удалось изменить фильтр по умолчанию.",
  "savedFilters.deleteFailed": "Не удалось удалить фильтр.",
  "savedFilters.empty":
    "У вас пока нет сохранённых фильтров. Сохраните фильтр на панели фильтров любой страницы.",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "В этом фильтре больше условий или значений, чем допускается.",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG":
    "Значение фильтра слишком длинное.",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "Выберите источник рейтинга из списка.",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "Проверьте числа в фильтре: у каждого должно быть значение, отрицательные недопустимы, а диапазон должен идти от меньшего к большему.",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "Проверьте даты в фильтре: у каждой должна быть корректная дата или число дней, а диапазон должен идти от более ранней даты к более поздней.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "Введите название сохранённого фильтра.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG":
    "Название сохранённого фильтра слишком длинное.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN":
    "Здесь уже есть сохранённый фильтр с таким названием.",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "Достигнуто максимальное число сохранённых фильтров. Удалите один, чтобы сохранить другой.",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND":
    "Этот сохранённый фильтр больше не существует.",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE":
    "Этот фильтр слишком большой для сохранения.",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID":
    "Не удалось сохранить фильтр: его содержимое некорректно.",
  "filterBuilder.listIncomplete":
    "Список неполный: показаны только первые 2000 значений.",
  "title.catalogFilters.unknownProfile": "Неизвестный профиль",
  "savedFilters.unreadable":
    "Сохранено более новой версией Scryer; здесь применить нельзя.",
  "discovery.originalTitle": "Оригинальное название",
  "savedFilters.openDiscoverWithThis": "Открывать обзор с этими фильтрами",
  "pageFilters.button": "Фильтры",
  "pageFilters.clearAll": "Очистить всё",
  "pageFilters.sectionItem": "Элемент",
  "pageFilters.itemType": "Тип элемента",
  "pageFilters.itemMovie": "Фильм",
  "pageFilters.itemEpisode": "Эпизод",
  "pageFilters.itemSpecial": "Спецвыпуск",
  "pageFilters.sectionEntry": "Запись",
  "pageFilters.entryKind": "Тип записи",
  "pageFilters.kindSeriesPremiere": "Премьера сериала",
  "pageFilters.kindSeasonPremiere": "Премьера сезона",
  "pageFilters.kindSeasonFinale": "Финал сезона",
  "pageFilters.kindSpecial": "Спецвыпуск",
  "pageFilters.episodeTitle": "Название эпизода",
  "pageFilters.sectionEvent": "Событие",
  "pageFilters.startedBy": "Инициатор",
  "pageFilters.actorUser": "Пользователь",
  "pageFilters.actorAnonymous": "Аноним",
  "pageFilters.actorSystem": "Система",
  "pageFilters.eventTime": "Время события",
  "pageFilters.addEventTime": "Добавить время события",
  "savedFilters.openPageWithThis": "Открывать эту страницу с этими фильтрами",
  "savedFilters.notApplicable":
    "Этот фильтр охватывает только типы медиа, которые здесь вам не видны.",
  "error.reason.INTERFACE_FILTER_BLANK":
    "Элементы фильтра не могут быть пустыми.",
  "title.catalogFilters.minimumAge": "Минимальный возраст",
  "title.catalogFilters.certificationLevel": "Уровень рейтинга",
  "unit.years": "лет",
  "filterBuilder.choose": "Выбрать",
  "savedFilters.skippedHere":
    "Условия, которые здесь не применяются: {{count}}",
  "savedFilters.savedOn": "Сохранено на странице «{{page}}»",
  "savedFilters.defaultFor": "По умолчанию на:",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "У этого тайтла нет такого профиля качества, или он отключён для этого тайтла.",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "Место назначения файла уже занято файлом другого профиля качества этого тайтла, поэтому эта загрузка ждёт ручного импорта.",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "Файл библиотеки, который был бы заменён, хранится для другого профиля качества этого тайтла, поэтому он оставлен на месте.",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "Это относится к другому профилю качества этого тайтла. Перезагрузите страницу и попробуйте снова.",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "Этот разыскиваемый элемент относится к другому тайтлу. Перезагрузите страницу и попробуйте снова.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "Нельзя удалить этот профиль качества: библиотека добавляет его к своему основному профилю качества или тайтл хранит для него файлы.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUALITY_PROFILE_UNSUPPORTED":
    "Этот поиск не может выбрать профиль качества. Используйте интерактивный поиск.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "Шаблон переименования ставит {quality_profile} или содержащую его необязательную группу сразу после точки. Поставьте перед ним пробел или дефис.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "Эта библиотека добавляет профили качества, поэтому её шаблон переименования должен содержать {quality_profile}. Добавьте токен в шаблон и сохраните снова.",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "Эти файлы относятся к разным профилям качества тайтла, поэтому среди них нельзя выбрать один основной файл.",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "Объединение перенесло бы файлы профиля качества, который библиотека целевого тайтла не добавляет. Сначала добавьте этот профиль качества в целевую библиотеку.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "Другой файл на диске уже носит имя, которое этот файл получил бы в этом профиле качества.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "Файл изменился во время перемещения, поэтому ничего не перемещено. Попробуйте снова.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "У этого тайтла нет такого профиля качества, или он отключён для этого тайтла.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "Не удалось переименовать файл. Файл остался без изменений.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "Не удалось подобрать имя для файла в этом профиле качества. Проверьте шаблон переименования библиотеки.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "Файл уже относится к этому профилю качества.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "Этот профиль качества хранит файлы в другой корневой папке, а перемещение файлов туда пока не поддерживается.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "Этот файл общий со связанным фильмом другого тайтла, поэтому его нельзя перенести в другой профиль качества.",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "Эта библиотека уже добавляет этот профиль качества.",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "Этот профиль качества не найден. Обновите страницу и попробуйте снова.",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND":
    "Не удалось найти библиотеку.",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "Основной профиль качества здесь изменить нельзя.",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "Файл замены относится к другому профилю качества, чем файл, который он заменил бы.",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "Это уже основной профиль качества библиотеки. Выберите другой.",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "Файлы всех профилей качества лежат в папке тайтла, поэтому шаблон переименования должен содержать {quality_profile}, чтобы у них были собственные имена. Добавьте токен в шаблон и попробуйте снова.",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "Хранение файлов профиля качества в другой корневой папке пока недоступно.",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND": "Не удалось найти тайтл.",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "Библиотека тайтла не добавляет этот профиль качества.",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "Тайтл использует другой профиль качества вместо этого.",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "Выбрано слишком много тайтлов, чтобы изменить их за раз. Выберите меньше тайтлов и попробуйте снова.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "Этот профиль качества не добавлен в библиотеку этого тайтла. Обновите страницу и попробуйте снова.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE":
    "Этот профиль качества больше не существует.",
  "qualityProfiles.addedFallback": "Дополнительный профиль качества",
  "qualityProfiles.mainFallback": "Основной профиль качества",
  "qualityProfiles.wanted": "Требуется",
  "qualityProfiles.noFileYet": "Файла пока нет.",
  "qualityProfiles.moveAction": "Перенести в другой профиль качества",
  "qualityProfiles.import.asDownloaded": "Как при загрузке",
  "qualityProfiles.import.fileLabel": "Профиль качества для {{file}}",
  "qualityProfiles.library.addLabel": "Добавить профиль качества",
  "qualityProfiles.library.empty":
    "Дополнительных профилей качества нет. Тайтлы хранят файлы только для основного профиля качества.",
  "qualityProfiles.library.heading": "Дополнительные профили качества",
  "qualityProfiles.library.help":
    "Тайтлы этой библиотеки также хранят по файлу для каждого добавленного здесь профиля качества, рядом с основным в папке тайтла. Шаблон переименования должен содержать {quality_profile}.",
  "qualityProfiles.library.loadFailed":
    "Не удалось загрузить дополнительные профили качества.",
  "qualityProfiles.library.profileLabel": "Профиль качества",
  "qualityProfiles.library.remove": "Убрать {{name}}",
  "qualityProfiles.library.removeDescription":
    "Тайтлы перестанут искать {{name}}. Его разыскиваемые элементы и ожидающие релизы отменяются, а ещё идущая для него загрузка ждёт ручного импорта. Уже сохранённые для него файлы остаются на диске; ничего не удаляется. Если позже добавить его снова, эти файлы не будут снова к нему привязаны.",
  "qualityProfiles.library.removeTitle": "Убрать этот профиль качества?",
  "qualityProfiles.library.saveFailed":
    "Не удалось сохранить дополнительные профили качества.",
  "qualityProfiles.merge.blockedHeading":
    "Эти файлы относятся к профилю качества, который библиотека целевого тайтла не добавляет:",
  "qualityProfiles.merge.planItemBlocked":
    "Относится к профилю качества, который библиотека целевого тайтла не добавляет.",
  "qualityProfiles.merge.unnamedFile": "Файл без имени",
  "qualityProfiles.move.arrivedAsAdditional":
    "У этого профиля качества уже был основной файл, поэтому этот файл сохранён как дополнительный.",
  "qualityProfiles.move.confirm": "Перенести",
  "qualityProfiles.move.description":
    "Выберите, к какому профилю качества относится {{file}}. Файл будет переименован соответственно.",
  "qualityProfiles.move.destination": "Профиль качества",
  "qualityProfiles.move.done": "{{file}} теперь относится к {{name}}.",
  "qualityProfiles.move.failed": "Не удалось перенести файл.",
  "qualityProfiles.move.leftPrimary": "У {{name}} теперь нет основного файла.",
  "qualityProfiles.move.nothingDeleted":
    "Ничего не удаляется. Меняются только профиль качества и имя этого файла.",
  "qualityProfiles.move.title": "Перенести в другой профиль качества",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "У этого тайтла нет профиля качества {{name}}, или он отключён для этого тайтла.",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "У этого тайтла нет профиля качества {{name}}, или он отключён для этого тайтла.",
  "qualityProfiles.search.label": "Профиль качества для поиска",
  "qualityProfiles.title.heading": "Профили качества",
  "qualityProfiles.title.help":
    "Выберите, для каких добавленных профилей качества этот тайтл хранит файлы. Основной профиль качества действует всегда.",
  "qualityProfiles.title.keepFiles": "Хранить файлы для {{name}}",
  "qualityProfiles.title.offConfirm": "Перестать хранить",
  "qualityProfiles.title.offDescription":
    "Этот тайтл перестанет искать {{name}}. Его разыскиваемые элементы и ожидающие релизы для этого профиля отменяются, а ещё идущая для него загрузка ждёт ручного импорта. Уже сохранённые для него файлы остаются на диске; ничего не удаляется.",
  "qualityProfiles.title.offTitle": "Перестать хранить файлы для {{name}}?",
  "qualityProfiles.title.ownChoice": "Задано для этого тайтла",
  "qualityProfiles.title.saveFailed":
    "Не удалось сохранить выбор профиля качества.",
  "qualityProfiles.title.useLibrary": "Использовать настройку библиотеки",
  "rename.blocked.qualityProfileNamesUnavailable":
    "Не удалось прочитать названия профилей качества этого тайтла, поэтому его файлы сохраняют текущие имена.",
  "settings.renameFunctionQualityProfileTitle": "Профиль качества",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile} — это название добавленного профиля качества, к которому относится файл; для основного оно пустое, поэтому группа выпадает из имён основных файлов. Библиотекам с дополнительными профилями качества нужен этот токен.",
  "settings.renameTokenQualityProfile":
    "Профиль качества (только дополнительные профили)",
  "wanted.decision.heldForOtherProfile":
    "Удерживается для другого профиля качества",
  "notifications.title": "Уведомления",
  "notifications.titleWithCount": "Уведомления ({{count}})",
  "notifications.empty": "Пока ничего нет",
  "notifications.emptyHint": "Здесь появляются закрытые сообщения и задачи, переведённые в фоновый режим.",
  "notifications.background": "Выполняется в фоновом режиме",
  "notifications.recent": "Недавние",
  "notifications.clearAll": "Очистить всё",
  "transcoding.title": "Перекодирование",
  "transcoding.unavailable": "Перекодирование доступно, когда включены экспериментальные функции.",
  "transcoding.previewNotice": "Перекодирование находится в режиме предварительного просмотра. Эти настройки сохраняются, но пока ничто не преобразует и не удаляет файлы.",
  "transcoding.tab.settings": "Настройки",
  "transcoding.tab.profiles": "Профили",
  "transcoding.settings.addWindow": "Добавить окно",
  "transcoding.settings.allowedAlways": "Перекодирование сейчас разрешено.",
  "transcoding.settings.allowedUntil": "Перекодирование разрешено сейчас, до {{time}}.",
  "transcoding.settings.blockedOutsideWindow": "Сейчас перекодирование вне расписания.",
  "transcoding.settings.blockedPaused": "Перекодирование приостановлено.",
  "transcoding.settings.blockedUntil": "Перекодирование вне расписания до {{time}}.",
  "transcoding.settings.noWindows": "Окон нет: перекодирование разрешено в любое время.",
  "transcoding.settings.paused": "Приостановить перекодирование",
  "transcoding.settings.pausedHelp": "Выполняющиеся кодирования приостанавливаются, а ожидающие ждут, пока вы не выключите этот параметр.",
  "transcoding.settings.removeWindow": "Удалить окно",
  "transcoding.settings.saved": "Настройки перекодирования сохранены.",
  "transcoding.settings.schedule": "Расписание",
  "transcoding.settings.scheduleHelp": "Перекодирование выполняется только в этих окнах, по местному времени этого экземпляра.",
  "transcoding.settings.windowEnd": "Конец",
  "transcoding.settings.windowHelp": "Окно, конец которого не позже начала, переходит через полночь; одинаковые начало и конец означают весь день.",
  "transcoding.settings.windowStart": "Начало",
  "transcoding.profile.audio": "Аудио",
  "transcoding.profile.audioCopied": "Аудио копируется без изменений.",
  "transcoding.profile.deleteHelp": "Профиль перекодирования будет удалён. Это действие нельзя отменить.",
  "transcoding.profile.deleteTitle": "Удалить {{name}}?",
  "transcoding.profile.edit": "Изменить",
  "transcoding.profile.empty": "Профилей перекодирования пока нет.",
  "transcoding.profile.intro": "Профиль перекодирования задаёт, как преобразовать файл. Чтобы использовать его, выберите его в профиле качества.",
  "transcoding.profile.mkvNote": "Результаты кодирования записываются в файлы MKV.",
  "transcoding.profile.new": "Новый профиль",
  "transcoding.profile.notWholeNumber": "{{field}}: нужно целое число.",
  "transcoding.profile.saved": "Профиль перекодирования сохранён.",
  "transcoding.profile.video": "Видео",
  "transcoding.profile.videoCopied": "Видео копируется без изменений.",
  "transcoding.qualityProfile.help": "Преобразовывать файлы, полученные по этому профилю качества, с помощью профиля перекодирования.",
  "transcoding.qualityProfile.noProfiles": "Профилей перекодирования пока нет. Создайте профиль в разделе «Автоматизация», «Перекодирование».",
  "transcoding.qualityProfile.noTranscode": "Не перекодировать",
  "transcoding.qualityProfile.original": "Исходный файл",
  "transcoding.qualityProfile.profile": "Профиль перекодирования",
  "transcoding.qualityProfile.saved": "Выбор перекодирования сохранён.",
  "transcoding.original.KEEP": "Сохранить исходный",
  "transcoding.original.DELETE": "Удалить исходный",
  "transcoding.originalHelp.KEEP": "Исходный файл сохраняется после того, как его закодированная версия попадёт в библиотеку.",
  "transcoding.originalHelp.DELETE": "Как только закодированная версия попадёт в библиотеку, исходный файл удаляется.",
  "transcoding.mediaInfo.sectionSource": "Источник кодирования",
  "transcoding.mediaInfo.kind": "Создано",
  "transcoding.mediaInfo.kind.TRANSCODE": "Перекодирование в Scryer",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE": "Кодирование вне Scryer",
  "transcoding.mediaInfo.sourceFile": "Исходный файл",
  "transcoding.mediaInfo.quality": "Качество",
  "transcoding.field.audioAction": "Аудиодорожки",
  "transcoding.field.bitDepth": "Глубина цвета",
  "transcoding.field.bitratePerChannel": "Битрейт на канал",
  "transcoding.field.channels": "Каналы",
  "transcoding.field.effort": "Усилие",
  "transcoding.field.encoder": "Кодировщик",
  "transcoding.field.ffmpegAudio": "Настройки аудио ffmpeg",
  "transcoding.field.ffmpegVideo": "Настройки видео ffmpeg",
  "transcoding.field.format": "Формат",
  "transcoding.field.hardware": "Оборудование",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "Языки",
  "transcoding.field.level": "Уровень",
  "transcoding.field.lossless": "Аудио без потерь",
  "transcoding.field.quality": "Качество",
  "transcoding.field.qualityScale": "Качество (от 1 до 10)",
  "transcoding.field.rav1e": "Настройки rav1e",
  "transcoding.field.resolution": "Разрешение",
  "transcoding.help.effort": "Большее усилие даёт файл меньшего размера при том же качестве, но занимает больше времени.",
  "transcoding.help.expertBlank": "Оставьте поле пустым, чтобы использовать значение кодировщика по умолчанию.",
  "transcoding.help.qualityScale": "10 — наивысшее качество и самый большой файл.",
  "transcoding.help.resolution": "«Как в источнике» сохраняет исходный размер кадра.",
  "transcoding.help.simpleVideo": "На уровне «Простой» HDR обрабатывается автоматически, а глубину цвета, усилие и оборудование выбирает Scryer.",
  "transcoding.encoder.REMOTE_WORKER": "Удалённый обработчик",
  "transcoding.encoder.IN_SCRYER": "В Scryer",
  "transcoding.encoderHelp.REMOTE_WORKER": "Обработчик на другой машине кодирует через ffmpeg и использует аппаратные кодировщики, если они есть.",
  "transcoding.encoderHelp.IN_SCRYER": "Scryer сам кодирует в AV1 на машине, где он работает.",
  "transcoding.level.SIMPLE": "Простой",
  "transcoding.level.INTERMEDIATE": "Средний",
  "transcoding.level.EXPERT": "Эксперт",
  "transcoding.levelHelp.SIMPLE": "Выберите пресет качества, остальное выберет Scryer.",
  "transcoding.levelHelp.INTERMEDIATE": "Задайте качество от 1 до 10 и выберите HDR, глубину цвета, усилие и оборудование.",
  "transcoding.levelHelp.EXPERT": "Всё из уровня «Средний», плюс собственные настройки кодировщика.",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.resolution.SAME_AS_SOURCE": "Как в источнике",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "Высокое качество",
  "transcoding.qualityPreset.BALANCED": "Сбалансированное",
  "transcoding.qualityPreset.SMALL_FILE": "Меньший файл",
  "transcoding.hdr.AUTOMATIC": "Автоматически",
  "transcoding.hdr.TO_SDR": "Преобразовать в SDR",
  "transcoding.hdr.KEEP": "Сохранить HDR",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION": "Сохранить HDR, убрать Dolby Vision",
  "transcoding.bitDepth.TEN": "10 бит",
  "transcoding.bitDepth.EIGHT": "8 бит",
  "transcoding.bitDepth.SAME_AS_SOURCE": "Как в источнике",
  "transcoding.effort.SLOW": "Медленно (меньший файл)",
  "transcoding.effort.NORMAL": "Обычно",
  "transcoding.effort.FAST": "Быстро (больший файл)",
  "transcoding.hardware.PREFER_GPU": "Предпочитать GPU",
  "transcoding.hardware.GPU_ONLY": "Только GPU",
  "transcoding.hardware.CPU_ONLY": "Только CPU",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "Преобразовать каждую дорожку",
  "transcoding.audioAction.ADD_STEREO_TRACK": "Добавить стереодорожку",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "Стерео",
  "transcoding.audioChannels.SAME_AS_SOURCE": "Как в источнике",
  "transcoding.audioChannels.SURROUND_51": "Объёмный 5.1",
  "transcoding.lossless.KEEP": "Сохранить дорожки без потерь",
  "transcoding.lossless.CONVERT": "Преобразовать дорожки без потерь",
  "transcoding.audioLanguages.ALL": "Все языки",
  "transcoding.audioLanguages.ORIGINAL_AND_USER": "Оригинальный и предпочитаемые языки",
  "transcoding.rav1eTune.PSNR": "PSNR",
  "transcoding.rav1eTune.PSYCHOVISUAL": "Психовизуальная",
  "transcoding.expert.encoder": "Кодировщик",
  "transcoding.expert.crf": "CRF (постоянное качество)",
  "transcoding.expert.preset": "Пресет",
  "transcoding.expert.filmGrain": "Плёночное зерно",
  "transcoding.expert.tune": "Настройка",
  "transcoding.expert.keyframeInterval": "Интервал ключевых кадров",
  "transcoding.expert.pixelFormat": "Формат пикселей",
  "transcoding.expert.toneMap": "Тональная компрессия",
  "transcoding.expert.scaler": "Масштабатор",
  "transcoding.expert.encoderParams": "Параметры кодировщика",
  "transcoding.expert.extraArgs": "Дополнительные аргументы ffmpeg",
  "transcoding.expert.deinterlace": "Деинтерлейсинг",
  "transcoding.expert.bitrateKbps": "Битрейт (кбит/с)",
  "transcoding.expert.vbr": "Режим VBR",
  "transcoding.expert.frameDuration": "Длительность кадра",
  "transcoding.expert.application": "Тип применения",
  "transcoding.expert.downmix": "Понижающее микширование",
  "transcoding.expert.loudness": "Громкость",
  "transcoding.expert.trackRule": "Правило дорожек",
  "transcoding.expert.speed": "Скорость",
  "transcoding.expert.quantizer": "Квантователь",
  "transcoding.expert.tiles": "Тайлы",
  "transcoding.expert.minKeyframeInterval": "Минимальный интервал ключевых кадров",
  "transcoding.expert.maxKeyframeInterval": "Максимальный интервал ключевых кадров",
  "transcoding.expert.lowLatency": "Низкая задержка",
  "transcoding.expert.encoderDefault": "По умолчанию кодировщика",
  "transcoding.refusal.audioBitrateNotOffered": "Такой битрейт аудио недоступен.",
  "transcoding.refusal.expertSettingsForOtherEncoder": "Эти экспертные настройки относятся к другому кодировщику.",
  "transcoding.refusal.expertValueInvalid": "Значение {{field}} недопустимо.",
  "transcoding.refusal.formatNotOffered": "Этот формат недоступен для данного кодировщика.",
  "transcoding.refusal.hardwareNotOffered": "Такой выбор оборудования недоступен для данного кодировщика.",
  "transcoding.refusal.nameRequired": "Введите имя.",
  "transcoding.refusal.nameTooLong": "Имя слишком длинное.",
  "transcoding.refusal.nothingToConvert": "Включите видео или аудио: профиль должен что-то преобразовывать.",
  "transcoding.refusal.profileInUse": "Этот профиль перекодирования используется профилем качества. Сначала снимите этот выбор.",
  "transcoding.refusal.profileNameTaken": "Профиль перекодирования с таким именем уже существует.",
  "transcoding.refusal.profileNotFound": "Этот профиль перекодирования больше не существует.",
  "transcoding.refusal.qualityOutOfRange": "Качество должно быть от 1 до 10.",
  "transcoding.refusal.qualityProfileNotFound": "Этот профиль качества больше не существует.",
  "transcoding.refusal.qualityProfileNotSaved": "Сохраните этот профиль качества, прежде чем выбирать для него профиль перекодирования.",
  "transcoding.refusal.settingNotAtLevel": "{{field}}: недоступно на этом уровне.",
  "transcoding.refusal.settingRequired": "{{field}}: обязательный параметр.",
  "transcoding.refusal.tooManyWindows": "В расписании может быть не более {{max}} окон.",
  "transcoding.refusal.unnamedSetting": "Параметр",
  "transcoding.refusal.windowTimeInvalid": "У окна {{window}} недопустимое время начала или конца.",
  "transcoding.refusal.windowWithoutDays": "Для окна {{window}} не выбраны дни.",
  "transcoding.refusal.workerAlreadyRevoked": "Этот обработчик уже отозван.",
  "transcoding.refusal.workerLimitReached": "Можно зарегистрировать не более {{max}} обработчиков.",
  "transcoding.refusal.workerNameTaken": "Обработчик с таким именем уже существует.",
  "transcoding.refusal.workerNotFound": "Этот обработчик больше не существует.",
  "transcoding.health.scratchNotWritable": "Рабочая папка не прошла проверку записи.",
  "transcoding.health.scratchBelowFloor": "В рабочей папке меньше свободного места, чем нужно обработчику.",
  "transcoding.health.ffmpegMissing": "ffmpeg не найден.",
  "transcoding.health.noUsableEncoder": "ffmpeg обработчика не предлагает ни одного кодировщика, который может использовать Scryer.",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder": "Обработчик настроен только на аппаратное кодирование, но ни один аппаратный кодировщик не прошёл проверку.",
  "transcoding.health.clockSkew": "Часы обработчика расходятся с часами Scryer сильнее, чем допускает соединение.",
  "transcoding.health.sourceGuardUnavailable": "Обработчик не смог защитить чтение исходных файлов через ffmpeg, поэтому не принимает задания.",
  "transcoding.health.ffmpegTooOld": "ffmpeg {{release}} обработчика старше {{minimum}} — самой старой версии, которую использует Scryer, поэтому он не получает заданий.",
  "transcoding.health.ffmpegReleaseUnknown": "ffmpeg обработчика не сообщает номер версии. Scryer нужен ffmpeg {{minimum}} или новее, поэтому обработчик не получает заданий.",
  "transcoding.workers.title": "Обработчики",
  "transcoding.workers.help": "Обработчик — это машина, выполняющая кодирование ffmpeg для Scryer. Зарегистрируйте его здесь, затем передайте ему токен.",
  "transcoding.workers.empty": "Нет зарегистрированных обработчиков.",
  "transcoding.workers.register": "Зарегистрировать обработчик",
  "transcoding.workers.registerHelp": "Назовите обработчик. Затем Scryer один раз покажет токен для его подключения.",
  "transcoding.workers.tokenTitle": "Токен для {{name}}",
  "transcoding.workers.tokenHelp": "Передайте этот токен обработчику для подключения. Он показан только сейчас, действует один раз и истекает, если не использован.",
  "transcoding.workers.enrolmentHelp": "Передайте эту строку регистрации обработчику для подключения. В ней адрес связи Scryer, отпечаток его ключа и токен. Она показана только сейчас, действует один раз и истекает, если не использована.",
  "transcoding.workers.linkNotListening": "Связь с обработчиками не принимает подключения, поэтому показан только токен. Задайте SCRYER_TRANSCODE_LINK_BIND и SCRYER_TRANSCODE_LINK_ADDRESS и перезапустите Scryer, чтобы выдавать строки регистрации.",
  "transcoding.workers.connected": "Подключён",
  "transcoding.workers.disconnected": "Не подключён",
  "transcoding.workers.tokenExpires": "Токен истекает {{time}}",
  "transcoding.workers.lastSeen": "Последний раз на связи {{time}}",
  "transcoding.workers.busy": "Кодирует",
  "transcoding.workers.idle": "Простаивает",
  "transcoding.workers.takesNoJobs": "Не получает заданий",
  "transcoding.workers.rename": "Переименовать",
  "transcoding.workers.revoke": "Отозвать",
  "transcoding.workers.revokeTitle": "Отозвать {{name}}?",
  "transcoding.workers.revokeHelp": "Обработчик больше не сможет подключаться. Он останется в этом списке, пока вы его не удалите.",
  "transcoding.workers.removeTitle": "Удалить {{name}}?",
  "transcoding.workers.removeHelp": "Обработчик исчезнет из этого списка и больше не сможет подключаться.",
  "transcoding.workers.runtime": "Запуск",
  "transcoding.workers.runtime.CONTAINER": "Контейнер",
  "transcoding.workers.runtime.NATIVE": "Нативно",
  "transcoding.workers.runtime.UNKNOWN": "Неизвестно",
  "transcoding.workers.status.REVOKED": "Отозван",
  "transcoding.workers.status.AWAITING_ENROLMENT": "Ожидает подключения",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "Токен истёк",
  "transcoding.workers.status.NEVER_CONNECTED": "Подключён, ещё не выходил на связь",
  "transcoding.workers.status.SEEN": "На связи",
  "transcoding.workers.system": "Система",
  "transcoding.workers.cpu": "Процессор",
  "transcoding.workers.cpuWithThreads": "{{model}} (потоков: {{threads}})",
  "transcoding.workers.memory": "Память",
  "transcoding.workers.scratch": "Рабочее пространство",
  "transcoding.workers.scratchFreeOfTotal": "Свободно {{free}} из {{total}}",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegFound": "Найден",
  "transcoding.workers.ffmpegNotFound": "Не найден",
  "transcoding.workers.ffmpegNoRelease": "Без номера версии",
  "transcoding.workers.ffmpegSource.BUNDLED": "Поставляется с обработчиком",
  "transcoding.workers.ffmpegSource.OPERATOR": "Задан в настройках обработчика",
  "transcoding.workers.ffmpegSource.PATH": "Найден в системном пути",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Сборка Jellyfin",
  "transcoding.workers.ffmpegSource.UNKNOWN": "Источник неизвестен",
  "transcoding.workers.encoders": "Кодировщики",
  "transcoding.workers.hardwareEncoders": "Аппаратные кодировщики",
  "transcoding.workers.standing.current": "Актуальная версия",
  "transcoding.workers.standing.behind": "Доступно обновление: {{version}}",
  "transcoding.workers.standing.behindUnknown": "Доступно обновление",
  "transcoding.workers.standing.refused": "Слишком старая версия для подключения; обновите её",
  "transcoding.workers.standing.tooNew": "Слишком новая версия для этого Scryer; обновите Scryer",
  "transcoding.workers.standing.latestUnknown": "Последняя версия неизвестна",
  "transcoding.refusal.tooManyParkedJobs": "Не получает заданий: у обработчика слишком много отложенных заданий. Освободите их, чтобы он снова мог получать задания.",
  "transcoding.refusal.parkedAfterFailedPasses": "Не получает заданий: обработчик несколько раз подряд провалил проходы в разных заданиях. Он снова получит задания после следующей регистрации.",
  "transcoding.refusal.subtitleUnsupported": "В этом файле есть дорожка субтитров, которую перекодирование не может перенести: TTML, телетекст или формат, неизвестный Scryer.",
  "transcoding.notice.losesHdr10Plus": "При кодировании динамические метаданные HDR10+ источника теряются, остаётся только HDR10.",
  "transcoding.notice.losesEmbeddedCaptions": "При кодировании скрытые субтитры, встроенные в видео источника ({{standards}}), теряются.",
  "transcoding.notice.coverNotCarried": "Обложка источника в формате PNG не переносится в результат.",
  "transcoding.notice.interlacedSource": "Исходное видео чересстрочное ({{fieldOrder}}); при кодировании чересстрочность не устраняется.",
  "transcoding.notice.hdrColourIncomplete": "В HDR-источнике нет части описания цвета ({{missing}}); при кодировании записывается только то, что указано в источнике.",
  "transcoding.notice.hdrMasteringNotWritten": "Кодировщик {{encoder}} не получает для этого источника метаданные HDR о мастеринге и уровнях яркости.",
  "transcoding.refusal.parkedJobNotFound": "У обработчика больше нет этого отложенного задания.",
  "transcoding.workers.parkedBadge": "Отложенные задания: {{count}}",
  "transcoding.workers.parkedJobs": "Отложенные задания",
  "transcoding.workers.parkedTitle": "Отложенные задания на {{name}}",
  "transcoding.workers.parkedHelp": "Обработчик отложил эти задания, потому что раз за разом сбоил на них одинаково. Освободите задание, чтобы его можно было взять снова.",
  "transcoding.workers.parkedEmpty": "У этого обработчика нет отложенных заданий.",
  "transcoding.workers.parkedJob": "Задание",
  "transcoding.workers.parkedJobGone": "Задание, которого больше нет",
  "transcoding.workers.parkedRun": "Запуск",
  "transcoding.workers.parkedReason": "Причина",
  "transcoding.workers.parkedStrikes": "Сбоев подряд",
  "transcoding.workers.parkedAt": "Отложено",
  "transcoding.workers.parkedRelease": "Освободить",
  "transcoding.workers.parkedReleaseTitle": "Освободить это задание?",
  "transcoding.workers.parkedReleaseHelp": "Задание больше не числится за {{name}}, и обработчик может взять его снова.",
  "transcoding.workers.parkedReason.panicLoop": "Обработчик раз за разом аварийно завершался на нём с паникой.",
  "transcoding.workers.parkedReason.crashLoop": "Обработчик раз за разом падал на нём.",
  "transcoding.workers.parkedReason.unknown": "Причина, неизвестная этому Scryer.",
  "transcoding.workers.capabilities": "Возможности",
  "transcoding.capabilities.title": "Возможности {{name}}",
  "transcoding.capabilities.help": "Что ffmpeg и оборудование этого обработчика сообщили при последнем выходе на связь.",
  "transcoding.capabilities.none": "Этот обработчик ещё не сообщил свои возможности.",
  "transcoding.capabilities.unavailable": "Обработчик не смог прочитать эти списки ffmpeg: {{listings}}",
  "transcoding.capabilities.build": "Сборка ffmpeg",
  "transcoding.capabilities.licence": "Лицензия",
  "transcoding.capabilities.compiler": "Компилятор",
  "transcoding.capabilities.libraries": "Библиотеки",
  "transcoding.capabilities.libraryBuiltLinked": "собрана с {{built}}, работает с {{linked}}",
  "transcoding.capabilities.configuration": "Флаги configure ({{count}})",
  "transcoding.capabilities.videoEncoders": "Видеокодировщики",
  "transcoding.capabilities.videoEncodersEmpty": "В этом ffmpeg нет ни одного видеокодировщика, который использует Scryer.",
  "transcoding.capabilities.hardware": "Аппаратный",
  "transcoding.capabilities.software": "Программный",
  "transcoding.capabilities.bitDepths": "Битовая глубина",
  "transcoding.capabilities.pixelFormats": "Форматы пикселей",
  "transcoding.capabilities.profiles": "Профили",
  "transcoding.capabilities.hardwareDevices": "Типы устройств",
  "transcoding.capabilities.gpus": "GPU",
  "transcoding.capabilities.gpusEmpty": "GPU не найден.",
  "transcoding.capabilities.driver": "Драйвер",
  "transcoding.capabilities.families": "Семейства",
  "transcoding.capabilities.encodersPassed": "Прошедшие проверку кодировщики",
  "transcoding.capabilities.decodersPassed": "Прошедшие проверку декодеры",
  "transcoding.capabilities.probes": "Аппаратные проверки",
  "transcoding.capabilities.probesEmpty": "Аппаратные проверки не запускались.",
  "transcoding.capabilities.probePassed": "Пройдена",
  "transcoding.capabilities.probeFailed": "Не пройдена",
  "transcoding.capabilities.probeKind.ENCODE": "Кодирование",
  "transcoding.capabilities.probeKind.DECODE": "Декодирование",
  "transcoding.capabilities.probeFailure.DEVICE_MISSING": "Устройство не найдено",
  "transcoding.capabilities.probeFailure.SPAWN_FAILED": "Не удалось запустить ffmpeg",
  "transcoding.capabilities.probeFailure.EXITED_NON_ZERO": "ffmpeg завершился с ошибкой",
  "transcoding.capabilities.probeFailure.TIMEOUT": "Время истекло",
  "transcoding.capabilities.probeFailure.NO_OUTPUT": "ffmpeg ничего не выдал",
  "transcoding.capabilities.probeFailure.UNKNOWN": "Неизвестная причина",
  "transcoding.capabilities.hwaccels": "Методы аппаратного декодирования",
  "transcoding.capabilities.listings": "Списки ffmpeg",
  "transcoding.capabilities.decoders": "Декодеры ({{count}})",
  "transcoding.capabilities.encoders": "Кодировщики ({{count}})",
  "transcoding.capabilities.demuxers": "Демультиплексоры ({{count}})",
  "transcoding.capabilities.muxers": "Мультиплексоры ({{count}})",
  "transcoding.capabilities.filters": "Фильтры ({{count}})",
  "transcoding.capabilities.bitstreamFilters": "Фильтры битового потока ({{count}})",
  "transcoding.capabilities.inputProtocols": "Входные протоколы ({{count}})",
  "transcoding.capabilities.outputProtocols": "Выходные протоколы ({{count}})",
  "transcoding.capabilities.licence.LGPL21_OR_LATER": "LGPL 2.1 или новее",
  "transcoding.capabilities.licence.LGPL3_OR_LATER": "LGPL 3 или новее",
  "transcoding.capabilities.licence.GPL2_OR_LATER": "GPL 2 или новее",
  "transcoding.capabilities.licence.GPL3_OR_LATER": "GPL 3 или новее",
  "transcoding.capabilities.licence.NONFREE": "Несвободная: распространять нельзя",
  "transcoding.capabilities.listing.DECODERS": "Декодеры",
  "transcoding.capabilities.listing.ENCODERS": "Кодировщики",
  "transcoding.capabilities.listing.ENCODER_HELP": "Сведения о кодировщиках",
  "transcoding.capabilities.listing.HWACCELS": "Методы аппаратного декодирования",
  "transcoding.capabilities.listing.DEMUXERS": "Демультиплексоры",
  "transcoding.capabilities.listing.MUXERS": "Мультиплексоры",
  "transcoding.capabilities.listing.FILTERS": "Фильтры",
  "transcoding.capabilities.listing.BITSTREAM_FILTERS": "Фильтры битового потока",
  "transcoding.capabilities.listing.PROTOCOLS": "Протоколы",
  "transcoding.capabilities.listing.BUILD_CONF": "Конфигурация сборки",
  "transcoding.capabilities.listing.UNKNOWN": "Неизвестный список",
  "transcoding.capabilities.vendor.virtio": "Виртуальный GPU",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS": "Через этот прокси подключаются SSH-хосты перекодирования.",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS": "Через этот прокси подключаются включённые SSH-хосты перекодирования.",
  "error.proxyUsedByTranscodeSshHostsNamed": "SSH-хост перекодирования {{name}} подключается через этот прокси. Сначала выбери для него другой прокси или удали его.",
  "error.proxyUsedByEnabledTranscodeSshHostsNamed": "Включённый SSH-хост перекодирования {{name}} подключается через этот прокси. Сначала выключи его или выбери для него другой прокси.",
  "transcoding.refusal.mappingTooMany": "У обработчика или SSH-хоста может быть не больше {{max}} сопоставлений хранилища.",
  "transcoding.refusal.mappingPathRequired": "Сопоставление {{row}}, {{side}}: укажи путь.",
  "transcoding.refusal.mappingPathTooLong": "Сопоставление {{row}}, {{side}}: путь длиннее {{max}} символов.",
  "transcoding.refusal.mappingPathNotAbsolute": "Сопоставление {{row}}, {{side}}: укажи полный путь от корня диска или общей папки.",
  "transcoding.refusal.mappingPathInvalid": "Сопоставление {{row}}, {{side}}: этот путь нельзя сопоставить.",
  "transcoding.refusal.mappingDuplicate": "Сопоставление {{row}} сопоставляет путь Scryer, который уже сопоставлен другим сопоставлением.",
  "transcoding.refusal.sshHostNameTaken": "SSH-хост с таким именем уже существует.",
  "transcoding.refusal.sshHostNotFound": "Этого SSH-хоста больше нет.",
  "transcoding.refusal.sshHostLimitReached": "Можно добавить не больше {{max}} SSH-хостов.",
  "transcoding.refusal.sshHostProxyRequired": "Выбери прокси SSH-туннеля, через который подключаться к этому хосту.",
  "transcoding.refusal.sshHostProxyNotFound": "Этого прокси больше нет.",
  "transcoding.refusal.sshHostProxyNotSshTunnel": "К SSH-хосту подключаются через прокси SSH-туннеля. Выбери его.",
  "transcoding.refusal.sshHostProxyDisabled": "Включи прокси, прежде чем включать этот хост.",
  "transcoding.refusal.sshHostFfmpegPathInvalid": "Укажи имя программы, например ffmpeg, или полный путь длиной не больше {{max}} символов.",
  "transcoding.refusal.sshHostScratchDirRequired": "Укажи папку на хосте для результата кодирования.",
  "transcoding.refusal.sshHostScratchDirInvalid": "Рабочая папка должна быть полным путём на хосте длиной не больше {{max}} символов.",
  "transcoding.refusal.sshHostProxyUnusable": "В прокси этого хоста не хватает настройки, нужной Scryer для подключения. Проверь прокси.",
  "transcoding.refusal.sshHostKeyMismatch": "SSH-ключ хоста не совпадает с ключом, закреплённым в его прокси.",
  "transcoding.refusal.sshHostConnectFailed": "Scryer не удалось подключиться к хосту.",
  "transcoding.refusal.sshHostAuthFailed": "Хост не принял пользователя и ключ прокси.",
  "transcoding.refusal.sshHostExecRefused": "Хост отказался выполнить команду.",
  "transcoding.refusal.sshHostForwardRefused": "Хост отказался перенаправить порт.",
  "transcoding.refusal.sshHostChannelClosed": "Хост закрыл команду до её завершения.",
  "transcoding.refusal.sshHostConnectionLost": "Соединение с хостом потеряно.",
  "transcoding.refusal.sshHostFfmpegNotFound": "ffmpeg не найден по указанному пути.",
  "transcoding.refusal.sshHostFfmpegNotExecutable": "Путь к ffmpeg существует, но его нельзя запустить.",
  "transcoding.refusal.sshHostFfmpegExited": "ffmpeg завершился с кодом выхода {{status}}.",
  "transcoding.refusal.sshHostFfmpegSignalled": "ffmpeg остановлен сигналом {{signal}}.",
  "transcoding.refusal.sshHostFfmpegNoVersion": "ffmpeg не сообщил версию.",
  "transcoding.refusal.sshHostProbeOutputTooLarge": "Тестовая команда вывела больше {{max}} байт.",
  "transcoding.refusal.sshHostProbeTimedOut": "Тест не завершился за {{seconds}} с.",
  "transcoding.refusal.sshHostScratchDirMissing": "Рабочей папки на хосте нет.",
  "transcoding.refusal.sshHostScratchDirNotWritable": "Scryer не может записывать в рабочую папку на хосте.",
  "transcoding.refusal.sshHostScratchDirUnsafe": "Рабочая папка не должна содержать % или управляющие символы.",
  "transcoding.refusal.sshHostScratchDirUnverified": "Scryer не смог подтвердить, что может создавать файлы в рабочей папке на хосте.",
  "transcoding.refusal.sshHostFfmpegTooOld": "ffmpeg на хосте слишком старый для перекодирования, или его версию не удаётся прочитать.",
  "transcoding.refusal.sshHostShellUnsupported": "Оболочка входа на хосте не выполнила тестовую команду чисто. Это должна быть оболочка POSIX, чьи файлы запуска ничего не выводят.",
  "transcoding.refusal.sshHostOsUnsupported": "Перекодирование по SSH поддерживает только Linux и другие хосты POSIX. Хосты Windows пока не поддерживаются.",
  "transcoding.mappings.open": "Сопоставления хранилища",
  "transcoding.mappings.title": "Сопоставления хранилища для {{name}}",
  "transcoding.mappings.help": "Если на этой машине подключено медиахранилище Scryer, сопоставь каждую папку, как её видит Scryer, с той же папкой, как её видит эта машина. Тогда кодирование читает файл на месте, а не получает его через соединение.",
  "transcoding.mappings.checkHelp": "Перед использованием сопоставленного файла машина проверяет, что это тот же файл, что и у Scryer. Если он отличается или не читается, файл передаётся через соединение.",
  "transcoding.mappings.empty": "Сопоставлений хранилища нет. Файлы передаются через соединение.",
  "transcoding.mappings.add": "Добавить сопоставление",
  "transcoding.mappings.removeRow": "Удалить сопоставление {{row}}",
  "transcoding.mappings.scryerPath": "Путь в Scryer",
  "transcoding.mappings.hostPath": "Путь на этой машине",
  "transcoding.mappings.path": "Путь",
  "transcoding.sshHosts.title": "SSH-хосты",
  "transcoding.sshHosts.help": "Машина, к которой Scryer подключается через прокси SSH-туннеля, чтобы запускать на ней ffmpeg. Каждый хост, как и обработчик, выполняет одно кодирование за раз.",
  "transcoding.sshHosts.add": "Добавить SSH-хост",
  "transcoding.sshHosts.edit": "Изменить SSH-хост",
  "transcoding.sshHosts.empty": "SSH-хосты не добавлены.",
  "transcoding.sshHosts.noProxies": "К SSH-хосту подключаются через прокси SSH-туннеля, а он ещё не настроен.",
  "transcoding.sshHosts.openProxies": "Настроить прокси",
  "transcoding.sshHosts.enabledFor": "{{name}} включён",
  "transcoding.sshHosts.through": "Через {{proxy}}",
  "transcoding.sshHosts.proxyMissing": "прокси, которого больше нет",
  "transcoding.sshHosts.proxyMissingHelp": "Прокси, который использовал этот хост, больше не существует. Измени хост и выбери другой.",
  "transcoding.sshHosts.proxyOffHelp": "Прокси этого хоста выключен, поэтому хост не используется.",
  "transcoding.sshHosts.dialogHelp": "Scryer подключается с пользователем, ключом и закреплённым ключом хоста самого прокси.",
  "transcoding.sshHosts.proxy": "Прокси SSH-туннеля",
  "transcoding.sshHosts.proxyPlaceholder": "Выбери прокси",
  "transcoding.sshHosts.proxyOffOption": "{{name}} (выключен)",
  "transcoding.sshHosts.proxyHelp": "Показаны только прокси SSH-туннеля.",
  "transcoding.sshHosts.ffmpegPath": "Путь к ffmpeg",
  "transcoding.sshHosts.ffmpegPathHelp": "Имя программы из PATH хоста или полный путь. Оставь пустым для ffmpeg.",
  "transcoding.sshHosts.scratchDir": "Рабочая папка",
  "transcoding.sshHosts.scratchDirHelp": "Папка на хосте, куда кодирование записывает результат.",
  "transcoding.sshHosts.removeTitle": "Удалить {{name}}?",
  "transcoding.sshHosts.removeHelp": "Хост и его сопоставления хранилища исчезнут из этого списка. На самом хосте ничего не изменится.",
  "transcoding.sshHosts.test": "Проверить",
  "transcoding.sshHosts.capabilitiesHelp": "Что ffmpeg этого хоста сообщил при последней проверке: сборка, списки и параметры кодировщиков. Оборудование на SSH-хостах не проверяется.",
  "transcoding.sshHosts.neverTested": "Ещё не проверялся.",
  "transcoding.sshHosts.lastTestPassed": "Последняя проверка пройдена {{time}}: {{version}}",
  "transcoding.sshHosts.lastTestFailed": "Последняя проверка не пройдена {{time}}: {{problem}}",
  "transcoding.sshHosts.scratchNotChecked": "Рабочую папку не удалось проверить.",
};

export default ru;

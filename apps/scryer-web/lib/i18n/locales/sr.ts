import type { LocaleDictionary } from "../types";

const sr: LocaleDictionary = {
  "settings.defaultMonitorType": "Подразумевано праћење нових наслова",
  "settings.defaultMonitorTypeHelp":
    "Почетни избор при додавању или захтеву за наслов. Постојећи наслови и претплате на листе се не мењају.",
  "settings.libraryDefaultTitleTags": "Ознаке за нове наслове",
  "settings.libraryDefaultTitleTagsHelp":
    "Додају се сваком наслову додатом у ову библиотеку, ручно, са листе или одобравањем захтева. Наслови пронађени скенирањем библиотеке и наслови који су већ овде се не мењају.",
  "settings.oauthJellyfinCallbackCopied":
    "URL Jellyfin повратног позива је копиран.",
  "settings.oauthClientIdCopied": "OAuth ID клијента је копиран.",
  "status.copyFailedSelected":
    "Копирање није успело. Текст је изабран; притисните Ctrl+C или ⌘C.",
  "status.copyFailed":
    "Копирање није успело: прегледач је одбио приступ остави.",
  "pendingImports.conflict.returnToConflicts": "Назад на сукобе фасцикли",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "Ово преименовање фасцикле оставило би додатну датотеку филма ван фасцикле наслова. Задржите назив фасцикле или преместите наслов са његовим додатним датотекама пре преименовања.",
  "pendingImports.conflict.taskMissing":
    "Овај задатак разрешавања више није доступан. Проверите његове операције са локацијама у активности или затворите овај панел напретка.",
  "pendingImports.conflict.hideProgress": "Сакриј напредак",
  "pendingImports.conflict.showFiles": "Прикажи датотеке",
  "pendingImports.conflict.sampledFiles":
    "Приказан је само узорак путања; бројеви обухватају све датотеке.",
  "pendingImports.conflict.ownershipHelp":
    "Овај наслов већ поседује {{folder}}. Прегледајте „Усвоји све“ или „Задржи једну“ да бисте средили његове фасцикле, или користите „Исправи подударање“ ако ова фасцикла припада другом наслову.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "Изаберите сукобе фасцикли на чекању које треба разрешити.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "Изабрани сукоб више не постоји. Освежите страницу.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED":
    "Овај сукоб не може да се разреши на овај начин.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "Датотека или фасцикла у сукобу више не постоји. Вратите приступ или поново скенирајте библиотеку.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "Путања фасцикле у сукобу показује на датотеку уместо на фасциклу.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "Scryer нема дозволу да чита датотеку или фасциклу у сукобу.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "Датотека или фасцикла у сукобу није могла да се прочита. Проверите приступ складишту и освежите преглед.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "Преглед сукоба није могао да се припреми. Освежите преглед и проверите дневнике сервера ако и даље не успева.",
  "pendingImports.conflict.actionableCount":
    "Не може се разрешити, биће прескочено: {{failed}}.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "Фасцикла је ван дозвољених коренских фасцикли или јој се не може безбедно приступити.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "Власништво над фасциклом се променило. Освежите преглед.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "Недостају медији потребни за разрешавање овог сукоба.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "Датотеке или власништво над фасциклом су се променили. Освежите преглед пре примене.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "Потврдите наведена трајна брисања пре наставка.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "Датотека се променила након прегледа. Освежите преглед.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "Корпа за отпатке није доступна. Вратите приступ и покушајте поново.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "Фасцикла у сукобу садржи филм који наводи други наслов. Преместите сваки филм у сопствену фасциклу, а затим освежите преглед.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "Овај наслов је подељен на делове, па би задржавање једне датотеке уклонило остале. Уместо тога користите „Усвоји све“.",
  "pendingImports.conflict.select": "Изабери сукоб",
  "pendingImports.conflict.adoptAll": "Усвоји све",
  "pendingImports.conflict.keepOne": "Задржи једну",
  "pendingImports.conflict.title": "Разреши сукобе фасцикли",
  "pendingImports.conflict.policy": "Политика за медије",
  "pendingImports.conflict.leftovers": "Преостале датотеке",
  "pendingImports.conflict.preserveAll": "Сачувај све датотеке",
  "pendingImports.conflict.mediaOnly": "Сачувај само медијске датотеке",
  "pendingImports.conflict.preview": "Освежи преглед",
  "pendingImports.conflict.sampled":
    "Ово је узорак. Бројеви обухватају цео избор.",
  "pendingImports.conflict.titleColumn": "Наслов",
  "pendingImports.conflict.primary": "Главна датотека",
  "pendingImports.conflict.moveBytes": "За премештање",
  "pendingImports.conflict.recycleBytes": "За корпу",
  "pendingImports.conflict.leftoverFiles": "Преостале датотеке",
  "pendingImports.conflict.renamedFiles": "Преименовано: {{count}}",
  "pendingImports.conflict.filesBytes": "{{count}} датотека · {{bytes}}",
  "pendingImports.conflict.filesBytes.one": "{{count}} датотека · {{bytes}}",
  "pendingImports.conflict.filesBytes.few": "{{count}} датотеке · {{bytes}}",
  "pendingImports.conflict.apply": "Примени разрешење",
  "pendingImports.conflict.permanentTitle": "Трајно обрисати датотеке?",
  "pendingImports.conflict.permanentDescription":
    "Корпа за отпатке није подешена. Прегледане датотеке (број: {{count}}, {{bytes}}) биће трајно обрисане. Ово се не може опозвати.",
  "pendingImports.conflict.permanentConfirm": "Обриши трајно",
  "pendingImports.conflict.previewFailed":
    "Преглед ових сукоба није успео. Покушајте поново.",
  "pendingImports.conflict.applyFailed":
    "Разрешавање сукоба није могло да почне. Освежите преглед и покушајте поново.",
  "pendingImports.conflict.progress":
    "Решено {{settled}} од {{total}} сукоба; неуспешно {{failed}}.",
  "pendingImports.conflict.completed":
    "Разрешавање је завршено: решено {{settled}} од {{total}}; неуспешно {{failed}}.",
  "pendingImports.conflict.progressUnavailable":
    "Напредак привремено није доступан. Задатак у позадини може да се настави; проверите активност.",
  "pendingImports.conflict.operation": "Прикажи операцију {{id}}",
  "pendingImports.conflict.selectPage": "Изабери сукобе на овој страници",
  "pendingImports.conflict.selected": "Изабрано: {{count}}",
  "pendingImports.conflict.selectedConflicts":
    "Од тога сукоби фасцикли: {{count}}",
  "pendingImports.conflict.resolveSelected": "Разреши изабрано",
  "move.operationType.FOLDER_CONSOLIDATION": "Обједињавање фасцикли",
  "move.operationType.FOLDER_KEEP_ONE": "Задржи једну фасциклу",
  "settings.copyVerificationTitle": "Провера копирања",
  "settings.copyVerificationScope":
    "Важи за увоз из клијената за преузимање и за премештање библиотека и коренских фасцикли. Брзо је подразумевано. Изаберите „Потпуно“ када премештате са диска који планирате да обришете.",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "Медији нису могли да се провере, па не могу да замене постојећу датотеку у библиотеци.",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "Ова плејлиста или пратећа датотека захтева преглед јер може зависити од других датотека.",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "Медији нису могли да се прочитају. Проверите приступ извору и покушајте поново.",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "Структура медија је неисправна. Прегледајте изворну датотеку пре увоза.",
  "error.reason.MEDIA_PROBE_ENCRYPTED":
    "Медији су шифровани и нису могли да се провере.",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED":
    "Датотека је краћа него што њен контејнер наводи, па део недостаје. Увоз чека преглед.",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED_DETAIL":
    "Контејнер ({{structure}}) наводи {{declaredEnd}}, али датотека има {{fileLength}}, па недостаје {{missingBytes}}. Увоз чека преглед.",
  "media.extentStructure.matroskaSegment": "Matroska сегмент",
  "media.extentStructure.matroskaSeekEntry": "Matroska seek унос",
  "media.extentStructure.mp4TopLevelBox": "MP4 box највишег нивоа",
  "media.extentStructure.mp4SampleTable": "MP4 табела узорака",
  "media.extentStructure.riffSize": "Величина RIFF заглавља",
  "media.extentStructure.aviMovi": "AVI movi листа",
  "media.extentStructure.aviIndex": "AVI индекс",
  "media.extentStructure.unknown": "непозната структура",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "Ова датотека је означена као лоша за наслов, па није увезена.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "Лоше датотеке наслова нису могле да се провере, па увоз чека преглед.",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "Ово би заменило датотеку означену као лошу за наслов, па чека преглед.",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE":
    "Ова пријава не испуњава услове за изабрану радњу.",
  "error.reason.MEDIA_RECYCLE_FAILED": "Датотека није могла да се обрише.",
  "error.reason.MEDIA_DETAILS_TOO_LONG":
    "Детаљи су предугачки. Користите највише 4096 знакова.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "Опишите проблем када је разлог „Нешто друго“.",
  "error.reason.MEDIA_REASON_UNKNOWN": "Тај разлог пријаве није препознат.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "Ова датотека има друге чврсте везе, па њено брисање не би ослободило простор. Уместо тога је означите као лошу.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "Ова датотека је чврстом везом повезана са својом копијом у преузимањима. Обришите оба назива или откажите.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "Брисање пријављене датотеке није подржано на овој платформи. Уместо тога је означите као лошу.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "Ова ставка је датотека означена као лоша за свој наслов. Потврдите да бисте је вратили и уклонили ознаку.",
  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "Scryer не може да се повеже са мрежним пролазом за метаподатке јер системски сат одступа више од 5 минута. Синхронизујте системски сат и поново покрените Scryer.",
  "initialAuth.title": "Подесите приступ Scryer-у",
  "initialAuth.description":
    "Пре наставка изаберите да ли ова инстанца захтева пријаву.",
  "initialAuth.choose": "Како људи треба да приступају Scryer-у?",
  "initialAuth.passwordMode": "Захтевај администраторску лозинку",
  "initialAuth.noAuthMode": "Настави без аутентификације",
  "initialAuth.environment":
    "Ваше окружење за покретање ограничава доступни начин аутентификације.",
  "initialAuth.admin":
    "Поставите лозинку за admin. Користите најмање {{minLength}} знакова.",
  "initialAuth.password": "Нова лозинка",
  "initialAuth.confirm": "Потврдите лозинку",
  "initialAuth.mismatch": "Лозинке се не поклапају.",
  "initialAuth.acknowledge":
    "Разумем да свако ко може да приступи овој инстанци без аутентификације може да делује као администратор. Постојећа мрежна ограничења и даље важе.",
  "initialAuth.networkHeading": "Ко може да приступи Scryer-у?",
  "initialAuth.networkLocal": "Само овај рачунар",
  "initialAuth.networkLocalBody": "Доступно на localhost.",
  "initialAuth.networkOther":
    "Други рачунари могу да комуницирају са Scryer-ом",
  "initialAuth.networkOtherBody":
    "Други уређаји на вашој мрежи могу да приступе Scryer-у. Ступа на снагу након поновног покретања.",
  "initialAuth.networkContainer":
    "Мрежни приступ одређују портови које ваш контејнер објављује.",
  "initialAuth.networkEnvironment":
    "Ова инсталација фиксира адресу Scryer-а помоћу SCRYER_BIND.",
  "initialAuth.noAuthNetworkWarning":
    "Без аутентификације свако на вашој мрежи ко може да приступи Scryer-у добија пун администраторски приступ, а приступ без аутентификације са других рачунара је застарео. Ако други рачунари треба да користе Scryer, уместо тога изаберите „Захтевај администраторску лозинку“.",
  "initialAuth.restartTitle": "Поново покрени Scryer",
  "initialAuth.restartBody":
    "Подешавање је сачувано. Други рачунари могу да приступе Scryer-у након поновног покретања.",
  "initialAuth.restartNow": "Поново покрени сада",
  "initialAuth.restartLater": "Поново покрени касније",
  "initialAuth.restarting": "Scryer се поново покреће…",
  "initialAuth.restartUnreachable":
    "Scryer не одговара већ 45 секунди. Проверите излаз сервера, а затим поново учитајте ову страницу.",
  "initialAuth.code": "Код за подешавање",
  "initialAuth.codeHelp":
    "Једнократни код потражите у конзоли сервера или у излазу контејнера/сервиса. На десктопу отворите logs/console.log у фасцикли са подацима Scryer-а. Поновно покретање Scryer-а мења код.",
  "initialAuth.continue": "Сачувај лозинку и настави",
  "initialAuth.continueWithout": "Потврди рад без аутентификације и настави",
  "initialAuth.saving": "Чување…",
  "initialAuth.loadFailed":
    "Стање подешавања аутентификације није могло да се учита. Покушајте поново да бисте наставили.",
  "initialAuth.retry": "Покушај поново",
  "initialAuth.saveFailed":
    "Подешавање аутентификације није могло да се сачува.",
  "initialAuth.required": "Довршите подешавање аутентификације пре наставка.",
  "initialAuth.alreadyCompleted":
    "Подешавање аутентификације је већ довршено. Освежите да бисте наставили.",
  "initialAuth.replaceRequired":
    "Пријавите се привременом администраторском лозинком и замените је.",
  "initialAuth.invalidCode":
    "Унесите код за подешавање из конзоле сервера или, на десктопу, из logs/console.log у фасцикли са подацима Scryer-а.",
  "initialAuth.rateLimited":
    "Превише нетачних кодова за подешавање. Сачекајте један минут и покушајте поново.",
  "initialAuth.modeConflict":
    "Овај избор је у сукобу са окружењем за покретање или наведеном лозинком.",
  "initialAuth.acknowledgeRequired":
    "Потврдите да желите да наставите без аутентификације.",
  "initialAuth.sessionExpired":
    "Ова привремена сесија је истекла. Пријавите се поново да бисте наставили.",
  "initialAuth.replacementTitle": "Изаберите нову лозинку",
  "initialAuth.replacementDescription":
    "Пријава је користила привремену администраторску лозинку. Замените је другом лозинком коју знате само ви.",
  "initialAuth.showPasswords": "Прикажи лозинке",
  "initialAuth.signOut": "Одјави се",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED":
    "Спољни налог није могао да се повеже.",
  "error.reason.CATALOG_TAG_INVALID": "Ознака наслова није важећа.",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "Унесите IP адресу, на пример 127.0.0.1 или 192.168.1.20, без порта.",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "SCRYER_BIND поставља адресу Scryer-а на овој инсталацији, па се овде не може променити.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "Изаберите адресу или подразумевану вредност, не обоје.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer већ користи ово мрежно подешавање, па поновно покретање није потребно.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "Scryer овде не може сам себе поново да покрене. Поново га покрените на исти начин на који сте га покренули.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "Каталог профила одлагања није важећи.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "Политика поузданих проксија није важећа.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID":
    "Профил донирања није важећи.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_DELETE_UNSUPPORTED":
    "Овај клијент за преузимање не може да обрише датотеке преузимања.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_IN_USE":
    "Увоз још користи датотеке овог преузимања. Уклоните га без њих или покушајте касније.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_MAY_BE_LIBRARY_FILES":
    "Датотеке овог преузимања јесу или могу бити датотеке библиотеке, па се не могу обрисати заједно са њим.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "Дескриптор додатка није компатибилан са овим SDK-ом.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "Дескриптор додатка тражи неважеће дозволе за хостове.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "API кључеви нису подржани за WebSocket везе.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "За WebSocket приступ без аутентификације потребан је доказ Scryer веб клијента.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "Дозвољено име хоста није важеће. Унесите до 64 имена хостова без шеме, порта или путање.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "Ова листа не садржи име хоста које ова страница користи, па би чување закључало ову страницу. Прво додајте то име.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "Додајте поуздани прокси пре него што прихватите прослеђене адресе само од поузданих проксија.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "Scryer-у је приступљено преко имена хоста које није на листи дозвољених имена хостова.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "URL артефакта се разрешава у приватно или на други начин забрањено одредиште.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE":
    "Хост артефакта није могао да се разреши.",
  "error.reason.INDEXER_CATEGORY_MISMATCH":
    "Категорија индексера не одговара предмету издања.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING":
    "Scene титлови се још припремају",
  "importHistory.skipReason.ALREADY_IMPORTED": "Већ увезено",
  "importHistory.skipReason.DUPLICATE_FILE": "Дупликат датотеке",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED":
    "Блокирано правилом након преузимања",
  "importHistory.skipReason.POLICY_MISMATCH": "Не одговара политици увоза",
  "importHistory.skipReason.UNRESOLVED_IDENTITY":
    "Идентитет наслова није могао да се утврди",
  "importHistory.skipReason.UNPARSEABLE_EPISODE":
    "Епизода није могла да се препозна",
  "importHistory.skipReason.NO_VIDEO_FILES": "Нису пронађене видео датотеке",
  "importHistory.skipReason.UNWANTED_EXECUTABLES":
    "Преузимање садржи нежељене извршне датотеке",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS": "Преузимање је још у току",
  "importHistory.skipReason.SOURCE_CHANGED": "Извор се променио након прегледа",
  "importHistory.skipReason.SOURCE_UNAVAILABLE":
    "Извор привремено није доступан",
  "importHistory.skipReason.DISK_FULL": "Нема довољно простора на диску",
  "importHistory.skipReason.PERMISSION_DENIED": "Дозвола одбијена",
  "importHistory.skipReason.PASSWORD_REQUIRED": "Потребна је лозинка архиве",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "Потребан је алат за распакивање архива",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Истекло је време за распакивање архиве",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "Распакивање архиве је блокирано док не покушате поново",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT":
    "Фасцикла наслова захтева пажњу",
  "error.reason.LIST_SOURCE_RATE_LIMITED":
    "Провајдер листе је затражио мање захтева.",
  "error.reason.LIST_SOURCE_UNAVAILABLE": "Провајдер листе није доступан.",
  "error.reason.LIST_SOURCE_FAILED": "Провајдер није вратио читљиву листу.",
  "error.fallback.accountSecurityVerificationFailed":
    "Безбедносна провера налога није успела.",
  "error.fallback.connectedAppCouldNotBeRevoked":
    "Повезана апликација није могла да се опозове.",
  "error.fallback.connectedAppsCouldNotBeLoaded":
    "Повезане апликације нису могле да се учитају.",
  "error.fallback.connectionFailed": "Повезивање није успело",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "Повезивање је успело, али Prowlarr откривање није могло да почне",
  "error.fallback.connectionTestFailed": "Тест везе није успео",
  "error.fallback.embyConnectTestFailed": "Emby Connect тест није успео",
  "error.fallback.failedToCompleteSetup": "Подешавање није довршено",
  "error.fallback.failedToCreateLibrary": "Прављење библиотеке није успело",
  "error.fallback.failedToFinalizeImport": "Довршавање увоза није успело",
  "error.fallback.failedToLoadImportActivity":
    "Учитавање активности увоза није успело.",
  "error.fallback.failedToLoadImportProgress":
    "Учитавање напретка увоза није успело",
  "error.fallback.failedToLoadPreview": "Учитавање прегледа није успело",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "Учитавање стања Prowlarr откривања није успело",
  "error.fallback.failedToLoadQueue": "Учитавање реда чекања није успело.",
  "error.fallback.failedToLoadWarmupProgress":
    "Учитавање напретка загревања није успело",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "Поновно покретање Prowlarr откривања није успело",
  "error.fallback.failedToSave": "Чување није успело",
  "error.fallback.failedToUpdateFacetVisibility":
    "Ажурирање приказаних врста медија није успело.",
  "error.fallback.failedToUpdateSponsorPreference":
    "Ажурирање подешавања спонзорства није успело.",
  "error.fallback.importFailed": "Увоз није успео",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "Исход прављења није сигуран. Поново учитајте OAuth апликације пре новог покушаја.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "Овај OAuth захтев има неважећи клијент или URI за преусмеравање.",
  "error.fallback.unableToAuthorizeThisIntegration":
    "Није могуће овластити ову интеграцију.",
  "error.fallback.unableToCancelImport": "Није могуће отказати увоз.",
  "error.fallback.unableToCreateAPIKey": "Није могуће направити API кључ.",
  "error.fallback.unableToDeleteOAuthApplication":
    "Није могуће обрисати OAuth апликацију.",
  "error.fallback.unableToLoadAPIKeys": "Није могуће учитати API кључеве.",
  "error.fallback.unableToLoadOAuthApplications":
    "Није могуће учитати OAuth апликације.",
  "error.fallback.unableToRevokeAPIKey": "Није могуће опозвати API кључ.",
  "error.fallback.unableToSaveOAuthApplication":
    "Није могуће сачувати OAuth апликацију.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "Друга претрага је у току. Сачекајте да се заврши или је откажите пре покретања ове претраге.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "Петља преусмеравања артефакта за преузимање је исцрпљена.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "Артефакт за преузимање је премашио ограничење преусмеравања.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "Преусмеравање артефакта за преузимање је упало у петљу.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Преусмеравања артефакта за преузимање морају користити HTTP(S) или magnet URL адресе.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "Преузимање артефакта није подржано: није повезан разрешивач артефаката индексера.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "Аутоматској претрази је потребан наслов.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "Аутоматској претрази је потребан наслов и не може да изабере ставку из „Тражено“.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "Ограничење пропусног опсега мора бити нула или веће.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "Канонском слању преузимања потребан је ID преузимања.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED": "ID клијента је обавезан.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "Тестирање везе није подржано за овај тип клијента за преузимање.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "Локација преусмеравања артефакта за преузимање није важећа.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "Преусмеравању артефакта за преузимање недостаје локација.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "Издање нема артефакт за преузимање.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "URL за преузимање је разрешен, али резултат није NZB, magnet URI ни торент датотека.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "URL артефакта за преузимање није важећи.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "Клијент за преузимање нема важећи основни URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "Неважећи JSON конфигурације клијента за преузимање.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "Конфигурација клијента за преузимање није пронађена.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd-у је потребан API кључ или корисничко име и лозинка.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED":
    "Клијент за преузимање је искључен.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "Основни URL не може да се израчуна из конфигурације – хост је обавезан.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "Ставка клијента за преузимање није пронађена.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND":
    "Клијент за преузимање није пронађен.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "Ниједан клијент за преузимање није подешен за овај тип.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Овај тип клијента за преузимање није подржан.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Клијент за преузимање недостаје или је искључен.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "Мора се навести бар једно поље конфигурације клијента за преузимање.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "URL не сме да садржи уграђене акредитиве.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "URL мора да садржи хост.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "Неважећи URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "URL мора да користи http или https.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "HTTP преузимачу је потребна апсолутна путања фасцикле за преузимања.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "Фасцикла за преузимања није фасцикла.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "У фасциклу за преузимања не може да се уписује.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "HTTP преузимачу је потребна фасцикла за преузимања.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "Фасцикла за преузимања није доступна.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE":
    "Преузимање не може да се паузира.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE":
    "Преузимање не може да се настави.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "URL преузимања преко проксија не одговара додељеном пореклу индексера.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "Додељени прокси клијента за преузимање је искључен.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND":
    "Прокси за преузимање није пронађен.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "Изабрани клијент за преузимање више не испуњава услове. Освежите рутирање и покушајте поново.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "Извор преузимања мора бити NZB URL.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "За стављање преузимања у ред чекања потребан је податак о извору.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Слање преузимања није пронађено.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID":
    "Неважећа вредност епизоде.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Преусмеравања артефакта за преузимање морају користити HTTP(S) URL адресе.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "Ово преузимање је већ послато HTTP преузимачу.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND":
    "HTTP преузимање није пронађено.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "У ред чекања HTTP преузимача не може да се уписује.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "Ред чекања HTTP преузимача не може да се прегледа.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "Подешавање HTTP преузимача је ван дозвољеног опсега.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "Неподржана врста медија за претрагу по ID-ју.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "Потребан је извор артефакта индексера.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "Основни URL индексера није важећи.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "За освежавање могућности индексера потребан је његов основни URL.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "Освежавању могућности индексера није дат додељени прокси; захтев се неће послати директно.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "Подешавања индексера нису важећа.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND":
    "Конфигурација индексера није пронађена.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "Неважећи курсор грешака индексера.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "Мапирање индексера се променило; освежите рутирање и покушајте поново.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND": "Индексер није пронађен.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "Овај провајдер индексера није подржан.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "Прокси је искључен за овај индексер.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND":
    "Прокси индексера није пронађен.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "Индексер је вратио другу ставку; слање је одбијено.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "Индексер је вратио другу страницу; слање је одбијено.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "Рутирање индексера није доступно.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "Подешавања индексера су се променила током провере; поново учитајте и покушајте опет.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "Мора се навести бар једно поље конфигурације индексера.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "Магнет захтева торент протокол.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "Покретање претраге животног циклуса захтева прихваћену намеру потврде.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "Покретање претраге животног циклуса захтева унапред додељен ID извршавања посла.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Подударни наслов није пронађен.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "Подударне епизоде су паузиране или се већ преузимају. Наставите паузирано прибављање или сачекајте да се преузимање заврши.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "Рутирање не дозвољава ниједан укључени компатибилни клијент за преузимање.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "ID NZBGet посла није важећи.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "Подешавање KeepHistory у NZBGet-у је 0, па се завршена преузимања уклањају пре него што Scryer може да их увезе. У NZBGet-у поставите KeepHistory на најмање 1.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet не подржава овај потпис захтева.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "ID реда чекања NZBGet-а није важећи.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "Ова верзија NZBGet-а је превише стара. Scryer-у је потребан NZBGet 12.0 или новији.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "Разрешени NZB артефакт премашује ограничење величине.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "Садржај NZB преузимања је датотека; могу се припремити само обични, gzip, zlib или zstd NZB-ови.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "Компресовани NZB садржај није могао да се декомпресује.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "Садржај NZB преузимања не изгледа као XML.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "Коренски елемент садржаја NZB преузимања мора бити <nzb>.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED":
    "Декодирање NZB XML текста није успело.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "Садржај NZB преузимања има садржај ван коренског елемента.",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "Садржај NZB преузимања није важећи XML: неочекиван крај датотеке.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "Излазни назив није обичан назив датотеке.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "ID посла и нова лозинка су обавезни.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "Прибављање је паузирано за садржај који обухвата ово издање. Наставите га пре претраге.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "Прибављање је паузирано док је ова претрага чекала. Наставите га пре претраге.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr је одбио подешене акредитиве.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID":
    "Prowlarr конфигурација није важећа.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Родитељске Prowlarr конфигурације служе само за управљање; претражујте преко синхронизованих подређених индексера.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Ова верзија Prowlarr-а није подржана. Ажурирајте Prowlarr на 2.0 или новији.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND":
    "Конфигурација проксија није пронађена.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "Клијенту за преузимање је додељен прокси, али складиште проксија није повезано.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "Посао претраге за опоравак није пронађен.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "URL за преузимање издања није важећи.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED":
    "Неподржана ознака издања.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "Назив и извор издања су обавезни и морају бити ограничене дужине.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "Изабраном клијенту је потребан протокол издања.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE":
    "Величина издања не сме бити негативна.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "URL издања или листа ознака премашује ограничење уноса.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "URL издања мора да користи HTTP, HTTPS или важећи магнет.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED":
    "Нова лозинка је обавезна.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID":
    "Разрешени NZB бајтови нису важећи.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "Рутирани клијент за преузимање није пронађен.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd захтева API кључ или корисничко име и лозинку.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Ова тражена ставка није пронађена. Освежите страницу.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED":
    "Извршилац претраге је искључен.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "Извршилац претраге више не постоји.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE":
    "Извршилац претраге није доступан.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID":
    "Неважећа сачувана врста медија за претрагу.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED":
    "Врста медија за претрагу је обавезна.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED":
    "Неподржана врста медија за претрагу.",
  "error.reason.ACQUISITION_SEARCH_RUNNING":
    "Претрага за прибављање је већ у току.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "Неподржана верзија сачуване претраге.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID":
    "Сезона и епизода морају имати бројчане вредности.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED":
    "Сезона и епизода су обавезне.",
  "error.reason.ACQUISITION_SEASON_INVALID": "Сезона мора бити цео број.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "Предмет претраге пакета сезоне нема наслов или спољне ID-јеве за претрагу.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID": "Неважећа вредност сезоне.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "Профил донирања са овим називом већ постоји.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND":
    "Профил донирања није пронађен.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "Изабрана библиотека није доступна или није компатибилна са овом крајњом тачком.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "Изабрана сезона више не одговара овом наслову. Освежите наслов и покушајте поново.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "Предмет претраге филма серије нема наслов за претрагу.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE":
    "Садржај премашује ограничење величине за припрему.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "Овај наслов се премешта. Претрага је доступна када се премештање заврши.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "Наслов није пронађен.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Изабрани наслов није пронађен.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "Наслов нема назив ни спољне ID-јеве.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "Конфигурација додељеног транспортног проксија није важећа.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND":
    "Тражена ставка није пронађена.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID":
    "Неважећа сачувана врста тражене ставке.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Неважећи идентитет Weaver посла.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID": "Неважећи ID Weaver посла.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "Овај Weaver је превише стар за торенте. Ажурирајте Weaver да бисте га користили за торенте.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "API кључеви су ограничени на кориснике који управљају системским подешавањима.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "Развојне декларације API кључева морају имати јединствене ID-јеве за проналажење.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "Неважећа развојна декларација API кључа.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "ID за проналажење развојног API кључа се поклапа са кључем којим управља корисник.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "ID за проналажење развојног API кључа има другу тајну.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "Власник развојног API кључа не постоји.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "API кључевима из окружења управља SCRYER_DEV_API_KEYS.",
  "error.reason.API_KEY_EXPIRED_REVOKED": "API кључ је истекао или је опозван.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "Ознака API кључа не сме да садржи контролне знакове.",
  "error.reason.API_KEY_LABEL_REQUIRED": "Ознака API кључа је обавезна.",
  "error.reason.API_KEY_LABEL_TOO_LONG":
    "Ознака API кључа не сме бити дужа од 120 знакова.",
  "error.reason.API_KEY_OWNER_DISABLED": "Власник API кључа је онемогућен.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS":
    "Власник API кључа више не постоји.",
  "error.reason.API_KEY_VALUE_INVALID": "Неважећи API кључ.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Обавештење о ажурирању апликације није доступно.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "Постојећа резервна копија апликације неће бити преписана.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag не одговара тренутном обавештењу о ажурирању апликације.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag не сме бити празан.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion не одговара тренутном обавештењу о ажурирању апликације.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion мора бити строго новија од покренуте верзије.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion не сме бити празан.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "Ова инсталација не испуњава услове за надоградњу апликације.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "Неважећи хеш инсталатера.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "Нема довољно слободног простора за надоградњу апликације.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "Посао надоградње апликације је већ у току.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "Дневник надоградње апликације бележи неподржану фазу.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "Дневник надоградње апликације користи неподржану шему.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Нема доступног обавештења о ажурирању апликације.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "Покренута извршна датотека нема родитељску фасциклу.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "Извршавање надоградње апликације није пронађено.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "Ознака у манифесту надоградње не одговара expectedTag.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "Верзија у манифесту надоградње не одговара expectedVersion.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "Немате дозволу за ову радњу.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "Немате приступ овој библиотеци.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "Стављање додатне датотеке у ред чекања не може да замени постојеће медије.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "Стављање додатне датотеке у ред чекања још не подржава колекције.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "Стављање додатне датотеке у ред чекања захтева наслов или епизоду.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "Стављање додатне датотеке у ред чекања подржава само наслов или појединачну епизоду.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "Стављање додатне датотеке наслова у ред чекања подржава само филмове.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "Претрага најбољег издања није подржана за колекције.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND":
    "Унос у листи блокираних није пронађен.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "Промена врсте медија наслова није подржана јер наслови не могу да прелазе између библиотека.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "Мора се навести бар једно поље колекције.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED":
    "Индекс колекције је обавезан.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "Колекција није пронађена.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED": "Тип колекције је обавезан.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN": "Непознат тип колекције.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "Подешени профил квалитета недостаје у каталогу.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "Пре брисања датотека са диска потребна је потврда прегледа брисања.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "Преузимање за овај наслов је већ у реду чекања.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED":
    "Изабрани клијент за преузимање је искључен.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "Изабрани клијент за преузимање не постоји.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Изабрани клијент за преузимање не испуњава услове.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED":
    "Мора се навести бар једно поље епизоде.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER":
    "Епизоди недостаје број епизоде.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER":
    "Епизоди недостаје број сезоне.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "Епизода није пронађена.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "Претраге епизода захтевају сезону.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED": "Тип епизоде је обавезан.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Непознат тип епизоде.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "Постојеће преузимање више није безбедно заменити.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "Овај спољни ID је већ додељен другом наслову.",
  "error.reason.CATALOG_INDEXER_UNKNOWN":
    "Један од изабраних индексера је непознат.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "Интерактивна претрага издања није пронађена.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "Библиотека није пронађена.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "Ознака је наведена и за додавање и за уклањање; изаберите једно.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "Ово издање је магнет линк и нема датотеку за преузимање.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "Брисање ове медијске датотеке је већ у току.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND":
    "Медијска датотека није пронађена.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "Језик метаподатака мора бити један од eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces или rus.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "Минимална доступност мора бити announced, in_cinemas или released.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "Минимална доступност важи само за филмове.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "Истовремено се може преузети највише 50 издања.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND": "Ентитет филма није пронађен.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG није вратио метаподатке за овај филм.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Претраге филмова не могу да садрже сезону или епизоду.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "Филм нема канонску путању фасцикле.",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "Ово није дефинисана ознака; администратор мора да је дода у подешавањима пре него што може да се примени.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "Није подешен профил квалитета; изаберите глобални профил или профил категорије, библиотеке или наслова.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "Ово издање нема употребљив извор за преузимање.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "Преименовање на чекању упућује на ознаку наслова која више не постоји.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "Главна датотека филма може се поставити само за филмове, датотеке филмова серије или датотеке епизода.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "Наведите тачно једно: ID наслова или упит.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "Изаберите бар једно издање за преузимање.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Ово издање више није у резултатима претраге. Покрените претрагу поново.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "Издање нема протокол.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "Издање нема употребљив извор за преузимање.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "Величина издања не одговара потписаном кандидату.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId мора упућивати на коренску фасциклу библиотеке наслова.",
  "error.reason.CATALOG_ROOT_REQUIRED":
    "Библиотека наслова мора имати бар једну коренску фасциклу.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED": "Упит за претрагу је обавезан.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "Изабрана датотека је ван канонске фасцикле филма за овај наслов.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "Изабране датотеке издања премашују ограничење пакета за преузимање од 64 MiB.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "Филм серије не припада наслову.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND":
    "Веза филма серије није пронађена.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND": "Филм серије није пронађен.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED":
    "Мора се навести бар један филм серије.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Претраге филмова серије не могу да садрже сезону или епизоду.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "SMG ID мора бити позитиван број.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND":
    "SMG нема серију за овај наслов.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID":
    "Неважећи JSON снимка стања.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "Наслов у снимку стања недостаје или није једнозначан.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS":
    "Наслов из снимка стања више не постоји.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "Мора се навести бар једна ознака за додавање или уклањање.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "Наслови овог типа немају метаподатке серије.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "Наслов може имати највише 50 ознака; ова промена би му оставила више.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED":
    "Неподржана врста медија наслова.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED":
    "Мора се навести бар једно поље наслова.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED":
    "Идентитет наслова је обавезан.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "Назив наслова је обавезан.",
  "error.reason.CATALOG_TITLE_REQUIRED": "Мора се навести бар један наслов.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "Ознака наслова се променила док је његово преименовање чекало.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "Превише истовремених интерактивних претрага.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "TVDB ID мора бити број.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "Прелаз кандидата мора да наведе стања која очекује.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "Завршетак корака радње животног циклуса мора да садржи резултат покушаја.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "Правило животног циклуса већ има активног кандидата за наслов.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "Напредак низа животног циклуса прима највише 100 кандидата по страници.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "Покретање општег посла животног циклуса мора почети у стању покретања.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "Ознаци неуспелог низа животног циклуса недостаје ID неуспелог корака.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "Прихваћене потврде послова животног циклуса захтевају стварни ID извршавања посла.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "Чланство у низу животног циклуса је завршно до потврђеног неподударања.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "Прелаз потврде посла животног циклуса мора да наведе очекивана стања.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "Пројекција потврда низа животног циклуса прима највише 700 корака.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "Поновљени корак радње животног циклуса мора да повећа број покушаја.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "Ово правило животног циклуса има активне кандидате или историју радњи; уместо тога га искључите.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "Корак радње животног циклуса не одговара сачуваном идентитету низа.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "Преузимање корака радње животног циклуса мора да покрене ненегативан активни покушај.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "Ознака неуспелог низа животног циклуса не чува свој префикс корака.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "Преузимање корака радње животног циклуса има неважећи идентитет циља.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "Ознаци успешног низа животног циклуса недостају потпуни докази корака.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "Завршна ознака животног циклуса не одговара сачуваним доказима корака.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "Завршна ознака низа животног циклуса и завршно стање кандидата се не слажу.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "Завршна ознака низа животног циклуса има неважеће очекиване ID-јеве корака.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED":
    "Додатак више није инсталиран.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "Подешавања додатка захтевају инсталиран додатак.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "Опсег је обавезан за замену профила квалитета.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "Опсег је обавезан за листање профила квалитета.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "Копирани скупови правила морају бити обична корисничка правила.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "Скуп правила не припада траженом пакету.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "За брисање замене подешавања потребни су опсег и кључ подешавања.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Овај кључ подешавања постоји у више категорија.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "За читање подешавања потребни су опсег и кључ подешавања.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "За ажурирање подешавања потребни су опсег и кључ подешавања.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY":
    "Вредност подешавања не може бити празна.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Конфигурација провајдера титлова није пронађена.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "Мора се навести бар једно поље конфигурације провајдера титлова.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY": "Непознат кључ подешавања.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "Садржај blob-а у резервној копији није важећи base64.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "Садржају blob-а у резервној копији недостају base64 бајтови.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "Ред резервне копије садржи неподржану PostgreSQL bytea вредност.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "Враћена база података није прошла проверу страних кључева.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "Ред резервне копије садржи цео број ван SQLite i64 опсега.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "Ред резервне копије садржи неподржану бројчану вредност.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "Реду резервне копије недостаје обавезна колона.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "Ред резервне копије садржи null у обавезној колони.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED":
    "Увоз реда резервне копије није успео.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID": "Неважећи ред резервне копије.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT":
    "Ред резервне копије мора бити објекат.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE":
    "Читање реда резервне копије није успело.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING":
    "Недостаје садржај табеле резервне копије.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "Скуп табела резервне копије не одговара тренутном каталогу за враћање.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "Ред резервне копије садржи празну обавезну временску ознаку.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "Провера миграција базе података није успела; постоје миграције на чекању.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "Враћање из припремљене фасцикле резервне копије подржано је само за PostgreSQL.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE не садржи лозинку.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "Читање SCRYER_DB_PASSWORD_FILE није успело.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "URL PostgreSQL складишта мора да садржи назив базе података.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "URL PostgreSQL складишта мора да садржи хост.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "Постављање PostgreSQL лозинке у URL складишта није успело.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "PostgreSQL складиште захтева SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE или лозинку у URL-у.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "URL PostgreSQL складишта мора да садржи изричит sslmode.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "PostgreSQL SSL режим није подржан.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "Постављање PostgreSQL корисничког имена у URL складишта није успело.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "PostgreSQL складиште захтева SCRYER_DB_USER или корисничко име у URL-у.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "Кодирање садржаја враћеног догађаја домена није успело.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "Сажимање враћеног објашњења издања није успело.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "Кодирање враћеног објашњења издања није успело.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "Постојеће враћено објашњење издања кодирано је као null.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID":
    "Враћена вредност садржи неважећи JSON.",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "Обавезна враћена вредност је null.",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "Број редова враћене табеле не одговара резервној копији.",
  "error.reason.DATASTORE_URL_INVALID": "Неважећи SCRYER_DB_URL.",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "URL складишта мора да користи SQLite или PostgreSQL.",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "Тип промене контекста откривања није подржан.",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND":
    "Истакнута ставка почетне странице откривања није пронађена.",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "Инкрементално поновно учитавање откривања обухвата више од 250 промењених предмета, што је изнад SMG ограничења.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "Промена откривања на чекању има неважећи JSON претходног предмета.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "Промена откривања на чекању има неважећи сирови JSON предмета.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "Промени откривања на чекању недостаје сирови JSON предмета.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "Промени откривања на чекању недостаје кључ предмета.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "Поновном подударању откривања на чекању недостаје кључ претходног предмета.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "Уклањању откривања на чекању недостаје кључ предмета.",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Неважећи JSON конфигурације клијента за преузимање.",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Неважећи JSON конфигурације клијента за преузимање.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "Сачувана мапирања удаљених путања нису важећа.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "Ред мапирања удаљене путање понавља удаљену путању која је већ мапирана.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "Сваки ред мапирања удаљене путање мора да користи формат REMOTE => LOCAL.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "Локална путања мапирања удаљене путање мора бити апсолутна.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "Удаљена путања мапирања не сме да се завршава размаком.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "Удаљена путања мапирања не сме да почиње размаком.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "Реду мапирања удаљене путање недостаје локална путања.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "Реду мапирања удаљене путање недостаје удаљена путања.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "Овај додатак нема инсталацију у току.",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "Епизода није пронађена.",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED":
    "Немате приступ овој библиотеци.",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "Спољни налог је већ повезан са другим идентитетом провајдера.",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "Овај налог је већ повезан са другим корисником.",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "Верзија API-ја спољне апликације није подржана.",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "Није могуће утврдити верзију спољне апликације.",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "Спољна апликација није пријавила верзију API-ја.",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST": "Изворни URL има неважећи хост.",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "Сесија увоза више не постоји. Повежите се поново.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "Изворни URL припада другој апликацији.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID": "Изворни URL није важећи.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "Изворни URL не сме да садржи упит ни фрагмент.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "Изворна апликација није доступна. Проверите URL и да ли апликација ради.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "Изворна апликација је одбила API кључ.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "Превише захтева изворној апликацији. Покушајте ускоро поново.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "Изворна апликација не нуди очекивани API. Проверите URL и његову основну путању.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "Изворна апликација је вратила одговор који Scryer не може да прочита.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "Изворна апликација је вратила више података него што Scryer прихвата.",
  "error.reason.RULE_IMPORT_INVALID_REQUEST":
    "Овај захтев за увоз правила није важећи.",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "Овај увоз је већ покренут са другим извором. Покрените нови увоз.",
  "error.reason.RULE_IMPORT_NOT_OWNED":
    "Овај увоз правила не постоји или припада другом кориснику.",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "У току је превише увоза правила. Сачекајте да се један заврши.",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED":
    "За овај извор потребан је API кључ.",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer још не може да претвори правила из овог извора.",
  "error.reason.RULE_IMPORT_FETCH_FAILED":
    "Правила из изворне апликације нису могла да се прочитају.",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "Извор има више правила него што један увоз прихвата.",
  "error.reason.RULE_IMPORT_INTERRUPTED":
    "Увоз правила је прекинут пре завршетка.",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS":
    "Правило са овим називом већ постоји, па је прескочено.",
  "error.reason.RULE_IMPORT_ITEM_FAILED": "Ово правило није могло да се увезе.",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "Неки профили квалитета нису могли да се прочитају из извора.",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "Извор упућује на више повезаних апликација него што један увоз чита.",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "Овај прилагођени формат користи услове које Scryer не може да претвори, па ниједно правило није сачувано.",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "Овај прилагођени формат није могао да се прочита, па ниједно правило није сачувано.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "Профили квалитета различито бодују овај формат и Scryer неке од њих не може да упари са једним Scryer профилом квалитета. Правило има 0 бодова док га не прегледате.",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer није могао да припреми увоз из сопствених подешавања. Ниједно правило није сачувано.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "Бодови прате Scryer профил квалитета са истим називом.",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "Сваки профил квалитета даје овом формату 0 бодова, па правило има 0 бодова.",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "Ова група правила није могла да се преведе, па је сачувана као почетно правило које треба ручно довршити.",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr је вратио више података него што један увоз чита.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "Групе правила из Maintainerr-а нису могле да се прочитају.",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "Каталог правила из Maintainerr-а није могао да се прочита.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "Maintainerr има више група правила него што један увоз прихвата.",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "Sonarr или Radarr профили квалитета које је вратио Maintainerr нису могли да се прочитају.",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "Ова верзија спољне апликације није подржана; потребна је новија главна верзија.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "Коренска фасцикла библиотеке не може да се присвоји као фасцикла наслова.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "Фасцикла не може да се упореди са фасциклом која припада другом наслову.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "Фасцикла која припада другом наслову не може да се прегледа.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "Фасцикла наслова не може да се прегледа.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "Фасцикла наслова не може да се утврди.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "Фасцикла већ припада другом наслову.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "Забележена фасцикла наслова је коренска фасцикла библиотеке, а не фасцикла наслова; прво исправите фасциклу наслова.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "Фасцикла се преклапа са фасциклом која припада другом наслову.",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "Фасцикла наслова ван коренских фасцикли библиотеке не може да се присвоји.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "Одредиште враћања из корпе преклапа се са фасциклом другог наслова; датотеке у корпи су сачуване.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "Путања враћања из корпе је ван тренутне фасцикле наслова; разрешите промену фасцикле пре враћања.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "Овај наслов већ поседује другу фасциклу.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "Фасцикла наслова се променила током чувања. Поново учитајте и покушајте опет.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "Фасцикла наслова мора бити апсолутна путања без преласка у родитељску фасциклу.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "Диск или волумен фасцикле наслова недостаје.",
  "error.missingDriveNamed":
    "Фасцикла наслова {{titleFolder}} није доступна: недостаје диск или волумен {{missingDrive}}.",
  "error.weaverVersionUnsupportedNamed":
    "Торентима је потребан Weaver {{requiredVersion}} или новији; овај Weaver пријављује верзију {{reportedVersion}}.",
  "error.unprovenLinkLeftBehindNamed":
    "Није могло да се докаже да је веза направљена на одредишту извор, а није могла ни да се уклони, па је и даље на {{leftBehindPath}}. Извор је сачуван; проверите ту путању пре новог покушаја.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "Путања фасцикле наслова је обавезна.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "Подешена коренска фасцикла медија је празна.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "Подешена коренска фасцикла медија није фасцикла.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "Подешена коренска фасцикла медија је симболичка веза.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "Подешена коренска фасцикла медија није доступна.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "Подешена коренска фасцикла медија не може да се чита.",
  "error.reason.HTTP_API_EXPLORER_DISABLED": "API истраживач је искључен.",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE":
    "Дуплирани режим приступа API истраживачу.",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID":
    "Неважећи режим приступа API истраживачу.",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "Сесија API истраживача се променила.",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "API истраживач захтева веб сесију.",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID":
    "Неважеће заглавље овлашћења.",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND":
    "Пакет резервне копије није пронађен.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "Овлашћење за преузимање резервне копије није важеће.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "Потребно је овлашћење за преузимање резервне копије.",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID":
    "Неважећи назив датотеке резервне копије.",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND":
    "Метаподаци резервне копије нису пронађени.",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "Тикет за преузимање резервне копије у упиту није прихваћен.",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID":
    "Неважећи захтев за преузимање издања.",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "Почетни подаци подразумеваног администратора су се променили током покретања.",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "API кључем са овим ID-јем за проналажење не управља окружење.",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Сесија аутентификације је поништена.",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED": "Emby налог је онемогућен.",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "Emby администратор не може да излиста API кључеве.",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID":
    "Неважећи идентификатор Emby аватара.",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID":
    "Основни URL Emby-ја није важећи.",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "Основни URL Emby-ја не сме да садржи делове путање.",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "Основни URL Emby-ја мора бити апсолутни HTTP(S) URL без акредитива, упита или фрагмента.",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Неважећи Emby Connect акредитиви.",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "Emby Connect налог не може да приступи подешеном серверу.",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Пријава на Emby Connect није успела.",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID": "Неважећи Emby акредитиви.",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID":
    "Emby акредитив није важећи.",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID":
    "URL Emby крајње тачке није важећи.",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "Emby налог мора бити локални администратор.",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "Идентитет Emby сервера не одговара сачуваној вези.",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "Наведени URL није Emby сервер.",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "Emby API кључ није важећи или не може да излиста кориснике.",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "Провера Emby корисника није успела.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "Идентитет спољног налога мора бити присутан при присвајању.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Спољни налог није пронађен.",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "Jellyfin налог мора бити администратор да би направио Scryer API кључ.",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Неважећи Jellyfin администраторски акредитиви.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "Jellyfin администраторски токен не може да излиста API кључеве.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "Jellyfin API кључ није доступан.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "URL Jellyfin API кључа није важећи.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "Jellyfin API кључ није важећи или нема приступ листи корисника.",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "URL Jellyfin аутентификације није важећи.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID":
    "Основни URL Jellyfin-а није важећи.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "Основни URL Jellyfin везе не сме да садржи упит ни фрагмент.",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Неважећи Jellyfin акредитиви.",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "Наведени URL се није представио као Jellyfin сервер.",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "URL системских информација Jellyfin-а није важећи.",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "URL корисника Jellyfin-а није важећи.",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID":
    "ID Jellyfin корисника није важећи.",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "Jellyfin API кључ није важећи или не може да излиста кориснике.",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "URL Jellyfin корисника није важећи.",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Провера Jellyfin корисника није успела.",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "Последњи доступни начин пријаве не може да се уклони.",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "Изазов за проверу пријаве није пронађен.",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "Основни URL медијског сервера није важећи.",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "Освежавање медијског сервера захтева API кључ.",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "Скенирање каталога медијског сервера захтева API кључ.",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "Читању сигнала медијског сервера потребан је ID корисника провајдера.",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth клијент је онемогућен или није доступан.",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND":
    "OAuth одобрење није пронађено.",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "Сесија брисања приступног кључа више није актуелна.",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "Сесија регистрације приступног кључа више није актуелна.",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED":
    "Промена лозинке више није потребна.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID":
    "Неважећи Plex токен за аутентификацију.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED":
    "Plex токен за аутентификацију је обавезан.",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "Plex освежавање захтева изабрани сервер.",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "Скенирање Plex каталога захтева изабрани сервер.",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "Plex налог нема приступ подешеном серверу.",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "Plex токен није важећи или не може да излиста кориснике.",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "Сесија замене кодова за опоравак више није актуелна.",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND":
    "TOTP изазов није пронађен.",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND":
    "TOTP акредитив није пронађен.",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "Сесија искључивања TOTP-а више није актуелна.",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "Сесија регистрације TOTP-а више није актуелна.",
  "error.reason.IDENTITY_USER_NOT_FOUND": "Корисник није пронађен.",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND":
    "Подешавања корисничког интерфејса нису пронађена.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "WebAuthn изазов није пронађен.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "WebAuthn акредитив није пронађен.",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "Активни ток увоза није пронађен.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "Премашено је ограничење фасцикли или дубине при откривању архива.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "Премашено је ограничење ставки при откривању архива.",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "Ставка архиве излази ван фасцикле за распакивање.",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "Архиве преузимања се распакују; увоз их чека.",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "Фасцикла за распакивање преузимања садржи нешто што Scryer није направио за њу; остављено је на месту. Испразните је, па поново покушајте увоз.",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "Ранији покушај распакивања архива преузимања није успео; следећи покушај још није на реду.",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "Распакивање архива преузимања није успело; увоз ће покушати поново касније.",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Распакивање архива преузимања трајало је предуго; увоз ће покушати поново касније.",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "Распакивање архива преузимања није успело ни у једном покушају; поново покрените увоз да бисте пробали опет.",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "Распакивање архива преузимања је раније блокирано; поново покрените увоз да бисте пробали опет.",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "Преузето, али датотека није боља од оне која је већ у библиотеци. Блокирано на свим индексерима да се не би поново преузимало.",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "Распакивање архиве захтева утврђено одредиште увоза пре припреме излаза.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "Архива садржи архиве угнежђене дубље од 2 нивоа.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "Архива садржи више од 16 угнежђених архива.",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "Архива одговара наслову, али њене распаковане датотеке нису могле да се преместе на одредиште наслова без копирања.",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "Излазна фасцикла архиве није унутар радног простора за припрему.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "Додатак за архиве не подржава распакивање овог формата архиве.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "Излаз манифеста додатка за архиве није обична датотека.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "Манифест додатка за архиве наводи другачију величину распаковане датотеке.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "Излаз додатка за архиве садржи симболичку везу.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "Излаз додатка за архиве садржи превише фасцикли.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "Излаз додатка за архиве садржи превише ставки.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "Излаз додатка за архиве садржи превише датотека.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "Излаз додатка за архиве премашује ограничење од 2 TiB.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "Излаз додатка за архиве није обична датотека.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "Излаз додатка за архиве је превелик.",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "Архива одговара наслову, али није могла поново да се распакује на одредишту наслова.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "Извор архиве се налази унутар сопственог излаза распакивања.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "Метаподаци извора архиве излазе ван изворне фасцикле.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "Метаподаци извора архиве премашују ограничење ставки.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "Метаподаци извора архиве морају да означавају обичну датотеку.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "Извор архиве није обична фасцикла.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "Извор архиве не сме бити симболичка веза.",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "Излазна фасцикла за припрему архиве није празна.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Резултати провере увоза из Sonarr-а или Radarr-а више нису доступни. Покрените проверу поново.",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "Увоз се променио док је тражен поновни покушај; освежите његову историју.",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "Забележено чишћење нема важећу припадност рутирању.",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "Локатор чишћења је поново искоришћен или идентитет није једнозначан.",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID":
    "Забележено стање чишћења није важеће.",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "Излазна коренска фасцикла клијента за преузимање неће бити обрисана.",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "Садржај клијента за преузимање неће бити обрисан јер се преклапа са подешеном коренском фасциклом библиотеке.",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "Клијент не пријављује завршено преузимање; поновни покушај увоза не може поново да покрене неуспело или активно преузимање.",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "ID посла у клијенту сада припада другом преузимању; за задржане датотеке користите ручни увоз.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "Титл који је пријавио клијент није обична датотека.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "Титл који је пријавио клијент је reparse тачка.",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "Клијент је вратио други идентитет преузимања; освежите и покушајте поново.",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "Завршено преузимање још није уочено; ослободите поново када буде.",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "Завршени извор нема поуздан идентитет преузимања; користите ручни увоз.",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "Копија је задржана на одредишту јер извор више не садржи датотеку.",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "Није могло да се утврди да ли је постојеће одредиште сама изворна датотека. Ништа није уклоњено. Ако је приказана задржана путања, извор је тамо уместо под сопственим називом.",
  "error.reason.IMPORT_DESTINATION_CONTENT_DIFFERS":
    "Датотека коју овај увоз није поставио већ носи име одредишта, а њен садржај се разликује од садржаја извора. Обе датотеке су задржане.",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "Постојеће одредиште је сама изворна датотека, па би уклањање извора уклонило једину копију. Ништа није уклоњено.",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "На одредишту се већ налази датотека коју овај увоз није поставио. Ништа тамо није замењено.",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "Циљеви увоза диска морају тачно одговарати његовим изричитим мапирањима епизода.",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "Избор диска не може да садржи засебну епизоду или филм серије као циљ.",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "Неважећи избор диска или је премашено ограничење мапирања.",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "Наслови на диску захтевају различита, изричита мапирања на појединачне епизоде.",
  "error.reason.IMPORT_DISK_FULL":
    "Нема довољно простора на диску за увоз датотеке.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED":
    "Ово преузимање се већ увози.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "Преузимање је већ решено; освежите његову историју.",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "Ово преузимање чека усклађивање поновног покушаја увоза.",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "Преузимање је заузето или се увоз променио; освежите и покушајте поново.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Завршено преузимање у клијенту за преузимање није доступно за чишћење садржаја.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "Конфигурација клијента за преузимање више не одговара овом извору; користите ручни увоз.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND":
    "Клијент за преузимање није пронађен.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "Мапирање путање клијента за преузимање има неупотребљиву локалну коренску фасциклу.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "Контролна тачка чишћења садржаја клијента за преузимање није фасцикла.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "Чишћење садржаја клијента за преузимање захтева подешен ID клијента.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "Путања садржаја клијента за преузимање мора бити апсолутна.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "Путања садржаја клијента за преузимање није датотека, фасцикла ни симболичка веза.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "Путања садржаја клијента за преузимање је ван излазне коренске фасцикле клијента.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "Путања садржаја клијента за преузимање пролази кроз симболичку везу.",
  "error.reason.IMPORT_DOWNLOAD_FAILED":
    "Преузимање није успело; поново покрените преузимање пре увоза.",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "Преузимање садржи више од 256 скупова архива.",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "Ово преузимање још нема стабилан идентитет; његови извори остају задржани.",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "Увоз овог преузимања нема наслов према коме би одобрио ослобађање.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "Фасцикла садржаја преузимања више није стварна фасцикла.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "Фасцикла садржаја преузимања има превише ставки да би се безбедно пописала.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "Ставка пописа садржаја преузимања није безбедна релативна путања.",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "Тренутно стање преузимања у клијенту није могло да се утврди; покушајте поново када његова историја буде доступна.",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "Ово преузимање се још увози; ослободите његове изворе када се то заврши.",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "Немате приступ ниједној библиотеци.",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED":
    "Епизода није могла да се учита.",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "Епизода није пронађена.",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "Дискови са епизодама захтевају мапирања наслова за репродукцију; дискови са филмовима не могу да мапирају епизоде.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "Подешавање спољног увоза наводи исту ставку више пута.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "Дуплирани instanceId у подешавању спољног увоза.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "Нацрт тајне подешавања спољног увоза не може бити празан; уместо тога обришите нацрт.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "Тајна подешавања спољног увоза је предугачка.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "Тајна подешавања спољног увоза не може бити празна.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "Подешавање спољног увоза подржава највише 500 замена сваке врсте.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "Подешавање спољног увоза подржава највише 25 API кључева инстанци.",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "Радни простор распаковане архиве није доступан.",
  "error.reason.IMPORT_FILE_NOT_FOUND": "Изворна датотека није пронађена.",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "Садржај датотеке се променио од увоза; извор и ставка у клијенту се задржавају.",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "Чишћење садржаја датотеке захтева трајно власништво над послом.",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "Власништво над садржајем датотеке није проверено; извор и ставка у клијенту се задржавају.",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "Узимање из ког потиче ово преузимање није могло да се утврди; ослободите поново када буде могло.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "Увезени видео нема основу назива датотеке.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "Увезени видео нема родитељску фасциклу.",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "Недовољан дозвољени простор на диску за scene титлове; радни простор је сачуван.",
  "error.reason.IMPORT_IO_FAILED":
    "Операција са системом датотека није успела.",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED":
    "Немате приступ овој библиотеци.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "ID-јеви кандидата за ручни увоз морају бити јединствени.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "ID кандидата за ручни увоз је обавезан.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "Потребан је бар један кандидат за ручни увоз.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "Циљна епизода ручног увоза не припада овом наслову.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "Циљна епизода ручног увоза није доступна.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "Датотека за ручни увоз мора имати назив.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Датотека за ручни увоз је ван поуздане изворне коренске фасцикле.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Путања датотеке за ручни увоз је ван поуздане изворне коренске фасцикле.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "Датотека за ручни увоз није доступна.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Мапирање ручног увоза може да циља епизоду или повезани филм, не оба.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Мапирање ручног увоза мора да циља епизоду или повезани филм.",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "Путања ручног увоза није доступна.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "Подносилац захтева за ручни увоз више не постоји.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "Захтеву за ручни увоз недостаје подносилац.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "Циљни филм серије за ручни увоз не припада овом наслову.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "Циљни филм серије за ручни увоз није доступан.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "Извор ручног увоза има сукобљен канонски идентитет преузимања.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE":
    "Извор ручног увоза није датотека.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "Изворна коренска фасцикла ручног увоза није датотека ни фасцикла.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "Изворна коренска фасцикла ручног увоза је обавезна.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "Изворна коренска фасцикла ручног увоза није доступна.",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Наслов ручног увоза не одговара Scryer слању које је узело ово преузимање.",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "Ручно изабрани наслов није наслов за који је ово преузимање послато.",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "Мапирана епизода са диска више не припада наслову увоза.",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Медијска датотека се променила пре објављивања метаподатака увоза.",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND":
    "Медијска датотека није пронађена.",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "Ова датотека не може безбедно да се надогради јер ниједна подешена коренска фасцикла медија није могла да се утврди.",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "Више scene титлова се мапира на исто одредиште; извори су сачувани.",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "Новији покушај увоза поседује ово преузимање; освежите његову историју.",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES":
    "Овај увоз не задржава своје изворе.",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "Нема завршеног покушаја увоза који би се поновио; користите ручни увоз.",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "Идентитет чишћења у NZBGet-у се променио.",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "Уклањање из NZBGet историје обрисало би задржане или непроверене податке.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "Родитељска фасцикла за изворно NZBGet брисање није доступна.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "Путања за изворно NZBGet брисање није проверена.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "Детаљи NZBGet чишћења за ово преузимање више нису доступни.",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "Надоградња је одбијена јер је стара датотека ван тренутних коренских фасцикли медија; задржите стару коренску фасциклу подешеном док се постојеће датотеке не преместе, замене или обришу.",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "Власништво над фасциклом садржаја није проверено; дељена фасцикла неће бити обрисана.",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "Садржај се преклапа са коренском фасциклом корпе за отпатке.",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "Путања садржаја клијента за преузимање не сме бити корен система датотека нити садржати прелазак у родитељску фасциклу.",
  "error.reason.IMPORT_PERMISSION_DENIED":
    "Систем датотека је одбио приступ увозу.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Резултати провере увоза из Prowlarr-а више нису доступни. Покрените проверу поново.",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "Запис увоза је у сукобу са идентитетом завршеног извора; користите ручни увоз.",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "Надоградња је одбијена јер подешавања корпе за отпатке нису могла да се утврде за коренску фасциклу старе датотеке.",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "Стара датотека неће бити замењена током надоградње јер није обична датотека.",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "Ослобађање ових извора ослобађа и увоз за наслов за који можда не смете да решавате увозе.",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "Увоз није пронађен.",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "Овај поновни покушај увоза је већ у току или чека усклађивање.",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND":
    "Запис увоза за поновни покушај није пронађен.",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "Аутоматски поновни покушаји увоза су заустављени: поновљени покушаји нису напредовали. Поново покрените увоз када се узрок отклони.",
  "error.reason.IMPORT_DISC_REMUX_ENDED":
    "Диск није претворен у датотеку филма: његово копирање је прекинуто пре завршетка. Прегледајте га у Ручном увозу да бисте га поново копирали или изабрали други наслов.",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Сачувани избор диска се променио пре објављивања метаподатака увоза.",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "Премашено је ограничење укупне величине scene титлова; радни простор је сачуван.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "Контекст испоруке scene титлова није доступан.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "Одредиште scene титла већ постоји са другачијим садржајем; извор је сачуван.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "Премашено је ограничење ставки у фасцикли scene титлова.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "Премашено је ограничење угнежђивања фасцикли scene титлова.",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "Премашено је ограничење броја датотека scene титлова; радни простор је сачуван.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "Ручица scene титла је ван сопственог радног простора или је reparse тачка.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "Путања ручице scene титла није важећи UTF-16.",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "Scene титл је ван сопственог радног простора.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "Scene титл није обична датотека ограничене величине.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "Scene титл није обична датотека.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "Неважећи део путање scene титла.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "Путања scene титла садржи симболичку везу.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID":
    "Неважећа путања scene титла.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "Путања scene титла нема назив датотеке.",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "Премашено је ограничење величине scene титла.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "Припрема scene титлова захтева сопствени радни простор архиве.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "Радни простор за припрему scene титлова није доступан.",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "Идентитет радног простора scene титлова се променио.",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "Заказане скрипте захтевају распоред.",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "Скрипта није пронађена.",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "Окидач скрипте не може да се промени након прављења.",
  "error.reason.IMPORT_SOURCE_JOB_FAILED": "Изворно преузимање није успело.",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE": "Извор ручног увоза није доступан.",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "Поново се могу покушати само неуспели или прескочени увози.",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "Стара датотека неће бити замењена током надоградње јер је симболичка веза.",
  "error.reason.IMPORT_UNAVAILABLE": "Увоз више не може да се откаже.",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH":
    "Небезбедна путања ставке архиве.",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "Постојећа датотека је задржана јер припрема њене замене није успела.",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "Надоградња је одбијена јер путања корпе за отпатке није безбедна.",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "Немате дозволу за ову радњу.",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "API кључ изгледа као маскирана вредност — унесите прави кључ.",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "Доделите индексер да бисте тестирали HTTP/3 CONNECT до његовог одредишта.",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "Основни URL не сме да садржи уграђене акредитиве.",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED":
    "Основни URL мора да садржи хост.",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "Основни URL мора да користи http или https.",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "Проксији за решавање изазова не прихватају корисничко име ни лозинку.",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED": "ID клијента је обавезан.",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED":
    "Назив клијента не може бити празан.",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED": "Тип клијента је обавезан.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "Ово преузимање се већ обрађује.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "Преузимање је већ решено; нема шта да се занемари.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "Конфигурација клијента за преузимање није важећа.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "Конфигурација клијента за преузимање није пронађена.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "Клијент за преузимање не подржава сваку породицу протокола коју индексер захтева.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "Овај клијент за преузимање не подржава поновне покушаје са лозинком.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "Мора се навести бар једно поље клијента за преузимање.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "ID ставке клијента за преузимање је обавезан.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "Назив клијента за преузимање је обавезан.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Овај тип клијента за преузимање није подржан.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "Ово преузимање тренутно није у стању које омогућава ручни увоз.",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Слање преузимања није пронађено.",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE":
    "Преузимање више није доступно за ручни увоз.",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "Укључите овај прокси пре тестирања његове излазне руте.",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "Обавезно поље је празно.",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "Задржани извори нису могли да се реше.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "HTTP/3 CONNECT крајња тачка мора бити https://host[:port] без путање, упита или фрагмента.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "HTTP/3 CONNECT захтева https крајњу тачку.",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "Основни URL HTTP проксија мора да користи http или https.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "ID конфигурације индексера је обавезан.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID":
    "Конфигурација индексера није важећа.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "Подешавања индексера морају бити JSON објекат.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND":
    "Конфигурација индексера није пронађена.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "Тест везе индексера није вратио важећи Newznab caps документ.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "Тест везе индексера није успео.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "Тест везе клијента за преузимање није успео.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "Индексер није доступан.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "URL везе индексера је обавезан.",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "Овај индексер не подржава торенте, па му се не може доделити профил донирања.",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "Мора се навести бар једно поље индексера.",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED": "ID индексера је обавезан.",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED":
    "Назив индексера не може бити празан.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "Додатак индексера декларише више од једног поља за URL везе.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "Провајдер индексера не декларише подржану породицу протокола.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "Овај тип провајдера индексера није подржан.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "Провајдер индексера није доступан.",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED":
    "Индексер је одбио захтев.",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Подешавања индексера су се променила током провере; поново учитајте и тестирајте опет.",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED":
    "Немате приступ овој библиотеци.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "Управљани подређени индексери не могу да се синхронизују директно.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "Управљаним подређеним индексерима управља синхронизација њиховог родитеља.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "Управљаним подређеним индексерима управља синхронизација њиховог родитеља и не могу да се уређују директно.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "Управљани подређени индексер захтева подређени кључ.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "Управљани подређени индексер захтева родитеља.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "План управљаних подређених индексера наводи исти подређени кључ више пута.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Свакој ставци управљаног подређеног индексера потребан је подређени кључ.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "Управљани подређени индексер захтева назив.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "Управљани подређени индексер захтева тип провајдера.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "Рутирање управљаних подређених индексера наводи исти опсег више пута.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "Опсег рутирања управљаног подређеног индексера није подржан.",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "Управљани индексери не могу да користе прокси; решавање изазова је на апликацији која њима управља.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "Кандидат за ручни увоз није доступан.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "Датотеке за ручни увоз више нису доступне.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_OTHER_PICK_QUEUED":
    "Други ручни увоз овог преузимања са другачијим избором већ је у реду или је у току. Овај није употребљен: сачекајте да се заврши, па поново увезите.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "Избор за ручни увоз се променио; поново отворите дијалог увоза.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "Наслов избора за ручни увоз није доступан.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "Избор за ручни увоз није доступан; поново отворите дијалог увоза.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Наслов ручног увоза не одговара Scryer слању које је узело ово преузимање.",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "Мапирани клијент за преузимање више не постоји.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "Највише упита у минуту мора бити најмање 1, или празно за неограничено.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "Највише упита у минуту поставља се на сваком управљаном индексеру, а не на индексеру који их синхронизује.",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "Достигнуто је локално подешено месечно ограничење захтева за овај индексер.",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "Достигнуто је локално подешено месечно ограничење узимања за овај индексер.",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "Месечна употреба индексера није могла поуздано да се провери; захтев је одбијен.",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "Месечна ограничења захтева и узимања морају бити позитивни цели бројеви, или празно за неограничено.",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "Минималан број донора не може бити негативан.",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "DNS унос није адреса DNS сервера; ред `DNS` прима IP адресе.",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "За овај тип провајдера није доступан клијент за управљање индексерима.",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "За овај тип провајдера није доступан провајдер индексера.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "Само SSH тунели примају лозинку приватног кључа.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "Само SSH тунел проксији фиксирају кључ хоста.",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "Само тунели примају приватни кључ.",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "Поновни покушај са лозинком захтева тачно одређени клијент за преузимање.",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "Додатак је вратио неважећа поља конфигурације.",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "Приватни кључ мора бити PEM блок који почиње са -----BEGIN и завршава се са -----.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "Овај тип провајдера не подржава синхронизацију управљаних подређених индексера.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED":
    "Тип провајдера не може бити празан.",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Prowlarr индексери не могу да користе решаваче изазова; изазовима управља Prowlarr.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "Prowlarr родитељима за управљање не може се доделити профил донирања.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "Prowlarr родитељи за управљање не могу да се мапирају на клијент за преузимање.",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "Проксији овог типа не користе протокол за решавање изазова.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "Основни URL проксија мора да садржи хост.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "Основни URL проксија није важећи. Унесите пун URL са подржаном шемом, хостом и портом.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED":
    "Основни URL проксија је обавезан.",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "Конфигурација проксија није пронађена.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "Прокси је додељен укљученим клијентима за преузимање.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "Прокси је додељен укљученим индексерима.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "Конфигурација проксија је додељена једном или више клијената за преузимање.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "Конфигурација проксија је додељена једном или више индексера.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED":
    "ID конфигурације проксија је обавезан.",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND":
    "Конфигурација проксија није пронађена.",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID":
    "Акредитиви проксија нису важећи.",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Прокси је искључен за овај клијент за преузимање.",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "Прокси је искључен за овај индексер.",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "Мора се навести бар једно поље проксија.",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED": "Назив проксија је обавезан.",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "Лозинка проксија захтева корисничко име.",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "Временско ограничење проксија мора бити између 1 и 120 секунди.",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "Основни URL проксија не сме да садржи акредитиве; користите поља за корисничко име и лозинку.",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "Удаљени DNS важи само за SOCKS проксије.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "Мора се навести бар једно поље профила донирања.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "ID профила донирања је обавезан.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND":
    "Профил донирања није пронађен.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "Профил донирања је још додељен индексеру или клијенту за преузимање.",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "SOCKS4 проксији не преносе акредитиве; за прокси са аутентификацијом користите SOCKS5.",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "Основни URL SOCKS4 проксија мора да користи socks4 или socks4a.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "Шеме socks5h:// и socks4a:// разрешавају називе на проксију. Користите socks5:// или socks4:// да бисте их разрешили локално.",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "Основни URL SOCKS5 проксија мора да користи socks5 или socks5h.",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID":
    "SSH приватни кључ није могао да се прочита.",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "SSH тунели не прихватају лозинке; користите Ed25519 или ML-DSA приватни кључ.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "SSH тунели захтевају Ed25519 или ML-DSA приватни кључ.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "SSH тунели захтевају корисничко име.",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "Основни URL SSH тунела мора да користи ssh.",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "Сачувани протокол проксија не одговара његовом провајдеру.",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "Тест URL мора да користи HTTP или HTTPS и не сме да садржи акредитиве.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "Ово праћено преузимање је заузето обрадом.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND":
    "Праћено преузимање није пронађено.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "Може се занемарити само преузимање чији је увоз блокиран или неуспео.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_WAITING_FOR_IMPORT_RETRY":
    "Сада се може поново покушати само увоз који чека поновни покушај.",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE":
    "MTU тунела је ван дозвољеног опсега.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "Адреса WireGuard интерфејса није важећа.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "WireGuard тунели захтевају бар једну адресу интерфејса; копирајте ред `Address` из WireGuard конфигурације (на пример `10.6.0.2/32`).",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "Основни URL WireGuard-а мора да користи wireguard.",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "Само WireGuard тунели примају јавни кључ пира, дељени кључ, адресе тунела, DNS сервере, MTU или keepalive.",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID":
    "WireGuard кључеви нису важећи.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "WireGuard тунели се аутентификују кључевима, а не корисничким именом или лозинком.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "WireGuard тунели немају кључ хоста који би се ресетовао.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "WireGuard тунели захтевају јавни кључ пира из одељка `[Peer]`.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "WireGuard тунели захтевају приватни кључ; WireGuard кључеви су 32 бајта у base64 запису, тачно онако како их исписује `wg genkey` (44 знака, на крају `=`).",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "Послови узимања издања морају се покренути мутацијом узимања.",
  "error.reason.JOB_TASK_FAILED": "Тражени позадински задатак није успео.",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "Послови претраге за прибављање морају се покренути мутацијом претраге за прибављање.",
  "error.reason.JOB_ACTION_PERMISSION_DENIED": "Немате дозволу за ову радњу.",
  "error.reason.JOB_ALREADY_RUNNING": "Овај посао је већ у току.",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "Послови надоградње апликације морају се покренути мутацијом надоградње апликације.",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN": "Кодирање слика се гаси.",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "Позадинско освежавање библиотеке је привремено искључено.",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "Покретање прилагођеног посла не наводи скрипту.",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "Покретању прилагођеног посла потребан је ID заказане скрипте која се покреће.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "Инкрементално откривање захтева активну генерацију.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "Инкрементално откривање захтева претходни отисак.",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "Пражњење корпе за отпатке је већ у току.",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN":
    "Накнадно рачунање пуних хешева се гаси.",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED": "Немате приступ овој библиотеци.",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "Послови брисања библиотеке морају се покренути брисањем библиотеке.",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "Операције над локацијом морају се покренути мутацијом операције над локацијом.",
  "error.reason.JOB_IMPORT_JOBS_INVALID":
    "Увози почињу када се преузимање заврши или када се ручни увоз стави у ред чекања.",
  "error.reason.JOB_SERVICE_PASS_JOBS_INVALID":
    "Овај пролаз почиње када га покрене његов позадински сервис.",
  "error.reason.JOB_OWN_FLOW_JOBS_INVALID":
    "Овај посао се покреће са сопственог екрана, а не са листе послова.",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "Послови брисања медијских датотека морају се покренути мутацијом брисања медијских датотека.",
  "error.reason.JOB_NO_LIBRARIES":
    "Овај посао нема библиотеке над којима би радио.",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "Овај посао може да ради само по подешеном распореду.",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "Ова ставка из корпе за отпатке неће бити враћена јер је њена изворна путања ван коренских фасцикли библиотеке.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "Групе ставки из корпе за отпатке не могу да садрже исту ставку више пута.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "Групе ставки из корпе за отпатке ограничене су на 250 ставки.",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "Изаберите бар једну ставку из корпе за отпатке.",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND":
    "Ставка у корпи за отпатке није пронађена.",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "За ову ставку у корпи за отпатке операција је већ у току.",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "Послови трајног брисања из корпе морају се покренути мутацијом корпе за отпатке.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "За ову ставку у корпи за отпатке враћање је већ у току.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "Враћање из корпе је већ у току за једно од изабраних одредишта.",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "Послови враћања из корпе морају се покренути мутацијом враћања из корпе.",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "Преглед враћања из корпе је застарео; поново прегледајте избор за сукоб.",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "Одредиште враћања неће бити замењено јер није обична датотека.",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "Датотека неће бити замењена јер корпа за отпатке није доступна.",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "Одредиште враћања се променило након потврде; прегледајте и поново покушајте ову ставку.",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "Ова заказана скрипта је већ у току.",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED":
    "Ова заказана скрипта је искључена.",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "Ова заказана скрипта више не постоји.",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "Скрипта није пронађена.",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT":
    "Ова скрипта није заказана скрипта.",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "Изабране ставке из корпе не могу да деле исто одредиште враћања.",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "Изаберите датотеке, сезоне или наслове чије бодове треба освежити.",
  "error.reason.JOB_SYMLINK_REFUSED":
    "Одредиште враћања неће бити замењено јер је симболичка веза.",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "Послови брисања наслова морају се покренути мутацијом брисања наслова.",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "Послови преименовања наслова морају се покренути мутацијом преименовања.",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "Немате дозволу да прегледате корпу за отпатке.",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "Достигнуто је ограничење дубине аутоматског откривања наслова.",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE":
    "Величина групе мора бити позитивна.",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "Колекција не припада овом наслову.",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "Подешена коренска фасцикла није важећа.",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "Подразумеване библиотеке не могу да се обришу.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Ова врста медија нема подразумевану библиотеку.",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "Изаберите подразумевано праћење које ова библиотека подржава.",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "Брисање једне датотеке неће обрисати фасциклу.",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "Ова путања неће бити обрисана јер је ван подешених коренских фасцикли.",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "Ова путања неће бити обрисана јер нема родитељску фасциклу.",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING":
    "Ова библиотека се већ брише.",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "Одредишна фасцикла садржи независну или неразрешену границу наслова.",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "Ова датотека из корпе неће бити враћена јер је одредиште заузето.",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "Неважећа опциона група фасцикле епизода.",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID":
    "Неважећи образац фасцикле епизода.",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED":
    "Потребан је бар један ID епизоде.",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED":
    "Мора се изабрати бар једна епизода.",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND":
    "Спољни титл није пронађен.",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "Придруживање датотеке увоза на чекању изабраном филму није успело.",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "Везивање датотеке увоза на чекању за изабране епизоде није успело.",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "Одредишна фасцикла већ садржи друге фасцикле наслова; то је фасцикла за организовање, а не фасцикла наслова.",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "Сукоби власништва над фасциклом не могу да се вежу ни усвоје.",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "Повезана фасцикла захтева изричито разрешење власништва пре скенирања.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_LIBRARY":
    "Повезана фасцикла показује унутар фасцикле библиотеке, па није претворена.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_TITLE_FOLDER":
    "Повезана фасцикла показује унутар фасцикле другог наслова, па није претворена.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_UNAVAILABLE":
    "Одредиште повезане фасцикле не може да се прочита, па није претворена.",
  "error.reason.LIBRARY_LINKED_FOLDER_LINKS_NOT_SUPPORTED":
    "Складиште ове библиотеке не може да садржи везе, па повезана фасцикла није претворена.",
  "error.reason.LIBRARY_LINKED_FOLDER_CONVERSION_FAILED":
    "Повезана фасцикла није могла да се претвори у фасциклу са везама.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "Датотека за брисање по животном циклусу се променила; потребна је поновна процена.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "Отисак брисања по животном циклусу се променио.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "Циљеви брисања по животном циклусу су се променили; потребна је поновна процена.",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND":
    "Медијска датотека није пронађена.",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "Идентитет медија је у сукобу са предложеном фасциклом наслова.",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "Ова датотека неће бити обрисана ни враћена јер нема доступних подешених коренских фасцикли медија.",
  "error.reason.LIBRARY_NAME_REQUIRED": "Назив библиотеке је обавезан.",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "Нема доступних подешених коренских фасцикли за безбедно брисање.",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "Овај наслов има датотеке, па се његово нумерисање у библиотеци мења само заједно са преименовањем које их премешта.",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "Овај увоз на чекању не чека избор нумерисања библиотеке.",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "Неке датотеке не могу да се преместе на ново нумерисање, па оно није промењено.",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "Распоред епизода за ово нумерисање није могао да се сачува, па су нумерисање и датотеке остали непромењени.",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "Нумерисање је промењено, али његов распоред епизода није могао да се сачува, а претходно нумерисање није могло да се врати. Ниједна датотека није премештена.",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "Једна или више изабраних епизода не припадају циљном наслову.",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "На листу блокираних могу се ставити само титлови преузети од провајдера.",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE":
    "Сопствена фасцикла није доступна.",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT":
    "Путања не сме да излази ван своје коренске фасцикле.",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "Путања или шаблон назива садржи неважећи део путање; користите само релативне делове који нису празни и нису . или ..",
  "error.reason.LIBRARY_PATH_INVALID": "Путања мора бити апсолутна.",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY": "Путања библиотеке није фасцикла.",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "Ова путања неће бити обрисана ни враћена јер је ван подешених коренских фасцикли медија.",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "Овај увоз на чекању се већ решава.",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "Фасцикла увоза на чекању не садржи датотеке за придруживање.",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "Увоз на чекању нема познат наслов.",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "Датотека увоза на чекању није доступна.",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED":
    "ID увоза на чекању је обавезан.",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "Превише увоза на чекању да би се занемарили одједном.",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND":
    "Увоз на чекању није пронађен.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "Путања увоза на чекању је фасцикла, а не датотека, па не може да се веже за епизоде; њена застарела веза са насловом је уклоњена, зато поново учитајте увозе на чекању и опет придружите фасциклу наслову.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID":
    "Путања увоза на чекању недостаје или није важећа.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE":
    "Путања увоза на чекању није датотека.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "Путања увоза на чекању није датотека ни фасцикла.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "Путања увоза на чекању нема родитељску фасциклу.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "Путања увоза на чекању није доступна.",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "Увоз на чекању захтева изричито везивање за епизоде.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "Забележена путања медија нема фасциклу.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Забележена путања медија је ван фасцикле свог наслова.",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Забележена путања титла је ван фасцикле свог наслова.",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "Ова датотека неће бити премештена у корпу јер путања корпе за отпатке није безбедна.",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "ID ставке у корпи није важећи непрозирни ID.",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "Ова датотека неће бити обрисана ни враћена јер није обична датотека.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "Преименовање је искључено за ову врсту медија.",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING":
    "Преименовање овог наслова је већ у току.",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP":
    "Изабране фасцикле наслова се преклапају.",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "Предложена путања преименовања је ван коренске фасцикле библиотеке.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "Датотеке су се промениле након прегледа овог преименовања. Поново прегледајте преименовање.",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "Тражена врста медија не одговара врсти медија наслова.",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND": "Библиотека није пронађена.",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "За ову врсту медија нису подешене коренске фасцикле библиотеке.",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "Ову коренску фасциклу већ користи друга библиотека.",
  "error.reason.LIBRARY_ROOT_CANNOT_USED":
    "Ова коренска фасцикла не може да се користи.",
  "error.reason.LIBRARY_ROOT_DUPLICATED":
    "Коренске фасцикле морају бити јединствене унутар библиотеке.",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "Иста коренска фасцикла је наведена двапут. Задржите једну ставку за сваку коренску фасциклу.",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "Коренске фасцикле потврђене за уклањање више не одговарају чувању. Поново учитајте библиотеку и покушајте опет.",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "Ово чување би уклонило коренске фасцикле које нису потврђене. Поново учитајте библиотеку и прегледајте коренске фасцикле пре чувања.",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "Та фасцикла је већ коренска фасцикла ове библиотеке. Задржите постојећу уместо да је поново додајете.",
  "error.reason.LIBRARY_ROOT_REQUIRED":
    "Библиотеке захтевају бар једну коренску фасциклу.",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "Наслов у коренској фасцикли која се уклања заузет је премештањем или брисањем. Покушајте поново када се то заврши.",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING":
    "Скенирање библиотеке је већ у току.",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "Сесија скенирања библиотеке не може да се откаже.",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "Фасцикла није важећа граница наслова за скенирање.",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND":
    "Сесија скенирања библиотеке није пронађена.",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED":
    "Скенирање библиотеке није подржано за ову врсту медија.",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "Брисање по ограниченој политици не може да уклања фасцикле.",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "Изабрана фасцикла је фасцикла за организовање или мешовити распоред наслова; изаберите фасциклу наслова која садржи медије.",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "Ова датотека неће бити обрисана ни враћена јер је симболичка веза.",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "Шаблон назива садржи заграду без пара.",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "Шаблон назива мора да садржи токен идентитета.",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "Опциона група шаблона није важећа.",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED": "Шаблон преименовања је обавезан.",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "Шаблон назива користи неподржан токен.",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "Наслов већ постоји у овој библиотеци.",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY":
    "Фасцикла наслова није фасцикла.",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "Фасцикла наслова се преклапа са другим насловом; медији неће бити обрисани.",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED":
    "Идентитет наслова је обавезан.",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "Дуплирани ID наслова у захтеву за преименовање.",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "Скенирање библиотеке наслова подржано је само за наслове са епизодама.",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER":
    "Наслов нема сопствену фасциклу.",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA":
    "Наслов нема забележене медије.",
  "error.reason.LIBRARY_TITLE_REQUIRED":
    "За преименовање је потребан бар један наслов.",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "Незатворен токен фасцикле епизода.",
  "error.reason.LIST_ACCOUNT_DISABLED": "Налог је онемогућен.",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND":
    "Веза налога листе није пронађена.",
  "error.reason.LIST_ACCOUNT_NOT_FOUND": "Налог листе није пронађен.",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "За додавање и претрагу потребна је дозвола за управљање насловима.",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK":
    "Повезивање налога није могло да почне.",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "За промене при изласку са листе потребна је дозвола за управљање насловима.",
  "error.reason.LIST_EXCLUSION_NOT_FOUND": "Изузетак листе није пронађен.",
  "error.reason.LIST_OWNER_DISABLED": "Власник листе је онемогућен.",
  "error.reason.LIST_OWNER_NOT_FOUND": "Власник листе није пронађен.",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "Личне листе нису дозвољене овом члану.",
  "error.reason.LIST_PROVIDER_NOT_FOUND": "Провајдер листе није пронађен.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "Налог ове листе се променио док је захтев трајао. Освежите страницу и покушајте поново.",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND":
    "Претплата на листу није пронађена.",
  "error.reason.LIST_TITLE_NOT_FOUND": "Наслов није пронађен.",
  "error.reason.LIST_USER_NOT_FOUND": "Корисник није пронађен.",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "Каталог не може да мапира датотеку ван забележене фасцикле наслова. Прво исправите мапирање фасцикле.",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "Путања у каталогу за овај наслов није једнозначна. Исправите мапирање фасцикле пре премештања.",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "Потврђени план нема упутства за овај наслов.",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "Датотеке нису могле да се упореде. Проверите да ли могу да се читају и покушајте поново; извор је сачуван.",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "Одредиште се променило током поређења. Извор је сачуван; покушајте поново када датотеке престану да се мењају.",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "Копија на одредишту више не садржи садржај за који је ово премештање доказало да је истоветан извору. Извор је сачуван; покушајте поново да се датотеке опет упореде.",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "Одредиште нема довољно слободног простора за ову датотеку. Извор је сачуван; ослободите простор тамо и покушајте поново.",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "Путању за припрему на одредишту заузима датотека коју ово премештање није уписало. Обе датотеке су сачуване; преместите или уклоните ту датотеку и покушајте поново.",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer нема дозволу да упише ову датотеку на одредиште. Извор је сачуван; проверите дозволе фасцикле и покушајте поново.",
  "error.reason.LOCATION_DESTINATION_REQUIRED":
    "Изаберите одредишну библиотеку или коренску фасциклу.",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND":
    "Одредишни наслов није пронађен.",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "Постојећа путања није обична датотека. Разрешите сукобљену путању и покушајте поново; извор је сачуван.",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "Датотека се променила пре чишћења извора. Извор је сачуван; покушајте поново да се опет упореди.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "Датотека се променила током поређења. Извор је сачуван; покушајте поново када датотеке престану да се мењају.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING":
    "Датотека се променила током рачунања хеша.",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "Фасцикла већ припада другом наслову; изаберите замену или преузимање.",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "Фасцикла није унутар коренске фасцикле ове библиотеке.",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "Фасцикла не припада другом наслову, па ово разрешење не важи.",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "Фасцикла је коренска фасцикла библиотеке, а не фасцикла наслова.",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED": "Путања фасцикле је обавезна.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "Накнадно рачунање пуних хешева је већ у току.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED":
    "Накнадно рачунање пуних хешева је отказано.",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND": "Библиотека није пронађена.",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND":
    "Коренска фасцикла библиотеке није пронађена.",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED":
    "Спајање ових наслова је блокирано.",
  "error.reason.LOCATION_MERGE_UNAVAILABLE":
    "Спајање нема важеће мапирање идентитета.",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "Више записа у каталогу би указивало на исту путању. Разрешите тај сукоб у каталогу пре потврде ручног премештања.",
  "error.reason.LOCATION_OPERATION_NOT_FOUND":
    "Операција над локацијом није пронађена.",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "Изворне библиотеке операције над локацијом нису доступне.",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "Ова операција над локацијом је још у току; прво је откажите или сачекајте да се заустави.",
  "error.reason.LOCATION_OWNERSHIP_BUSY":
    "Ове ставке тренутно држи операција над локацијом.",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "Фасцикла не сме да садржи делове . или ..",
  "error.reason.LOCATION_PATH_NOT_FOUND": "Путања није пронађена.",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "Изабрана фасцикла се разрешава ван коренске фасцикле своје библиотеке.",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "Забележена фасцикла наслова је коренска фасцикла библиотеке, а не фасцикла за замену; уместо тога преузмите фасциклу.",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING": "Опоравак је већ у току.",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "Опоравак је већ потврђен; потврда која недостаје не може да одобри још једну копију.",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "Достигнуто је ограничење откривања садржаја.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Ниједна родитељска фасцикла одредишта опоравка не постоји.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "Одредиште опоравка није важећа фасцикла наслова.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "Одредиште се променило током откривања садржаја.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "Одредиште није могло да се заузме; изворне и припремљене датотеке су сачуване.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "Садржај одредишта се не подудара; обе датотеке су сачуване.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "Више датотека на одредишту одговара хешу изгубљеног извора.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Ниједна датотека на одредишту не одговара хешу целог садржаја изгубљеног извора.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "Више датотека на одредишту има назив и величину изгубљеног извора.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "Ниједна датотека на одредишту нема назив и величину изгубљеног извора.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "Премашено је ограничење генерисаног пописа одредишта.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "План опоравка нема одредиште.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "Одредиште је ван библиотеке наслова.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "Други наслов поседује одредишну фасциклу која се преклапа.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "Родитељ одредишта опоравка није фасцикла.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "Одредиште нема родитељску фасциклу.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "Одредишта датотека опоравка се сударају или излазе ван фасцикле наслова.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "Одредиште је већ повезано са другим записом медија.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "Нема доказане коренске фасцикле одредишта.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN":
    "Нема доказаног одредишта.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "Генерисано одредиште садржи неповезан садржај; власништво остаје неразрешено.",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "Опоравак не прати путање са сегментима тачака.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "Идентитет у систему датотека није доступан.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "Идентитет у систему датотека није подржан.",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "Датотека опоравка није у сачуваном плану.",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "Други наслов прати изворну или одредишну датотеку.",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "Достигнуто је ограничење откривања фасцикли; нема аутоматске поправке.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "Више фасцикли идентификује овај наслов.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "Тачан идентитет фасцикле се променио; власништво остаје неразрешено.",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "Ниједан медиј ни фасцикла са тачним ID-јем не утврђују власништво.",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "Идентитет праћене фасцикле противречи наслову.",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED": "Недостаје пун хеш.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "Генерисано одредиште није забележена фасцикла овог опоравка.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "Генерисано одредиште није фасцикла.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "Генерисано одредиште већ постоји без доказа о власништву.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "Докази о идентитету фасцикле су у сукобу.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "Пратећа датотека идентитета није подржана или је превелика.",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "Опоравак захтева независну копију на одредишту, а не чврсту везу.",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "Медиј није слободно смештен у оштећеној надређеној фасцикли.",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "Медиј нема родитељску фасциклу.",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "Опоравак захтева апсолутну изворну путању система датотека.",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "Власништво наслова се променило; оригинали су сачувани.",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE":
    "Путања опоравка није доступна.",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND":
    "План опоравка није пронађен.",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED": "Неподржан план опоравка.",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "Одредиште опоравка се преклапа са подешеним складиштем корпе за отпатке.",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED":
    "Опоравак захтева обичну датотеку.",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "Опоравак не прати reparse тачке.",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "Коренске фасцикле библиотеке су се промениле; опоравку је потребан нови план.",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "Библиотека наслова нема подешене коренске фасцикле.",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "Власништво наслова није случај оштећене коренске фасцикле.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "Коренска фасцикла библиотеке за овај опоравак више није подешена.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "Изабрана коренска фасцикла није пронађена.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "Изабрана коренска фасцикла није испод оштећене надређене фасцикле.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Недостају и извор и одредиште.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED":
    "Извор се променио током провере.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "Изгубљени извор нема доказ целог садржаја.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "Назив изворне датотеке није доступан.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "Изгубљени извор нема потврђен пун хеш.",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "Праћени извор није ни у доказаној фасцикли ни слободно смештен у оштећеној надређеној фасцикли.",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "Родитељска фасцикла извора није доступна.",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN":
    "Опоравак не прати симболичке везе.",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "Наслов се променио током опоравка; изворна мапирања су сачувана.",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND": "Наслов није пронађен.",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "Праћени медији су се променили; оригинали су сачувани.",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "Повезана медијска датотека није могла да се пренесе. Њене пратеће датотеке су сачуване.",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "Пренос повезаних медија је прекинут. Извор је сачуван.",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "Премештање коренске фасцикле обухвата једну библиотеку; за избор који обухвата више библиотека изаберите одредишну библиотеку.",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED":
    "Изаберите нову путању за ову коренску фасциклу.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Ова фасцикла није подешена коренска фасцикла библиотеке.",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "Изабрана фасцикла се преклапа са фасциклом другог наслова; власништво није промењено.",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE":
    "У овом избору нема ничега за премештање.",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "Чишћење је склонило извор у страну да би га разликовало од копије, а он није могао да се врати под сопствени назив. Задржан је тамо где је склоњен и ништа није уклоњено.",
  "error.setAsideSourceKeptNamed":
    "Чишћење је склонило извор у страну да би га разликовало од копије, а он није могао да се врати под сопствени назив. Задржан је на {{leftBehindPath}} и ништа није уклоњено.",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "Извор се променио пре чишћења; сачуван је.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "Извор се променио током смештања датотеке.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "Извор се променио током преноса. Сачуван је; покушајте поново када датотека престане да се мења.",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "Извор или одредиште се променило пре чишћења.",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "Извор и одредиште су иста путања.",
  "error.reason.LOCATION_STALE_PLAN":
    "План се променио. Поново га прегледајте.",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "Овај наслов нема фасциклу за замену; уместо тога преузмите фасциклу.",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "Изаберите бар један наслов за премештање.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "Пренесена датотека мора поново да се провери пре ажурирања њене ставке у каталогу.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "Провера пренесене датотеке није завршена. Њена ставка у каталогу је остала непромењена.",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "Није могло да се докаже да је веза направљена на одредишту извор, а није могла ни да се уклони, па је и даље тамо. Извор је сачуван; проверите ту путању пре новог покушаја.",
  "error.reason.LOCATION_VERIFICATION_FAILED":
    "Провера пренесене датотеке није успела.",
  "error.reason.LOCATION_VERIFICATION_MISMATCH":
    "Одредиште није прошло проверу.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "Ово правило је већ извршило радње над вашом библиотеком, а његово брисање би избрисало запис о томе шта је урадило. Уместо тога га поставите на „Искључено“: правило се одмах зауставља, а историја се чува.",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "Обухват датотека животног циклуса није једнозначан.",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "Број кандидата се променио. Прегледајте тренутни број пре активирања.",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "Брисање подређених ставки захтева епизоду или сезону.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "Ово правило тренутно прати наслове, а његово брисање би их одбацило без трага. Уместо тога га поставите на „Искључено“ или прво уклоните кандидате.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles има неусклађен предуслов Unmonitor.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles захтева ранији корак Unmonitor.",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND":
    "Изузетак животног циклуса није пронађен.",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "Обавезно поље је празно.",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "Власништво над датотеком животног циклуса се променило.",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "Циљне датотеке животног циклуса су се промениле; потребна је нова процена.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID":
    "Период одлагања мора бити нула или више дана.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "Период одлагања може бити највише 3650 дана (десет година).",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES":
    "Филмови немају попис епизода.",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Ово правило чита податке о одређеним особама, па за његово чување треба дозвола за управљање дозволама. Замолите администратора да га сачува или препишите правило без тих података.",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "Преглед прихвата највише 50 наслова.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "Преглед захтева између једног и педесет предмета.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "Предмет прегледа недостаје, ван је библиотека правила или не припада изабраним насловима и опсегу.",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "Правило се променило током потврђивања; поново га прегледајте пре активирања брисања.",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "Конфигурација правила мора поново да се прегледа пре активирања брисања; поново отворите потврду.",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED":
    "Процена правила није успела.",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED":
    "Превођење правила животног циклуса није успело.",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND":
    "Скуп правила животног циклуса није пронађен.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "Ово правило долази са Scryer-ом и не може да се уређује. Може да се прегледа и да му се мења стање.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "Ово правило долази са Scryer-ом и не може да се обрише. Уместо тога га поставите на „Искључено“.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "Ово правило долази са Scryer-ом и не може да се преименује.",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID":
    "Извор правила животног циклуса није важећи.",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "Радња овог правила никада ништа не мења, па може да ради само као пробно покретање.",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED":
    "Провера правила није успела.",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "Параметри корака низа животног циклуса нису важећи.",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED":
    "ID предмета животног циклуса је обавезан.",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID":
    "Неважећа врста предмета животног циклуса.",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "Предмет животног циклуса није пронађен или више не припада овом наслову.",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "Идентитет кандидата за уклањање из праћења не одговара његовом наслову.",
  "error.reason.MEDIA_ANALYSIS_INVALID": "Резултат анализе медија није важећи.",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "Број радника за слике мора бити два или четири.",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "Кодер кешираног JPEG-а вратио је неважећи AVIF.",
  "error.reason.MEDIA_CACHED_WEBP_INVALID":
    "Кодер кешираног JPEG-а вратио је неважећи WebP.",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG": "Кеширана слика није JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED":
    "Декодирање кешираног JPEG-а није успело.",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "Неважећа величина кешираног JPEG-а или циљна ширина.",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED":
    "Неподржана врста кешираног JPEG-а.",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE":
    "Кеширани JPEG премашује ограничење величине извора.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE":
    "Продужење задржавања мора бити у будућности.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "Продужење задржавања мора да продужи активан ограничен рок задржавања.",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND": "Колекција није пронађена.",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY":
    "Мора се навести бар једно поље колекције.",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND":
    "Одредишна библиотека није пронађена.",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "Анализа диска захтева преглед пре него што епизоде постану доступне.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "Мапирања епизода са диска захтевају ISO слику.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE":
    "Дуплирано мапирање епизоде са диска.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "Неважеће или непотпуно мапирање епизоде са диска.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "Премашено је ограничење мапирања епизода са диска.",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "Епизода са диска припада другом наслову или више не постоји.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_DISC":
    "Наслов диска може да се изабере само за ISO слику или Blu-ray фасциклу.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "Избор диска захтева ISO слику.",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "Трајање наслова на диску није уверљиво за епизоду на коју је мапиран.",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "Свака епизода и сваки засебан наслов за репродукцију могу се појавити само у једном мапирању.",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "Мапирања епизода захтевају наслов серије.",
  "error.reason.MEDIA_EPISODE_NOT_FOUND": "Епизода није пронађена.",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY":
    "Мора се навести бар једно поље епизоде.",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS":
    "Спољни ID-јеви се већ мапирају на више наслова.",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND":
    "Библиотека за ову врсту медија није пронађена.",
  "error.reason.MEDIA_FILE_NOT_FOUND": "Медијска датотека није пронађена.",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED":
    "Власништво над медијском датотеком се променило.",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED": "Декодирање слике није успело.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY":
    "Димензије слике не смеју бити нула.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "Ова слика има више пиксела него што слика за наслов сме да има.",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED":
    "Препознавање формата слике није успело.",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED": "Неподржан формат слике.",
  "error.reason.MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED":
    "Овај прогресивни JPEG користи распоред поддискретизације боја који Scryer не може да декодира.",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "Слика нема препознатих наслова диска.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "Бајтови одговора проксија за слике не одговарају његовом типу садржаја слике.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "Неподржан тип садржаја проксија за слике.",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE":
    "Одговор проксија за слике је превелик.",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED":
    "Неодобрен извор проксија за слике.",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "Извор слике није прошао проверу јавног HTTP URL-а.",
  "error.reason.MEDIA_IMAGE_TRUNCATED":
    "Датотека слике је непотпуна: њени подаци се завршавају пре последњег пиксела.",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND": "Библиотека није пронађена.",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY":
    "Путања библиотеке мора бити фасцикла.",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE": "Грешка путање библиотеке.",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "Ова коренска фасцикла библиотеке је већ подешена.",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND":
    "Коренска фасцикла библиотеке није пронађена.",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "Та фасцикла је већ коренска фасцикла ове библиотеке. Задржите постојећу уместо да је поново додајете.",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY":
    "Путања коренске фасцикле библиотеке не може бити празна.",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "Коренска фасцикла библиотеке не може да се уклони док је наслови користе.",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE":
    "Задржавање животног циклуса више није активно.",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND": "Налог листе није пронађен.",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND":
    "Изузетак листе није пронађен.",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING":
    "Недостаје избор филма са листе.",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND":
    "Претплата на листу није пронађена.",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND":
    "Операција над локацијом није пронађена.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "Мапирани наслов диска има непотпуну или неподржану анализу.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "Мапирани наслов диска нема утврђено трајање.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "Мапирани наслов диска више не постоји; прегледајте мапирање.",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "Мапирана епизода не припада овом наслову.",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "Мапирајте сваки цео наслов диска на једну епизоду; спојене епизоде захтевају засебно направљене наслове за репродукцију.",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "Дозвољено је највише 16 језика претраге.",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED":
    "Изабрани филм нема подржан идентитет.",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "Изворна дијагностика није уграђена у ово циљно издање.",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "Неважећи бројчани идентитет наслова диска.",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED":
    "Увоз на чекању није могао да се разреши за наслов.",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "ID везе мапирања репродукције не одговара циљу чувања.",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "Опоравак је отказан пре уписа у каталог; изворна мапирања су сачувана.",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "Премашено је ограничење доказа у каталогу за опоравак; ништа није промењено.",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED":
    "Идентитет опоравка се променио.",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED":
    "Медији су се променили током опоравка.",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE":
    "Опоравак не може поново да се планира у тренутном стању.",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID":
    "Неважећа операција опоравка.",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND":
    "Операција опоравка није пронађена.",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED":
    "План опоравка се променио или је и даље неразрешен.",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING":
    "Недостаје коренска фасцикла опоравка.",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "Премашено је ограничење доказа припреме опоравка.",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND":
    "Наслов опоравка није пронађен.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "Опоравак захтева одговарајуће потврде пуне провере.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "Датотека опоравка нема трајну потврду провере.",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "Регистрована путања медија се променила пре прегледа.",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "За радње премештања потребна је циљна путања преименовања.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "Тражени наслов диска није могао да се утврди; проверите статус његовог прегледа.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "Тражени наслов диска не постоји.",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "Напредно праћење важи само за серије и аниме.",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "Наслов захтева се променио током одобравања; покушајте поново.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "Назив одобреног профила квалитета је обавезан.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "Одобрени профил квалитета је обавезан.",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "Продужење задржавања мора да продужи ограничен рок задржавања у будућност.",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "Овај захтев за медије није ваш.",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "Спољни ID-јеви се мапирају на више наслова.",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED": "ID захтева за медије је обавезан.",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "Врста медија библиотеке не одговара траженој врсти медија.",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND": "Библиотека није пронађена.",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "Задржавање животног циклуса није пронађено.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "Одобрење филма са листе мора да задржи изабрани филм.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "Захтев за филм са листе мора да задржи изабрани филм.",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "Захтеви за медије морају да садрже SMG идентификатор по коме се може претраживати.",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "Напредно праћење захтева бар једну сезону или филм серије.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG није вратио метаподатке за овај филм.",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "Поново се може отворити само одбачен захтев за медије.",
  "error.reason.MEDIA_REQUEST_NOT_FOUND": "Захтев није пронађен.",
  "error.reason.MEDIA_REQUEST_NOT_PENDING": "Захтев више није на чекању.",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING":
    "Захтев за медије више није на чекању.",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "Поново се може отворити само одбачен захтев за медије.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "ID профила квалитета је обавезан.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Изабрани профил квалитета је непознат.",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED":
    "Разлог ослобађања је обавезан.",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "Тражени профил квалитета није дозвољен за ову библиотеку.",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "Тип праћења у захтеву није подржан.",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED":
    "Наслов захтева је обавезан.",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND":
    "Захтев за медије није пронађен.",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING":
    "Захтев за медије више није на чекању.",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "Наслов већ постоји у циљној библиотеци.",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "Наслов се мења; поново покушајте одобравање.",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "Наслов се променио током одобравања; покушајте поново.",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND": "Наслов није пронађен.",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID":
    "Величина групе мора бити већа од 0.",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "Језик претраге је непознат; изаберите језик који нуди бирач језика претраге.",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED":
    "Изабрана коренска фасцикла се променила.",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND":
    "Веза филма серије није пронађена.",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "Налози могу да се бирају само са Jellyfin или Emby сервера; Plex налози се повезују пријавом преко Plex-а.",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "Основни URL медијског сервера мора бити HTTP или HTTPS URL.",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "Основни URL медијског сервера не сме да садржи упит ни фрагмент.",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED":
    "Основни URL медијског сервера је обавезан.",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Потребни су и корисничко име и лозинка Emby администратора.",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Потребни су и корисничко име и лозинка Jellyfin администратора.",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "Провајдер не може да се промени за везу са повезаним налозима.",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "Промена URL-а Emby сервера захтева сачуван API кључ.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "Изаберите или Emby API кључ или акредитиве локалног администратора, не оба.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "Изаберите или Jellyfin API кључ или Jellyfin администраторске акредитиве за пријаву, не оба.",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "ID везе медијског сервера је обавезан.",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Веза са сервером није пронађена.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "Повезани налози користе везу медијског сервера; уместо тога је онемогућите.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "Канали обавештења користе везу медијског сервера; уместо тога је онемогућите.",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "Пронађите и изаберите Plex сервер пре укључивања пријаве, повезивања или аутоматског додавања.",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED":
    "Emby API кључ је обавезан.",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND":
    "Emby аватар није пронађен.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby веза нема проверен идентитет сервера.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "Emby веза захтева проверен API кључ интеграције.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Тест Emby везе захтева сачуван API кључ интеграције.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "Подешавање Emby Connect-а не прихвата налепљени API кључ ни акредитиве локалног администратора.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "Пријава преко Emby Connect-а захтева проверен идентитет сервера.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "Лозинка за Emby Connect је обавезна.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Пријава преко Emby Connect-а је онемогућена за ову везу.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "Тест Emby Connect-а захтева Emby везу.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "Корисничко име или е-пошта за Emby Connect је обавезно.",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "Идентитет Emby сервера не одговара сачуваној вези.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "Листа Emby корисника захтева Emby везу.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Листа Emby корисника захтева сачуван API кључ интеграције.",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "Укључена Emby веза мора да задржи проверен API кључ.",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND": "Епизода није пронађена.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "Спољни URL медијског сервера не сме да садржи акредитиве.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "Спољни URL медијског сервера мора бити HTTP или HTTPS URL.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "Спољни URL медијског сервера не сме да садржи упит ни фрагмент.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "Листа Jellyfin корисника захтева Jellyfin везу.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "Листа Jellyfin корисника захтева сачуван API кључ; сачувајте API кључ да бисте учитали Jellyfin кориснике.",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "Локално подешавање Emby-ја не прихвата Emby Connect акредитиве.",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "Мапирања путања медијског сервера морају имати јединствене изворне путање.",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "Plex налог нема приступ изабраном серверу.",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex није вратио ниједан доступан сервер за тај налог.",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "Идентитет изабраног Emby Connect сервера не одговара доступном серверу.",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "Plex откривање није вратило изабрани Plex сервер.",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "Изаберите Emby Connect сервер.",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "Изаберите Plex сервер пре чувања ове везе.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "Пријавите се преко Plex-а пре избора Plex сервера.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "Пријавите се преко Plex-а да бисте тестирали ову везу.",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "Адреса Silo API-ја мора бити HTTP или HTTPS URL без акредитива, упита или фрагмента.",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "Адреса Silo API-ја се није јавила као Silo.",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "Извор медија се променио током прегледа.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "Извор медија или избор се променио током прегледа; освежите и покушајте поново.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "Извор медија или избор се променио током мапирања; освежите и покушајте поново.",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "Промена врсте медија наслова није подржана јер наслови не могу да прелазе између библиотека.",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "Неподржан тип садржаја слике наслова.",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "Хост слике наслова није одобрени провајдер слика.",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "Преусмеравања слике наслова нису дозвољена.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "Слика наслова је већа од највеће дозвољене величине.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "URL слике наслова не сме да садржи акредитиве.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY":
    "URL слике наслова не сме бити празан.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "URL слике наслова мора да садржи хост.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID": "Неважећи URL слике наслова.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "URL слике наслова мора да користи http или https.",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED":
    "Изабрани наслови не могу да се споје.",
  "error.reason.MEDIA_TITLE_NAME_EMPTY": "Назив наслова не може бити празан.",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS":
    "Slug наслова се мапира на више наслова.",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED":
    "Наслов је достигао ограничење ознака.",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND": "Ознака наслова није пронађена.",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY":
    "Мора се навести бар једно поље наслова.",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "Пренос захтева и одредишну библиотеку и одредишну коренску фасциклу.",
  "error.reason.MEDIA_VIDEO_NOT_FOUND":
    "У изабраним медијима није пронађен видео ток.",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "Канали обавештења не могу да упућују на везе медијских сервера.",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED":
    "Канал обавештења је онемогућен.",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "Провајдер везе медијског сервера у каналу обавештења не одговара типу канала.",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED":
    "Назив канала не сме бити празан.",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND": "Канал није пронађен.",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID": "Неважећи тип канала.",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "Конфигурација обавештења мора бити JSON објекат.",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "На овај тип догађаја обавештења не може се претплатити.",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN":
    "Непознат тип догађаја обавештења.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "Веза медијског сервера је онемогућена.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Веза медијског сервера није пронађена.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "Провајдери обавештења медијских сервера морају се циљати преко веза медијских сервера.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "Циљевима обавештења медијских сервера мора се управљати у одељку Медијски сервери.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "Провајдер медијског сервера није важећи.",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "Основни URL Plex медијског сервера није важећи.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Ниједан инсталирани додатак за обавештења не обрађује овај тип канала.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "Овај провајдер обавештења не подржава један од изабраних догађаја.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "Овај провајдер обавештења не подржава тестна обавештења.",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES":
    "Овом провајдеру обавештења недостаје обавезно подешавање.",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE":
    "Овај провајдер обавештења није доступан.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND":
    "Претплата није пронађена.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "Циљ претплате на обавештења је обавезан.",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "За ову врсту циља потребан је ID циља обавештења.",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID":
    "Неважећа врста циља обавештења.",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "Врста циља обавештења је обавезна када је наведен ID циља.",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "Код овлашћења без аутентификације више није дозвољен.",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "Одобрење за освежавање без аутентификације више није дозвољено.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH":
    "Веза кода овлашћења се не подудара.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "Код овлашћења је истекао или је већ искоришћен.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID": "Код овлашћења није важећи.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "Сесија кода овлашћења више није важећа.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE":
    "Код овлашћења више није важећи.",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth клијент је онемогућен или није доступан.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "Приказни назив OAuth клијента је обавезан.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "Приказни назив OAuth клијента не сме бити дужи од 120 знакова.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "OAuth клијент није пронађен.",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "Непознат OAuth клијент.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "code_challenge мора бити важећа S256 base64url вредност.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "code_challenge_method мора бити S256.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "code_verifier мора имати од 43 до 128 нерезервисаних знакова по RFC 7636.",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "Прилагођени OAuth URI-ји за преусмеравање морају бити апсолутни HTTPS URL-ови без акредитива.",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "OAuth одобрење је опозвано или није доступно.",
  "error.reason.OAUTH_INVALID_SCOPE": "Тражени опсег овлашћења није подржан.",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "Одговара више од једне Jellyfin везе. Изаберите везу.",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED": "PKCE провера није успела.",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID":
    "OAuth URI-ји за преусмеравање морају бити јединствени.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "redirect_uri не сме да садржи фрагмент.",
  "error.reason.OAUTH_REDIRECT_URI_INVALID":
    "Неважећи OAuth URI за преусмеравање.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "redirect_uri није дозвољен за овај OAuth клијент.",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "Потребан је бар један OAuth URI за преусмеравање.",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "Клијент токена за освежавање се не подудара.",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID":
    "Токен за освежавање није важећи.",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED":
    "Токен за освежавање је поново употребљен.",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED": "Токен за освежавање је опозван.",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "Сесија токена за освежавање више није важећа.",
  "error.reason.OAUTH_TOKEN_MALFORMED": "OAuth токен је неисправно формиран.",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS": "OAuth корисник више не постоји.",
  "error.reason.PLUGIN_ALREADY_INSTALLED": "Овај додатак је већ инсталиран.",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "Додатак је већ на верзији изабраног издања.",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "Више укључених додатака за распакивање архива подржава овај формат. Искључите један у Подешавања → Додаци.",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "Путања додатка за архиве је ван дозвољене коренске фасцикле.",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "Путања додатка за архиве није безбедна релативна путања.",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "Артефакт додатка мора да садржи бар један отисак.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "Преусмеравања нису дозвољена за овај артефакт додатка.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "Преусмеравање артефакта додатка није садржало заглавље Location.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "Преусмеравање артефакта додатка садржало је неважеће заглавље Location.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "Преусмеравање артефакта додатка садржало је неважећи Location URL.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "Преузимање артефакта додатка је преусмерено превише пута.",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED":
    "Артефакту додатка није могло да се верује.",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "Овај додатак је блокиран на овој верзији Scryer-а, па не може да се тестира.",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Brotli декомпресија додатака није уграђена у ово циљно издање.",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "Ово је уграђени додатак; деинсталирајте преузету замену пре отпремања локалне верзије.",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "Овај уграђени додатак не може да се врати јер уграђена дефиниција није доступна.",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "Уграђени додаци не могу да се деинсталирају; уместо тога их искључите.",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "Преусмеравање каталога додатака није садржало ниједан артефакт.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "catalog_version у преусмеравању каталога додатака мора бити већи од нуле.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "Преусмеравање каталога додатака није дало употребљив каталог.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "Неважећи JSON преусмеравања каталога додатака.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "Преусмеравање каталога додатака мора да садржи бар један артефакт.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "Преусмеравање каталога додатака користи неподржану шему.",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "Каталог додатака користи неподржану шему.",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID":
    "Неважећи JSON каталога додатака v3.",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID":
    "Верзија каталога није важећа.",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "Верзија каталога додатака мора бити већа од нуле.",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "Додатак се променио док се припремало његово окружење за извршавање.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "Подешавања клијента за преузимање нису важећа.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "Одобрени ниво извора каталога заједнице мора бити verified_community.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "Извор каталога заједнице мора да објави тачно један додатак.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "Извор каталога заједнице објавио је други додатак, а не онај за који је одобрен.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Репозиторијум потписника извора каталога заједнице не одговара одобреном репозиторијуму.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Изворни репозиторијум извора каталога заједнице не одговара одобреном репозиторијуму.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "Ниво подршке извора каталога заједнице не одговара одобреном нивоу.",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "Извор каталога заједнице не сме да објављује пакете правила.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "Каталог додатака наводи исти ID извора заједнице више пута.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "Извор каталога заједнице не сме да објављује угнежђене изворе заједнице.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "Ниво подршке извора заједнице мора бити verified_community.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "Дескриптор компоненте се разликује од сачуваних метаподатака.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "Иницијализовани дескриптор компоненте разликује се од уграђених метаподатака.",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "Замена компоненте је променила идентитет додатка.",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "Инсталиране компоненте блокирају надоградњу додатка.",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Декомпресовани садржај премашује највећу величину.",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "Ограничење декомпресоване величине премашује највећу величину бафера ове платформе.",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "ID дескриптора преузетог додатка не одговара ID-ју у регистру.",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED":
    "Недостаје алгоритам отиска.",
  "error.reason.PLUGIN_DIGEST_MISMATCH":
    "blake3 отисак артефакта додатка се не подудара.",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID": "Запис отиска није важећи.",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID":
    "Вредност отиска мора бити хексадецимална.",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED": "Недостаје вредност отиска.",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "Артефакт додатка не садржи blake3 отисак.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "Тип преузетог додатка не одговара ономе што регистар очекује.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "Тип провајдера преузетог додатка не одговара ономе што регистар очекује.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "SDK верзија преузетог додатка не одговара изабраном издању.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "Верзија преузетог додатка не одговара изабраном издању.",
  "error.reason.PLUGIN_FIELD_REQUIRED": "Обавезно поље је празно.",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED": "Недостаје GitHub власник.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "GitHub репозиторијум мора да садржи власника и репозиторијум.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "Неважећи URL GitHub репозиторијума.",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED":
    "Недостаје назив GitHub репозиторијума.",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "Каталог додатака наводи исти ID додатка више пута.",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "Хост индексера није дозвољен за ову инстанцу.",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "Неважећа верзија инсталираног пакета.",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "Дескриптор подешавања инсталираног додатка није доступан.",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID":
    "Инсталирана верзија није важећа.",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "Сачувани дескриптор додатка није важећи.",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "Провајдер листа чита само листе члана и потребан му је повезани налог тог члана.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "Ручни каталог додатака није UTF-8.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "Извору ручног каталога додатака недостаје GitHub репозиторијум.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "Ручном додатку недостаје изворни репозиторијум.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "Репозиторијуми ручних додатака морају бити на github.com.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "Репозиторијум ручног додатка мора да објави тачно једну ставку додатка.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "Репозиторијум ручног додатка нема издање компатибилно са SDK-ом.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "Репозиторијум ручног додатка објавио је додатак из другог изворног репозиторијума.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "Назив датотеке ручно отпремљеног додатка је обавезан.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "Ручно отпремљени додатак мора бити .wasm или .wasm.zst датотека.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "Садржај ручно отпремљеног додатка није важећи base64.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "Ручно отпремање додатка захтева изричито прихватање ризика.",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "Додатку недостаје сачувани дескриптор.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "Додатку недостаје сачувани алгоритам WASM отиска.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "Додатку недостаје сачувана вредност WASM отиска.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "Додатку недостаје сачувани WASM садржај.",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "Артефакту додатка недостаје употребљив blake3 отисак.",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "Отисак мора да користи подржан формат <algorithm>:<hex>.",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "Подешене крајње тачке индексера нису могле да се разреше.",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "Изабрани профил Newznab провајдера није важећи.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Овај додатак није доступан у каталогу додатака.",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "Додатак више нема издање компатибилно са овом верзијом Scryer-а.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Овај додатак више није инсталиран.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "Званични NZBgeek додатак није доступан за прелазак са уграђеног индексера.",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Садржај премашује највећу величину.",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "Садржај је превелик да би се проверила његова декомпресована величина.",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "Овај тип провајдера је резервисан за сопствени код.",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND":
    "Конфигурација проксија није пронађена.",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Прокси је искључен за овај клијент за преузимање.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "Величина артефакта издања додатка мора бити већа од нуле.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "Артефакт издања додатка мора да садржи wasm_digests.",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "Издање додатка има дуплиране редове варијанте и кодирања артефакта.",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "Издање додатка има неважећи max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "Издање додатка има неважећи min_scryer_version.",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "Издање додатка има min_scryer_version већи од max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE":
    "Издање мора да садржи бар један артефакт.",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID":
    "Верзија издања додатка није важећа.",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "Додатак наводи исту верзију издања више пута.",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "Додатак тражи могућност host-process, која је резервисана за званичне додатке.",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "Недостаје обавезно подешавање додатка.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "Овај додатак није инсталиран.",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "Каталог пакета правила се променио током преузимања.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "Пакет правила садржи дуплирани ID правила.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES":
    "Пакет правила не садржи правила.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "Пакет правила садржи правило коме недостају обавезна поља.",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "Пакет правила не одговара ID-ју и верзији из каталога.",
  "error.reason.PLUGIN_RULE_PACK_EMPTY":
    "Пакет правила има празно обавезно поље.",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "Каталог додатака наводи исти ID пакета правила више пута.",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "Пакет правила има неважећи min_scryer_version.",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND": "Пакет правила није пронађен.",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "Пакет правила нема компатибилан артефакт.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "Издање пакета правила мора да садржи rule_pack_digests.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "Пакет правила наводи исту верзију издања више пута.",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "Изабрани артефакт пакета правила има неподржано кодирање.",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "Пакет правила користи неподржану верзију шеме.",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "Додатак има неважећи sdk_constraint.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "Изабрани артефакт додатка није величине коју наводи каталог.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "Изабрани артефакт додатка је превелик да би се проверио.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "Изабрани артефакт додатка има неподржано кодирање.",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "Непознато подешавање додатка.",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID":
    "Неважећа вредност подешавања додатка.",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "Провера потписа додатака није уграђена у ово циљно издање.",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "Репозиторијум потписника додатка не одговара његовом изворном репозиторијуму.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "Подешавања провајдера титлова морају бити JSON објекат.",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "Провајдеру титлова недостаје обавезно везивање за хост.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "Улазна путања титла мора да наводи датотеку.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE":
    "Улаз титла премашује ограничење величине.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG":
    "Улаз титла премашује ограничење трајања.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "Путања за синхронизацију титла мора да наводи датотеку.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "Излаз додатка за синхронизацију титлова није обична датотека.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "Излаз додатка за синхронизацију титлова излази ван излазне фасцикле.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "Додатак за синхронизацију титлова вратио је неочекивану излазну путању.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "Излаз синхронизације титлова премашује ограничење величине.",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "Тест везе није подржан за овај тип клијента.",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "Овај тип додатка није подржан за уграђену припрему.",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "Овај тип додатка није подржан за уграђено враћање.",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "Овај тип додатка није подржан за уклањање током рада.",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "Овај тип додатка није подржан за инсталацију или ажурирање током рада.",
  "error.reason.PLUGIN_URL_INVALID":
    "URL није важећи; мора да користи http или https.",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "Отисак користи неподржан алгоритам.",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "WASM артефакт додатка је већи од ограничења од 128 MiB.",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Zstd компресија додатака није уграђена у ово циљно издање.",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Zstd декомпресија додатака није уграђена у ово циљно издање.",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "Овај клијент не подржава преузимање артефаката.",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "Кодирање кешираног JPEG-а није доступно.",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "Категорија може имати највише 255 бајтова, без контролних знакова.",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "Откривање рутирања клијента није подржано.",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "Овај анализатор не подржава избор наслова диска.",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND":
    "Конфигурација индексера није пронађена.",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Подешавања индексера су се променила током провере; поново учитајте и покушајте опет.",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "За тражени slug пронађено је више наслова.",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT":
    "Изаберите клијент за преузимање.",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "Овај анализатор не подржава структурну дијагностику.",
  "error.reason.QUALITY_FILE_NOT_FOUND": "Изабрана датотека није пронађена.",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "Процена бодова датотеке није успела; задржана је претходна процена.",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "Улазни подаци за бодовање датотеке су се променили; освежите поново.",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND":
    "Медијска датотека није пронађена.",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND": "Наслов медија није пронађен.",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "Освежавање бодова припада другом кориснику.",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL":
    "Ред чекања за освежавање бодова је пун.",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "Корисник освежавања бодова више не постоји.",
  "error.reason.QUALITY_SEASON_NOT_FOUND": "Изабрана сезона није пронађена.",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "Изаберите од 1 до 1000 датотека, сезона или наслова.",
  "error.reason.QUALITY_TITLE_NOT_FOUND": "Изабрани наслов није пронађен.",
  "error.reason.RELEASE_TOKEN_EXPIRED":
    "Резултати претраге су истекли. Претражите поново.",
  "error.reason.RELEASE_TOKEN_INVALID":
    "Избор издања није могао да се провери. Претражите поново.",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED":
    "Прављење механизма правила захтева није успело.",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED": "Обавезно поље је празно.",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "Рок задржавања мора бити од 1 до 3650 дана (десет година) или трајан.",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "Врста медија библиотеке не одговара траженој врсти медија.",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND": "Библиотека није пронађена.",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "Не смете да читате одлуку о овом захтеву.",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "Захтеви за медије морају да садрже спољне SMG идентификаторе.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "ID захтева за медије је обавезан.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND":
    "Захтев за медије није пронађен.",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Ово правило чита податке о одређеним особама, па за његово чување треба дозвола за управљање дозволама. Замолите администратора да га сачува или препишите правило без тих података.",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "Захтев може имати највише 16 ознака.",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED":
    "Процена правила није успела.",
  "error.reason.REQUEST_RULE_COMPILE_FAILED": "Превођење правила није успело.",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED":
    "Провера правила није успела.",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND":
    "Пробна библиотека није пронађена.",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND":
    "Пробни подносилац захтева није пронађен.",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND":
    "Скуп правила захтева није пронађен.",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG":
    "Ознака може имати највише 64 знака.",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "Ознака садржи неподржан знак; користите слова, цифре, '.', '_', '-' или размаке.",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "Ознака не сме бити празна.",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "Ознака не сме да почиње резервисаним префиксом 'scryer:'.",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "Аутоматска ажурирања пакета правила захтевају стабилну закрпу на инсталираној major/minor верзији.",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "Инсталација уграђеног пакета правила сукобила се са другом променом.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "Уграђени TRaSH пакет не садржи шаблоне.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID":
    "Неважећи уграђени TRaSH пакет.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "Уграђени TRaSH пакет има неподржан идентитет или шему.",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "Дуплирана застарела правила локалитета не могу да се усвоје за овај шаблон.",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "Копирање праћеног правила захтева искључивање његовог извора.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "За искључивање изворног правила потребно је правило из ког се копира.",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "Укључени шаблони морају бити јединствени чланови изабраног пакета.",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "Епизода не може да се изабере при тестирању правила за филм.",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE":
    "Епизода не припада овом наслову.",
  "error.reason.RULE_EPISODE_NOT_FOUND": "Епизода није пронађена.",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "При тестирању правила за серију или аниме потребна је епизода.",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE":
    "Прављење механизма правила није успело.",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "Језици индексера су превелики за преглед бодовања.",
  "error.reason.RULE_INPUT_RETIRED": "Правило користи повучено улазно поље.",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "Овим правилом управља поједностављено подешавање. Промените подешавање уместо директног уређивања правила.",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "Управљани TRaSH Guides пакети локалитета користе унапред задату политику локалитета и не могу да се филтрирају.",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "Управљана или праћена правила морају се копирати пре уређивања.",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "Медијска датотека не обухвата ову епизоду.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Ова медијска датотека није пронађена у наслову.",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "Само једно укључено правило може да користи искључиву групу.",
  "error.reason.RULE_PACK_ALREADY_INSTALLED":
    "Овај пакет правила је већ инсталиран.",
  "error.reason.RULE_PACK_FACET_INVALID":
    "Врста медија пакета правила није важећа.",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "Инсталација пакета правила сукобила се са другом променом.",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "Дуплирани ID шаблона приоритета у пакету правила.",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "Подешавања пакета правила упућују на непознат или уклоњен шаблон.",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED":
    "Дуплирани ID шаблона у пакету правила.",
  "error.reason.RULE_PACK_UPDATE_INVALID":
    "Ажурирање пакета правила мора бити новија верзија.",
  "error.reason.RULE_PACK_UP_TO_DATE": "Пакет правила је већ ажуран.",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "Верзија или отисак пакета правила не одговара провереном издању из каталога.",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "Преглед не може истовремено да уређује и копира правило.",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "Преглед захтева нацрт или сачувани скуп правила.",
  "error.reason.RULE_PUBLISHED_INVALID":
    "Време објављивања мора бити временска ознака у формату RFC 2822 или RFC 3339.",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "Назив издања је превелик за преглед бодовања.",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED":
    "Правила из овог пакета не могу да се копирају.",
  "error.reason.RULE_SET_FIELD_REQUIRED":
    "Мора се навести бар једно поље скупа правила.",
  "error.reason.RULE_SET_NOT_FOUND": "Скуп правила није пронађен.",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK":
    "Скуп правила не прати ниједан пакет правила.",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE":
    "Величина у бајтовима не може бити негативна.",
  "error.reason.RULE_SOURCE_INVALID": "Извор правила није важећи.",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "Извор правила користи повучена поља.",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "Сачувана медијска датотека бодује се према сопственој величини и подацима из листинга; улази величине и листинга важе само за назив издања.",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "Филтер ознака важи само за управљане скупове правила.",
  "error.reason.RULE_TARGETS_PERSON":
    "Правила захтева не могу да циљају особу.",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "Тестирање сачуваног правила не може да укључује контекст нацрта, уређивања или копирања.",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "Тестирајте назив издања или сачувану медијску датотеку, не оба.",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "Потребни су наслов и назив издања или сачувана медијска датотека.",
  "error.reason.RULE_TITLE_REQUIRED": "Наслов је обавезан.",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "Ово правило прати пакет заједнице. Мењајте његова подешавања преко праћеног пакета да би измене чланства остале атомичне или га копирајте да бисте прилагодили садржај.",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "Аутоматска ажурирања праћеног пакета правила су искључена.",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "Праћени пакет правила се променио; поново учитајте и покушајте опет.",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND":
    "Праћени пакет правила није пронађен.",
  "error.reason.RULE_TRACKED_RULE_REQUIRED": "Недостаје праћено правило.",
  "error.reason.RULE_VALIDATION_ERROR": "Грешка провере правила.",
  "error.reason.RULE_VALIDATION_FAILED": "Провера правила није успела.",
  "error.reason.RULE_VERSION_INVALID":
    "Верзија није важећа семантичка верзија.",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE":
    "Број гласова не може бити негативан.",
  "error.reason.SCRIPTS_SCHEDULE_INVALID": "Распоред скрипте није важећи.",
  "error.reason.STANDBY_NOT_FOUND": "Овај сачувани кандидат више не постоји.",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "Овај сачувани кандидат више није доступан. Освежите листу и покушајте поново.",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "Сачувано издање није могло да се стави у ред чекања. И даље је доступно за нови покушај.",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "Ово издање је на листи блокираних за наслов. Уклоните га са листе блокираних да бисте га ставили у ред чекања.",
  "error.reason.STANDBY_ALREADY_ACTIVE":
    "Ово издање је већ у реду чекања за преузимање.",
  "error.reason.STANDBY_TITLE_BUSY":
    "Друга претрага или радња у реду чекања за овај наслов је у току. Покушајте поново када се заврши.",
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET":
    "Налог нема постављену лозинку.",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "Непозната тврдња о могућности извршиоца.",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "Администратор је онемогућен преко SCRYER_DISABLE_DEFAULT_ADMIN; уклоните то подешавање и поново покрените пре коришћења подразумеваног администратора.",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED":
    "Лозинка администратора је обавезна.",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET захтева SCRYER_ADMIN_PASSWORD или SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED":
    "Корисничко име администратора је обавезно.",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN захтева још једног укљученог локалног пуног администратора са употребљивом лозинком.",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Anonymous је резервисано за приписивање у ревизији без аутентификације.",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Сесија аутентификације је поништена.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "Овај пакет резервне копије је шифрован и захтева лозинку.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "Ова резервна копија садржи нешто осим датотека и фасцикли, па не може да се врати.",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID":
    "Пакет резервне копије није важећи.",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND":
    "Пакет резервне копије није пронађен.",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "Нема довољно слободног простора на диску за распакивање ове резервне копије ради враћања.",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "Пакет резервне копије се још прави.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "Табеле резервне копије не одговарају ономе што ова верзија Scryer-а може да врати.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "Ова резервна копија садржи више ставки него што Scryer резервна копија има, па не може да се врати.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "Манифест контролних збирова резервне копије је непотпун.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH":
    "Контролни збир резервне копије се не подудара.",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED":
    "Резервна копија није могла да се направи.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "Непознат субјект преузимања резервне копије.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "Назив датотеке у токену за преузимање резервне копије не одговара захтеву.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID":
    "Неважећи токен за преузимање резервне копије.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "Неважећа врста токена за преузимање резервне копије.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Субјект токена за преузимање резервне копије не одговара извршиоцу.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "Субјект токена за преузимање резервне копије је празан.",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "Метаподаци шифровања резервне копије нису важећи.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "Извоз резервне копије захтева подешен главни кључ за шифровање.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "Извоз резервне копије захтева лозинку која није празна.",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID":
    "Неважећи назив датотеке резервне копије.",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "Ова верзија формата резервне копије није подржана.",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID":
    "Манифест резервне копије није важећи.",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING":
    "Недостаје манифест резервне копије.",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND":
    "Метаподаци резервне копије нису пронађени.",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "Путања дела резервне копије излази ван корена пакета.",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "Путања дела резервне копије мора бити обична датотека.",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "Путања дела резервне копије не може да се прочита.",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "За пуне резервне копије потребна је лозинка резервне копије.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID":
    "Садржај тајни у резервној копији није важећи.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING":
    "Недостаје садржај тајни у резервној копији.",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "Почетни администратор нема употребљиве акредитиве.",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "Нови почетни администратор захтева SCRYER_ADMIN_PASSWORD или SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "Статус пријаве не може да се промени за тренутног корисника.",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Администратор не може да се направи док је SCRYER_DISABLE_DEFAULT_ADMIN true.",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER":
    "Тренутни корисник не може да се обрише.",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "Подразумевани администратор не може да се обрише; уместо тога онемогућите његову пријаву.",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "Последњи пуни администратор не може да се обрише.",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "Последњем пуном администратору не могу да се смање овлашћења.",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "Администратор не може да се онемогући без још једног употребљивог администратора.",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "Последњи употребљиви пуни администратор не може да се онемогући.",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Администратор не може да се обезбеди ни изабере док је SCRYER_DISABLE_DEFAULT_ADMIN true.",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "Не можете уклонити сопствени приступ управљању корисницима или дозволама.",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "Не можете ресетовати сопствене факторе аутентификације.",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "Кључ за потписивање преузимања резервне копије не може да се утврди за овог корисника.",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "Кључ за потписивање кандидата издања не може да се утврди за овог корисника.",
  "error.reason.SECURITY_CONNECTION_DISABLED":
    "Ова веза за пријаву је онемогућена.",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "Ова веза за пријаву није подешена за спољну пријаву.",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "Није могло да се додели Scryer корисничко име за спољни налог.",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "Неважећи акредитиви.",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE": "Акредитиви нису доступни.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT":
    "Тренутна лозинка није тачна.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID":
    "Неважећа тренутна лозинка.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED":
    "Тренутна лозинка је обавезна.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "За поновну аутентификацију потребна је тренутна лозинка.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "Откривљиви приступни кључ се променио током аутентификације.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "Откривљиви приступни кључ не припада утврђеном кориснику.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Откривљиви приступни кључ није пронађен.",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "Emby налог је већ повезан или позван.",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby веза нема проверен идентитет сервера.",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Пријава преко Emby Connect-а је онемогућена за ову везу.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Emby позивнице захтевају сачуван API кључ интеграције.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Emby позивнице захтевају избор Emby корисника из бирача.",
  "error.reason.SECURITY_EMBY_SIGN_FAILED": "Пријава на Emby није успела.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "Заглавље шифроване резервне копије је скраћено.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "Заглавље метаподатака шифроване резервне копије је скраћено.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "Метаподаци шифроване резервне копије су скраћени.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "Дужина садржаја шифроване резервне копије није важећа.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "Дужина садржаја шифроване резервне копије је скраћена.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "Садржај шифроване резервне копије је скраћен или није важећи.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "Ова верзија шифроване резервне копије није подржана.",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "Спољно управљани корисници не могу да поставе Scryer лозинку.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED":
    "Спољни налог је онемогућен.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "Спољни налог је онемогућен и мора да га поправи администратор.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Спољни налог није пронађен.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED":
    "Спољни налог није позван.",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "Израчунавање следећег дана резервне копије није успело.",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "Дешифровање пакета резервне копије није успело: погрешна лозинка или оштећени подаци.",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "Извођење кључа за шифровање резервне копије из лозинке није успело.",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Завршетак аутентификације откривљивим приступним кључем није успео.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "Завршетак аутентификације приступним кључем није успео.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "Завршетак регистрације приступног кључа није успео.",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Идентификација аутентификације откривљивим приступним кључем није успела.",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "Утврђивање подешеног локалног времена резервне копије није успело.",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Покретање аутентификације откривљивим приступним кључем није успело.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "Покретање аутентификације приступним кључем није успело.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "Покретање регистрације приступног кључа није успело.",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "Jellyfin налог је већ повезан или позван.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "Овлашћење Jellyfin везе се променило.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "Jellyfin веза није доступна.",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Неважећи Jellyfin акредитиви.",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Jellyfin позивнице захтевају избор Jellyfin корисника из бирача.",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Jellyfin позивнице захтевају сачуван Jellyfin API кључ да би Scryer утврдио непроменљиви ID корисника.",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "Овлашћење Jellyfin повезивања се променило.",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID":
    "ID Jellyfin корисника није важећи.",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Провера Jellyfin корисника није успела.",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "Последња спољна пријава не може да се раскине без локалне лозинке или приступног кључа.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "Изазов за проверу пријаве је већ искоришћен.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "Изазов за проверу пријаве је истекао.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "Изазов за проверу пријаве је поништен.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "Изазов за проверу пријаве није доступан.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "Корисник провере пријаве није доступан.",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "Неисправно формиран токен за преузимање резервне копије.",
  "error.reason.SECURITY_MALFORMED_TOKEN": "Неисправно формиран токен.",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING":
    "Ручна резервна копија је већ у току.",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "Нова лозинка мора да се разликује од привремене лозинке.",
  "error.reason.SECURITY_NOT_ENABLED":
    "Овај провајдер пријаве није укључен за ову намену.",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE":
    "OAuth клијент није доступан.",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "OAuth одобрење не испуњава услове за Jellyfin повезивање.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "OAuth токени не могу да носе могућности извршиоца.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "OAuth токени не могу да носе дозволе апликације.",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID":
    "Неважеће тврдње OAuth токена.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "Аутентификација приступним кључем није подешена.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "Неважећи садржај одговора аутентификације приступним кључем.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "Аутентификација приступним кључем није доступна док је пријава преко обрасца искључена.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "Изазов приступног кључа не припада тренутном кориснику.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Изазов приступног кључа не припада овој провери пријаве.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED":
    "Изазов приступног кључа је истекао.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "Изазов приступног кључа није везан за извршиоца.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "Изазов приступног кључа није поступак аутентификације.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND":
    "Изазов приступног кључа није пронађен.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "Изазов приступног кључа није поступак регистрације.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "Сесија изазова приступног кључа је поништена.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "Изазов приступног кључа је сачувао поступак аутентификације.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "Изазов приступног кључа је сачувао поступак регистрације.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "Изазов приступног кључа има неочекивану намену аутентификације.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "Изазов приступног кључа има неочекивану намену регистрације.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "Приступни кључ се променио током аутентификације.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "Приступни кључ не припада кориснику изазова.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Приступни кључ не припада овој провери пријаве.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "Приступни кључ са овим ID-јем акредитива је већ регистрован.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Приступни кључ није пронађен.",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "Фактор приступног кључа више није доступан.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "Изазов поновне аутентификације приступним кључем припада другом кориснику.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Поновна аутентификација приступним кључем није доступна за овај налог.",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "Неважећи садржај одговора регистрације приступног кључа.",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "Неважеће тврдње токена за промену лозинке.",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "Неподржана верзија хеша лозинке.",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "Лозинка мора имати најмање {{minLength}} знакова.",
  "error.passwordLengthRequirement":
    "Лозинка не испуњава подешени захтев за дужину.",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Поновна аутентификација лозинком није доступна за овај налог.",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "Лозинка је обавезна.",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "Plex налог је већ повезан или позван.",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Plex позивнице захтевају избор Plex корисника из бирача.",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Plex позивнице захтевају сачуван Plex токен да би Scryer утврдио непроменљиви ID корисника.",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "Пре коришћења Plex-а за аутентификацију потребно је откривање Plex сервера.",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "Припремљена фасцикла резервне копије садржи неподржану ставку.",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "Пријавом recovery-admin управља окружење.",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "Корисником recovery-admin управља се споља и не може да се поправи за локалну пријаву.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "Кандидат издања је истекао; претражите поново.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "Токен кандидата издања има празан опсег скупа епизода.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "Неважећа врста токена кандидата издања.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "Токену кандидата издања недостаје ID опсега колекције.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "Токену кандидата издања недостаје ID опсега епизоде.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "Токену кандидата издања недостаје ID опсега скупа епизода.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "Токену кандидата издања недостаје ID опсега филма серије.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "Токен кандидата издања захтева наговештај извора.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "Токен кандидата издања захтева наслов извора.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "Опсег токена кандидата издања не одговара захтеву.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Субјект токена кандидата издања не одговара извршиоцу.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "Наслов токена кандидата издања не одговара захтеву.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "Токен кандидата издања има непознат опсег.",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "Издање пријављује мање донора од минимума за овај индексер.",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "Тражени фактор провере пријаве није доступан.",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "Корисничко име recovery-admin је резервисано за опоравак инстанце.",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Ограничени токени аутентификације не могу да носе могућности извршиоца.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME је у сукобу са постојећим корисничким именом; користите тачно сачувано писање.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME мора да именује локалног администратора који није резервисан.",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "Изабрани почетни налог мора већ бити укључени локални пуни администратор; за закључане налоге користите опоравак.",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "Изабрани Emby корисник није пронађен на подешеном серверу.",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "Изабрани Jellyfin корисник није пронађен на подешеном серверу.",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "Изабрани Plex корисник није пронађен на подешеном налогу.",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "Трајање сесије мора бити од 1 до 365 дана.",
  "error.reason.SECURITY_TOKEN_INVALID": "Неважећи токен.",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS":
    "Субјект токена више не постоји.",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN": "Непознат субјект токена.",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED": "TOTP је већ укључен.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "TOTP изазов је истекао или не постоји. Пријавите се поново.",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "Изазов за укључивање TOTP-а је истекао.",
  "error.reason.SECURITY_USERNAME_REQUIRED": "Корисничко име је обавезно.",
  "error.reason.SECURITY_USER_ALREADY_EXISTS": "Овај корисник већ постоји.",
  "error.reason.SECURITY_USER_NOT_FOUND": "Корисник није пронађен.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Сопствену лозинку промените у свом профилу, не у управљању корисницима.",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID": "Неважећи v2 хеш лозинке.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "Веза провереног спољног идентитета не одговара траженој вези.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "Провајдер провереног спољног идентитета не одговара траженом провајдеру.",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED":
    "Немате дозволу за ову радњу.",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Завршено преузимање није пронађено.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "Клијенту за преузимање је додељен прокси који је искључен.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "ID ставке клијента за преузимање је обавезан.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Овај клијент за преузимање користи прокси који више не постоји. Изаберите му други прокси.",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED":
    "Немате приступ овој библиотеци.",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS":
    "Операција одржавања је у току.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG није вратио метаподатке за овај филм.",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED":
    "Потребан је идентитет наслова.",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE":
    "ID-јеви наслова морају бити позитивни.",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "Интервал провере прибављања мора бити најмање 1 секунда.",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "Прагови прибављања не могу бити негативни.",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "Интервал пролаза прибављања мора бити најмање 1 секунда.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "Подешавања специфична за аниме захтевају аниме библиотеку.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "Подешавања специфична за аниме захтевају опсег anime.",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Scryer не препознаје тај језик звука.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "Аутоматске резервне копије захтевају кључ резервне копије.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "Кључ аутоматске резервне копије не може да се обрише док су аутоматске резервне копије укључене. Прво искључите аутоматске резервне копије.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "Кључ аутоматске резервне копије не може у истом захтеву да се замени и обрише.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "Кључ аутоматске резервне копије мора имати најмање 8 знакова који нису размаци.",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID":
    "Путања резервне копије мора бити фасцикла.",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE":
    "У путању резервне копије не може да се пише.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "Овај профил квалитета не може да се уклони јер је глобални подразумевани.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "Овај профил квалитета не може да се уклони јер га библиотека дозвољава за захтеве.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "Овај профил квалитета не може да се уклони јер га користи библиотека.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "Овај профил квалитета не може да се уклони јер је подешен за врсту медија.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "Овај профил квалитета не може да се уклони јер га користе захтеви за медије на чекању.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "Овај профил квалитета не може да се уклони јер га користе наслови.",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "Поуздани проксији не могу истовремено да се сачувају и ресетују.",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "Колоне приказа каталога морају да одговарају сачуваној класи уређаја и врсти медија.",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "Пакет поузданих сертификата не садржи читљив X.509 сертификат.",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "Промените подразумевану лозинку администратора пре укључивања пријаве преко обрасца.",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "Подесите укључену пријаву пуног администратора пре укључивања пријаве преко обрасца.",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "Горња граница опсега усклађивања по циклусу мора бити најмање 1.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Ова врста медија нема подразумевану библиотеку.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "Подразумевана доступност филма мора бити announced, in_cinemas или released.",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED":
    "ID профила одлагања је обавезан.",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "Профил одлагања наводи непознату библиотеку.",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND":
    "Профил одлагања није пронађен.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Свака ставка рутирања клијената за преузимање мора да наведе клијент за преузимање.",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "Свака ставка поузданог сертификата мора да садржи тачно један X.509 сертификат.",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY":
    "Прављење фасцикле резервне копије није успело.",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "Рашчлањивање завршног PEM садржаја поузданог сертификата није успело.",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "Рашчлањивање PEM блока поузданог сертификата није успело.",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "Уклањање пробне датотеке у путањи резервне копије није успело.",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "Пријава преко обрасца не може да се искључи док је SCRYER_DISABLE_DEFAULT_ADMIN true, јер рад без пријаве користи подразумевани администраторски налог; прво уклоните то подешавање и поново покрените.",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "Број дана задржавања историје мора бити најмање 1.",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "Највећа величина кеша слика мора бити најмање 1 MiB.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Свака ставка рутирања индексера мора да наведе индексер.",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "Језик мора бити код језика од највише 16 слова, цифара или цртица.",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED":
    "Немате приступ овој библиотеци.",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND": "Библиотека није пронађена.",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "Ограничење је обавезно и мора бити веће од нуле.",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "Потребна је бар једна промена медијских подешавања.",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "Језик метаподатака мора бити eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces или rus.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "„Прати специјале и OVA“ је доступно само за аниме библиотеке.",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "Подешавања табеле филмова не могу да садрже колону епизода.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "Подешавања доступности филма захтевају библиотеку филмова.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "Подешавања доступности филма захтевају опсег movie.",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "Тржиште издавања филма мора бити двословни ISO-3166 код земље.",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "Интерпретер мора бити апсолутна путања или име команде без раздвајача путање.",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "Боја мора бити хексадецимална боја #RRGGBB.",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "Најмања дужина лозинке мора бити најмање 8.",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "Група дозвола није важећа: њен бројчани ID групе је ван опсега.",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Изаберите персону када ово подешавање не наслеђује глобално.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "„Упиши .plexmatch при увозу“ је доступно само за серије и аниме.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "„Упиши .plexmatch при увозу“ је доступно само за библиотеке серија и анимеа.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED": "Профил квалитета је обавезан.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Изаберите профил квалитета када ово подешавање не наслеђује глобално.",
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Два ID-ја профила квалитета разликују се само по величини слова.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Овај ID профила квалитета је двосмислен јер се ID-јеви профила разликују само по величини слова.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "ID профила квалитета је обавезан.",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND":
    "Профил квалитета није пронађен.",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN":
    "Профил квалитета је непознат.",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "Путања корпе за отпатке није безбедна или се преклапа са управљаним медијима.",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "Задржавање у корпи за отпатке мора бити од 1 до 3650 дана.",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Профил квалитета за захтеве је непознат.",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "Заштитни интервал поновног усклађивања не може бити негативан.",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED":
    "Путања коренске фасцикле је обавезна.",
  "error.reason.SETTINGS_ROOT_REQUIRED":
    "Потребна је бар једна коренска фасцикла.",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Фасцикле сезона важе само за библиотеке серија и анимеа.",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "Шаблони фасцикли сезона подржани су само за серије и аниме.",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "Трајање сесије мора бити од 1 до 365 дана.",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "Ова вредност подешавања није важећа. Маска дозвола прима окталан број од 3 или 4 цифре.",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "Извор је обавезан.",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "Најмањи бодови титлова у процентима морају бити од 0 до 100.",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "Интервал претраге титлова мора бити најмање 1 сат.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "Највећи помак синхронизације титлова не може бити негативан.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "Прагови синхронизације титлова у процентима морају бити од 0 до 100.",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "Редослед колона табеле мора бити 0 или више.",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED":
    "Колона табеле није подржана.",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "Освежавање кеша слика наслова је већ у току.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "Пакет поузданих сертификата мора да садржи X.509 сертификате кодиране у PEM.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "Пакет поузданих сертификата сме да садржи само PEM блокове X.509 сертификата.",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "Бар једна врста медија мора остати видљива.",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED":
    "Бар једна врста медија мора остати укључена.",
  "error.reason.SETTINGS_FACET_DISABLED":
    "Ова врста медија је искључена за ову инстанцу.",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "Подешавања колона табеле наводе исту колону више пута.",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "Немате дозволу да видите профиле квалитета.",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "Немате дозволу да видите подешавања корпе за отпатке.",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "Немате дозволу да видите подешавања провере.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "Додатак за архиве не подржава овај формат архиве титлова.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "Излаз додатка за архиве изашао је ван коренске фасцикле излаза.",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "Архива титлова не садржи подржану датотеку титла.",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "Датотека је премала за хеш датотеке титла.",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND":
    "Медијска датотека није пронађена.",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "Није подешен ниједан укључен провајдер титлова.",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "Пратећа датотека титла не сме бити симболичка веза.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "Архива титлова садржи превише датотека.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "Архива титлова има више једнако рангираних датотека титлова.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "Артефакти титлова садрже превише датотека.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "Артефакт титла прекорачује ограничења угнежђивања или улаза.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "Артефакт титла се распакује преко ограничења од 128 MiB.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "Неподржан формат артефакта титла.",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED":
    "Неподржан формат титла.",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "Неважећи код језика титла.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Ниједан инсталиран додатак за титлове не обрађује овај тип провајдера.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "Мора се навести бар једно поље конфигурације провајдера титлова.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "Подешавања провајдера титлова морају бити важећи JSON објекат.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "Назив конфигурације провајдера титлова не сме бити празан.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Конфигурација провајдера титлова није пронађена.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Овај провајдер титлова није подешен.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "Тип провајдера титлова не сме бити празан.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "Пратећа датотека титла се променила током провере садржаја.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "Пратећа датотека титла прекорачује ограничење величине за проверу садржаја.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "Пратећа датотека титла мора бити обична датотека.",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "Наслов није пронађен.",
  "error.reason.TITLE_NOT_FOUND": "Наслов није могао да се пронађе.",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "Претрага животног циклуса захтева прихваћену потврду за покретање посла прибављања.",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "Ручно чишћење захтева наслов и врсту медија.",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "Преузимање чека усклађивање поновног покушаја.",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "Веза преузимања се променила током поновног покушаја; потребно је усклађивање.",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "Ово преузимање још нема стабилан идентитет; његови извори остају задржани.",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "Поновни покушај преузимања више не поседује овај посао.",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Слање преузимања није могло да се пронађе.",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND": "Увоз није могао да се пронађе.",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "Увоз се променио док је тражено ослобађање његових извора; освежите ред чекања.",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "Преузимање за поновни покушај увоза није могло да се пронађе.",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "Ово преузимање се још увози; ослободите његове изворе када се увоз заврши.",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "Други увоз овог преузимања држи његове изворе; освежите ред чекања.",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND":
    "Операција није могла да се пронађе.",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "Поновни покушај са лозинком чека усклађивање; веза је сачувана.",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "Одговор поновног покушаја припада другом преузимању; потребно је усклађивање.",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "Одговор поновног покушаја је у сукобу са уоченим напретком; потребно је усклађивање.",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "Чишћење извора већ поседује ово преузимање.",
  "error.ruleUnknownInputPath":
    "Непозната улазна путања правила: {{path}}. Изаберите документовано поље.",
  "error.ruleDynamicInputPath":
    "Ова улазна путања правила не може да се разреши статички: {{path}}. Наведите поље директно.",
  "error.rulePackageRequired": "Правило мора да декларише свој додељени пакет.",
  "error.ruleInputImportUnsupported":
    "Позивајте се на input правила директно уместо да га увозите под другим именом.",
  "error.ruleActionValueNotLiteral":
    "Доделите овој глави обичан литерал: стринг под наводницима, цео број за set_lease_days или листу стрингова под наводницима за главе ознака и језика звука.",
  "error.ruleActionValueInvalid":
    "Вредност ове главе није важећа: име не може бити празно, ознаке морају бити важећи називи ознака, рок задржавања је од 0 до 3650 дана, а вредности праћења и језика морају бити оне које Scryer нуди.",
  "error.ruleActionUnknownQualityProfile":
    "Ниједан профил квалитета нема ово име, па правило не може да га примени.",
  "error.ruleActionUndefinedTag":
    "Ова ознака није дефинисана у Подешавања › Ознаке, па се одбацује када се правило примени.",
  "settings.regoSnippet.shapeRequest":
    "Постави рок задржавања који одобрење уписује када чињеница важи.",
  "settings.regoSnippet.tagRequest":
    "Означи тражени наслов када чињеница важи.",
  "error.ruleHostHelperRedefined":
    "days_since обезбеђује Scryer и не може се поново дефинисати. Дајте свом помоћнику друго име.",
  "error.ruleUnreferencedRule":
    "Ово правило није радња и ништа друго у извору га не користи. Проверите правопис ако је требало да буде радња.",
  "error.ruleMatchRequired":
    "Дефинишите логичко правило match за овај упоређивач животног циклуса.",
  "error.ruleVoteRequired":
    "Дефинишите глас (approve, deny или manual), вредност која обликује одобрење или add_tags за ово правило захтева.",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "Изаберите радњу или низ радњи, не оба.",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED":
    "Изаберите радњу или низ радњи.",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "За прављење низа користите улаз низа радњи.",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "Верзија шеме низа радњи не може бити негативна.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "Корак уклањања из праћења прихвата само опцију потомака.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "Изаберите да ли корак уклањања из праћења обухвата потомке.",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "Корак профила квалитета прихвата само циљни профил.",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "Изаберите циљни профил квалитета за корак.",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "Корак претраге прихвата само услов претраге.",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "Изаберите услов претраге за корак.",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "Корак ознака прихвата само ознаке.",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED": "Изаберите ознаке за корак.",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "Овај корак радње не прихвата параметре.",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "Изаберите трајање рока задржавања за преглед или неограничен рок, не оба.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "Изаберите доступност: најављено, у биоскопима или објављено.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "Најмања доступност може да се постави само за филм.",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "Фасцикле сезона могу да се поставе само за серије или аниме.",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "Нумерисање издања може да се постави само за серије или аниме.",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "Нумерисање библиотеке може да се постави само за серије или аниме.",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "Напредно праћење може да се постави само за серије или аниме.",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "Изаберите бар једну сезону или филм серије за напредно праћење.",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "Користите напредно праћење за избор сезона или филмова серије.",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "Изаберите подржани језик метаподатака.",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "Изаберите највише 32 опције претраге.",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "Алијаси за претрагу морају имати од 1 до 200 знакова, без контролних знакова.",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "Изаберите подешену коренску фасциклу библиотеке.",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "Изаберите коренску фасциклу у библиотеци наслова.",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE":
    "Библиотека наслова није доступна.",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "Изаберите подржани језик претраге.",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID":
    "Конфигурација мора бити важећи JSON.",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "Конфигурација обавештења мора бити важећи JSON.",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "Укључите пријаву преко обрасца пре укључивања пријаве преко медијског сервера.",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "За ову операцију користите OAuth сесију.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING": "Фасцикла не постоји.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE":
    "Фасцикла не може да се прочита.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE":
    "Фасцикла не може да се отвори.",
  "error.reason.INTERFACE_RULE_ACTION_INVALID":
    "Дефиниција радње животног циклуса није важећа.",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID":
    "Пример за правило захтева није важећи.",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "Аутоматска претрага захтева наслов и, по жељи, сезону, без филтера тражених ставки.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE":
    "Изаберите апсолутну путању фасцикле.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY": "Изаберите фасциклу.",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED": "Унесите име фасцикле.",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "То име је резервисано и не може да се користи за фасциклу.",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    'Имена фасцикли не смеју да садрже / \\ : * ? " < > | ни контролне знакове.',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT":
    "Имена фасцикли не смеју да се завршавају тачком.",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "Имена фасцикли не смеју да почињу тачком, јер би фасцикла била скривена.",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG":
    "То име је предугачко за овај диск.",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "Овај диск не прихвата то име. Пробајте једноставније.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE":
    "Изаберите апсолутну путању фасцикле.",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "Фасцикла у којој сте више не постоји или није доступна.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "Путања у којој сте је датотека, а не фасцикла.",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "Датотека или фасцикла са тим именом већ постоји овде. Неки дискови не разликују велика и мала слова у именима.",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "Scryer нема дозволу да овде прави фасцикле. Проверите дозволе фасцикле за корисника под којим Scryer ради (PUID и PGID у Docker-у).",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "Овај диск је само за читање. Ако Scryer ради у Docker-у, проверите да волумен није монтиран само за читање (:ro).",
  "error.reason.FOLDER_CREATE_DISK_FULL":
    "Диск је пун или је квота складишта потрошена.",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "Ова фасцикла већ садржи највише подфасцикли које њен диск дозвољава.",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED":
    "Ова локација не подржава прављење фасцикли.",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "Диск или мрежно дељење не одговара. Проверите да ли је повезано и монтирано.",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer није могао да направи фасциклу. Детаљи су у дневнику сервера.",
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK":
    "Ставке филтера каталога не смеју бити празне.",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "Изаберите најмању оцену од 0 до 10.",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID":
    "Изаберите важеће ознаке каталога.",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID":
    "Најмања година не може бити већа од највеће.",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED": "Унесите кључ конфигурације.",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID":
    "Унесите важећи коначан број.",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS":
    "Наведите тачно једну вредност конфигурације.",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE":
    "Вредност конфигурације је ван дозвољеног опсега.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED":
    "Изаберите прилагођени посао за покретање.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "Идентификатор прилагођеног посла може да се користи само уз прилагођени посао.",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "Изаберите подржану врсту медија.",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK":
    "Ставке филтера откривања не смеју бити празне.",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "Изаберите важећи број резултата по одељку.",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK":
    "Изаберите одељак откривања за отварање.",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "Изаберите најмању оцену од 0 до 10.",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "Изаберите подржану површину откривања.",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "Најмања година не може бити већа од највеће.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND":
    "Клијент за преузимање није могао да се пронађе.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "Изабрани клијент за преузимање користи други тип провајдера.",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID":
    "Идентификатор преузимања није важећи.",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "Изаберите подржани тип догађаја у историји наслова.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "Сваки захтев мора имати јединствен кључ идемпотентности.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED":
    "Кључ идемпотентности је обавезан.",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "Изабрана библиотека има другу врсту медија.",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "Свака изворна коренска фасцикла може да се мапира само једном.",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "Мапирање има неусклађену врсту медија.",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "Мапирајте сваку изворну коренску фасциклу пре наставка.",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED":
    "Повежите извор или додајте мапирање.",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "Поново се повежите да бисте открили изворну коренску фасциклу пре мапирања.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "Мапирање извора захтева кључ и тип извора.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "Мапирање не одговара повезаном извору.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "Мапирање упућује на извор који није изабран.",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "Изаберите један Prowlarr извор.",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "Изаберите коренску фасциклу која припада изабраној библиотеци.",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "Сачекајте да се откривање извора заврши пре наставка.",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "Повежите бар један Arr или Prowlarr извор.",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "Унесите основни URL Arr инстанце.",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "Изаберите од 1 до 100 грешака индексера.",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "Пријавите се интерактивном сесијом да бисте наставили.",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "Изаберите једну политику епизода за листу серија или анимеа.",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "Изаберите важећа канонска изузећа.",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "Изаберите листу за изузимање.",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED":
    "Изаберите врсту медија за овај филтер листе.",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED":
    "Изаберите подржани изворни језик.",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC":
    "Овде могу да се прате само јавне листе.",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "Смањите број филтера најмање оцене.",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "Изаберите најмању оцену унутар скале извора.",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "Изаберите скалу за филтер оцене.",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "Изаберите подржани извор оцена.",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED":
    "Унесите вредност за филтер оцене.",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "Изаберите одредишну путању или коренску фасциклу, не оба.",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "Изаберите наслове или коренску фасциклу библиотеке.",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "Изаберите усклађене MFA захтеве за овај начин пријаве.",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "Изаберите MFA захтев за Jellyfin пријаву.",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND":
    "Правило животног циклуса није могло да се пронађе.",
  "error.reason.INTERFACE_METADATA_DATE_INVALID":
    "Унесите важећи датум метаподатака.",
  "error.reason.INTERFACE_METADATA_ID_INVALID":
    "Унесите важећи идентификатор метаподатака.",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND":
    "Канал обавештења није могао да се пронађе.",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "Изаберите подржани прокси протокол.",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "Изаберите подржани прокси провајдер.",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID":
    "Време чекања захтева мора бити позитивно.",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "Унесите идентификатор профила квалитета.",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "Унесите назив профила квалитета.",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "Унесите најмање 1 за најмањи број епизода које недостају за пакет.",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "Унесите проценат од 0 до 100 за пакете више сезона.",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "Додајте бар један ниво квалитета.",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "Унесите важећу вредност профила квалитета.",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "Додатни подаци издања морају бити JSON објекат.",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "Изаберите и сезону и епизоду.",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "Претрага филма серије не може да укључи сезону или епизоду.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "Ова претрага прима наслов, а не слободан текст. Претрагу слободним текстом покрените као интерактивну претрагу.",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "Изаберите наслов за претрагу издања.",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "Изаберите трајање рока задржавања или неограничен рок, не оба.",
  "error.reason.INTERFACE_RESERVED_TAG":
    "Резервисане ознаке мењајте преко опција наслова.",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED":
    "Враћање је доступно само пре завршетка подешавања.",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE":
    "Враћање није доступно за ову инсталацију.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "Поново прегледајте пакет за враћање пре наставка.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID":
    "Отпремљени пакет за враћање није важећи.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "Отпремљени пакет за враћање није пронађен. Поново прегледајте пакет.",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED": "Изаберите коренску фасциклу.",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "Изаберите субјект за изузећа епизода или сезона.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "Изаберите сачувано правило или несачувани упоређивач, не оба.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "Изаберите сачувано правило или наведите нацрт са његовом радњом.",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "Изаберите наслове или библиотеку, не оба.",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED":
    "Изаберите наслове или библиотеку за преглед.",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "Унесите извор правила за преглед овог упоређивача.",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "При избору субјеката изаберите наслове, без избора библиотеке.",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "Потврдите покретање уграђене shell скрипте.",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND":
    "Скрипта није могла да се пронађе.",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "Путања скрипте мора бити апсолутна.",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED":
    "Унесите путању датотеке скрипте.",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "Попуните поља потребна за овај распоред.",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "Направите нову скрипту да бисте користили други окидач.",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "Изаберите подржани тип скрипте накнадне обраде.",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "Прегледајте и потврдите датотеке титлова пре брисања.",
  "error.reason.INTERFACE_TAG_NOT_FOUND":
    "Ознака наслова није могла да се пронађе.",
  "error.reason.INTERFACE_TIMESTAMP_INVALID":
    "Унесите важећу временску ознаку.",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE":
    "Ова инсталација не испуњава услове за тражену надоградњу.",
  "error.libraryScanAlreadyRunning": "Скенирање библиотеке је већ у току.",
  "error.externalImportSessionGone":
    "Ова сесија увоза је истекла. Поново се повежите да бисте наставили.",
  "error.tagAlreadyExists": "Ознака са овим именом већ постоји.",
  "error.ruleTargetsPerson":
    "За коришћење поља подносиоца захтева у правилу потребно је управљање дозволама.",
  "error.rulePackUpToDate": "Овај пакет правила је већ ажуран.",
  "error.lifecycleArmCountMismatch":
    "Број кандидата се променио. Поново прегледајте и потврдите тренутни број.",
  "error.mfaStepUpRequired":
    "Провера за подешавања је истекла. Унесите код из апликације за аутентификацију да бисте наставили.",
  "error.reauthenticationRequired":
    "Потврдите свој идентитет да бисте наставили.",
  "error.rateLimited": "Превише захтева. Покушајте поново ускоро.",
  "error.authenticationRequired": "Пријавите се да бисте наставили.",
  "error.internal": "Интерна грешка сервера",
  "error.internalReference": "Интерна грешка сервера. ID референце: {{id}}",
  "error.disconnected": "Веза је прекинута",
  "httpRelease.refusal.detailsUnavailable":
    "Детаљи овог издања више нису доступни. Претражите поново да бисте га узели.",
  "httpRelease.refusal.live":
    "Ово издање је пренос уживо, који не може да се преузме.",
  "httpRelease.refusal.upcoming": "Ово издање још није објављено.",
  "httpRelease.refusal.removed": "Провајдер је уклонио ово издање.",
  "httpRelease.refusal.unsupportedTransport":
    "Ово издање није понуђено у облику који HTTP преузимач може да преузме.",
  "httpRelease.refusal.separateTracks":
    "Ово издање је понуђено само као одвојени аудио и видео записи, који не могу да се споје.",
  "httpRelease.refusal.noMediaResource":
    "Ово издање нема медијску датотеку за преузимање.",
  "httpRelease.refusal.noSubtitleResource":
    "За ово издање нису понуђени титлови на траженом језику.",
  "httpRelease.refusal.noAudioResource":
    "Ниједан медијски ресурс не задовољава захтеване језике звука.",
  "httpRelease.refusal.unsupportedAuth":
    "Овај ресурс захтева пријаву код провајдера, коју HTTP преузимач не може да обезбеди.",
  "httpRelease.refusal.unknownContainer":
    "Преузети садржај није препознат као подржани видео контејнер. Делимична датотека је сачувана.",
  "httpRelease.refusal.destinationExists":
    "Одредиште већ постоји. Постојеће датотеке нису дирнуте.",
  "httpRelease.refusal.publicationFailed":
    "Преузимање није могло безбедно да се смести на овај систем датотека. Делимична датотека је сачувана.",
  "httpRelease.refusal.recoveryUnverified":
    "Постојећи излаз није могао да се провери према овом преузимању. Сачуван је ради прегледа.",
  "palette.title": "Палета боја",
  "palette.description": "Изаберите изглед свог налога на свим уређајима.",
  "palette.scryerDefault": "Scryer подразумевана",
  "palette.slate": "Шкриљац",
  "palette.ocean": "Океан",
  "palette.forest": "Шума",
  "palette.plum": "Шљива",
  "palette.ember": "Жар",
  "palette.graphite": "Графит",
  "palette.papyrus": "Папирус",
  "palette.terminal": "Терминал",
  "palette.choose": "Изаберите палету боја",
  "palette.saveFailed":
    "Изглед није могао да се сачува. Враћен је претходни избор.",
  "titleDelete.refusal.selection": "Изаберите наслове без дупликата.",
  "titleDelete.refusal.busy": "Брисање је већ у току.",
  "titleDelete.refusal.preview": "Освежите преглед брисања и потврдите га.",
  "titleDelete.refusal.confirmation":
    "Упишите DELETE да бисте потврдили брисање.",
  "titleDelete.refusal.boundary":
    "Фасцикла наслова мора бити унутар коренске фасцикле библиотеке, а не сама коренска фасцикла.",
  "titleDelete.refusal.ownership":
    "Власништво фасцикле није могло да се провери. Датотеке су сачуване.",
  "titleDelete.refusal.layout":
    "Фасцикла или њен садржај нису безбедни за брисање као један наслов.",
  "titleDelete.refusal.unavailable":
    "Коренска фасцикла библиотеке није доступна. Вратите приступ и поново прегледајте.",
  "titleDelete.refusal.outsideRoots":
    "Путања датотеке је ван свих подешених коренских фасцикли библиотеке. Исправите коренске фасцикле библиотеке или фасциклу наслова и поново прегледајте.",
  "queue.attention.downloadPasswordRetry":
    "Поновни покушај преузимања са лозинком чека усклађивање. Уклоните ово преузимање ако клијент више нема посао.",
  "titleDelete.refusal.recycle":
    "Наслов је обрисан, али неке ставке у корпи за отпатке нису могле да се трајно уклоне.",
  "titleDelete.refusal.retry":
    "Чишћење каталога није успело. Набавите нов преглед пре поновног покушаја.",
  "settings.downloadClientHttpDownloadDir": "Фасцикла за преузимања",
  "settings.downloadClientHttpDownloadDirHelp":
    "Где се уписују завршене датотеке и њихови делимични делови, онако како их види Scryer. Scryer у њој држи ред чекања овог преузимача у фасцикли .scryer-http.",
  "settings.downloadClientHttpMaxConcurrentDownloads": "Истовремена преузимања",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "Колико издања се преузима истовремено (од 1 до 8).",
  "settings.downloadClientHttpMaxConnectionsPerHost": "Везе по хосту",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "Колико преузимања сме истовремено да преузима са истог сервера (од 1 до 8).",
  "settings.downloadClientHttpBandwidthLimit":
    "Ограничење пропусног опсега (KiB/s)",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "Ограничава преузимање на овој машини, заједничко за сва преузимања овог клијента. Празно или 0 значи без ограничења.",
  "settings.downloadClientTorboxApiKey": "API токен",
  "settings.downloadClientTorboxApiKeyHelp": "API токен TorBox налога.",
  "settings.downloadClientTorboxCachedOnly": "Само кеширано",
  "settings.downloadClientTorboxCachedOnlyHelp":
    "Одбија преузимања која TorBox већ нема у кешу.",
  "httpRelease.refusal.filePathInvalid":
    "Датотека у овом преузимању има путању која не може да се сачува унутар фасцикле преузимања.",
  "httpRelease.refusal.tooManyFiles":
    "Ово преузимање има више датотека него што једно преузимање сме да садржи.",
  "httpRelease.refusal.linkKeyInvalid":
    "Датотека у овом преузимању нема употребљиву референцу линка.",
  "httpRelease.refusal.linkSourceUnavailable":
    "Датотеци у овом преузимању потребан је линк који овај преузимач не може да добије.",
  "httpRelease.refusal.linkRefused":
    "Сервер је стално одбијао линкове за преузимање датотеке.",
  "httpRelease.refusal.linkUnavailable":
    "Ниједан линк за преузимање датотеке није постао доступан.",
  "httpRelease.refusal.diskFull":
    "Диск је остао без простора током преузимања датотеке.",
  "error.reason.TORBOX_TOKEN_REJECTED": "TorBox је одбио API токен.",
  "error.reason.TORBOX_PLAN_RESTRICTED":
    "TorBox пакет не укључује ову функцију.",
  "error.reason.TORBOX_ACTIVE_LIMIT":
    "TorBox налог је достигао ограничење активних преузимања.",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "TorBox налог је у периоду мировања и још не прихвата нова преузимања.",
  "error.reason.TORBOX_MONTHLY_LIMIT":
    "TorBox налог је достигао месечно ограничење преузимања.",
  "error.reason.TORBOX_HOURLY_LIMIT":
    "Достигнуто је ограничење нових TorBox преузимања по сату.",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "Ово преузимање је веће него што TorBox пакет дозвољава.",
  "error.reason.TORBOX_NOT_CACHED":
    "TorBox нема ово преузимање у кешу, а овај клијент прихвата само кеширана преузимања.",
  "error.reason.TORBOX_INVALID_TORRENT": "TorBox није могао да прочита торент.",
  "error.reason.TORBOX_INVALID_NZB": "NZB није могао да се прочита.",
  "error.reason.TORBOX_DUPLICATE_ITEM":
    "Ово преузимање је већ на TorBox налогу.",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "TorBox не садржи ову ставку.",
  "error.reason.TORBOX_LINK_OFFLINE":
    "TorBox линк за преузимање није доступан.",
  "error.reason.TORBOX_RATE_LIMITED":
    "TorBox ограничава колико често прихвата захтеве.",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox није доступан.",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox је означио датотеку у овом преузимању као заражену.",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox нуди датотеку у овом преузимању само као zip архиву.",
  "error.reason.TORBOX_NO_VIDEO_FILE":
    "Ово TorBox преузимање нема видео датотеку.",
  "error.reason.TORBOX_REMOTE_FAILED":
    "TorBox пријављује да ово преузимање није успело.",
  "error.reason.TORBOX_ITEM_MISSING": "TorBox више не садржи ово преузимање.",
  "error.reason.TORBOX_STALLED": "Ово преузимање је у застоју на TorBox-у.",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "Имена датотека у овом TorBox преузимању не могу да се сачувају на овом систему.",
  "error.reason.TORBOX_SOURCE_MISSING":
    "Ово издање нема магнет линк, торент датотеку ни NZB за слање TorBox-у.",
  "error.reason.TORBOX_ACTION_UNSUPPORTED":
    "TorBox не подржава ову радњу за ово преузимање.",
  "error.reason.TORBOX_JOB_NOT_FOUND":
    "Овај TorBox клијент нема такво преузимање.",
  "error.reason.TORBOX_TOKEN_REQUIRED": "TorBox клијент нема API токен.",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "TorBox налог садржи више ставки него што Scryer проверава при новом преузимању. Уклоните неке ставке у TorBox-у.",
  "settings.publicUrlTitle": "Јавни URL",
  "settings.publicUrlHelp":
    "Адреса преко које људи и сервиси приступају Scryer-у, нпр. https://scryer.example.com. Повезивање налога и OAuth користе промену одмах; приступни кључеви је користе после поновног покретања Scryer-а.",
  "settings.publicUrlLabel": "Јавни URL",
  "settings.publicUrlEnvironmentLocked":
    "Поставља га SCRYER_PUBLIC_URL. Промените променљиву окружења да бисте га уредили.",
  "settings.publicUrlInvalid":
    "Подешени јавни URL није важећи и не користи се: {{error}}",
  "settings.publicUrlError.invalid_url":
    "Унесите апсолутни http или https URL, нпр. https://scryer.example.com.",
  "settings.publicUrlError.wildcard_host":
    "Јавни URL мора да именује један хост, а не џокер.",
  "settings.publicUrlError.credentials":
    "Јавни URL не сме да садржи корисничко име ни лозинку.",
  "settings.publicUrlError.query_or_fragment":
    "Јавни URL не сме да садржи упит ни фрагмент.",
  "settings.publicUrlError.path_not_allowed":
    "Scryer се служи из корена, па јавни URL не сме да садржи путању.",
  "settings.publicUrlError.path_mismatch":
    "Путања јавног URL-а мора бити празна или једнака основној путањи под којом се Scryer служи.",
  "settings.publicUrlError.environment_locked":
    "Јавни URL поставља SCRYER_PUBLIC_URL и не може се овде променити.",
  "settings.publicUrlError.save_and_reset":
    "Сачувајте јавни URL или га обришите, не оба.",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "Ова промена зауставља рад регистрованих приступних кључева. Потврдите је да бисте сачували.",
  "settings.publicUrlPasskeyRestart":
    "Приступни кључеви примењују промену јавног URL-а после поновног покретања Scryer-а.",
  "settings.publicUrlClear": "Обриши јавни URL",
  "settings.publicUrlSaved": "Јавни URL је сачуван.",
  "settings.publicUrlLoadError": "Није могуће учитати јавни URL.",
  "settings.publicUrlSaveError": "Није могуће сачувати јавни URL.",
  "settings.publicUrlEffectiveValues": "Важеће вредности",
  "settings.publicUrlColumnSetting": "Подешавање",
  "settings.publicUrlColumnValue": "Вредност",
  "settings.publicUrlColumnSource": "Извор",
  "settings.publicUrlEffective": "Јавни URL",
  "settings.publicUrlBasePath": "Основна путања",
  "settings.publicUrlBindAddress": "Адреса за ослушкивање",
  "settings.publicUrlBindPending":
    "Адреса за ослушкивање после поновног покретања",
  "settings.networkGroupTitle": "Мрежа",
  "settings.networkTitle": "Ко може да приступи Scryer-у",
  "settings.networkHelp":
    "Изаберите да ли Scryer-у може да приступи само овај рачунар или и други рачунари у вашој мрежи. Промене важе после поновног покретања Scryer-а.",
  "settings.networkAdvanced": "Напредно",
  "settings.networkCustom": "Одређена адреса на овом рачунару",
  "settings.networkCustomLabel": "IP адреса",
  "settings.networkCustomHelp":
    "Унесите IP адресу која припада овом рачунару, нпр. његову адресу у вашој мрежи. Scryer задржава свој тренутни порт.",
  "settings.networkPinnedEnvironment":
    "Ове контроле су онемогућене јер SCRYER_BIND у конфигурацији покретања Scryer-а надјачава ово подешавање. Развојна покретања преко cargo xtask serve га постављају аутоматски. Промените адресу у конфигурацији покретања и поново покрените Scryer или уклоните надјачавање да бисте њиме управљали овде.",
  "settings.networkPinnedContainer":
    "Мрежни приступ одређују портови које ваш контејнер објављује, па не може да се промени овде.",
  "settings.networkClear": "Користи подразумевано",
  "settings.networkSaved": "Мрежни приступ је сачуван.",
  "settings.networkLoadError": "Није могуће учитати мрежни приступ.",
  "settings.networkSaveError": "Није могуће сачувати мрежни приступ.",
  "settings.networkPendingSource": "После поновног покретања",
  "settings.networkRestartPending":
    "Scryer ће после поновног покретања ослушкивати на {{address}}.",
  "settings.networkRestartNow": "Поново покрени сада",
  "settings.networkRestarting": "Поновно покретање Scryer-а…",
  "settings.networkRestartUnreachable":
    "Scryer се не јавља већ 45 секунди. Ако сте променили ко му може приступити, отворите га на новој адреси ({{address}}) или проверите излаз сервера.",
  "settings.networkRestartFailed": "Није могуће поново покренути Scryer.",
  "settings.networkFallbackTitle":
    "Scryer ослушкује на {{address}} уместо на подешеној адреси.",
  "settings.networkFallback.unbindable":
    "Scryer није могао да користи {{address}}, па је остао доступан само са овог рачунара. Проверите да ли адреса припада овом рачунару, па изаберите поново.",
  "settings.networkFallback.storedInvalid":
    "Сачувана мрежна адреса није важећа, па је Scryer користио подразумевану. Изаберите поново да бисте је заменили.",
  "settings.networkFallback.storedUnreadable":
    "Сачувана мрежна адреса није могла да се прочита, па је Scryer користио подразумевану. Изаберите поново да бисте је заменили.",
  "settings.publicUrlTrustedProxies": "Поуздани проксији",
  "settings.publicUrlPasskeyRpId": "ID поуздајуће стране за приступне кључеве",
  "settings.publicUrlPasskeyRpOrigin": "Порекло приступних кључева",
  "settings.publicUrlNotSet": "Није постављено",
  "settings.publicUrlSourceEnvironment": "Окружење",
  "settings.publicUrlSourceSettings": "Сачувана подешавања",
  "settings.publicUrlSourceDefault": "Подразумевано",
  "settings.publicUrlSourcePublicUrl": "Јавни URL",
  "settings.publicUrlPasskeyWarningTitle":
    "Постојећи приступни кључеви ће престати да раде",
  "settings.publicUrlPasskeyWarningChanged":
    "Приступни кључеви су регистровани за {{rpId}}. После следећег поновног покретања приступни кључеви прелазе на {{nextRpId}} и ниједан постојећи приступни кључ више неће моћи да пријави корисника.",
  "settings.publicUrlPasskeyWarningDisabled":
    "Приступни кључеви су регистровани за {{rpId}}. Овај јавни URL не може да носи приступне кључеве (потребан им је https домен или localhost), па се после следећег поновног покретања приступни кључеви искључују и ниједан постојећи приступни кључ више неће моћи да пријави корисника.",
  "settings.publicUrlPasskeyWarningCounts":
    "Корисници са приступним кључевима: {{users}}. Без апликације за аутентификацију као другог фактора: {{passkeyOnly}}. Ти корисници ће бити закључани: неће моћи уопште да се пријаве док им се фактори не ресетују.",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryer није могао да преброји регистроване приступне кључеве; рачунајте да ће неки корисници бити закључани.",
  "settings.publicUrlPasskeyWarningRecovery":
    "Да бисте вратили приступ, администратор који још може да се пријави може да отвори {{users}} и употреби {{reset}} за сваког закључаног корисника; или вратите јавни URL и поново покрените Scryer; или покрените Scryer са SCRYER_RECOVERY_ADMIN_PASSWORD да бисте се пријавили као администратор за опоравак.",
  "settings.publicUrlPasskeyWarningConfirm": "Ипак сачувај",
  "settings.pluginSettings": "Подешавања додатака",
  "settings.pluginSettingsLoadFailed":
    "Подешавања додатака нису могла да се учитају.",
  "settings.pluginSettingsLoading": "Учитавање подешавања додатака…",
  "settings.additionalArchivePasswords": "Додатне лозинке",
  "settings.additionalArchivePasswordsHelp":
    "Једна лозинка по реду. Пробају се само када архива захтева лозинку.",
  "settings.pluginSecretSaved":
    "Вредност је сачувана. Унесите замену или је обришите.",
  "settings.showEnteredPasswords": "Прикажи унете лозинке",
  "settings.hideEnteredPasswords": "Сакриј унете лозинке",
  "settings.pluginSettingsSaveFailed":
    "Подешавања додатака нису могла да се сачувају.",
  "settings.regoValidationUnavailable":
    "Провера није доступна. Проверите везу и покушајте поново да сачувате.",
  "settings.regoValidationFailed":
    "Провера правила није успела. Прикажи грешке.",
  "settings.regoFileAvailability":
    "Доступно само при бодовању увезене датотеке са медијским подацима. Током претраге издања input.file је null; проверите га пре читања поља.",
  "settings.regoExtraAvailability":
    "Атрибути које даје индексер. Кључеви се разликују по индексеру и не предлажу се.",
  "settings.regoSnippetLabel": "Исечак",
  "settings.regoHelper.blockScore":
    "Враћа стандардну казну блокирања (-10000). Друге ставке бодовања и даље могу да надокнаде ову казну.",
  "settings.regoHelper.sizeGib": "Претвара број бајтова у гибибајте (GiB).",
  "settings.regoHelper.langMatches":
    "Пореди код језика са другим кодом или подржаним алијасом језика.",
  "settings.regoHelper.normalizeSource":
    "Нормализује ознаку извора, нпр. webdl у WEB-DL.",
  "settings.regoHelper.normalizeCodec":
    "Нормализује ознаку кодека, нпр. x265 у H.265.",
  "settings.regoHelper.lower": "Претвара стринг у мала слова.",
  "settings.regoHelper.upper": "Претвара стринг у велика слова.",
  "settings.regoHelper.count":
    "Броји ставке у низу, скупу или објекту, или знакове у стрингу.",
  "settings.regoHelper.objectGet":
    "Чита кључ објекта и враћа подразумевану вредност ако кључ не постоји. У правилима захтева и животног циклуса користите именовану улазну чињеницу.",
  "settings.regoHelper.startsWith": "Враћа да ли стринг почиње префиксом.",
  "settings.regoSnippet.scoreEntry":
    "Додај именовану корекцију бодова када се услов издања испуни.",
  "settings.regoSnippet.tagScore":
    "Додај корекцију бодова за ознаку наслова. Замените чуваре места за ознаку и бодове.",
  "settings.regoSnippet.nullableField":
    "Провери да ли постоји група издања пре поређења њеног имена малим словима.",
  "settings.regoSnippet.denyRequest":
    "Одбиј захтев када је његова чињеница о садржају за одрасле тачна.",
  "settings.regoSnippet.manualRequest":
    "Захтевај ручни преглед када број недавних одобрења достигне праг.",
  "settings.regoHelper.daysSince":
    "Цели дани између RFC3339 временске ознаке и времена процене. Само за правила животног циклуса.",
  "settings.regoSnippet.unmonitorTagged":
    "Уклони из праћења субјект који има ознаку.",
  "settings.regoSnippet.tagAfterDays":
    "Означи субјект додат пре више од задатог броја дана.",
  "settings.regoSnippet.setProfile":
    "Премести велике наслове на именовани профил квалитета.",
  "settings.trustedProxiesTitle":
    "Поуздани проксији за ограничавање брзине захтева",
  "settings.trustedProxiesHelp":
    "Заглављу X-Forwarded-For верује се само када стиже са ових прокси адреса, при препознавању клијената за ограничавање брзине захтева. Ово не мења правила пријаве, локални приступ ни изузећа од ограничења. Промене важе одмах.",
  "settings.trustedProxiesAddresses":
    "IPv4, IPv6 или CIDR адресе (једна по реду или раздвојене зарезима)",
  "settings.trustedProxiesEmptyHelp":
    "Чување празне листе значи да се не верује ниједном проксију. Сачувана подешавања надјачавају SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS.",
  "settings.trustedProxiesSavedSource": "Извор: сачувана подешавања",
  "settings.trustedProxiesEnvironmentSource":
    "Извор: окружење (подразумевано без поузданих проксија)",
  "settings.trustedProxiesReset": "Користи окружење/подразумевано",
  "settings.trustedProxiesSaved": "Политика поузданих проксија је примењена.",
  "settings.trustedProxiesLoadError":
    "Није могуће учитати подешавања поузданих проксија.",
  "settings.trustedProxiesSaveError":
    "Није могуће сачувати подешавања поузданих проксија.",
  "mediaInfo.discIntactImport":
    "Слика диска се увози као једна датотека. За епизоде изричито мапирајте сваки ауторски наслов.",
  "mediaInfo.discReviewRequired": "Анализа диска захтева преглед",
  "mediaInfo.discImportMovie": "Увези филм",
  "mediaInfo.discSkip": "Прескочи (недодељено)",
  "mediaInfo.discAutomaticChoice": "Аутоматски најдужи наслов",
  "mediaInfo.discFolderImport":
    "Изаберите који наслов ове Blu-ray фасцикле је филм. Увози се само тај наслов.",
  "mediaInfo.discFolderTranscodingOff":
    "Транскодирање није доступно на овом серверу, па овде не може да се изабере наслов диска.",
  "mediaInfo.discFolderHeld": "Аутоматски увоз задржава овај диск: {{reason}}",
  "mediaInfo.discFolderAutomatic": "Аутоматски избор",
  "mediaInfo.discFolderMoreTitles":
    "{{shown}} од {{count}} наслова диска довољно је дугачко да буде филм; остали нису приказани.",
  "mediaInfo.discFolderTitleFacts":
    "Поглавља {{chapters}} · Клипови {{clips}} · Углови {{angles}}",
  "mediaInfo.discFolderAudio": "Звук: {{tracks}}",
  "mediaInfo.discFolderSubtitles": "Титлови: {{languages}}",
  "mediaInfo.discFolderDolbyVision": "Dolby Vision",
  "mediaInfo.discFolderSameClips": "Пушта исте клипове као {{titles}}",
  "mediaInfo.discFolderFullestStreams":
    "Најпотпунија листа токова, коју копира аутоматски увоз",
  "mediaInfo.discAudioOtherCodec": "Други кодек",
  "mediaInfo.discAudioLayout.MONO": "Моно",
  "mediaInfo.discAudioLayout.STEREO": "Стерео",
  "mediaInfo.discAudioLayout.MULTI_CHANNEL": "Вишеканални",
  "mediaInfo.discAudioLayout.STEREO_AND_MULTI_CHANNEL": "Стерео + вишеканални",
  "mediaInfo.discNoTitles":
    "Нису пронађени подржани наслови на диску. Извор ће остати на месту.",
  "scoring.mandatoryRejection": "Обавезни захтев није испуњен",
  "scoring.finalScoreRejection": "Коначни бодови одбијени",
  "label.ready": "Спремно",
  "label.moreInfo": "Више информација",
  "label.search": "Претрага",
  "label.autoSearch": "Аутоматска претрага",
  "label.interactiveSearch": "Интерактивна претрага",
  "label.interactive": "Интерактивно",
  "label.searching": "Претрага у току",
  "help.autoSearchTooltip":
    "Аутоматски претражи и стави у ред чекања најновије одговарајуће издање за ову ставку.",
  "help.interactiveSearchTooltip":
    "Претражи сада ову ставку и отвори бирач издања за избор онога што ће се ставити у ред чекања.",
  "series.searchSeason": "Тражи пакет сезоне",
  "help.seasonSearchTooltip": "Претражи индексере за издање пакета ове сезоне.",
  "series.interactiveSearchSeason": "Претражи сезону",
  "help.seasonInteractiveSearchTooltip":
    "Претражи сада целу ову сезону и изабери које издање ће се ставити у ред чекања.",
  "label.refresh": "Освежи",
  "label.loadMore": "Учитај још",
  "label.refreshing": "Освежавање…",
  "label.retry": "Покушај поново",
  "label.save": "Сачувај",
  "label.saving": "Чување…",
  "label.loading": "Учитавање…",
  "label.moveUp": "Помери нагоре",
  "label.moveDown": "Помери надоле",
  "label.update": "Ажурирај",
  "label.name": "Име",
  "label.load": "Учитај",
  "label.edit": "Уреди",
  "label.delete": "Обриши",
  "label.account": "Налог",
  "label.actions": "Радње",
  "label.advanced": "Напредно",
  "label.custom": "Прилагођено",
  "label.create": "Направи",
  "label.cancel": "Откажи",
  "folderBrowser.selectPath": "Изабери путању",
  "folderBrowser.go": "Иди",
  "folderBrowser.descriptionFileOrFolder":
    "Прегледајте путање на Scryer хосту и изаберите датотеку или фасциклу.",
  "folderBrowser.descriptionFile":
    "Прегледајте путање на Scryer хосту и изаберите датотеку.",
  "folderBrowser.descriptionFolder":
    "Прегледајте путање на Scryer хосту и изаберите фасциклу.",
  "folderBrowser.loading": "Учитавање фасцикли",
  "folderBrowser.emptyFilesAndFolders": "Нема датотека ни подфасцикли",
  "folderBrowser.emptyFolders": "Нема подфасцикли",
  "folderBrowser.error": "Није могуће прегледати путању.",
  "folderBrowser.browseRoot": "Прегледај /",
  "folderBrowser.selectFolder": "Изабери фасциклу",
  "folderBrowser.newFolder": "Нова фасцикла",
  "folderBrowser.newFolderName": "Име фасцикле",
  "folderBrowser.create": "Направи",
  "folderBrowser.newFolderFailed": "Фасцикла није могла да се направи.",
  "label.discard": "Одбаци измене",
  "label.clear": "Обриши",
  "label.add": "Додај",
  "label.remove": "Уклони",
  "label.yes": "Да",
  "label.no": "Не",
  "label.filter": "Филтер",
  "label.filterOptions": "Опције филтера",
  "label.noMatchingOptions": "Нема одговарајућих опција",
  "label.filters": "Филтери",
  "label.enabled": "Укључено",
  "label.disabled": "Искључено",
  "label.createEnabled": "Направи укључено",
  "label.createDisabled": "Направи искључено",
  "unit.seconds": "секунди",
  "label.enable": "Укључи",
  "label.disable": "Искључи",
  "label.version": "Верзија",
  "label.type": "Тип",
  "label.title": "Наслов",
  "label.status": "Статус",
  "label.duration": "Трајање",
  "label.output": "Излаз",
  "label.testConnection": "Тестирај везу",
  "external.openOn": "Отвори на {{site}}",
  "label.unknown": "Непознато",
  "label.multiEpisodePack": "Пакет више епизода",
  "label.multiEpisodePackHint":
    "Ово издање обухвата више од епизоде коју сте тражили.",
  "label.unchanged": "Непромењено",
  "label.deleting": "Брисање…",
  "label.default": "подразумевано",
  "label.language": "Језик",
  "label.movies": "Филмови",
  "label.series": "Серије",
  "label.anime": "Аниме",
  "label.unknownType": "непознат тип",
  "label.yearUnknown": "година непозната",
  "label.noArt": "без слике",
  "label.none": "Ништа",
  "nav.dashboard": "Контролна табла",
  "nav.movies": "Филмови",
  "nav.series": "Серије",
  "nav.anime": "Аниме",
  "nav.discovery": "Откривање",
  "nav.activity": "Активност",
  "nav.calendar": "Календар",
  "nav.settings": "Подешавања",
  "nav.library": "Библиотека",
  "nav.catalog": "Каталог",
  "nav.import": "Увоз",
  "nav.logs": "Дневници",
  "nav.serviceLogs": "Дневници сервиса",
  "nav.auditLogs": "Дневници ревизије",
  "nav.users": "Корисници",
  "nav.securityAccess": "Безбедност и приступ",
  "nav.mobileTitle": "Scryer навигација",
  "nav.mobileDescription": "Главна Scryer навигација",
  "nav.mobileTrigger": "Отвори навигацију",
  "nav.group.overview": "Преглед",
  "nav.group.catalogs": "Каталози",
  "nav.group.discover": "Откриј",
  "nav.group.requests": "Захтеви",
  "nav.group.automation": "Аутоматизација",
  "nav.group.integrations": "Интеграције",
  "nav.group.system": "Систем",
  "nav.group.more": "Још",
  "dashboard.commandDescription": "Преглед рада",
  "dashboard.greetingMorning": "Добро јутро, {{name}}",
  "dashboard.greetingAfternoon": "Добар дан, {{name}}",
  "dashboard.greetingEvening": "Добро вече, {{name}}",
  "dashboard.attentionCount": "{{count}} ставки захтева пажњу",
  "dashboard.attentionCount.one": "{{count}} ставка захтева пажњу",
  "dashboard.attentionCount.few": "{{count}} ставке захтевају пажњу",
  "dashboard.attentionCountOne": "1 ставка захтева пажњу",
  "dashboard.allClear": "Све ради беспрекорно.",
  "dashboard.sourceRequests": "захтеви",
  "dashboard.sourceImports": "увози",
  "dashboard.sourcePlugins": "додаци",
  "dashboard.sourceIndexers": "индексери",
  "dashboard.pluginUpdateCount": "{{count}} ажурирања додатака",
  "dashboard.pluginUpdateCount.one": "{{count}} ажурирање додатака",
  "dashboard.pluginUpdateCount.few": "{{count}} ажурирања додатака",
  "dashboard.pluginUpdateCountOne": "1 ажурирање додатка",
  "dashboard.pluginBreaking": "Некомпатибилно",
  "dashboard.pluginUpdateAll": "Ажурирај све",
  "dashboard.pluginManage": "Управљај",
  "dashboard.statLibrary": "Библиотека",
  "dashboard.statWindow": "24 ч",
  "dashboard.metricMovies": "филмови",
  "dashboard.metricSeries": "серије",
  "dashboard.metricAnime": "аниме",
  "dashboard.metricQueued": "у реду",
  "dashboard.metricUpgrades": "надоградње",
  "dashboard.metricImported": "увезено",
  "dashboard.metricFailed": "неуспешно",
  "dashboard.deltaHint": "Промена у односу на претходна 24 сата",
  "dashboard.manualImports": "Ручни увози",
  "dashboard.recentlyImported": "Недавно увезено",
  "dashboard.storage": "Складиште",
  "dashboard.activeQueue": "Активни ред чекања",
  "dashboard.viewAll": "Све",
  "dashboard.approveRequest": "Одобри {{name}}",
  "dashboard.dismissRequest": "Одбаци {{name}}",
  "dashboard.upgradeBadge": "Надоградња",
  "dashboard.newImportBadge": "Нови увоз",
  "dashboard.emptyRequests": "Нема захтева на чекању.",
  "dashboard.emptyImports": "Ниједан увоз не захтева пажњу.",
  "dashboard.emptyImported": "Још ништа није увезено.",
  "dashboard.emptyIndexers": "Нема подешених индексера.",
  "dashboard.emptyClients": "Нема подешених клијената за преузимање.",
  "dashboard.emptyStorage": "Нема подешених коренских фасцикли.",
  "dashboard.emptyQueue": "Ништа се не преузима.",
  "dashboard.columnIndexer": "Индексер",
  "dashboard.columnSearch": "Претраге",
  "dashboard.columnGrab": "Узимања",
  "dashboard.columnFail": "Неуспеси",
  "dashboard.columnQuota": "Квота",
  "dashboard.columnStatus": "Статус",
  "dashboard.columnClient": "Клијент",
  "dashboard.columnActive": "Активно",
  "dashboard.columnQueue": "Ред",
  "dashboard.healthCount": "Исправно: {{healthy}}/{{total}}",
  "dashboard.erroringCount": "Са грешкама: {{count}}",
  "dashboard.erroringCountOne": "Са грешкама: 1",
  "dashboard.downCount": "Недоступно: {{count}}",
  "dashboard.downCountOne": "Недоступно: 1",
  "dashboard.unmetered": "Без ограничења",
  "dashboard.statusOk": "У реду",
  "dashboard.statusError": "Грешка",
  "dashboard.rootCount": "{{count}} коренских фасцикли",
  "dashboard.rootCount.one": "{{count}} коренска фасцикла",
  "dashboard.rootCount.few": "{{count}} коренске фасцикле",
  "dashboard.rootCountOne": "1 коренска фасцикла",
  "dashboard.storageFree": "Слободно: {{size}}",
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop за ову фасциклу пријављује главни диск Mac-а. Стварни слободни простор може бити другачији.",
  "dashboard.storageUnavailable": "Заузеће није доступно",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.storageLibrarySize": "{{size}} у овој библиотеци",
  "dashboard.storageRootSize": "{{size}} овде",
  "dashboard.storageRingHint":
    "Ова фасцикла заузима {{folder}}% диска. Диск је пун {{disk}}%.",
  "dashboard.tagLow": "НИСКО",
  "dashboard.tagCrit": "КРИТ",
  "dashboard.queueCount": "Активно: {{count}}",
  "dashboard.queueCountOne": "Активно: 1",
  "dashboard.columnType": "Тип",
  "dashboard.requestedBy": "Захтевао/ла: {{names}}",
  "dashboard.panel.stats": "На први поглед",
  "dashboard.panel.statsDescription":
    "Величина библиотеке и узимања и увози у последња 24 сата.",
  "dashboard.panel.requestsDescription":
    "Захтеви који чекају одобрење, најстарији први.",
  "dashboard.panel.manualImportsDescription":
    "Преузимања која нису могла сама да се увезу.",
  "dashboard.panel.recentlyImportedDescription":
    "Најновији наслови и епизоде додати у библиотеку.",
  "dashboard.panel.indexersDescription":
    "Здравље индексера, претраге, узимања и API квота.",
  "dashboard.panel.downloadClientsDescription":
    "Здравље клијената за преузимање и тренутна активност.",
  "dashboard.panel.storageDescription":
    "Заузет простор на свакој коренској фасцикли.",
  "dashboard.panel.activeQueueDescription":
    "Шта се тренутно преузима и колико је још остало.",
  "dashboard.recycleBin": "Чека брисање",
  "dashboard.panel.recycleBinDescription":
    "Датотеке у корпи за отпатке које треба трајно обрисати у наредна 72 сата, укључујући закаснеле ставке.",
  "dashboard.recycleBinEmpty":
    "Ниједна ставка у корпи за отпатке не треба да се обрише у наредна 72 сата.",
  "dashboard.recycleBinWindow": "Наредна 72 сата",
  "dashboard.recycleBinDueNow": "Сада",
  "dashboard.recycleBinDueIn": "За {{hours}} ч",
  "dashboard.lifecycleUpcoming": "Предстојеће радње животног циклуса",
  "dashboard.panel.lifecycleUpcomingDescription":
    "Радње које укључена правила животног циклуса ускоро предузимају, најближе прве. Додајте панел више пута да бисте пратили различите радње.",
  "dashboard.lifecycleUpcomingEmpty":
    "Ниједно укључено правило животног циклуса нема предстојећу радњу.",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "Ниједно укључено правило животног циклуса нема предстојећу радњу од ових.",
  "dashboard.lifecycleUpcomingOff":
    "Правила животног циклуса су искључена за ову инстанцу, па нема предстојећих радњи.",
  "dashboard.lifecycleUpcomingPaused": "Радње су паузиране",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "Изаберите које радње овај панел прати и како се зове.",
  "dashboard.lifecycleUpcomingName": "Назив панела",
  "dashboard.lifecycleUpcomingAllActions": "Све радње",
  "dashboard.layout.edit": "Уреди контролну таблу",
  "dashboard.layout.editing": "Уређивање контролне табле",
  "dashboard.layout.editHint":
    "Превуците панеле да бисте их померили, а ивицу или угао да бисте променили величину.",
  "dashboard.layout.editHintStacked":
    "Превуците панеле да бисте им променили редослед.",
  "dashboard.layout.panels": "Панели",
  "dashboard.layout.reset": "Врати на подразумевано",
  "dashboard.layout.resetConfirmTitle": "Ресетовати контролну таблу?",
  "dashboard.layout.resetConfirmDescription":
    "Свака величина екрана се враћа на подразумевани распоред. Ваш сачувани распоред се уклања.",
  "dashboard.layout.unsavedTitle": "Несачуване измене контролне табле",
  "dashboard.layout.unsavedDescription":
    "Преуредили сте контролну таблу без чувања. Изаћи и одбацити те измене?",
  "dashboard.layout.trayTitle": "Панели контролне табле",
  "dashboard.layout.trayDescription":
    "Превуците панел на контролну таблу или га додајте на крај.",
  "dashboard.layout.placed": "На контролној табли",
  "dashboard.layout.addPanel": "Додај {{name}}",
  "dashboard.layout.dragPanel": "Превуци {{name}} на контролну таблу",
  "dashboard.layout.movePanel": "Помери {{name}}",
  "dashboard.layout.removePanel": "Уклони {{name}}",
  "dashboard.layout.configurePanel": "Подеси {{name}}",
  "dashboard.layout.applyPanelSettings": "Примени",
  "dashboard.layout.empty":
    "На контролној табли нема панела. Отворите Панели да бисте их додали.",
  "dashboard.layout.saved": "Распоред контролне табле је сачуван.",
  "dashboard.layout.saveFailed":
    "Распоред контролне табле није могао да се сачува.",
  "dashboard.layout.resetDone":
    "Контролна табла је враћена на подразумевани распоред.",
  "dashboard.layout.resetFailed":
    "Распоред контролне табле није могао да се ресетује.",
  "dashboard.layout.refusal.columnsOutOfRange":
    "Овај распоред користи број колона који сервер не прихвата.",
  "dashboard.layout.refusal.tooManyPanels":
    "Овај распоред има више панела него што сервер дозвољава.",
  "dashboard.layout.refusal.panelIdInvalid":
    "Овај распоред наводи панел који сервер не препознаје.",
  "dashboard.layout.refusal.panelIdDuplicate":
    "Овај распоред поставља исти панел два пута.",
  "dashboard.layout.refusal.outsideGrid":
    "Панел у овом распореду је ван мреже.",
  "dashboard.layout.refusal.sizeInvalid":
    "Панел у овом распореду нема ширину или висину.",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "Панел у овом распореду има подешавања која сервер не може да сачува.",
  "discovery.failedToLoad": "Учитавање откривања није успело",
  "discovery.featured": "Издвојено",
  "discovery.add": "Додај",
  "discovery.request": "Затражи",
  "discovery.requested": "Затражено",
  "discovery.openFilters": "Отвори филтере",
  "discovery.closeFilters": "Затвори филтере",
  "discovery.filters": "Филтери",
  "discovery.contentType": "Тип садржаја",
  "discovery.type.movies": "Филмови",
  "discovery.type.series": "Серије",
  "discovery.type.anime": "Аниме",
  "discovery.genres": "Жанрови",
  "discovery.selectGenres": "Изаберите жанрове...",
  "discovery.tags": "Ознаке",
  "discovery.selectTags": "Изаберите ознаке...",
  "discovery.emptyTitle": "Још нема ставки за откривање",
  "discovery.emptyDescription":
    "Фидови откривања ће се појавити овде када синхронизација добије податке.",
  "discovery.clearAll": "Обриши све",
  "discovery.releaseYear": "Година изласка",
  "discovery.studio": "Студио",
  "discovery.section.newOnStreaming": "Ново на стримингу",
  "discovery.section.newOnPhysical": "Ново на Blu-ray-у",
  "discovery.section.allTimeFavorites": "Омиљено свих времена",
  "discovery.section.rightNow": "Тренутно",
  "discovery.section.fromYourTaste": "По вашем укусу",
  "discovery.section.fromYourWatchlist": "Са ваше листе за гледање",
  "discovery.section.almostComplete": "Скоро комплетно",
  "discovery.section.nextAnimeSeason": "Следећа аниме сезона",
  "discovery.section.popularInAnime": "Популарно у анимеу",
  "discovery.section.thisSeasonInAnime": "Ова аниме сезона",
  "discovery.section.comingSoonMovies": "Ускоро: филмови",
  "discovery.section.comingSoonSeries": "Ускоро: серије",
  "discovery.section.topRatedForYou": "Најбоље оцењено за вас",
  "discovery.section.topRated": "Најбоље оцењено",
  "discovery.section.recommended": "Препоручено",
  "discovery.notInterested": "Не занима ме",
  "discovery.hiddenTitles": "Скривени наслови",
  "discovery.showHidden": "Прикажи скривене",
  "discovery.updatePending": "Ажурирање на чекању",
  "discovery.updatePendingHint":
    "Нове промене библиотеке појавиће се после следеће синхронизације.",
  "settings.profile": "Профил",
  "settings.general": "Опште",
  "settings.backups": "Резервне копије",
  "settings.enableFormLogin": "Укључи пријаву",
  "settings.securityLoginSettings": "Подешавања пријаве",
  "settings.securityPasswordMinLength": "Најмања дужина лозинке",
  "settings.securitySessionDuration": "Пријава важи",
  "settings.securitySessionDurationInvalid":
    "Трајање сесије мора бити цео број од 1 до 365 дана.",
  "settings.securityPasswordMinLengthInvalid":
    "Најмања дужина лозинке мора бити најмање {{min}}.",
  "settings.openMediaServers": "Отвори медијске сервере",
  "settings.securitySkipLocalIps": "Прескочи за локалне IP адресе",
  "settings.securitySkipLocalIpsHelp":
    "Када је укључено, позиваоци са 10.0.0.0/8, 172.16.0.0/12 или 192.168.0.0/16 могу да приступе Scryer-у без пријаве.",
  "settings.securityMcpEnabled": "Дозволи MCP сервер",
  "settings.securityMcpEnabledHelp":
    "Омогућава агентима за програмирање да користе Scryer вештине преко MCP-а на /mcp уз API кључ. Када је искључено, сваки MCP захтев се одбија; API кључеви и даље раде са GraphQL API-јем.",
  "settings.securityMcpEnvOverride":
    "SCRYER_MCP_ENABLED је постављен и одређује да ли MCP сервер одговара. Сачувани избор важи када се променљива уклони.",
  "settings.securityLocalTrust": "Поверење у локалну мрежу",
  "settings.securityLocalTrustHelp":
    "Отворени администраторски режим и „Прескочи за локалне IP адресе“ верују захтеву због адресе са које долази. Ова подешавања сужавају то поверење.",
  "settings.securityLocalTrustProxyWarning":
    "Небезбедно иза обрнутог проксија који не прослеђује адресе клијената. Тада сваки захтев стиже са локалне адресе проксија и прескаче пријаву.",
  "settings.securityAuthlessProxyWarning":
    "Без пријаве, Scryer пушта сваког позиваоца са локалне адресе. Иза обрнутог проксија који не прослеђује адресе клијената, сваки посетилац стиже са локалне адресе проксија и добија пун приступ.",
  "settings.securityRestrictLocalTrustToProxies":
    "Веруј прослеђеним адресама само од поузданих проксија",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "Када је укључено, наведени поуздани прокси се сматра локалним само када прослеђује локалну адресу клијента, а заглављима за прослеђивање од било ког другог позиваоца се не верује. Локални позиваоци који се повезују директно и даље се сматрају локалним. Потребан је бар један поуздани прокси.",
  "settings.securityLocalTrustAllowedHosts": "Дозвољена имена хостова",
  "settings.securityLocalTrustAllowedHostsHelp":
    "Захтеви којима се верује због адресе морају да наводе IP адресу, localhost, хост јавног URL-а или једно од ових имена хостова. Ово блокира DNS rebinding. Једно име по реду; оставите празно да бисте искључили проверу.",
  "settings.securityMfaConfigStepUp":
    "Захтевај додатну MFA проверу за промене конфигурације",
  "settings.securityMfaConfigStepUpHelp":
    "Када је укључено, промене системске конфигурације и конфигурације врсте медија захтевају недавну MFA проверу.",
  "settings.securityMfaPasswordLogin": "Захтевај MFA за пријаву лозинком",
  "settings.securityMfaPasswordLoginHelp":
    "Када је укључено, пријава Scryer корисничким именом и лозинком захтева једнократни код. Приступни кључеви се не мењају.",
  "settings.securityTotpJellyfinLogin": "Захтевај MFA за Jellyfin пријаву",
  "settings.securityTotpJellyfinLoginHelp":
    "Када је укључено, пријава прослеђивањем Jellyfin лозинке захтева корисников регистровани Scryer приступни кључ или фактор апликације за аутентификацију.",
  "settings.securitySavedPreference": "Сачувани избор",
  "settings.securityEffectiveMode": "Важећи режим рада",
  "settings.securityOverrideTitle": "Активно је надјачавање из окружења",
  "settings.securityOverrideDescription":
    "Конфигурација окружења тренутно надјачава сачувани избор. Промените конфигурацију постављања и поново покрените Scryer за други режим рада.",
  "settings.securityOverrideReason": "Извор надјачавања: {{override}}",
  "settings.securityModeEnabled": "Пријава преко обрасца укључена",
  "settings.securityModeDisabled": "Отворени администраторски режим",
  "settings.securityConfirmTitle": "Укључити пријаву преко обрасца?",
  "settings.securityConfirmDescription":
    "Унесите лозинку пре него што Scryer почне да захтева пријаву.",
  "settings.securityConfirmPassword": "Лозинка",
  "settings.securityConfirmAction": "Укључи",
  "settings.securitySetAdminPasswordTitle": "Постави лозинку администратора",
  "settings.securitySetAdminPasswordDescription":
    "Ваш налог још нема лозинку. Изаберите је сада и Scryer ће са њом укључити пријаву.",
  "settings.securitySetAdminPasswordAction": "Постави лозинку и укључи",
  "settings.securitySetAdminPasswordMinLength": "Најмање {{count}} знакова.",
  "settings.securitySetAdminPasswordMinLength.one": "Најмање {{count}} знак.",
  "settings.securitySetAdminPasswordMinLength.few": "Најмање {{count}} знака.",
  "settings.securityPasswordTooShort":
    "Лозинка мора имати најмање {{count}} знакова.",
  "settings.securityPasswordTooShort.one":
    "Лозинка мора имати најмање {{count}} знак.",
  "settings.securityPasswordTooShort.few":
    "Лозинка мора имати најмање {{count}} знака.",
  "settings.securityDisableConfirmTitle": "Искључити пријаву преко обрасца?",
  "settings.securityDisableConfirmDescription":
    "Scryer ће се после поновног учитавања вратити у отворени администраторски режим.",
  "settings.securityDisableConfirmAction": "Искључи",
  "settings.securityCredentialsInvalid": "Неважећа лозинка.",
  "settings.securityCredentialsInsufficient":
    "Тај налог не може да управља подешавањима.",
  "settings.mfaStepUpTitle": "Потврдите за отварање подешавања",
  "settings.securityAccessControl": "Контрола приступа",
  "profile.apiKeyMfaTitle": "Потврдите за прављење API кључа",
  "profile.apiKeyMfaDescription":
    "Унесите код из апликације за аутентификацију или код за опоравак да бисте наставили прављење API кључа.",
  "profile.apiKeyMfaCode": "Код за аутентификацију или опоравак",
  "settings.mfaStepUpDescription":
    "Унесите код из апликације за аутентификацију пре прегледа или промене подешавања конфигурације.",
  "settings.mfaStepUpSubmit": "Настави",
  "settings.mfaStepUpVerifying": "Провера...",
  "settings.mfaStepUpVerified": "Приступ подешавањима је потврђен.",
  "settings.mfaStepUpFailed": "Код није могао да се провери. Покушајте поново.",
  "settings.mfaStepUpRequiredAgain":
    "Провера за подешавања је истекла. Унесите нов код из апликације за аутентификацију да бисте наставили.",
  "settings.mfaStepUpPolicyLoadFailed":
    "Статус провере за подешавања није могао да се учита",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "Покушајте поново пре прегледа или промене подешавања конфигурације.",
  "settings.mfaStepUpPolicyRetry": "Покушај поново",
  "settings.securityEnabledSuccess": "Пријава преко обрасца је укључена.",
  "settings.securityDisabledSuccess":
    "Пријава преко обрасца је искључена. Поновно учитавање у отворени администраторски режим…",
  "settings.securityPreferenceSaved": "Безбедносни избор је сачуван.",
  "settings.securityLoadFailed":
    "Учитавање безбедносних подешавања није успело.",
  "settings.securitySaveFailed": "Чување безбедносних подешавања није успело.",
  "settings.externalAuthLoginEnabled": "Пријава укључена",
  "settings.mediaServerLoginRequiresFormLogin":
    "Укључите пријаву преко обрасца пре укључивања пријаве преко медијског сервера.",
  "settings.openSecuritySettings": "Отвори безбедносна подешавања",
  "settings.externalAuthLinkingEnabled": "Повезивање укључено",
  "settings.externalAccountInvites": "Позивнице за спољне налоге",
  "settings.externalAccountInviteRequired":
    "Изаберите корисника и налог медијског сервера.",
  "settings.externalAccountInviteCreated":
    "Позивница за спољни налог је направљена.",
  "settings.externalAccountInviteFailed":
    "Прављење позивнице за спољни налог није успело.",
  "settings.mediaServerUser": "Корисник медијског сервера",
  "settings.mediaServerUserSearchPlaceholder":
    "Претражи кориснике медијског сервера",
  "settings.mediaServerUserSearchFailed":
    "Претрага корисника медијског сервера није успела.",
  "settings.mediaServerUserPickerEmpty":
    "Нису пронађени корисници медијског сервера.",
  "settings.mediaServerUserPickerServerEmpty":
    "На овом серверу нису пронађени корисници.",
  "settings.previousExternalAccountInvites": "Претходне позивнице",
  "settings.noExternalAccountInvites": "Још нема позивница за спољне налоге.",
  "settings.externalAccountInviteStatusDisabled": "Онемогућено",
  "settings.externalAccountInviteStatusLoggedIn": "Пријављен",
  "settings.externalAccountInviteStatusPending": "На чекању",
  "settings.externalAccountInviteStatusActive": "Активно",
  "settings.externalAccountInviteProviderUser": "Корисник провајдера",
  "settings.externalAccountInviteCreatedAt": "Направљено",
  "settings.externalAccountInviteLastLogin": "Последња пријава",
  "settings.provider": "Провајдер",
  "settings.createInvite": "Направи позивницу",
  "settings.users": "Корисници",
  "settings.indexers": "Индексери",
  "settings.indexerSearch": "Претрага индексера",
  "settings.indexerClients": "Управљање клијентима",
  "indexerClients.endpoints": "Крајње тачке",
  "indexerClients.existing": "Клијенти индексера",
  "indexerClients.none": "Још нема клијената индексера.",
  "indexerClients.key": "Кључ",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "Заменити кључ за {{name}}?",
  "indexerClients.revokeConfirmTitle": "Опозвати кључ за {{name}}?",
  "indexerClients.mfaTitle": "Потврдите за измену клијената индексера",
  "indexerClients.mfaDescription":
    "Унесите код из апликације за аутентификацију или код за опоравак да бисте наставили измену клијената индексера.",
  "indexerClients.secretOnce":
    "Сачувајте овај кључ сада. Неће бити поново приказан.",
  "indexerClients.apiKey": "API кључ",
  "indexerClients.keyActive": "Кључ је активан",
  "indexerClients.keyRevoked": "Кључ је опозван",
  "indexerClients.lastUsed": "Последње коришћење",
  "indexerClients.never": "Никада",
  "indexerClients.outcome.caps": "Одговор о могућностима је припремљен",
  "indexerClients.outcome.search": "Одговор претраге је припремљен",
  "indexerClients.outcome.partial": "Делимичан одговор претраге је припремљен",
  "indexerClients.outcome.artifact": "Преузимање је дохваћено",
  "indexerClients.outcome.refused": "Захтев је одбијен",
  "indexerClients.outcome.unavailable": "Захтев привремено није доступан",
  "indexerClients.outcome.failed": "Захтев није успео",
  "indexerClients.outcome.unknown": "Исход није доступан",
  "indexerClients.edit": "Уреди клијент",
  "indexerClients.rotate": "Замени кључ",
  "indexerClients.revoke": "Опозови кључ",
  "indexerClients.create": "Направи клијент",
  "indexerClients.name": "Име клијента",
  "indexerClients.protocols": "Дозвољени протоколи",
  "indexerClients.grants": "Дозвољени индексери",
  "indexerClients.allCategories": "Дозволи све категорије на овом индексеру",
  "indexerClients.grantAll": "Дозволи сваки индексер",
  "indexerClients.grantIndexer": "Индексер",
  "indexerClients.granted": "Дозвољено",
  "indexerClients.grantAllCategories": "Све категорије",
  "indexerClients.enableRequiresKey":
    "Замените кључ пре укључивања овог клијента.",
  "indexerClients.error.enableRequiresKey":
    "Кључ овог клијента је опозван. Замените кључ пре укључивања.",
  "indexerClients.categories": "Дозвољене категорије",
  "indexerClients.noCategories":
    "Није изабрана ниједна категорија: овај индексер неће клијенту враћати резултате.",
  "indexerClients.save": "Сачувај клијент",
  "indexerClients.keyChangeWarning":
    "Тренутни кључ и његови линкови за преузимање одмах престају да раде. Ажурирајте алат новим кључем да бисте вратили приступ.",
  "indexerClients.error.session":
    "Пријавите се својим налогом да бисте управљали клијентима индексера. Прескакање пријаве за локалне IP адресе не важи за кључеве клијената.",
  "indexerClients.error.permissions":
    "За управљање клијентима индексера потребна је свака дозвола апликације.",
  "indexerClients.error.key":
    "Кључ клијента није важећи, опозван је или је онемогућен.",
  "indexerClients.error.unavailable":
    "Управљање клијентима индексера није доступно.",
  "indexerClients.error.missing":
    "Овај клијент више не постоји. Освежите листу клијената.",
  "indexerClients.error.changed":
    "Овај клијент се променио. Освежите листу клијената и поново га отворите пре чувања.",
  "indexerClients.error.name":
    "Унесите име клијента од 1 до 120 бајтова, без контролних знакова.",
  "indexerClients.error.grant":
    "Изаберите постојеће појединачне индексере, сваки по једном, са важећим ограничењима категорија.",
  "indexerClients.error.revision":
    "Капацитет ревизија овог клијента је исцрпљен.",
  "settings.proxies": "Проксији",
  "settings.proxyUsername": "Корисничко име",
  "settings.proxyPassword": "Лозинка",
  "settings.proxyCredentialsStored": "Акредитиви постављени",
  "settings.proxyCredentialUnchanged": "Непромењено",
  "settings.proxyClearCredentials": "Обриши сачуване акредитиве",
  "settings.proxyCredentialsHelp":
    "Акредитиви се чувају шифровано и више се не приказују. Оставите оба поља празна ако проксију нису потребни.",
  "settings.proxyCredentialsStoredHelp":
    "За овај прокси су сачувани акредитиви. Оставите поља празна да бисте их задржали или унесите нове вредности да бисте их заменили.",
  "settings.proxyRemoteDns": "Разреши DNS на проксију",
  "settings.proxyRemoteDnsHelp":
    "Разрешавање DNS-а на проксију је понашање socks5h: прокси тражи имена одредишних хостова уместо ове машине.",
  "settings.proxiesHelp":
    "Проксији преносе саобраћај индексера и клијената за преузимање којима су додељени. Решавач одговара на изазове прегледача, стандардни прокси је HTTP или SOCKS корак, а тунел успоставља сопствени транспорт.",
  "settings.proxyFamilySolver": "Решавач",
  "settings.proxyFamilyStandard": "Стандардни",
  "settings.proxyFamilyTunnel": "Тунел",
  "settings.proxyFamilyOther": "Остало",
  "settings.proxyHealth": "Здравље",
  "settings.proxyLastError": "Последња грешка",
  "settings.proxyHealthHealthy": "Исправан",
  "settings.proxyHealthUnhealthy": "Неисправан",
  "settings.proxyEmpty": "Нема подешених проксија.",
  "settings.proxyTest": "Тестирај",
  "settings.proxyTestTitle": "Тестирај {{name}}",
  "settings.proxyTestUrl": "URL за тест",
  "settings.proxyTestDescription":
    "Преузима овај URL преко сачуваног проксија и приказује јавну IP адресу коју пријављује крајња тачка.",
  "settings.proxyTestSolverDescription":
    "Тражи од решавача да преузме овај URL и прикаже своју излазну IP адресу. Ово проверава преузимање, али не и решавање изазова нити руту којом иде остали Scryer саобраћај.",
  "settings.proxyTestRunning": "Тестирање излазне везе…",
  "settings.proxyTestExitIp": "Излазна IP адреса проксија",
  "settings.proxyTestSolverIp": "Излазна IP адреса решавача",
  "settings.proxyTestNoIp": "Одговор не садржи препознатљиву IP адресу.",
  "settings.proxyTimeout": "Време чекања",
  "settings.proxyCreateNew": "Повежи прокси",
  "settings.proxyCreate": "Направи прокси",
  "settings.proxyUpdate": "Ажурирај прокси",
  "settings.proxyDeleteConfirmDescription": "Обрисати прокси {{name}}?",
  "settings.proxyValidation": "Име и основни URL су обавезни.",
  "settings.proxyEndpoint": "Крајња тачка",
  "settings.proxyEndpointHelp":
    "ssh://host:port. Ако изоставите порт, користи се 22.",
  "settings.proxyAssignment": "Прокси",
  "settings.proxyDirect": "Директно (без проксија)",
  "settings.proxyMissing": "Прокси недостаје",
  "settings.proxyMissingHelp": "Додељени прокси није пронађен.",
  "settings.proxyDisabledHelp": "Додељени прокси је искључен.",
  "settings.proxyDisabledSuffix": "(искључен)",
  "settings.proxyClearPassword": "Обриши сачувану лозинку",
  "settings.proxyTunnelAuthHelp":
    "SSH захтева корисничко име и Ed25519 или ML-DSA приватни кључ. Аутентификација лозинком није подржана.",
  "settings.proxyPrivateKey": "Приватни кључ",
  "settings.proxyPrivateKeyHelp":
    "Подржани су Ed25519 и ML-DSA (ssh-mldsa44-ed25519) приватни кључеви; направите га командом `ssh-keygen -t mldsa44-ed25519` (OpenSSH 10.6 или новији) или `ssh-keygen -t ed25519` и налепите OpenSSH приватни кључ",
  "settings.proxyPrivateKeyStored": "Приватни кључ постављен",
  "settings.proxyPrivateKeyUnchanged":
    "Приватни кључ је сачуван. Налепите нови да бисте га заменили.",
  "settings.proxyClearPrivateKey": "Обриши сачувани приватни кључ",
  "settings.proxyPrivateKeyPassphrase": "Лозинка кључа",
  "settings.proxyPrivateKeyPassphraseHelp":
    "Потребна само када је приватни кључ заштићен лозинком.",
  "settings.proxyHostKey": "Кључ хоста",
  "settings.proxyHostKeyPinnedAt": "Закачен {{time}}.",
  "settings.proxyHostKeyUnpinned":
    "Још није закачен. Прва успешна веза закачиње кључ хоста сервера.",
  "settings.proxyHostKeyReset": "Ресетуј кључ хоста",
  "settings.proxyHostKeyResetDescription":
    "Закачени кључ хоста се заборавља. Следећа веза верује и закачиње шта год сервер понуди, зато ово урадите само када знате да се кључ сервера заиста променио.",
  "settings.proxyValidationTunnelUsername":
    "Тунелу је потребно корисничко име.",
  "settings.proxyValidationTunnelAuth":
    "SSH тунелу је потребан Ed25519 или ML-DSA приватни кључ.",
  "settings.downloadClientProxyHelp":
    "Може да се додели прокси било које врсте. Решавач изазова нема ефекта на изворни клијент, чије захтеве не шаље гост додатка.",
  "status.proxyCreated": "Прокси је направљен.",
  "status.proxyUpdated": "Прокси је ажуриран.",
  "status.proxyDeleted": "Прокси {{name}} је обрисан.",
  "status.proxyTestPassed": "Тест проксија је успео.",
  "status.proxyTestFailed": "Тест проксија није успео.",
  "status.editingProxy": "Уређивање проксија {{name}}.",
  "status.proxyHostKeyReset":
    "Кључ хоста за {{name}} је ресетован. Следећа веза поново закачиње сервер.",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://host:port. Ако изоставите порт, користи се 51820.",
  "settings.proxyPrivateKeyHelpWireguard":
    "WireGuard кључеви су 32 бајта у base64, тачно како их исписује `wg genkey` (44 знака, на крају `=`)",
  "settings.proxyPeerPublicKey": "Јавни кључ пира",
  "settings.proxyPeerPublicKeyHelp":
    "Ред `PublicKey` из одељка `[Peer]` на серверу. Јавни кључ је јаван, па се приказује у целости.",
  "settings.proxyPresharedKey": "Унапред дељени кључ",
  "settings.proxyPresharedKeyHelp":
    "Опционо. Ред `PresharedKey`, ако га сервер користи.",
  "settings.proxyPresharedKeyStored": "Унапред дељени кључ постављен",
  "settings.proxyPresharedKeyUnchanged":
    "Унапред дељени кључ је сачуван. Налепите нови да бисте га заменили.",
  "settings.proxyClearPresharedKey": "Обриши сачувани унапред дељени кључ",
  "settings.proxyTunnelAddresses": "Адресе",
  "settings.proxyTunnelAddressesHelp":
    "Ред `Address` из одељка `[Interface]`, на пример 10.6.0.2/32. Једна по реду или раздвојене зарезима.",
  "settings.proxyTunnelDnsServers": "DNS сервери",
  "settings.proxyTunnelDnsServersHelp":
    "Опциони DNS сервери доступни кроз тунел, један по реду или раздвојени зарезима. Без њих, одредишта морају да се адресирају IP адресом.",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "Опционо, од {{min}} до {{max}}. Оставите празно за подразумевану вредност {{default}}.",
  "settings.proxyTunnelKeepalive": "Keepalive",
  "settings.proxyTunnelKeepaliveHelp":
    "Опционо, у секундама. Оставите празно за подразумевану вредност {{default}} или поставите 0 да бисте искључили keepalive.",
  "settings.proxyTunnelPublicKey": "Јавни кључ овог тунела",
  "settings.proxyTunnelPublicKeyHelp":
    "Налепите ово у одељак `[Peer]` на серверу као ред `PublicKey`.",
  "settings.proxyTunnelPublicKeyPending":
    "Чува се када се сачува приватни кључ.",
  "settings.proxyTunnelPublicKeyCopy": "Копирај",
  "settings.proxyImportConfig": "Увези WireGuard конфигурацију",
  "settings.proxyImportConfigHelp":
    "Налепите целу конфигурацију коју вам је дао VPN провајдер или изаберите .conf датотеку, и поља испод ће се попунити из ње. Свако поље прима и један ред налепљен засебно.",
  "settings.proxyImportConfigApply": "Попуни образац",
  "settings.proxyImportConfigFile": "Изабери датотеку",
  "status.proxyImportConfigFilled":
    "Образац је попуњен из WireGuard конфигурације.",
  "status.proxyImportConfigUnreadable":
    "То не изгледа као WireGuard конфигурација.",
  "status.proxyImportConfigFirstPeer":
    "Има {{count}} пирова; увезен је само први.",
  "status.proxyImportConfigFirstPeer.one":
    "Има {{count}} пир; увезен је само први.",
  "status.proxyImportConfigFirstPeer.few":
    "Има {{count}} пира; увезен је само први.",
  "status.proxyImportConfigIgnored":
    "Занемарено: {{keys}}, што тунел прокси не користи.",
  "settings.proxyValidationWireguardPrivateKey":
    "WireGuard-у је потребан приватни кључ.",
  "settings.proxyValidationWireguardPeerPublicKey":
    "WireGuard-у је потребан јавни кључ пира.",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard-у је потребна бар једна адреса интерфејса, на пример 10.6.0.2/32.",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}} не изгледа као WireGuard кључ: они су 32 бајта у base64, тачно како их исписује `wg genkey` (44 знака, на крају `=`).",
  "settings.proxyValidationWireguardMtu":
    "MTU тунела мора бити од {{min}} до {{max}}.",
  "settings.proxyValidationWireguardKeepalive":
    "Keepalive је цео број секунди, а 0 га искључује.",
  "status.proxyTunnelPublicKeyCopied": "Јавни кључ је копиран.",
  "settings.qualityProfiles": "Профили квалитета",
  "settings.downloadClients": "Клијенти за преузимање",
  "settings.mediaServers": "Медијски сервери",
  "settings.downloadClientRouting": "Рутирање клијената за преузимање",
  "settings.moviesSettings": "Подешавања филмова",
  "settings.seriesSettings": "Подешавања серија",
  "settings.animeSettings": "Подешавања анимеа",
  "facetSettings.general": "Опште",
  "facetSettings.quality": "Квалитет",
  "facetSettings.renaming": "Преименовање",
  "facetSettings.routing": "Рутирање",
  "facetSettings.scoringPersona": "Персона бодовања",
  "facetSettings.scoringPersonaOverrideLabel": "Надјачавање персоне",
  "facetSettings.scoringPersonaUseDefault": "Користи подразумевану из профила",
  "facetSettings.scoringBehavior": "Понашање бодовања",
  "facetSettings.scoringBehaviorHint":
    "Како се издања бодују при претрази. Одређује га персона. За фину контролу уредите профил квалитета.",
  "persona.trait.balanced.source":
    "Извор: стандардне преференције (BluRay > WEB-DL > WeRip)",
  "persona.trait.balanced.audio": "Звук: уравнотежено вредновање кодека",
  "persona.trait.balanced.x265": "x265: кажњава се испод 4K",
  "persona.trait.balanced.size":
    "Величина датотеке: превелике датотеке се кажњавају",
  "persona.trait.balanced.remux": "Remux: подразумевано без предности",
  "persona.trait.balanced.hdr": "HDR: Dolby Vision и HDR10 се награђују",
  "persona.trait.audiophile.source": "Извор: BluRay снажно пожељан",
  "persona.trait.audiophile.audio":
    "Звук: кодеци без губитака веома вредновани (TrueHD, DTS-X, FLAC)",
  "persona.trait.audiophile.x265": "x265: снажно се кажњава испод 4K",
  "persona.trait.audiophile.size": "Величина датотеке: веће датотеке пожељне",
  "persona.trait.audiophile.remux": "Remux: веома велики бонус",
  "persona.trait.audiophile.hdr": "HDR: Dolby Vision се снажно награђује",
  "persona.trait.efficient.source": "Извор: WEB-DL и WEB-Rip пожељни",
  "persona.trait.efficient.audio":
    "Звук: кодеци са губицима прихватљиви (DDP пожељан)",
  "persona.trait.efficient.x265": "x265: награђује се у свим резолуцијама",
  "persona.trait.efficient.size":
    "Величина датотеке: компактна кодирања пожељна, превелике датотеке снажно кажњене",
  "persona.trait.efficient.remux": "Remux: без предности",
  "persona.trait.efficient.hdr": "HDR: стандардно",
  "persona.trait.compatible.source": "Извор: WEB-DL пожељан",
  "persona.trait.compatible.audio":
    "Звук: DDP и AAC имају предност због широке подршке уређаја",
  "persona.trait.compatible.x265": "x265: H.264 пожељнији од H.265",
  "persona.trait.compatible.size":
    "Величина датотеке: превелике датотеке се кажњавају",
  "persona.trait.compatible.remux": "Remux: без предности",
  "persona.trait.compatible.hdr":
    "HDR: Dolby Vision се кажњава (ризик компатибилности)",
  "settings.moviesLibrarySettings": "Медијска подешавања филмова",
  "settings.seriesLibrarySettings": "Медијска подешавања серија",
  "libraryFilter.all": "Све библиотеке",
  "libraryFilter.selectedCount": "{{count}} библиотека",
  "libraryFilter.selectedCount.one": "{{count}} библиотека",
  "libraryFilter.selectedCount.few": "{{count}} библиотеке",
  "settings.librariesLabel": "Библиотеке",
  "settings.libraryNameLabel": "Назив библиотеке",
  "settings.libraryNamePlaceholder": "Деца",
  "settings.libraryNewButton": "Нова библиотека",
  "settings.librarySaveAndScanButton": "Сачувај и скенирај",
  "settings.librarySaveOnlyButton": "Само сачувај",
  "settings.libraryDeleteButton": "Обриши библиотеку",
  "settings.libraryDeleteConfirm":
    "Обрисати {{name}}? Медијске датотеке на диску неће бити уклоњене.",
  "settings.libraryRemoveRootsTitle": "Уклони коренске фасцикле",
  "settings.libraryRemoveRootsConfirm":
    "Уклањање {{paths}} уклања из каталога и сваки наслов испод. Медијске датотеке на диску неће бити уклоњене.",
  "settings.libraryRemoveRootsEntry": "{{path}} ({{count}} наслова)",
  "settings.libraryRemoveRootsEntry.few": "{{path}} ({{count}} наслова)",
  "settings.libraryRemoveRootsEntry.one": "{{path}} ({{count}} наслов)",
  "settings.libraryRootsRemovedTitles":
    "Библиотека је сачувана. Наслови уклоњени из каталога: {{count}}.",
  "settings.libraryEmpty": "Нема доступних библиотека.",
  "settings.libraryCreated": "Библиотека је направљена.",
  "settings.librarySaved": "Библиотека је сачувана.",
  "settings.libraryDeleted": "Библиотека је обрисана.",
  "settings.librarySaveFailed": "Чување библиотеке није успело.",
  "settings.libraryDeleteFailed": "Брисање библиотеке није успело.",
  "settings.libraryDeleteQueued":
    "Брисање библиотеке. Остаје на листи док се њени наслови не уклоне.",
  "settings.libraryDeleteProgressClearing":
    "Брисање записа наслова: {{processed}} од {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "Уклањање наслова: {{processed}} од {{total}}",
  "settings.librarySettingsLoadFailed":
    "Учитавање подешавања библиотеке није успело.",
  "settings.libraryRequiredAudioLabel": "Обавезан звук",
  "settings.libraryEffectiveAudio": "Важеће: {{value}}",
  "settings.libraryEffectiveValue": "Важеће: {{value}}",
  "settings.searchLanguages": "Језици претраге издања",
  "settings.searchLanguagesHelp":
    "Називи издања који се такође претражују, по редоследу. Аутоматске претраге прелазе на њих као резерву; интерактивне претраге пробају све.",
  "settings.searchAliases": "Прилагођени називи издања",
  "settings.searchAliasesHelp": "Раздвојите називе тачком и зарезом",
  "settings.libraryMetadataLanguageLabel": "Језик метаподатака",
  "settings.libraryEffectiveMetadataLanguage": "Важеће: {{value}}",
  "settings.librarySeasonFoldersLabel": "Фасцикле сезона",
  "settings.libraryEffectiveSeasonFolders": "Важеће: {{value}}",
  "settings.libraryInheritGlobal": "Наследи глобално подразумевано",
  "settings.useSeasonFoldersLabel": "Користи фасцикле сезона",
  "settings.useSeasonFoldersHelp":
    "Смешта датотеке епизода у фасциклу њихове сезоне или специјала.",
  "settings.libraryQualityProfileLabel": "Профил квалитета",
  "settings.libraryRequestQualityProfilesLabel": "Профили за захтеве",
  "settings.libraryRequestQualityProfilesHelp":
    "Оставите празно да би захтеви користили профил квалитета библиотеке.",
  "settings.libraryInheritFacet": "Наследи подразумевано из каталога",
  "settings.libraryCustomRouting": "Прилагођено рутирање библиотеке",
  "settings.libraryEffectiveProfile": "Важеће: {{value}}",
  "settings.libraryScoringPersonaLabel": "Персона бодовања",
  "settings.libraryEffectivePersona": "Важеће: {{value}}",
  "settings.rootFoldersLabel": "Коренске фасцикле",
  "settings.rootFoldersEmpty":
    "Нема подешених коренских фасцикли. Додајте бар једну путању.",
  "settings.rootFoldersHelp":
    "Коренске фасцикле су фасцикле највишег нивоа у којима се чувају медији. Подразумевана фасцикла се користи за нове наслове.",
  "settings.rootFolderAdd": "Додај коренску фасциклу",
  "settings.rootFolderEdit": "Уреди коренску фасциклу",
  "settings.rootFolderConflict":
    "Ову коренску фасциклу већ користи {{libraries}}.",
  "settings.rootFolderSetDefault": "Постави као подразумевану",
  "settings.rootFolderInvalid": "Неважећа",
  "settings.rootFolderInvalidTooltip":
    "Scryer није могао да прегледа ову коренску фасциклу са хоста.",
  "settings.rootFolderValidationUnavailable":
    "Провера коренских фасцикли привремено није доступна. Сачуване путање нису означене као неважеће.",
  "settings.unsavedLibraryChangesTitle": "Несачуване измене библиотеке",
  "settings.unsavedLibraryChangesConfirm":
    "Одбацити несачуване измене библиотеке и напустити ову страницу?",
  "settings.libraryScanTitle": "Скенирање библиотеке",
  "settings.libraryScanButton": "Скенирај библиотеку",
  "settings.libraryScanRunning": "Скенирање библиотеке…",
  "settings.libraryScanSummary":
    "Увезено: {{imported}}, прескочено: {{skipped}}, неупарено: {{unmatched}}.",
  "settings.libraryScanFailed": "Скенирање библиотеке није успело.",
  "settings.libraryScanCancel": "Откажи",
  "settings.libraryScanRunInBackground": "Покрени у позадини",
  "settings.libraryScanCancelFailed":
    "Отказивање скенирања библиотеке није успело.",
  "settings.libraryScanCanceledSummary":
    "Скенирање библиотеке је отказано. Увезено: {{imported}}, прескочено: {{skipped}}, неупарено: {{unmatched}}.",
  "settings.libraryScanToastTitle": "Скенирање библиотеке: {{facet}}",
  "settings.libraryScanDiscovering": "Откривање наслова…",
  "settings.libraryScanProgressPending": "Чекање на откривање…",
  "settings.libraryScanProgressCalculatingTotal": "Израчунавање укупног броја…",
  "settings.libraryScanProgressScannedCount": "Скенирано: {{count}}",
  "settings.libraryScanTitleMatch": "Подударање наслова",
  "settings.libraryScanFilesScanned": "Анализа медија",
  "settings.libraryScanNoTitleMatchNeeded": "Подударање наслова није потребно",
  "settings.libraryScanNoFilesToScan": "Анализа медија није потребна",
  "settings.libraryScanAlreadyRunning":
    "Скенирање библиотеке ({{facet}}) је већ у току.",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "settings.libraryScanScanningSubtitle":
    "Пронађено наслова: {{count}} · анализа медија…",
  "settings.libraryScanDoneSubtitle": "Скенирање завршено · наслова: {{count}}",
  "settings.libraryScanIssuesSubtitle":
    "Завршено уз проблеме · наслова: {{count}}",
  "settings.libraryScanFailedSubtitle": "Скенирање није успело",
  "settings.libraryScanCanceledSubtitle": "Скенирање је отказано",
  "settings.libraryScanBadgeDone": "Готово",
  "settings.libraryScanBadgeReview": "Преглед",
  "settings.libraryScanBadgeFailed": "Неуспешно",
  "settings.libraryScanBadgeCanceled": "Отказано",
  "settings.libraryScanViewTitles": "Прикажи {{count}} наслова",
  "settings.libraryScanViewTitles.one": "Прикажи {{count}} наслов",
  "settings.libraryScanViewTitles.few": "Прикажи {{count}} наслова",
  "settings.libraryScanReviewUnmatched": "Прегледај неупарене: {{count}}",
  "jobs.title": "Послови",
  "jobs.schedule": "Распоред",
  "jobs.never": "Никада",
  "jobs.runSummaryCompleted": "Завршено",
  "jobs.runSummaryRunning": "У току",
  "jobs.recentRuns": "Недавна покретања",
  "jobs.loadingRecentRuns": "Учитавање недавних покретања…",
  "jobs.noRunsYet": "Још нема забележених покретања.",
  "jobs.healthCheckIssues": "Проблеми провере здравља",
  "jobs.fullHashBackfillFailures":
    "Датотеке за које није могао да се израчуна хеш",
  "jobs.fullHashBackfillFailuresMore": "…и још неприказаних: {{count}}",
  "jobs.nextRunPrefix": "Следеће покретање: {{value}}",
  "jobs.nothingToDo": "Нема посла, проверено {{value}}",
  "jobs.startedAt": "Покренуто {{value}}",
  "activity.jobs.queuedAt": "Стављено у ред {{value}}",
  "jobs.completedAt": "Завршено {{value}}",
  "jobs.failedToTrigger": "Покретање посла није успело",
  "jobs.column.name": "Име",
  "jobs.column.schedule": "Распоред",
  "jobs.column.nextRun": "Следеће покретање",
  "jobs.column.lastRun": "Последње покретање",
  "jobs.column.status": "Статус",
  "jobs.action.run": "Покрени",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "Овај распоред више није важећи, па се скрипта по њему неће покретати. Уредите скрипту да бисте изабрали нови распоред.",
  "jobs.scheduleReason.unknown":
    "Овај распоред не може да се израчуна, па се скрипта по њему неће покретати.",
  "jobs.action.runNow": "Покрени сада",
  "jobs.cancelSearchRequested":
    "Затражено је отказивање. Тренутни корак претраге ће се завршити пре него што се преостали кораци зауставе.",
  "jobs.cancelSearchNotRunning": "Ова претрага више није у току.",
  "jobs.cancelSearchFailed": "Претрага није могла да се откаже.",
  "jobs.action.runArtworkNow": "Покрени сада (мимо распореда)",
  "jobs.status.idle": "Неактивно",
  "jobs.status.queued": "У реду чекања",
  "jobs.status.discovering": "Откривање",
  "jobs.status.running": "У току",
  "jobs.status.completed": "Завршено",
  "jobs.status.warning": "Упозорење",
  "jobs.status.failed": "Неуспешно",
  "jobs.status.paused": "Паузирано",
  "jobs.status.cancelling": "Отказивање",
  "jobs.status.cancelled": "Отказано",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "Радни простори преузимања ({{workspaces}}) држе распаковане архиве, бајтова: {{bytes}}",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "Преузимања чије распакивање није успело ни у једном покушају: {{blocked}}; поново покрените њихов увоз да бисте покушали опет",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "Ставке у .scry-ex фасциклама коренских фасцикли библиотеке које није направио Scryer, па остају на месту: {{unmarked}}",
  "jobs.triggerSource.manual": "Ручно",
  "jobs.triggerSource.scheduledStartup": "По распореду, при покретању",
  "jobs.triggerSource.scheduledInterval": "По распореду, у интервалу",
  "jobs.triggerSource.scheduledDaily": "По распореду, дневно",
  "jobs.triggerSource.systemInternal": "Интерно у систему",
  "jobs.triggerSource.rule": "Правило",
  "jobs.triggerSource.qualityProfile": "Профил квалитета",
  "jobs.builtin.title": "Распоред послова",
  "jobs.custom.title": "Ваши послови",
  "jobs.custom.description":
    "Скрипте које покрећете по распореду или на захтев.",
  "jobs.custom.add": "Додај посао",
  "jobs.custom.addTitle": "Додај посао",
  "jobs.custom.editTitle": "Уреди посао",
  "jobs.custom.editorDescription":
    "Напишите скрипту или упутите на скрипту на диску, па изаберите када се покреће.",
  "jobs.custom.empty":
    "Још нема послова. Додајте скрипту да бисте је покретали по распореду.",
  "jobs.custom.edit": "Уреди посао",
  "jobs.custom.enable": "Укључи посао",
  "jobs.custom.disable": "Искључи посао",
  "jobs.custom.disabled": "Искључено",
  "jobs.custom.delete": "Обриши посао",
  "jobs.custom.capturedOutput": "Забележени излаз",
  "jobs.custom.noOutput": "Још нема покретања са забележеним излазом.",
  "jobs.custom.started": "Покренуто",
  "jobs.custom.duration": "Трајање",
  "jobs.custom.exitCode": "Излазни код",
  "deletePreview.counting": "Бројање датотека за брисање...",
  "deletePreview.error": "Није могуће припремити преглед брисања.",
  "deletePreview.folderUnknown":
    "Scryer не може да утврди која фасцикла садржи датотеке овог наслова, па неће ништа брисати са диска.",
  "deletePreview.removeFromCatalogOnly": "Уклони само из каталога",
  "deletePreview.files": "Датотеке",
  "deletePreview.media": "Медији",
  "deletePreview.subtitles": "Титлови",
  "deletePreview.images": "Слике",
  "deletePreview.other": "Остало",
  "deletePreview.folders": "Фасцикле",
  "deletePreview.samplePaths": "Примери путања",
  "deletePreview.confirmPrompt":
    "Упишите DELETE да бисте потврдили ово брисање.",
  "settings.movieSettingsSaved": "Подешавања филмова су сачувана.",
  "settings.seriesSettingsSaved": "Подешавања серија су сачувана.",
  "settings.qualityProfileSection": "Профил квалитета",
  "settings.qualityProfileGlobalLabel":
    "Подразумевани профил квалитета (глобално)",
  "settings.qualityProfileNameRequired": "Назив профила квалитета је обавезан.",
  "settings.qualityProfileNameDuplicate":
    "Називи профила квалитета морају бити јединствени.",
  "settings.qualityProfileGlobalHelp":
    "Користи се када га категорија не надјачава.",
  "settings.qualityProfileOverrideLabel": "Надјачавање квалитета: {{category}}",
  "settings.qualityProfileOverridesLabel":
    "Надјачавања профила квалитета по категорији",
  "settings.qualityProfileOverrideHelp":
    "Користите наслеђивање да би се за ову категорију садржаја користила глобална подразумевана вредност.",
  "settings.qualityProfileInheritLabel": "Наследи глобално",
  "settings.qualityProfileInheritNamed": "Наследи глобално ({{name}})",
  "settings.qualityProfileCatalogInvalid":
    "Каталог профила квалитета није важећи JSON.",
  "settings.qualityProfileUnknown": "Непознат ID профила квалитета „{{id}}“.",
  "settings.qualitySettingsSaved": "Подешавања квалитета су сачувана.",
  "settings.audioLanguagePreferences": "Преференције језика звука",
  "settings.audioLanguagePreferencesInfo":
    "Рангира издања по језику звука без одбијања. За разлику од обавезних језика, издање без ових језика се ипак узима када нема бољег и замењује се када се појави боље.",
  "settings.libraryAudioLanguagePreferencesHelp":
    "Надјачавања за ову библиотеку. Празна листа или избор наслеђивања користи подразумевано из каталога.",
  "settings.audioPreferredLanguages": "Пожељни језици",
  "settings.audioPreferredLanguagesHint":
    "По редоследу предности. Издање са првим језиком рангира се изнад издања само са другим, и тако даље. Датотека без иједног од њих остаје циљ за надоградњу.",
  "settings.audioPreferredMoveUp": "Помери {{language}} нагоре",
  "settings.audioPreferredMoveDown": "Помери {{language}} надоле",
  "settings.audioOptionalLanguages": "Опциони језици",
  "settings.audioOptionalLanguagesHint":
    "Пожељно, али није обавезно. Међу издањима истог квалитета побеђује оно које има више ових језика.",
  "settings.audioOptionalKeepSearching":
    "Настави претрагу за опционим језицима",
  "settings.audioOptionalKeepSearchingHint":
    "Када је укључено, датотека без опционих језика остаје циљ за надоградњу. Када је искључено, таква издања је и даље замењују када се пронађу, али се не траже.",
  "settings.downloadClientRoutingSaved":
    "Рутирање клијената за преузимање је сачувано.",
  "settings.downloadClientRoutingSavedFor":
    "Рутирање клијената за преузимање је сачувано за „{{name}}“.",
  "settings.delayProfiles": "Профили одлагања",
  "settings.acquisition": "Прибављање",
  "settings.acquisitionSaved": "Подешавања прибављања су сачувана.",
  "settings.acquisitionIntro":
    "RSS је уобичајени пут прибављања: свака тражена ставка се активно претражује једном по индексеру, а затим прати преко RSS-а. Активно допуњавање је одмерено и коначно.",
  "settings.acquisitionEnabled": "Укључи аутоматско прибављање",
  "settings.acquisitionEnabledHelp":
    "Покреће позадинску петљу прибављања: пролазе претраге усклађивања и RSS подударање.",
  "qualityProfile.minUpgradeScoreDelta": "Најмања разлика бодова у истом нивоу",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "Издање у истом нивоу квалитета мора да надмаши бодове тренутне датотеке бар за оволико.",
  "qualityProfile.minMissingEpisodesForPack":
    "Најмање епизода које недостају за пакет",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "Пакет сезоне се тражи само када недостаје бар оволико епизода сезоне. Подразумевано 2. Са 1, аутоматска претрага за једну епизоду која недостаје може да узме и пакет, који може да преузме епизоде које већ имате.",
  "qualityProfile.minMissingPercentForSeriesPack":
    "Најмање епизода које недостају за пакет више сезона (%)",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "Пакет више сезона се разматра само када недостаје више од овог процента епизода серије. Подразумевано 30. Са 0, свака епизода која недостаје испуњава услов; са 100, пакети више сезона се никада не узимају.",
  "settings.acquisitionConvergence": "Усклађивање и темпо",
  "settings.acquisitionPollIntervalSeconds": "Интервал провере (секунде)",
  "settings.acquisitionPollIntervalSecondsHelp":
    "Колико често се клијенти за преузимање проверавају због неуспелих преузимања.",
  "settings.acquisitionWalkIntervalSeconds":
    "Интервал пролаза претраге (секунде)",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Колико често се библиотека проверава због медија који недостају или могу да се надограде и претражује се група наслова. Додавање наслова, измена профила квалитета и сличне промене одмах покрећу пролаз. Пролаз се никада не покреће чешће од интервала провере.",
  "settings.acquisitionWalkIntensity": "Интензитет пролаза претраге",
  "settings.acquisitionWalkIntensityHelp":
    "Колико ресурса машине пролаз претраге сме да користи. „Нормално“ само прелази на „Тихо“ када више од 10.000 ставки недостаје или је испод границе квалитета, да би велика библиотека остала у позадини. „Интензивно“ никада не прелази.",
  "settings.acquisitionWalkIntensity.QUIET":
    "Тихо: око десетине времена, један по један наслов",
  "settings.acquisitionWalkIntensity.NORMAL":
    "Нормално: око петине времена, два наслова истовремено",
  "settings.acquisitionWalkIntensity.EAGER":
    "Интензивно: око половине времена, четири наслова истовремено",
  "settings.acquisitionMaxScopesPerCycle":
    "Највише ставки процењених по циклусу",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Горња граница процене за један циклус допуњавања. Стварну учесталост захтева одређују ограничења индексера, а не овај број.",
  "settings.acquisitionReconvergeDays": "Поновно усклађивање после (дана)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 га искључује (препоручено): усклађене ставке се прате преко RSS-а. Укључите само као хитну поновну проверу када се фид покаже непотпуним.",
  "settings.movieAvailability": "Доступност филма",
  "settings.libraryMovieAvailabilityDescription":
    "Надјачава подешавања доступности за филмове у овој библиотеци. Сваки филм и даље може да постави сопствену најмању доступност.",
  "settings.movieAvailabilityFacetDescription":
    "Када аутоматска претрага почиње да тражи филм. Свака библиотека филмова може да надјача ова подешавања, а сваки филм може да постави сопствену најмању доступност.",
  "settings.movieDefaultAvailability": "Подразумевана најмања доступност",
  "settings.movieDefaultAvailabilityHelp":
    "Важи за сваки филм који не поставља сопствену најмању доступност.",
  "settings.movieReleaseMarket": "Тржиште издавања",
  "settings.movieReleaseMarketHelp":
    "Двословни ISO-3166 код земље за избор датума биоскопског, дигиталног и физичког издања.",
  "settings.movieAvailabilityDelay": "Померај доступности (дана)",
  "settings.movieAvailabilityDelayHelp":
    "Негативне вредности омогућавају раније прибављање; позитивне га одлажу. Нула почиње на датум издања.",
  "settings.movieAvailabilityStatus.available": "Доступно",
  "settings.movieAvailabilityStatus.waiting": "Чека се",
  "settings.movieAvailabilityStatus.unknown": "Непознато",
  "settings.movieAvailability.known": "Познат датум",
  "settings.movieAvailability.estimated": "Процењен датум",
  "settings.movieAvailability.reason.available": "Изабрани праг је достигнут.",
  "settings.movieAvailability.reason.release_dates_unknown":
    "Датуми издања још нису познати.",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "Освежавање датума за изабрано тржиште.",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "Датум биоскопског издања није познат.",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "Датум дигиталног или физичког издања није познат.",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "Познат датум кућног издања није могао да се прочита.",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "Процењено према најранијем дигиталном или физичком издању на било ком тржишту.",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "Процењено на 90 дана после најранијег биоскопског издања на било ком тржишту.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "Процењено према најранијем биоскопском издању на било ком тржишту.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "Процењено према најранијем кућном издању на било ком тржишту.",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "Чека се датум издања.",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "Важећи датум издања је ван опсега.",
  "settings.delayProfileExisting": "Постојећи профили одлагања",
  "settings.delayProfileNone":
    "Нема подешених профила одлагања. Издања ће се узимати одмах.",
  "settings.delayProfileCreate": "Направи профил",
  "settings.delayProfileCreateNew": "Направи нови профил одлагања",
  "settings.delayProfileEdit": "Уреди профил",
  "settings.delayProfileConfirmDiscardTitle":
    "Одбацити тренутне измене профила одлагања?",
  "settings.delayProfileConfirmDiscardDescription":
    "Тренутне измене профила одлагања биће изгубљене.",
  "settings.delayProfileDeleteConfirm": "Обрисати овај профил одлагања?",
  "settings.delayProfileNameLabel": "Име",
  "settings.delayProfileNamePlaceholder": "нпр. Чекај бољи квалитет",
  "settings.delayProfileNameRequired": "Назив профила одлагања је обавезан.",
  "settings.delayProfileUsenetDelay": "Usenet одлагање (минути)",
  "settings.delayProfileUsenetDelayHelp":
    "Колико дуго се usenet издања задржавају пре узимања. 0 = узми одмах.",
  "settings.delayProfileTorrentDelay": "Торент одлагање (минути)",
  "settings.delayProfileTorrentDelayHelp":
    "Колико дуго се торент издања задржавају пре узимања. 0 = узми одмах.",
  "settings.delayProfileProtocolModeLabel": "Режим протокола",
  "settings.delayProfileProtocolModeHelp":
    "Одлагања се мере од тренутка када је индексер објавио издање. Пожељни протокол бира између иначе једнаких издања и одређује право на заобилажење.",
  "settings.delayProfileProtocolMode.preferUsenet": "Предност Usenet-у",
  "settings.delayProfileProtocolMode.preferTorrent": "Предност торенту",
  "settings.delayProfileProtocolMode.onlyUsenet": "Само Usenet",
  "settings.delayProfileProtocolMode.onlyTorrent": "Само торент",
  "settings.delayProfileMinAge": "Најмања старост (минути)",
  "settings.delayProfileMinAgeHelp":
    "Само Usenet. Строга граница — издања млађа од овога се задржавају без обзира на бодове. Спречава узимање непотпуних NZB датотека. 0 = искључено.",
  "settings.delayProfileBypassLabel": "Праг бодова за заобилажење",
  "settings.delayProfileBypassPlaceholder":
    "Оставите празно да се никада не заобилази",
  "settings.delayProfileBypassHelp":
    "Ако издање на пожељном протоколу има бодове једнаке овом прагу или веће, узима се одмах без обзира на одлагање.",
  "settings.delayProfileBypassHighestQualityLabel":
    "Заобиђи одлагање за највиши квалитет",
  "settings.delayProfileBypassHighestQualityHelp":
    "Издање највишег квалитета које испуњава услове узима се одмах када је на пожељном протоколу.",
  "settings.delayProfileFacetsLabel": "Важи за",
  "settings.delayProfileFacetsHelp":
    "За које типове садржаја важи овај профил. Оставите све неозначено за све типове.",
  "settings.delayProfileLibrariesLabel": "Библиотеке",
  "settings.delayProfileLibrariesHelp":
    "Библиотеке за које важи овај профил. Оставите све изабрано да важи за сваку библиотеку. Брисање последње библиотеке профила искључује профил.",
  "settings.delayProfileUnknownLibrary": "Непозната библиотека",
  "settings.delayProfileAllFacets": "Све",
  "settings.delayProfileTagsLabel": "Ознаке",
  "settings.delayProfileTagsPlaceholder":
    "Ознаке раздвојене зарезима (празно = подразумевано за све)",
  "settings.delayProfileTagsHelp":
    "Упарује наслове по ознаци. Празно значи да је овај профил подразумевани за све остало.",
  "settings.delayProfilePriorityLabel": "Приоритет",
  "settings.delayProfilePriorityHelp":
    "Мањи број = виши приоритет. Побеђује први профил који се подудара.",
  "settings.delayProfileEnabledLabel": "Укључено",
  "settings.delayProfilesSaved": "Профили одлагања су сачувани.",
  "settings.delayProfileSaveError": "Чување профила одлагања није успело.",
  "settings.seedingProfiles": "Профили донирања",
  "settings.seedingProfileExisting": "Постојећи профили донирања",
  "settings.seedingProfileNone":
    "Нема подешених профила донирања. Торенти се узимају без Scryer циљева донирања и прате сопствена ограничења клијента за преузимање.",
  "settings.seedingProfileCreate": "Направи профил",
  "settings.seedingProfileCreateNew": "Направи нови профил донирања",
  "settings.seedingProfileEdit": "Уреди профил",
  "settings.seedingProfileConfirmDiscardTitle":
    "Одбацити тренутне измене профила донирања?",
  "settings.seedingProfileConfirmDiscardDescription":
    "Тренутне измене профила донирања биће изгубљене.",
  "settings.seedingProfileDeleteConfirm": "Обрисати овај профил донирања?",
  "settings.seedingProfileNameLabel": "Име",
  "settings.seedingProfileNamePlaceholder": "нпр. Приватни трекер — однос 1.0",
  "settings.seedingProfileGoalPlaceholder":
    "Оставите празно за сопствено ограничење клијента",
  "settings.seedingProfileRatioLabel": "Однос",
  "settings.seedingProfileRatioHelp":
    "Донирање се зауставља када се достигне овај однос дељења. Унесите 0.00 ако нема обавезе донирања; поштовани минимуми трекера могу да га повећају. Празно препушта одлуку сопственом ограничењу клијента за преузимање.",
  "settings.seedingProfileNameRequired": "Унесите име овог профила.",
  "settings.seedingProfileRatioInvalid":
    "Унесите број нула или већи или оставите празно.",
  "settings.seedingProfileDurationInvalid":
    "Унесите трајање као 90m, 36h, 1d 12h или 2w или оставите празно.",
  "settings.seedingProfileMinimumSeedersInvalid":
    "Унесите цео број 0 или већи или оставите празно.",
  "settings.seedingProfileSeedTimeFormatHint":
    "Трајање као 90m, 36h, 1d 12h или 2w. Обичан број значи минуте.",
  "settings.seedingProfileSeedTimeLabel": "Време донирања",
  "settings.seedingProfileMinimumSeedersLabel": "Најмање донора",
  "settings.seedingProfileMinimumSeedersHelp":
    "Издања са индексера који користи овај профил морају имати бар оволико донора да би се узела. Оставите празно за системско подразумевано; унесите 0 да бисте искључили проверу.",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "Индексери који не пријављују број донора увек испуњавају услов.",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "Профил који је додељен само преко ставке рутирања клијента за преузимање не примењује свој минимум: провера се ради пре избора клијента, па гледа профил индексера, затим профил увезен из Prowlarr-а, па подразумевани профил.",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "Празно поље наслеђује подешавање „Подразумевано најмање донора“, а не вредност увезену из Prowlarr-а — додела овог профила индексеру којим управља Prowlarr замењује тај увезени минимум.",
  "settings.seedingProfileMinimumSeedersPlaceholder":
    "Оставите празно за системско подразумевано",
  "settings.seedingProfileMinimumSeedersOffBadge": "Провера донора искључена",
  "settings.seedingProfileMinimumSeedersBadge": "≥ {{value}} донора",
  "settings.seedingMinimumSeedersFloorLabel": "Подразумевано најмање донора",
  "settings.seedingMinimumSeedersFloorHelp":
    "Примењује се када ниједан профил донирања не покрива индексер са ког је издање дошло. Унесите 0 да бисте свуда дозволили издања без донора.",
  "settings.seedingMinimumSeedersFloorSaved":
    "Подразумевани најмањи број донора је сачуван.",
  "settings.seedingProfileSeedTimeHelp":
    "Донирање се зауставља када торент донира оволико дуго. Празно препушта одлуку сопственом ограничењу клијента за преузимање.",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "Transmission нема ограничење укупног времена донирања, па се ово тамо пресликава на ограничење неактивности.",
  "settings.seedingProfileBehaviorColumn": "Понашање",
  "settings.seedingProfileSeasonPackSummary": "Пакети сезона: {{value}}",
  "settings.seedingProfileIgnoresMinimums": "Занемарује минимуме трекера",
  "settings.seedingProfileNoneAvailable":
    "Још нема профила — направите га у Подешавања → Профили донирања",
  "settings.seedingProfileSeasonPackAdvanced":
    "Надјачавања за пакете сезона (напредно)",
  "settings.seedingProfileSeasonPackModeLabel": "Циљеви за пакете сезона",
  "settings.seedingProfileSeasonPackModeHelp":
    "Наслеђивање користи горње циљеве и за пакете сезона. Надјачавање уместо њих примењује циљеве за пакете сезона.",
  "settings.seedingProfileSeasonPackInherit": "Наследи",
  "settings.seedingProfileSeasonPackOverride": "Надјачај",
  "settings.seedingProfileSeasonPackRatioLabel": "Однос за пакете сезона",
  "settings.seedingProfileSeasonPackSeedTimeLabel":
    "Време донирања за пакете сезона",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "Користи се само у режиму надјачавања. Однос 0.00 значи да нема обавезе донирања; поштовани минимуми трекера могу да га повећају. Празно поље препушта тај циљ клијенту за преузимање.",
  "settings.seedingProfileHonorTrackerMinimumsLabel": "Поштуј минимуме трекера",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "Подиже израчунате циљеве на најмањи однос и време донирања које издање наводи, да приватни трекери не би забележили hit and run.",
  "settings.seedingProfilePostImportTrackingLabel": "После увоза",
  "settings.seedingProfilePostImportTrackingHelp":
    "Да ли Scryer наставља да управља торентом када се датотеке увезу.",
  "settings.seedingProfilePostImportTrackingPark":
    "Управљај док се циљеви не испуне",
  "settings.seedingProfilePostImportTrackingHandOff":
    "Препусти клијенту за преузимање",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "Препуштено",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "После увоза Scryer престаје да управља овим торентом: ставка остаје у клијенту, никада се аутоматски не уклања и излази из реда чекања. Циљеви донирања и радња по испуњењу циља више не важе — важе сопствена ограничења клијента. Датотеке се и даље увозе чврстом везом или копирањем док торент донира.",
  "settings.seedingProfileGoalMetActionLabel": "Када се циљ испуни",
  "settings.seedingProfileGoalMetActionHelp":
    "Шта се дешава са торентом када се достигне циљ донирања.",
  "settings.seedingProfileGoalMetRemoveEntry": "Уклони ставку",
  "settings.seedingProfileGoalMetStopSeeding": "Заустави донирање",
  "settings.seedingProfileGoalMetKeep": "Настави донирање",
  "settings.seedingProfileNeverRemoveLabel": "Никада не уклањај",
  "settings.seedingProfileNeverRemoveHelp":
    "Блокира свако аутоматско уклањање торената узетих под овим профилом, чак и после испуњења циља. Морате их уклонити сами.",
  "settings.seedingProfileNeverRemoveBadge": "Никада се не уклања",
  "settings.seedingProfileDefaultTitle": "Подразумевани профил донирања",
  "settings.seedingProfileDefaultLabel":
    "Важи када се ништа конкретније не подудара",
  "settings.seedingProfileDefaultHelp":
    "Користи се за узимања торената када ни индексер ни ставка рутирања клијента за преузимање не наводе профил.",
  "settings.seedingProfileDefaultNone":
    "Без подразумеваног — користи сопствена ограничења клијента",
  "settings.seedingProfileDefaultBadge": "Подразумевани",
  "settings.seedingProfileMissing": "Профил „{{id}}“ недостаје",
  "settings.seedingProfileSaved": "Профил донирања је сачуван.",
  "settings.seedingProfileSaveError": "Чување профила донирања није успело.",
  "settings.seedingProfileDeleted": "Профил донирања је обрисан.",
  "settings.seedingProfileDeleteError": "Брисање профила донирања није успело.",
  "settings.seedingProfileDefaultSaved":
    "Подразумевани профил донирања је сачуван.",
  "settings.seedingProfileProwlarrManaged": "Управља Prowlarr",
  "settings.seedingProfileProwlarrManagedMinimum":
    "Управља Prowlarr · најмање донора: {{count}}",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "Управља Prowlarr · најмање 1 донор",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "Управља Prowlarr · провера донора искључена",
  "settings.seedingProfileInherit": "Наследи подразумевани",
  "settings.seedingProfileInheritProwlarrMinimum":
    "Наследи подразумевани · Prowlarr минимум донора: {{count}}",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "Наследи подразумевани · Prowlarr минимум 1 донор",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "Наследи подразумевани · Prowlarr провера донора искључена",
  "settings.seedingProfileRoutingInherit": "Наследи глобално подразумевано",
  "settings.seedingProfileColumn": "Профил донирања",
  "settings.seedingProfileIndexerLabel": "Профил донирања за {{name}}",
  "settings.seedingProfileRoutingLabel": "Профил донирања за {{name}}",
  "settings.seedingProfileNotApplicable": "Само торент индексери",
  "status.indexerSeedingProfileSaving": "Чување профила донирања…",
  "status.indexerSeedingProfileSaved":
    "Профил донирања је сачуван за „{{name}}“.",
  "settings.mediaServersSection": "Везе са медијским серверима",
  "settings.mediaServerCreate": "Сачувај медијски сервер",
  "settings.mediaServerCreateNew": "Повежи нови медијски сервер",
  "settings.mediaServerUpdate": "Ажурирај медијски сервер",
  "settings.mediaServerConfirmDiscardTitle":
    "Одбацити тренутне измене медијског сервера?",
  "settings.mediaServerConfirmDiscardDescription":
    "Тренутне измене медијског сервера биће изгубљене.",
  "settings.mediaServerAuthCapabilities": "Дозволе",
  "settings.mediaServerAutoAddEnabled":
    "Аутоматски додај нове проверене кориснике",
  "settings.mediaServerRefreshOffer":
    "Освежи библиотеку овог сервера када Scryer увезе, преименује, обрише или премести медије",
  "settings.mediaServerRefreshOfferHelp":
    "Претплаћује ову везу у Обавештењима на: {{events}}. Можете то тамо променити или уклонити.",
  "settings.mediaServerRefreshPluginMissing":
    "Освежавање библиотеке после увоза захтева додатак за обавештења овог сервера, који није инсталиран. Да бисте га инсталирали, отворите",
  "settings.mediaServerSiloApiUrl": "Адреса Silo API-ја",
  "settings.mediaServerSiloApiUrlHelp":
    "За Jellyfin везу коју служи Silo: сопствена API адреса Silo-а, коју Scryer користи за оно што Jellyfin API не може, нпр. слање преклопа. Оставите празно за Jellyfin.",
  "settings.mediaServerSiloDetected": "Silo откривен",
  "settings.mediaServerPathMappings": "Мапирања путања",
  "settings.mediaServerPathMappingsHelp":
    "Свако правило се чува као путања на серверу => путања у Scryer-у.",
  "settings.mediaServerValidation": "Име и основни URL су обавезни.",
  "settings.noMediaServersFound": "Нису пронађене везе са медијским серверима.",
  "settings.capabilities": "Могућности",
  "settings.credentials": "Акредитиви",
  "settings.watchHistory": "Историја гледања",
  "settings.watchHistoryNotRead": "Још није прочитана",
  "settings.watchHistoryLastFullRead": "Последње потпуно читање {{time}}",
  "settings.watchHistoryIncomplete": "Последње читање непотпуно",
  "settings.watchHistoryIncompleteHelp":
    "Правила животног циклуса сматрају историју гледања непознатом док се сваки укључени медијски сервер не прочита у целости. Разлог: {{reason}}",
  "settings.watchHistorySignalCount":
    "Одгледане ставке: {{count}}, повезани налози: {{accounts}}",
  "settings.watchHistoryDisabled": "Не чита се док је искључено",
  "settings.watchHistoryStale": "Застарело",
  "settings.watchHistoryStaleHelp":
    "Правила животног циклуса сматрају историју гледања непознатом док се сваки укључени медијски сервер недавно не прочита у целости.",
  "settings.watchSyncReason.credentialMissing":
    "За ову везу није сачуван API кључ.",
  "settings.watchSyncReason.providerUnsupported":
    "Овај тип медијског сервера не подржава читање историје гледања.",
  "settings.watchSyncReason.baseUrlInvalid":
    "Основни URL везе није употребљива адреса.",
  "settings.watchSyncReason.plexServerNotSelected":
    "За ову везу није изабран Plex сервер.",
  "settings.watchSyncReason.plexServerUnreachable":
    "Изабрани Plex сервер није наведен на налогу или нема наведену адресу преко које је доступан.",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "Повезани Plex налог има ID који сервер не може да пронађе.",
  "settings.watchSyncReason.participantIdMissing":
    "Повезани налог нема ID корисника медијског сервера.",
  "settings.watchSyncReason.accessDenied": "Медијски сервер је одбио приступ.",
  "settings.watchSyncReason.requestRejected":
    "Медијски сервер је одбио захтев.",
  "settings.watchSyncReason.requestFailed":
    "Медијски сервер није био доступан.",
  "settings.watchSyncReason.responseUnreadable":
    "Медијски сервер је послао одговор који Scryer није могао да прочита.",
  "settings.watchSyncReason.itemsUnreadable":
    "Неке одгледане ставке нису могле да се прочитају.",
  "settings.watchSyncReason.pagingNotHonoured":
    "Медијски сервер није вратио историју гледања страницу по страницу како је тражено.",
  "settings.watchSyncReason.filterNotHonoured":
    "Медијски сервер је вратио неодгледане ставке када су тражене одгледане.",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "Неки одгледани филмови нису могли да се упаре са насловом у библиотеци.",
  "settings.watchSyncReason.unplacedFavorites":
    "Неки омиљени нису могли да се упаре са медијима у библиотеци, па се омиљени тог налога не сматрају познатим.",
  "settings.watchSyncReason.storeFailed":
    "Scryer није могао да сачува прочитану историју гледања.",
  "settings.watchSyncReason.sourceUnavailable":
    "Читање историје гледања није доступно у овој верзији програма.",
  "settings.apiKeyConfigured": "API кључ сачуван",
  "settings.apiKeyMissing": "API кључ недостаје",
  "settings.plexServerSelected": "Plex сервер изабран",
  "settings.plexServerMissing": "Plex сервер није изабран",
  "settings.discoverPlexServers": "Пријава преко Plex-а за проналажење сервера",
  "settings.plexServer": "Plex сервер",
  "settings.plexServerDiscoveryEmpty":
    "Plex није вратио ниједан доступан сервер.",
  "settings.plexServerDiscoveryRequired":
    "Пријавите се преко Plex-а и изаберите сервер пре укључивања Plex пријаве, повезивања или аутоматског додавања.",
  "settings.setupViaApiKey": "Подеси преко API кључа",
  "settings.loginAsAdmin": "Пријави се као администратор",
  "settings.clearSavedApiKey": "Обриши сачувани API кључ",
  "settings.adminUsername": "Корисничко име администратора",
  "settings.adminPassword": "Лозинка администратора",
  "settings.downloadClientCreate": "Повежи клијент за преузимање",
  "settings.downloadClientCreateNew": "Повежи клијент за преузимање",
  "settings.downloadClientUpdate": "Ажурирај клијент за преузимање",
  "settings.downloadClientConfirmDiscardTitle":
    "Одбацити тренутне измене клијента за преузимање?",
  "settings.downloadClientConfirmDiscardDescription":
    "Тренутне измене клијента за преузимање биће изгубљене.",
  "settings.downloadClientUseSsl": "Користи SSL",
  "settings.downloadClientUrlBase": "Основа URL-а",
  "settings.downloadClientUrlPreview": "Израчунати основни URL",
  "settings.downloadClientCategory": "Категорија",
  "settings.downloadClientRecentPriority": "Приоритет у реду за недавна издања",
  "settings.downloadClientOlderPriority": "Приоритет у реду за старија издања",
  "settings.downloadClientPriorityForce": "Принудан",
  "settings.downloadClientPriorityVeryHigh": "Веома висок",
  "settings.downloadClientPriorityHigh": "Висок",
  "settings.downloadClientPriorityNormal": "Нормалан",
  "settings.downloadClientPriorityLow": "Низак",
  "settings.downloadClientPriorityVeryLow": "Веома низак",
  "settings.downloadClientPriority": "Приоритет",
  "settings.downloadClientRemoveCompleted": "Уклони завршена",
  "settings.downloadClientRemoveFailed": "Уклони неуспела",
  "settings.downloadClientRemoveFailedTorrentHelp":
    "„Уклони неуспела“ обухвата преузимања која нису успела у клијенту. Торент чији је увоз Scryer одбио увек се чисти као увезени: донира до свог циља, па га клијент уклања.",
  "settings.downloadClientUseSslInfo":
    "Користи SSL/TLS при повезивању са овим клијентом за преузимање.",
  "settings.downloadClientFilesystemPathMapping":
    "Мапирање путања система датотека (напредно)",
  "settings.downloadClientFilesystemPathMappingHelp":
    "Мапирања удаљених путања ретко су потребна. Користите их само када Scryer и овај клијент за преузимање виде исту фасциклу за преузимања на различитим путањама.",
  "settings.downloadClientRemotePathMappings": "Мапирања удаљених путања",
  "settings.downloadClientRemotePathMappingsHelp":
    "Свако правило се чува као REMOTE => LOCAL.",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "Удаљена путања",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "Путања коју пријављује клијент за преузимање.",
  "settings.downloadClientRemotePathMappingsLocalLabel": "Локална путања",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Путања коју Scryer треба да користи на овој машини.",
  "settings.downloadClientRemotePathMappingsAdd": "Додај мапирање",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "Још нема подешених мапирања путања. Додајте га само ако Scryer не може да прочита путању коју пријављује клијент за преузимање.",
  "settings.downloadClientRemotePathMappingsExampleLabel": "Пример",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "Удаљена путања је обавезна када постоји ред мапирања.",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "Локална путања је обавезна када постоји ред мапирања.",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "Локална путања мора бити апсолутна.",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "Удаљена путања понавља друго мапирање у овом клијенту.",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd подржава API кључ или корисничко име и лозинку. За Decypharr је то обично хост :8282, основа URL-а /sabnzbd, корисничко име = ваш Arr URL, лозинка = ваш Arr токен.",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "За NzbDav, усмерите SAB-компатибилна завршена преузимања на монтирану путању completed-symlinks, проверите да Scryer може локално да чита то монтирање и додајте мапирања удаљених путања ако NzbDav пријављује другачију видљиву путању.",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "За qBittorrent преко Decypharr-а, користите свој Arr URL као корисничко име и свој Arr токен као лозинку. Поставите одговарајуће Arr име, нпр. radarr или sonarr, у Рутирању клијената за преузимање за ту врсту медија.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Увоз завршених преузимања ради само са путања које Scryer може локално да чита. За Decypharr и NzbDav, Scryer увози из фасцикле завршених симболичких веза коју пријављује клијент, зато монтирајте ту путању у Scryer и додајте мапирања удаљених путања када се пријављене путање разликују.",
  "settings.downloadClientNamePlaceholder": "Мој клијент за преузимање",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "нпр. api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "Статус",
  "settings.downloadClientLastError": "Грешка",
  "settings.downloadClientLastSeen": "Виђен {{time}}",
  "settings.downloadClientNoActivity": "Нема активности",
  "settings.downloadClientRoutingScope":
    "Метаподаци клијента за преузимање за {{scope}}",
  "settings.downloadClientRoutingGloballyEnabled": "Глобално укључено",
  "settings.downloadClientRoutingEnabled": "Укључено",
  "settings.noDownloadClientsFound": "Нису пронађени клијенти за преузимање.",
  "settings.indexerRoutingScope": "Метаподаци индексера за {{scope}}",
  "settings.indexerRoutingCategories": "Категорије",
  "settings.indexerRoutingGloballyEnabled": "Глобално укључено",
  "settings.indexerRoutingEnabled": "Укључено",
  "settings.indexerRoutingCategoriesPlaceholder": "Изаберите категорије",
  "settings.indexerRoutingNoIndexers": "Нису пронађени индексери.",
  "settings.indexerRoutingCustomCategories": "Прилагођени кодови",
  "settings.indexerRoutingCustomCategoryPlaceholder":
    "Бројчани ID из могућности индексера",
  "settings.indexerRoutingCustomCategoryAdd": "Додај",
  "settings.indexerRoutingIndexerCategories": "Такође на овом индексеру",
  "settings.indexerCategorySeries": "Серије",
  "settings.indexerCategoryMovies": "Филмови",
  "settings.indexerCategoryOther": "Остало",
  "settings.indexerCategoryForeign": "Страно",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "Спорт",
  "settings.indexerCategoryAnime": "Аниме",
  "settings.indexerCategoryDocumentary": "Документарно",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "Разно",
  "indexerCategory.labelCategory": "Категорија",
  "settings.downloadClientValidation": "Име и хост су обавезни.",
  "settings.downloadClientBaseUrlRequired": "Потребни су важећи хост и порт.",
  "settings.folderTemplateLabel": "Шаблон фасцикле",
  "settings.folderTemplatePlaceholder": "Пример",
  "settings.folderTemplateRequired": "Шаблон фасцикле је обавезан.",
  "settings.seasonFolderTemplateLabel": "Шаблон фасцикле сезоне",
  "settings.seasonFolderTemplatePlaceholder": "Сезона {season}",
  "settings.seasonFolderTemplateRequired":
    "Шаблон фасцикле сезоне је обавезан.",
  "settings.specialsFolderTemplateLabel": "Шаблон фасцикле специјала",
  "settings.specialsFolderTemplatePlaceholder": "Специјали",
  "settings.specialsFolderTemplateRequired":
    "Шаблон фасцикле специјала је обавезан.",
  "settings.seasonFolderTemplateMustContainSeason":
    "Шаблон фасцикле сезоне мора да садржи {season}.",
  "settings.seasonFolderValidationUnknownToken":
    "Шаблони фасцикли сезона подржавају {season}, токене наслова, године и спољних ID-јева. Неважећи токен: {{token}}",
  "settings.folderRenameSectionTitle": "Преименовање фасцикли",
  "settings.folderValidationUnknownToken":
    "Шаблони фасцикли подржавају {title}, {year} и токене спољних ID-јева. Неважећи токен: {{token}}",
  "settings.folderValidationEmpty": "Шаблон фасцикле не може бити празан",
  "settings.folderValidationLeafTitleToken":
    "Последња фасцикла у шаблону мора да садржи токен наслова или спољног ID-ја",
  "settings.folderValidationIllegalCharacter":
    "Шаблон фасцикле садржи знак недозвољен у систему датотека: {{character}}",
  "settings.renameTemplateLabel": "Шаблон преименовања",
  "settings.renameTemplateNoExtensionTitle": "Сачувати без {ext}?",
  "settings.renameTemplateNoExtensionDescription":
    "Овај шаблон преименовања нема токен {ext}. Scryer ће додати екстензију сваке датотеке на крај имена.",
  "settings.renameTemplateNoExtensionConfirm": "Ипак сачувај",
  "settings.renameTemplatePlaceholder": "Пример",
  "settings.renameTemplateRequired": "Шаблон преименовања је обавезан.",
  "settings.renameCollisionPolicyLabel": "Политика сукоба",
  "settings.renameCollisionPolicySkip": "Прескочи",
  "settings.renameCollisionPolicyError": "Грешка",
  "settings.renameCollisionPolicyReplaceIfBetter": "Замени ако је боље",
  "settings.renameMissingMetadataPolicyLabel":
    "Политика за метаподатке који недостају",
  "settings.renameMissingMetadataPolicyFallbackTitle":
    "Користи наслов као резерву",
  "settings.renameMissingMetadataPolicySkip": "Прескочи",
  "settings.renameSectionTitle": "Преименовање датотека",
  "settings.renameReferenceTitle": "Референца",
  "settings.renameReferenceTokens": "Токени",
  "settings.renameReferenceFunctions": "Функције",
  "settings.renameReferenceFiles": "Датотеке",
  "settings.renameReferenceFolders": "Фасцикле",
  "settings.renameLiteralBracesLabel": "Дословне витичасте заграде",
  "settings.renameFunctionTruncateTitle": "Дужина",
  "settings.renameFunctionOptionalGroupTitle": "Опциона група",
  "settings.renameOptionalGroupDescription":
    "Приказује групу само када њен заштитни токен има вредност. Опционе групе не могу да се угнежђују.",
  "settings.renameFunctionWhitespaceTitle": "Размаци",
  "settings.renameFunctionWhitespaceDescription":
    "Користите један филтер размака да бисте изабрали раздвајач за текст токена.",
  "settings.renameFunctionPaddingTitle": "Допуна бројева",
  "settings.renameFunctionChainTitle": "Уланчавање",
  "settings.renameFunctionBracesTitle": "Витичасте заграде",
  "settings.renameTruncateFilterLabel": "Ограничава токен на првих N знакова.",
  "settings.renameNumberPaddingLabel": "Допуњава бројчане токене на N цифара.",
  "settings.renameSpaceUnderscoreFilterLabel": "Замењује размаке доњим цртама.",
  "settings.renameSpaceDotFilterLabel": "Замењује размаке тачкама.",
  "settings.renameSpaceDashFilterLabel": "Замењује размаке цртицама.",
  "settings.renameSpaceRemoveFilterLabel":
    "Уклања размаке из вредности токена.",
  "settings.renameFilterChainLabel": "Покреће филтере слева надесно.",
  "settings.renameTokenTitle": "Назив наслова",
  "settings.renameTokenYear": "Година изласка",
  "settings.renameTokenTitleWithYear":
    "Назив наслова праћен годином, додатом само када се назив већ не завршава њоме",
  "settings.renameTokenTitleWithoutYear": "Назив наслова без године на крају",
  "settings.renameTokenTitleWithArticle":
    "Наслов са почетним чланом премештеним на крај према језику метаподатака",
  "settings.renameTokenTitleFirstCharacter":
    "Прво слово или цифра после сортирања чланова према језику; чува нелатинична слова, а у крајњем случају користи _",
  "rename.namingLanguage": "Језик именовања: {{language}}",
  "rename.organizingFolderChanges":
    "Наслови којима се мења организациона фасцикла: {{count}}",
  "settings.renameTokenQuality": "Квалитет (нпр. 1080p)",
  "settings.renameTokenEdition": "Верзија (нпр. Director's Cut)",
  "settings.renameTokenImdbId": "IMDb ID",
  "settings.renameTokenTmdbId": "TMDb ID",
  "settings.renameTokenTvdbId": "TVDb ID",
  "settings.renameTokenAnidbId": "AniDB ID",
  "settings.renameTokenMalId": "MAL ID",
  "settings.renameTokenAnilistId": "AniList ID",
  "settings.renameTokenSource": "Извор (нпр. BluRay, WEB-DL)",
  "settings.renameTokenDynamicRange":
    "Динамички опсег (нпр. HDR10, DV, HDR10+)",
  "settings.renameTokenRevision": "Ревизија издања (Proper/REPACK)",
  "settings.renameTokenIs3d": "3D ознака",
  "settings.renameTokenVideoCodec": "Видео кодек (нпр. x265)",
  "settings.renameTokenAudioCodec": "Аудио кодек (нпр. DTS)",
  "settings.renameTokenAudioChannels": "Аудио канали (нпр. 5.1)",
  "settings.renameTokenAudioLanguages": "Језици аудио записа (нпр. JPN+ENG)",
  "settings.renameTokenVideoBitDepth": "Битска дубина видеа (нпр. 10)",
  "settings.renameTokenSeason": "Број сезоне",
  "settings.renameTokenSeasonOrder": "Редослед сезоне (положај у радњи)",
  "settings.renameTokenSeasonName": "Назив сезоне по нумерисању заједнице",
  "settings.renameTokenEpisode": "Број епизоде",
  "settings.renameTokenAbsoluteEpisode": "Апсолутни број епизоде",
  "settings.renameTokenEpisodeTitle": "Наслов епизоде",
  "settings.renameTokenGroup": "Група издања",
  "settings.renameTokenExt": "Екстензија датотеке",
  "settings.renameValidationUnmatchedOpen": "Неупарена отворена заграда '{'",
  "settings.renameValidationUnmatchedClose": "Неупарена затворена заграда '}'",
  "settings.renameValidationUnknownToken": "Непознат токен: {{token}}",
  "settings.renameValidationInvalidPadding":
    "Допуна бројева мора бити ASCII цео број од 0 до 240: {{padding}}",
  "settings.renameValidationInvalidFilter":
    "Неважећи филтер токена: {{filter}}",
  "settings.renameValidationEmpty": "Шаблон преименовања не може бити празан",
  "settings.renameValidationInvalidOptionalGroup": "Неважећа опциона група",
  "settings.renameValidationNestedOptionalGroup":
    "Опционе групе не могу да се угнежђују",
  "settings.renameValidationUnsupportedOptionalFallback":
    "Опционе групе не подржавају резервне гране",
  "settings.mediaSettingsSaved": "Медијска подешавања су сачувана.",
  "rename.previewButton": "Прегледај преименовање",
  "rename.previewing": "Преглед…",
  "rename.applyButton": "Примени преименовање",
  "rename.applying": "Примена…",
  "rename.currentPath": "Тренутно",
  "rename.proposedPath": "Предложено",
  "rename.planSummary":
    "Ставки: {{total}}, за преименовање: {{renamable}}, без промене: {{noop}}, сукоба: {{conflicts}}, грешака: {{errors}}",
  "rename.noRenamableFiles": "Ниједна датотека не треба да се преименује.",
  "rename.blockedFiles":
    "{{count}} датотека не може да се преименује и спречиће преименовање овог наслова.",
  "rename.blockedFiles.one":
    "{{count}} датотека не може да се преименује и спречиће преименовање овог наслова.",
  "rename.blockedFiles.few":
    "{{count}} датотеке не могу да се преименују и спречиће преименовање овог наслова.",
  "rename.sampleNote":
    "Приказано првих {{shown}} од {{renamable}} датотека за преименовање.",
  "settings.sectionTitle": "Подешавања • {{section}}",
  "settings.generalText": "Општа подешавања апликације.",
  "settings.generalPlaceholder":
    "Подесите језик и друге глобалне преференције.",
  "settings.dateTimeFormatLabel": "Формат датума и времена",
  "settings.dateTimeFormatLocale": "Регионално подразумевано",
  "settings.dateTimeFormatIso24h": "YYYY-MM-DD, 24-часовно време",
  "settings.dateTimeFormatHelp":
    "Одређује како се датуми и времена приказују у интерфејсу.",
  "settings.historyRetentionTitle": "Задржавање историје",
  "settings.historyRetentionHelp":
    "Ово чува Scryer историју видљиву корисницима и траг ревизије. Промене важе при следећем покретању одржавања.",
  "settings.historyRetentionExternalHelp":
    "Оперативно чишћење привремених података прибављања и даље ради, а ово не контролише историју коју чувају SABnzbd, NZBGet или Weaver.",
  "settings.featuresHeader": "Функције",
  "settings.apiExplorerLabel": "Укључи API истраживач",
  "settings.apiExplorerHelp":
    "Додаје GraphiQL у ставку навигације API за кориснике са дозволом за управљање системским подешавањима. Захтеви се извршавају са дозволама за библиотеку из API кључа или OAuth-а.",
  "apiExplorer.accessMode": "Приступ као",
  "apiExplorer.renameTab": "Преименуј картицу",
  "apiExplorer.tabName": "Назив картице",
  "apiExplorer.apiKey": "API кључ",
  "apiExplorer.oauth": "OAuth апликација",
  "apiExplorer.apiKeyHelp":
    "Ваше дозволе за апликацију и библиотеку, без интерактивног приступа налогу. Претплате нису доступне.",
  "apiExplorer.oauthHelp":
    "Само ваше дозволе за библиотеку. Подешавања апликације и операције налога нису доступни.",
  "apiExplorer.sessionHelp":
    "Користи вашу тренутну сесију. Нису потребни акредитиви ни подешавање клијента.",
  "settings.experimentalFeaturesLabel": "Укључи експерименталне функције",
  "settings.experimentalFeaturesHelp":
    "Експерименталне функције могу да се промене у било ком тренутку без најаве. Трудимо се да сачувамо компатибилност са претходним изменама, али то не можемо да гарантујемо.",
  "settings.personalizedDiscoveryLabel": "Персонализовано откривање",
  "settings.personalizedDiscoveryHelp":
    "Шаље сажетак ваше библиотеке мрежном пролазу за метаподатке да би Откривање могло да препоручује наслове на основу онога што имате. Искључите да би Откривање користило само јавне фидове.",
  "settings.disabledFacetsLabel": "Врсте медија",
  "settings.disabledFacetsHelp":
    "Искључује врсту медија за све кориснике. Она нестаје из навигације, откривања, претраге и бирача, а њене претраге, скенирања и освежавања се заустављају. Наслови које већ имате остају доступни.",
  "settings.disabledFacetsLastEnabled":
    "Бар једна врста медија мора остати укључена.",
  "settings.thediscdbLookupLabel":
    "Питај TheDiscDB који наслов на Blu-ray диску је филм",
  "settings.thediscdbLookupHelp":
    "Када је аутоматски увоз фасцикла Blu-ray диска, Scryer шаље TheDiscDB-у, услузи треће стране, отисак направљен од величина видео датотека диска, да би сазнао који наслов је филм. Ништа друго о вашој библиотеци или диску се не шаље.",
  "settings.srrdbFilenameRecoveryLabel":
    "Врати замагљена имена датотека са srrdb.com",
  "settings.srrdbFilenameRecoveryHelp":
    "Када аутоматски увоз из SABnzbd-а или NZBGet-а садржи видео датотеке са замагљеним именима, Scryer шаље CRC-32 контролни збир и величину сваке датотеке сервису треће стране srrdb.com да би пронашао изворно име датотеке. Ништа друго о вашој библиотеци или датотеци се не шаље. Датотеке на диску се никада не преименују.",
  "discovery.personalizedDisabled":
    "Персонализовано откривање је искључено за ову инстанцу.",
  "discovery.browseBy.action": "Акција",
  "discovery.browseBy.adventure": "Авантура",
  "discovery.browseBy.comedy": "Комедија",
  "discovery.browseBy.crime": "Криминал",
  "discovery.browseBy.documentary": "Документарци",
  "discovery.browseBy.drama": "Драма",
  "discovery.browseBy.family": "Породични",
  "discovery.browseBy.fantasy": "Фантастика",
  "discovery.browseBy.history": "Историја",
  "discovery.browseBy.horror": "Хорор",
  "discovery.browseBy.mystery": "Мистерија",
  "discovery.browseBy.romance": "Романса",
  "discovery.browseBy.science-fiction": "Научна фантастика",
  "discovery.browseBy.thriller": "Трилери",
  "discovery.browseBy.war": "Ратни",
  "discovery.browseBy.western": "Вестерни",
  "discovery.browseBy.sports": "Спорт",
  "discovery.browseBy.supernatural": "Натприродно",
  "discovery.browseBy.coming-of-age": "Одрастање",
  "discovery.browseBy.found-family": "Изабрана породица",
  "discovery.browseBy.revenge": "Освета",
  "discovery.browseBy.heist": "Пљачке",
  "discovery.browseBy.time-travel": "Путовање кроз време",
  "discovery.browseBy.dystopia": "Дистопија",
  "discovery.browseBy.cyberpunk": "Сајберпанк",
  "discovery.browseBy.superhero": "Суперхероји",
  "discovery.browseBy.vampire": "Вампири",
  "discovery.browseBy.zombie": "Зомбији",
  "discovery.browseBy.survival": "Преживљавање",
  "discovery.browseBy.space": "Свемир",
  "discovery.browseBy.detective": "Детективи",
  "discovery.browseBy.organized-crime": "Организовани криминал",
  "discovery.browseBy.period-drama": "Историјске драме",
  "discovery.browseBy.psychological": "Психолошки",
  "discovery.browseBy.mythology": "Митологија",
  "discovery.browseBy.isekai": "Исекаи",
  "discovery.browseBy.mecha": "Меха",
  "discovery.browseBy.martial-arts": "Борилачке вештине",
  "discovery.browseBy.music": "Музика",
  "discovery.browseBy.workplace": "Радно место",
  "discovery.browseBy.medical": "Медицина",
  "discovery.browseBy.military": "Војска",
  "discovery.browseBy.spy": "Шпијуни",
  "discovery.browseBy.royal-politics": "Краљевске интриге",
  "discovery.browseBy.first-love": "Прва љубав",
  "discovery.browseBy.forbidden-love": "Забрањена љубав",
  "discovery.browseBy.lgbtq": "LGBTQ+",
  "discovery.browseBy.samurai": "Самураји",
  "discovery.browseBy.magical-girl": "Магичне девојке",
  "discovery.browseBy.genreHeading": "Прегледај по жанру",
  "discovery.browseBy.themeHeading": "Прегледај по теми",
  "discovery.browseBy.titleCount": "{{count}} наслова",
  "discovery.browseBy.titleCount.one": "{{count}} наслов",
  "discovery.browseBy.titleCount.few": "{{count}} наслова",
  "discovery.railScroll.right": "{{heading}}: помери надесно",
  "discovery.railScroll.left": "{{heading}}: помери налево",
  "discovery.section.seeAll": "Прикажи све",
  "discovery.section.seeAllLabel": "Прикажи све: {{section}}",
  "discovery.section.backToDiscovery": "Назад на Откривање",
  "discovery.section.titleCount": "{{count}} наслова",
  "discovery.section.titleCount.one": "{{count}} наслов",
  "discovery.section.titleCount.few": "{{count}} наслова",
  "discovery.section.sortLabel": "Сортирај по",
  "discovery.section.sort.relevance": "Релевантност",
  "discovery.section.sort.popularity": "Популарност",
  "discovery.section.sort.rating": "Оцена",
  "discovery.section.sort.releaseDate": "Датум изласка",
  "discovery.section.sort.title": "Наслов",
  "discovery.section.hideOwned": "Сакриј оно што имам",
  "discovery.section.hideRequested": "Сакриј затражено",
  "discovery.section.empty": "Ниједан наслов не одговара овим филтерима.",
  "discovery.section.loadMore": "Учитај још",
  "discovery.section.preferenceSaveFailed":
    "Преференција мреже није могла да се сачува.",
  "discovery.rail.becauseYouLike.action": "Зато што волите акцију",
  "discovery.rail.becauseYouLike.adventure": "Зато што волите авантуре",
  "discovery.rail.becauseYouLike.comedy": "Зато што волите комедије",
  "discovery.rail.becauseYouLike.crime": "Зато што волите крими приче",
  "discovery.rail.becauseYouLike.documentary": "Зато што волите документарце",
  "discovery.rail.becauseYouLike.drama": "Зато што волите драме",
  "discovery.rail.becauseYouLike.family": "Зато што волите породичне омиљене",
  "discovery.rail.becauseYouLike.fantasy": "Зато што волите фантастику",
  "discovery.rail.becauseYouLike.history": "Зато што волите историју",
  "discovery.rail.becauseYouLike.horror": "Зато што волите хорор",
  "discovery.rail.becauseYouLike.mystery": "Зато што волите мистерије",
  "discovery.rail.becauseYouLike.romance": "Зато што волите романсе",
  "discovery.rail.becauseYouLike.science-fiction":
    "Зато што волите научну фантастику",
  "discovery.rail.becauseYouLike.thriller": "Зато што волите трилере",
  "discovery.rail.becauseYouLike.war": "Зато што волите ратне приче",
  "discovery.rail.becauseYouLike.western": "Зато што волите вестерне",
  "discovery.rail.becauseYouLike.sports": "Зато што волите спортске приче",
  "discovery.rail.becauseYouLike.supernatural": "Зато што волите натприродно",
  "discovery.rail.becauseYouLike.coming-of-age":
    "Зато што волите приче о одрастању",
  "discovery.rail.becauseYouLike.found-family":
    "Зато што волите приче о изабраној породици",
  "discovery.rail.becauseYouLike.revenge": "Зато што волите приче о освети",
  "discovery.rail.becauseYouLike.heist": "Зато што волите пљачке",
  "discovery.rail.becauseYouLike.time-travel":
    "Зато што волите путовање кроз време",
  "discovery.rail.becauseYouLike.dystopia": "Зато што волите дистопије",
  "discovery.rail.becauseYouLike.cyberpunk": "Зато што волите сајберпанк",
  "discovery.rail.becauseYouLike.superhero": "Зато што волите суперхероје",
  "discovery.rail.becauseYouLike.vampire": "Зато што волите вампире",
  "discovery.rail.becauseYouLike.zombie": "Зато што волите зомбије",
  "discovery.rail.becauseYouLike.survival":
    "Зато што волите приче о преживљавању",
  "discovery.rail.becauseYouLike.space": "Зато што волите свемирске авантуре",
  "discovery.rail.becauseYouLike.detective":
    "Зато што волите детективске приче",
  "discovery.rail.becauseYouLike.organized-crime":
    "Зато што волите организовани криминал",
  "discovery.rail.becauseYouLike.period-drama":
    "Зато што волите историјске драме",
  "discovery.rail.becauseYouLike.psychological":
    "Зато што волите психолошке приче",
  "discovery.rail.becauseYouLike.mythology": "Зато што волите митологију",
  "discovery.rail.becauseYouLike.isekai": "Зато што волите исекаи",
  "discovery.rail.becauseYouLike.mecha": "Зато што волите меха",
  "discovery.rail.becauseYouLike.martial-arts":
    "Зато што волите борилачке вештине",
  "discovery.rail.becauseYouLike.music": "Зато што волите музичке приче",
  "discovery.rail.becauseYouLike.workplace":
    "Зато што волите приче са радног места",
  "discovery.rail.becauseYouLike.medical": "Зато што волите медицинске драме",
  "discovery.rail.becauseYouLike.military": "Зато што волите војне приче",
  "discovery.rail.becauseYouLike.spy": "Зато што волите шпијунске приче",
  "discovery.rail.becauseYouLike.royal-politics":
    "Зато што волите краљевске интриге",
  "discovery.rail.becauseYouLike.first-love":
    "Зато што волите приче о првој љубави",
  "discovery.rail.becauseYouLike.forbidden-love":
    "Зато што волите забрањену љубав",
  "discovery.rail.becauseYouLike.lgbtq": "Зато што волите LGBTQ+ приче",
  "discovery.rail.becauseYouLike.samurai": "Зато што волите самураје",
  "discovery.rail.becauseYouLike.magical-girl":
    "Зато што волите магичне девојке",
  "settings.keepHistoryForever": "Чувај историју заувек",
  "settings.historyRetentionDaysHeader": "Чувај историју",
  "settings.historyRetentionDaysSuffix": "дана",
  "settings.securitySessionDurationSuffix": "дана",
  "settings.generalSaved": "Општа подешавања су сачувана.",
  "settings.verificationDepthHelp":
    "Колико темељно Scryer проверава копирану датотеку пре него што дира извор.",
  "settings.verificationDepthLabel": "Дубина провере",
  "settings.verificationDepthFull": "Потпуно поновно читање",
  "settings.verificationDepthFullHelp":
    "Поново чита целу копију и пореди је са контролним збиром израчунатим током копирања.",
  "settings.verificationDepthQuick": "Брза провера (подразумевано)",
  "settings.verificationDepthQuickHelp":
    "Пореди величину датотеке и узорке садржаја са почетка и краја. Брже, али са слабијом гаранцијом.",
  "settings.verificationDepthSaved": "Дубина провере је сачувана.",
  "settings.uiSaved": "Подешавања приказа су сачувана.",
  "settings.historyRetentionValidation":
    "Број дана задржавања историје мора бити најмање 1, осим ако се историја чува заувек.",
  "settings.imageCacheTitle": "Кеш слика",
  "settings.imageCacheMaxSizeLabel": "Величина кеша слика",
  "settings.imageCacheMbSuffix": "MiB",
  "settings.imageCacheEnvOverride":
    "SCRYER_IMAGE_CACHE_MAX_BYTES је активан. Важи његова вредност; сачувано ограничење важи када се надјачавање из окружења уклони.",
  "settings.imageCacheMaxSizeValidation":
    "Највећа величина кеша слика мора бити најмање 1 MiB.",
  "settings.clearImageCache": "Обриши кеш слика",
  "settings.clearingImageCache": "Брисање кеша слика…",
  "settings.imageCacheClearQueued":
    "Ресетовање кеша слика је стављено у ред чекања.",
  "settings.pluginHttpTrustTitle": "Поуздани HTTPS сертификати за додатке",
  "settings.pluginHttpTrustAdvancedLabel": "Напредна функција",
  "settings.pluginHttpTrustStoredCount": "Сачувано: {{count}}",
  "settings.pluginHttpTrustDescription":
    "Проширује поверење за одлазни HTTPS WASM додатака додатним приватним или самоуправљаним сертификационим телима.",
  "settings.pluginHttpTrustWarningTitle":
    "Користите ово само ако верујете сертификационом телу",
  "settings.pluginHttpTrustWarningBody":
    "Ови сертификати проширују HTTPS поверење за одлазне захтеве додатака. Отпремајте само датотеке сертификационих тела које контролишете или којима изричито верујете.",
  "settings.pluginHttpTrustUploadButton": "Отпреми поуздане сертификате",
  "settings.pluginHttpTrustClearButton": "Обриши све",
  "settings.pluginHttpTrustEmpty":
    "Нису отпремљени додатни поуздани сертификати.",
  "settings.pluginHttpTrustEntryLabel": "Поуздани сертификат",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "Отпремљена датотека не садржи PEM блок сертификата ни DER сертификат.",
  "settings.pluginHttpTrustUploadTrailingText":
    "Отпремљена PEM датотека садржи неочекивани текст који није сертификат.",
  "settings.pluginHttpTrustUploadInvalidCertificate":
    "Отпремљени сертификат није могао да се рашчлани.",
  "settings.pluginHttpTrustUploadReadError":
    "Отпремљена датотека сертификата није могла да се обради.",
  "settings.languageChangeTitle": "Промени језик",
  "settings.languageChangeWarning":
    "Прелазак на {{language}} поново ће преузети метаподатке за све наслове у вашој библиотеци (називе, описе, наслове за сортирање) на новом језику. Интерфејс ће се одмах променити, али промена целог садржаја на језику може да потраје до 24 ч.",
  "settings.languageChangeConfirm": "Промени језик",
  "settings.metadataRehydrationStarted":
    "Поновно учитавање метаподатака је покренуто. Наслови ће се ажурирати у позадини.",
  "settings.metadataLanguageMismatch":
    "Наслови и описи се преузимају на језику: {{current}}.",
  "settings.metadataLanguageApply": "Користи {{language}} за метаподатке",
  "theme.label": "Тема",
  "theme.light": "Светла",
  "theme.dark": "Тамна",
  "theme.system": "Системска",
  "search.globalPlaceholder":
    "Претражи филмове, серије, аниме, радње и подешавања…",
  "search.globalPlaceholderNoLibrary":
    "Претражи филмове, серије, аниме, радње и подешавања…",
  "search.overlayPlaceholder":
    "Претражи библиотеке, радње, подешавања и све остало…",
  "search.overlayPlaceholderNoLibrary":
    "Претражи филмове, серије, аниме, радње и подешавања…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "Глобална претрага",
  "search.subtitle":
    "Претражите филмове, серије, аниме, своју библиотеку, радње и подешавања.",
  "search.subtitleNoLibrary":
    "Претражите филмове, серије, аниме, радње и подешавања.",
  "search.subtitleWithQuery": "Резултати за „{{query}}“",
  "search.statusLoading": "Претрага за „{{query}}“…",
  "search.statusResultOne": "1 резултат за „{{query}}“",
  "search.statusResultOther": "{{count}} резултата за „{{query}}“",
  "search.statusResultOther.one": "{{count}} резултат за „{{query}}“",
  "search.statusResultOther.few": "{{count}} резултата за „{{query}}“",
  "search.statusNoResults": "Нема подударања за „{{query}}“",
  "search.tabAll": "Све",
  "search.tabLibrary": "У библиотеци",
  "search.inLibrary": "У библиотеци",
  "search.actionsAndSettings": "Радње и подешавања",
  "search.alreadyInCollection": "већ у вашој колекцији",
  "search.resultCountOne": "1 резултат",
  "search.resultCountOther": "{{count}} резултата",
  "search.resultCountOther.one": "{{count}} резултат",
  "search.resultCountOther.few": "{{count}} резултата",
  "search.monitored": "Праћено",
  "search.unmonitored": "Непраћено",
  "search.view": "Прикажи",
  "search.viewAll": "Прикажи све",
  "search.add": "Додај",
  "search.addToAnotherLibrary": "Додај у другу библиотеку",
  "search.requestForAnotherLibrary": "Затражи за другу библиотеку",
  "search.chooseLibraryToView":
    "Изаберите библиотеку у којој ћете приказати {{name}}",
  "search.footerTip":
    "Не можете да пронађете? Пробајте други појам или проверите индексере.",
  "search.searchTips": "Савети за претрагу",
  "search.tipTitles":
    "Претражујте по наслову филма, серије или анимеа, називу у каталогу, радњи или подешавању.",
  "search.tipTitlesNoLibrary":
    "Претражујте по наслову филма, серије или анимеа, радњи или подешавању.",
  "search.tipTabs":
    "Користите картице да сузите резултате на своју библиотеку или једну врсту каталога.",
  "search.tipTabsNoLibrary":
    "Користите картице да сузите резултате на једну врсту каталога.",
  "search.tipIndexers":
    "Пробајте шири појам пре него што у индексерима потражите наслове којих нема у резултатима метаподатака.",
  "search.noMatchesFor": "Нема подударања за „{{query}}“",
  "search.emptyHint":
    "Пробајте други наслов филма, серије или анимеа, назив у каталогу, радњу или подешавање.",
  "search.emptyHintNoLibrary":
    "Пробајте други наслов филма, серије или анимеа, радњу или подешавање.",
  "search.minimumQueryTitle": "Наставите да куцате",
  "search.minimumQueryHint":
    "Унесите најмање 2 знака да претражите библиотеку и метаподатке.",
  "search.minimumQueryHintNoLibrary":
    "Унесите најмање 2 знака да претражите метаподатке.",
  "search.noCatalogMatches": "Још нема подударања у управљаном каталогу.",
  "search.noMetadataMatches":
    "Још нема подударања у метаподацима у овом одељку.",
  "search.alreadyCataloged": "Већ у каталогу",
  "search.cataloged": "У каталогу",
  "search.unavailable": "Недоступно",
  "search.configureAdd": "Подеси опције додавања",
  "search.addConfigLibrary": "Библиотека",
  "search.addConfigQualityProfile": "Профил квалитета",
  "search.addConfigRequiredAudio": "Обавезни језик звука",
  "search.addConfigPreferredAudio": "Жељени језик звука",
  "search.addConfigAudioChoose": "Изаберите језике",
  "search.addConfigAudioRequireNone": "Без обавезног",
  "search.addConfigInheritLibrary": "Наследи од библиотеке",
  "search.addConfigRootFolder": "Коренска фасцикла",
  "search.addConfigSeasonFolder": "Фасцикла сезоне",
  "search.addConfigMinAvailabilityNoReleaseDate":
    "Датум изласка још није познат. Аутоматске претраге чекају док не буде познат.",
  "search.addConfigMonitorType": "Начин праћења",
  "search.addConfigNoQualityProfiles": "Нема подешених профила квалитета.",
  "search.seasonFolder.enabled": "Укључено",
  "search.seasonFolder.disabled": "Искључено",
  "search.monitorType.monitored": "Праћено",
  "search.monitorType.unmonitored": "Непраћено",
  "search.monitorType.futureEpisodes": "Будуће епизоде",
  "search.monitorType.missingAndFutureEpisodes": "Недостајуће + будуће епизоде",
  "search.monitorType.allEpisodes": "Све епизоде",
  "search.monitorType.firstSeason": "Прва сезона",
  "search.monitorType.pilot": "Пилот епизода",
  "search.monitorType.allSeasonPilots": "Прва епизода сваке сезоне",
  "search.monitorType.none": "Ништа",
  "search.monitorType.advanced": "Напредно",
  "monitorSelection.seasons": "Сезоне",
  "monitorSelection.seriesMovies": "Филмови серије",
  "monitorSelection.specials": "Специјали",
  "monitorSelection.season": "Сезона {{number}}",
  "monitorSelection.seasonNamed": "Сезона {{number}}: {{name}}",
  "monitorSelection.selectAll": "Изабери све",
  "monitorSelection.clear": "Обриши",
  "monitorSelection.retry": "Покушај поново",
  "monitorSelection.loading": "Учитавање сезона…",
  "monitorSelection.loadFailed":
    "Сезоне овог наслова нису могле да се учитају.",
  "monitorSelection.noSeasons": "За овај наслов није враћена ниједна сезона.",
  "monitorSelection.unavailable":
    "Напредно праћење захтева TVDB подударање, које овај резултат нема.",
  "monitorSelection.emptyHint": "Изаберите бар једну сезону или филм серије.",
  "monitorSelection.summaryPrefix": "Затражено: {{selection}}",
  "monitorSelection.summaryMovies": "Филмови: {{movies}}",
  "search.adding": "Додавање…",
  "search.request": "Затражи",
  "search.requesting": "Слање захтева…",
  "search.facetMovie": "Филм",
  "search.facetSeries": "Серија",
  "search.facetAnime": "Аниме",
  "search.metadataSearch": "Претрага метаподатака",
  "toast.catalogAdded": "Додато у каталог",
  "toast.catalogAddedAutoSearch":
    "Аутоматска претрага је стављена у ред чекања.",
  "toast.releaseGrabbed": "Издање је узето",
  "toast.titleImported": "Наслов је увезен",
  "toast.viewInCatalog": "Прикажи у каталогу",
  "toast.viewInActivity": "Прикажи у активности",
  "label.back": "Назад",
  "label.close": "Затвори",
  "label.dismiss": "Одбаци",
  "label.copy": "Копирај",
  "label.copied": "Копирано",
  "pwa.offline": "Ван мреже сте. Неке функције можда нису доступне.",
  "pwa.installApp": "Инсталирај Scryer",
  "pwa.iosInstallHint":
    "Додирните дугме за дељење и изаберите „Додај на почетни екран“ да бисте инсталирали.",
  "smgUpgrade.deprecatedTitle": "Препоручује се ажурирање Scryer-а",
  "smgUpgrade.deprecatedBody":
    "Подршка за ову верзију Scryer-а се ускоро завршава. Ажурирајте ускоро да бисте наставили да користите Scryer.",
  "smgUpgrade.blockedTitle": "Потребно је ажурирање Scryer-а",
  "smgUpgrade.blockedBody":
    "Ова верзија Scryer-а више није подржана. Ажурирајте сада да бисте наставили да користите Scryer.",
  "smgUpgrade.minimumVersion": "Најстарија подржана верзија: {{version}}",
  "smgUpgrade.deadline": "Крај подршке: {{date}}",
  "smgUpdate.title": "Доступно је ажурирање Scryer-а",
  "smgUpdate.body": "Користите {{current}}. Најновија је {{latest}}.",
  "smgUpdate.releaseNotes": "Белешке о издању",
  "title.addAndQueue": "Додај наслов и стави у ред",
  "title.addToCatalog": "Додај у каталог",
  "title.name": "Назив наслова",
  "title.namePlaceholder": "Претражи TVDB по наслову",
  "title.facet": "Врста медија",
  "title.manageMovies": "Управљај филмовима",
  "title.manageSeries": "Управљај серијама",
  "title.manageAnime": "Управљај анимеом",
  "title.monitored": "Праћено",
  "title.unmonitored": "Непраћено",
  "title.ended": "Завршена",
  "title.continuing": "У току",
  "title.upcoming": "Предстоји",
  "title.backToFacet": "Назад на {{facet}}",
  "title.notFound": "Наслов није пронађен.",
  "title.noPoster": "Нема постера",
  "title.addedAt": "Додато {{date}}",
  "title.monitorAction": "Прати",
  "title.unmonitorAction": "Престани праћење",
  "title.renameAction": "Преименуј",
  "title.moveAction": "Премести",
  "title.filterPlaceholder": "Филтрирај управљане наслове",
  "title.loading": "Нема учитаних података",
  "title.noManaged": "Нису пронађени наслови за овај одељак.",
  "title.statusTemplate": "Учитано наслова: {{count}}.",
  "title.contextPanelTitle": "Детаљи наслова",
  "title.contextTitleList": "Листа наслова",
  "title.contextListDisclosure": "Листа",
  "title.showTitleList": "Прикажи листу",
  "title.sortBy": "Сортирај по",
  "title.sortAscending": "Растуће",
  "title.sortDescending": "Опадајуће",
  "title.sameFilmAsSeriesMovie": "Прати се и као филм серије {{titles}}.",
  "title.sameFilmAsMovieTitle": "Прати се и као филм: {{titles}}.",
  "title.sameFilmBeforeAdd": "Већ се прати као филм серије {{titles}}.",
  "title.sameFilmMarker": "Прати се и као филм",
  "title.hideTitleList": "Сакриј листу",
  "title.contextForYouTitle": "Откривање",
  "title.contextForYouTop": "Најбоље",
  "title.contextPopular": "Популарно",
  "title.contextForYouTopMoviesThisWeek": "Најбољи филмови ове недеље",
  "title.contextForYouTopSeriesThisWeek": "Најбоље серије ове недеље",
  "title.contextForYouTopAnimeThisWeek": "Најбољи аниме ове недеље",
  "title.contextForYouGenre": "Зато што волите: {{genre}}",
  "title.contextForYouTag": "Зато што волите: {{tag}}",
  "title.contextForYouAcclaimed": "Хваљено – није у вашој библиотеци",
  "title.contextForYouCompleteCollection": "Допуните колекцију",
  "title.contextForYouReasonTop": "Снажно подударање са библиотеком",
  "title.contextForYouReasonWeekly": "Недељни сигнал библиотеке",
  "title.contextForYouReasonGenre": "Одговара вашој полици: {{genre}}",
  "title.contextForYouReasonTag": "Одговара вашој полици: {{tag}}",
  "title.contextForYouReasonAcclaimed":
    "Високо оцењено и није у вашој библиотеци",
  "title.contextForYouReasonCollection": "Део колекције коју имате",
  "title.contextForYouEmptyTitle": "Још нема препорука",
  "title.contextForYouEmptyBody":
    "Додајте или скенирајте наслове да бисте изградили овај приказ библиотеке.",
  "title.topBilledCast": "Главне улоге",
  "title.dubCast": "Глумци синхронизације",
  "title.dubCastLanguage": "Језик",
  "title.contextMoreLikeThis": "Још оваквих",
  "title.contextBlockedReleases": "Блокирана издања",
  "title.clearBlockedRelease": "Уклони {{releaseName}} са листе блокираних",
  "title.clearBlockedReleaseHint":
    "Уклоните ово издање са листе блокираних да би могло поново да се узме",
  "title.markedBadFile": "Означено као лоше",
  "title.badFileEntry": "Лоша датотека ({{size}})",
  "title.unmarkBadFile": "Уклони ознаку лоше датотеке {{releaseName}}",
  "title.unmarkBadFileAction": "Уклони ознаку лоше",
  "title.unmarkBadFileHint":
    "Уклоните ознаку са ове датотеке да би исти садржај могао поново да се увезе.",
  "title.contextAdded": "Додато",
  "title.columns": "Колоне",
  "title.toggleColumns": "Прикажи/сакриј колоне",
  "title.table.groupCore": "Основно",
  "title.table.groupRatings": "Оцене",
  "title.table.groupMedia": "Медији",
  "title.table.groupOperational": "Оперативно",
  "title.table.facet": "Врста медија",
  "title.table.library": "Библиотека",
  "title.table.monitored": "Праћено",
  "title.table.qualityTier": "Квалитет",
  "title.table.profile": "Профил",
  "title.table.episodes": "Епизоде",
  "title.table.year": "Година",
  "title.table.runtime": "Трајање",
  "title.table.avgRuntime": "Просечно трајање",
  "title.table.episodeProgressTooltip": "Епизоде: {{owned}} / {{total}}",
  "title.table.episodeProgressExpectedTooltip":
    "Епизоде: {{onDisk}} / {{expected}} (укупно: {{total}})",
  "title.table.status": "Статус",
  "title.table.root": "Корен",
  "title.table.popularity": "Популарност",
  "title.table.resolution": "Резолуција",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "Аудио кодек",
  "title.table.size": "Величина",
  "title.viewModeToggle": "Начин приказа",
  "title.viewModeCompact": "Сажето",
  "title.viewModePosterTable": "Листа",
  "title.viewModePoster": "Приказ постера",
  "title.viewModeGraph": "Приказ графа",
  "libraryGraph.regionLabel": "Граф библиотеке",
  "libraryGraph.resetView": "Уклопи граф",
  "libraryGraph.clustersLabel": "Скупине",
  "libraryGraph.clusterAroundTitle": "Око наслова {{title}}",
  "libraryGraph.unplaced": "Све остало",
  "libraryGraph.collapsedCluster": "{{name}} (наслова: {{count}})",
  "libraryGraph.linkedBy": "Повезано преко",
  "libraryGraph.empty":
    "Ниједан наслов у овом приказу још није у графу библиотеке.",
  "libraryGraph.edgeKind.semantic": "Слично",
  "libraryGraph.edgeKind.sequel": "Наставак",
  "libraryGraph.edgeKind.prequel": "Претходни део",
  "libraryGraph.edgeKind.coWatch": "Често се гледа заједно",
  "libraryGraph.edgeKind.relation": "Повезано",
  "libraryGraph.edgeKind.affinity": "Заједничко интересовање: {{label}}",
  "libraryGraph.edgeKind.sharedTaste": "Заједничко интересовање",
  "libraryGraph.edgeKind.other": "Повезано",
  "libraryGraph.edgeKind.recommendation": "Препоручено",
  "libraryGraph.notBuilt": "Граф библиотеке још није изграђен.",
  "discovery.refusal.neighborTargetKeyUnsupported":
    "Овај наслов не може даље да се истражује.",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "Овај наслов не одговара врсти медија ове библиотеке, па не може да се истражује овде.",
  "libraryGraph.moreLikeThisEmpty": "Још нема ништа слично овом.",
  "libraryGraph.backToOverview": "Назад на преглед",
  "libraryGraph.findingMoreLikeThis": "Тражење сличних…",
  "libraryGraph.reason.recommendedBy": "Препоручено на {{sources}}",
  "libraryGraph.reason.similarOn": "Слично на {{sources}}",
  "libraryGraph.reason.shares": "Заједничко: {{terms}}",
  "libraryGraph.recommendationGroupsLabel": "Групе препорука",
  "libraryGraph.notInLibrary": "Није у вашој библиотеци",
  "libraryGraph.inLibrary": "У вашој библиотеци",
  "libraryGraph.focusedOutsideLibrary": "{{title}}, није у вашој библиотеци",
  "libraryGraph.trailLabel": "Истражено",
  "libraryGraph.canvasLabel":
    "Граф библиотеке. Стрелицама се крећите између наслова у скупини, а тастером Enter отворите наслов.",
  "title.bulkSelectionCount": "Изабрано: {{count}}",
  "title.bulkSelectionPanelTitle": "Групни избор",
  "title.bulkEditTitle": "Уреди изабране наслове",
  "title.bulkEditDescription":
    "Примените измене на изабране наслове ({{count}}).",
  "title.bulkDeleteTitle": "Обриши изабране наслове",
  "title.bulkDeleteDescription":
    "Уклоните изабране наслове ({{count}}) из каталога.",
  "title.bulkRenameTitle": "Преименуј изабране наслове",
  "title.bulkRenameDescription":
    "Прегледајте и примените преименовања за изабране наслове ({{count}}).",
  "title.selectTitle": "Изабери {{name}}",
  "title.selectAllTitles": "Изабери све видљиве наслове",
  "title.seasonMonitored": "Сезона се прати",
  "title.episodeMonitored": "Епизода се прати",
  "title.seriesMovieMonitored": "Филм серије се прати",
  "title.deleteFilesOnDisk": "Трајно обриши датотеке са диска",
  "title.seasonsAndEpisodes": "Сезоне и епизоде",
  "title.noTrackedSeasons": "Још се не прати ниједна сезона ове серије.",
  "title.fetchingData": "Учитавање података",
  "title.files": "Датотеке",
  "title.noFilesTracked": "Нема праћених датотека.",
  "title.noFilesTrackedHint":
    "Покрените скенирање библиотеке да бисте открили датотеке на диску.",
  "title.configureRootFoldersHint":
    "Подесите коренске фасцикле са подацима у подешавањима врсте медија пре скенирања ове библиотеке.",
  "title.invalidRootFoldersTitle":
    "Једна или више коренских фасцикли није важећа.",
  "title.invalidRootFoldersHint":
    "Исправите подешене коренске фасцикле са подацима у подешавањима врсте медија пре скенирања библиотеке.",
  "title.configureRootFoldersButton": "Подеси коренске фасцикле",
  "title.descriptionUnavailable": "Опис није доступан.",
  "title.canon": "Канон",
  "title.mixed": "Мешано",
  "title.specials": "Специјали",
  "title.seasonNumber": "Сезона {{number}}",
  "title.episodeRange": "Епизоде {{start}} - {{end}}",
  "title.episodeCountOne": "{{count}} епизода",
  "title.episodeCountOther": "{{count}} епизода",
  "title.episodeCountOther.one": "{{count}} епизода",
  "title.episodeCountOther.few": "{{count}} епизоде",
  "title.contextReleaseSearchSummary":
    "Издања: {{releaseCount}} · претражено индексера: {{indexerCount}}",
  "title.contextReleaseSearchProgress":
    "Издања: {{releaseCount}} · индексери: {{done}}/{{total}}",
  "title.contextReleaseSearchSummaryDetailed":
    "Издања: {{releaseCount}} · претражено индексера: {{searched}}/{{total}}",
  "title.contextReleaseSearchIndexerFailures":
    "Индексери са грешком ({{count}}): {{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "Прескочени индексери ({{count}}): {{names}}",
  "title.contextReleaseSearchIndexerPartlySearched":
    "Делимично претражени индексери, преко буџета упита ({{count}}): {{names}}",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}: може поново да се пита за {{seconds}} s",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "Сакривена Usenet издања ({{count}}), нема укљученог Usenet клијента за преузимање: {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "Сакривена торент издања ({{count}}), нема укљученог торент клијента за преузимање: {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "Сакривена издања за директно преузимање ({{count}}), нема укљученог HTTP клијента за преузимање: {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "Сакривена Usenet издања ({{count}}), додатак укљученог клијента за преузимање није учитан: {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "Сакривена торент издања ({{count}}), додатак укљученог клијента за преузимање није учитан: {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "Сакривена издања за директно преузимање ({{count}}), додатак укљученог клијента за преузимање није учитан: {{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "Сакривена издања ({{count}}), ниједан укључени клијент за преузимање их не прихвата: {{names}}",
  "title.noReleasesFound": "Нису пронађена издања за {{name}}.",
  "title.searchNeedsDownloadClientTitle":
    "Претрага захтева клијент за преузимање",
  "title.searchNeedsDownloadClientDescription":
    "Подесите бар један клијент за преузимање пре коришћења претраге или интерактивне претраге са ове странице наслова.",
  "title.searchNeedsDownloadClientAction": "Отвори клијенте за преузимање",
  "title.qualityProfile": "Профил квалитета",
  "title.rootFolder": "Коренска фасцикла",
  "title.catalogFilters.allRootFolders": "Све коренске фасцикле",
  "title.catalogFilters.selectedCount": "Изабрано: {{count}}",
  "title.catalogFilters.minimumYear": "Најранија година изласка",
  "title.catalogFilters.maximumYear": "Најкаснија година изласка",
  "title.catalogFilters.loadError": "Опције филтера нису могле да се освеже.",
  "title.catalogFilters.retry": "Поново учитај опције филтера",
  "title.defaultRootFolder": "Подразумевана ({{path}})",
  "title.inheritDefault": "Наследи подразумевано",
  "title.inheritQualityProfile": "Наследи ({{name}})",
  "title.monitoredSection": "Праћено: {{facet}}",
  "title.searchReleasesAction": "Претражи издања",
  "title.queueLatest": "Стави најновије у ред",
  "title.preferredAudioLanguages": "Жељени језици звука",
  "title.requiredAudioLanguages": "Обавезни језици звука",
  "title.originalAudioLanguagePerTitle": "Изворни језик (по наслову)",
  "title.requiredAudioLanguagesFacetInfo":
    "Ови језици се примењују при избору издања и провери увоза за ову врсту медија.",
  "title.fixMatchHeading": "Исправи подударање метаподатака",
  "title.fixMatchAction": "Исправи подударање",
  "title.fixMatchDescriptionMovie":
    "Поправите TVDB подударање за овај филм. Локални наслов и називи фасцикли остају исти.",
  "title.fixMatchDescriptionSeries":
    "Поправите TVDB подударање за овај наслов. Локални наслов и називи фасцикли остају исти.",
  "title.fixMatchDialogTitle": "Исправи подударање",
  "title.fixMatchDialogDescription":
    "Поправите TVDB подударање за {{name}}. Локални наслов и назив фасцикле остају исти. Серије и аниме ће интерно поново изградити сезоне и епизоде.",
  "title.fixMatchUnnamed": "овај наслов",
  "title.fixMatchSearchPlaceholder": "Претражи TVDB наслове",
  "title.fixMatchCurrentTvdbId": "Тренутни TVDB ID",
  "title.fixMatchCurrentTvdbNone": "нема",
  "title.fixMatchSearching": "Претрага метаподатака…",
  "title.fixMatchNoResults": "Нису пронађена подударања у метаподацима.",
  "title.fixMatchSelected": "Изабрано",
  "title.fixMatchChoose": "Изабери",
  "title.fixMatchApplying": "Исправљање подударања…",
  "title.fixMatchApply": "Примени подударање",
  "title.fixMatchSearchFailed": "Претрага метаподатака није успела.",
  "title.fixMatchApplyFailed": "Исправљање подударања наслова није успело.",
  "title.changeFolderHeading": "Промени фасциклу",
  "title.changeFolderDescription":
    "Исправите која постојећа фасцикла припада овом наслову. Ниједна датотека се не премешта.",
  "title.changeFolderAction": "Промени фасциклу",
  "title.changeFolderDialogTitle": "Промени фасциклу",
  "title.changeFolderDialogDescription":
    "Изаберите фасциклу која припада наслову {{name}}. Scryer поново додељује власништво и поново скенира фасциклу; ниједна датотека се не премешта.",
  "title.changeFolderLibrary": "Библиотека",
  "title.changeFolderCurrentFolder": "Тренутна фасцикла",
  "title.changeFolderCurrentFolderUnknown":
    "Приказује се када изаберете фасциклу",
  "title.changeFolderCurrentRoot": "Тренутни корен",
  "title.changeFolderCurrentRootUnknown": "Непознато",
  "title.changeFolderRootLabel": "Корен",
  "title.changeFolderRootScopeHelp":
    "Могу да се изаберу само фасцикле унутар коренских фасцикли библиотеке овог наслова.",
  "title.changeFolderNoRoots":
    "Библиотека овог наслова нема коренске фасцикле за прегледање.",
  "title.changeFolderBrowseLoading": "Учитавање фасцикли…",
  "title.changeFolderBrowseEmpty": "Овде нема потфасцикли.",
  "title.changeFolderBrowseFailed": "Излиставање фасцикли није успело.",
  "title.changeFolderUp": "Ниво изнад",
  "title.changeFolderOpen": "Отвори",
  "title.changeFolderSelectPrompt":
    "Изаберите фасциклу да бисте прегледали промену.",
  "title.changeFolderPreviewLoading": "Провера изабране фасцикле…",
  "title.changeFolderPreviewFailed": "Преглед промене фасцикле није успео.",
  "title.changeFolderSelectedFolder": "Изабрана фасцикла",
  "title.changeFolderOwnershipUnowned":
    "Ова фасцикла не припада ниједном наслову.",
  "title.changeFolderOwnershipThisTitle":
    "Ова фасцикла већ припада овом наслову.",
  "title.changeFolderOwnershipAnother":
    "Ова фасцикла припада наслову {{name}}.",
  "title.changeFolderNoOpHelp":
    "Ништа неће бити послато. Изаберите другу фасциклу или затворите овај дијалог.",
  "title.changeFolderTrackedMediaCurrent":
    "Праћени медији у тренутној фасцикли: {{count}}",
  "title.changeFolderTrackedMediaSelected":
    "Праћени медији у изабраној фасцикли: {{count}}",
  "title.changeFolderNoFilesMoved":
    "Ниједна датотека се неће преместити. Мењају се само подударање фасцикле и везе медија изведене из њега.",
  "title.changeFolderConflictHeading":
    "Ова фасцикла већ припада другом наслову",
  "title.changeFolderChooseResolution":
    "Изаберите „Замени фасцикле“ или „Преузми фасциклу“ да бисте наставили.",
  "title.changeFolderSwapAction": "Замени фасцикле",
  "title.changeFolderSwapExplanation":
    "{{owner}} добија тренутну фасциклу овог наслова, а овај наслов добија {{folder}}. Оба наслова се поново скенирају.",
  "title.changeFolderTakeOverAction": "Преузми фасциклу",
  "title.changeFolderTakeOverExplanation":
    "Овај наслов добија {{folder}}. Наслов {{owner}} остаје без фасцикле, постаје неупарен и мора да се поправи у Увозима на чекању.",
  "title.changeFolderConfirm": "Промени фасциклу",
  "title.changeFolderApplying": "Промена фасцикле…",
  "title.changeFolderApplyFailed": "Промена подударања фасцикле није успела.",
  "title.changeFolderOutcomeAssigned":
    "{{folder}} сада припада наслову {{name}}.",
  "title.changeFolderOutcomeSwapped":
    "{{name}} и {{other}} су заменили фасцикле.",
  "title.changeFolderOutcomeAlreadyOwned":
    "Та фасцикла је већ припадала наслову {{name}}; ништа се није променило.",
  "title.changeFolderDetachedMedia": "Раскинуте везе медија: {{count}}.",
  "title.changeFolderScanSummary":
    "Скенирање: скенирано {{scanned}} • упарено {{matched}} • увезено {{imported}} • неупарено {{unmatched}}",
  "title.changeFolderDisplacedNote":
    "Наслов {{name}} је изгубио {{folder}} и сада је неупарен. Поправите га у Увозима на чекању, где се појављује са разлогом „Корисник је променио власништво фасцикле“.",
  "pendingImports.title": "Увози на чекању",
  "pendingImports.description":
    "Решите неупарене ставке на диску за {{facet}} избором тачног подударања метаподатака.",
  "pendingImports.unresolvedCountOne": "1 нерешена",
  "pendingImports.unresolvedCountOther": "Нерешено: {{count}}",
  "pendingImports.loading": "Учитавање увоза на чекању…",
  "pendingImports.loadFailed": "Учитавање увоза на чекању није успело.",
  "pendingImports.empty": "Нема увоза на чекању за ову врсту медија.",
  "pendingImports.path": "Путања",
  "pendingImports.searchPlaceholder": "Претражи наслове у метаподацима",
  "pendingImports.searchYearLabel": "Година",
  "pendingImports.searchYearPlaceholder": "Година",
  "pendingImports.searchYearClear": "Обриши годину",
  "pendingImports.searchYearHint":
    "Година потиче из скенирања. Обришите је да проширите претрагу када је година у имену датотеке погрешна.",
  "pendingImports.searching": "Претрага метаподатака…",
  "pendingImports.searchFailed": "Претрага метаподатака није успела.",
  "pendingImports.searchRequestFailed":
    "Претрага метаподатака није успела: {{error}}",
  "pendingImports.noSearchResults": "Нису пронађена подударања у метаподацима.",
  "pendingImports.searchAction": "Претражи и упари",
  "pendingImports.match": "Упари",
  "pendingImports.alreadyInLibrary": "Већ у овој библиотеци",
  "pendingImports.attachToExistingTitle": "Припоји постојећем наслову",
  "pendingImports.attachSuccess":
    "Увоз на чекању је припојен наслову {{name}}.",
  "pendingImports.ignoredSection": "Занемарени увози",
  "pendingImports.ignore": "Занемари",
  "pendingImports.ignoreConfirmTitle": "Занемарити увоз?",
  "pendingImports.selectItem": "Изабери {{name}}",
  "pendingImports.selectAll": "Изабери све увозе",
  "pendingImports.bulkIgnoreConfirmTitle": "Занемарити изабране увозе?",
  "pendingImports.bulkIgnoreConfirmDescription":
    "Преместити изабране увозе ({{count}}) у Занемарене увозе?",
  "pendingImports.bulkIgnoreResult":
    "Занемарено увоза: {{ignored}}; неуспело: {{failed}}.",
  "pendingImports.ignoreSuccess": "Увоз за {{name}} је занемарен.",
  "pendingImports.ignoreFailed": "Занемаривање увоза на чекању није успело.",
  "pendingImports.resolveSuccess": "Увоз на чекању за {{name}} је решен.",
  "pendingImports.resolveFailed": "Решавање увоза на чекању није успело.",
  "pendingImports.prev": "Претходна",
  "pendingImports.next": "Следећа",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "Библиотека:",
  "pendingImports.knownTitle": "Познат наслов:",
  "pendingImports.reason.invalid_title_folder_ownership":
    "Фасцикла наслова захтева опоравак",
  "pendingImports.invalidOwnershipHelp":
    "Овај наслов погрешно присваја коренску фасциклу библиотеке или њену надређену фасциклу. Проверите опоравак фасцикле наслова у Активности. Изворне датотеке су сачуване; не премештајте датотеке у забележени корен.",
  "pendingImports.reason.title_already_owns_another_folder":
    "Наслову већ припада друга фасцикла",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "Претрага метаподатака није могла да разреши спољни ID ове фасцикле; следеће скенирање ће покушати поново",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "Корисник је променио власништво фасцикле",
  "pendingImports.folderOwnershipChangedHelp":
    "Ова фасцикла је дата другом наслову, па овај наслов више нема фасциклу. Отворите наслов и помоћу „Промени фасциклу“ усмерите га на праву фасциклу или помоћу „Занемари“ сакријте ову ставку.",
  "pendingImports.ownershipConflictHelp":
    "Овај наслов је додељен фасцикли {{folder}}. Преместите тамо датотеке из ове фасцикле или обришите дупликат фасцикле, па поново скенирајте.",
  "pendingImports.bindEpisodes": "Повежи епизоде",
  "pendingImports.bindPreviewLoadFailed":
    "Учитавање прегледа повезивања није успело",
  "pendingImports.bindFailed": "Повезивање увоза на чекању није успело.",
  "pendingImports.selectAtLeastOneEpisode": "Изаберите бар једну епизоду.",
  "pendingImports.loadingEpisodeBindings": "Учитавање веза епизода...",
  "pendingImports.parsedHints": "Препознати наговештаји:",
  "pendingImports.parsedHintSeason": " сезона {{season}}",
  "pendingImports.parsedHintEpisodes": " • епизоде {{episodes}}",
  "pendingImports.parsedHintAbsolute": " • апсолутно {{absolute}}",
  "pendingImports.useSuggested": "Користи предложено",
  "pendingImports.specials": "Специјали",
  "pendingImports.seasonNumber": "Сезона {{number}}",
  "pendingImports.selectSeason": "Изабери сезону",
  "pendingImports.bindSelectedEpisodes": "Повежи изабране епизоде",
  "pendingImports.episodeNumberLabel": "Епизода {{number}}",
  "tvdb.searchResults": "Резултати претраге метаподатака",
  "tvdb.searchPrompt": "Претражите метаподатке уносом наслова изнад.",
  "tvdb.searchByTvdb": "Претражи метаподатке",
  "nzb.searchResultsFor": "NZB резултати за {{name}}",
  "nzb.audioLanguagePreferred": "Жељени језик",
  "nzb.audioLanguagePreferredRank": "Жељени језик бр. {{rank}}",
  "nzb.audioLanguageNotPreferred": "Нема жељеног језика",
  "nzb.audioLanguageOptionalHits": "+{{count}} опционо",
  "nzb.audioLanguageHint":
    "Како се ово издање рангира према жељеним језицима звука",
  "nzb.noResultsYet": "Још нема подударних издања.",
  "nzb.currentFile": "Тренутна датотека",
  "nzb.searchFailed": "Претрага издања није успела.",
  "nzb.queue": "Стави у ред",
  "nzb.movieAvailabilityWarning": "Аутоматска претрага чека: {{reason}}",
  "nzb.queueAdditionalFile": "Стави у ред као додатну датотеку",
  "nzb.noConsideredResults": "Ниједно издање није прошло профил квалитета.",
  "nzb.showScoringLog": "Прикажи дневник бодовања",
  "nzb.hideScoringLog": "Сакриј дневник бодовања",
  "nzb.score": "Бодови",
  "nzb.recommended": "Препоручено",
  "nzb.size": "Величина",
  "nzb.scoringLog": "Дневник бодовања",
  "nzb.total": "Укупно",
  "media.posterAlt": "Постер: {{name}}",
  "activity.filterBarLabel": "Филтер активности преузимања",
  "activity.import": "Увоз",
  "activity.activity": "Активност",
  "activity.history": "Историја",
  "activity.running.title": "Извршава се у Scryer-у",
  "activity.running.waiting": "Транскодирања на чекању: {{count}}",
  "activity.running.showAllFailures": "Прикажи све неуспехе ({{count}})",
  "activity.running.dismissAll": "Одбаци све",
  "activity.running.openRun": "Прикажи у Пословима",
  "activity.jobs.runsInScryer": "Извршава се у Scryer-у",
  "activity.jobs.runsOnWorker": "Извршава се на {{worker}}",
  "activity.jobs.finishesAt": "Очекивани завршетак {{value}}",
  "activity.jobs.pause": "Паузирај",
  "activity.jobs.resume": "Настави",
  "activity.jobs.cancel": "Откажи",
  "activity.jobs.controlFailed": "Посао није могао да се промени.",
  "activity.jobs.services.title": "Позадински сервиси",
  "activity.jobs.services.wantedWalk": "Обилазак тражених",
  "activity.jobs.services.titleHydration": "Метаподаци наслова",
  "activity.jobs.services.posterOverlays": "Преклопи постера",
  "activity.jobs.services.mediaServerPlayback":
    "Упаривање са медијским сервером",
  "activity.jobs.services.downloadQueue": "Ред преузимања",
  "activity.jobs.services.weaverBridge": "Weaver мост",
  "activity.jobs.services.jobScheduler": "Планер послова",
  "activity.jobs.services.libraryRefresh": "Освежавање библиотеке",
  "activity.jobs.services.artworkSchedule": "Кодирање слика",
  "activity.jobs.services.fullHashBackfill": "Допуна пуних хешева",
  "activity.jobs.services.subtitleSchedule": "Претрага титлова",
  "activity.jobs.services.autoBackupSchedule": "Аутоматска резервна копија",
  "activity.jobs.services.customJobSchedule": "Заказане скрипте",
  "activity.jobs.services.manualImports": "Ручни увози",
  "activity.jobs.services.downloadDeletes": "Уклањање преузимања",
  "activity.jobs.services.notifications": "Обавештења",
  "activity.jobs.services.navigationBadges": "Значке навигације",
  "activity.jobs.services.storageCapacity": "Простор за складиштење",
  "activity.jobs.services.lifecyclePlaybackWatch":
    "Праћење репродукције за животни циклус",
  "activity.jobs.services.runtimeHealth": "Стање рада",
  "activity.jobs.services.imageCache": "Кеш слика",
  "activity.jobs.services.state.idle": "Мирује",
  "activity.jobs.services.state.working": "Ради",
  "activity.jobs.services.state.waiting": "Чека",
  "activity.jobs.services.state.failing": "Не успева",
  "activity.jobs.services.lastActivity": "Последња активност {{value}}",
  "activity.jobs.services.nextWake": "Следеће буђење {{value}}",
  "activity.jobs.services.noActivity": "Нема активности од покретања Scryer-а",
  "activity.jobs.progress.items": "Ставке: {{done}} од {{total}}",
  "activity.jobs.progress.files": "Датотеке: {{done}} / {{total}}",
  "activity.jobs.progress.titles": "Наслови: {{done}} / {{total}}",
  "activity.jobs.progress.bytes": "{{done}} од {{total}}",
  "activity.jobs.progress.frames": "Кадрови: {{done}} / {{total}}",
  "activity.jobs.progress.seconds": "Кодирано {{done}} од {{total}}",
  "activity.jobs.progressDone.items": "Ставке: {{done}}",
  "activity.jobs.progressDone.files": "Датотеке: {{done}}",
  "activity.jobs.progressDone.titles": "Наслови: {{done}}",
  "activity.jobs.progressDone.bytes": "{{done}}",
  "activity.jobs.progressDone.frames": "Кадрови: {{done}}",
  "activity.jobs.progressDone.seconds": "Кодирано {{done}}",
  "activity.jobs.refusal.notActive": "Овај посао је већ завршен.",
  "activity.jobs.refusal.notCancellable": "Овај посао не може да се откаже.",
  "activity.jobs.refusal.notPausable": "Овај посао не може да се паузира.",
  "activity.jobs.refusal.notPaused": "Овај посао није паузиран.",
  "activity.jobs.refusal.cancelRequested": "Овај посао се већ отказује.",
  "activity.jobs.refusal.controlDenied":
    "Само особа која је покренула овај посао или администратор може да га промени.",
  "activity.jobs.refusal.sharedCancelDenied":
    "Овај посао ради за све кориснике, па само администратор може да га откаже.",
  "activity.jobs.outcome.cancelled": "Отказано",
  "activity.jobs.outcome.abandoned": "Заустављено без пријављеног резултата",
  "activity.jobs.imagePhase.waitingForScans": "Чекање на скенирања библиотеке",
  "activity.jobs.imagePhase.encoding": "Кодирање слика",
  "activity.jobs.imagePhase.refreshingUrls": "Освежавање веза до слика",
  "activity.jobs.imagePhase.clearingCache": "Брисање кеша слика",
  "activity.jobs.imagePhase.rendering": "Исцртавање постера",
  "activity.jobs.imageOutcome.outsideWindow":
    "Заустављено када се ноћни прозор затворио; остатак чека следећи прозор",
  "activity.jobs.imageOutcome.imagesFailed":
    "Неке слике нису успеле; поново ће се покушати у неком од наредних покретања",
  "activity.jobs.imageOutcome.collectionSyncFailed":
    "Постери су ажурирани, али синхронизација колекција са медијским серверима није успела",
  "activity.jobs.queuePosition": "{{position}}. у реду · {{reason}}",
  "transcoding.job.reason.passFailed": "Кодирање стално не успева.",
  "transcoding.job.reason.passEnd.ffmpegFailed":
    "Кодирање стално не успева: ffmpeg се зауставио са грешком.",
  "transcoding.job.reason.passEnd.stalled":
    "Кодирање стално не успева: ffmpeg предуго није напредовао.",
  "transcoding.job.reason.passEnd.uploadFailed":
    "Кодирање стално не успева: радник није могао да пошаље резултат Scryer-у.",
  "transcoding.job.reason.passEnd.workerError":
    "Кодирање стално не успева: радник није могао да покрене или надгледа ffmpeg.",
  "transcoding.job.reason.passEnd.sourceFailed":
    "Кодирање стално не успева: читање извора није успело током кодирања.",
  "transcoding.job.reason.passEnd.scratchLow":
    "Кодирање стално не успева: раднику је понестало радног простора.",
  "transcoding.job.reason.passEnd.workerPanicked":
    "Кодирање стално не успева: сам радник је отказао током извршавања.",
  "transcoding.job.reason.passEnd.sshRunStalled":
    "Кодирање стално не успева: ffmpeg на хосту предуго није напредовао.",
  "transcoding.job.reason.passEnd.sshRunScratchFull":
    "Кодирање стално не успева: радној фасцикли за транскодирање у Scryer-у је понестало простора.",
  "transcoding.job.reason.passRefused": "Радник је одбио да покрене кодирање.",
  "transcoding.job.reason.workerRefused": "Радник није хтео да преузме посао.",
  "transcoding.job.reason.sourceSizeOutOfRange":
    "Изворна датотека је већа или мања од онога што радник прихвата.",
  "transcoding.job.reason.sourceUnreadable":
    "Изворна датотека није могла да се прочита.",
  "transcoding.job.reason.sourceChanged":
    "Изворној датотеци се променила величина након што је посао стављен у ред.",
  "transcoding.job.reason.sourceMoved":
    "Изворна датотека је замењена, премештена или обрисана након што је посао стављен у ред.",
  "transcoding.job.reason.assemblyUnavailable":
    "Сви делови су стигли, али овај Scryer још не може да их споји у једну датотеку.",
  "transcoding.job.reason.assemblyFailed":
    "Спајање делова у једну датотеку није успело.",
  "transcoding.job.reason.scratchUnavailable":
    "Радна фасцикла за транскодирање у Scryer-у није могла да се користи.",
  "transcoding.job.reason.waitingForScratchSpace":
    "Чекање на слободан простор у радној фасцикли за транскодирање у Scryer-у.",
  "transcoding.job.reason.pausedByOperator": "Паузирао администратор.",
  "transcoding.job.reason.pausedBySchedule":
    "Паузирано ван распореда транскодирања.",
  "transcoding.job.reason.pausedByPauseSwitch":
    "Паузирано јер је транскодирање паузирано.",
  "transcoding.job.reason.waitingForSchedule":
    "Чекање да распоред транскодирања то дозволи.",
  "transcoding.job.reason.waitingForPauseSwitch":
    "Чекање да се транскодирање настави.",
  "transcoding.job.reason.waitingForWorker": "Чекање да се радник повеже.",
  "transcoding.job.reason.waitingForFreeWorker": "Чекање на слободног радника.",
  "transcoding.job.reason.waitingForCapableWorker":
    "Чекање на радника који има кодер из профила.",
  "transcoding.job.reason.waitingForTenBitEncoder":
    "Чекање на радника чији кодер пише 10-битни видео.",
  "transcoding.job.reason.waitingForDolbyVisionEncoder":
    "Чека се радник чији ffmpeg пише Dolby Vision кодером из профила.",
  "transcoding.job.reason.waitingForNewerWorker":
    "Чекање на радника довољно нове верзије за овај посао.",
  "transcoding.job.reason.attachmentsLost":
    "Кодираној датотеци недостају прилози које извор има.",
  "transcoding.job.reason.guardBitDepth":
    "Кодер не може да пише битску дубину из профила за овај извор.",
  "transcoding.job.reason.guardFilter":
    "Радников ffmpeg нема филтер потребан за кодирање.",
  "transcoding.job.reason.guardSubtitle":
    "Радников ffmpeg не може да претвори запис титла потребан за кодирање.",
  "transcoding.job.reason.waitingInQueue": "Чекање на раније послове.",
  "transcoding.job.reason.waitingForWorkerReturn":
    "Чекање да се његов радник поново повеже.",
  "transcoding.job.reason.waitingAfterSshHostRun":
    "Чекање на поновно покретање. {{reason}}",
  "transcoding.job.reason.sshHostRunNotHeld":
    "Чекање на поновно покретање: последње покретање на SSH хосту није могло да почне или је изгубило хост.",
  "transcoding.job.reason.waitingForSourceForward":
    "Чекање на хост који може да чита његов извор. SSH хостови који не могу да отворе прослеђивање извршавају само послове чији је извор на њима мапиран.",
  "transcoding.job.reason.notWorthEncoding":
    "Транскодирана датотека није мања од оригинала, па није додата у библиотеку.",
  "transcoding.job.reason.outputRejected":
    "Транскодирана датотека није прошла проверу, па није додата у библиотеку.",
  "transcoding.job.reason.placementFailed":
    "Транскодирана датотека није могла да се смести у библиотеку. Оригинал је остао нетакнут.",
  "transcoding.job.reason.destinationTaken":
    "На месту где би ишла транскодирана датотека већ постоји друга датотека. Ништа није преписано.",
  "transcoding.job.reason.originalNotChosen":
    "Профил квалитета нема избор задржавања или брисања оригинала, па је оригинал остао нетакнут.",
  "transcoding.job.reason.episodeUnlinked":
    "Датотека више није повезана ни са једном епизодом, па транскодирана датотека није смештена, а оригинал је остао нетакнут.",
  "transcoding.job.reason.diedWithScryer":
    "Scryer се зауставио док је сам извршавао ово транскодирање, па транскодирање није поново покренуто.",
  "transcoding.job.reason.runPanicked":
    "Транскодирање се зауставило због интерне грешке у Scryer-у.",
  "transcoding.job.reason.ffmpegCrashed":
    "ffmpeg се срушио током кодирања, па транскодирање није поново покушано. Оригинал је остао нетакнут.",
  "transcoding.job.reason.discSeamCheckFailed":
    "Два дела филма са диска нису се чисто спојила, па датотека филма није направљена. Диск је остао какав је био.",
  "transcoding.job.reason.discTrackMismatch":
    "Један део филма са диска нема исте записе као остатак, па датотека филма није направљена. Диск је остао какав је био.",
  "transcoding.job.reason.discSourceChanged":
    "Видео датотеке диска су се промениле након што је посао стављен у ред, па датотека филма није направљена. Увоз је задржан ради прегледа.",
  "transcoding.job.reason.discAppendFailed":
    "Додавање дела филма са диска у датотеку филма није успело. Диск је остао какав је био.",
  "transcoding.job.reason.discDolbyVisionNotCarried":
    "Филм са диска има Dolby Vision који није могао да се пренесе у датотеку филма: његови слојеви нису могли да се споје или профил транскодирања претвара само звук. Датотека филма није направљена. Диск је остао какав је био.",
  "transcoding.job.reason.dolbyVisionSourceUnsupported":
    "Dolby Vision ове датотеке не може да се пренесе у AV1 кодирање. То могу само Dolby Vision профили 7 и 8 у HEVC-у. Изаберите профил транскодирања који задржава HDR и одбацује Dolby Vision.",
  "transcoding.job.reason.dolbyVisionSettingUnsupported":
    "Ова датотека има Dolby Vision, који може да пренесе само 10-битно AV1 кодирање помоћу SVT-AV1 или libaom, а подешавања профила транскодирања то искључују.",
  "transcoding.job.reason.dolbyVisionLost":
    "Транскодирање је изгубило Dolby Vision из извора, па није додато у библиотеку.",
  "transcoding.job.reason.guardDolbyVision":
    "Кодер не може да пише Dolby Vision: пишу га само SVT-AV1 и libaom, у 10 бита.",
  "transcoding.job.phase.encoding": "Кодирање",
  "transcoding.job.phase.assembling": "Спајање делова",
  "transcoding.job.phase.placing": "Провера и смештање",
  "transcoding.job.phase.appending": "Додавање делова диска",
  "transcoding.job.source.mapped":
    "Чита извор са складишта мапираног на хосту радника.",
  "transcoding.job.source.link": "Чита извор преко везе.",
  "transcoding.job.source.linkFallback": "Чита извор преко везе: {{reason}}",
  "transcoding.job.sourceFallback.invalid": "мапирана путања није употребљива",
  "transcoding.job.sourceFallback.inScratch":
    "мапирана путања је унутар радне фасцикле радника",
  "transcoding.job.sourceFallback.notFound": "мапирана датотека није пронађена",
  "transcoding.job.sourceFallback.notAFile": "мапирана путања није датотека",
  "transcoding.job.sourceFallback.permissionDenied":
    "радник не сме да чита мапирану датотеку",
  "transcoding.job.sourceFallback.sizeDiffers":
    "величина мапиране датотеке се разликује",
  "transcoding.job.sourceFallback.sampleDiffers":
    "садржај мапиране датотеке се разликује",
  "transcoding.job.sourceFallback.ioError":
    "читање мапиране датотеке није успело",
  "transcoding.job.sourceFallback.timedOut":
    "читање мапиране датотеке је трајало предуго",
  "transcoding.job.sourceFallback.readFailed":
    "читање мапиране датотеке се прекинуло током пролаза",
  "transcoding.job.sourceFallback.failedEarlier":
    "мапирана датотека није успела у ранијем пролазу",
  "transcoding.job.sourceFallback.sourceUnreadable":
    "Scryer није могао да прочита извор да би га потврдио",
  "transcoding.job.sourceFallback.proofMalformed":
    "сачувани доказ садржаја извора је неисправан",
  "activity.importFilter.pending": "На чекању",
  "activity.importFilter.blocked": "Блокирано",
  "activity.importFilter.failed": "Неуспело",
  "activity.activityFilter.downloading": "Преузима се",
  "activity.activityFilter.queued": "У реду чекања",
  "activity.activityFilter.paused": "Паузирано",
  "activity.activityFilter.postProcessing": "Накнадна обрада",
  "activity.activityFilter.seeding": "Донира",
  "activity.activityFilter.warning": "Упозорење",
  "activity.historyFilter.all": "Све",
  "activity.scryerSubmitted": "Послао Scryer",
  "activity.selectAllImportItems": "Изабери све ставке увоза",
  "activity.selectImportItem": "Изабери ставку увоза",
  "activity.selectedImportCount": "Изабрано: {{count}}",
  "activity.importEmpty": "Нема ставки увоза.",
  "activity.activityEmpty": "Нема активних преузимања.",
  "activity.queueStale":
    "Подаци реда чекања су застарели; приказано је последње успешно освежавање.",
  "queue.title": "Наслов",
  "queue.client": "Клијент",
  "queue.status": "Статус",
  "queue.source": "Извор",
  "queue.progress": "Напредак",
  "queue.size": "Величина",
  "queue.state.queued": "У реду чекања",
  "queue.state.downloading": "Преузима се",
  "queue.state.verifying": "Провера",
  "queue.state.repairing": "Поправка",
  "queue.state.extracting": "Распакивање",
  "queue.state.postProcessing": "Накнадна обрада",
  "queue.state.paused": "Паузирано",
  "queue.state.completed": "Завршено",
  "queue.state.importedSeeding": "Увезено · донира",
  "queue.state.importing": "Увози се",
  "queue.state.importPending": "Увоз на чекању",
  "queue.state.waitingForDiskSpace": "Чека простор на диску",
  "activity.refreshTimedOut": "Истекло је време за освежавање",
  "activity.refreshBehind":
    "Освежавање реда није стигло до најновијег ажурирања. Покушајте поново.",
  "activity.retry": "Покушај поново",
  "activity.loadMore": "Учитај још",
  "activity.staleData":
    "Приказан је последњи успешан резултат. Освежавање није успело.",
  "activity.countUnknown": "Број увоза који захтевају пажњу још није доступан",
  "activity.runningJobs": "Дуготрајни послови: {{count}}",
  "activity.countStale": "Број увоза који захтевају пажњу можда је застарео",
  "queue.state.importBlocked": "Увоз блокиран",
  "queue.state.warning": "Упозорење",
  "queue.state.failed": "Неуспело",
  "queue.state.ignored": "Занемарено",
  "queue.state.unknown": "Непознато",
  "queue.retryImportNow": "Поново покушај увоз сада",
  "queue.retryImportNowSuccess": "Увоз ће се ускоро покренути.",
  "queue.retryImportNowFailed": "Поновни покушај увоза није успео.",
  "queue.manualImport": "Ручни увоз",
  "queue.manualImporting": "Стављање у ред…",
  "queue.transfer.copying": "Копирање",
  "queue.transfer.extracting": "Распакивање",
  "queue.transfer.finalizing": "Завршавање",
  "queue.manualImportQueued": "Ручни увоз је стављен у ред.",
  "queue.manualImportFailed": "Ручни увоз није успео.",
  "queue.manualImportMultipleEpisodes": "Више епизода у овој датотеци",
  "queue.manualImportMultipleEpisodesLabel":
    "Додели више епизода овој датотеци",
  "queue.manualImportApplySuggestions": "Примени предлоге на све",
  "queue.manualImportVerdict.UPGRADE": "Надоградња",
  "queue.manualImportVerdict.EQUAL": "Исти квалитет",
  "queue.manualImportVerdict.DOWNGRADE": "Погоршање",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "Нова датотека",
  "queue.manualImportVerdictEstimated": "процењено",
  "queue.manualImportApplySuggestionsSelected": "Примени предлоге на изабрано",
  "queue.manualImportSelectAll": "Изабери све",
  "queue.manualImportSelectNone": "Поништи избор",
  "queue.manualImportSelectInvert": "Обрни избор",
  "queue.manualImportSelectMatching": "Изабери подударне",
  "queue.manualImportSelectMatchingLabel": "Име датотеке садржи…",
  "queue.manualImportSelectedCount": "Изабрано: {{count}}",
  "queue.manualImportSkipSelected": "Прескочи изабрано",
  "queue.manualImportAssignSelected": "Додели циљ изабраним…",
  "queue.removeFailed": "Уклони неуспела",
  "queue.manualImportTooltip":
    "Ручни увоз је доступан за ставке реда које захтевају пажњу.",
  "queue.releaseTitle": "Издање",
  "queue.blockReason": "Разлог блокаде",
  "queue.blockReasonFallbackUnassigned":
    "Аутоматски увоз није могао да препозна наслов у библиотеци. Доделите наслов да бисте наставили.",
  "queue.blockReasonFallbackEpisodic":
    "Аутоматски увоз није могао да одреди јединствено мапирање сезоне и епизоде. Отворите Ручни увоз и доделите тачну сезону и епизоду.",
  "queue.blockReasonFallbackReview":
    "Аутоматски увоз захтева преглед администратора. Отворите Ручни увоз и потврдите мапирање датотеке да бисте наставили.",
  "queue.seeding.stateSeeding": "Донира",
  "queue.seeding.stateGoalMet": "Циљ донирања испуњен",
  "queue.seeding.stateHeldPrivate": "Донира · приватно",
  "queue.seeding.stateNeverRemove": "Донира заувек",
  "queue.seeding.ratio": "Однос {{value}}",
  "queue.seeding.seedTime": "Донирано {{value}}",
  "queue.seeding.private": "Приватни трекер",
  "queue.seeding.privateTooltip":
    "Приватни трекер. Scryer никада сам не уклања овај торент из клијента осим ако се испуни циљ профила донирања.",
  "queue.errorCode": "Код грешке",
  "queue.showDetails": "Прикажи детаље",
  "queue.hideDetails": "Сакриј детаље",
  "queue.assignTitle": "Додели наслов",
  "queue.reassignTitle": "Промени наслов",
  "queue.assignTitleTitle": "Додели наслов преузимању",
  "queue.assignTitleDescription":
    "Изаберите наслов у библиотеци коме припада ово блокирано преузимање. Scryer ће поново проверити увоз после доделе.",
  "queue.assignTitlePlaceholder": "Претражи наслове...",
  "queue.assignTitleResults": "Подударни наслови",
  "queue.assignTitleEmpty": "Нису пронађени подударни наслови.",
  "queue.assignTitleSearchHint": "Унесите назив наслова за претрагу…",
  "queue.assignTitleQueued": "Наслов је додељен. Увоз ће бити поново процењен.",
  "queue.assignTitleFailed": "Додела наслова није успела.",
  "queue.assignTitleBeforeImport":
    "Доделите наслов пре покретања ручног увоза.",
  "queue.ignore": "Занемари",
  "queue.dismissImportWarning": "Одбаци упозорење — настави донирање",
  "queue.resumeImportTracking": "Настави праћење увоза",
  "queue.state.importDismissed": "Упозорење о увозу одбачено",
  "activity.importFilter.dismissed": "Одбачена упозорења",
  "queue.importTrackingFailed": "Праћење увоза није могло да се промени.",
  "queue.importDismissedSuccess":
    "Упозорење је одбачено. Ставка у клијенту за преузимање, донирање и датотеке нису мењани. Пронађите је под Одбаченим упозорењима да бисте наставили праћење.",
  "queue.importTrackingResumed":
    "Праћење увоза је настављено. Уобичајене провере увоза и даље важе.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "Може да се одбаци само блокиран увоз, а да се настави само одбачен увоз. Освежите ред и покушајте поново.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "Ово преузимање нема потврђену Scryer историју узимања. Није стављено на листу блокираних ни обрисано, и није затражена претрага замене.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "Ова ставка клијента сада припада другом преузимању. Освежите ред и покушајте поново.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "Ово преузимање је већ увезено, неуспело или занемарено, па његово упозорење више не може да се мења.",
  "queue.ignoreSuccess": "Преузимање је занемарено.",
  "queue.ignoreFailed": "Занемаривање преузимања није успело.",
  "queue.releaseHeldSources": "Ослободи задржане изворе",
  "queue.releaseHeldSourcesConfirmTitle": "Ослободити задржане изворе?",
  "queue.releaseHeldSourcesConfirmDescription":
    "Увоз за {{download}} у {{client}} је завршен, али се његови извори и даље задржавају. Ослобађање уклања задржавање са сваког увоза овог преузимања. Привремене фасцикле за распакивање уклањају се само када је сваки видео у њима увезен и ништа друго их не користи.",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}} је подешен да уклања завршена преузимања. Када Scryer потврди увоз, ово преузимање и његове датотеке биће уклоњени из клијента за преузимање.",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}} је подешен да задржава завршена преузимања, па ово преузимање остаје у клијенту за преузимање.",
  "queue.releaseHeldSourcesSuccess": "Задржани извори су ослобођени.",
  "queue.releaseHeldSourcesFailed": "Ослобађање задржаних извора није успело.",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "Извори се задржавају због титлова који још захтевају пажњу. Ослобађање прекида чекање на њих и уклања упозорење.",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "Извори се задржавају јер уклањање датотека које је овај увоз заменио није завршено.",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "Распакивање архива није успело за ово преузимање, а нераспаковане архиве никада нису увезене. Ослобађање означава преузимање као увезено, што клијенту за преузимање дозвољава да га уклони, само ако је доказано да је увезена свака датотека коју треба да садржи; све што никада није увезено уклања се заједно са њим.",
  "queue.releaseHeldSourcesReasonUnknown":
    "Scryer нема запис о томе зашто се ови извори задржавају. Ослобађање означава преузимање као увезено, што клијенту за преузимање дозвољава да га уклони, само ако је доказано да је увезена свака датотека коју треба да садржи; све у њему што никада није увезено уклања се заједно са њим.",
  "queue.releaseHeldSourcesTitles": "Ово издање обухвата: {{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}} уклања завршена преузимања када се испуне захтеви за донирање. Када Scryer потврди увоз, ово преузимање и његове датотеке биће уклоњени када донирање заврши.",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "Scryer није могао да утврди шта ће {{client}} урадити са овим преузимањем после ослобађања.",
  "queue.releaseHeldSourcesAwaitingImport":
    "Задржани извори су ослобођени. Преузимање није потпуно увезено, па је враћено на увоз и ништа није уклоњено.",
  "queue.releaseHeldSourcesNotSettled":
    "Задржани извори су ослобођени, али преузимање није могло да се ажурира. Ослободите поново да бисте завршили.",
  "queue.releaseHeldSourcesUnproven":
    "Задржани извори су ослобођени, али ништа не доказује да је увезена свака датотека преузимања, па није означено као увезено и ништа није почишћено. Увезите остатак или га уклоните сами.",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "Задржани извори су ослобођени, али преузимање није сређено и ништа није почишћено.",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "Неке привремене фасцикле за распакивање су задржане: {{reasons}}.",
  "queue.releaseHeldSourcesPreservedNotOwned":
    "власништво није могло да се потврди",
  "queue.releaseHeldSourcesPreservedUnsafe": "неочекиван или нечитљив садржај",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo":
    "садржи видео који никада није увезен",
  "queue.releaseHeldSourcesPreservedInUse": "још је потребна другом увозу",
  "queue.releaseHeldSourcesPreservedUnverified":
    "увезене датотеке нису могле да се потврде",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "уклањање није успело",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "није доказано да је преузимање увезено",
  "queue.releaseHeldSourcesPreservedLookupIncomplete":
    "нису све фасцикле могле да се провере",
  "queue.markFailedSearchAgain": "Блокирај, обриши податке и претражи поново",
  "queue.markFailedOnly": "Блокирај и обриши податке",
  "queue.markFailedSearchSuccess":
    "Затражени су блокирање и уклањање података; поновно прибављање је укључено.",
  "queue.markFailedOnlySuccess":
    "Затражени су блокирање и уклањање података без поновног прибављања.",
  "queue.markFailedFailed": "Означавање преузимања као неуспелог није успело.",
  "queue.bulkIgnoreSuccess": "Занемарено преузимања: {{count}}.",
  "queue.bulkIgnorePartial":
    "Занемарено преузимања: {{count}}; неуспело: {{failed}}.",
  "queue.bulkIgnoreFailed": "Занемаривање изабраних преузимања није успело.",
  "queue.pause": "Паузирај",
  "queue.pauseSuccess": "Преузимање је паузирано.",
  "queue.pauseFailed": "Паузирање преузимања није успело.",
  "queue.resume": "Настави",
  "queue.resumeSuccess": "Преузимање је настављено.",
  "queue.passwordRetryAccepted":
    "Лозинка је ажурирана и поновни покушај је прихваћен.",
  "queue.passwordRetryRefused":
    "Клијент за преузимање је одбио поновни покушај. Преузимање је задржано.",
  "queue.passwordRetryUncertain":
    "Исход поновног покушаја није сигуран. Преузимање је задржано док се стање не усклади; нови покушај није послат.",
  "queue.passwordRetryFailed":
    "Поновни покушај са лозинком није могао да почне. Освежите посао да бисте проверили тренутно стање.",
  "queue.resumeFailed": "Настављање преузимања није успело.",
  "queue.deleting": "Брисање…",
  "queue.deleteQueued": "Уклањање из програма за преузимање је стављено у ред.",
  "queue.deleteFailed":
    "Уклањање преузимања из програма за преузимање није успело.",
  "queue.removeFromDownloader": "Уклони из програма за преузимање",
  "queue.deleteConfirmTitle": "Уклони из програма за преузимање",
  "queue.deleteConfirmDescription":
    "Уклонити ово преузимање из програма за преузимање? Биће занемарено када програм потврди уклањање.",
  "queue.bulkDeleteQueued":
    "Уклањање из програма за преузимање стављено је у ред за преузимања: {{count}}.",
  "queue.bulkDeletePartial":
    "Уклањање стављено у ред за преузимања: {{count}}; неуспело: {{failed}}.",
  "queue.bulkDeleteFailed": "Брисање изабраних преузимања није успело.",
  "queue.bulkDeleteConfirmTitle": "Уклони изабрано из програма за преузимање",
  "queue.bulkDeleteConfirmDescription":
    "Уклонити изабрана преузимања ({{count}}) из програма за преузимање? Њихове датотеке остају на диску. Биће занемарена када уклањање успе.",
  "queue.removeDialog.deleteFiles": "Обриши преузете датотеке",
  "queue.removeDialog.filesDeleted":
    "Клијент за преузимање брише датотеке овог преузимања заједно са њим.",
  "queue.removeDialog.filesKept":
    "Датотеке преузимања остају на диску. Уклања се само ставка у програму за преузимање.",
  "queue.seedingWarning.unmet":
    "Овај торент није испунио циљ донирања. Уклањање одмах зауставља донирање.",
  "queue.seedingWarning.unknown":
    "Scryer не може да утврди да ли је овај торент испунио циљ донирања. Уклањање одмах зауставља донирање.",
  "queue.markFailedConfirmDescription":
    "Издање се ставља на листу блокираних, а клијент за преузимање брише ово преузимање и његове датотеке.",
  "queue.manualUnavailableForResult":
    "Ручно стављање у ред није доступно за овај резултат.",
  "queue.belowMinimumSeeders": "Премало донора за минимум овог индексера.",
  "importHistory.retry": "Поново покушај увоз",
  "importHistory.retryHelp":
    "Поново процењује постојеће преузете датотеке према тренутном наслову и профилу квалитета.",
  "importHistory.retryWithPassword": "Покушај поново са лозинком",
  "importHistory.passwordRequired": "Потребна је лозинка",
  "importHistory.passwordPlaceholder": "Лозинка архиве",
  "importHistory.showPassword": "Прикажи лозинку",
  "importHistory.hidePassword": "Сакриј лозинку",
  "importHistory.retrySuccess": "Поновни покушај увоза је покренут",
  "system.title": "Стање система",
  "system.diagnosticsBundle.download": "Преузми дијагностички пакет",
  "system.diagnosticsBundle.preparing": "Припрема дијагностике…",
  "system.diagnosticsBundle.helper":
    "Дневници, метрике и сажетак подешавања у једној датотеци за одржаваоца. Пакет се чисти колико је могуће и безбедно га је поделити у Discord тикету, али се не препоручује дељење у GitHub пријавама или јавним Discord каналима.",
  "system.diagnosticsBundle.failed":
    "Дијагностички пакет није могао да се преузме.",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "Пријавите се поново да бисте преузели дијагностику.",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "Преузимање дијагностике захтева дозволу за системска подешавања.",
  "system.diagnosticsBundle.refusal.failed":
    "Дијагностички пакет није могао да се направи. Детаље потражите у дневнику сервера.",
  "system.jobsTitle": "Послови",
  "system.auditTitle": "Ревизија",
  "system.auditLoaded": "Дневник ревизије је учитан.",
  "system.auditEmpty": "Нису пронађени догађаји ревизије.",
  "system.auditTarget": "Циљ",
  "system.auditStream": "Ток",
  "system.loaded": "Стање система је учитано.",
  "system.notReady": "Сервис није спреман.",
  "system.serviceReady": "Сервис је спреман",
  "system.monitoredTitlesLabel": "Праћени наслови",
  "system.dbPathLabel": "Путања базе",
  "system.totalTitlesLabel": "Укупно наслова",
  "system.usersLabel": "Корисници",
  "system.facetLabel": "Врсте медија",
  "system.recentEventSample": "Узорак недавних догађаја",
  "system.sourcesTitle": "Извори података",
  "system.sourcesSupport":
    "Ако вам ови сервиси помажу у раду библиотеке, размислите о томе да их подржите донацијом ако можете.",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "Познати корисници",
  "settings.user": "Корисник",
  "settings.createUser": "Направи корисника",
  "settings.username": "Корисничко име",
  "settings.password": "Лозинка",
  "settings.passwordMinLengthError":
    "Лозинка мора имати најмање знакова: {{min}}.",
  "settings.permissions": "Дозволе",
  "settings.noUsers": "Нема учитаних корисника.",
  "settings.temporaryPassword": "Привремена лозинка",
  "settings.resetPassword": "Ресетуј лозинку",
  "settings.setTemporaryPassword": "Постави привремену лозинку",
  "settings.temporaryPasswordHelp":
    "Корисник мора да замени ову лозинку после локалне пријаве. Пошаљите је безбедним каналом ван система.",
  "settings.passwordChangeRequired": "Потребна је промена лозинке",
  "settings.temporaryPasswordResetTitle": "Поставити привремену лозинку?",
  "settings.temporaryPasswordResetDescription":
    "Ово опозива активне сесије корисника {{name}} и захтева да после локалне пријаве изабере нову лозинку.",
  "settings.apiKey": "API кључ",
  "settings.existingIndexers": "Постојећи индексери",
  "settings.indexerProvider": "Добављач",
  "settings.indexerInteractiveSearch": "Интерактивно",
  "settings.indexerAutoSearch": "Аутоматски",
  "settings.indexerStatus": "Статус",
  "settings.indexerDisabledUntil": "Искључен до {{time}}",
  "settings.indexerCoolingDownUntil": "Хлађење · наставља {{time}}",
  "settings.indexerCoolingDownHelp":
    "Индексер је затражио од Scryer-а да успори. Претрага се аутоматски наставља.",
  "settings.indexerLastError": "Грешка {{time}}",
  "settings.indexerLastSearched": "Претражено {{time}}",
  "settings.indexerNoActivity": "Нема активности",
  "settings.indexerSyncNow": "Синхронизуј сада",
  "settings.indexerUpdate": "Ажурирај индексер",
  "settings.indexerCreate": "Повежи индексер",
  "settings.indexerCreateNew": "Повежи индексер",
  "settings.indexerManagedParentHint":
    "Надређене Prowlarr конфигурације служе само за управљање. Режими претраге долазе из синхронизованих подређених индексера.",
  "settings.indexerConfirmDiscardTitle": "Одбацити тренутне измене индексера?",
  "settings.indexerConfirmDiscardDescription":
    "Тренутне измене индексера биће изгубљене.",
  "settings.indexerFilterPlaceholder": "Филтрирај по типу добављача",
  "settings.noIndexersFound": "Нису пронађени индексери.",
  "settings.indexerConfig": "Конфигурација добављача",
  "settings.indexerDynamicFieldsLoading": "Учитавање поља за овај избор…",
  "settings.indexerDynamicFieldsError":
    "Поља за овај избор нису могла да се учитају: {{error}}",
  "settings.indexerLoginChallengeLoading": "Учитавање слике за пријаву…",
  "settings.indexerLoginChallengeImageAlt": "Слика за пријаву",
  "settings.indexerLoginChallengeError":
    "Слика за пријаву није могла да се учита: {{error}}",
  "settings.indexerLoginChallengeRefresh": "Нова слика",
  "settings.indexerLoginChallengeRefusal.malformed":
    "Слика за пријаву из додатка није могла да се прочита.",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "Овај индексер тражи врсту провере при пријави коју Scryer не може да прикаже.",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "Слика за пријаву је у формату који Scryer не приказује.",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "Слика за пријаву је превелика за приказ.",
  "settings.advancedConfig": "Напредно",
  "settings.managedIndexerBadge": "Управљан",
  "settings.managedByIndexer": "Управља {{name}}",
  "settings.managedByParent": "Управља надређени",
  "settings.managesIndexerCount": "Управља индексерима: {{count}}",
  "settings.managedIndexerReadOnly":
    "Управљаним индексерима управља синхронизација надређеног и не могу се уређивати директно.",
  "settings.indexerRateLimits": "Ограничења учесталости",
  "settings.indexerDownloadClient": "Клијент за преузимање",
  "settings.indexerDownloadClientLabel": "Клијент за преузимање за {{name}}",
  "settings.indexerDownloadClientAutomatic": "Аутоматски",
  "settings.indexerDownloadClientLoading": "Учитавање клијената за преузимање…",
  "settings.indexerDownloadClientLoadRetry":
    "Поново учитај клијенте за преузимање",
  "settings.indexerDownloadClientCatalogStale":
    "Опције клијената за преузимање можда су застареле.",
  "settings.indexerDownloadClientSelectionInvalid":
    "Изаберите Аутоматски или клијент за преузимање компатибилан са овим индексером.",
  "settings.indexerDownloadClientNotApplicable": "Није применљиво",
  "settings.indexerDownloadClientDisabled": "Искључен",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}} је искључен. Узимања неће успевати док се не укључи.",
  "settings.indexerDownloadClientChooseAutomatic": "Изабери Аутоматски",
  "settings.indexerDownloadClientInvalidOption": "Неважеће: {{name}}",
  "settings.indexerDownloadClientInvalidMissing":
    "Мапирани клијент за преузимање недостаје. Изаберите важећи клијент или Аутоматски.",
  "settings.indexerDownloadClientInvalidIncompatible":
    "Мапирани клијент за преузимање није компатибилан са овим индексером.",
  "settings.indexerDownloadClientInvalidUnavailable":
    "Мапирани клијент за преузимање није доступан. Изаберите важећи клијент или Аутоматски.",
  "settings.downloadClientDeleteConfirmDescription":
    "Обрисати {{name}}? Сви индексери мапирани на њега вратиће се на Аутоматски.",
  "settings.mfa": "MFA",
  "settings.passkey": "Приступни кључ",
  "settings.setUp": "Подешено",
  "settings.notSetUp": "Није подешено",
  "settings.resetMfa": "Ресетуј факторе аутентификације",
  "settings.resetMfaConfirm":
    "Ресетовати факторе аутентификације за {{name}}? Све активне сесије и регистровани фактори аутентификације биће опозвани. Корисник ће поново морати да користи примарне акредитиве. Ако политика пријаве захтева MFA, мораће да региструје нови приступни кључ или аутентификатор; у супротном ће следећа пријава лозинком успети без регистрације.",
  "settings.loginEnabled": "Пријава укључена",
  "settings.loginDisabled": "Пријава искључена",
  "settings.accountOrigin.scryer": "Scryer налог",
  "settings.accountOrigin.mediaServerLogin":
    "Направљен пријавом преко {{provider}}",
  "settings.accountOrigin.mediaServerLoginUnknown":
    "Направљен пријавом преко медијског сервера",
  "settings.linkedMediaServer": "Повезан са {{provider}}",
  "settings.enableLogin": "Укључи пријаву",
  "settings.disableLogin": "Искључи пријаву",
  "settings.disableLoginConfirm":
    "Искључити пријаву за {{name}}? Акредитиви и фактори биће задржани, али постојеће сесије биће опозване.",
  "settings.rules": "Прилагођена правила",
  "settings.noRulesFound": "Нема подешених прилагођених правила.",
  "settings.trashPacksTitle": "TRaSH Guides пакети локалитета",
  "settings.trashPacksHelp":
    "Пакети само за бодовање изведени из TRaSH Guides. Изаберите пакет да бисте применили његову унапред задату политику локалитета.",
  "settings.trashPackFrenchConflict":
    "„{{name}}“ је већ укључен. Искључите га пре укључивања другог француског пакета.",
  "settings.ruleCreate": "Направи правило",
  "settings.ruleCreateNew": "Направи ново правило",
  "settings.ruleCopyAsCustom": "Копирај као прилагођено правило",
  "settings.ruleUpdate": "Ажурирај правило",
  "settings.ruleApplyTemplate": "Примени шаблон",
  "settings.ruleConfirmDiscardTitle": "Одбацити тренутне измене правила?",
  "settings.ruleConfirmDiscardDescription":
    "Тренутне измене правила биће изгубљене.",
  "settings.ruleDescription": "Опис",
  "settings.ruleRegoSource": "Rego извор",
  "settings.ruleAppliedFacets": "Врсте медија на које се примењује",
  "settings.ruleAppliedFacetsHelp":
    "Оставите празно да се примењује на све врсте медија.",
  "settings.ruleValidating": "Провера…",
  "settings.ruleValid": "Правило је исправно.",
  "settings.ruleValidationRequired": "Име и Rego извор су обавезни.",
  "settings.ruleLibrary": "Библиотека правила",
  "settings.ruleLibraryDescription":
    "Готова правила која можете додати једним кликом. Изаберите шаблон да попуните уређивач.",
  "settings.ruleLibraryAll": "Све",
  "settings.scoringNavRules": "Правила",
  "settings.scoringNavCommunity": "Заједница",
  "settings.communityRulePacks": "Доступни пакети правила",
  "settings.communityRulePacksAllInstalled":
    "Сви пакети правила заједнице су већ инсталирани.",
  "settings.rulePackAuthor": "Аутор",
  "settings.rulePackInstall": "Инсталирај",
  "settings.rulePackInstalling": "Инсталирање…",
  "settings.rulePackTagFilter": "Филтер ознака",
  "settings.rulePackTagFilterAll": "Сви наслови",
  "settings.ruleLibraryCommunityEmpty":
    "Нема доступних пакета правила заједнице. Освежите регистар додатака да проверите има ли нових пакета.",
  "settings.arrImportAction": "Увези из Arr-а",
  "settings.ruleAiPrompt": "AI упит",
  "settings.ruleAiPromptTitle": "Направи правило помоћу AI-ја",
  "settings.ruleAiPromptDescription":
    "Опишите жељени резултат, па копирајте упит у AI асистента.",
  "settings.ruleAiPromptOutcome": "Жељени исход",
  "settings.ruleAiPromptOutcomePlaceholder":
    "На пример: Дај 100 бодова издањима са јапанским звуком.",
  "settings.ruleAiPromptCopy": "Копирај упит",
  "settings.ruleAiPromptCopied": "Копирано",
  "settings.arrImportTitle": "Увези Arr прилагођене формате",
  "settings.arrImportSource": "Изворна апликација",
  "settings.arrImportJson": "JSON прилагођених формата",
  "settings.arrImportJsonPlaceholder":
    "Налепите један прилагођени формат или низ прилагођених формата.",
  "settings.arrImportReviewAction": "Прегледај формате",
  "settings.arrImportReview":
    "Прилагођени формати спремни за превођење: {{count}}",
  "settings.arrImportNoFormats":
    "У овом JSON-у нису пронађени важећи прилагођени формати.",
  "settings.arrImportInvalidJson":
    "Налепите важећи JSON извезен из Sonarr-а или Radarr-а.",
  "settings.arrImportRefusalTooLarge":
    "Налепите највише {{maxBytes}} бајтова JSON-а.",
  "settings.arrImportRefusalEmpty": "Налепите бар један прилагођени формат.",
  "settings.arrImportRefusalTooMany":
    "Налепите највише {{maxFormats}} прилагођених формата одједном.",
  "settings.arrImportReviewFailed":
    "Ови прилагођени формати не могу да се прегледају.",
  "settings.arrImportScore": "Бодови",
  "settings.arrImportScoreRequired":
    "Унесите цео број бодова за {{name}} пре превођења.",
  "settings.arrImportSuggestedScore": "Предложени бодови: {{score}}.",
  "settings.arrImportUseSuggestion": "Користи предлог",
  "settings.arrImportScoreReasonExported": "Користи бодове укључене у извоз.",
  "settings.arrImportScoreReasonDefault":
    "Користи подразумеване бодове из извоза; други избори профила доступни су испод.",
  "settings.arrImportScoreReasonPreference":
    "Назив формата изражава преференцију.",
  "settings.arrImportScoreReasonPenalty":
    "Назив формата означава нешто непожељно.",
  "settings.arrImportScoreReasonExtras":
    "Изгледа да формат означава додатке или узорке.",
  "settings.arrImportAmbiguousScore":
    "Овај формат има више од једног предлога бодова. Изаберите бодове које желите да примените.",
  "settings.arrImportTranslate": "Преведи у Rego",
  "settings.arrImportTranslationFailed":
    "Превођење није успело. Налепљени JSON је и даље доступан за преглед или нови покушај.",
  "settings.arrImportResultSummary":
    "Преведено: {{translated}}; искључено ради ручне поправке: {{disabled}}.",
  "settings.arrImportDraftName": "Увезени Arr прилагођени формати",
  "settings.arrImportDraftDescription":
    "Увезено из JSON-а Arr прилагођених формата.",
  "settings.arrImportDiagnostics": "Белешке о превођењу",
  "settings.arrImportApply": "Користи увезени нацрт",
  "settings.arrImportDialogDescription":
    "Увезите Sonarr или Radarr прилагођене формате као правила бодовања.",
  "settings.arrImportTabConnect": "Повежи",
  "settings.arrImportTabPaste": "Налепи JSON",
  "settings.arrImportBaseUrl": "Основни URL",
  "settings.arrImportApiKey": "API кључ",
  "settings.arrImportStart": "Покрени увоз",
  "settings.arrImportStartAnother": "Увези поново",
  "settings.arrImportRunning": "Увоз прилагођених формата…",
  "settings.arrImportRunFailed":
    "Увоз се зауставио пре него што је сачувао иједно правило.",
  "settings.arrImportCounts":
    "Прилагођени формати: {{total}} — сачувано {{saved}}, за преглед {{review}}, прескочено {{skipped}}, неуспело {{failed}}",
  "settings.arrImportStateSaved": "Сачувано, искључено",
  "settings.arrImportStateNeedsReview": "Сачувано, искључено, потребан преглед",
  "settings.arrImportStateSavedFailedTranslation": "Сачувано без превода",
  "settings.arrImportStateSkipped": "Већ постоји, прескочено",
  "settings.arrImportStatePending": "На чекању",
  "settings.arrImportStateFailed": "Није увезено",
  "settings.arrImportUnmatchedProfiles":
    "Профили квалитета без Scryer профила истог имена: {{names}}",
  "settings.arrImportDuplicateProfiles":
    "Имена профила квалитета која извор понавља са различитим бодовима: {{names}}",
  "settings.arrImportDiagnosticAt": "{{message}} ({{location}})",
  "settings.maintainerrImportAction": "Пренеси из Maintainerr-а",
  "settings.maintainerrImportTitle": "Пренеси из Maintainerr-а",
  "settings.maintainerrImportDescription":
    "Scryer чита групе правила из покренутог Maintainerr-а и чува сваку као правило животног циклуса.",
  "settings.maintainerrImportBaseUrl": "Maintainerr URL",
  "settings.maintainerrImportStart": "Покрени увоз",
  "settings.maintainerrImportStartAnother": "Увези поново",
  "settings.maintainerrImportRunning": "Увоз група правила…",
  "settings.maintainerrImportRunningCount":
    "Увоз група правила… {{done}} од {{total}}",
  "settings.maintainerrImportRunFailed":
    "Увоз се зауставио пре него што је свака група правила сачувана.",
  "settings.maintainerrImportCounts":
    "Групе правила: {{total}} — сачувано {{saved}}, сачувано без превода {{untranslated}}, прескочено {{skipped}}, није увезено {{failed}}",
  "settings.maintainerrImportStateSaved": "Сачувано, искључено",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "Сачувано без превода, искључено",
  "settings.maintainerrImportStateSkipped": "Већ постоји, прескочено",
  "settings.maintainerrImportStatePending": "На чекању",
  "settings.maintainerrImportStateFailed": "Није увезено",
  "settings.maintainerrImportSeverityError": "Није преведено",
  "settings.maintainerrImportSeverityWarning": "Провери",
  "settings.maintainerrImportDiagnostic": "{{severity}}: {{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}: {{message}} (правило {{rule}})",
  "settings.maintainerrImportCode.groupInvalid":
    "Правила групе, онако како их Maintainerr комбинује, никада не могу да се подударе.",
  "settings.maintainerrImportCode.groupRulesDisabled":
    "Група не користи правила.",
  "settings.maintainerrImportCode.groupRulesEmpty": "Група нема правила.",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "Група има више правила него што једно правило животног циклуса може да садржи.",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "Врста медија групе није она на коју Scryer делује.",
  "settings.maintainerrImportCode.ruleInvalid": "Једно правило је неисправно.",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "Правило пореди са другим својством које недостаје.",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "Правило по кориснику не наводи корисника.",
  "settings.maintainerrImportCode.applicationUnknown":
    "Правило чита апликацију коју Maintainerr не наводи, обично ону са којом није повезан.",
  "settings.maintainerrImportCode.propertyUnknown":
    "Правило чита својство које Maintainerr не наводи.",
  "settings.maintainerrImportCode.propertyUnmapped":
    "Правило чита својство за које Scryer нема одговарајућу чињеницу.",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "Правило чита колекције, плејлисте или ознаке медијског сервера.",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "Правило чита својство које Scryer има само за другу врсту медија.",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "Поређење у правилу не може тачно да се изрази у Scryer-у.",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "Правило пореди датуме на једнакост, што зависи од временске зоне Maintainerr-а.",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "Правило чита листу коју Scryer има само делимично, на начин који би могао да подудари наслове које Maintainerr не би.",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "Правило се подудара када вредност недостаје, а Scryer је може немати тамо где је Maintainerr има.",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "Правило пореди датум који Scryer може да забележи другачије од Maintainerr-а, у смеру који би могао да подудари наслове које Maintainerr не би.",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "Правило наводи корисника чије име нема ниједан Scryer корисник, па би се подударало са сваким насловом који тај корисник није пустио.",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "Група се у Maintainerr-у примењује на једну библиотеку медијског сервера; увезено правило се примењује на сваку Scryer библиотеку.",
  "settings.maintainerrImportCode.customValueInvalid":
    "Вредност правила не може да се прочита онако како је Maintainerr чита.",
  "settings.maintainerrImportCode.actionMissing": "Група нема радњу.",
  "settings.maintainerrImportCode.actionUnsupported":
    "Радња групе нема Scryer еквивалент за њену врсту медија.",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "Профил квалитета групе није међу онима које наводе Sonarr или Radarr.",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "Ниједан Scryer профил квалитета нема име профила квалитета групе.",
  "settings.maintainerrImportCode.sourceTooLarge":
    "Преведено правило је веће него што правило животног циклуса сме да буде.",
  "settings.maintainerrImportCode.sourceInvalid":
    "Преведено правило није прошло проверу правила животног циклуса.",
  "settings.maintainerrImportCode.usernameUnknown":
    "Правило наводи корисника чије име нема ниједан Scryer корисник, па се за тог корисника ни са чим не подудара.",
  "settings.maintainerrImportCode.factApproximate":
    "Правило чита Scryer чињеницу која се мало разликује од Maintainerr-ове.",
  "settings.maintainerrImportCode.actionApproximate":
    "Радња групе се мапира на Scryer радње које се мало разликују од Maintainerr-ових.",
  "settings.arrImportDiagnosticAtCondition": "{{message}} (услов {{number}})",
  "settings.refTitle": "Референца улазног контекста",
  "settings.refSubtitle":
    "Кликните да проширите целу референцу свих поља доступних вашим Rego правилима.",
  "settings.refIntro":
    "Свако правило прима улазни објекат са пет докумената највишег нивоа. Ваш Rego код им приступа преко input.release, input.profile, input.context, input.builtin_score и input.file. input.file је null када се бодује резултат индексера, а попуњен је кад год је сама датотека анализирана: при провери увоза после преузимања и када се датотека која је већ у библиотеци поново бодује.",
  "settings.refColField": "Поље",
  "settings.refColType": "Тип",
  "settings.refColDescription": "Опис",
  "settings.refColFunction": "Функција",
  "settings.refColReturns": "Враћа",
  "settings.refSectionRelease": "— Рашчлањени метаподаци издања",
  "settings.refReleaseRawTitle":
    "Изворни нерашчлањени наслов издања из индексера",
  "settings.refReleaseQuality":
    "Препознати ниво квалитета, малим словима (нпр. 2160p, 1080p, 720p)",
  "settings.refReleaseSource":
    "Извор медија како је рашчлањен из имена (нпр. WEB-DL, WEBRip, BluRay, HDTV). scryer.normalize_source даје облик великим словима (WEBDL, WEBRIP, BLURAY)",
  "settings.refReleaseVideoCodec": "Видео кодек (нпр. H.265, H.264, AV1)",
  "settings.refReleaseAudio":
    "Главни аудио кодек (нпр. DDP, AAC, TRUEHD, DTSMA)",
  "settings.refReleaseAudioCodecs": "Сви препознати аудио кодеци као низ",
  "settings.refReleaseNormalizedTokens":
    "Уређени, нормализовани токени које даје парсер издања",
  "settings.refReleaseAudioChannels":
    "Конфигурација аудио канала (нпр. 5.1, 7.1, 2.0)",
  "settings.refReleaseLangsAudio":
    "ISO 639-3 кодови језика звука (нпр. eng, jpn). Обухвата језике које је пријавио оглас индексера, замрзнуте када је издање узето, и језике које Scryer закључује: ознака dual-audio или MULTi додаје изворни језик наслова (и eng када језик није наведен), а издање без ознаке додаје изворни језик када профил захтева језике звука. Датотеке које су скениране, усвојене или увезене пре него што су се чували снимци огласа доприносе само оним што показују име и датотека",
  "settings.refReleaseIndexerLanguages":
    "ISO 639-3 кодови језика звука које је пријавио сам оглас индексера, замрзнути када је издање узето. Никада се не закључују из имена или наслова; празно када индексер ништа није навео",
  "settings.refReleaseLangsSub": "ISO 639-3 кодови језика титлова",
  "settings.refReleaseIsDualAudio":
    "true када име издања носи ознаку dual-audio",
  "settings.refReleaseIsAtmos": "true када постоји Dolby Atmos звук",
  "settings.refReleaseIsDV": "true када су препознати Dolby Vision метаподаци",
  "settings.refReleaseHasHdrFallback":
    "true када парсер издања препозна HDR резервни слој",
  "settings.refReleaseDetectedHdr": "true када је препознат HDR (не DV)",
  "settings.refReleaseIsRemux": "true за потпуни ремукс (без транскодирања)",
  "settings.refReleaseIsBdDisk": "true за Blu-ray диск као извор",
  "settings.refReleaseStereoscopy":
    "Приказ који тврди име издања; null значи непознато",
  "settings.refSectionStereoscopy": "— Стереоскопски приказ",
  "settings.refStereoPresentation":
    "two_d, three_d или mixed_2d_3d; ово су тврдње из имена, а не проверена својства тока",
  "settings.refStereoLayout":
    "side_by_side, top_bottom, frame_sequential, row_interleaved, column_interleaved, checkerboard или anaglyph; null када није наведено, када је противречно или мешано",
  "settings.refStereoSampling":
    "half или full за side-by-side или top/bottom; null када је непознато",
  "settings.refStereoEncoding":
    "mvc када је изричито потврђено 3D ознаком; null када је непознато",
  "settings.refReleaseStereoscopyTokens":
    "Канонски стерео токени: stereo:two_d, stereo:three_d, stereo:mixed_2d_3d, stereo:has_3d, stereo:layout:<layout>, stereo:sampling:half/full, stereo:encoding:mvc и stereo:<field>_conflict. Празно значи непознато. Сирови normalized_tokens задржавају своје изворно значење.",
  "settings.refReleaseRevision":
    "Бројчана ревизија издања: 0 за оригинал, 1 за PROPER/REPACK/RERIP, 2 за REPACK2 и тако даље",
  "settings.refReleaseIsProper": "true када је издање означено као Proper",
  "settings.refReleaseIsRepack": "true када је издање означено као Repack",
  "settings.refReleaseIsAiEnhanced":
    "true када је парсер препознао ознаку кодирања побољшаног AI-јем",
  "settings.refReleaseIsHardcodedSubs":
    "true када су у имену издања препознати уграђени титлови",
  "settings.refReleaseIsPasswordProtected":
    "true када је оглас индексера означио издање као заштићено лозинком. Чињеница из огласа индексера замрзнута када је издање узето; null када индексер није навео, и null за датотеке које су скениране, усвојене или увезене пре него што су се чували снимци огласа",
  "settings.refReleaseIsHdr10Plus":
    "true када је HDR10+ препознат из метаподатака издања",
  "settings.refReleaseIsHlg":
    "true када је HLG препознат из метаподатака издања",
  "settings.refReleaseIs10Bit":
    "true када је 10-битни видео препознат из метаподатака издања",
  "settings.refReleaseIsUncensored":
    "true када је издање означено као нецензурисано",
  "settings.refReleaseIsDubsOnly":
    "true када је издање означено као само синхронизовано",
  "settings.refReleaseHasReleaseGroup":
    "true када је рашчлањена непразна група издања",
  "settings.refReleaseIsObfuscated": "true када име издања изгледа замагљено",
  "settings.refReleaseIsRetagged":
    "true када име издања изгледа поново означено или поново објављено",
  "settings.refReleaseStreamingService":
    "Препозната ознака стриминг сервиса, ако постоји",
  "settings.refReleaseEdition":
    "Ознака верзије као што су extended, IMAX или criterion",
  "settings.refReleaseAnimeVersion":
    "Број верзије анимеа као што су v2 или v3, када постоји",
  "settings.refReleaseEpisodeReleaseType":
    "Врста паковања епизода као што су single_episode, multi_episode, season_pack или unknown",
  "settings.refReleaseIsSeasonPack":
    "true када изгледа да издање садржи потпун или делимичан пакет сезоне",
  "settings.refReleaseIsMultiEpisode":
    "true када изгледа да издање садржи више епизода",
  "settings.refReleaseGroup": "Група издања или име отпремаоца",
  "settings.refReleaseYear": "Година изласка",
  "settings.refReleaseParseConf":
    "Оцена поузданости рашчлањивања (од 0.0 до 1.0)",
  "settings.refReleaseSizeBytes":
    "Величина датотеке у бајтовима (за претварање користите scryer.size_gib())",
  "settings.refReleaseAgeDays":
    "Цели дани од времена објаве на индексеру до тренутка када је издање узето. Чињеница из огласа индексера замрзнута при узимању: старост при узимању, која се касније не мења. Издању које још није узето старост се рачуна до сада. null када време објаве није познато, и null за датотеке које су скениране, усвојене или увезене пре него што су се чували снимци огласа",
  "settings.refReleaseThumbsUp":
    "Гласови „свиђа ми се“ на индексеру. Чињеница из огласа индексера замрзнута када је издање узето; null када индексер није пријавио гласове, и null за датотеке које су скениране, усвојене или увезене пре него што су се чували снимци огласа",
  "settings.refReleaseThumbsDown":
    "Гласови „не свиђа ми се“ на индексеру. Чињеница из огласа индексера замрзнута када је издање узето; null када индексер није пријавио гласове, и null за датотеке које су скениране, усвојене или увезене пре него што су се чували снимци огласа",
  "settings.refReleaseExtra":
    "Атрибути огласа специфични за индексер (обичне вредности и листе вредности), доступни као input.release.extra.<key>. Чињенице из огласа индексера замрзнуте када је издање узето; празан објекат за датотеке које су скениране, усвојене или увезене пре него што су се чували снимци огласа, па је свако input.release.extra.<key> недефинисано (не null) и поређење као што је == null се не подудара",
  "settings.refReleaseProtocol":
    "Протокол преузимања: usenet, torrent или http; null када је непознат. Замрзава се из огласа за увоз и касније поновно бодовање. Старије датотеке остају непознате осим ако је њихов оглас задржао метаподатке о протоколу.",
  "settings.ruleTestListingProtocol": "Протокол преузимања",
  "settings.ruleTestModeLabel": "Шта тестирати",
  "settings.ruleTestModeRelease": "Име издања",
  "settings.ruleTestModeStoredFile": "Тестирај сачувану датотеку",
  "settings.ruleTestStoredFile": "Сачувана датотека",
  "settings.ruleTestStoredFileHelp":
    "Бодује се према сопственој величини датотеке и чињеницама из огласа индексера замрзнутим када је узета.",
  "settings.ruleTestStoredFileSelectTitle":
    "Прво изаберите наслов из библиотеке",
  "settings.ruleTestStoredFileLoading": "Учитавање датотека…",
  "settings.ruleTestStoredFilePlaceholder": "Изаберите датотеку",
  "settings.ruleTestStoredFileNone": "Нема датотека за овај наслов или епизоду",
  "settings.ruleTestStoredFileFilter": "Филтрирај датотеке",
  "settings.ruleTestStoredFileLoadFailed":
    "Датотеке овог наслова не могу да се учитају.",
  "settings.ruleTestListingFacts": "Чињенице из огласа",
  "settings.ruleTestListingFactsHelp":
    "Опционе чињенице из огласа индексера. Све што остане празно правилима је непознато (null). Старост издања рачуна се од времена објаве до сада.",
  "settings.ruleTestListingPublishedAt": "Објављено",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31, 2024-01-31T12:00:00Z или Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "Свиђа ми се",
  "settings.ruleTestListingThumbsDown": "Не свиђа ми се",
  "settings.ruleTestListingPasswordProtected": "Заштићено лозинком",
  "settings.ruleTestListingUnknown": "Непознато",
  "settings.ruleTestListingYes": "Да",
  "settings.ruleTestListingNo": "Не",
  "settings.ruleTestListingIndexerLanguages":
    "Језици индексера (одвојени зарезом)",
  "settings.ruleTestListingExtra": "Додатни атрибути (JSON објекат)",
  "settings.ruleTestListingPublishedAtInvalid":
    "Време објаве мора бити датум (2024-01-31), RFC 3339 време са секундама и зоном (2024-01-31T12:00:00Z) или RFC 2822 датум (Wed, 31 Jan 2024 12:00:00 +0000).",
  "settings.ruleTestListingVotesInvalid":
    "Гласови морају бити цели бројеви, нула или више.",
  "settings.ruleTestListingExtraInvalid":
    "Додатни атрибути морају бити JSON објекат.",
  "settings.ruleTestResultRelease": "Бодовано издање",
  "settings.ruleTestResultListingUnknown":
    "Чињенице из огласа су непознате: ова датотека је скенирана, усвојена или увезена пре него што су се чували снимци огласа, па је свака чињеница из огласа правилима null.",
  "settings.ruleTestResultAgeDays": "Старост (дана)",
  "settings.ruleTestResultAgeAtGrab": "{{days}} при узимању",
  "settings.ruleTestResultCapturedAt": "Забележено",
  "settings.refSectionProfile": "— Конфигурација активног профила квалитета",
  "settings.refProfileId": "Јединствени идентификатор профила",
  "settings.refProfileName": "Приказни назив профила",
  "settings.refProfileMain":
    "Да ли је ово главни профил квалитета наслова; false за додати профил квалитета",
  "settings.refProfileQualityTiers":
    "Уређена листа прихватљивих нивоа квалитета",
  "settings.refProfileArchivalQuality":
    "Највиши ниво квалитета који се сматра архивским",
  "settings.refProfileAllowUnknown":
    "Да ли се прихватају непрепознати квалитети",
  "settings.refProfileSourceAllow":
    "Дозвољени извори (празно значи да су сви дозвољени)",
  "settings.refProfileSourceBlock": "Блокирани извори",
  "settings.refProfileVCodecAllow":
    "Дозвољени видео кодеци (празно значи да су сви дозвољени)",
  "settings.refProfileVCodecBlock": "Блокирани видео кодеци",
  "settings.refProfileACodecAllow":
    "Дозвољени аудио кодеци (празно значи да су сви дозвољени)",
  "settings.refProfileACodecBlock": "Блокирани аудио кодеци",
  "settings.refProfileAtmosPreferred":
    "Профил даје предност Dolby Atmos-у када је доступан",
  "settings.refProfileDVAllowed": "Dolby Vision издања се прихватају",
  "settings.refProfileHdrAllowed": "HDR издања се прихватају",
  "settings.refProfilePreferRemux":
    "Профил даје предност потпуним ремукс издањима",
  "settings.refProfileAllowBdDisk": "Blu-ray дискови као извор се прихватају",
  "settings.refProfileAllowUpgrades":
    "Дозвољена је надоградња постојећих датотека",
  "settings.refProfilePreferDualAudio":
    "Профил даје предност dual-audio издањима",
  "settings.refProfileRequiredLangs":
    "Обавезни језици звука (ISO 639-3 кодови)",
  "settings.refProfileScoringPersona":
    "Разрешена персона: balanced, audiophile, efficient или compatible",
  "settings.refProfileScoringOverrides":
    "Изричити избори профила; null оставља подразумевану вредност персоне непромењеном",
  "settings.refSectionScoringOverrides": "— Надјачавања бодовања",
  "settings.refOverrideX265":
    "Дозволи HEVC испод 4K; null наслеђује подразумевану вредност персоне",
  "settings.refOverrideDolbyVision":
    "Одбаци Dolby Vision без резервног слоја; null наслеђује подразумевану вредност персоне",
  "settings.refOverrideCompact":
    "Дај предност компактним кодирањима; null наслеђује подразумевану вредност персоне",
  "settings.refOverrideLossless":
    "Дај предност звуку без губитака; null наслеђује подразумевану вредност персоне",
  "settings.refOverrideUpscaled":
    "Казни увећана издања; null наслеђује подразумевану вредност персоне",
  "settings.refCtxCoverageTotalRuntime":
    "Укупно трајање у минутима за обухват издања, када је познато",
  "settings.refCtxCoverageMemberRuntime":
    "Трајање једног обухваћеног члана у минутима, када је познато",
  "settings.refCtxCoverageMemberCount":
    "Број обухваћених чланова, када је познат",
  "settings.refSectionContext": "— Контекст наслова и претраге",
  "settings.refCtxTitleId":
    "Интерни Scryer ID наслова када је конкретан наслов већ познат",
  "settings.refCtxLibraryName":
    "Разрешено име библиотеке када је процена ограничена на одређену библиотеку",
  "settings.refCtxMediaType":
    "Врста медија која се процењује, обично movie, series или anime",
  "settings.refCtxCategory":
    "Наговештај категорије који се користи за бодовање и процену правила",
  "settings.refCtxOriginalLanguage":
    "Нормализовани изворни језик наслова, када га метаподаци дају",
  "settings.refCtxOriginalCountry":
    "Нормализована изворна земља наслова, када је метаподаци дају",
  "settings.refCtxInferredOriginalAudioLanguage":
    "Нормализовани изворни језик звука закључен за издања без ознаке",
  "settings.refCtxTags":
    "Кориснички дефинисане ознаке наслова, малим словима, из регистра ознака који администратор води у Подешавањима; резервисане scryer: ставке подешавања су искључене",
  "settings.refCtxHasExisting":
    "true када датотека већ попуњава ово место. Поставља се само при провери увоза после преузимања; увек false када се бодује резултат индексера",
  "settings.refCtxExistingScore":
    "Пуни бодови датотеке која је већ на месту, укључујући правила. Поставља се само при провери увоза после преузимања; иначе null",
  "settings.refCtxSearchMode":
    "Где се бодови користе: canonical (претрага, узимање и бодовање библиотеке) или post_download (провера увоза преузете датотеке)",
  "settings.refCtxRuntimeMin":
    "Трајање у минутима онога што се бодује; збир по епизодама за издање са више епизода или сезону",
  "settings.refCtxIsAnime": "true када је наслов категорисан као аниме",
  "settings.refCtxIsFiller": "true када је епизода означена као филер",
  "settings.refSectionBuiltinScore": "— Резултати уграђеног механизма бодовања",
  "settings.refBuiltinTotal":
    "Укупни бодови из уграђеног механизма бодовања. Када постоје основна правила, каснија правила овде виде међузбир основе, а само основно правило види 0",
  "settings.refBuiltinBlocked":
    "true када су уграђена правила блокирала ово издање",
  "settings.refBuiltinCodes":
    "Листа примењених кодова бодовања (нпр. quality_resolution_1080p). Када постоје основна правила, њихови кодови су укључени",
  "settings.refSectionFile":
    "— Метаподаци анализиране датотеке (null када се бодује резултат индексера)",
  "settings.refFileVideoCodec": "Проверени видео кодек из анализе медија",
  "settings.refFileVideoWidth": "Проверена ширина видеа у пикселима",
  "settings.refFileVideoHeight": "Проверена висина видеа у пикселима",
  "settings.refFileVideoBitrateKbps": "Проверени битски проток видеа у kbps",
  "settings.refFileVideoBitDepth": "Проверена битска дубина видеа",
  "settings.refFileVideoHdrFormat":
    "Проверени HDR формат као што су Dolby Vision, HDR10, HDR10+ или HLG",
  "settings.refFileDoviProfile": "Број Dolby Vision профила када постоји",
  "settings.refFileDoviBlCompatId":
    "Dolby Vision ID компатибилности основног слоја када постоји",
  "settings.refFileVideoFrameRate":
    "Проверена брзина кадрова као текст из анализе медија",
  "settings.refFileVideoProfile":
    "Проверени профил кодека као што су Main 10 или High",
  "settings.refFileAudioCodec": "Главни проверени аудио кодек",
  "settings.refFileAudioProfile":
    "Главни проверени аудио профил или ознака проширења, као што су LC, Dolby TrueHD + Dolby Atmos или DTS-HD MA + DTS:X IMAX",
  "settings.refFileAudioChannels": "Главни проверени број аудио канала",
  "settings.refFileAudioBitrateKbps":
    "Главни проверени битски проток звука у kbps",
  "settings.refFileAudioLanguages":
    "Сви препознати језици звука из саме датотеке",
  "settings.refFileAudioStreams":
    "Детаљи по аудио току; погледајте input.file.audio_streams[] испод",
  "settings.refFileSubtitleLanguages":
    "Сви препознати језици титлова из саме датотеке",
  "settings.refFileSubtitleCodecs":
    "Сви препознати кодеци титлова из саме датотеке",
  "settings.refFileSubtitleStreams":
    "Детаљи по току титлова; погледајте input.file.subtitle_streams[] испод",
  "settings.refFileHasMultiAudio":
    "true када у самој датотеци постоји више аудио токова",
  "settings.refFileDurationSeconds": "Проверено трајање у секундама",
  "settings.refFileNumChapters":
    "Проверени број поглавља када их контејнер излаже",
  "settings.refFileContainerFormat":
    "Проверени формат контејнера као што су matroska или mp4",
  "settings.refSectionAudioStreams": "— Угнежђене ставке аудио токова",
  "settings.refAudioStreamCodec": "Аудио кодек по току",
  "settings.refAudioStreamProfile":
    "Проверени аудио профил или ознака проширења по току",
  "settings.refAudioStreamChannels": "Број канала по току",
  "settings.refAudioStreamLanguage": "Код језика по току",
  "settings.refAudioStreamName": "Наслов аудио записа по току, ако је доступан",
  "settings.refAudioStreamBitrateKbps": "Битски проток по току у kbps",
  "settings.refSectionSubtitleStreams": "— Угнежђене ставке токова титлова",
  "settings.refSubtitleStreamCodec": "Кодек титла по току",
  "settings.refSubtitleStreamLanguage": "Код језика по току",
  "settings.refSubtitleStreamName":
    "Наслов записа титла по току, ако је доступан",
  "settings.refSubtitleStreamForced":
    "true када је ток титла означен као принудни",
  "settings.refSubtitleStreamDefault":
    "true када је ток титла означен као подразумевани",
  "settings.refSectionBuiltins": "Прилагођене Scryer функције",
  "settings.refBuiltinsIntro":
    "Ове помоћне функције доступне су у вашим Rego правилима поред основних уграђених Rego функција, regex и time. Друге групе уграђених OPA функција, као што су encoding, glob, semver, net и http, нису доступне.",
  "settings.refFnBlockScore":
    "Враћа -10000 као казну коју други бодови могу да надокнаде",
  "settings.refFnSizeGib":
    "Претвара бајтове у GiB (нпр. scryer.size_gib(input.release.size_bytes) > 50)",
  "settings.refFnLangMatches":
    'Подудара ISO 639-3 кодове са алијасима (нпр. scryer.lang_matches("jpn", "ja") је true)',
  "settings.refFnNormalizeSource":
    'Нормализује називе извора (нпр. "webdl" постаје "WEB-DL")',
  "settings.refFnNormalizeCodec":
    'Нормализује називе кодека (нпр. "h264" постаје "H.264")',
  "settings.refSectionSandbox": "Изолација и ограничења",
  "settings.refSandboxIntro":
    "Сва корисничка правила раде у изолованом Rego евалуатору са следећим ограничењима:",
  "settings.refSandboxNoIO":
    "Без приступа мрежи или систему датотека — правила не могу да шаљу HTTP захтеве, читају датотеке нити обављају било какав I/O. Стандардне уграђене OPA функције као што је http.send нису доступне.",
  "settings.refSandboxPkgIsolation":
    "Изолација пакета — свако правило аутоматски добија сопствени пакет и не може да мења друго правило. Правило које није основно може да чита излаз другог правила преко data.scryer.rules.user.<id>.",
  "settings.refSandboxReadOnly":
    "Улаз само за читање — правила могу само да читају улазни документ. Не могу да мењају стање апликације нити да чувају податке између процена.",
  "settings.refSandboxOutputRestricted":
    "Излаз ограничен на score_entry — из сваког правила издваја се само мапа score_entry. Све друге дефиниције или доделе се занемарују.",
  "settings.refSandboxIntegerOnly":
    "Промене бодова само као цели бројеви — вредности у score_entry морају бити цели бројеви у опсегу i32. Бројеви са покретним зарезом се одбацују при провери (за претварање користите round() или ceil()).",
  "settings.refSandboxValidation":
    "Провера пре чувања — правила се компајлирају и пробно покрећу над синтетичким улазом пре него што могу да се сачувају. Неважећа правила се одбацују.",
  "settings.refSandboxErrorIsolation":
    "Изолација грешака — ако једно правило откаже током извршавања, сва остала правила се нормално процењују. Током бодовања грешка се бележи и правило доприноси 0. При провери увоза после преузимања, грешка у вашем правилу задржава увоз ради прегледа.",
  "settings.refSectionOutput": "Формат излаза правила",
  "settings.refOutputIntro":
    "Правила морају да дефинишу правило score_entry које враћа мапу текстуалних кључева (кодова бодова) у целобројне вредности (промене бодова). Позитивне вредности подижу издање, негативне га кажњавају, а scryer.block_score() доприноси надокнадиву казну од -10000. Прихватљивост се одлучује после свих доприноса; обавезни захтеви профила и даље блокирају. Правила заснована на датотеци природно не раде ништа пре преузимања јер је input.file null до процене после преузимања.",
  "settings.subtitles": "Титлови",
  "settings.overlays.title": "Преклопи",
  "settings.overlays.navTemplates": "Шаблони библиотеке",
  "settings.overlays.navCollections": "Листе и колекције",
  "settings.overlays.navSync": "Подешавања синхронизације",
  "settings.overlays.loadError":
    "Подешавања преклопа нису могла да се учитају.",
  "settings.overlays.saveError": "Измена није могла да се сачува.",
  "settings.overlays.revertError": "Постери нису могли да се врате.",
  "settings.overlays.validateError": "Шаблон није могао да се провери.",
  "settings.overlays.statusTitle": "Статус",
  "settings.overlays.counts":
    "Постери са преклопима у укљученим библиотекама: {{rendered}} од {{total}}.",
  "settings.overlays.failedCount": "Неуспело исцртавање: {{count}}.",
  "settings.overlays.noArtworkCount":
    "Још без слике постера за исцртавање: {{count}}.",
  "settings.overlays.rebuild": "Поново изгради сада",
  "settings.overlays.rebuildQueued":
    "Поновна изградња преклопа је покренута. Непромењени постери се прескачу.",
  "settings.overlays.passRunning":
    "Поновна изградња: проверено наслова {{processed}} од {{total}}, поново исцртано {{rendered}}.",
  "settings.overlays.passQueued": "Поновна изградња је стављена у ред.",
  "settings.overlays.pushTitle": "Медијски сервери",
  "settings.overlays.pushHelp":
    "Постер који после тога промените на серверу се не дира. Искључивање сервера враћа сваки постер без преклопа.",
  "settings.overlays.pushFor": "Шаљи постере на {{server}}",
  "settings.overlays.pushOn": "Постери ће се слати на {{server}}.",
  "settings.overlays.pushOff":
    "Постери без преклопа биће враћени на {{server}}.",
  "settings.overlays.pushCounts": "Ажурно: {{count}}",
  "settings.overlays.pushChangedCount": "Промењено тамо и остављено: {{count}}",
  "settings.overlays.pushFailedCount": "Неуспело: {{count}}",
  "settings.overlays.pushItemSeasons": "Постери сезона:",
  "settings.overlays.pushItemEpisodes": "Картице наслова епизода:",
  "settings.overlays.pushItemBadged": "Приказује Scryer слику: {{count}}",
  "settings.overlays.pushItemUnsupported": "Сервер не подржава: {{count}}",
  "settings.overlays.pushItemSkipped": "Прескочено: {{count}}",
  "settings.overlays.pushUnavailable":
    "Недоступно: веза је искључена или нема акредитив.",
  "settings.overlays.pushSilo": "Silo",
  "settings.overlays.pushNoServers":
    "Још нема веза са медијским серверима. Додајте једну у Медијским серверима.",
  "settings.overlays.pushLoadError":
    "Медијски сервери нису могли да се учитају.",
  "settings.overlays.refusal.unavailable":
    "Преклопи нису доступни на овом серверу.",
  "settings.overlays.refusal.reconcileIntervalTooShort":
    "Размак између потпуних провера мора бити најмање 15 минута.",
  "settings.overlays.refusal.templateNameEmpty": "Дајте шаблону име.",
  "settings.overlays.refusal.previewFacetUnknown":
    "Постери за преглед долазе из библиотека филмова, серија или анимеа.",
  "settings.overlays.refusal.pushProviderUnsupported":
    "Постери не могу да се шаљу на ову врсту сервера.",
  "settings.overlays.refusal.pushFormatUnsupported":
    "Сервер не прима постере у овом формату слике.",
  "settings.overlays.refusal.pushImageTooLarge":
    "Постер је и после смањења остао превелик за слање.",
  "settings.overlays.refusal.plexCollectionsUnavailable":
    "Plex колекције нису доступне на овом серверу.",
  "settings.overlays.refusal.collectionListNotPublic":
    "Само јавне листе могу да се прикажу у Plex-у као колекције.",
  "settings.overlays.refusal.collectionNotShown":
    "Прво прикажите ову листу у Plex-у као колекцију.",
  "settings.overlays.refusal.collectionProviderNotShown":
    "Ниједна листа овог добављача није приказана у Plex-у.",
  "settings.overlays.refusal.collectionColourInvalid":
    "Користите боју записану као #rrggbb.",
  "settings.overlays.refusal.collectionTextTooLong":
    "Натпис може имати највише 60 знакова.",
  "settings.overlays.refusal.collectionLogoTooLarge":
    "Лого може бити највише 2 MB.",
  "settings.overlays.refusal.collectionLogoUnsupported":
    "Логои могу бити PNG, JPEG или WebP слике.",
  "settings.overlays.refusal.collectionLogoSourceUnknown":
    "Лого мора да потиче од добављача, из отпремања или да се изостави.",
  "settings.overlays.refusal.episodeFacetUnsupported":
    "Преклопи епизода постоје само за библиотеке серија и анимеа.",
  "settings.overlays.refusal.episodeStillFetchFailed":
    "Кадар епизоде није могао да се преузме. Покушаће се поново касније.",
  "settings.overlays.revertAll": "Врати све на оригинале",
  "settings.overlays.revertConfirmTitle": "Вратити сваки постер?",
  "settings.overlays.revertConfirm":
    "Преклопи се искључују у свакој библиотеци и сваки постер се поново служи из оригинала. Исцртани преклопи се уклањају; оригинали се чувају.",
  "settings.overlays.reverted": "Постери враћени на оригинале: {{count}}.",
  "settings.overlays.librariesTitle": "Библиотеке",
  "settings.overlays.library": "Библиотека",
  "settings.overlays.template": "Шаблон",
  "settings.overlays.enabled": "Укључено",
  "settings.overlays.enableFor": "Преклопи постера за {{library}}",
  "settings.overlays.episodes": "Епизоде",
  "settings.overlays.episodesFor": "Преклопи епизода за {{library}}",
  "settings.overlays.enablePostersTitle": "Укључити преклопе постера?",
  "settings.overlays.enablePostersConfirm":
    "Scryer чува исцртан постер за сваки наслов у {{library}} у својој фасцикли са подацима. Проверите да има довољно простора.",
  "settings.overlays.enableEpisodesTitle": "Укључити преклопе епизода?",
  "settings.overlays.enableEpisodesConfirm":
    "Scryer чува сопствену слику за сваку епизоду са датотеком у {{library}} у својој фасцикли са подацима, што може заузети доста простора на диску. Scryer замењује слике епизода на медијском серверу сопственом копијом кадра епизоде из извора. Ако ово касније искључите, враћа се обичан кадар, а не прилагођена картица наслова која је ту била раније.",
  "settings.overlays.diskEstimatePosters":
    "Процењени простор на диску: {{size}} (наслова: {{count}}).",
  "settings.overlays.diskEstimateEpisodes":
    "Процењени простор на диску: {{size}} (епизода са датотеком: {{count}}).",
  "settings.overlays.diskEstimateLoading": "Процена простора на диску…",
  "settings.overlays.diskEstimateError":
    "Простор на диску није могао да се процени.",
  "settings.overlays.episodeStillsTitle": "Кадрови епизода",
  "settings.overlays.episodeStillsFailed":
    "Неуспело преузимање: {{count}}. Најчешће: {{reason}}",
  "settings.overlays.episodeStillsNoFailures": "Нема неуспелих преузимања.",
  "settings.overlays.episodeStillsCount": "Преброј епизоде",
  "settings.overlays.episodeStillsCounting": "Бројање…",
  "settings.overlays.episodeStillsCounts":
    "Епизоде са датотеком: {{withFile}}. Сачувани кадрови: {{ready}}. На чекању: {{pending}}.",
  "settings.overlays.episodeStillsLoadError":
    "Напредак кадрова епизода није могао да се учита.",
  "settings.overlays.episodeStillsCountError":
    "Епизоде нису могле да се преброје.",
  "settings.overlays.turnOn": "Укључи",
  "settings.overlays.builtinTemplate": "Уграђени",
  "settings.overlays.countdownTitle": "Одбројавање до брисања",
  "settings.overlays.builtinCountdown": "Одбројавање уграђеног шаблона",
  "settings.overlays.builtinCountdownHelp":
    "Сопствени шаблони постера бирају своје. Картице наслова епизода задржавају уграђену значку у једном реду.",
  "settings.overlays.templateCountdownHelp":
    "Приказује се на насловима које правило животног циклуса ускоро брише, осим ако шаблон сам не приказује поље животног циклуса.",
  "settings.overlays.countdownStyle.cornerRibbon": "Трака у углу, горе десно",
  "settings.overlays.countdownStyle.cornerRibbonLeft":
    "Трака у углу, горе лево",
  "settings.overlays.countdownStyle.flag": "Заставица",
  "settings.overlays.countdownStyle.bookmark": "Обележивач",
  "settings.overlays.countdownStyle.badge": "Значка",
  "settings.overlays.renderingTitle": "Исцртавање",
  "settings.overlays.reconcileHours": "Сигурносна провера (сати)",
  "settings.overlays.reconcileHelp":
    "Провере се покрећу само ноћу, између 3 и 9 ујутру.",
  "settings.overlays.settingsSaved": "Подешавања преклопа су сачувана.",
  "settings.overlays.settingsInvalid": "Унесите број за оба подешавања.",
  "settings.overlays.templatesTitle": "Шаблони",
  "settings.overlays.newTemplate": "Нови шаблон",
  "settings.overlays.noTemplates":
    "Нема прилагођених шаблона. Библиотеке користе уграђени шаблон.",
  "settings.overlays.templateName": "Име",
  "settings.overlays.templateNameRequired": "Дајте шаблону име.",
  "settings.overlays.templateSvg": "SVG",
  "settings.overlays.templateFormatVersion":
    "Верзија формата шаблона {{version}}",
  "settings.overlays.templateFieldsTitle": "Поља",
  "settings.overlays.validate": "Провери шаблон",
  "settings.overlays.addBadge": "Додај значку",
  "settings.overlays.badges": "Значке",
  "settings.overlays.noBadges": "Још нема значки. Додајте једну изнад.",
  "settings.overlays.removeBadge": "Уклони значку",
  "settings.overlays.badgeKindResolution": "Резолуција",
  "settings.overlays.badgeKindHdr": "HDR",
  "settings.overlays.badgeKindAudio": "Звук",
  "settings.overlays.badgeKindEdition": "Верзија",
  "settings.overlays.badgeKindStatus": "Статус серије",
  "settings.overlays.badgeKindRatings": "Оцене",
  "settings.overlays.ratingSources": "Извори",
  "settings.overlays.ratingSourcesNone": "Изаберите изворе",
  "settings.overlays.ratingsHelp":
    "Плочице извора од којих наслов нема оцену изостављају се, а остале се примичу.",
  "settings.overlays.ratingLayout": "Лого",
  "settings.overlays.ratingLayoutAbove": "Изнад оцене",
  "settings.overlays.ratingLayoutBeside": "Поред оцене",
  "settings.overlays.stackDirection": "Слагање",
  "settings.overlays.stackDown": "Надоле",
  "settings.overlays.stackUp": "Нагоре",
  "settings.overlays.stackRight": "Удесно",
  "settings.overlays.stackLeft": "Улево",
  "settings.overlays.stackGap": "Размак",
  "settings.overlays.textFit": "Уклапање текста",
  "settings.overlays.textFitOff": "Фиксна величина",
  "settings.overlays.textFitShrink": "Смањи да стане",
  "settings.overlays.textFitWrap": "Преломи, највише редова: {{lines}}",
  "settings.overlays.formatLogos": "Прикажи логое формата",
  "settings.overlays.badgeKindCodec": "Видео кодек",
  "settings.overlays.badgeKindSource": "Извор",
  "settings.overlays.badgeKindCountdown": "Одбројавање до брисања",
  "settings.overlays.countdownToday": "Одлази данас",
  "settings.overlays.countdownTomorrow": "Одлази сутра",
  "settings.overlays.countdownInDays": "Одлази за {{count}} дана",
  "settings.overlays.countdownInDays.one": "Одлази за {{count}} дан",
  "settings.overlays.countdownInDays.few": "Одлази за {{count}} дана",
  "settings.overlays.previewOn": "Преглед на постеру из",
  "settings.overlays.previewOnEpisodes": "Преглед на епизоди из",
  "settings.overlays.previewEpisodePlaceholder":
    "Приказано на привременој слици. Још није сачувана ниједна слика епизоде из ваше библиотеке.",
  "settings.overlays.episodeTemplatesTitle": "Шаблони епизода",
  "settings.overlays.newEpisodeTemplate": "Нови шаблон епизоде",
  "settings.overlays.noEpisodeTemplates":
    "Нема прилагођених шаблона епизода. Библиотеке користе уграђени шаблон епизоде.",
  "settings.overlays.episodeTemplate": "Шаблон епизоде",
  "settings.overlays.episodeTemplateFor": "Шаблон епизоде за {{library}}",
  "settings.overlays.duplicateTemplate": "Дуплирај",
  "settings.overlays.templateCopyName": "{{name}} (копија)",
  "settings.overlays.deleteEpisodeTemplateConfirm":
    "Библиотеке које користе „{{name}}“ прелазе на уграђени шаблон епизоде и њихове слике епизода се поново исцртавају.",
  "settings.overlays.refusal.templateShapeMismatch":
    "Овај шаблон је за други облик слике. Користите шаблон постера за постере и шаблон епизоде за епизоде.",
  "settings.overlays.previewOnMovies": "Филмови",
  "settings.overlays.previewOnSeries": "Серије",
  "settings.overlays.previewOnAnime": "Аниме",
  "settings.overlays.previewShuffle": "Насумично",
  "settings.overlays.previewLibraryPosterTitle":
    "Приказано на наслову {{title}} из ваше библиотеке.",
  "settings.overlays.previewCatalogPosterTitle":
    "Приказано преко малог постера наслова {{title}} из библиотеке; право исцртавање користи постер пуне величине.",
  "settings.overlays.badgeKindCustom": "Текст",
  "settings.overlays.badgeText": "Текст",
  "settings.overlays.badgeTextHelp":
    "Фиксни текст и чувари места за поља, на пример {{example}}.",
  "settings.overlays.showWhen": "Прикажи када",
  "settings.overlays.hideWhen": "Сакриј када",
  "settings.overlays.conditionHelp":
    "Значка се приказује за вредности штиклиране под „Прикажи када“, осим оних штиклираних под „Сакриј када“.",
  "settings.overlays.conditionTextOnly":
    "Ови услови користе синтаксу коју падајући менији не могу да прикажу, па се уређују као текст: поље (има вредност), field=a|b или field!=a|b, са ; између клаузула.",
  "settings.overlays.conditionField": "Прикажи за",
  "settings.overlays.conditionFieldNone": "Увек (без услова)",
  "settings.overlays.conditionAll": "Све",
  "settings.overlays.conditionNever": "Никада",
  "settings.overlays.editionValuesHelp":
    "Називи верзија, одвојени зарезима, на пример Director's Cut, Extended. Оставите „Прикажи када“ празно да се приказује за сваку верзију. Сакривање има предност.",
  "settings.overlays.positionX": "X",
  "settings.overlays.positionY": "Y",
  "settings.overlays.width": "Ширина",
  "settings.overlays.height": "Висина",
  "settings.overlays.fontSize": "Величина фонта",
  "settings.overlays.letterSpacing": "Размак између слова",
  "settings.overlays.cornerRadius": "Заобљеност углова",
  "settings.overlays.backgroundOpacity": "Непрозирност позадине (%)",
  "settings.overlays.textColor": "Боја текста",
  "settings.overlays.backgroundColor": "Боја позадине",
  "settings.overlays.textAlign": "Поравнање текста",
  "settings.overlays.alignLeft": "Лево",
  "settings.overlays.alignCenter": "Центар",
  "settings.overlays.alignRight": "Десно",
  "settings.overlays.editAsSvg": "Уреди као SVG",
  "settings.overlays.unsupportedTemplate":
    "Овај шаблон користи SVG који визуелни уређивач не може да прикаже, па може да се уређује само као SVG испод.",
  "settings.overlays.resetToBuiltin": "Почни поново од уграђеног шаблона",
  "settings.overlays.preview": "Преглед",
  "settings.overlays.previewRendering": "Исцртавање прегледа",
  "settings.overlays.previewLibraryPoster":
    "Приказано на постеру из ваше библиотеке.",
  "settings.overlays.previewPlaceholder":
    "Приказано на привременој слици: још нема исцртаног постера из ове врсте библиотеке.",
  "settings.overlays.previewError": "Преглед није могао да се исцрта.",
  "settings.overlays.sampleTitle": "Вредности за преглед",
  "settings.overlays.sampleChannels": "Канали",
  "settings.overlays.sampleNone": "Ништа",
  "settings.overlays.sampleShowCountdown": "Прикажи одбројавање до брисања",
  "settings.overlays.sampleEditionDefault": "Director's Cut",
  "settings.overlays.templateValid": "Шаблон је исправан.",
  "settings.overlays.deleteTemplateTitle": "Обрисати шаблон?",
  "settings.overlays.deleteTemplateConfirm":
    "Библиотеке које користе „{{name}}“ прелазе на уграђени шаблон и њихови постери се поново граде.",
  "settings.subtitlesDescription":
    "Подесите језике титлова, прагове подударања, понашање синхронизације и везе са добављачима.",
  "settings.existingSubtitleProviders": "Подешени добављачи титлова",
  "settings.subtitleProviderType": "Добављач",
  "settings.subtitleProviderStatus": "Статус",
  "settings.subtitleProviderFacets": "Врсте садржаја",
  "settings.subtitleProviderFacetsHelp":
    "Scryer претражује овог добављача само за изабране врсте садржаја. Препоруке додатка постављају ове подразумеване вредности, али не ограничавају ваш избор.",
  "settings.subtitleProviderEmpty": "Још нема подешених добављача титлова.",
  "settings.subtitleProviderCreate": "Додај добављача титлова",
  "settings.subtitleProviderCreateNew": "Направи новог добављача титлова",
  "settings.subtitleProviderEdit": "Уреди добављача титлова",
  "settings.subtitleProviderConfirmDiscardTitle":
    "Одбацити тренутне измене добављача титлова?",
  "settings.subtitleProviderConfirmDiscardDescription":
    "Тренутне измене добављача титлова биће изгубљене.",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "Добављач титлова је направљен.",
  "settings.subtitleProviderUpdated": "Добављач титлова је ажуриран.",
  "settings.subtitleProviderDeleted": "{{name}} је обрисан.",
  "settings.subtitleProviderNoActivity": "Још нема активности",
  "settings.subtitleProviderDisabledUntil": "Искључен до {{time}}",
  "settings.subtitleProviderLastError": "Последња грешка {{time}}",
  "settings.subtitleProviderUnknownType":
    "Овај тип добављача је инсталиран, али његова шема поља још није доступна.",
  "settings.subtitleProviderSecretStored":
    "Сачувана вредност се задржава ако се не замени",
  "settings.sub.languages": "Језици титлова",
  "settings.sub.languagePickerAriaLabel": "Изаберите језике титлова",
  "settings.sub.languagePickerSelect": "Изаберите језике...",
  "settings.sub.languagePickerSearch": "Претражи језике...",
  "settings.sub.languagePickerEmpty": "Нису пронађени језици",
  "settings.sub.languagePickerRemove": "Уклони {{language}}",
  "settings.sub.hiPreference": "За особе оштећеног слуха",
  "settings.sub.forcedOnly": "Само принудни титлови",
  "settings.sub.minScoreSeries": "Најмањи проценат подударања за серије",
  "settings.sub.minScoreMovie": "Најмањи проценат подударања за филмове",
  "settings.sub.minScoreHelp":
    "Титлови испод овог процента подударања се прескачу. Серијама је потребан виши праг јер подударање на нивоу епизоде мора бити тачно.",
  "settings.sub.searchInterval": "Интервал претраге (сати)",
  "settings.sub.autoDownload": "Аутоматски преузми при увозу",
  "settings.sub.excludeAi": "Искључи титлове преведене AI-јем",
  "settings.sub.excludeMachine": "Искључи машински преведене титлове",
  "settings.sub.syncEnabled": "Аутоматски исправи тајминг титлова",
  "settings.sub.syncEnabledHelp":
    "Користи анализу звука да исправи одступање тајминга у преузетим титловима.",
  "settings.sub.syncThresholdSeries":
    "Аутоматски исправи на овом проценту или испод (серије)",
  "settings.sub.syncThresholdMovie":
    "Аутоматски исправи на овом проценту или испод (филмови)",
  "settings.sub.syncThresholdHelp":
    "Титлови са ниским бодовима чешће имају проблеме са тајмингом. За титлове изнад овог процента подударања претпоставља се да су добро усклађени.",
  "settings.sub.syncMaxOffset": "Највећа исправка (секунде)",
  "settings.sub.syncMaxOffsetHelp":
    "Промене тајминга веће од ове вредности се прескачу, да се не би оштетио титл који је вероватно већ довољно близу.",
  "settings.sub.syncPluginRequiredTitle":
    "Потребна је побољшана синхронизација титлова",
  "settings.sub.syncPluginRequiredDescription":
    "Инсталирајте {{plugin}} да откључате подешавања аутоматске исправке тајминга.",
  "settings.sub.syncPluginLoadingCatalog": "Провера каталога додатака...",
  "settings.sub.syncPluginInstall": "Инсталирај додатак",
  "settings.sub.syncPluginInstalling": "Инсталирање...",
  "settings.sub.syncPluginUnavailable":
    "Enhanced Subtitle Sync није доступан у каталогу додатака.",
  "settings.sub.syncPluginBlocked":
    "Enhanced Subtitle Sync не може да се инсталира: {{reason}}",
  "settings.sub.syncPluginDisabled":
    "Enhanced Subtitle Sync је инсталиран, али искључен. Укључите га у Додацима да бисте користили исправку тајминга.",
  "settings.sub.syncPluginInstalled": "{{plugin}} је инсталиран",
  "settings.sub.syncPluginLoadFailed":
    "Каталог додатака није могао да се учита.",
  "settings.sub.syncPluginInstallFailed":
    "{{plugin}} није могао да се инсталира: {{error}}",
  "settings.postProcessing": "Накнадна обрада",
  "settings.pp.title": "Скрипте накнадне обраде",
  "settings.pp.description":
    "Скрипте се покрећу аутоматски после увоза медија. Блокирајуће скрипте се извршавају редом приоритета. Скрипте типа „покрени и заборави“ раде паралелно без одлагања увоза.",
  "settings.pp.noScripts": "Нема подешених скрипти накнадне обраде.",
  "settings.pp.name": "Име скрипте",
  "settings.pp.namePlaceholder": "нпр. Обавести Plex",
  "settings.pp.descriptionLabel": "Опис",
  "settings.pp.descriptionPlaceholder": "Шта ова скрипта ради?",
  "settings.pp.scriptType": "Тип скрипте",
  "settings.pp.filePath": "Путања датотеке",
  "settings.pp.filePathHelp":
    "Апсолутна путања до извршне скрипте на серверу. Аргументи, преусмеравање и проширење љуске се не примењују.",
  "settings.pp.blocking": "Блокирајућа",
  "settings.pp.fireAndForget": "Покрени и заборави",
  "settings.pp.executionMode": "Режим извршавања",
  "settings.pp.timeout": "Временско ограничење (секунде)",
  "settings.pp.timeoutLabel": "Временско ограничење",
  "settings.pp.priority": "Приоритет",
  "settings.pp.priorityHelp": "Мањи број се извршава први.",
  "settings.pp.facets": "Примењује се на",
  "settings.pp.debug": "Бележи излаз скрипте",
  "settings.pp.runHistory": "Историја покретања",
  "settings.pp.noRuns": "Још нема извршавања.",
  "settings.pp.outputNotCaptured":
    "Излаз није забележен. Укључите режим за отклањање грешака на овој скрипти да бисте видели излаз.",
  "settings.pp.envHeading": "Променљиве окружења",
  "settings.pp.envDescription":
    "Скрипте примају JSON садржај у SCRYER_METADATA, као и помоћне променљиве приказане испод. Вредности могу бити null када их Scryer нема.",
  "settings.pp.created": "Скрипта је направљена.",
  "settings.pp.updated": "Скрипта је ажурирана.",
  "settings.pp.deleted": "Скрипта је обрисана.",
  "settings.pp.toggled": "Скрипта: {{state}}.",
  "settings.pp.createNewScript": "Направи нову скрипту",
  "settings.pp.confirmDiscardTitle":
    "Одбацити тренутне измене скрипте накнадне обраде?",
  "settings.pp.confirmDiscardDescription":
    "Тренутне измене скрипте накнадне обраде биће изгубљене.",
  "settings.pp.inlineShellConfirmTitle": "Дозволити уграђену shell скрипту?",
  "settings.pp.inlineShellConfirmDescription":
    "Уграђене скрипте накнадне обраде покрећу се кроз shell сервера после увоза. Чувајте само скрипте које сте прегледали и којима верујете.",
  "settings.pp.inlineShellConfirm": "Дозволи уграђени shell",
  "settings.plugins": "Додаци",
  "settings.scripts": "Скрипте",
  "settings.pluginRuntimeMemoryEstimate":
    "Процењена употреба меморије за извршавање додатака",
  "settings.pluginsRefresh": "Освежи каталог",
  "settings.pluginAutoUpdateEnabled": "Аутоматски ажурирај закрпе додатака",
  "settings.pluginAutoUpdateEnabledHelp":
    "Када је укључено, заказано освежавање каталога додатака (или ручно покретање тог посла) ажурира званичне додатке на најновију закрпу, нпр. 1.0.1 → 1.0.2, а када постоји, инсталира и оптимизовану верзију већ инсталираног додатка. Мање и веће верзије остају у рукама администратора.",
  "settings.pluginsUpdateAll": "Ажурирај све",
  "settings.pluginsUpdatingAll": "Ажурирање свега…",
  "settings.host": "Хост",
  "settings.port": "Порт",
  "settings.baseUrl": "Основни URL",
  "settings.externalUrl": "Спољни URL",
  "settings.externalUrlHint":
    "URL видљив прегледачу, користи се за везе за репродукцију у Jellyfin-у или Emby-ју.",
  "label.watchIn": "Гледај у",
  "settings.pluginsInstalled": "Инсталирано",
  "settings.pluginsAvailable": "Доступно",
  "settings.pluginsNoInstalled": "Нема инсталираних додатака.",
  "settings.pluginsNoAvailable":
    "Ниједан додатак не одговара тренутном филтеру.",
  "settings.pluginsNoPlugins":
    "Нису пронађени додаци. Освежите каталог да проверите доступне додатке.",
  "settings.pluginAllCategories": "Све категорије",
  "settings.pluginCategoryIndexer": "Индексер",
  "settings.pluginCategoryUsenetIndexer": "Usenet индексер",
  "settings.pluginCategoryTorrentIndexer": "Торент индексер",
  "settings.pluginCategoryDownloadClient": "Клијент за преузимање",
  "settings.pluginCategoryArchiveExtractor": "Распакивање архива",
  "settings.pluginCategoryNotification": "Обавештења",
  "settings.pluginCategorySubtitleProvider": "Добављач титлова",
  "settings.pluginOfficialOnly": "Само званични",
  "settings.pluginInstall": "Инсталирај",
  "settings.pluginInstalling": "Инсталирање…",
  "settings.pluginInstallDownloading": "Преузимање",
  "settings.pluginInstallVerifying": "Провера",
  "settings.pluginInstallInstalling": "Инсталирање",
  "settings.pluginUninstall": "Деинсталирај",
  "settings.pluginRevertToBundled": "Врати на уграђени",
  "settings.pluginRevert": "Врати",
  "settings.pluginUninstallWarning":
    "Деинсталирање овог додатка трајно брише сва његова подешавања. Да бисте задржали подешавања, искључите додатак.",
  "settings.pluginRevertToBundledWarning":
    "Ово уклања преузету замену за „{{name}}“ и враћа уграђени додатак.",
  "settings.pluginBuiltin": "Уграђени",
  "settings.pluginInstalled": "Инсталиран",
  "settings.pluginOfficial": "Званични",
  "settings.pluginVerifiedCommunity": "Проверен од заједнице",
  "settings.pluginUnverified": "Непроверен",
  "settings.pluginBeta": "Бета",
  "settings.pluginDeprecated": "Застарео",
  "settings.pluginBlocked": "Блокиран",
  "settings.pluginBlockedNotRunning": "Не ради",
  "settings.pluginSource": "Извор",
  "settings.pluginDocs": "Документација",
  "settings.pluginInstallManually": "Инсталирај ручно",
  "settings.pluginManualUploadTitle": "Отпремање локалне датотеке",
  "settings.pluginManualUploadHelp":
    "Отпремите локалну верзију додатка за брзо испробавање. Scryer прихвата сирове .wasm датотеке и .wasm.zst пакете.",
  "settings.pluginManualUploadSelect": "Изаберите датотеку додатка",
  "settings.pluginManualUploadInstall": "Прегледај и инсталирај датотеку",
  "settings.pluginManualUploadNoFile": "Није изабрана датотека додатка.",
  "settings.pluginManualUploadFormats": "Прихваћени формати: .wasm и .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "Ручно отпремљени додатак мора бити .wasm или .wasm.zst датотека.",
  "settings.pluginManualUploadConfirmTitle":
    "Инсталирати локалну датотеку додатка?",
  "settings.pluginManualUploadConfirmDescription":
    "Управо ћете покренути непроверени локални код додатка унутар Scryer-а. Инсталирајте само датотеке које сте сами направили или којима изричито верујете.",
  "settings.pluginManualUploadConfirmCheckbox":
    "Разумем да ће овај додатак покретати прилагођени код са дозволама наведеним у његовом манифесту.",
  "settings.pluginManualUploadConfirmAction": "Инсталирај локални додатак",
  "settings.pluginManualRepoTitle": "Инсталирање из GitHub репозиторијума",
  "settings.pluginManualRepoHelp":
    "Инсталирајте непроверени додатак директно из GitHub репозиторијума додатака који објављује каталог у Scryer формату.",
  "settings.pluginManualRepoUrl": "GitHub репозиторијум додатка",
  "settings.pluginInspectManual": "Прегледај репозиторијум",
  "settings.pluginOverride": "Замена",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "Ажурирање: v{{version}}",
  "settings.pluginUpgrade": "Надогради на v{{version}}",
  "settings.pluginOptimizedBuildAvailable": "Доступна је оптимизована верзија",
  "settings.pluginInstallOptimizedBuild": "Инсталирај оптимизовану верзију",
  "status.pluginInstalled": "Додатак „{{name}}“ је инсталиран.",
  "status.pluginInstallAlreadyInProgress":
    "Додатак „{{name}}“ се већ инсталира или надограђује.",
  "status.pluginInstallFailedWithReason":
    "Инсталирање додатка „{{name}}“ није успело: {{reason}}",
  "status.pluginRevertedToBundled":
    "Додатак „{{name}}“ је враћен на уграђену верзију.",
  "status.pluginUninstalled": "Додатак „{{name}}“ је деинсталиран.",
  "status.pluginUpgraded": "Додатак „{{name}}“ је надограђен на v{{version}}.",
  "status.pluginsUpgradeQueued":
    "Надоградње стављене у ред за додатке: {{count}}.",
  "status.pluginAutoUpdateSettingsSaved":
    "Подешавање аутоматског ажурирања додатака је сачувано.",
  "status.pluginToggled": "Додатак „{{name}}“: {{state}}.",
  "status.catalogRefreshed": "Каталог додатака је освежен.",
  "form.indexerNamePlaceholder": "Мој Newznab индексер",
  "form.indexerRateLimitSeconds": "Најмање секунди између упита",
  "form.indexerRateLimitSecondsPlaceholder": "Без одлагања",
  "form.indexerRateLimitSecondsInvalid":
    "Најмањи број секунди између упита мора бити цео број, или празно за рад без одлагања.",
  "form.indexerMaxQueriesPerMinute": "Највише упита у минуту",
  "form.indexerMaxQueriesPerMinutePlaceholder": "Без ограничења",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "Највећи број упита у минуту мора бити цео број, најмање 1, или празно за рад без ограничења.",
  "form.indexerMaxRequestsPerMonth": "Највише захтева месечно",
  "form.indexerMaxGrabsPerMonth": "Највише узимања месечно",
  "form.indexerMonthlyLimitPlaceholder": "Без ограничења",
  "form.indexerMonthlyLimitHelp":
    "Броји само саобраћај који види ова Scryer инстанца. Узимање се резервише пре преузимања издања и остаје урачунато ако му је исход несигуран. Ограничења се ресетују у 00:00 UTC првог дана сваког месеца.",
  "form.indexerMaxRequestsPerMonthInvalid":
    "Највећи број захтева месечно мора бити цео број, најмање 1, или празно за рад без ограничења.",
  "form.indexerMaxGrabsPerMonthInvalid":
    "Највећи број узимања месечно мора бити цео број, најмање 1, или празно за рад без ограничења.",
  "form.providerTypePlaceholder": "Тип добављача",
  "form.subtitleProviderValidation": "Име и тип добављача су обавезни.",
  "form.subtitleProviderFacetsRequired":
    "Изаберите бар једну врсту садржаја. Scryer никада не претражује добављача који је нема.",
  "form.apiKeyInputPlaceholder": "api кључ",
  "form.apiKeyStoredPlaceholder": "сачувано (оставите празно да задржите)",
  "form.usernamePlaceholder": "корисничко име",
  "form.passwordPlaceholder": "лозинка",
  "form.newPasswordPlaceholder": "нова лозинка",
  "form.indexerValidation": "Име, тип добављача и основни URL су обавезни.",
  "qualityProfile.noProfilesFound": "Нису пронађени профили.",
  "qualityProfile.createNewProfile": "Направи нови профил квалитета",
  "qualityProfile.editProfile": "Уреди профил квалитета",
  "qualityProfile.confirmDiscardTitle":
    "Одбацити тренутне измене профила квалитета?",
  "qualityProfile.confirmDiscardDescription":
    "Тренутне измене профила квалитета биће изгубљене.",
  "qualityProfile.profileNameLabel": "Име профила",
  "qualityProfile.qualityTiersAndArchival":
    "Нивои квалитета и архивски квалитет",
  "qualityProfile.qualityPreference": "Редослед квалитета",
  "qualityProfile.qualityPreferenceHelp":
    "Најпожељнији први. Издања се пореде по овом редоследу у кораку нивоа квалитета у редоследу одлучивања. Нови нивои се додају као најмање пожељни.",
  "qualityProfile.moveQualityTierUp": "Помери {{value}} нагоре",
  "qualityProfile.moveQualityTierDown": "Помери {{value}} надоле",
  "qualityProfile.dragQualityTier":
    "Превуците да промените редослед: {{value}}",
  "qualityProfile.noQualityTiersSelected": "Нису изабрани нивои квалитета.",
  "qualityProfile.removeQualityTier": "Уклони ниво квалитета {{value}}",
  "qualityProfile.addQualityTier": "Додај {{value}} у избор",
  "qualityProfile.availableQualityTiers": "Доступни нивои квалитета",
  "qualityProfile.allQualityTiersSelected":
    "Изабрани су сви познати нивои квалитета.",
  "qualityProfile.archivalQuality": "Архивски квалитет",
  "qualityProfile.archivalQualityInfo":
    "Ниво квалитета који се чува дугорочно. Scryer може прво да преузме виши квалитет ако архивски квалитет још не постоји, па да га касније замени када пронађе издање архивског квалитета.",
  "qualityProfile.qualityTiers": "Нивои квалитета",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "HDR дозвољен",
  "qualityProfile.detectedHdrAllowedInfo":
    "Дозвољава издања препозната као HDR (HDR10, HLG, Dolby Vision итд.). Напомена: многа имена издања не наводе изричито HDR, па ово не гарантује да ће HDR издања бити филтрирана.",
  "qualityProfile.allowUnknownQuality": "Непознат квалитет дозвољен",
  "qualityProfile.allowUnknownQualityInfo":
    "Дозвољава издања чији квалитет правила парсера не могу да препознају. Ово може помоћи код необичних кодирања, али може пропустити мање поуздана подударања.",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "Дозвољава Dolby Vision издања. Неки екрани не могу исправно да прикажу Dolby Vision садржај, па ово можда не одговара свима.",
  "qualityProfile.preferRemux": "Предност ремуксу",
  "qualityProfile.preferRemuxInfo":
    "Ремукси су копије физичких медија у пуном квалитету. Ово је углавном корисно уз персону Аудиофил.",
  "qualityProfile.allowBdDisk": "BD диск",
  "qualityProfile.allowBdDiskInfo":
    "Дозвољава да издања у облику BD слике диска (ISO/Blu-ray диск) прођу профил.",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "Надоградње дозвољене",
  "qualityProfile.allowUpgradesInfo":
    "Дозвољава да управљане копије касније буду замењене бољим подударањем, али никада изнад изабраног архивског квалитета.",
  "qualityProfile.sourceAllowlist": "Извори",
  "qualityProfile.videoCodecAllowlist": "Видео кодеци",
  "qualityProfile.audioCodecAllowlist": "Аудио кодеци",
  "qualityProfile.sourceAllowlistInfo":
    "Дозвољава само издања која одговарају једној од изабраних вредности извора (на пример WEB-DL, HDTV).",
  "qualityProfile.sourceBlocklistDefault":
    "Подразумевано нема блокираних извора.",
  "qualityProfile.videoCodecAllowlistInfo":
    "Дозвољава само издања кодирана једним од ових видео кодека.",
  "qualityProfile.videoCodecBlocklistDefault":
    "Подразумевано нема блокираних видео кодека.",
  "qualityProfile.audioCodecAllowlistInfo":
    "Дозвољава само издања са одговарајућим аудио кодецима.",
  "qualityProfile.audioCodecBlocklistDefault":
    "Подразумевано нема блокираних аудио кодека.",
  "qualityProfile.noSelectedItems": "Ништа није изабрано.",
  "qualityProfile.aboutSection": "О: {{title}}",
  "qualityProfile.useDefaultQualityFallback":
    "Користи подразумевани резервни квалитет",
  "qualityProfile.defaultCategoryProfiles": "Подразумевани профили категорија",
  "qualityProfile.scoringAndPreferences": "Бодовање и преференције",
  "qualityProfile.scoringAndPreferencesInfo":
    "Одредите како се издања рангирају и филтрирају. Подесите персону бодовања, преференције и понашање надоградње.",
  "qualityProfile.facetPersonaUseDefault": "Користи подразумевано",
  "qualityProfile.scoringPersona": "Персона бодовања",
  "qualityProfile.scoringPersonaInfo":
    "Унапред подешене тежине бодовања које дају предност различитим особинама издања. Уравнотежено се препоручује већини корисника.",
  "qualityProfile.personaBalanced": "Уравнотежено",
  "qualityProfile.personaAudiophile": "Аудиофил",
  "qualityProfile.personaEfficient": "Ефикасно",
  "qualityProfile.personaCompatible": "Компатибилно",
  "qualityProfile.scoringOverrides": "Надјачавања бодовања",
  "qualityProfile.scoringOverridesInfo":
    "Надјачајте одређена понашања бодовања без обзира на изабрану персону. Оставите „Подразумевано“ да се користи подешавање персоне.",
  "qualityProfile.overrideAllowX265Non4k": "Дозволи x265 испод 4K",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "Дозвољава издања кодирана x265/HEVC у резолуцијама испод 4K. Неки уређаји имају потешкоћа са x265 у нижим резолуцијама.",
  "qualityProfile.overrideBlockDvNoFallback": "Блокирај DV без резервног слоја",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "Блокира Dolby Vision издања без HDR10 резервног слоја, која на екранима без DV подршке могу изгледати зелено/љубичасто.",
  "qualityProfile.overridePreferCompact": "Предност компактним кодирањима",
  "qualityProfile.overridePreferCompactInfo":
    "Награђује мања кодирања која штеде проток. Корисно при ограниченом складишту или стримовању преко споријих веза.",
  "qualityProfile.overridePreferLossless": "Предност звуку без губитака",
  "qualityProfile.overridePreferLosslessInfo":
    "Даје додатне бодове издањима са аудио записима без губитака (TrueHD, FLAC, DTS-HD MA).",
  "qualityProfile.overrideBlockUpscaled": "Блокирај AI увећана",
  "qualityProfile.overrideBlockUpscaledInfo":
    "Блокира издања увећана помоћу AI-ја. Таква издања често имају артефакте и нису у правој изворној резолуцији.",
  "qualityProfile.cutoffTier": "Гранични ниво",
  "qualityProfile.cutoffTierInfo":
    "Зауставља надоградње када се узме овај ниво квалитета (или бољи). Спречава непотребна поновна преузимања.",
  "qualityProfile.cutoffNone": "Без границе",
  "qualityProfile.minScoreToGrab": "Најмањи бодови за узимање",
  "qualityProfile.minScoreToGrabInfo":
    "Узима само издања са бодовима на овом прагу или изнад. Оставите празно за рад без минимума.",
  "qualityProfile.minScorePlaceholder": "Без минимума",
  "qualityProfile.confirmDeleteTitle": "Обриши профил квалитета",
  "qualityProfile.confirmDeleteDescription":
    "Да ли сте сигурни да желите да обришете профил квалитета „{{name}}“? Ово не може да се опозове.",
  "qualityProfile.deleteDisabledInUse":
    "Овај профил се користи. Уклоните га са свих наслова и подразумеваних вредности категорија пре брисања.",
  "episode.details": "Детаљи",
  "episode.search": "Претрага",
  "episode.blocklist": "Листа блокираних",
  "episode.overview": "Преглед",
  "episode.fileOnDisk": "Датотека на диску",
  "episode.airDate": "Датум емитовања",
  "episode.numberLabel": "Епизода",
  "episode.quality": "Квалитет",
  "episode.missing": "Недостаје",
  "episode.noBlockedReleases":
    "За ову епизоду нису забележена блокирана издања.",
  "episode.untitledRelease": "Издање без наслова",
  "episode.filler": "Филер",
  "episode.recap": "Рекапитулација",
  "episode.titleTba": "Биће објављено",
  "episode.special": "Специјал",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Алтернативна",
  "seasonSection.seasonSearchResults": "Резултати претраге: {{season}}",
  "seasonSection.noEpisodeRecords": "Нема записа о епизодама за ову сезону.",
  "seriesOverview.selectColumn": "Избор",
  "seriesOverview.layoutSeasonOther": "Остале епизоде",
  "seriesOverview.officialEpisodeNumber": "Званични број: {{number}}",
  "seriesOverview.selectEpisodeForDelete": "Изабери {{name}}",
  "seriesOverview.selectSeasonForDelete": "Изабери све епизоде у {{name}}",
  "seriesOverview.deleteSelectedEpisodeFiles": "Обриши изабрано ({{count}})",
  "seriesOverview.deleteEpisodeFilesTitle": "Обриши датотеке изабраних епизода",
  "seriesOverview.deleteEpisodeFilesDescription":
    "Ово трајно брише датотеке на диску за изабране епизоде. Записи о епизодама се задржавају.",
  "seriesOverview.deleteEpisodeFilesSummary":
    "Датотеке: {{files}}, епизоде: {{episodes}}",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "Датотеке без прегледа, чије брисање можда неће успети: {{count}}.",
  "mediaFile.pendingScan": "Чека скенирање",
  "mediaFile.scanFailed": "Скенирање неуспело",
  "mediaFile.reviewRequired": "Потребан преглед",
  "mediaFile.discReviewInventory":
    "Наслови из последње провере. Сачувани избор и мапирања епизода остају на месту док не сачувате проверен избор.",
  "scoring.current": "Тренутни бодови",
  "scoring.score": "Бодови",
  "scoring.previous": "Претходни бодови",
  "scoring.change": "Промена",
  "scoring.decision": "Одлука",
  "scoring.manualOverride": "Ручни избор",
  "scoring.needsRefresh": "Потребно освежавање",
  "scoring.timeSensitive": "Зависи од времена",
  "scoring.customRule": "Прилагођено правило",
  "scoring.systemRule": "Системско правило",
  "scoring.rejected": "Одбијено",
  "scoring.refreshOne": "Освежи бодове",
  "scoring.refreshSelected": "Освежи бодове",
  "scoring.refreshFailed":
    "Бодови нису могли да се освеже. Проверите избор и дозволе.",
  "mediaFile.primary": "Главна",
  "mediaFile.additional": "Додатна",
  "mediaFile.makePrimary": "Постави као главну",
  "mediaFile.audioCount": "Аудио: {{count}}",
  "mediaFile.commentary": "Коментар",
  "mediaFile.audioDescription": "Аудио опис",
  "mediaFile.hearingImpaired": "За особе оштећеног слуха",
  "mediaFile.program": "Програм {{id}}",
  "mediaFile.discTitle": "Наслов за репродукцију диска",
  "mediaFile.discReviewAction": "Диск захтева пажњу",
  "mediaFile.discOutcomeAutomatic":
    "Пушта се наслов {{id}} ({{duration}}), аутоматски изабран као најдужи потпуни наслов.",
  "mediaFile.discOutcomeManual":
    "Пушта се наслов {{id}} ({{duration}}), који сте ви изабрали. Аутоматски избор је искључен за овај диск.",
  "mediaFile.discOutcomeUnselected":
    "Ниједан наслов за репродукцију није могао да се изабере. Изаберите један испод.",
  "mediaFile.discOutcomeIncomplete":
    "Провера изабраног наслова није завршена ({{status}}). Изаберите потпун наслов или поново проверите датотеку.",
  "mediaFile.discChooseTitle": "Који наслов треба да се пушта",
  "mediaFile.discAutomaticCurrent": "Тренутно наслов {{id}}",
  "mediaFile.discTitleChapterCount": "Поглавља: {{count}}",
  "mediaFile.discTitleAudioCount": "Аудио записи: {{count}}",
  "mediaFile.discTitleNotSelectable": "Провера: {{status}}",
  "mediaFile.discTitleMissing": "Више није на диску",
  "mediaFile.discPlaying": "Пушта се",
  "mediaFile.discUseTitle": "Користи овај наслов",
  "mediaFile.discStreamsAndChapters": "Токови и поглавља",
  "mediaFile.discTechnicalDetails": "Технички детаљи",
  "mediaFile.discTitleIdentity": "Наслов {{id}}",
  "mediaFile.discInspectTitles": "Провери токове и поглавља наслова",
  "mediaFile.discAngleInventory":
    "Углови: {{count}}. Провера медија обухвата први угао када је доступан.",
  "mediaFile.discTitleAliases": "Еквивалентни ID-јеви наслова: {{ids}}",
  "mediaFile.discTitleBudgetExhausted":
    "Провера овог наслова је достигла свој буџет испитивања.",
  "mediaFile.discTitleStreams": "Токови наслова",
  "mediaFile.discTitleStreamsUnknown":
    "За овај наслов нису добијени метаподаци токова.",
  "mediaFile.discTitleChapters": "Поглавља наслова",
  "mediaFile.discTitleChaptersUnknown":
    "За овај наслов нису добијени метаподаци поглавља.",
  "mediaFile.discChapterIdentity": "Поглавље {{id}}",
  "mediaFile.discEpisodeMapping": "Мапирај наслове диска на епизоде",
  "mediaFile.discMappingScope":
    "Изаберите по једну епизоду за сваки направљени наслов за репродукцију. Немапирани наслови не чине епизоде доступним. ISO остаје једна датотека.",
  "mediaFile.discMappingSave": "Сачувај мапирања епизода",
  "mediaFile.discMappingFailed": "Мапирања епизода нису могла да се сачувају",
  "mediaFile.discMappingLoading": "Учитавање епизода…",
  "mediaFile.discMappingNone": "Без епизоде",
  "mediaFile.discAutomatic": "Аутоматски најдужи важећи наслов",
  "mediaFile.discSaving": "Провера наслова…",
  "mediaFile.discSelectionFailed":
    "Избор наслова диска није могао да се сачува",
  "mediaFile.analysisHeading": "Провера медија: {{status}}",
  "mediaFile.analysisLatestInspection":
    "Последња провера: {{status}}, {{time}}",
  "mediaFile.analysisPreviousRetained":
    "Претходна сачувана провера је задржана.",
  "mediaFile.analysisNoneSaved":
    "За ову датотеку није сачувана ниједна провера.",
  "mediaFile.analysisBudgetExhausted": "Буџет провере је потрошен.",
  "mediaFile.analysisSummary":
    "Трајање {{duration}} · укупно {{overall}} · видео {{video}}",
  "mediaFile.analysisBudgetStopped":
    "Провера се зауставила на свом буџету испитивања.",
  "mediaFile.analysisProgram": "Програм {{id}}",
  "mediaFile.analysisProgramStreams": "токови {{ids}}",
  "mediaFile.analysisSelected": "изабрано",
  "mediaFile.analysisChapters": "Поглавља",
  "mediaFile.analysisAttachments": "Прилози",
  "mediaFile.analysisUnknownType": "непознат тип",
  "mediaFile.analysisBytes": "{{count}} бајтова",
  "mediaFile.analysisBytes.one": "{{count}} бајт",
  "mediaFile.analysisBytes.few": "{{count}} бајта",
  "mediaFile.analysisCaptionService":
    "{{standard}} сервис титлова {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "непознат језик",
  "mediaFile.streamUnknownCodec": "непознат кодек",
  "mediaFile.streamLanguage": "Језик",
  "mediaFile.streamProfileLevel": "Профил / ниво",
  "mediaFile.streamBitrate": "Битски проток",
  "mediaFile.streamEstimatedBitrate": "Процењени битски проток",
  "mediaFile.streamDimensions": "Димензије",
  "mediaFile.streamPixelFormat": "Формат пиксела / дубина",
  "mediaFile.streamFieldOrder": "Редослед поља",
  "mediaFile.streamAspectRotation": "Однос страница / ротација",
  "mediaFile.streamDeclaredFrameRate": "Декларисана брзина кадрова",
  "mediaFile.streamObservedFrameRate": "Измерена брзина кадрова",
  "mediaFile.streamVfrUnknown": "променљива брзина кадрова непозната",
  "mediaFile.streamVfrObserved": "уочена променљива брзина кадрова",
  "mediaFile.streamVfrNotObserved": "стална брзина кадрова",
  "mediaFile.streamHdr": "HDR сигнали",
  "mediaFile.streamNoHdr": "нема",
  "mediaFile.streamColor": "Примарне боје / пренос / матрица",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "Осветљеност мастеринга",
  "mediaFile.streamDolbyVision": "Dolby Vision профил / компатибилност",
  "mediaFile.streamChannels": "Канали / распоред",
  "mediaFile.streamSampleRate": "Фреквенција узорковања / формат",
  "mediaFile.streamSampleDepth": "Дубина узорка",
  "mediaFile.streamUnknownLayout": "непознат распоред",
  "mediaFile.diagnose": "Провери структурна заглавља",
  "mediaFile.diagnosing": "Провера заглавља…",
  "mediaFile.diagnosticsFailed": "Ова датотека није могла да се провери",
  "mediaFile.diagnosticsScope":
    "Ограничено узорковање заглавља не проверава сваки пакет нити декодирани садржај слике и звука.",
  "mediaFile.diagnosticsRead":
    "Прочитано бајтова: {{bytes}} за {{milliseconds}} ms",
  "mediaFile.diagnosticsSamples":
    "Узорковано транспортних пакета: {{packets}}, заглавља кадрова: {{frames}}",
  "mediaFile.diagnosticsCoverage": "Проверено {{percent}}% бајтова извора",
  "mediaFile.diagnosticsRanges": "Проверени опсези бајтова",
  "mediaFile.diagnosticsTruncated":
    "Неки опсези или упозорења су изостављени јер је достигнуто ограничење извештаја.",
  "mediaFile.subtitleCount": "Титлови: {{count}}",
  "mediaFile.delete": "Обриши датотеку",
  "mediaFile.markBad": "Означи као лошу",
  "mediaFile.markBadFile": "Означи као лошу: {{file}}",
  "mediaFile.numberedVersion": "Верзија датотеке {{number}}",
  "mediaFile.markBadDescription":
    "Пријавите {{file}} као лошу. Правила пријаве или администратор одлучују шта следи.",
  "mediaFile.markBadOnly": "Само означи као лошу",
  "mediaFile.markBadOnlyHint":
    "Датотека остаје на диску и означава се као лоша, да се иста датотека не би поново увезла за овај наслов.",
  "mediaFile.markBadDeleteSearch": "Означи као лошу, обриши и претражи",
  "mediaFile.markBadDeleteSearchHint":
    "Уз то се од администратора тражи да обрише датотеку и потражи замену.",
  "mediaFile.markBadReason": "Шта није у реду са овом датотеком?",
  "mediaIssue.reasonLabel": "Разлог",
  "mediaIssue.reason.corrupted": "Не пушта се или се пушта оштећено",
  "mediaIssue.reason.wrongContent": "Погрешан филм или епизода",
  "mediaIssue.reason.wrongLanguage": "Погрешан језик звука",
  "mediaIssue.reason.audioOutOfSync": "Звук није усклађен",
  "mediaIssue.reason.poorQuality": "Много лошије него што квалитет наговештава",
  "mediaIssue.reason.other": "Нешто друго",
  "mediaFile.submitBadReport": "Пошаљи пријаву",
  "mediaFile.markBadSubmitted": "Пријава лошег медија је послата",
  "mediaFile.markBadApplied": "Датотека је означена као лоша",
  "mediaFile.markBadDeleting":
    "Датотека је означена као лоша. Брише се и тражи се замена.",
  "mediaFile.markBadSubmitFailed":
    "Пријава није могла да се пошаље. Проверите да ли је ова верзија још доступна и покушајте поново.",
  "mediaIssue.reviewTitle": "Преглед лоших медија",
  "mediaIssue.reviewHint":
    "Ознака лоше датотеке може да се уклони у блокираним издањима њеног наслова.",
  "mediaIssue.library": "Библиотека",
  "mediaIssue.reviewStatus": "Статус прегледа",
  "mediaIssue.pending": "Чека преглед",
  "mediaIssue.approved": "Прихваћено",
  "mediaIssue.rejected": "Одбијено",
  "mediaIssue.canceled": "Отказано",
  "mediaIssue.allReports": "Све пријаве",
  "mediaIssue.noPending": "У овој библиотеци нема пријава које чекају преглед.",
  "mediaIssue.noReports": "У овој библиотеци нема пријава лоших медија.",
  "mediaIssue.reportsFailed":
    "Пријаве нису могле да се учитају. Освежите да покушате поново.",
  "mediaIssue.previousPage": "Претходна страница",
  "mediaIssue.nextPage": "Следећа страница",
  "mediaIssue.viewReport": "Прикажи пријаву",
  "mediaIssue.hideReport": "Сакриј пријаву",
  "mediaIssue.episodes": "Епизоде",
  "mediaIssue.requestedAction": "Тражена радња",
  "mediaIssue.approvedAction": "Предузета радња",
  "mediaIssue.executionError": "Грешка извршавања",
  "mediaIssue.notStarted": "Ниједна радња није покренута",
  "mediaIssue.blocked": "Означено као лоше",
  "mediaIssue.deleting": "Брисање",
  "mediaIssue.deleteFailed": "Брисање није успело",
  "mediaIssue.noEligibleRelease": "Нема прихватљивог издања за замену",
  "mediaIssue.downloadQueued": "Преузимање замене стављено у ред",
  "mediaIssue.replacementImported": "Замена је увезена",
  "mediaIssue.searching": "Претрага замене",
  "mediaIssue.delete": "Обриши",
  "mediaIssue.deleteTitle": "Обрисати ову датотеку и поново претражити?",
  "mediaIssue.deleteHint":
    "Датотека се означава као лоша и брише, заједно са копијом која је остала у фасцикли преузимања. Scryer затим тражи замену.",
  "mediaIssue.deleteRecycleHint":
    "Датотека се означава као лоша и премешта у корпу за отпатке, заједно са копијом која је остала у фасцикли преузимања. Scryer затим тражи замену.",
  "mediaIssue.deletePermanentHint":
    "Корпа за отпатке је искључена. Датотека се означава као лоша и трајно брише, заједно са копијом која је остала у фасцикли преузимања. Scryer затим тражи замену.",
  "mediaIssue.deleteAndSearch": "Обриши и претражи",
  "mediaIssue.markBadKeepFile": "Означи као лошу, задржи датотеку",
  "mediaIssue.markBadTitle": "Означити ову датотеку као лошу?",
  "mediaIssue.markBadHint":
    "Датотека остаје на диску. Иста датотека се више не увози за овај наслов.",
  "mediaIssue.rejectTitle": "Одбити ову пријаву?",
  "mediaIssue.hardLinkedPair":
    "Ова датотека је чврстом везом повезана са својом копијом у фасцикли преузимања, па оба имена показују на исте податке. Брисање ослобађа простор само ако се уклоне оба имена. Обришите оба имена или откажите.",
  "mediaIssue.deleteBothNames": "Обриши оба имена",
  "mediaIssue.unexpectedPreviewScope":
    "Преглед не означава тачно једну медијску датотеку, па ова датотека не може да се обрише.",
  "mediaIssue.reviewSaved":
    "Преглед је сачуван. Пређите на Све пријаве да видите статус извршавања.",
  "mediaIssue.recycleBinUnavailable":
    "Корпа за отпатке је укључена, али не може да се користи, па ништа није обрисано. Проверите њена подешавања или означите датотеку као лошу и задржите је.",
  "mediaIssue.remediationUnavailable":
    "Ова пријава није прихватљива за изабрану радњу.",
  "mediaIssue.reportedFileChanged":
    "Пријављена датотека више не одговара пријави. Затражите нову пријаву за тренутну датотеку.",
  "mediaIssue.reject": "Одбиј",
  "mediaIssue.rejectHint":
    "Датотека се не означава као лоша и ништа на диску се не мења.",
  "subtitle.batchProgress":
    "Претрага титлова: обрађено {{completed}} од {{total}}.",
  "subtitle.batchCompleted":
    "Претрага титлова је завршена: преузето {{downloaded}}, ставки са упозорењима {{warnings}}.",
  "subtitle.batchRunFailed":
    "Претрага титлова није успела. Проверите детаље посла и покушајте поново.",
  "subtitle.batchSearch": "Претражи титлове",
  "subtitle.batchQueued": "Претрага титлова је стављена у ред у позадини.",
  "subtitle.batchFailed": "Претрага титлова није могла да се стави у ред.",
  "subtitle.batchSelectionInvalid":
    "Изаберите између једне и 1000 епизода из исте серије.",
  "subtitle.batchLanguagesRequired":
    "Подесите жељене језике титлова пре претраге.",
  "subtitle.batchAlreadyRunning": "Група титлова за епизоде се већ обрађује.",
  "subtitle.search": "Претражи титлове",
  "subtitle.searching": "Претрага...",
  "subtitle.download": "Преузми",
  "subtitle.downloading": "Преузимање...",
  "subtitle.noResults": "Нису пронађени титлови",
  "subtitle.score": "Бодови",
  "subtitle.scoreWithValue": "Бодови: {{score}}",
  "subtitle.hearingImpaired": "ОШ",
  "subtitle.forced": "Принудни",
  "subtitle.aiTranslated": "AI",
  "subtitle.machineTranslated": "Машински",
  "subtitle.external": "Спољни",
  "subtitle.manualSearch": "Ручна претрага",
  "subtitle.providersRequiredTitle": "Потребан је добављач титлова",
  "subtitle.providersRequiredBody":
    "Додајте и укључите бар једног добављача титлова пре претраге титлова.",
  "subtitle.providersRequiredAction": "Отвори добављаче титлова",
  "subtitle.providerUnavailableTitle": "Сервис титлова није доступан",
  "subtitle.providerUnavailableBody":
    "Сервис титлова тренутно није доступан за ову датотеку.",
  "subtitle.subtitlesDisabledTitle": "Преузимање титлова је искључено",
  "subtitle.subtitlesDisabledBody":
    "Укључите преузимање титлова у подешавањима титлова пре претраге.",
  "subtitle.blocklist": "Блокирај",
  "subtitle.blocklisted": "Титл је додат на листу блокираних",
  "subtitle.deleted": "Титл је обрисан",
  "subtitle.onDisk": "На диску",
  "subtitle.releaseInfo": "Издање",
  "subtitle.provider": "Добављач",
  "subtitle.flags": "Ознаке",
  "subtitle.synced": "Усклађен",
  "settings.fillerPolicyLabel": "Политика за филер епизоде",
  "settings.fillerPolicyDownloadAll": "Преузми све епизоде",
  "settings.fillerPolicySkipFiller": "Прескочи филер епизоде",
  "settings.recapPolicyLabel": "Политика за рекапитулације",
  "settings.recapPolicyDownloadAll": "Преузми све епизоде",
  "settings.recapPolicySkipRecap": "Прескочи рекапитулације",
  "settings.releaseNumberingLabel": "Нумерисање издања",
  "settings.releaseNumberingAuto": "Аутоматски",
  "settings.releaseNumberingOfficial": "Званични редослед",
  "settings.releaseNumberingAlternate": "Алтернативни редослед",
  "settings.releaseNumberingDvd": "DVD редослед",
  "settings.releaseNumberingHelper":
    "Како се читају бројеви епизода у именима издања.",
  "settings.libraryNumberingLabel": "Нумерисање библиотеке",
  "settings.libraryNumberingOfficial": "Званичне сезоне",
  "settings.libraryNumberingCommunity": "Сезоне заједнице",
  "settings.libraryNumberingSameAsOfficial": "Исто као званично за ову серију",
  "settings.libraryNumberingSwitchTitle":
    "Преименуј датотеке за ново нумерисање библиотеке",
  "settings.libraryNumberingSwitched": "Нумерисање библиотеке је промењено",
  "settings.monitorSpecialsLabel": "Прати специјале и OVA",
  "settings.monitorSpecialsDescription":
    "Аутоматски прати специјалне епизоде и OVA при додавању анимеа",
  "settings.interSeasonMoviesLabel": "Филмови између сезона",
  "settings.interSeasonMoviesDescription":
    "Прави наративне ставке за канонске филмове између сезона",
  "settings.monitorFillerMoviesLabel": "Прати филер филмове",
  "settings.monitorFillerMoviesDescription":
    "Укључује филмове класификоване као филер у ред преузимања",
  "settings.importModeLabel": "Режим увоза",
  "settings.importModeDescription":
    "Изаберите да ли Scryer чува датотеку на страни преузимања или је уклања после провереног увоза у библиотеку.",
  "settings.importModeHardlinkCopy": "Чврста веза / Копија",
  "settings.importModeMove": "Премести",
  "settings.setPermissionsLinuxLabel": "Постави Unix дозволе",
  "settings.setPermissionsLinuxDescription":
    "Примењује подешени режим датотеке и групу при Unix увозима. Бројчане групе се третирају као GID-јеви.",
  "settings.fileChmodLabel": "chmod датотеке",
  "settings.folderChmodLabel": "chmod фасцикле",
  "settings.chownGroupLabel": "Власничка група",
  "settings.fileChmodDeriveFromFolder": "Изведи из chmod фасцикле",
  "settings.chmodPresetOwnerWriteEveryoneRead":
    "Власник пише, сви остали читају",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "Власник и група пишу, остали читају",
  "settings.chmodPresetOwnerGroupWrite": "Власник и група пишу",
  "settings.chmodPresetOwnerWriteGroupRead": "Власник пише, група чита",
  "settings.chmodPresetEveryoneWrite": "Сви пишу",
  "settings.chmodPresetCustom": "Прилагођено",
  "settings.sidecarFilesTitle": "Пратеће датотеке",
  "settings.libraryFullHashBackfillTitle": "Хеширање у позадини",
  "settings.libraryFullHashBackfillLabel": "Хеширај датотеке сваке ноћи",
  "settings.libraryFullHashBackfillDescription":
    "Чита сваку датотеку у овој библиотеци једном, ноћу, да забележи њен пуни хеш садржаја. Искључите ово за библиотеке на дисковима које држите заустављеним; хеш датотеке се тада чита само када је потребан за премештање, увоз или проверу.",
  "settings.libraryFullHashBackfillDisableTitle": "Искључити ноћно хеширање?",
  "settings.libraryFullHashBackfillDisableWarning":
    "Искључивање ове опције смањује способност Scryer-а да обезбеди да одређена премештања датотека буду 100% безбедна.",
  "settings.libraryFullHashBackfillDisableConfirm": "Искључи",
  "settings.libraryFullHashBackfillEnabledStatus":
    "Ноћно хеширање је укључено за ову библиотеку.",
  "settings.libraryFullHashBackfillDisabledStatus":
    "Ноћно хеширање је искључено за ову библиотеку.",
  "settings.identityStorageTitle": "Идентитет и складиште",
  "settings.mediaProfilesTitle": "Медијски профили",
  "settings.mediaProfilesHelp":
    "Оставите „Наследи подразумевано каталога“ да пратите каталог или надјачајте по библиотеци. Разрешена вредност се приказује испод сваке контроле.",
  "settings.importBehaviorTitle": "Понашање увоза",
  "settings.libraryUnsavedChanges": "Несачуване измене",
  "settings.nfoWriteOnImportLabel": "Упиши NFO при увозу",
  "settings.nfoWriteOnImportDescription":
    "Уписује .nfo датотеке метаподатака компатибилне са Kodi/Jellyfin/Emby поред увезених медија; постојећа .nfo датотека се никада не преписује",
  "settings.plexmatchWriteOnImportLabel": "Упиши .plexmatch при увозу",
  "settings.plexmatchWriteOnImportDescription":
    "Уписује Plex датотеке са наговештајима за тачно упаривање серија без погађања по имену",
  "settings.minAvailabilityLabel": "Најмања доступност",
  "settings.minAvailability.default": "Користи подразумевано библиотеке",
  "settings.minAvailability.announced": "Најављено",
  "settings.minAvailability.in_cinemas": "У биоскопима",
  "settings.minAvailability.released": "Изашло",
  "status.titleRequired": "Наслов је обавезан.",
  "status.facetRequired": "Врста медија је обавезна.",
  "status.catalogAddSuccess": "{{name}} је додат у каталог.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}} је додат у каталог. Аутоматска претрага је стављена у ред.",
  "status.requestSubmitted": "Захтев за {{name}} је послат.",
  "status.queueSuccess": "{{name}} је стављен у ред",
  "status.primaryMovieFileUpdated": "Главна датотека филма је ажурирана",
  "status.blocklistEntryCleared": "Блокирано издање је уклоњено",
  "status.episodeFilesDeleteQueued":
    "Брисање датотека епизода стављено у ред: {{count}}",
  "status.episodeFilesDeleted": "Обрисане датотеке епизода: {{count}}",
  "status.mediaFileDeleteQueued": "Брисање медијске датотеке је стављено у ред",
  "status.mediaFileDeleted": "Медијска датотека је обрисана",
  "status.queuedLatest": "Најновије издање за {{name}} је стављено у ред",
  "status.nothingFound": "Нису пронађени резултати.",
  "status.searchingTvdb": "Претрага TVDB метаподатака за „{{query}}“.",
  "status.foundTvdb": "Пронађени TVDB резултати: {{count}}.",
  "status.foundNzb": "Пронађени NZBGeek резултати: {{count}}.",
  "status.renamePreviewGenerated":
    "Преглед преименовања је спреман. Датотеке које могу да се преименују: {{renamable}} од {{total}}.",
  "status.renameQueued":
    "Преименовање у позадини; напредак се приказује у Активности.",
  "status.releaseMissingCandidateToken":
    "Изабраном издању недостаје проверени токен кандидата.",
  "status.searchResultsExpired":
    "Резултати претраге су истекли, претражите поново",
  "status.deleteCatalogConfirm":
    "Уклонити {{name}} из каталога? Опцијом испод можете уклонити и локалне датотеке.",
  "status.bulkMonitorSuccess": "Праћени наслови: {{count}}.",
  "status.bulkMonitorPartial":
    "Праћени наслови: {{count}}; неуспело: {{failed}}.",
  "status.bulkMonitorFailed": "Праћење изабраних наслова није успело.",
  "status.bulkUnmonitorSuccess": "Уклоњено из праћења: {{count}}.",
  "status.bulkUnmonitorPartial":
    "Уклоњено из праћења: {{count}}; неуспело: {{failed}}.",
  "status.bulkUnmonitorFailed":
    "Уклањање изабраних наслова из праћења није успело.",
  "status.bulkTitleUpdateSuccess": "Ажурирани наслови: {{count}}.",
  "status.bulkTitleUpdatePartial":
    "Ажурирани наслови: {{count}}; неуспело: {{failed}}.",
  "status.bulkTitleUpdateFailed": "Ажурирање изабраних наслова није успело.",
  "status.bulkDeletePreviewFailed":
    "Припрема прегледа брисања није успела за изабране наслове: {{failed}}.",
  "status.bulkTitleDeleteFailed": "Брисање изабраних наслова није успело.",
  "status.bulkRenamePreviewFailed":
    "Преглед преименовања није успео за наслове: {{failed}}.",
  "status.bulkRenameFailed": "Преименовање изабраних наслова није успело.",
  "status.bulkRenameQueued":
    "Преименовање наслова у позадини ({{count}}); напредак се приказује у Активности.",
  "status.bulkRenameForbidden":
    "Немате дозволу да преименујете наслове у свакој изабраној библиотеци.",
  "status.titleMatchUpdated": "Подударање за {{name}} је ажурирано.",
  "status.languageChanged": "Језик интерфејса је постављен на {{language}}.",
  "status.languageSaveFailed":
    "Језик није могао да се сачува у ваш профил; други прегледачи задржавају свој тренутни језик.",
  "status.catalogViewSaveFailed":
    "Овај распоред није могао да се сачува у ваш профил; важи само у овом прегледачу.",
  "status.editingIndexer": "Уређивање индексера {{name}}",
  "status.editingDownloadClient": "Уређивање клијента за преузимање {{name}}",
  "status.editingSubtitleProvider": "Уређивање добављача титлова {{name}}",
  "status.deletingUser": "Обрисати корисника {{name}}?",
  "status.deletingUserListsWarning":
    "Листе које овај корисник прати и њихова историја синхронизације такође се бришу.",
  "status.userDeleted": "Корисник {{name}} је обрисан.",
  "status.userLoginEnabled": "Пријава је укључена за {{name}}.",
  "status.userLoginDisabled": "Пријава је искључена за {{name}}.",
  "status.deletingIndexer": "Обрисати индексер {{name}}?",
  "status.deletingSubtitleProvider": "Обрисати добављача титлова {{name}}?",
  "status.userRequired": "Корисничко име и лозинка су обавезни.",
  "status.passwordRequired": "Лозинка је обавезна.",
  "status.failedToCreate": "Прављење ставке није успело.",
  "status.failedToDelete": "Брисање ставке није успело.",
  "status.failedToLoad": "Учитавање података није успело.",
  "status.failedToUpdate": "Ажурирање ставке није успело.",
  "status.managePermissionsRequired":
    "За уређивање дозвола потребна је дозвола за управљање дозволама.",
  "status.indexerCreated": "Индексер је сачуван.",
  "status.indexerUpdated": "Индексер је ажуриран.",
  "status.indexerSynced":
    "Синхронизовани су индексери којима управља {{name}}.",
  "status.mismatchRecoveryQueued":
    "Ставке за опоравак неподударања стављене у ред: {{count}}.",
  "status.titleScanSuccess":
    "Скенирање је завршено. Увезено: {{imported}}, прескочено: {{skipped}}, неупарено: {{unmatched}}.",
  "status.titleMonitoringEnabled": "Праћење наслова је укључено.",
  "status.titleMonitoringDisabled": "Праћење наслова је искључено.",
  "status.indexerDeleted": "Индексер {{name}} је обрисан.",
  "plugins.failure.invalidConfig":
    "Додатак није могао да користи ова подешавања. Проверите их и покушајте поново.",
  "plugins.failure.authFailed":
    "Сервис је одбио податке за пријаву. Проверите API кључ, корисничко име или лозинку.",
  "plugins.failure.rateLimited":
    "Сервис је затражио од Scryer-а да успори. Покушајте поново за неко време.",
  "plugins.failure.upstreamUnavailable":
    "Сервис није био доступан или није одговорио. Проверите адресу и покушајте поново.",
  "plugins.failure.unsupported": "Додатак ово не подржава.",
  "plugins.failure.temporary":
    "Додатак је наишао на привремени проблем. Покушајте поново за неко време.",
  "plugins.failure.permanent":
    "Захтев није могао да се изврши. Поновни покушај неће помоћи док се нешто не промени.",
  "plugins.failure.hostFailure":
    "Додатак се неочекивано зауставио. Детаљи су у Scryer дневнику.",
  "plugins.failure.timedOut": "Додатку је требало предуго да одговори.",
  "plugins.failure.resourceLimit": "Додатку је понестало меморије.",
  "plugins.failure.withDetail": "{{reason}} Детаљи: {{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "Сервис је одбио корисничко име или лозинку. Проверите обоје и покушајте поново.",
  "plugins.failure.invalidApiKey":
    "Сервис је одбио API кључ. Проверите кључ и покушајте поново.",
  "plugins.failure.invalidPasskey":
    "Сервис је одбио passkey. Проверите passkey и покушајте поново.",
  "plugins.failure.invalidCookie":
    "Сервис је одбио колачић сесије. Копирајте нови колачић из прегледача и покушајте поново.",
  "plugins.failure.captchaRequired":
    "Сервис тражи CAPTCHA. Пријавите се једном на његовом сајту, па покушајте поново.",
  "plugins.failure.twoFactorRequired":
    "Сервис захтева двофакторски код за ову пријаву. Уместо тога користите API кључ или лозинку апликације.",
  "plugins.failure.accountBanned":
    "Сервис је блокирао овај налог. Обратите се сервису да то решите.",
  "plugins.failure.accountDisabled":
    "Сервис је онемогућио овај налог. Проверите налог на сајту сервиса.",
  "plugins.failure.endpointNotFound":
    "Сервис није пронађен на овој адреси. Проверите URL и основну путању.",
  "plugins.failure.tlsError":
    "Безбедна веза са сервисом није успела. Проверите адресу и њен сертификат.",
  "plugins.failure.invalidResponse":
    "Сервис је послао одговор који додатак није могао да прочита. Проверите да адреса показује на прави сервис.",
  "plugins.failure.quotaExceeded":
    "Налог је потрошио своју квоту код сервиса. Сачекајте да се ресетује или повећајте ограничење.",
  "plugins.failure.itemNotFound": "Сервис више нема ову ставку.",
  "plugins.failure.downloadRejected":
    "Клијент за преузимање је одбио ово преузимање.",
  "plugins.failure.pathNotWritable":
    "Додатак није могао да пише у подешену фасциклу. Проверите да постоји и да је дозвољено писање.",
  "plugins.failure.unknown": "Додатак је пријавио проблем: {{code}}.",
  "status.testingIndexerConnection": "Тестирање везе…",
  "status.indexerConnectionTestPassed": "Тест везе са индексером је успео.",
  "status.indexerConnectionTestFailed": "Тест везе са индексером није успео.",
  "status.testingSubtitleProviderConnection":
    "Тестирање везе са добављачем титлова…",
  "status.subtitleProviderConnectionTestPassed":
    "Тест везе са добављачем титлова је успео.",
  "status.subtitleProviderConnectionTestFailed":
    "Тест везе са добављачем титлова није успео.",
  "status.ruleCreated": "Правило је сачувано.",
  "status.ruleUpdated": "Правило је ажурирано.",
  "status.ruleDeleted": "Правило {{name}} је обрисано.",
  "status.ruleToggled": "Правило {{name}}: {{state}}.",
  "status.editingRule": "Уређивање правила {{name}}",
  "status.deletingRule": "Обрисати правило {{name}}?",
  "status.mediaServerCreated": "Веза са медијским сервером је сачувана.",
  "status.mediaServerRefreshSubscriptionFailed":
    "Веза са медијским сервером је сачувана, али ове претплате на освежавање библиотеке нису направљене: {{events}}. {{reason}}",
  "status.mediaServerUpdated": "Веза са медијским сервером је ажурирана.",
  "status.mediaServerDeleted": "Медијски сервер {{name}} је обрисан.",
  "status.plexServersDiscovered": "Plex сервери су учитани.",
  "status.editingMediaServer": "Уређивање медијског сервера {{name}}",
  "status.deletingMediaServer": "Обрисати медијски сервер {{name}}?",
  "status.testingMediaServerConnection": "Тестирање везе са {{server}}…",
  "status.mediaServerConnectionTestPassed": "Тест везе са {{server}} је успео.",
  "status.mediaServerConnectionTestFailed":
    "Тест везе са {{server}} није успео.",
  "status.downloadClientCreated": "Клијент за преузимање је сачуван.",
  "status.downloadClientUpdated": "Клијент за преузимање је ажуриран.",
  "status.downloadClientDeletedWithMappings":
    "Клијент за преузимање {{name}} је обрисан. Индексери враћени на Аутоматски: {{count}}.",
  "status.indexerDownloadClientMappingSaving":
    "Чување рутирања клијента за преузимање…",
  "status.indexerDownloadClientMappingSaved":
    "Рутирање клијента за преузимање је сачувано за {{name}}.",
  "status.testingDownloadClient": "Тестирање везе са {{client}}…",
  "status.downloadClientConnectionTestPassed":
    "Тест везе са {{client}} је успео.",
  "status.downloadClientConnectionTestFailed":
    "Тест везе са {{client}} није успео.",
  "status.autoSearchNoCandidates":
    "Није пронађено издање за {{name}}: ниједан индексер није вратио кандидата. Проверите категорије рутирања индексера и стање индексера.",
  "status.autoSearchAllRejected":
    "Није пронађено издање за {{name}}: аутоматска претрага је одбила све кандидате ({{count}}). {{reasons}}",
  "status.queueFailed": "Операција са редом није успела.",
  "status.grabFailed": "Узимање није успело.",
  "status.grabResultUnavailable":
    "Узимање је завршено, али његов резултат више није доступан. Проверите ред преузимања.",
  "status.grabOutcomeUnknown":
    "Узимање није могло да се прати до краја. Проверите ред преузимања.",
  "status.apiError": "Захтев није успео",
  "status.permissionDenied": "Немате дозволу за ову радњу.",
  "user.created": "Корисник {{name}} је направљен.",
  "user.permissionsUpdated": "Дозволе за {{name}} су ажуриране.",
  "user.passwordUpdated": "Лозинка за {{name}} је ажурирана.",
  "user.mfaReset": "Фактори аутентификације за {{name}} су ресетовани.",
  "profile.accountInfo": "Налог",
  "profile.appearance": "Изглед",
  "profile.facetVisibility": "Врсте медија",
  "profile.facetVisibilityDescription":
    "Изаберите које врсте медија се појављују у навигацији, откривању, претрази и бирачима. Наслови које већ имате остају доступни.",
  "profile.facetVisibilityLastVisible":
    "Бар једна врста медија мора остати видљива.",
  "profile.facetVisibilityDisabledByAdmin":
    "Администратор је искључио ову врсту медија за све.",
  "profile.facetVisibilitySaved": "Преференција врсте медија је сачувана.",
  "profile.appearanceDescription": "Прилагодите изглед Scryer-а за свој налог.",
  "profile.highlightColor": "Боја истицања",
  "profile.highlightColorHelp":
    "Користи се за избор, активну навигацију, значке и главне радње.",
  "profile.highlightColorCustom": "Прилагођена боја",
  "profile.highlightColorModel": "Модел боје",
  "profile.highlightColorApply": "Примени боју",
  "profile.highlightColorCancel": "Откажи",
  "profile.highlightColorSaved": "Боја истицања је ажурирана.",
  "profile.highlightColorSaveFailed": "Ажурирање боје истицања није успело.",
  "color.indigo": "Индиго",
  "color.violet": "Љубичаста",
  "color.sky": "Небеска",
  "color.teal": "Тиркизна",
  "color.emerald": "Смарагдна",
  "color.green": "Зелена",
  "color.cyan": "Цијан",
  "color.rose": "Ружичаста",
  "color.red": "Црвена",
  "color.fuchsia": "Фуксија",
  "color.magenta": "Магента",
  "color.crab": "Рак",
  "profile.changePassword": "Промени лозинку",
  "profile.currentPassword": "Тренутна лозинка",
  "profile.newPassword": "Нова лозинка",
  "profile.confirmPassword": "Потврди лозинку",
  "profile.passwordMismatch": "Лозинке се не подударају",
  "profile.passwordUpdated": "Лозинка је успешно ажурирана.",
  "profile.passkeys": "Приступни кључеви",
  "profile.passkeysDescription":
    "Додајте или уклоните приступне кључеве за бржу пријаву на својим уређајима.",
  "profile.passkeyAdd": "Додај приступни кључ",
  "profile.passkeyAdding": "Додавање приступног кључа…",
  "profile.passkeyLabel": "Приступни кључ",
  "profile.passkeyCreatedAt": "Направљен",
  "profile.passkeyLastUsedAt": "Последња употреба",
  "profile.passkeyNeverUsed": "Никада коришћен",
  "profile.passkeyAdded": "Приступни кључ је додат.",
  "profile.passkeyDeleted": "Приступни кључ је обрисан.",
  "profile.passkeyDeleteConfirmTitle": "Обрисати приступни кључ?",
  "profile.passkeyDeleteConfirmDescription":
    "Овим приступним кључем више неће моћи да се пријави на ваш налог.",
  "profile.passkeyDeleteFailed": "Брисање приступног кључа није успело.",
  "profile.passkeyOperationFailed": "Захтев за приступни кључ није успео.",
  "profile.totp": "Апликација за аутентификацију",
  "profile.totpDescription":
    "Користите једнократни код из 1Password-а или другог аутентификатора за додатну проверу.",
  "profile.totpStartEnrollment": "Подеси аутентификатор",
  "profile.totpOpenSetupLink": "Отвори везу за подешавање",
  "profile.totpSecret": "Кључ за подешавање",
  "profile.totpCode": "Једнократни код",
  "profile.totpVerifyAndEnable": "Потврди и укључи",
  "profile.totpEnabled": "Апликација за аутентификацију је укључена.",
  "profile.totpDisabled": "Апликација за аутентификацију је одвезана.",
  "profile.totpEnabledAt": "Укључено",
  "profile.totpLastUsedAt": "Последња употреба",
  "profile.totpRecoveryRemaining": "Преостали кодови за опоравак",
  "profile.totpRecoveryCodes": "Кодови за опоравак",
  "profile.totpActionDescription":
    "Унесите код аутентификатора да бисте управљали овим аутентификатором.",
  "profile.totpDisable": "Одвежи аутентификатор",
  "profile.totpRegenerateRecoveryCodes": "Нови кодови за опоравак",
  "profile.totpRecoveryCodesRegenerated":
    "Кодови за опоравак су поново направљени.",
  "profile.totpOperationFailed": "Захтев аутентификатора није успео.",
  "profile.linkedAccountsEmpty": "Још није повезан ниједан спољни налог.",
  "profile.linkedAccountsLoadFailed": "Учитавање повезаних налога није успело.",
  "profile.linkAccountLoadFailed": "Учитавање опција повезивања није успело.",
  "profile.linkedAccountConnection": "Веза",
  "profile.linkedAccountUnknownConnection": "Непозната веза",
  "profile.linkedAccountStatus": "Статус",
  "profile.linkJellyfinAccount": "Повежи Jellyfin / Silo",
  "profile.linkPlexAccount": "Повежи Plex",
  "profile.linkAccountConnection": "Веза",
  "profile.linkAccountUsername": "Корисничко име",
  "profile.linkAccountChooseAccount": "Изаберите налог",
  "profile.linkAccountAlreadyLinked": "{{username}} (већ повезан)",
  "profile.linkAccountPassword": "Лозинка",
  "profile.linkAccountPasswordlessHint":
    "Оставите празно ако овај Jellyfin налог нема лозинку. Налози без лозинке могу да се повежу, али не могу да се користе за пријаву у Scryer.",
  "profile.linkAccountSubmit": "Повежи налог",
  "profile.linkAccountCancel": "Откажи",
  "profile.linkAccountNoConnections": "Нема доступне одговарајуће везе.",
  "profile.linkAccountLinked": "Спољни налог је повезан.",
  "profile.linkAccountFailed": "Повезивање спољног налога није успело.",
  "profile.signInWithPlexToLink": "Пријави се преко Plex-а",
  "profile.unlinkAccount": "Одвежи",
  "profile.linkedAccountUnlinked": "Повезани налог је уклоњен.",
  "profile.linkedAccountUnlinkFailed": "Одвезивање налога није успело.",
  "auth.signIn": "Пријави се",
  "auth.signingIn": "Пријављивање…",
  "auth.username": "Корисничко име",
  "auth.password": "Лозинка",
  "auth.totpCode": "Једнократни код",
  "auth.signInFailedGeneric":
    "Пријава није успела. Проверите податке за пријаву и покушајте поново.",
  "auth.signInRateLimited":
    "Превише покушаја пријаве. Сачекајте тренутак и покушајте поново.",
  "auth.signInWithScryerPassword": "Пријави се Scryer лозинком",
  "auth.signInWithJellyfin": "Пријави се преко Jellyfin / Silo",
  "auth.jellyfinFailed": "Пријава преко Jellyfin-а није успела.",
  "auth.signInWithPlex": "Пријави се преко Plex-а",
  "auth.plexFailed": "Пријава преко Plex-а није успела.",
  "auth.plexPinFlowPending": "Довршите пријаву у Plex прозору.",
  "auth.passkeySigningIn": "Пријављивање приступним кључем…",
  "auth.passkeyUnsupported": "Овај прегледач не подржава приступне кључеве.",
  "auth.passkeyCancelled": "Захтев за приступни кључ је отказан.",
  "auth.totpCodeRequired":
    "Унесите свој Scryer једнократни код да довршите пријаву.",
  "auth.mfaSetupTitle": "Подешавање Scryer MFA",
  "auth.mfaSetupDescription":
    "Пријава је успела. Подесите сада Scryer једнократне кодове да би будуће пријаве могле да се провере.",
  "auth.mfaSetupStartFailed": "Подешавање MFA није могло да се покрене.",
  "auth.mfaSetupCompleteFailed": "Подешавање MFA није могло да се доврши.",
  "auth.mfaSetupCancel": "Назад на пријаву",
  "auth.mfaRecoveryCodesDescription":
    "Сачувајте ове кодове за опоравак на безбедно место. Сваки код може да се употреби једном ако не можете да приступите аутентификатору.",
  "auth.continue": "Настави",
  "auth.logoutButton": "Одјави се",
  "nav.wanted": "Тражено",
  "nav.requests": "Захтеви",
  "requests.empty": "Нема захтева на чекању за овај филтер.",
  "requests.emptyMine": "Нема захтева за овај филтер.",
  "requests.mode.admin": "Ред",
  "requests.mode.mine": "Моји",
  "requests.approve": "Одобри",
  "requests.approveTitle": "Одобри захтев",
  "requests.approvedQualityProfile": "Одобрени профил квалитета",
  "requests.approvedMonitorType": "Одобрено праћење",
  "requests.dismiss": "Одбаци",
  "requests.reopen": "Поново отвори",
  "requests.requesterFilter.label": "Подносилац",
  "requests.requesterFilter.all": "Сви подносиоци",
  "status.requestReopened": "Захтев за {{name}} је поново отворен.",
  "requests.modify": "Измени",
  "requests.modifyTitle": "Измени захтев",
  "requests.saveChanges": "Сачувај измене",
  "requests.cancelRequest": "Откажи захтев",
  "requests.requesters": "Подносиоци",
  "requests.requestedQualityProfile": "Тражени профил квалитета",
  "requests.requestedAudioLanguages": "Тражени језици звука",
  "requests.requestedRequiredAudio": "Обавезно: {{languages}}",
  "requests.requestedPreferredAudio": "Пожељно: {{languages}}",
  "requests.requestedMonitorType": "Тражено праћење",
  "requests.libraryDefaultProfile": "Подразумевано библиотеке",
  "requests.updated": "Ажурирано",
  "requests.status.pending": "На чекању",
  "requests.status.approved": "Одобрено",
  "requests.status.canceled": "Отказано",
  "status.requestApproved": "{{name}} је одобрен.",
  "status.requestApprovedSearchFailed":
    "{{name}} је одобрен, али претрага траженог није стављена у ред: {{error}}",
  "status.requestDismissed": "Захтев за {{name}} је одбачен.",
  "status.requestUpdated": "Захтев за {{name}} је ажуриран.",
  "status.requestCanceled": "Захтев за {{name}} је отказан.",
  "wanted.title": "Тражене ставке",
  "wanted.refreshing": "Освежавање…",
  "wanted.filterTitle": "Филтер наслова",
  "wanted.filterTitlePlaceholder": "Филтрирај наслове…",
  "wanted.totalCount": "{{count}} ставки",
  "wanted.totalCount.one": "{{count}} ставка",
  "wanted.totalCount.few": "{{count}} ставке",
  "wanted.colTitle": "Наслов",
  "wanted.colType": "Тип",
  "wanted.colStatus": "Статус",
  "wanted.colConvergence": "Покривеност",
  "wanted.colLastSearch": "Последња претрага",
  "wanted.colIndexers": "Индексери",
  "wanted.convergence.searching": "Претрага {{covered}}/{{routed}}",
  "wanted.convergence.converged": "Прати RSS",
  "wanted.convergence.convergedHint":
    "Претражени су сви индексери — нова издања стижу преко RSS-а. Покрените претрагу за поновну проверу.",
  "wanted.convergence.deferred": "Чека квоту индексера",
  "wanted.convergence.deferredHint":
    "Сви преостали индексери се хладе или немају квоте; претрага се наставља аутоматски.",
  "wanted.convergence.queuedHot": "У реду · недавно",
  "wanted.convergence.queuedCold": "У реду · дуги реп",
  "wanted.searchJobStarted": "Претрага је покренута.",
  "wanted.searchJobProgress":
    "Завршено корака претраге: {{processed}}/{{total}}. {{title}}",
  "wanted.searchNoEligibleWork":
    "Ниједна праћена ставка не треба да се преузме или надогради.",
  "wanted.searchNoAcceptableReleases":
    "Претрага је завршена; нису пронађена прихватљива издања.",
  "wanted.searchSnapshotMissing":
    "Одговор претраге није потпун. Проверите Активност пре поновног покушаја.",
  "wanted.searchInvalidSeason":
    "Ова сезона није могла да се препозна. Освежите наслов и покушајте поново.",
  "wanted.searchJobComplete":
    "Претрага је завршена: претражено {{processed}}, узето {{grabbed}}, неуспело {{failed}}.",
  "wanted.searchJobCancelled":
    "Претрага је отказана после обрађених ставки: {{processed}}; узето: {{grabbed}}.",
  "wanted.colPhase": "Фаза",
  "wanted.colLatestDecision": "Последња одлука",
  "wanted.colScore": "Бодови",
  "wanted.searchNow": "Претражи сада",
  "wanted.pause": "Паузирај",
  "wanted.resume": "Настави",
  "wanted.actionRecoverMismatch": "Опорави неподударање",
  "wanted.status.wanted": "Тражено",
  "wanted.status.grabbed": "Узето",
  "wanted.status.completed": "Завршено",
  "wanted.status.paused": "Паузирано",
  "wanted.type.movie": "Филм",
  "wanted.type.episode": "Епизода",
  "wanted.type.seriesMovie": "Филм серије",
  "wanted.decision.eligible": "Прихватљиво",
  "wanted.decision.titleMismatch": "Наслов се не подудара",
  "wanted.decision.titleYearMismatch": "Друга година",
  "wanted.decision.episodicReleaseForMovie": "Епизоде, не филм",
  "wanted.decision.episodeMismatch": "Епизода се не подудара",
  "wanted.decision.categoryMismatch": "Категорија се не подудара",
  "wanted.decision.ambiguousIdentity": "Нејасан идентитет",
  "wanted.decision.qualityBlocked": "Квалитет блокиран",
  "wanted.decision.episodeAvailabilityBlocked": "Чека датум емитовања",
  "wanted.decision.minimumSeeders": "Премало донора",
  "wanted.decision.packBelowMissingThreshold": "Пакет испод прага недостајућих",
  "wanted.decision.packForSingleEpisode": "Пакет за једну епизоду",
  "wanted.decision.upgradeRejected": "Надоградња одбијена",
  "wanted.decision.pendingDelay": "Одлагање на чекању",
  "wanted.decision.alreadyActive": "Већ активно",
  "wanted.decision.queuedItemBlocksUpgrade": "Чека тренутно преузимање",
  "wanted.decision.acceptInitial": "Прихваћено као прво",
  "wanted.decision.acceptUpgrade": "Прихваћена надоградња",
  "wanted.decision.rejectInsufficientDelta": "Недовољна разлика",
  "wanted.decision.rejectCooldown": "Пауза хлађења",
  "wanted.decision.rejectNotAllowed": "Није дозвољено",
  "wanted.loadingDecisions": "Учитавање одлука о издањима…",
  "wanted.noDecisions": "Још нема забележених одлука о издањима.",
  "wanted.standby": "Резерва · {{count}}",
  "wanted.standbyTooltip":
    "Сачувани кандидати који ће се испробати ако тренутно узимање не успе: {{count}}.",
  "wanted.standbyScopeNote":
    "Броје се редови везани за овај опсег; пакети сезона се рачунају на сидреној епизоди сезоне.",
  "wanted.loadingStandby": "Учитавање сачуваних кандидата…",
  "wanted.standbyCandidates": "Резервни кандидати · {{count}}",
  "wanted.downloadStandby": "Преузми",
  "wanted.downloadStandbyLabel": "Преузми {{name}}",
  "wanted.standbyConflictTitle": "Преузимања су већ у току",
  "wanted.standbyConflictDescription":
    "Ставите {{name}} у ред поред ових преузимања, или их откажите и ставите њега у ред уместо њих.",
  "wanted.standbyQueue": "Стави у ред",
  "wanted.standbyQueuedRefreshFailed":
    "Издање је стављено у ред, али листа није могла да се освежи. Освежите страницу да видите тренутни статус.",
  "wanted.standbyCancelAndQueue": "Откажи и стави у ред",
  "wanted.standbyQueuedCancelFailed":
    "Издање је стављено у ред, али конфликтна преузимања ({{count}}) нису могла да се откажу и још увек раде.",
  "wanted.standbyRank": "Ранг {{rank}}",
  "wanted.standbyIndexer": "Индексер",
  "wanted.standbySize": "Величина",
  "wanted.standbySeeders": "Донори",
  "wanted.standbyScore": "Бодови",
  "wanted.standbyAge": "Старост",
  "wanted.seasonPack": "Пакет сезоне",
  "wanted.noStandbyCandidates": "нема резервних кандидата",
  "wanted.noItems": "Нису пронађене тражене ставке.",
  "wanted.context.movie": "Тражена ставка филма",
  "wanted.context.episode": "Тражена ставка епизоде",
  "wanted.context.seasonEpisode":
    "Тражена ставка епизоде сезоне {{seasonNumber}}",
  "wanted.context.seriesMovie": "Тражена ставка филма серије",
  "wanted.prev": "Претходна",
  "wanted.next": "Следећа",
  "wanted.timeNow": "сада",
  "wanted.timeHoursMinutes": "{{hours}} ч {{minutes}} мин",
  "wanted.timeMinutes": "{{minutes}} мин",
  "wanted.decRelease": "Издање",
  "wanted.decDecision": "Одлука",
  "wanted.decScore": "Бодови",
  "wanted.decDelta": "Разлика",
  "wanted.decSize": "Величина",
  "wanted.decDate": "Датум",
  "wanted.scoreBreakdown": "Расподела бодова",
  "wanted.tabWanted": "Тражене ставке",
  "wanted.tabCutoff": "Граница није достигнута",
  "wanted.tabWaiting": "Чека",
  "waiting.title": "Чека доступност",
  "waiting.noItems": "Ниједан праћени филм не чека да постане доступан.",
  "cutoff.title": "Надоградње",
  "cutoff.searchAll": "Претражи све",
  "cutoff.searchProgress": "Претрага {{current}} од {{total}}…",
  "cutoff.colTitleEpisode": "Наслов / Епизода",
  "cutoff.colCurrentQuality": "Тренутно",
  "cutoff.colTargetQuality": "Циљ",
  "cutoff.noItems":
    "Сви праћени филмови и епизоде достижу границу свог профила квалитета.",
  "cutoff.totalCount": "Ставке испод границе: {{count}}",
  "cutoff.filterFacet": "Тип",
  "cutoff.allFacets": "Сви типови",
  "settings.notifications": "Обавештења",
  "settings.notificationChannels": "Канали",
  "settings.notificationSubscriptions": "Претплате",
  "settings.notificationChannelCreate": "Додај канал",
  "settings.notificationChannelCreateNew": "Направи нови канал",
  "settings.notificationChannelUpdate": "Ажурирај канал",
  "settings.notificationSubscriptionCreate": "Додај претплату",
  "settings.notificationSubscriptionCreateNew": "Направи нову претплату",
  "settings.notificationSubscriptionUpdate": "Ажурирај претплату",
  "settings.notificationChannelConfirmDiscardTitle":
    "Одбацити тренутне измене канала?",
  "settings.notificationChannelConfirmDiscardDescription":
    "Тренутне измене канала обавештења биће изгубљене.",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "Одбацити тренутне измене претплате?",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "Тренутне измене претплате на обавештења биће изгубљене.",
  "settings.notificationNoChannels": "Нису подешени канали обавештења.",
  "settings.notificationNoSubscriptions":
    "Нису подешене претплате на обавештења.",
  "settings.notificationEventType": "Тип догађаја",
  "settings.notificationScope": "Опсег",
  "settings.notificationScope.global": "Глобално",
  "settings.notificationScope.facet": "Врста медија",
  "settings.notificationScope.title": "Наслов",
  "settings.notificationScopeId": "ID опсега",
  "settings.notificationScopeIdPlaceholderTitle": "ID наслова",
  "settings.notificationChannel": "Канал",
  "settings.notificationTest": "Тестирај",
  "settings.notificationTestSuccess": "Пробно обавештење је успешно послато.",
  "settings.notificationTestFailed": "Пробно обавештење није успело.",
  "settings.notificationProviderType": "Тип добављача",
  "settings.notificationNoProviders":
    "Нису инсталирани додаци за обавештења. Прво инсталирајте додатак за обавештења на страници Додаци.",
  "settings.notificationJellyfinSubscriptionHint":
    "„Увоз завршен“ је уобичајени окидач за Jellyfin / Silo скенирање после увоза. Овде су доступни само Jellyfin / Silo догађаји који могу да освеже библиотеку.",
  "settings.notificationEvent.grab": "Издање узето",
  "settings.notificationEvent.download": "Преузимање није успело",
  "settings.notificationEvent.upgrade": "Надоградња увезена",
  "settings.notificationEvent.importComplete": "Увоз завршен",
  "settings.notificationEvent.importRejected": "Увоз одбијен",
  "settings.notificationEvent.rename": "Датотека преименована",
  "settings.notificationEvent.titleAdded": "Наслов додат",
  "settings.notificationEvent.titleDeleted": "Наслов обрисан",
  "settings.notificationEvent.titleMoved": "Наслов премештен",
  "settings.notificationEvent.fileDeleted": "Датотека обрисана",
  "settings.notificationEvent.fileDeletedForUpgrade":
    "Датотека обрисана ради надоградње",
  "settings.notificationEvent.fileRestored": "Датотека враћена",
  "settings.notificationEvent.postProcessingCompleted":
    "Накнадна обрада завршена",
  "settings.notificationEvent.subtitleDownloaded": "Титл преузет",
  "settings.notificationEvent.subtitleSearchFailed":
    "Претрага титлова није успела",
  "settings.notificationEvent.mediaRequestSubmitted": "Захтев за медиј послат",
  "settings.notificationEvent.mediaRequestApproved": "Захтев за медиј одобрен",
  "settings.notificationEvent.mediaRequestRejected": "Захтев за медиј одбијен",
  "settings.notificationEvent.mediaRequestCanceled": "Захтев за медиј отказан",
  "settings.notificationEvent.healthIssue": "Проблем са стањем",
  "settings.notificationEvent.healthRestored": "Стање враћено",
  "settings.notificationEvent.applicationUpdate": "Ажурирање апликације",
  "settings.notificationEvent.manualInteractionRequired":
    "Потребна ручна интервенција",
  "settings.notificationEvent.test": "Пробно обавештење",
  "settings.notificationEvent.listTitleAdded": "Листа је додала наслов",
  "settings.notificationEvent.listRequestSubmitted": "Листа је послала захтев",
  "settings.notificationEvent.listItemHeld": "Ставка листе задржана",
  "settings.notificationEvent.listTitleLeft": "Наслов је напустио листу",
  "settings.notificationEvent.listSyncFailed":
    "Синхронизација листе није успела",
  "settings.notificationEvent.listUnfollowed": "Листа више није праћена",
  "status.notificationChannelCreated": "Канал обавештења је сачуван.",
  "status.notificationChannelUpdated": "Канал обавештења је ажуриран.",
  "status.notificationChannelDeleted": "Канал обавештења {{name}} је обрисан.",
  "status.notificationSubscriptionCreated":
    "Претплата на обавештења је сачувана.",
  "status.notificationSubscriptionUpdated":
    "Претплата на обавештења је ажурирана.",
  "status.notificationSubscriptionDeleted":
    "Претплата на обавештења је обрисана.",
  "status.editingNotificationChannel": "Уређивање канала {{name}}",
  "status.deletingNotificationChannel": "Обрисати канал обавештења {{name}}?",
  "status.editingNotificationSubscription": "Уређивање претплате",
  "status.deletingNotificationSubscription":
    "Обрисати ову претплату на обавештења?",
  "wanted.tabPending": "На чекању",
  "pending.title": "Издања на чекању",
  "pending.noItems": "Нема издања на чекању.",
  "pending.colRelease": "Издање",
  "pending.colScore": "Бодови",
  "pending.colSize": "Величина",
  "pending.colIndexer": "Индексер",
  "pending.colAddedAt": "Додато",
  "pending.colDelayUntil": "Доступно",
  "pending.colReason": "Разлог",
  "pending.colRole": "Улога",
  "pending.role.primary": "Главно",
  "pending.role.fallback": "Резервно",
  "pending.status.needsReview": "Потребан преглед",
  "pending.phase.needsReview": "Преглед",
  "pending.forceGrab": "Узми сада",
  "pending.dismiss": "Одбаци",
  "pending.grabbed": "Издање је узето.",
  "pending.grabRejected":
    "Узимање је одбијено — издање је блокирано или није доступно.",
  "pending.dismissed": "Издање је одбачено.",
  "setup.welcomeTitle": "Добро дошли у Scryer",
  "setup.welcomeDescription": "Подесимо основно да бисте почели.",
  "setup.freshSetup": "Подеси од почетка",
  "setup.freshSetupDescription":
    "Подесите медијске путање, инсталирајте добављаче као што је qBittorrent и додајте клијенте и индексере корак по корак.",
  "setup.importSetup": "Увези из Sonarr / Radarr",
  "setup.importSetupDescription": "Пренесите постојећу конфигурацију у Scryer.",
  "setup.restoreSetup": "Врати из резервне копије",
  "setup.restoreSetupDescription":
    "Отпремите Scryer пакет резервне копије и вратите ову нову инстанцу.",
  "setup.stepPersona": "Персона",
  "setup.stepMediaPaths": "Медијске путање",
  "setup.stepPlugins": "Додаци",
  "setup.stepDownloadClient": "Клијент за преузимање",
  "setup.stepIndexer": "Индексер",
  "setup.stepSummary": "Преглед",
  "setup.stepConnect": "Повезивање",
  "setup.stepRestore": "Враћање",
  "setup.restoreTitle": "Враћање из пакета резервне копије",
  "setup.restoreDropTargetTitle":
    "Превуците и пустите пакет резервне копије овде",
  "setup.restoreDropTargetFormats":
    "Подржане су само шифроване .enc резервне копије.",
  "setup.restoreSelectFile": "Изабери датотеку",
  "setup.restoreClearFile": "Поништи избор",
  "setup.restoreNoFile": "Изаберите пакет резервне копије да наставите.",
  "setup.restorePasswordRequired": "Унесите лозинку пакета пре наставка.",
  "setup.restoreInspect": "Прегледај пакет",
  "setup.restoreApply": "Врати сада",
  "setup.restoreChooseAnother": "Изабери други пакет",
  "setup.restoreSummaryTitle": "Садржај пакета",
  "setup.restoreConfirmDescription":
    "Ово замењује базу података новог подешавања, уписује враћене тајне инстанце и поново покреће Scryer у враћеној инстанци.",
  "setup.restoreRefusal.deadlineExceeded":
    "Враћање је прешло ограничење од једног сата и безбедно је заустављено. Покушајте поново.",
  "setup.restoreRefusal.maintenanceActive":
    "Враћање или опоравак је већ у току. Сачекајте да се заврши.",
  "setup.restoreRefusal.interrupted":
    "Враћање је прекинуто пре завршетка. Покушајте поново.",
  "setup.restoreRefusal.attemptNotFound":
    "Овај покушај враћања више не постоји. Поново покрените враћање.",
  "setup.restoreRefusal.recoveryRequired":
    "Није могло да се потврди да је враћање безбедно. Проверите дневнике сервера пре поновног покушаја.",
  "setup.restoreRefusal.operationInvalid":
    "Захтеви за враћање морају да се шаљу засебно. Поново учитајте страницу и покушајте поново.",
  "setup.restoreRefusal.restartFailed":
    "Враћање је припремљено, али Scryer није могао поново да се покрене у њему. „Поново покушај враћање“ поново покреће рестарт без поновног припремања резервне копије; можете и поново покренути Scryer да бисте завршили.",
  "setup.restoreCreatedAt": "Направљено",
  "setup.restoreSourceVersion": "Изворна верзија",
  "setup.restoreSourceEngine": "Изворни мотор",
  "setup.restoreMigrationKey": "Изворни кључ миграције",
  "setup.restoreTotalRows": "Укупно редова",
  "setup.personaTitle": "Преференције квалитета",
  "setup.personaDescription":
    "Изаберите циљ квалитета и фокус бодовања за сваку врсту садржаја.",
  "setup.facetMovies": "Филмови",
  "setup.facetSeries": "Серије",
  "setup.facetAnime": "Аниме",
  "setup.qualityTarget": "Квалитет",
  "setup.scoringFocus": "Персона",
  "setup.personaBalancedDesc":
    "Разумне подразумеване вредности за већину подешавања. Добар квалитет без јурења ремукс издања.",
  "setup.personaAudiophileDesc":
    "Највећа верност. Даје предност BluRay-у, ремуксу, звуку без губитака, HDR-у и великим датотекама.",
  "setup.personaEfficientDesc":
    "Најбољи квалитет по GB. Даје предност x265, WEB-DL и компактним кодирањима.",
  "setup.personaCompatibleDesc":
    "Пушта се свуда. H.264 уместо H.265, избегава Dolby Vision, широка подршка за уређаје.",
  "setup.pluginsTitle": "Инсталирајте добављаче које желите да користите",
  "setup.pluginsDescription":
    "Неки сервиси, као што је qBittorrent, додају се као додаци пре него што могу да се подесе у Scryer-у.",
  "setup.pluginsBuiltInTitle": "Већ укључено",
  "setup.pluginsBuiltInDescription":
    "NZBGet и SABnzbd су спремни за подешавање без инсталирања ичега додатног.",
  "setup.pluginsAvailableHint":
    "Инсталирајте званичне додатке које планирате да користите на овом хосту. Можете их касније променити у Подешавањима.",
  "setup.pluginsNoneFound":
    "Нису пронађени додаци. Освежите регистар или наставите са уграђеним добављачима.",
  "setup.recommendedHeading": "Препоручено",
  "setup.recommendedHint":
    "Додаци потребни већини подешавања. Инсталирајте оне који одговарају начину на који користите Scryer.",
  "setup.recommendedArchiveTitle": "Распакивање архива",
  "setup.recommendedArchiveReason":
    "Инсталирајте ако користите торенте или преузимате титлове. И једно и друго често стиже спаковано у RAR или ZIP архиве.",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "Титлови",
  "setup.recommendedSubtitlesReason":
    "Инсталирајте ако Scryer управља вашим титловима. Enhanced Sync усклађује титлове са видеом, OpenSubtitles покрива филмове и ТВ, а Jimaku и AnimeTosho покривају аниме.",
  "setup.recommendedAdvancedIndexersTitle": "Напредни индексери",
  "setup.recommendedAdvancedIndexersReason":
    "Инсталирајте ако користите сложеније Prowlarr индексере, оне изграђене на његовом Cardigann мотору.",
  "setup.recommendedMediaServerTitle": "Медијски сервер",
  "setup.recommendedMediaServerReason":
    "Освежава ваш медијски сервер када Scryer нешто увезе. Изаберите онај који користите.",
  "setup.rulePacksHeading": "Пакети правила",
  "setup.rulePacksHint":
    "Правила бодовања заједнице која помажу Scryer-у да изабере најбоље издање. Можете их касније подесити у Подешавања → Правила.",
  "setup.rulePackTrashTitle": "TRaSH Guides",
  "setup.rulePackTrashReason":
    "Бодује издања према препорукама TRaSH Guides за групе издања, звук, HDR, величину и нежељена издања.",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "Укључите ако сакупљате аниме. Даје предност издањима која SeaDex наводи као најбоља доступна.",
  "setup.rulePackUnavailable":
    "Тренутно није доступно. Освежите регистар да покушате поново.",
  "setup.otherPluginsHeading": "Још додатака",
  "setup.mediaPathsTitle": "Где се чувају ваши медији?",
  "setup.mediaPathsDescription":
    "Поставите коренске фасцикле у којима ће Scryer организовати ваше филмове и серије.",
  "setup.moviesPath": "Путања филмова",
  "setup.seriesPath": "Путања серија",
  "setup.animePath": "Путања анимеа",
  "setup.optional": "(опционо)",
  "setup.browse": "Прегледај",
  "setup.addMediaFolder": "Додај фасциклу",
  "setup.removeMediaFolder": "Уклони фасциклу",
  "setup.mediaPathsNoneChosen":
    "Нису изабране фасцикле, па ова библиотека задржава фасцикле које има.",
  "setup.mediaPathNotReachable": "Још није доступно",
  "setup.mediaPathsNotReachableWarning":
    "Неке медијске путање још нису доступне. Сачуване су и могу се касније променити у Подешавањима.",
  "setup.mediaPathsStoredRootsLoaded":
    "Сачуване фасцикле ваших библиотека су учитане и замениле су листу. Прегледајте фасцикле, па поново притисните Даље.",
  "setup.mediaPathsVerificationUnavailable":
    "Ове путање нису могле да се провере. Можете наставити и касније их променити у Подешавањима.",
  "setup.downloadClientTitle": "Додајте клијент за преузимање",
  "setup.downloadClientDescription":
    "Scryer шаље преузимања вашем жељеном клијенту. Додаци инсталирани у претходном кораку појавиће се овде.",
  "setup.indexerTitle": "Додајте индексер",
  "setup.indexerDescription":
    "Индексери пружају базу издања коју Scryer претражује.",
  "setup.summaryTitle": "Све је спремно",
  "setup.summaryDescription":
    "Ево шта сте подесили. Било шта од овога можете касније променити у Подешавањима.",
  "setup.summaryPersona": "Персона",
  "setup.summaryMediaPaths": "Медијске путање",
  "setup.summaryDownloadClient": "Клијент за преузимање",
  "setup.summaryIndexer": "Индексер",
  "setup.next": "Даље",
  "setup.back": "Назад",
  "setup.finish": "Заврши подешавање",
  "setup.importOnly": "Само увези",
  "setup.importAndScan": "Увези и скенирај",
  "setup.connectionSuccess": "Веза је успешна",
  "setup.connectionFailed": "Веза није успела",
  "setup.saved": "Сачувано",
  "setup.required": "Ово поље је обавезно",
  "setup.skip": "Прескочи",
  "setup.skipSetup": "Прескочи цело подешавање",
  "setup.skipping": "Прескакање…",
  "setup.findApiKey": "Пронађите свој API кључ",
  "setup.connectAndScan": "Повежи и скенирај",
  "setup.connectError": "Веза није успела",
  "setup.connected": "повезано",
  "setup.notSupported": "Није подржано",
  "setup.importing": "Увоз…",
  "setup.summaryImportedClients": "Увезени клијенти за преузимање",
  "setup.summaryImportedIndexers": "Увезени индексери",
  "setup.monitorWarmupTitle": "Припрема увоза стања праћења",
  "setup.monitorWarmupDescription":
    "Scryer у позадини преузима статус праћења да би последњи корак увоза био бржи.",
  "setup.monitorWarmupQueued": "Чекање детаља о напретку…",
  "setup.monitorWarmupLoadingIndexers": "Откривање индексера",
  "setup.monitorWarmupLoadingMovies": "Учитавање филмова",
  "setup.monitorWarmupLoadingSeries": "Учитавање серија",
  "setup.monitorWarmupLoadingEpisodes": "Учитавање епизода",
  "setup.monitorWarmupBuildingSnapshot": "Прављење снимка",
  "setup.monitorWarmupReady": "Спремно",
  "setup.monitorWarmupFailed":
    "Припрема у позадини је наишла на грешку. Scryer ће поново покушати када покренете увоз.",
  "setup.monitorWarmupCanceled":
    "Припрема у позадини је отказана. Scryer ће је поново покренути ако буде потребно.",
  "setup.importFinalizeFailed":
    "Scryer није могао да доврши припрему стања праћења за овај увоз.",
  "setup.apiKeyMasked":
    "Sonarr/Radarr скрива овај API кључ. Унесите га ручно да наставите увоз:",
  "setup.stepLibraries": "Библиотеке",
  "setup.stepQuality": "Квалитет",
  "setup.stepSources": "Извори",
  "setup.continue": "Настави",
  "setup.finishImport": "Заврши увоз",
  "setup.connectMultiTitle": "Повежите се са Sonarr, Radarr и Prowlarr",
  "setup.connectMultiDescription":
    "Додајте URL и API кључ за сваку инстанцу из које Scryer треба да преузима. Можете повезати више од једне сваке врсте — потребна је бар једна.",
  "setup.librariesTitle": "Библиотеке и мапирање",
  "setup.librariesDescription":
    "Направите библиотеку за сваки начин на који желите да разврстате садржај, па мапирајте сваки изворни корен у њу.",
  "setup.qualityPersonaTitle": "Квалитет и персона",
  "setup.qualityPersonaDescription":
    "Изаберите профил квалитета и персону подешавања за сваку библиотеку коју сте мапирали.",
  "setup.sourcesTitle": "Клијенти и индексери",
  "setup.sourcesDescription":
    "Изаберите које клијенте за преузимање и индексере желите да пренесете.",
  "setup.importReadyTitle": "Спремно за увоз",
  "setup.importReadyDescription":
    "Прегледајте све пре него што га Scryer увезе.",
  "setup.addInstance": "Додај {{product}}",
  "setup.instanceName": "Име инстанце",
  "setup.unnamedInstance": "Неименована инстанца",
  "setup.removeInstance": "Уклони инстанцу",
  "setup.testing": "Тестирање…",
  "setup.couldntConnect": "Повезивање није успело",
  "setup.enterUrlAndKey": "Унесите URL и API кључ за проверу",
  "setup.apiKeyHelpHint": "Settings → General",
  "setup.secretDraftOtherUserWarning":
    "Други корисник има сачуван нацрт увоза. Уношење ваших кључева овде замениће његове сачуване акредитиве.",
  "setup.sourceRoots": "Изворни корени",
  "setup.addSourceRoot": "Додај изворни корен",
  "setup.chooseFolder": "Изабери фасциклу…",
  "setup.unmappedCountOne": "1 немапиран",
  "setup.unmappedCountMany": "Немапирано: {{count}}",
  "setup.allRootsMapped":
    "Сви изворни корени су мапирани — превуците један назад овде да поништите доделу",
  "setup.dragRootIntoLibrary": "Превуците сваки корен у библиотеку",
  "setup.dropRootsHere": "Пустите корене овде",
  "setup.removeSourceRoot": "Уклони изворни корен",
  "setup.manualRootPathAria": "Ручна путања изворног корена",
  "setup.renameLibraryAria": "Преименуј {{name}}",
  "setup.previewLoading": "Учитавање изворних корена из ваших инстанци…",
  "setup.previewError": "Изворни корени нису могли да се учитају.",
  "setup.retry": "Покушај поново",
  "setup.noCompatibleLibrary": "Још нема компатибилне библиотеке.",
  "setup.createFacetLibrary": "Направи библиотеку: {{facet}}",
  "setup.addLibrary": "Додај библиотеку",
  "setup.newLibraryFor": "Нова библиотека за…",
  "setup.cancel": "Откажи",
  "setup.renameLibrary": "Преименуј",
  "setup.renameInstance": "Преименуј",
  "setup.deleteLibrary": "Обриши библиотеку",
  "setup.remap": "Поново мапирај",
  "setup.assignToLibrary": "Додели библиотеци",
  "setup.moveToAnotherLibrary": "Премести у другу библиотеку",
  "setup.assignSheetTitle": "Додели библиотеци",
  "setup.moveToUnassigned": "Премести у недодељено",
  "setup.noPathSet": "(путања није постављена)",
  "setup.remapTitle": "Поново мапирај путању",
  "setup.remapExplain":
    "Scryer чува путању коју {{instance}} пријављује као порекло, да би могао исправно поново да примени статус праћења. Ако се те датотеке налазе на другој путањи на Scryer хосту, поставите је испод.",
  "setup.remapAsReported": "Како извор пријављује",
  "setup.remapScryerHostPath": "Путања на Scryer хосту",
  "setup.remapResetToSource": "Врати на извор",
  "setup.remapSave": "Сачувај мапирање",
  "setup.mappedPathValidationChecking":
    "Провера да ли Scryer може да приступи свакој мапираној изворној путањи…",
  "setup.invalidMappedPathTitle":
    "Scryer не може да приступи овој мапираној изворној путањи",
  "setup.invalidMappedPathsTitle":
    "Scryer не може да приступи мапираним изворним путањама ({{count}})",
  "setup.invalidMappedPathsHelp":
    "Ови корени су додељени, али њихове путање нису видљиве Scryer-у. Пре наставка поново мапирајте сваки на одговарајућу фасциклу на Scryer хосту.",
  "setup.remapInvalidRootAria": "Поново мапирај {{name}} са {{path}}",
  "setup.library": "Библиотека",
  "setup.qualityProfile": "Профил квалитета",
  "setup.persona": "Персона",
  "setup.qualityNoLibraries":
    "Мапирајте бар један изворни корен у библиотеку да бисте поставили њен квалитет.",
  "setup.persona.balanced.name": "Уравнотежено",
  "setup.persona.balanced.desc": "Солидан квалитет уз разумну величину",
  "setup.persona.audiophile.name": "Аудиофил",
  "setup.persona.audiophile.desc": "Највећа верност, веће датотеке",
  "setup.persona.efficient.name": "Ефикасно",
  "setup.persona.efficient.desc": "Мања кодирања, штеди диск",
  "setup.persona.compatible.name": "Компатибилно",
  "setup.persona.compatible.desc":
    "Погодно за директну репродукцију, широка подршка",
  "setup.downloadClients": "Клијенти за преузимање",
  "setup.indexers": "Индексери",
  "setup.merged": "СПОЈЕНО",
  "setup.from": "ИЗ",
  "setup.passwordRequired": "Лозинка је обавезна.",
  "setup.indexerApiKeyHelpLink": "Пронађите API кључ свог индексера",
  "setup.provenanceSource": "Извор",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "Учитавање клијената и индексера…",
  "setup.duplicatesMerged": "Дупликати спојени између инстанци",
  "setup.summaryLibraries": "Библиотеке",
  "setup.summaryLibrariesDetail": "У филмовима, серијама и анимеу",
  "setup.summaryInstancesConnected": "Повезане инстанце",
  "setup.summaryInstancesConnectedDetail":
    "{{sonarr}} Sonarr · {{radarr}} Radarr",
  "setup.summaryRootsMapped": "Мапирани изворни корени",
  "setup.summaryRootsMappedDetail": "Усмерено у Scryer библиотеку",
  "setup.summaryPathsRemapped": "Поново мапиране путање",
  "setup.summaryPathsRemappedDetail": "Порекло задржано за статус праћења",
  "setup.summaryClientsMerged": "Спојено између инстанци",
  "setup.summaryIndexersEnabled": "Подржано и укључено",
  "setup.sourceImportProgress": "Увоз извора",
  "setup.sourceImportInvalidRequest":
    "Изабрани извор није доступан. Освежите откривање извора и поново га изаберите.",
  "setup.sourceImportSelectionChanged":
    "Послати избори извора су фиксни. Поново покушајте неуспеле изворе из Прегледа.",
  "setup.sourceImportNotOwned": "Овај увоз извора није доступан вашем налогу.",
  "setup.sourceImportQueueFull":
    "Капацитет увоза извора је попуњен. Покушајте поново када се заврши други увоз.",
  "setup.sourceImportActive": "Овај увоз извора је још у току.",
  "setup.sourceImportNotRetryable":
    "Само неуспели или прекинути извори могу поново да се покушају или прескоче.",
  "setup.sourceImportUnresolved":
    "Поново покушајте или изричито прескочите нерешене изворе пре завршетка подешавања.",
  "setup.sourceImportCredentialRequired":
    "Унесите акредитив извора пре наставка.",
  "setup.sourceImportConfigConflict":
    "Резервисана конфигурација се променила. Прегледајте извор пре поновног покушаја.",
  "setup.sourceImportSourceNotReady":
    "Сачекајте да се откривање извора заврши пре наставка.",
  "setup.sourceImportResume": "Поново се повежи са напретком",
  "setup.sourceImportLoading": "Учитавање напретка увоза извора",
  "setup.sourceImportCredential": "Исправљени акредитив за {{name}}",
  "setup.sourceImportRetry": "Поново покушај неуспеле изворе",
  "setup.sourceImportSkip": "Прескочи овај извор",
  "setup.sourceImportItemFailed":
    "Проверите везу и акредитиве, па покушајте поново или прескочите.",
  "setup.sourceImportState.queued": "У реду",
  "setup.sourceImportState.installing": "Инсталирање добављача",
  "setup.sourceImportState.checking": "Провера везе",
  "setup.sourceImportState.saving": "Чување конфигурације",
  "setup.sourceImportState.succeeded": "Увезено",
  "setup.sourceImportState.failed": "Неуспело",
  "setup.sourceImportState.interrupted": "Прекинуто",
  "setup.sourceImportState.skipped": "Прескочено",
  "setup.fetchingMonitoredStatus": "Преузимање статуса праћења…",
  "setup.fetchingMonitoredStatusDetail":
    "У позадини се преузима стање праћења сваког наслова из ваших инстанци.",
  "setup.monitoredStatusSynced": "Статус праћења је синхронизован",
  "setup.monitoredStatusSyncedDetail":
    "Стање праћења сваког наслова је преузето из ваших инстанци.",
  "setup.importGateHint":
    "Увоз не може да се заврши док се синхронизација статуса праћења не доврши.",
  "setup.importGateDoneHint": "Готово — сада можете да завршите увоз.",
  "setup.titlesFetched": "Наслови: {{fetched}} / {{total}}",
  "setup.importWarmupFailedTitle": "Синхронизација статуса праћења није успела",
  "setup.importWarmupFailedDetail":
    "Scryer није могао да доврши преузимање стања праћења из ваших инстанци. Проверите везе и покушајте поново.",
  "setup.importWarmupRetrying": "Поновно покретање синхронизације…",
  "setup.importWarmupSessionExpiredTitle": "Припрема увоза је истекла",
  "setup.importWarmupSessionExpired":
    "Припрема увоза више није доступна — Scryer се можда поново покренуо или је предуго био неактиван. Поново се повежите са инстанцама да започнете нови увоз.",
  "setup.importReconnect": "Поново се повежи",
  "setup.applyingImport": "Примена увоза…",
  "setup.applyingImportDetail":
    "Увезено стање праћења се уписује у ваше библиотеке. Ово наставља да ради и ако напустите страницу.",
  "setup.importApplied": "Увоз је примењен",
  "setup.importAppliedDetail":
    "Стање праћења сваког увезеног наслова је уписано у ваше библиотеке.",
  "setup.importFinalizeFailedTitle": "Завршавање увоза није успело",
  "setup.importFileEvidence":
    "{{source}} је дао детаље издања за датотеке — директно: {{direct}}, преко историје преузимања: {{history}}.",
  "setup.importFileEvidencePartial":
    "Неки детаљи датотека или историја преузимања нису могли да се прочитају. Скенирање ће користити доступне детаље издања.",
  "settings.libraryScanArrEvidence":
    "Детаљи издања за датотеке — из Arr датотека: {{direct}}, из повезане историје: {{history}}. Прескочени сукоби: {{conflicts}}.",
  "setup.titlesApplied": "Наслови: {{applied}} / {{total}}",
  "setup.importUnmappedRootsNotice":
    "Неким откривеним изворним фасциклама још је потребна библиотека. Вратите се на корак Библиотеке да их мапирате пре завршетка.",
  "settings.runSetupWizard": "Покрени чаробњак за подешавање",
  "history.title": "Историја",
  "history.empty": "Нема догађаја у историји",
  "history.loadError": "Историја није могла да се учита.",
  "history.retry": "Покушај поново",
  "history.event": "Догађај",
  "history.initial": "Почетно",
  "history.upgrade": "Надоградња",
  "history.prospectiveEpisodes": "Предстојеће епизоде",
  "history.titleColumn": "Наслов",
  "history.date": "Датум",
  "history.actor": "Извршилац",
  "history.allEvents": "Сви догађаји",
  "history.eventTypes": "Типови догађаја",
  "history.eventTypesSelected": "Типови догађаја: {{count}}",
  "history.grabbed": "Узето",
  "history.downloadFailed": "Преузимање неуспело",
  "history.blocklisted": "Блокирано",
  "history.scanned": "Скенирано",
  "history.imported": "Увезено",
  "history.importFailed": "Увоз неуспео",
  "history.importSkipped": "Увоз прескочен",
  "history.importRejectedByRule": "Одбијено правилом",
  "history.downloadCompleted": "Преузето",
  "history.fileUpgraded": "Надограђено",
  "history.fileRecycled": "Премештено у корпу",
  "history.fileDeleted": "Обрисано",
  "history.fileRestored": "Враћено",
  "history.markedBad": "Означено као лоше",
  "history.fileRenamed": "Преименовано",
  "history.titleMoved": "Премештено",
  "history.rematched": "Поново упарено",
  "history.seedingStarted": "Донирање",
  "history.seedingCompleted": "Донирање завршено",
  "history.subtitleDownloaded": "Титл преузет",
  "history.subtitleFailed": "Титл неуспео",
  "history.subtitleDeleted": "Титл обрисан",
  "history.subtitleBlocklisted": "Титл блокиран",
  "history.downloadIgnored": "Занемарено",
  "history.downloadMissing": "Није видљиво у клијенту",
  "history.actions": "Радње",
  "history.expandDetails": "Прошири детаље догађаја",
  "history.collapseDetails": "Скупи детаље догађаја",
  "history.collectionId": "ID колекције",
  "history.episodeCountSingle": "1 епизода",
  "history.episodeCountMultiple": "{{count}} епизода",
  "history.episodeCountMultiple.one": "{{count}} епизода",
  "history.episodeCountMultiple.few": "{{count}} епизоде",
  "history.unknownEvent": "Непознато",
  "history.noMore": "Нема више догађаја",
  "history.pageRange": "{{start}}–{{end}}",
  "history.loadMore": "Учитај још",
  "history.placement": "Смештај",
  "history.placementHardLink": "Чврста веза",
  "history.placementCopy": "Копирано",
  "history.placementSymlink": "Симболичка веза",
  "history.placementRenamed": "Премештено на место",
  "history.placementAlreadyPresent": "Већ у библиотеци",
  "history.linkFallbackFailed": "Копирано јер чврста веза није успела",
  "history.linkFallbackNotPossible":
    "Копирано јер чврста веза овде није могућа",
  "history.linkFallbackUnverifiable":
    "Копирано јер чврста веза није могла да се провери",
  "history.linkFallbackError": "грешка {{code}}",
  "indexerErrors.title": "Историја грешака индексера",
  "indexerErrors.scopedTitle": "{{indexer}} — историја грешака",
  "indexerErrors.history": "Историја грешака",
  "indexerErrors.refresh": "Освежи",
  "indexerErrors.retry": "Покушај поново",
  "indexerErrors.loading": "Учитавање грешака индексера…",
  "indexerErrors.loadingResponse": "Учитавање забележеног одговора…",
  "indexerErrors.loadMore": "Учитај још",
  "indexerErrors.noMore": "Нема више забележених одговора",
  "indexerErrors.loadError":
    "Историја грешака индексера није могла да се учита.",
  "indexerErrors.detailLoadError": "Забележени одговор није могао да се учита.",
  "indexerErrors.detailMissing": "Овај забележени одговор више није доступан.",
  "indexerErrors.empty":
    "У последњих 30 дана нису забележене грешке индексера.",
  "indexerErrors.retentionNotice":
    "Грешке индексера се чувају 30 дана. HTTP одговори садрже забележена заглавља и тело; за грешке преноса чува се само дијагностика.",
  "indexerErrors.occurred": "Догодило се",
  "indexerErrors.indexer": "Индексер",
  "indexerErrors.operation": "Операција",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "Класификација",
  "indexerErrors.message": "Порука",
  "indexerErrors.contentType": "Тип садржаја",
  "indexerErrors.providerCode": "Код добављача {{code}}",
  "indexerErrors.expand": "Прошири забележени одговор",
  "indexerErrors.collapse": "Скупи забележени одговор",
  "indexerErrors.response": "Забележени HTTP одговор",
  "indexerErrors.noHttpResponse":
    "HTTP одговор није примљен; за ову грешку преноса постоје само дијагностички детаљи.",
  "indexerErrors.headers": "Заглавља одговора",
  "indexerErrors.noHeaders": "Заглавља одговора нису забележена.",
  "indexerErrors.body": "Тело одговора",
  "indexerErrors.formatted": "Форматирано",
  "indexerErrors.raw": "Сирово",
  "indexerErrors.redacted": "[уклоњено пре чувања]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "Преглед је ограничен на први 1 MiB од {{size}}. Преузмите цело тело да прегледате све забележене бајтове.",
  "indexerErrors.emptyBody": "Тело одговора је празно.",
  "indexerErrors.binaryBody":
    "Овај одговор од {{size}} није исправан UTF-8. Преузмите га да прегледате забележене бајтове.",
  "indexerErrors.downloadFullBody": "Преузми цело тело",
  "settings.autoBackupsTitle": "Аутоматске резервне копије",
  "settings.autoBackupsDisabledMissingKeyToastTitle":
    "Аутоматске резервне копије су искључене",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "Аутоматске резервне копије сада захтевају сачуван кључ резервне копије. Отворите Резервне копије да поставите кључ и поново их укључите.",
  "settings.autoBackupsDisabledMissingKeyToastAction": "Отвори Резервне копије",
  "settings.autoBackupsTime": "Време дневне резервне копије",
  "settings.autoBackupsHour": "Сат",
  "settings.autoBackupsMinute": "Минут",
  "settings.autoBackupsNextRun": "Следећа аутоматска резервна копија",
  "settings.autoBackupsNextRunNeedsKey": "Искључено (прво сачувајте лозинку)",
  "settings.autoBackupsKeyLabel": "Кључ аутоматске резервне копије",
  "settings.autoBackupsKeyHelpLabel": "О кључу аутоматске резервне копије",
  "settings.autoBackupsSetKey": "Постави кључ аутоматске резервне копије",
  "settings.autoBackupsKeyAlreadySetHint":
    "(кључ резервне копије је већ постављен)",
  "settings.autoBackupsKeyCleared": "Кључ резервне копије је обрисан.",
  "settings.autoBackupsClearKeyTitle": "Обрисати кључ резервне копије?",
  "settings.autoBackupsClearKeyConfirm":
    "Сачувани кључ аутоматске резервне копије биће уклоњен. Постојеће резервне копије направљене њиме и даље га захтевају за враћање.",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "Сачувани кључ аутоматске резервне копије биће уклоњен, а аутоматске резервне копије искључене док се не сачува нови кључ. Постојеће резервне копије направљене њиме и даље га захтевају за враћање.",
  "settings.autoBackupsKeyClearedBackupsOff":
    "Кључ резервне копије је обрисан. Аутоматске резервне копије су искључене док се не сачува нови кључ.",
  "settings.autoBackupsKeyHelp":
    "Оставите поље празно да задржите постојећи сачувани кључ. Унесите нову вредност од најмање {{count}} знакова који нису размаци да га замените.",
  "settings.autoBackupsKeyHelp.one":
    "Оставите поље празно да задржите постојећи сачувани кључ. Унесите нову вредност од најмање {{count}} знака који није размак да га замените.",
  "settings.autoBackupsKeyHelp.few":
    "Оставите поље празно да задржите постојећи сачувани кључ. Унесите нову вредност од најмање {{count}} знака који нису размаци да га замените.",
  "settings.autoBackupsKeyRequired":
    "Аутоматске резервне копије захтевају сачуван кључ резервне копије од најмање {{count}} знакова који нису размаци.",
  "settings.autoBackupsKeyRequired.one":
    "Аутоматске резервне копије захтевају сачуван кључ резервне копије од најмање {{count}} знака који није размак.",
  "settings.autoBackupsKeyRequired.few":
    "Аутоматске резервне копије захтевају сачуван кључ резервне копије од најмање {{count}} знака који нису размаци.",
  "settings.autoBackupsKeyTooShort":
    "Кључеви аутоматске резервне копије морају имати најмање {{count}} знакова који нису размаци.",
  "settings.autoBackupsKeyTooShort.one":
    "Кључеви аутоматске резервне копије морају имати најмање {{count}} знак који није размак.",
  "settings.autoBackupsKeyTooShort.few":
    "Кључеви аутоматске резервне копије морају имати најмање {{count}} знака који нису размаци.",
  "settings.autoBackupsShowKey": "Прикажи кључ аутоматске резервне копије",
  "settings.autoBackupsHideKey": "Сакриј кључ аутоматске резервне копије",
  "settings.autoBackupsSaved":
    "Подешавања аутоматских резервних копија су сачувана.",
  "settings.backupLocationTitle": "Локација резервних копија",
  "settings.backupLocationCustomPath": "Фасцикла резервних копија",
  "settings.backupLocationBrowse": "Прегледај",
  "settings.backupLocationEffectivePath": "Резервне копије се чувају у",
  "settings.backupLocationReset": "Користи подразумевано",
  "settings.backupLocationResetTitle":
    "Користити подразумевану фасциклу резервних копија?",
  "settings.backupLocationResetConfirm":
    "Нове резервне копије ће се чувати у {{path}}. Постојеће резервне копије остају где јесу и сакривене су док се не вратите.",
  "settings.backupLocationPickerTitle": "Изаберите фасциклу резервних копија",
  "settings.backupLocationSaved": "Локација резервних копија је сачувана.",
  "settings.backupsEmpty": "Још нису направљене резервне копије.",
  "settings.backupsCreate": "Направи резервну копију",
  "settings.backupsCreateTitle": "Направи пакет резервне копије",
  "settings.backupsCreateDescription":
    "Заштитите ову резервну копију лозинком. Иста лозинка је потребна при враћању.",
  "settings.backupsConfirmPassword": "Потврди лозинку",
  "settings.backupsPasswordMismatch": "Лозинке се не подударају",
  "settings.backupsQueued": "Прављење резервне копије је покренуто у позадини.",
  "settings.backupsDeletedCount": "Обрисане резервне копије: {{count}}.",
  "settings.backupsDeleteFailedCount":
    "Резервне копије које нису могле да се обришу: {{count}}.",
  "settings.backupsCreating": "Прављење",
  "settings.backupsReady": "Спремно",
  "settings.backupsInvalid": "Неважеће",
  "settings.backupsFailed": "Неуспело",
  "settings.backupsEncrypted": "Шифровано",
  "settings.backupsPlaintext": "Нешифровано",
  "settings.backupsManual": "Ручно",
  "settings.backupsAutomatic": "Аутоматски",
  "settings.backupsDownload": "Преузми",
  "settings.backupsDelete": "Обриши",
  "settings.backupsDeleteConfirm":
    "Обрисати овај пакет резервне копије са сервера? Преузете копије неће бити погођене.",
  "settings.backupsDeleteSelected": "Обриши изабрано",
  "settings.backupsDeleteSelectedConfirm":
    "Обрисати изабране пакете резервних копија ({{count}}) са сервера? Преузете копије неће бити погођене.",
  "settings.backupsSelect": "Изабери {{name}}",
  "settings.backupsSelectAll": "Изабери све резервне копије",
  "settings.unsavedBackupChangesTitle":
    "Несачувана подешавања резервних копија",
  "settings.unsavedBackupChangesConfirm":
    "Имате несачуване измене подешавања резервних копија. Напустити без чувања?",
  "settings.recycleBin": "Корпа за отпатке",
  "settings.recycleBinEnabled": "Укључи корпу за отпатке",
  "settings.recycleBinEnabledHelp":
    "Обрисане и замењене медијске датотеке премештају се у корпу за отпатке пре трајног уклањања.",
  "settings.recycleBinEnabledReadonly":
    "Статусом корпе за отпатке управљају корисници који могу да управљају конфигурацијом.",
  "settings.recycleBinPath": "Фасцикла корпе за отпатке",
  "settings.recycleBinPathPlaceholder":
    ".scryer-recycle у сваком корену библиотеке",
  "settings.recycleBinPathHelp":
    "Оставите празно да се користи фасцикла .scryer-recycle унутар сваког корена библиотеке. Прилагођена фасцикла мора бити апсолутна путања изван свих корена библиотека.",
  "settings.recycleBinPathFilesystemWarning":
    "Држите фасциклу на истом систему датотека као медије. На другом систему датотека, премештање у корпу копира сваку датотеку па брише оригинал, што је спорије и прекида чврсте везе дељене са клијентом за преузимање.",
  "settings.recycleBinPathExistingItems":
    "Промена фасцикле премешта ставке које су већ у корпи у нову фасциклу. Ставка која не може да се премести остаје у претходној фасцикли и наводи се овде после чувања.",
  "settings.recycleBinRetentionDays": "Чувај датотеке у корпи (дана)",
  "settings.recycleBinRetentionDaysHelp":
    "Датотеке у корпи се трајно бришу после оволико дана.",
  "settings.recycleBinRetentionDaysInvalid":
    "Унесите цео број дана од {{min}} до {{max}}.",
  "settings.recycleBinEffectivePaths": "Обрисане датотеке тренутно иду у:",
  "settings.recycleBinNoEffectivePaths": "Још нису подешени корени библиотека.",
  "settings.recycleBinValidationError":
    "Аутоматско чишћење је паузирано док се ово не исправи: {{error}}",
  "settings.recycleBinSection": "Управљање медијским датотекама у корпи",
  "settings.recycleBinLibraryFilter": "Библиотеке",
  "settings.recycleBinEmpty": "Корпа за отпатке је празна.",
  "settings.recycleBinNoManageableLibraries":
    "Нема библиотека доступних за управљање ставкама у корпи за отпатке.",
  "settings.recycleBinRestore": "Врати",
  "settings.recycleBinDelete": "Обриши",
  "settings.recycleBinEmptyAll": "Испразни корпу за отпатке",
  "settings.recycleBinEmptyConfirm":
    "Трајно обрисати ставке у тренутном приказу корпе за отпатке ({{count}})? Ово не може да се опозове.",
  "settings.recycleBinReason": "Разлог",
  "settings.recycleBinSize": "Величина",
  "settings.recycleBinRecycled": "Премештено у корпу",
  "settings.recycleBinScheduledDeletion": "Заказано брисање",
  "settings.recycleBinFilterPlaceholder":
    "Филтрирај по имену датотеке или наслова",
  "settings.recycleBinFilterAria":
    "Филтрирај датотеке у корпи по имену датотеке или наслова",
  "settings.recycleBinSelectedCount": "Изабрано: {{count}}",
  "settings.recycleBinRestoreSelected": "Врати изабрано",
  "settings.recycleBinDeleteSelected": "Обриши изабрано",
  "settings.recycleBinClearSelection": "Поништи избор",
  "settings.recycleBinNoFilterMatches":
    "Ниједна датотека у корпи не одговара овом филтеру.",
  "settings.recycleBinSelectAllFiltered":
    "Изабери све филтриране датотеке у корпи",
  "settings.recycleBinSelectTitle": "Изабери {{title}}",
  "settings.recycleBinSelectFile": "Изабери {{name}}",
  "settings.recycleBinUnassociatedFiles": "Неповезане датотеке",
  "settings.recycleBinHistory": "Повезана историја наслова",
  "settings.recycleBinHistoryFor": "Прикажи повезану историју за {{name}}",
  "settings.recycleBinHistoryEmpty":
    "У овој инстанци нема повезане историје. Наслов или догађаји можда не постоје, или је ставка старија од сачуваних веза датотека и прибављања.",
  "settings.recycleBinHistoryTruncated":
    "Овај преглед приказује до 50 повезаних догађаја из последњих 5.000 догађаја прибављања и датотека за наслов. Старија повезана историја можда није укључена.",
  "settings.recycleBinFileCountOne": "{{count}} датотека",
  "settings.recycleBinFileCountOther": "{{count}} датотека",
  "settings.recycleBinFileCountOther.one": "{{count}} датотека",
  "settings.recycleBinFileCountOther.few": "{{count}} датотеке",
  "settings.recycleBinBatchLimit":
    "Највише датотека из корпе које могу да се изаберу одједном: {{count}}.",
  "settings.recycleBinRestoreQueuedOne":
    "Враћање {{count}} датотеке из корпе је стављено у ред.",
  "settings.recycleBinRestoreQueuedOther":
    "Враћање датотека из корпе стављено у ред: {{count}}.",
  "settings.recycleBinDeleteQueuedOne":
    "Брисање {{count}} датотеке из корпе је стављено у ред.",
  "settings.recycleBinDeleteQueuedOther":
    "Брисање датотека из корпе стављено у ред: {{count}}.",
  "settings.recycleBinRestoreSelectedTitle": "Враћање датотека из корпе",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} одредиште је заузето. Изаберите да ли да задржите обе датотеке или да тренутну датотеку преместите у корпу за отпатке пре враћања.",
  "settings.recycleBinRestoreOccupiedOther":
    "Заузета одредишта: {{count}}. Изаберите да ли да задржите обе датотеке или да тренутну датотеку преместите у корпу за отпатке пре враћања.",
  "settings.recycleBinRestoreDescriptionOne":
    "Врати {{count}} изабрану датотеку на њену изворну путању.",
  "settings.recycleBinRestoreDescriptionOther":
    "Врати изабране датотеке ({{count}}) на њихове изворне путање.",
  "settings.recycleBinRestoreBadFileOne":
    "1 ставка је датотека означена као лоша за свој наслов.",
  "settings.recycleBinRestoreBadFileOther":
    "Ставке које су датотеке означене као лоше за своје наслове: {{count}}.",
  "settings.recycleBinRestoreClearBadFiles":
    "Ипак их врати и уклони ознаку. За ово је потребна дозвола за управљање тим насловима.",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "Трајно ће се обрисати {{count}} изабрана датотека из корпе. Ово не може да се опозове.",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "Трајно ће се обрисати изабране датотеке из корпе ({{count}}). Ово не може да се опозове.",
  "settings.recycleBinKeepBothAndRestore": "Задржи обе и врати",
  "settings.recycleBinReplaceExistingAndRestore": "Замени постојећу и врати",
  "settings.recycleBinKeepBoth": "Задржи обе",
  "settings.recycleBinKeepBothDescription":
    "Враћа конфликтне датотеке са суфиксом -restored.",
  "settings.recycleBinReplaceExisting": "Замени постојећу",
  "settings.recycleBinReplaceExistingDescription":
    "Премешта сваку тренутну датотеку у корпу за отпатке, па враћа изабрану датотеку на њено место.",
  "status.recycleBinSettingsSaved": "Подешавања корпе за отпатке су сачувана.",
  "settings.recycleBinRelocatedOne":
    "{{count}} ставка из корпе је премештена у нову фасциклу.",
  "settings.recycleBinRelocatedOther":
    "Ставке из корпе премештене у нову фасциклу: {{count}}.",
  "settings.recycleBinRelocationFailedOne":
    "{{count}} ставка из корпе није могла да се премести:",
  "settings.recycleBinRelocationFailedOther":
    "Ставке из корпе које нису могле да се преместе ({{count}}):",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "Подешавања корпе за отпатке су сачувана, али неке ставке из корпе нису могле да се преместе.",
  "appUpgrade.title": "Надоградња апликације",
  "appUpgrade.subtitle": "Управљање верзијом и надоградњом",
  "appUpgrade.upgradeNow": "Надогради сада",
  "appUpgrade.confirmTitle": "Надоградити апликацију?",
  "appUpgrade.confirmDescription": "Надоградити на {{version}}?",
  "appUpgrade.confirmAction": "Покрени надоградњу",
  "appUpgrade.restartNotice":
    "Scryer ће се поново покренути током ове надоградње.",
  "appUpgrade.uacNotice":
    "Windows ће приказати локални упит за повишене дозволе.",
  "appUpgrade.startFailed": "Надоградња није могла да се покрене.",
  "appUpgrade.targetChanged":
    "Доступно ажурирање се променило. Прегледајте га и покушајте поново.",
  "appUpgrade.loading": "Учитавање статуса надоградње…",
  "appUpgrade.currentVersion": "Тренутна верзија",
  "appUpgrade.availableVersion": "Доступна верзија",
  "appUpgrade.noUpdate": "Нема доступног ажурирања",
  "appUpgrade.installationKind": "Врста инсталације",
  "appUpgrade.managementOwner": "Управља надоградњом",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "Администратор",
  "appUpgrade.eligibility": "Могућност надоградње",
  "appUpgrade.eligibility.eligible":
    "Ова инсталација може да се надогради у апликацији.",
  "appUpgrade.eligibility.managed_by_docker":
    "Овом инсталацијом управља Docker.",
  "appUpgrade.eligibility.managed_by_homebrew":
    "Овом инсталацијом управља Homebrew.",
  "appUpgrade.eligibility.managed_by_winget":
    "Овом инсталацијом управља winget.",
  "appUpgrade.eligibility.windows_supervised":
    "Ова Windows инсталација је под спољним надзором.",
  "appUpgrade.eligibility.disabled_by_operator":
    "Администратор је искључио надоградње у апликацији.",
  "appUpgrade.eligibility.unsupported_layout":
    "Овај распоред инсталације није подржан.",
  "appUpgrade.eligibility.install_dir_not_writable":
    "У инсталациону фасциклу није дозвољено писање.",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS покреће Scryer из привремене копије. Преместите Scryer у фасциклу Applications и отворите га одатле.",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer се покреће са волумена само за читање. Превуците Scryer у фасциклу Applications и отворите га одатле.",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "Ову апликацију није покренула Scryer апликација, па не може поново да се покрене после надоградње.",
  "appUpgrade.eligibility.unknown": "Могућност надоградње није доступна.",
  "appUpgrade.rebootRequired":
    "Поново покрените Windows да завршите ову надоградњу.",
  "appUpgrade.activeRun": "Надоградња у току",
  "appUpgrade.latestRun": "Последња надоградња",
  "appUpgrade.runStatusLabel": "Статус: {{status}}",
  "appUpgrade.runStatus.queued": "У реду",
  "appUpgrade.runStatus.discovering": "Припрема",
  "appUpgrade.runStatus.running": "Ради",
  "appUpgrade.runStatus.completed": "Завршено",
  "appUpgrade.runStatus.warning": "Завршено са упозорењима",
  "appUpgrade.runStatus.failed": "Неуспело",
  "appUpgrade.phase.checking": "Провера",
  "appUpgrade.phase.downloading": "Преузимање",
  "appUpgrade.phase.verifying": "Верификација",
  "appUpgrade.phase.staging": "Припрема",
  "appUpgrade.phase.applying": "Примена",
  "appUpgrade.phase.awaiting_elevation": "Чека повишене дозволе",
  "appUpgrade.phase.restarting": "Поновно покретање",
  "appUpgrade.phase.reboot_required": "Потребно поновно покретање",
  "appUpgrade.phase.unknown": "Ради",
  "appUpgrade.downloadProgress": "Преузето {{downloaded}} од {{total}}",
  "appUpgrade.downloadedBytes": "Преузето {{downloaded}}",
  "appUpgrade.operatorGuidance": "Надоградњом управља администратор",
  "appUpgrade.guidance.winget":
    "Покрените ову наредбу у терминалу са повишеним дозволама.",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker":
    "Преузмите нову слику и поново направите контејнер користећи своју конфигурацију постављања.",
  "appUpgrade.guidance.homebrew": "Покрените ову наредбу у терминалу.",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled":
    "Надоградње у апликацији су искључене подешавањем окружења.",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other":
    "Користите начин надоградње који је обезбедио администратор ове инсталације.",
  "appUpgrade.installationKind.portable": "Преносива",
  "appUpgrade.installationKind.directMsi": "Директни MSI",
  "appUpgrade.installationKind.macosAppBundle": "macOS апликација",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows под надзором",
  "appUpgrade.installationKind.disabled": "Искључено",
  "appUpgrade.installationKind.unsupported": "Није подржано",
  "appUpgrade.success": "Надограђено на {{version}}",
  "appUpgrade.failed": "Надоградња није успела.",
  "settings.lifecycleRules": "Правила животног циклуса",
  "nav.rules": "Правила",
  "settings.rulesScoring": "Правила бодовања",
  "settings.lifecycleNavRules": "Правила",
  "settings.lifecycleNavTry": "Испробај правило",
  "settings.lifecycleNavHistory": "Историја",
  "settings.lifecycleRuleAction": "Радње",
  "settings.lifecycleActionSequence": "Низ радњи",
  "settings.lifecycleSequenceObserveOnly": "Само пробно покретање",
  "settings.lifecycleSequenceHistoryWaiting": "чека ранији корак",
  "settings.lifecycleSequenceHistorySearchRequested": "претрага затражена",
  "settings.lifecycleSequenceHistorySearchAccepted": "прихваћено",
  "settings.lifecycleSequenceHistoryJob": "посао {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "Престани праћење",
  "settings.lifecycleSequenceStepDeleteFiles": "Обриши датотеке",
  "settings.lifecycleSequenceStepChangeQualityProfile":
    "Промени профил квалитета",
  "settings.lifecycleSequenceStepSearch": "Претражи",
  "settings.lifecycleSequenceStepAddTags": "Додај ознаке",
  "settings.lifecycleSequenceStepRemoveTags": "Уклони ознаке",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles":
    "Обриши наслов и датотеке",
  "settings.lifecycleRuleGraceDays": "Дани одлагања",
  "settings.lifecycleRuleGraceDaysHelp":
    "Број дана од првог подударања сваког субјекта до доспећа његове радње.",
  "settings.lifecycleRuleScheduleHelp":
    "Свако правило се покреће по свом распореду. Покретање процењује правило, па примењује његове кандидате чији је период одлагања истекао. Промена распореда задржава стање правила. Дневна, недељна и cron времена користе локално време сервера.",
  "settings.lifecycleRuleScheduleManualHelp":
    "Ово правило се никада не покреће само. Покрените га из одељка „Покретања и историја“.",
  "settings.lifecycleRuleLibraries": "Примењене библиотеке",
  "settings.lifecycleRuleLibrariesHelp":
    "Оставите празно да се примењује на све библиотеке.",
  "settings.lifecycleRuleLibrariesAll": "Све библиотеке",
  "settings.lifecycleRuleCreate": "Направи правило животног циклуса",
  "settings.lifecycleRuleUpdate": "Ажурирај правило животног циклуса",
  "settings.lifecycleRuleCopy": "Копирај као ново правило",
  "settings.lifecycleRuleCreateNew": "Направи ново правило животног циклуса",
  "settings.lifecycleRuleValidationRequired":
    "Име, извор упоређивача и радња су обавезни.",
  "settings.lifecycleRuleConfirmDiscardTitle": "Одбацити несачуване измене?",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "Уређивач правила животног циклуса има несачуване измене које ће бити изгубљене.",
  "settings.lifecycleRuleDeleting":
    "Обрисати правило животног циклуса {{name}}?",
  "settings.noLifecycleRulesFound": "Још нема правила животног циклуса.",
  "settings.lifecycleActionDoNothing": "Не ради ништа",
  "settings.lifecycleActionUnmonitorScopeKeepFiles":
    "Престани праћење опсега, задржи датотеке",
  "settings.lifecycleActionDeleteTitleAndFiles":
    "Обриши наслов и његове датотеке",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "Престани праћење наслова, обриши све датотеке",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "Престани праћење серије, обриши постојеће датотеке",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "Престани праћење опсега, обриши његове датотеке",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "Престани праћење сезоне, обриши њене датотеке, па обриши серију ако је празна",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "Престани праћење сезоне, па престани праћење серије ако је празна",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "Промени профил квалитета и претражи ако се променио",
  "settings.lifecyclePreviewTitle": "Преглед",
  "settings.lifecyclePreviewSubtitle":
    "Покрените упоређивач над насловима, сезонама или епизодама у његовом опсегу. Преглед приказује шта би се подударило и ништа не мења.",
  "settings.lifecyclePreviewLibrary": "Библиотека",
  "settings.lifecyclePreviewLibraryPlaceholder": "Изаберите библиотеку",
  "settings.lifecyclePreviewLimit": "Субјекти",
  "settings.lifecyclePreviewLimitHelp":
    "Највише субјеката по покретању: {{max}}.",
  "settings.lifecyclePreviewRun": "Покрени преглед",
  "settings.lifecyclePreviewRunning": "Покретање прегледа...",
  "settings.lifecyclePreviewNoTitles": "Ниједан наслов није процењен.",
  "settings.lifecyclePreviewColOutcome": "Исход",
  "settings.lifecyclePreviewColReasons": "Кодови разлога",
  "settings.lifecyclePreviewOutcomeMatch": "ПОДУДАРА СЕ",
  "settings.lifecyclePreviewOutcomeNoMatch": "НЕ ПОДУДАРА СЕ",
  "settings.lifecyclePreviewOutcomeUnknown": "НЕПОЗНАТО",
  "settings.lifecyclePreviewOutcomeError": "ГРЕШКА",
  "settings.lifecyclePreviewMeta": "Процењено {{time}} · упоређивач {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "Правило",
  "settings.lifecyclePreviewRuleSelectPlaceholder":
    "Изаберите сачувано правило",
  "settings.lifecycleRuleUpdated": "Правило животног циклуса је ажурирано.",
  "settings.lifecycleRuleCreated":
    "Правило животног циклуса је направљено и сачувано као искључено.",
  "settings.lifecycleRuleDeleted":
    "Правило животног циклуса {{name}} је обрисано.",
  "settings.lifecycleRuleState": "Стање",
  "settings.lifecycleRuleStateHelp":
    "Искључена правила се никада не процењују. Пробно покретање бележи кандидате без деловања на њих. Укључена правила делују на своје кандидате када истекне сваки период одлагања.",
  "settings.lifecycleRuleStateUpdated": "{{name}} је ажурирано.",
  "settings.lifecycleRuleStateDisabled": "Искључено",
  "settings.lifecycleRuleStateDisabledHelp": "Никада се не процењује.",
  "settings.lifecycleRuleStateDryRun": "Пробно покретање",
  "settings.lifecycleRuleStateDryRunHelp":
    "Бележи кандидате; не предузима радње.",
  "settings.lifecycleRuleStateEnabled": "Укључено",
  "settings.lifecycleRuleStateEnabledHelp":
    "Делује на кандидате када им истекне период одлагања.",
  "settings.lifecycleRuleEditedSinceEnabled":
    "Измењено откад је укључено. Прегледајте кандидате и поново га укључите.",
  "settings.lifecycleRuleSystemOwned": "Уграђено",
  "settings.lifecycleRuleView": "Прикажи",
  "settings.lifecycleRuleViewTitle": "Приказ уграђеног правила",
  "settings.lifecycleRuleSystemOwnedNote":
    "Ово правило долази са Scryer-ом и не може да се уређује. Његово стање поставите из листе правила.",
  "settings.lifecycleSwitchEnabled": "Животни циклус",
  "settings.lifecycleSwitchEnabledHelp":
    "Процењује правила и приказује њихове кандидате на овој инстанци.",
  "settings.lifecycleSwitchActionsPaused": "Паузирај све радње",
  "settings.lifecycleSwitchActionsPausedHelp":
    "Док је паузирано, укључена правила настављају да бележе кандидате, али се ништа не уклања из праћења, не мења нити брише.",
  "settings.lifecycleSwitchesLocked":
    "За читање прекидача животног циклуса потребна је дозвола за системска подешавања. Питајте администратора да ли су правила животног циклуса укључена и да ли су радње паузиране.",
  "settings.lifecycleSwitchesUpdated":
    "Подешавања животног циклуса су ажурирана.",
  "settings.lifecycleUnpauseConfirmTitle": "Наставити радње животног циклуса?",
  "settings.lifecycleUnpauseConfirmBody":
    "Укључена правила ће деловати на своје кандидате како истиче сваки период одлагања, укључујући правила која бришу датотеке.",
  "settings.lifecycleUnpauseConfirmAction": "Настави радње",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "Правила животног циклуса нису укључена за ову инстанцу, па се не приказују кандидати.",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "Сва правила су искључена, па се ништа не процењује. Прво поставите неко правило на Пробно покретање.",
  "settings.lifecycleArmDestructiveIntro":
    "{{name}} брише датотеке. Када се укључи, делује на кандидате испод како истиче сваки период одлагања, осим ако су радње паузиране.",
  "settings.lifecycleArmDestructiveTitle":
    "Укључити правило које брише датотеке?",
  "settings.lifecycleArmDestructiveLoading":
    "Бројање кандидата које ово правило већ држи…",
  "settings.lifecycleArmDestructiveCount":
    "Кандидати на које може да се делује: {{count}}.",
  "settings.lifecycleArmDestructiveNoCandidates":
    "Ово правило тренутно не држи кандидате на које би могло да се делује.",
  "settings.lifecycleArmDestructiveCountChanged":
    "Број кандидата се променио: ово правило сада држи {{count}}. Потврдите тренутни број да наставите.",
  "settings.lifecycleArmDestructiveAcknowledge":
    "Укључи брисање датотека за наслове: {{count}}.",
  "settings.lifecycleArmDestructiveConfirm": "Укључи",
  "settings.lifecycleCandidatesTitle": "Ускоро одлази",
  "settings.lifecycleCandidatesSubtitle":
    "Наслови које је неко правило упарило, најпре они са најранијим доспећем. Ни на шта овде још није деловано.",
  "settings.lifecycleCandidatesFilterRule": "Правило",
  "settings.lifecycleCandidatesFilterState": "Стање",
  "settings.lifecycleCandidatesFilterLibrary": "Библиотека",
  "settings.lifecycleCandidatesAllRules": "Сва правила",
  "settings.lifecycleCandidatesAllStates": "Сва стања",
  "settings.lifecycleCandidatesAllLibraries": "Све библиотеке",
  "settings.lifecycleCandidatesColRule": "Правило",
  "settings.lifecycleCandidatesColState": "Стање",
  "settings.lifecycleCandidatesColFirstMatched": "Прво подударање",
  "settings.lifecycleCandidatesColDue": "Доспева",
  "settings.lifecycleCandidatesHeldSince": "Задржано од {{time}}",
  "settings.lifecycleCandidatesEmpty":
    "Ниједан кандидат не одговара овим филтерима.",
  "settings.lifecycleCandidateExclude": "Изузми овај наслов",
  "settings.lifecycleCandidateStateObserving": "Посматра се",
  "settings.lifecycleCandidateStatePendingAction": "Радња на чекању",
  "settings.lifecycleCandidateStateDue": "Доспело",
  "settings.lifecycleCandidateStateExecuting": "Извршава се",
  "settings.lifecycleCandidateStateSucceeded": "Успело",
  "settings.lifecycleCandidateStateFailed": "Неуспело",
  "settings.lifecycleCandidateStateCanceled": "Отказано",
  "settings.lifecycleCandidateStateExcluded": "Изузето",
  "settings.lifecycleCandidateStateBlocked": "Блокирано",
  "settings.lifecycleCountdownDueNow": "Доспело сада",
  "settings.lifecycleCountdownInMinutes": "за {{count}} мин",
  "settings.lifecycleCountdownInHours": "за {{count}} ч",
  "settings.lifecycleCountdownInDays": "за {{count}} д",
  "settings.lifecycleCountdownOverdueMinutes": "касни {{count}} мин",
  "settings.lifecycleCountdownOverdueHours": "касни {{count}} ч",
  "settings.lifecycleCountdownOverdueDays": "касни {{count}} д",
  "settings.lifecycleRunScope": "Опсег",
  "settings.lifecycleRunScopeAll": "Свако правило",
  "settings.lifecycleRunEvaluationNow": "Процени сада",
  "settings.lifecycleRunEvaluationRunning": "Процењивање…",
  "settings.lifecycleRunActionsNow": "Покрени радње сада",
  "settings.lifecycleRunActionsRunning": "Покретање радњи…",
  "settings.lifecycleRunActionsNeedsRule":
    "Изаберите једно правило изнад да на њему делујете сада.",
  "settings.lifecycleRunActionsHeldHelp":
    "Деловање сада прво процењује правило, као што то ради свако заказано покретање, па поново прегледа задржане наслове. Наслов који процена дода, а који је већ доспео, на пример по правилу без периода одлагања, обрађује се у истом покретању, укључујући брисања.",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "Изаберите правило на коме се делује. Правила делују само за себе, па деловање сада захтева једно правило.",
  "settings.lifecycleRunStarted": "Покретање је започето.",
  "settings.lifecycleRunNotStarted": "Ништа није покренуто: {{message}}",
  "settings.lifecycleEvaluationRunsTitle": "Покретања процене",
  "settings.lifecycleEvaluationRunsEmpty":
    "Још нема забележених покретања процене.",
  "settings.lifecycleActionRunsTitle": "Покретања радњи",
  "settings.lifecycleActionRunsEmpty": "Још нема забележених покретања радњи.",
  "settings.lifecycleRunColStarted": "Покренуто",
  "settings.lifecycleRunColStatus": "Статус",
  "settings.lifecycleRunColCounts": "Бројеви",
  "settings.lifecycleRunColDuration": "Трајање",
  "settings.lifecycleRunCounts":
    "процењено {{evaluated}} · подудара се {{matched}} · не подудара се {{noMatch}} · непознато {{unknown}} · грешке {{errors}}",
  "settings.lifecycleRunDuration": "{{seconds}} s",
  "settings.lifecycleRunRevision": "рев. {{revision}}",
  "settings.lifecycleRunStatusRunning": "Ради",
  "settings.lifecycleRunStatusSucceeded": "Успело",
  "settings.lifecycleRunStatusFailed": "Неуспело",
  "settings.lifecycleRunStatusHeld": "Задржано",
  "settings.lifecycleRunStatusAlreadySatisfied": "Већ испуњено",
  "settings.lifecycleRunStatusSkipped": "Прескочено",
  "settings.lifecycleActionRunColAttempt": "Покушај",
  "settings.lifecycleExclusionsTitle": "Изузећа",
  "settings.lifecycleExclusionsSubtitle":
    "Наслови на које правило животног циклуса никада не сме да делује. Глобално изузеће важи за свако правило.",
  "settings.lifecycleExclusionsEmpty": "Нема изузећа.",
  "settings.lifecycleExclusionColScope": "Опсег",
  "settings.lifecycleExclusionColReason": "Разлог",
  "settings.lifecycleExclusionColCreated": "Додато",
  "settings.lifecycleExclusionScopeGlobal": "Свако правило",
  "settings.lifecycleExclusionRemove": "Уклони изузеће",
  "settings.lifecycleExclusionRemoved": "Изузеће за {{title}} је уклоњено.",
  "settings.lifecycleExclusionRemoving": "Уклонити изузеће за {{title}}?",
  "settings.lifecycleExcludeTitle": "Изузми из правила животног циклуса",
  "settings.lifecycleExcludeBody":
    "{{title}} ће бити изузет почев од следеће процене, а његов кандидат прелази у изузете.",
  "settings.lifecycleExcludeScope": "Опсег",
  "settings.lifecycleExcludeScopeGlobal": "Свако правило",
  "settings.lifecycleExcludeReason": "Разлог",
  "settings.lifecycleExcludeReasonPlaceholder":
    "Зашто је овај наслов изузет (опционо)",
  "settings.lifecycleExcludeConfirm": "Изузми",
  "settings.lifecycleExcluded":
    "{{title}} је изузет из правила животног циклуса.",
  "settings.refLifecycleTitle": "Референца улаза животног циклуса",
  "settings.refLifecycleIntro":
    "Свако правило животног циклуса прима један улазни објекат по субјекту: input.subject означава шта се процењује, input.library где се налази, input.facts носи снимак чињеница, а омотач процене налази се на самом input. Чињеница је обична вредност, а кључ једноставно недостаје када нема шта да се пријави — зато пишите input.facts.monitored, а не проверу статуса. Ако правило чита чињеницу коју Scryer није могао да утврди за тај субјекат, Scryer задржава субјекат уместо вас; ту заштиту никада не морате сами да пишете.",
  "settings.refLifecycleOutputTitle": "Излаз правила",
  "settings.refLifecycleOutputIntro":
    "Правило каже шта треба урадити дефинисањем actions, уз опционе unknown и reasons. Субјекат се подудара када бар једна радња важи за њега. Одлука која нема тачно овај облик се одбија, а не прилагођава.",
  "settings.refLifecycleOutputUnknown":
    "unknown — логичка вредност. Поставите је када само правило не види довољно да одлучи; unknown увек има предност над подударањем. Чињенице које Scryer није могао да утврди већ су обрађене уместо вас, па је ово само за ваше сопствене процене.",
  "settings.refLifecycleOutputReasons":
    "reasons — листа или скуп од највише 32 кратка машинска кода, сваки дуг највише 120 знакова, који објашњавају одлуку. Чувају се на кандидату и приказују у прегледу.",
  "settings.refLifecycleOutputNoPackage":
    "Не пишите package нити import ред. Scryer додаје оба када чува правило и уклања их за уређивач.",
  "settings.refLifecycleSectionInput": "— Омотач процене",
  "settings.refLifecycleInputSchemaVersion":
    "Верзија улазног документа животног циклуса за коју је правило написано",
  "settings.refLifecycleInputEvaluationTime":
    "RFC3339 тренутак забележен једном по покретању, тако да се сваки субјекат пореди са истим сатом. Користите га за рачунање са датумима — time.now_ns() постоји, али би због њега исти субјекат при поновном покушају могао другачије да одлучи.",
  "settings.refLifecycleSectionSubject":
    "— Наслов, сезона или епизода која се процењује",
  "settings.lifecycleFileSummary": "Датотеке: {{count}} · {{size}}",
  "settings.lifecycleTestTitle": "Изаберите наслов за тест",
  "settings.lifecyclePreviewExcluded": "Изузето из радњи",
  "settings.lifecyclePreviewEstimatedDue": "Ако се сада подудари: {{time}}",
  "settings.lifecyclePreviewDue": "Крај периода одлагања: {{time}}",
  "settings.lifecyclePreviewSubject": "Тест субјекат",
  "settings.lifecyclePreviewSample": "Узорак библиотеке",
  "settings.lifecycleRuleTemplate": "Шаблон",
  "settings.lifecycleRuleTemplatePlaceholder": "Почните од шаблона",
  "settings.lifecycleFileDeleted": "Обрисано",
  "settings.lifecycleFilePending": "На чекању",
  "settings.lifecycleFileColPath": "Датотека",
  "settings.lifecycleFileResults": "Резултати датотека",
  "settings.lifecycleFileProgress":
    "обрисано {{completed}} · преостало {{remaining}}",
  "settings.refLifecycleSubjectId":
    "Scryer ID наслова, колекције или епизоде за изабрани опсег",
  "settings.refLifecycleCollectionId":
    "ID колекције сезоне којој припада, за субјекте сезона и епизода, када је познат",
  "settings.refLifecycleSubjectKind":
    "Ниво који се процењује: наслов, сезона или епизода",
  "settings.refLifecycleSubjectTitleId":
    "Scryer идентификатор наслова коме субјекат припада",
  "settings.refLifecycleSubjectSeasonNumber":
    "Број сезоне за субјекте сезона и епизода, када је познат",
  "settings.refLifecycleSubjectEpisodeId":
    "Идентификатор епизоде; постоји само за субјекте епизода",
  "settings.refLifecycleSubjectFacet":
    "Врста медија наслова (movie, series, anime)",
  "settings.refLifecycleSubjectName":
    "Приказна ознака наслова, сезоне или епизоде",
  "settings.refLifecycleSubjectYear": "Година изласка наслова, када је позната",
  "settings.refLifecycleSectionLibrary":
    "— Библиотека у којој се субјекат налази",
  "settings.refLifecycleLibraryId":
    "Идентификатор библиотеке која садржи субјекат",
  "settings.refLifecycleLibraryName": "Приказно име те библиотеке",
  "settings.refLifecycleSectionQualityProfile":
    "— Профил квалитета за који је ова процена",
  "settings.refLifecycleQualityProfileId":
    "ID профила квалитета, када је познат",
  "settings.refLifecycleQualityProfileName":
    "Име профила квалитета, када је познато",
  "settings.refLifecycleQualityProfileMain":
    "Да ли је то главни профил квалитета наслова",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" одлучује о радњама за цео наслов над свим датотекама; "quality_profile" одлучује о радњама за датотеке, претрагу, профил квалитета и титлове само за датотеке овог профила',
  "settings.refLifecycleSectionSeason": "Сезона (само главе сезона)",
  "settings.refLifecycleSeasonId": "ID сезоне о којој се одлучује.",
  "settings.refLifecycleSeasonFacts":
    "Сопствене чињенице сезоне, које читају главе сезона као што је delete_season_files.",
  "settings.refLifecycleSeasonObservations":
    "Омотачи запажања за чињенице сезоне.",
  "settings.refLifecycleSectionEpisode": "Епизода (само главе епизода)",
  "settings.refLifecycleEpisodeId": "ID епизоде о којој се одлучује.",
  "settings.refLifecycleEpisodeNumber":
    "Број епизоде унутар сезоне, када је познат.",
  "settings.refLifecycleEpisodeFacts":
    "Сопствене чињенице епизоде, које читају главе епизода као што је delete_episode_files.",
  "settings.refLifecycleEpisodeObservations":
    "Омотачи запажања за чињенице епизоде.",
  "settings.refLifecycleFactsStorageRoots":
    "Једна ставка за сваки подешени корен на коме су датотеке субјекта, са слободним простором тог корена. Непознато када било који од тих корена не може да се прочита.",
  "settings.refLifecycleSectionStorageRoots": "Корен складишта",
  "settings.refLifecycleStorageRootId": "ID подешеног корена.",
  "settings.refLifecycleStorageRootPath": "Путања подешеног корена.",
  "settings.refLifecycleStorageRootAvailableBytes":
    "Слободни бајтови на волумену корена.",
  "settings.refLifecycleStorageRootTotalBytes":
    "Укупни бајтови на волумену корена.",
  "settings.refLifecycleStorageRootAvailablePercent":
    "Слободан простор на волумену корена, као проценат укупног.",
  "settings.refLifecycleFactsStorageRootsValue":
    "Корени на којима су датотеке субјекта, када су познати.",
  "settings.refLifecycleSectionFacts":
    "— Снимак чињеница; свака чињеница је обична вредност, а кључ недостаје када чињеница не постоји или није могла да се утврди",
  "settings.refLifecycleFactsMonitored": "Да ли је субјекат праћен",
  "settings.refLifecycleFactsTags":
    "Кориснички дефинисане ознаке наслеђене од наслова коме припада, малим словима, из регистра ознака који администратор одржава у Подешавањима; резервисане scryer: ставке подешавања су искључене",
  "settings.refLifecycleFactsQualityProfileId":
    "Профил квалитета наслеђен од наслова коме припада",
  "settings.refLifecycleFactsAddedAt": "Када је субјекат додат у библиотеку",
  "settings.refLifecycleFactsAddedByUserId":
    "Који корисник је додао субјекат; не постоји када га је направило скенирање или откривање",
  "settings.refLifecycleFactsAddedByUsername":
    "Име корисника који је додао субјекат",
  "settings.refLifecycleFactsRequested":
    "Да ли је субјекат настао из захтева за медиј",
  "settings.refLifecycleFactsRequestedByUserIds":
    "Корисници који су затражили субјекат: подносилац и сви додатни подносиоци",
  "settings.refLifecycleFactsRequestedByUsernames": "Имена тих подносилаца",
  "settings.refLifecycleFactsRequestedAt": "Када је наслов први пут затражен",
  "settings.refLifecycleFactsFirstImportedAt":
    "Када је датотека први пут увезена за субјекат",
  "settings.refLifecycleFactsLastUpgradedAt":
    "Када је субјекат последњи пут добио надоградњу. Још се не прикупља, па је увек unknown.",
  "settings.refLifecycleFactsHasFile":
    "Да ли субјекат има бар једну датотеку на диску",
  "settings.refLifecycleFactsFileCount":
    "Колико датотека субјекат има на диску",
  "settings.refLifecycleFactsTotalFileSizeBytes":
    "Укупна величина датотека субјекта на диску",
  "settings.refLifecycleFactsFiles":
    "Датотеке субјекта, са медијским детаљима по датотеци",
  "settings.refLifecycleFactsEpisodeCount": "Колико епизода субјекат обухвата",
  "settings.refLifecycleFactsEpisodeFileCount":
    "Колико од тих епизода има датотеку",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "Колико од тих епизода је праћено",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "Колико од тих епизода није праћено јер их политика за филер или рекапитулације прескаче",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "Ранг епизоде по датуму емитовања унутар серије",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "Ранг сезоне по најновијој прихватљивој преузетој епизоди",
  "settings.refLifecycleFactsActiveDownloads":
    "Да ли субјекат има преузимање у току. Још се не прикупља, па је увек unknown.",
  "settings.refLifecycleFactsWatchedByUserIds":
    "Корисници који су гледали субјекат. За сезону или целу серију, само корисници који су гледали сваку емитовану епизоду у њој, укључујући епизоде без датотека. Будуће епизоде су искључене; нерешени датуми емитовања или непотпуни сигнали су unknown. Сезона или серија без емитованих епизода никада није завршена.",
  "settings.refLifecycleFactsLastWatchedAt":
    "Када је било ко последњи пут пустио субјекат",
  "settings.refLifecycleFactsWatchedByUsernames":
    "Имена корисника који су гледали субјекат",
  "settings.refLifecycleFactsWatchedByUsers":
    "Сваки корисник који је гледао субјекат, са последњом репродукцијом и бројем пуштања",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "Да ли је бар један од подносилаца захтева за субјекат пустио субјекат",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "Да ли је сваки од подносилаца захтева за субјекат пустио субјекат",
  "settings.refLifecycleFactsRequestLeaseState":
    "Збирно стање рокова задржавања захтева за субјекат: none, dormant, active или expired",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "Када истиче последњи активни рок задржавања за субјекат",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "Колико рокова задржавања захтева још држи субјекат",
  "settings.refLifecycleFactsListsAddedByList":
    "Да ли је листа, а не особа, додала субјекат у библиотеку",
  "settings.refLifecycleFactsListsOnEnabledList":
    "Да ли нека укључена листа, јавна или лична, још наводи субјекат",
  "settings.refLifecycleFactsListsNames":
    "Имена укључених јавних листа које још наводе субјекат",
  "settings.refLifecycleFactsListsLeftAll":
    "Да ли је субјекат избацила свака листа која га је икада наводила",
  "settings.refLifecycleFactsListsLeftAt":
    "Када је последња листа избацила субјекат",
  "settings.refLifecycleFactsListsLastListName":
    "Јавна листа коју је субјекат најскорије напустио",
  "settings.refLifecycleFactsListsEnabledIds":
    "Идентификатори укључених листа, јавних или личних, које још наводе субјекат",
  "settings.refLifecycleFactsListsPublicCount":
    "Колико јавних листа још наводи субјекат",
  "settings.refLifecycleFactsListsPersonalCount":
    "Колико личних листа још наводи субјекат",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "Када је субјекат први пут наведен на листи која га још држи",
  "settings.refLifecycleFactsListsLastSeenAt":
    "Када је субјекат последњи пут наведен на листи која га још држи",
  "settings.refLifecycleFactsListsDaysOnList":
    "Цели дани откако је субјекат први пут наведен на листи која га још држи",
  "settings.refLifecycleFactsListsBestRank":
    "Најбољи (најнижи) ранг који му даје било која листа која још држи субјекат",
  "settings.refLifecycleFactsListsOnLeave":
    "Шта укључене листе које држе субјекат раде када га избаце",
  "settings.refLifecycleFactsListsLeftHandled":
    "Да ли је за свако напуштање листе примењена радња при напуштању",
  "settings.refLifecycleFactsListsMembershipStates":
    "Стања субјекта на листама које га још држе",
  "settings.refLifecycleFactsRequestOrigin":
    "Одакле је дошао захтев који је направио наслов",
  "settings.refLifecycleFactsRequestListName":
    "Јавна листа која је затражила наслов",
  "settings.refLifecycleObsStatus":
    "known, absent или unknown. absent значи да је извор одговорио и да нема вредности; unknown значи да Scryer није могао да сазна. Проверите ово пре читања value — unknown чињеница се никада не претвара у false, 0 или празан низ знакова.",
  "settings.refLifecycleSectionObservations":
    "— Исте чињенице као пуни омотачи, за правила која треба да разликују absent од unknown или да прочитају разлог. Читањем чињенице овде та чињеница излази из аутоматског задржавања: преузимате одговорност за трозначни одговор.",
  "settings.refLifecycleSectionObsFiles":
    "— Једна ставка по датотеци у input.observations.files.value",
  "settings.refLifecycleObsObservedAt":
    "Када је вредност утврђена, ако је извор забележио време",
  "settings.refLifecycleObsReason":
    "Стабилан машински код који објашњава зашто је чињеница unknown, или зашто absent чињеница нема вредност",
  "settings.refLifecycleFactsMonitoredValue": "true када је субјекат праћен",
  "settings.refLifecycleFactsTagsValue":
    "Имена кориснички дефинисаних ознака малим словима из администраторског регистра ознака; никада резервисане scryer: ставке подешавања",
  "settings.refLifecycleFactsQualityProfileIdValue":
    "Идентификатор додељеног профила квалитета",
  "settings.refLifecycleFactsAddedAtValue":
    "RFC3339 временска ознака додавања субјекта",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "Идентификатор корисника који је додао субјекат; разлог је title_added_by_system када га нико није додао",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "Корисничко име тог корисника; unknown са разлогом user_not_found када налог више не постоји",
  "settings.refLifecycleFactsRequestedValue":
    "true када је бар један захтев за медиј направио субјекат; у супротном потврђено false",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "Идентификатори подносилаца, без дупликата; празна листа када субјекат није затражен",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "Корисничка имена подносилаца; unknown са разлогом user_not_found када неки од тих налога више не постоји",
  "settings.refLifecycleFactsRequestedAtValue":
    "RFC 3339 време најстаријег захтева који је направио наслов; absent са разлогом title_not_requested када га ниједан захтев није направио",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "RFC3339 временска ознака првог увоза",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "Увек unknown са разлогом not_yet_collected: Scryer још не бележи надоградње, па се правило које га чита задржава",
  "settings.refLifecycleFactsHasFileValue":
    "true када је бар једна датотека на диску",
  "settings.refLifecycleFactsFileCountValue": "Број датотека на диску",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "Укупна величина тих датотека у бајтовима",
  "settings.refLifecycleFactsFilesValue":
    "Једна ставка по датотеци; погледајте input.observations.files.value[] испод",
  "settings.refLifecycleFactsEpisodeCountValue": "Број епизода у опсегу",
  "settings.refLifecycleFactsEpisodeFileCountValue":
    "Број тих епизода које имају датотеку",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "Број тих епизода које су праћене",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "Број тих епизода које је политика за филер или рекапитулације оставила непраћеним; увек 0 за наслов који није аниме",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "Ранг 1 је најновија прихватљива преузета, емитована епизода која није специјал. Код једнаких датума емитовања користе се бројеви сезоне и епизоде, па стабилни ID-јеви.",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "Ранг 1 је сезона са најновијом прихватљивом преузетом, емитованом епизодом која није специјал. Заштићене датотеке и даље заузимају ранг.",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "Увек unknown са разлогом not_yet_collected: стање преузимања се још не чита, па се правило које га чита задржава",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "Идентификатори свих који су га пустили, сортирани и без дупликата; празна листа значи да нико није. За сезону или серију, особа се рачуна тек када погледа сваку емитовану епизоду у њој, укључујући оне без датотека. Будуће епизоде су искључене; недостајућа историја епизода или нерешени датуми емитовања су unknown. Чињенице гледања су unknown када ниједан медијски сервер није повезан (no_media_server_connection), када се веза никада није уредно синхронизовала (signal_sync_never_succeeded), када је последња уредна синхронизација старија од 48 сати (signals_stale), када нико нема проверен повезан налог медијског сервера (no_linked_participants), када повезани налози постоје, али их ниједна синхронизација још није прочитала (participants_not_yet_swept), и када репродукција не може да се припише Scryer кориснику (signal_identity_missing).",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "Корисничка имена из watched_by_user_ids, истим редом; unknown кад год су ти ID-јеви unknown, и unknown са разлогом user_not_found када неки од тих налога више не постоји",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "Једна ставка по кориснику из watched_by_user_ids, истим редом, сабрано преко свих праћених медијских сервера; unknown кад год је watched_by_usernames unknown",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "RFC3339 временска ознака најскорије репродукције; absent са разлогом never_watched када га нико није пустио, и unknown са разлогом play_time_missing када репродукција нема забележено време",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "true када га је бар један подносилац пустио; познато false за сезону или серију без емитованих епизода; absent са разлогом title_not_requested када нико није затражио субјекат, и unknown са разлогом requester_not_linked када подносилац нема повезан налог медијског сервера, или requester_not_yet_swept када повезани налог подносиоца још није прочитала синхронизација",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "true када га је сваки подносилац пустио; познато false за сезону или серију без емитованих епизода; absent са разлогом title_not_requested када нико није затражио субјекат, и unknown са разлогом requester_not_linked када подносилац нема повезан налог медијског сервера, или requester_not_yet_swept када повезани налог подносиоца још није прочитала синхронизација",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "none када за субјекат никада није уписан рок задржавања захтева, dormant када рок чека први увоз, active док рок тече и expired када су сви рокови истекли. Рок који је ослобођен или претворен повлачи се уместо да истекне, па не чини стање expired. Истек се мери према времену процене, па се рок чита као истекао чим му се прозор затвори.",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "RFC3339 временска ознака најкаснијег истека међу активним роковима; absent са разлогом no_live_lease када ништа не држи субјекат",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "Број рокова који још држе субјекат, укључујући dormant",
  "settings.refLifecycleFactsListsAddedByListValue":
    "true када је синхронизација листе направила наслов; unknown са разлогом list_store_unreadable када складиште листа није могло да се прочита",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "true док бар једна укључена листа држи субјекат",
  "settings.refLifecycleFactsListsNamesValue":
    "Само имена јавних листа, сортирана; лична листа члана се никада не наводи по имену",
  "settings.refLifecycleFactsListsLeftAllValue":
    "true када је субјекат избацила свака листа која га је наводила; false док га нека још држи или када га ниједна листа никада није наводила",
  "settings.refLifecycleFactsListsLeftAtValue":
    "RFC3339 временска ознака; absent са разлогом not_left_every_list док нека листа још држи субјекат",
  "settings.refLifecycleFactsListsLastListNameValue":
    "Име те јавне листе; absent са разлогом no_public_list_left када субјекат никада није напустио јавну листу",
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "Идентификатори листа, сортирани; никада име листе",
  "settings.refLifecycleFactsListsPublicCountValue":
    "Број јавних листа, укључених или паузираних",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "Број личних листа, укључених или паузираних",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "RFC3339 временска ознака; absent са разлогом not_on_a_list када ниједна листа не држи субјекат",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "RFC3339 временска ознака; absent са разлогом not_on_a_list када ниједна листа не држи субјекат",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "Цели дани до времена процене; absent са разлогом not_on_a_list када ниједна листа не држи субјекат",
  "settings.refLifecycleFactsListsBestRankValue":
    "Број ранга; absent са разлогом no_list_rank када га ниједна листа која држи субјекат не рангира",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "Сортиране вредности од keep, log, unmonitor и tag",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "true када је свако напуштање обрађено; absent са разлогом no_list_left када ниједна листа није избацила субјекат",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "Сортирана стања као што су in_library, added, requested или held",
  "settings.refLifecycleFactsRequestOriginValue":
    "Једно од manual, public_list или personal_list; absent са разлогом title_not_requested када ниједан захтев није направио наслов",
  "settings.refLifecycleFactsRequestListNameValue":
    "Име те јавне листе; absent са разлогом no_public_request_list за ручне захтеве и захтеве са личне листе, јер се лична листа никада не наводи по имену",
  "settings.refLifecycleSectionFiles":
    "— Једна ставка по датотеци у input.facts.files",
  "settings.refLifecycleFileSizeBytes": "Величина датотеке у бајтовима",
  "settings.refLifecycleFileQuality":
    "Препознати квалитет датотеке (на пример 2160P, 1080P)",
  "settings.refLifecycleFileVideoCodec":
    "Видео кодек датотеке (на пример H.265, H.264)",
  "settings.refLifecycleFileIs3d":
    "true када медијски метаподаци наводе 3D видео. false значи да није препознато, укључујући датотеке које још нису анализиране.",
  "settings.refLifecycleFileVideoWidth": "Ширина видеа у пикселима",
  "settings.refLifecycleFileVideoHeight": "Висина видеа у пикселима",
  "settings.refLifecycleFactsRuntimeMinutes":
    "Трајање у минутима, како га је дао добављач метаподатака",
  "settings.refLifecycleFactsOriginalLanguage": "Оригинални језик наслова",
  "settings.refLifecycleFactsSeriesStatus":
    "Статус серије како га је дао добављач метаподатака, нпр. continuing или ended",
  "settings.refLifecycleFactsFirstAired":
    "Датум првог емитовања серије (YYYY-MM-DD)",
  "settings.refLifecycleFactsNetwork": "Мрежа која емитује серију",
  "settings.refLifecycleFactsStudio": "Студио који је направио наслов",
  "settings.refLifecycleFactsCountry": "Земља порекла",
  "settings.refLifecycleFactsPopularity":
    "Оцена популарности од добављача метаподатака",
  "settings.refLifecycleFactsReleaseDate": "Датум изласка филма (YYYY-MM-DD)",
  "settings.refLifecycleFactsDaysSinceAdded": "Цели дани од додавања субјекта",
  "settings.refLifecycleFactsMaxVideoHeight":
    "Највиши видео ток међу датотекама субјекта, у пикселима",
  "settings.refLifecycleFactsSeasonCount": "Број сезона серије, без специјала",
  "settings.refLifecycleFactsAiredEpisodeCount":
    "Број редовних епизода серије које су емитоване",
  "settings.refLifecycleFactsUnairedEpisodeCount":
    "Број редовних епизода серије које нису емитоване",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "Број емитованих, праћених епизода серије без датотеке",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "Емитоване епизоде са датотеком, као проценат емитованих епизода",
  "settings.refLifecycleFactsLatestSeasonNumber":
    "Број најновије сезоне серије",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "Датум емитовања најскорије емитоване епизоде серије (YYYY-MM-DD)",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "Датум емитовања следеће заказане епизоде серије (YYYY-MM-DD)",
  "settings.refLifecycleFactsGenres":
    "Имена жанрова из сачуваних метаподатака наслова",
  "settings.refLifecycleFactsRating": "Сачувани збир оцена наслова",
  "settings.refLifecycleFactsRatings": "Свака спољна оцена иза збира оцена",
  "settings.refLifecycleFactsPlayCountTotal":
    "Број пуштања субјекта са свих налога на свим укљученим медијским серверима, сабрано; никога не именује",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "Корисници чије листе за гледање садрже наслов",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "Корисничка имена корисника чије листе за гледање садрже наслов",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "Да ли листа за гледање неког корисника садржи наслов",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "Да ли га садржи листа за гледање неког од подносилаца захтева за наслов",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Када је Scryer први пут видео наслов на некој листи за гледање",
  "settings.refLifecycleFactsWatchlistOrigins":
    "Добављачи чије листе за гледање сада садрже наслов",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "Корисници који су субјекат означили као омиљени на Jellyfin-у или Emby-ју",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "Корисничка имена корисника који су субјекат означили као омиљени на Jellyfin-у или Emby-ју",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "Да ли је неки корисник означио субјекат као омиљени на Jellyfin-у или Emby-ју",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "Да ли је неки од подносилаца захтева за наслов означио субјекат као омиљени на Jellyfin-у или Emby-ју",
  "settings.refLifecycleFactsSeasonProgress":
    "Једна ставка по сезони у опсегу, са тим докле су стигли гледаоци, без специјала",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "Сезона најдаље епизоде коју је неки од подносилаца захтева за наслов пустио или сада пушта",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "Број најдаље епизоде коју је неки од подносилаца захтева за наслов пустио или сада пушта, унутар њене сезоне",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "Удео емитованих епизода те најдаље сезоне које је подносилац пустио, од 0 до 100; unknown када сезона има епизоду за коју не може да се утврди да ли је емитована",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "Сезона епизоде коју је подносилац најскорије пустио или сада пушта",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "Број епизоде коју је подносилац најскорије пустио или сада пушта, унутар њене сезоне",
  "settings.refLifecycleFactsWatchProgressByUser":
    "Једна ставка по повезаном кориснику који је пустио епизоду у опсегу, са тим докле је стигао",
  "settings.refLifecycleFileAudioCodec":
    "Аудио кодек главног аудио тока датотеке",
  "settings.refLifecycleFileAudioChannels": "Број аудио канала",
  "settings.refLifecycleFileAudioBitrateKbps": "Аудио битски проток у kbps",
  "settings.refLifecycleFileVideoBitrateKbps": "Видео битски проток у kbps",
  "settings.refLifecycleFileVideoBitDepth": "Битска дубина видеа",
  "settings.refLifecycleFileVideoHdrFormat":
    "HDR формат видеа, као што су HDR10 или Dolby Vision",
  "settings.refLifecycleSectionRatings":
    "— Једна ставка по спољној оцени у input.facts.ratings",
  "settings.refLifecycleSectionObsRatings":
    "— Једна ставка по спољној оцени у input.observations.ratings.value",
  "settings.refLifecycleSectionWatchedByUsers":
    "— Једна ставка по гледаоцу у input.facts.watched_by_users",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— Једна ставка по гледаоцу у input.observations.watched_by_users.value",
  "settings.refLifecycleWatcherUserId": "ID Scryer корисника.",
  "settings.refLifecycleWatcherUsername": "Корисничко име Scryer корисника",
  "settings.refLifecycleWatcherLastPlayedAt":
    "Када је последњи пут пустио субјекат; null када нека од његових репродукција нема време",
  "settings.refLifecycleWatcherPlayCount":
    "Колико пута је пустио субјекат, сабрано преко медијских сервера",
  "settings.refLifecycleSectionSeasonProgress":
    "— Једна ставка по сезони у input.facts.season_progress",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— Једна ставка по сезони у input.observations.season_progress.value",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— Једна ставка по гледаоцу у input.facts.watch_progress_by_user",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— Једна ставка по гледаоцу у input.observations.watch_progress_by_user.value",
  "settings.refLifecycleSeasonProgressSeasonNumber": "Број сезоне",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "Епизоде сезоне које су емитоване; null када нека од њених епизода има емитовање које не може да се утврди",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "Највећи број емитованих епизода сезоне које је један подносилац пустио; null када нико није затражио наслов или је број емитованих null",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "Највиша епизода сезоне коју је један подносилац пустио или сада пушта, без обзира на датум емитовања; null када ниједан није",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "Емитоване епизоде сезоне које је било који повезани корисник пустио; null када је број емитованих null",
  "settings.refLifecycleWatchProgressUserId": "ID Scryer корисника.",
  "settings.refLifecycleWatchProgressUsername":
    "Корисничко име Scryer корисника",
  "settings.refLifecycleWatchProgressIsRequester":
    "Да ли је корисник затражио наслов",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "Епизоде у опсегу које је корисник пустио, емитоване или не",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "Сезона најдаље епизоде коју је корисник пустио или сада пушта",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "Број најдаље епизоде коју је корисник пустио или сада пушта, унутар њене сезоне",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "Сезона најскорије репродукције корисника, укључујући епизоду која се сада пушта; null када нека од његових репродукција нема време",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "Број епизоде најскорије репродукције корисника, укључујући епизоду која се сада пушта; null када нека од његових репродукција нема време",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "Када је корисник последњи пут пустио епизоду у опсегу или последњи пут виђен да је пушта; null када нека од његових репродукција нема време",
  "settings.refLifecycleRatingSource": "Извор оцене",
  "settings.refLifecycleRatingValue":
    "Оцена на сопственој скали извора, када је извор даје",
  "settings.refLifecycleRatingNormalized":
    "Оцена на заједничкој Scryer скали, упоредива између извора",
  "settings.refLifecycleRatingVotes":
    "Број гласова иза оцене, када га извор даје",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "Трајање у минутима; absent када добављач метаподатака није дао вредност",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "Оригинални језик; absent када добављач метаподатака није дао вредност",
  "settings.refLifecycleFactsSeriesStatusValue":
    "Статус серије како га је дао добављач; absent за филм или када добављач није дао вредност",
  "settings.refLifecycleFactsFirstAiredValue":
    "Датум првог емитовања (YYYY-MM-DD), датум, а не временска ознака; absent за филм или када добављач није дао вредност",
  "settings.refLifecycleFactsNetworkValue":
    "Име мреже; absent када добављач није дао вредност",
  "settings.refLifecycleFactsStudioValue":
    "Име студија; absent када добављач није дао вредност",
  "settings.refLifecycleFactsCountryValue":
    "Земља порекла; absent када добављач није дао вредност",
  "settings.refLifecycleFactsPopularityValue":
    "Оцена популарности; absent када добављач није дао вредност",
  "settings.refLifecycleFactsReleaseDateValue":
    "Датум изласка (YYYY-MM-DD): најранији датум изласка који Scryer зна за филм, било које врсте и са било ког тржишта. Absent за серију или када преузети датуми изласка не садрже ниједан; unknown са разлогом not_yet_collected док филм нема датум, а његови датуми изласка нису преузети",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "Цели дани од додавања субјекта, рачунато према сату процене",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "Висина у пикселима највишег видео тока међу датотекама; absent када ниједна датотека не пријављује висину. Unknown са разлогом not_yet_collected док свака датотека наслова нема завршено скенирање, укључујући датотеку чије скенирање није успело или захтева преглед",
  "settings.refLifecycleFactsSeasonCountValue":
    "Сезоне у целој листи епизода серије, без специјала, без обзира на субјекат; absent за филмове, unknown са разлогом episode_store_unreadable када складиште епизода није могло да се прочита, и са разлогом episode_list_empty када серија још нема сачувану ниједну редовну епизоду",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "Редовне епизоде чији је датум емитовања на дан процене или раније; епизода без датума емитовања рачуна се као неемитована. Absent за филмове, unknown са разлогом episode_store_unreadable када складиште епизода није могло да се прочита, и са разлогом episode_list_empty када серија још нема сачувану ниједну редовну епизоду",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "Редовне епизоде без датума емитовања или са датумом после дана процене; absent за филмове, unknown са разлогом episode_store_unreadable када складиште епизода није могло да се прочита, и са разлогом episode_list_empty када серија још нема сачувану ниједну редовну епизоду",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "Редовне епизоде које су емитоване, праћене и немају датотеку; absent за филмове, unknown са разлогом episode_store_unreadable када складиште епизода није могло да се прочита, и са разлогом episode_list_empty када серија још нема сачувану ниједну редовну епизоду",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "Проценат емитованих епизода које имају датотеку; absent са разлогом no_aired_episode када ништа није емитовано, unknown са разлогом episode_store_unreadable када складиште епизода није могло да се прочита, и са разлогом episode_list_empty када серија још нема сачувану ниједну редовну епизоду",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "Највиши број редовне сезоне; absent за филмове или серију без сезона, unknown са разлогом episode_store_unreadable када складиште епизода није могло да се прочита, и са разлогом episode_list_empty када серија још нема сачувану ниједну редовну епизоду",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "Датум емитовања (YYYY-MM-DD) најскорије емитоване редовне епизоде; absent са разлогом no_aired_episode када ништа није емитовано, unknown са разлогом episode_store_unreadable када складиште епизода није могло да се прочита, и са разлогом episode_list_empty када серија још нема сачувану ниједну редовну епизоду",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "Најранији датум емитовања (YYYY-MM-DD) после дана процене; absent са разлогом no_scheduled_episode када ниједна није заказана, unknown са разлогом episode_store_unreadable када складиште епизода није могло да се прочита, и са разлогом episode_list_empty када серија још нема сачувану ниједну редовну епизоду",
  "settings.refLifecycleFactsGenresValue":
    "Имена жанрова; unknown са разлогом metadata_unreadable када сачувани метаподаци нису могли да се прочитају",
  "settings.refLifecycleFactsRatingValue":
    "Збир оцена; absent када ниједан извор није оценио наслов, unknown са разлогом metadata_unreadable када складиште оцена није могло да се прочита",
  "settings.refLifecycleFactsRatingsValue":
    "Једна ставка по спољној оцени; unknown са разлогом metadata_unreadable када складиште оцена није могло да се прочита",
  "settings.refLifecycleFactsAgeRating":
    "Најмањи узраст из сачуваних оцена садржаја наслова",
  "settings.refLifecycleFactsCertifications":
    "Свака сертификација у сачуваним оценама садржаја наслова; погледајте input.facts.certifications[] испод",
  "settings.refLifecycleFactsCertificationLabel":
    "Ознака америчке сертификације (на пример G, PG, PG-13, R)",
  "settings.refLifecycleFactsCertificationRank":
    "Та ознака као број, најнижа прва, да би правила могла да пореде уместо да набрајају ознаке",
  "settings.refLifecycleFactsAwardCount":
    "Колико награда је наслов освојио, из сачуваних метаподатака",
  "settings.refLifecycleFactsAwards":
    "Свака награда коју је наслов освојио; погледајте input.facts.awards[] испод",
  "settings.refLifecycleFactsAgeRatingValue":
    "Најмањи узраст који дају сачуване оцене садржаја, прво америчка оцена; absent са разлогом no_age_rating када га ниједна не даје, unknown са разлогом metadata_not_stored док метаподаци наслова нису сачувани откако их Scryer чува, или поново после новог упаривања, и са разлогом metadata_unreadable када складиште није могло да се прочита",
  "settings.refLifecycleFactsCertificationsValue":
    "Једна ставка по сертификацији; absent са разлогом no_certifications када их нема, unknown са разлогом metadata_not_stored док метаподаци наслова нису сачувани откако их Scryer чува, или поново после новог упаривања, и са разлогом metadata_unreadable када складиште није могло да се прочита",
  "settings.refLifecycleFactsCertificationLabelValue":
    "Ознака америчке сертификације; absent са разлогом no_us_certification када је нема, unknown са разлогом metadata_not_stored док метаподаци наслова нису сачувани откако их Scryer чува, или поново после новог упаривања, и са разлогом metadata_unreadable када складиште није могло да се прочита",
  "settings.refLifecycleFactsCertificationRankValue":
    "Та ознака као број, најнижа прва; absent са разлогом no_us_certification када нема америчке ознаке и unrankable_certification када је Scryer не рангира, unknown са разлогом metadata_not_stored док метаподаци наслова нису сачувани откако их Scryer чува, или поново после новог упаривања, и са разлогом metadata_unreadable када складиште није могло да се прочита",
  "settings.refLifecycleFactsAwardCountValue":
    "Број освојених награда; позната нула када није освојио ниједну, unknown са разлогом metadata_not_stored док метаподаци наслова нису сачувани откако их Scryer чува, или поново после новог упаривања, и са разлогом metadata_unreadable када складиште није могло да се прочита",
  "settings.refLifecycleFactsAwardsValue":
    "Једна ставка по освојеној награди; позната празна листа када није освојио ниједну, unknown са разлогом metadata_not_stored док метаподаци наслова нису сачувани откако их Scryer чува, или поново после новог упаривања, и са разлогом metadata_unreadable када складиште није могло да се прочита",
  "settings.refLifecycleSectionCertifications":
    "— Једна ставка по сертификацији у input.facts.certifications",
  "settings.refLifecycleSectionObsCertifications":
    "— Једна ставка по сертификацији у input.observations.certifications.value",
  "settings.refLifecycleSectionAwards":
    "— Једна ставка по освојеној награди у input.facts.awards",
  "settings.refLifecycleSectionObsAwards":
    "— Једна ставка по освојеној награди у input.observations.awards.value",
  "settings.refLifecycleCertCountry": "Земља у којој је сертификација издата",
  "settings.refLifecycleCertValue": "Сама сертификација (на пример PG-13)",
  "settings.refLifecycleCertSource": "Одакле потиче сертификација",
  "settings.refLifecycleAwardName": "Назив награде",
  "settings.refLifecycleAwardId": "Wikidata ID награде (на пример Q102427)",
  "settings.refLifecycleAwardYear": "Година освајања награде, када је позната",
  "settings.refLifecycleAwardRecipient":
    "Ко ју је освојио: сам наслов или особа која ју је освојила за наслов",
  "settings.refLifecycleAwardRecipientId": "Wikidata ID добитника",
  "settings.refLifecycleAwardGivenTo":
    "work када ју је освојио наслов, person када ју је особа освојила за наслов",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "Пуштања са свих налога на свим укљученим медијским серверима, повезаних са Scryer корисником или не, сабрано. Unknown са разлогом audience_not_read док сви налози нису недавно прочитани, и са уобичајеним разлозима чињеница гледања кад год су чињенице гледања unknown.",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "ID-јеви корисника чије листе за гледање садрже наслов. Листа за гледање је корисникова сопствена укључена, пријављена Plex, Trakt, TMDb или MDBList листа за гледање, Simkl или MyAnimeList листа планираног гледања или AniList листа планирања. Unknown са разлогом watchlist_not_synced док нека листа за гледање никада није синхронизована, последњи пут није успела, искључена је, подешена да се не синхронизује или је изгубила налог, и са разлогом watchlist_stale док нека није недавно синхронизована.",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "Корисничка имена корисника чије листе за гледање садрже наслов; unknown са разлогом user_not_found када неки од њих више не постоји, и са разлогом watchlist_not_synced или watchlist_stale док нека листа за гледање није недавно синхронизована",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "true када листа за гледање неког корисника садржи наслов; unknown са разлогом watchlist_not_synced или watchlist_stale док нека листа за гледање није недавно синхронизована",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "true када листа за гледање подносиоца садржи наслов; absent са разлогом title_not_requested када га нико није затражио, unknown са разлогом watchlist_not_synced или watchlist_stale док нека листа за гледање није недавно синхронизована",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "RFC3339 временска ознака тренутка када је Scryer први пут видео наслов на некој листи за гледање; absent са разлогом not_on_a_watchlist када га ниједна листа за гледање не садржи, unknown са разлогом watchlist_not_synced или watchlist_stale док нека листа за гледање није недавно синхронизована",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "Добављачи чије листе за гледање сада садрже наслов; unknown са разлогом watchlist_not_synced или watchlist_stale док нека листа за гледање није недавно синхронизована",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "ID-јеви корисника који су субјекат означили као омиљени на укљученом Jellyfin или Emby серверу. За наслов се рачуна свако његово означавање као омиљеног; омиљена серија или сезона рачуна се за сваку сезону и епизоду серије; омиљена епизода рачуна се за ту епизоду, њену сезону и серију. Scryer не може да чита Plex омиљене: unknown са разлогом favorites_unsupported када је сваки укључени сервер Plex, и са разлогом favorite_member_unobservable док повезани корисник може да се види само преко Plex-а. Unknown са разлогом favorites_member_not_read док омиљени повезаног корисника нису недавно потпуно прочитани, и са разлогом favorites_unreadable када сачувани омиљени нису могли да се прочитају. После надоградње чињенице о омиљенима остају unknown док први пролаз не прочита омиљене.",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "Корисничка имена корисника који су субјекат означили као омиљени, рачунато као за favorited_by_user_ids; unknown са разлогом user_not_found када неки од њих више не постоји, и из истих разлога као favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "true када омиљено прочитано са Jellyfin-а или Emby-ја покрива субјекат, рачунато као за favorited_by_user_ids, без обзира на то да ли је налог повезан са Scryer корисником. false када су омиљени сваког налога на сваком укљученом Jellyfin и Emby серверу недавно у потпуности прочитани и ниједан не покрива субјекат. Unknown са разлогом audience_favorites_not_read док омиљени неког налога на таквом серверу нису недавно потпуно прочитани, са разлогом audience_favorites_unsupported док је укључен Plex сервер, јер Plex налози могу имати омиљене које Scryer не може да прочита, и са разлогом favorites_unsupported, favorite_member_unobservable или favorites_unreadable као за favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "true када је подносилац означио субјекат као омиљени, рачунато као за favorited_by_user_ids; absent са разлогом title_not_requested када га нико није затражио, unknown са разлогом requester_not_linked када подносилац нема повезан налог медијског сервера, са разлогом favorites_member_not_read када омиљени подносиоца нису недавно потпуно прочитани, и са разлогом favorites_unsupported, favorite_member_unobservable или favorites_unreadable као за favorited_by_user_ids.",
  "settings.refLifecycleFactsSeasonProgressValue":
    "Једна ставка по сезони у опсегу, по броју сезоне. Пуштена епизода се рачуна у то докле је гледалац стигао без обзира на датум емитовања; сезона са епизодом за коју не може да се утврди да ли је емитована има null бројеве емитованих и гледаних. Подаци подносиоца су подаци најбољег појединачног подносиоца, а null када нико није затражио наслов. Unknown са разлогом requester_not_linked или requester_not_yet_swept када подносилац не може да се прати. Unknown док су сигнали гледања непотпуни или застарели, или док пуштена ставка нема повезаног корисника; absent са разлогом not_a_series за филм.",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "Највиша сезона и епизода коју је неки подносилац пустио или сада пушта; поновно гледање раније епизоде је никада не снижава. Absent са разлогом title_not_requested када нико није затражио наслов, и са разлогом never_watched када ниједан подносилац није пустио нити пушта епизоду у опсегу; unknown са разлогом requester_not_linked или requester_not_yet_swept када подносилац не може да се прати. Unknown док су сигнали гледања непотпуни или застарели, или док пуштена ставка нема повезаног корисника; absent са разлогом not_a_series за филм.",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "Број епизоде најдаље епизоде из requester_furthest_season_number, унутар њене сезоне. Absent са разлогом title_not_requested када нико није затражио наслов, и са разлогом never_watched када ниједан подносилац није пустио нити пушта епизоду у опсегу; unknown са разлогом requester_not_linked или requester_not_yet_swept када подносилац не може да се прати. Unknown док су сигнали гледања непотпуни или застарели, или док пуштена ставка нема повезаног корисника; absent са разлогом not_a_series за филм.",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "Емитоване епизоде најдаље сезоне које је тамошњи подносилац пустио, као проценат емитованих епизода сезоне. Епизода која се сада пушта помера најдаљу сезону, али се рачуна као пуштена тек када пролаз забележи репродукцију. Unknown са разлогом episode_air_date_unresolved када та сезона има епизоду за коју не може да се утврди да ли је емитована. Absent са разлогом title_not_requested када нико није затражио наслов, и са разлогом never_watched када ниједан подносилац није пустио нити пушта епизоду у опсегу; unknown са разлогом requester_not_linked или requester_not_yet_swept када подносилац не може да се прати. Unknown док су сигнали гледања непотпуни или застарели, или док пуштена ставка нема повезаног корисника; absent са разлогом not_a_series за филм.",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "Сезона најскорије репродукције подносиоца, укључујући епизоду која се сада пушта. Unknown са разлогом episode_play_time_missing када нека од његових репродукција нема време. Absent са разлогом title_not_requested када нико није затражио наслов, и са разлогом never_watched када ниједан подносилац није пустио нити пушта епизоду у опсегу; unknown са разлогом requester_not_linked или requester_not_yet_swept када подносилац не може да се прати. Unknown док су сигнали гледања непотпуни или застарели, или док пуштена ставка нема повезаног корисника; absent са разлогом not_a_series за филм.",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "Број епизоде најскорије репродукције подносиоца, укључујући епизоду која се сада пушта, унутар њене сезоне. Unknown са разлогом episode_play_time_missing када нека од његових репродукција нема време. Absent са разлогом title_not_requested када нико није затражио наслов, и са разлогом never_watched када ниједан подносилац није пустио нити пушта епизоду у опсегу; unknown са разлогом requester_not_linked или requester_not_yet_swept када подносилац не може да се прати. Unknown док су сигнали гледања непотпуни или застарели, или док пуштена ставка нема повезаног корисника; absent са разлогом not_a_series за филм.",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "Једна ставка по повезаном кориснику који је пустио епизоду у опсегу, по ID-ју корисника. Unknown са разлогом user_not_found када неки од њих више не постоји. Unknown док су сигнали гледања непотпуни или застарели, или док пуштена ставка нема повезаног корисника; absent са разлогом not_a_series за филм.",
  "settings.refLifecycleFileAudioLanguages": "Језици звука присутни у датотеци",
  "settings.refLifecycleFileSubtitleLanguages":
    "Језици титлова присутни у датотеци",
  "settings.refLifecycleFileAddedAt":
    "RFC3339 временска ознака додавања датотеке",
  "settings.refLifecycleFactsSeriesMovies":
    "Филмови повезани у временску линију ове серије, сваки са својим ознакама. Постоји само за серије: кључ потпуно недостаје за субјекат филма, а за серију без повезаних филмова постоји као позната празна листа. add_tags и remove_tags их никада не уписују; делују на наслов субјекта.",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "Једна ставка по повезаном филму; погледајте input.observations.series_movies.value[] испод",
  "settings.refLifecycleSectionSeriesMovies":
    "— Једна ставка по повезаном филму у input.facts.series_movies",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— Једна ставка по повезаном филму у input.observations.series_movies.value",
  "settings.refLifecycleSeriesMovieLinkId": "Идентификатор везе серије и филма",
  "settings.refLifecycleSeriesMovieName": "Наслов повезаног филма",
  "settings.refLifecycleSeriesMovieYear":
    "Година изласка повезаног филма, када је позната",
  "settings.refLifecycleSeriesMovieMonitored":
    "Да ли је прибављање укључено за овај повезани филм",
  "settings.refLifecycleSeriesMovieHasFile":
    "Да ли овај повезани филм има датотеку на диску",
  "settings.refLifecycleSeriesMovieTags":
    "Кориснички дефинисане ознаке на овом повезаном филму, из истог регистра као ознаке наслова. Филм серије има своје ознаке; не наслеђује ознаке серије.",
  "settings.ruleBuilderModeLabel": "Уређивач",
  "settings.ruleBuilderModeSimple": "Једноставни",
  "settings.ruleBuilderUnavailable":
    "Извор овог правила је ручно уређен или није настао у једноставном градитељу, па може да се уређује само као Rego.",
  "settings.ruleBuilderEditAsRego": "Уреди као Rego",
  "settings.ruleBuilderEditAsRegoTitle": "Уредити ово правило као Rego?",
  "settings.ruleBuilderEditAsRegoIntro":
    "Када уредите код, правило мора остати напредно и више не може да се отвори у једноставном уређивачу, чак ни после чувања.",
  "settings.ruleBuilderIncomplete":
    "Неки избори нису довршени. Исправите ставке означене у градитељу, па сачувајте.",
  "settings.ruleBuilderConditions": "Услови",
  "settings.ruleBuilderJoinAll": "Сви услови се подударају",
  "settings.ruleBuilderJoinAny": "Било који услов се подудара",
  "settings.ruleBuilderAddCondition": "Додај услов",
  "settings.ruleBuilderActionSubject": "Делује на",
  "settings.ruleBuilderAction": "Радња",
  "settings.ruleBuilderActionPlaceholder": "Изаберите радњу",
  "settings.ruleBuilderActionConditions": "Само када",
  "settings.ruleBuilderActionConditionsHelp":
    "Ова радња се покреће само када се и ово подудара, поред услова правила. Друге радње нису погођене.",
  "settings.ruleBuilderAddActionCondition": "Додај услов само за ову радњу",
  "settings.ruleBuilderAddAction": "Додај радњу",
  "settings.ruleBuilderProblemActionRequired": "Изаберите радњу.",
  "settings.ruleBuilderFact": "Чињеница",
  "settings.ruleBuilderFactPlaceholder": "Изаберите чињеницу",
  "settings.ruleBuilderOperator": "Поређење",
  "settings.ruleBuilderValue": "Вредност",
  "settings.ruleBuilderDays": "Дани",
  "settings.lifecycleBuilderActionsHelp":
    "Радње се извршавају наведеним редом. Радње које не могу да се комбинују онемогућавају се када се изабере конфликтна.",
  "settings.ruleBuilderOutputConflict":
    "Не може да се комбинује са {{outputs}}.",
  "settings.ruleBuilderQualityProfilePlaceholder": "Изаберите профил квалитета",
  "settings.ruleBuilderUserPlaceholder": "Изаберите корисника",
  "settings.ruleBuilderListPlaceholder": "Изаберите листу",
  "settings.lifecycleBuilderLibraryPlaceholder": "Изаберите библиотеку",
  "settings.lifecycleBuilderRootPlaceholder": "Изаберите коренску фасциклу",
  "settings.ruleBuilderTagsPlaceholder": "Изаберите ознаке",
  "settings.ruleBuilderNoTags": "Још нису направљене ознаке.",
  "settings.ruleBuilderActionChoice": "Опција",
  "settings.ruleBuilderActionChoicePlaceholder": "Изаберите опцију",
  "settings.ruleBuilderProblemActionChoiceRequired":
    "Изаберите опцију за ову радњу.",
  "settings.ruleBuilderTranscodeProfilePlaceholder":
    "Изаберите профил транскодирања",
  "settings.ruleBuilderNoTranscodeProfiles":
    "Још нису направљени профили транскодирања.",
  "settings.lifecycleSequenceStepTranscodeKeep":
    "Транскодирај, задржи оригинал",
  "settings.lifecycleSequenceStepTranscodeReplace":
    "Транскодирај, замени оригинал",
  "settings.lifecycleExecutionReason.transcodeProfileUnresolved":
    "Задржано: ниједан профил транскодирања нема име које ово правило наводи.",
  "settings.lifecycleExecutionReason.transcodeRefused":
    "Задржано: датотека није могла да се стави у ред за транскодирање. Датотеке остају какве јесу и корак се понавља.",
  "error.reason.LIFECYCLE_TRANSCODE_PROFILE_NOT_FOUND":
    "Ниједан профил транскодирања нема име које ово правило наводи.",
  "settings.refLifecycleFileTranscoded":
    "true када је ову датотеку направило Scryer транскодирање",
  "settings.refLifecycleFileTranscodeProfile":
    "Име профила транскодирања који је направио ову датотеку; absent када датотека није транскодирана",
  "settings.refLifecycleFileSource":
    "Чињенице о датотеци од које је ова направљена; за датотеку која није транскодирана, сама датотека",
  "settings.refLifecycleSectionFileSource":
    "— Извор сваке датотеке у input.facts.files",
  "settings.refLifecycleSectionObsFileSource":
    "— Извор сваке датотеке у input.observations.files.value",
  "settings.ruleBuilderOpIsTrue": "је тачно",
  "settings.ruleBuilderOpIsFalse": "је нетачно",
  "settings.ruleBuilderOpEquals": "једнако је",
  "settings.ruleBuilderOpNotEquals": "није једнако",
  "settings.ruleBuilderOpGreaterThan": "веће је од",
  "settings.ruleBuilderOpGreaterOrEqual": "најмање је",
  "settings.ruleBuilderOpLessThan": "мање је од",
  "settings.ruleBuilderOpLessOrEqual": "највише је",
  "settings.ruleBuilderOpContains": "садржи",
  "settings.ruleBuilderOpNotContains": "не садржи",
  "settings.ruleBuilderOpIsEmpty": "је празно",
  "settings.ruleBuilderOpIsNotEmpty": "није празно",
  "settings.ruleBuilderOpMoreThanDaysAgo": "је пре више од N дана",
  "settings.ruleBuilderOpLessThanDaysAgo": "је пре мање од N дана",
  "settings.ruleBuilderOpHasValue": "има вредност",
  "settings.ruleBuilderOpHasNoValue": "нема вредност",
  "settings.ruleBuilderProblemNoConditions": "Додајте бар један услов.",
  "settings.ruleBuilderOpIsOneOf": "је једно од",
  "settings.ruleBuilderOpIsNotOneOf": "није ниједно од",
  "settings.ruleBuilderOpContainsAny": "садржи било шта од",
  "settings.ruleBuilderOpContainsNone": "не садржи ништа од",
  "settings.ruleBuilderValues": "Вредности",
  "settings.ruleBuilderValuesPerLine": "Једна вредност по реду",
  "settings.ruleBuilderProblemNoOutputs": "Изаберите бар један исход.",
  "settings.ruleBuilderProblemFactRequired": "Изаберите чињеницу.",
  "settings.ruleBuilderProblemFactUnknown":
    "Ова чињеница није доступна за ово правило.",
  "settings.ruleBuilderProblemOperatorInvalid":
    "Изаберите поређење за ову чињеницу.",
  "settings.ruleBuilderProblemValueRequired": "Унесите вредност.",
  "settings.ruleBuilderProblemValueNotNumber": "Унесите број.",
  "settings.ruleBuilderProblemValueNotDays":
    "Унесите цео број дана, до 100000.",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "Ова вредност садржи знакове које правило не може да садржи.",
  "settings.ruleBuilderProblemValueDuplicate":
    "Свака ставка може бити наведена само једном.",
  "settings.ruleBuilderProblemOutputNotInScope":
    "Ова опција није доступна за ово правило.",
  "settings.ruleBuilderProblemOutputsConflict":
    "Ова опција не може да се комбинује са другом изабраном опцијом.",
  "settings.ruleBuilderProblemOutputRequired":
    "Изаберите једно од: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotWhole": "Унесите цео број.",
  "settings.ruleBuilderProblemValueOutOfRange":
    "Овај број је ван дозвољеног опсега.",
  "settings.ruleBuilderProblemValueNotOffered":
    "Изаберите једну од понуђених вредности.",
  "settings.ruleBuilderProblemValueInvalid":
    "Ова вредност има знакове који овде нису дозвољени.",
  "settings.ruleBuilderProblemValueTooLong": "Ова вредност је предугачка.",
  "settings.ruleBuilderProblemValueTooMany": "Ова листа има превише ставки.",
  "settings.ruleBuilderProblemOutputUnknown":
    "Ово правило наводи опцију коју ова верзија не познаје.",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "Овој опцији је потребно и {{outputs}}.",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "Више се не нуди: {{values}}. Правило га задржава док не изаберете друго.",
  "settings.ruleBuilderSchemaLoading":
    "Учитавање једноставног уређивача. Rego уређивач у међувремену ради.",
  "settings.ruleBuilderSchemaFailed":
    "Једноставни уређивач није могао да се учита. Уредите правило као Rego или поново отворите страницу да покушате поново.",
  "settings.scoringBuilderOutputs": "Бодови",
  "settings.scoringBuilderOutputsHelp":
    "Изаберите једно: додајте бодове издању или блокирајте издање. Код именује ставку бодова у трагу одлуке.",
  "settings.scoringBuilderAdjustScore": "Подеси бодове",
  "settings.scoringBuilderBlock": "Блокирај издање",
  "settings.scoringBuilderCode": "Код",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "Бодови",
  "settings.requestBuilderOutputs": "Одлука и измене",
  "settings.requestBuilderOutputsHelp":
    "Изаберите највише један глас: одобри, одбиј или задржи за преглед. Правило може и да промени шта одобрење уписује, да дода ознаке или пошаље обавештење, са гласом или без њега. Кодови разлога могу да иду уз било шта од овога.",
  "settings.requestBuilderMonitorPlaceholder": "Изаберите праћење",
  "settings.requestBuilderLanguagesPlaceholder": "Изаберите језике",
  "settings.requestDeclaredActionsTitle": "Шта ово правило може да уради",
  "settings.requestDeclaredActionsNone": "Ништа није декларисано",
  "settings.requestRuleWarningsTitle": "Упозорења",
  "settings.requestRuleWarningLocation": "Ред {{line}}, колона {{column}}:",
  "settings.requestBuilderOriginManual": "Ручно затражено",
  "settings.requestBuilderOriginPublicList": "Са јавне листе",
  "settings.requestBuilderOriginPersonalList": "Са личне листе",
  "settings.lifecycleDeclaredActionsNone": "Нема радњи",
  "settings.lifecycleDecidedActionsNone": "Нема радњи",
  "settings.lifecycleRuleWarningsTitle": "Упозорења",
  "settings.lifecycleRuleWarningLocation": "Ред {{line}}, колона {{column}}:",
  "settings.refLifecycleOutputFlagHeads":
    "Радње без вредности су логичке: дефинишите их са if, а радња се примењује када тело важи. За наслов: unmonitor, monitor, search, fetch_subtitles, delete_files и delete_title. За једну сезону серије: monitor_season, unmonitor_season, delete_season_files и fetch_season_subtitles. За једну епизоду: monitor_episode, unmonitor_episode, delete_episode_files и fetch_episode_subtitles.",
  "settings.refLifecycleOutputValueHeads":
    "Радње са вредношћу додељују литерал помоћу :=. set_quality_profile, move_to_library, move_to_root, notify, notify_season и notify_episode примају низ знакова; add_tags и remove_tags примају листу низова знакова. Ланац else може да бира између литерала; израчуната вредност се одбија.",
  "settings.refLifecycleOutputHelpers":
    "Свако друго име правила је ваш сопствени помоћник. Има ефекат само када га користи радња, unknown или reasons.",
  "settings.refLifecycleActionsTitle": "Радње",
  "settings.refLifecycleActionsOrder":
    "Scryer примењује радње субјекта овим редом, без обзира на редослед у извору: {{order}}.",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp) враћа цео број дана између RFC3339 временске ознаке и времена процене, па days_since(input.facts.added_at) > 180 значи додато пре више од 180 дана.",
  "settings.refLifecycleActionsNotify":
    "notify шаље своју поруку једном, пошто остале радње правила заиста нешто промене, или одмах када је notify једина радња правила. Ништа се не шаље када је свака радња већ била примењена. Прегледи и пробна покретања је никада не шаљу.",
  "settings.refLifecycleActionsConflicts":
    "Конфликтне радње се задржавају са разлогом уместо да се примени било која. То обухвата један субјекат, као што је monitor уз unmonitor или иста ознака и додата и уклоњена, као и наслов наспрам његових сезона или епизода и сезону наспрам њених епизода, као што је праћење серије док се бришу датотеке једне њене сезоне.",
  "settings.refLifecycleTagActionsTitle": "Радње ознака",
  "settings.refLifecycleTagActionsNote":
    "add_tags и remove_tags уписују корисничке ознаке на подударени наслов. Свака ознака мора да постоји у регистру ознака који администратор одржава у Подешавањима, а ознаке се чувају малим словима — правило које наводи ознаку која је касније обрисана задржава се са tag_not_defined уместо да је упише.",
  "settings.refLifecycleTagOscillationNote":
    "Два правила која уписују супротну измену за исту ознаку на истом наслову задржавају оба кандидата са tag_patch_conflict уместо да победи оно које се последње покренуло. Правило које додаје ознаку и друго које је уклања при каснијем покретању не хватају се на тај начин: то је грешка у писању која заувек мења ознаку тамо-амо, па ограничите опсег та два правила тако да не могу оба да се подударе.",
  "settings.lifecycleTemplateGallery": "Почетни шаблони",
  "settings.lifecycleTemplateApply": "Користи шаблон",
  "settings.lifecycleTemplateFacetMovie": "Филмови",
  "settings.lifecycleTemplateFacetShow": "Серије",
  "settings.lifecycleTemplateGraceBadge": "Одлагање: {{count}} д",
  "settings.lifecycleTemplateNoGraceBadge": "Без периода одлагања",
  "settings.lifecycleTemplateNeedsProfileBadge": "Наведите циљни профил",
  "settings.lifecycleTemplateDeadWantedTitle": "Мртве тражене ставке",
  "settings.lifecycleTemplateDeadWantedDescription":
    "Наслови које још пратите, а за које никада није стигла датотека. Чињенице су обичне вредности, па се наслов чије праћење или стање датотеке Scryer не види задржава уместо да се подудари. После периода одлагања од 30 дана опсег се уклања из праћења, а оно што је већ на диску остаје нетакнуто.",
  "settings.lifecycleTemplateLibraryAgingTitle": "Старење библиотеке",
  "settings.lifecycleTemplateLibraryAgingDescription":
    'Опрез: овај шаблон брише наслов и његове датотеке. Све што има датотеку застарева, осим ако има ознаку "keep". Прво тече период одлагања од 180 дана, а прекидачи инстанце и укључивање овог правила морају да се сложе пре него што се било шта уклони.',
  "settings.lifecycleTemplateAddedLongAgoTitle": "Додато пре више од 180 дана",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "Обухвата наслове додате пре више од 180 дана. Опсег се уклања из праћења, а датотеке остају. Наслов без забележеног датума додавања се не подудара.",
  "settings.lifecycleTemplateOversizedTitle": "Превелика издања",
  "settings.lifecycleTemplateOversizedDescription":
    'Наслови чије датотеке укупно имају више од 40 GB. Пребацује наслов на именовани профил квалитета и поново претражује. Пре чувања замените чувара места "Compact 1080p" једним од својих профила.',
  "settings.lifecycleTemplateFourKPurgeTitle": "Чишћење 4K",
  "settings.lifecycleTemplateFourKPurgeDescription":
    'Сваки наслов који има 2160p датотеку. После периода одлагања од 7 дана прелази на именовани профил квалитета и поново се претражује. Пре чувања замените чувара места "Compact 1080p" у извору једним од својих профила.',
  "settings.lifecycleTemplateRequestedExpiryTitle": "Истек затраженог медија",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    'Опрез: овај шаблон брише наслов и његове датотеке. Наслови који су стигли из захтева застаревају после 120 дана, осим ако имају ознаку "keep".',
  "settings.lifecycleTemplateDepartedRequesterTitle":
    "Подносилац који је отишао",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    'Опрез: овај шаблон брише наслов и његове датотеке. Обухвата наслове које је затражио један именовани корисник — пре чувања промените чувара места "departed-user" у корисничко име које мислите, иначе се ништа неће подударати.',
  "settings.lifecycleTemplateSystemAddedTitle": "Чишћење системски додатог",
  "settings.lifecycleTemplateSystemAddedDescription":
    "Наслови које је открило скенирање, а није их додала особа, и који имају датотеку. После 60 дана опсег се уклања из праћења, а датотеке остају где јесу.",
  "settings.lifecycleTemplateWatchedRequestedTitle":
    "Гледали су сви који су тражили",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "Опрез: овај шаблон брише наслов и његове датотеке. Обухвата затражене филмове које је сада пустио сваки њихов подносилац, после периода одлагања од 30 дана. Само филмови: Scryer бележи репродукције по филму и по епизоди, никада по серији, па се серија задржава уместо да се подудари. Такође се задржава кад год подносилац нема повезан налог медијског сервера или је последња синхронизација сигнала старија од 48 сати — делимична слика гледања није доказ за брисање.",
  "settings.lifecycleTemplateExpiredLeasesTitle":
    "Истекли рокови задржавања захтева",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "Опрез: овај шаблон брише наслов и његове датотеке. Обухвата наслове чији су сви рокови задржавања захтева истекли, после периода одлагања од 7 дана. Рок који још није почео — наслов још није увезен — остаје нетакнут, као и наслов који никада није имао рок.",
  "settings.lifecycleTemplateNoProfileTitle": "Без профила квалитета",
  "settings.lifecycleTemplateNoProfileDescription":
    "Наслови без додељеног профила квалитета. Додаје ознаку needs-review да би особа изабрала профил; ништа друго се не мења.",
  "settings.lifecycleTemplateNewestEpisodesTitle":
    "Задржи 3 најновије преузете епизоде",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "Опрез: овај шаблон на нивоу епизода уклања из праћења и брише преузете епизоде рангиране старије од три најновије по датуму емитовања. Специјали, будуће епизоде, недостајуће датотеке и нерешени датуми не добијају ранг, па се не подударају. Заштићене епизоде и даље заузимају места међу три најновије.",
  "settings.lifecycleTemplateNewestSeasonsTitle":
    "Задржи 2 најновије преузете сезоне",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "Опрез: овај шаблон на нивоу сезона уклања из праћења и брише датотеке сезона рангираних старије од две најновије према најновијој прихватљивој преузетој епизоди сваке сезоне. Специјали, будуће епизоде, недостајуће датотеке и нерешени датуми не добијају ранг; заштићене сезоне и даље заузимају места.",
  "settings.lifecycleTemplateLeftEveryListTitle": "Напустило све листе",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "Наслови које су избациле све листе, јавне или личне, када је свако напуштање обрађено и последње је старије од 30 дана. Опсег се уклања из праћења, а датотеке остају где јесу.",
  "settings.lifecycleTemplateListAddedUnwatchedTitle":
    "Додала листа, никада гледано",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "Додаје ознаку needs-review насловима које је листа додала пре више од 90 дана, а које нико није пустио. Задржава се кад год је слика гледања непотпуна. Ништа се не брише.",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "Следећа сезона када подносилац пређе 80%",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "Прати сезону када подносилац стигне до 80% емитованих епизода претходне сезоне, на пример до епизоде 8 од 10, што такође покреће њену претрагу. То се дешава у року од око 15 минута од када подносилац започне ту епизоду. Затражите само прву сезону, а свака следећа долази како се гледа. Сезона коју је подносилац већ завршио остаје нетакнута. Задржава се кад год је слика гледања непотпуна. Ништа се не брише.",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle":
    "Pulsarr: Pilot Rolling",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "За серије додате са типом праћења Пилот епизода. Када било ко од гледалаца започне пилот, остатак сезоне 1 се прати, а свака каснија сезона почиње да се прати када је било ко од гледалаца две епизоде од краја претходне сезоне. Праћење сезоне такође покреће њену претрагу. То се дешава у року од око 15 минута од почетка те епизоде. Сезона коју је неко већ завршио остаје нетакнута. Задржава се кад год је слика гледања непотпуна. Ништа се не брише.",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr: First Season Rolling",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "За серије додате са типом праћења Прва сезона. Свака каснија сезона почиње да се прати када је било ко од гледалаца две епизоде од краја претходне сезоне, што такође покреће њену претрагу. То се дешава у року од око 15 минута од почетка те епизоде. Сезона која се већ у потпуности прати, или коју је неко већ завршио, остаје нетакнута. Задржава се кад год је слика гледања непотпуна. Ништа се не брише.",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr: All Season Pilot Rolling",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "За серије додате са типом праћења Прва епизода сваке сезоне. Када било ко од гледалаца започне прву епизоду сезоне, остатак те сезоне почиње да се прати, што такође покреће њену претрагу. То се дешава у року од око 15 минута од почетка те епизоде. Сезона коју је неко већ завршио остаје нетакнута. Задржава се кад год је слика гледања непотпуна. Ништа се не брише.",
  "settings.requestRules": "Правила захтева",
  "settings.noRequestRulesFound": "Још нема правила захтева.",
  "settings.requestRulesDefault":
    "Без укљученог правила, захтеви чланова са аутоматским одобравањем се одобравају, а сваки други захтев чека преглед.",
  "settings.requestRuleEnabledUpdated": "{{name}} је ажурирано.",
  "settings.requestRuleRequesterFieldsHint":
    "Ово правило чита поља подносиоца и за чување му је потребна дозвола за управљање дозволама.",
  "settings.requestRuleLibraries": "Примењене библиотеке",
  "settings.requestRuleLibrariesAll": "Све библиотеке",
  "settings.requestRuleLibrariesHelp":
    "Оставите празно да се примењује на све библиотеке.",
  "settings.requestRuleCopy": "Копирај правило",
  "settings.requestRuleCreate": "Направи правило",
  "settings.requestRuleUpdate": "Ажурирај правило",
  "settings.requestRuleCreateNew": "Ново правило захтева",
  "settings.requestRuleCreated":
    "Правило захтева је направљено. Остаје искључено док га не укључите.",
  "settings.requestRuleUpdated": "Правило захтева је ажурирано.",
  "settings.requestRuleDeleted": "Правило захтева {{name}} је обрисано.",
  "settings.requestRuleDeleting":
    "Обрисати правило захтева {{name}}? Његове забележене одлуке се задржавају.",
  "settings.requestRuleValidationRequired":
    "Правилу захтева су потребни име и упоређивач.",
  "settings.requestRuleConfirmDiscardTitle": "Одбацити несачуване измене?",
  "settings.requestRuleConfirmDiscardDescription":
    "Упоређивач у уређивачу није сачуван. Настављање га замењује.",
  "settings.requestPreviewTitle": "Испробајте ово правило на захтеву",
  "settings.requestPreviewSubtitle":
    "Покреће један упоређивач над захтевом који опишете. Ништа се не шаље и ништа се не бележи.",
  "settings.requestPreviewRuleSelect": "Правило",
  "settings.requestPreviewRuleSelectPlaceholder": "Изаберите правило",
  "settings.requestPreviewUser": "Подносилац",
  "settings.requestPreviewUserPlaceholder": "Изаберите налог",
  "settings.requestPreviewLibrary": "Библиотека",
  "settings.requestPreviewLibraryPlaceholder": "Изаберите библиотеку",
  "settings.requestPreviewProfile": "Профил квалитета",
  "settings.requestPreviewProfilePlaceholder": "Изаберите профил",
  "settings.requestPreviewMonitor": "Праћење",
  "settings.requestPreviewLease": "Задржи",
  "settings.requestPreviewLeaseDays": "Дани",
  "settings.requestPreviewMedia": "Медиј",
  "settings.requestPreviewMediaPlaceholder": "Потражите наслов",
  "settings.requestPreviewMediaSelected": "Користи се {{title}}.",
  "settings.requestPreviewRun": "Покрени преглед",
  "settings.requestPreviewRunning": "Покретање…",
  "settings.requestPreviewMetadataPartial": "Метаподаци непотпуни",
  "settings.requestPreviewShowInput": "Прикажи улаз који је упоређивач видео",
  "settings.requestPreviewHideInput": "Сакриј улаз",
  "settings.requestPreviewInputUnavailable":
    "Улазни документ није могао поново да се прочита.",
  "settings.requestPreviewUndefinedTags":
    "Дефинишите их у Подешавања › Ознаке пре него што могу да се примене.",
  "settings.requestDecisionsTitle": "Недавне одлуке",
  "settings.requestNavRules": "Правила",
  "settings.requestNavTry": "Испробај захтев",
  "settings.requestNavDecisions": "Одлуке",
  "settings.requestDecisionsOutcomeFilter": "Исход",
  "settings.requestDecisionsOutcomeAll": "Било који исход",
  "settings.requestDecisionsColTime": "Процењено",
  "settings.requestDecisionsColOutcome": "Исход",
  "settings.requestDecisionsColVotes": "Гласови",
  "settings.requestDecisionsColReasons": "Разлози",
  "settings.requestDecisionsEmpty": "Још нема забележених одлука.",
  "settings.requestDecisionsPolicySaid": "Правила су рекла: {{outcome}}.",
  "settings.requestDecisionNoVotes": "Ниједно правило није гласало.",
  "settings.requestDecisionOtherRules": "Остала процењена правила: {{count}}",
  "settings.requestDecisionHeld": "задржано",
  "settings.requestTemplateGallery": "Почетна правила",
  "settings.requestTemplateGalleryTagNote":
    "Шаблону који додаје ознаку потребна је та ознака дефинисана у Подешавања › Ознаке; недефинисане се одбацују када се одлучује о захтеву.",
  "settings.requestTemplateApply": "Учитај у уређивач",
  "settings.requestTemplatePersonTargetedBadge": "Именује особе",
  "settings.requestTemplateNamedRequestersTitle":
    "Именовани подносиоци, садржај за породицу",
  "settings.requestTemplateNamedRequestersDescription":
    "Одобрава захтеве три именоване особе када је сертификација за породицу и означава оне најпогодније за породицу. Имена су чувари места: замените их бирачем налога пре чувања.",
  "settings.requestTemplateShortLeaseTitle": "Кратки рокови једне особе",
  "settings.requestTemplateShortLeaseDescription":
    "Одобрава захтеве једне именоване особе када траже да се медиј задржи две недеље или краће. Захтев да се задржи заувек нема број дана, па се овде не одобрава.",
  "settings.requestTemplateLowResolutionTitle": "Захтеви ниске резолуције",
  "settings.requestTemplateLowResolutionDescription":
    "Одобрава захтеве једне именоване особе када изабрани профил квалитета иде највише до 720p.",
  "settings.requestTemplateDenyAdultTitle": "Одбиј садржај за одрасле",
  "settings.requestTemplateDenyAdultDescription":
    "Одбија сваки захтев за медиј који метаподаци означавају као садржај за одрасле и бележи разлог. Никога не именује, па важи за сваког подносиоца.",
  "settings.requestTemplateMonthlyQuotaTitle": "Месечна квота одобрења",
  "settings.requestTemplateMonthlyQuotaDescription":
    "Шаље захтев на преглед када подносилац има пет одобрених у последњих тридесет дана. Никада не одбија; тражи од особе да погледа.",
  "settings.requestTemplateHoldApprovalListsTitle":
    "Задржи захтеве са листа чланова са политиком одобравања",
  "settings.requestTemplateHoldApprovalListsDescription":
    "Шаље захтев са листе на преглед када је власник листе на политици листа Одобравање. Ручни захтеви остају нетакнути.",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "Одбиј захтеве са личних листа изнад 1080p",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "Одбија захтев са личне листе члана када његов профил квалитета иде изнад 1080p. Јавне листе и ручни захтеви остају нетакнути.",
  "settings.refReqTitle": "Референца улаза захтева",
  "settings.refReqIntro":
    "Правило захтева чита један документ који описује захтев, особу која га је поднела, библиотеку на коју циља и шта Scryer зна о медију. Чињенице су обичне вредности. Чињеница коју Scryer није могао да утврди једноставно недостаје, а правило које чита недостајућу чињеницу задржава захтев за особу уместо да погађа — ту заштиту никада не пишете сами.",
  "settings.refReqOutputTitle": "Шта правило захтева дефинише",
  "settings.refReqOutputIntro":
    "Правило мора да дефинише глас, вредност која обликује одобрење или add_tags; правило које не дефинише ништа од тога одбија се при чувању. Главе са вредношћу примају обичне литерале помоћу :=.",
  "settings.refReqOutputApprove":
    "approve — захтев може да се одобри а да га особа не види.",
  "settings.refReqOutputDeny":
    "deny — захтев се одбија. Међу правилима, одбијање има предност над сваким другим гласом; унутар једног правила, manual има предност над deny.",
  "settings.refReqOutputManual":
    "manual — захтев иде особи осим ако га друго правило не одбије. Правило које има грешку или је задржано рачуна се као manual.",
  "settings.refReqOutputTags":
    'add_tags := ["…"] — ознаке за наслов, примењују се само при одобрењу.',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "Profile name" — одобрава са овим профилом квалитета уместо траженог.',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 — одобрава са овим роком. 0 задржава наслов заувек; иначе од 1 до 3650 дана.",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" — одобрава са овим праћењем: MONITORED или UNMONITORED за филмове; FUTURE_EPISODES, MISSING_AND_FUTURE_EPISODES, ALL_EPISODES, PILOT, ALL_SEASON_PILOTS или NONE за серије и аниме.',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] — одобрава праћење само ових сезона, за серије и аниме. Замењује тражено праћење и не може да се комбинује са set_monitor.",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] и set_preferred_audio_languages := ["jpn", "eng"] — замењују тражене листе језика звука.',
  "settings.refReqOutputNotify": 'notify := "…" — шаље ово обавештење.',
  "settings.refReqOutputShapingOutcome":
    "Аутоматски одобрен захтев добија ове вредности. Захтев задржан за преглед приказује их одобраваоцу као предлоге, а одбијени их наводи само у свом трагу. Када два правила поставе различите вредности за исту ствар, захтев се задржава за преглед.",
  "settings.refReqOutputNoSchedule":
    "Правила захтева немају распоред: покрећу се за сваки захтев и при претходној провери подносиоца.",
  "settings.refReqOutputReasons":
    'reasons contains "…" — стабилни кодови који се приказују подносиоцу.',
  "settings.refReqOutputNoPackage":
    "Не пишите package нити import ред. Scryer генерише оба и уклања их када упоређивач предаје овом уређивачу.",
  "search.keepFor": "Задржи",
  "search.keepForForever": "Заувек",
  "search.keepForDays": "{{count}} дана",
  "search.keepForDays.one": "{{count}} дан",
  "search.keepForDays.few": "{{count}} дана",
  "search.keepForCustom": "Број дана…",
  "search.keepForCustomLabel": "Дани задржавања",
  "search.keepForHelp":
    "Колико дуго Scryer задржава овај медиј за вас. Када време истекне, правило животног циклуса може да га уклони; задржавање заувек никада не истиче.",
  "requests.preflightAutoApprove": "Ово ће бити аутоматски одобрено",
  "requests.preflightManualReview": "Ово захтева одобрење",
  "requests.preflightDeny": "Ово би било одбијено: {{reasons}}",
  "requests.preflightTags": "Биће означено са {{tags}}.",
  "requests.shapingTitle": "Одобрење би било промењено у",
  "requests.shapingSetBy": "поставило {{rule}}",
  "requests.shapingConflict":
    "{{head}}: правила постављају различите вредности, па одлучује особа",
  "requests.shapingSuggested": "Предложило правило {{rule}}",
  "requests.shapingLeaseDays": "{{count}} дана",
  "requests.shapingLeaseDays.one": "{{count}} дан",
  "requests.shapingLeaseDays.few": "{{count}} дана",
  "requests.shapingSeasons": "Сезоне {{seasons}}",
  "requests.fallbackShapingConflict":
    "Правила постављају различите вредности за исту ствар, па одлучује особа.",
  "requests.fallbackShapingInvalid":
    "Правила би одобрила, али вредност коју постављају не може да се примени на овај захтев, па одлучује особа.",
  "requests.fallbackReportConflict":
    "Правила пријава се не слажу око ове пријаве, па одлучује особа.",
  "settings.refReqSectionReport":
    "— Пријава лоше датотеке о којој одлучује правило пријава; не постоји за захтев за медиј",
  "settings.refReqReportReason":
    "corrupted, wrong_content, wrong_language, audio_out_of_sync, poor_quality или other",
  "settings.refReqReportRemediation":
    "Шта је подносилац пријаве тражио: mark_bad или recycle_and_search",
  "settings.refReqReportProvenance":
    "grabbed када датотека потиче из познатог узимања, иначе unknown",
  "settings.refReqReportHasDetails":
    "Да ли је подносилац пријаве описао проблем",
  "settings.refReqReportTitleId": "Наслов пријављене датотеке",
  "settings.refReqReportMediaFileId":
    "Пријављена датотека; путање се не откривају",
  "settings.refReqReportAffectedEpisodeIds":
    "Епизоде које пријављена датотека садржи",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "Везе серије и филма којима пријављена датотека служи",
  "settings.refReqSectionReportFacts":
    "— Шта Scryer зна о подносиоцу пријаве и медију",
  "settings.refReqSectionReportObservations":
    "— Да ли је свака чињеница пријаве позната",
  "settings.refReqReportFactsReporterRequestedMedia":
    "true када је одобрени захтев подносиоца пријаве направио наслов и обухватио пријављени медиј",
  "settings.refReqReportFactsReporterRequestedMediaValue":
    "Вредност чињенице када је позната",
  "settings.requestPreviewReportReview":
    "Слање ове пробне пријаве оставило би је на преглед.",
  "settings.requestPreviewReportReject":
    "Слање ове пробне пријаве би је одбило.",
  "settings.requestPreviewReportMarkBad":
    "Слање ове пробне пријаве означило би датотеку као лошу. Тражено брисање и претрага би и даље чекали администратора.",
  "requests.preflightReason": "Разлог: {{reason}}.",
  "requests.preflightMetadataPartial":
    "Scryer није могао да прочита све о овом наслову, па ће одлучити особа.",
  "requests.leaseForever": "Задржано заувек",
  "requests.leaseRequested": "Тражено за {{count}} дана",
  "requests.leaseRequested.one": "Тражено за {{count}} дан",
  "requests.leaseRequested.few": "Тражено за {{count}} дана",
  "requests.leaseDormant": "{{count}} дана од првог увоза",
  "requests.leaseDormant.one": "{{count}} дан од првог увоза",
  "requests.leaseDormant.few": "{{count}} дана од првог увоза",
  "requests.leaseActive": "Задржано до {{date}}",
  "requests.leaseExpired": "Рок задржавања је истекао",
  "requests.leaseReleased": "Рок задржавања је ослобођен",
  "requests.decisionTitle": "Како је ово одлучено",
  "requests.decisionPolicySaid":
    "Правила су рекла: {{outcome}}; о захтеву је одлучило нешто друго.",
  "requests.decisionVotes": "Гласови правила",
  "requests.decisionNothingToShow":
    "Ниједно правило није имало шта да каже о овом захтеву.",
  "requests.decisionOutcomeAutoApprove": "Одобрено правилом",
  "requests.decisionOutcomeManualReview": "Послато на преглед",
  "requests.decisionOutcomeDeny": "Одбијено правилом",
  "requests.denyReason": "Одбијено јер: {{reasons}}",
  "requests.policyTagsLabel": "Било би означено",
  "requests.voteApprove": "одобри",
  "requests.voteDeny": "одбиј",
  "requests.voteManual": "преглед",
  "requests.voteAbstain": "без мишљења",
  "requests.voteNone": "без гласа",
  "requests.voteFailed": "покретање неуспело",
  "requests.fallbackRuleManual": "Правило је затражило да особа погледа ово.",
  "requests.fallbackHeld":
    "Правило није могло да одлучи, јер је нешто што чита било непознато.",
  "requests.fallbackError":
    "Правило није успело да се покрене, па је захтев отишао особи.",
  "requests.fallbackErrorRules":
    "Није успело покретање: {{rules}}, па је захтев отишао особи.",
  "requests.fallbackNoRuleMatched":
    "Ниједно правило се није подударило са овим захтевом.",
  "requests.fallbackLibraryPermission":
    "Одобрено дозволом подносиоца за аутоматско одобравање захтева.",
  "requests.approvedLease": "Задржи",
  "requests.approvedLeaseKeepForever": "Заувек, како је тражено",
  "requests.approvedLeaseKeepRequested": "{{count}} дана, како је тражено",
  "requests.approvedLeaseKeepRequested.one": "{{count}} дан, како је тражено",
  "requests.approvedLeaseKeepRequested.few": "{{count}} дана, како је тражено",
  "requests.approvedAudioLanguages": "Језици звука",
  "requests.approvedTags": "Ознаке",
  "requests.approvedTagsHelp":
    "Примењују се на наслов када одобрите. Унапред попуњено оним што су правила дала; додајте или уклоните било коју ознаку коју је администратор дефинисао у Подешавања > Ознаке.",
  "requests.approvedTagsNone": "Ниједна ознака неће бити примењена.",
  "requests.claimsShow": "Задржавање",
  "requests.claimsHide": "Сакриј задржавање",
  "requests.claimsEmpty": "Ништа не задржава овај наслов.",
  "requests.claimExpiresAt": "Задржано до {{date}}",
  "requests.claimDurationDays": "{{count}} дана, почев од првог увоза",
  "requests.claimDurationDays.one": "{{count}} дан, почев од првог увоза",
  "requests.claimDurationDays.few": "{{count}} дана, почев од првог увоза",
  "requests.claimReleasedReason": "Ослобођено: {{reason}}",
  "requests.claimStateDormant": "Чека увоз",
  "requests.claimStateActive": "Задржава",
  "requests.claimStateExpired": "Истекло",
  "requests.claimStateReleased": "Ослобођено",
  "requests.claimStateConverted": "Замењено",
  "requests.claimExtend": "Продужи",
  "requests.claimExtendTitle": "Продужи ово задржавање",
  "requests.claimExtendUntil": "Задржи до",
  "requests.claimMakePermanent": "Задржи трајно",
  "requests.claimRelease": "Ослободи",
  "requests.claimReleaseTitle": "Ослободи ово задржавање",
  "requests.claimReleaseReason": "Разлог",
  "requests.claimReleaseReasonPlaceholder": "Зашто се ово задржавање укида",
  "requests.claimReleaseReasonHelp":
    "Разлог је обавезан; бележи се уз задржавање.",
  "status.requestApprovedClaimFailed":
    "Одобрено: {{name}}, али га ништа не задржава: {{error}}",
  "status.claimExtended": "Задржавање је продужено.",
  "status.claimMadePermanent": "Наслов је сада трајно задржан.",
  "status.claimReleased": "Задржавање је ослобођено.",
  "settings.refReqSectionInput": "— Захтев о коме се одлучује",
  "settings.refReqInputSchemaVersion":
    "Верзија облика овог документа; мења се само када се додају поља",
  "settings.refReqInputEvaluationTime":
    "RFC3339 временска ознака процене захтева",
  "settings.refReqSectionNow":
    "— Сат у време процене, за правила која зависе од тога када захтев стигне",
  "settings.refReqNowWeekday":
    "Дан у недељи по UTC, малим словима и на енглеском (monday … sunday)",
  "settings.refReqNowHourUtc": "Сат у дану по UTC, од 0 до 23",
  "settings.refReqSectionRequester":
    "— Особа која је поднела захтев. Упоређивачу који чита било шта од овога потребна је дозвола за управљање дозволама да би се сачувао",
  "settings.refReqRequesterUserId": "Идентификатор налога подносиоца",
  "settings.refReqRequesterUsername": "Корисничко име налога подносиоца",
  "settings.refReqRequesterAccountKind":
    "Како је налог направљен: local, или external_auto_provisioned за налог направљен при првој пријави преко добављача идентитета",
  "settings.refReqRequesterAppPermissions":
    "Дозволе на нивоу апликације које налог има",
  "settings.refReqRequesterLibraryPermissions":
    "Дозволе које налог има у библиотеци из које се тражи",
  "settings.refReqRequesterLinkedProviders":
    "Добављачи медијских сервера и идентитета које је налог повезао",
  "settings.refReqRequesterCreatedAt":
    "Када је налог направљен; не постоји за налог направљен пре него што га је Scryer бележио",
  "settings.refReqRequesterLastLoginAt":
    "Када се налог последњи пут пријавио; не постоји када Scryer нема запис о пријави",
  "settings.refReqRequesterAccountAgeDays":
    "Цели дани од прављења налога; не постоји када не постоји време прављења",
  "settings.refReqSectionLibrary": "— Библиотека на коју захтев циља",
  "settings.refReqLibraryId": "Идентификатор библиотеке",
  "settings.refReqLibraryName": "Име библиотеке",
  "settings.refReqLibraryFacet":
    "Врста медија у библиотеци (movie, series или anime)",
  "settings.refReqLibraryIsDefault":
    "true када је ово подразумевана библиотека за своју врсту",
  "settings.refReqSectionRequest": "— Шта је тражено",
  "settings.refReqRequestOrigin":
    "Одакле је захтев дошао: manual, public_list или personal_list",
  "settings.refReqRequestTitle": "Наслов какав је био у време захтева",
  "settings.refReqRequestYear": "Година изласка, када ју је добављач знао",
  "settings.refReqRequestExternalIds":
    "Идентификатори добављача; погледајте input.request.external_ids испод",
  "settings.refReqRequestQualityProfileId":
    "Идентификатор профила квалитета који је подносилац изабрао",
  "settings.refReqRequestQualityProfileName": "Име тог профила",
  "settings.refReqRequestMonitorType":
    "Праћење које је подносилац тражио, малим словима, без размака, цртица и доњих црта (на пример allepisodes)",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "Колико сезона је навео напредни избор праћења",
  "settings.refReqRequestMonitorSelectionSeasons":
    "Бројеви сезона које је навео напредни избор праћења, најнижи први; null када нема избора",
  "settings.refReqRequestLeaseForever":
    "true када је подносилац тражио да се медиј задржи заувек",
  "settings.refReqRequestLeaseDays":
    "Колико дана је подносилац тражио да се задржи; null када је тражио заувек",
  "settings.refReqRequestRequiredAudioLanguages":
    "Језици звука за које је подносилац рекао да наслов мора да их има. null препушта библиотеци; празна листа тражи да нема захтева",
  "settings.refReqRequestPreferredAudioLanguages":
    "Језици звука које подносилац преферира, по реду. null препушта библиотеци",
  "settings.refReqRequestList":
    "Листа која је послала захтев; погледајте input.request.list испод. Не постоји за ручни захтев",
  "settings.refReqSectionExternalIds":
    "— Идентификатори добављача у input.request.external_ids",
  "settings.refReqSectionRequestList":
    "— Листа иза захтева са листе, у input.request.list. Не постоји за ручни захтев и када листа није могла да се прочита",
  "settings.refReqRequestListSubscriptionId": "Идентификатор листе",
  "settings.refReqRequestListName":
    "Име листе; не постоји за личну листу, која се никада не наводи по имену",
  "settings.refReqRequestListScope": "public или personal",
  "settings.refReqRequestListMode":
    "Шта листа ради са својим ставкама: add, hold, request или discover",
  "settings.refReqRequestListProvider": "Добављач листе",
  "settings.refReqRequestListOwnerIsRequester":
    "true када је власник листе подносилац",
  "settings.refReqRequestListOwnerListPolicy":
    "Политика листа власника: auto, approval или none; approval када ниједна није сачувана",
  "settings.refReqRequestListRank":
    "Ранг ставке на листи; не постоји када је листа не рангира",
  "settings.refReqRequestListIsWatchlist":
    "true када је листа власникова сопствена листа за касније гледање на повезаном налогу",
  "settings.refReqRequestListSourceType":
    "Врста листе код добављача, малим словима (на пример watchlist, plantowatch или list)",
  "settings.refReqExternalIdsTmdb":
    "TMDB идентификатор, када га је добављач имао",
  "settings.refReqExternalIdsImdb":
    "IMDb идентификатор, када га је добављач имао",
  "settings.refReqExternalIdsTvdb":
    "TVDB идентификатор, када га је добављач имао",
  "settings.refReqSectionFacts":
    "— Шта Scryer зна о медију и о историји овог подносиоца. Чињеница коју Scryer није могао да утврди недостаје, а читање недостајуће чињенице задржава захтев за особу",
  "settings.refReqFactsAgeRating":
    "Најмањи узраст који сертификација подразумева",
  "settings.refReqFactsCertifications":
    "Свака сертификација коју метаподаци садрже; погледајте input.facts.certifications[] испод",
  "settings.refReqFactsCertificationLabel":
    "Ознака америчке сертификације (на пример G, PG, PG-13, R)",
  "settings.refReqFactsCertificationRank":
    "Та ознака као број, најнижа прва, да би правила могла да пореде уместо да набрајају ознаке",
  "settings.refReqFactsCommonsenseRecommended":
    "Да ли Common Sense Media препоручује наслов за његов узрасни опсег",
  "settings.refReqFactsGenres": "Имена жанрова наслова",
  "settings.refReqFactsCanonicalTagKeys":
    "Scryer канонски кључеви ознака за наслов",
  "settings.refReqFactsThemes": "Имена тема наслова",
  "settings.refReqFactsIsAdult":
    "Да ли метаподаци означавају наслов као садржај за одрасле",
  "settings.refReqFactsRating": "Збирна оцена из метаподатака",
  "settings.refReqFactsRatingsBySource": "Исте оцене по извору који их је дао",
  "settings.refReqFactsTmdbVoteAverage": "Просечна оцена на TMDB-у",
  "settings.refReqFactsTmdbVoteCount":
    "Од колико гласова се састоји тај просек",
  "settings.refReqFactsPopularity": "Оцена популарности добављача",
  "settings.refReqFactsRuntimeMinutes": "Трајање у минутима",
  "settings.refReqFactsOriginalLanguage": "Код оригиналног језика",
  "settings.refReqFactsCountry": "Земља порекла",
  "settings.refReqFactsNetwork": "Мрежа која га је емитовала",
  "settings.refReqFactsStudio": "Студио који га је направио",
  "settings.refReqFactsContentStatus":
    "Статус садржаја код добављача (на пример Continuing, Ended)",
  "settings.refReqFactsReleaseDate": "Датум изласка, за филмове",
  "settings.refReqFactsFirstAired": "Датум првог емитовања, за серије",
  "settings.refReqFactsReleaseAgeDays":
    "Пре колико дана је изашао или први пут емитован",
  "settings.refReqFactsAwardCount": "Колико награда метаподаци бележе",
  "settings.refReqFactsQualityProfileTiers":
    "Имена нивоа у профилу квалитета који је подносилац изабрао",
  "settings.refReqFactsQualityProfileMaxResolution":
    "Највиша вертикална резолуција коју тај профил дозвољава, у пикселима",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "Да ли тај профил наставља са надоградњама после првог узимања",
  "settings.refReqFactsExistsInLibraryIds":
    "Библиотеке које већ садрже овај наслов",
  "settings.refReqFactsPreviousRequestCount":
    "Колико пута је било ко раније тражио овај наслов",
  "settings.refReqFactsPreviouslyDenied":
    "Да ли је неки од тих ранијих захтева одбијен",
  "settings.refReqFactsPreviouslyApproved":
    "Да ли је неки од тих ранијих захтева одобрен",
  "settings.refReqFactsPendingRequestCount":
    "Колико захтева овог подносиоца још чека",
  "settings.refReqFactsApprovedLast30d":
    "Колико захтева овог подносиоца је одобрено у последњих тридесет дана",
  "settings.refReqFactsDeniedLast30d":
    "Колико их је одбијено у последњих тридесет дана",
  "settings.refReqFactsTotalApproved":
    "Колико захтева овог подносиоца је икада одобрено",
  "settings.refReqFactsActiveLeaseCount":
    "За колико наслова овај подносилац тренутно има рок задржавања",
  "settings.refReqFactsDaysSinceLastRequest":
    "Дани откако је овај подносилац последњи пут нешто тражио",
  "settings.refReqFactsLibraryTitleCount":
    "Колико наслова садржи циљна библиотека",
  "settings.refReqFactsSeasonCount": "Колико сезона серија има, за серије",
  "settings.refReqFactsEpisodeCount":
    "Колико редовних епизода серија има, за серије",
  "settings.refReqFactsAiredEpisodeCount":
    "Колико је тих епизода емитовано до дана процене",
  "settings.refReqFactsUnairedEpisodeCount":
    "Колико тих епизода још није емитовано",
  "settings.refReqFactsNextEpisodeAirDate": "Када се емитује следећа епизода",
  "settings.refReqFactsTheatricalReleaseDate":
    "Датум биоскопског изласка, за филмове",
  "settings.refReqFactsDigitalReleaseDate":
    "Датум дигиталног изласка, за филмове",
  "settings.refReqFactsPhysicalReleaseDate":
    "Датум физичког изласка (диск), за филмове",
  "settings.refReqFactsHomeReleaseAvailable":
    "Да ли је филм изашао у дигиталном облику или на диску",
  "settings.refReqFactsDaysUntilRelease": "Дани до првог изласка филма",
  "settings.refReqFactsOtherRequesterCount":
    "Колико других чланова је тражило овај наслов",
  "settings.refReqFactsPendingByOtherRequester":
    "Да ли захтев другог члана за овај наслов чека",
  "settings.refReqFactsOnRequesterWatchlist":
    "Да ли је наслов на сопственој листи за гледање подносиоца",
  "settings.refReqFactsRequesterWatchlistDays":
    "Колико дуго је наслов на листи за гледање подносиоца",
  "settings.refReqFactsListExcluded":
    "Да ли изузеће листе обухвата овај наслов",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "Колико наслова су захтеви овог подносиоца додали у циљну библиотеку",
  "settings.refReqFactsStorageRootId":
    "Коренска фасцикла у којој би наслов био сачуван",
  "settings.refReqFactsStorageAvailableBytes":
    "Слободан простор у тој коренској фасцикли, у бајтовима",
  "settings.refReqFactsStorageTotalBytes":
    "Укупна величина система датотека те коренске фасцикле, у бајтовима",
  "settings.refReqFactsStorageAvailablePercent":
    "Слободан простор у тој коренској фасцикли, у процентима",
  "settings.refReqSectionCertifications":
    "— Једна ставка по сертификацији у input.facts.certifications",
  "settings.refReqCertCountry": "Земља у којој је сертификација издата",
  "settings.refReqCertValue": "Сама сертификација (на пример PG-13)",
  "settings.refReqCertSource": "Одакле потиче сертификација",
  "settings.refReqSectionObservations":
    "— Исте чињенице као потпуни омотачи, за правила која морају да разликују absent од unknown или да прочитају разлог. Читање чињенице овде искључује ту чињеницу из аутоматског задржавања: преузимате одговорност за тровредносни одговор.",
  "settings.refReqObsStatus":
    "known, absent или unknown. absent значи да је извор одговорио и да вредности нема; unknown значи да Scryer није могао да сазна. Проверите ово пре читања value — непозната чињеница се никада не претвара у false, 0 или празан низ знакова.",
  "settings.refReqObsObservedAt":
    "Када је вредност утврђена, ако је извор забележио време",
  "settings.refReqObsReason":
    "Стабилни машински код који објашњава зашто је чињеница непозната или зашто absent чињеница нема вредност",
  "settings.refReqSectionObsCertifications":
    "— Једна ставка по сертификацији у input.observations.certifications.value",
  "settings.refReqFactsAgeRatingValue":
    "Најмањи узраст који сертификација подразумева; absent са разлогом no_age_rating када метаподаци не дају ниједан",
  "settings.refReqFactsCertificationsValue":
    "Једна ставка по сертификацији; погледајте input.observations.certifications.value[] испод",
  "settings.refReqFactsCertificationLabelValue":
    "Ознака америчке сертификације; absent када метаподаци немају америчку сертификацију",
  "settings.refReqFactsCertificationRankValue":
    "Та ознака као број, најнижа прва; absent када Scryer не рангира ту ознаку",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "true када Common Sense Media препоручује наслов за његов узрасни опсег",
  "settings.refReqFactsGenresValue":
    "Имена жанрова, без дупликата; празна листа када метаподаци не наводе ниједан",
  "settings.refReqFactsCanonicalTagKeysValue":
    "Канонски кључеви ознака, без дупликата",
  "settings.refReqFactsThemesValue": "Имена тема, без дупликата",
  "settings.refReqFactsIsAdultValue":
    "true када метаподаци означавају наслов као садржај за одрасле",
  "settings.refReqFactsRatingValue": "Збирна оцена као број",
  "settings.refReqFactsRatingsBySourceValue":
    "Објекат са кључевима по имену извора, где је свака вредност оцена тог извора",
  "settings.refReqFactsTmdbVoteAverageValue":
    "Просечна оцена на TMDB-у као број",
  "settings.refReqFactsTmdbVoteCountValue":
    "Од колико гласова се састоји тај просек",
  "settings.refReqFactsPopularityValue": "Оцена популарности као број",
  "settings.refReqFactsRuntimeMinutesValue": "Трајање у целим минутима",
  "settings.refReqFactsOriginalLanguageValue": "Оригинални језик као код",
  "settings.refReqFactsCountryValue": "Земља порекла",
  "settings.refReqFactsNetworkValue": "Име мреже",
  "settings.refReqFactsStudioValue": "Име студија",
  "settings.refReqFactsContentStatusValue":
    "Низ знакова статуса садржаја код добављача",
  "settings.refReqFactsReleaseDateValue":
    "Датум изласка како га извор пријављује, RFC3339 или YYYY-MM-DD",
  "settings.refReqFactsFirstAiredValue":
    "Датум првог емитовања како га извор пријављује, RFC3339 или YYYY-MM-DD",
  "settings.refReqFactsReleaseAgeDaysValue":
    "Цели дани од изласка или првог емитовања",
  "settings.refReqFactsAwardCountValue":
    "Број забележених награда; потврђена нула када их нема",
  "settings.refReqFactsAwards":
    "Свака награда коју је наслов освојио; погледајте input.facts.awards[] испод",
  "settings.refReqFactsAwardsValue":
    "Једна ставка по освојеној награди; позната празна листа када није освојио ниједну. Погледајте input.observations.awards.value[] испод",
  "settings.refReqSectionAwards":
    "— Једна ставка по освојеној награди у input.facts.awards",
  "settings.refReqSectionObsAwards":
    "— Једна ставка по освојеној награди у input.observations.awards.value",
  "settings.refReqAwardName": "Назив награде",
  "settings.refReqAwardId": "Wikidata ID награде (на пример Q102427)",
  "settings.refReqAwardYear": "Година освајања награде, када је позната",
  "settings.refReqAwardRecipient":
    "Ко ју је освојио: сам наслов или особа која ју је освојила за наслов",
  "settings.refReqAwardRecipientId": "Wikidata ID добитника",
  "settings.refReqAwardGivenTo":
    "work када ју је освојио наслов, person када ју је особа освојила за наслов",
  "settings.refReqFactsQualityProfileTiersValue":
    "Имена нивоа у изабраном профилу, редом профила",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "Највиша вертикална резолуција коју профил дозвољава, у пикселима",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "true када профил наставља са надоградњама после првог узимања",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "Идентификатори библиотека које већ садрже наслов; празна листа када ниједна не садржи",
  "settings.refReqFactsPreviousRequestCountValue":
    "Број ранијих захтева било ког подносиоца за овај наслов",
  "settings.refReqFactsPreviouslyDeniedValue":
    "true када је неки од тих ранијих захтева одбијен",
  "settings.refReqFactsPreviouslyApprovedValue":
    "true када је неки од тих ранијих захтева одобрен",
  "settings.refReqFactsPendingRequestCountValue":
    "Број захтева овог подносиоца који још чекају одлуку",
  "settings.refReqFactsApprovedLast30dValue":
    "Број одобрених у последњих тридесет дана, мерено у односу на време процене",
  "settings.refReqFactsDeniedLast30dValue":
    "Број одбијених у последњих тридесет дана, мерено у односу на време процене",
  "settings.refReqFactsTotalApprovedValue":
    "Број захтева овог подносиоца који су икада одобрени",
  "settings.refReqFactsActiveLeaseCountValue":
    "Број наслова за које овај подносилац тренутно има рок задржавања, укључујући рокове који чекају",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "Цели дани од претходног захтева подносиоца; absent са разлогом no_previous_request када му је ово први",
  "settings.refReqFactsLibraryTitleCountValue":
    "Број наслова у циљној библиотеци",
  "settings.refReqFactsSeasonCountValue":
    "Број сезона; absent са разлогом not_a_series за филм, unknown са разлогом metadata_unavailable када захтев нема облик серије",
  "settings.refReqFactsEpisodeCountValue":
    "Број редовних епизода; absent и unknown као за season_count",
  "settings.refReqFactsAiredEpisodeCountValue":
    "Епизоде емитоване у време подношења захтева, плус оне заказане на дан процене или раније",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count минус aired_episode_count, никада испод нуле",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "YYYY-MM-DD прве епизоде после дана процене; absent са разлогом no_scheduled_episode када ниједна није заказана",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "YYYY-MM-DD; absent са разлогом no_theatrical_release_date када га нема, са разлогом not_a_movie за серију; unknown са разлогом not_yet_collected или metadata_unavailable када датуми нису прикупљени",
  "settings.refReqFactsDigitalReleaseDateValue":
    "YYYY-MM-DD; absent са разлогом no_digital_release_date када га нема; иначе као theatrical_release_date",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "YYYY-MM-DD; absent са разлогом no_physical_release_date када га нема; иначе као theatrical_release_date",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "true када је дигитални или физички датум на дан процене или раније",
  "settings.refReqFactsDaysUntilReleaseValue":
    "Цели дани до најранијег познатог датума; absent са разлогом already_released када је изашао, или no_release_date када датум није познат",
  "settings.refReqFactsOtherRequesterCountValue":
    "Број различитих других подносилаца; unknown са разлогом catalog_unavailable када Scryer није могао да прочита своје захтеве",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "true када захтев другог члана још чека одлуку; unknown као за other_requester_count",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "true када синхронизована листа за гледање коју је подносилац повезао садржи наслов; absent са разлогом no_watchlist_linked када није повезао ниједну; unknown са разлогом watchlist_not_synced, watchlist_stale или list_store_unreadable када се листама не може веровати",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "Цели дани откако се тамо први пут појавио; absent са разлогом not_on_a_watchlist када није ни на једној; иначе као on_requester_watchlist",
  "settings.refReqFactsListExcludedValue":
    "true када изузеће за све листе, или за листу иза овог захтева, наводи наслов; unknown са разлогом list_exclusions_unavailable када изузећа нису могла да се прочитају",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "Број наслова у циљној библиотеци направљених из захтева овог подносиоца; unknown са разлогом requester_titles_unavailable када нису могли да се преброје",
  "settings.refReqFactsStorageRootIdValue":
    "Идентификатор подразумеване коренске фасцикле библиотеке или њене прве коренске фасцикле; unknown са разлогом storage_root_unavailable када библиотека нема ниједну",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Слободни бајтови када је Scryer последњи пут узорковао коренску фасциклу, највише десет минута раније; observed_at каже када. Unknown, никада нула, са разлогом storage_not_sampled, storage_sample_stale или storage_capacity_unavailable",
  "settings.refReqFactsStorageTotalBytesValue":
    "Укупни бајтови из истог узорка; unknown као за storage_available_bytes",
  "settings.refReqFactsStorageAvailablePercentValue":
    "Доступни бајтови пута 100 подељено укупним бајтовима, из истог узорка; unknown као за storage_available_bytes",
  "move.dialogTitle": "Премести наслове",
  "move.destinationLibrary": "Одредишна библиотека",
  "move.destinationRoot": "Одредишна коренска фасцикла",
  "move.destinationRootPlaceholder": "Изаберите коренску фасциклу",
  "move.actionHeading": "Премести у…",
  "move.actionDescription":
    "Преместите датотеке овог наслова у другу коренску фасциклу или у другу библиотеку.",
  "move.actionButton": "Премести у…",
  "move.kindRootHeading": "Премести у другу коренску фасциклу",
  "move.kindLibraryHeading": "Премести у другу библиотеку",
  "move.noOtherRoots":
    "Ова библиотека нема другу коренску фасциклу у коју би се премештало. Додајте једну библиотеци или преместите наслов у другу библиотеку.",
  "move.back": "Назад",
  "move.next": "Даље",
  "move.destinationNoSelection": "Ниједан наслов није изабран.",
  "move.destinationMixedSourceLibraries":
    "Избор обухвата више библиотека; премештајте једну по једну библиотеку.",
  "move.destinationCrossLibraryNotice":
    "Ови наслови напуштају своју тренутну библиотеку и постају део библиотеке {{library}}.",
  "move.transferIntoLibrary": "Пренос у {{library}}.",
  "move.sameNameWarning":
    "{{library}} већ има наслов „{{title}}“. Scryer никада не спаја по имену, па после овог преноса постоје два наслова са тим именом.",
  "move.ambiguousDestinationHelp":
    "Више наслова у одредишној библиотеци дели идентитет овог наслова, а Scryer неће погађати између њих. Прво решите идентитет у одредишној библиотеци, па поново преместите овај наслов.",
  "move.ambiguousCandidateShared": "Дели {{identities}}",
  "move.mergeStatement":
    "Спаја се у „{{title}}“. Два наслова постају један: идентитет овог наслова се припаја, а подешавања наслова „{{title}}“ имају предност.",
  "move.mergeSummaryHeading": "Шта ово спајање ради",
  "move.mergeNoDetails": "Ово спајање не преноси ништа друго.",
  "move.mergeBlockedHeading":
    "Ово спајање не може да се покрене: ови записи не могу да се пренесу.",
  "move.mergeCarried":
    "Медијске датотеке: {{files}}, ставке историје: {{history}} — преносе се.",
  "move.mergeDropped":
    "Остали записи овог наслова (ознаке, захтеви, стање прибављања): {{count}} — укидају се заједно са њим.",
  "move.mergeRoleChangesHeading":
    "Датотеке које постају додатне копије: {{demotions}}",
  "move.mergeRoleChangesHeadingPlain": "Улоге датотека",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "„{{title}}“ већ има примарну датотеку за ове епизоде. Долазне датотеке се чувају као додатне копије и ништа постојеће се не замењује.",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "„{{title}}“ већ има примарну датотеку. Долазна датотека се чува као додатна копија и ништа постојеће се не замењује.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "Друга датотека у овом премештању је већ примарна за ове епизоде, па се ове чувају као додатне копије.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "Друга датотека у овом премештању је већ примарна, па се ова чува као додатна копија.",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "Ове датотеке су овде наведене под две епизоде које су на одредишту једна епизода. Тамо је свака наведена једном.",
  "move.mergeRoleUnnamedFile": "датотека {{id}}",
  "move.catalogOnlyFastPath":
    "Ови наслови немају датотеке на диску, па је ово прерасподела само у каталогу: ништа се не премешта и режим није потребан.",
  "move.selectDestinationPrompt":
    "Изаберите одредишну коренску фасциклу да видите план.",
  "move.previewLoading": "Прикупљање свих података...",
  "move.gatheringInfo": "Прикупљање свих података...",
  "move.methodManaged": "Scryer премешта датотеке",
  "move.methodManual": "Ја ћу преместити датотеке",
  "move.manualLoading": "Учитавање упутстава за фасцикле...",
  "move.manualInstructions":
    "Преместите датотеке, па се вратите и кликните Даље.",
  "move.changeDestination": "Промени одредиште",
  "move.manualMappingChanged":
    "Локације у каталогу су промењене. Прегледајте ажуриране фасцикле пре него што поново кликнете Даље.",
  "move.manualStructure":
    "Користите одредишне фасцикле испод, уз очување имена датотека и релативних фасцикли. Даље ажурира каталог и верује да сте преместили датотеке; Scryer их неће проверавати нити мењати.",
  "move.manualSource": "Тренутна фасцикла",
  "move.manualDestination": "Премести у фасциклу",
  "move.retryInstructions": "Поново учитај упутства",
  "move.previewFailed": "Преглед премештања није успео.",
  "move.planChanged":
    "План се променио од када сте га прегледали. Прегледајте нови план пре потврде.",
  "move.rePreview": "Прегледај поново",
  "move.summaryTitles": "Наслови",
  "move.summaryFiles": "Датотеке",
  "move.summarySize": "Укупна величина",
  "move.sampledItems": "узорак",
  "move.blockedHeading": "{{count}} наслова још не може да се премести",
  "move.blockedHeading.one": "{{count}} наслов још не може да се премести",
  "move.blockedHeading.few": "{{count}} наслова још не могу да се преместе",
  "move.blockedHelp":
    "Поништите њихов избор да преместите остале или сачекајте да се њихов рад заврши.",
  "move.deselect": "Поништи избор",
  "move.deselectedCount": "Из овог премештања уклоњено је {{count}} наслова.",
  "move.deselectedCount.one": "Из овог премештања уклоњен је {{count}} наслов.",
  "move.deselectedCount.few":
    "Из овог премештања уклоњена су {{count}} наслова.",
  "move.restoreSelection": "Врати избор",
  "move.titleFileSummary": "Датотеке: {{files}} · {{size}}",
  "move.freeSpaceRequired":
    "Потребно {{required}} на одредишту; слободно {{available}}.",
  "move.freeSpaceUnknown": "непознато",
  "move.freeSpaceInsufficient": "Одредиште нема довољно слободног простора.",
  "move.startRefusedNoSpace":
    "Одредиште нема довољно слободног простора за ово премештање. Ослободите простор или преместите мање наслова, па покушајте поново.",
  "move.freeSpaceNotProbed": "Одредишни волумен није могао да се измери.",
  "move.freeSpaceRecycleOtherVolume":
    "Корпа за отпатке је на другом волумену и потребно јој је {{required}}.",
  "move.typedConfirmationPrompt": "Укуцајте фразу за потврду",
  "move.confirm": "Започни премештање",
  "move.startFailed": "Покретање премештања није успело.",
  "move.operationLoading": "Учитавање операције…",
  "move.operationLoadFailed": "Учитавање операције није успело.",
  "move.operationMissing": "Та операција више не постоји.",
  "move.operationProgress":
    "Наслови {{titles}} · Датотеке {{files}} · {{bytes}}",
  "move.transferShowMore": "Прикажи више",
  "move.groupShowing": "Приказано {{shown}} од {{total}}",
  "move.groupShowMore": "Прикажи још {{count}}",
  "move.transferFilesForTitle": "Прикажи датотеке за {{title}}",
  "move.transferFilePath": "Датотека",
  "move.transferCopyProgress": "Смештање",
  "move.transferPlacementAwaitingComparison": "Чека поређење",
  "move.transferVerifyProgress": "Провера",
  "move.transferNoFiles": "Нема преноса датотека за овај наслов.",
  "move.transferFileState.QUEUED": "У реду",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "Чека складиште · провера на сваке 2 мин",
  "move.transferFileState.DUPLICATE": "Дупликат (без копије)",
  "move.transferFileState.MOVING": "Премештање",
  "move.transferFileState.VERIFYING": "Провера",
  "move.transferFileState.COMPARING": "Поређење датотека",
  "move.transferFileState.RECORDING": "Бележење резултата",
  "move.transferFileState.DONE": "Готово",
  "move.transferFileState.FAILED": "Грешка",
  "move.transferFileState.BLOCKED": "Блокирано",
  "move.transferFileState.CANCELED": "Отказано",
  "move.transferFileState.NOT_PROCESSED": "Није обрађено",
  "move.transferShowLess": "Прикажи мање",
  "move.transferOverallProgress": "Укупан напредак",
  "move.transferEstimating": "Процена…",
  "move.transferDisconnected": "Поновно повезивање…",
  "move.transferEta": "Преостало око {{minutes}} мин",
  "move.transferColumnTitle": "Наслов",
  "move.transferColumnStatus": "Статус",
  "move.transferColumnFiles": "Датотеке готово/укупно",
  "move.transferColumnCurrentFile": "Тренутна датотека",
  "move.transferColumnProgress": "Напредак",
  "move.transferRange": "{{from}}–{{to}} од {{total}}",
  "move.transferPrevious": "Претходно",
  "move.transferNext": "Следеће",
  "move.transferActive":
    "Премешта се: {{copying}} · проверава се: {{verifying}}",
  "move.transferActiveRecording":
    "Премешта се: {{copying}} · проверава се: {{verifying}} · бележи се: {{recording}}",
  "move.transferTitleRecording": "Бележење резултата",
  "move.transferDetailPending": "Нема додатних детаља.",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst":
    "Дупликат уклоњен: {{from}} (исто као {{to}})",
  "move.cancelAction": "Откажи операцију",
  "move.cancelRequested":
    "Отказивање је затражено; рад у току се безбедно завршава.",
  "move.cancelNotPossible": "Ова операција је већ завршена.",
  "move.cancelFailed": "Захтев за отказивање није успео.",
  "move.cancelDraining": "Завршава се рад у току",
  "move.resumeAction": "Настави",
  "move.resumeRequested": "Наставља се од последње проверене контролне тачке.",
  "move.resumeNotPossible": "Ова операција не може да се настави.",
  "move.resumeFailed": "Настављање операције није успело.",
  "move.retryAction": "Покушај поново",
  "move.retryRequested":
    "Поновни покушај од последње проверене контролне тачке.",
  "move.retryNotPossible": "Ова операција не може поново да се покуша.",
  "move.retryFailed": "Поновни покушај операције није успео.",
  "move.abandonAction": "Напусти",
  "move.abandonRequested":
    "Напуштено. Њени наслови и коренске фасцикле су ослобођени; завршени наслови су непромењени, а опција „Покушај поново“ премешта остатак када складиште поново буде доступно.",
  "move.abandonNotPossible": "Ова операција је већ заустављена.",
  "move.abandonFailed": "Напуштање операције није успело.",
  "move.stalledNoRunner": "Нема извршиоца",
  "move.stalledGuidance":
    "Ниједан извршилац не ради на овој операцији. Ако је складиште поново доступно, притисните Настави. Ако се неће вратити, притисните Напусти да ослободите њене наслове и коренске фасцикле; после тога је доступна опција „Покушај поново“.",
  "move.planAgainAction": "Испланирај поново",
  "move.planAgainTitleAction": "Испланирај овај наслов поново",
  "move.planAgainFailed": "Дијалог за премештање није могао да се отвори.",
  "move.planAgainCatalogBlocked":
    "{{count}} наслова је изостављено из поновног планирања јер ажурирање каталога није завршено после провере датотека; Покушај поново их завршава.",
  "move.planAgainCatalogBlocked.one":
    "{{count}} наслов је изостављен из поновног планирања јер ажурирање каталога није завршено после провере датотека; Покушај поново га завршава.",
  "move.planAgainCatalogBlocked.few":
    "{{count}} наслова су изостављена из поновног планирања јер ажурирање каталога није завршено после провере датотека; Покушај поново их завршава.",
  "move.reason.ownership_conflict":
    "Друга операција још поседује неке од ових наслова или коренских фасцикли. Сачекајте да се заврши (или је откажите), па покушајте поново.",
  "move.reason.storage_error":
    "Датотека није могла да се прочита или упише. Ништа није уклоњено са извора. Решите проблем са складиштем (слободан простор, дозволе, монтирање), па покушајте поново; већ проверене датотеке се не копирају поново.",
  "move.reason.verification_mismatch":
    "Копирана датотека се не поклапа са извором. Извор је нетакнут, а копији се не верује. Покушајте поново; ако иста датотека поново не успе, проверите одредишни диск.",
  "move.reason.stale_plan":
    "Нешто се променило испод плана после прегледа. Завршени наслови су доследни. Поново испланирајте премештање да наставите са новим прегледом.",
  "move.reason.merge_unavailable":
    "Овај наслов више не може да се споји у своје одредиште. Поправите одредишни наслов (или поништите његов избор), па поново испланирајте премештање.",
  "move.reason.catalog_write_failed":
    "Датотеке су копиране и проверене, али ажурирање каталога није успело. Ништа није уклоњено са извора. Покушајте поново да завршите ажурирање каталога; не планирајте ново премештање за овај наслов док не успе.",
  "move.reason.source_cleanup_failed":
    "Премештање је завршено, али стара копија није могла да се уклони. Покушајте поново да је уклоните или потврдите да се наслов пушта са нове локације и сами обришите стару фасциклу.",
  "move.reason.stranded":
    "Ова операција је прихваћена, али никада није покренута. Покушајте поново или поново испланирајте премештање.",
  "move.reason.canceled":
    "Отказано на граници наслова. Завршени наслови су непромењени; покушајте поново да преместите остатак.",
  "move.reason.abandoned":
    "Напуштено. Завршени наслови су непромењени. Покушајте поново када складиште поново буде доступно.",
  "move.reason.root_unavailable":
    "Коренска фасцикла потребна овој операцији није доступна. Наставите када поново буде монтирана или напустите операцију да ослободите њене наслове.",
  "move.class.ROOT_MOVE": "Премештање у одредишну коренску фасциклу",
  "move.class.CROSS_LIBRARY_TRANSFER": "Пренос у другу библиотеку",
  "move.class.CATALOG_ONLY": "Само каталог (нема датотека на диску)",
  "move.class.NO_OP": "Већ на одредишту",
  "move.class.NEEDS_RESOLUTION": "Потребна је одлука",
  "move.class.INCOMPATIBLE": "Не може тамо",
  "move.planKind.MOVE": "Премештања",
  "move.planKind.RENAME": "Преименовања",
  "move.planKind.MERGE": "Спајања",
  "move.planKind.DEDUP": "Може се спојити са истоветним датотекама",
  "move.planKind.CATALOG_CHANGE": "Измене каталога",
  "move.planKind.ROLE_CHANGE": "Измене улога",
  "move.planKind.NO_OP": "Без промене",
  "move.planKind.BLOCKED": "Блокирано",
  "move.planKind.UNMANAGED_CONTENT": "Неуправљани садржај",
  "move.planKind.WARNING": "Упозорења",
  "move.operationState.QUEUED": "У реду",
  "move.operationState.PREPARING": "Припрема",
  "move.operationState.MOVING": "Премештање",
  "move.operationState.VERIFYING": "Провера",
  "move.transferDismiss": "Одбаци",
  "move.operationState.RECONCILING": "Завршавање",
  "move.operationState.CLEANING_UP": "Завршавање",
  "move.operationState.COMPLETED": "Завршено",
  "move.operationState.COMPLETED_WITH_WARNINGS": "Завршено уз упозорења",
  "move.operationState.CANCELED": "Отказано",
  "move.operationState.FAILED": "Неуспело",
  "move.checkpointState.PENDING": "На чекању",
  "move.checkpointState.MOVING": "Премештање",
  "move.checkpointState.VERIFYING": "Провера",
  "move.checkpointState.RECONCILING": "Завршавање",
  "move.checkpointState.CLEANING_UP": "Завршавање",
  "move.checkpointState.COMPLETED": "Завршено",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "Завршено уз упозорења",
  "move.checkpointState.SKIPPED": "Прескочено",
  "move.checkpointState.BLOCKED": "Блокирано",
  "move.checkpointState.FAILED": "Неуспело",
  "move.operationType.TITLE_FOLDER_RECOVERY":
    "Опоравак фасцикле наслова (оригинали сачувани)",
  "move.operationType.FOLDER_REASSIGNMENT": "Прерасподела фасцикле",
  "move.operationType.ROOT_MOVE": "Премештање коренске фасцикле",
  "move.operationType.ROOT_CHANGE": "Промена коренске фасцикле",
  "move.operationType.ROOT_CONSOLIDATION": "Обједињавање коренских фасцикли",
  "move.operationType.CROSS_LIBRARY_TRANSFER": "Пренос између библиотека",
  "move.toastPreparing": "Припрема…",
  "move.toastTitlesProgress": "Наслови: {{current}} / {{total}}",
  "move.toastDoneSubtitle": "Премештање завршено · наслови: {{count}}",
  "move.toastWarningsSubtitle": "Завршено уз упозорења · наслови: {{count}}",
  "move.toastWarningsChip": "Неке наслове треба погледати у Активности.",
  "move.toastFailedSubtitle": "Премештање није успело",
  "move.toastCanceledSubtitle": "Премештање је отказано",
  "move.startedHeading": "Премештање је започето. Пратите га у Активности.",
  "move.viewInActivity": "Прикажи у Активности",
  "rootChange.rowAction": "Промени коренску фасциклу",
  "rootChange.unavailableWhileUnsaved":
    "Прво сачувајте или одбаците измене коренских фасцикли на чекању.",
  "rootChange.dialogTitle": "Промена коренске фасцикле",
  "rootChange.dialogDescription":
    "Све на {path} се премешта. Операција над целом коренском фасциклом не може да изостави наслов.",
  "rootChange.destinationHeading": "Куда иде ова коренска фасцикла",
  "rootChange.destinationNewPath": "Нова путања",
  "rootChange.destinationNewPathHelp":
    "Коренска фасцикла задржава свој идентитет и доделе наслова; мења се само њена путања.",
  "rootChange.destinationExistingRoot":
    "Друга коренска фасцикла ове библиотеке",
  "rootChange.destinationExistingRootHelp":
    "Ова коренска фасцикла се утапа у ону коју изаберете, а њена конфигурација се повлачи.",
  "rootChange.destinationNoOtherRoots":
    "Ова библиотека нема другу коренску фасциклу у коју би се утопила.",
  "rootChange.destinationPathPlaceholder": "/mnt/new-disk/movies",
  "rootChange.planChanged":
    "План се променио од када сте га прегледали. Прегледајте поново пре потврде.",
  "rootChange.previewFailed":
    "Преглед ове промене коренске фасцикле није успео.",
  "rootChange.previewing": "Читање целе коренске фасцикле.",
  "rootChange.preview": "Преглед",
  "rootChange.confirm": "Започни",
  "rootChange.startFailed":
    "Покретање ове промене коренске фасцикле није успело.",
  "rootChange.startedHeading":
    "Промена коренске фасцикле је започета. Пратите је у Активности.",
  "rootChange.viewInActivity": "Прикажи у Активности",
  "rootChange.identityKeepsRoot":
    "Ова коренска фасцикла задржава свој идентитет и све доделе наслова ({titles}).",
  "rootChange.identityKeepsDefault":
    "Остаје подразумевана коренска фасцикла ове библиотеке.",
  "rootChange.identityLosesDefault":
    "Више није подразумевана коренска фасцикла ове библиотеке.",
  "rootChange.consolidationStatement":
    "Сви наслови у овој коренској фасцикли ({titles}) премештају се у коренску фасциклу коју сте изабрали.",
  "rootChange.consolidationRetiresConfiguration":
    "Конфигурација изворне коренске фасцикле повлачи се када све стигне и када се сво премештање у корпу заврши.",
  "rootChange.defaultTransfers":
    "Одредишна коренска фасцикла постаје подразумевана за ову библиотеку, па нови садржај стиже тамо.",
  "rootChange.defaultStays":
    "Подразумевана коренска фасцикла ове библиотеке се не мења.",
  "rootChange.accountingHeading": "Сваки наслов у овој коренској фасцикли",
  "rootChange.accountingAssigned": "Додељено",
  "rootChange.accountingRelocating": "Премешта се",
  "rootChange.accountingCatalogOnly": "Само каталог",
  "rootChange.accountingBlocked": "Блокирано",
  "rootChange.accountingDoesNotClose":
    "Збир бројева се не поклапа са укупним. Не потврђујте овај план.",
  "rootChange.blockedTitlesHeading":
    "Наслови који не могу да уђу у ову операцију: {count}.",
  "rootChange.blockedTitlesNoExclude":
    "Поправите их пре почетка. Операција над целом коренском фасциклом не може да изостави наслов.",
  "rootChange.groupsHeading": "Шта ово обједињавање ради",
  "rootChange.group.movingIntoUnusedFolders": "У слободне фасцикле",
  "rootChange.group.mergingWithDestinationTitles": "Спајање",
  "rootChange.group.folderNameCollisions": "Име фасцикле заузето",
  "rootChange.group.mediaCollisions": "Име медија заузето",
  "rootChange.group.dedupEligibleFiles": "Можда истоветне",
  "rootChange.group.companionCollisions": "Име пратеће датотеке заузето",
  "rootChange.group.untrackedSourceEntries": "Непраћено на извору",
  "rootChange.renamedFoldersHeading": "Фасцикле које мењају име",
  "rootChange.renamedFoldersSampled": "Овде су наведене само прве фасцикле.",
  "rootChange.contentHeading": "Шта је у овој коренској фасцикли",
  "rootChange.contentManaged": "Праћени медији",
  "rootChange.contentCompanions": "Пратеће датотеке",
  "rootChange.contentUnknown": "Необјашњено",
  "rootChange.contentSampled": "Овде су наведене само прве ставке.",
  "rootChange.unknownContentHelp":
    "{bytes} садржаја које ништа не прати. Никада се не премешта, никада не брише и због њега стара локација остаје.",
  "rootChange.retirementHeading": "Стара локација после тога",
  "rootChange.retirementEmptyDirectoriesOnly":
    "Уклањају се само празне фасцикле: {count}.",
  "rootChange.retirementVerificationFirst":
    "Ништа на извору се не уклања пре него што се провери његова копија на одредишту.",
  "rootChange.retirementRetainedHeading": "Остају са својим садржајем:",
  "rootChange.retirementBlockedHeading":
    "Стара локација остаје док се ово не реши:",
  "rootChange.retirementPermitted":
    "Ништа не спречава повлачење старе локације.",
  "rootChange.verificationStatement":
    "Датотеке ({files}, {bytes}) потпуно се проверавају на одредишту пре него што се било који извор премести у корпу.",
  "rootChange.insufficientSpace":
    "Одредиште нема {required} колико је потребно.",
  "rootChange.typedConfirmationPrompt": "Укуцајте фразу за потврду",
  "rootChange.reason.root_identity_retained":
    "Коренска фасцикла задржава свој идентитет; мења се само њена путања.",
  "rootChange.reason.catalog_only_root_change":
    "Нема праћених датотека, па је ово прерасподела у каталогу.",
  "rootChange.reason.title_blocked_for_root_change":
    "Овај наслов још не може да уђе у промену коренске фасцикле.",
  "rootChange.reason.unknown_root_content":
    "Садржај у коренској фасцикли који не припада ниједном наслову.",
  "rootChange.reason.source_retirement_blocked":
    "Стара локација још не може да се повуче.",
  "rootChange.reason.file_outside_title_folder":
    "Праћена датотека која се налази изван фасцикле свог наслова.",
  "rootChange.reason.hardlinked_source":
    "Изворна датотека има друге чврсте везе, које не прате премештање.",
  "rootChange.reason.roots_consolidated":
    "Сваки наслов у овој коренској фасцикли премешта се у одредишну коренску фасциклу.",
  "rootChange.reason.default_root_transferred":
    "Одредишна коренска фасцикла постаје подразумевана за ову библиотеку.",
  "rootChange.reason.moves_into_unused_folder":
    "Премешта се у фасциклу коју ништа не заузима.",
  "rootChange.reason.merges_with_destination_title":
    "Спаја се са одредишним насловом са којим дели идентитет.",
  "rootChange.reason.folder_name_uniqued":
    "Име фасцикле је заузето на одредишту, па се ова преименује.",
  "rootChange.reason.catalog_only_consolidation":
    "Нема праћених датотека, па је ово прерасподела у каталогу.",
  "rootChange.reason.destination_folder_exists":
    "Одредишна фасцикла већ постоји.",
  "rootChange.retirementBlocker.blocked_titles":
    "Неки наслови не могу да уђу у операцију.",
  "rootChange.retirementBlocker.unexplained_source_content":
    "Садржај на извору који ничему не припада.",
  "rootChange.refusal.root_change_path_not_absolute":
    "Унесите апсолутну путању.",
  "rootChange.refusal.root_change_paths_overlap":
    "Нова путања је унутар старе или обрнуто.",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "Ова коренска фасцикла је симболичка веза. Прво је усмерите на праву фасциклу.",
  "rootChange.refusal.root_change_source_root_unavailable":
    "Ова коренска фасцикла тренутно не може да се чита, па њен садржај не може да се испланира.",
  "rootChange.refusal.root_change_destination_not_empty":
    "Нова путања већ садржи садржај. Изаберите празну или нову фасциклу.",
  "rootChange.refusal.root_change_destination_parent_missing":
    "Надређена фасцикла нове путање не постоји.",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "Та путања је већ подешена као коренска фасцикла друге библиотеке.",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "Та путања се преклапа са прилагођеном корпом за отпатке: не сме да садржи корпу нити да буде у њој.",
  "rootChange.refusal.root_change_mode_not_supported":
    "Промена коренске фасцикле увек премешта датотеке; „датотеке су већ тамо“ се овде не нуди.",
  "rootChange.refusal.root_consolidation_path_not_absolute":
    "Унесите апсолутну путању.",
  "rootChange.refusal.root_consolidation_same_root":
    "Коренска фасцикла не може да се утопи сама у себе.",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "Једна од ових коренских фасцикли је унутар друге.",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "Ова коренска фасцикла је симболичка веза. Прво је усмерите на праву фасциклу.",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "Ова коренска фасцикла тренутно не може да се чита, па њен садржај не може да се испланира.",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "Одредишна коренска фасцикла тренутно не може да се чита, па план не може да узме у обзир оно што већ садржи.",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    "Обједињавање увек премешта датотеке; „датотеке су већ тамо“ се овде не нуди.",
  "indexerSearch.queryPlaceholder": "Потражите издање у свим индексерима…",
  "indexerSearch.scope.indexers": "Индексери",
  "indexerSearch.scope.indexersAll": "Сви ({{count}})",
  "indexerSearch.scope.indexersSome": "Изабрано: {{count}}",
  "indexerSearch.scope.indexersAllOption": "Сви индексери",
  "indexerSearch.scope.categories": "Категорије",
  "indexerSearch.advanced": "Напредно",
  "indexerSearch.advanced.minSize": "Мин. величина",
  "indexerSearch.advanced.maxSize": "Макс. величина",
  "indexerSearch.advanced.minSeeders": "Мин. донора",
  "indexerSearch.advanced.maxAge": "Макс. старост",
  "indexerSearch.advanced.limit": "Величина странице извора",
  "indexerSearch.page.next": "Следећа страница",
  "indexerSearch.page.localSort":
    "Сортирање и филтери важе за ову страницу. Свака нова страница прати редослед сервера, најновије прво.",
  "indexerSearch.page.pending":
    "Неки индексери још претражују. Наставите да бисте проверили има ли још резултата.",
  "indexerSearch.error.capacity":
    "Кеш претраге је пун. Започните нову претрагу када се друге претраге заврше.",
  "indexerSearch.error.cursor":
    "Индексер је поновио свој курсор странице и не може да настави ову претрагу.",
  "indexerSearch.error.offset":
    "Ово настављање претраге није важеће. Започните претрагу поново.",
  "indexerSearch.error.cancelled": "Ова претрага је отказана.",
  "indexerSearch.error.expired":
    "Ова страница је истекла. Започните претрагу поново.",
  "indexerSearch.error.limited":
    "Сви изабрани индексери су у паузи. Покушајте поново касније.",
  "indexerSearch.error.unavailable":
    "Ниједан изабрани индексер није могао да одговори на ову претрагу.",
  "indexerSearch.unit.gib": "GiB",
  "indexerSearch.unit.days": "дана",
  "indexerSearch.unit.perIndexer": "по индексеру",
  "indexerSearch.saveSearch": "Сачувано",
  "indexerSearch.saveCurrentSearch": "Сачувај тренутну претрагу",
  "indexerSearch.savedSearchesEmpty": "Још нема сачуваних претрага.",
  "indexerSearch.health.releases": "{{count}} издања",
  "indexerSearch.health.releases.one": "{{count}} издање",
  "indexerSearch.health.releases.few": "{{count}} издања",
  "indexerSearch.health.indexers": "Индексери: {{answered}}/{{total}}",
  "indexerSearch.health.elapsed": "{{seconds}} s",
  "indexerSearch.health.stillSearching":
    "Још претражује: {{count}} од {{total}}",
  "indexerSearch.health.failed": "неуспело",
  "indexerSearch.health.coolingDown": "у паузи",
  "indexerSearch.health.partial": "{{count}} · делимично",
  "indexerSearch.health.skipped": "прескочено",
  "indexerSearch.health.retryFailed": "Поново покушај неуспеле",
  "indexerSearch.skipReason.indexerDisabled": "Индексер је искључен",
  "indexerSearch.skipReason.temporarilyDisabled": "Привремено искључен",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Привремено искључен до {{time}}",
  "indexerSearch.skipReason.backedOff": "Пауза после недавних грешака",
  "indexerSearch.skipReason.backedOffUntil": "Пауза до {{time}}",
  "indexerSearch.skipReason.noTextSearch": "Не подржава текстуалну претрагу",
  "indexerSearch.skipReason.queryBudget": "Премашио буџет упита",
  "indexerSearch.skipReason.queryBudgetUntil":
    "Премашио буџет упита до {{time}}",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "Премашио буџет упита, може поново да се упита за {{seconds}} s",
  "indexerSearch.queryBudget.partlySearched":
    "Делимично претражено: буџет упита је зауставио преостале захтеве. Резултати захтева које је послао се задржавају.",
  "indexerSearch.caps.fresh": "Могућности из кешираног снимка",
  "indexerSearch.caps.managed": "Могућности из управљаног индексера",
  "indexerSearch.caps.refreshed": "Могућности освежене",
  "indexerSearch.caps.stale": "Користе се претходне могућности",
  "indexerSearch.caps.permissive":
    "Могућности непознате; покушава се тражена претрага",
  "indexerSearch.caps.provider": "Могућности које је навео добављач",
  "indexerSearch.caps.unknown": "Извор могућности није доступан",
  "indexerSearch.caps.refreshFailed": "Освежавање могућности није успело",
  "indexerSearch.caps.refreshDeferred": "Освежавање могућности одложено",
  "indexerSearch.caps.refreshUnavailable":
    "Освежавање могућности није доступно",
  "indexerSearch.caps.retryAfter": "Добављач тражи одлагање: {{seconds}} s",
  "indexerSearch.refine.title": "Сужавање",
  "indexerSearch.refine.reset": "Ресетуј",
  "indexerSearch.facet.protocol": "Протокол",
  "indexerSearch.facet.resolution": "Резолуција",
  "indexerSearch.facet.source": "Извор",
  "indexerSearch.facet.videoCodec": "Видео кодек",
  "indexerSearch.facet.audioCodec": "Аудио кодек",
  "indexerSearch.facet.audioChannels": "Аудио канали",
  "indexerSearch.facet.audio": "Аудио и HDR",
  "indexerSearch.facet.flags": "Заставице",
  "indexerSearch.facet.indexer": "Индексер",
  "indexerSearch.facet.size": "Величина",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Торент",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.uploadFactor": "{{factor}}× отпремање",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "Приказано: {{count}}",
  "indexerSearch.sort.label": "Сортирање",
  "indexerSearch.column.release": "Издање",
  "indexerSearch.column.indexer": "Индексер",
  "indexerSearch.column.size": "Величина",
  "indexerSearch.column.age": "Старост",
  "indexerSearch.column.peers": "Учесници / узимања",
  "indexerSearch.row.select": "Изабери издање",
  "indexerSearch.row.grab": "Узми",
  "indexerSearch.row.download": "Преузми датотеку",
  "indexerSearch.download.unavailable":
    "Ово издање је magnet веза и нема датотеку за преузимање",
  "indexerSearch.row.expand": "Прикажи детаље",
  "indexerSearch.row.collapse": "Сакриј детаље",
  "indexerSearch.row.grabs": "{{count}} узимања",
  "indexerSearch.row.grabs.one": "{{count}} узимање",
  "indexerSearch.row.grabs.few": "{{count}} узимања",
  "indexerSearch.row.swarm":
    "Донори: {{seeders}} · преузимаоци: {{leechers}} · учесници: {{peers}}",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Торент",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Детаљи издања",
  "indexerSearch.detail.publishDate": "Објављено",
  "indexerSearch.detail.releaseGroup": "Група издања",
  "indexerSearch.detail.openOnIndexer": "Отвори на индексеру",
  "indexerSearch.detail.notAvailable": "Није пријављено",
  "indexerSearch.detail.leechers": "Преузимаоци",
  "indexerSearch.detail.volumeFactors": "Фактор преузимања / отпремања",
  "indexerSearch.detail.minimumSeedRatio": "Најмањи однос донирања",
  "indexerSearch.detail.minimumSeedTime": "Најмање време донирања",
  "indexerSearch.age.hours": "{{count}} ч",
  "indexerSearch.age.days": "{{count}} д",
  "indexerSearch.age.months": "{{count}} мес.",
  "indexerSearch.age.years": "{{count}} г.",
  "indexerSearch.footer.selected": "Изабрано: {{count}}",
  "indexerSearch.footer.grabSelected": "Узми изабрано",
  "indexerSearch.footer.downloadSelected": "Преузми ({{count}})",
  "indexerSearch.empty.prompt": "Унесите упит и претражите своје индексере.",
  "indexerSearch.empty.searching": "Претраживање индексера…",
  "indexerSearch.empty.noResults": "Ниједно издање се није подударило.",
  "grabDialog.title.one": "Узми издање",
  "grabDialog.title.many": "Узми издања ({{count}})",
  "grabDialog.summary.mix": "MIX",
  "grabDialog.summary.mixed": "Изабрана издања: {{count}}",
  "grabDialog.assign.label": "Додели наслову",
  "grabDialog.assign.placeholder": "Претражите наслове у библиотеци…",
  "grabDialog.assign.count": "Наслови: {{shown}} од {{total}}",
  "grabDialog.assign.loading": "Претраживање наслова…",
  "grabDialog.assign.empty": "Ниједан наслов из библиотеке се није подударио.",
  "grabDialog.gap.missing": "Недостаје: {{count}}",
  "grabDialog.gap.complete": "Потпуно",
  "grabDialog.gap.wanted": "Тражено",
  "grabDialog.season": "Сезона",
  "grabDialog.episode": "Епизода",
  "grabDialog.episodic.help":
    "Оставите оба празна и Scryer ће прочитати сезону и епизоду из имена издања.",
  "grabDialog.episodic.incomplete":
    "Унесите и сезону и епизоду или оставите оба празна.",
  "grabDialog.assign.suggested": "Предложени наслови",
  "grabDialog.routing.loading": "Утврђивање клијената за преузимање…",
  "grabDialog.routing.single": "1 издање",
  "grabDialog.routing.group": "{{count}} издања",
  "grabDialog.routing.group.one": "{{count}} издање",
  "grabDialog.routing.group.few": "{{count}} издања",
  "grabDialog.category": "Категорија",
  "grabDialog.category.default": "Подразумевано за клијент",
  "grabDialog.footer.partial": "Послато: {{count}}",
  "grabDialog.cta.grab": "Узми",
  "grabDialog.client": "Клијент за преузимање",
  "grabDialog.client.placeholder": "Изаберите клијент за преузимање",
  "grabDialog.client.none": "Ниједан клијент за преузимање није укључен.",
  "grabDialog.option.replace": "Замени постојећу датотеку овим издањем",
  "grabDialog.option.acknowledge": "Разумем да ово издање одбија {{codes}}",
  "grabDialog.conflict": "{{name}} већ има преузимање у току.",
  "grabDialog.status.unlinked": "{{name}} је послато клијенту {{client}}",
  "grabDialog.status.failed": "{{name}}: {{reason}}",
  "grabDialog.error.expired":
    "То издање више није у активној претрази. Покрените претрагу поново.",
  "grabDialog.error.additionalScope":
    "{{name}} обухвата више од једне епизоде, па не може да се стави у ред као додатна датотека. То може само филм или једна епизода.",
  "settings.titleTags": "Ознаке",
  "settings.titleTagsExisting": "Дефинисане ознаке",
  "settings.titleTagsHelp":
    "Ознаке дефинисане овде једине су које било ко може да примени на наслов. Преименовање ознаке преписује сваки наслов и профил одлагања који је носи; брисање је уклања са сваког наслова.",
  "settings.titleTagsNone": "Још нису дефинисане ознаке.",
  "settings.titleTagsLoadError": "Ознаке нису могле да се учитају.",
  "settings.titleTagLabelLabel": "Назив",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp":
    "Чува се малим словима, без сувишних размака. До 64 знака.",
  "settings.titleTagDescriptionLabel": "Опис",
  "settings.titleTagDescriptionPlaceholder": "Чему служи ова ознака (опционо)",
  "settings.titleTagTitleCount": "Наслови",
  "settings.titleTagCreate": "Дефиниши ознаку",
  "settings.titleTagCreateNew": "Дефиниши нову ознаку",
  "settings.titleTagEdit": "Уреди ознаку",
  "settings.titleTagSaved": "Ознака је сачувана.",
  "settings.titleTagSaveError": "Ознака није могла да се сачува.",
  "settings.titleTagDeleteError": "Ознака није могла да се обрише.",
  "settings.titleTagDeleted": "{{label}} је уклоњена са наслова: {{count}}.",
  "settings.titleTagDeleteConfirmTitle": "Обриши ознаку",
  "settings.titleTagDeleteConfirm":
    "{{label}} се налази на {{count}} наслова. Брисањем се уклања са сваког од њих и из сваког профила одлагања који по њој филтрира. Правила која је наводе престају да се подударају.",
  "settings.titleTagDeleteConfirm.one":
    "{{label}} се налази на {{count}} наслову. Брисањем се уклања са њега и из сваког профила одлагања који по њој филтрира. Правила која је наводе престају да се подударају.",
  "settings.titleTagDeleteConfirm.few":
    "{{label}} се налази на {{count}} наслова. Брисањем се уклања са сваког од њих и из сваког профила одлагања који по њој филтрира. Правила која је наводе престају да се подударају.",
  "settings.titleTagLabelRequired": "Унесите назив ознаке.",
  "settings.titleTagLabelReserved":
    "Називи не могу да почињу са scryer:, што је резервисано за подешавања која Scryer сам уписује.",
  "settings.titleTagLabelTooLong": "Назив може имати највише 64 знака.",
  "settings.titleTagLabelInvalid": "Назив не може да садржи контролне знакове.",
  "settings.titleTagRenameSummary":
    "Преименовано у {{label}}. Преписано — наслови: {{titles}}, филмови серија: {{seriesMovies}}, профили одлагања: {{delayProfiles}}.",
  "settings.titleTagRenameWarning":
    "Извори правила се никада не преписују, па референце у правилима ({{count}}) и даље наводе стари назив {{label}} и престаће да се подударају: {{references}}.",
  "settings.titleTagReferenceLifecycleRuleSets":
    "{{count}} скупова правила животног циклуса",
  "settings.titleTagReferenceLifecycleRuleSets.one":
    "{{count}} скуп правила животног циклуса",
  "settings.titleTagReferenceLifecycleRuleSets.few":
    "{{count}} скупа правила животног циклуса",
  "settings.titleTagReferenceReleaseRuleSets":
    "{{count}} скупова правила издања",
  "settings.titleTagReferenceReleaseRuleSets.one":
    "{{count}} скуп правила издања",
  "settings.titleTagReferenceReleaseRuleSets.few":
    "{{count}} скупа правила издања",
  "settings.titleTagReferenceManagedTagFilters":
    "{{count}} филтера управљаних ознака",
  "settings.titleTagReferenceManagedTagFilters.one":
    "{{count}} филтер управљаних ознака",
  "settings.titleTagReferenceManagedTagFilters.few":
    "{{count}} филтера управљаних ознака",
  "settings.titleTagReferenceRequestRuleSets":
    "{{count}} скупова правила захтева",
  "settings.titleTagReferenceRequestRuleSets.one":
    "{{count}} скуп правила захтева",
  "settings.titleTagReferenceRequestRuleSets.few":
    "{{count}} скупа правила захтева",
  "title.tagsLabel": "Ознаке",
  "title.tagsNone": "Нема ознака",
  "title.tagsAdd": "Додај ознаку…",
  "title.tagsRemove": "Уклони {{label}}",
  "title.tagsEmptyRegistry":
    "Још нису дефинисане ознаке. Администратор их дефинише у Подешавања > Ознаке.",
  "title.bulkAddTags": "Додај ознаке",
  "title.bulkAddedQualityProfiles": "Додати профили квалитета",
  "title.bulkQualityProfileSkipped":
    "{{count}} наслова је остало непромењено: {{reason}}",
  "title.bulkQualityProfileSkipped.one":
    "{{count}} наслов је остао непромењен: {{reason}}",
  "title.bulkQualityProfileSkipped.few":
    "{{count}} наслова су остала непромењена: {{reason}}",
  "title.bulkQualityProfileSkippedOther": "Измена се не односи на њих.",
  "title.bulkRemoveTags": "Уклони ознаке",
  "title.catalogFilters.themes": "Теме",
  "title.catalogFilters.selectThemes": "Изаберите теме...",
  "title.catalogFilters.userTags": "Ознаке",
  "title.catalogFilters.selectUserTags": "Изаберите ознаке...",
  "title.catalogFilters.incompleteFiles": "Недостаје или делимично",
  "title.catalogFilters.onDiskFiles": "Потпуно или захтева пажњу",
  "title.catalogFilters.presenceMissing": "Недостаје",
  "title.catalogFilters.presenceMissingHint": "На диску нема ништа.",
  "title.catalogFilters.presencePartial": "Делимично",
  "title.catalogFilters.presencePartialHint":
    "Неке датотеке су на диску, а неке праћене епизоде су емитоване без датотеке. Филмови имају једну датотеку, па никада нису делимични.",
  "title.catalogFilters.presenceComplete": "Потпуно",
  "title.catalogFilters.presenceCompleteHint":
    "Све праћено је на диску: свака праћена епизода која је емитована има датотеку или је присутна датотека филма.",
  "title.catalogFilters.needsAttention": "Захтева пажњу",
  "title.catalogFilters.needsAttentionHint":
    "Садржи датотеку чије скенирање није успело или која захтева преглед, па нешто мора да се погледа пре него што буде употребљива.",
  "settings.titleTagSeriesMovieCount": "Филмови серија",
  "settings.lifecycleActionAddTags": "Додај ознаке",
  "settings.lifecycleActionRemoveTags": "Уклони ознаке",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "Означено за уклањање",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    'Опрез: овај шаблон брише наслов и његове датотеке. Обухвата све што има ознаку "remove", после периода одлагања од недељу дана, па је ручно означавање наслова цео окидач, а уклањање ознаке током те недеље отказује брисање. Прво дефинишите "remove" у Подешавања > Ознаке.',
  "settings.lifecycleTemplateFlagForReviewTitle": "Означи за преглед",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "Додаје ознаку needs-review свему што је увезено пре више од годину дана, да би особа одлучила шта да ради са тим. Ништа се не брише.",
  "mediaFile.allInfo": "Информације",
  "mediaFile.noAnalysis":
    "За ову датотеку још није забележена изворна анализа.",
  "mediaInfo.sectionFile": "Датотека",
  "mediaInfo.sectionVideo": "Видео",
  "mediaInfo.sectionAudio": "Аудио записи",
  "mediaInfo.sectionSubtitles": "Записи титлова",
  "mediaInfo.sectionCaptions": "Услуге натписа",
  "mediaInfo.sectionRelease": "Издање",
  "mediaInfo.sectionChapters": "Поглавља",
  "mediaInfo.sectionAttachments": "Прилози",
  "mediaInfo.path": "Путања",
  "mediaInfo.size": "Величина",
  "mediaInfo.container": "Контејнер",
  "mediaInfo.duration": "Трајање",
  "mediaInfo.chapterCount": "Поглавља",
  "mediaInfo.scanStatus": "Статус скенирања",
  "mediaInfo.role": "Улога",
  "mediaInfo.added": "Додато",
  "mediaInfo.originalPath": "Оригинална путања",
  "mediaInfo.releaseHash": "Хеш издања",
  "mediaInfo.resolution": "Резолуција",
  "mediaInfo.videoCodec": "Кодек",
  "mediaInfo.profile": "Профил",
  "mediaInfo.bitDepth": "Дубина бита",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "Брзина кадрова",
  "mediaInfo.videoBitrate": "Видео битски проток",
  "mediaInfo.pixelFormat": "Формат пиксела",
  "mediaInfo.fieldOrder": "Редослед поља",
  "mediaInfo.aspectRatio": "Однос ширине и висине",
  "mediaInfo.rotation": "Ротација",
  "mediaInfo.color": "Основне боје / пренос / матрица",
  "mediaInfo.contentLight": "Осветљеност садржаја MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "Осветљеност мастеринг екрана",
  "mediaInfo.dolbyVision": "Dolby Vision профил",
  "mediaInfo.sceneName": "Scene име",
  "mediaInfo.releaseGroup": "Група издања",
  "mediaInfo.sourceType": "Извор",
  "mediaInfo.parsedResolution": "Рашчлањена резолуција",
  "mediaInfo.parsedVideoCodec": "Рашчлањени видео кодек",
  "mediaInfo.parsedAudioCodec": "Рашчлањени аудио кодек",
  "mediaInfo.edition": "Верзија",
  "mediaInfo.indexer": "Индексер",
  "mediaInfo.grabbedTitle": "Узето издање",
  "mediaInfo.grabbedAt": "Узето",
  "mediaInfo.acquisitionScore": "Бодови прибављања",
  "mediaInfo.sectionReleaseListing": "Унос издања",
  "mediaInfo.listingPublishedAt": "Објављено",
  "mediaInfo.listingAgeAtGrab": "Старост при узимању",
  "mediaInfo.listingAgeDay": "{{count}} дан",
  "mediaInfo.listingAgeDays": "{{count}} дана",
  "mediaInfo.listingAgeDays.one": "{{count}} дан",
  "mediaInfo.listingAgeDays.few": "{{count}} дана",
  "mediaInfo.listingThumbsUp": "Гласови за",
  "mediaInfo.listingThumbsDown": "Гласови против",
  "mediaInfo.listingPasswordProtected": "Заштићено лозинком",
  "mediaInfo.listingIndexerLanguages": "Језици индексера",
  "mediaInfo.listingCapturedAt": "Забележено",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "Језик",
  "mediaInfo.colCodec": "Кодек",
  "mediaInfo.colProfile": "Профил",
  "mediaInfo.colChannels": "Канали",
  "mediaInfo.colBitrate": "Битски проток",
  "mediaInfo.colSampleRate": "Фреквенција узорковања",
  "mediaInfo.colSampleDepth": "Дубина узорка",
  "mediaInfo.colRoles": "Улоге",
  "mediaInfo.colName": "Име",
  "mediaInfo.inferredLanguageFootnote":
    "Изведено из имена записа јер запис нема поље језика.",
  "mediaInfo.colForced": "Принудно",
  "mediaInfo.colDefault": "Подразумевано",
  "mediaInfo.colStart": "Почетак",
  "mediaInfo.colEnd": "Крај",
  "mediaInfo.colTitle": "Наслов",
  "mediaInfo.colType": "Тип",
  "mediaInfo.colSize": "Величина",
  "mediaInfo.roleDefault": "Подразумевано",
  "mediaInfo.roleForced": "Принудно",
  "mediaInfo.roleOriginal": "Оригинал",
  "nav.lists": "Листе",
  "lists.commandDescription":
    "Пратите јавне листе и топ-листе и аутоматски додајте њихове наслове.",
  "lists.tab.public": "Јавне листе",
  "lists.tab.exclusions": "Изузећа",
  "lists.exclusions.commandDescription":
    "Наслови које ниједна листа не сме да дода.",
  "lists.action.retry": "Покушај поново",
  "lists.action.syncAll": "Синхронизуј све",
  "lists.action.syncNow": "Синхронизуј сада",
  "lists.action.unfollow": "Престани праћење",
  "lists.url.label": "Пратите листу преко URL-а",
  "lists.url.placeholder": "Налепите URL листе или топ-листе",
  "lists.url.submit": "Провери листу",
  "lists.url.help": "Налепите адресу листе подржаног добављача.",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "Ова адреса није листа коју Scryer може да прати. Подржане листе потражите у каталогу добављача испод.",
  "lists.followed.heading": "Праћене листе",
  "lists.followed.empty": "Још се не прати ниједна јавна листа.",
  "lists.followed.emptyManager":
    "Још нема јавних листа. Налепите URL листе изнад или изаберите једну из каталога испод.",
  "lists.table.list": "Листа",
  "lists.table.coverage": "Покривеност",
  "lists.table.mode": "Режим",
  "lists.table.lastSync": "Последња синхронизација",
  "lists.table.neverSynced": "Још није синхронизовано",
  "lists.catalog.heading": "Прегледај листе",
  "lists.catalog.providers": "Добављачи листа",
  "lists.catalog.empty": "Нема инсталираних добављача листа.",
  "lists.catalog.follow": "Прати",
  "lists.catalog.followed": "Праћено",
  "lists.catalog.every": "Синхронизује се на сваких {{interval}}",
  "lists.catalog.auth.memberAccount": "Налог члана",
  "lists.catalog.auth.serverKey": "API кључ сервера",
  "lists.interval.minutes": "{{count}} мин",
  "lists.interval.hours": "{{count}} ч",
  "lists.interval.days": "{{count}} д",
  "lists.kind.movie": "Филмови",
  "lists.kind.series": "Серије",
  "lists.kind.anime": "Аниме",
  "lists.mode.add": "Додај",
  "lists.mode.hold": "Задржи за одобрење",
  "lists.mode.request": "Затражи",
  "lists.mode.discover": "Само прикажи у Откривању",
  "lists.modeHelp.add":
    "Додаје нове наслове са праћењем изабраним за сваку врсту. Праћени наслови се претражују, а непраћени не.",
  "lists.modeHelp.hold":
    "Прави захтев на чекању за сваки нови наслов да би га неко одобрио.",
  "lists.modeHelp.request": "Тражи нове наслове за члана.",
  "lists.modeHelp.discover": "Бележи наслове са листе без додавања било чега.",
  "lists.mode.discoverUnavailable":
    "Доступно када се листе појаве у Откривању.",
  "lists.onLeave.keep": "Задржи наслов",
  "lists.onLeave.log": "Забележи",
  "lists.onLeave.unmonitor": "Престани праћење наслова",
  "lists.onLeave.tag": "Означи наслов",
  "lists.syncState.ok": "Синхронизовано",
  "lists.syncState.new": "Још није синхронизовано",
  "lists.syncState.waiting": "Чека синхронизацију",
  "lists.syncState.fail": "Синхронизација није успела",
  "lists.syncState.off": "Паузирано",
  "lists.membershipState.inLibrary": "У библиотеци",
  "lists.membershipState.added": "Додато",
  "lists.membershipState.requested": "Затражено",
  "lists.membershipState.held": "Задржано за одобрење",
  "lists.membershipState.rejected": "Одбијено",
  "lists.membershipState.filtered": "Филтрирано",
  "lists.membershipState.excluded": "Изузето",
  "lists.membershipState.unresolved": "Није упарено",
  "lists.membershipState.blockedPermission": "Није дозвољено",
  "lists.membershipState.discover": "Само Откривање",
  "lists.membershipState.pending": "Чека",
  "lists.reason.mediaTypeNotIncluded":
    "Ова листа није подешена да задржава ову врсту наслова.",
  "lists.reason.noRoute": "Није изабрана библиотека за ову врсту наслова.",
  "lists.reason.duplicateTarget": "Друга ставка на овој листи је исти наслов.",
  "lists.reason.specials": "Специјали се не задржавају са ове листе.",
  "lists.reason.filler": "Изостављено због подешавања за филер.",
  "lists.reason.recap": "Изостављено због подешавања за рекапитулације.",
  "lists.reason.rating": "Оцена је испод најмање.",
  "lists.reason.missingRating": "Нема оцену која би се поредила са најмањом.",
  "lists.reason.genre": "Има жанр или тему које ова листа изоставља.",
  "lists.reason.missingGenre":
    "Жанрови још нису познати, па филтер жанрова не може да га пропусти.",
  "lists.reason.adult": "Наслов је за одрасле, што ова листа изоставља.",
  "lists.reason.missingAdult":
    "Још није познато да ли је наслов за одрасле, па филтер за одрасле не може да га пропусти.",
  "lists.reason.releaseYear": "Година изласка је ван опсега.",
  "lists.reason.missingReleaseYear": "Година изласка није позната.",
  "lists.reason.format": "Формат није један од оних које ова листа задржава.",
  "lists.reason.language":
    "Оригинални језик није један од оних које ова листа задржава.",
  "lists.reason.missingLanguage": "Оригинални језик није познат.",
  "lists.reason.streamingService":
    "Доступно је на једном од ваших стриминг сервиса.",
  "lists.reason.unreleased": "Још није изашло.",
  "lists.reason.missingReleaseDate": "Датум изласка није познат.",
  "lists.reason.directorCredit": "Није режијска заслуга.",
  "lists.reason.sequelWithoutBase":
    "Наставак је наслова који није у библиотеци.",
  "lists.reason.ambiguousSeriesMovie":
    "Може да одговара више филмова серијала, па није упарено.",
  "lists.reason.notPermitted":
    "Власнику листе није дозвољено да га дода или затражи.",
  "lists.reason.refused": "Додавање је одбијено.",
  "lists.reason.notFound": "Није могло да се пронађе при додавању.",
  "lists.reason.actionFailed":
    "Додавање није успело. Следећа синхронизација покушава поново.",
  "lists.reason.requestRejected": "Захтев је одбијен.",
  "lists.runOutcome.succeeded": "Успело",
  "lists.runOutcome.failed": "Неуспело",
  "lists.runOutcome.skipped": "Прескочено",
  "lists.counts.inLibrary": "У библиотеци",
  "lists.counts.added": "Додато",
  "lists.counts.requested": "Затражено",
  "lists.counts.held": "Задржано",
  "lists.counts.filtered": "Филтрирано",
  "lists.counts.excluded": "Изузето",
  "lists.counts.unresolved": "Није упарено",
  "lists.counts.empty": "Још ништа није синхронизовано",
  "lists.follow.title": "Прати листу",
  "lists.follow.editTitle": "Уреди листу",
  "lists.follow.submit": "Прати листу",
  "lists.follow.sourceHeading": "Детаљи листе",
  "lists.follow.order": "Редослед листе",
  "lists.follow.orderHint": "Наслови се читају са листе овим редом.",
  "lists.follow.orderUnset": "Подразумевани редослед",
  "lists.follow.order.rank": "Сопствено рангирање листе",
  "lists.follow.order.added": "Датум додавања",
  "lists.follow.order.released": "Датум изласка",
  "lists.follow.name": "Име",
  "lists.follow.kinds": "Укључи",
  "lists.follow.modeHeading": "Када се појави нови наслов",
  "lists.follow.routesHeading": "Куда иду наслови",
  "lists.follow.filtersHeading": "Филтери",
  "lists.follow.syncHeading": "Синхронизација",
  "lists.follow.maxPerSync": "Највише наслова по синхронизацији",
  "lists.follow.maxPerSyncPlaceholder": "Без ограничења",
  "lists.follow.onLeave": "Када наслов напусти листу",
  "lists.follow.problem.name": "Дајте листи име.",
  "lists.follow.problem.kinds": "Укључите бар једну врсту наслова.",
  "lists.follow.problem.mode": "Изаберите шта се дешава са новим насловима.",
  "lists.follow.problem.route": "Изаберите библиотеку за сваку укључену врсту.",
  "lists.follow.problem.maxPerSync": "Ограничење мора бити најмање 1.",
  "lists.follow.problem.params": "Попуните обавезне детаље листе.",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary": "Не управљате библиотеком за ову врсту наслова.",
  "lists.filter.rating": "Најмања оцена",
  "lists.filter.ratings": "Оцене",
  "lists.filter.all": "Све",
  "lists.filter.any": "Бар једна",
  "lists.filter.match": "Подударање најмањих оцена",
  "lists.filter.canonical": "Изузети жанрови/теме",
  "lists.filter.searchCanonical": "Претражите жанрове и теме…",
  "lists.filter.vocabularyError": "Канонски жанрови и теме нису доступни.",
  "lists.filter.retry": "Покушај поново",
  "lists.filter.unavailable": "Није доступно: {{label}}",
  "lists.filter.unresolved": "Треба исправити: {{label}}",
  "lists.filter.excludeAdult": "Изузми наслове за одрасле",
  "lists.filter.excludeAdultHelp":
    "Изоставља наслове означене као садржај за одрасле. Наслов чији детаљи још нису познати изоставља се док не постану познати.",
  "title.tagsCreateSelect": "Направи „{{label}}“ и изабери",
  "title.tagsSearch": "Потражите или направите ознаку…",
  "lists.filter.ratingScale": "Извор оцене",
  "lists.filter.ratingPlaceholder": "Било која",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Година изласка",
  "lists.filter.yearFrom": "Од",
  "lists.filter.yearTo": "До",
  "lists.filter.excludeGenres": "Прескочи жанрове",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
  "lists.filter.languages": "Оригинални језици",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "Само изашли наслови",
  "lists.filter.releasedOnlyHelp":
    "Прескаче наслове који још нису изашли. Поново се проверавају при свакој синхронизацији.",
  "lists.preview.heading": "Преглед",
  "lists.preview.nextSyncHeading": "Следећа синхронизација би додала",
  "lists.preview.run": "Преглед",
  "lists.preview.failed": "Преглед ове листе није успео.",
  "lists.preview.total": "На листи",
  "lists.preview.inLibrary": "У библиотеци",
  "lists.preview.wouldAdd": "Било би додато",
  "lists.preview.filtered": "Филтрирано",
  "lists.preview.excluded": "Изузето",
  "lists.preview.unresolved": "Без подударања",
  "lists.preview.unresolvedHelp":
    "{{count}} наслова још није могло да се упари. Покушава се поново при свакој синхронизацији.",
  "lists.preview.unresolvedHelp.one":
    "{{count}} наслов још није могао да се упари. Покушава се поново при свакој синхронизацији.",
  "lists.preview.unresolvedHelp.few":
    "{{count}} наслова још нису могла да се упаре. Покушава се поново при свакој синхронизацији.",
  "lists.preview.wouldAddHeading":
    "Наслови које би следећа синхронизација додала",
  "lists.preview.nothingToAdd": "Тренутно нема ничег новог за додавање.",
  "lists.detail.coverage": "Покривеност",
  "lists.detail.settings": "Подешавања",
  "lists.plexCollection.heading": "Plex колекција",
  "lists.plexCollection.toggle": "Прикажи ову листу у Plex-у као колекцију",
  "lists.plexCollection.help":
    "Колекција носи име листе. Наслови улазе у њу док су на листи и излазе када испадну са ње. Колекције које сте направили у Plex-у се никада не мењају.",
  "lists.plexCollection.status":
    "Plex ставке у колекцији: {{pushed}}, од наслова на листи: {{titles}}.",
  "lists.plexCollection.failed":
    "{{count}} ставки није могло да се ажурира: {{error}}",
  "lists.plexCollection.failed.one":
    "{{count}} ставка није могла да се ажурира: {{error}}",
  "lists.plexCollection.failed.few":
    "{{count}} ставке нису могле да се ажурирају: {{error}}",
  "lists.plexCollection.syncNow": "Синхронизуј Plex колекције сада",
  "lists.plexCollection.syncQueued":
    "Синхронизација Plex колекција је започета.",
  "lists.plexCollection.saveFailed":
    "Подешавање Plex колекције није могло да се промени.",
  "lists.plexCollection.syncFailed":
    "Синхронизација Plex колекција није могла да се покрене.",
  "lists.plexCollection.sortTitle": "У Plex-у се сортира као {{sortTitle}}",
  "lists.plexCollection.order": "Редослед колекција",
  "lists.plexCollection.orderTitle": "Редослед Plex колекција",
  "lists.plexCollection.orderHelp":
    "Сваки добављач има блок бројева, од !1000_ до !9000_, а његове листе се сортирају унутар њега. Премештање листе задржава је у блоку њеног добављача; премештање добављача помера цео његов блок. Измене направљене у Plex-у замењују се следећи пут када се редослед промени овде.",
  "lists.plexCollection.orderEmpty":
    "Још ниједна листа није приказана у Plex-у као колекција.",
  "lists.plexCollection.moveUp": "Помери горе",
  "lists.plexCollection.moveDown": "Помери доле",
  "lists.plexCollection.moveFailed":
    "Редослед колекција није могао да се промени.",
  "settings.collectionPosters.title": "Постери колекција",
  "settings.collectionPosters.list": "Листа",
  "settings.collectionPosters.poster": "Постер",
  "settings.collectionPosters.on": "Укључено",
  "settings.collectionPosters.off": "Искључено",
  "settings.collectionPosters.help":
    "Scryer поново отпрема постер само када овде промените његов дизајн; постер промењен у Plex-у остаје нетакнут до тада.",
  "settings.collectionPosters.empty":
    "Још ниједна листа није приказана у Plex-у као колекција.",
  "settings.collectionPosters.enabled": "Цртај постер ове колекције",
  "settings.collectionPosters.background": "Позадина",
  "settings.collectionPosters.label": "Натпис",
  "settings.collectionPosters.labelHelp":
    "Оставите празно да се прикаже име листе.",
  "settings.collectionPosters.logoSource": "Лого",
  "settings.collectionPosters.logoSource.provider": "Лого добављача",
  "settings.collectionPosters.logoSource.custom": "Моја слика",
  "settings.collectionPosters.logoSource.none": "Без логоа",
  "settings.collectionPosters.logoUpload": "Отпреми слику",
  "settings.collectionPosters.logoReplace": "Замени слику",
  "settings.collectionPosters.logoHelp":
    "PNG, JPEG или WebP до 2 MB, скалирано да стане изнад натписа. Провидна позадина изгледа најбоље.",
  "settings.collectionPosters.logoMissing":
    "Слика још није отпремљена: PNG, JPEG или WebP до 2 MB. До тада се лого не црта.",
  "settings.collectionPosters.logoTooLarge": "Та слика је већа од 2 MB.",
  "settings.collectionPosters.logoUploaded":
    "Слика је отпремљена; сачувајте постер да бисте је користили.",
  "settings.collectionPosters.logoUploadFailed":
    "Слика није могла да се отпреми.",
  "settings.collectionPosters.noLogo": "Scryer нема лого за овог добављача.",
  "settings.collectionPosters.resetColour": "Боја добављача",
  "settings.collectionPosters.save": "Сачувај постер",
  "settings.collectionPosters.saved":
    "Постер је сачуван; стиже у Plex при следећој синхронизацији колекција.",
  "settings.collectionPosters.saveFailed": "Постер није могао да се сачува.",
  "settings.collectionPosters.previewAlt": "Преглед постера за {{name}}",
  "lists.detail.interval": "Распоред",
  "lists.detail.nextSync": "Следећа синхронизација",
  "lists.detail.noCap": "Без ограничења",
  "lists.detail.openAtProvider": "Отвори код добављача",
  "lists.detail.pausedUntil":
    "Добављач је затражио од Scryer-а да успори. Синхронизација се наставља после {{time}}.",
  "lists.detail.titles": "Наслови ({{count}})",
  "lists.detail.title": "Наслов",
  "lists.detail.state": "Стање",
  "lists.detail.noTitles": "Још нема забележених наслова.",
  "lists.detail.sourceRank": "Ранг у извору",
  "lists.detail.pageRange": "Ставке {{from}}–{{to}} од {{total}}",
  "lists.detail.previousPage": "Претходна",
  "lists.detail.nextPage": "Следећа",
  "lists.detail.history": "Историја синхронизације",
  "lists.detail.noRuns": "Још нема синхронизација.",
  "lists.detail.olderRuns": "Прикажи старије синхронизације",
  "lists.detail.runCounts":
    "На листи: {{total}} · додато: {{added}} · задржано: {{held}}",
  "lists.unfollow.title": "Престати са праћењем листе {{name}}?",
  "lists.unfollow.description":
    "Scryer престаје да синхронизује ову листу. Наслови остају у вашој библиотеци, а захтеви на чекању остају у Захтевима.",
  "lists.status.followed": "Прати се {{name}}.",
  "lists.status.updated": "{{name}} је сачувано.",
  "lists.status.unfollowed": "Праћење листе {{name}} је прекинуто.",
  "lists.status.syncQueued": "Синхронизује се {{name}}.",
  "lists.status.syncAllQueued": "Синхронизују се све листе.",
  "lists.refusal.alreadyFollowed": "Ова листа се већ прати.",
  "lists.refusal.sourceRequired":
    "Изаберите добављача и листу или налепите везу.",
  "lists.refusal.linkNotRecognized":
    "Та веза није листа коју Scryer може да прати.",
  "lists.refusal.providerNotInstalled": "Тај добављач листа није инсталиран.",
  "lists.refusal.providerUnavailable":
    "Тај добављач листа тренутно није доступан.",
  "lists.refusal.sourceNotOffered": "Тај добављач не нуди ову листу.",
  "lists.refusal.chartUnavailable": "Та топ-листа више није доступна.",
  "lists.refusal.memberAccountOnly":
    "Тој листи је потребан сопствени налог члана и не може се пратити за све.",
  "lists.refusal.modeNotAllowed": "Та радња није доступна за ову врсту листе.",
  "lists.refusal.kindsRequired": "Изаберите бар једну врсту наслова.",
  "lists.refusal.routeLibraryRequired":
    "Изаберите библиотеку за сваку врсту наслова.",
  "lists.refusal.routeLibraryNotFound": "Изабрана библиотека више не постоји.",
  "lists.refusal.routeAudioLanguageUnknown":
    "Језик звука у рути није један од оних које Scryer препознаје.",
  "lists.refusal.syncCapInvalid":
    "Највише наслова по синхронизацији мора бити најмање 1.",
  "lists.refusal.disabled":
    "Ова листа је искључена. Укључите је да бисте је синхронизовали.",
  "lists.refusal.exclusionIdsRequired": "Изузећу је потребан бар један ID.",
  "lists.refusal.exclusionTitleRequired": "Изузећу је потребан наслов.",
  "lists.refusal.accountRequired": "Изаберите повезани налог.",
  "lists.refusal.accountReconnectRequired":
    "Поново повежите овај налог да бисте наставили да га користите.",
  "lists.refusal.accountProviderMismatch":
    "Тај налог припада другом добављачу.",
  "lists.refusal.accountIdentityMissing":
    "Добављач није рекао чији је ово налог. Повежите се поново.",
  "lists.refusal.accountIdentityUnverified":
    "Налог није могао да се провери. Поново га повежите.",
  "lists.refusal.accountLinkingUnsupported":
    "Овај добављач не подржава повезивање налога.",
  "lists.refusal.accountLinkOriginInvalid":
    "Повезивање налога не може да почне са ове адресе.",
  "lists.refusal.accountLinksTooMany":
    "Превише повезивања налога чека да се заврши. Завршите једно или сачекајте да истекне, па се повежите поново.",
  "lists.refusal.accountLinkResultInvalid":
    "Одговор добављача није био употребљив. Започните повезивање поново.",
  "lists.refusal.accountLinkIssuerInvalid":
    "Одговор није стигао од добављача. Започните повезивање поново.",
  "lists.refusal.accountKeyUnsupported":
    "Налози овог добављача се не повезују кључем.",
  "lists.refusal.accountKeyRequired":
    "Овај добављач се повезује вашим сопственим кључем, а инсталирани додатак добављача га не тражи. Администратор треба да ажурира додатак.",
  "lists.refusal.accountKeyInvalid":
    "То не изгледа као кључ. Налепите га као један ред, без размака.",
  "lists.refusal.accountKeyRejected":
    "Добављач није прихватио тај кључ. Проверите да сте га копирали целог, па покушајте поново.",
  "lists.refusal.accountAuthUnavailable":
    "Повезивање налога није доступно на овом серверу.",
  "lists.refusal.accountAuthAccessDenied":
    "Добављач није одобрио приступ. Повежите се поново и одобрите захтев.",
  "lists.refusal.accountAuthAuthorizationFailed":
    "Добављач није прихватио одобрење. Започните повезивање поново.",
  "lists.refusal.accountAuthBusy":
    "Scryer тренутно обрађује превише повезивања налога. Покушајте поново за тренутак.",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "Scryer услуга за пријаву није могла да потврди овај сервер. Покушајте поново за неколико минута. Ако се то понавља, администратор треба да провери да ли је сат сервера тачан и да ли сервер може да приступи интернету.",
  "lists.refusal.accountAuthInvalidProviderApp":
    "Сопствена апликација овог сервера код добављача има адресу повратног позива која се не поклапа са адресом на којој се Scryer отвара. Администратор треба да је исправи у подешавањима добављача.",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "Одговор добављача није био употребљив. Започните повезивање поново.",
  "lists.refusal.accountAuthInvalidRequest":
    "Захтев за повезивање није био употребљив. Започните повезивање поново.",
  "lists.refusal.accountAuthProviderNotConfigured":
    "Овај добављач још није подешен за повезивање налога. Администратор треба да заврши подешавање добављача.",
  "lists.refusal.accountAuthProviderRejected":
    "Добављач је одбио повезивање. Започните повезивање поново.",
  "lists.refusal.accountAuthProviderUnavailable":
    "Добављач тренутно не одговара. Покушајте поново касније.",
  "lists.refusal.accountAuthRateLimited":
    "Добављач је затражио од Scryer-а да успори. Сачекајте минут, па покушајте поново.",
  "lists.refusal.accountAuthReconnectRequired":
    "Добављач више не прихвата ову пријаву. Започните повезивање поново.",
  "lists.refusal.accountAuthRelayUnavailable":
    "Scryer услуга за пријаву тренутно не одговара. Покушајте поново касније.",
  "lists.refusal.accountAuthTransportUnavailable":
    "Овај сервер није могао да приступи добављачу. Проверите интернет везу сервера, па покушајте поново.",
  "lists.refusal.accountAuthUnsupported":
    "Налози овог добављача не могу да се повежу на овај начин.",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "Овај добављач не прихвата вашу сопствену апликацију. Администратор треба да је уклони из подешавања добављача.",
  "lists.refusal.providerAppUnsupported":
    "Овај добављач не прихвата вашу сопствену апликацију.",
  "lists.refusal.providerAppRedirectInvalid":
    "URI за преусмеравање није важећи URL.",
  "lists.refusal.providerAppIncomplete":
    "Апликацији добављача су потребни ID клијента, тајна где је добављач захтева и важећи URI за повратни позив налога.",
  "lists.exclusions.addHeading": "Изузми наслов",
  "lists.exclusions.titleLabel": "Наслов",
  "lists.exclusions.titlePlaceholder": "Потражите наслов",
  "lists.exclusions.yearLabel": "Година",
  "lists.exclusions.kindLabel": "Врста",
  "lists.exclusions.idsLabel": "Спољни ID-јеви",
  "lists.exclusions.idsHelp": "Раздвојите зарезима, у облику source:id.",
  "lists.exclusions.scopeLabel": "Важи за",
  "lists.exclusions.scopeAll": "Све листе",
  "lists.exclusions.scopeList": "Само {{name}}",
  "lists.exclusions.add": "Изузми",
  "lists.exclusions.added": "{{name}} је изузет са листа.",
  "lists.exclusions.removed": "Листе поново могу да додају {{name}}.",
  "lists.exclusions.empty": "Ниједан наслов није изузет.",
  "lists.exclusions.created": "Додато",
  "lists.exclusions.remove": "Уклони изузеће за {{name}}",
  "lists.exclusions.removeTitle": "Уклонити изузеће за {{name}}?",
  "lists.exclusions.removeDescription":
    "Листе могу поново да додају овај наслов при следећој синхронизацији.",
  "lists.exclusions.deleteCheckbox": "Изузми и са листа",
  "lists.exclusions.deleteNoIds":
    "{{name}} је уклоњен, али нема спољне ID-јеве за изузимање са листа.",
  "lists.exclusions.deleteFailed":
    "{{name}} је уклоњен, али изузимање са листа није успело. Додајте изузеће на страници Листе.",
  "lists.exclusions.bulkDeleteNoIds":
    "Уклоњени наслови без спољних ID-јева за изузимање са листа: {{count}}.",
  "lists.exclusions.bulkDeleteFailed":
    "Изузимање са листа није успело за уклоњене наслове: {{count}}. Додајте та изузећа на страници Листе.",
  "lists.policy.heading": "Политика листа чланова",
  "lists.policy.help": "Одређује како личне листе чланова постају захтеви.",
  "lists.policy.empty": "Нема чланова за приказ.",
  "lists.policy.member": "Члан",
  "lists.policy.requests30d": "Захтеви са листа (30 дана)",
  "lists.policy.policy": "Политика",
  "lists.policy.policyFor": "Политика листа за {{name}}",
  "lists.policy.value.auto": "Аутоматско одобравање",
  "lists.policy.value.approval": "Потребно одобрење",
  "lists.policy.value.none": "Листе нису дозвољене",
  "lists.providerSettings.heading": "Подешавања добављача",
  "lists.providerSettings.copy":
    "Деле их све листе овог добављача на овом серверу.",
  "lists.providerSettings.required": "Обавезно",
  "lists.providerSettings.secretStored": "Сачувано",
  "lists.providerSettings.secretEmpty": "Није подешено",
  "lists.providerSettings.secretPlaceholder":
    "Оставите празно да задржите сачувану вредност",
  "lists.providerSettings.clearSecret": "Обриши",
  "lists.providerSettings.keepSecret": "Задржи",
  "lists.providerSettings.save": "Сачувај подешавања",
  "lists.providerSettings.saved": "Подешавања добављача су сачувана.",
  "lists.tab.personal": "Личне",
  "lists.accounts.heading": "Ваши налози",
  "lists.accounts.copy":
    "Повежите налог да бисте пратили своје приватне листе и листе за гледање. Само ви видите своје налоге и личне листе.",
  "lists.accounts.connect": "Повежи",
  "lists.accounts.installProviders":
    "Инсталирајте и укључите добављача личних листа испод, па овде повежите свој налог.",
  "lists.plugins.heading": "Додаци добављача листа",
  "lists.accounts.askForProviders":
    "Замолите администратора да инсталира и укључи додатак добављача листа да бисте могли да повежете налог и пратите приватне листе или листе за гледање.",
  "profile.listAccounts": "Налози личних листа",
  "profile.mediaServerAccounts": "Налози медијских сервера",
  "lists.accounts.connected": "Повезано",
  "lists.accounts.reconnect": "Повежи поново",
  "lists.accounts.connectAnother": "Повежи други налог",
  "lists.accounts.connectAnotherHint":
    "Добављач повезује налог који је тамо пријављен. Да бисте додали други, пријавите се у њега у прозору добављача.",
  "lists.accounts.notConnected": "Није повезано",
  "lists.accounts.needsReconnect": "Потребно поновно повезивање",
  "lists.accounts.waiting":
    "Завршите ауторизацију у прозору добављача. Одобрење се проверава аутоматски.",
  "lists.accounts.key.checking": "Провера кључа код добављача…",
  "lists.accounts.key.where": "Где да га пронађете",
  "lists.accounts.key.private":
    "Ваш кључ се чува шифрован на овом серверу, користи се само за ваше листе и више се никада не приказује.",
  "lists.accounts.key.replace":
    "Чување новог кључа замењује кључ сачуван за овај налог.",
  "lists.accounts.key.approval":
    "Када кључ буде прихваћен, отвара се прозор добављача да одобрите повезивање.",
  "lists.accounts.key.missing": "Прво унесите свој кључ.",
  "lists.accounts.linkFailed":
    "Повезивање налога није успело. Почните поново да бисте се поново повезали.",
  "lists.accounts.pollRetrying":
    "Одобрење тренутно није могло да се провери. Покушава се док сесија не истекне.",
  "lists.accounts.originNotAllowed":
    "Повезивање налога није доступно са ове адресе. Ако се Scryer-у приступа преко објављеног порта контејнера, обрнутог проксија или имена хоста, замолите администратора да подеси јавни URL Scryer-а; у супротном отворите Scryer на localhost или на адреси на којој слуша.",
  "lists.accounts.linkExpired":
    "Ова сесија повезивања налога је истекла. Започните ново повезивање из Листа.",
  "lists.accounts.popupBlocked":
    "Дозволите искачуће прозоре да одобрите овај налог, па се повежите поново.",
  "lists.accounts.finishing": "Довршавање повезивања налога…",
  "lists.accounts.linked": "Налог је повезан.",
  "lists.accounts.returnToLists": "Назад на личне листе",
  "lists.accounts.unlink": "Прекини везу са налогом",
  "lists.accounts.confirmUnlink": "Потврди прекид везе",
  "lists.accounts.unlinkHelp":
    "Прекид везе уклања претплате које користе овај налог. Датотеке у библиотеци се чувају.",
  "lists.accounts.unlinked": "Веза са налогом је прекинута.",
  "lists.providerApps.heading": "Прилагођени OAuth",
  "lists.providerApps.copy":
    "Подразумеване апликације пројекта раде без регистрације. По жељи региструјте сопствену Trakt, AniList или MyAnimeList апликацију да бисте се повезивали директно са ове инстанце.",
  "lists.providerApps.simklDefault":
    "Simkl користи подразумевану апликацију пројекта.",
  "lists.providerApps.useOwn": "Користи сопствену апликацију добављача",
  "lists.providerApps.clientId": "ID клијента",
  "lists.providerApps.clientSecret": "Тајна клијента",
  "lists.providerApps.traktSecretHint":
    "Опционо за Trakt. Trakt пријављује чланове помоћу PKCE; тајна је потребна само старијим Trakt апликацијама.",
  "lists.providerApps.redirectUri": "URI за преусмеравање",
  "lists.providerApps.redirectHelp":
    "Региструјте URL /lists/oauth/callback ове инстанце код добављача. Оставите тајну празну да задржите сачувану вредност.",
  "title.listProvenance.added": "Додала листа {{name}}",
  "title.listProvenance.left": "Напустио листу {{name}}",
  "script.editor.jobNamePlaceholder": "нпр. Ноћно чишћење",
  "script.editor.inline": "Уграђено",
  "script.editor.interpreter": "Интерпретер",
  "script.editor.interpreterHelp":
    "Интерпретер који покреће скрипту. Путање интерпретера подесите у Подешавања > Скрипте.",
  "script.editor.format": "Форматирај увлачење",
  "script.editor.formatHelp":
    "Поново увлачи скрипту према изабраном језику (Shift+Alt+F).",
  "script.editor.assistanceHint":
    "Ctrl+Space: предлози · Tab: увлачење · Shift+Alt+F: форматирање увлачења",
  "script.editor.injectedVariable": "Scryer променљива окружења",
  "script.editor.snippet": "Исечак језика",
  "script.editor.env.SCRYER_METADATA":
    "JSON метаподаци који описују овај увоз или заказани посао. Прочитајте их из окружења и рашчланите као JSON.",
  "script.editor.env.SCRYER_EVENT":
    "Догађај који је покренуо скрипту: post_import или scheduled_job.",
  "script.editor.env.SCRYER_FILE_PATH":
    "Пуна путања до увезене медијске датотеке.",
  "script.editor.env.SCRYER_FACET":
    "Категорија медија увезеног наслова: movie, series или anime.",
  "script.editor.env.SCRYER_TITLE_NAME": "Име увезеног наслова.",
  "script.editor.env.SCRYER_TITLE_ID": "Scryer идентификатор увезеног наслова.",
  "script.editor.env.SCRYER_JOB_ID": "Scryer идентификатор заказаног посла.",
  "script.editor.env.SCRYER_JOB_NAME": "Име заказаног посла.",
  "script.editor.env.SCRYER_RUN_ID":
    "Идентификатор овог покретања заказаног посла.",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "Како је ово покретање посла започето, на пример manual, startup или schedule.",
  "script.editor.inlineHelp": "Скрипта се покреће са језиком изабраним изнад.",
  "script.editor.filePathHelp": "Апсолутна путања до скрипте на Scryer хосту.",
  "script.editor.selectFile": "Изабери датотеку скрипте",
  "script.editor.fileRequired": "Изаберите датотеку скрипте пре чувања.",
  "script.editor.required": "Потребни су име и скрипта.",
  "script.editor.schedule": "Распоред",
  "script.language.shell": "Shell",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "Излазни ток",
  "script.output.filter.combined": "Комбиновано",
  "script.output.filter.stdout": "Stdout",
  "script.output.filter.stderr": "Stderr",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "Покреће се",
  "script.schedule.kind.manual": "Ручно",
  "script.schedule.kind.interval": "Интервал",
  "script.schedule.kind.daily": "Дневно",
  "script.schedule.kind.weekly": "Недељно",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Покрени и када се Scryer покрене",
  "script.schedule.manualHelp":
    "Посао се покреће само када изаберете Покрени сада.",
  "script.schedule.every": "Сваких",
  "script.schedule.unit": "Јединица",
  "script.schedule.unit.minutes": "Минути",
  "script.schedule.unit.hours": "Сати",
  "script.schedule.unit.days": "Дани",
  "script.schedule.minimumInterval": "Најкраћи интервал је један минут.",
  "script.schedule.time": "Време",
  "script.schedule.days": "Дани",
  "script.schedule.day.monday": "Пон",
  "script.schedule.day.tuesday": "Уто",
  "script.schedule.day.wednesday": "Сре",
  "script.schedule.day.thursday": "Чет",
  "script.schedule.day.friday": "Пет",
  "script.schedule.day.saturday": "Суб",
  "script.schedule.day.sunday": "Нед",
  "script.schedule.cronExpression": "Cron израз",
  "script.schedule.cronHelp":
    "Пет поља: минут, сат, дан у месецу, месец, дан у недељи.",
  "script.schedule.cronUnreadable": "Овај израз не може да се опише.",
  "script.schedule.invalid": "Неважећи распоред",
  "script.schedule.nextRuns": "Следећа покретања",
  "script.schedule.describe.everySeconds": "Сваких {{count}} секунди",
  "script.schedule.describe.everySeconds.one": "Сваку {{count}} секунду",
  "script.schedule.describe.everySeconds.few": "Сваке {{count}} секунде",
  "script.schedule.describe.everyMinute": "Сваког минута",
  "script.schedule.describe.everyMinutes": "Сваких {{count}} минута",
  "script.schedule.describe.everyMinutes.one": "Сваки {{count}} минут",
  "script.schedule.describe.everyMinutes.few": "Свака {{count}} минута",
  "script.schedule.describe.everyHour": "Сваког сата",
  "script.schedule.describe.everyHours": "Сваких {{count}} сати",
  "script.schedule.describe.everyHours.one": "Сваки {{count}} сат",
  "script.schedule.describe.everyHours.few": "Свака {{count}} сата",
  "script.schedule.describe.everyDay": "Сваког дана",
  "script.schedule.describe.everyDays": "Сваких {{count}} дана",
  "script.schedule.describe.everyDays.one": "Сваки {{count}} дан",
  "script.schedule.describe.everyDays.few": "Свака {{count}} дана",
  "script.schedule.describe.daily": "Сваког дана у {{time}}",
  "script.schedule.describe.weekly": "{{days}} у {{time}}",
  "settings.scriptInterpreters.title": "Интерпретери скрипти",
  "settings.scriptInterpreters.description":
    "Програми које Scryer користи за покретање скрипти писаних на сваком језику. Оставите поље празно да се користи програм пронађен у PATH-у.",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "Scryer слика контејнера не садржи интерпретере. Инсталирајте оне које вам требају и усмерите ове путање на њих.",
  "settings.scriptInterpreters.powershellHelp":
    "PowerShell скрипте се покрећу помоћу pwsh, што је PowerShell 7.",
  "settings.scriptInterpreters.saved": "Путање интерпретера су сачуване",
  "episodeAssign.action": "Додели поново",
  "episodeAssign.dialogTitle": "Додели епизоди",
  "episodeAssign.dialogDescription":
    "Изаберите епизоду којој {{name}} припада. Scryer преименује датотеку за ту епизоду и премешта је на место.",
  "episodeAssign.pendingDescription":
    "Scryer није могао да утврди која је епизода {{name}}. Изаберите епизоду и Scryer ће је увести тамо.",
  "episodeAssign.unnamed": "ова датотека",
  "episodeAssign.targetLabel": "Епизода",
  "episodeAssign.loadingEpisodes": "Учитавање епизода…",
  "episodeAssign.loadFailed": "Учитавање епизода није успело.",
  "episodeAssign.unchanged": "Датотека је већ додељена овој епизоди.",
  "episodeAssign.apply": "Додели и преименуј",
  "episodeAssign.originalReleaseName": "Оригинално име издања",
  "episodeAssign.applying": "Додељивање…",
  "episodeAssign.replaceTitle": "Ова епизода већ има датотеку",
  "episodeAssign.replaceDescription":
    "Додељивањем ова датотека постаје примарна датотека епизоде. Тренутна датотека остаје на диску као додатна датотека.",
  "episodeAssign.replaceApply": "Замени и додели",
  "episodeAssign.success": "Датотека је додељена и преименована.",
  "episodeAssign.failed": "Додељивање датотеке није успело.",
  "episodeAssign.seasonGroup": "Сезона {{season}}",
  "episodeAssign.filterPlaceholder": "Филтрирајте епизоде…",
  "episodeAssign.filterLabel": "Филтрирај епизоде",
  "episodeAssign.listLabel": "Епизоде",
  "episodeAssign.noMatches": "Нема одговарајућих епизода.",
  "episodeAssign.selectPlaceholder": "Изаберите епизоду…",
  "episodeAssign.refusal.noEpisodes": "Изаберите бар једну епизоду.",
  "episodeAssign.refusal.outsideTitle": "Та епизода припада другом наслову.",
  "episodeAssign.refusal.primaryConflict":
    "Ова епизода већ има примарну датотеку.",
  "episodeAssign.refusal.notEpisodic":
    "Само датотеке серија и анимеа могу да се доделе епизодама.",
  "episodeAssign.refusal.unsupportedFile":
    "Ова датотека не може да се премешта између епизода. Датотеке филмова серија и слике дискова задржавају своје место.",
  "episodeAssign.refusal.destinationOccupied":
    "Друга датотека већ има име које ова епизода даје. Преместите је или уклоните, па покушајте поново.",
  "episodeAssign.refusal.renameRefused":
    "Scryer није могао да именује датотеку за ову епизоду. Проверите фасциклу библиотеке наслова и шаблон именовања.",
  "episodeAssign.refusal.renameFailed":
    "Премештање датотеке под ново име није успело. Датотека и њене епизоде остављене су какве су биле.",
  "pendingImports.reason.anime_numbering_ambiguous":
    "Нумерисање епизода је двосмислено",
  "pendingImports.reason.library_layout_choice_required":
    "Ове датотеке могу да прате или званичне сезоне или сезоне заједнице",
  "pendingImports.layoutChoice.official": "Датотеке користе званичне сезоне",
  "pendingImports.layoutChoice.community": "Датотеке користе сезоне заједнице",
  "pendingImports.layoutChoice.failed":
    "Чување нумерисања библиотеке није успело.",
  "settings.lifecycleExecutionReason.playbackHold":
    "Задржано: овај наслов се пушта на медијском серверу.",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "Задржано: медијски сервер није могао да се упита да ли се нешто пушта.",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "Задржано: медијски сервер приказује репродукцију новију од сачуване историје гледања.",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "Задржано: историја медијског сервера приказује репродукцију налога који историја гледања не рачуна.",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "Задржано: медијски сервер није могао да потврди историју гледања пре радње.",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "Задржано: повезани медијски сервер нема одговарајућу ставку за ово, па његова историја гледања није могла да се провери пре радње.",
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "Ово правило брише, али нема ограничење наслова по покретању, па се његове радње не извршавају. И даље се процењује и прегледа; подесите ограничење да би деловало.",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "Задржано: од последњег читања омиљених, налог на медијском серверу је означио ову ставку, или серију или сезону проверених епизода, као омиљену.",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "Задржано: пре извршења радње правило је искључено, постављено на пробно покретање или разоружано, или се његова безбедносна капија затворила.",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "Није извршено: при поновној провери непосредно пре радње наслов се више не подудара са правилом.",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "Задржано: при поновној провери непосредно пре радње правило није могло да одлучи. Поново се проверава при следећем покретању.",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "Задржано: наслов има узимање, преузимање или увоз у току.",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "Задржано: Scryer није могао да утврди да ли наслов има узимање, преузимање или увоз у току.",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "Задржано: чишћење простора за складиштење брише датотеке. Радња чека док се не заврши.",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "Задржано: ова радња не може да се изврши над овим субјектом, на пример радња за цео наслов над сезоном или епизодом.",
  "settings.lifecycleExecutionReason.titleMissing":
    "Наслов више није у библиотеци, па ништа није урађено.",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "Задржано: датотеке наслова се премештају или преименују. Радња се извршава када се то заврши.",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "Задржано у ранијем покретању које је потрошило своје кораке радњи. Покретања више немају то ограничење; радња се извршава при следећем покретању.",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "Задржано: брисања су више пута била неуспешна у овом покретању, па преостала брисања чекају следеће покретање.",
  "settings.lifecycleExecutionReason.actionSucceeded": "Радња је завршена.",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "Ништа за промену: наслов је већ био онакав какав би га радња оставила.",
  "settings.lifecycleExecutionReason.retryPending":
    "Радња није успела из разлога који може бити привремен. Покушава се поново.",
  "settings.lifecycleExecutionReason.actionFailed":
    "Радња није успела и не покушава се поново. Историја радњи садржи грешку.",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "Радња се зауставила пре завршетка, на пример када се Scryer поново покренуо. Ослобођена је да се поново покрене.",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "Задржано: неке датотеке не могу да се распореде на епизоде ове сезоне или епизоде, па њихово брисање није безбедно.",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "Задржано: профил квалитета који ово правило поставља више не означава тачно један профил. Преименован је или уклоњен, или два профила деле име.",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "Задржано: радње одлучене за овај субјекат не могу да се изврше заједно, на пример додавање и уклањање исте ознаке.",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "Задржано: при поновној провери непосредно пре радње правило сада одлучује другачије радње. Следећа процена замењује овог кандидата.",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "Задржано: овај кандидат носи радњу коју тренутни извор правила више не декларише, па се никада не извршава.",
  "settings.lifecycleRuleMaxTitlesPerRun": "Наслови по покретању",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "Највише наслова на које ово правило делује у једном покретању. Правилу које брише датотеке или наслове потребно је ово ограничење.",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "Без ограничења",
  "settings.lifecycleRuleLoadRefused":
    "Ово правило не може да се покрене онако како је сачувано.",
  "settings.lifecycleSequenceStepMonitor": "Прати",
  "settings.lifecycleSequenceStepFetchSubtitles": "Преузми титлове",
  "settings.lifecycleSequenceStepMoveToLibrary": "Премести у библиотеку",
  "settings.lifecycleSequenceStepMoveToRoot": "Премести у коренску фасциклу",
  "settings.notificationEvent.lifecycleRuleNotified":
    "Обавештење правила животног циклуса",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "Задржано: ознака коју ово правило уписује више није дефинисана у Подешавања › Ознаке.",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "Задржано: друго правило би додало ознаку коју ово правило уклања или уклонило ону коју додаје.",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "Задржано: друго правило је недавно супротно изменило праћење овог наслова.",
  "settings.lifecycleExecutionReason.actionsConflict":
    "Задржано: правило је одлучило радње које не могу да се изврше заједно, па ништа није примењено.",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "Задржано: библиотека коју ово премештање наводи више не одговара тачно једној библиотеци.",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "Задржано: библиотека коју ово премештање наводи садржи другу врсту наслова.",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "Задржано: коренска фасцикла коју ово премештање наводи није коренска фасцикла библиотеке наслова.",
  "settings.lifecycleExecutionReason.moveRefused":
    "Задржано: премештање је одбијено или је његов план застарео. Датотеке остају где јесу и премештање се понавља.",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "Није извршено: профил квалитета за који је ово одлучено више није међу профилима наслова. Уклоњен је или искључен.",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "Датотеке сезоне или епизоде не могу да се обришу за додати профил квалитета. Могу да се обришу само датотеке тог профила за цео наслов.",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "План премештања се променио пре него што је могао да почне. Поново се планира при следећем пролазу.",
  "settings.lifecycleExecutionCause.blockedItems":
    "Неким датотекама је потребна одлука пре него што могу да се преместе.",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "Одредиште нема места за ове датотеке.",
  "error.ruleActionRequired":
    "Дефинишите бар једну радњу, као што су unmonitor, delete_files или add_tags, да би ово правило могло нешто да уради.",
  "error.ruleActionHeadFunction":
    "Радња не може да се напише као функција. Напишите је као правило.",
  "error.ruleMixesReportAndRequestHeads":
    "Правило одлучује о захтевима за медије или о пријавама лоших датотека, не о оба. Преместите главе пријава (mark_bad, reject_report) у засебно правило.",
  "error.ruleForeignDataReference":
    "Ово правило чита податке изван свог пакета. Уместо тога користите input.",
  "error.ruleWithTargetNotAllowed":
    'Ово правило не може да замени {{path}} помоћу "with". Његова одлука мора да се заснива на ономе што је Scryer утврдио.',
  "error.ruleHeadDefinedAsFunction":
    "{{path}} има значење за Scryer и не може бити функција. Напишите га као правило.",
  "error.ruleQualityProfileUnknown":
    "Ниједан профил квалитета нема ово име, па правило не може да га примени.",
  "error.ruleQualityProfileAmbiguous":
    "Више профила квалитета има ово име. Преименујте један да би правило наводило један профил.",
  "error.ruleAddedQualityProfileUnknown":
    "Ниједна библиотека на коју се ово правило примењује не додаје профил квалитета са овим именом, па правило не може да га искључи.",
  "error.ruleAddedQualityProfileAmbiguous":
    "Библиотека на коју се ово правило примењује додаје више профила квалитета са овим именом. Преименујте један да би правило наводило један профил.",
  "error.ruleMonitorUnsupported":
    "Ниједна библиотека на коју се ово правило примењује не прихвата овај тип праћења.",
  "error.ruleAudioLanguageUnknown": "Scryer не познаје овај језик звука.",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "Подесите број наслова по покретању. Потребан је овим радњама правила: {{actions}}.",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "Правило не дефинише ниједну радњу, па никада не би могло ништа да уради.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "Библиотека коју ово премештање наводи садржи другу врсту наслова од библиотека правила.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND":
    "Библиотека коју ово премештање наводи не постоји.",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "Коренска фасцикла коју ово премештање наводи није подешена коренска фасцикла библиотеке.",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "Правило овом субјекту није дало ни одлуку ни грешку.",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "Профил квалитета који ово правило поставља не постоји.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "Број наслова по покретању мора бити најмање 1.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "Подесите број наслова по покретању: ово правило може да брише.",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "Друго чување је прво променило ово правило. Ништа није сачувано; поново учитајте правило и покушајте поново.",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "Ово правило је сачувано пре него што су правила декларисала сопствене радње, па се никада не покреће. Замените његов извор да би се поново покретало.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "Да ли је било ко са налогом на повезаном медијском серверу пустио субјекат, повезан са Scryer-ом или не; никога не именује",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Када је било ко са налогом на повезаном медијском серверу последњи пут пустио субјекат",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "true када га је пустио било који налог на укљученом медијском серверу, без обзира на то да ли је налог повезан са Scryer корисником; за сезоне и серије рачуна се било која емитована епизода. Unknown са разлогом audience_not_read док синхронизација у последњих 48 сати не прочита сваки налог на свакој укљученој вези, и са уобичајеним разлозима чињеница гледања кад год су чињенице гледања unknown.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "RFC3339 временска ознака најскорије репродукције било ког налога; absent са разлогом never_watched када га нико није пустио, и unknown са разлогом play_time_missing (episode_play_time_missing за сезоне и серије) када репродукција нема забележено време, или audience_not_read када нису прочитани сви налози",
  "settings.lifecyclePreviewFacts": "Чињенице које је правило прочитало",
  "uiText.tables": "Табеле",
  "uiText.table": "Табела",
  "uiText.rows": "Редови",
  "uiText.restoreWarnings": "Упозорења враћања",
  "uiText.libraryTitle": "Наслов у библиотеци",
  "uiText.sizeGiBOptional": "Величина (GiB, опционо)",
  "uiText.inputsChangedResultIsStale":
    "Улази су промењени; резултат је застарео.",
  "uiText.incompleteScoringPreview": "Непотпун преглед бодовања",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "Овај резултат садржи грешке процене, па не може да утврди пријем преузимања.",
  "uiText.profile": "Профил:",
  "uiText.context": "Контекст:",
  "uiText.tags": "Ознаке:",
  "uiText.evaluationErrors": "Грешке процене",
  "uiText.createAnIntegrationAPIKeyInWeaver":
    "Направите API кључ за интеграцију у Weaver-у:",
  "uiText.openWeaverSecuritySettings":
    "отворите безбедносна подешавања Weaver-а",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "довршите Weaver URL изнад да бисте генерисали везу.",
  "uiText.discoveringProwlarrIndexers": "Откривање Prowlarr индексера…",
  "uiText.sponsor": "Спонзор",
  "uiText.social": "Друштвене мреже",
  "uiText.kbps": "kbps",
  "uiText.forced": "[Принудно]",
  "uiText.default": "[Подразумевано]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "Упарите датотеке са епизодама или филмовима серије за",
  "uiText.openDownloadClientsSettings":
    "Отвори подешавања клијената за преузимање",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "Ово преузимање садржи архиве. Распакујте их пре мапирања медијских датотека.",
  "uiText.extractArchivesPreview": "Распакуј архиве и прегледај",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "Видео датотеке у овом преузимању немају препознату екстензију.",
  "uiText.queueing": "Стављање у ред...",
  "uiText.more": "још",
  "uiText.noSubs": "Без титлова",
  "uiText.mON": "Праћ.",
  "uiText.oAuthApplications": "OAuth апликације",
  "uiText.jellyfinPluginOAuth": "OAuth за Jellyfin додатак",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "Направите самостални OAuth клијент за Jellyfin додатак. За то није потребна веза са Jellyfin медијским сервером нити повезивање налога.",
  "uiText.oAuthClient": "OAuth клијент:",
  "uiText.automaticAccountLinking": "Аутоматско повезивање налога:",
  "uiText.accountLinkingCannotUseThisPublicURL":
    "Повезивање налога не може да користи овај јавни URL:",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "Додатак се и даље пријављује; док се ово не поправи, даје само приступ библиотеци.",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "Више OAuth клијената је регистровано као Jellyfin додатак. Обришите све осим једног пре него што се додатак пријави.",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "Овај клијент нема регистрован URL повратног позива. Уредите га да додате повратни позив додатка.",
  "uiText.publicJellyfinBaseURL": "Јавни основни URL Jellyfin-а",
  "uiText.createJellyfinPluginClient": "Направи клијент Jellyfin додатка",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Усклађивање OAuth клијента Jellyfin додатка је на чекању",
  "uiText.retryClientList": "Поново учитај листу клијената",
  "uiText.managedApplications": "Управљане апликације",
  "uiText.managedByScryer": "Управља Scryer",
  "uiText.customApplications": "Прилагођене апликације",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "Нема регистрованих прилагођених OAuth апликација.",
  "uiText.displayName": "Приказно име",
  "uiText.hTTPSCallbackURLs": "HTTPS URL-ови повратног позива",
  "uiText.oneExactHTTPSURLPerLine": "Један тачан HTTPS URL по реду.",
  "uiText.multiFactorAuthentication": "Вишефакторска потврда идентитета",
  "uiText.local": "· локално",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "Изабрани Emby Connect корисник мора бити локални администратор за подешавање.",
  "uiText.embyConnectUsernameOrEmail":
    "Emby Connect корисничко име или е-пошта",
  "uiText.embyServer": "Emby сервер",
  "uiText.remote": "· удаљено",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "Дозволи корисницима пријаву преко Emby Connect-а",
  "uiText.testConnect": "Тестирај Connect",
  "uiText.defaultPermissions": "Подразумеване дозволе",
  "uiText.allowed": "Дозвољено",
  "uiText.denied": "Одбијено",
  "uiText.aPIKeys": "API кључеви",
  "uiText.copyThisKeyNow": "Копирајте овај кључ сада",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "Ради ваше безбедности, Scryer га више неће приказати.",
  "uiText.copyKey": "Копирај кључ",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "Прављење API кључева је онемогућено тренутном безбедносном политиком.",
  "uiText.loadingAPIKeys": "Учитавање API кључева…",
  "uiText.noAPIKeysYet": "Још нема API кључева.",
  "uiText.expires": "Истиче",
  "uiText.sponsorButton": "Дугме за спонзорство",
  "uiText.showTheSponsorLinkInTheNavigationFooter":
    "Прикажи везу за спонзорство у подножју навигације.",
  "uiText.connectedApps": "Повезане апликације",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "OAuth интеграције овлашћене да приступају Scryer-у у ваше име.",
  "uiText.noConnectedApps": "Нема повезаних апликација.",
  "uiText.authorized": "Овлашћено:",
  "uiText.lastUsed": "Последњи пут коришћено:",
  "uiText.revoke": "Опозови",
  "uiText.linkEmbyAccount": "Повежи Emby налог",
  "uiText.verifyAccountSecurity": "Потврдите безбедност налога",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "Потврдите тренутни фактор пре управљања приступним кључевима, TOTP-ом или кодовима за опоравак.",
  "uiText.tOTPOrRecoveryCode": "TOTP или код за опоравак",
  "uiText.verifyPassword": "Потврди лозинку",
  "uiText.verifyWithPasskey": "Потврди приступним кључем",
  "uiText.verifyCode": "Потврди код",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "Овај налог нема доступан фактор за поновну потврду идентитета. Одјавите се и поново се пријавите, па поново покушајте измену безбедности налога.",
  "uiText.managedByThePackAuthor": "Управља аутор пакета.",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "Да бисте обавестили медијски сервер (нпр. Jellyfin), прво направите",
  "uiText.mediaServerConnection": "везу са медијским сервером",
  "uiText.enterDetailsManually": "Унесите детаље ручно",
  "uiText.bundle": "Пакет",
  "uiText.filesystem": "Систем датотека",
  "uiText.serviceHealth": "Стање услуге",
  "uiText.datastore": "Складиште података",
  "uiText.migration": "Миграција",
  "uiText.indexerStatsLast24h": "Статистика индексера (последња 24 ч)",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "Бројеви обухватају захтеве које Scryer шаље. Бројеви за подређене Prowlarr индексере не обухватају захтеве које Prowlarr прави интерно.",
  "uiText.lastQuery": "Последњи упит:",
  "uiText.observedCallsToday": "Забележени позиви данас:",
  "uiText.since": "(од",
  "uiText.observedSince": "Бележи се од",
  "uiText.searchRuns": "Покретања претраге:",
  "uiText.failed": "неуспело)",
  "uiText.providerAPIUsage": "Коришћење API-ја добављача:",
  "uiText.providerGrabUsage": "Коришћење узимања код добављача:",
  "uiText.noIndexerActivityInTheLast24Hours":
    "Нема активности индексера у последња 24 сата.",
  "uiText.eventsLoaded": "учитаних догађаја",
  "uiText.movie": "филм",
  "uiText.wantedItem": "Тражена ставка",
  "uiText.confirmItSYou": "Потврдите да сте то ви",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "Довршите један од регистрованих фактора потврде идентитета да бисте завршили пријаву.",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead":
    "Користите аутентификатор или код за опоравак",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "Не можете да користите приступни кључ? Обратите се администратору да опорави ваш налог.",
  "uiText.backToSignIn": "Назад на пријаву",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "Заштитите налог приступним кључем или апликацијом за аутентификацију.",
  "uiText.createAPasskey": "Направи приступни кључ",
  "uiText.useAnAuthenticatorAppInstead":
    "Користите апликацију за аутентификацију",
  "uiText.keepMeSignedIn": "Задржи ме пријављеним",
  "uiText.signInWithEmby": "Пријави се преко Emby-ја",
  "uiText.completingAuthorization": "Довршавање ауторизације…",
  "uiText.scopes": "Опсези",
  "uiText.libraryAccess": "Приступ библиотеци",
  "uiText.jellyfinAccountLinking": "Повезивање Jellyfin налога",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "Повезивање налога није одобрено: нема одговарајуће Jellyfin везе.",
  "uiText.retryValidation": "Поново покрени проверу",
  "uiText.deny": "Одбиј",
  "uiText.isReadyToApply": "је спремна за примену.",
  "uiText.installedRulePacks": "Инсталирани пакети правила",
  "uiText.pack": "Пакет",
  "uiText.lastUpdated": "Последње ажурирање",
  "uiText.autoUpdate": "Аутоматско ажурирање",
  "uiText.available": "доступно",
  "uiText.updateFailed": "Ажурирање није успело",
  "uiText.check": "Провери",
  "uiText.removedUpstream": "Уклоњено у извору",
  "uiText.serviceIsRestarting": "Услуга се поново покреће…",
  "uiText.noArt": "Нема слике",
  "uiText.loadingView": "Учитавање приказа…",
  "uiText.loadingLibrary": "Учитавање библиотеке...",
  "uiText.checkingYourTitlesAndLibrarySetup":
    "Провера ваших наслова и подешавања библиотеке.",
  "uiText.currentDownload": "Тренутно преузимање:",
  "uiText.state": "Стање:",
  "uiText.pageNotFound": "Страница није пронађена",
  "uiText.thePageYouRequestedDoesNotExist":
    "Страница коју сте тражили не постоји.",
  "uiText.goToHome": "Иди на почетну",
  "uiText.liveServiceOutput": "Излаз услуге уживо",
  "uiText.buffered": "у баферу",
  "uiText.line": "Ред",
  "uiText.shown": "приказано ·",
  "uiText.matching": "подудара се",
  "uiText.noLogsAvailableYet": "Још нема доступних дневника.",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "Овај стари текстуални ред дневника нема JSON садржај догађаја.",
  "uiText.aPIExplorerIsUnavailable": "API истраживач није доступан.",
  "uiText.home": "Почетна",
  "uiText.managedTRaSHGuides": "Управљани TRaSH Guides",
  "uiText.scoreOnlyLocalePackFor": "пакет локалитета само за бодовање за",
  "routeError.notFoundDetail":
    "Страница коју тражите не постоји или је премештена.",
  "routeError.requestFailed": "Захтев није успео",
  "routeError.serverStatus": "Сервер је вратио грешку ({{status}}).",
  "routeError.somethingWrong": "Нешто је пошло наопако",
  "routeError.unexpected": "Неочекивана грешка",
  "routeError.unknownDetail":
    "Дошло је до непознате грешке при учитавању ове странице.",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "Само преглед бодовања. Ово не чува правило, не прима преузимање и не прави историју.",
  "rules.previewDraftSafety":
    "Само преглед бодовања. Ово не чува нацрт, не прима преузимање и не прави историју.",
  "uiAttr.18_and_over": "18 и више",
  "uiAttr.My_Indexer": "Мој индексер",
  "uiAttr.Select_provider": "Изаберите добављача",
  "uiAttr.My_Download_Client": "Мој клијент за преузимање",
  "uiAttr.Social_links": "Везе ка друштвеним мрежама",
  "uiAttr.Cancel_import": "Откажи увоз",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "Ово зауставља увоз у реду или у току. Изворне датотеке се чувају, а уклања се само привремени излаз увоза.",
  "uiAttr.Calendar_monitoring_filter": "Филтер праћења календара",
  "uiAttr.Calendar_media_types": "Врсте медија у календару",
  "uiAttr.Refresh_requests": "Освежи захтеве",
  "uiAttr.Request_filters": "Филтери захтева",
  "uiAttr.Level": "Ниво",
  "uiAttr.Filter_log_text": "Филтрирајте текст дневника...",
  "uiAttr.App": "Апликација",
  "uiAttr.Replace_in_progress_download": "Заменити преузимање у току?",
  "uiAttr.API_explorer": "API истраживач",
  "uiAttr.Search_movies_shows_and_anime": "Претражите филмове, серије и аниме",
  "uiAttr.Library_title": "Наслов у библиотеци",
  "uiAttr.Episode": "Епизода",
  "uiAttr.Unknown": "Непознато",
  "uiAttr.New_API_key": "Нови API кључ",
  "uiAttr.e_g_Home_automation": "нпр. Кућна аутоматизација",
  "uiAttr.Expires": "Истиче",
  "uiAttr.Revoke_API_key": "Опозвати API кључ?",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL":
    "Копирај URL повратног позива Jellyfin додатка",
  "uiAttr.Example_integration": "Пример интеграције",
  "uiAttr.Enabled": "Укључено",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "Искључивање одмах опозива сва постојећа одобрења и токене за ову апликацију.",
  "uiAttr.Delete_OAuth_application": "Обрисати OAuth апликацију?",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "Брисање ове апликације одмах опозива њена постојећа OAuth одобрења и токене. Ово не може да се поништи.",
  "uiAttr.Copy_OAuth_client_ID": "Копирај OAuth ID клијента",
  "uiAttr.Current_password": "Тренутна лозинка",
  "uiAttr.TOTP_or_recovery_code": "TOTP или код за опоравак",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "Ограничи API кључеве на кориснике са системским подешавањима",
  "uiAttr.Require_MFA_for_Emby_login": "Захтевај MFA за Emby пријаву",
  "uiAttr.Show_Sponsor_button": "Прикажи дугме за спонзорство",
  "uiAttr.Permissions": "Дозволе",
  "uiAttr.Block_releases_over_100_GiB": "Блокирај издања већа од 100 GiB",
  "uiAttr.My_Webhook": "Мој webhook",
  "uiAttr.Installed_rule_packs": "Инсталирани пакети правила",
  "uiAttr.Apply_rule_pack_update": "Примени ажурирање пакета правила",
  "uiAttr.Uninstall_rule_pack": "Деинсталирај пакет правила",
  "uiAttr.Select_a_server": "Изаберите сервер",
  "uiAttr.Preparing_authorization": "Припрема ауторизације",
  "uiAttr.Granted_scopes": "Одобрени опсези",
  "uiAttr.Authenticator_or_recovery_code": "Аутентификатор или код за опоравак",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "Унесите код из апликације за аутентификацију или код за опоравак.",
  "catalog.summary.movie": "{{formattedCount}} наслов",
  "catalog.summary.movies": "Наслови: {{formattedCount}}",
  "catalog.summary.series": "Серије: {{formattedCount}}",
  "catalog.summary.anime": "Аниме: {{formattedCount}}",
  "requests.queueTitle": "Ред захтева",
  "requests.type.label": "Тип захтева",
  "requests.type.all": "Сви типови",
  "requests.type.title": "Захтеви за наслове",
  "requests.type.reports": "Пријаве лоших медија",
  "requests.type.report": "Пријава лошег медија",
  "requests.loadOlderReports": "Учитај старије пријаве",
  "requests.noMatchingQueueItems":
    "Ниједна ставка реда не одговара овим филтерима.",
  "requests.myTitle": "Моји захтеви",
  "requests.status.dismissed": "Одбачено",
  "label.movie": "Филм",
  "label.all": "Све",
  "calendar.locale": "sr",
  "calendar.today": "Данас",
  "calendar.month": "Месец",
  "calendar.week": "Недеља",
  "calendar.type.anime": "Аниме",
  "calendar.type.movie": "Филм",
  "calendar.type.series": "Серија",
  "calendar.seasonEpisode": "Сезона {{season}}, епизода {{episode}}",
  "calendar.episode": "Епизода {{episode}}",
  "calendar.library": "Библиотека: {{library}}",
  "calendar.typeLabel": "Тип: {{type}}",
  "calendar.notMonitored": "(Није праћено)",
  "calendar.dateAtTime": "{{date}} у {{time}}",
  "oauth.ui.OAuth_application_updated": "OAuth апликација је ажурирана.",
  "oauth.ui.OAuth_application_created": "OAuth апликација је направљена.",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "Унесите важећи јавни HTTPS основни URL Jellyfin-а.",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "Више прилагођених OAuth клијената користи баш овај Jellyfin повратни позив. Уклоните дупликате пре наставка.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "OAuth клијент Jellyfin додатка је већ подешен.",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "Исход прављења није сигуран. OAuth апликације се поново учитавају пре него што се дозволи ново прављење.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "OAuth клијент Jellyfin додатка је направљен.",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "OAuth апликација је обрисана, а њена одобрења опозвана.",
  "oauth.ui.reconciling_the_created_client": "усклађивање направљеног клијента",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "двосмислено: више прилагођених клијената користи баш овај повратни позив; уклоните дупликате пре наставка",
  "oauth.ui.not_configured_for_this_callback":
    "није подешено за овај повратни позив",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "двосмислено: више одговарајућих Jellyfin веза одговара овом јавном URL-у",
  "oauth.ui.connection_status_unavailable": "статус везе није доступан",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "унесите јавни HTTPS URL да проверите повезаност везе",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "захтева тачно једну укључену Jellyfin везу са повезивањем, API кључем и баш овим јавним URL-ом",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "Унесите јавни HTTPS URL да бисте извели тачан повратни позив.",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "Користи уграђену изворну политику повратног позива Scryer-а.",
  "oauth.ui.Register_an_application": "Региструј апликацију",
  "oauth.ui.Save_application": "Сачувај апликацију",
  "oauth.ui.Create_application": "Направи апликацију",
  "oauth.ui.Delete_application": "Обриши апликацију",
  "rules.template.freeleech-bonus.title": "Појачај freeleech издања",
  "rules.template.freeleech-bonus.description":
    "Додај 500 бодова freeleech издањима са Torznab индексера",
  "rules.template.halfleech-bonus.title": "Појачај half-leech издања",
  "rules.template.halfleech-bonus.description":
    "Додај 200 бодова half-leech издањима (50% преузимања)",
  "rules.template.well-seeded-bonus.title":
    "Предност торентима са много донора",
  "rules.template.well-seeded-bonus.description":
    "Појачај издања са 10+ донора, казни она са мање од 3. Бројеви су они које је индексер навео када је издање пронађено или узето",
  "rules.template.block-exe-torrents.title": "Без .exe торената",
  "rules.template.block-exe-torrents.description":
    "Снажно казни торенте чији наслов наводи екстензију извршне датотеке",
  "rules.template.prefer-web-dl.title": "Предност WEB-DL у односу на WEBRip",
  "rules.template.prefer-web-dl.description":
    "Појачај издања са WEB-DL извором за 100 бодова",
  "rules.template.prefer-hevc.title": "Предност HEVC-у",
  "rules.template.prefer-hevc.description":
    "Појачај HEVC издања за 100 бодова и казни x264 у 4K за 200",
  "rules.template.size-limits.title":
    "Предност компактним издањима, казна за превелика",
  "rules.template.size-limits.description":
    "Појачај издања мања од 5 GiB; примени -10000 изнад 100 GiB",
  "rules.template.prefer-atmos-audio.title": "Предност Atmos звуку",
  "rules.template.prefer-atmos-audio.description":
    "Додај мали бонус за Atmos издања и благу казну када Atmos недостаје",
  "rules.template.release-group-scores.title": "Предност групама издања",
  "rules.template.release-group-scores.description":
    "Појачај издања група које наведете; користите негативне бодове да их уместо тога казните",
  "rules.template.block-old-releases.title": "Казни издања старија од 1 године",
  "rules.template.block-old-releases.description":
    "Снажно казни издања која су била старија од 365 дана када су пронађена или узета. Старост се замрзава при узимању, па датотека никада не застарева стајањем у библиотеци. Издање чија старост није позната не кажњава се",
  "rules.template.block-obfuscated-retagged.title":
    "Казни замаскирана или преозначена издања",
  "rules.template.block-obfuscated-retagged.description":
    "Снажно казни издања са нормализованим знацима маскирања или преозначавања",
  "rules.template.block-hardcoded-subs.title": "Казни уграђене титлове",
  "rules.template.block-hardcoded-subs.description":
    "Снажно казни издања са уграђеним (утиснутим) титловима",
  "rules.category.All": "Све",
  "rules.category.Torrent": "Торент",
  "rules.category.Quality": "Квалитет",
  "rules.category.Size": "Величина",
  "rules.category.Audio": "Звук",
  "rules.category.Groups": "Групе",
  "rules.category.Penalties": "Казне",
  "jobs.builtin.LibraryScanMovies.name": "Скенирање библиотеке: филмови",
  "jobs.builtin.LibraryScanMovies.description":
    "Скенира библиотеку филмова и увози недостајуће датотеке филмова.",
  "jobs.builtin.LibraryScanSeries.name": "Скенирање библиотеке: серије",
  "jobs.builtin.LibraryScanSeries.description":
    "Скенира библиотеку серија и усклађује датотеке епизода.",
  "jobs.builtin.LibraryScanAnime.name": "Скенирање библиотеке: аниме",
  "jobs.builtin.LibraryScanAnime.description":
    "Скенира библиотеку анимеа и усклађује датотеке епизода.",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "Позадинско освежавање библиотеке: филмови",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "Лагано освежавање библиотеке филмова за новооткривене фасцикле или датотеке.",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "Позадинско освежавање библиотеке: серије",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "Лагано освежавање серија које открива нове фасцикле и додате датотеке.",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name":
    "Позадинско освежавање библиотеке: аниме",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "Лагано освежавање анимеа које открива нове фасцикле и додате датотеке.",
  "jobs.builtin.ProwlarrSync.name": "Prowlarr синхронизација",
  "jobs.builtin.ProwlarrSync.description":
    "Синхронизује укључене управљане Prowlarr родитеље и усклађује подређене индексере.",
  "jobs.builtin.RssSync.name": "RSS синхронизација",
  "jobs.builtin.RssSync.description":
    "Преузима RSS фидове са укључених индексера и процењује нова издања.",
  "jobs.builtin.SubtitleSearch.name": "Претрага титлова",
  "jobs.builtin.SubtitleSearch.description":
    "Тражи недостајуће титлове за праћене медије.",
  "jobs.builtin.PluginRegistryRefresh.name": "Освежавање каталога додатака",
  "jobs.builtin.PluginRegistryRefresh.description":
    "Освежава метаподатке каталога инсталираних додатака.",
  "jobs.builtin.Housekeeping.name": "Одржавање",
  "jobs.builtin.Housekeeping.description":
    "Чисти застареле записе и уклања истекле артефакте.",
  "jobs.builtin.HealthChecks.name": "Провере стања",
  "jobs.builtin.HealthChecks.description":
    "Покреће подешене провере стања система.",
  "jobs.builtin.AutoBackup.name": "Аутоматска резервна копија",
  "jobs.builtin.AutoBackup.description":
    "Прави дневни снимак резервне копије и задржава најновије успешне аутоматске резервне копије.",
  "jobs.builtin.PendingReleaseProcessing.name": "Обрада издања на чекању",
  "jobs.builtin.PendingReleaseProcessing.description":
    "Посао ради компатибилности; издања на чекању се поново процењују током RSS синхронизације.",
  "jobs.builtin.StagedNzbPrune.name": "Чишћење припремљених NZB-ова",
  "jobs.builtin.StagedNzbPrune.description":
    "Уклања истекле припремљене NZB артефакте.",
  "jobs.builtin.FullHashBackfill.name": "Допуна пуних хешева",
  "jobs.builtin.FullHashBackfill.description":
    "Полако рачуна недостајуће хешеве садржаја целих датотека да би откривање дупликата и провера премештања имали шта да пореде.",
  "jobs.builtin.DiscoverySync.name": "Синхронизација открића",
  "jobs.builtin.DiscoverySync.description":
    "Процењује свежину локалног откривања и освежава SMG снимке откривања.",
  "jobs.builtin.ArtworkEncoding.name": "Кодирање слика",
  "jobs.builtin.ArtworkEncoding.description":
    "Кодира слике на чекању током ноћи; Покрени сада заобилази ноћни прозор.",
  "jobs.builtin.TitleImageCacheRefresh.name": "Освежавање кеша слика наслова",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "Освежава удаљене URL-ове слика са SMG-а и поново прави локално обрађене слике наслова.",
  "jobs.builtin.TitleDeletion.name": "Брисање наслова",
  "jobs.builtin.TitleDeletion.description":
    "Брише изабране наслове из каталога.",
  "jobs.builtin.LibraryDeletion.name": "Брисање библиотеке",
  "jobs.builtin.LibraryDeletion.description":
    "Брише библиотеку и уклања њене наслове из каталога, а датотеке оставља на диску.",
  "jobs.builtin.TitleRename.name": "Преименовање наслова",
  "jobs.builtin.TitleRename.description":
    "Преименује датотеке изабраних наслова.",
  "jobs.builtin.MediaFileRescore.name": "Освежавање бодова датотека",
  "jobs.builtin.MediaFileRescore.description":
    "Процењује изабране датотеке по тренутним правилима бодовања.",
  "jobs.builtin.MediaFileDeletion.name": "Брисање медијске датотеке",
  "jobs.builtin.MediaFileDeletion.description":
    "Брише медијску датотеку са диска и из каталога.",
  "jobs.builtin.RecycleBinRestore.name": "Враћање из корпе за отпатке",
  "jobs.builtin.RecycleBinRestore.description":
    "Враћа датотеку из корпе у њену библиотеку.",
  "jobs.builtin.RecycleBinPurge.name": "Пражњење корпе за отпатке",
  "jobs.builtin.RecycleBinPurge.description":
    "Трајно брише изабране датотеке из корпе.",
  "jobs.builtin.AcquisitionSearch.name": "Претрага за прибављање",
  "jobs.builtin.AcquisitionSearch.description":
    "Интерактивна претрага за прибављање над изабраним опсезима тражених ставки и надоградњи.",
  "jobs.builtin.ReleaseGrab.name": "Узимање издања",
  "jobs.builtin.ReleaseGrab.description":
    "У позадини предаје једно издање које је изабрао администратор клијенту за преузимање.",
  "jobs.builtin.ApplicationUpgrade.name": "Надоградња апликације",
  "jobs.builtin.ApplicationUpgrade.description":
    "Преузима, проверава и примењује потписану надоградњу апликације.",
  "jobs.builtin.LifecycleRuleEvaluation.name":
    "Процена правила животног циклуса",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "Покреће и окончава рокове задржавања захтева по распореду. Свако правило животног циклуса се процењује по сопственом распореду; покретање овога сада процењује свако укључено правило и никада не извршава радњу.",
  "jobs.builtin.MediaServerSignalSync.name":
    "Синхронизација сигнала медијских сервера",
  "jobs.builtin.MediaServerSignalSync.description":
    "Чита стање пуштања за проверене повезане налоге на укљученим везама медијских сервера и чува га као нормализоване сигнале гледања.",
  "jobs.builtin.ListSync.name": "Синхронизација листа",
  "jobs.builtin.ListSync.description":
    "Чита доспеле претплате на листе, па додаје, тражи или бележи њихове наслове према подешавањима сваке листе.",
  "jobs.builtin.LocationOperation.name": "Операција локације",
  "jobs.builtin.LocationOperation.description":
    "Премешта садржај наслова и смештај у каталогу између коренских фасцикли или библиотека.",
  "jobs.builtin.ExternalRuleImport.name": "Увоз спољних правила",
  "jobs.builtin.ExternalRuleImport.description":
    "Увози Sonarr или Radarr прилагођене формате, или Maintainerr групе правила, као искључена правила.",
  "jobs.builtin.DownloadImport.name": "Увоз преузимања",
  "jobs.builtin.DownloadImport.description":
    "Увози завршено преузимање у његову библиотеку.",
  "jobs.builtin.ManualImport.name": "Ручни увоз",
  "jobs.builtin.ManualImport.description":
    "Увози датотеке изабране у Ручном увозу.",
  "jobs.builtin.WantedWalk.name": "Обилазак тражених ставки",
  "jobs.builtin.WantedWalk.description":
    "Претражује индексере за тражене ставке које су на реду.",
  "jobs.builtin.PosterOverlayReconcile.name": "Пролаз преклопа постера",
  "jobs.builtin.PosterOverlayReconcile.description":
    "Сигурносна провера. Ажурира сваки преклоп постера према његовом наслову и библиотеци.",
  "jobs.builtin.MediaServerPlaybackReconcile.name":
    "Усклађивање репродукције медијских сервера",
  "jobs.builtin.MediaServerPlaybackReconcile.description":
    "Упарује наслове и епизоде из библиотеке са њиховим ставкама на сваком медијском серверу.",
  "jobs.builtin.TitleHydration.name": "Освежавање метаподатака наслова",
  "jobs.builtin.TitleHydration.description":
    "Преузима метаподатке за наслове којима је то на реду.",
  "jobs.builtin.BackupRestore.name": "Враћање резервне копије",
  "jobs.builtin.BackupRestore.description":
    "Проверава отпремљену резервну копију или је припрема да замени податке ове инстанце при следећем поновном покретању.",
  "jobs.builtin.InteractiveReleaseSearch.name": "Интерактивна претрага",
  "jobs.builtin.InteractiveReleaseSearch.description":
    "Претражује индексере за издања једног наслова или за укуцани упит.",
  "jobs.builtin.ExternalImportWarmup.name": "Читање извора увоза",
  "jobs.builtin.ExternalImportWarmup.description":
    "Чита наслове и подешавања из Sonarr-а, Radarr-а или Prowlarr-а пре увоза.",
  "jobs.builtin.Transcode.name": "Транскодирање",
  "jobs.builtin.Transcode.description":
    "Поново кодира једну медијску датотеку профилом транскодирања.",
  "jobs.builtin.CustomJob.name": "Прилагођени посао",
  "jobs.builtin.CustomJob.description":
    "Покреће кориснички дефинисану скрипту по сопственом распореду.",
  "jobs.builtinText.Manual_only": "Само ручно",
  "jobs.builtinText.Every_2_hours": "Свака 2 сата",
  "jobs.builtinText.Every_6_hours": "Сваких 6 сати",
  "jobs.builtinText.Every_8_hours": "Сваких 8 сати",
  "jobs.builtinText.Every_12_hours": "Сваких 12 сати",
  "jobs.builtinText.Every_24_hours": "Свака 24 сата",
  "jobs.builtinText.Every_15_minutes": "Сваких 15 минута",
  "jobs.builtinText.Every_hour": "Сваког сата",
  "jobs.builtinText.Daily_at_configured_local_time":
    "Дневно у подешено локално време",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "Динамичка процена открића уз дневну резервну проверу",
  "jobs.builtinText.Every_30_minutes_02_00_06_00_host_local_time":
    "Сваких 30 минута, 02:00–06:00 по локалном времену хоста",
  "jobs.builtinText.Re_evaluated_during_RSS_sync":
    "Поново се процењује током RSS синхронизације",
  "jobs.builtinText.Scheduler_paced_per_indexer_15_minute_target":
    "Темпо распоређивача по индексеру (циљ 15 минута)",
  "jobs.builtinText.Based_on_subtitle_settings_interval":
    "Према интервалу у подешавањима титлова",
  "jobs.builtinText.Based_on_overlay_sync_settings_03_00_09_00_host_local_time":
    "Према подешавањима синхронизације преклопа, 03:00–09:00 по локалном времену хоста",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "Кодира слике на чекању. Покрени сада заобилази ноћни прозор. Чека слике за кодирање.",
  "providerConfig.Known_provider": "Познати добављач",
  "providerConfig.Base_URL": "Основни URL",
  "providerConfig.API_Key": "API кључ",
  "providerConfig.API_key": "API кључ",
  "providerConfig.API_Path": "API путања",
  "providerConfig.API_path": "API путања",
  "providerConfig.Host": "Хост",
  "providerConfig.Hostname": "Име хоста",
  "providerConfig.Port": "Порт",
  "providerConfig.Username": "Корисничко име",
  "providerConfig.Password": "Лозинка",
  "providerConfig.Category": "Категорија",
  "providerConfig.Categories": "Категорије",
  "providerConfig.Tags": "Ознаке",
  "providerConfig.Priority": "Приоритет",
  "providerConfig.Default": "Подразумевано",
  "providerConfig.Custom": "Прилагођено",
  "providerConfig.None": "Ништа",
  "providerConfig.Timeout": "Временско ограничење",
  "providerConfig.Request_timeout": "Временско ограничење захтева",
  "providerConfig.Use_SSL": "Користи SSL",
  "providerConfig.Verify_SSL": "Провери SSL",
  "providerConfig.Verify_SSL_certificate": "Провери SSL сертификат",
  "providerConfig.URL_Base": "Основа URL-а",
  "providerConfig.URL_base": "Основа URL-а",
  "providerConfig.URL_Path": "Путања URL-а",
  "providerConfig.Download_directory": "Фасцикла за преузимање",
  "providerConfig.Completed_directory": "Фасцикла за завршена преузимања",
  "providerConfig.Polling_interval": "Интервал провере",
  "providerConfig.Rate_limit": "Ограничење брзине",
  "providerConfig.Search_limit": "Ограничење претраге",
  "providerConfig.Page_size": "Величина странице",
  "providerConfig.Proxy": "Прокси",
  "providerConfig.Enable_RSS": "Укључи RSS",
  "providerConfig.Enable_search": "Укључи претрагу",
  "providerConfig.Seed_ratio": "Однос донирања",
  "providerConfig.Seed_time": "Време донирања",
  "providerConfig.Minimum_seeders": "Најмање донора",
  "providerConfig.about": "О: {{label}}",
  "providerConfig.browse": "Прегледај: {{label}}",
  "providerConfig.select": "Изабери: {{label}}",
  "jobs.artworkWindow":
    "Дневно {{start}}–{{end}} по локалном времену хоста; сада на хосту {{clock}}",
  "uiAttr.Replace_download": "Замени преузимање",
  "uiAttr.Keep_current": "Задржи тренутно",
  "uiAttr.Revoke_key": "Опозови кључ",
  "uiAttr.Cancel": "Откажи",
  "uiAttr.All": "Све",
  "uiAttr.Global": "Глобално",
  "uiAttr.Apply_update": "Примени ажурирање",
  "uiAttr.Uninstall": "Деинсталирај",
  "uiAttr.Back": "Назад",
  "permissions.MANAGE_USERS": "Управљање корисницима",
  "permissions.MANAGE_PERMISSIONS": "Управљање дозволама",
  "permissions.MANAGE_SYSTEM_SETTINGS": "Управљање системским подешавањима",
  "permissions.MANAGE_CATALOG_SETTINGS": "Управљање подешавањима каталога",
  "permissions.MANAGE_LISTS": "Управљање листама",
  "permissions.VIEW": "Преглед",
  "permissions.MANAGE_TITLES": "Управљање насловима",
  "permissions.RESOLVE_IMPORTS": "Решавање увоза",
  "permissions.MANAGE_LIBRARY": "Управљање библиотеком",
  "permissions.REQUEST": "Захтеви",
  "permissions.AUTO_APPROVE_REQUESTS": "Аутоматско одобравање захтева",
  "permissions.MANAGE_SUBTITLES": "Управљање титловима",
  "permissions.selectAll": "Изабери све",
  "permissions.unselectAll": "Поништи избор свега",
  "permissions.facet.MOVIE": "Филм",
  "permissions.facet.SERIES": "Серија",
  "permissions.facet.ANIME": "Аниме",
  "apiKeys.ui.Revoked": "Опозван",
  "apiKeys.ui.Expired": "Истекао",
  "apiKeys.ui.Policy_disabled": "Онемогућено политиком",
  "apiKeys.ui.Active": "Активан",
  "apiKeys.ui.Enter_a_name_for_this_API_key": "Унесите име за овај API кључ.",
  "apiKeys.ui.API_key_copied": "API кључ је копиран",
  "apiKeys.ui.Copy_API_key": "Копирај API кључ",
  "apiKeys.ui.30_days": "30 дана",
  "apiKeys.ui.90_days": "90 дана",
  "apiKeys.ui.1_year": "1 година",
  "apiKeys.ui.Never": "Никада",
  "apiKeys.ui.Creating": "Прављење…",
  "apiKeys.ui.Create_API_key": "Направи API кључ",
  "apiKeys.ui.Revoking": "Опозивање…",
  "apiKeys.ui.Revoke": "Опозови",
  "jobs.artworkWait.nightly":
    "Кодира слике на чекању. Покрени сада заобилази ноћни прозор. Чека ноћни прозор.",
  "jobs.artworkWait.scan":
    "Кодира слике на чекању. Покрени сада заобилази ноћни прозор. Чека скенирања библиотеке.",
  "auth.mfaVerify": "Потврди",
  "auth.mfaVerifying": "Потврђивање",
  "oauth.authorizeClient": "Овласти {{name}}",
  "oauth.authorizeIntegration": "Овласти интеграцију",
  "oauth.ui.ready": "спремно",
  "oauth.ui.exactCallback": "Тачан повратни позив: {{url}}",
  "oauth.ui.editApplication": "Уреди {{name}}",
  "apiKeys.ui.Action": "Радња",
  "apiKeys.ui.Managed": "Управљано",
  "apiKeys.ui.Actor": "Актер",
  "apiKeys.ui.Created": "Направљено",
  "apiKeys.ui.Last_used": "Последњи пут коришћено",
  "apiKeys.ui.revokeDescription":
    "„{{label}}“ ће одмах престати да ради. Ово не може да се поништи.",
  "routeError.serverStatusText":
    "Сервер је вратио грешку ({{status}} {{statusText}}).",
  "routeError.technicalDetails": "Технички детаљи",
  "routeError.retry": "Покушај поново",
  "mediaFile.bitDepthValue": "{{depth}}-битно",
  "qualityProfile.decisionOrder": "Редослед одлучивања",
  "qualityProfile.decisionOrderInfo":
    "Када два издања прођу овај профил, Scryer проверава ове кораке одозго. Одлучује први корак који их разликује. Бодови увек одлучују последњи.",
  "qualityProfile.decisionGateQualityTier": "Ниво квалитета",
  "qualityProfile.decisionGateQualityTierDescription":
    "Побеђује издање из нивоа који је више рангиран у преференцији квалитета овог профила.",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "У истом нивоу и истој групи издања побеђује новији PROPER или REPACK.",
  "qualityProfile.decisionGatePreferredLanguage": "Пожељни језик",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "Побеђује издање чији је звук више рангиран међу пожељним језицима звука библиотеке.",
  "qualityProfile.decisionGateOptionalLanguages": "Опциони језици",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "Побеђује издање које садржи више опционих језика звука библиотеке.",
  "qualityProfile.decisionGateUnknown": "Непрепознат корак ({{value}})",
  "qualityProfile.decisionGateUnknownDescription":
    "Ова верзија веб апликације не препознаје овај корак. Остаје где јесте.",
  "qualityProfile.decisionGateScore": "Бодови",
  "qualityProfile.decisionGateScoreDescription":
    "Побеђују виши бодови. Бодови су увек последњи корак.",
  "qualityProfile.decisionScoreLocked": "Увек последње",
  "qualityProfile.decisionStepRemove":
    "Уклони {{value}} из редоследа одлучивања",
  "qualityProfile.decisionStepAdd": "Додај {{value}} у редослед одлучивања",
  "qualityProfile.decisionAvailableSteps": "Кораци који се не користе",
  "qualityProfile.decisionAllStepsInUse": "Сви кораци се користе.",
  "qualityProfile.decisionWarningTierAbsent":
    "Без корака нивоа квалитета, издање нижег нивоа може да замени датотеку вишег нивоа, а гранични ниво се не примењује. Само гранични бодови заустављају тражење надоградњи; ако ни њих нема, профил је задовољен чим има датотеку.",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "Корак језика долази пре нивоа квалитета, па издање нижег нивоа на пожељном језику може да замени датотеку вишег нивоа.",
  "qualityProfile.decisionNoteRevisionAbsent":
    "Без корака PROPER/REPACK, PROPER и REPACK издања не добијају аутоматску предност. Правила бодовања и даље могу да их награде.",
  "qualityProfile.decisionNoteLanguageGates":
    "Кораци језика имају ефекат само када библиотека има подешене пожељне или опционе језике звука.",
  "qualityProfile.cutoffTierNotApplicable":
    "Не примењује се без корака нивоа квалитета у редоследу одлучивања.",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "Сваки корак може да се појави само једном у редоследу одлучивања профила квалитета.",
  "qualityProfile.decidedBy": "Одлучио: {{step}}",
  "qualityProfile.cutoffScore": "Гранични бодови",
  "qualityProfile.cutoffScoreInfo":
    "Када датотека на диску достигне ове бодове, профил престаје да тражи надоградње. Оставите празно ако нема граничних бодова.",
  "qualityProfile.cutoffScorePlaceholder": "Без граничних бодова",
  "qualityProfile.decisionStepDrag": "Превуците да преуредите {{value}}",
  "qualityProfile.decisionStepMoveUp": "Помери {{value}} горе",
  "qualityProfile.decisionStepMoveDown": "Помери {{value}} доле",
  "ruleOutput.lifecycle.add_tags": "Додај ознаке",
  "ruleOutput.lifecycle.remove_tags": "Уклони ознаке",
  "ruleOutput.lifecycle.set_quality_profile": "Промени профил квалитета",
  "ruleOutput.lifecycle.monitor": "Прати",
  "ruleOutput.lifecycle.search": "Претражи",
  "ruleOutput.lifecycle.fetch_subtitles": "Преузми титлове",
  "ruleOutput.lifecycle.move_to_library": "Премести у библиотеку",
  "ruleOutput.lifecycle.move_to_root": "Премести у коренску фасциклу",
  "ruleOutput.lifecycle.unmonitor": "Престани праћење",
  "ruleOutput.lifecycle.delete_files": "Обриши датотеке",
  "ruleOutput.lifecycle.delete_title": "Обриши наслов и датотеке",
  "ruleOutput.lifecycle.notify": "Обавести",
  "ruleOutput.lifecycle.monitor_season": "Прати сезону",
  "ruleOutput.lifecycle.fetch_season_subtitles": "Преузми титлове сезоне",
  "ruleOutput.lifecycle.unmonitor_season": "Престани праћење сезоне",
  "ruleOutput.lifecycle.delete_season_files": "Обриши датотеке сезоне",
  "ruleOutput.lifecycle.notify_season": "Обавести о сезони",
  "ruleOutput.lifecycle.monitor_episode": "Прати епизоду",
  "ruleOutput.lifecycle.fetch_episode_subtitles": "Преузми титлове епизоде",
  "ruleOutput.lifecycle.unmonitor_episode": "Престани праћење епизоде",
  "ruleOutput.lifecycle.delete_episode_files": "Обриши датотеке епизоде",
  "ruleOutput.lifecycle.notify_episode": "Обавести о епизоди",
  "ruleOutput.lifecycle.transcode": "Транскодирај",
  "ruleOutput.lifecycle.transcode.keep": "Задржи оригинал",
  "ruleOutput.lifecycle.transcode.replace": "Замени оригинал",
  "ruleOutput.lifecycle.transcode_keep":
    "Транскодирај, уз задржавање оригинала",
  "ruleOutput.lifecycle.transcode_replace": "Транскодирај, уз замену оригинала",
  "ruleOutput.lifecycle.transcode_season_keep":
    "Транскодирај сезону, уз задржавање оригинала",
  "ruleOutput.lifecycle.transcode_season_replace":
    "Транскодирај сезону, уз замену оригинала",
  "ruleOutput.lifecycle.transcode_episode_keep":
    "Транскодирај епизоду, уз задржавање оригинала",
  "ruleOutput.lifecycle.transcode_episode_replace":
    "Транскодирај епизоду, уз замену оригинала",
  "ruleSubject.lifecycle.title": "Наслов",
  "ruleSubject.lifecycle.season": "Сезона",
  "ruleSubject.lifecycle.episode": "Епизода",
  "ruleOutput.lifecycle.notify.placeholder": "Текст обавештења",
  "ruleOutput.request.approve": "Одобри",
  "ruleOutput.request.deny": "Одбиј",
  "ruleOutput.request.manual": "Задржи за преглед",
  "ruleOutput.request.set_quality_profile": "Профил квалитета",
  "ruleOutput.request.set_lease_days": "Рок задржавања",
  "ruleOutput.request.set_lease_days.placeholder":
    "Дани, или 0 за трајно задржавање",
  "ruleOutput.request.set_monitor": "Праћење",
  "ruleOutput.request.set_monitor_seasons": "Праћене сезоне",
  "ruleOutput.request.set_monitor_seasons.placeholder":
    "Бројеви сезона, раздвојени зарезима",
  "ruleOutput.request.set_required_audio_languages": "Обавезни језици звука",
  "ruleOutput.request.set_preferred_audio_languages": "Пожељни језици звука",
  "ruleOutput.request.disable_quality_profiles": "Искључи профиле квалитета",
  "ruleOutput.request.add_tags": "Додај ознаке",
  "ruleOutput.request.notify": "Обавести",
  "ruleOutput.request.mark_bad": "Означи датотеку као лошу",
  "ruleOutput.request.reject_report": "Одбиј пријаву",
  "ruleOutput.request.notify.placeholder": "Текст обавештења",
  "ruleOutput.request.reasons": "Кодови разлога",
  "ruleOutput.request.reasons.placeholder": "Један код разлога по реду",
  "settings.proxyReachThrough": "Приступ преко",
  "settings.proxyReachThroughHelp":
    "Scryer шаље захтеве овом решавачу преко изабраног транспортног проксија или тунела. Директно приступа решавачу из Scryer-ове сопствене мреже.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "Решавачу изазова не може да се приступи преко другог решавача изазова.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "Решавачу изазова не може да се приступи преко њега самог.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "Прокси или тунел преко кога се приступа решавачу није пронађен.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "Прокси или тунел преко кога се приступа решавачу је искључен.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "Само решавачу изазова може да се приступа преко другог проксија.",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "Једном или више решавача изазова приступа се преко овог проксија. Прво њих промените.",
  "tours.onboarding.welcome.title": "Добро дошли у Scryer",
  "tours.onboarding.welcome.body":
    "Scryer проналази, преузима и организује ваше филмове, серије и аниме. Ево кратког обиласка; можете га прескочити у било ком тренутку.",
  "tours.onboarding.search.title": "Претражите све",
  "tours.onboarding.search.body":
    "Пронађите наслов, подешавање или радњу са било ког места. Притисните ⌘K или Ctrl+K да отворите претрагу са тастатуре.",
  "tours.onboarding.libraries.title": "Ваше библиотеке",
  "tours.onboarding.libraries.body":
    "Филмови, серије и аниме имају сваки своју библиотеку: шта имате, шта недостаје и шта је на путу.",
  "tours.onboarding.discover.title": "Откријте и затражите",
  "tours.onboarding.discover.body":
    "Прегледајте предлоге засноване на вашим библиотекама, затражите наслов и пратите сваки захтев у Захтевима.",
  "tours.onboarding.lists.title": "Листе",
  "tours.onboarding.lists.body":
    "Пратите листе добављача као што је Trakt или вашу Plex листу за гледање. Scryer их одржава синхронизованим и додаје или тражи њихове наслове за вас.",
  "tours.onboarding.activity.title": "Активност",
  "tours.onboarding.activity.body":
    "Преузимања и увози док се дешавају и све што захтева вашу одлуку.",
  "tours.onboarding.indexers.title": "Индексери и клијенти за преузимање",
  "tours.onboarding.indexers.body":
    "Scryer-у је потребан бар један индексер да пронађе издања и клијент за преузимање да их преузме. Клијенти за преузимање су следећа ставка у менију.",
  "tours.onboarding.qualityProfiles.title": "Профили квалитета",
  "tours.onboarding.qualityProfiles.body":
    "Профил квалитета одређује које квалитете наслов може имати и када Scryer наставља да тражи боље издање.",
  "tours.onboarding.rules.title": "Правила",
  "tours.onboarding.rules.body":
    "Правила бодују издања, па Scryer даје предност онима која желите и прескаче она која не желите.",
  "tours.onboarding.mediaServers.title": "Медијски сервери",
  "tours.onboarding.mediaServers.body":
    "Повежите Jellyfin / Silo, Plex или Emby да би Scryer знао шта сте гледали. Да би се ваш сервер освежио када Scryer нешто увезе, инсталирајте и додатак тог сервера из Додатака.",
  "tours.onboarding.notifications.title": "Обавештења",
  "tours.onboarding.notifications.body":
    "Сазнајте за узимања, увозе и све што захтева пажњу, где год желите. Додајте услуге из ове фиоке Додатака. Ту су и Jellyfin / Silo, Plex и Emby: ваш сервер се освежава после увоза тек када се његов додатак инсталира из ове фиоке, чак и када је већ повезан под Медијски сервери.",
  "tours.onboarding.plugins.title": "Додаци",
  "tours.onboarding.plugins.body":
    "Додаци додају индексере, клијенте за преузимање и услуге обавештења. Инсталирајте их и ажурирајте овде.",
  "tours.release0234.welcome.title": "Шта је ново у Scryer 0.23.4",
  "tours.release0234.welcome.body":
    "Кратак преглед главних новина у овом издању. Можете га прескочити у сваком тренутку.",
  "tours.release0234.qualityProfiles.title": "Чувајте наслов у више квалитета",
  "tours.release0234.qualityProfiles.body":
    "Библиотека сада може да чува по једну датотеку за сваки од више профила квалитета, на пример 4K и 1080p истог наслова. Додајте их овде, под Додатни профили квалитета.",
  "tours.release0234.filters.title": "Филтери које можете сачувати",
  "tours.release0234.filters.body":
    "Саставите филтер од услова и сачувајте га за касније. Сачувани филтери раде у каталозима и на страницама Откривање, Тражено, Календар и Историја.",
  "tours.release0234.overlays.title": "Преклопи постера",
  "tours.release0234.overlays.body":
    "Scryer може да исцрта значке квалитета на постерима и пошаље их на ваше медијске сервере. Овде изаберите библиотеке и шаблоне.",
  "tours.release0234.jobs.title": "Дуги послови су у Активности",
  "tours.release0234.jobs.body":
    "Скенирања, премештања, транскодирања и други дуги послови приказују се изнад преузимања док се извршавају. Неуспели посао остаје ту док га не одбаците.",
  "tours.release0234.notifications.title": "Обавештења на једном месту",
  "tours.release0234.notifications.body":
    "Звоно чува поруке које сте затворили и приказује задатке који још раде у позадини.",
  "tours.stepOf": "Корак {{current}} од {{total}}",
  "tours.skip": "Прескочи обилазак",
  "tours.back": "Назад",
  "tours.next": "Даље",
  "tours.done": "Готово",
  "tours.searchInvitation": "Сада сте ви на реду. Претражите нешто.",
  "tours.sampleNotification.title": "Ово је пробно обавештење",
  "tours.sampleNotification.body":
    "Поруке које затворите стижу овде, па их можете прочитати касније.",
  "tours.saveFailed":
    "Напредак обиласка није могао да се сачува, па се овај обилазак може поново појавити.",
  "deletePreview.linkedFilm.heading":
    "Ова датотека филма је заједничка са {{names}}.",
  "deletePreview.linkedFilm.anotherTitle": "другим насловом",
  "deletePreview.linkedFilm.thisNameOnly": "Уклони само ово име",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} задржава своје име, а датотека остаје на диску.",
  "deletePreview.linkedFilm.bothNames": "Уклони оба имена",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "Уклања и датотеку филма наслова {{names}}, који остаје у библиотеци. Датотека напушта диск.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Брише и датотеку филма наслова {{names}}. Оба наслова остају.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · датотеке: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "Не можете да уклоните име другог наслова, па може да се уклони само име овог наслова.",
  "deletePreview.linkedFilm.outsideSelection":
    "{{count}} наслова изван овог избора",
  "deletePreview.linkedFilm.outsideSelection.one":
    "{{count}} наслов изван овог избора",
  "deletePreview.linkedFilm.outsideSelection.few":
    "{{count}} наслова изван овог избора",
  "title.filmLink.linked": "Оба наслова деле једну датотеку на диску.",
  "title.filmLink.broken": "Ови наслови више не деле једну датотеку на диску.",
  "title.filmLink.none": "Сваки наслов има своју датотеку на диску.",
  "title.filmLink.link": "Дели једну датотеку",
  "title.filmLink.unlink": "Прекини дељење",
  "title.filmLink.linkedStatus": "Два наслова сада деле једну датотеку.",
  "title.filmLink.unlinkedStatus":
    "Два наслова више не деле датотеку. Оба имена остају.",
  "title.filmLink.addRefused":
    "Филм је додат, али његова датотека није подељена: {{reason}}",
  "title.filmLink.addHeading": "Дели датотеку која је већ на диску",
  "title.filmLink.addNone": "Не дели датотеку",
  "title.filmLink.addShareWith": "Дели датотеку коју {{name}} већ има",
  "title.filmLink.addShareHint": "Једна датотека на диску служи оба наслова.",
  "error.reason.FILM_LINK_NOT_SAME_FILM":
    "Овај филм није филм који наводи филм серије.",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "Један од ових наслова је већ упарен са другом ставком за овај филм.",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES":
    "Оба наслова већ имају своју датотеку.",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "Наслов има више датотека за овај филм, па није јасно коју треба делити.",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "Два наслова су на различитим волуменима, где једна датотека не може да се дели.",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "Диск са овим насловима не може да дели једну датотеку између два имена.",
  "error.reason.FILM_LINK_UNVERIFIABLE":
    "Заједничка датотека није могла да се потврди, па је поново уклоњена.",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "Друга датотека већ има име које би заједничка датотека добила.",
  "error.reason.FILM_LINK_PLACEMENT_FAILED":
    "Датотека није могла да се подели.",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "Датотека је подељена на диску, али њен запис није могао да се сачува. Ново име је остављено на месту.",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "Профил квалитета другог наслова није прихватио ову датотеку, па је задржао своју.",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "Врста медија другог наслова је искључена, па је његова датотека остављена каква је била.",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "Један наслов је премештен на други волумен, па више не деле датотеку.",
  "error.reason.FILM_LINK_NOT_SHARED":
    "Два имена више не садрже исту датотеку.",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "Изаберите да ли да уклоните само ово име или оба имена.",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "За уклањање оба имена потребна је и дозвола за управљање другим насловом.",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "Прво име је уклоњено, али датотека другог наслова је задржана.",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "Други наслов је заузет другом изменом. Покушајте поново када се заврши.",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "Није могло да се утврди да ли два имена садрже једну датотеку, па ништа није промењено.",
  "error.reason.FILM_LINK_PERMISSION_DENIED":
    "Немате дозволу да мењате други наслов.",
  "error.reason.FILM_LINK_NOT_FOUND":
    "Други наслов или његова датотека више не постоје.",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "Заједничка датотека филма није могла да се обради због неочекиване грешке.",
  "settings.overlays.showDeletionDates":
    "Прикажи датуме брисања животног циклуса",
  "settings.overlays.showDeletionDatesHelp":
    "Наслови, сезоне и епизоде које правило животног циклуса ускоро брише приказују ознаку „одлази за N дана“ на медијским серверима са укљученим слањем постера и у Scryer-у. За то не морају бити укључени преклопи библиотеке.",
  "filterBuilder.matchAria": "Како се комбинују услови оцена",
  "filterBuilder.matchAll": "Сви",
  "filterBuilder.matchAny": "Било који",
  "filterBuilder.exclude": "Изузми",
  "filterBuilder.not": "Не",
  "filterBuilder.search": "Претрага...",
  "filterBuilder.any": "Било који",
  "filterBuilder.excludeAria": "Изузми {{label}}",
  "filterBuilder.nothingExcluded": "Ништа није изузето",
  "filterBuilder.chipInclude": "Кликните да укључите",
  "filterBuilder.chipIncluded": "Укључено; кликните да изузмете",
  "filterBuilder.chipExcluded": "Изузето; кликните да поништите",
  "filterBuilder.legendInclude": "Укључи",
  "filterBuilder.legendExclude": "Изузми",
  "filterBuilder.legendCycle": "Кликните поново на ставку да промените",
  "filterBuilder.removeCondition": "Уклони услов",
  "filterBuilder.atLeast": "најмање",
  "filterBuilder.atMost": "највише",
  "filterBuilder.exactly": "тачно",
  "filterBuilder.between": "између",
  "filterBuilder.inNext": "у наредних",
  "filterBuilder.inLast": "у последњих",
  "filterBuilder.notInNext": "не у наредних",
  "filterBuilder.notInLast": "не у последњих",
  "filterBuilder.before": "пре",
  "filterBuilder.after": "после",
  "filterBuilder.contains": "садржи",
  "filterBuilder.doesNotContain": "не садржи",
  "filterBuilder.startsWith": "почиње са",
  "filterBuilder.doesNotStartWith": "не почиње са",
  "filterBuilder.endsWith": "завршава се са",
  "filterBuilder.doesNotEndWith": "не завршава се са",
  "filterBuilder.is": "је",
  "filterBuilder.isNot": "није",
  "filterBuilder.operatorAria": "Поређење",
  "filterBuilder.fieldAria": "Поље",
  "filterBuilder.value": "Вредност",
  "filterBuilder.maximum": "Горња граница",
  "filterBuilder.to": "до",
  "filterBuilder.and": "и",
  "filterBuilder.days": "дана",
  "filterBuilder.dayCount": "Број дана",
  "filterBuilder.date": "Датум",
  "filterBuilder.endDate": "Крајњи датум",
  "filterBuilder.minimumVotes": "Додај најмањи број гласова",
  "filterBuilder.minimumVotesAria": "Најмањи број гласова",
  "filterBuilder.votesSuffix": "гласова или више",
  "filterBuilder.removeMinimumVotes": "Уклони најмањи број гласова",
  "filterBuilder.unitMinutes": "мин",
  "filterBuilder.yes": "Да",
  "filterBuilder.no": "Не",
  "title.catalogFilters.sectionRatings": "Оцене",
  "title.catalogFilters.ratingSource": "Извор оцене",
  "title.catalogFilters.addRating": "Додај оцену",
  "title.catalogFilters.hideUnrated": "Сакриј наслове без ових оцена",
  "title.catalogFilters.legacyMinimumRating": "Најмања оцена {{value}}",
  "title.catalogFilters.sectionAbout": "О наслову",
  "title.catalogFilters.originalLanguage": "Оригинални језик",
  "title.catalogFilters.country": "Земља",
  "title.catalogFilters.studio": "Студио",
  "title.catalogFilters.network": "Мрежа",
  "title.catalogFilters.ageRating": "Узрасна ознака",
  "title.catalogFilters.sectionDates": "Датуми",
  "title.catalogFilters.addDate": "Додај датум",
  "title.catalogFilters.dateRelease": "Објављивање",
  "title.catalogFilters.dateDigitalRelease": "Дигитално објављивање",
  "title.catalogFilters.dateFirstAired": "Прво емитовање",
  "title.catalogFilters.dateEpisodeAired": "Емитовање епизоде",
  "title.catalogFilters.dateAdded": "Додато",
  "title.catalogFilters.sectionFiles": "Датотеке",
  "title.catalogFilters.resolution": "Резолуција",
  "title.catalogFilters.hdrFormat": "HDR формат",
  "title.catalogFilters.audioCodec": "Аудио кодек",
  "title.catalogFilters.sectionLibrary": "У мојој библиотеци",
  "title.catalogFilters.qualityProfile": "Профил квалитета",
  "title.catalogFilters.minimumAvailability": "Најмања доступност",
  "title.catalogFilters.seasonsMonitored": "Праћене сезоне",
  "title.catalogFilters.episodesMonitored": "Праћене епизоде",
  "title.catalogFilters.monitoredAll": "Све",
  "title.catalogFilters.monitoredSome": "Неке",
  "title.catalogFilters.monitoredNone": "Ниједна",
  "title.catalogFilters.hasMissingSeason": "Недостаје сезона",
  "title.catalogFilters.releaseGroup": "Група издања",
  "title.catalogFilters.sectionNumbers": "Величине и бројеви",
  "title.catalogFilters.addNumber": "Додај величину или број",
  "title.catalogFilters.sizeOnDisk": "Величина на диску",
  "title.catalogFilters.averageEpisodeSize": "Просечна величина епизоде",
  "title.catalogFilters.seasonCount": "Број сезона",
  "title.catalogFilters.episodeProgress": "Епизоде на диску",
  "title.catalogFilters.runtime": "Трајање",
  "title.catalogFilters.sectionText": "Текст",
  "title.catalogFilters.addText": "Додај текст",
  "title.catalogFilters.textTitle": "Наслов",
  "title.catalogFilters.textPath": "Путања",
  "title.catalogFilters.textFileName": "Име датотеке",
  "savedFilters.mine": "Моји сачувани филтери",
  "savedFilters.manage": "Управљај",
  "savedFilters.loadFailed": "Сачувани филтери нису могли да се учитају.",
  "savedFilters.none": "Нема сачуваног филтера",
  "savedFilters.defaultMarker": "Подразумевани",
  "savedFilters.save": "Сачувај филтер",
  "savedFilters.saveTitle": "Сачувај ове филтере",
  "savedFilters.saveHint":
    "Само ви видите своје сачуване филтере, на сваком уређају на који се пријавите.",
  "savedFilters.namePlaceholder": "Име филтера",
  "savedFilters.openWithThis": "Отвори овај каталог са овим филтерима",
  "savedFilters.keepView": "Задржи тренутни приказ и сортирање",
  "savedFilters.unsaved": "Ови филтери имају несачуване измене.",
  "savedFilters.update": "Ажурирај",
  "savedFilters.saveAsNew": "Сачувај као нови",
  "savedFilters.revert": "Врати",
  "savedFilters.saveFailed": "Филтер није могао да се сачува.",
  "savedFilters.title": "Сачувани филтери",
  "savedFilters.description":
    "Филтери које сте сачували на било којој страници. Сваки ради на свакој страници која може да користи његове услове. Само их ви видите.",
  "savedFilters.restoreLast":
    "Када каталог нема подразумевани филтер, поново га отвори са последње коришћеним филтерима и сортирањем",
  "savedFilters.restoreFailed": "Подешавање није могло да се сачува.",
  "savedFilters.conditionCount": "Услови: {{count}}",
  "savedFilters.noConditions": "Нема услова",
  "savedFilters.keepsView": "Задржава приказ и сортирање",
  "savedFilters.rename": "Преименуј",
  "savedFilters.renameAria": "Име сачуваног филтера",
  "savedFilters.confirmDelete": "Обриши филтер",
  "savedFilters.defaultFailed":
    "Подразумевани филтер није могао да се промени.",
  "savedFilters.deleteFailed": "Филтер није могао да се обрише.",
  "savedFilters.empty":
    "Још немате сачуваних филтера. Сачувајте један из панела филтера на било којој страници.",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "Овај филтер има више услова или вредности него што један филтер дозвољава.",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG":
    "Вредност филтера је предуга.",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "Изаберите извор оцене са листе.",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "Проверите бројеве у овом филтеру: сваки мора имати вредност, ниједан не сме бити негативан, а опсег мора ићи од нижег ка вишем.",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "Проверите датуме у овом филтеру: сваки мора имати важећи датум или број дана, а опсег мора ићи од ранијег ка каснијем.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "Унесите име за сачувани филтер.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG":
    "Име сачуваног филтера је предуго.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN":
    "Овде већ имате сачувани филтер са овим именом.",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "Достигли сте највећи дозвољени број сачуваних филтера овде. Обришите један да бисте сачували други.",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND":
    "Тај сачувани филтер више не постоји.",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE":
    "Овај филтер је превелик за чување.",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID":
    "Овај филтер није могао да се сачува јер његов садржај није важећи.",
  "filterBuilder.listIncomplete":
    "Ова листа није потпуна: приказано је само првих 2.000 вредности.",
  "title.catalogFilters.unknownProfile": "Непознат профил",
  "savedFilters.unreadable":
    "Сачувала га је новија верзија Scryer-а; овде не може да се примени.",
  "discovery.originalTitle": "Оригинални наслов",
  "savedFilters.openDiscoverWithThis": "Отвори Откривање са овим филтерима",
  "pageFilters.button": "Филтери",
  "pageFilters.clearAll": "Очисти све",
  "pageFilters.sectionItem": "Ставка",
  "pageFilters.itemType": "Тип ставке",
  "pageFilters.itemMovie": "Филм",
  "pageFilters.itemEpisode": "Епизода",
  "pageFilters.itemSpecial": "Специјал",
  "pageFilters.sectionEntry": "Унос",
  "pageFilters.entryKind": "Тип уноса",
  "pageFilters.kindSeriesPremiere": "Премијера серије",
  "pageFilters.kindSeasonPremiere": "Премијера сезоне",
  "pageFilters.kindSeasonFinale": "Финале сезоне",
  "pageFilters.kindSpecial": "Специјал",
  "pageFilters.episodeTitle": "Наслов епизоде",
  "pageFilters.sectionEvent": "Догађај",
  "pageFilters.startedBy": "Покретач",
  "pageFilters.actorUser": "Корисник",
  "pageFilters.actorAnonymous": "Анонимно",
  "pageFilters.actorSystem": "Систем",
  "pageFilters.eventTime": "Време догађаја",
  "pageFilters.addEventTime": "Додај време догађаја",
  "savedFilters.openPageWithThis": "Отвори ову страницу са овим филтерима",
  "savedFilters.notApplicable":
    "Овај филтер обухвата само врсте медија које овде не можете да видите.",
  "error.reason.INTERFACE_FILTER_BLANK": "Уноси филтера не могу бити празни.",
  "title.catalogFilters.minimumAge": "Најмањи узраст",
  "title.catalogFilters.certificationLevel": "Ниво узрасне ознаке",
  "unit.years": "год.",
  "filterBuilder.choose": "Изаберите",
  "savedFilters.skippedHere": "Услови који се овде не примењују: {{count}}",
  "savedFilters.savedOn": "Сачувано на: {{page}}",
  "savedFilters.defaultFor": "Подразумевано на:",
  "error.reason.IMPORT_DISC_TITLE_UNCLEAR":
    "Диск не наводи који од његових наслова је филм. Прегледајте га у Ручном увозу.",
  "error.reason.IMPORT_DISC_STREAMS_UNCLEAR":
    "Аудио записи и записи титлова филма нису исти у свим деловима диска или један од њих не може да се пренесе. Прегледајте га у Ручном увозу.",
  "error.reason.IMPORT_DISC_SCRAMBLED":
    "Диск је и даље заштићен од копирања, па не може да се прочита.",
  "error.reason.IMPORT_DISC_NAVIGATION_INCOMPLETE":
    "Индекс диска или једна од његових плејлиста недостаје или не може да се прочита.",
  "error.reason.IMPORT_DISC_MULTI_ANGLE":
    "Филм на овом диску има више од једног угла камере. Прегледајте га у Ручном увозу.",
  "error.reason.IMPORT_DISC_BDJ_UNRESOLVED":
    "Овај диск покреће своје наслове из Java програма, па филм не може да се пронађе аутоматски. Прегледајте га у Ручном увозу.",
  "error.reason.IMPORT_DISC_STILL_OR_INTERACTIVE":
    "Једини дуги наслови на овом диску заустављају се на статичној слици или чекају унос.",
  "error.reason.IMPORT_DISC_FORMAT_UNSUPPORTED":
    "Овај диск није Blu-ray. Само Blu-ray дискови могу да се претворе у датотеку филма.",
  "error.reason.IMPORT_DISC_REMUX_QUEUED":
    "Диск се претвара у датотеку филма. Увоз се наставља када се то заврши.",
  "error.reason.IMPORT_DISC_NO_REMUX_POLICY":
    "Профил квалитета наслова нема профил транскодирања, па диск не може да се претвори у датотеку филма. Изаберите један у профилу квалитета или прегледајте диск у Ручном увозу.",
  "error.reason.IMPORT_DISC_TRANSCODING_DISABLED":
    "Ово преузимање је фасцикла диска, а транскодирање је искључено на овом серверу, па не може да се претвори у датотеку филма. Преузимање се чува ради прегледа.",
  "error.reason.IMPORT_DISC_SEAM_UNALIGNED":
    "Део филма на овом диску не може чисто да се исече из свог клипа. Прегледајте га у Ручном увозу.",
  "error.reason.IMPORT_DISC_LAYOUT_TOO_LARGE":
    "Филм на овом диску подељен је на више делова него што Scryer може да прочита као један извор. Прегледајте га у Ручном увозу.",
  "error.reason.IMPORT_DISC_DOLBY_VISION_UNCLEAR":
    "Филм са овог диска има Dolby Vision, али Scryer не може да утврди који ток га носи, па диск није копиран. Прегледајте га у Ручном увозу.",
  "error.reason.IMPORT_DISC_DOLBY_VISION_NEEDS_REMUX":
    "Филм са овог диска има Dolby Vision, а профил транскодирања наслова би га изгубио: претвара само звук или кодира видео подешавањима која не могу да пренесу Dolby Vision. Изаберите профил транскодирања који кодира 10-битни AV1 помоћу SVT-AV1 или libaom, или профил који само копира, или прегледајте диск у Ручном увозу.",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "Овај наслов нема тај профил квалитета или је он искључен за овај наслов.",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "Одредиште датотеке се већ чува за други профил квалитета овог наслова, па ово преузимање чека ручни увоз.",
  "error.reason.IMPORT_DISC_OTHER_TITLE_QUEUED":
    "Други наслов из овог преузимања се већ претвара у филмску датотеку за овај увоз. Овај избор није употребљен: сачекајте да се копирање заврши или га откажите, па изаберите поново.",
  "error.reason.IMPORT_DISC_TITLE_ALREADY_PLACED":
    "Диск овог преузимања је већ сместио датотеку филма у библиотеку, па се са њега не копира ниједан други наслов. Датотека у библиотеци се задржава.",
  "error.reason.IMPORT_INCUMBENT_PLACED_BY_THIS_DOWNLOAD":
    "Ово преузимање је већ сместило овај филм у библиотеку, па наслов копиран са његовог диска није поново увезен. Датотека у библиотеци је задржана.",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "Датотека из библиотеке коју би ово заменило чува се за други профил квалитета овог наслова, па је остављена на месту.",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "То припада другом профилу квалитета овог наслова. Поново учитајте страницу и покушајте опет.",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "Та тражена ставка припада другом наслову. Поново учитајте страницу и покушајте опет.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "Овај профил квалитета не може да се уклони јер га нека библиотека додаје поред свог главног профила квалитета или неки наслов чува датотеке под њим.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUALITY_PROFILE_UNSUPPORTED":
    "Ова претрага не може да бира профил квалитета. Уместо тога користите интерактивну претрагу.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "Шаблон преименовања ставља {quality_profile}, или опциону групу која га садржи, одмах после тачке. Уместо тога ставите размак или цртицу испред.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "Ова библиотека додаје профиле квалитета, па њен шаблон преименовања мора да садржи {quality_profile}. Додајте токен у шаблон, па поново сачувајте.",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "Ове датотеке се чувају за различите профиле квалитета наслова, па међу њима не може да се изабере једна главна датотека.",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "Спајање би донело датотеке које се чувају за профил квалитета који библиотека одредишног наслова не додаје. Прво додајте тај профил квалитета у одредишну библиотеку.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "Друга датотека на диску већ има име које би ова датотека добила под тим профилом квалитета.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "Датотека се променила током премештања, па ништа није премештено. Покушајте поново.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "Овај наслов нема тај профил квалитета или је он искључен за овај наслов.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "Преименовање датотеке није успело. Датотека је остављена каква је била.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "За датотеку под тим профилом квалитета није могло да се одреди име. Проверите шаблон преименовања библиотеке.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "Датотека се већ чува за тај профил квалитета.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "Тај профил квалитета чува своје датотеке у другој коренској фасцикли, а премештање датотека тамо још није подржано.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "Ова датотека је заједничка са повезаним филмом другог наслова, па не може да се премести у други профил квалитета.",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "Ова библиотека већ додаје тај профил квалитета.",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "Тај профил квалитета није пронађен. Поново учитајте страницу и покушајте опет.",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND": "Библиотека није пронађена.",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "Главни профил квалитета не може да се промени овде.",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "Заменска датотека се чува за други профил квалитета од датотеке коју би заменила.",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "То је већ главни профил квалитета библиотеке. Изаберите други.",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "Датотеке сваког профила квалитета налазе се у фасцикли наслова, па шаблон преименовања мора да садржи {quality_profile} да би добиле сопствена имена. Додајте токен у шаблон, па покушајте поново.",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "Чување датотека профила квалитета у другој коренској фасцикли још није доступно.",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND": "Наслов није пронађен.",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "Библиотека наслова не додаје овај профил квалитета.",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "Наслов користи други профил квалитета уместо овог.",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "Изабрано је превише наслова за измену одједном. Изаберите мање наслова и покушајте поново.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "Тај профил квалитета није додат у библиотеку овог наслова. Поново учитајте страницу и покушајте опет.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE":
    "Тај профил квалитета више не постоји.",
  "qualityProfiles.addedFallback": "Додатни профил квалитета",
  "qualityProfiles.mainFallback": "Главни профил квалитета",
  "qualityProfiles.wanted": "Тражено",
  "qualityProfiles.noFileYet": "Још нема датотеке.",
  "qualityProfiles.moveAction": "Премести у други профил квалитета",
  "qualityProfiles.import.asDownloaded": "Како је преузето",
  "qualityProfiles.import.fileLabel": "Профил квалитета за {{file}}",
  "qualityProfiles.library.addLabel": "Додај профил квалитета",
  "qualityProfiles.library.empty":
    "Нема додатних профила квалитета. Наслови чувају датотеке само за главни профил квалитета.",
  "qualityProfiles.library.heading": "Додатни профили квалитета",
  "qualityProfiles.library.help":
    "Наслови у овој библиотеци чувају и по једну датотеку за сваки профил квалитета додат овде, поред главне у фасцикли наслова. Шаблон преименовања мора да садржи {quality_profile}.",
  "qualityProfiles.library.loadFailed":
    "Додатни профили квалитета нису могли да се учитају.",
  "qualityProfiles.library.profileLabel": "Профил квалитета",
  "qualityProfiles.library.remove": "Уклони {{name}}",
  "qualityProfiles.library.removeDescription":
    "Наслови престају да траже {{name}}. Његове тражене ставке и издања на чекању се отказују, а преузимање које је за њега још у току чека ручни увоз. Датотеке које се већ чувају за њега остају на диску; ништа се не брише. Ако га касније поново додате, те датотеке му се не додељују поново.",
  "qualityProfiles.library.removeTitle": "Уклонити овај профил квалитета?",
  "qualityProfiles.library.saveFailed":
    "Додатни профили квалитета нису могли да се сачувају.",
  "qualityProfiles.merge.blockedHeading":
    "Ове датотеке се чувају за профил квалитета који библиотека одредишног наслова не додаје:",
  "qualityProfiles.merge.planItemBlocked":
    "Чува се за профил квалитета који библиотека одредишног наслова не додаје.",
  "qualityProfiles.merge.unnamedFile": "Датотека без имена",
  "qualityProfiles.move.arrivedAsAdditional":
    "Тај профил квалитета је већ имао главну датотеку, па се ова чува као додатна.",
  "qualityProfiles.move.confirm": "Премести",
  "qualityProfiles.move.description":
    "Изаберите за који профил квалитета се чува {{file}}. Датотека се преименује у складу с тим.",
  "qualityProfiles.move.destination": "Профил квалитета",
  "qualityProfiles.move.done": "{{file}} се сада чува за {{name}}.",
  "qualityProfiles.move.failed": "Датотека није могла да се премести.",
  "qualityProfiles.move.leftPrimary": "{{name}} сада нема главну датотеку.",
  "qualityProfiles.move.nothingDeleted":
    "Ништа се не брише. Мењају се само профил квалитета и име ове датотеке.",
  "qualityProfiles.move.title": "Премести у други профил квалитета",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "Овај наслов нема профил квалитета {{name}} или је он искључен за овај наслов.",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "Овај наслов нема профил квалитета {{name}} или је он искључен за овај наслов.",
  "qualityProfiles.search.label": "Профил квалитета за претрагу",
  "qualityProfiles.title.heading": "Профили квалитета",
  "qualityProfiles.title.help":
    "Изаберите за које додате профиле квалитета овај наслов чува датотеке. Главни профил квалитета се увек примењује.",
  "qualityProfiles.title.keepFiles": "Чувај датотеке за {{name}}",
  "qualityProfiles.title.offConfirm": "Прекини чување датотека",
  "qualityProfiles.title.offDescription":
    "Овај наслов престаје да тражи {{name}}. Тражене ставке и издања на чекању овог наслова за њега се отказују, а преузимање које је за њега још у току чека ручни увоз. Датотеке које се већ чувају за њега остају на диску; ништа се не брише.",
  "qualityProfiles.title.offTitle": "Престати са чувањем датотека за {{name}}?",
  "qualityProfiles.title.ownChoice": "Подешено за овај наслов",
  "qualityProfiles.title.saveFailed":
    "Избор профила квалитета није могао да се сачува.",
  "qualityProfiles.title.useLibrary": "Користи подешавање библиотеке",
  "rename.blocked.qualityProfileNamesUnavailable":
    "Имена профила квалитета овог наслова нису могла да се прочитају, па његове датотеке задржавају тренутна имена.",
  "settings.renameFunctionQualityProfileTitle": "Профил квалитета",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile} је име додатог профила квалитета за који се датотека чува, а празно је за главни, па група испада из имена главних датотека. Библиотекама са додатним профилима квалитета потребан је овај токен.",
  "settings.renameTokenQualityProfile":
    "Профил квалитета (само додатни профили)",
  "wanted.decision.heldForOtherProfile": "Задржано за други профил квалитета",
  "notifications.title": "Обавештења",
  "notifications.titleWithCount": "Обавештења ({{count}})",
  "notifications.empty": "Овде још нема ничега",
  "notifications.emptyHint":
    "Одбачене поруке и задаци послати у позадину појављују се овде.",
  "notifications.background": "Ради у позадини",
  "notifications.recent": "Недавно",
  "notifications.clearAll": "Очисти све",
  "transcoding.title": "Транскодирање",
  "transcoding.unavailable":
    "Транскодирање је доступно када су експерименталне функције укључене.",
  "transcoding.disabledByEnvironment":
    "Домаћин овог сервера је искључио транскодирање помоћу {{variable}}. Не може да се укључи из Scryer-а.",
  "transcoding.refusal.disabledByEnvironment":
    "Транскодирање је на овом серверу искључио његов домаћин.",
  "transcoding.tab.settings": "Подешавања",
  "transcoding.tab.profiles": "Профили",
  "transcoding.managedFfmpeg.title": "Scryer-ов ffmpeg",
  "transcoding.managedFfmpeg.help":
    "Scryer може да преузме сопствену верзију ffmpeg-а за транскодирање на овом рачунару. Инсталирају се само потписана Scryer-ова издања ffmpeg-а, и свако се проверава пре употребе.",
  "transcoding.managedFfmpeg.unavailable":
    "За ову платформу не постоји верзија Scryer-овог ffmpeg-а.",
  "transcoding.managedFfmpeg.notInstalled": "Није инсталирано.",
  "transcoding.managedFfmpeg.installed": "Инсталирано: {{version}}",
  "transcoding.managedFfmpeg.updateAvailable":
    "Доступна је верзија {{version}}.",
  "transcoding.managedFfmpeg.upToDate": "Ажурно.",
  "transcoding.managedFfmpeg.lastChecked": "Последња провера: {{time}}.",
  "transcoding.managedFfmpeg.check": "Провери ажурирања",
  "transcoding.managedFfmpeg.install": "Инсталирај ffmpeg {{version}}",
  "transcoding.managedFfmpeg.update": "Ажурирај на {{version}}",
  "transcoding.managedFfmpeg.installStarted":
    "Scryer-ов ffmpeg се инсталира у позадини.",
  "transcoding.managedFfmpeg.updateStarted":
    "Scryer-ов ffmpeg се ажурира у позадини.",
  "transcoding.managedFfmpeg.phase.verifying": "Провера издања {{version}}…",
  "transcoding.managedFfmpeg.phase.downloading":
    "Преузимање {{version}}: {{downloaded}} од {{total}}",
  "transcoding.managedFfmpeg.phase.unpacking": "Распакивање {{version}}…",
  "transcoding.managedFfmpeg.lastFailure":
    "Последњи покушај није успео ({{time}}): {{reason}}",
  "transcoding.managedFfmpeg.autoUpdate": "Ажурирај аутоматски",
  "transcoding.managedFfmpeg.autoUpdateHelp":
    "Инсталира новија издања Scryer-овог ffmpeg-а када буду објављена. Инсталирана верзија остаје у употреби док се нова не провери.",
  "transcoding.managedFfmpeg.enabled": "Транскодирај на овом рачунару",
  "transcoding.managedFfmpeg.enabledHelp":
    "Scryer-ов ffmpeg преузима послове транскодирања на овом рачунару. Подразумевано искључено.",
  "transcoding.managedFfmpeg.enabledHelpNotInstalled":
    "Scryer-ов ffmpeg ће преузимати послове транскодирања на овом рачунару када буде инсталиран. Инсталација ово не укључује.",
  "transcoding.refusal.managedFfmpegHostTooSmall":
    "Овај рачунар је мали хост, па транскодира само на удаљеним радницима и SSH хостовима.",
  "transcoding.refusal.managedFfmpegNotInstalled":
    "Scryer-ов ffmpeg није инсталиран.",
  "transcoding.refusal.managedFfmpegPlatformUnsupported":
    "За ову платформу не постоји верзија Scryer-овог ffmpeg-а.",
  "transcoding.refusal.managedFfmpegInstallInProgress":
    "Инсталација или ажурирање Scryer-овог ffmpeg-а је већ у току.",
  "transcoding.refusal.managedFfmpegAlreadyInstalled":
    "Scryer-ов ffmpeg је већ инсталиран. Користите ажурирање да бисте га променили.",
  "transcoding.refusal.managedFfmpegNoUpdate":
    "Није познато новије издање Scryer-овог ffmpeg-а.",
  "transcoding.refusal.managedFfmpegReleaseUnreachable":
    "Издање ffmpeg-а није могло да се преузме. Покушајте поново касније.",
  "transcoding.refusal.managedFfmpegSignatureInvalid":
    "Потпис издања ffmpeg-а није могао да се провери, па ништа није инсталирано.",
  "transcoding.refusal.managedFfmpegManifestInvalid":
    "Манифест издања ffmpeg-а није у облику који Scryer може да прочита, па ништа није инсталирано.",
  "transcoding.refusal.managedFfmpegArchiveMismatch":
    "Преузета ffmpeg архива не одговара свом издању, па ништа није инсталирано.",
  "transcoding.refusal.managedFfmpegArchiveUnsafe":
    "Архива ffmpeg-а садржи небезбедну ставку, па ништа није инсталирано.",
  "transcoding.refusal.managedFfmpegBinaryMismatch":
    "ffmpeg у архиви не одговара свом издању, па ништа није инсталирано.",
  "transcoding.refusal.managedFfmpegWriteFailed":
    "Scryer-ов ffmpeg није могао да се сачува на овом рачунару.",
  "transcoding.refusal.managedFfmpegVerificationNotCompiled":
    "Ова верзија Scryer-а не може да проверава издања ffmpeg-а, па их не инсталира.",
  "transcoding.managedFfmpeg.binaryMissing":
    "Извршна датотека за ово издање недостаје. Поново га инсталирајте да бисте опет користили Scryer-ов ffmpeg.",
  "transcoding.managedFfmpeg.reinstall": "Поново инсталирај {{version}}",
  "transcoding.refusal.managedFfmpegGlibcTooOld":
    "Овој верзији Scryer-овог ffmpeg-а потребан је glibc {{required}} или новији, а овај рачунар има glibc {{host}}, па ништа није инсталирано.",
  "transcoding.refusal.managedFfmpegInstallFailed":
    "Scryer-ов ffmpeg није могао да се инсталира. Детаљи су у дневнику сервера.",
  "transcoding.settings.addWindow": "Додај прозор",
  "transcoding.settings.allowedAlways": "Транскодирање сада може да ради.",
  "transcoding.settings.allowedUntil":
    "Транскодирање сада може да ради, до {{time}}.",
  "transcoding.settings.blockedOutsideWindow":
    "Транскодирање је сада ван свог распореда.",
  "transcoding.settings.blockedPaused": "Транскодирање је паузирано.",
  "transcoding.settings.blockedUntil":
    "Транскодирање је ван свог распореда до {{time}}.",
  "transcoding.settings.noWindows":
    "Нема прозора: транскодирање може да ради у било које време.",
  "transcoding.settings.paused": "Паузирај транскодирање",
  "transcoding.settings.pausedHelp":
    "Кодирања у току се паузирају, а она у реду чекају док ово не искључите.",
  "transcoding.settings.removeWindow": "Уклони прозор",
  "transcoding.settings.saved": "Подешавања транскодирања су сачувана.",
  "transcoding.settings.schedule": "Распоред",
  "transcoding.settings.scheduleHelp":
    "Транскодирање ради само унутар ових прозора, по локалном времену ове инстанце.",
  "transcoding.settings.windowEnd": "Крај",
  "transcoding.settings.windowHelp":
    "Прозор чији крај није после почетка траје преко поноћи; исти почетак и крај значе цео дан.",
  "transcoding.settings.windowStart": "Почетак",
  "transcoding.profile.audio": "Звук",
  "transcoding.profile.audioCopied": "Звук се копира непромењен.",
  "transcoding.profile.deleteHelp":
    "Профил транскодирања се брише. Ово не може да се поништи.",
  "transcoding.profile.deleteTitle": "Обрисати {{name}}?",
  "transcoding.profile.edit": "Уреди",
  "transcoding.profile.empty": "Још нема профила транскодирања.",
  "transcoding.profile.intro":
    "Профил транскодирања одређује како се датотека конвертује. Изаберите га у профилу квалитета да бисте га користили.",
  "transcoding.profile.mkvNote": "Кодирања се записују као MKV датотеке.",
  "transcoding.profile.new": "Нови профил",
  "transcoding.profile.notWholeNumber": "{{field}} мора бити цео број.",
  "transcoding.profile.saved": "Профил транскодирања је сачуван.",
  "transcoding.profile.remux":
    "Remux: видео и звук се копирају непромењени у Matroska датотеку. Ништа се поново не кодира.",
  "transcoding.profile.video": "Видео",
  "transcoding.profile.videoCopied": "Видео се копира непромењен.",
  "transcoding.qualityProfile.help":
    "Конвертујте датотеке које овај профил квалитета доноси помоћу профила транскодирања.",
  "transcoding.qualityProfile.noProfiles":
    "Још нема профила транскодирања. Направите један у Аутоматизација, Транскодирање.",
  "transcoding.qualityProfile.noTranscode": "Не транскодирај",
  "transcoding.qualityProfile.original": "Оригинална датотека",
  "transcoding.original.placeholder": "Изаберите задржавање или брисање",
  "transcoding.qualityProfile.profile": "Профил транскодирања",
  "transcoding.qualityProfile.saved": "Избор транскодирања је сачуван.",
  "transcoding.original.KEEP": "Задржи оригинал",
  "transcoding.original.DELETE": "Обриши оригинал",
  "transcoding.originalHelp.KEEP":
    "Оригинална датотека се задржава када је њено кодирање у библиотеци.",
  "transcoding.originalHelp.DELETE":
    "Када је њено кодирање проверено и у библиотеци, оригинална датотека се уклања, у корпу за отпатке ако је укључена. Код диска се цело преузимање, заједно са додацима, трајно брише када је „Уклони завршена“ укључено за његов клијент за преузимање. Торент прво завршава сидовање.",
  "transcoding.mediaInfo.sectionSource": "Кодирано из",
  "transcoding.mediaInfo.kind": "Порекло",
  "transcoding.mediaInfo.kind.TRANSCODE": "Scryer транскодирање",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE":
    "Кодирање направљено ван Scryer-а",
  "transcoding.mediaInfo.sourceFile": "Изворна датотека",
  "transcoding.mediaInfo.quality": "Квалитет",
  "transcoding.record.button": "Подаци о транскодирању",
  "transcoding.record.title": "Подаци о транскодирању",
  "transcoding.record.description": "Чиме је Scryer направио ову датотеку.",
  "transcoding.record.none":
    "За ову датотеку се не чува запис о транскодирању.",
  "transcoding.record.sectionProfile": "Подешавања профила",
  "transcoding.record.sectionChoices": "Аутоматски избори",
  "transcoding.record.sectionInput": "Улаз кодера",
  "transcoding.record.sectionTool": "Транскодер",
  "transcoding.record.profile": "Профил",
  "transcoding.record.runsOn": "Ради на",
  "transcoding.record.revision": "Ревизија",
  "transcoding.record.videoEncoder": "Видео кодер",
  "transcoding.record.rate": "Контрола протока",
  "transcoding.record.rate.CRF": "CRF {{value}}",
  "transcoding.record.rate.CQ": "CQ {{value}}",
  "transcoding.record.rate.BITRATE": "{{value}} kbps",
  "transcoding.record.preset": "Предефинисана брзина",
  "transcoding.record.presetSource.PROFILE": "{{preset}}, подешено профилом",
  "transcoding.record.presetSource.EFFORT_DEFAULT":
    "{{preset}}, подразумевана вредност кодера за тај ниво труда",
  "transcoding.record.hdr.SDR": "Није HDR",
  "transcoding.record.hdr.KEPT": "HDR задржан",
  "transcoding.record.hdr.KEPT_WITHOUT_METADATA":
    "HDR задржан, без метаподатака мастеринга",
  "transcoding.record.bitDepth.SOURCE": "Исто као извор",
  "transcoding.record.sourceBitDepth": "Битска дубина извора",
  "transcoding.record.bits": "{{count}} бита",
  "transcoding.record.bits.few": "{{count}} бита",
  "transcoding.record.bits.one": "{{count}} бит",
  "transcoding.record.notices": "Није пренето",
  "transcoding.record.contentType": "Тип садржаја",
  "transcoding.record.contentType.ANIME": "Аниме",
  "transcoding.record.contentType.ANIMATION": "Анимација",
  "transcoding.record.contentType.ACTION": "Акција",
  "transcoding.record.contentType.STANDARD": "Стандардно",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_FACET_ANIME":
    "У врсти медија Аниме",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_EXTERNAL_ID":
    "Има ID из аниме каталога",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_TAG":
    "Означено као аниме",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIME":
    "Жанр: аниме",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIMATION":
    "Жанр: анимација",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ACTION":
    "Жанр: акција",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_NO_SIGNAL":
    "Ништа не указује на други тип",
  "transcoding.record.tuning": "Подешавања за тип садржаја",
  "transcoding.record.tuningChange":
    "{{setting}} постављено на {{after}} (табела {{version}})",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_EXPERT_PROFILE":
    "Ништа: подешавања профила Стручно користе се каква јесу",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_ENCODER":
    "Ништа: за овај кодер се ниједно подешавање не бира по типу садржаја",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_CONTENT":
    "Тип садржаја је препознат; ниједно подешавање није промењено због њега",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_BY_CONTENT_OFF":
    "Ништа: профил не бира подешавања по типу садржаја",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NO_VIDEO_ENCODE":
    "Ништа: видео се копира",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_CONTENT_UNKNOWN":
    "Ништа: тип садржаја наслова није познат",
  "transcoding.record.tuningSkipped": "{{setting}} изостављено: {{reason}}",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_NOT_SCRYER_FFMPEG":
    "ffmpeg извршиоца није Scryer-ова верзија",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_FIELD_NOT_READ":
    "извршилац не чита ово подешавање",
  "transcoding.record.tuningSetting.x265Tune": "x265 tune",
  "transcoding.record.tuningSetting.svtAv1VarianceBoostStrength":
    "SVT-AV1 јачина појачања варијансе",
  "transcoding.record.argumentsCutByWorker":
    "Радник је скратио ову команду да стане у ограничење извештаја.",
  "transcoding.record.argumentsCutByScryer":
    "Scryer је покренуо пуну команду; овај запис је чува скраћену да стане у своје ограничење.",
  "transcoding.record.origin.RUN_BY_SCRYER": "Како их је Scryer покренуо",
  "transcoding.record.origin.AWAITING_REPORT":
    "Радник још није пријавио аргументе које је покренуо",
  "transcoding.record.notReportedYet": "Још није пријављено",
  "transcoding.record.origin.NOT_REPORTED":
    "Радник није пријавио аргументе за ово покретање",
  "transcoding.record.notReported": "Није пријављено",
  "transcoding.record.origin.REPORTED_BY_WORKER": "Како их је радник покренуо",
  "transcoding.record.commandLine": "Командна линија",
  "transcoding.record.noArguments": "Још нема забележених аргумената.",
  "transcoding.record.refused":
    "Scryer није могао да састави аргументе ({{code}}).",
  "transcoding.record.executor": "Покренуто на",
  "transcoding.record.executor.SCRYER_FFMPEG": "Scryer-ов ffmpeg",
  "transcoding.record.executor.SSH_HOST": "SSH хост",
  "transcoding.record.executor.REMOTE_WORKER": "Удаљени радник",
  "transcoding.record.encoderLibrary": "Библиотека кодера",
  "transcoding.record.ffmpegVersion": "Верзија ffmpeg-а",
  "transcoding.record.ffmpegRelease": "Издање ffmpeg-а",
  "transcoding.record.distribution": "Верзија ffmpeg-а",
  "transcoding.record.distribution.SCRYER_MANAGED":
    "scryer-ffmpeg, којим управља Scryer",
  "transcoding.record.distribution.SCRYER_FORK": "scryer-ffmpeg",
  "transcoding.record.forkReleaseTag": "Издање scryer-ffmpeg",
  "transcoding.record.forkLevel": "Ниво форка",
  "transcoding.field.audioAction": "Аудио записи",
  "transcoding.field.bitDepth": "Битска дубина",
  "transcoding.field.bitratePerChannel": "Проток по каналу",
  "transcoding.field.channels": "Канали",
  "transcoding.field.effort": "Труд",
  "transcoding.field.encoder": "Кодер",
  "transcoding.field.ffmpegAudio": "ffmpeg подешавања звука",
  "transcoding.field.ffmpegVideo": "ffmpeg подешавања видеа",
  "transcoding.field.format": "Формат",
  "transcoding.field.hardware": "Хардвер",
  "transcoding.field.byContent": "Бирај подешавања кодера по типу садржаја",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "Језици",
  "transcoding.field.level": "Ниво",
  "transcoding.field.lossless": "Звук без губитака",
  "transcoding.field.quality": "Квалитет",
  "transcoding.field.qualityScale": "Квалитет (1 до 10)",
  "transcoding.field.rav1e": "rav1e подешавања",
  "transcoding.field.resolution": "Резолуција",
  "transcoding.help.effort":
    "Више труда даје мању датотеку истог квалитета и траје дуже.",
  "transcoding.help.byContent":
    "Scryer разликује аниме и анимацију од играног садржаја и додаје сопствено подешавање кодера за ту врсту слике. Квалитет, проток и брзина остају како су подешени.",
  "transcoding.help.expertBlank":
    "Оставите поље празно да бисте користили подразумевану вредност кодера.",
  "transcoding.help.qualityScale": "10 је највиши квалитет и највећа датотека.",
  "transcoding.help.resolution":
    "Опција „Исто као извор“ задржава оригиналну величину кадра.",
  "transcoding.help.simpleVideo":
    "На нивоу Једноставно, HDR се обрађује аутоматски, а Scryer бира битску дубину, труд и хардвер.",
  "transcoding.encoder.REMOTE_WORKER": "Удаљени радник",
  "transcoding.encoder.IN_SCRYER": "У Scryer-у",
  "transcoding.encoderHelp.REMOTE_WORKER":
    "Радник који покрећете на другом рачунару кодира помоћу ffmpeg-а, уз хардверске кодере где их има.",
  "transcoding.encoderHelp.IN_SCRYER":
    "Scryer сам кодира AV1, на рачунару на коме ради.",
  "transcoding.level.SIMPLE": "Једноставно",
  "transcoding.level.INTERMEDIATE": "Средње",
  "transcoding.level.EXPERT": "Стручно",
  "transcoding.levelHelp.SIMPLE":
    "Изаберите предефинисани квалитет; Scryer бира остало.",
  "transcoding.levelHelp.INTERMEDIATE":
    "Подесите квалитет од 1 до 10 и изаберите HDR, битску дубину, труд и хардвер.",
  "transcoding.levelHelp.EXPERT":
    "Све из нивоа Средње, плус сопствена подешавања кодера.",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.resolution.SAME_AS_SOURCE": "Исто као извор",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "Висок квалитет",
  "transcoding.qualityPreset.BALANCED": "Уравнотежено",
  "transcoding.qualityPreset.SMALL_FILE": "Мања датотека",
  "transcoding.hdr.AUTOMATIC": "Аутоматски",
  "transcoding.hdr.TO_SDR": "Конвертуј у SDR",
  "transcoding.hdr.KEEP": "Задржи HDR",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION": "Задржи HDR, избаци Dolby Vision",
  "transcoding.bitDepth.TEN": "10-битно",
  "transcoding.bitDepth.EIGHT": "8-битно",
  "transcoding.bitDepth.SAME_AS_SOURCE": "Исто као извор",
  "transcoding.effort.SLOW": "Споро (мања датотека)",
  "transcoding.effort.NORMAL": "Нормално",
  "transcoding.effort.FAST": "Брзо (већа датотека)",
  "transcoding.hardware.PREFER_GPU": "Предност GPU-у",
  "transcoding.hardware.GPU_ONLY": "Само GPU",
  "transcoding.hardware.CPU_ONLY": "Само CPU",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "Конвертуј сваки запис",
  "transcoding.audioAction.ADD_STEREO_TRACK": "Додај стерео запис",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "Стерео",
  "transcoding.audioChannels.SAME_AS_SOURCE": "Исто као извор",
  "transcoding.audioChannels.SURROUND_51": "5.1 сураунд",
  "transcoding.lossless.KEEP": "Задржи записе без губитака",
  "transcoding.lossless.CONVERT": "Конвертуј записе без губитака",
  "transcoding.audioLanguages.ALL": "Сви језици",
  "transcoding.audioLanguages.ORIGINAL_AND_USER": "Оригинални и пожељни језици",
  "transcoding.rav1eTune.PSNR": "PSNR",
  "transcoding.rav1eTune.PSYCHOVISUAL": "Психовизуелно",
  "transcoding.expert.encoder": "Кодер",
  "transcoding.expert.crf": "CRF (константни квалитет)",
  "transcoding.expert.preset": "Предефинисано",
  "transcoding.expert.filmGrain": "Филмско зрно",
  "transcoding.expert.tune": "Подешавање",
  "transcoding.expert.keyframeInterval": "Интервал кључних кадрова",
  "transcoding.expert.pixelFormat": "Формат пиксела",
  "transcoding.expert.toneMap": "Мапирање тонова",
  "transcoding.expert.scaler": "Скалер",
  "transcoding.expert.encoderParams": "Параметри кодера",
  "transcoding.expert.extraArgs": "Додатни ffmpeg аргументи",
  "transcoding.expert.maxBitrateKbps": "Највећи проток (kbps)",
  "transcoding.expert.bufferKbits": "Бафер протока (kbit)",
  "transcoding.expert.deinterlace": "Уклањање проплитања",
  "transcoding.expert.bitrateKbps": "Проток (kbps)",
  "transcoding.expert.vbr": "VBR режим",
  "transcoding.expert.frameDuration": "Трајање оквира",
  "transcoding.expert.application": "Намена",
  "transcoding.expert.downmix": "Смањење броја канала",
  "transcoding.expert.loudness": "Гласноћа",
  "transcoding.expert.trackRule": "Правило записа",
  "transcoding.expert.speed": "Брзина",
  "transcoding.expert.quantizer": "Квантизатор",
  "transcoding.expert.tiles": "Плочице",
  "transcoding.expert.minKeyframeInterval": "Најмањи интервал кључних кадрова",
  "transcoding.expert.maxKeyframeInterval": "Највећи интервал кључних кадрова",
  "transcoding.expert.lowLatency": "Мало кашњење",
  "transcoding.expert.encoderDefault": "Подразумевана вредност кодера",
  "transcoding.refusal.audioBitrateNotOffered":
    "Тај проток звука није понуђен.",
  "transcoding.refusal.expertSettingsForOtherEncoder":
    "Ова стручна подешавања припадају другом кодеру.",
  "transcoding.refusal.expertValueInvalid":
    "{{field}} има недозвољену вредност.",
  "transcoding.refusal.formatNotOffered":
    "Тај формат није понуђен за овај кодер.",
  "transcoding.refusal.hardwareNotOffered":
    "Тај избор хардвера није понуђен за овај кодер.",
  "transcoding.refusal.nameRequired": "Унесите име.",
  "transcoding.refusal.nameTooLong": "Име је предуго.",
  "transcoding.refusal.profileInUse":
    "Неки профил квалитета користи овај профил транскодирања. Прво поништите тај избор.",
  "transcoding.refusal.profileNameTaken":
    "Профил транскодирања са овим именом већ постоји.",
  "transcoding.refusal.profileNotFound":
    "Овај профил транскодирања више не постоји.",
  "transcoding.refusal.qualityOutOfRange": "Квалитет мора бити од 1 до 10.",
  "transcoding.refusal.qualityProfileNotFound":
    "Овај профил квалитета више не постоји.",
  "transcoding.refusal.qualityProfileNotSaved":
    "Сачувајте овај профил квалитета пре него што за њега изаберете профил транскодирања.",
  "transcoding.refusal.bufferWithoutRateCap":
    "Баферу протока потребан је највећи проток.",
  "transcoding.refusal.rateCapNotHonoured":
    "Кодер не може да одржи овај највећи проток. x265, libaom-av1 и NVENC га одржавају уз бафер; SVT-AV1 га одржава само без бафера.",
  "transcoding.refusal.encoderNotAvailableOnHost":
    "Овај рачунар је премали за транскодирање. Изаберите кодер који ради на другом рачунару.",
  "transcoding.refusal.originalNotChosen":
    "Изаберите да ли се оригинална датотека задржава или брише.",
  "transcoding.refusal.settingNotAtLevel":
    "{{field}} није доступно на овом нивоу.",
  "transcoding.refusal.settingRequired": "{{field}} је обавезно.",
  "transcoding.refusal.tooManyWindows":
    "Распоред може да садржи највише прозора: {{max}}.",
  "transcoding.refusal.unnamedSetting": "Подешавање",
  "transcoding.refusal.windowTimeInvalid":
    "Прозор {{window}} има неважеће време почетка или краја.",
  "transcoding.refusal.windowWithoutDays":
    "Прозор {{window}} нема изабране дане.",
  "transcoding.refusal.workerAlreadyRevoked": "Овај радник је већ опозван.",
  "transcoding.refusal.workerLimitReached":
    "Можете да региструјете највише радника: {{max}}.",
  "transcoding.refusal.workerNameTaken": "Радник са овим именом већ постоји.",
  "transcoding.refusal.workerNotFound": "Овај радник више не постоји.",
  "transcoding.health.scratchNotWritable":
    "Радна фасцикла није прошла тест уписа.",
  "transcoding.health.scratchBelowFloor":
    "Радна фасцикла има мање слободног простора него што је раднику потребно.",
  "transcoding.health.ffmpegMissing": "ffmpeg није пронађен.",
  "transcoding.health.noUsableEncoder":
    "ffmpeg радника не нуди ниједан кодер који Scryer може да користи.",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder":
    "Радник је подешен да користи само хардвер, али ниједан хардверски кодер није прошао тест.",
  "transcoding.health.clockSkew":
    "Сат радника се разликује од Scryer-овог више него што веза дозвољава.",
  "transcoding.health.sourceGuardUnavailable":
    "Радник није могао да обезбеди начин на који ffmpeg чита изворне датотеке, па не прима послове.",
  "transcoding.health.ffmpegTooOld":
    "ffmpeg {{release}} радника је старији од {{minimum}}, најстаријег издања које Scryer користи, па не добија послове.",
  "transcoding.health.ffmpegReleaseUnknown":
    "ffmpeg радника не наводи број издања. Scryer-у је потребан ffmpeg {{minimum}} или новији, па радник не добија послове.",
  "transcoding.workers.title": "Радници",
  "transcoding.workers.help":
    "Радник је рачунар који покреће ffmpeg кодирања за Scryer. Региструјте га овде, па му дајте његов токен.",
  "transcoding.workers.empty": "Нема регистрованих радника.",
  "transcoding.workers.register": "Региструј радника",
  "transcoding.workers.registerHelp":
    "Дајте име раднику. Scryer затим једном приказује токен за његово повезивање.",
  "transcoding.workers.tokenTitle": "Токен за {{name}}",
  "transcoding.workers.tokenHelp":
    "Дајте овај токен раднику да бисте га повезали. Приказује се само сада, ради једном и истиче ако се не искористи.",
  "transcoding.workers.enrolmentHelp":
    "Дајте овај низ за упис раднику да бисте га повезали. Садржи адресу Scryer-ове везе, отисак његовог кључа и токен. Приказује се само сада, ради једном и истиче ако се не искористи.",
  "transcoding.workers.linkNotListening":
    "Веза за раднике не ослушкује, па се приказује само токен. Подесите SCRYER_TRANSCODE_LINK_BIND и SCRYER_TRANSCODE_LINK_ADDRESS и поново покрените Scryer да бисте издавали низове за упис.",
  "transcoding.workers.connected": "Повезан",
  "transcoding.workers.disconnected": "Није повезан",
  "transcoding.workers.tokenExpires": "Токен истиче {{time}}",
  "transcoding.workers.lastSeen": "Последњи пут виђен {{time}}",
  "transcoding.workers.busy": "Кодира",
  "transcoding.workers.idle": "Неактиван",
  "transcoding.workers.takesNoJobs": "Не добија послове",
  "transcoding.workers.rename": "Преименуј",
  "transcoding.workers.revoke": "Опозови",
  "transcoding.workers.revokeTitle": "Опозвати {{name}}?",
  "transcoding.workers.revokeHelp":
    "Радник више не може да се повеже. Остаје на овој листи док га не уклоните.",
  "transcoding.workers.removeTitle": "Уклонити {{name}}?",
  "transcoding.workers.removeHelp":
    "Радник напушта ову листу и више не може да се повеже.",
  "transcoding.workers.runtime": "Ради као",
  "transcoding.workers.runtime.CONTAINER": "Контејнер",
  "transcoding.workers.runtime.NATIVE": "Изворно",
  "transcoding.workers.runtime.UNKNOWN": "Непознато",
  "transcoding.workers.status.REVOKED": "Опозван",
  "transcoding.workers.status.AWAITING_ENROLMENT": "Чека повезивање",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "Токен је истекао",
  "transcoding.workers.status.NEVER_CONNECTED": "Повезан, још се није јавио",
  "transcoding.workers.status.SEEN": "Јавио се",
  "transcoding.workers.system": "Систем",
  "transcoding.workers.cpu": "CPU",
  "transcoding.workers.cpuWithThreads": "{{model}} (нити: {{threads}})",
  "transcoding.workers.memory": "Меморија",
  "transcoding.workers.scratch": "Радни простор",
  "transcoding.workers.scratchFreeOfTotal": "{{free}} слободно од {{total}}",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegFound": "Пронађен",
  "transcoding.workers.ffmpegNotFound": "Није пронађен",
  "transcoding.workers.ffmpegNoRelease": "Нема броја издања",
  "transcoding.workers.ffmpegSource.BUNDLED": "Испоручен уз радника",
  "transcoding.workers.ffmpegSource.OPERATOR": "Изабран у подешавањима радника",
  "transcoding.workers.ffmpegSource.PATH": "Пронађен на системској путањи",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Jellyfin верзија",
  "transcoding.workers.ffmpegSource.UNKNOWN": "Извор непознат",
  "transcoding.workers.encoders": "Кодери",
  "transcoding.workers.hardwareEncoders": "Хардверски кодери",
  "transcoding.workers.standing.current": "Ажуран",
  "transcoding.workers.standing.behind": "Доступно ажурирање: {{version}}",
  "transcoding.workers.standing.behindUnknown": "Доступно ажурирање",
  "transcoding.workers.standing.refused":
    "Превише стар за повезивање; ажурирајте га",
  "transcoding.workers.standing.tooNew":
    "Превише нов за овај Scryer; ажурирајте Scryer",
  "transcoding.workers.standing.latestUnknown": "Најновија верзија непозната",
  "transcoding.refusal.tooManyParkedJobs":
    "Не добија послове: овај радник држи превише одложених послова. Ослободите их да би поново могао да прима послове.",
  "transcoding.refusal.parkedAfterFailedPasses":
    "Не добија послове: овај радник није успео у неколико узастопних пролаза на различитим пословима. Поново добија послове после следећег јављања.",
  "transcoding.refusal.subtitleUnsupported":
    "Ова датотека има запис титла који транскодирање не може да пренесе: TTML, телетекст или формат који Scryer не познаје.",
  "transcoding.notice.losesHdr10Plus":
    "Кодирање избацује HDR10+ динамичке метаподатке извора и задржава само HDR10.",
  "transcoding.notice.losesEmbeddedCaptions":
    "Кодирање избацује титлове за особе оштећеног слуха уграђене у видео извора ({{standards}}).",
  "transcoding.notice.coverNotCarried":
    "Насловне слике извора се не преносе у излаз.",
  "transcoding.notice.interlacedSource":
    "Изворни видео је проплетен ({{fieldOrder}}); проплитање се при кодирању не уклања.",
  "transcoding.notice.hdrColourIncomplete":
    "HDR извор изоставља део описа боја ({{missing}}); кодирање уписује само оно што извор наводи.",
  "transcoding.notice.hdrMasteringNotWritten":
    "Кодер {{encoder}} не добија HDR метаподатке мастеринга нити нивоа осветљености за овај извор.",
  "transcoding.refusal.parkedJobNotFound":
    "Радник више не држи овај одложени посао.",
  "transcoding.workers.parkedBadge": "Одложени послови: {{count}}",
  "transcoding.workers.parkedJobs": "Одложени послови",
  "transcoding.workers.parkedTitle": "Одложени послови на {{name}}",
  "transcoding.workers.parkedHelp":
    "Радник је оставио ове послове по страни пошто на њима изнова није успевао на исти начин. Ослободите посао да би могао поново да се преузме.",
  "transcoding.workers.parkedEmpty": "Овај радник не држи одложене послове.",
  "transcoding.workers.parkedJob": "Посао",
  "transcoding.workers.parkedJobGone": "Посао који више не постоји",
  "transcoding.workers.parkedRun": "Покретање",
  "transcoding.workers.parkedReason": "Разлог",
  "transcoding.workers.parkedStrikes": "Узастопни неуспеси",
  "transcoding.workers.parkedAt": "Одложено",
  "transcoding.workers.parkedRelease": "Ослободи",
  "transcoding.workers.parkedReleaseTitle": "Ослободити овај посао?",
  "transcoding.workers.parkedReleaseHelp":
    "Посао се више не рачуна раднику {{name}} и радник може поново да га преузме.",
  "transcoding.workers.parkedReason.panicLoop":
    "Радник је на њему изнова пао уз panic.",
  "transcoding.workers.parkedReason.crashLoop":
    "Радник се на њему изнова рушио.",
  "transcoding.workers.parkedReason.unknown":
    "Разлог који овај Scryer не познаје.",
  "transcoding.workers.capabilities": "Могућности",
  "transcoding.capabilities.title": "Могућности: {{name}}",
  "transcoding.capabilities.help":
    "Шта су ffmpeg и хардвер овог радника пријавили при последњем јављању.",
  "transcoding.capabilities.none":
    "Овај радник још није пријавио своје могућности.",
  "transcoding.capabilities.unavailable":
    "Радник није могао да прочита ове ffmpeg листе: {{listings}}",
  "transcoding.capabilities.build": "Верзија ffmpeg-а",
  "transcoding.capabilities.licence": "Лиценца",
  "transcoding.capabilities.compiler": "Компајлер",
  "transcoding.capabilities.libraries": "Библиотеке",
  "transcoding.capabilities.libraryBuiltLinked":
    "изграђено {{built}}, покренуто {{linked}}",
  "transcoding.capabilities.configuration": "Configure заставице ({{count}})",
  "transcoding.capabilities.videoEncoders": "Видео кодери",
  "transcoding.capabilities.videoEncodersEmpty":
    "Овај ffmpeg нема ниједан видео кодер који Scryer користи.",
  "transcoding.capabilities.hardware": "Хардвер",
  "transcoding.capabilities.software": "Софтвер",
  "transcoding.capabilities.bitDepths": "Битске дубине",
  "transcoding.capabilities.pixelFormats": "Формати пиксела",
  "transcoding.capabilities.profiles": "Профили",
  "transcoding.capabilities.hardwareDevices": "Типови уређаја",
  "transcoding.capabilities.gpus": "GPU-ови",
  "transcoding.capabilities.gpusEmpty": "GPU није пронађен.",
  "transcoding.capabilities.driver": "Драјвер",
  "transcoding.capabilities.families": "Породице",
  "transcoding.capabilities.encodersPassed": "Кодери који су прошли",
  "transcoding.capabilities.decodersPassed": "Декодери који су прошли",
  "transcoding.capabilities.probes": "Хардверске пробе",
  "transcoding.capabilities.probesEmpty":
    "Ниједна хардверска проба није покренута.",
  "transcoding.capabilities.probePassed": "Прошло",
  "transcoding.capabilities.probeFailed": "Није прошло",
  "transcoding.capabilities.probeKind.ENCODE": "Кодирање",
  "transcoding.capabilities.probeKind.DECODE": "Декодирање",
  "transcoding.capabilities.probeFailure.DEVICE_MISSING":
    "Уређај није пронађен",
  "transcoding.capabilities.probeFailure.SPAWN_FAILED":
    "ffmpeg није могао да се покрене",
  "transcoding.capabilities.probeFailure.EXITED_NON_ZERO":
    "ffmpeg је изашао са грешком",
  "transcoding.capabilities.probeFailure.TIMEOUT": "Време је истекло",
  "transcoding.capabilities.probeFailure.NO_OUTPUT": "ffmpeg није дао излаз",
  "transcoding.capabilities.probeFailure.UNKNOWN": "Непознат разлог",
  "transcoding.capabilities.hwaccels": "Методе хардверског декодирања",
  "transcoding.capabilities.listings": "ffmpeg листе",
  "transcoding.capabilities.decoders": "Декодери ({{count}})",
  "transcoding.capabilities.encoders": "Кодери ({{count}})",
  "transcoding.capabilities.demuxers": "Демултиплексери ({{count}})",
  "transcoding.capabilities.muxers": "Мултиплексери ({{count}})",
  "transcoding.capabilities.filters": "Филтери ({{count}})",
  "transcoding.capabilities.bitstreamFilters":
    "Филтери тока битова ({{count}})",
  "transcoding.capabilities.inputProtocols": "Улазни протоколи ({{count}})",
  "transcoding.capabilities.outputProtocols": "Излазни протоколи ({{count}})",
  "transcoding.capabilities.licence.LGPL21_OR_LATER": "LGPL 2.1 или новија",
  "transcoding.capabilities.licence.LGPL3_OR_LATER": "LGPL 3 или новија",
  "transcoding.capabilities.licence.GPL2_OR_LATER": "GPL 2 или новија",
  "transcoding.capabilities.licence.GPL3_OR_LATER": "GPL 3 или новија",
  "transcoding.capabilities.licence.NONFREE":
    "Неслободно: не сме се даље дистрибуирати",
  "transcoding.capabilities.listing.DECODERS": "Декодери",
  "transcoding.capabilities.listing.ENCODERS": "Кодери",
  "transcoding.capabilities.listing.ENCODER_HELP": "Детаљи кодера",
  "transcoding.capabilities.listing.HWACCELS": "Методе хардверског декодирања",
  "transcoding.capabilities.listing.DEMUXERS": "Демултиплексери",
  "transcoding.capabilities.listing.MUXERS": "Мултиплексери",
  "transcoding.capabilities.listing.FILTERS": "Филтери",
  "transcoding.capabilities.listing.BITSTREAM_FILTERS": "Филтери тока битова",
  "transcoding.capabilities.listing.PROTOCOLS": "Протоколи",
  "transcoding.capabilities.listing.BUILD_CONF": "Конфигурација изградње",
  "transcoding.capabilities.listing.UNKNOWN": "Непозната листа",
  "transcoding.capabilities.vendor.virtio": "Виртуелни GPU",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS":
    "SSH хостовима за транскодирање приступа се преко овог проксија.",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS":
    "Укљученим SSH хостовима за транскодирање приступа се преко овог проксија.",
  "error.proxyUsedByTranscodeSshHostsNamed":
    "SSH хосту за транскодирање {{name}} приступа се преко овог проксија. Прво му изаберите други прокси или га уклоните.",
  "error.proxyUsedByEnabledTranscodeSshHostsNamed":
    "Укљученом SSH хосту за транскодирање {{name}} приступа се преко овог проксија. Прво га искључите или му изаберите други прокси.",
  "transcoding.refusal.mappingTooMany":
    "Радник или SSH хост може да има највише мапирања складишта: {{max}}.",
  "transcoding.refusal.mappingPathRequired":
    "Мапирање {{row}}, {{side}}: унесите путању.",
  "transcoding.refusal.mappingPathTooLong":
    "Мапирање {{row}}, {{side}}: путања је дужа од дозвољене ({{max}} знакова).",
  "transcoding.refusal.mappingPathNotAbsolute":
    "Мапирање {{row}}, {{side}}: унесите пуну путању, од корена диска или дељеног ресурса.",
  "transcoding.refusal.mappingPathInvalid":
    "Мапирање {{row}}, {{side}}: ово није путања која може да се мапира.",
  "transcoding.refusal.mappingDuplicate":
    "Мапирање {{row}} мапира Scryer путању коју друго мапирање већ мапира.",
  "transcoding.refusal.sshHostNameTaken":
    "SSH хост са овим именом већ постоји.",
  "transcoding.refusal.sshHostNotFound": "Овај SSH хост више не постоји.",
  "transcoding.refusal.sshHostLimitReached":
    "Можете да додате највише SSH хостова: {{max}}.",
  "transcoding.refusal.sshHostProxyRequired":
    "Изаберите SSH тунел прокси преко кога се приступа овом хосту.",
  "transcoding.refusal.sshHostProxyNotFound": "Тај прокси више не постоји.",
  "transcoding.refusal.sshHostProxyNotSshTunnel":
    "SSH хосту се приступа преко SSH тунел проксија. Изаберите један.",
  "transcoding.refusal.sshHostProxyDisabled":
    "Укључите прокси пре него што укључите овај хост.",
  "transcoding.refusal.sshHostFfmpegPathInvalid":
    "Унесите име програма, на пример ffmpeg, или пуну путању од највише {{max}} знакова.",
  "transcoding.refusal.sshHostScratchDirRequired":
    "Унесите фасциклу на хосту за излаз кодирања.",
  "transcoding.refusal.sshHostScratchDirInvalid":
    "Радна фасцикла мора бити пуна путања на хосту, од највише {{max}} знакова.",
  "transcoding.refusal.sshHostProxyUnusable":
    "Проксију овог хоста недостаје подешавање потребно Scryer-у за повезивање. Проверите прокси.",
  "transcoding.refusal.sshHostKeyMismatch":
    "SSH кључ хоста не одговара кључу закаченом на његовом проксију.",
  "transcoding.refusal.sshHostConnectFailed":
    "Scryer није могао да се повеже са хостом.",
  "transcoding.refusal.sshHostAuthFailed":
    "Хост није прихватио корисника и кључ проксија.",
  "transcoding.refusal.sshHostExecRefused": "Хост је одбио да покрене команду.",
  "transcoding.refusal.sshHostForwardRefused":
    "Хост је одбио да проследи порт.",
  "transcoding.refusal.sshHostForwardTimedOut":
    "Прослеђивање порта се није отворило на време.",
  "transcoding.refusal.sshHostChannelClosed":
    "Хост је затворио команду пре него што је завршена.",
  "transcoding.refusal.sshHostConnectionLost": "Веза са хостом је изгубљена.",
  "transcoding.refusal.sshHostFfmpegNotFound":
    "ffmpeg није пронађен на подешеној путањи.",
  "transcoding.refusal.sshHostFfmpegNotExecutable":
    "Путања до ffmpeg-а постоји, али не може да се покрене.",
  "transcoding.refusal.sshHostFfmpegExited":
    "ffmpeg је завршио са излазним статусом {{status}}.",
  "transcoding.refusal.sshHostFfmpegSignalled":
    "ffmpeg је заустављен сигналом {{signal}}.",
  "transcoding.refusal.sshHostFfmpegNoVersion": "ffmpeg није пријавио верзију.",
  "transcoding.refusal.sshHostProbeOutputTooLarge":
    "Тест команда је исписала више од {{max}} B.",
  "transcoding.refusal.sshHostProbeTimedOut":
    "Тест се није завршио у року од {{seconds}} с.",
  "transcoding.refusal.sshHostScratchDirMissing":
    "Радна фасцикла не постоји на хосту.",
  "transcoding.refusal.sshHostScratchDirNotWritable":
    "Scryer не може да пише у радну фасциклу на хосту.",
  "transcoding.refusal.sshHostScratchDirUnsafe":
    "Радна фасцикла не сме да садржи % нити контролне знакове.",
  "transcoding.refusal.sshHostScratchDirUnverified":
    "Scryer није могао да потврди да може да прави датотеке у радној фасцикли на хосту.",
  "transcoding.refusal.sshHostFfmpegTooOld":
    "ffmpeg на хосту је превише стар за транскодирање или његово издање не може да се прочита.",
  "transcoding.refusal.sshHostShellUnsupported":
    "Шел за пријаву на хосту није чисто покренуо тест команду. Мора бити POSIX шел чије датотеке за покретање ништа не исписују.",
  "transcoding.refusal.sshHostOsUnsupported":
    "SSH транскодирање подржава само Linux и друге POSIX хостове. Windows хостови још нису подржани.",
  "transcoding.refusal.sshHostRunSideWriteFailed":
    "Scryer није могао да упише излаз који је ffmpeg на хосту вратио, па је покретање заустављено.",
  "transcoding.refusal.sshHostRunDirUnusable":
    "Фасцикла покретања посла на хосту није могла да се отвори.",
  "transcoding.refusal.sshHostRunPidFileUnwritable":
    "Scryer није могао да забележи ffmpeg покретања у радној фасцикли хоста, па је покретање заустављено пре почетка.",
  "transcoding.refusal.sshHostRunTimedOut":
    "Команда на хосту се није завршила на време.",
  "transcoding.refusal.sshHostAnswerUnreadable":
    "Команда на хосту је дала одговор који Scryer није могао да прочита.",
  "transcoding.refusal.sshHostPriorRunUnverified":
    "Процес још ради под ID-јем који је забележило раније покретање, а Scryer не може да потврди да је то ffmpeg тог покретања. Остављен је на миру и ниједно покретање не почиње на хосту док се не заврши.",
  "transcoding.refusal.sshHostPriorRunStuck":
    "ffmpeg ранијег покретања још ради на хосту и није се зауставио када му је то наложено.",
  "transcoding.refusal.sshHostScratchLow":
    "Радна фасцикла хоста има мање слободног простора него што је покретању потребно. Посао чека док се простор не ослободи.",
  "transcoding.refusal.sshHostRunScratchFull":
    "Радној фасцикли хоста понестало је простора током покретања, па је покретање заустављено.",
  "transcoding.refusal.sshHostRunStalled":
    "ffmpeg на хосту предуго није напредовао, па је покретање заустављено.",
  "transcoding.refusal.sshHostForwardUnavailable":
    "Хост није могао да прочита извор преко SSH везе.",
  "transcoding.refusal.sshHostMappedSourceDiffers":
    "Мапирани извор на хосту није иста датотека коју Scryer има, па је извор уместо тога прочитан преко SSH везе.",
  "transcoding.refusal.sshHostMappedSourceUnreadable":
    "Мапирани извор није могао да се прочита на хосту, па је извор уместо тога прочитан преко SSH везе.",
  "transcoding.refusal.sshHostReadinessNotChecked":
    "Овај резултат је сачуван пре него што су постојале провере спремности. Поново тестирајте хост.",
  "transcoding.mappings.open": "Мапирања складишта",
  "transcoding.mappings.title": "Мапирања складишта за {{name}}",
  "transcoding.mappings.help":
    "Када овај рачунар има монтирано Scryer-ово медијско складиште, мапирајте сваку фасциклу како је Scryer види на исту фасциклу како је овај рачунар види. Кодирања тада читају датотеку тамо уместо да се она шаље преко везе.",
  "transcoding.mappings.checkHelp":
    "Пре употребе мапиране датотеке, рачунар проверава да ли је то иста датотека коју Scryer има. Ако се разликује или не може да се прочита, датотека се уместо тога шаље преко везе.",
  "transcoding.mappings.empty":
    "Нема мапирања складишта. Датотеке се шаљу преко везе.",
  "transcoding.mappings.add": "Додај мапирање",
  "transcoding.mappings.removeRow": "Уклони мапирање {{row}}",
  "transcoding.mappings.scryerPath": "Путања у Scryer-у",
  "transcoding.mappings.hostPath": "Путања на овом рачунару",
  "transcoding.mappings.path": "Путања",
  "transcoding.threads.open": "CPU нити",
  "transcoding.threads.openCount": "CPU нити: {{count}}",
  "transcoding.threads.title": "CPU нити за {{name}}",
  "transcoding.threads.help":
    "Колико CPU нити овај рачунар даје кодирању за декодирање, филтере и софтверско кодирање. SVT-AV1 подешава паралелизам у нивоима уместо у нитима, па је са њим број приближан.",
  "transcoding.threads.olderWorker":
    "Радник превише стар да прочита ово подешавање покреће кодирања без њега.",
  "transcoding.threads.automatic":
    "Аутоматски: сваки део кодирања бира за овај рачунар",
  "transcoding.threads.count": "Подеси број нити",
  "transcoding.threads.countLabel": "Нити",
  "transcoding.refusal.threadsOutOfBounds":
    "Унесите број нити од 1 до {{max}}.",
  "transcoding.refusal.threadsCountMismatch":
    "Изаберите аутоматски или унесите цео број нити.",
  "transcoding.sshHosts.title": "SSH хостови",
  "transcoding.sshHosts.help":
    "Рачунар до кога Scryer долази преко SSH тунел проксија да би покретао ffmpeg. Сваки хост истовремено покреће само једно кодирање, као радник.",
  "transcoding.sshHosts.add": "Додај SSH хост",
  "transcoding.sshHosts.edit": "Уреди SSH хост",
  "transcoding.sshHosts.empty": "Нема додатих SSH хостова.",
  "transcoding.sshHosts.noProxies":
    "SSH хосту се приступа преко SSH тунел проксија, а ниједан још није подешен.",
  "transcoding.sshHosts.openProxies": "Подеси проксије",
  "transcoding.sshHosts.enabledFor": "{{name}} укључен",
  "transcoding.sshHosts.through": "Преко {{proxy}}",
  "transcoding.sshHosts.proxyMissing": "проксија који више не постоји",
  "transcoding.sshHosts.proxyMissingHelp":
    "Прокси који је овај хост користио више не постоји. Уредите хост и изаберите други.",
  "transcoding.sshHosts.proxyOffHelp":
    "Прокси овог хоста је искључен, па се хост не користи.",
  "transcoding.sshHosts.dialogHelp":
    "Scryer се повезује са сопственим корисником, кључем и закаченим кључем хоста из проксија.",
  "transcoding.sshHosts.proxy": "SSH тунел прокси",
  "transcoding.sshHosts.proxyPlaceholder": "Изаберите прокси",
  "transcoding.sshHosts.proxyOffOption": "{{name}} (искључен)",
  "transcoding.sshHosts.proxyHelp": "Наведени су само SSH тунел проксији.",
  "transcoding.sshHosts.ffmpegPath": "Путања до ffmpeg-а",
  "transcoding.sshHosts.ffmpegPathHelp":
    "Име програма на PATH-у хоста или пуна путања. Оставите празно за ffmpeg.",
  "transcoding.sshHosts.scratchDir": "Радна фасцикла",
  "transcoding.sshHosts.scratchDirHelp":
    "Фасцикла на хосту у коју кодирања уписују свој излаз.",
  "transcoding.sshHosts.removeTitle": "Уклонити {{name}}?",
  "transcoding.sshHosts.removeHelp":
    "Хост и његова мапирања складишта напуштају ову листу. Ништа се на хосту не мења.",
  "transcoding.sshHosts.test": "Тестирај",
  "transcoding.sshHosts.capabilitiesHelp":
    "Шта је ffmpeg овог хоста пријавио при последњем тестирању: верзију, листе и опције кодера. Хардвер се на SSH хостовима не испитује.",
  "transcoding.sshHosts.neverTested": "Још није тестирано.",
  "transcoding.sshHosts.forwardUnavailable":
    "Не може да отвори прослеђивање на својој локалној адреси ({{address}}), па покреће само послове чији је извор мапиран на њему. {{cause}}",
  "transcoding.sshHosts.forwardRefusedCause":
    "Његов SSH сервер је одбио прослеђивање: проверите да ли AllowTcpForwarding дозвољава удаљено прослеђивање за овог корисника.",
  "transcoding.sshHosts.lastTestPassed":
    "Последњи тест је прошао {{time}}: {{version}}",
  "transcoding.sshHosts.lastTestFailed":
    "Последњи тест није прошао {{time}}: {{problem}}",
  "transcoding.sshHosts.scratchNotChecked":
    "Радна фасцикла није могла да се провери.",
  "transcoding.sshHosts.readiness.title": "Провере спремности",
  "transcoding.sshHosts.readiness.notChecked": "Није проверено",
  "transcoding.sshHosts.readiness.connection": "Веза",
  "transcoding.sshHosts.readiness.connected": "Повезано",
  "transcoding.sshHosts.readiness.notConnected": "Није повезано",
  "transcoding.sshHosts.readiness.ffmpeg": "ffmpeg",
  "transcoding.sshHosts.readiness.ffmpegNotFound": "Није пронађен",
  "transcoding.sshHosts.readiness.encodersListed":
    "Наведени видео кодери: {{encoders}}",
  "transcoding.sshHosts.readiness.noEncodersListed":
    "Нема наведених видео кодера.",
  "transcoding.sshHosts.readiness.listingsUnread":
    "Непрочитане листе: {{listings}}",
  "transcoding.sshHosts.readiness.scratchSpace": "Слободан радни простор",
  "transcoding.sshHosts.readiness.scratchSpaceOk":
    "{{free}} слободно, доња граница {{floor}}",
  "transcoding.sshHosts.readiness.scratchSpaceLow":
    "{{free}} слободно, испод доње границе од {{floor}}",
  "transcoding.sshHosts.readiness.scratchSpaceUnread":
    "Није могло да се прочита",
};

export default sr;

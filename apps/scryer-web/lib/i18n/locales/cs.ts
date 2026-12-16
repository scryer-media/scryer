import type { LocaleDictionary } from "../types";

const cs: LocaleDictionary = {
  "settings.defaultMonitorType": "Výchozí sledování nových titulů",
  "settings.defaultMonitorTypeHelp":
    "Počáteční volba při přidávání nebo vyžádání titulu. Existující tituly a odběry seznamů se nemění.",
  "settings.libraryDefaultTitleTags": "Štítky pro nové tituly",
  "settings.libraryDefaultTitleTagsHelp":
    "Přidávají se ke každému titulu přidanému do této knihovny ručně, ze seznamu nebo schválením žádosti. Tituly nalezené skenováním knihovny a tituly, které tu už jsou, se nemění.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Tato verze Prowlarru není podporována. Aktualizujte Prowlarr na verzi 2.0 nebo novější.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND":
    "Konfiguraci proxy se nepodařilo najít.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "Klient pro stahování má přiřazenou proxy, ale úložiště proxy není zapojeno.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "Úloha obnovovacího hledání nebyla nalezena.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "URL ke stažení vydání je neplatná.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED":
    "Nepodporovaný příznak vydání.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "Název a zdroj vydání jsou povinné a musí mít omezenou délku.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "Vybraný klient vyžaduje protokol vydání.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE":
    "Velikost vydání nesmí být záporná.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "URL vydání nebo seznam příznaků překračuje limit vstupu.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "URL vydání musí používat HTTP, HTTPS nebo platný magnet.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED":
    "Náhradní heslo je povinné.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID":
    "Přeložená data NZB jsou neplatná.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "Klienta pro stahování určeného směrováním se nepodařilo najít.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd vyžaduje klíč API nebo uživatelské jméno a heslo.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Tuto požadovanou položku se nepodařilo najít. Obnovte stránku.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED": "Aktér hledání je vypnutý.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "Aktér hledání už neexistuje.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE":
    "Aktér hledání není dostupný.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID":
    "Neplatný typ média uloženého hledání.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED":
    "Typ média hledání je povinný.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED":
    "Nepodporovaný typ média hledání.",
  "error.reason.ACQUISITION_SEARCH_RUNNING":
    "Hledání pro získávání už probíhá.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "Nepodporovaná verze uloženého hledání.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID":
    "Sezóna a epizoda musí obsahovat číselné hodnoty.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED":
    "Sezóna a epizoda jsou povinné.",
  "error.reason.ACQUISITION_SEASON_INVALID": "Sezóna musí být celé číslo.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "Předmět hledání balíčku sezóny nemá prohledatelný název ani externí ID.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID": "Neplatná hodnota sezóny.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "Profil seedování s tímto názvem už existuje.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND":
    "Profil seedování se nepodařilo najít.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "Vybraná knihovna není dostupná nebo není s tímto koncovým bodem kompatibilní.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "Vybraná sezóna už k tomuto titulu neodpovídá. Obnovte titul a zkuste to znovu.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "Předmět hledání filmu ze seriálu nemá prohledatelný název.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE":
    "Obsah překračuje limit velikosti pro přípravu.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "Tento titul se právě přesouvá. Hledání bude dostupné po dokončení přesunu.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "Titul nebyl nalezen.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Vybraný titul nebyl nalezen.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "Titul nemá název ani externí ID.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "Konfigurace přiřazené přenosové proxy je neplatná.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND":
    "Požadovaná položka nebyla nalezena.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID":
    "Neplatný uložený druh požadované položky.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Neplatná identita úlohy Weaver.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID": "Neplatné ID úlohy Weaver.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "Tento Weaver je pro torrenty příliš starý. Aktualizujte Weaver, abyste ho mohli používat pro torrenty.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "Klíče API mohou používat jen uživatelé, kteří spravují systémová nastavení.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "Deklarace vývojových klíčů API musí mít jedinečná vyhledávací ID.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "Neplatná deklarace vývojového klíče API.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "Vyhledávací ID vývojového klíče API koliduje s klíčem spravovaným uživatelem.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "Vyhledávací ID vývojového klíče API má jiné tajemství.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "Vlastník vývojového klíče API neexistuje.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "Klíče API zadané z prostředí spravuje SCRYER_DEV_API_KEYS.",
  "error.reason.API_KEY_EXPIRED_REVOKED":
    "Platnost klíče API vypršela nebo byl odvolán.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "Popisek klíče API nesmí obsahovat řídicí znaky.",
  "error.reason.API_KEY_LABEL_REQUIRED": "Popisek klíče API je povinný.",
  "error.reason.API_KEY_LABEL_TOO_LONG":
    "Popisek klíče API nesmí být delší než 120 znaků.",
  "error.reason.API_KEY_OWNER_DISABLED": "Vlastník klíče API je deaktivován.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS":
    "Vlastník klíče API už neexistuje.",
  "error.reason.API_KEY_VALUE_INVALID": "Neplatný klíč API.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Oznámení o aktualizaci aplikace není dostupné.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "Existující záloha aplikace nebude přepsána.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag neodpovídá aktuálnímu oznámení o aktualizaci aplikace.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag nesmí být prázdný.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion neodpovídá aktuálnímu oznámení o aktualizaci aplikace.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion musí být striktně novější než spuštěná verze.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion nesmí být prázdná.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "Tato instalace nesplňuje podmínky pro upgrade aplikace.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "Neplatný otisk instalačního programu.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "Pro upgrade aplikace není dost volného místa.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "Úloha upgradu aplikace už běží.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "Žurnál upgradu aplikace zaznamenává nepodporovanou fázi.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "Žurnál upgradu aplikace používá nepodporované schéma.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Není dostupné žádné oznámení o aktualizaci aplikace.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "Spuštěný program nemá nadřazený adresář.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "Běh upgradu aplikace nebyl nalezen.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "Značka v manifestu upgradu neodpovídá expectedTag.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "Verze v manifestu upgradu neodpovídá expectedVersion.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "K provedení této akce nemáte oprávnění.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "K této knihovně nemáte přístup.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "Zařazení doplňkového souboru do fronty nemůže nahradit existující média.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "Zařazení doplňkového souboru do fronty zatím nepodporuje rozsah kolekce.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "Zařazení doplňkového souboru do fronty vyžaduje rozsah titulu nebo epizody.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "Zařazení doplňkového souboru do fronty podporuje jen rozsah titulu a jedné epizody.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "Zařazení doplňkového souboru titulu do fronty podporuje jen filmové tituly.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "Hledání nejlepšího vydání není pro rozsah kolekce podporováno.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND":
    "Položka seznamu blokovaných nebyla nalezena.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "Změna typu média titulu není podporována, protože tituly nelze přesouvat mezi knihovnami.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "Je nutné zadat alespoň jedno pole kolekce.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED": "Index kolekce je povinný.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "Kolekce nebyla nalezena.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED": "Typ kolekce je povinný.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN": "Neznámý typ kolekce.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "Nastavený profil kvality v katalogu chybí.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "Před smazáním souborů na disku je nutné potvrdit náhled smazání.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "Pro tento titul už je stahování ve frontě.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED":
    "Vybraný klient pro stahování je vypnutý.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "Vybraný klient pro stahování neexistuje.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Vybraný klient pro stahování nesplňuje podmínky.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED":
    "Je nutné zadat alespoň jedno pole epizody.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER":
    "Epizodě chybí číslo epizody.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER":
    "Epizodě chybí číslo sezóny.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "Epizoda nebyla nalezena.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "Hledání epizod vyžaduje sezónu.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED": "Typ epizody je povinný.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Neznámý typ epizody.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "Existující stahování už nelze bezpečně nahradit.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "Toto externí ID je už přiřazeno jinému titulu.",
  "error.reason.CATALOG_INDEXER_UNKNOWN":
    "Jeden z vybraných indexerů je neznámý.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "Interaktivní hledání vydání nebylo nalezeno.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "Knihovna nebyla nalezena.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "Štítek je uveden k přidání i k odebrání; zvolte jedno.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "Toto vydání je magnet odkaz a nemá soubor ke stažení.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "Pro tento soubor médií už probíhá mazání.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND": "Soubor médií nebyl nalezen.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "Jazyk metadat musí být jeden z eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces nebo rus.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "Minimální dostupnost musí být jedna z hodnot announced, in_cinemas nebo released.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "Minimální dostupnost platí jen pro filmové tituly.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "Najednou lze stáhnout nejvýše 50 vydání.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND":
    "Entita filmu nebyla nalezena.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG pro tento film nevrátil žádná metadata.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Hledání filmů nemůže obsahovat sezónu ani epizodu.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "Filmový titul nemá kanonickou cestu ke složce.",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "Toto není definovaný štítek; než ho bude možné použít, musí ho správce přidat v Nastavení.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "Není nastaven žádný profil kvality; zvolte globální profil nebo profil kategorie, knihovny či titulu.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "Toto vydání nemá použitelný zdroj ke stažení.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "Čekající přejmenování odkazuje na štítek titulu, který už neexistuje.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "Hlavní soubor filmu lze nastavit jen pro filmové tituly, soubory filmů ze seriálu nebo soubory epizod.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "Zadejte buď ID titulu, nebo dotaz, ne obojí.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "Vyberte alespoň jedno vydání ke stažení.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Toto vydání už ve výsledcích hledání není. Spusťte hledání znovu.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "Vydání nemá protokol.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "Vydání nemá použitelný zdroj ke stažení.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "Velikost vydání neodpovídá podepsanému kandidátovi.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId musí odkazovat na kořenovou složku knihovny titulu.",
  "error.reason.CATALOG_ROOT_REQUIRED":
    "Knihovna titulu musí mít alespoň jednu kořenovou složku.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED": "Hledaný dotaz je povinný.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "Vybraný soubor je mimo kanonickou složku filmu daného titulu.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "Vybrané soubory vydání překračují limit balíčku ke stažení 64 MiB.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "Film ze seriálu nepatří k titulu.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND":
    "Odkaz na film ze seriálu nebyl nalezen.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND":
    "Film ze seriálu nebyl nalezen.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED":
    "Je nutné zadat alespoň jeden film ze seriálu.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Hledání filmů ze seriálu nemůže obsahovat sezónu ani epizodu.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE": "SMG ID musí být kladné číslo.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND":
    "SMG pro tento titul nemá žádný seriál.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID": "Neplatný JSON snímku.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "Titul snímku chybí nebo je nejednoznačný.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS":
    "Titul snímku už neexistuje.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "Je nutné zadat alespoň jeden štítek k přidání nebo odebrání.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "Tituly tohoto typu nemají metadata seriálu.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "Titul může mít nejvýše 50 štítků; po této změně by jich měl víc.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED":
    "Nepodporovaný typ média titulu.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED":
    "Je nutné zadat alespoň jedno pole titulu.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED": "Identita titulu je povinná.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "Název titulu je povinný.",
  "error.reason.CATALOG_TITLE_REQUIRED": "Je nutné zadat alespoň jeden titul.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "Štítek titulu se změnil, zatímco čekalo jeho přejmenování.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "Příliš mnoho souběžných interaktivních hledání.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "TVDB ID musí být číslo.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "Přechod kandidáta musí uvádět očekávané stavy.",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "Místně nastavený měsíční limit požadavků tohoto indexeru byl vyčerpán.",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "Místně nastavený měsíční limit stažení tohoto indexeru byl vyčerpán.",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "Měsíční využití indexeru se nepodařilo spolehlivě ověřit; požadavek byl odmítnut.",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "Měsíční limity požadavků a stažení musí být kladná celá čísla, nebo prázdné pro žádný limit.",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "Minimální počet seederů nesmí být záporný.",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "Položka DNS není adresa serveru DNS; řádek `DNS` přijímá IP adresy.",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "Pro tento typ poskytovatele není k dispozici žádný klient pro správu indexerů.",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "Pro tento typ poskytovatele není k dispozici žádný poskytovatel indexeru.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "Heslo k soukromému klíči přijímají jen tunely SSH.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "Klíč hostitele připínají jen proxy tunelu SSH.",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "Soukromý klíč přijímají jen tunely.",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "Opakování s heslem vyžaduje konkrétního klienta pro stahování.",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "Plugin vrátil neplatná konfigurační pole.",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "Soukromý klíč musí být blok PEM začínající -----BEGIN a končící -----.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "Tento typ poskytovatele nepodporuje synchronizaci spravovaných podřízených indexerů.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED":
    "Typ poskytovatele nesmí být prázdný.",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Indexery Prowlarr nemohou používat řešiče výzev; výzvy řeší Prowlarr.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "Nadřazeným správcovským položkám Prowlarru nelze přiřadit profil seedování.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "Nadřazené správcovské položky Prowlarru nelze namapovat na klienta pro stahování.",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "Proxy tohoto typu nepoužívají protokol řešiče výzev.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "Základní URL proxy musí obsahovat hostitele.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "Základní URL proxy není platná. Zadejte úplnou URL s podporovaným schématem, hostitelem a portem.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED":
    "Základní URL proxy je povinná.",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "Konfigurace proxy nebyla nalezena.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "Proxy je přiřazena zapnutým klientům pro stahování.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "Proxy je přiřazena zapnutým indexerům.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "Konfigurace proxy je přiřazena jednomu nebo více klientům pro stahování.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "Konfigurace proxy je přiřazena jednomu nebo více indexerům.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED":
    "ID konfigurace proxy je povinné.",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND":
    "Konfigurace proxy nebyla nalezena.",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID":
    "Přihlašovací údaje proxy jsou neplatné.",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Proxy je pro tohoto klienta pro stahování vypnutá.",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "Proxy je pro tento indexer vypnutá.",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "Je nutné zadat alespoň jedno pole proxy.",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED": "Název proxy je povinný.",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "Heslo proxy vyžaduje uživatelské jméno.",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "Časový limit proxy musí být mezi 1 a 120 sekundami.",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "Základní URL proxy nesmí obsahovat přihlašovací údaje; použijte pole uživatelského jména a hesla.",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "Vzdálené DNS platí jen pro proxy SOCKS.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "Je nutné zadat alespoň jedno pole profilu seedování.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "ID profilu seedování je povinné.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND":
    "Profil seedování nebyl nalezen.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "Profil seedování je stále přiřazen indexeru nebo klientovi pro stahování.",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "Proxy SOCKS4 nepřenášejí přihlašovací údaje; pro proxy s ověřením použijte SOCKS5.",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "Základní URL proxy SOCKS4 musí používat socks4 nebo socks4a.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "Schémata socks5h:// a socks4a:// překládají názvy na proxy. Pro místní překlad použijte socks5:// nebo socks4://.",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "Základní URL proxy SOCKS5 musí používat socks5 nebo socks5h.",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID":
    "Soukromý klíč SSH se nepodařilo přečíst.",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "Tunely SSH nepřijímají hesla; použijte soukromý klíč Ed25519 nebo ML-DSA.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "Tunely SSH vyžadují soukromý klíč Ed25519 nebo ML-DSA.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "Tunely SSH vyžadují uživatelské jméno.",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "Základní URL tunelu SSH musí používat ssh.",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "Uložený protokol proxy neodpovídá jejímu poskytovateli.",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "Testovací URL musí používat HTTP nebo HTTPS a nesmí obsahovat přihlašovací údaje.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "Toto sledované stahování se právě zpracovává.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND":
    "Sledované stahování nebylo nalezeno.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "Ignorovat lze jen stahování, jehož import je zablokovaný nebo selhal.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_WAITING_FOR_IMPORT_RETRY":
    "Nyní lze opakovat pouze import, který čeká na další pokus.",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE":
    "MTU tunelu je mimo povolený rozsah.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "Adresa rozhraní WireGuard je neplatná.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "Tunely WireGuard vyžadují alespoň jednu adresu rozhraní; zkopírujte řádek `Address` z konfigurace WireGuard (například `10.6.0.2/32`).",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "Základní URL WireGuard musí používat wireguard.",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "Veřejný klíč protějšku, předsdílený klíč, adresy tunelu, servery DNS, MTU a keepalive přijímají jen tunely WireGuard.",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID":
    "Klíče WireGuard jsou neplatné.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "Tunely WireGuard se ověřují klíči, ne uživatelským jménem a heslem.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "Tunely WireGuard nemají klíč hostitele, který by šlo resetovat.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "Tunely WireGuard vyžadují veřejný klíč protějšku ze sekce `[Peer]`.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "Tunely WireGuard vyžadují soukromý klíč; klíče WireGuard jsou 32 bajtů v base64, přesně jak je vypíše `wg genkey` (44 znaků končících `=`).",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "Úlohy stažení vydání je nutné spouštět mutací pro stažení.",
  "error.reason.JOB_TASK_FAILED": "Požadovaná úloha na pozadí selhala.",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "Úlohy hledání pro získávání je nutné spouštět mutací hledání pro získávání.",
  "error.reason.JOB_ACTION_PERMISSION_DENIED":
    "K provedení této akce nemáte oprávnění.",
  "error.reason.JOB_ALREADY_RUNNING": "Tato úloha už běží.",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "Úlohy upgradu aplikace je nutné spouštět mutací upgradu aplikace.",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN":
    "Kódování obrázků se ukončuje.",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "Obnovení knihovny na pozadí je dočasně vypnuto.",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "Spuštění vlastní úlohy neuvádí skript.",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "Spuštění vlastní úlohy vyžaduje ID plánovaného skriptu, který se má spustit.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "Přírůstkové objevování vyžaduje aktivní generaci.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "Přírůstkové objevování vyžaduje předchozí otisk.",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "Vysypávání koše už probíhá.",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN":
    "Doplňování úplných hashů se ukončuje.",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED": "K této knihovně nemáte přístup.",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "Úlohy mazání knihovny je nutné spouštět smazáním knihovny.",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "Operace s umístěním je nutné spouštět mutací operace s umístěním.",
  "error.reason.JOB_IMPORT_JOBS_INVALID":
    "Importy začínají po dokončení stahování nebo po zařazení ručního importu do fronty.",
  "error.reason.JOB_SERVICE_PASS_JOBS_INVALID":
    "Tento průchod se spouští, když ho spustí jeho služba na pozadí.",
  "error.reason.JOB_OWN_FLOW_JOBS_INVALID":
    "Tato úloha se spouští ze své vlastní obrazovky, ne ze seznamu úloh.",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "Úlohy mazání souborů médií je nutné spouštět mutací mazání souboru médií.",
  "error.reason.JOB_NO_LIBRARIES":
    "Tato úloha nemá žádné knihovny, na kterých by mohla běžet.",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "Tato úloha může běžet jen podle nastaveného plánu.",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "Tuto položku koše nelze obnovit, protože její původní cesta je mimo kořenové složky knihovny.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "Dávky koše nemohou obsahovat stejnou položku vícekrát.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "Dávky koše jsou omezeny na 250 položek.",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "Vyberte alespoň jednu položku koše.",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND": "Položka koše nebyla nalezena.",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "Pro tuto položku koše už probíhá operace.",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "Úlohy trvalého odstranění z koše je nutné spouštět mutací koše.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "Pro tuto položku koše už probíhá obnovení.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "Pro jeden z vybraných cílů už probíhá obnovení z koše.",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "Úlohy obnovení z koše je nutné spouštět mutací obnovení z koše.",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "Náhled obnovení z koše je zastaralý; znovu zkontrolujte volbu při konfliktu.",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "Cíl obnovení nebyl nahrazen, protože to není běžný soubor.",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "Soubor nebyl nahrazen, protože koš není dostupný.",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "Cíl obnovení se po potvrzení změnil; zobrazte náhled a zkuste tuto položku znovu.",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "Tento plánovaný skript už běží.",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED":
    "Tento plánovaný skript je vypnutý.",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "Tento plánovaný skript už neexistuje.",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "Skript nebyl nalezen.",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT":
    "Tento skript není plánovaný skript.",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "Vybrané položky koše nemohou mít stejný cíl obnovení.",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "Vyberte soubory, sezóny nebo tituly, jejichž skóre chcete obnovit.",
  "error.reason.JOB_SYMLINK_REFUSED":
    "Cíl obnovení nebyl nahrazen, protože je to symbolický odkaz.",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "Úlohy mazání titulu je nutné spouštět mutací mazání titulu.",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "Úlohy přejmenování titulu je nutné spouštět mutací přejmenování.",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "Nemáte oprávnění zobrazit koš.",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "Bylo dosaženo limitu hloubky automatického vyhledávání titulů.",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE":
    "Velikost dávky musí být kladná.",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "Kolekce nepatří k tomuto titulu.",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "Nastavená kořenová složka je neplatná.",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "Výchozí knihovny nelze smazat.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Tento typ médií nemá výchozí knihovnu.",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "Zvolte výchozí sledování, které tato knihovna podporuje.",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "Mazání jednoho souboru nesmaže složku.",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "Tuto cestu nelze smazat, protože je mimo nastavené kořenové složky.",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "Tuto cestu nelze smazat, protože nemá nadřazenou složku.",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING": "Tato knihovna se už maže.",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "Cílová složka obsahuje nezávislou nebo nevyřešenou hranici titulu.",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "Tento soubor z koše nelze obnovit, protože jeho cíl je obsazený.",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "Neplatná volitelná skupina ve složce epizod.",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID":
    "Neplatný vzor složky epizod.",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED":
    "Je vyžadováno alespoň jedno ID epizody.",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED":
    "Je nutné vybrat alespoň jednu epizodu.",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND":
    "Externí titulky nebyly nalezeny.",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "Čekající soubor importu se nepodařilo připojit k vybranému filmu.",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "Čekající soubor importu se nepodařilo přiřadit k vybraným epizodám.",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "Cílová složka už obsahuje jiné složky titulů; je to organizační složka, ne složka titulu.",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "Konflikty vlastnictví složek nelze přiřadit ani převzít.",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "Propojená složka vyžaduje před skenováním výslovné vyřešení vlastnictví.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_LIBRARY":
    "Propojená složka odkazuje do složky knihovny, proto nebyla převedena.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_TITLE_FOLDER":
    "Propojená složka odkazuje do složky jiného titulu, proto nebyla převedena.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_UNAVAILABLE":
    "Cíl propojené složky nelze přečíst, proto nebyla převedena.",
  "error.reason.LIBRARY_LINKED_FOLDER_LINKS_NOT_SUPPORTED":
    "Úložiště této knihovny nepodporuje odkazy, proto propojená složka nebyla převedena.",
  "error.reason.LIBRARY_LINKED_FOLDER_CONVERSION_FAILED":
    "Propojenou složku se nepodařilo převést na složku odkazů.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "Toto stahování nemá ověřenou historii stažení ze Scryeru. Nebylo přidáno na seznam blokovaných ani smazáno a nebylo požádáno o vyhledání náhrady.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "Tato položka klienta teď patří jinému stahování. Obnovte frontu a zkuste to znovu.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "Toto stahování už bylo importováno, selhalo nebo bylo ignorováno, takže jeho varování už nelze změnit.",
  "error.reason.STANDBY_NOT_FOUND": "Tento uložený kandidát již neexistuje.",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "Tento uložený kandidát již není dostupný. Obnovte seznam a zkuste to znovu.",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "Uložené vydání se nepodařilo zařadit do fronty. Zůstává dostupné pro další pokus.",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "Toto vydání je na seznamu blokovaných pro tento titul. Pro zařazení do fronty jej ze seznamu odeberte.",
  "error.reason.STANDBY_ALREADY_ACTIVE":
    "Toto vydání už je ve frontě stahování.",
  "error.reason.STANDBY_TITLE_BUSY":
    "Pro tento titul právě probíhá jiné hledání nebo zařazení do fronty. Zkuste to znovu, až skončí.",
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET": "Účet nemá nastavené heslo.",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "Neznámý nárok na schopnost aktéra.",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "Účet admin je vypnut proměnnou SCRYER_DISABLE_DEFAULT_ADMIN; před použitím výchozího správce toto nastavení odeberte a restartujte.",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED": "Heslo správce je povinné.",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET vyžaduje SCRYER_ADMIN_PASSWORD nebo SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED":
    "Uživatelské jméno správce je povinné.",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN vyžaduje jiného zapnutého místního plného správce s použitelným heslem.",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Jméno Anonymous je vyhrazeno pro přiřazení auditu v režimu bez ověření.",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Relace ověření byla zneplatněna.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "Tento balík zálohy je šifrovaný a vyžaduje heslo.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "Tato záloha obsahuje něco jiného než soubory a složky, takže ji nelze obnovit.",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID": "Balík zálohy je neplatný.",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND":
    "Balík zálohy nebyl nalezen.",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "Na disku není dost volného místa na rozbalení této zálohy pro obnovu.",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "Balík zálohy se stále vytváří.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "Tabulky zálohy neodpovídají tomu, co tato verze Scryeru umí obnovit.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "Tato záloha obsahuje více položek, než má záloha Scryeru, takže ji nelze obnovit.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "Manifest kontrolních součtů zálohy je neúplný.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH":
    "Kontrolní součet zálohy neodpovídá.",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED":
    "Zálohu se nepodařilo vytvořit.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "Neznámý subjekt stažení zálohy.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "Název souboru v tokenu pro stažení zálohy neodpovídá požadavku.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID":
    "Neplatný token pro stažení zálohy.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "Neplatný druh tokenu pro stažení zálohy.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Subjekt tokenu pro stažení zálohy neodpovídá aktérovi.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "Subjekt tokenu pro stažení zálohy je prázdný.",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "Šifrovací metadata zálohy jsou neplatná.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "Export zálohy vyžaduje nastavený hlavní šifrovací klíč.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "Export zálohy vyžaduje neprázdné heslo.",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID":
    "Neplatný název souboru zálohy.",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "Tato verze formátu zálohy není podporována.",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID":
    "Manifest zálohy je neplatný.",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING": "Chybí manifest zálohy.",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND":
    "Metadata zálohy nebyla nalezena.",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "Cesta části zálohy vede mimo kořen balíku.",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "Cesta části zálohy musí být běžný soubor.",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "Cestu části zálohy nelze přečíst.",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "Pro úplné zálohy je heslo zálohy povinné.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID":
    "Data tajných údajů zálohy jsou neplatná.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING":
    "Chybí data tajných údajů zálohy.",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "Počáteční správce nemá použitelné přihlašovací údaje.",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "Nový počáteční správce vyžaduje SCRYER_ADMIN_PASSWORD nebo SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "U aktuálního uživatele nelze změnit stav přihlášení.",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Účet admin nelze vytvořit, dokud je SCRYER_DISABLE_DEFAULT_ADMIN nastaveno na true.",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER":
    "Aktuálního uživatele nelze smazat.",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "Výchozího správce nelze smazat; místo toho mu vypněte přihlášení.",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "Posledního plného správce nelze smazat.",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "Poslednímu plnému správci nelze snížit oprávnění.",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "Účet admin nelze vypnout bez jiného použitelného správce.",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "Posledního použitelného plného správce nelze vypnout.",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Účet admin nelze zřídit ani vybrat, dokud je SCRYER_DISABLE_DEFAULT_ADMIN nastaveno na true.",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "Nemůžete si odebrat vlastní přístup ke správě uživatelů nebo oprávnění.",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "Nemůžete resetovat vlastní ověřovací faktory.",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "Pro tohoto uživatele nelze určit podpisový klíč pro stažení zálohy.",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "Pro tohoto uživatele nelze určit podpisový klíč kandidáta vydání.",
  "error.reason.SECURITY_CONNECTION_DISABLED":
    "Toto připojení pro přihlášení je vypnuté.",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "Toto připojení není nastaveno pro externí přihlášení.",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "Pro externí účet se nepodařilo přidělit uživatelské jméno Scryeru.",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "Neplatné přihlašovací údaje.",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE":
    "Přihlašovací údaje nejsou dostupné.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT":
    "Aktuální heslo je nesprávné.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID": "Neplatné aktuální heslo.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED":
    "Aktuální heslo je povinné.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "Pro opětovné ověření je nutné aktuální heslo.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "Zjistitelný přístupový klíč se během ověřování změnil.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "Zjistitelný přístupový klíč nepatří zjištěnému uživateli.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Zjistitelný přístupový klíč nebyl nalezen.",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "Účet Emby už je propojen nebo pozván.",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Připojení Emby nemá ověřenou identitu serveru.",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Přihlášení přes Emby Connect je pro toto připojení vypnuto.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Pozvánky Emby vyžadují uložený integrační klíč API.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Pozvánky Emby vyžadují výběr uživatele Emby ze seznamu.",
  "error.reason.SECURITY_EMBY_SIGN_FAILED": "Přihlášení přes Emby selhalo.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "Hlavička šifrované zálohy je zkrácená.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "Hlavička metadat šifrované zálohy je zkrácená.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "Metadata šifrované zálohy jsou zkrácená.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "Délka dat šifrované zálohy je neplatná.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "Délka dat šifrované zálohy je zkrácená.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "Data šifrované zálohy jsou zkrácená nebo neplatná.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "Tato verze šifrované zálohy není podporována.",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "Externě spravovaní uživatelé si nemohou nastavit heslo Scryeru.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED": "Externí účet je vypnutý.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "Externí účet je vypnutý a musí ho opravit správce.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Externí účet nebyl nalezen.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED":
    "Externí účet není pozván.",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "Den příští zálohy se nepodařilo vypočítat.",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "Balík zálohy se nepodařilo dešifrovat: nesprávné heslo nebo poškozená data.",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "Z hesla se nepodařilo odvodit šifrovací klíč zálohy.",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Ověření zjistitelným přístupovým klíčem se nepodařilo dokončit.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "Ověření přístupovým klíčem se nepodařilo dokončit.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "Registraci přístupového klíče se nepodařilo dokončit.",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Ověření zjistitelným přístupovým klíčem se nepodařilo identifikovat.",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "Nastavený místní čas zálohy se nepodařilo určit.",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Ověření zjistitelným přístupovým klíčem se nepodařilo zahájit.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "Ověření přístupovým klíčem se nepodařilo zahájit.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "Registraci přístupového klíče se nepodařilo zahájit.",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "Účet Jellyfin už je propojen nebo pozván.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "Autorizace připojení Jellyfin se změnila.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "Připojení Jellyfin není dostupné.",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Neplatné přihlašovací údaje Jellyfin.",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Pozvánky Jellyfin vyžadují výběr uživatele Jellyfin ze seznamu.",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Pozvánky Jellyfin vyžadují uložený klíč API Jellyfin, aby Scryer mohl zjistit neměnné ID uživatele.",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "Autorizace propojení Jellyfin se změnila.",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID":
    "ID uživatele Jellyfin je neplatné.",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Ověření uživatele Jellyfin selhalo.",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "Poslední externí přihlášení nelze odpojit bez místního hesla nebo přístupového klíče.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "Výzva k ověření přihlášení už byla použita.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "Platnost výzvy k ověření přihlášení vypršela.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "Výzva k ověření přihlášení byla zneplatněna.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "Výzva k ověření přihlášení není dostupná.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "Uživatel ověření přihlášení není dostupný.",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "Token pro stažení zálohy má chybný formát.",
  "error.reason.SECURITY_MALFORMED_TOKEN": "Token má chybný formát.",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING":
    "Ruční záloha už probíhá.",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "Nové heslo se musí lišit od dočasného hesla.",
  "error.reason.SECURITY_NOT_ENABLED":
    "Tento poskytovatel přihlášení není pro toto použití zapnutý.",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE":
    "Klient OAuth není dostupný.",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "Oprávnění OAuth není způsobilé pro propojení s Jellyfin.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Tokeny OAuth nemohou nést schopnosti aktéra.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "Tokeny OAuth nemohou nést oprávnění aplikace.",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID":
    "Neplatné nároky tokenu OAuth.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "Ověření přístupovým klíčem není nastaveno.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "Neplatná data odpovědi ověření přístupovým klíčem.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "Ověření přístupovým klíčem není dostupné, dokud je přihlášení formulářem vypnuto.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "Výzva přístupového klíče nepatří aktuálnímu uživateli.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Výzva přístupového klíče nepatří k tomuto ověření přihlášení.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED":
    "Platnost výzvy přístupového klíče vypršela.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "Výzva přístupového klíče není vázána na aktéra.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "Výzva přístupového klíče není ověřovacím úkonem.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND":
    "Výzva přístupového klíče nebyla nalezena.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "Výzva přístupového klíče není registračním úkonem.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "Relace výzvy přístupového klíče byla zneplatněna.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "Výzva přístupového klíče uložila ověřovací úkon.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "Výzva přístupového klíče uložila registrační úkon.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "Výzva přístupového klíče má neočekávaný účel ověření.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "Výzva přístupového klíče má neočekávaný účel registrace.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "Přístupový klíč se během ověřování změnil.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "Přístupový klíč nepatří uživateli výzvy.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Přístupový klíč nepatří k tomuto ověření přihlášení.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "Přístupový klíč s tímto ID už je zaregistrován.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Přístupový klíč nebyl nalezen.",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "Faktor přístupového klíče už není dostupný.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "Výzva k opětovnému ověření přístupovým klíčem patří jinému uživateli.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Opětovné ověření přístupovým klíčem není pro tento účet dostupné.",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "Neplatná data odpovědi registrace přístupového klíče.",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "Neplatné nároky tokenu pro změnu hesla.",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "Nepodporovaná verze hashe hesla.",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "Heslo musí mít alespoň {{minLength}} znaků.",
  "error.passwordLengthRequirement":
    "Heslo nesplňuje nastavený požadavek na délku.",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Opětovné ověření heslem není pro tento účet dostupné.",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "Heslo je povinné.",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "Účet Plex už je propojen nebo pozván.",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Pozvánky Plex vyžadují výběr uživatele Plex ze seznamu.",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Pozvánky Plex vyžadují uložený token Plex, aby Scryer mohl zjistit neměnné ID uživatele.",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "Před použitím Plexu k ověřování je nutné vyhledat server Plex.",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "Připravená složka zálohy obsahuje nepodporovanou položku.",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "Přihlášení záchranného správce spravuje prostředí.",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "Uživatel záchranného správce je spravován externě a nelze ho opravit pro místní přihlášení.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "Platnost kandidáta vydání vypršela; hledejte znovu.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "Token kandidáta vydání má prázdný rozsah sady epizod.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "Neplatný druh tokenu kandidáta vydání.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "Tokenu kandidáta vydání chybí ID rozsahu kolekce.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "Tokenu kandidáta vydání chybí ID rozsahu epizody.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "Tokenu kandidáta vydání chybí ID rozsahu sady epizod.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "Tokenu kandidáta vydání chybí ID rozsahu filmu seriálu.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "Token kandidáta vydání vyžaduje nápovědu zdroje.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "Token kandidáta vydání vyžaduje zdrojový titul.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "Rozsah tokenu kandidáta vydání neodpovídá požadavku.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Subjekt tokenu kandidáta vydání neodpovídá aktérovi.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "Titul tokenu kandidáta vydání neodpovídá požadavku.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "Token kandidáta vydání má neznámý rozsah.",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "Vydání hlásí méně seederů, než je minimum pro tento indexer.",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "Požadovaný faktor ověření přihlášení není dostupný.",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "Uživatelské jméno recovery-admin je vyhrazeno pro obnovu instance.",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Omezené ověřovací tokeny nemohou nést schopnosti aktéra.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME je v konfliktu s existujícím uživatelským jménem; použijte přesně jeho uložený zápis.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME musí označovat nevyhrazeného místního správce.",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "Vybraný počáteční účet už musí být zapnutým místním plným správcem; při zablokování použijte obnovu.",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "Vybraný uživatel Emby nebyl na nastaveném serveru nalezen.",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "Vybraný uživatel Jellyfin nebyl na nastaveném serveru nalezen.",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "Vybraný uživatel Plex nebyl v nastaveném účtu nalezen.",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "Délka relace musí být 1 až 365 dní.",
  "error.reason.SECURITY_TOKEN_INVALID": "Neplatný token.",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS":
    "Subjekt tokenu už neexistuje.",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN": "Neznámý subjekt tokenu.",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED": "TOTP už je zapnuté.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "Výzva TOTP vypršela nebo neexistuje. Přihlaste se znovu.",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "Platnost výzvy k registraci TOTP vypršela.",
  "error.reason.SECURITY_USERNAME_REQUIRED": "Uživatelské jméno je povinné.",
  "error.reason.SECURITY_USER_ALREADY_EXISTS": "Tento uživatel už existuje.",
  "error.reason.SECURITY_USER_NOT_FOUND": "Uživatel nebyl nalezen.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Vlastní heslo změňte ve svém profilu, ne ve správě uživatelů.",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID": "Neplatný hash hesla v2.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "Připojení ověřené externí identity neodpovídá požadovanému připojení.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "Poskytovatel ověřené externí identity neodpovídá požadovanému poskytovateli.",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED":
    "K provedení této akce nemáte oprávnění.",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Dokončené stahování nebylo nalezeno.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "Klient pro stahování má přiřazenou proxy, která je vypnutá.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "ID položky klienta pro stahování je povinné.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Tento klient pro stahování používá proxy, která už neexistuje. Vyberte pro něj jinou proxy.",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED":
    "K této knihovně nemáte přístup.",
  "wanted.downloadStandby": "Stáhnout",
  "wanted.downloadStandbyLabel": "Stáhnout {{name}}",
  "wanted.standbyConflictTitle": "Stahování již probíhá",
  "wanted.standbyConflictDescription":
    "Zařadit {{name}} do fronty vedle těchto stahování, nebo je zrušit a zařadit místo nich.",
  "wanted.standbyQueue": "Zařadit do fronty",
  "wanted.standbyQueuedRefreshFailed":
    "Vydání bylo zařazeno do fronty, ale seznam se nepodařilo obnovit. Obnovte stránku, abyste viděli aktuální stav.",
  "wanted.standbyCancelAndQueue": "Zrušit a zařadit do fronty",
  "wanted.standbyQueuedCancelFailed":
    "Vydání bylo zařazeno do fronty, ale {{count}} konfliktních stahování se nepodařilo zrušit a stále běží.",
  "settings.oauthJellyfinCallbackCopied":
    "URL zpětného volání Jellyfin zkopírována.",
  "settings.oauthClientIdCopied": "ID klienta OAuth zkopírováno.",
  "status.copyFailedSelected":
    "Kopírování se nezdařilo. Text je vybraný; stiskněte Ctrl+C nebo ⌘C.",
  "status.copyFailed":
    "Kopírování se nezdařilo: prohlížeč odmítl přístup ke schránce.",
  "pendingImports.conflict.returnToConflicts": "Zpět na konflikty složek",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "Toto přejmenování složky by ponechalo doplňkový soubor filmu mimo složku titulu. Ponechte název složky, nebo před přejmenováním přesuňte titul i s doplňkovými soubory.",
  "pendingImports.conflict.taskMissing":
    "Tato úloha řešení už není dostupná. Operace s umístěním najdete v Aktivitě, nebo tento panel průběhu zavřete.",
  "pendingImports.conflict.hideProgress": "Skrýt průběh",
  "pendingImports.conflict.showFiles": "Zobrazit soubory",
  "pendingImports.conflict.sampledFiles":
    "Zobrazen je jen vzorek cest; počty zahrnují všechny soubory.",
  "pendingImports.conflict.ownershipHelp":
    "Tento titul už vlastní {{folder}}. Zobrazte náhled možností Převzít vše nebo Ponechat jednu a vyřešte jeho složky, nebo použijte Opravit shodu, pokud tato složka patří jinému titulu.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "Vyberte čekající konflikty složek, které chcete vyřešit.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "Vybraný konflikt už neexistuje. Obnovte stránku.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED":
    "Tento konflikt nelze tímto postupem vyřešit.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "Soubor nebo složka konfliktu už neexistuje. Obnovte přístup nebo knihovnu znovu naskenujte.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "Cesta ke složce konfliktu ukazuje na soubor, ne na adresář.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "Scryer nemá oprávnění číst soubor nebo složku konfliktu.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "Soubor nebo složku konfliktu se nepodařilo přečíst. Zkontrolujte přístup k úložišti a obnovte náhled.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "Náhled konfliktu se nepodařilo připravit. Obnovte náhled, a pokud chyba přetrvá, zkontrolujte protokoly serveru.",
  "pendingImports.conflict.actionableCount":
    "{{failed}} nelze vyřešit a budou přeskočeny.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "Složka je mimo povolené kořenové složky nebo k ní nelze bezpečně přistupovat.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "Vlastnictví složky se změnilo. Obnovte náhled.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "Média potřebná k vyřešení tohoto konfliktu chybí.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "Soubory nebo vlastnictví složky se změnily. Před použitím obnovte náhled.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "Před pokračováním potvrďte uvedená trvalá smazání.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "Soubor se od náhledu změnil. Obnovte náhled.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "Cíl koše není dostupný. Obnovte přístup a zkuste to znovu.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "Složka konfliktu obsahuje film, který odkazuje na jiný titul. Přesuňte každý film do vlastní složky a pak obnovte náhled.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "Tento titul je rozdělen na části, takže ponechání jednoho souboru by odstranilo ostatní. Použijte místo toho Převzít vše.",
  "pendingImports.conflict.select": "Vybrat konflikt",
  "pendingImports.conflict.adoptAll": "Převzít vše",
  "pendingImports.conflict.keepOne": "Ponechat jednu",
  "pendingImports.conflict.title": "Vyřešit konflikty složek",
  "pendingImports.conflict.policy": "Zásady pro média",
  "pendingImports.conflict.leftovers": "Zbývající soubory",
  "pendingImports.conflict.preserveAll": "Zachovat všechny soubory",
  "pendingImports.conflict.mediaOnly": "Zachovat jen soubory médií",
  "pendingImports.conflict.preview": "Obnovit náhled",
  "pendingImports.conflict.sampled":
    "Toto je vzorek. Počty zahrnují celý výběr.",
  "pendingImports.conflict.titleColumn": "Titul",
  "pendingImports.conflict.primary": "Hlavní soubor",
  "pendingImports.conflict.moveBytes": "K přesunu",
  "pendingImports.conflict.recycleBytes": "Do koše",
  "pendingImports.conflict.leftoverFiles": "Zbývající soubory",
  "pendingImports.conflict.renamedFiles": "Přejmenováno: {{count}}",
  "pendingImports.conflict.filesBytes": "Soubory: {{count}} · {{bytes}}",
  "pendingImports.conflict.apply": "Použít řešení",
  "pendingImports.conflict.permanentTitle": "Trvale smazat soubory?",
  "pendingImports.conflict.permanentDescription":
    "Není nastaven žádný koš. {{count}} souborů z náhledu ({{bytes}}) bude trvale smazáno. Tuto akci nelze vrátit zpět.",
  "pendingImports.conflict.permanentConfirm": "Trvale smazat",
  "pendingImports.conflict.previewFailed":
    "Náhled těchto konfliktů se nepodařilo zobrazit. Zkuste to znovu.",
  "pendingImports.conflict.applyFailed":
    "Řešení konfliktů se nepodařilo spustit. Obnovte náhled a zkuste to znovu.",
  "pendingImports.conflict.progress":
    "Vyřešeno {{settled}} z {{total}} konfliktů; {{failed}} selhalo.",
  "pendingImports.conflict.completed":
    "Řešení dokončeno: vyřešeno {{settled}} z {{total}}; {{failed}} selhalo.",
  "pendingImports.conflict.progressUnavailable":
    "Průběh je dočasně nedostupný. Úloha na pozadí může pokračovat; podívejte se do Aktivity.",
  "pendingImports.conflict.operation": "Zobrazit operaci {{id}}",
  "pendingImports.conflict.selectPage": "Vybrat konflikty na této stránce",
  "pendingImports.conflict.selected": "Vybráno: {{count}}",
  "pendingImports.conflict.selectedConflicts": "Konflikty složek: {{count}}",
  "pendingImports.conflict.resolveSelected": "Vyřešit vybrané",
  "move.operationType.FOLDER_CONSOLIDATION": "Sloučení složek",
  "move.operationType.FOLDER_KEEP_ONE": "Ponechat jednu složku",
  "settings.copyVerificationTitle": "Ověření kopie",
  "settings.copyVerificationScope":
    "Platí pro importy z klientů pro stahování a pro přesuny knihoven a kořenových složek. Výchozí je Rychlá. Zvolte Úplná při přesunu z disku, který chcete vymazat.",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "Médium se nepodařilo ověřit, a proto nemůže nahradit existující soubor v knihovně.",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "Tento seznam skladeb nebo doprovodný soubor je nutné zkontrolovat, protože může záviset na dalších souborech.",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "Médium nelze přečíst. Zkontrolujte přístup ke zdroji a zkuste to znovu.",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "Struktura média je poškozená. Před importem zkontrolujte zdrojový soubor.",
  "error.reason.MEDIA_PROBE_ENCRYPTED":
    "Médium je zašifrované a nelze je ověřit.",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED":
    "Soubor je kratší, než udává jeho kontejner, takže jeho část chybí. Import čeká na kontrolu.",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED_DETAIL":
    "Kontejner ({{structure}}) udává {{declaredEnd}}, ale soubor má {{fileLength}}, takže chybí {{missingBytes}}. Import čeká na kontrolu.",
  "media.extentStructure.matroskaSegment": "segment Matroska",
  "media.extentStructure.matroskaSeekEntry": "položka SeekHead Matroska",
  "media.extentStructure.mp4TopLevelBox": "box MP4 nejvyšší úrovně",
  "media.extentStructure.mp4SampleTable": "tabulka vzorků MP4",
  "media.extentStructure.riffSize": "velikost v hlavičce RIFF",
  "media.extentStructure.aviMovi": "seznam movi AVI",
  "media.extentStructure.aviIndex": "index AVI",
  "media.extentStructure.unknown": "neznámá struktura",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "Tento soubor je pro titul označen jako vadný, proto nebyl importován.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "Vadné soubory titulu se nepodařilo zkontrolovat, proto import čeká na kontrolu.",
  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "Scryer se nemůže připojit k bráně metadat, protože se systémové hodiny liší o více než 5 minut. Synchronizujte systémové hodiny a restartujte Scryer.",
  "initialAuth.title": "Nastavení přístupu ke Scryeru",
  "initialAuth.description":
    "Než budete pokračovat, zvolte, zda tato instance vyžaduje přihlášení.",
  "initialAuth.choose": "Jak mají lidé přistupovat ke Scryeru?",
  "initialAuth.passwordMode": "Vyžadovat heslo správce",
  "initialAuth.noAuthMode": "Pokračovat bez ověřování",
  "initialAuth.environment":
    "Vaše spouštěcí prostředí omezuje dostupný režim ověřování.",
  "initialAuth.admin":
    "Nastavte heslo pro účet admin. Použijte alespoň {{minLength}} znaků.",
  "initialAuth.password": "Nové heslo",
  "initialAuth.confirm": "Potvrzení hesla",
  "initialAuth.mismatch": "Hesla se neshodují.",
  "initialAuth.acknowledge":
    "Beru na vědomí, že kdokoli, kdo se k této instanci bez ověřování dostane, může jednat jako správce. Stávající síťová omezení nadále platí.",
  "initialAuth.networkHeading": "Kdo se může ke Scryeru připojit?",
  "initialAuth.networkLocal": "Jen tento počítač",
  "initialAuth.networkLocalBody": "Dostupné na adrese localhost.",
  "initialAuth.networkOther": "Ke Scryeru se mohou připojit i jiné počítače",
  "initialAuth.networkOtherBody":
    "Ke Scryeru se mohou připojit další zařízení ve vaší síti. Projeví se po restartu.",
  "initialAuth.networkContainer":
    "Síťový přístup určují porty, které váš kontejner zveřejňuje.",
  "initialAuth.networkEnvironment":
    "Tato instalace pevně nastavuje adresu Scryeru pomocí SCRYER_BIND.",
  "initialAuth.noAuthNetworkWarning":
    "Bez ověřování získá každý ve vaší síti, kdo se ke Scryeru připojí, plný přístup správce, a přístup bez ověřování z jiných počítačů je zastaralý. Pokud mají Scryer používat i jiné počítače, zvolte místo toho „Vyžadovat heslo správce“.",
  "initialAuth.restartTitle": "Restartovat Scryer",
  "initialAuth.restartBody":
    "Nastavení je uloženo. Jiné počítače se ke Scryeru připojí po jeho restartu.",
  "initialAuth.restartNow": "Restartovat nyní",
  "initialAuth.restartLater": "Restartovat později",
  "initialAuth.restarting": "Restartování Scryeru…",
  "initialAuth.restartUnreachable":
    "Scryer neodpovídá už 45 sekund. Zkontrolujte výstup serveru a pak tuto stránku znovu načtěte.",
  "initialAuth.code": "Instalační kód",
  "initialAuth.codeHelp":
    "Jednorázový kód najdete v konzoli serveru nebo ve výstupu kontejneru či služby. Na desktopu otevřete logs/console.log v datové složce Scryeru. Restart Scryeru kód nahradí.",
  "initialAuth.continue": "Uložit heslo a pokračovat",
  "initialAuth.continueWithout": "Potvrdit bez ověřování a pokračovat",
  "initialAuth.saving": "Ukládání…",
  "initialAuth.loadFailed":
    "Stav nastavení ověřování se nepodařilo načíst. Pro pokračování to zkuste znovu.",
  "initialAuth.retry": "Zkusit znovu",
  "initialAuth.saveFailed": "Nastavení ověřování se nepodařilo uložit.",
  "initialAuth.required": "Před pokračováním dokončete nastavení ověřování.",
  "initialAuth.alreadyCompleted":
    "Nastavení ověřování už bylo dokončeno. Pro pokračování stránku obnovte.",
  "initialAuth.replaceRequired":
    "Přihlaste se dočasným heslem správce a nahraďte ho.",
  "initialAuth.invalidCode":
    "Zadejte instalační kód z konzole serveru, nebo na desktopu ze souboru logs/console.log v datové složce Scryeru.",
  "initialAuth.rateLimited":
    "Příliš mnoho nesprávných instalačních kódů. Počkejte minutu a zkuste to znovu.",
  "initialAuth.modeConflict":
    "Tato volba je v rozporu se spouštěcím prostředím nebo zadaným heslem.",
  "initialAuth.acknowledgeRequired":
    "Potvrďte, že chcete pokračovat bez ověřování.",
  "initialAuth.sessionExpired":
    "Tato dočasná relace vypršela. Pro pokračování se znovu přihlaste.",
  "initialAuth.replacementTitle": "Zvolte nové heslo",
  "initialAuth.replacementDescription":
    "K přihlášení bylo použito dočasné heslo správce. Nahraďte ho jiným heslem, které znáte jen vy.",
  "initialAuth.showPasswords": "Zobrazit hesla",
  "initialAuth.signOut": "Odhlásit se",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED":
    "Externí účet se nepodařilo propojit.",
  "error.reason.CATALOG_TAG_INVALID": "Štítek titulu je neplatný.",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "Zadejte IP adresu, například 127.0.0.1 nebo 192.168.1.20, bez portu.",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "Adresu Scryeru v této instalaci nastavuje SCRYER_BIND, takže ji zde nelze změnit.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "Zvolte adresu, nebo výchozí hodnotu, ne obojí.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer už toto síťové nastavení používá, restart tedy není potřeba.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "Scryer se zde nemůže restartovat sám. Restartujte ho stejným způsobem, jakým jste ho spustili.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "Katalog profilů zpoždění je neplatný.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "Zásady důvěryhodných proxy jsou neplatné.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID":
    "Profil seedování je neplatný.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_DELETE_UNSUPPORTED":
    "Tento klient pro stahování neumí smazat soubory stažení.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_IN_USE":
    "Soubory tohoto stažení stále používá import. Odeberte ho bez nich, nebo to zkuste později.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_MAY_BE_LIBRARY_FILES":
    "Soubory tohoto stažení jsou nebo mohou být soubory knihovny, proto je s ním nelze smazat.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "Deskriptor pluginu není kompatibilní s tímto SDK.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "Deskriptor pluginu požaduje neplatná oprávnění hostitele.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "Klíče API nejsou pro připojení WebSocket podporovány.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "Pro přístup k WebSocketu bez ověřování je vyžadován důkaz webového klienta Scryer.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "Povolený název hostitele je neplatný. Zadejte až 64 názvů hostitelů bez schématu, portu nebo cesty.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "V tomto seznamu chybí název hostitele, který tato stránka používá, takže by vás jeho uložení z této stránky vyloučilo. Nejprve tento název přidejte.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "Než začnete důvěřovat přeposlaným adresám jen od důvěryhodných proxy, přidejte důvěryhodnou proxy.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "Scryer byl otevřen přes název hostitele, který není na seznamu povolených názvů hostitelů.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "URL artefaktu se překládá na soukromý nebo jinak zakázaný cíl.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE":
    "Hostitele artefaktu se nepodařilo přeložit.",
  "error.reason.INDEXER_CATEGORY_MISMATCH":
    "Kategorie indexeru neodpovídá předmětu vydání.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING":
    "Scénové titulky se stále připravují",
  "importHistory.skipReason.ALREADY_IMPORTED": "Již importováno",
  "importHistory.skipReason.DUPLICATE_FILE": "Duplicitní soubor",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED":
    "Zablokováno pravidlem po stažení",
  "importHistory.skipReason.POLICY_MISMATCH": "Neodpovídá zásadám importu",
  "importHistory.skipReason.UNRESOLVED_IDENTITY":
    "Identitu titulu se nepodařilo určit",
  "importHistory.skipReason.UNPARSEABLE_EPISODE":
    "Epizodu se nepodařilo identifikovat",
  "importHistory.skipReason.NO_VIDEO_FILES":
    "Nebyly nalezeny žádné video soubory",
  "importHistory.skipReason.UNWANTED_EXECUTABLES":
    "Stažený obsah obsahuje nežádoucí spustitelné soubory",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS": "Stahování stále probíhá",
  "importHistory.skipReason.SOURCE_CHANGED": "Zdroj se po kontrole změnil",
  "importHistory.skipReason.SOURCE_UNAVAILABLE": "Zdroj je dočasně nedostupný",
  "importHistory.skipReason.DISK_FULL": "Nedostatek místa na disku",
  "importHistory.skipReason.PERMISSION_DENIED": "Přístup odepřen",
  "importHistory.skipReason.PASSWORD_REQUIRED": "Archiv vyžaduje heslo",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "Je potřeba nástroj pro rozbalení archivu",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Časový limit rozbalení archivu vypršel",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "Rozbalení archivu je zablokováno, dokud import nezopakujete",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT":
    "Složka titulu vyžaduje pozornost",
  "error.reason.LIST_SOURCE_RATE_LIMITED":
    "Poskytovatel seznamu požádal o méně požadavků.",
  "error.reason.LIST_SOURCE_UNAVAILABLE":
    "Poskytovatele seznamu se nepodařilo kontaktovat.",
  "error.reason.LIST_SOURCE_FAILED": "Poskytovatel nevrátil čitelný seznam.",
  "error.fallback.accountSecurityVerificationFailed":
    "Ověření zabezpečení účtu selhalo.",
  "error.fallback.connectedAppCouldNotBeRevoked":
    "Propojenou aplikaci se nepodařilo odvolat.",
  "error.fallback.connectedAppsCouldNotBeLoaded":
    "Propojené aplikace se nepodařilo načíst.",
  "error.fallback.connectionFailed": "Připojení selhalo",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "Připojení bylo úspěšné, ale zjišťování z Prowlarru se nepodařilo spustit",
  "error.fallback.connectionTestFailed": "Test připojení selhal",
  "error.fallback.embyConnectTestFailed": "Test Emby Connect selhal",
  "error.fallback.failedToCompleteSetup": "Nastavení se nepodařilo dokončit",
  "error.fallback.failedToCreateLibrary": "Knihovnu se nepodařilo vytvořit",
  "error.fallback.failedToFinalizeImport": "Import se nepodařilo dokončit",
  "error.fallback.failedToLoadImportActivity":
    "Aktivitu importu se nepodařilo načíst.",
  "error.fallback.failedToLoadImportProgress":
    "Průběh importu se nepodařilo načíst",
  "error.fallback.failedToLoadPreview": "Náhled se nepodařilo načíst",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "Stav zjišťování z Prowlarru se nepodařilo načíst",
  "error.fallback.failedToLoadQueue": "Frontu se nepodařilo načíst.",
  "error.fallback.failedToLoadWarmupProgress":
    "Průběh zahřívání se nepodařilo načíst",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "Zjišťování z Prowlarru se nepodařilo restartovat",
  "error.fallback.failedToSave": "Uložení se nezdařilo",
  "error.fallback.failedToUpdateFacetVisibility":
    "Nepodařilo se změnit, které typy médií se zobrazují.",
  "error.fallback.failedToUpdateSponsorPreference":
    "Předvolbu sponzora se nepodařilo změnit.",
  "error.fallback.importFailed": "Import selhal",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "Výsledek vytvoření není jistý. Před dalším pokusem znovu načtěte aplikace OAuth.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "Tento požadavek OAuth má neplatného klienta nebo URI přesměrování.",
  "error.fallback.unableToAuthorizeThisIntegration":
    "Tuto integraci nelze autorizovat.",
  "error.fallback.unableToCancelImport": "Import nelze zrušit.",
  "error.fallback.unableToCreateAPIKey": "Klíč API nelze vytvořit.",
  "error.fallback.unableToDeleteOAuthApplication":
    "Aplikaci OAuth nelze smazat.",
  "error.fallback.unableToLoadAPIKeys": "Klíče API nelze načíst.",
  "error.fallback.unableToLoadOAuthApplications":
    "Aplikace OAuth nelze načíst.",
  "error.fallback.unableToRevokeAPIKey": "Klíč API nelze odvolat.",
  "error.fallback.unableToSaveOAuthApplication": "Aplikaci OAuth nelze uložit.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "Probíhá jiné hledání. Než spustíte toto hledání, počkejte na jeho dokončení nebo ho zrušte.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "Smyčka přesměrování artefaktu ke stažení byla vyčerpána.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "Artefakt ke stažení překročil limit přesměrování.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "Přesměrování artefaktu ke stažení se zacyklilo.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Přesměrování artefaktu ke stažení musí používat URL HTTP(S) nebo magnet.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "Stahování artefaktů není podporováno: není zapojen žádný překladač artefaktů indexeru.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "Automatické hledání vyžaduje titul.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "Automatické hledání vyžaduje titul a nemůže vybrat požadovanou položku.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "Limit šířky pásma musí být nula nebo větší.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "Kanonické odeslání stahování vyžaduje ID stahování.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED": "ID klienta je povinné.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "Test připojení není pro tento typ klienta pro stahování podporován.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "Cíl přesměrování artefaktu ke stažení byl neplatný.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "Přesměrování artefaktu ke stažení nemělo cíl.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "Vydání nemá žádný artefakt ke stažení.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "URL ke stažení bylo přeloženo, ale výsledkem nebylo NZB, magnet URI ani soubor torrent.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "URL artefaktu ke stažení je neplatné.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "Klient pro stahování nemá platnou základní URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "Neplatný konfigurační JSON klienta pro stahování.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "Konfiguraci klienta pro stahování se nepodařilo najít.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd potřebuje klíč API nebo uživatelské jméno a heslo.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED":
    "Klient pro stahování je vypnutý.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "Z konfigurace nelze sestavit základní URL – hostitel je povinný.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "Položku klienta pro stahování se nepodařilo najít.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND":
    "Klienta pro stahování se nepodařilo najít.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "Pro tento typ není nastaven žádný klient pro stahování.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Tento typ klienta pro stahování není podporován.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Klient pro stahování chybí nebo je vypnutý.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "Je nutné zadat alespoň jedno pole konfigurace klienta pro stahování.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "URL nesmí obsahovat vložené přihlašovací údaje.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "URL musí obsahovat hostitele.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "Neplatná URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "URL musí používat http nebo https.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "HTTP stahovač vyžaduje absolutní cestu ke složce pro stahování.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "Složka pro stahování není adresář.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "Do složky pro stahování nelze zapisovat.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "HTTP stahovač potřebuje složku pro stahování.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "Složka pro stahování není dostupná.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE":
    "Stahování nelze pozastavit.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE": "Stahování nelze obnovit.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "URL stahování přes proxy neodpovídá přiřazenému původu indexeru.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "Přiřazená proxy klienta pro stahování je vypnutá.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND":
    "Proxy pro stahování se nepodařilo najít.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "Vybraný klient pro stahování už nesplňuje podmínky. Obnovte směrování a zkuste to znovu.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "Zdrojem stahování musí být URL NZB.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "K zařazení stahování do fronty je nutné uvést zdroj.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Odeslané stahování nebylo nalezeno.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID": "Neplatná hodnota epizody.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Přesměrování artefaktu ke stažení musí používat URL HTTP(S).",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "Toto stahování už bylo HTTP stahovači odesláno.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND":
    "HTTP stahování se nepodařilo najít.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "Do fronty HTTP stahovače nelze zapisovat.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "Frontu HTTP stahovače nelze prohlédnout.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "Nastavení HTTP stahovače je mimo povolený rozsah.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "Nepodporovaný typ média pro hledání podle ID.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "Je vyžadován zdroj artefaktu indexeru.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "Základní URL indexeru není platná.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "Obnovení možností indexeru vyžaduje jeho základní URL.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "Obnovení schopností indexeru nedostalo přiřazenou proxy; přímé odeslání bylo odmítnuto.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "Nastavení indexeru nejsou platná.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND":
    "Konfiguraci indexeru se nepodařilo najít.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "Neplatný kurzor chyb indexeru.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "Mapování indexeru se změnilo; obnovte směrování a zkuste to znovu.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND": "Indexer se nepodařilo najít.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "Tento poskytovatel indexeru není podporován.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "Proxy je pro tento indexer vypnutá.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND":
    "Proxy indexeru se nepodařilo najít.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "Indexer vrátil jinou položku; odeslání bylo odmítnuto.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "Indexer vrátil jinou stránku; odeslání bylo odmítnuto.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "Směrování indexerů není dostupné.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "Nastavení indexeru se během ověřování změnilo; načtěte je znovu a zkuste to znovu.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "Je nutné zadat alespoň jedno pole konfigurace indexeru.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "Magnet vyžaduje protokol torrent.",
  "httpRelease.refusal.detailsUnavailable":
    "Podrobnosti tohoto vydání už nejsou dostupné. Vyhledejte ho znovu a stáhněte ho.",
  "httpRelease.refusal.live":
    "Toto vydání je živé vysílání, které nelze stáhnout.",
  "httpRelease.refusal.upcoming": "Toto vydání ještě nebylo publikováno.",
  "httpRelease.refusal.removed":
    "Toto vydání bylo odstraněno jeho poskytovatelem.",
  "httpRelease.refusal.unsupportedTransport":
    "Toto vydání není nabízeno ve formě, kterou dokáže HTTP downloader stáhnout.",
  "httpRelease.refusal.separateTracks":
    "Toto vydání je nabízeno pouze jako oddělené zvukové a obrazové stopy, které nelze spojit.",
  "httpRelease.refusal.noMediaResource":
    "Toto vydání neobsahuje žádný mediální soubor ke stažení.",
  "httpRelease.refusal.noSubtitleResource":
    "K tomuto vydání nejsou nabízeny titulky v požadovaném jazyce.",
  "httpRelease.refusal.noAudioResource":
    "Požadovaným jazykům zvuku nevyhovuje žádný zdroj médií.",
  "httpRelease.refusal.unsupportedAuth":
    "Tento zdroj vyžaduje přihlášení u poskytovatele, které HTTP stahování nedokáže zajistit.",
  "httpRelease.refusal.unknownContainer":
    "Stažená data se nepodařilo rozpoznat jako podporovaný videokontejner. Částečný soubor byl zachován.",
  "httpRelease.refusal.destinationExists":
    "Cíl už existuje. Existující soubory zůstaly nedotčeny.",
  "httpRelease.refusal.publicationFailed":
    "Stažený soubor se na tomto souborovém systému nepodařilo bezpečně zveřejnit. Částečný soubor byl zachován.",
  "httpRelease.refusal.recoveryUnverified":
    "Existující výstup se nepodařilo ověřit vůči tomuto stahování. Byl zachován ke kontrole.",
  "palette.title": "Barevná paleta",
  "palette.description": "Zvolte vzhled pro svůj účet na všech zařízeních.",
  "palette.scryerDefault": "Výchozí Scryer",
  "palette.slate": "Břidlice",
  "palette.ocean": "Oceán",
  "palette.forest": "Les",
  "palette.plum": "Švestka",
  "palette.ember": "Žhavé uhlíky",
  "palette.graphite": "Grafit",
  "palette.papyrus": "Papyrus",
  "palette.terminal": "Terminál",
  "palette.choose": "Zvolit barevnou paletu",
  "palette.saveFailed":
    "Vzhled se nepodařilo uložit. Byl obnoven předchozí výběr.",
  "titleDelete.refusal.selection": "Vyberte tituly bez duplicit.",
  "titleDelete.refusal.busy": "Mazání již probíhá.",
  "titleDelete.refusal.preview": "Obnovte náhled mazání a potvrďte ho.",
  "titleDelete.refusal.confirmation": "Pro potvrzení smazání zadejte DELETE.",
  "titleDelete.refusal.boundary":
    "Složka titulu musí být uvnitř kořenové složky knihovny, ne přímo v ní.",
  "titleDelete.refusal.ownership":
    "Vlastnictví složky se nepodařilo ověřit. Soubory byly zachovány.",
  "titleDelete.refusal.layout":
    "Složku nebo její obsah není bezpečné smazat jako jeden titul.",
  "titleDelete.refusal.unavailable":
    "Kořenová složka knihovny je nedostupná. Obnovte přístup a vytvořte náhled znovu.",
  "titleDelete.refusal.outsideRoots":
    "Cesta k souboru leží mimo všechny nakonfigurované kořenové složky knihoven. Opravte kořenové složky nebo složku titulu a vytvořte náhled znovu.",
  "queue.attention.downloadPasswordRetry":
    "Čeká se na vyřešení opakovaného pokusu s heslem stahování. Pokud klient tuto úlohu už nemá, odeberte toto stahování.",
  "titleDelete.refusal.recycle":
    "Titul byl smazán, ale některé záznamy v koši se nepodařilo vyprázdnit.",
  "titleDelete.refusal.retry":
    "Vyčištění katalogu selhalo. Před dalším pokusem vytvořte nový náhled.",
  "settings.downloadClientHttpDownloadDir": "Složka pro stahování",
  "settings.downloadClientHttpDownloadDirHelp":
    "Kam se zapisují dokončené soubory a jejich rozpracované části, jak je vidí Scryer. Scryer si frontu tohoto downloaderu ukládá ve složce .scryer-http uvnitř této složky.",
  "settings.downloadClientHttpMaxConcurrentDownloads": "Souběžná stahování",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "Kolik vydání se stahuje najednou (1 až 8).",
  "settings.downloadClientHttpMaxConnectionsPerHost": "Připojení na hostitele",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "Kolik stahování smí najednou stahovat ze stejného serveru (1 až 8).",
  "settings.downloadClientHttpBandwidthLimit":
    "Limit přenosové rychlosti (KiB/s)",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "Omezuje stahování do tohoto počítače a sdílí ho všechna stahování tohoto klienta. Prázdné nebo 0 znamená bez omezení.",
  "settings.downloadClientTorboxApiKey": "Token API",
  "settings.downloadClientTorboxApiKeyHelp": "API token účtu TorBox.",
  "settings.downloadClientTorboxCachedOnly": "Jen z mezipaměti",
  "settings.downloadClientTorboxCachedOnlyHelp":
    "Odmítat stahování, která TorBox ještě nemá v mezipaměti.",
  "httpRelease.refusal.filePathInvalid":
    "Soubor tohoto stahování má cestu, kterou nelze uložit do jeho složky stahování.",
  "httpRelease.refusal.tooManyFiles":
    "Toto stahování má více souborů, než může jedno stahování obsahovat.",
  "httpRelease.refusal.linkKeyInvalid":
    "Soubor tohoto stahování nemá použitelný odkaz.",
  "httpRelease.refusal.linkSourceUnavailable":
    "Soubor tohoto stahování potřebuje odkaz, který tento stahovač nedokáže získat.",
  "httpRelease.refusal.linkRefused":
    "Server opakovaně odmítal odkazy ke stažení souboru.",
  "httpRelease.refusal.linkUnavailable":
    "Pro soubor nebyl dostupný žádný odkaz ke stažení.",
  "httpRelease.refusal.diskFull":
    "Během stahování souboru došlo místo na disku.",
  "error.reason.TORBOX_TOKEN_REJECTED": "TorBox odmítl API token.",
  "error.reason.TORBOX_PLAN_RESTRICTED": "Tarif TorBox tuto funkci nezahrnuje.",
  "error.reason.TORBOX_ACTIVE_LIMIT":
    "Účet TorBox dosáhl limitu aktivních stahování.",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "Účet TorBox je v čekací době a zatím nepřijímá nová stahování.",
  "error.reason.TORBOX_MONTHLY_LIMIT":
    "Účet TorBox dosáhl měsíčního limitu stahování.",
  "error.reason.TORBOX_HOURLY_LIMIT":
    "Byl dosažen hodinový limit nových stahování TorBox.",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "Toto stahování je větší, než tarif TorBox dovoluje.",
  "error.reason.TORBOX_NOT_CACHED":
    "TorBox nemá toto stahování v mezipaměti a tento klient přijímá jen stahování z mezipaměti.",
  "error.reason.TORBOX_INVALID_TORRENT": "TorBox nedokázal přečíst torrent.",
  "error.reason.TORBOX_INVALID_NZB": "NZB nelze přečíst.",
  "error.reason.TORBOX_DUPLICATE_ITEM": "Toto stahování už v účtu TorBox je.",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "TorBox tuto položku nemá.",
  "error.reason.TORBOX_LINK_OFFLINE": "Odkaz ke stažení TorBox je offline.",
  "error.reason.TORBOX_RATE_LIMITED":
    "TorBox omezuje, jak často přijímá požadavky.",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox není dostupný.",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox označil soubor tohoto stahování jako infikovaný.",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox nabízí soubor tohoto stahování jen jako archiv zip.",
  "error.reason.TORBOX_NO_VIDEO_FILE":
    "Toto stahování TorBox neobsahuje žádný video soubor.",
  "error.reason.TORBOX_REMOTE_FAILED":
    "TorBox hlásí, že toto stahování selhalo.",
  "error.reason.TORBOX_ITEM_MISSING": "TorBox už toto stahování nemá.",
  "error.reason.TORBOX_STALLED": "Toto stahování na TorBoxu uvázlo.",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "Názvy souborů tohoto stahování TorBox nelze v tomto systému uložit.",
  "error.reason.TORBOX_SOURCE_MISSING":
    "Toto vydání nemá magnet odkaz, torrent soubor ani NZB, které by šlo poslat do TorBoxu.",
  "error.reason.TORBOX_ACTION_UNSUPPORTED":
    "TorBox tuto akci pro toto stahování nepodporuje.",
  "error.reason.TORBOX_JOB_NOT_FOUND":
    "Tento klient TorBox takové stahování nemá.",
  "error.reason.TORBOX_TOKEN_REQUIRED": "Klient TorBox nemá API token.",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "Účet TorBox obsahuje více položek, než Scryer u nového stahování kontroluje. Odstraňte některé položky v TorBoxu.",
  "settings.publicUrlTitle": "Veřejná URL",
  "settings.publicUrlHelp":
    "Adresa, na které lidé a služby dosáhnou Scryeru, například https://scryer.example.com. Propojování účtů a OAuth používají změnu okamžitě, přístupové klíče (passkey) ji použijí až po restartu Scryeru.",
  "settings.publicUrlLabel": "Veřejná URL",
  "settings.publicUrlEnvironmentLocked":
    "Nastaveno proměnnou SCRYER_PUBLIC_URL. Pro úpravu změňte proměnnou prostředí.",
  "settings.publicUrlInvalid":
    "Nakonfigurovaná veřejná URL je neplatná a nepoužívá se: {{error}}",
  "settings.publicUrlError.invalid_url":
    "Zadejte absolutní URL http nebo https, například https://scryer.example.com.",
  "settings.publicUrlError.wildcard_host":
    "Veřejná URL musí určovat jediného hostitele, ne zástupný vzor.",
  "settings.publicUrlError.credentials":
    "Veřejná URL nesmí obsahovat uživatelské jméno ani heslo.",
  "settings.publicUrlError.query_or_fragment":
    "Veřejná URL nesmí obsahovat parametry dotazu ani fragment.",
  "settings.publicUrlError.path_not_allowed":
    "Scryer je obsluhován z kořene, takže veřejná URL nesmí obsahovat cestu.",
  "settings.publicUrlError.path_mismatch":
    "Cesta ve veřejné URL musí být prázdná nebo odpovídat základní cestě, pod kterou je Scryer obsluhován.",
  "settings.publicUrlError.environment_locked":
    "Veřejná URL je nastavena proměnnou SCRYER_PUBLIC_URL a nelze ji změnit zde.",
  "settings.publicUrlError.save_and_reset":
    "Uložte veřejnou URL, nebo ji vymažte, ne obojí.",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "Tato změna přestane fungovat se zaregistrovanými přístupovými klíči. Pro uložení to potvrďte.",
  "settings.publicUrlPasskeyRestart":
    "Přístupové klíče (passkey) se přizpůsobí změně veřejné URL po restartu Scryeru.",
  "settings.publicUrlClear": "Vymazat veřejnou URL",
  "settings.publicUrlSaved": "Veřejná URL uložena.",
  "settings.publicUrlLoadError": "Veřejnou URL se nepodařilo načíst.",
  "settings.publicUrlSaveError": "Veřejnou URL se nepodařilo uložit.",
  "settings.publicUrlEffectiveValues": "Platné hodnoty",
  "settings.publicUrlColumnSetting": "Nastavení",
  "settings.publicUrlColumnValue": "Hodnota",
  "settings.publicUrlColumnSource": "Zdroj",
  "settings.publicUrlEffective": "Veřejná URL",
  "settings.publicUrlBasePath": "Základní cesta",
  "settings.publicUrlBindAddress": "Vázaná adresa",
  "settings.publicUrlBindPending": "Adresa naslouchání po restartu",
  "settings.networkGroupTitle": "Síť",
  "settings.networkTitle": "Kdo se ke Scryeru dostane",
  "settings.networkHelp":
    "Zvolte, zda Scryer může otevřít jen tento počítač, nebo i jiné počítače ve vaší síti. Změny se projeví po restartu Scryeru.",
  "settings.networkAdvanced": "Pokročilé",
  "settings.networkCustom": "Konkrétní adresa tohoto počítače",
  "settings.networkCustomLabel": "IP adresa",
  "settings.networkCustomHelp":
    "Zadejte IP adresu, která patří tomuto počítači, například jeho adresu ve vaší síti. Scryer ponechá svůj aktuální port.",
  "settings.networkPinnedEnvironment":
    "Tyto ovládací prvky jsou vypnuté, protože SCRYER_BIND v konfiguraci spouštění Scryeru toto nastavení přepisuje. Vývojová spuštění přes cargo xtask serve ho nastavují automaticky. Změňte adresu v konfiguraci spouštění a restartujte Scryer, nebo přepsání odeberte a spravujte ho zde.",
  "settings.networkPinnedContainer":
    "O síťovém přístupu rozhodují porty, které váš kontejner publikuje, takže ho zde nelze změnit.",
  "settings.networkClear": "Použít výchozí",
  "settings.networkSaved": "Síťový přístup byl uložen.",
  "settings.networkLoadError": "Síťový přístup se nepodařilo načíst.",
  "settings.networkSaveError": "Síťový přístup se nepodařilo uložit.",
  "settings.networkPendingSource": "Po restartu",
  "settings.networkRestartPending":
    "Po restartu bude Scryer naslouchat na {{address}}.",
  "settings.networkRestartNow": "Restartovat nyní",
  "settings.networkRestarting": "Restartování Scryeru…",
  "settings.networkRestartUnreachable":
    "Scryer neodpověděl 45 sekund. Pokud jste změnili, kdo se k němu dostane, otevřete ho na nové adrese ({{address}}) nebo zkontrolujte výstup serveru.",
  "settings.networkRestartFailed": "Scryer se nepodařilo restartovat.",
  "settings.networkFallbackTitle":
    "Scryer naslouchá na {{address}} místo na nastavené adrese.",
  "settings.networkFallback.unbindable":
    "Scryer nemohl použít {{address}}, takže zůstal dostupný jen z tohoto počítače. Ověřte, že adresa patří tomuto počítači, a zvolte znovu.",
  "settings.networkFallback.storedInvalid":
    "Uložená síťová adresa není platná, takže Scryer použil výchozí. Zvolte znovu a nahraďte ji.",
  "settings.networkFallback.storedUnreadable":
    "Uloženou síťovou adresu se nepodařilo přečíst, takže Scryer použil výchozí. Zvolte znovu a nahraďte ji.",
  "settings.publicUrlTrustedProxies": "Důvěryhodné proxy servery",
  "settings.publicUrlPasskeyRpId": "ID relying party pro přístupový klíč",
  "settings.publicUrlPasskeyRpOrigin": "Origin přístupového klíče",
  "settings.publicUrlNotSet": "Nenastaveno",
  "settings.publicUrlSourceEnvironment": "Prostředí",
  "settings.publicUrlSourceSettings": "Uložené nastavení",
  "settings.publicUrlSourceDefault": "Výchozí",
  "settings.publicUrlSourcePublicUrl": "Veřejná URL",
  "settings.publicUrlPasskeyWarningTitle":
    "Stávající přístupové klíče přestanou fungovat",
  "settings.publicUrlPasskeyWarningChanged":
    "Přístupové klíče jsou zaregistrovány pro {{rpId}}. Po příštím restartu se přesunou na {{nextRpId}} a každý stávající přístupový klíč přestane fungovat pro přihlášení.",
  "settings.publicUrlPasskeyWarningDisabled":
    "Přístupové klíče jsou zaregistrovány pro {{rpId}}. Tato veřejná URL nemůže nést přístupové klíče (potřebují doménové jméno https nebo localhost), takže po příštím restartu se přístupové klíče vypnou a každý stávající klíč přestane fungovat pro přihlášení.",
  "settings.publicUrlPasskeyWarningCounts":
    "Uživatelé s přístupovými klíči: {{users}}. Bez aplikace autentikátoru jako druhého faktoru: {{passkeyOnly}}. Tito uživatelé budou uzamčeni: nebudou se moci přihlásit, dokud se jejich faktory nenastaví znovu.",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryeru se nepodařilo spočítat zaregistrované přístupové klíče; počítejte s tím, že se někteří uživatelé uzamknou.",
  "settings.publicUrlPasskeyWarningRecovery":
    "Pro obnovení přístupu může administrátor, který se stále dokáže přihlásit, otevřít {{users}} a pro každého uzamčeného uživatele použít {{reset}}; nebo vrátit veřejnou URL zpět a restartovat Scryer; nebo spustit Scryer s SCRYER_RECOVERY_ADMIN_PASSWORD a přihlásit se jako záchranný administrátor.",
  "settings.publicUrlPasskeyWarningConfirm": "Přesto uložit",
  "settings.pluginSettings": "Nastavení pluginu",
  "settings.pluginSettingsLoadFailed":
    "Nastavení pluginu se nepodařilo načíst.",
  "settings.pluginSettingsLoading": "Načítání nastavení pluginu…",
  "settings.additionalArchivePasswords": "Další hesla",
  "settings.additionalArchivePasswordsHelp":
    "Jedno heslo na řádek. Vyzkouší se, pouze pokud archiv vyžaduje heslo.",
  "settings.pluginSecretSaved":
    "Hodnota je uložena. Zadejte náhradu, nebo ji vymažte.",
  "settings.showEnteredPasswords": "Zobrazit zadaná hesla",
  "settings.hideEnteredPasswords": "Skrýt zadaná hesla",
  "settings.pluginSettingsSaveFailed":
    "Nastavení pluginu se nepodařilo uložit.",
  "settings.regoValidationUnavailable":
    "Validace není dostupná. Zkontrolujte připojení a zkuste uložit znovu.",
  "settings.regoValidationFailed": "Ověření pravidla selhalo. Zobrazit chyby.",
  "settings.regoFileAvailability":
    "Dostupné pouze při hodnocení importovaného souboru s mediálními informacemi. Při vyhledávání vydání je input.file null; před čtením polí to ošetřete.",
  "settings.regoExtraAvailability":
    "Atributy poskytnuté indexerem. Klíče se liší podle indexeru a nejsou navrhovány.",
  "settings.regoSnippetLabel": "Úryvek",
  "settings.regoHelper.blockScore":
    "Vrátí standardní blokační penalizaci (-10000). Ostatní položky hodnocení ji mohou stále vyvážit.",
  "settings.regoHelper.sizeGib": "Převede počet bajtů na gibibajty (GiB).",
  "settings.regoHelper.langMatches":
    "Porovná kód jazyka s jiným kódem nebo podporovaným aliasem jazyka.",
  "settings.regoHelper.normalizeSource":
    "Normalizuje popisek zdroje, například webdl na WEB-DL.",
  "settings.regoHelper.normalizeCodec":
    "Normalizuje popisek kodeku, například x265 na H.265.",
  "settings.regoHelper.lower": "Převede řetězec na malá písmena.",
  "settings.regoHelper.upper": "Převede řetězec na velká písmena.",
  "settings.regoHelper.count":
    "Spočítá položky v poli, množině nebo objektu, nebo znaky v řetězci.",
  "settings.regoHelper.objectGet":
    "Přečte klíč objektu a při jeho absenci vrátí výchozí hodnotu. Použijte pojmenovaný vstupní fakt v pravidlech žádostí a životního cyklu.",
  "settings.regoHelper.startsWith": "Vrátí, zda řetězec začíná daným prefixem.",
  "settings.regoSnippet.scoreEntry":
    "Přidá pojmenovanou úpravu skóre, pokud podmínka vydání vyhovuje.",
  "settings.regoSnippet.tagScore":
    "Přidá úpravu skóre pro štítek titulu. Nahraďte zástupné symboly štítku a skóre.",
  "settings.regoSnippet.nullableField":
    "Zkontroluje přítomnost release group, než porovná jeho název v malých písmenech.",
  "settings.regoSnippet.denyRequest":
    "Zamítne žádost, pokud je její fakt o obsahu pro dospělé true.",
  "settings.regoSnippet.manualRequest":
    "Vyžádá ruční kontrolu, jakmile počet nedávných schválení dosáhne prahu.",
  "settings.regoHelper.daysSince":
    "Celé dny mezi časovým razítkem RFC3339 a časem vyhodnocení. Jen pro pravidla životního cyklu.",
  "settings.regoSnippet.unmonitorTagged":
    "Zruší sledování subjektu se štítkem.",
  "settings.regoSnippet.tagAfterDays":
    "Označí štítkem subjekt přidaný před více než zadaným počtem dní.",
  "settings.regoSnippet.setProfile":
    "Přesune velké tituly na pojmenovaný profil kvality.",
  "settings.trustedProxiesTitle":
    "Důvěryhodné proxy servery pro omezení četnosti požadavků",
  "settings.trustedProxiesHelp":
    "Při identifikaci klientů pro omezení četnosti požadavků důvěřujte hlavičce X-Forwarded-For pouze z těchto adres proxy. Toto nemění pravidla přihlášení, místní přístup ani výjimky z omezení četnosti. Změny se projeví okamžitě.",
  "settings.trustedProxiesAddresses":
    "Adresy IPv4, IPv6 nebo CIDR (jedna na řádek nebo oddělené čárkou)",
  "settings.trustedProxiesEmptyHelp":
    "Uložení prázdného seznamu znamená, že se nedůvěřuje žádné proxy. Uložené nastavení má přednost před SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS.",
  "settings.trustedProxiesSavedSource": "Zdroj: uložené nastavení",
  "settings.trustedProxiesEnvironmentSource":
    "Zdroj: prostředí (výchozí je bez důvěryhodných proxy)",
  "settings.trustedProxiesReset": "Použít prostředí/výchozí",
  "settings.trustedProxiesSaved": "Politika důvěryhodných proxy byla použita.",
  "settings.trustedProxiesLoadError":
    "Nastavení důvěryhodných proxy se nepodařilo načíst.",
  "settings.trustedProxiesSaveError":
    "Nastavení důvěryhodných proxy se nepodařilo uložit.",
  "mediaInfo.discIntactImport":
    "Obraz disku se importuje jako jeden soubor. Pro epizody namapujte explicitně každý autorský titul.",
  "mediaInfo.discReviewRequired": "Analýza disku vyžaduje kontrolu",
  "mediaInfo.discImportMovie": "Importovat film",
  "mediaInfo.discSkip": "Přeskočit (nepřiřazeno)",
  "mediaInfo.discAutomaticChoice": "Automaticky nejdelší titul",
  "mediaInfo.discFolderImport":
    "Vyberte, který titul této složky Blu-ray je film. Importuje se jen tento titul.",
  "mediaInfo.discFolderTranscodingOff":
    "Překódování na tomto serveru není dostupné, proto zde nelze vybrat titul disku.",
  "mediaInfo.discFolderHeld":
    "Automatický import tento disk pozdržel: {{reason}}",
  "mediaInfo.discFolderAutomatic": "Automatická volba",
  "mediaInfo.discFolderMoreTitles":
    "{{shown}} z {{count}} titulů disku je dost dlouhých na to, aby byly filmem; ostatní nejsou uvedeny.",
  "mediaInfo.discFolderTitleFacts":
    "Kapitoly {{chapters}} · Klipy {{clips}} · Úhly {{angles}}",
  "mediaInfo.discFolderAudio": "Zvuk: {{tracks}}",
  "mediaInfo.discFolderSubtitles": "Titulky: {{languages}}",
  "mediaInfo.discFolderDolbyVision": "Dolby Vision",
  "mediaInfo.discFolderSameClips": "Přehrává stejné klipy jako {{titles}}",
  "mediaInfo.discFolderFullestStreams":
    "Nejúplnější seznam stop, kopíruje ho automatický import",
  "mediaInfo.discAudioOtherCodec": "Jiný kodek",
  "mediaInfo.discAudioLayout.MONO": "Mono",
  "mediaInfo.discAudioLayout.STEREO": "Stereo",
  "mediaInfo.discAudioLayout.MULTI_CHANNEL": "Vícekanálový",
  "mediaInfo.discAudioLayout.STEREO_AND_MULTI_CHANNEL": "Stereo + vícekanálový",
  "mediaInfo.discNoTitles":
    "Nebyly nalezeny žádné podporované tituly disku. Zdroj zůstane beze změny.",
  "scoring.mandatoryRejection": "Povinný požadavek selhal",
  "scoring.finalScoreRejection": "Konečné skóre zamítnuto",
  "label.ready": "Připraveno",
  "label.moreInfo": "Více informací",
  "label.search": "Hledat",
  "label.autoSearch": "Automatické vyhledávání",
  "label.interactiveSearch": "Interaktivní vyhledávání",
  "label.interactive": "Interaktivní",
  "label.searching": "Vyhledávání",
  "help.autoSearchTooltip":
    "Automaticky vyhledat a zařadit do fronty nejnovější odpovídající vydání této položky.",
  "help.interactiveSearchTooltip":
    "Nyní vyhledat tuto položku a otevřít výběr vydání pro zařazení do fronty.",
  "series.searchSeason": "Vyhledat balíček řady",
  "help.seasonSearchTooltip":
    "Vyhledat na indexerech vydání balíčku pro tuto řadu.",
  "series.interactiveSearchSeason": "Vyhledat řadu",
  "help.seasonInteractiveSearchTooltip":
    "Nyní vyhledat celou tuto řadu a vybrat, které vydání zařadit do fronty.",
  "label.refresh": "Obnovit",
  "label.loadMore": "Načíst další",
  "label.refreshing": "Obnovování…",
  "label.retry": "Zkusit znovu",
  "label.save": "Uložit",
  "label.saving": "Ukládání…",
  "label.loading": "Načítání…",
  "label.moveUp": "Posunout nahoru",
  "label.moveDown": "Posunout dolů",
  "label.update": "Aktualizovat",
  "label.name": "Název",
  "label.load": "Načíst",
  "label.edit": "Upravit",
  "label.delete": "Smazat",
  "label.account": "Účet",
  "label.actions": "Akce",
  "label.advanced": "Pokročilé",
  "label.custom": "Vlastní",
  "label.create": "Vytvořit",
  "label.cancel": "Zrušit",
  "folderBrowser.selectPath": "Vybrat cestu",
  "folderBrowser.go": "Přejít",
  "folderBrowser.descriptionFileOrFolder":
    "Procházejte cesty na hostiteli Scryeru a vyberte soubor nebo složku.",
  "folderBrowser.descriptionFile":
    "Procházejte cesty na hostiteli Scryeru a vyberte soubor.",
  "folderBrowser.descriptionFolder":
    "Procházejte cesty na hostiteli Scryeru a vyberte složku.",
  "folderBrowser.loading": "Načítání složek",
  "folderBrowser.emptyFilesAndFolders": "Žádné soubory ani podsložky",
  "folderBrowser.emptyFolders": "Žádné podsložky",
  "folderBrowser.error": "Cestu se nepodařilo procházet.",
  "folderBrowser.browseRoot": "Procházet /",
  "folderBrowser.selectFolder": "Vybrat složku",
  "folderBrowser.newFolder": "Nová složka",
  "folderBrowser.newFolderName": "Název složky",
  "folderBrowser.create": "Vytvořit",
  "folderBrowser.newFolderFailed": "Složku se nepodařilo vytvořit.",
  "label.discard": "Zahodit změny",
  "label.clear": "Vymazat",
  "label.add": "Přidat",
  "label.remove": "Odebrat",
  "label.yes": "Ano",
  "label.no": "Ne",
  "label.filter": "Filtr",
  "label.filterOptions": "Možnosti filtru",
  "label.noMatchingOptions": "Žádné odpovídající možnosti",
  "label.filters": "Filtry",
  "label.enabled": "Zapnuto",
  "label.disabled": "Vypnuto",
  "label.createEnabled": "Vytvořit zapnuté",
  "label.createDisabled": "Vytvořit vypnuté",
  "unit.seconds": "sekund",
  "label.enable": "Zapnout",
  "label.disable": "Vypnout",
  "label.version": "Verze",
  "label.type": "Typ",
  "label.title": "Název",
  "label.status": "Stav",
  "label.duration": "Doba trvání",
  "label.output": "Výstup",
  "label.testConnection": "Test připojení",
  "external.openOn": "Otevřít na {{site}}",
  "label.unknown": "Neznámé",
  "label.multiEpisodePack": "Balíček více epizod",
  "label.multiEpisodePackHint": "Toto vydání pokrývá víc než hledanou epizodu.",
  "label.unchanged": "Beze změny",
  "label.deleting": "Mazání…",
  "label.default": "výchozí",
  "label.language": "Jazyk",
  "label.movies": "Filmy",
  "label.series": "Seriály",
  "label.anime": "Anime",
  "label.unknownType": "neznámý typ",
  "label.yearUnknown": "rok neznámý",
  "label.noArt": "bez grafiky",
  "label.none": "Žádné",
  "nav.dashboard": "Přehled",
  "nav.movies": "Filmy",
  "nav.series": "Seriály",
  "nav.anime": "Anime",
  "nav.discovery": "Objevování",
  "nav.activity": "Aktivita",
  "nav.calendar": "Kalendář",
  "nav.settings": "Nastavení",
  "nav.library": "Knihovna",
  "nav.catalog": "Katalog",
  "nav.import": "Import",
  "nav.logs": "Protokoly",
  "nav.serviceLogs": "Protokoly služby",
  "nav.auditLogs": "Auditní protokoly",
  "nav.users": "Uživatelé",
  "nav.securityAccess": "Zabezpečení a přístup",
  "nav.mobileTitle": "Navigace Scryer",
  "nav.mobileDescription": "Hlavní navigace Scryer",
  "nav.mobileTrigger": "Otevřít navigaci",
  "nav.group.overview": "Přehled",
  "nav.group.catalogs": "Katalogy",
  "nav.group.discover": "Objevovat",
  "nav.group.requests": "Žádosti",
  "nav.group.automation": "Automatizace",
  "nav.group.integrations": "Integrace",
  "nav.group.system": "Systém",
  "nav.group.more": "Více",
  "dashboard.commandDescription": "Přehled provozu",
  "dashboard.greetingMorning": "Dobré ráno, {{name}}",
  "dashboard.greetingAfternoon": "Dobré odpoledne, {{name}}",
  "dashboard.greetingEvening": "Dobrý večer, {{name}}",
  "dashboard.attentionCount": "Položek vyžadujících pozornost: {{count}}",
  "dashboard.attentionCountOne": "1 položka vyžaduje pozornost",
  "dashboard.allClear": "Vše běží bez problémů.",
  "dashboard.sourceRequests": "žádosti",
  "dashboard.sourceImports": "importy",
  "dashboard.sourcePlugins": "pluginy",
  "dashboard.sourceIndexers": "indexery",
  "dashboard.pluginUpdateCount": "Aktualizací pluginů: {{count}}",
  "dashboard.pluginUpdateCountOne": "1 aktualizace pluginu",
  "dashboard.pluginBreaking": "Nekompatibilní",
  "dashboard.pluginUpdateAll": "Aktualizovat vše",
  "dashboard.pluginManage": "Spravovat",
  "dashboard.statLibrary": "Knihovna",
  "dashboard.statWindow": "24 h",
  "dashboard.metricMovies": "filmy",
  "dashboard.metricSeries": "seriály",
  "dashboard.metricAnime": "anime",
  "dashboard.metricQueued": "ve frontě",
  "dashboard.metricUpgrades": "upgrady",
  "dashboard.metricImported": "importováno",
  "dashboard.metricFailed": "selhalo",
  "dashboard.deltaHint": "Změna za posledních 24 hodin",
  "dashboard.manualImports": "Ruční importy",
  "dashboard.recentlyImported": "Nedávno importováno",
  "dashboard.storage": "Úložiště",
  "dashboard.activeQueue": "Aktivní fronta",
  "dashboard.viewAll": "Vše",
  "dashboard.approveRequest": "Schválit {{name}}",
  "dashboard.dismissRequest": "Zamítnout {{name}}",
  "dashboard.upgradeBadge": "Vylepšení",
  "dashboard.newImportBadge": "Nový import",
  "dashboard.emptyRequests": "Nečekají žádné žádosti.",
  "dashboard.emptyImports": "Žádné importy nevyžadují pozornost.",
  "dashboard.emptyImported": "Zatím nic nebylo importováno.",
  "dashboard.emptyIndexers": "Nejsou nakonfigurovány žádné indexery.",
  "dashboard.emptyClients":
    "Nejsou nakonfigurováni žádní klienti pro stahování.",
  "dashboard.emptyStorage": "Nejsou nakonfigurovány žádné kořenové složky.",
  "dashboard.emptyQueue": "Nic se nestahuje.",
  "dashboard.columnIndexer": "Indexer",
  "dashboard.columnSearch": "Vyhledávání",
  "dashboard.columnGrab": "Stažení",
  "dashboard.columnFail": "Selhání",
  "dashboard.columnQuota": "Kvóta",
  "dashboard.columnStatus": "Stav",
  "dashboard.columnClient": "Klient",
  "dashboard.columnActive": "Aktivní",
  "dashboard.columnQueue": "Fronta",
  "dashboard.healthCount": "{{healthy}}/{{total}} v pořádku",
  "dashboard.erroringCount": "Chybujících: {{count}}",
  "dashboard.erroringCountOne": "1 chybující",
  "dashboard.downCount": "Nedostupných: {{count}}",
  "dashboard.downCountOne": "1 nedostupný",
  "dashboard.unmetered": "Bez měření",
  "dashboard.statusOk": "OK",
  "dashboard.statusError": "Chyba",
  "dashboard.rootCount": "Kořenových složek: {{count}}",
  "dashboard.rootCountOne": "1 kořenová složka",
  "dashboard.storageFree": "volno {{size}}",
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop u této složky hlásí hlavní disk Macu. Skutečné volné místo se může lišit.",
  "dashboard.storageUnavailable": "Využití nedostupné",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.storageLibrarySize": "{{size}} v této knihovně",
  "dashboard.storageRootSize": "zde {{size}}",
  "dashboard.storageRingHint":
    "Tato složka zabírá {{folder}} % disku. Disk je zaplněn z {{disk}} %.",
  "dashboard.tagLow": "NÍZKÉ",
  "dashboard.tagCrit": "KRIT",
  "dashboard.queueCount": "Aktivních: {{count}}",
  "dashboard.queueCountOne": "1 aktivní",
  "dashboard.columnType": "Typ",
  "dashboard.requestedBy": "Požaduje {{names}}",
  "dashboard.panel.stats": "Na první pohled",
  "dashboard.panel.statsDescription":
    "Velikost knihovny a stažení a importy za posledních 24 hodin.",
  "dashboard.panel.requestsDescription":
    "Žádosti čekající na schválení, od nejstarší.",
  "dashboard.panel.manualImportsDescription":
    "Stažení, která se nepodařilo importovat automaticky.",
  "dashboard.panel.recentlyImportedDescription":
    "Nejnovější tituly a epizody přidané do knihovny.",
  "dashboard.panel.indexersDescription":
    "Stav indexerů, hledání, stažení a kvóta API.",
  "dashboard.panel.downloadClientsDescription":
    "Stav klientů pro stahování a aktuální aktivita.",
  "dashboard.panel.storageDescription":
    "Využité místo v každé kořenové složce.",
  "dashboard.panel.activeQueueDescription":
    "Co se právě stahuje a kolik zbývá.",
  "dashboard.recycleBin": "Čeká na smazání",
  "dashboard.panel.recycleBinDescription":
    "Soubory v koši, které budou trvale smazány během příštích 72 hodin, včetně položek po termínu.",
  "dashboard.recycleBinEmpty":
    "Během příštích 72 hodin nemají být smazány žádné položky z koše.",
  "dashboard.recycleBinWindow": "Příštích 72 hodin",
  "dashboard.recycleBinDueNow": "Nyní",
  "dashboard.recycleBinDueIn": "Za {{hours}} h",
  "dashboard.lifecycleUpcoming": "Nadcházející akce životního cyklu",
  "dashboard.panel.lifecycleUpcomingDescription":
    "Akce, které se zapnutá pravidla životního cyklu chystají provést, od nejbližší. Přidejte panel vícekrát, chcete-li sledovat různé akce.",
  "dashboard.lifecycleUpcomingEmpty":
    "Žádné zapnuté pravidlo životního cyklu nemá nadcházející akci.",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "Žádné zapnuté pravidlo životního cyklu nemá nadcházející žádnou z těchto akcí.",
  "dashboard.lifecycleUpcomingOff":
    "Pravidla životního cyklu jsou pro tuto instanci vypnutá, takže nenastanou žádné akce.",
  "dashboard.lifecycleUpcomingPaused": "Akce pozastaveny",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "Zvolte, které akce tento panel sleduje a jak se jmenuje.",
  "dashboard.lifecycleUpcomingName": "Název panelu",
  "dashboard.lifecycleUpcomingAllActions": "Všechny akce",
  "dashboard.layout.edit": "Upravit přehled",
  "dashboard.layout.editing": "Úprava přehledu",
  "dashboard.layout.editHint":
    "Panely přesunete přetažením a velikost změníte tažením za okraj nebo roh.",
  "dashboard.layout.editHintStacked": "Pořadí panelů změníte přetažením.",
  "dashboard.layout.panels": "Panely",
  "dashboard.layout.reset": "Obnovit výchozí",
  "dashboard.layout.resetConfirmTitle": "Obnovit přehled?",
  "dashboard.layout.resetConfirmDescription":
    "Všechny velikosti obrazovky se vrátí k výchozímu rozvržení. Vaše uložené uspořádání bude odstraněno.",
  "dashboard.layout.unsavedTitle": "Neuložené změny přehledu",
  "dashboard.layout.unsavedDescription":
    "Přehled jste přeuspořádali bez uložení. Odejít a tyto změny zahodit?",
  "dashboard.layout.trayTitle": "Panely přehledu",
  "dashboard.layout.trayDescription":
    "Přetáhněte panel do přehledu nebo ho přidejte na konec.",
  "dashboard.layout.placed": "V přehledu",
  "dashboard.layout.addPanel": "Přidat {{name}}",
  "dashboard.layout.dragPanel": "Přetáhnout {{name}} do přehledu",
  "dashboard.layout.movePanel": "Přesunout {{name}}",
  "dashboard.layout.removePanel": "Odebrat {{name}}",
  "dashboard.layout.configurePanel": "Nastavit {{name}}",
  "dashboard.layout.applyPanelSettings": "Použít",
  "dashboard.layout.empty":
    "V přehledu nejsou žádné panely. Přidejte je přes Panely.",
  "dashboard.layout.saved": "Rozvržení přehledu bylo uloženo.",
  "dashboard.layout.saveFailed": "Rozvržení přehledu se nepodařilo uložit.",
  "dashboard.layout.resetDone": "Přehled byl obnoven na výchozí rozvržení.",
  "dashboard.layout.resetFailed": "Rozvržení přehledu se nepodařilo obnovit.",
  "dashboard.layout.refusal.columnsOutOfRange":
    "Toto rozvržení používá počet sloupců, který server nepřijímá.",
  "dashboard.layout.refusal.tooManyPanels":
    "Toto rozvržení má více panelů, než server povoluje.",
  "dashboard.layout.refusal.panelIdInvalid":
    "Toto rozvržení uvádí panel, který server nezná.",
  "dashboard.layout.refusal.panelIdDuplicate":
    "Toto rozvržení umisťuje stejný panel dvakrát.",
  "dashboard.layout.refusal.outsideGrid":
    "Panel v tomto rozvržení leží mimo mřížku.",
  "dashboard.layout.refusal.sizeInvalid":
    "Panel v tomto rozvržení nemá šířku nebo výšku.",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "Panel v tomto rozvržení má nastavení, která server nemůže uložit.",
  "discovery.failedToLoad": "Objevování se nepodařilo načíst",
  "discovery.featured": "Doporučené",
  "discovery.add": "Přidat",
  "discovery.request": "Požádat",
  "discovery.requested": "Požádáno",
  "discovery.openFilters": "Otevřít filtry",
  "discovery.closeFilters": "Zavřít filtry",
  "discovery.filters": "Filtry",
  "discovery.contentType": "Typ obsahu",
  "discovery.type.movies": "Filmy",
  "discovery.type.series": "Seriály",
  "discovery.type.anime": "Anime",
  "discovery.genres": "Žánry",
  "discovery.selectGenres": "Vybrat žánry...",
  "discovery.tags": "Štítky",
  "discovery.selectTags": "Vybrat štítky...",
  "discovery.emptyTitle": "Zatím žádné položky k objevení",
  "discovery.emptyDescription":
    "Kanály objevování se zobrazí, jakmile budou mít data ze synchronizace.",
  "discovery.clearAll": "Vymazat vše",
  "discovery.releaseYear": "Rok vydání",
  "discovery.studio": "Studio",
  "discovery.section.newOnStreaming": "Nově ve streamingu",
  "discovery.section.newOnPhysical": "Nově na Blu-ray",
  "discovery.section.allTimeFavorites": "Oblíbené všech dob",
  "discovery.section.rightNow": "Právě teď",
  "discovery.section.fromYourTaste": "Podle vašeho vkusu",
  "discovery.section.fromYourWatchlist": "Z vašeho seznamu ke zhlédnutí",
  "discovery.section.almostComplete": "Téměř dokončené",
  "discovery.section.nextAnimeSeason": "Příští sezóna anime",
  "discovery.section.popularInAnime": "Oblíbené v anime",
  "discovery.section.thisSeasonInAnime": "Tato sezóna v anime",
  "discovery.section.comingSoonMovies": "Již brzy: Filmy",
  "discovery.section.comingSoonSeries": "Již brzy: Seriály",
  "discovery.section.topRatedForYou": "Nejlépe hodnocené pro vás",
  "discovery.section.topRated": "Nejlépe hodnocené",
  "discovery.section.recommended": "Doporučené",
  "discovery.notInterested": "Nemám zájem",
  "discovery.hiddenTitles": "Skryté tituly",
  "discovery.showHidden": "Zobrazit skryté",
  "discovery.updatePending": "Aktualizace čeká",
  "discovery.updatePendingHint":
    "Nové změny v knihovně se zobrazí po příští synchronizaci.",
  "settings.profile": "Profil",
  "settings.general": "Obecné",
  "settings.backups": "Zálohy",
  "settings.enableFormLogin": "Zapnout přihlašování",
  "settings.securityLoginSettings": "Nastavení přihlašování",
  "settings.securityPasswordMinLength": "Minimální délka hesla",
  "settings.securitySessionDuration": "Platnost přihlášení",
  "settings.securitySessionDurationInvalid":
    "Doba platnosti relace musí být celé číslo od 1 do 365 dnů.",
  "settings.securityPasswordMinLengthInvalid":
    "Minimální délka hesla musí být alespoň {{min}}.",
  "settings.openMediaServers": "Otevřít mediální servery",
  "settings.securitySkipLocalIps": "Přeskočit pro místní IP adresy",
  "settings.securitySkipLocalIpsHelp":
    "Je-li zapnuto, volající z 10.0.0.0/8, 172.16.0.0/12 nebo 192.168.0.0/16 mohou přistupovat ke Scryeru bez přihlášení.",
  "settings.securityMcpEnabled": "Povolit server MCP",
  "settings.securityMcpEnabledHelp":
    "Umožní agentům pro programování používat dovednosti Scryeru přes MCP na /mcp s klíčem API. Je-li vypnuto, každý požadavek MCP je odmítnut; klíče API dál fungují s GraphQL API.",
  "settings.securityMcpEnvOverride":
    "Je nastavena proměnná SCRYER_MCP_ENABLED, která rozhoduje, zda server MCP odpovídá. Uložená volba platí až po odebrání proměnné.",
  "settings.securityLocalTrust": "Důvěra v místní síť",
  "settings.securityLocalTrustHelp":
    "Otevřený režim správce a Přeskočit pro místní IP důvěřují požadavku podle adresy, ze které přichází. Tato nastavení tuto důvěru zužují.",
  "settings.securityLocalTrustProxyWarning":
    "Nebezpečné za reverzní proxy, která nepředává adresy klientů. Každý požadavek pak přichází z místní adresy proxy a přeskočí přihlášení.",
  "settings.securityAuthlessProxyWarning":
    "Bez přihlášení Scryer pustí každého volajícího z místní adresy. Za reverzní proxy, která nepředává adresy klientů, přichází každý návštěvník z místní adresy proxy a získá plný přístup.",
  "settings.securityRestrictLocalTrustToProxies":
    "Důvěřovat předaným adresám jen od důvěryhodných proxy",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "Je-li zapnuto, uvedená důvěryhodná proxy se počítá jako místní, jen když předá místní adresu klienta, a hlavičkám předávání od jiných volajících se nedůvěřuje. Místní volající připojení přímo se dál počítají jako místní. Vyžaduje alespoň jednu důvěryhodnou proxy.",
  "settings.securityLocalTrustAllowedHosts": "Povolené názvy hostitelů",
  "settings.securityLocalTrustAllowedHostsHelp":
    "Požadavky, kterým se důvěřuje podle adresy, musí uvádět IP adresu, localhost, hostitele veřejné URL nebo jeden z těchto názvů hostitelů. To blokuje DNS rebinding. Jeden název na řádek; prázdné pole kontrolu vypne.",
  "settings.securityMfaConfigStepUp":
    "Vyžadovat vícefaktorové ověření pro změny konfigurace",
  "settings.securityMfaConfigStepUpHelp":
    "Je-li zapnuto, změny systémové konfigurace a konfigurace oblastí vyžadují nedávné ověření vícefaktorovým ověřením.",
  "settings.securityMfaPasswordLogin":
    "Vyžadovat vícefaktorové ověření pro přihlášení heslem",
  "settings.securityMfaPasswordLoginHelp":
    "Je-li zapnuto, přihlášení jménem a heslem Scryer vyžaduje jednorázový kód. Přístupové klíče (passkey) se tím nemění.",
  "settings.securityTotpJellyfinLogin":
    "Vyžadovat vícefaktorové ověření pro přihlášení přes Jellyfin",
  "settings.securityTotpJellyfinLoginHelp":
    "Je-li zapnuto, přihlášení přes přeposlané heslo Jellyfin vyžaduje uživatelův zaregistrovaný přístupový klíč Scryer nebo faktor autentikátoru.",
  "settings.securitySavedPreference": "Uložená volba",
  "settings.securityEffectiveMode": "Aktuálně platný režim",
  "settings.securityOverrideTitle": "Je aktivní přepsání nasazením",
  "settings.securityOverrideDescription":
    "Konfigurace prostředí momentálně přepisuje uloženou volbu. Pro jiný platný režim změňte konfiguraci nasazení a restartujte Scryer.",
  "settings.securityOverrideReason": "Zdroj přepsání: {{override}}",
  "settings.securityModeEnabled": "Přihlašování formulářem zapnuto",
  "settings.securityModeDisabled": "Otevřený administrátorský režim",
  "settings.securityConfirmTitle": "Zapnout přihlašování formulářem?",
  "settings.securityConfirmDescription":
    "Než Scryer začne vyžadovat přihlášení, zadejte své heslo.",
  "settings.securityConfirmPassword": "Heslo",
  "settings.securityConfirmAction": "Zapnout",
  "settings.securitySetAdminPasswordTitle": "Nastavte administrátorské heslo",
  "settings.securitySetAdminPasswordDescription":
    "Váš účet zatím nemá heslo. Zvolte ho nyní a Scryer s ním zapne přihlašování.",
  "settings.securitySetAdminPasswordAction": "Nastavit heslo a zapnout",
  "settings.securitySetAdminPasswordMinLength":
    "Minimální počet znaků: {{count}}.",
  "settings.securityPasswordTooShort":
    "Heslo je příliš krátké. Minimální počet znaků: {{count}}.",
  "settings.securityDisableConfirmTitle": "Vypnout přihlašování formulářem?",
  "settings.securityDisableConfirmDescription":
    "Scryer se po načtení vrátí do otevřeného administrátorského režimu.",
  "settings.securityDisableConfirmAction": "Vypnout",
  "settings.securityCredentialsInvalid": "Neplatné heslo.",
  "settings.securityCredentialsInsufficient":
    "Tento účet nemůže spravovat nastavení.",
  "settings.mfaStepUpTitle": "Ověřte se pro otevření nastavení",
  "settings.securityAccessControl": "Řízení přístupu",
  "profile.apiKeyMfaTitle": "Ověřte se pro vytvoření klíče API",
  "profile.apiKeyMfaDescription":
    "Pro pokračování ve vytváření klíče API zadejte kód z autentikátoru nebo záložní kód.",
  "profile.apiKeyMfaCode": "Kód z autentikátoru nebo záložní kód",
  "settings.mfaStepUpDescription":
    "Před zobrazením nebo změnou nastavení konfigurace zadejte kód z autentikátoru.",
  "settings.mfaStepUpSubmit": "Pokračovat",
  "settings.mfaStepUpVerifying": "Ověřování...",
  "settings.mfaStepUpVerified": "Přístup k nastavení ověřen.",
  "settings.mfaStepUpFailed":
    "Tento kód se nepodařilo ověřit. Zkuste to znovu.",
  "settings.mfaStepUpRequiredAgain":
    "Platnost ověření nastavení vypršela. Pro pokračování zadejte nový kód z autentikátoru.",
  "settings.mfaStepUpPolicyLoadFailed":
    "Stav ověření nastavení se nepodařilo načíst",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "Před zobrazením nebo změnou nastavení konfigurace to zkuste znovu.",
  "settings.mfaStepUpPolicyRetry": "Zkusit znovu",
  "settings.securityEnabledSuccess": "Přihlašování formulářem zapnuto.",
  "settings.securityDisabledSuccess":
    "Přihlašování formulářem vypnuto. Načítání do otevřeného administrátorského režimu…",
  "settings.securityPreferenceSaved": "Nastavení zabezpečení uloženo.",
  "settings.securityLoadFailed": "Nastavení zabezpečení se nepodařilo načíst.",
  "settings.securitySaveFailed": "Nastavení zabezpečení se nepodařilo uložit.",
  "settings.externalAuthLoginEnabled": "Přihlašování zapnuto",
  "settings.mediaServerLoginRequiresFormLogin":
    "Před zapnutím přihlašování přes mediální server zapněte přihlašování formulářem.",
  "settings.openSecuritySettings": "Otevřít nastavení zabezpečení",
  "settings.externalAuthLinkingEnabled": "Propojování zapnuto",
  "settings.externalAccountInvites": "Pozvánky k externímu účtu",
  "settings.externalAccountInviteRequired":
    "Zvolte uživatele a účet mediálního serveru.",
  "settings.externalAccountInviteCreated":
    "Pozvánka k externímu účtu vytvořena.",
  "settings.externalAccountInviteFailed":
    "Pozvánku k externímu účtu se nepodařilo vytvořit.",
  "settings.mediaServerUser": "Uživatel mediálního serveru",
  "settings.mediaServerUserSearchPlaceholder":
    "Hledat uživatele mediálního serveru",
  "settings.mediaServerUserSearchFailed":
    "Vyhledávání uživatelů mediálního serveru selhalo.",
  "settings.mediaServerUserPickerEmpty":
    "Nebyli nalezeni žádní uživatelé mediálního serveru.",
  "settings.mediaServerUserPickerServerEmpty":
    "Na tomto serveru nebyli nalezeni žádní uživatelé.",
  "settings.previousExternalAccountInvites": "Předchozí pozvánky",
  "settings.noExternalAccountInvites": "Zatím žádné pozvánky k externímu účtu.",
  "settings.externalAccountInviteStatusDisabled": "Vypnuto",
  "settings.externalAccountInviteStatusLoggedIn": "Přihlášen",
  "settings.externalAccountInviteStatusPending": "Čeká se",
  "settings.externalAccountInviteStatusActive": "Aktivní",
  "settings.externalAccountInviteProviderUser": "Uživatel poskytovatele",
  "settings.externalAccountInviteCreatedAt": "Vytvořeno",
  "settings.externalAccountInviteLastLogin": "Poslední přihlášení",
  "settings.provider": "Poskytovatel",
  "settings.createInvite": "Vytvořit pozvánku",
  "settings.users": "Uživatelé",
  "settings.indexers": "Indexery",
  "settings.indexerSearch": "Vyhledávání indexerů",
  "settings.indexerClients": "Správa klientů",
  "indexerClients.endpoints": "Koncové body",
  "indexerClients.existing": "Klienti indexeru",
  "indexerClients.none": "Zatím žádní klienti indexeru.",
  "indexerClients.key": "Klíč",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "Obnovit klíč pro {{name}}?",
  "indexerClients.revokeConfirmTitle": "Odvolat klíč pro {{name}}?",
  "indexerClients.mfaTitle": "Ověření pro změnu klientů indexeru",
  "indexerClients.mfaDescription":
    "Pro pokračování ve změnách klientů indexeru zadejte kód z ověřovací aplikace nebo kód pro obnovení.",
  "indexerClients.secretOnce": "Uložte si tento klíč nyní. Znovu se nezobrazí.",
  "indexerClients.apiKey": "Klíč API",
  "indexerClients.keyActive": "Klíč aktivní",
  "indexerClients.keyRevoked": "Klíč odvolán",
  "indexerClients.lastUsed": "Naposledy použito",
  "indexerClients.never": "Nikdy",
  "indexerClients.outcome.caps": "Odpověď se schopnostmi připravena",
  "indexerClients.outcome.search": "Odpověď hledání připravena",
  "indexerClients.outcome.partial": "Částečná odpověď hledání připravena",
  "indexerClients.outcome.artifact": "Stažený soubor načten",
  "indexerClients.outcome.refused": "Požadavek odmítnut",
  "indexerClients.outcome.unavailable": "Požadavek dočasně nedostupný",
  "indexerClients.outcome.failed": "Požadavek selhal",
  "indexerClients.outcome.unknown": "Výsledek není k dispozici",
  "indexerClients.edit": "Upravit klienta",
  "indexerClients.rotate": "Obnovit klíč",
  "indexerClients.revoke": "Odvolat klíč",
  "indexerClients.create": "Vytvořit klienta",
  "indexerClients.name": "Název klienta",
  "indexerClients.protocols": "Povolené protokoly",
  "indexerClients.grants": "Povolené indexery",
  "indexerClients.allCategories": "Povolit všechny kategorie tohoto indexeru",
  "indexerClients.grantAll": "Povolit všechny indexery",
  "indexerClients.grantIndexer": "Indexer",
  "indexerClients.granted": "Povoleno",
  "indexerClients.grantAllCategories": "Všechny kategorie",
  "indexerClients.enableRequiresKey":
    "Před zapnutím tohoto klienta obnovte klíč.",
  "indexerClients.error.enableRequiresKey":
    "Klíč tohoto klienta byl odvolán. Před zapnutím klíč obnovte.",
  "indexerClients.categories": "Povolené kategorie",
  "indexerClients.noCategories":
    "Nejsou vybrány žádné kategorie: tento indexer klientovi nevrátí žádné výsledky.",
  "indexerClients.save": "Uložit klienta",
  "indexerClients.keyChangeWarning":
    "Současný klíč a jeho odkazy ke stažení okamžitě přestanou fungovat. Pro obnovení přístupu aktualizujte nástroj novým klíčem.",
  "indexerClients.error.session":
    "Pro správu klientů indexeru se přihlaste svým účtem. Přeskočení přihlášení pro místní IP se na klíče klientů nevztahuje.",
  "indexerClients.error.permissions":
    "Správa klientů indexeru vyžaduje všechna oprávnění aplikace.",
  "indexerClients.error.key":
    "Klíč klienta je neplatný, odvolaný nebo vypnutý.",
  "indexerClients.error.unavailable": "Správa klientů indexeru není dostupná.",
  "indexerClients.error.missing":
    "Tento klient už neexistuje. Obnovte seznam klientů.",
  "indexerClients.error.changed":
    "Tento klient se změnil. Před uložením obnovte seznam klientů a znovu ho otevřete.",
  "indexerClients.error.name":
    "Zadejte název klienta o délce 1 až 120 bajtů bez řídicích znaků.",
  "indexerClients.error.grant":
    "Vyberte existující jednotlivé indexery, každý jen jednou, s platnými omezeními kategorií.",
  "indexerClients.error.revision":
    "Kapacita revizí tohoto klienta je vyčerpána.",
  "settings.proxies": "Proxy servery",
  "settings.proxyUsername": "Uživatelské jméno",
  "settings.proxyPassword": "Heslo",
  "settings.proxyCredentialsStored": "Přihlašovací údaje nastaveny",
  "settings.proxyCredentialUnchanged": "Beze změny",
  "settings.proxyClearCredentials": "Vymazat uložené přihlašovací údaje",
  "settings.proxyCredentialsHelp":
    "Přihlašovací údaje jsou uloženy zašifrované a už se znovu nezobrazí. Pokud proxy žádné nepotřebuje, nechte obě pole prázdná.",
  "settings.proxyCredentialsStoredHelp":
    "Pro tuto proxy jsou uloženy přihlašovací údaje. Nechte pole prázdná, aby zůstaly zachovány, nebo zadejte nové hodnoty, kterými je nahradíte.",
  "settings.proxyRemoteDns": "Překládat DNS na proxy",
  "settings.proxyRemoteDnsHelp":
    "Překlad DNS na proxy je chování socks5h: proxy vyhledává názvy cílových hostitelů místo tohoto počítače.",
  "settings.proxiesHelp":
    "Proxy servery přenášejí provoz pro indexery a klienty pro stahování, ke kterým je přiřadíte. Řešitel (solver) odpovídá na výzvy prohlížeče, standardní proxy je přechod HTTP nebo SOCKS a tunel vytváří vlastní transport.",
  "settings.proxyFamilySolver": "Řešitel",
  "settings.proxyFamilyStandard": "Standardní",
  "settings.proxyFamilyTunnel": "Tunel",
  "settings.proxyFamilyOther": "Jiné",
  "settings.proxyHealth": "Stav",
  "settings.proxyLastError": "Poslední chyba",
  "settings.proxyHealthHealthy": "V pořádku",
  "settings.proxyHealthUnhealthy": "Nefunkční",
  "settings.proxyEmpty": "Nejsou nastaveny žádné proxy servery.",
  "settings.proxyTest": "Otestovat",
  "settings.proxyTestTitle": "Otestovat {{name}}",
  "settings.proxyTestUrl": "Testovací URL",
  "settings.proxyTestDescription":
    "Načte tuto URL přes uložený proxy server a zobrazí veřejnou IP adresu nahlášenou koncovým bodem.",
  "settings.proxyTestSolverDescription":
    "Požádá solver, aby načetl tuto URL, a zobrazí jeho odchozí IP adresu. Tím se ověří pouze načítání, nikoli řešení výzev ani trasa použitá ostatním provozem Scryeru.",
  "settings.proxyTestRunning": "Testuje se odchozí připojení…",
  "settings.proxyTestExitIp": "Výstupní IP proxy",
  "settings.proxyTestSolverIp": "Výstupní IP solveru",
  "settings.proxyTestNoIp": "Odpověď neobsahovala rozpoznatelnou IP adresu.",
  "settings.proxyTimeout": "Časový limit",
  "settings.proxyCreateNew": "Připojit proxy",
  "settings.proxyCreate": "Vytvořit proxy",
  "settings.proxyUpdate": "Aktualizovat proxy",
  "settings.proxyDeleteConfirmDescription": "Smazat proxy {{name}}?",
  "settings.proxyValidation": "Je vyžadován název a základní URL.",
  "settings.proxyEndpoint": "Koncový bod",
  "settings.proxyEndpointHelp":
    "ssh://host:port. Když port vynecháte, použije se port 22.",
  "settings.proxyAssignment": "Proxy",
  "settings.proxyDirect": "Přímo (bez proxy)",
  "settings.proxyMissing": "Chybějící proxy",
  "settings.proxyMissingHelp": "Přiřazený proxy server nebyl nalezen.",
  "settings.proxyDisabledHelp": "Přiřazený proxy server je vypnutý.",
  "settings.proxyDisabledSuffix": "(vypnuto)",
  "settings.proxyClearPassword": "Vymazat uložené heslo",
  "settings.proxyTunnelAuthHelp":
    "SSH vyžaduje uživatelské jméno a soukromý klíč Ed25519 nebo ML-DSA. Ověření heslem není podporováno.",
  "settings.proxyPrivateKey": "Soukromý klíč",
  "settings.proxyPrivateKeyHelp":
    "podporovány jsou soukromé klíče Ed25519 a ML-DSA (ssh-mldsa44-ed25519); vygenerujte jeden příkazem `ssh-keygen -t mldsa44-ed25519` (OpenSSH 10.6 nebo novější) nebo `ssh-keygen -t ed25519` a vložte soukromý klíč ve formátu OpenSSH",
  "settings.proxyPrivateKeyStored": "Soukromý klíč nastaven",
  "settings.proxyPrivateKeyUnchanged":
    "Soukromý klíč je uložen. Vložte nový, chcete-li jej nahradit.",
  "settings.proxyClearPrivateKey": "Vymazat uložený soukromý klíč",
  "settings.proxyPrivateKeyPassphrase": "Heslová fráze klíče",
  "settings.proxyPrivateKeyPassphraseHelp":
    "Potřeba pouze, pokud je soukromý klíč chráněn heslovou frází.",
  "settings.proxyHostKey": "Klíč hostitele",
  "settings.proxyHostKeyPinnedAt": "Připnuto {{time}}.",
  "settings.proxyHostKeyUnpinned":
    "Zatím nepřipnuto. První úspěšné připojení připne klíč hostitele serveru.",
  "settings.proxyHostKeyReset": "Resetovat klíč hostitele",
  "settings.proxyHostKeyResetDescription":
    "Zapomenout připnutý klíč hostitele. Další připojení důvěřuje a připne cokoli, co server nabídne, takže to udělejte jen tehdy, když víte, že se klíč serveru skutečně změnil.",
  "settings.proxyValidationTunnelUsername":
    "Tunel potřebuje uživatelské jméno.",
  "settings.proxyValidationTunnelAuth":
    "SSH tunel potřebuje soukromý klíč Ed25519 nebo ML-DSA.",
  "settings.downloadClientProxyHelp":
    "Lze přiřadit libovolný druh proxy. Solver výzev nemá vliv na nativního klienta, jehož požadavky nevytváří plugin guest.",
  "status.proxyCreated": "Proxy vytvořena.",
  "status.proxyUpdated": "Proxy aktualizována.",
  "status.proxyDeleted": "Proxy {{name}} smazána.",
  "status.proxyTestPassed": "Test proxy úspěšný.",
  "status.proxyTestFailed": "Test proxy se nezdařil.",
  "status.editingProxy": "Úprava proxy {{name}}.",
  "status.proxyHostKeyReset":
    "Klíč hostitele pro {{name}} resetován. Další připojení jej znovu připne.",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://host:port. Když port vynecháte, použije se port 51820.",
  "settings.proxyPrivateKeyHelpWireguard":
    "Klíče WireGuard mají 32 bajtů v base64, přesně tak, jak je vypisuje `wg genkey` (44 znaků končících na `=`)",
  "settings.proxyPeerPublicKey": "Veřejný klíč protějšku",
  "settings.proxyPeerPublicKeyHelp":
    "Řádek `PublicKey` ze sekce `[Peer]` serveru. Veřejný klíč je veřejný, proto je zobrazen celý.",
  "settings.proxyPresharedKey": "Předsdílený klíč",
  "settings.proxyPresharedKeyHelp":
    "Volitelné. Řádek `PresharedKey`, pokud jej server používá.",
  "settings.proxyPresharedKeyStored": "Předsdílený klíč nastaven",
  "settings.proxyPresharedKeyUnchanged":
    "Předsdílený klíč je uložen. Vložte nový, chcete-li jej nahradit.",
  "settings.proxyClearPresharedKey": "Vymazat uložený předsdílený klíč",
  "settings.proxyTunnelAddresses": "Adresy",
  "settings.proxyTunnelAddressesHelp":
    "Řádek `Address` ze sekce `[Interface]`, například 10.6.0.2/32. Jedna na řádek, nebo oddělené čárkou.",
  "settings.proxyTunnelDnsServers": "DNS servery",
  "settings.proxyTunnelDnsServersHelp":
    "Volitelné resolvery dostupné přes tunel, jeden na řádek nebo oddělené čárkou. Bez nich musí být cíle adresovány přes IP.",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "Volitelné, mezi {{min}} a {{max}}. Nechte prázdné pro výchozí hodnotu {{default}}.",
  "settings.proxyTunnelKeepalive": "Keepalive",
  "settings.proxyTunnelKeepaliveHelp":
    "Volitelné, v sekundách. Nechte prázdné pro výchozí hodnotu {{default}}, nebo nastavte 0 pro vypnutí keepalive.",
  "settings.proxyTunnelPublicKey": "Veřejný klíč tohoto tunelu",
  "settings.proxyTunnelPublicKeyHelp":
    "Vložte toto do sekce `[Peer]` serveru jako řádek `PublicKey`.",
  "settings.proxyTunnelPublicKeyPending":
    "Uloží se po uložení soukromého klíče.",
  "settings.proxyTunnelPublicKeyCopy": "Kopírovat",
  "settings.proxyImportConfig": "Importovat konfiguraci WireGuard",
  "settings.proxyImportConfigHelp":
    "Vložte celou konfiguraci od vašeho poskytovatele VPN, nebo vyberte soubor .conf, a pole níže se vyplní z ní. Každé pole také přijme jeden samostatně vložený řádek.",
  "settings.proxyImportConfigApply": "Vyplnit formulář",
  "settings.proxyImportConfigFile": "Vybrat soubor",
  "status.proxyImportConfigFilled": "Formulář vyplněn z konfigurace WireGuard.",
  "status.proxyImportConfigUnreadable":
    "Tohle nevypadá jako konfigurace WireGuard.",
  "status.proxyImportConfigFirstPeer":
    "Počet protějšků: {{count}}; importován byl pouze první.",
  "status.proxyImportConfigIgnored":
    "Ignorováno {{keys}}, které tunelová proxy nepoužívá.",
  "settings.proxyValidationWireguardPrivateKey":
    "WireGuard potřebuje soukromý klíč.",
  "settings.proxyValidationWireguardPeerPublicKey":
    "WireGuard potřebuje veřejný klíč protějšku.",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard potřebuje alespoň jednu adresu rozhraní, například 10.6.0.2/32.",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}} nevypadá jako klíč WireGuard: má 32 bajtů v base64, přesně tak, jak je vypisuje `wg genkey` (44 znaků končících na `=`).",
  "settings.proxyValidationWireguardMtu":
    "MTU tunelu musí být mezi {{min}} a {{max}}.",
  "settings.proxyValidationWireguardKeepalive":
    "Keepalive je celé číslo sekund, hodnota 0 jej vypíná.",
  "status.proxyTunnelPublicKeyCopied": "Veřejný klíč zkopírován.",
  "settings.qualityProfiles": "Profily kvality",
  "settings.downloadClients": "Klienti pro stahování",
  "settings.mediaServers": "Mediální servery",
  "settings.downloadClientRouting": "Směrování klientů pro stahování",
  "settings.moviesSettings": "Nastavení filmů",
  "settings.seriesSettings": "Nastavení seriálů",
  "settings.animeSettings": "Nastavení anime",
  "facetSettings.general": "Obecné",
  "facetSettings.quality": "Kvalita",
  "facetSettings.renaming": "Přejmenování",
  "facetSettings.routing": "Směrování",
  "facetSettings.scoringPersona": "Persona hodnocení",
  "facetSettings.scoringPersonaOverrideLabel": "Přepsání persony",
  "facetSettings.scoringPersonaUseDefault": "Použít výchozí z profilu",
  "facetSettings.scoringBehavior": "Chování hodnocení",
  "facetSettings.scoringBehaviorHint":
    "Jak jsou vydání hodnocena při vyhledávání. Určuje to persona. Jemné ladění proveďte úpravou profilu kvality.",
  "persona.trait.balanced.source":
    "Zdroj: standardní preference (BluRay > WEB-DL > WeRip)",
  "persona.trait.balanced.audio": "Zvuk: vyvážené vážení kodeků",
  "persona.trait.balanced.x265": "x265: penalizováno pod 4K",
  "persona.trait.balanced.size":
    "Velikost souboru: příliš velké soubory jsou penalizovány",
  "persona.trait.balanced.remux": "Remux: standardně nezvýhodněno",
  "persona.trait.balanced.hdr": "HDR: Dolby Vision a HDR10 jsou zvýhodněny",
  "persona.trait.audiophile.source": "Zdroj: silně preferován BluRay",
  "persona.trait.audiophile.audio":
    "Zvuk: silně zvýhodněny bezeztrátové kodeky (TrueHD, DTS-X, FLAC)",
  "persona.trait.audiophile.x265": "x265: silně penalizováno pod 4K",
  "persona.trait.audiophile.size":
    "Velikost souboru: preferovány větší soubory",
  "persona.trait.audiophile.remux": "Remux: velmi vysoký bonus",
  "persona.trait.audiophile.hdr": "HDR: Dolby Vision silně zvýhodněno",
  "persona.trait.efficient.source": "Zdroj: preferováno WEB-DL a WEB-Rip",
  "persona.trait.efficient.audio":
    "Zvuk: ztrátové kodeky akceptovány (preferováno DDP)",
  "persona.trait.efficient.x265": "x265: zvýhodněno při všech rozlišeních",
  "persona.trait.efficient.size":
    "Velikost souboru: preferována kompaktní kódování, příliš velké soubory jsou silně penalizovány",
  "persona.trait.efficient.remux": "Remux: nezvýhodněno",
  "persona.trait.efficient.hdr": "HDR: standardní",
  "persona.trait.compatible.source": "Zdroj: preferováno WEB-DL",
  "persona.trait.compatible.audio":
    "Zvuk: DDP a AAC zvýhodněny kvůli široké podpoře zařízení",
  "persona.trait.compatible.x265": "x265: preferováno H.264 před H.265",
  "persona.trait.compatible.size":
    "Velikost souboru: příliš velké soubory jsou penalizovány",
  "persona.trait.compatible.remux": "Remux: nezvýhodněno",
  "persona.trait.compatible.hdr":
    "HDR: Dolby Vision penalizováno (riziko kompatibility)",
  "settings.moviesLibrarySettings": "Nastavení mediálních souborů filmů",
  "settings.seriesLibrarySettings": "Nastavení mediálních souborů seriálů",
  "libraryFilter.all": "Všechny knihovny",
  "libraryFilter.selectedCount": "Knihoven: {{count}}",
  "settings.librariesLabel": "Knihovny",
  "settings.libraryNameLabel": "Název knihovny",
  "settings.libraryNamePlaceholder": "Pro děti",
  "settings.libraryNewButton": "Nová knihovna",
  "settings.librarySaveAndScanButton": "Uložit a prohledat",
  "settings.librarySaveOnlyButton": "Jen uložit",
  "settings.libraryDeleteButton": "Smazat knihovnu",
  "settings.libraryDeleteConfirm":
    "Smazat {{name}}? Mediální soubory na disku nebudou odstraněny.",
  "settings.libraryRemoveRootsTitle": "Odebrat kořenové složky",
  "settings.libraryRemoveRootsConfirm":
    "Odebráním {{paths}} se z katalogu odeberou i všechny tituly v nich. Soubory médií na disku odstraněny nebudou.",
  "settings.libraryRemoveRootsEntry": "{{path}} (titulů: {{count}})",
  "settings.libraryRemoveRootsEntry.one": "{{path}} ({{count}} titul)",
  "settings.libraryRootsRemovedTitles":
    "Knihovna uložena. Tituly odebrané z katalogu: {{count}}.",
  "settings.libraryEmpty": "Nejsou dostupné žádné knihovny.",
  "settings.libraryCreated": "Knihovna vytvořena.",
  "settings.librarySaved": "Knihovna uložena.",
  "settings.libraryDeleted": "Knihovna smazána.",
  "settings.librarySaveFailed": "Uložení knihovny se nezdařilo.",
  "settings.libraryDeleteFailed": "Smazání knihovny se nezdařilo.",
  "settings.libraryDeleteQueued":
    "Knihovna se maže. Zůstane v seznamu, dokud nebudou odebrány její tituly.",
  "settings.libraryDeleteProgressClearing":
    "Mazání záznamů titulů: {{processed}} z {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "Odebírání titulů: {{processed}} z {{total}}",
  "settings.librarySettingsLoadFailed":
    "Načtení nastavení knihovny se nezdařilo.",
  "settings.libraryRequiredAudioLabel": "Požadovaný zvuk",
  "settings.libraryEffectiveAudio": "Platná hodnota: {{value}}",
  "settings.libraryEffectiveValue": "Platná hodnota: {{value}}",
  "settings.searchLanguages": "Jazyky pro vyhledávání vydání",
  "settings.searchLanguagesHelp":
    "Názvy vydání, které se mají také hledat, v pořadí. Automatické vyhledávání je použije jako zálohu; interaktivní vyhledávání zkusí všechny.",
  "settings.searchAliases": "Vlastní názvy vydání",
  "settings.searchAliasesHelp": "Oddělte názvy středníky",
  "settings.libraryMetadataLanguageLabel": "Jazyk metadat",
  "settings.libraryEffectiveMetadataLanguage": "Platná hodnota: {{value}}",
  "settings.librarySeasonFoldersLabel": "Složky řad",
  "settings.libraryEffectiveSeasonFolders": "Platná hodnota: {{value}}",
  "settings.libraryInheritGlobal": "Zdědit globální výchozí hodnotu",
  "settings.useSeasonFoldersLabel": "Používat složky řad",
  "settings.useSeasonFoldersHelp":
    "Umístit soubory epizod do jejich složky řady nebo speciálů.",
  "settings.libraryQualityProfileLabel": "Profil kvality",
  "settings.libraryRequestQualityProfilesLabel": "Profily pro žádosti",
  "settings.libraryRequestQualityProfilesHelp":
    "Nechte prázdné, aby žádosti používaly profil kvality knihovny.",
  "settings.libraryInheritFacet": "Zdědit výchozí hodnotu z katalogu",
  "settings.libraryCustomRouting": "Vlastní směrování knihovny",
  "settings.libraryEffectiveProfile": "Platná hodnota: {{value}}",
  "settings.libraryScoringPersonaLabel": "Persona hodnocení",
  "settings.libraryEffectivePersona": "Platná hodnota: {{value}}",
  "settings.rootFoldersLabel": "Kořenové složky",
  "settings.rootFoldersEmpty":
    "Nejsou nastaveny žádné kořenové složky. Přidejte alespoň jednu cestu.",
  "settings.rootFoldersHelp":
    "Kořenové složky jsou nejvyšší adresáře, kde jsou uložena média. Výchozí složka se používá pro nové tituly.",
  "settings.rootFolderAdd": "Přidat kořenovou složku",
  "settings.rootFolderEdit": "Upravit kořenovou složku",
  "settings.rootFolderConflict":
    "Tuto kořenovou složku už používá {{libraries}}.",
  "settings.rootFolderSetDefault": "Nastavit jako výchozí",
  "settings.rootFolderInvalid": "Neplatná",
  "settings.rootFolderInvalidTooltip":
    "Scryeru se nepodařilo tuto kořenovou složku prohledat z hostitele.",
  "settings.rootFolderValidationUnavailable":
    "Ověření kořenové složky je dočasně nedostupné. Uložené cesty nebyly označeny jako neplatné.",
  "settings.unsavedLibraryChangesTitle": "Neuložené změny knihovny",
  "settings.unsavedLibraryChangesConfirm":
    "Zahodit neuložené změny knihovny a opustit tuto stránku?",
  "settings.libraryScanTitle": "Prohledání knihovny",
  "settings.libraryScanButton": "Prohledat knihovnu",
  "settings.libraryScanRunning": "Prohledává se knihovna…",
  "settings.libraryScanSummary":
    "Importováno: {{imported}}, přeskočeno: {{skipped}}, nepřiřazeno: {{unmatched}}.",
  "settings.libraryScanFailed": "Prohledání knihovny se nezdařilo.",
  "settings.libraryScanCancel": "Zrušit",
  "settings.libraryScanRunInBackground": "Spustit na pozadí",
  "settings.libraryScanCancelFailed":
    "Zrušení prohledání knihovny se nezdařilo.",
  "settings.libraryScanCanceledSummary":
    "Prohledání knihovny zrušeno. Importováno: {{imported}}, přeskočeno: {{skipped}}, nepřiřazeno: {{unmatched}}.",
  "settings.libraryScanToastTitle": "Prohledání knihovny {{facet}}",
  "settings.libraryScanDiscovering": "Zjišťování titulů…",
  "settings.libraryScanProgressPending": "Čeká se na zjištění…",
  "settings.libraryScanProgressCalculatingTotal": "Počítá se celkový počet…",
  "settings.libraryScanProgressScannedCount": "Prohledáno: {{count}}",
  "settings.libraryScanTitleMatch": "Přiřazení titulu",
  "settings.libraryScanFilesScanned": "Analýza médií",
  "settings.libraryScanNoTitleMatchNeeded": "Přiřazení titulu není potřeba",
  "settings.libraryScanNoFilesToScan": "Analýza médií není potřeba",
  "settings.libraryScanAlreadyRunning":
    "Prohledání knihovny {{facet}} už probíhá.",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "settings.libraryScanScanningSubtitle":
    "Nalezeno titulů: {{count}} · analýza médií…",
  "settings.libraryScanDoneSubtitle":
    "Prohledání dokončeno · titulů: {{count}}",
  "settings.libraryScanIssuesSubtitle":
    "Dokončeno s problémy · titulů: {{count}}",
  "settings.libraryScanFailedSubtitle": "Prohledání se nezdařilo",
  "settings.libraryScanCanceledSubtitle": "Prohledání zrušeno",
  "settings.libraryScanBadgeDone": "Hotovo",
  "settings.libraryScanBadgeReview": "Ke kontrole",
  "settings.libraryScanBadgeFailed": "Selhalo",
  "settings.libraryScanBadgeCanceled": "Zrušeno",
  "settings.libraryScanViewTitles": "Zobrazit titulů: {{count}}",
  "settings.libraryScanReviewUnmatched":
    "Zkontrolovat nepřiřazených: {{count}}",
  "jobs.title": "Úlohy",
  "jobs.schedule": "Plán",
  "jobs.never": "Nikdy",
  "jobs.runSummaryCompleted": "Dokončeno",
  "jobs.runSummaryRunning": "Probíhá",
  "jobs.recentRuns": "Nedávné běhy",
  "jobs.loadingRecentRuns": "Načítání nedávných běhů…",
  "jobs.noRunsYet": "Zatím nebyly zaznamenány žádné běhy.",
  "jobs.healthCheckIssues": "Problémy kontroly stavu",
  "jobs.fullHashBackfillFailures": "Soubory, které se nepodařilo hashovat",
  "jobs.fullHashBackfillFailuresMore": "…a další nezobrazené: {{count}}",
  "jobs.nextRunPrefix": "Příští běh: {{value}}",
  "jobs.nothingToDo": "Nic k provedení, zkontrolováno {{value}}",
  "jobs.startedAt": "Spuštěno {{value}}",
  "activity.jobs.queuedAt": "Ve frontě od {{value}}",
  "jobs.completedAt": "Dokončeno {{value}}",
  "jobs.failedToTrigger": "Spuštění úlohy se nezdařilo",
  "jobs.column.name": "Název",
  "jobs.column.schedule": "Plán",
  "jobs.column.nextRun": "Příští běh",
  "jobs.column.lastRun": "Poslední běh",
  "jobs.column.status": "Stav",
  "jobs.action.run": "Spustit",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "Tento plán už není platný, takže podle něj skript nebude spuštěn. Upravte skript a zvolte nový plán.",
  "jobs.scheduleReason.unknown":
    "Tento plán nelze vyhodnotit, takže podle něj skript nebude spuštěn.",
  "jobs.action.runNow": "Spustit nyní",
  "jobs.cancelSearchRequested":
    "Zrušení vyžádáno. Aktuální krok hledání se dokončí a pak se zbývající kroky zastaví.",
  "jobs.cancelSearchNotRunning": "Toto hledání už neběží.",
  "jobs.cancelSearchFailed": "Hledání se nepodařilo zrušit.",
  "jobs.action.runArtworkNow": "Spustit nyní (přepsat plán)",
  "jobs.status.idle": "Nečinná",
  "jobs.status.queued": "Ve frontě",
  "jobs.status.discovering": "Zjišťování",
  "jobs.status.running": "Probíhá",
  "jobs.status.completed": "Dokončeno",
  "jobs.status.warning": "Varování",
  "jobs.status.failed": "Selhalo",
  "jobs.status.paused": "Pozastaveno",
  "jobs.status.cancelling": "Ruší se",
  "jobs.status.cancelled": "Zrušeno",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "Pracovní prostory stahování ({{workspaces}}) obsahují {{bytes}} bajtů rozbalených archivů",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "Stažení, která se nepodařilo rozbalit při žádném pokusu: {{blocked}}; zopakujte jejich import a zkuste to znovu",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "Položky ve složkách .scry-ex kořenových složek knihoven, které nevytvořil Scryer, a proto zůstávají na místě: {{unmarked}}",
  "jobs.triggerSource.manual": "Ručně",
  "jobs.triggerSource.scheduledStartup": "Naplánováno při spuštění",
  "jobs.triggerSource.scheduledInterval": "Naplánovaný interval",
  "jobs.triggerSource.scheduledDaily": "Naplánováno denně",
  "jobs.triggerSource.systemInternal": "Interní systémová akce",
  "jobs.triggerSource.rule": "Pravidlo",
  "jobs.triggerSource.qualityProfile": "Profil kvality",
  "jobs.builtin.title": "Plán úloh",
  "jobs.custom.title": "Vaše úlohy",
  "jobs.custom.description":
    "Skripty, které spouštíte podle plánu nebo na vyžádání.",
  "jobs.custom.add": "Přidat úlohu",
  "jobs.custom.addTitle": "Přidat úlohu",
  "jobs.custom.editTitle": "Upravit úlohu",
  "jobs.custom.editorDescription":
    "Napište skript nebo ukažte na soubor na disku a pak zvolte, kdy se spustí.",
  "jobs.custom.empty":
    "Zatím žádné úlohy. Přidejte skript, aby se spouštěl podle plánu.",
  "jobs.custom.edit": "Upravit úlohu",
  "jobs.custom.enable": "Zapnout úlohu",
  "jobs.custom.disable": "Vypnout úlohu",
  "jobs.custom.disabled": "Vypnuto",
  "jobs.custom.delete": "Smazat úlohu",
  "jobs.custom.capturedOutput": "Zachycený výstup",
  "jobs.custom.noOutput": "Zatím žádné běhy se zachyceným výstupem.",
  "jobs.custom.started": "Spuštěno",
  "jobs.custom.duration": "Doba trvání",
  "jobs.custom.exitCode": "Návratový kód",
  "deletePreview.counting": "Počítání souborů ke smazání...",
  "deletePreview.error": "Náhled mazání se nepodařilo připravit.",
  "deletePreview.folderUnknown":
    "Scryer nepozná, ve které složce jsou soubory tohoto titulu, takže z disku nic nesmaže.",
  "deletePreview.removeFromCatalogOnly": "Odebrat pouze z katalogu",
  "deletePreview.files": "Soubory",
  "deletePreview.media": "Média",
  "deletePreview.subtitles": "Titulky",
  "deletePreview.images": "Obrázky",
  "deletePreview.other": "Ostatní",
  "deletePreview.folders": "Složky",
  "deletePreview.samplePaths": "Ukázkové cesty",
  "deletePreview.confirmPrompt": "Pro potvrzení tohoto mazání napište DELETE.",
  "settings.movieSettingsSaved": "Nastavení filmů uloženo.",
  "settings.seriesSettingsSaved": "Nastavení seriálů uloženo.",
  "settings.qualityProfileSection": "Profil kvality",
  "settings.qualityProfileGlobalLabel": "Výchozí profil kvality (globální)",
  "settings.qualityProfileNameRequired": "Je vyžadován název profilu kvality.",
  "settings.qualityProfileNameDuplicate":
    "Názvy profilů kvality musí být jedinečné.",
  "settings.qualityProfileGlobalHelp":
    "Použije se, když ho kategorie nepřepíše.",
  "settings.qualityProfileOverrideLabel": "Přepsání kvality pro {{category}}",
  "settings.qualityProfileOverridesLabel":
    "Přepsání profilu kvality podle kategorie",
  "settings.qualityProfileOverrideHelp":
    "Zvolte dědit pro návrat ke globálnímu výchozímu nastavení této kategorie obsahu.",
  "settings.qualityProfileInheritLabel": "Zdědit z globálního nastavení",
  "settings.qualityProfileInheritNamed":
    "Zdědit z globálního nastavení ({{name}})",
  "settings.qualityProfileCatalogInvalid":
    "Katalog profilů kvality není platný JSON.",
  "settings.qualityProfileUnknown": "Neznámé ID profilu kvality „{{id}}“.",
  "settings.qualitySettingsSaved": "Nastavení kvality uloženo.",
  "settings.audioLanguagePreferences": "Preference jazyka zvuku",
  "settings.audioLanguagePreferencesInfo":
    "Řadí vydání podle jazyka zvuku, aniž by některá odmítala. Na rozdíl od povinných jazyků se vydání bez těchto jazyků přesto vezme, pokud nic lepšího není, a nahradí se, jakmile se objeví lepší.",
  "settings.libraryAudioLanguagePreferencesHelp":
    "Přepsání pro tuto knihovnu. Prázdný seznam nebo volba dědění použije výchozí nastavení katalogu.",
  "settings.audioPreferredLanguages": "Preferované jazyky",
  "settings.audioPreferredLanguagesHint":
    "V pořadí preference. Vydání s prvním jazykem se řadí výše než vydání jen s druhým atd. Soubor bez kteréhokoli z nich zůstává cílem vylepšení.",
  "settings.audioPreferredMoveUp": "Posunout {{language}} nahoru",
  "settings.audioPreferredMoveDown": "Posunout {{language}} dolů",
  "settings.audioOptionalLanguages": "Volitelné jazyky",
  "settings.audioOptionalLanguagesHint":
    "Hodí se. Mezi vydáními stejné kvality vyhrává to, které obsahuje více těchto jazyků.",
  "settings.audioOptionalKeepSearching":
    "Pokračovat v hledání volitelných jazyků",
  "settings.audioOptionalKeepSearchingHint":
    "Je-li zapnuto, soubor bez volitelných jazyků zůstává cílem vylepšení. Je-li vypnuto, taková vydání ho při nalezení stále nahradí, ale aktivně se nehledají.",
  "settings.downloadClientRoutingSaved":
    "Směrování klientů pro stahování uloženo.",
  "settings.downloadClientRoutingSavedFor":
    "Směrování klientů pro stahování uloženo pro „{{name}}“.",
  "settings.delayProfiles": "Profily zpoždění",
  "settings.acquisition": "Získávání",
  "settings.acquisitionSaved": "Nastavení získávání uloženo.",
  "settings.acquisitionIntro":
    "RSS je ustálená cesta získávání: každá požadovaná položka je aktivně vyhledána jednou na indexer a pak sledována přes RSS. Aktivní dohledávání je rozvrženo a konečné.",
  "settings.acquisitionEnabled": "Zapnout automatické získávání",
  "settings.acquisitionEnabledHelp":
    "Spouští smyčku získávání na pozadí: konvergenční vyhledávací průchody a párování přes RSS.",
  "qualityProfile.minUpgradeScoreDelta":
    "Minimální rozdíl skóre ve stejné úrovni",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "Vydání ve stejné úrovni kvality musí překonat skóre aktuálního souboru alespoň o tuto hodnotu.",
  "qualityProfile.minMissingEpisodesForPack":
    "Minimum chybějících epizod pro balík",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "Balík sezóny se hledá jen tehdy, když v sezóně chybí alespoň tolik epizod. Výchozí 2. Při hodnotě 1 může automatické hledání jedné chybějící epizody vzít i balík, což může stáhnout epizody, které už máte.",
  "qualityProfile.minMissingPercentForSeriesPack":
    "Minimum chybějících epizod pro vícesezónní balík (%)",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "Vícesezónní balík se zvažuje jen tehdy, když chybí více než toto procento epizod seriálu. Výchozí 30. Při 0 stačí jakákoli chybějící epizoda; při 100 se vícesezónní balíky nikdy neberou.",
  "settings.acquisitionConvergence": "Konvergence a tempo",
  "settings.acquisitionPollIntervalSeconds": "Interval kontroly (sekundy)",
  "settings.acquisitionPollIntervalSecondsHelp":
    "Jak často se u klientů pro stahování kontrolují neúspěšná stahování.",
  "settings.acquisitionWalkIntervalSeconds":
    "Interval vyhledávacího průchodu (sekundy)",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Jak často se knihovna kontroluje na chybějící a vylepšitelná média a vyhledá se dávka titulů. Přidání titulu, úprava profilu kvality a podobné změny spustí průchod okamžitě. Průchod nikdy neběží častěji než interval kontroly.",
  "settings.acquisitionWalkIntensity": "Intenzita procházení hledání",
  "settings.acquisitionWalkIntensityHelp":
    "Kolik výkonu počítače smí procházení hledání použít. Normální se samo přepne na Tiché, jakmile chybí nebo je pod cutoffem více než 10 000 položek, takže velká knihovna zůstane na pozadí. Horlivé se nepřepíná nikdy.",
  "settings.acquisitionWalkIntensity.QUIET":
    "Tiché: asi desetina času, jeden titul najednou",
  "settings.acquisitionWalkIntensity.NORMAL":
    "Normální: asi pětina času, dva tituly najednou",
  "settings.acquisitionWalkIntensity.EAGER":
    "Horlivé: asi polovina času, čtyři tituly najednou",
  "settings.acquisitionMaxScopesPerCycle":
    "Max. počet položek vyhodnocených za cyklus",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Horní hranice vyhodnocení pro jeden cyklus dohledávání. Skutečnou rychlost požadavků určují limity indexeru — ne tento počet.",
  "settings.acquisitionReconvergeDays": "Znovu konvergovat po (dnech)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 to vypíná (doporučeno): konvergované položky jsou sledovány přes RSS. Zapněte pouze jako záložní opakovanou kontrolu, když se ukáže, že je feed neúplný.",
  "settings.movieAvailability": "Dostupnost filmu",
  "settings.libraryMovieAvailabilityDescription":
    "Přepsat nastavení dostupnosti oblasti Filmy pro tuto knihovnu. Každý film si může stále nastavit vlastní minimální dostupnost.",
  "settings.movieAvailabilityFacetDescription":
    "Kdy automatické vyhledávání začne film hledat. Každá knihovna filmů může tato nastavení přepsat a každý film si může nastavit vlastní minimální dostupnost.",
  "settings.movieDefaultAvailability": "Výchozí minimální dostupnost",
  "settings.movieDefaultAvailabilityHelp":
    "Platí pro každý film, který nemá vlastní minimální dostupnost.",
  "settings.movieReleaseMarket": "Trh vydání",
  "settings.movieReleaseMarketHelp":
    "Dvoupísmenný kód země podle ISO-3166 použitý pro výběr kinodistribučního, digitálního a fyzického data.",
  "settings.movieAvailabilityDelay": "Posun dostupnosti (dny)",
  "settings.movieAvailabilityDelayHelp":
    "Záporné hodnoty umožňují dřívější získání; kladné jej zpožďují. Nula začíná v den vydání.",
  "settings.movieAvailabilityStatus.available": "Dostupné",
  "settings.movieAvailabilityStatus.waiting": "Čeká se",
  "settings.movieAvailabilityStatus.unknown": "Neznámé",
  "settings.movieAvailability.known": "Známé datum",
  "settings.movieAvailability.estimated": "Odhadované datum",
  "settings.movieAvailability.reason.available": "Vybraný práh byl splněn.",
  "settings.movieAvailability.reason.release_dates_unknown":
    "Data vydání zatím nejsou známa.",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "Aktualizují se data pro vybraný trh.",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "Datum kinopremiéry je neznámé.",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "Datum digitálního nebo fyzického vydání je neznámé.",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "Známé datum domácího vydání se nepodařilo přečíst.",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "Odhadnuto z nejdřívějšího digitálního nebo fyzického vydání na libovolném trhu.",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "Odhadnuto 90 dní po nejdřívější kinopremiéře na libovolném trhu.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "Odhadnuto z nejdřívější kinopremiéry na libovolném trhu.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "Odhadnuto z nejdřívějšího domácího vydání na libovolném trhu.",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "Čeká se na datum vydání.",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "Platné datum vydání je mimo rozsah.",
  "settings.delayProfileExisting": "Existující profily zpoždění",
  "settings.delayProfileNone":
    "Nejsou nastaveny žádné profily zpoždění. Vydání budou stahována okamžitě.",
  "settings.delayProfileCreate": "Vytvořit profil",
  "settings.delayProfileCreateNew": "Vytvořit nový profil zpoždění",
  "settings.delayProfileEdit": "Upravit profil",
  "settings.delayProfileConfirmDiscardTitle":
    "Zahodit aktuální úpravy profilu zpoždění?",
  "settings.delayProfileConfirmDiscardDescription":
    "Vaše aktuální úpravy profilu zpoždění budou ztraceny.",
  "settings.delayProfileDeleteConfirm": "Smazat tento profil zpoždění?",
  "settings.delayProfileNameLabel": "Název",
  "settings.delayProfileNamePlaceholder": "např. Počkat na lepší kvalitu",
  "settings.delayProfileNameRequired": "Je vyžadován název profilu zpoždění.",
  "settings.delayProfileUsenetDelay": "Zpoždění Usenetu (minuty)",
  "settings.delayProfileUsenetDelayHelp":
    "Jak dlouho zadržet vydání z Usenetu před stažením. 0 = stáhnout okamžitě.",
  "settings.delayProfileTorrentDelay": "Zpoždění torrentu (minuty)",
  "settings.delayProfileTorrentDelayHelp":
    "Jak dlouho zadržet torrentová vydání před stažením. 0 = stáhnout okamžitě.",
  "settings.delayProfileProtocolModeLabel": "Režim protokolu",
  "settings.delayProfileProtocolModeHelp":
    "Zpoždění se měří od okamžiku, kdy indexer vydání zveřejnil. Preferovaný protokol rozhoduje mezi jinak rovnocennými vydáními a určuje nárok na obejití.",
  "settings.delayProfileProtocolMode.preferUsenet": "Preferovat Usenet",
  "settings.delayProfileProtocolMode.preferTorrent": "Preferovat Torrent",
  "settings.delayProfileProtocolMode.onlyUsenet": "Pouze Usenet",
  "settings.delayProfileProtocolMode.onlyTorrent": "Pouze Torrent",
  "settings.delayProfileMinAge": "Minimální stáří (minuty)",
  "settings.delayProfileMinAgeHelp":
    "Pouze Usenet. Pevná zábrana — vydání mladší než toto jsou zadržena bez ohledu na skóre. Brání stažení neúplných NZB. 0 = vypnuto.",
  "settings.delayProfileBypassLabel": "Práh skóre pro obejití",
  "settings.delayProfileBypassPlaceholder":
    "Nechte prázdné, pokud nikdy neobcházet",
  "settings.delayProfileBypassHelp":
    "Pokud vydání na preferovaném protokolu dosáhne tohoto prahu nebo vyšší hodnoty, stáhne se okamžitě bez ohledu na zpoždění.",
  "settings.delayProfileBypassHighestQualityLabel":
    "Obejít zpoždění pro nejvyšší kvalitu",
  "settings.delayProfileBypassHighestQualityHelp":
    "Stáhne nejkvalitnější vhodné vydání okamžitě, pokud je na preferovaném protokolu.",
  "settings.delayProfileFacetsLabel": "Platí pro",
  "settings.delayProfileFacetsHelp":
    "Pro které typy obsahu tento profil platí. Nechte vše nezaškrtnuté pro všechny typy.",
  "settings.delayProfileLibrariesLabel": "Knihovny",
  "settings.delayProfileLibrariesHelp":
    "Knihovny, pro které tento profil platí. Nechte vybrané všechny, aby platil pro každou knihovnu. Smazáním poslední knihovny profilu se profil vypne.",
  "settings.delayProfileUnknownLibrary": "Neznámá knihovna",
  "settings.delayProfileAllFacets": "Vše",
  "settings.delayProfileTagsLabel": "Štítky",
  "settings.delayProfileTagsPlaceholder":
    "Štítky oddělené čárkou (prázdné = výchozí pro vše ostatní)",
  "settings.delayProfileTagsHelp":
    "Přiřazovat tituly podle štítku. Prázdné znamená, že tento profil je výchozí pro vše ostatní.",
  "settings.delayProfilePriorityLabel": "Priorita",
  "settings.delayProfilePriorityHelp":
    "Nižší číslo = vyšší priorita. Vyhraje první odpovídající profil.",
  "settings.delayProfileEnabledLabel": "Zapnuto",
  "settings.delayProfilesSaved": "Profily zpoždění uloženy.",
  "settings.delayProfileSaveError": "Uložení profilů zpoždění se nezdařilo.",
  "settings.seedingProfiles": "Profily seedování",
  "settings.seedingProfileExisting": "Existující profily seedování",
  "settings.seedingProfileNone":
    "Nejsou nastaveny žádné profily seedování. Torrenty se stahují bez cílů seedování Scryeru a řídí se vlastními limity vašeho klienta pro stahování.",
  "settings.seedingProfileCreate": "Vytvořit profil",
  "settings.seedingProfileCreateNew": "Vytvořit nový profil seedování",
  "settings.seedingProfileEdit": "Upravit profil",
  "settings.seedingProfileConfirmDiscardTitle":
    "Zahodit aktuální úpravy profilu seedování?",
  "settings.seedingProfileConfirmDiscardDescription":
    "Vaše aktuální úpravy profilu seedování budou ztraceny.",
  "settings.seedingProfileDeleteConfirm": "Smazat tento profil seedování?",
  "settings.seedingProfileNameLabel": "Název",
  "settings.seedingProfileNamePlaceholder":
    "např. Soukromý tracker — poměr 1.0",
  "settings.seedingProfileGoalPlaceholder":
    "Nechte prázdné pro použití vlastního limitu klienta",
  "settings.seedingProfileRatioLabel": "Poměr",
  "settings.seedingProfileRatioHelp":
    "Zastavit seedování po dosažení tohoto poměru sdílení. Prázdné ponechává vlastní limit klienta pro stahování.",
  "settings.seedingProfileNameRequired": "Zadejte název tohoto profilu.",
  "settings.seedingProfileRatioInvalid":
    "Zadejte číslo nula nebo větší, nebo pole nechte prázdné.",
  "settings.seedingProfileDurationInvalid":
    "Zadejte dobu jako 90m, 36h, 1d 12h nebo 2w, nebo pole nechte prázdné.",
  "settings.seedingProfileMinimumSeedersInvalid":
    "Zadejte celé číslo 0 nebo větší, nebo pole nechte prázdné.",
  "settings.seedingProfileSeedTimeFormatHint":
    "Doba trvání, například 90m, 36h, 1d 12h nebo 2w. Obyčejné číslo znamená minuty.",
  "settings.seedingProfileSeedTimeLabel": "Čas seedování",
  "settings.seedingProfileMinimumSeedersLabel": "Minimální počet seederů",
  "settings.seedingProfileMinimumSeedersHelp":
    "Vydání z indexeru používajícího tento profil potřebují ke stažení alespoň tento počet seederů. Nechte prázdné pro použití systémové výchozí hodnoty; zadejte 0 pro vypnutí kontroly.",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "Indexery, které nehlásí počet seederů, jsou vždy způsobilé.",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "Profil přiřazený pouze přes položku směrování klienta pro stahování neuplatňuje své minimum: kontrola proběhne ještě před výběrem klienta, takže se zohlední profil indexeru, pak profil importovaný z Prowlarru a nakonec výchozí profil.",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "Prázdné pole dědí nastavení Výchozí minimální počet seederů, nikoli hodnotu importovanou z Prowlarru — přiřazením tohoto profilu indexeru spravovanému Prowlarrem se toto importované minimum nahradí.",
  "settings.seedingProfileMinimumSeedersPlaceholder":
    "Nechte prázdné pro použití systémové výchozí hodnoty",
  "settings.seedingProfileMinimumSeedersOffBadge": "Kontrola seederů vypnuta",
  "settings.seedingProfileMinimumSeedersBadge": "Seederů: ≥ {{value}}",
  "settings.seedingMinimumSeedersFloorLabel": "Výchozí minimální počet seederů",
  "settings.seedingMinimumSeedersFloorHelp":
    "Použije se, pokud žádný profil seedování nepokrývá indexer, ze kterého vydání pochází. Zadejte 0 pro povolení vydání bez seederů kdekoli.",
  "settings.seedingMinimumSeedersFloorSaved":
    "Výchozí minimální počet seederů uložen.",
  "settings.seedingProfileSeedTimeHelp":
    "Zastavit seedování po dosažení této doby seedování torrentu. Prázdné ponechává vlastní limit klienta pro stahování.",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "Transmission nemá celkový limit doby seedování, takže se zde namapuje na jeho limit nečinnosti.",
  "settings.seedingProfileBehaviorColumn": "Chování",
  "settings.seedingProfileSeasonPackSummary": "Balíčky řad: {{value}}",
  "settings.seedingProfileIgnoresMinimums": "Ignoruje minima trackeru",
  "settings.seedingProfileNoneAvailable":
    "Zatím žádné profily — vytvořte jeden v Nastavení → Profily seedování",
  "settings.seedingProfileSeasonPackAdvanced":
    "Přepsání pro balíčky řad (pokročilé)",
  "settings.seedingProfileSeasonPackModeLabel": "Cíle pro balíčky řad",
  "settings.seedingProfileSeasonPackModeHelp":
    "Dědit použije výše uvedené cíle i pro balíčky řad. Přepsat použije místo nich cíle pro balíčky řad.",
  "settings.seedingProfileSeasonPackInherit": "Dědit",
  "settings.seedingProfileSeasonPackOverride": "Přepsat",
  "settings.seedingProfileSeasonPackRatioLabel": "Poměr pro balíček řady",
  "settings.seedingProfileSeasonPackSeedTimeLabel":
    "Čas seedování pro balíček řady",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "Použito pouze v režimu přepsání. Prázdné pole ponechává tento cíl na klientovi pro stahování.",
  "settings.seedingProfileHonorTrackerMinimumsLabel":
    "Respektovat minima trackeru",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "Zvýší výsledné cíle na minimální poměr a čas seedování, které vydání deklaruje, aby soukromé trackery nezaznamenaly hit and run.",
  "settings.seedingProfilePostImportTrackingLabel": "Po importu",
  "settings.seedingProfilePostImportTrackingHelp":
    "Zda Scryer po naimportování souborů dál spravuje torrent.",
  "settings.seedingProfilePostImportTrackingPark":
    "Pokračovat ve správě, dokud nejsou splněny cíle",
  "settings.seedingProfilePostImportTrackingHandOff":
    "Předat klientovi pro stahování",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "Předáno",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "Po importu Scryer přestane tento torrent spravovat: položka zůstává v klientovi, nikdy se automaticky neodebere a opustí frontu. Cíle seedování ani akce po splnění cíle se už neuplatní — převezmou to vlastní limity vašeho klienta. Soubory jsou stále importovány přes hardlink nebo kopii, zatímco torrent seeduje.",
  "settings.seedingProfileGoalMetActionLabel": "Po splnění cíle",
  "settings.seedingProfileGoalMetActionHelp":
    "Co se stane s torrentem po dosažení jeho cíle seedování.",
  "settings.seedingProfileGoalMetRemoveEntry": "Odebrat položku",
  "settings.seedingProfileGoalMetStopSeeding": "Zastavit seedování",
  "settings.seedingProfileGoalMetKeep": "Pokračovat v seedování",
  "settings.seedingProfileNeverRemoveLabel": "Nikdy neodebírat",
  "settings.seedingProfileNeverRemoveHelp":
    "Blokuje veškeré automatické odebírání torrentů stažených pod tímto profilem, i po splnění cíle. Musíte je odebrat sami.",
  "settings.seedingProfileNeverRemoveBadge": "Nikdy neodebráno",
  "settings.seedingProfileDefaultTitle": "Výchozí profil seedování",
  "settings.seedingProfileDefaultLabel":
    "Platí, když nic konkrétnějšího neodpovídá",
  "settings.seedingProfileDefaultHelp":
    "Použije se pro stažení torrentů, když ani indexer, ani položka směrování klienta pro stahování profil neuvádí.",
  "settings.seedingProfileDefaultNone":
    "Žádný výchozí — použít vlastní limity klienta",
  "settings.seedingProfileDefaultBadge": "Výchozí",
  "settings.seedingProfileMissing": "Chybějící profil „{{id}}“",
  "settings.seedingProfileSaved": "Profil seedování uložen.",
  "settings.seedingProfileSaveError": "Uložení profilu seedování se nezdařilo.",
  "settings.seedingProfileDeleted": "Profil seedování smazán.",
  "settings.seedingProfileDeleteError":
    "Smazání profilu seedování se nezdařilo.",
  "settings.seedingProfileDefaultSaved": "Výchozí profil seedování uložen.",
  "settings.seedingProfileProwlarrManaged": "Spravováno Prowlarrem",
  "settings.seedingProfileProwlarrManagedMinimum":
    "Spravováno Prowlarrem · min. seederů: {{count}}",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "Spravováno Prowlarrem · minimálně 1 seeder",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "Spravováno Prowlarrem · kontrola seederů vypnuta",
  "settings.seedingProfileInherit": "Zdědit výchozí",
  "settings.seedingProfileInheritProwlarrMinimum":
    "Zdědit výchozí · Prowlarr, min. seederů: {{count}}",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "Zdědit výchozí · Prowlarr minimálně 1 seeder",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "Zdědit výchozí · kontrola seederů Prowlarru vypnuta",
  "settings.seedingProfileRoutingInherit": "Zdědit globální výchozí",
  "settings.seedingProfileColumn": "Profil seedování",
  "settings.seedingProfileIndexerLabel": "Profil seedování pro {{name}}",
  "settings.seedingProfileRoutingLabel": "Profil seedování pro {{name}}",
  "settings.seedingProfileNotApplicable": "Pouze torrentové indexery",
  "status.indexerSeedingProfileSaving": "Ukládání profilu seedování…",
  "status.indexerSeedingProfileSaved":
    "Profil seedování uložen pro „{{name}}“.",
  "settings.mediaServersSection": "Připojení mediálních serverů",
  "settings.mediaServerCreate": "Uložit mediální server",
  "settings.mediaServerCreateNew": "Připojit nový mediální server",
  "settings.mediaServerUpdate": "Aktualizovat mediální server",
  "settings.mediaServerConfirmDiscardTitle":
    "Zahodit aktuální úpravy mediálního serveru?",
  "settings.mediaServerConfirmDiscardDescription":
    "Aktuální úpravy mediálního serveru budou ztraceny.",
  "settings.mediaServerAuthCapabilities": "Oprávnění",
  "settings.mediaServerAutoAddEnabled":
    "Automaticky přidávat nové ověřené uživatele",
  "settings.mediaServerRefreshOffer":
    "Obnovit knihovnu tohoto serveru, když Scryer importuje, přejmenuje, smaže nebo přesune média",
  "settings.mediaServerRefreshOfferHelp":
    "Přihlásí toto připojení v Oznámeních k: {{events}}. Tam to můžete změnit nebo odebrat.",
  "settings.mediaServerRefreshPluginMissing":
    "Obnovení knihovny po importech vyžaduje oznamovací plugin tohoto serveru, který není nainstalován. Pro instalaci otevřete",
  "settings.mediaServerPathMappings": "Mapování cest",
  "settings.mediaServerPathMappingsHelp":
    "Každé pravidlo se ukládá jako cesta na serveru => cesta ve Scryeru.",
  "settings.mediaServerValidation": "Název a základní URL adresa jsou povinné.",
  "settings.noMediaServersFound":
    "Nebyla nalezena žádná připojení mediálních serverů.",
  "settings.capabilities": "Možnosti",
  "settings.credentials": "Přihlašovací údaje",
  "settings.watchHistory": "Historie sledování",
  "settings.watchHistoryNotRead": "Zatím nenačteno",
  "settings.watchHistoryLastFullRead": "Poslední úplné načtení {{time}}",
  "settings.watchHistoryIncomplete": "Poslední načtení neúplné",
  "settings.watchHistoryIncompleteHelp":
    "Pravidla životního cyklu považují historii sledování za neznámou, dokud není každý zapnutý mediální server načten celý. Důvod: {{reason}}",
  "settings.watchHistorySignalCount":
    "{{count}} zhlédnutých položek z {{accounts}} propojených účtů",
  "settings.watchHistoryDisabled": "Při vypnutí se nenačítá",
  "settings.watchHistoryStale": "Zastaralé",
  "settings.watchHistoryStaleHelp":
    "Pravidla životního cyklu považují historii sledování za neznámou, dokud není každý zapnutý mediální server nedávno načten celý.",
  "settings.watchSyncReason.credentialMissing":
    "Pro toto připojení není uložen žádný klíč API.",
  "settings.watchSyncReason.providerUnsupported":
    "Tento typ mediálního serveru nepodporuje čtení historie sledování.",
  "settings.watchSyncReason.baseUrlInvalid":
    "Základní URL připojení není použitelná adresa.",
  "settings.watchSyncReason.plexServerNotSelected":
    "Pro toto připojení není vybrán žádný server Plex.",
  "settings.watchSyncReason.plexServerUnreachable":
    "Vybraný server Plex není u účtu uveden, nebo neuvádí žádnou adresu, na které je dostupný.",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "Propojený účet Plex má ID, které server nedokáže dohledat.",
  "settings.watchSyncReason.participantIdMissing":
    "Propojený účet nemá ID uživatele mediálního serveru.",
  "settings.watchSyncReason.accessDenied": "Mediální server odmítl přístup.",
  "settings.watchSyncReason.requestRejected":
    "Mediální server požadavek odmítl.",
  "settings.watchSyncReason.requestFailed": "Mediální server nebyl dostupný.",
  "settings.watchSyncReason.responseUnreadable":
    "Mediální server poslal odpověď, kterou Scryer nedokázal přečíst.",
  "settings.watchSyncReason.itemsUnreadable":
    "Některé zhlédnuté položky nešlo přečíst.",
  "settings.watchSyncReason.pagingNotHonoured":
    "Mediální server nevrátil historii sledování po stránkách, jak bylo požadováno.",
  "settings.watchSyncReason.filterNotHonoured":
    "Mediální server na dotaz na zhlédnuté položky vrátil i nezhlédnuté.",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "Některé zhlédnuté filmy nešlo přiřadit k titulu v knihovně.",
  "settings.watchSyncReason.unplacedFavorites":
    "Některá oblíbení nešlo přiřadit k médiím v knihovně, takže oblíbené tohoto účtu se nepočítají jako známé.",
  "settings.watchSyncReason.storeFailed":
    "Scryer nedokázal uložit načtenou historii sledování.",
  "settings.watchSyncReason.sourceUnavailable":
    "Čtení historie sledování není v tomto sestavení dostupné.",
  "settings.apiKeyConfigured": "Klíč API uložen",
  "settings.apiKeyMissing": "Chybí klíč API",
  "settings.plexServerSelected": "Server Plex vybrán",
  "settings.plexServerMissing": "Server Plex není vybrán",
  "settings.discoverPlexServers": "Přihlaste se k Plexu a vyhledejte servery",
  "settings.plexServer": "Server Plex",
  "settings.plexServerDiscoveryEmpty": "Plex nevrátil žádné dostupné servery.",
  "settings.plexServerDiscoveryRequired":
    "Před zapnutím přihlašování přes Plex, propojení nebo automatického přidávání se přihlaste k Plexu a vyberte server.",
  "settings.setupViaApiKey": "Nastavit pomocí klíče API",
  "settings.loginAsAdmin": "Přihlásit se jako správce",
  "settings.clearSavedApiKey": "Vymazat uložený klíč API",
  "settings.adminUsername": "Uživatelské jméno správce",
  "settings.adminPassword": "Heslo správce",
  "settings.downloadClientCreate": "Připojit klienta pro stahování",
  "settings.downloadClientCreateNew": "Připojit klienta pro stahování",
  "settings.downloadClientUpdate": "Aktualizovat klienta pro stahování",
  "settings.downloadClientConfirmDiscardTitle":
    "Zahodit aktuální úpravy klienta pro stahování?",
  "settings.downloadClientConfirmDiscardDescription":
    "Aktuální úpravy klienta pro stahování budou ztraceny.",
  "settings.downloadClientUseSsl": "Použít SSL",
  "settings.downloadClientUrlBase": "Základní cesta URL",
  "settings.downloadClientUrlPreview": "Vypočtená základní URL adresa",
  "settings.downloadClientCategory": "Kategorie",
  "settings.downloadClientRecentPriority": "Priorita nedávné fronty",
  "settings.downloadClientOlderPriority": "Priorita starší fronty",
  "settings.downloadClientPriorityForce": "Vynutit",
  "settings.downloadClientPriorityVeryHigh": "Velmi vysoká",
  "settings.downloadClientPriorityHigh": "Vysoká",
  "settings.downloadClientPriorityNormal": "Normální",
  "settings.downloadClientPriorityLow": "Nízká",
  "settings.downloadClientPriorityVeryLow": "Velmi nízká",
  "settings.downloadClientPriority": "Priorita",
  "settings.downloadClientRemoveCompleted": "Odebrat dokončené",
  "settings.downloadClientRemoveFailed": "Odebrat neúspěšné",
  "settings.downloadClientRemoveFailedTorrentHelp":
    "„Odebrat neúspěšné“ platí pro stahování, která selhala v klientovi. Torrent, jehož import Scryer odmítl, se vždy uklidí jako importovaný: seeduje do svého cíle a pak ho klient odebere.",
  "settings.downloadClientUseSslInfo":
    "Při připojování k tomuto klientovi pro stahování použít SSL/TLS.",
  "settings.downloadClientFilesystemPathMapping":
    "Mapování cesty v souborovém systému (pokročilé)",
  "settings.downloadClientFilesystemPathMappingHelp":
    "Mapování vzdálených cest je potřeba jen zřídka. Použijte je pouze pokud Scryer a tento klient pro stahování vidí stejnou složku stahování na různých cestách v souborovém systému.",
  "settings.downloadClientRemotePathMappings": "Mapování vzdálených cest",
  "settings.downloadClientRemotePathMappingsHelp":
    "Každé pravidlo se ukládá jako VZDÁLENÁ => LOKÁLNÍ.",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "Vzdálená cesta",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "Cesta hlášená klientem pro stahování.",
  "settings.downloadClientRemotePathMappingsLocalLabel": "Lokální cesta",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Cesta, kterou by měl Scryer na tomto počítači používat.",
  "settings.downloadClientRemotePathMappingsAdd": "Přidat mapování",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "Zatím nejsou nastavena žádná mapování cest. Přidejte jedno pouze pokud Scryer nedokáže přečíst cestu hlášenou klientem pro stahování.",
  "settings.downloadClientRemotePathMappingsExampleLabel": "Příklad",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "Pokud je řádek mapování přítomen, je vzdálená cesta povinná.",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "Pokud je řádek mapování přítomen, je lokální cesta povinná.",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "Lokální cesta musí být absolutní.",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "Vzdálená cesta duplikuje jiné mapování u tohoto klienta.",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd podporuje buď klíč API, nebo uživatelské jméno a heslo. U Decypharru to obvykle je host :8282, základní URL /sabnzbd, uživatelské jméno = vaše URL Arr, heslo = váš token Arr.",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "U NzbDav nasměrujte dokončená stahování kompatibilní se SAB na připojenou cestu completed-symlinks, ujistěte se, že Scryer dokáže toto připojení číst lokálně, a pokud NzbDav hlásí jinou viditelnou cestu, přidejte mapování vzdálených cest.",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "U qBittorrentu s Decypharrem použijte jako uživatelské jméno svou URL Arr a jako heslo svůj token Arr. Ve Směrování klientů pro stahování pro danou oblast nastavte odpovídající název Arr, například radarr nebo sonarr.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Import dokončených stahování funguje jen z cest, které dokáže Scryer číst lokálně. U Decypharru a NzbDav Scryer importuje ze složky dokončených symlinků hlášené klientem, takže tuto cestu připojte do Scryeru a pokud se hlášené cesty liší, přidejte mapování vzdálených cest.",
  "settings.downloadClientNamePlaceholder": "Můj klient pro stahování",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "např. api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "Stav",
  "settings.downloadClientLastError": "Chyba",
  "settings.downloadClientLastSeen": "Naposledy viděn {{time}}",
  "settings.downloadClientNoActivity": "Žádná aktivita",
  "settings.downloadClientRoutingScope":
    "Metadata klienta pro stahování pro {{scope}}",
  "settings.downloadClientRoutingGloballyEnabled": "Globálně zapnuto",
  "settings.downloadClientRoutingEnabled": "Zapnuto",
  "settings.noDownloadClientsFound":
    "Nebyli nalezeni žádní klienti pro stahování.",
  "settings.indexerRoutingScope": "Metadata indexeru pro {{scope}}",
  "settings.indexerRoutingCategories": "Kategorie",
  "settings.indexerRoutingGloballyEnabled": "Globálně zapnuto",
  "settings.indexerRoutingEnabled": "Zapnuto",
  "settings.indexerRoutingCategoriesPlaceholder": "Vyberte kategorie",
  "settings.indexerRoutingNoIndexers": "Nebyly nalezeny žádné indexery.",
  "settings.indexerRoutingCustomCategories": "Vlastní kódy",
  "settings.indexerRoutingCustomCategoryPlaceholder":
    "Číselné ID z možností indexeru",
  "settings.indexerRoutingCustomCategoryAdd": "Přidat",
  "settings.indexerRoutingIndexerCategories": "Také na tomto indexeru",
  "settings.indexerCategorySeries": "Seriály",
  "settings.indexerCategoryMovies": "Filmy",
  "settings.indexerCategoryOther": "Ostatní",
  "settings.indexerCategoryForeign": "Zahraniční",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "Sport",
  "settings.indexerCategoryAnime": "Anime",
  "settings.indexerCategoryDocumentary": "Dokument",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "Různé",
  "indexerCategory.labelCategory": "Kategorie",
  "settings.downloadClientValidation": "Název a hostitel jsou povinné.",
  "settings.downloadClientBaseUrlRequired":
    "Jsou vyžadovány platný hostitel a port.",
  "settings.folderTemplateLabel": "Šablona složky",
  "settings.folderTemplatePlaceholder": "Zástupný symbol",
  "settings.folderTemplateRequired": "Šablona složky je povinná.",
  "settings.seasonFolderTemplateLabel": "Šablona složky řady",
  "settings.seasonFolderTemplatePlaceholder": "Řada {season}",
  "settings.seasonFolderTemplateRequired": "Šablona složky řady je povinná.",
  "settings.specialsFolderTemplateLabel": "Šablona složky speciálů",
  "settings.specialsFolderTemplatePlaceholder": "Speciály",
  "settings.specialsFolderTemplateRequired":
    "Šablona složky speciálů je povinná.",
  "settings.seasonFolderTemplateMustContainSeason":
    "Šablona složky řady musí obsahovat {season}.",
  "settings.seasonFolderValidationUnknownToken":
    "Šablony složek řad podporují {season}, title, year a tokeny externích ID. Neplatný token: {{token}}",
  "settings.folderRenameSectionTitle": "Přejmenování složek",
  "settings.folderValidationUnknownToken":
    "Šablony složek podporují {title}, {year} a tokeny externích ID. Neplatný token: {{token}}",
  "settings.folderValidationEmpty": "Šablona složky nesmí být prázdná",
  "settings.folderValidationLeafTitleToken":
    "Poslední složka v šabloně musí obsahovat token titulu nebo externího ID",
  "settings.folderValidationIllegalCharacter":
    "Šablona složky obsahuje nepovolený znak souborového systému: {{character}}",
  "settings.renameTemplateLabel": "Šablona přejmenování",
  "settings.renameTemplateNoExtensionTitle": "Uložit bez {ext}?",
  "settings.renameTemplateNoExtensionDescription":
    "Tato šablona přejmenování neobsahuje token {ext}. Scryer přidá příponu každého souboru na konec názvu.",
  "settings.renameTemplateNoExtensionConfirm": "Přesto uložit",
  "settings.renameTemplatePlaceholder": "Zástupný symbol",
  "settings.renameTemplateRequired": "Šablona přejmenování je povinná.",
  "settings.renameCollisionPolicyLabel": "Zásada kolizí",
  "settings.renameCollisionPolicySkip": "Přeskočit",
  "settings.renameCollisionPolicyError": "Chyba",
  "settings.renameCollisionPolicyReplaceIfBetter": "Nahradit, pokud je lepší",
  "settings.renameMissingMetadataPolicyLabel": "Zásada chybějících metadat",
  "settings.renameMissingMetadataPolicyFallbackTitle":
    "Použít jako náhradu název",
  "settings.renameMissingMetadataPolicySkip": "Přeskočit",
  "settings.renameSectionTitle": "Přejmenování souborů",
  "settings.renameReferenceTitle": "Reference",
  "settings.renameReferenceTokens": "Tokeny",
  "settings.renameReferenceFunctions": "Funkce",
  "settings.renameReferenceFiles": "Soubory",
  "settings.renameReferenceFolders": "Složky",
  "settings.renameLiteralBracesLabel": "Doslovné složené závorky",
  "settings.renameFunctionTruncateTitle": "Délka",
  "settings.renameFunctionOptionalGroupTitle": "Volitelná skupina",
  "settings.renameOptionalGroupDescription":
    "Skupinu vykreslit pouze pokud má její řídicí token hodnotu. Volitelné skupiny nelze vnořovat.",
  "settings.renameFunctionWhitespaceTitle": "Mezery",
  "settings.renameFunctionWhitespaceDescription":
    "K výběru oddělovače pro text tokenu použijte jeden filtr mezer.",
  "settings.renameFunctionPaddingTitle": "Doplnění čísel",
  "settings.renameFunctionChainTitle": "Řetězení",
  "settings.renameFunctionBracesTitle": "Složené závorky",
  "settings.renameTruncateFilterLabel": "Omezit token na prvních N znaků.",
  "settings.renameNumberPaddingLabel": "Doplnit číselné tokeny na N číslic.",
  "settings.renameSpaceUnderscoreFilterLabel": "Nahradit mezery podtržítky.",
  "settings.renameSpaceDotFilterLabel": "Nahradit mezery tečkami.",
  "settings.renameSpaceDashFilterLabel": "Nahradit mezery pomlčkami.",
  "settings.renameSpaceRemoveFilterLabel": "Odebrat mezery z hodnoty tokenu.",
  "settings.renameFilterChainLabel": "Spustit filtry zleva doprava.",
  "settings.renameTokenTitle": "Název titulu",
  "settings.renameTokenYear": "Rok vydání",
  "settings.renameTokenTitleWithYear":
    "Název titulu následovaný rokem, přidaným pouze pokud jím název ještě nekončí",
  "settings.renameTokenTitleWithoutYear":
    "Název titulu s odstraněným rokem na konci",
  "settings.renameTokenTitleWithArticle":
    "Titul s úvodním členem přesunutým na konec podle jazyka jeho metadat",
  "settings.renameTokenTitleFirstCharacter":
    "První písmeno nebo číslice po jazykově citlivém řazení členů; zachovává nelatinské znaky a jinak použije _",
  "rename.namingLanguage": "Jazyk pojmenování: {{language}}",
  "rename.organizingFolderChanges":
    "Titulů měnících organizační složku: {{count}}",
  "settings.renameTokenQuality": "Kvalita (např. 1080p)",
  "settings.renameTokenEdition": "Edice (např. Director's Cut)",
  "settings.renameTokenImdbId": "IMDb ID",
  "settings.renameTokenTmdbId": "TMDb ID",
  "settings.renameTokenTvdbId": "TVDb ID",
  "settings.renameTokenAnidbId": "AniDB ID",
  "settings.renameTokenMalId": "MAL ID",
  "settings.renameTokenAnilistId": "AniList ID",
  "settings.renameTokenSource": "Zdroj (např. BluRay, WEB-DL)",
  "settings.renameTokenDynamicRange":
    "Dynamický rozsah (např. HDR10, DV, HDR10+)",
  "settings.renameTokenRevision": "Revize vydání (Proper/REPACK)",
  "settings.renameTokenIs3d": "Označení 3D",
  "settings.renameTokenVideoCodec": "Video kodek (např. x265)",
  "settings.renameTokenAudioCodec": "Zvukový kodek (např. DTS)",
  "settings.renameTokenAudioChannels": "Zvukové kanály (např. 5.1)",
  "settings.renameTokenAudioLanguages": "Jazyky zvukových stop (např. JPN+ENG)",
  "settings.renameTokenVideoBitDepth": "Bitová hloubka videa (např. 10)",
  "settings.renameTokenSeason": "Číslo řady",
  "settings.renameTokenSeasonOrder": "Pořadí řady (narativní pozice)",
  "settings.renameTokenSeasonName": "Název řady podle komunitního číslování",
  "settings.renameTokenEpisode": "Číslo epizody",
  "settings.renameTokenAbsoluteEpisode": "Absolutní číslo epizody",
  "settings.renameTokenEpisodeTitle": "Název epizody",
  "settings.renameTokenGroup": "Vydávající skupina",
  "settings.renameTokenExt": "Přípona souboru",
  "settings.renameValidationUnmatchedOpen": "Nepárová otevírací závorka '{'",
  "settings.renameValidationUnmatchedClose": "Nepárová zavírací závorka '}'",
  "settings.renameValidationUnknownToken": "Neznámý token: {{token}}",
  "settings.renameValidationInvalidPadding":
    "Doplnění čísel musí být celé číslo ASCII od 0 do 240: {{padding}}",
  "settings.renameValidationInvalidFilter": "Neplatný filtr tokenu: {{filter}}",
  "settings.renameValidationEmpty": "Šablona přejmenování nesmí být prázdná",
  "settings.renameValidationInvalidOptionalGroup": "Neplatná volitelná skupina",
  "settings.renameValidationNestedOptionalGroup":
    "Volitelné skupiny nelze vnořovat",
  "settings.renameValidationUnsupportedOptionalFallback":
    "Volitelné skupiny nepodporují náhradní větve",
  "settings.mediaSettingsSaved": "Nastavení médií uloženo.",
  "rename.previewButton": "Náhled přejmenování",
  "rename.previewing": "Vytváření náhledu…",
  "rename.applyButton": "Použít přejmenování",
  "rename.applying": "Používání…",
  "rename.currentPath": "Aktuální",
  "rename.proposedPath": "Navrhované",
  "rename.planSummary":
    "Položek: {{total}}, k přejmenování: {{renamable}}, beze změny: {{noop}}, konfliktů: {{conflicts}}, chyb: {{errors}}",
  "rename.noRenamableFiles": "Žádné soubory nevyžadují přejmenování.",
  "rename.blockedFiles":
    "Souborů, které nelze přejmenovat: {{count}}. Kvůli nim nelze přejmenovat tento titul.",
  "rename.sampleNote":
    "Zobrazeno prvních {{shown}} z {{renamable}} souborů k přejmenování.",
  "settings.sectionTitle": "Nastavení • {{section}}",
  "settings.generalText": "Obecná nastavení aplikace.",
  "settings.generalPlaceholder": "Nastavte jazyk a další globální předvolby.",
  "settings.dateTimeFormatLabel": "Formát data a času",
  "settings.dateTimeFormatLocale": "Výchozí dle oblasti",
  "settings.dateTimeFormatIso24h": "RRRR-MM-DD, 24hodinový čas",
  "settings.dateTimeFormatHelp":
    "Určuje, jak jsou v rozhraní zobrazována data a časy.",
  "settings.historyRetentionTitle": "Uchovávání historie",
  "settings.historyRetentionHelp":
    "Toto zachovává uživatelsky viditelnou historii a auditní stopu Scryeru. Změny se projeví při příštím běhu údržby.",
  "settings.historyRetentionExternalHelp":
    "Provozní úklid dočasných dat získávání stále probíhá a toto nijak neovlivňuje historii uchovávanou SABnzbdem, NZBGetem nebo Weaverem.",
  "settings.featuresHeader": "Funkce",
  "settings.apiExplorerLabel": "Zapnout API Explorer",
  "settings.apiExplorerHelp":
    "Přidá GraphiQL do navigační položky API uživatelům s oprávněním Správa systémových nastavení. Požadavky se spouští s oprávněními klíče API nebo knihovny OAuth.",
  "apiExplorer.accessMode": "Přístup jako",
  "apiExplorer.renameTab": "Přejmenovat kartu",
  "apiExplorer.tabName": "Název karty",
  "apiExplorer.apiKey": "Klíč API",
  "apiExplorer.oauth": "Aplikace OAuth",
  "apiExplorer.apiKeyHelp":
    "Vaše oprávnění aplikace a knihovny bez interaktivního přístupu k účtu. Předplatné není dostupné.",
  "apiExplorer.oauthHelp":
    "Pouze vaše oprávnění knihovny. Nastavení aplikace a operace s účtem nejsou dostupné.",
  "apiExplorer.sessionHelp":
    "Použije vaši aktuální relaci. Není potřeba žádné nastavení přihlašovacích údajů ani klienta.",
  "settings.experimentalFeaturesLabel": "Zapnout experimentální funkce",
  "settings.experimentalFeaturesHelp":
    "Experimentální funkce se mohou kdykoliv změnit bez upozornění. Snažíme se zachovat kompatibilitu s předchozími změnami, ale nemůžeme ji zaručit.",
  "settings.personalizedDiscoveryLabel": "Personalizované objevování",
  "settings.personalizedDiscoveryHelp":
    "Odesílá přehled vaší knihovny do brány metadat, aby mohlo Objevování doporučovat tituly podle toho, co vlastníte. Vypněte, aby Objevování zůstalo jen u veřejných zdrojů.",
  "settings.disabledFacetsLabel": "Typy médií",
  "settings.disabledFacetsHelp":
    "Vypne typ média pro všechny. Zmizí z navigace, objevování, hledání a výběrů a jeho hledání, skenování a obnovy se zastaví. Tituly, které už máte, zůstanou dostupné.",
  "settings.disabledFacetsLastEnabled":
    "Alespoň jeden typ média musí zůstat zapnutý.",
  "settings.thediscdbLookupLabel":
    "Zeptat se TheDiscDB, který titul na Blu-ray je film",
  "settings.thediscdbLookupHelp":
    "Když je automatický import složka disku Blu-ray, Scryer odešle otisk vytvořený z velikostí videosouborů disku službě třetí strany TheDiscDB, aby zjistil, který titul je film. Nic dalšího o vaší knihovně ani o disku se neodesílá.",
  "settings.srrdbFilenameRecoveryLabel":
    "Obnovit zamaskované názvy souborů ze srrdb.com",
  "settings.srrdbFilenameRecoveryHelp":
    "Když automatický import ze SABnzbd nebo NZBGet obsahuje video soubory se zamaskovanými názvy, Scryer odešle kontrolní součet CRC-32 a velikost každého souboru na srrdb.com, službu třetí strany, aby vyhledala původní název souboru. Nic jiného o vaší knihovně ani o souboru se neodesílá. Soubory na disku se nikdy nepřejmenovávají.",
  "discovery.personalizedDisabled":
    "Personalizované objevování je pro tuto instanci vypnuto.",
  "discovery.browseBy.action": "Akční",
  "discovery.browseBy.adventure": "Dobrodružné",
  "discovery.browseBy.comedy": "Komedie",
  "discovery.browseBy.crime": "Krimi",
  "discovery.browseBy.documentary": "Dokumenty",
  "discovery.browseBy.drama": "Drama",
  "discovery.browseBy.family": "Rodinné",
  "discovery.browseBy.fantasy": "Fantasy",
  "discovery.browseBy.history": "Historické",
  "discovery.browseBy.horror": "Horory",
  "discovery.browseBy.mystery": "Mysteriózní",
  "discovery.browseBy.romance": "Romantické",
  "discovery.browseBy.science-fiction": "Sci-fi",
  "discovery.browseBy.thriller": "Thrillery",
  "discovery.browseBy.war": "Válečné",
  "discovery.browseBy.western": "Westerny",
  "discovery.browseBy.sports": "Sportovní",
  "discovery.browseBy.supernatural": "Nadpřirozené",
  "discovery.browseBy.coming-of-age": "Dospívání",
  "discovery.browseBy.found-family": "Nalezená rodina",
  "discovery.browseBy.revenge": "Pomsta",
  "discovery.browseBy.heist": "Loupeže",
  "discovery.browseBy.time-travel": "Cestování časem",
  "discovery.browseBy.dystopia": "Dystopie",
  "discovery.browseBy.cyberpunk": "Kyberpunk",
  "discovery.browseBy.superhero": "Superhrdinové",
  "discovery.browseBy.vampire": "Upíři",
  "discovery.browseBy.zombie": "Zombie",
  "discovery.browseBy.survival": "Přežití",
  "discovery.browseBy.space": "Vesmír",
  "discovery.browseBy.detective": "Detektivky",
  "discovery.browseBy.organized-crime": "Organizovaný zločin",
  "discovery.browseBy.period-drama": "Dobová dramata",
  "discovery.browseBy.psychological": "Psychologické",
  "discovery.browseBy.mythology": "Mytologie",
  "discovery.browseBy.isekai": "Isekai",
  "discovery.browseBy.mecha": "Mecha",
  "discovery.browseBy.martial-arts": "Bojová umění",
  "discovery.browseBy.music": "Hudba",
  "discovery.browseBy.workplace": "Pracoviště",
  "discovery.browseBy.medical": "Lékařské",
  "discovery.browseBy.military": "Vojenské",
  "discovery.browseBy.spy": "Špionáž",
  "discovery.browseBy.royal-politics": "Královské intriky",
  "discovery.browseBy.first-love": "První láska",
  "discovery.browseBy.forbidden-love": "Zakázaná láska",
  "discovery.browseBy.lgbtq": "LGBTQ+",
  "discovery.browseBy.samurai": "Samurajové",
  "discovery.browseBy.magical-girl": "Kouzelné dívky",
  "discovery.browseBy.genreHeading": "Procházet podle žánru",
  "discovery.browseBy.themeHeading": "Procházet podle tématu",
  "discovery.browseBy.titleCount": "Titulů: {{count}}",
  "discovery.railScroll.right": "{{heading}}: posunout doprava",
  "discovery.railScroll.left": "{{heading}}: posunout doleva",
  "discovery.section.seeAll": "Zobrazit vše",
  "discovery.section.seeAllLabel": "Zobrazit vše: {{section}}",
  "discovery.section.backToDiscovery": "Zpět na objevování",
  "discovery.section.titleCount": "Titulů: {{count}}",
  "discovery.section.sortLabel": "Řadit podle",
  "discovery.section.sort.relevance": "Relevance",
  "discovery.section.sort.popularity": "Popularita",
  "discovery.section.sort.rating": "Hodnocení",
  "discovery.section.sort.releaseDate": "Datum vydání",
  "discovery.section.sort.title": "Název",
  "discovery.section.hideOwned": "Skrýt vlastněné",
  "discovery.section.hideRequested": "Skrýt požadované",
  "discovery.section.empty": "Těmto filtrům neodpovídají žádné tituly.",
  "discovery.section.loadMore": "Načíst další",
  "discovery.section.preferenceSaveFailed":
    "Předvolbu mřížky se nepodařilo uložit.",
  "discovery.rail.becauseYouLike.action": "Protože máte rádi akci",
  "discovery.rail.becauseYouLike.adventure": "Protože máte rádi dobrodružství",
  "discovery.rail.becauseYouLike.comedy": "Protože máte rádi komedie",
  "discovery.rail.becauseYouLike.crime": "Protože máte rádi krimi",
  "discovery.rail.becauseYouLike.documentary": "Protože máte rádi dokumenty",
  "discovery.rail.becauseYouLike.drama": "Protože máte rádi dramata",
  "discovery.rail.becauseYouLike.family": "Protože máte rádi rodinnou zábavu",
  "discovery.rail.becauseYouLike.fantasy": "Protože máte rádi fantasy",
  "discovery.rail.becauseYouLike.history": "Protože máte rádi historii",
  "discovery.rail.becauseYouLike.horror": "Protože máte rádi horory",
  "discovery.rail.becauseYouLike.mystery": "Protože máte rádi záhady",
  "discovery.rail.becauseYouLike.romance": "Protože máte rádi romantiku",
  "discovery.rail.becauseYouLike.science-fiction": "Protože máte rádi sci-fi",
  "discovery.rail.becauseYouLike.thriller": "Protože máte rádi thrillery",
  "discovery.rail.becauseYouLike.war": "Protože máte rádi válečné příběhy",
  "discovery.rail.becauseYouLike.western": "Protože máte rádi westerny",
  "discovery.rail.becauseYouLike.sports": "Protože máte rádi sportovní příběhy",
  "discovery.rail.becauseYouLike.supernatural":
    "Protože máte rádi nadpřirozeno",
  "discovery.rail.becauseYouLike.coming-of-age":
    "Protože máte rádi příběhy o dospívání",
  "discovery.rail.becauseYouLike.found-family":
    "Protože máte rádi nalezené rodiny",
  "discovery.rail.becauseYouLike.revenge": "Protože máte rádi příběhy o pomstě",
  "discovery.rail.becauseYouLike.heist": "Protože máte rádi loupeže",
  "discovery.rail.becauseYouLike.time-travel":
    "Protože máte rádi cestování časem",
  "discovery.rail.becauseYouLike.dystopia": "Protože máte rádi dystopie",
  "discovery.rail.becauseYouLike.cyberpunk": "Protože máte rádi kyberpunk",
  "discovery.rail.becauseYouLike.superhero": "Protože máte rádi superhrdiny",
  "discovery.rail.becauseYouLike.vampire": "Protože máte rádi upíry",
  "discovery.rail.becauseYouLike.zombie": "Protože máte rádi zombie",
  "discovery.rail.becauseYouLike.survival":
    "Protože máte rádi příběhy o přežití",
  "discovery.rail.becauseYouLike.space":
    "Protože máte rádi vesmírná dobrodružství",
  "discovery.rail.becauseYouLike.detective": "Protože máte rádi detektivky",
  "discovery.rail.becauseYouLike.organized-crime":
    "Protože máte rádi organizovaný zločin",
  "discovery.rail.becauseYouLike.period-drama":
    "Protože máte rádi dobová dramata",
  "discovery.rail.becauseYouLike.psychological":
    "Protože máte rádi psychologické příběhy",
  "discovery.rail.becauseYouLike.mythology": "Protože máte rádi mytologii",
  "discovery.rail.becauseYouLike.isekai": "Protože máte rádi isekai",
  "discovery.rail.becauseYouLike.mecha": "Protože máte rádi mecha",
  "discovery.rail.becauseYouLike.martial-arts":
    "Protože máte rádi bojová umění",
  "discovery.rail.becauseYouLike.music": "Protože máte rádi hudební příběhy",
  "discovery.rail.becauseYouLike.workplace":
    "Protože máte rádi příběhy z pracovního prostředí",
  "discovery.rail.becauseYouLike.medical": "Protože máte rádi lékařská dramata",
  "discovery.rail.becauseYouLike.military":
    "Protože máte rádi vojenské příběhy",
  "discovery.rail.becauseYouLike.spy": "Protože máte rádi špionážní příběhy",
  "discovery.rail.becauseYouLike.royal-politics":
    "Protože máte rádi královské intriky",
  "discovery.rail.becauseYouLike.first-love":
    "Protože máte rádi příběhy o první lásce",
  "discovery.rail.becauseYouLike.forbidden-love":
    "Protože máte rádi zakázanou lásku",
  "discovery.rail.becauseYouLike.lgbtq": "Protože máte rádi LGBTQ+ příběhy",
  "discovery.rail.becauseYouLike.samurai": "Protože máte rádi samuraje",
  "discovery.rail.becauseYouLike.magical-girl":
    "Protože máte rádi kouzelné dívky",
  "settings.keepHistoryForever": "Uchovávat historii navždy",
  "settings.historyRetentionDaysHeader": "Uchovávat historii po dobu",
  "settings.historyRetentionDaysSuffix": "dní",
  "settings.securitySessionDurationSuffix": "dní",
  "settings.generalSaved": "Obecná nastavení uložena.",
  "settings.verificationDepthHelp":
    "Jak důkladně Scryer ověří zkopírovaný soubor, než se dotkne zdroje.",
  "settings.verificationDepthLabel": "Hloubka ověření",
  "settings.verificationDepthFull": "Plné zpětné čtení",
  "settings.verificationDepthFullHelp":
    "Kopii celou zpětně přečte a porovná ji s kontrolním součtem streamovaným během kopírování.",
  "settings.verificationDepthQuick": "Rychlá kontrola (výchozí)",
  "settings.verificationDepthQuickHelp":
    "Porovná velikost souboru a vzorek obsahu ze začátku a konce. Rychlejší, ale slabší záruka.",
  "settings.verificationDepthSaved": "Hloubka ověření uložena.",
  "settings.uiSaved": "Nastavení zobrazení uložena.",
  "settings.historyRetentionValidation":
    "Počet dní uchovávání historie musí být alespoň 1, pokud historie není uchovávána navždy.",
  "settings.imageCacheTitle": "Mezipaměť obrázků",
  "settings.imageCacheMaxSizeLabel": "Velikost mezipaměti obrázků",
  "settings.imageCacheMbSuffix": "MiB",
  "settings.imageCacheEnvOverride":
    "SCRYER_IMAGE_CACHE_MAX_BYTES je aktivní. Platí jeho hodnota; uložený limit se použije po odstranění přepsání z prostředí.",
  "settings.imageCacheMaxSizeValidation":
    "Maximální velikost mezipaměti obrázků musí být alespoň 1 MiB.",
  "settings.clearImageCache": "Vymazat mezipaměť obrázků",
  "settings.clearingImageCache": "Mazání mezipaměti obrázků…",
  "settings.imageCacheClearQueued":
    "Reset mezipaměti obrázků zařazen do fronty.",
  "settings.pluginHttpTrustTitle": "Důvěryhodné certifikáty HTTPS pro pluginy",
  "settings.pluginHttpTrustAdvancedLabel": "Pokročilá funkce",
  "settings.pluginHttpTrustStoredCount": "Uloženo: {{count}}",
  "settings.pluginHttpTrustDescription":
    "Rozšiřte odchozí důvěru HTTPS pro pluginy WASM o další soukromé nebo vlastní certifikační autority.",
  "settings.pluginHttpTrustWarningTitle":
    "Použijte pouze pokud důvěřujete certifikační autoritě",
  "settings.pluginHttpTrustWarningBody":
    "Tyto certifikáty rozšiřují důvěru HTTPS pro odchozí požadavky pluginů. Nahrávejte pouze soubory certifikačních autorit, které kontrolujete nebo jim výslovně důvěřujete.",
  "settings.pluginHttpTrustUploadButton": "Nahrát důvěryhodné certifikáty",
  "settings.pluginHttpTrustClearButton": "Vymazat vše",
  "settings.pluginHttpTrustEmpty":
    "Nebyly nahrány žádné další důvěryhodné certifikáty.",
  "settings.pluginHttpTrustEntryLabel": "Důvěryhodný certifikát",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "Nahraný soubor neobsahoval blok certifikátu PEM ani certifikát DER.",
  "settings.pluginHttpTrustUploadTrailingText":
    "Nahraný soubor PEM obsahoval neočekávaný text mimo certifikát.",
  "settings.pluginHttpTrustUploadInvalidCertificate":
    "Nahraný certifikát se nepodařilo zpracovat.",
  "settings.pluginHttpTrustUploadReadError":
    "Nahraný soubor certifikátu se nepodařilo zpracovat.",
  "settings.languageChangeTitle": "Změnit jazyk",
  "settings.languageChangeWarning":
    "Změna na {{language}} znovu stáhne metadata pro všechny tituly ve vaší knihovně (názvy, popisy, řadicí názvy) v novém jazyce. Rozhraní se změní okamžitě, ale změna veškerého obsahu v daném jazyce může trvat až 24 hodin.",
  "settings.languageChangeConfirm": "Změnit jazyk",
  "settings.metadataRehydrationStarted":
    "Obnovení metadat zahájeno. Tituly se budou aktualizovat na pozadí.",
  "settings.metadataLanguageMismatch":
    "Názvy a popisy se stahují v jazyce: {{current}}.",
  "settings.metadataLanguageApply": "Použít pro metadata: {{language}}",
  "theme.label": "Motiv",
  "theme.light": "Světlý",
  "theme.dark": "Tmavý",
  "theme.system": "Systémový",
  "search.globalPlaceholder": "Hledat filmy, seriály, anime, akce a nastavení…",
  "search.globalPlaceholderNoLibrary":
    "Hledat filmy, seriály, anime, akce a nastavení…",
  "search.overlayPlaceholder":
    "Hledat ve vašich knihovnách, akcích, nastavení a všude jinde…",
  "search.overlayPlaceholderNoLibrary":
    "Hledat filmy, seriály, anime, akce a nastavení…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "Globální vyhledávání",
  "search.subtitle":
    "Hledat filmy, seriály, anime, vaši knihovnu, akce a nastavení.",
  "search.subtitleNoLibrary": "Hledat filmy, seriály, anime, akce a nastavení.",
  "search.subtitleWithQuery": "Výsledky pro „{{query}}“",
  "search.statusLoading": "Vyhledávání „{{query}}“…",
  "search.statusResultOne": "1 výsledek pro „{{query}}“",
  "search.statusResultOther": "Výsledků pro „{{query}}“: {{count}}",
  "search.statusNoResults": "Žádné shody pro „{{query}}“",
  "search.tabAll": "Vše",
  "search.tabLibrary": "V knihovně",
  "search.inLibrary": "V knihovně",
  "search.actionsAndSettings": "Akce a nastavení",
  "search.alreadyInCollection": "již ve vaší sbírce",
  "search.resultCountOne": "1 výsledek",
  "search.resultCountOther": "Výsledků: {{count}}",
  "search.monitored": "Sledováno",
  "search.unmonitored": "Nesledováno",
  "search.view": "Zobrazit",
  "search.viewAll": "Zobrazit vše",
  "search.add": "Přidat",
  "search.addToAnotherLibrary": "Přidat do jiné knihovny",
  "search.requestForAnotherLibrary": "Požádat pro jinou knihovnu",
  "search.chooseLibraryToView":
    "Vyberte knihovnu, ve které chcete zobrazit {{name}}",
  "search.footerTip":
    "Nemůžete to najít? Zkuste jiný výraz nebo zkontrolujte své indexery.",
  "search.searchTips": "Tipy pro vyhledávání",
  "search.tipTitles":
    "Hledejte podle názvu filmu, seriálu nebo anime, názvu katalogu, akce nebo nastavení.",
  "search.tipTitlesNoLibrary":
    "Hledejte podle názvu filmu, seriálu nebo anime, akce nebo nastavení.",
  "search.tipTabs":
    "Pomocí karet zúžíte výsledky na vaši knihovnu nebo jeden typ katalogu.",
  "search.tipTabsNoLibrary":
    "Pomocí karet zúžíte výsledky na jeden typ katalogu.",
  "search.tipIndexers":
    "Před kontrolou indexerů na tituly, které nejsou ve výsledcích metadat, použijte širší výraz.",
  "search.noMatchesFor": "Žádné shody pro „{{query}}“",
  "search.emptyHint":
    "Zkuste jiný film, seriál, název anime, katalogu, akci nebo nastavení.",
  "search.emptyHintNoLibrary":
    "Zkuste jiný film, seriál, anime, akci nebo nastavení.",
  "search.minimumQueryTitle": "Pokračujte v psaní",
  "search.minimumQueryHint":
    "Pro vyhledávání ve vaší knihovně a metadatech zadejte alespoň 2 znaky.",
  "search.minimumQueryHintNoLibrary":
    "Pro vyhledávání v metadatech zadejte alespoň 2 znaky.",
  "search.noCatalogMatches": "Zatím žádné shody ve spravovaném katalogu.",
  "search.noMetadataMatches": "V této sekci zatím žádné shody v metadatech.",
  "search.alreadyCataloged": "Již v katalogu",
  "search.cataloged": "V katalogu",
  "search.unavailable": "Nedostupné",
  "search.configureAdd": "Nastavit možnosti přidání",
  "search.addConfigLibrary": "Knihovna",
  "search.addConfigQualityProfile": "Profil kvality",
  "search.addConfigInheritLibrary": "Zdědit od knihovny",
  "search.addConfigRootFolder": "Kořenová složka",
  "search.addConfigSeasonFolder": "Složka řady",
  "search.addConfigMinAvailabilityNoReleaseDate":
    "Datum vydání zatím není známo. Automatické vyhledávání počká, dokud nebude známo.",
  "search.addConfigMonitorType": "Typ sledování",
  "search.addConfigNoQualityProfiles":
    "Nejsou nastaveny žádné profily kvality.",
  "search.seasonFolder.enabled": "Zapnuto",
  "search.seasonFolder.disabled": "Vypnuto",
  "search.monitorType.monitored": "Sledováno",
  "search.monitorType.unmonitored": "Nesledováno",
  "search.monitorType.futureEpisodes": "Budoucí epizody",
  "search.monitorType.missingAndFutureEpisodes": "Chybějící a budoucí epizody",
  "search.monitorType.allEpisodes": "Všechny epizody",
  "search.monitorType.firstSeason": "První řada",
  "search.monitorType.pilot": "Pilotní epizoda",
  "search.monitorType.allSeasonPilots": "První epizoda každé řady",
  "search.monitorType.none": "Žádné",
  "search.monitorType.advanced": "Pokročilé",
  "monitorSelection.seasons": "Řady",
  "monitorSelection.seriesMovies": "Filmy ze seriálu",
  "monitorSelection.specials": "Speciály",
  "monitorSelection.season": "Řada {{number}}",
  "monitorSelection.seasonNamed": "Řada {{number}}: {{name}}",
  "monitorSelection.selectAll": "Vybrat vše",
  "monitorSelection.clear": "Vymazat",
  "monitorSelection.retry": "Zkusit znovu",
  "monitorSelection.loading": "Načítání řad…",
  "monitorSelection.loadFailed": "Řady pro tento titul se nepodařilo načíst.",
  "monitorSelection.noSeasons": "Pro tento titul nebyly vráceny žádné řady.",
  "monitorSelection.unavailable":
    "Pokročilé sledování vyžaduje shodu v TVDB, kterou tento výsledek nemá.",
  "monitorSelection.emptyHint":
    "Vyberte alespoň jednu řadu nebo film ze seriálu.",
  "monitorSelection.summaryPrefix": "Požadováno: {{selection}}",
  "monitorSelection.summaryMovies": "Filmy: {{movies}}",
  "search.adding": "Přidávání…",
  "search.request": "Požádat",
  "search.requesting": "Odesílání žádosti…",
  "search.facetMovie": "Film",
  "search.facetSeries": "Seriál",
  "search.facetAnime": "Anime",
  "search.metadataSearch": "Vyhledávání metadat",
  "toast.catalogAdded": "Přidáno do katalogu",
  "toast.catalogAddedAutoSearch": "Automatické vyhledávání zařazeno do fronty.",
  "toast.releaseGrabbed": "Vydání zařazeno ke stažení",
  "toast.titleImported": "Titul importován",
  "toast.viewInCatalog": "Zobrazit v katalogu",
  "toast.viewInActivity": "Zobrazit v aktivitě",
  "label.back": "Zpět",
  "label.close": "Zavřít",
  "label.copy": "Kopírovat",
  "label.copied": "Zkopírováno",
  "label.dismiss": "Zavřít",
  "pwa.offline": "Jste offline. Některé funkce nemusí být dostupné.",
  "pwa.installApp": "Nainstalovat Scryer",
  "pwa.iosInstallHint":
    "Klepněte na tlačítko sdílení a vyberte „Přidat na plochu“ pro instalaci.",
  "smgUpgrade.deprecatedTitle": "Doporučujeme aktualizovat Scryer",
  "smgUpgrade.deprecatedBody":
    "Podpora této verze Scryeru se blíží konci. Pro další používání Scryeru brzy aktualizujte.",
  "smgUpgrade.blockedTitle": "Je vyžadována aktualizace Scryeru",
  "smgUpgrade.blockedBody":
    "Tato verze Scryeru již není podporována. Pro další používání Scryeru aktualizujte nyní.",
  "smgUpgrade.minimumVersion": "Minimální podporovaná verze: {{version}}",
  "smgUpgrade.deadline": "Konec podpory: {{date}}",
  "smgUpdate.title": "Je k dispozici aktualizace Scryeru",
  "smgUpdate.body": "Používáte {{current}}. Nejnovější verze je {{latest}}.",
  "smgUpdate.releaseNotes": "Poznámky k vydání",
  "title.addAndQueue": "Přidat titul a zařadit do fronty",
  "title.addToCatalog": "Přidat do katalogu",
  "title.name": "Název titulu",
  "title.namePlaceholder": "Hledat v TVDB podle názvu",
  "title.facet": "Oblast",
  "title.manageMovies": "Spravovat filmy",
  "title.manageSeries": "Spravovat seriály",
  "title.manageAnime": "Spravovat anime",
  "title.monitored": "Sledováno",
  "title.unmonitored": "Nesledováno",
  "title.ended": "Ukončeno",
  "title.continuing": "Pokračuje",
  "title.upcoming": "Připravuje se",
  "title.backToFacet": "Zpět na {{facet}}",
  "title.notFound": "Titul nenalezen.",
  "title.noPoster": "Žádný plakát",
  "title.addedAt": "Přidáno {{date}}",
  "title.monitorAction": "Sledovat",
  "title.unmonitorAction": "Přestat sledovat",
  "title.renameAction": "Přejmenovat",
  "title.moveAction": "Přesunout",
  "title.filterPlaceholder": "Filtrovat spravované tituly",
  "title.loading": "Žádná data nenačtena",
  "title.noManaged": "Pro tuto sekci nebyly nalezeny žádné tituly.",
  "title.statusTemplate": "Načteno titulů: {{count}}.",
  "title.contextPanelTitle": "Podrobnosti titulu",
  "title.contextTitleList": "Seznam titulů",
  "title.contextListDisclosure": "Seznam",
  "title.showTitleList": "Zobrazit seznam",
  "title.sortBy": "Řadit podle",
  "title.sortAscending": "Vzestupně",
  "title.sortDescending": "Sestupně",
  "title.sameFilmAsSeriesMovie": "Sledováno také jako film seriálu {{titles}}.",
  "title.sameFilmAsMovieTitle": "Sledováno také jako film: {{titles}}.",
  "title.sameFilmBeforeAdd": "Již sledováno jako film seriálu {{titles}}.",
  "title.sameFilmMarker": "Sledováno také jako film",
  "title.hideTitleList": "Skrýt seznam",
  "title.contextForYouTitle": "Objevovat",
  "title.contextForYouTop": "Nejlepší",
  "title.contextPopular": "Populární",
  "title.contextForYouTopMoviesThisWeek": "Nejlepší filmy tohoto týdne",
  "title.contextForYouTopSeriesThisWeek": "Nejlepší seriály tohoto týdne",
  "title.contextForYouTopAnimeThisWeek": "Nejlepší anime tohoto týdne",
  "title.contextForYouGenre": "Protože máte rádi {{genre}}",
  "title.contextForYouTag": "Protože máte rádi {{tag}}",
  "title.contextForYouAcclaimed": "Oceňováno - není ve vaší knihovně",
  "title.contextForYouCompleteCollection": "Dokončit sbírku",
  "title.contextForYouReasonTop": "Silná shoda s knihovnou",
  "title.contextForYouReasonWeekly": "Týdenní signál z knihovny",
  "title.contextForYouReasonGenre": "Odpovídá vaší oblibě žánru {{genre}}",
  "title.contextForYouReasonTag": "Odpovídá vaší oblibě štítku {{tag}}",
  "title.contextForYouReasonAcclaimed":
    "Vysoce hodnoceno a není ve vaší knihovně",
  "title.contextForYouReasonCollection": "Součást sbírky, kterou vlastníte",
  "title.contextForYouEmptyTitle": "Zatím žádná doporučení",
  "title.contextForYouEmptyBody":
    "Přidejte nebo prohledejte tituly, aby se toto zobrazení knihovny naplnilo.",
  "title.topBilledCast": "Hlavní obsazení",
  "title.dubCast": "Obsazení dabingu",
  "title.dubCastLanguage": "Jazyk",
  "title.contextMoreLikeThis": "Další podobné",
  "title.contextBlockedReleases": "Blokovaná vydání",
  "title.clearBlockedRelease": "Odebrat {{releaseName}} z blokovacího seznamu",
  "title.clearBlockedReleaseHint":
    "Odebrat toto vydání z blokovacího seznamu, aby mohlo být znovu staženo",
  "title.markedBadFile": "Označeno jako vadné",
  "title.badFileEntry": "Vadný soubor ({{size}})",
  "title.unmarkBadFile": "Zrušit označení vadného souboru {{releaseName}}",
  "title.unmarkBadFileAction": "Zrušit označení vadného",
  "title.unmarkBadFileHint":
    "Zrušte označení tohoto souboru, aby bylo možné stejný obsah znovu importovat.",
  "title.contextAdded": "Přidáno",
  "title.columns": "Sloupce",
  "title.toggleColumns": "Přepnout sloupce",
  "title.table.groupCore": "Základní",
  "title.table.groupRatings": "Hodnocení",
  "title.table.groupMedia": "Média",
  "title.table.groupOperational": "Provozní",
  "title.table.facet": "Oblast",
  "title.table.library": "Knihovna",
  "title.table.monitored": "Sledováno",
  "title.table.qualityTier": "Kvalita",
  "title.table.profile": "Profil",
  "title.table.episodes": "Epizody",
  "title.table.year": "Rok",
  "title.table.runtime": "Délka",
  "title.table.avgRuntime": "Prům. délka",
  "title.table.episodeProgressTooltip": "Epizody: {{owned}} / {{total}}",
  "title.table.episodeProgressExpectedTooltip":
    "Epizody: {{onDisk}} / {{expected}} (celkem: {{total}})",
  "title.table.status": "Stav",
  "title.table.root": "Kořen",
  "title.table.popularity": "Popularita",
  "title.table.resolution": "Rozlišení",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "Audio kodek",
  "title.table.size": "Velikost",
  "title.viewModeToggle": "Režim zobrazení",
  "title.viewModeCompact": "Kompaktní",
  "title.viewModePosterTable": "Seznam",
  "title.viewModePoster": "Zobrazení plakátů",
  "title.viewModeGraph": "Zobrazení grafu",
  "libraryGraph.regionLabel": "Graf knihovny",
  "libraryGraph.resetView": "Přizpůsobit graf",
  "libraryGraph.clustersLabel": "Skupiny",
  "libraryGraph.clusterAroundTitle": "Kolem titulu {{title}}",
  "libraryGraph.unplaced": "Nezařazené tituly",
  "libraryGraph.collapsedCluster": "{{name}} (titulů: {{count}})",
  "libraryGraph.linkedBy": "Propojeno přes",
  "libraryGraph.empty":
    "Žádný titul v tomto zobrazení zatím není v grafu knihovny.",
  "libraryGraph.edgeKind.semantic": "Podobné",
  "libraryGraph.edgeKind.sequel": "Pokračování",
  "libraryGraph.edgeKind.prequel": "Prequel",
  "libraryGraph.edgeKind.coWatch": "Často sledováno společně",
  "libraryGraph.edgeKind.relation": "Související",
  "libraryGraph.edgeKind.affinity": "Společný zájem: {{label}}",
  "libraryGraph.edgeKind.sharedTaste": "Společný zájem",
  "libraryGraph.edgeKind.other": "Propojeno",
  "libraryGraph.edgeKind.recommendation": "Doporučeno",
  "libraryGraph.notBuilt": "Graf knihovny zatím nebyl vytvořen.",
  "discovery.refusal.neighborTargetKeyUnsupported":
    "Tento titul nelze dále prozkoumat.",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "Tento titul neodpovídá typu médií této knihovny, proto ho zde nelze prozkoumat.",
  "libraryGraph.moreLikeThisEmpty": "Zatím nic podobného.",
  "libraryGraph.backToOverview": "Zpět na přehled",
  "libraryGraph.findingMoreLikeThis": "Hledám podobné tituly…",
  "libraryGraph.reason.recommendedBy": "Doporučeno na {{sources}}",
  "libraryGraph.reason.similarOn": "Podobné na {{sources}}",
  "libraryGraph.reason.shares": "Společné: {{terms}}",
  "libraryGraph.recommendationGroupsLabel": "Skupiny doporučení",
  "libraryGraph.notInLibrary": "Není ve vaší knihovně",
  "libraryGraph.inLibrary": "Ve vaší knihovně",
  "libraryGraph.focusedOutsideLibrary": "{{title}}, není ve vaší knihovně",
  "libraryGraph.trailLabel": "Prozkoumáno",
  "libraryGraph.canvasLabel":
    "Graf knihovny. Šipkami se pohybujete mezi tituly v clusteru, klávesou Enter titul otevřete.",
  "title.bulkSelectionCount": "Vybráno: {{count}}",
  "title.bulkSelectionPanelTitle": "Hromadný výběr",
  "title.bulkEditTitle": "Upravit vybrané tituly",
  "title.bulkEditDescription": "Použít změny na vybrané tituly ({{count}}).",
  "title.bulkDeleteTitle": "Smazat vybrané tituly",
  "title.bulkDeleteDescription":
    "Odebrat vybrané tituly ({{count}}) z katalogu.",
  "title.bulkRenameTitle": "Přejmenovat vybrané tituly",
  "title.bulkRenameDescription":
    "Zobrazit náhled a použít přejmenování pro vybrané tituly ({{count}}).",
  "title.selectTitle": "Vybrat {{name}}",
  "title.selectAllTitles": "Vybrat všechny zobrazené tituly",
  "title.seasonMonitored": "Řada sledována",
  "title.episodeMonitored": "Epizoda sledována",
  "title.seriesMovieMonitored": "Film v seriálu sledován",
  "title.deleteFilesOnDisk": "Trvale smazat soubory z disku",
  "title.seasonsAndEpisodes": "Řady a epizody",
  "title.noTrackedSeasons":
    "Pro tento seriál zatím nejsou sledovány žádné řady.",
  "title.fetchingData": "Načítání dat",
  "title.files": "Soubory",
  "title.noFilesTracked": "Nejsou sledovány žádné soubory.",
  "title.noFilesTrackedHint":
    "Spusťte kontrolu knihovny, abyste zjistili soubory na disku.",
  "title.configureRootFoldersHint":
    "Před kontrolou této knihovny nastavte kořenové datové složky v nastavení oblasti.",
  "title.invalidRootFoldersTitle":
    "Jedna nebo více kořenových složek je neplatná.",
  "title.invalidRootFoldersHint":
    "Před spuštěním kontroly knihovny opravte nakonfigurované kořenové datové složky v nastavení oblasti.",
  "title.configureRootFoldersButton": "Nastavit kořenové datové složky",
  "title.descriptionUnavailable": "Popis není k dispozici.",
  "title.canon": "Kánon",
  "title.mixed": "Smíšené",
  "title.specials": "Speciály",
  "title.seasonNumber": "Řada {{number}}",
  "title.episodeRange": "Epizody {{start}} – {{end}}",
  "title.episodeCountOne": "{{count}} epizoda",
  "title.episodeCountOther": "Epizod: {{count}}",
  "title.contextReleaseSearchSummary":
    "{{releaseCount}} vydání · prohledáno indexerů: {{indexerCount}}",
  "title.contextReleaseSearchProgress":
    "{{releaseCount}} vydání · indexery: {{done}}/{{total}}",
  "title.contextReleaseSearchSummaryDetailed":
    "{{releaseCount}} vydání · prohledáno indexerů: {{searched}}/{{total}}",
  "title.contextReleaseSearchIndexerFailures":
    "Selhalo indexerů: {{count}} ({{names}})",
  "title.contextReleaseSearchIndexerSkipped":
    "Vynecháno indexerů: {{count}} ({{names}})",
  "title.contextReleaseSearchIndexerPartlySearched":
    "Částečně prohledáno indexerů kvůli limitu dotazů: {{count}} ({{names}})",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}: znovu za {{seconds}} s",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "Skrytá vydání Usenet ({{count}}), žádný zapnutý klient pro stahování z Usenetu: {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "Skrytá torrentová vydání ({{count}}), žádný zapnutý torrentový klient pro stahování: {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "Skrytá vydání k přímému stažení ({{count}}), žádný zapnutý klient pro stahování přes HTTP: {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "Skrytá vydání Usenet ({{count}}), plugin zapnutého klienta pro stahování není načten: {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "Skrytá torrentová vydání ({{count}}), plugin zapnutého klienta pro stahování není načten: {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "Skrytá vydání k přímému stažení ({{count}}), plugin zapnutého klienta pro stahování není načten: {{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "Skrytá vydání ({{count}}), žádný zapnutý klient pro stahování je nepřijímá: {{names}}",
  "title.noReleasesFound": "Pro {{name}} nebyla nalezena žádná vydání.",
  "title.searchNeedsDownloadClientTitle":
    "Vyhledávání vyžaduje klienta pro stahování",
  "title.searchNeedsDownloadClientDescription":
    "Před použitím vyhledávání nebo interaktivního vyhledávání na této stránce titulu nastavte alespoň jednoho klienta pro stahování.",
  "title.searchNeedsDownloadClientAction": "Otevřít klienty pro stahování",
  "title.qualityProfile": "Profil kvality",
  "title.rootFolder": "Kořenová složka",
  "title.catalogFilters.allRootFolders": "Všechny kořenové složky",
  "title.catalogFilters.selectedCount": "Vybráno: {{count}}",
  "title.catalogFilters.minimumYear": "Minimální rok vydání",
  "title.catalogFilters.maximumYear": "Maximální rok vydání",
  "title.catalogFilters.loadError": "Možnosti filtru se nepodařilo obnovit.",
  "title.catalogFilters.retry": "Zkusit znovu načíst možnosti filtru",
  "title.defaultRootFolder": "Výchozí ({{path}})",
  "title.inheritDefault": "Zdědit výchozí",
  "title.inheritQualityProfile": "Zdědit ({{name}})",
  "title.monitoredSection": "Sledované: {{facet}}",
  "title.searchReleasesAction": "Hledat vydání",
  "title.queueLatest": "Zařadit nejnovější do fronty",
  "search.addConfigRequiredAudio": "Požadovaný jazyk zvuku",
  "search.addConfigPreferredAudio": "Preferovaný jazyk zvuku",
  "search.addConfigAudioChoose": "Vybrat jazyky",
  "search.addConfigAudioRequireNone": "Nevyžadovat žádný",
  "title.preferredAudioLanguages": "Preferované jazyky zvuku",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Tento jazyk zvuku Scryer nezná.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "Automatické zálohy vyžadují klíč zálohy.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "Klíč automatických záloh nelze vymazat, dokud jsou automatické zálohy zapnuté. Nejprve automatické zálohy vypněte.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "Klíč automatické zálohy nelze ve stejném požadavku nahradit i vymazat.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "Klíč automatické zálohy musí mít alespoň 8 znaků, které nejsou mezery.",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID": "Cesta zálohy musí být složka.",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE":
    "Do cesty zálohy nelze zapisovat.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "Tento profil kvality nelze odebrat, protože je globálním výchozím.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "Tento profil kvality nelze odebrat, protože ho knihovna povoluje pro žádosti.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "Tento profil kvality nelze odebrat, protože ho používá knihovna.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "Tento profil kvality nelze odebrat, protože je nastaveným profilem pro typ média.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "Tento profil kvality nelze odebrat, protože ho používají čekající žádosti o média.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "Tento profil kvality nelze odebrat, protože ho používají tituly.",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "Důvěryhodné proxy nelze současně uložit a resetovat.",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "Sloupce zobrazení katalogu musí odpovídat uložené třídě zařízení a typu média.",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "Sada důvěryhodných certifikátů neobsahovala žádný čitelný certifikát X.509.",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "Před zapnutím přihlášení formulářem změňte výchozí heslo správce.",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "Před zapnutím přihlášení formulářem nastavte přihlášení zapnutého plného správce.",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "Strop rozsahu sbíhání na cyklus musí být alespoň 1.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Tento typ médií nemá výchozí knihovnu.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "Výchozí dostupnost filmů musí být jedna z hodnot announced, in_cinemas nebo released.",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED":
    "ID profilu zpoždění je povinné.",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "Profil zpoždění uvádí neznámou knihovnu.",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND":
    "Profil zpoždění nebyl nalezen.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Každá položka směrování klientů pro stahování musí určovat klienta pro stahování.",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "Každá položka důvěryhodného certifikátu musí obsahovat právě jeden certifikát X.509.",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY":
    "Složku záloh se nepodařilo vytvořit.",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "Koncový obsah PEM důvěryhodného certifikátu se nepodařilo zpracovat.",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "Blok PEM důvěryhodného certifikátu se nepodařilo zpracovat.",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "Zkušební soubor v cestě zálohy se nepodařilo odstranit.",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "Přihlášení formulářem nelze vypnout, dokud je SCRYER_DISABLE_DEFAULT_ADMIN nastaveno na true, protože provoz bez přihlášení používá výchozí účet správce; nejprve toto nastavení odeberte a restartujte.",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "Počet dní uchování historie musí být alespoň 1.",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "Maximální velikost mezipaměti obrázků musí být alespoň 1 MiB.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Každá položka směrování indexerů musí určovat indexer.",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "Jazyk musí být kód jazyka o nejvýše 16 písmenech, číslicích nebo spojovnících.",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED":
    "K této knihovně nemáte přístup.",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND": "Knihovna nebyla nalezena.",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "Limit je povinný a musí být větší než nula.",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "Je nutná alespoň jedna změna nastavení médií.",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "Jazyk metadat musí být jeden z: eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces nebo rus.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "Volba Sledovat speciály a OVA je dostupná jen pro knihovny anime.",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "Nastavení tabulky filmů nemůže obsahovat sloupec epizod.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "Nastavení dostupnosti filmů vyžaduje knihovnu filmů.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "Nastavení dostupnosti filmů vyžaduje rozsah film.",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "Trh vydání filmu musí být dvoupísmenný kód země ISO-3166.",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "Interpret musí být absolutní cesta nebo název příkazu bez oddělovačů cesty.",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "Barva musí být šestnáctková barva ve tvaru #RRGGBB.",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "Minimální délka hesla musí být alespoň 8.",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "Skupina oprávnění je neplatná: její číselné ID skupiny je mimo rozsah.",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Pokud toto nastavení nedědí z globálního, vyberte personu.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "Volba Zapsat .plexmatch při importu je dostupná jen pro seriály a anime.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Volba Zapsat .plexmatch při importu je dostupná jen pro knihovny seriálů a anime.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED": "Je vyžadován profil kvality.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Pokud toto nastavení nedědí z globálního, vyberte profil kvality.",
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Dvě ID profilů kvality se liší jen velikostí písmen.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Toto ID profilu kvality je nejednoznačné, protože se ID profilů liší jen velikostí písmen.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "ID profilu kvality je povinné.",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND":
    "Profil kvality nebyl nalezen.",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN": "Profil kvality je neznámý.",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "Cesta ke koši není bezpečná nebo se překrývá se spravovanými médii.",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "Doba uchování v koši musí být 1 až 3650 dní.",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Profil kvality pro žádosti je neznámý.",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "Pojistka opětovného sbíhání nesmí být záporná.",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED":
    "Cesta kořenové složky je povinná.",
  "error.reason.SETTINGS_ROOT_REQUIRED":
    "Je nutná alespoň jedna kořenová složka.",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Složky řad platí jen pro knihovny seriálů a anime.",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "Šablony složek řad jsou podporovány jen pro seriály a anime.",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "Délka relace musí být 1 až 365 dní.",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "Tato hodnota nastavení je neplatná. Maska oprávnění přijímá trojmístné nebo čtyřmístné osmičkové číslo.",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "Zdroj je povinný.",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "Procenta minimálního skóre titulků musí být mezi 0 a 100.",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "Interval hledání titulků musí být alespoň 1 hodina.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "Maximální posun synchronizace titulků nesmí být záporný.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "Procenta prahu synchronizace titulků musí být mezi 0 a 100.",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "Pořadí sloupce tabulky musí být větší nebo rovno 0.",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED":
    "Sloupec tabulky není podporován.",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "Obnovení mezipaměti obrázků titulů už probíhá.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "Sada důvěryhodných certifikátů musí obsahovat certifikáty X.509 v kódování PEM.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "Sada důvěryhodných certifikátů smí obsahovat jen bloky PEM certifikátů X.509.",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "Alespoň jeden typ média musí zůstat viditelný.",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED":
    "Alespoň jeden typ média musí zůstat zapnutý.",
  "error.reason.SETTINGS_FACET_DISABLED":
    "Tento typ média je pro tuto instanci vypnutý.",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "Nastavení sloupců tabulky uvádí stejný sloupec více než jednou.",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "Nemáte oprávnění zobrazit profily kvality.",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "Nemáte oprávnění zobrazit nastavení koše.",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "Nemáte oprávnění zobrazit nastavení ověřování.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "Archivní plugin nepodporuje tento formát archivu titulků.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "Výstup archivního pluginu opustil výstupní kořenovou složku.",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "Archiv titulků neobsahoval podporovaný soubor titulků.",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "Soubor je příliš malý pro hash souboru titulků.",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND": "Soubor média nebyl nalezen.",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "Nejsou nastaveni žádní zapnutí poskytovatelé titulků.",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "Doprovodný soubor titulků nesmí být symbolický odkaz.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "Archiv titulků obsahuje příliš mnoho souborů.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "Archiv titulků obsahuje více stejně hodnocených souborů titulků.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "Artefakty titulků obsahují příliš mnoho souborů.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "Artefakt titulků překračuje limity vnoření nebo vstupu.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "Artefakt titulků se po rozbalení zvětší nad limit 128 MiB.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "Nepodporovaný formát artefaktu titulků.",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED":
    "Nepodporovaný formát titulků.",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "Neplatný kód jazyka titulků.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Žádný nainstalovaný plugin titulků tento typ poskytovatele nepodporuje.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "Je nutné zadat alespoň jedno pole konfigurace poskytovatele titulků.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "Nastavení poskytovatele titulků musí být platný objekt JSON.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "Název konfigurace poskytovatele titulků nesmí být prázdný.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Konfigurace poskytovatele titulků nebyla nalezena.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Tento poskytovatel titulků není nastaven.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "Typ poskytovatele titulků nesmí být prázdný.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "Doprovodný soubor titulků se během zkoumání obsahu změnil.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "Doprovodný soubor titulků překračuje limit velikosti pro zkoumání obsahu.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "Doprovodný soubor titulků musí být běžný soubor.",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "Titul nebyl nalezen.",
  "error.reason.TITLE_NOT_FOUND": "Titul nebyl nalezen.",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "Hledání v životním cyklu vyžaduje přijaté potvrzení pro běh úlohy získávání.",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "Ruční úklid vyžaduje titul a typ média.",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "Stahování čeká na sladění opakovaného pokusu.",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "Vazba stahování se během opakovaného pokusu změnila; je nutné sladění.",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "Toto stahování zatím nemá stabilní identitu; jeho zdroje zůstávají zadržené.",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "Opakovaný pokus o stažení už tuto úlohu nevlastní.",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Odeslání ke stažení nebylo nalezeno.",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND": "Import nebyl nalezen.",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "Import se změnil během požadavku na uvolnění; obnovte frontu.",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "Stahování pro opakovaný import nebylo nalezeno.",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "Toto stahování se stále importuje; jeho zdroje uvolněte, až import skončí.",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "Zdroje tohoto stahování drží jiný import; obnovte frontu.",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND": "Operace nebyla nalezena.",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "Opakovaný pokus s heslem čeká na sladění; vazba byla zachována.",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "Odpověď na opakovaný pokus patří jinému stahování; je nutné sladění.",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "Odpověď na opakovaný pokus je v rozporu se zjištěným průběhem; je nutné sladění.",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "Toto stahování už vlastní úklid zdroje.",
  "error.ruleUnknownInputPath":
    "Neznámá vstupní cesta pravidla: {{path}}. Zvolte zdokumentované pole.",
  "error.ruleDynamicInputPath":
    "Tuto vstupní cestu pravidla nelze staticky určit: {{path}}. Uveďte pole přímo.",
  "error.rulePackageRequired": "Pravidlo musí deklarovat přidělený balíček.",
  "error.ruleInputImportUnsupported":
    "Na vstup pravidla odkazujte přímo, místo abyste ho importovali pod jiným názvem.",
  "lists.refusal.routeAudioLanguageUnknown":
    "Jazyk zvuku u trasy Scryer nezná.",
  "requests.requestedAudioLanguages": "Požadované jazyky zvuku",
  "requests.requestedRequiredAudio": "Vyžadováno: {{languages}}",
  "requests.requestedPreferredAudio": "Preferováno: {{languages}}",
  "title.requiredAudioLanguages": "Povinné jazyky zvuku",
  "title.originalAudioLanguagePerTitle": "Původní jazyk (podle titulu)",
  "title.requiredAudioLanguagesFacetInfo":
    "Tyto jazyky se vynucují při výběru vydání a při ověřování importu pro tuto oblast.",
  "title.fixMatchHeading": "Opravit shodu metadat",
  "title.fixMatchAction": "Opravit shodu",
  "title.fixMatchDescriptionMovie":
    "Opravit shodu s TVDB pro tento film. Místní název a pojmenování složky zůstanou stejné.",
  "title.fixMatchDescriptionSeries":
    "Opravit shodu s TVDB pro tento titul. Místní název a pojmenování složky zůstanou stejné.",
  "title.fixMatchDialogTitle": "Opravit shodu",
  "title.fixMatchDialogDescription":
    "Opravit shodu s TVDB pro {{name}}. Místní název a název složky zůstanou stejné. U seriálů a anime se interně znovu sestaví řady a epizody.",
  "title.fixMatchUnnamed": "tento titul",
  "title.fixMatchSearchPlaceholder": "Hledat tituly na TVDB",
  "title.fixMatchCurrentTvdbId": "Aktuální ID TVDB",
  "title.fixMatchCurrentTvdbNone": "žádné",
  "title.fixMatchSearching": "Vyhledávání metadat…",
  "title.fixMatchNoResults": "Nebyly nalezeny žádné shody metadat.",
  "title.fixMatchSelected": "Vybráno",
  "title.fixMatchChoose": "Vybrat",
  "title.fixMatchApplying": "Opravování shody…",
  "title.fixMatchApply": "Použít shodu",
  "title.fixMatchSearchFailed": "Vyhledání metadat se nezdařilo.",
  "title.fixMatchApplyFailed": "Opravení shody titulu se nezdařilo.",
  "title.changeFolderHeading": "Změnit složku",
  "title.changeFolderDescription":
    "Opravte, kterou existující složku tento titul vlastní. Žádné soubory se nepřesouvají.",
  "title.changeFolderAction": "Změnit složku",
  "title.changeFolderDialogTitle": "Změnit složku",
  "title.changeFolderDialogDescription":
    "Vyberte složku, která patří k {{name}}. Scryer přiřadí vlastnictví a znovu zkontroluje složku; žádné soubory se nepřesouvají.",
  "title.changeFolderLibrary": "Knihovna",
  "title.changeFolderCurrentFolder": "Aktuální složka",
  "title.changeFolderCurrentFolderUnknown": "Zobrazí se po výběru složky",
  "title.changeFolderCurrentRoot": "Aktuální kořen",
  "title.changeFolderCurrentRootUnknown": "Neznámý",
  "title.changeFolderRootLabel": "Kořen",
  "title.changeFolderRootScopeHelp":
    "Vybrat lze pouze složky uvnitř kořenových složek knihovny tohoto titulu.",
  "title.changeFolderNoRoots":
    "Knihovna tohoto titulu nemá žádné kořeny k procházení.",
  "title.changeFolderBrowseLoading": "Načítání složek…",
  "title.changeFolderBrowseEmpty": "Žádné podsložky zde nejsou.",
  "title.changeFolderBrowseFailed": "Výpis složek se nezdařil.",
  "title.changeFolderUp": "O úroveň výš",
  "title.changeFolderOpen": "Otevřít",
  "title.changeFolderSelectPrompt": "Vyberte složku pro náhled změny.",
  "title.changeFolderPreviewLoading": "Kontrola vybrané složky…",
  "title.changeFolderPreviewFailed": "Náhled změny složky se nezdařil.",
  "title.changeFolderSelectedFolder": "Vybraná složka",
  "title.changeFolderOwnershipUnowned": "Tuto složku nevlastní žádný titul.",
  "title.changeFolderOwnershipThisTitle":
    "Tento titul již tuto složku vlastní.",
  "title.changeFolderOwnershipAnother": "Tuto složku vlastní {{name}}.",
  "title.changeFolderNoOpHelp":
    "Nic nebude odesláno. Vyberte jinou složku nebo toto okno zavřete.",
  "title.changeFolderTrackedMediaCurrent":
    "Sledovaná média v aktuální složce: {{count}}",
  "title.changeFolderTrackedMediaSelected":
    "Sledovaná média ve vybrané složce: {{count}}",
  "title.changeFolderNoFilesMoved":
    "Žádné soubory nebudou přesunuty. Změní se pouze shoda složky a z ní odvozené propojení s médii.",
  "title.changeFolderConflictHeading": "Tato složka již patří jinému titulu",
  "title.changeFolderChooseResolution":
    "Pro pokračování zvolte Prohodit složky nebo Převzít složku.",
  "title.changeFolderSwapAction": "Prohodit složky",
  "title.changeFolderSwapExplanation":
    "{{owner}} převezme aktuální složku tohoto titulu a tento titul převezme {{folder}}. Oba tituly budou znovu zkontrolovány.",
  "title.changeFolderTakeOverAction": "Převzít složku",
  "title.changeFolderTakeOverExplanation":
    "Tento titul převezme {{folder}}. {{owner}} zůstane bez složky, stane se nepřiřazeným a bude potřebovat opravu v sekci Čekající importy.",
  "title.changeFolderConfirm": "Změnit složku",
  "title.changeFolderApplying": "Mění se složka…",
  "title.changeFolderApplyFailed": "Změna shody složky se nezdařila.",
  "title.changeFolderOutcomeAssigned": "{{name}} nyní vlastní {{folder}}.",
  "title.changeFolderOutcomeSwapped":
    "{{name}} a {{other}} si vyměnili složky.",
  "title.changeFolderOutcomeAlreadyOwned":
    "{{name}} tuto složku již vlastnil; nic se nezměnilo.",
  "title.changeFolderDetachedMedia": "Odpojených propojení s médii: {{count}}.",
  "title.changeFolderScanSummary":
    "Kontrola: zkontrolováno {{scanned}} • nalezena shoda {{matched}} • importováno {{imported}} • bez shody {{unmatched}}",
  "title.changeFolderDisplacedNote":
    "{{name}} přišel o {{folder}} a nyní je nepřiřazený. Opravte ho v sekci Čekající importy, kde se zobrazuje s důvodem „Vlastnictví složky změnil uživatel“.",
  "pendingImports.title": "Čekající importy",
  "pendingImports.description":
    "Vyřešte nepřiřazené položky na disku pro {{facet}} výběrem správné shody metadat.",
  "pendingImports.unresolvedCountOne": "1 nevyřešená",
  "pendingImports.unresolvedCountOther": "Nevyřešených: {{count}}",
  "pendingImports.loading": "Načítání čekajících importů…",
  "pendingImports.loadFailed": "Načtení čekajících importů se nezdařilo.",
  "pendingImports.empty": "Pro tuto oblast nejsou žádné čekající importy.",
  "pendingImports.path": "Cesta",
  "pendingImports.searchPlaceholder": "Hledat tituly metadat",
  "pendingImports.searchYearLabel": "Rok",
  "pendingImports.searchYearPlaceholder": "Rok",
  "pendingImports.searchYearClear": "Vymazat rok",
  "pendingImports.searchYearHint":
    "Rok pochází z kontroly. Vymažte ho pro rozšíření hledání, pokud je rok v názvu souboru chybný.",
  "pendingImports.searching": "Vyhledávání metadat…",
  "pendingImports.searchFailed": "Vyhledání metadat se nezdařilo.",
  "pendingImports.searchRequestFailed":
    "Vyhledávání metadat selhalo: {{error}}",
  "pendingImports.noSearchResults": "Nebyly nalezeny žádné shody metadat.",
  "pendingImports.searchAction": "Vyhledat a přiřadit",
  "pendingImports.match": "Shoda",
  "pendingImports.alreadyInLibrary": "Již v této knihovně",
  "pendingImports.attachToExistingTitle": "Připojit k existujícímu titulu",
  "pendingImports.attachSuccess": "Čekající import připojen k {{name}}.",
  "pendingImports.ignoredSection": "Ignorované importy",
  "pendingImports.ignore": "Ignorovat",
  "pendingImports.ignoreConfirmTitle": "Ignorovat import?",
  "pendingImports.selectItem": "Vybrat {{name}}",
  "pendingImports.selectAll": "Vybrat všechny importy",
  "pendingImports.bulkIgnoreConfirmTitle": "Ignorovat vybrané importy?",
  "pendingImports.bulkIgnoreConfirmDescription":
    "Přesunout vybrané importy ({{count}}) do Ignorovaných importů?",
  "pendingImports.bulkIgnoreResult":
    "Ignorováno importů: {{ignored}}; selhalo: {{failed}}.",
  "pendingImports.ignoreSuccess": "Import pro {{name}} byl ignorován.",
  "pendingImports.ignoreFailed": "Ignorování čekajícího importu se nezdařilo.",
  "pendingImports.resolveSuccess": "Čekající import pro {{name}} byl vyřešen.",
  "pendingImports.resolveFailed": "Vyřešení čekajícího importu se nezdařilo.",
  "pendingImports.prev": "Předchozí",
  "pendingImports.next": "Další",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "Knihovna:",
  "pendingImports.knownTitle": "Známý titul:",
  "pendingImports.reason.invalid_title_folder_ownership":
    "Složka titulu vyžaduje obnovu",
  "pendingImports.invalidOwnershipHelp":
    "Tento titul si nesprávně nárokuje kořenovou složku knihovny nebo její nadřazenou složku. Zkontrolujte obnovu složky titulu v sekci Aktivita. Původní soubory jsou zachovány; nepřesouvejte soubory do zaznamenaného kořene.",
  "pendingImports.reason.title_already_owns_another_folder":
    "Titul již vlastní jinou složku",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "Vyhledání metadat se nepodařilo spárovat s externím ID této složky; příští kontrola to zkusí znovu",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "Vlastnictví složky změnil uživatel",
  "pendingImports.folderOwnershipChangedHelp":
    "Tato složka byla přidělena jinému titulu, takže tento titul už žádnou nemá. Otevřete titul a pomocí Změnit složku ho nasměrujte na správnou složku, nebo položku skryjte pomocí Ignorovat.",
  "pendingImports.ownershipConflictHelp":
    "Tento titul je přiřazen k {{folder}}. Přesuňte soubory této složky tam, nebo duplicitní složku smažte a poté spusťte kontrolu znovu.",
  "pendingImports.bindEpisodes": "Přiřadit epizody",
  "pendingImports.bindPreviewLoadFailed":
    "Načtení náhledu přiřazení se nezdařilo",
  "pendingImports.bindFailed": "Přiřazení čekajícího importu se nezdařilo.",
  "pendingImports.selectAtLeastOneEpisode": "Vyberte alespoň jednu epizodu.",
  "pendingImports.loadingEpisodeBindings": "Načítání přiřazení epizod...",
  "pendingImports.parsedHints": "Rozpoznané nápovědy:",
  "pendingImports.parsedHintSeason": " řada {{season}}",
  "pendingImports.parsedHintEpisodes": " • epizody {{episodes}}",
  "pendingImports.parsedHintAbsolute": " • absolutní {{absolute}}",
  "pendingImports.useSuggested": "Použít navrhované",
  "pendingImports.specials": "Speciály",
  "pendingImports.seasonNumber": "Řada {{number}}",
  "pendingImports.selectSeason": "Vybrat řadu",
  "pendingImports.bindSelectedEpisodes": "Přiřadit vybrané epizody",
  "pendingImports.episodeNumberLabel": "Epizoda {{number}}",
  "tvdb.searchResults": "Výsledky vyhledávání metadat",
  "tvdb.searchPrompt": "Vyhledejte metadata zadáním titulu výše.",
  "tvdb.searchByTvdb": "Hledat metadata",
  "nzb.searchResultsFor": "Výsledky NZB pro {{name}}",
  "nzb.audioLanguagePreferred": "Preferovaný jazyk",
  "nzb.audioLanguagePreferredRank": "Preferovaný jazyk č. {{rank}}",
  "nzb.audioLanguageNotPreferred": "Žádný preferovaný jazyk",
  "nzb.audioLanguageOptionalHits": "+{{count}} volitelných",
  "nzb.audioLanguageHint":
    "Jak se toto vydání řadí podle preferencí jazyka zvuku",
  "nzb.noResultsYet": "Zatím žádné shody vydání.",
  "nzb.currentFile": "Aktuální soubor",
  "nzb.searchFailed": "Vyhledání vydání se nezdařilo.",
  "nzb.queue": "Zařadit do fronty",
  "nzb.movieAvailabilityWarning": "Automatické vyhledávání čeká: {{reason}}",
  "nzb.queueAdditionalFile": "Zařadit do fronty jako další soubor",
  "nzb.noConsideredResults": "Žádné vydání neprošlo profilem kvality.",
  "nzb.showScoringLog": "Zobrazit protokol hodnocení",
  "nzb.hideScoringLog": "Skrýt protokol hodnocení",
  "nzb.score": "Skóre",
  "nzb.recommended": "Doporučeno",
  "nzb.size": "Velikost",
  "nzb.scoringLog": "Protokol hodnocení",
  "nzb.total": "Celkem",
  "media.posterAlt": "Plakát k {{name}}",
  "activity.filterBarLabel": "Filtr aktivity stahování",
  "activity.import": "Import",
  "activity.activity": "Aktivita",
  "activity.history": "Historie",
  "activity.running.title": "Probíhá ve Scryeru",
  "activity.running.waiting": "Čekající překódování: {{count}}",
  "activity.running.showAllFailures": "Zobrazit všechna selhání ({{count}})",
  "activity.running.dismissAll": "Zavřít vše",
  "activity.running.openRun": "Zobrazit v Úlohách",
  "activity.jobs.runsInScryer": "Běží ve Scryeru",
  "activity.jobs.runsOnWorker": "Běží na {{worker}}",
  "activity.jobs.finishesAt": "Očekávané dokončení {{value}}",
  "activity.jobs.pause": "Pozastavit",
  "activity.jobs.resume": "Pokračovat",
  "activity.jobs.cancel": "Zrušit",
  "activity.jobs.controlFailed": "Úlohu se nepodařilo změnit.",
  "activity.jobs.retryFailed": "Úlohu se nepodařilo zopakovat.",
  "activity.jobs.services.title": "Služby na pozadí",
  "activity.jobs.services.wantedWalk": "Procházení požadovaných",
  "activity.jobs.services.titleHydration": "Metadata titulů",
  "activity.jobs.services.posterOverlays": "Překryvy plakátů",
  "activity.jobs.services.mediaServerPlayback": "Párování s mediálními servery",
  "activity.jobs.services.downloadQueue": "Fronta stahování",
  "activity.jobs.services.weaverBridge": "Most k Weaveru",
  "activity.jobs.services.jobScheduler": "Plánovač úloh",
  "activity.jobs.services.libraryRefresh": "Obnova knihovny",
  "activity.jobs.services.artworkSchedule": "Kódování obrázků",
  "activity.jobs.services.fullHashBackfill": "Doplnění úplných hashů",
  "activity.jobs.services.subtitleSchedule": "Hledání titulků",
  "activity.jobs.services.autoBackupSchedule": "Automatická záloha",
  "activity.jobs.services.customJobSchedule": "Plánované skripty",
  "activity.jobs.services.manualImports": "Ruční importy",
  "activity.jobs.services.downloadDeletes": "Odebírání stažených",
  "activity.jobs.services.notifications": "Oznámení",
  "activity.jobs.services.navigationBadges": "Odznaky navigace",
  "activity.jobs.services.storageCapacity": "Úložný prostor",
  "activity.jobs.services.lifecyclePlaybackWatch":
    "Sledování přehrávání pro životní cyklus",
  "activity.jobs.services.runtimeHealth": "Stav běhového prostředí",
  "activity.jobs.services.imageCache": "Mezipaměť obrázků",
  "activity.jobs.services.state.idle": "Nečinná",
  "activity.jobs.services.state.working": "Pracuje",
  "activity.jobs.services.state.waiting": "Čeká",
  "activity.jobs.services.state.failing": "Selhává",
  "activity.jobs.services.lastActivity": "Naposledy aktivní {{value}}",
  "activity.jobs.services.nextWake": "Další spuštění {{value}}",
  "activity.jobs.services.noActivity": "Od spuštění Scryeru bez aktivity",
  "activity.jobs.progress.items": "{{done}} z {{total}} položek",
  "activity.jobs.progress.files": "{{done}} z {{total}} souborů",
  "activity.jobs.progress.titles": "{{done}} z {{total}} titulů",
  "activity.jobs.progress.bytes": "{{done}} z {{total}}",
  "activity.jobs.progress.frames": "{{done}} z {{total}} snímků",
  "activity.jobs.progress.seconds": "Zakódováno {{done}} z {{total}}",
  "activity.jobs.progressDone.items": "Položky: {{done}}",
  "activity.jobs.progressDone.files": "Soubory: {{done}}",
  "activity.jobs.progressDone.titles": "Tituly: {{done}}",
  "activity.jobs.progressDone.bytes": "{{done}}",
  "activity.jobs.progressDone.frames": "Snímky: {{done}}",
  "activity.jobs.progressDone.seconds": "Zakódováno {{done}}",
  "activity.jobs.refusal.notActive": "Tato úloha už skončila.",
  "activity.jobs.refusal.notCancellable": "Tuto úlohu nelze zrušit.",
  "activity.jobs.refusal.notPausable": "Tuto úlohu nelze pozastavit.",
  "activity.jobs.refusal.notPaused": "Tato úloha není pozastavená.",
  "activity.jobs.refusal.cancelRequested": "Tato úloha se už ruší.",
  "activity.jobs.refusal.controlDenied":
    "Tuto úlohu může změnit jen ten, kdo ji spustil, nebo správce.",
  "activity.jobs.refusal.sharedCancelDenied":
    "Tato úloha běží pro všechny uživatele, proto ji může zrušit jen správce.",
  "activity.jobs.outcome.cancelled": "Zrušeno",
  "activity.jobs.outcome.abandoned": "Skončilo bez ohlášení výsledku",
  "activity.jobs.imagePhase.waitingForScans": "Čekání na prohledání knihovny",
  "activity.jobs.imagePhase.encoding": "Kódování obrázků",
  "activity.jobs.imagePhase.refreshingUrls": "Obnovování odkazů na obrázky",
  "activity.jobs.imagePhase.clearingCache": "Mazání mezipaměti obrázků",
  "activity.jobs.imagePhase.rendering": "Vykreslování plakátů",
  "activity.jobs.imageOutcome.outsideWindow":
    "Zastaveno po skončení nočního okna; zbytek počká na další okno",
  "activity.jobs.imageOutcome.imagesFailed":
    "Některé obrázky selhaly; zkusí se znovu při některém dalším běhu",
  "activity.jobs.imageOutcome.collectionSyncFailed":
    "Plakáty byly aktualizovány, ale synchronizace kolekcí s mediálními servery selhala",
  "activity.jobs.queuePosition": "#{{position}} ve frontě · {{reason}}",
  "transcoding.job.reason.passFailed": "Kódování opakovaně selhávalo.",
  "transcoding.job.reason.passEnd.ffmpegFailed":
    "Kódování opakovaně selhávalo: ffmpeg skončil s chybou.",
  "transcoding.job.reason.passEnd.stalled":
    "Kódování opakovaně selhávalo: ffmpeg příliš dlouho nepostoupil.",
  "transcoding.job.reason.passEnd.uploadFailed":
    "Kódování opakovaně selhávalo: worker nemohl odeslat svůj výstup do Scryeru.",
  "transcoding.job.reason.passEnd.workerError":
    "Kódování opakovaně selhávalo: worker nemohl spustit ani sledovat ffmpeg.",
  "transcoding.job.reason.passEnd.sourceFailed":
    "Kódování opakovaně selhávalo: během kódování selhalo čtení zdroje.",
  "transcoding.job.reason.passEnd.scratchLow":
    "Kódování opakovaně selhávalo: workeru docházelo místo v pracovní složce.",
  "transcoding.job.reason.passEnd.workerPanicked":
    "Kódování opakovaně selhávalo: během něj selhal samotný worker.",
  "transcoding.job.reason.passEnd.sshRunStalled":
    "Kódování opakovaně selhávalo: ffmpeg hostitele příliš dlouho nepostoupil.",
  "transcoding.job.reason.passEnd.sshRunScratchFull":
    "Kódování opakovaně selhávalo: v pracovní složce Scryeru pro překódování došlo místo.",
  "transcoding.job.reason.passRefused": "Worker odmítl kódování spustit.",
  "transcoding.job.reason.workerRefused": "Worker úlohu nepřijal.",
  "transcoding.job.reason.sourceSizeOutOfRange":
    "Zdrojový soubor je větší nebo menší, než worker přijímá.",
  "transcoding.job.reason.sourceUnreadable": "Zdrojový soubor nelze přečíst.",
  "transcoding.job.reason.sourceChanged":
    "Zdrojový soubor po zařazení úlohy změnil velikost.",
  "transcoding.job.reason.sourceMoved":
    "Zdrojový soubor byl po zařazení úlohy nahrazen, přesunut nebo smazán.",
  "transcoding.job.reason.assemblyUnavailable":
    "Všechny části jsou hotové, ale tento Scryer je zatím neumí spojit do jednoho souboru.",
  "transcoding.job.reason.assemblyFailed":
    "Spojení částí do jednoho souboru selhalo.",
  "transcoding.join.reason.inputUnreadable": "Část nebylo možné přečíst.",
  "transcoding.join.reason.outputUnwritable":
    "Spojený soubor nebylo možné zapsat.",
  "transcoding.join.reason.notMatroska": "Část není soubor Matroska.",
  "transcoding.join.reason.malformed": "Část obsahuje poškozená data.",
  "transcoding.join.reason.truncated": "Část končí příliš brzy.",
  "transcoding.join.reason.elementTooLarge":
    "Část obsahuje prvek větší, než spojení dovoluje.",
  "transcoding.join.reason.jobOutOfBounds":
    "Úloha má více částí nebo stop, než spojení dovoluje, nebo žádné.",
  "transcoding.join.reason.timestampScaleMismatch":
    "Části nesdílejí jedno měřítko časových značek.",
  "transcoding.join.reason.timestampOutOfRange":
    "Časová značka se do spojeného souboru nevejde.",
  "transcoding.join.reason.unknownTrack":
    "Část obsahuje pakety stopy, kterou neohlašuje.",
  "transcoding.join.reason.segmentNotVideoOnly":
    "Zakódovaný úsek videa neobsahuje právě jednu video stopu.",
  "transcoding.join.reason.segmentTrackMismatch":
    "Stopa zakódovaného úseku videa se liší od stopy prvního úseku.",
  "transcoding.join.reason.segmentTurnMismatch":
    "Zakódovaný úsek videa uvádí jiné otočení obrazu než zdroj.",
  "transcoding.join.reason.segmentEmpty":
    "Zakódovaný úsek videa nemá žádné snímky.",
  "transcoding.join.reason.segmentNotKeyStart":
    "Zakódovaný úsek videa nezačíná klíčovým snímkem.",
  "transcoding.join.reason.segmentOverlap":
    "Zakódovaný úsek videa se překrývá s předchozím.",
  "transcoding.join.reason.segmentGap":
    "Mezi dvěma zakódovanými úseky videa je mezera.",
  "transcoding.join.reason.segmentTooLong":
    "Zakódovaný úsek videa má více snímků, než spojení dovoluje.",
  "transcoding.join.reason.sideLayoutMismatch":
    "Část zvuku a titulků má jiné stopy než první část.",
  "transcoding.join.reason.ledgerMismatch":
    "Záznam části zvuku a titulků neuvádí každou její stopu právě jednou.",
  "transcoding.join.reason.sideResumeMismatch":
    "Část zvuku a titulků nenavazuje na paket, který uvádí její záznam.",
  "transcoding.join.reason.sideResumeNotKey":
    "Část zvuku a titulků navazuje ve stopě na paket, který není klíčový.",
  "transcoding.join.reason.sideOverlap":
    "Část zvuku a titulků se překrývá s předchozí.",
  "transcoding.join.reason.sidePieceShort":
    "Část zvuku a titulků končí před pakety, které má podle záznamu zachovat.",
  "transcoding.join.reason.metadataAttachmentsMissing":
    "V části, která je má nést, chybí přílohy zdroje, například písma.",
  "transcoding.join.reason.appendPlanInvalid":
    "Plán spojení částí filmu není platný.",
  "transcoding.join.reason.appendTrackMismatch":
    "Části filmu chybí stopa, nebo místo ní nese jiný datový proud.",
  "transcoding.join.reason.appendSeamCheckFailed":
    "V místě, kde se setkávají dvě části filmu, má stopa mezeru nebo překryv nad limit.",
  "transcoding.join.reason.appendDurationMismatch":
    "Délka stopy neodpovídá délce filmu.",
  "transcoding.join.reason.appendFramesMissing":
    "Video nebo zvukové stopě chybí v části filmu snímky.",
  "transcoding.join.reason.appendNotMonotonic":
    "Časové značky zvukové stopy jdou pozpátku.",
  "transcoding.join.reason.appendRecordMismatch":
    "Záznam o průběhu kopírování patří jinému kopírování nebo ho nelze přečíst.",
  "transcoding.join.reason.appendRecordIo":
    "Záznam o průběhu kopírování nebylo možné přečíst ani zapsat.",
  "transcoding.join.reason.appendOutputShort":
    "Soubor filmu je kratší, než uvádí záznam o průběhu.",
  "transcoding.join.reason.appendIncomplete":
    "Kopírování skončilo dřív, než byly přidány všechny části filmu.",
  "transcoding.join.reason.appendDvLayerMismatch":
    "V části filmu se základní a rozšiřující vrstva Dolby Vision nepárují.",
  "transcoding.join.reason.appendDvLayerMalformed":
    "Vrstvu Dolby Vision nebylo možné sloučit tak, jak byla přečtena.",
  "transcoding.job.reason.scratchUnavailable":
    "Pracovní složku Scryeru pro překódování nelze použít.",
  "transcoding.job.reason.waitingForScratchSpace":
    "Čeká se na volné místo v pracovní složce Scryeru pro překódování.",
  "transcoding.job.reason.passEnd.stopTimedOut":
    "Kódování opakovaně selhávalo: ffmpeg se po pokynu nezastavil. Pracovní uzel nepřevezme jiné kódování, dokud neskončí.",
  "transcoding.job.reason.sourceInterlaced":
    "Zdrojové video je prokládané a překódování zatím neodstraňuje prokládání, proto úloha nebyla spuštěna.",
  "transcoding.job.reason.sourceInterlacedOrder":
    "Zdrojové video je prokládané ({{order}}) a překódování zatím neodstraňuje prokládání, proto úloha nebyla spuštěna.",
  "transcoding.job.reason.sourceInterlacedCounted":
    "Zdrojové video je prokládané: {{interlaced}} z {{pictures}} přečtených snímků je prokládaných. Překódování zatím neodstraňuje prokládání, proto úloha nebyla spuštěna.",
  "transcoding.job.reason.sourceScanUnknown":
    "Analýza nepřečetla snímky zdrojového videa, takže nelze určit, zda jsou prokládané. Rozhodne to nová analýza souboru.",
  "transcoding.job.reason.sourceScanUnknownCodec":
    "Analýza nepřečetla snímky zdrojového videa {{codec}}, takže nelze určit, zda jsou prokládané. Rozhodne to nová analýza souboru.",
  "transcoding.job.fieldOrder.topFirst": "horní půlsnímek první",
  "transcoding.job.fieldOrder.bottomFirst": "dolní půlsnímek první",
  "transcoding.job.reason.waitingForScratchSpaceBytes":
    "Čeká se na volné místo v pracovní složce Scryeru pro překódování: volno {{available}}, potřeba {{required}}.",
  "transcoding.job.reason.notFound": "Úloha překódování už neexistuje.",
  "transcoding.job.reason.mediaFileNotFound": "Mediální soubor už neexistuje.",
  "transcoding.job.reason.profileNotFound": "Profil překódování už neexistuje.",
  "transcoding.job.reason.alreadyQueued":
    "Tento soubor už má překódování, které ještě neskončilo.",
  "transcoding.job.reason.queueFull":
    "Fronta překódování je plná. Počkejte, až úlohy ve frontě skončí.",
  "transcoding.job.reason.queueFullMax":
    "Fronta překódování je plná: pojme nejvýše {{max}} neukončených úloh.",
  "transcoding.job.reason.executorUnavailable":
    "Tento profil zatím nemůže spustit žádný pracovní uzel ani hostitel překódování.",
  "transcoding.job.reason.sourceNotAnalyzed":
    "Soubor zatím nebyl analyzován, takže jeho stopy nejsou známé. Nejprve ho analyzujte.",
  "transcoding.job.reason.sourceFormatUnsupported":
    "Překódování nedokáže číst kontejner tohoto souboru.",
  "transcoding.job.reason.nothingToChange":
    "Profil kopíruje video i všechny zvukové stopy a soubor už je ve formátu Matroska, takže překódování by nic nezměnilo.",
  "transcoding.job.reason.attachmentsWithoutSideTrack":
    "Soubor má přílohy a překódování je z tohoto kontejneru nedokáže přenést.",
  "transcoding.job.reason.settingUnsupported":
    "Profil požaduje nastavení, které překódování zatím neumí provést.",
  "transcoding.job.reason.settingUnsupportedNamed":
    "Profil požaduje nastavení, které překódování zatím neumí provést: {{setting}}.",
  "transcoding.job.reason.stateConflict":
    "Úloha překódování je ve stavu, který to neumožňuje.",
  "transcoding.job.reason.scratchPathOutside":
    "Zaznamenaná pracovní cesta leží mimo pracovní složku Scryeru pro překódování, proto nebyla smazána.",
  "transcoding.job.reason.retryUnsupportedSubject":
    "Kopii z importu disku zařadí znovu jeho import, ne tato akce.",
  "transcoding.job.reason.destinationTakenAt":
    "Na {{destination}}, kam by měl překódovaný soubor přijít, už je jiný soubor. Nic nebylo přepsáno.",
  "transcoding.job.reason.waitingForFfmpegFix":
    "Pracovní uzel by úlohu mohl spustit, ale jeho ffmpeg je starší než vydání, které úloha potřebuje. Aktualizujte ffmpeg na pracovním uzlu.",
  "transcoding.job.reason.placementWaitingForSpace":
    "Překódovaný soubor je ověřený a zachovaný, ale svazek knihovny pro něj zatím nemá místo.",
  "transcoding.job.reason.placementWaitingForSpaceBytes":
    "Překódovaný soubor je ověřený a zachovaný, ale svazek knihovny má volno {{available}} a soubor potřebuje {{required}}.",
  "transcoding.job.reason.placementWaitingForSpaceNeeds":
    "Překódovaný soubor je ověřený a zachovaný, ale svazek knihovny zatím nemá potřebných {{required}}.",
  "transcoding.job.reason.placementWaiting":
    "Překódovaný soubor je ověřený a zachovaný, ale zatím se ho nepodařilo umístit do knihovny. Originál zůstal beze změny.",
  "transcoding.job.reason.placementRetryAt":
    "Scryer to zkusí znovu nejpozději {{time}}.",
  "transcoding.job.reason.placementAttempts": "Dosavadní pokusy: {{attempts}}.",
  "transcoding.job.reason.pausedByOperator": "Pozastaveno administrátorem.",
  "transcoding.job.reason.pausedBySchedule":
    "Pozastaveno mimo plán překódování.",
  "transcoding.job.reason.pausedByPauseSwitch":
    "Pozastaveno, protože překódování je pozastavené.",
  "transcoding.job.reason.waitingForSchedule":
    "Čeká, až to plán překódování dovolí.",
  "transcoding.job.reason.waitingForPauseSwitch":
    "Čeká na obnovení překódování.",
  "transcoding.job.reason.waitingForWorker": "Čeká na připojení workeru.",
  "transcoding.job.reason.waitingForFreeWorker": "Čeká na volný worker.",
  "transcoding.job.reason.waitingForCapableWorker":
    "Čeká na worker s kodérem profilu.",
  "transcoding.job.reason.waitingForTenBitEncoder":
    "Čeká se na worker, jehož kodér zapisuje 10bitové video.",
  "transcoding.job.reason.waitingForDolbyVisionEncoder":
    "Čeká se na worker, jehož ffmpeg zapisuje Dolby Vision kodérem profilu.",
  "transcoding.job.reason.waitingForNewerWorker":
    "Čeká se na worker dost nový na to, aby tuto úlohu spustil.",
  "transcoding.job.reason.attachmentsLost":
    "Zakódovanému souboru chybí přílohy, které má zdroj.",
  "transcoding.job.reason.guardBitDepth":
    "Kodér nedokáže pro tento zdroj zapsat bitovou hloubku z profilu.",
  "transcoding.job.reason.guardFilter":
    "FFmpeg na workeru nemá filtr, který kódování potřebuje.",
  "transcoding.job.reason.guardSubtitle":
    "FFmpeg pracovního uzlu nedokáže převést stopu titulků, kterou kódování potřebuje.",
  "transcoding.job.reason.waitingInQueue": "Čeká na dřívější úlohy.",
  "transcoding.job.reason.waitingForWorkerReturn":
    "Čeká na opětovné připojení svého workeru.",
  "transcoding.job.reason.waitingAfterSshHostRun":
    "Čeká na nové spuštění. {{reason}}",
  "transcoding.job.reason.sshHostRunNotHeld":
    "Čeká na nové spuštění: poslední běh na SSH hostiteli se nepodařilo spustit nebo ztratil spojení s hostitelem.",
  "transcoding.job.reason.waitingForSourceForward":
    "Čeká na hostitele, který dokáže číst jeho zdroj. SSH hostitelé, kteří nemohou otevřít přesměrování, spouštějí jen úlohy, jejichž zdroj je na nich namapován.",
  "transcoding.job.reason.notWorthEncoding":
    "Překódovaný soubor není menší než originál, proto nebyl přidán do knihovny.",
  "transcoding.job.reason.outputRejected":
    "Překódovaný soubor neprošel ověřením, proto nebyl přidán do knihovny.",
  "transcoding.job.reason.outputTrackMismatch":
    "Hotový soubor neprošel kontrolou proti zdroji, proto nebyl přidán do knihovny. Originál zůstal zachován.",
  "transcoding.job.outputCheck.tracks":
    "Hotový soubor má {{output}} stop, ale zdroj jich má {{source}}.",
  "transcoding.job.outputCheck.start":
    "Zdrojový datový proud {{stream}} začíná v hotovém souboru v {{output}} ms, ale ve zdroji v {{source}} ms.",
  "transcoding.job.outputCheck.end":
    "Zdrojový datový proud {{stream}} končí v hotovém souboru v {{output}} ms, ale ve zdroji v {{source}} ms.",
  "transcoding.job.outputCheck.packets":
    "Video zdrojového datového proudu {{stream}} nemá v hotovém souboru žádné snímky.",
  "transcoding.job.outputCheck.segments":
    "V hotovém souboru chybí zakódovaný úsek videa {{source}}; spojeno bylo {{output}} úseků.",
  "transcoding.job.outputCheck.content":
    "Zdrojový datový proud {{stream}} byl zkopírován, ale jeho pakety od {{source}} ms ve zdroji se liší od paketů v {{output}} ms v hotovém souboru.",
  "transcoding.job.outputCheck.contentMissing":
    "Zdrojový datový proud {{stream}} byl zkopírován, ale jeho pakety od {{source}} ms ve zdroji v hotovém souboru chybí.",
  "transcoding.job.outputCheck.turn":
    "Obraz zdroje je otočený o {{source}}°, ale video hotového souboru je otočené o {{output}}°.",
  "transcoding.job.outputCheck.turnLost":
    "Obraz zdroje je otočený o {{source}}°, ale video hotového souboru toto otočení ztratilo.",
  "transcoding.job.reason.placementFailed":
    "Překódovaný soubor se nepodařilo umístit do knihovny. Originál zůstal beze změny.",
  "transcoding.job.reason.destinationTaken":
    "Na místě překódovaného souboru už je jiný soubor. Nic nebylo přepsáno.",
  "transcoding.job.reason.originalNotChosen":
    "Profil kvality nemá pro originál zvolené ponechání ani smazání, proto originál zůstal beze změny.",
  "transcoding.job.reason.episodeUnlinked":
    "Soubor už není propojen s žádnou epizodou, proto překódování nebylo umístěno a originál zůstal beze změny.",
  "transcoding.job.reason.diedWithScryer":
    "Scryer se zastavil, zatímco toto překódování sám prováděl, proto nebylo spuštěno znovu.",
  "transcoding.job.reason.waitingAfterLostRun":
    "Jeho poslední běh se ztratil kvůli hostiteli nebo spojení, takže další běh chvíli počká.",
  "transcoding.job.reason.waitingAfterLostRunCounted":
    "Jeho poslední běh se ztratil kvůli hostiteli nebo spojení ({{count}} za sebou), takže další běh chvíli počká.",
  "transcoding.job.reason.runsKeptBeingLost":
    "Jeho běhy se opakovaně ztrácely kvůli hostiteli nebo spojení, aniž by dokončily nové segmenty, takže překódování skončilo.",
  "transcoding.job.reason.runsKeptBeingLostCounted":
    "Jeho běhy se {{count}}× za sebou ztratily kvůli hostiteli nebo spojení, aniž by dokončily nové segmenty, takže překódování skončilo.",
  "transcoding.job.reason.workerAwayTooLong":
    "Jeho pracovní uzel byl pryč déle, než Scryer čeká, takže se překódování vrátilo do fronty pro jiný uzel.",
  "transcoding.job.reason.workerAwayTooLongFor":
    "Jeho pracovní uzel byl pryč déle než {{minutes}} min, takže se překódování vrátilo do fronty pro jiný uzel.",
  "transcoding.job.reason.diedWithScryerCounted":
    "Scryer se {{count}}× zastavil během kroku, který provádí sám ({{phase}}), takže překódování nebylo znovu spuštěno.",
  "transcoding.job.reason.runPanicked":
    "Překódování se zastavilo kvůli vnitřní chybě Scryeru.",
  "transcoding.job.reason.ffmpegCrashed":
    "ffmpeg během kódování spadl, proto se překódování nezkoušelo znovu. Originál zůstal beze změny.",
  "transcoding.job.reason.discSeamCheckFailed":
    "Dvě části filmu z disku se nespojily čistě, proto nevznikl žádný soubor filmu. Disk zůstal beze změny.",
  "transcoding.job.reason.discTrackMismatch":
    "Jedna část filmu z disku nemá stejné stopy jako zbytek, proto nevznikl žádný soubor filmu. Disk zůstal beze změny.",
  "transcoding.job.reason.discSourceChanged":
    "Videosoubory disku se po zařazení úlohy změnily, proto nevznikl žádný soubor filmu. Import čeká na kontrolu.",
  "transcoding.job.reason.discAppendFailed":
    "Přidání části filmu z disku do souboru filmu selhalo. Disk zůstal beze změny.",
  "transcoding.job.reason.discDolbyVisionNotCarried":
    "Film z disku má Dolby Vision, které nebylo možné přenést do souboru filmu: jeho vrstvy nešlo spojit, nebo profil překódování převádí jen zvuk. Soubor filmu nevznikl. Disk zůstal beze změny.",
  "transcoding.job.reason.dolbyVisionSourceUnsupported":
    "Dolby Vision tohoto souboru nelze přenést do tohoto kódování. Profily Dolby Vision 7 a 8 v HEVC lze přenést do AV1 i HEVC, profil 5 jen do HEVC. Vyberte profil překódování, který zachová HDR a Dolby Vision vynechá.",
  "transcoding.job.reason.dolbyVisionSettingUnsupported":
    "Tento soubor má Dolby Vision, které přenese jen 10bitové softwarové kódování (SVT-AV1 nebo libaom pro AV1, x265 pro HEVC), a nastavení profilu překódování to vylučuje.",
  "transcoding.job.reason.dolbyVisionLost":
    "Překódovaný soubor přišel o Dolby Vision zdroje, proto nebyl přidán do knihovny.",
  "transcoding.job.reason.dolbyVisionNeedsMasteringDisplay":
    "x265 zapíše Dolby Vision tohoto souboru jen s údaji o masteringovém displeji HDR10, a zdroj je nemá. Originál zůstal zachován. Vyberte pro tento titul profil překódování, který zachová HDR a Dolby Vision vynechá, nebo profil, který kóduje AV1.",
  "transcoding.job.reason.guardDolbyVision":
    "Kodér neumí zapsat Dolby Vision: zapisují ho jen SVT-AV1, libaom a x265, a to v 10 bitech.",
  "transcoding.job.phase.encoding": "Kódování",
  "transcoding.job.phase.assembling": "Spojování částí",
  "transcoding.job.phase.placing": "Ověřování a umísťování",
  "transcoding.job.phase.appending": "Přidávání částí disku",
  "transcoding.job.source.mapped":
    "Čte zdroj z úložiště namapovaného na hostiteli workeru.",
  "transcoding.job.source.link": "Čte zdroj přes spojení.",
  "transcoding.job.source.linkFallback": "Čte zdroj přes spojení: {{reason}}",
  "transcoding.job.sourceFallback.invalid": "namapovaná cesta není použitelná",
  "transcoding.job.sourceFallback.inScratch":
    "namapovaná cesta leží v pracovní složce workeru",
  "transcoding.job.sourceFallback.notFound": "namapovaný soubor nebyl nalezen",
  "transcoding.job.sourceFallback.notAFile": "namapovaná cesta není soubor",
  "transcoding.job.sourceFallback.permissionDenied":
    "worker nesmí namapovaný soubor číst",
  "transcoding.job.sourceFallback.sizeDiffers":
    "velikost namapovaného souboru se liší",
  "transcoding.job.sourceFallback.sampleDiffers":
    "obsah namapovaného souboru se liší",
  "transcoding.job.sourceFallback.ioError":
    "čtení namapovaného souboru selhalo",
  "transcoding.job.sourceFallback.timedOut":
    "čtení namapovaného souboru trvalo příliš dlouho",
  "transcoding.job.sourceFallback.readFailed":
    "čtení namapovaného souboru selhalo během průchodu",
  "transcoding.job.sourceFallback.failedEarlier":
    "namapovaný soubor selhal v dřívějším průchodu",
  "transcoding.job.sourceFallback.sourceUnreadable":
    "Scryer nemohl zdroj přečíst, aby ho ověřil",
  "transcoding.job.sourceFallback.proofMalformed":
    "uložený důkaz obsahu zdroje je poškozený",
  "activity.importFilter.pending": "Čeká",
  "activity.importFilter.blocked": "Blokováno",
  "activity.importFilter.failed": "Selhalo",
  "activity.activityFilter.downloading": "Stahuje se",
  "activity.activityFilter.queued": "Ve frontě",
  "activity.activityFilter.paused": "Pozastaveno",
  "activity.activityFilter.postProcessing": "Zpracování po stažení",
  "activity.activityFilter.seeding": "Seeduje se",
  "activity.activityFilter.warning": "Varování",
  "activity.historyFilter.all": "Vše",
  "activity.scryerSubmitted": "Odesláno do Scryeru",
  "activity.selectAllImportItems": "Vybrat všechny položky importu",
  "activity.selectImportItem": "Vybrat položku importu",
  "activity.selectedImportCount": "Vybráno: {{count}}",
  "activity.importEmpty": "Žádné položky importu.",
  "activity.activityEmpty": "Žádná aktivní stahování.",
  "activity.queueStale":
    "Data fronty jsou zastaralá; zobrazuje se poslední úspěšné obnovení.",
  "queue.title": "Titul",
  "queue.client": "Klient",
  "queue.status": "Stav",
  "queue.source": "Zdroj",
  "queue.progress": "Postup",
  "queue.size": "Velikost",
  "queue.state.queued": "Ve frontě",
  "queue.state.downloading": "Stahuje se",
  "queue.state.verifying": "Ověřuje se",
  "queue.state.repairing": "Opravuje se",
  "queue.state.extracting": "Rozbaluje se",
  "queue.state.postProcessing": "Zpracování po stažení",
  "queue.state.paused": "Pozastaveno",
  "queue.state.completed": "Dokončeno",
  "queue.state.importedSeeding": "Importováno · Seeduje se",
  "queue.state.importing": "Importuje se",
  "queue.state.importPending": "Import čeká",
  "queue.state.waitingForDiskSpace": "Čeká se na místo na disku",
  "activity.refreshTimedOut": "Obnovení vypršelo",
  "activity.refreshBehind":
    "Obnovení fronty nedosáhlo nejnovější aktualizace. Zkuste to znovu.",
  "activity.retry": "Zkusit znovu",
  "activity.loadMore": "Načíst další",
  "activity.staleData":
    "Zobrazuje se poslední úspěšný výsledek. Obnovení selhalo.",
  "activity.countUnknown":
    "Počet importů vyžadujících pozornost zatím není k dispozici",
  "activity.runningJobs": "Probíhající dlouhé úlohy: {{count}}",
  "activity.countStale":
    "Počet importů vyžadujících pozornost může být zastaralý",
  "queue.state.importBlocked": "Import blokován",
  "queue.state.warning": "Varování",
  "queue.state.failed": "Selhalo",
  "queue.state.ignored": "Ignorováno",
  "queue.state.unknown": "Neznámý",
  "queue.retryImportNow": "Opakovat import nyní",
  "queue.retryImportNowSuccess": "Import se brzy spustí.",
  "queue.retryImportNowFailed": "Opakování importu se nezdařilo.",
  "queue.manualImport": "Ruční import",
  "queue.manualImporting": "Zařazování do fronty…",
  "queue.transfer.copying": "Kopírování",
  "queue.transfer.extracting": "Rozbalování",
  "queue.transfer.finalizing": "Dokončování",
  "queue.manualImportQueued": "Ruční import zařazen do fronty.",
  "queue.manualImportFailed": "Ruční import se nezdařil.",
  "queue.manualImportMultipleEpisodes": "Více epizod v tomto souboru",
  "queue.manualImportMultipleEpisodesLabel":
    "Přiřadit tomuto souboru více epizod",
  "queue.manualImportApplySuggestions": "Použít návrhy na vše",
  "queue.manualImportApplySuggestionsSelected": "Použít návrhy na vybrané",
  "queue.manualImportSelectAll": "Vybrat vše",
  "queue.manualImportSelectNone": "Zrušit výběr",
  "queue.manualImportSelectInvert": "Obrátit výběr",
  "queue.manualImportSelectMatching": "Vybrat odpovídající",
  "queue.manualImportSelectMatchingLabel": "Název souboru obsahuje…",
  "queue.manualImportSelectedCount": "Vybráno: {{count}}",
  "queue.manualImportSkipSelected": "Přeskočit vybrané",
  "queue.manualImportAssignSelected": "Přiřadit cíl vybraným…",
  "queue.manualImportVerdict.UPGRADE": "Vylepšení",
  "queue.manualImportVerdict.EQUAL": "Stejná kvalita",
  "queue.manualImportVerdict.DOWNGRADE": "Zhoršení",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "Nový soubor",
  "queue.manualImportVerdictEstimated": "odhad",
  "queue.removeFailed": "Odebrání se nezdařilo",
  "queue.manualImportTooltip":
    "Ruční import je dostupný pro položky fronty vyžadující pozornost.",
  "queue.releaseTitle": "Vydání",
  "queue.blockReason": "Důvod blokace",
  "queue.blockReasonFallbackUnassigned":
    "Automatický import nedokázal určit titul v knihovně. Pro pokračování přiřaďte titul.",
  "queue.blockReasonFallbackEpisodic":
    "Automatický import nedokázal jednoznačně určit řadu a epizodu. Otevřete Ruční import a přiřaďte správnou řadu a epizodu.",
  "queue.blockReasonFallbackReview":
    "Automatický import vyžaduje kontrolu obsluhy. Otevřete Ruční import a potvrďte přiřazení souboru pro pokračování.",
  "queue.seeding.stateSeeding": "Seeduje se",
  "queue.seeding.stateGoalMet": "Cíl seedování splněn",
  "queue.seeding.stateHeldPrivate": "Seeduje se · soukromý",
  "queue.seeding.stateNeverRemove": "Seeduje se natrvalo",
  "queue.seeding.ratio": "Poměr {{value}}",
  "queue.seeding.seedTime": "Seedováno {{value}}",
  "queue.seeding.private": "Soukromý tracker",
  "queue.seeding.privateTooltip":
    "Soukromý tracker. Scryer tento torrent sám od sebe z klienta neodebere, pokud není splněn cíl profilu seedování.",
  "queue.errorCode": "Chybový kód",
  "queue.showDetails": "Zobrazit podrobnosti",
  "queue.hideDetails": "Skrýt podrobnosti",
  "queue.assignTitle": "Přiřadit titul",
  "queue.reassignTitle": "Změnit titul",
  "queue.assignTitleTitle": "Přiřadit titul ke stažení",
  "queue.assignTitleDescription":
    "Zvolte titul v knihovně, ke kterému toto blokované stažení patří. Scryer po přiřazení znovu zkontroluje import.",
  "queue.assignTitlePlaceholder": "Hledat tituly...",
  "queue.assignTitleResults": "Odpovídající tituly",
  "queue.assignTitleEmpty": "Nebyly nalezeny žádné odpovídající tituly.",
  "queue.assignTitleSearchHint": "Zadejte název titulu pro vyhledání…",
  "queue.assignTitleQueued": "Titul přiřazen. Import bude znovu vyhodnocen.",
  "queue.assignTitleFailed": "Přiřazení titulu se nezdařilo.",
  "queue.assignTitleBeforeImport":
    "Před spuštěním ručního importu přiřaďte titul.",
  "queue.ignore": "Ignorovat",
  "queue.dismissImportWarning": "Zavřít varování — pokračovat v seedování",
  "queue.resumeImportTracking": "Obnovit sledování importu",
  "queue.state.importDismissed": "Varování importu zavřeno",
  "activity.importFilter.dismissed": "Zavřená varování",
  "queue.importTrackingFailed": "Sledování importu se nepodařilo změnit.",
  "queue.importDismissedSuccess":
    "Varování zavřeno. Položka v klientovi pro stahování, seedování i soubory zůstaly beze změny. Sledování obnovíte v Zavřených varováních.",
  "queue.importTrackingResumed":
    "Sledování importu obnoveno. Běžné kontroly importu stále platí.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "Zavřít lze jen zablokovaný import a obnovit jen zavřený import. Obnovte frontu a zkuste to znovu.",
  "queue.ignoreSuccess": "Stažení ignorováno.",
  "queue.ignoreFailed": "Ignorování stažení se nezdařilo.",
  "queue.releaseHeldSources": "Uvolnit zadržené zdroje",
  "queue.releaseHeldSourcesConfirmTitle": "Uvolnit zadržené zdroje?",
  "queue.releaseHeldSourcesConfirmDescription":
    "{{download}} v klientovi {{client}} dokončil import, ale jeho zdroje jsou stále zadržené. Uvolnění zruší zadržení u každého importu tohoto stažení. Dočasné extrakční složky se odstraní pouze tehdy, pokud byl importován každý videosoubor v nich a nic jiného je nepoužívá.",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}} je nastaven na odebírání dokončených stažení. Jakmile Scryer potvrdí import, toto stažení a jeho soubory budou z klienta pro stahování odebrány.",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}} je nastaven na ponechání dokončených stažení, takže toto stažení zůstane v klientovi pro stahování.",
  "queue.releaseHeldSourcesSuccess": "Zadržené zdroje byly uvolněny.",
  "queue.releaseHeldSourcesFailed": "Uvolnění zadržených zdrojů se nezdařilo.",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "Zdroje jsou zadrženy kvůli titulkům, které stále vyžadují pozornost. Uvolnění přestane na ně čekat a odstraní varování.",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "Zdroje jsou zadrženy, protože odstranění souborů nahrazených tímto importem se nedokončilo.",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "Rozbalení archivu u tohoto stažení selhalo a jeho nerozbalené archivy nikdy nebyly importovány. Uvolnění označí stažení jako importované, což klientovi pro stahování umožní ho odebrat, ale pouze pokud je prokázáno, že byl importován každý soubor, který mělo obsahovat; vše, co nebylo nikdy importováno, bude odstraněno spolu s ním.",
  "queue.releaseHeldSourcesReasonUnknown":
    "Scryer nemá záznam o důvodu zadržení těchto zdrojů. Uvolnění označí stažení jako importované, což klientovi pro stahování umožní ho odebrat, ale pouze pokud je prokázáno, že byl importován každý soubor, který mělo obsahovat; vše v něm, co nebylo nikdy importováno, bude odstraněno spolu s ním.",
  "queue.releaseHeldSourcesTitles": "Toto vydání zahrnuje: {{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}} odebírá dokončená stažení, jakmile jsou splněny jejich požadavky na seedování. Jakmile Scryer potvrdí import, toto stažení a jeho soubory budou odebrány po dokončení seedování.",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "Scryer nedokázal určit, co {{client}} udělá s tímto stažením po uvolnění.",
  "queue.releaseHeldSourcesAwaitingImport":
    "Zadržené zdroje byly uvolněny. Stažení není plně importováno, takže se vrátilo k importu a nic nebylo odstraněno.",
  "queue.releaseHeldSourcesNotSettled":
    "Zadržené zdroje byly uvolněny, ale stažení se nepodařilo aktualizovat. Pro dokončení uvolněte znovu.",
  "queue.releaseHeldSourcesUnproven":
    "Zadržené zdroje byly uvolněny, ale nic neprokazuje, že byl importován každý soubor stažení, takže nebylo označeno jako importované a nic nebylo vyčištěno. Zbytek importujte nebo jej odstraňte sami.",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "Zadržené zdroje byly uvolněny, ale stažení nebylo vyřešeno a nic nebylo vyčištěno.",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "Některé dočasné extrakční složky byly zachovány: {{reasons}}.",
  "queue.releaseHeldSourcesPreservedNotOwned":
    "vlastnictví se nepodařilo potvrdit",
  "queue.releaseHeldSourcesPreservedUnsafe": "neočekávaný nebo nečitelný obsah",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo":
    "obsahuje video, které nikdy nebylo importováno",
  "queue.releaseHeldSourcesPreservedInUse": "stále potřebné pro jiný import",
  "queue.releaseHeldSourcesPreservedUnverified":
    "importované soubory se nepodařilo potvrdit",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "odstranění se nezdařilo",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "nebylo prokázáno, že stažení bylo importováno",
  "queue.releaseHeldSourcesPreservedLookupIncomplete":
    "ne každou složku se podařilo zkontrolovat",
  "queue.markFailedSearchAgain": "Zablokovat, smazat data a vyhledat znovu",
  "queue.markFailedOnly": "Zablokovat a smazat data",
  "queue.markFailedSearchSuccess":
    "Zablokování a odstranění dat vyžádáno; nové získání povoleno.",
  "queue.markFailedOnlySuccess":
    "Zablokování a odstranění dat vyžádáno bez nového získání.",
  "queue.markFailedFailed": "Označení stažení jako selhané se nezdařilo.",
  "queue.bulkIgnoreSuccess": "Ignorováno stažení: {{count}}.",
  "queue.bulkIgnorePartial":
    "Ignorováno stažení: {{count}}; selhalo: {{failed}}.",
  "queue.bulkIgnoreFailed": "Ignorování vybraných stažení se nezdařilo.",
  "queue.pause": "Pozastavit",
  "queue.pauseSuccess": "Stažení pozastaveno.",
  "queue.pauseFailed": "Pozastavení stažení se nezdařilo.",
  "queue.resume": "Pokračovat",
  "queue.resumeSuccess": "Stažení pokračuje.",
  "queue.passwordRetryAccepted": "Heslo aktualizováno a opakování přijato.",
  "queue.passwordRetryRefused":
    "Klient pro stahování opakování odmítl. Stažení bylo zachováno.",
  "queue.passwordRetryUncertain":
    "Výsledek opakování je nejistý. Stažení je zachováno, dokud se čeká na sesouhlasení; další opakování nebylo odesláno.",
  "queue.passwordRetryFailed":
    "Opakování s heslem se nepodařilo spustit. Obnovte úlohu a zkontrolujte její aktuální stav.",
  "queue.resumeFailed": "Pokračování stažení se nezdařilo.",
  "queue.deleting": "Mazání…",
  "queue.deleteQueued": "Odebrání z klienta pro stahování zařazeno do fronty.",
  "queue.deleteFailed":
    "Odebrání stažení z klienta pro stahování se nezdařilo.",
  "queue.removeFromDownloader": "Odebrat z klienta pro stahování",
  "queue.deleteConfirmTitle": "Odebrat z klienta pro stahování",
  "queue.deleteConfirmDescription":
    "Odebrat toto stažení z klienta pro stahování? Po potvrzení odebrání klientem bude ignorováno.",
  "queue.bulkDeleteQueued":
    "Odebrání z klienta pro stahování zařazeno do fronty: {{count}} stažení.",
  "queue.bulkDeletePartial":
    "Odebrání zařazeno do fronty: {{count}} stažení; selhalo: {{failed}}.",
  "queue.bulkDeleteFailed": "Smazání vybraných stažení se nezdařilo.",
  "queue.bulkDeleteConfirmTitle": "Odebrat vybraná z klienta pro stahování",
  "queue.bulkDeleteConfirmDescription":
    "Odebrat vybraná stažení z klienta pro stahování: {{count}}? Jejich soubory zůstanou na disku. Po úspěšném odebrání budou ignorována.",
  "queue.removeDialog.deleteFiles": "Smazat stažené soubory",
  "queue.removeDialog.filesDeleted":
    "Klient pro stahování smaže spolu se stažením i jeho soubory.",
  "queue.removeDialog.filesKept":
    "Soubory stažení zůstanou na disku. Odebere se jen záznam v klientovi pro stahování.",
  "queue.seedingWarning.unmet":
    "Tento torrent nesplnil cíl seedování. Jeho odebráním se seedování hned ukončí.",
  "queue.seedingWarning.unknown":
    "Scryer nedokáže zjistit, zda tento torrent splnil cíl seedování. Jeho odebráním se seedování hned ukončí.",
  "queue.markFailedConfirmDescription":
    "Vydání se přidá na blocklist a klient pro stahování smaže toto stažení i jeho soubory.",
  "queue.manualUnavailableForResult":
    "Ruční fronta pro tento výsledek není dostupná.",
  "queue.belowMinimumSeeders":
    "Příliš málo seederů pro minimum tohoto indexeru.",
  "importHistory.retry": "Opakovat import",
  "importHistory.retryHelp":
    "Znovu vyhodnotit existující stažené soubory podle aktuálního titulu a profilu kvality.",
  "importHistory.retryWithPassword": "Opakovat s heslem",
  "importHistory.passwordRequired": "Vyžadováno heslo",
  "importHistory.passwordPlaceholder": "Heslo archivu",
  "importHistory.showPassword": "Zobrazit heslo",
  "importHistory.hidePassword": "Skrýt heslo",
  "importHistory.retrySuccess": "Opakování importu bylo spuštěno",
  "system.title": "Stav systému",
  "system.diagnosticsBundle.download": "Stáhnout diagnostický balíček",
  "system.diagnosticsBundle.preparing": "Připravuje se diagnostika…",
  "system.diagnosticsBundle.helper":
    "Protokoly, metriky a přehled nastavení v jednom souboru pro správce projektu. Balíček je podle možností očištěn a lze jej bezpečně sdílet v tiketu na Discordu, sdílení v issues na GitHubu nebo ve veřejných kanálech Discordu se však nedoporučuje.",
  "system.diagnosticsBundle.failed":
    "Diagnostický balíček se nepodařilo stáhnout.",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "Pro stažení diagnostiky se znovu přihlaste.",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "Stažení diagnostiky vyžaduje oprávnění k systémovým nastavením.",
  "system.diagnosticsBundle.refusal.failed":
    "Diagnostický balíček se nepodařilo vytvořit. Podrobnosti najdete v protokolu serveru.",
  "system.jobsTitle": "Úlohy",
  "system.auditTitle": "Audit",
  "system.auditLoaded": "Protokol auditu načten.",
  "system.auditEmpty": "Nebyly nalezeny žádné auditní události.",
  "system.auditTarget": "Cíl",
  "system.auditStream": "Proud",
  "system.loaded": "Stav systému načten.",
  "system.notReady": "Služba není připravena.",
  "system.serviceReady": "Služba připravena",
  "system.monitoredTitlesLabel": "Sledované tituly",
  "system.dbPathLabel": "Cesta k DB",
  "system.totalTitlesLabel": "Celkem titulů",
  "system.usersLabel": "Uživatelé",
  "system.facetLabel": "Oblasti",
  "system.recentEventSample": "Ukázka nedávných událostí",
  "system.sourcesTitle": "Zdroje dat",
  "system.sourcesSupport":
    "Pokud vám tyto služby pomáhají s vaší knihovnou, zvažte prosím jejich podporu darem, pokud můžete.",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "Známí uživatelé",
  "settings.user": "Uživatel",
  "settings.createUser": "Vytvořit uživatele",
  "settings.username": "Uživatelské jméno",
  "settings.password": "Heslo",
  "settings.passwordMinLengthError":
    "Heslo je příliš krátké. Minimální počet znaků: {{min}}.",
  "settings.permissions": "Oprávnění",
  "settings.noUsers": "Nebyli načteni žádní uživatelé.",
  "settings.temporaryPassword": "Dočasné heslo",
  "settings.resetPassword": "Obnovit heslo",
  "settings.setTemporaryPassword": "Nastavit dočasné heslo",
  "settings.temporaryPasswordHelp":
    "Uživatel musí toto heslo po místním přihlášení nahradit. Zašlete ho bezpečným kanálem mimo tento systém.",
  "settings.passwordChangeRequired": "Je vyžadována změna hesla",
  "settings.temporaryPasswordResetTitle": "Nastavit dočasné heslo?",
  "settings.temporaryPasswordResetDescription":
    "Tím se zruší aktivní relace uživatele {{name}} a po místním přihlášení si bude muset zvolit nové heslo.",
  "settings.apiKey": "Klíč API",
  "settings.existingIndexers": "Existující indexery",
  "settings.indexerProvider": "Poskytovatel",
  "settings.indexerInteractiveSearch": "Interaktivní",
  "settings.indexerAutoSearch": "Automatické",
  "settings.indexerStatus": "Stav",
  "settings.indexerDisabledUntil": "Vypnuto do {{time}}",
  "settings.indexerCoolingDownUntil": "Zpomaleno · obnoví se {{time}}",
  "settings.indexerCoolingDownHelp":
    "Indexer požádal Scryer o zpomalení. Vyhledávání se obnoví automaticky.",
  "settings.indexerLastError": "Chyba {{time}}",
  "settings.indexerLastSearched": "Hledáno {{time}}",
  "settings.indexerNoActivity": "Žádná aktivita",
  "settings.indexerSyncNow": "Synchronizovat nyní",
  "settings.indexerUpdate": "Aktualizovat indexer",
  "settings.indexerCreate": "Připojit indexer",
  "settings.indexerCreateNew": "Připojit indexer",
  "settings.indexerManagedParentHint":
    "Nadřazené konfigurace Prowlarr slouží pouze ke správě. Režimy vyhledávání pocházejí ze synchronizovaných podřízených indexerů.",
  "settings.indexerConfirmDiscardTitle": "Zahodit aktuální úpravy indexeru?",
  "settings.indexerConfirmDiscardDescription":
    "Aktuální úpravy indexeru budou ztraceny.",
  "settings.indexerFilterPlaceholder": "Filtrovat podle typu poskytovatele",
  "settings.noIndexersFound": "Nebyly nalezeny žádné indexery.",
  "settings.indexerConfig": "Konfigurace poskytovatele",
  "settings.indexerDynamicFieldsLoading": "Načítání polí pro tento výběr…",
  "settings.indexerDynamicFieldsError":
    "Nepodařilo se načíst pole pro tento výběr: {{error}}",
  "settings.indexerLoginChallengeLoading": "Načítání přihlašovacího obrázku…",
  "settings.indexerLoginChallengeImageAlt": "Přihlašovací obrázek",
  "settings.indexerLoginChallengeError":
    "Nepodařilo se načíst přihlašovací obrázek: {{error}}",
  "settings.indexerLoginChallengeRefresh": "Nový obrázek",
  "settings.indexerLoginChallengeRefusal.malformed":
    "Přihlašovací obrázek z pluginu se nepodařilo přečíst.",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "Tento indexer vyžaduje typ přihlašovací kontroly, který Scryer neumí zobrazit.",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "Přihlašovací obrázek je ve formátu, který Scryer nezobrazuje.",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "Přihlašovací obrázek je příliš velký na zobrazení.",
  "settings.advancedConfig": "Pokročilé",
  "settings.managedIndexerBadge": "Spravováno",
  "settings.managedByIndexer": "Spravováno indexerem {{name}}",
  "settings.managedByParent": "Spravováno nadřazeným indexerem",
  "settings.managesIndexerCount": "Spravuje indexerů: {{count}}",
  "settings.managedIndexerReadOnly":
    "Spravované indexery jsou řízeny synchronizací s nadřazeným indexerem a nelze je upravovat přímo.",
  "settings.indexerRateLimits": "Omezení četnosti požadavků",
  "settings.indexerDownloadClient": "Klient pro stahování",
  "settings.indexerDownloadClientLabel": "Klient pro stahování pro {{name}}",
  "settings.indexerDownloadClientAutomatic": "Automaticky",
  "settings.indexerDownloadClientLoading": "Načítání klientů pro stahování…",
  "settings.indexerDownloadClientLoadRetry":
    "Znovu načíst klienty pro stahování",
  "settings.indexerDownloadClientCatalogStale":
    "Možnosti klienta pro stahování mohou být zastaralé.",
  "settings.indexerDownloadClientSelectionInvalid":
    "Zvolte Automaticky nebo klienta pro stahování kompatibilního s tímto indexerem.",
  "settings.indexerDownloadClientNotApplicable": "Nevztahuje se",
  "settings.indexerDownloadClientDisabled": "Vypnuto",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}} je vypnutý. Dokud nebude zapnutý, stahování selže.",
  "settings.indexerDownloadClientChooseAutomatic": "Zvolit Automaticky",
  "settings.indexerDownloadClientInvalidOption": "Neplatné: {{name}}",
  "settings.indexerDownloadClientInvalidMissing":
    "Přiřazený klient pro stahování chybí. Zvolte platného klienta nebo Automaticky.",
  "settings.indexerDownloadClientInvalidIncompatible":
    "Přiřazený klient pro stahování není s tímto indexerem kompatibilní.",
  "settings.indexerDownloadClientInvalidUnavailable":
    "Přiřazený klient pro stahování není dostupný. Zvolte platného klienta nebo Automaticky.",
  "settings.downloadClientDeleteConfirmDescription":
    "Smazat {{name}}? Indexery přiřazené k němu se vrátí na Automaticky.",
  "settings.mfa": "MFA",
  "settings.passkey": "Přístupový klíč",
  "settings.setUp": "Nastavit",
  "settings.notSetUp": "Nenastaveno",
  "settings.resetMfa": "Obnovit ověřovací faktory",
  "settings.resetMfaConfirm":
    "Obnovit ověřovací faktory pro {{name}}? Všechny aktivní relace a registrované ověřovací faktory budou zrušeny. Uživatel bude muset znovu zadat primární přihlašovací údaje. Pokud zásady přihlašování vyžadují MFA, bude muset zaregistrovat nový přístupový klíč nebo autentikátor; jinak se jeho příští přihlášení heslem podaří i bez registrace.",
  "settings.loginEnabled": "Přihlašování zapnuto",
  "settings.loginDisabled": "Přihlašování vypnuto",
  "settings.accountOrigin.scryer": "Účet Scryer",
  "settings.accountOrigin.mediaServerLogin":
    "Vytvořeno přihlášením přes {{provider}}",
  "settings.accountOrigin.mediaServerLoginUnknown":
    "Vytvořeno přihlášením přes mediální server",
  "settings.linkedMediaServer": "Propojeno s {{provider}}",
  "settings.enableLogin": "Zapnout přihlašování",
  "settings.disableLogin": "Vypnout přihlašování",
  "settings.disableLoginConfirm":
    "Vypnout přihlašování pro {{name}}? Přihlašovací údaje a faktory zůstanou zachovány, ale stávající relace budou zrušeny.",
  "settings.rules": "Vlastní pravidla",
  "settings.noRulesFound": "Nejsou nastavena žádná vlastní pravidla.",
  "settings.trashPacksTitle": "Lokalizační balíčky TRaSH Guides",
  "settings.trashPacksHelp":
    "Balíčky odvozené z TRaSH Guides, které mění pouze skóre. Výběrem balíčku použijete jeho předdefinované zásady pro danou lokalitu.",
  "settings.trashPackFrenchConflict":
    "„{{name}}“ je již zapnutý. Před zapnutím dalšího francouzského balíčku ho vypněte.",
  "settings.ruleCreate": "Vytvořit pravidlo",
  "settings.ruleCreateNew": "Vytvořit nové pravidlo",
  "settings.ruleCopyAsCustom": "Zkopírovat jako vlastní pravidlo",
  "settings.ruleUpdate": "Aktualizovat pravidlo",
  "settings.ruleApplyTemplate": "Použít šablonu",
  "settings.ruleConfirmDiscardTitle": "Zahodit aktuální úpravy pravidla?",
  "settings.ruleConfirmDiscardDescription":
    "Aktuální úpravy pravidla budou ztraceny.",
  "settings.ruleDescription": "Popis",
  "settings.ruleRegoSource": "Zdrojový kód Rego",
  "settings.ruleAppliedFacets": "Platí pro oblasti",
  "settings.ruleAppliedFacetsHelp":
    "Ponechte prázdné pro použití na všechny typy médií.",
  "settings.ruleValidating": "Ověřování…",
  "settings.ruleValid": "Pravidlo je platné.",
  "settings.ruleValidationRequired": "Název a zdrojový kód Rego jsou povinné.",
  "settings.ruleLibrary": "Knihovna pravidel",
  "settings.ruleLibraryDescription":
    "Předpřipravená pravidla, která lze přidat jedním kliknutím. Výběrem šablony naplníte editor.",
  "settings.ruleLibraryAll": "Vše",
  "settings.scoringNavRules": "Pravidla",
  "settings.scoringNavCommunity": "Komunita",
  "settings.communityRulePacks": "Dostupné balíčky pravidel",
  "settings.communityRulePacksAllInstalled":
    "Všechny komunitní balíčky pravidel už jsou nainstalovány.",
  "settings.rulePackAuthor": "Autor",
  "settings.rulePackInstall": "Instalovat",
  "settings.rulePackInstalling": "Instalace…",
  "settings.rulePackTagFilter": "Filtr podle štítků",
  "settings.rulePackTagFilterAll": "Všechny tituly",
  "settings.ruleLibraryCommunityEmpty":
    "Nejsou dostupné žádné komunitní balíčky pravidel. Obnovte registr pluginů a zkontrolujte nové balíčky.",
  "settings.arrImportAction": "Importovat z Arr",
  "settings.ruleAiPrompt": "Výzva pro AI",
  "settings.ruleAiPromptTitle": "Vytvořit pravidlo pomocí AI",
  "settings.ruleAiPromptDescription":
    "Popište požadovaný výsledek a poté prompt zkopírujte do AI asistenta.",
  "settings.ruleAiPromptOutcome": "Požadovaný výsledek",
  "settings.ruleAiPromptOutcomePlaceholder":
    "Například: Dej 100 bodů vydáním s japonským zvukem.",
  "settings.ruleAiPromptCopy": "Zkopírovat prompt",
  "settings.ruleAiPromptCopied": "Zkopírováno",
  "settings.arrImportTitle": "Import vlastních formátů z Arr",
  "settings.arrImportSource": "Zdrojová aplikace",
  "settings.arrImportJson": "JSON vlastního formátu",
  "settings.arrImportJsonPlaceholder":
    "Vložte jeden vlastní formát nebo pole vlastních formátů.",
  "settings.arrImportReviewAction": "Zkontrolovat formáty",
  "settings.arrImportReview": "Vlastních formátů k překladu: {{count}}",
  "settings.arrImportNoFormats":
    "V tomto JSON nebyly nalezeny žádné platné vlastní formáty.",
  "settings.arrImportInvalidJson":
    "Vložte platný JSON exportovaný ze Sonarru nebo Radarru.",
  "settings.arrImportRefusalTooLarge":
    "Vložte nejvýše {{maxBytes}} bajtů JSON.",
  "settings.arrImportRefusalEmpty": "Vložte alespoň jeden vlastní formát.",
  "settings.arrImportRefusalTooMany":
    "Vložte najednou nejvýše {{maxFormats}} vlastních formátů.",
  "settings.arrImportReviewFailed":
    "Tyto vlastní formáty se nepodařilo zkontrolovat.",
  "settings.arrImportScore": "Skóre",
  "settings.arrImportScoreRequired":
    "Před překladem zadejte celočíselné skóre pro {{name}}.",
  "settings.arrImportSuggestedScore": "Navrhované skóre: {{score}}.",
  "settings.arrImportUseSuggestion": "Použít návrh",
  "settings.arrImportScoreReasonExported": "Používá skóre obsažené v exportu.",
  "settings.arrImportScoreReasonDefault":
    "Používá výchozí skóre z exportu; další volby profilu jsou dostupné níže.",
  "settings.arrImportScoreReasonPreference":
    "Název formátu vyjadřuje preferenci.",
  "settings.arrImportScoreReasonPenalty":
    "Název formátu označuje něco nežádoucího.",
  "settings.arrImportScoreReasonExtras":
    "Formát pravděpodobně označuje bonusy nebo ukázky.",
  "settings.arrImportAmbiguousScore":
    "Tento formát má více navrhovaných skóre. Zvolte skóre, které chcete použít.",
  "settings.arrImportTranslate": "Přeložit do Rego",
  "settings.arrImportTranslationFailed":
    "Překlad se nezdařil. Vložený JSON je stále dostupný ke kontrole nebo opakování.",
  "settings.arrImportResultSummary":
    "Přeloženo: {{translated}}; vypnuto k ruční opravě: {{disabled}}.",
  "settings.arrImportDraftName": "Importované vlastní formáty z Arr",
  "settings.arrImportDraftDescription":
    "Importováno z JSON vlastního formátu Arr.",
  "settings.arrImportDiagnostics": "Poznámky k překladu",
  "settings.arrImportApply": "Použít importovaný koncept",
  "settings.arrImportDialogDescription":
    "Importujte vlastní formáty ze Sonarru nebo Radarru jako pravidla hodnocení.",
  "settings.arrImportTabConnect": "Připojit",
  "settings.arrImportTabPaste": "Vložit JSON",
  "settings.arrImportBaseUrl": "Základní URL",
  "settings.arrImportApiKey": "Klíč API",
  "settings.arrImportStart": "Spustit import",
  "settings.arrImportStartAnother": "Importovat znovu",
  "settings.arrImportRunning": "Importování vlastních formátů…",
  "settings.arrImportRunFailed":
    "Import se zastavil dřív, než mohl uložit jakákoli pravidla.",
  "settings.arrImportCounts":
    "Vlastní formáty: {{total}}; uloženo {{saved}}, ke kontrole {{review}}, přeskočeno {{skipped}}, selhalo {{failed}}",
  "settings.arrImportStateSaved": "Uloženo, vypnuto",
  "settings.arrImportStateNeedsReview": "Uloženo, vypnuto, vyžaduje kontrolu",
  "settings.arrImportStateSavedFailedTranslation": "Uloženo bez převodu",
  "settings.arrImportStateSkipped": "Už existuje, přeskočeno",
  "settings.arrImportStatePending": "Čeká",
  "settings.arrImportStateFailed": "Neimportováno",
  "settings.arrImportUnmatchedProfiles":
    "Profily kvality bez stejnojmenného profilu ve Scryeru: {{names}}",
  "settings.arrImportDuplicateProfiles":
    "Názvy profilů kvality, které zdroj opakuje s různými skóre: {{names}}",
  "settings.arrImportDiagnosticAt": "{{message}} ({{location}})",
  "settings.maintainerrImportAction": "Migrovat z Maintainerru",
  "settings.maintainerrImportTitle": "Migrovat z Maintainerru",
  "settings.maintainerrImportDescription":
    "Scryer přečte skupiny pravidel běžícího Maintainerru a každou uloží jako pravidlo životního cyklu.",
  "settings.maintainerrImportBaseUrl": "URL Maintainerru",
  "settings.maintainerrImportStart": "Spustit import",
  "settings.maintainerrImportStartAnother": "Importovat znovu",
  "settings.maintainerrImportRunning": "Importování skupin pravidel…",
  "settings.maintainerrImportRunningCount":
    "Importování skupin pravidel… {{done}} z {{total}}",
  "settings.maintainerrImportRunFailed":
    "Import se zastavil dřív, než byly uloženy všechny skupiny pravidel.",
  "settings.maintainerrImportCounts":
    "Skupiny pravidel: {{total}}; uloženo {{saved}}, uloženo bez převodu {{untranslated}}, přeskočeno {{skipped}}, neimportováno {{failed}}",
  "settings.maintainerrImportStateSaved": "Uloženo, vypnuto",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "Uloženo bez převodu, vypnuto",
  "settings.maintainerrImportStateSkipped": "Už existuje, přeskočeno",
  "settings.maintainerrImportStatePending": "Čeká",
  "settings.maintainerrImportStateFailed": "Neimportováno",
  "settings.maintainerrImportSeverityError": "Nepřevedeno",
  "settings.maintainerrImportSeverityWarning": "Zkontrolovat",
  "settings.maintainerrImportDiagnostic": "{{severity}}: {{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}: {{message}} (pravidlo {{rule}})",
  "settings.maintainerrImportCode.groupInvalid":
    "Pravidla skupiny, jak je Maintainerr kombinuje, nemohou nikdy vyhovět.",
  "settings.maintainerrImportCode.groupRulesDisabled":
    "Skupina nepoužívá pravidla.",
  "settings.maintainerrImportCode.groupRulesEmpty":
    "Skupina nemá žádná pravidla.",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "Skupina má více pravidel, než pojme jedno pravidlo životního cyklu.",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "Typ média skupiny není takový, se kterým Scryer pracuje.",
  "settings.maintainerrImportCode.ruleInvalid": "Pravidlo má chybný formát.",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "Pravidlo porovnává s jinou vlastností, která chybí.",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "Pravidlo pro uživatele neuvádí žádného uživatele.",
  "settings.maintainerrImportCode.applicationUnknown":
    "Pravidlo čte aplikaci, kterou Maintainerr neuvádí, obvykle takovou, ke které není připojen.",
  "settings.maintainerrImportCode.propertyUnknown":
    "Pravidlo čte vlastnost, kterou Maintainerr neuvádí.",
  "settings.maintainerrImportCode.propertyUnmapped":
    "Pravidlo čte vlastnost, pro kterou Scryer nemá odpovídající údaj.",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "Pravidlo čte kolekce, playlisty nebo štítky mediálního serveru.",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "Pravidlo čte vlastnost, kterou Scryer má jen pro jiný typ média.",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "Porovnání v pravidle nelze ve Scryeru vyjádřit přesně.",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "Pravidlo porovnává data na rovnost, což závisí na časovém pásmu Maintainerru.",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "Pravidlo čte seznam, který Scryer má jen zčásti, způsobem, který by mohl vyhovět titulům, kterým by Maintainerr nevyhověl.",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "Pravidlo vyhovuje chybějící hodnotě, která může ve Scryeru chybět tam, kde ji Maintainerr má.",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "Pravidlo porovnává datum, které Scryer může zaznamenat jinak než Maintainerr, a to směrem, který by mohl vyhovět titulům, kterým by Maintainerr nevyhověl.",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "Pravidlo uvádí uživatele, který ve Scryeru neexistuje, a vyhovělo by každému titulu, který tento uživatel nepřehrál.",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "Skupina v Maintainerru platí pro jednu knihovnu mediálního serveru; importované pravidlo platí pro každou knihovnu Scryeru.",
  "settings.maintainerrImportCode.customValueInvalid":
    "Hodnotu pravidla nelze přečíst tak, jak ji čte Maintainerr.",
  "settings.maintainerrImportCode.actionMissing": "Skupina nemá žádnou akci.",
  "settings.maintainerrImportCode.actionUnsupported":
    "Akce skupiny nemá pro svůj typ média ve Scryeru obdobu.",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "Profil kvality skupiny není mezi profily, které uvádí Sonarr nebo Radarr.",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "Žádný profil kvality ve Scryeru nemá název profilu kvality skupiny.",
  "settings.maintainerrImportCode.sourceTooLarge":
    "Převedené pravidlo je větší, než smí být pravidlo životního cyklu.",
  "settings.maintainerrImportCode.sourceInvalid":
    "Převedené pravidlo neprošlo ověřením pravidel životního cyklu.",
  "settings.maintainerrImportCode.usernameUnknown":
    "Pravidlo uvádí uživatele, který ve Scryeru neexistuje, takže pro tohoto uživatele nevyhoví ničemu.",
  "settings.maintainerrImportCode.factApproximate":
    "Pravidlo čte údaj Scryeru, který se mírně liší od údaje Maintainerru.",
  "settings.maintainerrImportCode.actionApproximate":
    "Akce skupiny odpovídá akcím Scryeru, které se mírně liší od akcí Maintainerru.",
  "settings.arrImportDiagnosticAtCondition":
    "{{message}} (podmínka {{number}})",
  "settings.refTitle": "Referenční přehled vstupního kontextu",
  "settings.refSubtitle":
    "Kliknutím rozbalíte celý referenční přehled polí dostupných vašim pravidlům Rego.",
  "settings.refIntro":
    "Každé pravidlo dostane vstupní objekt s pěti dokumenty na nejvyšší úrovni. Váš kód Rego k nim přistupuje přes input.release, input.profile, input.context, input.builtin_score a input.file. input.file je null, když se hodnotí výsledek indexeru, a naplní se vždy, když byl analyzován samotný soubor: při kontrole importu po stažení a při opětovném hodnocení souboru, který už je v knihovně.",
  "settings.refColField": "Pole",
  "settings.refColType": "Typ",
  "settings.refColDescription": "Popis",
  "settings.refColFunction": "Funkce",
  "settings.refColReturns": "Návratová hodnota",
  "settings.refSectionRelease": "— Analyzovaná metadata vydání",
  "settings.refReleaseRawTitle":
    "Původní nerozparsovaný název vydání z indexeru",
  "settings.refReleaseQuality":
    "Zjištěná úroveň kvality, malými písmeny (např. 2160p, 1080p, 720p)",
  "settings.refReleaseSource":
    "Zdroj média podle názvu (např. WEB-DL, WEBRip, BluRay, HDTV). scryer.normalize_source vrací tvar velkými písmeny (WEBDL, WEBRIP, BLURAY)",
  "settings.refReleaseVideoCodec": "Video kodek (např. H.265, H.264, AV1)",
  "settings.refReleaseAudio":
    "Hlavní zvukový kodek (např. DDP, AAC, TRUEHD, DTSMA)",
  "settings.refReleaseAudioCodecs": "Všechny zjištěné zvukové kodeky jako pole",
  "settings.refReleaseNormalizedTokens":
    "Seřazené, normalizované tokeny vytvořené parserem vydání",
  "settings.refReleaseAudioChannels":
    "Konfigurace zvukových kanálů (např. 5.1, 7.1, 2.0)",
  "settings.refReleaseLangsAudio":
    "Kódy jazyků zvuku ISO 639-3 (např. eng, jpn). Zahrnuje jazyky, které uvedl záznam indexeru, zmrazené v okamžiku stažení vydání, a jazyky, které Scryer odvodí: značka dual-audio nebo MULTi přidá původní jazyk titulu (a eng, pokud žádný jazyk není uveden) a vydání bez označení přidá původní jazyk, pokud profil vyžaduje jazyky zvuku. Soubory naskenované, přejaté nebo importované před zachováním snímků záznamů přispívají jen tím, co je vidět z názvu a souboru",
  "settings.refReleaseIndexerLanguages":
    "Kódy jazyků zvuku ISO 639-3, které sám uvedl záznam indexeru, zmrazené v okamžiku stažení vydání. Nikdy neodvozeno z názvu; prázdné, pokud indexer nic neuvedl",
  "settings.refReleaseLangsSub": "Kódy jazyků titulků ISO 639-3",
  "settings.refReleaseIsDualAudio":
    "True, pokud název vydání obsahuje značku dual-audio",
  "settings.refReleaseIsAtmos": "True, pokud je přítomen zvuk Dolby Atmos",
  "settings.refReleaseIsDV": "True, pokud jsou zjištěna metadata Dolby Vision",
  "settings.refReleaseHasHdrFallback":
    "True, pokud parser vydání zjistí záložní vrstvu HDR",
  "settings.refReleaseDetectedHdr": "True, pokud je zjištěno HDR (jiné než DV)",
  "settings.refReleaseIsRemux": "True pro plný remux (bez překódování)",
  "settings.refReleaseIsBdDisk": "True pro zdroj Blu-ray disk",
  "settings.refReleaseStereoscopy":
    "Prezentace deklarovaná názvem vydání; null znamená neznámé",
  "settings.refSectionStereoscopy": "— Stereoskopická prezentace",
  "settings.refStereoPresentation":
    "two_d, three_d nebo mixed_2d_3d; jde o tvrzení z názvu, nikoli ověřené vlastnosti streamu",
  "settings.refStereoLayout":
    "side_by_side, top_bottom, frame_sequential, row_interleaved, column_interleaved, checkerboard nebo anaglyph; null, pokud není uvedeno, je v rozporu, nebo smíšené",
  "settings.refStereoSampling":
    "half nebo full pro side-by-side nebo top/bottom; null, pokud není známo",
  "settings.refStereoEncoding":
    "mvc, pokud je výslovně potvrzeno značkou 3D; null, pokud není známo",
  "settings.refReleaseStereoscopyTokens":
    "Kanonické stereo tokeny: stereo:two_d, stereo:three_d, stereo:mixed_2d_3d, stereo:has_3d, stereo:layout:<layout>, stereo:sampling:half/full, stereo:encoding:mvc a stereo:<field>_conflict. Prázdné znamená neznámé. Surové normalized_tokens si zachovávají svůj původní význam.",
  "settings.refReleaseRevision":
    "Číselná revize vydání: 0 pro originál, 1 pro PROPER/REPACK/RERIP, 2 pro REPACK2 a tak dále",
  "settings.refReleaseIsProper": "True, pokud je vydání označeno jako Proper",
  "settings.refReleaseIsRepack": "True, pokud je vydání označeno jako Repack",
  "settings.refReleaseIsAiEnhanced":
    "True, pokud parser zjistil značku vylepšení pomocí AI",
  "settings.refReleaseIsHardcodedSubs":
    "True, pokud jsou v názvu vydání zjištěny vypálené titulky",
  "settings.refReleaseIsPasswordProtected":
    "True, pokud záznam indexeru označil vydání jako chráněné heslem. Fakt ze záznamu indexeru zmrazený v okamžiku stažení vydání; null, pokud to indexer neuvedl, a null pro soubory naskenované, přejaté nebo importované před zachováním snímků záznamů",
  "settings.refReleaseIsHdr10Plus":
    "True, pokud je z metadat vydání zjištěno HDR10+",
  "settings.refReleaseIsHlg": "True, pokud je z metadat vydání zjištěno HLG",
  "settings.refReleaseIs10Bit":
    "True, pokud je z metadat vydání zjištěno 10bitové video",
  "settings.refReleaseIsUncensored":
    "True, pokud je vydání označeno jako necenzurované",
  "settings.refReleaseIsDubsOnly":
    "True, pokud je vydání označeno jako pouze s dabingem",
  "settings.refReleaseHasReleaseGroup":
    "True, pokud byla rozpoznána neprázdná release group",
  "settings.refReleaseIsObfuscated":
    "True, pokud se zdá, že název vydání je zamaskovaný",
  "settings.refReleaseIsRetagged":
    "True, pokud se zdá, že název vydání byl přeznačen nebo znovu zveřejněn",
  "settings.refReleaseStreamingService":
    "Zjištěná značka streamovací služby, pokud je přítomna",
  "settings.refReleaseEdition":
    "Značka edice, jako extended, IMAX nebo criterion",
  "settings.refReleaseAnimeVersion":
    "Číslo verze anime, jako v2 nebo v3, pokud je přítomno",
  "settings.refReleaseEpisodeReleaseType":
    "Druh balení epizody, jako single_episode, multi_episode, season_pack nebo unknown",
  "settings.refReleaseIsSeasonPack":
    "True, pokud vydání zřejmě obsahuje úplný nebo částečný balíček řady",
  "settings.refReleaseIsMultiEpisode":
    "True, pokud vydání zřejmě obsahuje více epizod",
  "settings.refReleaseGroup": "Release group nebo jméno uploadera",
  "settings.refReleaseYear": "Rok vydání",
  "settings.refReleaseParseConf": "Skóre spolehlivosti analýzy (0,0 až 1,0)",
  "settings.refReleaseSizeBytes":
    "Velikost souboru v bajtech (pro převod použijte scryer.size_gib())",
  "settings.refReleaseAgeDays":
    "Celé dny od času zveřejnění u indexeru do okamžiku stažení vydání. Fakt ze záznamu indexeru zmrazený při stažení: stáří při stažení se dál nemění. Dosud nestažené vydání stárne nyní. Null, pokud není znám čas zveřejnění, a null pro soubory naskenované, přejaté nebo importované před zachováním snímků záznamů",
  "settings.refReleaseThumbsUp":
    "Počet kladných hlasů z indexeru. Fakt ze záznamu indexeru zmrazený v okamžiku stažení vydání; null, pokud indexer hlasy neuváděl, a null pro soubory naskenované, přejaté nebo importované před zachováním snímků záznamů",
  "settings.refReleaseThumbsDown":
    "Počet záporných hlasů z indexeru. Fakt ze záznamu indexeru zmrazený v okamžiku stažení vydání; null, pokud indexer hlasy neuváděl, a null pro soubory naskenované, přejaté nebo importované před zachováním snímků záznamů",
  "settings.refReleaseExtra":
    "Atributy záznamu specifické pro indexer (ploché hodnoty a seznamy hodnot), dostupné jako input.release.extra.<key>. Fakta ze záznamu indexeru zmrazená v okamžiku stažení vydání; u souborů naskenovaných, přejatých nebo importovaných před zachováním snímků záznamů jde o prázdný objekt, takže každé vyhledání input.release.extra.<key> je nedefinované (nikoli null) a porovnání jako == null nic nenajde",
  "settings.refReleaseProtocol":
    "Protokol stahování: usenet, torrent nebo http; null, pokud není znám. Zachycen z výpisu pro import a pozdější přehodnocení. Historické soubory zůstávají neznámé, pokud jejich výpis nezachoval metadata protokolu.",
  "settings.ruleTestListingProtocol": "Protokol stahování",
  "settings.ruleTestModeLabel": "Co otestovat",
  "settings.ruleTestModeRelease": "Název vydání",
  "settings.ruleTestModeStoredFile": "Otestovat uložený soubor",
  "settings.ruleTestStoredFile": "Uložený soubor",
  "settings.ruleTestStoredFileHelp":
    "Hodnoceno s vlastní velikostí souboru a fakty ze záznamu indexeru zmrazenými v okamžiku stažení.",
  "settings.ruleTestStoredFileSelectTitle": "Nejprve vyberte titul z knihovny",
  "settings.ruleTestStoredFileLoading": "Načítání souborů…",
  "settings.ruleTestStoredFilePlaceholder": "Vyberte soubor",
  "settings.ruleTestStoredFileNone":
    "Pro tento titul nebo epizodu nejsou žádné soubory",
  "settings.ruleTestStoredFileFilter": "Filtrovat soubory",
  "settings.ruleTestStoredFileLoadFailed":
    "Soubory tohoto titulu se nepodařilo načíst.",
  "settings.ruleTestListingFacts": "Fakta ze záznamu",
  "settings.ruleTestListingFactsHelp":
    "Volitelná fakta ze záznamu indexeru. Vše ponechané prázdné je pro pravidla neznámé (null). Vydání stárne od času zveřejnění do teď.",
  "settings.ruleTestListingPublishedAt": "Zveřejněno",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31, 2024-01-31T12:00:00Z, nebo Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "Kladné hlasy",
  "settings.ruleTestListingThumbsDown": "Záporné hlasy",
  "settings.ruleTestListingPasswordProtected": "Chráněno heslem",
  "settings.ruleTestListingUnknown": "Neznámé",
  "settings.ruleTestListingYes": "Ano",
  "settings.ruleTestListingNo": "Ne",
  "settings.ruleTestListingIndexerLanguages":
    "Jazyky indexeru (oddělené čárkou)",
  "settings.ruleTestListingExtra": "Další atributy (objekt JSON)",
  "settings.ruleTestListingPublishedAtInvalid":
    "Čas zveřejnění musí být datum (2024-01-31), čas RFC 3339 se sekundami a pásmem (2024-01-31T12:00:00Z), nebo datum RFC 2822 (Wed, 31 Jan 2024 12:00:00 +0000).",
  "settings.ruleTestListingVotesInvalid":
    "Hlasy musí být celá nezáporná čísla.",
  "settings.ruleTestListingExtraInvalid":
    "Další atributy musí být objekt JSON.",
  "settings.ruleTestResultRelease": "Ohodnocené vydání",
  "settings.ruleTestResultListingUnknown":
    "Fakta ze záznamu jsou neznámá: tento soubor byl naskenován, přejat nebo importován před zachováním snímků záznamů, takže pro pravidla je každý fakt ze záznamu null.",
  "settings.ruleTestResultAgeDays": "Stáří (dny)",
  "settings.ruleTestResultAgeAtGrab": "{{days}} při stažení",
  "settings.ruleTestResultCapturedAt": "Zachyceno",
  "settings.refSectionProfile": "— Konfigurace aktivního profilu kvality",
  "settings.refProfileId": "Unikátní identifikátor profilu",
  "settings.refProfileName": "Zobrazovaný název profilu",
  "settings.refProfileMain":
    "Zda jde o hlavní profil kvality titulu; false u přidaného profilu kvality",
  "settings.refProfileQualityTiers":
    "Seřazený seznam přijatelných úrovní kvality",
  "settings.refProfileArchivalQuality":
    "Nejvyšší úroveň kvality považovaná za archivní",
  "settings.refProfileAllowUnknown": "Zda jsou přijímány nerozpoznané kvality",
  "settings.refProfileSourceAllow":
    "Povolené zdroje (prázdné znamená všechny povolené)",
  "settings.refProfileSourceBlock": "Blokované zdroje",
  "settings.refProfileVCodecAllow":
    "Povolené video kodeky (prázdné znamená všechny povolené)",
  "settings.refProfileVCodecBlock": "Blokované video kodeky",
  "settings.refProfileACodecAllow":
    "Povolené zvukové kodeky (prázdné znamená všechny povolené)",
  "settings.refProfileACodecBlock": "Blokované zvukové kodeky",
  "settings.refProfileAtmosPreferred":
    "Profil preferuje Dolby Atmos, je-li dostupný",
  "settings.refProfileDVAllowed": "Vydání s Dolby Vision jsou přijímána",
  "settings.refProfileHdrAllowed": "Vydání s HDR jsou přijímána",
  "settings.refProfilePreferRemux": "Profil preferuje plná remux vydání",
  "settings.refProfileAllowBdDisk": "Zdroje Blu-ray disk jsou přijímány",
  "settings.refProfileAllowUpgrades": "Upgrade stávajících souborů je povolen",
  "settings.refProfilePreferDualAudio":
    "Profil preferuje vydání s duálním zvukem",
  "settings.refProfileRequiredLangs": "Povinné jazyky zvuku (kódy ISO 639-3)",
  "settings.refProfileScoringPersona":
    "Výsledná persona: balanced, audiophile, efficient nebo compatible",
  "settings.refProfileScoringOverrides":
    "Explicitní volby profilu; null ponechává výchozí hodnotu persony beze změny",
  "settings.refSectionScoringOverrides": "— Přepsání hodnocení",
  "settings.refOverrideX265":
    "Povolit HEVC jiné než 4K; null dědí výchozí hodnotu persony",
  "settings.refOverrideDolbyVision":
    "Odmítnout Dolby Vision bez záložní vrstvy; null dědí výchozí hodnotu persony",
  "settings.refOverrideCompact":
    "Preferovat kompaktní enkódování; null dědí výchozí hodnotu persony",
  "settings.refOverrideLossless":
    "Preferovat bezztrátový zvuk; null dědí výchozí hodnotu persony",
  "settings.refOverrideUpscaled":
    "Penalizovat upscalovaná vydání; null dědí výchozí hodnotu persony",
  "settings.refCtxCoverageTotalRuntime":
    "Celková stopáž pokrytí vydání v minutách, je-li známa",
  "settings.refCtxCoverageMemberRuntime":
    "Stopáž jedné pokryté položky v minutách, je-li známa",
  "settings.refCtxCoverageMemberCount": "Počet pokrytých položek, je-li znám",
  "settings.refSectionContext": "— Kontext titulu a vyhledávání",
  "settings.refCtxTitleId":
    "Interní id titulu Scryer, pokud je již znám konkrétní titul",
  "settings.refCtxLibraryName":
    "Název výsledné knihovny, pokud je vyhodnocení omezeno na konkrétní knihovnu",
  "settings.refCtxMediaType":
    "Vyhodnocovaná oblast média, typicky movie, series nebo anime",
  "settings.refCtxCategory":
    "Nápověda kategorie použitá pro hodnocení a vyhodnocení pravidel",
  "settings.refCtxOriginalLanguage":
    "Normalizovaný jazyk originálního názvu, pokud ho metadata poskytují",
  "settings.refCtxOriginalCountry":
    "Normalizovaná země originálního názvu, pokud ji metadata poskytují",
  "settings.refCtxInferredOriginalAudioLanguage":
    "Normalizovaný originální jazyk zvuku odvozený pro neoznačená vydání",
  "settings.refCtxTags":
    "Uživatelem definované štítky titulu, malými písmeny, z registru štítků, který spravuje administrátor v Nastavení; vyhrazené položky scryer: jsou vyloučeny",
  "settings.refCtxHasExisting":
    "True, pokud tento slot již vyplňuje soubor. Nastavuje se jen při kontrole importu po stažení; při hodnocení výsledku indexeru je vždy false",
  "settings.refCtxExistingScore":
    "Celkové skóre souboru, který už je ve slotu, včetně pravidel. Nastavuje se jen při kontrole importu po stažení; jinak null",
  "settings.refCtxSearchMode":
    "Kde se skóre používá: canonical (hledání, stažení a hodnocení knihovny) nebo post_download (kontrola importu staženého souboru)",
  "settings.refCtxRuntimeMin":
    "Stopáž hodnoceného obsahu v minutách; u vydání s více epizodami nebo celou řadou se sčítá přes epizody",
  "settings.refCtxIsAnime": "True, pokud je titul kategorizován jako anime",
  "settings.refCtxIsFiller": "True, pokud je epizoda označena jako výplňová",
  "settings.refSectionBuiltinScore":
    "— Výsledky vestavěného hodnoticího enginu",
  "settings.refBuiltinTotal":
    "Celkové skóre od vestavěného hodnoticího enginu. Pokud existují základní pravidla (baseline), pozdější pravidla zde místo toho vidí mezisoučet základu a samotné základní pravidlo vidí 0",
  "settings.refBuiltinBlocked":
    "True, pokud vestavěná pravidla toto vydání zablokovala",
  "settings.refBuiltinCodes":
    "Seznam použitých hodnoticích kódů (např. quality_resolution_1080p). Pokud existují základní pravidla (baseline), jsou zahrnuty i jejich kódy",
  "settings.refSectionFile":
    "— Metadata analyzovaného souboru (null, když se hodnotí výsledek indexeru)",
  "settings.refFileVideoCodec": "Ověřený video kodek z analýzy média",
  "settings.refFileVideoWidth": "Ověřená šířka videa v pixelech",
  "settings.refFileVideoHeight": "Ověřená výška videa v pixelech",
  "settings.refFileVideoBitrateKbps": "Ověřený datový tok videa v kb/s",
  "settings.refFileVideoBitDepth": "Ověřená bitová hloubka videa",
  "settings.refFileVideoHdrFormat":
    "Ověřený formát HDR, jako Dolby Vision, HDR10, HDR10+ nebo HLG",
  "settings.refFileDoviProfile": "Číslo profilu Dolby Vision, je-li přítomno",
  "settings.refFileDoviBlCompatId":
    "Id kompatibility základní vrstvy Dolby Vision, je-li přítomno",
  "settings.refFileVideoFrameRate":
    "Ověřený řetězec snímkové frekvence z analýzy média",
  "settings.refFileVideoProfile":
    "Ověřený profil kodeku, jako Main 10 nebo High",
  "settings.refFileAudioCodec": "Hlavní ověřený zvukový kodek",
  "settings.refFileAudioProfile":
    "Hlavní ověřený zvukový profil nebo rozšiřující popisek, jako LC, Dolby TrueHD + Dolby Atmos nebo DTS-HD MA + DTS:X IMAX",
  "settings.refFileAudioChannels": "Počet kanálů hlavní ověřené zvukové stopy",
  "settings.refFileAudioBitrateKbps":
    "Datový tok hlavní ověřené zvukové stopy v kb/s",
  "settings.refFileAudioLanguages":
    "Všechny zjištěné jazyky zvuku ze skutečného souboru",
  "settings.refFileAudioStreams":
    "Podrobnosti o jednotlivých zvukových stopách; viz input.file.audio_streams[] níže",
  "settings.refFileSubtitleLanguages":
    "Všechny zjištěné jazyky titulků ze skutečného souboru",
  "settings.refFileSubtitleCodecs":
    "Všechny zjištěné kodeky titulků ze skutečného souboru",
  "settings.refFileSubtitleStreams":
    "Podrobnosti o jednotlivých stopách titulků; viz input.file.subtitle_streams[] níže",
  "settings.refFileHasMultiAudio":
    "True, pokud je ve skutečném souboru přítomno více zvukových stop",
  "settings.refFileDurationSeconds": "Ověřená stopáž v sekundách",
  "settings.refFileNumChapters":
    "Ověřený počet kapitol, pokud kontejner kapitoly obsahuje",
  "settings.refFileContainerFormat":
    "Ověřený formát kontejneru, jako matroska nebo mp4",
  "settings.refSectionAudioStreams": "— Vnořené položky zvukových stop",
  "settings.refAudioStreamCodec": "Zvukový kodek jednotlivé stopy",
  "settings.refAudioStreamProfile":
    "Ověřený zvukový profil nebo rozšiřující popisek jednotlivé stopy",
  "settings.refAudioStreamChannels": "Počet kanálů jednotlivé stopy",
  "settings.refAudioStreamLanguage": "Kód jazyka jednotlivé stopy",
  "settings.refAudioStreamName":
    "Název zvukové stopy jednotlivé stopy, je-li dostupný",
  "settings.refAudioStreamBitrateKbps": "Datový tok jednotlivé stopy v kb/s",
  "settings.refSectionSubtitleStreams": "— Vnořené položky stop titulků",
  "settings.refSubtitleStreamCodec": "Kodek titulků jednotlivé stopy",
  "settings.refSubtitleStreamLanguage": "Kód jazyka jednotlivé stopy",
  "settings.refSubtitleStreamName":
    "Název stopy titulků jednotlivé stopy, je-li dostupný",
  "settings.refSubtitleStreamForced":
    "True, pokud je stopa titulků označena jako vynucená",
  "settings.refSubtitleStreamDefault":
    "True, pokud je stopa titulků označena jako výchozí",
  "settings.refSectionBuiltins": "Vlastní funkce Scryer",
  "settings.refBuiltinsIntro":
    "Tyto pomocné funkce jsou ve vašich pravidlech Rego dostupné navíc k základním vestavěným funkcím Rego, regex a time. Ostatní skupiny vestavěných funkcí OPA, například encoding, glob, semver, net a http, dostupné nejsou.",
  "settings.refFnBlockScore":
    "Vrátí -10000 jako penalizaci, kterou mohou vyvážit jiná skóre",
  "settings.refFnSizeGib":
    "Převede bajty na GiB (např. scryer.size_gib(input.release.size_bytes) > 50)",
  "settings.refFnLangMatches":
    'Porovná kódy ISO 639-3 s aliasy (např. scryer.lang_matches("jpn", "ja") je true)',
  "settings.refFnNormalizeSource":
    "Normalizuje názvy zdrojů (např. „webdl“ se stane „WEB-DL“)",
  "settings.refFnNormalizeCodec":
    "Normalizuje názvy kodeků (např. „h264“ se stane „H.264“)",
  "settings.refSectionSandbox": "Sandbox a omezení",
  "settings.refSandboxIntro":
    "Všechna uživatelská pravidla běží uvnitř izolovaného vyhodnocovače Rego s těmito omezeními:",
  "settings.refSandboxNoIO":
    "Žádný přístup k síti ani souborovému systému — pravidla nemohou odesílat HTTP požadavky, číst soubory ani provádět žádné I/O operace. Standardní vestavěné funkce OPA jako http.send nejsou dostupné.",
  "settings.refSandboxPkgIsolation":
    "Izolace balíčků — každé pravidlo je automaticky umístěno do vlastního jmenného prostoru balíčku a nemůže měnit jiné pravidlo. Pravidlo, které není základní (baseline), může číst výstup jiného pravidla přes data.scryer.rules.user.<id>.",
  "settings.refSandboxReadOnly":
    "Vstup pouze pro čtení — pravidla mohou pouze číst vstupní dokument. Nemohou měnit stav aplikace ani uchovávat data mezi vyhodnoceními.",
  "settings.refSandboxOutputRestricted":
    "Výstup omezen na score_entry — z každého pravidla se extrahuje pouze mapa score_entry. Všechny ostatní definice nebo přiřazení jsou ignorovány.",
  "settings.refSandboxIntegerOnly":
    "Jen celočíselné změny skóre — hodnoty v score_entry musí být celá čísla v rozsahu i32. Desetinná čísla jsou při ověřování odmítnuta (pro převod použijte round() nebo ceil()).",
  "settings.refSandboxValidation":
    "Ověření před uložením — pravidla jsou před uložením zkompilována a zkušebně spuštěna na syntetickém vstupu. Neplatná pravidla jsou odmítnuta.",
  "settings.refSandboxErrorIsolation":
    "Izolace chyb — pokud jedno pravidlo za běhu selže, ostatní pravidla se dál vyhodnocují normálně. Při hodnocení se selhání zaznamená do protokolu a pravidlo přispěje 0. Při kontrole importu po stažení selhání vašeho pravidla pozdrží import ke kontrole.",
  "settings.refSectionOutput": "Formát výstupu pravidla",
  "settings.refOutputIntro":
    "Pravidla musí definovat pravidlo score_entry, které vrací mapu textových klíčů (kódy skóre) na celočíselné hodnoty (bodové změny). Kladné hodnoty vydání zvýhodňují, záporné penalizují a scryer.block_score() přispívá vratnou penalizací -10000. O způsobilosti se rozhoduje až po zohlednění všech příspěvků; povinné požadavky profilu nadále blokují. Pravidla založená na souboru před stažením přirozeně nic nedělají, protože input.file je až do vyhodnocení po stažení null.",
  "settings.subtitles": "Titulky",
  "settings.subtitlesDescription":
    "Nastavte jazyky titulků, prahy shody, chování synchronizace a připojení k poskytovatelům.",
  "settings.existingSubtitleProviders": "Nastavení poskytovatelé titulků",
  "settings.subtitleProviderType": "Poskytovatel",
  "settings.subtitleProviderStatus": "Stav",
  "settings.subtitleProviderFacets": "Typy obsahu",
  "settings.subtitleProviderFacetsHelp":
    "Scryer prohledává tohoto poskytovatele jen pro vybrané typy obsahu. Doporučení pluginu nastaví tyto výchozí hodnoty, ale neomezují vaši volbu.",
  "settings.subtitleProviderEmpty":
    "Zatím nejsou nastaveni žádní poskytovatelé titulků.",
  "settings.subtitleProviderCreate": "Přidat poskytovatele titulků",
  "settings.subtitleProviderCreateNew": "Vytvořit nového poskytovatele titulků",
  "settings.subtitleProviderEdit": "Upravit poskytovatele titulků",
  "settings.subtitleProviderConfirmDiscardTitle":
    "Zahodit aktuální úpravy poskytovatele titulků?",
  "settings.subtitleProviderConfirmDiscardDescription":
    "Aktuální úpravy poskytovatele titulků budou ztraceny.",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "Poskytovatel titulků vytvořen.",
  "settings.subtitleProviderUpdated": "Poskytovatel titulků aktualizován.",
  "settings.subtitleProviderDeleted": "{{name}} smazán.",
  "settings.subtitleProviderNoActivity": "Zatím žádná aktivita",
  "settings.subtitleProviderDisabledUntil": "Vypnuto do {{time}}",
  "settings.subtitleProviderLastError": "Poslední chyba {{time}}",
  "settings.subtitleProviderUnknownType":
    "Tento typ poskytovatele je nainstalován, ale jeho schéma polí zatím není dostupné.",
  "settings.subtitleProviderSecretStored":
    "Uložená hodnota zůstane zachována, dokud ji nenahradíte",
  "settings.sub.languages": "Jazyky titulků",
  "settings.sub.languagePickerAriaLabel": "Vybrat jazyky titulků",
  "settings.sub.languagePickerSelect": "Vyberte jazyky...",
  "settings.sub.languagePickerSearch": "Hledat jazyky...",
  "settings.sub.languagePickerEmpty": "Nebyly nalezeny žádné jazyky",
  "settings.sub.languagePickerRemove": "Odebrat {{language}}",
  "settings.sub.hiPreference": "Pro neslyšící",
  "settings.sub.forcedOnly": "Pouze vynucené titulky",
  "settings.sub.minScoreSeries": "Minimální procento shody pro seriály",
  "settings.sub.minScoreMovie": "Minimální procento shody pro filmy",
  "settings.sub.minScoreHelp":
    "Titulky pod tímto procentem shody se přeskočí. Seriály potřebují vyšší práh, protože shoda na úrovni epizody musí být přesná.",
  "settings.sub.searchInterval": "Interval hledání (hodiny)",
  "settings.sub.autoDownload": "Automaticky stáhnout při importu",
  "settings.sub.excludeAi": "Vyloučit titulky přeložené AI",
  "settings.sub.excludeMachine": "Vyloučit strojově přeložené titulky",
  "settings.sub.syncEnabled": "Automaticky opravit časování titulků",
  "settings.sub.syncEnabledHelp":
    "Pomocí analýzy zvuku opravuje posun v časování stažených titulků.",
  "settings.sub.syncThresholdSeries":
    "Automaticky opravit při tomto procentu nebo nižším (seriály)",
  "settings.sub.syncThresholdMovie":
    "Automaticky opravit při tomto procentu nebo nižším (filmy)",
  "settings.sub.syncThresholdHelp":
    "Titulky s nízkým skóre mívají častěji problémy s časováním. Titulky nad tímto procentem shody se považují za dobře seřízené.",
  "settings.sub.syncMaxOffset": "Maximální oprava (sekundy)",
  "settings.sub.syncMaxOffsetHelp":
    "Přeskočí změny časování větší než tato hodnota, aby se nepoškodily titulky, které jsou pravděpodobně již dost přesné.",
  "settings.sub.syncPluginRequiredTitle":
    "Vyžadována rozšířená synchronizace titulků",
  "settings.sub.syncPluginRequiredDescription":
    "Nainstalujte {{plugin}} a odemkněte nastavení automatické opravy časování.",
  "settings.sub.syncPluginLoadingCatalog": "Kontrola katalogu pluginů...",
  "settings.sub.syncPluginInstall": "Nainstalovat plugin",
  "settings.sub.syncPluginInstalling": "Instalace...",
  "settings.sub.syncPluginUnavailable":
    "Rozšířená synchronizace titulků není v katalogu pluginů dostupná.",
  "settings.sub.syncPluginBlocked":
    "Rozšířenou synchronizaci titulků nelze nainstalovat: {{reason}}",
  "settings.sub.syncPluginDisabled":
    "Rozšířená synchronizace titulků je nainstalovaná, ale vypnutá. Zapněte ji v Pluginech, chcete-li používat opravu časování.",
  "settings.sub.syncPluginInstalled": "{{plugin}} nainstalován",
  "settings.sub.syncPluginLoadFailed": "Katalog pluginů se nepodařilo načíst.",
  "settings.sub.syncPluginInstallFailed":
    "Nepodařilo se nainstalovat {{plugin}}: {{error}}",
  "settings.postProcessing": "Následné zpracování",
  "settings.pp.title": "Skripty následného zpracování",
  "settings.pp.description":
    "Skripty se spouštějí automaticky po importu médií. Blokující skripty běží v pořadí podle priority. Skripty typu fire-and-forget běží paralelně a nezpomalují proces importu.",
  "settings.pp.noScripts":
    "Nejsou nastaveny žádné skripty následného zpracování.",
  "settings.pp.name": "Název skriptu",
  "settings.pp.namePlaceholder": "např. Upozornit Plex",
  "settings.pp.descriptionLabel": "Popis",
  "settings.pp.descriptionPlaceholder": "Co tento skript dělá?",
  "settings.pp.scriptType": "Typ skriptu",
  "settings.pp.filePath": "Cesta k souboru",
  "settings.pp.filePathHelp":
    "Absolutní cesta ke spustitelnému skriptu na serveru. Argumenty, přesměrování a shellová expanze se nepoužívají.",
  "settings.pp.blocking": "Blokující",
  "settings.pp.fireAndForget": "Spustit a nečekat",
  "settings.pp.executionMode": "Režim spouštění",
  "settings.pp.timeout": "Časový limit (sekundy)",
  "settings.pp.timeoutLabel": "Časový limit",
  "settings.pp.priority": "Priorita",
  "settings.pp.priorityHelp": "Nižší číslo se spustí dřív.",
  "settings.pp.facets": "Platí pro",
  "settings.pp.debug": "Zachytávat výstup skriptu",
  "settings.pp.runHistory": "Historie spuštění",
  "settings.pp.noRuns": "Zatím žádná spuštění.",
  "settings.pp.outputNotCaptured":
    "Výstup nebyl zachycen. Pro zobrazení výstupu zapněte u tohoto skriptu ladicí režim.",
  "settings.pp.envHeading": "Proměnné prostředí",
  "settings.pp.envDescription":
    "Skripty dostávají JSON payload v SCRYER_METADATA, plus pomocné proměnné uvedené níže. Hodnoty mohou být null, pokud je Scryer nemá.",
  "settings.pp.created": "Skript vytvořen.",
  "settings.pp.updated": "Skript aktualizován.",
  "settings.pp.deleted": "Skript smazán.",
  "settings.pp.toggled": "Skript {{state}}.",
  "settings.pp.createNewScript": "Vytvořit nový skript",
  "settings.pp.confirmDiscardTitle":
    "Zahodit aktuální úpravy skriptu následného zpracování?",
  "settings.pp.confirmDiscardDescription":
    "Aktuální úpravy skriptu následného zpracování budou ztraceny.",
  "settings.pp.inlineShellConfirmTitle": "Povolit vložený shellový skript?",
  "settings.pp.inlineShellConfirmDescription":
    "Vložené skripty následného zpracování běží po importu přes shell serveru. Ukládejte jen skripty, které jste zkontrolovali a kterým důvěřujete.",
  "settings.pp.inlineShellConfirm": "Povolit vložený shell",
  "settings.plugins": "Pluginy",
  "settings.scripts": "Skripty",
  "settings.pluginRuntimeMemoryEstimate":
    "Odhadovaná spotřeba paměti pluginu za běhu",
  "settings.pluginsRefresh": "Obnovit katalog",
  "settings.pluginAutoUpdateEnabled":
    "Automaticky aktualizovat opravné verze pluginů",
  "settings.pluginAutoUpdateEnabledHelp":
    "Je-li zapnuto, plánované obnovení katalogu pluginů (nebo ruční spuštění této úlohy) aktualizuje oficiální pluginy na nejnovější opravnou verzi, např. 1.0.1 → 1.0.2, a nainstaluje optimalizované sestavení dané verze, pokud je dostupné. Vedlejší a hlavní verze zůstávají v rukou provozovatele.",
  "settings.pluginsUpdateAll": "Aktualizovat vše",
  "settings.pluginsUpdatingAll": "Aktualizace všeho…",
  "settings.host": "Hostitel",
  "settings.port": "Port",
  "settings.baseUrl": "Základní URL",
  "settings.externalUrl": "Externí URL",
  "settings.externalUrlHint":
    "URL viditelná v prohlížeči, použitá pro odkazy na přehrávání v Jellyfin nebo Emby.",
  "label.watchIn": "Sledovat v",
  "settings.pluginsInstalled": "Nainstalováno",
  "settings.pluginsAvailable": "Dostupné",
  "settings.pluginsNoInstalled": "Nejsou nainstalovány žádné pluginy.",
  "settings.pluginsNoAvailable": "Žádný plugin neodpovídá aktuálnímu filtru.",
  "settings.pluginsNoPlugins":
    "Nebyly nalezeny žádné pluginy. Obnovte katalog a zkontrolujte dostupné pluginy.",
  "settings.pluginAllCategories": "Všechny kategorie",
  "settings.pluginCategoryIndexer": "Indexer",
  "settings.pluginCategoryUsenetIndexer": "Usenet indexer",
  "settings.pluginCategoryTorrentIndexer": "Torrent indexer",
  "settings.pluginCategoryDownloadClient": "Klient pro stahování",
  "settings.pluginCategoryArchiveExtractor": "Rozbalování archivů",
  "settings.pluginCategoryNotification": "Oznámení",
  "settings.pluginCategorySubtitleProvider": "Poskytovatel titulků",
  "settings.pluginOfficialOnly": "Jen oficiální",
  "settings.pluginInstall": "Instalovat",
  "settings.pluginInstalling": "Instalace…",
  "settings.pluginInstallDownloading": "Stahování",
  "settings.pluginInstallVerifying": "Ověřování",
  "settings.pluginInstallInstalling": "Instalace",
  "settings.pluginUninstall": "Odinstalovat",
  "settings.pluginRevertToBundled": "Vrátit k výchozí verzi",
  "settings.pluginRevert": "Vrátit",
  "settings.pluginUninstallWarning":
    "Odinstalací tohoto pluginu se trvale smažou všechna jeho nastavení. Pokud chcete nastavení zachovat, plugin raději vypněte.",
  "settings.pluginRevertToBundledWarning":
    "Tím se odstraní stažené přepsání pro „{{name}}“ a vrátí se vestavěný plugin dodávaný se Scryer.",
  "settings.pluginBuiltin": "Vestavěný",
  "settings.pluginInstalled": "Nainstalováno",
  "settings.pluginOfficial": "Oficiální",
  "settings.pluginVerifiedCommunity": "Ověřeno komunitou",
  "settings.pluginUnverified": "Neověřeno",
  "settings.pluginBeta": "Beta",
  "settings.pluginDeprecated": "Zastaralé",
  "settings.pluginBlocked": "Blokováno",
  "settings.pluginBlockedNotRunning": "Neběží",
  "settings.pluginSource": "Zdroj",
  "settings.pluginDocs": "Dokumentace",
  "settings.pluginInstallManually": "Instalovat ručně",
  "settings.pluginManualUploadTitle": "Nahrání lokálního souboru",
  "settings.pluginManualUploadHelp":
    "Nahrajte lokální sestavení pluginu pro rychlé testování. Scryer přijímá čisté soubory .wasm a balíčky .wasm.zst.",
  "settings.pluginManualUploadSelect": "Vybrat soubor pluginu",
  "settings.pluginManualUploadInstall": "Zkontrolovat a nainstalovat soubor",
  "settings.pluginManualUploadNoFile": "Nebyl vybrán žádný soubor pluginu.",
  "settings.pluginManualUploadFormats": "Povolené formáty: .wasm a .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "Ruční nahrání pluginu musí být soubor .wasm nebo .wasm.zst.",
  "settings.pluginManualUploadConfirmTitle":
    "Nainstalovat lokální soubor pluginu?",
  "settings.pluginManualUploadConfirmDescription":
    "Chystáte se spustit neověřený lokální kód pluginu uvnitř Scryeru. Instalujte pouze soubory, které jste sami sestavili nebo kterým výslovně důvěřujete.",
  "settings.pluginManualUploadConfirmCheckbox":
    "Rozumím, že tento plugin spustí vlastní kód s oprávněními uvedenými v jeho manifestu.",
  "settings.pluginManualUploadConfirmAction": "Nainstalovat lokální plugin",
  "settings.pluginManualRepoTitle": "Instalace z GitHub repozitáře",
  "settings.pluginManualRepoHelp":
    "Nainstalujte neověřený plugin přímo z GitHub repozitáře pluginů, který publikuje formát katalogu pluginů Scryer.",
  "settings.pluginManualRepoUrl": "GitHub repozitář pluginu",
  "settings.pluginInspectManual": "Prozkoumat repozitář",
  "settings.pluginOverride": "Přepsat",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "Aktualizace: v{{version}}",
  "settings.pluginUpgrade": "Upgradovat na v{{version}}",
  "settings.pluginOptimizedBuildAvailable":
    "K dispozici je optimalizované sestavení",
  "settings.pluginInstallOptimizedBuild":
    "Nainstalovat optimalizované sestavení",
  "status.pluginInstalled": "Plugin „{{name}}“ nainstalován.",
  "status.pluginInstallAlreadyInProgress":
    "Plugin „{{name}}“ se už instaluje nebo upgraduje.",
  "status.pluginInstallFailedWithReason":
    "Instalace pluginu „{{name}}“ selhala: {{reason}}",
  "status.pluginRevertedToBundled":
    "Plugin „{{name}}“ vrácen na zabudovanou verzi.",
  "status.pluginUninstalled": "Plugin „{{name}}“ odinstalován.",
  "status.pluginUpgraded": "Plugin „{{name}}“ upgradován na v{{version}}.",
  "status.pluginsUpgradeQueued":
    "Zařazeno do fronty upgradů pluginů: {{count}}.",
  "status.pluginAutoUpdateSettingsSaved":
    "Nastavení automatické aktualizace pluginů uloženo.",
  "status.pluginToggled": "Plugin „{{name}}“ {{state}}.",
  "status.catalogRefreshed": "Katalog pluginů obnoven.",
  "form.indexerNamePlaceholder": "Můj indexer Newznab",
  "form.indexerRateLimitSeconds": "Minimální počet sekund mezi dotazy",
  "form.indexerRateLimitSecondsPlaceholder": "Bez zpoždění",
  "form.indexerRateLimitSecondsInvalid":
    "Minimální počet sekund mezi dotazy musí být celé číslo, nebo prázdné pro žádné zpoždění.",
  "form.indexerMaxQueriesPerMinute": "Max. počet dotazů za minutu",
  "form.indexerMaxQueriesPerMinutePlaceholder": "Bez limitu",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "Max. počet dotazů za minutu musí být celé číslo alespoň 1, nebo prázdné pro žádný limit.",
  "form.indexerMaxRequestsPerMonth": "Max. požadavků za měsíc",
  "form.indexerMaxGrabsPerMonth": "Max. stažení za měsíc",
  "form.indexerMonthlyLimitPlaceholder": "Bez limitu",
  "form.indexerMonthlyLimitHelp":
    "Počítá se pouze provoz zaznamenaný touto instancí Scryeru. Stažení se započítá před načtením vydání a zůstane započítané, pokud je jeho výsledek nejistý. Limity se obnovují v 00:00 UTC prvního dne každého měsíce.",
  "form.indexerMaxRequestsPerMonthInvalid":
    "Měsíční limit požadavků musí být celé číslo alespoň 1, nebo prázdné pro žádný limit.",
  "form.indexerMaxGrabsPerMonthInvalid":
    "Měsíční limit stažení musí být celé číslo alespoň 1, nebo prázdné pro žádný limit.",
  "form.providerTypePlaceholder": "Typ poskytovatele",
  "form.subtitleProviderValidation": "Název a typ poskytovatele jsou povinné.",
  "form.subtitleProviderFacetsRequired":
    "Vyberte alespoň jeden typ obsahu. Scryer nikdy nevyhledává u poskytovatele, který žádný nemá.",
  "form.apiKeyInputPlaceholder": "klíč API",
  "form.apiKeyStoredPlaceholder": "uloženo (ponechte prázdné pro zachování)",
  "form.usernamePlaceholder": "uživatelské jméno",
  "form.passwordPlaceholder": "heslo",
  "form.newPasswordPlaceholder": "nové heslo",
  "form.indexerValidation":
    "Název, typ poskytovatele a základní URL jsou povinné.",
  "qualityProfile.noProfilesFound": "Nebyly nalezeny žádné profily.",
  "qualityProfile.createNewProfile": "Vytvořit nový profil kvality",
  "qualityProfile.editProfile": "Upravit profil kvality",
  "qualityProfile.confirmDiscardTitle":
    "Zahodit aktuální úpravy profilu kvality?",
  "qualityProfile.confirmDiscardDescription":
    "Vaše aktuální úpravy profilu kvality budou ztraceny.",
  "qualityProfile.profileNameLabel": "Název profilu",
  "qualityProfile.qualityTiersAndArchival":
    "Úrovně kvality a archivační kvalita",
  "qualityProfile.qualityPreference": "Preference kvality",
  "qualityProfile.qualityPreferenceHelp":
    "Nejvyšší preference je první. Podle tohoto pořadí se vydání porovnávají v kroku úroveň kvality v pořadí rozhodování. Nové úrovně se přidávají s nejnižší preferencí.",
  "qualityProfile.moveQualityTierUp": "Posunout {{value}} nahoru",
  "qualityProfile.moveQualityTierDown": "Posunout {{value}} dolů",
  "qualityProfile.dragQualityTier": "Přetažením změnit pořadí {{value}}",
  "qualityProfile.noQualityTiersSelected":
    "Nejsou vybrány žádné úrovně kvality.",
  "qualityProfile.removeQualityTier": "Odebrat úroveň kvality {{value}}",
  "qualityProfile.addQualityTier": "Přidat {{value}} do výběru",
  "qualityProfile.availableQualityTiers": "Dostupné úrovně kvality",
  "qualityProfile.allQualityTiersSelected":
    "Vybrány všechny známé úrovně kvality.",
  "qualityProfile.archivalQuality": "Archivační kvalita",
  "qualityProfile.archivalQualityInfo":
    "Úroveň kvality, která se uchovává pro dlouhodobé uložení. Scryer může nejprve stáhnout vyšší kvalitu, pokud archivační kvalita zatím neexistuje, a později ji nahradit, jakmile je vydání s archivační kvalitou nalezeno.",
  "qualityProfile.qualityTiers": "Úrovně kvality",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "HDR povoleno",
  "qualityProfile.detectedHdrAllowedInfo":
    "Povolit vydání rozpoznaná jako HDR (HDR10, HLG, Dolby Vision atd.). Pozn.: mnoho názvů vydání neuvádí HDR explicitně, takže to nezaručuje vyfiltrování HDR vydání.",
  "qualityProfile.allowUnknownQuality": "Povolena neznámá kvalita",
  "qualityProfile.allowUnknownQualityInfo":
    "Povolit vydání, u kterých parser nedokáže určit kvalitu. To může pomoci u neobvyklých enkódů, ale může povolit i shody s nižší jistotou.",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "Povolit vydání Dolby Vision. Některé displeje nedokážou obsah Dolby Vision správně zobrazit, takže to nemusí vyhovovat všem.",
  "qualityProfile.preferRemux": "Preferovat Remux",
  "qualityProfile.preferRemuxInfo":
    "Remux jsou plnohodnotné kopie fyzických médií. To je užitečné hlavně s personou Audiophile.",
  "qualityProfile.allowBdDisk": "Disk BD",
  "qualityProfile.allowBdDiskInfo":
    "Povolit vydání typu BD/obraz disku (ISO/Blu-ray disková vydání), aby prošla profilem.",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "Upgrady povoleny",
  "qualityProfile.allowUpgradesInfo":
    "Povolit pozdější nahrazení spravovaných kopií lepší shodou, nikdy ale nad vybranou archivační kvalitu.",
  "qualityProfile.sourceAllowlist": "Zdroje",
  "qualityProfile.videoCodecAllowlist": "Video kodeky",
  "qualityProfile.audioCodecAllowlist": "Audio kodeky",
  "qualityProfile.sourceAllowlistInfo":
    "Povolit pouze vydání odpovídající jedné z vybraných hodnot zdroje (například WEB-DL, HDTV).",
  "qualityProfile.sourceBlocklistDefault":
    "Ve výchozím nastavení nejsou blokovány žádné zdroje.",
  "qualityProfile.videoCodecAllowlistInfo":
    "Povolit pouze vydání enkódovaná některým z těchto video kodeků.",
  "qualityProfile.videoCodecBlocklistDefault":
    "Ve výchozím nastavení nejsou blokovány žádné video kodeky.",
  "qualityProfile.audioCodecAllowlistInfo":
    "Povolit pouze vydání s odpovídajícími audio kodeky.",
  "qualityProfile.audioCodecBlocklistDefault":
    "Ve výchozím nastavení nejsou blokovány žádné audio kodeky.",
  "qualityProfile.noSelectedItems": "Nic není vybráno.",
  "qualityProfile.aboutSection": "O profilu {{title}}",
  "qualityProfile.useDefaultQualityFallback": "Použít výchozí náhradní kvalitu",
  "qualityProfile.defaultCategoryProfiles": "Výchozí profily kategorií",
  "qualityProfile.scoringAndPreferences": "Hodnocení a preference",
  "qualityProfile.scoringAndPreferencesInfo":
    "Řídí, jak jsou vydání řazena a filtrována. Nastavte personu hodnocení, preference a chování při upgradu.",
  "qualityProfile.facetPersonaUseDefault": "Použít výchozí",
  "qualityProfile.scoringPersona": "Persona hodnocení",
  "qualityProfile.scoringPersonaInfo":
    "Přednastavené váhy hodnocení upřednostňující různé vlastnosti vydání. Pro většinu uživatelů se doporučuje Vyvážená.",
  "qualityProfile.personaBalanced": "Vyvážená",
  "qualityProfile.personaAudiophile": "Audiofil",
  "qualityProfile.personaEfficient": "Efektivní",
  "qualityProfile.personaCompatible": "Kompatibilní",
  "qualityProfile.scoringOverrides": "Přepsání hodnocení",
  "qualityProfile.scoringOverridesInfo":
    "Přepsat konkrétní chování hodnocení bez ohledu na vybranou personu. Ponechte na „Výchozí“ pro použití nastavení persony.",
  "qualityProfile.overrideAllowX265Non4k": "Povolit x265 mimo 4K",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "Povolit vydání enkódovaná x265/HEVC v rozlišeních pod 4K. Některá zařízení mají s x265 v nižších rozlišeních potíže.",
  "qualityProfile.overrideBlockDvNoFallback": "Blokovat DV bez záložní vrstvy",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "Blokovat vydání Dolby Vision bez záložní vrstvy HDR10, která se na displejích bez DV může zobrazovat zeleně nebo fialově.",
  "qualityProfile.overridePreferCompact": "Preferovat kompaktní enkódy",
  "qualityProfile.overridePreferCompactInfo":
    "Odměnit menší enkódy úsporné na šířku pásma. Užitečné při omezeném úložišti nebo streamování přes pomalejší připojení.",
  "qualityProfile.overridePreferLossless": "Preferovat bezztrátový zvuk",
  "qualityProfile.overridePreferLosslessInfo":
    "Přidat bonusové body vydáním s bezztrátovými zvukovými stopami (TrueHD, FLAC, DTS-HD MA).",
  "qualityProfile.overrideBlockUpscaled": "Blokovat AI upscalované",
  "qualityProfile.overrideBlockUpscaledInfo":
    "Blokovat vydání, která byla upscalovaná pomocí AI. Taková vydání mívají artefakty a nejsou ve skutečném nativním rozlišení.",
  "qualityProfile.cutoffTier": "Úroveň cutoffu",
  "qualityProfile.cutoffTierInfo":
    "Přestat upgradovat, jakmile je staženo vydání této (nebo lepší) úrovně kvality. Zabraňuje zbytečným opakovaným stahováním.",
  "qualityProfile.cutoffNone": "Žádný cutoff",
  "qualityProfile.minScoreToGrab": "Minimální skóre pro stažení",
  "qualityProfile.minScoreToGrabInfo":
    "Stahovat pouze vydání se skóre na této hranici nebo nad ní. Ponechte prázdné pro žádné minimum.",
  "qualityProfile.minScorePlaceholder": "Bez minima",
  "qualityProfile.confirmDeleteTitle": "Smazat profil kvality",
  "qualityProfile.confirmDeleteDescription":
    "Opravdu chcete smazat profil kvality „{{name}}“? Tuto akci nelze vrátit zpět.",
  "qualityProfile.deleteDisabledInUse":
    "Tento profil se používá. Před smazáním ho odeberte ze všech titulů a výchozích nastavení kategorií.",
  "episode.details": "Podrobnosti",
  "episode.search": "Hledat",
  "episode.blocklist": "Seznam blokovaných",
  "episode.overview": "Přehled",
  "episode.fileOnDisk": "Soubor na disku",
  "episode.airDate": "Datum vysílání",
  "episode.numberLabel": "Epizoda",
  "episode.quality": "Kvalita",
  "episode.missing": "Chybí",
  "episode.noBlockedReleases":
    "Pro tuto epizodu nejsou zaznamenána žádná blokovaná vydání.",
  "episode.untitledRelease": "Vydání bez názvu",
  "episode.filler": "Výplň",
  "episode.recap": "Shrnutí",
  "episode.titleTba": "Bude upřesněno",
  "episode.special": "Speciál",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Alternativní",
  "seasonSection.seasonSearchResults": "Výsledky hledání pro {{season}}",
  "seasonSection.noEpisodeRecords":
    "Pro tuto řadu nejsou žádné záznamy epizod.",
  "seriesOverview.selectColumn": "Vybrat",
  "seriesOverview.layoutSeasonOther": "Ostatní epizody",
  "seriesOverview.officialEpisodeNumber": "Oficiální číslo: {{number}}",
  "seriesOverview.selectEpisodeForDelete": "Vybrat {{name}}",
  "seriesOverview.selectSeasonForDelete": "Vybrat všechny epizody v {{name}}",
  "seriesOverview.deleteSelectedEpisodeFiles": "Smazat vybrané ({{count}})",
  "seriesOverview.deleteEpisodeFilesTitle": "Smazat soubory vybraných epizod",
  "seriesOverview.deleteEpisodeFilesDescription":
    "Tímto se trvale smažou soubory na disku pro vybrané epizody. Záznamy epizod zůstanou zachovány.",
  "seriesOverview.deleteEpisodeFilesSummary":
    "Souborů: {{files}} · epizod: {{episodes}}",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "Souborů, které se nepodařilo zobrazit v náhledu: {{count}}. Jejich smazání může selhat.",
  "mediaFile.pendingScan": "Čeká na kontrolu",
  "mediaFile.scanFailed": "Kontrola selhala",
  "mediaFile.reviewRequired": "Vyžaduje kontrolu",
  "mediaFile.discReviewInventory":
    "Tituly z poslední inspekce. Uložený výběr a mapování epizod zůstávají v platnosti, dokud neuložíte ověřenou volbu.",
  "scoring.current": "Aktuální skóre",
  "scoring.score": "Skóre",
  "scoring.previous": "Předchozí skóre",
  "scoring.change": "Změna",
  "scoring.decision": "Rozhodnutí",
  "scoring.manualOverride": "Ruční výběr",
  "scoring.needsRefresh": "Vyžaduje obnovení",
  "scoring.timeSensitive": "Časově citlivé",
  "scoring.customRule": "Vlastní pravidlo",
  "scoring.systemRule": "Systémové pravidlo",
  "scoring.rejected": "Zamítnuto",
  "scoring.refreshOne": "Obnovit skóre",
  "scoring.refreshSelected": "Obnovit skóre",
  "scoring.refreshFailed":
    "Skóre se nepodařilo obnovit. Zkontrolujte výběr a oprávnění.",
  "mediaFile.primary": "Primární",
  "mediaFile.additional": "Doplňkové",
  "mediaFile.makePrimary": "Nastavit jako primární",
  "mediaFile.audioCount": "Zvuk: {{count}}",
  "mediaFile.commentary": "Komentář",
  "mediaFile.audioDescription": "Audiopopis",
  "mediaFile.hearingImpaired": "Pro neslyšící",
  "mediaFile.program": "Program {{id}}",
  "mediaFile.discTitle": "Titul pro přehrávání disku",
  "mediaFile.discReviewAction": "Disk vyžaduje pozornost",
  "mediaFile.discOutcomeAutomatic":
    "Přehrává se titul {{id}} ({{duration}}), vybraný automaticky jako nejdelší úplný titul.",
  "mediaFile.discOutcomeManual":
    "Přehrává se titul {{id}} ({{duration}}), vybraný vámi. Automatický výběr je pro tento disk vypnutý.",
  "mediaFile.discOutcomeUnselected":
    "Nepodařilo se vybrat žádný přehratelný titul. Vyberte jeden níže.",
  "mediaFile.discOutcomeIncomplete":
    "Inspekce vybraného titulu se nedokončila ({{status}}). Vyberte úplný titul nebo soubor znovu zkontrolujte.",
  "mediaFile.discChooseTitle": "Který titul se má přehrávat",
  "mediaFile.discAutomaticCurrent": "Aktuálně titul {{id}}",
  "mediaFile.discTitleChapterCount": "Kapitol: {{count}}",
  "mediaFile.discTitleAudioCount": "Zvukových stop: {{count}}",
  "mediaFile.discTitleNotSelectable": "Inspekce {{status}}",
  "mediaFile.discTitleMissing": "Na disku už není",
  "mediaFile.discPlaying": "Přehrává se",
  "mediaFile.discUseTitle": "Použít tento titul",
  "mediaFile.discStreamsAndChapters": "Stopy a kapitoly",
  "mediaFile.discTechnicalDetails": "Technické podrobnosti",
  "mediaFile.discTitleIdentity": "Titul {{id}}",
  "mediaFile.discInspectTitles": "Prozkoumat stopy a kapitoly titulu",
  "mediaFile.discAngleInventory":
    "Úhlů pohledu: {{count}}. Inspekce médií pokrývá první dostupný úhel pohledu.",
  "mediaFile.discTitleAliases": "Rovnocenná ID titulu: {{ids}}",
  "mediaFile.discTitleBudgetExhausted":
    "Inspekce tohoto titulu vyčerpala svůj rozpočet na sondování.",
  "mediaFile.discTitleStreams": "Stopy titulu",
  "mediaFile.discTitleStreamsUnknown":
    "Pro tento titul se nepodařilo získat žádná metadata stop.",
  "mediaFile.discTitleChapters": "Kapitoly titulu",
  "mediaFile.discTitleChaptersUnknown":
    "Pro tento titul se nepodařilo získat žádná metadata kapitol.",
  "mediaFile.discChapterIdentity": "Kapitola {{id}}",
  "mediaFile.discEpisodeMapping": "Mapovat tituly disku na epizody",
  "mediaFile.discMappingScope":
    "Zvolte jednu epizodu pro každý autorský titul přehrávání. Nenamapované tituly nezpřístupní žádné epizody. ISO zůstává jedním souborem.",
  "mediaFile.discMappingSave": "Uložit mapování epizod",
  "mediaFile.discMappingFailed": "Mapování epizod se nepodařilo uložit",
  "mediaFile.discMappingLoading": "Načítání epizod…",
  "mediaFile.discMappingNone": "Žádná epizoda",
  "mediaFile.discAutomatic": "Automaticky nejdelší platný titul",
  "mediaFile.discSaving": "Probíhá inspekce titulu…",
  "mediaFile.discSelectionFailed": "Výběr titulu disku se nepodařilo uložit",
  "mediaFile.analysisHeading": "Inspekce médií {{status}}",
  "mediaFile.analysisLatestInspection":
    "Poslední inspekce {{status}} v {{time}}",
  "mediaFile.analysisPreviousRetained":
    "Předchozí uložená inspekce zůstává zachována.",
  "mediaFile.analysisNoneSaved":
    "Pro tento soubor nebyla uložena žádná inspekce.",
  "mediaFile.analysisBudgetExhausted": "Rozpočet na inspekci byl vyčerpán.",
  "mediaFile.analysisSummary":
    "Trvání {{duration}} · celkově {{overall}} · video {{video}}",
  "mediaFile.analysisBudgetStopped":
    "Inspekce se zastavila u svého rozpočtu na sondování.",
  "mediaFile.analysisProgram": "Program {{id}}",
  "mediaFile.analysisProgramStreams": "stopy {{ids}}",
  "mediaFile.analysisSelected": "vybráno",
  "mediaFile.analysisChapters": "Kapitoly",
  "mediaFile.analysisAttachments": "Přílohy",
  "mediaFile.analysisUnknownType": "neznámý typ",
  "mediaFile.analysisBytes": "{{count}} B",
  "mediaFile.analysisCaptionService":
    "{{standard}} titulkovací služba {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "neznámý jazyk",
  "mediaFile.streamUnknownCodec": "neznámý kodek",
  "mediaFile.streamLanguage": "Jazyk",
  "mediaFile.streamProfileLevel": "Profil / úroveň",
  "mediaFile.streamBitrate": "Datový tok",
  "mediaFile.streamEstimatedBitrate": "Odhadovaný datový tok",
  "mediaFile.streamDimensions": "Rozměry",
  "mediaFile.streamPixelFormat": "Formát pixelů / hloubka",
  "mediaFile.streamFieldOrder": "Pořadí půlsnímků",
  "mediaFile.streamAspectRotation": "Poměr stran / rotace",
  "mediaFile.streamDeclaredFrameRate": "Deklarovaná snímková frekvence",
  "mediaFile.streamObservedFrameRate": "Pozorovaná snímková frekvence",
  "mediaFile.streamVfrUnknown": "proměnná snímková frekvence neznámá",
  "mediaFile.streamVfrObserved": "pozorována proměnná snímková frekvence",
  "mediaFile.streamVfrNotObserved": "konstantní snímková frekvence",
  "mediaFile.streamHdr": "Signály HDR",
  "mediaFile.streamNoHdr": "žádné",
  "mediaFile.streamColor": "Primární barvy / přenos / matice",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "Masterovací jas",
  "mediaFile.streamDolbyVision": "Profil Dolby Vision / kompatibilita",
  "mediaFile.streamChannels": "Kanály / rozložení",
  "mediaFile.streamSampleRate": "Vzorkovací frekvence / formát",
  "mediaFile.streamSampleDepth": "Bitová hloubka vzorku",
  "mediaFile.streamUnknownLayout": "neznámé rozložení",
  "mediaFile.diagnose": "Prozkoumat strukturální hlavičky",
  "mediaFile.diagnosing": "Probíhá kontrola hlaviček…",
  "mediaFile.diagnosticsFailed": "Tento soubor se nepodařilo zkontrolovat",
  "mediaFile.diagnosticsScope":
    "Omezené vzorkování hlaviček neověřuje každý paket ani dekódovaný obraz a zvukový obsah.",
  "mediaFile.diagnosticsRead":
    "Přečteno bajtů: {{bytes}} za {{milliseconds}} ms",
  "mediaFile.diagnosticsSamples":
    "Vzorkováno přenosových paketů: {{packets}}, hlaviček snímků: {{frames}}",
  "mediaFile.diagnosticsCoverage": "Prozkoumáno {{percent}} % zdrojových bajtů",
  "mediaFile.diagnosticsRanges": "Prozkoumané rozsahy bajtů",
  "mediaFile.diagnosticsTruncated":
    "Některé rozsahy nebo upozornění byly vynechány, protože byl dosažen limit hlášení.",
  "mediaFile.subtitleCount": "Titulky: {{count}}",
  "mediaFile.delete": "Smazat soubor",
  "mediaFile.markBad": "Označit jako vadné",
  "mediaFile.markBadFile": "Označit jako vadné: {{file}}",
  "mediaFile.numberedVersion": "Verze souboru {{number}}",
  "mediaFile.markBadDescription":
    "Nahlásit {{file}} jako vadný. O dalším postupu rozhodnou pravidla hlášení nebo operátor.",
  "mediaFile.markBadOnly": "Jen označit jako vadné",
  "mediaFile.markBadOnlyHint":
    "Ponechat soubor na disku a označit ho jako vadný, aby se stejný soubor pro tento titul znovu neimportoval.",
  "mediaFile.markBadDeleteSearch": "Označit jako vadné, smazat a hledat",
  "mediaFile.markBadDeleteSearchHint":
    "Navíc požádat operátora o smazání souboru a hledání náhrady.",
  "mediaFile.markBadReason": "Co je s tímto souborem špatně?",
  "mediaIssue.reasonLabel": "Důvod",
  "mediaIssue.reason.corrupted": "Nepřehrává se nebo se přehrává poškozeně",
  "mediaIssue.reason.wrongContent": "Nesprávný film nebo epizoda",
  "mediaIssue.reason.wrongLanguage": "Nesprávný jazyk zvuku",
  "mediaIssue.reason.audioOutOfSync": "Zvuk není synchronizovaný",
  "mediaIssue.reason.poorQuality": "Mnohem horší, než naznačuje jeho kvalita",
  "mediaIssue.reason.other": "Něco jiného",
  "mediaFile.submitBadReport": "Odeslat hlášení",
  "mediaFile.markBadSubmitted": "Hlášení vadného média bylo odesláno",
  "mediaFile.markBadApplied": "Soubor byl označen jako vadný",
  "mediaFile.markBadDeleting":
    "Soubor označen jako vadný. Mažu ho a hledám náhradu.",
  "mediaFile.markBadSubmitFailed":
    "Hlášení se nepodařilo odeslat. Ověřte, že je tato verze stále dostupná, a zkuste to znovu.",
  "mediaIssue.reviewTitle": "Kontrola vadných médií",
  "mediaIssue.reviewHint":
    "Označení vadného souboru lze zrušit v blokovaných vydáních jeho titulu.",
  "mediaIssue.library": "Knihovna",
  "mediaIssue.reviewStatus": "Stav kontroly",
  "mediaIssue.pending": "Čeká na kontrolu",
  "mediaIssue.approved": "Přijato",
  "mediaIssue.rejected": "Zamítnuto",
  "mediaIssue.canceled": "Zrušeno",
  "mediaIssue.allReports": "Všechna hlášení",
  "mediaIssue.noPending": "V této knihovně nečekají na kontrolu žádná hlášení.",
  "mediaIssue.noReports": "V této knihovně nejsou žádná hlášení vadných médií.",
  "mediaIssue.reportsFailed":
    "Hlášení se nepodařilo načíst. Obnovte stránku a zkuste to znovu.",
  "mediaIssue.previousPage": "Předchozí stránka",
  "mediaIssue.nextPage": "Další stránka",
  "mediaIssue.viewReport": "Zobrazit hlášení",
  "mediaIssue.hideReport": "Skrýt hlášení",
  "mediaIssue.episodes": "Epizody",
  "mediaIssue.requestedAction": "Požadovaná akce",
  "mediaIssue.approvedAction": "Provedená akce",
  "mediaIssue.executionError": "Chyba provedení",
  "mediaIssue.notStarted": "Žádná akce nezahájena",
  "mediaIssue.blocked": "Označeno jako vadné",
  "mediaIssue.deleting": "Mazání",
  "mediaIssue.deleteFailed": "Smazání selhalo",
  "mediaIssue.noEligibleRelease": "Žádné vhodné náhradní vydání",
  "mediaIssue.downloadQueued": "Stažení náhrady zařazeno do fronty",
  "mediaIssue.replacementImported": "Náhrada importována",
  "mediaIssue.searching": "Hledání náhrady",
  "mediaIssue.delete": "Smazat",
  "mediaIssue.deleteTitle": "Smazat tento soubor a hledat znovu?",
  "mediaIssue.deleteHint":
    "Soubor se označí jako vadný a smaže se, spolu s případnou kopií ve složce stahování. Scryer pak vyhledá náhradu.",
  "mediaIssue.deleteRecycleHint":
    "Soubor se označí jako vadný a přesune do koše, spolu s případnou kopií ve složce stahování. Scryer pak vyhledá náhradu.",
  "mediaIssue.deletePermanentHint":
    "Koš je vypnutý. Soubor se označí jako vadný a trvale smaže, spolu s případnou kopií ve složce stahování. Scryer pak vyhledá náhradu.",
  "mediaIssue.deleteAndSearch": "Smazat a hledat",
  "mediaIssue.markBadKeepFile": "Označit jako vadné, ponechat soubor",
  "mediaIssue.markBadTitle": "Označit tento soubor jako vadný?",
  "mediaIssue.markBadHint":
    "Soubor zůstane na disku. Stejný soubor se pro tento titul znovu neimportuje.",
  "mediaIssue.rejectTitle": "Zamítnout toto hlášení?",
  "mediaIssue.hardLinkedPair":
    "Tento soubor je pevně propojen se svou kopií ve složce stahování, takže oba názvy ukazují na stejná data. Smazání uvolní místo, jen pokud zmizí oba názvy. Smažte oba názvy, nebo akci zrušte.",
  "mediaIssue.deleteBothNames": "Smazat oba názvy",
  "mediaIssue.unexpectedPreviewScope":
    "Náhled neurčuje právě jeden soubor média, takže tento soubor nelze smazat.",
  "mediaIssue.reviewSaved":
    "Kontrola uložena. Stav provedení uvidíte v sekci Všechna hlášení.",
  "mediaIssue.recycleBinUnavailable":
    "Koš je zapnutý, ale nelze ho použít, takže nic nebylo smazáno. Zkontrolujte jeho nastavení, nebo soubor označte jako vadný a ponechte ho.",
  "mediaIssue.remediationUnavailable":
    "Toto hlášení není způsobilé pro vybranou akci.",
  "mediaIssue.reportedFileChanged":
    "Nahlášený soubor už neodpovídá hlášení. Požádejte o nové hlášení pro aktuální soubor.",
  "mediaIssue.reject": "Zamítnout",
  "mediaIssue.rejectHint":
    "Soubor nebude označen jako vadný a na disku se nic nezmění.",
  "subtitle.batchProgress":
    "Hledání titulků: zpracováno {{completed}} z {{total}}.",
  "subtitle.batchCompleted":
    "Hledání titulků dokončeno: staženo {{downloaded}}, položky s varováním: {{warnings}}.",
  "subtitle.batchRunFailed":
    "Hledání titulků selhalo. Zkontrolujte podrobnosti úlohy a zkuste to znovu.",
  "subtitle.batchSearch": "Hledat titulky",
  "subtitle.batchQueued": "Hledání titulků bylo zařazeno do fronty na pozadí.",
  "subtitle.batchFailed": "Hledání titulků se nepodařilo zařadit do fronty.",
  "subtitle.batchSelectionInvalid":
    "Vyberte jednu až 1000 epizod ze stejného seriálu.",
  "subtitle.batchLanguagesRequired":
    "Před hledáním nastavte požadované jazyky titulků.",
  "subtitle.batchAlreadyRunning": "Dávka titulků epizod už běží.",
  "subtitle.search": "Hledat titulky",
  "subtitle.searching": "Hledání…",
  "subtitle.download": "Stáhnout",
  "subtitle.downloading": "Stahování…",
  "subtitle.noResults": "Nenalezeny žádné titulky",
  "subtitle.score": "Skóre",
  "subtitle.scoreWithValue": "Skóre: {{score}}",
  "subtitle.hearingImpaired": "HI",
  "subtitle.forced": "Vynucené",
  "subtitle.aiTranslated": "AI",
  "subtitle.machineTranslated": "Strojový překlad",
  "subtitle.external": "Externí",
  "subtitle.manualSearch": "Ruční hledání",
  "subtitle.providersRequiredTitle": "Vyžadován poskytovatel titulků",
  "subtitle.providersRequiredBody":
    "Před hledáním titulků přidejte a zapněte alespoň jednoho poskytovatele titulků.",
  "subtitle.providersRequiredAction": "Otevřít poskytovatele titulků",
  "subtitle.providerUnavailableTitle": "Služba titulků nedostupná",
  "subtitle.providerUnavailableBody":
    "Služba titulků je pro tento soubor momentálně nedostupná.",
  "subtitle.subtitlesDisabledTitle": "Stahování titulků je vypnuté",
  "subtitle.subtitlesDisabledBody":
    "Před hledáním titulků zapněte stahování titulků v nastavení titulků.",
  "subtitle.blocklist": "Seznam blokovaných",
  "subtitle.blocklisted": "Titulky přidány na seznam blokovaných",
  "subtitle.deleted": "Titulky smazány",
  "subtitle.onDisk": "Na disku",
  "subtitle.releaseInfo": "Vydání",
  "subtitle.provider": "Poskytovatel",
  "subtitle.flags": "Příznaky",
  "subtitle.synced": "Synchronizováno",
  "settings.fillerPolicyLabel": "Zásady pro filler epizody",
  "settings.fillerPolicyDownloadAll": "Stahovat všechny epizody",
  "settings.fillerPolicySkipFiller": "Přeskočit filler epizody",
  "settings.recapPolicyLabel": "Zásady pro epizody se shrnutím",
  "settings.recapPolicyDownloadAll": "Stahovat všechny epizody",
  "settings.recapPolicySkipRecap": "Přeskočit epizody se shrnutím",
  "settings.releaseNumberingLabel": "Číslování vydání",
  "settings.releaseNumberingAuto": "Automaticky",
  "settings.releaseNumberingOfficial": "Oficiální pořadí",
  "settings.releaseNumberingAlternate": "Alternativní pořadí",
  "settings.releaseNumberingDvd": "Pořadí dle DVD",
  "settings.releaseNumberingHelper":
    "Jak se čtou čísla epizod v názvech vydání.",
  "settings.libraryNumberingLabel": "Číslování knihovny",
  "settings.libraryNumberingOfficial": "Oficiální řady",
  "settings.libraryNumberingCommunity": "Komunitní řady",
  "settings.libraryNumberingSameAsOfficial":
    "U tohoto seriálu stejné jako oficiální",
  "settings.libraryNumberingSwitchTitle":
    "Přejmenovat soubory podle nového číslování knihovny",
  "settings.libraryNumberingSwitched": "Číslování knihovny změněno",
  "settings.monitorSpecialsLabel": "Sledovat speciály a OVA",
  "settings.monitorSpecialsDescription":
    "Při přidání anime automaticky sledovat speciální epizody a OVA",
  "settings.interSeasonMoviesLabel": "Filmy mezi řadami",
  "settings.interSeasonMoviesDescription":
    "Vytvářet narativní položky pro kanonické filmy mezi řadami",
  "settings.monitorFillerMoviesLabel": "Sledovat filler filmy",
  "settings.monitorFillerMoviesDescription":
    "Zahrnout do fronty stahování filmy klasifikované jako filler",
  "settings.importModeLabel": "Režim importu",
  "settings.importModeDescription":
    "Zvolte, zda Scryer po ověřeném importu do knihovny zachová soubor na straně stahování, nebo ho odstraní.",
  "settings.importModeHardlinkCopy": "Pevný odkaz / Kopie",
  "settings.importModeMove": "Přesunout",
  "settings.setPermissionsLinuxLabel": "Nastavit oprávnění Unix",
  "settings.setPermissionsLinuxDescription":
    "Použít nastavený režim souboru a skupinu u importů na Unixu. Číselné skupiny se považují za GID.",
  "settings.fileChmodLabel": "Chmod souboru",
  "settings.folderChmodLabel": "Chmod složky",
  "settings.chownGroupLabel": "Vlastnící skupina",
  "settings.fileChmodDeriveFromFolder": "Odvodit z chmodu složky",
  "settings.chmodPresetOwnerWriteEveryoneRead": "Vlastník zápis, ostatní čtení",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "Vlastník a skupina zápis, ostatní čtení",
  "settings.chmodPresetOwnerGroupWrite": "Vlastník a skupina zápis",
  "settings.chmodPresetOwnerWriteGroupRead": "Vlastník zápis, skupina čtení",
  "settings.chmodPresetEveryoneWrite": "Všichni zápis",
  "settings.chmodPresetCustom": "Vlastní",
  "settings.sidecarFilesTitle": "Doprovodné soubory",
  "settings.libraryFullHashBackfillTitle": "Hashování na pozadí",
  "settings.libraryFullHashBackfillLabel": "Hashovat soubory v noci",
  "settings.libraryFullHashBackfillDescription":
    "Jednou v noci přečte každý soubor této knihovny a uloží úplný hash jeho obsahu. Vypněte to u knihoven na discích, které necháváte uspané; hash souboru se pak přečte jen tehdy, když ho potřebuje přesun, import nebo kontrola.",
  "settings.libraryFullHashBackfillDisableTitle": "Vypnout noční hashování?",
  "settings.libraryFullHashBackfillDisableWarning":
    "Vypnutím se snižuje schopnost Scryeru zajistit, že určité přesuny souborů jsou na 100 % bezpečné.",
  "settings.libraryFullHashBackfillDisableConfirm": "Vypnout",
  "settings.libraryFullHashBackfillEnabledStatus":
    "Noční hashování pro tuto knihovnu zapnuto.",
  "settings.libraryFullHashBackfillDisabledStatus":
    "Noční hashování pro tuto knihovnu vypnuto.",
  "settings.identityStorageTitle": "Identita a úložiště",
  "settings.mediaProfilesTitle": "Mediální profily",
  "settings.mediaProfilesHelp":
    "Ponechte na „Zdědit výchozí z katalogu“ pro sledování katalogu, nebo přepište pro jednotlivé knihovny. Výsledná hodnota se zobrazuje pod každým ovládacím prvkem.",
  "settings.importBehaviorTitle": "Chování při importu",
  "settings.libraryUnsavedChanges": "Neuložené změny",
  "settings.nfoWriteOnImportLabel": "Zapsat NFO při importu",
  "settings.nfoWriteOnImportDescription":
    "Zapisovat metadatové soubory .nfo kompatibilní s Kodi/Jellyfin/Emby vedle importovaných médií; existující soubor .nfo se nikdy nepřepíše",
  "settings.plexmatchWriteOnImportLabel": "Zapsat .plexmatch při importu",
  "settings.plexmatchWriteOnImportDescription":
    "Zapisovat nápovědné soubory Plex pro přesné párování seriálů bez odhadování podle názvu",
  "settings.minAvailabilityLabel": "Minimální dostupnost",
  "settings.minAvailability.default": "Použít výchozí z knihovny",
  "settings.minAvailability.announced": "Oznámeno",
  "settings.minAvailability.in_cinemas": "V kinech",
  "settings.minAvailability.released": "Vydáno",
  "status.titleRequired": "Název je povinný.",
  "status.facetRequired": "Oblast je povinná.",
  "status.catalogAddSuccess": "{{name}} přidáno do katalogu.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}} přidáno do katalogu. Automatické vyhledávání zařazeno do fronty.",
  "status.requestSubmitted": "Žádost o {{name}} byla odeslána.",
  "status.queueSuccess": "{{name}} zařazeno do fronty",
  "status.primaryMovieFileUpdated": "Primární soubor filmu aktualizován",
  "status.blocklistEntryCleared": "Blokované vydání odebráno",
  "status.episodeFilesDeleteQueued":
    "Zařazeno do fronty smazání souborů epizod: {{count}}",
  "status.episodeFilesDeleted": "Smazáno souborů epizod: {{count}}",
  "status.mediaFileDeleteQueued":
    "Smazání mediálního souboru zařazeno do fronty",
  "status.mediaFileDeleted": "Mediální soubor smazán",
  "status.queuedLatest": "Nejnovější vydání pro {{name}} zařazeno do fronty",
  "status.nothingFound": "Nebyly nalezeny žádné výsledky.",
  "status.searchingTvdb": "Hledání metadat TVDB pro „{{query}}“.",
  "status.foundTvdb": "Nalezeno výsledků TVDB: {{count}}.",
  "status.foundNzb": "Nalezeno výsledků NZBGeek: {{count}}.",
  "status.renamePreviewGenerated":
    "Náhled přejmenování připraven. Soubory k přejmenování: {{renamable}} (celkem: {{total}}).",
  "status.renameQueued":
    "Přejmenování probíhá na pozadí; průběh se zobrazuje v Aktivitě.",
  "status.releaseMissingCandidateToken":
    "Vybranému vydání chybí ověřený token kandidáta.",
  "status.searchResultsExpired":
    "Platnost výsledků hledání vypršela, vyhledejte prosím znovu",
  "status.deleteCatalogConfirm":
    "Odebrat {{name}} z katalogu? Pomocí volby níže lze také odstranit lokální soubory.",
  "status.bulkMonitorSuccess": "Sledováno titulů: {{count}}.",
  "status.bulkMonitorPartial":
    "Sledováno titulů: {{count}}; selhalo: {{failed}}.",
  "status.bulkMonitorFailed":
    "Nepodařilo se nastavit sledování vybraných titulů.",
  "status.bulkUnmonitorSuccess": "Zrušeno sledování titulů: {{count}}.",
  "status.bulkUnmonitorPartial":
    "Zrušeno sledování titulů: {{count}}; selhalo: {{failed}}.",
  "status.bulkUnmonitorFailed":
    "Nepodařilo se zrušit sledování vybraných titulů.",
  "status.bulkTitleUpdateSuccess": "Aktualizováno titulů: {{count}}.",
  "status.bulkTitleUpdatePartial":
    "Aktualizováno titulů: {{count}}; selhalo: {{failed}}.",
  "status.bulkTitleUpdateFailed": "Nepodařilo se aktualizovat vybrané tituly.",
  "status.bulkDeletePreviewFailed":
    "Nepodařilo se připravit náhled smazání pro vybrané tituly: {{failed}}.",
  "status.bulkTitleDeleteFailed": "Nepodařilo se smazat vybrané tituly.",
  "status.bulkRenamePreviewFailed":
    "Nepodařilo se zobrazit náhled přejmenování pro tituly: {{failed}}.",
  "status.bulkRenameFailed": "Nepodařilo se přejmenovat vybrané tituly.",
  "status.bulkRenameQueued":
    "Přejmenování titulů probíhá na pozadí: {{count}}; průběh se zobrazuje v Aktivitě.",
  "status.bulkRenameForbidden":
    "Nemáte oprávnění přejmenovat tituly ve všech vybraných knihovnách.",
  "status.titleMatchUpdated": "Shoda pro {{name}} aktualizována.",
  "status.languageChanged": "Jazyk rozhraní nastaven na {{language}}.",
  "status.languageSaveFailed":
    "Jazyk se nepodařilo uložit do vašeho profilu; ostatní prohlížeče si ponechají svůj aktuální jazyk.",
  "status.catalogViewSaveFailed":
    "Toto rozvržení se nepodařilo uložit do vašeho profilu; platí pouze v tomto prohlížeči.",
  "status.editingIndexer": "Úprava indexeru {{name}}",
  "status.editingDownloadClient": "Úprava klienta pro stahování {{name}}",
  "status.editingSubtitleProvider": "Úprava poskytovatele titulků {{name}}",
  "status.deletingUser": "Smazat uživatele {{name}}?",
  "status.deletingUserListsWarning":
    "Smažou se i seznamy, které tento uživatel sleduje, a jejich historie synchronizace.",
  "status.userDeleted": "Uživatel {{name}} smazán.",
  "status.userLoginEnabled": "Přihlašování pro {{name}} zapnuto.",
  "status.userLoginDisabled": "Přihlašování pro {{name}} vypnuto.",
  "status.deletingIndexer": "Smazat indexer {{name}}?",
  "status.deletingSubtitleProvider": "Smazat poskytovatele titulků {{name}}?",
  "status.userRequired": "Uživatelské jméno a heslo jsou povinné.",
  "status.passwordRequired": "Heslo je povinné.",
  "status.failedToCreate": "Vytvoření položky selhalo.",
  "status.failedToDelete": "Smazání položky selhalo.",
  "status.failedToLoad": "Načtení dat selhalo.",
  "status.failedToUpdate": "Aktualizace položky selhala.",
  "status.managePermissionsRequired":
    "Pro úpravu oprávnění je vyžadováno oprávnění Spravovat oprávnění.",
  "status.indexerCreated": "Indexer uložen.",
  "status.indexerUpdated": "Indexer aktualizován.",
  "status.indexerSynced":
    "Synchronizovány indexery spravované uživatelem {{name}}.",
  "status.mismatchRecoveryQueued":
    "Zařazeno do fronty položek obnovy neshody: {{count}}.",
  "status.titleScanSuccess":
    "Kontrola dokončena. Importováno: {{imported}}, přeskočeno: {{skipped}}, nespárováno: {{unmatched}}.",
  "status.titleMonitoringEnabled": "Sledování titulu zapnuto.",
  "status.titleMonitoringDisabled": "Sledování titulu vypnuto.",
  "status.indexerDeleted": "Indexer {{name}} smazán.",
  "plugins.failure.invalidConfig":
    "Plugin nemohl použít toto nastavení. Zkontrolujte ho a zkuste to znovu.",
  "plugins.failure.authFailed":
    "Služba odmítla přihlašovací údaje. Zkontrolujte klíč API, uživatelské jméno nebo heslo.",
  "plugins.failure.rateLimited":
    "Služba požádala Scryer, aby zpomalil. Zkuste to znovu za chvíli.",
  "plugins.failure.upstreamUnavailable":
    "Službu se nepodařilo kontaktovat nebo neodpověděla. Zkontrolujte adresu a zkuste to znovu.",
  "plugins.failure.unsupported": "Plugin toto nepodporuje.",
  "plugins.failure.temporary":
    "Plugin narazil na dočasný problém. Zkuste to znovu za chvíli.",
  "plugins.failure.permanent":
    "Plugin nemohl tento požadavek dokončit. Opakování nepomůže, dokud se něco nezmění.",
  "plugins.failure.hostFailure":
    "Plugin neočekávaně skončil. Podrobnosti najdete v protokolu Scryeru.",
  "plugins.failure.timedOut": "Plugin odpovídal příliš dlouho.",
  "plugins.failure.resourceLimit": "Pluginu došla paměť.",
  "plugins.failure.withDetail": "{{reason}} Podrobnosti: {{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "Služba odmítla uživatelské jméno nebo heslo. Zkontrolujte obojí a zkuste to znovu.",
  "plugins.failure.invalidApiKey":
    "Služba odmítla klíč API. Zkontrolujte klíč a zkuste to znovu.",
  "plugins.failure.invalidPasskey":
    "Služba odmítla přístupový klíč. Zkontrolujte ho a zkuste to znovu.",
  "plugins.failure.invalidCookie":
    "Služba odmítla soubor cookie relace. Zkopírujte z prohlížeče nový cookie a zkuste to znovu.",
  "plugins.failure.captchaRequired":
    "Služba vyžaduje CAPTCHU. Přihlaste se jednou na jejím webu a zkuste to znovu.",
  "plugins.failure.twoFactorRequired":
    "Služba pro toto přihlášení vyžaduje dvoufaktorový kód. Použijte místo toho klíč API nebo aplikační heslo.",
  "plugins.failure.accountBanned":
    "Služba tento účet zablokovala. Pro vyřešení kontaktujte přímo službu.",
  "plugins.failure.accountDisabled":
    "Služba tento účet vypnula. Zkontrolujte účet na webu služby.",
  "plugins.failure.endpointNotFound":
    "Službu se na této adrese nepodařilo najít. Zkontrolujte URL a základní cestu.",
  "plugins.failure.tlsError":
    "Zabezpečené připojení ke službě selhalo. Zkontrolujte adresu a její certifikát.",
  "plugins.failure.invalidResponse":
    "Služba poslala odpověď, kterou plugin nedokázal přečíst. Zkontrolujte, zda adresa směřuje na správnou službu.",
  "plugins.failure.quotaExceeded":
    "Účet vyčerpal svou kvótu u této služby. Počkejte na její obnovení nebo zvyšte limit.",
  "plugins.failure.itemNotFound": "Služba již tuto položku nemá.",
  "plugins.failure.downloadRejected":
    "Klient pro stahování toto stažení odmítl.",
  "plugins.failure.pathNotWritable":
    "Plugin nemohl zapisovat do nastavené složky. Zkontrolujte, zda existuje a je zapisovatelná.",
  "plugins.failure.unknown": "Plugin nahlásil problém: {{code}}.",
  "status.testingIndexerConnection": "Testování připojení…",
  "status.indexerConnectionTestPassed": "Test připojení indexeru úspěšný.",
  "status.indexerConnectionTestFailed": "Test připojení indexeru selhal.",
  "status.testingSubtitleProviderConnection":
    "Testuje se připojení k poskytovateli titulků…",
  "status.subtitleProviderConnectionTestPassed":
    "Test připojení k poskytovateli titulků byl úspěšný.",
  "status.subtitleProviderConnectionTestFailed":
    "Test připojení k poskytovateli titulků selhal.",
  "status.ruleCreated": "Pravidlo uloženo.",
  "status.ruleUpdated": "Pravidlo aktualizováno.",
  "status.ruleDeleted": "Pravidlo {{name}} smazáno.",
  "status.ruleToggled": "Pravidlo {{name}} {{state}}.",
  "status.editingRule": "Úprava pravidla {{name}}",
  "status.deletingRule": "Smazat pravidlo {{name}}?",
  "status.mediaServerCreated": "Připojení mediálního serveru uloženo.",
  "status.mediaServerRefreshSubscriptionFailed":
    "Připojení mediálního serveru uloženo, ale tyto odběry obnovení knihovny nebyly vytvořeny: {{events}}. {{reason}}",
  "status.mediaServerUpdated": "Připojení mediálního serveru aktualizováno.",
  "status.mediaServerDeleted": "Mediální server {{name}} smazán.",
  "status.plexServersDiscovered": "Servery Plex načteny.",
  "status.editingMediaServer": "Úprava mediálního serveru {{name}}",
  "status.deletingMediaServer": "Smazat mediální server {{name}}?",
  "status.testingMediaServerConnection":
    "Testuje se připojení k serveru {{server}}…",
  "status.mediaServerConnectionTestPassed":
    "Test připojení k serveru {{server}} byl úspěšný.",
  "status.mediaServerConnectionTestFailed":
    "Test připojení k serveru {{server}} selhal.",
  "status.downloadClientCreated": "Klient pro stahování uložen.",
  "status.downloadClientUpdated": "Klient pro stahování aktualizován.",
  "status.downloadClientDeletedWithMappings":
    "Klient pro stahování {{name}} smazán. Indexerů vráceno na automatický režim: {{count}}.",
  "status.indexerDownloadClientMappingSaving":
    "Ukládá se směrování klienta pro stahování…",
  "status.indexerDownloadClientMappingSaved":
    "Směrování klienta pro stahování uloženo pro {{name}}.",
  "status.testingDownloadClient": "Testuje se připojení k {{client}}…",
  "status.downloadClientConnectionTestPassed":
    "Test připojení k {{client}} byl úspěšný.",
  "status.downloadClientConnectionTestFailed":
    "Test připojení k {{client}} selhal.",
  "status.autoSearchNoCandidates":
    "Pro {{name}} nebylo nalezeno žádné vydání: žádný indexer nevrátil kandidáta. Zkontrolujte kategorie směrování indexerů a stav indexerů.",
  "status.autoSearchAllRejected":
    "Pro {{name}} nebylo nalezeno žádné vydání: automatické vyhledávání odmítlo všechny kandidáty ({{count}}). {{reasons}}",
  "status.queueFailed": "Operace s frontou selhala.",
  "status.grabFailed": "Stažení selhalo.",
  "status.grabResultUnavailable":
    "Stažení skončilo, ale jeho výsledek už není k dispozici. Zkontrolujte frontu stahování.",
  "status.grabOutcomeUnknown":
    "Stažení se nepodařilo sledovat až do konce. Zkontrolujte frontu stahování.",
  "status.apiError": "Požadavek selhal",
  "status.permissionDenied": "K této akci nemáte oprávnění.",
  "user.created": "Uživatel {{name}} vytvořen.",
  "user.permissionsUpdated": "Oprávnění pro {{name}} aktualizována.",
  "user.passwordUpdated": "Heslo pro {{name}} aktualizováno.",
  "user.mfaReset": "Ověřovací faktory pro {{name}} resetovány.",
  "profile.accountInfo": "Účet",
  "profile.appearance": "Vzhled",
  "profile.facetVisibility": "Typy médií",
  "profile.facetVisibilityDescription":
    "Zvolte, které typy médií se zobrazují v navigaci, objevování, hledání a výběrech. Tituly, které už máte, zůstanou dostupné.",
  "profile.facetVisibilityLastVisible":
    "Alespoň jeden typ média musí zůstat viditelný.",
  "profile.facetVisibilityDisabledByAdmin":
    "Správce tento typ média vypnul pro všechny.",
  "profile.facetVisibilitySaved": "Předvolba typů médií uložena.",
  "profile.appearanceDescription":
    "Přizpůsobte si, jak Scryer vypadá pro váš účet.",
  "profile.highlightColor": "Zvýrazňovací barva",
  "profile.highlightColorHelp":
    "Používá se u výběru, aktivní navigace, odznaků a hlavních akcí.",
  "profile.highlightColorCustom": "Vlastní barva",
  "profile.highlightColorModel": "Barevný model",
  "profile.highlightColorApply": "Použít barvu",
  "profile.highlightColorCancel": "Zrušit",
  "profile.highlightColorSaved": "Zvýrazňovací barva aktualizována.",
  "profile.highlightColorSaveFailed":
    "Aktualizace zvýrazňovací barvy se nezdařila.",
  "color.indigo": "Indigová",
  "color.violet": "Fialová",
  "color.sky": "Nebeská",
  "color.teal": "Petrolejová",
  "color.emerald": "Smaragdová",
  "color.green": "Zelená",
  "color.cyan": "Azurová",
  "color.rose": "Růžová",
  "color.red": "Červená",
  "color.fuchsia": "Fuchsiová",
  "color.magenta": "Purpurová",
  "color.crab": "Krabí",
  "profile.changePassword": "Změnit heslo",
  "profile.currentPassword": "Současné heslo",
  "profile.newPassword": "Nové heslo",
  "profile.confirmPassword": "Potvrzení hesla",
  "profile.passwordMismatch": "Hesla se neshodují",
  "profile.passwordUpdated": "Heslo bylo úspěšně aktualizováno.",
  "profile.passkeys": "Přístupové klíče",
  "profile.passkeysDescription":
    "Přidejte nebo odeberte přístupové klíče pro rychlejší přihlášení na vašich zařízeních.",
  "profile.passkeyAdd": "Přidat přístupový klíč",
  "profile.passkeyAdding": "Přidává se přístupový klíč…",
  "profile.passkeyLabel": "Přístupový klíč",
  "profile.passkeyCreatedAt": "Vytvořeno",
  "profile.passkeyLastUsedAt": "Naposledy použito",
  "profile.passkeyNeverUsed": "Nikdy nepoužito",
  "profile.passkeyAdded": "Přístupový klíč přidán.",
  "profile.passkeyDeleted": "Přístupový klíč smazán.",
  "profile.passkeyDeleteConfirmTitle": "Smazat přístupový klíč?",
  "profile.passkeyDeleteConfirmDescription":
    "Tento přístupový klíč již nebude možné použít k přihlášení k vašemu účtu.",
  "profile.passkeyDeleteFailed": "Smazání přístupového klíče se nezdařilo.",
  "profile.passkeyOperationFailed": "Požadavek na přístupový klíč selhal.",
  "profile.totp": "Aplikace autentikátoru",
  "profile.totpDescription":
    "Použijte jednorázový kód z aplikace 1Password nebo jiného autentikátoru pro dvoufázové ověření.",
  "profile.totpStartEnrollment": "Nastavit autentikátor",
  "profile.totpOpenSetupLink": "Otevřít odkaz pro nastavení",
  "profile.totpSecret": "Klíč pro nastavení",
  "profile.totpCode": "Jednorázový kód",
  "profile.totpVerifyAndEnable": "Ověřit a zapnout",
  "profile.totpEnabled": "Aplikace autentikátoru zapnuta.",
  "profile.totpDisabled": "Aplikace autentikátoru odpojena.",
  "profile.totpEnabledAt": "Zapnuto",
  "profile.totpLastUsedAt": "Naposledy použito",
  "profile.totpRecoveryRemaining": "Zbývající záložní kódy",
  "profile.totpRecoveryCodes": "Záložní kódy",
  "profile.totpActionDescription":
    "Pro správu tohoto autentikátoru zadejte kód z autentikátoru.",
  "profile.totpDisable": "Odpojit autentikátor",
  "profile.totpRegenerateRecoveryCodes": "Nové záložní kódy",
  "profile.totpRecoveryCodesRegenerated": "Záložní kódy byly obnoveny.",
  "profile.totpOperationFailed": "Požadavek na autentikátor selhal.",
  "profile.linkedAccountsEmpty": "Zatím není propojen žádný externí účet.",
  "profile.linkedAccountsLoadFailed": "Načtení propojených účtů se nezdařilo.",
  "profile.linkAccountLoadFailed": "Načtení možností propojení se nezdařilo.",
  "profile.linkedAccountConnection": "Připojení",
  "profile.linkedAccountUnknownConnection": "Neznámé připojení",
  "profile.linkedAccountStatus": "Stav",
  "profile.linkJellyfinAccount": "Propojit s Jellyfin / Silo",
  "profile.linkPlexAccount": "Propojit s Plex",
  "profile.linkAccountConnection": "Připojení",
  "profile.linkAccountUsername": "Uživatelské jméno",
  "profile.linkAccountChooseAccount": "Vyberte účet",
  "profile.linkAccountAlreadyLinked": "{{username}} (již propojeno)",
  "profile.linkAccountPassword": "Heslo",
  "profile.linkAccountPasswordlessHint":
    "Ponechte prázdné, pokud tento účet Jellyfin nemá heslo. Účty bez hesla lze propojit, ale nelze je použít k přihlášení do Scryeru.",
  "profile.linkAccountSubmit": "Propojit účet",
  "profile.linkAccountCancel": "Zrušit",
  "profile.linkAccountNoConnections":
    "Není k dispozici žádné vhodné připojení.",
  "profile.linkAccountLinked": "Externí účet propojen.",
  "profile.linkAccountFailed": "Propojení externího účtu se nezdařilo.",
  "profile.signInWithPlexToLink": "Přihlásit se přes Plex",
  "profile.unlinkAccount": "Odpojit",
  "profile.linkedAccountUnlinked": "Propojený účet odebrán.",
  "profile.linkedAccountUnlinkFailed": "Odpojení účtu se nezdařilo.",
  "auth.signIn": "Přihlásit se",
  "auth.signingIn": "Přihlašování…",
  "auth.username": "Uživatelské jméno",
  "auth.password": "Heslo",
  "auth.totpCode": "Jednorázový kód",
  "auth.signInFailedGeneric":
    "Přihlášení se nezdařilo. Zkontrolujte přihlašovací údaje a zkuste to znovu.",
  "auth.signInRateLimited":
    "Příliš mnoho pokusů o přihlášení. Počkejte chvíli a zkuste to znovu.",
  "auth.signInWithScryerPassword": "Přihlásit se heslem Scryer",
  "auth.signInWithJellyfin": "Přihlásit se přes Jellyfin / Silo",
  "auth.jellyfinFailed": "Přihlášení přes Jellyfin se nezdařilo.",
  "auth.signInWithPlex": "Přihlásit se přes Plex",
  "auth.plexFailed": "Přihlášení přes Plex se nezdařilo.",
  "auth.plexPinFlowPending": "Dokončete přihlášení v okně Plex.",
  "auth.passkeySigningIn": "Přihlašování přístupovým klíčem…",
  "auth.passkeyUnsupported": "Tento prohlížeč nepodporuje přístupové klíče.",
  "auth.passkeyCancelled": "Požadavek na přístupový klíč byl zrušen.",
  "auth.totpCodeRequired":
    "Pro dokončení přihlášení zadejte jednorázový kód Scryer.",
  "auth.mfaSetupTitle": "Nastavení MFA Scryer",
  "auth.mfaSetupDescription":
    "Přihlášení proběhlo úspěšně. Nastavte si nyní jednorázové kódy Scryer, aby bylo možné ověřit budoucí přihlášení.",
  "auth.mfaSetupStartFailed": "Nastavení MFA se nepodařilo spustit.",
  "auth.mfaSetupCompleteFailed": "Nastavení MFA se nepodařilo dokončit.",
  "auth.mfaSetupCancel": "Zpět na přihlášení",
  "auth.mfaRecoveryCodesDescription":
    "Uložte si tyto záložní kódy na bezpečném místě. Každý kód lze použít jednou, pokud se nedostanete k autentikátoru.",
  "auth.continue": "Pokračovat",
  "auth.logoutButton": "Odhlásit se",
  "nav.wanted": "Požadované",
  "nav.requests": "Žádosti",
  "requests.empty": "Pro tento filtr nejsou žádné čekající žádosti.",
  "requests.emptyMine": "Pro tento filtr nejsou žádné žádosti.",
  "requests.mode.admin": "Fronta",
  "requests.mode.mine": "Moje",
  "requests.approve": "Schválit",
  "requests.approveTitle": "Schválit žádost",
  "requests.approvedQualityProfile": "Schválený profil kvality",
  "requests.approvedMonitorType": "Schválené sledování",
  "requests.dismiss": "Odmítnout",
  "requests.reopen": "Znovu otevřít",
  "requests.requesterFilter.label": "Žadatel",
  "requests.requesterFilter.all": "Všichni žadatelé",
  "status.requestReopened": "Žádost pro {{name}} byla znovu otevřena.",
  "requests.modify": "Upravit",
  "requests.modifyTitle": "Upravit žádost",
  "requests.saveChanges": "Uložit změny",
  "requests.cancelRequest": "Zrušit žádost",
  "requests.requesters": "Žadatelé",
  "requests.requestedQualityProfile": "Požadovaný profil kvality",
  "requests.requestedMonitorType": "Požadované sledování",
  "requests.libraryDefaultProfile": "Výchozí pro knihovnu",
  "requests.updated": "Aktualizováno",
  "requests.status.pending": "Čeká na vyřízení",
  "requests.status.approved": "Schváleno",
  "requests.status.canceled": "Zrušeno",
  "requests.queueTitle": "Fronta požadavků",
  "requests.type.label": "Typ požadavku",
  "requests.type.all": "Všechny typy",
  "requests.type.title": "Požadavky na tituly",
  "requests.type.reports": "Hlášení vadných souborů",
  "requests.type.report": "Hlášení vadného souboru",
  "requests.loadOlderReports": "Načíst starší hlášení",
  "requests.noMatchingQueueItems":
    "Žádné položky ve frontě neodpovídají filtrům.",
  "requests.myTitle": "Moje požadavky",
  "requests.status.dismissed": "Zamítnuto",
  "label.movie": "Film",
  "label.all": "Vše",
  "calendar.locale": "cs",
  "calendar.today": "Dnes",
  "calendar.month": "Měsíc",
  "calendar.week": "Týden",
  "calendar.type.anime": "Anime",
  "calendar.type.movie": "Film",
  "calendar.type.series": "Seriál",
  "calendar.seasonEpisode": "Řada {{season}}, epizoda {{episode}}",
  "calendar.episode": "Epizoda {{episode}}",
  "calendar.library": "Knihovna: {{library}}",
  "calendar.typeLabel": "Typ: {{type}}",
  "calendar.notMonitored": "(Nesledováno)",
  "calendar.dateAtTime": "{{date}} v {{time}}",
  "oauth.ui.OAuth_application_updated": "Aplikace OAuth aktualizována.",
  "oauth.ui.OAuth_application_created": "Aplikace OAuth vytvořena.",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "Zadejte platnou veřejnou základní URL Jellyfinu s HTTPS.",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "Toto přesné zpětné volání Jellyfinu používá více vlastních klientů OAuth. Před pokračováním odstraňte duplicity.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "Klient OAuth pluginu Jellyfin už je nakonfigurován.",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "Výsledek vytvoření je nejistý. Před dalším vytvořením se znovu načtou aplikace OAuth.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "Klient OAuth pluginu Jellyfin vytvořen.",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "Aplikace OAuth smazána a její oprávnění odvolána.",
  "oauth.ui.reconciling_the_created_client": "slaďování vytvořeného klienta",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "nejednoznačné: toto přesné zpětné volání používá více vlastních klientů; před pokračováním odstraňte duplicity",
  "oauth.ui.not_configured_for_this_callback":
    "pro toto zpětné volání není nakonfigurováno",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "nejednoznačné: této veřejné URL odpovídá více než jedno vhodné připojení k Jellyfinu",
  "oauth.ui.connection_status_unavailable": "stav připojení není k dispozici",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "zadejte veřejnou URL s HTTPS pro kontrolu vazby připojení",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "vyžaduje právě jedno zapnuté připojení k Jellyfinu s propojováním, klíčem API a přesně touto veřejnou URL",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "Zadejte veřejnou URL s HTTPS, ze které se odvodí přesné zpětné volání.",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "Používá vestavěnou nativní zásadu zpětného volání Scryeru.",
  "oauth.ui.Register_an_application": "Registrovat aplikaci",
  "oauth.ui.Save_application": "Uložit aplikaci",
  "oauth.ui.Create_application": "Vytvořit aplikaci",
  "oauth.ui.Delete_application": "Smazat aplikaci",
  "rules.template.freeleech-bonus.title": "Zvýhodnit vydání freeleech",
  "rules.template.freeleech-bonus.description":
    "Přidat 500 bodů vydáním freeleech z indexerů Torznab",
  "rules.template.halfleech-bonus.title": "Zvýhodnit vydání half-leech",
  "rules.template.halfleech-bonus.description":
    "Přidat 200 bodů vydáním half-leech (50% stahování)",
  "rules.template.well-seeded-bonus.title":
    "Upřednostnit dobře seedované torrenty",
  "rules.template.well-seeded-bonus.description":
    "Zvýhodnit vydání s 10 a více seedery, penalizovat ta s méně než 3. Počty jsou ty, které indexer uváděl při nalezení nebo stažení vydání",
  "rules.template.block-exe-torrents.title": "Žádné torrenty .exe",
  "rules.template.block-exe-torrents.description":
    "Silně penalizovat torrenty, jejichž název uvádí příponu spustitelného souboru",
  "rules.template.prefer-web-dl.title": "Upřednostnit WEB-DL před WEBRip",
  "rules.template.prefer-web-dl.description":
    "Zvýhodnit vydání ze zdroje WEB-DL o 100 bodů",
  "rules.template.prefer-hevc.title": "Upřednostnit HEVC",
  "rules.template.prefer-hevc.description":
    "Zvýhodnit vydání HEVC o 100 bodů a penalizovat x264 ve 4K o 200",
  "rules.template.size-limits.title":
    "Upřednostnit kompaktní vydání, penalizovat příliš velká",
  "rules.template.size-limits.description":
    "Zvýhodnit vydání pod 5 GiB; nad 100 GiB použít -10000",
  "rules.template.prefer-atmos-audio.title": "Upřednostnit zvuk Atmos",
  "rules.template.prefer-atmos-audio.description":
    "Přidat malý bonus vydáním s Atmos a mírnou penalizaci, když Atmos chybí",
  "rules.template.release-group-scores.title": "Upřednostnit skupiny vydání",
  "rules.template.release-group-scores.description":
    "Zvýhodnit vydání od skupin, které uvedete; záporným skóre je místo toho penalizujete",
  "rules.template.block-old-releases.title":
    "Penalizovat vydání starší než 1 rok",
  "rules.template.block-old-releases.description":
    "Silně penalizovat vydání, která byla při nalezení nebo stažení starší než 365 dní. Stáří se zmrazí při stažení, takže soubor nikdy nezestárne tím, že leží v knihovně. Vydání s neznámým stářím se nepenalizuje",
  "rules.template.block-obfuscated-retagged.title":
    "Penalizovat zastřená nebo přeznačená vydání",
  "rules.template.block-obfuscated-retagged.description":
    "Silně penalizovat vydání s normalizovanými signály zastření nebo přeznačení",
  "rules.template.block-hardcoded-subs.title": "Penalizovat vypálené titulky",
  "rules.template.block-hardcoded-subs.description":
    "Silně penalizovat vydání s napevno vypálenými titulky",
  "rules.category.All": "Vše",
  "rules.category.Torrent": "Torrent",
  "rules.category.Quality": "Kvalita",
  "rules.category.Size": "Velikost",
  "rules.category.Audio": "Zvuk",
  "rules.category.Groups": "Skupiny",
  "rules.category.Penalties": "Penalizace",
  "jobs.builtin.LibraryScanMovies.name": "Prohledání knihovny: filmy",
  "jobs.builtin.LibraryScanMovies.description":
    "Prohledat knihovnu filmů a importovat chybějící soubory filmů.",
  "jobs.builtin.LibraryScanSeries.name": "Prohledání knihovny: seriály",
  "jobs.builtin.LibraryScanSeries.description":
    "Prohledat knihovnu seriálů a sladit soubory epizod.",
  "jobs.builtin.LibraryScanAnime.name": "Prohledání knihovny: anime",
  "jobs.builtin.LibraryScanAnime.description":
    "Prohledat knihovnu anime a sladit soubory epizod.",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "Obnova knihovny na pozadí: filmy",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "Odlehčená obnova knihovny filmů pro nově nalezené složky nebo soubory.",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "Obnova knihovny na pozadí: seriály",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "Odlehčená obnova seriálů, která nachází nové složky a přidané soubory.",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name":
    "Obnova knihovny na pozadí: anime",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "Odlehčená obnova anime, která nachází nové složky a přidané soubory.",
  "jobs.builtin.ProwlarrSync.name": "Synchronizace Prowlarru",
  "jobs.builtin.ProwlarrSync.description":
    "Synchronizovat zapnuté spravované nadřazené instance Prowlarru a sladit podřízené indexery.",
  "jobs.builtin.RssSync.name": "Synchronizace RSS",
  "jobs.builtin.RssSync.description":
    "Načíst kanály RSS ze zapnutých indexerů a vyhodnotit nová vydání.",
  "jobs.builtin.SubtitleSearch.name": "Hledání titulků",
  "jobs.builtin.SubtitleSearch.description":
    "Hledat chybějící titulky pro sledovaná média.",
  "jobs.builtin.PluginRegistryRefresh.name": "Obnova katalogu pluginů",
  "jobs.builtin.PluginRegistryRefresh.description":
    "Obnovit metadata katalogu nainstalovaných pluginů.",
  "jobs.builtin.Housekeeping.name": "Údržba",
  "jobs.builtin.Housekeeping.description":
    "Vyčistit zastaralé záznamy a odstranit artefakty s prošlou platností.",
  "jobs.builtin.HealthChecks.name": "Kontroly stavu",
  "jobs.builtin.HealthChecks.description":
    "Spustit nakonfigurované kontroly stavu systému.",
  "jobs.builtin.AutoBackup.name": "Automatická záloha",
  "jobs.builtin.AutoBackup.description":
    "Vytvořit denní snímek zálohy a ponechat nejnovější úspěšné automatické zálohy.",
  "jobs.builtin.PendingReleaseProcessing.name": "Zpracování čekajících vydání",
  "jobs.builtin.PendingReleaseProcessing.description":
    "Úloha pro kompatibilitu; čekající vydání se znovu vyhodnocují během synchronizace RSS.",
  "jobs.builtin.StagedNzbPrune.name": "Pročištění připravených NZB",
  "jobs.builtin.StagedNzbPrune.description":
    "Odstranit připravené artefakty NZB s prošlou platností.",
  "jobs.builtin.FullHashBackfill.name": "Doplnění úplných otisků",
  "jobs.builtin.FullHashBackfill.description":
    "Pozvolna vypočítat chybějící otisky obsahu celých souborů, aby detekce duplicit a ověřování přesunů měly s čím porovnávat.",
  "jobs.builtin.DiscoverySync.name": "Synchronizace objevování",
  "jobs.builtin.DiscoverySync.description":
    "Vyhodnotit aktuálnost místního objevování a obnovit snímky objevování ze SMG.",
  "jobs.builtin.ArtworkEncoding.name": "Kódování obrázků",
  "jobs.builtin.ArtworkEncoding.description":
    "Kódovat čekající obrázky přes noc; Spustit nyní obejde noční okno.",
  "jobs.builtin.TitleImageCacheRefresh.name":
    "Obnova mezipaměti obrázků titulů",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "Obnovit URL vzdálených obrázků ze SMG a znovu vytvořit místně zpracované obrázky titulů.",
  "jobs.builtin.TitleDeletion.name": "Mazání titulů",
  "jobs.builtin.TitleDeletion.description": "Smazat vybrané tituly z katalogu.",
  "jobs.builtin.LibraryDeletion.name": "Mazání knihovny",
  "jobs.builtin.LibraryDeletion.description":
    "Smazat knihovnu a odebrat její tituly z katalogu, soubory na disku ponechat.",
  "jobs.builtin.TitleRename.name": "Přejmenování titulů",
  "jobs.builtin.TitleRename.description":
    "Přejmenovat soubory vybraných titulů.",
  "jobs.builtin.MediaFileRescore.name": "Obnova skóre souborů",
  "jobs.builtin.MediaFileRescore.description":
    "Vyhodnotit vybrané soubory podle aktuálních pravidel hodnocení.",
  "jobs.builtin.MediaFileDeletion.name": "Mazání souboru média",
  "jobs.builtin.MediaFileDeletion.description":
    "Smazat soubor média z disku a z katalogu.",
  "jobs.builtin.RecycleBinRestore.name": "Obnovení z koše",
  "jobs.builtin.RecycleBinRestore.description":
    "Obnovit soubor z koše do jeho knihovny.",
  "jobs.builtin.RecycleBinPurge.name": "Vysypání koše",
  "jobs.builtin.RecycleBinPurge.description":
    "Trvale smazat vybrané soubory v koši.",
  "jobs.builtin.AcquisitionSearch.name": "Hledání pro získávání",
  "jobs.builtin.AcquisitionSearch.description":
    "Interaktivní hledání pro získávání ve vybraných rozsazích požadovaných a vylepšení.",
  "jobs.builtin.ReleaseGrab.name": "Stažení vydání",
  "jobs.builtin.ReleaseGrab.description":
    "Předat jedno vydání zvolené operátorem klientovi pro stahování na pozadí.",
  "jobs.builtin.ApplicationUpgrade.name": "Aktualizace aplikace",
  "jobs.builtin.ApplicationUpgrade.description":
    "Stáhnout, ověřit a použít podepsanou aktualizaci aplikace.",
  "status.requestApproved": "{{name}} schváleno.",
  "status.requestApprovedSearchFailed":
    "{{name}} schváleno, ale vyhledávání požadovaného titulu nebylo zařazeno do fronty: {{error}}",
  "status.requestDismissed": "Žádost pro {{name}} byla odmítnuta.",
  "status.requestUpdated": "Žádost pro {{name}} byla aktualizována.",
  "status.requestCanceled": "Žádost pro {{name}} byla zrušena.",
  "wanted.title": "Požadované položky",
  "wanted.refreshing": "Obnovuje se…",
  "wanted.filterTitle": "Filtr podle názvu",
  "wanted.filterTitlePlaceholder": "Filtrovat podle názvu…",
  "wanted.totalCount": "Počet položek: {{count}}",
  "wanted.colTitle": "Název",
  "wanted.colType": "Typ",
  "wanted.colStatus": "Stav",
  "wanted.colConvergence": "Pokrytí",
  "wanted.colLastSearch": "Poslední hledání",
  "wanted.colIndexers": "Indexery",
  "wanted.convergence.searching": "Hledání {{covered}}/{{routed}}",
  "wanted.convergence.converged": "Sledování RSS",
  "wanted.convergence.convergedHint":
    "Prohledány všechny indexery — nová vydání přicházejí přes RSS. Spusťte hledání pro opětovnou kontrolu.",
  "wanted.convergence.deferred": "Čeká se na kvótu indexeru",
  "wanted.convergence.deferredHint":
    "Všechny zbývající indexery se ochlazují nebo mají vyčerpanou kvótu; hledání se automaticky obnoví.",
  "wanted.convergence.queuedHot": "Ve frontě · nedávné",
  "wanted.convergence.queuedCold": "Ve frontě · starší",
  "wanted.searchJobStarted": "Hledání zahájeno.",
  "wanted.searchJobProgress":
    "Dokončeno kroků hledání: {{processed}}/{{total}}. {{title}}",
  "wanted.searchNoEligibleWork":
    "Žádné sledované položky nevyžadují stažení ani upgrade.",
  "wanted.searchNoAcceptableReleases":
    "Hledání dokončeno; nenalezeno žádné vhodné vydání.",
  "wanted.searchSnapshotMissing":
    "Odpověď hledání byla neúplná. Před dalším pokusem zkontrolujte Aktivitu.",
  "wanted.searchInvalidSeason":
    "Tuto řadu se nepodařilo identifikovat. Obnovte titul a zkuste to znovu.",
  "wanted.searchJobComplete":
    "Hledání dokončeno. Prohledáno: {{processed}}, zařazeno ke stažení: {{grabbed}}, selhalo: {{failed}}.",
  "wanted.searchJobCancelled":
    "Hledání zrušeno. Zpracováno položek: {{processed}}; zařazeno ke stažení: {{grabbed}}.",
  "wanted.colPhase": "Fáze",
  "wanted.colLatestDecision": "Poslední rozhodnutí",
  "wanted.colScore": "Skóre",
  "wanted.searchNow": "Hledat nyní",
  "wanted.pause": "Pozastavit",
  "wanted.resume": "Pokračovat",
  "wanted.actionRecoverMismatch": "Opravit neshodu",
  "wanted.status.wanted": "Požadováno",
  "wanted.status.grabbed": "Zařazeno ke stažení",
  "wanted.status.completed": "Dokončeno",
  "wanted.status.paused": "Pozastaveno",
  "wanted.type.movie": "Film",
  "wanted.type.episode": "Epizoda",
  "wanted.type.seriesMovie": "Seriálový film",
  "wanted.decision.eligible": "Vyhovuje",
  "wanted.decision.titleMismatch": "Neshoda názvu",
  "wanted.decision.titleYearMismatch": "Jiný rok",
  "wanted.decision.episodicReleaseForMovie": "Epizody, ne film",
  "wanted.decision.episodeMismatch": "Neshoda epizody",
  "wanted.decision.categoryMismatch": "Neshoda kategorie",
  "wanted.decision.ambiguousIdentity": "Nejednoznačná identita",
  "wanted.decision.qualityBlocked": "Kvalita zablokována",
  "wanted.decision.episodeAvailabilityBlocked": "Čeká na datum vysílání",
  "wanted.decision.minimumSeeders": "Málo seederů",
  "wanted.decision.packBelowMissingThreshold": "Balíček pod prahem chybějících",
  "wanted.decision.packForSingleEpisode": "Balíček pro jedinou epizodu",
  "wanted.decision.upgradeRejected": "Upgrade odmítnut",
  "wanted.decision.pendingDelay": "Čeká na zpoždění",
  "wanted.decision.alreadyActive": "Již aktivní",
  "wanted.decision.queuedItemBlocksUpgrade": "Čeká na aktuální stahování",
  "wanted.decision.acceptInitial": "Přijmout počáteční",
  "wanted.decision.acceptUpgrade": "Přijmout upgrade",
  "wanted.decision.rejectInsufficientDelta": "Nedostatečný rozdíl",
  "wanted.decision.rejectCooldown": "Ochlazování",
  "wanted.decision.rejectNotAllowed": "Nepovoleno",
  "wanted.loadingDecisions": "Načítají se rozhodnutí o vydáních…",
  "wanted.noDecisions": "Zatím nebyla zaznamenána žádná rozhodnutí o vydáních.",
  "wanted.standby": "Pohotovost · {{count}}",
  "wanted.standbyTooltip":
    "Uložených kandidátů, kteří se vyzkouší, pokud aktuální stažení selže: {{count}}.",
  "wanted.standbyScopeNote":
    "Počty řádků se vážou na tento rozsah; balíčky řad se počítají u kotevní epizody řady.",
  "wanted.loadingStandby": "Načítají se uložení kandidáti…",
  "wanted.standbyCandidates": "Pohotovostní kandidáti · {{count}}",
  "wanted.standbyRank": "Pořadí {{rank}}",
  "wanted.standbyIndexer": "Indexer",
  "wanted.standbySize": "Velikost",
  "wanted.standbySeeders": "Seedeři",
  "wanted.standbyScore": "Skóre",
  "wanted.standbyAge": "Stáří",
  "wanted.seasonPack": "Balíček řady",
  "wanted.noStandbyCandidates": "žádní pohotovostní kandidáti",
  "wanted.noItems": "Nebyly nalezeny žádné požadované položky.",
  "wanted.context.movie": "Požadovaný film",
  "wanted.context.episode": "Požadovaná epizoda",
  "wanted.context.seasonEpisode": "Požadovaná epizoda řady {{seasonNumber}}",
  "wanted.context.seriesMovie": "Požadovaný seriálový film",
  "wanted.prev": "Předchozí",
  "wanted.next": "Další",
  "wanted.timeNow": "teď",
  "wanted.timeHoursMinutes": "{{hours}} h {{minutes}} min",
  "wanted.timeMinutes": "{{minutes}} min",
  "wanted.decRelease": "Vydání",
  "wanted.decDecision": "Rozhodnutí",
  "wanted.decScore": "Skóre",
  "wanted.decDelta": "Rozdíl",
  "wanted.decSize": "Velikost",
  "wanted.decDate": "Datum",
  "wanted.scoreBreakdown": "Rozpis hodnocení",
  "wanted.tabWanted": "Požadované položky",
  "wanted.tabCutoff": "Nesplněný cutoff",
  "wanted.tabWaiting": "Čeká na dostupnost",
  "waiting.title": "Čeká na dostupnost",
  "waiting.noItems": "Žádné sledované filmy nečekají na dostupnost.",
  "cutoff.title": "Upgrady",
  "cutoff.searchAll": "Hledat vše",
  "cutoff.searchProgress": "Hledání {{current}} z {{total}}…",
  "cutoff.colTitleEpisode": "Název / epizoda",
  "cutoff.colCurrentQuality": "Aktuální",
  "cutoff.colTargetQuality": "Cílová",
  "cutoff.noItems":
    "Všechny sledované filmy a epizody splňují cutoff profilu kvality.",
  "cutoff.totalCount": "Položek pod cutoff: {{count}}",
  "cutoff.filterFacet": "Typ",
  "cutoff.allFacets": "Všechny typy",
  "settings.notifications": "Oznámení",
  "settings.notificationChannels": "Kanály",
  "settings.notificationSubscriptions": "Odběry",
  "settings.notificationChannelCreate": "Přidat kanál",
  "settings.notificationChannelCreateNew": "Vytvořit nový kanál",
  "settings.notificationChannelUpdate": "Aktualizovat kanál",
  "settings.notificationSubscriptionCreate": "Přidat odběr",
  "settings.notificationSubscriptionCreateNew": "Vytvořit nový odběr",
  "settings.notificationSubscriptionUpdate": "Aktualizovat odběr",
  "settings.notificationChannelConfirmDiscardTitle":
    "Zahodit aktuální úpravy kanálu?",
  "settings.notificationChannelConfirmDiscardDescription":
    "Vaše aktuální úpravy kanálu oznámení budou ztraceny.",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "Zahodit aktuální úpravy odběru?",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "Vaše aktuální úpravy odběru oznámení budou ztraceny.",
  "settings.notificationNoChannels":
    "Nejsou nakonfigurovány žádné kanály oznámení.",
  "settings.notificationNoSubscriptions":
    "Nejsou nakonfigurovány žádné odběry oznámení.",
  "settings.notificationEventType": "Typ události",
  "settings.notificationScope": "Rozsah",
  "settings.notificationScope.global": "Globální",
  "settings.notificationScope.facet": "Oblast",
  "settings.notificationScope.title": "Titul",
  "settings.notificationScopeId": "ID rozsahu",
  "settings.notificationScopeIdPlaceholderTitle": "ID titulu",
  "settings.notificationChannel": "Kanál",
  "settings.notificationTest": "Otestovat",
  "settings.notificationTestSuccess":
    "Testovací oznámení bylo úspěšně odesláno.",
  "settings.notificationTestFailed": "Testovací oznámení se nezdařilo.",
  "settings.notificationProviderType": "Typ poskytovatele",
  "settings.notificationNoProviders":
    "Nejsou nainstalovány žádné pluginy pro oznámení. Nejdřív nainstalujte plugin pro oznámení na stránce Pluginy.",
  "settings.notificationJellyfinSubscriptionHint":
    "Import dokončen je obvyklý spouštěč skenování Jellyfin / Silo po importu. Zde jsou k dispozici pouze události Jellyfin / Silo, které mohou obnovit knihovnu.",
  "settings.notificationEvent.grab": "Vydání zařazeno ke stažení",
  "settings.notificationEvent.download": "Stahování selhalo",
  "settings.notificationEvent.upgrade": "Upgrade importován",
  "settings.notificationEvent.importComplete": "Import dokončen",
  "settings.notificationEvent.importRejected": "Import zamítnut",
  "settings.notificationEvent.rename": "Soubor přejmenován",
  "settings.notificationEvent.titleAdded": "Titul přidán",
  "settings.notificationEvent.titleDeleted": "Titul smazán",
  "settings.notificationEvent.titleMoved": "Titul přesunut",
  "settings.notificationEvent.fileDeleted": "Soubor smazán",
  "settings.notificationEvent.fileDeletedForUpgrade":
    "Soubor smazán kvůli upgradu",
  "settings.notificationEvent.fileRestored": "Soubor obnoven",
  "settings.notificationEvent.postProcessingCompleted":
    "Dokončeno následné zpracování",
  "settings.notificationEvent.subtitleDownloaded": "Titulky staženy",
  "settings.notificationEvent.subtitleSearchFailed": "Hledání titulků selhalo",
  "settings.notificationEvent.mediaRequestSubmitted":
    "Žádost o médium odeslána",
  "settings.notificationEvent.mediaRequestApproved":
    "Žádost o médium schválena",
  "settings.notificationEvent.mediaRequestRejected":
    "Žádost o médium zamítnuta",
  "settings.notificationEvent.mediaRequestCanceled": "Žádost o médium zrušena",
  "settings.notificationEvent.healthIssue": "Problém se stavem systému",
  "settings.notificationEvent.healthRestored": "Stav systému obnoven",
  "settings.notificationEvent.applicationUpdate": "Aktualizace aplikace",
  "settings.notificationEvent.manualInteractionRequired":
    "Vyžadován ruční zásah",
  "settings.notificationEvent.test": "Testovací oznámení",
  "settings.notificationEvent.listTitleAdded": "Seznam přidal titul",
  "settings.notificationEvent.listRequestSubmitted": "Seznam odeslal žádost",
  "settings.notificationEvent.listItemHeld": "Položka seznamu pozdržena",
  "settings.notificationEvent.listTitleLeft": "Titul opustil seznam",
  "settings.notificationEvent.listSyncFailed": "Synchronizace seznamu selhala",
  "settings.notificationEvent.listUnfollowed": "Sledování seznamu zrušeno",
  "status.notificationChannelCreated": "Kanál oznámení uložen.",
  "status.notificationChannelUpdated": "Kanál oznámení aktualizován.",
  "status.notificationChannelDeleted": "Kanál oznámení {{name}} smazán.",
  "status.notificationSubscriptionCreated": "Odběr oznámení uložen.",
  "status.notificationSubscriptionUpdated": "Odběr oznámení aktualizován.",
  "status.notificationSubscriptionDeleted": "Odběr oznámení smazán.",
  "status.editingNotificationChannel": "Úprava kanálu {{name}}",
  "status.deletingNotificationChannel": "Smazat kanál oznámení {{name}}?",
  "status.editingNotificationSubscription": "Úprava odběru",
  "status.deletingNotificationSubscription": "Smazat tento odběr oznámení?",
  "wanted.tabPending": "Čekající",
  "pending.title": "Čekající vydání",
  "pending.noItems": "Žádná čekající vydání.",
  "pending.colRelease": "Vydání",
  "pending.colScore": "Skóre",
  "pending.colSize": "Velikost",
  "pending.colIndexer": "Indexer",
  "pending.colAddedAt": "Přidáno",
  "pending.colDelayUntil": "Dostupné",
  "pending.colReason": "Důvod",
  "pending.colRole": "Role",
  "pending.role.primary": "Primární",
  "pending.role.fallback": "Náhradní",
  "pending.status.needsReview": "Vyžaduje kontrolu",
  "pending.phase.needsReview": "Kontrola",
  "pending.forceGrab": "Stáhnout nyní",
  "pending.dismiss": "Odmítnout",
  "pending.grabbed": "Vydání zařazeno ke stažení.",
  "pending.grabRejected":
    "Stažení odmítnuto — vydání je zablokované nebo nedostupné.",
  "pending.dismissed": "Vydání odmítnuto.",
  "setup.welcomeTitle": "Vítejte ve Scryeru",
  "setup.welcomeDescription":
    "Pojďme nastavit to nejdůležitější, abyste mohli začít.",
  "setup.freshSetup": "Nastavit od začátku",
  "setup.freshSetupDescription":
    "Nastavte mediální cesty, nainstalujte poskytovatele jako qBittorrent a postupně přidejte klienty a indexery.",
  "setup.importSetup": "Importovat ze Sonarru / Radarru",
  "setup.importSetupDescription":
    "Přeneste svou stávající konfiguraci do Scryeru.",
  "setup.restoreSetup": "Obnovit ze zálohy",
  "setup.restoreSetupDescription":
    "Nahrajte balíček zálohy Scryeru a obnovte tuto novou instanci.",
  "setup.stepPersona": "Persona",
  "setup.stepMediaPaths": "Mediální cesty",
  "setup.stepPlugins": "Pluginy",
  "setup.stepDownloadClient": "Klient pro stahování",
  "setup.stepIndexer": "Indexer",
  "setup.stepSummary": "Shrnutí",
  "setup.stepConnect": "Připojit",
  "setup.stepRestore": "Obnovit",
  "setup.restoreTitle": "Obnovit z balíčku zálohy",
  "setup.restoreDropTargetTitle": "Přetáhněte sem balíček zálohy",
  "setup.restoreDropTargetFormats": "Podporované formáty: .tar.zst a .enc",
  "setup.restoreSelectFile": "Vybrat soubor",
  "setup.restoreClearFile": "Zrušit výběr",
  "setup.restoreNoFile": "Pro pokračování vyberte balíček zálohy.",
  "setup.restorePasswordRequired": "Před pokračováním zadejte heslo balíčku.",
  "setup.restoreInspect": "Prohlédnout balíček",
  "setup.restoreApply": "Obnovit nyní",
  "setup.restoreChooseAnother": "Vybrat jiný balíček",
  "setup.restoreSummaryTitle": "Obsah balíčku",
  "setup.restoreConfirmDescription":
    "Tím se nahradí databáze nového nastavení, zapíší se obnovené tajné klíče instance a Scryer se restartuje do obnovené instance.",
  "setup.restoreRefusal.deadlineExceeded":
    "Obnova překročila svůj hodinový limit a byla bezpečně zastavena. Zkuste to znovu.",
  "setup.restoreCreatedAt": "Vytvořeno",
  "setup.restoreSourceVersion": "Zdrojová verze",
  "setup.restoreSourceEngine": "Zdrojový engine",
  "setup.restoreMigrationKey": "Zdrojový migrační klíč",
  "setup.restoreTotalRows": "Celkem řádků",
  "setup.personaTitle": "Preference kvality",
  "setup.personaDescription":
    "Zvolte cílovou kvalitu a zaměření hodnocení pro každý typ obsahu.",
  "setup.facetMovies": "Filmy",
  "setup.facetSeries": "Seriály",
  "setup.facetAnime": "Anime",
  "setup.qualityTarget": "Kvalita",
  "setup.scoringFocus": "Persona",
  "setup.personaBalancedDesc":
    "Rozumné výchozí hodnoty pro většinu případů. Dobrá kvalita bez honby za remux vydáními.",
  "setup.personaAudiophileDesc":
    "Maximální věrnost. Upřednostňuje BluRay, remux, bezeztrátový zvuk, HDR a velké soubory.",
  "setup.personaEfficientDesc":
    "Nejlepší kvalita na GB. Preferuje x265, WEB-DL, kompaktní enkódy.",
  "setup.personaCompatibleDesc":
    "Přehraje se všude. H.264 před H.265, vyhýbá se Dolby Vision, široká podpora zařízení.",
  "setup.pluginsTitle": "Nainstalujte poskytovatele, které chcete používat",
  "setup.pluginsDescription":
    "Některé služby, jako qBittorrent, se před nakonfigurováním ve Scryeru přidávají jako pluginy.",
  "setup.pluginsBuiltInTitle": "Již součástí",
  "setup.pluginsBuiltInDescription":
    "NZBGet a SABnzbd jsou připraveny ke konfiguraci bez instalace čehokoli navíc.",
  "setup.pluginsAvailableHint":
    "Nainstalujte oficiální pluginy, které na tomto hostiteli plánujete používat. Později je stále můžete změnit v Nastavení.",
  "setup.pluginsNoneFound":
    "Nebyly nalezeny žádné pluginy. Obnovte registr nebo pokračujte se vestavěnými poskytovateli.",
  "setup.recommendedHeading": "Doporučeno",
  "setup.recommendedHint":
    "Pluginy, které potřebuje většina instalací. Nainstalujte ty, které odpovídají vašemu způsobu používání Scryer.",
  "setup.recommendedArchiveTitle": "Rozbalování archivů",
  "setup.recommendedArchiveReason":
    "Nainstalujte, pokud používáte torrenty nebo stahujete titulky. Oboje často přichází zabaleno v archivech RAR nebo ZIP.",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "Titulky",
  "setup.recommendedSubtitlesReason":
    "Nainstalujte, pokud Scryer spravuje vaše titulky. Enhanced Sync sesynchronizuje titulky s videem, OpenSubtitles pokrývá filmy a seriály a Jimaku s AnimeTosho pokrývají anime.",
  "setup.recommendedAdvancedIndexersTitle": "Pokročilé indexery",
  "setup.recommendedAdvancedIndexersReason":
    "Nainstalujte, pokud používáte složitější indexery Prowlarr založené na jeho enginu Cardigann.",
  "setup.recommendedMediaServerTitle": "Mediální server",
  "setup.recommendedMediaServerReason":
    "Obnoví váš mediální server, když Scryer něco importuje. Vyberte ten, který používáte.",
  "setup.rulePacksHeading": "Sady pravidel",
  "setup.rulePacksHint":
    "Komunitní pravidla hodnocení, která pomáhají Scryer vybrat nejlepší vydání. Později je můžete upravit v Nastavení → Pravidla.",
  "setup.rulePackTrashTitle": "TRaSH Guides",
  "setup.rulePackTrashReason":
    "Hodnotí vydání podle doporučení TRaSH Guides pro release skupiny, zvuk, HDR, velikost a nežádoucí vydání.",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "Zapněte, pokud sbíráte anime. Upřednostňuje vydání, která SeaDex označuje jako nejlepší dostupná.",
  "setup.rulePackUnavailable":
    "Momentálně není k dispozici. Obnovte registr a zkuste to znovu.",
  "setup.otherPluginsHeading": "Další pluginy",
  "setup.mediaPathsTitle": "Kde jsou uložena vaše média?",
  "setup.mediaPathsDescription":
    "Nastavte kořenové složky, ve kterých Scryer bude organizovat vaše filmy a seriály.",
  "setup.moviesPath": "Cesta k filmům",
  "setup.seriesPath": "Cesta k seriálům",
  "setup.animePath": "Cesta k anime",
  "setup.optional": "(volitelné)",
  "setup.browse": "Procházet",
  "setup.addMediaFolder": "Přidat složku",
  "setup.removeMediaFolder": "Odebrat složku",
  "setup.mediaPathsNoneChosen":
    "Nebyly vybrány žádné složky, tato knihovna si tedy ponechá stávající složky.",
  "setup.mediaPathNotReachable": "Zatím nedostupná",
  "setup.mediaPathsNotReachableWarning":
    "Některé cesty k médiím nejsou zatím dostupné. Byly uloženy a lze je později změnit v Nastavení.",
  "setup.mediaPathsStoredRootsLoaded":
    "Uložené složky vašich knihoven se načetly a nahradily seznam. Zkontrolujte složky a znovu stiskněte Další.",
  "setup.mediaPathsVerificationUnavailable":
    "Tyto cesty se nepodařilo ověřit. Můžete pokračovat a změnit je později v Nastavení.",
  "setup.downloadClientTitle": "Přidat klienta pro stahování",
  "setup.downloadClientDescription":
    "Scryer odesílá stahování do vašeho preferovaného klienta. Pluginy nainstalované v předchozím kroku se zobrazí zde.",
  "setup.indexerTitle": "Přidat indexer",
  "setup.indexerDescription":
    "Indexery poskytují databázi vydání, ve které Scryer vyhledává.",
  "setup.summaryTitle": "Vše je nastaveno",
  "setup.summaryDescription":
    "Zde je přehled toho, co jste nastavili. Kteroukoli z těchto věcí můžete později změnit v Nastavení.",
  "setup.summaryPersona": "Persona",
  "setup.summaryMediaPaths": "Cesty k médiím",
  "setup.summaryDownloadClient": "Klient pro stahování",
  "setup.summaryIndexer": "Indexer",
  "setup.next": "Další",
  "setup.back": "Zpět",
  "setup.finish": "Dokončit nastavení",
  "setup.importOnly": "Pouze import",
  "setup.importAndScan": "Import a skenování",
  "setup.connectionSuccess": "Připojení úspěšné",
  "setup.connectionFailed": "Připojení se nezdařilo",
  "setup.saved": "Uloženo",
  "setup.required": "Toto pole je povinné",
  "setup.skip": "Přeskočit",
  "setup.skipSetup": "Úplně přeskočit nastavení",
  "setup.skipping": "Přeskakuje se…",
  "setup.findApiKey": "Najít svůj klíč API",
  "setup.connectAndScan": "Připojit a skenovat",
  "setup.connectError": "Připojení se nezdařilo",
  "setup.connected": "připojeno",
  "setup.notSupported": "Nepodporováno",
  "setup.importing": "Importuje se…",
  "setup.summaryImportedClients": "Importovaní klienti pro stahování",
  "setup.summaryImportedIndexers": "Importované indexery",
  "setup.monitorWarmupTitle": "Příprava importu stavu sledování",
  "setup.monitorWarmupDescription":
    "Scryer na pozadí stahuje stav sledování, aby byl závěrečný krok importu rychlejší.",
  "setup.monitorWarmupQueued": "Čeká se na podrobnosti o průběhu…",
  "setup.monitorWarmupLoadingIndexers": "Zjišťování indexerů",
  "setup.monitorWarmupLoadingMovies": "Načítání filmů",
  "setup.monitorWarmupLoadingSeries": "Načítání seriálů",
  "setup.monitorWarmupLoadingEpisodes": "Načítání epizod",
  "setup.monitorWarmupBuildingSnapshot": "Vytváření snímku stavu",
  "setup.monitorWarmupReady": "Připraveno",
  "setup.monitorWarmupFailed":
    "Při přípravě na pozadí došlo k chybě. Scryer to zkusí znovu, až spustíte import.",
  "setup.monitorWarmupCanceled":
    "Příprava na pozadí byla zrušena. Scryer ji v případě potřeby restartuje.",
  "setup.importFinalizeFailed":
    "Scryer nedokázal dokončit přípravu stavu sledování pro tento import.",
  "setup.apiKeyMasked":
    "Sonarr/Radarr tento klíč API skrývá. Pro pokračování importu ho zadejte ručně:",
  "setup.stepLibraries": "Knihovny",
  "setup.stepQuality": "Kvalita",
  "setup.stepSources": "Zdroje",
  "setup.continue": "Pokračovat",
  "setup.finishImport": "Dokončit import",
  "setup.connectMultiTitle": "Připojení k Sonarru, Radarru a Prowlarru",
  "setup.connectMultiDescription":
    "Přidejte URL a klíč API pro každou instanci, ze které má Scryer stahovat data. Můžete připojit více instancí od každého — alespoň jedna je povinná.",
  "setup.librariesTitle": "Knihovny a mapování",
  "setup.librariesDescription":
    "Vytvořte knihovnu pro každý způsob, jakým chcete obsah třídit, a poté do ní namapujte každý zdrojový kořen.",
  "setup.qualityPersonaTitle": "Kvalita a persona",
  "setup.qualityPersonaDescription":
    "Pro každou namapovanou knihovnu vyberte profil kvality a ladicí personu.",
  "setup.sourcesTitle": "Klienti a indexery",
  "setup.sourcesDescription":
    "Vyberte, které klienty pro stahování a indexery chcete převzít.",
  "setup.importReadyTitle": "Připraveno k importu",
  "setup.importReadyDescription": "Než Scryer vše načte, vše zkontrolujte.",
  "setup.addInstance": "Přidat {{product}}",
  "setup.instanceName": "Název instance",
  "setup.unnamedInstance": "Nepojmenovaná instance",
  "setup.removeInstance": "Odebrat instanci",
  "setup.testing": "Testuje se…",
  "setup.couldntConnect": "Nepodařilo se připojit",
  "setup.enterUrlAndKey": "Zadejte URL a klíč API k ověření",
  "setup.apiKeyHelpHint": "Nastavení → Obecné",
  "setup.secretDraftOtherUserWarning":
    "Jiný uživatel má uložený koncept importu. Zadáním vlastních klíčů zde nahradíte jeho uložené přihlašovací údaje.",
  "setup.sourceRoots": "Zdrojové kořeny",
  "setup.addSourceRoot": "Přidat zdrojový kořen",
  "setup.chooseFolder": "Vybrat složku…",
  "setup.unmappedCountOne": "1 nenamapovaný",
  "setup.unmappedCountMany": "Nenamapováno: {{count}}",
  "setup.allRootsMapped":
    "Všechny zdrojové kořeny jsou namapovány — jeden sem přetáhněte zpět, chcete-li mapování zrušit",
  "setup.dragRootIntoLibrary": "Přetáhněte každý kořen do knihovny",
  "setup.dropRootsHere": "Kořeny upusťte zde",
  "setup.removeSourceRoot": "Odebrat zdrojový kořen",
  "setup.manualRootPathAria": "Ruční cesta zdrojového kořene",
  "setup.renameLibraryAria": "Přejmenovat {{name}}",
  "setup.previewLoading": "Načítání zdrojových kořenů z vašich instancí…",
  "setup.previewError": "Zdrojové kořeny se nepodařilo načíst.",
  "setup.retry": "Zkusit znovu",
  "setup.noCompatibleLibrary": "Zatím žádná kompatibilní knihovna.",
  "setup.createFacetLibrary": "Vytvořit knihovnu pro oblast {{facet}}",
  "setup.addLibrary": "Přidat knihovnu",
  "setup.newLibraryFor": "Nová knihovna pro…",
  "setup.cancel": "Zrušit",
  "setup.renameLibrary": "Přejmenovat",
  "setup.renameInstance": "Přejmenovat",
  "setup.deleteLibrary": "Smazat knihovnu",
  "setup.remap": "Přemapovat",
  "setup.assignToLibrary": "Přiřadit ke knihovně",
  "setup.moveToAnotherLibrary": "Přesunout do jiné knihovny",
  "setup.assignSheetTitle": "Přiřadit ke knihovně",
  "setup.moveToUnassigned": "Přesunout mezi nepřiřazené",
  "setup.noPathSet": "(cesta nenastavena)",
  "setup.remapTitle": "Přemapovat cestu",
  "setup.remapExplain":
    "Scryer si ukládá cestu, kterou hlásí {{instance}}, jako původ, aby mohl správně znovu použít stav sledování. Pokud se tyto soubory na hostiteli Scryeru nacházejí na jiné cestě, nastavte ji níže.",
  "setup.remapAsReported": "Jak hlásí zdroj",
  "setup.remapScryerHostPath": "Cesta na hostiteli Scryeru",
  "setup.remapResetToSource": "Obnovit na zdrojovou",
  "setup.remapSave": "Uložit přemapování",
  "setup.mappedPathValidationChecking":
    "Kontroluje se, zda má Scryer přístup ke každé namapované zdrojové cestě…",
  "setup.invalidMappedPathTitle":
    "Scryer nemá přístup k této namapované zdrojové cestě",
  "setup.invalidMappedPathsTitle":
    "Namapované zdrojové cesty, ke kterým Scryer nemá přístup: {{count}}",
  "setup.invalidMappedPathsHelp":
    "Tyto kořeny jsou přiřazené, ale jejich cesty nejsou pro Scryer viditelné. Než budete pokračovat, přemapujte každý z nich na odpovídající složku na hostiteli Scryeru.",
  "setup.remapInvalidRootAria": "Přemapovat {{name}} z {{path}}",
  "setup.library": "Knihovna",
  "setup.qualityProfile": "Profil kvality",
  "setup.persona": "Persona",
  "setup.qualityNoLibraries":
    "Namapujte alespoň jeden zdrojový kořen na knihovnu, abyste mohli nastavit její kvalitu.",
  "setup.persona.balanced.name": "Vyvážená",
  "setup.persona.balanced.desc": "Solidní kvalita při rozumné velikosti",
  "setup.persona.audiophile.name": "Audiofilní",
  "setup.persona.audiophile.desc": "Maximální věrnost, větší soubory",
  "setup.persona.efficient.name": "Úsporná",
  "setup.persona.efficient.desc": "Menší kódování, úspora místa na disku",
  "setup.persona.compatible.name": "Kompatibilní",
  "setup.persona.compatible.desc":
    "Vhodná pro přímé přehrávání, široká podpora",
  "setup.downloadClients": "Klienti pro stahování",
  "setup.indexers": "Indexery",
  "setup.merged": "SLOUČENO",
  "setup.from": "Z",
  "setup.passwordRequired": "Heslo je povinné.",
  "setup.indexerApiKeyHelpLink": "Najít klíč API vašeho indexeru",
  "setup.provenanceSource": "Zdroj",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "Načítání klientů a indexerů…",
  "setup.duplicatesMerged": "Duplicity sloučeny napříč instancemi",
  "setup.summaryLibraries": "Knihovny",
  "setup.summaryLibrariesDetail": "Napříč filmy, seriály a anime",
  "setup.summaryInstancesConnected": "Připojené instance",
  "setup.summaryInstancesConnectedDetail":
    "{{sonarr}} Sonarr · {{radarr}} Radarr",
  "setup.summaryRootsMapped": "Namapované zdrojové kořeny",
  "setup.summaryRootsMappedDetail": "Přesměrováno do knihovny Scryer",
  "setup.summaryPathsRemapped": "Přemapované cesty",
  "setup.summaryPathsRemappedDetail": "Zachován původ pro stav sledování",
  "setup.summaryClientsMerged": "Sloučeno napříč instancemi",
  "setup.summaryIndexersEnabled": "Podporováno a zapnuto",
  "setup.fetchingMonitoredStatus": "Načítání stavu sledování…",
  "setup.fetchingMonitoredStatusDetail":
    "Na pozadí se stahuje stav sledování každého titulu z vašich instancí.",
  "setup.monitoredStatusSynced": "Stav sledování synchronizován",
  "setup.monitoredStatusSyncedDetail":
    "Stav sledování každého titulu byl stažen z vašich instancí.",
  "setup.importGateHint":
    "Import nelze dokončit, dokud se nedokončí synchronizace stavu sledování.",
  "setup.importGateDoneHint": "Hotovo — import teď můžete dokončit.",
  "setup.titlesFetched": "Tituly: {{fetched}} / {{total}}",
  "setup.importWarmupFailedTitle": "Synchronizace stavu sledování se nezdařila",
  "setup.importWarmupFailedDetail":
    "Scryeru se nepodařilo dokončit stažení stavu sledování z vašich instancí. Zkontrolujte připojení a zkuste to znovu.",
  "setup.importWarmupRetrying": "Restartování synchronizace…",
  "setup.importWarmupSessionExpiredTitle": "Platnost přípravy importu vypršela",
  "setup.importWarmupSessionExpired":
    "Vaše příprava importu už není dostupná — Scryer se mohl restartovat, nebo zůstala příliš dlouho nečinná. Pro nový import se znovu připojte ke svým instancím.",
  "setup.importReconnect": "Připojit znovu",
  "setup.applyingImport": "Použití importu…",
  "setup.applyingImportDetail":
    "Zapisuje se importovaný stav sledování do vašich knihoven. Pokud opustíte stránku, pokračuje to dál.",
  "setup.importApplied": "Import použit",
  "setup.importAppliedDetail":
    "Stav sledování všech importovaných titulů byl zapsán do vašich knihoven.",
  "setup.importFinalizeFailedTitle": "Dokončení importu se nezdařilo",
  "setup.importFileEvidence":
    "{{source}} poskytl údaje o vydání přímo pro {{direct}} souborů a pro dalších {{history}} pomocí historie stahování.",
  "setup.importFileEvidencePartial":
    "Některé údaje o souborech nebo historii stahování se nepodařilo přečíst. Prohledávání použije dostupné údaje o vydání.",
  "settings.libraryScanArrEvidence":
    "Údaje o vydání pocházely ze souborů Arr pro {{direct}} souborů a z propojené historie pro dalších {{history}}. Přeskočené konflikty: {{conflicts}}.",
  "setup.titlesApplied": "Tituly: {{applied}} / {{total}}",
  "setup.importUnmappedRootsNotice":
    "Některé nalezené zdrojové složky stále potřebují knihovnu. Před dokončením se vraťte na krok Knihovny a namapujte je.",
  "settings.runSetupWizard": "Spustit průvodce nastavením",
  "history.title": "Historie",
  "history.empty": "Žádné události v historii",
  "history.loadError": "Historii se nepodařilo načíst.",
  "history.retry": "Zkusit znovu",
  "history.event": "Událost",
  "history.initial": "Počáteční",
  "history.upgrade": "Vylepšení",
  "history.prospectiveEpisodes": "Očekávané epizody",
  "history.titleColumn": "Titul",
  "history.date": "Datum",
  "history.actor": "Aktér",
  "history.allEvents": "Všechny události",
  "history.eventTypes": "Typy událostí",
  "history.eventTypesSelected": "Vybráno typů událostí: {{count}}",
  "history.grabbed": "Zařazeno ke stažení",
  "history.downloadFailed": "Stahování se nezdařilo",
  "history.blocklisted": "Na černé listině",
  "history.scanned": "Prohledáno",
  "history.imported": "Importováno",
  "history.importFailed": "Import se nezdařil",
  "history.importSkipped": "Import přeskočen",
  "history.importRejectedByRule": "Odmítnuto pravidlem",
  "history.downloadCompleted": "Staženo",
  "history.fileUpgraded": "Upgradováno",
  "history.fileRecycled": "Přesunuto do koše",
  "history.fileDeleted": "Smazáno",
  "history.fileRestored": "Obnoveno",
  "history.markedBad": "Označeno jako vadné",
  "history.fileRenamed": "Přejmenováno",
  "history.titleMoved": "Přesunuto",
  "history.rematched": "Přiřazeno znovu",
  "history.seedingStarted": "Seedování",
  "history.seedingCompleted": "Seedování dokončeno",
  "history.subtitleDownloaded": "Titulky staženy",
  "history.subtitleFailed": "Titulky selhaly",
  "history.subtitleDeleted": "Titulky smazány",
  "history.subtitleBlocklisted": "Titulky na černé listině",
  "history.downloadIgnored": "Ignorováno",
  "history.downloadMissing": "V klientovi není vidět",
  "history.actions": "Akce",
  "history.expandDetails": "Rozbalit podrobnosti události",
  "history.collapseDetails": "Sbalit podrobnosti události",
  "history.collectionId": "ID kolekce",
  "history.episodeCountSingle": "1 epizoda",
  "history.episodeCountMultiple": "Epizod: {{count}}",
  "history.unknownEvent": "Neznámá",
  "history.noMore": "Žádné další události",
  "history.pageRange": "{{start}}–{{end}}",
  "history.loadMore": "Načíst další",
  "history.placement": "Umístění",
  "history.placementHardLink": "Pevný odkaz",
  "history.placementCopy": "Zkopírováno",
  "history.placementSymlink": "Symbolický odkaz",
  "history.placementRenamed": "Přesunuto na místo",
  "history.placementAlreadyPresent": "Už v knihovně",
  "history.linkFallbackFailed": "Zkopírováno, protože pevný odkaz selhal",
  "history.linkFallbackNotPossible":
    "Zkopírováno, protože zde pevný odkaz není možný",
  "history.linkFallbackUnverifiable":
    "Zkopírováno, protože pevný odkaz se nepodařilo ověřit",
  "history.linkFallbackError": "chyba {{code}}",
  "indexerErrors.title": "Historie chyb indexeru",
  "indexerErrors.scopedTitle": "{{indexer}} — historie chyb",
  "indexerErrors.history": "Historie chyb",
  "indexerErrors.refresh": "Obnovit",
  "indexerErrors.retry": "Zkusit znovu",
  "indexerErrors.loading": "Načítání chyb indexeru…",
  "indexerErrors.loadingResponse": "Načítání zachycené odpovědi…",
  "indexerErrors.loadMore": "Načíst další",
  "indexerErrors.noMore": "Žádné další zachycené odpovědi",
  "indexerErrors.loadError": "Historii chyb indexeru se nepodařilo načíst.",
  "indexerErrors.detailLoadError": "Zachycenou odpověď se nepodařilo načíst.",
  "indexerErrors.detailMissing": "Tato zachycená odpověď už není dostupná.",
  "indexerErrors.empty":
    "Za posledních 30 dní nebyly zaznamenány žádné chyby indexeru.",
  "indexerErrors.retentionNotice":
    "Chyby indexeru se uchovávají 30 dní. HTTP odpovědi zahrnují zachycené hlavičky a tělo; u chyb přenosu se uchovávají pouze diagnostická data.",
  "indexerErrors.occurred": "Nastala",
  "indexerErrors.indexer": "Indexer",
  "indexerErrors.operation": "Operace",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "Klasifikace",
  "indexerErrors.message": "Zpráva",
  "indexerErrors.contentType": "Typ obsahu",
  "indexerErrors.providerCode": "Kód poskytovatele {{code}}",
  "indexerErrors.expand": "Rozbalit zachycenou odpověď",
  "indexerErrors.collapse": "Sbalit zachycenou odpověď",
  "indexerErrors.response": "Zachycená HTTP odpověď",
  "indexerErrors.noHttpResponse":
    "Nebyla přijata žádná HTTP odpověď; tato chyba přenosu má pouze diagnostické podrobnosti.",
  "indexerErrors.headers": "Hlavičky odpovědi",
  "indexerErrors.noHeaders": "Nebyly zachyceny žádné hlavičky odpovědi.",
  "indexerErrors.body": "Tělo odpovědi",
  "indexerErrors.formatted": "Formátováno",
  "indexerErrors.raw": "Surová data",
  "indexerErrors.redacted": "[před uložením odstraněno]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "Náhled je omezen na prvních 1 MiB z {{size}}. Stáhněte celé tělo, chcete-li prohlédnout všechna zachycená data.",
  "indexerErrors.emptyBody": "Tělo odpovědi je prázdné.",
  "indexerErrors.binaryBody":
    "Tato odpověď o velikosti {{size}} není platné UTF-8. Stáhněte ji, chcete-li prohlédnout zachycená data.",
  "indexerErrors.downloadFullBody": "Stáhnout celé tělo",
  "settings.autoBackupsTitle": "Automatické zálohy",
  "settings.autoBackupsDisabledMissingKeyToastTitle":
    "Automatické zálohy byly vypnuty",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "Automatické zálohy nyní vyžadují uložený záložní klíč. Otevřete Zálohy a nastavte klíč, abyste je znovu zapnuli.",
  "settings.autoBackupsDisabledMissingKeyToastAction": "Otevřít Zálohy",
  "settings.autoBackupsTime": "Čas denní zálohy",
  "settings.autoBackupsHour": "Hodina",
  "settings.autoBackupsMinute": "Minuta",
  "settings.autoBackupsNextRun": "Příští automatická záloha",
  "settings.autoBackupsNextRunNeedsKey": "Vypnuto (nejprve uložte heslo)",
  "settings.autoBackupsKeyLabel": "Klíč automatické zálohy",
  "settings.autoBackupsKeyHelpLabel": "O klíči automatické zálohy",
  "settings.autoBackupsSetKey": "Nastavit klíč automatické zálohy",
  "settings.autoBackupsKeyAlreadySetHint": "(záložní klíč je již nastaven)",
  "settings.autoBackupsKeyCleared": "Klíč zálohy vymazán.",
  "settings.autoBackupsClearKeyTitle": "Vymazat klíč zálohy?",
  "settings.autoBackupsClearKeyConfirm":
    "Uložený klíč automatické zálohy bude odebrán. Existující zálohy vytvořené s ním ho k obnovení stále potřebují.",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "Uložený klíč automatické zálohy bude odebrán a automatické zálohy se vypnou, dokud nebude uložen nový klíč. Existující zálohy vytvořené s ním ho k obnovení stále potřebují.",
  "settings.autoBackupsKeyClearedBackupsOff":
    "Klíč zálohy vymazán. Automatické zálohy jsou vypnuté, dokud nebude uložen nový klíč.",
  "settings.autoBackupsKeyHelp":
    "Pole nechte prázdné, chcete-li ponechat stávající uložený klíč. Pro jeho nahrazení zadejte novou hodnotu. Minimální počet znaků kromě mezer: {{count}}.",
  "settings.autoBackupsKeyRequired":
    "Automatické zálohy vyžadují uložený záložní klíč. Minimální počet znaků kromě mezer: {{count}}.",
  "settings.autoBackupsKeyTooShort":
    "Klíč automatických záloh je příliš krátký. Minimální počet znaků kromě mezer: {{count}}.",
  "settings.autoBackupsShowKey": "Zobrazit klíč automatické zálohy",
  "settings.autoBackupsHideKey": "Skrýt klíč automatické zálohy",
  "settings.autoBackupsSaved": "Nastavení automatických záloh uloženo.",
  "settings.backupLocationTitle": "Umístění záloh",
  "settings.backupLocationCustomPath": "Vlastní cesta k zálohám",
  "settings.backupLocationBrowse": "Procházet",
  "settings.backupLocationEffectivePath": "Aktivní cesta",
  "settings.backupLocationReset": "Použít výchozí",
  "settings.backupLocationResetTitle": "Použít výchozí složku záloh?",
  "settings.backupLocationResetConfirm":
    "Nové zálohy se budou ukládat do {{path}}. Existující zálohy zůstanou, kde jsou, a budou skryté, dokud se nepřepnete zpět.",
  "settings.backupLocationPickerTitle": "Vybrat záložní složku",
  "settings.backupLocationSaved": "Umístění záloh uloženo.",
  "settings.backupsEmpty": "Zatím nebyly vytvořeny žádné zálohy.",
  "settings.backupsCreate": "Vytvořit zálohu",
  "settings.backupsCreateTitle": "Vytvořit záložní balíček",
  "settings.backupsCreateDescription":
    "Chraňte tuto zálohu heslem. Stejné heslo bude vyžadováno při obnově.",
  "settings.backupsConfirmPassword": "Potvrdit heslo",
  "settings.backupsPasswordMismatch": "Hesla se neshodují",
  "settings.backupsQueued": "Vytváření zálohy bylo spuštěno na pozadí.",
  "settings.backupsDeletedCount": "Smazáno záloh: {{count}}.",
  "settings.backupsDeleteFailedCount": "Nepodařilo se smazat záloh: {{count}}.",
  "settings.backupsCreating": "Vytváří se",
  "settings.backupsReady": "Připraveno",
  "settings.backupsInvalid": "Neplatné",
  "settings.backupsFailed": "Selhalo",
  "settings.backupsEncrypted": "Zašifrováno",
  "settings.backupsPlaintext": "Nešifrováno",
  "settings.backupsManual": "Ruční",
  "settings.backupsAutomatic": "Automatická",
  "settings.backupsDownload": "Stáhnout",
  "settings.backupsDelete": "Smazat",
  "settings.backupsDeleteConfirm":
    "Smazat tento záložní balíček ze serveru? Žádná stažená kopie nebude ovlivněna.",
  "settings.backupsDeleteSelected": "Smazat vybrané",
  "settings.backupsDeleteSelectedConfirm":
    "Smazat vybrané záložní balíčky ze serveru ({{count}})? Žádné stažené kopie nebudou ovlivněny.",
  "settings.backupsSelect": "Vybrat {{name}}",
  "settings.backupsSelectAll": "Vybrat všechny zálohy",
  "settings.unsavedBackupChangesTitle": "Neuložené nastavení záloh",
  "settings.unsavedBackupChangesConfirm":
    "Máte neuložené změny v nastavení záloh. Opustit bez uložení?",
  "settings.recycleBin": "Koš",
  "settings.recycleBinEnabled": "Zapnout koš",
  "settings.recycleBinEnabledHelp":
    "Smazané a nahrazené mediální soubory se před trvalým odstraněním přesunou do koše.",
  "settings.recycleBinEnabledReadonly":
    "Stav koše řídí uživatelé, kteří mohou spravovat konfiguraci.",
  "settings.recycleBinPath": "Složka koše",
  "settings.recycleBinPathPlaceholder":
    ".scryer-recycle v každém kořeni knihovny",
  "settings.recycleBinPathHelp":
    "Ponechte prázdné pro použití složky .scryer-recycle uvnitř každého kořene knihovny. Vlastní složka musí být absolutní cesta mimo každý kořen knihovny.",
  "settings.recycleBinPathFilesystemWarning":
    "Udržujte složku na stejném souborovém systému jako vaše média. Na jiném souborovém systému recyklace každý soubor zkopíruje a poté smaže originál, což je pomalejší a ruší pevné odkazy (hardlinks) sdílené s vaším klientem pro stahování.",
  "settings.recycleBinPathExistingItems":
    "Změna složky přesune položky, které už jsou v koši, do nové složky. Položka, kterou nelze přesunout, zůstane v předchozí složce a po uložení se zobrazí zde.",
  "settings.recycleBinRetentionDays": "Uchovávat soubory v koši (dní)",
  "settings.recycleBinRetentionDaysHelp":
    "Soubory v koši jsou po tomto počtu dní trvale smazány.",
  "settings.recycleBinRetentionDaysInvalid":
    "Zadejte celé číslo dní od {{min}} do {{max}}.",
  "settings.recycleBinEffectivePaths": "Smazané soubory aktuálně míří do:",
  "settings.recycleBinNoEffectivePaths":
    "Zatím nejsou nastaveny žádné kořeny knihoven.",
  "settings.recycleBinValidationError":
    "Automatické čištění je pozastaveno, dokud se toto neopraví: {{error}}",
  "settings.recycleBinSection": "Spravovat soubory médií v koši",
  "settings.recycleBinLibraryFilter": "Knihovny",
  "settings.recycleBinEmpty": "Koš je prázdný.",
  "settings.recycleBinNoManageableLibraries":
    "Pro správu položek koše nejsou dostupné žádné knihovny.",
  "settings.recycleBinRestore": "Obnovit",
  "settings.recycleBinDelete": "Smazat",
  "settings.recycleBinEmptyAll": "Vyprázdnit koš",
  "settings.recycleBinEmptyConfirm":
    "Trvale smazat všechny položky v aktuálním zobrazení koše ({{count}})? Tuto akci nelze vrátit zpět.",
  "settings.recycleBinReason": "Důvod",
  "settings.recycleBinSize": "Velikost",
  "settings.recycleBinRecycled": "Přesunuto do koše",
  "settings.recycleBinScheduledDeletion": "Plánované smazání",
  "settings.recycleBinFilterPlaceholder":
    "Filtrovat podle názvu souboru nebo titulu",
  "settings.recycleBinFilterAria":
    "Filtrovat soubory v koši podle názvu souboru nebo titulu",
  "settings.recycleBinSelectedCount": "Vybráno: {{count}}",
  "settings.recycleBinRestoreSelected": "Obnovit vybrané",
  "settings.recycleBinDeleteSelected": "Smazat vybrané",
  "settings.recycleBinClearSelection": "Zrušit výběr",
  "settings.recycleBinNoFilterMatches":
    "Žádné soubory v koši tomuto filtru neodpovídají.",
  "settings.recycleBinSelectAllFiltered":
    "Vybrat všechny filtrované soubory v koši",
  "settings.recycleBinSelectTitle": "Vybrat {{title}}",
  "settings.recycleBinSelectFile": "Vybrat {{name}}",
  "settings.recycleBinUnassociatedFiles": "Nepřiřazené soubory",
  "settings.recycleBinHistory": "Související historie titulu",
  "settings.recycleBinHistoryFor": "Zobrazit související historii pro {{name}}",
  "settings.recycleBinHistoryEmpty":
    "V této instanci není dostupná žádná propojená historie. Titul nebo události mohou chybět, nebo položka může být starší než uchovávaná propojení souborů a získávání.",
  "settings.recycleBinHistoryTruncated":
    "Tento souhrn zobrazuje až 50 souvisejících událostí z posledních 5 000 událostí získávání a souborů pro titul. Starší související historie nemusí být zahrnuta.",
  "settings.recycleBinFileCountOne": "{{count}} soubor",
  "settings.recycleBinFileCountOther": "Souborů: {{count}}",
  "settings.recycleBinBatchLimit":
    "Maximální počet souborů v koši vybraných najednou: {{count}}.",
  "settings.recycleBinRestoreQueuedOne":
    "Obnova {{count}} souboru v koši zařazena do fronty.",
  "settings.recycleBinRestoreQueuedOther":
    "Obnova souborů v koši zařazena do fronty ({{count}}).",
  "settings.recycleBinDeleteQueuedOne":
    "Smazání {{count}} souboru v koši zařazeno do fronty.",
  "settings.recycleBinDeleteQueuedOther":
    "Smazání souborů v koši zařazeno do fronty ({{count}}).",
  "settings.recycleBinRestoreSelectedTitle": "Obnovit soubory z koše",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} cíl je obsazen. Zvolte, zda ponechat oba soubory, nebo před obnovením přesunout aktuální soubor do koše.",
  "settings.recycleBinRestoreOccupiedOther":
    "Obsazených cílů: {{count}}. Zvolte, zda ponechat oba soubory, nebo před obnovením přesunout aktuální soubor do koše.",
  "settings.recycleBinRestoreDescriptionOne":
    "Obnovit {{count}} vybraný soubor na jeho původní cestu.",
  "settings.recycleBinRestoreDescriptionOther":
    "Obnovit vybrané soubory ({{count}}) na jejich původní cesty.",
  "settings.recycleBinRestoreBadFileOne":
    "1 položka je soubor označený jako vadný pro svůj titul.",
  "settings.recycleBinRestoreBadFileOther":
    "Položky označené pro své tituly jako vadné soubory: {{count}}.",
  "settings.recycleBinRestoreClearBadFiles":
    "Přesto je obnovit a zrušit jejich označení. Vyžaduje oprávnění ke správě těchto titulů.",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "Trvale smazat {{count}} vybraný soubor v koši. Tuto akci nelze vrátit zpět.",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "Trvale smazat vybrané soubory v koši ({{count}}). Tuto akci nelze vrátit zpět.",
  "settings.recycleBinKeepBothAndRestore": "Ponechat oba a obnovit",
  "settings.recycleBinReplaceExistingAndRestore":
    "Nahradit existující a obnovit",
  "settings.recycleBinKeepBoth": "Ponechat oba",
  "settings.recycleBinKeepBothDescription":
    "Obnovit konfliktní soubory s příponou -restored.",
  "settings.recycleBinReplaceExisting": "Nahradit existující",
  "settings.recycleBinReplaceExistingDescription":
    "Přesunout každý aktuální soubor do koše a poté na jeho místo obnovit vybraný soubor.",
  "status.recycleBinSettingsSaved": "Nastavení koše uloženo.",
  "settings.recycleBinRelocatedOne":
    "Přesunuta {{count}} položka z koše do nové složky.",
  "settings.recycleBinRelocatedOther":
    "Přesunuto položek z koše do nové složky: {{count}}.",
  "settings.recycleBinRelocationFailedOne":
    "{{count}} položku z koše se nepodařilo přesunout:",
  "settings.recycleBinRelocationFailedOther":
    "Nepodařilo se přesunout položky z koše ({{count}}):",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "Nastavení koše uloženo, ale některé položky z koše se nepodařilo přesunout.",
  "appUpgrade.title": "Upgrade aplikace",
  "appUpgrade.subtitle": "Správa verzí a upgradů",
  "appUpgrade.upgradeNow": "Upgradovat nyní",
  "appUpgrade.confirmTitle": "Upgradovat aplikaci?",
  "appUpgrade.confirmDescription": "Upgradovat na verzi {{version}}?",
  "appUpgrade.confirmAction": "Spustit upgrade",
  "appUpgrade.restartNotice": "Scryer se během tohoto upgradu restartuje.",
  "appUpgrade.uacNotice": "Windows zobrazí místní výzvu ke zvýšení oprávnění.",
  "appUpgrade.startFailed": "Nepodařilo se spustit upgrade.",
  "appUpgrade.targetChanged":
    "Dostupná aktualizace se změnila. Zkontrolujte ji a zkuste to znovu.",
  "appUpgrade.loading": "Načítání stavu upgradu…",
  "appUpgrade.currentVersion": "Aktuální verze",
  "appUpgrade.availableVersion": "Dostupná verze",
  "appUpgrade.noUpdate": "Není dostupná žádná aktualizace",
  "appUpgrade.installationKind": "Typ instalace",
  "appUpgrade.managementOwner": "Správce upgradu",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "Operátor",
  "appUpgrade.eligibility": "Způsobilost k upgradu",
  "appUpgrade.eligibility.eligible":
    "Tuto instalaci lze upgradovat přímo v aplikaci.",
  "appUpgrade.eligibility.managed_by_docker": "Tuto instalaci spravuje Docker.",
  "appUpgrade.eligibility.managed_by_homebrew":
    "Tuto instalaci spravuje Homebrew.",
  "appUpgrade.eligibility.managed_by_winget": "Tuto instalaci spravuje winget.",
  "appUpgrade.eligibility.windows_supervised":
    "Tato instalace pro Windows je spravována externě.",
  "appUpgrade.eligibility.disabled_by_operator":
    "Upgrady v aplikaci byly vypnuty operátorem.",
  "appUpgrade.eligibility.unsupported_layout":
    "Toto uspořádání instalace není podporováno.",
  "appUpgrade.eligibility.install_dir_not_writable":
    "Do instalačního adresáře nelze zapisovat.",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS spouští Scryer z dočasné kopie. Přesuňte Scryer do složky Aplikace a otevřete ho odtud.",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer běží na svazku pouze pro čtení. Přetáhněte Scryer do složky Aplikace a otevřete ho odtud.",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "Tato aplikace nebyla spuštěna aplikací Scryer, takže ji po upgradu nelze restartovat.",
  "appUpgrade.eligibility.unknown": "Způsobilost k upgradu není k dispozici.",
  "appUpgrade.rebootRequired":
    "Pro dokončení tohoto upgradu restartujte Windows.",
  "appUpgrade.activeRun": "Upgrade probíhá",
  "appUpgrade.latestRun": "Poslední upgrade",
  "appUpgrade.runStatusLabel": "Stav: {{status}}",
  "appUpgrade.runStatus.queued": "Ve frontě",
  "appUpgrade.runStatus.discovering": "Příprava",
  "appUpgrade.runStatus.running": "Probíhá",
  "appUpgrade.runStatus.completed": "Dokončeno",
  "appUpgrade.runStatus.warning": "Dokončeno s upozorněními",
  "appUpgrade.runStatus.failed": "Selhalo",
  "appUpgrade.phase.checking": "Kontrola",
  "appUpgrade.phase.downloading": "Stahování",
  "appUpgrade.phase.verifying": "Ověřování",
  "appUpgrade.phase.staging": "Příprava",
  "appUpgrade.phase.applying": "Použití",
  "appUpgrade.phase.awaiting_elevation": "Čeká se na zvýšení oprávnění",
  "appUpgrade.phase.restarting": "Restartování",
  "appUpgrade.phase.reboot_required": "Je nutný restart",
  "appUpgrade.phase.unknown": "Pracuje se",
  "appUpgrade.downloadProgress": "Staženo {{downloaded}} z {{total}}",
  "appUpgrade.downloadedBytes": "Staženo {{downloaded}}",
  "appUpgrade.operatorGuidance": "Upgrade spravovaný operátorem",
  "appUpgrade.guidance.winget":
    "Spusťte tento příkaz v terminálu se zvýšenými oprávněními.",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker":
    "Stáhněte nový image a znovu vytvořte kontejner pomocí vaší konfigurace nasazení.",
  "appUpgrade.guidance.homebrew": "Spusťte tento příkaz v terminálu.",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled":
    "Upgrady v aplikaci jsou vypnuty nastavením prostředí.",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other":
    "Použijte metodu upgradu poskytnutou operátorem této instalace.",
  "appUpgrade.installationKind.portable": "Přenosná",
  "appUpgrade.installationKind.directMsi": "Přímý MSI",
  "appUpgrade.installationKind.macosAppBundle": "Aplikace pro macOS",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows (spravováno)",
  "appUpgrade.installationKind.disabled": "Vypnuto",
  "appUpgrade.installationKind.unsupported": "Nepodporováno",
  "appUpgrade.success": "Aktualizováno na verzi {{version}}",
  "appUpgrade.failed": "Aktualizace se nezdařila.",
  "settings.lifecycleRules": "Pravidla životního cyklu",
  "nav.rules": "Pravidla",
  "settings.rulesScoring": "Pravidla hodnocení",
  "settings.lifecycleNavRules": "Pravidla",
  "settings.lifecycleNavTry": "Vyzkoušet pravidlo",
  "settings.lifecycleNavHistory": "Historie",
  "settings.lifecycleRuleAction": "Akce",
  "settings.lifecycleActionSequence": "Posloupnost akcí",
  "settings.lifecycleSequenceObserveOnly": "Pouze zkušební běh",
  "settings.lifecycleSequenceHistoryWaiting": "čeká na dřívější krok",
  "settings.lifecycleSequenceHistorySearchRequested": "vyhledávání vyžádáno",
  "settings.lifecycleSequenceHistorySearchAccepted": "přijato",
  "settings.lifecycleSequenceHistoryJob": "úloha {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "Zrušit sledování",
  "settings.lifecycleSequenceStepDeleteFiles": "Smazat soubory",
  "settings.lifecycleSequenceStepChangeQualityProfile": "Změnit profil kvality",
  "settings.lifecycleSequenceStepSearch": "Vyhledat",
  "settings.lifecycleSequenceStepAddTags": "Přidat štítky",
  "settings.lifecycleSequenceStepRemoveTags": "Odebrat štítky",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles": "Smazat titul a soubory",
  "settings.lifecycleRuleGraceDays": "Dny ochranné doby",
  "settings.lifecycleRuleGraceDaysHelp":
    "Počet dní od první shody každého subjektu, než se jeho akce stane splatnou.",
  "settings.lifecycleRuleScheduleHelp":
    "Každé pravidlo běží podle vlastního plánu. Běh pravidlo vyhodnotí a poté provede akce u kandidátů, jejichž ochranná doba uplynula. Změna plánu stav pravidla nemění. Denní, týdenní a cron časy používají místní čas serveru.",
  "settings.lifecycleRuleScheduleManualHelp":
    "Toto pravidlo se samo nikdy nespustí. Spusťte ho z části Běhy a historie.",
  "settings.lifecycleRuleLibraries": "Rozsah knihoven",
  "settings.lifecycleRuleLibrariesHelp":
    "Ponecháním všech knihoven nezaškrtnutých rozšíříte rozsah pravidla na celou kolekci.",
  "settings.lifecycleRuleLibrariesAll": "Všechny knihovny",
  "settings.lifecycleRuleCreate": "Vytvořit pravidlo životního cyklu",
  "settings.lifecycleRuleUpdate": "Aktualizovat pravidlo životního cyklu",
  "settings.lifecycleRuleCopy": "Kopírovat jako nové pravidlo",
  "settings.lifecycleRuleCreateNew": "Vytvořit nové pravidlo životního cyklu",
  "settings.lifecycleRuleValidationRequired":
    "Je vyžadován název, zdroj porovnávání a akce.",
  "settings.lifecycleRuleConfirmDiscardTitle": "Zahodit neuložené změny?",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "Editor pravidla životního cyklu obsahuje neuložené změny, které budou ztraceny.",
  "settings.lifecycleRuleDeleting": "Smazat pravidlo životního cyklu {{name}}?",
  "settings.noLifecycleRulesFound": "Zatím žádná pravidla životního cyklu.",
  "settings.lifecycleActionDoNothing": "Neprovádět nic",
  "settings.lifecycleActionUnmonitorScopeKeepFiles":
    "Zrušit sledování rozsahu, soubory zachovat",
  "settings.lifecycleActionDeleteTitleAndFiles": "Smazat titul a jeho soubory",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "Zrušit sledování titulu, smazat všechny soubory",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "Zrušit sledování seriálu, smazat existující soubory",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "Zrušit sledování rozsahu, smazat jeho soubory",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "Zrušit sledování řady, smazat její soubory a poté smazat seriál, je-li prázdný",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "Zrušit sledování řady a poté zrušit sledování seriálu, je-li prázdný",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "Změnit profil kvality a vyhledat, pokud se změnil",
  "settings.lifecyclePreviewTitle": "Náhled",
  "settings.lifecyclePreviewSubtitle":
    "Spustí porovnávání vůči titulům, řadám nebo epizodám v jeho rozsahu. Náhled ukazuje, co by odpovídalo, a nic nemění.",
  "settings.lifecyclePreviewLibrary": "Knihovna",
  "settings.lifecyclePreviewLibraryPlaceholder": "Vyberte knihovnu",
  "settings.lifecyclePreviewLimit": "Subjekty",
  "settings.lifecyclePreviewLimitHelp": "Subjektů na jeden běh: až {{max}}.",
  "settings.lifecyclePreviewRun": "Spustit náhled",
  "settings.lifecyclePreviewRunning": "Probíhá náhled...",
  "settings.lifecyclePreviewNoTitles": "Nebyl vyhodnocen žádný titul.",
  "settings.lifecyclePreviewColOutcome": "Výsledek",
  "settings.lifecyclePreviewColReasons": "Kódy důvodu",
  "settings.lifecyclePreviewOutcomeMatch": "SHODA",
  "settings.lifecyclePreviewOutcomeNoMatch": "BEZ SHODY",
  "settings.lifecyclePreviewOutcomeUnknown": "NEZNÁMÉ",
  "settings.lifecyclePreviewOutcomeError": "CHYBA",
  "settings.lifecyclePreviewMeta":
    "Vyhodnoceno {{time}} · porovnávání {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "Pravidlo",
  "settings.lifecyclePreviewRuleSelectPlaceholder": "Vyberte uložené pravidlo",
  "settings.lifecycleRuleUpdated": "Pravidlo životního cyklu aktualizováno.",
  "settings.lifecycleRuleCreated":
    "Pravidlo životního cyklu vytvořeno a uloženo jako vypnuté.",
  "settings.lifecycleRuleDeleted": "Pravidlo životního cyklu {{name}} smazáno.",
  "settings.lifecycleRuleState": "Stav",
  "settings.lifecycleRuleStateHelp":
    "Vypnutá pravidla se nikdy nevyhodnocují. Zkušební běh zaznamenává kandidáty, aniž by na nich cokoli prováděl. Zapnutá pravidla jednají na svých kandidátech po uplynutí každé ochranné doby.",
  "settings.lifecycleRuleStateUpdated": "Aktualizováno: {{name}}.",
  "settings.lifecycleRuleStateDisabled": "Vypnuto",
  "settings.lifecycleRuleStateDisabledHelp": "Nikdy nevyhodnocováno.",
  "settings.lifecycleRuleStateDryRun": "Zkušební běh",
  "settings.lifecycleRuleStateDryRunHelp":
    "Zaznamenává kandidáty, neprovádí žádnou akci.",
  "settings.lifecycleRuleStateEnabled": "Zapnuto",
  "settings.lifecycleRuleStateEnabledHelp":
    "Jedná na kandidátech po uplynutí jejich ochranné doby.",
  "settings.lifecycleRuleEditedSinceEnabled":
    "Upraveno od zapnutí. Zkontrolujte kandidáty a zapněte jej znovu.",
  "settings.lifecycleRuleSystemOwned": "Vestavěné",
  "settings.lifecycleRuleView": "Zobrazit",
  "settings.lifecycleRuleViewTitle": "Zobrazit vestavěné pravidlo",
  "settings.lifecycleRuleSystemOwnedNote":
    "Toto pravidlo je součástí Scryeru a nelze ho upravit. Jeho stav změníte v seznamu pravidel.",
  "settings.lifecycleSwitchEnabled": "Životní cyklus",
  "settings.lifecycleSwitchEnabledHelp":
    "Vyhodnocuje pravidla a zobrazuje jejich kandidáty na této instanci.",
  "settings.lifecycleSwitchActionsPaused": "Pozastavit všechny akce",
  "settings.lifecycleSwitchActionsPausedHelp":
    "Během pozastavení zapnutá pravidla nadále zaznamenávají kandidáty, ale nic se neruší ze sledování, nemění ani nemaže.",
  "settings.lifecycleSwitchesLocked":
    "Čtení přepínačů životního cyklu vyžaduje oprávnění k systémovému nastavení. Zeptejte se správce, zda jsou pravidla životního cyklu zapnutá a zda jsou akce pozastavené.",
  "settings.lifecycleSwitchesUpdated":
    "Nastavení životního cyklu aktualizováno.",
  "settings.lifecycleUnpauseConfirmTitle": "Obnovit akce životního cyklu?",
  "settings.lifecycleUnpauseConfirmBody":
    "Zapnutá pravidla budou jednat na svých kandidátech po uplynutí každé ochranné doby, včetně pravidel, která mažou soubory.",
  "settings.lifecycleUnpauseConfirmAction": "Obnovit akce",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "Pro tuto instanci nejsou zapnutá pravidla životního cyklu, takže se nezobrazují žádní kandidáti.",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "Všechna pravidla jsou vypnutá, takže se nic nevyhodnocuje. Nejprve nastavte některé pravidlo na zkušební běh.",
  "settings.lifecycleArmDestructiveIntro":
    "{{name}} maže soubory. Po zapnutí bude jednat na níže uvedených kandidátech po uplynutí každé ochranné doby, pokud nejsou akce pozastaveny.",
  "settings.lifecycleArmDestructiveTitle":
    "Zapnout pravidlo, které maže soubory?",
  "settings.lifecycleArmDestructiveLoading":
    "Počítají se kandidáti, které toto pravidlo již drží…",
  "settings.lifecycleArmDestructiveCount":
    "Kandidátů, na kterých lze jednat: {{count}}.",
  "settings.lifecycleArmDestructiveNoCandidates":
    "Toto pravidlo aktuálně nedrží žádné kandidáty, na kterých by bylo možné jednat.",
  "settings.lifecycleArmDestructiveCountChanged":
    "Počet kandidátů se změnil: toto pravidlo nyní drží {{count}}. Pro pokračování potvrďte aktuální počet.",
  "settings.lifecycleArmDestructiveAcknowledge":
    "Zapnout mazání souborů pro tituly: {{count}}.",
  "settings.lifecycleArmDestructiveConfirm": "Zapnout",
  "settings.lifecycleCandidatesTitle": "Brzy odejde",
  "settings.lifecycleCandidatesSubtitle":
    "Tituly, kterým odpovídá nějaké pravidlo, nejdříve splatné jako první. Zatím se s nimi nic neprovedlo.",
  "settings.lifecycleCandidatesFilterRule": "Pravidlo",
  "settings.lifecycleCandidatesFilterState": "Stav",
  "settings.lifecycleCandidatesFilterLibrary": "Knihovna",
  "settings.lifecycleCandidatesAllRules": "Všechna pravidla",
  "settings.lifecycleCandidatesAllStates": "Všechny stavy",
  "settings.lifecycleCandidatesAllLibraries": "Všechny knihovny",
  "settings.lifecycleCandidatesColRule": "Pravidlo",
  "settings.lifecycleCandidatesColState": "Stav",
  "settings.lifecycleCandidatesColFirstMatched": "První shoda",
  "settings.lifecycleCandidatesColDue": "Splatnost",
  "settings.lifecycleCandidatesHeldSince": "Drženo od {{time}}",
  "settings.lifecycleCandidatesEmpty":
    "Žádní kandidáti neodpovídají těmto filtrům.",
  "settings.lifecycleCandidateExclude": "Vyloučit tento titul",
  "settings.lifecycleCandidateStateObserving": "Sledováno",
  "settings.lifecycleCandidateStatePendingAction": "Akce čeká na vyřízení",
  "settings.lifecycleCandidateStateDue": "Splatné",
  "settings.lifecycleCandidateStateExecuting": "Probíhá",
  "settings.lifecycleCandidateStateSucceeded": "Úspěšné",
  "settings.lifecycleCandidateStateFailed": "Neúspěšné",
  "settings.lifecycleCandidateStateCanceled": "Zrušeno",
  "settings.lifecycleCandidateStateExcluded": "Vyloučeno",
  "settings.lifecycleCandidateStateBlocked": "Blokováno",
  "settings.lifecycleCountdownDueNow": "Splatné nyní",
  "settings.lifecycleCountdownInMinutes": "za {{count}} min",
  "settings.lifecycleCountdownInHours": "za {{count}} h",
  "settings.lifecycleCountdownInDays": "za {{count}} d",
  "settings.lifecycleCountdownOverdueMinutes": "{{count}} min po splatnosti",
  "settings.lifecycleCountdownOverdueHours": "{{count}} h po splatnosti",
  "settings.lifecycleCountdownOverdueDays": "{{count}} d po splatnosti",
  "settings.lifecycleRunScope": "Rozsah",
  "settings.lifecycleRunScopeAll": "Každé pravidlo",
  "settings.lifecycleRunEvaluationNow": "Vyhodnotit nyní",
  "settings.lifecycleRunEvaluationRunning": "Probíhá vyhodnocování…",
  "settings.lifecycleRunActionsNow": "Spustit akce nyní",
  "settings.lifecycleRunActionsRunning": "Probíhají akce…",
  "settings.lifecycleRunActionsNeedsRule":
    "Vyberte výše jedno pravidlo, které má teď zasáhnout.",
  "settings.lifecycleRunActionsHeldHelp":
    "Okamžité spuštění akcí nejprve vyhodnotí pravidlo, stejně jako každý plánovaný běh, takže se na pozdržené tituly podívá znovu. Titul, který vyhodnocení přidá a který je už splatný, například u pravidla bez ochranné lhůty, se zpracuje v témže běhu, včetně mazání.",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "Vyberte pravidlo, které má zasáhnout. Pravidla jednají jen sama za sebe, takže okamžitý zásah potřebuje jedno pravidlo.",
  "settings.lifecycleRunStarted": "Běh spuštěn.",
  "settings.lifecycleRunNotStarted": "Nic se nespustilo: {{message}}",
  "settings.lifecycleEvaluationRunsTitle": "Vyhodnocovací běhy",
  "settings.lifecycleEvaluationRunsEmpty":
    "Zatím nejsou zaznamenány žádné vyhodnocovací běhy.",
  "settings.lifecycleActionRunsTitle": "Běhy akcí",
  "settings.lifecycleActionRunsEmpty":
    "Zatím nejsou zaznamenány žádné běhy akcí.",
  "settings.lifecycleRunColStarted": "Spuštěno",
  "settings.lifecycleRunColStatus": "Stav",
  "settings.lifecycleRunColCounts": "Počty",
  "settings.lifecycleRunColDuration": "Doba trvání",
  "settings.lifecycleRunCounts":
    "Vyhodnoceno {{evaluated}} · shoda {{matched}} · bez shody {{noMatch}} · neznámé {{unknown}} · chyb {{errors}}",
  "settings.lifecycleRunDuration": "{{seconds}} s",
  "settings.lifecycleRunRevision": "rev. {{revision}}",
  "settings.lifecycleRunStatusRunning": "Probíhá",
  "settings.lifecycleRunStatusSucceeded": "Úspěšné",
  "settings.lifecycleRunStatusFailed": "Neúspěšné",
  "settings.lifecycleRunStatusHeld": "Pozdrženo",
  "settings.lifecycleRunStatusAlreadySatisfied": "Již splněno",
  "settings.lifecycleRunStatusSkipped": "Přeskočeno",
  "settings.lifecycleActionRunColAttempt": "Pokus",
  "settings.lifecycleExclusionsTitle": "Výjimky",
  "settings.lifecycleExclusionsSubtitle":
    "Tituly, na které pravidlo životního cyklu nesmí nikdy jednat. Globální výjimka platí pro každé pravidlo.",
  "settings.lifecycleExclusionsEmpty": "Žádné výjimky.",
  "settings.lifecycleExclusionColScope": "Rozsah",
  "settings.lifecycleExclusionColReason": "Důvod",
  "settings.lifecycleExclusionColCreated": "Přidáno",
  "settings.lifecycleExclusionScopeGlobal": "Každé pravidlo",
  "settings.lifecycleExclusionRemove": "Odebrat výjimku",
  "settings.lifecycleExclusionRemoved": "Výjimka pro {{title}} odebrána.",
  "settings.lifecycleExclusionRemoving": "Odebrat výjimku pro {{title}}?",
  "settings.lifecycleExcludeTitle": "Vyloučit z pravidel životního cyklu",
  "settings.lifecycleExcludeBody":
    "{{title}} bude od příštího vyhodnocení vyloučen a jeho kandidát se přesune do stavu vyloučeno.",
  "settings.lifecycleExcludeScope": "Rozsah",
  "settings.lifecycleExcludeScopeGlobal": "Každé pravidlo",
  "settings.lifecycleExcludeReason": "Důvod",
  "settings.lifecycleExcludeReasonPlaceholder":
    "Proč je tento titul vyloučen (volitelné)",
  "settings.lifecycleExcludeConfirm": "Vyloučit",
  "settings.lifecycleExcluded":
    "Vyloučeno z pravidel životního cyklu: {{title}}.",
  "settings.refLifecycleTitle": "Referenční vstupy životního cyklu",
  "settings.refLifecycleIntro":
    "Každé pravidlo životního cyklu dostane jeden vstupní objekt na subjekt: input.subject určuje, co se vyhodnocuje, input.library udává, kde to žije, input.facts nese snímek faktů a obálka vyhodnocení sedí přímo na input. Fakt je obyčejná hodnota a klíč jednoduše chybí, když není co hlásit — pište tedy input.facts.monitored, ne kontrolu stavu. Pokud pravidlo čte fakt, který Scryer pro daný subjekt nedokázal zjistit, Scryer za vás subjekt pozdrží; tuto pojistku nikdy nemusíte psát sami.",
  "settings.refLifecycleOutputTitle": "Výstup pravidla",
  "settings.refLifecycleOutputIntro":
    "Pravidlo určuje, co udělat, definováním akcí a volitelných unknown a reasons. Subjekt odpovídá, když pro něj platí alespoň jedna akce. Rozhodnutí, které nemá přesně tento tvar, je odmítnuto, ne převedeno.",
  "settings.refLifecycleOutputUnknown":
    "unknown — boolean. Nastavte jej, když samotné pravidlo nevidí dost na rozhodnutí; unknown má vždy přednost před shodou. Fakty, které Scryer nedokázal zjistit, jsou za vás už vyřešeny, takže tohle slouží jen pro vaše vlastní úsudky.",
  "settings.refLifecycleOutputReasons":
    "reasons — seznam nebo sada až 32 krátkých strojových kódů, každý nejvýše 120 znaků, vysvětlujících rozhodnutí. Ukládají se ke kandidátovi a zobrazují se v náhledu.",
  "settings.refLifecycleOutputNoPackage":
    "Nepište řádek package ani import. Scryer oba přidává při ukládání pravidla a pro editor je zase odstraní.",
  "settings.refLifecycleSectionInput": "— Obálka vyhodnocení",
  "settings.refLifecycleInputSchemaVersion":
    "Verze vstupního dokumentu životního cyklu, pro kterou je toto pravidlo napsáno",
  "settings.refLifecycleInputEvaluationTime":
    "Okamžik ve formátu RFC3339 zachycený jednou za běh, takže každý subjekt porovnává vůči stejným hodinám. Použijte jej pro výpočty s daty — time.now_ns() existuje, ale stejný subjekt by se při opakování mohl rozhodnout jinak.",
  "settings.refLifecycleSectionSubject":
    "— Titul, řada nebo epizoda ve vyhodnocení",
  "settings.lifecycleFileSummary": "Soubory: {{count}} · {{size}}",
  "settings.lifecycleTestTitle": "Vyberte titul k otestování",
  "settings.lifecyclePreviewExcluded": "Vyloučeno z akcí",
  "settings.lifecyclePreviewEstimatedDue": "Při shodě nyní: {{time}}",
  "settings.lifecyclePreviewDue": "Konec ochranné doby: {{time}}",
  "settings.lifecyclePreviewSubject": "Testovaný subjekt",
  "settings.lifecyclePreviewSample": "Vzorek knihovny",
  "settings.lifecycleRuleTemplate": "Šablona",
  "settings.lifecycleRuleTemplatePlaceholder": "Začít od šablony",
  "settings.lifecycleFileDeleted": "Smazáno",
  "settings.lifecycleFilePending": "Čeká",
  "settings.lifecycleFileColPath": "Soubor",
  "settings.lifecycleFileResults": "Výsledky souborů",
  "settings.lifecycleFileProgress":
    "Smazáno: {{completed}} · zbývá: {{remaining}}",
  "settings.refLifecycleSubjectId":
    "ID titulu, kolekce nebo epizody Scryer pro vybraný rozsah",
  "settings.refLifecycleCollectionId":
    "ID vlastnící kolekce řady pro subjekty typu řada a epizoda, je-li známo",
  "settings.refLifecycleSubjectKind":
    "Granularita vyhodnocení: titul, řada nebo epizoda",
  "settings.refLifecycleSubjectTitleId":
    "Identifikátor Scryer titulu, ke kterému subjekt patří",
  "settings.refLifecycleSubjectSeasonNumber":
    "Číslo řady pro subjekty typu řada a epizoda, je-li známo",
  "settings.refLifecycleSubjectEpisodeId":
    "Identifikátor epizody; přítomen jen u subjektů typu epizoda",
  "settings.refLifecycleSubjectFacet":
    "Mediální oblast titulu (film, seriál, anime)",
  "settings.refLifecycleSubjectName":
    "Zobrazovaný název titulu, řady nebo epizody",
  "settings.refLifecycleSubjectYear": "Rok vydání titulu, je-li známý",
  "settings.refLifecycleSectionLibrary": "— Knihovna, ve které subjekt žije",
  "settings.refLifecycleLibraryId": "Identifikátor knihovny obsahující subjekt",
  "settings.refLifecycleLibraryName": "Zobrazovaný název této knihovny",
  "settings.refLifecycleSectionQualityProfile":
    "— Profil kvality, pro který je toto vyhodnocení",
  "settings.refLifecycleQualityProfileId": "ID profilu kvality, pokud je známé",
  "settings.refLifecycleQualityProfileName":
    "Název profilu kvality, pokud je známý",
  "settings.refLifecycleQualityProfileMain":
    "Zda jde o hlavní profil kvality titulu",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" rozhoduje o akcích pro celý titul nad všemi soubory; "quality_profile" rozhoduje o akcích se soubory, hledání, profilem kvality a titulky jen pro soubory tohoto profilu',
  "settings.refLifecycleSectionSeason": "Řada (jen akce pro řadu)",
  "settings.refLifecycleSeasonId": "ID posuzované řady.",
  "settings.refLifecycleSeasonFacts":
    "Vlastní údaje řady, které čtou akce pro řadu, například delete_season_files.",
  "settings.refLifecycleSeasonObservations": "Obálky pozorování údajů řady.",
  "settings.refLifecycleSectionEpisode": "Epizoda (jen akce pro epizodu)",
  "settings.refLifecycleEpisodeId": "ID posuzované epizody.",
  "settings.refLifecycleEpisodeNumber": "Číslo epizody v řadě, je-li známé.",
  "settings.refLifecycleEpisodeFacts":
    "Vlastní údaje epizody, které čtou akce pro epizodu, například delete_episode_files.",
  "settings.refLifecycleEpisodeObservations":
    "Obálky pozorování údajů epizody.",
  "settings.refLifecycleFactsStorageRoots":
    "Jedna položka pro každý nastavený kořen, na kterém jsou soubory subjektu, s volným místem daného kořene. Neznámé, pokud některý z těchto kořenů nelze přečíst.",
  "settings.refLifecycleSectionStorageRoots": "Kořen úložiště",
  "settings.refLifecycleStorageRootId": "ID nastaveného kořene.",
  "settings.refLifecycleStorageRootPath": "Cesta nastaveného kořene.",
  "settings.refLifecycleStorageRootAvailableBytes":
    "Volné bajty na svazku kořene.",
  "settings.refLifecycleStorageRootTotalBytes":
    "Celkové bajty na svazku kořene.",
  "settings.refLifecycleStorageRootAvailablePercent":
    "Volné místo na svazku kořene v procentech celku.",
  "settings.refLifecycleFactsStorageRootsValue":
    "Kořeny, na kterých jsou soubory subjektu, jsou-li známé.",
  "settings.refLifecycleSectionFacts":
    "— Snímek faktů; každý fakt je obyčejná hodnota a klíč chybí, pokud fakt není k dispozici nebo jej nelze zjistit",
  "settings.refLifecycleFactsMonitored": "Zda je subjekt sledován",
  "settings.refLifecycleFactsTags":
    "Uživatelsky definované štítky zděděné z vlastnícího titulu, malými písmeny, z registru štítků, který spravuje administrátor v Nastavení; vyhrazené položky scryer: jsou vyloučeny",
  "settings.refLifecycleFactsQualityProfileId":
    "Profil kvality zděděný z vlastnícího titulu",
  "settings.refLifecycleFactsAddedAt": "Kdy byl subjekt přidán do knihovny",
  "settings.refLifecycleFactsAddedByUserId":
    "Který uživatel subjekt přidal; chybí, pokud jej vytvořilo prohledávání nebo objevení",
  "settings.refLifecycleFactsAddedByUsername":
    "Jméno uživatele, který subjekt přidal",
  "settings.refLifecycleFactsRequested":
    "Zda subjekt vznikl na základě mediální žádosti",
  "settings.refLifecycleFactsRequestedByUserIds":
    "Uživatelé, kteří subjekt požadovali: zadavatel plus případní další žadatelé",
  "settings.refLifecycleFactsRequestedByUsernames": "Jména těchto žadatelů",
  "settings.refLifecycleFactsRequestedAt": "Kdy byl titul poprvé vyžádán",
  "settings.refLifecycleFactsFirstImportedAt":
    "Kdy byl pro subjekt poprvé importován soubor",
  "settings.refLifecycleFactsLastUpgradedAt":
    "Kdy subjekt naposledy obdržel upgrade. Zatím se neshromažďuje, takže je vždy neznámé.",
  "settings.refLifecycleFactsHasFile":
    "Zda má subjekt na disku alespoň jeden soubor",
  "settings.refLifecycleFactsFileCount": "Kolik souborů má subjekt na disku",
  "settings.refLifecycleFactsTotalFileSizeBytes":
    "Celková velikost souborů subjektu na disku",
  "settings.refLifecycleFactsFiles":
    "Soubory subjektu, s detailem média pro každý soubor",
  "settings.refLifecycleFactsEpisodeCount": "Kolik epizod subjekt pokrývá",
  "settings.refLifecycleFactsEpisodeFileCount":
    "Kolik z těchto epizod má soubor",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "Kolik z těchto epizod je sledováno",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "Kolik z těchto epizod není sledováno, protože je přeskakuje zásada pro výplňové epizody nebo rekapitulace",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "Pořadí epizody podle data vysílání v rámci seriálu",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "Pořadí řady podle nejnovější způsobilé stažené epizody",
  "settings.refLifecycleFactsActiveDownloads":
    "Zda má subjekt probíhající stahování. Zatím se neshromažďuje, takže je vždy neznámé.",
  "settings.refLifecycleFactsWatchedByUserIds":
    "Uživatelé, kteří subjekt shlédli. U řady nebo celého seriálu jen uživatelé, kteří shlédli každou odvysílanou epizodu v něm, včetně epizod s chybějícími soubory. Budoucí epizody jsou vyloučeny; nevyřešená data vysílání nebo neúplné signály jsou neznámé. Řada nebo seriál bez odvysílaných epizod není nikdy dokončen.",
  "settings.refLifecycleFactsLastWatchedAt":
    "Kdy byl subjekt naposledy přehrán kýmkoli",
  "settings.refLifecycleFactsWatchedByUsernames":
    "Jména uživatelů, kteří subjekt zhlédli",
  "settings.refLifecycleFactsWatchedByUsers":
    "Každý uživatel, který subjekt zhlédl, s jeho posledním přehráním a počtem přehrání",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "Zda jej přehrál alespoň jeden ze žadatelů o subjekt",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "Zda jej přehráli úplně všichni žadatelé o subjekt",
  "settings.refLifecycleFactsRequestLeaseState":
    "Souhrnný stav nároků žádostí subjektu: žádný, spící, aktivní nebo vypršelý",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "Kdy vyprší poslední živý nárok na subjekt",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "Kolik nároků žádostí stále drží subjekt",
  "settings.refLifecycleFactsListsAddedByList":
    "Zda subjekt do knihovny přidal seznam, a ne osoba",
  "settings.refLifecycleFactsListsOnEnabledList":
    "Zda subjekt stále uvádí nějaký zapnutý seznam, veřejný nebo osobní",
  "settings.refLifecycleFactsListsNames":
    "Názvy zapnutých veřejných seznamů, které subjekt stále uvádějí",
  "settings.refLifecycleFactsListsLeftAll":
    "Zda subjekt opustily úplně všechny seznamy, které jej kdy uváděly",
  "settings.refLifecycleFactsListsLeftAt":
    "Kdy subjekt opustil poslední seznam",
  "settings.refLifecycleFactsListsLastListName":
    "Veřejný seznam, který subjekt naposledy opustil",
  "settings.refLifecycleFactsListsEnabledIds":
    "Identifikátory zapnutých seznamů, veřejných nebo osobních, které subjekt stále uvádějí",
  "settings.refLifecycleFactsListsPublicCount":
    "Kolik veřejných seznamů subjekt stále uvádí",
  "settings.refLifecycleFactsListsPersonalCount":
    "Kolik osobních seznamů subjekt stále uvádí",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "Kdy subjekt poprvé uvedl seznam, který jej stále drží",
  "settings.refLifecycleFactsListsLastSeenAt":
    "Kdy subjekt naposledy uvedl seznam, který jej stále drží",
  "settings.refLifecycleFactsListsDaysOnList":
    "Celé dny od chvíle, kdy subjekt poprvé uvedl seznam, který jej stále drží",
  "settings.refLifecycleFactsListsBestRank":
    "Nejlepší (nejnižší) pořadí, které subjektu dává kterýkoli seznam, jenž jej stále drží",
  "settings.refLifecycleFactsListsOnLeave":
    "Co zapnuté seznamy držící subjekt udělají, když jej opustí",
  "settings.refLifecycleFactsListsLeftHandled":
    "Zda byla u každého odchodu ze seznamu uplatněna akce při odchodu",
  "settings.refLifecycleFactsListsMembershipStates":
    "Stavy subjektu na seznamech, které jej stále drží",
  "settings.refLifecycleFactsRequestOrigin":
    "Odkud pocházela žádost, která titul vytvořila",
  "settings.refLifecycleFactsRequestListName":
    "Veřejný seznam, který titul požadoval",
  "settings.refLifecycleObsStatus":
    "known, absent nebo unknown. absent znamená, že zdroj odpověděl a hodnota neexistuje; unknown znamená, že to Scryer nedokázal zjistit. Otestujte toto před čtením value — neznámý fakt se nikdy nepřevádí na false, 0 ani prázdný řetězec.",
  "settings.refLifecycleSectionObservations":
    "— Stejné fakty jako plné obálky, pro pravidla, která potřebují rozlišit absent od unknown nebo přečíst důvod. Čtení faktu zde vyřadí daný fakt z automatického pozdržení: přebíráte odpovědnost za trojhodnotovou odpověď.",
  "settings.refLifecycleSectionObsFiles":
    "— Jedna položka na soubor v input.observations.files.value",
  "settings.refLifecycleObsObservedAt":
    "Kdy byla hodnota zjištěna, pokud zdroj zaznamenal čas",
  "settings.refLifecycleObsReason":
    "Stabilní strojový kód vysvětlující, proč je fakt neznámý nebo proč chybějící fakt nemá hodnotu",
  "settings.refLifecycleFactsMonitoredValue": "True, pokud je subjekt sledován",
  "settings.refLifecycleFactsTagsValue":
    "Uživatelsky definované názvy štítků malými písmeny z administrátorského registru štítků; nikdy vyhrazené položky scryer:",
  "settings.refLifecycleFactsQualityProfileIdValue":
    "Identifikátor přiřazeného profilu kvality",
  "settings.refLifecycleFactsAddedAtValue":
    "Časové razítko RFC3339, kdy byl subjekt přidán",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "Identifikátor uživatele, který subjekt přidal; důvod je title_added_by_system, pokud to neudělal nikdo",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "Uživatelské jméno tohoto uživatele; unknown s důvodem user_not_found, pokud účet zanikl",
  "settings.refLifecycleFactsRequestedValue":
    "True, pokud subjekt vytvořila alespoň jedna mediální žádost; jinak potvrzené false",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "Identifikátory žadatelů, bez duplicit; prázdný seznam, pokud subjekt nebyl požadován",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "Uživatelská jména žadatelů; unknown s důvodem user_not_found, pokud některý z těchto účtů zanikl",
  "settings.refLifecycleFactsRequestedAtValue":
    "Čas RFC 3339 nejstarší žádosti, která titul vytvořila; chybí s důvodem title_not_requested, pokud ho žádná žádost nevytvořila",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "Časové razítko RFC3339 prvního importu",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "Vždy unknown s důvodem not_yet_collected: Scryer zatím upgrady nezaznamenává, takže pravidlo, které tuto hodnotu čte, je pozdrženo",
  "settings.refLifecycleFactsHasFileValue":
    "True, pokud je na disku alespoň jeden soubor",
  "settings.refLifecycleFactsFileCountValue": "Počet souborů na disku",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "Celková velikost těchto souborů v bajtech",
  "settings.refLifecycleFactsFilesValue":
    "Jedna položka na soubor; viz input.observations.files.value[] níže",
  "settings.refLifecycleFactsEpisodeCountValue": "Počet epizod v rozsahu",
  "settings.refLifecycleFactsEpisodeFileCountValue":
    "Počet z těchto epizod, které mají soubor",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "Počet z těchto epizod, které jsou sledovány",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "Počet těchto epizod ponechaných nesledovaných zásadou pro výplňové epizody nebo rekapitulace; u titulu, který není anime, vždy 0",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "Pořadí 1 má nejnovější způsobilá stažená, odvysílaná nespeciální epizoda. Při shodě dat vysílání rozhoduje číslo řady a epizody, poté stabilní ID.",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "Pořadí 1 má řada s nejnovější způsobilou staženou, odvysílanou nespeciální epizodou. Chráněné soubory stále zabírají pořadí.",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "Vždy unknown s důvodem not_yet_collected: stav stahování se zatím nenačítá, takže pravidlo, které tuto hodnotu čte, je pozdrženo",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "Identifikátory všech, kdo to přehráli, seřazené a bez duplicit; prázdný seznam znamená, že to nikdo neudělal. U řady nebo seriálu se osoba počítá až poté, co shlédne každou odvysílanou epizodu v něm, včetně chybějících souborů. Budoucí epizody jsou vyloučeny; chybějící historie epizod nebo nevyřešená data vysílání jsou neznámé. Fakty sledování jsou neznámé, když není připojen žádný mediální server (no_media_server_connection), když se připojení nikdy čistě nesynchronizovalo (signal_sync_never_succeeded), když je poslední čistá synchronizace starší než 48 hodin (signals_stale), když nikdo nemá ověřený propojený účet mediálního serveru (no_linked_participants), když propojené účty existují, ale žádná synchronizace je ještě nenačetla (participants_not_yet_swept), a když přehrání nelze přiřadit uživateli Scryer (signal_identity_missing).",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "Uživatelská jména pro watched_by_user_ids ve stejném pořadí; neznámá, kdykoli jsou neznámá tato ID, a neznámá s důvodem user_not_found, pokud některý z těchto účtů zmizel",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "Jedna položka na uživatele ve watched_by_user_ids ve stejném pořadí, sloučená přes všechny sledované mediální servery; neznámá, kdykoli je neznámé watched_by_usernames",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "Časové razítko RFC3339 posledního přehrání; chybí s důvodem never_watched, pokud to nikdo nepřehrál, a unknown s důvodem play_time_missing, pokud přehrání nemá zaznamenaný čas",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "True, pokud to přehrál alespoň jeden žadatel; známé false u řady nebo seriálu bez odvysílaných epizod; chybí s důvodem title_not_requested, pokud subjekt nikdo nepožadoval, a unknown s důvodem requester_not_linked, pokud žadatel nemá propojený účet mediálního serveru, nebo requester_not_yet_swept, pokud propojený účet žadatele ještě žádná synchronizace nenačetla",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "True, pokud to přehrál každý žadatel; známé false u řady nebo seriálu bez odvysílaných epizod; chybí s důvodem title_not_requested, pokud subjekt nikdo nepožadoval, a unknown s důvodem requester_not_linked, pokud žadatel nemá propojený účet mediálního serveru, nebo requester_not_yet_swept, pokud propojený účet žadatele ještě žádná synchronizace nenačetla",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "none, pokud pro subjekt nikdy nebyl zapsán žádný nárok žádosti, dormant, pokud nárok čeká na první import, active, dokud nárok běží, a expired, jakmile vyprší úplně každý nárok. Nárok, který byl uvolněn nebo převeden, je stažen, ne vyčerpán, takže stav expired nezpůsobí. Vypršení se měří vůči času vyhodnocení, takže nárok se jeví jako expired ve chvíli, kdy se jeho okno uzavře.",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "Časové razítko RFC3339 nejpozdějšího vypršení mezi živými nároky; chybí s důvodem no_live_lease, pokud subjekt nic nedrží",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "Počet nároků, které stále drží subjekt, včetně spících",
  "settings.refLifecycleFactsListsAddedByListValue":
    "True, pokud titul vytvořila synchronizace seznamu; unknown s důvodem list_store_unreadable, pokud nelze přečíst úložiště seznamů",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "True, dokud subjekt drží alespoň jeden zapnutý seznam",
  "settings.refLifecycleFactsListsNamesValue":
    "Pouze názvy veřejných seznamů, seřazené; osobní seznam člena se nikdy nejmenuje",
  "settings.refLifecycleFactsListsLeftAllValue":
    "True, jakmile subjekt opustily úplně všechny seznamy, které jej uváděly; false, dokud jej drží alespoň jeden nebo pokud žádný seznam nikdy neuváděl",
  "settings.refLifecycleFactsListsLeftAtValue":
    "Časové razítko RFC3339; chybí s důvodem not_left_every_list, dokud subjekt drží jakýkoli seznam",
  "settings.refLifecycleFactsListsLastListNameValue":
    "Název tohoto veřejného seznamu; chybí s důvodem no_public_list_left, pokud subjekt nikdy neopustil veřejný seznam",
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "Identifikátory seznamů, seřazené; nikdy název seznamu",
  "settings.refLifecycleFactsListsPublicCountValue":
    "Počet veřejných seznamů, zapnutých nebo pozastavených",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "Počet osobních seznamů, zapnutých nebo pozastavených",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "Časové razítko RFC3339; chybí s důvodem not_on_a_list, pokud subjekt nedrží žádný seznam",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "Časové razítko RFC3339; chybí s důvodem not_on_a_list, pokud subjekt nedrží žádný seznam",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "Celé dny do času vyhodnocení; chybí s důvodem not_on_a_list, pokud subjekt nedrží žádný seznam",
  "settings.refLifecycleFactsListsBestRankValue":
    "Číslo pořadí; chybí s důvodem no_list_rank, pokud jej žádný seznam, který subjekt drží, neřadí",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "Seřazené hodnoty z keep, log, unmonitor a tag",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "True, jakmile byl vyřízen každý odchod; chybí s důvodem no_list_left, pokud subjekt neopustil žádný seznam",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "Seřazené stavy, jako in_library, added, requested nebo held",
  "settings.refLifecycleFactsRequestOriginValue":
    "Jedno z manual, public_list nebo personal_list; chybí s důvodem title_not_requested, pokud titul nevytvořila žádná žádost",
  "settings.refLifecycleFactsRequestListNameValue":
    "Název tohoto veřejného seznamu; chybí s důvodem no_public_request_list u ručních a osobních žádostí ze seznamu, protože osobní seznam se nikdy nejmenuje",
  "settings.refLifecycleSectionFiles":
    "— Jedna položka na soubor v input.facts.files",
  "settings.refLifecycleFileSizeBytes": "Velikost souboru v bajtech",
  "settings.refLifecycleFileQuality":
    "Zjištěná kvalita souboru (například 2160P, 1080P)",
  "settings.refLifecycleFileVideoCodec":
    "Video kodek souboru (například H.265, H.264)",
  "settings.refLifecycleFileIs3d":
    "True, když mediální metadata deklarují video 3D. False znamená nezjištěno, včetně souborů dosud neanalyzovaných.",
  "settings.refLifecycleFileVideoWidth": "Šířka videa v pixelech",
  "settings.refLifecycleFileVideoHeight": "Výška videa v pixelech",
  "settings.refLifecycleFactsRuntimeMinutes":
    "Délka v minutách podle poskytovatele metadat",
  "settings.refLifecycleFactsOriginalLanguage": "Původní jazyk titulu",
  "settings.refLifecycleFactsSeriesStatus":
    "Stav seriálu podle poskytovatele metadat, například pokračuje nebo skončil",
  "settings.refLifecycleFactsFirstAired":
    "Datum první premiéry seriálu (YYYY-MM-DD)",
  "settings.refLifecycleFactsNetwork": "Stanice, která seriál vysílá",
  "settings.refLifecycleFactsStudio": "Studio, které titul natočilo",
  "settings.refLifecycleFactsCountry": "Země původu",
  "settings.refLifecycleFactsPopularity":
    "Skóre popularity od poskytovatele metadat",
  "settings.refLifecycleFactsReleaseDate": "Datum vydání filmu (RRRR-MM-DD)",
  "settings.refLifecycleFactsDaysSinceAdded": "Celé dny od přidání subjektu",
  "settings.refLifecycleFactsMaxVideoHeight":
    "Nejvyšší video stopa mezi soubory subjektu, v pixelech",
  "settings.refLifecycleFactsSeasonCount": "Počet řad seriálu bez speciálů",
  "settings.refLifecycleFactsAiredEpisodeCount":
    "Počet běžných epizod seriálu, které již byly odvysílány",
  "settings.refLifecycleFactsUnairedEpisodeCount":
    "Počet běžných epizod seriálu, které ještě nebyly odvysílány",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "Počet odvysílaných sledovaných epizod seriálu bez souboru",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "Odvysílané epizody se souborem jako procento odvysílaných epizod",
  "settings.refLifecycleFactsLatestSeasonNumber": "Číslo poslední řady seriálu",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "Datum vysílání naposledy odvysílané epizody seriálu (YYYY-MM-DD)",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "Datum vysílání příští naplánované epizody seriálu (YYYY-MM-DD)",
  "settings.refLifecycleFactsGenres": "Názvy žánrů z uložených metadat titulu",
  "settings.refLifecycleFactsRating": "Uložené souhrnné hodnocení titulu",
  "settings.refLifecycleFactsRatings":
    "Všechna externí hodnocení, ze kterých souhrn vychází",
  "settings.refLifecycleFactsPlayCountTotal":
    "Součet přehrání subjektu všemi účty na všech povolených mediálních serverech; nikoho nejmenuje",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "Uživatelé, jejichž seznamy ke zhlédnutí obsahují titul",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "Uživatelská jména uživatelů, jejichž seznamy ke zhlédnutí obsahují titul",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "Zda titul obsahuje seznam ke zhlédnutí kteréhokoli uživatele",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "Zda titul obsahuje seznam ke zhlédnutí některého z jeho žadatelů",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Kdy Scryer poprvé viděl titul na některém seznamu ke zhlédnutí",
  "settings.refLifecycleFactsWatchlistOrigins":
    "Poskytovatelé, jejichž seznamy ke zhlédnutí titul nyní obsahují",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "Uživatelé, kteří subjekt označili jako oblíbený v Jellyfinu nebo Emby",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "Uživatelská jména uživatelů, kteří subjekt označili jako oblíbený v Jellyfinu nebo Emby",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "Zda subjekt kterýkoli uživatel označil jako oblíbený v Jellyfinu nebo Emby",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "Zda subjekt některý z žadatelů titulu označil jako oblíbený v Jellyfinu nebo Emby",
  "settings.refLifecycleFactsSeasonProgress":
    "Jedna položka na každou řadu v rozsahu s tím, jak daleko se diváci dostali, bez speciálů",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "Řada nejvzdálenější epizody, kterou některý ze žadatelů titulu přehrál nebo právě přehrává",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "Číslo nejvzdálenější epizody v rámci její řady, kterou některý ze žadatelů titulu přehrál nebo právě přehrává",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "Podíl odvysílaných epizod této nejvzdálenější řady, které žadatel přehrál, od 0 do 100; neznámý, pokud má řada epizodu, u které nelze určit odvysílání",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "Řada epizody, kterou žadatel přehrál nebo přehrává naposledy",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "Číslo epizody v rámci její řady, kterou žadatel přehrál nebo přehrává naposledy",
  "settings.refLifecycleFactsWatchProgressByUser":
    "Jedna položka na propojeného uživatele, který přehrál epizodu v rozsahu, s tím, jak daleko se dostal",
  "settings.refLifecycleFileAudioCodec":
    "Zvukový kodek hlavní zvukové stopy souboru",
  "settings.refLifecycleFileAudioChannels": "Počet zvukových kanálů",
  "settings.refLifecycleFileAudioBitrateKbps": "Datový tok zvuku v kb/s",
  "settings.refLifecycleFileVideoBitrateKbps": "Datový tok videa v kb/s",
  "settings.refLifecycleFileVideoBitDepth": "Bitová hloubka videa",
  "settings.refLifecycleFileVideoHdrFormat":
    "Formát HDR videa, například HDR10 nebo Dolby Vision",
  "settings.refLifecycleSectionRatings":
    "— Jedna položka na každé externí hodnocení v input.facts.ratings",
  "settings.refLifecycleSectionObsRatings":
    "— Jedna položka na každé externí hodnocení v input.observations.ratings.value",
  "settings.refLifecycleSectionWatchedByUsers":
    "— Jedna položka na diváka v input.facts.watched_by_users",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— Jedna položka na diváka v input.observations.watched_by_users.value",
  "settings.refLifecycleWatcherUserId": "ID uživatele Scryeru.",
  "settings.refLifecycleWatcherUsername": "Uživatelské jméno uživatele Scryeru",
  "settings.refLifecycleWatcherLastPlayedAt":
    "Kdy subjekt naposledy přehrál; null, pokud některé z jeho přehrání nemá čas",
  "settings.refLifecycleWatcherPlayCount":
    "Kolikrát subjekt přehrál, sečteno přes mediální servery",
  "settings.refLifecycleSectionSeasonProgress":
    "— Jedna položka na řadu v input.facts.season_progress",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— Jedna položka na řadu v input.observations.season_progress.value",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— Jedna položka na diváka v input.facts.watch_progress_by_user",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— Jedna položka na diváka v input.observations.watch_progress_by_user.value",
  "settings.refLifecycleSeasonProgressSeasonNumber": "Číslo řady",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "Odvysílané epizody řady; null, pokud má řada epizodu, u které nelze určit odvysílání",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "Nejvyšší počet odvysílaných epizod řady, které přehrál jeden žadatel; null, pokud titul nikdo nevyžádal nebo je počet odvysílaných null",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "Nejvyšší epizoda řady, kterou jeden žadatel přehrál nebo právě přehrává, bez ohledu na datum vysílání; null, pokud žádnou",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "Odvysílané epizody řady, které přehrál kterýkoli propojený uživatel; null, pokud je počet odvysílaných null",
  "settings.refLifecycleWatchProgressUserId": "ID uživatele Scryeru.",
  "settings.refLifecycleWatchProgressUsername":
    "Uživatelské jméno uživatele Scryeru",
  "settings.refLifecycleWatchProgressIsRequester": "Zda uživatel titul vyžádal",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "Epizody v rozsahu, které uživatel přehrál, odvysílané i neodvysílané",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "Řada nejvzdálenější epizody, kterou uživatel přehrál nebo právě přehrává",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "Číslo nejvzdálenější epizody v rámci její řady, kterou uživatel přehrál nebo právě přehrává",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "Řada posledního přehrání uživatele, včetně právě přehrávané epizody; null, pokud některé z jeho přehrání nemá čas",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "Číslo epizody posledního přehrání uživatele, včetně právě přehrávané epizody; null, pokud některé z jeho přehrání nemá čas",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "Kdy uživatel naposledy přehrál epizodu v rozsahu, nebo byl naposledy viděn při jejím přehrávání; null, pokud některé z jeho přehrání nemá čas",
  "settings.refLifecycleRatingSource": "Zdroj hodnocení",
  "settings.refLifecycleRatingValue":
    "Hodnocení na vlastní stupnici zdroje, pokud ji zdroj uvádí",
  "settings.refLifecycleRatingNormalized":
    "Hodnocení na společné stupnici Scryeru, srovnatelné mezi zdroji",
  "settings.refLifecycleRatingVotes":
    "Počet hlasů za hodnocením, pokud jej zdroj uvádí",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "Délka v minutách; chybí, pokud poskytovatel metadat hodnotu neuvedl",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "Původní jazyk; chybí, pokud poskytovatel metadat hodnotu neuvedl",
  "settings.refLifecycleFactsSeriesStatusValue":
    "Stav seriálu tak, jak jej uvedl poskytovatel; chybí u filmu nebo pokud poskytovatel hodnotu neuvedl",
  "settings.refLifecycleFactsFirstAiredValue":
    "Datum první premiéry (YYYY-MM-DD), datum, nikoli časové razítko; chybí u filmu nebo pokud poskytovatel hodnotu neuvedl",
  "settings.refLifecycleFactsNetworkValue":
    "Název stanice; chybí, pokud poskytovatel hodnotu neuvedl",
  "settings.refLifecycleFactsStudioValue":
    "Název studia; chybí, pokud poskytovatel hodnotu neuvedl",
  "settings.refLifecycleFactsCountryValue":
    "Země původu; chybí, pokud poskytovatel hodnotu neuvedl",
  "settings.refLifecycleFactsPopularityValue":
    "Skóre popularity; chybí, pokud poskytovatel hodnotu neuvedl",
  "settings.refLifecycleFactsReleaseDateValue":
    "Datum vydání (RRRR-MM-DD): nejdřívější datum vydání filmu, které Scryer zná, jakéhokoli druhu a z jakéhokoli trhu. Chybí u seriálu nebo když načtená data vydání žádné neobsahují; neznámé s důvodem not_yet_collected, dokud film nemá datum a jeho data vydání nebyla načtena",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "Celé dny od přidání subjektu, počítané podle hodin vyhodnocení",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "Výška nejvyšší video stopy mezi soubory v pixelech; chybí, pokud ji žádný soubor neuvádí. Neznámé s důvodem not_yet_collected, dokud každý soubor titulu nemá dokončenou kontrolu, včetně souborů, jejichž kontrola selhala nebo vyžaduje posouzení",
  "settings.refLifecycleFactsSeasonCountValue":
    "Série v celém seznamu epizod pořadu bez speciálů, bez ohledu na subjekt; u filmů chybí, neznámé s důvodem episode_store_unreadable, když nešlo načíst úložiště epizod, a s důvodem episode_list_empty, když pořad zatím nemá uloženou žádnou běžnou epizodu",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "Běžné epizody s datem vysílání v den vyhodnocení nebo dříve; epizoda bez data vysílání se počítá jako neodvysílaná. U filmů chybí, neznámé s důvodem episode_store_unreadable, když nešlo načíst úložiště epizod, a s důvodem episode_list_empty, když pořad zatím nemá uloženou žádnou běžnou epizodu",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "Běžné epizody bez data vysílání nebo s datem po dni vyhodnocení; u filmů chybí, neznámé s důvodem episode_store_unreadable, když nešlo načíst úložiště epizod, a s důvodem episode_list_empty, když pořad zatím nemá uloženou žádnou běžnou epizodu",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "Běžné epizody, které byly odvysílány, jsou sledované a nemají soubor; u filmů chybí, neznámé s důvodem episode_store_unreadable, když nešlo načíst úložiště epizod, a s důvodem episode_list_empty, když pořad zatím nemá uloženou žádnou běžnou epizodu",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "Procento odvysílaných epizod, které mají soubor; chybí s důvodem no_aired_episode, když nic nebylo odvysíláno, neznámé s důvodem episode_store_unreadable, když nešlo načíst úložiště epizod, a s důvodem episode_list_empty, když pořad zatím nemá uloženou žádnou běžnou epizodu",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "Nejvyšší číslo běžné série; chybí u filmů nebo pořadu bez sérií, neznámé s důvodem episode_store_unreadable, když nešlo načíst úložiště epizod, a s důvodem episode_list_empty, když pořad zatím nemá uloženou žádnou běžnou epizodu",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "Datum vysílání (YYYY-MM-DD) naposledy odvysílané běžné epizody; chybí s důvodem no_aired_episode, když nic nebylo odvysíláno, neznámé s důvodem episode_store_unreadable, když nešlo načíst úložiště epizod, a s důvodem episode_list_empty, když pořad zatím nemá uloženou žádnou běžnou epizodu",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "Nejbližší datum vysílání (YYYY-MM-DD) po dni vyhodnocení; chybí s důvodem no_scheduled_episode, když nic není naplánováno, neznámé s důvodem episode_store_unreadable, když nešlo načíst úložiště epizod, a s důvodem episode_list_empty, když pořad zatím nemá uloženou žádnou běžnou epizodu",
  "settings.refLifecycleFactsGenresValue":
    "Názvy žánrů; unknown s důvodem metadata_unreadable, pokud nelze přečíst uložená metadata",
  "settings.refLifecycleFactsRatingValue":
    "Souhrnné hodnocení; chybí, pokud titul žádný zdroj nehodnotil, unknown s důvodem metadata_unreadable, pokud nelze přečíst úložiště hodnocení",
  "settings.refLifecycleFactsRatingsValue":
    "Jedna položka na každé externí hodnocení; unknown s důvodem metadata_unreadable, pokud nelze přečíst úložiště hodnocení",
  "settings.refLifecycleFactsAgeRating":
    "Minimální věk z uložených věkových hodnocení titulu",
  "settings.refLifecycleFactsCertifications":
    "Každé hodnocení z uložených věkových hodnocení titulu; viz input.facts.certifications[] níže",
  "settings.refLifecycleFactsCertificationLabel":
    "Označení hodnocení v USA (například G, PG, PG-13, R)",
  "settings.refLifecycleFactsCertificationRank":
    "Toto označení jako číslo, od nejnižšího, aby pravidla mohla porovnávat místo vyjmenovávání označení",
  "settings.refLifecycleFactsAwardCount":
    "Kolik ocenění titul získal, podle uložených metadat",
  "settings.refLifecycleFactsAwards":
    "Každé ocenění, které titul získal; viz input.facts.awards[] níže",
  "settings.refLifecycleFactsAgeRatingValue":
    "Minimální věk podle uložených věkových hodnocení, s přednostním hodnocením z USA; chybí s důvodem no_age_rating, pokud ho žádné neuvádí, neznámý s důvodem metadata_not_stored, dokud metadata titulu nebyla uložena od chvíle, kdy je Scryer začal uchovávat, nebo znovu po opětovném spárování, a s důvodem metadata_unreadable, pokud úložiště nebylo možné přečíst",
  "settings.refLifecycleFactsCertificationsValue":
    "Jedna položka na hodnocení; chybí s důvodem no_certifications, pokud žádná nejsou, neznámé s důvodem metadata_not_stored, dokud metadata titulu nebyla uložena od chvíle, kdy je Scryer začal uchovávat, nebo znovu po opětovném spárování, a s důvodem metadata_unreadable, pokud úložiště nebylo možné přečíst",
  "settings.refLifecycleFactsCertificationLabelValue":
    "Označení hodnocení v USA; chybí s důvodem no_us_certification, pokud žádné není, neznámé s důvodem metadata_not_stored, dokud metadata titulu nebyla uložena od chvíle, kdy je Scryer začal uchovávat, nebo znovu po opětovném spárování, a s důvodem metadata_unreadable, pokud úložiště nebylo možné přečíst",
  "settings.refLifecycleFactsCertificationRankValue":
    "Toto označení jako číslo, od nejnižšího; chybí s důvodem no_us_certification, pokud neexistuje označení z USA, a unrankable_certification, pokud ho Scryer neřadí, neznámé s důvodem metadata_not_stored, dokud metadata titulu nebyla uložena od chvíle, kdy je Scryer začal uchovávat, nebo znovu po opětovném spárování, a s důvodem metadata_unreadable, pokud úložiště nebylo možné přečíst",
  "settings.refLifecycleFactsAwardCountValue":
    "Počet získaných ocenění; známá nula, pokud žádné nezískal, neznámý s důvodem metadata_not_stored, dokud metadata titulu nebyla uložena od chvíle, kdy je Scryer začal uchovávat, nebo znovu po opětovném spárování, a s důvodem metadata_unreadable, pokud úložiště nebylo možné přečíst",
  "settings.refLifecycleFactsAwardsValue":
    "Jedna položka na získané ocenění; známý prázdný seznam, pokud žádné nezískal, neznámé s důvodem metadata_not_stored, dokud metadata titulu nebyla uložena od chvíle, kdy je Scryer začal uchovávat, nebo znovu po opětovném spárování, a s důvodem metadata_unreadable, pokud úložiště nebylo možné přečíst",
  "settings.refLifecycleSectionCertifications":
    "— Jedna položka na hodnocení v input.facts.certifications",
  "settings.refLifecycleSectionObsCertifications":
    "— Jedna položka na hodnocení v input.observations.certifications.value",
  "settings.refLifecycleSectionAwards":
    "— Jedna položka na získané ocenění v input.facts.awards",
  "settings.refLifecycleSectionObsAwards":
    "— Jedna položka na získané ocenění v input.observations.awards.value",
  "settings.refLifecycleCertCountry": "Země, ve které bylo hodnocení vydáno",
  "settings.refLifecycleCertValue": "Samotné hodnocení (například PG-13)",
  "settings.refLifecycleCertSource": "Odkud hodnocení pochází",
  "settings.refLifecycleAwardName": "Název ocenění",
  "settings.refLifecycleAwardId":
    "ID ocenění ve Wikidatech (například Q102427)",
  "settings.refLifecycleAwardYear": "Rok získání ocenění, pokud je znám",
  "settings.refLifecycleAwardRecipient":
    "Kdo ho získal: samotný titul, nebo osoba, která ho za titul získala",
  "settings.refLifecycleAwardRecipientId": "ID příjemce ve Wikidatech",
  "settings.refLifecycleAwardGivenTo":
    "work, pokud ho získal titul, person, pokud ho za titul získala osoba",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "Součet přehrání všemi účty na všech povolených mediálních serverech, ať jsou propojeny s uživatelem Scryeru, nebo ne. Unknown s důvodem audience_not_read, dokud nejsou nedávno přečteny všechny účty, a s obvyklými důvody, kdykoli jsou fakta o sledování neznámá.",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "ID uživatelů, jejichž seznamy ke zhlédnutí titul obsahují. Seznamem ke zhlédnutí je vlastní zapnutý a přihlášený watchlist uživatele na Plexu, Traktu, TMDb nebo MDBList, seznam plan-to-watch na Simkl nebo MyAnimeList, nebo seznam planning na AniList. Neznámé s důvodem watchlist_not_synced, dokud se některý seznam nikdy nesynchronizoval, naposledy selhal, je vypnutý, nemá se synchronizovat nebo ztratil svůj účet, a s důvodem watchlist_stale, dokud se některý nedávno nesynchronizoval.",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "Uživatelská jména uživatelů, jejichž seznamy ke zhlédnutí obsahují titul; unknown s důvodem user_not_found, pokud některý z nich již neexistuje, a s důvodem watchlist_not_synced nebo watchlist_stale, dokud se některý seznam nedávno nesynchronizoval",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "True, pokud titul obsahuje seznam ke zhlédnutí kteréhokoli uživatele; unknown s důvodem watchlist_not_synced nebo watchlist_stale, dokud se některý seznam nedávno nesynchronizoval",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "True, pokud titul obsahuje seznam ke zhlédnutí některého žadatele; chybí s důvodem title_not_requested, pokud o něj nikdo nepožádal, unknown s důvodem watchlist_not_synced nebo watchlist_stale, dokud se některý seznam nedávno nesynchronizoval",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "Časové razítko RFC3339, kdy Scryer poprvé viděl titul na některém seznamu ke zhlédnutí; chybí s důvodem not_on_a_watchlist, pokud jej žádný seznam neobsahuje, unknown s důvodem watchlist_not_synced nebo watchlist_stale, dokud se některý seznam nedávno nesynchronizoval",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "Poskytovatelé, jejichž seznamy ke zhlédnutí titul nyní obsahují; unknown s důvodem watchlist_not_synced nebo watchlist_stale, dokud se některý seznam nedávno nesynchronizoval",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "ID uživatelů, kteří subjekt označili jako oblíbený na zapnutém serveru Jellyfin nebo Emby. Titul počítá každé své oblíbení; oblíbení seriálu nebo série platí pro všechny série a epizody seriálu; oblíbení epizody platí pro tuto epizodu, její sérii a seriál. Scryer neumí číst oblíbené z Plexu: neznámé s důvodem favorites_unsupported, když jsou všechny zapnuté servery Plex, a s důvodem favorite_member_unobservable, dokud je propojený uživatel vidět jen přes Plex. Neznámé s důvodem favorites_member_not_read, dokud oblíbené propojeného uživatele nebyly nedávno načteny celé, a s důvodem favorites_unreadable, když nešlo načíst uložená oblíbení. Po aktualizaci zůstávají fakty oblíbených neznámé, dokud první synchronizace oblíbené nenačte.",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "Uživatelská jména uživatelů, kteří subjekt označili jako oblíbený, počítáno jako u favorited_by_user_ids; neznámé s důvodem user_not_found, když některý z nich už neexistuje, a ze stejných důvodů jako favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "Pravda, když subjekt pokrývá oblíbení načtené z Jellyfinu nebo Emby, počítáno jako u favorited_by_user_ids, ať je účet propojen s uživatelem Scryeru, nebo ne. Nepravda, když byla oblíbená každého účtu na každém zapnutém serveru Jellyfin a Emby nedávno načtena celá a žádné subjekt nepokrývá. Neznámé s důvodem audience_favorites_not_read, dokud některý účet na takovém serveru nemá nedávné úplné načtení, s důvodem audience_favorites_unsupported, dokud je zapnutý server Plex, protože účty Plexu mohou mít oblíbené, které Scryer nepřečte, a s důvodem favorites_unsupported, favorite_member_unobservable nebo favorites_unreadable jako u favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "Pravda, když subjekt označil jako oblíbený některý žadatel, počítáno jako u favorited_by_user_ids; chybí s důvodem title_not_requested, když titul nikdo nevyžádal, neznámé s důvodem requester_not_linked, když žadatel nemá propojený účet mediálního serveru, s důvodem favorites_member_not_read, když oblíbené žadatele nebyly nedávno načteny celé, a s důvodem favorites_unsupported, favorite_member_unobservable nebo favorites_unreadable jako u favorited_by_user_ids.",
  "settings.refLifecycleFactsSeasonProgressValue":
    "Jedna položka na každou řadu v rozsahu, podle čísla řady. Přehraná epizoda se započítá do toho, jak daleko se divák dostal, bez ohledu na datum vysílání; řada s epizodou, u které nelze určit odvysílání, má počty odvysílaných a zhlédnutých null. Údaje žadatele jsou údaje nejlepšího jednotlivého žadatele a null, pokud titul nikdo nevyžádal. Neznámé s důvodem requester_not_linked nebo requester_not_yet_swept, pokud žadatele nelze sledovat. Neznámé, dokud jsou signály sledování neúplné nebo zastaralé, nebo dokud přehraná položka nemá propojeného uživatele; u filmu chybí s důvodem not_a_series.",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "Nejvyšší řada a epizoda, kterou některý žadatel přehrál nebo právě přehrává; opětovné zhlédnutí dřívější epizody ji nikdy nesníží. Chybí s důvodem title_not_requested, pokud titul nikdo nevyžádal, a s důvodem never_watched, pokud žádný žadatel nepřehrál ani nepřehrává epizodu v rozsahu; neznámé s důvodem requester_not_linked nebo requester_not_yet_swept, pokud žadatele nelze sledovat. Neznámé, dokud jsou signály sledování neúplné nebo zastaralé, nebo dokud přehraná položka nemá propojeného uživatele; u filmu chybí s důvodem not_a_series.",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "Číslo nejvzdálenější epizody z requester_furthest_season_number, v rámci její řady. Chybí s důvodem title_not_requested, pokud titul nikdo nevyžádal, a s důvodem never_watched, pokud žádný žadatel nepřehrál ani nepřehrává epizodu v rozsahu; neznámé s důvodem requester_not_linked nebo requester_not_yet_swept, pokud žadatele nelze sledovat. Neznámé, dokud jsou signály sledování neúplné nebo zastaralé, nebo dokud přehraná položka nemá propojeného uživatele; u filmu chybí s důvodem not_a_series.",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "Odvysílané epizody nejvzdálenější řady, které tamní žadatel přehrál, jako procento odvysílaných epizod řady. Právě přehrávaná epizoda posune nejvzdálenější řadu, ale za přehranou se počítá až poté, co průchod přehrání zaznamená. Neznámé s důvodem episode_air_date_unresolved, pokud má tato řada epizodu, u které nelze určit odvysílání. Chybí s důvodem title_not_requested, pokud titul nikdo nevyžádal, a s důvodem never_watched, pokud žádný žadatel nepřehrál ani nepřehrává epizodu v rozsahu; neznámé s důvodem requester_not_linked nebo requester_not_yet_swept, pokud žadatele nelze sledovat. Neznámé, dokud jsou signály sledování neúplné nebo zastaralé, nebo dokud přehraná položka nemá propojeného uživatele; u filmu chybí s důvodem not_a_series.",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "Řada posledního přehrání žadatele, včetně právě přehrávané epizody. Neznámé s důvodem episode_play_time_missing, pokud některé z jeho přehrání nemá čas. Chybí s důvodem title_not_requested, pokud titul nikdo nevyžádal, a s důvodem never_watched, pokud žádný žadatel nepřehrál ani nepřehrává epizodu v rozsahu; neznámé s důvodem requester_not_linked nebo requester_not_yet_swept, pokud žadatele nelze sledovat. Neznámé, dokud jsou signály sledování neúplné nebo zastaralé, nebo dokud přehraná položka nemá propojeného uživatele; u filmu chybí s důvodem not_a_series.",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "Číslo epizody posledního přehrání žadatele, včetně právě přehrávané epizody, v rámci její řady. Neznámé s důvodem episode_play_time_missing, pokud některé z jeho přehrání nemá čas. Chybí s důvodem title_not_requested, pokud titul nikdo nevyžádal, a s důvodem never_watched, pokud žádný žadatel nepřehrál ani nepřehrává epizodu v rozsahu; neznámé s důvodem requester_not_linked nebo requester_not_yet_swept, pokud žadatele nelze sledovat. Neznámé, dokud jsou signály sledování neúplné nebo zastaralé, nebo dokud přehraná položka nemá propojeného uživatele; u filmu chybí s důvodem not_a_series.",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "Jedna položka na propojeného uživatele, který přehrál epizodu v rozsahu, podle ID uživatele. Neznámé s důvodem user_not_found, pokud některý z nich už neexistuje. Neznámé, dokud jsou signály sledování neúplné nebo zastaralé, nebo dokud přehraná položka nemá propojeného uživatele; u filmu chybí s důvodem not_a_series.",
  "settings.refLifecycleFileAudioLanguages": "Jazyky zvuku přítomné v souboru",
  "settings.refLifecycleFileSubtitleLanguages":
    "Jazyky titulků přítomné v souboru",
  "settings.refLifecycleFileAddedAt":
    "Časové razítko RFC3339, kdy byl soubor přidán",
  "settings.refLifecycleFactsSeriesMovies":
    "Filmy propojené do časové osy tohoto seriálu, každý s vlastními štítky. Přítomno pouze u seriálů: u subjektu film klíč zcela chybí, u seriálu bez propojených filmů je prázdné, ale známé. add_tags a remove_tags tyto nikdy nezapisují: působí na titul subjektu.",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "Jedna položka na propojený film; viz input.observations.series_movies.value[] níže",
  "settings.refLifecycleSectionSeriesMovies":
    "— Jedna položka na propojený film v input.facts.series_movies",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— Jedna položka na propojený film v input.observations.series_movies.value",
  "settings.refLifecycleSeriesMovieLinkId":
    "Identifikátor propojení seriál–film",
  "settings.refLifecycleSeriesMovieName": "Název propojeného filmu",
  "settings.refLifecycleSeriesMovieYear":
    "Rok vydání propojeného filmu, je-li známý",
  "settings.refLifecycleSeriesMovieMonitored":
    "Zda je pro tento propojený film zapnuto získávání",
  "settings.refLifecycleSeriesMovieHasFile":
    "Zda má tento propojený film soubor na disku",
  "settings.refLifecycleSeriesMovieTags":
    "Uživatelsky definované štítky tohoto propojeného filmu ze stejného registru jako štítky titulů. Propojený film nese vlastní štítky; nededí je od seriálu.",
  "settings.ruleBuilderModeLabel": "Editor",
  "settings.ruleBuilderModeSimple": "Jednoduchý",
  "settings.ruleBuilderUnavailable":
    "Kód tohoto pravidla byl upraven ručně nebo nevznikl v jednoduchém editoru, takže jej lze upravovat jen jako Rego.",
  "settings.ruleBuilderEditAsRego": "Upravit jako Rego",
  "settings.ruleBuilderEditAsRegoTitle": "Upravit toto pravidlo jako Rego?",
  "settings.ruleBuilderEditAsRegoIntro":
    "Jakmile kód upravíte, pravidlo musí zůstat pokročilé a už ho nebude možné otevřít v jednoduchém režimu, ani po uložení.",
  "settings.ruleBuilderIncomplete":
    "Některé volby nejsou dokončené. Opravte položky označené v editoru pravidla a pak uložte.",
  "settings.ruleBuilderConditions": "Podmínky",
  "settings.ruleBuilderJoinAll": "Platí všechny podmínky",
  "settings.ruleBuilderJoinAny": "Platí kterákoli podmínka",
  "settings.ruleBuilderAddCondition": "Přidat podmínku",
  "settings.ruleBuilderActionSubject": "Působí na",
  "settings.ruleBuilderAction": "Akce",
  "settings.ruleBuilderActionPlaceholder": "Vyberte akci",
  "settings.ruleBuilderActionConditions": "Jen když",
  "settings.ruleBuilderActionConditionsHelp":
    "Tato akce proběhne, jen když platí i tyto podmínky, navíc k podmínkám pravidla. Ostatních akcí se to netýká.",
  "settings.ruleBuilderAddActionCondition": "Přidat podmínku jen pro tuto akci",
  "settings.ruleBuilderAddAction": "Přidat akci",
  "settings.ruleBuilderProblemActionRequired": "Vyberte akci.",
  "settings.ruleBuilderFact": "Údaj",
  "settings.ruleBuilderFactPlaceholder": "Vyberte údaj",
  "settings.ruleBuilderOperator": "Porovnání",
  "settings.ruleBuilderValue": "Hodnota",
  "settings.ruleBuilderDays": "Dny",
  "settings.lifecycleBuilderActionsHelp":
    "Akce proběhnou v uvedeném pořadí. Akce, které nelze kombinovat, se po výběru konfliktní akce zakážou.",
  "settings.ruleBuilderOutputConflict": "Nelze kombinovat s: {{outputs}}.",
  "settings.ruleBuilderQualityProfilePlaceholder": "Vyberte profil kvality",
  "settings.ruleBuilderUserPlaceholder": "Vyberte uživatele",
  "settings.ruleBuilderListPlaceholder": "Vyberte seznam",
  "settings.lifecycleBuilderLibraryPlaceholder": "Vyberte knihovnu",
  "settings.lifecycleBuilderRootPlaceholder": "Vyberte kořenovou složku",
  "settings.ruleBuilderTagsPlaceholder": "Vyberte štítky",
  "settings.ruleBuilderNoTags": "Zatím nejsou vytvořeny žádné štítky.",
  "settings.ruleBuilderActionChoice": "Možnost",
  "settings.ruleBuilderActionChoicePlaceholder": "Vyberte možnost",
  "settings.ruleBuilderProblemActionChoiceRequired":
    "Vyberte možnost pro tuto akci.",
  "settings.ruleBuilderTranscodeProfilePlaceholder":
    "Vyberte profil překódování",
  "settings.ruleBuilderNoTranscodeProfiles":
    "Zatím nejsou vytvořeny žádné profily překódování.",
  "settings.lifecycleSequenceStepTranscodeKeep":
    "Překódovat a ponechat původní",
  "settings.lifecycleSequenceStepTranscodeReplace":
    "Překódovat a nahradit původní",
  "settings.lifecycleExecutionReason.transcodeProfileUnresolved":
    "Pozdrženo: žádný profil překódování nemá název, který toto pravidlo uvádí.",
  "settings.lifecycleExecutionReason.transcodeRefused":
    "Pozdrženo: soubor nebylo možné zařadit k překódování. Soubory zůstávají beze změny a krok se zopakuje.",
  "error.reason.LIFECYCLE_TRANSCODE_PROFILE_NOT_FOUND":
    "Žádný profil překódování nemá název, který toto pravidlo uvádí.",
  "settings.refLifecycleFileTranscoded":
    "Pravda, pokud tento soubor vytvořilo překódování ve Scryeru",
  "settings.refLifecycleFileTranscodeProfile":
    "Název profilu překódování, který tento soubor vytvořil; chybí, pokud soubor nebyl překódován",
  "settings.refLifecycleFileSource":
    "Údaje o souboru, ze kterého byl tento vytvořen; u souboru, který nebyl překódován, jde o soubor samotný",
  "settings.refLifecycleSectionFileSource":
    "— Zdroj každého souboru v input.facts.files",
  "settings.refLifecycleSectionObsFileSource":
    "— Zdroj každého souboru v input.observations.files.value",
  "settings.ruleBuilderOpIsTrue": "je pravda",
  "settings.ruleBuilderOpIsFalse": "není pravda",
  "settings.ruleBuilderOpEquals": "se rovná",
  "settings.ruleBuilderOpNotEquals": "se nerovná",
  "settings.ruleBuilderOpGreaterThan": "je větší než",
  "settings.ruleBuilderOpGreaterOrEqual": "je alespoň",
  "settings.ruleBuilderOpLessThan": "je menší než",
  "settings.ruleBuilderOpLessOrEqual": "je nejvýše",
  "settings.ruleBuilderOpContains": "obsahuje",
  "settings.ruleBuilderOpNotContains": "neobsahuje",
  "settings.ruleBuilderOpIsEmpty": "je prázdné",
  "settings.ruleBuilderOpIsNotEmpty": "není prázdné",
  "settings.ruleBuilderOpMoreThanDaysAgo": "je před více než N dny",
  "settings.ruleBuilderOpLessThanDaysAgo": "je před méně než N dny",
  "settings.ruleBuilderOpHasValue": "má hodnotu",
  "settings.ruleBuilderOpHasNoValue": "nemá hodnotu",
  "settings.ruleBuilderProblemNoConditions": "Přidejte alespoň jednu podmínku.",
  "settings.ruleBuilderOpIsOneOf": "je jedno z",
  "settings.ruleBuilderOpIsNotOneOf": "není žádné z",
  "settings.ruleBuilderOpContainsAny": "obsahuje některé z",
  "settings.ruleBuilderOpContainsNone": "neobsahuje žádné z",
  "settings.ruleBuilderValues": "Hodnoty",
  "settings.ruleBuilderValuesPerLine": "Jedna hodnota na řádek",
  "settings.ruleBuilderProblemNoOutputs": "Vyberte alespoň jeden výsledek.",
  "settings.ruleBuilderProblemFactRequired": "Vyberte údaj.",
  "settings.ruleBuilderProblemFactUnknown":
    "Tento údaj není pro toto pravidlo dostupný.",
  "settings.ruleBuilderProblemOperatorInvalid":
    "Vyberte porovnání pro tento údaj.",
  "settings.ruleBuilderProblemValueRequired": "Zadejte hodnotu.",
  "settings.ruleBuilderProblemValueNotNumber": "Zadejte číslo.",
  "settings.ruleBuilderProblemValueNotDays":
    "Zadejte celý počet dní, nejvýše 100000.",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "Tato hodnota obsahuje znaky, které pravidlo nemůže obsahovat.",
  "settings.ruleBuilderProblemValueDuplicate":
    "Každou položku lze uvést jen jednou.",
  "settings.ruleBuilderProblemOutputNotInScope":
    "Tato volba není pro toto pravidlo dostupná.",
  "settings.ruleBuilderProblemOutputsConflict":
    "Tuto volbu nelze kombinovat s jinou vybranou volbou.",
  "settings.ruleBuilderProblemOutputRequired":
    "Vyberte jednu z možností: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotWhole": "Zadejte celé číslo.",
  "settings.ruleBuilderProblemValueOutOfRange":
    "Toto číslo je mimo povolený rozsah.",
  "settings.ruleBuilderProblemValueNotOffered":
    "Vyberte jednu z nabízených hodnot.",
  "settings.ruleBuilderProblemValueInvalid":
    "Tato hodnota obsahuje znaky, které zde nejsou povoleny.",
  "settings.ruleBuilderProblemValueTooLong": "Tato hodnota je příliš dlouhá.",
  "settings.ruleBuilderProblemValueTooMany":
    "Tento seznam má příliš mnoho položek.",
  "settings.ruleBuilderProblemOutputUnknown":
    "Pravidlo obsahuje volbu, kterou tato verze nezná.",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "Tato volba vyžaduje také: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "Už se nenabízí: {{values}}. Pravidlo si hodnotu ponechá, dokud nevyberete jinou.",
  "settings.ruleBuilderSchemaLoading":
    "Načítá se jednoduchý editor. Editor Rego mezitím funguje.",
  "settings.ruleBuilderSchemaFailed":
    "Jednoduchý editor se nepodařilo načíst. Upravte pravidlo v Rego, nebo stránku otevřete znovu.",
  "settings.scoringBuilderOutputs": "Skóre",
  "settings.scoringBuilderOutputsHelp":
    "Vyberte jednu možnost: přičíst body ke skóre vydání, nebo vydání zablokovat. Kód pojmenovává položku skóre v záznamech rozhodnutí.",
  "settings.scoringBuilderAdjustScore": "Upravit skóre",
  "settings.scoringBuilderBlock": "Zablokovat vydání",
  "settings.scoringBuilderCode": "Kód",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "Body",
  "settings.requestBuilderOutputs": "Rozhodnutí a změny",
  "settings.requestBuilderOutputsHelp":
    "Vyberte nejvýše jeden hlas: schválit, zamítnout, nebo ponechat k posouzení. Pravidlo může také změnit, co schválení zapíše, přidat štítky nebo odeslat oznámení, s hlasem i bez něj. Kódy důvodů lze přidat ke kterékoli z těchto možností.",
  "settings.requestBuilderMonitorPlaceholder": "Vyberte sledování",
  "settings.requestBuilderLanguagesPlaceholder": "Vyberte jazyky",
  "settings.requestDeclaredActionsTitle": "Co toto pravidlo umí",
  "settings.requestDeclaredActionsNone": "Nic není deklarováno",
  "settings.requestRuleWarningsTitle": "Upozornění",
  "settings.requestRuleWarningLocation": "Řádek {{line}}, sloupec {{column}}:",
  "settings.requestBuilderOriginManual": "Zadáno ručně",
  "settings.requestBuilderOriginPublicList": "Z veřejného seznamu",
  "settings.requestBuilderOriginPersonalList": "Z osobního seznamu",
  "settings.lifecycleDeclaredActionsNone": "Žádné akce",
  "settings.lifecycleDecidedActionsNone": "Žádné akce",
  "settings.lifecycleRuleWarningsTitle": "Upozornění",
  "settings.lifecycleRuleWarningLocation":
    "Řádek {{line}}, sloupec {{column}}:",
  "settings.refLifecycleOutputFlagHeads":
    "Akce bez hodnoty jsou logické hodnoty: definujte je pomocí if a akce se použije, když tělo platí. Pro titul: unmonitor, monitor, search, fetch_subtitles, delete_files a delete_title. Pro jednu řadu seriálu: monitor_season, unmonitor_season, delete_season_files a fetch_season_subtitles. Pro jednu epizodu: monitor_episode, unmonitor_episode, delete_episode_files a fetch_episode_subtitles.",
  "settings.refLifecycleOutputValueHeads":
    "Akce s hodnotou přiřazují literál pomocí :=. set_quality_profile, move_to_library, move_to_root, notify, notify_season a notify_episode přijímají řetězec; add_tags a remove_tags přijímají seznam řetězců. Řetězec else může vybírat mezi literály; vypočtená hodnota je odmítnuta.",
  "settings.refLifecycleOutputHelpers":
    "Jakýkoli jiný název pravidla je váš vlastní pomocník. Projeví se jen tehdy, když ho použije akce, unknown nebo reasons.",
  "settings.refLifecycleActionsTitle": "Akce",
  "settings.refLifecycleActionsOrder":
    "Scryer použije akce subjektu v tomto pořadí bez ohledu na pořadí ve zdroji: {{order}}.",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp) vrací počet celých dní mezi časovým razítkem RFC3339 a časem vyhodnocení, takže days_since(input.facts.added_at) > 180 znamená přidáno před více než 180 dny.",
  "settings.refLifecycleActionsNotify":
    "notify odešle zprávu jednou, poté co ostatní akce pravidla skutečně něco změnily, nebo hned, pokud je notify jedinou akcí pravidla. Pokud už každá akce byla provedena, nic se neodešle. Náhledy a zkušební běhy ji nikdy neodešlou.",
  "settings.refLifecycleActionsConflicts":
    "Protichůdné akce se podrží s důvodem, místo aby se použila kterákoli z nich. Platí to pro jeden subjekt, například monitor spolu s unmonitor nebo tentýž štítek přidaný i odebraný, a také pro titul proti jeho sezónám či epizodám a pro sezónu proti jejím epizodám, například když se seriál monitoruje a zároveň se mažou soubory jedné z jeho sezón.",
  "settings.refLifecycleTagActionsTitle": "Akce se štítky",
  "settings.refLifecycleTagActionsNote":
    "add_tags a remove_tags zapisují uživatelské štítky na odpovídající titul. Každý název musí existovat v registru štítků, který spravuje administrátor v Nastavení, a štítky se ukládají malými písmeny — pravidlo odkazující na štítek, který byl mezitím smazán, se pozdrží s tag_not_defined místo zápisu.",
  "settings.refLifecycleTagOscillationNote":
    "Dvě pravidla, která zapisují opačnou úpravu stejného štítku na stejný titul, pozdrží oba kandidáty s tag_patch_conflict místo toho, aby vyhrálo to, které běželo naposled. Pravidlo, které štítek přidá, a jiné, které jej v pozdějším běhu odebere, takto zachyceno není: jde o chybu v návrhu, která štítek navždy přepíná tam a zpět, takže rozsahy obou pravidel nastavte tak, aby se nemohly shodovat zároveň.",
  "settings.lifecycleTemplateGallery": "Úvodní šablony",
  "settings.lifecycleTemplateApply": "Použít šablonu",
  "settings.lifecycleTemplateFacetMovie": "Filmy",
  "settings.lifecycleTemplateFacetShow": "Seriály",
  "settings.lifecycleTemplateGraceBadge": "{{count}}denní ochranná doba",
  "settings.lifecycleTemplateNoGraceBadge": "Bez ochranné doby",
  "settings.lifecycleTemplateNeedsProfileBadge": "Pojmenujte cílový profil",
  "settings.lifecycleTemplateDeadWantedTitle": "Mrtvé požadované položky",
  "settings.lifecycleTemplateDeadWantedDescription":
    "Tituly, které stále sledujete, ale žádný soubor pro ně nikdy nedorazil. Fakty jsou obyčejné hodnoty, takže titul, jehož stav sledování nebo souboru Scryer nevidí, se pozdrží místo shody. Po 30denní ochranné době se rozsah přestane sledovat a cokoli už je na disku, zůstane beze změny.",
  "settings.lifecycleTemplateLibraryAgingTitle": "Stárnutí knihovny",
  "settings.lifecycleTemplateLibraryAgingDescription":
    "Pozor: tato šablona maže titul a jeho soubory. Cokoli má soubor, zestárne a bude odstraněno, pokud nenese štítek „keep“. Nejprve proběhne 180denní ochranná doba a přepínače instance i vlastní zapnutí tohoto pravidla se stále musí shodnout, než se cokoli odstraní.",
  "settings.lifecycleTemplateAddedLongAgoTitle":
    "Přidáno před více než 180 dny",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "Odpovídá titulům, které byly přidány před více než 180 dny. Sledování se zruší a soubory zůstanou. Titul, u kterého není zaznamenáno datum přidání, neodpovídá.",
  "settings.lifecycleTemplateOversizedTitle": "Předimenzovaná vydání",
  "settings.lifecycleTemplateOversizedDescription":
    "Tituly, jejichž soubory mají dohromady více než 40 GB. Přesune titul na pojmenovaný profil kvality a znovu vyhledá. Před uložením nahraďte zástupný název „Compact 1080p“ jedním ze svých profilů.",
  "settings.lifecycleTemplateFourKPurgeTitle": "Čištění 4K",
  "settings.lifecycleTemplateFourKPurgeDescription":
    "Jakýkoli titul se souborem 2160p. Po 7denní lhůtě se přesune na pojmenovaný profil kvality a znovu se vyhledá. Před uložením nahraďte zástupný název „Compact 1080p“ ve zdroji jedním ze svých profilů.",
  "settings.lifecycleTemplateRequestedExpiryTitle":
    "Vypršení požadovaných médií",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    "Pozor: tato šablona maže titul a jeho soubory. Tituly, které přišly na základě žádosti, zestárnou po 120 dnech, pokud nenesou štítek „keep“.",
  "settings.lifecycleTemplateDepartedRequesterTitle": "Žadatel, který odešel",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    "Pozor: tato šablona maže titul a jeho soubory. Odpovídá titulům požadovaným jedním konkrétním uživatelem — před uložením změňte zástupný text „departed-user“ na jméno uživatele, které máte na mysli, jinak nebude odpovídat ničemu.",
  "settings.lifecycleTemplateSystemAddedTitle": "Úklid po systémovém přidání",
  "settings.lifecycleTemplateSystemAddedDescription":
    "Tituly, které objevilo prohledávání a ne osoba, a mají soubor. Po 60 dnech se rozsah přestane sledovat a soubory zůstanou tam, kde jsou.",
  "settings.lifecycleTemplateWatchedRequestedTitle":
    "Shlédnuto všemi, kdo požádali",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "Pozor: tato šablona maže titul a jeho soubory. Odpovídá požadovaným filmům, které už shlédli úplně všichni jejich žadatelé, po 30denní ochranné době. Pouze filmy: Scryer eviduje přehrání na úrovni filmu a epizody, nikdy seriálu, takže seriál se pozdrží místo shody. Pozdrží se také vždy, když žadatel nemá propojený účet mediálního serveru nebo když je poslední synchronizace signálu starší než 48 hodin — neúplný obraz sledování není důvod k mazání.",
  "settings.lifecycleTemplateExpiredLeasesTitle": "Vypršelé nároky žádostí",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "Pozor: tato šablona maže titul a jeho soubory. Odpovídá titulům, jejichž všechny nároky žádostí vypršely, po 7denní ochranné době. Nárok, který ještě nezačal — titul nebyl importován — se ponechá beze změny, stejně jako titul, který nikdy nárok neměl.",
  "settings.lifecycleTemplateNoProfileTitle": "Bez profilu kvality",
  "settings.lifecycleTemplateNoProfileDescription":
    "Tituly bez přiřazeného profilu kvality. Přidá štítek needs-review, aby profil mohl vybrat člověk; nic jiného se nemění.",
  "settings.lifecycleTemplateNewestEpisodesTitle":
    "Ponechat 3 nejnovější stažené epizody",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "Pozor: tato šablona v rozsahu epizody přestane sledovat a smaže stažené epizody s pořadím starším než tři nejnovější podle data vysílání. Speciály, budoucí epizody, chybějící soubory a nevyřešená data pořadí nedostanou, takže se neshodují. Chráněné epizody stále zabírají místa mezi třemi nejnovějšími.",
  "settings.lifecycleTemplateNewestSeasonsTitle":
    "Ponechat 2 nejnovější stažené řady",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "Pozor: tato šablona v rozsahu řady přestane sledovat a smaže soubory z řad s pořadím starším než dvě nejnovější podle nejnovější způsobilé stažené epizody každé řady. Speciály, budoucí epizody, chybějící soubory a nevyřešená data pořadí nedostanou; chráněné řady stále zabírají místa.",
  "settings.lifecycleTemplateLeftEveryListTitle":
    "Opustily úplně všechny seznamy",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "Tituly, které opustily úplně všechny seznamy, veřejné i osobní, jakmile byl vyřízen každý odchod a poslední je starší než 30 dní. Rozsah se přestane sledovat a soubory zůstanou tam, kde jsou.",
  "settings.lifecycleTemplateListAddedUnwatchedTitle":
    "Přidáno seznamem a nikdy nezhlédnuto",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "Přidá štítek „needs-review“ titulům, které seznam přidal před více než 90 dny a nikdo je nepřehrál. Pozdrží se vždy, když je obraz sledování neúplný. Nic se nemaže.",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "Další řada, jakmile je žadatel na 80 %",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "Začne sledovat řadu, jakmile žadatel dosáhne 80 % odvysílaných epizod předchozí řady, například epizody 8 z 10, čímž ji také vyhledá. Stane se to přibližně do 15 minut od chvíle, kdy žadatel tuto epizodu spustí. Vyžádejte jen první řadu a každá další bude následovat, jak se sleduje. Řada, kterou žadatel už dokončil, zůstane beze změny. Pozastaví se, kdykoli je obraz sledování neúplný. Nic se nemaže.",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle":
    "Pulsarr: Pilot Rolling",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "Pro seriály přidané s typem sledování Pilotní epizoda. Jakmile kterýkoli divák spustí pilotní díl, začne se sledovat zbytek 1. řady a každá další řada se začne sledovat, jakmile je kterýkoli divák dvě epizody před koncem předchozí řady. Sledování řady ji také vyhledá. Stane se to přibližně do 15 minut od spuštění této epizody. Řada, kterou už někdo dokončil, zůstane beze změny. Pozastaví se, kdykoli je obraz sledování neúplný. Nic se nemaže.",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr: First Season Rolling",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "Pro seriály přidané s typem sledování První řada. Každá další řada se začne sledovat, jakmile je kterýkoli divák dvě epizody před koncem předchozí řady, čímž se také vyhledá. Stane se to přibližně do 15 minut od spuštění této epizody. Řada, která už je celá sledovaná nebo kterou už někdo dokončil, zůstane beze změny. Pozastaví se, kdykoli je obraz sledování neúplný. Nic se nemaže.",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr: All Season Pilot Rolling",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "Pro seriály přidané s typem sledování První epizoda každé řady. Jakmile kterýkoli divák spustí první epizodu řady, začne se sledovat zbytek této řady, čímž se také vyhledá. Stane se to přibližně do 15 minut od spuštění této epizody. Řada, kterou už někdo dokončil, zůstane beze změny. Pozastaví se, kdykoli je obraz sledování neúplný. Nic se nemaže.",
  "settings.requestRules": "Pravidla žádostí",
  "settings.noRequestRulesFound": "Zatím žádná pravidla žádostí.",
  "settings.requestRulesDefault":
    "Bez zapnutého pravidla jsou žádosti od členů s automatickým schvalováním schváleny a každá jiná žádost čeká na posouzení.",
  "settings.requestRuleEnabledUpdated": "Aktualizováno: {{name}}.",
  "settings.requestRuleRequesterFieldsHint":
    "Toto pravidlo čte pole žadatele a pro uložení vyžaduje oprávnění Spravovat.",
  "settings.requestRuleLibraries": "Knihovny",
  "settings.requestRuleLibrariesAll": "Všechny knihovny",
  "settings.requestRuleLibrariesHelp":
    "Ponecháním všech políček nezaškrtnutých uplatníte toto pravidlo na žádosti ve všech knihovnách.",
  "settings.requestRuleCopy": "Kopírovat pravidlo",
  "settings.requestRuleCreate": "Vytvořit pravidlo",
  "settings.requestRuleUpdate": "Aktualizovat pravidlo",
  "settings.requestRuleCreateNew": "Nové pravidlo žádosti",
  "settings.requestRuleCreated":
    "Pravidlo žádosti bylo vytvořeno. Zůstává vypnuté, dokud ho nezapnete.",
  "settings.requestRuleUpdated": "Pravidlo žádosti bylo aktualizováno.",
  "settings.requestRuleDeleted": "Pravidlo žádosti {{name}} bylo smazáno.",
  "settings.requestRuleDeleting":
    "Smazat pravidlo žádosti {{name}}? Jeho zaznamenaná rozhodnutí zůstanou zachována.",
  "settings.requestRuleValidationRequired":
    "Pravidlo žádosti potřebuje název a podmínku (matcher).",
  "settings.requestRuleConfirmDiscardTitle": "Zahodit neuložené změny?",
  "settings.requestRuleConfirmDiscardDescription":
    "Podmínka v editoru nebyla uložena. Pokračováním ji nahradíte.",
  "settings.requestPreviewTitle": "Vyzkoušet toto pravidlo na žádosti",
  "settings.requestPreviewSubtitle":
    "Spustí jednu podmínku na žádosti, kterou popíšete. Nic se neodešle ani nezaznamená.",
  "settings.requestPreviewRuleSelect": "Pravidlo",
  "settings.requestPreviewRuleSelectPlaceholder": "Vyberte pravidlo",
  "settings.requestPreviewUser": "Žadatel",
  "settings.requestPreviewUserPlaceholder": "Vyberte účet",
  "settings.requestPreviewLibrary": "Knihovna",
  "settings.requestPreviewLibraryPlaceholder": "Vyberte knihovnu",
  "settings.requestPreviewProfile": "Profil kvality",
  "settings.requestPreviewProfilePlaceholder": "Vyberte profil",
  "settings.requestPreviewMonitor": "Sledování",
  "settings.requestPreviewLease": "Uchovat po dobu",
  "settings.requestPreviewLeaseDays": "Dní",
  "settings.requestPreviewMedia": "Médium",
  "settings.requestPreviewMediaPlaceholder": "Vyhledejte titul",
  "settings.requestPreviewMediaSelected": "Použit {{title}}.",
  "settings.requestPreviewRun": "Spustit náhled",
  "settings.requestPreviewRunning": "Probíhá…",
  "settings.requestPreviewMetadataPartial": "Metadata jsou neúplná",
  "settings.requestPreviewShowInput": "Zobrazit vstup, který podmínka viděla",
  "settings.requestPreviewHideInput": "Skrýt vstup",
  "settings.requestPreviewInputUnavailable":
    "Vstupní dokument se nepodařilo znovu načíst.",
  "settings.requestPreviewUndefinedTags":
    "Než je bude možné použít, definujte je v Nastavení › Štítky.",
  "settings.requestDecisionsTitle": "Nedávná rozhodnutí",
  "settings.requestNavRules": "Pravidla",
  "settings.requestNavTry": "Vyzkoušet žádost",
  "settings.requestNavDecisions": "Rozhodnutí",
  "settings.requestDecisionsOutcomeFilter": "Výsledek",
  "settings.requestDecisionsOutcomeAll": "Libovolný výsledek",
  "settings.requestDecisionsColTime": "Vyhodnoceno",
  "settings.requestDecisionsColOutcome": "Výsledek",
  "settings.requestDecisionsColVotes": "Hlasy",
  "settings.requestDecisionsColReasons": "Důvody",
  "settings.requestDecisionsEmpty":
    "Zatím nejsou zaznamenána žádná rozhodnutí.",
  "settings.requestDecisionsPolicySaid": "Pravidla rozhodla: {{outcome}}.",
  "settings.requestDecisionNoVotes": "Žádné pravidlo nehlasovalo.",
  "settings.requestDecisionOtherRules": "Další vyhodnocená pravidla: {{count}}",
  "settings.requestDecisionHeld": "pozdrženo",
  "settings.requestTemplateGallery": "Úvodní pravidla",
  "settings.requestTemplateGalleryTagNote":
    "Šablona, která vytváří štítek, potřebuje mít tento štítek definovaný v Nastavení › Štítky; nedefinované štítky se při rozhodování o žádosti zahodí.",
  "settings.requestTemplateApply": "Načíst do editoru",
  "settings.requestTemplatePersonTargetedBadge": "Jmenuje lidi",
  "settings.requestTemplateNamedRequestersTitle":
    "Jmenovití žadatelé, média vhodná pro rodiny",
  "settings.requestTemplateNamedRequestersDescription":
    "Schvaluje žádosti od tří jmenovaných lidí, pokud je certifikace vhodná pro rodiny, a označí tu nejvhodnější z nich štítkem. Jména jsou zástupná: před uložením je nahraďte pomocí výběru účtu.",
  "settings.requestTemplateShortLeaseTitle": "Krátké výpůjčky od jedné osoby",
  "settings.requestTemplateShortLeaseDescription":
    "Schvaluje žádosti jedné jmenované osoby, pokud žádá o uchování média na dva týdny nebo méně. Žádost o trvalé uchování nemá počet dní, takže tady se neschvaluje.",
  "settings.requestTemplateLowResolutionTitle": "Žádosti s nízkým rozlišením",
  "settings.requestTemplateLowResolutionDescription":
    "Schvaluje žádosti jedné jmenované osoby, pokud zvolený profil kvality nepřesahuje 720p.",
  "settings.requestTemplateDenyAdultTitle": "Zamítnout obsah pro dospělé",
  "settings.requestTemplateDenyAdultDescription":
    "Zamítne každou žádost o médium, které metadata označují jako obsah pro dospělé, a zaznamená důvod. Nikoho nejmenuje, takže platí pro každého žadatele.",
  "settings.requestTemplateMonthlyQuotaTitle": "Měsíční kvóta schválení",
  "settings.requestTemplateMonthlyQuotaDescription":
    "Pošle žádost k posouzení, jakmile žadatel měl za posledních třicet dní pět schválených žádostí. Nikdy nezamítá; požádá člověka, aby se na to podíval.",
  "settings.requestTemplateHoldApprovalListsTitle":
    "Pozdržet žádosti ze seznamů členů s politikou Schvalování",
  "settings.requestTemplateHoldApprovalListsDescription":
    "Pošle žádost ze seznamu k posouzení, pokud vlastník seznamu má politiku seznamu nastavenou na Schvalování. Ruční žádosti zůstanou nedotčené.",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "Zamítnout žádosti z osobních seznamů nad 1080p",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "Zamítne žádost z osobního seznamu člena, pokud jeho profil kvality přesahuje 1080p. Veřejné seznamy a ruční žádosti zůstanou nedotčené.",
  "settings.refReqTitle": "Referenční přehled vstupu žádosti",
  "settings.refReqIntro":
    "Pravidlo žádosti čte jeden dokument popisující žádost, osobu, která ji podala, knihovnu, na kterou míří, a co o médiu Scryer ví. Fakta jsou obyčejné hodnoty. Fakt, který Scryer nedokázal zjistit, jednoduše chybí, a pravidlo, které čte chybějící fakt, pozdrží žádost pro člověka místo hádání – tuto pojistku sami nepíšete.",
  "settings.refReqOutputTitle": "Co pravidlo žádosti definuje",
  "settings.refReqOutputIntro":
    "Pravidlo musí definovat hlas, hodnotu upravující schválení, nebo add_tags; pravidlo bez žádné z nich je při uložení odmítnuto. Hlavy s hodnotou přiřazují prostý literál pomocí :=.",
  "settings.refReqOutputApprove":
    "approve – žádost může být schválena bez toho, aby ji viděl člověk.",
  "settings.refReqOutputDeny":
    "deny – žádost je zamítnuta. Napříč pravidly zamítnutí přebije každý jiný hlas; v rámci jednoho pravidla má manual přednost před deny.",
  "settings.refReqOutputManual":
    "manual – žádost jde k člověku, pokud ji jiné pravidlo nezamítne. Pravidlo, které skončí chybou nebo je pozdrženo, se počítá jako manual.",
  "settings.refReqOutputTags":
    'add_tags := ["…"] – štítky pro titul, uplatní se jen při schválení.',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "Název profilu" – schválit s tímto profilem kvality místo požadovaného.',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 – schválit s touto výpůjčkou. 0 uchová titul navždy, jinak 1 až 3650 dní.",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" – schválit s tímto sledováním: MONITORED nebo UNMONITORED pro filmy; FUTURE_EPISODES, MISSING_AND_FUTURE_EPISODES, ALL_EPISODES nebo NONE pro seriály a anime.',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] — schválit se sledováním pouze těchto řad, pro seriály a anime. Nahrazuje požadované sledování a nelze jej kombinovat se set_monitor.",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] a set_preferred_audio_languages := ["jpn", "eng"] – nahradí požadované seznamy jazyků zvuku.',
  "settings.refReqOutputNotify": 'notify := "…" – odešle toto oznámení.',
  "settings.refReqOutputShapingOutcome":
    "Automaticky schválený požadavek tyto hodnoty dostane. U požadavku čekajícího na posouzení je schvalovatel uvidí jako návrhy a u zamítnutého jsou jen v jeho záznamu. Když dvě pravidla nastaví pro totéž různé hodnoty, požadavek čeká na posouzení.",
  "settings.refReqOutputNoSchedule":
    "Pravidla požadavků nemají plán: spouštějí se u každého požadavku a při předběžné kontrole žadatele.",
  "settings.refReqOutputReasons":
    'reasons contains "…" – stabilní kódy, které se zobrazí žadateli.',
  "settings.refReqOutputNoPackage":
    "Nepište řádek package ani import. Scryer oba generuje a před předáním podmínky do tohoto editoru je zase odstraní.",
  "search.keepFor": "Uchovat po dobu",
  "search.keepForForever": "Navždy",
  "search.keepForDays": "Dní: {{count}}",
  "search.keepForCustom": "Zadat počet dní…",
  "search.keepForCustomLabel": "Počet dní k uchování",
  "search.keepForHelp":
    "Jak dlouho Scryer toto médium pro vás podrží. Po uplynutí doby ho může odstranit pravidlo životního cyklu; trvalé uchování nikdy nevyprší.",
  "requests.preflightAutoApprove": "Toto bude schváleno automaticky",
  "requests.preflightManualReview": "Toto vyžaduje schválení",
  "requests.preflightDeny": "Toto by bylo zamítnuto: {{reasons}}",
  "requests.preflightTags": "Bude označeno štítky {{tags}}.",
  "error.ruleVoteRequired":
    "Definujte pro toto pravidlo požadavků hlas (approve, deny nebo manual), hodnotu upravující schválení, nebo add_tags.",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "Zvolte akci, nebo sekvenci akcí, ne obojí.",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED":
    "Zvolte akci nebo sekvenci akcí.",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "K vytvoření sekvence použijte vstup sekvence akcí.",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "Verze schématu sekvence akcí nesmí být záporná.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "Krok zrušení sledování přijímá jen volbu potomků.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "Zvolte, zda krok zrušení sledování zahrnuje potomky.",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "Krok profilu kvality přijímá jen cílový profil.",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "Zvolte pro krok cílový profil kvality.",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "Krok hledání přijímá jen podmínku hledání.",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "Zvolte pro krok podmínku hledání.",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "Krok štítků přijímá jen štítky.",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED": "Zvolte pro krok štítky.",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "Tento krok akce nepřijímá parametry.",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "Zvolte délku pronájmu pro náhled, nebo neomezený pronájem, ne obojí.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "Zvolte dostupnost: oznámeno, v kinech, nebo vydáno.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "Minimální dostupnost lze nastavit jen u filmu.",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "Složky řad lze nastavit jen pro seriály nebo anime.",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "Číslování vydání lze nastavit jen pro seriály nebo anime.",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "Číslování knihovny lze nastavit jen pro seriály nebo anime.",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "Pokročilé sledování lze nastavit jen pro seriály nebo anime.",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "Pro pokročilé sledování zvolte alespoň jednu řadu nebo film seriálu.",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "K výběru řad nebo filmů seriálu použijte pokročilé sledování.",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "Zvolte podporovaný jazyk metadat.",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "Zvolte nejvýše 32 možností hledání.",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "Aliasy hledání musí mít 1 až 200 znaků bez řídicích znaků.",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "Zvolte nastavenou kořenovou složku knihovny.",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "Zvolte kořenovou složku v knihovně titulu.",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE":
    "Knihovna titulu není dostupná.",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "Zvolte podporovaný jazyk vyhledávání.",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID":
    "Konfigurace musí být platný JSON.",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "Konfigurace oznámení musí být platný JSON.",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "Před zapnutím přihlášení přes mediální server zapněte přihlášení formulářem.",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "Pro tuto operaci použijte relaci OAuth.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING": "Složka neexistuje.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE": "Složku nelze přečíst.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE":
    "Složku nelze otevřít.",
  "error.reason.INTERFACE_RULE_ACTION_INVALID":
    "Definice akce životního cyklu je neplatná.",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID":
    "Ukázka pravidla žádosti je neplatná.",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "Automatické hledání vyžaduje titul a volitelně řadu, bez filtrů Požadovaných.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE":
    "Zvolte absolutní cestu ke složce.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY": "Zvolte složku.",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED": "Zadejte název složky.",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "Tento název je vyhrazený a nelze ho pro složku použít.",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    'Názvy složek nesmí obsahovat / \\ : * ? " < > | ani řídicí znaky.',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT":
    "Názvy složek nesmí končit tečkou.",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "Názvy složek nesmí začínat tečkou, protože by složka byla skrytá.",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG":
    "Tento název je pro tuto jednotku příliš dlouhý.",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "Tato jednotka tento název nepřijímá. Zkuste jednodušší.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE":
    "Zvolte absolutní cestu ke složce.",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "Složka, ve které jste, už neexistuje nebo není dostupná.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "Cesta, ve které jste, je soubor, ne složka.",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "Soubor nebo složka s tímto názvem už zde je. Některé jednotky nerozlišují velká a malá písmena.",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "Scryer zde nesmí vytvářet složky. Zkontrolujte oprávnění složky pro uživatele, pod kterým Scryer běží (PUID a PGID v Dockeru).",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "Tato jednotka je jen pro čtení. Pokud Scryer běží v Dockeru, ověřte, že svazek není připojen jen pro čtení (:ro).",
  "error.reason.FOLDER_CREATE_DISK_FULL":
    "Jednotka je plná nebo je vyčerpána její kvóta úložiště.",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "Tato složka už obsahuje tolik podsložek, kolik její jednotka povoluje.",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED":
    "Toto umístění nepodporuje vytváření složek.",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "Jednotka nebo síťové sdílení neodpovídá. Zkontrolujte, zda je připojeno.",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer nemohl složku vytvořit. Podrobnosti jsou v protokolu serveru.",
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK":
    "Položky filtru katalogu nesmí být prázdné.",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "Zvolte minimální hodnocení mezi 0 a 10.",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID":
    "Zvolte platné štítky katalogu.",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID":
    "Minimální rok nesmí být větší než maximální rok.",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED": "Zadejte klíč konfigurace.",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID":
    "Zadejte platné konečné číslo.",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS":
    "Zadejte právě jednu hodnotu konfigurace.",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE":
    "Hodnota konfigurace je mimo povolený rozsah.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED":
    "Zvolte vlastní úlohu ke spuštění.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "Identifikátor vlastní úlohy lze použít jen s vlastní úlohou.",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "Zvolte podporovaný typ média.",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK":
    "Položky filtru objevování nesmí být prázdné.",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "Zvolte platný počet výsledků na sekci.",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK":
    "Zvolte sekci objevování, kterou chcete otevřít.",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "Zvolte minimální hodnocení mezi 0 a 10.",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "Zvolte podporovanou plochu objevování.",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "Minimální rok nesmí být větší než maximální rok.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND":
    "Klient pro stahování nebyl nalezen.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "Vybraný klient pro stahování používá jiný typ poskytovatele.",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID":
    "Identifikátor stahování je neplatný.",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "Zvolte podporovaný typ události historie titulu.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "Každý požadavek musí mít jedinečný klíč idempotence.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED":
    "Klíč idempotence je povinný.",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "Vybraná knihovna má jiný typ média.",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "Každou zdrojovou kořenovou složku lze namapovat jen jednou.",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "Mapování má nekompatibilní typ média.",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "Než budete pokračovat, namapujte každou zdrojovou kořenovou složku.",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED":
    "Připojte zdroj nebo přidejte mapování.",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "Před mapováním se znovu připojte, aby se zdrojová kořenová složka zjistila.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "Mapování zdroje vyžaduje klíč a typ zdroje.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "Mapování neodpovídá připojenému zdroji.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "Mapování odkazuje na zdroj, který nebyl vybrán.",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "Zvolte jeden zdroj Prowlarr.",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "Zvolte kořenovou složku patřící k vybrané knihovně.",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "Než budete pokračovat, počkejte na dokončení zjišťování zdroje.",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "Připojte alespoň jeden zdroj Arr nebo Prowlarr.",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "Zadejte základní URL instance Arr.",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "Zvolte 1 až 100 chyb indexeru.",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "Pro pokračování se přihlaste interaktivní relací.",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "Zvolte jednu zásadu epizod pro seznam seriálů nebo anime.",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "Zvolte platné kanonické výjimky.",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "Zvolte seznam k vyloučení.",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED":
    "Zvolte typ média pro tento filtr seznamu.",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED":
    "Zvolte podporovaný původní jazyk.",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC":
    "Sledovat zde lze jen veřejné seznamy.",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "Snižte počet filtrů minimálního hodnocení.",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "Zvolte minimální hodnocení v rámci stupnice zdroje.",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "Zvolte stupnici pro filtr hodnocení.",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "Zvolte podporovaný zdroj hodnocení.",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED":
    "Zadejte hodnotu filtru hodnocení.",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "Zvolte cílovou cestu, nebo kořenovou složku, ne obojí.",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "Zvolte buď tituly, nebo kořenovou složku knihovny.",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "Zvolte pro tento způsob přihlášení konzistentní požadavky na MFA.",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "Zvolte požadavek na MFA pro přihlášení přes Jellyfin.",
  "error.ruleActionValueNotLiteral":
    "Přiřaďte této hlavě prostý literál: řetězec v uvozovkách, celé číslo pro set_lease_days nebo seznam řetězců v uvozovkách pro hlavy štítků a jazyků zvuku.",
  "error.ruleActionValueInvalid":
    "Hodnota této hlavy není platná: název nesmí být prázdný, štítky musí být platné, výpůjčka je 0 až 3650 dní a hodnoty sledování a jazyků musí být z nabídky Scryeru.",
  "error.ruleActionUnknownQualityProfile":
    "Žádný profil kvality nemá tento název, takže ho pravidlo nemůže použít.",
  "error.ruleActionUndefinedTag":
    "Tento štítek není definován v Nastavení › Štítky, takže se při použití pravidla zahodí.",
  "settings.regoSnippet.shapeRequest":
    "Nastavit výpůjčku, kterou schválení zapíše, když fakt platí.",
  "settings.regoSnippet.tagRequest":
    "Označit požadovaný titul štítkem, když fakt platí.",
  "error.ruleHostHelperRedefined":
    "days_since poskytuje Scryer a nelze ji předefinovat. Pojmenujte vlastní pomocnou funkci jinak.",
  "error.ruleUnreferencedRule":
    "Toto pravidlo není akce a nic jiného ve zdroji ho nepoužívá. Pokud mělo být akcí, zkontrolujte pravopis.",
  "error.ruleMatchRequired":
    "Pro tento porovnávač životního cyklu definujte logické pravidlo match.",
  "requests.shapingTitle": "Schválení by se změnilo na",
  "requests.shapingSetBy": "nastavilo {{rule}}",
  "requests.shapingConflict":
    "{{head}}: pravidla nastavila různé hodnoty, rozhodne člověk",
  "requests.shapingSuggested": "Navrženo pravidlem {{rule}}",
  "requests.shapingLeaseDays": "Dní: {{count}}",
  "requests.shapingSeasons": "Řady {{seasons}}",
  "requests.fallbackShapingConflict":
    "Pravidla nastavila pro totéž různé hodnoty, takže rozhodne člověk.",
  "requests.fallbackShapingInvalid":
    "Pravidla by schválila, ale hodnotu, kterou nastavila, nelze na tento požadavek použít, takže rozhodne člověk.",
  "requests.fallbackReportConflict":
    "Pravidla hlášení se v tomto hlášení neshodují, takže rozhodne člověk.",
  "settings.refReqSectionReport":
    "— Hlášení vadného souboru, o kterém rozhoduje pravidlo hlášení; u žádosti o médium chybí",
  "settings.refReqReportReason":
    "corrupted, wrong_content, wrong_language, audio_out_of_sync, poor_quality nebo other",
  "settings.refReqReportRemediation":
    "Co oznamovatel požadoval: mark_bad nebo recycle_and_search",
  "settings.refReqReportProvenance":
    "grabbed, pokud soubor pochází ze známého stažení, jinak unknown",
  "settings.refReqReportHasDetails": "Zda oznamovatel problém popsal",
  "settings.refReqReportTitleId": "Titul nahlášeného souboru",
  "settings.refReqReportMediaFileId":
    "Nahlášený soubor; cesty nejsou zpřístupněny",
  "settings.refReqReportAffectedEpisodeIds":
    "Epizody, které nahlášený soubor obsahuje",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "Propojení seriálu s filmem, která nahlášený soubor obsluhuje",
  "settings.refReqSectionReportFacts": "— Co Scryer ví o oznamovateli a médiu",
  "settings.refReqSectionReportObservations":
    "— Zda je každý údaj hlášení znám",
  "settings.refReqReportFactsReporterRequestedMedia":
    "True, pokud titul vytvořila schválená žádost oznamovatele, která zahrnovala nahlášené médium",
  "settings.refReqReportFactsReporterRequestedMediaValue":
    "Hodnota údaje, pokud je známa",
  "settings.requestPreviewReportReview":
    "Odeslání tohoto ukázkového hlášení by ho ponechalo ke kontrole.",
  "settings.requestPreviewReportReject":
    "Odeslání tohoto ukázkového hlášení by ho zamítlo.",
  "settings.requestPreviewReportMarkBad":
    "Odeslání tohoto ukázkového hlášení by soubor označilo jako vadný. Požadované smazání a hledání by stále čekalo na operátora.",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED":
    "Nepodařilo se sestavit modul pravidel požadavků.",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED": "Povinné pole je prázdné.",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "Zápůjčka musí trvat 1 až 3650 dní (deset let), nebo navždy.",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "Druh knihovny neodpovídá druhu požadovaného média.",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND": "Knihovna nebyla nalezena.",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "Rozhodnutí o tomto požadavku nemůžete číst.",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "Požadavky na média musí obsahovat externí identifikátory SMG.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "ID požadavku na médium je povinné.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND":
    "Požadavek na médium nebyl nalezen.",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Toto pravidlo čte fakty o konkrétních lidech, takže jeho uložení vyžaduje oprávnění spravovat oprávnění. Požádejte o uložení správce, nebo pravidlo přepište bez těchto faktů.",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "Požadavek smí nést nejvýše 16 štítků.",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED":
    "Vyhodnocení pravidla selhalo.",
  "error.reason.REQUEST_RULE_COMPILE_FAILED":
    "Pravidlo se nepodařilo zkompilovat.",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED":
    "Ověření pravidla selhalo.",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND":
    "Ukázková knihovna nebyla nalezena.",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND":
    "Ukázkový žadatel nebyl nalezen.",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND":
    "Sada pravidel požadavků nebyla nalezena.",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG": "Štítek smí mít nejvýše 64 znaků.",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "Štítek obsahuje nepodporovaný znak; použijte písmena, číslice, '.', '_', '-' nebo mezery.",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "Štítek nesmí být prázdný.",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "Štítek nesmí začínat vyhrazenou předponou 'scryer:'.",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "Automatické aktualizace balíčků pravidel vyžadují stabilní opravnou verzi v rámci nainstalované hlavní/vedlejší verze.",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "Instalace přibaleného balíčku pravidel se střetla s jinou změnou.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "Přibalený balíček TRaSH neobsahuje žádné šablony.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID":
    "Neplatný přibalený balíček TRaSH.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "Přibalený balíček TRaSH má nepodporovanou identitu nebo schéma.",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "Pro tuto šablonu nelze převzít duplicitní starší pravidla jazykového prostředí.",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "Kopírování sledovaného pravidla vyžaduje vypnutí jeho zdroje.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "Vypnutí původního pravidla vyžaduje pravidlo, ze kterého se kopíruje.",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "Zapnuté šablony musí být jedinečnými členy vybraného balíčku.",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "Při testování pravidla pro filmy nelze vybrat epizodu.",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE":
    "Epizoda nepatří k tomuto titulu.",
  "error.reason.RULE_EPISODE_NOT_FOUND": "Epizoda nebyla nalezena.",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "Při testování pravidla pro seriály nebo anime je nutná epizoda.",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE":
    "Modul pravidel se nepodařilo sestavit.",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "Jazyky indexeru jsou pro náhled skóre příliš velké.",
  "error.reason.RULE_INPUT_RETIRED": "Pravidlo používá vyřazené vstupní pole.",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "Toto pravidlo spravuje zjednodušené nastavení. Místo přímé úpravy pravidla změňte toto nastavení.",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "Spravované jazykové balíčky TRaSH Guides používají své předdefinované jazykové zásady a nelze je filtrovat.",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "Spravovaná nebo sledovaná pravidla je nutné před úpravou zkopírovat.",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "Soubor média nepokrývá tuto epizodu.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Tento mediální soubor u titulu nebyl nalezen.",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "Výlučnou skupinu smí používat jen jedno zapnuté pravidlo.",
  "error.reason.RULE_PACK_ALREADY_INSTALLED":
    "Tento balíček pravidel už je nainstalován.",
  "error.reason.RULE_PACK_FACET_INVALID":
    "Typ média balíčku pravidel je neplatný.",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "Instalace balíčku pravidel se střetla s jinou změnou.",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "Duplicitní ID prioritní šablony balíčku pravidel.",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "Nastavení balíčku pravidel odkazuje na neznámou nebo odebranou šablonu.",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED":
    "Duplicitní ID šablony balíčku pravidel.",
  "error.reason.RULE_PACK_UPDATE_INVALID":
    "Aktualizace balíčku pravidel musí být novější verze.",
  "error.reason.RULE_PACK_UP_TO_DATE": "Balíček pravidel je už aktuální.",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "Verze nebo otisk balíčku pravidel neodpovídá ověřenému vydání v katalogu.",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "Náhled nemůže pravidlo současně upravovat a kopírovat.",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "Náhled vyžaduje buď koncept, nebo uloženou sadu pravidel.",
  "error.reason.RULE_PUBLISHED_INVALID":
    "Čas zveřejnění musí být časové razítko RFC 2822 nebo RFC 3339.",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "Název vydání je pro náhled skóre příliš dlouhý.",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED":
    "Pravidla z tohoto balíčku nelze kopírovat.",
  "error.reason.RULE_SET_FIELD_REQUIRED":
    "Je nutné zadat alespoň jedno pole sady pravidel.",
  "error.reason.RULE_SET_NOT_FOUND": "Sada pravidel nebyla nalezena.",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK":
    "Sada pravidel není sledována balíčkem pravidel.",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE":
    "Velikost v bajtech nesmí být záporná.",
  "error.reason.RULE_SOURCE_INVALID": "Zdroj pravidla je neplatný.",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "Zdroj pravidla používá vyřazená pole.",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "Uložený soubor média se hodnotí podle vlastní velikosti a údajů z výpisu; vstupy velikosti a výpisu platí jen pro název vydání.",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "Filtr štítků platí jen pro spravované sady pravidel.",
  "error.reason.RULE_TARGETS_PERSON":
    "Pravidla žádostí nemohou cílit na osobu.",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "Testování uloženého pravidla nemůže obsahovat kontext konceptu, úpravy ani kopie.",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "Testujte buď název vydání, nebo uložený soubor média, ne obojí.",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "Je nutný titul a buď název vydání, nebo uložený soubor média.",
  "error.reason.RULE_TITLE_REQUIRED": "Titul je povinný.",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "Toto pravidlo sleduje komunitní balíček. Změňte jeho nastavení přes sledovaný balíček, aby revize členství zůstaly atomické, nebo ho zkopírujte a upravte jeho obsah.",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "Automatické aktualizace sledovaného balíčku pravidel jsou vypnuté.",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "Sledovaný balíček pravidel se změnil; znovu načtěte a zkuste to znovu.",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND":
    "Sledovaný balíček pravidel nebyl nalezen.",
  "error.reason.RULE_TRACKED_RULE_REQUIRED": "Chybí sledované pravidlo.",
  "error.reason.RULE_VALIDATION_ERROR": "Chyba ověření pravidla.",
  "error.reason.RULE_VALIDATION_FAILED": "Ověření pravidla selhalo.",
  "error.reason.RULE_VERSION_INVALID": "Verze není platná sémantická verze.",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE": "Počet hlasů nesmí být záporný.",
  "error.reason.SCRIPTS_SCHEDULE_INVALID": "Plán skriptu je neplatný.",
  "requests.preflightReason": "Důvod: {{reason}}.",
  "requests.preflightMetadataPartial":
    "Scryeru se nepodařilo zjistit vše o tomto titulu, takže rozhodne člověk.",
  "requests.leaseForever": "Uchováno navždy",
  "requests.leaseRequested": "Požadovaných dní: {{count}}",
  "requests.leaseDormant": "Dní od prvního importu: {{count}}",
  "requests.leaseActive": "Uchováno do {{date}}",
  "requests.leaseExpired": "Výpůjčka vypršela",
  "requests.leaseReleased": "Výpůjčka uvolněna",
  "requests.decisionTitle": "Jak bylo rozhodnuto",
  "requests.decisionPolicySaid":
    "Pravidla rozhodla: {{outcome}}; o žádosti rozhodlo něco jiného.",
  "requests.decisionVotes": "Hlasy pravidel",
  "requests.decisionNothingToShow":
    "Žádné pravidlo se k této žádosti nevyjádřilo.",
  "requests.decisionOutcomeAutoApprove": "Schváleno pravidlem",
  "requests.decisionOutcomeManualReview": "Odesláno k posouzení",
  "requests.decisionOutcomeDeny": "Zamítnuto pravidlem",
  "requests.denyReason": "Zamítnuto, protože: {{reasons}}",
  "requests.policyTagsLabel": "Bude označeno štítky",
  "requests.voteApprove": "schválit",
  "requests.voteDeny": "zamítnout",
  "requests.voteManual": "k posouzení",
  "requests.voteAbstain": "bez stanoviska",
  "requests.voteNone": "žádný hlas",
  "requests.voteFailed": "selhalo při spuštění",
  "requests.fallbackRuleManual":
    "Pravidlo požádalo, aby se na to podíval člověk.",
  "requests.fallbackHeld":
    "Pravidlo nedokázalo rozhodnout, protože hodnota, kterou čte, byla neznámá.",
  "requests.fallbackError":
    "Pravidlo se nepodařilo spustit, takže žádost šla k člověku.",
  "requests.fallbackErrorRules":
    "{{rules}} selhalo při spuštění, takže žádost přešla na člověka.",
  "requests.fallbackNoRuleMatched":
    "Žádné pravidlo se na tuto žádost nevztahovalo.",
  "requests.fallbackLibraryPermission":
    "Schváleno oprávněním žadatele Automaticky schvalovat žádosti.",
  "requests.approvedLease": "Uchovat po dobu",
  "requests.approvedLeaseKeepForever": "Navždy, jak bylo požadováno",
  "requests.approvedLeaseKeepRequested": "Požadovaných dní: {{count}}",
  "requests.approvedAudioLanguages": "Jazyky zvuku",
  "requests.approvedTags": "Štítky",
  "requests.approvedTagsHelp":
    "Použije se na titul při schválení. Předvyplněno tím, co vytvořila pravidla; přidejte nebo odeberte libovolný štítek, který definoval administrátor v Nastavení > Štítky.",
  "requests.approvedTagsNone": "Nebudou použity žádné štítky.",
  "requests.claimsShow": "Uchování",
  "requests.claimsHide": "Skrýt uchování",
  "requests.claimsEmpty": "Nic tento titul nedrží.",
  "requests.claimExpiresAt": "Drženo do {{date}}",
  "requests.claimDurationDays": "Dní od prvního importu: {{count}}",
  "requests.claimReleasedReason": "Uvolněno: {{reason}}",
  "requests.claimStateDormant": "Čeká se na import",
  "requests.claimStateActive": "Drženo",
  "requests.claimStateExpired": "Vypršelo",
  "requests.claimStateReleased": "Uvolněno",
  "requests.claimStateConverted": "Nahrazeno",
  "requests.claimExtend": "Prodloužit",
  "requests.claimExtendTitle": "Prodloužit toto držení",
  "requests.claimExtendUntil": "Držet do",
  "requests.claimMakePermanent": "Uchovat trvale",
  "requests.claimRelease": "Uvolnit",
  "requests.claimReleaseTitle": "Uvolnit toto držení",
  "requests.claimReleaseReason": "Důvod",
  "requests.claimReleaseReasonPlaceholder": "Proč se toto držení ruší",
  "requests.claimReleaseReasonHelp":
    "Důvod je povinný; zaznamená se k danému držení.",
  "status.requestApprovedClaimFailed":
    "Schváleno {{name}}, ale nic to nedrží: {{error}}",
  "status.claimExtended": "Držení prodlouženo.",
  "status.claimMadePermanent": "Titul je nyní držen trvale.",
  "status.claimReleased": "Držení uvolněno.",
  "settings.refReqSectionInput": "— Žádost, o které se rozhoduje",
  "settings.refReqInputSchemaVersion":
    "Verze tvaru tohoto dokumentu; mění se jen při přidání polí",
  "settings.refReqInputEvaluationTime":
    "Časové razítko RFC3339, kdy byla žádost vyhodnocena",
  "settings.refReqSectionNow":
    "— Čas v okamžiku vyhodnocení, pro pravidla, která závisí na tom, kdy žádost přichází",
  "settings.refReqNowWeekday":
    "Den v týdnu v UTC, malými písmeny a anglicky (monday … sunday)",
  "settings.refReqNowHourUtc": "Hodina dne v UTC, 0 až 23",
  "settings.refReqSectionRequester":
    "— Osoba, která žádost podala. Podmínka, která čte cokoli z tohoto, potřebuje pro uložení oprávnění ke správě oprávnění",
  "settings.refReqRequesterUserId": "Identifikátor žádajícího účtu",
  "settings.refReqRequesterUsername": "Uživatelské jméno žádajícího účtu",
  "settings.refReqRequesterAccountKind":
    "Jak byl účet vytvořen: local, nebo external_auto_provisioned u účtu vytvořeného při prvním přihlášení přes poskytovatele identity",
  "settings.refReqRequesterAppPermissions":
    "Oprávnění, která účet má v rámci celé aplikace",
  "settings.refReqRequesterLibraryPermissions":
    "Oprávnění, která účet má v knihovně, z níž žádost pochází",
  "settings.refReqRequesterLinkedProviders":
    "Mediální servery a poskytovatelé identity, které má účet propojené",
  "settings.refReqRequesterCreatedAt":
    "Kdy byl účet vytvořen; chybí u účtu vytvořeného dřív, než to Scryer začal zaznamenávat",
  "settings.refReqRequesterLastLoginAt":
    "Kdy se účet naposledy přihlásil; chybí, pokud Scryer o přihlášení nemá záznam",
  "settings.refReqRequesterAccountAgeDays":
    "Celé dny od vytvoření účtu; chybí, pokud chybí čas vytvoření",
  "settings.refReqSectionLibrary": "— Knihovna, na kterou žádost míří",
  "settings.refReqLibraryId": "Identifikátor knihovny",
  "settings.refReqLibraryName": "Název knihovny",
  "settings.refReqLibraryFacet":
    "Druh médií, které knihovna obsahuje (movie, series nebo anime)",
  "settings.refReqLibraryIsDefault":
    "True, pokud je toto výchozí knihovna svého druhu",
  "settings.refReqSectionRequest": "— O co bylo požádáno",
  "settings.refReqRequestOrigin":
    "Odkud žádost pochází: manual, public_list nebo personal_list",
  "settings.refReqRequestTitle": "Název, jak zněl v čase žádosti",
  "settings.refReqRequestYear": "Rok vydání, pokud ho poskytovatel znal",
  "settings.refReqRequestExternalIds":
    "Identifikátory poskytovatele; viz input.request.external_ids níže",
  "settings.refReqRequestQualityProfileId":
    "Identifikátor profilu kvality, který žadatel zvolil",
  "settings.refReqRequestQualityProfileName": "Název daného profilu",
  "settings.refReqRequestMonitorType":
    "Sledování, o které žadatel požádal, malými písmeny a bez mezer, pomlček a podtržítek (například allepisodes)",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "Kolik řad jmenoval pokročilý výběr sledování",
  "settings.refReqRequestMonitorSelectionSeasons":
    "Čísla sérií, která pokročilý výběr sledování uvedl, od nejnižšího; null, pokud výběr není",
  "settings.refReqRequestLeaseForever":
    "True, pokud žadatel požádal o trvalé uchování média",
  "settings.refReqRequestLeaseDays":
    "Kolik dní žadatel požádal o uchování; null, pokud žádal o navždy",
  "settings.refReqRequestRequiredAudioLanguages":
    "Jazyky zvuku, které titul podle žadatele musí mít. null ponechává volbu na knihovně; prázdný seznam žádá žádný požadavek",
  "settings.refReqRequestPreferredAudioLanguages":
    "Jazyky zvuku, které žadatel upřednostňuje, v pořadí. null ponechává volbu na knihovně",
  "settings.refReqRequestList":
    "Seznam, který žádost podal; viz input.request.list níže. Chybí u ruční žádosti",
  "settings.refReqSectionExternalIds":
    "— Identifikátory poskytovatele na input.request.external_ids",
  "settings.refReqSectionRequestList":
    "— Seznam stojící za žádostí ze seznamu, na input.request.list. Chybí u ruční žádosti a když se seznam nepodařilo načíst",
  "settings.refReqRequestListSubscriptionId": "Identifikátor seznamu",
  "settings.refReqRequestListName":
    "Název seznamu; chybí u osobního seznamu, který se nikdy nepojmenovává",
  "settings.refReqRequestListScope": "public nebo personal",
  "settings.refReqRequestListMode":
    "Co seznam dělá se svými položkami: add, hold, request nebo discover",
  "settings.refReqRequestListProvider": "Poskytovatel seznamu",
  "settings.refReqRequestListOwnerIsRequester":
    "True, pokud je vlastník seznamu totožný s žadatelem",
  "settings.refReqRequestListOwnerListPolicy":
    "Politika seznamu vlastníka: auto, approval nebo none; approval, pokud není uložena žádná",
  "settings.refReqRequestListRank":
    "Pořadí položky na seznamu; chybí, pokud seznam položky neřadí",
  "settings.refReqRequestListIsWatchlist":
    "True, pokud je seznam vlastníkovým seznamem ke zhlédnutí na propojeném účtu",
  "settings.refReqRequestListSourceType":
    "Druh seznamu u poskytovatele, malými písmeny (například watchlist, plantowatch nebo list)",
  "settings.refReqExternalIdsTmdb":
    "Identifikátor TMDB, pokud ho poskytovatel měl",
  "settings.refReqExternalIdsImdb":
    "Identifikátor IMDb, pokud ho poskytovatel měl",
  "settings.refReqExternalIdsTvdb":
    "Identifikátor TVDB, pokud ho poskytovatel měl",
  "settings.refReqSectionFacts":
    "— Co Scryer ví o médiu a o historii tohoto žadatele. Fakt, který Scryer nedokázal zjistit, chybí, a čtení chybějícího faktu pozdrží žádost pro člověka",
  "settings.refReqFactsAgeRating": "Minimální věk, který certifikace naznačuje",
  "settings.refReqFactsCertifications":
    "Každá certifikace, kterou metadata obsahují; viz input.facts.certifications[] níže",
  "settings.refReqFactsCertificationLabel":
    "Americké certifikační označení (například G, PG, PG-13, R)",
  "settings.refReqFactsCertificationRank":
    "Totéž označení jako číslo, od nejnižšího, aby pravidla mohla porovnávat místo vyjmenovávání označení",
  "settings.refReqFactsCommonsenseRecommended":
    "Zda Common Sense Media doporučuje titul pro jeho věkovou skupinu",
  "settings.refReqFactsGenres": "Názvy žánrů titulu",
  "settings.refReqFactsCanonicalTagKeys":
    "Kanonické klíče štítků Scryer pro tento titul",
  "settings.refReqFactsThemes": "Názvy témat titulu",
  "settings.refReqFactsIsAdult":
    "Zda metadata označují titul jako obsah pro dospělé",
  "settings.refReqFactsRating": "Kombinované hodnocení z metadat",
  "settings.refReqFactsRatingsBySource":
    "Stejná hodnocení podle zdroje, který je poskytl",
  "settings.refReqFactsTmdbVoteAverage": "Průměrné hodnocení TMDB",
  "settings.refReqFactsTmdbVoteCount": "Z kolika hlasů se ten průměr skládá",
  "settings.refReqFactsPopularity": "Skóre popularity od poskytovatele",
  "settings.refReqFactsRuntimeMinutes": "Délka v minutách",
  "settings.refReqFactsOriginalLanguage": "Kód původního jazyka",
  "settings.refReqFactsCountry": "Země původu",
  "settings.refReqFactsNetwork": "Síť, která ho vysílala",
  "settings.refReqFactsStudio": "Studio, které ho vyrobilo",
  "settings.refReqFactsContentStatus":
    "Stav obsahu od poskytovatele (například Continuing, Ended)",
  "settings.refReqFactsReleaseDate": "Datum vydání, u filmů",
  "settings.refReqFactsFirstAired": "Datum prvního vysílání, u seriálů",
  "settings.refReqFactsReleaseAgeDays":
    "Kolik dní uplynulo od vydání nebo prvního vysílání",
  "settings.refReqFactsAwardCount": "Kolik ocenění metadata zaznamenávají",
  "settings.refReqFactsQualityProfileTiers":
    "Názvy úrovní v profilu kvality, který žadatel zvolil",
  "settings.refReqFactsQualityProfileMaxResolution":
    "Nejvyšší svislé rozlišení, které tento profil povoluje, v pixelech",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "Zda tento profil pokračuje v upgradech i po prvním stažení",
  "settings.refReqFactsExistsInLibraryIds":
    "Knihovny, které tento titul už obsahují",
  "settings.refReqFactsPreviousRequestCount":
    "Kolikrát o tento titul už dříve kdokoli žádal",
  "settings.refReqFactsPreviouslyDenied":
    "Zda byla jedna z dřívějších žádostí zamítnuta",
  "settings.refReqFactsPreviouslyApproved":
    "Zda byla jedna z dřívějších žádostí schválena",
  "settings.refReqFactsPendingRequestCount":
    "Kolik žádostí tohoto žadatele stále čeká",
  "settings.refReqFactsApprovedLast30d":
    "Kolik žádostí tohoto žadatele bylo schváleno za posledních třicet dní",
  "settings.refReqFactsDeniedLast30d":
    "Kolik jich bylo zamítnuto za posledních třicet dní",
  "settings.refReqFactsTotalApproved":
    "Kolik žádostí tohoto žadatele bylo kdy schváleno",
  "settings.refReqFactsActiveLeaseCount":
    "Kolik titulů tento žadatel aktuálně drží na výpůjčku",
  "settings.refReqFactsDaysSinceLastRequest":
    "Kolik dní uplynulo od poslední žádosti tohoto žadatele",
  "settings.refReqFactsLibraryTitleCount":
    "Kolik titulů cílová knihovna obsahuje",
  "settings.refReqFactsSeasonCount": "Kolik sérií seriál má, u seriálů",
  "settings.refReqFactsEpisodeCount":
    "Kolik běžných epizod seriál má, u seriálů",
  "settings.refReqFactsAiredEpisodeCount":
    "Kolik z těchto epizod bylo odvysíláno do dne vyhodnocení",
  "settings.refReqFactsUnairedEpisodeCount":
    "Kolik z těchto epizod ještě nebylo odvysíláno",
  "settings.refReqFactsNextEpisodeAirDate": "Kdy se vysílá další epizoda",
  "settings.refReqFactsTheatricalReleaseDate":
    "Datum uvedení v kinech, u filmů",
  "settings.refReqFactsDigitalReleaseDate": "Datum digitálního vydání, u filmů",
  "settings.refReqFactsPhysicalReleaseDate": "Datum vydání na nosiči, u filmů",
  "settings.refReqFactsHomeReleaseAvailable":
    "Zda film vyšel digitálně nebo na nosiči",
  "settings.refReqFactsDaysUntilRelease": "Dny do prvního vydání filmu",
  "settings.refReqFactsOtherRequesterCount":
    "Kolik dalších členů o tento titul požádalo",
  "settings.refReqFactsPendingByOtherRequester":
    "Zda čeká žádost jiného člena o tento titul",
  "settings.refReqFactsOnRequesterWatchlist":
    "Zda je titul na vlastním seznamu ke zhlédnutí žadatele",
  "settings.refReqFactsRequesterWatchlistDays":
    "Jak dlouho je titul na seznamu ke zhlédnutí žadatele",
  "settings.refReqFactsListExcluded":
    "Zda se na titul vztahuje vyloučení ze seznamu",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "Kolik titulů přidaly žádosti tohoto žadatele do cílové knihovny",
  "settings.refReqFactsStorageRootId":
    "Kořenová složka, do které by se titul uložil",
  "settings.refReqFactsStorageAvailableBytes":
    "Volné místo na tomto kořeni, v bajtech",
  "settings.refReqFactsStorageTotalBytes":
    "Celková velikost souborového systému kořene, v bajtech",
  "settings.refReqFactsStorageAvailablePercent":
    "Volné místo na tomto kořeni, v procentech",
  "settings.refReqSectionCertifications":
    "— Jedna položka na certifikaci v input.facts.certifications",
  "settings.refReqCertCountry": "Země, kde byla certifikace vydána",
  "settings.refReqCertValue": "Samotná certifikace (například PG-13)",
  "settings.refReqCertSource": "Odkud certifikace pochází",
  "settings.refReqSectionObservations":
    "— Stejná fakta jako úplné obálky, pro pravidla, která potřebují rozlišit chybějící od neznámého nebo přečíst důvod. Čtení faktu zde vyřazuje daný fakt z automatického pozdržení: přebíráte odpovědnost za trojhodnotovou odpověď.",
  "settings.refReqObsStatus":
    "known, absent nebo unknown. absent znamená, že zdroj odpověděl a hodnota neexistuje; unknown znamená, že to Scryer nedokázal zjistit. Otestujte toto před čtením value – neznámý fakt se nikdy nepřevádí na false, 0 ani prázdný řetězec.",
  "settings.refReqObsObservedAt":
    "Kdy byla hodnota zjištěna, pokud zdroj čas zaznamenal",
  "settings.refReqObsReason":
    "Stabilní strojový kód vysvětlující, proč je fakt neznámý nebo proč chybějící fakt nemá hodnotu",
  "settings.refReqSectionObsCertifications":
    "— Jedna položka na certifikaci v input.observations.certifications.value",
  "settings.refReqFactsAgeRatingValue":
    "Minimální věk daný certifikací; chybí s důvodem no_certification, pokud metadata žádnou neobsahují",
  "settings.refReqFactsCertificationsValue":
    "Jedna položka na certifikaci; viz input.observations.certifications.value[] níže",
  "settings.refReqFactsCertificationLabelValue":
    "Americké certifikační označení; chybí, pokud metadata neobsahují žádnou americkou certifikaci",
  "settings.refReqFactsCertificationRankValue":
    "Totéž označení jako číslo, od nejnižšího; chybí, pokud je označení takové, které Scryer neřadí",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "True, pokud Common Sense Media doporučuje titul pro jeho věkovou skupinu",
  "settings.refReqFactsGenresValue":
    "Názvy žánrů, bez duplicit; prázdný seznam, pokud metadata žádné nejmenují",
  "settings.refReqFactsCanonicalTagKeysValue":
    "Kanonické klíče štítků, bez duplicit",
  "settings.refReqFactsThemesValue": "Názvy témat, bez duplicit",
  "settings.refReqFactsIsAdultValue":
    "True, pokud metadata označují titul jako obsah pro dospělé",
  "settings.refReqFactsRatingValue": "Kombinované hodnocení jako číslo",
  "settings.refReqFactsRatingsBySourceValue":
    "Objekt podle názvu zdroje, kde každá hodnota je hodnocení daného zdroje",
  "settings.refReqFactsTmdbVoteAverageValue":
    "Průměrné hodnocení TMDB jako číslo",
  "settings.refReqFactsTmdbVoteCountValue":
    "Z kolika hlasů se ten průměr skládá",
  "settings.refReqFactsPopularityValue": "Skóre popularity jako číslo",
  "settings.refReqFactsRuntimeMinutesValue": "Délka v celých minutách",
  "settings.refReqFactsOriginalLanguageValue": "Původní jazyk jako kód",
  "settings.refReqFactsCountryValue": "Země původu",
  "settings.refReqFactsNetworkValue": "Název sítě",
  "settings.refReqFactsStudioValue": "Název studia",
  "settings.refReqFactsContentStatusValue":
    "Řetězec stavu obsahu od poskytovatele",
  "settings.refReqFactsReleaseDateValue":
    "Datum vydání tak, jak jej uvádí zdroj, ve formátu RFC3339 nebo YYYY-MM-DD",
  "settings.refReqFactsFirstAiredValue":
    "Datum prvního vysílání tak, jak jej uvádí zdroj, ve formátu RFC3339 nebo YYYY-MM-DD",
  "settings.refReqFactsReleaseAgeDaysValue":
    "Celé dny od vydání nebo prvního vysílání",
  "settings.refReqFactsAwardCountValue":
    "Počet zaznamenaných ocenění; potvrzená nula, pokud žádná nejsou",
  "settings.refReqFactsAwards":
    "Každé ocenění, které titul získal; viz input.facts.awards[] níže",
  "settings.refReqFactsAwardsValue":
    "Jedna položka na získané ocenění; známý prázdný seznam, pokud žádné nezískal. Viz input.observations.awards.value[] níže",
  "settings.refReqSectionAwards":
    "— Jedna položka na získané ocenění v input.facts.awards",
  "settings.refReqSectionObsAwards":
    "— Jedna položka na získané ocenění v input.observations.awards.value",
  "settings.refReqAwardName": "Název ocenění",
  "settings.refReqAwardId": "ID ocenění ve Wikidatech (například Q102427)",
  "settings.refReqAwardYear": "Rok získání ocenění, pokud je znám",
  "settings.refReqAwardRecipient":
    "Kdo ho získal: samotný titul, nebo osoba, která ho za titul získala",
  "settings.refReqAwardRecipientId": "ID příjemce ve Wikidatech",
  "settings.refReqAwardGivenTo":
    "work, pokud ho získal titul, person, pokud ho za titul získala osoba",
  "settings.refReqFactsQualityProfileTiersValue":
    "Názvy úrovní ve zvoleném profilu, v pořadí profilu",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "Nejvyšší svislé rozlišení, které profil povoluje, v pixelech",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "True, pokud profil pokračuje v upgradech i po prvním stažení",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "Identifikátory knihoven, které už titul obsahují; prázdný seznam, pokud žádná",
  "settings.refReqFactsPreviousRequestCountValue":
    "Počet dřívějších žádostí libovolného žadatele o tento titul",
  "settings.refReqFactsPreviouslyDeniedValue":
    "True, pokud byla jedna z dřívějších žádostí zamítnuta",
  "settings.refReqFactsPreviouslyApprovedValue":
    "True, pokud byla jedna z dřívějších žádostí schválena",
  "settings.refReqFactsPendingRequestCountValue":
    "Počet žádostí tohoto žadatele, které stále čekají na rozhodnutí",
  "settings.refReqFactsApprovedLast30dValue":
    "Počet schválených za posledních třicet dní, měřeno vůči času vyhodnocení",
  "settings.refReqFactsDeniedLast30dValue":
    "Počet zamítnutých za posledních třicet dní, měřeno vůči času vyhodnocení",
  "settings.refReqFactsTotalApprovedValue":
    "Počet žádostí tohoto žadatele, které byly kdy schváleny",
  "settings.refReqFactsActiveLeaseCountValue":
    "Počet titulů, které tento žadatel aktuálně drží na výpůjčku, včetně spících výpůjček",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "Celé dny od předchozí žádosti žadatele; chybí s důvodem no_previous_request, pokud je toto jeho první",
  "settings.refReqFactsLibraryTitleCountValue":
    "Počet titulů v cílové knihovně",
  "settings.refReqFactsSeasonCountValue":
    "Počet sérií; u filmu chybí s důvodem not_a_series, neznámý s důvodem metadata_unavailable, pokud žádost nenese tvar seriálu",
  "settings.refReqFactsEpisodeCountValue":
    "Počet běžných epizod; chybí a je neznámý stejně jako season_count",
  "settings.refReqFactsAiredEpisodeCountValue":
    "Epizody odvysílané v době žádosti a ty naplánované nejpozději na den vyhodnocení",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count minus aired_episode_count, nikdy méně než nula",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "YYYY-MM-DD první epizody po dni vyhodnocení; chybí s důvodem no_scheduled_episode, pokud žádná není naplánována",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "YYYY-MM-DD; chybí s důvodem no_theatrical_release_date, pokud žádné není, s důvodem not_a_movie u seriálu; neznámé s důvodem not_yet_collected nebo metadata_unavailable, pokud data nebyla získána",
  "settings.refReqFactsDigitalReleaseDateValue":
    "YYYY-MM-DD; chybí s důvodem no_digital_release_date, pokud žádné není; jinak jako theatrical_release_date",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "YYYY-MM-DD; chybí s důvodem no_physical_release_date, pokud žádné není; jinak jako theatrical_release_date",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "True, pokud je digitální nebo fyzické datum nejpozději v den vyhodnocení",
  "settings.refReqFactsDaysUntilReleaseValue":
    "Celé dny do nejbližšího známého data; chybí s důvodem already_released, jakmile vyšel, nebo no_release_date, pokud žádné datum není známo",
  "settings.refReqFactsOtherRequesterCountValue":
    "Počet různých dalších žadatelů; neznámý s důvodem catalog_unavailable, pokud Scryer nemohl přečíst své žádosti",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "True, pokud žádost jiného člena stále čeká na rozhodnutí; neznámé jako u other_requester_count",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "True, pokud titul obsahuje synchronizovaný seznam ke zhlédnutí, který žadatel propojil; chybí s důvodem no_watchlist_linked, pokud žádný nepropojil; neznámé s důvodem watchlist_not_synced, watchlist_stale nebo list_store_unreadable, pokud seznamům nelze věřit",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "Celé dny od chvíle, kdy se tam poprvé objevil; chybí s důvodem not_on_a_watchlist, pokud na žádném není; jinak jako on_requester_watchlist",
  "settings.refReqFactsListExcludedValue":
    "True, pokud titul uvádí vyloučení pro všechny seznamy nebo pro seznam za touto žádostí; neznámé s důvodem list_exclusions_unavailable, pokud je nelze přečíst",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "Počet titulů v cílové knihovně vytvořených ze žádostí tohoto žadatele; neznámý s důvodem requester_titles_unavailable, pokud je nelze spočítat",
  "settings.refReqFactsStorageRootIdValue":
    "Identifikátor výchozího kořene knihovny, nebo jejího prvního kořene; neznámý s důvodem storage_root_unavailable, pokud knihovna žádný nemá",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Volné bajty při posledním měření kořene, nejvýš před deseti minutami; observed_at uvádí kdy. Neznámé, nikdy nula, s důvodem storage_not_sampled, storage_sample_stale nebo storage_capacity_unavailable",
  "settings.refReqFactsStorageTotalBytesValue":
    "Celkové bajty ze stejného měření; neznámé jako u storage_available_bytes",
  "settings.refReqFactsStorageAvailablePercentValue":
    "Volné bajty krát 100 děleno celkovými bajty, ze stejného měření; neznámé jako u storage_available_bytes",
  "move.dialogTitle": "Přesunout tituly",
  "move.destinationLibrary": "Cílová knihovna",
  "move.destinationRoot": "Cílový kořen",
  "move.destinationRootPlaceholder": "Vyberte kořen",
  "move.actionHeading": "Přesunout do…",
  "move.actionDescription":
    "Přesunout soubory tohoto titulu do jiné kořenové složky nebo do jiné knihovny.",
  "move.actionButton": "Přesunout do…",
  "move.kindRootHeading": "Přesunout do jiného kořene",
  "move.kindLibraryHeading": "Přesunout do jiné knihovny",
  "move.noOtherRoots":
    "Tato knihovna nemá žádnou jinou kořenovou složku, kam přesunout. Přidejte ji do knihovny, nebo přesuňte titul do jiné knihovny.",
  "move.back": "Zpět",
  "move.next": "Další",
  "move.destinationNoSelection": "Nejsou vybrány žádné tituly.",
  "move.destinationMixedSourceLibraries":
    "Výběr zahrnuje více knihoven; přesouvejte po jedné knihovně.",
  "move.destinationCrossLibraryNotice":
    "Tyto tituly opustí svou současnou knihovnu a stanou se součástí {{library}}.",
  "move.transferIntoLibrary": "Přesouvá se do {{library}}.",
  "move.sameNameWarning":
    "{{library}} už má titul s názvem „{{title}}“. Scryer tituly podle jména nikdy neslučuje, takže po tomto přesunu budou existovat dva tituly se stejným názvem.",
  "move.ambiguousDestinationHelp":
    "Několik titulů v cílové knihovně sdílí identitu tohoto titulu a Scryer mezi nimi nebude hádat. Nejdřív vyřešte identitu v cílové knihovně, pak tento titul přesuňte znovu.",
  "move.ambiguousCandidateShared": "Sdílí {{identities}}",
  "move.mergeStatement":
    "Slučuje se s „{{title}}“. Oba se stanou jedním titulem: identita tohoto titulu se pohltí a vyhrává nastavení titulu „{{title}}“.",
  "move.mergeSummaryHeading": "Co toto sloučení udělá",
  "move.mergeNoDetails": "Toto sloučení nepřenáší nic dalšího.",
  "move.mergeBlockedHeading":
    "Toto sloučení nelze provést: tyto záznamy nelze přenést.",
  "move.mergeCarried":
    "Přenese se mediálních souborů: {{files}} a záznamů historie: {{history}}.",
  "move.mergeDropped":
    "S tímto titulem zanikne dalších záznamů (štítky, žádosti, stav získávání): {{count}}.",
  "move.mergeRoleChangesHeading":
    "Souborů, které se stanou dalšími kopiemi: {{demotions}}",
  "move.mergeRoleChangesHeadingPlain": "Role souborů",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "„{{title}}“ už má pro tyto epizody hlavní soubor. Příchozí soubory se ponechají jako další kopie a nic stávajícího se nenahradí.",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "„{{title}}“ už má hlavní soubor. Příchozí soubor se ponechá jako další kopie a nic stávajícího se nenahradí.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "Jiný soubor v tomto přesunu už je pro tyto epizody hlavní, takže tyto se ponechají jako další kopie.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "Jiný soubor v tomto přesunu už je hlavní, takže tento se ponechá jako další kopie.",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "Tyto soubory jsou zde uvedeny pod dvěma epizodami, které jsou v cíli jednou epizodou. Tam je každý uveden jednou.",
  "move.mergeRoleUnnamedFile": "soubor {{id}}",
  "move.catalogOnlyFastPath":
    "Tyto tituly nemají žádné soubory na disku, takže jde jen o změnu v katalogu: nic se nepřesouvá a žádný režim není potřeba.",
  "move.selectDestinationPrompt": "Vyberte cílový kořen pro zobrazení plánu.",
  "move.previewLoading": "Shromažďují se všechny informace...",
  "move.gatheringInfo": "Shromažďují se všechny informace...",
  "move.methodManaged": "Scryer přesune soubory",
  "move.methodManual": "Soubory přesunu sám/sama",
  "move.manualLoading": "Načítají se pokyny ke složce...",
  "move.manualInstructions":
    "Přesuňte soubory a pak se vraťte a klikněte na Další.",
  "move.changeDestination": "Změnit cíl",
  "move.manualMappingChanged":
    "Umístění v katalogu se změnila. Před opětovným kliknutím na Další zkontrolujte aktualizované složky.",
  "move.manualStructure":
    "Použijte cílové složky níže, zachovejte názvy souborů a relativní adresáře. Další aktualizuje katalog a spoléhá na to, že jste soubory přesunuli; Scryer je nebude kontrolovat ani měnit.",
  "move.manualSource": "Aktuální složka",
  "move.manualDestination": "Přesunout do složky",
  "move.retryInstructions": "Znovu načíst pokyny",
  "move.previewFailed": "Náhled přesunu se nezdařil.",
  "move.planChanged":
    "Plán se od vašeho náhledu změnil. Před potvrzením zkontrolujte nový plán.",
  "move.rePreview": "Znovu zobrazit náhled",
  "move.summaryTitles": "Tituly",
  "move.summaryFiles": "Soubory",
  "move.summarySize": "Celková velikost",
  "move.sampledItems": "ukázka",
  "move.blockedHeading": "Titulů, které se zatím nemohou přesunout: {{count}}",
  "move.blockedHelp":
    "Zrušte jejich výběr, aby se přesunuly ostatní, nebo počkejte, až jejich práce skončí.",
  "move.deselect": "Zrušit výběr",
  "move.deselectedCount": "Titulů odebraných z tohoto přesunu: {{count}}.",
  "move.restoreSelection": "Obnovit výběr",
  "move.titleFileSummary": "Souborů: {{files}} · {{size}}",
  "move.freeSpaceRequired":
    "Na cíli je potřeba {{required}}; volno {{available}}.",
  "move.freeSpaceUnknown": "neznámé",
  "move.freeSpaceInsufficient": "Cíl nemá dost volného místa.",
  "move.startRefusedNoSpace":
    "Cíl nemá pro tento přesun dost volného místa. Uvolněte místo nebo přesuňte méně titulů a zkuste to znovu.",
  "move.freeSpaceNotProbed": "Objem cíle se nepodařilo změřit.",
  "move.freeSpaceRecycleOtherVolume":
    "Koš je na jiném svazku a potřebuje {{required}}.",
  "move.typedConfirmationPrompt": "Pro potvrzení napište frázi",
  "move.confirm": "Spustit přesun",
  "move.startFailed": "Spuštění přesunu se nezdařilo.",
  "move.operationLoading": "Načítá se operace…",
  "move.operationLoadFailed": "Načtení operace se nezdařilo.",
  "move.operationMissing": "Tato operace už neexistuje.",
  "move.operationProgress": "Tituly {{titles}} · Soubory {{files}} · {{bytes}}",
  "move.transferShowMore": "Zobrazit více",
  "move.groupShowing": "Zobrazeno {{shown}} z {{total}}",
  "move.groupShowMore": "Zobrazit dalších {{count}}",
  "move.transferFilesForTitle": "Zobrazit soubory pro {{title}}",
  "move.transferFilePath": "Soubor",
  "move.transferCopyProgress": "Umístění",
  "move.transferPlacementAwaitingComparison": "Čeká se na porovnání",
  "move.transferVerifyProgress": "Ověřování",
  "move.transferNoFiles": "Pro tento titul nejsou žádné přenosy souborů.",
  "move.transferFileState.QUEUED": "Ve frontě",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "Čeká se na úložiště · kontrola každé 2 min",
  "move.transferFileState.DUPLICATE": "Duplicita (bez kopie)",
  "move.transferFileState.MOVING": "Přesouvá se",
  "move.transferFileState.VERIFYING": "Ověřuje se",
  "move.transferFileState.COMPARING": "Porovnávají se soubory",
  "move.transferFileState.RECORDING": "Zaznamenávání výsledku",
  "move.transferFileState.DONE": "Hotovo",
  "move.transferFileState.FAILED": "Chyba",
  "move.transferFileState.BLOCKED": "Blokováno",
  "move.transferFileState.CANCELED": "Zrušeno",
  "move.transferFileState.NOT_PROCESSED": "Nezpracováno",
  "move.transferShowLess": "Zobrazit méně",
  "move.transferOverallProgress": "Celkový průběh",
  "move.transferEstimating": "Odhaduje se…",
  "move.transferDisconnected": "Znovu se připojuje…",
  "move.transferEta": "Zbývá přibližně {{minutes}} min",
  "move.transferColumnTitle": "Titul",
  "move.transferColumnStatus": "Stav",
  "move.transferColumnFiles": "Soubory hotovo/celkem",
  "move.transferColumnCurrentFile": "Aktuální soubor",
  "move.transferColumnProgress": "Průběh",
  "move.transferRange": "{{from}}–{{to}} z {{total}}",
  "move.transferPrevious": "Předchozí",
  "move.transferNext": "Další",
  "move.transferActive": "{{copying}} se přesouvá · {{verifying}} se ověřuje",
  "move.transferActiveRecording":
    "přesouvání {{copying}} · ověřování {{verifying}} · zaznamenávání {{recording}}",
  "move.transferTitleRecording": "Zaznamenávání výsledků",
  "move.transferDetailPending": "Žádné další podrobnosti nejsou k dispozici.",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst": "{{from}} deduplikováno vůči {{to}}",
  "move.cancelAction": "Zrušit operaci",
  "move.cancelRequested":
    "Zrušení požadováno; probíhající práce se bezpečně dokončí.",
  "move.cancelNotPossible": "Tato operace už skončila.",
  "move.cancelFailed": "Požadavek na zrušení se nezdařil.",
  "move.cancelDraining": "Dokončuje se probíhající práce",
  "move.resumeAction": "Obnovit",
  "move.resumeRequested":
    "Obnovuje se od posledního ověřeného kontrolního bodu.",
  "move.resumeNotPossible": "Tuto operaci nelze obnovit.",
  "move.resumeFailed": "Obnovení operace se nezdařilo.",
  "move.retryAction": "Zkusit znovu",
  "move.retryRequested":
    "Zkouší se znovu od posledního ověřeného kontrolního bodu.",
  "move.retryNotPossible": "Tuto operaci nelze zkusit znovu.",
  "move.retryFailed": "Opakování operace se nezdařilo.",
  "move.abandonAction": "Opustit",
  "move.abandonRequested":
    "Opuštěno. Jeho tituly a kořeny se uvolní; dokončené tituly zůstanou nezměněné a Zkusit znovu přesune zbytek, jakmile se úložiště vrátí.",
  "move.abandonNotPossible": "Tato operace se již zastavila.",
  "move.abandonFailed": "Opuštění operace se nezdařilo.",
  "move.stalledNoRunner": "Žádný běžec",
  "move.stalledGuidance":
    "Na této operaci nepracuje žádný běžec. Pokud se úložiště vrátilo, stiskněte Obnovit. Pokud se nevrátí, stiskněte Opustit, abyste uvolnili jeho tituly a kořeny; poté bude k dispozici Zkusit znovu.",
  "move.planAgainAction": "Naplánovat znovu",
  "move.planAgainTitleAction": "Naplánovat tento titul znovu",
  "move.planAgainFailed": "Dialog pro přesun se nepodařilo otevřít.",
  "move.planAgainCatalogBlocked":
    "Titulů mimo Naplánovat znovu: {{count}}. Po ověření souborů se u nich nedokončila aktualizace katalogu; Zkusit znovu ji dokončí.",
  "move.reason.ownership_conflict":
    "Některé z těchto titulů nebo kořenů stále vlastní jiná operace. Počkejte, až skončí (nebo ji zrušte), a zkuste to znovu.",
  "move.reason.storage_error":
    "Soubor se nepodařilo přečíst nebo zapsat. Ze zdroje nebylo nic odebráno. Opravte problém s úložištěm (volné místo, oprávnění, připojení disku) a zkuste to znovu; již ověřené soubory se znovu nekopírují.",
  "move.reason.verification_mismatch":
    "Zkopírovaný soubor neodpovídal zdroji. Zdroj zůstává nedotčen a kopii nelze považovat za důvěryhodnou. Zkuste to znovu; pokud stejný soubor selže znovu, zkontrolujte cílový disk.",
  "move.reason.stale_plan":
    "Po pořízení náhledu se v plánu něco změnilo. Dokončené tituly jsou v pořádku. Naplánujte přesun znovu, abyste pokračovali s aktuálním náhledem.",
  "move.reason.merge_unavailable":
    "Tento titul se již nemůže sloučit se svým cílem. Opravte cílový titul (nebo ho odeberte z výběru) a naplánujte přesun znovu.",
  "move.reason.catalog_write_failed":
    "Soubory byly zkopírovány a ověřeny, ale aktualizace katalogu selhala. Ze zdroje nebylo nic odebráno. Zkuste to znovu, aby se aktualizace katalogu dokončila; pro tento titul neplánujte nový přesun, dokud se nezdaří.",
  "move.reason.source_cleanup_failed":
    "Přesun se dokončil, ale starou kopii se nepodařilo odebrat. Zkuste to znovu, nebo potvrďte, že titul přehrává z nového umístění, a starou složku smažte sami.",
  "move.reason.stranded":
    "Tato operace byla přijata, ale nikdy se nespustila. Zkuste to znovu, nebo naplánujte přesun znovu.",
  "move.reason.canceled":
    "Zrušeno na hranici titulu. Dokončené tituly zůstávají beze změny; zkuste to znovu a dokončete zbytek.",
  "move.reason.abandoned":
    "Opuštěno. Dokončené tituly zůstávají beze změny. Zkuste to znovu, jakmile bude úložiště zase dostupné.",
  "move.reason.root_unavailable":
    "Kořen, který tato operace potřebuje, není dostupný. Pokračujte, až bude znovu připojen, nebo operaci opusťte a uvolněte její tituly.",
  "move.class.ROOT_MOVE": "Přesun do cílového kořene",
  "move.class.CROSS_LIBRARY_TRANSFER": "Přesun do jiné knihovny",
  "move.class.CATALOG_ONLY": "Pouze katalog (žádné soubory na disku)",
  "move.class.NO_OP": "Již v cíli",
  "move.class.NEEDS_RESOLUTION": "Vyžaduje rozhodnutí",
  "move.class.INCOMPATIBLE": "Tam nelze přejít",
  "move.planKind.MOVE": "Přesuny",
  "move.planKind.RENAME": "Přejmenování",
  "move.planKind.MERGE": "Sloučení",
  "move.planKind.DEDUP": "Může se sloučit s identickými soubory",
  "move.planKind.CATALOG_CHANGE": "Změny katalogu",
  "move.planKind.ROLE_CHANGE": "Změny role",
  "move.planKind.NO_OP": "Beze změny",
  "move.planKind.BLOCKED": "Blokováno",
  "move.planKind.UNMANAGED_CONTENT": "Nespravovaný obsah",
  "move.planKind.WARNING": "Upozornění",
  "move.operationState.QUEUED": "Ve frontě",
  "move.operationState.PREPARING": "Příprava",
  "move.operationState.MOVING": "Přesouvá se",
  "move.operationState.VERIFYING": "Ověřuje se",
  "move.transferDismiss": "Zavřít",
  "move.operationState.RECONCILING": "Dokončuje se",
  "move.operationState.CLEANING_UP": "Dokončuje se",
  "move.operationState.COMPLETED": "Dokončeno",
  "move.operationState.COMPLETED_WITH_WARNINGS": "Dokončeno s upozorněními",
  "move.operationState.CANCELED": "Zrušeno",
  "move.operationState.FAILED": "Selhalo",
  "move.checkpointState.PENDING": "Čeká",
  "move.checkpointState.MOVING": "Přesouvá se",
  "move.checkpointState.VERIFYING": "Ověřuje se",
  "move.checkpointState.RECONCILING": "Dokončuje se",
  "move.checkpointState.CLEANING_UP": "Dokončuje se",
  "move.checkpointState.COMPLETED": "Dokončeno",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "Dokončeno s upozorněními",
  "move.checkpointState.SKIPPED": "Přeskočeno",
  "move.checkpointState.BLOCKED": "Blokováno",
  "move.checkpointState.FAILED": "Selhalo",
  "move.operationType.TITLE_FOLDER_RECOVERY":
    "Obnova složky titulu (originály zachovány)",
  "move.operationType.FOLDER_REASSIGNMENT": "Přiřazení složky",
  "move.operationType.ROOT_MOVE": "Přesun kořene",
  "move.operationType.ROOT_CHANGE": "Změna kořene",
  "move.operationType.ROOT_CONSOLIDATION": "Sloučení kořenů",
  "move.operationType.CROSS_LIBRARY_TRANSFER": "Přesun mezi knihovnami",
  "move.toastPreparing": "Příprava…",
  "move.toastTitlesProgress": "Tituly: {{current}} / {{total}}",
  "move.toastDoneSubtitle": "Přesun dokončen · titulů: {{count}}",
  "move.toastWarningsSubtitle": "Dokončeno s upozorněními · titulů: {{count}}",
  "move.toastWarningsChip":
    "Některé tituly je potřeba zkontrolovat v Aktivitě.",
  "move.toastFailedSubtitle": "Přesun selhal",
  "move.toastCanceledSubtitle": "Přesun zrušen",
  "move.startedHeading": "Přesun byl zahájen. Sledujte ho v Aktivitě.",
  "move.viewInActivity": "Zobrazit v Aktivitě",
  "rootChange.rowAction": "Změnit kořen",
  "rootChange.unavailableWhileUnsaved":
    "Nejprve uložte nebo zahoďte neuložené úpravy kořene.",
  "rootChange.dialogTitle": "Změnit kořen",
  "rootChange.dialogDescription":
    "Vše na {path} se přesune. Operace nad celým kořenem nemůže žádný titul vynechat.",
  "rootChange.destinationHeading": "Kam tento kořen přesunout",
  "rootChange.destinationNewPath": "Nová cesta",
  "rootChange.destinationNewPathHelp":
    "Kořen si zachová svou identitu i přiřazení titulů; mění se jen jeho cesta.",
  "rootChange.destinationExistingRoot": "Jiný kořen této knihovny",
  "rootChange.destinationExistingRootHelp":
    "Tento kořen se sloučí do vybraného kořene a jeho konfigurace zaniká.",
  "rootChange.destinationNoOtherRoots":
    "Tato knihovna nemá žádný jiný kořen, do kterého by se dalo sloučit.",
  "rootChange.destinationPathPlaceholder": "/mnt/new-disk/movies",
  "rootChange.planChanged":
    "Plán se od náhledu změnil. Před potvrzením si vytvořte nový náhled.",
  "rootChange.previewFailed":
    "Náhled této změny kořene se nepodařilo zobrazit.",
  "rootChange.previewing": "Čte se celý kořen.",
  "rootChange.preview": "Náhled",
  "rootChange.confirm": "Spustit",
  "rootChange.startFailed": "Tuto změnu kořene se nepodařilo spustit.",
  "rootChange.startedHeading":
    "Změna kořene byla zahájena. Sledujte ji v Aktivitě.",
  "rootChange.viewInActivity": "Zobrazit v Aktivitě",
  "rootChange.identityKeepsRoot":
    "Tento kořen si zachová svou identitu i všech svých {titles} přiřazení titulů.",
  "rootChange.identityKeepsDefault": "Zůstane výchozím kořenem této knihovny.",
  "rootChange.identityLosesDefault":
    "Už nebude výchozím kořenem této knihovny.",
  "rootChange.consolidationStatement":
    "Všech {titles} titulů na tomto kořeni se přesune na vybraný kořen.",
  "rootChange.consolidationRetiresConfiguration":
    "Konfigurace zdrojového kořene zanikne, jakmile vše doputuje na místo a dokončí se veškeré odstraňování do koše.",
  "rootChange.defaultTransfers":
    "Cílový kořen se stane výchozím pro tuto knihovnu, takže nový obsah bude přibývat tam.",
  "rootChange.defaultStays": "Výchozí kořen této knihovny se nemění.",
  "rootChange.accountingHeading": "Každý titul na tomto kořeni",
  "rootChange.accountingAssigned": "Přiřazeno",
  "rootChange.accountingRelocating": "Přesouvá se",
  "rootChange.accountingCatalogOnly": "Pouze katalog",
  "rootChange.accountingBlocked": "Blokováno",
  "rootChange.accountingDoesNotClose":
    "Počty nesouhlasí s celkovým součtem. Tento plán nepotvrzujte.",
  "rootChange.blockedTitlesHeading":
    "{count} titulů se nemůže do této operace zapojit.",
  "rootChange.blockedTitlesNoExclude":
    "Opravte je před zahájením. Operace nad celým kořenem nemůže žádný titul vynechat.",
  "rootChange.groupsHeading": "Co toto sloučení provede",
  "rootChange.group.movingIntoUnusedFolders": "Do volných složek",
  "rootChange.group.mergingWithDestinationTitles": "Slučuje se",
  "rootChange.group.folderNameCollisions": "Název složky je obsazen",
  "rootChange.group.mediaCollisions": "Název média je obsazen",
  "rootChange.group.dedupEligibleFiles": "Mohou být identické",
  "rootChange.group.companionCollisions":
    "Název doprovodného souboru je obsazen",
  "rootChange.group.untrackedSourceEntries": "Nesledováno u zdroje",
  "rootChange.renamedFoldersHeading": "Složky, kterým se změní název",
  "rootChange.renamedFoldersSampled": "Zde je uveden jen výpis prvních složek.",
  "rootChange.contentHeading": "Co se na tomto kořeni nachází",
  "rootChange.contentManaged": "Sledovaná média",
  "rootChange.contentCompanions": "Doprovodné soubory",
  "rootChange.contentUnknown": "Nevysvětleno",
  "rootChange.contentSampled": "Zde je uveden jen výpis prvních položek.",
  "rootChange.unknownContentHelp":
    "{bytes} obsahu nic nesleduje. Nikdy se nepřesune ani nesmaže a nadále drží staré umístění obsazené.",
  "rootChange.retirementHeading": "Staré umístění poté",
  "rootChange.retirementEmptyDirectoriesOnly":
    "Odebrány budou jen prázdné adresáře: {count} z nich.",
  "rootChange.retirementVerificationFirst":
    "U zdroje se nic neodebere, dokud se neověří kopie v cíli.",
  "rootChange.retirementRetainedHeading": "Ponecháno na místě i s obsahem:",
  "rootChange.retirementBlockedHeading":
    "Staré umístění zůstane, dokud se nevyřeší toto:",
  "rootChange.retirementPermitted":
    "Nic nebrání tomu, aby staré umístění zaniklo.",
  "rootChange.verificationStatement":
    "{files} souborů ({bytes}) se v cíli plně ověří, než se cokoli u zdroje odstraní do koše.",
  "rootChange.insufficientSpace": "Cíl nemá dostatek místa – chybí {required}.",
  "rootChange.typedConfirmationPrompt": "Pro potvrzení napište danou frázi",
  "rootChange.reason.root_identity_retained":
    "Kořen si zachová svou identitu; mění se jen jeho cesta.",
  "rootChange.reason.catalog_only_root_change":
    "Žádné sledované soubory, jde tedy jen o přeřazení v katalogu.",
  "rootChange.reason.title_blocked_for_root_change":
    "Tento titul se zatím nemůže do změny kořene zapojit.",
  "rootChange.reason.unknown_root_content":
    "Obsah na kořeni, za který žádný titul neodpovídá.",
  "rootChange.reason.source_retirement_blocked":
    "Staré umístění zatím nelze zrušit.",
  "rootChange.reason.file_outside_title_folder":
    "Sledovaný soubor, který leží mimo složku svého titulu.",
  "rootChange.reason.hardlinked_source":
    "Zdrojový soubor má další pevné odkazy, které se při přesunu nepřenesou.",
  "rootChange.reason.roots_consolidated":
    "Každý titul na tomto kořeni se přesune na cílový kořen.",
  "rootChange.reason.default_root_transferred":
    "Cílový kořen se stane výchozím pro tuto knihovnu.",
  "rootChange.reason.moves_into_unused_folder":
    "Přesune se do složky, kterou nic neobsazuje.",
  "rootChange.reason.merges_with_destination_title":
    "Slučuje se s cílovým titulem, se kterým sdílí identitu.",
  "rootChange.reason.folder_name_uniqued":
    "Název složky je v cíli obsazen, proto se tato přejmenuje.",
  "rootChange.reason.catalog_only_consolidation":
    "Žádné sledované soubory, jde tedy jen o přeřazení v katalogu.",
  "rootChange.reason.destination_folder_exists": "Cílová složka už existuje.",
  "rootChange.retirementBlocker.blocked_titles":
    "Některé tituly se nemohou do operace zapojit.",
  "rootChange.retirementBlocker.unexplained_source_content":
    "Obsah u zdroje, za který nic neodpovídá.",
  "rootChange.refusal.root_change_path_not_absolute":
    "Zadejte absolutní cestu.",
  "rootChange.refusal.root_change_paths_overlap":
    "Nová cesta leží uvnitř staré, nebo naopak.",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "Tento kořen je symbolický odkaz. Nejprve ho nasměrujte na skutečný adresář.",
  "rootChange.refusal.root_change_source_root_unavailable":
    "Tento kořen teď není čitelný, takže jeho obsah nelze naplánovat.",
  "rootChange.refusal.root_change_destination_not_empty":
    "Nová cesta už obsahuje data. Zvolte prázdný nebo nový adresář.",
  "rootChange.refusal.root_change_destination_parent_missing":
    "Nadřazený adresář nové cesty neexistuje.",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "Tato cesta je už nastavena jako kořen jiné knihovny.",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "Tato cesta se překrývá s vlastním košem: nesmí ho obsahovat ani v něm ležet.",
  "rootChange.refusal.root_change_mode_not_supported":
    "Změna kořene vždy soubory přesune; možnost „soubory už tam jsou“ zde není nabízena.",
  "rootChange.refusal.root_consolidation_path_not_absolute":
    "Zadejte absolutní cestu.",
  "rootChange.refusal.root_consolidation_same_root":
    "Kořen nelze sloučit sám se sebou.",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "Jeden z těchto kořenů leží uvnitř druhého.",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "Tento kořen je symbolický odkaz. Nejprve ho nasměrujte na skutečný adresář.",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "Tento kořen teď není čitelný, takže jeho obsah nelze naplánovat.",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "Cílový kořen teď není čitelný, takže jeho stávající obsah nelze zohlednit.",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    "Sloučení vždy soubory přesune; možnost „soubory už tam jsou“ zde není nabízena.",
  "indexerSearch.queryPlaceholder": "Hledat vydání ve všech indexerech…",
  "indexerSearch.scope.indexers": "Indexery",
  "indexerSearch.scope.indexersAll": "Všechny ({{count}})",
  "indexerSearch.scope.indexersSome": "Vybráno: {{count}}",
  "indexerSearch.scope.indexersAllOption": "Všechny indexery",
  "indexerSearch.scope.categories": "Kategorie",
  "indexerSearch.advanced": "Pokročilé",
  "indexerSearch.advanced.minSize": "Min. velikost",
  "indexerSearch.advanced.maxSize": "Max. velikost",
  "indexerSearch.advanced.minSeeders": "Min. počet seederů",
  "indexerSearch.advanced.maxAge": "Max. stáří",
  "indexerSearch.advanced.limit": "Limit výsledků",
  "indexerSearch.page.next": "Další stránka",
  "indexerSearch.page.localSort":
    "Řazení a filtry platí pro tuto stránku. Každá nová stránka sleduje pořadí serveru od nejnovějších.",
  "indexerSearch.page.pending":
    "Některé indexery stále hledají. Pokračujte a zkontrolujte další výsledky.",
  "indexerSearch.error.capacity":
    "Mezipaměť hledání je plná. Spusťte nové hledání, až skončí jiná hledání.",
  "indexerSearch.error.cursor":
    "Indexer zopakoval kurzor stránky a nemůže v tomto hledání pokračovat.",
  "indexerSearch.error.offset":
    "Toto pokračování hledání je neplatné. Spusťte hledání znovu.",
  "indexerSearch.error.cancelled": "Toto hledání bylo zrušeno.",
  "indexerSearch.error.expired":
    "Platnost této stránky vypršela. Spusťte hledání znovu.",
  "indexerSearch.error.limited":
    "Všechny vybrané indexery jsou v ochranné pauze. Zkuste to později.",
  "indexerSearch.error.unavailable":
    "Žádný vybraný indexer nemohl na toto hledání odpovědět.",
  "indexerSearch.unit.gib": "GiB",
  "indexerSearch.unit.days": "dní",
  "indexerSearch.unit.perIndexer": "na indexer",
  "indexerSearch.saveSearch": "Uloženo",
  "indexerSearch.saveCurrentSearch": "Uložit aktuální vyhledávání",
  "indexerSearch.savedSearchesEmpty": "Zatím žádná uložená vyhledávání.",
  "indexerSearch.health.releases": "{{count}} vydání",
  "indexerSearch.health.indexers": "Indexery: {{answered}}/{{total}}",
  "indexerSearch.health.elapsed": "{{seconds}} s",
  "indexerSearch.health.stillSearching": "Stále hledá: {{count}} z {{total}}",
  "indexerSearch.health.failed": "selhalo",
  "indexerSearch.health.coolingDown": "čeká na obnovu",
  "indexerSearch.health.partial": "{{count}} · částečně",
  "indexerSearch.health.skipped": "přeskočeno",
  "indexerSearch.health.retryFailed": "Zkusit znovu",
  "indexerSearch.skipReason.indexerDisabled": "Indexer je vypnutý",
  "indexerSearch.skipReason.temporarilyDisabled": "Dočasně vypnutý",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Dočasně vypnutý do {{time}}",
  "indexerSearch.skipReason.backedOff": "V ústupu po nedávných selháních",
  "indexerSearch.skipReason.backedOffUntil": "V ústupu do {{time}}",
  "indexerSearch.skipReason.noTextSearch": "Nepodporuje textové vyhledávání",
  "indexerSearch.skipReason.queryBudget": "Překročen limit dotazů",
  "indexerSearch.skipReason.queryBudgetUntil":
    "Překročen limit dotazů do {{time}}",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "Překročen limit dotazů, znovu za {{seconds}} s",
  "indexerSearch.queryBudget.partlySearched":
    "Prohledáno částečně: limit dotazů zastavil zbývající požadavky. Výsledky odeslaných požadavků zůstávají.",
  "indexerSearch.caps.fresh": "Schopnosti z uloženého snímku",
  "indexerSearch.caps.managed": "Schopnosti ze spravovaného indexeru",
  "indexerSearch.caps.refreshed": "Schopnosti obnoveny",
  "indexerSearch.caps.stale": "Používají se předchozí schopnosti",
  "indexerSearch.caps.permissive":
    "Schopnosti neznámé; zkouší se požadované hledání",
  "indexerSearch.caps.provider": "Schopnosti deklarované poskytovatelem",
  "indexerSearch.caps.unknown": "Zdroj schopností není k dispozici",
  "indexerSearch.caps.refreshFailed": "Obnovení schopností selhalo",
  "indexerSearch.caps.refreshDeferred": "Obnovení schopností odloženo",
  "indexerSearch.caps.refreshUnavailable":
    "Obnovení schopností není k dispozici",
  "indexerSearch.caps.retryAfter":
    "Prodleva opakování podle poskytovatele: {{seconds}} s",
  "indexerSearch.refine.title": "Upřesnit",
  "indexerSearch.refine.reset": "Obnovit výchozí",
  "indexerSearch.facet.protocol": "Protokol",
  "indexerSearch.facet.resolution": "Rozlišení",
  "indexerSearch.facet.source": "Zdroj",
  "indexerSearch.facet.videoCodec": "Video kodek",
  "indexerSearch.facet.audioCodec": "Zvukový kodek",
  "indexerSearch.facet.audioChannels": "Zvukové kanály",
  "indexerSearch.facet.audio": "Zvuk a HDR",
  "indexerSearch.facet.flags": "Příznaky",
  "indexerSearch.facet.indexer": "Indexer",
  "indexerSearch.facet.size": "Velikost",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.uploadFactor": "{{factor}}× odesílání",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "Zobrazeno: {{count}}",
  "indexerSearch.sort.label": "Řazení",
  "indexerSearch.column.release": "Vydání",
  "indexerSearch.column.indexer": "Indexer",
  "indexerSearch.column.size": "Velikost",
  "indexerSearch.column.age": "Stáří",
  "indexerSearch.column.peers": "Peeři / Stažení",
  "indexerSearch.row.select": "Vybrat vydání",
  "indexerSearch.row.grab": "Stáhnout",
  "indexerSearch.row.download": "Stáhnout soubor",
  "indexerSearch.download.unavailable":
    "Toto vydání je magnet odkaz a nemá soubor ke stažení",
  "indexerSearch.row.expand": "Zobrazit podrobnosti",
  "indexerSearch.row.collapse": "Skrýt podrobnosti",
  "indexerSearch.row.grabs": "{{count}} stažení",
  "indexerSearch.row.swarm":
    "seedeři {{seeders}} · leecheři {{leechers}} · peery {{peers}}",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Podrobnosti vydání",
  "indexerSearch.detail.publishDate": "Zveřejněno",
  "indexerSearch.detail.releaseGroup": "Skupina vydání",
  "indexerSearch.detail.openOnIndexer": "Otevřít na indexeru",
  "indexerSearch.detail.notAvailable": "Neuvedeno",
  "indexerSearch.detail.leechers": "Leecheři",
  "indexerSearch.detail.volumeFactors": "Faktor stahování / odesílání",
  "indexerSearch.detail.minimumSeedRatio": "Minimální poměr seedování",
  "indexerSearch.detail.minimumSeedTime": "Minimální doba seedování",
  "indexerSearch.age.hours": "{{count}} h",
  "indexerSearch.age.days": "{{count}} d",
  "indexerSearch.age.months": "{{count}} měs.",
  "indexerSearch.age.years": "{{count}} r.",
  "indexerSearch.footer.selected": "Vybráno: {{count}}",
  "indexerSearch.footer.grabSelected": "Stáhnout vybrané",
  "indexerSearch.footer.downloadSelected": "Stáhnout {{count}}",
  "indexerSearch.empty.prompt": "Zadejte dotaz a prohledejte své indexery.",
  "indexerSearch.empty.searching": "Prohledávají se indexery…",
  "indexerSearch.empty.noResults": "Žádné vydání neodpovídá.",
  "grabDialog.title.one": "Stáhnout vydání",
  "grabDialog.title.many": "Stáhnout {{count}} vydání",
  "grabDialog.summary.mix": "MIX",
  "grabDialog.summary.mixed": "Vybraná vydání: {{count}}",
  "grabDialog.assign.label": "Přiřadit k titulu",
  "grabDialog.assign.placeholder": "Hledat ve vašich titulech v knihovně…",
  "grabDialog.assign.count": "{{shown}} z {{total}} titulů",
  "grabDialog.assign.loading": "Hledají se tituly…",
  "grabDialog.assign.empty": "Žádný titul v knihovně neodpovídá.",
  "grabDialog.gap.missing": "chybí {{count}}",
  "grabDialog.gap.complete": "Kompletní",
  "grabDialog.gap.wanted": "Požadované",
  "grabDialog.season": "Řada",
  "grabDialog.episode": "Epizoda",
  "grabDialog.episodic.help":
    "Nechte obě pole prázdná a Scryer rozpozná řadu a epizodu z názvu vydání.",
  "grabDialog.episodic.incomplete":
    "Zadejte řadu i epizodu, nebo nechte obě pole prázdná.",
  "grabDialog.assign.suggested": "Navrhované tituly",
  "grabDialog.routing.loading": "Zjišťují se klienti pro stahování…",
  "grabDialog.routing.single": "1 vydání",
  "grabDialog.routing.group": "{{count}} vydání",
  "grabDialog.category": "Kategorie",
  "grabDialog.category.default": "Výchozí u klienta",
  "grabDialog.footer.partial": "Odesláno: {{count}}",
  "grabDialog.cta.grab": "Stáhnout",
  "grabDialog.client": "Klient pro stahování",
  "grabDialog.client.placeholder": "Vyberte klienta pro stahování",
  "grabDialog.client.none": "Není zapnutý žádný klient pro stahování.",
  "grabDialog.option.replace": "Nahradit existující soubor tímto vydáním",
  "grabDialog.option.acknowledge":
    "Beru na vědomí, že toto vydání je zamítnuto podle {{codes}}",
  "grabDialog.conflict": "{{name}} už má stahování v průběhu.",
  "grabDialog.status.unlinked": "{{name}} odesláno do {{client}}",
  "grabDialog.status.failed": "{{name}}: {{reason}}",
  "grabDialog.error.expired":
    "Toto vydání už není v aktivním vyhledávání. Spusťte vyhledávání znovu.",
  "grabDialog.error.additionalScope":
    "{{name}} pokrývá více než jednu epizodu, takže ho nelze zařadit jako dodatečný soubor. Lze tak zařadit jen film nebo jednu epizodu.",
  "settings.titleTags": "Štítky",
  "settings.titleTagsExisting": "Definované štítky",
  "settings.titleTagsHelp":
    "Štítky definované zde jsou jediné, které lze na titul uplatnit. Přejmenování přepíše každý titul a profil zpoždění, který ho nese; smazání ho odstraní ze všech titulů.",
  "settings.titleTagsNone": "Zatím nejsou definovány žádné štítky.",
  "settings.titleTagsLoadError": "Štítky se nepodařilo načíst.",
  "settings.titleTagLabelLabel": "Popisek",
  "settings.titleTagLabelPlaceholder": "ponechat",
  "settings.titleTagLabelHelp":
    "Ukládá se malými písmeny s odstraněnými nadbytečnými mezerami. Maximálně 64 znaků.",
  "settings.titleTagDescriptionLabel": "Popis",
  "settings.titleTagDescriptionPlaceholder":
    "K čemu tento štítek slouží (volitelné)",
  "settings.titleTagTitleCount": "Titulů",
  "settings.titleTagCreate": "Definovat štítek",
  "settings.titleTagCreateNew": "Definovat nový štítek",
  "settings.titleTagEdit": "Upravit štítek",
  "settings.titleTagSaved": "Štítek uložen.",
  "settings.titleTagSaveError": "Štítek se nepodařilo uložit.",
  "settings.titleTagDeleteError": "Štítek se nepodařilo smazat.",
  "settings.titleTagDeleted":
    "Štítek {{label}} byl odebrán. Dotčených titulů: {{count}}.",
  "settings.titleTagDeleteConfirmTitle": "Smazat štítek",
  "settings.titleTagDeleteConfirm":
    "Titulů se štítkem {{label}}: {{count}}. Smazáním se odebere ze všech z nich i z každého profilu zpoždění, který na něj filtruje. Pravidla, která ho jmenují, přestanou odpovídat.",
  "settings.titleTagLabelRequired": "Zadejte popisek štítku.",
  "settings.titleTagLabelReserved":
    "Popisky nemohou začínat na scryer:, což je vyhrazeno pro nastavení, která si zapisuje sám Scryer.",
  "settings.titleTagLabelTooLong": "Popisek může mít nejvýše 64 znaků.",
  "settings.titleTagLabelInvalid": "Popisek nesmí obsahovat řídicí znaky.",
  "settings.titleTagRenameSummary":
    "Přejmenováno na {{label}}. Přepsáno – titulů: {{titles}}, seriálových filmů: {{seriesMovies}}, profilů zpoždění: {{delayProfiles}}.",
  "settings.titleTagRenameWarning":
    "Zdroje pravidel se nikdy nepřepisují. Odkazy v pravidlech, které stále jmenují starý popisek {{label}} a přestanou odpovídat ({{count}}): {{references}}.",
  "settings.titleTagReferenceLifecycleRuleSets":
    "sady pravidel životního cyklu: {{count}}",
  "settings.titleTagReferenceReleaseRuleSets":
    "sady pravidel hodnocení vydání: {{count}}",
  "settings.titleTagReferenceManagedTagFilters":
    "spravované filtry podle štítků: {{count}}",
  "settings.titleTagReferenceRequestRuleSets":
    "sady pravidel žádostí: {{count}}",
  "title.tagsLabel": "Štítky",
  "title.tagsNone": "Bez štítků",
  "title.tagsAdd": "Přidat štítek…",
  "title.tagsRemove": "Odebrat {{label}}",
  "title.tagsEmptyRegistry":
    "Zatím nejsou definovány žádné štítky. Definuje je administrátor v Nastavení > Štítky.",
  "title.bulkAddTags": "Přidat štítky",
  "title.bulkAddedQualityProfiles": "Přidané profily kvality",
  "title.bulkQualityProfileSkipped":
    "Titulů ponechaných beze změny: {{count}}. {{reason}}",
  "title.bulkQualityProfileSkippedOther": "Změna se na ně nevztahuje.",
  "title.bulkRemoveTags": "Odebrat štítky",
  "title.catalogFilters.themes": "Témata",
  "title.catalogFilters.selectThemes": "Vybrat témata...",
  "title.catalogFilters.userTags": "Štítky",
  "title.catalogFilters.selectUserTags": "Vybrat štítky...",
  "title.catalogFilters.incompleteFiles": "Chybějící nebo částečné",
  "title.catalogFilters.onDiskFiles": "Kompletní nebo vyžadující pozornost",
  "title.catalogFilters.presenceMissing": "Chybí",
  "title.catalogFilters.presenceMissingHint": "Na disku vůbec nic není.",
  "title.catalogFilters.presencePartial": "Částečné",
  "title.catalogFilters.presencePartialHint":
    "Na disku jsou nějaké soubory a zároveň existují sledované epizody, které už byly odvysílány, ale soubor nemají. Filmy mají jediný soubor, takže nikdy nejsou částečné.",
  "title.catalogFilters.presenceComplete": "Kompletní",
  "title.catalogFilters.presenceCompleteHint":
    "Vše sledované je na disku: každá sledovaná epizoda, která byla odvysílána, má soubor, nebo je přítomen vlastní soubor filmu.",
  "title.catalogFilters.needsAttention": "Vyžaduje pozornost",
  "title.catalogFilters.needsAttentionHint":
    "Obsahuje soubor, jehož skenování selhalo nebo vyžaduje revizi, takže je nutné se na něj podívat, než ho bude možné použít.",
  "settings.titleTagSeriesMovieCount": "Seriálové filmy",
  "settings.lifecycleActionAddTags": "Přidat štítky",
  "settings.lifecycleActionRemoveTags": "Odebrat štítky",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "Označeno k odstranění",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    "Pozor: tato šablona smaže titul i jeho soubory. Odpovídá všemu, co nese štítek „remove“, po týdenní odkladné lhůtě, takže ruční označení titulu je celým spouštěčem a odebrání štítku v rámci týdne odstranění zruší. Nejprve definujte štítek „remove“ v Nastavení > Štítky.",
  "settings.lifecycleTemplateFlagForReviewTitle": "Označit k revizi",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "Přidá štítek needs-review ke všemu, co bylo importováno před více než rokem, aby se mohl někdo rozhodnout, co s tím udělat. Nic se nemaže.",
  "mediaFile.allInfo": "Informace",
  "mediaFile.noAnalysis":
    "Pro tento soubor zatím není zaznamenána žádná nativní analýza.",
  "mediaInfo.sectionFile": "Soubor",
  "mediaInfo.sectionVideo": "Video",
  "mediaInfo.sectionAudio": "Zvukové stopy",
  "mediaInfo.sectionSubtitles": "Titulkové stopy",
  "mediaInfo.sectionCaptions": "Skryté titulky",
  "mediaInfo.sectionRelease": "Vydání",
  "mediaInfo.sectionChapters": "Kapitoly",
  "mediaInfo.sectionAttachments": "Přílohy",
  "mediaInfo.path": "Cesta",
  "mediaInfo.size": "Velikost",
  "mediaInfo.container": "Kontejner",
  "mediaInfo.duration": "Délka",
  "mediaInfo.chapterCount": "Kapitoly",
  "mediaInfo.scanStatus": "Stav skenování",
  "mediaInfo.role": "Role",
  "mediaInfo.added": "Přidáno",
  "mediaInfo.originalPath": "Původní cesta",
  "mediaInfo.releaseHash": "Hash vydání",
  "mediaInfo.resolution": "Rozlišení",
  "mediaInfo.videoCodec": "Kodek",
  "mediaInfo.profile": "Profil",
  "mediaInfo.bitDepth": "Bitová hloubka",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "Snímková frekvence",
  "mediaInfo.videoBitrate": "Datový tok videa",
  "mediaInfo.pixelFormat": "Formát pixelů",
  "mediaInfo.fieldOrder": "Pořadí půlsnímků",
  "mediaInfo.aspectRatio": "Poměr stran",
  "mediaInfo.rotation": "Otočení",
  "mediaInfo.color": "Primární barvy / přenos / matice",
  "mediaInfo.contentLight": "MaxCLL / MaxFALL obsahu",
  "mediaInfo.masteringDisplay": "Jas mastering displeje",
  "mediaInfo.dolbyVision": "Profil Dolby Vision",
  "mediaInfo.sceneName": "Scénový název",
  "mediaInfo.releaseGroup": "Skupina vydání",
  "mediaInfo.sourceType": "Zdroj",
  "mediaInfo.parsedResolution": "Rozpoznané rozlišení",
  "mediaInfo.parsedVideoCodec": "Rozpoznaný video kodek",
  "mediaInfo.parsedAudioCodec": "Rozpoznaný zvukový kodek",
  "mediaInfo.edition": "Edice",
  "mediaInfo.indexer": "Indexer",
  "mediaInfo.grabbedTitle": "Stažené vydání",
  "mediaInfo.grabbedAt": "Staženo",
  "mediaInfo.acquisitionScore": "Skóre získání",
  "mediaInfo.sectionReleaseListing": "Záznam z indexeru",
  "mediaInfo.listingPublishedAt": "Zveřejněno",
  "mediaInfo.listingAgeAtGrab": "Stáří při stažení",
  "mediaInfo.listingAgeDay": "{{count}} den",
  "mediaInfo.listingAgeDays": "{{count}} d",
  "mediaInfo.listingThumbsUp": "Kladné hlasy",
  "mediaInfo.listingThumbsDown": "Záporné hlasy",
  "mediaInfo.listingPasswordProtected": "Chráněno heslem",
  "mediaInfo.listingIndexerLanguages": "Jazyky podle indexeru",
  "mediaInfo.listingCapturedAt": "Zaznamenáno",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "Jazyk",
  "mediaInfo.colCodec": "Kodek",
  "mediaInfo.colProfile": "Profil",
  "mediaInfo.colChannels": "Kanály",
  "mediaInfo.colBitrate": "Datový tok",
  "mediaInfo.colSampleRate": "Vzorkovací frekvence",
  "mediaInfo.colSampleDepth": "Bitová hloubka vzorku",
  "mediaInfo.colRoles": "Role",
  "mediaInfo.colName": "Název",
  "mediaInfo.inferredLanguageFootnote":
    "Odvozeno z názvu stopy, protože stopa nemá pole jazyka.",
  "mediaInfo.colForced": "Vynucené",
  "mediaInfo.colDefault": "Výchozí",
  "mediaInfo.colStart": "Začátek",
  "mediaInfo.colEnd": "Konec",
  "mediaInfo.colTitle": "Název",
  "mediaInfo.colType": "Typ",
  "mediaInfo.colSize": "Velikost",
  "mediaInfo.roleDefault": "Výchozí",
  "mediaInfo.roleForced": "Vynucené",
  "mediaInfo.roleOriginal": "Originál",
  "nav.lists": "Seznamy",
  "lists.commandDescription":
    "Sledujte veřejné seznamy a žebříčky a automaticky přidávejte jejich tituly.",
  "lists.tab.public": "Veřejné seznamy",
  "lists.tab.exclusions": "Výjimky",
  "lists.exclusions.commandDescription":
    "Tituly, které žádný seznam nesmí přidat.",
  "lists.action.retry": "Zkusit znovu",
  "lists.action.syncAll": "Synchronizovat vše",
  "lists.action.syncNow": "Synchronizovat nyní",
  "lists.action.unfollow": "Přestat sledovat",
  "lists.url.label": "Sledovat seznam podle URL",
  "lists.url.placeholder": "Vložte URL seznamu nebo žebříčku",
  "lists.url.submit": "Zkontrolovat seznam",
  "lists.url.help": "Vložte adresu seznamu od podporovaného poskytovatele.",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "Tuto adresu Scryer neumí sledovat jako seznam. Podporované seznamy najdete v katalogu poskytovatelů níže.",
  "lists.followed.heading": "Sledované seznamy",
  "lists.followed.empty": "Zatím nejsou sledovány žádné veřejné seznamy.",
  "lists.followed.emptyManager":
    "Zatím žádné veřejné seznamy. Vložte výše adresu URL seznamu nebo vyberte některý z katalogu níže.",
  "lists.table.list": "Seznam",
  "lists.table.coverage": "Pokrytí",
  "lists.table.mode": "Režim",
  "lists.table.lastSync": "Poslední synchronizace",
  "lists.table.neverSynced": "Zatím nesynchronizováno",
  "lists.catalog.heading": "Procházet seznamy",
  "lists.catalog.providers": "Poskytovatelé seznamů",
  "lists.catalog.empty": "Nejsou nainstalováni žádní poskytovatelé seznamů.",
  "lists.catalog.follow": "Sledovat",
  "lists.catalog.followed": "Sledováno",
  "lists.catalog.every": "Synchronizace každých {{interval}}",
  "lists.catalog.auth.memberAccount": "Účet člena",
  "lists.catalog.auth.serverKey": "Klíč API serveru",
  "lists.interval.minutes": "{{count}} min",
  "lists.interval.hours": "{{count}} h",
  "lists.interval.days": "{{count}} d",
  "lists.kind.movie": "Filmy",
  "lists.kind.series": "Seriály",
  "lists.kind.anime": "Anime",
  "lists.mode.add": "Přidat",
  "lists.mode.hold": "Čekat na schválení",
  "lists.mode.request": "Požádat",
  "lists.mode.discover": "Zobrazit jen v Objevování",
  "lists.modeHelp.add":
    "Přidá nové tituly se sledováním zvoleným pro daný typ. Sledované tituly se vyhledávají, nesledované ne.",
  "lists.modeHelp.hold":
    "Pro každý nový titul vytvoří čekající žádost, kterou může někdo schválit.",
  "lists.modeHelp.request": "Požádá o nové tituly jménem člena.",
  "lists.modeHelp.discover": "Zaznamená tituly ze seznamu, ale nic nepřidává.",
  "lists.mode.discoverUnavailable":
    "Dostupné, jakmile se seznamy objeví v Objevování.",
  "lists.onLeave.keep": "Ponechat titul",
  "lists.onLeave.log": "Zaznamenat do protokolu",
  "lists.onLeave.unmonitor": "Zrušit sledování titulu",
  "lists.onLeave.tag": "Označit titul štítkem",
  "lists.syncState.ok": "Synchronizováno",
  "lists.syncState.new": "Zatím nesynchronizováno",
  "lists.syncState.waiting": "Čeká na synchronizaci",
  "lists.syncState.fail": "Synchronizace selhala",
  "lists.syncState.off": "Pozastaveno",
  "lists.membershipState.inLibrary": "V knihovně",
  "lists.membershipState.added": "Přidáno",
  "lists.membershipState.requested": "Požádáno",
  "lists.membershipState.held": "Čeká na schválení",
  "lists.membershipState.rejected": "Zamítnuto",
  "lists.membershipState.filtered": "Odfiltrováno",
  "lists.membershipState.excluded": "Vyloučeno",
  "lists.membershipState.unresolved": "Nelze spárovat",
  "lists.membershipState.blockedPermission": "Nepovoleno",
  "lists.membershipState.discover": "Jen v Objevování",
  "lists.membershipState.pending": "Čeká",
  "lists.reason.mediaTypeNotIncluded":
    "Tento seznam tento typ titulu neukládá.",
  "lists.reason.noRoute": "Pro tento typ titulu není zvolena žádná knihovna.",
  "lists.reason.duplicateTarget":
    "Stejný titul už obsahuje jiná položka tohoto seznamu.",
  "lists.reason.specials": "Speciály se z tohoto seznamu neukládají.",
  "lists.reason.filler": "Vynecháno nastavením výplňových dílů.",
  "lists.reason.recap": "Vynecháno nastavením souhrnných dílů.",
  "lists.reason.rating": "Jeho hodnocení je nižší než minimum.",
  "lists.reason.missingRating":
    "Nemá hodnocení, se kterým by šlo porovnat minimum.",
  "lists.reason.genre": "Má žánr nebo téma, které tento seznam vynechává.",
  "lists.reason.missingGenre":
    "Jeho žánry zatím nejsou známé, takže ho filtr žánrů nemůže propustit.",
  "lists.reason.adult":
    "Jde o titul pro dospělé, který tento seznam vynechává.",
  "lists.reason.missingAdult":
    "Zatím není známo, zda jde o titul pro dospělé, takže ho tento filtr nemůže propustit.",
  "lists.reason.releaseYear": "Rok vydání je mimo zvolený rozsah.",
  "lists.reason.missingReleaseYear": "Rok vydání není známý.",
  "lists.reason.format":
    "Jeho formát není mezi těmi, které tento seznam ukládá.",
  "lists.reason.language":
    "Jeho původní jazyk není mezi těmi, které tento seznam ukládá.",
  "lists.reason.missingLanguage": "Jeho původní jazyk není známý.",
  "lists.reason.streamingService":
    "Je dostupný na některé z vašich streamovacích služeb.",
  "lists.reason.unreleased": "Zatím nebyl vydán.",
  "lists.reason.missingReleaseDate": "Datum vydání není známé.",
  "lists.reason.directorCredit": "Nejde o režijní podíl.",
  "lists.reason.sequelWithoutBase":
    "Jde o pokračování titulu, který není v knihovně.",
  "lists.reason.ambiguousSeriesMovie":
    "Mohlo by jít o více než jeden film ze série, proto nebyl spárován.",
  "lists.reason.notPermitted":
    "Vlastník seznamu nemá povoleno titul přidat nebo o něj požádat.",
  "lists.reason.refused": "Přidání bylo odmítnuto.",
  "lists.reason.notFound": "Při přidávání se titul nepodařilo najít.",
  "lists.reason.actionFailed":
    "Přidání se nezdařilo. Příští synchronizace to zkusí znovu.",
  "lists.reason.requestRejected": "Žádost o tento titul byla zamítnuta.",
  "lists.runOutcome.succeeded": "Úspěšné",
  "lists.runOutcome.failed": "Selhalo",
  "lists.runOutcome.skipped": "Přeskočeno",
  "lists.counts.inLibrary": "V knihovně",
  "lists.counts.added": "Přidáno",
  "lists.counts.requested": "Požádáno",
  "lists.counts.held": "Čeká na schválení",
  "lists.counts.filtered": "Odfiltrováno",
  "lists.counts.excluded": "Vyloučeno",
  "lists.counts.unresolved": "Nelze spárovat",
  "lists.counts.empty": "Zatím nic nesynchronizováno",
  "lists.follow.title": "Sledovat seznam",
  "lists.follow.editTitle": "Upravit seznam",
  "lists.follow.submit": "Sledovat seznam",
  "lists.follow.sourceHeading": "Podrobnosti seznamu",
  "lists.follow.order": "Pořadí seznamu",
  "lists.follow.orderHint": "Tituly se ze seznamu čtou v tomto pořadí.",
  "lists.follow.orderUnset": "Výchozí pořadí",
  "lists.follow.order.rank": "Vlastní pořadí seznamu",
  "lists.follow.order.added": "Datum přidání",
  "lists.follow.order.released": "Datum vydání",
  "lists.follow.name": "Název",
  "lists.follow.kinds": "Zahrnout",
  "lists.follow.modeHeading": "Když se objeví nový titul",
  "lists.follow.routesHeading": "Kam se tituly ukládají",
  "lists.follow.filtersHeading": "Filtry",
  "lists.follow.syncHeading": "Synchronizace",
  "lists.follow.maxPerSync": "Nejvíce titulů na synchronizaci",
  "lists.follow.maxPerSyncPlaceholder": "Bez limitu",
  "lists.follow.onLeave": "Když titul opustí seznam",
  "lists.follow.problem.name": "Zadejte název seznamu.",
  "lists.follow.problem.kinds": "Zahrňte alespoň jeden typ titulu.",
  "lists.follow.problem.mode": "Zvolte, co se stane s novými tituly.",
  "lists.follow.problem.route": "Zvolte knihovnu pro každý zahrnutý typ.",
  "lists.follow.problem.maxPerSync": "Limit musí být alespoň 1.",
  "lists.follow.problem.params": "Vyplňte požadované údaje seznamu.",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary": "Pro tento typ titulu nespravujete žádnou knihovnu.",
  "lists.filter.rating": "Minimální hodnocení",
  "lists.filter.ratings": "Hodnocení",
  "lists.filter.all": "Všechna",
  "lists.filter.any": "Alespoň jedno",
  "lists.filter.match": "Shoda s minimy hodnocení",
  "lists.filter.canonical": "Vyloučené žánry/témata",
  "lists.filter.searchCanonical": "Hledat žánry a témata…",
  "lists.filter.vocabularyError": "Kanonické žánry a témata nejsou dostupné.",
  "lists.filter.retry": "Zkusit znovu",
  "lists.filter.unavailable": "Nedostupné: {{label}}",
  "lists.filter.unresolved": "Vyžaduje opravu: {{label}}",
  "lists.filter.excludeAdult": "Vyloučit tituly pro dospělé",
  "lists.filter.excludeAdultHelp":
    "Vynechá tituly označené jako pro dospělé. Titul, jehož údaje zatím nejsou známé, je vynechán, dokud nebudou.",
  "title.tagsCreateSelect": "Vytvořit „{{label}}“ a vybrat",
  "title.tagsSearch": "Hledat nebo vytvořit štítek…",
  "lists.filter.ratingScale": "Zdroj hodnocení",
  "lists.filter.ratingPlaceholder": "Libovolný",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Rok vydání",
  "lists.filter.yearFrom": "Od",
  "lists.filter.yearTo": "Do",
  "lists.filter.excludeGenres": "Přeskočit žánry",
  "lists.filter.excludeGenresPlaceholder": "horor, dokument",
  "lists.filter.languages": "Původní jazyky",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "Jen vydané tituly",
  "lists.filter.releasedOnlyHelp":
    "Přeskočí tituly, které ještě nebyly vydány. Při každé synchronizaci se zkontrolují znovu.",
  "lists.preview.heading": "Náhled",
  "lists.preview.nextSyncHeading": "Příští synchronizace by přidala",
  "lists.preview.run": "Náhled",
  "lists.preview.failed": "Náhled tohoto seznamu se nezdařil.",
  "lists.preview.total": "Na seznamu",
  "lists.preview.inLibrary": "V knihovně",
  "lists.preview.wouldAdd": "Přidalo by se",
  "lists.preview.filtered": "Odfiltrováno",
  "lists.preview.excluded": "Vyloučeno",
  "lists.preview.unresolved": "Bez shody",
  "lists.preview.unresolvedHelp":
    "Dosud nespárovaných titulů: {{count}}. Při každé synchronizaci se zkusí znovu.",
  "lists.preview.wouldAddHeading":
    "Tituly, které by přidala příští synchronizace",
  "lists.preview.nothingToAdd": "Momentálně není co nového přidat.",
  "lists.detail.coverage": "Pokrytí",
  "lists.detail.settings": "Nastavení",
  "lists.detail.interval": "Rozvrh",
  "lists.detail.nextSync": "Příští synchronizace",
  "lists.detail.noCap": "Bez limitu",
  "lists.detail.openAtProvider": "Otevřít u poskytovatele",
  "lists.detail.pausedUntil":
    "Poskytovatel požádal Scryer o zpomalení. Synchronizace bude pokračovat po {{time}}.",
  "lists.detail.titles": "Tituly ({{count}})",
  "lists.detail.title": "Titul",
  "lists.detail.state": "Stav",
  "lists.detail.noTitles": "Zatím nejsou zaznamenány žádné tituly.",
  "lists.detail.sourceRank": "Pořadí u zdroje",
  "lists.detail.pageRange": "Položky {{from}}–{{to}} z {{total}}",
  "lists.detail.previousPage": "Předchozí",
  "lists.detail.nextPage": "Další",
  "lists.detail.history": "Historie synchronizací",
  "lists.detail.noRuns": "Zatím žádné synchronizace.",
  "lists.detail.olderRuns": "Zobrazit starší synchronizace",
  "lists.detail.runCounts":
    "Na seznamu: {{total}} · přidáno: {{added}} · čeká na schválení: {{held}}",
  "lists.unfollow.title": "Přestat sledovat {{name}}?",
  "lists.unfollow.description":
    "Scryer přestane tento seznam synchronizovat. Tituly zůstanou ve vaší knihovně a čekající žádosti zůstanou v Žádostech.",
  "lists.status.followed": "Sledování {{name}} zahájeno.",
  "lists.status.updated": "Uloženo: {{name}}.",
  "lists.status.unfollowed": "Sledování {{name}} ukončeno.",
  "lists.status.syncQueued": "Synchronizace {{name}} zahájena.",
  "lists.status.syncAllQueued": "Synchronizace všech seznamů zahájena.",
  "lists.refusal.alreadyFollowed": "Tento seznam je už sledován.",
  "lists.refusal.sourceRequired":
    "Zvolte poskytovatele a seznam, nebo vložte odkaz.",
  "lists.refusal.linkNotRecognized":
    "Tento odkaz není seznam, který Scryer umí sledovat.",
  "lists.refusal.providerNotInstalled":
    "Tento poskytovatel seznamů není nainstalován.",
  "lists.refusal.providerUnavailable":
    "Tento poskytovatel seznamů je momentálně nedostupný.",
  "lists.refusal.sourceNotOffered": "Tento poskytovatel tento seznam nenabízí.",
  "lists.refusal.chartUnavailable": "Tento žebříček už není dostupný.",
  "lists.refusal.memberAccountOnly":
    "Tento seznam vyžaduje vlastní účet člena a nelze ho sledovat pro všechny.",
  "lists.refusal.modeNotAllowed":
    "Tato akce není pro tento typ seznamu dostupná.",
  "lists.refusal.kindsRequired": "Zvolte alespoň jeden typ titulu.",
  "lists.refusal.routeLibraryRequired": "Zvolte knihovnu pro každý typ titulu.",
  "lists.refusal.routeLibraryNotFound": "Zvolená knihovna už neexistuje.",
  "lists.refusal.syncCapInvalid":
    "Nejvyšší počet titulů na synchronizaci musí být alespoň 1.",
  "lists.refusal.disabled":
    "Tento seznam je vypnutý. Zapněte ho, aby se synchronizoval.",
  "lists.refusal.exclusionIdsRequired": "Výjimka potřebuje alespoň jedno ID.",
  "lists.refusal.exclusionTitleRequired": "Výjimka potřebuje titul.",
  "lists.refusal.accountRequired": "Zvolte připojený účet.",
  "lists.refusal.accountReconnectRequired":
    "Pro další používání tento účet znovu připojte.",
  "lists.refusal.accountProviderMismatch":
    "Tento účet patří jinému poskytovateli.",
  "lists.refusal.accountIdentityMissing":
    "Poskytovatel neuvedl, čí je to účet. Připojte ho znovu.",
  "lists.refusal.accountIdentityUnverified":
    "Účet se nepodařilo ověřit. Připojte ho znovu.",
  "lists.refusal.accountLinkingUnsupported":
    "Tento poskytovatel nepodporuje připojení účtu.",
  "lists.refusal.accountLinkOriginInvalid":
    "Propojení účtu nelze z této adresy zahájit.",
  "lists.refusal.accountLinksTooMany":
    "Čeká na dokončení příliš mnoho propojení účtů. Některé dokončete nebo počkejte, až vyprší, a pak se připojte znovu.",
  "lists.refusal.accountLinkResultInvalid":
    "Odpověď poskytovatele nebyla použitelná. Zahajte připojení znovu.",
  "lists.refusal.accountLinkIssuerInvalid":
    "Odpověď nepřišla od poskytovatele. Zahajte připojení znovu.",
  "lists.refusal.accountKeyUnsupported":
    "Účty tohoto poskytovatele se nepřipojují klíčem.",
  "lists.refusal.accountKeyRequired":
    "Tento poskytovatel se připojuje vlastním klíčem, ale nainstalovaný plugin poskytovatele o něj nežádá. Administrátor musí plugin aktualizovat.",
  "lists.refusal.accountKeyInvalid":
    "To nevypadá jako klíč. Vložte ho jako jeden řádek bez mezer.",
  "lists.refusal.accountKeyRejected":
    "Poskytovatel tento klíč nepřijal. Zkontrolujte, že jste zkopírovali celý klíč, a zkuste to znovu.",
  "lists.refusal.accountAuthUnavailable":
    "Připojení účtů nejsou na tomto serveru dostupná.",
  "lists.refusal.accountAuthAccessDenied":
    "Poskytovatel neudělil přístup. Připojte se znovu a žádost schvalte.",
  "lists.refusal.accountAuthAuthorizationFailed":
    "Poskytovatel schválení nepřijal. Zahajte připojení znovu.",
  "lists.refusal.accountAuthBusy":
    "Scryer momentálně zpracovává příliš mnoho připojení účtů. Zkuste to za chvíli znovu.",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "Přihlašovací služba Scryeru nemohla tento server potvrdit. Zkuste to za pár minut znovu. Pokud to přetrvává, nechte administrátora zkontrolovat, že hodiny serveru jdou správně a že má přístup k internetu.",
  "lists.refusal.accountAuthInvalidProviderApp":
    "Vlastní aplikace tohoto serveru pro poskytovatele má zpětnou adresu, která neodpovídá adrese, na níž je Scryer otevřený. Administrátor to musí opravit v nastavení poskytovatele.",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "Odpověď poskytovatele nebyla použitelná. Zahajte připojení znovu.",
  "lists.refusal.accountAuthInvalidRequest":
    "Žádost o připojení nebyla použitelná. Zahajte připojení znovu.",
  "lists.refusal.accountAuthProviderNotConfigured":
    "Tento poskytovatel zatím není nastaven pro připojování účtů. Administrátor musí nastavení poskytovatele dokončit.",
  "lists.refusal.accountAuthProviderRejected":
    "Poskytovatel připojení odmítl. Zahajte připojení znovu.",
  "lists.refusal.accountAuthProviderUnavailable":
    "Poskytovatel momentálně neodpovídá. Zkuste to později.",
  "lists.refusal.accountAuthRateLimited":
    "Poskytovatel požádal Scryer o zpomalení. Počkejte minutu a zkuste to znovu.",
  "lists.refusal.accountAuthReconnectRequired":
    "Poskytovatel toto přihlášení už nepřijímá. Zahajte připojení znovu.",
  "lists.refusal.accountAuthRelayUnavailable":
    "Přihlašovací služba Scryeru momentálně neodpovídá. Zkuste to později.",
  "lists.refusal.accountAuthTransportUnavailable":
    "Tento server se nemohl spojit s poskytovatelem. Zkontrolujte jeho připojení k internetu a zkuste to znovu.",
  "lists.refusal.accountAuthUnsupported":
    "Účty tohoto poskytovatele nelze tímto způsobem připojit.",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "Tento poskytovatel nepřijímá vlastní aplikaci. Administrátor ji musí z nastavení poskytovatele odstranit.",
  "lists.refusal.providerAppUnsupported":
    "Tento poskytovatel nepřijímá vlastní aplikaci.",
  "lists.refusal.providerAppRedirectInvalid":
    "Přesměrovací URI není platná adresa URL.",
  "lists.refusal.providerAppIncomplete":
    "Aplikace poskytovatele potřebuje ID klienta, tajný klíč tam, kde ho poskytovatel vyžaduje, a platné zpětné URI pro účet.",
  "lists.exclusions.addHeading": "Vyloučit titul",
  "lists.exclusions.titleLabel": "Titul",
  "lists.exclusions.titlePlaceholder": "Vyhledat titul",
  "lists.exclusions.yearLabel": "Rok",
  "lists.exclusions.kindLabel": "Typ",
  "lists.exclusions.idsLabel": "Externí ID",
  "lists.exclusions.idsHelp": "Oddělte čárkami ve formátu zdroj:id.",
  "lists.exclusions.scopeLabel": "Platí pro",
  "lists.exclusions.scopeAll": "Všechny seznamy",
  "lists.exclusions.scopeList": "Jen {{name}}",
  "lists.exclusions.add": "Vyloučit",
  "lists.exclusions.added": "{{name}} je ze seznamů vyloučen.",
  "lists.exclusions.removed": "{{name}} mohou seznamy opět přidávat.",
  "lists.exclusions.empty": "Žádné tituly nejsou vyloučeny.",
  "lists.exclusions.created": "Přidáno",
  "lists.exclusions.remove": "Odebrat výjimku pro {{name}}",
  "lists.exclusions.removeTitle": "Odebrat výjimku pro {{name}}?",
  "lists.exclusions.removeDescription":
    "Seznamy mohou tento titul při příští synchronizaci přidat znovu.",
  "lists.exclusions.deleteCheckbox": "Vyloučit také ze seznamů",
  "lists.exclusions.deleteNoIds":
    "{{name}} byl odebrán, ale nemá žádná externí ID, podle kterých by se dal vyloučit ze seznamů.",
  "lists.exclusions.deleteFailed":
    "{{name}} byl odebrán, ale vyloučení ze seznamů se nezdařilo. Přidejte výjimku na stránce Seznamy.",
  "lists.exclusions.bulkDeleteNoIds":
    "Odebraných titulů bez externích ID pro vyloučení ze seznamů: {{count}}.",
  "lists.exclusions.bulkDeleteFailed":
    "Odebrané tituly ({{count}}) se nepodařilo vyloučit ze seznamů. Přidejte tyto výjimky na stránce Seznamy.",
  "lists.policy.heading": "Zásada seznamů členů",
  "lists.policy.help": "Určuje, jak se osobní seznamy členů mění na žádosti.",
  "lists.policy.empty": "Žádní členové k zobrazení.",
  "lists.policy.member": "Člen",
  "lists.policy.requests30d": "Žádosti ze seznamů (30 dní)",
  "lists.policy.policy": "Zásada",
  "lists.policy.policyFor": "Zásada seznamů pro {{name}}",
  "lists.policy.value.auto": "Automaticky schválit",
  "lists.policy.value.approval": "Vyžaduje schválení",
  "lists.policy.value.none": "Seznamy nepovoleny",
  "lists.providerSettings.heading": "Nastavení poskytovatele",
  "lists.providerSettings.copy":
    "Sdíleno všemi seznamy od tohoto poskytovatele na tomto serveru.",
  "lists.providerSettings.required": "Povinné",
  "lists.providerSettings.secretStored": "Uloženo",
  "lists.providerSettings.secretEmpty": "Nenastaveno",
  "lists.providerSettings.secretPlaceholder":
    "Ponechte prázdné pro zachování uložené hodnoty",
  "lists.providerSettings.clearSecret": "Vymazat",
  "lists.providerSettings.keepSecret": "Ponechat",
  "lists.providerSettings.save": "Uložit nastavení",
  "lists.providerSettings.saved": "Nastavení poskytovatele uloženo.",
  "lists.tab.personal": "Osobní",
  "lists.accounts.heading": "Vaše účty",
  "lists.accounts.copy":
    "Připojte účet, abyste mohli sledovat své soukromé seznamy a sledovaná videa. Vaše účty a osobní seznamy vidíte jen vy.",
  "lists.accounts.connect": "Připojit",
  "lists.accounts.installProviders":
    "Nejprve níže nainstalujte a zapněte poskytovatele osobních seznamů, pak zde připojte svůj účet.",
  "lists.plugins.heading": "Pluginy poskytovatelů seznamů",
  "lists.accounts.askForProviders":
    "Požádejte administrátora, aby nainstaloval a zapnul plugin poskytovatele seznamů, abyste mohli připojit svůj účet a sledovat soukromé seznamy nebo sledovaná videa.",
  "profile.listAccounts": "Účty osobních seznamů",
  "profile.mediaServerAccounts": "Účty mediálního serveru",
  "lists.accounts.connected": "Připojeno",
  "lists.accounts.reconnect": "Připojit znovu",
  "lists.accounts.connectAnother": "Připojit další účet",
  "lists.accounts.connectAnotherHint":
    "Poskytovatel připojí ten účet, který je u něj právě přihlášený. Chcete-li přidat jiný, přihlaste se k němu v okně poskytovatele.",
  "lists.accounts.notConnected": "Nepřipojeno",
  "lists.accounts.needsReconnect": "Je třeba znovu připojit",
  "lists.accounts.waiting":
    "Dokončete autorizaci v okně poskytovatele. Schválení se kontroluje automaticky.",
  "lists.accounts.key.checking": "Ověřování klíče u poskytovatele…",
  "lists.accounts.key.where": "Kde ho najít",
  "lists.accounts.key.private":
    "Váš klíč je na tomto serveru uložen zašifrovaně, používá se jen pro vaše vlastní seznamy a už se znovu nezobrazí.",
  "lists.accounts.key.replace":
    "Uložením nového klíče nahradíte ten, který je pro tento účet uložen.",
  "lists.accounts.key.approval":
    "Po přijetí klíče se otevře okno poskytovatele, kde připojení schválíte.",
  "lists.accounts.key.missing": "Nejprve zadejte svůj klíč.",
  "lists.accounts.linkFailed":
    "Propojení účtu se nezdařilo. Začněte znovu a připojte se zas.",
  "lists.accounts.pollRetrying":
    "Schválení se teď nepodařilo zkontrolovat. Zkouší se dál, dokud relace nevyprší.",
  "lists.accounts.originNotAllowed":
    "Propojení účtu z této adresy není dostupné. Pokud je Scryer dostupný přes publikovaný port kontejneru, reverzní proxy nebo hostitelský název, požádejte administrátora, aby nastavil veřejnou adresu URL Scryeru; jinak otevřete Scryer na localhost nebo adrese, na které naslouchá.",
  "lists.accounts.linkExpired":
    "Tato relace propojení účtu vypršela. Zahajte nové připojení ze Seznamů.",
  "lists.accounts.popupBlocked":
    "Povolte vyskakovací okna pro schválení tohoto účtu a připojte se znovu.",
  "lists.accounts.finishing": "Dokončování připojení účtu…",
  "lists.accounts.linked": "Účet připojen.",
  "lists.accounts.returnToLists": "Zpět na vaše osobní seznamy",
  "lists.accounts.unlink": "Odpojit účet",
  "lists.accounts.confirmUnlink": "Potvrdit odpojení",
  "lists.accounts.unlinkHelp":
    "Odpojením se odeberou odběry používající tento účet. Soubory ve vaší knihovně zůstanou zachovány.",
  "lists.accounts.unlinked": "Účet odpojen.",
  "lists.providerApps.heading": "Vlastní OAuth",
  "lists.providerApps.copy":
    "Výchozí aplikace projektu fungují bez registrace. Volitelně můžete zaregistrovat vlastní aplikaci Trakt, AniList nebo MyAnimeList pro přímé připojení z této instance.",
  "lists.providerApps.simklDefault": "Simkl používá výchozí aplikaci projektu.",
  "lists.providerApps.useOwn": "Použít vlastní aplikaci poskytovatele",
  "lists.providerApps.clientId": "ID klienta",
  "lists.providerApps.clientSecret": "Tajný klíč klienta",
  "lists.providerApps.traktSecretHint":
    "U Traktu volitelné. Trakt přihlašuje členy pomocí PKCE; tajný klíč potřebují jen starší aplikace Trakt.",
  "lists.providerApps.redirectUri": "Přesměrovací URI",
  "lists.providerApps.redirectHelp":
    "Zaregistrujte u poskytovatele adresu URL /lists/oauth/callback této instance. Ponechte tajný klíč prázdný pro zachování uložené hodnoty.",
  "title.listProvenance.added": "Přidal seznam {{name}}",
  "title.listProvenance.left": "Opustil seznam {{name}}",
  "script.editor.jobNamePlaceholder": "např. Noční úklid",
  "script.editor.inline": "Vložený kód",
  "script.editor.interpreter": "Interpret",
  "script.editor.interpreterHelp":
    "Interpret, který skript spouští. Cesty k interpretům nastavte v Nastavení > Skripty.",
  "script.editor.format": "Formátovat odsazení",
  "script.editor.formatHelp":
    "Přeodsadí skript podle zvoleného jazyka (Shift+Alt+F).",
  "script.editor.assistanceHint":
    "Ctrl+Mezerník: návrhy · Tab: odsazení · Shift+Alt+F: formátovat odsazení",
  "script.editor.injectedVariable": "Proměnná prostředí Scryeru",
  "script.editor.snippet": "Úryvek jazyka",
  "script.editor.env.SCRYER_METADATA":
    "Metadata JSON popisující tento import nebo plánovanou úlohu. Přečtěte je z prostředí a zpracujte jako JSON.",
  "script.editor.env.SCRYER_EVENT":
    "Událost, která skript spustila: post_import nebo scheduled_job.",
  "script.editor.env.SCRYER_FILE_PATH":
    "Úplná cesta k importovanému mediálnímu souboru.",
  "script.editor.env.SCRYER_FACET":
    "Mediální kategorie importovaného titulu: movie, series nebo anime.",
  "script.editor.env.SCRYER_TITLE_NAME": "Název importovaného titulu.",
  "script.editor.env.SCRYER_TITLE_ID":
    "Identifikátor importovaného titulu ve Scryeru.",
  "script.editor.env.SCRYER_JOB_ID":
    "Identifikátor plánované úlohy ve Scryeru.",
  "script.editor.env.SCRYER_JOB_NAME": "Název plánované úlohy.",
  "script.editor.env.SCRYER_RUN_ID":
    "Identifikátor tohoto běhu plánované úlohy.",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "Jak byl tento běh úlohy spuštěn, například manual, startup nebo schedule.",
  "script.editor.inlineHelp": "Skript se spouští v jazyce zvoleném výše.",
  "script.editor.filePathHelp":
    "Absolutní cesta ke skriptu na hostiteli Scryeru.",
  "script.editor.selectFile": "Vybrat soubor skriptu",
  "script.editor.fileRequired": "Před uložením vyberte soubor skriptu.",
  "script.editor.required": "Jsou vyžadovány název a skript.",
  "script.editor.schedule": "Plán",
  "script.language.shell": "Shell",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "Výstupní proud",
  "script.output.filter.combined": "Kombinovaný",
  "script.output.filter.stdout": "Stdout",
  "script.output.filter.stderr": "Stderr",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "Spouštění",
  "script.schedule.kind.manual": "Ručně",
  "script.schedule.kind.interval": "Interval",
  "script.schedule.kind.daily": "Denně",
  "script.schedule.kind.weekly": "Týdně",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Spustit také při startu Scryeru",
  "script.schedule.manualHelp":
    "Úloha se spustí jen tehdy, zvolíte-li Spustit nyní.",
  "script.schedule.every": "Každých",
  "script.schedule.unit": "Jednotka",
  "script.schedule.unit.minutes": "Minuty",
  "script.schedule.unit.hours": "Hodiny",
  "script.schedule.unit.days": "Dny",
  "script.schedule.minimumInterval": "Nejkratší interval je jedna minuta.",
  "script.schedule.time": "Čas",
  "script.schedule.days": "Dny",
  "script.schedule.day.monday": "Po",
  "script.schedule.day.tuesday": "Út",
  "script.schedule.day.wednesday": "St",
  "script.schedule.day.thursday": "Čt",
  "script.schedule.day.friday": "Pá",
  "script.schedule.day.saturday": "So",
  "script.schedule.day.sunday": "Ne",
  "script.schedule.cronExpression": "Výraz cron",
  "script.schedule.cronHelp":
    "Pět polí: minuta, hodina, den v měsíci, měsíc, den v týdnu.",
  "script.schedule.cronUnreadable": "Tento výraz nelze popsat.",
  "script.schedule.invalid": "Neplatný plán",
  "script.schedule.nextRuns": "Příští spuštění",
  "script.schedule.describe.everySeconds": "Každých {{count}} sekund",
  "script.schedule.describe.everySeconds.few": "Každé {{count}} sekundy",
  "script.schedule.describe.everyMinute": "Každou minutu",
  "script.schedule.describe.everyMinutes": "Každých {{count}} minut",
  "script.schedule.describe.everyMinutes.few": "Každé {{count}} minuty",
  "script.schedule.describe.everyHour": "Každou hodinu",
  "script.schedule.describe.everyHours": "Každých {{count}} hodin",
  "script.schedule.describe.everyHours.few": "Každé {{count}} hodiny",
  "script.schedule.describe.everyDay": "Každý den",
  "script.schedule.describe.everyDays": "Každých {{count}} dní",
  "script.schedule.describe.everyDays.few": "Každé {{count}} dny",
  "script.schedule.describe.daily": "Každý den v {{time}}",
  "script.schedule.describe.weekly": "{{days}} v {{time}}",
  "settings.scriptInterpreters.title": "Interprety skriptů",
  "settings.scriptInterpreters.description":
    "Programy, kterými Scryer spouští skripty napsané v jednotlivých jazycích. Ponechte pole prázdné pro použití programu nalezeného v PATH.",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "Obraz kontejneru Scryer neobsahuje žádné interprety. Nainstalujte ty, které potřebujete, a nasměrujte na ně tyto cesty.",
  "settings.scriptInterpreters.powershellHelp":
    "Skripty PowerShellu se spouští přes pwsh, což je PowerShell 7.",
  "settings.scriptInterpreters.saved": "Cesty k interpretům uloženy",
  "episodeAssign.action": "Přiřadit znovu",
  "episodeAssign.dialogTitle": "Přiřadit k epizodě",
  "episodeAssign.dialogDescription":
    "Zvolte epizodu, ke které {{name}} patří. Scryer soubor pro tuto epizodu přejmenuje a přesune na místo.",
  "episodeAssign.pendingDescription":
    "Scryer nedokázal poznat, ke které epizodě {{name}} patří. Zvolte epizodu a Scryer soubor tam naimportuje.",
  "episodeAssign.unnamed": "tento soubor",
  "episodeAssign.targetLabel": "Epizoda",
  "episodeAssign.loadingEpisodes": "Načítání epizod…",
  "episodeAssign.loadFailed": "Načtení epizod se nezdařilo.",
  "episodeAssign.unchanged": "Soubor je už přiřazen k této epizodě.",
  "episodeAssign.apply": "Přiřadit a přejmenovat",
  "episodeAssign.originalReleaseName": "Původní název vydání",
  "episodeAssign.applying": "Přiřazování…",
  "episodeAssign.replaceTitle": "Tato epizoda už má soubor",
  "episodeAssign.replaceDescription":
    "Přiřazením tohoto souboru se z něj stane hlavní soubor epizody. Současný soubor zůstane na disku jako doplňkový.",
  "episodeAssign.replaceApply": "Nahradit a přiřadit",
  "episodeAssign.success": "Soubor přiřazen a přejmenován.",
  "episodeAssign.failed": "Přiřazení souboru se nezdařilo.",
  "episodeAssign.seasonGroup": "Řada {{season}}",
  "episodeAssign.filterPlaceholder": "Filtrovat epizody…",
  "episodeAssign.filterLabel": "Filtrovat epizody",
  "episodeAssign.listLabel": "Epizody",
  "episodeAssign.noMatches": "Žádné odpovídající epizody.",
  "episodeAssign.selectPlaceholder": "Vyberte epizodu…",
  "episodeAssign.refusal.noEpisodes": "Zvolte alespoň jednu epizodu.",
  "episodeAssign.refusal.outsideTitle": "Tato epizoda patří k jinému titulu.",
  "episodeAssign.refusal.primaryConflict": "Tato epizoda už má hlavní soubor.",
  "episodeAssign.refusal.notEpisodic":
    "K epizodám lze přiřadit jen soubory seriálů a anime.",
  "episodeAssign.refusal.unsupportedFile":
    "Tento soubor nelze mezi epizodami přesouvat. Filmové soubory seriálů a obrazy disků zůstávají na svém místě.",
  "episodeAssign.refusal.destinationOccupied":
    "Jiný soubor už má název, který by tato epizoda vykreslila. Přesuňte ho nebo odeberte a zkuste to znovu.",
  "episodeAssign.refusal.renameRefused":
    "Scryer nemohl soubor pro tuto epizodu pojmenovat. Zkontrolujte složku knihovny titulu a šablonu pojmenování.",
  "episodeAssign.refusal.renameFailed":
    "Přesun souboru pod novým názvem se nezdařil. Soubor i jeho epizody zůstaly beze změny.",
  "pendingImports.reason.anime_numbering_ambiguous":
    "Číslování epizod je nejednoznačné",
  "pendingImports.reason.library_layout_choice_required":
    "Tyto soubory mohou odpovídat oficiálním i komunitním řadám",
  "pendingImports.layoutChoice.official": "Soubory používají oficiální řady",
  "pendingImports.layoutChoice.community": "Soubory používají komunitní řady",
  "pendingImports.layoutChoice.failed":
    "Číslování knihovny se nepodařilo uložit.",
  "settings.lifecycleExecutionReason.playbackHold":
    "Pozdrženo: tento titul se přehrává na mediálním serveru.",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "Pozdrženo: mediálního serveru se nepodařilo zjistit, zda se něco přehrává.",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "Pozdrženo: mediální server ukazuje přehrání novější než uložená historie sledování.",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "Pozdrženo: historie mediálního serveru ukazuje přehrání účtem, který historie sledování nezapočítává.",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "Pozdrženo: mediální server nemohl před provedením akce potvrdit historii sledování.",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "Pozdrženo: připojený mediální server nemá odpovídající položku, takže historii sledování nebylo možné před provedením akce ověřit.",
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "Toto pravidlo maže, ale nemá limit titulů na běh, takže jeho akce se neprovádějí. Dál se vyhodnocuje a lze ho zobrazit v náhledu; nastavte limit, aby mohlo zasáhnout.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "Odeslání hledání životního cyklu vyžaduje přijatý záměr potvrzení.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "Odeslání hledání životního cyklu vyžaduje předem přidělené ID běhu úlohy.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Odpovídající titul nebyl nalezen.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "Odpovídající epizody jsou pozastavené nebo se už stahují. Obnovte pozastavené získávání nebo počkejte na dokončení stahování.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "Směrování nepovoluje žádný zapnutý kompatibilní klient pro stahování.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "ID úlohy NZBGet není platné.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "Nastavení KeepHistory v NZBGet je 0, takže dokončená stahování jsou odstraněna dřív, než je Scryer stihne importovat. Nastavte v NZBGet KeepHistory alespoň na 1.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet tuto signaturu požadavku nepodporuje.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "ID fronty NZBGet není platné.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "Tato verze NZBGet je příliš stará. Scryer potřebuje NZBGet 12.0 nebo novější.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "Přeložený artefakt NZB překračuje limit velikosti.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "Obsah stahování NZB je soubor; připravit lze jen nekomprimované NZB nebo NZB ve formátu gzip, zlib či zstd.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "Komprimovaný obsah NZB se nepodařilo dekomprimovat.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "Obsah stahování NZB nevypadal jako xml.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "Kořenový prvek obsahu stahování NZB musí být <nzb>.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED":
    "Dekódování textu XML NZB selhalo.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "Obsah stahování NZB obsahuje data mimo kořenový prvek.",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "Obsah stahování NZB nebyl platné xml: neočekávaný konec souboru.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "Výstupní název není prostý název souboru.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "ID úlohy a náhradní heslo jsou povinné.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "Získávání je pozastaveno pro obsah, který toto vydání pokrývá. Před hledáním ho obnovte.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "Získávání bylo pozastaveno, zatímco toto hledání čekalo. Před hledáním ho obnovte.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr odmítl nastavené přihlašovací údaje.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID":
    "Konfigurace Prowlarru je neplatná.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Nadřazené konfigurace Prowlarru slouží jen ke správě; hledejte přes synchronizované podřízené indexery.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "Dokončení kroku akce životního cyklu musí nést výsledek pokusu.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "Pravidlo životního cyklu už má pro tento titul aktivního kandidáta.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "Průběh sekvence životního cyklu přijímá nejvýše 100 kandidátů na stránku.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "Obecné odeslání úlohy životního cyklu musí začít ve stavu odesílání.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "Značce neúspěšné sekvence životního cyklu chybí ID neúspěšného kroku.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "Přijatá potvrzení úloh životního cyklu vyžadují skutečné ID běhu úlohy.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "Členství v sekvenci životního cyklu je konečné až do potvrzené neshody.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "Přechod potvrzení úlohy životního cyklu musí uvést očekávané stavy.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "Projekce potvrzení sekvence životního cyklu přijímá nejvýše 700 kroků.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "Opakovaný krok akce životního cyklu musí posunout svůj pokus.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "Toto pravidlo životního cyklu má živé kandidáty nebo historii akcí; místo smazání ho vypněte.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "Krok akce životního cyklu neodpovídá uložené identitě své sekvence.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "Převzetí kroku akce životního cyklu musí zahájit běžící pokus s nezáporným číslem.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "Značka neúspěšné sekvence životního cyklu nezachovává předponu svých kroků.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "Převzetí kroku akce životního cyklu má neplatnou identitu cíle.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "Značce úspěšné sekvence životního cyklu chybí úplné doklady o krocích.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "Koncová značka životního cyklu neodpovídá uloženým dokladům o krocích.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "Koncová značka sekvence životního cyklu a koncový stav kandidáta se neshodují.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "Koncová značka sekvence životního cyklu má neplatná očekávaná ID kroků.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED":
    "Plugin už není nainstalován.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "Nastavení pluginu vyžadují nainstalovaný plugin.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "K nahrazení profilů kvality je nutné zadat rozsah.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "K výpisu profilů kvality je nutné zadat rozsah.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "Kopírované sady pravidel musí být běžná uživatelská pravidla.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "Sada pravidel nepatří požadovanému balíčku.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "K odstranění přepsání nastavení je potřeba rozsah a klíč nastavení.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Tento klíč nastavení existuje ve více než jedné kategorii.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "Ke čtení nastavení je potřeba rozsah a klíč nastavení.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "K aktualizaci nastavení je potřeba rozsah a klíč nastavení.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY":
    "Hodnota nastavení nesmí být prázdná.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Konfiguraci poskytovatele titulků se nepodařilo najít.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "Je nutné zadat alespoň jedno pole konfigurace poskytovatele titulků.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY": "Neznámý klíč nastavení.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "Obsah blobu zálohy není platné base64.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "V obsahu blobu zálohy chybí bajty base64.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "Řádek zálohy obsahuje nepodporovanou hodnotu PostgreSQL bytea.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "Obnovená databáze neprošla kontrolou cizích klíčů.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "Řádek zálohy obsahuje celé číslo mimo rozsah SQLite i64.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "Řádek zálohy obsahuje nepodporovanou číselnou hodnotu.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "V řádku zálohy chybí povinný sloupec.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "Řádek zálohy obsahuje null v povinném sloupci.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED":
    "Řádek zálohy se nepodařilo importovat.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID": "Neplatný řádek zálohy.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT":
    "Řádek zálohy musí být objekt.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE":
    "Řádek zálohy se nepodařilo přečíst.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING": "Chybí obsah tabulky zálohy.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "Sada tabulek zálohy neodpovídá aktuálnímu katalogu obnovy.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "Řádek zálohy obsahuje prázdné povinné časové razítko.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "Kontrola migrací databáze selhala; existují čekající migrace.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "Obnova z připravené složky zálohy je podporována jen pro PostgreSQL.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE neobsahoval heslo.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "SCRYER_DB_PASSWORD_FILE se nepodařilo přečíst.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "URL úložiště PostgreSQL musí obsahovat název databáze.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "URL úložiště PostgreSQL musí obsahovat hostitele.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "Heslo PostgreSQL se nepodařilo nastavit v URL úložiště.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "Úložiště PostgreSQL vyžaduje SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE nebo heslo v URL.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "URL úložiště PostgreSQL musí obsahovat výslovné sslmode.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "Režim SSL PostgreSQL není podporován.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "Uživatelské jméno PostgreSQL se nepodařilo nastavit v URL úložiště.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "Úložiště PostgreSQL vyžaduje SCRYER_DB_USER nebo uživatelské jméno v URL.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "Obsah obnovené doménové události se nepodařilo zakódovat.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "Obnovené vysvětlení vydání se nepodařilo zhustit.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "Obnovené vysvětlení vydání se nepodařilo zakódovat.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "Přítomné obnovené vysvětlení vydání bylo zakódováno jako null.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID":
    "Obnovená hodnota obsahuje neplatný JSON.",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "Povinná obnovená hodnota je null.",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "Počet řádků obnovené tabulky neodpovídá záloze.",
  "error.reason.DATASTORE_URL_INVALID": "Neplatná SCRYER_DB_URL.",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "URL úložiště musí používat SQLite nebo PostgreSQL.",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "Typ změny kontextu objevování není podporován.",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND":
    "Hlavní položka domovské stránky objevování nebyla nalezena.",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "Přírůstkové znovunačtení objevování zahrnuje více než 250 změněných položek, což překračuje limit SMG.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "Čekající změna objevování má neplatný JSON předchozí položky.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "Čekající změna objevování má neplatný nezpracovaný JSON položky.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "Čekající změně objevování chybí nezpracovaný JSON položky.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "Čekající změně objevování chybí klíč položky.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "Čekajícímu novému přiřazení v objevování chybí klíč předchozí položky.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "Čekajícímu odebrání z objevování chybí klíč položky.",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Neplatný konfigurační JSON klienta pro stahování.",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Neplatný konfigurační JSON klienta pro stahování.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "Uložená mapování vzdálených cest nejsou platná.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "Řádek mapování vzdálené cesty opakuje vzdálenou cestu, která už je namapována.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "Každý řádek mapování vzdálené cesty musí mít formát REMOTE => LOCAL.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "Místní cesta mapování vzdálené cesty musí být absolutní.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "Vzdálená cesta mapování nesmí končit mezerou.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "Vzdálená cesta mapování nesmí začínat mezerou.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "V řádku mapování vzdálené cesty chybí místní cesta.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "V řádku mapování vzdálené cesty chybí vzdálená cesta.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "U tohoto pluginu neprobíhá žádná instalace.",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "Epizoda nebyla nalezena.",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED":
    "K této knihovně nemáte přístup.",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "Externí účet je už propojen s jinou identitou poskytovatele.",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "Tento účet je už propojen s jiným uživatelem.",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "Verze API externí aplikace není podporována.",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "Verzi externí aplikace se nepodařilo zjistit.",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "Externí aplikace neuvedla verzi API.",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST":
    "Zdrojová URL má neplatného hostitele.",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "Relace importu už neexistuje. Připojte se znovu.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "Zdrojová URL patří jiné aplikaci.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID":
    "Zdrojová URL je neplatná.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "Zdrojová URL nesmí obsahovat řetězec dotazu ani fragment.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "Zdrojovou aplikaci se nepodařilo kontaktovat. Zkontrolujte URL a to, že aplikace běží.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "Zdrojová aplikace odmítla klíč API.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "Příliš mnoho požadavků na zdrojovou aplikaci. Zkuste to za chvíli znovu.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "Zdrojová aplikace nenabízí očekávané API. Zkontrolujte URL a její základní cestu.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "Zdrojová aplikace vrátila odpověď, kterou Scryer nedokázal přečíst.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "Zdrojová aplikace vrátila více dat, než Scryer přijímá.",
  "error.reason.RULE_IMPORT_INVALID_REQUEST":
    "Tento požadavek na import pravidel je neplatný.",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "Tento import už byl spuštěn s jiným zdrojem. Spusťte nový import.",
  "error.reason.RULE_IMPORT_NOT_OWNED":
    "Tento import pravidel neexistuje nebo patří jinému uživateli.",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "Běží příliš mnoho importů pravidel. Počkejte, až jeden skončí.",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED":
    "Pro tento zdroj je vyžadován klíč API.",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer zatím neumí převádět pravidla z tohoto zdroje.",
  "error.reason.RULE_IMPORT_FETCH_FAILED":
    "Pravidla ze zdrojové aplikace se nepodařilo přečíst.",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "Zdroj obsahuje více pravidel, než jeden import přijme.",
  "error.reason.RULE_IMPORT_INTERRUPTED":
    "Import pravidel byl přerušen před dokončením.",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS":
    "Pravidlo s tímto názvem už existuje, proto bylo přeskočeno.",
  "error.reason.RULE_IMPORT_ITEM_FAILED":
    "Toto pravidlo se nepodařilo importovat.",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "Některé profily kvality se ze zdroje nepodařilo přečíst.",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "Zdroj odkazuje na více propojených aplikací, než jeden import přečte.",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "Tento vlastní formát používá podmínky, které Scryer neumí převést, proto nebylo uloženo žádné pravidlo.",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "Tento vlastní formát se nepodařilo přečíst, proto nebylo uloženo žádné pravidlo.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "Profily kvality hodnotí tento formát různě a Scryer některé z nich nedokáže přiřadit k jednomu profilu kvality Scryeru. Pravidlo má skóre 0, dokud ho nezkontrolujete.",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer nedokázal připravit import ze svých vlastních nastavení. Žádná pravidla nebyla uložena.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "Skóre odpovídá profilu kvality Scryeru se stejným názvem.",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "Všechny profily kvality hodnotí tento formát 0, takže pravidlo má skóre 0.",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "Tuto skupinu pravidel se nepodařilo převést, proto byla uložena jako výchozí pravidlo k ručnímu dokončení.",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr vrátil více dat, než jeden import přečte.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "Skupiny pravidel z Maintainerr se nepodařilo přečíst.",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "Katalog pravidel z Maintainerr se nepodařilo přečíst.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "Maintainerr obsahuje více skupin pravidel, než jeden import přijme.",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "Profily kvality Sonarr nebo Radarr vrácené z Maintainerr se nepodařilo přečíst.",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "Tato verze externí aplikace není podporována; je vyžadována novější hlavní verze.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "Kořenovou složku knihovny nelze převzít jako složku titulu.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "Složku nelze porovnat se složkou, kterou vlastní jiný titul.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "Složku, kterou vlastní jiný titul, nelze prohlédnout.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "Složku titulu nelze prohlédnout.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "Složku titulu nelze určit.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "Složku už vlastní jiný titul.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "Zaznamenaná složka titulu je kořenová složka knihovny, ne složka titulu; nejprve opravte složku titulu.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "Složka se překrývá se složkou, kterou vlastní jiný titul.",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "Složku titulu mimo kořenové složky jeho knihovny nelze převzít.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "Cíl obnovení z koše se překrývá se složkou jiného titulu; soubory v koši byly zachovány.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "Cesta obnovení z koše je mimo aktuální složku titulu; před obnovením vyřešte změnu složky.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "Tento titul už vlastní jinou složku.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "Složka titulu se během ukládání změnila. Načtěte stránku znovu a zkuste to znovu.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "Složka titulu musí být absolutní cesta bez přechodu do nadřazené složky.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "Jednotka nebo svazek složky titulu chybí.",
  "error.missingDriveNamed":
    "Složka titulu {{titleFolder}} není dostupná: chybí jednotka nebo svazek {{missingDrive}}.",
  "error.weaverVersionUnsupportedNamed":
    "Torrenty vyžadují Weaver {{requiredVersion}} nebo novější; tento Weaver hlásí verzi {{reportedVersion}}.",
  "error.unprovenLinkLeftBehindNamed":
    "U odkazu vytvořeného v cíli se nepodařilo prokázat, že odpovídá zdroji, a nepodařilo se ho odstranit, takže stále existuje v {{leftBehindPath}}. Zdroj byl zachován; před dalším pokusem tuto cestu zkontrolujte.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "Cesta ke složce titulu je povinná.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "Nastavená kořenová složka médií je prázdná.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "Nastavená kořenová složka médií není adresář.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "Nastavená kořenová složka médií je symbolický odkaz.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "Nastavená kořenová složka médií není dostupná.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "Nastavenou kořenovou složku médií nelze číst.",
  "error.reason.HTTP_API_EXPLORER_DISABLED": "Průzkumník API je vypnutý.",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE":
    "Duplicitní režim přístupu průzkumníka API.",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID":
    "Neplatný režim přístupu průzkumníka API.",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "Relace průzkumníka API se změnila.",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "Průzkumník API vyžaduje webovou relaci.",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID":
    "Neplatná autorizační hlavička.",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND":
    "Balík zálohy se nepodařilo najít.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "Autorizace ke stažení zálohy je neplatná.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "Ke stažení zálohy je vyžadována autorizace.",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID": "Neplatný název souboru zálohy.",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND":
    "Metadata zálohy se nepodařilo najít.",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "Lístek ke stažení zálohy v dotazu URL není přijímán.",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID":
    "Neplatný požadavek na stažení vydání.",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "Výchozí údaje správce se během inicializace změnily.",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "Klíč API s tímto vyhledávacím ID není spravován z prostředí.",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Relace ověření byla zneplatněna.",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED": "Účet Emby je deaktivován.",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "Správce Emby nemůže vypsat klíče API.",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID":
    "Neplatný identifikátor avataru Emby.",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID":
    "Základní URL Emby je neplatná.",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "Základní URL Emby nesmí obsahovat segmenty cesty.",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "Základní URL Emby musí být absolutní URL HTTP(S) bez přihlašovacích údajů, dotazu a fragmentu.",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Neplatné přihlašovací údaje Emby Connect.",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "Účet Emby Connect nemá přístup k nastavenému serveru.",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Přihlášení přes Emby Connect selhalo.",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID":
    "Neplatné přihlašovací údaje Emby.",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID":
    "Přihlašovací údaj Emby je neplatný.",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID":
    "URL koncového bodu Emby je neplatná.",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "Účet Emby musí být místní správce.",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "Identita serveru Emby neodpovídá uloženému připojení.",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "Zadaná URL nepatří serveru Emby.",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "Klíč API Emby je neplatný nebo nemůže vypsat uživatele.",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "Ověření uživatele Emby selhalo.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "Při převzetí musí být uvedena identita externího účtu.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Externí účet se nepodařilo najít.",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "K vytvoření klíče API pro Scryer musí být účet Jellyfin správcem.",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Neplatné přihlašovací údaje správce Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "Token správce Jellyfin nemůže vypsat klíče API.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "Klíč API Jellyfin není dostupný.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "URL klíče API Jellyfin je neplatná.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "Klíč API Jellyfin je neplatný nebo nemá přístup k seznamu uživatelů.",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "URL ověřování Jellyfin je neplatná.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID":
    "Základní URL Jellyfin je neplatná.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "Základní URL připojení Jellyfin nesmí obsahovat dotaz ani fragment.",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Neplatné přihlašovací údaje Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "Zadaná URL se neidentifikovala jako server Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "URL systémových informací Jellyfin je neplatná.",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "URL uživatelů Jellyfin je neplatná.",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID":
    "ID uživatele Jellyfin je neplatné.",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "Klíč API Jellyfin je neplatný nebo nemůže vypsat uživatele.",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "URL uživatele Jellyfin je neplatná.",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Ověření uživatele Jellyfin selhalo.",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "Poslední dostupný způsob přihlášení nelze odebrat.",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "Výzvu k ověření přihlášení se nepodařilo najít.",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "Základní URL mediálního serveru je neplatná.",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "Obnovení mediálního serveru vyžaduje klíč API.",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "Skenování katalogu mediálního serveru vyžaduje klíč API.",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "Čtení signálů z mediálního serveru vyžaduje ID uživatele u poskytovatele.",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "Klient OAuth je vypnutý nebo nedostupný.",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND":
    "Udělení OAuth se nepodařilo najít.",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "Relace mazání přístupového klíče už není aktuální.",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "Relace registrace přístupového klíče už není aktuální.",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED":
    "Změna hesla už není vyžadována.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID":
    "Neplatný ověřovací token Plex.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED":
    "Ověřovací token Plex je povinný.",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "Obnovení Plex vyžaduje vybraný server.",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "Skenování katalogu Plex vyžaduje vybraný server.",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "Účet Plex nemá přístup k nastavenému serveru.",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "Token Plex je neplatný nebo nemůže vypsat uživatele.",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "Relace nahrazení obnovovacích kódů už není aktuální.",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND":
    "Výzvu TOTP se nepodařilo najít.",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND":
    "Přihlašovací údaj TOTP se nepodařilo najít.",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "Relace vypnutí TOTP už není aktuální.",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "Relace registrace TOTP už není aktuální.",
  "error.reason.IDENTITY_USER_NOT_FOUND": "Uživatele se nepodařilo najít.",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND":
    "Nastavení rozhraní uživatele se nepodařilo najít.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "Výzvu WebAuthn se nepodařilo najít.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "Přihlašovací údaj WebAuthn se nepodařilo najít.",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "Aktivní stream importu nebyl nalezen.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "Byl překročen limit složek nebo hloubky při procházení archivu.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "Byl překročen limit položek při procházení archivu.",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "Položka archivu míří mimo složku pro rozbalení.",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "Archivy stahování se rozbalují; import na ně čeká.",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "Složka pro rozbalení stahování obsahuje něco, co pro ni Scryer nevytvořil; obsah zůstane na místě. Vyprázdněte ji a pak import zopakujte.",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "Dřívější rozbalení archivů stahování selhalo; další pokus ještě nenastal.",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "Archivy stahování se nepodařilo rozbalit; import to zkusí později znovu.",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Rozbalování archivů stahování trvalo příliš dlouho; import to zkusí později znovu.",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "Archivy stahování se nepodařilo rozbalit při žádném pokusu; pro další pokus import zopakujte.",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "Rozbalení archivů stahování bylo dříve zablokováno; pro další pokus import zopakujte.",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "Staženo, ale soubor nebyl lepší než ten, který už je v knihovně. Zablokováno na všech indexerech, aby se znovu nestahoval.",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "Rozbalení archivu vyžaduje před přípravou výstupu určený cíl importu.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "Archiv obsahuje archivy vnořené hlouběji než do 2 úrovní.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "Archiv obsahuje více než 16 vnořených archivů.",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "Archiv odpovídá titulu, ale jeho rozbalené soubory nebylo možné přesunout do cíle titulu bez kopírování.",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "Výstupní složka archivu není uvnitř přípravného pracovního prostoru.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "Plugin pro archivy nepodporuje rozbalení tohoto formátu archivu.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "Výstup v manifestu pluginu pro archivy není běžný soubor.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "Manifest pluginu pro archivy uvádí u rozbaleného souboru jinou velikost.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "Výstup pluginu pro archivy obsahuje symbolický odkaz.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "Výstup pluginu pro archivy obsahuje příliš mnoho složek.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "Výstup pluginu pro archivy obsahuje příliš mnoho položek.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "Výstup pluginu pro archivy obsahuje příliš mnoho souborů.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "Výstup pluginu pro archivy překračuje limit 2 TiB.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "Výstup pluginu pro archivy není běžný soubor.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "Výstup pluginu pro archivy je příliš velký.",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "Archiv odpovídá titulu, ale nepodařilo se ho znovu rozbalit do cíle titulu.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "Zdroj archivu leží uvnitř vlastního výstupu rozbalení.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "Metadata zdroje archivu míří mimo zdrojovou složku.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "Metadata zdroje archivu překračují limit položek.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "Metadata zdroje archivu musí určovat běžný soubor.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "Zdroj archivu není běžná složka.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "Zdroj archivu nesmí být symbolický odkaz.",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "Přípravná výstupní složka archivu není prázdná.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Výsledky kontroly importu ze Sonarru nebo Radarru už nejsou k dispozici. Spusťte kontrolu znovu.",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "Import se změnil během žádosti o opakování; obnovte jeho historii.",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "Zaznamenaný úklid nemá platné přiřazení směrování.",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "Lokátor úklidu je použit opakovaně nebo je identita nejednoznačná.",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID":
    "Zaznamenaný stav úklidu je neplatný.",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "Výstupní kořenová složka klienta pro stahování nebude smazána.",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "Obsah klienta pro stahování nebude smazán, protože se překrývá s nastavenou kořenovou složkou knihovny.",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "Klient nehlásí dokončené stahování; opakování importu nemůže znovu spustit neúspěšné nebo probíhající stahování.",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "ID úlohy klienta teď patří jinému stahování; pro zachované soubory použijte ruční import.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "Titulky hlášené klientem nejsou běžný soubor.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "Titulky hlášené klientem jsou bod opětovného zpracování (reparse point).",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "Klient vrátil jinou identitu stahování; obnovte a zkuste to znovu.",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "Dokončené stahování ještě nebylo zaznamenáno; uvolněte ho znovu, až bude.",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "Dokončený zdroj nemá důvěryhodnou identitu stahování; použijte ruční import.",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "Kopie byla v cíli ponechána, protože zdroj už soubor neobsahuje.",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "Nepodařilo se zjistit, zda existující cíl není samotný zdrojový soubor. Nic nebylo odstraněno. Pokud je zobrazena ponechaná cesta, zdroj je tam, a ne pod svým vlastním názvem.",
  "error.reason.IMPORT_DESTINATION_CONTENT_DIFFERS":
    "Cílový název už zabírá soubor, který tento import neumístil, a jeho obsah se liší od zdroje. Oba soubory byly ponechány.",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "Existující cíl je samotný zdrojový soubor, takže odstraněním zdroje by zmizela jediná kopie. Nic nebylo odstraněno.",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "V cíli už je soubor, který tento import neumístil. Nic tam nebylo nahrazeno.",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "Cíle importu disku musí přesně odpovídat jeho výslovným mapováním epizod.",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "Výběr disku nemůže obsahovat samostatný cíl epizody nebo filmu ze seriálu.",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "Neplatný výběr disku nebo překročený limit mapování.",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "Tituly disku vyžadují odlišná, výslovná mapování na jednotlivé epizody.",
  "error.reason.IMPORT_DISK_FULL":
    "Na disku není dost místa pro import souboru.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED":
    "Toto stahování se už importuje.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "Stahování je už vyřízeno; obnovte jeho historii.",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "Toto stahování čeká na sladění opakovaného importu.",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "Stahování je zaneprázdněné nebo se import změnil; obnovte a zkuste to znovu.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Dokončené stahování klienta pro stahování není pro úklid obsahu dostupné.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "Konfigurace klienta pro stahování už tomuto zdroji neodpovídá; použijte ruční import.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND":
    "Klient pro stahování nebyl nalezen.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "Mapování cest klienta pro stahování má nepoužitelnou místní kořenovou složku.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "Kontrolní bod úklidu obsahu klienta pro stahování není složka.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "Úklid obsahu klienta pro stahování vyžaduje nastavené ID klienta.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "Cesta k obsahu klienta pro stahování musí být absolutní.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "Cesta k obsahu klienta pro stahování není soubor, složka ani symbolický odkaz.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "Cesta k obsahu klienta pro stahování je mimo výstupní kořenovou složku klienta.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "Cesta k obsahu klienta pro stahování prochází symbolickým odkazem.",
  "error.reason.IMPORT_DOWNLOAD_FAILED":
    "Stahování selhalo; před importem stahování zopakujte.",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "Stahování obsahuje více než 256 sad archivů.",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "Toto stahování zatím nemá stabilní identitu; jeho zdroje zůstávají zadržené.",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "Import tohoto stahování nemá titul, vůči kterému by bylo možné uvolnění autorizovat.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "Složka obsahu stahování už není skutečnou složkou.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "Složka obsahu stahování má příliš mnoho položek pro bezpečnou inventuru.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "Položka inventury obsahu stahování není bezpečná relativní cesta.",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "Aktuální stav stahování v klientovi se nepodařilo zjistit; zkuste to znovu, až bude jeho historie dostupná.",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "Toto stahování se stále importuje; jeho zdroje uvolněte po dokončení.",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "Nemáte přístup k žádné knihovně.",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED": "Epizodu se nepodařilo načíst.",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "Epizoda nebyla nalezena.",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "Disky s epizodami vyžadují mapování titulů přehrávání; filmové disky nemohou mapovat epizody.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "Nastavení externího importu uvádí stejnou položku vícekrát.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "Duplicitní instanceId v nastavení externího importu.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "Koncept tajemství v nastavení externího importu nesmí být prázdný; místo toho koncept vymažte.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "Tajemství v nastavení externího importu je příliš dlouhé.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "Tajemství v nastavení externího importu nesmí být prázdné.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "Nastavení externího importu podporuje nejvýše 500 přepsání každého druhu.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "Nastavení externího importu podporuje nejvýše 25 klíčů API instancí.",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "Pracovní prostor rozbaleného archivu není přístupný.",
  "error.reason.IMPORT_FILE_NOT_FOUND": "Zdrojový soubor nebyl nalezen.",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "Obsah souboru se od importu změnil; zdroj i položka v klientovi zůstávají zachovány.",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "Úklid obsahu souboru vyžaduje trvalé vlastnictví úlohy.",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "Vlastnictví obsahu souboru není ověřeno; zdroj i položka v klientovi zůstávají zachovány.",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "Stažení, ze kterého toto stahování pochází, se nepodařilo dohledat; uvolněte ho znovu, až to bude možné.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "Importované video nemá základ názvu souboru.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "Importované video nemá nadřazenou složku.",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "Nedostatečný diskový limit pro scénové titulky; pracovní prostor byl zachován.",
  "error.reason.IMPORT_IO_FAILED": "Operace se souborovým systémem selhala.",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED":
    "K této knihovně nemáte přístup.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "ID kandidátů ručního importu musí být jedinečná.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "ID kandidáta ručního importu je povinné.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "Je vyžadován alespoň jeden kandidát ručního importu.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "Cílová epizoda ručního importu nepatří k tomuto titulu.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "Cílová epizoda ručního importu není dostupná.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "Soubor ručního importu musí mít název.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Soubor ručního importu je mimo důvěryhodnou zdrojovou kořenovou složku.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Cesta k souboru ručního importu je mimo důvěryhodnou zdrojovou kořenovou složku.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "Soubor ručního importu není přístupný.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Mapování ručního importu může cílit na epizodu, nebo na propojený film, ne na obojí.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Mapování ručního importu musí cílit na epizodu, nebo na propojený film.",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "Cesta ručního importu není přístupná.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "Aktér požadavku na ruční import už neexistuje.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "V požadavku na ruční import chybí aktér.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "Cílový film ze seriálu pro ruční import nepatří k tomuto titulu.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "Cílový film ze seriálu pro ruční import není dostupný.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "Zdroj ručního importu má konfliktní kanonickou identitu stahování.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE":
    "Zdroj ručního importu není soubor.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "Zdrojová kořenová složka ručního importu není soubor ani složka.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "Zdrojová kořenová složka ručního importu je povinná.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "Zdrojová kořenová složka ručního importu není přístupná.",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Titul ručního importu neodpovídá odeslání ze Scryeru, které toto stahování získalo.",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "Ručně zvolený titul není ten, pro který bylo toto stahování odesláno.",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "Namapovaná epizoda disku už nepatří k titulu importu.",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Soubor médií se změnil dřív, než byla zveřejněna metadata importu.",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND": "Soubor médií nebyl nalezen.",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "Tento soubor nelze bezpečně vylepšit, protože se nepodařilo určit žádnou nastavenou kořenovou složku médií.",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "Více scénových titulků míří do stejného cíle; zdroje byly zachovány.",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "Toto stahování vlastní novější pokus o import; obnovte jeho historii.",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES":
    "Tento import nezadržuje své zdroje.",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "Není k dispozici žádný dokončený pokus o import, který by šlo zopakovat; použijte ruční import.",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "Identita úklidu NZBGet se změnila.",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "Odebrání z historie NZBGet by smazalo zachovaná nebo neověřená data.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "Nadřazená složka pro nativní mazání NZBGet není dostupná.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "Cesta pro nativní mazání NZBGet není ověřena.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "Údaje NZBGet pro úklid tohoto stahování už nejsou k dispozici.",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "Upgrade byl odmítnut, protože starý soubor je mimo aktuální kořenové složky médií; ponechte starou kořenovou složku nastavenou, dokud nebudou existující soubory přesunuty, nahrazeny nebo smazány.",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "Vlastnictví složky obsahu není ověřeno; smazání sdílené složky bylo odmítnuto.",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "Obsah se překrývá s kořenovou složkou koše.",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "Cesta k obsahu klienta pro stahování nesmí být kořen souborového systému ani obsahovat přechody mezi složkami.",
  "error.reason.IMPORT_PERMISSION_DENIED":
    "Souborový systém odepřel importu přístup.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Výsledky kontroly importu z Prowlarru už nejsou k dispozici. Spusťte kontrolu znovu.",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "Záznam importu je v rozporu s identitou dokončeného zdroje; použijte ruční import.",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "Upgrade byl odmítnut, protože pro kořenovou složku starého souboru se nepodařilo určit nastavení koše.",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "Starý soubor nebyl během upgradu nahrazen, protože to není běžný soubor.",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "Uvolnění těchto zdrojů uvolní také import titulu, pro který nesmíte řešit importy.",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "Import nebyl nalezen.",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "Toto opakování importu už běží nebo čeká na sladění.",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND":
    "Záznam opakovaného importu nebyl nalezen.",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "Automatické opakování importu bylo zastaveno: opakované pokusy nepřinesly žádný pokrok. Po odstranění příčiny import zopakujte.",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Uložený výběr disku se změnil dřív, než byla zveřejněna metadata importu.",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "Byl překročen limit celkové velikosti scénových titulků; pracovní prostor byl zachován.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "Kontext doručení scénových titulků není dostupný.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "Cíl scénových titulků už existuje s jiným obsahem; zdroj byl zachován.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "Byl překročen limit položek ve složce scénových titulků.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "Byl překročen limit zanoření složek scénových titulků.",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "Byl překročen limit počtu souborů scénových titulků; pracovní prostor byl zachován.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "Popisovač scénových titulků leží mimo vlastní pracovní prostor nebo je bodem opětovného zpracování.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "Cesta popisovače scénových titulků není platné UTF-16.",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "Scénové titulky leží mimo vlastní pracovní prostor.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "Scénové titulky nejsou běžný soubor omezené velikosti.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "Scénové titulky nejsou běžný soubor.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "Neplatná část cesty scénových titulků.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "Cesta scénových titulků obsahuje symbolický odkaz.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID":
    "Neplatná cesta scénových titulků.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "Cesta scénových titulků nemá název souboru.",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "Byl překročen limit velikosti scénových titulků.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "Příprava scénových titulků vyžaduje vlastní pracovní prostor archivu.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "Přípravný pracovní prostor scénových titulků není dostupný.",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "Identita pracovního prostoru scénových titulků se změnila.",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "Plánované skripty vyžadují plán.",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "Skript nebyl nalezen.",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "Spouštěč skriptu nelze po jeho vytvoření změnit.",
  "error.reason.IMPORT_SOURCE_JOB_FAILED": "Zdrojové stahování selhalo.",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE":
    "Zdroj ručního importu není dostupný.",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "Zopakovat lze jen neúspěšné nebo přeskočené importy.",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "Starý soubor nebyl během upgradu nahrazen, protože je to symbolický odkaz.",
  "error.reason.IMPORT_UNAVAILABLE": "Import už nelze zrušit.",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH":
    "Nebezpečná cesta položky archivu.",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "Existující soubor byl ponechán, protože příprava jeho náhrady selhala.",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "Upgrade byl odmítnut, protože cesta ke koši není bezpečná.",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "K provedení této akce nemáte oprávnění.",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "Klíč API vypadá jako maskovaný zástupný text – zadejte skutečný klíč.",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "K otestování HTTP/3 CONNECT přes cíl přiřaďte indexer.",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "Základní URL nesmí obsahovat vložené přihlašovací údaje.",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED":
    "Základní URL musí obsahovat hostitele.",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "Základní URL musí používat http nebo https.",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "Proxy pro řešení výzev nepřijímají uživatelské jméno ani heslo.",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED": "ID klienta je povinné.",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED":
    "Název klienta nesmí být prázdný.",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED": "Typ klienta je povinný.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "Toto stahování se už zpracovává.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "Stahování je už vyřešeno; není co ignorovat.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "Konfigurace klienta pro stahování je neplatná.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "Konfigurace klienta pro stahování nebyla nalezena.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "Klient pro stahování nepodporuje všechny rodiny protokolů, které indexer vyžaduje.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "Tento klient pro stahování nepodporuje opakování s heslem.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "Je nutné zadat alespoň jedno pole klienta pro stahování.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "ID položky klienta pro stahování je povinné.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "Název klienta pro stahování je povinný.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Tento typ klienta pro stahování není podporován.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "Toto stahování teď není ve stavu, kdy by ho šlo importovat ručně.",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Odeslané stahování nebylo nalezeno.",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE":
    "Stahování už není k dispozici pro ruční import.",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "Před testováním odchozí trasy tuto proxy zapněte.",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "Povinné pole je prázdné.",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "Zadržené zdroje se nepodařilo vyřídit.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "Koncový bod HTTP/3 CONNECT musí mít tvar https://host[:port] bez cesty, dotazu a fragmentu.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "HTTP/3 CONNECT vyžaduje koncový bod https.",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "Základní URL HTTP proxy musí používat http nebo https.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "ID konfigurace indexeru je povinné.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID":
    "Konfigurace indexeru je neplatná.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "Nastavení indexeru musí být objekt JSON.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND":
    "Konfigurace indexeru nebyla nalezena.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "Test připojení indexeru nevrátil platný dokument schopností Newznab.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "Test připojení indexeru selhal.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "Test připojení klienta pro stahování selhal.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "Indexer se nepodařilo kontaktovat.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "URL připojení indexeru je povinná.",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "Tento indexer nepodporuje torrenty, proto mu nelze přiřadit profil seedování.",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "Je nutné zadat alespoň jedno pole indexeru.",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED": "ID indexeru je povinné.",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED":
    "Název indexeru nesmí být prázdný.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "Plugin indexeru deklaruje více než jedno pole URL připojení.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "Poskytovatel indexeru nedeklaruje podporovanou rodinu protokolů.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "Tento typ poskytovatele indexeru není podporován.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "Poskytovatel indexeru není dostupný.",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED":
    "Indexer požadavek odmítl.",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Nastavení indexeru se během ověřování změnilo; načtěte je znovu a otestujte znovu.",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED":
    "K této knihovně nemáte přístup.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "Spravované podřízené indexery nelze synchronizovat přímo.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "Spravované podřízené indexery řídí synchronizace jejich nadřazeného indexeru.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "Spravované podřízené indexery řídí synchronizace jejich nadřazeného indexeru a nelze je upravovat přímo.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "Spravovaný podřízený indexer vyžaduje podřízený klíč.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "Spravovaný podřízený indexer vyžaduje nadřazený indexer.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "Plán spravovaných podřízených indexerů uvádí stejný podřízený klíč vícekrát.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Každá položka spravovaného podřízeného indexeru potřebuje podřízený klíč.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "Spravovaný podřízený indexer vyžaduje název.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "Spravovaný podřízený indexer vyžaduje typ poskytovatele.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "Směrování spravovaného podřízeného indexeru uvádí stejný rozsah vícekrát.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "Rozsah směrování spravovaného podřízeného indexeru není podporován.",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "Spravované indexery nemohou používat proxy; řešení výzev zajišťuje spravující aplikace.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "Kandidát ručního importu není dostupný.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "Soubory ručního importu už nejsou dostupné.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_OTHER_PICK_QUEUED":
    "Jiný ruční import tohoto stahování s jinými volbami už čeká ve frontě nebo běží. Tento nebyl použit: počkejte, až se dokončí, a pak importujte znovu.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "Výběr ručního importu se změnil; znovu otevřete dialog importu.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "Titul výběru ručního importu není dostupný.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "Výběr ručního importu není dostupný; znovu otevřete dialog importu.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Titul ručního importu neodpovídá odeslání ze Scryeru, které toto stahování získalo.",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "Namapovaný klient pro stahování už neexistuje.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "Maximální počet dotazů za minutu musí být alespoň 1, nebo prázdný pro neomezený počet.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "Maximální počet dotazů za minutu se nastavuje u každého spravovaného indexeru, ne u indexeru, který je synchronizuje.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "Soubor určený ke smazání pravidly životního cyklu se změnil; je nutné nové vyhodnocení.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "Otisk mazání pravidly životního cyklu se změnil.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "Cíle mazání pravidly životního cyklu se změnily; je nutné nové vyhodnocení.",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND": "Soubor médií nebyl nalezen.",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "Identita média je v rozporu s navrženou složkou titulu.",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "Tento soubor nelze smazat ani obnovit, protože nejsou dostupné žádné nastavené kořenové složky médií.",
  "error.reason.LIBRARY_NAME_REQUIRED": "Název knihovny je povinný.",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "Pro bezpečné mazání nejsou dostupné žádné nastavené kořenové složky.",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "Tento titul má soubory, takže jeho číslování v knihovně se mění jen společně s přejmenováním, které je přesune.",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "Tento čekající import nečeká na volbu číslování v knihovně.",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "Některé soubory nelze přesunout podle nového číslování, proto nebylo změněno.",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "Rozložení epizod pro toto číslování se nepodařilo uložit, takže číslování i soubory zůstaly beze změny.",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "Číslování bylo změněno, ale jeho rozložení epizod se nepodařilo uložit a předchozí číslování se nepodařilo obnovit. Žádné soubory nebyly přesunuty.",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "Jedna nebo více vybraných epizod nepatří k cílovému titulu.",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "Na seznam blokovaných lze přidat jen titulky stažené od poskytovatele.",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE":
    "Vlastněná složka není dostupná.",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT":
    "Cesta nesmí vést mimo svou kořenovou složku.",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "Cesta nebo šablona pojmenování obsahuje neplatnou část cesty; používejte jen relativní, neprázdné části jiné než . a ..",
  "error.reason.LIBRARY_PATH_INVALID": "Cesta musí být absolutní.",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY": "Cesta knihovny není složka.",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "Tuto cestu nelze smazat ani obnovit, protože je mimo nastavené kořenové složky médií.",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "Tento čekající import se už řeší.",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "Složka čekajícího importu neobsahuje žádné soubory k připojení.",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "Čekající import nemá známý titul.",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "Soubor čekajícího importu není dostupný.",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED":
    "ID čekajícího importu je povinné.",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "Příliš mnoho čekajících importů k ignorování najednou.",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND":
    "Čekající import nebyl nalezen.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "Cesta čekajícího importu je složka, ne soubor, takže ji nelze přiřadit k epizodám; její zastaralé propojení s titulem bylo zrušeno, proto znovu načtěte čekající importy a připojte složku k titulu znovu.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID":
    "Cesta čekajícího importu chybí nebo je neplatná.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE":
    "Cesta čekajícího importu není soubor.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "Cesta čekajícího importu není soubor ani složka.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "Cesta čekajícího importu nemá nadřazenou složku.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "Cesta čekajícího importu není dostupná.",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "Čekající import vyžaduje výslovné přiřazení epizod.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "Zaznamenaná cesta média nemá složku.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Zaznamenaná cesta média je mimo složku jeho titulu.",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Zaznamenaná cesta titulků je mimo složku jejich titulu.",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "Tento soubor nelze přesunout do koše, protože cesta ke koši není bezpečná.",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "ID položky koše není platné neprůhledné ID.",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "Tento soubor nelze smazat ani obnovit, protože to není běžný soubor.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "Přejmenování je pro tento typ médií vypnuté.",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING":
    "Pro tento titul už probíhá přejmenování.",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP":
    "Vybrané složky titulů se překrývají.",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "Navržená cesta přejmenování leží mimo kořenovou složku knihovny.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "Soubory se po náhledu přejmenování změnily. Zobrazte náhled přejmenování znovu.",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "Požadovaný typ média neodpovídá typu média titulu.",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND": "Knihovna nebyla nalezena.",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "Pro tento typ média nejsou nastaveny žádné kořenové složky knihovny.",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "Tuto kořenovou složku už používá jiná knihovna.",
  "error.reason.LIBRARY_ROOT_CANNOT_USED":
    "Tuto kořenovou složku nelze použít.",
  "error.reason.LIBRARY_ROOT_DUPLICATED":
    "Kořenové složky musí být v rámci knihovny jedinečné.",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "Stejná kořenová složka je uvedena dvakrát. Ponechte pro každou kořenovou složku jednu položku.",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "Kořenové složky potvrzené k odebrání už neodpovídají ukládaným změnám. Znovu načtěte knihovnu a zkuste to znovu.",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "Toto uložení by odebralo kořenové složky, které nebyly potvrzeny. Znovu načtěte knihovnu a před uložením kořenové složky zkontrolujte.",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "Tato složka už je kořenovou složkou této knihovny. Ponechte stávající kořenovou složku místo jejího opětovného přidání.",
  "error.reason.LIBRARY_ROOT_REQUIRED":
    "Knihovny vyžadují alespoň jednu kořenovou složku.",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "Titul v odebírané kořenové složce se právě přesouvá nebo maže. Zkuste to znovu po dokončení.",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING": "Skenování knihovny už probíhá.",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "Relaci skenování knihovny nelze zrušit.",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "Složka není platnou hranicí titulu pro skenování.",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND":
    "Relace skenování knihovny nebyla nalezena.",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED":
    "Skenování knihovny není pro tento typ média podporováno.",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "Mazání podle zásad s rozsahem nemůže odstraňovat složky.",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "Vybraná složka je organizační složka nebo má smíšené uspořádání titulů; vyberte složku titulu, která obsahuje jeho média.",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "Tento soubor nelze smazat ani obnovit, protože je to symbolický odkaz.",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "Šablona pojmenování obsahuje nespárovanou závorku.",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "Šablona pojmenování musí obsahovat token identity.",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "Volitelná skupina šablony je neplatná.",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED": "Šablona přejmenování je povinná.",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "Šablona pojmenování používá nepodporovaný token.",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "Titul už v této knihovně existuje.",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY":
    "Složka titulu není složka.",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "Složka titulu se překrývá s jiným titulem; mazání médií bylo odmítnuto.",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED": "Identita titulu je povinná.",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "Duplicitní ID titulu v požadavku na přejmenování.",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "Skenování knihovny titulu je podporováno jen pro tituly s epizodami.",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER": "Titul nemá vlastní složku.",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA":
    "Titul nemá žádná zaznamenaná média.",
  "error.reason.LIBRARY_TITLE_REQUIRED":
    "K přejmenování je nutný alespoň jeden titul.",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "Neuzavřený token složky epizod.",
  "error.reason.LIST_ACCOUNT_DISABLED": "Účet je deaktivován.",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND":
    "Propojení účtu se seznamy nebylo nalezeno.",
  "error.reason.LIST_ACCOUNT_NOT_FOUND": "Účet seznamů nebyl nalezen.",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Přidávání a hledání vyžadují oprávnění ke správě titulů.",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK":
    "Propojení účtu se nepodařilo zahájit.",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Změny při odchodu ze seznamu vyžadují oprávnění ke správě titulů.",
  "error.reason.LIST_EXCLUSION_NOT_FOUND": "Výjimka seznamu nebyla nalezena.",
  "error.reason.LIST_OWNER_DISABLED": "Vlastník seznamu je deaktivován.",
  "error.reason.LIST_OWNER_NOT_FOUND": "Vlastník seznamu nebyl nalezen.",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "Osobní seznamy nejsou pro tohoto člena povoleny.",
  "error.reason.LIST_PROVIDER_NOT_FOUND": "Poskytovatel seznamu nebyl nalezen.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "Účet tohoto seznamu se během požadavku změnil. Obnovte stránku a zkuste to znovu.",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND": "Odběr seznamu nebyl nalezen.",
  "error.reason.LIST_TITLE_NOT_FOUND": "Titul nebyl nalezen.",
  "error.reason.LIST_USER_NOT_FOUND": "Uživatel nebyl nalezen.",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "Katalog nemůže namapovat soubor mimo zaznamenanou složku titulu. Nejprve opravte mapování jeho složky.",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "Cesta tohoto titulu v katalogu je nejednoznačná. Před přesunem opravte mapování jeho složky.",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "Potvrzený plán nemá pro tento titul žádné pokyny.",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "Soubory se nepodařilo porovnat. Zkontrolujte, zda jsou čitelné, a zkuste to znovu; zdroj byl zachován.",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "Cíl se během porovnávání změnil. Zdroj byl zachován; zkuste to znovu, až se soubory přestanou měnit.",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "Kopie v cíli už neobsahuje obsah, u kterého tento přesun prokázal shodu se zdrojem. Zdroj byl zachován; zkuste to znovu, aby se soubory znovu porovnaly.",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "V cíli není pro tento soubor dost volného místa. Zdroj byl zachován; uvolněte tam místo a zkuste to znovu.",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "Přípravnou cestu v cíli obsadil soubor, který tento přesun nezapsal. Oba soubory byly zachovány; tento soubor přesuňte nebo odstraňte a zkuste to znovu.",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer nemá povolení zapsat tento soubor do cíle. Zdroj byl zachován; zkontrolujte oprávnění složky a zkuste to znovu.",
  "error.reason.LOCATION_DESTINATION_REQUIRED":
    "Zvolte cílovou knihovnu nebo kořenovou složku.",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND":
    "Cílový titul nebyl nalezen.",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "Existující cesta není běžný soubor. Vyřešte konfliktní cestu a zkuste to znovu; zdroj byl zachován.",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "Soubor se změnil před úklidem zdroje. Zdroj byl zachován; zkuste to znovu, aby se znovu porovnal.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "Soubor se změnil během porovnávání. Zdroj byl zachován; zkuste to znovu, až se soubory přestanou měnit.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING":
    "Soubor se změnil během výpočtu hashe.",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "Složku už vlastní jiný titul; zvolte prohození nebo převzetí.",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "Složka není uvnitř kořenové složky této knihovny.",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "Složku nevlastní jiný titul, takže toto řešení neplatí.",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "Složka je kořenová složka knihovny, ne složka titulu.",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED": "Cesta ke složce je povinná.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "Doplňování úplných hashů už běží.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED":
    "Doplňování úplných hashů bylo zrušeno.",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND": "Knihovna nebyla nalezena.",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND":
    "Kořenová složka knihovny nebyla nalezena.",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED":
    "Sloučení těchto titulů je zablokováno.",
  "error.reason.LOCATION_MERGE_UNAVAILABLE":
    "Sloučení nemá platné mapování identity.",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "Na stejnou cestu by odkazoval více než jeden záznam katalogu. Před potvrzením ručního přesunu tento konflikt v katalogu vyřešte.",
  "error.reason.LOCATION_OPERATION_NOT_FOUND":
    "Operace s umístěním nebyla nalezena.",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "Zdrojové knihovny operace s umístěním nejsou dostupné.",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "Tato operace s umístěním stále běží; nejprve ji zrušte nebo počkejte, až skončí.",
  "error.reason.LOCATION_OWNERSHIP_BUSY":
    "Tyto položky aktuálně vlastní operace s umístěním.",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "Složka nesmí obsahovat části . ani ..",
  "error.reason.LOCATION_PATH_NOT_FOUND": "Cesta nebyla nalezena.",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "Vybraná složka vede mimo kořenovou složku knihovny.",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "Zaznamenaná složka titulu je kořenová složka knihovny, ne složka k prohození; místo toho složku převezměte.",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING": "Obnova už probíhá.",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "Obnova už byla potvrzena; chybějící potvrzení nemůže povolit další kopii.",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "Bylo dosaženo limitu vyhledávání obsahu.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Žádná z nadřazených složek cíle obnovy neexistuje.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "Cíl obnovy není platná složka titulu.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "Cíl se během vyhledávání obsahu změnil.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "Cíl se nepodařilo převzít; původní i připravené soubory byly zachovány.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "Obsah cíle neodpovídá; oba soubory byly zachovány.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "Hashi chybějícího zdroje odpovídá více cílových souborů.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Žádný cílový soubor neodpovídá hashi celého obsahu chybějícího zdroje.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "Název a velikost chybějícího zdroje má více než jeden cílový soubor.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "Žádný cílový soubor nemá název a velikost chybějícího zdroje.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "Byl překročen limit inventury vygenerovaného cíle.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "Plán obnovy nemá cíl.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "Cíl je mimo knihovnu titulu.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "Překrývající se cílovou složku vlastní jiný titul.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "Nadřazená položka cíle obnovy není složka.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "Cíl nemá nadřazenou složku.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "Cíle souborů obnovy kolidují nebo vedou mimo složku titulu.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "Cíl je už přiřazen k jinému záznamu média.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "Žádná prokázaná kořenová složka cíle.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN": "Žádný prokázaný cíl.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "Vygenerovaný cíl obsahuje nesouvisející obsah; vlastnictví zůstává nevyřešené.",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "Obnova nesleduje cesty s tečkovými segmenty.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "Identita v souborovém systému není dostupná.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "Identita v souborovém systému není podporována.",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "Soubor obnovy není v uloženém plánu.",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "Zdrojový nebo cílový soubor sleduje jiný titul.",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "Bylo dosaženo limitu vyhledávání složek; žádná automatická oprava.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "Tento titul identifikuje více složek.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "Přesná identita složky se změnila; vlastnictví zůstává nevyřešené.",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "Vlastnictví neprokazuje žádné médium ani složka s přesným ID.",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "Identita sledované složky je v rozporu s titulem.",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED": "Chybí úplný hash.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "Vygenerovaný cíl není zaznamenanou složkou této obnovy.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "Vygenerovaný cíl není složka.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "Vygenerovaný cíl už existuje bez dokladu o vlastnictví.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "Doklady o identitě složky si odporují.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "Doprovodný soubor identity není podporován nebo je příliš velký.",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "Obnova vyžaduje nezávislou kopii v cíli, ne pevný odkaz.",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "Médium neleží volně v poškozené nadřazené složce.",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "Médium nemá nadřazenou složku.",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "Obnova vyžaduje absolutní nativní cestu v souborovém systému.",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "Vlastnictví titulu se změnilo; originály byly zachovány.",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE":
    "Cesta obnovy není dostupná.",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND": "Plán obnovy nebyl nalezen.",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED":
    "Nepodporovaný plán obnovy.",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "Cíl obnovy se překrývá s nastaveným úložištěm koše.",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED":
    "Obnova vyžaduje běžný soubor.",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "Obnova nesleduje body opětovného zpracování.",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "Kořenové složky knihovny se změnily; obnova potřebuje nový plán.",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "Knihovna titulu nemá nastavené kořenové složky.",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "Vlastnictví titulu není případem poškozené kořenové složky.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "Kořen knihovny pro tuto obnovu už není nastaven.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "Vybraná kořenová složka nebyla nalezena.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "Vybraná kořenová složka není pod poškozenou nadřazenou složkou.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Chybí zdroj i cíl.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED":
    "Zdroj se během ověřování změnil.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "Chybějící zdroj nemá doklad o celém obsahu.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "Název zdrojového souboru není dostupný.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "Chybějící zdroj nemá ověřený úplný hash.",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "Sledovaný zdroj není v prokázané složce ani volně v poškozené nadřazené složce.",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "Nadřazená složka zdroje není dostupná.",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN":
    "Obnova nesleduje symbolické odkazy.",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "Titul se během obnovy změnil; původní mapování byla zachována.",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND": "Titul nebyl nalezen.",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "Sledovaná média se změnila; originály byly zachovány.",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "Související soubor médií se nepodařilo přenést. Jeho doprovodné soubory byly zachovány.",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "Přenos souvisejících médií byl přerušen. Zdroj byl zachován.",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "Přesun kořenové složky se týká jedné knihovny; pro výběr z více knihoven zvolte cílovou knihovnu.",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED":
    "Zvolte pro tuto kořenovou složku novou cestu.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Tato kořenová složka není nastaveným kořenem knihovny.",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "Vybraná složka se překrývá se složkou jiného titulu; vlastnictví nebylo změněno.",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE":
    "V tomto výběru není nic k přesunu.",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "Úklid odložil zdroj stranou, aby ho odlišil od kopie, a nepodařilo se ho vrátit pod jeho vlastní název. Zůstává tam, kam byl odložen, a nic nebylo odstraněno.",
  "error.setAsideSourceKeptNamed":
    "Úklid odložil zdroj stranou, aby ho odlišil od kopie, a nepodařilo se ho vrátit pod jeho vlastní název. Zůstává v {{leftBehindPath}} a nic nebylo odstraněno.",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "Zdroj se před úklidem změnil; byl zachován.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "Zdroj se změnil během umísťování souboru.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "Zdroj se během přenosu změnil. Byl zachován; zkuste to znovu, až se soubor přestane měnit.",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "Zdroj nebo cíl se před úklidem změnil.",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "Zdroj a cíl jsou stejná cesta.",
  "error.reason.LOCATION_STALE_PLAN": "Plán se změnil. Zobrazte znovu náhled.",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "Tento titul nevlastní žádnou složku k prohození; místo toho složku převezměte.",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "Vyberte alespoň jeden titul k přesunu.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "Přenesený soubor je nutné znovu ověřit, než bude možné aktualizovat jeho záznam v katalogu.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "Ověření přeneseného souboru ještě neskončilo. Jeho záznam v katalogu zůstal beze změny.",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "U odkazu vytvořeného v cíli se nepodařilo prokázat, že odpovídá zdroji, a nepodařilo se ho odstranit, takže tam stále je. Zdroj byl zachován; před dalším pokusem tuto cestu zkontrolujte.",
  "error.reason.LOCATION_VERIFICATION_FAILED":
    "Ověření přeneseného souboru selhalo.",
  "error.reason.LOCATION_VERIFICATION_MISMATCH": "Cíl neprošel ověřením.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "Toto pravidlo už ve vaší knihovně provedlo akce a jeho smazání by vymazalo záznam o tom, co udělalo. Místo toho ho nastavte na Vypnuto: pravidlo se okamžitě zastaví a jeho historie zůstane.",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "Nejednoznačné pokrytí souborů pravidly životního cyklu.",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "Počet kandidátů se změnil. Před zapnutím zkontrolujte aktuální počet.",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "Mazání podřízených položek vyžaduje epizodu nebo sérii.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "Toto pravidlo právě sleduje tituly a jeho smazání by je beze stopy zahodilo. Místo toho ho nastavte na Vypnuto, nebo nejprve vymažte kandidáty.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles má nekompatibilní předpoklad Unmonitor.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles vyžaduje dřívější krok Unmonitor.",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND":
    "Výjimka z pravidel životního cyklu nebyla nalezena.",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "Povinné pole je prázdné.",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "Vlastnictví souboru pro životní cyklus se změnilo.",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "Cílové soubory životního cyklu se změnily; je nutné další vyhodnocení.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID":
    "Ochranná lhůta musí být nula nebo více dní.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "Ochranná lhůta smí být nejvýše 3650 dní (deset let).",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES":
    "Filmové tituly nemají seznam epizod.",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Toto pravidlo čte fakty o konkrétních lidech, takže jeho uložení vyžaduje oprávnění spravovat oprávnění. Požádejte o uložení správce, nebo pravidlo přepište bez těchto faktů.",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "Náhled přijímá nejvýše 50 titulů.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "Náhled vyžaduje jeden až padesát subjektů.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "Subjekt náhledu chybí, leží mimo knihovny pravidla, nebo nepatří k vybraným titulům a rozsahu.",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "Pravidlo se během potvrzování změnilo; před zapnutím mazání ho zkontrolujte znovu.",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "Konfiguraci pravidla je před zapnutím mazání nutné znovu zkontrolovat; otevřete potvrzení znovu.",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED":
    "Vyhodnocení pravidla selhalo.",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED":
    "Pravidlo životního cyklu se nepodařilo zkompilovat.",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND":
    "Sada pravidel životního cyklu nebyla nalezena.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "Toto pravidlo je součástí Scryeru a nelze ho upravit. Lze ho zobrazit a změnit jeho stav.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "Toto pravidlo je součástí Scryeru a nelze ho smazat. Místo toho ho nastavte na Vypnuto.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "Toto pravidlo je součástí Scryeru a nelze ho přejmenovat.",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID":
    "Zdroj pravidla životního cyklu je neplatný.",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "Akce tohoto pravidla nikdy nic nemění, takže může běžet jen jako zkušební běh.",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED": "Ověření pravidla selhalo.",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "Parametry kroku sekvence životního cyklu jsou neplatné.",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED":
    "ID subjektu životního cyklu je povinné.",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID":
    "Neplatný druh subjektu životního cyklu.",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "Subjekt životního cyklu nebyl nalezen, nebo už k tomuto titulu nepatří.",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "Identita kandidáta na zrušení sledování neodpovídá jeho titulu.",
  "error.reason.MEDIA_ANALYSIS_INVALID": "Výsledek analýzy médií je neplatný.",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "Počet pracovních procesů pro obrázky musí být dva nebo čtyři.",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "Kodér JPEG z mezipaměti vrátil neplatný AVIF.",
  "error.reason.MEDIA_CACHED_WEBP_INVALID":
    "Kodér JPEG z mezipaměti vrátil neplatný WebP.",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG": "Obrázek v mezipaměti není JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED":
    "JPEG z mezipaměti se nepodařilo dekódovat.",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "Neplatná velikost JPEG v mezipaměti nebo cílová šířka.",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED":
    "Nepodporovaný druh JPEG v mezipaměti.",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE":
    "JPEG v mezipaměti překračuje limit velikosti zdroje.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE":
    "Prodloužení nároku musí být v budoucnosti.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "Prodloužení nároku musí prodloužit platný konečný pronájem.",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND": "Kolekce nebyla nalezena.",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY":
    "Je nutné zadat alespoň jedno pole kolekce.",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND":
    "Cílová knihovna nebyla nalezena.",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "Analýza disku vyžaduje kontrolu, než budou epizody zpřístupněny.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "Mapování epizod disku vyžaduje obraz ISO.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE":
    "Duplicitní mapování epizody disku.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "Neplatné nebo neúplné mapování epizody disku.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "Byl překročen limit mapování epizod disku.",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "Epizoda disku patří k jinému titulu nebo už neexistuje.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_DISC":
    "Titul disku lze vybrat jen pro obraz ISO nebo složku Blu-ray.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "Výběr z disku vyžaduje obraz ISO.",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "Délka titulu disku je nepravděpodobná pro epizodu, ke které je namapován.",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "Každá epizoda a každý odlišný titul přehrávání se může objevit jen v jednom mapování.",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "Mapování epizod vyžaduje titul seriálu.",
  "error.reason.MEDIA_EPISODE_NOT_FOUND": "Epizoda nebyla nalezena.",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY":
    "Je nutné zadat alespoň jedno pole epizody.",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS":
    "Externí ID už odpovídají více titulům.",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND":
    "Knihovna pro typ média nebyla nalezena.",
  "error.reason.MEDIA_FILE_NOT_FOUND": "Soubor média nebyl nalezen.",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED":
    "Vlastnictví souboru média se změnilo.",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED": "Obrázek se nepodařilo dekódovat.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY":
    "Rozměry obrázku musí být nenulové.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "Tento obrázek má víc pixelů, než smí mít obrázek titulu.",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED":
    "Formát obrázku se nepodařilo zjistit.",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED":
    "Nepodporovaný formát obrázku.",
  "error.reason.MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED":
    "Tento progresivní JPEG používá podvzorkování barev, které Scryer neumí dekódovat.",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "Obraz neobsahuje žádné rozpoznané tituly disku.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "Data odpovědi proxy obrázků neodpovídají jejímu typu obsahu.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "Nepodporovaný typ obsahu proxy obrázků.",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE":
    "Odpověď proxy obrázků je příliš velká.",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED":
    "Neschválený zdroj proxy obrázků.",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "Zdroj obrázku neprošel ověřením veřejné HTTP adresy URL.",
  "error.reason.MEDIA_IMAGE_TRUNCATED":
    "Soubor obrázku je neúplný: jeho data končí před posledním pixelem.",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND": "Knihovna nebyla nalezena.",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY":
    "Cesta knihovny musí být složka.",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE": "Chyba cesty knihovny.",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "Tato kořenová složka knihovny už je nastavena.",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND":
    "Kořenová složka knihovny nebyla nalezena.",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "Tato složka už je kořenovou složkou této knihovny. Ponechte stávající kořenovou složku místo jejího opětovného přidání.",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY":
    "Cesta kořenové složky knihovny nesmí být prázdná.",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "Kořenovou složku knihovny nelze odebrat, dokud na ni odkazují tituly.",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE":
    "Nárok životního cyklu už není živý.",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND": "Účet seznamů nebyl nalezen.",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND":
    "Výjimka seznamu nebyla nalezena.",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING":
    "Chybí výběr filmu ze seznamu.",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND":
    "Odběr seznamu nebyl nalezen.",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND":
    "Operace s umístěním nebyla nalezena.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "Namapovaný titul disku má neúplnou nebo nepodporovanou analýzu.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "Namapovaný titul disku nemá zjištěnou délku.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "Namapovaný titul disku už neexistuje; zkontrolujte mapování.",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "Namapovaná epizoda nepatří k tomuto titulu.",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "Namapujte každý úplný titul disku na jednu epizodu; spojené epizody vyžadují samostatně vytvořené tituly přehrávání.",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "Povoleno je nejvýše 16 jazyků vyhledávání.",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED":
    "Vybraný film nemá podporovanou identitu.",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "Nativní diagnostika není v tomto cíli zkompilována.",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "Neplatná číselná identita titulu disku.",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED":
    "Čekající import pro titul se nepodařilo vyřešit.",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "ID připojení v mapování přehrávání neodpovídá cíli uložení.",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "Obnova byla zrušena před zápisem do katalogu; původní mapování byla zachována.",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "Byl překročen limit dokladů katalogu pro obnovu; nebyly provedeny žádné změny.",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED": "Identita obnovy se změnila.",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED": "Média se během obnovy změnila.",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE":
    "Obnovu nelze v jejím aktuálním stavu znovu naplánovat.",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID": "Neplatná operace obnovy.",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND":
    "Operace obnovy nebyla nalezena.",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED":
    "Plán obnovy se změnil nebo zůstává nevyřešený.",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING": "Chybí kořenová složka obnovy.",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "Byl překročen limit dokladů přípravy obnovy.",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND": "Titul obnovy nebyl nalezen.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "Obnova vyžaduje odpovídající potvrzení úplného ověření.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "Soubor obnovy nemá trvalé potvrzení ověření.",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "Registrovaná cesta média se před kontrolou změnila.",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "Pro akce přesunu je nutná cílová cesta přejmenování.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "Požadovaný titul disku se nepodařilo zjistit; zkontrolujte stav jeho kontroly.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "Požadovaný titul disku neexistuje.",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "Pokročilé sledování platí jen pro tituly seriálů a anime.",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "Titul žádosti se během schvalování změnil; zkuste to znovu.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "Název schváleného profilu kvality je povinný.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "Schválený profil kvality je povinný.",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "Prodloužení nároku musí prodloužit konečný pronájem do budoucnosti.",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "Tato žádost o média vám nepatří.",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "Externí ID odpovídají více titulům.",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED": "ID žádosti o média je povinné.",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "Typ média knihovny neodpovídá požadovanému typu média.",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND": "Knihovna nebyla nalezena.",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "Nárok životního cyklu nebyl nalezen.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "Schválení filmu ze seznamu musí zachovat vybraný film.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "Žádost o film ze seznamu musí zachovat vybraný film.",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "Žádosti o média musí obsahovat vyhledatelný identifikátor SMG.",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "Pokročilé sledování vyžaduje alespoň jednu řadu nebo film seriálu.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG pro tento film nevrátil žádná metadata.",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "Znovu otevřít lze jen zamítnutou žádost o média.",
  "error.reason.MEDIA_REQUEST_NOT_FOUND": "Žádost nebyla nalezena.",
  "error.reason.MEDIA_REQUEST_NOT_PENDING": "Žádost už nečeká na vyřízení.",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING":
    "Žádost o média už nečeká na vyřízení.",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "Znovu otevřít lze jen zamítnutou žádost o média.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "ID profilu kvality je povinné.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Vybraný profil kvality je neznámý.",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED":
    "Důvod uvolnění je povinný.",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "Požadovaný profil kvality není pro tuto knihovnu povolen.",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "Typ sledování v žádosti není podporován.",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED":
    "Titul žádosti je povinný.",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND":
    "Žádost o média nebyla nalezena.",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING":
    "Žádost o média už nečeká na vyřízení.",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "Titul už v cílové knihovně existuje.",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "Titul se právě upravuje; zkuste schválení znovu.",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "Titul se během schvalování změnil; zkuste to znovu.",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND": "Titul nebyl nalezen.",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID":
    "Velikost dávky musí být větší než 0.",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "Jazyk vyhledávání je neznámý; zvolte jazyk nabízený ve výběru jazyka vyhledávání.",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED":
    "Vybraná kořenová složka se změnila.",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND":
    "Propojení filmu se seriálem nebylo nalezeno.",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "Účty lze vybírat jen ze serveru Jellyfin nebo Emby; účty Plex se propojují přihlášením přes Plex.",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "Základní URL mediálního serveru musí být adresa HTTP nebo HTTPS.",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "Základní URL mediálního serveru nesmí obsahovat dotaz ani fragment.",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED":
    "Základní URL mediálního serveru je povinná.",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Je nutné zadat uživatelské jméno i heslo správce Emby.",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Je nutné zadat uživatelské jméno i heslo správce Jellyfin.",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "U připojení s propojenými účty nelze změnit poskytovatele.",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "Změna URL serveru Emby vyžaduje uložený klíč API.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "Zvolte buď klíč API Emby, nebo přihlašovací údaje místního správce, ne obojí.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "Zvolte buď klíč API Jellyfin, nebo přihlašovací údaje správce Jellyfin, ne obojí.",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "ID připojení k mediálnímu serveru je povinné.",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Připojení k serveru nebylo nalezeno.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "Na připojení k mediálnímu serveru odkazují propojené účty; místo toho ho vypněte.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "Na připojení k mediálnímu serveru odkazují kanály oznámení; místo toho ho vypněte.",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "Před zapnutím přihlášení, propojení nebo automatického přidávání vyhledejte a vyberte server Plex.",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED":
    "Klíč API Emby je povinný.",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND":
    "Avatar Emby nebyl nalezen.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Připojení Emby nemá ověřenou identitu serveru.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "Připojení Emby vyžaduje ověřený integrační klíč API.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Test připojení Emby vyžaduje uložený integrační klíč API.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "Nastavení Emby Connect nepřijímá vložený klíč API ani přihlašovací údaje místního správce.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "Přihlášení přes Emby Connect vyžaduje ověřenou identitu serveru.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "Heslo Emby Connect je povinné.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Přihlášení přes Emby Connect je pro toto připojení vypnuto.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "Test Emby Connect vyžaduje připojení Emby.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "Uživatelské jméno nebo e-mail Emby Connect je povinné.",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "Identita serveru Emby neodpovídá uloženému připojení.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "Výpis uživatelů Emby vyžaduje připojení Emby.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Výpis uživatelů Emby vyžaduje uložený integrační klíč API.",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "Zapnuté připojení Emby musí zachovat ověřený klíč API.",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND": "Epizoda nebyla nalezena.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "Externí URL mediálního serveru nesmí obsahovat přihlašovací údaje.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "Externí URL mediálního serveru musí být adresa HTTP nebo HTTPS.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "Externí URL mediálního serveru nesmí obsahovat dotaz ani fragment.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "Výpis uživatelů Jellyfin vyžaduje připojení Jellyfin.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "Výpis uživatelů Jellyfin vyžaduje uložený klíč API; pro načtení uživatelů Jellyfin uložte klíč API.",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "Místní nastavení Emby nepřijímá přihlašovací údaje Emby Connect.",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "Mapování cest mediálního serveru musí mít jedinečné zdrojové cesty.",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "Účet Plex nemá přístup k vybranému serveru.",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex pro tento účet nevrátil žádné dostupné servery.",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "Identita vybraného serveru Emby Connect neodpovídá dostupnému serveru.",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "Vybraný server Plex nebyl vrácen vyhledáváním Plex.",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "Vyberte server Emby Connect.",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "Před uložením tohoto připojení vyberte server Plex.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "Před výběrem serveru Plex se přihlaste přes Plex.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "Pro otestování tohoto připojení se přihlaste přes Plex.",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "Zdroj médií se během kontroly změnil.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "Zdroj médií nebo výběr se během kontroly změnil; obnovte a zkuste to znovu.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "Zdroj médií nebo výběr se během mapování změnil; obnovte a zkuste to znovu.",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "Změna typu média titulu není podporována, protože tituly nelze přesouvat mezi knihovnami.",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "Nepodporovaný typ obsahu obrázku titulu.",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "Hostitel obrázku titulu není schváleným poskytovatelem obrázků.",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "Přesměrování obrázků titulů nejsou povolena.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "Obrázek titulu je větší než maximální povolená velikost.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "URL obrázku titulu nesmí obsahovat přihlašovací údaje.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY":
    "URL obrázku titulu nesmí být prázdná.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "URL obrázku titulu musí obsahovat hostitele.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID": "Neplatná URL obrázku titulu.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "URL obrázku titulu musí používat http nebo https.",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED": "Vybrané tituly nelze sloučit.",
  "error.reason.MEDIA_TITLE_NAME_EMPTY": "Název titulu nesmí být prázdný.",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS":
    "Slug titulu odpovídá více titulům.",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED": "Titul dosáhl limitu štítků.",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND": "Štítek titulu nebyl nalezen.",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY":
    "Je nutné zadat alespoň jedno pole titulu.",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "Přenos vyžaduje cílovou knihovnu i cílovou kořenovou složku.",
  "error.reason.MEDIA_VIDEO_NOT_FOUND":
    "Ve vybraném médiu nebyl nalezen žádný video stream.",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "Kanály oznámení nemohou odkazovat na připojení k mediálním serverům.",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED": "Kanál oznámení je vypnutý.",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "Poskytovatel připojení k mediálnímu serveru u kanálu oznámení neodpovídá typu kanálu.",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED":
    "Název kanálu nesmí být prázdný.",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND": "Kanál nebyl nalezen.",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID": "Neplatný typ kanálu.",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "Konfigurace oznámení musí být objekt JSON.",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "K tomuto typu události oznámení se nelze přihlásit.",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN":
    "Neznámý typ události oznámení.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "Připojení k mediálnímu serveru je vypnuté.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Připojení k mediálnímu serveru nebylo nalezeno.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "Poskytovatelé oznámení mediálních serverů musí být cíleni přes připojení k mediálním serverům.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "Cíle oznámení mediálních serverů se musí spravovat v sekci Mediální servery.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "Poskytovatel mediálního serveru je neplatný.",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "Základní URL mediálního serveru Plex je neplatná.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Žádný nainstalovaný plugin oznámení tento typ kanálu nepodporuje.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "Tento poskytovatel oznámení nepodporuje jednu z vybraných událostí.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "Tento poskytovatel oznámení nepodporuje testovací oznámení.",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES":
    "Tomuto poskytovateli oznámení chybí povinné nastavení.",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE":
    "Tento poskytovatel oznámení není dostupný.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND": "Odběr nebyl nalezen.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "Cíl odběru oznámení je povinný.",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "Pro tento druh cíle je ID cíle oznámení povinné.",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID":
    "Neplatný druh cíle oznámení.",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "Je-li zadáno ID cíle, je druh cíle oznámení povinný.",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "Autorizační kód bez ověření už není povolen.",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "Obnovovací oprávnění bez ověření už není povoleno.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH":
    "Vazba autorizačního kódu neodpovídá.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "Platnost autorizačního kódu vypršela nebo už byl použit.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID":
    "Autorizační kód je neplatný.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "Relace autorizačního kódu už není platná.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE":
    "Autorizační kód už není platný.",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "Klient OAuth je vypnutý nebo nedostupný.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "Zobrazovaný název klienta OAuth je povinný.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "Zobrazovaný název klienta OAuth nesmí přesáhnout 120 znaků.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "Klienta OAuth se nepodařilo najít.",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "Neznámý klient OAuth.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "Parametr code_challenge musí být platná hodnota S256 v base64url.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "Parametr code_challenge_method musí být S256.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "Parametr code_verifier musí mít 43 až 128 nerezervovaných znaků podle RFC 7636.",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "Vlastní URI přesměrování OAuth musí být absolutní adresy HTTPS bez přihlašovacích údajů.",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "Oprávnění OAuth bylo odvoláno nebo není dostupné.",
  "error.reason.OAUTH_INVALID_SCOPE":
    "Požadovaný rozsah autorizace není podporován.",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "Odpovídá více než jedno připojení Jellyfin. Zvolte připojení.",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED": "Ověření PKCE selhalo.",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID":
    "URI přesměrování OAuth musí být jedinečné.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "Parametr redirect_uri nesmí obsahovat fragment.",
  "error.reason.OAUTH_REDIRECT_URI_INVALID": "Neplatné URI přesměrování OAuth.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "Tento redirect_uri není pro tohoto klienta OAuth povolen.",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "Je nutné alespoň jedno URI přesměrování OAuth.",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "Klient obnovovacího tokenu neodpovídá.",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID": "Obnovovací token je neplatný.",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED":
    "Obnovovací token byl použit opakovaně.",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED": "Obnovovací token byl odvolán.",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "Relace obnovovacího tokenu už není platná.",
  "error.reason.OAUTH_TOKEN_MALFORMED": "Token OAuth má chybný formát.",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS": "Uživatel OAuth už neexistuje.",
  "error.reason.PLUGIN_ALREADY_INSTALLED": "Tento plugin už je nainstalován.",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "Plugin už má verzi vybraného vydání.",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "Tento formát podporuje více zapnutých pluginů pro rozbalování archivů. Jeden z nich vypněte v Nastavení → Pluginy.",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "Cesta archivního pluginu je mimo povolenou kořenovou složku.",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "Cesta archivního pluginu není bezpečná relativní cesta.",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "Artefakt pluginu musí obsahovat alespoň jeden otisk.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "Přesměrování nejsou pro tento artefakt pluginu povolena.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "Přesměrování artefaktu pluginu neobsahovalo hlavičku Location.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "Přesměrování artefaktu pluginu obsahovalo neplatnou hlavičku Location.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "Přesměrování artefaktu pluginu obsahovalo neplatnou URL v Location.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "Stahování artefaktu pluginu bylo přesměrováno příliš mnohokrát.",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED":
    "Artefaktu pluginu nelze důvěřovat.",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "Tento plugin je v této verzi Scryeru zablokován, takže ho nelze otestovat.",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Dekomprese brotli pro pluginy není v tomto cíli zkompilována.",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "Toto je přibalený plugin; před nahráním místního sestavení odinstalujte případnou staženou náhradu.",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "Tento vestavěný plugin nelze vrátit, protože není k dispozici žádná přibalená definice.",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "Vestavěné pluginy nelze odinstalovat; místo toho je vypněte.",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "Přesměrování katalogu pluginů neobsahovalo žádné artefakty.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "Hodnota catalog_version v přesměrování katalogu pluginů musí být větší než nula.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "Přesměrování katalogu pluginů nevedlo k použitelnému katalogu.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "Neplatný JSON přesměrování katalogu pluginů.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "Přesměrování katalogu pluginů musí obsahovat alespoň jeden artefakt.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "Přesměrování katalogu pluginů používá nepodporované schéma.",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "Katalog pluginů používá nepodporované schéma.",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID":
    "Neplatný JSON katalogu pluginů v3.",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID": "Verze katalogu je neplatná.",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "Verze katalogu pluginů musí být větší než nula.",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "Plugin se změnil během přípravy jeho běhového prostředí.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "Nastavení klienta pro stahování nejsou platná.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "Schválená úroveň komunitního zdroje katalogu musí být verified_community.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "Komunitní zdroj katalogu musí publikovat právě jeden plugin.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "Komunitní zdroj katalogu publikoval jiný plugin, než pro který byl schválen.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Repozitář podepisujícího u komunitního zdroje katalogu neodpovídá schválenému repozitáři.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Zdrojový repozitář komunitního zdroje katalogu neodpovídá schválenému repozitáři.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "Úroveň podpory komunitního zdroje katalogu neodpovídá schválené úrovni.",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "Komunitní zdroj katalogu nesmí publikovat balíčky pravidel.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "Katalog pluginů uvádí stejné ID komunitního zdroje více než jednou.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "Komunitní zdroj katalogu nesmí publikovat vnořené komunitní zdroje.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "Úroveň podpory komunitního zdroje musí být verified_community.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "Deskriptor komponenty se liší od uložených metadat.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "Inicializovaný deskriptor komponenty se liší od vložených metadat.",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "Náhrada komponenty změnila identitu pluginu.",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "Aktualizaci pluginu blokují nainstalované komponenty.",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Dekomprimovaná data překračují maximální velikost.",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "Limit dekomprimované velikosti překračuje maximální velikost vyrovnávací paměti této platformy.",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "ID deskriptoru staženého pluginu neodpovídá ID v registru.",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED": "Chybí algoritmus otisku.",
  "error.reason.PLUGIN_DIGEST_MISMATCH":
    "Otisk blake3 artefaktu pluginu neodpovídá.",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID": "Řetězec otisku je neplatný.",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID":
    "Hodnota otisku musí být šestnáctková.",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED": "Chybí hodnota otisku.",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "Artefakt pluginu neobsahuje otisk blake3.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "Typ staženého pluginu neodpovídá tomu, co očekává registr.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "Typ poskytovatele staženého pluginu neodpovídá tomu, co očekává registr.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "Verze SDK staženého pluginu neodpovídá vybranému vydání.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "Verze staženého pluginu neodpovídá vybranému vydání.",
  "error.reason.PLUGIN_FIELD_REQUIRED": "Povinné pole je prázdné.",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED": "Chybí vlastník na GitHubu.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "Repozitář GitHub musí obsahovat vlastníka a název repozitáře.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "Neplatná URL repozitáře GitHub.",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED":
    "Chybí název repozitáře GitHub.",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "Katalog pluginů uvádí stejné ID pluginu více než jednou.",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "Hostitel indexeru není pro tuto instanci povolen.",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "Neplatná verze nainstalovaného balíčku.",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "Deskriptor nastavení nainstalovaného pluginu není dostupný.",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID":
    "Nainstalovaná verze je neplatná.",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "Uložený deskriptor pluginu je neplatný.",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "Poskytovatel seznamů čte jen vlastní seznamy člena a potřebuje jeho propojený účet.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "Ruční katalog pluginů není v kódování UTF-8.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "Zdroji ručního katalogu pluginů chybí repozitář GitHub.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "Ručnímu pluginu chybí zdrojový repozitář.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "Repozitáře ručních pluginů musí být hostovány na github.com.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "Repozitář ručního pluginu musí publikovat právě jednu položku pluginu.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "Repozitář ručního pluginu nemá žádné vydání kompatibilní se SDK.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "Repozitář ručního pluginu publikoval plugin z jiného zdrojového repozitáře.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "Název souboru pro ruční nahrání pluginu je povinný.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "Ručně nahraný plugin musí být soubor .wasm nebo .wasm.zst.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "Data ručně nahraného pluginu nejsou platný base64.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "Ruční nahrání pluginu vyžaduje výslovné potvrzení rizika.",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "Pluginu chybí uložený deskriptor.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "Pluginu chybí uložený algoritmus otisku WASM.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "Pluginu chybí uložená hodnota otisku WASM.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "Pluginu chybí uložená data WASM.",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "Artefaktu pluginu chybí použitelný otisk blake3.",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "Otisk musí používat podporovaný formát <algoritmus>:<hex>.",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "Nastavené koncové body indexeru se nepodařilo přeložit.",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "Vybraný profil poskytovatele Newznab je neplatný.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Tento plugin není v katalogu pluginů k dispozici.",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "Plugin už nemá vydání kompatibilní s touto verzí Scryeru.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Tento plugin už není nainstalován.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "Oficiální plugin NZBgeek není pro přechod z vestavěného indexeru k dispozici.",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Data překračují maximální velikost.",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "Data jsou příliš velká na ověření jejich dekomprimované velikosti.",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "Tento typ poskytovatele je vyhrazen pro vlastní kód projektu.",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND":
    "Konfigurace proxy nebyla nalezena.",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Proxy je pro tohoto klienta pro stahování vypnutá.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "Velikost artefaktu vydání pluginu musí být větší než nula.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "Artefakt vydání pluginu musí obsahovat wasm_digests.",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "Vydání pluginu má duplicitní řádky varianty a kódování artefaktu.",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "Vydání pluginu má neplatnou max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "Vydání pluginu má neplatnou min_scryer_version.",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "Vydání pluginu má min_scryer_version větší než max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE":
    "Vydání musí obsahovat alespoň jeden artefakt.",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID":
    "Verze vydání pluginu je neplatná.",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "Plugin uvádí stejnou verzi vydání více než jednou.",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "Plugin požaduje schopnost hostitelského procesu, která je vyhrazena oficiálním pluginům.",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "Chybí povinné nastavení pluginu.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "Tento plugin není nainstalován.",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "Katalog balíčků pravidel se během stahování změnil.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "Balíček pravidel obsahuje duplicitní ID pravidla.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES":
    "Balíček pravidel neobsahuje žádná pravidla.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "Balíček pravidel obsahuje pravidlo s chybějícími povinnými poli.",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "Balíček pravidel neodpovídá ID a verzi v katalogu.",
  "error.reason.PLUGIN_RULE_PACK_EMPTY":
    "Balíček pravidel má prázdné povinné pole.",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "Katalog pluginů uvádí stejné ID balíčku pravidel více než jednou.",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "Balíček pravidel má neplatnou min_scryer_version.",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND": "Balíček pravidel nebyl nalezen.",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "Balíček pravidel nemá žádný kompatibilní artefakt.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "Vydání balíčku pravidel musí obsahovat rule_pack_digests.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "Balíček pravidel uvádí stejnou verzi vydání více než jednou.",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "Vybraný artefakt balíčku pravidel má nepodporované kódování.",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "Balíček pravidel používá nepodporovanou verzi schématu.",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "Plugin má neplatné sdk_constraint.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "Vybraný artefakt pluginu nemá velikost uvedenou v katalogu.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "Vybraný artefakt pluginu je příliš velký na ověření.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "Vybraný artefakt pluginu má nepodporované kódování.",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "Neznámé nastavení pluginu.",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID":
    "Neplatná hodnota nastavení pluginu.",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "Ověřování podpisů pluginů není v tomto cíli zkompilováno.",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "Repozitář podepisujícího pluginu neodpovídá jeho zdrojovému repozitáři.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "Nastavení poskytovatele titulků musí být objekt JSON.",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "Poskytovateli titulků chybí povinná vazba na hostitele.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "Vstupní cesta titulků musí uvádět soubor.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE":
    "Vstup titulků překračuje limit velikosti.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG":
    "Vstup titulků překračuje limit délky.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "Cesta synchronizace titulků musí uvádět soubor.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "Výstup pluginu pro synchronizaci titulků není běžný soubor.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "Výstup pluginu pro synchronizaci titulků vede mimo výstupní složku.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "Plugin pro synchronizaci titulků vrátil neočekávanou výstupní cestu.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "Výstup synchronizace titulků překračuje limit velikosti.",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "Test připojení není pro tento typ klienta podporován.",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "Tento typ pluginu není podporován pro přípravu vestavěných pluginů.",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "Tento typ pluginu není podporován pro obnovení vestavěných pluginů.",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "Tento typ pluginu nepodporuje odebrání za běhu.",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "Tento typ pluginu nepodporuje instalaci ani aktualizaci za běhu.",
  "error.reason.PLUGIN_URL_INVALID":
    "URL je neplatná; musí používat http nebo https.",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "Otisk používá nepodporovaný algoritmus.",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "Artefakt WASM pluginu je větší než limit 128 MiB.",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Komprese zstd pro pluginy není v tomto cíli zkompilována.",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Dekomprese zstd pro pluginy není v tomto cíli zkompilována.",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "Tento klient nepodporuje stahování artefaktů.",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "Kódování JPEG do mezipaměti není dostupné.",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "Kategorie může mít nejvýše 255 bajtů a nesmí obsahovat řídicí znaky.",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "Zjišťování směrování klienta není podporováno.",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "Tento analyzátor nepodporuje výběr titulu disku.",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND":
    "Konfigurace indexeru nebyla nalezena.",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Nastavení indexeru se během ověřování změnilo; znovu načtěte a zkuste to znovu.",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "Pro vyhledání podle slugu bylo nalezeno více titulů.",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT": "Vyberte klienta pro stahování.",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "Tento analyzátor nepodporuje strukturální diagnostiku.",
  "error.reason.QUALITY_FILE_NOT_FOUND": "Vybraný soubor nebyl nalezen.",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "Vyhodnocení skóre souboru selhalo; předchozí vyhodnocení bylo zachováno.",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "Vstupy pro skóre souboru se změnily; obnovte znovu.",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND": "Soubor média nebyl nalezen.",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND": "Titul média nebyl nalezen.",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "Obnovení skóre patří jinému uživateli.",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL":
    "Fronta obnovení skóre je plná.",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "Uživatel obnovení skóre už neexistuje.",
  "error.reason.QUALITY_SEASON_NOT_FOUND": "Vybraná řada nebyla nalezena.",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "Vyberte 1 až 1000 souborů, řad nebo titulů.",
  "error.reason.QUALITY_TITLE_NOT_FOUND": "Vybraný titul nebyl nalezen.",
  "error.reason.RELEASE_TOKEN_EXPIRED":
    "Platnost výsledků hledání vypršela. Hledejte znovu.",
  "error.reason.RELEASE_TOKEN_INVALID":
    "Výběr vydání se nepodařilo ověřit. Hledejte znovu.",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS":
    "Probíhá operace údržby.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG pro tento film nevrátil žádná metadata.",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED":
    "Identita titulu je povinná.",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE": "ID titulů musí být kladná.",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "Interval dotazování získávání musí být alespoň 1 sekunda.",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "Prahy získávání nesmí být záporné.",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "Interval procházení získávání musí být alespoň 1 sekunda.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "Nastavení specifická pro anime vyžadují knihovnu anime.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "Nastavení specifická pro anime vyžadují rozsah anime.",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND":
    "Pravidlo životního cyklu nebylo nalezeno.",
  "error.reason.INTERFACE_METADATA_DATE_INVALID":
    "Zadejte platné datum metadat.",
  "error.reason.INTERFACE_METADATA_ID_INVALID":
    "Zadejte platný identifikátor metadat.",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND":
    "Kanál oznámení nebyl nalezen.",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "Zvolte podporovaný protokol proxy.",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "Zvolte podporovaného poskytovatele proxy.",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID":
    "Časový limit požadavku musí být kladný.",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "Zadejte identifikátor profilu kvality.",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "Zadejte název profilu kvality.",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "Zadejte alespoň 1 jako minimální počet chybějících epizod pro balík.",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "Pro balíky více řad zadejte procento od 0 do 100.",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "Přidejte alespoň jednu úroveň kvality.",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "Zadejte platnou hodnotu profilu kvality.",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "Doplňující data vydání musí být objekt JSON.",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "Zvolte řadu i epizodu.",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "Hledání filmu seriálu nemůže obsahovat řadu ani epizodu.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "Toto hledání přijímá titul, ne volný text. Hledání volného textu spusťte jako interaktivní hledání.",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "Zvolte titul, pro který chcete hledat vydání.",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "Zvolte délku pronájmu, nebo neomezený pronájem, ne obojí.",
  "error.reason.INTERFACE_RESERVED_TAG":
    "Vyhrazené štítky měňte v možnostech titulu.",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED":
    "Obnova je dostupná jen před dokončením nastavení.",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE":
    "Obnova není pro tuto instalaci dostupná.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "Než budete pokračovat, zkontrolujte balík obnovy znovu.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID":
    "Nahraný balík obnovy je neplatný.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "Nahraný soubor obnovy nebyl nalezen. Zkontrolujte balík znovu.",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED": "Zvolte kořenovou složku.",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "Zvolte subjekt pro výjimky epizod nebo řad.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "Zvolte uložené pravidlo, nebo neuložený porovnávač, ne obojí.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "Zvolte uložené pravidlo nebo zadejte koncept s jeho akcí.",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "Zvolte tituly, nebo knihovnu, ne obojí.",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED":
    "Zvolte tituly nebo knihovnu pro náhled.",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "Pro náhled tohoto porovnávače zadejte zdroj pravidla.",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "Při výběru subjektů vyberte tituly, bez výběru knihovny.",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "Potvrďte spuštění vloženého shellového skriptu.",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND": "Skript nebyl nalezen.",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "Cesta ke skriptu musí být absolutní.",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED":
    "Zadejte cestu k souboru skriptu.",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "Vyplňte pole povinná pro tento plán.",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "Pro jiný spouštěč vytvořte nový skript.",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "Zvolte podporovaný typ skriptu následného zpracování.",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "Před smazáním souborů titulků si je prohlédněte a potvrďte.",
  "error.reason.INTERFACE_TAG_NOT_FOUND": "Štítek titulu nebyl nalezen.",
  "error.reason.INTERFACE_TIMESTAMP_INVALID": "Zadejte platné časové razítko.",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE":
    "Tato instalace není způsobilá pro požadovanou aktualizaci.",
  "error.libraryScanAlreadyRunning": "Skenování knihovny už probíhá.",
  "error.externalImportSessionGone":
    "Platnost této relace importu vypršela. Pro pokračování se znovu připojte.",
  "error.tagAlreadyExists": "Štítek s tímto názvem už existuje.",
  "error.ruleTargetsPerson":
    "Použití polí žadatele v pravidle vyžaduje oprávnění ke správě oprávnění.",
  "error.rulePackUpToDate": "Tento balíček pravidel je už aktuální.",
  "error.lifecycleArmCountMismatch":
    "Počet kandidátů se změnil. Zkontrolujte aktuální počet a znovu ho potvrďte.",
  "error.mfaStepUpRequired":
    "Platnost ověření pro nastavení vypršela. Pro pokračování zadejte kód z ověřovací aplikace.",
  "error.reauthenticationRequired": "Pro pokračování ověřte svou identitu.",
  "error.rateLimited": "Příliš mnoho požadavků. Zkuste to za chvíli znovu.",
  "error.authenticationRequired": "Pro pokračování se přihlaste.",
  "error.internal": "Interní chyba serveru",
  "error.internalReference": "Interní chyba serveru. Referenční ID: {{id}}",
  "error.disconnected": "Odpojeno",
  "setup.restoreRefusal.maintenanceActive":
    "Obnova nebo zotavení už probíhá. Počkejte, až skončí.",
  "setup.restoreRefusal.interrupted":
    "Obnova byla přerušena před dokončením. Zkuste to znovu.",
  "setup.restoreRefusal.attemptNotFound":
    "Tento pokus o obnovu už neexistuje. Spusťte obnovu znovu.",
  "setup.restoreRefusal.recoveryRequired":
    "Bezpečnost obnovy se nepodařilo potvrdit. Před dalším pokusem zkontrolujte protokoly serveru.",
  "setup.restoreRefusal.operationInvalid":
    "Požadavky na obnovu je nutné odesílat samostatně. Znovu načtěte stránku a zkuste to znovu.",
  "setup.restoreRefusal.restartFailed":
    "Obnova byla připravena, ale Scryer se do ní nepodařilo restartovat. Opakování obnovy znovu provede restart bez dalšího připravování zálohy, nebo restartujte Scryer a dokončete ji.",
  "jobs.builtin.LifecycleRuleEvaluation.name":
    "Vyhodnocení pravidel životního cyklu",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "Podle plánu zahajuje a ukončuje zápůjčky požadavků. Každé pravidlo životního cyklu se vyhodnocuje podle vlastního plánu; spuštění teď vyhodnotí všechna zapnutá pravidla a nikdy neprovede akci.",
  "jobs.builtin.MediaServerSignalSync.name":
    "Synchronizace signálů mediálních serverů",
  "jobs.builtin.MediaServerSignalSync.description":
    "Přečíst stav přehrání ověřených propojených účtů na zapnutých připojeních k mediálním serverům a uložit ho jako normalizované signály sledování.",
  "jobs.builtin.ListSync.name": "Synchronizace seznamů",
  "jobs.builtin.ListSync.description":
    "Přečíst splatné odběry seznamů a pak jejich tituly přidat, vyžádat nebo zaznamenat podle nastavení každého seznamu.",
  "jobs.builtin.LocationOperation.name": "Operace s umístěním",
  "jobs.builtin.LocationOperation.description":
    "Přesunout obsah titulů a jejich umístění v katalogu mezi kořeny nebo knihovnami.",
  "jobs.builtin.ExternalRuleImport.name": "Import externích pravidel",
  "jobs.builtin.ExternalRuleImport.description":
    "Importovat vlastní formáty Sonarru nebo Radarru, nebo skupiny pravidel Maintainerru, jako vypnutá pravidla.",
  "jobs.builtin.DownloadImport.name": "Import stažené položky",
  "jobs.builtin.DownloadImport.description":
    "Importovat dokončené stažení do jeho knihovny.",
  "jobs.builtin.ManualImport.name": "Ruční import",
  "jobs.builtin.ManualImport.description":
    "Importovat soubory vybrané v ručním importu.",
  "jobs.builtin.WantedWalk.name": "Procházení požadovaných",
  "jobs.builtin.WantedWalk.description":
    "Vyhledat v indexerech požadované položky, které jsou na řadě.",
  "jobs.builtin.PosterOverlayReconcile.name": "Průchod překryvů plakátů",
  "jobs.builtin.PosterOverlayReconcile.description":
    "Pojistná kontrola. Aktualizovat každý překryv plakátu podle jeho titulu a knihovny.",
  "jobs.builtin.MediaServerPlaybackReconcile.name":
    "Párování přehrávání s mediálními servery",
  "jobs.builtin.MediaServerPlaybackReconcile.description":
    "Spárovat tituly a epizody knihovny s jejich položkami na každém mediálním serveru.",
  "jobs.builtin.TitleHydration.name": "Obnova metadat titulů",
  "jobs.builtin.TitleHydration.description":
    "Stáhne metadata pro tituly, u kterých je obnova na řadě.",
  "jobs.builtin.BackupRestore.name": "Obnova ze zálohy",
  "jobs.builtin.BackupRestore.description":
    "Zkontroluje nahranou zálohu nebo ji připraví, aby při příštím restartu nahradila data této instance.",
  "jobs.builtin.InteractiveReleaseSearch.name": "Interaktivní hledání",
  "jobs.builtin.InteractiveReleaseSearch.description":
    "Hledá na indexerech vydání jednoho titulu nebo zadaného dotazu.",
  "jobs.builtin.ExternalImportWarmup.name": "Čtení zdroje importu",
  "jobs.builtin.ExternalImportWarmup.description":
    "Před importem načte tituly a nastavení ze Sonarru, Radarru nebo Prowlarru.",
  "jobs.builtin.Transcode.name": "Překódování",
  "jobs.builtin.Transcode.description":
    "Znovu zakóduje jeden mediální soubor podle profilu překódování.",
  "jobs.builtin.CustomJob.name": "Vlastní úloha",
  "jobs.builtin.CustomJob.description":
    "Spouštět skript definovaný uživatelem podle vlastního plánu.",
  "jobs.builtinText.Manual_only": "Jen ručně",
  "jobs.builtinText.Every_2_hours": "Každé 2 hodiny",
  "jobs.builtinText.Every_6_hours": "Každých 6 hodin",
  "jobs.builtinText.Every_8_hours": "Každých 8 hodin",
  "jobs.builtinText.Every_12_hours": "Každých 12 hodin",
  "jobs.builtinText.Every_24_hours": "Každých 24 hodin",
  "jobs.builtinText.Every_15_minutes": "Každých 15 minut",
  "jobs.builtinText.Every_hour": "Každou hodinu",
  "jobs.builtinText.Daily_at_configured_local_time":
    "Denně v nastaveném místním čase",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "Dynamické vyhodnocování objevování s denní pojistkou",
  "jobs.builtinText.Every_30_minutes_02_00_06_00_host_local_time":
    "Každých 30 minut, 02:00–06:00 místního času hostitele",
  "jobs.builtinText.Re_evaluated_during_RSS_sync":
    "Znovu vyhodnoceno během synchronizace RSS",
  "jobs.builtinText.Scheduler_paced_per_indexer_15_minute_target":
    "Tempo řídí plánovač pro každý indexer (cíl 15 minut)",
  "jobs.builtinText.Based_on_subtitle_settings_interval":
    "Podle intervalu v nastavení titulků",
  "jobs.builtinText.Based_on_overlay_sync_settings_03_00_09_00_host_local_time":
    "Podle nastavení synchronizace překryvů, 03:00–09:00 místního času hostitele",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "Kódovat čekající obrázky. Spustit nyní obejde noční okno. Čeká se na obrázky ke zpracování.",
  "providerConfig.Known_provider": "Známý poskytovatel",
  "providerConfig.Base_URL": "Základní URL",
  "providerConfig.API_Key": "Klíč API",
  "providerConfig.API_key": "Klíč API",
  "providerConfig.API_Path": "Cesta API",
  "providerConfig.API_path": "Cesta API",
  "providerConfig.Host": "Hostitel",
  "providerConfig.Hostname": "Název hostitele",
  "providerConfig.Port": "Port",
  "providerConfig.Username": "Uživatelské jméno",
  "providerConfig.Password": "Heslo",
  "providerConfig.Category": "Kategorie",
  "providerConfig.Categories": "Kategorie",
  "providerConfig.Tags": "Štítky",
  "providerConfig.Priority": "Priorita",
  "providerConfig.Default": "Výchozí",
  "providerConfig.Custom": "Vlastní",
  "providerConfig.None": "Žádné",
  "providerConfig.Timeout": "Časový limit",
  "providerConfig.Request_timeout": "Časový limit požadavku",
  "providerConfig.Use_SSL": "Použít SSL",
  "providerConfig.Verify_SSL": "Ověřovat SSL",
  "providerConfig.Verify_SSL_certificate": "Ověřovat certifikát SSL",
  "providerConfig.URL_Base": "Základ URL",
  "providerConfig.URL_base": "Základ URL",
  "providerConfig.URL_Path": "Cesta URL",
  "providerConfig.Download_directory": "Adresář stahování",
  "providerConfig.Completed_directory": "Adresář dokončených",
  "providerConfig.Polling_interval": "Interval dotazování",
  "providerConfig.Rate_limit": "Limit četnosti",
  "providerConfig.Search_limit": "Limit hledání",
  "providerConfig.Page_size": "Velikost stránky",
  "providerConfig.Proxy": "Proxy",
  "providerConfig.Enable_RSS": "Zapnout RSS",
  "providerConfig.Enable_search": "Zapnout hledání",
  "providerConfig.Seed_ratio": "Poměr seedování",
  "providerConfig.Seed_time": "Doba seedování",
  "providerConfig.Minimum_seeders": "Minimum seederů",
  "providerConfig.about": "O {{label}}",
  "providerConfig.browse": "Procházet {{label}}",
  "providerConfig.select": "Vybrat {{label}}",
  "jobs.artworkWindow":
    "Denně {{start}}–{{end}} místního času hostitele; na hostiteli je nyní {{clock}}",
  "uiAttr.Replace_download": "Nahradit stahování",
  "uiAttr.Keep_current": "Ponechat aktuální",
  "uiAttr.Revoke_key": "Odvolat klíč",
  "uiAttr.Cancel": "Zrušit",
  "uiAttr.All": "Vše",
  "uiAttr.Global": "Globální",
  "uiAttr.Apply_update": "Použít aktualizaci",
  "uiAttr.Uninstall": "Odinstalovat",
  "uiAttr.Back": "Zpět",
  "permissions.MANAGE_USERS": "Spravovat uživatele",
  "permissions.MANAGE_PERMISSIONS": "Spravovat oprávnění",
  "permissions.MANAGE_SYSTEM_SETTINGS": "Spravovat systémová nastavení",
  "permissions.MANAGE_CATALOG_SETTINGS": "Spravovat nastavení katalogu",
  "permissions.MANAGE_LISTS": "Spravovat seznamy",
  "permissions.VIEW": "Zobrazit",
  "permissions.MANAGE_TITLES": "Spravovat tituly",
  "permissions.RESOLVE_IMPORTS": "Řešit importy",
  "permissions.MANAGE_LIBRARY": "Spravovat knihovnu",
  "permissions.REQUEST": "Žádat",
  "permissions.AUTO_APPROVE_REQUESTS": "Automaticky schvalovat žádosti",
  "permissions.MANAGE_SUBTITLES": "Spravovat titulky",
  "permissions.selectAll": "Vybrat vše",
  "permissions.unselectAll": "Zrušit výběr",
  "permissions.facet.MOVIE": "Film",
  "permissions.facet.SERIES": "Seriál",
  "permissions.facet.ANIME": "Anime",
  "apiKeys.ui.Revoked": "Odvoláno",
  "apiKeys.ui.Expired": "Vypršelo",
  "apiKeys.ui.Policy_disabled": "Zakázáno zásadou",
  "apiKeys.ui.Active": "Aktivní",
  "apiKeys.ui.Enter_a_name_for_this_API_key": "Zadejte název tohoto klíče API.",
  "apiKeys.ui.API_key_copied": "Klíč API zkopírován",
  "apiKeys.ui.Copy_API_key": "Kopírovat klíč API",
  "apiKeys.ui.30_days": "30 dní",
  "apiKeys.ui.90_days": "90 dní",
  "apiKeys.ui.1_year": "1 rok",
  "apiKeys.ui.Never": "Nikdy",
  "apiKeys.ui.Creating": "Vytváření…",
  "apiKeys.ui.Create_API_key": "Vytvořit klíč API",
  "apiKeys.ui.Revoking": "Odvolávání…",
  "apiKeys.ui.Revoke": "Odvolat",
  "jobs.artworkWait.nightly":
    "Kódovat čekající obrázky. Spustit nyní obejde noční okno. Čeká se na noční okno.",
  "jobs.artworkWait.scan":
    "Kódovat čekající obrázky. Spustit nyní obejde noční okno. Čeká se na prohledání knihoven.",
  "auth.mfaVerify": "Ověřit",
  "auth.mfaVerifying": "Ověřování",
  "oauth.authorizeClient": "Autorizovat {{name}}",
  "oauth.authorizeIntegration": "Autorizovat integraci",
  "oauth.ui.ready": "připraveno",
  "oauth.ui.exactCallback": "Přesné zpětné volání: {{url}}",
  "oauth.ui.editApplication": "Upravit {{name}}",
  "apiKeys.ui.Action": "Akce",
  "apiKeys.ui.Managed": "Spravováno",
  "apiKeys.ui.Actor": "Původce",
  "apiKeys.ui.Created": "Vytvořeno",
  "apiKeys.ui.Last_used": "Naposledy použito",
  "apiKeys.ui.revokeDescription":
    "„{{label}}“ okamžitě přestane fungovat. Tuto akci nelze vrátit.",
  "routeError.serverStatusText":
    "Server vrátil chybu ({{status}} {{statusText}}).",
  "routeError.technicalDetails": "Technické podrobnosti",
  "routeError.retry": "Zkusit znovu",
  "mediaFile.bitDepthValue": "{{depth}} bitů",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "Pozdrženo: od posledního načtení oblíbených označil účet na mediálním serveru jako oblíbenou tuto položku, nebo seriál či sérii kontrolovaných epizod.",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "Pozdrženo: před provedením akce bylo pravidlo vypnuto, přepnuto na zkušební běh nebo odjištěno, nebo se zavřela jeho bezpečnostní brána.",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "Neprovedeno: při kontrole těsně před akcí už titul pravidlu neodpovídá.",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "Pozdrženo: při kontrole těsně před akcí pravidlo nedokázalo rozhodnout. Znovu se zkontroluje při příštím běhu.",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "Pozdrženo: u titulu probíhá stahování, získávání nebo import.",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "Pozdrženo: Scryer nedokázal zjistit, zda u titulu probíhá stahování, získávání nebo import.",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "Pozdrženo: úklid úložiště právě maže soubory. Akce počká, až skončí.",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "Pozdrženo: tuto akci nelze na tento subjekt použít, například akci pro celý titul na sérii nebo epizodu.",
  "settings.lifecycleExecutionReason.titleMissing":
    "Titul už v knihovně není, takže se nic neprovedlo.",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "Pozdrženo: soubory titulu se přesouvají nebo přejmenovávají. Akce proběhne, až to skončí.",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "Pozdrženo dřívějším během, který vyčerpal své kroky akcí. Běhy už tento limit nemají; akce proběhne při příštím běhu.",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "Pozdrženo: mazání v tomto běhu opakovaně selhalo, takže zbývající mazání počkají na příští běh.",
  "settings.lifecycleExecutionReason.actionSucceeded": "Akce byla dokončena.",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "Není co měnit: titul už byl ve stavu, do kterého by ho akce uvedla.",
  "settings.lifecycleExecutionReason.retryPending":
    "Akce selhala z důvodu, který může pominout. Zkusí se znovu.",
  "settings.lifecycleExecutionReason.actionFailed":
    "Akce selhala a znovu se nezkusí. Chybu najdete v historii akcí.",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "Akce skončila dřív, než doběhla, například při restartu Scryeru. Byla uvolněna k novému spuštění.",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "Pozdrženo: některé soubory nelze přiřadit k epizodám této série nebo epizody, takže jejich smazání není bezpečné.",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "Pozdrženo: profil kvality, který pravidlo nastavuje, už neoznačuje právě jeden profil. Byl přejmenován nebo odstraněn, nebo dva profily mají stejný název.",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "Pozdrženo: akce rozhodnuté pro tento subjekt nelze provést společně, například přidání a odebrání stejného štítku.",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "Pozdrženo: při kontrole těsně před akcí pravidlo rozhodlo o jiných akcích. Příští vyhodnocení tohoto kandidáta nahradí.",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "Pozdrženo: kandidát nese akci, kterou aktuální zdroj pravidla už nedeklaruje, takže se nikdy neprovede.",
  "settings.lifecycleRuleMaxTitlesPerRun": "Titulů na běh",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "Nejvyšší počet titulů, na které toto pravidlo v jednom běhu zasáhne. Pravidlo, které maže soubory nebo tituly, tento limit potřebuje.",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "Bez limitu",
  "settings.lifecycleRuleLoadRefused":
    "Toto pravidlo nelze v uložené podobě spustit.",
  "settings.lifecycleSequenceStepMonitor": "Sledovat",
  "settings.lifecycleSequenceStepFetchSubtitles": "Stáhnout titulky",
  "settings.lifecycleSequenceStepMoveToLibrary": "Přesunout do knihovny",
  "settings.lifecycleSequenceStepMoveToRoot": "Přesunout do kořenové složky",
  "settings.notificationEvent.lifecycleRuleNotified":
    "Oznámení pravidla životního cyklu",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "Pozdrženo: štítek, který toto pravidlo zapisuje, už není definován v Nastavení › Štítky.",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "Pozdrženo: jiné pravidlo by přidalo štítek, který toto pravidlo odebírá, nebo odebralo štítek, který přidává.",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "Pozdrženo: jiné pravidlo nedávno udělalo se sledováním tohoto titulu opak.",
  "settings.lifecycleExecutionReason.actionsConflict":
    "Pozdrženo: pravidlo rozhodlo o akcích, které nelze provést společně, takže se nic neprovedlo.",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "Pozdrženo: knihovna, kterou tento přesun uvádí, už neodpovídá právě jedné knihovně.",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "Pozdrženo: knihovna, kterou tento přesun uvádí, obsahuje jiný druh titulů.",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "Pozdrženo: kořenová složka, kterou tento přesun uvádí, nepatří do knihovny titulu.",
  "settings.lifecycleExecutionReason.moveRefused":
    "Pozdrženo: přesun byl odmítnut nebo jeho plán zastaral. Soubory zůstávají na místě a přesun se zopakuje.",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "Neprovedeno: profil kvality, pro který bylo rozhodnuto, už k titulu nepatří. Byl odebrán nebo vypnut.",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "Soubory série nebo epizody nelze smazat pro přidaný profil kvality. Smazat lze jen soubory celého titulu v tomto profilu.",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "Plán přesunu se změnil dřív, než mohl začít. Při dalším průchodu se naplánuje znovu.",
  "settings.lifecycleExecutionCause.blockedItems":
    "Některé soubory vyžadují rozhodnutí, než je lze přesunout.",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "V cíli není pro tyto soubory dost místa.",
  "error.ruleActionRequired":
    "Definujte alespoň jednu akci, například unmonitor, delete_files nebo add_tags, aby pravidlo mohlo něco udělat.",
  "error.ruleActionHeadFunction":
    "Akci nelze zapsat jako funkci. Zapište ji jako pravidlo.",
  "error.ruleMixesReportAndRequestHeads":
    "Pravidlo rozhoduje buď o žádostech o média, nebo o hlášeních vadných souborů, ne o obojím. Přesuňte hlavy hlášení (mark_bad, reject_report) do samostatného pravidla.",
  "error.ruleForeignDataReference":
    "Toto pravidlo čte data mimo svůj balíček. Použijte místo toho input.",
  "error.ruleWithTargetNotAllowed":
    'Toto pravidlo nemůže pomocí "with" nahradit {{path}}. Jeho rozhodnutí musí vycházet z toho, co Scryer zjistil.',
  "error.ruleHeadDefinedAsFunction":
    "{{path}} má pro Scryer význam a nemůže být funkcí. Zapište ho jako pravidlo.",
  "error.ruleQualityProfileUnknown":
    "Žádný profil kvality nemá tento název, takže ho pravidlo nemůže použít.",
  "error.ruleQualityProfileAmbiguous":
    "Tento název má více profilů kvality. Jeden přejmenujte, aby pravidlo určovalo jediný profil.",
  "error.ruleAddedQualityProfileUnknown":
    "Žádná knihovna, na kterou se pravidlo vztahuje, nepřidává profil kvality s tímto názvem, takže ho pravidlo nemůže vypnout.",
  "error.ruleAddedQualityProfileAmbiguous":
    "Knihovna, na kterou se pravidlo vztahuje, přidává více než jeden profil kvality s tímto názvem. Jeden přejmenujte, aby pravidlo jmenovalo jediný profil.",
  "error.ruleMonitorUnsupported":
    "Žádná knihovna, na kterou se pravidlo vztahuje, tento typ sledování nepřijímá.",
  "error.ruleAudioLanguageUnknown": "Scryer tento jazyk zvuku nezná.",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "Nastavte počet titulů na běh. Potřebují ho tyto akce pravidla: {{actions}}.",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "Pravidlo nedefinuje žádnou akci, takže by nikdy nic neudělalo.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "Knihovna, kterou tento přesun uvádí, obsahuje jiný druh titulů než knihovny pravidla.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND":
    "Knihovna, kterou tento přesun uvádí, neexistuje.",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "Kořenová složka, kterou tento přesun uvádí, není nastaveným kořenem knihovny.",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "Pravidlo pro tento subjekt nevrátilo rozhodnutí ani chybu.",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "Profil kvality, který toto pravidlo nastavuje, neexistuje.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "Počet titulů na běh musí být alespoň 1.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "Nastavte počet titulů na běh: toto pravidlo může mazat.",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "Pravidlo mezitím změnilo jiné uložení. Nic nebylo uloženo; načtěte pravidlo znovu a zkuste to znovu.",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "Toto pravidlo bylo uloženo dříve, než pravidla deklarovala vlastní akce, a proto se nikdy nespustí. Nahraďte jeho zdroj, aby se znovu spouštělo.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "Zda položku přehrál kdokoli s účtem na připojeném mediálním serveru, ať je propojen se Scryerem, nebo ne; nikoho nejmenuje",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Kdy položku naposledy přehrál kdokoli s účtem na připojeném mediálním serveru",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "True, když ji přehrál jakýkoli účet na povoleném mediálním serveru, bez ohledu na propojení s uživatelem Scryeru; u sérií a seriálů stačí kterákoli odvysílaná epizoda. Neznámé s důvodem audience_not_read, dokud synchronizace za posledních 48 hodin nepřečte všechny účty na všech povolených připojeních, a s obvyklými důvody, kdykoli jsou fakta o sledování neznámá.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "Časové razítko RFC3339 posledního přehrání kterýmkoli účtem; chybí s důvodem never_watched, když ji nikdo nepřehrál, a je neznámé s důvodem play_time_missing (episode_play_time_missing u sérií a seriálů), když přehrání nemá zaznamenaný čas, nebo audience_not_read, když nebyly přečteny všechny účty",
  "settings.lifecyclePreviewFacts": "Fakta, která pravidlo četlo",
  "uiText.tables": "Tabulky",
  "uiText.table": "Tabulka",
  "uiText.rows": "Řádky",
  "uiText.restoreWarnings": "Varování obnovy",
  "uiText.libraryTitle": "Titul v knihovně",
  "uiText.sizeGiBOptional": "Velikost (GiB, nepovinné)",
  "uiText.inputsChangedResultIsStale":
    "Vstupy se změnily; výsledek je zastaralý.",
  "uiText.incompleteScoringPreview": "Neúplný náhled hodnocení",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "Tento výsledek obsahuje chyby vyhodnocení, takže nemůže určit povolení stahování.",
  "uiText.profile": "Profil:",
  "uiText.context": "Kontext:",
  "uiText.tags": "Štítky:",
  "uiText.evaluationErrors": "Chyby vyhodnocení",
  "uiText.createAnIntegrationAPIKeyInWeaver":
    "Vytvořte integrační klíč API ve Weaveru:",
  "uiText.openWeaverSecuritySettings": "otevřít nastavení zabezpečení Weaveru",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "dokončete výše URL Weaveru, aby se vygeneroval odkaz.",
  "uiText.discoveringProwlarrIndexers": "Zjišťování indexerů Prowlarru…",
  "uiText.sponsor": "Podpořit",
  "uiText.social": "Sociální sítě",
  "uiText.kbps": "kb/s",
  "uiText.forced": "[Vynucené]",
  "uiText.default": "[Výchozí]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "Přiřadit soubory k epizodám nebo filmům seriálu pro",
  "uiText.openDownloadClientsSettings":
    "Otevřít nastavení klientů pro stahování",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "Toto stahování obsahuje archivy. Před přiřazením souborů médií je rozbalte.",
  "uiText.extractArchivesPreview": "Rozbalit archivy a zobrazit náhled",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "Video soubory v tomto stahování nemají rozpoznanou příponu.",
  "uiText.queueing": "Zařazování do fronty...",
  "uiText.more": "další",
  "uiText.noSubs": "Bez titulků",
  "uiText.mON": "SLED.",
  "uiText.oAuthApplications": "Aplikace OAuth",
  "uiText.jellyfinPluginOAuth": "OAuth pro plugin Jellyfin",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "Vytvořte samostatného klienta OAuth pro plugin Jellyfin. Nevyžaduje to připojení k mediálnímu serveru Jellyfin ani propojení účtů.",
  "uiText.oAuthClient": "Klient OAuth:",
  "uiText.automaticAccountLinking": "Automatické propojení účtů:",
  "uiText.accountLinkingCannotUseThisPublicURL":
    "Propojení účtů nemůže použít tuto veřejnou URL:",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "Plugin se stále přihlásí; přístup ke knihovně uděluje jen do doby, než se to opraví.",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "Jako plugin Jellyfin je registrován více než jeden klient OAuth. Než se plugin přihlásí, smažte všechny kromě jednoho.",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "Tento klient nemá registrovanou URL zpětného volání. Upravte ho a přidejte zpětné volání pluginu.",
  "uiText.publicJellyfinBaseURL": "Veřejná základní URL Jellyfinu",
  "uiText.createJellyfinPluginClient": "Vytvořit klienta pluginu Jellyfin",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Sladění klienta OAuth pluginu Jellyfin čeká",
  "uiText.retryClientList": "Znovu načíst seznam klientů",
  "uiText.managedApplications": "Spravované aplikace",
  "uiText.managedByScryer": "Spravováno Scryerem",
  "uiText.customApplications": "Vlastní aplikace",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "Nejsou registrovány žádné vlastní aplikace OAuth.",
  "uiText.displayName": "Zobrazovaný název",
  "uiText.hTTPSCallbackURLs": "URL zpětného volání HTTPS",
  "uiText.oneExactHTTPSURLPerLine": "Jedna přesná URL HTTPS na řádek.",
  "uiText.multiFactorAuthentication": "Vícefaktorové ověření",
  "uiText.local": "· místní",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "Vybraný uživatel Emby Connect musí být pro nastavení místním správcem.",
  "uiText.embyConnectUsernameOrEmail":
    "Uživatelské jméno nebo e-mail Emby Connect",
  "uiText.embyServer": "Server Emby",
  "uiText.remote": "· vzdálený",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "Povolit uživatelům přihlášení přes Emby Connect",
  "uiText.testConnect": "Otestovat Connect",
  "uiText.defaultPermissions": "Výchozí oprávnění",
  "uiText.allowed": "Povoleno",
  "uiText.denied": "Zamítnuto",
  "uiText.aPIKeys": "Klíče API",
  "uiText.copyThisKeyNow": "Zkopírujte tento klíč hned",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "Kvůli vašemu zabezpečení ho Scryer znovu nezobrazí.",
  "uiText.copyKey": "Kopírovat klíč",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "Vytváření klíčů API je zakázáno aktuální zásadou zabezpečení.",
  "uiText.loadingAPIKeys": "Načítání klíčů API…",
  "uiText.noAPIKeysYet": "Zatím žádné klíče API.",
  "uiText.expires": "Vyprší",
  "uiText.sponsorButton": "Tlačítko podpory",
  "uiText.showTheSponsorLinkInTheNavigationFooter":
    "Zobrazit odkaz na podporu v zápatí navigace.",
  "uiText.connectedApps": "Připojené aplikace",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "Integrace OAuth oprávněné přistupovat ke Scryeru vaším jménem.",
  "uiText.noConnectedApps": "Žádné připojené aplikace.",
  "uiText.authorized": "Autorizováno:",
  "uiText.lastUsed": "Naposledy použito:",
  "uiText.revoke": "Odvolat",
  "uiText.linkEmbyAccount": "Propojit účet Emby",
  "uiText.verifyAccountSecurity": "Ověřit zabezpečení účtu",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "Před správou přístupových klíčů, TOTP nebo kódů pro obnovení ověřte aktuální faktor.",
  "uiText.tOTPOrRecoveryCode": "TOTP nebo kód pro obnovení",
  "uiText.verifyPassword": "Ověřit heslo",
  "uiText.verifyWithPasskey": "Ověřit přístupovým klíčem",
  "uiText.verifyCode": "Ověřit kód",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "Tento účet nemá k dispozici žádný faktor pro opětovné ověření. Odhlaste se a znovu přihlaste, pak změnu zabezpečení účtu zopakujte.",
  "uiText.managedByThePackAuthor": "Spravováno autorem balíčku.",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "Chcete-li upozorňovat mediální server (např. Jellyfin), nejprve vytvořte",
  "uiText.mediaServerConnection": "připojení k mediálnímu serveru",
  "uiText.enterDetailsManually": "Zadat údaje ručně",
  "uiText.bundle": "Balík",
  "uiText.filesystem": "Souborový systém",
  "uiText.serviceHealth": "Stav služby",
  "uiText.datastore": "Datové úložiště",
  "uiText.migration": "Migrace",
  "uiText.indexerStatsLast24h": "Statistiky indexerů (posledních 24 h)",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "Počty zahrnují požadavky, které odesílá Scryer. Počty podřízených indexerů Prowlarru nezahrnují požadavky, které Prowlarr provádí interně.",
  "uiText.lastQuery": "Poslední dotaz:",
  "uiText.observedCallsToday": "Zaznamenaná volání dnes:",
  "uiText.since": "(od",
  "uiText.observedSince": "Zaznamenáváno od",
  "uiText.searchRuns": "Běhy hledání:",
  "uiText.failed": "selhalo)",
  "uiText.providerAPIUsage": "Využití API poskytovatele:",
  "uiText.providerGrabUsage": "Využití stahování u poskytovatele:",
  "uiText.noIndexerActivityInTheLast24Hours":
    "Za posledních 24 hodin žádná aktivita indexerů.",
  "uiText.eventsLoaded": "načtených událostí",
  "uiText.movie": "film",
  "uiText.wantedItem": "Požadovaná položka",
  "uiText.confirmItSYou": "Potvrďte, že jste to vy",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "Dokončete přihlášení pomocí zaregistrovaného faktoru ověření.",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead":
    "Použít místo toho ověřovací aplikaci nebo kód pro obnovení",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "Nemůžete použít přístupový klíč? Požádejte správce o obnovení účtu.",
  "uiText.backToSignIn": "Zpět na přihlášení",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "Chraňte svůj účet přístupovým klíčem nebo ověřovací aplikací.",
  "uiText.createAPasskey": "Vytvořit přístupový klíč",
  "uiText.useAnAuthenticatorAppInstead": "Použít místo toho ověřovací aplikaci",
  "uiText.keepMeSignedIn": "Zůstat přihlášen",
  "uiText.signInWithEmby": "Přihlásit se přes Emby",
  "uiText.completingAuthorization": "Dokončování autorizace…",
  "uiText.scopes": "Rozsahy",
  "uiText.libraryAccess": "Přístup ke knihovně",
  "uiText.jellyfinAccountLinking": "Propojení účtu Jellyfin",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "Propojení účtu nebylo uděleno: žádné vhodné připojení k Jellyfinu.",
  "uiText.retryValidation": "Znovu ověřit",
  "uiText.deny": "Zamítnout",
  "uiText.isReadyToApply": "je připraveno k použití.",
  "uiText.installedRulePacks": "Nainstalované balíčky pravidel",
  "uiText.pack": "Balíček",
  "uiText.lastUpdated": "Naposledy aktualizováno",
  "uiText.autoUpdate": "Automatická aktualizace",
  "uiText.available": "k dispozici",
  "uiText.updateFailed": "Aktualizace selhala",
  "uiText.check": "Zkontrolovat",
  "uiText.removedUpstream": "Odebráno ve zdroji",
  "uiText.serviceIsRestarting": "Služba se restartuje…",
  "uiText.noArt": "Bez obrázku",
  "uiText.loadingView": "Načítání zobrazení…",
  "uiText.loadingLibrary": "Načítání knihovny...",
  "uiText.checkingYourTitlesAndLibrarySetup":
    "Kontrola vašich titulů a nastavení knihovny.",
  "uiText.currentDownload": "Aktuální stahování:",
  "uiText.state": "Stav:",
  "uiText.pageNotFound": "Stránka nenalezena",
  "uiText.thePageYouRequestedDoesNotExist": "Požadovaná stránka neexistuje.",
  "uiText.goToHome": "Přejít na úvod",
  "uiText.liveServiceOutput": "Živý výstup služby",
  "uiText.buffered": "ve vyrovnávací paměti",
  "uiText.line": "Řádek",
  "uiText.shown": "zobrazeno ·",
  "uiText.matching": "odpovídajících",
  "uiText.noLogsAvailableYet": "Zatím nejsou k dispozici žádné protokoly.",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "Tento starší textový řádek protokolu nemá data události JSON.",
  "uiText.aPIExplorerIsUnavailable": "Průzkumník API není k dispozici.",
  "uiText.home": "Úvod",
  "uiText.managedTRaSHGuides": "Spravované TRaSH Guides",
  "uiText.scoreOnlyLocalePackFor": "jazykový balíček pouze pro skóre pro",
  "routeError.notFoundDetail":
    "Hledaná stránka neexistuje nebo byla přesunuta.",
  "routeError.requestFailed": "Požadavek selhal",
  "routeError.serverStatus": "Server vrátil chybu ({{status}}).",
  "routeError.somethingWrong": "Něco se pokazilo",
  "routeError.unexpected": "Neočekávaná chyba",
  "routeError.unknownDetail":
    "Při načítání této stránky došlo k neznámé chybě.",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "Jen náhled hodnocení. Toto pravidlo se neuloží, nepovolí stahování ani nevytvoří historii.",
  "rules.previewDraftSafety":
    "Jen náhled hodnocení. Tento koncept se neuloží, nepovolí stahování ani nevytvoří historii.",
  "uiAttr.18_and_over": "18 a více",
  "uiAttr.My_Indexer": "Můj indexer",
  "uiAttr.Select_provider": "Vyberte poskytovatele",
  "uiAttr.My_Download_Client": "Můj klient pro stahování",
  "uiAttr.Social_links": "Odkazy na sociální sítě",
  "uiAttr.Cancel_import": "Zrušit import",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "Tím se zastaví import ve frontě nebo probíhající import. Zdrojové soubory zůstanou zachovány a odstraní se jen dočasný výstup importu.",
  "uiAttr.Calendar_monitoring_filter": "Filtr sledování v kalendáři",
  "uiAttr.Calendar_media_types": "Typy médií v kalendáři",
  "uiAttr.Refresh_requests": "Obnovit žádosti",
  "uiAttr.Request_filters": "Filtry žádostí",
  "uiAttr.Level": "Úroveň",
  "uiAttr.Filter_log_text": "Filtrovat text protokolu...",
  "uiAttr.App": "Aplikace",
  "uiAttr.Replace_in_progress_download": "Nahradit probíhající stahování?",
  "uiAttr.API_explorer": "Průzkumník API",
  "uiAttr.Search_movies_shows_and_anime": "Hledat filmy, seriály a anime",
  "uiAttr.Library_title": "Titul v knihovně",
  "uiAttr.Episode": "Epizoda",
  "uiAttr.Unknown": "Neznámé",
  "uiAttr.New_API_key": "Nový klíč API",
  "uiAttr.e_g_Home_automation": "např. Domácí automatizace",
  "uiAttr.Expires": "Vyprší",
  "uiAttr.Revoke_API_key": "Odvolat klíč API?",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL":
    "Kopírovat URL zpětného volání pluginu Jellyfin",
  "uiAttr.Example_integration": "Ukázková integrace",
  "uiAttr.Enabled": "Zapnuto",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "Vypnutí okamžitě odvolá všechna existující oprávnění a tokeny této aplikace.",
  "uiAttr.Delete_OAuth_application": "Smazat aplikaci OAuth?",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "Smazání této aplikace okamžitě odvolá její existující oprávnění a tokeny OAuth. Tuto akci nelze vrátit.",
  "uiAttr.Copy_OAuth_client_ID": "Kopírovat ID klienta OAuth",
  "uiAttr.Current_password": "Aktuální heslo",
  "uiAttr.TOTP_or_recovery_code": "TOTP nebo kód pro obnovení",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "Omezit klíče API na uživatele se systémovým nastavením",
  "uiAttr.Require_MFA_for_Emby_login": "Vyžadovat MFA pro přihlášení přes Emby",
  "uiAttr.Show_Sponsor_button": "Zobrazit tlačítko podpory",
  "uiAttr.Permissions": "Oprávnění",
  "uiAttr.Block_releases_over_100_GiB": "Blokovat vydání nad 100 GiB",
  "uiAttr.My_Webhook": "Můj webhook",
  "uiAttr.Installed_rule_packs": "Nainstalované balíčky pravidel",
  "uiAttr.Apply_rule_pack_update": "Použít aktualizaci balíčku pravidel",
  "uiAttr.Uninstall_rule_pack": "Odinstalovat balíček pravidel",
  "uiAttr.Select_a_server": "Vyberte server",
  "uiAttr.Preparing_authorization": "Příprava autorizace",
  "uiAttr.Granted_scopes": "Udělené rozsahy",
  "uiAttr.Authenticator_or_recovery_code":
    "Ověřovací kód nebo kód pro obnovení",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "Zadejte kód z ověřovací aplikace nebo kód pro obnovení.",
  "catalog.summary.movie": "Titulů: {{formattedCount}}",
  "catalog.summary.movies": "Titulů: {{formattedCount}}",
  "catalog.summary.series": "Seriálů: {{formattedCount}}",
  "catalog.summary.anime": "Anime: {{formattedCount}}",
  "setup.sourceImportProgress": "Import zdrojů",
  "setup.sourceImportInvalidRequest":
    "Vybraný zdroj není dostupný. Obnovte vyhledávání zdrojů a vyberte ho znovu.",
  "setup.sourceImportSelectionChanged":
    "Odeslaný výběr zdrojů nelze změnit. Neúspěšné zdroje zopakujte v Souhrnu.",
  "setup.sourceImportNotOwned":
    "Tento import zdrojů není pro váš účet dostupný.",
  "setup.sourceImportQueueFull":
    "Kapacita importu zdrojů je plná. Zkuste to znovu, až skončí jiný import.",
  "setup.sourceImportActive": "Tento import zdrojů stále probíhá.",
  "setup.sourceImportNotRetryable":
    "Zopakovat nebo přeskočit lze pouze neúspěšné nebo přerušené zdroje.",
  "setup.sourceImportUnresolved":
    "Před dokončením nastavení zopakujte nebo výslovně přeskočte nevyřešené zdroje.",
  "setup.sourceImportCredentialRequired":
    "Před pokračováním zadejte přihlašovací údaj zdroje.",
  "setup.sourceImportConfigConflict":
    "Rezervovaná konfigurace se změnila. Před opakováním zdroj zkontrolujte.",
  "setup.sourceImportSourceNotReady":
    "Před pokračováním počkejte na dokončení vyhledávání zdrojů.",
  "setup.sourceImportResume": "Znovu připojit k průběhu",
  "setup.sourceImportLoading": "Načítání průběhu importu zdrojů",
  "setup.sourceImportCredential": "Opravený přihlašovací údaj pro {{name}}",
  "setup.sourceImportRetry": "Zopakovat neúspěšné zdroje",
  "setup.sourceImportSkip": "Přeskočit tento zdroj",
  "setup.sourceImportItemFailed":
    "Zkontrolujte připojení a přihlašovací údaje, poté zopakujte nebo přeskočte.",
  "setup.sourceImportState.queued": "Ve frontě",
  "setup.sourceImportState.installing": "Instalace poskytovatele",
  "setup.sourceImportState.checking": "Kontrola připojení",
  "setup.sourceImportState.saving": "Ukládání konfigurace",
  "setup.sourceImportState.succeeded": "Importováno",
  "setup.sourceImportState.failed": "Selhalo",
  "setup.sourceImportState.interrupted": "Přerušeno",
  "setup.sourceImportState.skipped": "Přeskočeno",
  "qualityProfile.decisionOrder": "Pořadí rozhodování",
  "qualityProfile.decisionOrderInfo":
    "Když dvě vydání splní tento profil, Scryer prochází tyto kroky shora. Rozhodne první krok, který je od sebe odliší. Skóre rozhoduje vždy jako poslední.",
  "qualityProfile.decisionGateQualityTier": "Úroveň kvality",
  "qualityProfile.decisionGateQualityTierDescription":
    "Vyhrává vydání v úrovni, která je v preferenci kvality tohoto profilu výše.",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "Ve stejné úrovni a od stejné skupiny vyhrává novější PROPER nebo REPACK.",
  "qualityProfile.decisionGatePreferredLanguage": "Preferovaný jazyk",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "Vyhrává vydání, jehož zvuk je v preferovaných jazycích zvuku knihovny výše.",
  "qualityProfile.decisionGateOptionalLanguages": "Volitelné jazyky",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "Vyhrává vydání, které obsahuje více volitelných jazyků zvuku knihovny.",
  "qualityProfile.decisionGateUnknown": "Neznámý krok ({{value}})",
  "qualityProfile.decisionGateUnknownDescription":
    "Tato verze webové aplikace tento krok nezná. Zůstává na svém místě.",
  "qualityProfile.decisionGateScore": "Skóre",
  "qualityProfile.decisionGateScoreDescription":
    "Vyhrává vyšší skóre. Skóre je vždy posledním krokem.",
  "qualityProfile.decisionScoreLocked": "Vždy poslední",
  "qualityProfile.decisionStepRemove": "Odebrat {{value}} z pořadí rozhodování",
  "qualityProfile.decisionStepAdd": "Přidat {{value}} do pořadí rozhodování",
  "qualityProfile.decisionAvailableSteps": "Nepoužité kroky",
  "qualityProfile.decisionAllStepsInUse": "Všechny kroky se používají.",
  "qualityProfile.decisionWarningTierAbsent":
    "Bez kroku úroveň kvality může vydání nižší úrovně nahradit soubor vyšší úrovně a hraniční úroveň neplatí. Hledání upgradů zastaví jen hraniční skóre; bez něj je profil spokojen, jakmile má soubor.",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "Jazykový krok je před úrovní kvality, takže vydání nižší úrovně v preferovaném jazyce může nahradit soubor vyšší úrovně.",
  "qualityProfile.decisionNoteRevisionAbsent":
    "Bez kroku PROPER/REPACK nemají vydání PROPER a REPACK automatickou přednost. Pravidla hodnocení je stále mohou zvýhodnit.",
  "qualityProfile.decisionNoteLanguageGates":
    "Jazykové kroky mají účinek jen tehdy, když má knihovna nastavené preferované nebo volitelné jazyky zvuku.",
  "qualityProfile.cutoffTierNotApplicable":
    "Nepoužije se, dokud v pořadí rozhodování chybí krok úroveň kvality.",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "Každý krok se může v pořadí rozhodování profilu kvality objevit jen jednou.",
  "qualityProfile.decidedBy": "Rozhodl krok: {{step}}",
  "qualityProfile.cutoffScore": "Hraniční skóre",
  "qualityProfile.cutoffScoreInfo":
    "Jakmile soubor na disku dosáhne tohoto skóre, profil přestane hledat upgrady. Ponechte prázdné, pokud nechcete hraniční skóre.",
  "qualityProfile.cutoffScorePlaceholder": "Bez hraničního skóre",
  "qualityProfile.decisionStepDrag": "Přetažením změnit pořadí {{value}}",
  "qualityProfile.decisionStepMoveUp": "Posunout {{value}} nahoru",
  "qualityProfile.decisionStepMoveDown": "Posunout {{value}} dolů",
  "ruleOutput.lifecycle.add_tags": "Přidat štítky",
  "ruleOutput.lifecycle.remove_tags": "Odebrat štítky",
  "ruleOutput.lifecycle.set_quality_profile": "Změnit profil kvality",
  "ruleOutput.lifecycle.monitor": "Sledovat",
  "ruleOutput.lifecycle.search": "Vyhledat",
  "ruleOutput.lifecycle.fetch_subtitles": "Stáhnout titulky",
  "ruleOutput.lifecycle.move_to_library": "Přesunout do knihovny",
  "ruleOutput.lifecycle.move_to_root": "Přesunout do kořenové složky",
  "ruleOutput.lifecycle.unmonitor": "Zrušit sledování",
  "ruleOutput.lifecycle.delete_files": "Smazat soubory",
  "ruleOutput.lifecycle.delete_title": "Smazat titul a soubory",
  "ruleOutput.lifecycle.notify": "Upozornit",
  "ruleOutput.lifecycle.monitor_season": "Sledovat řadu",
  "ruleOutput.lifecycle.fetch_season_subtitles": "Stáhnout titulky řady",
  "ruleOutput.lifecycle.unmonitor_season": "Zrušit sledování řady",
  "ruleOutput.lifecycle.delete_season_files": "Smazat soubory řady",
  "ruleOutput.lifecycle.notify_season": "Upozornit na řadu",
  "ruleOutput.lifecycle.monitor_episode": "Sledovat epizodu",
  "ruleOutput.lifecycle.fetch_episode_subtitles": "Stáhnout titulky epizody",
  "ruleOutput.lifecycle.unmonitor_episode": "Zrušit sledování epizody",
  "ruleOutput.lifecycle.delete_episode_files": "Smazat soubory epizody",
  "ruleOutput.lifecycle.notify_episode": "Upozornit na epizodu",
  "ruleOutput.lifecycle.transcode": "Překódovat",
  "ruleOutput.lifecycle.transcode.keep": "Ponechat původní",
  "ruleOutput.lifecycle.transcode.replace": "Nahradit původní",
  "ruleOutput.lifecycle.transcode_keep": "Překódovat a ponechat původní",
  "ruleOutput.lifecycle.transcode_replace": "Překódovat a nahradit původní",
  "ruleOutput.lifecycle.transcode_season_keep":
    "Překódovat řadu a ponechat původní",
  "ruleOutput.lifecycle.transcode_season_replace":
    "Překódovat řadu a nahradit původní",
  "ruleOutput.lifecycle.transcode_episode_keep":
    "Překódovat epizodu a ponechat původní",
  "ruleOutput.lifecycle.transcode_episode_replace":
    "Překódovat epizodu a nahradit původní",
  "ruleSubject.lifecycle.title": "Titul",
  "ruleSubject.lifecycle.season": "Řada",
  "ruleSubject.lifecycle.episode": "Epizoda",
  "ruleOutput.lifecycle.notify.placeholder": "Text oznámení",
  "ruleOutput.request.approve": "Schválit",
  "ruleOutput.request.deny": "Zamítnout",
  "ruleOutput.request.mark_bad": "Označit soubor jako vadný",
  "ruleOutput.request.reject_report": "Zamítnout hlášení",
  "ruleOutput.request.manual": "Ponechat k posouzení",
  "ruleOutput.request.set_quality_profile": "Profil kvality",
  "ruleOutput.request.set_lease_days": "Výpůjčka",
  "ruleOutput.request.set_lease_days.placeholder":
    "Počet dní, nebo 0 pro uchování navždy",
  "ruleOutput.request.set_monitor": "Sledování",
  "ruleOutput.request.set_monitor_seasons": "Sledované řady",
  "ruleOutput.request.set_monitor_seasons.placeholder":
    "Čísla řad oddělená čárkami",
  "ruleOutput.request.set_required_audio_languages": "Požadované jazyky zvuku",
  "ruleOutput.request.set_preferred_audio_languages":
    "Preferované jazyky zvuku",
  "ruleOutput.request.disable_quality_profiles": "Vypnout profily kvality",
  "ruleOutput.request.add_tags": "Přidat štítky",
  "ruleOutput.request.notify": "Oznámit",
  "ruleOutput.request.notify.placeholder": "Text oznámení",
  "ruleOutput.request.reasons": "Kódy důvodů",
  "ruleOutput.request.reasons.placeholder": "Jeden kód důvodu na řádek",
  "settings.proxyReachThrough": "Připojit přes",
  "settings.proxyReachThroughHelp":
    "Scryer posílá požadavky na tento řešitel přes zvolenou transportní proxy nebo tunel. Přímo znamená připojení z vlastní sítě Scryeru.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "Řešitel výzev nelze připojit přes jiný řešitel výzev.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "Řešitel výzev nelze připojit přes sebe sama.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "Proxy nebo tunel pro připojení k řešiteli nebyl nalezen.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "Proxy nebo tunel pro připojení k řešiteli je zakázán.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "Přes jinou proxy lze připojit pouze řešitel výzev.",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "Přes tuto proxy se připojuje jeden nebo více řešitelů výzev. Nejprve je změňte.",
  "tours.onboarding.welcome.title": "Vítejte ve Scryeru",
  "tours.onboarding.welcome.body":
    "Scryer vyhledává, stahuje a třídí vaše filmy, seriály a anime. Tady je krátká prohlídka; kdykoli ji můžete přeskočit.",
  "tours.onboarding.search.title": "Hledejte cokoli",
  "tours.onboarding.search.body":
    "Najděte titul, nastavení nebo akci odkudkoli. Stisknutím ⌘K nebo Ctrl+K otevřete hledání z klávesnice.",
  "tours.onboarding.libraries.title": "Vaše knihovny",
  "tours.onboarding.libraries.body":
    "Filmy, seriály a anime mají každé svou knihovnu: co máte, co chybí a co je na cestě.",
  "tours.onboarding.discover.title": "Objevujte a žádejte",
  "tours.onboarding.discover.body":
    "Procházejte návrhy podle svých knihoven, požádejte o titul a sledujte každou žádost v Žádostech.",
  "tours.onboarding.lists.title": "Seznamy",
  "tours.onboarding.lists.body":
    "Sledujte seznamy od poskytovatelů, jako je Trakt nebo váš seznam Plex Watchlist. Scryer je udržuje synchronizované a jejich tituly za vás přidá nebo o ně požádá.",
  "tours.onboarding.activity.title": "Aktivita",
  "tours.onboarding.activity.body":
    "Stahování a importy tak, jak probíhají, a vše, co čeká na vaše rozhodnutí.",
  "tours.onboarding.indexers.title": "Indexery a klienti pro stahování",
  "tours.onboarding.indexers.body":
    "Scryer potřebuje alespoň jeden indexer k hledání vydání a klienta pro stahování, který je stáhne. Klienti pro stahování jsou hned další položka v nabídce.",
  "tours.onboarding.qualityProfiles.title": "Profily kvality",
  "tours.onboarding.qualityProfiles.body":
    "Profil kvality určuje, jaké kvality může titul mít a kdy má Scryer dál hledat lepší vydání.",
  "tours.onboarding.rules.title": "Pravidla",
  "tours.onboarding.rules.body":
    "Pravidla hodnotí vydání, aby Scryer upřednostnil ta, která chcete, a vynechal ta, která nechcete.",
  "tours.onboarding.mediaServers.title": "Mediální servery",
  "tours.onboarding.mediaServers.body":
    "Připojte Jellyfin / Silo, Plex nebo Emby, aby Scryer věděl, co jste viděli. Aby se server obnovil po každém importu ve Scryeru, nainstalujte také plugin daného serveru v Pluginech.",
  "tours.onboarding.notifications.title": "Oznámení",
  "tours.onboarding.notifications.body":
    "Dozvíte se o stažených vydáních, importech a všem, co vyžaduje pozornost, tam, kde chcete. Služby přidáte z tohoto panelu Pluginy. Jsou tu i Jellyfin / Silo, Plex a Emby: server se po importu obnoví, až když z tohoto panelu nainstalujete jeho plugin, i když je už připojený v Mediálních serverech.",
  "tours.onboarding.plugins.title": "Pluginy",
  "tours.onboarding.plugins.body":
    "Pluginy přidávají indexery, klienty pro stahování a služby oznámení. Zde je instalujete a aktualizujete.",
  "tours.release0234.welcome.title": "Co je nového ve Scryeru 0.23.4",
  "tours.release0234.welcome.body":
    "Rychlý pohled na hlavní novinky tohoto vydání. Můžete ho kdykoli přeskočit.",
  "tours.release0234.qualityProfiles.title": "Mějte titul ve více kvalitách",
  "tours.release0234.qualityProfiles.body":
    "Knihovna teď může uchovávat soubor pro každý z několika profilů kvality, například 4K i 1080p téhož titulu. Přidejte je zde v části Doplňkové profily kvality.",
  "tours.release0234.filters.title": "Filtry, které si uložíte",
  "tours.release0234.filters.body":
    "Sestavte filtr z podmínek a uložte si ho. Uložené filtry fungují v katalozích, v Objevování, Požadovaných, Kalendáři i Historii.",
  "tours.release0234.overlays.title": "Překryvy plakátů",
  "tours.release0234.overlays.body":
    "Scryer umí na plakáty kreslit odznaky kvality a odesílat je na vaše mediální servery. Knihovny a šablony vyberete zde.",
  "tours.release0234.jobs.title": "Dlouhé úlohy jsou v Aktivitě",
  "tours.release0234.jobs.body":
    "Skenování, přesuny, překódování a další dlouhé úlohy se během běhu zobrazují nad stahováním. Úloha, která selže, tam zůstane, dokud ji nezavřete.",
  "tours.release0234.notifications.title": "Oznámení na jednom místě",
  "tours.release0234.notifications.body":
    "Zvonek uchovává zprávy, které jste zavřeli, a ukazuje úlohy, které stále běží na pozadí.",
  "tours.stepOf": "Krok {{current}} z {{total}}",
  "tours.skip": "Přeskočit prohlídku",
  "tours.back": "Zpět",
  "tours.next": "Další",
  "tours.done": "Hotovo",
  "tours.searchInvitation": "Teď je řada na vás. Něco vyhledejte.",
  "tours.sampleNotification.title": "Toto je zkušební oznámení",
  "tours.sampleNotification.body":
    "Zavřené zprávy najdete zde, takže si je můžete přečíst později.",
  "tours.saveFailed":
    "Průběh prohlídky se nepodařilo uložit, takže se může zobrazit znovu.",
  "deletePreview.linkedFilm.heading": "Tento soubor filmu sdílí i {{names}}.",
  "deletePreview.linkedFilm.anotherTitle": "jiný titul",
  "deletePreview.linkedFilm.thisNameOnly": "Odebrat jen tento název",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} si ponechá svůj název a soubor zůstane na disku.",
  "deletePreview.linkedFilm.bothNames": "Odebrat oba názvy",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "Odebere také soubor filmu u {{names}}, který zůstane v knihovně. Soubor zmizí z disku.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Smaže také soubor filmu u {{names}}. Oba tituly zůstanou.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · soubory: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "Název druhého titulu odebrat nemůžete, proto lze odebrat jen název tohoto titulu.",
  "deletePreview.linkedFilm.outsideSelection":
    "Tituly mimo tento výběr: {{count}}",
  "title.filmLink.linked": "Oba tituly sdílejí jeden soubor na disku.",
  "title.filmLink.broken": "Tyto tituly už nesdílejí jeden soubor na disku.",
  "title.filmLink.none": "Každý titul má na disku vlastní soubor.",
  "title.filmLink.link": "Sdílet jeden soubor",
  "title.filmLink.unlink": "Přestat sdílet",
  "title.filmLink.linkedStatus": "Oba tituly nyní sdílejí jeden soubor.",
  "title.filmLink.unlinkedStatus":
    "Oba tituly už nesdílejí soubor. Oba názvy zůstávají.",
  "title.filmLink.addRefused":
    "Film byl přidán, ale jeho soubor nebyl sdílen: {{reason}}",
  "title.filmLink.addHeading": "Sdílet soubor, který už je na disku",
  "title.filmLink.addNone": "Nesdílet soubor",
  "title.filmLink.addShareWith": "Sdílet soubor, který už má {{name}}",
  "title.filmLink.addShareHint": "Jeden soubor na disku slouží oběma titulům.",
  "error.reason.FILM_LINK_NOT_SAME_FILM":
    "Tento film není ten film, který uvádí film seriálu.",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "Jeden z těchto titulů je už spárován s jinou položkou tohoto filmu.",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES":
    "Oba tituly už mají vlastní soubor.",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "Titul má pro tento film více souborů, takže není jasné, který sdílet.",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "Oba tituly jsou na různých svazcích, kde nelze sdílet jeden soubor.",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "Disk s těmito tituly neumí sdílet jeden soubor mezi dvěma názvy.",
  "error.reason.FILM_LINK_UNVERIFIABLE":
    "Sdílený soubor se nepodařilo ověřit, proto byl znovu odebrán.",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "Název, který by sdílený soubor dostal, už má jiný soubor.",
  "error.reason.FILM_LINK_PLACEMENT_FAILED": "Soubor se nepodařilo sdílet.",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "Soubor byl na disku sdílen, ale jeho záznam se nepodařilo uložit. Nový název zůstal na místě.",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "Profil kvality druhého titulu tento soubor nepřijal, takže si ponechal vlastní.",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "Facet druhého titulu je vypnutý, proto jeho soubor zůstal beze změny.",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "Jeden titul se přesunul na jiný svazek, takže už nesdílejí soubor.",
  "error.reason.FILM_LINK_NOT_SHARED":
    "Oba názvy už neodkazují na stejný soubor.",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "Vyberte, zda odebrat jen tento název, nebo oba názvy.",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "Odebrání obou názvů vyžaduje oprávnění spravovat i druhý titul.",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "První název byl odebrán, ale soubor druhého titulu zůstal.",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "Druhý titul právě prochází jinou změnou. Zkuste to znovu, až skončí.",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "Nelze určit, zda oba názvy patří jednomu souboru, proto se nic nezměnilo.",
  "error.reason.FILM_LINK_PERMISSION_DENIED":
    "Nemáte oprávnění měnit druhý titul.",
  "error.reason.FILM_LINK_NOT_FOUND":
    "Druhý titul nebo jeho soubor už neexistuje.",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "Sdílený soubor filmu nelze zpracovat kvůli neočekávané chybě.",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "Tím by se nahradil soubor označený u titulu jako vadný, proto čeká na kontrolu.",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE":
    "Toto hlášení nelze použít pro vybranou akci.",
  "error.reason.MEDIA_RECYCLE_FAILED": "Soubor se nepodařilo smazat.",
  "error.reason.MEDIA_DETAILS_TOO_LONG":
    "Podrobnosti jsou příliš dlouhé. Použijte nejvýše 4096 znaků.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "Pokud je důvodem Něco jiného, popište problém.",
  "error.reason.MEDIA_REASON_UNKNOWN": "Tento důvod hlášení není rozpoznán.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "Tento soubor má další pevné odkazy, takže jeho smazání by neuvolnilo místo. Místo toho ho označte jako vadný.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "Tento soubor je pevně propojen se svou kopií ve stažených souborech. Smažte oba názvy, nebo akci zrušte.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "Mazání nahlášeného souboru není na této platformě podporováno. Místo toho ho označte jako vadný.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "Tato položka je soubor označený pro svůj titul jako vadný. Potvrďte jeho obnovení a zrušení označení.",
  "settings.overlays.pushItemSeasons": "Plakáty řad:",
  "settings.overlays.pushItemEpisodes": "Titulní karty epizod:",
  "settings.overlays.pushItemBadged": "S obrázkem ze Scryeru: {{count}}",
  "settings.overlays.pushItemUnsupported": "{{count}} server nepodporuje",
  "settings.overlays.pushItemSkipped": "{{count}} přeskočeno",
  "settings.overlays.showDeletionDates":
    "Zobrazit data smazání podle životního cyklu",
  "settings.overlays.showDeletionDatesHelp":
    "Tituly, série a epizody, které pravidlo životního cyklu brzy smaže, zobrazí odznak „odchází za N dní“ na mediálních serverech se zapnutým odesíláním plakátů a ve Scryeru. Překryvy knihovny k tomu nemusí být zapnuté.",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "Adresa API Silo musí být URL s HTTP nebo HTTPS bez přihlašovacích údajů, dotazu a fragmentu.",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "Adresa API Silo neodpověděla jako Silo.",
  "settings.mediaServerSiloApiUrl": "Adresa API Silo",
  "settings.mediaServerSiloApiUrlHelp":
    "Pro připojení k Jellyfinu obsluhované přes Silo: vlastní adresa API Silo, kterou Scryer používá pro to, co API Jellyfinu neumí, například odesílání překryvů. Pro Jellyfin ponechte prázdné.",
  "settings.mediaServerSiloDetected": "Silo rozpoznáno",
  "settings.overlays.title": "Překryvy",
  "settings.overlays.navTemplates": "Šablony knihoven",
  "settings.overlays.navCollections": "Seznamy a kolekce",
  "settings.overlays.navSync": "Synchronizace",
  "settings.overlays.loadError": "Nastavení překryvů se nepodařilo načíst.",
  "settings.overlays.saveError": "Změnu se nepodařilo uložit.",
  "settings.overlays.revertError": "Plakáty se nepodařilo vrátit.",
  "settings.overlays.validateError": "Šablonu se nepodařilo zkontrolovat.",
  "settings.overlays.statusTitle": "Stav",
  "settings.overlays.counts":
    "Překryvy má {{rendered}} z {{total}} plakátů v zapnutých knihovnách.",
  "settings.overlays.failedCount": "Nepodařilo se vykreslit: {{count}}.",
  "settings.overlays.noArtworkCount":
    "Zatím bez obrázku plakátu, na který lze kreslit: {{count}}.",
  "settings.overlays.rebuild": "Sestavit znovu",
  "settings.overlays.rebuildQueued":
    "Opětovné sestavení překryvů spuštěno. Nezměněné plakáty se přeskakují.",
  "settings.overlays.passRunning":
    "Sestavování: zkontrolováno {{processed}} z {{total}} titulů, znovu vykresleno {{rendered}}.",
  "settings.overlays.passQueued": "Opětovné sestavení je ve frontě.",
  "settings.overlays.pushTitle": "Mediální servery",
  "settings.overlays.pushHelp":
    "Plakát, který potom na serveru změníte, zůstane beze změny. Vypnutí serveru mu vrátí plakáty bez překryvu.",
  "settings.overlays.pushFor": "Odesílat plakáty do {{server}}",
  "settings.overlays.pushOn": "Plakáty se budou odesílat do {{server}}.",
  "settings.overlays.pushOff": "Do {{server}} se vrátí plakáty bez překryvu.",
  "settings.overlays.pushCounts": "Aktuální: {{count}}",
  "settings.overlays.pushChangedCount": "Změněno tam a ponecháno: {{count}}",
  "settings.overlays.pushFailedCount": "Selhalo: {{count}}",
  "settings.overlays.pushUnavailable":
    "Nedostupné: připojení je vypnuté nebo nemá přihlašovací údaje.",
  "settings.overlays.pushSilo": "Silo",
  "settings.overlays.pushNoServers":
    "Zatím žádná připojení k mediálním serverům. Přidejte je v části Mediální servery.",
  "settings.overlays.pushLoadError": "Mediální servery se nepodařilo načíst.",
  "settings.overlays.refusal.unavailable":
    "Překryvy nejsou na tomto serveru k dispozici.",
  "settings.overlays.refusal.reconcileIntervalTooShort":
    "Mezi dvěma úplnými kontrolami musí být alespoň 15 minut.",
  "settings.overlays.refusal.templateNameEmpty": "Pojmenujte šablonu.",
  "settings.overlays.refusal.previewFacetUnknown":
    "Plakáty pro náhled pocházejí z knihoven filmů, seriálů nebo anime.",
  "settings.overlays.refusal.pushProviderUnsupported":
    "Na tento druh serveru nelze plakáty odesílat.",
  "settings.overlays.refusal.pushFormatUnsupported":
    "Server nepřijímá plakáty v tomto formátu obrázku.",
  "settings.overlays.refusal.pushImageTooLarge":
    "Plakát byl i po zmenšení příliš velký na odeslání.",
  "settings.overlays.refusal.plexCollectionsUnavailable":
    "Kolekce Plexu nejsou na tomto serveru k dispozici.",
  "settings.overlays.refusal.collectionListNotPublic":
    "Jako kolekce v Plexu lze zobrazit jen veřejné seznamy.",
  "settings.overlays.refusal.collectionNotShown":
    "Nejprve zobrazte tento seznam v Plexu jako kolekci.",
  "settings.overlays.refusal.collectionProviderNotShown":
    "Žádný seznam tohoto poskytovatele se v Plexu nezobrazuje.",
  "settings.overlays.refusal.collectionColourInvalid":
    "Zadejte barvu ve tvaru #rrggbb.",
  "settings.overlays.refusal.collectionTextTooLong":
    "Popisek může mít nejvýše 60 znaků.",
  "settings.overlays.refusal.collectionLogoTooLarge":
    "Logo může mít nejvýše 2 MB.",
  "settings.overlays.refusal.collectionLogoUnsupported":
    "Loga mohou být obrázky PNG, JPEG nebo WebP.",
  "settings.overlays.refusal.collectionLogoSourceUnknown":
    "Logo musí pocházet od poskytovatele nebo z nahraného souboru, případně být vynecháno.",
  "settings.overlays.refusal.episodeFacetUnsupported":
    "Překryvy epizod jsou jen pro knihovny seriálů a anime.",
  "settings.overlays.refusal.episodeStillFetchFailed":
    "Snímek epizody se nepodařilo stáhnout. Zkusí se to znovu později.",
  "settings.overlays.revertAll": "Vrátit vše na originály",
  "settings.overlays.revertConfirmTitle": "Vrátit všechny plakáty?",
  "settings.overlays.revertConfirm":
    "Překryvy se vypnou ve všech knihovnách a každý plakát se znovu poskytuje ze svého originálu. Vykreslené překryvy se odstraní; originály zůstanou zachovány.",
  "settings.overlays.reverted": "Plakáty vrácené na originály: {{count}}.",
  "settings.overlays.librariesTitle": "Knihovny",
  "settings.overlays.library": "Knihovna",
  "settings.overlays.template": "Šablona",
  "settings.overlays.enabled": "Zapnuto",
  "settings.overlays.enableFor": "Překryvy plakátů pro {{library}}",
  "settings.overlays.episodes": "Epizody",
  "settings.overlays.episodesFor": "Překryvy epizod pro {{library}}",
  "settings.overlays.enablePostersTitle": "Zapnout překryvy plakátů?",
  "settings.overlays.enablePostersConfirm":
    "Scryer uloží do své datové složky vykreslený plakát pro každý titul v knihovně {{library}}. Ověřte, že je na disku dost místa.",
  "settings.overlays.enableEpisodesTitle": "Zapnout překryvy epizod?",
  "settings.overlays.enableEpisodesConfirm":
    "Scryer uloží do své datové složky vlastní obrázek pro každou epizodu se souborem v knihovně {{library}}, což může zabrat hodně místa na disku. Scryer nahradí obrázky epizod na mediálním serveru vlastní kopií původního záběru z epizody. Když tuto volbu později vypnete, vrátí se prostý záběr, ne vlastní titulní karta, která tam byla předtím.",
  "settings.overlays.diskEstimatePosters":
    "Odhadované místo na disku: {{size}} (titulů: {{count}}).",
  "settings.overlays.diskEstimateEpisodes":
    "Odhadované místo na disku: {{size}} (epizod se souborem: {{count}}).",
  "settings.overlays.diskEstimateLoading": "Odhaduje se místo na disku…",
  "settings.overlays.diskEstimateError":
    "Místo na disku se nepodařilo odhadnout.",
  "settings.overlays.episodeStillsTitle": "Snímky epizod",
  "settings.overlays.episodeStillsFailed":
    "Nepodařilo se stáhnout: {{count}}. Nejčastěji: {{reason}}",
  "settings.overlays.episodeStillsNoFailures": "Žádná neúspěšná stažení.",
  "settings.overlays.episodeStillsCount": "Spočítat epizody",
  "settings.overlays.episodeStillsCounting": "Počítání…",
  "settings.overlays.episodeStillsCounts":
    "Epizody se souborem: {{withFile}}. Uložené snímky: {{ready}}. Čeká: {{pending}}.",
  "settings.overlays.episodeStillsLoadError":
    "Stav snímků epizod se nepodařilo načíst.",
  "settings.overlays.episodeStillsCountError":
    "Epizody se nepodařilo spočítat.",
  "settings.overlays.turnOn": "Zapnout",
  "settings.overlays.builtinTemplate": "Vestavěná",
  "settings.overlays.countdownTitle": "Odpočet smazání",
  "settings.overlays.builtinCountdown": "Odpočet vestavěné šablony",
  "settings.overlays.builtinCountdownHelp":
    "Vlastní šablony plakátů si nastavují vlastní. Karty epizod si ponechávají vestavěný jednořádkový odznak.",
  "settings.overlays.templateCountdownHelp":
    "Zobrazuje se u titulů, které pravidlo životního cyklu brzy smaže, pokud šablona sama nezobrazuje pole životního cyklu.",
  "settings.overlays.countdownStyle.cornerRibbon": "Rohová stuha vpravo nahoře",
  "settings.overlays.countdownStyle.cornerRibbonLeft":
    "Rohová stuha vlevo nahoře",
  "settings.overlays.countdownStyle.flag": "Vlajka",
  "settings.overlays.countdownStyle.bookmark": "Záložka",
  "settings.overlays.countdownStyle.badge": "Štítek",
  "settings.overlays.renderingTitle": "Vykreslování",
  "settings.overlays.reconcileHours": "Pojistná kontrola (hodiny)",
  "settings.overlays.reconcileHelp":
    "Kontroly probíhají jen v noci, mezi 3. a 9. hodinou ranní.",
  "settings.overlays.settingsSaved": "Nastavení překryvů uloženo.",
  "settings.overlays.settingsInvalid": "Zadejte číslo do obou nastavení.",
  "settings.overlays.templatesTitle": "Šablony",
  "settings.overlays.newTemplate": "Nová šablona",
  "settings.overlays.noTemplates":
    "Žádné vlastní šablony. Knihovny používají vestavěnou šablonu.",
  "settings.overlays.templateName": "Název",
  "settings.overlays.templateNameRequired": "Pojmenujte šablonu.",
  "settings.overlays.templateSvg": "SVG",
  "settings.overlays.templateFormatVersion": "Formát šablony verze {{version}}",
  "settings.overlays.templateFieldsTitle": "Pole",
  "settings.overlays.validate": "Zkontrolovat šablonu",
  "settings.overlays.addBadge": "Přidat odznak",
  "settings.overlays.badges": "Odznaky",
  "settings.overlays.noBadges": "Zatím žádné odznaky. Přidejte nějaký výše.",
  "settings.overlays.removeBadge": "Odebrat odznak",
  "settings.overlays.badgeKindResolution": "Rozlišení",
  "settings.overlays.badgeKindHdr": "HDR",
  "settings.overlays.badgeKindAudio": "Zvuk",
  "settings.overlays.badgeKindEdition": "Edice",
  "settings.overlays.badgeKindStatus": "Stav seriálu",
  "settings.overlays.badgeKindRatings": "Hodnocení",
  "settings.overlays.ratingSources": "Zdroje",
  "settings.overlays.ratingSourcesNone": "Vyberte zdroje",
  "settings.overlays.ratingsHelp":
    "Dlaždice zdrojů, od kterých titul nemá skóre, se vynechají a ostatní se přisunou.",
  "settings.overlays.ratingLayout": "Logo",
  "settings.overlays.ratingLayoutAbove": "Nad skóre",
  "settings.overlays.ratingLayoutBeside": "Vedle skóre",
  "settings.overlays.stackDirection": "Řazení",
  "settings.overlays.stackDown": "Dolů",
  "settings.overlays.stackUp": "Nahoru",
  "settings.overlays.stackRight": "Doprava",
  "settings.overlays.stackLeft": "Doleva",
  "settings.overlays.stackGap": "Mezera",
  "settings.overlays.textFit": "Přizpůsobení textu",
  "settings.overlays.textFitOff": "Pevná velikost",
  "settings.overlays.textFitShrink": "Zmenšit, aby se vešel",
  "settings.overlays.textFitWrap": "Zalomit, nejvýše řádků: {{lines}}",
  "settings.overlays.formatLogos": "Zobrazit loga formátů",
  "settings.overlays.badgeKindCodec": "Video kodek",
  "settings.overlays.badgeKindSource": "Zdroj",
  "settings.overlays.badgeKindCountdown": "Odpočet do smazání",
  "settings.overlays.countdownToday": "Odchází dnes",
  "settings.overlays.countdownTomorrow": "Odchází zítra",
  "settings.overlays.countdownInDays": "Odchází za {{count}} dní",
  "settings.overlays.previewOn": "Náhled na plakátu z",
  "settings.overlays.previewOnEpisodes": "Náhled na epizodě z",
  "settings.overlays.previewEpisodePlaceholder":
    "Zobrazeno na zástupném obrázku. Z vaší knihovny zatím není uložen žádný obrázek epizody.",
  "settings.overlays.episodeTemplatesTitle": "Šablony epizod",
  "settings.overlays.newEpisodeTemplate": "Nová šablona epizod",
  "settings.overlays.noEpisodeTemplates":
    "Žádné vlastní šablony epizod. Knihovny používají vestavěnou šablonu epizod.",
  "settings.overlays.episodeTemplate": "Šablona epizod",
  "settings.overlays.episodeTemplateFor": "Šablona epizod pro {{library}}",
  "settings.overlays.duplicateTemplate": "Duplikovat",
  "settings.overlays.templateCopyName": "{{name}} (kopie)",
  "settings.overlays.deleteEpisodeTemplateConfirm":
    "Knihovny používající „{{name}}“ přejdou na vestavěnou šablonu epizod a jejich obrázky epizod se znovu vykreslí.",
  "settings.overlays.refusal.templateShapeMismatch":
    "Tato šablona je pro jiný tvar obrázku. Pro plakáty použijte šablonu plakátu a pro epizody šablonu epizod.",
  "settings.overlays.previewOnMovies": "Filmy",
  "settings.overlays.previewOnSeries": "Seriály",
  "settings.overlays.previewOnAnime": "Anime",
  "settings.overlays.previewShuffle": "Zamíchat",
  "settings.overlays.previewLibraryPosterTitle":
    "Zobrazeno na titulu {{title}} z vaší knihovny.",
  "settings.overlays.previewCatalogPosterTitle":
    "Zobrazeno přes malý plakát titulu {{title}} z knihovny; skutečné vykreslení použije plakát v plné velikosti.",
  "settings.overlays.badgeKindCustom": "Text",
  "settings.overlays.badgeText": "Text",
  "settings.overlays.badgeTextHelp":
    "Pevný text a zástupné symboly polí, například {{example}}.",
  "settings.overlays.showWhen": "Zobrazit, když",
  "settings.overlays.hideWhen": "Skrýt, když",
  "settings.overlays.conditionHelp":
    "Odznak se zobrazí pro hodnoty zaškrtnuté v Zobrazit, když, kromě těch zaškrtnutých v Skrýt, když.",
  "settings.overlays.conditionTextOnly":
    "Tyto podmínky používají syntaxi, kterou rozbalovací seznamy neumějí zobrazit, proto se upravují jako text: pole (má hodnotu), pole=a|b nebo pole!=a|b, s ; mezi klauzulemi.",
  "settings.overlays.conditionField": "Zobrazit pro",
  "settings.overlays.conditionFieldNone": "Vždy (bez podmínky)",
  "settings.overlays.conditionAll": "Vše",
  "settings.overlays.conditionNever": "Nikdy",
  "settings.overlays.editionValuesHelp":
    "Názvy edic oddělené čárkami, například Director's Cut, Extended. Ponechte Zobrazit, když prázdné, aby se odznak zobrazil pro každou edici. Skrytí má přednost.",
  "settings.overlays.positionX": "X",
  "settings.overlays.positionY": "Y",
  "settings.overlays.width": "Šířka",
  "settings.overlays.height": "Výška",
  "settings.overlays.fontSize": "Velikost písma",
  "settings.overlays.letterSpacing": "Prostrkání písmen",
  "settings.overlays.cornerRadius": "Zaoblení rohů",
  "settings.overlays.backgroundOpacity": "Krytí pozadí (%)",
  "settings.overlays.textColor": "Barva textu",
  "settings.overlays.backgroundColor": "Barva pozadí",
  "settings.overlays.textAlign": "Zarovnání textu",
  "settings.overlays.alignLeft": "Vlevo",
  "settings.overlays.alignCenter": "Na střed",
  "settings.overlays.alignRight": "Vpravo",
  "settings.overlays.editAsSvg": "Upravit jako SVG",
  "settings.overlays.unsupportedTemplate":
    "Tato šablona používá SVG, které vizuální editor neumí zobrazit, takže ji lze upravit jen jako SVG níže.",
  "settings.overlays.resetToBuiltin": "Začít znovu od vestavěné šablony",
  "settings.overlays.preview": "Náhled",
  "settings.overlays.previewRendering": "Vykreslování náhledu",
  "settings.overlays.previewLibraryPoster":
    "Zobrazeno na plakátu z vaší knihovny.",
  "settings.overlays.previewPlaceholder":
    "Zobrazeno na zástupném obrázku: z tohoto druhu knihovny zatím není žádný vykreslený plakát.",
  "settings.overlays.previewError": "Náhled se nepodařilo vykreslit.",
  "settings.overlays.sampleTitle": "Hodnoty náhledu",
  "settings.overlays.sampleChannels": "Kanály",
  "settings.overlays.sampleNone": "Žádné",
  "settings.overlays.sampleShowCountdown": "Zobrazit odpočet smazání",
  "settings.overlays.sampleEditionDefault": "Režisérská verze",
  "settings.overlays.templateValid": "Šablona je platná.",
  "settings.overlays.deleteTemplateTitle": "Smazat šablonu?",
  "settings.overlays.deleteTemplateConfirm":
    "Knihovny používající „{{name}}“ přejdou na vestavěnou šablonu a jejich plakáty se znovu sestaví.",
  "lists.plexCollection.heading": "Kolekce v Plexu",
  "lists.plexCollection.toggle": "Zobrazit tento seznam v Plexu jako kolekci",
  "lists.plexCollection.help":
    "Kolekce dostane název seznamu. Tituly do ní patří, dokud jsou na seznamu, a vypadnou z ní, když ze seznamu zmizí. Kolekce, které jste vytvořili v Plexu, se nikdy nemění.",
  "lists.plexCollection.status":
    "Položky Plexu v kolekci: {{pushed}}, z titulů na seznamu: {{titles}}.",
  "lists.plexCollection.failed":
    "Položky, které se nepodařilo aktualizovat: {{count}}. {{error}}",
  "lists.plexCollection.syncNow": "Synchronizovat kolekce v Plexu",
  "lists.plexCollection.syncQueued": "Synchronizace kolekcí v Plexu spuštěna.",
  "lists.plexCollection.saveFailed":
    "Nastavení kolekce v Plexu se nepodařilo změnit.",
  "lists.plexCollection.syncFailed":
    "Synchronizaci kolekcí v Plexu se nepodařilo spustit.",
  "lists.plexCollection.sortTitle": "V Plexu se řadí jako {{sortTitle}}",
  "lists.plexCollection.order": "Pořadí kolekcí",
  "lists.plexCollection.orderTitle": "Pořadí kolekcí v Plexu",
  "lists.plexCollection.orderHelp":
    "Každý poskytovatel má blok čísel od !1000_ do !9000_ a jeho seznamy se řadí uvnitř něj. Přesunutý seznam zůstává v bloku svého poskytovatele; přesunutím poskytovatele se přesune celý jeho blok. Změny provedené v Plexu se nahradí, až se zde pořadí příště změní.",
  "lists.plexCollection.orderEmpty":
    "Zatím se v Plexu nezobrazuje žádný seznam jako kolekce.",
  "lists.plexCollection.moveUp": "Posunout nahoru",
  "lists.plexCollection.moveDown": "Posunout dolů",
  "lists.plexCollection.moveFailed": "Pořadí kolekcí se nepodařilo změnit.",
  "settings.collectionPosters.title": "Plakáty kolekcí",
  "settings.collectionPosters.list": "Seznam",
  "settings.collectionPosters.poster": "Plakát",
  "settings.collectionPosters.on": "Zapnuto",
  "settings.collectionPosters.off": "Vypnuto",
  "settings.collectionPosters.help":
    "Scryer plakát znovu nahraje, jen když zde změníte jeho vzhled; plakát změněný v Plexu do té doby zůstane beze změny.",
  "settings.collectionPosters.empty":
    "Zatím se v Plexu nezobrazuje žádný seznam jako kolekce.",
  "settings.collectionPosters.enabled": "Kreslit plakát této kolekce",
  "settings.collectionPosters.background": "Pozadí",
  "settings.collectionPosters.label": "Popisek",
  "settings.collectionPosters.labelHelp":
    "Ponechte prázdné, aby se zobrazil název seznamu.",
  "settings.collectionPosters.logoSource": "Logo",
  "settings.collectionPosters.logoSource.provider": "Logo poskytovatele",
  "settings.collectionPosters.logoSource.custom": "Můj obrázek",
  "settings.collectionPosters.logoSource.none": "Žádné",
  "settings.collectionPosters.logoUpload": "Nahrát obrázek",
  "settings.collectionPosters.logoReplace": "Nahradit obrázek",
  "settings.collectionPosters.logoHelp":
    "PNG, JPEG nebo WebP do 2 MB, zmenšené tak, aby se vešlo nad popisek. Nejlépe vypadá průhledné pozadí.",
  "settings.collectionPosters.logoMissing":
    "Zatím není nahraný žádný obrázek: PNG, JPEG nebo WebP do 2 MB. Do té doby se žádné logo nekreslí.",
  "settings.collectionPosters.logoTooLarge": "Tento obrázek je větší než 2 MB.",
  "settings.collectionPosters.logoUploaded":
    "Obrázek nahrán; uložte plakát, aby se použil.",
  "settings.collectionPosters.logoUploadFailed":
    "Obrázek se nepodařilo nahrát.",
  "settings.collectionPosters.noLogo":
    "Scryer pro tohoto poskytovatele nemá logo.",
  "settings.collectionPosters.resetColour": "Barva poskytovatele",
  "settings.collectionPosters.save": "Uložit plakát",
  "settings.collectionPosters.saved":
    "Plakát uložen; do Plexu se dostane při příští synchronizaci kolekcí.",
  "settings.collectionPosters.saveFailed": "Plakát se nepodařilo uložit.",
  "settings.collectionPosters.previewAlt": "Náhled plakátu pro {{name}}",
  "filterBuilder.matchAria": "Jak se kombinují podmínky hodnocení",
  "filterBuilder.matchAll": "Všechny",
  "filterBuilder.matchAny": "Kterákoli",
  "filterBuilder.exclude": "Vyloučit",
  "filterBuilder.not": "Ne",
  "filterBuilder.search": "Hledat...",
  "filterBuilder.any": "Libovolné",
  "filterBuilder.excludeAria": "Vyloučit: {{label}}",
  "filterBuilder.nothingExcluded": "Nic není vyloučeno",
  "filterBuilder.chipInclude": "Kliknutím zahrnout",
  "filterBuilder.chipIncluded": "Zahrnuto; kliknutím vyloučit",
  "filterBuilder.chipExcluded": "Vyloučeno; kliknutím zrušit",
  "filterBuilder.legendInclude": "Zahrnout",
  "filterBuilder.legendExclude": "Vyloučit",
  "filterBuilder.legendCycle": "Dalším kliknutím přepnete",
  "filterBuilder.removeCondition": "Odebrat podmínku",
  "filterBuilder.atLeast": "nejméně",
  "filterBuilder.atMost": "nejvýše",
  "filterBuilder.exactly": "přesně",
  "filterBuilder.between": "mezi",
  "filterBuilder.inNext": "v příštích",
  "filterBuilder.inLast": "v posledních",
  "filterBuilder.notInNext": "ne v příštích",
  "filterBuilder.notInLast": "ne v posledních",
  "filterBuilder.before": "před",
  "filterBuilder.after": "po",
  "filterBuilder.contains": "obsahuje",
  "filterBuilder.doesNotContain": "neobsahuje",
  "filterBuilder.startsWith": "začíná na",
  "filterBuilder.doesNotStartWith": "nezačíná na",
  "filterBuilder.endsWith": "končí na",
  "filterBuilder.doesNotEndWith": "nekončí na",
  "filterBuilder.is": "je",
  "filterBuilder.isNot": "není",
  "filterBuilder.operatorAria": "Porovnání",
  "filterBuilder.fieldAria": "Pole",
  "filterBuilder.value": "Hodnota",
  "filterBuilder.maximum": "Horní mez",
  "filterBuilder.to": "až",
  "filterBuilder.and": "a",
  "filterBuilder.days": "dní",
  "filterBuilder.dayCount": "Počet dní",
  "filterBuilder.date": "Datum",
  "filterBuilder.endDate": "Koncové datum",
  "filterBuilder.minimumVotes": "Přidat minimum hlasů",
  "filterBuilder.minimumVotesAria": "Minimum hlasů",
  "filterBuilder.votesSuffix": "a více hlasů",
  "filterBuilder.removeMinimumVotes": "Odebrat minimum hlasů",
  "filterBuilder.unitMinutes": "min",
  "filterBuilder.yes": "Ano",
  "filterBuilder.no": "Ne",
  "title.catalogFilters.sectionRatings": "Hodnocení",
  "title.catalogFilters.ratingSource": "Zdroj hodnocení",
  "title.catalogFilters.addRating": "Přidat hodnocení",
  "title.catalogFilters.hideUnrated": "Skrýt tituly bez těchto hodnocení",
  "title.catalogFilters.legacyMinimumRating": "Minimální hodnocení {{value}}",
  "title.catalogFilters.sectionAbout": "O titulu",
  "title.catalogFilters.originalLanguage": "Původní jazyk",
  "title.catalogFilters.country": "Země",
  "title.catalogFilters.studio": "Studio",
  "title.catalogFilters.network": "Televizní stanice",
  "title.catalogFilters.ageRating": "Klasifikace",
  "title.catalogFilters.sectionDates": "Data",
  "title.catalogFilters.addDate": "Přidat datum",
  "title.catalogFilters.dateRelease": "Vydání",
  "title.catalogFilters.dateDigitalRelease": "Digitální vydání",
  "title.catalogFilters.dateFirstAired": "První vysílání",
  "title.catalogFilters.dateEpisodeAired": "Odvysílaná epizoda",
  "title.catalogFilters.dateAdded": "Přidáno",
  "title.catalogFilters.sectionFiles": "Soubory",
  "title.catalogFilters.resolution": "Rozlišení",
  "title.catalogFilters.hdrFormat": "Formát HDR",
  "title.catalogFilters.audioCodec": "Zvukový kodek",
  "title.catalogFilters.sectionLibrary": "V mé knihovně",
  "title.catalogFilters.qualityProfile": "Profil kvality",
  "title.catalogFilters.minimumAvailability": "Minimální dostupnost",
  "title.catalogFilters.seasonsMonitored": "Sledované řady",
  "title.catalogFilters.episodesMonitored": "Sledované epizody",
  "title.catalogFilters.monitoredAll": "Všechny",
  "title.catalogFilters.monitoredSome": "Některé",
  "title.catalogFilters.monitoredNone": "Žádné",
  "title.catalogFilters.hasMissingSeason": "Chybí řada",
  "title.catalogFilters.releaseGroup": "Release skupina",
  "title.catalogFilters.sectionNumbers": "Velikosti a počty",
  "title.catalogFilters.addNumber": "Přidat velikost nebo počet",
  "title.catalogFilters.sizeOnDisk": "Velikost na disku",
  "title.catalogFilters.averageEpisodeSize": "Průměrná velikost epizody",
  "title.catalogFilters.seasonCount": "Počet řad",
  "title.catalogFilters.episodeProgress": "Epizody na disku",
  "title.catalogFilters.runtime": "Délka",
  "title.catalogFilters.sectionText": "Text",
  "title.catalogFilters.addText": "Přidat text",
  "title.catalogFilters.textTitle": "Název",
  "title.catalogFilters.textPath": "Cesta",
  "title.catalogFilters.textFileName": "Název souboru",
  "savedFilters.mine": "Moje uložené filtry",
  "savedFilters.manage": "Spravovat",
  "savedFilters.loadFailed": "Uložené filtry se nepodařilo načíst.",
  "savedFilters.none": "Bez uloženého filtru",
  "savedFilters.defaultMarker": "Výchozí",
  "savedFilters.save": "Uložit filtr",
  "savedFilters.saveTitle": "Uložit tyto filtry",
  "savedFilters.saveHint":
    "Uložené filtry vidíte jen vy, na každém zařízení, kde se přihlásíte.",
  "savedFilters.namePlaceholder": "Název filtru",
  "savedFilters.openWithThis": "Otevírat tento katalog s těmito filtry",
  "savedFilters.keepView": "Zachovat aktuální zobrazení a řazení",
  "savedFilters.unsaved": "Tyto filtry mají neuložené změny.",
  "savedFilters.update": "Aktualizovat",
  "savedFilters.saveAsNew": "Uložit jako nový",
  "savedFilters.revert": "Vrátit",
  "savedFilters.saveFailed": "Filtr se nepodařilo uložit.",
  "savedFilters.title": "Uložené filtry",
  "savedFilters.description":
    "Filtry uložené na libovolné stránce. Každý funguje na všech stránkách, které umí použít jeho podmínky. Vidíte je jen vy.",
  "savedFilters.restoreLast":
    "Pokud katalog nemá výchozí filtr, otevřít ho s naposledy použitými filtry a řazením",
  "savedFilters.restoreFailed": "Nastavení se nepodařilo uložit.",
  "savedFilters.conditionCount": "Podmínky: {{count}}",
  "savedFilters.noConditions": "Žádné podmínky",
  "savedFilters.keepsView": "Zachovává zobrazení a řazení",
  "savedFilters.rename": "Přejmenovat",
  "savedFilters.renameAria": "Název uloženého filtru",
  "savedFilters.confirmDelete": "Smazat filtr",
  "savedFilters.defaultFailed": "Výchozí filtr se nepodařilo změnit.",
  "savedFilters.deleteFailed": "Filtr se nepodařilo smazat.",
  "savedFilters.empty":
    "Zatím nemáte žádné uložené filtry. Uložte je z panelu filtrů na libovolné stránce.",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "Tento filtr má více podmínek nebo hodnot, než jeden filtr dovoluje.",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG":
    "Hodnota filtru je příliš dlouhá.",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "Vyberte zdroj hodnocení ze seznamu.",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "Zkontrolujte čísla ve filtru: každé musí mít hodnotu, žádné nesmí být záporné a rozsah musí vést od nižší k vyšší hodnotě.",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "Zkontrolujte data ve filtru: každé musí mít platné datum nebo počet dní a rozsah musí vést od dřívějšího k pozdějšímu.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "Zadejte název uloženého filtru.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG":
    "Název uloženého filtru je příliš dlouhý.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN":
    "Uložený filtr s tímto názvem tu už máte.",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "Dosáhli jste maximálního počtu uložených filtrů. Pro uložení dalšího jeden smažte.",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND":
    "Tento uložený filtr už neexistuje.",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE":
    "Tento filtr je příliš velký na uložení.",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID":
    "Tento filtr nelze uložit, protože jeho obsah není platný.",
  "filterBuilder.listIncomplete":
    "Tento seznam je neúplný: zobrazuje se jen prvních 2 000 hodnot.",
  "title.catalogFilters.unknownProfile": "Neznámý profil",
  "savedFilters.unreadable":
    "Uloženo novější verzí Scryeru; zde jej nelze použít.",
  "discovery.originalTitle": "Původní název",
  "savedFilters.openDiscoverWithThis": "Otevírat Objevování s těmito filtry",
  "pageFilters.button": "Filtry",
  "pageFilters.clearAll": "Vymazat vše",
  "pageFilters.sectionItem": "Položka",
  "pageFilters.itemType": "Typ položky",
  "pageFilters.itemMovie": "Film",
  "pageFilters.itemEpisode": "Epizoda",
  "pageFilters.itemSpecial": "Speciál",
  "pageFilters.sectionEntry": "Záznam",
  "pageFilters.entryKind": "Typ záznamu",
  "pageFilters.kindSeriesPremiere": "Premiéra seriálu",
  "pageFilters.kindSeasonPremiere": "Premiéra řady",
  "pageFilters.kindSeasonFinale": "Finále řady",
  "pageFilters.kindSpecial": "Speciál",
  "pageFilters.episodeTitle": "Název epizody",
  "pageFilters.sectionEvent": "Událost",
  "pageFilters.startedBy": "Spustil",
  "pageFilters.actorUser": "Uživatel",
  "pageFilters.actorAnonymous": "Anonymní",
  "pageFilters.actorSystem": "Systém",
  "pageFilters.eventTime": "Čas události",
  "pageFilters.addEventTime": "Přidat čas události",
  "savedFilters.openPageWithThis": "Otevírat tuto stránku s těmito filtry",
  "savedFilters.notApplicable":
    "Tento filtr zahrnuje jen typy médií, které zde nevidíte.",
  "error.reason.INTERFACE_FILTER_BLANK": "Položky filtru nesmí být prázdné.",
  "title.catalogFilters.minimumAge": "Minimální věk",
  "title.catalogFilters.certificationLevel": "Stupeň klasifikace",
  "unit.years": "let",
  "filterBuilder.choose": "Vyberte",
  "savedFilters.skippedHere": "Podmínky, které zde neplatí: {{count}}",
  "savedFilters.savedOn": "Uloženo na stránce {{page}}",
  "savedFilters.defaultFor": "Výchozí na:",
  "error.reason.IMPORT_DISC_TITLE_UNCLEAR":
    "Disk neuvádí, který z jeho titulů je film. Zkontrolujte jej v Ručním importu.",
  "error.reason.IMPORT_DISC_STREAMS_UNCLEAR":
    "Zvukové stopy a titulky filmu nejsou ve všech částech disku stejné, nebo některou z nich nelze převzít. Zkontrolujte jej v Ručním importu.",
  "error.reason.IMPORT_DISC_SCRAMBLED":
    "Disk je stále chráněn proti kopírování, takže jej nelze přečíst.",
  "error.reason.IMPORT_DISC_NAVIGATION_INCOMPLETE":
    "Index disku nebo některý z jeho playlistů chybí nebo jej nelze přečíst.",
  "error.reason.IMPORT_DISC_MULTI_ANGLE":
    "Film na tomto disku má více než jeden úhel kamery. Zkontrolujte jej v Ručním importu.",
  "error.reason.IMPORT_DISC_BDJ_UNRESOLVED":
    "Tento disk spouští své tituly z programů Java, takže film nelze najít automaticky. Zkontrolujte jej v Ručním importu.",
  "error.reason.IMPORT_DISC_STILL_OR_INTERACTIVE":
    "Jediné dlouhé tituly na tomto disku se zastavují na statickém obrázku nebo čekají na vstup.",
  "error.reason.IMPORT_DISC_FORMAT_UNSUPPORTED":
    "Tento disk není Blu-ray. Na filmový soubor lze převést jen disky Blu-ray.",
  "error.reason.IMPORT_DISC_REMUX_QUEUED":
    "Disk se převádí na soubor filmu. Import bude pokračovat, až to bude hotové.",
  "error.reason.IMPORT_DISC_REMUX_ENDED":
    "Disk nebyl převeden na soubor filmu: jeho kopírování skončilo dřív, než bylo hotové. Zkontrolujte jej v Ručním importu a zkopírujte jej znovu, nebo vyberte jiný titul.",
  "error.reason.IMPORT_DISC_NO_REMUX_POLICY":
    "Profil kvality titulu nemá profil překódování, proto disk nelze převést na soubor filmu. Vyberte jej v profilu kvality, nebo disk zkontrolujte v Ručním importu.",
  "error.reason.IMPORT_DISC_TRANSCODING_DISABLED":
    "Toto stažení je složka disku a překódování je na tomto serveru vypnuté, proto ji nelze převést na soubor filmu. Stažení zůstává zachováno ke kontrole.",
  "error.reason.IMPORT_DISC_SEAM_UNALIGNED":
    "Část filmu na tomto disku nelze čistě vystřihnout z jejího klipu. Zkontrolujte jej v Ručním importu.",
  "error.reason.IMPORT_DISC_LAYOUT_TOO_LARGE":
    "Film na tomto disku je rozdělen na více kusů, než dokáže Scryer číst jako jeden zdroj. Zkontrolujte jej v Ručním importu.",
  "error.reason.IMPORT_DISC_DOLBY_VISION_UNCLEAR":
    "Film na tomto disku má Dolby Vision, ale Scryer nedokáže určit, který stream ho nese, proto disk nebyl zkopírován. Zkontrolujte jej v Ručním importu.",
  "error.reason.IMPORT_DISC_DOLBY_VISION_NEEDS_REMUX":
    "Film na tomto disku má Dolby Vision a profil překódování titulu by ho ztratil: převádí jen zvuk, nebo kóduje video s nastavením, které Dolby Vision nepřenese. Vyberte profil překódování, který kóduje 10bitové AV1 pomocí SVT-AV1 nebo libaom nebo 10bitové HEVC pomocí x265, nebo takový, který pouze kopíruje, případně ho zkontrolujte v ručním importu.",
  "error.reason.IMPORT_DISC_OTHER_TITLE_QUEUED":
    "Jiný titul z tohoto stahování se pro tento import už převádí na soubor filmu. Tento výběr nebyl použit: počkejte, až převod skončí, nebo jej zrušte, a pak vyberte znovu.",
  "error.reason.IMPORT_DISC_TITLE_ALREADY_PLACED":
    "Disk tohoto stahování už do knihovny umístil soubor filmu, takže se z něj žádný další titul nekopíruje. Soubor v knihovně zůstává zachován.",
  "error.reason.IMPORT_INCUMBENT_PLACED_BY_THIS_DOWNLOAD":
    "Toto stahování už tento film do knihovny umístilo, takže titul zkopírovaný z jeho disku nebyl importován znovu. Soubor v knihovně zůstal zachován.",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "Tento titul tento profil kvality nemá, nebo je pro tento titul vypnutý.",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "Cíl souboru je už uložen pro jiný profil kvality tohoto titulu, takže toto stahování čeká na ruční import.",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "Soubor v knihovně, který by se nahradil, je uložen pro jiný profil kvality tohoto titulu, takže zůstal na místě.",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "To patří k jinému profilu kvality tohoto titulu. Načtěte stránku znovu a zkuste to znovu.",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "Tato požadovaná položka patří k jinému titulu. Načtěte stránku znovu a zkuste to znovu.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "Tento profil kvality nelze odebrat, protože ho knihovna přidává vedle svého hlavního profilu kvality nebo pro něj titul uchovává soubory.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUALITY_PROFILE_UNSUPPORTED":
    "Toto vyhledávání nemůže zvolit profil kvality. Použijte místo toho interaktivní vyhledávání.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "Šablona přejmenování umisťuje {quality_profile} nebo volitelnou skupinu, která ho obsahuje, hned za tečku. Vložte před něj místo toho mezeru nebo pomlčku.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "Tato knihovna přidává profily kvality, takže její šablona přejmenování musí obsahovat {quality_profile}. Přidejte token do šablony a pak znovu uložte.",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "Tyto soubory patří k různým profilům kvality titulu, takže mezi nimi nelze zvolit jeden primární soubor.",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "Sloučení by přeneslo soubory uložené pro profil kvality, který knihovna cílového titulu nepřidává. Nejprve tento profil kvality přidejte do cílové knihovny.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "Jiný soubor na disku už má název, který by tento soubor u tohoto profilu kvality dostal.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "Soubor se během přesunu změnil, takže nebylo nic přesunuto. Zkuste to znovu.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "Tento titul tento profil kvality nemá, nebo je pro tento titul vypnutý.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "Přejmenování souboru selhalo. Soubor zůstal beze změny.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "Pro soubor u tohoto profilu kvality nelze naplánovat název. Zkontrolujte šablonu přejmenování knihovny.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "Soubor už patří k tomuto profilu kvality.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "Tento profil kvality ukládá soubory do jiné kořenové složky a přesun souborů tam zatím není podporován.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "Tento soubor sdílí propojený film jiného titulu, takže ho nelze přesunout do jiného profilu kvality.",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "Tato knihovna už tento profil kvality přidává.",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "Tento profil kvality nebyl nalezen. Obnovte stránku a zkuste to znovu.",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND": "Knihovnu nelze najít.",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "Hlavní profil kvality zde nelze změnit.",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "Náhradní soubor patří k jinému profilu kvality než soubor, který by nahradil.",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "To už je hlavní profil kvality knihovny. Zvolte jiný.",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "Soubory všech profilů kvality jsou ve složce titulu, takže šablona přejmenování musí obsahovat {quality_profile}, aby měly vlastní názvy. Přidejte token do šablony a zkuste to znovu.",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "Ukládání souborů profilu kvality do jiné kořenové složky zatím není k dispozici.",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND": "Titul nebyl nalezen.",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "Knihovna titulu tento profil kvality nepřidává.",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "Titul místo tohoto profilu kvality používá jiný.",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "Najednou je vybráno příliš mnoho titulů. Vyberte méně titulů a zkuste to znovu.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "Tento profil kvality není přidán do knihovny tohoto titulu. Obnovte stránku a zkuste to znovu.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE":
    "Tento profil kvality už neexistuje.",
  "qualityProfiles.addedFallback": "Doplňkový profil kvality",
  "qualityProfiles.mainFallback": "Hlavní profil kvality",
  "qualityProfiles.wanted": "Požadováno",
  "qualityProfiles.noFileYet": "Zatím žádný soubor.",
  "qualityProfiles.moveAction": "Přesunout do jiného profilu kvality",
  "qualityProfiles.import.asDownloaded": "Podle stažení",
  "qualityProfiles.import.fileLabel": "Profil kvality pro {{file}}",
  "qualityProfiles.library.addLabel": "Přidat profil kvality",
  "qualityProfiles.library.empty":
    "Žádné doplňkové profily kvality. Tituly uchovávají soubory jen pro hlavní profil kvality.",
  "qualityProfiles.library.heading": "Doplňkové profily kvality",
  "qualityProfiles.library.help":
    "Tituly v této knihovně uchovávají také soubor pro každý zde přidaný profil kvality, vedle hlavního ve složce titulu. Šablona přejmenování musí obsahovat {quality_profile}.",
  "qualityProfiles.library.loadFailed":
    "Doplňkové profily kvality se nepodařilo načíst.",
  "qualityProfiles.library.profileLabel": "Profil kvality",
  "qualityProfiles.library.remove": "Odebrat {{name}}",
  "qualityProfiles.library.removeDescription":
    "Tituly přestanou hledat {{name}}. Jeho požadované položky a čekající vydání se zruší a stahování, které pro něj ještě probíhá, počká na ruční import. Soubory, které už pro něj jsou uložené, zůstanou na disku; nic se nesmaže. Pokud ho později přidáte znovu, tyto soubory se k němu znovu nepřiřadí.",
  "qualityProfiles.library.removeTitle": "Odebrat tento profil kvality?",
  "qualityProfiles.library.saveFailed":
    "Doplňkové profily kvality se nepodařilo uložit.",
  "qualityProfiles.merge.blockedHeading":
    "Tyto soubory patří k profilu kvality, který knihovna cílového titulu nepřidává:",
  "qualityProfiles.merge.planItemBlocked":
    "Patří k profilu kvality, který knihovna cílového titulu nepřidává.",
  "qualityProfiles.merge.unnamedFile": "Soubor bez názvu",
  "qualityProfiles.move.arrivedAsAdditional":
    "Tento profil kvality už měl primární soubor, takže tento soubor je uložen jako doplňkový.",
  "qualityProfiles.move.confirm": "Přesunout",
  "qualityProfiles.move.description":
    "Zvolte, ke kterému profilu kvality soubor {{file}} patří. Soubor se podle toho přejmenuje.",
  "qualityProfiles.move.destination": "Profil kvality",
  "qualityProfiles.move.done": "Soubor {{file}} nyní patří k profilu {{name}}.",
  "qualityProfiles.move.failed": "Soubor se nepodařilo přesunout.",
  "qualityProfiles.move.leftPrimary": "{{name}} teď nemá primární soubor.",
  "qualityProfiles.move.nothingDeleted":
    "Nic se nesmaže. Změní se jen profil kvality a název tohoto souboru.",
  "qualityProfiles.move.title": "Přesunout do jiného profilu kvality",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "Tento titul nemá profil kvality {{name}}, nebo je pro tento titul vypnutý.",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "Tento titul nemá profil kvality {{name}}, nebo je pro tento titul vypnutý.",
  "qualityProfiles.search.label": "Profil kvality pro hledání",
  "qualityProfiles.title.heading": "Profily kvality",
  "qualityProfiles.title.help":
    "Zvolte, pro které přidané profily kvality tento titul uchovává soubory. Hlavní profil kvality platí vždy.",
  "qualityProfiles.title.keepFiles": "Uchovávat soubory pro {{name}}",
  "qualityProfiles.title.offConfirm": "Přestat uchovávat",
  "qualityProfiles.title.offDescription":
    "Tento titul přestane hledat {{name}}. Jeho požadované položky a čekající vydání pro tento titul se zruší a stahování, které pro něj ještě probíhá, počká na ruční import. Soubory, které už pro něj jsou uložené, zůstanou na disku; nic se nesmaže.",
  "qualityProfiles.title.offTitle": "Přestat uchovávat soubory pro {{name}}?",
  "qualityProfiles.title.ownChoice": "Nastaveno pro tento titul",
  "qualityProfiles.title.saveFailed":
    "Volbu profilu kvality se nepodařilo uložit.",
  "qualityProfiles.title.useLibrary": "Použít nastavení knihovny",
  "rename.blocked.qualityProfileNamesUnavailable":
    "Názvy profilů kvality tohoto titulu nelze načíst, takže jeho soubory si ponechají současné názvy.",
  "settings.renameFunctionQualityProfileTitle": "Profil kvality",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile} je název přidaného profilu kvality, ke kterému soubor patří, a u hlavního je prázdný, takže skupina z názvů hlavních souborů vypadne. Knihovny s doplňkovými profily kvality tento token potřebují.",
  "settings.renameTokenQualityProfile":
    "Profil kvality (jen doplňkové profily)",
  "wanted.decision.heldForOtherProfile": "Drženo pro jiný profil kvality",
  "notifications.title": "Oznámení",
  "notifications.titleWithCount": "Oznámení ({{count}})",
  "notifications.empty": "Zatím tu nic není",
  "notifications.emptyHint":
    "Zavřené zprávy a úlohy přesunuté na pozadí se zobrazí zde.",
  "notifications.background": "Běží na pozadí",
  "notifications.recent": "Nedávné",
  "notifications.clearAll": "Vymazat vše",
  "transcoding.title": "Překódování",
  "transcoding.unavailable":
    "Překódování je dostupné, když jsou zapnuté experimentální funkce.",
  "transcoding.disabledByEnvironment":
    "Hostitel tohoto serveru vypnul překódování pomocí {{variable}}. Ve Scryeru jej nelze zapnout.",
  "transcoding.refusal.disabledByEnvironment":
    "Překódování na tomto serveru vypnul jeho hostitel.",
  "transcoding.tab.settings": "Nastavení",
  "transcoding.tab.profiles": "Profily",
  "transcoding.managedFfmpeg.title": "ffmpeg Scryeru",
  "transcoding.managedFfmpeg.help":
    "Scryer si může stáhnout vlastní build ffmpeg a spouštět překódování na tomto počítači. Instalují se jen podepsaná vydání ffmpeg od Scryeru a každé se před použitím ověří.",
  "transcoding.managedFfmpeg.unavailable":
    "Pro tuto platformu žádný build ffmpeg Scryeru neexistuje.",
  "transcoding.managedFfmpeg.notInstalled": "Nenainstalováno.",
  "transcoding.managedFfmpeg.installed": "Nainstalováno: {{version}}",
  "transcoding.managedFfmpeg.updateAvailable":
    "Je k dispozici verze {{version}}.",
  "transcoding.managedFfmpeg.upToDate": "Aktuální.",
  "transcoding.managedFfmpeg.lastChecked": "Naposledy zkontrolováno: {{time}}.",
  "transcoding.managedFfmpeg.check": "Zkontrolovat aktualizace",
  "transcoding.managedFfmpeg.install": "Nainstalovat ffmpeg {{version}}",
  "transcoding.managedFfmpeg.update": "Aktualizovat na {{version}}",
  "transcoding.managedFfmpeg.installStarted":
    "ffmpeg Scryeru se instaluje na pozadí.",
  "transcoding.managedFfmpeg.updateStarted":
    "ffmpeg Scryeru se aktualizuje na pozadí.",
  "transcoding.managedFfmpeg.phase.verifying": "Ověřuje se vydání {{version}}…",
  "transcoding.managedFfmpeg.phase.downloading":
    "Stahuje se {{version}}: {{downloaded}} z {{total}}",
  "transcoding.managedFfmpeg.phase.unpacking": "Rozbaluje se {{version}}…",
  "transcoding.managedFfmpeg.lingering":
    "ffmpeg, který Scryer zastavil ({{time}}), dosud neskončil. Dokud neskončí, na ffmpeg Scryeru neběží žádná jiná úloha.",
  "transcoding.managedFfmpeg.lingeringPid":
    "ffmpeg, který Scryer zastavil ({{time}}, proces {{pid}}), dosud neskončil. Dokud neskončí, na ffmpeg Scryeru neběží žádná jiná úloha.",
  "transcoding.managedFfmpeg.lastFailure":
    "Poslední pokus selhal ({{time}}): {{reason}}",
  "transcoding.managedFfmpeg.autoUpdate": "Aktualizovat automaticky",
  "transcoding.managedFfmpeg.autoUpdateHelp":
    "Instalovat novější vydání ffmpeg Scryeru, jakmile vyjdou. Nainstalovaný build se používá, dokud se nový neověří.",
  "transcoding.managedFfmpeg.enabled": "Překódovat na tomto počítači",
  "transcoding.managedFfmpeg.enabledHelp":
    "Ffmpeg Scryeru bude přebírat úlohy překódování na tomto počítači. Ve výchozím stavu vypnuto.",
  "transcoding.managedFfmpeg.enabledHelpNotInstalled":
    "Ffmpeg Scryeru bude přebírat úlohy překódování na tomto počítači, jakmile bude nainstalován. Instalace tuto volbu nezapne.",
  "transcoding.refusal.managedFfmpegHostTooSmall":
    "Tento počítač je malý hostitel, a proto překódovává jen na vzdálených workerech a SSH hostitelích.",
  "transcoding.refusal.managedFfmpegNotInstalled":
    "ffmpeg Scryeru není nainstalován.",
  "transcoding.refusal.managedFfmpegPlatformUnsupported":
    "Pro tuto platformu žádný build ffmpeg Scryeru neexistuje.",
  "transcoding.refusal.managedFfmpegInstallInProgress":
    "Instalace nebo aktualizace ffmpeg Scryeru už probíhá.",
  "transcoding.refusal.managedFfmpegAlreadyInstalled":
    "ffmpeg Scryeru je už nainstalován. Změníte ho aktualizací.",
  "transcoding.refusal.managedFfmpegNoUpdate":
    "Není známo žádné novější vydání ffmpeg Scryeru.",
  "transcoding.refusal.managedFfmpegReleaseUnreachable":
    "Vydání ffmpeg se nepodařilo stáhnout. Zkuste to později.",
  "transcoding.refusal.managedFfmpegSignatureInvalid":
    "Podpis vydání ffmpeg se nepodařilo ověřit, a tak se nic nenainstalovalo.",
  "transcoding.refusal.managedFfmpegManifestInvalid":
    "Scryer neumí přečíst manifest vydání ffmpeg, a tak se nic nenainstalovalo.",
  "transcoding.refusal.managedFfmpegArchiveMismatch":
    "Stažený archiv ffmpeg neodpovídá svému vydání, a tak se nic nenainstalovalo.",
  "transcoding.refusal.managedFfmpegArchiveUnsafe":
    "Archiv ffmpeg obsahuje nebezpečnou položku, a tak se nic nenainstalovalo.",
  "transcoding.refusal.managedFfmpegBinaryMismatch":
    "ffmpeg v archivu neodpovídá svému vydání, a tak se nic nenainstalovalo.",
  "transcoding.refusal.managedFfmpegWriteFailed":
    "ffmpeg Scryeru se na tomto počítači nepodařilo uložit.",
  "transcoding.refusal.managedFfmpegVerificationNotCompiled":
    "Tento build Scryeru neumí ověřit vydání ffmpeg, a proto žádné neinstaluje.",
  "transcoding.managedFfmpeg.binaryMissing":
    "Binární soubor tohoto vydání chybí. Nainstalujte ho znovu, aby šlo ffmpeg Scryeru znovu používat.",
  "transcoding.managedFfmpeg.reinstall": "Znovu nainstalovat {{version}}",
  "transcoding.refusal.managedFfmpegGlibcTooOld":
    "Toto sestavení ffmpeg Scryeru vyžaduje glibc {{required}} nebo novější, ale tento počítač má glibc {{host}}, takže nebylo nic nainstalováno.",
  "transcoding.refusal.managedFfmpegNewBinaryDidNotRun":
    "ffmpeg Scryeru {{version}} byl stažen, ale nespustil se, proto nebyl nainstalován.",
  "transcoding.refusal.managedFfmpegNewBinaryDidNotRunKept":
    "ffmpeg Scryeru {{version}} byl stažen, ale nespustil se, proto nebyl použit. Dál se používá {{kept}}.",
  "transcoding.refusal.managedFfmpegNewBinaryTooOld":
    "ffmpeg Scryeru {{version}} byl stažen, ale hlásí starší verzi, než Scryer potřebuje, proto nebyl nainstalován.",
  "transcoding.refusal.managedFfmpegNewBinaryTooOldKept":
    "ffmpeg Scryeru {{version}} byl stažen, ale hlásí starší verzi, než Scryer potřebuje, proto nebyl použit. Dál se používá {{kept}}.",
  "transcoding.refusal.localFfmpegStopTimedOut":
    "ffmpeg Scryeru dostal pokyn k ukončení a dosud neskončil, proto tento běh skončil bez něj. Dokud neskončí, na ffmpeg Scryeru neběží žádná jiná úloha.",
  "transcoding.refusal.managedFfmpegInstallFailed":
    "ffmpeg Scryeru se nepodařilo nainstalovat. Podrobnosti jsou v protokolu serveru.",
  "transcoding.settings.addWindow": "Přidat okno",
  "transcoding.settings.allowedAlways": "Překódování nyní může běžet.",
  "transcoding.settings.allowedUntil":
    "Překódování nyní může běžet, až do {{time}}.",
  "transcoding.settings.blockedOutsideWindow":
    "Překódování je nyní mimo svůj rozvrh.",
  "transcoding.settings.blockedPaused": "Překódování je pozastaveno.",
  "transcoding.settings.blockedUntil":
    "Překódování je mimo svůj rozvrh až do {{time}}.",
  "transcoding.settings.noWindows":
    "Žádná okna: překódování může běžet kdykoli.",
  "transcoding.settings.paused": "Pozastavit překódování",
  "transcoding.settings.pausedHelp":
    "Běžící kódování se pozastaví a čekající počkají, dokud tuto volbu nevypnete.",
  "transcoding.settings.removeWindow": "Odebrat okno",
  "transcoding.settings.saved": "Nastavení překódování bylo uloženo.",
  "transcoding.settings.schedule": "Rozvrh",
  "transcoding.settings.scheduleHelp":
    "Překódování běží jen v těchto oknech, v místním čase této instance.",
  "transcoding.settings.windowEnd": "Konec",
  "transcoding.settings.windowHelp":
    "Okno, jehož konec není po začátku, pokračuje přes půlnoc; stejný začátek a konec znamená celý den.",
  "transcoding.settings.windowStart": "Začátek",
  "transcoding.profile.audio": "Zvuk",
  "transcoding.profile.audioCopied": "Zvuk se zkopíruje beze změny.",
  "transcoding.profile.deleteHelp":
    "Profil překódování bude smazán. Tuto akci nelze vrátit.",
  "transcoding.profile.deleteTitle": "Smazat {{name}}?",
  "transcoding.profile.empty": "Zatím žádné profily překódování.",
  "transcoding.profile.new": "Nový profil",
  "transcoding.profile.saved": "Profil překódování byl uložen.",
  "transcoding.profile.video": "Video",
  "transcoding.profile.videoCopied": "Video se zkopíruje beze změny.",
  "transcoding.profile.title": "Profily překódování",
  "transcoding.profile.editTitle": "Upravit profil překódování",
  "transcoding.profile.usedBy": "Používá",
  "transcoding.profile.rules": "Pravidla:",
  "transcoding.profile.notUsed": "Nepoužito",
  "transcoding.profile.copiedUnchanged": "Zkopírováno beze změny",
  "transcoding.profile.customArguments": "Vlastní argumenty",
  "transcoding.profile.qualityValue": "Kvalita {{value}}",
  "transcoding.profile.nothingEncoded":
    "Video i zvuk jsou vypnuté, takže tento profil by nic nezměnil. Chcete-li disk zkopírovat beze změny, zvolte Remux.",
  "transcoding.profile.kind.ENCODE": "Kódovat",
  "transcoding.profile.kind.REMUX": "Remux",
  "transcoding.profile.kindHelp.ENCODE":
    "Znovu zakódovat video, zvuk nebo obojí.",
  "transcoding.profile.kindHelp.REMUX":
    "Zkopírovat disk Blu-ray do jednoho souboru MKV. Nic se znovu nekóduje a ostatní soubory zůstanou beze změny.",
  "transcoding.profile.videoOffHelp": "Vypnuto zkopíruje video beze změny.",
  "transcoding.profile.audioOffHelp":
    "Vypnuto zkopíruje každou zvukovou stopu beze změny.",
  "transcoding.profile.appliesTo": "Platí pro",
  "transcoding.profile.blurayDiscs": "Disky Blu-ray",
  "transcoding.profile.remuxDiscs": "Zkopírováno do jednoho MKV",
  "transcoding.profile.otherFiles": "Každý jiný soubor",
  "transcoding.profile.otherFilesLeft": "Zůstane, jak je",
  "transcoding.profile.discFirst": "Nejprve",
  "transcoding.profile.discFirstValue":
    "Hlavní titul se zkopíruje do jednoho MKV",
  "transcoding.profile.discThen": "Poté",
  "transcoding.profile.discThenEncode": "Zakódováno podle nastavení výše",
  "transcoding.profile.discThenRemux":
    "Ponecháno, jak bylo zkopírováno, v původním kodeku",
  "transcoding.profile.discAlwaysKept": "Vždy zachováno",
  "transcoding.profile.discAlwaysKeptValue": "Dolby Vision, TrueHD a DTS-HD",
  "transcoding.profile.discLpcm": "Zvuk LPCM",
  "transcoding.profile.discLpcmValue": "Uloženo jako FLAC",
  "transcoding.field.output": "Výstup",
  "transcoding.hardware.setByArguments": "Určeno argumenty videa",
  "transcoding.help.hardware":
    "Upřednostnit GPU kóduje na GPU, a na CPU, když žádné GPU úlohu nepřevezme. Vyžadovat GPU kóduje jen na GPU.",
  "transcoding.expert.videoArguments": "Argumenty videa",
  "transcoding.expert.audioArguments": "Argumenty zvuku",
  "transcoding.expert.commandLine": "Příkazový řádek",
  "transcoding.expert.test": "Otestovat",
  "transcoding.expert.testMachine": "Otestovat na",
  "transcoding.expert.scryerFfmpeg": "ffmpeg Scryeru",
  "transcoding.expert.noTestMachine":
    "Není na čem testovat. Zapněte ffmpeg Scryeru, přidejte SSH hostitele nebo připojte worker.",
  "transcoding.expert.testPassed":
    "Úspěch na {{machine}}: snímků {{frames}}, za {{seconds}} s",
  "transcoding.expert.testFailed": "Selhalo na {{machine}}",
  "transcoding.qualityProfile.help":
    "Převádět soubory získané tímto profilem kvality pomocí profilu překódování.",
  "transcoding.qualityProfile.noProfiles":
    "Zatím žádné profily překódování. Vytvořte je v části Automatizace, Překódování.",
  "transcoding.qualityProfile.noTranscode": "Nepřekódovávat",
  "transcoding.qualityProfile.original": "Původní soubor",
  "transcoding.original.placeholder": "Zvolte ponechat nebo smazat",
  "transcoding.qualityProfile.profile": "Profil překódování",
  "transcoding.qualityProfile.saved": "Volba překódování byla uložena.",
  "transcoding.original.KEEP": "Ponechat původní",
  "transcoding.original.DELETE": "Smazat původní",
  "transcoding.originalHelp.KEEP":
    "Původní soubor zůstane zachován i poté, co je jeho kódovaná verze v knihovně.",
  "transcoding.originalHelp.DELETE":
    "Jakmile je kódovaná verze ověřena a v knihovně, původní soubor se odstraní, do koše, je-li zapnutý. U disku se natrvalo smaže celé stahování včetně bonusů, je-li u jeho klienta pro stahování zapnuto „Odebrat dokončené“. Torrent nejprve dokončí seedování.",
  "transcoding.mediaInfo.sectionSource": "Zakódováno z",
  "transcoding.mediaInfo.kind": "Vytvořeno",
  "transcoding.mediaInfo.kind.TRANSCODE": "Překódování ve Scryeru",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE": "Kódování mimo Scryer",
  "transcoding.queue.action": "Překódovat",
  "transcoding.queue.title": "Překódovat tento soubor",
  "transcoding.queue.description":
    "Scryer zakóduje tento soubor zvoleným profilem a originál ponechá vedle něj, pokud nezvolíte jeho nahrazení.",
  "transcoding.queue.pickProfile": "Vyberte profil",
  "transcoding.queue.replace": "Nahradit originál",
  "transcoding.queue.replaceHelp":
    "Originál bude odstraněn, jakmile bude zakódovaný soubor v knihovně, podle nastavení koše.",
  "transcoding.queue.queued": "Zařazeno k překódování.",
  "transcoding.queue.failed": "Překódování se nepodařilo zařadit.",
  "transcoding.mediaInfo.originalReplaced": "Originál nahrazen",
  "transcoding.mediaInfo.originalReplacedHelp":
    "Soubor, ze kterého bylo toto kódování vytvořeno, byl mezitím vylepšen, nahrazen nebo smazán.",
  "transcoding.mediaInfo.sourceFile": "Zdrojový soubor",
  "transcoding.mediaInfo.quality": "Kvalita",
  "transcoding.record.button": "Informace o překódování",
  "transcoding.record.title": "Informace o překódování",
  "transcoding.record.description": "S čím Scryer tento soubor vytvořil.",
  "transcoding.record.none":
    "Pro tento soubor není uložen žádný záznam o překódování.",
  "transcoding.record.sectionProfile": "Nastavení profilu",
  "transcoding.record.sectionChoices": "Automatické volby",
  "transcoding.record.sectionInput": "Vstup kodéru",
  "transcoding.record.sectionTool": "Překódovač",
  "transcoding.record.profile": "Profil",
  "transcoding.record.runsOn": "Běží na",
  "transcoding.record.revision": "Revize",
  "transcoding.record.videoEncoder": "Kodér videa",
  "transcoding.record.rate": "Řízení datového toku",
  "transcoding.record.rate.CRF": "CRF {{value}}",
  "transcoding.record.rate.CQ": "CQ {{value}}",
  "transcoding.record.rate.QUALITY": "Kvalita {{value}}",
  "transcoding.record.rate.BITRATE": "{{value}} kb/s",
  "transcoding.record.preset": "Předvolba rychlosti",
  "transcoding.record.presetSource.PROFILE": "{{preset}}, nastaveno profilem",
  "transcoding.record.presetSource.EFFORT_DEFAULT":
    "{{preset}}, výchozí hodnota kodéru pro zvolené úsilí",
  "transcoding.record.hdr.SDR": "Není HDR",
  "transcoding.record.hdr.KEPT": "HDR zachováno",
  "transcoding.record.hdr.KEPT_WITHOUT_METADATA":
    "HDR zachováno, bez metadat masteringu",
  "transcoding.record.bitDepth.SOURCE": "Stejná jako zdroj",
  "transcoding.record.sourceBitDepth": "Bitová hloubka zdroje",
  "transcoding.record.bits": "{{count}} bitů",
  "transcoding.record.bits.one": "{{count}} bit",
  "transcoding.record.bits.few": "{{count}} bity",
  "transcoding.record.bits.many": "{{count}} bitu",
  "transcoding.record.bits.other": "{{count}} bitů",
  "transcoding.record.notices": "Nepřeneseno",
  "transcoding.record.contentType": "Typ obsahu",
  "transcoding.record.contentType.ANIME": "Anime",
  "transcoding.record.contentType.ANIMATION": "Animace",
  "transcoding.record.contentType.ACTION": "Akční",
  "transcoding.record.contentType.STANDARD": "Standardní",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_FACET_ANIME":
    "V části Anime",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_EXTERNAL_ID":
    "Má ID z katalogu anime",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_TAG":
    "Označeno jako anime",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIME":
    "Žánr: anime",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIMATION":
    "Žánr: animace",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ACTION":
    "Žánr: akční",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_NO_SIGNAL":
    "Nic neukazuje na jiný typ",
  "transcoding.record.tuning": "Nastavení pro typ obsahu",
  "transcoding.record.tuningChange":
    "{{setting}} nastaveno na {{after}} (tabulka {{version}})",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_EXPERT_PROFILE":
    "Žádné: nastavení profilu Expert se použijí beze změny",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_ENCODER":
    "Žádné: pro tento kodér se podle typu obsahu nic nevolí",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_CONTENT":
    "Typ obsahu rozpoznán; žádné nastavení se pro něj nemění",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_BY_CONTENT_OFF":
    "Žádné: profil nevolí nastavení podle typu obsahu",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NO_VIDEO_ENCODE":
    "Žádné: video se kopíruje",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_CONTENT_UNKNOWN":
    "Žádné: typ obsahu titulu není znám",
  "transcoding.record.tuningSkipped": "{{setting}} vynecháno: {{reason}}",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_NOT_SCRYER_FFMPEG":
    "ffmpeg vykonavatele není sestavení od Scryeru",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_FIELD_NOT_READ":
    "vykonavatel toto nastavení nečte",
  "transcoding.record.tuningSetting.x265Tune": "Ladění (tune) x265",
  "transcoding.record.tuningSetting.svtAv1VarianceBoostStrength":
    "Síla variance boost SVT-AV1",
  "transcoding.record.argumentsCutByWorker":
    "Worker tento příkaz zkrátil, aby se vešel do limitu hlášení.",
  "transcoding.record.argumentsCutByScryer":
    "Scryer spustil celý příkaz; tento záznam jej uchovává zkrácený, aby se vešel do svého limitu.",
  "transcoding.record.origin.RUN_BY_SCRYER": "Jak je Scryer spustil",
  "transcoding.record.origin.AWAITING_REPORT":
    "Worker zatím neohlásil argumenty, se kterými běžel",
  "transcoding.record.notReportedYet": "Zatím neohlášeno",
  "transcoding.record.origin.NOT_REPORTED":
    "Worker pro tento běh neohlásil žádné argumenty",
  "transcoding.record.notReported": "Neohlášeno",
  "transcoding.record.origin.REPORTED_BY_WORKER": "Jak je spustil worker",
  "transcoding.record.commandLine": "Příkazový řádek",
  "transcoding.record.noArguments": "Zatím nejsou zaznamenány žádné argumenty.",
  "transcoding.record.refused":
    "Scryer nedokázal sestavit argumenty ({{code}}).",
  "transcoding.record.executor": "Spuštěno na",
  "transcoding.record.executor.SCRYER_FFMPEG": "ffmpeg Scryeru",
  "transcoding.record.executor.SSH_HOST": "SSH hostitel",
  "transcoding.record.executor.REMOTE_WORKER": "Vzdálený worker",
  "transcoding.record.encoderLibrary": "Knihovna kodéru",
  "transcoding.record.ffmpegVersion": "Verze ffmpeg",
  "transcoding.record.ffmpegRelease": "Vydání ffmpeg",
  "transcoding.record.distribution": "Sestavení ffmpeg",
  "transcoding.record.distribution.SCRYER_MANAGED":
    "scryer-ffmpeg spravovaný Scryerem",
  "transcoding.record.distribution.SCRYER_FORK": "scryer-ffmpeg",
  "transcoding.record.forkReleaseTag": "Vydání scryer-ffmpeg",
  "transcoding.record.forkLevel": "Úroveň forku",
  "transcoding.field.audioAction": "Zvukové stopy",
  "transcoding.field.bitDepth": "Bitová hloubka",
  "transcoding.field.bitratePerChannel": "Datový tok na kanál",
  "transcoding.field.channels": "Kanály",
  "transcoding.field.effort": "Úsilí",
  "transcoding.field.encoder": "Kodér",
  "transcoding.field.format": "Formát",
  "transcoding.field.hardware": "Hardware",
  "transcoding.field.byContent": "Volit nastavení kodéru podle typu obsahu",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "Jazyky",
  "transcoding.field.level": "Úroveň",
  "transcoding.field.lossless": "Bezeztrátový zvuk",
  "transcoding.field.quality": "Kvalita",
  "transcoding.field.qualityScale": "Kvalita (1 až 10)",
  "transcoding.field.rav1e": "Nastavení rav1e",
  "transcoding.field.resolution": "Rozlišení",
  "transcoding.help.effort":
    "Větší úsilí vytvoří menší soubor při stejné kvalitě, ale trvá déle.",
  "transcoding.help.byContent":
    "Scryer rozliší anime a animaci od hraného obsahu a přidá ladění kodéru určené pro takový obraz. Kvalita, datový tok a rychlost zůstávají podle nastavení.",
  "transcoding.help.qualityScale": "10 je nejvyšší kvalita a největší soubor.",
  "transcoding.help.resolution":
    "Volba Stejné jako zdroj zachová původní velikost obrazu.",
  "transcoding.help.simpleVideo":
    "Na úrovni Jednoduchá se HDR řeší automaticky a Scryer zvolí bitovou hloubku a úsilí.",
  "transcoding.encoder.REMOTE_WORKER": "Vzdálený worker",
  "transcoding.encoder.IN_SCRYER": "Ve Scryeru",
  "transcoding.encoderHelp.REMOTE_WORKER":
    "Worker spuštěný na jiném počítači kóduje pomocí ffmpeg a využívá hardwarové kodéry, pokud je má.",
  "transcoding.encoderHelp.IN_SCRYER":
    "Scryer kóduje AV1 sám, na počítači, na kterém běží.",
  "transcoding.level.SIMPLE": "Jednoduchá",
  "transcoding.level.INTERMEDIATE": "Pokročilá",
  "transcoding.level.EXPERT": "Expertní",
  "transcoding.levelHelp.SIMPLE":
    "Vyberte předvolbu kvality; zbytek zvolí Scryer.",
  "transcoding.levelHelp.INTERMEDIATE":
    "Nastavte kvalitu od 1 do 10 a zvolte HDR, bitovou hloubku a úsilí.",
  "transcoding.levelHelp.EXPERT": "Argumenty ffmpeg napište sami.",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.resolution.SAME_AS_SOURCE": "Stejné jako zdroj",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "Vysoká kvalita",
  "transcoding.qualityPreset.BALANCED": "Vyvážená",
  "transcoding.qualityPreset.SMALL_FILE": "Menší soubor",
  "transcoding.hdr.AUTOMATIC": "Automaticky",
  "transcoding.hdr.TO_SDR": "Převést na SDR",
  "transcoding.hdr.KEEP": "Ponechat HDR",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION":
    "Ponechat HDR, odebrat Dolby Vision",
  "transcoding.bitDepth.TEN": "10bitová",
  "transcoding.bitDepth.EIGHT": "8bitová",
  "transcoding.bitDepth.SAME_AS_SOURCE": "Stejná jako zdroj",
  "transcoding.effort.SLOW": "Pomalé (menší soubor)",
  "transcoding.effort.NORMAL": "Normální",
  "transcoding.effort.FAST": "Rychlé (větší soubor)",
  "transcoding.hardware.PREFER_GPU": "Upřednostnit GPU",
  "transcoding.hardware.GPU_ONLY": "Vyžadovat GPU",
  "transcoding.hardware.CPU_ONLY": "Pouze CPU",
  "transcoding.help.audioAction.CONVERT_EVERY_TRACK":
    "Zvukové stopy se kódují do formátu {{format}}.",
  "transcoding.help.audioAction.ADD_STEREO_TRACK":
    "Původní zvukové stopy zůstanou zachovány a přidá se stereo stopa ve formátu {{format}}.",
  "transcoding.expert.argumentsBlank":
    "Tato část je zapnutá, ale nemá žádné argumenty. Zadejte argumenty ffmpeg, nebo ji vypněte.",
  "transcoding.profile.confirmDiscardTitle": "Zahodit změny tohoto profilu?",
  "transcoding.profile.confirmDiscardDescription":
    "Vaše neuložené změny tohoto profilu budou ztraceny.",
  "transcoding.gpu.dolbyVisionRefusedAutomatic":
    "Kodéry GPU neumějí zapsat Dolby Vision, takže s volbou Vyžadovat GPU se mediální soubor s Dolby Vision odmítne.",
  "transcoding.gpu.byContentOnCpu":
    "Platí jen tehdy, když kódování běží na CPU, se SVT-AV1 nebo x265.",
  "transcoding.gpu.eightBitOnCpu":
    "8bitový výstup vytváří jen kódování na CPU, takže zdroj s hloubkou větší než 8 bitů se kóduje na CPU.",
  "transcoding.gpu.eightBitRefused":
    "8bitový výstup vytváří jen kódování na CPU, takže s volbou Vyžadovat GPU se zdroj s hloubkou větší než 8 bitů odmítne.",
  "transcoding.gpu.dolbyVisionOnCpu":
    "Kodéry GPU neumějí zapsat Dolby Vision, takže mediální soubor s Dolby Vision se kóduje na CPU.",
  "transcoding.gpu.dolbyVisionRefused":
    "Kodéry GPU neumějí zapsat Dolby Vision, takže s volbou Vyžadovat GPU se mediální soubor s Dolby Vision odmítne. Volba Ponechat HDR, odebrat Dolby Vision ho zakóduje na GPU.",
  "transcoding.gpu.effortNvencOnly":
    "Na GPU používají úsilí jen kodéry NVIDIA.",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "Převést každou stopu",
  "transcoding.audioAction.ADD_STEREO_TRACK": "Přidat stereo stopu",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "Stereo",
  "transcoding.audioChannels.SAME_AS_SOURCE": "Stejné jako zdroj",
  "transcoding.audioChannels.SURROUND_51": "Prostorový 5.1",
  "transcoding.lossless.KEEP": "Ponechat bezeztrátové stopy",
  "transcoding.lossless.CONVERT": "Převést bezeztrátové stopy",
  "transcoding.audioLanguages.ALL": "Všechny jazyky",
  "transcoding.audioLanguages.ORIGINAL_AND_USER":
    "Původní a preferované jazyky",
  "transcoding.rav1eTune.PSNR": "PSNR",
  "transcoding.rav1eTune.PSYCHOVISUAL": "Psychovizuální",
  "transcoding.expert.filmGrain": "Filmové zrno",
  "transcoding.expert.tune": "Ladění",
  "transcoding.expert.speed": "Rychlost",
  "transcoding.expert.quantizer": "Kvantizér",
  "transcoding.expert.tiles": "Dlaždice",
  "transcoding.expert.minKeyframeInterval":
    "Minimální interval klíčových snímků",
  "transcoding.expert.maxKeyframeInterval":
    "Maximální interval klíčových snímků",
  "transcoding.expert.lowLatency": "Nízká latence",
  "transcoding.refusal.audioBitrateNotOffered":
    "Tento datový tok zvuku není k dispozici.",
  "transcoding.refusal.expertSettingsForOtherEncoder":
    "Tato expertní nastavení patří k jinému kodéru.",
  "transcoding.refusal.expertValueInvalid": "{{field}} má nepovolenou hodnotu.",
  "transcoding.refusal.formatNotOffered":
    "Tento formát není pro tento kodér k dispozici.",
  "transcoding.refusal.hardwareNotOffered":
    "Tato volba hardwaru není pro tento kodér k dispozici.",
  "transcoding.refusal.nameRequired": "Zadejte název.",
  "transcoding.refusal.nameTooLong": "Název je příliš dlouhý.",
  "transcoding.refusal.profileInUse":
    "Tento profil překódování používá profil kvality. Nejprve tuto volbu zrušte.",
  "transcoding.refusal.profileNameTaken":
    "Profil překódování s tímto názvem již existuje.",
  "transcoding.refusal.profileNotFound":
    "Tento profil překódování již neexistuje.",
  "transcoding.refusal.qualityOutOfRange": "Kvalita musí být od 1 do 10.",
  "transcoding.refusal.qualityProfileNotFound":
    "Tento profil kvality již neexistuje.",
  "transcoding.refusal.qualityProfileNotSaved":
    "Před výběrem profilu překódování tento profil kvality uložte.",
  "transcoding.refusal.bufferWithoutRateCap":
    "Vyrovnávací paměť toku vyžaduje maximální datový tok.",
  "transcoding.refusal.rateCapNotHonoured":
    "Kodér tento maximální datový tok nedokáže dodržet. x265, libaom-av1 a NVENC jej dodrží s vyrovnávací pamětí, SVT-AV1 jen bez ní.",
  "transcoding.refusal.encoderNotAvailableOnHost":
    "Tento počítač je na překódování příliš malý. Zvolte kodér, který běží na jiném počítači.",
  "transcoding.refusal.originalNotChosen":
    "Zvolte, zda se původní soubor ponechá, nebo smaže.",
  "transcoding.refusal.settingNotAtLevel":
    "{{field}} na této úrovni není k dispozici.",
  "transcoding.refusal.settingNotCarriedOut":
    "{{field}} zatím žádný převod neumí provést. Zvolte jinou hodnotu nebo nastavení vymažte.",
  "transcoding.refusal.settingRequired": "{{field}} je povinné.",
  "transcoding.refusal.tooManyWindows":
    "Rozvrh může obsahovat nejvýše {{max}} oken.",
  "transcoding.refusal.unnamedSetting": "Nastavení",
  "transcoding.refusal.windowTimeInvalid":
    "Okno {{window}} má neplatný čas začátku nebo konce.",
  "transcoding.refusal.windowWithoutDays":
    "Okno {{window}} nemá vybrané žádné dny.",
  "transcoding.refusal.workerAlreadyRevoked": "Tento worker je již odvolán.",
  "transcoding.refusal.workerLimitReached":
    "Můžete zaregistrovat nejvýše {{max}} workerů.",
  "transcoding.refusal.workerNameTaken": "Worker s tímto názvem již existuje.",
  "transcoding.refusal.workerNotFound": "Tento worker již neexistuje.",
  "transcoding.health.scratchNotWritable":
    "Pracovní složka neprošla testem zápisu.",
  "transcoding.health.scratchBelowFloor":
    "Pracovní složka má méně volného místa, než worker potřebuje.",
  "transcoding.health.ffmpegMissing": "ffmpeg nebyl nalezen.",
  "transcoding.health.noUsableEncoder":
    "ffmpeg na workeru nenabízí žádný kodér, který může Scryer použít.",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder":
    "Worker je nastaven jen na hardware, ale žádný hardwarový kodér neprošel testem.",
  "transcoding.health.clockSkew":
    "Hodiny workeru se od hodin Scryeru liší víc, než spojení dovoluje.",
  "transcoding.health.sourceGuardUnavailable":
    "Worker nedokázal zabezpečit, jak ffmpeg čte zdrojové soubory, a proto nepřijímá žádné úlohy.",
  "transcoding.health.ffmpegTooOld":
    "ffmpeg {{release}} na workeru je starší než {{minimum}}, nejstarší verze, kterou Scryer používá, proto nedostává žádné úlohy.",
  "transcoding.health.ffmpegReleaseUnknown":
    "ffmpeg na workeru neuvádí číslo verze. Scryer potřebuje ffmpeg {{minimum}} nebo novější, proto worker nedostává žádné úlohy.",
  "transcoding.workers.title": "Workery",
  "transcoding.workers.help":
    "Worker je počítač, který pro Scryer provádí kódování pomocí ffmpeg. Zaregistrujte ho zde a pak mu předejte jeho token.",
  "transcoding.workers.empty": "Nejsou zaregistrováni žádní workeři.",
  "transcoding.workers.register": "Zaregistrovat worker",
  "transcoding.workers.registerHelp":
    "Pojmenujte worker. Scryer pak jednou zobrazí token pro jeho připojení.",
  "transcoding.workers.tokenTitle": "Token pro {{name}}",
  "transcoding.workers.tokenHelp":
    "Předejte tento token workeru, aby se připojil. Zobrazuje se jen teď, funguje jednou a vyprší, pokud se nepoužije.",
  "transcoding.workers.enrolmentHelp":
    "Předejte tento registrační řetězec workeru, aby se připojil. Obsahuje adresu spojení Scryeru, otisk jeho klíče a token. Zobrazuje se jen teď, funguje jednou a vyprší, pokud se nepoužije.",
  "transcoding.workers.linkNotListening":
    "Spojení s workery nenaslouchá, proto se zobrazuje jen token. Nastavte SCRYER_TRANSCODE_LINK_BIND a SCRYER_TRANSCODE_LINK_ADDRESS a restartujte Scryer, aby vydával registrační řetězce.",
  "transcoding.workers.connected": "Připojen",
  "transcoding.workers.disconnected": "Nepřipojen",
  "transcoding.workers.tokenExpires": "Token vyprší {{time}}",
  "transcoding.workers.lastSeen": "Naposledy viděn {{time}}",
  "transcoding.workers.busy": "Kóduje",
  "transcoding.workers.idle": "Nečinný",
  "transcoding.workers.takesNoJobs": "Nedostává žádné úlohy",
  "transcoding.workers.rename": "Přejmenovat",
  "transcoding.workers.revoke": "Odvolat",
  "transcoding.workers.revokeTitle": "Odvolat {{name}}?",
  "transcoding.workers.revokeHelp":
    "Worker se již nebude moci připojit. V tomto seznamu zůstane, dokud ho neodeberete.",
  "transcoding.workers.removeTitle": "Odebrat {{name}}?",
  "transcoding.workers.removeHelp":
    "Worker zmizí z tohoto seznamu a již se nebude moci připojit.",
  "transcoding.workers.runtime": "Běží jako",
  "transcoding.workers.runtime.CONTAINER": "Kontejner",
  "transcoding.workers.runtime.NATIVE": "Nativně",
  "transcoding.workers.runtime.UNKNOWN": "Neznámé",
  "transcoding.workers.status.REVOKED": "Odvolán",
  "transcoding.workers.status.AWAITING_ENROLMENT": "Čeká na připojení",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "Token vypršel",
  "transcoding.workers.status.NEVER_CONNECTED": "Připojen, zatím se nehlásil",
  "transcoding.workers.status.SEEN": "Hlásí se",
  "transcoding.workers.system": "Systém",
  "transcoding.workers.cpu": "Procesor",
  "transcoding.workers.cpuWithThreads": "{{model}} (vlákna: {{threads}})",
  "transcoding.workers.memory": "Paměť",
  "transcoding.workers.scratch": "Pracovní prostor",
  "transcoding.workers.scratchFreeOfTotal": "{{free}} volných z {{total}}",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegFound": "Nalezen",
  "transcoding.workers.ffmpegNotFound": "Nenalezen",
  "transcoding.workers.ffmpegNoRelease": "Bez čísla verze",
  "transcoding.workers.ffmpegSource.BUNDLED": "Dodáno s workerem",
  "transcoding.workers.ffmpegSource.OPERATOR": "Zvoleno v nastavení workeru",
  "transcoding.workers.ffmpegSource.PATH": "Nalezeno v systémové cestě",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Sestavení Jellyfin",
  "transcoding.workers.ffmpegSource.UNKNOWN": "Neznámý zdroj",
  "transcoding.workers.encoders": "Kodéry",
  "transcoding.workers.hardwareEncoders": "Hardwarové kodéry",
  "transcoding.workers.standing.current": "Aktuální",
  "transcoding.workers.standing.behind": "Dostupná aktualizace: {{version}}",
  "transcoding.workers.standing.behindUnknown": "Dostupná aktualizace",
  "transcoding.workers.standing.refused":
    "Příliš stará verze pro připojení; aktualizujte ji",
  "transcoding.workers.standing.tooNew":
    "Příliš nová verze pro tento Scryer; aktualizujte Scryer",
  "transcoding.workers.standing.latestUnknown": "Nejnovější verze neznámá",
  "transcoding.refusal.tooManyParkedJobs":
    "Nedostává žádné úlohy: worker drží příliš mnoho odložených úloh. Uvolněte je, aby mohl znovu přijímat úlohy.",
  "transcoding.refusal.parkedAfterFailedPasses":
    "Nedostává žádné úlohy: worker selhal v několika průchodech po sobě u různých úloh. Úlohy znovu dostane po příští kontrole.",
  "transcoding.refusal.subtitleUnsupported":
    "Tento soubor má stopu titulků, kterou překódování nedokáže přenést: TTML, teletext nebo formát, který Scryer nezná.",
  "transcoding.notice.losesHdr10Plus":
    "Kódování zahodí dynamická metadata HDR10+ zdroje a ponechá jen HDR10.",
  "transcoding.notice.losesEmbeddedCaptions":
    "Kódování zahodí skryté titulky uložené ve videu zdroje ({{standards}}).",
  "transcoding.notice.coverNotCarried":
    "Obrázky obálky zdroje se do výstupu nepřenesou.",
  "transcoding.notice.scanUndecided":
    "Analýza nedokázala určit, zda je zdrojové video prokládané; kódování neprovádí odstranění prokládání.",
  "transcoding.notice.scanUndecidedCounted":
    "Z {{pictures}} snímků, které analýza přečetla, je {{progressive}} progresivních a {{interlaced}} prokládaných, takže nedokázala určit, zda je zdrojové video prokládané; kódování neprovádí odstranění prokládání.",
  "transcoding.notice.chromaSubsampledTo420":
    "Barevné podvzorkování zdroje je {{chroma}}; kódování je 4:2:0.",
  "transcoding.notice.objectAudioCopied":
    "Objektová zvuková stopa ({{objectAudio}}) se kopíruje beze změny, místo aby se převedla na Opus.",
  "transcoding.notice.hdrColourIncomplete":
    "Zdroj HDR vynechává část popisu barev ({{missing}}); kódování zapíše jen to, co zdroj uvádí.",
  "transcoding.notice.hdrMasteringNotWritten":
    "Kodér {{encoder}} nedostane pro tento zdroj žádná metadata HDR o masteringu ani úrovni jasu.",
  "transcoding.refusal.parkedJobNotFound":
    "Worker už tuto odloženou úlohu nedrží.",
  "transcoding.workers.parkedBadge": "Odložené úlohy: {{count}}",
  "transcoding.workers.parkedJobs": "Odložené úlohy",
  "transcoding.workers.parkedTitle": "Odložené úlohy na {{name}}",
  "transcoding.workers.parkedHelp":
    "Worker tyto úlohy odložil, protože na nich opakovaně selhával stejným způsobem. Uvolněte úlohu, aby ji bylo možné znovu převzít.",
  "transcoding.workers.parkedEmpty":
    "Tento worker nedrží žádné odložené úlohy.",
  "transcoding.workers.parkedJob": "Úloha",
  "transcoding.workers.parkedJobGone": "Úloha, která už neexistuje",
  "transcoding.workers.parkedRun": "Běh",
  "transcoding.workers.parkedReason": "Důvod",
  "transcoding.workers.parkedStrikes": "Selhání za sebou",
  "transcoding.workers.parkedAt": "Odloženo",
  "transcoding.workers.parkedRelease": "Uvolnit",
  "transcoding.workers.parkedReleaseTitle": "Uvolnit tuto úlohu?",
  "transcoding.workers.parkedReleaseHelp":
    "Úloha se už nebude počítat proti {{name}} a worker ji může znovu převzít.",
  "transcoding.workers.parkedReason.panicLoop":
    "Worker na ní opakovaně zpanikařil.",
  "transcoding.workers.parkedReason.crashLoop": "Worker na ní opakovaně spadl.",
  "transcoding.workers.parkedReason.unknown":
    "Důvod, který tento Scryer nezná.",
  "transcoding.workers.capabilities": "Schopnosti",
  "transcoding.capabilities.title": "Schopnosti {{name}}",
  "transcoding.capabilities.help":
    "Co ffmpeg a hardware tohoto workeru nahlásily při posledním ohlášení.",
  "transcoding.capabilities.none":
    "Tento worker zatím nenahlásil své schopnosti.",
  "transcoding.capabilities.unavailable":
    "Worker nemohl přečíst tyto výpisy ffmpeg: {{listings}}",
  "transcoding.capabilities.build": "Sestavení ffmpeg",
  "transcoding.capabilities.licence": "Licence",
  "transcoding.capabilities.compiler": "Kompilátor",
  "transcoding.capabilities.libraries": "Knihovny",
  "transcoding.capabilities.libraryBuiltLinked":
    "sestaveno s {{built}}, běží s {{linked}}",
  "transcoding.capabilities.configuration": "Přepínače configure ({{count}})",
  "transcoding.capabilities.videoEncoders": "Video kodéry",
  "transcoding.capabilities.videoEncodersEmpty":
    "Tento ffmpeg nemá žádný z video kodérů, které Scryer používá.",
  "transcoding.capabilities.hardware": "Hardwarový",
  "transcoding.capabilities.software": "Softwarový",
  "transcoding.capabilities.bitDepths": "Bitové hloubky",
  "transcoding.capabilities.pixelFormats": "Formáty pixelů",
  "transcoding.capabilities.profiles": "Profily",
  "transcoding.capabilities.hardwareDevices": "Typy zařízení",
  "transcoding.capabilities.gpus": "GPU",
  "transcoding.capabilities.gpusEmpty": "Nenalezena žádná GPU.",
  "transcoding.capabilities.driver": "Ovladač",
  "transcoding.capabilities.families": "Rodiny",
  "transcoding.capabilities.encodersPassed": "Kodéry, které prošly",
  "transcoding.capabilities.decodersPassed": "Dekodéry, které prošly",
  "transcoding.capabilities.probes": "Hardwarové testy",
  "transcoding.capabilities.probesEmpty": "Neproběhl žádný hardwarový test.",
  "transcoding.capabilities.probePassed": "Prošlo",
  "transcoding.capabilities.probeFailed": "Selhalo",
  "transcoding.capabilities.probeKind.ENCODE": "Kódování",
  "transcoding.capabilities.probeKind.DECODE": "Dekódování",
  "transcoding.capabilities.probeFailure.DEVICE_MISSING":
    "Nenalezeno žádné zařízení",
  "transcoding.capabilities.probeFailure.SPAWN_FAILED":
    "ffmpeg se nepodařilo spustit",
  "transcoding.capabilities.probeFailure.EXITED_NON_ZERO":
    "ffmpeg skončil s chybou",
  "transcoding.capabilities.probeFailure.TIMEOUT": "Vypršel časový limit",
  "transcoding.capabilities.probeFailure.NO_OUTPUT": "ffmpeg nic nevytvořil",
  "transcoding.capabilities.probeFailure.UNKNOWN": "Neznámý důvod",
  "transcoding.capabilities.hwaccels": "Metody hardwarového dekódování",
  "transcoding.capabilities.listings": "Výpisy ffmpeg",
  "transcoding.capabilities.decoders": "Dekodéry ({{count}})",
  "transcoding.capabilities.encoders": "Kodéry ({{count}})",
  "transcoding.capabilities.demuxers": "Demuxery ({{count}})",
  "transcoding.capabilities.muxers": "Muxery ({{count}})",
  "transcoding.capabilities.filters": "Filtry ({{count}})",
  "transcoding.capabilities.bitstreamFilters": "Bitstream filtry ({{count}})",
  "transcoding.capabilities.inputProtocols": "Vstupní protokoly ({{count}})",
  "transcoding.capabilities.outputProtocols": "Výstupní protokoly ({{count}})",
  "transcoding.capabilities.licence.LGPL21_OR_LATER": "LGPL 2.1 nebo novější",
  "transcoding.capabilities.licence.LGPL3_OR_LATER": "LGPL 3 nebo novější",
  "transcoding.capabilities.licence.GPL2_OR_LATER": "GPL 2 nebo novější",
  "transcoding.capabilities.licence.GPL3_OR_LATER": "GPL 3 nebo novější",
  "transcoding.capabilities.licence.NONFREE": "Nesvobodná: nesmí se dále šířit",
  "transcoding.capabilities.listing.DECODERS": "Dekodéry",
  "transcoding.capabilities.listing.ENCODERS": "Kodéry",
  "transcoding.capabilities.listing.ENCODER_HELP": "Podrobnosti kodérů",
  "transcoding.capabilities.listing.HWACCELS": "Metody hardwarového dekódování",
  "transcoding.capabilities.listing.DEMUXERS": "Demuxery",
  "transcoding.capabilities.listing.MUXERS": "Muxery",
  "transcoding.capabilities.listing.FILTERS": "Filtry",
  "transcoding.capabilities.listing.BITSTREAM_FILTERS": "Bitstream filtry",
  "transcoding.capabilities.listing.PROTOCOLS": "Protokoly",
  "transcoding.capabilities.listing.BUILD_CONF": "Konfigurace sestavení",
  "transcoding.capabilities.listing.UNKNOWN": "Neznámý výpis",
  "transcoding.capabilities.vendor.virtio": "Virtuální GPU",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS":
    "Přes tuto proxy se připojují SSH hostitelé pro překódování.",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS":
    "Přes tuto proxy se připojují zapnutí SSH hostitelé pro překódování.",
  "error.proxyUsedByTranscodeSshHostsNamed":
    "Přes tuto proxy se připojuje SSH hostitel pro překódování {{name}}. Nejprve mu vyberte jinou proxy, nebo ho odeberte.",
  "error.proxyUsedByEnabledTranscodeSshHostsNamed":
    "Přes tuto proxy se připojuje zapnutý SSH hostitel pro překódování {{name}}. Nejprve ho vypněte, nebo mu vyberte jinou proxy.",
  "transcoding.refusal.mappingTooMany":
    "Worker nebo SSH hostitel může mít nejvýše {{max}} mapování úložiště.",
  "transcoding.refusal.mappingPathRequired":
    "Mapování {{row}}, {{side}}: zadejte cestu.",
  "transcoding.refusal.mappingPathTooLong":
    "Mapování {{row}}, {{side}}: cesta je delší než {{max}} znaků.",
  "transcoding.refusal.mappingPathNotAbsolute":
    "Mapování {{row}}, {{side}}: zadejte úplnou cestu od kořene disku nebo sdílené složky.",
  "transcoding.refusal.mappingPathInvalid":
    "Mapování {{row}}, {{side}}: tuto cestu nelze mapovat.",
  "transcoding.refusal.mappingDuplicate":
    "Mapování {{row}} mapuje cestu Scryeru, kterou už mapuje jiné mapování.",
  "transcoding.refusal.sshHostNameTaken":
    "SSH hostitel s tímto názvem už existuje.",
  "transcoding.refusal.sshHostNotFound": "Tento SSH hostitel již neexistuje.",
  "transcoding.refusal.sshHostLimitReached":
    "Můžete přidat nejvýše {{max}} SSH hostitelů.",
  "transcoding.refusal.sshHostProxyRequired":
    "Vyberte SSH tunel proxy, přes kterou se k hostiteli připojit.",
  "transcoding.refusal.sshHostProxyNotFound": "Tato proxy již neexistuje.",
  "transcoding.refusal.sshHostProxyNotSshTunnel":
    "K SSH hostiteli se připojuje přes SSH tunel proxy. Vyberte ji.",
  "transcoding.refusal.sshHostProxyDisabled":
    "Před zapnutím tohoto hostitele zapněte proxy.",
  "transcoding.refusal.sshHostFfmpegPathInvalid":
    "Zadejte název programu, například ffmpeg, nebo úplnou cestu o nejvýše {{max}} znacích.",
  "transcoding.refusal.sshHostScratchDirRequired":
    "Zadejte složku na hostiteli pro výstup kódování.",
  "transcoding.refusal.sshHostScratchDirInvalid":
    "Pracovní složka musí být úplná cesta na hostiteli o nejvýše {{max}} znacích.",
  "transcoding.refusal.sshHostProxyUnusable":
    "Proxy tohoto hostitele postrádá nastavení, které Scryer potřebuje k připojení. Zkontrolujte proxy.",
  "transcoding.refusal.sshHostKeyMismatch":
    "SSH klíč hostitele neodpovídá klíči připnutému v jeho proxy.",
  "transcoding.refusal.sshHostConnectFailed":
    "Scryer se nemohl připojit k hostiteli.",
  "transcoding.refusal.sshHostAuthFailed":
    "Hostitel nepřijal uživatele a klíč proxy.",
  "transcoding.refusal.sshHostExecRefused": "Hostitel odmítl spustit příkaz.",
  "transcoding.refusal.sshHostForwardRefused":
    "Hostitel odmítl přesměrovat port.",
  "transcoding.refusal.sshHostForwardTimedOut":
    "Přesměrování portu se neotevřelo včas.",
  "transcoding.refusal.sshHostChannelClosed":
    "Hostitel ukončil příkaz dříve, než doběhl.",
  "transcoding.refusal.sshHostConnectionLost":
    "Spojení s hostitelem bylo ztraceno.",
  "transcoding.refusal.sshHostFfmpegNotFound":
    "ffmpeg nebyl na nastavené cestě nalezen.",
  "transcoding.refusal.sshHostFfmpegNotExecutable":
    "Cesta k ffmpeg existuje, ale nelze ji spustit.",
  "transcoding.refusal.sshHostFfmpegExited":
    "ffmpeg skončil s návratovým kódem {{status}}.",
  "transcoding.refusal.sshHostFfmpegSignalled":
    "ffmpeg byl ukončen signálem {{signal}}.",
  "transcoding.refusal.sshHostFfmpegNoVersion": "ffmpeg nenahlásil verzi.",
  "transcoding.refusal.sshHostProbeOutputTooLarge":
    "Testovací příkaz vypsal více než {{max}} bajtů.",
  "transcoding.refusal.sshHostProbeTimedOut":
    "Test neskončil do {{seconds}} sekund.",
  "transcoding.refusal.sshHostScratchDirMissing":
    "Pracovní složka na hostiteli neexistuje.",
  "transcoding.refusal.sshHostScratchDirNotWritable":
    "Scryer nemůže zapisovat do pracovní složky na hostiteli.",
  "transcoding.refusal.sshHostScratchDirUnsafe":
    "Pracovní složka nesmí obsahovat % ani řídicí znaky.",
  "transcoding.refusal.sshHostScratchDirUnverified":
    "Scryer nemohl ověřit, že může v pracovní složce na hostiteli vytvářet soubory.",
  "transcoding.refusal.sshHostFfmpegTooOld":
    "FFmpeg na hostiteli je pro překódování příliš starý nebo nelze zjistit jeho verzi.",
  "transcoding.refusal.sshHostShellUnsupported":
    "Přihlašovací shell hostitele nespustil testovací příkaz čistě. Musí jít o shell POSIX, jehož spouštěcí soubory nic nevypisují.",
  "transcoding.refusal.sshHostOsUnsupported":
    "Překódování přes SSH podporuje jen Linux a jiné hostitele POSIX. Hostitelé s Windows zatím podporováni nejsou.",
  "transcoding.refusal.sshHostRunSideWriteFailed":
    "Scryer nemohl zapsat výstup, který ffmpeg hostitele poslal zpět, proto byl běh zastaven.",
  "transcoding.refusal.sshHostRunDirUnusable":
    "Složku běhu úlohy na hostiteli nelze otevřít.",
  "transcoding.refusal.sshHostRunPidFileUnwritable":
    "Scryer nemohl zaznamenat ffmpeg běhu do pracovní složky hostitele, proto byl běh zastaven dřív, než začal.",
  "transcoding.refusal.sshHostRunTimedOut":
    "Příkaz na hostiteli nedoběhl včas.",
  "transcoding.refusal.sshHostAnswerUnreadable":
    "Příkaz na hostiteli vrátil odpověď, kterou Scryer nedokázal přečíst.",
  "transcoding.refusal.sshHostPriorRunUnverified":
    "Pod ID, které zaznamenal dřívější běh, stále běží proces a Scryer nemůže potvrdit, že jde o ffmpeg tohoto běhu. Byl ponechán beze změny a na hostiteli se nespustí žádný běh, dokud neskončí.",
  "transcoding.refusal.sshHostPriorRunStuck":
    "ffmpeg dřívějšího běhu na hostiteli stále běží a po pokynu se nezastavil.",
  "transcoding.refusal.sshHostScratchLow":
    "Pracovní složka hostitele má méně volného místa, než běh potřebuje. Úloha čeká, dokud se místo neuvolní.",
  "transcoding.refusal.sshHostRunScratchFull":
    "Během běhu docházelo místo v pracovní složce hostitele, proto byl běh zastaven.",
  "transcoding.refusal.sshHostRunStalled":
    "ffmpeg hostitele příliš dlouho nepostoupil, proto byl běh zastaven.",
  "transcoding.refusal.sshHostForwardUnavailable":
    "Hostitel nemohl číst zdroj přes spojení SSH.",
  "transcoding.refusal.sshHostMappedSourceDiffers":
    "Namapovaný zdroj na hostiteli není stejný soubor, jaký má Scryer, proto byl zdroj čten přes spojení SSH.",
  "transcoding.refusal.sshHostMappedSourceUnreadable":
    "Namapovaný zdroj nelze na hostiteli přečíst, proto byl zdroj čten přes spojení SSH.",
  "transcoding.refusal.sshHostReadinessNotChecked":
    "Tento výsledek byl uložen dříve, než kontroly připravenosti existovaly. Otestujte hostitele znovu.",
  "transcoding.mappings.open": "Mapování úložiště",
  "transcoding.mappings.title": "Mapování úložiště pro {{name}}",
  "transcoding.mappings.help":
    "Pokud má tento počítač připojené úložiště médií Scryeru, namapujte každou složku tak, jak ji vidí Scryer, na tutéž složku, jak ji vidí tento počítač. Kódování pak čte soubor tam, místo aby se posílal přes spojení.",
  "transcoding.mappings.checkHelp":
    "Před použitím namapovaného souboru počítač ověří, že jde o stejný soubor, jaký má Scryer. Pokud se liší nebo ho nelze přečíst, pošle se soubor přes spojení.",
  "transcoding.mappings.empty":
    "Žádná mapování úložiště. Soubory se posílají přes spojení.",
  "transcoding.mappings.add": "Přidat mapování",
  "transcoding.mappings.removeRow": "Odebrat mapování {{row}}",
  "transcoding.mappings.scryerPath": "Cesta ve Scryeru",
  "transcoding.mappings.hostPath": "Cesta na tomto počítači",
  "transcoding.mappings.path": "Cesta",
  "transcoding.threads.open": "Vlákna CPU",
  "transcoding.threads.openCount": "Vlákna CPU: {{count}}",
  "transcoding.threads.title": "Vlákna CPU pro {{name}}",
  "transcoding.threads.help":
    "Kolik vláken CPU dává tento počítač kódování pro dekódování, filtry a softwarové kódování. SVT-AV1 nastavuje paralelismus v úrovních, ne ve vláknech, takže u něj je počet přibližný.",
  "transcoding.threads.olderWorker":
    "Worker příliš starý na to, aby toto nastavení přečetl, kóduje bez něj.",
  "transcoding.threads.automatic":
    "Automaticky: každá část kódování si zvolí sama podle tohoto počítače",
  "transcoding.threads.count": "Nastavit počet vláken",
  "transcoding.threads.countLabel": "Vlákna",
  "transcoding.refusal.threadsOutOfBounds":
    "Zadejte počet vláken od 1 do {{max}}.",
  "transcoding.refusal.threadsCountMismatch":
    "Zvolte automaticky, nebo zadejte celý počet vláken.",
  "transcoding.sshHosts.title": "SSH hostitelé",
  "transcoding.sshHosts.help":
    "Počítač, ke kterému se Scryer připojuje přes SSH tunel proxy, aby na něm spouštěl ffmpeg. Každý hostitel provádí jako worker jedno kódování najednou.",
  "transcoding.sshHosts.add": "Přidat SSH hostitele",
  "transcoding.sshHosts.edit": "Upravit SSH hostitele",
  "transcoding.sshHosts.empty": "Nejsou přidáni žádní SSH hostitelé.",
  "transcoding.sshHosts.noProxies":
    "K SSH hostiteli se připojuje přes SSH tunel proxy a zatím žádná není nastavena.",
  "transcoding.sshHosts.openProxies": "Nastavit proxy servery",
  "transcoding.sshHosts.enabledFor": "{{name}} zapnuto",
  "transcoding.sshHosts.through": "Přes {{proxy}}",
  "transcoding.sshHosts.proxyMissing": "proxy, která již neexistuje",
  "transcoding.sshHosts.proxyMissingHelp":
    "Proxy, kterou tento hostitel používal, již neexistuje. Upravte hostitele a vyberte jinou.",
  "transcoding.sshHosts.proxyOffHelp":
    "Proxy tohoto hostitele je vypnutá, takže se hostitel nepoužívá.",
  "transcoding.sshHosts.dialogHelp":
    "Scryer se připojuje s uživatelem, klíčem a připnutým klíčem hostitele dané proxy.",
  "transcoding.sshHosts.proxy": "SSH tunel proxy",
  "transcoding.sshHosts.proxyPlaceholder": "Vyberte proxy",
  "transcoding.sshHosts.proxyOffOption": "{{name}} (vypnuto)",
  "transcoding.sshHosts.proxyHelp": "Zobrazují se jen SSH tunel proxy.",
  "transcoding.sshHosts.ffmpegPath": "Cesta k ffmpeg",
  "transcoding.sshHosts.ffmpegPathHelp":
    "Název programu v PATH hostitele, nebo úplná cesta. Pro ffmpeg nechte prázdné.",
  "transcoding.sshHosts.scratchDir": "Pracovní složka",
  "transcoding.sshHosts.scratchDirHelp":
    "Složka na hostiteli, do které kódování zapisuje výstup.",
  "transcoding.sshHosts.removeTitle": "Odebrat {{name}}?",
  "transcoding.sshHosts.removeHelp":
    "Hostitel a jeho mapování úložiště zmizí z tohoto seznamu. Na hostiteli se nic nezmění.",
  "transcoding.sshHosts.test": "Otestovat",
  "transcoding.sshHosts.capabilitiesHelp":
    "Co ffmpeg tohoto hostitele nahlásil při posledním testu: sestavení, výpisy a volby enkodérů. Hardware se na SSH hostitelích nezkoumá.",
  "transcoding.sshHosts.neverTested": "Zatím netestováno.",
  "transcoding.sshHosts.forwardUnavailable":
    "Nelze otevřít přesměrování na jeho adrese loopback ({{address}}), proto spouští jen úlohy, jejichž zdroj je na něm namapován. {{cause}}",
  "transcoding.sshHosts.forwardRefusedCause":
    "Jeho SSH server přesměrování odmítl: ověřte, že AllowTcpForwarding tomuto uživateli povoluje vzdálené přesměrování.",
  "transcoding.sshHosts.lastTestPassed":
    "Poslední test prošel {{time}}: {{version}}",
  "transcoding.sshHosts.lastTestFailed":
    "Poslední test selhal {{time}}: {{problem}}",
  "transcoding.sshHosts.scratchNotChecked":
    "Pracovní složku nebylo možné zkontrolovat.",
  "transcoding.sshHosts.readiness.title": "Kontroly připravenosti",
  "transcoding.sshHosts.readiness.notChecked": "Nezkontrolováno",
  "transcoding.sshHosts.readiness.connection": "Připojení",
  "transcoding.sshHosts.readiness.connected": "Připojeno",
  "transcoding.sshHosts.readiness.notConnected": "Nepřipojeno",
  "transcoding.sshHosts.readiness.ffmpeg": "ffmpeg",
  "transcoding.sshHosts.readiness.ffmpegNotFound": "Nenalezeno",
  "transcoding.sshHosts.readiness.encodersListed":
    "Uvedené video enkodéry: {{encoders}}",
  "transcoding.sshHosts.readiness.noEncodersListed":
    "Nejsou uvedeny žádné video enkodéry.",
  "transcoding.sshHosts.readiness.listingsUnread":
    "Nepřečtené výpisy: {{listings}}",
  "transcoding.sshHosts.readiness.scratchSpace":
    "Volné místo v pracovní složce",
  "transcoding.sshHosts.readiness.scratchSpaceOk":
    "Volno {{free}}, minimum {{floor}}",
  "transcoding.sshHosts.readiness.scratchSpaceLow":
    "Volno {{free}}, pod minimem {{floor}}",
  "transcoding.sshHosts.readiness.scratchSpaceUnread": "Nelze přečíst",
};

export default cs;
